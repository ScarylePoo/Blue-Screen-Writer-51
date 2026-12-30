//! Table Edit: the cells shown as selected (the cell of the cursor, or
//! the block of cells), the mouse in the table, and Join and Split of
//! cells.  Measured on the real 5.1 and 6.2.

use super::table_move::{explicit, just_of, lead, put_join, stays, take_col, take_row, write};
use super::*;
use crate::layout::{BorderKind, Layout, VRow};

/// Is Table Edit open (under menus and boxes opened from it too)?
fn edit_open(wp: &Wp) -> bool {
    wp.screens.iter().any(|s| s.kind() == crate::ui::ScreenKind::Menu(298))
}

/// Which of the document's tables `t` is.
fn number_of(els: &[El], t: &Table) -> usize {
    els[..t.def.min(els.len())].iter().filter(|el| matches!(el, El::Code(Code::TblDef { .. }))).count()
}

/// The cells Table Edit shows as selected: first and last row, first and
/// last column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub r0: usize,
    pub r1: usize,
    pub c0: usize,
    pub c1: usize,
}

/// The table of Table Edit and the cells it shows as selected; `None`
/// when Table Edit is not open.
pub(crate) fn shown(wp: &Wp) -> Option<(Table, Shown)> {
    if !edit_open(wp) {
        return None;
    }
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor)?;
    let (r, c) = t.locate(e.cursor)?;
    let from = e.cell_block.filter(|b| b.0 < t.rows.len() && b.1 < t.cols.len()).unwrap_or((r, c));
    let (r0, r1, c0, c1) = area(&t, &t.slots(&e.doc.els), from, (r, c));
    Some((t, Shown { r0, r1, c0, c1 }))
}

/// Table Edit was left (also by what closes every menu): no block of
/// cells is remembered.
pub(crate) fn tidy(wp: &mut Wp) {
    if wp.ed_ref().cell_block.is_some() && !edit_open(wp) {
        wp.ed().cell_block = None;
    }
}

/// The table row a display row belongs to: (table, row, is it the line
/// in front of the row).
fn row_of(lay: &Layout, d: usize) -> Option<(usize, usize, bool)> {
    let v = lay.vrow_at(d)?;
    match lay.vrows.get(v)? {
        VRow::Border { kind: BorderKind::Bottom, .. } => None,
        VRow::Border { table, row, .. } => Some((*table, *row, true)),
        _ => lay.vrows[..v].iter().rev().find_map(|x| match x {
            VRow::Border { table, kind, row } => Some((*kind != BorderKind::Bottom).then_some((*table, *row, false))),
            _ => None,
        })?,
    }
}

/// Show the selected cells in the Block colours, in document rows
/// `top..top + height`.  5.1 fills the cells and the lines between them,
/// 6.2 the cells only.
pub(crate) fn paint(wp: &Wp, g: &mut Grid, (t, s): &(Table, Shown), top: usize, height: usize, hi: Style) {
    let e = wp.ed_ref();
    let lay = &e.layout;
    let ti = number_of(&e.doc.els, t);
    let Some(geom) = lay.tables.get(ti).filter(|geom| geom.x.len() > s.c1 + 1) else { return };
    let lines_too = !crate::dlg::on();
    let slots = t.slots(&e.doc.els);
    let owner = |r: usize, c: usize| match slots.get(r).and_then(|row| row.get(c)) {
        Some(Slot::Covered { r, c }) => (*r, *c),
        _ => (r, c),
    };
    for row in top..(top + height).min(g.rows) {
        let Some((table, r, line)) = row_of(lay, e.top_row + row - top) else { continue };
        if table != ti || r < s.r0 || r > s.r1 || (line && r == s.r0) {
            continue;
        }
        // (from the line at the left of column a to the one at the right of b)
        let mut fill = |a: usize, b: usize| {
            let x0 = geom.rule_col(a) - e.left_col + geom.rule_v(r, a) as i32;
            let x1 = geom.rule_col(b + 1) - e.left_col - geom.rule_v(r, b + 1) as i32;
            for x in x0.max(0)..=x1.min(g.cols as i32 - 1) {
                let cell = &mut g.cells[row * g.cols + x as usize];
                (cell.fg, cell.bg) = (hi.fg, hi.bg);
            }
        };
        if lines_too {
            fill(s.c0, s.c1);
        } else {
            for c in s.c0..=s.c1 {
                if !line || owner(r - 1, c) == owner(r, c) {
                    fill(c, c);
                }
            }
        }
    }
}

