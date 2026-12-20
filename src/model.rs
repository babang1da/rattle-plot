// Turns a Spec into plottable series, with data-quality diagnostics.
use crate::color::{self, Theme};
use crate::raster::Color;
use crate::spec::{suggest, Diag, Elem, Spec, Table};
use crate::ticks;

pub struct Series {
    pub kind: String,
    pub label: String,
    pub color: Color,
    pub user_color: bool,
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    pub y0: Vec<f64>,
    pub line: usize,
    pub width: f64,
    pub size: f64,
    pub alpha: Option<f64>,
    pub dash: bool,
    pub marker: Option<bool>,
    pub nan: usize,
    pub raw_n: usize,
    pub slot: usize,
    pub nslots: usize,
    pub stack: bool,
    pub density: bool,
    pub src_n: usize,
    pub bad_cell: bool,
    pub boxes: Vec<BoxStat>,
}

/// One box of a box plot: quartiles, Tukey whiskers (1.5 IQR) and the points beyond them.
pub struct BoxStat { pub x: f64, pub name: String, pub n: usize, pub q1: f64, pub med: f64, pub q3: f64, pub lo: f64, pub hi: f64, pub out: Vec<f64> }

pub struct Heat { pub xl: Vec<String>, pub yl: Vec<String>, pub v: Vec<f64>, pub diverging: bool, pub labels: Option<bool>, pub line: usize }

pub struct Model { pub series: Vec<Series>, pub cats: Vec<String>, pub cat_mode: bool, pub time: bool, pub heat: Option<Heat> }

pub fn num(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() { return f64::NAN; }
    let l = t.to_lowercase();
    if l == "nan" || l == "na" || l == "n/a" || l == "null" || l == "none" || l == "-" { return f64::NAN; }
    let t2 = t.trim_end_matches('%');
    match t2.parse::<f64>() { Ok(v) => v, Err(_) => f64::NAN }
}

fn is_numeric_cell(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() { return true; }
    let l = t.to_lowercase();
    if l == "nan" || l == "na" || l == "n/a" || l == "null" { return true; }
    t.trim_end_matches('%').parse::<f64>().is_ok()
}

type Cols = Vec<(String, Vec<String>)>;

fn cols_for(sp: &Spec, e: &Elem, key: &str, ds: &mut Vec<Diag>) -> Option<Cols> {
    let p = e.prop(key)?;
    let table: Option<&Table> = e.table.map(|i| &sp.tables[i]);
    if let Some(t) = table {
        if !t.cols.is_empty() {
            let all_cols = p.vals.iter().all(|v| t.col(v).is_some());
            if all_cols {
                return Some(p.vals.iter().map(|v| (v.clone(), t.col(v).cloned().unwrap_or_default())).collect());
            }
            if p.vals.iter().all(|v| is_numeric_cell(v)) && !p.vals.is_empty() {
                return Some(vec![(String::new(), p.vals.clone())]);
            }
            let bad = p.vals.iter().find(|v| t.col(v).is_none()).cloned().unwrap_or_default();
            let names: Vec<&str> = t.cols.iter().map(|s| s.as_str()).collect();
            let fix = match suggest(&bad, &names) {
                Some(s) => format!("did you mean `{}`? columns in {}: {}", s, t.name, names.join(", ")),
                None => format!("columns in {}: {}", t.name, names.join(", ")),
            };
            ds.push(Diag::err(e.line, p.col, &format!("unknown column `{}` for {}=", bad, key), &fix));
            return None;
        }
    }
    Some(vec![(String::new(), p.vals.clone())])
}

fn parse_color(sp_theme: &Theme, v: &str) -> Option<Color> {
    if let Ok(i) = v.parse::<usize>() { if i >= 1 && i <= 8 { return Some(sp_theme.palette[i - 1]); } return None; }
    color::hex(v)
}

const COMMON: [&str; 5] = ["x", "y", "label", "color", "alpha"];

