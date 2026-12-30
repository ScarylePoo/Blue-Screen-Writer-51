//! One open document plus everything needed to edit it: cursor, block,
//! typeover, undelete buffer, layout cache.

use crate::doc::*;
use crate::layout::{self, Layout, LineEnd, Metrics, MonoMetrics};
use std::path::PathBuf;

/// A subdocument code shown as a box on the screen: the cursor stops in
/// front of it (above the box) and behind it (below), as in 5.1.
fn boxed(e: &El) -> bool {
    matches!(e, El::Code(Code::Mark(Mark::Subdoc(_) | Mark::SubdocStart(_) | Mark::SubdocEnd(_)))) && crate::layout::comments_shown()
}

/// Codes that occupy no space on screen.  In the normal (non-Reveal)
/// editing screen the cursor glides past them, like WP 5.1.
pub fn is_invisible(e: &El) -> bool {
    match e {
        El::Ch(_) => false,
        El::Code(Code::Fmt(f)) => !f.occupies_space(),
        El::Code(c) => !matches!(
            c,
            Code::HRt
                | Code::HPg
                | Code::Tab
                | Code::Indent
                | Code::DblIndent
                | Code::MarRel
                | Code::HardSpace
                | Code::HardHyphen
                | Code::Note { .. }
                | Code::Mark(Mark::Ref { .. })
                | Code::Merge(_)
                | Code::MathOp(_)
                | Code::ParNum(_)
        ) && !matches!(c, Code::GBox(b) if b.anchor == crate::gfx::Anchor::Char),
    }
}

/// `[Tbl Def][Tbl Opt][Row][Cell]` and `[Row][Cell]` are one unit for the
/// cursor: true where `p` is inside one (between two of its codes).
pub fn in_table_start(els: &[El], p: usize) -> bool {
    p > 0 && matches!(els.get(p - 1), Some(El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row))) && matches!(els.get(p), Some(El::Code(Code::TblOpt(_) | Code::Row | Code::Cell)))
}

/// The place behind the table or row start `p` is in: in its first cell.
pub fn past_table_start(els: &[El], mut p: usize) -> usize {
    while in_table_start(els, p) {
        p += 1;
    }
    p
}

fn attr_code(e: &El) -> Option<(Attr, bool)> {
    e.code().and_then(|c| c.attr())
}

/// The on-codes of the attributes in `bits`, or their off-codes in the
/// opposite order.
fn attr_codes(bits: u32, on: bool) -> Vec<El> {
    let v = crate::doc::AttrSet(bits).iter().map(|a| El::Code(if on { Code::AttrOn(a) } else { Code::AttrOff(a) }));
    if on { v.collect() } else { v.collect::<Vec<_>>().into_iter().rev().collect() }
}

/// The attributes on at `at`, with those a note starts with.
pub(crate) fn attrs_open(doc: &Document, at: usize) -> crate::doc::AttrSet {
    let mut set = crate::doc::AttrSet::default();
    for (a, on) in doc.nest_start.iter().filter_map(attr_code) {
        set.set(a, on);
    }
    for (a, on) in doc.els[..at.min(doc.els.len())].iter().filter_map(attr_code) {
        set.set(a, on);
    }
    set
}

/// A piece of text with whole pairs: `open` are the attributes on where it
/// starts; they are turned on in front, what is on at its end is turned off
/// there.  (Both real programs, for Move, Copy, Save, Append, Undelete:
/// `cd` out of `[BOLD]cd[bold]` is bold wherever it goes.)
pub(crate) fn attrs_whole(piece: &[El], open: crate::doc::AttrSet) -> Vec<El> {
    let mut out = attr_codes(open.0, true);
    let mut set = open;
    for e in piece {
        match attr_code(e) {
            Some((a, true)) if set.has(a) => continue,
            // (nothing between the two)
            Some((a, false)) if set.has(a) && out.iter().rev().take_while(|x| matches!(attr_code(x), Some((_, true)))).any(|x| attr_code(x) == Some((a, true))) => {
                let k = out.iter().rposition(|x| attr_code(x) == Some((a, true))).unwrap();
                out.remove(k);
                set.set(a, false);
                continue;
            }
            // (an off-code with nothing on: it can end what a style has on)
            Some((a, on)) => set.set(a, on),
            None => {}
        }
        out.push(e.clone());
    }
    out.extend(attr_codes(set.0, false));
    out
}

/// Take `s` to `e` out of the text: what stays keeps its attributes.  How
/// many codes stand there for that.
pub(crate) fn drain_whole(doc: &mut Document, s: usize, e: usize) -> usize {
    let (front, behind) = (attrs_open(doc, s), attrs_open(doc, e));
    let codes: Vec<El> = attr_codes(front.0 & !behind.0, false).into_iter().chain(attr_codes(behind.0 & !front.0, true)).collect();
    let n = codes.len();
    doc.els.splice(s..e, codes);
    n
}

/// `piece` as it goes into `doc` at `at`: whole pairs, and the text behind
/// it keeps its attributes.  Where an attribute is on already, 6.2 keeps
/// it for all of the piece; in 5.1 the piece keeps its own from its first
/// code on (measured, runs MSbk3 and MSbk4; there the real 5.1 leaves the
/// text behind the piece plain, which is not copied).
pub(crate) fn attrs_fitted(doc: &Document, piece: &[El], at: usize) -> Vec<El> {
    // (half a pair alone, from Replace or a menu, goes in as it is)
    let half = |p: &[El]| {
        let mut set = crate::doc::AttrSet::default();
        p.iter().filter_map(attr_code).any(|(a, on)| {
            let odd = set.has(a) == on;
            set.set(a, on);
            odd
        }) || set.0 != 0
    };
    if !piece.iter().any(|e| attr_code(e).is_some()) || piece.iter().all(|e| attr_code(e).is_some()) && half(piece) {
        return piece.to_vec();
    }
    // (turned off without having been turned on: on from the start; not
    // in a style, whose attribute such a code can end)
    let (mut seen, mut lone) = (crate::doc::AttrSet::default(), crate::doc::AttrSet::default());
    for e in piece {
        match attr_code(e) {
            Some((a, on)) => {
                if !on && !seen.has(a) {
                    lone.set(a, true);
                }
                seen.set(a, true);
            }
            None if matches!(e, El::Code(Code::StyleOn(_))) => break,
            None => {}
        }
    }
    let whole = attrs_whole(piece, lone);
    let here = attrs_open(doc, at);
    if crate::dlg::on() {
        return whole.into_iter().filter(|e| !attr_code(e).is_some_and(|(a, _)| here.has(a))).collect();
    }
    let mut set = here;
    let mut out = Vec::with_capacity(whole.len());
    for e in whole {
        if let Some((a, on)) = attr_code(&e) {
            if on && set.has(a) {
                continue;
            }
            set.set(a, on);
        }
        out.push(e);
    }
    out.extend(attr_codes(here.0 & !set.0, true));
    out
}

/// Pieces of a text in a new order (Sort, a family of the outline moved):
/// each with the attributes on where it began (`attrs_open`), so that every
/// letter keeps its own.  `front` and `behind`: what is on in front of the
/// whole and has to be on behind it.  Codes go directly in front of the text
/// they are for, never among the codes that start a row or a cell.
pub(crate) fn attrs_flow(parts: &[(crate::doc::AttrSet, Vec<El>)], front: crate::doc::AttrSet, behind: crate::doc::AttrSet) -> Vec<El> {
    fn turn(wait: &mut Vec<El>, set: &mut crate::doc::AttrSet, e: &El) {
        let Some((a, on)) = attr_code(e) else { return };
        if on == set.has(a) {
            return;
        }
        set.set(a, on);
        // (off and on again with nothing between them)
        match wait.iter().rposition(|w| attr_code(w) == Some((a, !on))) {
            Some(k) => drop(wait.remove(k)),
            None => wait.push(e.clone()),
        }
    }
    let (mut out, mut wait, mut set) = (vec![], vec![], front);
    for e in attr_codes(front.0, false) {
        turn(&mut wait, &mut set, &e);
    }
    for (open, piece) in parts {
        for e in attr_codes(open.0, true) {
            turn(&mut wait, &mut set, &e);
        }
        for e in piece {
            if let Some((a, on)) = attr_code(e) {
                // (off with nothing on: it can end what a style has on)
                if !on && !set.has(a) {
                    out.append(&mut wait);
                    out.push(e.clone());
                    continue;
                }
                turn(&mut wait, &mut set, e);
                continue;
            }
            if !(cell_code(e) || matches!(e, El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row | Code::Cell))) {
                out.append(&mut wait);
            }
            out.push(e.clone());
        }
        for e in attr_codes(set.0, false) {
            turn(&mut wait, &mut set, &e);
        }
    }
    for e in attr_codes(behind.0, true) {
        turn(&mut wait, &mut set, &e);
    }
    out.append(&mut wait);
    out
}

/// The settings of a cell, read among the codes it starts with
/// (`[Cell][Join][Cell Lines]` …).
fn cell_code(e: &El) -> bool {
    matches!(e, El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. } | Code::TblName { .. } | Code::Formula(_)))
}

/// `p` when nothing is torn apart by text there; else the place behind the
/// codes it is among: those a cell starts with (text in front of a `[Join]`
/// would end it), `[Col Def][Col On]`, `[Math Def][Math On]`.
pub(crate) fn past_code_group(els: &[El], p: usize) -> usize {
    match (p.checked_sub(1).and_then(|q| els.get(q)), els.get(p)) {
        (Some(El::Code(Code::ColDef { .. })), Some(El::Code(Code::ColOn))) | (Some(El::Code(Code::MathDef(_))), Some(El::Code(Code::Math(true)))) => return p + 1,
        (Some(El::Code(_)), Some(El::Code(_))) => {}
        _ => return p,
    }
    let among = |e: &El| cell_code(e) || attr_code(e).is_some();
    let front = els[..p].iter().rev().find(|e| !among(e));
    if front != Some(&El::Code(Code::Cell)) {
        return p;
    }
    let n = els[p..].iter().take_while(|e| among(e)).count();
    els[p..p + n].iter().rposition(cell_code).map_or(p, |k| p + k + 1)
}

/// Where something inserted at `p` goes: at `p`, unless `p` is among the
/// codes that start a table (`[Tbl Def][Tbl Opt][Row][Cell]`): then before
/// the table, or among those of a later row (`[Row][Cell]`): then into its
/// first cell.  Nothing may stand between them (the .wp5 and .odt writers
/// would have no place for it).  Among the codes a cell starts with: behind
/// them (`past_code_group`).
pub fn insertion_place(els: &[El], p: usize) -> usize {
    if !in_table_start(els, p) {
        return past_code_group(els, p);
    }
    let mut q = p;
    while q > 0 && matches!(els[q - 1], El::Code(Code::TblOpt(_) | Code::Row)) {
        q -= 1;
    }
    if q > 0 && matches!(els[q - 1], El::Code(Code::TblDef { .. })) {
        q - 1
    } else {
        past_code_group(els, past_table_start(els, p))
    }
}

