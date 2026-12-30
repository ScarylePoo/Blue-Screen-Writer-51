//! Typing in a long document (issue 66, round 2.0.14): the layout after a
//! character, a return or a tab went into the text or out of it, made
//! from the layout before it.
//!
//! Pass 1 (`layout_lines_from`) notes, every so many lines, the state it
//! has at the start of a paragraph where nothing is open (`Cp`, a
//! checkpoint: no table, no columns, no indent, no drop cap, the line
//! before ended with a return).  After such an edit the pass starts again
//! at the last checkpoint in front of it, with the lines before it as they
//! were, and stops at the first old checkpoint behind the edit where it
//! arrives with the state it had there the last time: from there on the
//! old lines are the lines a whole pass would make, their places in the
//! text moved by what the edit took or added.  It is the same loop that
//! lays out a whole document, started and stopped somewhere else; where a
//! document has anything in it whose lines depend on more than the state
//! and the text from a checkpoint on (`spoils`, and the conditions in
//! `layout_lines_from`), no checkpoints are kept and every relayout is
//! the whole one.  Pagination (pass 2) is done whole, over the codes
//! alone (`CodeCur`), with the heights of the footnotes it knew.

use super::*;
use std::collections::HashMap;

/// So many lines between two checkpoints at least.
const CP_EVERY: usize = 24;

/// The state of pass 1 at the start of a line where nothing is open.
#[derive(Clone)]
pub(super) struct Cp {
    /// The element the line starts with.
    pub i: usize,
    pub st: State,
    pub page: u32,
    pub y: i32,
    /// How many lines, visual rows, tables and hyphenation questions there
    /// were in front of it.
    pub lines: usize,
    pub vrows: usize,
    pub tables: usize,
    pub hyph: usize,
}

/// What a layout keeps for the next one (`relayout_edit`).
#[derive(Clone, Default)]
pub struct Inc {
    pub(super) cps: Vec<Cp>,
    /// The reference marks of the notes in the text (`notes::numbering`).
    pub(super) marks: HashMap<usize, Vec<El>>,
    /// The heights of the footnotes (pass 2).
    pub(super) dims: HashMap<usize, NoteDim>,
    /// The length of the text and what else the layout was made with.
    pub(super) n_els: usize,
    pub(super) env: u64,
}

/// `Layout::inc`: nothing of it shows in the layout's `Debug` text, two
/// layouts are compared without it.
#[derive(Clone, Default)]
pub struct IncSlot(pub(super) Option<Box<Inc>>);

impl std::fmt::Debug for IncSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("_")
    }
}

impl IncSlot {
    /// Can the next layout be made from this one?
    pub fn kept(&self) -> bool {
        self.0.is_some()
    }
}

/// `Layout::codes`: where the codes of the document stand (`code_index`),
/// when the layout knows; and of those the few kinds that the screen asks
/// about in front of every line (`rare_index`), when it knows them too.
#[derive(Clone, Default)]
pub struct CodeIx(pub(super) Option<Vec<usize>>, pub(super) Option<Vec<(usize, u8)>>, pub(super) (usize, usize));

/// Which text a list of codes was made of: where its elements are kept
/// and how many they are.  (A layout made of a changed copy of a document,
/// a header left out that is too high, is not a layout to ask about the
/// codes of the document.)
pub(super) fn stamp(els: &[El]) -> (usize, usize) {
    (els.as_ptr() as usize, els.len())
}

impl std::fmt::Debug for CodeIx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("_")
    }
}

impl CodeIx {
    pub fn get(&self) -> Option<&[usize]> {
        self.0.as_deref()
    }

    /// Are these the lists of this text?
    pub fn is_of(&self, els: &[El]) -> bool {
        self.0.is_none() || self.2 == stamp(els)
    }

