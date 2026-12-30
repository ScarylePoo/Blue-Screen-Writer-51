//! WordPerfect 5.1 document export: the inverse of wp5.rs, written from
//! docs/formats/wp5_document.md and the bytes of real 5.1 files.
//!
//! The file is a 16-byte header, a prefix (index blocks and packets: the
//! fonts, the printer, the summary, the document initial codes, embedded
//! WPG images) and the body: text bytes, single-byte functions,
//! fixed-length functions (0xC0–0xCF) and variable-length functions
//! (0xD0–0xFF).  No formatter bookkeeping is written (soft returns, the D4
//! group, end of indent …): 5.1 makes it again when it formats the text.
//! Where a function stores a position 5.1 has calculated (tab codes, table
//! rows), a plausible one is written.
//!
//! What a 5.1 file cannot hold is left out and counted (see `report`):
//!   written as something else — styles (as the codes they stand for;
//!     paragraph numbers and their definitions stay codes), tracked changes (redline / strikeout),
//!     characters outside the WP character sets (base letter or `?`);
//!   left out, text kept — hyperlinks, bookmarks, spreadsheet links, table
//!     formulas (the result stays);
//!   left out — border options, math definitions, the
//!     numbering method and caption position of box options, images that
//!     are not WPG (the box stays, with the file name), codes of other
//!     formats kept as `Code::Unknown`.

use crate::doc::*;
use crate::fmt::{Adv, Fmt, Spacing};
use crate::wp5::{ATTRS, FIXED, MERGE};
use crate::wpchars::{str_to_wp, unicode_to_wp};
use std::collections::BTreeMap;

/// Maximum nesting of text fields, as in the reader.
const MAX_DEPTH: u32 = 8;

/// Width of US Letter, the paper of a 5.1 document without a paper code.
const LETTER_W: i32 = 10200;

// ------------------------------------------------------------------ bytes

fn w16(o: &mut Vec<u8>, v: i32) {
    o.extend_from_slice(&(v.clamp(-32768, 65535) as u16).to_le_bytes());
}

/// Payload of a variable-length function.  Like `wp5::Grp`, offsets are
/// those of the format description: measured from the code byte, so the
/// payload starts at 4.
struct Pay(Vec<u8>);

impl Pay {
    /// A zeroed payload that ends before offset `end`.
    fn new(end: usize) -> Pay {
        Pay(vec![0; end - 4])
    }
    fn b(mut self, k: usize, v: u8) -> Pay {
        self.0[k - 4] = v;
        self
    }
    fn w(mut self, k: usize, v: i32) -> Pay {
        self.0[k - 4..k - 2].copy_from_slice(&(v.clamp(-32768, 65535) as u16).to_le_bytes());
        self
    }
    /// Bytes at `k`, cut to `max`.
    fn s(mut self, k: usize, v: &[u8], max: usize) -> Pay {
        let n = v.len().min(max);
        self.0[k - 4..k - 4 + n].copy_from_slice(&v[..n]);
        self
    }
    /// Bytes behind the fixed part.
    fn tail(mut self, v: &[u8]) -> Pay {
        self.0.extend_from_slice(v);
        self
    }
    /// The whole function: `code sub len payload len sub code`.
    fn put(self, o: &mut Vec<u8>, c: u8, sub: u8) {
        let Ok(ln) = u16::try_from(self.0.len() + 4) else { return };
        o.extend_from_slice(&[c, sub]);
        o.extend_from_slice(&ln.to_le_bytes());
        o.extend_from_slice(&self.0);
        o.extend_from_slice(&ln.to_le_bytes());
        o.extend_from_slice(&[sub, c]);
    }
}

/// Is `d` one whole, well framed 5.x function (or a single-byte code)?
/// Only then can a `Code::Unknown` be put back as it is.
fn framed(d: &[u8]) -> bool {
    match d {
        [] => false,
        [c] => matches!(c, 0x01..=0x1F | 0x80..=0xBF),
        [c @ 0xC0..=0xCF, ..] => d.len() == FIXED[(*c - 0xC0) as usize] && d.last() == Some(c),
        [c @ 0xD0..=0xFF, sub, l0, l1, ..] => {
            let ln = u16::from_le_bytes([*l0, *l1]) as usize;
            let n = d.len();
            ln >= 4 && n == ln + 4 && d[n - 1] == *c && d[n - 2] == *sub && d[n - 4..n - 2] == [*l0, *l1]
        }
        _ => false,
    }
}

// ------------------------------------------------------------------ characters

/// One character as body bytes; false when the WP character sets lack it.
fn put_char(o: &mut Vec<u8>, c: char) -> bool {
    match c {
        // the typed hyphen is the function 0xA9; ASCII '-' is the hyphen
        // character (Home,-), our `Code::HardHyphen`
        '-' => o.push(0xA9),
        ' '..='~' => o.push(c as u8),
        _ => match unicode_to_wp(c) {
            Some((set, idx)) if idx < 256 => o.extend_from_slice(&[0xC0, idx as u8, set, 0xC0]),
            _ => return false,
        },
    }
    true
}

/// What to write for a character the WP character sets lack.
fn fallback(c: char) -> String {
    match c {
        '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}' => " ".into(),
        '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}' => String::new(),
        '\u{2010}' | '\u{2012}' | '\u{2015}' | '\u{2212}' => "-".into(),
        '€' => "EUR".into(),
        _ => {
            // an accented letter: its base letter
            let f = crate::sort::fold(&c.to_string());
            if !f.is_empty() && f.chars().all(|x| x.is_ascii_alphanumeric()) {
                if c.is_uppercase() { f.to_uppercase() } else { f }
            } else {
                "?".into()
            }
        }
    }
}

/// A WP string (ASCII and `C0` codes, no NUL) for names and other strings
/// inside functions.
fn wps(s: &str) -> Vec<u8> {
    let mut o = Vec::new();
    for c in s.chars() {
        match c {
            '\n' => o.push(0x0A),
            '\u{2}' => o.push(0x02),
            '\u{a0}' => o.push(0xA0),
            '-' => o.push(b'-'),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {}
            c => {
                if !put_char(&mut o, c) {
                    o.extend(fallback(c).bytes());
                }
            }
        }
    }
    o
}

/// Spacing accent of a combining mark: what 5.1 overstrikes a letter with
/// (the reverse of the reader's `combining`).
fn spacing(c: char) -> Option<char> {
    Some(match c {
        '\u{301}' => '´',
        '\u{300}' => '`',
        '\u{302}' => '^',
        '\u{303}' => '~',
        '\u{304}' => '¯',
        '\u{306}' => '˘',
        '\u{307}' => '˙',
        '\u{308}' => '¨',
        '\u{30A}' => '˚',
        '\u{30B}' => '˝',
        '\u{30C}' => 'ˇ',
        '\u{327}' => '¸',
        '\u{328}' => '˛',
        _ => return None,
    })
}

fn is_mark(e: Option<&El>) -> Option<char> {
    match e {
        Some(El::Ch(c)) if ('\u{300}'..='\u{36F}').contains(c) => Some(*c),
        _ => None,
    }
}

fn attr_ix(a: Attr) -> u8 {
    ATTRS.iter().position(|x| *x == a).unwrap_or(12) as u8
}

fn just_code(j: Justify) -> u8 {
    match j {
        Justify::Left => 0,
        Justify::Full | Justify::FullAll => 1,
        Justify::Center => 2,
        Justify::Right => 3,
    }
}

// ------------------------------------------------------------------ format state

/// The format in effect while writing: for the "old" values and the
/// calculated positions the functions hold.
#[derive(Clone)]
struct St {
    page_w: i32,
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    spacing: u32,
    tabs: TabSet,
    /// Justification in our stream, and the one last written to the body:
    /// in a table it is part of the cell codes.
    just: Justify,
    wp_just: Justify,
    /// Tabs so far on the line.
    line_tabs: usize,
    in_table: bool,
    /// Paragraph margin adjustments, which 5.1 has not: they are part of
    /// `left` and `right`.
    adj: (i32, i32),
}

impl St {
    /// What 5.1 starts a document with.
    fn wp_default() -> St {
        St {
            page_w: LETTER_W,
            left: 1200,
            right: 1200,
            top: 1200,
            bottom: 1200,
            spacing: 100,
            tabs: TabSet::default_tabs(),
            just: Justify::Full,
            wp_just: Justify::Full,
            line_tabs: 0,
            in_table: false,
            adj: (0, 0),
        }
    }

    /// The tab stop the next tab on the line goes to (from the paper
    /// edge): the n-th stop right of the left margin.  5.1 works out the
    /// real one again when it formats the line.
    fn stop(&mut self) -> (i32, TabKind, bool) {
        let off = if self.tabs.relative { self.left } else { 0 };
        let n = self.line_tabs;
        self.line_tabs += 1;
        let mut stops: Vec<(i32, TabKind, bool)> = self.tabs.stops.iter().map(|s| (s.pos + off, s.kind, s.dot_leader)).filter(|s| s.0 > self.left).collect();
        stops.sort_by_key(|s| s.0);
        stops.get(n).copied().unwrap_or((self.left + 600 * (n as i32 + 1), TabKind::Left, false))
    }
}

/// `C1`: tab, centre, flush right, margin release.
fn c1(o: &mut Vec<u8>, flags: u8, pos: i32) {
    o.extend_from_slice(&[0xC1, flags]);
    w16(o, pos);
    w16(o, pos);
    w16(o, pos / 120);
    o.push(0xC1);
}

/// A tab: `hard` forces its kind (Home,Tab …), a soft one takes the kind
/// of its tab stop.
fn tab(o: &mut Vec<u8>, st: &mut St, hard: Option<TabKind>) {
    let (pos, kind, dot) = st.stop();
    // (a hard tab does not take the dot leader of its stop)
    let (kind, soft, dot) = match hard {
        Some(k) => (k, 0, false),
        None => (kind, 2, dot),
    };
    // as real 5.1 files have them: a right tab is an "align" code
    let f = match kind {
        TabKind::Left => 0x00,
        TabKind::Right => 0x48,
        TabKind::Center => 0xC8,
        TabKind::Decimal => 0x40,
    };
    c1(o, f | soft | if dot { 0x10 } else { 0 }, pos);
}

// ------------------------------------------------------------------ fonts

/// The 27-byte font descriptor of a prefix font record (its first 24
/// bytes are the descriptor in a font change code): the numbers of the
/// Courier in WPCorp's printer test, with our point size and weight.  A
/// real 5.1 matches it to a font of its own printer.
fn font_desc(f: &FontSpec) -> [u8; 27] {
    let mut d: [u8; 27] = [0xDB, 0x01, 0x78, 0x00, 0x14, 0x1E, 0x0C, 0x17, 0x8C, 0x0A, 0, 0, 0x00, 0x04, 0x11, 0x40, 0xC9, 0x00, 0x87, 0xCF, 0x01, 0x00, 0x01, 0x00, 0, 0, 0];
    let size = (f.size_cpt / 2).clamp(1, 0xFFFF);
    d[0..2].copy_from_slice(&((size * 475 / 600).clamp(1, 0xFFFF) as u16).to_le_bytes());
    d[2..4].copy_from_slice(&((size / 5).clamp(1, 0xFFFF) as u16).to_le_bytes());
    d[24..26].copy_from_slice(&(size as u16).to_le_bytes());
    let n = f.name.to_lowercase();
    let fixed = crate::fonts::typewriter(&f.name);
    d[26] = if n.contains("bold") { 0x80 } else { 0x40 } | if n.contains("ital") || n.contains("oblique") { 0x08 } else { 0 } | if fixed { 0 } else { 0x10 };
    d
}

/// 5.1's own descriptor hash is not documented; the record and the font
/// change code only have to agree.
fn font_hash(d: &[u8]) -> i32 {
    d.iter().fold(0u16, |h, &b| h.rotate_left(3) ^ b as u16) as i32
}

// ------------------------------------------------------------------ writer

struct Writer {
    /// Prefix font records; 0 is the document's initial font.
    fonts: Vec<FontSpec>,
    /// Embedded WPG images (prefix packet 8).
    images: Vec<std::sync::Arc<Vec<u8>>>,
    /// What could not be written: name → how often.
    lost: BTreeMap<&'static str, usize>,
    /// Footnotes, endnotes, tables and boxes so far (they are numbered).
    notes: [i32; 2],
    /// The footnote and endnote options in effect.
    note_opt: [crate::notes::NoteOpts; 2],
    /// The line spacing of the initial format, which the text of the
    /// footnotes has here but would not have in 5.1.
    note_spacing: Option<u32>,
    tables: i32,
    boxes: [i32; 5],
    /// The box options in effect, by kind.
    box_opts: [crate::gfx::BoxOpts; 5],
    /// The format a text field (header, note, box) starts with.
    base: St,
    /// The paragraph numbers as they count (for the number a code shows).
    num: crate::styles::Numberer,
}

impl Writer {
    fn lose(&mut self, what: &'static str) {
        *self.lost.entry(what).or_insert(0) += 1;
    }

    fn font(&mut self, f: &FontSpec) -> usize {
        if let Some(k) = self.fonts.iter().position(|x| x == f) {
            return k;
        }
        if self.fonts.len() >= 255 {
            return 0;
        }
        self.fonts.push(f.clone());
        self.fonts.len() - 1
    }

    /// A text field inside a function: it starts with the document's
    /// initial format and inherits nothing from the text around it.
    fn nested(&mut self, els: &[El], depth: u32) -> Vec<u8> {
        if depth >= MAX_DEPTH {
            return Vec::new();
        }
        let mut st = self.base.clone();
        self.stream(els, &mut st, depth + 1)
    }

    /// Body bytes of a stream (the document, or a text field).
    fn stream(&mut self, els: &[El], st: &mut St, depth: u32) -> Vec<u8> {
        let mut o = Vec::new();
        let mut i = 0;
        while i < els.len() {
            match &els[i] {
                El::Ch(c) => i += self.chars(*c, els, i, st, &mut o),
                El::Code(Code::TblDef { .. }) if !st.in_table => i = self.table(els, i, st, depth, &mut o),
                El::Code(c) => {
                    self.code(c, st, depth, &mut o);
                    i += 1;
                }
            }
        }
        o
    }

    /// The character at `i`; returns how many elements it took (a letter
    /// takes its combining marks along).
    fn chars(&mut self, c: char, els: &[El], i: usize, st: &mut St, o: &mut Vec<u8>) -> usize {
        let mut marks = String::new();
        while let Some(m) = is_mark(els.get(i + 1 + marks.chars().count())) {
            marks.push(m);
        }
        if !marks.is_empty() && c > ' ' {
            let n = 1 + marks.chars().count();
            // one WP character, or the letter overstruck with its accents
            if let Some((set, idx)) = str_to_wp(&format!("{c}{marks}")).filter(|x| x.1 < 256) {
                o.extend_from_slice(&[0xC0, idx as u8, set, 0xC0]);
                return n;
            }
            let mut t = Vec::new();
            if put_char(&mut t, c) {
                let before = t.len();
                for m in marks.chars().filter_map(spacing) {
                    match m {
                        '^' | '~' | '`' => t.push(m as u8),
                        m => {
                            put_char(&mut t, m);
                        }
                    }
                }
                if t.len() > before {
                    Pay::new(6).b(5, 1).tail(&t).put(o, 0xD8, 2);
                } else {
                    o.extend_from_slice(&t);
                }
                return n;
            }
        }
        match c {
            '\n' => {
                o.push(0x0A);
                st.line_tabs = 0;
            }
            '\u{c}' => o.push(0x0C),
            '\t' => tab(o, st, None),
            '\u{2}' => o.push(0x02),
            '\u{a0}' => o.push(0xA0),
            '\u{ad}' => o.push(0xAC),
            '\u{2011}' => o.push(b'-'),
            '\u{200b}' => o.push(0x93),
            c if (c as u32) < 0x20 || ('\u{7f}'..='\u{9f}').contains(&c) || ('\u{300}'..='\u{36F}').contains(&c) => {}
            c => {
                if !put_char(o, c) {
                    let f = fallback(c);
                    if f == "?" {
                        self.lose("characters (written as ?)");
                    }
                    o.extend(f.bytes().map(|b| if b == b'-' { 0xA9 } else { b }));
                }
            }
        }
        1
    }

