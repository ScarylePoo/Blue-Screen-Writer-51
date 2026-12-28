//! What is kept aside and brought into a document (the clipboard, the
//! Ctrl-F4 block, the rows, columns and blocks of a table, a tabular
//! column or rectangle), and what comes in from another file (Retrieve,
//! a subdocument, a merge, a style library): the line styles and border
//! styles its codes name.
//!
//! A pen of the document's own line style `k` is the number
//! `linefill::USER + k`: a number that means something only in the
//! document it came from.  Everything kept aside knows that document
//! (`Origin`: its key and its line styles as they were): a line style
//! deleted there renumbers only what came from it, and what goes into
//! another document gets that document's line style of the same name and
//! look, else a single line, never another style.

use crate::doc::{Document, El};
use crate::linefill::{Deco, LineDef, Pen, SINGLE, USER};
use crate::ui::Wp;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Which document a `Document` is while the program runs: given at the
/// first use; a copy of the document (Undo, a note's text) is the same
/// document.
#[derive(Debug, Default)]
pub struct DocKey(AtomicU64);

impl DocKey {
    pub fn get(&self) -> u64 {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        match self.0.load(Relaxed) {
            0 => {
                let k = NEXT.fetch_add(1, Relaxed);
                match self.0.compare_exchange(0, k, Relaxed, Relaxed) {
                    Ok(_) => k,
                    Err(old) => old,
                }
            }
            k => k,
        }
    }
}

impl Clone for DocKey {
    fn clone(&self) -> Self {
        DocKey(AtomicU64::new(self.get()))
    }
}

/// Where elements kept aside came from: the document's key (0: not
/// known) and its line styles as they were (kept in step when one of
/// them is deleted).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Origin {
    pub key: u64,
    pub lines: Vec<LineDef>,
}

impl Origin {
    pub fn of(doc: &Document) -> Origin {
        Origin { key: doc.key.get(), lines: doc.line_defs.clone() }
    }

    /// Line style `k` of the document `key` was deleted: elements that
    /// came from it read as before (`linefill::renumber_els`); true if
    /// they did.
    pub fn line_deleted(&mut self, key: u64, k: usize, els: &mut [El]) -> bool {
        if self.key == 0 || self.key != key {
            return false;
        }
        crate::linefill::renumber_els(els, k);
        if k < self.lines.len() {
            self.lines.remove(k);
        }
        true
    }
}

fn same_look(a: &LineDef, b: &LineDef) -> bool {
    a.pattern == b.pattern && a.width == b.width
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// A name without the number `adopt` puts behind a name the document
/// gives another look (`Rail 2` → `Rail`).
fn base_name(n: &str) -> &str {
    let n = n.trim();
    match n.rsplit_once(' ') {
        Some((b, k)) if !b.trim().is_empty() && !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit()) => b.trim_end(),
        _ => n,
    }
}

/// The same line style come back: the same look under the same name, or
/// under the name with a number `adopt` gave it (or the other way
/// round: brought back to the document it came from).
fn same_family(a: &LineDef, b: &LineDef) -> bool {
    same_look(a, b) && same_name(base_name(&a.name), base_name(&b.name))
}

/// Elements from `from` as they go into `to`: from the same document the
/// numbers stay (they were kept in step); from another one (or one not
/// known) a line style becomes `to`'s line style of the same name and
/// look, else a single line.  Borders that name a style `to` does not
/// have are fitted when they go in (`linefill::fit_in`).
pub fn bring(from: &Origin, to: &Document, els: &mut [El]) {
    if from.key != 0 && from.key == to.key.get() {
        return;
    }
    let map: Vec<u8> = from
        .lines
        .iter()
        .map(|d| to.line_defs.iter().position(|x| same_name(&x.name, &d.name) && same_look(x, d)).filter(|j| *j < 200).map_or(SINGLE, |j| USER + j as u8))
        .collect();
    crate::linefill::each_pen_in(els, &mut |p| {
        if p.style >= USER {
            p.style = map.get((p.style - USER) as usize).copied().unwrap_or(SINGLE);
        }
    });
}

// ------------------------------------------------------ the Ctrl-F4 block

thread_local! {
    /// The block kept aside (`Wp::block_buffer`) as it was kept, and where
    /// it came from.  Only while the block is still that one.
    static BLOCK: std::cell::RefCell<Option<(Vec<El>, Origin)>> = const { std::cell::RefCell::new(None) };
}

/// Keep `els` aside as the block of Ctrl-F4 (Move, Copy, Retrieve),
/// from the document in front.
pub fn keep_block(wp: &mut Wp, els: Vec<El>) {
    let o = Origin::of(&wp.ed_ref().doc);
    BLOCK.with(|b| *b.borrow_mut() = Some((els.clone(), o)));
    wp.block_buffer = Some(els);
}