    /// Where the codes of the `kinds` stand in `els`, when the layout
    /// knows and its list can be one of this text (the caller says that
    /// the layout is the layout of this text).
    pub fn of_kind(&self, els: &[El], kinds: u8) -> Option<Vec<usize>> {
        let (ix, rare) = (self.0.as_ref()?, self.1.as_ref()?);
        if self.2 != stamp(els) {
            return None;
        }
        let fits = |k: Option<usize>| k.is_none_or(|k| k < els.len() && !els[k].is_char());
        if !fits(ix.first().copied()) || !fits(ix.last().copied()) || !fits(rare.first().map(|x| x.0)) || !fits(rare.last().map(|x| x.0)) {
            return None;
        }
        #[cfg(test)]
        if VERIFY_SCOPE.with(|v| v.get()) {
            assert!(*ix == code_index(els) && *rare == rare_index(els, ix), "a list of codes that is not of the text");
        }
        Some(rare.iter().filter(|x| x.1 & kinds != 0).map(|x| x.0).collect())
    }

    /// Going back from `pos`: the first code of which `f` says something
    /// (with its place), from the list of all codes.  The outer None:
    /// the layout keeps no list that can be one of this text (the caller
    /// says that the layout is the layout of this text).
    pub fn rfind<T>(&self, els: &[El], pos: usize, mut f: impl FnMut(usize, &Code) -> Option<T>) -> Option<Option<T>> {
        let ix = self.0.as_ref()?;
        if self.2 != stamp(els) || ix.last().is_some_and(|&k| k >= els.len()) {
            return None;
        }
        #[cfg(test)]
        if VERIFY_SCOPE.with(|v| v.get()) {
            assert!(*ix == code_index(els), "a list of codes that is not of the text");
        }
        let mut found = None;
        for &k in ix[..ix.partition_point(|&k| k < pos)].iter().rev() {
            // (a place of the list that holds no code: the list is not of this text)
            let c = els[k].code()?;
            found = f(k, c);
            if found.is_some() {
                break;
            }
        }
        Some(found)
    }
}

/// The kinds of codes `rare_index` lists (bits).
pub const K_LANG: u8 = 1;
pub const K_UNKNOWN: u8 = 2;
pub const K_MATH: u8 = 4;
pub const K_OUTLINE: u8 = 8;
pub const K_ATTR: u8 = 16;
/// (the codes `editor::FormatState::apply` reads)
pub const K_FORMAT: u8 = 32;
pub const K_COLOR: u8 = 64;
/// (the codes `fmt::NumState` cares for)
pub const K_NUM: u8 = 128;

/// The kind of a code for `rare_index` (0: none of them; a character, a
/// return and a tab have none: `simple_el`).
pub fn kind_of(c: &Code) -> u8 {
    let k = match c {
        Code::Fmt(crate::fmt::Fmt::Lang(_)) => K_LANG,
        Code::Fmt(crate::fmt::Fmt::Color(..)) => K_COLOR,
        Code::Unknown { .. } => K_UNKNOWN,
        Code::Math(_) => K_MATH,
        Code::Outline(_) => K_OUTLINE,
        Code::LRMargin { .. } | Code::TBMargin { .. } | Code::LineSpacing(_) | Code::Just(_) | Code::Font(_) | Code::TabSet(_) | Code::Hyphenation(_) | Code::WidowOrphan(_) => K_FORMAT,
        c if c.attr().is_some() => K_ATTR,
        _ => 0,
    };
    k | if crate::fmt::NumState::cares(c) { K_NUM } else { 0 }
}

/// Of the codes at `ix`, those of a kind (`kind_of`), with the kind.
pub fn rare_index(els: &[El], ix: &[usize]) -> Vec<(usize, u8)> {
    ix.iter().filter_map(|&k| els[k].code().map(kind_of).filter(|&x| x != 0).map(|x| (k, x))).collect()
}

/// The announcement of `codes_scope`: the text (address, length), the list
/// of `rare_index` (address, length), the number of the announcement
/// (0: nothing is announced).
type Announced = (usize, usize, usize, usize, u64);

