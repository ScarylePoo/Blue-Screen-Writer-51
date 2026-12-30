//! Styles (Alt-F8), paragraph numbering and outline (Shift-F5): the model
//! side — number formats, the numbering definitions, expansion of style
//! codes for layout/printing/export, and style library files.
//!
//! Layout never sees a style's codes in the document itself: the document
//! holds only `[Style On:Name]` … `[Style Off:Name]`.  `virtual_stream`
//! builds a copy in which every style code is followed by the style's codes
//! and every `[Par Num]` by its number text; layout runs on that copy and
//! the result is mapped back to document indices (`remap_layout`).  Editing
//! a style therefore changes every place it is used.

use crate::doc::*;
use crate::layout::Layout;

// ------------------------------------------------------------ numbering

impl NumFmt {
    /// The style character WP shows for this format (`1 a A i I`).
    pub fn ch(self) -> char {
        match self {
            NumFmt::Decimal => '1',
            NumFmt::LowerLetter => 'a',
            NumFmt::UpperLetter => 'A',
            NumFmt::LowerRoman => 'i',
            NumFmt::UpperRoman => 'I',
            NumFmt::Bullet => 'b',
            NumFmt::Decimal2 => '0',
        }
    }
    pub fn from_ch(c: char) -> Option<NumFmt> {
        Some(match c {
            '1' => NumFmt::Decimal,
            'a' => NumFmt::LowerLetter,
            'A' => NumFmt::UpperLetter,
            'i' => NumFmt::LowerRoman,
            'I' => NumFmt::UpperRoman,
            'b' => NumFmt::Bullet,
            '0' => NumFmt::Decimal2,
            _ => return None,
        })
    }
}

pub fn roman(mut n: u32) -> String {
    let mut s = String::new();
    for (v, r) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
        while n >= v {
            s.push_str(r);
            n -= v;
        }
    }
    s
}

fn letters(n: u32) -> String {
    // a..z, aa..zz, …
    if n == 0 {
        return "0".into();
    }
    let k = (n - 1) / 26 + 1;
    let c = (b'a' + ((n - 1) % 26) as u8) as char;
    std::iter::repeat_n(c, k as usize).collect()
}

pub fn fmt_number(n: u32, f: NumFmt) -> String {
    match f {
        NumFmt::Decimal => n.to_string(),
        NumFmt::LowerLetter => letters(n),
        NumFmt::UpperLetter => letters(n).to_uppercase(),
        NumFmt::LowerRoman => roman(n),
        NumFmt::UpperRoman => roman(n).to_uppercase(),
        NumFmt::Bullet => String::new(),
        NumFmt::Decimal2 => format!("{n:02}"),
    }
}

/// Placeholders `%1`…`%8` in a level pattern: (byte position, level 1..8).
fn placeholders(text: &str) -> Vec<(usize, usize)> {
    let b = text.as_bytes();
    let mut v = vec![];
    for i in 0..b.len().saturating_sub(1) {
        if b[i] == b'%' && (b'1'..=b'9').contains(&b[i + 1]) {
            v.push((i, (b[i + 1] - b'0') as usize));
        }
    }
    v
}

/// A level's pattern for a format that knows a number by what stands
/// before it, what behind it and how many levels show (`%1.%2)` = "", ")",
/// 2): None for a bullet, a pattern without the number of its own level
/// or one with something other than a full stop between the numbers.
pub fn level_parts(l: &NumLevel, k: usize) -> Option<(String, String, usize)> {
    if l.fmt == NumFmt::Bullet {
        return None;
    }
    let ph = placeholders(&l.text);
    let (first, last) = (ph.first()?, ph.last()?);
    if last.1 != k || ph.len() > k {
        return None;
    }
    for (n, w) in ph.windows(2).enumerate() {
        // %(k-n+1) "." %(k-n+2) …
        if w[0].1 + 1 != w[1].1 || &l.text[w[0].0 + 2..w[1].0] != "." || w[0].1 != k + 1 - ph.len() + n {
            return None;
        }
    }
    Some((l.text[..first.0].to_string(), l.text[last.0 + 2..].to_string(), ph.len()))
}

/// A level from WP's display form (`1.`, `(a)`, `I.`, `.1`, `•`).
pub fn level_from_display(s: &str, k: usize, attach: bool, prev: Option<&NumLevel>, start: u32) -> NumLevel {
    let s = s.trim();
    let pos = s.char_indices().find(|(_, c)| matches!(c, '1' | 'a' | 'A' | 'i' | 'I'));
    match pos {
        None => NumLevel { fmt: NumFmt::Bullet, text: if s.is_empty() { "\u{2022}".into() } else { s.to_string() }, start },
        Some((p, c)) => {
            let pre = &s[..p];
            let post = &s[p + c.len_utf8()..];
            let mut text = format!("{pre}%{k}{post}");
            if attach {
                if let Some(pl) = prev {
                    let ph = placeholders(&pl.text);
                    let base = match ph.last() {
                        Some(&(i, _)) => pl.text[..i + 2].to_string(),
                        None => String::new(),
                    };
                    if !base.is_empty() {
                        text = format!("{base}{text}");
                    }
                }
            }
            NumLevel { fmt: NumFmt::from_ch(c).unwrap_or(NumFmt::Decimal), text, start }
        }
    }
}

/// WP's display form of level `k` (1-based): its own part with the style
/// character in place of the number.
pub fn level_display(l: &NumLevel, k: usize) -> String {
    if l.fmt == NumFmt::Bullet {
        return l.text.clone();
    }
    let ph = placeholders(&l.text);
    let own = ph.iter().position(|&(_, m)| m == k);
    let from = match own {
        Some(o) if o > 0 => ph[o - 1].0 + 2,
        _ => 0,
    };
    let part = &l.text[from..];
    part.replace(&format!("%{k}"), &l.fmt.ch().to_string())
}

/// Level `k` (1-based) as it shows for the number `n`, its own part only
/// (`.3` of a legal number, `(c)`, a bullet).
pub(crate) fn level_own(l: &NumLevel, k: usize, n: u32) -> String {
    if l.fmt == NumFmt::Bullet {
        return l.text.clone();
    }
    let ph = placeholders(&l.text);
    let from = match ph.iter().position(|&(_, m)| m == k) {
        Some(o) if o > 0 => ph[o - 1].0 + 2,
        _ => 0,
    };
    l.text[from..].replace(&format!("%{k}"), &fmt_number(n, l.fmt))
}

/// Is level `k` attached to the previous level (legal style)?
pub fn level_attached(l: &NumLevel, k: usize) -> bool {
    placeholders(&l.text).iter().any(|&(_, m)| m < k)
}

impl ParNumDef {
    fn from_display(items: [&str; 8], attach: bool) -> ParNumDef {
        let mut levels: Vec<NumLevel> = vec![];
        for (k, s) in items.iter().enumerate() {
            let l = level_from_display(s, k + 1, attach && k > 0, levels.last(), 1);
            levels.push(l);
        }
        ParNumDef { levels, enter_inserts: true, auto_adjust: true, outline_style: String::new() }
    }

    /// Display forms of the 8 levels.
    pub fn display(&self) -> Vec<String> {
        self.levels.iter().enumerate().map(|(k, l)| level_display(l, k + 1)).collect()
    }

    /// Which preset (0 Paragraph, 1 Outline, 2 Legal, 3 Bullets) this is.
    pub fn preset_index(&self) -> Option<usize> {
        (0..4).find(|&k| preset(k).levels.iter().zip(&self.levels).all(|(a, b)| a.fmt == b.fmt && a.text == b.text))
    }

