// Layout + drawing of a Model into a Scene, plus the checks that make plot useful to agents.
use crate::color::{self, Theme};
use crate::model::{Heat, Model, Series};
use crate::raster::Color;
use crate::scene::{Fonts, Item, Scene};
use crate::spec::{Diag, Spec};
use crate::ticks;

pub struct Axis { pub kind: String, pub lo: f64, pub hi: f64, pub ticks: Vec<f64>, pub labels: Vec<String>, pub log: bool }
pub struct Layout { pub plot: [f64; 4], pub x: Axis, pub y: Axis, pub legend: String, pub legend_hits: usize }
pub struct Output { pub scene: Scene, pub diags: Vec<Diag>, pub layout: Layout }

struct TB { s: String, x0: f64, y0: f64, x1: f64, y1: f64, group: u32, rot: bool }

struct Painter<'a> { items: Vec<Item>, boxes: Vec<TB>, fonts: &'a Fonts }

impl<'a> Painter<'a> {
    fn text(&mut self, x: f64, y: f64, s: &str, size: f64, anchor: u8, rot: f64, color: Color, bold: bool, group: u32) {
        let w = self.fonts.width(s, size, bold);
        let off = match anchor { 1 => -w * 0.5, 2 => -w, _ => 0.0 };
        let (top, bot) = (-size * 0.74, size * 0.2);
        let (sn, cs) = ((-rot).to_radians().sin(), (-rot).to_radians().cos());
        let mut x0 = f64::MAX; let mut y0 = f64::MAX; let mut x1 = f64::MIN; let mut y1 = f64::MIN;
        for &(lx, ly) in [(off, top), (off + w, top), (off, bot), (off + w, bot)].iter() {
            let px = x + lx * cs - ly * sn; let py = y + lx * sn + ly * cs;
            if px < x0 { x0 = px; } if px > x1 { x1 = px; } if py < y0 { y0 = py; } if py > y1 { y1 = py; }
        }
        self.boxes.push(TB { s: s.to_string(), x0, y0, x1, y1, group, rot: rot != 0.0 && rot != 90.0 && rot != -90.0 });
        self.items.push(Item::Text { x, y, s: s.to_string(), size, anchor, rot, color, bold });
    }
    fn line(&mut self, pts: Vec<(f64, f64)>, color: Color, width: f64, alpha: f64) { self.items.push(Item::Line { pts, color, width, alpha, dash: None }); }
}

pub struct Metrics { pub pad: f64, pub tick: f64 }

