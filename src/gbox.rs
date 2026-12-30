//! Graphics boxes, what 6.x adds to the boxes of 5.1 (gfx.rs): how text
//! flows around a box (one side, both sides, neither, through; along the
//! contour of the picture), a fixed place on a page, offsets from a named
//! position, a border and fill of the box's own (linefill.rs), box styles
//! (the built-in ones and the document's own), caption and content
//! options, button boxes, brightness, contrast and fill of a picture.
//!
//! Everything is kept in `GBox::x` (a `BoxX`, all defaults = a box of
//! 5.1) and in `Document::box_styles`.  The `[Fig Opt]`… codes stay the
//! 5.1 way to give boxes their looks: a box without a style and without a
//! border of its own takes them from there, exactly as before.
#![allow(dead_code)]

use crate::doc::*;
use crate::gfx::*;
use crate::layout::Metrics;
use crate::linefill::{Deco, Pen};
use crate::page::Page;
use crate::raster::{Placed, Raster};
use std::sync::Arc;

// ================================================================ model

/// Where the text of the document goes when it meets a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Flow {
    /// on the side with more room
    #[default]
    Larger,
    /// on the left, where there is room (what 5.1 does)
    Left,
    Right,
    Both,
    /// the text skips the height of the box
    Neither,
    /// the text runs through the box (5.1: Wrap Text Around Box = No)
    Through,
}

impl Flow {
    pub const ALL: [Flow; 6] = [Flow::Larger, Flow::Left, Flow::Right, Flow::Both, Flow::Neither, Flow::Through];
    pub const NAMES: [&'static str; 6] = ["On Larger Side", "On Left Side", "On Right Side", "On Both Sides", "On Neither Side", "Through Box"];
    pub fn idx(self) -> usize {
        self as usize
    }
    pub fn from_idx(i: usize) -> Flow {
        Self::ALL[i.min(5)]
    }
    pub fn name(self) -> &'static str {
        Self::NAMES[self.idx()]
    }
}

/// What a box is attached to (6.x: Attach To).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attach {
    /// a place on a page, measured from its top and left edges; the text
    /// moves, the box does not
    Fixed,
    Para,
    Page,
    Char,
}

impl Attach {
    pub const ALL: [Attach; 4] = [Attach::Fixed, Attach::Para, Attach::Page, Attach::Char];
    pub const NAMES: [&'static str; 4] = ["Fixed Page Position", "Paragraph", "Page", "Character Position"];
    pub fn name(self) -> &'static str {
        Self::NAMES[Self::ALL.iter().position(|a| *a == self).unwrap_or(1)]
    }
}

/// Width of a caption.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CapW {
    /// as wide as the box (beside the box: half of it)
    #[default]
    Auto,
    Set(i32),
    /// percent of the width of the box
    Pct(u8),
}

/// Caption options of one box or of a box style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CapOpts {
    /// 0 below, 1 above, 2 left, 3 right of the box
    pub side: u8,
    /// 0 outside of the border, 1 inside, 2 on the border
    pub place: u8,
    /// along the side: 0 left / top, 1 centre, 2 right / bottom
    pub align: u8,
    /// … and moved by this much (WPU; to the right / down)
    pub offset: i32,
    pub width: CapW,
    /// 0, 90, 180, 270 degrees counter-clockwise
    pub rot: u16,
    /// numbering method of the caption number: 0 = as the box options
    /// say, 1 Numbers, 2 Letters, 3 Roman Numerals
    pub num: u8,
}

pub const CAP_SIDES: [&str; 4] = ["Below Box", "Above Box", "Left of Box", "Right of Box"];
pub const CAP_PLACES: [&str; 3] = ["Outside of Border", "Inside of Border", "On Border"];
pub const ALIGN_H: [&str; 3] = ["Left", "Center", "Right"];
pub const ALIGN_V: [&str; 3] = ["Top", "Center", "Bottom"];
pub const FILL_NAMES: [&str; 3] = ["Normal", "Transparent", "White"];

/// What 6.x adds to a box.  The default of every field is the box of 5.1.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BoxX {
    /// (counts while `GBox::wrap` is on; `wrap` off = through the box)
    pub flow: Flow,
    /// the text follows the outline of the picture
    pub contour: bool,
    /// a page box at a fixed place: `hpos`/`vpos` are `Set` distances
    /// from the left and top edges of the page …
    pub fixed: bool,
    /// … of this page (0 = the page its code is on)
    pub fixed_page: u32,
    /// moved from the named position (Left, Right, Center; Top, Center,
    /// Bottom) by this much: to the right / down
    pub hoff: i32,
    pub voff: i32,
    /// the horizontal position counts between the edges of the column
    /// the box is in, not between the margins
    pub hcol: bool,
    /// border and fill of this box alone (`None`: the box style or the
    /// box options)
    pub deco: Option<Deco>,
    /// the box style the box is based on, by name ("" = the built-in
    /// style of its kind: the `[Fig Opt]`… of 5.1)
    pub style: String,
    /// caption options of this box alone
    pub cap: Option<CapOpts>,
    /// counts with the boxes of another kind: 0 = its own, else kind + 1
    pub counter: u8,
    /// the content inside the box: 0 = as its kind has it (pictures in
    /// the middle, text at the top left), 1 left / top, 2 centre,
    /// 3 right / bottom
    pub ch: u8,
    pub cv: u8,
    /// a picture fills the box, its proportions are not kept
    pub stretch: bool,
    /// the distance from the top of the paragraph goes to the space around
    /// the border, as in 5.1 (its files, boxes made in its interface); off:
    /// to the border itself, as in 6.2 (both printed) and as this program
    /// had it before 2.0.14
    pub out: bool,
    /// 5.1, a page box: the pages between its code and its place
    pub skip: u16,
    /// 5.1, `hcol`: the first and the last column (from 1) the box goes
    /// by; 0 = the one its code is in
    pub cols: (u8, u8),
}

impl BoxX {
    /// Nothing of 6.x set: a box of 5.1 (where the text stands left of a
    /// box, and a page box may go by the columns).
    pub fn is_plain(&self) -> bool {
        let five = self.out && self.flow == Flow::Left;
        *self == BoxX { flow: if five { Flow::Left } else { Flow::Larger }, hcol: self.out && self.hcol, cols: self.cols, skip: self.skip, out: self.out, ..Default::default() }
    }
}

