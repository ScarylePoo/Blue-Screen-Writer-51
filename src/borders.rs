//! Paragraph and page borders with fills (Graphics, Borders — a 6.x
//! feature).  The codes are `Fmt::ParaBorder` / `Fmt::PageBorder`
//! (fmt.rs): one line style for all four sides and a gray fill.
//!
//! * A paragraph border applies to the paragraph its code is in and to
//!   every paragraph after it, until the next such code.  Consecutive
//!   bordered paragraphs share one box.  The box lies a little outside
//!   the left and right margin (as Word draws it), with room made above
//!   its first and below its last line.  At a page break the box is
//!   closed at the end of the page and opened again on the next one
//!   (those two lines stand in the page margins, next to the text).
//!   Text in tables and text columns gets no border.
//! * A page border applies to the page its code is on and every page
//!   after it: a box around the text area, a little outside the margins.
//!
//! This module: where the boxes go (layout, printing), the Word XML, the
//! editing functions and the menus.

use crate::doc::*;
use crate::editor::Editor;
use crate::fmt::{Border, ColBorder, ColSides, Fmt};
use crate::keys::{Func, Input};
use crate::layout::{Layout, LineEnd, VRow};
use crate::menus::{Edit, Form, Item};
use crate::page::{Page, rule_half};
use crate::screens::MenuLine;
use crate::ui::{Outcome, Screen, Wp};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Room between the text and a paragraph border: left/right (4 pt) and
/// above/below (2 pt), WPU.
pub const GAP_H: i32 = 67;
pub const GAP_V: i32 = 33;
/// Room between the text area and a page border (12 pt).
pub const GAP_PAGE: i32 = 200;

impl Border {
    /// Nothing to draw: no line and no fill.
    pub fn is_empty(&self) -> bool {
        match self.deco {
            Some(d) => d.is_empty(),
            None => self.line == LineStyle::None && self.fill == 0,
        }
    }
}

/// Where the lines of a border stand and the room it takes.  Sides:
/// 0 left, 1 right, 2 top, 3 bottom.
#[derive(Clone, Copy, Debug)]
pub struct Geom {
    /// from the text to the middle of the line (without the usual gap of
    /// the kind of border)
    pub line: [i32; 4],
    /// from the text to the outer end of everything (line, room outside,
    /// shadow)
    pub room: [i32; 4],
}

/// The geometry of a border whose usual gap between text and line is
/// `gap` (left, right, top, bottom).
pub fn geom(b: Border, gap: [i32; 4]) -> Geom {
    let d = b.deco();
    let mut g = Geom { line: [0; 4], room: [0; 4] };
    for k in 0..4 {
        let w = match b.deco {
            Some(_) => crate::linefill::pen_width(&[], d.sides[k], 0),
            None => 2 * rule_half(b.line),
        };
        g.line[k] = gap[k] + d.inside[k] + w / 2;
        g.room[k] = gap[k] + d.inside[k] + w + d.outside[k];
    }
    if d.shadow.dir != 0 && d.shadow.width > 0 {
        let (right, lower) = (d.shadow.dir == 1 || d.shadow.dir == 3, d.shadow.dir == 1 || d.shadow.dir == 2);
        g.room[if right { 1 } else { 0 }] += d.shadow.width;
        g.room[if lower { 3 } else { 2 }] += d.shadow.width;
    }
    g
}

const GAP_PARA: [i32; 4] = [GAP_H, GAP_H, GAP_V, GAP_V];

fn para_code(e: &El) -> Option<Option<Border>> {
    match e {
        El::Code(Code::Fmt(Fmt::ParaBorder(b))) => Some(*b),
        _ => None,
    }
}

fn page_code(e: &El) -> Option<Option<Border>> {
    match e {
        El::Code(Code::Fmt(Fmt::PageBorder(b))) => Some(*b),
        _ => None,
    }
}

/// The paragraph border after these elements (`cur` before them).
pub fn scan_para(cur: &mut Option<Border>, els: &[El]) {
    for e in els {
        if let Some(b) = para_code(e) {
            *cur = b;
        }
    }
}

fn has_para(doc: &Document) -> bool {
    doc.initial_codes.iter().chain(doc.els.iter()).any(|e| matches!(para_code(e), Some(Some(_))))
}

// ================================================================ layout

/// The border a line stands in, and the margins of its paragraph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineBorder {
    pub b: Border,
    pub left: i32,
    pub right: i32,
}

/// For every line: the border of its paragraph (None: none, or the line
/// is in a table or in text columns).  The border of a paragraph is the
/// one in effect at its end, so a code anywhere in it counts for all of it.
pub fn line_borders(doc: &Document, l: &Layout) -> Vec<Option<LineBorder>> {
    let n = l.lines.len();
    let mut out = vec![None; n];
    let (mut cur, mut left, mut right, mut tbl) = (None, doc.init.left, doc.init.right, false);
    let mut apply = |e: &El, cur: &mut Option<Border>, tbl: &mut bool| match e {
        El::Code(Code::Fmt(Fmt::ParaBorder(b))) => *cur = *b,
        El::Code(Code::LRMargin { left: a, right: b }) => {
            left = *a;
            right = *b;
        }
        El::Code(Code::TblDef { .. }) => *tbl = true,
        El::Code(Code::TblOff) => *tbl = false,
        _ => {}
    };
    for e in &doc.initial_codes {
        apply(e, &mut cur, &mut tbl);
    }
    let (mut scan, mut first) = (0usize, 0usize);
    let mut margins = (doc.init.left, doc.init.right);
    for li in 0..n {
        let line = &l.lines[li];
        if line.term == LineEnd::Soft && li + 1 < n {
            continue;
        }
        // the paragraph is lines first..=li
        let end = line.end.min(doc.els.len());
        for k in scan..end {
            let e = &doc.els[k];
            apply(e, &mut cur, &mut tbl);
            if let El::Code(Code::LRMargin { left: a, right: b }) = e {
                margins = (*a, *b);
            }
        }
        scan = scan.max(end);
        // the empty line behind the last [HRt] of the document is no paragraph yet
        let tail = line.term == LineEnd::Eof && first == li && doc.els[line.start.min(end)..end].iter().all(|e| !e.is_char());
        if let Some(b) = cur.filter(|b| !b.is_empty() && !tbl && line.term != LineEnd::Cell && !tail) {
            for (j, slot) in out.iter_mut().enumerate().take(li + 1).skip(first) {
                if l.line_col.get(j).is_none_or(|c| c.is_none()) {
                    *slot = Some(LineBorder { b, left: margins.0, right: margins.1 });
                }
            }
        }
        first = li + 1;
    }
    out
}

/// Room above and below the text for the lines of a border.
fn pad_v(b: Border) -> (i32, i32) {
    let g = geom(b, GAP_PARA);
    (g.room[2], g.room[3])
}

/// For every visual row: the room to leave above and below it for the
/// top and bottom of a paragraph border.  None: the document has none.
/// `vrow_pads` where the caller knows where the codes of `doc` stand
/// (`layout::code_index`): without a paragraph border among them the
/// text is not read.
pub fn vrow_pads_ix(doc: &Document, l: &Layout, ix: &[usize]) -> Option<Vec<(i32, i32)>> {
    if !doc.initial_codes.iter().chain(ix.iter().filter_map(|&k| doc.els.get(k))).any(|e| matches!(para_code(e), Some(Some(_)))) {
        return None;
    }
    vrow_pads(doc, l)
}

pub fn vrow_pads(doc: &Document, l: &Layout) -> Option<Vec<(i32, i32)>> {
    if !has_para(doc) {
        return None;
    }
    let lb = line_borders(doc, l);
    let mut out = vec![(0, 0); l.vrows.len()];
    for (v, vr) in l.vrows.iter().enumerate() {
        let VRow::Lines(ls) = vr else { continue };
        let [li] = ls[..] else { continue };
        let Some(x) = lb.get(li).copied().flatten() else { continue };
        if li == 0 || lb[li - 1] != Some(x) {
            out[v].0 = pad_v(x.b).0;
        }
        if lb.get(li + 1).copied().flatten() != Some(x) {
            out[v].1 = pad_v(x.b).1;
        }
    }
    Some(out)
}

/// For every page: the page border in effect (a code counts for the page
/// it is on).
pub fn page_borders(doc: &Document, l: &Layout) -> Vec<Option<Border>> {
    let n = l.pages.max(1) as usize;
    let mut cur = None;
    // (a page border in a `[Delay]`: from the page it waits for, as the
    // pages print it, pagex.rs; 6.2 puts one so for a page that begins
    // inside a table)
    let mut pending: Vec<(usize, Option<Border>)> = vec![];
    for e in &doc.initial_codes {
        if let Some(b) = page_code(e) {
            cur = b;
        }
        if let Some((k, b)) = delayed_page(e) {
            pending.push((k as usize, b));
        }
    }
    let take = |pending: &mut Vec<(usize, Option<Border>)>, cur: &mut Option<Border>, p: usize| {
        pending.retain(|&(t, b)| {
            if t <= p {
                *cur = b;
            }
            t > p
        });
    };
    take(&mut pending, &mut cur, 0);
    let mut out = vec![cur; n];
    let (mut scan, mut last) = (0usize, 0usize);
    for line in &l.lines {
        let p = (line.page.max(1) as usize - 1).min(n - 1);
        if p > last {
            // (pages without lines of their own keep what was in effect)
            for q in last + 1..p {
                take(&mut pending, &mut cur, q);
                out[q] = cur;
            }
            take(&mut pending, &mut cur, p);
            last = p;
        }
        let end = line.end.min(doc.els.len());
        for k in scan..end {
            if let Some(b) = page_code(&doc.els[k]) {
                cur = b;
            }
            if let Some((d, b)) = delayed_page(&doc.els[k]) {
                pending.push((p + d as usize, b));
            }
        }
        scan = scan.max(end);
        out[p] = cur;
    }
    for q in (last + 1).min(n)..n {
        take(&mut pending, &mut cur, q);
        out[q] = cur;
    }
    out
}

/// A `[Delay]` that holds a page border: how many pages it waits, and
/// the border.
fn delayed_page(e: &El) -> Option<(u32, Option<Border>)> {
    match e {
        El::Code(Code::Fmt(Fmt::Delay(n, els))) => els.iter().filter_map(page_code).last().map(|b| (*n, b)),
        _ => None,
    }
}

