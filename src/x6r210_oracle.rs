//! The layout and print oracle of round 2.0.10 (X6): random ordinary
//! documents and a digest of how they are laid out and printed.  The same
//! file was compiled into the 2.0.9 tree (a66737f) to write the reference
//! digests in `x6r210_oracle.txt`; `x6r210_tests.rs` recomputes them.
//!
//! Ordinary: Full, Left, Center and Right justification, hyphenation with
//! soft hyphens and automatic, all tab kinds, indents, fonts and
//! attributes within lines, tables, newspaper and parallel columns,
//! headers, footers and notes.  No dot leaders, no Advance codes; a
//! document with a centred or flush right text that wraps is left out.
#![allow(dead_code)]

use crate::doc::*;
use crate::layout::{layout, LineEnd, Metrics};

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() >> 11) as usize % n.max(1)
    }
    pub fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

/// Proportional widths by character, font name and size.
pub struct Prop;
impl Metrics for Prop {
    fn width(&self, f: &FontSpec, s: u32, ch: char) -> i32 {
        let w = match ch {
            '.' | ',' | '\'' => 50,
            ' ' => 60,
            'i' | 'l' | 'j' => 56,
            't' | 'f' | 'r' | '1' | '-' => 66,
            'm' | 'W' | 'M' => 178,
            'w' => 144,
            'A'..='Z' => 140,
            '0'..='9' => 100,
            _ => 100,
        };
        let k = if f.name.starts_with('H') { 108 } else { 100 };
        w * k / 100 * s as i32 / 1200
    }
}

const WORDS: [&str; 40] = [
    "a", "of", "the", "thank", "well-known", "information", "Mississippi", "co", "operation", "x", "WWWM", "lit", "remarkable", "it", "consequently",
    "Maria", "and", "to", "in", "is", "that", "for", "internationalization", "understanding", "department", "I", "responsibility", "12,345.67", "(see", "below).",
    "letter", "paragraph", "Tuesday,", "question?", "extraordinary", "we", "development", "organization", "by", "necessarily",
];

fn c(x: Code) -> El {
    El::Code(x)
}

fn word(r: &mut Rng, out: &mut Vec<El>, soft: usize) {
    let w: Vec<char> = WORDS[r.below(WORDS.len())].chars().collect();
    let mut cuts = vec![];
    if soft > 0 && w.len() > 3 && r.one_in(soft) {
        cuts.push(1 + r.below(w.len() - 2));
        if w.len() > 7 && r.one_in(2) {
            cuts.push(1 + r.below(w.len() - 2));
        }
    }
    for (k, ch) in w.iter().enumerate() {
        if cuts.contains(&k) {
            out.push(c(Code::SoftHyphen));
        }
        out.push(El::Ch(*ch));
    }
}

struct Gen {
    prop: bool,
    soft: usize,
    fonts: bool,
    tabs: usize,
    attrs: bool,
}

fn font(r: &mut Rng, prop: bool) -> FontSpec {
    if prop {
        FontSpec { name: ["Times", "Helv"][r.below(2)].into(), size_cpt: [900, 1000, 1200, 1200, 1400, 1800][r.below(6)] }
    } else {
        FontSpec { name: "Courier New".into(), size_cpt: [1000, 1200, 1200, 1200, 1500][r.below(5)] }
    }
}

/// Words with what a line can hold; no line end.
fn text(r: &mut Rng, g: &Gen, n: usize, out: &mut Vec<El>) {
    let mut open: Vec<Attr> = vec![];
    for w in 0..n {
        if w > 0 {
            match r.below(60) {
                0 => out.extend([El::Ch(' '), El::Ch(' ')]),
                1 => out.push(c(Code::HardSpace)),
                2 if g.tabs > 0 => out.push(c(Code::Tab)),
                3 => out.push(c(Code::HardHyphen)),
                _ => out.push(El::Ch(' ')),
            }
            if g.tabs > 1 && r.one_in(g.tabs * 3) {
                out.push(c(Code::Tab));
            }
        }
        if g.fonts && r.one_in(18) {
            out.push(c(Code::Font(font(r, g.prop))));
        }
        if g.attrs && r.one_in(14) {
            if let Some(a) = open.pop() {
                out.push(c(Code::AttrOff(a)));
            } else {
                let a = [Attr::Bold, Attr::Underline, Attr::Italic, Attr::Large, Attr::Small, Attr::Superscript, Attr::VeryLarge, Attr::Fine][r.below(8)];
                out.push(c(Code::AttrOn(a)));
                open.push(a);
            }
        }
        word(r, out, g.soft);
    }
    while let Some(a) = open.pop() {
        out.push(c(Code::AttrOff(a)));
    }
}