impl GBox {
    /// From the distance set for a paragraph box down to its border.
    pub fn room_above(&self, o: &BoxOpts) -> i32 {
        if self.x.out && matches!(self.vpos, VPos::Set(v) if v > 0) { o.outside[2] } else { 0 }
    }
    /// The distance that puts the border `down` below the top of the
    /// paragraph (with the room of 5.1 not every place can be had).
    pub fn vpos_for(&self, o: &BoxOpts, down: i32) -> VPos {
        let out = if self.x.out { o.outside[2] } else { 0 };
        VPos::Set(if down > out { down - out } else { (down * 2 > out && down > 0) as i32 })
    }
    /// How the text flows around this box.
    pub fn flow(&self) -> Flow {
        if self.wrap { self.x.flow } else { Flow::Through }
    }
    pub fn set_flow(&mut self, f: Flow) {
        self.wrap = f != Flow::Through;
        self.x.flow = if f == Flow::Through { Flow::Larger } else { f };
    }
    pub fn attach(&self) -> Attach {
        match self.anchor {
            Anchor::Para => Attach::Para,
            Anchor::Char => Attach::Char,
            Anchor::Page if self.x.fixed => Attach::Fixed,
            Anchor::Page => Attach::Page,
        }
    }
    /// Attach the box to something else; the positions become the usual
    /// ones of that.  `page`: the page a fixed box stays on.
    pub fn set_attach(&mut self, a: Attach, page: u32) {
        if a == self.attach() {
            return;
        }
        self.x.fixed = a == Attach::Fixed;
        self.x.fixed_page = if a == Attach::Fixed { page } else { 0 };
        (self.x.hoff, self.x.voff) = (0, 0);
        match a {
            Attach::Fixed => {
                self.anchor = Anchor::Page;
                self.hpos = HPos::Set(match self.hpos {
                    HPos::Set(v) => v,
                    _ => 1200,
                });
                self.vpos = VPos::Set(match self.vpos {
                    VPos::Set(v) if v > 0 => v,
                    _ => 1200,
                });
            }
            Attach::Para => (self.anchor, self.vpos) = (Anchor::Para, VPos::Set(0)),
            Attach::Page => (self.anchor, self.vpos) = (Anchor::Page, VPos::Top),
            Attach::Char => {
                (self.anchor, self.vpos) = (Anchor::Char, VPos::Baseline);
                if self.hpos == HPos::Full {
                    self.hpos = HPos::Right;
                }
            }
        }
    }
    /// The kind whose counter numbers this box.
    pub fn counter_kind(&self) -> BoxKind {
        if self.x.counter == 0 { self.kind } else { BoxKind::from_idx(self.x.counter as usize - 1) }
    }
}

// ================================================================ styles

/// A box style: the looks of the boxes based on it and what a new box of
/// the style starts with.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxStyle {
    pub name: String,
    /// the kind of box it makes (its counter, its Reveal Codes name)
    pub kind: BoxKind,
    pub deco: Deco,
    pub cap: CapOpts,
    /// caption number style, as in the box options: `[BOLD]Figure 1[bold]`
    pub cap_style: String,
    /// numbering method: 1 Numbers, 2 Letters, 3 Roman Numerals
    pub num1: u8,
    // ---- what a new box starts with
    pub anchor: Anchor,
    pub fixed: bool,
    pub hpos: HPos,
    pub vpos: VPos,
    pub width: i32,
    pub height: i32,
    pub auto: u8,
    pub flow: Flow,
    pub contour: bool,
    pub contents: Contents,
    pub ch: u8,
    pub cv: u8,
    pub stretch: bool,
    // ---- built-in looks
    /// drawn like a raised button
    pub button: bool,
    /// a picture drawn pale (watermark image)
    pub wash: bool,
}

pub const BUTTON: &str = "Button";
pub const WATERMARK: &str = "Watermark Image";
pub const INLINE_EQ: &str = "Inline Equation";

/// The names of the built-in styles: the five kinds of 5.1, then the
/// three of 6.x.
pub fn builtin_names() -> Vec<&'static str> {
    let mut v: Vec<&str> = BoxKind::ALL.iter().map(|k| k.name()).collect();
    v.extend([BUTTON, WATERMARK, INLINE_EQ]);
    v
}

/// The border and fill the box options of 5.1 describe.
pub fn deco_of_opts(o: &BoxOpts) -> Deco {
    let mut d = Deco::plain(0, o.gray);
    for k in 0..4 {
        d.sides[k] = Pen::of(o.border[k].min(6));
    }
    d.inside = o.inside;
    d.outside = o.outside;
    d
}

impl BoxStyle {
    /// The style a kind of box of 5.1 is, from its options.
    pub fn of_opts(o: &BoxOpts) -> BoxStyle {
        let b = GBox::new(o.kind);
        BoxStyle {
            name: o.kind.name().into(),
            kind: o.kind,
            deco: deco_of_opts(o),
            cap: CapOpts { side: o.cap_pos.min(1), place: o.cap_inside as u8, ..Default::default() },
            cap_style: o.cap_style.clone(),
            num1: o.num1,
            anchor: b.anchor,
            fixed: false,
            hpos: b.hpos,
            vpos: b.vpos,
            width: b.width,
            height: b.height,
            auto: b.auto,
            flow: Flow::Larger,
            contour: false,
            contents: b.contents,
            ch: 0,
            cv: 0,
            stretch: false,
            button: false,
            wash: false,
        }
    }

    /// A new box of this style.
    pub fn new_box(&self) -> GBox {
        let mut b = GBox::new(self.kind);
        if self.kind != BoxKind::Figure {
            b.caption = vec![];
        }
        (b.anchor, b.hpos, b.vpos, b.width, b.height, b.auto, b.contents) = (self.anchor, self.hpos, self.vpos, self.width, self.height, self.auto, self.contents);
        b.set_flow(self.flow);
        b.x.contour = self.contour;
        b.x.fixed = self.fixed && self.anchor == Anchor::Page;
        (b.x.ch, b.x.cv, b.x.stretch) = (self.ch, self.cv, self.stretch);
        if !BoxKind::ALL.iter().any(|k| k.name() == self.name) {
            b.x.style = self.name.clone();
        }
        b
    }
}