/// Page and paragraph borders as rules, their fills as gray areas behind
/// everything else on the page.
pub fn draw(doc: &Document, l: &Layout, pages: &mut [Page]) {
    let mut fills: Vec<Vec<crate::raster::Placed>> = vec![vec![]; pages.len()];
    let defs = &doc.line_defs;
    let mut boxed = |pages: &mut [Page], pi: usize, b: Border, x0: i32, y0: i32, x1: i32, y1: i32| {
        // (linefill.rs draws all of it: fill, shadow, each side, corners)
        let got = crate::linefill::deco_parts(defs, &b.deco(), 0, x0, y0, x1, y1);
        fills[pi].extend(got.back);
        pages[pi].images.extend(got.lines);
        pages[pi].rules.extend(got.rules);
    };
    // page borders
    if doc.initial_codes.iter().chain(doc.els.iter()).any(|e| matches!(page_code(e), Some(Some(_)))) {
        let margins = crate::fmtpage::margins_per_page(doc, l);
        for (pi, b) in page_borders(doc, l).into_iter().enumerate().take(pages.len()) {
            let Some(b) = b.filter(|b| !b.is_empty()) else { continue };
            let (ml, mr, mt, mb) = margins.get(pi).copied().unwrap_or((doc.init.left, doc.init.right, doc.init.top, doc.init.bottom));
            let (w, h) = (pages[pi].width, pages[pi].height);
            let mut d = geom(b, [GAP_PAGE; 4]).line;
            // spacing outside keeps that much free around the border: it
            // moves in towards the text (never onto it)
            if let Some(x) = b.deco {
                for k in 0..4 {
                    d[k] = (d[k] - x.outside[k]).max(crate::linefill::pen_width(&[], x.sides[k], 0) / 2 + 20);
                }
            }
            // (never off the paper)
            let edge = 60.min(w / 20);
            boxed(pages, pi, b, (ml - d[0]).max(edge), (mt - d[2]).max(edge), (w - mr + d[1]).min(w - edge), (h - mb + d[3]).min(h - edge));
        }
    }
    // paragraph borders: one box for the lines of a run on a page
    if has_para(doc) {
        let lb = line_borders(doc, l);
        let mut i = 0;
        while i < lb.len() {
            let Some(x) = lb[i] else {
                i += 1;
                continue;
            };
            let pg = l.lines[i].page;
            let mut j = i;
            while j + 1 < lb.len() && lb[j + 1] == Some(x) && l.lines[j + 1].page == pg {
                j += 1;
            }
            // (where the run begins and ends the layout left room for the
            // line; at a page break the line stands in the page margin)
            let pi = pg.max(1) as usize - 1;
            if pi < pages.len() {
                let d = geom(x.b, GAP_PARA).line;
                let (a, z) = (&l.lines[i], &l.lines[j]);
                let w = pages[pi].width;
                boxed(pages, pi, x.b, x.left - d[0], a.y - d[2], w - x.right + d[1], z.y + z.height + d[3]);
            }
            i = j + 1;
        }
    }
    // column borders: a line in every gutter, a box around the columns
    if has_col(doc) {
        for (bi, cb) in block_borders(doc, l).into_iter().enumerate() {
            let Some(cb) = cb.filter(|c| !c.b.is_empty()) else { continue };
            let x = &l.col_blocks[bi].x;
            // the lines of this region, page by page
            let mut spans: Vec<(u32, i32, i32)> = vec![];
            for (li, line) in l.lines.iter().enumerate() {
                if l.line_col.get(li).copied().flatten().is_none_or(|c| c.block != bi) {
                    continue;
                }
                match spans.last_mut() {
                    Some(s) if s.0 == line.page => {
                        s.1 = s.1.min(line.y);
                        s.2 = s.2.max(line.y + line.height);
                    }
                    _ => spans.push((line.page, line.y, line.y + line.height)),
                }
            }
            for (pg, top, bottom) in spans {
                let pi = pg.max(1) as usize - 1;
                if pi >= pages.len() || x.is_empty() {
                    continue;
                }
                let d = GAP_V + rule_half(cb.b.line);
                let (y0, y1) = (top - d, bottom + d);
                if cb.sides.outside() {
                    boxed(pages, pi, cb.b, x[0].0 - GAP_H - d + GAP_V, y0, x[x.len() - 1].1 + GAP_H + d - GAP_V, y1);
                }
                if cb.sides.between() {
                    for w in x.windows(2) {
                        // (a line of 5.1 as ever; colours and the other line styles through linefill.rs)
                        let pen = cb.b.deco.map(|d| d.sides.iter().copied().find(|p| !p.is_none()).unwrap_or(crate::linefill::Pen::OFF));
                        match pen.filter(|p| p.color.is_some() || p.style > 6) {
                            Some(p) => crate::linefill::draw_line(&mut pages[pi], defs, p, 0, (w[0].1 + w[1].0) / 2, y0, (w[0].1 + w[1].0) / 2, y1),
                            None => crate::page::vrule(&mut pages[pi], pen.map_or(cb.b.line, |p| p.to_line(defs)), (w[0].1 + w[1].0) / 2, y0, y1),
                        }
                    }
                }
            }
        }
    }
    for (p, f) in pages.iter_mut().zip(fills) {
        p.images.splice(0..0, f);
    }
}

// ======================================================== column borders

fn col_code(e: &El) -> Option<Option<ColBorder>> {
    match e {
        El::Code(Code::Fmt(Fmt::ColBorder(b))) => Some(*b),
        _ => None,
    }
}

fn has_col(doc: &Document) -> bool {
    doc.initial_codes.iter().chain(doc.els.iter()).any(|e| matches!(col_code(e), Some(Some(_))))
}

/// The column region position `pos` is in: from behind its `[Col On]` to
/// its `[Col Off]` (or the end of the text).
pub fn col_region(els: &[El], pos: usize) -> Option<(usize, usize)> {
    let pos = pos.min(els.len());
    let on = els[..pos].iter().rposition(|e| matches!(e, El::Code(Code::ColOn | Code::ColOff)))?;
    if !matches!(els[on], El::Code(Code::ColOn)) {
        return None;
    }
    let off = (pos..els.len()).find(|&k| matches!(els[k], El::Code(Code::ColOff))).unwrap_or(els.len());
    Some((on + 1, off))
}

/// The column border of the column region that holds position `pos` (a
/// position behind its `[Col On]`): the last `[Col Border]` code in the
/// region or in front of it.
pub fn col_border_at(doc: &Document, els: &[El], pos: usize) -> Option<ColBorder> {
    let end = col_region(els, pos).map_or(pos.min(els.len()), |r| r.1);
    doc.initial_codes.iter().chain(els[..end].iter()).filter_map(col_code).last().flatten()
}

/// For every column region of the layout: its border.
pub fn block_borders(doc: &Document, l: &Layout) -> Vec<Option<ColBorder>> {
    let mut out = vec![None; l.col_blocks.len()];
    let mut seen = vec![false; out.len()];
    for (li, lc) in l.line_col.iter().enumerate() {
        if let Some(c) = lc.filter(|c| c.block < out.len() && !seen[c.block]) {
            seen[c.block] = true;
            // (the first line begins in front of its [Col On]: its end is in the region)
            out[c.block] = col_border_at(doc, &doc.els, l.lines[li].end);
        }
    }
    out
}

/// Graphics, Borders, Columns: the border (None = off) of the text
/// columns the cursor is in and of the ones turned on after them; outside
/// columns, of the ones turned on from here.
pub fn set_col(e: &mut Editor, b: Option<ColBorder>) {
    set_col_at(e, b, false)
}

/// `set_col`; `here`: outside columns, at the cursor (the border made in
/// the Columns box, which puts the column definition there); a code
/// right in front of it is replaced.
pub fn set_col_at(e: &mut Editor, b: Option<ColBorder>, here: bool) {
    let b = b.filter(|b| !b.b.is_empty());
    e.snapshot();
    let at = match col_region(&e.doc.els, e.cursor) {
        Some((a, z)) => {
            remove_codes(e, a, z, |x| col_code(x).is_some());
            a
        }
        None if here => {
            if e.cursor > 0 && e.doc.els.get(e.cursor - 1).and_then(col_code).is_some() {
                e.doc.els.remove(e.cursor - 1);
                e.cursor -= 1;
            }
            e.cursor
        }
        None => {
            // (at the start of the paragraph, as 6.2 puts it, never inside
            // a word; one there already is replaced)
            let a = para_start(&e.doc.els, e.cursor);
            let z = para_end(&e.doc.els, e.cursor);
            remove_codes(e, a, z, |x| col_code(x).is_some());
            a
        }
    };
    let at = at.max(note_start(e));
    let before = e.doc.initial_codes.iter().chain(e.doc.els[..at.min(e.doc.els.len())].iter()).filter_map(col_code).last().flatten();
    if b != before {
        insert_at(e, at, Fmt::ColBorder(b));
    }
    e.block_anchor = None;
    e.dirty();
}

/// `w:sep` of a Word section: a line between its columns.
pub fn word_sep(b: Option<ColBorder>) -> &'static str {
    if b.is_some_and(|b| b.sides.between() && b.b.line != LineStyle::None) { " w:sep=\"1\"" } else { "" }
}

struct ColBorderForm {
    form: Box<Form>,
    st: Rc<RefCell<ColBorder>>,
    off: Rc<Cell<bool>>,
    /// opened from the columns screen: F7 goes back there
    nested: bool,
}

/// The Column Border box: 1 the line style, 2 the fill, 3 off, 4 where
/// the lines go.  F7 or Enter puts the border in.
pub fn col_form(wp: &Wp) -> Box<dyn Screen> {
    col_form_in(wp, false)
}