fn allowed_keys(kind: &str) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = COMMON.to_vec();
    match kind {
        "line" => v.extend(["width", "dash", "marker"]),
        "scatter" => v.extend(["size"]),
        "area" => v.extend(["stack", "width"]),
        "bar" => v.extend(["stack"]),
        "hist" => v.extend(["bins", "density"]),
        "heatmap" => v.extend(["z", "cmap", "labels"]),
        "box" => {}
        _ => {}
    }
    v
}

fn flag(e: &Elem, k: &str) -> bool { e.text(k).map(|v| !(v == "0" || v == "off" || v == "false" || v == "no")).unwrap_or(false) }

pub fn build(sp: &Spec, th: &Theme) -> (Model, Vec<Diag>) {
    let mut ds: Vec<Diag> = Vec::new();
    let mut series: Vec<Series> = Vec::new();
    let mut heat: Option<Heat> = None;
    let mut cats: Vec<String> = Vec::new();
    let any_bar = sp.elems.iter().any(|e| e.kind == "bar" || e.kind == "box");
    // pass 1: decide the x axis mode: categorical (any non-numeric x, or any bar/box) or time (every non-numeric x is an ISO date)
    let mut cat_mode = any_bar;
    let mut time_cand = false;
    for e in sp.elems.iter() {
        if e.kind == "heatmap" || e.kind == "hist" { continue; }
        let mut tmp = Vec::new();
        if let Some(cs) = cols_for(sp, e, "x", &mut tmp) {
            if cs.len() == 1 && cs[0].1.iter().any(|c| !is_numeric_cell(c)) {
                let filled: Vec<&String> = cs[0].1.iter().filter(|c| !c.trim().is_empty()).collect();
                let nd = filled.iter().filter(|c| ticks::parse_date(c).is_some()).count();
                if nd == filled.len() { time_cand = true; } else {
                    cat_mode = true;
                    if nd > 0 && e.kind != "box" {
                        let bad = filled.iter().find(|c| ticks::parse_date(c).is_none()).map(|c| c.to_string()).unwrap_or_default();
                        ds.push(Diag::warn(e.line, e.col, &format!("{} of {} x cells are dates but `{}` is not, so x is drawn as categories, not as a time axis", nd, filled.len(), bad),
                            "write every x cell as YYYY-MM-DD (or YYYY-MM-DDTHH:MM), or drop the odd rows"));
                    }
                }
            }
        }
    }
    let time = time_cand && !cat_mode;
    let mut color_idx = 0usize;
    let mut bar_slots = 0usize;
    let mut box_slots = 0usize;
    let mut first_bar_elem_slot: Vec<(usize, usize)> = Vec::new(); // (elem line, slot)
    for e in sp.elems.iter() {
        // unknown keys
        let allowed = allowed_keys(&e.kind);
        for p in e.props.iter() {
            if !allowed.contains(&p.key.as_str()) {
                let fix = match suggest(&p.key, &allowed) { Some(s) => format!("did you mean `{}`? keys for {}: {}", s, e.kind, allowed.join(" ")), None => format!("keys for {}: {}", e.kind, allowed.join(" ")) };
                ds.push(Diag::err(e.line, p.col.saturating_sub(p.key.len() + 1).max(1), &format!("unknown key `{}` for {}", p.key, e.kind), &fix));
            }
        }
        if ds.iter().any(|d| d.level == 0) { continue; }
        if e.kind == "heatmap" {
            if let Some(h) = build_heat(sp, e, &mut ds) {
                if heat.is_some() || !series.is_empty() { ds.push(Diag::err(e.line, e.col, "a heatmap cannot be combined with other elements", "put the heatmap in its own spec")); }
                else { heat = Some(h); }
            }
            continue;
        }
        let ycols = match e.kind.as_str() {
            "hist" => cols_for(sp, e, "x", &mut ds).or_else(|| cols_for(sp, e, "y", &mut ds)),
            _ => cols_for(sp, e, "y", &mut ds),
        };
        if ds.iter().any(|d| d.level == 0) { continue; }
        let ycols = match ycols {
            Some(c) => c,
            None => {
                let (k, ex) = if e.kind == "hist" { ("x", "hist x=value") } else { ("y", "line x=month y=sales") };
                ds.push(Diag::err(e.line, e.col, &format!("{} needs {}=...", e.kind, k), &format!("add the column to plot, e.g. `{}`", ex)));
                continue;
            }
        };
        let xcols = if e.kind == "hist" { None } else { cols_for(sp, e, "x", &mut ds) };
        if ds.iter().any(|d| d.level == 0) { continue; }
        let stack = flag(e, "stack");
        let user_color = match e.prop("color") {
            Some(p) => {
                let c = parse_color(th, &p.vals.join(","));
                if c.is_none() { ds.push(Diag::err(e.line, p.col, &format!("bad color `{}`", p.vals.join(",")), "use #rrggbb or a palette number 1-8")); }
                c
            }
            None => None,
        };
        let alpha = e.text("alpha").and_then(|v| v.parse::<f64>().ok()).map(|a| a.max(0.0).min(1.0));
        let elem_slot = if e.kind == "bar" { let s = bar_slots; if stack { bar_slots += 1; } s } else { 0 };
        let ycount = ycols.len();
        // x values
        let n_rows = ycols[0].1.len();
        let (xcells, xname): (Vec<String>, String) = match &xcols {
            Some(c) if c.len() == 1 => (c[0].1.clone(), c[0].0.clone()),
            Some(_) => { ds.push(Diag::err(e.line, e.prop("x").map(|p| p.col).unwrap_or(1), "x takes one column", "use one x column and several y columns: `x=month y=a,b`")); continue; }
            None => ((1..=n_rows).map(|i| format!("{}", i)).collect(), String::new()),
        };
        let _ = xname;
        if e.kind != "hist" && xcells.len() != n_rows {
            ds.push(Diag::err(e.line, e.prop("x").map(|p| p.col).unwrap_or(e.col), &format!("x has {} values but y has {}", xcells.len(), n_rows), "give x and y the same number of values (same table, or equal-length lists)"));
            continue;
        }
        if e.kind == "box" {
            if xcols.is_some() && ycount > 1 { ds.push(Diag::err(e.line, e.prop("y").map(|p| p.col).unwrap_or(e.col), "box with x= takes one y column", "use `box x=group y=value`, or drop x and list several y columns: `box y=a,b,c`")); continue; }
            let mut groups: Vec<(String, Vec<f64>)> = Vec::new();
            let (mut nan, mut raw, mut nonpos) = (0usize, 0usize, 0usize);
            let mut bad_box: Option<(usize, String)> = None;
            for (ci, (cname, cells)) in ycols.iter().enumerate() {
                for (i, c) in cells.iter().enumerate() {
                    let name = if xcols.is_some() { xcells[i].trim().to_string() } else if cname.is_empty() { format!("{}", ci + 1) } else { cname.clone() };
                    let gi = match groups.iter().position(|g| g.0 == name) { Some(p) => p, None => { groups.push((name, Vec::new())); groups.len() - 1 } };
                    raw += 1;
                    let v = num(c);
                    if v.is_nan() { nan += 1; if !c.trim().is_empty() && !is_numeric_cell(c) && bad_box.is_none() { bad_box = Some((i + 1, c.clone())); } }
                    else if sp.ylog && v <= 0.0 { nonpos += 1; }
                    else if v.is_finite() { groups[gi].1.push(v); }
                }
            }
            let label = match e.text("label") { Some(l) => l, None => if xcols.is_some() { ycols[0].0.clone() } else { "box".to_string() } };
            let col = match user_color { Some(c) => c, None => th.palette[color_idx % 8] };
            if user_color.is_none() { color_idx += 1; }
            let mut s = Series { kind: "box".to_string(), label, color: col, user_color: user_color.is_some(), xs: vec![], ys: vec![], y0: vec![], line: e.line,
                width: 2.0, size: 8.0, alpha, dash: false, marker: None, nan, raw_n: raw, slot: box_slots, nslots: 1, stack: false, density: false, src_n: raw, bad_cell: bad_box.is_some(), boxes: vec![] };
            box_slots += 1;
            for (name, mut vals) in groups {
                if vals.is_empty() { ds.push(Diag::warn(e.line, e.col, &format!("box `{}` has no numeric values and is not drawn", name), "check the column and the group name")); continue; }
                vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let pos = match cats.iter().position(|c| *c == name) { Some(p) => p, None => { cats.push(name.clone()); cats.len() - 1 } };
                let b = box_stat(pos as f64, name.clone(), &vals);
                if b.n < 5 { ds.push(Diag::warn(e.line, e.col, &format!("box `{}` has only {} value(s); quartiles of so few points mislead", name, b.n), "plot the raw points with `scatter`, or gather more data")); }
                s.xs.push(b.x); s.ys.push(b.med); s.y0.push(0.0);
                s.boxes.push(b);
            }
            if let Some((row, val)) = bad_box {
                ds.push(Diag::warn(e.line, e.col, &format!("series `{}`: row {} holds `{}`, which is not a number (treated as empty)", s.label, row, val), "strip units, currency signs and thousands separators from the CSV"));
            } else if nan > 0 {
                ds.push(Diag::warn(e.line, e.col, &format!("series `{}`: {} of {} values are empty or NaN", s.label, nan, raw), "they are left out of the quartiles; fill or drop those rows if that is wrong"));
            }
            if nonpos > 0 { ds.push(Diag::warn(e.line, e.col, &format!("series `{}`: {} value(s) are <= 0 and cannot be drawn on a log y axis", s.label, nonpos), "remove `ylog` or filter those rows; they are dropped")); }
            series.push(s);
            continue;
        }
        for (ci, (cname, cells)) in ycols.iter().enumerate() {
            if e.kind != "hist" && cells.len() != n_rows { ds.push(Diag::err(e.line, e.col, "y columns have different lengths", "use columns from one table")); continue; }
            let label = match e.text("label") {
                Some(l) if ycount == 1 => l,
                Some(l) => format!("{} {}", l, cname),
                None => if cname.is_empty() { format!("series {}", series.len() + 1) } else { cname.clone() },
            };
            let col = match user_color { Some(c) => c, None => th.palette[color_idx % 8] };
            if user_color.is_none() { color_idx += 1; }
            let mut s = Series { kind: e.kind.clone(), label, color: col, user_color: user_color.is_some(), xs: vec![], ys: vec![], y0: vec![], line: e.line,
                width: e.text("width").and_then(|v| v.parse().ok()).unwrap_or(2.0), size: e.text("size").and_then(|v| v.parse().ok()).unwrap_or(8.0),
                alpha, dash: flag(e, "dash"), marker: e.prop("marker").map(|_| flag(e, "marker")), nan: 0, raw_n: cells.len(), slot: 0, nslots: 1, stack, density: flag(e, "density"), src_n: cells.len(), bad_cell: false, boxes: vec![] };
            let mut bad_ex: Option<(usize, String)> = None;
            let mut bad_x = false;
            if e.kind == "hist" {
                let mut vals: Vec<f64> = Vec::new();
                for (i, c) in cells.iter().enumerate() {
                    let v = num(c);
                    if v.is_nan() { s.nan += 1; if !c.trim().is_empty() && !is_numeric_cell(c) && bad_ex.is_none() { bad_ex = Some((i + 1, c.clone())); } } else { vals.push(v); }
                }
                let bins = e.text("bins").and_then(|v| v.parse::<usize>().ok());
                hist_bins(&mut s, &vals, bins, e, &mut ds);
            } else {
                for i in 0..n_rows {
                    let y = num(&cells[i]);
                    if y.is_nan() && !cells[i].trim().is_empty() && !is_numeric_cell(&cells[i]) && bad_ex.is_none() { bad_ex = Some((i + 1, cells[i].clone())); }
                    if y.is_nan() { s.nan += 1; }
                    s.ys.push(y);
                    if cat_mode {
                        let key = xcells[i].trim().to_string();
                        let pos = match cats.iter().position(|c| *c == key) { Some(p) => p, None => { cats.push(key); cats.len() - 1 } };
                        s.xs.push(pos as f64);
                    } else if time {
                        let x = ticks::parse_date(&xcells[i]).unwrap_or(if xcells[i].trim().is_empty() { f64::NAN } else { num(&xcells[i]) });
                        if x.is_nan() && bad_ex.is_none() { bad_ex = Some((i + 1, xcells[i].clone())); bad_x = true; }
                        s.xs.push(x);
                    } else {
                        let x = num(&xcells[i]);
                        if x.is_nan() && bad_ex.is_none() { bad_ex = Some((i + 1, xcells[i].clone())); }
                        s.xs.push(x);
                    }
                }
                s.y0 = vec![0.0; s.ys.len()];
            }
            if let Some((row, val)) = bad_ex {
                s.bad_cell = true;
                if bad_x { ds.push(Diag::warn(e.line, e.col, &format!("series `{}`: row {} holds `{}`, which is not a date like 2026-12-20 (treated as empty)", s.label, row, val),
                    "write every x cell as YYYY-MM-DD or YYYY-MM-DDTHH:MM, or use numbers in all of them")); }
                else { ds.push(Diag::warn(e.line, e.col, &format!("series `{}`: row {} holds `{}`, which is not a number (treated as empty)", s.label, row, val),
                    "strip units, currency signs and thousands separators from the CSV")); }
            }
            if e.kind == "bar" { s.slot = if stack { elem_slot } else { let v = bar_slots; bar_slots += 1; v }; }
            series.push(s);
        }
        if e.kind == "bar" { first_bar_elem_slot.push((e.line, elem_slot)); }
    }
    for s in series.iter_mut() { if s.kind == "bar" { s.nslots = bar_slots.max(1); } if s.kind == "box" { s.nslots = box_slots.max(1); } }
    // stacking: bars and areas of the same elem line with stack=1
    stack_series(&mut series);
    // log axes: drop non-positive values
    apply_log(sp, &mut series, &mut ds);
    // empty / NaN diagnostics
    for s in series.iter() {
        let valid = s.ys.iter().filter(|v| v.is_finite()).count();
        if s.kind == "hist" { if s.ys.is_empty() { ds.push(Diag::warn(s.line, 1, &format!("series `{}` has no numeric values", s.label), "check the column name and that the cells are numbers")); } continue; }
        if s.raw_n == 0 { ds.push(Diag::warn(s.line, 1, &format!("series `{}` is empty", s.label), "check the data file or the column name")); }
        else if valid == 0 { ds.push(Diag::warn(s.line, 1, &format!("series `{}` has only empty or NaN values", s.label), "check the column name and number format; the series is not drawn")); }
        else if s.nan > 0 && !s.bad_cell {
            let rows: Vec<String> = s.ys.iter().enumerate().filter(|(_, v)| v.is_nan()).take(5).map(|(i, _)| format!("{}", i + 1)).collect();
            ds.push(Diag::warn(s.line, 1, &format!("series `{}`: {} of {} values are empty or NaN ({} {}{})", s.label, s.nan, s.raw_n, if rows.len() > 1 { "rows" } else { "row" }, rows.join(","), if s.nan > 5 { ",..." } else { "" }),
                "they are skipped and lines break at the gaps; fill or drop those rows if that is wrong"));
        }
    }
    if heat.is_none() && !ds.iter().any(|d| d.level == 0) {
        if sp.elems.is_empty() { ds.push(Diag::err(1, 1, "the spec has no chart element", "add a line such as `line x=month y=sales` (run `plot spec`)")); }
        else if series.iter().all(|s| s.ys.iter().all(|v| !v.is_finite())) { ds.push(Diag::err(1, 1, "nothing to draw: every series is empty or NaN", "check column names and the CSV contents")); }
    }
    (Model { series, cats, cat_mode, time, heat }, ds)
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let p = q * (sorted.len() - 1) as f64;
    let (i, f) = (p.floor() as usize, p - p.floor());
    if i + 1 < sorted.len() { sorted[i] * (1.0 - f) + sorted[i + 1] * f } else { sorted[i] }
}