fn paragraph(r: &mut Rng, g: &Gen, out: &mut Vec<El>, short: bool) {
    match r.below(14) {
        0 => out.push(c(Code::Tab)),
        1 => out.push(c(Code::Indent)),
        2 => out.push(c(Code::DblIndent)),
        3 => out.extend([c(Code::Indent), c(Code::MarRel)]),
        4 => out.extend([c(Code::Tab), c(Code::Tab)]),
        _ => {}
    }
    let n = if short { 1 + r.below(6) } else { 1 + r.below(90) };
    text(r, g, n, out);
}

fn tabset(r: &mut Rng) -> TabSet {
    let mut stops = vec![];
    let mut p = -600 + 300 * r.below(4) as i32;
    while p < 9000 {
        let kind = match r.below(8) {
            0 => TabKind::Right,
            1 => TabKind::Center,
            2 => TabKind::Decimal,
            _ => TabKind::Left,
        };
        stops.push(TabStop { pos: p, kind, dot_leader: false });
        p += 300 * (1 + r.below(8) as i32);
    }
    TabSet { stops, relative: r.one_in(2) }
}

/// A line "label <tab> value <tab> 12.50".
fn tab_line(r: &mut Rng, g: &Gen, out: &mut Vec<El>) {
    let n = 1 + r.below(4);
    for k in 0..n {
        if k > 0 || r.one_in(2) {
            match r.below(12) {
                0 => out.push(c(Code::Fmt(crate::fmt::Fmt::HardTab(TabKind::Right)))),
                1 => out.push(c(Code::Fmt(crate::fmt::Fmt::HardTab(TabKind::Decimal)))),
                2 => out.push(c(Code::Fmt(crate::fmt::Fmt::HardTab(TabKind::Center)))),
                3 => out.push(c(Code::Fmt(crate::fmt::Fmt::DecTab))),
                _ => out.push(c(Code::Tab)),
            }
        }
        let m = if r.one_in(6) { 3 + r.below(25) } else { 1 + r.below(3) };
        text(r, g, m, out);
    }
}

