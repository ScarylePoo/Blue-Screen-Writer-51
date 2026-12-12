//! Lines, borders and fills: one model for table lines, graphics lines,
//! graphics boxes and paragraph, page and column borders.
//!
//! Every type here is small and `Copy`, so the codes that carry them stay
//! `Copy` too.  The data types are fixed; the drawing, the file forms and
//! the screens to choose them are added below by the features that use
//! them.
#![allow(dead_code)]

/// Red, green, blue.
pub type Rgb3 = (u8, u8, u8);

/// Line styles built in.  16 and above are the document's own line styles
/// (`style - USER` is the index in the document's list).
pub const NONE: u8 = 0;
pub const SINGLE: u8 = 1;
pub const DOUBLE: u8 = 2;
pub const DASHED: u8 = 3;
pub const DOTTED: u8 = 4;
pub const THICK: u8 = 5;
pub const EXTRA_THICK: u8 = 6;
pub const THIN_THICK: u8 = 7;
pub const THICK_THIN: u8 = 8;
pub const USER: u8 = 16;

pub const PEN_NAMES: [&str; 9] = ["None", "Single", "Double", "Dashed", "Dotted", "Thick", "Extra Thick", "Thin Thick", "Thick Thin"];

/// One line: its style and its colour (`None` = black, or the colour of
/// the thing it belongs to).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pen {
    pub style: u8,
    pub color: Option<Rgb3>,
}

impl Default for Pen {
    fn default() -> Self {
        Pen { style: SINGLE, color: None }
    }
}

impl Pen {
    pub const fn of(style: u8) -> Pen {
        Pen { style, color: None }
    }
    pub const OFF: Pen = Pen::of(NONE);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum FillKind {
    #[default]
    None,
    /// `pct` % of the foreground colour on the background colour
    Shade,
    /// a pattern of lines or dots, by number (see `PATTERN_NAMES`)
    Pattern(u8),
    /// gradients from `fg` to `bg`
    Linear,
    Radial,
    Rect,
}

pub const PATTERN_NAMES: [&str; 6] = ["Horizontal Lines", "Vertical Lines", "Diagonal Lines 1", "Diagonal Lines 2", "Crosshatch", "Dots"];

/// What is behind the text.  `fg` `None` = black, `bg` `None` = white.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Fill {
    pub kind: FillKind,
    pub pct: u8,
    pub fg: Option<Rgb3>,
    pub bg: Option<Rgb3>,
    /// degrees, for a linear gradient
    pub angle: i16,
}

impl Fill {
    /// The grey shading of 5.1: `pct` % of black.
    pub const fn gray(pct: u8) -> Fill {
        Fill { kind: if pct == 0 { FillKind::None } else { FillKind::Shade }, pct, fg: None, bg: None, angle: 0 }
    }
    pub fn is_none(&self) -> bool {
        self.kind == FillKind::None || (self.kind == FillKind::Shade && self.pct == 0)
    }
}

/// A drop shadow.  `dir`: 0 none, 1 lower right, 2 lower left, 3 upper
/// right, 4 upper left.  `width` in WPU (1/1200 inch).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Shadow {
    pub dir: u8,
    pub width: i32,
    pub color: Option<Rgb3>,
}

/// A whole border: the four sides (left, right, top, bottom), the fill,
/// the room inside and outside (WPU, same order), the corner radius
/// (0 = square corners) and the shadow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Deco {
    pub sides: [Pen; 4],
    pub fill: Fill,
    pub inside: [i32; 4],
    pub outside: [i32; 4],
    pub radius: i32,
    pub shadow: Shadow,
    /// The border style of the document's own (`Document::deco_defs`, by
    /// name) a border of a paragraph, page or columns uses: editing that
    /// style changes this border, never a border that only looks the
    /// same.  `None`: a border of its own (or a style built in).  The
    /// styles themselves keep `None`.
    pub style: Option<&'static str>,
}

impl Deco {
    /// One line style on all four sides and a grey fill.
    pub const fn plain(style: u8, gray: u8) -> Deco {
        Deco { sides: [Pen::of(style); 4], fill: Fill::gray(gray), inside: [0; 4], outside: [0; 4], radius: 0, shadow: Shadow { dir: 0, width: 0, color: None }, style: None }
    }
    /// The look alone (without the border style it uses).
    pub fn look(&self) -> Deco {
        Deco { style: None, ..*self }
    }
    /// The same pen on all four sides?
    pub fn uniform(&self) -> Option<Pen> {
        (self.sides.iter().all(|p| *p == self.sides[0])).then_some(self.sides[0])
    }
}

/// A line style of the document's own: a name, the pattern of dashes
/// (lengths of line and gap in turn, WPU; empty = solid) and the
/// thickness (WPU).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LineDef {
    pub name: String,
    pub pattern: Vec<i32>,
    pub width: i32,
}

// ====================================================================
// The API (stable; tables, graphics boxes, graphics lines and the
// paragraph / page / column borders all use it):
//
// * names (Reveal Codes): `pen_name`, `fill_name`, `deco_text`,
//   `color_name`;
// * geometry: `pen_strokes`, `pen_width`;
// * drawing on a `Page` (shows in Page / Graphics Mode, View Document,
//   print and PDF — everything is made of the page model's rules and
//   placed images): `draw_line`, `fill_rect`, `draw_deco`; the same as
//   parts to put in an order of one's own: `line_parts`, `fill_parts`,
//   `deco_parts` (a `Drawn`);
// * screens (linefill_ui.rs, re-exported here): `pen_screen`,
//   `fill_screen`, `deco_screen`, `color_screen`.  Each takes the
//   current value and a `Done<T>` callback: it is called once, with the
//   new value, when the screen is left with F7 or Enter (not with
//   Cancel or Esc); the screen then closes and the one below it shows
//   again;
// * files (linefill_io.rs, re-exported here): the compact text form
//   (`pen_to_str` …) for the project's own stream and extension
//   attributes, and the Word, DrawingML, RTF, ODT and 6.x forms.
// ====================================================================

pub use crate::linefill_io::*;
pub use crate::linefill_ui::*;

use crate::doc::{Document, LineStyle};
use crate::page::Page;
use crate::raster::{Placed, Raster};

/// The nominal thickness of a single line (WPU) where the caller has
/// none of its own.
pub const NOMINAL: i32 = 6;

impl Pen {
    pub const fn rgb(style: u8, r: u8, g: u8, b: u8) -> Pen {
        Pen { style, color: Some((r, g, b)) }
    }
    pub fn is_none(&self) -> bool {
        self.style == NONE
    }
    /// The pen of one of the seven lines of 5.1 tables.
    pub fn from_line(l: LineStyle) -> Pen {
        Pen::of(l as u8)
    }
    /// The nearest of the seven lines of 5.1.
    pub fn to_line(&self, defs: &[LineDef]) -> LineStyle {
        match self.style {
            s if s < 7 => LineStyle::ALL[s as usize],
            THIN_THICK | THICK_THIN => LineStyle::Double,
            s => match defs.get((s.max(USER) - USER) as usize) {
                Some(d) if !d.pattern.is_empty() => LineStyle::Dashed,
                Some(d) if d.width >= 40 => LineStyle::ExtraThick,
                Some(d) if d.width >= 20 => LineStyle::Thick,
                _ => LineStyle::Single,
            },
        }
    }
}

impl From<LineStyle> for Pen {
    fn from(l: LineStyle) -> Pen {
        Pen::from_line(l)
    }
}

/// `Red`, `50%,20%,10%`; `Black` for none.
pub fn color_name(c: Option<Rgb3>) -> String {
    match c {
        None => "Black".into(),
        Some((r, g, b)) => {
            let (r, g, b) = crate::pcolor::from_rgb((r as u32) << 16 | (g as u32) << 8 | b as u32);
            crate::pcolor::name(r, g, b)
        }
    }
}

/// The name of a line style: built in, or one of `defs` (none given:
/// those of `with_line_names`, as Reveal Codes shows a document's codes).
pub fn style_name(defs: &[LineDef], style: u8) -> String {
    match PEN_NAMES.get(style as usize) {
        Some(n) => n.to_string(),
        None => {
            let k = (style.max(USER) - USER) as usize;
            let own = if defs.is_empty() { NAMES.with(|n| n.borrow().get(k).map(|d| d.name.clone())) } else { defs.get(k).map(|d| d.name.clone()) };
            own.unwrap_or_else(|| format!("Line Style {}", k + 1))
        }
    }
}

thread_local! {
    /// The line styles of the document whose codes are being named.
    static NAMES: std::cell::RefCell<Vec<LineDef>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// `f` with the line styles `defs` to name line style numbers by (the
/// names of codes in Reveal Codes: `reveal::doc_code_text`).
pub fn with_line_names<T>(defs: &[LineDef], f: impl FnOnce() -> T) -> T {
    let old = NAMES.with(|n| std::mem::replace(&mut *n.borrow_mut(), defs.to_vec()));
    let r = f();
    NAMES.with(|n| *n.borrow_mut() = old);
    r
}

/// `Dashed`, `Single,Red`, the name of a line style of the document.
pub fn pen_name(doc: &Document, pen: Pen) -> String {
    pen_name_in(&doc.line_defs, pen)
}

pub fn pen_name_in(defs: &[LineDef], pen: Pen) -> String {
    let n = style_name(defs, pen.style);
    match pen.color {
        Some(_) if pen.style != NONE => format!("{n},{}", color_name(pen.color)),
        _ => n,
    }
}

/// `None`, `10%`, `10% Red`, `Dots`, `Linear Gradient Red-White 45°`.
pub fn fill_name(f: Fill) -> String {
    let colors = |sep: &str| if f.fg.is_some() || f.bg.is_some() { format!(" {}{sep}{}", color_name(f.fg), f.bg.map_or("White".into(), |c| color_name(Some(c)))) } else { String::new() };
    match f.kind {
        _ if f.is_none() => "None".into(),
        FillKind::None => "None".into(),
        FillKind::Shade => match (f.fg, f.bg) {
            (None, None) => format!("{}%", f.pct),
            (fg, None) => format!("{}% {}", f.pct, color_name(fg)),
            _ => format!("{}%{}", f.pct, colors(" on ")),
        },
        FillKind::Pattern(k) => format!("{}{}", PATTERN_NAMES.get(k as usize).copied().unwrap_or("Pattern"), colors(" on ")),
        FillKind::Linear => format!("Linear Gradient{}{}", colors("-"), if f.angle != 0 { format!(" {}\u{b0}", f.angle) } else { String::new() }),
        FillKind::Radial => format!("Radial Gradient{}", colors("-")),
        FillKind::Rect => format!("Rectangular Gradient{}", colors("-")),
    }
}

/// A border as Reveal Codes shows it: `Single`, `Double;Fill 10%`,
/// `L Single,R None,T Thick,B Thick;Round;Shadow`.
pub fn deco_text(d: &Deco) -> String {
    deco_text_in(&[], d)
}

pub fn deco_text_in(defs: &[LineDef], d: &Deco) -> String {
    let mut s = match d.uniform() {
        Some(p) => pen_name_in(defs, p),
        None => ["L", "R", "T", "B"].iter().zip(d.sides).map(|(n, p)| format!("{n} {}", pen_name_in(defs, p))).collect::<Vec<_>>().join(","),
    };
    if !d.fill.is_none() {
        s.push_str(&format!(";Fill {}", fill_name(d.fill)));
    }
    if d.radius > 0 {
        s.push_str(";Round");
    }
    if d.shadow.dir != 0 && d.shadow.width > 0 {
        s.push_str(";Shadow");
    }
    s
}

impl Deco {
    /// No line and no fill: nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.sides.iter().all(|p| p.is_none()) && self.fill.is_none()
    }
    /// Only what `Deco::plain` can say (one pen without colour, a grey
    /// fill)?  Then the line style and the grey.
    pub fn as_plain(&self) -> Option<(u8, u8)> {
        let p = self.uniform()?;
        let grey = match self.fill.kind {
            FillKind::None => 0,
            FillKind::Shade if self.fill.fg.is_none() && self.fill.bg.is_none() => self.fill.pct,
            _ => return None,
        };
        (p.color.is_none() && *self == Deco::plain(p.style, grey)).then_some((p.style, grey))
    }
}

