// Antialiased software rasterizer: 16 sub-scanlines with exact horizontal coverage,
// nonzero winding. RGB8 canvas, axis-aligned clip.
use crate::font::Font;

pub type Color = [u8; 3];
const SUB: usize = 16;

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub buf: Vec<u8>,
    pub clip: (i32, i32, i32, i32),
}

struct Edge { x0: f64, y0: f64, y1: f64, slope: f64, dir: i32 }

impl Canvas {
    pub fn new(w: usize, h: usize, bg: Color) -> Canvas {
        let mut buf = Vec::with_capacity(w * h * 3);
        for _ in 0..w * h { buf.push(bg[0]); buf.push(bg[1]); buf.push(bg[2]); }
        Canvas { w, h, buf, clip: (0, 0, w as i32, h as i32) }
    }

    pub fn set_clip(&mut self, c: Option<[f64; 4]>) {
        match c {
            None => self.clip = (0, 0, self.w as i32, self.h as i32),
            Some(r) => {
                let x0 = (r[0].floor() as i32).max(0);
                let y0 = (r[1].floor() as i32).max(0);
                let x1 = (r[2].ceil() as i32).min(self.w as i32);
                let y1 = (r[3].ceil() as i32).min(self.h as i32);
                self.clip = (x0, y0, x1, y1);
            }
        }
    }

    #[inline]
    fn blend(&mut self, x: usize, y: usize, c: Color, a: f64) {
        if a <= 0.0 { return; }
        let i = (y * self.w + x) * 3;
        if a >= 0.999 {
            self.buf[i] = c[0]; self.buf[i + 1] = c[1]; self.buf[i + 2] = c[2];
            return;
        }
        for k in 0..3 {
            let d = self.buf[i + k] as f64;
            let v = d + (c[k] as f64 - d) * a + 0.5;
            self.buf[i + k] = v as u8;
        }
    }