thread_local! {
    static SCOPE: std::cell::Cell<Announced> = const { std::cell::Cell::new((0, 0, 0, 0, 0)) };
    static SCOPES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Under test: is an announced list compared with the text each time?
    #[cfg(test)]
    pub static VERIFY_SCOPE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// While this lives, questions about the codes in front of a place
/// (`rfind_code`, `each_code_before`) asked of the announced text are
/// answered from the list of those codes, not by reading all its
/// characters: a screen of a long document asks them for every line
/// (issue 66).  It borrows the text and the list, so neither changes
/// meanwhile.
pub struct CodesScope<'a> {
    was: Announced,
    _held: std::marker::PhantomData<(&'a [El], &'a [(usize, u8)])>,
}

impl Drop for CodesScope<'_> {
    fn drop(&mut self) {
        SCOPE.with(|s| s.set(self.was));
    }
}

/// Announce the lists of `codes` for `els` (the caller says that the
/// layout they come from is the layout of this text as it is now).  None
/// when the layout kept no list or it cannot be one of this text.
pub fn codes_scope<'a>(codes: &'a CodeIx, els: &'a [El]) -> Option<CodesScope<'a>> {
    let (ix, rare) = (codes.0.as_ref()?, codes.1.as_ref()?);
    if codes.2 != stamp(els) {
        return None;
    }
    let fits = |k: Option<usize>| k.is_none_or(|k| k < els.len() && !els[k].is_char());
    if !fits(ix.first().copied()) || !fits(ix.last().copied()) || !fits(rare.first().map(|x| x.0)) || !fits(rare.last().map(|x| x.0)) {
        return None;
    }
    // (under test: they are the lists of this text, whoever changed it)
    #[cfg(test)]
    if VERIFY_SCOPE.with(|v| v.get()) {
        assert!(*ix == code_index(els) && *rare == rare_index(els, ix), "a list of codes that is not of the text shown");
    }
    let n = SCOPES.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    let was = SCOPE.with(|s| s.replace((els.as_ptr() as usize, els.len(), rare.as_ptr() as usize, rare.len(), n)));
    Some(CodesScope { was, _held: std::marker::PhantomData })
}

/// The list announced for exactly this text, for the length of `f`.
fn with_scope<T>(els: &[El], f: impl FnOnce(Option<&[(usize, u8)]>) -> T) -> T {
    let (p, n, rp, rl, g) = SCOPE.with(|s| s.get());
    if g != 0 && p == els.as_ptr() as usize && n == els.len() {
        // SAFETY: the `CodesScope` that set this borrows the list (and the
        // text) until it is dropped, and its drop takes this entry away;
        // the slice does not leave `f`.  (An empty list has no address
        // to read.)
        let rare: &[(usize, u8)] = if rl == 0 { &[] } else { unsafe { std::slice::from_raw_parts(rp as *const (usize, u8), rl) } };
        f(Some(rare))
    } else {
        f(None)
    }
}

/// The number of the announcement that holds for `els` now (answers kept
/// from one line of a screen to the next are good as long as it is the same).
pub fn scope_gen(els: &[El]) -> Option<u64> {
    let (p, n, _, _, g) = SCOPE.with(|s| s.get());
    (g != 0 && p == els.as_ptr() as usize && n == els.len()).then_some(g)
}

/// The last code in `els[from..idx]` of which `f` says something; `f`
/// says something of codes of the `kinds` only (`kind_of`).
pub fn rfind_code_from<T>(els: &[El], from: usize, idx: usize, kinds: u8, mut f: impl FnMut(&Code) -> Option<T>) -> Option<T> {
    let idx = idx.min(els.len());
    let from = from.min(idx);
    with_scope(els, |rare| match rare {
        Some(r) => {
            let (a, b) = (r.partition_point(|x| x.0 < from), r.partition_point(|x| x.0 < idx));
            r[a..b].iter().rev().filter(|x| x.1 & kinds != 0).find_map(|x| els[x.0].code().and_then(&mut f))
        }
        None => els[from..idx].iter().rev().find_map(|e| {
            let c = e.code()?;
            let found = f(c);
            debug_assert!(found.is_none() || kind_of(c) & kinds != 0);
            #[cfg(test)]
            assert!(found.is_none() || kind_of(c) & kinds != 0, "a code of another kind than asked for");
            found
        }),
    })
}