/// The Column Border box; `nested`: on top of the columns screen.
pub fn col_form_in(wp: &Wp, nested: bool) -> Box<dyn Screen> {
    // (the 6.2 interface: the box of 6.2, border62.rs; F7 there goes back
    // to the box it came from)
    if crate::dlg::on() {
        return if nested { crate::border62::col_box_in_columns(wp) } else { crate::border62::col_box(wp) };
    }
    let e = wp.ed_ref();
    let st = Rc::new(RefCell::new(col_border_at(&e.doc, &e.doc.els, e.cursor).unwrap_or_default()));
    let off = Rc::new(Cell::new(false));
    let (s1, s2, s3, s4, s5, s6, o) = (st.clone(), st.clone(), st.clone(), st.clone(), st.clone(), st.clone(), off.clone());
    let items = vec![
        Item {
            key: '1',
            labels: vec!["Border ~Style"],
            value: Rc::new(move |_| vec![s1.borrow().b.line.name().to_string()]),
            edit: Edit::Choice(LineStyle::ALL.iter().map(|l| l.name()).collect(), Rc::new(move |_, k| s2.borrow_mut().b.line = LineStyle::from_index(k).unwrap_or_default())),
        },
        Item {
            key: '2',
            labels: vec!["~Fill (percent of black)"],
            value: Rc::new(move |_| vec![if s3.borrow().b.fill == 0 { "None".to_string() } else { format!("{}%", s3.borrow().b.fill) }]),
            edit: Edit::Fields(Rc::new(move |_, v| {
                let t = v.first().map(|s| s.trim().trim_end_matches('%').trim().to_ascii_lowercase()).unwrap_or_default();
                if let Some(n) = if t == "none" || t.is_empty() { Some(0) } else { t.parse::<u32>().ok() } {
                    s4.borrow_mut().b.fill = n.min(100) as u8;
                }
            })),
        },
        Item {
            key: '3',
            labels: vec!["Border ~Off"],
            value: Rc::new(|_| vec![]),
            edit: Edit::Action(Rc::new(move |wp| {
                o.set(true);
                set_col(wp.ed(), None);
                wp.after_edit();
            })),
        },
        Item {
            key: '4',
            labels: vec!["~Lines"],
            value: Rc::new(move |_| vec![COL_SIDES[s5.borrow().sides as usize].replace('~', "")]),
            edit: Edit::Choice(COL_SIDES.to_vec(), Rc::new(move |_, k| s6.borrow_mut().sides = ColSides::ALL[k.min(2)])),
        },
    ];
    let mut form = Form::new("Column Border", items);
    // (5.1 has no such screen: a key that is no choice changes nothing)
    form.strays_kept = true;
    Box::new(ColBorderForm { form, st, off, nested })
}

impl ColBorderForm {
    /// The box closed (`out`) other than by Cancel: the border in.
    fn after(&mut self, wp: &mut Wp, out: Outcome, cancel: bool) -> Outcome {
        if matches!(out, Outcome::Close | Outcome::CloseAll) && !cancel && !self.form.cancelled() && !self.off.get() {
            let b = *self.st.borrow();
            set_col(wp.ed(), Some(b));
            wp.after_edit();
        }
        if self.nested && matches!(out, Outcome::CloseAll) {
            return Outcome::Close;
        }
        out
    }
}

const COL_SIDES: [&str; 3] = ["~Between Columns", "~Outside", "Outside ~and Between"];

impl Screen for ColBorderForm {
    fn kind(&self) -> crate::ui::ScreenKind {
        self.form.kind()
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.form.input(wp, i);
        let cancel = matches!(i, Input::Func(Func::Cancel | Func::Esc));
        self.after(wp, out, cancel)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        let out = self.form.mouse_select(wp, n, double);
        self.after(wp, out, false)
    }
    fn draw(&self, wp: &Wp, g: &mut crate::grid::Grid) {
        self.form.draw(wp, g)
    }
}

// ================================================================== Word

/// The four sides of a border as Word has them (top, left, bottom,
/// right): our side, and the room between text and line in points.
fn word_sides(b: Border, gap: [i32; 4]) -> [(&'static str, usize, u32); 4] {
    let d = b.deco();
    let pt = |k: usize| ((gap[k] + d.inside[k]) as u32 * 72 + 600) / 1200;
    [("top", 2, pt(2)), ("left", 0, pt(0)), ("bottom", 3, pt(3)), ("right", 1, pt(1))]
}

/// `w:pBdr` and `w:shd` for a paragraph in this border: each side its
/// own line and colour, `w:shadow` for a shadow, Word's patterns for a
/// patterned fill.  (Round corners and gradients Word's paragraphs do
/// not have: the file keeps them in the program's own part, Word shows
/// square corners and the colour halfway.)
pub fn ppr_xml(b: Option<Border>) -> String {
    let Some(b) = b.filter(|b| !b.is_empty()) else { return String::new() };
    let d = b.deco();
    let mut s = String::new();
    if d.sides.iter().any(|p| !p.is_none()) {
        s.push_str("<w:pBdr>");
        let shadow = d.shadow.dir != 0 && d.shadow.width > 0;
        // (4 pt beside the text, 2 pt above and below: GAP_H, GAP_V)
        for (side, k, space) in word_sides(b, GAP_PARA) {
            s.push_str(&crate::linefill::docx_side(side, &[], d.sides[k], space, shadow));
        }
        s.push_str("</w:pBdr>");
    }
    s.push_str(&crate::linefill::docx_shd(d.fill));
    s
}

/// `w:pgBorders` for the section properties.  Word has one page border
/// for a section: the document's first one is written, for all pages or,
/// when it starts behind a hard page break, for all but the first.  (A
/// fill of the page and a later `[Page Border:Off]` are not in the XML.)
pub fn pg_borders_xml(doc: &Document) -> String {
    let mut hpg = false;
    for e in doc.initial_codes.iter().chain(doc.els.iter()) {
        match e {
            El::Code(Code::HPg) => hpg = true,
            El::Code(Code::Fmt(Fmt::PageBorder(Some(b)))) if b.deco().sides.iter().any(|p| !p.is_none()) => {
                let d = b.deco();
                let shadow = d.shadow.dir != 0 && d.shadow.width > 0;
                let sides: String = word_sides(*b, [GAP_PAGE; 4]).iter().map(|(s, k, space)| crate::linefill::docx_side(s, &[], d.sides[*k], (*space).min(31), shadow)).collect();
                let display = if hpg { " w:display=\"notFirstPage\"" } else { "" };
                return format!("<w:pgBorders w:offsetFrom=\"text\"{display}>{sides}</w:pgBorders>");
            }
            _ => {}
        }
    }
    String::new()
}

/// A Word border with every side as it is (top, left, bottom, right:
/// its own line and colour, or none), any fill, and a shadow.
pub(crate) fn from_word_pens(sides: [Option<crate::linefill::Pen>; 4], fill: crate::linefill::Fill, shadow: bool) -> Option<Border> {
    use crate::linefill::{Deco, Pen, Shadow};
    let p = |k: usize| sides[k].unwrap_or(Pen::OFF);
    let d = Deco { sides: [p(1), p(3), p(0), p(2)], fill, shadow: if shadow { Shadow { dir: 1, width: 60, color: None } } else { Shadow::default() }, ..Deco::plain(0, 0) };
    Some(Border::from_deco(d)).filter(|b| !b.is_empty())
}

fn side_index(name: &[u8]) -> Option<usize> {
    [&b"top"[..], b"left", b"bottom", b"right"].iter().position(|s| *s == name)
}

/// Reading Word paragraphs: `w:pBdr` / `w:shd` of each paragraph become
/// `[Para Border]` codes where the border changes.
#[derive(Default)]
pub struct WordPara {
    cur: Option<Border>,
    sides: [Option<crate::linefill::Pen>; 4],
    fill: crate::linefill::Fill,
    shadow: bool,
    /// inside `w:pBdr`
    pub in_bdr: bool,
    /// inside the `w:rPr` of the paragraph mark (its `w:shd` is not ours)
    pub in_mark: bool,
    done: bool,
}

impl WordPara {
    /// A new paragraph begins.
    pub fn start(&mut self) {
        *self = WordPara { cur: self.cur, ..Default::default() };
    }
    /// One side with its colour; `shadow`: the side has `w:shadow`.
    pub fn side_pen(&mut self, name: &[u8], pen: crate::linefill::Pen, shadow: bool) {
        if let Some(k) = side_index(name) {
            self.sides[k] = Some(pen);
            self.shadow |= shadow && !pen.is_none();
        }
    }
    /// The fill of `w:shd` (colours and patterns too).
    pub fn shade_fill(&mut self, f: crate::linefill::Fill) {
        self.fill = f;
    }
    /// The paragraph's properties are read (or it has none and ends).
    pub fn close(&mut self, d: &mut Document) {
        if std::mem::replace(&mut self.done, true) {
            return;
        }
        let b = from_word_pens(self.sides, self.fill, self.shadow);
        if b != self.cur {
            self.cur = b;
            d.els.push(El::Code(Code::Fmt(Fmt::ParaBorder(b))));
        }
    }
}

fn xml_attr(tag: &str, name: &str) -> Option<String> {
    let pat = format!("{name}=\"");
    let a = tag.find(&pat)? + pat.len();
    Some(tag[a..a + tag[a..].find('"')?].to_string())
}

/// Reading a Word document: `w:pgBorders` of its section becomes a
/// `[Page Border]` code at the start (or behind the first hard page
/// break for "not on the first page").
pub fn page_from_word(d: &mut Document, docxml: &str) {
    let Some(a) = docxml.find("<w:pgBorders") else { return };
    let Some(len) = docxml[a..].find("</w:pgBorders>") else { return };
    let x = &docxml[a..a + len];
    let head = &x[..x.find('>').unwrap_or(x.len())];
    let mut sides = [None; 4];
    let mut shadow = false;
    for (k, s) in ["top", "left", "bottom", "right"].iter().enumerate() {
        if let Some(p) = x.find(&format!("<w:{s} ")) {
            let t = &x[p..p + x[p..].find('>').unwrap_or(x.len() - p)];
            let sz = xml_attr(t, "w:sz").and_then(|v| v.parse().ok()).unwrap_or(4);
            sides[k] = Some(crate::linefill::docx_pen(&xml_attr(t, "w:val").unwrap_or_default(), sz, &xml_attr(t, "w:color").unwrap_or_default()));
            shadow |= xml_attr(t, "w:shadow").is_some_and(|v| v != "0" && v != "false");
        }
    }
    let Some(b) = from_word_pens(sides, Default::default(), shadow) else { return };
    let code = |b| El::Code(Code::Fmt(Fmt::PageBorder(b)));
    let hpg = d.els.iter().position(|e| matches!(e, El::Code(Code::HPg)));
    match (xml_attr(head, "w:display").as_deref(), hpg) {
        (Some("notFirstPage"), Some(k)) => d.els.insert(k + 1, code(Some(b))),
        (Some("firstPage"), k) => {
            if let Some(k) = k {
                d.els.insert(k + 1, code(None));
            }
            d.els.insert(0, code(Some(b)));
        }
        _ => d.els.insert(0, code(Some(b))),
    }
}

// =============================================================== editing

fn para_break(e: &El) -> bool {
    matches!(e, El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblDef { .. } | Code::TblOff))
}