/// Where the block kept aside came from (not known: a block put there
/// some other way).
fn block_origin(wp: &Wp) -> Origin {
    BLOCK.with(|b| match (&*b.borrow(), &wp.block_buffer) {
        (Some((kept, o)), Some(now)) if kept == now => o.clone(),
        _ => Origin::default(),
    })
}

/// `els` added to the block kept aside (Append): what was kept before
/// is made to read as in the document in front first.
pub fn append_block(wp: &mut Wp, els: &[El]) {
    let mut own = wp.block_buffer.take().unwrap_or_default();
    let o = {
        wp.block_buffer = Some(own.clone());
        block_origin(wp)
    };
    bring(&o, &wp.ed_ref().doc, &mut own);
    own.extend_from_slice(els);
    keep_block(wp, own);
}

/// The block kept aside, to go into the document in front.
pub fn block_for(wp: &Wp) -> Option<Vec<El>> {
    let mut els = wp.block_buffer.clone()?;
    bring(&block_origin(wp), &wp.ed_ref().doc, &mut els);
    Some(els)
}

// ------------------------------------------- tabular columns, rectangles

thread_local! {
    /// Where the tabular column and the rectangle kept aside came from
    /// (`colmove::BUFFER`).
    pub(crate) static SHAPES: std::cell::RefCell<[Origin; 2]> = const { std::cell::RefCell::new([Origin { key: 0, lines: Vec::new() }, Origin { key: 0, lines: Vec::new() }]) };
}

// ------------------------------------------- a line style deleted

/// Line style `k` of the document in front was deleted: what was kept
/// aside from it (the block, the clipboard, a table's rows, columns and
/// block, a tabular column or rectangle) reads as before; what came from
/// another document is left as it is.
pub fn line_deleted(wp: &mut Wp, key: u64, k: usize) {
    let mut o = block_origin(wp);
    if let Some(b) = wp.block_buffer.as_mut() {
        if o.line_deleted(key, k, b) {
            let kept = b.clone();
            BLOCK.with(|x| *x.borrow_mut() = Some((kept, o)));
        }
    }
    crate::clipboard::line_deleted(key, k);
    crate::tables::clips_line_deleted(key, k);
    SHAPES.with(|s| {
        let mut s = s.borrow_mut();
        crate::colmove::BUFFER.with(|b| {
            for (o, rows) in s.iter_mut().zip(b.borrow_mut().iter_mut()) {
                let mut all: Vec<El> = rows.iter().flatten().flatten().cloned().collect();
                if o.line_deleted(key, k, &mut all) {
                    let mut it = all.into_iter();
                    for r in rows.iter_mut().flatten() {
                        for x in r.iter_mut() {
                            *x = it.next().unwrap_or_else(|| x.clone());
                        }
                    }
                }
            }
        });
    });
}

/// Keep where the tabular column (0) or rectangle (1) kept aside came
/// from: the document in front.
pub fn keep_shape(wp: &Wp, shape: usize) {
    let o = Origin::of(&wp.ed_ref().doc);
    SHAPES.with(|s| {
        if let Some(x) = s.borrow_mut().get_mut(shape) {
            *x = o;
        }
    });
    // (it does not go onto the clipboard)
    crate::clipboard::kept_aside();
}

/// The rows of a tabular column or rectangle kept aside, to go into the
/// document in front.
pub fn shape_for(wp: &Wp, shape: usize, rows: &mut [Vec<El>]) {
    let o = SHAPES.with(|s| s.borrow().get(shape).cloned().unwrap_or_default());
    let doc = &wp.ed_ref().doc;
    for r in rows.iter_mut() {
        bring(&o, doc, r);
        crate::linefill::fit_in(doc, r);
    }
}

// ------------------------------------------- codes from another file

/// Codes that come in from another document `src` (a file retrieved, a
/// subdocument, a merge, a style library) into the document in front
/// (`wp`; in every text of it): the line styles and border styles they
/// use come with them.  A line style the document has (same name, same
/// look) is used; one it does not have is added under its name; a name
/// the document gives another look: added under the name with ` 2`
/// (` 3` …) behind it, the look kept.  A border style the document does
/// not have is added; one it has with another look: the border keeps its
/// look and loses the name (a border of its own).  Line style numbers the
/// source has no line style for read as single lines.
pub fn adopt(wp: &mut Wp, src_lines: &[LineDef], src_decos: &[(String, Deco)], els: &mut [El]) {
    let (lines, decos) = adopt_defs(&wp.ed_ref().doc, src_lines, src_decos, els);
    if !lines.is_empty() || !decos.is_empty() {
        crate::border62::each_doc(wp, |d| {
            d.line_defs.extend(lines.iter().cloned());
            for x in &decos {
                if !d.deco_defs.iter().any(|y| same_name(&y.0, &x.0)) {
                    d.deco_defs.push(x.clone());
                }
            }
        });
    }
    crate::linefill::fit_in(&wp.ed_ref().doc, els);
}