/// A built-in style by name.
pub fn builtin(name: &str) -> Option<BoxStyle> {
    if let Some(k) = BoxKind::ALL.iter().find(|k| k.name().eq_ignore_ascii_case(name)) {
        return Some(BoxStyle::of_opts(&BoxOpts::default_for(*k)));
    }
    let mut s = BoxStyle::of_opts(&BoxOpts::default_for(BoxKind::User));
    if name.eq_ignore_ascii_case(BUTTON) {
        s.name = BUTTON.into();
        s.deco = Deco { inside: [90; 4], outside: [0; 4], ..Deco::plain(0, 0) };
        (s.anchor, s.vpos, s.contents, s.auto) = (Anchor::Char, VPos::Baseline, Contents::Text, 1);
        (s.width, s.height, s.flow, s.cv, s.ch) = (1200, 300, Flow::Through, 2, 2);
        s.button = true;
    } else if name.eq_ignore_ascii_case(WATERMARK) {
        s.name = WATERMARK.into();
        s.kind = BoxKind::Figure;
        s.deco = Deco::plain(0, 0);
        (s.anchor, s.vpos, s.hpos, s.contents, s.flow, s.auto) = (Anchor::Page, VPos::Full, HPos::Full, Contents::Image, Flow::Through, 0);
        s.wash = true;
    } else if name.eq_ignore_ascii_case(INLINE_EQ) {
        s = BoxStyle::of_opts(&BoxOpts::default_for(BoxKind::Equation));
        s.name = INLINE_EQ.into();
        s.deco = Deco { inside: [0; 4], outside: [0; 4], ..Deco::plain(0, 0) };
        (s.anchor, s.vpos, s.hpos, s.flow, s.auto) = (Anchor::Char, VPos::Baseline, HPos::Right, Flow::Through, 3);
        (s.width, s.height) = (1200, 300);
    } else {
        return None;
    }
    Some(s)
}

/// A style by name: the document's own first, then the built-in ones.
pub fn find_style(styles: &[BoxStyle], name: &str) -> Option<BoxStyle> {
    styles.iter().find(|s| s.name.eq_ignore_ascii_case(name)).cloned().or_else(|| builtin(name))
}

/// Every style name a box can be based on: built-in, then the document's.
pub fn style_names(doc: &Document) -> Vec<String> {
    let mut v: Vec<String> = builtin_names().iter().map(|s| s.to_string()).collect();
    v.extend(doc.box_styles.iter().map(|s| s.name.clone()));
    v
}

/// A new box based on the style `name` (built-in or the document's).
pub fn new_from_style(doc: &Document, name: &str) -> Option<GBox> {
    find_style(&doc.box_styles, name).map(|s| s.new_box())
}

/// Base an existing box on the style `name`: its kind and looks change,
/// its content, place and size stay.  A border of its own goes.
pub fn base_on(doc: &Document, b: &mut GBox, name: &str) -> bool {
    let Some(s) = find_style(&doc.box_styles, name) else { return false };
    b.kind = s.kind;
    b.x.style = if BoxKind::ALL.iter().any(|k| k.name() == s.name) { String::new() } else { s.name.clone() };
    b.x.deco = None;
    b.x.cap = None;
    true
}

/// Add a style to the document or replace the one of that name; the
/// names of the built-in styles are refused.
pub fn set_style(doc: &mut Document, s: BoxStyle) -> bool {
    let name = s.name.trim().to_string();
    if name.is_empty() || builtin(&name).is_some() {
        return false;
    }
    let s = BoxStyle { name: name.clone(), ..s };
    match doc.box_styles.iter_mut().find(|x| x.name.eq_ignore_ascii_case(&name)) {
        Some(x) => *x = s,
        None => doc.box_styles.push(s),
    }
    true
}

/// Take a style out of the document; the boxes based on it become boxes
/// of their kind again and keep the looks as a border of their own.
pub fn delete_style(doc: &mut Document, name: &str) -> bool {
    let Some(k) = doc.box_styles.iter().position(|s| s.name.eq_ignore_ascii_case(name)) else { return false };
    let s = doc.box_styles.remove(k);
    for e in doc.els.iter_mut() {
        if let El::Code(Code::GBox(b)) = e {
            if b.x.style.eq_ignore_ascii_case(name) {
                b.x.style.clear();
                b.x.deco.get_or_insert(s.deco);
                b.x.cap.get_or_insert(s.cap);
            }
        }
    }
    true
}

// ================================================================ looks

/// The looks of one box, worked out from its own settings, its style and
/// the box options in effect.
#[derive(Clone, Debug)]
pub struct Look {
    /// spacing, caption number style and numbering as the layout uses
    /// them; `border` and `gray` are empty when `deco` draws instead
    pub o: BoxOpts,
    pub deco: Option<Deco>,
    pub cap: CapOpts,
    pub button: bool,
    pub wash: bool,
}

pub fn look_in(styles: &[BoxStyle], b: &GBox, o: &BoxOpts) -> Look {
    let mut lk = Look { o: o.clone(), deco: None, cap: CapOpts { side: o.cap_pos.min(1), place: o.cap_inside as u8, ..Default::default() }, button: false, wash: false };
    if let Some(s) = (!b.x.style.is_empty()).then(|| find_style(styles, &b.x.style)).flatten() {
        lk.deco = Some(s.deco);
        lk.cap = s.cap;
        lk.o.cap_style = s.cap_style;
        lk.o.num1 = s.num1;
        (lk.button, lk.wash) = (s.button, s.wash);
    }
    if let Some(d) = b.x.deco {
        lk.deco = Some(d);
    }
    if let Some(c) = b.x.cap {
        lk.cap = c;
    }
    if lk.cap.num != 0 {
        lk.o.num1 = lk.cap.num.min(3);
    }
    // text along the outline of the picture: no lines, no fill (round
    // corners keep them: the text then follows the border)
    if b.x.contour && b.wrap && b.contents == Contents::Image {
        let d = lk.deco.unwrap_or_else(|| deco_of_opts(&lk.o));
        if d.radius == 0 {
            lk.deco = Some(Deco { inside: d.inside, outside: d.outside, ..Deco::plain(0, 0) });
        }
    }
    if let Some(d) = &lk.deco {
        (lk.o.inside, lk.o.outside, lk.o.border, lk.o.gray) = (d.inside, d.outside, [0; 4], 0);
    }
    lk.o.cap_pos = (lk.cap.side == 1) as u8;
    lk.o.cap_inside = lk.cap.place == 1;
    lk
}

/// The looks of a box of the document; `o`: the box options in effect
/// where the box stands (`gfx::opts_before`).
pub fn look(doc: &Document, b: &GBox, o: &BoxOpts) -> Look {
    look_in(&doc.box_styles, b, o)
}

