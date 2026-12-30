//! Page features that came with 6.x: Subdivide Page (several logical
//! pages on a sheet), Delay Codes (codes that wait a number of pages),
//! double-sided printing with a binding width, and booklet printing.
//!
//! Subdivide Page turns the sheet into a label-like paper (fmtpage.rs
//! arranges the logical pages).  Delay Codes and the binding width are
//! done on a copy of the document: the delayed codes are put at the top of
//! the page they wait for, the binding width is added to the margins;
//! layout runs on that copy and is mapped back (`expand`, `remap`).

use crate::doc::*;
use crate::fmt::{Fmt, FmtState, Labels, Paper};
use crate::layout::{Layout, Metrics};
use crate::page::Page;
use crate::screens::*;
use crate::ui::Wp;
use std::cell::Cell;

pub const DUPLEX: [&str; 3] = ["None", "Long Edge", "Short Edge"];

// ========================================================= Subdivide Page

/// The margins of a subdivided sheet's `Labels` are not used (the
/// document's own margins hold on every logical page): this marks them.
const SUB: i32 = -1;

/// Columns × rows when the paper is a subdivided sheet.
pub fn is_subdiv(p: &Paper) -> Option<(u32, u32)> {
    p.labels.as_ref().filter(|l| l.mt == SUB && l.mb == SUB).map(|l| (l.cols, l.rows))
}

fn divided(mut sheet: Paper, s: (u32, u32)) -> Paper {
    let (c, r) = (s.0.max(1), s.1.max(1));
    sheet.labels = Some(Labels { w: sheet.w / c as i32, h: sheet.h / r as i32, cols: c, rows: r, top: 0, left: 0, gap_col: 0, gap_row: 0, ml: SUB, mr: SUB, mt: SUB, mb: SUB });
    sheet
}

/// Pagination meets `[Subdivide Page]`: the paper from here on.
pub fn subdivide(init: &InitialFormat, old: &Option<Paper>, s: Option<(u32, u32)>) -> Option<Paper> {
    let was = old.as_ref().and_then(is_subdiv);
    let sheet = match old {
        // real labels stay what they are
        Some(p) if p.labels.is_some() && was.is_none() => return old.clone(),
        Some(p) => Paper { labels: None, ..p.clone() },
        None if s.is_none() => return None,
        None => Paper { w: init.page_width, h: init.page_height, ty: "Standard".into(), labels: None },
    };
    Some(match s {
        Some(s) => divided(sheet, s),
        None => sheet,
    })
}

/// Pagination meets `[Paper Sz/Typ]`: a new sheet stays subdivided.
pub fn set_paper(old: &Option<Paper>, p: &Paper) -> Option<Paper> {
    match old.as_ref().and_then(is_subdiv) {
        Some(s) if p.labels.is_none() => Some(divided(p.clone(), s)),
        _ => Some(p.clone()),
    }
}

/// Line layout: the size of the (logical) page after code `f`; `fx`
/// already has the code applied.
pub fn page_size(fx: &mut FmtState, f: &Fmt, w: &mut i32, h: &mut i32) {
    match f {
        Fmt::Paper(p) if p.labels.is_none() => {
            fx.sheet = Some((p.w, p.h));
            if let Some((c, r)) = fx.subdiv {
                *w = p.w / c.max(1) as i32;
                *h = p.h / r.max(1) as i32;
            }
        }
        Fmt::Paper(_) => fx.sheet = None,
        Fmt::Subdivide(s) => {
            if fx.paper.as_ref().is_some_and(|p| p.labels.is_some()) {
                return;
            }
            let (sw, sh) = *fx.sheet.get_or_insert((*w, *h));
            let (c, r) = s.unwrap_or((1, 1));
            *w = sw / c.max(1) as i32;
            *h = sh / r.max(1) as i32;
        }
        _ => {}
    }
}

// ============================================ Delay Codes, binding width

fn codes(doc: &Document) -> impl Iterator<Item = &Fmt> {
    doc.initial_codes.iter().chain(doc.els.iter()).filter_map(|e| match e {
        El::Code(Code::Fmt(f)) => Some(f),
        _ => None,
    })
}

/// The `[Binding Width]` of the document (the last one counts).
pub fn binding(doc: &Document) -> i32 {
    codes(doc).filter_map(|f| if let Fmt::Binding(w) = f { Some(*w) } else { None }).last().unwrap_or(0).max(0)
}

/// The `[Dbl-Sided Print]` of the document: 0 none, 1 long, 2 short edge.
pub fn duplex(doc: &Document) -> u8 {
    codes(doc).filter_map(|f| if let Fmt::Duplex(k) = f { Some(*k) } else { None }).last().unwrap_or(0)
}

/// Is the bound edge the top of the page?  Long Edge binds a portrait
/// page at its left and a landscape page at its top; Short Edge the
/// other way round.
pub fn binds_top(doc: &Document) -> bool {
    (duplex(doc) == 2) != landscape(doc)
}

/// Is the (first) sheet of the document wider than high?
fn landscape(doc: &Document) -> bool {
    let (w, h) = codes(doc)
        .find_map(|f| match f {
            Fmt::Paper(p) => Some((p.w, p.h)),
            _ => None,
        })
        .unwrap_or((doc.init.page_width, doc.init.page_height));
    w > h
}

fn needs_expand(doc: &Document) -> bool {
    codes(doc).any(|f| matches!(f, Fmt::Delay(..)) || matches!(f, Fmt::Binding(w) if *w > 0))
}

/// What may wait in a `[Delay]`: open codes, no text and nothing paired.
pub fn delayable(e: &El) -> bool {
    match e {
        El::Code(Code::Fmt(f)) => !matches!(f, Fmt::Delay(..) | Fmt::Nop | Fmt::HardTab(_) | Fmt::DecTab | Fmt::ISRt | Fmt::CancelHyph | Fmt::Ovrstk(_) | Fmt::InsertPgNum(_) | Fmt::PgNum { op: crate::fmt::NumOp::Disp, .. } | Fmt::DropCap { .. } | Fmt::BlockPro(_) | Fmt::BarCode(_) | Fmt::Counter { .. } | Fmt::FileName { .. }),
        El::Code(c) => matches!(
            c,
            Code::HeadFoot { .. }
                | Code::LRMargin { .. }
                | Code::TBMargin { .. }
                | Code::LineSpacing(_)
                | Code::Just(_)
                | Code::TabSet(_)
                | Code::Font(_)
                | Code::Hyphenation(_)
                | Code::WidowOrphan(_)
                | Code::PageNumber(_)
                | Code::PageNumberPos(_)
                | Code::Suppress(_)
                | Code::CenterPage
        ),
        El::Ch(_) => false,
    }
}

