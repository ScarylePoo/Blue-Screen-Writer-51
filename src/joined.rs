//! Table cells joined over several rows, and cells whose text stands at
//! the centre or bottom of their rows: how high they make the rows, on
//! paper and on the text screen, where their lines stand there, and how
//! Up and Down go through the cells of a table.  Measured on the real 5.1
//! and 6.2 (round 2.0.14, issue 73).
//!
//! The visual rows (`VRow`) keep the lines of a joined cell in the row the
//! cell starts in.  On paper that row is not as high as they are: the
//! height of the cell is shared evenly by the rows it covers (`heights`),
//! and its lines go on through them (`place`).  On the text screen they
//! stand beside the lines between those rows as well (`screen`).

use crate::doc::*;
use crate::layout::{BorderKind, DRow, Layout, VRow};
use crate::rowspace::rows_of;
use crate::tables::Slot;
use std::ops::Range;

/// A cell and its lines (first and last).
#[derive(Clone, Debug, PartialEq)]
pub struct CellLines {
    pub r: usize,
    pub rows: usize,
    pub first: usize,
    pub last: usize,
    pub valign: VAlign,
}

/// A table with a cell joined downwards or a cell with a vertical
/// alignment: all its cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Tall {
    pub table: usize,
    pub cells: Vec<CellLines>,
}

impl Tall {
    fn down(&self) -> impl Iterator<Item = &CellLines> {
        self.cells.iter().filter(|c| c.rows > 1)
    }
    /// Of `n` lines: is each one of a cell joined downwards?
    fn in_down(&self, n: usize) -> Vec<bool> {
        let mut v = vec![false; n];
        for c in self.down() {
            v[c.first.min(n)..(c.last + 1).min(n)].fill(true);
        }
        v
    }
}

/// The first and last line of cell (r, c) of `t`.
fn lines_of(els: &[El], l: &Layout, t: &crate::tables::Table, r: usize, c: usize) -> (usize, usize) {
    let (a, b) = t.cell_range(els, r, c);
    let first = l.line_of(a);
    (first, l.line_of(b).max(first))
}

/// The tables of the document that need this (`ix`: where its codes stand).
pub fn find(els: &[El], l: &Layout, ix: &[usize]) -> Vec<Tall> {
    let special = |k: usize| matches!(els.get(k), Some(El::Code(Code::Join { rows, .. })) if *rows > 1) || matches!(els.get(k), Some(El::Code(Code::CellOpt(o))) if o.valign != VAlign::Top);
    if !ix.iter().any(|&k| special(k)) {
        return vec![];
    }
    let defs = ix.iter().copied().filter(|&k| matches!(els.get(k), Some(El::Code(Code::TblDef { .. }))));
    let mut out = vec![];
    for (table, def) in defs.enumerate() {
        let Some(t) = crate::tables::parse(els, def) else { continue };
        let codes = &ix[ix.partition_point(|&k| k < def)..ix.partition_point(|&k| k < t.off)];
        if !codes.iter().any(|&k| special(k)) || l.tables.get(table).is_none_or(|g| g.x.len() != t.cols.len() + 1) {
            continue;
        }
        let mut cells = vec![];
        for (r, row) in t.slots(els).iter().enumerate() {
            for (c, slot) in row.iter().enumerate() {
                let (first, last) = lines_of(els, l, &t, r, c);
                let lead = els[t.rows[r][c] + 1..].iter().take_while(|e| matches!(e, El::Code(x) if !matches!(x, Code::Cell | Code::Row | Code::TblOff)));
                let valign = lead.filter_map(|e| if let El::Code(Code::CellOpt(o)) = e { Some(o.valign) } else { None }).next().unwrap_or_default();
                let rows = if let Slot::Anchor { rows, .. } = slot { *rows } else { 1 };
                cells.push(CellLines { r, rows, first, last, valign });
            }
        }
        out.push(Tall { table, cells });
    }
    out
}