/// The border styles built in: name and what it is.
pub fn deco_presets() -> Vec<(&'static str, Deco)> {
    let sh = |style: u8, w: i32| Deco { shadow: Shadow { dir: 1, width: w, color: None }, ..Deco::plain(style, 0) };
    let sides = |l: u8, r: u8, t: u8, b: u8| Deco { sides: [Pen::of(l), Pen::of(r), Pen::of(t), Pen::of(b)], ..Deco::plain(NONE, 0) };
    vec![
        ("None", Deco::plain(NONE, 0)),
        ("Single", Deco::plain(SINGLE, 0)),
        ("Double", Deco::plain(DOUBLE, 0)),
        ("Dashed", Deco::plain(DASHED, 0)),
        ("Dotted", Deco::plain(DOTTED, 0)),
        ("Thick", Deco::plain(THICK, 0)),
        ("Extra Thick", Deco::plain(EXTRA_THICK, 0)),
        ("Thin Thick", Deco::plain(THIN_THICK, 0)),
        ("Thick Thin", Deco::plain(THICK_THIN, 0)),
        ("Shadow", sh(SINGLE, 100)),
        ("Thick Shadow", sh(THICK, 150)),
        ("Rounded", Deco { radius: 200, ..Deco::plain(SINGLE, 0) }),
        ("Rounded Shadow", Deco { radius: 200, ..sh(SINGLE, 100) }),
        ("Button", Deco { fill: Fill::gray(10), ..sides(SINGLE, THICK, SINGLE, THICK) }),
        ("Top and Bottom", sides(NONE, NONE, SINGLE, SINGLE)),
        ("Thick Top and Bottom", sides(NONE, NONE, THICK, THICK)),
        ("Line Below", sides(NONE, NONE, NONE, SINGLE)),
        ("Line at Left", sides(THICK, NONE, NONE, NONE)),
    ]
}

/// The name of the preset a border is, if it is one.
pub fn preset_name(d: &Deco) -> Option<&'static str> {
    let bare = Deco { fill: Fill::default(), inside: [0; 4], outside: [0; 4], style: None, ..*d };
    deco_presets().into_iter().find(|(n, p)| *p == bare || (*n == "Button" && *p == Deco { inside: [0; 4], outside: [0; 4], style: None, ..*d })).map(|x| x.0)
}

// ============================================================ geometry

/// The strokes a pen makes: how wide the line is across in all, every
/// stroke (offset of its middle from the middle of the line — negative
/// is the first side: above a horizontal line, left of a vertical one,
/// the outside of a box — and its width), and the dashes along it
/// (lengths of line and gap in turn; empty = solid).  WPU.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Strokes {
    pub total: i32,
    pub parts: Vec<(i32, i32)>,
    pub pattern: Vec<i32>,
}

/// `nominal`: the thickness of a single line (0 = `NOMINAL`); a line
/// style of the document has its own thickness unless `nominal` is given.
pub fn pen_strokes(defs: &[LineDef], pen: Pen, nominal: i32) -> Strokes {
    let n = if nominal > 0 { nominal } else { NOMINAL };
    let one = |w: i32, pattern: Vec<i32>| Strokes { total: w, parts: vec![(0, w)], pattern };
    match pen.style {
        NONE => Strokes::default(),
        SINGLE => one(n, vec![]),
        DOUBLE => Strokes { total: 3 * n, parts: vec![(-n, n), (n, n)], pattern: vec![] },
        DASHED => one(n, vec![10 * n, 40 * n / 6]),
        DOTTED => one((n * 4 / 3).max(1), vec![(n * 4 / 3).max(1), (n * 8 / 3).max(2)]),
        THICK => one(5 * n, vec![]),
        EXTRA_THICK => one(9 * n, vec![]),
        THIN_THICK => Strokes { total: 5 * n, parts: vec![(-2 * n, n), (n, 3 * n)], pattern: vec![] },
        THICK_THIN => Strokes { total: 5 * n, parts: vec![(-n, 3 * n), (2 * n, n)], pattern: vec![] },
        s => match defs.get((s.max(USER) - USER) as usize) {
            Some(d) => one(if nominal > 0 { nominal } else { d.width.max(1) }, d.pattern.iter().map(|x| (*x).max(1)).collect()),
            None => one(n, vec![]),
        },
    }
}

/// How wide the line of a pen is across (WPU).
pub fn pen_width(defs: &[LineDef], pen: Pen, nominal: i32) -> i32 {
    pen_strokes(defs, pen, nominal).total
}

// ============================================================= drawing

/// What a drawing function made: fills (to lie behind everything),
/// coloured lines and corner pieces (images too), and black rules.
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    pub back: Vec<Placed>,
    pub lines: Vec<Placed>,
    pub rules: Vec<(i32, i32, i32, i32)>,
}

impl Drawn {
    /// Put all of it on a page: the fills and coloured lines on top of
    /// the images already there, the rules with the rules.
    pub fn onto(self, p: &mut Page) {
        p.images.extend(self.back);
        p.images.extend(self.lines);
        p.rules.extend(self.rules);
    }
    pub fn is_empty(&self) -> bool {
        self.back.is_empty() && self.lines.is_empty() && self.rules.is_empty()
    }
    fn ink(&mut self, color: Option<Rgb3>, x: i32, y: i32, w: i32, h: i32) {
        if w <= 0 || h <= 0 {
            return;
        }
        match color {
            None | Some((0, 0, 0)) => self.rules.push((x, y, w, h)),
            Some(c) => self.lines.push(Placed::solid(x, y, w, h, argb(Some(c), 0))),
        }
    }
}

pub(crate) fn argb(c: Option<Rgb3>, dflt: u32) -> u32 {
    c.map_or(dflt, |(r, g, b)| 0xFF00_0000 | (r as u32) << 16 | (g as u32) << 8 | b as u32)
}

/// Between two opaque colours: `t` 0 = `a`, 1 = `b`.
pub fn mix(a: u32, b: u32, t: f64) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| (((a >> s) & 255) as f64 * (1.0 - t) + ((b >> s) & 255) as f64 * t).round() as u32;
    0xFF00_0000 | ch(16) << 16 | ch(8) << 8 | ch(0)
}

/// Is the point (`u`, `v`) on a line or dot of pattern `k`?
fn pattern_on(k: u8, u: f64, v: f64) -> bool {
    const P: f64 = 60.0;
    const T: f64 = 14.0;
    let m = |x: f64| x.rem_euclid(P);
    match k {
        0 => m(v) < T,
        1 => m(u) < T,
        2 => m(u + v) < T * 1.4,
        3 => m(u - v) < T * 1.4,
        4 => m(u) < T || m(v) < T,
        _ => m(u) < 20.0 && m(v) < 20.0,
    }
}

/// The colour (ARGB, straight alpha) of a fill at the point (`u`, `v`)
/// of an area `w` wide and `h` high.
pub fn fill_at(f: &Fill, u: f64, v: f64, w: f64, h: f64) -> u32 {
    let (fg, bg) = (argb(f.fg, 0xFF00_0000), argb(f.bg, 0xFFFF_FFFF));
    let (cx, cy) = (u - w / 2.0, v - h / 2.0);
    match f.kind {
        FillKind::None => 0,
        FillKind::Shade if f.fg.is_none() && f.bg.is_none() => (f.pct.min(100) as u32 * 255 / 100) << 24,
        FillKind::Shade => mix(bg, fg, f.pct.min(100) as f64 / 100.0),
        FillKind::Pattern(k) => {
            if pattern_on(k, u, v) {
                fg
            } else if f.bg.is_some() {
                bg
            } else {
                0
            }
        }
        FillKind::Linear => {
            let a = (f.angle as f64).to_radians();
            let (dx, dy) = (a.cos(), -a.sin());
            let half = ((w * dx).abs() + (h * dy).abs()) / 2.0;
            mix(fg, bg, if half > 0.0 { (cx * dx + cy * dy) / half * 0.5 + 0.5 } else { 0.0 })
        }
        FillKind::Radial => mix(fg, bg, (cx * cx + cy * cy).sqrt() / ((w * w + h * h).sqrt() / 2.0).max(1.0)),
        FillKind::Rect => mix(fg, bg, (cx.abs() / (w / 2.0).max(1.0)).max(cy.abs() / (h / 2.0).max(1.0))),
    }
}