/// The copy of the document that layout and printing work on.
pub struct Expanded {
    pub doc: Document,
    /// For every element of the copy: the document element it is (None
    /// for a delayed code put in).
    origin: Vec<Option<usize>>,
    /// How far the odd pages are moved right / down (binding width).
    pub shift: (i32, i32),
}

/// `doc` with its delayed codes where they take effect and the binding
/// width in the margins, and the layout of that copy.  None when the
/// document has neither.
pub fn expand(doc: &Document, m: &dyn Metrics) -> Option<(Expanded, Layout)> {
    if !needs_expand(doc) {
        return None;
    }
    let mut d = doc.clone();
    // ---- binding width: the margin away from the bound edge grows on
    // every page; the odd pages are then moved over by the same amount
    let bw = binding(doc);
    let top = binds_top(doc);
    if bw > 0 {
        if top {
            d.init.bottom += bw;
        } else {
            d.init.right += bw;
        }
    }
    fn widen(els: &mut [El], bw: i32, top: bool) {
        for e in els.iter_mut() {
            match e {
                El::Code(Code::LRMargin { right, .. }) if !top => *right += bw,
                El::Code(Code::TBMargin { bottom, .. }) if top => *bottom += bw,
                El::Code(Code::Fmt(Fmt::Delay(_, els))) => widen(els, bw, top),
                El::Code(Code::Fmt(f @ Fmt::Binding(_))) => *f = Fmt::Nop,
                _ => {}
            }
        }
    }
    widen(&mut d.initial_codes, bw, top);
    widen(&mut d.els, bw, top);
    // ---- delayed codes: (where the code is, pages to wait, its codes)
    let mut pending: Vec<(Option<usize>, u32, Vec<El>)> = vec![];
    let mut take = |e: &mut El, at: Option<usize>| {
        if let El::Code(Code::Fmt(f @ Fmt::Delay(..))) = e {
            if let Fmt::Delay(n, els) = std::mem::replace(f, Fmt::Nop) {
                pending.push((at, n, els.into_iter().filter(delayable).collect()));
            }
        }
    };
    d.initial_codes.iter_mut().for_each(|e| take(e, None));
    d.els.iter_mut().enumerate().for_each(|(k, e)| take(e, Some(k)));
    let mut origin: Vec<Option<usize>> = (0..d.els.len()).map(Some).collect();
    let mut l = crate::layout::layout(&d, m);
    // the earliest page first: what is put there does not move the top of
    // the pages before it
    while !pending.is_empty() {
        let target = |p: &(Option<usize>, u32, Vec<El>)| p.0.map_or(1, |k| l.lines[l.line_of(k)].page) + p.1;
        let t = pending.iter().map(target).min().unwrap_or(u32::MAX);
        let Some(mut at) = l.lines.iter().find(|x| x.page == t).map(|x| x.start) else { break };
        // (a page that begins with a row of a table: in its first cell, as
        // 6.2 has them come into force there; in front of the `[Row]` they
        // would be in the row before, on the page before)
        if matches!(d.els.get(at), Some(El::Code(Code::Row))) {
            if let Some(c) = d.els[at..].iter().position(|e| matches!(e, El::Code(Code::Cell))) {
                at += c + 1;
                while matches!(d.els.get(at), Some(El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. }))) {
                    at += 1;
                }
            }
        }
        let mut ins: Vec<El> = vec![];
        let mut rest = vec![];
        for p in std::mem::take(&mut pending) {
            if target(&p) == t {
                ins.extend(p.2);
            } else {
                rest.push(p);
            }
        }
        pending = rest;
        if ins.is_empty() {
            continue;
        }
        let k = ins.len();
        for p in pending.iter_mut() {
            if let Some(x) = p.0.as_mut().filter(|x| **x >= at) {
                *x += k;
            }
        }
        origin.splice(at..at, std::iter::repeat_n(None, k));
        d.els.splice(at..at, ins);
        l = crate::layout::layout(&d, m);
    }
    let shift = if top { (0, bw) } else { (bw, 0) };
    Some((Expanded { doc: d, origin, shift }, l))
}

impl Expanded {
    /// For every index of the copy (and one past its end): the document
    /// element there, or the next one after a code that was put in.
    fn back(&self) -> Vec<usize> {
        let n = self.origin.iter().flatten().count();
        let mut v = vec![n; self.origin.len() + 1];
        let mut next = n;
        for (k, o) in self.origin.iter().enumerate().rev() {
            if let Some(r) = o {
                next = *r;
            }
            v[k] = next;
        }
        v
    }

    /// Map the layout of the copy onto the document's own elements.
    pub fn remap(&self, l: &mut Layout) {
        let vn = self.origin.len();
        let back = self.back();
        let n = back[vn];
        if vn == n {
            return;
        }
        let mut fwd = vec![vn; n + 1];
        for (k, o) in self.origin.iter().enumerate() {
            if let Some(r) = o {
                fwd[*r] = k;
            }
        }
        let b = |x: usize| back[x.min(vn)];
        for line in &mut l.lines {
            let (vs, ve) = (line.start, line.end);
            let (s, e) = (b(vs), b(ve).max(b(vs)));
            let last = line.caret.last().copied().unwrap_or((0, 0));
            line.caret = (s..=e).map(|d| line.caret.get(fwd[d].clamp(vs, ve) - vs).copied().unwrap_or(last)).collect();
            line.start = s;
            line.end = e;
            for c in &mut line.cells {
                c.el = b(c.el);
            }
            for t in &mut line.tab_kinds {
                t.0 = b(t.0);
            }
        }
        l.note_nums = l.note_nums.iter().map(|(k, x)| (b(*k), *x)).collect();
        // a delayed header is no element of the document
        for hf in &mut l.page_hf {
            for k in hf.iter_mut() {
                *k = k.and_then(|k| self.origin.get(k).copied().flatten());
            }
        }
        for notes in &mut l.page_notes {
            for k in notes.iter_mut() {
                k.el = b(k.el);
            }
        }
        for r in &mut l.drows {
            if let crate::layout::DRow::Comment { el, .. } | crate::layout::DRow::Subdoc { el, .. } | crate::layout::DRow::Rest { el, .. } = r {
                *el = b(*el);
            }
        }
        for h in &mut l.hyph_ask {
            *h = (b(h.0), b(h.1), b(h.2));
        }
        for bx in &mut l.boxes {
            bx.el = b(bx.el);
        }
    }