/// First element of the paragraph that holds position `i`.
fn para_start(els: &[El], i: usize) -> usize {
    let mut k = i.min(els.len());
    while k > 0 && !para_break(&els[k - 1]) {
        k -= 1;
    }
    k
}

/// The `[HRt]` (or other break) that ends the paragraph holding position
/// `i`, or the end of the document.
fn para_end(els: &[El], i: usize) -> usize {
    (i.min(els.len())..els.len()).find(|&k| para_break(&els[k])).unwrap_or(els.len())
}

/// Remove the codes `is` finds in `a..b`; returns the new end.
fn remove_codes(e: &mut Editor, a: usize, mut b: usize, is: fn(&El) -> bool) -> usize {
    let mut k = a;
    while k < b.min(e.doc.els.len()) {
        if is(&e.doc.els[k]) {
            e.doc.els.remove(k);
            b -= 1;
            if e.cursor > k {
                e.cursor -= 1;
            }
        } else {
            k += 1;
        }
    }
    b
}

/// In the text of a footnote or endnote: where a page or column border
/// code may go at the earliest, behind the note's number (`[Note Num]`
/// and the codes that end its look), as 2.0.9 put them; never behind the
/// cursor.  0 elsewhere.  (A paragraph border goes to the start of the
/// note, in front of the number, as in 2.0.9.)
fn note_start(e: &Editor) -> usize {
    if e.doc.note_label.is_empty() {
        return 0;
    }
    let els = &e.doc.els;
    let Some(k) = els.iter().position(crate::notes::is_num) else { return 0 };
    let mut at = k + 1;
    while matches!(els.get(at), Some(El::Code(Code::AttrOff(_)))) {
        at += 1;
    }
    at.min(e.cursor)
}

/// A border as it goes into a code: it names a style of the document
/// only while it looks like it.
fn settle_code(e: &Editor, c: &mut Fmt) {
    let settle = |b: &mut Border, doc: &crate::doc::Document| {
        if let Some(d) = b.deco {
            *b = Border::from_deco(crate::linefill::settled(doc, *d));
        }
    };
    match c {
        Fmt::ParaBorder(Some(b)) | Fmt::PageBorder(Some(b)) => settle(b, &e.doc),
        Fmt::ColBorder(Some(cb)) => settle(&mut cb.b, &e.doc),
        _ => {}
    }
}

fn insert_at(e: &mut Editor, at: usize, mut c: Fmt) {
    settle_code(e, &mut c);
    let at = at.min(e.doc.els.len());
    e.doc.els.insert(at, El::Code(Code::Fmt(c)));
    if e.cursor >= at {
        e.cursor += 1;
    }
}

/// Graphics, Borders, Paragraph: the border (None = off) for the
/// paragraph of the cursor and the ones after it; with Block on, for the
/// paragraphs of the block only.  The code goes to the start of the
/// paragraph.
pub fn set_para(e: &mut Editor, b: Option<Border>) {
    let block = e.block_range().filter(|(s, t)| t > s);
    let (a, z) = block.map_or((e.cursor, e.cursor), |(s, t)| (s, t - 1));
    let start = para_start(&e.doc.els, a);
    let end = para_end(&e.doc.els, z);
    let state = |e: &Editor, at: usize| {
        let mut cur = None;
        scan_para(&mut cur, &e.doc.initial_codes);
        scan_para(&mut cur, &e.doc.els[..at]);
        cur
    };
    let (before, after) = (state(e, start), state(e, end));
    e.snapshot();
    let end = remove_codes(e, start, end, |x| para_code(x).is_some());
    // behind a block the text keeps what it had
    if block.is_some() && end < e.doc.els.len() && after != b && e.doc.els.get(end + 1).and_then(para_code).is_none() {
        insert_at(e, end + 1, Fmt::ParaBorder(after));
    }
    if b != before {
        insert_at(e, start, Fmt::ParaBorder(b));
    }
    // (a code further on that now says what is in force already, as an
    // Off behind Off, goes: it would do nothing)
    let from = para_end(&e.doc.els, e.cursor.min(e.doc.els.len()));
    loop {
        let Some(k) = (from..e.doc.els.len()).find(|&k| para_code(&e.doc.els[k]).is_some()) else { break };
        let now = state(e, k);
        if para_code(&e.doc.els[k]) != Some(now) {
            break;
        }
        e.doc.els.remove(k);
        if e.cursor > k {
            e.cursor -= 1;
        }
    }
    e.block_anchor = None;
    e.dirty();
}

/// Graphics, Borders, Page: the border (None = off) from the page of the
/// cursor on; with Block on, for the pages of the block only.
pub fn set_page(e: &mut Editor, b: Option<Border>) {
    e.ensure_layout();
    let block = e.block_range().filter(|(s, t)| t > s);
    let (a, z) = block.map_or((e.cursor, e.cursor), |(s, t)| (s, t - 1));
    let page_of = |e: &Editor, i: usize| e.layout.lines.get(e.layout.line_of(i)).map_or(1, |l| l.page);
    let (p0, p1) = (page_of(e, a), page_of(e, z));
    // the elements of these pages, and the border behind them
    let on = |l: &&crate::layout::Line| l.page >= p0 && l.page <= p1;
    let from = e.layout.lines.iter().find(on).map_or(a, |l| l.start);
    let to = e.layout.lines.iter().rev().find(on).map_or(z, |l| l.end).min(e.doc.els.len());
    let states = page_borders(&e.doc, &e.layout);
    let before = if p0 > 1 { states.get(p0 as usize - 2).copied().flatten() } else { e.doc.initial_codes.iter().filter_map(page_code).last().flatten() };
    let after = states.get(p1 as usize - 1).copied().flatten();
    let more = to < e.doc.els.len();
    // A page that begins inside a table (measured on the real 6.2: it
    // puts `[Delay]` with the border at the top of the page the table
    // begins on, and the border shows from the page of the cursor on):
    // the same here, never a code among the table's.
    let top_of = |e: &Editor, p: u32| e.layout.lines.iter().find(|l| l.page == p).map_or(0, |l| l.start);
    let mut wait = None;
    if block.is_none() && crate::tables::table_at(&e.doc.els, from).is_some() {
        let mut top = from;
        let mut pg = p0;
        while let Some(t) = crate::tables::table_at(&e.doc.els, top) {
            let q = page_of(e, t.def);
            if q >= pg {
                break;
            }
            pg = q;
            top = top_of(e, q);
        }
        if pg < p0 && crate::tables::table_at(&e.doc.els, top).is_none() {
            wait = Some((top, p0 - pg));
        }
    }
    e.snapshot();
    // (a page border waiting in a `[Delay]` for one of these pages: out
    // of it, wherever the pages begin; the Delay's other codes stay)
    let (from, to, a) = {
        let gone = strip_delayed(e, p0, p1);
        let before_k = |k: usize| gone.iter().filter(|g| **g < k).count();
        (from - before_k(from), to - before_k(to), a - before_k(a))
    };
    // (a block whose start moves when codes in front of it go)
    let a = a - e.doc.els[from.min(a)..a.min(e.doc.els.len())].iter().filter(|x| page_code(x).is_some()).count();
    let to = remove_codes(e, from, to, |x| page_code(x).is_some());
    if let Some((_, n)) = wait {
        e.dirty();
        e.ensure_layout();
        let top = (p0 > n).then(|| top_of(e, p0 - n)).unwrap_or(0);
        let before = page_borders(&e.doc, &e.layout).get(p0 as usize - 2).copied().flatten();
        if b != before {
            let mut code = Fmt::PageBorder(b);
            settle_code(e, &mut code);
            // (into a Delay for that page that is there already, else a
            // new one at the top of the page the table begins on)
            let end = e.layout.lines.iter().rev().find(|l| l.page == p0 - n).map_or(top, |l| l.end).min(e.doc.els.len());
            let held = (top..end).find(|&k| matches!(&e.doc.els[k], El::Code(Code::Fmt(Fmt::Delay(d, _))) if *d == n));
            match held {
                Some(k) => {
                    if let El::Code(Code::Fmt(Fmt::Delay(_, els))) = &mut e.doc.els[k] {
                        els.push(El::Code(Code::Fmt(code)));
                    }
                }
                None => {
                    e.doc.els.insert(top, El::Code(Code::Fmt(Fmt::Delay(n, vec![El::Code(Code::Fmt(code))]))));
                    if e.cursor >= top {
                        e.cursor += 1;
                    }
                }
            }
        }
        e.block_anchor = None;
        e.dirty();
        return;
    }
    if block.is_some() && more && after != b {
        insert_at(e, to, Fmt::PageBorder(after));
    }
    // (at the top of the page, as 6.2 puts it, never inside a word)
    if b != before {
        let at = if block.is_some() { a.min(to) } else { from.min(e.cursor) };
        insert_at(e, at.max(note_start(e)), Fmt::PageBorder(b));
    }
    e.block_anchor = None;
    e.dirty();
}

