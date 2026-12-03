//! Drawings of the DOS years, turned into bitmaps for graphics boxes:
//! CGM (binary encoding), Windows metafiles (WMF, 16-bit), HPGL plotter
//! files, DXF (text form) and the preview picture of an EPS file.  Each
//! reader builds a list of shapes, texts and bitmaps in the coordinates of
//! its file; `render` draws the list with 2× oversampling.

use crate::pict::rgb;
use crate::raster::Raster;
use std::f64::consts::PI;

type Pt = (f64, f64);

/// Longer side of a rendered drawing, in pixels.
pub const TARGET: usize = 1600;
const SS: usize = 2;
const BLACK: u32 = 0xFF00_0000;

pub enum Op {
    /// Paths (filled together, even-odd), an outline of (colour, width in drawing units).
    Shape { paths: Vec<Vec<Pt>>, closed: bool, fill: Option<u32>, stroke: Option<(u32, f64)> },
    /// `size`: font size in drawing units; `anchor` 0 left, 1 centre, 2 right;
    /// `top`: y is the top of the line, otherwise its base line.
    Text { at: Pt, size: f64, s: String, color: u32, anchor: u8, top: bool },
    /// A bitmap between two corners (the first is its top left).
    Image { a: Pt, b: Pt, r: Raster },
}

#[derive(Default)]
pub struct Drawing {
    pub ops: Vec<Op>,
    /// (left, top, right, bottom) in drawing units, if the file says so.
    pub bounds: Option<(f64, f64, f64, f64)>,
    /// Without bounds: does y grow upwards?
    pub y_up: bool,
}

impl Drawing {
    fn line(&mut self, pts: Vec<Pt>, color: u32, width: f64) {
        if pts.len() >= 2 {
            self.ops.push(Op::Shape { paths: vec![pts], closed: false, fill: None, stroke: Some((color, width)) });
        }
    }
    fn area(&mut self, paths: Vec<Vec<Pt>>, fill: Option<u32>, stroke: Option<(u32, f64)>) {
        if (fill.is_some() || stroke.is_some()) && paths.iter().any(|p| p.len() >= 2) {
            self.ops.push(Op::Shape { paths, closed: true, fill, stroke });
        }
    }
}

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u32>,
}