    fn code(&mut self, c: &Code, st: &mut St, depth: u32, o: &mut Vec<u8>) {
        let pair = |o: &mut Vec<u8>, c: u8, sub: u8, old: u8, new: u8| Pay::new(6).b(4, old).b(5, new).put(o, c, sub);
        match c {
            Code::HRt => {
                o.push(0x0A);
                st.line_tabs = 0;
            }
            Code::HPg => {
                o.push(0x0C);
                st.line_tabs = 0;
            }
            Code::Tab => tab(o, st, None),
            Code::Indent | Code::DblIndent => {
                let pos = st.stop().0;
                o.extend_from_slice(&[0xC2, matches!(c, Code::DblIndent) as u8]);
                w16(o, pos - st.left);
                w16(o, pos);
                w16(o, pos);
                w16(o, pos / 120);
                o.push(0xC2);
            }
            Code::MarRel => c1(o, 0x80, (st.left - 600).max(0)),
            Code::Center => c1(o, 0xE0, (st.left + st.page_w - st.right) / 2),
            Code::CenterDot => c1(o, 0xF0, (st.left + st.page_w - st.right) / 2),
            Code::FlushRight => c1(o, 0x60, st.page_w - st.right),
            Code::FlushRightDot => c1(o, 0x70, st.page_w - st.right),
            Code::HardSpace => o.push(0xA0),
            Code::HardHyphen => o.push(b'-'),
            Code::SoftHyphen => o.push(0xAC),
            // 5.1 has no hidden text: it goes out as ordinary text
            Code::AttrOn(Attr::Hidden) => self.lose("hidden text"),
            Code::AttrOff(Attr::Hidden) => {}
            Code::AttrOn(a) => o.extend_from_slice(&[0xC3, attr_ix(*a), 0xC3]),
            Code::AttrOff(a) => o.extend_from_slice(&[0xC4, attr_ix(*a), 0xC4]),
            // tracked changes: 5.1 marks them with redline and strikeout
            Code::RevOn { del, .. } => {
                self.lose("tracked changes (written as redline and strikeout)");
                o.extend_from_slice(&[0xC3, if *del { 13 } else { 10 }, 0xC3]);
            }
            Code::RevOff { del } => o.extend_from_slice(&[0xC4, if *del { 13 } else { 10 }, 0xC4]),
            Code::Font(f) => {
                let k = self.font(f);
                let d = font_desc(f);
                Pay::new(35).s(5, &d, 24).b(29, k as u8).w(30, font_hash(&d[..24])).w(32, (f.size_cpt / 2) as i32).b(34, d[26]).put(o, 0xD1, 1);
            }
            Code::LRMargin { left, right } => {
                let (left, right) = ((*left + st.adj.0).max(0), (*right + st.adj.1).max(0));
                Pay::new(12).w(4, st.left).w(6, st.right).w(8, left).w(10, right).put(o, 0xD0, 1);
                (st.left, st.right) = (left, right);
            }
            Code::TBMargin { top, bottom } => {
                Pay::new(12).w(4, st.top).w(6, st.bottom).w(8, *top).w(10, *bottom).put(o, 0xD0, 5);
                (st.top, st.bottom) = (*top, *bottom);
            }
            Code::LineSpacing(h) => {
                // whole lines in the high byte, 256ths in the low byte
                let v = |h: u32| ((h / 100).min(255) << 8 | ((h % 100) * 256 + 50) / 100) as i32;
                Pay::new(8).w(4, v(st.spacing)).w(6, v(*h)).put(o, 0xD0, 2);
                st.spacing = *h;
            }
            Code::Just(j) => {
                st.just = *j;
                if *j == Justify::FullAll {
                    self.lose("Full, All Lines justification (written as Full)");
                }
                if !st.in_table && *j != st.wp_just {
                    pair(o, 0xD0, 6, just_code(st.wp_just), just_code(*j));
                    st.wp_just = *j;
                }
            }
            Code::TabSet(t) => {
                // 40 positions (unused 0xFFFF), a nibble of type for each,
                // and for relative tabs the left margin they are measured
                // from, which is added to every position (more than the
                // margin where a stop would otherwise be negative)
                let rel = if t.relative { t.stops.iter().map(|s| -s.pos).fold(st.left, i32::max) } else { 0 };
                let mut p = Pay::new(208);
                let stops: Vec<&TabStop> = t.stops.iter().filter(|s| (0..0xFFFF).contains(&(s.pos + rel))).take(40).collect();
                for k in 0..40 {
                    p = p.w(104 + 2 * k, stops.get(k).map_or(0xFFFF, |s| s.pos + rel));
                }
                for (k, s) in stops.iter().enumerate() {
                    let ty = match s.kind {
                        TabKind::Left => 0,
                        TabKind::Center => 1,
                        TabKind::Right => 2,
                        TabKind::Decimal => 3,
                    } | if s.dot_leader { 4 } else { 0 };
                    p.0[180 + k / 2] |= if k % 2 == 0 { ty << 4 } else { ty };
                }
                p.w(204, if st.tabs.relative { st.left } else { 0xFFFF }).w(206, if t.relative { rel } else { 0xFFFF }).put(o, 0xD0, 4);
                st.tabs = t.clone();
            }
            Code::CenterPage => o.push(0x86),
            Code::Comment(s) => {
                // an empty comment is only a placeholder of ours
                if !s.is_empty() {
                    // (its attributes and tabs as in the text)
                    let rich = s.chars().any(|c| c == '\t' || crate::comments::attr_mark(c).is_some());
                    let text = if rich { self.nested(&crate::comments::rich_els(s), depth) } else { wps(s) };
                    Pay::new(7).w(4, 10).b(6, s.lines().count().clamp(1, 255) as u8).tail(&text).put(o, 0xD9, 2);
                }
            }
            Code::DateCode(f) => {
                // (5.1 has no character for the seconds of 6.2)
                let g = crate::datefmt51::with_seconds(f, "\u{1}");
                if g.contains('\u{1}') {
                    self.lose("the seconds of a date code");
                }
                Pay::new(68).s(4, &wps(&g.replace(":\u{1}", "").replace('\u{1}', "")), 63).put(o, 0xD8, 0)
            }
            Code::Hyphenation(on) => o.push(if *on { 0x9F } else { 0x9E }),
            Code::WidowOrphan(on) => o.push(if *on { 0x8A } else { 0x8B }),
            Code::PageNumber(n) => Pay::new(10).w(6, (*n).min(0x7FFF) as i32).put(o, 0xD3, 4),
            Code::PageNumberPos(p) => Pay::new(10).b(7, *p).put(o, 0xD0, 8),
            Code::Suppress(b) => {
                if *b & 0xC0 != 0 {
                    self.lose("Suppress for watermarks");
                }
                if *b & 0x3F != 0 {
                    pair(o, 0xD0, 7, 0, *b & 0x3F)
                }
            }
            Code::Note { kind, els } => {
                // the text starts with the place of the number and no
                // more: its style comes from the note options (a note
                // that holds its own [Note Num] has it where it stands)
                let k = (*kind == NoteKind::End) as usize;
                self.notes[k] += 1;
                let mut t = if crate::notes::own_number(els) { vec![] } else { vec![0x8D] };
                // (5.1 spaces a note by its options, not by the initial codes)
                match self.note_spacing {
                    Some(n) if *kind == NoteKind::Foot && self.note_opt[k].within == 100 && !els.iter().take_while(|e| !e.is_char()).any(|e| matches!(e, El::Code(Code::LineSpacing(_)))) => {
                        let own: Vec<El> = std::iter::once(El::Code(Code::LineSpacing(n))).chain(els.iter().cloned()).collect();
                        t.extend(self.nested(&own, depth));
                    }
                    _ => t.extend(self.nested(els, depth)),
                }
                // numbered with letters or characters: 0x80 + how many,
                // and the character in place of the number
                let label = self.note_opt[k].label(self.notes[k] as u32);
                let (fl, num) = match (self.note_opt[k].method, label.chars().next().and_then(unicode_to_wp)) {
                    (1 | 2, Some((set, idx))) => (0x80 | label.chars().count().min(15) as u8, (set as i32) << 8 | idx as i32 & 0xFF),
                    _ => (0, self.notes[k]),
                };
                match kind {
                    // flags, number, no further pages, then the formatter's work area
                    NoteKind::Foot => Pay::new(19).b(4, fl).w(5, num).w(8, 0xFFFF).tail(&t).put(o, 0xD6, 0),
                    NoteKind::End => Pay::new(11).b(4, fl).w(5, num).tail(&t).put(o, 0xD6, 1),
                }
            }
            Code::HeadFoot { which, .. } if *which >= HF_WATERMARK => self.lose("watermarks"),
            Code::HeadFoot { which, occ, els } => {
                let (n, t) = match occ {
                    Occurrence::Discontinue => (0, Vec::new()),
                    Occurrence::Every => (1, self.nested(els, depth)),
                    Occurrence::Odd => (2, self.nested(els, depth)),
                    Occurrence::Even => (4, self.nested(els, depth)),
                };
                Pay::new(22).b(11, n).w(12, if n == 0 { 0 } else { 200 * lines(els) }).tail(&t).put(o, 0xD5, (*which).min(3));
            }
            Code::ColDef { kind, cols } => {
                let n = cols.len().min(24);
                let k = match kind {
                    ColKind::Newspaper => 0,
                    // (5.1 has no balanced columns: plain newspaper columns)
                    ColKind::Balanced => {
                        self.lose("balanced newspaper columns (written as newspaper columns)");
                        0
                    }
                    ColKind::Parallel => 0x40,
                    ColKind::ParallelProtect => 0xC0,
                };
                let mut p = Pay::new(198).b(101, n as u8 | k);
                for (j, (l, r)) in cols.iter().take(n).enumerate() {
                    p = p.w(102 + 4 * j, *l).w(104 + 4 * j, *r);
                }
                p.put(o, 0xD2, 1);
            }
            Code::ColOn => o.push(0x87),
            Code::ColOff => o.push(0x88),
            Code::Merge(name) => match MERGE.iter().position(|m| m == name) {
                // {END RECORD} carries a field count
                Some(k) => Pay::new(if name == "END RECORD" { 6 } else { 4 }).put(o, 0xDE, 0x20 + k as u8),
                None => self.lose("merge commands 5.1 does not have"),
            },
            Code::Math(on) => o.push(if *on { 0xA7 } else { 0xA8 }),
            Code::MathOp(op) => match op {
                '+' => o.push(0xA1),
                't' => o.push(0xA2),
                '=' => o.push(0xA3),
                'T' => o.push(0xA4),
                '*' => o.push(0xA5),
                '!' => o.push(0xA6),
                'N' => o.push(0xB1),
                _ => {}
            },
            Code::Outline(true) => Pay::new(20).put(o, 0xD9, 4),
            Code::Outline(false) => o.push(0xB2),
            Code::BoxNum => o.push(0x8E),
            // 5.1 keeps the number of the box before (level 1 in bits 5–15)
            Code::BoxNewNum(kind, n) => Pay::new(8).w(6, (((*n).clamp(1, 2047) - 1) << 5) as i32).put(o, 0xD3, 0x0C + kind.idx() as u8),
            Code::GLine(l) => {
                let (w, h) = if l.vertical { (l.width, l.length) } else { (l.length, l.width) };
                if l.pen != crate::linefill::Pen::default() || l.space != 0 || l.space2.is_some() {
                    self.lose("line styles, colours and spacing of graphics lines (written as plain lines)");
                }
                Pay::new(121).b(6, l.valign << 2).b(7, l.halign).w(8, w).w(10, h).w(12, l.x).w(14, l.y).b(36, l.gray).w(44, 100).w(46, 100).put(o, 0xDA, if l.vertical { 6 } else { 5 });
            }
            Code::GBox(b) => self.gbox(b, st, depth, o),
            // (5.1 has no reference to these numbers: the number as it stands)
            Code::Mark(Mark::Ref { kind: 9..=11, text, .. }) => {
                self.lose("cross-references to secondary page, chapter and volume numbers (written as text)");
                o.extend(wps(text));
            }
            // the full form of a table of authorities: a text with codes
            Code::Mark(Mark::ToA { section, short, full }) => {
                let mut t = wps(short);
                t.push(0);
                t.extend(self.nested(&crate::marktext::full_els(full), depth));
                Pay::new(6).b(4, if *section == 0 { 0x20 } else { (*section - 1).min(15) }).tail(&t).put(o, 0xD7, 4);
            }
            Code::Mark(m) => {
                // (`mark` writes the nearest style 5.1 has for such a level)
                if matches!(m, Mark::DefToc { levels, wrap_last: true, styles } if *levels > 1 && styles[(*levels).min(5) as usize - 1] > 2) {
                    self.lose("flush right page numbers of a wrapped last level (written behind the text, in parentheses)");
                }
                mark(m, o)
            }
            Code::Fmt(f) => self.fmt(f, st, o),
            Code::Unknown { name, data } => {
                if name == crate::notes::NUM_NAME {
                    o.push(0x8D);
                } else if framed(data) {
                    o.extend_from_slice(data);
                } else if let (Some(l), true) = (name.strip_prefix("Lang:"), data.is_empty()) {
                    self.fmt(&Fmt::Lang(l.into()), st, o);
                } else if crate::wtools::proof_code(name).is_some() {
                    // (Writing Tools, Disable Speller/Grammar: only this program checks by it)
                } else if !name.starts_with('\u{0}') {
                    self.lose("codes of other file formats");
                }
            }
            // styles and paragraph numbers were replaced by what they stand
            // for (`styles::flat_document`); these are leftovers in text fields
            Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_) => self.lose("styles (written as their codes)"),
            // a paragraph number (D8/1): the level (0x80: fixed; without
            // it the level its tab position gives), the last number of
            // every level less one, and the number as it shows
            Code::ParNum(l) => {
                let level = l.unwrap_or((st.line_tabs as u8).saturating_add(1)).clamp(1, 8);
                let text = self.num.next(level);
                let auto = l.is_none() || st.line_tabs + 1 == level as usize;
                let mut p = Pay::new(21).b(4, (level - 1) | if auto { 0 } else { 0x80 });
                for (k, n) in self.num.counters().iter().enumerate() {
                    p = p.w(5 + 2 * k, n.saturating_sub(1).min(0xFFFE) as i32);
                }
                p.tail(&wps(&text)).put(o, 0xD8, 1);
            }
            // a paragraph number definition (D2/2): the eight levels as
            // what stands before the number, how it is written, what
            // behind it (a bullet: 0, its character, its character set);
            // the number before the first one of each level (0xFFFF: the
            // numbers go on); the levels attached to the one before
            Code::ParNumDef(d) => {
                self.num.set_def(d);
                // (the values before the change: the outline of 5.1)
                let mut p = Pay::new(140).s(4, b" I. A. 1. a.(1)(a) i) a)", 24);
                let (fields, attach) = def_fields(d);
                for (k, l) in d.levels.iter().enumerate().take(8) {
                    p = p.s(44 + 3 * k, &fields[k], 3).w(68 + 2 * k, if l.start == crate::styles::GO_ON { 0xFFFF } else { (l.start.max(1) - 1).min(0xFFFE) as i32 });
                }
                p.b(104, attach).b(105, !d.enter_inserts as u8).put(o, 0xD2, 2);
            }
            Code::MathDef(_) => self.lose("math definitions"),
            Code::BoxOpt(b) => {
                self.box_opts[b.kind.idx()] = (**b).clone();
                // the new values at +66: flags (numbers, as 5.1 has them
                // by default), shading, the four borders in one word,
                // spacing, and the caption number style with its
                // attribute codes.  Numbering method and caption
                // position are not written.
                let mut cap = Vec::new();
                let mut rest = b.cap_style.as_str();
                while let Some(ch) = rest.chars().next() {
                    let tok = rest.strip_prefix('[').and_then(|t| t.split_once(']')).and_then(|(m, r)| Some((Attr::from_mnemonic(m)?, m, r)));
                    match tok {
                        Some((a, m, r)) => {
                            let on = if m.chars().any(|x| x.is_ascii_uppercase()) { 0xC3 } else { 0xC4 };
                            cap.extend_from_slice(&[on, attr_ix(a), on]);
                            rest = r;
                        }
                        None => {
                            cap.extend(wps(&ch.to_string()));
                            rest = &rest[ch.len_utf8()..];
                        }
                    }
                }
                let bw = b.border.iter().fold(0i32, |w, x| w << 4 | (*x as i32 & 15));
                let mut p = Pay::new(128).b(66, 1).b(67, b.gray).w(68, bw).w(70, b.min_offset).s(88, &cap, 19);
                for k in 0..4 {
                    p = p.w(72 + 2 * k, b.outside[k]).w(80 + 2 * k, b.inside[k]);
                }
                p.put(o, 0xD2, 5 + b.kind.idx() as u8);
            }
            Code::Formula(_) => self.lose("table formulas (the result is kept)"),
            Code::FltCell(_) => self.lose("floating cell formulas (the result is kept)"),
            Code::TblName { .. } => self.lose("names of table cells"),
            Code::NumType { .. } => self.lose("number types of table cells (the numbers stay as shown)"),
            Code::CellOpt(_) => self.lose("locked and ignored table cells, vertical alignment in cells"),
            Code::NumVal { .. } => {}
            // (inside a table they are written with the table, see `table`)
            Code::TblX(_) => {}
            Code::FltCellEnd => {}
            Code::SsLink { .. } => self.lose("spreadsheet links (the text is kept)"),
            Code::Link(_) => self.lose("hyperlinks (the text is kept)"),
            Code::Bookmark(_) => self.lose("bookmarks"),
            Code::SsLinkEnd | Code::LinkEnd => {}
            // table codes outside a table
            Code::TblDef { .. } | Code::Row | Code::Cell | Code::Join { .. } | Code::TblOpt(_) | Code::CellFmt(_) | Code::TblOff => {}
        }
    }

    /// The Shift-F8 Format codes of fmt.rs.
    fn fmt(&mut self, f: &Fmt, st: &mut St, o: &mut Vec<u8>) {
        let pair = |o: &mut Vec<u8>, c: u8, sub: u8, new: u8| Pay::new(6).b(5, new).put(o, c, sub);
        // a WP character word: set in the high byte
        let chw = |c: char| unicode_to_wp(c).map_or(c as i32 & 0x7F, |(set, idx)| (set as i32) << 8 | idx as i32 & 0xFF);
        // (5.1: 0 is Normal, 100 is Optimal, measured)
        let pct = |s: Spacing| match s {
            Spacing::Percent(p) => p as i32,
            Spacing::Optimal => 100,
            Spacing::Normal => 0,
        };
        match f {
            Fmt::HZone { left, right } => {
                let z = |p: u8| (p as u32 * 256 / 100).min(255) as u8;
                Pay::new(8).b(6, z(*left)).b(7, z(*right)).put(o, 0xD0, 3);
            }
            Fmt::CancelHyph => o.push(0x9A),
            Fmt::LnHeight(h) => Pay::new(8).w(6, h.unwrap_or(0)).put(o, 0xD0, 0),
            Fmt::LnNum(None) => Pay::new(14).put(o, 0xD3, 5),
            Fmt::LnNum(Some(l)) => {
                let fl = 0x80 | l.every.clamp(1, 31) as u8 | if l.restart { 0x20 } else { 0 } | if l.count_blank { 0 } else { 0x40 };
                Pay::new(14).b(9, fl).w(10, l.pos).w(12, l.start as i32).put(o, 0xD3, 5);
            }
            Fmt::JustLim { compress, expand } => Pay::new(12).w(8, *compress as i32).w(10, *expand as i32).put(o, 0xD3, 0x0B),
            Fmt::Force { odd } => Pay::new(7).b(6, *odd as u8).put(o, 0xD3, 7),
            Fmt::PgNumRoman(n) => Pay::new(10).w(6, 0x8000 | (*n).min(0x7FFF) as i32).b(9, 1).put(o, 0xD3, 4),
            Fmt::PgNumStyle(s) => Pay::new(64).s(34, &wps(s), 29).put(o, 0xD3, 0x12),
            Fmt::InsertPgNum(s) => Pay::new(4).tail(&wps(s)).tail(&[0]).put(o, 0xD8, 3),
            Fmt::Paper(p) => {
                paper(p, o);
                st.page_w = p.w;
            }
            Fmt::BlockPro(on) => o.extend_from_slice(&[0xC5, !*on as u8, 0, 0, 0xC5]),
            Fmt::CndlEop(n) => Pay::new(5).b(4, (*n).min(255) as u8).put(o, 0xD9, 1),
            Fmt::Adv(a, v) => {
                // flags: 1 = to a position, 2 = across; relative ones are signed
                let (fl, v) = match a {
                    Adv::Up => (0, -*v),
                    Adv::Down => (0, *v),
                    Adv::ToLine => (1, *v),
                    Adv::Left => (2, -*v),
                    Adv::Right => (2, *v),
                    Adv::ToPos => (3, *v),
                };
                Pay::new(9).b(4, fl).w(7, v).put(o, 0xD3, 6);
            }
            Fmt::DecAlign { dec, thou } => Pay::new(12).w(4, chw('.')).w(6, chw(',')).w(8, chw(*dec)).w(10, chw(*thou)).put(o, 0xD3, 0),
            Fmt::Lang(l) => {
                let b: Vec<u8> = l.bytes().filter(u8::is_ascii_alphabetic).map(|b| b.to_ascii_uppercase()).take(2).collect();
                if b.len() == 2 {
                    Pay::new(8).s(4, b"US", 2).s(6, &b, 2).put(o, 0xD3, 0x11);
                }
            }
            Fmt::Ovrstk(s) => {
                // the characters, and the attribute codes as in text
                let mut t = vec![];
                for i in crate::ovrstk::items(s) {
                    match i {
                        crate::ovrstk::Item::Ch(c) => t.extend(wps(&spacing(c).unwrap_or(c).to_string())),
                        crate::ovrstk::Item::On(Attr::Hidden) | crate::ovrstk::Item::Off(Attr::Hidden) => {}
                        crate::ovrstk::Item::On(a) => t.extend_from_slice(&[0xC3, attr_ix(a), 0xC3]),
                        crate::ovrstk::Item::Off(a) => t.extend_from_slice(&[0xC4, attr_ix(a), 0xC4]),
                    }
                }
                Pay::new(6).b(5, 1).tail(&t).put(o, 0xD8, 2)
            }
            Fmt::NumForm { .. } => self.lose("number forms (lining, old style, proportional and tabular figures)"),
            Fmt::Kern(on) => pair(o, 0xD9, 3, *on as u8),
            Fmt::PtrCmnd(s) => {
                let (file, s) = match s.strip_prefix("File=") {
                    Some(f) => (1, f),
                    None => (0, s.as_str()),
                };
                if file == 1 {
                    Pay::new(5).b(4, 1).tail(&wps(s)).tail(&[0]).put(o, 0xD9, 0);
                } else {
                    // the bytes themselves: `<27>` is one control character
                    let mut v = Vec::new();
                    let mut rest = s;
                    while let Some(c) = rest.chars().next() {
                        let num = rest.strip_prefix('<').and_then(|t| t.split_once('>')).and_then(|(n, r)| Some((n.parse::<u8>().ok()?, r)));
                        match num {
                            Some((n, r)) => {
                                v.push(n);
                                rest = r;
                            }
                            None => {
                                v.push(if c.is_ascii() { c as u8 } else { b'?' });
                                rest = &rest[c.len_utf8()..];
                            }
                        }
                    }
                    Pay::new(5).tail(&v).put(o, 0xD9, 0);
                }
            }
            Fmt::WrdLtr { word, letter } => Pay::new(12).w(8, pct(*letter)).w(10, pct(*word)).put(o, 0xD3, 0x0A),
            Fmt::Bline(on) => pair(o, 0xD3, 8, *on as u8),
            Fmt::LeadingAdj { primary, secondary } => Pay::new(12).w(8, *primary).w(10, *secondary).put(o, 0xD9, 5),
            Fmt::Undrln { spaces, tabs } => pair(o, 0xD3, 1, *spaces as u8 | (*tabs as u8) << 1),
            Fmt::BrdrOpt(_) => self.lose("border options"),
            Fmt::ParaBorder(_) | Fmt::PageBorder(_) => self.lose("paragraph and page borders"),
            Fmt::ColBorder(_) => self.lose("column borders"),
            Fmt::HardTab(k) => tab(o, st, Some(*k)),
            Fmt::DecTab => tab(o, st, Some(TabKind::Decimal)),
            Fmt::ISRt => o.push(0x93),
            // paragraph margins: 5.1 has the left and right margin only
            Fmt::ParaLeft(v) | Fmt::ParaRight(v) => {
                let (l, r) = if matches!(f, Fmt::ParaLeft(_)) { ((st.left - st.adj.0 + v).max(0), st.right) } else { (st.left, (st.right - st.adj.1 + v).max(0)) };
                if matches!(f, Fmt::ParaLeft(_)) { st.adj.0 = *v } else { st.adj.1 = *v }
                Pay::new(12).w(4, st.left).w(6, st.right).w(8, l).w(10, r).put(o, 0xD0, 1);
                (st.left, st.right) = (l, r);
                self.lose("paragraph margin adjustments (written as left and right margins)");
            }
            Fmt::FirstIndent(_) => self.lose("first line indent"),
            Fmt::ParaSpacing(_) => self.lose("paragraph spacing"),
            Fmt::EndCenter => self.lose("end of centering/alignment"),
            Fmt::DotLeader { .. } => self.lose("dot leader character"),
            Fmt::DropCap { .. } | Fmt::DropCapOpt(_) => self.lose("drop cap"),
            Fmt::Subdivide(_) => self.lose("subdivided pages"),
            Fmt::Delay(..) => self.lose("delayed codes"),
            Fmt::Duplex(_) => self.lose("double-sided printing"),
            Fmt::Binding(_) => self.lose("binding width"),
            // print colour: the colour before (not kept: black), then
            // red, green and blue as bytes
            Fmt::Color(r, g, b) => {
                let c = crate::pcolor::rgb(*r, *g, *b);
                Pay::new(10).b(7, (c >> 16) as u8).b(8, (c >> 8) as u8).b(9, c as u8).put(o, 0xD1, 0);
            }
            // 5.1 keeps the number of the note before
            Fmt::NoteNum { end, n } => {
                let k = *end as usize;
                Pay::new(8).w(4, self.notes[k]).w(6, (*n).clamp(1, 0x7FFF) as i32 - 1).put(o, 0xD3, 2 + k as u8);
                self.notes[k] = (*n).clamp(1, 0x7FFF) as i32 - 1;
            }
            Fmt::NoteOpt(n) => {
                let k = n.end as usize;
                let mut p = Pay::new(160);
                for (base, x) in [(4, self.note_opt[k].clone()), (82, (**n).clone())] {
                    let sp = ((x.within / 100).min(255) << 8 | ((x.within % 100) * 256 + 50) / 100) as i32;
                    let fl = [0, 2, 1][x.method.min(2) as usize] | if x.per_page { 4 } else { 0 } | if x.continued { 8 } else { 0 } | if !x.end && x.bottom { 0x10 } else { 0 } | if x.end { 0 } else { x.line.min(2) << 5 };
                    p = p.w(base, sp).w(base + 2, x.between).w(base + 4, x.keep).b(base + 6, fl);
                    if x.method == 2 {
                        let cs: Vec<(u8, u16)> = x.chars.chars().filter_map(unicode_to_wp).take(5).collect();
                        p = p.b(base + 7, cs.len() as u8);
                        for (j, (set, idx)) in cs.iter().enumerate() {
                            p = p.w(base + 8 + 2 * j, (*set as i32) << 8 | *idx as i32 & 0xFF);
                        }
                    }
                    // the styles for the number: text and attribute
                    // codes around the place of the number (19 bytes
                    // and a NUL; what is longer is cut at a code)
                    for (at, style) in [(base + 18, &x.text_style), (base + 38, &x.note_style)] {
                        let mut v: Vec<u8> = Vec::new();
                        // (the valueless codes of the Shift-F8 menus have no place in these bytes)
                        for (j, part) in crate::stylecodes::strip(style).split("[Note Num]").enumerate() {
                            if j > 0 {
                                v.push(0x8D);
                            }
                            for e in crate::ui::prompt_to_els(part) {
                                let mut one = Vec::new();
                                match e {
                                    El::Ch(c) => {
                                        put_char(&mut one, c);
                                    }
                                    El::Code(Code::AttrOn(a)) => one.extend_from_slice(&[0xC3, attr_ix(a), 0xC3]),
                                    El::Code(Code::AttrOff(a)) => one.extend_from_slice(&[0xC4, attr_ix(a), 0xC4]),
                                    El::Code(Code::HardSpace) => one.push(0xA0),
                                    // (5.1's own style has five spaces where ours has a tab)
                                    El::Code(Code::Tab) => one.extend_from_slice(b"     "),
                                    _ => {}
                                }
                                if v.len() + one.len() <= 19 {
                                    v.extend(one);
                                }
                            }
                        }
                        p = p.s(at, &v, 19);
                    }
                }
                p.put(o, 0xD2, 3 + k as u8);
                self.note_opt[k] = (**n).clone();
            }
            Fmt::EndPlace => Pay::new(19).b(6, 1).put(o, 0xD7, 5),
            // the page number shown in the text is the ^B of 5.1
            Fmt::PgNum { which: 0, op: crate::fmt::NumOp::Disp } => Pay::new(4).tail(&[2, 0]).put(o, 0xD8, 3),
            Fmt::PgNum { which: 0, .. } => self.lose("page numbering in letters or capital roman numerals, increase and decrease of the page number"),
            Fmt::PgNum { .. } => self.lose("secondary page, chapter and volume numbers"),
            Fmt::CenterPages(_) => self.lose("Center Pages (every page; Center Page of one page is kept)"),
            Fmt::HfSep { .. } => self.lose("distance between header or footer and text"),
            Fmt::BarCode(_) => self.lose("POSTNET bar codes"),
            // (written as their text before: counters::flatten in `report`)
            Fmt::Counter { .. } | Fmt::FileName { .. } => {}
            Fmt::Nop => {}
        }
    }

    /// A graphics box `DA 0–4`: 117 bytes of settings, the caption, then
    /// the contents (text, or an equation in a `DF` function).
    fn gbox(&mut self, b: &crate::gfx::GBox, st: &St, depth: u32, o: &mut Vec<u8>) {
        use crate::gfx::*;
        let k = b.kind.idx();
        self.boxes[k] += 1;
        if b.x.hcol && matches!(b.hpos, HPos::Set(_)) {
            self.lose("boxes at a set position in a text column (written as a position on the page)");
        }
        // (a box of 5.1 has the text on its left; one of another format there
        // or on the larger side, `wp5::gbox`)
        use crate::gbox::Flow;
        if b.wrap && (b.x.contour || b.x.flow != Flow::Left && (b.x.out || b.x.flow != Flow::Larger)) {
            self.lose("text flow around a box on one side, both sides, neither, along the contour (written as wrap on)");
        }
        // what 6.x adds to a box is not in a 5.1 file
        if !b.x.is_plain() || b.img.bright != 0 || b.img.contrast != 0 || b.img.fill != 0 {
            if b.x.fixed {
                self.lose("boxes at a fixed page position (written as page boxes at a set position)");
            }
            if b.x.deco.is_some() || !b.x.style.is_empty() {
                self.lose("box styles and borders, fills, shadows and round corners of single boxes (the box options of the kind count)");
            }
            if b.x.cap.is_some() || b.x.counter != 0 || b.x.ch != 0 || b.x.cv != 0 || b.x.stretch || b.x.hoff != 0 || b.x.voff != 0 {
                self.lose("caption options, content options and position offsets of boxes");
            }
            if b.img.bright != 0 || b.img.contrast != 0 || b.img.fill != 0 {
                self.lose("brightness, contrast and fill of pictures");
            }
        }
        let skip = if b.anchor == Anchor::Page { b.x.skip.min(255) } else { 0 };
        let pos = match (b.anchor, b.vpos) {
            (Anchor::Para, _) => 0,
            (Anchor::Char, _) => 2,
            (Anchor::Page, VPos::Full) => 1,
            (Anchor::Page, VPos::Top) => 1 | 1 << 2,
            (Anchor::Page, VPos::Center) => 1 | 2 << 2,
            (Anchor::Page, VPos::Bottom) => 1 | 3 << 2,
            (Anchor::Page, _) => 1 | 4 << 2,
        } | if skip > 0 { 0x40 } else { 0 };
        let al = match b.hpos {
            HPos::Left => 0,
            HPos::Right => 1,
            HPos::Center => 2,
            HPos::Full => 3,
            HPos::Set(_) => 2 << 2,
        } | if b.wrap { 0 } else { 0x80 }
            | if b.x.hcol && !matches!(b.hpos, HPos::Set(_)) { 1 << 2 } else { 0 }
            | if b.auto & 1 != 0 { 0x20 } else { 0 }
            | if b.auto & 2 != 0 { 0x10 } else { 0 };
        let cap = if b.caption.is_empty() { Vec::new() } else { self.nested(&b.caption, depth) };
        let wpg = b.data.as_ref().filter(|d| d.starts_with(b"\xFFWPC") && d.get(9) == Some(&0x16));
        let (ty, image, body) = match b.contents {
            Contents::Text => (0x10, 0, self.nested(&b.text, depth)),
            Contents::Equation => {
                // the source text only: 5.1 compiles it when the equation is edited
                let t = wps(&b.equation);
                let mut df = Vec::new();
                Pay::new(12).w(10, t.len() as i32).tail(&t).put(&mut df, 0xDF, 0);
                (0x08, 0, df)
            }
            Contents::Image => match wpg {
                Some(d) if self.images.len() < 1000 => {
                    self.images.push(d.clone());
                    (0x80, self.images.len() - 1, Vec::new())
                }
                // not a WPG graphic: the box stays, with the file name
                _ => {
                    self.lose("images that are not WPG graphics (the box is kept)");
                    (if b.file.is_empty() { 0 } else { 2 }, 0, Vec::new())
                }
            },
            Contents::Empty => (0, 0, Vec::new()),
        };
        let (x, y) = (if let HPos::Set(x) = b.hpos { x } else { 0 }, match b.vpos {
            // (5.1 counts to the space around the border)
            VPos::Set(y) if b.anchor == Anchor::Para && y > 0 && !b.x.out => {
                let b = GBox { x: crate::gbox::BoxX { out: true, ..Default::default() }, ..b.clone() };
                if let VPos::Set(y) = b.vpos_for(&self.box_opts[k], y) { y } else { 0 }
            }
            VPos::Set(y) => y,
            _ => 0,
        });
        // where the box stands, from the left paper edge (5.1 works it out again)
        let room = st.page_w - st.left - st.right;
        let edge = match b.hpos {
            HPos::Left | HPos::Full => st.left,
            HPos::Right => st.left + room - b.width,
            HPos::Center => st.left + (room - b.width) / 2,
            HPos::Set(x) => x,
        };
        let rot = b.img.rot.rem_euclid(360) | if b.img.invert { 0x4000 } else { 0 } | if b.img.mirror { 0x8000 } else { 0 };
        // (the place of the frame, the size of the contents and the page:
        // 5.1 works them out again.  Only a box of 5.1 has them, `wp5::gbox`
        // knows it by them; the others have a mark of this program)
        let mut p = Pay::new(121);
        if b.x.out {
            p = p
                .w(14, if y > 0 && b.anchor == Anchor::Page { y } else { st.top }.max(1))
                .b(36, b.x.cols.0.max(1) - 1)
                .b(37, b.x.cols.1.max(1) - 1)
                .w(38, b.width.max(1))
                .w(40, b.height.max(1))
                .w(103, 1 + skip as i32);
        } else {
            let down = if let (Anchor::Para, VPos::Set(y)) = (b.anchor, b.vpos) { y } else { 0 };
            p = p.s(74, b"BSW", 3).b(77, (b.x.flow == Flow::Left) as u8).w(78, down);
        }
        p.w(4, self.boxes[k].min(2047) << 5 | 1)
            .b(6, pos)
            .b(7, al)
            .w(8, b.width)
            .w(10, b.height)
            .w(12, edge.max(0))
            .w(32, x)
            .w(34, y)
            .w(42, rot)
            .w(44, b.img.sx)
            .w(46, b.img.sy)
            .b(52, ty)
            .s(53, &wps(&b.file), 20)
            // (the size that was typed; with an automatic width the most
            // 5.1 takes for it, 3.25" unless the box is wider)
            .b(106, skip as u8)
            .w(107, if b.auto & 2 != 0 { b.width.max(3900) } else { b.width })
            .w(109, b.height)
            .w(113, image as i32)
            .w(119, cap.len() as i32)
            .tail(&cap)
            .tail(&body)
            .put(o, 0xDA, k as u8);
    }

    /// A whole table, `[Tbl Def]` to `[Tbl Off]`; returns the index behind it.
    fn table(&mut self, els: &[El], def: usize, st: &mut St, depth: u32, o: &mut Vec<u8>) -> usize {
        use crate::tables::Slot;
        let Some(t) = crate::tables::parse(els, def) else { return def + 1 };
        let next = if matches!(els.get(t.off), Some(El::Code(Code::TblOff))) { t.off + 1 } else { t.off };
        let n = t.cols.len().min(32);
        if n == 0 || t.rows.is_empty() {
            return next;
        }
        let opt = crate::tables::opt_at(els, def);
        let slots = t.slots(els);
        let nrows = t.rows.len();
        // attributes and decimal alignment of columns and cells, row
        // heights: 5.1 has them; the rest of what 6.x added is reported
        use crate::tables::tblx;
        let fx = tblx::Info::of(els, &t);
        if fx.cols.iter().any(|c| c.fixed) {
            self.lose("fixed width of table columns");
        }
        if fx.cols.iter().any(|c| matches!(c.pos, tblx::DecPos::Dist(_))) {
            self.lose("decimal align position as a distance (two digits are written)");
        }
        if fx.rows.iter().any(|r| r.mar.is_some()) {
            self.lose("margins of single table rows");
        }
        if fx.looks.iter().flatten().any(|l| *l != tblx::LookX::default()) {
            self.lose("colours and styles of table lines and fills");
        }
        if fx.table != tblx::TableX::default() {
            self.lose("default line, border and fill of a whole table");
        }
        if opt.no_auto_row {
            self.lose("Auto Row Insert switched off in a table");
        }
        let attr_word = |bits: u32| ATTRS.iter().enumerate().filter(|(_, a)| bits & a.bit() != 0).fold(0i32, |m, (k, _)| m | 1 << k);
        let digits = |c: usize| match fx.col(c).pos {
            tblx::DecPos::Digits(n) => n.clamp(1, 15),
            tblx::DecPos::Dist(_) => 2,
        };
        // the cell a place in the grid belongs to: row, column, columns, rows
        let owner = |r: usize, c: usize| match slots.get(r).and_then(|x| x.get(c)) {
            Some(Slot::Anchor { cols, rows }) => (r, c, *cols, *rows),
            Some(Slot::Covered { r: ar, c: ac }) => match slots[*ar][*ac] {
                Slot::Anchor { cols, rows } => (*ar, *ac, cols, rows),
                _ => (r, c, 1, 1),
            },
            _ => (r, c, 1, 1),
        };
        let cell_fmt = |r: usize, c: usize| if c < t.rows[r].len() { t.fmt_of(els, r, c).map(|x| x.1).unwrap_or_default() } else { CellFmt::default() };
        let side = |f: &CellFmt, k: usize| f.lines[k].map(|s| s as u8);

        // [Tbl Def]: the old values (5.1 writes its 3-column default
        // there), then position, shading, columns, table number, left
        // edge, cell margins, header rows and the columns
        self.tables += 1;
        let total: i32 = t.cols.iter().take(n).sum();
        let room = st.page_w - st.left - st.right;
        let (pos, edge) = match opt.pos {
            TblPos::Left => (0, st.left),
            TblPos::Right => (1, st.left + room - total),
            TblPos::Center => (2, st.left + (room - total) / 2),
            TblPos::Full => (3, st.left),
            TblPos::Set(x) => (4, x),
        };
        let base = 4 + 24 + 15;
        // the cell margins as 5.1 counts them (see `wp5::pad_from_file`)
        let (pad, changed) = crate::wp5::pad_to_file(opt.pad);
        if changed {
            self.lose("spacing of table cells of more than 2\"");
        }
        let mut p = Pay::new(base + 24 + 5 * n + 2)
            .b(5, 10)
            .w(6, 3)
            .w(12, 100)
            .w(14, 100)
            .w(16, 120)
            .b(base, pos | if opt.neg_paren { 0x20 } else { 0 })
            .b(base + 1, opt.gray.min(100))
            .w(base + 2, n as i32)
            .w(base + 4, self.tables.min(2047) << 5 | 1)
            .w(base + 6, edge.max(0))
            .w(base + 8, pad[0])
            .w(base + 10, pad[1])
            .w(base + 12, pad[2])
            .w(base + 14, pad[3])
            .w(base + 16, opt.header_rows as i32)
            .w(base + 20, 1)
            .w(base + 22, if pos == 4 { edge } else { 0 });
        for (k, w) in t.cols.iter().take(n).enumerate() {
            // column: width, attributes, justification (4 = decimal
            // align) with the digits behind the decimal point
            p = p.w(base + 24 + 2 * k, *w).w(base + 24 + 2 * n + 2 * k, attr_word(fx.col(k).attrs)).b(base + 24 + 4 * n + k, digits(k) << 4 | if fx.col(k).dec { 4 } else { fx.col(k).just.map_or(0, just_code) });
        }
        p.put(o, 0xD2, 0x0B);

        // the lines of every row: two bytes for each column (see
        // `wp5::row_lines`).  A cell owns its left and top line; the
        // right and the bottom line only at the edge of the table, or
        // where they were set for this cell.
        let rows: Vec<Vec<u8>> = (0..nrows)
            .map(|r| {
                let pairs: Vec<(u8, u8)> = (0..n)
                    .map(|c| {
                        let (ar, ac, cs, rs) = owner(r, c);
                        let f = cell_fmt(ar, ac);
                        let gone = |f: CellFmt, k: usize| f.lines[k] == Some(LineStyle::None);
                        let left = if c != ac {
                            0
                        } else if c > 0 && f.lines[0].is_none() && gone(cell_fmt(owner(r, c - 1).0, owner(r, c - 1).1), 1) {
                            0
                        } else {
                            side(&f, 0).unwrap_or(if c == 0 { 2 } else { 1 })
                        };
                        let top = if r != ar {
                            0
                        } else if r > 0 && f.lines[2].is_none() && gone(cell_fmt(owner(r - 1, c).0, owner(r - 1, c).1), 3) {
                            0
                        } else {
                            side(&f, 2).unwrap_or(if r == 0 { 2 } else { 1 })
                        };
                        let right = if c + 1 != ac + cs {
                            0
                        } else if c + 1 == n {
                            side(&f, 1).unwrap_or(2)
                        } else {
                            side(&f, 1).unwrap_or(0)
                        };
                        let bottom = if r + 1 != ar + rs {
                            0
                        } else if r + 1 == nrows {
                            side(&f, 3).unwrap_or(2)
                        } else {
                            side(&f, 3).unwrap_or(0)
                        };
                        (left << 3 | top, if f.shade { 0x40 } else { 0 } | right << 3 | bottom)
                    })
                    .collect();
                // equal neighbours as `count 0x80 pair`
                let mut d = Vec::new();
                let mut c = 0;
                while c < n {
                    let run = pairs[c..].iter().take_while(|x| **x == pairs[c]).count();
                    if run > 1 {
                        d.extend_from_slice(&[run as u8, 0x80]);
                    }
                    d.extend_from_slice(&[pairs[c].0, pairs[c].1]);
                    c += run;
                }
                // flags (several lines, automatic height), a height 5.1
                // works out again, 0x80 + length, the lines
                let rx = fx.row(r);
                let tall = if rx.single { 1 } else { (0..t.rows[r].len()).map(|c| t.cell_range(els, r, c)).map(|(a, b)| lines(&els[a..b])).max().unwrap_or(1) };
                let h = rx.height.map_or(185 + 200 * tall, |h| h.clamp(1, 0xFFFF));
                // (1 = several lines of text, 2 = as high as its text)
                let flags = u8::from(!rx.single) | if rx.height.is_none() { 2 } else { 0 };
                let mut blk = vec![flags, h as u8, (h >> 8) as u8, 0x80 | d.len() as u8];
                blk.extend(d);
                blk
            })
            .collect();
        let height = |r: usize| u16::from_le_bytes([rows[r][1], rows[r][2]]) as i32;

        st.in_table = true;
        let mut y = 0;
        for r in 0..nrows {
            // [Row]: the lines of the row before, then of this row, then
            // where the row starts
            Pay::new(4).tail(&rows[r.saturating_sub(1)]).tail(&rows[r]).tail(&(y.min(0xFFFF) as u16).to_le_bytes()).put(o, 0xDC, 1);
            for c in 0..n.min(t.rows[r].len()) {
                // hidden under a joined cell: the one below its first
                // column is written (marked 0x80), the others are not
                let (ar, ac, cs, rs) = owner(r, c);
                let hidden = (ar, ac) != (r, c);
                let (a, b) = t.cell_range(els, r, c);
                if hidden && c != ac {
                    for e in &els[a..b] {
                        if let El::Code(Code::Just(j)) = e {
                            st.just = *j;
                        }
                    }
                    continue;
                }
                // codes at the start of the cell: its justification and the
                // attributes that run to its end go into the [Cell] code
                let lead = els[a..b].iter().take_while(|e| matches!(e, El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::TblOpt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. } | Code::Just(_) | Code::AttrOn(_)))).count();
                let trail = els[a + lead..b].iter().rev().take_while(|e| matches!(e, El::Code(Code::AttrOff(_)))).count();
                let closed = |x: Attr| els[b - trail..b].contains(&El::Code(Code::AttrOff(x)));
                let mut attrs = 0i32;
                let mut body: Vec<El> = Vec::new();
                for e in &els[a..a + lead] {
                    match e {
                        El::Code(Code::Just(j)) => st.just = *j,
                        El::Code(Code::AttrOn(x)) if closed(*x) && *x != Attr::Hidden => attrs |= 1 << attr_ix(*x),
                        El::Code(Code::AttrOn(_)) => body.push(e.clone()),
                        _ => {}
                    }
                }
                body.extend_from_slice(&els[a + lead..b - trail]);
                body.extend(els[b - trail..b].iter().filter(|e| !matches!(e, El::Code(Code::AttrOff(x)) if attrs & 1 << attr_ix(*x) != 0)).cloned());
                // flags: 1 = own justification, 2 = own attributes
                // (those of a decimal aligned cell: justification 4)
                let dec = fx.dec(r, c).is_some();
                let j = if dec { 4 } else { just_code(st.just) };
                // (a cell that has what its column has follows the column)
                let col_j = if fx.col(c).dec { 4 } else { fx.col(c).just.map_or(0, just_code) };
                let own_j = j != col_j || fx.col(c).dec;
                Pay::new(15).b(4, own_j as u8 | if attrs != attr_word(fx.col(c).attrs) { 2 } else { 0 }).b(5, c as u8).b(6, if hidden { 0x80 | cs.min(63) as u8 } else { cs.min(63) as u8 }).b(7, if hidden { 1 } else { rs.min(255) as u8 }).w(12, attrs).b(14, digits(c) << 4 | j).put(o, 0xDC, 0);
                st.line_tabs = 0;
                o.extend(self.stream(&body, st, depth));
            }
            if r + 1 < nrows {
                y += height(r);
            }
        }
        // [Tbl Off]: the last row's lines, its number, where it starts,
        // header rows, columns
        Pay::new(4).tail(&rows[nrows - 1]).tail(&(nrows as u16 - 1).to_le_bytes()).tail(&(y.min(0xFFFF) as u16).to_le_bytes()).tail(&opt.header_rows.to_le_bytes()).tail(&[n as u8]).put(o, 0xDC, 2);
        st.in_table = false;
        st.line_tabs = 0;
        // a justification set in the cells goes on behind the table
        if st.just != st.wp_just && !matches!(els.get(next), Some(El::Code(Code::Just(_)))) {
            Pay::new(6).b(4, just_code(st.wp_just)).b(5, just_code(st.just)).put(o, 0xD0, 6);
            st.wp_just = st.just;
        }
        next
    }
}