fn seg_points(pts: &[(f64, f64)]) -> Vec<Vec<(f64, f64)>> {
    let mut out: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut cur: Vec<(f64, f64)> = Vec::new();
    for &(x, y) in pts {
        if x.is_finite() && y.is_finite() { cur.push((x, y)); } else if !cur.is_empty() { out.push(cur); cur = Vec::new(); }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

fn rounded_bar(x0: f64, x1: f64, ytop: f64, ybase: f64, r: f64) -> Vec<(f64, f64)> {
    let d = if ytop < ybase { 1.0 } else { -1.0 };
    let r = r.min((x1 - x0) * 0.5).min((ybase - ytop).abs());
    let mut p = vec![(x0, ybase)];
    let k = 5;
    for i in 0..=k { let a = std::f64::consts::PI * 0.5 * i as f64 / k as f64; p.push((x0 + r - r * a.cos(), ytop + d * (r - r * a.sin()))); }
    for i in 0..=k { let a = std::f64::consts::PI * 0.5 * i as f64 / k as f64; p.push((x1 - r + r * a.sin(), ytop + d * (r - r * a.cos()))); }
    p.push((x1, ybase));
    p
}

#[derive(Clone, PartialEq)]
enum LegendMode { Out, In(String) }

fn drawable(s: &Series) -> bool { s.kind == "hist" && !s.ys.is_empty() || s.ys.iter().any(|v| v.is_finite()) }

pub fn render(model: &Model, sp: &Spec, th: &Theme, fonts: &Fonts) -> Output {
    let n_leg = model.series.iter().filter(|s| drawable(s)).count();
    let want_legend = n_leg >= 2 && sp.legend != "off" && model.heat.is_none();
    if !want_legend { return draw(model, sp, th, fonts, LegendMode::In("none".to_string()), false); }
    match sp.legend.as_str() {
        "out" => draw(model, sp, th, fonts, LegendMode::Out, true),
        "tl" | "tr" | "bl" | "br" => {
            let mut o = draw(model, sp, th, fonts, LegendMode::In(sp.legend.clone()), true);
            if o.layout.legend_hits > 0 {
                o.diags.push(Diag::warn(0, 0, &format!("the legend ({}) covers {} data points", sp.legend, o.layout.legend_hits), "use `legend out` (above the plot) or another corner"));
            }
            o
        }
        _ => {
            let o = draw(model, sp, th, fonts, LegendMode::In("auto".to_string()), true);
            if o.layout.legend_hits == 0 { return o; }
            let mut o2 = draw(model, sp, th, fonts, LegendMode::Out, true);
            o2.diags.push(Diag::note("legend moved above the plot because every corner covered data"));
            o2
        }
    }
}

fn domain_x(model: &Model, sp: &Spec) -> (f64, f64, bool) {
    if model.cat_mode { return (-0.5, model.cats.len() as f64 - 0.5, true); }
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    let mut flush = true; let mut scatter = false;
    for s in model.series.iter() {
        if s.kind == "line" || s.kind == "scatter" { flush = false; }
        if s.kind == "scatter" { scatter = true; }
        for &x in s.xs.iter() { if x.is_finite() { if x < lo { lo = x; } if x > hi { hi = x; } } }
    }
    if lo > hi { lo = 0.0; hi = 1.0; }
    if let Some((a, b)) = sp.xlim { return (a, b, false); }
    if sp.xlog { return (10f64.powf((lo.log10() - 0.03).floor()), 10f64.powf((hi.log10() + 0.03).ceil()), false); }
    if hi - lo < 1e-12 { let d = if lo == 0.0 { 1.0 } else { lo.abs() * 0.1 }; lo -= d; hi += d; }
    if !flush { let pad = (hi - lo) * if scatter { 0.05 } else { 0.03 }; lo -= pad; hi += pad; }
    (lo, hi, scatter)
}

fn domain_y(model: &Model, sp: &Spec) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    let mut zero = false;
    for s in model.series.iter() {
        if s.kind == "bar" || s.kind == "area" || s.kind == "hist" { zero = true; }
        for b in s.boxes.iter() {
            for &v in [b.lo, b.hi].iter().chain(b.out.iter()) { if v < lo { lo = v; } if v > hi { hi = v; } }
        }
        for i in 0..s.ys.len() {
            let y = s.ys[i];
            if y.is_finite() { if y < lo { lo = y; } if y > hi { hi = y; } }
            if s.stack && s.y0[i].is_finite() && s.y0[i] < lo { lo = s.y0[i]; }
        }
    }
    if lo > hi { lo = 0.0; hi = 1.0; }
    if let Some(l) = sp.ylim { return l; }
    if sp.ylog {
        let mut mn = f64::MAX;
        for s in model.series.iter() { for &y in s.ys.iter() { if y.is_finite() && y > 0.0 && y < mn { mn = y; } } }
        if mn == f64::MAX { mn = 1.0; }
        let h = if hi <= mn { mn * 10.0 } else { hi };
        return (10f64.powf((mn.log10() - 0.03).floor()), 10f64.powf((h.log10() + 0.03).ceil()));
    }
    if zero { if lo > 0.0 { lo = 0.0; } if hi < 0.0 { hi = 0.0; } }
    if hi - lo < 1e-12 { let d = if lo == 0.0 { 1.0 } else { lo.abs() * 0.1 }; lo -= d; hi += d; }
    
    (lo, hi)
}

struct Entry { label: String, color: Color, kind: String }

fn draw(model: &Model, sp: &Spec, th: &Theme, fonts: &Fonts, mode: LegendMode, has_legend: bool) -> Output {
    let (w, h) = (sp.w as f64, sp.h as f64);
    let pad = 16.0;
    let mut pt = Painter { items: Vec::new(), boxes: Vec::new(), fonts };
    let mut diags: Vec<Diag> = Vec::new();
    if let Some(hm) = &model.heat { return draw_heat(hm, sp, th, fonts); }

    // ---- axes domains and ticks
    let (xlo0, xhi0, xnice) = domain_x(model, sp);
    let (ylo0, yhi0) = domain_y(model, sp);
    let plot_h_est = h - 120.0;
    let ytarget = ((plot_h_est / 62.0) as usize).max(3).min(8);
    let (ylo, yhi, yticks, ylabels) = if sp.ylog {
        let mut t = ticks::log_ticks(ylo0, yhi0);
        if t.is_empty() { t = vec![ylo0, yhi0]; }
        let l = t.iter().map(|&v| ticks::log_label(v)).collect();
        (ylo0, yhi0, t, l)
    } else if sp.ylim.is_some() {
        let t = ticks::ticks(ylo0, yhi0, ytarget, false);
        let l = ticks::format_ticks(&t);
        (ylo0, yhi0, t, l)
    } else {
        // try a few tick counts and keep the one that wastes the least axis above the data
        let mut t = ticks::ticks(ylo0, yhi0, ytarget, true);
        let mut best = f64::MAX;
        for tg in ytarget.saturating_sub(1).max(3)..=ytarget + 2 {
            let c = ticks::ticks(ylo0, yhi0, tg, true);
            if c.len() < 3 || c.len() > 9 { continue; }
            let waste = (c[c.len() - 1] - yhi0) / (c[c.len() - 1] - c[0]) + (ylo0 - c[0]) / (c[c.len() - 1] - c[0]) + 0.01 * (c.len() as f64 - ytarget as f64).abs();
            if waste < best - 1e-9 { best = waste; t = c; }
        }
        let zero_based = model.series.iter().any(|s| s.kind == "bar" || s.kind == "area" || s.kind == "hist");
        if zero_based && t.len() >= 2 {
            // keep a little headroom when the tallest mark would touch the top gridline
            let step = t[1] - t[0]; let n = t.len();
            if yhi0 > 0.0 && t[n - 1] - yhi0 < 0.02 * (t[n - 1] - t[0]) { t.push(t[n - 1] + step); }
        }
        if !zero_based && t.len() >= 2 {
            // lines/scatter: keep marks off the frame; add a step only when data touches the first/last tick
            let step = t[1] - t[0]; let n = t.len(); let span = t[n - 1] - t[0];
            if t[n - 1] - yhi0 < 0.015 * span { t.push(t[n - 1] + step); }
            let has_box = model.series.iter().any(|s| s.kind == "box");
            if ylo0 - t[0] < 0.015 * span && !(has_box && ylo0 >= 0.0) { t.insert(0, t[0] - step); }
        }
        let l = ticks::format_ticks(&t);
        (t[0].min(ylo0), t[t.len() - 1].max(yhi0), t, l)
    };
    // legend entries
    let mut entries: Vec<Entry> = Vec::new();
    if has_legend { for s in model.series.iter() { if drawable(s) { entries.push(Entry { label: s.label.clone(), color: s.color, kind: s.kind.clone() }); } } }
    let ls = 12.0;
    let ymaxw = ylabels.iter().fold(0.0f64, |m, l| m.max(fonts.width(l, ls, false)));
    let left = pad + if sp.ylabel.is_empty() { 0.0 } else { 20.0 } + ymaxw + 10.0;
    let right = pad + 4.0;
    let x0 = left.round(); let x1 = (w - right).round();
    // x ticks
    let ncat = model.cats.len();
    let xcat = model.cat_mode;
    let (xlo, xhi) = (xlo0, xhi0);
    let (mut xticks, mut xlabels): (Vec<f64>, Vec<String>);
    let mut rot = sp.xrot.unwrap_or(0.0);
    let mut thin = 1usize;
    let pw = x1 - x0;
    if xcat {
        xticks = (0..ncat).map(|i| i as f64).collect();
        xlabels = model.cats.clone();
    } else if sp.xlog {
        xticks = ticks::log_ticks(xlo, xhi); xlabels = xticks.iter().map(|&v| ticks::log_label(v)).collect();
    } else if model.time {
        let mut target = ((pw / 80.0) as usize).max(3).min(12);
        loop {
            let (t, l) = ticks::time_ticks(xlo, xhi, target);
            xticks = t; xlabels = l;
            let mut ok = true;
            for i in 1..xticks.len() {
                let a = x0 + (xticks[i - 1] - xlo) / (xhi - xlo) * pw; let b = x0 + (xticks[i] - xlo) / (xhi - xlo) * pw;
                if b - a < fonts.width(&xlabels[i], ls, false) * 0.5 + fonts.width(&xlabels[i - 1], ls, false) * 0.5 + 14.0 { ok = false; break; }
            }
            if ok || target <= 2 { break; }
            target -= 1;
        }
        if xticks.is_empty() { xticks = vec![xlo, xhi]; xlabels = vec![ticks::fmt_date(xlo), ticks::fmt_date(xhi)]; }
    } else {
        let mut target = ((pw / 90.0) as usize).max(3).min(11);
        loop {
            xticks = ticks::ticks(xlo, xhi, target, false);
            xlabels = ticks::format_ticks(&xticks);
            let mut ok = true;
            for i in 1..xticks.len() {
                let a = x0 + (xticks[i - 1] - xlo) / (xhi - xlo) * pw; let b = x0 + (xticks[i] - xlo) / (xhi - xlo) * pw;
                if b - a < fonts.width(&xlabels[i], ls, false) * 0.5 + fonts.width(&xlabels[i - 1], ls, false) * 0.5 + 10.0 { ok = false; break; }
            }
            if ok || target <= 2 { break; }
            target -= 1;
        }
        if xticks.is_empty() { xticks = vec![xlo, xhi]; xlabels = ticks::format_ticks(&xticks); }
    }
    let maxw = xlabels.iter().fold(0.0f64, |m, l| m.max(fonts.width(l, ls, false)));
    if xcat && ncat > 1 {
        let slot = pw / ncat as f64;
        if sp.xrot.is_none() && maxw + 8.0 > slot {
            if slot >= 20.0 { rot = 45.0; diags.push(Diag::note(&format!("x labels rotated 45 degrees because {} labels did not fit horizontally", ncat))); }
        }
        let need = if rot.abs() > 60.0 { 15.0 } else if rot != 0.0 { 15.0 / (rot.abs().to_radians().sin()) } else { maxw + 8.0 };
        let need = if rot == 0.0 { need } else { need.max(15.0) };
        if slot < need { thin = (need / slot).ceil() as usize; }
        if thin > 1 {
            diags.push(Diag::warn(0, 0, &format!("{} x labels do not fit; showing every {}th", ncat, thin), "plot fewer categories (top N + other), use a wider `size`, or use a numeric x axis"));
        }
    }
    let tickblock = 8.0 + if rot == 0.0 { 14.0 } else { maxw * rot.abs().to_radians().sin() + 12.0 * rot.abs().to_radians().cos() + 2.0 };
    let bottom = pad + if sp.xlabel.is_empty() { 0.0 } else { 22.0 } + tickblock;
    // title + legend blocks
    let mut top = pad;
    if !sp.title.is_empty() { top += 22.0; }
    if !sp.subtitle.is_empty() { top += 20.0; }
    if !sp.title.is_empty() || !sp.subtitle.is_empty() { top += 14.0; }
    // legend geometry
    let sw = 18.0;
    let leg_rows: Vec<(f64, f64, usize)>; // out-mode positions (x, y, entry)
    let mut out_h = 0.0;
    let mut tmp: Vec<(f64, f64, usize)> = Vec::new();
    if mode == LegendMode::Out && !entries.is_empty() {
        let mut cx = x0; let mut cy = 0.0;
        for (i, e) in entries.iter().enumerate() {
            let iw = sw + 6.0 + fonts.width(&e.label, ls, false) + 18.0;
            if cx + iw > x1 + 10.0 && cx > x0 { cx = x0; cy += 20.0; }
            tmp.push((cx, cy, i));
            cx += iw;
        }
        out_h = cy + 20.0 + 6.0;
    }
    leg_rows = tmp;
    let legend_top = top;
    top += out_h;
    let y0 = top.round(); let y1 = (h - bottom).round();
    let ph = y1 - y0;
    let xm = |v: f64| -> f64 { if sp.xlog { x0 + (v.log10() - xlo.log10()) / (xhi.log10() - xlo.log10()) * pw } else { x0 + (v - xlo) / (xhi - xlo) * pw } };
    let ym = |v: f64| -> f64 { if sp.ylog { y1 - (v.log10() - ylo.log10()) / (yhi.log10() - ylo.log10()) * ph } else { y1 - (v - ylo) / (yhi - ylo) * ph } };
    let _ = xnice;

    // ---- title
    if !sp.title.is_empty() { pt.text(pad, pad + 16.0, &sp.title, 18.0, 0, 0.0, th.text, true, 1); }
    if !sp.subtitle.is_empty() { pt.text(pad, pad + if sp.title.is_empty() { 14.0 } else { 38.0 }, &sp.subtitle, 13.0, 0, 0.0, th.muted, false, 2); }
    // ---- grid and axes
    let scatter_grid = model.series.iter().any(|s| s.kind == "scatter");
    if sp.grid {
        for &t in yticks.iter() {
            let y = ym(t).round() + 0.5;
            if y < y0 - 0.5 || y > y1 + 0.5 { continue; }
            pt.line(vec![(x0, y), (x1, y)], th.grid, 1.0, 1.0);
        }
        if scatter_grid && !xcat {
            for &t in xticks.iter() { let x = xm(t).round() + 0.5; pt.line(vec![(x, y0), (x, y1)], th.grid, 1.0, 1.0); }
        }
    }
    // zero line for data crossing zero
    if ylo < 0.0 && yhi > 0.0 && !sp.ylog { let y = ym(0.0).round() + 0.5; pt.line(vec![(x0, y), (x1, y)], th.axis, 1.0, 1.0); }
    pt.line(vec![(x0, y1 + 0.5), (x1, y1 + 0.5)], th.axis, 1.0, 1.0);
    // ---- series
    let mut probes: Vec<(f64, f64)> = Vec::new();
    pt.items.push(Item::Clip(Some([x0 - 1.0, y0 - 6.0, x1 + 1.0, y1 + 1.0])));
    let nser = model.series.len();
    let _ = nser;
    for s in model.series.iter() {
        if !drawable(s) { continue; }
        match s.kind.as_str() {
            "line" | "area" => {
                let pts: Vec<(f64, f64)> = (0..s.xs.len()).map(|i| (xm(s.xs[i]), ym(s.ys[i]))).collect();
                let segs = seg_points(&pts);
                if s.kind == "area" {
                    let alpha = s.alpha.unwrap_or(if s.stack { 0.88 } else { 0.22 });
                    for seg in segs.iter() {
                        let mut poly: Vec<(f64, f64)> = seg.clone();
                        // lower boundary: baseline y0 per point
                        let mut idx: Vec<usize> = Vec::new();
                        for i in 0..s.xs.len() { if pts[i].0.is_finite() && pts[i].1.is_finite() && seg.iter().any(|p| p.0 == pts[i].0 && p.1 == pts[i].1) { idx.push(i); } }
                        for &i in idx.iter().rev() { poly.push((pts[i].0, ym(s.y0[i].max(if sp.ylog { ylo } else { f64::MIN })))); }
                        pt.items.push(Item::Poly { pts: poly, fill: Some((s.color, alpha)), stroke: if s.stack { Some((th.bg, 1.0)) } else { None } });
                        if !s.stack { pt.line(seg.clone(), s.color, s.width, 1.0); }
                    }
                } else {
                    for seg in segs.iter() {
                        let mut path = seg.clone();
                        if let Some(d) = None::<(f64, f64)> { let _ = d; }
                        if s.dash { pt.items.push(Item::Line { pts: path.clone(), color: s.color, width: s.width, alpha: s.alpha.unwrap_or(1.0), dash: Some((7.0, 4.0)) }); }
                        else { pt.line(std::mem::take(&mut path), s.color, s.width, s.alpha.unwrap_or(1.0)); }
                    }
                    let nv = pts.iter().filter(|p| p.0.is_finite() && p.1.is_finite()).count();
                    let marks = s.marker.unwrap_or(nv <= 24);
                    if marks { for p in pts.iter() { if p.0.is_finite() && p.1.is_finite() { pt.items.push(Item::Circle { x: p.0, y: p.1, r: 3.6, fill: Some((s.color, 1.0)), stroke: Some((th.bg, 1.6)) }); } } }
                }
                for seg in segs.iter() { for k in 0..seg.len() {
                    probes.push(seg[k]);
                    if k + 1 < seg.len() {
                        let (a, b) = (seg[k], seg[k + 1]);
                        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                        let steps = (len / 4.0) as usize;
                        for t in 1..steps { let f = t as f64 / steps as f64; probes.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)); }
                    }
                } }
            }
            "scatter" => {
                let n = s.ys.len();
                let alpha = s.alpha.unwrap_or(if n > 3000 { 0.35 } else if n > 400 { 0.55 } else { 0.85 });
                let r = (s.size / 2.0).max(1.0).min(30.0) * if n > 3000 { 0.6 } else { 1.0 };
                let ring = if n <= 600 { Some((th.bg, 1.0)) } else { None };
                for i in 0..n {
                    if !(s.xs[i].is_finite() && s.ys[i].is_finite()) { continue; }
                    let (px, py) = (xm(s.xs[i]), ym(s.ys[i]));
                    if px < x0 - r || px > x1 + r || py < y0 - r || py > y1 + r { continue; }
                    pt.items.push(Item::Circle { x: px, y: py, r, fill: Some((s.color, alpha)), stroke: ring });
                    probes.push((px, py));
                }
            }
            "box" => {
                let cw = pw / ncat.max(1) as f64;
                let k = s.nslots as f64;
                let gw = (cw * 0.7).min(90.0 * k);
                let gap = if k > 1.0 { 4.0 } else { 0.0 };
                let bw = (gw - gap * (k - 1.0)) / k;
                let fillc = s.alpha.unwrap_or(0.32);
                for b in s.boxes.iter() {
                    let cx = xm(b.x);
                    let bx0 = cx - gw / 2.0 + s.slot as f64 * (bw + gap);
                    let mid = bx0 + bw / 2.0;
                    let (yq1, yq3, ymed, ylo_w, yhi_w) = (ym(b.q1), ym(b.q3), ym(b.med), ym(b.lo), ym(b.hi));
                    pt.line(vec![(mid, yq3), (mid, yhi_w)], s.color, 1.6, 1.0);
                    pt.line(vec![(mid, yq1), (mid, ylo_w)], s.color, 1.6, 1.0);
                    let cap = bw * 0.28;
                    pt.line(vec![(mid - cap, yhi_w), (mid + cap, yhi_w)], s.color, 1.6, 1.0);
                    pt.line(vec![(mid - cap, ylo_w), (mid + cap, ylo_w)], s.color, 1.6, 1.0);
                    pt.items.push(Item::Poly { pts: vec![(bx0, yq1), (bx0, yq3), (bx0 + bw, yq3), (bx0 + bw, yq1)], fill: Some((s.color, fillc)), stroke: Some((s.color, 1.6)) });
                    pt.line(vec![(bx0, ymed), (bx0 + bw, ymed)], s.color, 3.0, 1.0);
                    for &o in b.out.iter() { pt.items.push(Item::Circle { x: mid, y: ym(o), r: 3.2, fill: None, stroke: Some((s.color, 1.5)) }); probes.push((mid, ym(o))); }
                    let mut yy = yq3.min(yq1); while yy < yq3.max(yq1) { let mut xx = bx0; while xx < bx0 + bw { probes.push((xx, yy)); xx += 8.0; } yy += 8.0; }
                    let mut yy = yhi_w.min(ylo_w); while yy < yhi_w.max(ylo_w) { probes.push((mid, yy)); yy += 6.0; }
                }
            }
            "bar" | "hist" => {
                if s.kind == "hist" {
                    let multi = model.series.iter().filter(|q| q.kind == "hist").count() > 1;
                    let alpha = s.alpha.unwrap_or(if multi { 0.55 } else { 0.92 });
                    for i in 0..s.ys.len() {
                        let (a, b) = (xm(s.xs[i]), xm(s.xs[i + 1]));
                        let ytop = ym(s.ys[i]); let yb = ym(if sp.ylog { ylo } else { 0.0f64.max(ylo) });
                        if s.ys[i] <= 0.0 { continue; }
                        pt.items.push(Item::Rect { x: a + 0.5, y: ytop, w: (b - a - 1.0).max(0.5), h: yb - ytop, fill: s.color, alpha });
                        let mut yy = ytop; while yy < yb { let mut xx = a; while xx < b { probes.push((xx, yy)); xx += 8.0; } yy += 8.0; }
                    }
                } else {
                    let cw = pw / ncat.max(1) as f64;
                    let gw = cw * 0.74;
                    let k = s.nslots as f64;
                    let gap = if k > 1.0 { 2.0 } else { 0.0 };
                    let bw = (gw - gap * (k - 1.0)) / k;
                    for i in 0..s.ys.len() {
                        if !s.ys[i].is_finite() { continue; }
                        let cx = xm(s.xs[i]);
                        let bx0 = cx - gw / 2.0 + s.slot as f64 * (bw + gap);
                        let yb = ym(if s.stack { s.y0[i] } else if sp.ylog { ylo } else { 0.0 });
                        let yt = ym(s.ys[i]);
                        if (yb - yt).abs() < 0.01 { continue; }
                        let alpha = s.alpha.unwrap_or(1.0);
                        if s.stack { pt.items.push(Item::Poly { pts: vec![(bx0, yb), (bx0, yt), (bx0 + bw, yt), (bx0 + bw, yb)], fill: Some((s.color, alpha)), stroke: Some((th.bg, 1.0)) }); }
                        else { pt.items.push(Item::Poly { pts: rounded_bar(bx0, bx0 + bw, yt, yb, 3.0), fill: Some((s.color, alpha)), stroke: None }); }
                        let (ya, yc) = if yt < yb { (yt, yb) } else { (yb, yt) };
                        let mut yy = ya; while yy < yc { let mut xx = bx0; while xx < bx0 + bw { probes.push((xx, yy)); xx += 8.0; } yy += 8.0; }
                    }
                }
            }
            _ => {}
        }
    }
    pt.items.push(Item::Clip(None));

    // ---- tick labels
    for (i, &t) in yticks.iter().enumerate() {
        let y = ym(t);
        if y < y0 - 1.0 || y > y1 + 1.0 { continue; }
        pt.text(x0 - 8.0, y + ls * 0.35, &ylabels[i], ls, 2, 0.0, th.muted, false, 10);
    }
    let mut shown = 0usize;
    for (i, &t) in xticks.iter().enumerate() {
        let x = xm(t);
        if x < x0 - 1.0 || x > x1 + 1.0 { continue; }
        if xcat && thin > 1 && i % thin != 0 { continue; }
        shown += 1;
        let xt = x.round() + 0.5;
        pt.line(vec![(xt, y1 + 1.0), (xt, y1 + 5.0)], th.axis, 1.0, 1.0);
        if rot == 0.0 { pt.text(x, y1 + 8.0 + 11.0, &xlabels[i], ls, 1, 0.0, th.muted, false, 11); }
        else { pt.text(x + 3.0, y1 + 14.0, &xlabels[i], ls, 2, rot, th.muted, false, 11); }
    }
    let _ = shown;
    if !sp.xlabel.is_empty() { pt.text((x0 + x1) / 2.0, h - pad + 1.0, &sp.xlabel, 13.0, 1, 0.0, th.text, false, 12); }
    if !sp.ylabel.is_empty() { pt.text(pad + 9.0, (y0 + y1) / 2.0, &sp.ylabel, 13.0, 1, 90.0, th.text, false, 13); }

    // ---- legend
    let mut hits = 0usize;
    let mut chosen = String::from("none");
    if !entries.is_empty() {
        match &mode {
            LegendMode::Out => {
                chosen = "out".to_string();
                for &(cx, cy, i) in leg_rows.iter() { legend_item(&mut pt, th, &entries[i], cx, legend_top + cy + 10.0, ls, sw); }
            }
            LegendMode::In(pos) => {
                let maxl = entries.iter().fold(0.0f64, |m, e| m.max(fonts.width(&e.label, ls, false)));
                let bw = 10.0 + sw + 6.0 + maxl + 10.0;
                let bh = 8.0 + entries.len() as f64 * 19.0 + 2.0;
                let cands: Vec<&str> = if pos == "auto" { vec!["tr", "tl", "br", "bl"] } else { vec![pos.as_str()] };
                let mut best: Option<(usize, &str)> = None;
                for c in cands.iter() {
                    let (bx, by) = legend_xy(c, x0, x1, y0, y1, bw, bh);
                    let n = probes.iter().filter(|p| p.0 >= bx - 6.0 && p.0 <= bx + bw + 6.0 && p.1 >= by - 6.0 && p.1 <= by + bh + 6.0).count();
                    if best.map(|b| n < b.0).unwrap_or(true) { best = Some((n, c)); }
                }
                let (n, c) = best.unwrap_or((0, "tr"));
                hits = n; chosen = c.to_string();
                let (bx, by) = legend_xy(c, x0, x1, y0, y1, bw, bh);
                pt.items.push(Item::Rect { x: bx, y: by, w: bw, h: bh, fill: th.bg, alpha: 0.9 });
                pt.items.push(Item::Poly { pts: vec![(bx, by), (bx + bw, by), (bx + bw, by + bh), (bx, by + bh)], fill: None, stroke: Some((th.grid, 1.0)) });
                for (i, e) in entries.iter().enumerate() { legend_item(&mut pt, th, e, bx + 10.0, by + 14.0 + i as f64 * 19.0, ls, sw); }
            }
        }
    }

    // ---- checks on text boxes
    check_text(&pt.boxes, w, h, &mut diags);
    check_colors(model, sp, th, &mut diags);
    check_limits(model, sp, &mut diags);
    if xcat && ncat > 40 && model.series.iter().any(|s| s.kind == "bar") {
        diags.push(Diag::warn(0, 0, &format!("{} bar categories are too many to read", ncat), "plot the top 10-20 and group the rest as `other`, or use a histogram/line"));
    }
    let axis_x = Axis { kind: if xcat { "categorical" } else if model.time { "time" } else if sp.xlog { "log" } else { "numeric" }.to_string(), lo: xlo, hi: xhi, ticks: xticks, labels: xlabels, log: sp.xlog };
    let axis_y = Axis { kind: if sp.ylog { "log" } else { "numeric" }.to_string(), lo: ylo, hi: yhi, ticks: yticks, labels: ylabels, log: sp.ylog };
    let desc = describe(model, sp);
    let scene = Scene { w, h, bg: th.bg, boost: th.text_boost, items: pt.items, desc };
    Output { scene, diags, layout: Layout { plot: [x0, y0, x1, y1], x: axis_x, y: axis_y, legend: chosen, legend_hits: hits } }
}