/// What an RTF or OpenDocument file loses of the document (they have no
/// Delay Codes: a page border waiting in a `[Delay]`, and any other code
/// held there): for the save line.  Empty for other formats.
pub fn format_losses(p: &std::path::Path, doc: &crate::doc::Document) -> Vec<&'static str> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if !matches!(ext.as_str(), "rtf" | "odt" | "ott" | "fodt") {
        return vec![];
    }
    let held = |f: fn(&El) -> bool| crate::linefill::any_code(doc, &|c| matches!(c, Code::Fmt(Fmt::Delay(_, els)) if els.iter().any(f)));
    let mut v = vec![];
    if held(|x| page_code(x).is_some()) {
        v.push("page border in [Delay]");
    }
    if held(|x| page_code(x).is_none()) {
        v.push("other codes in [Delay]");
    }
    if crate::linefill::any_code(doc, &|c| matches!(c, Code::Fmt(Fmt::NumForm { .. }))) {
        v.push("number forms (lining, old style, proportional and tabular figures)");
    }
    // headers that change, and what single pages ask for: these files have
    // one set for the whole text
    let heads: Vec<(u8, Occurrence)> = doc.els.iter().filter_map(|e| if let El::Code(Code::HeadFoot { which, occ, .. }) = e { (*which < 4).then_some((*which, *occ)) } else { None }).collect();
    let on = |o: Occurrence| o != Occurrence::Discontinue;
    let side = |o: Occurrence| o == Occurrence::Even;
    if heads.iter().enumerate().any(|(k, h)| heads[..k].iter().any(|p| p.0 == h.0 && on(p.1) && (!on(h.1) || side(p.1) == side(h.1)))) {
        v.push("headers and footers that change in the text (the first ones are written)");
    }
    // (A and B of a kind, one of them on every page or both on the same)
    if heads.iter().enumerate().any(|(k, h)| on(h.1) && heads[..k].iter().any(|p| p.0 ^ 1 == h.0 && on(p.1) && (p.1 == h.1 || p.1 == Occurrence::Every || h.1 == Occurrence::Every))) {
        v.push("a second header or footer on the same page");
    }
    let top = doc.els.iter().take_while(|e| matches!(e, El::Code(c) if !matches!(c, Code::HRt | Code::HPg | Code::Tab))).count();
    let numbers = |c: &Code| matches!(c, Code::PageNumber(_) | Code::Fmt(Fmt::PgNumRoman(_) | Fmt::PgNum { which: 0, op: crate::fmt::NumOp::Set(_) | crate::fmt::NumOp::Method(_) }));
    if doc.els[top..].iter().filter_map(|e| e.code()).any(numbers) {
        v.push("page numbers set in the text");
    }
    if ext != "rtf" && crate::fmtdocx::start_numbering(doc).0.is_some_and(|n| n != 1) {
        v.push("the first page number");
    }
    if doc.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::Force { .. })))) {
        v.push("Force Odd/Even");
    }
    if doc.els.iter().any(|e| matches!(e, El::Code(Code::Suppress(_)))) {
        v.push("Suppress");
    }
    let pages = |c: &Code| matches!(c, Code::Fmt(Fmt::CenterPages(true)));
    if doc.els.iter().any(|e| matches!(e, El::Code(Code::CenterPage))) || doc.els[if ext == "rtf" { top } else { 0 }..].iter().chain(doc.initial_codes.iter().filter(|_| ext != "rtf")).filter_map(|e| e.code()).any(pages) {
        v.push("Center Page");
    }
    if doc.opts.merge_kind != 0 {
        v.push("the merge file kind");
    }
    v
}

/// Take the page border out of every `[Delay]` that puts one on a page
/// of `p0..=p1` (the page of the Delay and the pages it waits); a Delay
/// that held nothing else goes.  Returns where the Delays that went
/// were (indices before any went).
fn strip_delayed(e: &mut Editor, p0: u32, p1: u32) -> Vec<usize> {
    e.ensure_layout();
    let page_of = |e: &Editor, i: usize| e.layout.lines.get(e.layout.line_of(i)).map_or(1, |l| l.page);
    let mut hits = vec![];
    for k in 0..e.doc.els.len() {
        if let Some((n, _)) = delayed_page(&e.doc.els[k]) {
            let t = page_of(e, k) + n;
            if t >= p0 && t <= p1 {
                hits.push(k);
            }
        }
    }
    let mut gone = vec![];
    for &k in hits.iter().rev() {
        let empty = match &mut e.doc.els[k] {
            El::Code(Code::Fmt(Fmt::Delay(_, els))) => {
                els.retain(|x| page_code(x).is_none());
                els.is_empty()
            }
            _ => false,
        };
        if empty {
            e.doc.els.remove(k);
            if e.cursor > k {
                e.cursor -= 1;
            }
            gone.push(k);
        }
    }
    if !hits.is_empty() {
        e.dirty();
    }
    gone
}

// ================================================================= menus

/// The Paragraph Border / Page Border box: 1 the line style, 2 the fill,
/// 3 off.  F7 or Enter puts the border in; Cancel leaves all as it was.
struct BorderForm {
    form: Box<Form>,
    st: Rc<RefCell<Border>>,
    off: Rc<Cell<bool>>,
    page: bool,
}

fn apply(wp: &mut Wp, page: bool, b: Option<Border>) {
    let b = b.filter(|b| !b.is_empty());
    if page { set_page(wp.ed(), b) } else { set_para(wp.ed(), b) }
    wp.after_edit();
}

/// The border in effect where the cursor is.
fn current(wp: &Wp, page: bool) -> Option<Border> {
    let e = wp.ed_ref();
    if page {
        let pg = e.layout.lines.get(e.layout.line_of(e.cursor)).map_or(1, |l| l.page);
        page_borders(&e.doc, &e.layout).get(pg as usize - 1).copied().flatten()
    } else {
        let mut cur = None;
        scan_para(&mut cur, &e.doc.initial_codes);
        scan_para(&mut cur, &e.doc.els[..para_end(&e.doc.els, e.cursor)]);
        cur
    }
}

/// The border (paragraph or page) in force where the cursor is (the
/// boxes of the 6.2 interface, border62.rs).
pub(crate) fn current_at(wp: &Wp, page: bool) -> Option<Border> {
    current(wp, page)
}

pub fn form(wp: &Wp, page: bool) -> Box<dyn Screen> {
    // (the 6.2 interface: the boxes of 6.2, border62.rs)
    if crate::dlg::on() {
        return crate::border62::border_box(wp, if page { crate::border62::Kind::Page } else { crate::border62::Kind::Para });
    }
    use crate::linefill::{Deco, Fill, FillKind};
    let st = Rc::new(RefCell::new(current(wp, page).unwrap_or_default()));
    let off = Rc::new(Cell::new(false));
    let s = || st.clone();
    let (s1, s2, s3, s4, s5, s6, s7, s8, o) = (s(), s(), s(), s(), s(), s(), s(), s(), off.clone());
    let box62 = crate::dlg::on();
    let mut items = vec![Item {
        key: '1',
        labels: vec!["Border ~Style"],
        value: Rc::new(move |wp| vec![crate::linefill::border_style_name(&wp.ed_ref().doc, &s1.borrow().deco()).unwrap_or("(customized)".into())]),
        // the border styles: lines, corners and shadow of the one chosen;
        // the fill and the spacing stay
        // (… and the border styles of the document, taken whole)
        edit: Edit::Sub(Rc::new(move |wp| {
            let s = s2.clone();
            let doc = &wp.ed_ref().doc;
            let all = crate::linefill::border_styles(doc);
            let cur = crate::linefill::border_style_name(doc, &s.borrow().deco()).and_then(|n| all.iter().position(|p| p.0 == n)).unwrap_or(1);
            crate::linefill::list_screen("Border Styles", all.into_iter().map(|p| p.0).collect(), cur, Rc::new(move |wp, k| {
                let old = s.borrow().deco();
                *s.borrow_mut() = Border::from_deco(crate::linefill::with_border_style(&wp.ed_ref().doc, old, k));
            }))
        })),
    }];
    if !box62 {
        // the quick way to a gray fill
        items.push(Item {
            key: '2',
            labels: vec!["~Fill (percent of black)"],
            value: Rc::new(move |_| {
                let f = s3.borrow().deco().fill;
                vec![if f.is_none() { "None".to_string() } else if f.kind == FillKind::Shade && f.fg.is_none() && f.bg.is_none() { format!("{}%", f.pct) } else { crate::linefill::fill_name(f) }]
            }),
            edit: Edit::Fields(Rc::new(move |_, v| {
                let t = v.first().map(|s| s.trim().trim_end_matches('%').trim().to_ascii_lowercase()).unwrap_or_default();
                if let Some(n) = if t == "none" || t.is_empty() { Some(0) } else { t.parse::<u32>().ok() } {
                    let d = s4.borrow().deco();
                    *s4.borrow_mut() = Border::from_deco(Deco { fill: Fill::gray(n.min(100) as u8), ..d });
                }
            })),
        });
    }
    items.push(Item {
        key: '3',
        labels: vec!["Border ~Off"],
        value: Rc::new(|_| vec![]),
        edit: Edit::Action(Rc::new(move |wp| {
            o.set(true);
            apply(wp, page, None);
        })),
    });
    // shades in colour, patterns and gradients
    items.push(Item {
        key: 'L',
        labels: vec!["Fi~ll Style"],
        value: Rc::new(move |_| vec![crate::linefill::fill_name(s5.borrow().deco().fill)]),
        edit: Edit::Sub(Rc::new(move |wp| {
            let s = s6.clone();
            let cur = s.borrow().deco().fill;
            crate::linefill::fill_screen(wp, "Fill Style", cur, Rc::new(move |_, f| {
                let d = s.borrow().deco();
                *s.borrow_mut() = Border::from_deco(Deco { fill: f, ..d });
            }))
        })),
    });
    // each side its own line, spacing, corners, shadow
    items.push(Item {
        key: 'C',
        labels: vec!["~Customize"],
        value: Rc::new(move |_| vec![if s7.borrow().deco.is_some() { s7.borrow().text() } else { String::new() }]),
        edit: Edit::Sub(Rc::new(move |wp| {
            let s = s8.clone();
            let cur = s.borrow().deco();
            crate::linefill::deco_screen(wp, "Customize Border", cur, Rc::new(move |_, d| *s.borrow_mut() = Border::from_deco(d)))
        })),
    });
    if box62 {
        // as 6.x numbers them: 1 Border Style, 2 Fill Style, 3 Customize; Off
        items = crate::menus::rekey(items, &[('1', '1'), ('L', '2'), ('C', '3'), ('3', 'O')]);
    }
    let mut form = Form::new(if page { "Page Border" } else { "Paragraph Border" }, items);
    // (5.1 has no such screen: a key that is no choice changes nothing)
    form.strays_kept = true;
    Box::new(BorderForm { form, st, off, page })
}