/// The last code in front of element `idx` of which `f` says something.
pub fn rfind_code<T>(els: &[El], idx: usize, kinds: u8, f: impl FnMut(&Code) -> Option<T>) -> Option<T> {
    rfind_code_from(els, 0, idx, kinds, f)
}

/// Every code of the `kinds` in front of element `idx`, in order.
pub fn each_code_before(els: &[El], idx: usize, kinds: u8, mut f: impl FnMut(&Code)) {
    let idx = idx.min(els.len());
    with_scope(els, |rare| match rare {
        Some(r) => {
            for x in r[..r.partition_point(|x| x.0 < idx)].iter().filter(|x| x.1 & kinds != 0) {
                if let Some(c) = els[x.0].code() {
                    f(c);
                }
            }
        }
        None => {
            for c in els[..idx].iter().filter_map(|e| e.code()).filter(|c| kind_of(c) & kinds != 0) {
                f(c);
            }
        }
    })
}

/// Where the codes of a text stand: its elements that are not characters.
pub fn code_index(els: &[El]) -> Vec<usize> {
    els.iter().enumerate().filter(|(_, e)| !matches!(e, El::Ch(_))).map(|(i, _)| i).collect()
}

/// The codes of a text in a range of its elements, asked for line after
/// line: the place of the last answer is where the next search starts.
pub struct CodeCur<'a> {
    ix: &'a [usize],
    at: std::cell::Cell<usize>,
}

impl<'a> CodeCur<'a> {
    pub fn new(ix: &'a [usize]) -> CodeCur<'a> {
        CodeCur { ix, at: std::cell::Cell::new(0) }
    }

    /// The places of the codes among the elements `s..e`.
    pub fn range(&self, s: usize, e: usize) -> &'a [usize] {
        let ix = self.ix;
        let mut a = self.at.get().min(ix.len());
        // (a little further on, as a rule; else found by halving)
        if (a > 0 && ix[a - 1] >= s) || ix.get(a + 16).is_some_and(|&k| k < s) {
            a = ix.partition_point(|&k| k < s);
        } else {
            while a < ix.len() && ix[a] < s {
                a += 1;
            }
        }
        let mut b = a;
        while b < ix.len() && ix[b] < e {
            b += 1;
        }
        self.at.set(a);
        &ix[a..b]
    }
}

/// One edit of the text: at `at`, `removed` elements went (`removed_codes`
/// of them codes) and `inserted` came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Splice {
    pub at: usize,
    pub removed: usize,
    pub removed_codes: usize,
    pub inserted: usize,
}

/// An element that may go into the text or out of it between two layouts
/// made one from the other: a character (not of a right-to-left script: the
/// first of them changes how every line is made), a return, a tab.  None of
/// them changes a note's number, what a header or note starts with, the
/// paper or anything else that is worked out for the whole document.
pub fn simple_el(e: &El) -> bool {
    match e {
        El::Ch(c) => !crate::bidi::is_rtl_char(*c),
        El::Code(Code::HRt | Code::Tab) => true,
        _ => false,
    }
}

/// `simple_el`, or an attribute turned on or off: what it changes is in
/// the state of pass 1 at every line start (`same_state`), and in what the
/// notes behind it may start with (`layout::Starts`: their heights are
/// taken anew).
pub fn ordinary_el(e: &El) -> bool {
    simple_el(e) || matches!(e, El::Code(Code::AttrOn(_) | Code::AttrOff(_)))
}