fn legend_xy(pos: &str, x0: f64, x1: f64, y0: f64, y1: f64, bw: f64, bh: f64) -> (f64, f64) {
    let m = 10.0;
    let bx = if pos == "tl" || pos == "bl" { x0 + m } else { x1 - m - bw };
    let by = if pos == "tl" || pos == "tr" { y0 + m } else { y1 - m - bh };
    (bx, by)
}

fn legend_item(pt: &mut Painter, th: &Theme, e: &Entry, x: f64, y: f64, ls: f64, sw: f64) {
    match e.kind.as_str() {
        "line" => { pt.line(vec![(x, y), (x + sw, y)], e.color, 2.0, 1.0); pt.items.push(Item::Circle { x: x + sw / 2.0, y, r: 3.2, fill: Some((e.color, 1.0)), stroke: Some((th.bg, 1.2)) }); }
        "scatter" => pt.items.push(Item::Circle { x: x + sw / 2.0, y, r: 4.0, fill: Some((e.color, 0.9)), stroke: None }),
        _ => pt.items.push(Item::Rect { x: x + 2.0, y: y - 5.0, w: sw - 4.0, h: 10.0, fill: e.color, alpha: 1.0 }),
    }
    pt.text(x + sw + 6.0, y + ls * 0.35, &e.label, ls, 0, 0.0, th.text, false, 20);
}

