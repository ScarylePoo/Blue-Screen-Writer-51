//! Built-in pictures: a small set of simple vector pictures of the
//! program's own, made at run time as WordPerfect Graphics 1.0 data, so a
//! box that holds one is an ordinary embedded WPG picture.
//!
//! `get("STAR.WPG")` gives the bytes; `pick` is the list on F5 at the
//! Filename prompt of a graphics box, with a small preview.

use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::Next;
use crate::ui::{Outcome, Screen, Wp};
use std::f64::consts::PI;

type P = (f64, f64);

// colours of the standard palette
const BLACK: u8 = 0;
const BLUE: u8 = 1;
const GREEN: u8 = 2;
const RED: u8 = 4;
const BROWN: u8 = 6;
const LGRAY: u8 = 7;
const DGRAY: u8 = 8;
const LBLUE: u8 = 9;
const LGREEN: u8 = 10;
const LRED: u8 = 12;
const YELLOW: u8 = 14;
const WHITE: u8 = 15;

/// Writer of WPG 1.0 records.  Coordinates: 1/1200 inch, origin at the
/// bottom left.
struct W {
    b: Vec<u8>,
}

impl W {
    fn new(w: u16, h: u16) -> W {
        let mut s = W { b: vec![0xFF, b'W', b'P', b'C', 16, 0, 0, 0, 1, 0x16, 1, 0, 0, 0, 0, 0] };
        let mut d = vec![1, 0];
        d.extend(w.to_le_bytes());
        d.extend(h.to_le_bytes());
        s.rec(0x0F, &d);
        s.pen(Some(BLACK), 14);
        s
    }
    fn rec(&mut self, t: u8, d: &[u8]) {
        self.b.push(t);
        if d.len() < 0xFF {
            self.b.push(d.len() as u8);
        } else {
            self.b.push(0xFF);
            self.b.extend((d.len() as u16).to_le_bytes());
        }
        self.b.extend_from_slice(d);
    }
    /// Fill of what follows (`None` = hollow).
    fn fill(&mut self, c: Option<u8>) -> &mut W {
        self.rec(0x01, &[c.is_some() as u8, c.unwrap_or(0)]);
        self
    }
    /// Outline of what follows (`None` = no outline).
    fn pen(&mut self, c: Option<u8>, w: u16) -> &mut W {
        let [a, b] = w.to_le_bytes();
        self.rec(0x02, &[c.is_some() as u8, c.unwrap_or(0), a, b]);
        self
    }
    fn pts(t: &[P], counted: bool) -> Vec<u8> {
        let mut d = vec![];
        if counted {
            d.extend((t.len() as u16).to_le_bytes());
        }
        for p in t {
            d.extend((p.0.round() as i16).to_le_bytes());
            d.extend((p.1.round() as i16).to_le_bytes());
        }
        d
    }
    fn poly(&mut self, t: &[P]) -> &mut W {
        self.rec(0x08, &W::pts(t, true));
        self
    }
    fn line(&mut self, t: &[P]) -> &mut W {
        self.rec(0x06, &W::pts(t, true));
        self
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut W {
        self.rec(0x07, &W::pts(&[(x, y), (w, h)], false));
        self
    }
    fn ell(&mut self, cx: f64, cy: f64, rx: f64, ry: f64) -> &mut W {
        let mut d = W::pts(&[(cx, cy), (rx, ry)], false);
        for v in [0u16, 0, 360, 0] {
            d.extend(v.to_le_bytes());
        }
        self.rec(0x09, &d);
        self
    }
    fn end(mut self) -> Vec<u8> {
        self.rec(0x10, &[]);
        self.b
    }
}

/// A point on a circle; the angle in degrees, counter-clockwise from east.
fn at(cx: f64, cy: f64, r: f64, deg: f64) -> P {
    (cx + r * (deg * PI / 180.0).cos(), cy + r * (deg * PI / 180.0).sin())
}

/// Points along an arc from `a0` to `a1` degrees.
fn arc(cx: f64, cy: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<P> {
    (0..=n).map(|k| at(cx, cy, r, a0 + (a1 - a0) * k as f64 / n as f64)).collect()
}

/// A star of `n` points (outer radius `r1`, inner `r2`), one point up.
fn star(cx: f64, cy: f64, r1: f64, r2: f64, n: usize) -> Vec<P> {
    (0..2 * n).map(|k| at(cx, cy, if k % 2 == 0 { r1 } else { r2 }, 90.0 + 180.0 * k as f64 / n as f64)).collect()
}

fn diamond(cx: f64, cy: f64, r: f64) -> Vec<P> {
    vec![(cx, cy + r), (cx + r, cy), (cx, cy - r), (cx - r, cy)]
}

const ARROW: [P; 7] = [(100.0, 450.0), (700.0, 450.0), (700.0, 250.0), (1100.0, 600.0), (700.0, 950.0), (700.0, 750.0), (100.0, 750.0)];

fn arrow(f: impl Fn(P) -> P) -> Vec<u8> {
    let mut w = W::new(1200, 1200);
    w.fill(Some(BLUE)).poly(&ARROW.map(f));
    w.end()
}

/// File name, what it shows.
pub const PICTURES: [(&str, &str); 32] = [
    ("ARROW-R.WPG", "Arrow to the right"),
    ("ARROW-L.WPG", "Arrow to the left"),
    ("ARROW-U.WPG", "Arrow up"),
    ("ARROW-D.WPG", "Arrow down"),
    ("ARROW-C.WPG", "Curved arrow"),
    ("STAR.WPG", "Star with five points"),
    ("BURST.WPG", "Burst"),
    ("CHECK.WPG", "Check mark"),
    ("CROSS.WPG", "Cross"),
    ("CHECKBOX.WPG", "Checked box"),
    ("HEART.WPG", "Heart"),
    ("SUN.WPG", "Sun"),
    ("MOON.WPG", "Moon"),
    ("CLOUD.WPG", "Cloud"),
    ("BOLT.WPG", "Lightning"),
    ("PHONE.WPG", "Telephone handset"),
    ("ENVELOPE.WPG", "Envelope"),
    ("HOUSE.WPG", "House"),
    ("TREE.WPG", "Tree"),
    ("FLOWER.WPG", "Flower"),
    ("POINTER.WPG", "Pointer"),
    ("SMILE.WPG", "Smiling face"),
    ("BULB.WPG", "Light bulb"),
    ("WARNING.WPG", "Warning sign"),
    ("SPEECH.WPG", "Speech bubble"),
    ("FRAME-1.WPG", "Frame: thick and thin line"),
    ("FRAME-2.WPG", "Frame with corner squares"),
    ("FRAME-3.WPG", "Frame of diamonds"),
    ("RULE-1.WPG", "Divider with one diamond"),
    ("RULE-2.WPG", "Divider with three diamonds"),
    ("DIAMOND.WPG", "Bullet: diamond"),
    ("DOT.WPG", "Bullet: dot"),
];

fn stem(name: &str) -> String {
    let n = name.trim().rsplit(['\\', '/']).next().unwrap_or("").to_uppercase();
    n.strip_suffix(".WPG").unwrap_or(&n).to_string()
}

/// The canonical file name of a built-in picture (`star` → `STAR.WPG`).
pub fn name_of(name: &str) -> Option<&'static str> {
    let s = stem(name);
    PICTURES.iter().map(|p| p.0).find(|p| p.strip_suffix(".WPG") == Some(s.as_str()))
}

/// The WPG data of a built-in picture, by name (with or without `.WPG`,
/// in any letter case).
pub fn get(name: &str) -> Option<Vec<u8>> {
    let mut w = W::new(1200, 1200);
    match stem(name).as_str() {
        "ARROW-R" => return Some(arrow(|p| p)),
        "ARROW-L" => return Some(arrow(|p| (1200.0 - p.0, p.1))),
        "ARROW-U" => return Some(arrow(|p| (p.1, p.0))),
        "ARROW-D" => return Some(arrow(|p| (p.1, 1200.0 - p.0))),
        "ARROW-C" => {
            let (cx, cy) = (600.0, 350.0);
            let mut t = arc(cx, cy, 560.0, 180.0, 45.0, 24);
            t.extend([at(cx, cy, 700.0, 45.0), at(cx, cy, 480.0, 8.0), at(cx, cy, 260.0, 45.0)]);
            t.extend(arc(cx, cy, 400.0, 45.0, 180.0, 24));
            w.fill(Some(BLUE)).poly(&t);
        }
        "STAR" => {
            w.fill(Some(YELLOW)).poly(&star(600.0, 560.0, 580.0, 225.0, 5));
        }
        "BURST" => {
            w.fill(Some(LRED)).poly(&star(600.0, 600.0, 580.0, 400.0, 16));
        }
        "CHECK" => {
            w.fill(Some(GREEN)).poly(&[(120.0, 560.0), (260.0, 700.0), (470.0, 480.0), (940.0, 1040.0), (1090.0, 900.0), (480.0, 180.0)]);
        }
        "CROSS" => {
            // a plus sign turned by 45 degrees
            let (a, b) = (130.0, 560.0);
            let plus = [(-a, b), (a, b), (a, a), (b, a), (b, -a), (a, -a), (a, -b), (-a, -b), (-a, -a), (-b, -a), (-b, a), (-a, a)];
            let k = 0.5f64.sqrt();
            let t: Vec<P> = plus.iter().map(|&(x, y)| (600.0 + k * (x - y), 600.0 + k * (x + y))).collect();
            w.fill(Some(RED)).poly(&t);
        }
        "CHECKBOX" => {
            w.pen(Some(BLACK), 40).fill(Some(WHITE)).rect(150.0, 150.0, 800.0, 800.0);
            w.pen(Some(BLACK), 14).fill(Some(GREEN)).poly(&[(260.0, 600.0), (380.0, 720.0), (540.0, 520.0), (980.0, 1100.0), (1110.0, 990.0), (550.0, 260.0)]);
        }
        "HEART" => {
            let t: Vec<P> = (0..64)
                .map(|k| {
                    let a = k as f64 * PI / 32.0;
                    let x = 16.0 * a.sin().powi(3);
                    let y = 13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos();
                    (600.0 + 33.0 * x, 640.0 + 33.0 * y)
                })
                .collect();
            w.fill(Some(RED)).poly(&t);
        }
        "SUN" => {
            w.fill(Some(YELLOW)).poly(&star(600.0, 600.0, 580.0, 360.0, 12));
            w.ell(600.0, 600.0, 290.0, 290.0);
        }
        "MOON" => {
            let mut t = arc(600.0, 600.0, 500.0, 60.0, 300.0, 40);
            t.extend(arc(1000.0, 600.0, 458.3, 250.9, 109.1, 30));
            w.fill(Some(YELLOW)).poly(&t);
        }
        "CLOUD" | "SPEECH" => {
            let speech = stem(name) == "SPEECH";
            let parts: &[(f64, f64, f64, f64)] = if speech {
                &[(600.0, 700.0, 520.0, 380.0)]
            } else {
                &[(330.0, 520.0, 250.0, 200.0), (600.0, 660.0, 290.0, 270.0), (860.0, 540.0, 260.0, 220.0), (600.0, 460.0, 380.0, 160.0)]
            };
            let tail = [(330.0, 430.0), (200.0, 80.0), (560.0, 340.0)];
            // the outline of the whole: every part with a thick line, then
            // every part again without a line, a little smaller
            w.pen(Some(BLACK), 30).fill(Some(WHITE));
            for &(x, y, rx, ry) in parts {
                w.ell(x, y, rx, ry);
            }
            if speech {
                w.poly(&tail);
            }
            w.pen(None, 0);
            for &(x, y, rx, ry) in parts {
                w.ell(x, y, rx - 12.0, ry - 12.0);
            }
        }
        "BOLT" => {
            w.fill(Some(YELLOW)).poly(&[(700.0, 1150.0), (300.0, 600.0), (560.0, 600.0), (420.0, 50.0), (920.0, 730.0), (640.0, 730.0), (880.0, 1150.0)]);
        }
        "PHONE" => {
            let (cx, cy) = (600.0, 1000.0);
            let mut t = arc(cx, cy, 620.0, 215.0, 325.0, 24);
            t.extend(arc(cx, cy, 470.0, 325.0, 215.0, 24));
            w.fill(Some(DGRAY)).poly(&t);
            for a in [218.0, 322.0] {
                let p = at(cx, cy, 600.0, a);
                w.ell(p.0, p.1, 150.0, 120.0);
            }
        }
        "ENVELOPE" => {
            w.pen(Some(BLACK), 24).fill(Some(WHITE)).rect(100.0, 300.0, 1000.0, 600.0);
            w.line(&[(100.0, 900.0), (600.0, 540.0), (1100.0, 900.0)]);
            w.line(&[(100.0, 300.0), (470.0, 634.0)]).line(&[(1100.0, 300.0), (730.0, 634.0)]);
        }
        "HOUSE" => {
            w.fill(Some(BROWN)).rect(760.0, 800.0, 110.0, 250.0);
            w.fill(Some(WHITE)).rect(250.0, 150.0, 700.0, 500.0);
            w.fill(Some(RED)).poly(&[(150.0, 650.0), (600.0, 1080.0), (1050.0, 650.0)]);
            w.fill(Some(BROWN)).rect(520.0, 150.0, 160.0, 300.0);
            w.fill(Some(LBLUE)).rect(320.0, 400.0, 140.0, 140.0).rect(740.0, 400.0, 140.0, 140.0);
        }
        "TREE" => {
            w.fill(Some(BROWN)).rect(540.0, 80.0, 120.0, 300.0);
            w.fill(Some(GREEN));
            for (y, half, h) in [(330.0, 420.0, 380.0), (560.0, 340.0, 330.0), (770.0, 250.0, 330.0)] {
                w.poly(&[(600.0 - half, y), (600.0, y + h), (600.0 + half, y)]);
            }
        }
        "FLOWER" => {
            w.pen(Some(GREEN), 36).line(&[(600.0, 560.0), (600.0, 60.0)]);
            w.pen(Some(BLACK), 14).fill(Some(LGREEN));
            w.poly(&[(600.0, 200.0), (780.0, 420.0), (880.0, 330.0), (800.0, 230.0)]).poly(&[(600.0, 150.0), (420.0, 360.0), (320.0, 270.0), (400.0, 170.0)]);
            w.fill(Some(LRED));
            for k in 0..6 {
                let p = at(600.0, 780.0, 215.0, 30.0 + 60.0 * k as f64);
                w.ell(p.0, p.1, 150.0, 150.0);
            }
            w.fill(Some(YELLOW)).ell(600.0, 780.0, 130.0, 130.0);
        }
        "POINTER" => {
            w.pen(Some(BLACK), 24).fill(Some(WHITE)).poly(&[(300.0, 1120.0), (300.0, 250.0), (500.0, 430.0), (640.0, 110.0), (770.0, 170.0), (630.0, 480.0), (910.0, 480.0)]);
        }
        "SMILE" => {
            w.pen(Some(BLACK), 24).fill(Some(YELLOW)).ell(600.0, 600.0, 520.0, 520.0);
            w.fill(Some(BLACK)).ell(420.0, 760.0, 55.0, 85.0).ell(780.0, 760.0, 55.0, 85.0);
            w.pen(Some(BLACK), 36).line(&arc(600.0, 620.0, 310.0, 210.0, 330.0, 20));
        }
        "BULB" => {
            w.fill(Some(YELLOW)).ell(600.0, 740.0, 340.0, 340.0);
            w.fill(Some(LGRAY)).rect(480.0, 240.0, 240.0, 190.0);
            w.line(&[(480.0, 370.0), (720.0, 370.0)]).line(&[(480.0, 305.0), (720.0, 305.0)]);
            w.fill(Some(DGRAY)).rect(540.0, 170.0, 120.0, 70.0);
        }
        "WARNING" => {
            w.pen(Some(BLACK), 40).fill(Some(YELLOW)).poly(&[(600.0, 1100.0), (80.0, 150.0), (1120.0, 150.0)]);
            w.pen(None, 0).fill(Some(BLACK)).poly(&[(550.0, 850.0), (650.0, 850.0), (625.0, 450.0), (575.0, 450.0)]);
            w.ell(600.0, 320.0, 55.0, 55.0);
        }
        "FRAME-1" => {
            w.fill(None).pen(Some(BLACK), 40).rect(40.0, 40.0, 1120.0, 1120.0);
            w.pen(Some(BLACK), 12).rect(110.0, 110.0, 980.0, 980.0);
        }
        "FRAME-2" => {
            w.fill(None).pen(Some(BLACK), 20).rect(100.0, 100.0, 1000.0, 1000.0);
            w.fill(Some(BLACK));
            for (x, y) in [(40.0, 40.0), (1040.0, 40.0), (40.0, 1040.0), (1040.0, 1040.0)] {
                w.rect(x, y, 120.0, 120.0);
            }
        }
        "FRAME-3" => {
            w.pen(None, 0).fill(Some(BLUE));
            for k in 0..12 {
                let v = 60.0 + 98.2 * k as f64;
                for c in [(v, 60.0), (v, 1140.0), (60.0, v), (1140.0, v)] {
                    w.poly(&diamond(c.0, c.1, 40.0));
                }
            }
        }
        "RULE-1" | "RULE-2" => {
            let mut w = W::new(1200, 200);
            let three = stem(name) == "RULE-2";
            let gap = if three { 260.0 } else { 110.0 };
            w.pen(Some(BLACK), 16).line(&[(40.0, 100.0), (600.0 - gap, 100.0)]).line(&[(600.0 + gap, 100.0), (1160.0, 100.0)]);
            w.pen(None, 0).fill(Some(BLACK)).poly(&diamond(600.0, 100.0, 80.0));
            if three {
                w.poly(&diamond(430.0, 100.0, 50.0)).poly(&diamond(770.0, 100.0, 50.0));
            }
            return Some(w.end());
        }
        "DIAMOND" => {
            w.pen(None, 0).fill(Some(BLACK)).poly(&diamond(600.0, 600.0, 520.0));
        }
        "DOT" => {
            w.pen(None, 0).fill(Some(BLACK)).ell(600.0, 600.0, 480.0, 480.0);
        }
        _ => return None,
    }
    Some(w.end())
}

/// The list of built-in pictures.  `done` gets the name and the data of
/// the picture chosen, or `None` when the list was left without a choice.
pub fn pick(done: impl FnOnce(&mut Wp, Option<(String, Vec<u8>)>) -> Next + 'static) -> Box<dyn Screen> {
    Box::new(Picker { sel: 0, done: Some(Box::new(done)) })
}

type Done = Box<dyn FnOnce(&mut Wp, Option<(String, Vec<u8>)>) -> Next>;

struct Picker {
    sel: usize,
    done: Option<Done>,
}

impl Picker {
    fn finish(&mut self, wp: &mut Wp, chosen: bool) -> Outcome {
        let Some(cb) = self.done.take() else { return Outcome::Close };
        let name = PICTURES[self.sel].0;
        match cb(wp, chosen.then(|| get(name).map(|d| (name.to_string(), d))).flatten()) {
            Some(n) => Outcome::Replace(n),
            None => Outcome::Close,
        }
    }
}

/// How many list lines fit.
fn lines(g: &Grid) -> usize {
    g.rows.saturating_sub(if crate::dlg::on() { 8 } else { 5 }).clamp(1, PICTURES.len())
}

impl Screen for Picker {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let last = PICTURES.len() - 1;
        match i {
            Input::Func(Func::Cancel | Func::Exit | Func::Esc) => return self.finish(wp, false),
            Input::Func(Func::Enter) => return self.finish(wp, true),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(last),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(10),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + 10).min(last),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = last,
            Input::Char(c) => {
                let c = c.to_ascii_uppercase();
                let n = PICTURES.len();
                if let Some(k) = (1..=n).map(|d| (self.sel + d) % n).find(|&k| PICTURES[k].0.starts_with(c)) {
                    self.sel = k;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(PICTURES.len() - 1);
        if double { self.finish(wp, true) } else { Outcome::Keep }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = crate::dlg::on();
        let n = lines(g);
        let w = g.cols.min(78);
        let (x, y) = if boxed { crate::dlg::place(g, w, n + 5) } else { (0, 0) };
        let (st, hi) = if boxed { (crate::dlg::BOX, crate::dlg::SEL) } else { (wp.theme.normal, wp.theme.block) };
        if boxed {
            crate::dlg::frame(g, x, y, w, n + 5, "Built-in Pictures");
        } else {
            g.clear(st);
            g.text(0, 0, "Built-in Pictures", wp.theme.bold);
        }
        let list_w = w.saturating_sub(40).max(30);
        let top = self.sel.saturating_sub(n - 1);
        for (k, p) in PICTURES.iter().enumerate().skip(top).take(n) {
            let (line, s) = (y + 2 + k - top, if k == self.sel { hi } else { st });
            let text: String = format!(" {:13}{}", p.0, p.1).chars().take(list_w).collect();
            g.fill_row(line, x + 2, x + 2 + list_w, ' ', s);
            g.text(x + 2, line, &text, s);
            wp.hit(line, x + 2, x + 2 + list_w, crate::ui::HitAction::Select(k));
            if k == self.sel {
                g.cursor = Some((x + 2, line));
            }
        }
        // the picture chosen, two rows of it in each line of the screen
        let rows = n.min(16);
        if w >= list_w + 4 + 2 * rows {
            if let Some(r) = get(PICTURES[self.sel].0).and_then(|b| crate::wpg::render(&b, 2 * rows)) {
                let paper = 0xFFFFFFu32;
                let px = |cx: usize, cy: usize| -> u32 {
                    if cx >= r.w || cy >= r.h {
                        return paper;
                    }
                    let p = r.px[cy * r.w + cx];
                    let a = p >> 24;
                    let mix = |sh: u32| ((p >> sh & 255) * a + (paper >> sh & 255) * (255 - a)) / 255;
                    mix(16) << 16 | mix(8) << 8 | mix(0)
                };
                let (x0, off) = (x + list_w + 4, (2 * rows).saturating_sub(r.h) / 2);
                for line in 0..rows {
                    for col in 0..2 * rows {
                        let (a, b) = (2 * line, 2 * line + 1);
                        let get = |row: usize| if row < off { paper } else { px(col, row - off) };
                        // a cell is about twice as tall as wide: two pixels in it
                        let s = Style::new(Rgb(get(a)), Rgb(get(b)));
                        g.text(x0 + col, y + 2 + line, "▀", s);
                    }
                }
            }
        }
        g.text(x + 2, y + n + 3, "Enter takes the picture; a letter goes to the next name that starts with it", st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_a_wpg_that_draws() {
        for (name, what) in PICTURES {
            assert!(name.len() <= 12 && name.ends_with(".WPG") && !what.is_empty(), "{name}");
            let b = get(name).unwrap_or_else(|| panic!("{name} missing"));
            assert_eq!(&b[..4], b"\xFFWPC", "{name}");
            assert_eq!(*b.last().unwrap(), 0, "{name}: ends with the End record");
            let (w, h) = crate::wpg::size(&b).unwrap();
            assert!(w == 1200 && (h == 1200 || h == 200), "{name}");
            let r = crate::wpg::render(&b, 64).unwrap_or_else(|| panic!("{name} does not draw"));
            let inked = r.px.iter().filter(|p| *p >> 24 > 128).count();
            assert!(inked > 60, "{name}: only {inked} pixels drawn");
            // every picture is recognised as a picture file
            assert!(crate::pict::import(name, &b).is_some(), "{name}");
        }
    }

    /// `CLIPART_OUT=dir cargo test write_the_pictures -- --ignored` writes
    /// the pictures as files, to try them in other programs.
    #[test]
    #[ignore]
    fn write_the_pictures() {
        let dir = std::env::var("CLIPART_OUT").expect("CLIPART_OUT");
        for (name, _) in PICTURES {
            std::fs::write(std::path::Path::new(&dir).join(name), get(name).unwrap()).unwrap();
        }
    }

    #[test]
    fn names_in_any_form() {
        assert_eq!(name_of("star"), Some("STAR.WPG"));
        assert_eq!(name_of("c:\\pics\\Arrow-R.wpg"), Some("ARROW-R.WPG"));
        assert_eq!(name_of("nothere"), None);
        assert!(get("Heart").is_some() && get("heart.wpg") == get("HEART"));
        assert!(get("").is_none());
        // no name twice
        let mut n: Vec<_> = PICTURES.iter().map(|p| p.0).collect();
        n.dedup();
        n.sort();
        n.dedup();
        assert_eq!(n.len(), PICTURES.len());
    }

    #[test]
    fn long_records_keep_their_length() {
        // the heart has 64 points: its record is longer than 254 bytes
        let b = get("HEART").unwrap();
        let r = crate::wpg::render(&b, 100).unwrap();
        assert!(r.px[45 * 100 + 50] >> 24 > 128, "the middle of the heart is filled");
        assert!(r.px[2 * 100 + 2] >> 24 == 0, "the corner is empty");
    }
}
