// TrueType parser: cmap (format 4), hmtx, glyf (simple + composite outlines).
// Written for plot (MIT). Design reference: the TrueType spec; no code copied.

pub struct Font {
    d: &'static [u8],
    pub upem: f64,
    loca_long: bool,
    nglyphs: usize,
    nhm: usize,
    hmtx: usize,
    loca: usize,
    glyf: usize,
    cmap4: usize,
    pub ascent: f64,
    pub descent: f64,
}

fn u16_at(d: &[u8], o: usize) -> usize {
    if o + 2 > d.len() { return 0; }
    ((d[o] as usize) << 8) | (d[o + 1] as usize)
}
fn i16_at(d: &[u8], o: usize) -> i32 {
    let v = u16_at(d, o) as i32;
    if v >= 32768 { v - 65536 } else { v }
}
fn u32_at(d: &[u8], o: usize) -> usize {
    (u16_at(d, o) << 16) | u16_at(d, o + 2)
}

impl Font {
    pub fn new(d: &'static [u8]) -> Font {
        let nt = u16_at(d, 4);
        let mut head = 0; let mut maxp = 0; let mut hhea = 0; let mut hmtx = 0;
        let mut loca = 0; let mut glyf = 0; let mut cmap = 0;
        for i in 0..nt {
            let r = 12 + i * 16;
            let off = u32_at(d, r + 8);
            if r + 4 > d.len() { break; }
            let tag = &d[r..r + 4];
            if tag == b"head" { head = off; }
            else if tag == b"maxp" { maxp = off; }
            else if tag == b"hhea" { hhea = off; }
            else if tag == b"hmtx" { hmtx = off; }
            else if tag == b"loca" { loca = off; }
            else if tag == b"glyf" { glyf = off; }
            else if tag == b"cmap" { cmap = off; }
        }
        let upem = u16_at(d, head + 18) as f64;
        let loca_long = i16_at(d, head + 50) != 0;
        let nglyphs = u16_at(d, maxp + 4);
        let nhm = u16_at(d, hhea + 34);
        let ascent = i16_at(d, hhea + 4) as f64;
        let descent = i16_at(d, hhea + 6) as f64;
        // pick a Unicode BMP subtable of format 4
        let mut cmap4 = 0;
        let nsub = u16_at(d, cmap + 2);
        for i in 0..nsub {
            let r = cmap + 4 + i * 8;
            let plat = u16_at(d, r);
            let enc = u16_at(d, r + 2);
            let off = cmap + u32_at(d, r + 4);
            if u16_at(d, off) == 4 && ((plat == 3 && enc == 1) || plat == 0) { cmap4 = off; }
        }
        Font { d, upem, loca_long, nglyphs, nhm, hmtx, loca, glyf, cmap4, ascent, descent }
    }

    pub fn glyph_index(&self, c: char) -> usize {
        let cp = c as usize;
        if cp > 0xffff || self.cmap4 == 0 { return 0; }
        let t = self.cmap4;
        let segx2 = u16_at(self.d, t + 6);
        let ends = t + 14;
        let starts = ends + segx2 + 2;
        let deltas = starts + segx2;
        let ranges = deltas + segx2;
        let mut i = 0;
        while i < segx2 {
            let e = u16_at(self.d, ends + i);
            if cp <= e {
                let s = u16_at(self.d, starts + i);
                if cp < s { return 0; }
                let delta = u16_at(self.d, deltas + i);
                let ro = u16_at(self.d, ranges + i);
                if ro == 0 { return (cp + delta) & 0xffff; }
                let g = u16_at(self.d, ranges + i + ro + (cp - s) * 2);
                if g == 0 { return 0; }
                return (g + delta) & 0xffff;
            }
            i += 2;
        }
        0
    }

    pub fn has_glyph(&self, c: char) -> bool { self.glyph_index(c) != 0 }

    /// advance width in font units
    pub fn advance(&self, g: usize) -> f64 {
        let i = if g < self.nhm { g } else { if self.nhm == 0 { return 0.0; } self.nhm - 1 };
        u16_at(self.d, self.hmtx + i * 4) as f64
    }