/// The border and fill a box shows now (to start Customize from).
pub fn deco_now(doc: &Document, b: &GBox, o: &BoxOpts) -> Deco {
    let mut plain = b.clone();
    plain.x.contour = false;
    let lk = look(doc, &plain, o);
    lk.deco.unwrap_or_else(|| deco_of_opts(o))
}

// ================================================================ captions

/// Room between a caption and the border of its box.
pub const CAP_GAP: i32 = 60;

/// Where the caption of a box goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CapGeom {
    /// the room it takes, from the top left corner of the frame
    pub rect: (i32, i32, i32, i32),
    /// the width its text is set in
    pub col: i32,
    pub rot: u16,
    pub side: u8,
    pub align: u8,
    /// room the caption needs beyond the frame: left, right, top, bottom
    pub ext: [i32; 4],
    /// room it takes from the content inside the frame
    pub inset: [i32; 4],
}

/// The width a caption's text is set in for a frame `w` wide.
pub fn cap_col(c: &CapOpts, w: i32) -> i32 {
    match c.width {
        CapW::Auto if c.side < 2 => w,
        CapW::Auto => (w / 2).clamp(600, 2400),
        CapW::Set(v) => v,
        CapW::Pct(p) => (w as i64 * p.clamp(1, 100) as i64 / 100) as i32,
    }
    .max(240)
}

/// Place a caption: frame `w` × `h`, `th` the height of its text set
/// `cap_col` wide (0 = no caption).
pub fn cap_geom(c: &CapOpts, w: i32, h: i32, th: i32) -> CapGeom {
    let mut g = CapGeom { col: cap_col(c, w), rot: c.rot % 360 / 90 * 90, side: c.side.min(3), align: c.align.min(2), ..Default::default() };
    if th <= 0 {
        return g;
    }
    let (fw, fh) = if g.rot == 90 || g.rot == 270 { (th, g.col) } else { (g.col, th) };
    let along = |room: i32, size: i32| match g.align {
        0 => 0,
        1 => (room - size) / 2,
        _ => room - size,
    } + c.offset;
    // across the side: the distance of the caption from that edge of the
    // frame (outwards) and what it takes outside and inside
    let (out, ext, inset) = match c.place {
        1 => (-CAP_GAP - if g.side < 2 { fh } else { fw }, 0, CAP_GAP + if g.side < 2 { fh } else { fw }),
        2 => (-(if g.side < 2 { fh } else { fw }) / 2, (if g.side < 2 { fh } else { fw } + 1) / 2, (if g.side < 2 { fh } else { fw }) / 2),
        _ => (CAP_GAP, CAP_GAP + if g.side < 2 { fh } else { fw }, 0),
    };
    let (x, y) = match g.side {
        0 => (along(w, fw), h + out),
        1 => (along(w, fw), -out - fh),
        2 => (-out - fw, along(h, fh)),
        _ => (w + out, along(h, fh)),
    };
    g.rect = (x, y, fw, fh);
    let k = [3, 2, 0, 1][g.side as usize];
    g.ext[k] = ext;
    g.inset[k] = inset;
    g
}

// ================================================================ pictures

/// A picture with brightness, contrast and fill of the image editor
/// applied (`wash`: the pale picture of a watermark image).
pub fn adjusted(r: Arc<Raster>, im: &ImgEdit, wash: bool) -> Arc<Raster> {
    if im.bright == 0 && im.contrast == 0 && im.fill == 0 && !wash {
        return r;
    }
    type Key = (usize, i8, i8, u8, bool);
    static CACHE: std::sync::Mutex<Vec<(Key, Arc<Raster>, Arc<Raster>)>> = std::sync::Mutex::new(Vec::new());
    let key: Key = (Arc::as_ptr(&r) as usize, im.bright, im.contrast, im.fill, wash);
    if let Ok(c) = CACHE.lock() {
        if let Some(hit) = c.iter().find(|e| e.0 == key) {
            return hit.2.clone();
        }
    }
    let out = Arc::new(Raster { w: r.w, h: r.h, px: r.px.iter().map(|p| adjust_px(*p, im, wash)).collect() });
    if let Ok(mut c) = CACHE.lock() {
        if c.len() >= 12 {
            c.remove(0);
        }
        c.push((key, r, out.clone()));
    }
    out
}

/// One pixel (ARGB): fill, then contrast about the middle grey, then
/// brightness (-100 = all black, 100 = all white).
pub fn adjust_px(p: u32, im: &ImgEdit, wash: bool) -> u32 {
    let mut a = p >> 24;
    let mut c = [(p >> 16) & 255, (p >> 8) & 255, p & 255].map(|v| v as i32);
    match im.fill {
        1 if c.iter().all(|v| *v >= 250) => a = 0,
        2 if (c[0] * 30 + c[1] * 59 + c[2] * 11) / 100 > 60 => c = [255; 3],
        _ => {}
    }
    let k = im.contrast.clamp(-100, 100) as i32;
    if k != 0 {
        // -100: flat grey; 100: only black and white
        let f = if k < 0 { (100 + k) as f64 / 100.0 } else { 100.0 / (100 - k).max(1) as f64 };
        c = c.map(|v| (128.0 + (v - 128) as f64 * f).round().clamp(0.0, 255.0) as i32);
    }
    let b = im.bright.clamp(-100, 100) as i32 + if wash { 0 } else { 0 };
    if b > 0 {
        c = c.map(|v| v + (255 - v) * b / 100);
    } else if b < 0 {
        c = c.map(|v| v * (100 + b) / 100);
    }
    if wash {
        c = c.map(|v| v + (255 - v) * 3 / 4);
    }
    a << 24 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}

/// Where a picture lands in the inner frame (`ix`, `iy`, `iw`, `ih`):
/// fitted keeping its proportions (or stretched), placed by the content
/// position, then scaled and moved by the image editor.
pub fn image_rect(b: &GBox, natural: (u32, u32), ix: i32, iy: i32, iw: i32, ih: i32) -> (i32, i32, i32, i32) {
    let (nw, nh) = (natural.0.max(1) as f64, natural.1.max(1) as f64);
    let (fw, fh) = if b.x.stretch {
        (iw as f64, ih as f64)
    } else {
        let k = (iw as f64 / nw).min(ih as f64 / nh);
        (nw * k, nh * k)
    };
    let dw = (fw * b.img.sx as f64 / 100.0) as i32;
    let dh = (fh * b.img.sy as f64 / 100.0) as i32;
    let at = |how: u8, room: i32, size: i32| match how {
        1 => 0,
        3 => room - size,
        _ => (room - size) / 2,
    };
    (ix + at(b.x.ch, iw, dw) + b.img.dx, iy + at(b.x.cv, ih, dh) - b.img.dy, dw.max(1), dh.max(1))
}