/// Lines of a text field (for the heights 5.1 keeps and works out again).
fn lines(els: &[El]) -> i32 {
    1 + els.iter().filter(|e| matches!(e, El::Code(Code::HRt))).count().min(100) as i32
}

/// `[Paper Sz/Typ]`, `D0/0B`: the size asked for and the size used (each
/// length, width, type, name), then the label settings.
fn paper(p: &crate::fmt::Paper, o: &mut Vec<u8>) {
    let ty = match p.ty.as_str() {
        "Standard" => 1,
        "Bond" => 2,
        "Letterhead" => 3,
        "Labels" => 4,
        t if t == "Envelope" || t.starts_with("Envelope (") => 5,
        "Transparency" => 6,
        "Cardstock" => 7,
        _ => 9,
    };
    let name = wps(&p.ty);
    let n = name.len().min(40);
    let mut pay = Pay::new(247).b(195, 3).b(196, 0x3C).b(223, 1);
    for k in [99, 146] {
        pay = pay.w(k, p.h).w(k + 2, p.w).b(k + 4, ty).b(k + 5, n as u8).s(k + 6, &name, 40);
    }
    pay = pay.b(193, p.landscape() as u8);
    for k in 0..4 {
        pay = pay.w(197 + 2 * k, 1200);
    }
    if let Some(l) = &p.labels {
        pay = pay.w(197, l.ml).w(199, l.mr).w(201, l.mt).w(203, l.mb).b(222, 1).b(223, l.cols.clamp(1, 255) as u8).b(224, l.rows.clamp(1, 255) as u8);
        pay = pay.w(225, l.top).w(227, l.left).w(229, l.w).w(231, l.h).w(233, l.gap_col).w(235, l.gap_row);
    }
    pay.put(o, 0xD0, 0x0B);
}