    /// "Starting Paragraph Number" in legal style, e.g. `1` or `3.2`.
    pub fn start_text(&self) -> String {
        // (a level whose numbers go on where they are shows as 1, as 5.1
        // shows it; so does a start of 0, which counts as 1)
        let at = |l: &NumLevel| if l.start == GO_ON { 1 } else { l.start.max(1) };
        let last = self.levels.iter().rposition(|l| at(l) > 1).unwrap_or(0);
        self.levels[..=last].iter().map(|l| at(l).to_string()).collect::<Vec<_>>().join(".")
    }

    pub fn set_start_text(&mut self, s: &str) {
        for l in self.levels.iter_mut() {
            l.start = 1;
        }
        for (k, p) in s.split(['.', ',', ' ']).filter(|p| !p.is_empty()).enumerate().take(8) {
            if let Ok(v) = p.trim().parse::<u32>() {
                // (a number typed is where the level starts, never "go on")
                self.levels[k].start = if v == GO_ON { GO_ON - 1 } else { v };
            } else if let Some(c) = p.trim().chars().next() {
                // letters / roman numerals typed as starting values
                let v = if c.is_ascii_alphabetic() && p.len() == 1 { (c.to_ascii_lowercase() as u8 - b'a' + 1) as u32 } else { 1 };
                self.levels[k].start = v;
            }
        }
    }
}

/// The start of a level whose numbers go on where they are: a definition
/// that changes the look of the numbers only.  It is the value a 5.1 file
/// holds for it (0xFFFF as "the number before the first one").  A start
/// of 0 is no such thing: it counts as 1, as it did before 2.0.11.
pub const GO_ON: u32 = 0xFFFF;

/// Where a level starts when the level above it counts: 1 for a level
/// that goes on (`GO_ON`).
pub fn restart_of(l: &NumLevel) -> u32 {
    if l.start == GO_ON { 1 } else { l.start.max(1) }
}

/// Predefined numbering formats of the Paragraph Number Definition screen.
pub fn preset(k: usize) -> ParNumDef {
    match k {
        0 => ParNumDef::from_display(["1.", "a.", "i.", "(1)", "(a)", "(i)", "1)", "a)"], false),
        2 => ParNumDef::from_display(["1", ".1", ".1", ".1", ".1", ".1", ".1", ".1"], true),
        3 => ParNumDef::from_display(["\u{2022}", "o", "-", "\u{25a0}", "*", "+", "\u{b7}", "x"], false),
        _ => ParNumDef::from_display(["I.", "A.", "1.", "a.", "(1)", "(a)", "i)", "a)"], false),
    }
}

/// The outline style Legal 2 of 6.2: 1, 1.01, 1.01.01 (measured: 1.09 goes
/// on with 1.10).
pub fn legal_2() -> ParNumDef {
    let mut d = preset(2);
    for l in d.levels.iter_mut().skip(1) {
        l.fmt = NumFmt::Decimal2;
    }
    d
}

/// A level of a legal numbering as an outline definition of a 6.x file
/// shows it, with the numbers of the levels above (`1.1.1`, `1.0.0`: the
/// 0 stands for numbers with a leading zero); None: it is none.
pub fn level_from_legal(s: &str, k: usize) -> Option<NumLevel> {
    let parts: Vec<&str> = s.trim().split('.').collect();
    if k < 2 || parts.len() != k || parts.iter().any(|p| !matches!(*p, "0" | "1")) {
        return None;
    }
    let text = (1..=k).map(|m| format!("%{m}")).collect::<Vec<_>>().join(".");
    Some(NumLevel { fmt: if parts[k - 1] == "0" { NumFmt::Decimal2 } else { NumFmt::Decimal }, text, start: 1 })
}

/// WP 5.1's initial definition: Outline style.
pub fn default_def() -> ParNumDef {
    preset(1)
}

/// Paragraph number counters for one pass over a document.
#[derive(Clone)]
pub struct Numberer {
    pub def: ParNumDef,
    counters: [u32; 8],
}

impl Default for Numberer {
    fn default() -> Self {
        Numberer::new(default_def())
    }
}

impl Numberer {
    pub fn new(def: ParNumDef) -> Numberer {
        let mut n = Numberer { def, counters: [0; 8] };
        n.reset();
        n
    }
    /// The numbers start again where the definition says so; a level
    /// that goes on (`GO_ON`) stays where it is (a definition of a 5.1
    /// file that changes the look of the numbers only).
    fn reset(&mut self) {
        for k in 0..8 {
            match self.def.levels.get(k).map(|l| l.start).unwrap_or(1) {
                GO_ON => {}
                start => self.counters[k] = start.saturating_sub(1),
            }
        }
    }
    /// The last number of each level.
    pub fn counters(&self) -> [u32; 8] {
        self.counters
    }
    pub fn set_def(&mut self, d: &ParNumDef) {
        self.def = d.clone();
        self.reset();
    }
    /// Count a paragraph number at `level` (1..8) and return its text.
    pub fn next(&mut self, level: u8) -> String {
        let l = (level.clamp(1, 8) - 1) as usize;
        self.counters[l] += 1;
        for m in l + 1..8 {
            self.counters[m] = self.def.levels.get(m).map_or(1, restart_of) - 1;
        }
        self.text(l)
    }
    fn text(&self, l: usize) -> String {
        let Some(lv) = self.def.levels.get(l) else { return String::new() };
        if lv.fmt == NumFmt::Bullet {
            return lv.text.clone();
        }
        let mut out = String::new();
        let mut last = 0;
        for (i, m) in placeholders(&lv.text) {
            out.push_str(&lv.text[last..i]);
            let fmt = self.def.levels.get(m - 1).map(|x| x.fmt).unwrap_or(NumFmt::Decimal);
            let fmt = if fmt == NumFmt::Bullet { NumFmt::Decimal } else { fmt };
            // (`%9`: a level we do not count shows as 1)
            out.push_str(&fmt_number(self.counters.get(m - 1).copied().unwrap_or(1).max(1), fmt));
            last = i + 2;
        }
        out.push_str(&lv.text[last..]);
        out
    }
}

/// The numbers of a document for a format whose lists say where every
/// level starts (Word, OpenDocument, RTF).  Such a list counts in its own
/// way: a level that has no number yet in the list shows the number it
/// starts with (with us: the number before it, at least 1), and the first
/// number of a level is that start.  The start is also what a level goes
/// back to when a level above it counts; with us a level that goes on
/// (`GO_ON`) goes back to 1.  And where a number stands on a level whose
/// level above has none yet in the list, the programs differ about the
/// next number of that level above (LibreOffice counts it as an item).
///
/// So this keeps our own numbers (`num`) beside what the list written
/// last would show, and before every number that the list would show
/// otherwise, a further definition is written (`before`): a new list
/// whose levels start with exactly what this number shows.
#[derive(Clone)]
pub struct Explicit {
    /// our own numbers, with the definitions as the document has them
    pub num: Numberer,
    on: bool,
    /// the list written last: where each level starts,
    starts: [u32; 8],
    /// the last number of each level that has one in it,
    cnt: [Option<u32>; 8],
    /// and the levels without one that a number below them has shown
    implied: [bool; 8],
}

