// Scene: a flat list of drawing items, rendered to SVG or to pixels.
use crate::color::to_hex;
use crate::font::Font;
use crate::fontdata;
use crate::raster::{Canvas, Color};

#[derive(Clone)]
pub enum Item {
    Rect { x: f64, y: f64, w: f64, h: f64, fill: Color, alpha: f64 },
    Line { pts: Vec<(f64, f64)>, color: Color, width: f64, alpha: f64, dash: Option<(f64, f64)> },
    Poly { pts: Vec<(f64, f64)>, fill: Option<(Color, f64)>, stroke: Option<(Color, f64)> },
    Circle { x: f64, y: f64, r: f64, fill: Option<(Color, f64)>, stroke: Option<(Color, f64)> },
    Text { x: f64, y: f64, s: String, size: f64, anchor: u8, rot: f64, color: Color, bold: bool },
    Clip(Option<[f64; 4]>),
}

pub struct Scene {
    pub w: f64,
    pub h: f64,
    pub bg: Color,
    pub boost: f64,
    pub items: Vec<Item>,
    pub desc: String,
}

pub struct Fonts { pub regular: Font, pub bold: Font }

impl Fonts {
    pub fn load() -> Fonts { Fonts { regular: Font::new(fontdata::REGULAR), bold: Font::new(fontdata::BOLD) } }
    pub fn get(&self, bold: bool) -> &Font { if bold { &self.bold } else { &self.regular } }
    pub fn width(&self, s: &str, size: f64, bold: bool) -> f64 { self.get(bold).text_width(s, size) }
}

pub fn render_png(sc: &Scene, fonts: &Fonts, scale: f64) -> (usize, usize, Vec<u8>) {
    let w = (sc.w * scale).round() as usize;
    let h = (sc.h * scale).round() as usize;
    let mut cv = Canvas::new(w, h, sc.bg);
    let sp = |p: &Vec<(f64, f64)>| -> Vec<(f64, f64)> { p.iter().map(|&(x, y)| (x * scale, y * scale)).collect() };
    for it in sc.items.iter() {
        match it {
            Item::Clip(c) => cv.set_clip(c.map(|r| [r[0] * scale, r[1] * scale, r[2] * scale, r[3] * scale])),
            Item::Rect { x, y, w, h, fill, alpha } => cv.fill_rect(x * scale, y * scale, (x + w) * scale, (y + h) * scale, *fill, *alpha),
            Item::Line { pts, color, width, alpha, dash } => {
                let d = dash.map(|(a, b)| (a * scale, b * scale));
                cv.stroke_polyline(&sp(pts), width * scale, *color, *alpha, d, false);
            }
            Item::Poly { pts, fill, stroke } => {
                let p = sp(pts);
                if let Some((c, a)) = fill { cv.fill_polys(&[p.clone()], *c, *a, 1.0); }
                if let Some((c, wd)) = stroke { cv.stroke_polyline(&p, wd * scale, *c, 1.0, None, true); }
            }
            Item::Circle { x, y, r, fill, stroke } => {
                cv.circle(x * scale, y * scale, r * scale, *fill, stroke.map(|(c, wd)| (c, wd * scale)));
            }
            Item::Text { x, y, s, size, anchor, rot, color, bold } => {
                cv.text(fonts.get(*bold), s, x * scale, y * scale, size * scale, *anchor, *rot, *color, 1.0, sc.boost);
            }
        }
    }
    (w, h, cv.buf)
}

fn n(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{}", r) }
}

fn pts_attr(p: &[(f64, f64)]) -> String {
    let mut s = String::new();
    for (i, &(x, y)) in p.iter().enumerate() {
        if i > 0 { s.push(' '); }
        s.push_str(&n(x)); s.push(','); s.push_str(&n(y));
    }
    s
}

fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