/// A code with which a document is always laid out whole: its lines, or
/// the lines behind it, depend on more than the state and the text from a
/// checkpoint on (the page a line is on in pass 1: graphics boxes and the
/// text around them, a page number shown in the text; counters; text
/// columns, whose lines are wrapped again for the column they land in;
/// merge codes and how they are shown; the date; footnote numbers that
/// start on each page), or was simply not looked at for this (a drop cap,
/// a paper size in the text, math).
pub(super) fn spoils(c: &Code) -> bool {
    use crate::fmt::Fmt;
    match c {
        Code::GBox(_) | Code::BoxOpt(_) | Code::BoxNewNum(..) | Code::BoxNum | Code::GLine(_) => true,
        Code::ColDef { .. } | Code::ColOn | Code::ColOff => true,
        Code::Merge(_) | Code::MathDef(_) | Code::Math(_) | Code::MathOp(_) | Code::DateCode(_) => true,
        Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_) | Code::ParNum(_) | Code::ParNumDef(_) | Code::Outline(_) => true,
        Code::Fmt(Fmt::Counter { .. } | Fmt::FileName { .. } | Fmt::InsertPgNum(_) | Fmt::PgNum { .. } | Fmt::DropCap { .. } | Fmt::DropCapOpt(_) | Fmt::Paper(_) | Fmt::Subdivide(_) | Fmt::Delay(..) | Fmt::Binding(_)) => true,
        Code::Fmt(Fmt::NoteOpt(o)) => o.per_page,
        _ => false,
    }
}

/// What a layout is made with besides the text: the document's settings
/// and the settings of the program that pass 1 or 2 read.  A layout made
/// with others is not continued.
pub(super) fn env(doc: &Document) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{:?}{:?}{:?}{:?}{:?}", doc.init, doc.initial_codes, doc.opts, doc.nest_start, doc.note_label).hash(&mut h);
    (doc.styles.len(), doc.box_styles.len()).hash(&mut h);
    crate::layout::comments_shown().hash(&mut h);
    GERMAN_DATES.load(std::sync::atomic::Ordering::Relaxed).hash(&mut h);
    // (how hyphenation asks: Setup changes it without a new layout)
    crate::hyph::PROMPT.load(std::sync::atomic::Ordering::Relaxed).hash(&mut h);
    // (what the files opened have said of fonts that are not installed)
    crate::fonts::notes_gen().hash(&mut h);
    (crate::compat::is62("headers"), crate::compat::is62("merge"), crate::dlg::on()).hash(&mut h);
    h.finish()
}

/// Is the body of a document being laid out, not a note, a header or
/// another nested text (they have a page and a start of their own)?
pub(super) fn body(doc: &Document) -> bool {
    doc.nest_start.is_empty()
        && doc.note_label.is_empty()
        && NEST_BOTTOM.with(|b| b.get()).is_none()
        && NEST_TOP.with(|b| b.get()).is_none()
        && NEST_PAGE.with(|b| b.get()).is_none()
        && !NEST_PLAIN.with(|b| b.get())
        && NEST_START.with(|s| s.borrow().is_empty())
}

/// The same state?  (`fixed` is only something remembered about the font.)
fn same_state(a: &State, b: &State) -> bool {
    a.link == b.link
        && a.button == b.button
        && a.rev == b.rev
        && a.left == b.left
        && a.right == b.right
        && a.top == b.top
        && a.bottom == b.bottom
        && a.page_w == b.page_w
        && a.page_h == b.page_h
        && (std::rc::Rc::ptr_eq(&a.font, &b.font) || *a.font == *b.font)
        && (std::rc::Rc::ptr_eq(&a.tabs, &b.tabs) || *a.tabs == *b.tabs)
        && a.just == b.just
        && a.spacing == b.spacing
        && a.attrs.0 == b.attrs.0
        && a.hyph == b.hyph
        && format!("{:?}", a.fx) == format!("{:?}", b.fx)
}