fn body(r: &mut Rng, g: &Gen, out: &mut Vec<El>, n: usize, nested: bool, width: i32) {
    for _ in 0..n {
        match r.below(100) {
            0..=1 => out.push(c(Code::Just([Justify::Left, Justify::Center, Justify::Right, Justify::Full, Justify::Full, Justify::FullAll][r.below(6)]))),
            2 => out.push(c(Code::LineSpacing([100, 150, 200, 100][r.below(4)]))),
            3 if !nested => {
                let (l, rr) = ([600, 1200, 1800, 2400][r.below(4)], [600, 1200, 1800, 3000][r.below(4)]);
                out.push(c(Code::LRMargin { left: l, right: rr }));
            }
            4 => out.push(c(Code::Hyphenation(r.one_in(2)))),
            5 => out.push(c(Code::TabSet(if r.one_in(3) { TabSet::default_tabs() } else { tabset(r) }))),
            6 => out.push(c(Code::Fmt(crate::fmt::Fmt::JustLim { compress: [60, 60, 0, 80, 100][r.below(5)], expand: [400, 400, 120, 999][r.below(4)] }))),
            7 => out.push(c(Code::Fmt(crate::fmt::Fmt::HZone { left: [10, 4, 20][r.below(3)], right: 4 }))),
            8 if !nested => out.push(c(Code::WidowOrphan(r.one_in(2)))),
            9 if !nested && r.one_in(3) => out.push(c(Code::HPg)),
            10 if !nested => {
                let mut els = vec![];
                let n_ = 1 + r.below(30);
                text(r, g, n_, &mut els);
                out.push(c(Code::Note { kind: if r.one_in(5) { NoteKind::End } else { NoteKind::Foot }, els }));
            }
            11 if !nested => out.push(c(Code::Fmt(crate::fmt::Fmt::CndlEop(2 + r.below(5) as u32)))),
            12 if g.fonts => out.push(c(Code::Font(font(r, g.prop)))),
            13 if !nested => out.push(c(Code::Fmt(crate::fmt::Fmt::LnHeight(if r.one_in(2) { None } else { Some(240 + 40 * r.below(4) as i32) })))),
            _ => {}
        }
        match r.below(40) {
            // a short centred heading, a short flush right
            0 => {
                out.push(c(Code::Center));
                let n_ = 1 + r.below(3);
                text(r, g, n_, out);
            }
            1 => {
                let n_ = r.below(3);
                text(r, g, n_, out);
                out.push(c(Code::FlushRight));
                let n_ = 1 + r.below(2);
                text(r, g, n_, out);
            }
            2..=5 if g.tabs > 0 => tab_line(r, g, out),
            6 if !nested => {
                // a table
                let (rows, cols) = (1 + r.below(5), 1 + r.below(5));
                let cells: Vec<Vec<Vec<El>>> = (0..rows)
                    .map(|_| {
                        (0..cols)
                            .map(|_| {
                                let mut v = vec![];
                                if r.one_in(8) {
                                    v.push(c(Code::Just([Justify::Left, Justify::Center, Justify::Right, Justify::Full][r.below(4)])));
                                }
                                let paras = 1 + r.below(2);
                                for p in 0..paras {
                                    if p > 0 {
                                        v.push(c(Code::HRt));
                                    }
                                    if r.one_in(10) && g.tabs > 0 {
                                        tab_line(r, g, &mut v);
                                    } else {
                                        let n_ = r.below(14);
                                        text(r, g, n_, &mut v);
                                    }
                                }
                                v
                            })
                            .collect()
                    })
                    .collect();
                out.extend(crate::tables::tblops::table_of(cells, width, None));
                continue;
            }
            7 if !nested => {
                // text columns
                let n = 2 + r.below(3);
                let kind = [ColKind::Newspaper, ColKind::Newspaper, ColKind::Parallel, ColKind::ParallelProtect][r.below(4)];
                let cols = crate::columns::even_columns(n, 600, 1200, 1200 + width);
                out.push(c(Code::ColDef { kind, cols }));
                out.push(c(Code::ColOn));
                if kind.newspaper() {
                    let nb = 2 + r.below(12);
                    body(r, g, out, nb, true, width / n as i32);
                } else {
                    for grp in 0..1 + r.below(4) {
                        for col in 0..n {
                            if grp + col > 0 {
                                out.push(c(Code::HPg));
                            }
                            let sh = r.one_in(2);
                            paragraph(r, g, out, sh);
                            if r.one_in(4) {
                                out.push(c(Code::HRt));
                                paragraph(r, g, out, true);
                            }
                        }
                    }
                }
                out.push(c(Code::ColOff));
                continue;
            }
            8 => {}
            _ => {
                let sh = r.one_in(4);
                paragraph(r, g, out, sh);
            }
        }
        out.push(c(Code::HRt));
    }
}

/// Document `seed`: proportional widths (`Prop`) for an even seed,
/// monospaced (`MonoMetrics`) for an odd one.
pub fn doc(seed: u64) -> Document {
    let prop = seed % 2 == 0;
    let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..4 {
        r.next();
    }
    let mut d = Document::new();
    d.init.page_width = 10200;
    d.init.page_height = 13200;
    d.init.left = [1200, 1200, 600, 1800][r.below(4)];
    d.init.right = [1200, 1200, 600, 2400][r.below(4)];
    d.init.top = 1200;
    d.init.bottom = [1200, 1200, 600][r.below(3)];
    d.init.justify = [Justify::Full, Justify::Full, Justify::Full, Justify::Left, Justify::Left, Justify::FullAll, Justify::Center, Justify::Right][r.below(8)];
    d.init.font = if prop { FontSpec { name: "Times".into(), size_cpt: [1200, 1000, 1400][r.below(3)] } } else { FontSpec { name: "Courier New".into(), size_cpt: [1200, 1200, 1000][r.below(3)] } };
    d.init.line_spacing = [100, 100, 100, 150, 200][r.below(5)];
    if r.one_in(4) {
        d.init.tabs = tabset(&mut r);
    }
    let g = Gen { prop, soft: [0, 0, 12, 4, 2][r.below(5)], fonts: r.one_in(3), tabs: [0, 1, 1, 2][r.below(4)], attrs: !r.one_in(3) };
    let mut els = vec![];
    if r.one_in(3) {
        els.push(c(Code::Hyphenation(true)));
    }
    for which in 0..4u8 {
        if r.one_in(5) {
            let mut h = vec![];
            for l in 0..1 + r.below(2) {
                if l > 0 {
                    h.push(c(Code::HRt));
                }
                let n_ = 1 + r.below(if l == 0 { 30 } else { 5 });
                text(&mut r, &g, n_, &mut h);
            }
            els.push(c(Code::HeadFoot { which, occ: [Occurrence::Every, Occurrence::Every, Occurrence::Odd, Occurrence::Even][r.below(4)], els: h }));
        }
    }
    let width = d.init.page_width - d.init.left - d.init.right;
    let big = r.one_in(6);
    let n = 2 + r.below(if big { 60 } else { 14 });
    body(&mut r, &g, &mut els, n, false, width);
    d.els = els;
    d
}