/// The one colour of a fill that has one (shades), for the forms that
/// know flat colours only; of a gradient or pattern the colour halfway.
pub fn fill_flat(f: &Fill) -> u32 {
    let (fg, bg) = (argb(f.fg, 0xFF00_0000), argb(f.bg, 0xFFFF_FFFF));
    match f.kind {
        FillKind::None => 0xFFFF_FFFF,
        // (a gray shade: the same gray everywhere in the program)
        FillKind::Shade if f.fg.is_none() && f.bg.is_none() => {
            let v = 255 - (f.pct.min(100) as u32 * 255 + 50) / 100;
            0xFF00_0000 | v << 16 | v << 8 | v
        }
        FillKind::Shade => mix(bg, fg, f.pct.min(100) as f64 / 100.0),
        FillKind::Pattern(k) => mix(bg, fg, if k == 4 { 0.4 } else { 0.25 }),
        _ => mix(fg, bg, 0.5),
    }
}

/// A piece of the page painted point by point: `f` gives the colour at
/// a point (WPU, page coordinates).  `res`: WPU for one dot.
fn tile(x: i32, y: i32, w: i32, h: i32, res: i32, f: &dyn Fn(f64, f64) -> u32) -> Option<Placed> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let res = res.max(1);
    let (pw, ph) = (((w + res - 1) / res) as usize, ((h + res - 1) / res) as usize);
    let mut r = Raster::new(pw, ph, 0);
    let mut any = false;
    for j in 0..ph {
        for i in 0..pw {
            let (mut a, mut cr, mut cg, mut cb) = (0u32, 0u32, 0u32, 0u32);
            for (sx, sy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let c = f(x as f64 + (i as f64 + sx) * res as f64, y as f64 + (j as f64 + sy) * res as f64);
                let al = c >> 24;
                a += al;
                cr += ((c >> 16) & 255) * al;
                cg += ((c >> 8) & 255) * al;
                cb += (c & 255) * al;
            }
            if a > 0 {
                any = true;
                r.px[j * pw + i] = (a / 4) << 24 | (cr / a) << 16 | (cg / a) << 8 | (cb / a);
            }
        }
    }
    let rect = (x, y, pw as i32 * res, ph as i32 * res);
    any.then(|| Placed { clip: rect, img: Some(std::sync::Arc::new(r)), color: 0, dst: rect, rot: 0, mirror: false, invert: false, bw: false })
}

/// Distance of a point from the edge of a box with round corners
/// (negative inside).
fn sd_rr(px: f64, py: f64, b: (i32, i32, i32, i32), r: f64) -> f64 {
    let (hx, hy) = ((b.2 - b.0) as f64 / 2.0, (b.3 - b.1) as f64 / 2.0);
    let r = r.min(hx).min(hy).max(0.0);
    let (qx, qy) = ((px - (b.0 as f64 + hx)).abs() - (hx - r), (py - (b.1 as f64 + hy)).abs() - (hy - r));
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}

/// The pieces of the rectangle (`x0`, `y0`)–(`x1`, `y1`) painted with a
/// fill, without the corner squares of side `r`.
fn fill_body(out: &mut Vec<Placed>, f: &Fill, x0: i32, y0: i32, x1: i32, y1: i32, r: i32) {
    let (w, h) = (x1 - x0, y1 - y0);
    if f.is_none() || w <= 0 || h <= 0 {
        return;
    }
    let pieces: Vec<(i32, i32, i32, i32)> = if r > 0 { vec![(x0 + r, y0, w - 2 * r, h), (x0, y0 + r, r, h - 2 * r), (x1 - r, y0 + r, r, h - 2 * r)] } else { vec![(x0, y0, w, h)] };
    let pieces = pieces.into_iter().filter(|p| p.2 > 0 && p.3 > 0);
    if f.kind == FillKind::Shade {
        let c = fill_at(f, 0.0, 0.0, 1.0, 1.0);
        out.extend(pieces.map(|p| Placed::solid(p.0, p.1, p.2, p.3, c)));
        return;
    }
    let long = w.max(h);
    let res = if matches!(f.kind, FillKind::Pattern(_)) { (long / 1500 + 1).max(4) } else { (long / 96).max(4) };
    let Some(whole) = tile(x0, y0, w, h, res, &|px, py| fill_at(f, px - x0 as f64, py - y0 as f64, w as f64, h as f64)) else { return };
    out.extend(pieces.map(|p| Placed { clip: p, ..whole.clone() }));
}

/// A straight stroke: across from `a` (width `w`), along from `from` to
/// `to` with the dashes of `pattern`.
fn stroke(out: &mut Drawn, color: Option<Rgb3>, horizontal: bool, a: i32, w: i32, from: i32, to: i32, pattern: &[i32]) {
    let mut piece = |s: i32, e: i32| {
        if horizontal {
            out.ink(color, s, a, e - s, w)
        } else {
            out.ink(color, a, s, w, e - s)
        }
    };
    if pattern.is_empty() || pattern.iter().sum::<i32>() <= 0 {
        return piece(from, to);
    }
    let (mut x, mut k) = (from, 0usize);
    // (never more pieces than a page can show)
    let mut budget = 20_000;
    while x < to && budget > 0 {
        let len = pattern[k % pattern.len()].max(1);
        if k % 2 == 0 {
            piece(x, (x + len).min(to));
        }
        x += len;
        k += 1;
        budget -= 1;
    }
}

/// One line of a pen from point to point (the middle of the line), as
/// parts.  Horizontal and vertical lines are rules; a slanted one is a
/// painted piece.
pub fn line_parts(out: &mut Drawn, defs: &[LineDef], pen: Pen, nominal: i32, x0: i32, y0: i32, x1: i32, y1: i32) {
    let s = pen_strokes(defs, pen, nominal);
    if s.parts.is_empty() {
        return;
    }
    if y0 == y1 || x0 == x1 {
        let horizontal = y0 == y1 && x0 != x1;
        let (mid, from, to) = if horizontal { (y0, x0.min(x1), x0.max(x1)) } else { (x0, y0.min(y1), y0.max(y1)) };
        for &(off, w) in &s.parts {
            stroke(out, pen.color, horizontal, mid + off - w / 2, w, from, to, &s.pattern);
        }
        return;
    }
    // slanted: the distance from the segment decides
    let half = (s.total + 1) / 2 + 4;
    let (bx, by) = (x0.min(x1) - half, y0.min(y1) - half);
    let (bw, bh) = ((x1 - x0).abs() + 2 * half, (y1 - y0).abs() + 2 * half);
    let c = argb(pen.color, 0xFF00_0000);
    let (ax, ay, dx, dy) = (x0 as f64, y0 as f64, (x1 - x0) as f64, (y1 - y0) as f64);
    let len = (dx * dx + dy * dy).sqrt();
    let period: i32 = s.pattern.iter().sum();
    let res = ((bw.max(bh)) / 1500 + 1).max(4);
    let f = |px: f64, py: f64| {
        let t = ((px - ax) * dx + (py - ay) * dy) / len;
        if t < 0.0 || t > len {
            return 0;
        }
        if period > 0 {
            let mut m = t.rem_euclid(period as f64);
            let mut on = false;
            for (k, l) in s.pattern.iter().enumerate() {
                if m < *l as f64 {
                    on = k % 2 == 0;
                    break;
                }
                m -= *l as f64;
            }
            if !on {
                return 0;
            }
        }
        let d = ((px - ax) * dy - (py - ay) * dx) / len;
        if s.parts.iter().any(|&(off, w)| (d - off as f64).abs() <= (w as f64 / 2.0).max(res as f64 / 2.0)) { c } else { 0 }
    };
    out.lines.extend(tile(bx, by, bw, bh, res, &f));
}

/// A rectangle painted with a fill (corners of radius `radius` cut
/// off), as parts in `out.back`.
pub fn fill_parts(out: &mut Drawn, f: Fill, x: i32, y: i32, w: i32, h: i32, radius: i32) {
    let d = Deco { fill: f, radius, ..Deco::plain(NONE, 0) };
    let got = deco_parts(&[], &d, 0, x, y, x + w, y + h);
    out.back.extend(got.back);
}

