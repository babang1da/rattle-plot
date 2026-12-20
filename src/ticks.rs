// Nice tick generation (1-2-5 steps), tick label formatting, log ticks.

pub fn nice_num(x: f64, round: bool) -> f64 {
    if x <= 0.0 || !x.is_finite() { return 1.0; }
    let e = x.log10().floor();
    let f = x / 10f64.powf(e);
    let nf = if round {
        if f < 1.5 { 1.0 } else if f < 3.0 { 2.0 } else if f < 7.0 { 5.0 } else { 10.0 }
    } else {
        if f <= 1.0 { 1.0 } else if f <= 2.0 { 2.0 } else if f <= 5.0 { 5.0 } else { 10.0 }
    };
    nf * 10f64.powf(e)
}

/// Returns (step, first, last) such that first <= lo and last >= hi (nice bounds) when `outer`,
/// otherwise ticks strictly inside [lo, hi].
pub fn ticks(lo: f64, hi: f64, target: usize, outer: bool) -> Vec<f64> {
    let mut lo = lo; let mut hi = hi;
    if !(lo.is_finite() && hi.is_finite()) { return vec![0.0, 1.0]; }
    if hi < lo { std::mem::swap(&mut lo, &mut hi); }
    if hi - lo < 1e-300 { let d = if lo == 0.0 { 1.0 } else { lo.abs() * 0.1 }; lo -= d; hi += d; }
    let step = nice_num((hi - lo) / (target.max(2) - 1) as f64, true);
    let (a, b) = if outer { ((lo / step).floor(), (hi / step).ceil()) } else { ((lo / step - 1e-9).ceil(), (hi / step + 1e-9).floor()) };
    let mut v = Vec::new();
    let mut k = a;
    let mut guard = 0;
    while k <= b + 1e-9 && guard < 200 {
        let x = k * step;
        v.push(if x.abs() < step * 1e-9 { 0.0 } else { x });
        k += 1.0; guard += 1;
    }
    v
}

pub fn step_of(t: &[f64]) -> f64 { if t.len() >= 2 { (t[1] - t[0]).abs() } else { 1.0 } }

pub fn log_ticks(lo: f64, hi: f64) -> Vec<f64> {
    let a = lo.log10().floor() as i32; let b = hi.log10().ceil() as i32;
    let mut v = Vec::new();
    let decades = b - a;
    for e in a..=b {
        let base = 10f64.powi(e);
        if decades <= 2 {
            for m in [1.0, 2.0, 5.0] { let x = base * m; if x >= lo * 0.999 && x <= hi * 1.001 { v.push(x); } }
        } else if decades <= 6 || e % 2 == 0 {
            if base >= lo * 0.999 && base <= hi * 1.001 { v.push(base); }
        }
    }
    v
}

pub fn fmt_num(v: f64, decimals: usize) -> String {
    if v == 0.0 { return "0".to_string(); }
    let s = format!("{:.*}", decimals, v);
    if s == "-0" { "0".to_string() } else { s.replace('-', "\u{2212}") }
}

/// Format ticks consistently: same decimals, k/M/G suffix for big steps, scientific for tiny/huge.
pub fn format_ticks(t: &[f64]) -> Vec<String> {
    if t.is_empty() { return vec![]; }
    let step = step_of(t).max(1e-300);
    let maxabs = t.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if maxabs >= 1e15 || (maxabs > 0.0 && maxabs < 1e-4) {
        return t.iter().map(|&v| sci(v)).collect();
    }
    let (div, suf) = if step >= 1000.0 && maxabs >= 1e9 { (1e9, "G") } else if step >= 1000.0 && maxabs >= 1e6 { (1e6, "M") } else if step >= 1000.0 { (1e3, "k") } else { (1.0, "") };
    let st = step / div;
    let mut dec = 0usize;
    if st < 1.0 - 1e-9 { dec = ((-st.log10()).ceil() as i64).max(0) as usize; }
    // allow 2.5 style steps
    let r = (st * 10f64.powi(dec as i32)).fract();
    if r.abs() > 1e-6 && (1.0 - r).abs() > 1e-6 { dec += 1; }
    t.iter().map(|&v| format!("{}{}", fmt_num(v / div, dec.min(8)), if v == 0.0 { "" } else { suf })).collect()
}

fn sci(v: f64) -> String {
    if v == 0.0 { return "0".to_string(); }
    let e = v.abs().log10().floor() as i32;
    let m = v / 10f64.powi(e);
    let ms = format!("{:.2}", m);
    let ms = ms.trim_end_matches('0').trim_end_matches('.').to_string();
    format!("{}e{}", ms.replace('-', "\u{2212}"), e)
}

/// Compact general-purpose number formatting (for labels, summaries).
pub fn fmt_g(v: f64) -> String {
    if v.is_nan() { return "NaN".to_string(); }
    if v == 0.0 { return "0".to_string(); }
    let a = v.abs();
    if a >= 1e9 || a < 1e-3 { return sci(v); }
    let dec = if a >= 100.0 { 0 } else if a >= 10.0 { 1 } else if a >= 1.0 { 2 } else { 3 };
    let s = format!("{:.*}", dec, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    s.replace('-', "\u{2212}")
}

pub fn log_label(v: f64) -> String {
    let a = v.abs();
    if a < 1e-3 || a >= 1e12 { return sci(v); }
    if a >= 1e9 { return format!("{}B", fmt_g(v / 1e9)); }
    if a >= 1e6 { return format!("{}M", fmt_g(v / 1e6)); }
    if a >= 1000.0 { return format!("{}k", fmt_g(v / 1000.0)); }
    fmt_g(v)
}