#[cfg(test)]
thread_local! {
    /// Tests: `Editor::settle_table_starts` does nothing (to find the paths
    /// of insertion that would need it).
    pub static NO_SETTLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The place in front of the table or row start `p` is in (`p` itself
/// when it is in none): where something that ends at `p` ends.
pub fn before_table_start(els: &[El], mut p: usize) -> usize {
    while in_table_start(els, p) {
        p -= 1;
    }
    p
}

/// Where the codes that go around the text `s..e` (a block) go: a start
/// among the codes that start a table moves into the first cell, an end
/// among them in front of them; None when nothing is left between.
pub fn insertion_range(els: &[El], s: usize, e: usize) -> Option<(usize, usize)> {
    let n = els.len();
    let (s, e) = (past_table_start(els, s.min(n)), before_table_start(els, e.min(n)));
    (s <= e).then_some((s, e))
}

/// A text stream with whatever stands among the codes that start a table
/// (typed there by an earlier version, or read from a file) moved out:
/// in front of the table, or for a later row into its first cell; None
/// when there is nothing of the kind.  Every writer gets the text so, and
/// a document is read so: nothing is lost on the way.
pub fn lift_table_strays(els: &[El]) -> Option<Vec<El>> {
    // (the texts inside codes first: notes, headers, footers, boxes)
    let mut inner: Option<Vec<El>> = None;
    for (k, e) in els.iter().enumerate() {
        if let Some(c) = lift_nested(e) {
            inner.get_or_insert_with(|| els.to_vec())[k] = c;
        }
    }
    match lift_level(inner.as_deref().unwrap_or(els)) {
        Some(v) => Some(v),
        None => inner,
    }
}

/// The same for a whole document: its text, and the codes of its styles.
pub fn lift_table_strays_doc(d: &Document) -> Option<Document> {
    let els = lift_table_strays(&d.els);
    let mut styles: Option<Vec<crate::doc::StyleDef>> = None;
    for (k, s) in d.styles.iter().enumerate() {
        let (on, off) = (lift_table_strays(&s.on), lift_table_strays(&s.off));
        if on.is_some() || off.is_some() {
            let v = styles.get_or_insert_with(|| d.styles.clone());
            if let Some(on) = on {
                v[k].on = on;
            }
            if let Some(off) = off {
                v[k].off = off;
            }
        }
    }
    if els.is_none() && styles.is_none() {
        return None;
    }
    let mut out = d.clone();
    if let Some(els) = els {
        out.els = els;
    }
    if let Some(styles) = styles {
        out.styles = styles;
    }
    Some(out)
}

/// A code that holds a text (note, header, footer, box) with the strays of
/// the tables in that text lifted; None when there are none.
fn lift_nested(e: &El) -> Option<El> {
    match e {
        El::Code(Code::Note { kind, els }) => lift_table_strays(els).map(|els| El::Code(Code::Note { kind: *kind, els })),
        El::Code(Code::HeadFoot { which, occ, els }) => lift_table_strays(els).map(|els| El::Code(Code::HeadFoot { which: *which, occ: *occ, els })),
        El::Code(Code::GBox(g)) => {
            let (text, caption) = (lift_table_strays(&g.text), lift_table_strays(&g.caption));
            if text.is_none() && caption.is_none() {
                return None;
            }
            let mut g = g.clone();
            if let Some(t) = text {
                g.text = t;
            }
            if let Some(c) = caption {
                g.caption = c;
            }
            Some(El::Code(Code::GBox(g)))
        }
        _ => None,
    }
}

/// `lift_table_strays` on one level of text.  What stands behind a row's
/// codes goes into its first cell; behind `[Tbl Def]` (or a row with no
/// cell after it: malformed input) in front of the table or row.  A stray
/// of codes only (an attribute off, a font) goes in front of the line end
/// before the table, so that no empty line appears there (the writers put
/// a line end before a table that does not start a line); what it turns
/// on or off holds for the table as it did.
fn lift_level(els: &[El]) -> Option<Vec<El>> {
    let unit = |e: &El| matches!(e, El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row));
    let end = |e: &El| matches!(e, El::Code(Code::Cell | Code::TblOff));
    // (a quick look first: a stray follows one of those codes directly)
    if !els.windows(2).any(|w| unit(&w[0]) && !unit(&w[1]) && !end(&w[1])) {
        return None;
    }
    let mut out = Vec::with_capacity(els.len());
    let mut moved = false;
    let mut i = 0;
    while i < els.len() {
        if !unit(&els[i]) {
            out.push(els[i].clone());
            i += 1;
            continue;
        }
        // the unit up to its [Cell]: its codes, and what strayed among them
        let row = !matches!(els[i], El::Code(Code::TblDef { .. }));
        let (mut head, mut strays) = (vec![], vec![]);
        let mut j = i;
        while j < els.len() && !end(&els[j]) && (j == i || !matches!(els[j], El::Code(Code::TblDef { .. }))) {
            if unit(&els[j]) {
                head.push(els[j].clone());
            } else {
                strays.push(els[j].clone());
            }
            j += 1;
        }
        let cell = matches!(els.get(j), Some(El::Code(Code::Cell)));
        if strays.is_empty() {
            out.extend_from_slice(&els[i..j]);
        } else if row && cell {
            out.extend(head);
            out.push(els[j].clone());
            out.extend(strays);
            moved = true;
            j += 1;
        } else {
            // (codes only, and the table starts a line: in front of that
            // line end)
            let codes_only = strays.iter().all(|e| matches!(e, El::Code(Code::AttrOn(_) | Code::AttrOff(_) | Code::Font(_))));
            let at = if codes_only && !row && matches!(out.last(), Some(El::Code(Code::HRt))) { out.len() - 1 } else { out.len() };
            out.splice(at..at, strays);
            out.extend(head);
            moved = true;
        }
        i = j;
    }
    moved.then_some(out)
}

pub struct Editor {
    pub doc: Document,
    pub path: Option<PathBuf>,
    pub cursor: usize,
    pub block_anchor: Option<usize>,
    /// The last block that was on (anchor, cursor): ReselectLastBlock of
    /// the 6.x macros (noted after each key and each macro step).
    pub last_block: Option<(usize, usize)>,
    pub typeover: bool,
    pub modified: bool,
    pub layout: Layout,
    pub top_row: usize,
    pub left_col: i32,
    goal_col: Option<i32>,
    /// Up to three most recent deletions (F1 Undelete), newest first.
    pub undelete: Vec<Vec<El>>,
    pub reveal: bool,
    metrics: Box<dyn Metrics>,
    layout_dirty: bool,
    /// Undo (WP 5.1 had none; this is a modest modern addition).
    undo: UndoLog,
    /// Modification time of `path` when it was last read or written here;
    /// autosave only writes while the file on disk is still that version.
    pub disk_stamp: Option<std::time::SystemTime>,
    /// Content fingerprint of the last saved state (safety net for changes
    /// that did not set `modified`).
    pub clean_fp: Option<u64>,
    /// A failed autosave has been reported.
    pub save_warned: bool,
    /// Block was left on after formatting (Setup option): the next cursor
    /// movement turns it off instead of extending it.
    pub block_kept: bool,
    /// Never-named document: its autosave file (BSW-Unsaved-….docx) and
    /// the fingerprint last written there.
    pub unsaved_file: Option<PathBuf>,
    pub unsaved_fp: Option<u64>,
    /// Where the next typed character continues the current undo step.
    typed_at: Option<usize>,
    /// A number no other layout ever had (Page Mode: are its pages current?).
    pub layout_gen: u64,
    /// The `layout_gen` of the layout this one was made from, when all
    /// that happened to the document between them is one edit of simple
    /// elements in its text (`layout::relayout_edit`).
    pub layout_from: Option<u64>,
    /// What changed in the text since the layout was made, when that is
    /// one edit the layout can go on from (`layout::relayout_edit`).
    pending: Pending,
    /// The piece of the text that changed since the last undo step was
    /// started, when every change since then said where it was
    /// (`dirty_splice`): from this element on, so many elements then, so
    /// many now.  None: not known, the step compares the whole text.
    since: Option<(usize, usize, usize)>,
    /// Nothing stands among the codes that start a table
    /// (`settle_table_starts` looked, and what changed since was looked at).
    settled: bool,
    /// The text has no hidden outline family (looked at when it was laid
    /// out, and nothing but characters, returns and tabs came since).
    no_family: bool,
    /// The text has none of the codes of a table (seen in the layout's
    /// list of codes, and nothing but characters, returns and tabs came
    /// since).
    no_table: bool,
    /// When the text was last compared with what the editor was told (`text_as_told`).
    looked: Option<std::time::Instant>,
    /// The outline shown collapsed (outline.rs): a way of looking at this
    /// open document, never saved.
    pub outline: crate::outline::View,
    /// Table Edit of 6.2 shows the table at the top of the screen: the
    /// view (top row, left column) it had before, given back at the end.
    pub table_view: Option<(usize, i32)>,
    /// Table Edit with Block on (also while a menu opened from it is up):
    /// the cell where the block of cells starts; for the screen only.
    pub cell_block: Option<(usize, usize)>,
    /// The text of a comment on 5.1's own screen for it, a large box
    /// (`comments::area`).
    pub comment_box: bool,
    /// The width of the screen and the interface the comment boxes were
    /// laid out for (`comments::sync`).
    pub comment_view: (u16, bool),
}

/// Is element `j` of `els` text (or a code) that stands among the codes
/// that start a table, behind `[Tbl Def]`, its options or a `[Row]`?
fn table_stray(els: &[El], j: usize) -> bool {
    j > 0
        && j < els.len()
        && matches!(els[j - 1], El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row))
        && !matches!(els[j], El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row | Code::Cell | Code::TblOff))
}

/// From how many elements on a text is laid out from the layout before
/// after a simple edit, and an undo step taken from the piece that changed
/// (some ten pages; under test: every text, so that the whole suite checks
/// both against the whole layout and the whole text).
#[cfg(not(test))]
const QUICK_FROM: usize = 20_000;
#[cfg(test)]
const QUICK_FROM: usize = 0;

/// `Editor::pending`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pending {
    /// Nothing, or what `dirty` does not describe: the whole layout.
    Whole,
    /// One edit of characters, returns and tabs.
    One(layout::Splice),
}