/// A whole border around a rectangle, as parts: the middle of its lines
/// runs along (`x0`, `y0`)–(`x1`, `y1`), the fill reaches to there, the
/// shadow lies outside.  (The room inside and outside is the caller's
/// business: see `deco_rect`.)  `nominal`: thickness of a single line,
/// 0 = `NOMINAL`.
pub fn deco_parts(defs: &[LineDef], d: &Deco, nominal: i32, x0: i32, y0: i32, x1: i32, y1: i32) -> Drawn {
    let mut out = Drawn::default();
    if x1 <= x0 || y1 <= y0 {
        return out;
    }
    let st: Vec<Strokes> = d.sides.iter().map(|p| pen_strokes(defs, *p, nominal)).collect();
    let half = |k: usize| (st[k].total + 1) / 2;
    let r = (d.radius.clamp(0, (x1 - x0).min(y1 - y0) / 2) + 2) / 4 * 4;
    // ---- the shadow: the box moved, less the box
    let sh = d.shadow;
    if sh.dir != 0 && sh.width > 0 {
        let s = sh.width;
        let c = argb(sh.color, 0xFF00_0000);
        let hw = (0..4).map(half).max().unwrap_or(0);
        let b = (x0 - hw, y0 - hw, x1 + hw, y1 + hw);
        let (right, lower) = (sh.dir == 1 || sh.dir == 3, sh.dir == 1 || sh.dir == 2);
        // worked out for "lower right", mirrored for the others
        let mx = |x: i32| if right { x } else { b.0 + b.2 - x };
        let my = |y: i32| if lower { y } else { b.1 + b.3 - y };
        let rect = |x: i32, y: i32, w: i32, h: i32| (mx(x).min(mx(x + w)), my(y).min(my(y + h)), w, h);
        let mut solid = |x: i32, y: i32, w: i32, h: i32| {
            if w > 0 && h > 0 {
                let q = rect(x, y, w, h);
                out.back.push(Placed::solid(q.0, q.1, q.2, q.3, c));
            }
        };
        if r == 0 {
            solid(b.2, b.1 + s, s, b.3 - b.1);
            solid(b.0 + s, b.3, b.2 - b.0 - s, s);
        } else {
            let rr = r + hw;
            solid(b.2, b.1 + s + rr, s, b.3 - b.1 - s - 2 * rr);
            solid(b.0 + s + rr, b.3, b.2 - b.0 - s - 2 * rr, s);
            let moved = (b.0 + s, b.1 + s, b.2 + s, b.3 + s);
            let f = |px: f64, py: f64| {
                let (px, py) = (if right { px } else { (b.0 + b.2) as f64 - px }, if lower { py } else { (b.1 + b.3) as f64 - py });
                if sd_rr(px, py, moved, rr as f64) <= 0.0 && sd_rr(px, py, b, rr as f64) > 0.0 { c } else { 0 }
            };
            for (x, y, w, h) in [(b.2 - rr, b.1, rr + s, s + rr), (b.2 - rr, b.3 - rr, rr + s, rr + s), (b.0, b.3 - rr, s + rr, rr + s)] {
                let q = rect(x, y, w, h);
                out.back.extend(tile(q.0, q.1, q.2, q.3, 4, &f));
            }
        }
    }
    // ---- the fill
    fill_body(&mut out.back, &d.fill, x0, y0, x1, y1, r);
    // ---- square corners
    if r == 0 {
        match d.uniform() {
            // the lines of 5.1: corners closed the way table corners are
            Some(p) if p.color.is_none() && p.style < 7 && nominal <= 0 => {
                let mut pg = Page::default();
                crate::page::frame(&mut pg, LineStyle::ALL[p.style as usize], x0, y0, x1, y1);
                out.rules.extend(pg.rules);
            }
            // every stroke a frame of its own
            Some(p) => {
                for &(o, w) in &st[0].parts {
                    let (a, b) = (o - w / 2, o - w / 2 + w);
                    stroke(&mut out, p.color, true, y0 + a, w, x0 + a, x1 - a, &st[0].pattern);
                    stroke(&mut out, p.color, true, y1 - b, w, x0 + a, x1 - a, &st[0].pattern);
                    stroke(&mut out, p.color, false, x0 + a, w, y0 + a, y1 - a, &st[0].pattern);
                    stroke(&mut out, p.color, false, x1 - b, w, y0 + a, y1 - a, &st[0].pattern);
                }
            }
            // sides of their own: each reaches over the ends of its neighbours
            None => {
                for &(o, w) in &st[2].parts {
                    stroke(&mut out, d.sides[2].color, true, y0 + o - w / 2, w, x0 - half(0), x1 + half(1), &st[2].pattern);
                }
                for &(o, w) in &st[3].parts {
                    stroke(&mut out, d.sides[3].color, true, y1 - o - w + w / 2, w, x0 - half(0), x1 + half(1), &st[3].pattern);
                }
                for &(o, w) in &st[0].parts {
                    stroke(&mut out, d.sides[0].color, false, x0 + o - w / 2, w, y0 - half(2), y1 + half(3), &st[0].pattern);
                }
                for &(o, w) in &st[1].parts {
                    stroke(&mut out, d.sides[1].color, false, x1 - o - w + w / 2, w, y0 - half(2), y1 + half(3), &st[1].pattern);
                }
            }
        }
        return out;
    }
    // ---- round corners: the straight parts, then a painted piece for
    // each corner (its fill and its arc, in the pen of the side above
    // or below when that side and the one beside it both have a line)
    for &(o, w) in &st[2].parts {
        stroke(&mut out, d.sides[2].color, true, y0 + o - w / 2, w, x0 + r, x1 - r, &st[2].pattern);
    }
    for &(o, w) in &st[3].parts {
        stroke(&mut out, d.sides[3].color, true, y1 - o - w + w / 2, w, x0 + r, x1 - r, &st[3].pattern);
    }
    for &(o, w) in &st[0].parts {
        stroke(&mut out, d.sides[0].color, false, x0 + o - w / 2, w, y0 + r, y1 - r, &st[0].pattern);
    }
    for &(o, w) in &st[1].parts {
        stroke(&mut out, d.sides[1].color, false, x1 - o - w + w / 2, w, y0 + r, y1 - r, &st[1].pattern);
    }
    let bx = (x0, y0, x1, y1);
    let (w, h) = ((x1 - x0) as f64, (y1 - y0) as f64);
    for (hs, vs, cx, cy) in [(2usize, 0usize, x0, y0), (2, 1, x1 - r, y0), (3, 0, x0, y1 - r), (3, 1, x1 - r, y1 - r)] {
        let both = !d.sides[hs].is_none() && !d.sides[vs].is_none();
        let (pen, s) = (d.sides[hs], &st[hs]);
        let m = ((half(hs).max(half(vs)) + 3) / 4 * 4).max(4);
        let ink = argb(pen.color, 0xFF00_0000);
        let f = |px: f64, py: f64| {
            let dist = sd_rr(px, py, bx, r as f64);
            if both && s.parts.iter().any(|&(o, sw)| (dist + o as f64).abs() <= (sw as f64 / 2.0).max(2.0)) {
                return ink;
            }
            if dist <= 0.0 { fill_at(&d.fill, px - x0 as f64, py - y0 as f64, w, h) } else { 0 }
        };
        // (the lines of a corner without an arc end where the arc would begin)
        let (tx, ty) = (if vs == 0 { cx - m } else { cx }, if hs == 2 { cy - m } else { cy });
        let t = tile(tx, ty, r + m, r + m, 4, &f);
        if both { out.lines.extend(t) } else { out.back.extend(t) }
    }
    out
}

/// The rectangle of the lines of a border around text that takes the
/// rectangle (`x0`, `y0`)–(`x1`, `y1`): the room inside and half of each
/// line further out.
pub fn deco_rect(defs: &[LineDef], d: &Deco, nominal: i32, x0: i32, y0: i32, x1: i32, y1: i32) -> (i32, i32, i32, i32) {
    let g = |k: usize| d.inside[k] + pen_width(defs, d.sides[k], nominal) / 2;
    (x0 - g(0), y0 - g(2), x1 + g(1), y1 + g(3))
}

/// One line of a pen on a page, from point to point.
pub fn draw_line(p: &mut Page, defs: &[LineDef], pen: Pen, nominal: i32, x0: i32, y0: i32, x1: i32, y1: i32) {
    let mut out = Drawn::default();
    line_parts(&mut out, defs, pen, nominal, x0, y0, x1, y1);
    out.onto(p);
}

/// A rectangle of a page painted with a fill.
pub fn fill_rect(p: &mut Page, f: Fill, x: i32, y: i32, w: i32, h: i32) {
    let mut out = Drawn::default();
    fill_parts(&mut out, f, x, y, w, h, 0);
    out.onto(p);
}

/// A whole border on a page (see `deco_parts`).
pub fn draw_deco(p: &mut Page, defs: &[LineDef], d: &Deco, nominal: i32, x0: i32, y0: i32, x1: i32, y1: i32) {
    deco_parts(defs, d, nominal, x0, y0, x1, y1).onto(p);
}

/// A border kept for as long as the program runs (the codes that carry
/// one stay `Copy` and small this way); the same border is kept once.
pub fn intern(d: Deco) -> &'static Deco {
    static KEPT: std::sync::Mutex<Option<std::collections::HashSet<&'static Deco>>> = std::sync::Mutex::new(None);
    let mut g = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let set = g.get_or_insert_with(Default::default);
    match set.get(&d) {
        Some(x) => x,
        None => {
            let x: &'static Deco = Box::leak(Box::new(d));
            set.insert(x);
            x
        }
    }
}

/// The strokes of a pen for a line that is `total` across in all (a
/// graphics line: its thickness is the whole of it).
pub fn pen_strokes_total(defs: &[LineDef], pen: Pen, total: i32) -> Strokes {
    let s = pen_strokes(defs, pen, 0);
    if s.total <= 0 || total <= 0 {
        return s;
    }
    let k = |v: i32| (v as i64 * total as i64 / s.total as i64) as i32;
    Strokes { total, parts: s.parts.iter().map(|&(o, w)| (k(o), k(w).max(1))).collect(), pattern: s.pattern.iter().map(|&x| k(x).max(1)).collect() }
}

/// How thick a graphics line of this pen is when nothing else is said
/// (a single line: 0.013", as in 5.1).
pub fn pen_natural_width(defs: &[LineDef], pen: Pen) -> i32 {
    match pen.style {
        s if s >= USER => defs.get((s - USER) as usize).map_or(16, |d| d.width.max(1)),
        _ => (pen_width(defs, pen, 0) * 16 / NOMINAL).max(1),
    }
}

/// A graphics line: a pen `width` across in all, `gray` % of its colour,
/// from (`x`, `y`) — its upper left corner — `len` long.
pub fn gline_parts(out: &mut Drawn, defs: &[LineDef], pen: Pen, gray: u8, vertical: bool, x: i32, y: i32, len: i32, width: i32) {
    let s = pen_strokes_total(defs, pen, width.max(1));
    let color = match (pen.color, gray.min(100)) {
        (c, 100) => c,
        (c, g) => {
            let v = mix(0xFFFF_FFFF, argb(c, 0xFF00_0000), g as f64 / 100.0);
            Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
        }
    };
    if gray == 0 || len <= 0 {
        return;
    }
    let mid = (if vertical { x } else { y }) + width.max(1) / 2;
    let from = if vertical { y } else { x };
    for &(off, w) in &s.parts {
        stroke(out, color, !vertical, mid + off - w / 2, w, from, from + len, &s.pattern);
    }
}

// ============================================ the whole document's codes

/// Every code of `els` and of the texts its codes hold (notes, headers,
/// footers, watermarks, the text and caption of a box, delayed codes),
/// however deep.
pub fn each_code_in(els: &mut [crate::doc::El], f: &mut dyn FnMut(&mut crate::doc::Code)) {
    use crate::doc::{Code, El};
    use crate::fmt::Fmt;
    for e in els.iter_mut() {
        if let El::Code(c) = e {
            f(c);
            match c {
                Code::Note { els, .. } | Code::HeadFoot { els, .. } | Code::Fmt(Fmt::Delay(_, els)) => each_code_in(els, f),
                Code::GBox(b) => {
                    each_code_in(&mut b.text, f);
                    each_code_in(&mut b.caption, f);
                }
                _ => {}
            }
        }
    }
}

/// Is `f` true of a code of `els` or of a text its codes hold?
pub fn any_code_in(els: &[crate::doc::El], f: &dyn Fn(&crate::doc::Code) -> bool) -> bool {
    use crate::doc::{Code, El};
    use crate::fmt::Fmt;
    els.iter().any(|e| match e {
        El::Code(c) => {
            f(c) || match c {
                Code::Note { els, .. } | Code::HeadFoot { els, .. } | Code::Fmt(Fmt::Delay(_, els)) => any_code_in(els, f),
                Code::GBox(b) => any_code_in(&b.text, f) || any_code_in(&b.caption, f),
                _ => false,
            }
        }
        _ => false,
    })
}