    fn glyph_range(&self, g: usize) -> (usize, usize) {
        if g >= self.nglyphs { return (0, 0); }
        if self.loca_long {
            (u32_at(self.d, self.loca + g * 4), u32_at(self.d, self.loca + g * 4 + 4))
        } else {
            (u16_at(self.d, self.loca + g * 2) * 2, u16_at(self.d, self.loca + g * 2 + 2) * 2)
        }
    }

    /// raw contours of a glyph: points (x, y, on_curve) in font units
    fn contours(&self, g: usize, depth: usize, out: &mut Vec<Vec<(f64, f64, bool)>>) {
        let (a, b) = self.glyph_range(g);
        if b <= a || depth > 4 { return; }
        let d = self.d;
        let p = self.glyf + a;
        let nc = i16_at(d, p);
        if nc >= 0 {
            let nc = nc as usize;
            let mut ends: Vec<usize> = Vec::new();
            for i in 0..nc { ends.push(u16_at(d, p + 10 + i * 2)); }
            if nc == 0 { return; }
            let npts = ends[nc - 1] + 1;
            let ilen = u16_at(d, p + 10 + nc * 2);
            let mut q = p + 12 + nc * 2 + ilen;
            let mut flags: Vec<u8> = Vec::new();
            while flags.len() < npts {
                if q >= d.len() { return; }
                let f = d[q]; q += 1;
                flags.push(f);
                if f & 8 != 0 {
                    if q >= d.len() { return; }
                    let rep = d[q] as usize; q += 1;
                    for _ in 0..rep { if flags.len() < npts { flags.push(f); } }
                }
            }
            let mut xs: Vec<i32> = Vec::new();
            let mut v = 0i32;
            for i in 0..npts {
                let f = flags[i];
                if f & 2 != 0 {
                    let dx = if q < d.len() { d[q] as i32 } else { 0 }; q += 1;
                    v += if f & 16 != 0 { dx } else { -dx };
                } else if f & 16 == 0 {
                    v += i16_at(d, q); q += 2;
                }
                xs.push(v);
            }
            let mut ys: Vec<i32> = Vec::new();
            v = 0;
            for i in 0..npts {
                let f = flags[i];
                if f & 4 != 0 {
                    let dy = if q < d.len() { d[q] as i32 } else { 0 }; q += 1;
                    v += if f & 32 != 0 { dy } else { -dy };
                } else if f & 32 == 0 {
                    v += i16_at(d, q); q += 2;
                }
                ys.push(v);
            }
            let mut s = 0;
            for c in 0..nc {
                let e = ends[c];
                let mut pts: Vec<(f64, f64, bool)> = Vec::new();
                let mut i = s;
                while i <= e && i < npts {
                    pts.push((xs[i] as f64, ys[i] as f64, flags[i] & 1 != 0));
                    i += 1;
                }
                out.push(pts);
                s = e + 1;
            }
        } else {
            let mut q = p + 10;
            loop {
                let fl = u16_at(d, q);
                let gi = u16_at(d, q + 2);
                q += 4;
                let (dx, dy);
                if fl & 1 != 0 { dx = i16_at(d, q) as f64; dy = i16_at(d, q + 2) as f64; q += 4; }
                else {
                    let a = d[q] as i32; let b = d[q + 1] as i32;
                    dx = (if a > 127 { a - 256 } else { a }) as f64;
                    dy = (if b > 127 { b - 256 } else { b }) as f64;
                    q += 2;
                }
                let (mut sa, mut sb, mut sc, mut sd) = (1.0, 0.0, 0.0, 1.0);
                if fl & 8 != 0 { sa = i16_at(d, q) as f64 / 16384.0; sd = sa; q += 2; }
                else if fl & 0x40 != 0 { sa = i16_at(d, q) as f64 / 16384.0; sd = i16_at(d, q + 2) as f64 / 16384.0; q += 4; }
                else if fl & 0x80 != 0 {
                    sa = i16_at(d, q) as f64 / 16384.0; sb = i16_at(d, q + 2) as f64 / 16384.0;
                    sc = i16_at(d, q + 4) as f64 / 16384.0; sd = i16_at(d, q + 6) as f64 / 16384.0; q += 8;
                }
                let mut sub: Vec<Vec<(f64, f64, bool)>> = Vec::new();
                self.contours(gi, depth + 1, &mut sub);
                for c in sub {
                    let mut nc2: Vec<(f64, f64, bool)> = Vec::new();
                    for (x, y, on) in c {
                        nc2.push((x * sa + y * sc + dx, x * sb + y * sd + dy, on));
                    }
                    out.push(nc2);
                }
                if fl & 0x20 == 0 { break; }
            }
        }
    }