impl Explicit {
    /// (not `on`: the definitions pass as they are)
    pub fn new(on: bool) -> Explicit {
        Explicit { num: Numberer::default(), on, starts: [1; 8], cnt: [None; 8], implied: [false; 8] }
    }
    fn list(&mut self, starts: [u32; 8]) {
        (self.starts, self.cnt, self.implied) = (starts, [None; 8], [false; 8]);
    }
    /// A definition comes into force: the one to write for it (a list
    /// whose levels start with the numbers that come next).
    pub fn def(&mut self, d: &ParNumDef) -> ParNumDef {
        self.num.set_def(d);
        let mut e = d.clone();
        if self.on {
            let at = self.num.counters();
            let mut starts = [1; 8];
            for (k, l) in e.levels.iter_mut().enumerate().take(8) {
                // (`GO_ON` itself is no number a list can start with: `fits`)
                l.start = (at[k] + 1).min(GO_ON - 1);
                starts[k] = l.start;
            }
            self.list(starts);
        }
        e
    }
    /// The levels above `j` (from 0) whose numbers the number of `j` shows.
    fn shown_above(&self, j: usize) -> [bool; 8] {
        let mut v = [false; 8];
        if let Some(l) = self.num.def.levels.get(j).filter(|l| l.fmt != NumFmt::Bullet) {
            for (_, m) in placeholders(&l.text) {
                if m <= j {
                    v[m - 1] = true;
                }
            }
        }
        v
    }
    /// Where the levels of a list start that shows the next number of
    /// `j` (from 0) as we do: the levels above it with the numbers they
    /// show, its own with its number, those below where they start again.
    fn starts_for(&self, j: usize) -> [u32; 8] {
        let at = self.num.counters();
        let mut s = [1; 8];
        for (k, v) in s.iter_mut().enumerate() {
            *v = match k.cmp(&j) {
                std::cmp::Ordering::Less => at[k].max(1),
                std::cmp::Ordering::Equal => at[k] + 1,
                std::cmp::Ordering::Greater => self.num.def.levels.get(k).map_or(1, restart_of),
            };
        }
        s
    }
    /// Does the list written last show the next number of `j` as we do?
    fn agrees(&self, j: usize) -> bool {
        let want = self.starts_for(j);
        let own = match self.cnt[j] {
            Some(v) => v + 1 == want[j],
            None => !self.implied[j] && self.starts[j] == want[j],
        };
        let shown = self.shown_above(j);
        own && (0..j).all(|k| !shown[k] || self.cnt[k].unwrap_or(self.starts[k]) == want[k])
    }
    /// Can the next number of `level` be the number of a list item: a
    /// list can start with what it shows (not with 65535 or more: 65535
    /// is how a 5.1 file says "go on").
    pub fn fits(&self, level: u8) -> bool {
        let j = (level.clamp(1, 8) - 1) as usize;
        !self.on || self.agrees(j) || self.starts_for(j).iter().all(|v| *v < GO_ON)
    }
    /// A number of `level` counts next as an item of the list: the
    /// definition to write in front of it, when the list written last
    /// would show another number there.
    pub fn before(&mut self, level: u8) -> Option<ParNumDef> {
        if !self.on {
            return None;
        }
        let j = (level.clamp(1, 8) - 1) as usize;
        let mut def = None;
        if !self.agrees(j) {
            let starts = self.starts_for(j).map(|v| v.min(GO_ON - 1));
            let mut e = self.num.def.clone();
            for (l, s) in e.levels.iter_mut().zip(starts) {
                l.start = s;
            }
            self.list(starts);
            def = Some(e);
        }
        // the list counts the item
        for k in 0..j {
            self.implied[k] |= self.cnt[k].is_none();
        }
        self.cnt[j] = Some(self.cnt[j].map_or(self.starts[j], |v| v + 1));
        self.implied[j] = false;
        for m in j + 1..8 {
            (self.cnt[m], self.implied[m]) = (None, false);
        }
        def
    }
    /// A number of `level` that is written as the text it shows (the
    /// list does not count it).
    pub fn text(&mut self, level: u8) -> String {
        self.num.next(level)
    }
}

/// The numbers of a list as Word and LibreOffice count it (see
/// `Explicit`): for the text of a number written beside its list (RTF).
#[derive(Clone)]
pub struct ListNum {
    pub def: ParNumDef,
    cnt: [Option<u32>; 8],
}

impl Default for ListNum {
    fn default() -> Self {
        ListNum { def: default_def(), cnt: [None; 8] }
    }
}

impl ListNum {
    /// A definition: a new list.
    pub fn set_def(&mut self, d: &ParNumDef) {
        (self.def, self.cnt) = (d.clone(), [None; 8]);
    }
    /// Count a number at `level` (1..8) and return its text.
    pub fn next(&mut self, level: u8) -> String {
        let l = (level.clamp(1, 8) - 1) as usize;
        let start = |k: usize| self.def.levels.get(k).map_or(1, restart_of);
        self.cnt[l] = Some(self.cnt[l].map_or(start(l), |v| v + 1));
        for m in l + 1..8 {
            self.cnt[m] = None;
        }
        let Some(lv) = self.def.levels.get(l) else { return String::new() };
        if lv.fmt == NumFmt::Bullet {
            return lv.text.clone();
        }
        let mut out = String::new();
        let mut last = 0;
        for (i, m) in placeholders(&lv.text) {
            out.push_str(&lv.text[last..i]);
            let fmt = self.def.levels.get(m - 1).map(|x| x.fmt).unwrap_or(NumFmt::Decimal);
            let fmt = if fmt == NumFmt::Bullet { NumFmt::Decimal } else { fmt };
            out.push_str(&fmt_number(self.cnt.get(m - 1).copied().flatten().unwrap_or_else(|| start(m - 1)), fmt));
            last = i + 2;
        }
        out.push_str(&lv.text[last..]);
        out
    }
}

/// Can the paragraph number at `k` be the number of a list item: nothing
/// that prints stands before it in its paragraph, and no other number.
/// (The formats with lists write any other number as the text it shows.)
pub fn leads(els: &[El], k: usize) -> bool {
    for e in els[..k.min(els.len())].iter().rev() {
        match e {
            El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblDef { .. } | Code::TblOff | Code::ColDef { .. } | Code::ColOn | Code::ColOff) => return true,
            El::Ch(_) | El::Code(Code::ParNum(_) | Code::HardSpace | Code::HardHyphen | Code::Note { .. } | Code::GBox(_)) => return false,
            _ => {}
        }
    }
    true
}

/// The text of a note, header or footer with its paragraph numbers as the
/// text they show there (each such text counts for itself, from the
/// definition the document starts with).  None: it has no numbers.
pub fn nested_numbers_as_text(doc: &Document, els: &[El]) -> Option<Vec<El>> {
    if !els.iter().any(|e| matches!(e, El::Code(Code::ParNum(_)))) {
        return None;
    }
    let mut num = Numberer::default();
    for e in &doc.initial_codes {
        if let El::Code(Code::ParNumDef(d)) = e {
            num.set_def(d);
        }
    }
    let mut out = Vec::with_capacity(els.len() + 8);
    for (k, e) in els.iter().enumerate() {
        match e {
            El::Code(Code::ParNumDef(d)) => num.set_def(d),
            El::Code(Code::ParNum(_)) => out.extend(num.next(par_num_level(els, k)).chars().map(El::Ch)),
            _ => out.push(e.clone()),
        }
    }
    Some(out)
}

/// `nested_numbers_as_text` for a code that holds such a text.
pub(crate) fn nested_as_text(doc: &Document, c: &Code) -> Option<Code> {
    match c {
        Code::Note { kind, els } => nested_numbers_as_text(doc, els).map(|els| Code::Note { kind: *kind, els }),
        Code::HeadFoot { which, occ, els } => nested_numbers_as_text(doc, els).map(|els| Code::HeadFoot { which: *which, occ: *occ, els }),
        _ => None,
    }
}

/// Level of an automatic `[Par Num:Auto]` at `k`: one more than the
/// number of tabs/indents since the start of the paragraph.
pub fn auto_level(els: &[El], k: usize) -> u8 {
    let mut tabs = 0u8;
    for e in els[..k.min(els.len())].iter().rev() {
        match e {
            // (the tabs of the last cell of a table are not those of the
            // paragraph behind the table)
            El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblOff) => break,
            El::Code(Code::Tab | Code::Indent | Code::DblIndent) => tabs = tabs.saturating_add(1),
            _ => {}
        }
    }
    (tabs + 1).min(8)
}