/// Pass 1 started again in the middle of a text (`relayout_edit`).
pub(super) struct Resume {
    /// Where it starts.
    pub a: Cp,
    /// By how many elements the text behind the edit moved.
    pub delta: isize,
    /// Where the edit ends in the text as it is now.
    pub edit_end: usize,
    /// The old checkpoints behind the edit (places as they were), and the
    /// first of them the pass has not gone past.
    pub cands: Vec<Cp>,
    pub next: usize,
    /// The old checkpoint the pass arrived at with the old state.
    pub joined: Option<Cp>,
    /// The old layout in front of `a` …
    pub pre_lines: Vec<Line>,
    pub pre_vrows: Vec<VRow>,
    pub pre_line_vrow: Vec<usize>,
    pub pre_tables: Vec<TableGeom>,
    pub pre_hyph: Vec<(usize, usize, usize)>,
    pub pre_cps: Vec<Cp>,
    /// … and from `a` on.
    pub lines: Vec<Line>,
    pub vrows: Vec<VRow>,
    pub line_vrow: Vec<usize>,
    pub tables: Vec<TableGeom>,
    pub hyph: Vec<(usize, usize, usize)>,
    /// The numbers and marks of the notes, where they stand now.
    pub nums: HashMap<usize, u32>,
    pub marks: HashMap<usize, Vec<El>>,
}

impl Resume {
    /// At the start of a line at element `at` where nothing is open, in
    /// state `st`: is this an old checkpoint behind the edit, reached with
    /// the state it had?
    pub fn joins(&mut self, at: usize, st: &State) -> bool {
        if at < self.edit_end {
            return false;
        }
        let now = |c: &Cp| (c.i as isize + self.delta) as usize;
        while self.next < self.cands.len() && now(&self.cands[self.next]) < at {
            self.next += 1;
        }
        match self.cands.get(self.next) {
            Some(b) if now(b) == at && same_state(st, &b.st) => {
                self.joined = Some(b.clone());
                true
            }
            _ => false,
        }
    }

    /// The old lines from the checkpoint the pass stopped at go behind
    /// the new ones (`l`: all that pass 1 made up to there).
    pub fn finish(self, l: &mut Layout, cps: &mut Vec<Cp>) {
        let Some(b) = self.joined else { return };
        let d = self.delta;
        let mv = |k: usize| (k as isize + d) as usize;
        let dl = l.lines.len() as isize - b.lines as isize;
        let dv = l.vrows.len() as isize - b.vrows as isize;
        let dt = l.tables.len() as isize - b.tables as isize;
        let dh = l.hyph_ask.len() as isize - b.hyph as isize;
        let by = |k: usize, d: isize| (k as isize + d) as usize;
        for mut ln in self.lines.into_iter().skip(b.lines - self.a.lines) {
            if d != 0 {
                ln.start = mv(ln.start);
                ln.end = mv(ln.end);
                for c in &mut ln.cells {
                    c.el = mv(c.el);
                }
                for t in &mut ln.tab_kinds {
                    t.0 = mv(t.0);
                }
                for t in &mut ln.leaders {
                    t.0 = mv(t.0);
                }
                for t in &mut ln.adv {
                    t.0 = mv(t.0);
                }
                if let Some(s) = &mut ln.seg_dx {
                    s.0 = mv(s.0);
                }
            }
            l.lines.push(ln);
        }
        for mut vr in self.vrows.into_iter().skip(b.vrows - self.a.vrows) {
            match &mut vr {
                VRow::Lines(ls) if dl != 0 => {
                    for x in ls.iter_mut() {
                        *x = by(*x, dl);
                    }
                }
                VRow::Border { table, .. } => *table = by(*table, dt),
                _ => {}
            }
            l.vrows.push(vr);
        }
        l.line_vrow.extend(self.line_vrow.into_iter().skip(b.lines - self.a.lines).map(|v| by(v, dv)));
        l.line_col.resize(l.lines.len(), None);
        l.tables.extend(self.tables.into_iter().skip(b.tables - self.a.tables));
        l.hyph_ask.extend(self.hyph.into_iter().skip(b.hyph - self.a.hyph).map(|(x, y, z)| (mv(x), mv(y), mv(z))));
        cps.extend(self.cands.into_iter().skip(self.next).map(|c| Cp { i: mv(c.i), lines: by(c.lines, dl), vrows: by(c.vrows, dv), tables: by(c.tables, dt), hyph: by(c.hyph, dh), ..c }));
    }
}