/// Every code of the document: its Document Initial Codes, its text and
/// the codes of its styles, with all they hold.
pub fn each_code(doc: &mut Document, f: &mut dyn FnMut(&mut crate::doc::Code)) {
    each_code_in(&mut doc.initial_codes, f);
    each_code_in(&mut doc.els, f);
    for s in doc.styles.iter_mut() {
        each_code_in(&mut s.on, f);
        each_code_in(&mut s.off, f);
    }
}

/// Is `f` true of a code of the document (as `each_code` finds them)?
pub fn any_code(doc: &Document, f: &dyn Fn(&crate::doc::Code) -> bool) -> bool {
    any_code_in(&doc.initial_codes, f) || any_code_in(&doc.els, f) || doc.styles.iter().any(|s| any_code_in(&s.on, f) || any_code_in(&s.off, f))
}

/// The pens of one code: a graphics line, the border of a paragraph, a
/// page or columns, the lines of a table (`[Cell Look]`, the whole
/// table's), the border of a graphics box.
fn code_pens(c: &mut crate::doc::Code, f: &mut dyn FnMut(&mut Pen)) {
    use crate::doc::Code;
    use crate::fmt::{Border, Fmt};
    use crate::tables::tblx::TblX;
    let border = |b: &mut Border, f: &mut dyn FnMut(&mut Pen)| {
        if b.deco.is_some() {
            let mut d = b.deco();
            let was = d;
            d.sides.iter_mut().for_each(&mut *f);
            if d != was {
                *b = Border::from_deco(d);
            }
        }
    };
    match c {
        Code::GLine(l) => f(&mut l.pen),
        Code::Fmt(Fmt::ParaBorder(Some(b)) | Fmt::PageBorder(Some(b))) => border(b, f),
        Code::Fmt(Fmt::ColBorder(Some(c))) => border(&mut c.b, f),
        Code::TblX(TblX::Look(l)) => l.pens.iter_mut().flatten().for_each(f),
        Code::TblX(TblX::Table(t)) => {
            if let Some(p) = t.line.as_mut() {
                f(p);
            }
            if let Some(d) = t.border {
                let mut d = *d;
                let was = d;
                d.sides.iter_mut().for_each(&mut *f);
                if d != was {
                    t.border = Some(intern(d));
                }
            }
        }
        Code::GBox(b) => {
            if let Some(d) = b.x.deco.as_mut() {
                d.sides.iter_mut().for_each(f);
            }
        }
        _ => {}
    }
}

/// Every pen of the codes of `els` and of the texts they hold
/// (`each_code_in`).
pub fn each_pen_in(els: &mut [crate::doc::El], f: &mut dyn FnMut(&mut Pen)) {
    each_code_in(els, &mut |c| code_pens(c, f));
}

/// Every border of the codes of `els` and of the texts they hold.
pub fn each_deco_in(els: &mut [crate::doc::El], f: &mut dyn FnMut(&mut Deco)) {
    each_code_in(els, &mut |c| code_decos(c, f));
}

/// The pens of one code, to look at.
fn pens_of(c: &crate::doc::Code) -> Vec<Pen> {
    let mut c = c.clone();
    let mut out = vec![];
    code_pens(&mut c, &mut |p| out.push(*p));
    out
}

/// Does a code hold pens at all (only those are copied to be looked at)?
fn has_pens(c: &crate::doc::Code) -> bool {
    use crate::doc::Code;
    use crate::fmt::Fmt;
    matches!(c, Code::GLine(_) | Code::Fmt(Fmt::ParaBorder(Some(_)) | Fmt::PageBorder(Some(_)) | Fmt::ColBorder(Some(_))) | Code::TblX(_) | Code::GBox(_))
}

/// Every pen of the document's codes (graphics lines, the borders of
/// paragraphs, pages, columns and boxes, the lines of tables), wherever
/// they are: the text, the Document Initial Codes, the styles' codes,
/// the notes, headers, boxes and the like.  Not the pens of the
/// document's border and box styles (`each_def_pen`).
pub fn each_pen(doc: &mut Document, f: &mut dyn FnMut(&mut Pen)) {
    each_code(doc, &mut |c| code_pens(c, f));
}

/// The pens of the document's own border styles and box styles.
pub fn each_def_pen(doc: &mut Document, f: &mut dyn FnMut(&mut Pen)) {
    for d in doc.deco_defs.iter_mut() {
        d.1.sides.iter_mut().for_each(&mut *f);
    }
    for s in doc.box_styles.iter_mut() {
        s.deco.sides.iter_mut().for_each(&mut *f);
    }
}

/// Is line style `style` (one of the document's own) used anywhere in
/// the document: by a code (as `each_pen` finds them) or by a border or
/// box style of the document?
pub fn line_def_used(doc: &Document, style: u8) -> bool {
    doc.deco_defs.iter().any(|d| d.1.sides.iter().any(|p| p.style == style))
        || doc.box_styles.iter().any(|s| s.deco.sides.iter().any(|p| p.style == style))
        || any_code(doc, &|c| has_pens(c) && pens_of(c).iter().any(|p| p.style == style))
}

/// A line style number the document has no line style for (`lines` of
/// its own) reads as a single line (the look it has on the screen).
fn fit_pen(lines: usize, p: &mut Pen) {
    if p.style >= USER && (p.style - USER) as usize >= lines {
        p.style = SINGLE;
    }
}

/// A border that names a border style `defs` do not have, or have with
/// another look, is a border of its own: the look in the code is what
/// the border is, the name only a link to the style.
fn fit_deco(defs: &[(String, Deco)], d: &mut Deco) {
    if let Some(n) = d.style {
        d.style = defs.iter().find(|x| x.0.eq_ignore_ascii_case(n)).filter(|x| x.1.look() == d.look()).map(|x| style_ref(&x.0));
    }
}

/// Elements that come into a document whose line styles are `lines` many
/// and whose border styles are `defs` (Undo, Redo, Undelete, the
/// clipboard, a block, a file retrieved): line style numbers it has no
/// line style for read as single lines, and a border that names a style
/// it does not have, or has with another look, keeps its look as a
/// border of its own.
pub fn fit_els(lines: usize, defs: &[(String, Deco)], els: &mut [crate::doc::El]) {
    each_code_in(els, &mut |c| {
        code_pens(c, &mut |p| fit_pen(lines, p));
        code_decos(c, &mut |d| fit_deco(defs, d));
    });
}

/// `fit_els` for elements coming into `doc`.
pub fn fit_in(doc: &Document, els: &mut [crate::doc::El]) {
    fit_els(doc.line_defs.len(), &doc.deco_defs, els);
}

/// `fit_els` for the text of `doc` (after Undo and Redo).
pub fn fit_text(doc: &mut Document) {
    let defs = std::mem::take(&mut doc.deco_defs);
    fit_els(doc.line_defs.len(), &defs, &mut doc.els);
    doc.deco_defs = defs;
}

/// The whole document made to fit its own styles: no line style number
/// without a line style (it reads as single: in the codes, the border
/// styles and the box styles), no border that names a style it does not
/// look like.  Never changes how anything looks.
pub fn settle_doc(doc: &mut Document) {
    let n = doc.line_defs.len();
    each_def_pen(doc, &mut |p| fit_pen(n, p));
    let defs = doc.deco_defs.clone();
    each_code(doc, &mut |c| {
        code_pens(c, &mut |p| fit_pen(n, p));
        code_decos(c, &mut |d| fit_deco(&defs, d));
    });
}

// ======================================= border and fill styles (own)

/// Every border style there is to choose from: the ones built in, then
/// the document's own.
pub fn border_styles(doc: &Document) -> Vec<(String, Deco)> {
    deco_presets().into_iter().map(|(n, d)| (n.to_string(), d)).chain(doc.deco_defs.iter().cloned()).collect()
}

/// The name of the border style a border is: the style of the document's
/// own it uses (`Deco::style`), else one built in (lines, corners and
/// shadow are the same).  A border that only looks like a style of the
/// document is not that style.
pub fn border_style_name(doc: &Document, d: &Deco) -> Option<String> {
    deco_def_of(doc, d).map(|k| doc.deco_defs[k].0.clone()).or_else(|| preset_name(d).map(|n| n.to_string()))
}

/// The border style of the document's own a border uses (its place in
/// `deco_defs`).
pub fn deco_def_of(doc: &Document, d: &Deco) -> Option<usize> {
    let n = d.style?;
    doc.deco_defs.iter().position(|x| x.0.eq_ignore_ascii_case(n))
}

/// A name kept for as long as the program runs (the border style a
/// border uses: `Deco::style`); the same name is kept once.
pub fn style_ref(name: &str) -> &'static str {
    static KEPT: std::sync::Mutex<Option<std::collections::HashSet<&'static str>>> = std::sync::Mutex::new(None);
    let mut g = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let set = g.get_or_insert_with(Default::default);
    match set.get(name) {
        Some(x) => x,
        None => {
            let x: &'static str = Box::leak(name.to_string().into_boxed_str());
            set.insert(x);
            x
        }
    }
}

/// Border style `k` of the document as a border that uses it.
pub fn styled(doc: &Document, k: usize) -> Option<Deco> {
    doc.deco_defs.get(k).map(|x| Deco { style: Some(style_ref(&x.0)), ..x.1.look() })
}

/// A border as it goes into a code: one that names a style of the
/// document but no longer looks like it (changed after the style was
/// chosen) is a border of its own.
pub fn settled(doc: &Document, d: Deco) -> Deco {
    match deco_def_of(doc, &d) {
        Some(k) if doc.deco_defs[k].1.look() == d.look() => Deco { style: Some(style_ref(&doc.deco_defs[k].0)), ..d },
        _ => d.look(),
    }
}

/// A border after border style `k` of `border_styles` was chosen: a
/// style built in sets lines, corners and shadow (fill and spacing
/// stay, unless it brings a fill); one of the document's own is taken
/// whole, and the border then uses it.
pub fn with_border_style(doc: &Document, old: Deco, k: usize) -> Deco {
    let presets = deco_presets();
    match presets.get(k) {
        Some((_, p)) => Deco { fill: if p.fill.is_none() { old.fill } else { p.fill }, inside: old.inside, outside: old.outside, ..*p },
        None => styled(doc, k - presets.len()).unwrap_or(old),
    }
}