impl Canvas {
    fn fill(&mut self, paths: &[Vec<Pt>], color: u32) {
        let (mut y0, mut y1) = (f64::MAX, f64::MIN);
        for p in paths {
            for &(_, y) in p {
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
        if !(y0 <= y1) {
            return;
        }
        let ys = y0.floor().clamp(0.0, self.h as f64) as usize;
        let ye = y1.ceil().clamp(0.0, self.h as f64) as usize;
        let mut xs: Vec<f64> = Vec::new();
        for row in ys..ye {
            let sy = row as f64 + 0.5;
            xs.clear();
            for p in paths {
                let n = p.len();
                for i in 0..n {
                    let (ax, ay) = p[i];
                    let (bx, by) = p[(i + 1) % n];
                    if (ay <= sy && by > sy) || (by <= sy && ay > sy) {
                        xs.push(ax + (sy - ay) / (by - ay) * (bx - ax));
                    }
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            for pair in xs.chunks_exact(2) {
                let a = (pair[0] - 0.5).ceil().clamp(0.0, self.w as f64) as usize;
                let b = ((pair[1] - 0.5).floor() + 1.0).clamp(0.0, self.w as f64) as usize;
                if a < b {
                    self.px[row * self.w + a..row * self.w + b].fill(color);
                }
            }
        }
    }

    fn stroke(&mut self, pts: &[Pt], closed: bool, width: f64, color: u32) {
        let hw = (width / 2.0).max(SS as f64 * 0.55);
        let n = pts.len();
        if n < 2 {
            return;
        }
        for i in 0..if closed { n } else { n - 1 } {
            let ((ax, ay), (bx, by)) = (pts[i], pts[(i + 1) % n]);
            let (dx, dy) = (bx - ax, by - ay);
            let l = (dx * dx + dy * dy).sqrt();
            if l < 1e-9 {
                continue;
            }
            let (nx, ny) = (-dy / l * hw, dx / l * hw);
            self.fill(&[vec![(ax + nx, ay + ny), (bx + nx, by + ny), (bx - nx, by - ny), (ax - nx, ay - ny)]], color);
        }
        if hw > 1.6 {
            for &(x, y) in pts {
                let c: Vec<Pt> = (0..10).map(|k| (x + hw * (k as f64 * PI / 5.0).cos(), y + hw * (k as f64 * PI / 5.0).sin())).collect();
                self.fill(&[c], color);
            }
        }
    }

    fn text(&mut self, x: f64, base: f64, s: &str, px: f64, color: u32, anchor: u8) {
        thread_local! {
            static F: fontdue::Font = fontdue::Font::from_bytes(crate::pagerender::FALLBACK, fontdue::FontSettings::default()).unwrap();
        }
        if !(2.0..=4000.0).contains(&px) {
            return;
        }
        F.with(|f| {
            let width: f64 = s.chars().map(|c| f.metrics(c, px as f32).advance_width as f64).sum();
            let mut cx = x - width * anchor as f64 / 2.0;
            for ch in s.chars() {
                let (m, bmp) = f.rasterize(ch, px as f32);
                let gx = (cx + m.xmin as f64).round() as i64;
                let gy = (base - m.height as f64 - m.ymin as f64).round() as i64;
                for yy in 0..m.height {
                    for xx in 0..m.width {
                        let (qx, qy) = (gx + xx as i64, gy + yy as i64);
                        if bmp[yy * m.width + xx] > 100 && qx >= 0 && qy >= 0 && (qx as usize) < self.w && (qy as usize) < self.h {
                            self.px[qy as usize * self.w + qx as usize] = color;
                        }
                    }
                }
                cx += m.advance_width as f64;
            }
        });
    }
}

fn extent(d: &Drawing) -> Option<(f64, f64, f64, f64)> {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    let mut add = |(x, y): Pt, m: f64| {
        if x.is_finite() && y.is_finite() {
            x0 = x0.min(x - m);
            y0 = y0.min(y - m);
            x1 = x1.max(x + m);
            y1 = y1.max(y + m);
        }
    };
    for op in &d.ops {
        match op {
            Op::Shape { paths, stroke, .. } => {
                let m = stroke.map(|s| s.1 / 2.0).unwrap_or(0.0);
                paths.iter().flatten().for_each(|&p| add(p, m));
            }
            Op::Text { at, size, s, .. } => {
                add(*at, 0.0);
                add((at.0 + s.chars().count() as f64 * size * 0.6, at.1 + size), 0.0);
            }
            Op::Image { a, b, .. } => {
                add(*a, 0.0);
                add(*b, 0.0);
            }
        }
    }
    if !(x0 < x1 && y0 < y1) {
        // a single horizontal or vertical line
        if x0 > x1 || y0 > y1 {
            return None;
        }
        let m = ((x1 - x0).max(y1 - y0) / 20.0).max(1.0);
        (x0, y0, x1, y1) = (x0 - m, y0 - m, x1 + m, y1 + m);
    }
    let m = (x1 - x0).max(y1 - y0) * 0.01;
    Some(if d.y_up { (x0 - m, y1 + m, x1 + m, y0 - m) } else { (x0 - m, y0 - m, x1 + m, y1 + m) })
}

pub fn render(d: &Drawing, target: usize) -> Option<Raster> {
    if d.ops.is_empty() {
        return None;
    }
    let (x0, y0, x1, y1) = d.bounds.filter(|b| b.0 != b.2 && b.1 != b.3).or_else(|| extent(d))?;
    let (dw, dh) = ((x1 - x0).abs(), (y1 - y0).abs());
    if !(dw > 0.0 && dh > 0.0 && dw.is_finite() && dh.is_finite()) {
        return None;
    }
    let k = (target * SS) as f64 / dw.max(dh);
    let w = ((dw * k).round() as usize).max(SS);
    let h = ((dh * k).round() as usize).max(SS);
    let (w, h) = (w - w % SS, h - h % SS);
    let map = |(x, y): Pt| ((x - x0) / (x1 - x0) * w as f64, (y - y0) / (y1 - y0) * h as f64);
    let mut cv = Canvas { w, h, px: vec![0; w * h] };
    for op in &d.ops {
        match op {
            Op::Shape { paths, closed, fill, stroke } => {
                let paths: Vec<Vec<Pt>> = paths.iter().map(|p| p.iter().map(|&q| map(q)).collect()).collect();
                if let Some(c) = fill {
                    cv.fill(&paths, *c);
                }
                if let Some((c, wd)) = stroke {
                    for p in &paths {
                        cv.stroke(p, *closed, wd * k, *c);
                    }
                }
            }
            Op::Text { at, size, s, color, anchor, top } => {
                let (x, y) = map(*at);
                let px = size * k;
                cv.text(x, if *top { y + px * 0.8 } else { y }, s, px, *color, *anchor);
            }
            Op::Image { a, b, r } => {
                let ((ax, ay), (bx, by)) = (map(*a), map(*b));
                let (lx, rx, ty, by_) = (ax.min(bx), ax.max(bx), ay.min(by), ay.max(by));
                for y in ty.max(0.0) as usize..(by_.ceil().max(0.0) as usize).min(h) {
                    for x in lx.max(0.0) as usize..(rx.ceil().max(0.0) as usize).min(w) {
                        let u = ((x as f64 + 0.5 - ax) / (bx - ax) * r.w as f64) as isize;
                        let v = ((y as f64 + 0.5 - ay) / (by - ay) * r.h as f64) as isize;
                        if u >= 0 && v >= 0 && (u as usize) < r.w && (v as usize) < r.h {
                            let p = r.px[v as usize * r.w + u as usize];
                            if p >> 24 > 127 {
                                cv.px[y * w + x] = p | BLACK;
                            }
                        }
                    }
                }
            }
        }
    }
    // box filter down to the final size
    let (ow, oh) = (w / SS, h / SS);
    let mut px = Vec::with_capacity(ow * oh);
    for y in 0..oh {
        for x in 0..ow {
            let (mut a, mut r, mut g, mut b) = (0u32, 0u32, 0u32, 0u32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let p = cv.px[(y * SS + sy) * w + x * SS + sx];
                    if p >> 24 != 0 {
                        a += 1;
                        r += p >> 16 & 255;
                        g += p >> 8 & 255;
                        b += p & 255;
                    }
                }
            }
            px.push(if a == 0 { 0 } else { (a * 255 / (SS * SS) as u32) << 24 | (r / a) << 16 | (g / a) << 8 | b / a });
        }
    }
    Some(Raster { w: ow, h: oh, px })
}

/// Points of an elliptical arc: centre + u·cos t + v·sin t for t from t0 to t1.
fn arc(c: Pt, u: Pt, v: Pt, t0: f64, t1: f64) -> Vec<Pt> {
    let steps = (((t1 - t0).abs() / (2.0 * PI) * 96.0).ceil() as usize).clamp(2, 192);
    (0..=steps)
        .map(|k| {
            let t = t0 + (t1 - t0) * k as f64 / steps as f64;
            (c.0 + u.0 * t.cos() + v.0 * t.sin(), c.1 + u.1 * t.cos() + v.1 * t.sin())
        })
        .collect()
}

fn circle(c: Pt, r: f64) -> Vec<Pt> {
    let mut p = arc(c, (r, 0.0), (0.0, r), 0.0, 2.0 * PI);
    p.pop();
    p
}

// ================================================================ WMF

/// A device-independent bitmap as it stands in a metafile record.
fn dib(d: &[u8]) -> Option<Raster> {
    let hs = u32::from_le_bytes(d.get(0..4)?.try_into().ok()?) as usize;
    if d.len() < hs.max(12) {
        return None;
    }
    let (bits, comp, used) = if hs == 12 { (u16::from_le_bytes([d[10], d[11]]) as usize, 0, 0) } else { (u16::from_le_bytes([*d.get(14)?, *d.get(15)?]) as usize, u32::from_le_bytes(d.get(16..20)?.try_into().ok()?), u32::from_le_bytes(d.get(32..36)?.try_into().ok()?) as usize) };
    let colors = if bits <= 8 { if used > 0 { used } else { 1 << bits } } else { 0 };
    let pal = colors * if hs == 12 { 3 } else { 4 } + if comp == 3 && hs == 40 { 12 } else { 0 };
    let mut f = b"BM".to_vec();
    f.extend_from_slice(&((14 + d.len()) as u32).to_le_bytes());
    f.extend_from_slice(&[0; 4]);
    f.extend_from_slice(&((14 + hs + pal) as u32).to_le_bytes());
    f.extend_from_slice(d);
    crate::raster::decode(&f).map(|r| (*r).clone())
}

#[derive(Clone)]
enum Obj {
    Pen(Option<(u32, f64)>),
    Brush(Option<u32>),
    Font(f64),
    Other,
}

/// Windows metafile (16-bit): the records that draw.
pub fn wmf_drawing(b: &[u8]) -> Option<Drawing> {
    let mut d = Drawing::default();
    let mut p = 0;
    if b.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]) {
        let s = |o: usize| i16::from_le_bytes([b[o], b[o + 1]]) as f64;
        if b.len() < 40 {
            return None;
        }
        d.bounds = Some((s(6), s(8), s(10), s(12)));
        p = 22;
    }
    p += u16::from_le_bytes([*b.get(p + 2)?, *b.get(p + 3)?]) as usize * 2;
    let (mut org, mut ext): (Pt, Option<Pt>) = ((0.0, 0.0), None);
    let mut objs: Vec<Option<Obj>> = vec![];
    let mut pen: Option<(u32, f64)> = Some((BLACK, 0.0));
    let mut brush: Option<u32> = Some(0xFFFF_FFFF);
    let (mut font, mut text_color, mut align) = (12.0, BLACK, 0usize);
    let mut cur: Pt = (0.0, 0.0);
    // SaveDC / RestoreDC: what is selected
    let mut saved = vec![];
    while p + 6 <= b.len() {
        let size = u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]) as usize * 2;
        let func = u16::from_le_bytes([b[p + 4], b[p + 5]]);
        if size < 6 || func == 0 {
            break;
        }
        let a = &b[(p + 6).min(b.len())..(p + size).min(b.len())];
        p += size;
        let n = a.len() / 2;
        let w = |k: usize| a.get(2 * k..2 * k + 2).map(|s| i16::from_le_bytes([s[0], s[1]]) as f64).unwrap_or(0.0);
        let col = |k: usize| a.get(2 * k..2 * k + 3).map(|s| rgb(s[0], s[1], s[2])).unwrap_or(BLACK);
        let pts = |from: usize, cnt: usize| -> Vec<Pt> { (0..cnt.min(n.saturating_sub(from) / 2)).map(|k| (w(from + 2 * k), w(from + 2 * k + 1))).collect() };
        let mut add_obj = |o: Obj| match objs.iter().position(|x| x.is_none()) {
            Some(k) => objs[k] = Some(o),
            None => objs.push(Some(o)),
        };
        // an arc inside the box (l, t, r, b) from the ray to (xs, ys) round to (xe, ye)
        let gdi_arc = |l: f64, t: f64, r: f64, bt: f64, s: Pt, e: Pt| {
            let c = ((l + r) / 2.0, (t + bt) / 2.0);
            let (rx, ry) = ((r - l).abs() / 2.0, (bt - t).abs() / 2.0);
            let a0 = (-(s.1 - c.1) / ry.max(1e-9)).atan2((s.0 - c.0) / rx.max(1e-9));
            let mut a1 = (-(e.1 - c.1) / ry.max(1e-9)).atan2((e.0 - c.0) / rx.max(1e-9));
            if a1 <= a0 {
                a1 += 2.0 * PI;
            }
            (c, arc(c, (rx, 0.0), (0.0, -ry), a0, a1))
        };
        match func {
            0x001E => saved.push((pen, brush, font, text_color, align)),
            0x0127 => {
                if let Some(st) = saved.pop() {
                    (pen, brush, font, text_color, align) = st;
                }
            }
            0x020B => org = (w(1), w(0)),
            0x020C => ext = Some((w(1), w(0))),
            0x0209 => text_color = col(0),
            0x012E => align = w(0) as usize,
            0x02FA => add_obj(Obj::Pen((w(0) as i64 & 0xF != 5).then(|| (col(3), w(1).abs())))),
            0x02FC => add_obj(Obj::Brush((w(0) as i64 != 1).then(|| col(1)))),
            0x02FB => add_obj(Obj::Font(w(0).abs())),
            0x00F7 | 0x06FF | 0x0142 | 0x01F9 | 0x00F8 => add_obj(Obj::Other),
            0x012D => match objs.get(w(0) as usize).cloned().flatten() {
                Some(Obj::Pen(x)) => pen = x,
                Some(Obj::Brush(x)) => brush = x,
                Some(Obj::Font(h)) if h > 0.0 => font = h,
                _ => {}
            },
            0x01F0 => {
                if let Some(o) = objs.get_mut(w(0) as usize) {
                    *o = None;
                }
            }
            0x0214 => cur = (w(1), w(0)),
            0x0213 => {
                let to = (w(1), w(0));
                if let Some((c, wd)) = pen {
                    d.line(vec![cur, to], c, wd);
                }
                cur = to;
            }
            0x0325 => {
                if let Some((c, wd)) = pen {
                    d.line(pts(1, w(0) as usize), c, wd);
                }
            }
            0x0324 => d.area(vec![pts(1, w(0) as usize)], brush, pen),
            0x0538 => {
                let np = w(0) as usize;
                let mut at = 1 + np;
                let mut paths = vec![];
                for k in 0..np.min(n) {
                    let c = w(1 + k) as usize;
                    paths.push(pts(at, c));
                    at += 2 * c;
                }
                d.area(paths, brush, pen);
            }
            0x041B | 0x061C => {
                let o = if func == 0x061C { 2 } else { 0 };
                let (bt, r, t, l) = (w(o), w(o + 1), w(o + 2), w(o + 3));
                d.area(vec![vec![(l, t), (r, t), (r, bt), (l, bt)]], brush, pen);
            }
            0x0418 => {
                let (bt, r, t, l) = (w(0), w(1), w(2), w(3));
                d.area(vec![arc(((l + r) / 2.0, (t + bt) / 2.0), ((r - l) / 2.0, 0.0), (0.0, (bt - t) / 2.0), 0.0, 2.0 * PI)], brush, pen);
            }
            0x0817 | 0x081A | 0x0830 => {
                let (c, mut path) = gdi_arc(w(7), w(6), w(5), w(4), (w(3), w(2)), (w(1), w(0)));
                match func {
                    0x0817 => {
                        if let Some((cl, wd)) = pen {
                            d.line(path, cl, wd);
                        }
                    }
                    0x081A => {
                        path.push(c);
                        d.area(vec![path], brush, pen);
                    }
                    _ => d.area(vec![path], brush, pen),
                }
            }
            0x0521 | 0x0A32 => {
                let (at, s) = if func == 0x0521 {
                    let len = w(0) as usize;
                    let o = 1 + len.div_ceil(2);
                    ((w(o + 1), w(o)), a.get(2..2 + len))
                } else {
                    let len = w(2) as usize;
                    let o = if w(3) as i64 & 6 != 0 { 16 } else { 8 };
                    ((w(1), w(0)), a.get(o..o + len))
                };
                if let Some(s) = s {
                    let s = crate::fmt_text::decode(s, crate::fmt_text::Enc::Cp1252);
                    let anchor = if align & 6 == 6 { 1 } else if align & 2 != 0 { 2 } else { 0 };
                    let at = if align & 24 == 8 { (at.0, at.1 - font * if ext.is_some_and(|e| e.1 < 0.0) { -1.0 } else { 1.0 }) } else { at };
                    d.ops.push(Op::Text { at, size: font, s, color: text_color, anchor, top: align & 24 != 24 });
                }
            }
            0x0F43 | 0x0B41 => {
                let o = if func == 0x0F43 { 3 } else { 2 };
                let (dh, dw, dy, dx) = (w(o + 4), w(o + 5), w(o + 6), w(o + 7));
                if let Some(r) = a.get(2 * (o + 8)..).and_then(dib) {
                    d.ops.push(Op::Image { a: (dx, dy), b: (dx + dw, dy + dh), r });
                }
            }
            _ => {}
        }
    }
    if d.bounds.is_none() {
        d.bounds = ext.map(|e| (org.0, org.1, org.0 + e.0, org.1 + e.1));
    } else if let Some(e) = ext {
        // a placeable file: the window is what the frame of the header shows
        d.bounds = Some((org.0, org.1, org.0 + e.0, org.1 + e.1));
    }
    // hairlines: a pen of width 0 is one pixel wide
    Some(d)
}