pub fn metrics(seed: u64) -> &'static dyn Metrics {
    if seed % 2 == 0 { &Prop } else { &crate::layout::MonoMetrics }
}

#[derive(Clone, Copy)]
pub struct Fnv(pub u64);
impl Fnv {
    pub fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }
    pub fn add(&mut self, v: i64) {
        for b in v.to_le_bytes() {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
    pub fn short(&self) -> u16 {
        (self.0 ^ (self.0 >> 16) ^ (self.0 >> 32) ^ (self.0 >> 48)) as u16
    }
}

/// What a line is, for the classes of differences against 2.0.9 that are
/// allowed (`x6r210_tests`): computed from the document and the line
/// breaks alone, so the same in both trees.
pub const K_FULL: u16 = 1; // Full or Full (all lines) where the line's text starts
pub const K_SOFT: u16 = 2; // the line wraps
pub const K_AUTO_HYPH: u16 = 4; // ends in a word hyphenated by the program
pub const K_FONT: u16 = 8; // a font change in front of its last character
pub const K_ATAB: u16 = 16; // a right, centre or decimal tab, or Tab Align
pub const K_CR_CONT: u16 = 32; // Center or Right justification, not the first line of its paragraph
pub const K_SOFT_HYPH: u16 = 64; // ends at a soft hyphen
pub const K_PFULL: u16 = 128; // print justifies it Full (its [Just] as print takes it)
pub const K_PALL: u16 = 256; // print justifies it Full, All Lines and it ends its paragraph
pub const K_CLAMP: u16 = 512; // a space of it printed with no advance or less
pub const K_OVER: u16 = 1024; // its last character starts less than 1/3" from its right edge (print may squeeze it)

/// Lines left out of the screen digest: none.  (Up to 2.0.13 class (c),
/// a wrapped line of a Center or Right justified paragraph, was left out
/// of both digests; since 2.0.14 such a line is placed by its printed
/// width as real 5.1 prints it, and the reference holds it.)
pub fn allowed_c(_k: u16) -> bool {
    false
}

/// Lines whose printed places may differ from 2.0.9: (c) as `allowed_c`,
/// and those of `checked`, each held to its condition.
pub fn allowed_x(k: u16) -> bool {
    allowed_c(k) || checked(k).is_some()
}

/// The lines left out of the print digest that are held to a condition
/// instead, line by line (`compare`): 'd' a justified line with a right,
/// centre or decimal tab; 'b' a Full line ending in a hyphen (of
/// hyphenation or a soft one) or with a font change in front of its last
/// character.
pub fn checked(k: u16) -> Option<char> {
    // (justified: Full and wrapped, Full, All Lines, or squeezed)
    // (the justification is the one print gives the line, `K_PFULL`: a
    // line print does not justify stays in the print digest whatever the
    // layout's own count says)
    let just = k & K_PFULL != 0 && k & (K_SOFT | K_PALL | K_OVER) != 0;
    // (a hyphen or a font change under Full: print measures the line's
    // end anew, also of one that ends in [HRt] and took in more than fits)
    if just && k & K_ATAB != 0 {
        Some('d')
    } else if k & K_PFULL != 0 && k & (K_AUTO_HYPH | K_SOFT_HYPH | K_FONT) != 0 {
        Some('b')
    } else {
        None
    }
}

pub fn kinds(d: &Document, l: &crate::layout::Layout) -> Vec<u16> {
    let mut out = vec![];
    let mut just = d.init.justify;
    let mut scan = 0usize;
    let mut prev_soft = false;
    for line in &l.lines {
        let (s, e) = (line.start.min(d.els.len()), line.end.min(d.els.len()));
        let mut k = 0u16;
        // the justification in effect at its first character
        let mut j0 = None;
        while scan < e {
            if scan >= s && j0.is_none() && matches!(d.els[scan], El::Ch(_)) {
                j0 = Some(just);
            }
            if let El::Code(Code::Just(j)) = &d.els[scan] {
                just = *j;
            }
            scan += 1;
        }
        let j = j0.unwrap_or(just);
        if matches!(j, Justify::Full | Justify::FullAll) {
            k |= K_FULL;
        }
        if line.term == LineEnd::Soft {
            k |= K_SOFT;
        }
        if line.cells.iter().rev().find(|c| c.ch != ' ').is_some_and(|c| line.caret_of(c.el).1 + 400 > line.right) {
            k |= K_OVER;
        }
        if line.hyph {
            if e > 0 && matches!(d.els.get(e - 1), Some(El::Code(Code::SoftHyphen))) {
                k |= K_SOFT_HYPH;
            } else {
                k |= K_AUTO_HYPH;
            }
        }
        let last = (s..e).rev().find(|&q| matches!(d.els[q], El::Ch(c) if c != ' '));
        if let Some(last) = last {
            if d.els[s..last].iter().any(|x| matches!(x, El::Code(Code::Font(_)))) {
                k |= K_FONT;
            }
        }
        if line.tab_kinds.iter().any(|t| t.0 >= s && t.0 < e && t.1 != TabKind::Left) || d.els[s..e].iter().any(|x| matches!(x, El::Code(Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab)))) {
            k |= K_ATAB;
        }
        if matches!(j, Justify::Center | Justify::Right) && prev_soft {
            k |= K_CR_CONT;
        }
        prev_soft = line.term == LineEnd::Soft;
        out.push(k);
    }
    // the justification print gives each line (page.rs, since 2.0.14:
    // every code in front of the line, those inside an earlier line too; a
    // [Just] in front of its first character holds for the line itself)
    {
        let mut just = d.init.justify;
        for e in &d.initial_codes {
            if let El::Code(Code::Just(j)) = e {
                just = *j;
            }
        }
        let mut scan = 0usize;
        for (li, line) in l.lines.iter().enumerate() {
            while scan < line.start.min(d.els.len()) {
                if let El::Code(Code::Just(j)) = &d.els[scan] {
                    just = *j;
                }
                scan += 1;
            }
            let first = line.cells.first().map_or(line.start, |c| c.el).clamp(line.start, line.end).min(d.els.len());
            let lj = d.els[line.start.min(first)..first].iter().rev().find_map(|e| if let El::Code(Code::Just(j)) = e { Some(*j) } else { None }).unwrap_or(just);
            if matches!(lj, Justify::Full | Justify::FullAll) {
                out[li] |= K_PFULL;
            }
            if lj == Justify::FullAll && matches!(line.term, LineEnd::Hard | LineEnd::HardPage | LineEnd::Eof) {
                out[li] |= K_PALL;
            }
            for e in &d.els[scan.max(line.start).min(line.end.min(d.els.len()))..line.end.min(d.els.len())] {
                if let El::Code(Code::Just(j)) = e {
                    just = *j;
                }
            }
            scan = scan.max(line.end);
        }
    }
    out
}