#[cfg(test)]
thread_local! {
    /// Tests: every layout made from the one before is compared with the
    /// layout of the whole document (on, unless a test of speed turns it off).
    pub static VERIFY_QUICK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// Of the quick layouts of a test, which are compared with the whole
    /// layout (`VERIFY_QUICK`): the first and every so-manyth after it.  (All
    /// of them made the suite many times slower: the comparison writes both
    /// layouts out.)  1: every one, as the tests of the quick layout set it.
    pub static VERIFY_EVERY: std::cell::Cell<u64> = std::cell::Cell::new(std::env::var("PF_VERIFY_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(24));
    /// How many layouts were made from the one before / asked for so and made whole.
    pub static QUICK_COUNT: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// The codes a table is made of.
fn table_code(c: &Code) -> bool {
    matches!(c, Code::TblDef { .. } | Code::TblOff | Code::Row | Code::Cell)
}

impl Editor {
    pub fn new() -> Editor {
        let doc = Document::new();
        let metrics: Box<dyn Metrics> = Box::new(crate::fonts::TtfMetrics::new());
        let _ = MonoMetrics;
        let mut layout = layout::layout(&doc, metrics.as_ref());
        crate::rowspace::apply(&mut layout);
        Editor {
            doc,
            path: None,
            cursor: 0,
            block_anchor: None,
            last_block: None,
            typeover: false,
            modified: false,
            layout,
            top_row: 0,
            left_col: 0,
            goal_col: None,
            undelete: Vec::new(),
            reveal: false,
            metrics,
            layout_dirty: false,
            undo: UndoLog::default(),
            disk_stamp: None,
            clean_fp: None,
            save_warned: false,
            block_kept: false,
            unsaved_file: None,
            unsaved_fp: None,
            typed_at: None,
            layout_gen: crate::pagemode::next_gen(),
            layout_from: None,
            pending: Pending::Whole,
            since: None,
            settled: false,
            no_family: false,
            no_table: false,
            looked: None,
            outline: Default::default(),
            table_view: None,
            cell_block: None,
            comment_box: false,
            comment_view: crate::comments::view(),
        }
    }

    pub fn with_doc(doc: Document, path: Option<PathBuf>) -> Editor {
        let mut e = Editor::new();
        e.doc = doc;
        e.path = path;
        e.relayout();
        e
    }

    pub fn set_metrics(&mut self, m: Box<dyn Metrics>) {
        self.metrics = m;
        self.relayout();
    }

    pub fn is_empty(&self) -> bool {
        self.doc.els.is_empty()
    }

    /// Something worth keeping: text other than spaces and returns, or a
    /// picture / text box.
    pub fn has_content(&self) -> bool {
        self.doc.els.iter().any(|e| match e {
            El::Ch(c) => !c.is_whitespace(),
            El::Code(Code::GBox(_)) => true,
            _ => false,
        }) || !self.doc.plain_text(0, self.doc.len()).trim().is_empty()
    }

    /// The font metrics this editor lays out with (Mark Text: Generate).
    pub fn metrics(&self) -> &dyn Metrics {
        self.metrics.as_ref()
    }

    pub fn relayout(&mut self) {
        // (asked for by name: the text may have been changed without a word)
        self.since = None;
        self.settled = false;
        self.no_family = false;
        self.no_table = false;
        self.relayout_after(None);
    }

    /// `relayout`; `edit`: all that changed in the text since the layout
    /// was made (`dirty_splice`): the layout goes on from the one there is
    /// where it can (a long document: issue 66), else it is made whole.
    fn relayout_after(&mut self, edit: Option<layout::Splice>) {
        // (a collapsed outline: the layout of the screen leaves out what is folded away)
        if !self.no_family {
            self.no_family = !crate::outline::has_hidden_family(&self.doc.els);
        }
        let folded = self.outline.begin_known(&self.doc, self.cursor, self.no_family);
        // (what a [Filename] code shows)
        self.doc.file_path = self.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        let quick = match edit {
            Some(s) => layout::relayout_edit(&self.doc, self.metrics.as_ref(), std::mem::take(&mut self.layout), s),
            None => None,
        };
        #[cfg(test)]
        if edit.is_some() {
            let nth = QUICK_COUNT.with(|c| c.get().0);
            QUICK_COUNT.with(|c| c.set((c.get().0 + u64::from(quick.is_some()), c.get().1 + u64::from(quick.is_none()))));
            if let Some(q) = quick.as_ref().filter(|_| VERIFY_QUICK.with(|v| v.get()) && nth % VERIFY_EVERY.with(|v| v.get().max(1)) == 0) {
                let whole = layout::layout(&self.doc, self.metrics.as_ref());
                if let Some(d) = layout::differ(q, &whole) {
                    panic!("the layout made from the one before differs from the whole layout after {edit:?}: {d}");
                }
            }
        }
        self.layout_from = quick.is_some().then_some(self.layout_gen);
        self.layout = match quick {
            Some(l) => l,
            None => layout::layout(&self.doc, self.metrics.as_ref()),
        };
        crate::rowspace::apply(&mut self.layout);
        self.outline.end(folded);
        self.layout_dirty = false;
        if !self.no_table {
            self.no_table = self.layout.codes.rfind(&self.doc.els, self.doc.els.len(), |_, c| table_code(c).then_some(())) == Some(None);
        }
        self.pending = Pending::Whole;
        self.layout_gen = crate::pagemode::next_gen();
        if self.cursor > self.doc.els.len() {
            self.cursor = self.doc.els.len();
        }
    }

    /// `dirty` after one edit that is all that happened to the text since
    /// the layout was made: at `at`, `removed` elements went (`codes` of
    /// them codes; `simple`: nothing but characters, returns, tabs and
    /// attributes on or off, `layout::ordinary_el`) and `inserted` came.
    /// Several of them before the next layout count as one where each
    /// adds to what the one before brought, or takes away next to it.  Anything else that changes the text calls `dirty`
    /// or `relayout`, and the layout is made whole.
    fn dirty_splice(&mut self, at: usize, removed: usize, codes: usize, simple: bool, inserted: usize) {
        let fresh = !self.layout_dirty;
        let (since, settled) = (self.since, self.settled);
        let plain = self.doc.els.get(at..at + inserted).is_some_and(|x| x.iter().all(layout::simple_el));
        let (no_family, no_table) = (self.no_family && plain, self.no_table && plain);
        let was = self.pending;
        self.dirty();
        (self.no_family, self.no_table) = (no_family, no_table);
        let ordinary = simple && self.doc.els.get(at..at + inserted).is_some_and(|x| x.iter().all(layout::ordinary_el));
        self.pending = match was {
            _ if !ordinary => Pending::Whole,
            _ if fresh => Pending::One(layout::Splice { at, removed, removed_codes: codes, inserted }),
            // (one more of what was typed, right in or at what came: all of it came)
            Pending::One(p) if p.removed == 0 && removed == 0 && (p.at..=p.at + p.inserted).contains(&at) => Pending::One(layout::Splice { inserted: p.inserted + inserted, ..p }),
            // (one more of what was deleted, right behind or before what
            // went: all of it went)
            Pending::One(p) if p.inserted == 0 && inserted == 0 && (at == p.at || at + removed == p.at) => {
                Pending::One(layout::Splice { at, removed: p.removed + removed, removed_codes: p.removed_codes + codes, inserted: 0 })
            }
            _ => Pending::Whole,
        };
        // the piece that changed since the undo step began, this edit included
        self.since = since.map(|(lo, was, now)| {
            if was == 0 && now == 0 {
                return (at, removed, inserted);
            }
            let first = lo.min(at);
            let end = (lo + now).max(at + removed);
            (first, end - now + was - first, end - first - removed + inserted)
        });
        // (nothing new among the codes that start a table: the elements
        // that are neighbours now and were not)
        let els = &self.doc.els;
        self.settled = settled && !(at..=at + inserted).any(|j| table_stray(els, j));
    }

    pub(crate) fn dirty(&mut self) {
        self.modified = true;
        self.layout_dirty = true;
        self.pending = Pending::Whole;
        self.since = None;
        self.settled = false;
        self.no_family = false;
        self.no_table = false;
        // (a block whose end was in text that is gone (undo, a deletion
        // behind the cursor) keeps its anchor, as in 2.0.9: Redo or
        // Undelete can bring the text back; whatever uses the block takes
        // it to the end of the text, `block_range`)
    }

    /// While what this gives lives, questions about the codes in front
    /// of a place in the text are answered from the code index of the
    /// layout (`layout::codes_scope`).  None while the layout is not the
    /// layout of the text as it is.
    pub fn codes_scope(&self) -> Option<layout::CodesScope<'_>> {
        if self.layout_dirty {
            return None;
        }
        layout::codes_scope(&self.layout.codes, &self.doc.els)
    }

    /// Where the codes of the `kinds` (`layout::K_COLOR` …) stand in the
    /// text, from the layout.  None while the layout is not the layout of
    /// the text as it is, or keeps no list: look through the text.
    pub fn code_places(&self, kinds: u8) -> Option<Vec<usize>> {
        if self.layout_dirty {
            return None;
        }
        self.layout.codes.of_kind(&self.doc.els, kinds)
    }

    /// Going back from `pos`: the first code of which `f` says something.
    /// From the layout's list of codes while the layout is the layout of
    /// the text as it is (a long text without the code is not read to its
    /// start at every key, issue 66); otherwise through the text.
    fn code_before<T: PartialEq>(&self, pos: usize, mut f: impl FnMut(usize, &Code) -> Option<T>) -> Option<T> {
        let pos = pos.min(self.doc.els.len());
        if !self.layout_dirty {
            if let Some(found) = self.layout.codes.rfind(&self.doc.els, pos, &mut f) {
                // (under test: the answer of the text itself)
                #[cfg(test)]
                assert!(found == (0..pos).rev().find_map(|k| self.doc.els[k].code().and_then(|c| f(k, c))), "the list of codes answers otherwise than the text");
                return found;
            }
        }
        (0..pos).rev().find_map(|k| self.doc.els[k].code().and_then(|c| f(k, c)))
    }

    /// The `[Tbl Def]` of the table open at `pos` (`tables::table_at`).
    pub fn table_def_before(&self, pos: usize) -> Option<usize> {
        self.table_code_before(pos, |k, c| match c {
            Code::TblDef { .. } => Some(Some(k)),
            Code::TblOff => Some(None),
            _ => None,
        })?
    }

    /// Under test: is the text known to have no table?
    #[cfg(test)]
    pub fn knows_no_table(&self) -> bool {
        self.no_table
    }

    /// The `[Cell]` code of the cell open at `pos`.
    pub fn cell_before(&self, pos: usize) -> Option<usize> {
        self.table_code_before(pos, |k, c| match c {
            Code::Cell => Some(Some(k)),
            Code::TblOff | Code::TblDef { .. } | Code::Row => Some(None),
            _ => None,
        })?
    }

    /// `code_before` for an `f` that says something of `table_code`s
    /// only: a text known to have none is not looked through, whether
    /// its layout is made or not.
    fn table_code_before<T: PartialEq>(&self, pos: usize, mut f: impl FnMut(usize, &Code) -> Option<T>) -> Option<T> {
        if self.no_table {
            // (under test: the answer of the text itself)
            #[cfg(test)]
            assert!(!self.doc.els.iter().any(|e| e.code().is_some_and(table_code)), "a table in a text known to have none");
            return None;
        }
        self.code_before(pos, |k, c| if table_code(c) { f(k, c) } else { None })
    }

    /// `tables::leave_covered` at the cursor.
    fn leave_covered(&self, forward: Option<bool>) -> Option<usize> {
        crate::tables::leave_covered_in(&self.doc.els, self.table_def_before(self.cursor)?, self.cursor, forward)
    }

    /// Is an outline collapsed here, or a family of it hidden?
    pub fn outline_active(&self) -> bool {
        self.outline.on() || (!self.no_family && crate::outline::has_hidden_family(&self.doc.els))
    }

    pub fn ensure_layout(&mut self) {
        if self.layout_dirty {
            match self.pending {
                // (a text of a few pages is laid out whole, as it always
                // was: whatever changed it without saying so shows at
                // the next key)
                Pending::One(s) if self.doc.els.len() >= QUICK_FROM => self.relayout_after(Some(s)),
                Pending::One(_) => self.relayout_after(None),
                Pending::Whole => self.relayout_after(None),
            }
        }
    }

    /// Start an undo step: the state before an edit.  (Typing after it is
    /// a step of its own, wherever the cursor is then.)
    pub(crate) fn snapshot(&mut self) {
        // (a long document, now and then: is the text what the editor was told?)
        if self.doc.els.len() >= QUICK_FROM && self.looked.is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(2)) {
            self.text_as_told();
        }
        // (a long document: the piece that changed, where it is known,
        // not the whole text compared and copied: issue 66)
        if !self.since.is_some_and(|c| self.doc.els.len() >= QUICK_FROM && self.undo.snapshot_within(&self.doc.els, self.cursor, c)) {
            self.undo.snapshot(&self.doc.els, self.cursor);
        }
        self.since = Some((0, 0, 0));
        self.typed_at = None;
    }

    /// Is the text what the copy for Undo and the piece noted as changed
    /// since (`since`) say?  The whole text is compared, some 8 ms for 500
    /// pages, so only now and then (`snapshot`).  If something changed it
    /// without telling the editor (`dirty`): false, and the next undo step
    /// compares the whole text, the next layout is a whole one, as in a
    /// short document.  (A belt for the program as released: under test
    /// every undo step of a long text is compared, and every list of codes.)
    pub(crate) fn text_as_told(&mut self) -> bool {
        self.looked = Some(std::time::Instant::now());
        let Some(c) = self.since else { return true };
        if self.undo.told(&self.doc.els, c) {
            return true;
        }
        self.since = None;
        self.settled = false;
        self.no_family = false;
        self.no_table = false;
        self.pending = Pending::Whole;
        self.layout_dirty = true;
        false
    }

    /// Tests: what is noted of the piece that changed since the undo step
    /// began fits the text (else a change was made without a word).
    #[cfg(test)]
    pub(crate) fn since_fits(&self) -> bool {
        let (Some((lo, was, now)), Some((prev, _))) = (self.since, self.undo.last.as_ref()) else { return true };
        let els = &self.doc.els;
        prev.len() + now == els.len() + was && lo + was <= prev.len() && prev[..lo] == els[..lo] && prev[lo + was..] == els[lo + now..]
    }

    /// Replace the whole text stream (sort, merge, math…) as one undo step.
    pub fn set_els(&mut self, els: Vec<El>) {
        self.snapshot();
        self.doc.els = els;
        self.cursor = self.cursor.min(self.doc.els.len());
        self.dirty();
        self.relayout();
    }

    /// The steps for Undo and Redo as they are now (a box that can be
    /// cancelled keeps them, see `undo_restore`).
    pub(crate) fn undo_save(&self) -> UndoLog {
        self.undo.clone()
    }

    /// Undo and Redo as `undo_save` found them.
    pub(crate) fn undo_restore(&mut self, log: UndoLog) {
        self.undo = log;
        self.since = None;
        self.typed_at = None;
    }

    pub fn undo(&mut self) -> bool {
        match self.undo.undo(&self.doc.els) {
            Some((els, cur)) => {
                self.doc.els = els;
                // (codes from before a change of the styles fit them as
                // they are now: `linefill::fit_els`)
                crate::linefill::fit_text(&mut self.doc);
                self.cursor = cur.min(self.doc.els.len());
                self.typed_at = None;
                self.dirty();
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.undo.redo(&self.doc.els, self.cursor) {
            Some((els, cur)) => {
                self.doc.els = els;
                crate::linefill::fit_text(&mut self.doc);
                self.cursor = cur.min(self.doc.els.len());
                self.typed_at = None;
                self.dirty();
                true
            }
            None => false,
        }
    }

    // ---------------------------------------------------------------- cursor

    /// In normal view, move the cursor forward past invisible codes so it
    /// rests right before the next visible element.
    pub fn settle(&mut self) {
        self.settle_at(false);
    }

    /// The same for a cursor that has not moved (the text around it was
    /// changed): its place among attribute codes stays.
    pub fn settle_kept(&mut self) {
        self.settle_at(true);
    }

    /// Reveal Codes closed: the cursor stays where it is, but for places it
    /// cannot be in without them (among the codes that start a table or a
    /// cell, in a cell under a joined one, in text that is not shown).
    pub fn reveal_closed(&mut self) {
        let c = self.cursor.min(self.doc.els.len());
        let folded = !(self.no_family && !self.outline.on()) && self.outline.flags(&self.doc, c).is_some_and(|f| f.get(c).copied().unwrap_or(false));
        if in_table_start(&self.doc.els, c) || past_code_group(&self.doc.els, c) != c || self.hid_at(c) || folded || self.leave_covered(None).is_some() {
            self.settle_kept();
        }
    }

    /// `attrs`: attribute codes stop the cursor (Left and Right of 5.1).
    fn settle_at(&mut self, attrs: bool) {
        if self.reveal {
            return;
        }
        self.cursor = self.after_invisible(self.cursor, true, attrs);
        // never among the codes that start a table or a row (typing there
        // would put text between them)
        if in_table_start(&self.doc.els, self.cursor) {
            self.cursor = past_table_start(&self.doc.els, self.cursor);
            self.cursor = self.after_invisible(self.cursor, true, attrs);
        }
        // never inside a cell hidden under a joined cell
        if let Some(p) = self.leave_covered(None) {
            self.cursor = p;
            self.cursor = self.after_invisible(self.cursor, true, attrs);
        }
        // (an attribute code stopped it among those a cell starts with)
        let p = past_code_group(&self.doc.els, self.cursor);
        if p != self.cursor {
            self.cursor = self.after_invisible(p, true, attrs);
        }
    }

    /// Is the comment at element `i` shown as a box that parts its line?
    /// The cursor stops in front of it and behind it, as at a subdocument.
    fn parted(&self, i: usize) -> bool {
        use crate::layout::DRow;
        if !matches!(self.doc.els.get(i), Some(El::Code(Code::Comment(_)))) {
            return false;
        }
        let d = self.layout.drow_of_line(self.layout.line_of(i));
        let below = self.layout.drows.iter().skip(d + 1).take_while(|r| !matches!(r, DRow::V(_) | DRow::Break(_) | DRow::Part { .. }));
        below.into_iter().any(|r| matches!(r, DRow::Rest { el, .. } if *el == i))
    }

    /// Hidden text that is not shown (the `[HIDDEN]` attribute while the
    /// document's switch is off): the cursor glides over it like over
    /// invisible codes.
    fn hid_at(&self, idx: usize) -> bool {
        self.doc.opts.hide_hidden && self.doc.attrs_at(idx).has(Attr::Hidden)
    }

    /// The first place at or after `c` that is not an invisible code or
    /// unshown hidden text (`cells`: table codes stop the search, `attrs`:
    /// attribute codes do).
    fn after_invisible(&self, mut c: usize, cells: bool, attrs: bool) -> usize {
        let hide = self.doc.opts.hide_hidden;
        let mut hid = self.hid_at(c);
        // (the same for the folded text of a collapsed outline)
        // (no outline collapsed, no hidden family: the text is not read for it)
        let folded = if self.no_family && !self.outline.on() { None } else { self.outline.flags(&self.doc, self.cursor) };
        while c < self.doc.els.len() {
            let e = &self.doc.els[c];
            if cells && matches!(e, El::Code(Code::Cell | Code::Row | Code::TblOff | Code::TblDef { .. })) || boxed(e) || self.parted(c) {
                break;
            }
            if attrs && self.attr_shown(e) && !hid && !folded.as_ref().is_some_and(|f| f[c]) {
                break;
            }
            if let (true, Some((Attr::Hidden, on))) = (hide, e.code().and_then(|x| x.attr())) {
                hid = on;
            }
            if !(is_invisible(e) || (hid || folded.as_ref().is_some_and(|f| f[c])) && !matches!(e, El::Code(Code::HPg))) {
                break;
            }
            c += 1;
        }
        c
    }

    /// The same backwards: the place after the last visible element before `c`.
    fn before_invisible(&self, mut c: usize, attrs: bool) -> usize {
        let hide = self.doc.opts.hide_hidden;
        let mut hid = self.hid_at(c);
        // (no outline collapsed, no hidden family: the text is not read for it)
        let folded = if self.no_family && !self.outline.on() { None } else { self.outline.flags(&self.doc, self.cursor) };
        while c > 0 {
            let e = &self.doc.els[c - 1];
            if attrs && self.attr_shown(e) && !hid && !folded.as_ref().is_some_and(|f| f[c - 1]) {
                break;
            }
            if boxed(e) || self.parted(c - 1) || !(is_invisible(e) || (hid || folded.as_ref().is_some_and(|f| f[c - 1])) && !matches!(e, El::Code(Code::HPg))) {
                break;
            }
            if let (true, Some((Attr::Hidden, on))) = (hide, e.code().and_then(|x| x.attr())) {
                hid = !on;
            }
            c -= 1;
        }
        c
    }

    /// 6.2 without Reveal Codes: how many attribute codes Delete or
    /// Backspace passes without a question (None: there are none).
    /// (Measured, runs MSmv6 L, M, O; R3Amv1 I, J, K.)
    pub(crate) fn attrs_beside(&self, behind: bool) -> Option<usize> {
        if self.reveal || !crate::dlg::on() {
            return None;
        }
        let c = self.cursor.min(self.doc.els.len());
        let n = if behind { self.doc.els[c..].iter().take_while(|e| self.attr_shown(e)).count() } else { self.doc.els[..c].iter().rev().take_while(|e| self.attr_shown(e)).count() };
        // (nothing behind or in front of them: nothing to delete)
        let there = if behind { c + n < self.doc.els.len() } else { c > n };
        (n > 0).then_some(if there { n } else { 0 })
    }

    /// An attribute code (not `[HIDDEN]` while hidden text is not shown).
    fn attr_shown(&self, e: &El) -> bool {
        e.code().and_then(|x| x.attr()).is_some_and(|(a, _)| a != Attr::Hidden || !self.doc.opts.hide_hidden)
    }

    /// 6.2, after Left, Right, Up, Down or End: in front of the
    /// attribute codes behind a character or a tab, not at the start of a
    /// line or a cell, where the cursor is behind them.
    /// (Measured on the real 6.2, round 2.0.14, runs MSmv3, MSmv6, MSmv7,
    /// End, Up and Down: R3Amv1.)
    pub(crate) fn before_attrs(&mut self) {
        if self.reveal || !crate::dlg::on() || self.hid_at(self.cursor) {
            return;
        }
        let c = self.doc.els[..self.cursor].iter().rposition(|e| !self.attr_shown(e)).map_or(0, |p| p + 1);
        let spaced = c > 0 && matches!(&self.doc.els[c - 1], El::Ch(_) | El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::HardSpace | Code::HardHyphen));
        if spaced && !self.hid_at(c) {
            self.cursor = c;
        }
    }

    pub fn cur_line(&mut self) -> usize {
        self.ensure_layout();
        self.layout.line_of(self.cursor)
    }

    /// (page, Ln WPU, Pos WPU) for the status line.
    pub fn status_pos(&mut self) -> (u32, i32, i32) {
        let li = self.cur_line();
        let l = &self.layout.lines[li];
        let (_, pos) = l.caret_of(self.cursor);
        // (behind an advance on the line: where the text there prints)
        let y = l.adv.iter().rev().find(|a| a.0 < self.cursor).map_or(l.y, |a| a.1);
        (l.page, y, pos)
    }

    pub fn caret_col(&mut self) -> i32 {
        let li = self.cur_line();
        self.layout.lines[li].caret_of(self.cursor).0
    }

    /// 5.1 passes one attribute code with every Left and Right, as in
    /// Reveal Codes; 6.2 passes them with the character, see
    /// `before_attrs`.  (Measured on both, round 2.0.14, runs MSmv1, MSmv3.)
    pub fn left(&mut self) {
        self.goal_col = None;
        if self.reveal {
            self.cursor = self.cursor.saturating_sub(1);
            return;
        }
        // step back over invisible codes then one visible element
        // (crossing into the previous table cell is a step of its own:
        // the cursor rests at the end of that cell)
        let attrs = !crate::dlg::on();
        let mut c = self.before_invisible(self.cursor, attrs);
        let own = |e: &El| matches!(e, El::Code(Code::Cell | Code::Row | Code::TblOff | Code::TblDef { .. }));
        let border = self.doc.els[c..self.cursor].iter().rposition(own);
        let crossed = border.is_some();
        if let Some(p) = border {
            // (one cell with every key, also where they are empty)
            let mut p = c + p;
            while in_table_start(&self.doc.els, p) {
                p -= 1;
            }
            c = p;
        }
        if c > 0 && !crossed {
            c -= 1;
        }
        // rest after the codes that precede that element
        self.cursor = c;
        if let Some(p) = self.leave_covered(Some(false)) {
            self.cursor = p;
        }
        self.settle_at(attrs);
        self.before_attrs();
    }

    pub fn right(&mut self) {
        self.goal_col = None;
        if self.reveal {
            self.cursor = (self.cursor + 1).min(self.doc.els.len());
            return;
        }
        let attrs = !crate::dlg::on();
        self.settle_at(attrs);
        let passes = self.cursor < self.doc.els.len();
        if passes {
            self.cursor += 1;
            // [Tbl Def][Row][Cell] and [Row][Cell] are one step: there is
            // no place for the cursor between them
            while self.cursor < self.doc.els.len()
                && matches!(self.doc.els[self.cursor - 1], El::Code(Code::Row | Code::TblDef { .. } | Code::TblOpt(_)))
                && matches!(self.doc.els[self.cursor], El::Code(Code::Row | Code::Cell | Code::TblOpt(_)))
            {
                self.cursor += 1;
            }
            if let Some(p) = self.leave_covered(Some(true)) {
                self.cursor = p;
            }
        }
        self.settle_at(attrs);
        if passes {
            self.before_attrs();
        }
    }

    pub fn vertical(&mut self, delta: isize) {
        use crate::layout::VRow;
        self.ensure_layout();
        let li = self.layout.line_of(self.cursor);
        let goal = match self.goal_col {
            Some(g) => g,
            None => {
                let g = self.layout.lines[li].caret_of(self.cursor).0;
                self.goal_col = Some(g);
                g
            }
        };
        let lay = &self.layout;
        // (in a table: down and up the cells of the column, as in 5.1)
        let cell = if delta.unsigned_abs() == 1 { crate::joined::step(&self.doc.els, lay, li, goal, delta > 0) } else { None };
        let v0 = lay.line_vrow.get(li).copied().unwrap_or(0) as isize;
        let mut tv = v0;
        let mut steps = 0;
        let want = delta.unsigned_abs();
        let mut found = None;
        loop {
            tv += delta.signum();
            if tv < 0 || tv as usize >= lay.vrows.len() {
                break;
            }
            if let VRow::Lines(ls) = &lay.vrows[tv as usize] {
                if !ls.is_empty() {
                    steps += 1;
                    found = Some(tv as usize);
                    if steps >= want {
                        break;
                    }
                }
            }
        }
        let Some(v) = found.or(cell.map(|c| lay.line_vrow[c])) else { return };
        let VRow::Lines(ls) = &lay.vrows[v] else { return };
        // the line (table cell) horizontally closest to the goal column
        let target = cell.unwrap_or_else(|| *ls
            .iter()
            .min_by_key(|&&l| {
                let line = &lay.lines[l];
                let a = line.caret.first().map(|c| c.0).unwrap_or(0);
                let b = line.caret.last().map(|c| c.0).unwrap_or(a);
                if goal < a { a - goal } else if goal > b + 2 { goal - b } else { 0 }
            })
            .unwrap());
        self.cursor = self.layout.idx_at_col(target, goal);
        let g = self.goal_col;
        self.settle_on_line(target);
        // (Reveal Codes: the place in front of the line can be the end of a
        // column too, and count as that line: Down went back up from there)
        if self.reveal && self.cursor < self.layout.lines[target].end && self.layout.line_of(self.cursor) < target {
            self.cursor += 1;
        }
        // (never among the codes that start a table)
        self.cursor = past_table_start(&self.doc.els, self.cursor);
        self.before_attrs();
        self.goal_col = g;
    }

    fn settle_on_line(&mut self, li: usize) {
        // like settle, but never leave the line
        if self.reveal {
            return;
        }
        let line = &self.layout.lines[li];
        let limit = line.end;
        while self.cursor < limit && is_invisible(&self.doc.els[self.cursor]) {
            self.cursor += 1;
        }
    }

    pub fn up(&mut self) {
        self.vertical(-1);
    }
    pub fn down(&mut self) {
        self.vertical(1);
    }

    pub fn line_start(&mut self) {
        let li = self.cur_line();
        self.cursor = past_table_start(&self.doc.els, self.layout.lines[li].start);
        self.goal_col = None;
        self.settle_on_line(li);
    }

    /// Before every code at the beginning of the line (Home,Home,Home,←).
    pub fn line_start_before_codes(&mut self) {
        let li = self.cur_line();
        self.cursor = past_table_start(&self.doc.els, self.layout.lines[li].start);
        self.goal_col = None;
    }

    pub fn line_end(&mut self) {
        let li = self.cur_line();
        let l = &self.layout.lines[li];
        self.cursor = match l.term {
            LineEnd::Soft => {
                // after the trailing spaces but before next line's start
                // – WP puts the cursor on the last space
                l.end.saturating_sub(1).max(l.start)
            }
            LineEnd::Hard | LineEnd::HardPage => l.end - 1,
            LineEnd::Eof | LineEnd::Cell => l.end,
        };
        self.before_attrs();
        self.goal_col = None;
    }

    pub fn doc_start(&mut self) {
        self.cursor = 0;
        self.goal_col = None;
        self.settle();
        // (behind the comments the text starts with, as 5.1 does)
        while !self.reveal && self.parted(self.cursor) {
            self.cursor += 1;
            self.settle();
        }
    }

    pub fn doc_start_before_codes(&mut self) {
        self.cursor = 0;
        self.goal_col = None;
    }

    pub fn doc_end(&mut self) {
        self.cursor = self.doc.els.len();
        self.goal_col = None;
    }

    fn is_word_char(e: &El) -> bool {
        matches!(e, El::Ch(c) if !c.is_whitespace())
    }

    pub fn word_right(&mut self) {
        self.goal_col = None;
        let els = &self.doc.els;
        let mut c = self.cursor;
        while c < els.len() && (Self::is_word_char(&els[c]) || (is_invisible(&els[c]) && !self.reveal)) {
            c += 1;
        }
        while c < els.len() && !Self::is_word_char(&els[c]) {
            c += 1;
        }
        // back up over invisible codes directly in front of the word? No —
        // WP rests after them.
        self.cursor = c;
        self.settle();
    }

    pub fn word_left(&mut self) {
        self.goal_col = None;
        let els = &self.doc.els;
        let mut c = self.cursor;
        while c > 0 && !Self::is_word_char(&els[c - 1]) {
            c -= 1;
        }
        while c > 0 && (Self::is_word_char(&els[c - 1]) || (is_invisible(&els[c - 1]) && !self.reveal)) {
            c -= 1;
        }
        self.cursor = c;
        self.settle();
    }

    pub fn para_down(&mut self) {
        let els = &self.doc.els;
        let mut c = self.cursor;
        while c < els.len() && !matches!(els[c], El::Code(Code::HRt) | El::Code(Code::HPg)) {
            c += 1;
        }
        self.cursor = (c + 1).min(els.len());
        self.goal_col = None;
        self.settle();
    }

    pub fn para_up(&mut self) {
        let els = &self.doc.els;
        let mut c = self.cursor;
        // skip the HRt immediately before
        if c > 0 && matches!(els[c - 1], El::Code(Code::HRt) | El::Code(Code::HPg)) {
            c -= 1;
        }
        while c > 0 && !matches!(els[c - 1], El::Code(Code::HRt) | El::Code(Code::HPg)) {
            c -= 1;
        }
        self.cursor = c;
        self.goal_col = None;
        self.settle();
    }

    pub fn page_move(&mut self, delta: i32) {
        self.ensure_layout();
        let li = self.layout.line_of(self.cursor);
        let page = self.layout.lines[li].page as i32;
        let target = (page + delta).clamp(1, self.layout.pages as i32) as u32;
        if let Some(li) = self.layout.lines.iter().position(|l| l.page == target) {
            self.cursor = self.line_home(li);
        }
        self.goal_col = None;
        self.settle();
    }

    pub fn goto_page(&mut self, page: u32) {
        self.ensure_layout();
        let target = page.clamp(1, self.layout.pages);
        if let Some(li) = self.layout.lines.iter().position(|l| l.page == target) {
            self.cursor = self.line_home(li);
        }
        self.goal_col = None;
        self.settle();
    }

    /// Where the cursor stands at the start of line `li`.  A line that
    /// begins with the codes of a table row (`[Row]`, the `[Cell]` of its
    /// first cell) has its start after them, in the cell: before them the
    /// cursor belongs to the last cell of the row above, which may be on
    /// the page before.  One that begins with a whole table (`[Tbl Def]`)
    /// has it before the table.
    pub fn line_home(&self, li: usize) -> usize {
        let Some(l) = self.layout.lines.get(li) else { return self.cursor };
        let els = &self.doc.els;
        let mut p = l.start;
        // a table that starts the line: before it, as 5.1 puts the cursor
        // there (measured: PgUp, Go To, Ctrl-Home Up, Home Home Up onto a
        // page that begins with a table; Z typed goes in front of it)
        if matches!(els.get(p), Some(El::Code(Code::TblDef { .. }))) {
            return p;
        }
        // ([Tbl Opt] belongs to the unit as `right()` takes it: never
        // between [Tbl Def], [Tbl Opt] and [Row], Reveal Codes on or off)
        while matches!(els.get(p), Some(El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row))) && p < l.end {
            p += 1;
        }
        if matches!(els.get(p), Some(El::Code(Code::Cell))) && p < l.end {
            p += 1;
        }
        // (a line cut short inside the unit: still into the cell)
        past_table_start(els, p)
    }

    /// Go To by the page number the status line shows, as 5.1 does
    /// (checked): from the cursor's page up while the number at the top of
    /// a page is above `n`, or down while it is below; then the top of the
    /// page reached.  Without New Page Numbers this is the physical page.
    /// (Go To of 5.1 leaves its cursor before a New Page Number at the top
    /// of a page, where the status line still shows the old number; here
    /// the cursor goes behind such codes while Reveal Codes is off, and the
    /// status line shows the new number.)
    pub fn goto_page_number(&mut self, n: u32) {
        self.ensure_layout();
        let tops = crate::fmt::page_top_nums(&self.doc, &self.layout);
        let now = crate::fmt::page_num_at(&self.doc, &self.layout, self.cursor);
        let li = self.cur_line();
        let mut p = (self.layout.lines[li].page.max(1) as usize).min(tops.len().max(1));
        if n < now {
            while p > 1 && tops[p - 1] > n {
                p -= 1;
            }
        } else if n > now {
            while p < tops.len() && tops[p - 1] < n {
                p += 1;
            }
        }
        self.goto_page(p as u32);
    }

    pub fn page_top(&mut self) {
        let li = self.cur_line();
        let page = self.layout.lines[li].page;
        if let Some(li) = self.layout.lines.iter().position(|l| l.page == page) {
            self.cursor = self.line_home(li);
        }
        self.settle();
    }

    pub fn page_bottom(&mut self) {
        let li = self.cur_line();
        let page = self.layout.lines[li].page;
        if let Some(l) = self.layout.lines.iter().rev().find(|l| l.page == page) {
            self.cursor = l.start;
        }
        self.line_end();
    }

    // --------------------------------------------------------------- editing

    /// Before anything is inserted: the cursor out of the codes that start
    /// a table (`insertion_place`).
    fn to_insertion_place(&mut self) {
        self.cursor = insertion_place(&self.doc.els, self.cursor.min(self.doc.els.len()));
    }

    /// After every key (and macro step) that changed the text: whatever
    /// still went among the codes that start a table (a path of insertion
    /// that does not ask `insertion_place`) moves out as `lift_table_strays`
    /// moves it on saving: behind `[Tbl Def]` in front of the table, behind
    /// a later `[Row]` into its first cell.  The cursor and the block go
    /// with the text they were at.
    pub fn settle_table_starts(&mut self) {
        #[cfg(test)]
        if NO_SETTLE.with(|n| n.get()) {
            return;
        }
        // (looked at already, and at every edit since: a long document
        // is not read again at every key)
        if !self.layout_dirty || self.settled {
            return;
        }
        let unit = |e: &El| matches!(e, El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row));
        let own = |e: &El| matches!(e, El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row | Code::Cell | Code::TblOff));
        for _ in 0..1000 {
            let els = &self.doc.els;
            let Some(j) = (1..els.len()).find(|&j| table_stray(els, j)) else {
                self.settled = true;
                return;
            };
            let m = j + els[j..].iter().position(own).unwrap_or(els.len() - j);
            let mut q = j - 1;
            while q > 0 && matches!(els[q], El::Code(Code::TblOpt(_) | Code::Row)) && unit(&els[q - 1]) {
                q -= 1;
            }
            let len = m - j;
            // (in coordinates without the strays)
            let t = if matches!(els[q], El::Code(Code::TblDef { .. })) || !matches!(els.get(m), Some(El::Code(Code::Cell))) { q } else { m - len + 1 };
            let moved: Vec<El> = self.doc.els.drain(j..m).collect();
            self.doc.els.splice(t..t, moved);
            let map = |p: usize| -> usize {
                if (j..=m).contains(&p) {
                    return t + (p - j);
                }
                let p = if p > m { p - len } else { p };
                if p >= t {
                    p + len
                } else {
                    p
                }
            };
            self.cursor = map(self.cursor);
            self.block_anchor = self.block_anchor.map(map);
            self.typed_at = None;
            self.dirty();
        }
    }

    pub fn insert_el(&mut self, e: El) {
        self.to_insertion_place();
        self.snapshot_coalesce(&e);
        if self.typeover {
            // (6.2: over the character behind the attribute codes, measured)
            if crate::dlg::on() && !self.reveal && matches!(e, El::Ch(_)) {
                let to = self.cursor + self.doc.els[self.cursor..].iter().take_while(|x| self.attr_shown(x)).count();
                if matches!(self.doc.els.get(to), Some(El::Ch(_))) {
                    self.cursor = to;
                }
            }
            if let El::Ch(_) = e {
                if let Some(El::Ch(_)) = self.doc.els.get(self.cursor) {
                    let was = std::mem::replace(&mut self.doc.els[self.cursor], e);
                    self.cursor += 1;
                    self.dirty_splice(self.cursor - 1, 1, 0, layout::simple_el(&was), 1);
                    return;
                }
            }
        }
        self.doc.els.insert(self.cursor, e);
        self.cursor += 1;
        self.dirty_splice(self.cursor - 1, 0, 0, true, 1);
    }

    fn snapshot_coalesce(&mut self, e: &El) {
        // one undo step per word for typing
        // (a word typed somewhere else, e.g. in the next table cell, is a
        // step of its own)
        let boundary = !matches!(e, El::Ch(c) if !c.is_whitespace());
        if boundary || self.undo.is_empty() || self.typed_at != Some(self.cursor) {
            self.snapshot();
        }
        self.typed_at = Some(self.cursor + 1);
    }

    pub fn insert_char(&mut self, c: char) {
        self.insert_el(El::Ch(c));
        self.goal_col = None;
    }

    pub fn insert_code(&mut self, c: Code) {
        self.to_insertion_place();
        self.snapshot();
        // Auto Code Placement (Setup, Work Like): paragraph and page codes go to the start
        if let Some((at, replace)) = crate::envx::auto_place(self, &c) {
            if replace {
                self.doc.els[at] = El::Code(c);
            } else {
                self.doc.els.insert(at, El::Code(c));
                if at <= self.cursor {
                    self.cursor += 1;
                }
            }
            self.dirty();
            self.goal_col = None;
            return;
        }
        self.doc.els.insert(self.cursor, El::Code(c));
        self.cursor += 1;
        self.dirty_splice(self.cursor - 1, 0, 0, true, 1);
        self.goal_col = None;
    }

    pub fn insert_els(&mut self, els: &[El]) {
        self.to_insertion_place();
        self.snapshot();
        // (from Undelete, the clipboard, a block, another document: line
        // styles and border styles as this document has them)
        // (a table cut apart, or one going into a cell: as text)
        let els = crate::tables::pasted(els, crate::tables::table_at(&self.doc.els, self.cursor).is_some());
        let mut els = attrs_fitted(&self.doc, &els, self.cursor);
        crate::linefill::fit_in(&self.doc, &mut els);
        let tail = self.doc.els.split_off(self.cursor);
        self.doc.els.extend_from_slice(&els);
        self.doc.els.extend(tail);
        self.cursor += els.len();
        self.doc.normalize_attrs_keep(&mut self.cursor);
        self.dirty();
    }

    fn push_undelete(&mut self, els: Vec<El>) {
        if els.is_empty() {
            return;
        }
        self.undelete.insert(0, els);
        self.undelete.truncate(3);
    }

    /// Remove `from..to`; paired attribute codes whose partner remains are
    /// fixed up by normalisation.  Returns removed elements.
    pub fn delete_range(&mut self, from: usize, to: usize, remember: bool) -> Vec<El> {
        let to = to.min(self.doc.els.len());
        if from >= to {
            return vec![];
        }
        self.snapshot();
        // (the attributes in front of the range and behind it)
        let with_attrs = self.doc.els[from..to].iter().any(|e| attr_code(e).is_some());
        let front = if with_attrs || remember { attrs_open(&self.doc, from) } else { Default::default() };
        let behind = if with_attrs { attrs_open(&self.doc, to) } else { front };
        // A table that lies only partly in the range keeps its structure
        // ([Row], [Cell] …): only the text in its cells goes.
        let mut whole = false;
        let mut kept = 0;
        let removed: Vec<El> = match crate::tables::protected_in(&self.doc.els, from, to) {
            None => {
                whole = true;
                let removed: Vec<El> = self.doc.els.drain(from..to).collect();
                if self.cursor > to {
                    self.cursor -= to - from;
                } else if self.cursor > from {
                    self.cursor = from;
                }
                removed
            }
            Some(keep) => {
                let tail = self.doc.els.split_off(to);
                let mid = self.doc.els.split_off(from);
                let mut removed = Vec::new();
                let mut gone_before_cursor = 0;
                for (k, el) in mid.into_iter().enumerate() {
                    if keep[k] {
                        kept += 1;
                        self.doc.els.push(el);
                    } else {
                        if from + k < self.cursor {
                            gone_before_cursor += 1;
                        }
                        removed.push(el);
                    }
                }
                self.doc.els.extend(tail);
                self.cursor -= gone_before_cursor;
                removed
            }
        };
        let len = self.doc.els.len();
        if kept == 0 && removed.iter().all(|e| attr_code(e).is_some()) {
            // (only attribute codes: their partners go too, as 5.1 deletes
            // a pair)
            self.drop_orphan_partners(&removed, from);
        } else if front != behind {
            // half a pair went with the text: what stays keeps its
            // attributes (measured on 5.1 and 6.2, runs MSbk1 to MSbk4)
            let at = past_code_group(&self.doc.els, from + kept);
            let codes: Vec<El> = attr_codes(front.0 & !behind.0, false).into_iter().chain(attr_codes(behind.0 & !front.0, true)).collect();
            if self.cursor >= at {
                self.cursor += codes.len();
            }
            self.doc.els.splice(at..at, codes);
        }
        let whole = whole && len == self.doc.els.len();
        if remember {
            self.push_undelete(attrs_whole(&removed, front));
        }
        // (one piece of characters, returns, tabs and attributes, and no
        // partner outside went with it)
        if whole && removed.iter().all(layout::ordinary_el) {
            self.dirty_splice(from, removed.len(), removed.iter().filter(|e| !e.is_char()).count(), true, 0);
        } else {
            self.dirty();
        }
        removed
    }

    fn drop_orphan_partners(&mut self, removed: &[El], at: usize) {
        let _ = at;
        let mut bal: std::collections::HashMap<Attr, i32> = Default::default();
        for e in removed {
            if let Some((a, on)) = e.code().and_then(|c| c.attr()) {
                *bal.entry(a).or_default() += if on { 1 } else { -1 };
            }
        }
        for (a, b) in bal {
            if b > 0 {
                // removed an ON without its OFF: remove next OFF after cursor
                if let Some(i) = (self.cursor..self.doc.els.len())
                    .find(|&i| self.doc.els[i] == El::Code(Code::AttrOff(a)))
                {
                    self.doc.els.remove(i);
                }
            } else if b < 0 {
                if let Some(i) = (0..self.cursor).rev().find(|&i| self.doc.els[i] == El::Code(Code::AttrOn(a))) {
                    self.doc.els.remove(i);
                    self.cursor -= 1;
                }
            }
        }
    }

    /// Delete one element at index `i`, deleting a paired partner too.
    pub fn delete_at(&mut self, i: usize) -> bool {
        if i >= self.doc.els.len() {
            return false;
        }
        self.snapshot();
        let partner = self.doc.partner_of(i);
        let removed = self.doc.els.remove(i);
        let (alone, code) = (partner.is_none() && layout::simple_el(&removed), !removed.is_char());
        if self.cursor > i {
            self.cursor -= 1;
        }
        if let Some(p) = partner {
            let p = if p > i { p - 1 } else { p };
            self.doc.els.remove(p);
            if self.cursor > p {
                self.cursor -= 1;
            }
        }
        if removed.is_char() || matches!(removed, El::Code(Code::HRt | Code::Tab | Code::HPg)) {
            // single characters join the last undelete entry if adjacent
            if let Some(last) = self.undelete.first_mut() {
                if last.len() < 512 && last.iter().all(|e| e.is_char()) && removed.is_char() {
                    last.push(removed);
                } else {
                    self.push_undelete(vec![removed]);
                }
            } else {
                self.push_undelete(vec![removed]);
            }
        } else if partner.is_none() && !crate::tables::is_structure(&removed) && !matches!(removed, El::Code(Code::TblDef { .. })) {
            // a code deleted on its own ([Note Num], [Tab Set] …) comes back with Undelete too
            self.push_undelete(vec![removed]);
        }
        if alone {
            self.dirty_splice(i, 1, usize::from(code), true, 0);
        } else {
            self.dirty();
        }
        true
    }

    /// Index of the element Backspace would delete (normal view: skip
    /// invisible codes).  Returns None at document start.
    pub fn backspace_target(&self) -> Option<usize> {
        let mut c = self.cursor;
        if self.reveal {
            return c.checked_sub(1);
        }
        c = self.before_invisible(c, false);
        c.checked_sub(1)
    }

    pub fn del_target(&self) -> Option<usize> {
        let mut c = self.cursor;
        if !self.reveal {
            c = self.after_invisible(c, false, false);
        }
        if c < self.doc.els.len() { Some(c) } else { None }
    }

    pub fn delete_word(&mut self) {
        // Ctrl-Backspace: delete the word at the cursor plus trailing space
        let els = &self.doc.els;
        // (the word behind the attribute codes the cursor is in front of)
        let at = self.cursor + els[self.cursor..].iter().take_while(|e| self.attr_shown(e)).count();
        let at = if !self.reveal && els.get(at).is_some_and(Self::is_word_char) && (self.cursor == 0 || !Self::is_word_char(&els[self.cursor - 1])) { at } else { self.cursor };
        let mut a = at;
        let mut b = at;
        if b < els.len() && !Self::is_word_char(&els[b]) && a > 0 && Self::is_word_char(&els[a - 1]) {
            // on a space after a word → delete previous word
            b = a;
        }
        while a > 0 && Self::is_word_char(&els[a - 1]) {
            a -= 1;
        }
        while b < els.len() && Self::is_word_char(&els[b]) {
            b += 1;
        }
        while b < els.len() && matches!(els[b], El::Ch(' ')) {
            b += 1;
        }
        self.cursor = a;
        self.delete_range(a, b, true);
        self.settle();
    }

    pub fn delete_word_left(&mut self) {
        let els = &self.doc.els;
        let mut a = self.cursor;
        while a > 0 && Self::is_word_char(&els[a - 1]) {
            a -= 1;
        }
        let b = self.cursor;
        self.delete_range(a, b, true);
    }

    pub fn delete_word_right(&mut self) {
        // (the word behind the attribute codes the cursor is in front of)
        if !self.reveal {
            self.cursor += self.doc.els[self.cursor..].iter().take_while(|e| self.attr_shown(e)).count();
        }
        let els = &self.doc.els;
        let mut b = self.cursor;
        while b < els.len() && Self::is_word_char(&els[b]) {
            b += 1;
        }
        while b < els.len() && matches!(els[b], El::Ch(' ')) {
            b += 1;
        }
        let a = self.cursor;
        self.delete_range(a, b, true);
    }

    pub fn delete_eol(&mut self) {
        let li = self.cur_line();
        let l = &self.layout.lines[li];
        let end = match l.term {
            LineEnd::Hard | LineEnd::HardPage => l.end - 1,
            _ => l.end,
        };
        let a = self.cursor;
        // keep codes (WP 5.1 only deletes text to EOL, codes stay)
        let removed: Vec<usize> = (a..end).filter(|&i| !matches!(self.doc.els[i], El::Code(_)) || matches!(self.doc.els[i], El::Code(Code::Tab | Code::HardSpace))).collect();
        if removed.is_empty() {
            return;
        }
        self.snapshot();
        let mut saved = Vec::new();
        for &i in removed.iter().rev() {
            saved.insert(0, self.doc.els.remove(i));
        }
        self.push_undelete(saved);
        self.dirty();
    }

    pub fn delete_eop(&mut self) {
        let li = self.cur_line();
        let page = self.layout.lines[li].page;
        let end = self
            .layout
            .lines
            .iter()
            .rev()
            .find(|l| l.page == page)
            .map(|l| l.end)
            .unwrap_or(self.doc.els.len());
        let a = self.cursor;
        self.delete_range(a, end, true);
    }

    /// Bold/Underline/etc. key without block: the pair goes in with the
    /// cursor between; pressing again brings the off-code in front of the
    /// cursor, before the off-codes of other attributes, which stay on
    /// (`[BOLD]a[UND]b[bold]|[und]`); a pair with nothing typed goes away
    /// again.  6.2 keeps no pair of codes of one attribute beside each
    /// other: on again right behind the off-code takes that code away.
    /// (Measured on both, round 2.0.14.)
    pub fn toggle_attr(&mut self, a: Attr) {
        self.to_insertion_place();
        let six = crate::dlg::on();
        let at = self.cursor.min(self.doc.els.len());
        let is = |e: &El, on: bool| e.code().and_then(|c| c.attr()) == Some((a, on));
        // the code of this attribute right before the cursor (6.2 looks
        // through the codes of other attributes): where, and is it on
        let before = {
            let els = &self.doc.els;
            let run = els[..at].iter().rposition(|e| e.code().and_then(|c| c.attr()).is_none()).map_or(0, |p| p + 1);
            let from = if six { run } else { at.saturating_sub(1).max(run) };
            (from..at).rev().find(|&k| is(&els[k], true) || is(&els[k], false)).map(|k| (k, is(&els[k], true)))
        };
        // already sitting before the matching off code?
        let off = self.doc.els[at..].iter().take_while(|e| matches!(e, El::Code(Code::AttrOff(_)))).position(|e| is(e, false)).map(|k| at + k);
        if let Some(c) = off {
            if let Some((k, true)) = before {
                self.snapshot();
                self.doc.els.remove(c);
                self.doc.els.remove(k);
                self.cursor = at - 1;
                self.dirty();
                return;
            }
            if c > at {
                self.snapshot();
                let code = self.doc.els.remove(c);
                self.doc.els.insert(at, code);
                self.dirty();
            }
            self.cursor = at + 1;
            return;
        }
        // (a note that starts with the attribute on, behind
        // `[BOLD][Ftn Opt][bold]`: on until a code of the note says
        // otherwise; 5.1 puts `[bold]…[BOLD]` in there, measured, FAb1)
        let from_start = self.doc.nest_start.contains(&El::Code(Code::AttrOn(a))) && !self.doc.els[..self.cursor.min(self.doc.els.len())].iter().any(|e| matches!(e.code().and_then(|c| c.attr()), Some((x, _)) if x == a));
        if self.doc.attrs_at(self.cursor).has(a) || from_start {
            // inside attributed text: insert an off/on pair
            self.snapshot();
            if let (true, Some((k, true))) = (six, before) {
                // (6.2: right behind the on-code it moves behind the cursor)
                let code = self.doc.els.remove(k);
                self.doc.els.insert(at - 1, code);
                self.cursor = at - 1;
                self.dirty();
                return;
            }
            self.doc.els.insert(self.cursor, El::Code(Code::AttrOff(a)));
            self.doc.els.insert(self.cursor + 1, El::Code(Code::AttrOn(a)));
            self.cursor += 1;
            self.dirty_splice(self.cursor - 1, 0, 0, true, 2);
            return;
        }
        self.snapshot();
        if let (true, Some((k, false))) = (six, before) {
            // (6.2: on again behind the off-code; off and on right after
            // each other inside the text leave nothing)
            let code = self.doc.els.remove(k);
            self.cursor = at - 1;
            if self.doc.els.get(at - 1).is_some_and(|e| is(e, true)) {
                self.doc.els.remove(at - 1);
            } else {
                self.doc.els.insert(at - 1, code);
            }
            self.dirty();
            return;
        }
        self.doc.els.insert(self.cursor, El::Code(Code::AttrOn(a)));
        self.doc.els.insert(self.cursor + 1, El::Code(Code::AttrOff(a)));
        self.cursor += 1;
        self.dirty_splice(self.cursor - 1, 0, 0, true, 2);
    }

    /// Apply an attribute to the block range.  The cursor: behind a block
    /// made forward (in 6.2 in front of the off-code), at the start of one
    /// made backward, behind the on-code (measured on 5.1 and 6.2).
    pub fn attr_block(&mut self, a: Attr) {
        self.attr_block_to(a, false);
    }

    /// The same; `behind`: the cursor behind the off-code whichever way the
    /// block was made (it is to stay on, `Wp::keep_block`).
    pub(crate) fn attr_block_to(&mut self, a: Attr, behind: bool) {
        if let Some((s, e)) = self.block_range() {
            // (a block end among the codes that start a table: the codes
            // go into its first cell or in front of it, `insertion_range`)
            let Some((s, e)) = insertion_range(&self.doc.els, s, e) else {
                self.block_anchor = None;
                return;
            };
            let back = self.block_anchor.is_some_and(|b| b > self.cursor);
            self.snapshot();
            // (6.2 puts the pair inside the codes at the ends of the block,
            // measured, run R3Amv1)
            let (mut s, mut e) = (s, e);
            if crate::dlg::on() && self.doc.els[s..e].iter().any(|x| attr_code(x).is_none()) {
                s += self.doc.els[s..e].iter().take_while(|x| attr_code(x).is_some()).count();
                e -= self.doc.els[s..e].iter().rev().take_while(|x| attr_code(x).is_some()).count();
            }
            // (already on behind the block: it stays on there)
            let runs_on = attrs_open(&self.doc, e).has(a);
            // (all of the block gets it: its own codes for it go)
            for i in (s..e).rev() {
                if attr_code(&self.doc.els[i]).is_some_and(|x| x.0 == a) {
                    self.doc.els.remove(i);
                    e -= 1;
                }
            }
            let mut n = 1;
            self.doc.els.insert(e, El::Code(Code::AttrOff(a)));
            if runs_on {
                self.doc.els.insert(e + 1, El::Code(Code::AttrOn(a)));
                n = 2;
            }
            let on = usize::from(!attrs_open(&self.doc, s).has(a));
            if on == 1 {
                self.doc.els.insert(s, El::Code(Code::AttrOn(a)));
            }
            let mut cur = if behind { e + on + n } else if back { s + on } else { e + on + n * usize::from(!crate::dlg::on()) };
            self.doc.normalize_attrs_keep(&mut cur);
            self.cursor = cur.min(self.doc.els.len());
            self.block_anchor = None;
            self.dirty();
        }
    }

    /// Note the block that is on (for ReselectLastBlock).
    pub fn note_block(&mut self) {
        if let Some(a) = self.block_anchor {
            self.last_block = Some((a, self.cursor));
        }
    }

    pub fn block_range(&self) -> Option<(usize, usize)> {
        let n = self.doc.els.len();
        let (a, cur) = (self.block_anchor?.min(n), self.cursor.min(n));
        let (s, e) = if a <= cur { (a, cur) } else { (cur, a) };
        Some((s, e))
    }

    pub fn block_els(&self) -> Option<Vec<El>> {
        let (s, e) = self.block_range()?;
        Some(self.range_els(s, e))
    }

    /// The text from `s` to `e` as it is taken along (Move, Copy, Save of a
    /// block): with the attributes its letters have there, whole pairs.
    pub(crate) fn range_els(&self, s: usize, e: usize) -> Vec<El> {
        attrs_whole(&crate::tables::copy_range(&self.doc.els, s, e), attrs_open(&self.doc, s))
    }

    pub fn delete_block(&mut self) -> Option<Vec<El>> {
        let (s, e) = self.block_range()?;
        // what a Move takes along (cells of a partly blocked table as
        // tabbed text)
        let taken = self.block_els();
        self.block_anchor = None;
        self.cursor = s;
        // (nothing but one code of a pair: the letters beside it keep the
        // attribute, as in 5.1, run MSbk5)
        if s < e && self.doc.els[s..e].iter().all(|x| attr_code(x).is_some()) && attrs_open(&self.doc, s) != attrs_open(&self.doc, e) {
            return taken;
        }
        self.delete_range(s, e, true);
        taken
    }

    pub fn undelete_restore(&mut self, which: usize) {
        if let Some(els) = self.undelete.get(which).cloned() {
            self.insert_els(&els);
            self.before_attrs();
        }
    }

    /// Case conversion of block (Shift-F3 with block on).
    pub fn block_case(&mut self, upper: bool) {
        if let Some((s, e)) = self.block_range() {
            self.snapshot();
            for i in s..e {
                if let El::Ch(c) = self.doc.els[i] {
                    let n: String = if upper { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
                    if n.chars().count() == 1 {
                        self.doc.els[i] = El::Ch(n.chars().next().unwrap());
                    }
                }
            }
            self.block_anchor = None;
            self.dirty();
        }
    }

    /// Insert a format code, replacing an identical-kind code immediately
    /// before the cursor (WP replaces rather than stacking).
    pub fn insert_format(&mut self, c: Code) {
        let same_kind = |a: &Code, b: &Code| match (a, b) {
            (Code::Fmt(x), Code::Fmt(y)) => x.same_kind(y),
            _ => std::mem::discriminant(a) == std::mem::discriminant(b),
        };
        self.to_insertion_place();
        if self.cursor > 0 {
            if let El::Code(prev) = &self.doc.els[self.cursor - 1] {
                if same_kind(prev, &c) {
                    self.snapshot();
                    self.doc.els[self.cursor - 1] = El::Code(c);
                    self.dirty();
                    return;
                }
            }
        }
        self.insert_code(c);
    }

    /// Format codes like margins take effect from the start of the
    /// paragraph in WP 5.1 when inserted at its beginning; we insert at
    /// the start of the current line if the cursor is at line start.
    pub fn format_state_at(&self, idx: usize) -> FormatState {
        let mut f = FormatState::from_init(&self.doc.init);
        for e in self.doc.initial_codes.iter().chain(&self.doc.nest_start) {
            if let El::Code(c) = e {
                f.apply(c);
            }
        }
        // (of the text, the codes `apply` reads: `layout::K_FORMAT`)
        layout::each_code_before(&self.doc.els, idx, layout::K_FORMAT, |c| f.apply(c));
        f
    }

    // -------------------------------------------------------------- search

    pub fn find(&self, needle: &[El], from: usize, forward: bool, whole_word: bool) -> Option<usize> {
        if needle.is_empty() {
            return None;
        }
        let els = &self.doc.els;
        let matches_at = |i: usize| -> bool {
            if i + needle.len() > els.len() {
                return false;
            }
            for (k, n) in needle.iter().enumerate() {
                let e = &els[i + k];
                let ok = match (n, e) {
                    // lower-case in the search string matches both cases
                    (El::Ch(a), El::Ch(b)) => {
                        if a.is_lowercase() {
                            a.to_lowercase().eq(b.to_lowercase())
                        } else {
                            a == b
                        }
                    }
                    (El::Code(a), El::Code(b)) => code_matches(a, b),
                    _ => false,
                };
                if !ok {
                    return false;
                }
            }
            if whole_word {
                let before = i.checked_sub(1).and_then(|j| els.get(j));
                let after = els.get(i + needle.len());
                let wc = |e: Option<&El>| matches!(e, Some(El::Ch(c)) if c.is_alphanumeric());
                if wc(before) || wc(after) {
                    return false;
                }
            }
            true
        };
        if forward {
            (from..els.len()).find(|&i| matches_at(i))
        } else {
            (0..from.min(els.len())).rev().find(|&i| matches_at(i))
        }
    }
}

