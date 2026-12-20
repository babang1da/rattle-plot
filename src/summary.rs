// JSON summary so an agent can "see" the chart without the image.
use crate::json::{esc, num};
use crate::color::to_hex;
use crate::model::{Model, Series};
use crate::render::{Axis, Output};
use crate::spec::{Diag, Spec};
use crate::ticks::fmt_g;

fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() { return f64::NAN; }
    let p = q * (sorted.len() - 1) as f64;
    let (i, f) = (p.floor() as usize, p - p.floor());
    if i + 1 < sorted.len() { sorted[i] * (1.0 - f) + sorted[i + 1] * f } else { sorted[i] }
}

fn xlabel_of(model: &Model, x: f64) -> String {
    if model.time { return crate::ticks::fmt_date(x); }
    if model.cat_mode { model.cats.get(x.round() as usize).cloned().unwrap_or_default() } else { fmt_g(x) }
}

fn series_json(model: &Model, s: &Series) -> String {
    let mut f: Vec<String> = Vec::new();
    f.push(format!("\"label\":{}", esc(&s.label)));
    f.push(format!("\"kind\":{}", esc(&s.kind)));
    f.push(format!("\"color\":{}", esc(&to_hex(s.color))));
    if s.kind == "box" {
        let bs: Vec<String> = s.boxes.iter().map(|b| format!("{{\"x\":{},\"n\":{},\"median\":{},\"q1\":{},\"q3\":{},\"whisker_low\":{},\"whisker_high\":{},\"outliers\":[{}]}}",
            esc(&b.name), b.n, num(b.med), num(b.q1), num(b.q3), num(b.lo), num(b.hi), b.out.iter().take(10).map(|&v| num(v)).collect::<Vec<_>>().join(","))).collect();
        f.push(format!("\"boxes\":[{}]", bs.join(",")));
        return format!("{{{}}}", f.join(","));
    }
    if s.kind == "hist" {
        let n = s.raw_n;
        f.push(format!("\"n\":{}", n));
        f.push(format!("\"bins\":{}", s.ys.len()));
        if !s.ys.is_empty() {
            let mut k = 0;
            for i in 0..s.ys.len() { if s.ys[i] > s.ys[k] { k = i; } }
            f.push(format!("\"range\":[{},{}]", num(s.xs[0]), num(s.xs[s.xs.len() - 1])));
            f.push(format!("\"tallest_bin\":{{\"from\":{},\"to\":{},\"count\":{}}}", num(s.xs[k]), num(s.xs[k + 1]), num(s.ys[k])));
            f.push(format!("\"counts\":[{}]", s.ys.iter().map(|&c| num(c)).collect::<Vec<_>>().join(",")));
        }
        return format!("{{{}}}", f.join(","));
    }
    let pts: Vec<(f64, f64)> = (0..s.ys.len()).filter(|&i| s.ys[i].is_finite() && s.xs[i].is_finite()).map(|i| (s.xs[i], s.ys[i])).collect();
    f.push(format!("\"n\":{}", pts.len()));
    f.push(format!("\"missing\":{}", s.ys.len() - pts.len()));
    if pts.is_empty() { return format!("{{{}}}", f.join(",")); }
    let (mut xmin, mut xmax) = (f64::MAX, f64::MIN);
    let (mut imin, mut imax) = (0, 0);
    for (i, p) in pts.iter().enumerate() {
        if p.0 < xmin { xmin = p.0; } if p.0 > xmax { xmax = p.0; }
        if p.1 < pts[imin].1 { imin = i; } if p.1 > pts[imax].1 { imax = i; }
    }
    let mean = pts.iter().map(|p| p.1).sum::<f64>() / pts.len() as f64;
    if model.cat_mode || model.time { f.push(format!("\"x_range\":[{},{}]", esc(&xlabel_of(model, xmin)), esc(&xlabel_of(model, xmax)))); }
    else { f.push(format!("\"x_range\":[{},{}]", num(xmin), num(xmax))); }
    f.push(format!("\"y_range\":[{},{}]", num(pts[imin].1), num(pts[imax].1)));
    f.push(format!("\"y_mean\":{}", num(mean)));
    f.push(format!("\"y_first\":{},\"y_last\":{}", num(pts[0].1), num(pts[pts.len() - 1].1)));
    f.push(format!("\"max_at\":{},\"min_at\":{}", esc(&xlabel_of(model, pts[imax].0)), esc(&xlabel_of(model, pts[imin].0))));
    // outliers (Tukey fences)
    let mut ys: Vec<f64> = pts.iter().map(|p| p.1).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let (q1, q3) = (quantile(&ys, 0.25), quantile(&ys, 0.75));
    let iqr = q3 - q1;
    let mut out: Vec<String> = Vec::new();
    let mut cnt = 0;
    if pts.len() >= 8 && iqr > 0.0 {
        for p in pts.iter() {
            if p.1 < q1 - 1.5 * iqr || p.1 > q3 + 1.5 * iqr { cnt += 1; if out.len() < 5 { out.push(format!("{{\"x\":{},\"y\":{}}}", esc(&xlabel_of(model, p.0)), num(p.1))); } }
        }
    }
    f.push(format!("\"outliers\":{{\"count\":{},\"examples\":[{}]}}", cnt, out.join(",")));
    format!("{{{}}}", f.join(","))
}