/// The digest of a document as laid out and printed.  `b`: line breaks,
/// pages, the top and height of every line, the number of pages;
/// `c`: the screen cells of every line and the carets in front of its
/// elements (not the one at its end); `x`: where every element prints
/// (page, baseline, x), with the hyphen at a line end; `n`: what prints
/// with no element of the document (headers, footers, notes) and the
/// rules.  Lines whose kind `skip_c`/`skip_x` accepts go into the
/// separate digests `ca`/`xa` instead, one per line kind.
pub struct Digest {
    /// A centred or flush right text wraps: not an ordinary document.
    pub skip: bool,
    pub b: Fnv,
    pub c: Fnv,
    pub x: Fnv,
    pub n: Fnv,
    /// Per line: its kind, digest of its cells and carets, digest of its
    /// printed places, first and last printed x and the right edge.
    pub lines: Vec<LineDig>,
    /// What prints with no element of the document, run by run.
    pub nested: Vec<String>,
    /// Lines held to a condition (`checked`) that do not end at their
    /// right edge: (line, end less edge).
    pub ends: Vec<(usize, i32)>,
}

#[derive(Clone)]
pub struct LineDig {
    pub kind: u16,
    pub c: u64,
    pub x: u64,
    /// (start, end, page, y, height)
    pub at: (usize, usize, u32, i32, i32),
    /// Where its last printed character ends (with a hyphen), its right edge.
    pub x_end: i32,
    pub right: i32,
    /// Everything up to its last right, centre or decimal tab prints where
    /// the layout put it.
    pub natural: bool,
    /// Places of its elements: (element, x).
    pub xs: Vec<(usize, i32)>,
    pub text: String,
    pub codes: String,
}