/// Quartiles (linear interpolation, like numpy), whiskers at the most extreme points within 1.5 IQR of the box.
fn box_stat(x: f64, name: String, sorted: &[f64]) -> BoxStat {
    let (q1, med, q3) = (quantile(sorted, 0.25), quantile(sorted, 0.5), quantile(sorted, 0.75));
    let iqr = q3 - q1;
    let (fl, fh) = (q1 - 1.5 * iqr, q3 + 1.5 * iqr);
    let lo = sorted.iter().cloned().find(|&v| v >= fl).unwrap_or(q1);
    let hi = sorted.iter().rev().cloned().find(|&v| v <= fh).unwrap_or(q3);
    let out: Vec<f64> = sorted.iter().cloned().filter(|&v| v < fl || v > fh).collect();
    BoxStat { x, name, n: sorted.len(), q1, med, q3, lo, hi, out }
}

fn stack_series(series: &mut Vec<Series>) {
    let mut acc: Vec<(usize, String, Vec<f64>)> = Vec::new(); // (line, kind, cumulative)
    for s in series.iter_mut() {
        if !s.stack || (s.kind != "bar" && s.kind != "area") { continue; }
        let pos = acc.iter().position(|a| a.0 == s.line && a.1 == s.kind);
        let idx = match pos { Some(p) => p, None => { acc.push((s.line, s.kind.clone(), Vec::new())); acc.len() - 1 } };
        let cum = &mut acc[idx].2;
        for i in 0..s.ys.len() {
            if cum.len() <= i { cum.push(0.0); }
            let v = if s.ys[i].is_finite() { s.ys[i] } else { 0.0 };
            s.y0[i] = cum[i];
            cum[i] += v;
            s.ys[i] = if s.ys[i].is_finite() { cum[i] } else { f64::NAN };
        }
    }
}