/// The border of one code (a paragraph's, a page's, columns').
fn code_decos(c: &mut crate::doc::Code, f: &mut dyn FnMut(&mut Deco)) {
    use crate::doc::Code;
    use crate::fmt::{Border, Fmt};
    let one = |b: &mut Border, f: &mut dyn FnMut(&mut Deco)| {
        let mut d = b.deco();
        let was = d;
        f(&mut d);
        if d != was {
            *b = Border::from_deco(d);
        }
    };
    match c {
        Code::Fmt(Fmt::ParaBorder(Some(b)) | Fmt::PageBorder(Some(b))) => one(b, f),
        Code::Fmt(Fmt::ColBorder(Some(c))) => one(&mut c.b, f),
        _ => {}
    }
}

/// The border style a border code uses.
fn code_style(c: &crate::doc::Code) -> Option<&'static str> {
    use crate::doc::Code;
    use crate::fmt::Fmt;
    match c {
        Code::Fmt(Fmt::ParaBorder(Some(b)) | Fmt::PageBorder(Some(b))) => b.deco.and_then(|d| d.style),
        Code::Fmt(Fmt::ColBorder(Some(c))) => c.b.deco.and_then(|d| d.style),
        _ => None,
    }
}

/// Is border style `name` of the document used by a border, anywhere in
/// the document (as `each_code` finds them)?
pub fn deco_def_used(doc: &Document, name: &str) -> bool {
    any_code(doc, &|c| code_style(c).is_some_and(|n| n.eq_ignore_ascii_case(name)))
}

/// Every border of the document's codes (paragraphs, pages, columns),
/// wherever they are (as `each_code` finds them), to change them.
pub fn each_deco(doc: &mut Document, f: &mut dyn FnMut(&mut Deco)) {
    each_code(doc, &mut |c| code_decos(c, f));
}

/// A document written before borders named their style (2.0.9 and
/// older; `#bdef` without the name behind it): a border that looks like
/// exactly one style of the document's own is taken to use it, as those
/// versions treated it (editing the style changed it), also when that
/// look is a plain border or one built in.  Only where those versions
/// reached when a style was edited: the text and the Document Initial
/// Codes (not the borders in notes, headers or styles).  Two styles that
/// look alike: neither.  Never changes a look.
pub fn infer_styles(doc: &mut Document) {
    use crate::doc::El;
    let defs = doc.deco_defs.clone();
    let mut one = |x: &mut Deco| {
        if x.style.is_some() {
            return;
        }
        let same: Vec<&(String, Deco)> = defs.iter().filter(|d| d.1.look() == x.look()).collect();
        if let [d] = same[..] {
            x.style = Some(style_ref(&d.0));
        }
    };
    for e in doc.initial_codes.iter_mut().chain(doc.els.iter_mut()) {
        if let El::Code(c) = e {
            code_decos(c, &mut one);
        }
    }
}