pub fn par_num_level(els: &[El], k: usize) -> u8 {
    match els.get(k) {
        Some(El::Code(Code::ParNum(Some(l)))) => (*l).clamp(1, 8),
        _ => auto_level(els, k),
    }
}

pub fn def_to_str(d: &ParNumDef) -> String {
    let lv: Vec<String> = d.levels.iter().map(|l| format!("{}{}\u{1e}{}", l.fmt.ch(), l.start, l.text)).collect();
    format!("{}\u{1d}{}{}{}", lv.join("\u{1f}"), d.enter_inserts as u8, d.auto_adjust as u8, d.outline_style)
}

pub fn str_to_def(s: &str) -> ParNumDef {
    let mut d = default_def();
    let (lv, rest) = s.split_once('\u{1d}').unwrap_or((s, "11"));
    let mut levels = vec![];
    for part in lv.split('\u{1f}') {
        let (head, text) = part.split_once('\u{1e}').unwrap_or((part, ""));
        let mut it = head.chars();
        let fmt = it.next().and_then(NumFmt::from_ch).unwrap_or(NumFmt::Decimal);
        let start = it.as_str().parse().unwrap_or(1);
        levels.push(NumLevel { fmt, text: text.to_string(), start });
    }
    while levels.len() < 8 {
        levels.push(d.levels[levels.len()].clone());
    }
    levels.truncate(8);
    d.levels = levels;
    let mut it = rest.chars();
    d.enter_inserts = it.next() != Some('0');
    d.auto_adjust = it.next() != Some('0');
    d.outline_style = it.as_str().to_string();
    d
}

// ------------------------------------------------------------- styles

pub fn find_style<'a>(doc: &'a Document, name: &str) -> Option<&'a StyleDef> {
    doc.styles.iter().find(|s| s.name == name)
}

/// The placeholder for the user's text in a paired style's codes.
pub fn text_marker() -> El {
    El::Code(Code::Comment(String::new()))
}

/// A style's codes as edited on the Codes screen (paired: on, [Comment], off).
pub fn style_edit_els(s: &StyleDef) -> Vec<El> {
    let mut v = s.on.clone();
    if s.kind != StyleKind::Open {
        v.push(text_marker());
        v.extend(s.off.iter().cloned());
    }
    v
}

/// Split edited codes back into on/off at the `[Comment]` placeholder.
pub fn set_style_els(s: &mut StyleDef, els: Vec<El>) {
    match els.iter().position(|e| *e == text_marker()) {
        Some(p) if s.kind != StyleKind::Open => {
            s.on = els[..p].to_vec();
            s.off = els[p + 1..].to_vec();
        }
        _ => {
            s.on = els.into_iter().filter(|e| *e != text_marker()).collect();
            s.off = vec![];
        }
    }
}

fn is_style_code(e: &El) -> bool {
    matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_) | Code::ParNum(_)))
}

pub fn needs_virtual(doc: &Document) -> bool {
    doc.els.iter().any(is_style_code) || places(doc)
}

/// Has the document a system style for headers, notes or captions
/// (styles_sys.rs), and something it acts on?
fn places(doc: &Document) -> bool {
    !doc.styles.is_empty() && crate::styles_sys::has_places(doc) && doc.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { .. } | Code::Note { .. } | Code::GBox(_))))
}

/// The codes of a style at its `[Style On]`, those of the styles it is
/// based on first (styles_sys.rs).
pub fn on_els(doc: &Document, s: &StyleDef) -> Vec<El> {
    crate::styles_sys::on_els(&doc.styles, s)
}

/// The codes of a style at its `[Style Off]`.
pub fn off_els(doc: &Document, s: &StyleDef) -> Vec<El> {
    crate::styles_sys::off_els(&doc.styles, s)
}

/// The document with style codes expanded and paragraph numbers as text.
pub struct Virtual {
    pub doc: Document,
    /// For every virtual element: the document element it belongs to.
    pub src: Vec<usize>,
    /// Is the virtual element the document element itself?
    pub real: Vec<bool>,
    /// Virtual index of every document element.
    pub rv: Vec<usize>,
}


pub fn virtual_stream(doc: &Document) -> Option<Virtual> {
    virtual_with(doc, None)
}

/// The document for a format with lists of its own: the styles replaced
/// by their codes as in `flat_document`, but every paragraph number still
/// a code, `[Par Num:n]` with its level, and every `[Par Num Def]` saying
/// where each level starts (never 0, "go on").  None: nothing to change.
pub fn numbered_flat(doc: &Document) -> Option<Document> {
    numbered_flat_as(doc, true)
}

/// `numbered_flat`; without `starts` a definition that goes on counting
/// stays one (a 5.1 file can say so).
pub fn numbered_flat_as(doc: &Document, starts: bool) -> Option<Document> {
    let v = virtual_with(doc, Some(starts))?;
    let mut d = doc.clone();
    d.initial_codes = v.doc.initial_codes;
    d.styles.clear();
    // (without the style codes and without what the numbers of the styles left behind)
    let gone = El::Code(Code::Comment(String::new()));
    let had: usize = doc.els.iter().filter(|e| **e == gone).count();
    d.els = v.doc.els.into_iter().filter(|e| !matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_))) && (had > 0 || *e != gone)).collect();
    Some(d)
}

/// The paragraph numbers of a document in the order they count: the
/// element each belongs to (a number that a style brings: the style's
/// code) and the numberer right after it has counted, level 1..8.
pub(crate) fn par_numbers(doc: &Document) -> Vec<(usize, u8, Numberer)> {
    let Some(v) = virtual_with(doc, Some(false)) else { return vec![] };
    let mut num = Numberer::default();
    let mut out = vec![];
    for (i, e) in v.doc.initial_codes.iter().map(|e| (None, e)).chain(v.doc.els.iter().enumerate().map(|(i, e)| (Some(i), e))) {
        match e {
            El::Code(Code::ParNumDef(d)) => num.set_def(d),
            El::Code(Code::ParNum(l)) => {
                let Some(i) = i else { continue };
                let lvl = l.unwrap_or(1).clamp(1, 8);
                num.next(lvl);
                out.push((v.src[i], lvl, num.clone()));
            }
            _ => {}
        }
    }
    out
}