/// Mark Text codes, group `D7` (and `[End Def]`).
fn mark(m: &Mark, o: &mut Vec<u8>) {
    let level = |list: bool, n: u8| (if list { 0x20 } else { 0 }) | (n.clamp(1, 16) - 1);
    let two = |a: &str, b: &str| {
        let mut v = wps(a);
        v.push(0);
        v.extend(wps(b));
        v
    };
    let file = |o: &mut Vec<u8>, sub: u8, f: &str| Pay::new(7).tail(&wps(f)).tail(&[0]).put(o, 0xD7, sub);
    match m {
        Mark::Begin { list, n } => Pay::new(5).b(4, level(*list, *n)).put(o, 0xD7, 0),
        Mark::End { list, n } => Pay::new(5).b(4, level(*list, *n)).put(o, 0xD7, 1),
        Mark::Index { heading, sub } => Pay::new(4).tail(&two(heading, sub)).put(o, 0xD7, 3),
        // (the section counts from 0, 0x20: a short form only; a byte, then
        // the short form and the full form: written where this is called)
        Mark::ToA { .. } => {}
        // definitions: kind and level, then the page number style of five levels
        // (the last level wrapped: 0x10 in its style, which is never one
        // of the flush right styles then)
        Mark::DefToc { levels, wrap_last, styles } => {
            let n = *levels.clamp(&1, &5);
            let mut st = *styles;
            if *wrap_last && n > 1 {
                st[n as usize - 1] = 0x10 | st[n as usize - 1].min(2);
            }
            Pay::new(10).b(4, n - 1).s(5, &st, 5).put(o, 0xD7, 2)
        }
        // (a list and an index have one style: one byte, the rest 0, as 5.1)
        Mark::DefList { n, style } => Pay::new(10).b(4, 0x20 | n.clamp(&1, &16) - 1).b(5, *style).put(o, 0xD7, 2),
        Mark::DefIndex { style, concordance } => Pay::new(10).b(4, 0x10).b(5, *style).tail(&wps(concordance)).tail(&[0]).put(o, 0xD7, 2),
        // (one byte: 1 underlining allowed, 2 dot leaders, 0x10 a blank line)
        Mark::DefToA { section, dots, underline, blank } => Pay::new(10).b(4, 0x30 | section.clamp(&1, &16) - 1).b(5, *underline as u8 | (*dots as u8) << 1 | (*blank as u8) << 4).put(o, 0xD7, 2),
        Mark::EndDef => o.push(0x9B),
        Mark::Ref { name, kind, text } => Pay::new(5).b(4, (*kind).min(8)).tail(&two(name, text)).put(o, 0xD7, 7),
        Mark::Target { name } => Pay::new(4).tail(&wps(name)).tail(&[0]).put(o, 0xD7, 8),
        Mark::Subdoc(f) => file(o, 9, f),
        Mark::SubdocStart(f) => file(o, 10, f),
        Mark::SubdocEnd(f) => file(o, 11, f),
    }
}