    /// The pages of the copy as pages of the document: element numbers
    /// mapped back (Page Mode), odd pages moved away from the bound edge.
    pub fn finish_pages(&self, pages: &mut [Page]) {
        let back = self.back();
        let same = back.len() == self.origin.iter().flatten().count() + 1;
        for p in pages.iter_mut() {
            if !same {
                for r in &mut p.runs {
                    for e in &mut r.els {
                        if let Some(x) = back.get(*e as usize) {
                            *e = *x as u32;
                        }
                    }
                }
            }
            let (dx, dy) = self.shift;
            if (dx, dy) != (0, 0) && p.number % 2 == 1 {
                move_page(p, dx, dy);
            }
        }
    }
}

fn move_page(p: &mut Page, dx: i32, dy: i32) {
    for r in &mut p.runs {
        r.x += dx;
        r.y += dy;
    }
    for r in &mut p.rules {
        r.0 += dx;
        r.1 += dy;
    }
    for i in &mut p.images {
        i.clip = (i.clip.0 + dx, i.clip.1 + dy, i.clip.2, i.clip.3);
        i.dst = (i.dst.0 + dx, i.dst.1 + dy, i.dst.2, i.dst.3);
    }
}

/// Layout of a document with delayed codes or a binding width.
pub fn layout(doc: &Document, m: &dyn Metrics) -> Option<Layout> {
    let (ex, mut l) = expand(doc, m)?;
    ex.remap(&mut l);
    Some(l)
}

/// The pages of such a document.
pub fn build_pages(doc: &Document, m: &dyn Metrics) -> Option<Vec<Page>> {
    let (ex, l) = expand(doc, m)?;
    let mut pages = crate::page::build_pages(&ex.doc, &l, m);
    ex.finish_pages(&mut pages);
    Some(pages)
}

// ================================================================ Booklet

// Print option "Booklet" (Shift-F7, O): like the number of copies it
// belongs to the program, not to a document.
// (Per thread, like the interface in dlg.rs: the program's one UI thread
// has it; tests do not disturb each other.)
thread_local! {
    static BOOKLET: Cell<bool> = const { Cell::new(false) };
    /// `[Dbl-Sided Print]` of the document whose sheets were made last:
    /// what the printer is asked for.
    static JOB_DUPLEX: Cell<u8> = const { Cell::new(0) };
}

pub fn booklet() -> bool {
    BOOKLET.with(|c| c.get())
}

pub fn set_booklet(on: bool) {
    BOOKLET.with(|c| c.set(on))
}

pub fn job_duplex() -> u8 {
    JOB_DUPLEX.with(|c| c.get())
}

/// The sides of the sheets of a booklet of `n` pages, in printing order:
/// (left, right) page of every side, 0-based, None = empty.  Sheet k has
/// the pages (N-2k, 2k+1) in front and (2k+2, N-2k-1) on its back, N
/// being n filled up to a multiple of four.  An empty last side is left
/// out.
pub fn booklet_order(n: usize) -> Vec<(Option<usize>, Option<usize>)> {
    let nn = n.div_ceil(4) * 4;
    let pg = |p: usize| (p <= n).then(|| p - 1);
    let mut v = vec![];
    for k in 0..nn / 4 {
        v.push((pg(nn - 2 * k), pg(2 * k + 1)));
        v.push((pg(2 * k + 2), pg(nn - 2 * k - 1)));
    }
    if v.last() == Some(&(None, None)) {
        v.pop();
    }
    v
}

/// Can the document be printed as a booklet?  Every page must be one of
/// two on its sheet (Subdivide Page 2 × 1 or 1 × 2).
pub fn booklet_paper(layout: &Layout) -> Option<Paper> {
    let first = layout.page_paper.first()?.clone()?;
    let two = is_subdiv(&first).is_some_and(|(c, r)| c * r == 2);
    (two && layout.page_paper.iter().all(|p| p.as_ref() == Some(&first))).then_some(first)
}

fn booklet_sheets(pages: &[Page], paper: &Paper) -> Vec<Page> {
    let mut seq: Vec<Page> = vec![];
    for (a, b) in booklet_order(pages.len()) {
        for p in [a, b] {
            let mut pg = p.map(|k| pages[k].clone()).unwrap_or_default();
            pg.number = seq.len() as u32 + 1;
            seq.push(pg);
        }
    }
    let l = Layout { page_paper: vec![Some(paper.clone()); seq.len()], ..Default::default() };
    crate::fmtpage::arrange_labels(seq, &l)
}

/// The sheets that are printed: logical pages (labels, subdivided pages)
/// arranged on their sheets, as a booklet when that is chosen.
pub fn sheets(doc: &Document, pages: Vec<Page>, layout: &Layout) -> Vec<Page> {
    JOB_DUPLEX.with(|c| c.set(duplex(doc)));
    if booklet() {
        if let Some(paper) = booklet_paper(layout) {
            return booklet_sheets(&pages, &paper);
        }
    }
    crate::fmtpage::arrange_labels(pages, layout)
}

// ================================================================== menus

/// The first element of the page the cursor is on.
fn page_top(wp: &mut Wp) -> usize {
    let e = wp.ed();
    e.ensure_layout();
    let pg = e.layout.lines[e.layout.line_of(e.cursor)].page;
    e.layout.lines.iter().find(|l| l.page == pg).map_or(0, |l| l.start)
}

/// Put a page code at the top of the current page; one of its kind that
/// already stands there is replaced.
pub fn put_page_code(wp: &mut Wp, f: Fmt) {
    let at = page_top(wp);
    let e = wp.ed();
    e.snapshot();
    let mut k = at;
    while let Some(El::Code(c)) = e.doc.els.get(k) {
        let same = match (c, &f) {
            (Code::Fmt(Fmt::Delay(a, _)), Fmt::Delay(b, _)) => a == b,
            (Code::Fmt(x), _) => std::mem::discriminant(x) == std::mem::discriminant(&f),
            _ => false,
        };
        if same {
            e.doc.els[k] = El::Code(Code::Fmt(f));
            e.dirty();
            return;
        }
        if !matches!(c, Code::Fmt(_) | Code::LRMargin { .. } | Code::TBMargin { .. } | Code::HeadFoot { .. }) {
            break;
        }
        k += 1;
    }
    e.doc.els.insert(at, El::Code(Code::Fmt(f)));
    if e.cursor >= at {
        e.cursor += 1;
    }
    if let Some(b) = e.block_anchor.as_mut().filter(|b| **b >= at) {
        *b += 1;
    }
    e.dirty();
}