/// The outline of a picture in `bands` rows from top to bottom: for each
/// the left and right end of what is not transparent, as parts of the
/// width (0–1); `None` for an empty row.  No outline (`None`) for a
/// picture without transparent parts: the text then follows the box.
pub fn silhouette(r: &Raster, bands: usize) -> Option<Vec<Option<(f32, f32)>>> {
    if r.w == 0 || r.h == 0 || bands == 0 || !r.px.iter().any(|p| p >> 24 < 128) {
        return None;
    }
    let step = (r.w / 256).max(1);
    let mut out = vec![None; bands];
    for y in 0..r.h {
        let row = &r.px[y * r.w..(y + 1) * r.w];
        let first = (0..r.w).step_by(step).find(|x| row[*x] >> 24 >= 128);
        let Some(a) = first else { continue };
        let b = (0..r.w).rev().step_by(step).find(|x| row[*x] >> 24 >= 128).unwrap_or(a).max(a);
        let k = (y * bands / r.h).min(bands - 1);
        let (fa, fb) = (a.saturating_sub(step - 1) as f32 / r.w as f32, (b + step).min(r.w) as f32 / r.w as f32);
        out[k] = Some(match out[k] {
            Some((p, q)) => (f32::min(p, fa), f32::max(q, fb)),
            None => (fa, fb),
        });
    }
    Some(out)
}

/// The outline of a box for the text to follow.
#[derive(Clone, Debug, PartialEq)]
pub struct Bands {
    /// top of the first band, from the top of the frame
    pub y0: i32,
    /// height of a band
    pub bh: i32,
    /// left and right end of each band (page x), with the outside room
    pub ext: Vec<Option<(i32, i32)>>,
}

impl Bands {
    /// What the outline takes between `y` and `y + h` (from the top of
    /// the frame): `None` = nothing there.
    pub fn span(&self, y: i32, h: i32) -> Option<(i32, i32)> {
        let mut out: Option<(i32, i32)> = None;
        for (k, e) in self.ext.iter().enumerate() {
            let top = self.y0 + k as i32 * self.bh;
            if top < y + h && top + self.bh > y {
                if let Some((a, b)) = *e {
                    out = Some(out.map_or((a, b), |(p, q)| (p.min(a), q.max(b))));
                }
            }
        }
        out
    }
}

/// The outline of the picture of a contour box whose frame is at `x`
/// (page) and `w` × `h` large; `None`: the box itself is the outline.
pub fn contour_bands(b: &GBox, lk: &Look, x: i32, w: i32, h: i32) -> Option<Bands> {
    if !b.x.contour || b.contents != Contents::Image || b.img.rot % 360 != 0 || lk.deco.is_some_and(|d| d.radius > 0) {
        return None;
    }
    let data = b.data.as_ref()?;
    let r = adjusted(crate::raster::decode(data)?, &ImgEdit { bright: 0, contrast: 0, ..b.img }, false);
    const N: usize = 48;
    let sil = silhouette(&r, N)?;
    let o = &lk.o;
    let br = crate::gfx::border_room(b, o);
    let (iw, ih) = ((w - o.inside[0] - o.inside[1] - br[0] - br[1]).max(1), (h - o.inside[2] - o.inside[3] - br[2] - br[3]).max(1));
    let nat = crate::raster::dims(data).unwrap_or((r.w as u32, r.h as u32));
    let (dx, dy, dw, dh) = image_rect(b, nat, x + o.inside[0] + br[0], o.inside[2] + br[2], iw, ih);
    let (c0, c1) = (x + o.inside[0] + br[0], x + o.inside[0] + br[0] + iw);
    let ext = sil
        .iter()
        .map(|e| {
            e.map(|(a, z)| {
                let (a, z) = if b.img.mirror { (1.0 - z, 1.0 - a) } else { (a, z) };
                let (p, q) = (dx + (a * dw as f32) as i32, dx + (z * dw as f32) as i32);
                (p.clamp(c0, c1) - o.outside[0], q.clamp(c0, c1) + o.outside[1])
            })
        })
        .collect();
    Some(Bands { y0: dy, bh: (dh / N as i32).max(1), ext })
}

// ================================================================ boxes of 5.1

/// Is there a box of 5.1 in the text, also in headers, notes and boxes?
fn any_five(els: &[El]) -> bool {
    els.iter().any(|e| match e {
        El::Code(Code::GBox(b)) => b.x.out || any_five(&b.text),
        El::Code(Code::HeadFoot { els, .. } | Code::Note { els, .. }) => any_five(els),
        _ => false,
    })
}

thread_local! {
    /// The last document `five_moves` was asked about and the answer: a
    /// save asks before and after it.
    static MOVES: std::cell::RefCell<Option<(Document, bool)>> = const { std::cell::RefCell::new(None) };
}

/// Do boxes of 5.1 in the text `els` of `doc`, or the text beside them,
/// stand visibly elsewhere once they are boxes of another format
/// (`BoxX::out`)?  Laid out on copies; `doc` is only read.
pub fn five_moves(doc: &Document, els: &[El]) -> bool {
    if !any_five(els) {
        return false;
    }
    let known = MOVES.with(|m| m.borrow().as_ref().filter(|(d, _)| d.init == doc.init && d.initial_codes == doc.initial_codes && d.opts == doc.opts && d.els == els).map(|x| x.1));
    known.unwrap_or_else(|| {
        let d = Document { els: els.to_vec(), ..doc.clone() };
        let r = moves_in(&d, els);
        MOVES.with(|m| *m.borrow_mut() = Some((d, r)));
        r
    })
}

/// `five_moves` for one text.
fn moves_in(doc: &Document, els: &[El]) -> bool {
    let five = |e: &El| matches!(e, El::Code(Code::GBox(b)) if b.x.out);
    if els.iter().any(five) {
        let mut other = els.to_vec();
        for k in 0..other.len() {
            if five(&els[k]) {
                let El::Code(Code::GBox(b)) = &mut other[k] else { continue };
                if let (Anchor::Para, VPos::Set(y)) = (b.anchor, b.vpos) {
                    b.vpos = VPos::Set(y + b.room_above(&crate::gfx::opts_before(els, k, b.kind)));
                }
                b.x.out = false;
            }
        }
        let lay = |els: Vec<El>| crate::layout::layout_flat(&Document { els, ..doc.clone() }, &crate::layout::MonoMetrics);
        if apart(&lay(els.to_vec()), &lay(other)) {
            return true;
        }
    }
    els.iter().any(|e| match e {
        El::Code(Code::HeadFoot { els, .. } | Code::Note { els, .. }) => moves_in(doc, els),
        El::Code(Code::GBox(b)) => moves_in(doc, &b.text),
        _ => false,
    })
}

