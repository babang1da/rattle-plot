// Colors, themes, OKLab / color-vision-deficiency math.
use crate::raster::Color;

pub struct Theme {
    pub name: &'static str,
    pub bg: Color,
    pub text: Color,
    pub muted: Color,
    pub grid: Color,
    pub axis: Color,
    pub palette: [Color; 8],
    pub seq: [Color; 9],   // light -> dark ramp for heatmaps
    pub div_lo: Color, pub div_mid: Color, pub div_hi: Color,
    pub text_boost: f64,
}

pub fn hex(s: &str) -> Option<Color> {
    let t = s.trim_start_matches('#');
    if t.len() == 3 {
        let mut c = [0u8; 3];
        for (i, ch) in t.chars().enumerate() { let d = ch.to_digit(16)? as u8; c[i] = d * 17; }
        return Some(c);
    }
    if t.len() != 6 { return None; }
    let v = u32::from_str_radix(t, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

pub fn to_hex(c: Color) -> String { format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]) }

fn h(s: &str) -> Color { hex(s).unwrap_or([0, 0, 0]) }

pub fn theme(name: &str) -> Option<Theme> {
    match name {
        // Categorical order and ramps follow the validated reference palette (see docs/DESIGN.md).
        "light" => Some(Theme {
            name: "light", bg: h("#ffffff"), text: h("#191919"), muted: h("#5c5c5c"), grid: h("#e9e9ec"), axis: h("#b8b8be"),
            palette: [h("#257de0"), h("#f47230"), h("#00b894"), h("#f2a600"), h("#ee7fac"), h("#008a17"), h("#6a4ce2"), h("#ec4647")],
            seq: [h("#e4effc"), h("#cce3fd"), h("#9dc8f7"), h("#6aabf1"), h("#338ced"), h("#2370cd"), h("#1757ac"), h("#0f4a96"), h("#0e3d7e")],
            div_lo: h("#1b64be"), div_mid: h("#efefef"), div_hi: h("#d93a3b"), text_boost: 0.85,
        }),
        "dark" => Some(Theme {
            name: "dark", bg: h("#14161a"), text: h("#efefef"), muted: h("#9c9c9c"), grid: h("#2a2d33"), axis: h("#4a4d55"),
            palette: [h("#338ced"), h("#e76624"), h("#00a888"), h("#d28e05"), h("#e24d8b"), h("#0aac23"), h("#9887ef"), h("#eb6263")],
            seq: [h("#16263a"), h("#0e3d7e"), h("#0f4a96"), h("#1757ac"), h("#1b64be"), h("#2370cd"), h("#338ced"), h("#6aabf1"), h("#9dc8f7")],
            div_lo: h("#338ced"), div_mid: h("#383838"), div_hi: h("#eb6263"), text_boost: 1.0,
        }),
        "paper" => Some(Theme {
            name: "paper", bg: h("#faf6ee"), text: h("#2b2620"), muted: h("#6f665a"), grid: h("#e8e0d0"), axis: h("#b9ad98"),
            palette: [h("#1f6f8b"), h("#d1603d"), h("#4c9a62"), h("#e0a526"), h("#a8527a"), h("#6a5acd"), h("#8c6d46"), h("#c0392b")],
            seq: [h("#f1ece0"), h("#dbe8e8"), h("#b4d3d9"), h("#8ab9c5"), h("#5e9fb2"), h("#3d869e"), h("#1f6f8b"), h("#175a73"), h("#10455a")],
            div_lo: h("#1f6f8b"), div_mid: h("#efe9dc"), div_hi: h("#c0392b"), text_boost: 0.85,
        }),
        _ => None,
    }
}

pub fn lerp(a: Color, b: Color, t: f64) -> Color {
    let t = t.max(0.0).min(1.0);
    let mut o = [0u8; 3];
    for i in 0..3 { o[i] = (a[i] as f64 + (b[i] as f64 - a[i] as f64) * t + 0.5) as u8; }
    o
}

pub fn ramp(stops: &[Color], t: f64) -> Color {
    let t = t.max(0.0).min(1.0) * (stops.len() - 1) as f64;
    let i = (t.floor() as usize).min(stops.len() - 2);
    lerp(stops[i], stops[i + 1], t - i as f64)
}

pub fn diverging(th: &Theme, t: f64) -> Color {
    if t < 0.5 { lerp(th.div_lo, th.div_mid, t * 2.0) } else { lerp(th.div_mid, th.div_hi, (t - 0.5) * 2.0) }
}

fn lin(c: u8) -> f64 { let v = c as f64 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }

pub fn luminance(c: Color) -> f64 { 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]) }

pub fn contrast(a: Color, b: Color) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn text_on(bg: Color) -> Color {
    let (d, l) = ([25u8, 25, 25], [255u8, 255, 255]);
    if contrast(bg, d) >= contrast(bg, l) { d } else { l }
}

fn oklab(r: f64, g: f64, b: f64) -> [f64; 3] {
    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    [0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
     1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
     0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s]
}

fn lab_of_lin(v: [f64; 3]) -> [f64; 3] { oklab(v[0].max(0.0).min(1.0), v[1].max(0.0).min(1.0), v[2].max(0.0).min(1.0)) }

/// Delta E in OKLab, scaled x100.
pub fn delta_e(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() * 100.0
}

const CVD: [[[f64; 3]; 3]; 3] = [
    // Machado et al. 2009, severity 1.0: protanopia, deuteranopia, tritanopia
    [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
    [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
];
pub const CVD_NAMES: [&str; 3] = ["protanopia", "deuteranopia", "tritanopia"];

/// Perceptual position of a color as seen with vision type `kind` (0..2) or normally (3).
pub fn seen(c: Color, kind: usize) -> [f64; 3] {
    let v = [lin(c[0]), lin(c[1]), lin(c[2])];
    if kind > 2 { return lab_of_lin(v); }
    let m = &CVD[kind];
    let w = [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
             m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
             m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]];
    lab_of_lin(w)
}

/// Worst-case (smallest) color difference of two colors across the three CVD types: (delta, kind)
pub fn cvd_gap(a: Color, b: Color) -> (f64, usize) {
    let mut best = (f64::MAX, 0);
    for k in 0..3 {
        let d = delta_e(seen(a, k), seen(b, k));
        if d < best.0 { best = (d, k); }
    }
    best
}