/// The visual rows of the text of every row of table `ti`.
fn text_rows(l: &Layout, ti: usize) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = vec![];
    for (v, x) in l.vrows.iter().enumerate() {
        if let VRow::Border { table, kind, .. } = x {
            if *table == ti && *kind != BorderKind::Bottom {
                let n = l.vrows[v + 1..].iter().take_while(|x| matches!(x, VRow::Lines(_))).count();
                out.push(v + 1..v + 1 + n);
            }
        }
    }
    out
}

/// The lines of a cell with the height each takes (one a row of fixed
/// height has no room for: none).
fn steps(l: &Layout, c: &CellLines) -> Vec<(usize, i32)> {
    (c.first..=c.last.min(l.lines.len().saturating_sub(1))).map(|li| (li, if li > c.first && l.line_vrow[li] == l.line_vrow[li - 1] { 0 } else { l.lines[li].height })).collect()
}

/// Heights on paper of the visual rows of table `t`, whose text finds
/// `room` on a page: every row a joined cell covers gets the same share of
/// the cell's height (the line above it, the spacing, the text), or more
/// where its own text needs it (5.1, measured with cells of 1 to 10 lines
/// over three rows).  And the visual rows to keep on the page of the one
/// before: 5.1 starts the rows of a joined cell on a new page when those its
/// text needs do not all fit.  Nothing for a cell nearly as high as the page: 5.1 cuts
/// its text off there; here its row holds all of it, as before.
pub fn heights(l: &Layout, t: &Tall, room: i32) -> (Vec<(usize, i32)>, Vec<usize>) {
    let rows = text_rows(l, t.table);
    let g = &l.tables[t.table];
    let above = |r: usize| g.line_h(r) + g.row_pad(r).iter().sum::<i32>();
    let mut need = vec![0; rows.len()];
    for c in t.down() {
        let all = above(c.r) + steps(l, c).iter().map(|x| x.1).sum::<i32>();
        if all > room * 3 / 4 || c.r + c.rows > rows.len() {
            return (vec![], vec![]);
        }
        let share = (all + c.rows as i32 - 1) / c.rows as i32;
        for r in c.r..c.r + c.rows {
            // (the last row's height has the table's bottom line in it: 5.1,
            // measured with 5 and 7 lines over three rows)
            need[r] = need[r].max(share - above(r) - g.bottom_line(r));
        }
    }
    if t.down().next().is_none() {
        return (vec![], vec![]);
    }
    let mut out = vec![];
    let in_down = t.in_down(l.lines.len());
    let mut total = vec![0; rows.len()];
    for (r, vs) in rows.iter().enumerate() {
        if let Some(h) = g.fx.row(r).height {
            total[r] = h;
            continue;
        }
        let from = out.len();
        for v in vs.clone() {
            let VRow::Lines(ls) = &l.vrows[v] else { continue };
            out.push((v, ls.iter().filter(|&&li| !in_down[li]).map(|&li| l.lines[li].height).max().unwrap_or(0)));
        }
        let mut h: i32 = out[from..].iter().map(|x| x.1).sum();
        if h == 0 {
            // (nothing but joined cells start here: one line of text)
            let one = vs.clone().next().and_then(|v| if let VRow::Lines(ls) = &l.vrows[v] { ls.iter().map(|&li| l.lines[li].height).max() } else { None });
            h = one.unwrap_or(0);
            need[r] = need[r].max(h);
            h = 0;
        }
        if let Some(x) = out[from..].last_mut() {
            x.1 += (need[r] - h).max(0);
            h = h.max(need[r]);
        }
        total[r] = above(r) + h;
    }
    let mut keep = vec![];
    for c in t.down() {
        // (only as many of its rows as its text needs: a joined cell of one
        // line lets its rows break as others do, 5.1 and 2.0.13)
        let all = above(c.r) + steps(l, c).iter().map(|x| x.1).sum::<i32>();
        let (mut sum, mut n) = (0, 0);
        while n < c.rows && (n == 0 || sum < all) {
            sum += total[c.r + n];
            n += 1;
        }
        if sum <= room * 9 / 10 {
            keep.extend(rows[c.r].start + 1..rows[c.r + n - 1].end);
        }
    }
    (out, keep)
}