pub fn digest(d: &Document, m: &dyn Metrics, skip_c: &dyn Fn(u16) -> bool, skip_x: &dyn Fn(u16) -> bool) -> Digest {
    let l = layout(d, m);
    let pages = crate::page::build_pages(d, &l, m);
    let kinds = kinds(d, &l);
    let skip = l.lines.iter().any(|line| line.term == LineEnd::Soft && d.els[line.start.min(d.els.len())..line.end.min(d.els.len())].iter().any(|e| matches!(e, El::Code(Code::Center | Code::FlushRight))))
        || l.lines.windows(2).any(|w| w[0].term == LineEnd::Soft && d.els[w[0].start.min(d.els.len())..w[0].end.min(d.els.len())].iter().any(|e| matches!(e, El::Code(Code::Center | Code::FlushRight))));
    // element -> (page, baseline, x, x end); hyphens behind an element
    let mut at: std::collections::HashMap<u32, (usize, i32, i32, i32)> = Default::default();
    let mut ext: std::collections::HashMap<u32, (i32, i32)> = Default::default();
    let mut orphans: Vec<(usize, i32, i32, i32)> = vec![];
    let mut n = Fnv::new();
    let mut nested = vec![];
    // (headers, footers, notes: each printed line, a run starting left of
    // the one before it starting a new one: page, baseline and x of its
    // first run, its characters; within the line as their own layout has
    // it, below)
    let mut groups: Vec<(usize, i32, i32, usize)> = vec![];
    for (pi, p) in pages.iter().enumerate() {
        let mut last_x = i32::MAX;
        for run in &p.runs {
            if run.els.iter().all(|e| *e == crate::page::NO_EL) && !(run.text.len() == 1 && run.text[0] == '-') {
                nested.push(format!("p{pi} y{} x{} {:?} {:?}", run.y, run.x, run.text.iter().collect::<String>(), run.adv));
                if run.x <= last_x || groups.is_empty() {
                    groups.push((pi, run.y, run.x, 0));
                }
                last_x = run.x;
                if let Some(g) = groups.last_mut() {
                    g.3 += run.text.len();
                }
            }
            let mut x = run.x;
            let mut prev: Option<u32> = None;
            for (k, ch) in run.text.iter().enumerate() {
                let a = run.adv.get(k).copied().unwrap_or(0);
                let e = run.els.get(k).copied().unwrap_or(crate::page::NO_EL);
                if e == crate::page::NO_EL || (e as usize) >= d.els.len() {
                    if *ch == '-' && k + 1 == run.text.len() && prev.is_some() {
                        ext.insert(prev.unwrap(), (x, x + a));
                    } else if *ch == '-' && run.text.len() == 1 {
                        orphans.push((pi, run.y, x, x + a));
                    }
                } else {
                    at.entry(e).or_insert((pi, run.y, x, x + a));
                    prev = Some(e);
                }
                x += a;
            }
        }
        for q in &p.rules {
            for v in [q.0, q.1, q.2, q.3] {
                n.add(v as i64);
            }
        }
    }
    for (pi, y, x0, k) in &groups {
        for v in [*pi as i64, *y as i64, *x0 as i64, *k as i64] {
            n.add(v);
        }
    }
    // each header, footer and note laid out and printed by itself, its
    // lines classed as those of the document
    for e in &d.els {
        if let El::Code(Code::HeadFoot { els, .. } | Code::Note { els, .. }) = e {
            let mut nd = Document::new();
            nd.init = d.init.clone();
            nd.els = els.iter().filter(|e| !matches!(e, El::Code(Code::Note { .. } | Code::HeadFoot { .. }))).cloned().collect();
            let g = digest(&nd, m, skip_c, skip_x);
            for v in [g.b.0, g.c.0, g.x.0, g.n.0] {
                n.add(v as i64);
            }
            nested.push(format!("subdig {:04x} {:04x} {:04x} {:04x}", g.b.0, g.c.0, g.x.0, g.n.0));
            for l in &g.lines {
                nested.push(format!("sub {}", show_line(l)));
            }
        }
    }
    let mut b = Fnv::new();
    b.add(l.pages as i64);
    b.add(pages.len() as i64);
    let (mut c, mut x) = (Fnv::new(), Fnv::new());
    let mut lines = vec![];
    let mut ends = vec![];
    for (li, line) in l.lines.iter().enumerate() {
        for v in [line.start as i64, line.end as i64, line.page as i64, line.y as i64, line.height as i64, line.term as i64, line.hyph as i64] {
            b.add(v);
        }
        let mut lc = Fnv::new();
        for cl in &line.cells {
            lc.add(cl.col as i64);
            lc.add(cl.ch as i64);
            lc.add(cl.attrs.0 as i64);
            lc.add(cl.el as i64);
        }
        for k in &line.caret[..line.caret.len().saturating_sub(1)] {
            lc.add(k.0 as i64);
            lc.add(k.1 as i64);
        }
        let mut lx = Fnv::new();
        let mut xs = vec![];
        // (where its last character ends: a space below nothing may let
        // one before it end farther right, overprinted)
        let (mut x_end, mut pg, mut by, mut own) = (i32::MIN, -1i64, 0, false);
        for cl in &line.cells {
            if let Some(&(pi, y, a, e)) = at.get(&(cl.el as u32)) {
                if xs.last().is_some_and(|l: &(usize, i32)| l.0 == cl.el) {
                    continue;
                }
                lx.add(cl.el as i64);
                lx.add(pi as i64);
                lx.add(y as i64);
                lx.add(a as i64);
                xs.push((cl.el, a));
                if cl.ch != ' ' {
                    x_end = e;
                    pg = pi as i64;
                    by = y;
                    own = false;
                }
                if let Some(&(h0, h1)) = ext.get(&(cl.el as u32)) {
                    lx.add(h0 as i64);
                    x_end = x_end.max(h1);
                    own = true;
                }
            }
        }
        if line.hyph && !own {
            // (in its own font it may stand on another baseline)
            // (the nearest: the line above may have one, too)
            if let Some(o) = orphans.iter().filter(|o| o.0 as i64 == pg && (o.1 - by).abs() <= line.height && (o.2 - x_end).abs() <= 400).min_by_key(|o| ((o.1 - by).abs(), (o.2 - x_end).abs())) {
                lx.add(o.2 as i64);
                x_end = x_end.max(o.3);
            }
        }
        let mut kind = kinds[li];
        // (a space printed with no advance or less)
        if line.cells.iter().any(|c| c.ch == ' ' && at.get(&(c.el as u32)).is_some_and(|a| a.3 <= a.2)) {
            kind |= K_CLAMP;
        }
        if skip_c(kind) {
            // (the line's place in the document, so that moving the
            // difference to another line is noticed)
        } else {
            c.add(lc.0 as i64);
        }
        if !skip_x(kind) {
            x.add(lx.0 as i64);
        }
        let tab = line.tab_kinds.iter().filter(|t| t.1 != TabKind::Left).map(|t| t.0).max();
        let natural = tab.is_none_or(|t| xs.iter().all(|&(el, a)| el >= t || a == line.caret_of(el).1));
        if checked(kind).is_some() && x_end != i32::MIN && (x_end - line.right).abs() > 2 {
            ends.push((li, x_end - line.right));
        }
        lines.push(LineDig { kind, c: lc.0, x: lx.0, at: (line.start, line.end, line.page, line.y, line.height), x_end, right: line.right, natural, xs, text: line.cells.iter().map(|c| c.ch).collect(), codes: crate::ui::els_to_prompt(&d.els[line.start.min(d.els.len())..line.end.min(d.els.len())]) });
    }
    Digest { skip, b, c, x, n, lines, nested, ends }
}