fn axis_json(a: &Axis) -> String {
    let lab = a.labels.iter().map(|l| esc(l)).collect::<Vec<_>>().join(",");
    let (rlo, rhi) = if a.kind == "time" { (esc(&crate::ticks::fmt_date(a.lo)), esc(&crate::ticks::fmt_date(a.hi))) } else { (num(a.lo), num(a.hi)) };
    format!("{{\"type\":{},\"range\":[{},{}],\"ticks\":[{}]}}", esc(&a.kind), rlo, rhi, if a.kind == "categorical" { lab } else { a.labels.iter().map(|l| esc(l)).collect::<Vec<_>>().join(",") })
}

pub fn diag_json(d: &Diag) -> String {
    format!("{{\"level\":{},\"line\":{},\"column\":{},\"message\":{},\"fix\":{}}}", esc(d.level_name()), d.line, d.col, esc(&d.msg), esc(&d.fix))
}

pub fn errors_json(ds: &[Diag]) -> String {
    format!("{{\"ok\":false,\"diagnostics\":[{}]}}", ds.iter().map(diag_json).collect::<Vec<_>>().join(","))
}

pub fn summary_json(file: &str, bytes: usize, px: (usize, usize), sp: &Spec, model: &Model, out: &Output, ds: &[Diag]) -> String {
    let mut f: Vec<String> = Vec::new();
    f.push("\"ok\":true".to_string());
    f.push(format!("\"file\":{}", esc(file)));
    f.push(format!("\"bytes\":{}", bytes));
    f.push(format!("\"size\":[{},{}]", px.0, px.1));
    f.push(format!("\"theme\":{}", esc(&sp.theme)));
    if !sp.title.is_empty() { f.push(format!("\"title\":{}", esc(&sp.title))); }
    if let Some(h) = &model.heat {
        let fin: Vec<(usize, f64)> = h.v.iter().cloned().enumerate().filter(|(_, v)| v.is_finite()).collect();
        let mut hi = 0; let mut lo = 0;
        for (k, (_, v)) in fin.iter().enumerate() { if *v > fin[hi].1 { hi = k; } if *v < fin[lo].1 { lo = k; } }
        let nx = h.xl.len();
        let mut hm = format!("\"heatmap\":{{\"columns\":{},\"rows\":{},\"x\":[{}],\"y\":[{}]", nx, h.yl.len(), h.xl.iter().map(|s| esc(s)).collect::<Vec<_>>().join(","), h.yl.iter().map(|s| esc(s)).collect::<Vec<_>>().join(","));
        if !fin.is_empty() {
            hm.push_str(&format!(",\"min\":{{\"value\":{},\"x\":{},\"y\":{}}},\"max\":{{\"value\":{},\"x\":{},\"y\":{}}}", num(fin[lo].1), esc(&h.xl[fin[lo].0 % nx]), esc(&h.yl[fin[lo].0 / nx]), num(fin[hi].1), esc(&h.xl[fin[hi].0 % nx]), esc(&h.yl[fin[hi].0 / nx])));
        }
        hm.push('}');
        f.push(hm);
    } else {
        f.push(format!("\"x\":{}", axis_json(&out.layout.x)));
        f.push(format!("\"y\":{}", axis_json(&out.layout.y)));
        f.push(format!("\"legend\":{}", esc(&out.layout.legend)));
        f.push(format!("\"series\":[{}]", model.series.iter().map(|s| series_json(model, s)).collect::<Vec<_>>().join(",")));
    }
    f.push(format!("\"plot_area\":[{},{},{},{}]", num(out.layout.plot[0]), num(out.layout.plot[1]), num(out.layout.plot[2]), num(out.layout.plot[3])));
    f.push(format!("\"diagnostics\":[{}]", ds.iter().map(diag_json).collect::<Vec<_>>().join(",")));
    format!("{{{}}}", f.join(","))
}