/// The selected cells for Page Mode and Graphics Mode: the elements of
/// their rows, and their left and right edge (WPU).
pub(crate) fn shown_on_paper(wp: &Wp) -> Option<(usize, usize, i32, i32)> {
    let (t, s) = shown(wp)?;
    let e = wp.ed_ref();
    let geom = e.layout.tables.get(number_of(&e.doc.els, &t))?;
    let (x0, x1) = (*geom.x.get(s.c0)?, *geom.x.get(s.c1 + 1)?);
    let from = *t.rows.get(s.r0)?.first()?;
    let to = t.row_codes.get(s.r1 + 1).copied().unwrap_or(t.off);
    Some((from, to, x0 + 40, x1 - 20))
}

/// The cell at a place of the screen (a joined cell: where it starts).
fn cell_at(wp: &Wp, col: usize, row: usize) -> Option<(usize, usize)> {
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor)?;
    let geom = e.layout.tables.get(number_of(&e.doc.els, &t))?;
    let slots = t.slots(&e.doc.els);
    let owner = |r: usize, c: usize| match slots.get(r)?.get(c)? {
        Slot::Covered { r, c } => Some((*r, *c)),
        _ => Some((r, c)),
    };
    if crate::pagemode::active(wp) {
        let paper = crate::pagemode::paper_at_cell(wp, col, row)?;
        let i = crate::pagemode::index_at_cell(wp, col, row)?;
        if i <= t.def || i > t.off {
            return None;
        }
        let c = geom.x.windows(2).position(|x| paper.x >= x[0] && paper.x < x[1])?;
        return owner(t.locate(i)?.0, c);
    }
    // (6.2: the frame of Table Edit covers the last rows)
    if crate::dlg::on() && row + 5 >= wp.rows {
        return None;
    }
    let (col, mut row) = crate::frames::to_doc(wp, col, row)?;
    if let Some((n, low, _)) = wp.windows() {
        let lower = wp.pair().1 == wp.cur;
        let top = wp.doc_top();
        if if lower { row < low } else { row >= top + n } {
            return None;
        }
        if lower {
            row = row + top - low;
        }
    }
    let col = col.checked_sub(crate::bbar::doc_x(wp)).filter(|&c| c < wp.doc_cols())?;
    let row = row.checked_sub(wp.doc_top()).filter(|&r| r < wp.doc_rows())?;
    let (table, r, line) = row_of(&e.layout, e.top_row + row)?;
    if table != number_of(&e.doc.els, &t) {
        return None;
    }
    let x = col as i32 + e.left_col;
    let at = |k: usize| geom.rule_col(k);
    let c = (0..geom.x.len().saturating_sub(1)).find(|&c| x >= at(c) + geom.rule_v(r, c) as i32 && x <= at(c + 1) - geom.rule_v(r, c + 1) as i32)?;
    // (a line between two rows is no cell, but inside a joined one)
    if line && (r == 0 || owner(r - 1, c) != owner(r, c)) {
        return None;
    }
    owner(r, c)
}

impl TableEdit {
    /// The mouse on the table: a click goes to the cell, dragging blocks
    /// the cells from there on.
    pub(super) fn mouse(&mut self, wp: &mut Wp, kind: crate::ui::MouseKind, col: usize, row: usize) {
        use crate::ui::MouseKind as M;
        let down = kind.simple() == M::Down;
        if down {
            self.drag = None;
        }
        if !down && kind != M::Drag {
            return;
        }
        wp.ed().ensure_layout();
        let Some(rc) = cell_at(wp, col, row) else { return };
        if down {
            self.block = None;
            self.parked.set(None);
            self.drag = Some(rc);
        } else {
            let Some(from) = self.drag else { return };
            self.block = (self.block.is_some() || rc != from).then_some(from);
        }
        let from = self.block;
        let e = wp.ed();
        if let Some(t) = table_at(&e.doc.els, e.cursor) {
            e.block_anchor = from.map(|(r, c)| t.cell_range(&e.doc.els, r, c).0);
            e.cell_block = from;
            goto_cell(e, &t, rc.0, rc.1);
        }
        if crate::dlg::on() {
            table62::keep_clear(wp);
        }
    }
}

