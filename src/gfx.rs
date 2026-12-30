//! Graphics boxes and graphic lines (Alt-F9), WP 5.1 style.
//!
//! * Model: `GBox` (Figure, Table Box, Text Box, User Box, Equation) with
//!   its contents (embedded image bytes, text, equation source), caption,
//!   anchor, position, size and wrap; `BoxOpts` (`[Fig Opt]`…), new box
//!   numbers, `[Box Num]` and `GLine` (`[HLine:…]`/`[VLine:…]`).
//! * Reveal Codes text and the lossless code-stream form (image bytes as
//!   base64, so documents stay self-contained).
//! * Layout support (numbering, reserved space / text wrap zones, box
//!   geometry), page drawing for View Document and printing, and the box
//!   outline on the text-mode editing screen.

use crate::doc::*;
use crate::layout::{COL_WPU, Layout, Line, Metrics};
use crate::page::{Page, Run};
use crate::raster::Placed;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

// ================================================================ model

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoxKind {
    Figure,
    Table,
    Text,
    User,
    Equation,
}

impl BoxKind {
    pub const ALL: [BoxKind; 5] = [BoxKind::Figure, BoxKind::Table, BoxKind::Text, BoxKind::User, BoxKind::Equation];
    pub fn idx(self) -> usize {
        self as usize
    }
    pub fn from_idx(i: usize) -> BoxKind {
        Self::ALL[i.min(4)]
    }
    /// Reveal Codes name: `[Fig Box:…]`.
    pub fn reveal(self) -> &'static str {
        ["Fig Box", "Tbl Box", "Text Box", "Usr Box", "Equ Box"][self.idx()]
    }
    /// `[Fig Opt]`, `[New Fig Num:n]`.
    pub fn short(self) -> &'static str {
        ["Fig", "Tbl", "Txt", "Usr", "Equ"][self.idx()]
    }
    /// Edit-screen outline label.
    pub fn label(self) -> &'static str {
        ["FIG", "TBL", "TXT", "USR", "EQU"][self.idx()]
    }
    /// Menu / screen name.
    pub fn name(self) -> &'static str {
        ["Figure", "Table Box", "Text Box", "User Box", "Equation"][self.idx()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Para,
    Page,
    Char,
}

/// Vertical position: paragraph boxes use `Set(offset from top of
/// paragraph)`; page boxes Full/Top/Center/Bottom/Set(from top of page);
/// character boxes Top/Center/Bottom/Baseline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VPos {
    Full,
    Top,
    Center,
    Bottom,
    Baseline,
    Set(i32),
}

/// Horizontal position (Set = from the left edge of the page).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HPos {
    Left,
    Right,
    Center,
    Full,
    Set(i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contents {
    Empty,
    Image,
    Text,
    Equation,
}

impl Contents {
    pub fn name(self) -> &'static str {
        match self {
            Contents::Empty => "None",
            Contents::Image => "Graphic",
            Contents::Text => "Text",
            Contents::Equation => "Equation",
        }
    }
}

/// Graphics → Edit (image editing): move, scale, rotate, mirror, invert, B&W.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImgEdit {
    pub dx: i32,
    pub dy: i32,
    /// percent
    pub sx: i32,
    pub sy: i32,
    /// degrees counter-clockwise
    pub rot: i32,
    pub mirror: bool,
    pub invert: bool,
    pub bw: bool,
    /// brightness, -100 (all black) to 100 (all white); 6.x: -1.0 to 1.0
    pub bright: i8,
    /// contrast, -100 (flat grey) to 100
    pub contrast: i8,
    /// 0 normal, 1 transparent (white areas let the page show), 2 white
    /// (filled areas white, outlines stay)
    pub fill: u8,
}

