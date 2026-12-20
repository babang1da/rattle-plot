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

// ---- time axis: ISO dates as days since 1970-01-01 (UTC, no time zones), calendar-aware ticks

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

fn dim(y: i64, m: i64) -> i64 {
    match m { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, _ => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 } }
}

fn digits(s: &str, lo: usize, hi: usize) -> Option<i64> {
    if s.len() < lo || s.len() > hi || !s.bytes().all(|b| b.is_ascii_digit()) { return None; }
    s.parse::<i64>().ok()
}

/// Parses YYYY-MM, YYYY-MM-DD, and YYYY-MM-DD[T or space]HH:MM[:SS[.fff]][Z]. Returns days since 1970-01-01 (fractional for time of day).
pub fn parse_date(s: &str) -> Option<f64> {
    let t = s.trim();
    let t = t.strip_suffix('Z').unwrap_or(t);
    let (dpart, tpart) = match t.find(|c| c == 'T' || c == ' ') { Some(i) => (&t[..i], Some(t[i + 1..].trim())), None => (t, None) };
    let mut it = dpart.split('-');
    let y = digits(it.next()?, 4, 4)?;
    let m = digits(it.next()?, 2, 2)?;
    let d = match it.next() { Some(x) => digits(x, 2, 2)?, None => { if tpart.is_some() { return None; } 1 } };
    if it.next().is_some() || m < 1 || m > 12 || d < 1 || d > dim(y, m) { return None; }
    let mut days = days_from_civil(y, m, d) as f64;
    if let Some(tp) = tpart {
        let mut p = tp.split(':');
        let hh = digits(p.next()?, 2, 2)?;
        let mm = digits(p.next()?, 2, 2)?;
        let ss = match p.next() { Some(x) => { let x = x.split('.').next()?; digits(x, 2, 2)? } None => 0 };
        if p.next().is_some() || hh > 23 || mm > 59 || ss > 59 { return None; }
        days += (hh * 3600 + mm * 60 + ss) as f64 / 86400.0;
    }
    Some(days)
}

const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// ISO text for a day count: `2026-12-20`, or `2026-12-20T14:30[:05]` when it has a time of day.
pub fn fmt_date(x: f64) -> String {
    let secs = ((x - x.floor()) * 86400.0).round() as i64;
    let (day, secs) = if secs >= 86400 { (x.floor() as i64 + 1, 0) } else { (x.floor() as i64, secs) };
    let (y, m, d) = civil_from_days(day);
    let base = format!("{:04}-{:02}-{:02}", y, m, d);
    if secs == 0 { base } else if secs % 60 == 0 { format!("{}T{:02}:{:02}", base, secs / 3600, secs % 3600 / 60) } else { format!("{}T{:02}:{:02}:{:02}", base, secs / 3600, secs % 3600 / 60, secs % 60) }
}

fn tick_label(t: f64, first: bool, unit: u8) -> String {
    // unit: 0 seconds, 1 minutes/hours, 2 days, 3 months, 4 years
    let secs = ((t - t.floor()) * 86400.0).round() as i64;
    let (y, m, d) = civil_from_days(t.floor() as i64);
    let (hh, mm, ss) = (secs / 3600, secs % 3600 / 60, secs % 60);
    let mon = MON[(m - 1) as usize];
    match unit {
        4 => format!("{}", y),
        3 => if first || m == 1 { format!("{} {}", mon, y) } else { mon.to_string() },
        2 => if first || (m == 1 && d == 1) { format!("{} {} {}", mon, d, y) } else { format!("{} {}", mon, d) },
        _ => {
            let clock = if unit == 0 { format!("{:02}:{:02}:{:02}", hh, mm, ss) } else { format!("{:02}:{:02}", hh, mm) };
            if first { format!("{} {} {}", mon, d, clock) } else if secs == 0 { format!("{} {}", mon, d) } else { clock }
        }
    }
}

fn month_ticks(lo: f64, hi: f64, k: i64) -> Vec<f64> {
    let (y0, m0, _) = civil_from_days(lo.floor() as i64);
    let mut idx = y0 * 12 + (m0 - 1);
    idx -= idx.rem_euclid(k);
    let mut v = Vec::new();
    while v.len() < 400 {
        let (y, m) = (idx.div_euclid(12), idx.rem_euclid(12) + 1);
        let t = days_from_civil(y, m, 1) as f64;
        if t > hi + 1e-9 { break; }
        if t >= lo - 1e-9 { v.push(t); }
        idx += k;
    }
    v
}

/// Calendar-aware ticks inside [lo, hi] (days since epoch): at most `target`, at whole
/// seconds/minutes/hours/days/weeks/months/years. Returns (positions, labels).
pub fn time_ticks(lo: f64, hi: f64, target: usize) -> (Vec<f64>, Vec<String>) {
    let span = (hi - lo).max(1e-9);
    let target = target.max(2);
    let s = 1.0 / 86400.0;
    // (step in days, unit, alignment offset in days or month step)
    let steps: [(f64, u8, f64); 19] = [
        (s, 0, 0.0), (5.0 * s, 0, 0.0), (15.0 * s, 0, 0.0), (30.0 * s, 0, 0.0),
        (60.0 * s, 1, 0.0), (300.0 * s, 1, 0.0), (600.0 * s, 1, 0.0), (900.0 * s, 1, 0.0), (1800.0 * s, 1, 0.0),
        (3600.0 * s, 1, 0.0), (10800.0 * s, 1, 0.0), (21600.0 * s, 1, 0.0), (43200.0 * s, 1, 0.0),
        (1.0, 2, 0.0), (2.0, 2, 0.0), (7.0, 2, 4.0), (14.0, 2, 4.0), (0.0, 3, 1.0), (0.0, 3, 3.0)];
    let mut pos: Vec<f64> = Vec::new();
    let mut unit = 4u8;
    let mut found = false;
    for &(step, u, off) in steps.iter() {
        if u != 3 && span / step > 400.0 { continue; }
        let cand: Vec<f64> = if u == 3 { month_ticks(lo, hi, off as i64) } else {
            let mut v = Vec::new();
            let mut k = ((lo - off) / step - 1e-9).ceil();
            while k * step + off <= hi + 1e-9 && v.len() < 400 { v.push(k * step + off); k += 1.0; }
            v
        };
        if cand.len() >= 2 && cand.len() <= target { pos = cand; unit = u; found = true; break; }
    }
    if !found {
        let c6 = month_ticks(lo, hi, 6);
        if c6.len() >= 2 && c6.len() <= target { pos = c6; unit = 3; }
        else {
            let ystep = nice_num(span / 365.25 / (target - 1) as f64, true).max(1.0);
            let (y0, _, _) = civil_from_days(lo.floor() as i64);
            let (y1, _, _) = civil_from_days(hi.ceil() as i64);
            let mut y = (y0 as f64 / ystep).floor() * ystep;
            while y <= y1 as f64 {
                let t = days_from_civil(y as i64, 1, 1) as f64;
                if t >= lo - 1e-9 && t <= hi + 1e-9 { pos.push(t); }
                y += ystep;
            }
            unit = 4;
        }
    }
    let labels = pos.iter().enumerate().map(|(i, &t)| tick_label(t, i == 0, unit)).collect();
    (pos, labels)
}