    /// Flattened outline: polygons in pixel space (y down), for a glyph drawn at `scale` px per unit.
    pub fn outline(&self, g: usize, scale: f64) -> Vec<Vec<(f64, f64)>> {
        let mut cs: Vec<Vec<(f64, f64, bool)>> = Vec::new();
        self.contours(g, 0, &mut cs);
        let mut res: Vec<Vec<(f64, f64)>> = Vec::new();
        for c in cs {
            let n = c.len();
            if n < 2 { continue; }
            let mut ext: Vec<(f64, f64, bool)> = Vec::new();
            for i in 0..n {
                let p = c[i];
                let q = c[(i + 1) % n];
                ext.push(p);
                if !p.2 && !q.2 { ext.push(((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5, true)); }
            }
            let m = ext.len();
            let mut st = m;
            for i in 0..m { if ext[i].2 { st = i; break; } }
            if st == m { continue; }
            let mut poly: Vec<(f64, f64)> = Vec::new();
            let start = ext[st];
            poly.push((start.0 * scale, -start.1 * scale));
            let mut cur = (start.0, start.1);
            let mut k = 1;
            while k <= m {
                let p = ext[(st + k) % m];
                if p.2 {
                    poly.push((p.0 * scale, -p.1 * scale));
                    cur = (p.0, p.1);
                    k += 1;
                } else {
                    let e = ext[(st + k + 1) % m];
                    let len = ((e.0 - cur.0).abs() + (e.1 - cur.1).abs() + (p.0 - cur.0).abs() + (p.1 - cur.1).abs()) * scale;
                    let mut steps = (len.sqrt() * 1.3).ceil() as usize;
                    if steps < 2 { steps = 2; }
                    if steps > 14 { steps = 14; }
                    for s in 1..=steps {
                        let t = s as f64 / steps as f64;
                        let u = 1.0 - t;
                        let x = u * u * cur.0 + 2.0 * u * t * p.0 + t * t * e.0;
                        let y = u * u * cur.1 + 2.0 * u * t * p.1 + t * t * e.1;
                        poly.push((x * scale, -y * scale));
                    }
                    cur = (e.0, e.1);
                    k += 2;
                }
            }
            res.push(poly);
        }
        res
    }

    pub fn text_width(&self, s: &str, size: f64) -> f64 {
        let mut w = 0.0;
        for ch in s.chars() { w += self.advance(self.glyph_index(ch)); }
        w * size / self.upem
    }

    /// SVG path data for a glyph in font units (y flipped to point down), using quadratic curves.
    pub fn svg_path(&self, g: usize) -> String {
        let mut cs: Vec<Vec<(f64, f64, bool)>> = Vec::new();
        self.contours(g, 0, &mut cs);
        let mut out = String::new();
        for c in cs {
            let n = c.len();
            if n < 2 { continue; }
            let mut ext: Vec<(f64, f64, bool)> = Vec::new();
            for i in 0..n {
                let p = c[i]; let q = c[(i + 1) % n];
                ext.push(p);
                if !p.2 && !q.2 { ext.push(((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5, true)); }
            }
            let m = ext.len();
            let mut st = m;
            for i in 0..m { if ext[i].2 { st = i; break; } }
            if st == m { continue; }
            let s0 = ext[st];
            out.push_str(&format!("M{} {}", s0.0.round() as i64, -(s0.1.round() as i64)));
            let mut k = 1;
            while k <= m {
                let p = ext[(st + k) % m];
                if p.2 {
                    out.push_str(&format!("L{} {}", p.0.round() as i64, -(p.1.round() as i64)));
                    k += 1;
                } else {
                    let e = ext[(st + k + 1) % m];
                    out.push_str(&format!("Q{} {} {} {}", p.0.round() as i64, -(p.1.round() as i64), e.0.round() as i64, -(e.1.round() as i64)));
                    k += 2;
                }
            }
            out.push('Z');
        }
        out
    }
}