/// The rows of tables whose cells have lines of different widths above
/// them: the visual row of that line, the widest of them, and of every cell
/// its own line and its text lines.
fn mixed(l: &Layout) -> Vec<(usize, i32, Vec<(i32, Vec<usize>)>)> {
    let mut out = vec![];
    for (v, x) in l.vrows.iter().enumerate() {
        let VRow::Border { table, kind, row } = x else { continue };
        let g = &l.tables[*table];
        let n = g.x.len().saturating_sub(1);
        let own: Vec<i32> = (0..n).map(|c| crate::layout::line_w(g.line_above(*row, c))).collect();
        let wide = g.line_h(*row);
        if *kind == BorderKind::Bottom || own.iter().all(|w| *w == wide) {
            continue;
        }
        let mut ls: Vec<usize> = l.vrows[v + 1..].iter().map_while(|x| if let VRow::Lines(ls) = x { Some(ls.iter().copied()) } else { None }).flatten().collect();
        ls.sort_unstable();
        let mut cells: Vec<(i32, Vec<usize>)> = own.into_iter().map(|w| (w, vec![])).collect();
        let mut c = 0;
        for li in ls {
            cells[c].1.push(li);
            if l.lines[li].term == crate::layout::LineEnd::Cell {
                c = (c + 1).min(n - 1);
            }
        }
        out.push((v, wide, cells));
    }
    out
}

/// A row is as high as its highest cell, each with its own line above it
/// (5.1, measured: three lines of text below a single line beside one line
/// below an extra thick one make the row 0.61" high, not 0.72").  Gives the
/// height of the last visual row where that makes the row lower.
pub fn own_heights(l: &Layout) -> Vec<(usize, i32)> {
    let mut out = vec![];
    for (v, wide, cells) in mixed(l) {
        let VRow::Border { table, row, .. } = l.vrows[v] else { continue };
        let covered = l.tall.iter().any(|t| t.table == table && t.down().any(|c| (c.r..c.r + c.rows).contains(&row)));
        if covered || l.tables[table].fx.row(row).height.is_some() {
            continue;
        }
        let high = |ls: &[usize]| ls.iter().map(|&li| l.lines[li].height).sum::<i32>();
        let rows: Vec<(usize, i32)> = (v + 1..l.vrows.len())
            .map_while(|k| if let VRow::Lines(ls) = &l.vrows[k] { Some((k, ls.iter().map(|&li| l.lines[li].height).max().unwrap_or(0))) } else { None })
            .collect();
        let text: i32 = rows.iter().map(|x| x.1).sum();
        // (lines of different heights side by side: as before)
        let less = wide + text - cells.iter().map(|(w, ls)| w + high(ls)).max().unwrap_or(0).max(text);
        if let (Some(&(k, h)), true) = (rows.last(), less > 0 && cells.iter().any(|c| high(&c.1) == text)) {
            out.push((k, (h - less).max(0)));
        }
    }
    out
}

/// The text of a cell starts below its own line, not below the widest one
/// of its row (5.1, measured: beside a cell with a double line above it the
/// others stand 0.027" higher; with none, single, thick and extra thick
/// lines likewise).
pub fn own_lines(l: &mut Layout) {
    let rows = mixed(l);
    if rows.is_empty() {
        return;
    }
    // (the lines `place` puts by the vertical alignment of their cell)
    let n = l.lines.len();
    let mut placed = vec![false; n];
    for c in l.tall.iter().flat_map(|t| &t.cells).filter(|c| c.valign != VAlign::Top) {
        placed[c.first.min(n)..(c.last + 1).min(n)].fill(true);
    }
    for (v, wide, cells) in rows {
        let page = l.vrow_page[v];
        for (w, ls) in cells {
            for li in ls {
                let x = &mut l.lines[li];
                if x.page == page && x.adv.is_empty() && !placed[li] {
                    x.y -= wide - w;
                }
            }
        }
    }
}