pub fn wmf(b: &[u8]) -> Option<Raster> {
    render(&wmf_drawing(b)?, TARGET)
}

// ================================================================ CGM

struct Cgm {
    d: Drawing,
    int_prec: usize,
    real: (bool, usize),
    index_prec: usize,
    col_prec: usize,
    colidx_prec: usize,
    vdc_real: bool,
    vdc_int_prec: usize,
    vdc_real_fmt: (bool, usize),
    direct: bool,
    line_scaled: bool,
    edge_scaled: bool,
    col_min: [f64; 3],
    col_max: [f64; 3],
    table: Vec<u32>,
    extent: Option<(Pt, Pt)>,
    background: Option<u32>,
    line: (u32, f64),
    edge: (u32, f64),
    edge_on: bool,
    interior: i64,
    fill: u32,
    text: (u32, Option<f64>, u8),
    pictures: usize,
    done: bool,
    depth: u32,
}

/// Parameter reader of one CGM element.
struct Par<'a> {
    d: &'a [u8],
    p: usize,
}

impl Par<'_> {
    fn left(&self) -> usize {
        self.d.len().saturating_sub(self.p)
    }
    fn uint(&mut self, bits: usize) -> u64 {
        let n = bits / 8;
        let v = (0..n).fold(0u64, |a, k| a << 8 | self.d.get(self.p + k).copied().unwrap_or(0) as u64);
        self.p += n;
        v
    }
    fn int(&mut self, bits: usize) -> i64 {
        let v = self.uint(bits);
        let sh = 64 - bits.clamp(8, 64);
        ((v << sh) as i64) >> sh
    }
    fn real(&mut self, fmt: (bool, usize)) -> f64 {
        match fmt {
            (true, 64) => self.int(32) as f64 + self.uint(32) as f64 / 4294967296.0,
            (true, _) => self.int(16) as f64 + self.uint(16) as f64 / 65536.0,
            (false, 64) => f64::from_bits(self.uint(64)),
            (false, _) => f32::from_bits(self.uint(32) as u32) as f64,
        }
    }
    fn string(&mut self) -> String {
        let mut n = self.uint(8) as usize;
        if n == 255 {
            n = self.uint(16) as usize & 0x7FFF;
        }
        let s = self.d.get(self.p..(self.p + n).min(self.d.len())).unwrap_or(&[]);
        self.p += n;
        s.iter().map(|&c| c as char).filter(|c| !c.is_control()).collect()
    }
}

fn real_fmt(a: i64, b: i64, c: i64) -> (bool, usize) {
    (a == 1, if b + c > 40 { 64 } else { 32 })
}