fn check_text(boxes: &Vec<TB>, w: f64, h: f64, ds: &mut Vec<Diag>) {
    let mut clipped = 0;
    for b in boxes.iter() {
        if (b.x0 < -0.5 || b.y0 < -0.5 || b.x1 > w + 0.5 || b.y1 > h + 0.5) && clipped < 3 {
            clipped += 1;
            let side = if b.x0 < 0.0 { "left" } else if b.x1 > w { "right" } else if b.y0 < 0.0 { "top" } else { "bottom" };
            ds.push(Diag::warn(0, 0, &format!("label `{}` is clipped at the {} edge of the image", b.s, side), "shorten the text or increase `size`"));
        }
    }
    let mut found = 0;
    for i in 0..boxes.len() {
        for j in i + 1..boxes.len() {
            let (a, b) = (&boxes[i], &boxes[j]);
            if a.group == b.group && a.group != 11 && a.group != 10 { continue; }
            if a.rot && b.rot { continue; }
            let ox = a.x1.min(b.x1) - a.x0.max(b.x0);
            let oy = a.y1.min(b.y1) - a.y0.max(b.y0);
            if ox > 1.5 && oy > 2.0 && found < 3 {
                found += 1;
                ds.push(Diag::warn(0, 0, &format!("labels `{}` and `{}` overlap", a.s, b.s), "shorten the labels, use `xrot 45`, a wider `size`, or fewer categories"));
            }
        }
    }
}