// ------------------------------------------------------------------ prefix

/// Packet 1, the document summary in 5.1 layout: NUL-terminated strings
/// (date, name and type padded with spaces to their full length), then
/// 0xFF, the creation date in 10 bytes and 0xFF.
fn summary(s: &Summary) -> Vec<u8> {
    let pad = |t: &str, n: usize| {
        let mut v = wps(t);
        while v.len() >= n {
            // too long: drop whole characters from the end
            let cut = if v.len() >= 4 && v[v.len() - 1] == 0xC0 { 4 } else { 1 };
            v.truncate(v.len() - cut);
        }
        v.resize(n - 1, b' ');
        v.push(0);
        v
    };
    let mut p = pad("", 26);
    p.extend(pad(&s.descriptive_name, 68));
    p.extend(pad(&s.doc_type, 21));
    for t in [s.subject.as_str(), s.author.as_str(), s.typist.as_str(), s.comments.as_str(), "", ""] {
        p.extend(wps(t));
        p.push(0);
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let (y, m, d) = crate::filelist::civil_from_days(now.div_euclid(86400));
    let secs = now.rem_euclid(86400);
    p.push(0xFF);
    p.extend_from_slice(&(y as u16).to_le_bytes());
    p.extend_from_slice(&[m as u8, d as u8, (secs / 3600) as u8, (secs % 3600 / 60) as u8, 0, 0, 0, 0]);
    p.push(0xFF);
    p
}

/// Header and prefix: index blocks of five 10-byte entries (the first
/// one the block's own header), each followed by the data of its packets.
fn prefix(packets: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let mut f = vec![0xFF, b'W', b'P', b'C', 0, 0, 0, 0, 1, 0x0A, 0, 1, 0, 0, 0, 0];
    let groups: Vec<&[(u16, Vec<u8>)]> = packets.chunks(4).collect();
    for (g, grp) in groups.iter().enumerate() {
        let start = f.len();
        let size: usize = grp.iter().map(|p| p.1.len()).sum();
        let next = if g + 1 < groups.len() { start + 50 + size } else { 0 };
        f.extend_from_slice(&[0xFB, 0xFF, 5, 0, 50, 0]);
        f.extend_from_slice(&(next as u32).to_le_bytes());
        let mut at = start + 50;
        for k in 0..4 {
            match grp.get(k) {
                Some((ty, data)) => {
                    f.extend_from_slice(&ty.to_le_bytes());
                    // the images of packet 8 do not count in its length
                    f.extend_from_slice(&(if *ty == 8 { 2 } else { data.len() as u32 }).to_le_bytes());
                    f.extend_from_slice(&(at as u32).to_le_bytes());
                    at += data.len();
                }
                None => f.extend_from_slice(&[0; 10]),
            }
        }
        for p in grp.iter() {
            f.extend_from_slice(&p.1);
        }
    }
    let doc = f.len() as u32;
    f[4..8].copy_from_slice(&doc.to_le_bytes());
    f
}

// ------------------------------------------------------------------ entry

/// What a 5.1 file holds of the levels of a paragraph number definition:
/// for each what stands before the number, how it is written and what
/// stands behind it (one character each; a bullet: 0, its character, its
/// character set), and the levels attached to the one before.
fn def_fields(d: &ParNumDef) -> ([[u8; 3]; 8], u8) {
    let mut fields = [[b' '; 3]; 8];
    let mut attach = 0u8;
    for (k, l) in d.levels.iter().enumerate().take(8) {
        let shown: Vec<char> = crate::styles::level_display(l, k + 1).chars().collect();
        let ascii = |c: Option<&char>| c.filter(|c| (' '..='~').contains(*c)).map_or(b' ', |c| *c as u8);
        fields[k] = if l.fmt == NumFmt::Bullet {
            match shown.first().and_then(|c| unicode_to_wp(*c)) {
                Some((set, ch)) => [0, ch as u8, set],
                None => [0, 0, 4],
            }
        } else {
            // (the number is the first character that says how it is written)
            let at = shown.iter().position(|c| *c == l.fmt.ch()).unwrap_or(0);
            [ascii(at.checked_sub(1).and_then(|a| shown.get(a))), l.fmt.ch() as u8, ascii(shown.get(at + 1))]
        };
        if k > 0 && l.fmt != NumFmt::Bullet && crate::styles::level_attached(l, k + 1) {
            attach |= 1 << k;
        }
    }
    (fields, attach)
}

/// Can a 5.1 file hold the levels of this definition, so that the numbers
/// show the same characters when it is read again?  (Not: more than one
/// character before or behind a number, something before the number of
/// an attached level, a bullet 5.1 has no character for; such patterns
/// come with lists from Word and OpenDocument files.)
pub(crate) fn holds_def(d: &ParNumDef) -> bool {
    let (fields, attach) = def_fields(d);
    let mut back: Vec<NumLevel> = vec![];
    for (k, l) in d.levels.iter().enumerate().take(8) {
        let [a, s, z] = fields[k];
        let lv = if l.fmt == NumFmt::Bullet {
            if s == 0 {
                return false;
            }
            l.clone()
        } else {
            let punct = |b: u8| if (0x20..0x7F).contains(&b) { (b as char).to_string() } else { String::new() };
            crate::styles::level_from_display(&format!("{}{}{}", punct(a), s as char, punct(z)), k + 1, attach & (1 << k) != 0, back.last(), l.start)
        };
        if lv.fmt != l.fmt || lv.text != l.text {
            return false;
        }
        back.push(lv);
    }
    true
}

const NUMBERS_AS_TEXT: &str = "paragraph numbers of a list 5.1 cannot hold (written as text)";

/// The numbers of the lists whose definition a 5.1 file cannot hold
/// (`holds_def`) as the text they show; the definition stays, as near as
/// 5.1 has it.  A definition behind such a list that goes on counting
/// first says where: the file's own numbers have not counted the text.
/// With how many such lists; None: there is none.
fn numbers_51(doc: &Document, els: &[El]) -> Option<(Vec<El>, usize)> {
    let no = |e: &El| matches!(e, El::Code(Code::ParNumDef(d)) if !holds_def(d));
    // (a note, a header or a footer counts for itself, from the definition
    // of Initial Codes: its numbers are text when that one, or one of its
    // own, cannot be held)
    let init_no = doc.initial_codes.iter().rev().find(|e| matches!(e, El::Code(Code::ParNumDef(_)))).is_some_and(no);
    let nested_no = |e: &El| matches!(e, El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) if els.iter().any(|x| matches!(x, El::Code(Code::ParNum(_)))) && (init_no || els.iter().any(no)));
    if !els.iter().chain(&doc.initial_codes).any(|e| no(e) || nested_no(e)) {
        return None;
    }
    let mut num = crate::styles::Numberer::default();
    let (mut as_text, mut uncounted, mut lists) = (false, false, 0);
    for e in &doc.initial_codes {
        if let El::Code(Code::ParNumDef(d)) = e {
            num.set_def(d);
            as_text = !holds_def(d);
        }
    }
    let mut used = false;
    let mut out = Vec::with_capacity(els.len() + 16);
    for (k, e) in els.iter().enumerate() {
        match e {
            El::Code(Code::ParNumDef(d)) => {
                if uncounted && d.levels.iter().any(|l| l.start == crate::styles::GO_ON) {
                    let at = num.counters();
                    let mut first = d.clone();
                    for (k, l) in first.levels.iter_mut().enumerate().take(8) {
                        if l.start == crate::styles::GO_ON {
                            l.start = at[k] + 1;
                        }
                    }
                    out.push(El::Code(Code::ParNumDef(first)));
                }
                num.set_def(d);
                (as_text, uncounted, used) = (!holds_def(d), false, false);
                out.push(e.clone());
            }
            El::Code(Code::ParNum(l)) => {
                let text = num.next(l.unwrap_or_else(|| crate::styles::auto_level(els, k)));
                if as_text {
                    out.extend(text.chars().map(El::Ch));
                    uncounted = true;
                    if !std::mem::replace(&mut used, true) {
                        lists += 1;
                    }
                } else {
                    out.push(e.clone());
                }
            }
            El::Code(c) if nested_no(e) => {
                lists += 1;
                out.push(crate::styles::nested_as_text(doc, c).map_or_else(|| e.clone(), El::Code));
            }
            _ => out.push(e.clone()),
        }
    }
    (lists > 0).then_some((out, lists))
}

/// The document as a WordPerfect 5.1 file.
pub fn write(doc: &Document) -> Vec<u8> {
    report(doc).0
}

/// A code with text of its own that 5.1 lays out by the initial codes.
fn has_nested_text(e: &El) -> bool {
    match e {
        El::Code(Code::HeadFoot { which, occ, els }) => *which < HF_WATERMARK && *occ != Occurrence::Discontinue && !els.is_empty(),
        El::Code(Code::Note { .. }) => true,
        El::Code(Code::GBox(b)) => !b.text.is_empty() || !b.caption.is_empty(),
        _ => false,
    }
}