/// One step of the undo chain: how to turn a state back into the older one
/// (replace `[prefix .. len-suffix]` with `middle`).
#[derive(Clone)]
struct Delta {
    prefix: usize,
    suffix: usize,
    middle: Vec<El>,
    cursor: usize,
}

fn delta(from: &[El], to: &[El], cursor: usize) -> Delta {
    let mut p = 0;
    while p < from.len() && p < to.len() && from[p] == to[p] {
        p += 1;
    }
    let mut s = 0;
    while s < from.len() - p && s < to.len() - p && from[from.len() - 1 - s] == to[to.len() - 1 - s] {
        s += 1;
    }
    Delta { prefix: p, suffix: s, middle: to[p..to.len() - s].to_vec(), cursor }
}

fn apply(state: &[El], d: &Delta) -> Vec<El> {
    let mut v = Vec::with_capacity(state.len() + d.middle.len());
    v.extend_from_slice(&state[..d.prefix.min(state.len())]);
    v.extend_from_slice(&d.middle);
    v.extend_from_slice(&state[state.len().saturating_sub(d.suffix)..]);
    v
}

/// Memory-friendly undo/redo: one full copy of the last snapshot plus small
/// deltas, so long documents don't multiply in memory.
#[derive(Default, Clone)]
pub struct UndoLog {
    last: Option<(Vec<El>, usize)>,
    back: Vec<Delta>,
    redo: Vec<Delta>,
}