/// The reference line of a document: `-` for one left out, else the four
/// digests, 16 bits each, in hex.
pub fn line_of(g: &Digest) -> String {
    if g.skip {
        "-".to_string()
    } else {
        let mut s = format!("{:04x}{:04x}{:04x}{:04x}", g.b.short(), g.c.short(), g.x.short(), g.n.short());
        for (li, v) in &g.ends {
            s += &format!(",{li}:{v}");
        }
        s
    }
}

/// The ways each document is laid out and printed: monospaced and
/// proportional metrics in the 5.1 interface, and every eighth document
/// proportional in the 6.2 interface too.
pub fn parts(seed: u64) -> Vec<Digest> {
    let d = doc(seed);
    let mut out = vec![];
    for (on62, m) in [(false, &crate::layout::MonoMetrics as &dyn Metrics), (false, &Prop), (true, &Prop)] {
        if on62 && seed % 8 != 0 {
            continue;
        }
        crate::dlg::set(on62);
        out.push(digest(&d, m, &allowed_c, &allowed_x));
    }
    crate::dlg::set(false);
    out
}

/// The reference line of a document: its parts, separated by spaces.
pub fn reference_line(seed: u64) -> String {
    parts(seed).iter().map(line_of).collect::<Vec<_>>().join(" ")
}