/// The file, and what could not be written into it (`hyperlinks (the
/// text is kept) ×3` …).
pub fn report(doc: &Document) -> (Vec<u8>, Vec<String>) {
    // styles as the codes they stand for; paragraph numbers stay codes
    let flat = crate::styles::numbered_flat_as(doc, false);
    let els = flat.as_ref().map_or(&doc.els, |d| &d.els);
    // (the numbers of a list whose pattern 5.1 cannot hold: as text)
    let as_text = numbers_51(doc, els);
    let els = as_text.as_ref().map_or(els, |x| &x.0);
    // (attributes of table cells and columns: around the text of the cells,
    // from where `table` takes them into the cell codes)
    let baked = crate::tables::tblx::baked(els);
    let els = baked.as_ref().unwrap_or(els);
    // counters and file names: the text they show, the other counter codes left out
    let counter_losses = crate::counters::losses(els);
    let counted = (!counter_losses.is_empty()).then(|| crate::counters::flatten(doc, els).0);
    let els = counted.as_ref().unwrap_or(els);
    let mut w = Writer { fonts: vec![doc.init.font.clone()], images: vec![], lost: BTreeMap::new(), notes: [0; 2], note_opt: [crate::notes::NoteOpts::new(false), crate::notes::NoteOpts::new(true)], note_spacing: None, tables: 0, boxes: [0; 5], box_opts: std::array::from_fn(|k| crate::gfx::BoxOpts::default_for(crate::gfx::BoxKind::from_idx(k))), base: St::wp_default(), num: crate::styles::Numberer::default() };
    for l in counter_losses {
        w.lose(l);
    }
    for _ in 0..as_text.as_ref().map_or(0, |x| x.1) {
        w.lose(NUMBERS_AS_TEXT);
    }
    if doc.els.iter().any(|e| matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_)))) {
        w.lose("styles (written as their codes)");
    }
    for e in &doc.initial_codes {
        if let El::Code(Code::ParNumDef(d)) = e {
            w.num.set_def(d);
        }
    }
    // settings of the document the file has no place for
    let o = &doc.opts;
    if o.redline != 0 || o.redline_char != crate::fmt::DocOpts::default().redline_char {
        w.lose("the redline method");
    }
    if o.merge_kind != 0 {
        w.lose("the merge file kind (form, data file or data table)");
    }

    // What the initial format differs in from 5.1's own goes to the top of
    // the text, the paper size first: a 5.1 document without one is on
    // Letter paper.  A setting that the document initial codes (packet 3)
    // have too is theirs.
    let mut st = St::wp_default();
    let is_paper = |c: &Code| matches!(c, Code::Fmt(Fmt::Paper(_))) || matches!(c, Code::Unknown { data, .. } if data.starts_with(&[0xD0, 0x0B]));
    let has_paper = doc.initial_codes.iter().chain(els.iter().take_while(|e| !e.is_char())).any(|e| e.code().is_some_and(is_paper));
    let i = &doc.init;
    let own = |f: fn(&Code) -> bool| doc.initial_codes.iter().filter_map(|e| e.code()).any(f);
    let mut paper: Vec<El> = Vec::new();
    if !has_paper {
        paper.push(El::Code(Code::Fmt(Fmt::Paper(crate::fmt::Paper { w: i.page_width, h: i.page_height, ty: "Standard".into(), labels: None }))));
    }
    st.page_w = i.page_width;
    let mut set: Vec<El> = Vec::new();
    if (i.left, i.right) != (st.left, st.right) && !own(|c| matches!(c, Code::LRMargin { .. })) {
        set.push(El::Code(Code::LRMargin { left: i.left, right: i.right }));
    }
    if (i.top, i.bottom) != (st.top, st.bottom) && !own(|c| matches!(c, Code::TBMargin { .. })) {
        set.push(El::Code(Code::TBMargin { top: i.top, bottom: i.bottom }));
    }
    if i.justify != st.just && !own(|c| matches!(c, Code::Just(_))) {
        set.push(El::Code(Code::Just(i.justify)));
    }
    let spaced = i.line_spacing != st.spacing && !own(|c| matches!(c, Code::LineSpacing(_)));
    if spaced {
        set.push(El::Code(Code::LineSpacing(i.line_spacing)));
    }
    if i.tabs != st.tabs && !own(|c| matches!(c, Code::TabSet(_))) {
        set.push(El::Code(Code::TabSet(i.tabs.clone())));
    }
    // Headers, footers, notes and the text in boxes follow the initial codes
    // but not the codes of the text (measured on 5.1): where there are any,
    // these settings go into the initial codes, before those of the document.
    let mut initial = Vec::new();
    if els.iter().any(has_nested_text) {
        initial = w.stream(&std::mem::take(&mut set), &mut st, 0);
    }
    initial.extend(w.stream(&doc.initial_codes, &mut st, 0));
    // (a footnote alone does not take its line spacing from them)
    w.note_spacing = spaced.then_some(i.line_spacing);
    w.base = st.clone();
    let mut body = w.stream(&paper, &mut st, 0);
    body.extend(w.stream(&set, &mut st, 0));
    body.extend(w.stream(els, &mut st, 0));

    // The prefix, as in WPCorp's printer test (a document for no printer
    // in particular): flags, font names, printer, fonts; then summary and
    // initial codes when there are any; the images last.
    let mut names = Vec::new();
    let mut recs = Vec::new();
    for f in &w.fonts {
        let d = font_desc(f);
        let size = (f.size_cpt / 2).clamp(1, 0xFFFF) as i32;
        // font id, no width table, heights and widths, name, flags, hash,
        // descriptor, then "no other font" for attributes, character sets
        // and orientations
        recs.extend_from_slice(&[0, 0, 0xFF, 0xFF]);
        for v in [size * 122 / 600, size * 78 / 600, size / 5, size / 5, size / 5, 10, 1] {
            w16(&mut recs, v);
        }
        w16(&mut recs, names.len() as i32);
        recs.push(0);
        w16(&mut recs, font_hash(&d[..24]));
        recs.extend_from_slice(&d);
        recs.extend_from_slice(&[0xFF; 36]);
        names.extend(f.name.chars().map(|c| if (' '..='~').contains(&c) { c as u8 } else { b'?' }));
        names.push(0);
    }
    let d0 = font_desc(&doc.init.font);
    let mut printer = vec![0u8; 50];
    printer.extend_from_slice(&d0[..24]);
    printer.extend_from_slice(&[0; 13]);
    printer.extend_from_slice(&d0[24..]);
    let mut packets: Vec<(u16, Vec<u8>)> = vec![(6, crate::wp5::packet6()), (7, names), (12, printer), (15, recs)];
    let s = &doc.summary;
    if [&s.descriptive_name, &s.subject, &s.author, &s.typist, &s.comments, &s.doc_type].iter().any(|t| !t.trim().is_empty()) {
        packets.push((1, summary(s)));
    }
    if !initial.is_empty() {
        packets.push((3, initial));
    }
    let mut img = (w.images.len() as u16).to_le_bytes().to_vec();
    for d in &w.images {
        img.extend_from_slice(&(d.len() as u32).to_le_bytes());
    }
    for d in &w.images {
        img.extend_from_slice(d);
    }
    packets.push((8, img));
    let mut file = prefix(&packets);
    file.extend(body);
    // a password: the check value in the header, the rest encrypted
    let mut file = file;
    if let Some(pw) = doc.password.as_deref().filter(|p| crate::wp5::pw_key(p) != 0) {
        file[12..14].copy_from_slice(&crate::wp5::pw_stored(pw));
        crate::wp5::pw_crypt(&mut file, pw);
    }
    (file, w.lost.iter().map(|(k, n)| if *n > 1 { format!("{k} \u{d7}{n}") } else { k.to_string() }).collect())
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wp5::read;

    /// Review 2B 9: the paper of a 6.2 envelope (`Envelope (COM 10)`) is
    /// written with the paper type Envelope (5), its name kept.
    #[test]
    fn an_envelope_paper_of_6_2_is_an_envelope() {
        for (ty, want) in [("Envelope (COM 10)", 5u8), ("Envelope", 5), ("Card", 9)] {
            let mut o = vec![];
            paper(&crate::fmt::Paper { w: 11400, h: 4950, ty: ty.into(), labels: None }, &mut o);
            let mut needle = vec![want, ty.len() as u8];
            needle.extend(ty.bytes());
            assert!(o.windows(needle.len()).any(|w| w == needle), "{ty}");
        }
    }

    fn c(x: Code) -> El {
        El::Code(x)
    }

    fn text(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }

    /// A document on Letter paper (the default paper follows the locale).
    fn doc(els: Vec<El>) -> Document {
        let mut d = Document::new();
        (d.init.page_width, d.init.page_height) = (10200, 13200);
        d.els = els;
        d
    }

    /// Written and read again; the paper size the writer puts first is
    /// checked and taken off.
    fn back(d: &Document) -> Document {
        let mut b = read(&write(d)).expect("our own file reads");
        assert!(matches!(b.els.first(), Some(El::Code(Code::Fmt(Fmt::Paper(p)))) if (p.w, p.h) == (d.init.page_width, d.init.page_height)), "{:?}", b.els.first());
        b.els.remove(0);
        b
    }

    /// Fixed row heights: this version's files say who wrote them (packet
    /// 6, "BSW5" and the version) and read back as written; a file of a
    /// version before 2.0.9 (packet 6 with eight bytes of 0 behind 5.1's),
    /// which held the height of the text, gets the line and spacing added;
    /// a file of 5.1 (8 bytes) is read as it is.
    #[test]
    fn fixed_row_heights_of_earlier_versions() {
        use crate::tables::tblx::{RowX, TblX};
        let mut d = Document::new();
        d.els = crate::tables::new_table(2, 3, 4800);
        let rows: Vec<usize> = d.els.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::Row))).map(|(k, _)| k).collect();
        for (k, at) in rows.iter().enumerate().rev() {
            d.els.insert(at + 2, El::Code(Code::TblX(TblX::Row(RowX { height: Some(600), single: k == 1, mar: None }))));
        }
        let heights = |d: &Document| d.els.iter().filter_map(|e| if let El::Code(Code::TblX(TblX::Row(x))) = e { x.height } else { None }).collect::<Vec<_>>();
        let f = write(&d);
        let p6 = f.windows(12).position(|w| w[..8] == [0x08, 0x23, 0x7C, 0x00, 0x78, 0, 0, 0] && &w[8..] == b"BSW5").expect("marked packet 6");
        assert_eq!(heights(&read(&f).unwrap()), vec![600, 600, 600]);
        // (as 2.0.8 wrote it)
        let mut old = f.clone();
        old[p6 + 8..p6 + 16].fill(0);
        assert_eq!(heights(&read(&old).unwrap()), vec![600 + 48 + 120, 600 + 16 + 120, 600 + 16 + 120 + 48]);
    }

    #[test]
    fn header_and_prefix() {
        let f = write(&doc(text("Hi")));
        assert_eq!(f[..4], [0xFF, b'W', b'P', b'C']);
        assert_eq!(f[8..16], [1, 0x0A, 0, 1, 0, 0, 0, 0]);
        let body = u32::from_le_bytes([f[4], f[5], f[6], f[7]]) as usize;
        assert!(f.ends_with(b"Hi") && body < f.len() - 2);
        // index blocks: marker, 5 entries, 50 bytes; the chain ends with 0
        let mut at = 16;
        let mut types = vec![];
        loop {
            assert_eq!(f[at..at + 6], [0xFB, 0xFF, 5, 0, 50, 0]);
            for k in 1..5 {
                let e = &f[at + 10 * k..at + 10 * k + 10];
                let (ty, len, off) = (u16::from_le_bytes([e[0], e[1]]), u32::from_le_bytes([e[2], e[3], e[4], e[5]]) as usize, u32::from_le_bytes([e[6], e[7], e[8], e[9]]) as usize);
                if ty != 0 {
                    assert!(off >= at + 50 && off + len <= body, "packet {ty}");
                    types.push((ty, len));
                }
            }
            at = u32::from_le_bytes([f[at + 6], f[at + 7], f[at + 8], f[at + 9]]) as usize;
            if at == 0 {
                break;
            }
        }
        assert_eq!(types, [(6, 16), (7, 12), (12, 90), (15, 86), (8, 2)]);
        let d = read(&f).unwrap();
        assert_eq!(d.init.font, FontSpec::default_font());
        assert_eq!((d.init.page_width, d.init.page_height), (10200, 13200));
    }

    /// Text with accents, attributes, format codes, a header and notes.
    fn rich() -> Document {
        let tabs = TabSet { stops: vec![TabStop { pos: 600, kind: TabKind::Left, dot_leader: false }, TabStop { pos: 2400, kind: TabKind::Decimal, dot_leader: true }, TabStop { pos: 4800, kind: TabKind::Right, dot_leader: false }], relative: true };
        let mut els = vec![
            c(Code::LRMargin { left: 1800, right: 900 }),
            c(Code::TBMargin { top: 600, bottom: 1500 }),
            c(Code::Just(Justify::Left)),
            c(Code::LineSpacing(150)),
            c(Code::TabSet(tabs)),
            c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: [vec![c(Code::Center)], text("Kopf – Seite \u{2}")].concat() }),
            c(Code::HeadFoot { which: 3, occ: Occurrence::Even, els: text("Fuß") }),
            c(Code::PageNumberPos(6)),
        ];
        els.extend(text("Grüße à Çé ñ Ω Привет “x” a-b"));
        els.extend([c(Code::Tab), c(Code::AttrOn(Attr::Bold)), c(Code::AttrOn(Attr::Italic))]);
        els.extend(text("fett"));
        els.extend([c(Code::AttrOff(Attr::Bold)), c(Code::AttrOff(Attr::Italic)), c(Code::Note { kind: NoteKind::Foot, els: [text("Fußnote "), vec![c(Code::AttrOn(Attr::Underline))], text("eins"), vec![c(Code::AttrOff(Attr::Underline))]].concat() })]);
        els.extend([c(Code::HRt), c(Code::Center)]);
        els.extend(text("Mitte"));
        els.extend([c(Code::HRt), c(Code::FlushRight)]);
        els.extend(text("rechts"));
        els.extend([c(Code::HRt), c(Code::Indent), c(Code::HardSpace), c(Code::SoftHyphen), c(Code::HardHyphen), c(Code::Note { kind: NoteKind::End, els: text("Ende") }), c(Code::HPg), c(Code::Just(Justify::Center))]);
        els.extend([c(Code::Font(FontSpec { name: "Helvetica".into(), size_cpt: 1400 })), c(Code::Fmt(Fmt::Lang("DE".into()))), c(Code::DateCode("3 1, 4".into())), c(Code::Comment("Zeile 1\nZeile 2".into()))]);
        els.extend([c(Code::Suppress(5)), c(Code::PageNumber(7)), c(Code::WidowOrphan(true)), c(Code::Hyphenation(true)), c(Code::DblIndent), c(Code::MarRel), c(Code::CenterPage)]);
        els.extend([c(Code::Mark(Mark::Begin { list: false, n: 2 })), c(Code::Mark(Mark::End { list: false, n: 2 })), c(Code::Mark(Mark::Index { heading: "Äpfel".into(), sub: "rot".into() }))]);
        els.extend([c(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), c(Code::ColOn), c(Code::ColOff), c(Code::Merge("FIELD".into()))]);
        els.extend(text("1~"));
        els.push(c(Code::Fmt(Fmt::Adv(Adv::Down, 600))));
        doc(els)
    }

    #[test]
    fn text_and_codes_come_back() {
        let d = rich();
        let b = back(&d);
        assert_eq!(b.els.len(), d.els.len());
        for (k, (x, y)) in b.els.iter().zip(&d.els).enumerate() {
            assert_eq!(x, y, "element {k}");
        }
    }

    #[test]
    fn initial_format() {
        // what differs from 5.1's own start goes to the top of the text;
        // document initial codes stay initial codes
        let mut d = doc(text("x"));
        (d.init.left, d.init.right, d.init.justify, d.init.line_spacing) = (600, 900, Justify::Left, 200);
        d.init.font = FontSpec { name: "Times Roman".into(), size_cpt: 1000 };
        let b = back(&d);
        assert_eq!(b.els, [c(Code::LRMargin { left: 600, right: 900 }), c(Code::Just(Justify::Left)), c(Code::LineSpacing(200)), El::Ch('x')]);
        assert_eq!(b.init.font, d.init.font);
        d.initial_codes = vec![c(Code::LRMargin { left: 600, right: 900 }), c(Code::Just(Justify::Left)), c(Code::LineSpacing(200))];
        let b = back(&d);
        assert_eq!(b.els, text("x"));
        assert_eq!(b.initial_codes, d.initial_codes);
        assert_eq!(b.init, d.init);
    }

    #[test]
    fn characters() {
        // no WP character: base letter, or ?; a letter and a combining
        // accent with no WP character of their own: overstrike
        let b = back(&doc(text("ő\u{1ee5}\u{4e2d}q\u{303}x\u{2011}y\u{2009}z")));
        assert_eq!(b.plain_text(0, usize::MAX), "ő??x-y z");
        assert_eq!(b.els[3], c(Code::Fmt(Fmt::Ovrstk("q~".into()))));
        let (_, lost) = report(&doc(text("\u{4e2d}\u{4e2d}")));
        assert_eq!(lost, ["characters (written as ?) \u{d7}2"]);
        // a watermark is not in 5.1: no header or footer is written for it
        let (f, lost) = report(&doc([vec![c(Code::HeadFoot { which: 4, occ: Occurrence::Every, els: text("Mark") })], text("y")].concat()));
        assert_eq!(lost, ["watermarks"]);
        assert!(!read(&f).unwrap().els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { .. }))));
        assert!(report(&doc(text("ä"))).1.is_empty());
    }

    /// A table with joined cells, cell justification and attributes,
    /// edited lines and shading.
    fn table() -> Document {
        use LineStyle as L;
        let mut els = text("vor");
        els.extend([c(Code::HRt), c(Code::TblDef { cols: vec![1800, 2400, 3000] }), c(Code::TblOpt(TblOpt { pos: TblPos::Center, header_rows: 1, gray: 20, ..Default::default() }))]);
        // row 1: a cell joined over two columns, then one with its own lines and shading
        els.extend([c(Code::Row), c(Code::Cell), c(Code::Join { cols: 2, rows: 1 }), c(Code::Just(Justify::Center)), c(Code::TblX(crate::tables::tblx::TblX::Cell(crate::tables::tblx::CellX { attrs: Some(Attr::Bold.bit()), dec: None })))]);
        els.extend(text("Kopf"));
        els.extend([c(Code::Cell), c(Code::Cell), c(Code::CellFmt(CellFmt { lines: [None, Some(L::Thick), Some(L::Dashed), None], shade: true })), c(Code::Just(Justify::Left))]);
        els.extend(text("B1"));
        // row 2: a cell joined over two rows; a double line below the middle cell
        els.extend([c(Code::Row), c(Code::Cell), c(Code::Join { cols: 1, rows: 2 })]);
        els.extend(text("A2"));
        els.extend([c(Code::HRt)]);
        els.extend(text("zwei"));
        els.extend([c(Code::Cell), c(Code::CellFmt(CellFmt { lines: [None, None, None, Some(L::Double)], shade: false })), c(Code::Just(Justify::Right))]);
        els.extend(text("3,50"));
        els.extend([c(Code::Cell), c(Code::Just(Justify::Left))]);
        // row 3: no lines at all around the last cell
        els.extend([c(Code::Row), c(Code::Cell), c(Code::Cell)]);
        els.extend(text("B3"));
        els.extend([c(Code::Cell), c(Code::CellFmt(CellFmt { lines: [Some(L::None); 4], shade: false })), c(Code::TblOff), c(Code::Just(Justify::Full)), c(Code::HRt)]);
        els.extend(text("nach"));
        doc(els)
    }

    #[test]
    fn table_with_join_and_lines() {
        let d = table();
        let f = write(&d);
        let b = back(&d);
        for (k, (x, y)) in b.els.iter().zip(&d.els).enumerate() {
            assert_eq!(x, y, "element {k}");
        }
        assert_eq!(b.els.len(), d.els.len());
        // the first row code: both blocks are the row's own lines (flags,
        // height, 0x80 + length, two bytes a column), then its top
        let at = f.windows(4).position(|w| w[..2] == [0xDC, 1] && w[3] == 0).expect("row code");
        let n = f[at + 2] as usize;
        let blk = [0x03, 0x81, 0x01, 0x86, 0x12, 0x00, 0x02, 0x00, 0x0B, 0x68];
        assert_eq!(f[at + 4..at + n], [&blk[..], &blk[..], &[0, 0][..]].concat());
    }

    #[test]
    fn unknown_codes_are_written_back() {
        // real 5.1 functions the reader keeps raw: a DDE link code, a
        // reserved fixed-length function and an old merge code
        let mut opt = vec![0xD2, 0x0F, 160, 0];
        opt.extend((0..156).map(|k| (k * 7 % 251) as u8));
        opt.extend_from_slice(&[160, 0, 0x0F, 0xD2]);
        let fixed = vec![0xC8, 0x12, 0x34, 0xC8];
        let raw = [b"ab".to_vec(), opt.clone(), b"cd".to_vec(), fixed.clone(), vec![0x12], b"e".to_vec()].concat();
        let mut file = vec![0xFF, b'W', b'P', b'C', 16, 0, 0, 0, 1, 10, 0, 1, 0, 0, 0, 0];
        file.extend_from_slice(&raw);
        let d = read(&file).unwrap();
        assert!(d.els.contains(&c(Code::Unknown { name: "DDE Link".into(), data: opt })), "{:?}", d.els);
        let f = write(&d);
        assert!(f.ends_with(&raw), "written back byte for byte");
        assert_eq!(back(&d).els, d.els);
        // codes of other formats are not put into the file
        // the redline method and the merge file kind are named
        let mut d = doc(text("y"));
        assert!(report(&d).1.is_empty());
        d.opts.redline = 1;
        d.opts.merge_kind = 2;
        assert_eq!(report(&d).1, ["the merge file kind (form, data file or data table)", "the redline method"]);
        d.opts = crate::fmt::DocOpts::default();
        d.opts.redline_char = '#';
        assert_eq!(report(&d).1, ["the redline method"]);
        let (f, lost) = report(&doc(vec![c(Code::Unknown { name: "x".into(), data: vec![0xD2, 0x0F, 9, 0, 1] }), El::Ch('y')]));
        assert!(f.ends_with(b"y") && !f.ends_with(&[1, b'y']) && lost == ["codes of other file formats"]);
    }

    /// Real 5.x files written and read again give the same codes.
    #[test]
    fn real_files_round_trip() {
        let dirs = ["/mnt/i/Claude Space/wp51", "I:\\Claude Space\\wp51"];
        let dir = dirs.into_iter().map(std::path::Path::new).find(|p| p.is_dir()).unwrap_or(std::path::Path::new("."));
        for name in ["PRINTER.TST", "KEYBRDS.WP", "KERN.TST", "JOB", "WP.LRS", "STANDARD.CRS", "STYLE/SUB", "STYLE/T", "test-out/issue2b/TABLE.WP5"] {
            let Ok(bytes) = std::fs::read(dir.join(name)).or_else(|_| std::fs::read(name)) else { continue };
            let a = read(&bytes).unwrap();
            let b = read(&write(&a)).unwrap();
            let skip = matches!(b.els.first(), Some(El::Code(Code::Fmt(Fmt::Paper(_))))) as usize;
            for (k, (x, y)) in a.els.iter().zip(&b.els[skip..]).enumerate() {
                assert_eq!(x, y, "{name}: element {k}\n{:?}\n{:?}", &a.els[k.saturating_sub(6)..(k + 4).min(a.els.len())], &b.els[(k + skip).saturating_sub(6)..(k + skip + 4).min(b.els.len())]);
            }
            assert_eq!(a.els.len() + skip, b.els.len(), "{name}");
            assert_eq!(a.init.font, b.init.font, "{name}");
        }
    }

    /// Writes sample files for a look with other programs:
    /// `cargo test --release wp5w_samples -- --ignored`.
    #[test]
    #[ignore]
    fn wp5w_samples() {
        let out = std::path::Path::new("test-out/wp5w");
        std::fs::create_dir_all(out).unwrap();
        std::fs::write(out.join("rich.wp5"), write(&rich())).unwrap();
        std::fs::write(out.join("table.wp5"), write(&table())).unwrap();
        // document initial codes and a summary
        let mut d = doc(text("Initial codes: margins 0.5 and 2 inches, left justified."));
        d.initial_codes = vec![c(Code::LRMargin { left: 600, right: 2400 }), c(Code::Just(Justify::Left))];
        (d.init.left, d.init.right, d.init.justify) = (600, 2400, Justify::Left);
        d.summary = Summary { descriptive_name: "Ein Name".into(), subject: "Betreff".into(), author: "Autorin".into(), typist: "T".into(), comments: "Ü".into(), ..Summary::default() };
        std::fs::write(out.join("initial.wp5"), write(&d)).unwrap();
        for (name, to) in [("I:\\Claude Space\\wp51\\PRINTER.TST", "printer.wp5"), ("I:\\Claude Space\\wp51\\KEYBRDS.WP", "keybrds.wp5"), ("test-out/issue2b/TABLE.WP5", "table5.wp5")] {
            if let Ok(b) = std::fs::read(name) {
                std::fs::write(out.join(to), write(&read(&b).unwrap())).unwrap();
            }
        }
    }
    #[test]
    fn password_protected_round_trip() {
        let mut d = Document::default();
        d.els = "Secret caf\u{e9} text".chars().map(El::Ch).collect();
        let plain = write(&d);
        d.password = Some("Sesame1".into());
        let file = write(&d);
        // header in clear with the check value, the rest different
        assert_eq!(file[..12], plain[..12]);
        assert_eq!(u16::from_be_bytes([file[12], file[13]]), crate::wp5::pw_key("SESAME1"));
        assert_ne!(file[16..], plain[16..]);
        assert!(crate::wp5::is_protected(&file) && !crate::wp5::is_protected(&plain));
        assert_eq!(read(&file).unwrap_err(), "Document is password protected");
        assert_eq!(crate::wp5::read_protected(&file, "wrong").unwrap_err(), "Incorrect password");
        // upper and lower case are the same password, as in 5.1
        let back = crate::wp5::read_protected(&file, "sesame1").unwrap();
        assert_eq!(back.plain_text(0, 99), "Secret caf\u{e9} text");
        assert_eq!(back.password.as_deref(), Some("sesame1"));
        // the check value: rotate right, XOR the character into the high byte
        assert_eq!(crate::wp5::pw_key("A"), 0x4100);
        assert_eq!(crate::wp5::pw_key("AB"), 0x2080 ^ 0x4200);
    }

    /// A whole function as it stands in a file.
    fn func(c: u8, sub: u8, pay: &[u8]) -> Vec<u8> {
        let ln = (pay.len() as u16 + 4).to_le_bytes();
        [&[c, sub][..], &ln, pay, &ln, &[sub, c]].concat()
    }

    /// The body of a written document, behind the paper size code.
    fn body(d: &Document) -> Vec<u8> {
        let f = write(d);
        let at = u32::from_le_bytes([f[4], f[5], f[6], f[7]]) as usize;
        f[at + 251..].to_vec()
    }

    /// A 5.1 file with this body and no prefix.
    fn file(body: &[u8]) -> Vec<u8> {
        [&[0xFF, b'W', b'P', b'C', 16, 0, 0, 0, 1, 10, 0, 1, 0, 0, 0, 0][..], body].concat()
    }

    /// Byte sequences from 5.1 files made by WordPerfect 6.2 (Save As
    /// WordPerfect 5.1/5.2) of documents typed there: we write the same,
    /// and read them as the codes that were typed.
    #[test]
    fn the_bytes_of_a_real_wordperfect() {
        let f = |x: Fmt| c(Code::Fmt(x));
        // hard tabs: left, centre, right, decimal (the flag byte)
        let b = body(&doc(vec![f(Fmt::HardTab(TabKind::Left)), f(Fmt::HardTab(TabKind::Center)), f(Fmt::HardTab(TabKind::Right)), f(Fmt::HardTab(TabKind::Decimal))]));
        assert_eq!([b[1], b[10], b[19], b[28]], [0x00, 0xC8, 0x48, 0x40]);
        let real = [0xC1, 0x00, 0x60, 0x09, 0x60, 0x09, 0x14, 0x00, 0xC1, b'a', 0xC1, 0xC8, 0x7C, 0x0B, 0xB8, 0x0B, 0x18, 0x00, 0xC1, b'b', 0x83, 0xC1, 0x48, 0x98, 0x0D, 0x10, 0x0E, 0x1D, 0x00, 0xC1, b'c', 0x83, 0xC1, 0x40, 0xF0, 0x0F, 0x68, 0x10, 0x22, 0x00, 0xC1, b'd', 0x83];
        assert_eq!(read(&file(&real)).unwrap().els, [f(Fmt::HardTab(TabKind::Left)), El::Ch('a'), f(Fmt::HardTab(TabKind::Center)), El::Ch('b'), f(Fmt::HardTab(TabKind::Right)), El::Ch('c'), f(Fmt::HardTab(TabKind::Decimal)), El::Ch('d')]);
        // a soft right tab is `4A`
        let tabs = TabSet { stops: vec![TabStop { pos: 2400, kind: TabKind::Right, dot_leader: true }], relative: false };
        let b = body(&doc(vec![c(Code::TabSet(tabs)), c(Code::Tab)]));
        assert_eq!(b[b.len() - 9..b.len() - 7], [0xC1, 0x5A]);

        // codes that are the same byte for byte (the values before are 0)
        let same: [(Fmt, Vec<u8>); 8] = [
            (Fmt::Color(67, 0, 0), func(0xD1, 0, &[0, 0, 0, 0xAB, 0, 0])),
            (Fmt::WrdLtr { word: Spacing::Percent(120), letter: Spacing::Percent(110) }, func(0xD3, 0x0A, &[0, 0, 0, 0, 0x6E, 0, 0x78, 0])),
            (Fmt::PtrCmnd("<27>e".into()), func(0xD9, 0, &[0, 0x1B, b'e'])),
            (Fmt::Kern(true), func(0xD9, 3, &[0, 1])),
            (Fmt::LeadingAdj { primary: 24, secondary: 24 }, func(0xD9, 5, &[0, 0, 0, 0, 0x18, 0, 0x18, 0])),
            (Fmt::JustLim { compress: 70, expand: 300 }, func(0xD3, 0x0B, &[0, 0, 0, 0, 0x46, 0, 0x2C, 1])),
            (Fmt::Adv(Adv::Right, 480), func(0xD3, 6, &[2, 0, 0, 0xE0, 1])),
            (Fmt::LnHeight(Some(300)), func(0xD0, 0, &[0, 0, 0x2C, 1])),
        ];
        for (x, bytes) in same {
            assert_eq!(body(&doc(vec![f(x.clone())])), bytes, "{x:?}");
            assert_eq!(read(&file(&bytes)).unwrap().els, [f(x)]);
        }
        // values before that 6.2 fills in: read only
        let hz = func(0xD0, 3, &[0x1C, 0, 0x1E, 0x0C]);
        assert_eq!(read(&file(&hz)).unwrap().els, [f(Fmt::HZone { left: 12, right: 5 })]);
        assert_eq!(body(&doc(vec![f(Fmt::HZone { left: 12, right: 5 })]))[6..8], [0x1E, 0x0C]);
        // line numbering: every 2nd line from 5, at 0.6", again on each
        // page, blank lines counted (A2), then not counted (E1)
        let ln = |count_blank, every, start| f(Fmt::LnNum(Some(crate::fmt::LineNum { count_blank, every, pos: 720, start, restart: true })));
        for (fl, x) in [(0xA2, ln(true, 2, 5)), (0xE1, ln(false, 1, 1))] {
            let start = if fl == 0xA2 { 5 } else { 1 };
            assert_eq!(read(&file(&func(0xD3, 5, &[0, 0xD0, 2, 1, 0, fl, 0xD0, 2, start, 0]))).unwrap().els, [x.clone()]);
            assert_eq!(body(&doc(vec![x]))[9..14], [fl, 0xD0, 2, start, 0]);
        }

        // footnotes: the text starts with the place of the number;
        // [New Ftn Num:5] holds 4; a note numbered with a character
        let note = |t: &str, kind| c(Code::Note { kind, els: text(t) });
        let foot = |fl: u8, n: u8, t: &str| func(0xD6, 0, &[&[fl, n, 0, 0, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x8D][..], t.as_bytes()].concat());
        let endn = |fl: u8, n: u8, t: &str| func(0xD6, 1, &[&[fl, n, 0, 0, 0, 0, 0, 0x8D][..], t.as_bytes()].concat());
        let place = func(0xD7, 5, &[0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let real = [foot(0, 1, "note one"), func(0xD3, 2, &[1, 0, 4, 0]), foot(0, 5, "note two"), endn(0, 1, "endnote one"), func(0xD3, 3, &[1, 0, 8, 0]), endn(0, 9, "endnote two"), place, vec![0x0C], func(0xD3, 3, &[1, 0, 0, 0])].concat();
        let els = vec![note("note one", NoteKind::Foot), f(Fmt::NoteNum { end: false, n: 5 }), note("note two", NoteKind::Foot), note("endnote one", NoteKind::End), f(Fmt::NoteNum { end: true, n: 9 }), note("endnote two", NoteKind::End), f(Fmt::EndPlace), c(Code::HPg), f(Fmt::NoteNum { end: true, n: 1 })];
        assert_eq!(read(&file(&real)).unwrap().els, els);
        // (the last code: 6.2 writes the 1 that stood before the first
        // [New End Num], we the number of the endnote before)
        let b = body(&doc(els));
        assert_eq!(b[..b.len() - 12], real[..real.len() - 12]);
        assert_eq!(b[b.len() - 12..], func(0xD3, 3, &[9, 0, 0, 0]));

        // [Ftn Opt]: 0.2" between notes, 0.75" kept together, numbers
        // start again on each page, a "continued" message, notes below
        // the text, a 2-inch line; then numbered with the character *
        let mut o = crate::notes::NoteOpts::new(false);
        (o.between, o.keep, o.per_page, o.continued, o.bottom) = (240, 900, true, true, false);
        o.text_style = "[SUPRSCPT][Note Num][suprscpt]".into();
        o.note_style = "     [SUPRSCPT][Note Num][suprscpt]".into();
        let new = |fl: u8, chars: &[u8]| {
            let mut v = vec![0u8; 78];
            v[..7].copy_from_slice(&[0, 1, 0xF0, 0, 0x84, 3, fl]);
            v[7..7 + chars.len()].copy_from_slice(chars);
            v[18..25].copy_from_slice(&[0xC3, 5, 0xC3, 0x8D, 0xC4, 5, 0xC4]);
            v[38..50].copy_from_slice(&[b' ', b' ', b' ', b' ', b' ', 0xC3, 5, 0xC3, 0x8D, 0xC4, 5, 0xC4]);
            v
        };
        let real = func(0xD2, 3, &[new(0x2C, &[]), new(0x2C, &[])].concat());
        assert_eq!(read(&file(&real)).unwrap().els, [f(Fmt::NoteOpt(Box::new(o.clone())))]);
        assert_eq!(body(&doc(vec![f(Fmt::NoteOpt(Box::new(o.clone())))]))[4 + 78..4 + 156], new(0x2C, &[]));
        (o.method, o.chars) = (2, "*".into());
        let real = [func(0xD2, 3, &[new(0x2C, &[]), new(0x2D, &[1, 0x2A, 0])].concat()), foot(0x81, 0x2A, "a"), foot(0x82, 0x2A, "b")].concat();
        let els = vec![f(Fmt::NoteOpt(Box::new(o))), note("a", NoteKind::Foot), note("b", NoteKind::Foot)];
        assert_eq!(read(&file(&real)).unwrap().els, els);
        assert_eq!(body(&doc(els))[164..], real[164..]);
        // endnotes numbered with letters: flags 02, the note has its letter
        let mut o = crate::notes::NoteOpts::new(true);
        o.method = 1;
        let b = body(&doc(vec![f(Fmt::NoteOpt(Box::new(o))), note("x", NoteKind::End)]));
        assert_eq!((b[4 + 78 + 6], &b[164..]), (2, &endn(0x81, b'a', "x")[..]));

        // a note as 6.2 writes it for a 5.1 file it has read: the style
        // of the number is in the note
        let six = [func(0xD6, 0, &[&[0, 1, 0, 0, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xC3, 5, 0xC3, b' ', b' ', b' ', b' ', b' ', 0x8D, 0xC4, 5, 0xC4][..], b"First"].concat()), func(0xD6, 1, &[&[0, 1, 0, 0, 0, 0, 0, 0xC3, 5, 0xC3, 0x8D, b'.', 0xC4, 5, 0xC4][..], b"An end"].concat())].concat();
        assert_eq!(read(&file(&six)).unwrap().els, [note("First", NoteKind::Foot), note("An end", NoteKind::End)]);

        // table of authorities: the section counts from 0, a byte, the
        // short form; a new box number holds the number before
        let b = body(&doc(vec![c(Code::Mark(Mark::ToA { section: 2, short: "Roe".into(), full: "Roe v. Wade".into() })), c(Code::BoxNewNum(crate::gfx::BoxKind::Figure, 6))]));
        assert_eq!(b, [func(0xD7, 4, b"\x01\x00Roe\x00Roe v. Wade"), func(0xD3, 0x0C, &[0, 0, 0xA0, 0])].concat());
    }

    /// The password of a real file: `sesame`, typed in WordPerfect 6.2.
    #[test]
    fn password_of_a_real_wordperfect() {
        use crate::wp5::{pw_crypt, pw_stored, read_protected};
        // header bytes 12–13, and the first bytes behind the header
        assert_eq!(pw_stored("sesame"), [0x7F, 0x68]);
        assert_eq!(pw_stored("Pass123"), [0x2A, 0x58]);
        let mut f = file(&[0xFB, 0xFF, 0x05, 0x00, 0x32, 0x00, 0x53, 0x01, 0x00, 0x00, 0x0C, 0x00, 0x5A, 0x00, 0x00, 0x00]);
        pw_crypt(&mut f, "sesame");
        assert_eq!(f[16..], [0xAF, 0xB2, 0x5F, 0x4B, 0x74, 0x49, 0x0D, 0x4A, 0x5C, 0x51, 0x50, 0x57, 0x1A, 0x51, 0x46, 0x57]);
        // only the first 23 characters count
        assert_eq!(pw_stored("abcdefghijklmnopqrstuvwx90"), [0x8B, 0x15]);
        assert_eq!(pw_stored("abcdefghijklmnopqrstuvw"), [0x8B, 0x15]);
        let mut d = doc(text("x"));
        d.password = Some("abcdefghijklmnopqrstuvwx90".into());
        assert!(read_protected(&write(&d), "ABCDEFGHIJKLMNOPQRSTUVW").is_ok());
    }

    /// Feature-group files for a look in a real WordPerfect (Reveal
    /// Codes): `cargo test --release wp5w_verify -- --ignored`.
    #[test]
    #[ignore]
    fn wp5w_verify() {
        use crate::fmt::{LineNum, Paper};
        let out = std::path::Path::new("test-out/v51");
        std::fs::create_dir_all(out).unwrap();
        let save = |name: &str, d: &Document| std::fs::write(out.join(name), write(d)).unwrap();
        let line = |els: &mut Vec<El>, s: &str| {
            els.extend(text(s));
            els.push(c(Code::HRt));
        };
        let f = |x: Fmt| c(Code::Fmt(x));
        // characters
        let mut e = vec![];
        line(&mut e, "Latin: äöüß ÄÖÜ é è ê ë ç ñ å ø æ œ Š ž ł ő ű ğ ş ı");
        line(&mut e, "Greek: α β γ δ ε Ω Σ π μ λ");
        line(&mut e, "Cyrillic: Привет мир Жук");
        line(&mut e, "Typographic: “quoted” ‘single’ – — … • § ¶ © ® ™ £ ¥ ¢ ½ ¼ ° ± × ÷ « »");
        line(&mut e, "Math: ≤ ≥ ≠ ∞ ∑ √ ∫ ≈ → ← ↑ ↓");
        line(&mut e, "Box: ─ │ ┌ ┐ └ ┘ ═ ║ █ ░");
        line(&mut e, "Hebrew: א ב ג");
        e.extend(text("hard"));
        e.push(c(Code::HardSpace));
        e.extend(text("space soft"));
        e.push(c(Code::SoftHyphen));
        e.extend(text("hyphen hard"));
        e.push(c(Code::HardHyphen));
        e.extend(text("hyphen typed-hyphen q\u{303} over"));
        e.push(f(Fmt::Ovrstk("o/".into())));
        e.push(c(Code::HRt));
        save("O1.WP5", &doc(e));
        // attributes and fonts
        let mut e = vec![];
        for a in ATTRS {
            e.push(c(Code::AttrOn(a)));
            e.extend(text(a.mnemonic()));
            e.push(c(Code::AttrOff(a)));
            e.push(c(Code::HRt));
        }
        e.push(c(Code::Font(FontSpec { name: "Helvetica".into(), size_cpt: 1400 })));
        line(&mut e, "Helvetica 14");
        e.push(c(Code::Font(FontSpec { name: "Times Roman Bold".into(), size_cpt: 1000 })));
        line(&mut e, "Times bold 10");
        e.push(c(Code::Font(FontSpec { name: "Courier 10cpi".into(), size_cpt: 1200 })));
        line(&mut e, "Courier 12");
        save("O2.WP5", &doc(e));
        // line format
        let tabs = TabSet { stops: vec![TabStop { pos: 600, kind: TabKind::Left, dot_leader: false }, TabStop { pos: 2400, kind: TabKind::Decimal, dot_leader: true }, TabStop { pos: 3600, kind: TabKind::Center, dot_leader: false }, TabStop { pos: 4800, kind: TabKind::Right, dot_leader: false }], relative: true };
        let abs = TabSet { stops: vec![TabStop { pos: 2400, kind: TabKind::Left, dot_leader: false }, TabStop { pos: 6000, kind: TabKind::Right, dot_leader: true }], relative: false };
        let mut e = vec![c(Code::LRMargin { left: 1800, right: 900 }), c(Code::Just(Justify::Left)), c(Code::LineSpacing(150)), c(Code::TabSet(tabs))];
        e.push(c(Code::Tab));
        e.extend(text("a"));
        e.push(c(Code::Tab));
        e.extend(text("1.5"));
        e.push(c(Code::Tab));
        e.extend(text("mid"));
        e.push(c(Code::Tab));
        line(&mut e, "right");
        e.push(c(Code::Indent));
        line(&mut e, "indented");
        e.push(c(Code::DblIndent));
        line(&mut e, "both");
        e.extend([c(Code::Indent), c(Code::MarRel)]);
        line(&mut e, "hanging");
        e.push(c(Code::Center));
        line(&mut e, "centre");
        e.push(c(Code::FlushRight));
        line(&mut e, "flush");
        e.extend(text("left"));
        e.push(c(Code::FlushRightDot));
        line(&mut e, "dots");
        e.extend(text("left"));
        e.push(c(Code::Center));
        e.extend(text("mid"));
        e.push(c(Code::FlushRight));
        line(&mut e, "right");
        e.push(c(Code::TabSet(abs)));
        e.push(c(Code::Tab));
        e.extend(text("abs"));
        e.push(c(Code::Tab));
        line(&mut e, "tab");
        e.extend([f(Fmt::HardTab(TabKind::Left)), El::Ch('a'), f(Fmt::HardTab(TabKind::Center)), El::Ch('b'), f(Fmt::HardTab(TabKind::Right)), El::Ch('c'), f(Fmt::HardTab(TabKind::Decimal)), El::Ch('d'), f(Fmt::DecTab), El::Ch('e'), c(Code::HRt)]);
        for j in [Justify::Center, Justify::Right, Justify::Full, Justify::Left] {
            e.push(c(Code::Just(j)));
            line(&mut e, "justified");
        }
        e.extend([c(Code::LineSpacing(200)), f(Fmt::LnHeight(Some(300))), f(Fmt::LnHeight(None)), f(Fmt::HZone { left: 10, right: 4 }), c(Code::Hyphenation(true)), c(Code::Hyphenation(false)), f(Fmt::JustLim { compress: 60, expand: 400 }), f(Fmt::WrdLtr { word: Spacing::Percent(120), letter: Spacing::Percent(110) }), f(Fmt::Kern(true)), f(Fmt::Kern(false))]);
        e.extend([f(Fmt::LeadingAdj { primary: 20, secondary: 40 }), f(Fmt::Undrln { spaces: true, tabs: true }), f(Fmt::DecAlign { dec: ',', thou: '.' }), f(Fmt::Lang("DE".into())), f(Fmt::LnNum(Some(LineNum { count_blank: true, every: 2, pos: 720, start: 5, restart: true }))), f(Fmt::LnNum(None)), f(Fmt::Bline(true))]);
        e.extend([f(Fmt::Adv(Adv::Up, 120)), f(Fmt::Adv(Adv::Down, 240)), f(Fmt::Adv(Adv::Left, 360)), f(Fmt::Adv(Adv::Right, 480)), f(Fmt::Adv(Adv::ToLine, 6000)), f(Fmt::Adv(Adv::ToPos, 3600)), f(Fmt::PtrCmnd("<27>E".into())), f(Fmt::ISRt), f(Fmt::CancelHyph)]);
        line(&mut e, "end");
        save("O3.WP5", &doc(e));
        // page format
        let mut e = vec![f(Fmt::Paper(Paper { w: 9921, h: 14031, ty: "Standard".into(), labels: None })), c(Code::TBMargin { top: 600, bottom: 1500 }), c(Code::CenterPage), c(Code::PageNumberPos(6)), f(Fmt::PgNumStyle("Page \u{2}".into()))];
        e.push(c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: [vec![c(Code::Center)], text("Header A page \u{2}")].concat() }));
        e.push(c(Code::HeadFoot { which: 1, occ: Occurrence::Odd, els: text("Header B odd") }));
        e.push(c(Code::HeadFoot { which: 2, occ: Occurrence::Even, els: [text("Footer A "), vec![c(Code::AttrOn(Attr::Bold))], text("even"), vec![c(Code::AttrOff(Attr::Bold)), c(Code::HRt)], text("line 2")].concat() }));
        e.push(c(Code::HeadFoot { which: 3, occ: Occurrence::Every, els: text("Footer B") }));
        line(&mut e, "page one");
        e.extend([f(Fmt::CndlEop(4)), f(Fmt::BlockPro(true))]);
        line(&mut e, "protected");
        e.extend([f(Fmt::BlockPro(false)), c(Code::WidowOrphan(true)), c(Code::HPg), c(Code::Suppress(5)), c(Code::PageNumber(7)), f(Fmt::Force { odd: true })]);
        line(&mut e, "page two");
        e.extend([c(Code::HPg), f(Fmt::PgNumRoman(3)), c(Code::PageNumberPos(0)), c(Code::HeadFoot { which: 0, occ: Occurrence::Discontinue, els: vec![] }), c(Code::WidowOrphan(false)), f(Fmt::InsertPgNum("\u{2}".into()))]);
        line(&mut e, "page three");
        save("O4.WP5", &doc(e));
        // notes
        let mut e = text("Text");
        e.push(c(Code::Note { kind: NoteKind::Foot, els: [text("First "), vec![c(Code::AttrOn(Attr::Underline))], text("note"), vec![c(Code::AttrOff(Attr::Underline))]].concat() }));
        e.extend(text(" more"));
        e.push(c(Code::Note { kind: NoteKind::End, els: text("An endnote") }));
        e.extend(text(" and"));
        e.push(c(Code::Note { kind: NoteKind::Foot, els: [text("Second note"), vec![c(Code::HRt)], text("with two lines")].concat() }));
        e.push(c(Code::HRt));
        save("O5.WP5", &doc(e));
        save("O6.WP5", &table());
        // columns, lines, boxes
        use crate::gfx::*;
        let mut e = vec![c(Code::GLine(GLine { vertical: false, halign: 3, x: 0, valign: 0, y: 0, length: 7800, width: 16, gray: 100, ..GLine::new(false, 0) })), c(Code::HRt), c(Code::GLine(GLine { vertical: false, halign: 2, x: 0, valign: 0, y: 0, length: 3600, width: 60, gray: 50, ..GLine::new(false, 0) })), c(Code::HRt), c(Code::GLine(GLine { vertical: true, halign: 0, x: 0, valign: 0, y: 0, length: 0, width: 16, gray: 100, ..GLine::new(false, 0) }))];
        let mut b = GBox::new(BoxKind::Text);
        b.text = text("Text in a box");
        b.caption = [vec![c(Code::BoxNum)], text(" caption")].concat();
        b.width = 3000;
        e.push(c(Code::GBox(Box::new(b))));
        let mut b = GBox::new(BoxKind::Figure);
        b.width = 2400;
        b.height = 1800;
        b.auto = 0;
        b.hpos = HPos::Left;
        e.push(c(Code::GBox(Box::new(b))));
        let mut b = GBox::new(BoxKind::Equation);
        b.equation = "x = {a + b} over c".into();
        e.push(c(Code::GBox(Box::new(b))));
        let mut b = GBox::new(BoxKind::User);
        b.anchor = Anchor::Page;
        b.vpos = VPos::Bottom;
        b.hpos = HPos::Center;
        b.text = text("user box");
        b.contents = Contents::Text;
        e.push(c(Code::GBox(Box::new(b))));
        e.push(c(Code::BoxNewNum(BoxKind::Figure, 5)));
        e.push(c(Code::BoxOpt(Box::new(BoxOpts::default_for(BoxKind::Figure)))));
        line(&mut e, "after boxes");
        e.extend([c(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), c(Code::ColOn)]);
        line(&mut e, "column one");
        e.push(c(Code::HPg));
        line(&mut e, "column two");
        e.push(c(Code::ColOff));
        e.extend([c(Code::ColDef { kind: ColKind::Parallel, cols: vec![(1200, 3000), (3600, 6000), (6600, 9000)] }), c(Code::ColOn)]);
        e.extend(text("p1"));
        e.push(c(Code::HPg));
        e.extend(text("p2"));
        e.push(c(Code::HPg));
        e.extend(text("p3"));
        e.push(c(Code::ColOff));
        line(&mut e, "after columns");
        save("O7.WP5", &doc(e));
        // date, merge, mark text, comments, outline, math
        let mut e = vec![c(Code::DateCode("3 1, 4".into())), c(Code::HRt), c(Code::Comment("A comment\nsecond line".into()))];
        for m in ["FIELD", "END FIELD", "END RECORD", "DATE", "NEXT RECORD", "IF", "END IF", "KEYBOARD", "PAGE OFF", "COMMENT"] {
            e.push(c(Code::Merge(m.into())));
            if matches!(m, "FIELD" | "IF" | "COMMENT") {
                e.extend(text("1~"));
            }
        }
        e.push(c(Code::HRt));
        e.extend([c(Code::Mark(Mark::Begin { list: false, n: 2 }))]);
        e.extend(text("Heading"));
        e.extend([c(Code::Mark(Mark::End { list: false, n: 2 })), c(Code::Mark(Mark::Begin { list: true, n: 3 }))]);
        e.extend(text("listed"));
        e.extend([c(Code::Mark(Mark::End { list: true, n: 3 })), c(Code::Mark(Mark::Index { heading: "Apples".into(), sub: "red".into() })), c(Code::Mark(Mark::ToA { section: 2, short: "Roe".into(), full: "Roe v. Wade".into() })), c(Code::Mark(Mark::ToA { section: 0, short: "Roe".into(), full: String::new() }))]);
        e.extend([c(Code::Mark(Mark::Target { name: "TGT".into() })), c(Code::Mark(Mark::Ref { name: "TGT".into(), kind: 0, text: "?".into() })), c(Code::Mark(Mark::Ref { name: "TGT".into(), kind: 2, text: "?".into() })), c(Code::Mark(Mark::Subdoc("CHAP1.WP".into()))), c(Code::HRt)]);
        e.extend([c(Code::Mark(Mark::DefToc { levels: 3, wrap_last: false, styles: [4, 3, 2, 1, 0] })), c(Code::Mark(Mark::EndDef)), c(Code::Mark(Mark::DefList { n: 3, style: 2 })), c(Code::Mark(Mark::EndDef)), c(Code::Mark(Mark::DefIndex { style: 1, concordance: "CONC.WP".into() })), c(Code::Mark(Mark::EndDef)), c(Code::Mark(Mark::DefToA { section: 2, dots: true, underline: false, blank: true })), c(Code::Mark(Mark::EndDef)), c(Code::HRt)]);
        e.extend([c(Code::Outline(true)), c(Code::Outline(false)), c(Code::Math(true)), c(Code::MathOp('+')), c(Code::MathOp('=')), c(Code::MathOp('*')), c(Code::MathOp('t')), c(Code::MathOp('T')), c(Code::MathOp('N')), c(Code::MathOp('!')), c(Code::Math(false))]);
        line(&mut e, "end");
        save("O8.WP5", &doc(e));
        // summary and initial codes
        let mut d = doc(text("Initial codes: margins 0.5 and 2 inches, left justified."));
        d.initial_codes = vec![c(Code::LRMargin { left: 600, right: 2400 }), c(Code::Just(Justify::Left)), c(Code::LineSpacing(200))];
        (d.init.left, d.init.right, d.init.justify, d.init.line_spacing) = (600, 2400, Justify::Left, 200);
        d.init.font = FontSpec { name: "Times Roman".into(), size_cpt: 1000 };
        d.summary = Summary { descriptive_name: "A name".into(), subject: "The subject".into(), author: "An author".into(), typist: "T".into(), comments: "An abstract".into(), ..Summary::default() };
        save("O9.WP5", &d);
        // the newest codes
        let mut e = vec![f(Fmt::Color(67, 0, 0))];
        e.extend(text("red "));
        e.push(f(Fmt::Color(50, 20, 10)));
        e.extend(text("mixed "));
        e.push(f(Fmt::Color(0, 0, 0)));
        e.extend([f(Fmt::NoteNum { end: false, n: 5 }), f(Fmt::NoteNum { end: true, n: 9 })]);
        let mut o = crate::notes::NoteOpts::new(false);
        (o.within, o.between, o.keep, o.method, o.per_page, o.line, o.continued, o.bottom) = (200, 120, 900, 2, true, 2, true, false);
        o.chars = "*+".into();
        e.push(f(Fmt::NoteOpt(Box::new(o))));
        let mut o = crate::notes::NoteOpts::new(true);
        o.method = 1;
        e.push(f(Fmt::NoteOpt(Box::new(o))));
        e.push(c(Code::Note { kind: NoteKind::Foot, els: text("note") }));
        e.push(c(Code::Note { kind: NoteKind::End, els: text("endnote") }));
        e.extend([c(Code::HRt), f(Fmt::EndPlace)]);
        line(&mut e, "end");
        save("OA.WP5", &doc(e));
    }
}