fn apply_log(sp: &Spec, series: &mut Vec<Series>, ds: &mut Vec<Diag>) {
    for s in series.iter_mut() {
        if sp.ylog && s.kind != "hist" {
            let mut bad = 0; let mut worst = f64::MAX;
            for i in 0..s.ys.len() { if s.ys[i].is_finite() && s.ys[i] <= 0.0 { bad += 1; if s.ys[i] < worst { worst = s.ys[i]; } s.ys[i] = f64::NAN; } }
            if bad > 0 {
                ds.push(Diag::warn(s.line, 1, &format!("series `{}`: {} value(s) are <= 0 and cannot be drawn on a log y axis (smallest: {})", s.label, bad, ticks::fmt_g(worst)),
                    "remove `ylog`, filter those rows, or add a small offset; they are dropped"));
            }
        }
        if sp.xlog && s.kind != "bar" {
            let mut bad = 0;
            for i in 0..s.xs.len() { if s.xs[i].is_finite() && s.xs[i] <= 0.0 { bad += 1; s.xs[i] = f64::NAN; } }
            if bad > 0 { ds.push(Diag::warn(s.line, 1, &format!("series `{}`: {} x value(s) are <= 0 and cannot be drawn on a log x axis", s.label, bad), "remove `xlog` or filter those rows; they are dropped")); }
        }
    }
}