/// Where the lines of the joined cells of `t` stand on paper: one below
/// the other through the rows the cell covers, by its vertical alignment
/// in all of them; what the foot of the page has no room for goes on at
/// the top of the next page.  `out`: what `heights` gave.
pub fn place(l: &mut Layout, t: &Tall, out: &[(usize, i32)]) {
    if out.is_empty() {
        return;
    }
    let rows = text_rows(l, t.table);
    // (where a visual row ends)
    let foot = |l: &Layout, v: usize| match l.vrow_y.get(v + 1) {
        Some(&y) if l.vrow_page[v + 1] == l.vrow_page[v] => y,
        _ => l.vrow_y[v] + out.iter().find(|x| x.0 == v).map_or(0, |x| x.1),
    };
    for c in t.cells.iter().filter(|c| c.rows > 1 || c.valign != VAlign::Top) {
        let (Some(a), Some(b)) = (rows.get(c.r), rows.get(c.r + c.rows - 1)) else { continue };
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let area = a.start..b.end;
        let steps = steps(l, c);
        let mut page = l.vrow_page[area.start];
        let mut y = l.vrow_y[area.start];
        if l.vrow_page[area.end - 1] == page {
            let free = (foot(l, area.end - 1) - y - steps.iter().map(|x| x.1).sum::<i32>()).max(0);
            y += match c.valign {
                VAlign::Top => 0,
                VAlign::Center => free / 2,
                VAlign::Bottom => free,
            };
        }
        let end = |l: &Layout, page: u32| area.clone().filter(|&v| l.vrow_page[v] == page).map(|v| foot(l, v)).max().unwrap_or(i32::MAX);
        for (li, h) in steps {
            // (a line half below the foot goes on on the next page)
            if h > 0 && y + h / 2 > end(l, page) {
                if let Some(v) = area.clone().find(|&v| l.vrow_page[v] > page && matches!(l.vrows[v], VRow::Lines(_))) {
                    (page, y) = (l.vrow_page[v], l.vrow_y[v]);
                }
            }
            // (one that has no room of its own: where the last one is)
            let at = if h == 0 { l.lines[li - 1].y } else { y };
            (l.lines[li].page, l.lines[li].y) = (page, at);
            y += h;
        }
    }
}