fn check_colors(model: &Model, sp: &Spec, th: &Theme, ds: &mut Vec<Diag>) {
    let ser: Vec<&Series> = model.series.iter().filter(|s| drawable(s)).collect();
    let auto_n = ser.iter().filter(|s| !s.user_color).count();
    if auto_n > 8 {
        ds.push(Diag::warn(0, 0, &format!("{} series but the palette has only 8 distinguishable colors; colors repeat after the 8th", ser.len()),
            "plot the 7 most important series and merge the rest into `other`, or split into several charts"));
    }
    let all_pairs = ser.iter().any(|s| s.kind == "scatter");
    let kinds = ["protanopia", "deuteranopia", "tritanopia"];
    let mut reported = 0;
    for i in 0..ser.len() {
        let c = ser[i].color;
        let cr = color::contrast(c, th.bg);
        if ser[i].user_color && cr < 1.6 && reported < 3 {
            reported += 1;
            ds.push(Diag::warn(ser[i].line, 1, &format!("series `{}` color {} is almost invisible on the {} background (contrast {:.1}:1)", ser[i].label, color::to_hex(c), th.name, cr), "pick a darker or more saturated color, or another theme"));
        }
        for j in i + 1..ser.len() {
            if !all_pairs && j != i + 1 { continue; }
            if ser[i].kind == "hist" && ser[j].kind == "hist" && false { continue; }
            let (d, k) = color::cvd_gap(c, ser[j].color);
            if d < 6.0 && reported < 3 {
                reported += 1;
                let _ = sp;
                ds.push(Diag::warn(ser[j].line, 1, &format!("series `{}` and `{}` look alike with {} (color difference {:.1}, needs 6+)", ser[i].label, ser[j].label, kinds[k], d),
                    "change `color=` of one series (blue/orange pairs are safest), or vary `dash=1` / `marker=1`"));
            }
        }
    }
}