/// The `[Delay:n]` on the current page, if there is one.
pub(crate) fn delay_on_page(wp: &mut Wp, n: u32) -> Option<(usize, Vec<El>)> {
    let e = wp.ed();
    e.ensure_layout();
    let pg = e.layout.lines[e.layout.line_of(e.cursor)].page;
    let (s, t) = e.layout.lines.iter().filter(|l| l.page == pg).fold((usize::MAX, 0), |a, l| (a.0.min(l.start), a.1.max(l.end)));
    (s..t.min(e.doc.els.len())).find_map(|k| match &e.doc.els[k] {
        El::Code(Code::Fmt(Fmt::Delay(x, els))) if *x == n => Some((k, els.clone())),
        _ => None,
    })
}

/// Format, Page, Delay Codes: asks for the number of pages, then opens
/// the codes for editing (those of a `[Delay]` with that number already
/// on this page, or none).
pub fn delay_menu(wp: &mut Wp) {
    wp.push(Prompt::new("Number of pages to delay: ", "1", |wp, s| {
        let n = s?.trim().parse::<u32>().ok()?;
        let old = delay_on_page(wp, n);
        let els = old.as_ref().map(|o| o.1.clone()).unwrap_or_default();
        crate::subedit::open(wp, "Delay Codes", els, true, move |wp, els| {
            let els: Vec<El> = els.into_iter().filter(delayable).collect();
            if els.is_empty() && old.is_none() {
                return;
            }
            put_page_code(wp, Fmt::Delay(n, els));
        });
        None
    }));
}

/// Print, Binding Offset: one `[Binding Width]` at the top of the document.
pub fn set_binding(wp: &mut Wp, w: i32) {
    let e = wp.ed();
    e.snapshot();
    let before = e.doc.els.len();
    let cur = e.cursor;
    let mut gone = 0;
    let mut k = 0;
    e.doc.els.retain(|x| {
        let hit = matches!(x, El::Code(Code::Fmt(Fmt::Binding(_))));
        if hit && k < cur {
            gone += 1;
        }
        k += 1;
        !hit
    });
    let initial = e.doc.initial_codes.len();
    e.doc.initial_codes.retain(|x| !matches!(x, El::Code(Code::Fmt(Fmt::Binding(_)))));
    e.cursor -= gone;
    if w > 0 {
        e.doc.els.insert(0, El::Code(Code::Fmt(Fmt::Binding(w))));
        e.cursor += 1;
    }
    // (also when only a code of the Initial Codes went)
    if w > 0 || before != e.doc.els.len() || initial != e.doc.initial_codes.len() {
        e.dirty();
    }
}

/// Keys of the Print screen that belong to this module: B Binding Offset,
/// O Booklet.  Some(screen to open) when the key was one of them.
pub fn print_key(wp: &mut Wp, c: char) -> Option<Option<Box<dyn crate::ui::Screen>>> {
    match c {
        'b' => {
            let cur = fmt_inches(binding(&wp.ed_ref().doc));
            Some(Some(Prompt::new("Binding Offset: ", &cur, |wp, s| {
                if let Some(w) = s.and_then(|s| parse_measure(&s)) {
                    set_binding(wp, w.clamp(0, 4800));
                    wp.after_edit();
                }
                None
            })))
        }
        'o' => {
            let on = !booklet();
            wp.ed().ensure_layout();
            if on && booklet_paper(&wp.ed_ref().layout).is_none() {
                wp.flash("Booklet: first Subdivide Page into 2 columns (Shift-F8, Page)");
            } else {
                set_booklet(on);
            }
            Some(None)
        }
        _ => None,
    }
}

/// The values the Print screen shows for Binding Offset and Booklet.
pub fn print_values(wp: &Wp) -> (String, String) {
    let d = &wp.ed_ref().doc;
    (fmt_inches(binding(d)), if booklet() { "Yes" } else { "No" }.to_string())
}

// ============================================================= other files

/// Word's settings for what it has of this, in the two places its
/// schema wants them: mirrored margins with the gutter for the binding
/// width; two pages per sheet for a page subdivided in two, book fold
/// while Booklet is chosen.
pub fn settings_xml(doc: &Document) -> (String, String) {
    let mut head = String::new();
    if binding(doc) > 0 {
        head.push_str("<w:mirrorMargins/>");
        if binds_top(doc) {
            head.push_str("<w:gutterAtTop/>");
        }
    }
    let sub = codes(doc).find_map(|f| if let Fmt::Subdivide(x) = f { Some(*x) } else { None }).flatten();
    let tail = match (sub, landscape(doc)) {
        (Some((2, 1)), true) if booklet() => "<w:bookFoldPrinting/>",
        (Some((2, 1)), true) | (Some((1, 2)), false) => "<w:printTwoOnOne/>",
        _ => "",
    };
    (head, tail.to_string())
}