impl UndoLog {
    pub fn is_empty(&self) -> bool {
        self.last.is_none()
    }

    /// Is there a step to undo or to redo?
    pub fn has_steps(&self) -> bool {
        self.last.is_some() || !self.back.is_empty() || !self.redo.is_empty()
    }

    /// `snapshot` where the caller knows the one piece of the text that
    /// changed since the last one (from element `lo` on, `was` elements
    /// then, `now` elements now): the step is that piece, and the copy
    /// kept is brought up to date there; the rest of a long text is
    /// neither compared nor copied.  False, and nothing done: no copy is
    /// kept yet, or it does not fit what the caller says (the lengths, the
    /// text around the piece and at both ends of the document).
    pub fn snapshot_within(&mut self, els: &[El], cursor: usize, (lo, was, now): (usize, usize, usize)) -> bool {
        const NEAR: usize = 48;
        let Some((prev, pc)) = self.last.as_mut() else { return false };
        if prev.len() + now != els.len() + was || lo + was > prev.len() {
            return false;
        }
        let tail = prev.len() - (lo + was);
        let same = |a: usize, b: usize, n: usize| prev[a..a + n] == els[b..b + n];
        let (pre, post) = (lo.min(NEAR), tail.min(NEAR));
        if !same(lo - pre, lo - pre, pre) || !same(lo + was, lo + now, post) || !same(0, 0, pre) || !same(prev.len() - post, els.len() - post, post) {
            return false;
        }
        let common = was.min(now);
        let mut p = 0;
        while p < common && prev[lo + p] == els[lo + p] {
            p += 1;
        }
        let mut s = 0;
        while s < common - p && prev[lo + was - 1 - s] == els[lo + now - 1 - s] {
            s += 1;
        }
        if was == now && p + s == was {
            // (nothing changed: as `snapshot`)
            #[cfg(test)]
            assert!(!VERIFY_QUICK.with(|v| v.get()) || prev.as_slice() == els, "an edit that did not say where it was");
            self.redo.clear();
            return true;
        }
        // (what `snapshot` finds by comparing the two texts from both
        // ends: the same step where the ends of the piece are not equal
        // to their neighbours, else one that says the same)
        let d = Delta { prefix: lo + p, suffix: tail + s, middle: prev[lo + p..lo + was - s].to_vec(), cursor: *pc };
        self.back.push(d);
        if self.back.len() > 1000 {
            self.back.remove(0);
        }
        prev.splice(lo + p..lo + was - s, els[lo + p..lo + now - s].iter().cloned());
        *pc = cursor;
        // (under test: the copy kept is the text, whoever changed it)
        #[cfg(test)]
        assert!(!VERIFY_QUICK.with(|v| v.get()) || prev.as_slice() == els, "an edit that did not say where it was");
        self.redo.clear();
        true
    }