/// `virtual_stream`; with `keep` the numbers stay codes (`numbered_flat`).
fn virtual_with(doc: &Document, keep: Option<bool>) -> Option<Virtual> {
    // (the numbers stay codes; the definitions say where they start)
    let (keep, starts) = (keep.is_some(), keep == Some(true));
    if !needs_virtual(doc) {
        return None;
    }
    let mut v = Virtual { doc: Document::new(), src: vec![], real: vec![], rv: Vec::with_capacity(doc.els.len()) };
    v.doc.init = doc.init.clone();
    v.doc.opts = doc.opts.clone();
    v.doc.initial_codes = doc.initial_codes.clone();
    // (`starts`: for a format with lists, `Explicit`)
    let mut ex = Explicit::new(starts);
    for e in v.doc.initial_codes.iter_mut() {
        if let El::Code(Code::ParNumDef(d)) = e {
            *d = ex.def(d);
        }
    }
    let mut out: Vec<El> = Vec::with_capacity(doc.els.len() + 64);
    let mut src = Vec::with_capacity(doc.els.len() + 64);
    let mut real = Vec::with_capacity(doc.els.len() + 64);
    let has_places = places(doc);
    // the off codes of an outline level's style, due at the end of its paragraph
    let mut level_off: Vec<El> = vec![];
    // (`own`: the number stands in a style of its own, e.g. a level style
    // of a 5.1 outline, which brings what belongs around it; `keep`: the
    // number stays a code, with its level)
    #[allow(clippy::too_many_arguments)]
    fn push_num(out: &mut Vec<El>, src: &mut Vec<usize>, real: &mut Vec<bool>, k: usize, num: &mut Numberer, lvl: u8, doc: &Document, level_off: &mut Vec<El>, own: bool, keep: Option<&mut Vec<usize>>) {
        let mut after = vec![];
        if let Some((on, off)) = crate::styles_sys::level_style(doc, &num.def.outline_style, lvl).filter(|_| !own) {
            // (a level style with the number in it: what stands behind
            // the number there comes behind the number)
            let mut behind = false;
            for e in on {
                match e {
                    El::Code(Code::ParNum(_)) => behind = true,
                    El::Code(Code::ParNumDef(_)) => {}
                    e if behind => after.push(e),
                    e => {
                        out.push(e);
                        src.push(k);
                        real.push(false);
                    }
                }
            }
            level_off.extend(off);
        }
        let text = num.next(lvl);
        if let Some(kept) = keep {
            kept.push(out.len());
            out.push(El::Code(Code::ParNum(Some(lvl))));
            src.push(k);
            real.push(false);
        } else {
            for c in text.chars() {
                out.push(El::Ch(c));
                src.push(k);
                real.push(false);
            }
        }
        for e in after {
            out.push(e);
            src.push(k);
            real.push(false);
        }
    }
    let mut kept: Vec<usize> = vec![];
    // (`starts`, before a number whose code is the last of `out`: the
    // definition `Explicit::before` asks for, in front of that code; and
    // whether the number can be the number of a list item, otherwise it
    // is written as the text it shows)
    fn item(out: &mut Vec<El>, src: &mut Vec<usize>, real: &mut Vec<bool>, k: usize, ex: &mut Explicit, lvl: u8) -> bool {
        if !ex.on {
            return true;
        }
        let at = out.len() - 1;
        let leads = leads(out, at) && ex.fits(lvl);
        if let Some(d) = if leads { ex.before(lvl) } else { None } {
            out.insert(at, El::Code(Code::ParNumDef(d)));
            src.insert(at, k);
            real.insert(at, false);
        }
        leads
    }
    for (k, e) in doc.els.iter().enumerate() {
        if !level_off.is_empty() && k > 0 && matches!(e, El::Code(Code::HRt | Code::HPg)) {
            // (they belong to the element before the return)
            for x in level_off.drain(..) {
                out.push(x);
                src.push(k - 1);
                real.push(false);
            }
        }
        v.rv.push(out.len());
        match e {
            El::Code(c) if has_places => out.push(crate::styles_sys::with_place(doc, c).map(El::Code).unwrap_or_else(|| e.clone())),
            _ => out.push(e.clone()),
        }
        if starts {
            // (the numbers in a note, header or footer: their text)
            if let Some(c) = out.last().and_then(|e| e.code()).and_then(|c| nested_as_text(doc, c)) {
                *out.last_mut().unwrap() = El::Code(c);
            }
        }
        src.push(k);
        real.push(true);
        let El::Code(c) = e else { continue };
        let exp: Option<Vec<El>> = match c {
            Code::StyleOn(n) | Code::OpenStyle(n) => find_style(doc, n).map(|s| on_els(doc, s)),
            Code::StyleOff(n) => find_style(doc, n).filter(|s| s.kind != StyleKind::Open).map(|s| off_els(doc, s)),
            Code::ParNumDef(d) => {
                let d = ex.def(d);
                if keep {
                    *out.last_mut().unwrap() = El::Code(Code::ParNumDef(d));
                }
                None
            }
            Code::ParNum(_) => {
                let lvl = par_num_level(&out, out.len() - 1);
                let item = item(&mut out, &mut src, &mut real, k, &mut ex, lvl);
                if out.len() > v.rv[k] + 1 {
                    // (a definition went in front of the number)
                    v.rv[k] += 1;
                }
                push_num(&mut out, &mut src, &mut real, k, &mut ex.num, lvl, doc, &mut level_off, false, (keep && item).then_some(&mut kept));
                None
            }
            _ => None,
        };
        if let Some(exp) = exp {
            for x in &exp {
                match x {
                    El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_) | Code::Note { .. } | Code::HeadFoot { .. }) => {}
                    El::Code(Code::ParNum(_)) => {
                        out.push(x.clone());
                        src.push(k);
                        real.push(false);
                        let lvl = par_num_level(&out, out.len() - 1);
                        let item = item(&mut out, &mut src, &mut real, k, &mut ex, lvl);
                        push_num(&mut out, &mut src, &mut real, k, &mut ex.num, lvl, doc, &mut level_off, true, (keep && item).then_some(&mut kept));
                    }
                    El::Code(Code::ParNumDef(d)) => {
                        let d = ex.def(d);
                        if keep {
                            out.push(El::Code(Code::ParNumDef(d)));
                            src.push(k);
                            real.push(false);
                        }
                    }
                    _ => {
                        out.push(x.clone());
                        src.push(k);
                        real.push(false);
                    }
                }
            }
        }
    }
    // the ParNum codes inside the copy must not be expanded again
    // (`keep`: the one with its level, put behind each, stays)
    for (k, e) in out.iter_mut().enumerate() {
        if matches!(e, El::Code(Code::ParNum(_))) && kept.binary_search(&k).is_err() {
            *e = El::Code(Code::Comment(String::new()));
        }
    }
    v.doc.els = out;
    v.src = src;
    v.real = real;
    Some(v)
}

/// The document for the Word part of a .docx, whose lists say where
/// they start (`Explicit`): no definition goes on, a number that cannot
/// be the number of a list item (`leads`) is the text it shows, and so
/// are the numbers in notes, headers and footers.  The styles stay.
/// None: nothing to change.
#[cfg(test)]
pub fn explicit_starts(doc: &Document) -> Option<Document> {
    explicit_starts_with(doc).map(|x| x.0)
}

/// What `docx_stream_but` puts behind a style code: the codes of the style
/// that make text.
fn docx_style_els(doc: &Document, e: &El) -> Vec<El> {
    let structural = |e: &El| matches!(e, El::Ch(_) | El::Code(Code::HRt | Code::HPg | Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::HardSpace | Code::ParNum(_)));
    match e {
        El::Code(Code::StyleOn(n)) => find_style(doc, n).map(|s| on_els(doc, s).into_iter().filter(|x| structural(x)).collect()),
        El::Code(Code::StyleOff(n)) => find_style(doc, n).map(|s| off_els(doc, s).into_iter().filter(|x| structural(x)).collect()),
        El::Code(Code::OpenStyle(n)) => find_style(doc, n).map(|s| on_els(doc, s).into_iter().filter(|x| !matches!(x, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_)))).collect()),
        _ => None,
    }
    .unwrap_or_default()
}