impl Cgm {
    fn vdc(&self, p: &mut Par) -> f64 {
        if self.vdc_real { p.real(self.vdc_real_fmt) } else { p.int(self.vdc_int_prec) as f64 }
    }
    fn pt(&self, p: &mut Par) -> Pt {
        (self.vdc(p), self.vdc(p))
    }
    fn vdc_size(&self) -> usize {
        if self.vdc_real { self.vdc_real_fmt.1 / 8 } else { self.vdc_int_prec / 8 }
    }
    fn pts(&self, p: &mut Par) -> Vec<Pt> {
        let n = p.left() / (2 * self.vdc_size().max(1));
        (0..n).map(|_| self.pt(p)).collect()
    }
    fn direct_color(&self, p: &mut Par) -> u32 {
        let mut c = [0u8; 3];
        for (k, v) in c.iter_mut().enumerate() {
            let x = p.uint(self.col_prec) as f64;
            *v = ((x - self.col_min[k]) / (self.col_max[k] - self.col_min[k]).max(1.0) * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        rgb(c[0], c[1], c[2])
    }
    fn color(&self, p: &mut Par) -> u32 {
        if self.direct {
            return self.direct_color(p);
        }
        let i = p.uint(self.colidx_prec) as usize;
        match self.table.get(i) {
            Some(&c) if c != 0 => c,
            _ if i == 0 => self.background.unwrap_or(0xFFFF_FFFF),
            _ => BLACK,
        }
    }
    /// Nominal line width: a thousandth of the picture.
    fn unit(&self) -> f64 {
        let (a, b) = self.extent.unwrap_or(if self.vdc_real { ((0.0, 0.0), (1.0, 1.0)) } else { ((0.0, 0.0), (32767.0, 32767.0)) });
        (b.0 - a.0).abs().max((b.1 - a.1).abs()) / 1000.0
    }
    fn width(&self, p: &mut Par, scaled: bool) -> f64 {
        if scaled { p.real(self.real) * self.unit() } else { self.vdc(p) }
    }
    fn filled(&mut self, paths: Vec<Vec<Pt>>) {
        let edge = self.edge_on.then_some(self.edge);
        let (fill, stroke) = match self.interior {
            1 | 2 => (Some(self.fill), edge),
            0 | 3 => (None, edge.or(Some((self.fill, self.unit())))),
            _ => (None, edge),
        };
        self.d.area(paths, fill, stroke);
    }
    fn curve(&mut self, mut path: Vec<Pt>, c: Pt, close: Option<i64>) {
        match close {
            None => self.d.line(path, self.line.0, self.line.1),
            Some(kind) => {
                if kind == 0 {
                    path.push(c); // pie; otherwise a chord
                }
                self.filled(vec![path]);
            }
        }
    }

    fn run(&mut self, b: &[u8]) {
        let mut p = 0;
        while p + 2 <= b.len() && !self.done {
            let hw = u16::from_be_bytes([b[p], b[p + 1]]) as usize;
            p += 2;
            let (class, id, mut len) = (hw >> 12, hw >> 5 & 0x7F, hw & 0x1F);
            let mut long = vec![];
            let data: &[u8] = if len == 31 {
                loop {
                    let Some(s) = b.get(p..p + 2) else { break };
                    let w = u16::from_be_bytes([s[0], s[1]]) as usize;
                    len = w & 0x7FFF;
                    p += 2;
                    long.extend_from_slice(&b[p.min(b.len())..(p + len).min(b.len())]);
                    p += len + len % 2;
                    if w & 0x8000 == 0 {
                        break;
                    }
                }
                &long
            } else {
                let s = &b[p.min(b.len())..(p + len).min(b.len())];
                p += len + len % 2;
                s
            };
            self.element(class, id, data);
        }
    }

    fn element(&mut self, class: usize, id: usize, data: &[u8]) {
        let mut p = Par { d: data, p: 0 };
        let p = &mut p;
        match (class, id) {
            (0, 3) => {
                self.pictures += 1;
                self.done = self.pictures > 1;
            }
            (0, 5) | (0, 2) => self.done = true,
            (1, 3) => self.vdc_real = p.int(16) == 1,
            (1, 4) => self.int_prec = (p.int(self.int_prec) as usize).clamp(8, 32),
            (1, 5) => self.real = real_fmt(p.int(self.int_prec), p.int(self.int_prec), p.int(self.int_prec)),
            (1, 6) => self.index_prec = (p.int(self.int_prec) as usize).clamp(8, 32),
            (1, 7) => self.col_prec = (p.int(self.int_prec) as usize).clamp(8, 32),
            (1, 8) => self.colidx_prec = (p.int(self.int_prec) as usize).clamp(8, 32),
            (1, 10) => {
                for k in 0..3 {
                    self.col_min[k] = p.uint(self.col_prec) as f64;
                }
                for k in 0..3 {
                    self.col_max[k] = p.uint(self.col_prec) as f64;
                }
            }
            (1, 12) if self.depth < 4 => {
                self.depth += 1;
                self.run(data);
                self.depth -= 1;
            }
            (2, 2) => self.direct = p.int(16) == 1,
            (2, 3) => self.line_scaled = p.int(16) == 1,
            (2, 5) => self.edge_scaled = p.int(16) == 1,
            (2, 6) => self.extent = Some((self.pt(p), self.pt(p))),
            (2, 7) => self.background = Some(self.direct_color(p)),
            (3, 1) => self.vdc_int_prec = (p.int(self.int_prec) as usize).clamp(8, 32),
            (3, 2) => self.vdc_real_fmt = real_fmt(p.int(self.int_prec), p.int(self.int_prec), p.int(self.int_prec)),
            (4, 1) => {
                let pts = self.pts(p);
                self.d.line(pts, self.line.0, self.line.1);
            }
            (4, 2) => {
                for seg in self.pts(p).chunks_exact(2) {
                    self.d.line(seg.to_vec(), self.line.0, self.line.1);
                }
            }
            (4, 3) => {
                let m = self.unit() * 4.0;
                for (x, y) in self.pts(p) {
                    self.d.area(vec![vec![(x - m, y - m), (x + m, y - m), (x + m, y + m), (x - m, y + m)]], Some(self.line.0), None);
                }
            }
            (4, 4) | (4, 5) => {
                if id == 5 {
                    self.pt(p);
                }
                let at = self.pt(p);
                p.int(16);
                let s = p.string();
                // character height is the height of a capital letter
                let size = self.text.1.unwrap_or(self.unit() * 10.0) / 0.72;
                self.d.ops.push(Op::Text { at, size, s, color: self.text.0, anchor: self.text.2, top: false });
            }
            (4, 6) => {
                p.int(16);
                let more = p.string();
                if let Some(Op::Text { s, .. }) = self.d.ops.iter_mut().rev().find(|o| matches!(o, Op::Text { .. })) {
                    s.push_str(&more);
                }
            }
            (4, 7) => {
                let pts = self.pts(p);
                self.filled(vec![pts]);
            }
            (4, 8) => {
                let mut paths = vec![vec![]];
                while p.left() >= 2 * self.vdc_size() + 2 {
                    let q = self.pt(p);
                    let flag = p.int(16);
                    paths.last_mut().unwrap().push(q);
                    if flag >= 2 {
                        paths.push(vec![]);
                    }
                }
                paths.retain(|x| !x.is_empty());
                self.filled(paths);
            }
            (4, 11) => {
                let (a, b) = (self.pt(p), self.pt(p));
                self.filled(vec![vec![a, (b.0, a.1), b, (a.0, b.1)]]);
            }
            (4, 12) => {
                let c = self.pt(p);
                let r = self.vdc(p);
                self.filled(vec![circle(c, r)]);
            }
            (4, 13) | (4, 14) => {
                let (a, m, e) = (self.pt(p), self.pt(p), self.pt(p));
                let close = (id == 14).then(|| p.int(16));
                // centre of the circle through the three points
                let dd = 2.0 * (a.0 * (m.1 - e.1) + m.0 * (e.1 - a.1) + e.0 * (a.1 - m.1));
                if dd.abs() < 1e-12 {
                    self.d.line(vec![a, m, e], self.line.0, self.line.1);
                    return;
                }
                let sq = |q: Pt| q.0 * q.0 + q.1 * q.1;
                let c = ((sq(a) * (m.1 - e.1) + sq(m) * (e.1 - a.1) + sq(e) * (a.1 - m.1)) / dd, (sq(a) * (e.0 - m.0) + sq(m) * (a.0 - e.0) + sq(e) * (m.0 - a.0)) / dd);
                let r = ((a.0 - c.0).powi(2) + (a.1 - c.1).powi(2)).sqrt();
                let ang = |q: Pt| (q.1 - c.1).atan2(q.0 - c.0);
                let (t0, mut tm, mut t1) = (ang(a), ang(m), ang(e));
                while tm < t0 {
                    tm += 2.0 * PI;
                }
                while t1 < t0 {
                    t1 += 2.0 * PI;
                }
                if tm > t1 {
                    t1 -= 2.0 * PI; // the other way round
                }
                self.curve(arc(c, (r, 0.0), (0.0, r), t0, t1), c, close);
            }
            (4, 15) | (4, 16) => {
                let c = self.pt(p);
                let (s, e) = (self.pt(p), self.pt(p));
                let r = self.vdc(p);
                let close = (id == 16).then(|| p.int(16));
                let t0 = s.1.atan2(s.0);
                let mut t1 = e.1.atan2(e.0);
                if t1 <= t0 {
                    t1 += 2.0 * PI;
                }
                self.curve(arc(c, (r, 0.0), (0.0, r), t0, t1), c, close);
            }
            (4, 17) | (4, 18) | (4, 19) => {
                let (c, a, b) = (self.pt(p), self.pt(p), self.pt(p));
                let (u, v) = ((a.0 - c.0, a.1 - c.1), (b.0 - c.0, b.1 - c.1));
                if id == 17 {
                    let mut path = arc(c, u, v, 0.0, 2.0 * PI);
                    path.pop();
                    self.filled(vec![path]);
                    return;
                }
                let (s, e) = (self.pt(p), self.pt(p));
                let close = (id == 19).then(|| p.int(16));
                let det = u.0 * v.1 - u.1 * v.0;
                if det.abs() < 1e-12 {
                    return;
                }
                let t = |q: Pt| ((u.0 * q.1 - u.1 * q.0) / det).atan2((q.0 * v.1 - q.1 * v.0) / det);
                let t0 = t(s);
                let mut t1 = t(e);
                if t1 <= t0 {
                    t1 += 2.0 * PI;
                }
                self.curve(arc(c, u, v, t0, t1), c, close);
            }
            (5, 3) => self.line.1 = self.width(p, self.line_scaled),
            (5, 4) => self.line.0 = self.color(p),
            (5, 14) => self.text.0 = self.color(p),
            (5, 15) => self.text.1 = Some(self.vdc(p)),
            (5, 18) => {
                self.text.2 = match p.int(16) {
                    2 => 1,
                    3 => 2,
                    _ => 0,
                }
            }
            (5, 22) => self.interior = p.int(16),
            (5, 23) => self.fill = self.color(p),
            (5, 28) => self.edge.1 = self.width(p, self.edge_scaled),
            (5, 29) => self.edge.0 = self.color(p),
            (5, 30) => self.edge_on = p.int(16) == 1,
            (5, 34) => {
                let mut i = p.uint(self.colidx_prec) as usize;
                while p.left() >= 3 * self.col_prec / 8 && i < 65536 {
                    if self.table.len() <= i {
                        self.table.resize(i + 1, 0);
                    }
                    self.table[i] = self.direct_color(p);
                    i += 1;
                }
            }
            _ => {}
        }
    }
}

/// Computer Graphics Metafile, binary encoding: the first picture.
pub fn cgm_drawing(b: &[u8]) -> Option<Drawing> {
    let mut c = Cgm {
        d: Drawing { y_up: true, ..Default::default() },
        int_prec: 16,
        real: (true, 32),
        index_prec: 16,
        col_prec: 8,
        colidx_prec: 8,
        vdc_real: false,
        vdc_int_prec: 16,
        vdc_real_fmt: (true, 32),
        direct: false,
        line_scaled: true,
        edge_scaled: true,
        col_min: [0.0; 3],
        col_max: [255.0; 3],
        table: vec![],
        extent: None,
        background: None,
        line: (BLACK, 0.0),
        edge: (BLACK, 0.0),
        edge_on: false,
        interior: 0,
        fill: BLACK,
        text: (BLACK, None, 0),
        pictures: 0,
        done: false,
        depth: 0,
    };
    c.run(b);
    let _ = c.index_prec;
    // the first corner of the extent is the lower left one
    c.d.bounds = c.extent.map(|(a, b)| (a.0, b.1, b.0, a.1));
    if let (Some(bg), Some((l, t, r, bt))) = (c.background.filter(|&x| x != 0xFFFF_FFFF), c.d.bounds) {
        c.d.ops.insert(0, Op::Shape { paths: vec![vec![(l, t), (r, t), (r, bt), (l, bt)]], closed: true, fill: Some(bg), stroke: None });
    }
    Some(c.d)
}

pub fn cgm(b: &[u8]) -> Option<Raster> {
    render(&cgm_drawing(b)?, TARGET)
}

// ================================================================ HPGL

const PENS: [u32; 9] = [0xFF000000, 0xFF000000, 0xFFFF0000, 0xFF00A000, 0xFFE0C000, 0xFF0000FF, 0xFFFF00FF, 0xFF00C0C0, 0xFF000000];

/// HP-GL plotter commands: IN, SP, PU, PD, PA, PR, CI, AA, AR, EA, ER,
/// RA, RR, PW, LB (with DT) and SI.  Plotter units, 1016 to the inch, y up.
pub fn hpgl_drawing(b: &[u8]) -> Option<Drawing> {
    let mut d = Drawing { y_up: true, ..Default::default() };
    let (mut cur, mut down, mut rel): (Pt, bool, bool) = ((0.0, 0.0), false, false);
    let mut pen: Option<u32> = Some(BLACK);
    let mut width = 0.0;
    let mut path: Vec<Pt> = vec![];
    let mut term = 3u8;
    let mut char_h = 150.0; // 0.375 cm cell height
    let mut i = 0;
    let flush = |d: &mut Drawing, path: &mut Vec<Pt>, pen: Option<u32>, width: f64| {
        if let (Some(c), true) = (pen, path.len() >= 2) {
            d.line(std::mem::take(path), c, width);
        }
        path.clear();
    };
    while i + 1 < b.len() {
        if !b[i].is_ascii_alphabetic() {
            i += 1;
            continue;
        }
        let cmd = [b[i].to_ascii_uppercase(), b[i + 1].to_ascii_uppercase()];
        i += 2;
        if &cmd == b"LB" {
            let e = b[i..].iter().position(|&c| c == term).map(|k| i + k).unwrap_or(b.len());
            let s: String = b[i..e].iter().map(|&c| c as char).filter(|c| !c.is_control()).collect();
            if let Some(c) = pen {
                d.ops.push(Op::Text { at: cur, size: char_h, s, color: c, anchor: 0, top: false });
            }
            i = e + 1;
            continue;
        }
        if &cmd == b"DT" {
            term = b.get(i).copied().filter(|&c| c != b';').unwrap_or(3);
            i += 1;
            continue;
        }
        if !cmd[1].is_ascii_alphabetic() {
            continue;
        }
        // numbers up to the next letter or semicolon
        let mut nums: Vec<f64> = vec![];
        let mut tok = String::new();
        while i < b.len() && b[i] != b';' && !b[i].is_ascii_alphabetic() {
            let c = b[i] as char;
            if c.is_ascii_digit() || c == '.' || ((c == '-' || c == '+') && tok.is_empty()) {
                tok.push(c);
            } else if !tok.is_empty() {
                nums.extend(tok.parse::<f64>().ok());
                tok.clear();
                if c == '-' || c == '+' {
                    tok.push(c);
                }
            }
            i += 1;
        }
        nums.extend(tok.parse::<f64>().ok());
        let xy = |k: usize| (nums[k], nums[k + 1]);
        match &cmd {
            b"IN" | b"DF" => {
                flush(&mut d, &mut path, pen, width);
                (down, rel, pen, width) = (false, false, Some(BLACK), 0.0);
            }
            b"SP" => {
                flush(&mut d, &mut path, pen, width);
                let n = nums.first().copied().unwrap_or(0.0) as usize;
                pen = (n > 0).then(|| PENS[n.min(8)]);
            }
            b"PW" => {
                flush(&mut d, &mut path, pen, width);
                width = nums.first().copied().unwrap_or(0.35) * 40.0;
            }
            b"SI" if nums.len() >= 2 => char_h = nums[1] * 400.0 * 1.5,
            b"PU" | b"PD" | b"PA" | b"PR" => {
                match &cmd {
                    b"PU" => {
                        flush(&mut d, &mut path, pen, width);
                        down = false;
                    }
                    b"PD" => down = true,
                    b"PA" => rel = false,
                    _ => rel = true,
                }
                for k in (0..nums.len().saturating_sub(1)).step_by(2) {
                    let q = xy(k);
                    let to = if rel { (cur.0 + q.0, cur.1 + q.1) } else { q };
                    if down {
                        if path.is_empty() {
                            path.push(cur);
                        }
                        path.push(to);
                    }
                    cur = to;
                }
                if &cmd == b"PD" && nums.is_empty() {
                    path.push(cur);
                }
            }
            b"CI" if !nums.is_empty() => {
                if let Some(c) = pen {
                    d.ops.push(Op::Shape { paths: vec![circle(cur, nums[0].abs())], closed: true, fill: None, stroke: Some((c, width)) });
                }
            }
            b"AA" | b"AR" if nums.len() >= 3 => {
                let q = xy(0);
                let c = if &cmd == b"AR" { (cur.0 + q.0, cur.1 + q.1) } else { q };
                let r = ((cur.0 - c.0).powi(2) + (cur.1 - c.1).powi(2)).sqrt();
                let t0 = (cur.1 - c.1).atan2(cur.0 - c.0);
                let t1 = t0 + nums[2].to_radians();
                let pts = arc(c, (r, 0.0), (0.0, r), t0, t1);
                let end = *pts.last().unwrap();
                if let (Some(col), true) = (pen, down) {
                    flush(&mut d, &mut path, pen, width);
                    d.line(pts, col, width);
                }
                cur = end;
            }
            b"EA" | b"ER" | b"RA" | b"RR" if nums.len() >= 2 => {
                let q = xy(0);
                let o = if cmd[1] == b'R' { (cur.0 + q.0, cur.1 + q.1) } else { q };
                if let Some(c) = pen {
                    let fill = (cmd[0] == b'R').then_some(c);
                    d.area(vec![vec![cur, (o.0, cur.1), o, (cur.0, o.1)]], fill, Some((c, width)));
                }
            }
            _ => {}
        }
    }
    flush(&mut d, &mut path, pen, width);
    Some(d)
}

pub fn hpgl(b: &[u8]) -> Option<Raster> {
    render(&hpgl_drawing(b)?, TARGET)
}

// ================================================================ DXF

fn aci(n: i64) -> u32 {
    match n {
        1 => 0xFFFF0000,
        2 => 0xFFD0B000,
        3 => 0xFF00A000,
        4 => 0xFF00B0B0,
        5 => 0xFF0000FF,
        6 => 0xFFFF00FF,
        8 | 9 => 0xFF808080,
        _ => BLACK,
    }
}

/// AutoCAD DXF in its text form: the entities LINE, CIRCLE, ARC, ELLIPSE,
/// LWPOLYLINE, POLYLINE, SPLINE (as its control polygon), SOLID, POINT,
/// TEXT and MTEXT of the ENTITIES section.  Blocks are not expanded.
pub fn dxf_drawing(b: &[u8]) -> Option<Drawing> {
    let text = crate::fileio::decode_text(b);
    let mut lines = text.lines();
    let mut pairs: Vec<(i32, &str)> = vec![];
    while let (Some(c), Some(v)) = (lines.next(), lines.next()) {
        pairs.push((c.trim().parse().ok()?, v.trim()));
    }
    let start = pairs.iter().position(|&(c, v)| c == 2 && v == "ENTITIES").unwrap_or(0);
    let mut d = Drawing { y_up: true, ..Default::default() };
    // open POLYLINE: (points, closed, colour)
    let mut poly: Option<(Vec<Pt>, bool, u32)> = None;
    let mut i = start;
    while i < pairs.len() {
        if pairs[i].0 != 0 {
            i += 1;
            continue;
        }
        let kind = pairs[i].1;
        let e = pairs[i + 1..].iter().position(|p| p.0 == 0).map(|k| i + 1 + k).unwrap_or(pairs.len());
        let g = &pairs[i + 1..e];
        i = e;
        let f = |code: i32| g.iter().find(|p| p.0 == code).and_then(|p| p.1.parse::<f64>().ok()).unwrap_or(0.0);
        let all = |code: i32| -> Vec<f64> { g.iter().filter(|p| p.0 == code).filter_map(|p| p.1.parse().ok()).collect() };
        let color = aci(f(62) as i64);
        match kind {
            "ENDSEC" if start > 0 => break,
            "LINE" => d.line(vec![(f(10), f(20)), (f(11), f(21))], color, 0.0),
            "CIRCLE" => d.area(vec![circle((f(10), f(20)), f(40))], None, Some((color, 0.0))),
            "ARC" => {
                let (t0, mut t1) = (f(50).to_radians(), f(51).to_radians());
                if t1 <= t0 {
                    t1 += 2.0 * PI;
                }
                d.line(arc((f(10), f(20)), (f(40), 0.0), (0.0, f(40)), t0, t1), color, 0.0);
            }
            "ELLIPSE" => {
                let u = (f(11), f(21));
                let v = (-u.1 * f(40), u.0 * f(40));
                let (t0, t1) = (f(41), if g.iter().any(|p| p.0 == 42) { f(42) } else { 2.0 * PI });
                d.line(arc((f(10), f(20)), u, v, t0, if t1 <= t0 { t1 + 2.0 * PI } else { t1 }), color, 0.0);
            }
            "LWPOLYLINE" | "SPLINE" => {
                let pts: Vec<Pt> = all(10).into_iter().zip(all(20)).collect();
                if kind == "LWPOLYLINE" && f(70) as i64 & 1 == 1 {
                    d.area(vec![pts], None, Some((color, 0.0)));
                } else {
                    d.line(pts, color, 0.0);
                }
            }
            "POLYLINE" => poly = Some((vec![], f(70) as i64 & 1 == 1, color)),
            "VERTEX" => {
                if let Some(p) = &mut poly {
                    p.0.push((f(10), f(20)));
                }
            }
            "SEQEND" => {
                if let Some((pts, closed, c)) = poly.take() {
                    if closed {
                        d.area(vec![pts], None, Some((c, 0.0)));
                    } else {
                        d.line(pts, c, 0.0);
                    }
                }
            }
            "SOLID" | "TRACE" => d.area(vec![vec![(f(10), f(20)), (f(11), f(21)), (f(13), f(23)), (f(12), f(22))]], Some(color), None),
            "POINT" => d.line(vec![(f(10), f(20)), (f(10), f(20))], color, 0.0),
            "TEXT" | "MTEXT" => {
                let s = g.iter().find(|p| p.0 == 1).map(|p| p.1.replace("\\P", " ")).unwrap_or_default();
                let size = if f(40) > 0.0 { f(40) } else { 1.0 };
                d.ops.push(Op::Text { at: (f(10), f(20)), size: size / 0.72, s, color, anchor: 0, top: kind == "MTEXT" });
            }
            _ => {}
        }
    }
    Some(d)
}

pub fn dxf(b: &[u8]) -> Option<Raster> {
    render(&dxf_drawing(b)?, TARGET)
}

// ================================================================ EPS

/// Encapsulated PostScript.  PostScript itself is not interpreted: the
/// picture is the preview that the file carries (TIFF or WMF in a DOS EPS
/// file, or the hex lines of an EPSI preview).  A file without a preview
/// becomes a frame with its name, in the proportions of its bounding box.
pub fn eps(name: &str, b: &[u8]) -> Option<Raster> {
    let le = |o: usize| b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize).unwrap_or(0);
    let part = |o: usize, n: usize| b.get(o..(o + n).min(b.len())).filter(|s| !s.is_empty());
    let mut ps = b;
    if b.starts_with(&[0xC5, 0xD0, 0xD3, 0xC6]) {
        if let Some(r) = part(le(20), le(24)).and_then(crate::pict_tiff::decode) {
            return Some(r);
        }
        if let Some(r) = part(le(12), le(16)).and_then(wmf) {
            return Some(r);
        }
        ps = part(le(4), le(8))?;
    }
    let head = String::from_utf8_lossy(&ps[..ps.len().min(1 << 20)]);
    // EPSI: %%BeginPreview: width height depth lines, then lines of hex digits
    if let Some(at) = head.find("%%BeginPreview:") {
        let mut it = head[at + 15..].lines();
        let nums: Vec<usize> = it.next()?.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if let [w, h, depth, ..] = nums[..] {
            if w > 0 && h > 0 && w * h <= crate::pict::MAX_PIXELS && matches!(depth, 1 | 2 | 4 | 8) {
                let mut data: Vec<u8> = vec![];
                let mut hi: Option<u8> = None;
                for l in it.take_while(|l| !l.starts_with("%%EndPreview")) {
                    for c in l.trim_start_matches('%').chars().filter_map(|c| c.to_digit(16)) {
                        match hi.take() {
                            Some(x) => data.push(x << 4 | c as u8),
                            None => hi = Some(c as u8),
                        }
                    }
                }
                let row = (w * depth).div_ceil(8);
                data.resize(row * h, 0);
                let max = (1usize << depth) - 1;
                let mut px = Vec::with_capacity(w * h);
                for y in 0..h {
                    for x in 0..w {
                        let per = 8 / depth;
                        let v = (data[y * row + x / per] >> (8 - depth * (x % per + 1))) as usize & max;
                        // 0 is white
                        let g = (255 - v * 255 / max) as u8;
                        px.push(rgb(g, g, g));
                    }
                }
                return Some(Raster { w, h, px });
            }
        }
    }
    // no preview: a frame with the name
    let bb: Vec<f64> = head.lines().find_map(|l| l.strip_prefix("%%BoundingBox:")).map(|l| l.split_whitespace().filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let (w, h) = match bb[..] {
        [x0, y0, x1, y1] if x1 > x0 && y1 > y0 => (x1 - x0, y1 - y0),
        _ => (300.0, 200.0),
    };
    let mut d = Drawing { bounds: Some((0.0, 0.0, w, h)), ..Default::default() };
    let m = w.max(h) / 400.0;
    d.area(vec![vec![(m, m), (w - m, m), (w - m, h - m), (m, h - m)]], Some(0xFFF4F4F4), Some((0xFF606060, m * 2.0)));
    let size = (w / 16.0).min(h / 6.0);
    let short: String = name.chars().take(24).collect();
    d.ops.push(Op::Text { at: (w / 2.0, h / 2.0 - size * 0.4), size, s: short, color: BLACK, anchor: 1, top: false });
    d.ops.push(Op::Text { at: (w / 2.0, h / 2.0 + size), size: size * 0.6, s: "PostScript, no preview".into(), color: 0xFF606060, anchor: 1, top: false });
    render(&d, 800)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn at(r: &Raster, fx: f64, fy: f64) -> u32 {
        r.px[((fy * r.h as f64) as usize).min(r.h - 1) * r.w + ((fx * r.w as f64) as usize).min(r.w - 1)]
    }

    fn cmd(class: u16, id: u16, data: &[u8]) -> Vec<u8> {
        let mut v = vec![];
        if data.len() >= 31 {
            v.extend_from_slice(&(class << 12 | id << 5 | 31).to_be_bytes());
            v.extend_from_slice(&(data.len() as u16).to_be_bytes());
        } else {
            v.extend_from_slice(&(class << 12 | id << 5 | data.len() as u16).to_be_bytes());
        }
        v.extend_from_slice(data);
        if data.len() % 2 == 1 {
            v.push(0);
        }
        v
    }
    fn i16s(v: &[i16]) -> Vec<u8> {
        v.iter().flat_map(|x| x.to_be_bytes()).collect()
    }

    /// A CGM built by hand: a red filled rectangle with a blue edge, a
    /// green circle (direct colour), a polyline, a long-form polygon and text.
    pub fn sample_cgm() -> Vec<u8> {
        let mut f = cmd(0, 1, b"\x04Test");
        f.extend(cmd(1, 1, &i16s(&[1])));
        f.extend(cmd(0, 3, b"\x01P"));
        f.extend(cmd(2, 6, &i16s(&[0, 0, 1000, 500]))); // VDC extent
        f.extend(cmd(0, 4, &[]));
        f.extend(cmd(5, 34, &[1, 255, 0, 0, 0, 0, 255])); // colours 1 = red, 2 = blue
        f.extend(cmd(5, 22, &i16s(&[1]))); // solid
        f.extend(cmd(5, 23, &[1]));
        f.extend(cmd(5, 30, &i16s(&[1]))); // edges on
        f.extend(cmd(5, 29, &[2]));
        f.extend(cmd(5, 28, &[0, 8, 0, 0])); // edge width 8.0 (scaled)
        f.extend(cmd(4, 11, &i16s(&[100, 100, 400, 400])));
        f.extend(cmd(5, 30, &i16s(&[0])));
        f.extend(cmd(2, 2, &i16s(&[1]))); // direct colours
        f.extend(cmd(5, 23, &[0, 200, 0]));
        f.extend(cmd(4, 12, &i16s(&[700, 250, 150])));
        f.extend(cmd(5, 4, &[0, 0, 0]));
        f.extend(cmd(5, 3, &[0, 4, 0, 0]));
        f.extend(cmd(4, 1, &i16s(&[0, 20, 1000, 20])));
        // 16 points → 64 bytes, the long form
        let star: Vec<i16> = (0..16).flat_map(|k| [450 + (k * 6) as i16, if k % 2 == 0 { 440 } else { 480 }]).collect();
        f.extend(cmd(4, 7, &i16s(&star)));
        f.extend(cmd(5, 15, &i16s(&[40])));
        let mut t = i16s(&[450, 100, 1]);
        t.extend_from_slice(b"\x02Hi");
        f.extend(cmd(4, 4, &t));
        f.extend(cmd(0, 5, &[]));
        f.extend(cmd(0, 2, &[]));
        f
    }

    #[test]
    fn cgm_by_hand() {
        let f = sample_cgm();
        assert_eq!(crate::pict::sniff("x.cgm", &f), Some(crate::pict::Kind::Cgm));
        let d = cgm_drawing(&f).unwrap();
        assert_eq!(d.bounds, Some((0.0, 500.0, 1000.0, 0.0)));
        assert_eq!(d.ops.len(), 5);
        let r = cgm(&f).unwrap();
        assert_eq!((r.w, r.h), (1600, 800));
        // y grows upwards: the rectangle (100..400) lies in the lower part
        assert_eq!(at(&r, 0.25, 0.5), 0xFFFF0000);
        assert_eq!(at(&r, 0.25, 0.1), 0);
        assert_eq!(at(&r, 0.1, 0.5), 0xFF0000FF, "edge");
        assert_eq!(at(&r, 0.7, 0.5), 0xFF00C800);
        assert_eq!(at(&r, 0.5, 0.96), 0xFF000000, "polyline at y = 20");
        assert!(matches!(&d.ops[4], Op::Text { s, .. } if s == "Hi"));
    }

    fn wrec(func: u16, params: &[i16]) -> Vec<u8> {
        let mut v = ((3 + params.len()) as u32).to_le_bytes().to_vec();
        v.extend_from_slice(&func.to_le_bytes());
        v.extend(params.iter().flat_map(|x| x.to_le_bytes()));
        v
    }

    /// A placeable metafile built by hand.
    pub fn sample_wmf() -> Vec<u8> {
        let mut f = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0];
        f.extend(i16s(&[0, 0, 200, 100]).chunks(2).flat_map(|c| [c[1], c[0]]));
        f.extend_from_slice(&[0x60, 0, 0, 0, 0, 0, 0, 0]);
        f.extend_from_slice(&[1, 0, 9, 0, 0, 3, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0]);
        f.extend(wrec(0x020B, &[0, 0]));
        f.extend(wrec(0x020C, &[100, 200]));
        f.extend(wrec(0x02FC, &[0, 0x00FF, 0x0000, 0])); // brush 0: red
        f.extend(wrec(0x02FA, &[0, 2, 0, 0x0000u16 as i16, 0x00FF])); // pen 1: blue, 2 wide
        f.extend(wrec(0x012D, &[0]));
        f.extend(wrec(0x012D, &[1]));
        f.extend(wrec(0x041B, &[90, 90, 10, 10])); // Rectangle(10, 10, 90, 90)
        f.extend(wrec(0x02FC, &[1, 0, 0, 0])); // brush 2: hollow
        f.extend(wrec(0x012D, &[2]));
        f.extend(wrec(0x0418, &[90, 190, 10, 110])); // Ellipse(110, 10, 190, 90)
        f.extend(wrec(0x0214, &[95, 0]));
        f.extend(wrec(0x0213, &[95, 200]));
        f.extend(wrec(0x0324, &[3, 100, 0, 110, 0, 100, 8]));
        let mut t = vec![2i16, i16::from_le_bytes(*b"Hi")];
        t.extend_from_slice(&[40, 120]);
        f.extend(wrec(0x0521, &t));
        f.extend(wrec(0, &[]));
        f
    }

    #[test]
    fn wmf_by_hand() {
        let f = sample_wmf();
        assert_eq!(crate::pict::sniff("x", &f), Some(crate::pict::Kind::Wmf));
        let d = wmf_drawing(&f).unwrap();
        assert_eq!(d.bounds, Some((0.0, 0.0, 200.0, 100.0)));
        assert_eq!(d.ops.len(), 5);
        let r = wmf(&f).unwrap();
        assert_eq!((r.w, r.h), (1600, 800));
        assert_eq!(at(&r, 0.25, 0.5), 0xFFFF0000);
        assert_eq!(at(&r, 0.05, 0.5), 0xFF0000FF, "pen");
        assert_eq!(at(&r, 0.75, 0.5), 0, "hollow ellipse");
        assert_eq!(at(&r, 0.55, 0.5), 0xFF0000FF, "its outline");
        assert_eq!(at(&r, 0.3, 0.95), 0xFF0000FF, "line");
        assert_eq!(at(&r, 0.02, 0.02), 0);
        // RestoreDC brings the pen back that was selected at SaveDC
        let mut f = sample_wmf();
        f.truncate(f.len() - 6);
        f.extend(wrec(0x001E, &[]));
        f.extend(wrec(0x02FA, &[5, 0, 0, 0, 0])); // a null pen
        f.extend(wrec(0x012D, &[3]));
        f.extend(wrec(0x0127, &[-1]));
        f.extend(wrec(0x0214, &[5, 0]));
        f.extend(wrec(0x0213, &[5, 200]));
        f.extend(wrec(0, &[]));
        assert_eq!(wmf_drawing(&f).unwrap().ops.len(), 6);
    }

    #[test]
    fn hpgl_and_dxf() {
        let d = hpgl_drawing(b"IN;SP1;PU0,0;PD1000,0,1000,500,0,500,0,0;PU500,250;SP2;CI100;PU100,100;LBHi\x03;PA200,200;PD;PR50,0;").unwrap();
        assert_eq!(d.ops.len(), 4);
        assert!(matches!(&d.ops[0], Op::Shape { paths, .. } if paths[0].len() == 5));
        assert!(matches!(&d.ops[1], Op::Shape { stroke: Some((0xFFFF0000, _)), closed: true, .. }));
        assert!(matches!(&d.ops[2], Op::Text { s, .. } if s == "Hi"));
        assert!(matches!(&d.ops[3], Op::Shape { paths, .. } if paths[0] == [(200.0, 200.0), (250.0, 200.0)]));
        let r = hpgl(b"SP1;PA0,0;PD1000,0,1000,500,0,500,0,0;PU;").unwrap();
        assert_eq!(r.w, 1600);
        assert!((r.h as i64 - 800).abs() < 40);
        assert_eq!(at(&r, 0.5, 0.5), 0);
        assert!(r.px.iter().any(|&p| p == 0xFF000000));

        let dxf = "0\nSECTION\n2\nHEADER\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0.0\n20\n0.0\n11\n100.0\n21\n50.0\n0\nCIRCLE\n62\n1\n10\n50\n20\n25\n40\n10\n0\nLWPOLYLINE\n90\n3\n70\n1\n10\n0\n20\n0\n10\n100\n20\n0\n10\n100\n20\n50\n0\nTEXT\n10\n5\n20\n5\n40\n4\n1\nHallo\n0\nENDSEC\n0\nEOF\n";
        let d = dxf_drawing(dxf.as_bytes()).unwrap();
        assert_eq!(d.ops.len(), 4);
        assert!(matches!(&d.ops[1], Op::Shape { stroke: Some((0xFFFF0000, _)), .. }));
        assert!(matches!(&d.ops[2], Op::Shape { paths, closed: true, .. } if paths[0].len() == 3));
        assert!(super::dxf(dxf.as_bytes()).is_some());
    }

    #[test]
    fn eps_previews() {
        // EPSI: 8 × 2, one bit deep
        let epsi = b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 8 2\n%%BeginPreview: 8 2 1 2\n% F0\n% 01\n%%EndPreview\n%%EndComments\nshowpage\n";
        assert_eq!(crate::pict::sniff("a.eps", epsi), Some(crate::pict::Kind::Eps));
        let r = eps("a.eps", epsi).unwrap();
        assert_eq!((r.w, r.h), (8, 2));
        assert_eq!(&r.px[3..5], [0xFF000000, 0xFFFFFFFF]);
        assert_eq!(r.px[15], 0xFF000000);
        // DOS EPS with a TIFF preview
        let tif = crate::pict_tiff::tests::tiff(true, 2, 1, 8, 3, 2, 1, &[1, 2, 3, 4, 5, 6], &[]);
        let ps = b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 2 1\n";
        let mut f = vec![0xC5, 0xD0, 0xD3, 0xC6];
        for v in [30u32, ps.len() as u32, 0, 0, 30 + ps.len() as u32, tif.len() as u32] {
            f.extend_from_slice(&v.to_le_bytes());
        }
        f.extend_from_slice(&[0xFF, 0xFF]);
        f.extend_from_slice(ps);
        f.extend_from_slice(&tif);
        assert_eq!(eps("b.eps", &f).unwrap().px, [rgb(1, 2, 3), rgb(4, 5, 6)]);
        // no preview: a frame in the proportions of the bounding box
        let r = eps("logo.eps", b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 400 100\n%%EndComments\n").unwrap();
        assert_eq!((r.w, r.h), (800, 200));
        assert_eq!(at(&r, 0.1, 0.5), 0xFFF4F4F4);
    }

    /// A drawing exported by LibreOffice as WMF and as EPS (with a TIFF
    /// preview), if the scratch folder with them is there.
    #[test]
    fn files_of_other_programs() {
        let dir = std::path::Path::new("test-out/fmt6/vec");
        let (Ok(w), Ok(e)) = (std::fs::read(dir.join("draw.wmf")), std::fs::read(dir.join("draw.eps"))) else { return };
        let near = |p: u32, q: u32| (0..3).all(|k| ((p >> (8 * k) & 255) as i32 - (q >> (8 * k) & 255) as i32).abs() < 40) && p >> 24 > 200;
        for (name, r) in [("wmf", crate::pict::decode("draw.wmf", &w).unwrap()), ("eps", crate::pict::decode("draw.eps", &e).unwrap())] {
            assert!((r.w as f64 / r.h as f64 - 2.1).abs() < 0.15, "{name}: {} x {}", r.w, r.h);
            assert!(near(at(&r, 0.25, 0.8), 0xFFDD2222), "{name}: rectangle {:08x}", at(&r, 0.25, 0.8));
            assert!(near(at(&r, 0.75, 0.5), 0xFF2244CC), "{name}: ellipse {:08x}", at(&r, 0.75, 0.5));
            assert!(near(at(&r, 0.5, 0.2), 0xFFFFCC00), "{name}: triangle {:08x}", at(&r, 0.5, 0.2));
        }
    }
}