    /// Is `els` the text of the copy kept but for the piece (`lo`: where,
    /// `was`: its length in the copy, `now`: in `els`)?  True with no copy.
    pub fn told(&self, els: &[El], (lo, was, now): (usize, usize, usize)) -> bool {
        let Some((prev, _)) = self.last.as_ref() else { return true };
        prev.len() + now == els.len() + was && lo + was <= prev.len() && prev[..lo] == els[..lo] && prev[lo + was..] == els[lo + now..]
    }

    /// Record the state *before* an edit.
    pub fn snapshot(&mut self, els: &[El], cursor: usize) {
        if let Some((prev, pc)) = self.last.take() {
            if prev.as_slice() != els {
                self.back.push(delta(els, &prev, pc));
                if self.back.len() > 1000 {
                    self.back.remove(0);
                }
            } else {
                self.last = Some((prev, pc));
                self.redo.clear();
                return;
            }
        }
        self.last = Some((els.to_vec(), cursor));
        self.redo.clear();
    }

    /// Returns the state to go back to.
    pub fn undo(&mut self, current: &[El]) -> Option<(Vec<El>, usize)> {
        let (target, tc) = self.last.take()?;
        if target.as_slice() == current {
            // nothing changed since the snapshot: step further back
            let d = self.back.pop()?;
            let older = apply(&target, &d);
            self.redo.push(delta(&older, &target, tc));
            self.last = Some((older.clone(), d.cursor));
            return Some((older, d.cursor));
        }
        self.redo.push(delta(&target, current, tc));
        // the snapshot before this one becomes the new "last"
        if let Some(d) = self.back.pop() {
            self.last = Some((apply(&target, &d), d.cursor));
        }
        Some((target, tc))
    }