/// The screen rows of the table of `t`, whose display rows `old` are (from
/// its top line to its bottom line: rows and page breaks): 5.1 and 6.2
/// show the text of every cell from the top of the cell, and let the lines
/// of a joined cell stand beside the lines between the rows.  Of a cell
/// that is higher than its rows, 5.1 makes the row it starts in higher
/// (counting one line of text for each of the others), 6.2 all of them
/// alike.  6.2 shows the vertical alignment.  Fills `parts`, `line_drow` and `vrow_drow` as `rowspace::apply` does.
pub fn screen(l: &mut Layout, t: &Tall, old: &[DRow], out: &mut Vec<DRow>, parts: &mut Vec<Vec<usize>>, line_drow: &mut [usize]) {
    let rows = text_rows(l, t.table);
    let g = &l.tables[t.table];
    // (screen rows of the lines of a cell, and of it all)
    let offs = |c: &CellLines| {
        let (mut at, mut last, mut v) = (0, 0, vec![]);
        for li in c.first..=c.last {
            if li == c.first || l.line_vrow[li] != l.line_vrow[li - 1] {
                at += last;
                last = rows_of(l.lines[li].spacing);
            }
            v.push((li, at));
        }
        (v, at + last)
    };
    let mut high: Vec<usize> = rows.iter().enumerate().map(|(r, vs)| if g.fx.row(r).height.is_some() { vs.len().max(1) } else { 1 }).collect();
    for c in t.cells.iter().filter(|c| c.rows == 1 && c.r < rows.len()) {
        high[c.r] = high[c.r].max(offs(c).1);
    }
    for c in t.down().filter(|c| c.r + c.rows <= rows.len()) {
        let n = offs(c).1;
        if crate::dlg::on() {
            for h in &mut high[c.r..c.r + c.rows] {
                *h = (*h).max((n + 1).div_ceil(c.rows) - 1);
            }
        } else {
            high[c.r] = high[c.r].max(n.saturating_sub(2 * (c.rows - 1)));
        }
    }
    // the rows of the table one below the other: where each row's text starts
    let mut start = vec![];
    let mut n = 1;
    for h in &high {
        start.push(n);
        n += h + 1;
    }
    let mut lines: Vec<Vec<usize>> = vec![vec![]; n];
    // (where the text of a visual row begins, for the page breaks)
    let mut begin: std::collections::HashMap<usize, usize> = Default::default();
    for c in t.cells.iter().filter(|c| c.r < rows.len()) {
        let (ls, long) = offs(c);
        // (6.2 shows the vertical alignment too, 5.1 does not: measured)
        let last = (c.r + c.rows - 1).min(rows.len() - 1);
        let free = (start[last] + high[last]).saturating_sub(start[c.r] + long);
        let down = match c.valign {
            VAlign::Center if crate::dlg::on() => free / 2,
            VAlign::Bottom if crate::dlg::on() => free,
            _ => 0,
        };
        for (li, at) in ls {
            let at = (start[c.r] + down + at).min(n - 2);
            lines[at].push(li);
            if c.rows == 1 {
                let v = begin.entry(l.line_vrow[li]).or_insert(at);
                *v = at.min(*v);
            }
        }
    }
    let mut of: Vec<usize> = vec![0; n];
    let mut breaks: Vec<(usize, DRow)> = vec![];
    let mut waiting: Vec<DRow> = vec![];
    for d in old {
        let DRow::V(v) = *d else {
            waiting.push(*d);
            continue;
        };
        let at = match rows.iter().position(|x| x.contains(&v)) {
            Some(r) => {
                let k = v - rows[r].start;
                if k == 0 { start[r] } else { begin.get(&v).copied().unwrap_or(start[r] + k.min(high[r] - 1)) }
            }
            // (a line between rows: in front of the text of the next)
            None => rows.iter().position(|x| x.start == v + 1).map_or(n - 1, |r| start[r] - 1),
        };
        breaks.extend(waiting.drain(..).map(|b| (at, b)));
        l.vrow_drow[v] = at;
        of[at] = v;
    }
    for r in 0..rows.len() {
        for k in 0..high[r] {
            of[start[r] + k] = rows[r].start + k.min(rows[r].len().saturating_sub(1));
        }
    }
    let mut place = vec![0; n];
    for (at, ls) in lines.into_iter().enumerate() {
        out.extend(breaks.iter().filter(|b| b.0 == at).map(|b| b.1));
        place[at] = out.len();
        for &li in &ls {
            line_drow[li] = out.len();
        }
        let border = matches!(l.vrows[of[at]], VRow::Border { .. });
        if border && ls.is_empty() {
            out.push(DRow::V(of[at]));
        } else {
            out.push(DRow::Part { v: of[at], k: parts.len() });
            parts.push(ls);
        }
    }
    for d in old {
        if let DRow::V(v) = *d {
            l.vrow_drow[v] = place[l.vrow_drow[v]];
        }
    }
}

/// The table row visual row `v` belongs to, by the line above it.
fn table_row(l: &Layout, v: usize) -> Option<(usize, usize)> {
    l.vrows[..=v].iter().rev().find_map(|x| match x {
        VRow::Border { kind: BorderKind::Bottom, .. } => Some(None),
        VRow::Border { table, row, .. } => Some(Some((*table, *row))),
        _ => None,
    })?
}

/// The first (`down`) or last line of the cell of table `ti` in row `r`
/// that has screen column `goal`, looked for in columns `cols`.
fn entry(els: &[El], l: &Layout, t: &crate::tables::Table, ti: usize, r: usize, cols: Range<usize>, goal: i32, down: bool) -> Option<usize> {
    let g = l.tables.get(ti).filter(|g| g.x.len() == t.cols.len() + 1)?;
    let slots = t.slots(els);
    let row = slots.get(r)?;
    let c = cols.clone().rev().find(|&c| g.rule_col(c) < goal).unwrap_or(cols.start).min(row.len().checked_sub(1)?);
    let (r, c) = if let Slot::Covered { r, c } = row[c] { (r, c) } else { (r, c) };
    let (a, b) = lines_of(els, l, t, r, c);
    Some(if down { a } else { b })
}