// ------------------------------------------------------- Join and Split

/// How many rows or columns a joined cell can have (`[Join]` holds a byte).
const MAX_JOIN: usize = 255;

/// What stands between the texts of two columns in a joined cell: the hard
/// `[TAB]` 5.1 puts there.
const HARD_TAB: El = El::Code(Code::Fmt(crate::fmt::Fmt::HardTab(crate::doc::TabKind::Left)));

/// Has the cell text (or a code that takes room)?
fn has_text(cell: &[El]) -> bool {
    cell.iter().any(|el| !crate::editor::is_invisible(el))
}

/// The numbers of `flags` that are set, as runs, the last one first.
fn runs(flags: &[bool]) -> Vec<std::ops::Range<usize>> {
    let mut v: Vec<std::ops::Range<usize>> = vec![];
    for (k, _) in flags.iter().enumerate().filter(|x| *x.1) {
        match v.last_mut() {
            Some(r) if r.end == k => r.end += 1,
            _ => v.push(k..k + 1),
        }
    }
    v.reverse();
    v
}

/// Table Edit, 7 Join: the cells from `a` to `b` (opposite corners)
/// become one, with the settings of the first.  Their text is collected
/// in it as 5.1 and 6.2 do: a hard tab in front of what stood in another
/// column than the first, a hard return in front of the next row that has
/// text.  A row or column of the table that has no cell of its own any
/// more goes.
pub(crate) fn join_cells(wp: &mut Wp, a: (usize, usize), b: (usize, usize)) {
    let ok = TableEdit::with_table(wp, |e, t, _, _| {
        let def = t.def;
        let slots = t.slots(&e.doc.els);
        let (r0, r1, c0, c1) = area(&t, &slots, a, b);
        if (r0, c0) == (r1, c1) || matches!(slots[r0][c0], Slot::Anchor { cols, rows } if (cols, rows) == (c1 - c0 + 1, r1 - r0 + 1)) {
            return true;
        }
        if r1 - r0 >= MAX_JOIN {
            return false;
        }
        e.snapshot();
        // the rows and columns that will have no cell of their own
        let inside = |r: usize, c: usize| r >= r0 && r <= r1 && c >= c0 && c <= c1;
        let rows: Vec<bool> = (0..t.rows.len()).map(|r| r > r0 && r <= r1 && slots[r].iter().enumerate().all(|(c, s)| inside(r, c) || matches!(s, Slot::Covered { r: ar, .. } if *ar < r))).collect();
        let cols: Vec<bool> = (0..t.cols.len()).map(|c| c > c0 && c <= c1 && slots.iter().enumerate().all(|(r, row)| row.get(c).is_none_or(|s| inside(r, c) || matches!(s, Slot::Covered { c: ac, .. } if *ac < c)))).collect();
        let (rows, cols) = (runs(&rows), runs(&cols));
        // (the settings of columns and of the table stand in cells: those
        // that go hand them on)
        for (r, c) in rows.iter().map(|r| (r.clone(), 0..0)).chain(cols.iter().map(|c| (0..0, c.clone()))) {
            crate::math::keep_types(&mut e.doc.els, def, r.clone(), c.clone());
            tblx::keep(&mut e.doc.els, def, r, c);
        }
        // (a table that no longer reads: the text may have changed, the editor is told)
        let Some(t) = parse(&e.doc.els, def) else {
            e.dirty();
            return true;
        };
        let mut cells = contents(&e.doc.els, &t);
        explicit(e, &t, &mut cells);
        let just = cells[r0][c0].first().cloned();
        let mut joined: Vec<El> = vec![];
        let mut more = false;
        for r in r0..=r1 {
            let mut begun = r == r0;
            for c in c0..=c1.min(cells[r].len().saturating_sub(1)) {
                let mut cell = std::mem::take(&mut cells[r][c]);
                if (r, c) == (r0, c0) {
                    cell.retain(|el| !matches!(el, El::Code(Code::Join { .. })));
                    joined = cell;
                    continue;
                }
                // (no formula comes with it, as in 5.1: its result stays, as text)
                cell.retain(|el| !matches!(el, El::Code(Code::Formula(_))));
                // (what belongs to the column, the row or the table stays
                // in its cell; the joined cell has the settings of its first)
                cells[r][c] = just.iter().cloned().chain(cell.iter().filter(|el| stays(el) && !matches!(el, El::Code(Code::TblName { .. }))).cloned()).collect();
                let mut k = lead(&cell);
                cell.retain(|el| {
                    let own = k > 0 && just_of(el).is_some();
                    k = k.saturating_sub(1);
                    !own && !matches!(el, El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. }))
                });
                if has_text(&cell) {
                    more = true;
                    if !begun {
                        joined.push(El::Code(Code::HRt));
                        begun = true;
                    }
                    if c != c0 {
                        joined.push(HARD_TAB);
                    }
                }
                joined.extend(cell);
            }
        }
        // (5.1 keeps the formula of the first cell, and its next Calculate
        // takes the text of the others away: here the result stays as text)
        if more {
            joined.retain(|el| !matches!(el, El::Code(Code::Formula(_))));
        }
        put_join(&mut joined, c1 - c0 + 1, r1 - r0 + 1);
        cells[r0][c0] = joined;
        for r in rows.iter().flat_map(|r| r.clone().rev()) {
            take_row(&mut cells, r);
        }
        let mut widths = t.cols.clone();
        for c in cols.iter().flat_map(|c| c.clone().rev()) {
            take_col(&mut cells, c);
            let w = widths.remove(c);
            widths[c - 1] += w;
        }
        write(e, &t, cells, widths);
        for r in &rows {
            tblops::shift(&mut e.doc.els, def, tblops::Shift::Rows { at: r.start, n: -(r.len() as isize) });
        }
        for c in &cols {
            tblops::shift(&mut e.doc.els, def, tblops::Shift::Cols { at: c.start, n: -(c.len() as isize) });
        }
        let mut opt = opt_at(&e.doc.els, def);
        let gone = rows.iter().flat_map(|r| r.clone()).filter(|r| *r < opt.header_rows as usize).count();
        if gone > 0 {
            opt.header_rows -= gone as u16;
            write_opt(&mut e.doc.els, def, opt);
        }
        e.relayout();
        table_move::settle(e, def, r0, c0);
        true
    });
    if ok == Some(false) {
        wp.flash("ERROR: Too many rows");
    }
}