/// Does something stand visibly elsewhere?  A box or text on another page
/// or more than a line up or down, a box to the side or of another size (in
/// height by more than a line), two lines or more beside other edges.
fn apart(a: &crate::layout::Layout, b: &crate::layout::Layout) -> bool {
    const LINE: i32 = 200;
    let far = |x: i32, y: i32| (x - y).abs() > 60;
    let box_far = |p: &crate::gfx::BoxGeom, q: &crate::gfx::BoxGeom| p.page != q.page || far(p.x, q.x) || far(p.w, q.w) || (p.y - q.y).abs() > LINE || (p.h - q.h).abs() > LINE;
    if a.boxes.len() != b.boxes.len() || a.boxes.iter().zip(&b.boxes).any(|(p, q)| box_far(p, q)) {
        return true;
    }
    let left = |l: &crate::layout::Line| l.caret.first().map_or(0, |c| c.1);
    let mut rows: std::collections::HashMap<(u32, i32), Vec<(i32, i32)>> = Default::default();
    for l in &b.lines {
        rows.entry((l.page, l.y)).or_default().push((left(l), l.right));
    }
    let mut edges = 0;
    a.lines.iter().any(|l| {
        if rows.get(&(l.page, l.y)).is_some_and(|r| r.iter().all(|r| far(r.0, left(l)) || far(r.1, l.right))) {
            edges += 1;
        }
        let there = b.lines[..b.lines.partition_point(|o| o.start <= l.start)].last();
        edges > 1 || there.is_some_and(|o| l.page != o.page || (l.y - o.y).abs() > l.height.max(o.height).max(LINE))
    })
}

// ================================================================ reveal codes

/// What Reveal Codes adds to the code of a box that is more than a box
/// of 5.1 (nothing for a plain one): `;Style:Sidebar;Flow:Left,Contour`.
pub fn reveal_more(b: &GBox) -> String {
    let x = &b.x;
    let mut s = String::new();
    if !x.style.is_empty() {
        s.push_str(&format!(";Style:{}", x.style));
    }
    if x.fixed {
        s.push_str(";Fixed");
        if x.fixed_page > 0 {
            s.push_str(&format!(" Pg {}", x.fixed_page));
        }
    }
    // (text on the left is what every box of 5.1 has)
    if (b.wrap && x.flow != Flow::Larger && !(x.out && x.flow == Flow::Left)) || x.contour {
        let f = ["Larger", "Left", "Right", "Both", "Neither", "Through"][b.flow().idx()];
        s.push_str(&format!(";Flow:{f}{}", if x.contour { ",Contour" } else { "" }));
    }
    if x.hoff != 0 || x.voff != 0 {
        s.push_str(&format!(";Offset:{},{}", fmt_inches(x.hoff), fmt_inches(x.voff)));
    }
    if let Some(d) = &x.deco {
        s.push_str(&format!(";Border:{}", crate::linefill::deco_text(d)));
    }
    if let Some(c) = &x.cap {
        s.push_str(&format!(";Caption:{}{}", ["Below", "Above", "Left", "Right"][c.side.min(3) as usize], if c.rot != 0 { format!(",{}°", c.rot) } else { String::new() }));
    }
    if x.ch != 0 || x.cv != 0 || x.stretch {
        s.push_str(";Content");
    }
    let i = &b.img;
    if i.bright != 0 {
        s.push_str(&format!(";Bright:{}%", i.bright));
    }
    if i.contrast != 0 {
        s.push_str(&format!(";Contrast:{}%", i.contrast));
    }
    if i.fill != 0 {
        s.push_str(&format!(";Fill:{}", FILL_NAMES[i.fill.min(2) as usize]));
    }
    s
}

// ================================================================ stream

fn pct(s: &str) -> String {
    s.replace('%', "%25").replace(';', "%3B").replace('=', "%3D")
}
fn unpct(s: &str) -> String {
    s.replace("%3B", ";").replace("%3D", "=").replace("%25", "%")
}

fn cap_str(c: &CapOpts) -> String {
    let (wk, wv) = match c.width {
        CapW::Auto => (0, 0),
        CapW::Set(v) => (1, v),
        CapW::Pct(p) => (2, p as i32),
    };
    format!("{},{},{},{},{wk},{wv},{},{}", c.side, c.place, c.align, c.offset, c.rot, c.num)
}

fn cap_from(s: &str) -> CapOpts {
    let v: Vec<i32> = s.split(',').map(|x| x.trim().parse().unwrap_or(0)).collect();
    let g = |k: usize| v.get(k).copied().unwrap_or(0);
    CapOpts {
        side: g(0).clamp(0, 3) as u8,
        place: g(1).clamp(0, 2) as u8,
        align: g(2).clamp(0, 2) as u8,
        offset: g(3),
        width: match g(4) {
            1 => CapW::Set(g(5)),
            2 => CapW::Pct(g(5).clamp(1, 100) as u8),
            _ => CapW::Auto,
        },
        rot: (g(6).rem_euclid(360) / 90 * 90) as u16,
        num: g(7).clamp(0, 3) as u8,
    }
}

/// The 6.x part of a box as `key=value;…` ("" for a box of 5.1).
pub fn x_to_str(x: &BoxX) -> String {
    let mut p: Vec<String> = vec![];
    if x.flow != Flow::Larger {
        p.push(format!("f={}", x.flow.idx()));
    }
    if x.contour {
        p.push("c=1".into());
    }
    if x.fixed {
        p.push(format!("fx={}", x.fixed_page));
    }
    if x.hoff != 0 {
        p.push(format!("ho={}", x.hoff));
    }
    if x.voff != 0 {
        p.push(format!("vo={}", x.voff));
    }
    if x.hcol {
        p.push("hc=1".into());
    }
    if x.out {
        p.push("o=1".into());
    }
    if x.skip != 0 {
        p.push(format!("sk={}", x.skip));
    }
    if x.cols != (0, 0) {
        p.push(format!("co={},{}", x.cols.0, x.cols.1));
    }
    if let Some(d) = &x.deco {
        p.push(format!("d={}", crate::linefill::deco_to_str(d)));
    }
    if !x.style.is_empty() {
        p.push(format!("s={}", pct(&x.style)));
    }
    if let Some(c) = &x.cap {
        p.push(format!("cap={}", cap_str(c)));
    }
    if x.counter != 0 {
        p.push(format!("n={}", x.counter));
    }
    if x.ch != 0 || x.cv != 0 || x.stretch {
        p.push(format!("ca={},{},{}", x.ch, x.cv, x.stretch as u8));
    }
    p.join(";")
}