fn hist_bins(s: &mut Series, vals: &[f64], bins: Option<usize>, e: &Elem, ds: &mut Vec<Diag>) {
    if vals.is_empty() { return; }
    let mut lo = vals.iter().cloned().fold(f64::MAX, f64::min);
    let mut hi = vals.iter().cloned().fold(f64::MIN, f64::max);
    if hi - lo < 1e-12 { lo -= 0.5; hi += 0.5; }
    let n = vals.len();
    let want = bins.unwrap_or(((n as f64).sqrt().ceil() as usize).max(5).min(30)).max(1).min(200);
    if let Some(b) = bins { if b > n && n > 0 { ds.push(Diag::warn(e.line, e.prop("bins").map(|p| p.col).unwrap_or(1), &format!("bins={} but only {} values; most bins will be empty", b, n), &format!("use bins={} or fewer", n.max(5)))); } }
    let step = ticks::nice_num((hi - lo) / want as f64, true);
    let start = (lo / step).floor() * step;
    let nb = (((hi - start) / step).ceil() as usize).max(1).min(400);
    let mut counts = vec![0.0f64; nb];
    for &v in vals { let mut k = ((v - start) / step).floor() as i64; if k as usize >= nb { k = nb as i64 - 1; } if k < 0 { k = 0; } counts[k as usize] += 1.0; }
    s.xs = (0..=nb).map(|i| start + step * i as f64).collect();
    if s.density { let tot = n as f64 * step; for c in counts.iter_mut() { *c /= tot; } }
    s.ys = counts;
    s.y0 = vec![0.0; nb];
    s.raw_n = n;
}