fn check_limits(model: &Model, sp: &Spec, ds: &mut Vec<Diag>) {
    if sp.xlim.is_none() && sp.ylim.is_none() { return; }
    let mut total = 0; let mut inside = 0;
    for s in model.series.iter() {
        let mut t = 0; let mut ins = 0;
        for i in 0..s.ys.len() {
            let y = s.ys[i];
            let x = if s.kind == "hist" { (s.xs[i] + s.xs[i + 1]) * 0.5 } else { s.xs[i] };
            if !(x.is_finite() && y.is_finite()) { continue; }
            t += 1;
            let okx = sp.xlim.map(|(a, b)| x >= a && x <= b).unwrap_or(true);
            let oky = sp.ylim.map(|(a, b)| y >= a && y <= b).unwrap_or(true);
            if okx && oky { ins += 1; }
        }
        total += t; inside += ins;
        if t > 0 && ins == 0 {
            let xr = s.xs.iter().cloned().filter(|v| v.is_finite()).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
            let yr = s.ys.iter().cloned().filter(|v| v.is_finite()).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
            ds.push(Diag::warn(if sp.lim_line > 0 { sp.lim_line } else { s.line }, 1, &format!("all {} points of series `{}` fall outside the axes (data: x {}..{}, y {}..{})", t, s.label, ticks::fmt_g(xr.0), ticks::fmt_g(xr.1), ticks::fmt_g(yr.0), ticks::fmt_g(yr.1)),
                "remove xlim/ylim or set them to cover the data range"));
        }
    }
    if total > 0 && inside == 0 && model.series.len() > 1 {
        ds.push(Diag::warn(sp.lim_line, 1, "no data point at all lies inside the axis limits", "remove xlim/ylim or set them to cover the data"));
    }
}