pub fn x_from_str(s: &str) -> BoxX {
    let mut x = BoxX::default();
    for part in s.split(';') {
        let Some((k, v)) = part.split_once('=') else { continue };
        let n = || v.trim().parse::<i32>().unwrap_or(0);
        match k {
            "f" => x.flow = Flow::from_idx(n().max(0) as usize),
            "c" => x.contour = v == "1",
            "fx" => (x.fixed, x.fixed_page) = (true, n().max(0) as u32),
            "ho" => x.hoff = n(),
            "vo" => x.voff = n(),
            "hc" => x.hcol = v == "1",
            "o" => x.out = v == "1",
            "sk" => x.skip = n().clamp(0, 999) as u16,
            "co" => {
                let q: Vec<u8> = v.split(',').map(|t| t.parse().unwrap_or(0)).collect();
                x.cols = (q.first().copied().unwrap_or(0), q.get(1).copied().unwrap_or(0));
            }
            "d" => x.deco = crate::linefill::deco_from_str(v),
            "s" => x.style = unpct(v),
            "cap" => x.cap = Some(cap_from(v)),
            "n" => x.counter = n().clamp(0, 5) as u8,
            "ca" => {
                let q: Vec<u8> = v.split(',').map(|t| t.parse().unwrap_or(0)).collect();
                (x.ch, x.cv, x.stretch) = (q.first().copied().unwrap_or(0).min(3), q.get(1).copied().unwrap_or(0).min(3), q.get(2) == Some(&1));
            }
            _ => {}
        }
    }
    if x.flow == Flow::Through {
        x.flow = Flow::Larger;
    }
    x
}

fn pos_strs(h: HPos, v: VPos) -> (String, String) {
    let hs = match h {
        HPos::Left => "L".into(),
        HPos::Right => "R".into(),
        HPos::Center => "C".into(),
        HPos::Full => "F".into(),
        HPos::Set(n) => format!("S{n}"),
    };
    let vs = match v {
        VPos::Full => "F".into(),
        VPos::Top => "T".into(),
        VPos::Center => "C".into(),
        VPos::Bottom => "B".into(),
        VPos::Baseline => "L".into(),
        VPos::Set(n) => format!("S{n}"),
    };
    (hs, vs)
}

/// A box style of the document as one stream line (after `#bstyle|`).
pub fn style_to_str(s: &BoxStyle) -> String {
    use crate::stream::esc;
    let (h, v) = pos_strs(s.hpos, s.vpos);
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{h}|{v}|{}|{}|{}|{}|{}|{}|{},{},{}|{}|{}",
        esc(&s.name),
        s.kind.idx(),
        crate::linefill::deco_to_str(&s.deco),
        cap_str(&s.cap),
        esc(&s.cap_style),
        s.num1,
        s.anchor as u8,
        s.fixed as u8,
        s.width,
        s.height,
        s.auto,
        s.flow.idx(),
        s.contour as u8,
        s.contents as u8,
        s.ch,
        s.cv,
        s.stretch as u8,
        s.button as u8,
        s.wash as u8
    )
}

pub fn style_from_str(line: &str) -> Option<BoxStyle> {
    use crate::stream::unesc;
    let p: Vec<&str> = line.split('|').collect();
    let g = |i: usize| p.get(i).copied().unwrap_or("");
    let n = |i: usize| g(i).trim().parse::<i32>().unwrap_or(0);
    let name = unesc(p.first()?);
    if name.is_empty() {
        return None;
    }
    let set = |s: &str| s.get(1..).and_then(|x| x.parse().ok()).unwrap_or(0);
    let ca: Vec<u8> = g(16).split(',').map(|t| t.parse().unwrap_or(0)).collect();
    Some(BoxStyle {
        name,
        kind: BoxKind::from_idx(n(1).max(0) as usize),
        deco: crate::linefill::deco_from_str(g(2)).unwrap_or_default(),
        cap: cap_from(g(3)),
        cap_style: unesc(g(4)),
        num1: n(5).clamp(0, 3) as u8,
        anchor: match n(6) {
            1 => Anchor::Page,
            2 => Anchor::Char,
            _ => Anchor::Para,
        },
        fixed: n(7) == 1,
        hpos: match g(8) {
            "L" => HPos::Left,
            "R" => HPos::Right,
            "C" => HPos::Center,
            "F" => HPos::Full,
            s => HPos::Set(set(s)),
        },
        vpos: match g(9) {
            "F" => VPos::Full,
            "T" => VPos::Top,
            "C" => VPos::Center,
            "B" => VPos::Bottom,
            "L" => VPos::Baseline,
            s => VPos::Set(set(s)),
        },
        width: n(10).max(120),
        height: n(11).max(120),
        auto: n(12).clamp(0, 3) as u8,
        flow: Flow::from_idx(n(13).max(0) as usize),
        contour: n(14) == 1,
        contents: match n(15) {
            1 => Contents::Image,
            2 => Contents::Text,
            3 => Contents::Equation,
            _ => Contents::Empty,
        },
        ch: ca.first().copied().unwrap_or(0).min(3),
        cv: ca.get(1).copied().unwrap_or(0).min(3),
        stretch: ca.get(2) == Some(&1),
        button: n(17) == 1,
        wash: n(18) == 1,
    })
}

// ================================================================ drawing