/// How many columns and rows the cell of the cursor takes.
pub(crate) fn span(wp: &mut Wp) -> (usize, usize) {
    TableEdit::with_table(wp, |e, t, r, c| anchor_of(&t.slots(&e.doc.els), r, c).1).unwrap_or((1, 1))
}

/// Where the cell (r, c) starts and how many columns and rows it takes.
fn anchor_of(slots: &[Vec<Slot>], r: usize, c: usize) -> ((usize, usize), (usize, usize)) {
    let (r, c) = match slots[r][c] {
        Slot::Covered { r, c } => (r, c),
        _ => (r, c),
    };
    match slots[r][c] {
        Slot::Anchor { cols, rows } => ((r, c), (cols, rows)),
        _ => ((r, c), (1, 1)),
    }
}

/// The settings one of the pieces of a split cell takes from it: its
/// lines (the line between two pieces is not the last one's), fill,
/// attributes, number type, lock.
fn settings_for(lead: &[El], rows: bool, last: bool) -> Vec<El> {
    let far = if rows { 3 } else { 1 };
    lead.iter()
        .filter_map(|el| match el {
            El::Code(Code::CellFmt(f)) => {
                let mut f = *f;
                if !last {
                    f.lines[far] = None;
                }
                (!f.is_default()).then_some(El::Code(Code::CellFmt(f)))
            }
            El::Code(Code::TblX(tblx::TblX::Look(l))) => {
                let mut l = *l;
                if !last {
                    l.pens[far] = None;
                }
                (l != tblx::LookX::default()).then_some(El::Code(Code::TblX(tblx::TblX::Look(l))))
            }
            El::Code(Code::CellOpt(_) | Code::NumType { scope: NumScope::Cell, .. } | Code::TblX(tblx::TblX::Cell(_))) => Some(el.clone()),
            _ => None,
        })
        .collect()
}