    pub fn redo(&mut self, current: &[El], cursor: usize) -> Option<(Vec<El>, usize)> {
        let d = self.redo.pop()?;
        let next = apply(current, &d);
        // (an attribute key: the cursor goes where the key put it, between
        // the codes that came, or where those stood that went)
        let gone = &current[d.prefix.min(current.len())..(current.len() - d.suffix).max(d.prefix)];
        let attrs = |x: &[El]| x.iter().all(|e| e.code().and_then(|c| c.attr()).is_some());
        let to = match (gone.len(), d.middle.len()) {
            (0, 0) => d.cursor,
            _ if !attrs(gone) || !attrs(&d.middle) => d.cursor,
            (g, m) if m > g || g == m && d.prefix + g > d.cursor => d.cursor + 1,
            (g, m) if g == m => d.cursor - 1,
            (g, m) if d.cursor >= d.prefix + g => d.cursor - (g - m),
            // (behind those of the codes in front of it that stay)
            _ => {
                let mut stay = d.middle.iter().peekable();
                let n = gone[..d.cursor.saturating_sub(d.prefix)].iter().filter(|e| stay.next_if(|s| s == e).is_some()).count();
                d.cursor.min(d.prefix) + n
            }
        };
        if let Some((prev, pc)) = self.last.take() {
            if prev.as_slice() != current {
                self.back.push(delta(current, &prev, pc));
            }
        }
        self.last = Some((current.to_vec(), cursor));
        Some((next, to))
    }
}