impl Screen for BorderForm {
    fn kind(&self) -> crate::ui::ScreenKind {
        self.form.kind()
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.form.input(wp, i);
        let cancel = matches!(i, Input::Func(Func::Cancel | Func::Esc));
        self.after(wp, out, cancel)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        let out = self.form.mouse_select(wp, n, double);
        self.after(wp, out, false)
    }
    fn draw(&self, wp: &Wp, g: &mut crate::grid::Grid) {
        self.form.draw(wp, g)
    }
}

impl BorderForm {
    /// The box closed (`out`) other than by Cancel: the border in.
    fn after(&mut self, wp: &mut Wp, out: Outcome, cancel: bool) -> Outcome {
        if matches!(out, Outcome::Close | Outcome::CloseAll) && !cancel && !self.form.cancelled() && !self.off.get() {
            let b = *self.st.borrow();
            apply(wp, self.page, Some(b));
        }
        out
    }
}

/// Alt-F9, Borders: `1 Paragraph; 2 Page; 3 Columns`.
pub fn menu() -> Box<dyn Screen> {
    MenuLine::new(&["~Paragraph", "P~age", "~Columns"], |wp, k| Some(if k == 2 { col_form(wp) } else { form(wp, k == 1) })).prefix("Borders: ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{MonoMetrics, layout};

    fn code(b: Option<Border>) -> El {
        El::Code(Code::Fmt(Fmt::ParaBorder(b)))
    }
    fn pcode(b: Option<Border>) -> El {
        El::Code(Code::Fmt(Fmt::PageBorder(b)))
    }
    fn bd(line: LineStyle, fill: u8) -> Option<Border> {
        Some(Border { line, fill, deco: None })
    }
    /// Letter paper, 1" margins, left justified, 54 lines of 12 pt on a page.
    fn doc(text: &str) -> Document {
        let mut d = Document::from_text(text);
        d.init.page_width = 10200;
        d.init.page_height = 13200;
        d.init.justify = Justify::Left;
        d
    }
    fn pages(d: &Document) -> Vec<Page> {
        let l = layout(d, &MonoMetrics);
        crate::page::build_pages(d, &l, &MonoMetrics)
    }
    /// The box the rules of a page make: (left, top, right, bottom).
    fn bbox(p: &Page) -> (i32, i32, i32, i32) {
        let f = |g: fn(&(i32, i32, i32, i32)) -> i32| p.rules.iter().map(g);
        (f(|r| r.0).min().unwrap(), f(|r| r.1).min().unwrap(), f(|r| r.0 + r.2).max().unwrap(), f(|r| r.1 + r.3).max().unwrap())
    }
    fn shown(d: &Document) -> Vec<String> {
        d.els.iter().filter_map(|e| e.code().filter(|c| matches!(c, Code::Fmt(_))).map(crate::reveal::code_text)).collect()
    }

    #[test]
    fn one_paragraph_gets_a_box_and_room_for_it() {
        let mut d = doc("one\ntwo\nthree");
        let plain = layout(&d, &MonoMetrics);
        assert!(pages(&d)[0].rules.is_empty());
        // around "two" only
        d.els.insert(4, code(bd(LineStyle::Single, 0)));
        d.els.insert(9, code(None));
        let l = layout(&d, &MonoMetrics);
        let pad = GAP_V + 2 * rule_half(LineStyle::Single);
        assert_eq!(l.lines[0].y, plain.lines[0].y);
        assert_eq!(l.lines[1].y, plain.lines[1].y + pad);
        assert_eq!(l.lines[2].y, plain.lines[2].y + 2 * pad);
        let p = &pages(&d)[0];
        assert_eq!(p.rules.len(), 4, "{:?}", p.rules);
        assert!(p.images.is_empty());
        let (x0, y0, x1, y1) = bbox(p);
        // a little outside the margins, between the lines above and below
        assert!(x0 < 1200 && x0 > 1200 - 2 * GAP_H && x1 > 9000 && x1 < 9000 + 2 * GAP_H, "{x0} {x1}");
        assert!(y0 >= l.lines[0].y + l.lines[0].height && y0 < l.lines[1].y, "{y0}");
        assert!(y1 > l.lines[1].y + l.lines[1].height && y1 <= l.lines[2].y, "{y1}");
    }

    #[test]
    fn paragraphs_in_a_row_share_one_box_with_its_fill() {
        let mut d = doc("one\ntwo is a paragraph that is long enough to need a second line on the page, so it goes on and on\nthree\nfour");
        d.els.insert(0, code(bd(LineStyle::Double, 10)));
        let k = d.els.iter().rposition(|e| matches!(e, El::Code(Code::HRt))).unwrap();
        d.els.insert(k + 1, code(None));
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.lines.len(), 5);
        let lb = line_borders(&d, &l);
        assert!(lb[..4].iter().all(|x| x.is_some_and(|x| x.b.line == LineStyle::Double)) && lb[4].is_none());
        // no room between the paragraphs of the box
        assert_eq!(l.lines[2].y, l.lines[1].y + l.lines[1].height);
        let p = &pages(&d)[0];
        // a double line is two strokes on each side
        assert_eq!(p.rules.len(), 8, "{:?}", p.rules);
        assert_eq!(p.images.len(), 1);
        let f = p.images[0].dst;
        assert_eq!(p.images[0].color, 25 << 24);
        assert!(f.1 < l.lines[0].y && f.1 + f.3 > l.lines[3].y + l.lines[3].height && f.1 + f.3 <= l.lines[4].y, "{f:?}");
        assert!(f.0 < 1200 && f.0 + f.2 > 9000);
    }

    #[test]
    fn a_fill_without_lines_and_the_empty_last_line() {
        let mut d = doc("one\n");
        d.els.insert(0, code(bd(LineStyle::None, 20)));
        let l = layout(&d, &MonoMetrics);
        // the empty line behind the last [HRt] is not in the box
        assert_eq!(line_borders(&d, &l).iter().map(|x| x.is_some()).collect::<Vec<_>>(), [true, false]);
        let p = &pages(&d)[0];
        assert!(p.rules.is_empty());
        assert_eq!(p.images.len(), 1);
        assert_eq!(p.images[0].color, 51 << 24);
    }

    #[test]
    fn a_box_is_closed_at_the_page_break_and_opened_again() {
        let text: String = (0..60).map(|k| format!("line {k}\n")).collect();
        let mut d = doc(text.trim_end());
        d.els.insert(0, code(bd(LineStyle::Thick, 0)));
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.pages, 2);
        let pp = pages(&d);
        assert_eq!((pp[0].rules.len(), pp[1].rules.len()), (4, 4));
        let last1 = l.lines.iter().rev().find(|x| x.page == 1).unwrap();
        let first2 = l.lines.iter().find(|x| x.page == 2).unwrap();
        let (b0, b1) = (bbox(&pp[0]), bbox(&pp[1]));
        // page 1: from above the first line to just below the last one
        let pad = GAP_V + 2 * rule_half(LineStyle::Thick);
        assert!(b0.1 < l.lines[0].y && b0.3 > last1.y + last1.height && b0.3 <= 13200 - 1200 + pad, "{b0:?}");
        // page 2: from just above its first line (in the margin) to below the last
        let end = l.lines.last().unwrap();
        assert!(b1.1 >= first2.y - pad && b1.1 < first2.y && b1.3 > end.y + end.height, "{b1:?}");
        assert_eq!(first2.y, 1200);
    }

    #[test]
    fn no_border_in_tables() {
        let mut d = doc("a\n");
        d.els.insert(0, code(bd(LineStyle::Single, 0)));
        d.els.extend([El::Code(Code::TblDef { cols: vec![2400, 2400] }), El::Code(Code::Row), El::Code(Code::Cell), El::Ch('x'), El::Code(Code::Cell), El::Ch('y'), El::Code(Code::TblOff), El::Code(Code::HRt), El::Ch('b')]);
        let l = layout(&d, &MonoMetrics);
        let lb = line_borders(&d, &l);
        let boxed: Vec<String> = l.lines.iter().zip(&lb).filter(|x| x.1.is_some()).map(|x| x.0.cells.iter().map(|c| c.ch).collect()).collect();
        // (the empty line is the paragraph behind the table)
        assert_eq!(boxed, ["a", "", "b"]);
    }

    #[test]
    fn page_border_from_the_page_of_its_code_until_off() {
        let mut d = doc("one\u{c}two\u{c}three\u{c}four");
        let at = |d: &Document, c: char| d.els.iter().position(|e| *e == El::Ch(c)).unwrap();
        // on page 2 (in the middle of its text), off on page 4
        let k = at(&d, 'w');
        d.els.insert(k, pcode(bd(LineStyle::Double, 0)));
        let k = at(&d, 'f');
        d.els.insert(k, pcode(None));
        let l = layout(&d, &MonoMetrics);
        assert_eq!(page_borders(&d, &l), [None, bd(LineStyle::Double, 0), bd(LineStyle::Double, 0), None]);
        let pp = pages(&d);
        assert_eq!(pp.iter().map(|p| p.rules.len()).collect::<Vec<_>>(), [0, 8, 8, 0]);
        // around the text area, a little outside the margins
        let (x0, y0, x1, y1) = bbox(&pp[1]);
        assert!(x0 < 1200 && x0 >= 1200 - 2 * GAP_PAGE && y0 < 1200 && y0 >= 1200 - 2 * GAP_PAGE, "{x0} {y0}");
        assert!(x1 > 9000 && x1 <= 9000 + 2 * GAP_PAGE && y1 > 12000 && y1 <= 12000 + 2 * GAP_PAGE, "{x1} {y1}");
        // with a fill: behind everything else on the page
        let k = at(&d, 't') + 1;
        d.els[k] = pcode(bd(LineStyle::Single, 10));
        let pp = pages(&d);
        assert_eq!(pp[1].images.len(), 1);
        assert_eq!(pp[1].images[0].color, 25 << 24);
    }

    #[test]
    fn reveal_codes_text() {
        let t = |e: El| crate::reveal::code_text(e.code().unwrap());
        assert_eq!(t(code(bd(LineStyle::Single, 10))), "[Para Border:Single;Fill 10%]");
        assert_eq!(t(code(bd(LineStyle::None, 20))), "[Para Border:None;Fill 20%]");
        assert_eq!(t(code(None)), "[Para Border:Off]");
        assert_eq!(t(pcode(bd(LineStyle::Double, 0))), "[Page Border:Double]");
        assert_eq!(t(pcode(None)), "[Page Border:Off]");
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }
    fn wp_with(text: &str) -> Wp {
        let mut wp = Wp::new(80, 25);
        let e = wp.ed();
        e.doc = doc(text);
        e.relayout();
        wp
    }

    #[test]
    fn graphics_menu_makes_the_codes() {
        // 5.1 menus: Alt-F9, 7 Borders, 1 Paragraph, 1 Style: 3 Double, 2 Fill: 10, F7
        let mut wp = wp_with("one\ntwo\nthree");
        wp.ed().cursor = 6; // in "two"
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "71" );
        keys(&mut wp, "13210");
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        assert_eq!(shown(&wp.ed_ref().doc), ["[Para Border:Double;Fill 10%]"]);
        // at the start of the paragraph, the cursor where it was in the text
        assert_eq!(wp.ed_ref().doc.els[4], code(bd(LineStyle::Double, 10)));
        assert_eq!(wp.ed_ref().cursor, 7);
        // the box shows what is there; a new style replaces the code
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "op16");
        wp.input(Input::Func(Func::Exit));
        assert_eq!(shown(&wp.ed_ref().doc), ["[Para Border:Thick;Fill 10%]"]);
        // off in the last paragraph: from there on
        wp.ed().cursor = wp.ed_ref().doc.els.len();
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "713");
        assert!(!wp.has_screens());
        assert_eq!(shown(&wp.ed_ref().doc), ["[Para Border:Thick;Fill 10%]", "[Para Border:Off]"]);
        let k = wp.ed_ref().doc.els.iter().position(|e| *e == code(None)).unwrap();
        assert_eq!(wp.ed_ref().doc.els[k - 1], El::Code(Code::HRt));
        // off where it began: the code goes, and the Off behind it, which
        // would now do nothing, too (review 3B, 10)
        wp.ed().cursor = 6;
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "713");
        assert!(shown(&wp.ed_ref().doc).is_empty(), "{:?}", shown(&wp.ed_ref().doc));
        // Cancel changes nothing
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "7113");
        wp.input(Input::Func(Func::Cancel));
        assert!(shown(&wp.ed_ref().doc).is_empty());
    }

    #[test]
    fn a_block_is_bordered_alone() {
        let mut wp = wp_with("one\ntwo\nthree\nfour");
        // block from inside "two" to inside "three"
        wp.ed().cursor = 5;
        wp.ed().block_anchor = Some(5);
        wp.ed().cursor = 10;
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "71");
        wp.input(Input::Func(Func::Exit));
        let d = &wp.ed_ref().doc;
        let s: String = d.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::HRt) => "/".into(),
            El::Code(c) => crate::reveal::code_text(c),
        }).collect();
        assert_eq!(s, "one/[Para Border:Single]two/three/[Para Border:Off]four");
        assert!(wp.ed_ref().block_anchor.is_none());
    }

    #[test]
    fn page_border_from_the_menus_of_both_interfaces() {
        // 5.1: Shift-F8, 2 Page, B Page Borders
        let mut wp = wp_with("one\u{c}two");
        wp.ed().cursor = wp.ed_ref().doc.els.len();
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "2b12");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        assert_eq!(shown(&wp.ed_ref().doc), ["[Page Border:Single]"]);
        let l = &wp.ed_ref().layout;
        assert_eq!(page_borders(&wp.ed_ref().doc, l), [None, bd(LineStyle::Single, 0)]);
        // Shift-F8, 1 Line, B Paragraph Borders
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "1b14");
        wp.input(Input::Func(Func::Exit));
        assert_eq!(shown(&wp.ed_ref().doc), ["[Para Border:Dashed]", "[Page Border:Single]"]);
        // the 6.2 interface: its Graphics box has Borders on 3, the boxes over the document
        crate::dlg::set(true);
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "32");
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let screen: String = g.cells.iter().map(|c| c.ch).collect();
        assert!(screen.contains("Page Border") && screen.contains("Border Style") && screen.contains("Single"), "{screen}");
        // (6.x: 1 Border Style, 2 Fill Style, 3 Customize; Off has a letter)
        assert!(screen.contains("2. Fill Style") && screen.contains("3. Customize"), "{screen}");
        keys(&mut wp, "o");
        crate::dlg::set(false);
        assert_eq!(shown(&wp.ed_ref().doc), ["[Para Border:Dashed]"]);
    }

    fn via_word(d: &Document) -> Document {
        let xml = crate::docx::document_xml(d, &mut Default::default());
        let mut r = crate::docx::parse_document_xml(&xml, None);
        page_from_word(&mut r, &xml);
        r
    }

    #[test]
    fn docx_both_ways() {
        let mut d = doc("one\ntwo\nthree\nfour");
        d.els.insert(4, code(bd(LineStyle::Double, 10)));
        let k = d.els.iter().rposition(|e| matches!(e, El::Code(Code::HRt))).unwrap();
        d.els.insert(k + 1, code(None));
        d.els.insert(0, pcode(bd(LineStyle::Thick, 0)));
        // our own file: exactly what it was
        let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(r.els, d.els);
        // what Word reads
        let xml = crate::docx::document_xml(&d, &mut Default::default());
        let bdr = "<w:pBdr><w:top w:val=\"double\" w:sz=\"4\" w:space=\"2\" w:color=\"auto\"/><w:left w:val=\"double\" w:sz=\"4\" w:space=\"4\" w:color=\"auto\"/><w:bottom w:val=\"double\" w:sz=\"4\" w:space=\"2\" w:color=\"auto\"/><w:right w:val=\"double\" w:sz=\"4\" w:space=\"4\" w:color=\"auto\"/></w:pBdr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"E5E5E5\"/>";
        assert_eq!(xml.matches(bdr).count(), 2, "{xml}");
        assert_eq!(xml.matches("<w:pBdr>").count(), 2);
        assert!(xml.contains("<w:pgBorders w:offsetFrom=\"text\"><w:top w:val=\"single\" w:sz=\"12\" w:space=\"12\" w:color=\"auto\"/>"), "{xml}");
        assert!(xml.find("<w:pgMar").unwrap() < xml.find("<w:pgBorders").unwrap());
        // and from the XML alone the same codes come back
        let r = via_word(&d);
        assert_eq!(shown(&r), ["[Page Border:Thick]", "[Para Border:Double;Fill 10%]", "[Para Border:Off]"]);
        let l = layout(&r, &MonoMetrics);
        assert_eq!(line_borders(&r, &l).iter().map(|x| x.is_some()).collect::<Vec<_>>(), [false, true, true, false]);
        // a page border that begins behind a hard page break
        let mut d = doc("one\u{c}two");
        d.els.push(pcode(bd(LineStyle::Single, 0)));
        let xml = crate::docx::document_xml(&d, &mut Default::default());
        assert!(xml.contains("<w:pgBorders w:offsetFrom=\"text\" w:display=\"notFirstPage\">"), "{xml}");
        let r = via_word(&d);
        let l = layout(&r, &MonoMetrics);
        assert_eq!(page_borders(&r, &l), [None, bd(LineStyle::Single, 0)]);
    }

    #[test]
    fn borders_written_by_word() {
        let side = |s: &str, val: &str, sz: u32| format!("<w:{s} w:val=\"{val}\" w:sz=\"{sz}\" w:space=\"1\" w:color=\"auto\"/>");
        let all = |val: &str, sz: u32| ["top", "left", "bottom", "right"].iter().map(|s| side(s, val, sz)).collect::<String>();
        let para = |ppr: &str, text: &str| format!("<w:p><w:pPr>{ppr}</w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>");
        let body = [
            para(&format!("<w:pBdr>{}</w:pBdr>", all("single", 4)), "a"),
            para(&format!("<w:pBdr>{}</w:pBdr>", all("single", 4)), "b"),
            // no properties at all: the border ends
            "<w:p><w:r><w:t>c</w:t></w:r></w:p>".to_string(),
            // a fill alone; shading of the paragraph mark is not one
            para("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"D9D9D9\"/>", "d"),
            para("<w:rPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"000000\"/></w:rPr>", "e"),
            // a line below only: the other sides have none
            para(&format!("<w:pBdr>{}</w:pBdr>", side("bottom", "single", 6)), "f"),
            para(&format!("<w:pBdr>{}</w:pBdr><w:shd w:val=\"pct20\" w:color=\"auto\" w:fill=\"auto\"/>", all("dashed", 4)), "g"),
            "<w:p/>".to_string(),
        ]
        .concat();
        let sect = format!("<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\"/><w:pgBorders w:offsetFrom=\"page\">{}</w:pgBorders></w:sectPr>", all("double", 4));
        let xml = format!("<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>{body}{sect}</w:body></w:document>");
        let mut d = crate::docx::parse_document_xml(&xml, None);
        page_from_word(&mut d, &xml);
        let s: String = d.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::HRt) => "/".into(),
            El::Code(c @ Code::Fmt(_)) => crate::reveal::code_text(c),
            _ => String::new(),
        }).collect();
        assert_eq!(s, "[Page Border:Double][Para Border:Single]a/b/c[Para Border:Off]/[Para Border:None;Fill 15%]d/[Para Border:Off]e/[Para Border:L None,R None,T None,B Single]f/[Para Border:Dashed;Fill 20%]g/[Para Border:Off]");
    }

    #[test]
    fn rtf_html_and_odt_get_the_paragraph_border() {
        let mut d = doc("one\ntwo\nthree");
        d.els.insert(4, code(bd(LineStyle::Double, 10)));
        d.els.insert(9, code(None));
        d.els.insert(0, pcode(bd(LineStyle::Single, 0)));
        let rtf = crate::export::to_rtf(&d);
        assert!(rtf.contains("\\brdrt\\brdrdb\\brdrw10\\brsp40\\brdrl\\brdrdb\\brdrw10\\brsp80") && rtf.contains("\\cbpat2"), "{rtf}");
        assert_eq!((rtf.matches("\\brdrt").count(), rtf.matches("\\cbpat").count()), (1, 1), "{rtf}");
        let html = crate::export::to_html(&d);
        let a = html.find("<div style=\"border:3px double #000;padding:2px 5px;background:#e5e5e5;\">").expect(&html);
        let z = a + html[a..].find("</div>").unwrap();
        assert!(html[a..z].contains("two") && !html[a..z].contains("three") && !html[..a].contains("two"), "{html}");
        assert_eq!(html.matches("border:").count(), 1);
        let odt = crate::odt::write_fodt(&d);
        assert_eq!(odt.matches(" fo:border-top=\"1.5pt double #000000\"").count(), 1, "{odt}");
        assert!(odt.contains(" fo:background-color=\"#e5e5e5\""));
    }

    /// "Intro", two newspaper columns with ten lines, "Outro"; the
    /// column border code in front of `[Col Def]`.
    fn col_doc(cb: Option<ColBorder>, kind: ColKind) -> Document {
        let mut d = doc("Intro\n");
        d.els.extend(cb.map(|c| El::Code(Code::Fmt(Fmt::ColBorder(Some(c))))));
        d.els.extend([El::Code(Code::ColDef { kind, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)]);
        d.els.extend(Document::from_text(&"line\n".repeat(10)).els);
        d.els.push(El::Code(Code::ColOff));
        d.els.extend("Outro".chars().map(El::Ch));
        d
    }
    fn cb(line: LineStyle, fill: u8, sides: ColSides) -> Option<ColBorder> {
        Some(ColBorder { b: Border { line, fill, deco: None }, sides })
    }

    #[test]
    fn column_border_between_outside_and_both() {
        assert!(pages(&col_doc(None, ColKind::Newspaper))[0].rules.is_empty());
        // between: one vertical line in the middle of the gutter, as long as the columns
        let d = col_doc(cb(LineStyle::Single, 0, ColSides::Between), ColKind::Balanced);
        let l = layout(&d, &MonoMetrics);
        let p = &pages(&d)[0];
        assert_eq!(p.rules.len(), 1, "{:?}", p.rules);
        let r = p.rules[0];
        assert!(r.0 <= 5100 && r.0 + r.2 >= 5100 && r.2 < 20, "{r:?}");
        let in_cols: Vec<&crate::layout::Line> = l.lines.iter().enumerate().filter(|(k, _)| l.line_col[*k].is_some()).map(|x| x.1).collect();
        let (top, bottom) = (in_cols.iter().map(|x| x.y).min().unwrap(), in_cols.iter().map(|x| x.y + x.height).max().unwrap());
        assert!(r.1 <= top && r.1 > top - 100 && r.1 + r.3 >= bottom && r.1 + r.3 < bottom + 100, "{r:?} {top} {bottom}");
        // (balanced: the line is as long as the evened columns, not as the page)
        assert!(r.3 < 6 * 200 + 200, "{r:?}");
        // outside: a box around both columns, with its fill
        let d = col_doc(cb(LineStyle::Double, 10, ColSides::Outside), ColKind::Newspaper);
        let p = &pages(&d)[0];
        let (x0, _, x1, _) = bbox(p);
        assert!(x0 < 1200 && x0 > 1200 - 2 * GAP_H && x1 > 9000 && x1 < 9000 + 2 * GAP_H, "{x0} {x1}");
        assert!(!p.rules.iter().any(|r| r.0 > 4800 && r.0 + r.2 < 5400), "no line between: {:?}", p.rules);
        assert_eq!(p.images.len(), 1);
        // both
        let d = col_doc(cb(LineStyle::Single, 0, ColSides::All), ColKind::Newspaper);
        let p = &pages(&d)[0];
        assert_eq!(p.rules.len(), 5, "{:?}", p.rules);
        assert!(p.rules.iter().any(|r| r.0 > 4800 && r.0 + r.2 < 5400));
    }

    #[test]
    fn column_border_counts_for_its_columns_and_the_later_ones() {
        // a code inside the columns counts for all of them; Off ends it
        let mut d = col_doc(None, ColKind::Newspaper);
        let on = d.els.iter().position(|e| *e == El::Code(Code::ColOn)).unwrap();
        assert_eq!(col_region(&d.els, on + 3).map(|r| r.0), Some(on + 1));
        assert_eq!(col_region(&d.els, 2), None);
        d.els.insert(on + 5, El::Code(Code::Fmt(Fmt::ColBorder(cb(LineStyle::Thick, 0, ColSides::Between)))));
        assert_eq!(col_border_at(&d, &d.els, on + 1), cb(LineStyle::Thick, 0, ColSides::Between));
        assert_eq!(pages(&d)[0].rules.len(), 1);
        assert_eq!(shown(&d), ["[Col Border:Between;Thick]"]);
        assert_eq!(Fmt::ColBorder(None).reveal(), "[Col Border:Off]");
        // the same columns turned on again later keep the border
        let n = d.els.len();
        d.els.extend([El::Code(Code::HRt), El::Code(Code::ColOn)]);
        d.els.extend("more".chars().map(El::Ch));
        assert_eq!(col_border_at(&d, &d.els, n + 2), cb(LineStyle::Thick, 0, ColSides::Between));
        d.els.insert(n + 1, El::Code(Code::Fmt(Fmt::ColBorder(None))));
        assert_eq!(col_border_at(&d, &d.els, n + 3), None);
    }

    #[test]
    fn column_border_from_the_menus() {
        // 5.1: Alt-F9, 7 Borders, 3 Columns: 1 Style 3 Double, 4 Lines 3 both, F7
        let mut wp = wp_with("one");
        wp.ed().doc = col_doc(None, ColKind::Newspaper);
        let on = wp.ed_ref().doc.els.iter().position(|e| *e == El::Code(Code::ColOn)).unwrap();
        wp.ed().cursor = on + 4;
        wp.ed().relayout();
        wp.input(Input::Func(Func::Graphics));
        keys(&mut wp, "73");
        keys(&mut wp, "1343");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        assert_eq!(shown(&wp.ed_ref().doc), ["[Col Border:All;Double]"]);
        // right behind [Col On]; the cursor stays in its text
        assert_eq!(wp.ed_ref().doc.els[on + 1], El::Code(Code::Fmt(Fmt::ColBorder(cb(LineStyle::Double, 0, ColSides::All)))));
        assert_eq!(wp.ed_ref().cursor, on + 5);
        // a double-click on the code opens its box; 3 turns the border off
        let s = col_form(&wp);
        wp.push(s);
        keys(&mut wp, "3");
        assert!(shown(&wp.ed_ref().doc).is_empty(), "{:?}", shown(&wp.ed_ref().doc));
    }

    #[test]
    fn column_border_in_the_files() {
        let d = col_doc(cb(LineStyle::Double, 0, ColSides::All), ColKind::Balanced);
        // our own format
        let back = crate::stream::read(&crate::stream::write(&d)).unwrap();
        assert_eq!(back.els, d.els);
        // WordPerfect 6: the code and the type of the columns
        let (file, lost) = crate::fmt_wp6w::report(&d);
        assert!(lost.is_empty(), "{lost:?}");
        let b = crate::fmt_wp6::read(&file).unwrap();
        assert!(b.els.contains(&El::Code(Code::Fmt(Fmt::ColBorder(cb(LineStyle::Double, 0, ColSides::All))))), "{:?}", b.els);
        assert!(b.els.iter().any(|e| matches!(e, El::Code(Code::ColDef { kind: ColKind::Balanced, cols }) if cols.len() == 2)));
        for sides in [ColSides::Between, ColSides::Outside] {
            let d = col_doc(cb(LineStyle::Single, 20, sides), ColKind::Newspaper);
            let b = crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap();
            assert!(b.els.contains(&El::Code(Code::Fmt(Fmt::ColBorder(cb(LineStyle::Single, 20, sides))))), "{sides:?} {:?}", b.els);
        }
        // WordPerfect 5.1 has neither: said in the report, the columns stay
        let (file, lost) = crate::wp5w::report(&d);
        assert_eq!(lost, ["balanced newspaper columns (written as newspaper columns)", "column borders"]);
        let back = crate::wp5::read(&file).unwrap();
        assert!(back.els.iter().any(|e| matches!(e, El::Code(Code::ColDef { kind: ColKind::Newspaper, cols }) if cols.len() == 2)));
    }

    /// Files for a look with WordPerfect 6.2 (test-out/g2/rv8.sh):
    /// `cargo test --release column_samples -- --ignored`.
    #[test]
    #[ignore]
    fn column_samples() {
        for (name, d) in [
            ("G2DC1.WPD", col_doc(cb(LineStyle::Double, 0, ColSides::All), ColKind::Balanced)),
            ("G2DC2.WPD", col_doc(cb(LineStyle::Single, 0, ColSides::Between), ColKind::Newspaper)),
            ("G2DC3.WPD", col_doc(cb(LineStyle::Thick, 10, ColSides::Outside), ColKind::Balanced)),
        ] {
            let (bytes, lost) = crate::fmt_wp6w::report(&d);
            std::fs::write(std::path::Path::new("test-out/wp6w").join(name), bytes).unwrap();
            println!("{name}: not kept {lost:?}");
        }
    }

    #[test]
    fn files_of_the_real_6_2_with_column_borders() {
        let read = |n: &str| crate::fmt_wp6::read(&std::fs::read(format!("tests/data/formats/{n}.wpd")).unwrap()).unwrap();
        let codes = |d: &Document| d.els.iter().filter_map(|e| e.code().filter(|c| matches!(c, Code::Fmt(Fmt::ColBorder(_)) | Code::ColDef { .. })).map(crate::reveal::code_text)).collect::<Vec<_>>();
        assert_eq!(codes(&read("wp62_cols_balanced")), ["[Col Def:Balanced Newspaper;2;1\",4\";4.5\",7.5\"]"]);
        assert_eq!(codes(&read("wp62_cols_between")), ["[Col Border:Between;Single]", "[Col Def:Newspaper;2;1\",4\";4.5\",7.5\"]"]);
        assert_eq!(codes(&read("wp62_cols_outside")), ["[Col Border:All;Single]", "[Col Def:Newspaper;2;1\",4\";4.5\",7.5\"]"]);
    }

    #[test]
    fn wp51_files_report_the_borders_as_not_kept() {
        let mut d = doc("one");
        d.els.insert(0, code(bd(LineStyle::Single, 10)));
        d.els.insert(0, pcode(bd(LineStyle::Single, 0)));
        let (file, lost) = crate::wp5w::report(&d);
        assert_eq!(lost, ["paragraph and page borders \u{d7}2"]);
        let back = crate::wp5::read(&file).unwrap();
        assert_eq!(back.plain_text(0, back.len()), "one");
    }
}