/// `body` cut at its first `n - 1` separators, which go: every piece with
/// the attributes and the justification (`just`) that are on where it starts.
fn pieces(body: &[El], n: usize, just: &mut Vec<Option<El>>, sep: impl Fn(&El) -> bool) -> Vec<Vec<El>> {
    let mut out = vec![vec![]];
    let mut on: Vec<Attr> = vec![];
    let mut run: Option<El> = None;
    just.push(None);
    for el in body {
        if out.len() < n && sep(el) {
            let piece = out.last_mut().expect("a piece");
            piece.extend(on.iter().rev().map(|a| El::Code(Code::AttrOff(*a))));
            out.push(on.iter().map(|a| El::Code(Code::AttrOn(*a))).collect());
            just.push(run.clone());
            continue;
        }
        match el {
            El::Code(Code::AttrOn(a)) => on.push(*a),
            El::Code(Code::AttrOff(a)) => on.retain(|x| x != a),
            El::Code(Code::Just(_)) => run = Some(el.clone()),
            _ => {}
        }
        out.last_mut().expect("a piece").push(el.clone());
    }
    out
}

/// Table Edit, 8 Split: the cell of the cursor becomes `n` cells below
/// each other (`rows`) or side by side, the other cells stay as they are.
/// As measured on 5.1 and 6.2: a cell that already takes several rows or
/// columns of the table is divided at them; where there are too few, new
/// ones come behind its last, the cells above, below and beside it reach
/// over them, and the columns of the cell get the same width.  Its text is
/// divided at the hard returns (rows) or, in a joined cell, at the tabs
/// (columns): what Join put there.
pub(crate) fn split_cell(wp: &mut Wp, rows: bool, n: usize) -> bool {
    let (cs, rs) = span(wp);
    let have = if rows { rs } else { cs };
    if n == 0 || (n == 1 && have == 1) {
        return false;
    }
    let add = n.saturating_sub(have);
    let (nr, nc) = TableEdit::with_table(wp, |_, t, _, _| (t.rows.len(), t.cols.len())).unwrap_or((0, 0));
    if add > 0 && !size_ok(wp, if rows { 0 } else { nc.saturating_add(add) }, if rows { nr.saturating_add(add) } else { 0 }) {
        return false;
    }
    let done = TableEdit::with_table(wp, |e, t, r, c| {
        let def = t.def;
        let slots = t.slots(&e.doc.els);
        let ((r, c), (cs, rs)) = anchor_of(&slots, r, c);
        // the last row or column of the cell: the new ones come behind it
        let last = if rows { r + rs - 1 } else { c + cs - 1 };
        // the cells that reach over the new rows (columns)
        let beside: Vec<((usize, usize), (usize, usize))> = if add == 0 {
            vec![]
        } else if rows {
            let mut v: Vec<_> = (0..slots[last].len()).map(|cc| anchor_of(&slots, last, cc)).filter(|x| x.0 != (r, c)).collect();
            v.dedup();
            v
        } else {
            let mut v: Vec<_> = (0..slots.len()).filter(|&rr| slots[rr].len() > last).map(|rr| anchor_of(&slots, rr, last)).filter(|x| x.0 != (r, c)).collect();
            v.dedup();
            v
        };
        if rows && beside.iter().any(|x| x.1.1 + add > MAX_JOIN) {
            return false;
        }
        e.snapshot();
        let info = tblx::Info::of(&e.doc.els, &t);
        let colnum = crate::math::NumTypes::of(&e.doc.els, &t).cols.get(last).copied().flatten();
        if add > 0 {
            let (at, n) = (last + 1, add as isize);
            tblops::shift(&mut e.doc.els, def, if rows { tblops::Shift::Rows { at, n } } else { tblops::Shift::Cols { at, n } });
        }
        let mut cells = contents(&e.doc.els, &t);
        explicit(e, &t, &mut cells);
        for ((ar, ac), (w, h)) in beside {
            let (w, h) = if rows { (w, h + add) } else { (w + add, h) };
            put_join(&mut cells[ar][ac], w, h);
        }
        // the new cells, with the justification of the ones they stand behind
        let plain = |cell: &Vec<El>| -> Vec<El> { cell.iter().find(|el| just_of(el).is_some()).cloned().into_iter().collect() };
        let mut cols = t.cols.clone();
        if rows {
            let row: Vec<Vec<El>> = cells[last].iter().map(plain).collect();
            for _ in 0..add {
                cells.insert(last + 1, row.clone());
            }
        } else {
            for (rr, row) in cells.iter_mut().enumerate().filter(|x| x.1.len() > last) {
                let mut new = plain(&row[last]);
                // (the settings of the column go into the first row)
                if rr == 0 {
                    let x = info.col(last);
                    new.extend((x != tblx::ColX::default()).then_some(El::Code(Code::TblX(tblx::TblX::Col(x)))));
                    new.extend(colnum.map(|fmt| El::Code(Code::NumType { scope: NumScope::Column, fmt })));
                }
                for _ in 0..add {
                    row.insert(last + 1, new.clone());
                }
            }
            if add > 0 {
                let w: i32 = cols[c..=last].iter().sum();
                cols.splice(c..=last, (0..n as i32).map(|k| ((w * (k + 1) / n as i32) - w * k / n as i32).max(240)));
            }
        }
        // the cell itself
        let have = have + add;
        let mut cell = std::mem::take(&mut cells[r][c]);
        let first_just = plain(&cell);
        put_join(&mut cell, 1, 1);
        // (the codes a cell starts with; the text starts at the first other one)
        let text_at = |cell: &[El]| {
            let l = lead(cell);
            cell[..l].iter().position(|el| !is_table_code(el) && just_of(el).is_none() && !stays(el)).unwrap_or(l)
        };
        let body = cell.split_off(text_at(&cell));
        let mut justs = vec![];
        let texts = pieces(&body, n, &mut justs, |el| if rows { matches!(el, El::Code(Code::HRt)) } else { cs > 1 && (*el == HARD_TAB || matches!(el, El::Code(Code::Tab))) });
        for k in 0..n {
            // (the last one takes what cannot be divided evenly)
            let from = k * (have / n);
            let size = if k + 1 == n { have - from } else { have / n };
            let (rr, cc) = if rows { (r + from, c) } else { (r, c + from) };
            let mut new: Vec<El> = match justs.get(k).cloned().flatten() {
                Some(j) => vec![j],
                None => first_just.clone(),
            };
            new.extend(settings_for(&cell, rows, k + 1 == n));
            let there = std::mem::take(&mut cells[rr][cc]);
            let keep: &[El] = if k == 0 { &cell } else { &there };
            new.extend(keep.iter().filter(|el| stays(el)).cloned());
            // (the first one keeps the other codes of the cell: a result)
            if k == 0 {
                new.extend(cell.iter().filter(|el| matches!(el, El::Code(Code::NumVal { .. }))).cloned());
            }
            let text = texts.get(k).map_or(&[][..], |t| t);
            new.extend(text.iter().cloned());
            // (text that stood hidden under the joined cell: a file of
            // another program can have it)
            if has_text(&there) {
                new.extend(has_text(text).then_some(El::Code(Code::HRt)));
                new.extend(there[text_at(&there)..].iter().filter(|el| !matches!(el, El::Code(Code::Formula(_)))).cloned());
            }
            if rows { put_join(&mut new, cs, size) } else { put_join(&mut new, size, rs) }
            cells[rr][cc] = new;
        }
        write(e, &t, cells, cols);
        let mut opt = opt_at(&e.doc.els, def);
        if rows && add > 0 && last < opt.header_rows as usize {
            opt.header_rows = opt.header_rows.saturating_add(add as u16);
            write_opt(&mut e.doc.els, def, opt);
        }
        e.relayout();
        table_move::settle(e, def, r, c);
        true
    });
    if done == Some(false) {
        wp.flash("ERROR: Too many rows");
    }
    done == Some(true)
}

/// 5.1: `Split: 1 Rows; 2 Columns: 0`, then how many (offered: as many as
/// the cell has).
pub(super) fn split_menu51() -> Box<dyn Screen> {
    MenuLine::new(&["~Rows", "~Columns"], |wp, k| {
        let have = if k == 0 { span(wp).1 } else { span(wp).0 };
        let label = if k == 0 { "Number of Rows:" } else { "Number of Columns:" };
        Some(Prompt::new(label, &have.to_string(), move |wp, s| {
            let n: usize = s?.trim().parse().ok().filter(|n| *n >= 1)?;
            let go = move |wp: &mut Wp| {
                split_cell(wp, k == 0, n);
                wp.after_edit();
            };
            if n < have {
                return Some(YesNo::new("Cells will be deleted.  Continue?", false, move |wp, yes| {
                    if yes {
                        go(wp);
                    }
                    None
                }) as Box<dyn Screen>);
            }
            go(wp);
            None
        }) as Box<dyn Screen>)
    })
    .prefix("Split: ")
}