/// `explicit_starts`, and the places in the document it returns of the
/// style codes whose text stands behind them already (a style that
/// brings a number behind text: the number is the text it shows there);
/// `docx_stream_but` adds nothing to those.
pub fn explicit_starts_with(doc: &Document) -> Option<(Document, Vec<usize>)> {
    let has = |v: &[El]| v.iter().any(|e| matches!(e, El::Code(Code::ParNum(_))));
    // (a style in use that brings a number: it may stand behind text)
    let by_style = |e: &El| matches!(e, El::Code(Code::StyleOn(n) | Code::OpenStyle(n)) if find_style(doc, n).is_some_and(|s| has(&on_els(doc, s))));
    let nested = |e: &El| matches!(e, El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) if has(els));
    // (any number may need a list of its own: `Explicit`)
    if !doc.els.iter().any(|e| matches!(e, El::Code(Code::ParNum(_))) || nested(e) || by_style(e)) {
        return None;
    }
    let mut done: Vec<usize> = vec![];
    let mut d = doc.clone();
    let mut ex = Explicit::new(true);
    for e in d.initial_codes.iter_mut() {
        if let El::Code(Code::ParNumDef(def)) = e {
            *def = ex.def(def);
        }
    }
    let mut out: Vec<El> = Vec::with_capacity(doc.els.len() + 16);
    for (k, e) in doc.els.iter().enumerate() {
        match e {
            El::Code(Code::ParNumDef(def)) => out.push(El::Code(Code::ParNumDef(ex.def(def)))),
            El::Code(Code::ParNum(_)) => {
                let lvl = par_num_level(&doc.els, k);
                if leads(&out, out.len()) && ex.fits(lvl) {
                    if let Some(def) = ex.before(lvl) {
                        out.push(El::Code(Code::ParNumDef(def)));
                    }
                    ex.num.next(lvl);
                    out.push(El::Code(Code::ParNum(Some(lvl))));
                } else {
                    out.extend(ex.text(lvl).chars().map(El::Ch));
                }
            }
            El::Code(Code::StyleOn(n) | Code::OpenStyle(n)) => {
                // the numbers a style brings (its tabs before the number count for the level)
                let on = find_style(doc, n).map(|s| on_els(doc, s)).unwrap_or_default();
                // a number of the style that stands behind text (of the
                // paragraph, of the style, or behind another number): no
                // item of a list; the text of the style is written here,
                // the number as the text it shows
                let written = docx_style_els(doc, e);
                if has(&written) {
                    let (at, ex0) = (out.len(), ex.clone());
                    out.push(e.clone());
                    let mut as_text = false;
                    for x in &written {
                        match x {
                            El::Code(Code::ParNum(l)) => {
                                let lvl = l.unwrap_or_else(|| auto_level(&out, out.len())).clamp(1, 8);
                                if leads(&out, out.len()) && ex.fits(lvl) {
                                    if let Some(def) = ex.before(lvl) {
                                        out.push(El::Code(Code::ParNumDef(def)));
                                    }
                                    ex.num.next(lvl);
                                    out.push(El::Code(Code::ParNum(Some(lvl))));
                                } else {
                                    as_text = true;
                                    out.extend(ex.text(lvl).chars().map(El::Ch));
                                }
                            }
                            El::Code(Code::ParNumDef(def)) => out.push(El::Code(Code::ParNumDef(ex.def(def)))),
                            _ => out.push(x.clone()),
                        }
                    }
                    if as_text {
                        done.push(at);
                        continue;
                    }
                    // (every number an item: as it was)
                    out.truncate(at);
                    ex = ex0;
                }
                for (j, x) in on.iter().enumerate() {
                    let lvl = match x {
                        El::Code(Code::ParNum(Some(l))) => *l,
                        El::Code(Code::ParNum(None)) => (auto_level(&doc.els, k) + auto_level(&on, j) - 1).min(8),
                        El::Code(Code::ParNumDef(def)) => {
                            ex.def(def);
                            continue;
                        }
                        _ => continue,
                    };
                    if let Some(def) = ex.before(lvl) {
                        out.push(El::Code(Code::ParNumDef(def)));
                    }
                    ex.num.next(lvl);
                }
                out.push(e.clone());
            }
            El::Code(c) => out.push(nested_as_text(doc, c).map(El::Code).unwrap_or_else(|| e.clone())),
            _ => out.push(e.clone()),
        }
    }
    if done.is_empty() && out == doc.els && d.initial_codes == doc.initial_codes {
        return None;
    }
    d.els = out;
    Some((d, done))
}

/// The virtual stream as a plain document (for printing): style codes and
/// paragraph numbers already replaced by what they stand for.
pub fn flat_document(doc: &Document) -> Option<Document> {
    let v = virtual_stream(doc)?;
    let mut d = doc.clone();
    d.styles.clear();
    d.els = v
        .doc
        .els
        .into_iter()
        .filter(|e| !matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_))))
        .collect();
    Some(d)
}

/// Map a layout of the virtual stream back onto the document's indices.
pub fn remap_layout(l: &mut Layout, v: &Virtual) {
    let vn = v.src.len();
    let n = v.rv.len();
    let dpos = |x: usize| -> usize {
        if x >= vn {
            n
        } else if v.real[x] {
            v.src[x]
        } else {
            v.src[x] + 1
        }
    };
    for line in &mut l.lines {
        let (vs, ve) = (line.start, line.end);
        let (s, e) = (dpos(vs), dpos(ve).max(dpos(vs)));
        let last = line.caret.last().copied().unwrap_or((0, 0));
        let mut caret = Vec::with_capacity(e - s + 1);
        for d in s..=e {
            let rvd = if d >= n { vn } else { v.rv[d] };
            let k = if rvd <= ve { rvd.saturating_sub(vs) } else { ve.saturating_sub(vs) };
            caret.push(line.caret.get(k).copied().unwrap_or(last));
        }
        line.start = s;
        line.end = e;
        line.caret = caret;
        for c in &mut line.cells {
            c.el = v.src.get(c.el).copied().unwrap_or(n);
        }
        for t in &mut line.tab_kinds {
            t.0 = v.src.get(t.0).copied().unwrap_or(n);
        }
    }
    l.note_nums = l.note_nums.iter().map(|(k, x)| (v.src.get(*k).copied().unwrap_or(*k), *x)).collect();
}

/// For .docx export: style codes stay (they become Word styles), and of
/// the style's own codes only what shapes the text (returns, tabs, text)
/// is added; open styles are expanded completely.
///
/// The style codes at the places `done` (in order) have their text
/// behind them already (`explicit_starts_with`).
pub fn docx_stream_but(doc: &Document, done: &[usize]) -> Vec<El> {
    if !doc.els.iter().any(is_style_code) {
        return doc.els.clone();
    }
    let structural = |e: &El| matches!(e, El::Ch(_) | El::Code(Code::HRt | Code::HPg | Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::HardSpace | Code::ParNum(_)));
    let mut out = Vec::with_capacity(doc.els.len());
    for (k, e) in doc.els.iter().enumerate() {
        out.push(e.clone());
        if done.binary_search(&k).is_ok() {
            continue;
        }
        match e {
            El::Code(Code::StyleOn(n)) => {
                if let Some(s) = find_style(doc, n) {
                    out.extend(on_els(doc, s).into_iter().filter(|x| structural(x)));
                }
            }
            El::Code(Code::StyleOff(n)) => {
                if let Some(s) = find_style(doc, n) {
                    out.extend(off_els(doc, s).into_iter().filter(|x| structural(x)));
                }
            }
            El::Code(Code::OpenStyle(n)) => {
                if let Some(s) = find_style(doc, n) {
                    out.extend(on_els(doc, s).into_iter().filter(|x| !matches!(x, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_)))));
                }
            }
            _ => {}
        }
    }
    out
}

/// Is the cursor in outline mode (after an `[Outline On]`)?
pub fn outline_mode(doc: &Document, idx: usize) -> bool {
    crate::layout::rfind_code(&doc.els, idx, crate::layout::K_OUTLINE, |c| match c {
        Code::Outline(on) => Some(*on),
        _ => None,
    })
    .unwrap_or(false)
}

/// The numbering definition in effect at `idx`.
pub fn def_at(doc: &Document, idx: usize) -> ParNumDef {
    doc.initial_codes
        .iter()
        .chain(doc.els[..idx.min(doc.els.len())].iter())
        .rev()
        .find_map(|e| match e {
            El::Code(Code::ParNumDef(d)) => Some(d.clone()),
            _ => None,
        })
        .unwrap_or_else(default_def)
}