/// A raised button: grey face, light edges at the top and left, dark
/// ones at the bottom and right, a thin black line around.
pub fn draw_button(p: &mut Page, x: i32, y: i32, w: i32, h: i32) {
    let bev = (w.min(h) / 8).clamp(12, 36);
    let (face, light, dark) = (0xFFC0C0C0u32, 0xFFFFFFFFu32, 0xFF808080u32);
    p.images.push(Placed::solid(x, y, w, h, face));
    p.images.push(Placed::solid(x, y, w, bev, light));
    p.images.push(Placed::solid(x, y, bev, h, light));
    p.images.push(Placed::solid(x, y + h - bev, w, bev, dark));
    p.images.push(Placed::solid(x + w - bev, y, bev, h, dark));
    // (the corners where light meets dark: half and half)
    p.images.push(Placed::solid(x, y + h - bev, bev / 2, bev, light));
    p.images.push(Placed::solid(x + w - bev, y, bev, bev / 2, light));
    for (rx, ry, rw, rh) in [(x, y, w, 8), (x, y + h - 8, w, 8), (x, y, 8, h), (x + w - 8, y, 8, h)] {
        p.rules.push((rx, ry, rw, rh));
    }
}

/// Text turned by 90, 180 or 270 degrees: set `col` wide, painted, and
/// placed as a picture in `rect` (the room it takes on the page).
fn turned_text(doc: &Document, els: &[El], m: &dyn Metrics, col: i32, th: i32, rot: u16, rect: (i32, i32, i32, i32)) -> Option<Placed> {
    let mut pg = Page { number: 1, width: col, height: th.max(1), ..Default::default() };
    pg.runs = runs_in(doc, els, m, 0, 0, col);
    let scale = 0.25;
    let (w, h) = (((col as f64) * scale) as usize, ((th as f64) * scale) as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let mut buf = vec![0xFFFFFFu32; w * h];
    crate::pagerender::render_page(&pg, &mut buf, w, h, 0, 0, scale);
    // ink on nothing: the darker, the more opaque
    let px = buf
        .iter()
        .map(|p| {
            let l = (((p >> 16) & 255) * 30 + ((p >> 8) & 255) * 59 + (p & 255) * 11) / 100;
            (255 - l.min(255)) << 24 | (p & 0xFFFFFF)
        })
        .collect();
    let (cx, cy) = (rect.0 + rect.2 / 2, rect.1 + rect.3 / 2);
    Some(Placed { clip: rect, img: Some(Arc::new(Raster { w, h, px })), color: 0, dst: (cx - col / 2, cy - th / 2, col, th.max(1)), rot: rot as i32, mirror: false, invert: false, bw: false })
}

/// Draw one box on its page.
pub fn draw_box(doc: &Document, b: &GBox, g: &BoxGeom, p: &mut Page, m: &dyn Metrics) {
    let o = &g.opts;
    let (x, y, w, h) = (g.x, g.y, g.w, g.h);
    // ---- behind the content: button face, fill
    if g.button {
        draw_button(p, x, y, w, h);
    }
    let deco = g.deco.map(|d| crate::linefill::deco_parts(&doc.line_defs, &d, 0, x, y, x + w, y + h));
    let mut lines = None;
    if let Some(d) = deco {
        p.images.extend(d.back);
        lines = Some((d.lines, d.rules));
    } else if o.gray > 0 {
        p.images.push(Placed::solid(x, y, w, h, (o.gray.min(100) as u32 * 255 / 100) << 24));
    }
    // ---- the content
    let br = crate::gfx::border_room(b, o);
    let ins: [i32; 4] = std::array::from_fn(|k| g.cap.inset[k] + br[k]);
    let (ix, iy) = (x + o.inside[0] + ins[0], y + o.inside[2] + ins[2]);
    let iw = (w - o.inside[0] - o.inside[1] - ins[0] - ins[1]).max(1);
    let ih = (h - o.inside[2] - o.inside[3] - ins[2] - ins[3]).max(1);
    match b.contents {
        Contents::Image => {
            if let Some(r) = b.data.as_ref().and_then(|d| crate::raster::decode(d)) {
                let nat = b.data.as_ref().and_then(|d| crate::raster::dims(d)).unwrap_or((r.w as u32, r.h as u32));
                let dst = image_rect(b, nat, ix, iy, iw, ih);
                p.images.push(Placed { clip: (ix, iy, iw, ih), img: Some(adjusted(r, &b.img, g.wash)), color: 0, dst, rot: b.img.rot, mirror: b.img.mirror, invert: b.img.invert, bw: b.img.bw });
            }
        }
        Contents::Text => {
            let mut els = vec![];
            match b.x.ch {
                2 => els.push(El::Code(Code::Just(Justify::Center))),
                3 => els.push(El::Code(Code::Just(Justify::Right))),
                _ => {}
            }
            els.extend(b.text.iter().cloned());
            let dy = match b.x.cv {
                2 | 3 => {
                    let room = (ih - text_height(doc, &els, iw, m)).max(0);
                    if b.x.cv == 2 { room / 2 } else { room }
                }
                _ => 0,
            };
            p.runs.extend(runs_in(doc, &els, m, ix, iy + dy, iw));
        }
        Contents::Equation => {
            let e = crate::equation::layout_fit(&b.equation, doc.init.font.size_cpt.max(1000), iw, m);
            let ox = ix + match b.x.ch {
                1 => 0,
                3 => iw - e.w,
                _ => (iw - e.w) / 2,
            };
            let room = ih - e.asc - e.desc;
            let base = iy + e.asc + match b.x.cv {
                1 => 0,
                3 => room,
                _ => room / 2,
            };
            for mut r in e.runs {
                r.x += ox;
                r.y += base;
                p.runs.push(r);
            }
            for (rx, ry, rw, rh) in e.rules {
                p.rules.push((rx + ox, ry + base, rw, rh));
            }
        }
        Contents::Empty => {}
    }
    // ---- the border
    match lines {
        Some((l, r)) => {
            p.images.extend(l);
            p.rules.extend(r);
        }
        None => crate::gfx::border_sides(p, x, y, w, h, o.border),
    }
    // ---- the caption
    let c = &g.cap;
    if !b.caption.is_empty() && c.rect.2 > 0 && c.rect.3 > 0 {
        let just = [Justify::Left, Justify::Center, Justify::Right][if c.side < 2 { c.align as usize } else { 0 }];
        let mut els = vec![El::Code(Code::Just(just))];
        els.extend(expand_caption(&b.caption, o, &g.num));
        let rect = (x + c.rect.0, y + c.rect.1, c.rect.2, c.rect.3);
        if c.rot == 0 {
            p.runs.extend(runs_in(doc, &els, m, rect.0, rect.1, c.col));
        } else {
            let th = if c.rot == 180 { rect.3 } else { rect.2 };
            p.images.extend(turned_text(doc, &els, m, c.col, th, c.rot, rect));
        }
    }
}
