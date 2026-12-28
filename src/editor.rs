//! One open document plus everything needed to edit it: cursor, block,
//! typeover, undelete buffer, layout cache.

use crate::doc::*;
use crate::layout::{self, Layout, LineEnd, Metrics, MonoMetrics};
use std::path::PathBuf;

/// A subdocument code shown as a box on the screen: the cursor stops in
/// front of it (above the box) and behind it (below), as in 5.1.
fn boxed(e: &El) -> bool {
    matches!(e, El::Code(Code::Mark(Mark::Subdoc(_) | Mark::SubdocStart(_) | Mark::SubdocEnd(_)))) && crate::layout::COMMENTS_DISPLAY.load(std::sync::atomic::Ordering::Relaxed)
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

/// Where something inserted at `p` goes: at `p`, unless `p` is among the
/// codes that start a table (`[Tbl Def][Tbl Opt][Row][Cell]`): then before
/// the table, or among those of a later row (`[Row][Cell]`): then into its
/// first cell.  Nothing may stand between them (the .wp5 and .odt writers
/// would have no place for it).
pub fn insertion_place(els: &[El], p: usize) -> usize {
    if !in_table_start(els, p) {
        return p;
    }
    let mut q = p;
    while q > 0 && matches!(els[q - 1], El::Code(Code::TblOpt(_) | Code::Row)) {
        q -= 1;
    }
    if q > 0 && matches!(els[q - 1], El::Code(Code::TblDef { .. })) {
        q - 1
    } else {
        past_table_start(els, p)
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
    /// The outline shown collapsed (outline.rs): a way of looking at this
    /// open document, never saved.
    pub outline: crate::outline::View,
    /// Table Edit of 6.2 shows the table at the top of the screen: the
    /// view (top row, left column) it had before, given back at the end.
    pub table_view: Option<(usize, i32)>,
    /// Table Edit with Block on (also while a menu opened from it is up):
    /// the cell where the block of cells starts; for the screen only.
    pub cell_block: Option<(usize, usize)>,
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
            outline: Default::default(),
            table_view: None,
            cell_block: None,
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
        // (a collapsed outline: the layout of the screen leaves out what is folded away)
        let folded = self.outline.begin(&self.doc, self.cursor);
        // (what a [Filename] code shows)
        self.doc.file_path = self.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        self.layout = layout::layout(&self.doc, self.metrics.as_ref());
        crate::rowspace::apply(&mut self.layout);
        self.outline.end(folded);
        self.layout_dirty = false;
        self.layout_gen = crate::pagemode::next_gen();
        if self.cursor > self.doc.els.len() {
            self.cursor = self.doc.els.len();
        }
    }

    pub(crate) fn dirty(&mut self) {
        self.modified = true;
        self.layout_dirty = true;
        // (a block whose end was in text that is gone (undo, a deletion
        // behind the cursor) keeps its anchor, as in 2.0.9: Redo or
        // Undelete can bring the text back; whatever uses the block takes
        // it to the end of the text, `block_range`)
    }

    pub fn ensure_layout(&mut self) {
        if self.layout_dirty {
            self.relayout();
        }
    }

    /// Start an undo step: the state before an edit.  (Typing after it is
    /// a step of its own, wherever the cursor is then.)
    pub(crate) fn snapshot(&mut self) {
        self.undo.snapshot(&self.doc.els, self.cursor);
        self.typed_at = None;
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
        if self.reveal {
            return;
        }
        self.skip_invisible();
        // never among the codes that start a table or a row (typing there
        // would put text between them)
        if in_table_start(&self.doc.els, self.cursor) {
            self.cursor = past_table_start(&self.doc.els, self.cursor);
            self.skip_invisible();
        }
        // never inside a cell hidden under a joined cell
        if let Some(p) = crate::tables::leave_covered(&self.doc.els, self.cursor, None) {
            self.cursor = p;
            self.skip_invisible();
        }
    }

    fn skip_invisible(&mut self) {
        self.cursor = self.after_invisible(self.cursor, true);
    }

    /// Hidden text that is not shown (the `[HIDDEN]` attribute while the
    /// document's switch is off): the cursor glides over it like over
    /// invisible codes.
    fn hid_at(&self, idx: usize) -> bool {
        self.doc.opts.hide_hidden && self.doc.attrs_at(idx).has(Attr::Hidden)
    }

    /// The first place at or after `c` that is not an invisible code or
    /// unshown hidden text (`cells`: table codes stop the search).
    fn after_invisible(&self, mut c: usize, cells: bool) -> usize {
        let hide = self.doc.opts.hide_hidden;
        let mut hid = self.hid_at(c);
        // (the same for the folded text of a collapsed outline)
        let folded = self.outline.flags(&self.doc, self.cursor);
        while c < self.doc.els.len() {
            let e = &self.doc.els[c];
            if cells && matches!(e, El::Code(Code::Cell | Code::Row | Code::TblOff | Code::TblDef { .. })) || boxed(e) {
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
    fn before_invisible(&self, mut c: usize) -> usize {
        let hide = self.doc.opts.hide_hidden;
        let mut hid = self.hid_at(c);
        let folded = self.outline.flags(&self.doc, self.cursor);
        while c > 0 {
            let e = &self.doc.els[c - 1];
            if boxed(e) || !(is_invisible(e) || (hid || folded.as_ref().is_some_and(|f| f[c - 1])) && !matches!(e, El::Code(Code::HPg))) {
                break;
            }
            if let (true, Some((Attr::Hidden, on))) = (hide, e.code().and_then(|x| x.attr())) {
                hid = !on;
            }
            c -= 1;
        }
        c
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

    pub fn left(&mut self) {
        self.goal_col = None;
        if self.reveal {
            self.cursor = self.cursor.saturating_sub(1);
            return;
        }
        // step back over invisible codes then one visible element
        // (crossing into the previous table cell is a step of its own:
        // the cursor rests at the end of that cell)
        let mut c = self.before_invisible(self.cursor);
        let crossed = self.doc.els[c..self.cursor].iter().any(|e| matches!(e, El::Code(Code::Cell | Code::Row | Code::TblOff | Code::TblDef { .. })));
        if c > 0 && !crossed {
            c -= 1;
        }
        // rest after the codes that precede that element
        self.cursor = c;
        if let Some(p) = crate::tables::leave_covered(&self.doc.els, self.cursor, Some(false)) {
            self.cursor = p;
        }
        self.settle();
    }

    pub fn right(&mut self) {
        self.goal_col = None;
        if self.reveal {
            self.cursor = (self.cursor + 1).min(self.doc.els.len());
            return;
        }
        self.settle();
        if self.cursor < self.doc.els.len() {
            self.cursor += 1;
            // [Tbl Def][Row][Cell] and [Row][Cell] are one step: there is
            // no place for the cursor between them
            while self.cursor < self.doc.els.len()
                && matches!(self.doc.els[self.cursor - 1], El::Code(Code::Row | Code::TblDef { .. } | Code::TblOpt(_)))
                && matches!(self.doc.els[self.cursor], El::Code(Code::Row | Code::Cell | Code::TblOpt(_)))
            {
                self.cursor += 1;
            }
            if let Some(p) = crate::tables::leave_covered(&self.doc.els, self.cursor, Some(true)) {
                self.cursor = p;
            }
        }
        self.settle();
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
        let Some(v) = found else { return };
        let VRow::Lines(ls) = &lay.vrows[v] else { return };
        // the line (table cell) horizontally closest to the goal column
        let target = *ls
            .iter()
            .min_by_key(|&&l| {
                let line = &lay.lines[l];
                let a = line.caret.first().map(|c| c.0).unwrap_or(0);
                let b = line.caret.last().map(|c| c.0).unwrap_or(a);
                if goal < a { a - goal } else if goal > b + 2 { goal - b } else { 0 }
            })
            .unwrap();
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
        self.goal_col = None;
    }

    pub fn doc_start(&mut self) {
        self.cursor = 0;
        self.goal_col = None;
        self.settle();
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
        if !self.layout_dirty {
            return;
        }
        let unit = |e: &El| matches!(e, El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row));
        let own = |e: &El| matches!(e, El::Code(Code::TblDef { .. } | Code::TblOpt(_) | Code::Row | Code::Cell | Code::TblOff));
        for _ in 0..1000 {
            let els = &self.doc.els;
            let Some(j) = (1..els.len()).find(|&j| unit(&els[j - 1]) && !own(&els[j])) else { return };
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
            if let El::Ch(_) = e {
                if let Some(El::Ch(_)) = self.doc.els.get(self.cursor) {
                    self.doc.els[self.cursor] = e;
                    self.cursor += 1;
                    self.dirty();
                    return;
                }
            }
        }
        self.doc.els.insert(self.cursor, e);
        self.cursor += 1;
        self.dirty();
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
        self.dirty();
        self.goal_col = None;
    }

    pub fn insert_els(&mut self, els: &[El]) {
        self.to_insertion_place();
        self.snapshot();
        // (from Undelete, the clipboard, a block, another document: line
        // styles and border styles as this document has them)
        // (a table cut apart, or one going into a cell: as text)
        let mut els = crate::tables::pasted(els, crate::tables::table_at(&self.doc.els, self.cursor).is_some());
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
        // A table that lies only partly in the range keeps its structure
        // ([Row], [Cell] …): only the text in its cells goes.
        let removed: Vec<El> = match crate::tables::protected_in(&self.doc.els, from, to) {
            None => {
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
        // If an attribute was turned on/off inside the removed part, the
        // partner code must go too — WP deletes code pairs together.
        self.drop_orphan_partners(&removed, from);
        if remember {
            self.push_undelete(removed.clone());
        }
        self.dirty();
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
        self.dirty();
        true
    }

    /// Index of the element Backspace would delete (normal view: skip
    /// invisible codes).  Returns None at document start.
    pub fn backspace_target(&self) -> Option<usize> {
        let mut c = self.cursor;
        if self.reveal {
            return c.checked_sub(1);
        }
        c = self.before_invisible(c);
        c.checked_sub(1)
    }

    pub fn del_target(&self) -> Option<usize> {
        let mut c = self.cursor;
        if !self.reveal {
            c = self.after_invisible(c, false);
        }
        if c < self.doc.els.len() { Some(c) } else { None }
    }

    pub fn delete_word(&mut self) {
        // Ctrl-Backspace: delete the word at the cursor plus trailing space
        let els = &self.doc.els;
        let mut a = self.cursor;
        let mut b = self.cursor;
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

    /// Bold/Underline/etc. key without block: WP 5.1 inserts the pair and
    /// puts the cursor between; pressing again steps over the off-code.
    pub fn toggle_attr(&mut self, a: Attr) {
        self.to_insertion_place();
        // already sitting right before the matching off code?
        let mut c = self.cursor;
        while c < self.doc.els.len() {
            match &self.doc.els[c] {
                El::Code(Code::AttrOff(x)) if *x == a => {
                    self.cursor = c + 1;
                    return;
                }
                El::Code(Code::AttrOff(_)) => c += 1,
                _ => break,
            }
        }
        // (a note that starts with the attribute on, behind
        // `[BOLD][Ftn Opt][bold]`: on until a code of the note says
        // otherwise; 5.1 puts `[bold]…[BOLD]` in there, measured, FAb1)
        let from_start = self.doc.nest_start.contains(&El::Code(Code::AttrOn(a))) && !self.doc.els[..self.cursor.min(self.doc.els.len())].iter().any(|e| matches!(e.code().and_then(|c| c.attr()), Some((x, _)) if x == a));
        if self.doc.attrs_at(self.cursor).has(a) || from_start {
            // inside attributed text: insert an off/on pair
            self.snapshot();
            self.doc.els.insert(self.cursor, El::Code(Code::AttrOff(a)));
            self.doc.els.insert(self.cursor + 1, El::Code(Code::AttrOn(a)));
            self.cursor += 1;
            self.dirty();
            return;
        }
        self.snapshot();
        self.doc.els.insert(self.cursor, El::Code(Code::AttrOn(a)));
        self.doc.els.insert(self.cursor + 1, El::Code(Code::AttrOff(a)));
        self.cursor += 1;
        self.dirty();
    }

    /// Apply an attribute to the block range.
    pub fn attr_block(&mut self, a: Attr) {
        if let Some((s, e)) = self.block_range() {
            // (a block end among the codes that start a table: the codes
            // go into its first cell or in front of it, `insertion_range`)
            let Some((s, e)) = insertion_range(&self.doc.els, s, e) else {
                self.block_anchor = None;
                return;
            };
            self.snapshot();
            self.doc.els.insert(e, El::Code(Code::AttrOff(a)));
            self.doc.els.insert(s, El::Code(Code::AttrOn(a)));
            let mut cur = e + 2;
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
        Some(crate::tables::copy_range(&self.doc.els, s, e))
    }

    pub fn delete_block(&mut self) -> Option<Vec<El>> {
        let (s, e) = self.block_range()?;
        // what a Move takes along (cells of a partly blocked table as
        // tabbed text)
        let taken = self.block_els();
        self.block_anchor = None;
        self.cursor = s;
        self.delete_range(s, e, true);
        taken
    }

    pub fn undelete_restore(&mut self, which: usize) {
        if let Some(els) = self.undelete.get(which).cloned() {
            self.insert_els(&els);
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
        for e in self.doc.initial_codes.iter().chain(&self.doc.nest_start).chain(self.doc.els[..idx.min(self.doc.els.len())].iter()) {
            if let El::Code(c) = e {
                f.apply(c);
            }
        }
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
        if let Some((prev, pc)) = self.last.take() {
            if prev.as_slice() != current {
                self.back.push(delta(current, &prev, pc));
            }
        }
        self.last = Some((current.to_vec(), cursor));
        Some((next, d.cursor))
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
        e.right();
        assert_eq!(e.cursor, 2); // after [BOLD], before 'b'
        e.right();
        assert_eq!(e.cursor, 4);
        e.left();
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