/// Is a checkpoint due at a line that starts where nothing is open?
pub(super) fn due(cps: &[Cp], lines: usize) -> bool {
    cps.last().is_none_or(|c| lines >= c.lines + CP_EVERY)
}

/// The keys of a map by element moved as the edit moved the elements.
fn moved<T>(m: HashMap<usize, T>, s: &Splice) -> HashMap<usize, T> {
    if s.removed == s.inserted {
        return m;
    }
    m.into_iter().map(|(k, v)| (if k >= s.at + s.removed { k + s.inserted - s.removed } else { k }, v)).collect()
}

/// The layout of `doc`, made from `old`, the layout of the text as it was
/// before the one edit `s` (of simple elements, `simple_el`).  None: not
/// this way (the caller lays out the whole document) — `old` kept no
/// checkpoints, was made with other settings, or does not fit the text.
pub fn relayout_edit(doc: &Document, m: &dyn Metrics, mut old: Layout, s: Splice) -> Option<Layout> {
    let inc = *old.inc.0.take()?;
    let mut codes = old.codes.0.take()?;
    let n = doc.els.len();
    if inc.n_els + s.inserted != n + s.removed || s.at + s.inserted > n || s.at + s.removed > inc.n_els {
        return None;
    }
    if old.wide_cols != 0 || inc.cps.first().is_none_or(|c| c.i != 0) || inc.env != env(doc) || !body(doc) {
        return None;
    }
    if doc.els[s.at..s.at + s.inserted].iter().any(|e| !ordinary_el(e)) || crate::outline::hidden_for(&doc.els).is_some() {
        return None;
    }
    // where the codes stand now
    let lo = codes.partition_point(|&k| k < s.at);
    let hi = codes.partition_point(|&k| k < s.at + s.removed);
    if hi - lo != s.removed_codes {
        return None;
    }
    // (and those of a kind: of what may come and go only the attributes
    // are of one; the ones behind the edit moved)
    let mut rare = old.codes.1.take()?;
    let (rlo, rhi) = (rare.partition_point(|x| x.0 < s.at), rare.partition_point(|x| x.0 < s.at + s.removed));
    if rare[rlo..rhi].iter().any(|x| x.1 != K_ATTR) {
        return None;
    }
    let rare_came: Vec<(usize, u8)> = (s.at..s.at + s.inserted).filter_map(|k| doc.els[k].code().map(kind_of).filter(|&x| x != 0).map(|x| (k, x))).collect();
    // (attributes came or went: what a note behind them starts with may be another)
    let attrs_changed = rlo != rhi || !rare_came.is_empty();
    let rare_came_n = rare_came.len();
    rare.splice(rlo..rhi, rare_came);
    if s.inserted != s.removed {
        for x in &mut rare[rlo + rare_came_n..] {
            x.0 = x.0 + s.inserted - s.removed;
        }
    }
    let came: Vec<usize> = (s.at..s.at + s.inserted).filter(|&k| !matches!(doc.els[k], El::Ch(_))).collect();
    let came_n = came.len();
    codes.splice(lo..hi, came);
    if s.inserted != s.removed {
        for k in &mut codes[lo + came_n..] {
            *k = *k + s.inserted - s.removed;
        }
    }
    // (the codes near the edit are where the list says: a list that does
    // not fit the text is a layout that was not this text's)
    let near = lo.saturating_sub(8)..(lo + came_n + 8).min(codes.len());
    if codes[near].iter().any(|&k| !matches!(doc.els.get(k), Some(El::Code(_)))) || codes.last().is_some_and(|&k| k >= n) {
        return None;
    }
    // the checkpoint to start at, and those behind the edit
    let mut cps = inc.cps;
    let ai = cps.partition_point(|c| c.i < s.at).saturating_sub(1);
    let behind = cps.partition_point(|c| c.i < s.at + s.removed).max(ai + 1);
    let cands = cps.split_off(behind);
    cps.truncate(ai + 1);
    let a = cps[ai].clone();
    if a.lines > old.lines.len() || a.vrows > old.vrows.len() || a.tables > old.tables.len() || a.hyph > old.hyph_ask.len() || old.line_vrow.len() != old.lines.len() {
        return None;
    }
    let r = Resume {
        delta: s.inserted as isize - s.removed as isize,
        edit_end: s.at + s.inserted,
        cands,
        next: 0,
        joined: None,
        lines: old.lines.split_off(a.lines),
        vrows: old.vrows.split_off(a.vrows),
        line_vrow: old.line_vrow.split_off(a.lines),
        tables: old.tables.split_off(a.tables),
        hyph: old.hyph_ask.split_off(a.hyph),
        pre_lines: old.lines,
        pre_vrows: old.vrows,
        pre_line_vrow: old.line_vrow,
        pre_tables: old.tables,
        pre_hyph: old.hyph_ask,
        pre_cps: cps,
        nums: moved(old.note_nums, &s),
        marks: moved(inc.marks, &s),
        a,
    };
    let mut l = layout_lines_from(doc, m, &HashMap::new(), Some(r));
    l.codes = CodeIx(Some(codes), Some(rare), stamp(&doc.els));
    if let Some(i) = l.inc.0.as_mut() {
        i.dims = moved(inc.dims, &s);
        if attrs_changed {
            i.dims.retain(|&k, _| k < s.at);
        }
    }
    paginate(doc, &mut l, m, None);
    crate::gfx::finish(&mut l);
    Some(l)
}