    pub fn fill_rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: Color, alpha: f64) {
        let cx0 = (self.clip.0 as f64).max(x0);
        let cy0 = (self.clip.1 as f64).max(y0);
        let cx1 = (self.clip.2 as f64).min(x1);
        let cy1 = (self.clip.3 as f64).min(y1);
        if cx1 <= cx0 || cy1 <= cy0 { return; }
        let ix0 = cx0.floor() as usize; let ix1 = cx1.ceil() as usize;
        let iy0 = cy0.floor() as usize; let iy1 = cy1.ceil() as usize;
        for y in iy0..iy1 {
            let cy = ((y + 1) as f64).min(cy1) - (y as f64).max(cy0);
            for x in ix0..ix1 {
                let cx = ((x + 1) as f64).min(cx1) - (x as f64).max(cx0);
                self.blend(x, y, c, cx * cy * alpha);
            }
        }
    }

    /// Fill polygons (all together, nonzero winding) with antialiasing.
    pub fn fill_polys(&mut self, polys: &[Vec<(f64, f64)>], c: Color, alpha: f64, boost: f64) {
        let mut edges: Vec<Edge> = Vec::new();
        let (mut ymin, mut ymax) = (f64::MAX, f64::MIN);
        let (mut xmin, mut xmax) = (f64::MAX, f64::MIN);
        for p in polys {
            let n = p.len();
            if n < 3 { continue; }
            for i in 0..n {
                let (ax, ay) = p[i];
                let (bx, by) = p[(i + 1) % n];
                if !(ax.is_finite() && ay.is_finite() && bx.is_finite() && by.is_finite()) { continue; }
                if ax < xmin { xmin = ax; } if ax > xmax { xmax = ax; }
                if ay < ymin { ymin = ay; } if ay > ymax { ymax = ay; }
                if ay == by { continue; }
                let (x0, y0, x1, y1, dir) = if ay < by { (ax, ay, bx, by, 1) } else { (bx, by, ax, ay, -1) };
                edges.push(Edge { x0, y0, y1, slope: (x1 - x0) / (y1 - y0), dir });
            }
        }
        if edges.is_empty() { return; }
        edges.sort_by(|a, b| a.y0.partial_cmp(&b.y0).unwrap_or(std::cmp::Ordering::Equal));
        let (cx0, cy0, cx1, cy1) = self.clip;
        let ry0 = (ymin.floor() as i32).max(cy0);
        let ry1 = (ymax.ceil() as i32).min(cy1);
        let rx0 = (xmin.floor() as i32).max(cx0);
        let rx1 = (xmax.ceil() as i32).min(cx1);
        if ry1 <= ry0 || rx1 <= rx0 { return; }
        let wpx = (rx1 - rx0) as usize;
        let mut cov = vec![0f32; wpx + 1];
        let mut active: Vec<usize> = Vec::new();
        let mut next = 0usize;
        let mut xs: Vec<(f64, i32)> = Vec::new();
        let inv = 1.0 / SUB as f64;
        let lo = rx0 as f64; let hi = rx1 as f64;
        for y in ry0..ry1 {
            let yf = y as f64;
            while next < edges.len() && edges[next].y0 < yf + 1.0 { active.push(next); next += 1; }
            active.retain(|&i| edges[i].y1 > yf);
            if active.is_empty() { continue; }
            let mut touched_lo = wpx; let mut touched_hi = 0usize;
            for s in 0..SUB {
                let sy = yf + (s as f64 + 0.5) * inv;
                xs.clear();
                for &i in active.iter() {
                    let e = &edges[i];
                    if e.y0 <= sy && sy < e.y1 { xs.push((e.x0 + (sy - e.y0) * e.slope, e.dir)); }
                }
                if xs.len() < 2 { continue; }
                xs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                let mut wind = 0;
                for k in 0..xs.len() - 1 {
                    wind += xs[k].1;
                    if wind == 0 { continue; }
                    let xa = xs[k].0.max(lo); let xb = xs[k + 1].0.min(hi);
                    if xb <= xa { continue; }
                    let ia = (xa - lo).floor() as usize; let ib = ((xb - lo).ceil() as usize).min(wpx);
                    if ia < touched_lo { touched_lo = ia; }
                    if ib > touched_hi { touched_hi = ib; }
                    if ib - ia <= 1 {
                        cov[ia] += ((xb - xa) * inv) as f32;
                    } else {
                        cov[ia] += (((ia + 1) as f64 - (xa - lo)) * inv) as f32;
                        for px in ia + 1..ib - 1 { cov[px] += inv as f32; }
                        cov[ib - 1] += (((xb - lo) - (ib - 1) as f64) * inv) as f32;
                    }
                }
            }
            if touched_hi > touched_lo {
                for px in touched_lo..touched_hi {
                    let mut a = cov[px] as f64;
                    cov[px] = 0.0;
                    if a > 1.0 { a = 1.0; }
                    if a <= 0.0 { continue; }
                    if boost != 1.0 { a = a.powf(boost); }
                    self.blend(rx0 as usize + px, y as usize, c, a * alpha);
                }
            }
        }
    }

    pub fn stroke_polyline(&mut self, pts: &[(f64, f64)], width: f64, c: Color, alpha: f64, dash: Option<(f64, f64)>, closed: bool) {
        let mut pieces: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut base: Vec<(f64, f64)> = pts.to_vec();
        if closed && base.len() > 2 { let f = base[0]; base.push(f); }
        match dash {
            None => pieces.push(base),
            Some((on, off)) => pieces = dash_split(&base, on, off),
        }
        let mut polys: Vec<Vec<(f64, f64)>> = Vec::new();
        let round_caps = dash.is_none() && !closed && width >= 2.0;
        for p in pieces { stroke_to_polys(&p, width, round_caps, &mut polys); }
        self.fill_polys(&polys, c, alpha, 1.0);
    }

    pub fn circle(&mut self, cx: f64, cy: f64, r: f64, fill: Option<(Color, f64)>, stroke: Option<(Color, f64)>) {
        let ro = r + stroke.map(|s| s.1 * 0.5).unwrap_or(0.0) + 1.0;
        let x0 = ((cx - ro).floor() as i32).max(self.clip.0);
        let x1 = ((cx + ro).ceil() as i32).min(self.clip.2);
        let y0 = ((cy - ro).floor() as i32).max(self.clip.1);
        let y1 = ((cy + ro).ceil() as i32).min(self.clip.3);
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = x as f64 + 0.5 - cx; let dy = y as f64 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                if let Some((fc, fa)) = fill {
                    let a = (r - d + 0.5).max(0.0).min(1.0);
                    self.blend(x as usize, y as usize, fc, a * fa);
                }
                if let Some((sc, sw)) = stroke {
                    let a = (sw * 0.5 - (d - r).abs() + 0.5).max(0.0).min(1.0);
                    self.blend(x as usize, y as usize, sc, a);
                }
            }
        }
    }

    /// Draw text; (x, y) is the anchor on the baseline; rot in degrees (counter-clockwise).
    pub fn text(&mut self, font: &Font, s: &str, x: f64, y: f64, size: f64, anchor: u8, rot: f64, c: Color, alpha: f64, boost: f64) {
        let scale = size / font.upem;
        let total = font.text_width(s, size);
        let off = match anchor { 1 => -total * 0.5, 2 => -total, _ => 0.0 };
        let (sn, cs) = ((-rot).to_radians().sin(), (-rot).to_radians().cos());
        let mut polys: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut pen = off;
        for ch in s.chars() {
            let g = font.glyph_index(ch);
            for poly in font.outline(g, scale) {
                let mut q: Vec<(f64, f64)> = Vec::with_capacity(poly.len());
                for (px, py) in poly {
                    let lx = px + pen;
                    q.push((x + lx * cs - py * sn, y + lx * sn + py * cs));
                }
                polys.push(q);
            }
            pen += font.advance(g) * scale;
        }
        self.fill_polys(&polys, c, alpha, boost);
    }
}