/// A Word file read: its gutter becomes the binding width, two pages per
/// sheet or book fold a subdivided page.
pub fn after_read(d: &Document, docxml: &str, settings: Option<&str>, pre: &mut Vec<El>) {
    let gutter = docxml.rfind("<w:pgMar").and_then(|i| {
        let tag = &docxml[i..docxml[i..].find('>').map_or(docxml.len(), |k| i + k)];
        let v = tag.split("w:gutter=\"").nth(1)?;
        v[..v.find('"')?].parse::<i32>().ok()
    });
    let st = settings.unwrap_or("");
    if let Some(g) = gutter.filter(|g| (1..=31680).contains(g) && st.contains("<w:mirrorMargins/>")) {
        pre.push(El::Code(Code::Fmt(Fmt::Binding(g * 1200 / 1440))));
    }
    if st.contains("<w:printTwoOnOne/>") || st.contains("<w:bookFoldPrinting/>") {
        pre.push(El::Code(Code::Fmt(Fmt::Subdivide(Some(if landscape(d) { (2, 1) } else { (1, 2) })))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Func, Input};
    use crate::layout::MonoMetrics;

    fn code(f: Fmt) -> El {
        El::Code(Code::Fmt(f))
    }
    fn text(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }
    /// Letter paper, 1" margins, 10 characters and 6 lines to the inch.
    fn doc(t: &str) -> Document {
        let mut d = Document::from_text(t);
        d.init.page_width = 10200;
        d.init.page_height = 13200;
        d.init.justify = Justify::Left;
        d
    }
    fn landscape_paper() -> El {
        code(Fmt::Paper(Paper { w: 13200, h: 10200, ty: "Standard".into(), labels: None }))
    }
    fn lay(d: &Document) -> Layout {
        crate::layout::layout(d, &MonoMetrics)
    }
    fn pages(d: &Document) -> Vec<Page> {
        crate::page::build_pages(d, &lay(d), &MonoMetrics)
    }
    fn printed(d: &Document) -> Vec<Page> {
        let l = lay(d);
        sheets(d, crate::page::build_pages(d, &l, &MonoMetrics), &l)
    }
    /// (text, x, top of the line) of every run of a page.
    fn runs(p: &Page) -> Vec<(String, i32)> {
        p.runs.iter().map(|r| (r.text.iter().collect(), r.x)).collect()
    }
    fn words(p: &Page) -> Vec<String> {
        p.runs.iter().map(|r| r.text.iter().collect()).collect()
    }
    fn find<'a>(p: &'a Page, t: &str) -> &'a crate::page::Run {
        p.runs.iter().find(|r| r.text.iter().collect::<String>() == t).unwrap_or_else(|| panic!("{t} not in {:?}", words(p)))
    }
    fn shown(d: &Document) -> String {
        d.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(c) => crate::reveal::code_text(c),
        }).collect()
    }
    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }
    fn wp_with(d: Document) -> Wp {
        let mut wp = Wp::new(80, 25);
        let e = wp.ed();
        e.doc = d;
        e.relayout();
        wp
    }
    fn header(t: &str) -> El {
        El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text(t) })
    }

    // ---------------------------------------------------------- the codes

    #[test]
    fn codes_in_reveal_codes_and_in_the_file() {
        let all = [
            (Fmt::Subdivide(Some((2, 1))), "[Subdivide Page:2,1]"),
            (Fmt::Subdivide(None), "[Subdivide Page:Off]"),
            (Fmt::Delay(3, vec![header("Top; of|page"), El::Code(Code::LRMargin { left: 2400, right: 600 })]), "[Delay:3]"),
            (Fmt::Duplex(1), "[Dbl-Sided Print:Long Edge]"),
            (Fmt::Duplex(2), "[Dbl-Sided Print:Short Edge]"),
            (Fmt::Duplex(0), "[Dbl-Sided Print:None]"),
            (Fmt::Binding(600), "[Binding Width:0.5\"]"),
        ];
        let mut d = doc("text");
        for (f, t) in &all {
            assert_eq!(crate::reveal::code_text(&Code::Fmt(f.clone())), *t);
            assert_eq!(Fmt::from_stream(&f.to_stream()).as_ref(), Some(f));
            d.els.insert(0, code(f.clone()));
        }
        // our own .docx keeps all of them exactly
        let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(back.els, d.els);
        // a 5.1 file has none of them: the report says so
        let (_, lost) = crate::wp5w::report(&d);
        for what in ["subdivided pages \u{d7}2", "delayed codes", "double-sided printing \u{d7}3", "binding width"] {
            assert!(lost.iter().any(|l| l == what), "{what}: {lost:?}");
        }
    }

    #[test]
    fn word_gets_gutter_and_two_pages_per_sheet() {
        let mut d = doc("text");
        d.els.insert(0, code(Fmt::Binding(600)));
        d.els.insert(0, code(Fmt::Subdivide(Some((2, 1)))));
        d.els.insert(0, landscape_paper());
        assert_eq!(settings_xml(&d), ("<w:mirrorMargins/><w:gutterAtTop/>".to_string(), "<w:printTwoOnOne/>".to_string()));
        set_booklet(true);
        assert_eq!(settings_xml(&d).1, "<w:bookFoldPrinting/>");
        set_booklet(false);
        d.els.insert(0, code(Fmt::Duplex(2)));
        assert_eq!(settings_xml(&d).0, "<w:mirrorMargins/>");
        // a Word file with these: codes again
        let mut pre = vec![];
        let land = Document { els: vec![landscape_paper()], ..doc("") };
        after_read(&land, "<w:pgMar w:left=\"1440\" w:gutter=\"720\"/>", Some("<w:mirrorMargins/><w:bookFoldPrinting/>"), &mut pre);
        assert_eq!(pre, vec![code(Fmt::Binding(600)), code(Fmt::Subdivide(Some((2, 1))))]);
        let mut pre = vec![];
        after_read(&doc(""), "<w:pgMar w:gutter=\"720\"/>", Some("<w:printTwoOnOne/>"), &mut pre);
        assert_eq!(pre, vec![code(Fmt::Subdivide(Some((1, 2))))]);
    }

    // ------------------------------------------------------ Subdivide Page

    #[test]
    fn two_logical_pages_side_by_side() {
        // landscape Letter in two columns: logical pages of 5.5" x 8.5"
        let mut d = doc("Anna\u{c}Bert\u{c}Carl and a line of words that is longer than the three and a half inches between the margins");
        d.els.insert(0, code(Fmt::Subdivide(Some((2, 1)))));
        d.els.insert(0, landscape_paper());
        let l = lay(&d);
        assert_eq!(l.pages, 3);
        let p = l.page_paper[0].as_ref().unwrap();
        assert_eq!(is_subdiv(p), Some((2, 1)));
        assert_eq!((p.w, p.h, p.labels.as_ref().unwrap().w, p.labels.as_ref().unwrap().h), (13200, 10200, 6600, 10200));
        // the margins hold on every logical page: 3.5" of text, 35 characters
        let third: Vec<_> = l.lines.iter().filter(|x| x.page == 3).collect();
        assert!(third.len() == 3 && third.iter().all(|x| x.right == 5400 && x.cells.len() <= 35), "{:?}", third.iter().map(|x| (x.right, x.cells.len())).collect::<Vec<_>>());
        let lp = crate::page::build_pages(&d, &l, &MonoMetrics);
        assert_eq!((lp[0].width, lp[0].height), (6600, 10200));
        let s = sheets(&d, lp, &l);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].width, s[0].height), (13200, 10200));
        assert_eq!(runs(&s[0]), vec![("Anna".to_string(), 1200), ("Bert".to_string(), 6600 + 1200)]);
        assert_eq!(find(&s[0], "Anna").y, find(&s[0], "Bert").y);
        assert_eq!(runs(&s[1])[0], ("Carl and a line of words that is ".to_string(), 1200));
    }

    #[test]
    fn four_logical_pages_fill_and_break() {
        // Letter in 2 x 2: logical pages of 4.25" x 5.5"; 3.5" of text
        // lines = 21 lines on each
        let t: String = (1..=30).map(|k| format!("L{k}\n")).collect::<String>() + "\u{c}P3\u{c}P4\u{c}P5";
        let mut d = doc(&t);
        d.els.insert(0, code(Fmt::Subdivide(Some((2, 2)))));
        let l = lay(&d);
        assert_eq!(l.pages, 5);
        assert_eq!(l.lines.iter().filter(|x| x.page == 1).count(), 21);
        let s = printed(&d);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].width, s[0].height), (10200, 13200));
        let at = |t: &str| {
            let r = find(&s[0], t);
            (r.x, r.y - find(&s[0], "L1").y)
        };
        // L1 top left, L22 top right; a hard page ends a logical page:
        // P3 bottom left, P4 bottom right; P5 on the next sheet
        assert_eq!(at("L1"), (1200, 0));
        assert_eq!(at("L22"), (5100 + 1200, 0));
        assert_eq!(at("P3"), (1200, 6600));
        assert_eq!(at("P4"), (5100 + 1200, 6600));
        assert_eq!(runs(&s[1]), vec![("P5".to_string(), 1200)]);
    }

    #[test]
    fn subdivide_from_its_page_and_off() {
        // page 1 whole, pages 2 and 3 halves of one sheet, page 4 whole again
        let mut d = doc("One\u{c}Two\u{c}Three\u{c}Four");
        let k = d.els.iter().position(|e| *e == El::Ch('F')).unwrap();
        d.els.insert(k, code(Fmt::Subdivide(None)));
        let k = d.els.iter().position(|e| *e == El::Ch('T')).unwrap();
        d.els.insert(k, code(Fmt::Subdivide(Some((1, 2)))));
        let l = lay(&d);
        let sizes: Vec<_> = crate::page::build_pages(&d, &l, &MonoMetrics).iter().map(|p| (p.width, p.height)).collect();
        assert_eq!(sizes, vec![(10200, 13200), (10200, 6600), (10200, 6600), (10200, 13200)]);
        let s = printed(&d);
        assert_eq!(s.len(), 3);
        assert!(s.iter().all(|p| (p.width, p.height) == (10200, 13200)));
        assert_eq!(words(&s[1]), ["Two", "Three"]);
        assert_eq!(find(&s[1], "Three").y - find(&s[1], "Two").y, 6600);
        assert_eq!(words(&s[2]), ["Four"]);
        // a new paper size stays subdivided
        let mut d = doc("One\u{c}Two");
        d.els.insert(0, code(Fmt::Subdivide(Some((2, 1)))));
        let k = d.els.iter().position(|e| *e == El::Ch('T')).unwrap();
        d.els.insert(k, landscape_paper());
        let l = lay(&d);
        assert_eq!(l.page_paper.iter().map(|p| p.as_ref().and_then(|p| p.labels.as_ref().map(|l| l.w))).collect::<Vec<_>>(), vec![Some(5100), Some(6600)]);
    }

    // --------------------------------------------------------- Delay Codes

    fn five_pages() -> Document {
        doc("p1\u{c}p2\u{c}p3\u{c}p4\u{c}p5")
    }

    #[test]
    fn a_delayed_header_starts_pages_later() {
        for (n, from) in [(0u32, 1usize), (1, 2), (3, 4), (7, 99)] {
            let mut d = five_pages();
            d.els.insert(0, code(Fmt::Delay(n, vec![header("HEAD")])));
            let p = pages(&d);
            assert_eq!(p.len(), 5);
            let has: Vec<bool> = p.iter().map(|p| words(p).contains(&"HEAD".to_string())).collect();
            assert_eq!(has, (1..=5).map(|k| k >= from).collect::<Vec<_>>(), "delay {n}");
            // the body text moves down where the header is
            let y = |k: usize| find(&p[k], &format!("p{}", k + 1)).y;
            if from == 4 {
                assert!(y(3) > y(2) && y(4) == y(3) && y(2) == y(0));
            }
        }
        // counted from the page the code is on
        let mut d = five_pages();
        let k = d.els.iter().position(|e| *e == El::Ch('3')).unwrap() - 1;
        d.els.insert(k, code(Fmt::Delay(1, vec![header("HEAD")])));
        let has: Vec<bool> = pages(&d).iter().map(|p| words(p).contains(&"HEAD".to_string())).collect();
        assert_eq!(has, [false, false, false, true, true]);
    }

    #[test]
    fn delayed_margins() {
        let lr = |n| code(Fmt::Delay(n, vec![El::Code(Code::LRMargin { left: 2400, right: 1800 })]));
        for (n, from) in [(0u32, 0usize), (1, 1), (3, 3)] {
            let mut d = five_pages();
            d.els.insert(0, lr(n));
            let xs: Vec<i32> = pages(&d).iter().enumerate().map(|(k, p)| find(p, &format!("p{}", k + 1)).x).collect();
            assert_eq!(xs, (0..5).map(|k| if k >= from { 2400 } else { 1200 }).collect::<Vec<_>>(), "delay {n}");
        }
        // across a soft page break: the lines of page 2 are wrapped for
        // the new margins, the layout still covers every element in order
        let para = "word ".repeat(13 * 70);
        let mut d = doc(&para);
        let plain = lay(&d);
        d.els.insert(0, lr(1));
        let l = lay(&d);
        assert!(l.pages >= 2);
        for x in &l.lines {
            assert_eq!(x.right, if x.page == 1 { 9000 } else { 8400 }, "page {}", x.page);
        }
        assert_eq!(l.lines.iter().filter(|x| x.page == 1).count(), plain.lines.iter().filter(|x| x.page == 1).count());
        assert_eq!(l.lines[0].start, 0);
        assert!(l.lines.windows(2).all(|w| w[0].end == w[1].start));
        assert_eq!(l.lines.last().unwrap().end, d.els.len());
        assert!(l.lines.iter().all(|x| x.caret.len() == x.end - x.start + 1 && x.cells.iter().all(|c| c.el >= x.start && c.el < x.end.max(x.start + 1))));
        let second = l.lines.iter().find(|x| x.page == 2).unwrap();
        assert_eq!(second.caret[0].1, 2400);
        let p = pages(&d);
        assert_eq!((p[0].runs[0].x, p[1].runs[0].x), (1200, 2400));
        // top and bottom margins: fewer lines from page 3 on
        let t: String = (1..=200).map(|k| format!("L{k}\n")).collect();
        let mut d = doc(&t);
        d.els.insert(0, code(Fmt::Delay(2, vec![El::Code(Code::TBMargin { top: 2400, bottom: 2400 })])));
        let l = lay(&d);
        let count = |pg: u32| l.lines.iter().filter(|x| x.page == pg).count();
        assert_eq!((count(1), count(2), count(3), count(4)), (54, 54, 42, 42));
        assert_eq!(l.lines.iter().find(|x| x.page == 3).unwrap().y, 2400);
    }

    // ------------------------------------------- binding, double-sided

    #[test]
    fn binding_width_moves_odd_and_even_pages_apart() {
        let para = "word ".repeat(13 * 130);
        let mut d = doc(&para);
        let plain = pages(&d);
        d.els.insert(0, code(Fmt::Binding(600)));
        assert!(!binds_top(&d));
        let l = lay(&d);
        // half an inch less text on every page
        assert!(l.lines.iter().all(|x| x.right == 9000 - 600));
        let p = pages(&d);
        assert!(p.len() >= 3);
        let left = |p: &Page| p.runs.iter().map(|r| r.x).min().unwrap();
        let right = |p: &Page| p.runs.iter().map(|r| r.x + r.adv.iter().sum::<i32>()).max().unwrap();
        // odd pages: inside margin on the left 1.5"; even pages: on the right
        assert_eq!((left(&p[0]), left(&p[1]), left(&p[2])), (1800, 1200, 1800));
        assert!(right(&p[0]) <= 9000 && right(&p[0]) > 8400 && right(&p[1]) <= 8400, "{} {}", right(&p[0]), right(&p[1]));
        assert_eq!(p[0].runs[0].y, plain[0].runs[0].y);
        // Short Edge: bound at the top; odd pages move down
        d.els.insert(0, code(Fmt::Duplex(2)));
        assert!(binds_top(&d) && duplex(&d) == 2);
        let l = lay(&d);
        assert!(l.lines.iter().all(|x| x.right == 9000));
        assert_eq!(l.lines.iter().filter(|x| x.page == 1).count(), 51);
        let p = pages(&d);
        assert_eq!((left(&p[0]), left(&p[1])), (1200, 1200));
        assert_eq!((p[0].runs[0].y, p[1].runs[0].y), (plain[0].runs[0].y + 600, plain[0].runs[0].y));
        // the printer is asked for what the document says
        printed(&d);
        assert_eq!(job_duplex(), 2);
        // landscape, Long Edge: the long edge is the top
        let mut d = doc("x");
        d.els.insert(0, code(Fmt::Duplex(1)));
        assert!(!binds_top(&d));
        d.els.insert(0, landscape_paper());
        assert!(binds_top(&d));
    }

    // ------------------------------------------------------------- Booklet

    #[test]
    fn booklet_order_of_the_sides() {
        let o = |n: usize| -> Vec<(usize, usize)> { booklet_order(n).iter().map(|(a, b)| (a.map_or(0, |x| x + 1), b.map_or(0, |x| x + 1))).collect() };
        // 1-based page numbers, 0 = empty half
        assert_eq!(o(0), []);
        assert_eq!(o(1), [(0, 1)]);
        assert_eq!(o(4), [(4, 1), (2, 3)]);
        assert_eq!(o(5), [(0, 1), (2, 0), (0, 3), (4, 5)]);
        assert_eq!(o(8), [(8, 1), (2, 7), (6, 3), (4, 5)]);
        assert_eq!(o(12), [(12, 1), (2, 11), (10, 3), (4, 9), (8, 5), (6, 7)]);
    }

    #[test]
    fn booklet_sheets_are_imposed() {
        let mut d = doc("p1\u{c}p2\u{c}p3\u{c}p4\u{c}p5\u{c}p6\u{c}p7\u{c}p8");
        d.els.insert(0, code(Fmt::Subdivide(Some((2, 1)))));
        d.els.insert(0, landscape_paper());
        // reading order without the option
        set_booklet(false);
        let s = printed(&d);
        assert_eq!(s.iter().map(words).collect::<Vec<_>>(), [["p1", "p2"], ["p3", "p4"], ["p5", "p6"], ["p7", "p8"]]);
        set_booklet(true);
        let s = printed(&d);
        assert_eq!(s.iter().map(words).collect::<Vec<_>>(), [["p8", "p1"], ["p2", "p7"], ["p6", "p3"], ["p4", "p5"]]);
        assert!(s.iter().all(|p| (p.width, p.height) == (13200, 10200)));
        assert_eq!((find(&s[0], "p8").x, find(&s[0], "p1").x), (1200, 6600 + 1200));
        assert_eq!(s.iter().map(|p| p.number).collect::<Vec<_>>(), [1, 2, 3, 4]);
        // five pages: empty halves
        let k = d.els.iter().position(|e| *e == El::Ch('5')).unwrap();
        d.els.truncate(k + 1);
        let s = printed(&d);
        assert_eq!(s.iter().map(runs).collect::<Vec<_>>(), [vec![("p1".to_string(), 7800)], vec![("p2".to_string(), 1200)], vec![("p3".to_string(), 7800)], vec![("p4".to_string(), 1200), ("p5".to_string(), 7800)]]);
        // a document that is not subdivided in two prints as it is
        let s = printed(&five_pages());
        assert_eq!(s.len(), 5);
        set_booklet(false);
    }

    // --------------------------------------------------------------- menus

    #[test]
    fn page_menu_in_both_interfaces() {
        // 5.1: Shift-F8, 2, V (columns x rows), L (double-sided)
        let mut wp = wp_with(five_pages());
        wp.ed().cursor = 4; // on page 2
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2v2x1");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "l2");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        // both at the top of page 2
        assert_eq!(shown(&wp.ed_ref().doc), "p1[HPg][Dbl-Sided Print:Long Edge][Subdivide Page:2,1]p2[HPg]p3[HPg]p4[HPg]p5");
        assert_eq!(wp.ed_ref().cursor, 6);
        // again: the codes there are replaced; 1 x 1 is Off
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2v1");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "ls");
        wp.input(Input::Func(Func::Exit));
        assert_eq!(shown(&wp.ed_ref().doc), "p1[HPg][Dbl-Sided Print:Short Edge][Subdivide Page:Off]p2[HPg]p3[HPg]p4[HPg]p5");
        // 6.x: Shift-F8, 3 (Page), 6 Subdivide Page, 8 Double-sided Printing
        crate::dlg::set(true);
        let mut wp = wp_with(five_pages());
        wp.input(Input::Func(Func::Format));
        // (6.2's Subdivide Page box: 1 columns, 2 rows, then OK)
        keys(&mut wp, "3612");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "22");
        wp.input(Input::Func(Func::Exit));
        keys(&mut wp, "83");
        // (F7: back to the Format box, as in 6.2; F7 there leaves it)
        wp.input(Input::Func(Func::Exit));
        wp.input(Input::Func(Func::Exit));
        crate::dlg::set(false);
        assert!(!wp.has_screens());
        assert_eq!(shown(&wp.ed_ref().doc), "[Dbl-Sided Print:Short Edge][Subdivide Page:2,2]p1[HPg]p2[HPg]p3[HPg]p4[HPg]p5");
    }

    #[test]
    fn delay_codes_menu_in_both_interfaces() {
        for six in [false, true] {
            crate::dlg::set(six);
            let mut wp = wp_with(five_pages());
            wp.ed().cursor = 4;
            // Shift-F8, Page, D, 2 pages, Enter: the codes screen with
            // Reveal Codes; there Shift-F8, Line, Margins 2" 2"; F7
            wp.input(Input::Func(Func::Format));
            keys(&mut wp, if six { "3d" } else { "2d" });
            keys(&mut wp, "2");
            wp.input(Input::Func(Func::Enter));
            assert!(wp.has_screens() && wp.ed_ref().reveal && wp.ed_ref().doc.els.is_empty());
            wp.ed().insert_code(Code::LRMargin { left: 2400, right: 2400 });
            keys(&mut wp, "text is not kept");
            wp.input(Input::Func(Func::Exit));
            crate::dlg::set(false);
            assert!(!wp.has_screens());
            assert_eq!(shown(&wp.ed_ref().doc), "p1[HPg][Delay:2]p2[HPg]p3[HPg]p4[HPg]p5");
            assert_eq!(wp.ed_ref().doc.els[3], code(Fmt::Delay(2, vec![El::Code(Code::LRMargin { left: 2400, right: 2400 })])));
            let xs: Vec<i32> = pages(&wp.ed_ref().doc).iter().map(|p| p.runs[0].x).collect();
            assert_eq!(xs, [1200, 1200, 1200, 2400, 2400]);
            // the same number again: its codes are there to edit
            crate::dlg::set(six);
            wp.input(Input::Func(Func::Format));
            keys(&mut wp, if six { "3d" } else { "2d" });
            keys(&mut wp, "2");
            wp.input(Input::Func(Func::Enter));
            assert_eq!(wp.ed_ref().doc.els.len(), 1);
            wp.ed().insert_code(Code::LineSpacing(200));
            wp.input(Input::Func(Func::Exit));
            crate::dlg::set(false);
            assert_eq!(shown(&wp.ed_ref().doc), "p1[HPg][Delay:2]p2[HPg]p3[HPg]p4[HPg]p5");
            assert!(matches!(&wp.ed_ref().doc.els[3], El::Code(Code::Fmt(Fmt::Delay(2, els))) if els.len() == 2));
        }
    }

    #[test]
    fn menus_on_the_codes_screen_return_to_it() {
        // Shift-F8, 2, D, 1, Enter; there Shift-F8, 1, 7: margins 2" and
        // 2"; F7 leaves the menus only, the next F7 the codes screen
        let mut wp = wp_with(five_pages());
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2d1");
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "172");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "2");
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Exit));
        assert!(wp.has_screens());
        assert_eq!(shown(&wp.ed_ref().doc), "[L/R Mar:2\",2\"]");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        assert_eq!(shown(&wp.ed_ref().doc), "[Delay:1]p1[HPg]p2[HPg]p3[HPg]p4[HPg]p5");
        // from the first line of page 2
        let xs: Vec<i32> = pages(&wp.ed_ref().doc).iter().map(|p| p.runs[0].x).collect();
        assert_eq!(xs, [1200, 2400, 2400, 2400, 2400]);
        // (a margin code at the start of a line holds for that line)
        let mut d = doc("one");
        d.els.insert(0, El::Code(Code::LRMargin { left: 3600, right: 1200 }));
        assert_eq!(lay(&d).lines[0].caret[0].1, 3600);
    }

    #[test]
    fn print_screen_binding_offset_and_booklet() {
        let mut d = five_pages();
        d.els.insert(0, code(Fmt::Subdivide(Some((2, 1)))));
        d.els.insert(0, landscape_paper());
        let mut wp = wp_with(d);
        wp.ed().cursor = 5;
        set_booklet(false);
        // Shift-F7, B, 0.5", Enter; O
        wp.input(Input::Func(Func::Print));
        assert_eq!(print_values(&wp), ("0\"".to_string(), "No".to_string()));
        keys(&mut wp, "b.5");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "o");
        assert_eq!(print_values(&wp), ("0.5\"".to_string(), "Yes".to_string()));
        assert!(shown(&wp.ed_ref().doc).starts_with("[Binding Width:0.5\"][Paper Sz/Typ"));
        assert_eq!(wp.ed_ref().cursor, 6);
        // the sheets as they are sent: a booklet
        let s = crate::print::pages_of(&mut wp);
        assert_eq!(s.len(), 4);
        assert_eq!(words(&s[3]), ["p4", "p5"]);
        // B, 0: the code goes; O again: off
        keys(&mut wp, "b0");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "o");
        assert_eq!(print_values(&wp), ("0\"".to_string(), "No".to_string()));
        assert!(shown(&wp.ed_ref().doc).starts_with("[Paper Sz/Typ"));
        // not subdivided in two: Booklet stays off
        let mut wp = wp_with(five_pages());
        wp.input(Input::Func(Func::Print));
        keys(&mut wp, "o");
        assert!(!booklet());
    }
}