/// Up and Down from line `li` where a table is concerned, as 5.1 goes
/// (measured): through the lines of the cell, then to the first (or last)
/// line of the cell below (or above) in screen column `goal`; from the
/// last (first) row out of the table; into a table: to the cell in that
/// column.  None: no table is concerned.
pub fn step(els: &[El], l: &Layout, li: usize, goal: i32, down: bool) -> Option<usize> {
    let next = |v: usize| {
        let full = |x: &usize| matches!(&l.vrows[*x], VRow::Lines(ls) if !ls.is_empty());
        if down { (v + 1..l.vrows.len()).find(full) } else { (0..v).rev().find(full) }
    };
    let parse = |ti: usize| {
        let def = els.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::TblDef { .. }))).nth(ti)?.0;
        crate::tables::parse(els, def)
    };
    let mut v = *l.line_vrow.get(li)?;
    if let Some((ti, _)) = table_row(l, v) {
        let t = parse(ti)?;
        let slots = t.slots(els);
        let (r, c) = t.locate(l.lines[li].end)?;
        let (r, c) = if let Slot::Covered { r, c } = slots[r][c] { (r, c) } else { (r, c) };
        let (a, b) = lines_of(els, l, &t, r, c);
        if !(a..=b).contains(&li) {
            return None;
        }
        if if down { li < b } else { li > a } {
            return Some(if down { li + 1 } else { li - 1 });
        }
        let (cols, rows) = if let Slot::Anchor { cols, rows } = slots[r][c] { (cols, rows) } else { (1, 1) };
        if let Some(to) = if down { Some(r + rows).filter(|r| *r < slots.len()) } else { r.checked_sub(1) } {
            return entry(els, l, &t, ti, to, c..c + cols, goal, down);
        }
        let edge = if down { BorderKind::Bottom } else { BorderKind::Top };
        v = l.vrows.iter().position(|x| matches!(x, VRow::Border { table, kind, .. } if *table == ti && *kind == edge))?;
        // (no text above the table, or below it: the cursor stays)
        let Some(beyond) = next(v) else { return Some(li) };
        v = beyond;
        if table_row(l, v).is_none() {
            // the line nearest to the column
            let VRow::Lines(ls) = &l.vrows[v] else { return None };
            return ls.iter().copied().min_by_key(|&k| {
                let at = |c: Option<&(i32, i32)>| c.map_or(0, |c| c.0);
                let (a, b) = (at(l.lines[k].caret.first()), at(l.lines[k].caret.last()));
                (a - goal).max(goal - b).max(0)
            });
        }
    } else {
        v = next(v)?;
    }
    let (ti, r) = table_row(l, v)?;
    let t = parse(ti)?;
    entry(els, l, &t, ti, r, 0..t.cols.len(), goal, down)
}

/// A click in screen column `col` beside line `li` of visual row `v`, where
/// another cell of the row stands: the last line of that cell.
pub fn beside(els: &[El], l: &Layout, v: usize, li: usize, col: i32) -> Option<usize> {
    let (ti, r) = table_row(l, v)?;
    let g = l.tables.get(ti)?;
    let line = l.lines.get(li)?;
    let k = |x: i32| g.x.partition_point(|b| *b <= x);
    let (a, b) = (k(line.caret.first()?.1).checked_sub(1)?, g.x.partition_point(|b| *b < line.right).min(g.x.len() - 1));
    if (g.rule_col(a)..=g.rule_col(b)).contains(&col) || col <= g.rule_col(0) || col >= g.rule_col(g.x.len() - 1) {
        return None;
    }
    let def = els.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::TblDef { .. }))).nth(ti)?.0;
    let t = crate::tables::parse(els, def)?;
    entry(els, l, &t, ti, r, 0..t.cols.len(), col, false)
}