pub fn render_svg(sc: &Scene, fonts: &Fonts) -> String {
    let mut body = String::new();
    let mut defs = String::new();
    let mut used: Vec<(bool, usize)> = Vec::new();
    let mut clips = 0;
    let mut open = false;
    for it in sc.items.iter() {
        match it {
            Item::Clip(c) => {
                if open { body.push_str("</g>\n"); open = false; }
                if let Some(r) = c {
                    clips += 1;
                    defs.push_str(&format!("<clipPath id=\"c{}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>\n", clips, n(r[0]), n(r[1]), n(r[2] - r[0]), n(r[3] - r[1])));
                    body.push_str(&format!("<g clip-path=\"url(#c{})\">\n", clips));
                    open = true;
                }
            }
            Item::Rect { x, y, w, h, fill, alpha } => {
                body.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"{}/>\n", n(*x), n(*y), n(*w), n(*h), to_hex(*fill), op(*alpha, "fill-opacity")));
            }
            Item::Line { pts, color, width, alpha, dash } => {
                let d = match dash { Some((a, b)) => format!(" stroke-dasharray=\"{} {}\"", n(*a), n(*b)), None => String::new() };
                body.push_str(&format!("<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"{}\"{}{}/>\n", pts_attr(pts), to_hex(*color), n(*width), if dash.is_some() { "butt" } else { "round" }, d, op(*alpha, "stroke-opacity")));
            }
            Item::Poly { pts, fill, stroke } => {
                let f = match fill { Some((c, a)) => format!(" fill=\"{}\"{}", to_hex(*c), op(*a, "fill-opacity")), None => " fill=\"none\"".to_string() };
                let s = match stroke { Some((c, w)) => format!(" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"", to_hex(*c), n(*w)), None => String::new() };
                body.push_str(&format!("<polygon points=\"{}\"{}{}/>\n", pts_attr(pts), f, s));
            }
            Item::Circle { x, y, r, fill, stroke } => {
                let f = match fill { Some((c, a)) => format!(" fill=\"{}\"{}", to_hex(*c), op(*a, "fill-opacity")), None => " fill=\"none\"".to_string() };
                let s = match stroke { Some((c, w)) => format!(" stroke=\"{}\" stroke-width=\"{}\"", to_hex(*c), n(*w)), None => String::new() };
                body.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\"{}{}/>\n", n(*x), n(*y), n(*r), f, s));
            }
            Item::Text { x, y, s, size, anchor, rot, color, bold } => {
                let f = fonts.get(*bold);
                let k = size / f.upem;
                let total = f.text_width(s, *size);
                let off = match anchor { 1 => -total * 0.5, 2 => -total, _ => 0.0 };
                let tr = if *rot != 0.0 { format!("translate({} {}) rotate({})", n(*x), n(*y), n(-*rot)) } else { format!("translate({} {})", n(*x), n(*y)) };
                body.push_str(&format!("<g transform=\"{}\" fill=\"{}\" aria-label=\"{}\">", tr, to_hex(*color), xml(s)));
                let mut pen = off;
                for ch in s.chars() {
                    let g = f.glyph_index(ch);
                    let key = (*bold, g);
                    if !used.contains(&key) {
                        used.push(key);
                        defs.push_str(&format!("<path id=\"{}{}\" d=\"{}\"/>\n", if *bold { "b" } else { "r" }, g, f.svg_path(g)));
                    }
                    if ch != ' ' {
                        body.push_str(&format!("<use href=\"#{}{}\" transform=\"translate({} 0) scale({})\"/>", if *bold { "b" } else { "r" }, g, n(pen), (k * 10000.0).round() / 10000.0));
                    }
                    pen += f.advance(g) * k;
                }
                body.push_str("</g>\n");
            }
        }
    }
    if open { body.push_str("</g>\n"); }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-label=\"{desc}\">\n<title>{desc}</title>\n<defs>\n{defs}</defs>\n<rect width=\"{w}\" height=\"{h}\" fill=\"{bg}\"/>\n{body}</svg>\n",
        w = n(sc.w), h = n(sc.h), desc = xml(&sc.desc), defs = defs, bg = to_hex(sc.bg), body = body)
}

fn op(a: f64, name: &str) -> String { if a >= 0.999 { String::new() } else { format!(" {}=\"{}\"", name, n(a)) } }