/// Where two layouts of the same text differ, in a few words (None: they
/// are the same; what one keeps for the next layout does not count).
#[allow(dead_code)] // the test build compares with it
pub fn differ(a: &Layout, b: &Layout) -> Option<String> {
    if a.lines.len() != b.lines.len() {
        return Some(format!("{} lines, {}", a.lines.len(), b.lines.len()));
    }
    for (k, (x, y)) in a.lines.iter().zip(&b.lines).enumerate() {
        let (sx, sy) = (format!("{x:?}"), format!("{y:?}"));
        if sx != sy {
            return Some(format!("line {k}:\n{sx}\n{sy}"));
        }
    }
    if a.note_nums != b.note_nums {
        return Some("note numbers".into());
    }
    let part = |l: &Layout| {
        [
            format!("pages {:?}", l.pages),
            format!("page_hf {:?}", l.page_hf),
            format!("page_notes {:?}", l.page_notes),
            format!("vrows {:?}", l.vrows),
            format!("tables {:?}", l.tables),
            format!("line_vrow {:?}", l.line_vrow),
            format!("vrow_y {:?}", l.vrow_y),
            format!("vrow_page {:?}", l.vrow_page),
            format!("drows {:?}", l.drows),
            format!("vrow_drow {:?}", l.vrow_drow),
            format!("parts {:?}", l.parts),
            format!("line_drow {:?}", l.line_drow),
            format!("line_col {:?}", l.line_col),
            format!("col_blocks {:?}", l.col_blocks),
            format!("hyph_ask {:?}", l.hyph_ask),
            format!("page_paper {:?}", l.page_paper),
            format!("boxes {:?}", l.boxes),
            format!("tbl_repeats {:?}", l.tbl_repeats),
            format!("wide_cols {:?}", l.wide_cols),
            format!("codes {:?} {:?}", l.codes.0, l.codes.1),
        ]
    };
    let (pa, pb) = (part(a), part(b));
    pa.iter().zip(&pb).find(|(x, y)| x != y).map(|(x, y)| {
        let at = x.bytes().zip(y.bytes()).position(|(p, q)| p != q).unwrap_or(0);
        let cut = |s: &str| s.chars().skip(at.saturating_sub(60)).take(200).collect::<String>();
        format!("{}\n… {}\n… {}", x.split(' ').next().unwrap_or(""), cut(x), cut(y))
    })
}