thread_local! {
    /// (tests) `after_load` switched off: the corpus test reads every
    /// file with and without it to compare.
    static NO_REPAIR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// (tests) Read documents without `after_load`.
#[cfg(test)]
pub fn without_repair<T>(f: impl FnOnce() -> T) -> T {
    NO_REPAIR.with(|c| c.set(true));
    let r = f();
    NO_REPAIR.with(|c| c.set(false));
    r
}

/// A document just read (this program's own file, once for the whole
/// document with its own styles): a line style number with no line style
/// of the document behind it reads as a single line (the look it had),
/// wherever it is; with `old` (a file of a version whose borders did not
/// name their style) the borders that are a style of the document are
/// found by their look (`infer_styles`); a border that names a style it
/// does not look like keeps its look as a border of its own.  The look
/// stored in a code is never changed.
pub fn after_load(doc: &mut Document, old: bool) {
    if NO_REPAIR.with(|c| c.get()) {
        return;
    }
    let n = doc.line_defs.len();
    each_def_pen(doc, &mut |p| fit_pen(n, p));
    each_pen(doc, &mut |p| fit_pen(n, p));
    if old && !doc.deco_defs.is_empty() {
        infer_styles(doc);
    }
    settle_doc(doc);
}

// ------------------------------------------------ changes of the styles

/// A change of the document's own styles that changes codes: what it did
/// is done again to a text that comes back from before it (Cancel of a
/// Format box: `replay`), by what the styles are, not by their places.
#[derive(Clone, Debug, PartialEq)]
pub enum DefEvent {
    /// Line style `k` (its place in `line_defs`) deleted: its lines are
    /// single lines, the numbers of the ones behind it one less.
    LineDeleted(usize),
    /// Border style `name` is now `new`; the borders that used it and
    /// had its look `old` have the new look.
    DecoSet { name: String, old: Deco, new: Deco },
    DecoRenamed { old: String, new: String },
    /// Its borders keep their look as borders of their own.
    DecoDeleted(String),
}

thread_local! {
    static EVENTS: std::cell::RefCell<Vec<DefEvent>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Where the list of changes stands now.
pub fn events_mark() -> usize {
    EVENTS.with(|e| e.borrow().len())
}

/// The changes made since `mark`.
pub fn events_since(mark: usize) -> Vec<DefEvent> {
    EVENTS.with(|e| e.borrow().get(mark..).map(|s| s.to_vec()).unwrap_or_default())
}

/// Note a change (once, however many texts of the document it is made in).
pub fn log_event(ev: DefEvent) {
    EVENTS.with(|e| e.borrow_mut().push(ev));
}

/// Do a change of the styles to `doc`: to its styles (unless
/// `codes_only`: they are changed already) and to its codes.
pub fn apply_event(doc: &mut Document, ev: &DefEvent, codes_only: bool) {
    match ev {
        DefEvent::LineDeleted(k) => {
            if !codes_only {
                if *k >= doc.line_defs.len() {
                    return;
                }
                doc.line_defs.remove(*k);
            }
            let mut renumber = |p: &mut Pen| renumber_pen(*k, p);
            each_pen(doc, &mut renumber);
            if !codes_only {
                each_def_pen(doc, &mut renumber);
            }
        }
        DefEvent::DecoSet { name, old, new } => {
            let new = new.look();
            if !codes_only {
                match doc.deco_defs.iter().position(|x| x.0.eq_ignore_ascii_case(name)) {
                    Some(k) => doc.deco_defs[k] = (name.clone(), new),
                    None => doc.deco_defs.push((name.clone(), new)),
                }
            }
            let n = style_ref(name);
            let old = old.look();
            each_deco(doc, &mut |x| {
                if x.style.is_some_and(|s| s.eq_ignore_ascii_case(name)) {
                    *x = if x.look() == old { Deco { style: Some(n), ..new } } else { x.look() };
                }
            });
        }
        DefEvent::DecoRenamed { old, new } => {
            if !codes_only {
                match doc.deco_defs.iter().position(|x| x.0.eq_ignore_ascii_case(old)) {
                    Some(k) => doc.deco_defs[k].0 = new.clone(),
                    None => return,
                }
            }
            let n = style_ref(new);
            each_deco(doc, &mut |x| {
                if x.style.is_some_and(|s| s.eq_ignore_ascii_case(old)) {
                    x.style = Some(n);
                }
            });
        }
        DefEvent::DecoDeleted(name) => {
            if !codes_only {
                doc.deco_defs.retain(|x| !x.0.eq_ignore_ascii_case(name));
            }
            each_deco(doc, &mut |x| {
                if x.style.is_some_and(|s| s.eq_ignore_ascii_case(name)) {
                    *x = x.look();
                }
            });
        }
    }
    settle_doc(doc);
}

/// A pen after line style `k` was deleted: its own lines are single
/// lines, the numbers of the styles behind it one less.
fn renumber_pen(k: usize, p: &mut Pen) {
    let gone = USER as usize + k;
    if p.style as usize == gone {
        p.style = SINGLE;
    } else if p.style as usize > gone {
        p.style -= 1;
    }
}

/// Elements kept aside from a document (a block moved or copied, the
/// clipboard) made to read as before after its line style `k` was
/// deleted.
pub fn renumber_els(els: &mut [crate::doc::El], k: usize) {
    each_code_in(els, &mut |c| code_pens(c, &mut |p| renumber_pen(k, p)));
}

/// The text of a document came back (Cancel of a box) from before the
/// changes `evs` of its styles: they are done to its codes too (by what
/// the styles are: one renamed keeps its borders, one deleted leaves
/// single lines and borders of their own, never the style that took its
/// place), and the whole is made to fit the styles as they are now.
pub fn replay(doc: &mut Document, evs: &[DefEvent]) {
    for ev in evs {
        apply_event(doc, ev, true);
    }
    settle_doc(doc);
}

/// `replay` for the text of `doc` alone (its Initial Codes and styles
/// had the changes made to them already).
pub fn replay_text(doc: &mut Document, evs: &[DefEvent]) {
    let mut t = Document { els: std::mem::take(&mut doc.els), line_defs: doc.line_defs.clone(), deco_defs: doc.deco_defs.clone(), ..Default::default() };
    replay(&mut t, evs);
    doc.els = t.els;
}

/// Rename border style `k` of the document; the borders that use it
/// follow.  False: another style has that name already.
pub fn rename_deco_def(doc: &mut Document, k: usize, name: &str) -> bool {
    if k >= doc.deco_defs.len() || doc.deco_defs.iter().enumerate().any(|(j, x)| j != k && x.0.eq_ignore_ascii_case(name)) {
        return false;
    }
    let old = doc.deco_defs[k].0.clone();
    apply_event(doc, &DefEvent::DecoRenamed { old, new: name.to_string() }, false);
    true
}

/// Take border style `k` out of the document's list; a border that still
/// names it keeps its look as a border of its own.
pub fn delete_deco_def(doc: &mut Document, k: usize) {
    if let Some(name) = doc.deco_defs.get(k).map(|x| x.0.clone()) {
        apply_event(doc, &DefEvent::DecoDeleted(name), false);
    }
}

/// The name of the fill style of the document a fill is.
pub fn fill_style_name(doc: &Document, f: &Fill) -> Option<String> {
    doc.fill_defs.iter().find(|x| x.1 == *f).map(|x| x.0.clone())
}

/// The change `set_deco_def` makes.
pub fn deco_set_event(doc: &Document, name: &str, d: Deco) -> DefEvent {
    let old = doc.deco_defs.iter().find(|x| x.0.eq_ignore_ascii_case(name)).map_or(d.look(), |x| x.1.look());
    DefEvent::DecoSet { name: name.to_string(), old, new: d.look() }
}

/// Put a border style into the document's list under `name`.  A style
/// of that name is replaced, and the borders of paragraphs, pages and
/// columns that use that style (`Deco::style`; not those that only look
/// the same) and had its look become the new one, wherever they are.
pub fn set_deco_def(doc: &mut Document, name: &str, d: Deco) {
    let ev = deco_set_event(doc, name, d);
    apply_event(doc, &ev, false);
}

/// The same for a fill style: the borders with that fill get the new one.
pub fn set_fill_def(doc: &mut Document, name: &str, f: Fill) {
    match doc.fill_defs.iter().position(|x| x.0.eq_ignore_ascii_case(name)) {
        Some(k) => {
            let old = doc.fill_defs[k].1;
            doc.fill_defs[k] = (name.to_string(), f);
            each_deco(doc, &mut |x| {
                if x.fill == old {
                    x.fill = f;
                }
            });
            for d in doc.deco_defs.iter_mut().filter(|d| d.1.fill == old) {
                d.1.fill = f;
            }
        }
        None => doc.fill_defs.push((name.to_string(), f)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red() -> Option<Rgb3> {
        Some((255, 0, 0))
    }

    #[test]
    fn linefill_names_for_reveal_codes() {
        let mut doc = Document::new();
        doc.line_defs.push(LineDef { name: "Rail".into(), pattern: vec![60, 30], width: 20 });
        assert_eq!(pen_name(&doc, Pen::of(DASHED)), "Dashed");
        assert_eq!(pen_name(&doc, Pen::rgb(SINGLE, 171, 0, 0)), "Single,Red");
        assert_eq!(pen_name(&doc, Pen::of(USER)), "Rail");
        assert_eq!(pen_name(&doc, Pen::of(USER + 3)), "Line Style 4");
        assert_eq!(pen_name(&doc, Pen::OFF), "None");
        assert_eq!(fill_name(Fill::default()), "None");
        assert_eq!(fill_name(Fill::gray(10)), "10%");
        assert_eq!(fill_name(Fill { kind: FillKind::Shade, pct: 20, fg: Some((171, 0, 0)), bg: None, angle: 0 }), "20% Red");
        assert_eq!(fill_name(Fill { kind: FillKind::Pattern(5), ..Fill::default() }), "Dots");
        assert_eq!(fill_name(Fill { kind: FillKind::Linear, pct: 100, fg: Some((0, 0, 171)), bg: None, angle: 45 }), "Linear Gradient Blue-White 45\u{b0}");
        assert_eq!(fill_name(Fill { kind: FillKind::Radial, pct: 100, fg: None, bg: None, angle: 0 }), "Radial Gradient");
        assert_eq!(deco_text(&Deco::plain(SINGLE, 0)), "Single");
        assert_eq!(deco_text(&Deco::plain(DOUBLE, 10)), "Double;Fill 10%");
        let d = Deco { sides: [Pen::of(SINGLE), Pen::OFF, Pen::of(THICK), Pen::of(THICK)], radius: 200, shadow: Shadow { dir: 1, width: 100, color: None }, ..Deco::plain(NONE, 0) };
        assert_eq!(deco_text(&d), "L Single,R None,T Thick,B Thick;Round;Shadow");
        assert_eq!(preset_name(&Deco::plain(THIN_THICK, 20)), Some("Thin Thick"));
        assert_eq!(preset_name(&d), None);
        assert!(deco_presets().iter().all(|(n, p)| preset_name(p) == Some(*n)));
    }

    #[test]
    fn linefill_strokes_of_every_pen() {
        // the lines of 5.1 keep the measures page.rs draws tables with
        assert_eq!(pen_strokes(&[], Pen::of(SINGLE), 0), Strokes { total: 6, parts: vec![(0, 6)], pattern: vec![] });
        assert_eq!(pen_strokes(&[], Pen::of(DOUBLE), 0).parts, [(-6, 6), (6, 6)]);
        assert_eq!(pen_strokes(&[], Pen::of(DASHED), 0).pattern, [60, 40]);
        assert_eq!((pen_width(&[], Pen::of(THICK), 0), pen_width(&[], Pen::of(EXTRA_THICK), 0), pen_width(&[], Pen::OFF, 0)), (30, 54, 0));
        // thin outside, thick inside, and the other way round
        assert_eq!(pen_strokes(&[], Pen::of(THIN_THICK), 0).parts, [(-12, 6), (6, 18)]);
        assert_eq!(pen_strokes(&[], Pen::of(THICK_THIN), 0).parts, [(-6, 18), (12, 6)]);
        // the document's own: its thickness and dashes; a nominal thickness rules
        let defs = [LineDef { name: "x".into(), pattern: vec![100, 50], width: 24 }];
        assert_eq!(pen_strokes(&defs, Pen::of(USER), 0), Strokes { total: 24, parts: vec![(0, 24)], pattern: vec![100, 50] });
        assert_eq!(pen_width(&defs, Pen::of(USER), 10), 10);
        assert_eq!(pen_strokes(&defs, Pen::of(USER + 1), 0).total, 6);
        // a graphics line: its thickness is the whole of it
        let s = pen_strokes_total(&[], Pen::of(DOUBLE), 48);
        assert_eq!((s.total, s.parts), (48, vec![(-16, 16), (16, 16)]));
        assert_eq!((pen_natural_width(&[], Pen::of(SINGLE)), pen_natural_width(&[], Pen::of(DOUBLE)), pen_natural_width(&defs, Pen::of(USER))), (16, 48, 24));
    }

    #[test]
    fn linefill_lines_on_a_page() {
        // black: rules; in colour: flat images, so every output shows them
        let mut p = Page::default();
        draw_line(&mut p, &[], Pen::of(SINGLE), 0, 1000, 2000, 3000, 2000);
        assert_eq!((p.rules.clone(), p.images.len()), (vec![(1000, 1997, 2000, 6)], 0));
        let mut p = Page::default();
        draw_line(&mut p, &[], Pen { style: DOUBLE, color: red() }, 0, 1000, 2000, 1000, 3000);
        assert!(p.rules.is_empty());
        assert_eq!(p.images.iter().map(|i| (i.clip, i.color)).collect::<Vec<_>>(), [((991, 2000, 6, 1000), 0xFFFF0000), ((1003, 2000, 6, 1000), 0xFFFF0000)]);
        // dashes end with the line; a pattern of the document's own
        let mut p = Page::default();
        draw_line(&mut p, &[], Pen::of(DASHED), 0, 2000, 1000, 3000, 1000);
        assert_eq!((p.rules.len(), p.rules[0], p.rules[9]), (10, (2000, 997, 60, 6), (2900, 997, 60, 6)));
        let defs = [LineDef { name: "x".into(), pattern: vec![100, 50, 20, 50], width: 20 }];
        let mut p = Page::default();
        draw_line(&mut p, &defs, Pen::of(USER), 0, 0, 500, 440, 500);
        assert_eq!(p.rules, [(0, 490, 100, 20), (150, 490, 20, 20), (220, 490, 100, 20), (370, 490, 20, 20)]);
        // a nominal thickness
        let mut p = Page::default();
        draw_line(&mut p, &[], Pen::of(THICK), 10, 0, 100, 100, 100);
        assert_eq!(p.rules, [(0, 75, 100, 50)]);
        // nothing for no line
        let mut p = Page::default();
        draw_line(&mut p, &[], Pen::OFF, 0, 0, 0, 100, 0);
        assert!(p.rules.is_empty() && p.images.is_empty());
        // a slanted line is a painted piece with ink along the diagonal only
        let mut p = Page::default();
        draw_line(&mut p, &[], Pen { style: THICK, color: red() }, 0, 0, 0, 400, 400);
        let im = p.images[0].img.as_ref().unwrap();
        let at = |x: usize, y: usize| im.px[y * im.w + x];
        assert_eq!(at(im.w / 2, im.h / 2), 0xFFFF0000);
        assert_eq!((at(im.w - 2, 1), at(1, im.h - 2)), (0, 0));
    }

    #[test]
    fn linefill_fills_on_a_page() {
        // a gray shade is black with an alpha, as the fills of 5.1
        let mut p = Page::default();
        fill_rect(&mut p, Fill::gray(10), 100, 200, 300, 400);
        assert_eq!(p.images.iter().map(|i| (i.clip, i.color, i.img.is_some())).collect::<Vec<_>>(), [((100, 200, 300, 400), 25 << 24, false)]);
        // a shade of a colour on a colour: the mixture
        let mut p = Page::default();
        fill_rect(&mut p, Fill { kind: FillKind::Shade, pct: 50, fg: red(), bg: Some((0, 0, 255)), angle: 0 }, 0, 0, 100, 100);
        assert_eq!(p.images[0].color, 0xFF800080);
        fill_rect(&mut p, Fill::default(), 0, 0, 100, 100);
        assert_eq!(p.images.len(), 1);
        // gradients: from the foreground to the background
        let px = |f: Fill, u: f64, v: f64| fill_at(&f, u, v, 1000.0, 500.0);
        let g = |kind, angle| Fill { kind, pct: 100, fg: red(), bg: Some((0, 0, 255)), angle };
        assert_eq!((px(g(FillKind::Linear, 0), 0.0, 250.0), px(g(FillKind::Linear, 0), 1000.0, 250.0), px(g(FillKind::Linear, 0), 500.0, 0.0)), (0xFFFF0000, 0xFF0000FF, 0xFF800080));
        // 90 degrees: from the bottom up
        assert_eq!((px(g(FillKind::Linear, 90), 500.0, 500.0), px(g(FillKind::Linear, 90), 500.0, 0.0)), (0xFFFF0000, 0xFF0000FF));
        assert_eq!((px(g(FillKind::Radial, 0), 500.0, 250.0), px(g(FillKind::Radial, 0), 0.0, 0.0)), (0xFFFF0000, 0xFF0000FF));
        assert_eq!((px(g(FillKind::Rect, 0), 500.0, 250.0), px(g(FillKind::Rect, 0), 500.0, 0.0), px(g(FillKind::Rect, 0), 1000.0, 250.0)), (0xFFFF0000, 0xFF0000FF, 0xFF0000FF));
        let mut p = Page::default();
        fill_rect(&mut p, g(FillKind::Linear, 0), 1200, 1200, 2400, 1200);
        let im = &p.images[0];
        let r = im.img.as_ref().unwrap();
        assert!(im.dst.2 >= 2400 && r.w >= 90 && r.w <= 100, "{:?} {}", im.dst, r.w);
        assert!((r.px[0] >> 16) & 255 > 250 && r.px[r.w - 1] & 255 > 250 && r.px.iter().all(|c| c >> 24 == 255));
        // patterns: ink on the lines, nothing (or the background) between
        let pat = |k| Fill { kind: FillKind::Pattern(k), pct: 0, fg: None, bg: None, angle: 0 };
        assert_eq!((px(pat(0), 300.0, 5.0), px(pat(0), 300.0, 30.0), px(pat(1), 5.0, 30.0), px(pat(1), 30.0, 5.0)), (0xFF000000, 0, 0xFF000000, 0));
        assert_eq!((px(pat(4), 30.0, 5.0), px(pat(4), 30.0, 30.0), px(pat(5), 5.0, 5.0), px(pat(5), 5.0, 30.0)), (0xFF000000, 0, 0xFF000000, 0));
        assert_eq!(px(Fill { bg: Some((255, 255, 0)), ..pat(0) }, 300.0, 30.0), 0xFFFFFF00);
        let mut p = Page::default();
        fill_rect(&mut p, pat(2), 0, 0, 600, 600);
        let r = p.images[0].img.as_ref().unwrap();
        let ink = r.px.iter().filter(|c| *c >> 24 > 128).count();
        assert!(ink > r.px.len() / 6 && ink < r.px.len() / 2, "{ink} of {}", r.px.len());
    }

    #[test]
    fn linefill_borders_on_a_page() {
        // a plain border: the rules of page.rs, the fill behind
        let mut p = Page::default();
        draw_deco(&mut p, &[], &Deco::plain(DOUBLE, 10), 0, 1000, 1000, 3000, 2000);
        let mut q = Page::default();
        crate::page::frame(&mut q, LineStyle::Double, 1000, 1000, 3000, 2000);
        assert_eq!(p.rules, q.rules);
        assert_eq!(p.images.iter().map(|i| (i.clip, i.color)).collect::<Vec<_>>(), [((1000, 1000, 2000, 1000), 25 << 24)]);
        // each side its own pen: thick above (black), red at the left, none at the right
        let d = Deco { sides: [Pen { style: SINGLE, color: red() }, Pen::OFF, Pen::of(THICK), Pen::of(DASHED)], ..Deco::plain(NONE, 0) };
        let got = deco_parts(&[], &d, 0, 1000, 1000, 3000, 2000);
        assert!(got.back.is_empty());
        assert_eq!(got.lines.iter().map(|i| (i.clip, i.color)).collect::<Vec<_>>(), [((997, 985, 6, 1018), 0xFFFF0000)]);
        assert_eq!(got.rules[0], (997, 985, 2003, 30));
        assert!(got.rules[1..].iter().all(|r| r.1 == 1997 && r.3 == 6) && got.rules.len() > 10);
        assert!(!got.rules.iter().any(|r| r.0 > 2990 && r.3 > 100), "no line at the right");
        // thin outside, thick inside: two frames, the thin one the larger
        let got = deco_parts(&[], &Deco::plain(THIN_THICK, 0), 0, 1000, 1000, 3000, 2000);
        assert_eq!(got.rules.len(), 8);
        assert_eq!((got.rules[0], got.rules[4]), ((985, 985, 2030, 6), (997, 997, 2006, 18)));
        // a shadow at the lower right: two strips outside the box, behind
        let d = Deco { shadow: Shadow { dir: 1, width: 100, color: Some((128, 128, 128)) }, ..Deco::plain(SINGLE, 0) };
        let got = deco_parts(&[], &d, 0, 1000, 1000, 3000, 2000);
        assert_eq!(got.back.iter().map(|i| (i.clip, i.color)).collect::<Vec<_>>(), [((3003, 1097, 100, 1006), 0xFF808080), ((1097, 2003, 1906, 100), 0xFF808080)]);
        // … at the upper left: mirrored
        let d = Deco { shadow: Shadow { dir: 4, width: 100, color: None }, ..Deco::plain(SINGLE, 0) };
        let got = deco_parts(&[], &d, 0, 1000, 1000, 3000, 2000);
        assert_eq!(got.back.iter().map(|i| i.clip).collect::<Vec<_>>(), [(897, 897, 100, 1006), (997, 897, 1906, 100)]);
        // the room inside moves the lines out
        let d = Deco { inside: [100, 0, 50, 0], ..Deco::plain(THICK, 0) };
        assert_eq!(deco_rect(&[], &d, 0, 1000, 1000, 3000, 2000), (885, 935, 3015, 2015));
    }

    #[test]
    fn linefill_round_corners() {
        let d = Deco { radius: 200, fill: Fill { kind: FillKind::Shade, pct: 100, fg: Some((255, 255, 0)), bg: None, angle: 0 }, ..Deco::plain(SINGLE, 0) };
        let got = deco_parts(&[], &d, 0, 1000, 1000, 3000, 2000);
        // the straight parts end where the corners begin
        assert_eq!(got.rules, [(1200, 997, 1600, 6), (1200, 1997, 1600, 6), (997, 1200, 6, 600), (2997, 1200, 6, 600)]);
        // the fill: a cross of three flat pieces, and four painted corners
        assert_eq!(got.back.iter().map(|i| i.clip).collect::<Vec<_>>(), [(1200, 1000, 1600, 1000), (1000, 1200, 200, 600), (2800, 1200, 200, 600)]);
        assert_eq!(got.lines.len(), 4);
        let c = &got.lines[0];
        assert_eq!(c.clip, (996, 996, 204, 204));
        let im = c.img.as_ref().unwrap();
        let at = |x: usize, y: usize| im.px[y * im.w + x];
        // outside the arc nothing, inside the fill, on the arc the line
        assert_eq!(at(1, 1), 0);
        assert_eq!(at(im.w - 1, im.h - 1), 0xFFFFFF00);
        let diag = (0..im.w).map(|k| at(k, k)).collect::<Vec<_>>();
        assert!(diag.iter().any(|c| *c == 0xFF000000), "{diag:x?}");
        // the lower right corner is the mirror of it
        let im2 = got.lines[3].img.as_ref().unwrap();
        assert_eq!(im2.px[(im2.h - 2) * im2.w + im2.w - 2], 0);
        assert_eq!(im2.px[0], 0xFFFFFF00);
        // without lines the corners of the fill go with the fill, behind
        let got = deco_parts(&[], &Deco { sides: [Pen::OFF; 4], ..d }, 0, 1000, 1000, 3000, 2000);
        assert_eq!((got.back.len(), got.lines.len(), got.rules.len()), (7, 0, 0));
        // a shadow of a round box: strips and three painted corners
        let d = Deco { radius: 200, shadow: Shadow { dir: 1, width: 100, color: None }, ..Deco::plain(SINGLE, 0) };
        let got = deco_parts(&[], &d, 0, 1000, 1000, 3000, 2000);
        assert_eq!((got.back.iter().filter(|i| i.img.is_none()).count(), got.back.iter().filter(|i| i.img.is_some()).count()), (2, 3));
        // a gradient with round corners: one picture, shown in three pieces
        let d = Deco { radius: 200, fill: Fill { kind: FillKind::Linear, pct: 100, fg: red(), bg: None, angle: 0 }, ..Deco::plain(NONE, 0) };
        let got = deco_parts(&[], &d, 0, 1000, 1000, 3000, 2000);
        let body: Vec<_> = got.back.iter().take(3).collect();
        assert!(body.iter().all(|i| i.dst == body[0].dst && i.img.is_some()));
        assert_eq!(body.iter().map(|i| i.clip).collect::<Vec<_>>(), [(1200, 1000, 1600, 1000), (1000, 1200, 200, 600), (2800, 1200, 200, 600)]);
    }

    #[test]
    fn linefill_borders_are_kept_once() {
        let d = Deco { radius: 123, ..Deco::plain(SINGLE, 0) };
        assert!(std::ptr::eq(intern(d), intern(d)));
        assert_eq!(*intern(d), d);
        use crate::fmt::Border;
        // a plain border stays the plain two values
        assert_eq!(Border::from_deco(Deco::plain(DOUBLE, 10)), Border { line: LineStyle::Double, fill: 10, deco: None });
        let b = Border::from_deco(d);
        assert_eq!((b.line, b.fill, b.deco()), (LineStyle::Single, 0, d));
        assert_eq!(b, Border::from_deco(d));
        let b = Border::from_deco(Deco { fill: Fill { kind: FillKind::Linear, pct: 100, fg: None, bg: None, angle: 0 }, ..Deco::plain(THIN_THICK, 0) });
        assert_eq!((b.line, b.fill), (LineStyle::Double, 50));
        assert_eq!(b.text(), "Thin Thick;Fill Linear Gradient");
    }

    #[test]
    fn linefill_each_pen_reaches_lines_and_borders() {
        use crate::doc::{Code, El};
        use crate::fmt::{Border, Fmt};
        let mut d = Document::new();
        let deco = Deco { sides: [Pen::of(USER + 1), Pen::of(SINGLE), Pen::of(USER), Pen::OFF], ..Deco::plain(NONE, 0) };
        d.els = vec![
            El::Code(Code::GLine(crate::gfx::GLine { pen: Pen::of(USER + 1), ..crate::gfx::GLine::new(false, 0) })),
            El::Code(Code::Fmt(Fmt::ParaBorder(Some(Border::from_deco(deco))))),
            El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::default())))),
        ];
        let mut seen = 0;
        each_pen(&mut d, &mut |p| {
            seen += 1;
            if p.style >= USER {
                p.style = DOTTED;
            }
        });
        assert_eq!(seen, 5);
        let El::Code(Code::Fmt(Fmt::ParaBorder(Some(b)))) = &d.els[1] else { panic!() };
        assert_eq!(b.deco().sides, [Pen::of(DOTTED), Pen::of(SINGLE), Pen::of(DOTTED), Pen::OFF]);
        assert!(matches!(&d.els[0], El::Code(Code::GLine(l)) if l.pen == Pen::of(DOTTED)));
    }
}