impl Default for ImgEdit {
    fn default() -> Self {
        ImgEdit { dx: 0, dy: 0, sx: 100, sy: 100, rot: 0, mirror: false, invert: false, bw: false, bright: 0, contrast: 0, fill: 0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GBox {
    pub kind: BoxKind,
    pub contents: Contents,
    /// File name shown in Reveal Codes (`MOUSE.WPG`).
    pub file: String,
    /// Embedded image bytes in their original format (WPG/PNG/JPEG/BMP/GIF).
    pub data: Option<Arc<Vec<u8>>>,
    /// Text box / table box / user box text.
    pub text: Vec<El>,
    /// Equation source (WP equation language).
    pub equation: String,
    pub caption: Vec<El>,
    pub anchor: Anchor,
    pub vpos: VPos,
    pub hpos: HPos,
    pub width: i32,
    pub height: i32,
    /// bit 0 = automatic height, bit 1 = automatic width
    pub auto: u8,
    pub wrap: bool,
    pub img: ImgEdit,
    /// What 6.x adds (gbox.rs): text flow, fixed place, border of its
    /// own, style, caption and content options.  Default = a 5.1 box.
    pub x: crate::gbox::BoxX,
}

impl GBox {
    pub fn new(kind: BoxKind) -> GBox {
        let (contents, hpos, auto) = match kind {
            BoxKind::Text => (Contents::Text, HPos::Right, 1),
            BoxKind::Equation => (Contents::Equation, HPos::Full, 1),
            BoxKind::Table => (Contents::Text, HPos::Center, 1),
            _ => (Contents::Empty, HPos::Right, 1),
        };
        GBox {
            kind,
            contents,
            file: String::new(),
            data: None,
            text: vec![],
            equation: String::new(),
            caption: vec![],
            anchor: Anchor::Para,
            vpos: VPos::Set(0),
            hpos,
            width: 3900,
            height: 3900,
            auto,
            wrap: true,
            img: ImgEdit::default(),
            x: Default::default(),
        }
    }

    /// Put image bytes in the box (contents = Graphic, auto height).
    pub fn set_image(&mut self, name: &str, bytes: Vec<u8>) {
        self.file = name.to_uppercase();
        self.data = Some(Arc::new(bytes));
        self.contents = Contents::Image;
        self.img = ImgEdit::default();
        self.auto_height();
    }

    /// Height (or width) from the image aspect, where it is automatic;
    /// a size that was set (`auto` 0: both) stays.
    pub fn auto_height(&mut self) {
        if self.contents == Contents::Image {
            if let Some((iw, ih)) = self.data.as_ref().and_then(|d| crate::raster::dims(d)) {
                if iw > 0 && ih > 0 {
                    if self.auto & 1 != 0 {
                        self.height = (self.width as i64 * ih as i64 / iw as i64) as i32;
                    } else if self.auto & 2 != 0 {
                        self.width = (self.height as i64 * iw as i64 / ih as i64) as i32;
                    }
                }
            }
        }
    }
}

/// Box options code (`[Fig Opt]`…).
#[derive(Clone, Debug, PartialEq)]
pub struct BoxOpts {
    pub kind: BoxKind,
    /// Left, Right, Top, Bottom: 0 None, 1 Single, 2 Double, 3 Dashed,
    /// 4 Dotted, 5 Thick, 6 Extra Thick.
    pub border: [u8; 4],
    pub outside: [i32; 4],
    pub inside: [i32; 4],
    /// 0 Off, 1 Numbers, 2 Letters, 3 Roman Numerals
    pub num1: u8,
    pub num2: u8,
    /// e.g. `[BOLD]Figure 1[bold]` (1 = first level number)
    pub cap_style: String,
    /// 0 below box, 1 above box
    pub cap_pos: u8,
    pub cap_inside: bool,
    pub min_offset: i32,
    /// gray shading, % of black
    pub gray: u8,
}

pub const BORDER_NAMES: [&str; 7] = ["None", "Single", "Double", "Dashed", "Dotted", "Thick", "Extra Thick"];
pub const NUM_NAMES: [&str; 4] = ["Off", "Numbers", "Letters", "Roman Numerals"];

impl BoxOpts {
    pub fn default_for(kind: BoxKind) -> BoxOpts {
        let o = 200; // 0.167"
        match kind {
            BoxKind::Figure => BoxOpts {
                kind,
                border: [1, 1, 1, 1],
                outside: [o; 4],
                inside: [0; 4],
                num1: 1,
                num2: 0,
                cap_style: "[BOLD]Figure 1[bold]".into(),
                cap_pos: 0,
                cap_inside: false,
                min_offset: 0,
                gray: 0,
            },
            BoxKind::Table => BoxOpts {
                kind,
                border: [0, 0, 5, 5],
                outside: [o; 4],
                inside: [o; 4],
                num1: 3,
                num2: 0,
                cap_style: "[BOLD]Table 1[bold]".into(),
                cap_pos: 1,
                cap_inside: false,
                min_offset: 0,
                gray: 0,
            },
            BoxKind::Text => BoxOpts {
                kind,
                border: [0, 0, 5, 5],
                outside: [o; 4],
                inside: [o; 4],
                num1: 1,
                num2: 0,
                cap_style: "[BOLD]1[bold]".into(),
                cap_pos: 0,
                cap_inside: false,
                min_offset: 0,
                gray: 10,
            },
            BoxKind::User => BoxOpts {
                kind,
                border: [0; 4],
                outside: [o; 4],
                inside: [0; 4],
                num1: 1,
                num2: 0,
                cap_style: "[BOLD]1[bold]".into(),
                cap_pos: 0,
                cap_inside: false,
                min_offset: 0,
                gray: 0,
            },
            BoxKind::Equation => BoxOpts {
                kind,
                border: [0; 4],
                outside: [100, 100, 100, 100],
                inside: [100; 4],
                num1: 1,
                num2: 0,
                cap_style: "[BOLD](1)[bold]".into(),
                cap_pos: 0,
                cap_inside: false,
                min_offset: 0,
                gray: 0,
            },
        }
    }
}

/// `[HLine:…]` / `[VLine:…]`.
#[derive(Clone, Debug, PartialEq)]
pub struct GLine {
    pub vertical: bool,
    /// horizontal lines: 0 Left, 1 Right, 2 Center, 3 Full, 4 Set Position;
    /// vertical lines: 0 Left Margin, 1 Right Margin, 2 Between Columns, 3 Set Position
    pub halign: u8,
    pub x: i32,
    /// horizontal lines: 0 Baseline, 4 Set Position; vertical lines:
    /// 0 Full Page, 1 Top, 2 Center, 3 Bottom, 4 Set Position
    pub valign: u8,
    pub y: i32,
    /// 0 = automatic (margin to margin / full page)
    pub length: i32,
    pub width: i32,
    /// % of black
    pub gray: u8,
    /// Line style and colour (linefill.rs); `width` is the whole of the
    /// line across.
    pub pen: crate::linefill::Pen,
    /// Room kept free on both sides of the line (6.x: Spacing); of a
    /// horizontal line with `space2`, above it.
    pub space: i32,
    /// 6.x Spacing as two values: of a horizontal line the room below it
    /// (`None`: as above it); of a vertical line at the left or right
    /// margin, its distance from the margin (`None`: 0.083").
    pub space2: Option<i32>,
    /// A vertical line halfway between the margins (`halign` 2) that is
    /// 6.x's Centered rather than 5.1's Between Columns: drawn alike, it
    /// is written back to a 6.x file as Centered.
    pub centered: bool,
}

impl GLine {
    pub fn new(vertical: bool, length: i32) -> GLine {
        GLine { vertical, halign: if vertical { 0 } else { 3 }, x: 0, valign: 0, y: 0, length, width: 16, gray: 100, pen: crate::linefill::Pen::of(crate::linefill::SINGLE), space: 0, space2: None, centered: false }
    }
    /// Line style, colour and spacing as Reveal Codes adds them (nothing
    /// for a plain single line).
    pub fn style_text(&self, defs: &[crate::linefill::LineDef]) -> String {
        let mut s = String::new();
        if self.pen != crate::linefill::Pen::default() {
            s.push_str(&format!(",{}", crate::linefill::pen_name_in(defs, self.pen)));
        }
        match (self.vertical, self.space2) {
            // (to the thousandth, as the box of 6.2 shows it: 0.125")
            (true, Some(g)) => s.push_str(&format!(",Spacing {}", fmt_fine(g))),
            (false, Some(b)) if b != self.space => s.push_str(&format!(",Spacing {},{}", fmt_fine(self.space), fmt_fine(b))),
            _ if self.space > 0 => s.push_str(&format!(",Spacing {}", fmt_fine(self.space))),
            _ => {}
        }
        s
    }
    /// The room below a horizontal line.
    pub fn below(&self) -> i32 {
        self.space2.unwrap_or(self.space).max(0)
    }
    /// How far a vertical line at a margin stands from it.
    pub fn margin_gap(&self) -> i32 {
        self.space2.unwrap_or(100).max(0)
    }
    pub fn halign_name(&self) -> String {
        if self.vertical {
            match self.halign {
                0 => "Left Margin".into(),
                1 => "Right Margin".into(),
                // (drawn halfway between the margins: in the 6.2 interface
                // the Centered of its box; 5.1 calls it Between Columns)
                2 if crate::dlg::on() => "Centered".into(),
                2 => "Between Columns".into(),
                _ => fmt_inches(self.x),
            }
        } else {
            match self.halign {
                0 => "Left".into(),
                1 => "Right".into(),
                2 => "Center".into(),
                3 => "Full".into(),
                _ => fmt_inches(self.x),
            }
        }
    }
    pub fn valign_name(&self) -> String {
        if self.vertical {
            match self.valign {
                0 => "Full Page".into(),
                1 => "Top".into(),
                2 => "Center".into(),
                3 => "Bottom".into(),
                _ => fmt_inches(self.y),
            }
        } else if self.valign == 0 {
            "Baseline".into()
        } else {
            fmt_inches(self.y)
        }
    }
}

// ================================================================ reveal codes

/// Reveal Codes text; `#` stands for the box number (filled in by the
/// caller from the layout).
pub fn reveal(c: &Code) -> Option<String> {
    Some(match c {
        Code::GBox(b) => {
            let cap = crate::reveal::preview(&b.caption);
            format!("[{}:#;{};{}{}]", b.kind.reveal(), b.file, cap, crate::gbox::reveal_more(b))
        }
        Code::BoxOpt(o) => format!("[{} Opt]", o.kind.short()),
        Code::BoxNewNum(k, n) => format!("[New {} Num:{}]", k.short(), n),
        Code::BoxNum => "[Box Num]".into(),
        Code::GLine(l) => {
            let len = if l.length > 0 { fmt_inches(l.length) } else { "Auto".into() };
            format!(
                "[{}:{},{},{},{},{}%{}]",
                if l.vertical { "VLine" } else { "HLine" },
                l.halign_name(),
                l.valign_name(),
                len,
                fmt_fine(l.width),
                l.gray,
                l.style_text(&[])
            )
        }
        _ => return None,
    })
}

/// Thin measurements (line widths) with three decimals: `0.013"`.
pub fn fmt_fine(wpu: i32) -> String {
    if UNIT_ENTRY.load(std::sync::atomic::Ordering::Relaxed) != b'"' {
        return fmt_inches(wpu);
    }
    let s = format!("{:.3}", wpu as f64 / 1200.0);
    format!("{}\"", s.trim_end_matches('0').trim_end_matches('.'))
}

/// Number formatting for box numbers: 1 Numbers, 2 Letters, 3 Roman.
pub fn fmt_num(n: u32, method: u8) -> String {
    match method {
        2 => {
            let mut s = String::new();
            let mut k = n.max(1);
            while k > 0 {
                k -= 1;
                s.insert(0, (b'A' + (k % 26) as u8) as char);
                k /= 26;
            }
            s
        }
        3 => {
            let mut k = n.max(1);
            let mut s = String::new();
            for (v, r) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
                while k >= v {
                    s.push_str(r);
                    k -= v;
                }
            }
            s
        }
        _ => n.to_string(),
    }
}

/// The caption with `[Box Num]` replaced by the caption number style.
pub fn expand_caption(caption: &[El], o: &BoxOpts, num: &str) -> Vec<El> {
    let mut out = vec![];
    for e in caption {
        if matches!(e, El::Code(Code::BoxNum)) {
            out.extend(style_els(&o.cap_style, num));
        } else {
            out.push(e.clone());
        }
    }
    out
}

/// `[BOLD]Figure 1[bold]` → elements.
pub fn style_els(style: &str, num: &str) -> Vec<El> {
    let mut out = vec![];
    let mut rest = style;
    while !rest.is_empty() {
        if rest.starts_with('[') {
            if let Some(e) = rest.find(']') {
                let name = &rest[1..e];
                if let Some(a) = Attr::from_mnemonic(name) {
                    let on = name.chars().any(|c| c.is_uppercase());
                    out.push(El::Code(if on { Code::AttrOn(a) } else { Code::AttrOff(a) }));
                    rest = &rest[e + 1..];
                    continue;
                }
            }
        }
        let c = rest.chars().next().unwrap();
        if c == '1' {
            out.extend(num.chars().map(El::Ch));
        } else {
            out.push(El::Ch(c));
        }
        rest = &rest[c.len_utf8()..];
    }
    out
}

// ================================================================ stream

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(d: &[u8]) -> String {
    let mut s = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            if k <= c.len() {
                s.push(B64[(n >> (18 - 6 * k)) as usize & 63] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

pub fn b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

fn vpos_str(v: VPos) -> String {
    match v {
        VPos::Full => "F".into(),
        VPos::Top => "T".into(),
        VPos::Center => "C".into(),
        VPos::Bottom => "B".into(),
        VPos::Baseline => "L".into(),
        VPos::Set(n) => format!("S{n}"),
    }
}
fn parse_vpos(s: &str) -> VPos {
    match s {
        "F" => VPos::Full,
        "T" => VPos::Top,
        "C" => VPos::Center,
        "B" => VPos::Bottom,
        "L" => VPos::Baseline,
        _ => VPos::Set(s.get(1..).and_then(|x| x.parse().ok()).unwrap_or(0)),
    }
}
fn hpos_str(h: HPos) -> String {
    match h {
        HPos::Left => "L".into(),
        HPos::Right => "R".into(),
        HPos::Center => "C".into(),
        HPos::Full => "F".into(),
        HPos::Set(n) => format!("S{n}"),
    }
}
fn parse_hpos(s: &str) -> HPos {
    match s {
        "L" => HPos::Left,
        "R" => HPos::Right,
        "C" => HPos::Center,
        "F" => HPos::Full,
        _ => HPos::Set(s.get(1..).and_then(|x| x.parse().ok()).unwrap_or(0)),
    }
}

fn list<T: ToString>(v: &[T]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}
fn nums(s: &str) -> Vec<i32> {
    s.split(',').filter_map(|x| x.parse().ok()).collect()
}

/// Code → stream record (without the leading `k`).  Fields are `|`
/// separated and escaped by stream.rs rules.
pub fn to_stream(c: &Code) -> Option<String> {
    use crate::stream::{els_to_string, esc};
    Some(match c {
        Code::GBox(b) => {
            let i = &b.img;
            // (the 6.x parts only when the box has any: a 5.1 box is
            // written as ever)
            let mut im = vec![i.dx, i.dy, i.sx, i.sy, i.rot, i.mirror as i32, i.invert as i32, i.bw as i32];
            if i.bright != 0 || i.contrast != 0 || i.fill != 0 {
                im.extend([i.bright as i32, i.contrast as i32, i.fill as i32]);
            }
            let x = crate::gbox::x_to_str(&b.x);
            format!(
                "GBox|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}{}",
                b.kind.idx(),
                b.contents as u8,
                esc(&b.file),
                b.data.as_ref().map(|d| b64_encode(d)).unwrap_or_default(),
                esc(&els_to_string(&b.text)),
                esc(&b.equation),
                esc(&els_to_string(&b.caption)),
                b.anchor as u8,
                vpos_str(b.vpos),
                hpos_str(b.hpos),
                b.width,
                b.height,
                b.auto,
                b.wrap as u8,
                list(&im),
                if x.is_empty() { String::new() } else { format!("|{}", esc(&x)) }
            )
        }
        Code::BoxOpt(o) => format!(
            "BOpt|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            o.kind.idx(),
            list(&o.border),
            list(&o.outside),
            list(&o.inside),
            o.num1,
            o.num2,
            esc(&o.cap_style),
            o.cap_pos,
            o.cap_inside as u8,
            o.min_offset,
            o.gray
        ),
        Code::BoxNewNum(k, n) => format!("BNum|{}|{n}", k.idx()),
        Code::BoxNum => "BoxNum".into(),
        Code::GLine(l) => {
            // (line style and spacing only when they are not the plain ones)
            let more = if l.pen != crate::linefill::Pen::default() || l.space != 0 || l.space2.is_some() { format!("|{}|{}", crate::linefill::pen_to_str(l.pen), l.space) } else { String::new() };
            // (the second spacing of 6.x only when there is one)
            let more = match l.space2 {
                Some(b) => format!("{more}|{b}"),
                None => more,
            };
            // (Centered of 6.x: a twelfth part, `C`, the ones before it
            // written; versions before 2.0.10 read eleven)
            let more = if l.centered && l.vertical && l.halign == 2 {
                format!("|{}|{}|{}|C", crate::linefill::pen_to_str(l.pen), l.space, l.space2.map_or(String::new(), |b| b.to_string()))
            } else {
                more
            };
            format!("GLine|{}|{}|{}|{}|{}|{}|{}|{}{more}", l.vertical as u8, l.halign, l.x, l.valign, l.y, l.length, l.width, l.gray)
        }
        _ => return None,
    })
}

pub fn from_stream(p: &[&str]) -> Option<Code> {
    use crate::stream::{string_to_els, unesc};
    let g = |i: usize| p.get(i).copied().unwrap_or("");
    let n = |i: usize| g(i).parse::<i32>().unwrap_or(0);
    Some(match g(0) {
        "GBox" => {
            let im = nums(g(15));
            let iv = |k: usize, d: i32| im.get(k).copied().unwrap_or(d);
            let data = if g(4).is_empty() { None } else { Some(Arc::new(b64_decode(g(4)))) };
            Code::GBox(Box::new(GBox {
                kind: BoxKind::from_idx(n(1) as usize),
                contents: match n(2) {
                    1 => Contents::Image,
                    2 => Contents::Text,
                    3 => Contents::Equation,
                    _ => Contents::Empty,
                },
                file: unesc(g(3)),
                data,
                text: string_to_els(&unesc(g(5))),
                equation: unesc(g(6)),
                caption: string_to_els(&unesc(g(7))),
                anchor: match n(8) {
                    1 => Anchor::Page,
                    2 => Anchor::Char,
                    _ => Anchor::Para,
                },
                vpos: parse_vpos(g(9)),
                hpos: parse_hpos(g(10)),
                width: n(11),
                height: n(12),
                auto: n(13) as u8,
                wrap: g(14) != "0",
                img: ImgEdit { dx: iv(0, 0), dy: iv(1, 0), sx: iv(2, 100), sy: iv(3, 100), rot: iv(4, 0), mirror: iv(5, 0) != 0, invert: iv(6, 0) != 0, bw: iv(7, 0) != 0, bright: iv(8, 0).clamp(-100, 100) as i8, contrast: iv(9, 0).clamp(-100, 100) as i8, fill: iv(10, 0).clamp(0, 2) as u8 },
                x: crate::gbox::x_from_str(&unesc(g(16))),
            }))
        }
        "BOpt" => {
            let kind = BoxKind::from_idx(n(1) as usize);
            let mut o = BoxOpts::default_for(kind);
            let b = nums(g(2));
            for k in 0..4 {
                o.border[k] = b.get(k).copied().unwrap_or(0).clamp(0, 6) as u8;
                o.outside[k] = nums(g(3)).get(k).copied().unwrap_or(0);
                o.inside[k] = nums(g(4)).get(k).copied().unwrap_or(0);
            }
            o.num1 = n(5) as u8;
            o.num2 = n(6) as u8;
            o.cap_style = unesc(g(7));
            o.cap_pos = n(8) as u8;
            o.cap_inside = g(9) == "1";
            o.min_offset = n(10);
            o.gray = n(11).clamp(0, 100) as u8;
            Code::BoxOpt(Box::new(o))
        }
        "BNum" => Code::BoxNewNum(BoxKind::from_idx(n(1) as usize), n(2).max(1) as u32),
        "BoxNum" => Code::BoxNum,
        "GLine" => Code::GLine(GLine {
            vertical: g(1) == "1",
            halign: n(2) as u8,
            x: n(3),
            valign: n(4) as u8,
            y: n(5),
            length: n(6),
            width: n(7),
            gray: n(8).clamp(0, 100) as u8,
            pen: crate::linefill::pen_from_str(g(9)).unwrap_or_default(),
            space: n(10).max(0),
            space2: g(11).parse::<i32>().ok().map(|v| v.clamp(0, 6000)),
            centered: g(12) == "C",
        }),
        _ => return None,
    })
}

// ================================================================ sizes

/// Height of nested text laid out `w` wide.
pub fn text_height(doc: &Document, els: &[El], w: i32, m: &dyn Metrics) -> i32 {
    if els.is_empty() {
        return 0;
    }
    let mut d = Document::new();
    d.init = doc.init.clone();
    d.init.left = 0;
    d.init.right = (d.init.page_width - w.max(COL_WPU * 4)).max(0);
    crate::layout::block_height(&d, els, m)
}

/// The width of this box is that of its text (5.1: Auto Both)?
pub fn text_width_auto(b: &GBox) -> bool {
    b.x.out && b.auto & 3 == 3 && b.contents == Contents::Text && !b.text.is_empty() && (b.anchor == Anchor::Char || b.hpos != HPos::Full)
}

/// Width of the longest line of nested text in a column of width `most`.
fn text_width(doc: &Document, els: &[El], most: i32, m: &dyn Metrics) -> i32 {
    let mut d = Document::new();
    d.init = doc.init.clone();
    d.init.left = 0;
    d.init.right = (d.init.page_width - most.max(COL_WPU * 4)).max(0);
    crate::layout::block_width(&d, els, m).min(most)
}

/// Runs of nested text laid out in the column (x, w) with its top at y.
pub fn runs_in(doc: &Document, els: &[El], m: &dyn Metrics, x: i32, y: i32, w: i32) -> Vec<Run> {
    let mut d = Document::new();
    d.init = doc.init.clone();
    d.init.left = x;
    d.init.right = (d.init.page_width - x - w.max(COL_WPU * 4)).max(0);
    if d.init.right == 0 {
        d.init.page_width = x + w.max(COL_WPU * 4);
    }
    crate::page::nested_runs(&d, els, m, y).0
}

fn eq_size(doc: &Document) -> u32 {
    doc.init.font.size_cpt.max(1000)
}

/// The room the border of a box takes on each side: what is in the box
/// starts inside it, and an automatic height counts it (measured on 5.1,
/// screen and print: single, dashed and dotted 0.013", double 0.04", thick
/// 0.063", extra thick 0.125").  Nothing for a box that is not one of 5.1.
pub fn border_room(b: &GBox, o: &BoxOpts) -> [i32; 4] {
    if !b.x.out {
        return [0; 4];
    }
    o.border.map(|s| match s {
        0 => 0,
        2 => 48,
        5 => 75,
        6 => 150,
        _ => 16,
    })
}

/// Frame (border box) size for a box: (width, height).  `avail` is the
/// width between the margins, `body_h` the height between top and bottom
/// margins (for Full Page boxes).
pub fn frame_size(doc: &Document, b: &GBox, o: &BoxOpts, avail: i32, body_h: i32, m: &dyn Metrics) -> (i32, i32) {
    let mut w = if b.anchor != Anchor::Char && b.hpos == HPos::Full { avail } else { b.width };
    let br = border_room(b, o);
    if text_width_auto(b) {
        // (measured on 5.1, Auto Both: as wide as the text, at most 3.25"
        // or what the box was given)
        let side = o.inside[0] + o.inside[1] + br[0] + br[1];
        w = side + text_width(doc, &b.text, w.max(3900) - side, m);
    }
    w = w.max(COL_WPU * 2);
    let inner_w = (w - o.inside[0] - o.inside[1] - br[0] - br[1]).max(COL_WPU);
    let mut h = b.height;
    if b.auto & 1 != 0 {
        h = match b.contents {
            // (a text box with no text keeps the height it was given: a
            // user box that is only a border, as in PRINTER.TST)
            Contents::Text if b.text.is_empty() => b.height,
            Contents::Text => text_height(doc, &b.text, inner_w, m) + o.inside[2] + o.inside[3] + br[2] + br[3],
            Contents::Equation => {
                let e = crate::equation::layout_fit(&b.equation, eq_size(doc), inner_w, m);
                e.asc + e.desc + o.inside[2] + o.inside[3] + br[2] + br[3]
            }
            Contents::Image => match b.data.as_ref().and_then(|d| crate::raster::dims(d)) {
                Some((iw, ih)) if iw > 0 => (w as i64 * ih as i64 / iw as i64) as i32,
                _ => b.height,
            },
            Contents::Empty => b.height,
        };
        if !b.x.out {
            h = h.max(240);
        }
    }
    if b.anchor == Anchor::Page && b.vpos == VPos::Full {
        // (measured on 5.1: a full page box stands on the margins, the
        // space outside its border is not taken off)
        h = if b.x.out { body_h } else { body_h - o.outside[2] - o.outside[3] };
    }
    (w, h.max(COL_WPU))
}

/// Frame size of a character box, no larger than a page.
fn char_size(doc: &Document, b: &GBox, o: &BoxOpts, m: &dyn Metrics) -> (i32, i32) {
    let (w, h) = frame_size(doc, b, o, b.width, 0, m);
    (w.min(doc.init.page_width), h.min(doc.init.page_height))
}

/// Caption height incl. the gap to the frame (0 if no caption).
pub fn caption_height(doc: &Document, b: &GBox, o: &BoxOpts, num: &str, w: i32, m: &dyn Metrics) -> i32 {
    if b.caption.is_empty() {
        return 0;
    }
    text_height(doc, &expand_caption(&b.caption, o, num), w, m) + 60
}

// ================================================================ layout support

/// Where a box ended up (WPU, absolute on its page).
#[derive(Clone, Debug)]
pub struct BoxGeom {
    pub el: usize,
    pub kind: BoxKind,
    pub anchor: Anchor,
    pub num: String,
    pub opts: BoxOpts,
    /// frame
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// caption height (drawn below or above the frame)
    pub cap_h: i32,
    pub page: u32,
    /// paragraph boxes: offset of the frame top from the anchor row;
    /// page boxes: absolute frame top; character boxes: descent below
    /// the frame bottom.
    pub dy: i32,
    pub vrow: Option<usize>,
    pub line: usize,
    /// A paragraph box that did not fit: moved to the top of the next page.
    pub bumped: bool,
    /// Border and fill drawn through linefill.rs (a border of the box's
    /// own or of its style); `None`: the lines and shading of `opts`.
    pub deco: Option<crate::linefill::Deco>,
    /// Where the caption goes (gbox.rs).
    pub cap: crate::gbox::CapGeom,
    /// Drawn as a raised button / with a pale picture.
    pub button: bool,
    pub wash: bool,
    /// A box at a fixed place: the page it stays on (0 = not fixed).
    pub fixed: u32,
    /// From the top of the room the box takes from the text down to the
    /// top of its frame.
    pub lead: i32,
    /// The text runs through the box (Wrap Text Around Box: No).
    pub through: bool,
    /// A box of 5.1.
    pub five: bool,
    /// A page box: how many pages behind its code it stands.
    pub later: u32,
    /// The left and right edge of the room the box takes from the text,
    /// not further out than the margins (the outline on the text screen).
    pub room: (i32, i32),
}

impl BoxGeom {
    /// Outer extent incl. outside spacing and caption: (x0, y0, x1, y1).
    pub fn outer(&self) -> (i32, i32, i32, i32) {
        let o = &self.opts;
        let e = self.cap.ext;
        (self.x - o.outside[0] - e[0], self.y - o.outside[2] - e[2], self.x + self.w + o.outside[1] + e[1], self.y + self.h + e[3] + o.outside[3])
    }
}

/// The least room beside a box that 5.1 puts text in: two letters of ten
/// to the inch (measured: 0.23" is used, 0.13" is not).
const SIDE_MIN: i32 = 240;

struct Zone {
    x0: i32,
    x1: i32,
    /// paragraph zones: height still to wrap around
    remaining: i32,
    /// page zones: (page, y0, y1)
    page: Option<(u32, i32, i32)>,
    /// paragraph zones: from the top of the zone down to where the box
    /// begins, the lines of the paragraph above it keep their full width
    skip: i32,
    /// the rows of the caption, from the top of the frame
    cap_rows: (i32, i32),
    /// paragraph zones: the whole height
    total: i32,
    flow: crate::gbox::Flow,
    /// a box of 5.1
    five: bool,
    /// contour: the outline of the picture and how far below the top of
    /// the zone the top of the frame is
    bands: Option<(crate::gbox::Bands, i32)>,
}

/// The room for text on one line beside the boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Narrow {
    /// no room: the line stays empty
    None,
    One(i32, i32),
    /// text on both sides of a box: left part, right part
    Two((i32, i32), (i32, i32)),
}

/// Page/margin context for laying out a box.
#[derive(Clone)]
pub struct Ctx {
    /// Inside text columns: the edges of the column.
    pub col: Option<(i32, i32)>,
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
    pub page_w: i32,
    pub page_h: i32,
    pub page: u32,
    pub y: i32,
    pub vrow: Option<usize>,
    pub line: usize,
}

/// Pass 1 counts the lines of newspaper columns as if they stood one below
/// the other; the boxes of 5.1 need the place they get in the end.
struct News {
    block: usize,
    col: usize,
    /// the top of the columns on this page
    top: i32,
    page: u32,
    y: i32,
}

/// Per-layout state: numbering, options, wrap zones, geometry.
#[derive(Default)]
pub struct LayoutState {
    seen: usize,
    counters: [u32; 5],
    opts: Vec<BoxOpts>,
    nums: HashMap<usize, String>,
    active: HashSet<usize>,
    zones: Vec<Zone>,
    pub boxes: Vec<BoxGeom>,
    /// the height of the last line; from the line of the code down to the
    /// place it counts from (`activate_range`)
    last_h: i32,
    /// the first and the last place of text on the page
    margins: (i32, i32),
    behind: i32,
    /// newspaper columns: where the line really stands (`column`)
    news: Option<News>,
    /// the text columns in force: their number, their edges
    col_x: Option<(usize, Vec<(i32, i32)>)>,
    /// the document's box styles (gbox.rs)
    styles: Vec<crate::gbox::BoxStyle>,
}

/// Codes that may precede a box at the start of a line.
fn leading_code(c: &Code) -> bool {
    !matches!(
        c,
        Code::HRt
            | Code::HPg
            | Code::Tab
            | Code::Indent
            | Code::DblIndent
            | Code::MarRel
            | Code::Center
            | Code::CenterDot
            | Code::FlushRight
            | Code::HardSpace
            | Code::HardHyphen
            | Code::Note { .. }
            | Code::TblDef { .. }
            | Code::Row
            | Code::Cell
            | Code::TblOff
    ) && !matches!(c, Code::GBox(b) if b.anchor == Anchor::Char)
}

impl LayoutState {
    pub fn new() -> LayoutState {
        LayoutState { opts: BoxKind::ALL.iter().map(|k| BoxOpts::default_for(*k)).collect(), ..Default::default() }
    }

    /// Numbering / options codes, each processed once in document order.
    pub fn visit(&mut self, i: usize, c: &Code) {
        if i < self.seen {
            return;
        }
        self.seen = i + 1;
        match c {
            Code::BoxOpt(o) => self.opts[o.kind.idx()] = (**o).clone(),
            Code::BoxNewNum(k, n) => self.counters[k.idx()] = n.saturating_sub(1),
            // the system counters of Counters are these numbers (counters.rs)
            Code::Fmt(crate::fmt::Fmt::Counter { name, level: 1, op }) => {
                if let Some(k) = crate::counters::system_idx(name) {
                    crate::counters::box_counter(&mut self.counters[k], *op);
                }
            }
            Code::GBox(b) => {
                let k = b.counter_kind().idx();
                self.counters[k] += 1;
                let method = if b.x.is_plain() { self.opts[b.kind.idx()].num1 } else { self.look(b).o.num1 };
                let s = fmt_num(self.counters[k], method);
                self.nums.insert(i, s);
            }
            _ => {}
        }
    }

    pub fn num(&self, i: usize) -> String {
        self.nums.get(&i).cloned().unwrap_or_else(|| "1".into())
    }

    /// The looks of a box here: its own, its style's, the box options'.
    pub fn look(&self, b: &GBox) -> crate::gbox::Look {
        crate::gbox::look_in(&self.styles, b, &self.opts[b.kind.idx()])
    }

    /// For a document: its box styles are known, and the boxes at a
    /// fixed place on a page are there before the text is laid out.
    /// `for_doc` of a document known to have no graphics boxes.
    pub fn without_boxes(doc: &Document) -> LayoutState {
        LayoutState { styles: doc.box_styles.clone(), ..LayoutState::new() }
    }

    pub fn for_doc(doc: &Document, m: &dyn Metrics) -> LayoutState {
        let mut st = LayoutState { styles: doc.box_styles.clone(), ..LayoutState::new() };
        if !doc.els.iter().any(|e| matches!(e, El::Code(Code::GBox(b)) if b.x.fixed && b.x.fixed_page > 0)) {
            return st;
        }
        // numbers and options as they are where each box stands
        let mut dry = LayoutState { styles: doc.box_styles.clone(), ..LayoutState::new() };
        let i = &doc.init;
        for (k, e) in doc.els.iter().enumerate() {
            let El::Code(c) = e else { continue };
            dry.visit(k, c);
            if let Code::GBox(b) = c {
                if b.x.fixed && b.x.fixed_page > 0 && b.anchor == Anchor::Page {
                    st.opts = dry.opts.clone();
                    st.nums.insert(k, dry.num(k));
                    let cx = Ctx { col: None, left: i.left, right: i.right, top: i.top, bottom: i.bottom, page_w: i.page_width, page_h: i.page_height, page: b.x.fixed_page, y: i.top, vrow: None, line: 0 };
                    st.activate(doc, k, b, &cx, m);
                }
            }
        }
        st.opts = BoxKind::ALL.iter().map(|k| BoxOpts::default_for(*k)).collect();
        st
    }

    /// Paragraph/page boxes among the codes starting a line take effect
    /// for this line already.
    /// A line begins in the current column of `run`, or outside of columns.
    pub fn column(&mut self, run: Option<&crate::columns::ColRun>, page: u32, y: i32, margins: (i32, i32)) {
        self.margins = margins;
        let page_top = margins.0;
        if run.map(|r| r.block) != self.col_x.as_ref().map(|c| c.0) {
            self.col_x = run.map(|r| (r.block, r.x.clone()));
        }
        let Some((block, col)) = run.filter(|r| !r.parallel()).map(|r| (r.block, r.cur)) else {
            self.news = None;
            return;
        };
        match &mut self.news {
            Some(n) if n.block == block => {
                if col != n.col {
                    if col < n.col {
                        (n.page, n.top) = (n.page + 1, page_top);
                    }
                    (n.col, n.y) = (col, n.top);
                }
            }
            n => *n = Some(News { block, col, top: y, page, y }),
        }
    }

    /// Page and height of a line `lh` high for a box of 5.1.
    fn at5(&self, page: u32, y: i32, lh: i32) -> (u32, i32) {
        let (page, y) = self.news.as_ref().map_or((page, y), |n| (n.page, n.y));
        // (the first line of a page is placed before the page begins)
        if self.news.is_none() && y + lh > self.margins.1 && y > self.margins.0 { (page + 1, self.margins.0) } else { (page, y) }
    }

    /// Are the boxes in the way here and those in front of the text at `k`
    /// all boxes of 5.1 (and is there one)?
    pub fn only_five(&self, doc: &Document, k: usize) -> bool {
        let ahead = doc.els[k..].iter().map_while(|e| if let El::Code(c) = e { leading_code(c).then_some(c) } else { None });
        let mut all = self.zones.iter().map(|z| z.five).chain(ahead.filter_map(|c| if let Code::GBox(b) = c { (b.anchor != Anchor::Char).then_some(b.x.out) } else { None })).peekable();
        all.peek().is_some() && all.all(|x| x)
    }

    pub fn activate_leading(&mut self, doc: &Document, i: usize, cx: &Ctx, m: &dyn Metrics) {
        // (a box goes by the margins of the [L/R Mar] codes before it:
        // `[L/R Mar][Usr Box][L/R Mar][Usr Box]` places two boxes at two
        // different margins)
        self.behind = 0;
        let mut here = cx.clone();
        let mut k = i;
        while let Some(El::Code(c)) = doc.els.get(k) {
            if !leading_code(c) {
                break;
            }
            self.visit(k, c);
            match c {
                Code::GBox(b) => self.activate(doc, k, b, &here, m),
                Code::LRMargin { left, right } => (here.left, here.right) = (*left, *right),
                _ => {}
            }
            k += 1;
        }
    }

    /// Boxes inside the line just finished take effect from the next line.
    pub fn activate_range(&mut self, doc: &Document, r: std::ops::Range<usize>, cx: &Ctx, m: &dyn Metrics) {
        self.behind = self.last_h;
        for k in r {
            if let Some(El::Code(c @ Code::GBox(b))) = doc.els.get(k) {
                self.visit(k, c);
                if b.anchor != Anchor::Char {
                    self.activate(doc, k, b, cx, m);
                }
            }
        }
    }

    fn activate(&mut self, doc: &Document, k: usize, b: &GBox, cx: &Ctx, m: &dyn Metrics) {
        use crate::gbox::{self, Flow};
        if b.anchor == Anchor::Char || !self.active.insert(k) {
            return;
        }
        // a box of 5.1: what was measured there is for these only, boxes
        // of other formats stand where they stood before 2.0.14
        let five = b.x.out;
        // (measured on 5.1, printed: in text columns a paragraph box and a
        // page box go by the column their code is in)
        let mut here = cx.clone();
        // (… `Columns`: by the columns named)
        let named = || {
            let x = &self.col_x.as_ref()?.1;
            let at = |n: u8| x.get(n as usize - 1).or(x.last());
            (b.anchor == Anchor::Page && b.x.hcol && b.x.cols.0 > 0).then(|| Some((at(b.x.cols.0)?.0, at(b.x.cols.1.max(b.x.cols.0))?.1)))?
        };
        if let Some((a, z)) = cx.col.filter(|_| five).map(|c| named().unwrap_or(c)) {
            (here.left, here.right) = (a, cx.page_w - z);
        }
        if five {
            (here.page, here.y) = self.at5(cx.page, cx.y, self.last_h);
        }
        // (measured on 5.1, printed: a second box, of the same paragraph or
        // of a later one, stands beside the first, at the room that takes)
        if five && b.anchor == Anchor::Para {
            let off = if let VPos::Set(v) = b.vpos { v } else { 0 };
            for z in self.zones.iter().filter(|z| z.five && z.page.is_none() && z.remaining > off) {
                let (a, r) = (here.left, here.page_w - here.right);
                let (la, lr) = if z.x0 - a < r - z.x1 { (z.x1.max(a), r) } else { (a, z.x0.min(r)) };
                if lr - la >= 1200 {
                    (here.left, here.right) = (la, here.page_w - lr);
                }
            }
        }
        let cx = &here;
        let lk = self.look(b);
        let o = lk.o.clone();
        let num = self.num(k);
        let avail = (cx.page_w - cx.left - cx.right).max(COL_WPU * 4);
        let body_h = (cx.page_h - cx.top - cx.bottom).max(1200);
        let fixed = b.x.fixed && b.anchor == Anchor::Page;
        let (mut w, mut h) = frame_size(doc, b, &o, avail, body_h, m);
        if five && b.hpos != HPos::Full {
            // (measured on 5.1, printed: a box is never wider than the room
            // between the margins without the space on its other side)
            let most = match b.hpos {
                HPos::Right => avail - o.outside[0],
                HPos::Center => avail - o.outside[0] - o.outside[1],
                HPos::Set(x) => cx.page_w - x,
                _ => avail - o.outside[1],
            }
            .max(COL_WPU * 2);
            if w > most {
                (w, h) = frame_size(doc, &GBox { width: most, auto: b.auto & 1, ..b.clone() }, &o, avail, body_h, m);
            }
        }
        // (a size that no page has, from a damaged file)
        (w, h) = (w.min(cx.page_w), h.min(cx.page_h));
        // the caption: its text set as wide as its options say
        let th = if b.caption.is_empty() { 0 } else { text_height(doc, &expand_caption(&b.caption, &o, &num), gbox::cap_col(&lk.cap, w), m) };
        let mut cap = gbox::cap_geom(&lk.cap, w, h, th);
        if th > 0 && lk.cap.place == 1 && cap.side < 2 && b.auto & 1 != 0 {
            // a caption inside a box of automatic height: the box grows
            h += cap.inset[2] + cap.inset[3];
            cap = gbox::cap_geom(&lk.cap, w, h, th);
        }
        if b.anchor == Anchor::Page && b.vpos == VPos::Full && !fixed {
            h = (h - cap.ext[2] - cap.ext[3]).max(COL_WPU);
            cap = gbox::cap_geom(&lk.cap, w, h, th);
        }
        let e = cap.ext;
        let x = match b.hpos {
            HPos::Left => cx.left + e[0] + b.x.hoff,
            HPos::Right => cx.page_w - cx.right - w - e[1] + b.x.hoff,
            HPos::Center => cx.left + (avail - w) / 2 + b.x.hoff,
            HPos::Full => cx.left,
            HPos::Set(v) => v,
        };
        let above = e[2];
        let outer_h = o.outside[2] + e[2] + h + e[3] + o.outside[3];
        let mut bumped = false;
        let mut later = 0;
        let (mut dy, mut zone_page) = if b.anchor == Anchor::Para {
            let off = match b.vpos {
                VPos::Set(v) => v.max(0),
                _ => 0,
            };
            // below boxes of earlier paragraphs that are still in the way
            let (ox0, ox1) = if five { (x - e[0], x + w + e[1]) } else { (x - o.outside[0] - e[0], x + w + o.outside[1] + e[1]) };
            let push = self.zones.iter().filter(|z| z.page.is_none() && z.x0 < ox1 && z.x1 > ox0).map(|z| z.remaining).max().unwrap_or(0);
            // (without an offset the frame stands at the top of the
            // paragraph: the space outside the border keeps the text
            // away, it does not move the box down)
            // (measured on 5.1, screen and print: with an offset the space
            // outside the border counts from there on; not in 6.2)
            // (… and a box that would not fit on the page with it stands
            // as low as it can)
            let most = cx.page_h - cx.bottom - cx.y - push - outer_h;
            let off = if five && off > most && most >= 0 { most } else { off };
            (off + push + b.room_above(&o) + above, None)
        } else if fixed {
            // from the top edge of the page to the top of the frame
            let v = match b.vpos {
                VPos::Set(v) => v,
                _ => cx.top,
            };
            (v, Some((cx.page, v - above - o.outside[2], v + h + e[3] + o.outside[3])))
        } else {
            let top = match b.vpos {
                VPos::Full | VPos::Top => cx.top,
                VPos::Center => cx.top + (body_h - outer_h) / 2,
                VPos::Bottom => cx.page_h - cx.bottom - outer_h,
                VPos::Set(v) => v,
                VPos::Baseline => cx.top,
            } + if matches!(b.vpos, VPos::Top | VPos::Center | VPos::Bottom) { b.x.voff } else { 0 };
            // (measured on 5.1: at the top, in the middle and at the bottom
            // the frame itself stands on the margin; from a set distance on
            // the space outside the border counts)
            let out = if !five { o.outside[2] } else if b.vpos == VPos::Bottom { o.outside[2] + o.outside[3] } else if matches!(b.vpos, VPos::Full | VPos::Top) { 0 } else { o.outside[2] };
            let y = top + out + above;
            (y, Some((cx.page, if five { (y - above - o.outside[2]).max(top.min(y)) } else { top }, y + h + e[3] + o.outside[3])))
        };
        // WP bumps a paragraph box that does not fit to the next page
        if b.anchor == Anchor::Para && cx.y > cx.top + 10 && outer_h <= body_h && cx.y + dy + h + e[3] + o.outside[3] > cx.page_h - cx.bottom {
            bumped = true;
            // (measured on 5.1: there the frame stands on the margin)
            let out = if five { 0 } else { o.outside[2] };
            dy = cx.top + out + above;
            zone_page = Some((cx.page + 1, cx.top, dy + h + e[3] + o.outside[3]));
        }
        // (measured on 5.1, printed: a page box whose place the text has
        // passed already stands on the next page)
        if five && b.anchor == Anchor::Page && !fixed && cx.y - self.behind > dy - above {
            later = 1;
        }
        if five && b.anchor == Anchor::Page && !fixed {
            later += b.x.skip as u32;
            zone_page = zone_page.map(|(p, a, z)| (p + later, a, z));
        }
        let flow = b.flow();
        // (measured on 5.1: the lines above a box that stands lower in its
        // paragraph keep their full width)
        let skips = five && matches!(b.vpos, VPos::Set(v) if v > 0);
        let lead = match zone_page {
            Some((_, y0, _)) => dy - y0,
            None if skips => o.outside[2] + above,
            None => above,
        };
        if flow != Flow::Through {
            let remaining = if zone_page.is_some() { 0 } else { dy + h + e[3] + o.outside[3] };
            let skip = if zone_page.is_none() && skips { (dy - above - o.outside[2]).max(0) } else { 0 };
            // (how far below the top of the zone the frame begins)
            let off = match zone_page {
                Some((_, y0, _)) => dy - y0,
                None => dy,
            };
            let bands = gbox::contour_bands(b, &lk, x, w, h).map(|bd| (bd, off));
            let cap_rows = if th > 0 { (cap.rect.1, cap.rect.1 + cap.rect.3) } else { (0, 0) };
            self.zones.push(Zone { x0: x - o.outside[0] - e[0], x1: x + w + o.outside[1] + e[1], remaining, page: zone_page, skip, total: remaining, flow, five, bands, cap_rows });
        }
        let room = ((x - o.outside[0] - e[0]).max(cx.left.min(x)), (x + w + o.outside[1] + e[1]).min((cx.page_w - cx.right).max(x + w)));
        self.boxes.push(BoxGeom {
            el: k,
            kind: b.kind,
            anchor: b.anchor,
            num,
            opts: o,
            x,
            y: 0,
            w,
            h,
            cap_h: e[2] + e[3],
            page: cx.page,
            dy,
            vrow: cx.vrow,
            line: cx.line,
            bumped,
            deco: lk.deco,
            cap,
            button: lk.button,
            wash: lk.wash,
            fixed: if fixed { cx.page } else { 0 },
            lead,
            through: flow == Flow::Through,
            five,
            later,
            room,
        });
    }

    /// The same, with both parts of a line where the text flows on both
    /// sides of a box.
    pub fn narrow2(&self, lm: i32, rm: i32, page: u32, y: i32, lh: i32) -> Narrow {
        use crate::gbox::Flow;
        let (mut l, mut r) = (lm, rm);
        let mut second: Option<(i32, i32)> = None;
        // the least room a line of text needs
        let mut min = 720;
        for z in &self.zones {
            let (page, y) = if z.five { self.at5(page, y, lh) } else { (page, y) };
            let (hit, rel) = match z.page {
                Some((p, y0, y1)) => (p == page && y < y1 && y + lh > y0, y - y0),
                None => (z.remaining > 0 && z.total - z.remaining + lh > z.skip, z.total - z.remaining),
            };
            if !hit {
                continue;
            }
            let (mut zx0, mut zx1) = (z.x0, z.x1);
            if let Some((bd, off)) = &z.bands {
                // along the outline of the picture; the caption keeps its rows
                match bd.span(rel - off, lh) {
                    Some((a, b)) => (zx0, zx1) = (a.max(z.x0), b.min(z.x1)),
                    None if rel - off < z.cap_rows.1 && rel - off + lh > z.cap_rows.0 => {}
                    None => continue,
                }
            }
            if zx1 <= l || zx0 >= r {
                continue;
            }
            match z.flow {
                Flow::Neither => return Narrow::None,
                Flow::Left if !z.five => r = r.min(zx0),
                // (5.1: where the left has no room for two letters, the
                // text goes on the right)
                Flow::Left if zx0 - l >= SIDE_MIN => {
                    r = r.min(zx0);
                    min = SIDE_MIN;
                }
                Flow::Left if r - zx1 >= SIDE_MIN => {
                    l = l.max(zx1);
                    min = SIDE_MIN;
                }
                Flow::Left => return Narrow::None,
                Flow::Right => l = l.max(zx1),
                Flow::Both if second.is_none() && zx0 - l >= 720 && r - zx1 >= 720 => {
                    second = Some((zx1, r));
                    r = zx0;
                }
                _ => {
                    if zx0 <= l + COL_WPU && zx1 >= r - COL_WPU {
                        return Narrow::None;
                    }
                    if r - zx1 >= zx0 - l {
                        l = l.max(zx1);
                    } else {
                        r = r.min(zx0);
                    }
                }
            }
        }
        match (r - l >= min, second) {
            (true, Some(s)) => Narrow::Two((l, r), s),
            (true, None) => Narrow::One(l, r),
            (false, Some((a, b))) => Narrow::One(a, b),
            (false, None) => Narrow::None,
        }
    }

    pub fn consume(&mut self, h: i32, page: u32) {
        let page = self.news.as_ref().map_or(page, |n| n.page.min(page));
        if let Some(n) = &mut self.news {
            n.y += h;
        }
        self.last_h = h;
        for z in &mut self.zones {
            if z.page.is_none() {
                z.remaining -= h;
            }
        }
        self.zones.retain(|z| match z.page {
            Some((p, ..)) => p >= page,
            None => z.remaining > 0,
        });
    }

    /// A character box in the line: (width, height, screen columns, label).
    pub fn char_box(&mut self, doc: &Document, i: usize, b: &GBox, m: &dyn Metrics) -> (i32, i32, i32, String) {
        let o = self.look(b).o;
        let (w, h) = char_size(doc, b, &o, m);
        let cols = ((w + COL_WPU / 2) / COL_WPU).max(1);
        // (real 5.1 and 6.2 show such a box as one letter, a full block)
        if !self.look(b).button {
            return (w, h, 1, "█".into());
        }
        let label = format!("[{} {}", b.kind.label(), self.num(i));
        (w, h, cols, label)
    }

    /// Record the geometry of character boxes on a finished line.
    pub fn record_char_boxes(&mut self, doc: &Document, line: &Line, li: usize, desc: i32, m: &dyn Metrics) {
        for k in line.start..line.end {
            if let Some(El::Code(Code::GBox(b))) = doc.els.get(k) {
                if b.anchor != Anchor::Char {
                    continue;
                }
                let lk = self.look(b);
                let o = lk.o;
                let (w, h) = char_size(doc, b, &o, m);
                let (_, x) = line.caret_of(k);
                self.boxes.push(BoxGeom { el: k, kind: b.kind, anchor: Anchor::Char, num: self.num(k), opts: o, x, y: 0, w, h, cap_h: 0, page: line.page, dy: desc, vrow: None, line: li, bumped: false, deco: lk.deco, cap: Default::default(), button: lk.button, wash: lk.wash, fixed: 0, lead: 0, through: false, five: b.x.out, later: 0, room: (x, x + w) });
            }
        }
    }

    pub fn has_zones(&self) -> bool {
        !self.zones.is_empty()
    }
}

/// After pagination: final page and y of every box.
pub fn finish(l: &mut Layout) {
    let mut boxes = std::mem::take(&mut l.boxes);
    for b in &mut boxes {
        let anchor_row = || -> (u32, i32) {
            // (newspaper columns are put side by side later)
            let news = b.five && l.line_col.get(b.line).copied().flatten().is_some_and(|c| l.col_blocks[c.block].kind.newspaper());
            if let Some(v) = b.vrow.filter(|_| !news) {
                if v < l.vrow_y.len() {
                    return (l.vrow_page[v], l.vrow_y[v]);
                }
            }
            let li = b.line.min(l.lines.len().saturating_sub(1));
            l.lines.get(li).map(|x| (x.page, x.y)).unwrap_or((1, 0))
        };
        match b.anchor {
            Anchor::Para if b.bumped => {
                b.page = anchor_row().0 + 1;
                b.y = b.dy;
            }
            Anchor::Para => {
                let (p, y) = anchor_row();
                b.page = p;
                b.y = y + b.dy;
            }
            Anchor::Page => {
                b.page = if b.fixed > 0 { b.fixed } else { anchor_row().0 + b.later };
                b.y = b.dy;
            }
            Anchor::Char => {
                if let Some(ln) = l.lines.get(b.line) {
                    b.page = ln.page;
                    b.y = ln.y + ln.height - b.dy - b.h;
                }
            }
        }
    }
    l.boxes = boxes;
}

/// Does this line hold a character box (text then sits on the box bottom)?
pub fn line_has_char_box(doc: &Document, line: &Line) -> bool {
    doc.els[line.start.min(doc.els.len())..line.end.min(doc.els.len())].iter().any(|e| matches!(e, El::Code(Code::GBox(b)) if b.anchor == Anchor::Char))
}

// ================================================================ pages

fn gray_color(gray: u8) -> u32 {
    let a = (gray.min(100) as u32 * 255 / 100) & 255;
    a << 24
}

fn fill(p: &mut Page, x: i32, y: i32, w: i32, h: i32, gray: u8) {
    if w <= 0 || h <= 0 {
        return;
    }
    if gray >= 100 {
        p.rules.push((x, y, w, h));
    } else if gray > 0 {
        p.images.push(Placed::solid(x, y, w, h, gray_color(gray)));
    }
}

fn border_side(p: &mut Page, x: i32, y: i32, len: i32, style: u8, horizontal: bool, inward: i32) {
    // `inward`: +1 the line grows right/down from (x,y), -1 left/up
    let seg = |p: &mut Page, a: i32, t: i32, l: i32, th: i32| {
        let off = if inward < 0 { -th } else { 0 };
        if horizontal {
            p.rules.push((x + a, y + t + off, l, th));
        } else {
            p.rules.push((x + t + off, y + a, th, l));
        }
    };
    match style {
        1 => seg(p, 0, 0, len, 16),
        2 => {
            seg(p, 0, 0, len, 12);
            seg(p, 0, 36 * inward.signum(), len, 12);
        }
        3 => {
            let mut a = 0;
            while a < len {
                seg(p, a, 0, 96.min(len - a), 16);
                a += 144;
            }
        }
        4 => {
            let mut a = 0;
            while a < len {
                seg(p, a, 0, 16.min(len - a), 16);
                a += 48;
            }
        }
        5 => seg(p, 0, 0, len, 75),
        6 => seg(p, 0, 0, len, 150),
        _ => {}
    }
}

fn margins_at(doc: &Document, idx: usize) -> (i32, i32, i32, i32) {
    let i = &doc.init;
    let (mut l, mut r, mut t, mut b) = (i.left, i.right, i.top, i.bottom);
    for e in doc.initial_codes.iter().chain(&doc.nest_start).chain(doc.els[..idx.min(doc.els.len())].iter()) {
        match e {
            El::Code(Code::LRMargin { left, right }) => {
                l = *left;
                r = *right;
            }
            El::Code(Code::TBMargin { top, bottom }) => {
                t = *top;
                b = *bottom;
            }
            _ => {}
        }
    }
    (l, r, t, b)
}

/// Draw boxes and graphic lines onto the physical pages.
pub fn draw(doc: &Document, layout: &Layout, pages: &mut Vec<Page>, m: &dyn Metrics) {
    // a box bumped past the last page of text gets its own page
    while let Some(last) = layout.boxes.iter().map(|b| b.page as usize).max().filter(|p| *p > pages.len() && *p <= pages.len() + 1) {
        let _ = last;
        let n = pages.len() as u32 + 1;
        pages.push(Page { number: n, width: doc.init.page_width, height: doc.init.page_height, ..Default::default() });
    }
    for g in &layout.boxes {
        let Some(El::Code(Code::GBox(b))) = doc.els.get(g.el) else { continue };
        let Some(p) = pages.get_mut(g.page.max(1) as usize - 1) else { continue };
        crate::gbox::draw_box(doc, b, g, p, m);
    }
    for (idx, e) in doc.els.iter().enumerate() {
        let El::Code(Code::GLine(gl)) = e else { continue };
        let li = layout.line_of(idx);
        let Some(line) = layout.lines.get(li) else { continue };
        let Some(p) = pages.get_mut(line.page.max(1) as usize - 1) else { continue };
        let (l, r, t, b) = margins_at(doc, idx);
        let pw = doc.init.page_width;
        let ph = doc.init.page_height;
        let avail = pw - l - r;
        if gl.vertical {
            let body = ph - t - b;
            let len = if gl.valign == 0 || gl.length <= 0 { body } else { gl.length };
            let x = match gl.halign {
                0 => l - gl.margin_gap() - gl.width,
                1 => pw - r + gl.margin_gap(),
                2 => l + avail / 2 - gl.width / 2,
                _ => gl.x,
            };
            let y = match gl.valign {
                0 | 1 => t,
                2 => t + (body - len) / 2,
                3 => ph - b - len,
                _ => gl.y,
            };
            gline(p, doc, gl, x, y, len);
        } else {
            let len = if gl.halign == 3 || gl.length <= 0 { avail } else { gl.length };
            let x = match gl.halign {
                0 | 3 => l,
                1 => pw - r - len,
                2 => l + (avail - len) / 2,
                _ => gl.x,
            };
            // (more room below than above: the line stands higher in its line)
            let y = if gl.valign == 0 { line.y + line.height * 4 / 5 - gl.width - (gl.below() - gl.space.max(0)) / 2 } else { gl.y };
            gline(p, doc, gl, x, y, len);
        }
    }
}

/// A graphics line on the page: a plain single line as ever, the other
/// line styles and the coloured ones through linefill.rs.
fn gline(p: &mut Page, doc: &Document, gl: &GLine, x: i32, y: i32, len: i32) {
    if gl.pen == crate::linefill::Pen::default() {
        return if gl.vertical { fill(p, x, y, gl.width.max(1), len, gl.gray) } else { fill(p, x, y, len, gl.width.max(1), gl.gray) };
    }
    let mut out = crate::linefill::Drawn::default();
    crate::linefill::gline_parts(&mut out, &doc.line_defs, gl.pen, gl.gray, gl.vertical, x, y, len, gl.width);
    out.onto(p);
}

/// The four sides of a box in the line styles of the box options.
pub fn border_sides(p: &mut Page, x: i32, y: i32, w: i32, h: i32, bs: [u8; 4]) {
    border_side(p, x, y, h, bs[0], false, 1);
    border_side(p, x + w, y, h, bs[1], false, -1);
    border_side(p, x, y, w, bs[2], true, 1);
    border_side(p, x, y + h, w, bs[3], true, -1);
}

// ================================================================ edit screen

/// Box outlines on the text-mode editing screen (`┌FIG 1───┐`), in the
/// `doc_rows` screen rows from `top` (below the menu bar and the bars): as
/// real 5.1 and 6.2 show them, the room the box takes from the text, with
/// the label in the upper line.  A box the text runs through (Wrap Text
/// Around Box: No) is not shown.
pub fn draw_outlines(g: &mut crate::grid::Grid, e: &crate::editor::Editor, top: usize, doc_rows: usize, st: crate::grid::Style) {
    use crate::layout::{DRow, VRow};
    let lay = &e.layout;
    let left = e.left_col;
    // the visual row of a screen row
    let row_v = |d: usize| match lay.drows.get(d) {
        Some(DRow::V(v) | DRow::Part { v, .. } | DRow::Rest { v, .. }) => Some(*v),
        _ => None,
    };
    let lines = |v: usize| match lay.vrows.get(v) {
        Some(VRow::Lines(ls)) => ls.as_slice(),
        _ => &[],
    };
    let extent = |v: usize| -> Option<(u32, i32, i32)> {
        let (&pg, &y) = (lay.vrow_page.get(v)?, lay.vrow_y.get(v)?);
        let h = match &lay.vrows[v] {
            VRow::Gap(h) => *h,
            _ => lines(v).iter().map(|&li| lay.lines[li].height).max().unwrap_or(0),
        };
        Some((pg, y, y + h.max(1)))
    };
    for b in &lay.boxes {
        if b.anchor == Anchor::Char || b.through {
            continue;
        }
        let (y0, y1) = (b.y - b.lead, b.outer().3);
        let mut c0 = b.room.0 / COL_WPU - left;
        let mut c1 = ((b.room.1 - 1) / COL_WPU - 1 - left).max(c0 + 1);
        // the row beside the box: in text columns those of the column it
        // stands in, between them of the one in front of it
        let in_front = |li: usize| {
            lay.line_col.get(li).copied().flatten().is_some_and(|c| {
                let x = &lay.col_blocks[c.block].x;
                let at = x.iter().rposition(|e| e.0 / COL_WPU - left <= c0).unwrap_or(0);
                c.col == at
            })
        };
        let beside = |v: usize| {
            extent(v).is_some_and(|(pg, a, z)| pg == b.page && z > y0 && a < y1) && {
                let mut cols = lines(v).iter().filter(|&&li| lay.line_col.get(li).is_some_and(|c| c.is_some())).peekable();
                cols.peek().is_none() || cols.any(|&li| in_front(li))
            }
        };
        let mut rows = vec![];
        for row in 0..doc_rows {
            if let Some(v) = row_v(e.top_row + row).filter(|&v| beside(v)) {
                rows.push((top + row, v));
            }
        }
        let (Some(&(first, first_v)), Some(&(last, last_v))) = (rows.first(), rows.last()) else { continue };
        let cut_above = (0..e.top_row).rev().find_map(row_v).is_some_and(|v| v != first_v && beside(v));
        let cut_below = (e.top_row + doc_rows..lay.drows.len()).find_map(row_v).is_some_and(|v| v != last_v && beside(v));
        let closed = !cut_below && extent(last_v).is_some_and(|x| x.2 >= y1 - 10);
        let in_col = lines(last_v).iter().any(|&li| lay.line_col.get(li).is_some_and(|c| c.is_some()));
        // text that takes more columns on the screen than on paper is not
        // covered: the side moves out of its way
        let (want0, want1) = (c0, c1);
        let mut limit = i32::MAX;
        for &(_, v) in &rows {
            for &li in lines(v) {
                let cells = &lay.lines[li].cells;
                let mut seen = cells.iter().filter(|c| c.ch != ' ' && c.ch != '\0').map(|c| c.col - left);
                let Some(a) = seen.next() else { continue };
                let z = seen.last().unwrap_or(a);
                if a < want0 && z >= c0 && z < want0 + 8 {
                    c0 = z + 1;
                } else if a > want1 - 8 {
                    limit = limit.min(a - 1);
                }
            }
        }
        // (the box keeps its width, as far as the text on its right lets it)
        c1 = (want1 + c0 - want0).min(limit);
        if c1 <= c0 {
            (c0, c1) = (want0, want1);
        }
        let put = |g: &mut crate::grid::Grid, c: i32, r: usize, ch: char| {
            if c < 0 || c as usize >= g.cols {
                return;
            }
            if g.get_mut(c as usize, r).is_some_and(|cell| cell.ch == ' ' || "┌┐└┘─│".contains(cell.ch)) {
                g.put(c as usize, r, ch, st);
            }
        };
        for r in first..=last {
            let (lc, mc, rc) = if r == first && !cut_above {
                ('┌', '─', '┐')
            } else if r == last && closed {
                ('└', '─', '┘')
            } else if r == last && !cut_below && in_col {
                // (the text beside the box ends before the box does)
                ('▼', ' ', '▼')
            } else {
                ('│', ' ', '│')
            };
            put(g, c0, r, lc);
            if mc != ' ' {
                for c in c0 + 1..c1 {
                    put(g, c, r, mc);
                }
            }
            put(g, c1, r, rc);
        }
        if !cut_above {
            let label = format!("{} {}", b.kind.label(), b.num);
            for (k, ch) in label.chars().enumerate() {
                put(g, c0 + 1 + k as i32, first, ch);
            }
        }
    }
}

/// The `[Fig Opt]`… in effect before element `idx`.
pub fn opts_before(els: &[El], idx: usize, kind: BoxKind) -> BoxOpts {
    els[..idx.min(els.len())]
        .iter()
        .rev()
        .find_map(|e| match e {
            El::Code(Code::BoxOpt(o)) if o.kind == kind => Some((**o).clone()),
            _ => None,
        })
        .unwrap_or_else(|| BoxOpts::default_for(kind))
}

/// The number of the box at `idx` counted within `els`.
pub fn number_before(els: &[El], idx: usize) -> String {
    let mut st = LayoutState::new();
    for (i, e) in els.iter().enumerate().take(idx + 1) {
        if let El::Code(c) = e {
            st.visit(i, c);
        }
    }
    st.num(idx)
}

/// Box number of the box at element `idx` (for Reveal Codes).
pub fn box_number(lay: &Layout, idx: usize) -> String {
    lay.boxes.iter().find(|b| b.el == idx).map(|b| b.num.clone()).unwrap_or_else(|| "?".into())
}

/// Element indices of boxes of a kind, with their numbers, in order.
pub fn boxes_of(doc: &Document, kind: BoxKind) -> Vec<(usize, String)> {
    let mut st = LayoutState { styles: doc.box_styles.clone(), ..LayoutState::new() };
    let mut out = vec![];
    for (i, e) in doc.els.iter().enumerate() {
        if let El::Code(c) = e {
            st.visit(i, c);
            if let Code::GBox(b) = c {
                if b.kind == kind {
                    out.push((i, st.num(i)));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{MonoMetrics, VRow};

    fn figure() -> GBox {
        let mut b = GBox::new(BoxKind::Figure);
        b.set_image("square.wpg", crate::wpg::tests_sample());
        b.caption = vec![El::Code(Code::BoxNum), El::Ch(' '), El::Ch('X')];
        b
    }

    #[test]
    fn base64() {
        for n in 0..10 {
            let d: Vec<u8> = (0..n).map(|k| (k * 37 + 5) as u8).collect();
            assert_eq!(b64_decode(&b64_encode(&d)), d);
        }
    }

    #[test]
    fn stream_roundtrip() {
        let mut d = Document::from_text("Hallo\n");
        let mut b = figure();
        b.text = vec![El::Ch('t'), El::Code(Code::HRt), El::Ch('|')];
        b.equation = "x over y | z".into();
        b.img.rot = 45;
        d.els.push(El::Code(Code::GBox(Box::new(b))));
        let mut o = BoxOpts::default_for(BoxKind::Table);
        o.gray = 30;
        d.els.push(El::Code(Code::BoxOpt(Box::new(o))));
        d.els.push(El::Code(Code::BoxNewNum(BoxKind::Text, 5)));
        d.els.push(El::Code(Code::GLine(GLine::new(true, 3600))));
        let s = crate::stream::write(&d);
        let d2 = crate::stream::read(&s).unwrap();
        assert_eq!(d.els, d2.els);
    }

    #[test]
    fn reveal_names() {
        let b = figure();
        assert_eq!(reveal(&Code::GBox(Box::new(b))).unwrap(), "[Fig Box:#;SQUARE.WPG; X]");
        assert_eq!(reveal(&Code::BoxOpt(Box::new(BoxOpts::default_for(BoxKind::Text)))).unwrap(), "[Txt Opt]");
        assert_eq!(reveal(&Code::BoxNewNum(BoxKind::Figure, 3)).unwrap(), "[New Fig Num:3]");
        assert_eq!(reveal(&Code::GLine(GLine::new(false, 7800))).unwrap(), "[HLine:Full,Baseline,6.5\",0.013\",100%]");
        assert_eq!(fmt_num(4, 3), "IV");
        assert_eq!(fmt_num(28, 2), "AB");
    }

    #[test]
    fn caption_style() {
        let o = BoxOpts::default_for(BoxKind::Figure);
        let els = expand_caption(&[El::Code(Code::BoxNum), El::Ch('!')], &o, "2");
        let d = Document { els: els.clone(), ..Default::default() };
        assert_eq!(d.plain_text(0, els.len()), "Figure 2!");
        assert_eq!(els[0], El::Code(Code::AttrOn(Attr::Bold)));
    }

    #[test]
    fn wrap_and_numbering() {
        let mut d = Document::from_text(&"word ".repeat(200));
        let mut b = figure();
        b.width = 2400;
        d.els.insert(0, El::Code(Code::GBox(Box::new(b.clone()))));
        let mut full = b.clone();
        full.hpos = HPos::Full;
        full.auto = 0;
        full.height = 1800;
        d.els.push(El::Code(Code::HRt));
        d.els.push(El::Code(Code::GBox(Box::new(full))));
        d.els.extend("after".chars().map(El::Ch));
        let l = crate::layout::layout(&d, &MonoMetrics);
        assert_eq!(l.boxes.len(), 2);
        assert_eq!(l.boxes[0].num, "1");
        assert_eq!(l.boxes[1].num, "2");
        // first lines are shortened by the right-aligned 2" box
        let first = &l.lines[0];
        assert!(first.right <= d.init.page_width - d.init.right - 2400, "{}", first.right);
        // the full-width box leaves empty rows
        assert!(l.vrows.iter().any(|v| matches!(v, VRow::Gap(_))));
        let after = l.lines.iter().rfind(|x| x.end == d.els.len() && x.end > x.start).unwrap();
        assert!(after.y >= l.boxes[1].y + l.boxes[1].h, "text below the box: {} {:?}", after.y, l.boxes[1]);
        // pages carry an image for each box
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        assert!(pages[0].images.len() >= 2);
    }

    /// One of her WPG clip-art files in a figure box, rendered like View
    /// Document: the yellow bulb shows up inside the box frame.
    #[test]
    fn her_wpg_on_page() {
        let Some(bytes) = ["/mnt/i/Claude Space/wp51/WPG/BULB.WPG", "I:\\Claude Space\\wp51\\WPG\\BULB.WPG"].iter().find_map(|p| std::fs::read(p).ok()) else { return };
        let mut d = Document::from_text("Text neben dem Bild.\n");
        let mut b = GBox::new(BoxKind::Figure);
        b.set_image("BULB.WPG", bytes);
        d.els.insert(0, El::Code(Code::GBox(Box::new(b))));
        let l = crate::layout::layout(&d, &MonoMetrics);
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        let scale = 0.1;
        let (w, h) = ((pages[0].width as f64 * scale) as usize, (pages[0].height as f64 * scale) as usize);
        let mut buf = vec![0u32; w * h];
        crate::pagerender::render_page(&pages[0], &mut buf, w, h, 0, 0, scale);
        let g = &l.boxes[0];
        let (x0, y0) = ((g.x as f64 * scale) as usize, (g.y as f64 * scale) as usize);
        let (x1, y1) = (((g.x + g.w) as f64 * scale) as usize, ((g.y + g.h) as f64 * scale) as usize);
        let mut yellow = 0;
        for y in y0..y1.min(h) {
            for x in x0..x1.min(w) {
                let p = buf[y * w + x];
                if (p >> 16) & 255 > 200 && (p >> 8) & 255 > 200 && p & 255 < 140 {
                    yellow += 1;
                }
            }
        }
        assert!(yellow > 200, "yellow pixels: {yellow}");
        // the frame (single border) is drawn
        assert!((y0..y0 + 2).any(|y| buf[y * w + (x0 + x1) / 2] & 0xFFFFFF == 0));
    }

    #[test]
    fn box_too_tall_moves_to_next_page() {
        let mut d = Document::from_text(&"Zeile\n".repeat(40));
        let mut b = GBox::new(BoxKind::User);
        b.auto = 0;
        b.width = 2400;
        b.height = 6000;
        d.els.push(El::Code(Code::GBox(Box::new(b))));
        d.els.extend("Rest".chars().map(El::Ch));
        let l = crate::layout::layout(&d, &MonoMetrics);
        assert_eq!(l.boxes[0].page, 2);
        assert_eq!(l.boxes[0].y, d.init.top + 200);
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        assert!(pages.len() >= 2);
    }

    #[test]
    fn char_box_in_line() {
        let mut d = Document::from_text("ab");
        let mut b = figure();
        b.anchor = Anchor::Char;
        b.width = 600;
        b.caption.clear();
        d.els.insert(1, El::Code(Code::GBox(Box::new(b))));
        let l = crate::layout::layout(&d, &MonoMetrics);
        assert_eq!(l.boxes.len(), 1);
        assert!(l.lines[0].height >= 600);
        let (_, xb) = l.lines[0].caret_of(2);
        let (_, xa) = l.lines[0].caret_of(1);
        assert_eq!(xb - xa, 600);
    }

    #[test]
    fn a_set_height_is_not_recomputed() {
        // a 2:1 picture
        let mut b = GBox::new(BoxKind::Figure);
        b.set_image("x.png", crate::raster::to_png(&crate::raster::Raster::new(40, 20, 0xFF336699)).unwrap());
        assert_eq!((b.width, b.height), (3900, 1950));
        // automatic width: it follows the height
        b.auto = 2;
        b.height = 1000;
        b.auto_height();
        assert_eq!((b.width, b.height), (2000, 1000));
        // both set: both stay
        b.auto = 0;
        (b.width, b.height) = (3000, 700);
        b.auto_height();
        assert_eq!((b.width, b.height), (3000, 700));
    }

}