/// `adopt` into a document that is not in front (`to`: a subdocument
/// written back by Condense): `els` renumbered for it, the line and
/// border styles it lacks added to it.
pub fn adopt_into(to: &mut Document, src_lines: &[LineDef], src_decos: &[(String, Deco)], els: &mut [El]) {
    let (lines, decos) = adopt_defs(to, src_lines, src_decos, els);
    to.line_defs.extend(lines);
    for x in decos {
        if !to.deco_defs.iter().any(|y| same_name(&y.0, &x.0)) {
            to.deco_defs.push(x);
        }
    }
    crate::linefill::fit_in(to, els);
}

/// A new document of `els` from document `from` (Block Save, Sort to a
/// file): with the line and border styles its codes use.
pub fn doc_of(from: &Document, mut els: Vec<El>) -> Document {
    let mut d = Document::new();
    adopt_into(&mut d, &from.line_defs, &from.deco_defs, &mut els);
    d.els = els;
    d
}

/// `adopt` of the codes of document `src`.
pub fn adopt_from(wp: &mut Wp, src: &Document, els: &mut [El]) {
    adopt(wp, &src.line_defs, &src.deco_defs, els)
}

/// `adopt` for one document (`to`): what `to` must get (line styles,
/// border styles) and `els` renumbered for it.
pub fn adopt_defs(to: &Document, src_lines: &[LineDef], src_decos: &[(String, Deco)], els: &mut [El]) -> (Vec<LineDef>, Vec<(String, Deco)>) {
    // the source's line styles in use: by the codes and by the border
    // styles they name
    let mut used = vec![false; src_lines.len()];
    let mut mark = |p: &mut Pen| {
        if p.style >= USER {
            if let Some(u) = used.get_mut((p.style - USER) as usize) {
                *u = true;
            }
        }
    };
    crate::linefill::each_pen_in(els, &mut mark);
    let mut names: Vec<&'static str> = vec![];
    crate::linefill::each_deco_in(els, &mut |d| {
        if let Some(n) = d.style {
            names.push(n);
        }
    });
    for (n, d) in src_decos.iter() {
        if names.iter().any(|x| same_name(x, n)) {
            d.sides.iter().copied().for_each(|mut p| mark(&mut p));
        }
    }
    let mut have: Vec<LineDef> = to.line_defs.clone();
    let mut added: Vec<LineDef> = vec![];
    let mut map: Vec<u8> = vec![SINGLE; src_lines.len()];
    for (i, d) in src_lines.iter().enumerate() {
        if !used[i] {
            continue;
        }
        // (the same name and look; else a copy made before, `name 2` …,
        // so that it is added once however often it comes)
        if let Some(j) = have.iter().position(|x| same_name(&x.name, &d.name) && same_look(x, d)).or_else(|| have.iter().position(|x| same_family(x, d))) {
            if j < 200 {
                map[i] = USER + j as u8;
            }
            continue;
        }
        if have.len() >= 200 {
            continue;
        }
        let mut name = d.name.trim().to_string();
        if have.iter().any(|x| same_name(&x.name, &name)) {
            let base = name.clone();
            let mut n = 2;
            while have.iter().any(|x| same_name(&x.name, &format!("{base} {n}"))) {
                n += 1;
            }
            name = format!("{base} {n}");
        }
        let nd = LineDef { name, ..d.clone() };
        map[i] = USER + have.len() as u8;
        have.push(nd.clone());
        added.push(nd);
    }
    let re = |p: &mut Pen| {
        if p.style >= USER {
            p.style = map.get((p.style - USER) as usize).copied().unwrap_or(SINGLE);
        }
    };
    crate::linefill::each_pen_in(els, &mut { re });
    // the border styles the codes name, with their pens renumbered
    let mut decos: Vec<(String, Deco)> = vec![];
    for (n, d) in src_decos.iter() {
        if !names.iter().any(|x| same_name(x, n)) || to.deco_defs.iter().any(|y| same_name(&y.0, n)) || decos.iter().any(|y| same_name(&y.0, n)) {
            continue;
        }
        let mut d = *d;
        d.sides.iter_mut().for_each(re);
        decos.push((n.clone(), d));
    }
    (added, decos)
}