/// The paired style the cursor is inside of (innermost), with the index
/// of its `[Style Off]`.
pub fn open_style_at(doc: &Document, idx: usize) -> Option<(String, Option<usize>)> {
    let mut stack: Vec<String> = vec![];
    for e in &doc.els[..idx.min(doc.els.len())] {
        match e {
            El::Code(Code::StyleOn(n)) => stack.push(n.clone()),
            El::Code(Code::StyleOff(n)) => {
                if let Some(p) = stack.iter().rposition(|x| x == n) {
                    stack.remove(p);
                }
            }
            _ => {}
        }
    }
    let name = stack.pop()?;
    let off = doc.els[idx.min(doc.els.len())..].iter().position(|e| *e == El::Code(Code::StyleOff(name.clone()))).map(|p| p + idx);
    Some((name, off))
}

// ------------------------------------------------------------ families

/// The outline family at the cursor: (start, end) element range of the
/// paragraph with the paragraph number and all following paragraphs whose
/// numbers are on a deeper level (or that have no number).
pub fn family_range(doc: &Document, idx: usize) -> Option<(usize, usize)> {
    let els = &doc.els;
    let para_start = |i: usize| els[..i.min(els.len())].iter().rposition(|e| matches!(e, El::Code(Code::HRt | Code::HPg))).map(|p| p + 1).unwrap_or(0);
    let para_end = |i: usize| els[i.min(els.len())..].iter().position(|e| matches!(e, El::Code(Code::HRt | Code::HPg))).map(|p| p + i + 1).unwrap_or(els.len());
    let num_in = |s: usize, e: usize| (s..e).find(|&k| matches!(els[k], El::Code(Code::ParNum(_))));
    // the numbered paragraph at or before the cursor
    let mut s = para_start(idx);
    loop {
        let e = para_end(s);
        if num_in(s, e).is_some() {
            break;
        }
        if s == 0 {
            return None;
        }
        s = para_start(s - 1);
    }
    let level = par_num_level(els, num_in(s, para_end(s))?);
    let mut e = para_end(s);
    while e < els.len() {
        let ne = para_end(e);
        match num_in(e, ne) {
            Some(k) if par_num_level(els, k) <= level => break,
            _ => {}
        }
        e = ne;
    }
    Some((s, e))
}

// ------------------------------------------------------------ libraries

/// Read a style library: a WP 5.x `.STY` file or one we saved.
pub fn load_library(p: &std::path::Path) -> Result<Vec<StyleDef>, String> {
    Ok(load_library_with(p)?.styles)
}

/// A style library: its styles, and the line styles and border styles
/// their codes use (a line style number means one of `lines`).
#[derive(Default)]
pub struct Library {
    pub styles: Vec<StyleDef>,
    pub lines: Vec<crate::linefill::LineDef>,
    pub decos: Vec<(String, crate::linefill::Deco)>,
}

/// The styles of a library file with their line and border styles.
pub fn load_library_with(p: &std::path::Path) -> Result<Library, String> {
    let b = std::fs::read(p).map_err(|e| e.to_string())?;
    if b.starts_with(b"\xFFWPC") {
        return Ok(Library { styles: crate::wp5::read_styles(&b)?, ..Default::default() });
    }
    let s = String::from_utf8_lossy(&b);
    if let Some(rest) = s.strip_prefix("#WPSTYLES 1") {
        let mut l = Library::default();
        for line in rest.lines() {
            if let Some(x) = line.strip_prefix("#style|") {
                l.styles.extend(crate::stream::str_to_style(x));
            } else if let Some(x) = line.strip_prefix("#ldef|") {
                l.lines.extend(crate::linefill::linedef_from_str(x));
            } else if let Some((n, v)) = line.strip_prefix("#bdef|").and_then(|x| x.split_once('|')) {
                l.decos.extend(crate::linefill::deco_from_str(v).map(|d| (crate::stream::unesc(n), d.look())));
            }
        }
        return Ok(l);
    }
    // any document we can open: take its style list
    let d = crate::fileio::load(p).map_err(|e| e.to_string())?;
    Ok(Library { styles: d.styles, lines: d.line_defs, decos: d.deco_defs })
}

pub fn save_library(p: &std::path::Path, styles: &[StyleDef]) -> std::io::Result<()> {
    save_library_with(p, styles, &crate::doc::Document::default())
}

/// A style library with the line styles and border styles of `doc` (the
/// ones its styles' codes may use: earlier versions read only the
/// `#style` lines).
pub fn save_library_with(p: &std::path::Path, styles: &[StyleDef], doc: &crate::doc::Document) -> std::io::Result<()> {
    let mut t = String::from("#WPSTYLES 1\n");
    for s in styles {
        t.push_str(&format!("#style|{}\n", crate::stream::style_to_str(s)));
    }
    for l in &doc.line_defs {
        t.push_str(&format!("#ldef|{}\n", crate::linefill::linedef_to_str(l)));
    }
    for (n, d) in &doc.deco_defs {
        t.push_str(&format!("#bdef|{}|{}\n", crate::stream::esc(n), crate::linefill::deco_to_str(&crate::linefill::Deco { style: Some(crate::linefill::style_ref(n)), ..*d })));
    }
    std::fs::write(p, t)
}

/// Styles of a library (`lib`) into the document in front: the line and
/// border styles their codes use come with them (`carry::adopt`), for
/// the styles that go in.  Returns how many went in.
pub fn merge_library(wp: &mut crate::ui::Wp, mut lib: Library, replace: bool) -> usize {
    for s in lib.styles.iter_mut() {
        let goes = replace || !wp.ed_ref().doc.styles.iter().any(|x| x.name == s.name);
        if goes {
            crate::carry::adopt(wp, &lib.lines, &lib.decos, &mut s.on);
            crate::carry::adopt(wp, &lib.lines, &lib.decos, &mut s.off);
        }
    }
    merge_styles(&mut wp.ed().doc, lib.styles, replace)
}