fn describe(model: &Model, sp: &Spec) -> String {
    let mut d = if sp.title.is_empty() { "Chart".to_string() } else { sp.title.clone() };
    if let Some(h) = &model.heat { d.push_str(&format!(": heatmap {} by {}", h.yl.len(), h.xl.len())); return d; }
    let kinds: Vec<String> = model.series.iter().map(|s| format!("{} {}", s.kind, s.label)).collect();
    d.push_str(": ");
    d.push_str(&kinds.join(", "));
    d
}

fn draw_heat(hm: &Heat, sp: &Spec, th: &Theme, fonts: &Fonts) -> Output {
    let (w, h) = (sp.w as f64, sp.h as f64);
    let pad = 16.0; let ls = 12.0;
    let mut pt = Painter { items: Vec::new(), boxes: Vec::new(), fonts };
    let mut diags: Vec<Diag> = Vec::new();
    let nx = hm.xl.len(); let ny = hm.yl.len();
    let finite: Vec<f64> = hm.v.iter().cloned().filter(|v| v.is_finite()).collect();
    if finite.is_empty() { diags.push(Diag::err(hm.line, 1, "heatmap has no numeric z values", "check the z column")); }
    let (mut lo, mut hi) = (finite.iter().cloned().fold(f64::MAX, f64::min), finite.iter().cloned().fold(f64::MIN, f64::max));
    if lo > hi { lo = 0.0; hi = 1.0; }
    if hm.diverging { let m = lo.abs().max(hi.abs()); lo = -m; hi = m; }
    if hi - lo < 1e-12 { hi = lo + 1.0; }
    let cb_t = ticks::ticks(lo, hi, 5, false);
    let cb_l = ticks::format_ticks(&cb_t);
    let cbw = cb_l.iter().fold(0.0f64, |m, l| m.max(fonts.width(l, 11.0, false)));
    let ymaxw = hm.yl.iter().fold(0.0f64, |m, l| m.max(fonts.width(l, ls, false)));
    let left = pad + if sp.ylabel.is_empty() { 0.0 } else { 20.0 } + ymaxw + 10.0;
    let right = pad + 14.0 + 10.0 + cbw + 10.0;
    let mut top = pad;
    if !sp.title.is_empty() { top += 22.0; }
    if !sp.subtitle.is_empty() { top += 20.0; }
    if !sp.title.is_empty() || !sp.subtitle.is_empty() { top += 14.0; }
    let (x0, x1) = (left.round(), (w - right).round());
    let cw = (x1 - x0) / nx as f64;
    let maxw = hm.xl.iter().fold(0.0f64, |m, l| m.max(fonts.width(l, ls, false)));
    let rot = if maxw + 6.0 > cw { 45.0 } else { 0.0 };
    let tickblock = 8.0 + if rot == 0.0 { 14.0 } else { maxw * 0.7071 + 10.0 };
    let bottom = pad + if sp.xlabel.is_empty() { 0.0 } else { 22.0 } + tickblock;
    let (y0, y1) = (top.round(), (h - bottom).round());
    let ch = (y1 - y0) / ny as f64;
    if !sp.title.is_empty() { pt.text(pad, pad + 16.0, &sp.title, 18.0, 0, 0.0, th.text, true, 1); }
    if !sp.subtitle.is_empty() { pt.text(pad, pad + if sp.title.is_empty() { 14.0 } else { 38.0 }, &sp.subtitle, 13.0, 0, 0.0, th.muted, false, 2); }
    let colorf = |v: f64| -> Color { let t = (v - lo) / (hi - lo); if hm.diverging { color::diverging(th, t) } else { color::ramp(&th.seq, t) } };
    let gap = if cw > 14.0 && ch > 14.0 { 1.0 } else { 0.0 };
    let show_labels = hm.labels.unwrap_or(nx * ny <= 144 && cw >= 34.0 && ch >= 18.0);
    for r in 0..ny { for c in 0..nx {
        let v = hm.v[r * nx + c];
        let (cx, cy) = (x0 + c as f64 * cw, y0 + r as f64 * ch);
        if !v.is_finite() {
            pt.items.push(Item::Rect { x: cx + gap, y: cy + gap, w: cw - 2.0 * gap, h: ch - 2.0 * gap, fill: th.grid, alpha: 0.5 });
            continue;
        }
        let col = colorf(v);
        pt.items.push(Item::Rect { x: cx + gap * 0.5, y: cy + gap * 0.5, w: cw - gap, h: ch - gap, fill: col, alpha: 1.0 });
        if show_labels {
            let s = ticks::fmt_g(v);
            pt.text(cx + cw / 2.0, cy + ch / 2.0 + ls * 0.35, &s, 11.0, 1, 0.0, color::text_on(col), false, 99);
        }
    } }
    for c in 0..nx {
        let x = x0 + (c as f64 + 0.5) * cw;
        if rot == 0.0 { pt.text(x, y1 + 19.0, &hm.xl[c], ls, 1, 0.0, th.muted, false, 11); } else { pt.text(x + 3.0, y1 + 14.0, &hm.xl[c], ls, 2, rot, th.muted, false, 11); }
    }
    for r in 0..ny { pt.text(x0 - 8.0, y0 + (r as f64 + 0.5) * ch + ls * 0.35, &hm.yl[r], ls, 2, 0.0, th.muted, false, 10); }
    if !sp.xlabel.is_empty() { pt.text((x0 + x1) / 2.0, h - pad + 1.0, &sp.xlabel, 13.0, 1, 0.0, th.text, false, 12); }
    if !sp.ylabel.is_empty() { pt.text(pad + 9.0, (y0 + y1) / 2.0, &sp.ylabel, 13.0, 1, 90.0, th.text, false, 13); }
    // colorbar
    let bx = x1 + 18.0;
    let steps = ((y1 - y0) / 2.0) as usize;
    for i in 0..steps {
        let t = 1.0 - (i as f64 + 0.5) / steps as f64;
        pt.items.push(Item::Rect { x: bx, y: y0 + i as f64 * 2.0, w: 14.0, h: 2.0, fill: colorf(lo + t * (hi - lo)), alpha: 1.0 });
    }
    for (i, &t) in cb_t.iter().enumerate() {
        let y = y1 - (t - lo) / (hi - lo) * (y1 - y0);
        pt.line(vec![(bx + 14.0, y), (bx + 18.0, y)], th.axis, 1.0, 1.0);
        pt.text(bx + 22.0, y + 4.0, &cb_l[i], 11.0, 0, 0.0, th.muted, false, 30);
    }
    if nx * ny > 2500 { diags.push(Diag::warn(hm.line, 1, &format!("{} heatmap cells are too many to read", nx * ny), "aggregate or bin the data first")); }
    if hm.v.iter().any(|v| !v.is_finite()) { diags.push(Diag::warn(hm.line, 1, &format!("{} heatmap cells have no value (drawn as grey)", hm.v.iter().filter(|v| !v.is_finite()).count()), "fill missing combinations if they should be 0")); }
    check_text(&pt.boxes, w, h, &mut diags);
    let desc = describe_heat(hm, sp);
    let xs: Vec<f64> = (0..nx).map(|i| i as f64).collect();
    let ys: Vec<f64> = cb_t.clone();
    let scene = Scene { w, h, bg: th.bg, boost: th.text_boost, items: pt.items, desc };
    Output { scene, diags, layout: Layout { plot: [x0, y0, x1, y1],
        x: Axis { kind: "categorical".into(), lo: -0.5, hi: nx as f64 - 0.5, ticks: xs, labels: hm.xl.clone(), log: false },
        y: Axis { kind: "colorbar".into(), lo, hi, ticks: ys, labels: cb_l, log: false }, legend: "colorbar".into(), legend_hits: 0 } }
}

fn describe_heat(hm: &Heat, sp: &Spec) -> String {
    format!("{}: heatmap {} rows by {} columns", if sp.title.is_empty() { "Chart" } else { &sp.title }, hm.yl.len(), hm.xl.len())
}