/// A document against its reference line: per part whether breaks,
/// screen, print and nested texts differ, and the lines held to a
/// condition that fail it.
pub fn compare(seed: u64, reference: &str) -> ([bool; 4], Vec<String>, [usize; 2]) {
    let mut diff = [false; 4];
    let mut faults = vec![];
    let mut held = [0usize; 2];
    let refs: Vec<&str> = reference.split(' ').collect();
    let got = parts(seed);
    if refs.len() != got.len() {
        return ([true; 4], vec![format!("seed {seed}: {} parts, reference {}", got.len(), refs.len())], held);
    }
    for (pi, (g, r)) in got.iter().zip(refs).enumerate() {
        let mine = line_of(g);
        if r == "-" || g.skip {
            if r != mine {
                diff = [true; 4];
            }
            continue;
        }
        let mut fields = r.split(',');
        let dig = fields.next().unwrap_or("");
        let old: std::collections::HashMap<usize, i32> = fields.filter_map(|f| f.split_once(':')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect();
        for k in 0..4 {
            if dig.get(k * 4..k * 4 + 4) != mine.get(k * 4..k * 4 + 4) {
                diff[k] = true;
            }
        }
        for (li, l) in g.lines.iter().enumerate() {
            let Some(class) = checked(l.kind) else { continue };
            if l.x_end == i32::MIN {
                continue;
            }
            let v = l.x_end - l.right;
            let was = old.get(&li).copied().unwrap_or(0);
            held[(class == 'd') as usize] += 1;
            // (now at its edge; or, on the same side, nearer to it than
            // 2.0.9: short where the Word Spacing limit stops the stretch,
            // past where its spaces cannot give up enough)
            let at_edge = v.abs() <= 2 || v.signum() == was.signum() && v.abs() < was.abs();
            let ok = v == was
                || match class {
                    'b' => at_edge,
                    // (squeezed: as a (b) line; stretched: up to its last
                    // tab where the layout put it, and no farther past the
                    // edge than in 2.0.9)
                    _ => at_edge || l.natural && v <= was.max(2),
                };
            if !ok {
                faults.push(format!("seed {seed} part {pi} line {li} ({class}): ends {v} from its edge, 2.0.9 {was}, natural {}: {}", l.natural, show_line(l)));
            }
        }
    }
    (diff, faults, held)
}

/// A line of a document for a person: kind, place, text and places.
pub fn show_line(g: &LineDig) -> String {
    format!("k{:04x} s{} e{} p{} y{} h{} C{:04x} X{:04x} end{} r{} |{}| {:?} {}", g.kind, g.at.0, g.at.1, g.at.2, g.at.3, g.at.4, Fnv(g.c).short(), Fnv(g.x).short(), g.x_end, g.right, g.text, g.xs, g.codes)
}

/// Finding 7 (kept as it is): a `[Just:Left]` at the start of a paragraph
/// under Full; the printed lines: page y, first x, last x, and the
/// advances of the spaces.
pub fn just_recipe() -> Vec<String> {
    let mut d = Document::new();
    d.init.justify = crate::doc::Justify::Full;
    let long = "Maria reads the letter twice and finds that it says the same thing in many words, over and over again, until the page is full of it and nothing more.";
    d.els.extend("First paragraph, short.".chars().map(El::Ch));
    d.els.push(El::Code(Code::HRt));
    d.els.push(El::Code(Code::Just(crate::doc::Justify::Left)));
    d.els.extend(long.chars().map(El::Ch));
    d.els.push(El::Code(Code::HRt));
    d.els.extend(long.chars().map(El::Ch));
    d.els.push(El::Code(Code::HRt));
    let m = &crate::layout::MonoMetrics;
    let l = crate::layout::layout(&d, m);
    let pages = crate::page::build_pages(&d, &l, m);
    let mut out = vec![];
    for p in &pages {
        for r in &p.runs {
            let end = r.x + r.adv.iter().sum::<i32>();
            let sp: Vec<i32> = r.text.iter().zip(&r.adv).filter(|(c, _)| **c == ' ').map(|(_, a)| *a).collect();
            out.push(format!("y{} x{}..{} spaces {:?} {:?}", r.y, r.x, end, sp, r.text.iter().take(30).collect::<String>()));
        }
    }
    out
}