/// Search matching for codes: e.g. searching for [BOLD] finds any [BOLD];
/// searching for [Font] finds any font code.
pub fn code_matches(pattern: &Code, actual: &Code) -> bool {
    match (pattern, actual) {
        (Code::AttrOn(a), Code::AttrOn(b)) | (Code::AttrOff(a), Code::AttrOff(b)) => a == b,
        _ => std::mem::discriminant(pattern) == std::mem::discriminant(actual),
    }
}

#[derive(Clone, Debug)]
pub struct FormatState {
    pub left: i32,
    pub right: i32,
    pub top: i32,
    pub bottom: i32,
    pub spacing: u32,
    pub just: Justify,
    pub font: FontSpec,
    pub tabs: TabSet,
    pub hyph: bool,
    pub widow: bool,
}

impl FormatState {
    pub fn from_init(i: &InitialFormat) -> FormatState {
        FormatState {
            left: i.left,
            right: i.right,
            top: i.top,
            bottom: i.bottom,
            spacing: i.line_spacing,
            just: i.justify,
            font: i.font.clone(),
            tabs: i.tabs.clone(),
            hyph: false,
            widow: false,
        }
    }
    pub fn apply(&mut self, c: &Code) {
        match c {
            Code::LRMargin { left, right } => {
                self.left = *left;
                self.right = *right
            }
            Code::TBMargin { top, bottom } => {
                self.top = *top;
                self.bottom = *bottom
            }
            Code::LineSpacing(s) => self.spacing = *s,
            Code::Just(j) => self.just = *j,
            Code::Font(f) => self.font = f.clone(),
            Code::TabSet(t) => self.tabs = t.clone(),
            Code::Hyphenation(h) => self.hyph = *h,
            Code::WidowOrphan(w) => self.widow = *w,
            // (a code read here is a code of `layout::K_FORMAT`:
            // `format_state_at`, test `pf_format_codes_are_of_their_kind`)
            _ => {}
        }
    }
}

impl Document {
    /// normalize_attrs while keeping a cursor index valid.
    pub fn normalize_attrs_keep(&mut self, cursor: &mut usize) {
        // mark cursor with a sentinel comment code
        let sentinel = El::Code(Code::Unknown { name: "\u{0}cursor".into(), data: vec![] });
        let c = (*cursor).min(self.els.len());
        self.els.insert(c, sentinel.clone());
        // normalisation must not treat the sentinel as separating codes
        // incorrectly; it is a code with no attr so pairs around it survive.
        self.normalize_attrs();
        if let Some(p) = self.els.iter().position(|e| *e == sentinel) {
            self.els.remove(p);
            *cursor = p;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ed(s: &str) -> Editor {
        Editor::with_doc(Document::from_text(s), None)
    }

    #[test]
    fn bold_toggle_types_bold() {
        let mut e = ed("");
        e.toggle_attr(Attr::Bold);
        e.insert_char('a');
        e.toggle_attr(Attr::Bold);
        e.insert_char('b');
        assert_eq!(
            e.doc.els,
            vec![El::Code(Code::AttrOn(Attr::Bold)), El::Ch('a'), El::Code(Code::AttrOff(Attr::Bold)), El::Ch('b')]
        );
    }

    #[test]
    fn deleting_code_deletes_partner() {
        let mut e = ed("");
        e.toggle_attr(Attr::Bold);
        e.insert_char('a');
        e.delete_at(0);
        assert_eq!(e.doc.els, vec![El::Ch('a')]);
    }

    #[test]
    fn cursor_skips_codes() {
        let mut e = ed("");
        e.doc.els = vec![El::Ch('a'), El::Code(Code::AttrOn(Attr::Bold)), El::Ch('b'), El::Code(Code::AttrOff(Attr::Bold))];
        e.relayout();
        e.cursor = 0;
        // (5.1: an attribute code is a key of its own, measured in round 2.0.14)
        for at in 1..=4 {
            e.right();
            assert_eq!(e.cursor, at);
        }
        for at in (0..4).rev() {
            e.left();
            assert_eq!(e.cursor, at);
        }
        // (other codes without room are passed with the letter)
        e.doc.els[1] = El::Code(Code::LineSpacing(200));
        e.doc.els.truncate(3);
        e.relayout();
        e.right();
        assert_eq!(e.cursor, 2);
    }

    #[test]
    fn block_bold() {
        let mut e = ed("hello world");
        e.cursor = 0;
        e.block_anchor = Some(0);
        e.cursor = 5;
        e.attr_block(Attr::Bold);
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "hello world");
        assert_eq!(e.doc.els[0], El::Code(Code::AttrOn(Attr::Bold)));
        assert_eq!(e.doc.els[6], El::Code(Code::AttrOff(Attr::Bold)));
    }

    #[test]
    fn undo_redo() {
        let mut e = ed("");
        for c in "eins zwei drei".chars() {
            e.insert_char(c);
        }
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "eins zwei drei");
        e.undo();
        let a = e.doc.plain_text(0, e.doc.len());
        assert!(a.len() < 14, "{a}");
        e.undo();
        let b = e.doc.plain_text(0, e.doc.len());
        assert!(b.len() < a.len(), "{b}");
        e.redo();
        assert_eq!(e.doc.plain_text(0, e.doc.len()), a);
        e.redo();
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "eins zwei drei");
        while e.undo() {}
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "");
    }

    #[test]
    fn search_case() {
        let e = ed("Hello hello");
        let n: Vec<El> = "hello".chars().map(El::Ch).collect();
        assert_eq!(e.find(&n, 0, true, false), Some(0));
        assert_eq!(e.find(&n, 1, true, false), Some(6));
        let n: Vec<El> = "Hello".chars().map(El::Ch).collect();
        assert_eq!(e.find(&n, 1, true, false), None);
    }
}