fn build_heat(sp: &Spec, e: &Elem, ds: &mut Vec<Diag>) -> Option<Heat> {
    let zc = match cols_for(sp, e, "z", ds) { Some(c) => c, None => { if !ds.iter().any(|d| d.level == 0) { ds.push(Diag::err(e.line, e.col, "heatmap needs z=...", "long form: `heatmap x=day y=hour z=count`; matrix form: `heatmap y=rowname z=colA,colB,colC`")); } return None; } };
    let diverging = e.text("cmap").map(|c| c.starts_with("div")).unwrap_or(false);
    let labels = e.prop("labels").map(|_| flag(e, "labels"));
    if zc.len() > 1 {
        // matrix form: each z column is a heatmap column; rows labelled by y (optional)
        let nrows = zc[0].1.len();
        let yl: Vec<String> = match cols_for(sp, e, "y", ds) { Some(c) if c.len() == 1 => c[0].1.clone(), _ => (1..=nrows).map(|i| format!("{}", i)).collect() };
        if yl.len() != nrows { ds.push(Diag::err(e.line, e.col, "y labels and z columns have different lengths", "use columns from the same table")); return None; }
        let xl: Vec<String> = zc.iter().map(|c| c.0.clone()).collect();
        let mut v = Vec::new();
        for r in 0..nrows { for c in zc.iter() { v.push(num(&c.1[r])); } }
        return Some(Heat { xl, yl, v, diverging, labels, line: e.line });
    }
    let x = cols_for(sp, e, "x", ds);
    let y = cols_for(sp, e, "y", ds);
    if ds.iter().any(|d| d.level == 0) { return None; }
    let (x, y) = match (x, y) { (Some(x), Some(y)) if x.len() == 1 && y.len() == 1 => (x, y), _ => { ds.push(Diag::err(e.line, e.col, "heatmap needs x=, y= and z= (one column each)", "e.g. `heatmap x=day y=hour z=count`")); return None; } };
    let n = zc[0].1.len();
    if x[0].1.len() != n || y[0].1.len() != n { ds.push(Diag::err(e.line, e.col, "x, y and z must have the same number of values", "use columns from one table")); return None; }
    let order = |cells: &Vec<String>| -> Vec<String> {
        let numeric = cells.iter().all(|c| is_numeric_cell(c) && !c.trim().is_empty());
        let mut u: Vec<String> = Vec::new();
        for c in cells { let t = c.trim().to_string(); if !u.contains(&t) { u.push(t); } }
        if numeric { u.sort_by(|a, b| num(a).partial_cmp(&num(b)).unwrap_or(std::cmp::Ordering::Equal)); }
        u
    };
    let xl = order(&x[0].1); let yl = order(&y[0].1);
    let mut v = vec![f64::NAN; xl.len() * yl.len()];
    for i in 0..n {
        let xi = xl.iter().position(|c| *c == x[0].1[i].trim()).unwrap_or(0);
        let yi = yl.iter().position(|c| *c == y[0].1[i].trim()).unwrap_or(0);
        v[yi * xl.len() + xi] = num(&zc[0].1[i]);
    }
    Some(Heat { xl, yl, v, diverging, labels, line: e.line })
}