fn dash_split(pts: &[(f64, f64)], on: f64, off: f64) -> Vec<Vec<(f64, f64)>> {
    let mut res: Vec<Vec<(f64, f64)>> = Vec::new();
    if pts.len() < 2 { return res; }
    let mut cur: Vec<(f64, f64)> = vec![pts[0]];
    let mut drawing = true;
    let mut left = on;
    for i in 0..pts.len() - 1 {
        let (mut ax, mut ay) = pts[i];
        let (bx, by) = pts[i + 1];
        let mut seg = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
        if seg == 0.0 { continue; }
        let (ux, uy) = ((bx - ax) / seg, (by - ay) / seg);
        while seg > left {
            ax += ux * left; ay += uy * left; seg -= left;
            if drawing { cur.push((ax, ay)); res.push(cur.clone()); cur.clear(); drawing = false; left = off; }
            else { cur.push((ax, ay)); drawing = true; left = on; }
        }
        left -= seg;
        if drawing { cur.push((bx, by)); }
    }
    if drawing && cur.len() > 1 { res.push(cur); }
    res
}

fn ccw(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    let mut a = 0.0;
    let n = p.len();
    for i in 0..n { let (x0, y0) = p[i]; let (x1, y1) = p[(i + 1) % n]; a += x0 * y1 - x1 * y0; }
    if a < 0.0 { p.reverse(); }
    p
}

fn disc(cx: f64, cy: f64, r: f64) -> Vec<(f64, f64)> {
    let n = if r < 1.5 { 8 } else if r < 6.0 { 14 } else { 24 };
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64 / n as f64 * std::f64::consts::PI * 2.0;
        v.push((cx + r * t.cos(), cy + r * t.sin()));
    }
    v
}

pub fn stroke_to_polys(p: &[(f64, f64)], width: f64, round: bool, out: &mut Vec<Vec<(f64, f64)>>) {
    let hw = width * 0.5;
    let n = p.len();
    if n < 2 { return; }
    let mut prev_dir: Option<(f64, f64)> = None;
    for i in 0..n - 1 {
        let (ax, ay) = p[i]; let (bx, by) = p[i + 1];
        if !(ax.is_finite() && ay.is_finite() && bx.is_finite() && by.is_finite()) { prev_dir = None; continue; }
        let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
        if len < 1e-9 { continue; }
        let (ux, uy) = ((bx - ax) / len, (by - ay) / len);
        let (nx, ny) = (-uy * hw, ux * hw);
        out.push(ccw(vec![(ax + nx, ay + ny), (bx + nx, by + ny), (bx - nx, by - ny), (ax - nx, ay - ny)]));
        if let Some((px, py)) = prev_dir {
            let dot = px * ux + py * uy;
            let cross = px * uy - py * ux;
            if dot < 0.985 || cross.abs() > 0.15 {
                if hw >= 0.9 { out.push(ccw(disc(ax, ay, hw))); }
            }
        }
        prev_dir = Some((ux, uy));
    }
    if round {
        out.push(ccw(disc(p[0].0, p[0].1, hw)));
        out.push(ccw(disc(p[n - 1].0, p[n - 1].1, hw)));
    }
}