/// Merge library styles into the document's list.  Returns the names that
/// already existed (replaced only when `replace`).
pub fn merge_styles(doc: &mut Document, lib: Vec<StyleDef>, replace: bool) -> usize {
    let mut n = 0;
    for s in lib {
        match doc.styles.iter_mut().find(|x| x.name == s.name) {
            Some(x) => {
                if replace {
                    *x = s;
                    n += 1;
                }
            }
            None => {
                doc.styles.push(s);
                n += 1;
            }
        }
    }
    doc.styles.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{MonoMetrics, layout};

    fn text(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }

    #[test]
    fn number_formats() {
        let mut n = Numberer::new(preset(1));
        assert_eq!(n.next(1), "I.");
        assert_eq!(n.next(2), "A.");
        assert_eq!(n.next(2), "B.");
        assert_eq!(n.next(3), "1.");
        assert_eq!(n.next(1), "II.");
        assert_eq!(n.next(2), "A.");
        let mut n = Numberer::new(preset(2));
        assert_eq!(n.next(1), "1");
        assert_eq!(n.next(2), "1.1");
        assert_eq!(n.next(3), "1.1.1");
        assert_eq!(n.next(2), "1.2");
        let mut n = Numberer::new(preset(0));
        assert_eq!(n.next(1), "1.");
        assert_eq!(n.next(4), "(1)");
        assert_eq!(n.next(3), "i.");
        assert_eq!(Numberer::new(preset(3)).next(1), "\u{2022}");
        assert_eq!(preset(2).display()[1], ".1");
        assert_eq!(preset(1).display()[4], "(1)");
        assert_eq!(preset(1).preset_index(), Some(1));
    }

    #[test]
    fn def_roundtrip() {
        let mut d = preset(2);
        d.levels[0].start = 3;
        d.outline_style = "Document".into();
        d.enter_inserts = false;
        assert_eq!(str_to_def(&def_to_str(&d)), d);
        let mut d2 = preset(0);
        d2.set_start_text("3.2");
        assert_eq!(d2.levels[0].start, 3);
        assert_eq!(d2.levels[1].start, 2);
        assert_eq!(d2.start_text(), "3.2");
    }

    fn styled_doc() -> Document {
        let mut d = Document::new();
        d.styles.push(StyleDef {
            name: "Head".into(),
            kind: StyleKind::Paired,
            description: "Heading".into(),
            on: vec![El::Code(Code::AttrOn(Attr::Bold)), El::Ch('>')],
            off: vec![El::Code(Code::AttrOff(Attr::Bold)), El::Code(Code::HRt)],
            enter: EnterAction::Off,
            ..Default::default()
        });
        d.els.push(El::Code(Code::StyleOn("Head".into())));
        d.els.extend(text("Title"));
        d.els.push(El::Code(Code::StyleOff("Head".into())));
        d.els.extend(text("Body"));
        d
    }

    #[test]
    fn style_expands_in_layout() {
        let d = styled_doc();
        let l = layout(&d, &MonoMetrics);
        // ">Title" on line 1 in bold, "Body" on its own line (the style's HRt)
        assert_eq!(l.lines.len(), 2, "{:?}", l.lines.iter().map(|x| (x.start, x.end)).collect::<Vec<_>>());
        let t: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
        assert_eq!(t, ">Title");
        assert!(l.lines[0].cells[1].attrs.has(Attr::Bold));
        assert_eq!(l.lines[0].cells[0].el, 0);
        assert_eq!(l.lines[1].start, 7);
        let t: String = l.lines[1].cells.iter().map(|c| c.ch).collect();
        assert_eq!(t, "Body");
        assert!(!l.lines[1].cells[0].attrs.has(Attr::Bold));
        assert_eq!(l.line_of(7), 1);
        assert_eq!(l.line_of(3), 0);
        // caret entries cover start..=end
        assert_eq!(l.lines[0].caret.len(), l.lines[0].end - l.lines[0].start + 1);
        // printing sees the same
        let f = flat_document(&d).unwrap();
        assert_eq!(f.plain_text(0, f.len()), ">Title\nBody");
    }

    #[test]
    fn based_on_places_and_heading_levels_in_layout() {
        // a style based on another: the base's codes act too, on screen and in print
        let mut d = styled_doc();
        d.styles[0].on = vec![El::Ch('>')];
        d.styles[0].off = vec![El::Code(Code::HRt)];
        d.styles[0].based = "Strong".into();
        d.styles.push(StyleDef { name: "Strong".into(), on: vec![El::Code(Code::AttrOn(Attr::Bold))], off: vec![El::Code(Code::AttrOff(Attr::Bold))], based: "Slanted".into(), ..Default::default() });
        d.styles.push(StyleDef { name: "Slanted".into(), on: vec![El::Code(Code::AttrOn(Attr::Italic))], off: vec![El::Code(Code::AttrOff(Attr::Italic))], ..Default::default() });
        let l = layout(&d, &MonoMetrics);
        let a = l.lines[0].cells[1].attrs;
        assert!(a.has(Attr::Bold) && a.has(Attr::Italic));
        let b = l.lines[1].cells[0].attrs;
        assert!(!b.has(Attr::Bold) && !b.has(Attr::Italic));
        let f = flat_document(&d).unwrap();
        assert_eq!(f.els.iter().filter(|e| matches!(e, El::Code(Code::AttrOn(_)))).count(), 2);
        assert_eq!(f.els.iter().filter(|e| matches!(e, El::Code(Code::AttrOff(_)))).count(), 2);
        // a chain that comes round in a file does not hang
        d.styles[2].based = "Head".into();
        assert_eq!(layout(&d, &MonoMetrics).lines.len(), 2);

        // the system style of a place: its codes stand in front of every header A
        let mut d = Document::new();
        d.els.push(El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text("top") }));
        d.els.extend(text("body"));
        assert!(virtual_stream(&d).is_none());
        d.styles.push(StyleDef { name: "HeaderA".into(), kind: StyleKind::Open, on: vec![El::Code(Code::AttrOn(Attr::Italic))], ..Default::default() });
        let f = flat_document(&d).unwrap();
        assert!(matches!(&f.els[0], El::Code(Code::HeadFoot { els, .. }) if els[0] == El::Code(Code::AttrOn(Attr::Italic)) && els.len() == 4));
        assert_eq!(d.els.len(), f.els.len());
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.lines[0].cells.iter().map(|c| c.ch).collect::<String>(), "body");

        // the Headings outline style: no number, the paragraph in the style of its level
        let mut d = Document::new();
        d.els.push(El::Code(Code::ParNumDef(crate::styles_sys::outline_def("Headings").unwrap())));
        d.els.push(El::Code(Code::ParNum(Some(1))));
        d.els.extend(text("Chapter"));
        d.els.push(El::Code(Code::HRt));
        d.els.extend(text("plain"));
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.lines[0].cells.iter().map(|c| c.ch).collect::<String>(), "Chapter");
        assert!(l.lines[0].cells[0].attrs.has(Attr::Bold) && l.lines[0].cells[0].attrs.has(Attr::VeryLarge));
        assert!(!l.lines[1].cells[0].attrs.has(Attr::Bold));
        assert_eq!(l.lines[1].start, 10);
        assert_eq!(l.lines[0].caret.len(), l.lines[0].end - l.lines[0].start + 1);
    }

    #[test]
    fn par_nums_in_layout() {
        let mut d = Document::new();
        for (tabs, t) in [(0, "eins"), (1, "zwei"), (1, "drei"), (0, "vier")] {
            for _ in 0..tabs {
                d.els.push(El::Code(Code::Tab));
            }
            d.els.push(El::Code(Code::ParNum(None)));
            d.els.push(El::Code(Code::Indent));
            d.els.extend(text(t));
            d.els.push(El::Code(Code::HRt));
        }
        let l = layout(&d, &MonoMetrics);
        let lines: Vec<String> = l.lines.iter().map(|x| x.cells.iter().map(|c| c.ch).collect::<String>()).collect();
        assert_eq!(lines[0], "I.eins");
        assert_eq!(lines[1], "A.zwei");
        assert_eq!(lines[2], "B.drei");
        assert_eq!(lines[3], "II.vier");
        // number sits at the tab, text at the next tab stop
        assert_eq!(l.lines[1].cells[0].col, 15);
        let f = flat_document(&d).unwrap();
        assert!(f.plain_text(0, f.len()).contains("II."));
    }

    #[test]
    fn family() {
        let mut d = Document::new();
        for (tabs, t) in [(0, "a"), (1, "b"), (1, "c"), (0, "d")] {
            for _ in 0..tabs {
                d.els.push(El::Code(Code::Tab));
            }
            d.els.push(El::Code(Code::ParNum(None)));
            d.els.extend(text(t));
            d.els.push(El::Code(Code::HRt));
        }
        let (s, e) = family_range(&d, 1).unwrap();
        assert_eq!((s, e), (0, 11));
        let (s, e) = family_range(&d, 5).unwrap();
        assert_eq!((s, e), (3, 7));
    }

    #[test]
    fn edit_els_split() {
        let d = styled_doc();
        let mut s = d.styles[0].clone();
        let els = style_edit_els(&s);
        assert_eq!(els.len(), 5);
        set_style_els(&mut s, els);
        assert_eq!(s, d.styles[0]);
    }
}
