//! Alt-F7 Columns/Table → Tables: create tables and the Table Edit screen.
//!
//! A table lives in the text stream as
//! `[Tbl Def:…][Row][Cell]text[Cell]text[Row][Cell]…[Tbl Off]`.

use crate::doc::*;
use crate::editor::Editor;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};

#[path = "table62.rs"]
pub(crate) mod table62;
#[path = "table_move.rs"]
mod table_move;

/// Line style `k` of document `key` was deleted: the rows, columns and
/// blocks of a table taken from it read as before (carry.rs).
pub(crate) fn clips_line_deleted(key: u64, k: usize) {
    table_move::line_deleted(key, k);
}
#[path = "tblx.rs"]
pub(crate) mod tblx;
#[path = "tblnav.rs"]
mod tblnav;
#[path = "tblui.rs"]
mod tblui;
#[path = "tblcells.rs"]
pub(crate) mod tblcells;
pub(crate) use tblcells::{join_cells, split_cell};
#[path = "tblops.rs"]
pub(crate) mod tblops;
#[path = "tblbox.rs"]
pub(crate) mod tblbox;
#[path = "fillsel62.rs"]
pub(crate) mod fillsel62;
pub(crate) use table_move::{PARTS, Part, move_copy, retrieve};

/// Structure of one table: element indices.
#[derive(Debug, Clone)]
pub struct Table {
    pub def: usize,
    pub off: usize,
    pub cols: Vec<i32>,
    /// rows → cells → index of the [Cell] code
    pub rows: Vec<Vec<usize>>,
    /// index of each [Row] code
    pub row_codes: Vec<usize>,
}

impl Table {
    /// Content range of a cell (after its [Cell] code up to the next table code).
    pub fn cell_range(&self, els: &[El], r: usize, c: usize) -> (usize, usize) {
        // (no such cell in a table that is not whole: an empty range at its end)
        let Some(&cell) = self.rows.get(r).and_then(|row| row.get(c)) else { return (self.off.min(els.len()), self.off.min(els.len())) };
        let start = cell + 1;
        let mut end = start;
        while end < els.len() && !matches!(els[end], El::Code(Code::Cell | Code::Row | Code::TblOff)) {
            end += 1;
        }
        (start, end)
    }

    /// (row, col) of the cell containing element index `i`.
    pub fn locate(&self, i: usize) -> Option<(usize, usize)> {
        let mut best = None;
        for (r, row) in self.rows.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell < i {
                    best = Some((r, c));
                }
            }
        }
        best
    }
}

/// What a cell is with regard to joined cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Normal,
    /// The first cell of a joined area of `cols` × `rows` cells.
    Anchor { cols: usize, rows: usize },
    /// Hidden under the joined cell at (r, c).
    Covered { r: usize, c: usize },
}

impl Table {
    /// The `[Join]` code of cell (r, c): (element index, cols, rows).  It
    /// sits among the codes at the start of the cell.
    pub fn join_of(&self, els: &[El], r: usize, c: usize) -> Option<(usize, usize, usize)> {
        let mut i = self.rows[r][c] + 1;
        while let Some(El::Code(code)) = els.get(i) {
            match code {
                Code::Join { cols, rows } => return Some((i, (*cols).max(1) as usize, (*rows).max(1) as usize)),
                Code::Row | Code::Cell | Code::TblOff | Code::TblDef { .. } | Code::HRt | Code::Tab => break,
                _ => i += 1,
            }
        }
        None
    }

    /// Every cell's role (rows × cells).  Joins are clipped to the table.
    pub fn slots(&self, els: &[El]) -> Vec<Vec<Slot>> {
        let mut out: Vec<Vec<Slot>> = self.rows.iter().map(|r| vec![Slot::Normal; r.len()]).collect();
        for r in 0..self.rows.len() {
            for c in 0..self.rows[r].len() {
                if out[r][c] != Slot::Normal {
                    continue;
                }
                let Some((_, cols, rows)) = self.join_of(els, r, c) else { continue };
                let cols = cols.min(self.rows[r].len() - c);
                let rows = rows.min(self.rows.len() - r);
                if cols * rows <= 1 {
                    continue;
                }
                for rr in r..r + rows {
                    for cc in c..(c + cols).min(self.rows[rr].len()) {
                        if (rr, cc) != (r, c) && out[rr][cc] == Slot::Normal {
                            out[rr][cc] = Slot::Covered { r, c };
                        }
                    }
                }
                out[r][c] = Slot::Anchor { cols, rows };
            }
        }
        out
    }

    /// The `[Cell Lines]` code of cell (r, c): (element index, settings).
    /// Like `[Join]` it sits among the codes at the start of the cell.
    pub fn fmt_of(&self, els: &[El], r: usize, c: usize) -> Option<(usize, CellFmt)> {
        let mut i = self.rows[r][c] + 1;
        while let Some(El::Code(code)) = els.get(i) {
            match code {
                Code::CellFmt(f) => return Some((i, *f)),
                Code::Row | Code::Cell | Code::TblOff | Code::TblDef { .. } | Code::HRt | Code::Tab => break,
                _ => i += 1,
            }
        }
        None
    }

    fn has_joins(&self, els: &[El]) -> bool {
        els[self.def..self.off.min(els.len())].iter().any(|e| matches!(e, El::Code(Code::Join { .. })))
    }
}

/// The cursor may not rest in a cell hidden under a joined cell.  Returns
/// where it should go instead: `forward` = keep moving right (the next
/// visible cell, or behind the table), `Some(false)` = keep moving left
/// (the end of the previous visible cell), `None` = the joined cell itself.
/// `d`: the `[Tbl Def]` of the table open at the cursor (`Editor::table_def_before`:
/// a long text is not read for it at every key).
pub fn leave_covered_in(els: &[El], d: usize, cursor: usize, forward: Option<bool>) -> Option<usize> {
    let t = parse(els, d)?;
    if cursor > t.off || !t.has_joins(els) {
        return None;
    }
    let (r, c) = t.locate(cursor)?;
    let slots = t.slots(els);
    let Slot::Covered { r: ar, c: ac } = slots[r][c] else { return None };
    let flat: Vec<(usize, usize)> = (0..t.rows.len()).flat_map(|r| (0..t.rows[r].len()).map(move |c| (r, c))).collect();
    let k = flat.iter().position(|&x| x == (r, c))?;
    let visible = |&&(r, c): &&(usize, usize)| !matches!(slots[r][c], Slot::Covered { .. });
    Some(match forward {
        None => t.cell_range(els, ar, ac).0,
        Some(true) => match flat[k..].iter().find(visible) {
            Some(&(r, c)) => t.cell_range(els, r, c).0,
            None => (t.off + 1).min(els.len()),
        },
        Some(false) => match flat[..k].iter().rev().find(visible) {
            Some(&(r, c)) => t.cell_range(els, r, c).1,
            None => t.def,
        },
    })
}

/// The table-wide settings of the table whose `[Tbl Def]` is at `def`
/// (the `[Tbl Opt]` code right behind it; the defaults without one).
pub fn opt_at(els: &[El], def: usize) -> TblOpt {
    match els.get(def + 1) {
        Some(El::Code(Code::TblOpt(o))) => *o,
        _ => TblOpt::default(),
    }
}

/// Store the table-wide settings: a `[Tbl Opt]` code behind the
/// `[Tbl Def]`, or none when they are the defaults.  Returns by how much
/// the elements behind it moved (-1, 0, 1).
fn write_opt(els: &mut Vec<El>, def: usize, opt: TblOpt) -> isize {
    let has = matches!(els.get(def + 1), Some(El::Code(Code::TblOpt(_))));
    match (has, opt.is_default()) {
        (true, true) => {
            els.remove(def + 1);
            -1
        }
        (true, false) => {
            els[def + 1] = El::Code(Code::TblOpt(opt));
            0
        }
        (false, true) => 0,
        (false, false) => {
            els.insert(def + 1, El::Code(Code::TblOpt(opt)));
            1
        }
    }
}

/// Store the lines and shading of cell (r, c): a `[Cell Lines]` code at
/// the start of the cell (behind its `[Join]`), or none when nothing is
/// set.  Only elements behind the start of this cell move.
fn write_fmt(els: &mut Vec<El>, t: &Table, r: usize, c: usize, f: CellFmt) {
    match (t.fmt_of(els, r, c), f.is_default()) {
        (Some((i, _)), true) => {
            els.remove(i);
        }
        (Some((i, _)), false) => els[i] = El::Code(Code::CellFmt(f)),
        (None, true) => {}
        (None, false) => {
            let at = t.join_of(els, r, c).map(|j| j.0 + 1).unwrap_or(t.rows[r][c] + 1);
            els.insert(at, El::Code(Code::CellFmt(f)));
        }
    }
}

/// The table containing position `pos`, if any.
pub fn table_at(els: &[El], pos: usize) -> Option<Table> {
    // find the last [Tbl Def] before pos that is not closed before pos:
    // going back from pos, a [Tbl Def] comes before any [Tbl Off] (a long
    // text is not read from its start at every key)
    let def = (0..pos.min(els.len())).rev().find_map(|i| match &els[i] {
        El::Code(Code::TblDef { .. }) => Some(Some(i)),
        El::Code(Code::TblOff) => Some(None),
        _ => None,
    })??;
    parse(els, def)
}

pub fn parse(els: &[El], def: usize) -> Option<Table> {
    let Some(El::Code(Code::TblDef { cols })) = els.get(def) else { return None };
    let mut rows: Vec<Vec<usize>> = vec![];
    let mut row_codes = vec![];
    let mut off = els.len();
    for (i, e) in els.iter().enumerate().skip(def + 1) {
        match e {
            El::Code(Code::Row) => {
                rows.push(vec![]);
                row_codes.push(i);
            }
            El::Code(Code::Cell) => {
                if rows.is_empty() {
                    rows.push(vec![]);
                    row_codes.push(i);
                }
                rows.last_mut().unwrap().push(i);
            }
            El::Code(Code::TblOff) => {
                off = i;
                break;
            }
            El::Code(Code::TblDef { .. }) => {
                off = i;
                break;
            }
            _ => {}
        }
    }
    Some(Table { def, off, cols: cols.clone(), rows, row_codes })
}

pub fn col_letter(c: usize) -> String {
    let mut s = String::new();
    let mut n = c + 1;
    while n > 0 {
        let r = (n - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

/// Elements for a new table.
pub fn new_table(cols: usize, rows: usize, width: i32) -> Vec<El> {
    let w = width / cols.max(1) as i32;
    let mut v = vec![El::Code(Code::TblDef { cols: vec![w; cols] })];
    for _ in 0..rows {
        v.push(El::Code(Code::Row));
        for _ in 0..cols {
            v.push(El::Code(Code::Cell));
        }
    }
    v.push(El::Code(Code::TblOff));
    v
}

/// The name of a table: its own (Names), else `Table_A`, `Table_B`… in
/// the order of the document, as 6.x calls them.
pub fn table_name(els: &[El], t: &Table) -> String {
    let own = els[t.def..t.off.min(els.len())].iter().find_map(|el| match el {
        El::Code(Code::TblName { name, cols: 0, rows: 0 }) => Some(name.clone()),
        _ => None,
    });
    own.unwrap_or_else(|| {
        let k = els[..t.def].iter().filter(|el| matches!(el, El::Code(Code::TblDef { .. }))).count();
        format!("Table_{}", col_letter(k))
    })
}

/// 6.2: while the cursor is in a table, the status line starts with the
/// table and the cell (`Table_A.B2 `); in 5.1 with the cell (`Cell B2 `,
/// measured).
pub fn status_cell(e: &Editor) -> Option<String> {
    let t = parse(&e.doc.els, e.table_def_before(e.cursor)?)?;
    let (r, c) = t.locate(e.cursor)?;
    if !crate::dlg::on() {
        return Some(format!("{} ", tblnav::name51(&e.doc.els, e.cursor, r, c)));
    }
    Some(format!("{}.{}{} ", table_name(&e.doc.els, &t), col_letter(c), r + 1))
}

/// Move the cursor to the start of cell (r, c).
pub fn goto_cell(e: &mut Editor, t: &Table, r: usize, c: usize) {
    let r = r.min(t.rows.len().saturating_sub(1));
    let c = c.min(t.rows[r].len().saturating_sub(1));
    let (s, _) = t.cell_range(&e.doc.els, r, c);
    e.cursor = s;
    e.settle();
}

/// Tab / Shift-Tab inside a table: next / previous cell.  Returns false
/// when the cursor is not in a table.
pub fn tab_in_table(e: &mut Editor, forward: bool) -> bool {
    let Some(t) = table_at(&e.doc.els, e.cursor) else { return false };
    let Some((r, c)) = t.locate(e.cursor) else { return false };
    // (cells hidden under a joined cell are skipped)
    let slots = t.slots(&e.doc.els);
    let flat: Vec<(usize, usize)> = t
        .rows
        .iter()
        .enumerate()
        .flat_map(|(r, row)| (0..row.len()).map(move |c| (r, c)))
        .filter(|&(rr, cc)| (rr, cc) == (r, c) || !matches!(slots[rr][cc], Slot::Covered { .. }))
        .collect();
    let k = flat.iter().position(|&x| x == (r, c)).unwrap_or(0);
    let next = if forward { k + 1 } else { k.wrapping_sub(1) };
    if let Some(&(nr, nc)) = flat.get(next) {
        goto_cell(e, &t, nr, nc);
    } else if forward && crate::dlg::on() && !opt_at(&e.doc.els, t.def).no_auto_row && t.rows.last().is_some_and(|r| !r.is_empty()) {
        // 6.2 (Table Format, Auto Row Insert): past the last cell a new
        // row is added, and the cursor goes into its first cell
        auto_row(e, &t);
    } else if forward {
        // past the last cell: leave the table
        e.cursor = (t.off + 1).min(e.doc.els.len());
        e.settle();
    }
    true
}

/// Add a row at the end of table `t`, with the cell settings of the row
/// above (lines, fill, attributes, number type, lock, row height), and
/// put the cursor into its first cell.  One step of Undo.
fn auto_row(e: &mut Editor, t: &Table) {
    let last = t.rows.len() - 1;
    let at = t.off.min(e.doc.els.len());
    let incoming = justs_at(e, &[at])[0];
    let cells = row_pattern(e, t, last, 1, true);
    e.snapshot();
    put_cells(&mut e.doc.els, at, incoming, cells);
    e.modified = true;
    e.relayout();
    if let Some(t) = parse(&e.doc.els, t.def) {
        goto_cell(e, &t, last + 1, 0);
    }
}

/// A cell about to be put into a table (Insert, Tab in the last cell):
/// `row`: a `[Row]` goes in front of it; `codes`: what follows its
/// `[Cell]`; `just`: the justification it is to have.
struct NewCell {
    row: bool,
    codes: Vec<El>,
    just: Justify,
}

/// The codes at the start of cell (r, c) that a cell made after its
/// pattern takes along: lines, fill, text attributes, lock, vertical
/// alignment, number type.  Not its `[Join]`, not the settings of its row
/// or column (they count once), not its justification (`put_cells`).
fn cell_codes(els: &[El], t: &Table, r: usize, c: usize) -> Vec<El> {
    let mut v = vec![];
    let mut i = t.rows[r][c] + 1;
    while let Some(El::Code(code)) = els.get(i) {
        match code {
            Code::Row | Code::Cell | Code::TblOff | Code::TblDef { .. } | Code::HRt | Code::Tab => break,
            Code::CellFmt(_) | Code::CellOpt(_) | Code::NumType { scope: NumScope::Cell, .. } => v.push(El::Code(code.clone())),
            Code::TblX(tblx::TblX::Cell(_) | tblx::TblX::Look(_)) => v.push(El::Code(code.clone())),
            _ => {}
        }
        i += 1;
    }
    v
}

/// The line style of a border of the table as it is shown: `rows`: the
/// one in front of row `k` (0: the top of the table) at column `x`; else
/// the one in front of column `k` (0: the left edge) in row `x`.  The
/// side of the cell below (on the right) counts before that of the cell
/// above (on the left), as in the layout.
fn border_line(els: &[El], t: &Table, slots: &[Vec<Slot>], rows: bool, k: usize, x: usize) -> LineStyle {
    let owner = |r: usize, c: usize| match slots.get(r).and_then(|row| row.get(c)) {
        Some(Slot::Covered { r, c }) => Some((*r, *c)),
        Some(_) => Some((r, c)),
        None => None,
    };
    let n = if rows { t.rows.len() } else { t.cols.len() };
    let at = |k: usize| if rows { owner(k, x) } else { owner(x, k) };
    let (before, after) = (if k > 0 { at(k - 1) } else { None }, if k < n { at(k) } else { None });
    let fmt = |o: Option<(usize, usize)>| o.and_then(|(r, c)| t.fmt_of(els, r, c)).map(|f| f.1);
    let (near, far) = if rows { (2, 3) } else { (0, 1) };
    let outer = if k == 0 || k == n { LineStyle::Double } else { LineStyle::Single };
    fmt(after).and_then(|f| f.lines[near]).or(fmt(before).and_then(|f| f.lines[far])).unwrap_or(outer)
}

/// The lines of a cell made after a cell between the borders `k` and
/// `k + 1` (rows or columns, see `border_line`): its two sides as they
/// are shown there.  Put behind it (`after`), its first side is the one
/// the cell has behind it, where that one is not plain.
fn copy_sides(codes: &mut Vec<El>, els: &[El], t: &Table, slots: &[Vec<Slot>], (rows, k, x): (bool, usize, usize), after: bool) {
    let n = if rows { t.rows.len() } else { t.cols.len() };
    let plain = |b: usize| if b == 0 || b == n { LineStyle::Double } else { LineStyle::Single };
    let (a, b) = (border_line(els, t, slots, rows, k, x), border_line(els, t, slots, rows, k + 1, x));
    let set = |s: LineStyle, at: usize| (s != plain(at)).then_some(s);
    let first = if after && set(b, k + 1).is_some() { set(b, k + 1) } else { set(a, k) };
    let side = if rows { 2 } else { 0 };
    let pos = codes.iter().position(|el| matches!(el, El::Code(Code::CellFmt(_))));
    let mut f = match pos.map(|p| &codes[p]) {
        Some(El::Code(Code::CellFmt(f))) => *f,
        _ => CellFmt::default(),
    };
    (f.lines[side], f.lines[side + 1]) = (first, set(b, k + 1));
    match (pos, f == CellFmt::default()) {
        (Some(p), true) => {
            codes.remove(p);
        }
        (Some(p), false) => codes[p] = El::Code(Code::CellFmt(f)),
        (None, false) => codes.insert(0, El::Code(Code::CellFmt(f))),
        (None, true) => {}
    }
}

/// The justification in effect at each of `points` (element indices, in
/// any order), found in one pass over the document.
fn justs_at(e: &Editor, points: &[usize]) -> Vec<Justify> {
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by_key(|&k| points[k]);
    let mut f = crate::editor::FormatState::from_init(&e.doc.init);
    for c in &e.doc.initial_codes {
        if let El::Code(c) = c {
            f.apply(c);
        }
    }
    let mut out = vec![Justify::Left; points.len()];
    let mut i = 0;
    for k in order {
        while i < points[k].min(e.doc.els.len()) {
            if let El::Code(c) = &e.doc.els[i] {
                f.apply(c);
            }
            i += 1;
        }
        out[k] = f.just;
    }
    out
}

/// Where the text of cell (r, c) starts: behind the codes it starts with.
fn text_start(els: &[El], t: &Table, r: usize, c: usize) -> usize {
    let (a, b) = t.cell_range(els, r, c);
    a + table_move::lead(&els[a..b])
}

/// `n` rows made after row `r`, to go in front of it or (`after`) behind
/// it: the settings of its cells (and of the row).
fn row_pattern(e: &Editor, t: &Table, r: usize, n: usize, after: bool) -> Vec<NewCell> {
    let els = &e.doc.els;
    let starts: Vec<usize> = (0..t.rows[r].len()).map(|c| text_start(els, t, r, c)).collect();
    let justs = justs_at(e, &starts);
    let row = tblx::Info::of(els, t).row(r);
    let slots = t.slots(els);
    let mut one: Vec<NewCell> = (0..t.rows[r].len())
        .map(|c| {
            let mut codes = cell_codes(els, t, r, c);
            copy_sides(&mut codes, els, t, &slots, (true, r, c), after);
            NewCell { row: c == 0, codes, just: justs[c] }
        })
        .collect();
    if row != tblx::RowX::default() {
        if let Some(first) = one.first_mut() {
            first.codes.push(El::Code(Code::TblX(tblx::TblX::Row(row))));
        }
    }
    (0..n).flat_map(|_| one.iter().map(|c| NewCell { row: c.row, codes: c.codes.clone(), just: c.just })).collect()
}

/// Has the cell (or the text after the table) whose codes start at
/// `from` a justification of its own among them?
fn lead_has_just(els: &[El], from: usize) -> bool {
    els[from.min(els.len())..].iter().take_while(|el| matches!(el, El::Code(c) if !matches!(c, Code::Cell | Code::Row | Code::TblOff | Code::HRt | Code::Tab))).any(|el| matches!(el, El::Code(Code::Just(_))))
}

/// Put `cells` into a table at element `at` (a `[Row]`, `[Cell]` or the
/// `[Tbl Off]`), where `incoming` is the justification in effect.  A new
/// cell gets a `[Just]` where it needs another justification than
/// reaches it; the cell (or text) behind the new ones gets back what
/// reached it before, as Table Edit's justification does.
fn put_cells(els: &mut Vec<El>, at: usize, incoming: Justify, cells: Vec<NewCell>) {
    let mut run = incoming;
    let mut v = vec![];
    for c in cells {
        if c.row {
            v.push(El::Code(Code::Row));
        }
        v.push(El::Code(Code::Cell));
        if c.just != run {
            v.push(El::Code(Code::Just(c.just)));
            run = c.just;
        }
        v.extend(c.codes);
    }
    if run != incoming {
        let mut k = at;
        if matches!(els.get(k), Some(El::Code(Code::Row))) {
            k += 1;
        }
        if matches!(els.get(k), Some(El::Code(Code::Cell | Code::TblOff))) {
            k += 1;
        }
        if !lead_has_just(els, k) {
            els.insert(k.min(els.len()), El::Code(Code::Just(incoming)));
        }
    }
    els.splice(at..at, v);
}

/// Codes that take no room in front of a `[Tbl Def]`: with nothing else
/// before it on its line the table starts in that very line, on the screen
/// and on paper (measured on 5.1 with margins, justification, a header,
/// Center Page, a comment, and behind a [HRt] or [HPg]; on 6.2 with Bold).
pub fn takes_no_room(e: &El) -> bool {
    use crate::fmt::Fmt;
    matches!(
        e,
        El::Code(
            Code::AttrOn(_)
                | Code::AttrOff(_)
                | Code::Font(_)
                | Code::LRMargin { .. }
                | Code::TBMargin { .. }
                | Code::LineSpacing(_)
                | Code::Just(_)
                | Code::TabSet(_)
                | Code::CenterPage
                | Code::Comment(_)
                | Code::Hyphenation(_)
                | Code::WidowOrphan(_)
                | Code::PageNumber(_)
                | Code::PageNumberPos(_)
                | Code::Suppress(_)
                | Code::HeadFoot { .. }
                | Code::StyleOn(_)
                | Code::StyleOff(_)
                | Code::OpenStyle(_)
                | Code::Bookmark(_)
                | Code::Fmt(
                    Fmt::HZone { .. }
                        | Fmt::LnHeight(_)
                        | Fmt::LnNum(_)
                        | Fmt::JustLim { .. }
                        | Fmt::PgNumRoman(_)
                        | Fmt::PgNumStyle(_)
                        | Fmt::Paper(_)
                        | Fmt::BlockPro(_)
                        | Fmt::DecAlign { .. }
                        | Fmt::Lang(_)
                        | Fmt::Kern(_)
                        | Fmt::NumForm { .. }
                        | Fmt::WrdLtr { .. }
                        | Fmt::LeadingAdj { .. }
                        | Fmt::Undrln { .. }
                        | Fmt::Color(..)
                )
        )
    )
}

/// Is element `i` a table structure code that must not be deleted by
/// ordinary editing?
pub fn is_structure(e: &El) -> bool {
    matches!(e, El::Code(Code::Row | Code::Cell | Code::TblOff))
}

/// The codes a table is made of: its structure and the settings that
/// belong to it (joined cells, lines, options).
fn is_table_code(e: &El) -> bool {
    matches!(e, El::Code(Code::Row | Code::Cell | Code::TblOff | Code::TblDef { .. } | Code::Join { .. } | Code::TblOpt(_) | Code::CellFmt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. }))
}

/// Is the element before `k` the start of a row or of the table (so that
/// the code at `k` is the first of its row)?
fn first_in_row(els: &[El], k: usize) -> bool {
    let mut p = k;
    while p > 0 && matches!(els[p - 1], El::Code(Code::TblOpt(_))) {
        p -= 1;
    }
    p > 0 && matches!(els[p - 1], El::Code(Code::Row | Code::TblDef { .. }))
}

/// For the range `from..to`: which elements are structure codes of a table
/// that lies only partly inside the range.  Those must stay when the range
/// is deleted, and must not be copied (a table is deleted or copied as a
/// whole, or only the text in its cells).  `None` when there are none.
pub fn protected_in(els: &[El], from: usize, to: usize) -> Option<Vec<bool>> {
    let to = to.min(els.len());
    if from >= to || !els[from..to].iter().any(is_table_code) {
        return None;
    }
    let mut flags = vec![false; to - from];
    let mut any = false;
    let mut i = 0;
    while i < to {
        if let El::Code(Code::TblDef { .. }) = els[i] {
            // this table: def .. off (or the next [Tbl Def] / the end)
            let mut off = i + 1;
            while off < els.len() && !matches!(els[off], El::Code(Code::TblOff | Code::TblDef { .. })) {
                off += 1;
            }
            let closed = matches!(els.get(off), Some(El::Code(Code::TblOff)));
            let last = if closed { off } else { off.saturating_sub(1) };
            let whole = i >= from && last < to;
            if !whole {
                for k in i.max(from)..(last + 1).min(to) {
                    if is_table_code(&els[k]) {
                        flags[k - from] = true;
                        any = true;
                    }
                }
            }
            i = if closed { off + 1 } else { off };
        } else {
            i += 1;
        }
    }
    any.then_some(flags)
}

/// The text of `from..to` for copying: structure codes of partly covered
/// tables become tabs (between cells) and hard returns (between rows).
pub fn copy_range(els: &[El], from: usize, to: usize) -> Vec<El> {
    let to = to.min(els.len());
    let Some(flags) = protected_in(els, from, to) else { return els[from..to].to_vec() };
    let mut out: Vec<El> = Vec::new();
    for k in from..to {
        if !flags[k - from] {
            out.push(els[k].clone());
            continue;
        }
        let first_in_row = first_in_row(els, k);
        match &els[k] {
            El::Code(Code::Cell) if !first_in_row && !out.is_empty() => out.push(El::Code(Code::Tab)),
            El::Code(Code::Row) if !first_in_row && !out.is_empty() => out.push(El::Code(Code::HRt)),
            El::Code(Code::TblOff) if !out.is_empty() => out.push(El::Code(Code::HRt)),
            _ => {}
        }
    }
    out
}

/// `els` about to be put into the text (a block, a file, a buffer): a
/// table that is not whole in it (cut apart by the block), and every
/// table when it goes into a cell (no table in a table), as text: cells
/// → tabs, rows → hard returns, as `copy_range` does.
pub fn pasted(els: &[El], into_cell: bool) -> Vec<El> {
    if !els.iter().any(is_table_code) {
        return els.to_vec();
    }
    let mut keep = vec![false; els.len()];
    let mut i = 0;
    while i < els.len() {
        if !into_cell && matches!(els[i], El::Code(Code::TblDef { .. })) {
            if let Some(j) = (i + 1..els.len()).find(|&j| matches!(els[j], El::Code(Code::TblOff | Code::TblDef { .. }))).filter(|&j| matches!(els[j], El::Code(Code::TblOff))) {
                keep[i..=j].iter_mut().for_each(|k| *k = true);
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    let mut out: Vec<El> = Vec::with_capacity(els.len());
    for (k, e) in els.iter().enumerate() {
        if keep[k] || !is_table_code(e) {
            out.push(e.clone());
            continue;
        }
        let first = first_in_row(els, k);
        match e {
            El::Code(Code::Cell) if !first && !out.is_empty() => out.push(El::Code(Code::Tab)),
            El::Code(Code::Row) if !first && !out.is_empty() => out.push(El::Code(Code::HRt)),
            El::Code(Code::TblOff) if !out.is_empty() => out.push(El::Code(Code::HRt)),
            _ => {}
        }
    }
    out
}

/// Delete [Tbl Def]: turn the table into ordinary text (cells → tabs,
/// rows → hard returns).
pub fn remove_structure(e: &mut Editor, def: usize) {
    let Some(t) = parse(&e.doc.els, def) else { return };
    let mut out: Vec<El> = Vec::new();
    let els = std::mem::take(&mut e.doc.els);
    for (i, el) in els.into_iter().enumerate() {
        if i == t.def || (i == t.off && t.off < usize::MAX) {
            if i == t.off {
                out.push(El::Code(Code::HRt));
            }
            continue;
        }
        if i > t.def && i < t.off {
            match el {
                El::Code(Code::Row) => {
                    if t.row_codes.first() != Some(&i) {
                        out.push(El::Code(Code::HRt));
                    }
                    continue;
                }
                El::Code(Code::Cell) => {
                    let first_in_row = t.rows.iter().any(|r| r.first() == Some(&i));
                    if !first_in_row {
                        out.push(El::Code(Code::Tab));
                    }
                    continue;
                }
                // what only means something in a table goes with it
                El::Code(Code::Join { .. } | Code::TblOpt(_) | Code::CellFmt(_) | Code::TblName { .. } | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. }) => continue,
                _ => {}
            }
        }
        out.push(el);
    }
    e.doc.els = out;
    e.cursor = def.min(e.doc.els.len());
    e.modified = true;
    e.relayout();
}

// ------------------------------------------------------------- Alt-F7

/// A new table of `cols` × `rows` cells at the cursor, as wide as the
/// text; the cursor in its first cell.
/// The most columns a table may have, and rows (real 5.1: "ERROR: Too
/// many columns" for 33, "ERROR: Too many rows" for 32766, at creation and
/// in Table Edit, Size; measured).
pub const MAX_COLS: usize = 32;
pub const MAX_ROWS: usize = 32765;

/// A table of `cols` columns and `rows` rows may be: else 5.1's message,
/// and false.
pub(crate) fn size_ok(wp: &mut Wp, cols: usize, rows: usize) -> bool {
    if cols > MAX_COLS {
        wp.flash("ERROR: Too many columns");
        false
    } else if rows > MAX_ROWS {
        wp.flash("ERROR: Too many rows");
        false
    } else {
        true
    }
}

pub(crate) fn create_table(wp: &mut Wp, cols: usize, rows: usize) {
    if !size_ok(wp, cols, rows) {
        return;
    }
    // (a table cannot stand inside a table: nothing is changed)
    if table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_some() {
        wp.flash("ERROR: A table cannot be created inside a table");
        return;
    }
    let e = wp.ed();
    let f = e.format_state_at(e.cursor);
    let width = e.doc.init.page_width - f.left - f.right;
    let els = new_table(cols, rows, width);
    // a table starts on its own line (behind attribute codes only, which
    // go when the table comes, it starts where they stand)
    if e.cursor > 0 && !matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::HRt))) && !e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rev().take_while(|x| !matches!(x, El::Code(Code::HRt))).all(|x| matches!(x, El::Code(Code::AttrOn(_) | Code::AttrOff(_)))) {
        e.insert_code(Code::HRt);
    }
    e.insert_els(&els);
    e.relayout();
    // (where the table went: `insert_els` takes the cursor to its place
    // first and may drop empty attribute pairs, so not the cursor of
    // before; that index could be past the end, and parse panicked)
    let at = e.cursor.saturating_sub(els.len());
    let at = if matches!(e.doc.els.get(at), Some(El::Code(Code::TblDef { .. }))) {
        Some(at)
    } else {
        (0..e.doc.els.len()).filter(|&k| matches!(e.doc.els[k], El::Code(Code::TblDef { .. }))).min_by_key(|&k| k.abs_diff(at))
    };
    if let Some(t) = at.and_then(|at| parse(&e.doc.els, at)) {
        goto_cell(e, &t, 0, 0);
    }
    wp.after_edit();
}

/// Tables, Edit: the table of the cursor; with the cursor outside a
/// table, the last table before it, else the first one after it (as 5.1
/// and 6.2 do), the cursor in its first cell.  False: no table.
pub(crate) fn to_table_for_edit(wp: &mut Wp) -> bool {
    let e = wp.ed();
    if table_at(&e.doc.els, e.cursor).is_some() {
        return true;
    }
    let at = e.cursor.min(e.doc.els.len());
    let is_def = |x: &El| matches!(x, El::Code(Code::TblDef { .. }));
    // (a damaged [Tbl Def] is passed over: the next one is tried)
    let els = &e.doc.els;
    let mut defs = (0..at).rev().chain(at..els.len()).filter(|&k| is_def(&els[k]));
    let Some(t) = defs.find_map(|d| parse(els, d).filter(|t| t.rows.first().is_some_and(|r| !r.is_empty()))) else { return false };
    e.block_anchor = None;
    goto_cell(e, &t, 0, 0);
    wp.after_edit();
    true
}

/// Ctrl-Del (`delete`) or Ctrl-Ins of 6.2 with the cursor in a table and
/// no block: "Delete Row?" (No unless Yes is chosen), or a row inserted
/// before the cursor's row at once.  False: not in a table.
pub(crate) fn table_row_key(wp: &mut Wp, delete: bool) -> bool {
    let e = wp.ed_ref();
    if table_at(&e.doc.els, e.cursor).is_none_or(|t| t.locate(e.cursor).is_none()) {
        return false;
    }
    if delete {
        wp.push(crate::screens::YesNo::new("Delete Row?", false, |wp, yes| {
            if yes {
                delete_rows(wp, 1);
                wp.after_edit();
            }
            None
        }));
    } else {
        insert_rows_at(wp, 1, false);
        wp.after_edit();
    }
    true
}

pub fn columns_tables_menu(wp: &mut Wp) {
    // (real 6.2 opens its box Columns/Tables in a table too; here both
    // interfaces go into Table Edit, as 5.1 does)
    if table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_some() {
        wp.push(Box::new(TableEdit::default()));
        return;
    }
    // 6.x has two more in this box: 4 Floating Cell (5.1: under Math) and
    // 5 Spreadsheet (5.1: Ctrl-F5, 5)
    let items: &[&str] = if crate::dlg::on() { &["~Columns...", "~Tables", "~Math", "~Floating Cell...", "~Spreadsheet"] } else { &["~Columns", "~Tables", "~Math"] };
    wp.push(MenuLine::new(items, |wp, k| match k {
        3 => Some(crate::math::floating_cell(wp)),
        4 => Some(crate::sheet::spreadsheet_menu()),
        // (5.1 ignores Tables in Initial Codes: measured on the real 5.1)
        1 if crate::subedit::ignores_in_initial_codes(wp) => None,
        1 => Some(MenuLine::new(&["~Create", "~Edit"], |wp, k| {
            if k == 1 {
                if to_table_for_edit(wp) {
                    return Some(Box::new(TableEdit::default()) as Box<dyn Screen>);
                }
                wp.flash("ERROR: Not in a table");
                return None;
            }
            // with Block on: the block becomes the table
            if wp.ed_ref().block_range().is_some_and(|(a, b)| a < b) {
                return Some(tblops::from_block_menu());
            }
            // (6.x: the box Create Table)
            if crate::dlg::on() {
                return Some(tblbox::create_box());
            }
            Some(Prompt::new("Number of Columns:", "3", |wp, s| {
                let cols: usize = s?.trim().parse().ok().filter(|c| *c >= 1)?;
                // (5.1 says so and makes no table)
                if !size_ok(wp, cols, 1) {
                    return None;
                }
                Some(Prompt::new("Number of Rows:", "1", move |wp, s| {
                    let rows: usize = s?.trim().parse().ok().filter(|r| *r >= 1)?;
                    if !size_ok(wp, cols, rows) {
                        return None;
                    }
                    create_table(wp, cols, rows);
                    Some(Box::new(TableEdit::default()) as Box<dyn Screen>)
                }) as Box<dyn Screen>)
            }) as Box<dyn Screen>)
        })
        .title62("Tables") as Box<dyn Screen>),
        0 => Some(crate::columns::open(wp)),
        2 => Some(crate::math::math_columns_menu()),
        _ => {
            crate::menus::not_yet(wp, "Math");
            None
        }
    })
    .title62("Columns/Tables"));
}

/// The Table Edit screen (Alt-F7 inside a table).
#[derive(Default)]
pub struct TableEdit {
    /// Block on (Alt-F4): the cell where the block of cells started.
    block: Option<(usize, usize)>,
    /// After Ctrl-F4 Move or Copy: Enter retrieves this at the cursor.
    pending: std::rc::Rc<std::cell::Cell<Option<Part>>>,
    /// (6.x) A box opened with Block on and cancelled: the block is on again.
    parked: std::rc::Rc<std::cell::Cell<Option<(usize, usize)>>>,
    /// The cell where the mouse button went down (dragging blocks cells).
    drag: Option<(usize, usize)>,
    /// (5.1) 2 Format is open: the line above the menu shows how the cell
    /// and its column are set.
    format: bool,
    /// (5.1) How often Home was pressed in front of the next key.
    home: u8,
}

/// All cell contents of a table (rows × cells).
fn contents(els: &[El], t: &Table) -> Vec<Vec<Vec<El>>> {
    (0..t.rows.len())
        .map(|r| {
            (0..t.rows[r].len())
                .map(|c| {
                    let (a, b) = t.cell_range(els, r, c);
                    els[a..b].to_vec()
                })
                .collect()
        })
        .collect()
}

/// Write the table back from its cell contents.
fn rebuild(e: &mut Editor, t: &Table, cells: Vec<Vec<Vec<El>>>) {
    let mut v = vec![El::Code(Code::TblDef { cols: t.cols.clone() })];
    // what stands between [Tbl Def] and the first row stays ([Tbl Opt])
    let first = t.row_codes.first().copied().unwrap_or(t.off).min(e.doc.els.len());
    v.extend(e.doc.els[(t.def + 1).min(first)..first].iter().cloned());
    for row in cells {
        v.push(El::Code(Code::Row));
        for cell in row {
            v.push(El::Code(Code::Cell));
            v.extend(cell);
        }
    }
    v.push(El::Code(Code::TblOff));
    let end = (t.off + 1).min(e.doc.els.len());
    e.doc.els.splice(t.def..end, v);
    e.modified = true;
    e.relayout();
}

/// The cells between `a` and `b` (opposite corners): first and last row,
/// first and last column.  Joined cells that reach into the area belong
/// to it as a whole.
fn area(t: &Table, slots: &[Vec<Slot>], a: (usize, usize), b: (usize, usize)) -> (usize, usize, usize, usize) {
    let (mut r0, mut r1) = (a.0.min(b.0), a.0.max(b.0).min(t.rows.len() - 1));
    let (mut c0, mut c1) = (a.1.min(b.1), a.1.max(b.1).min(t.cols.len() - 1));
    loop {
        let before = (r0, r1, c0, c1);
        for r in 0..t.rows.len() {
            for c in 0..t.rows[r].len() {
                let (ar, ac) = match slots[r][c] {
                    Slot::Covered { r, c } => (r, c),
                    _ => (r, c),
                };
                let Slot::Anchor { cols, rows } = slots[ar][ac] else { continue };
                let hit = ar <= r1 && ar + rows > r0 && ac <= c1 && ac + cols > c0;
                if hit {
                    r0 = r0.min(ar);
                    r1 = r1.max(ar + rows - 1);
                    c0 = c0.min(ac);
                    c1 = c1.max(ac + cols - 1);
                }
            }
        }
        if before == (r0, r1, c0, c1) {
            return before;
        }
    }
}

/// Table Edit, 3 Lines: which lines of the cell (or of the block of cells).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    Left,
    Right,
    Top,
    Bottom,
    Inside,
    Outside,
    All,
}

const WHICH: [Which; 7] = [Which::Left, Which::Right, Which::Top, Which::Bottom, Which::Inside, Which::Outside, Which::All];

/// Table Edit, 3 Lines: give lines of the current cell — or, with Block
/// on, of the cells from `from` to the current one — the style `style`
/// (`None`: switch the shading of these cells on or off instead).  For a
/// block, Left/Right/Top/Bottom/Outside are the edges of the block as a
/// whole and Inside the lines between its cells.
///
/// A line between two cells is stored once: as the `Left` of the cell on
/// its right or the `Top` of the cell below it (the place the layout looks
/// first, see `layout::table_rules`), and only at the right and bottom
/// edge of the table as `Right` / `Bottom`.  A line that gets the default
/// style is not stored at all.
///
/// `pen`: the line has a colour or a style of 6.x (`style` is then the
/// nearest of the seven); `fill`: the cells get this fill instead of the
/// grey shading.  They are stored in `[Cell Look]` codes, on the same
/// sides as the styles.
pub(crate) fn set_lines(wp: &mut Wp, from: Option<(usize, usize)>, which: Which, style: Option<LineStyle>, shade: bool, pen: Option<crate::linefill::Pen>, fill: Option<crate::linefill::Fill>) {
    set_lines_to(wp, from, which, style, false, shade, pen, fill)
}

/// As `set_lines`; `dflt`: the lines get the table's default line again
/// (6.2's `[Default]`; `style` then only says that lines are meant).
#[allow(clippy::too_many_arguments)]
pub(crate) fn set_lines_to(wp: &mut Wp, from: Option<(usize, usize)>, which: Which, style: Option<LineStyle>, dflt: bool, shade: bool, pen: Option<crate::linefill::Pen>, fill: Option<crate::linefill::Fill>) {
    TableEdit::with_table(wp, |e, t, r, c| {
        let els = &e.doc.els;
        let slots = t.slots(els);
        let (r0, r1, c0, c1) = area(&t, &slots, from.unwrap_or((r, c)), (r, c));
        let (nrows, ncols) = (t.rows.len(), t.cols.len());
        let owner = |r: usize, c: usize| match slots.get(r).and_then(|row| row.get(c)) {
            Some(Slot::Covered { r, c }) => Some((*r, *c)),
            Some(_) => Some((r, c)),
            None => None,
        };
        let mut fmts: std::collections::BTreeMap<(usize, usize), CellFmt> = Default::default();
        let old = |rc: (usize, usize)| t.fmt_of(els, rc.0, rc.1).map(|x| x.1).unwrap_or_default();
        let info = tblx::Info::of(els, &t);
        let looks: std::cell::RefCell<std::collections::BTreeMap<(usize, usize), tblx::LookX>> = Default::default();
        let set_pen = |rc: (usize, usize), side: usize, p: Option<crate::linefill::Pen>| looks.borrow_mut().entry(rc).or_insert_with(|| info.look(rc.0, rc.1)).pens[side] = p;
        match style {
            None => {
                for rr in r0..=r1 {
                    for cc in c0..=c1 {
                        if let Some(o) = owner(rr, cc) {
                            fmts.entry(o).or_insert_with(|| old(o)).shade = shade;
                            looks.borrow_mut().entry(o).or_insert_with(|| info.look(o.0, o.1)).fill = fill.filter(|_| shade);
                        }
                    }
                }
            }
            Some(style) => {
                // the line at column boundary k beside row rr
                let mut set_v = |rr: usize, k: usize| {
                    let left = if k > 0 { owner(rr, k - 1) } else { None };
                    let right = if k < ncols { owner(rr, k) } else { None };
                    if left == right {
                        return; // inside a joined cell
                    }
                    let default = if k == 0 || k == ncols { LineStyle::Double } else { LineStyle::Single };
                    let val = (style != default && !dflt).then_some(style);
                    match (left, right) {
                        (l, Some(o)) => {
                            fmts.entry(o).or_insert_with(|| old(o)).lines[0] = val;
                            set_pen(o, 0, pen);
                            if let Some(l) = l {
                                fmts.entry(l).or_insert_with(|| old(l)).lines[1] = None;
                                set_pen(l, 1, None);
                            }
                        }
                        (Some(l), None) => {
                            fmts.entry(l).or_insert_with(|| old(l)).lines[1] = val;
                            set_pen(l, 1, pen);
                        }
                        (None, None) => {}
                    }
                };
                let (l, rt, tp, bt, inside) = match which {
                    Which::Left => (true, false, false, false, false),
                    Which::Right => (false, true, false, false, false),
                    Which::Top => (false, false, true, false, false),
                    Which::Bottom => (false, false, false, true, false),
                    Which::Inside => (false, false, false, false, true),
                    Which::Outside => (true, true, true, true, false),
                    Which::All => (true, true, true, true, true),
                };
                for rr in r0..=r1 {
                    for k in c0..=c1 + 1 {
                        if (k == c0 && l) || (k == c1 + 1 && rt) || (k > c0 && k <= c1 && inside) {
                            set_v(rr, k);
                        }
                    }
                }
                // the line in front of row b (0 = top of the table) at column cc
                let mut set_h = |b: usize, cc: usize| {
                    let up = if b > 0 { owner(b - 1, cc) } else { None };
                    let down = if b < nrows { owner(b, cc) } else { None };
                    if up == down {
                        return;
                    }
                    let default = if b == 0 || b == nrows { LineStyle::Double } else { LineStyle::Single };
                    let val = (style != default && !dflt).then_some(style);
                    match (up, down) {
                        (u, Some(o)) => {
                            fmts.entry(o).or_insert_with(|| old(o)).lines[2] = val;
                            set_pen(o, 2, pen);
                            if let Some(u) = u {
                                fmts.entry(u).or_insert_with(|| old(u)).lines[3] = None;
                                set_pen(u, 3, None);
                            }
                        }
                        (Some(u), None) => {
                            fmts.entry(u).or_insert_with(|| old(u)).lines[3] = val;
                            set_pen(u, 3, pen);
                        }
                        (None, None) => {}
                    }
                };
                for b in r0..=r1 + 1 {
                    for cc in c0..=c1 {
                        if (b == r0 && tp) || (b == r1 + 1 && bt) || (b > r0 && b <= r1 && inside) {
                            set_h(b, cc);
                        }
                    }
                }
            }
        }
        fmts.retain(|rc, f| *f != old(*rc));
        let looks: Vec<((usize, usize), tblx::LookX)> = looks.into_inner().into_iter().filter(|(rc, l)| *l != info.look(rc.0, rc.1)).collect();
        if fmts.is_empty() && looks.is_empty() {
            return;
        }
        e.snapshot();
        // from the last cell backwards: the cells before keep their place
        for (&(rr, cc), f) in fmts.iter().rev() {
            write_fmt(&mut e.doc.els, &t, rr, cc, *f);
        }
        tblx::write(&mut e.doc.els, t.def, &[], &[], &[], &looks);
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r, c);
        }
    });
}

/// Table Edit, 4 Header and 6 Options: change the table-wide settings of
/// the table the cursor is in (one undo step).
pub(crate) fn change_opt(wp: &mut Wp, f: impl FnOnce(&mut TblOpt)) {
    TableEdit::with_table(wp, |e, t, r, c| {
        let old = opt_at(&e.doc.els, t.def);
        let mut new = old;
        f(&mut new);
        if new == old {
            return;
        }
        e.snapshot();
        write_opt(&mut e.doc.els, t.def, new);
        if new.neg_paren != old.neg_paren {
            // results are written again with the other sign
            crate::math::calc_table(&mut e.doc.els, t.def);
        }
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r, c);
        }
    });
}

fn cur_opt(wp: &Wp) -> TblOpt {
    let e = wp.ed_ref();
    table_at(&e.doc.els, e.cursor).map(|t| opt_at(&e.doc.els, t.def)).unwrap_or_default()
}

/// Table Edit, 6 Options: the Table Options screen.  Exit returns to
/// Table Edit.
struct TableOptions {
    form: Box<crate::menus::Form>,
}

impl Screen for TableOptions {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match self.form.input(wp, i) {
            Outcome::CloseAll => Outcome::Close,
            out => out,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g)
    }
}

fn table_options() -> Box<dyn Screen> {
    let mut items = option_items();
    if !crate::dlg::on() {
        // (6.x has them in its Table Lines box: default line, border and fill of the whole table)
        items.extend(crate::tbllook::option_items());
    }
    let mut form = crate::menus::Form::new("Table Options", items);
    form.headings = true;
    Box::new(TableOptions { form })
}

/// Formula Recognition while Typing: a setting of the program.
pub(crate) fn set_recognition(wp: &mut Wp, y: bool) {
    let mut s = wp.settings.clone();
    s.formula_recognition = y;
    if !cfg!(test) {
        if let Err(e) = s.save() {
            wp.flash(&format!("ERROR: cannot save settings — {e}"));
        }
    }
    s.apply(wp);
}

/// The choices of Table Options, keys 1 to 6.
fn option_items() -> Vec<crate::menus::Item> {
    use crate::menus::{Edit, Item};
    use std::rc::Rc;
    let items = vec![
        Item {
            key: '1',
            labels: vec!["~Spacing Between Text and Lines", "         Left", "         Right", "         Top", "         Bottom"],
            value: Rc::new(|wp| {
                let mut v = vec![String::new()];
                // (to the thousandth, as 5.1 shows 0.083")
                v.extend(cur_opt(wp).pad.iter().map(|p| crate::doc::fmt_inches_fine(*p)));
                v
            }),
            edit: Edit::Fields(Rc::new(|wp, vals| {
                change_opt(wp, |o| {
                    for k in 0..4 {
                        if let Some(m) = vals.get(k + 1).and_then(|s| parse_measure(s)) {
                            o.pad[k] = m.clamp(0, 1200);
                        }
                    }
                })
            })),
        },
        Item {
            key: '2',
            labels: vec!["~Display Negative Results", "         1 = with minus signs", "         2 = with parentheses"],
            value: Rc::new(|wp| vec![if cur_opt(wp).neg_paren { "2".into() } else { "1".into() }]),
            edit: Edit::Choice(vec!["Minus Signs", "Parentheses"], Rc::new(|wp, k| change_opt(wp, |o| o.neg_paren = k == 1))),
        },
        Item {
            key: '3',
            labels: vec!["~Position of Table"],
            value: Rc::new(|wp| {
                vec![match cur_opt(wp).pos {
                    TblPos::Left => "Left".into(),
                    TblPos::Right => "Right".into(),
                    TblPos::Center => "Center".into(),
                    TblPos::Full => "Full".into(),
                    TblPos::Set(x) => format!("{} from left edge", fmt_inches(x)),
                }]
            }),
            edit: Edit::Choice(
                vec!["Left", "Right", "Center", "Full", "Set Position"],
                Rc::new(|wp, k| match k {
                    4 => {
                        // where the table stands now
                        let e = wp.ed_ref();
                        let now = match cur_opt(wp).pos {
                            TblPos::Set(x) => x,
                            _ => e.format_state_at(e.cursor).left,
                        };
                        wp.push(Prompt::new("Offset from left edge:", &fmt_inches(now), |wp, s| {
                            if let Some(x) = s.and_then(|s| parse_measure(&s)) {
                                change_opt(wp, |o| o.pos = TblPos::Set(x.max(0)));
                                wp.after_edit();
                            }
                            None
                        }));
                    }
                    _ => change_opt(wp, |o| o.pos = [TblPos::Left, TblPos::Right, TblPos::Center, TblPos::Full][k]),
                }),
            ),
        },
        Item {
            key: '4',
            labels: vec!["~Gray Shading (% of black)"],
            value: Rc::new(|wp| vec![format!("{}%", cur_opt(wp).gray)]),
            edit: Edit::Fields(Rc::new(|wp, vals| {
                if let Some(g) = vals.first().and_then(|s| s.trim().trim_end_matches('%').trim().parse::<u32>().ok()) {
                    change_opt(wp, |o| o.gray = g.min(100) as u8);
                }
            })),
        },
    ];
    let mut items = items;
    items.push(Item {
        key: '5',
        labels: vec!["~Number Type of the Table"],
        value: Rc::new(|wp| vec![num_type_name(wp, NumScope::Table)]),
        edit: Edit::Sub(Rc::new(|_| num_type_screen(NumScope::Table, None))),
    });
    items.push(Item {
        key: '6',
        labels: vec!["Formula ~Recognition while Typing", "         (every document)"],
        value: Rc::new(|wp| vec![(if wp.settings.formula_recognition { "Yes" } else { "No" }).into()]),
        edit: Edit::YesNo(Rc::new(set_recognition)),
    });
    items
}

/// The cells Table Edit, 2 Format, 1 Cell works on: the cell (r, c), or
/// with Block on the cells from `from` to it.
fn cells_of(t: &Table, from: Option<(usize, usize)>, r: usize, c: usize) -> Vec<(usize, usize)> {
    let (a, b) = (from.unwrap_or((r, c)), (r, c));
    let mut v = vec![];
    for rr in a.0.min(b.0)..=a.0.max(b.0) {
        for cc in a.1.min(b.1)..=a.1.max(b.1) {
            if rr < t.rows.len() && cc < t.rows[rr].len() {
                v.push((rr, cc));
            }
        }
    }
    v
}

/// Table Edit, 2 Format, 1 Cell: Lock, Ignore, Vertical Alignment of the
/// cell (with Block on: of the block of cells).
pub(crate) fn change_cell_opt(wp: &mut Wp, from: Option<(usize, usize)>, f: impl Fn(&mut CellOpt)) {
    TableEdit::with_table(wp, |e, t, r, c| {
        e.snapshot();
        // from the last cell backwards: the cells before keep their place
        for (rr, cc) in cells_of(&t, from, r, c).into_iter().rev() {
            let mut o = crate::math::cell_opt(&e.doc.els, &t, rr, cc);
            f(&mut o);
            crate::math::set_cell_opt(&mut e.doc.els, &t, rr, cc, o);
        }
        // (a cell that is ignored, or no longer, changes the results)
        crate::math::calc_table(&mut e.doc.els, t.def);
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r, c);
        }
    });
    wp.after_edit();
}

/// The number type set for the cell at the cursor, its column or its
/// table, and the one that counts there.
fn cur_num(wp: &Wp, scope: NumScope) -> (Option<CellNum>, Option<CellNum>) {
    let e = wp.ed_ref();
    let Some(t) = table_at(&e.doc.els, e.cursor) else { return (None, None) };
    let Some((r, c)) = t.locate(e.cursor) else { return (None, None) };
    let n = crate::math::NumTypes::of(&e.doc.els, &t);
    let below = match scope {
        NumScope::Cell => n.at(r, c),
        NumScope::Column => n.cols.get(c).copied().flatten().or(n.table),
        NumScope::Table => n.table,
    };
    (n.own(scope, r, c), below)
}

fn num_type_name(wp: &Wp, scope: NumScope) -> String {
    match (cur_num(wp, scope), scope) {
        ((Some(f), _), _) => f.kind.name().into(),
        ((None, Some(f)), NumScope::Cell) => format!("{} (as the column or table)", f.kind.name()),
        ((None, Some(f)), _) => format!("{} (as the table)", f.kind.name()),
        ((None, None), _) => "None".into(),
    }
}

/// Change the number type of the cell at the cursor (with Block on: of
/// the cells from `from` to it), of its column or of the table.  `f`
/// gets the type that counts now and gives the new one (`None`: none of
/// its own any more).
pub(crate) fn change_num(wp: &mut Wp, scope: NumScope, from: Option<(usize, usize)>, f: impl FnOnce(CellNum) -> Option<CellNum>) {
    let (own, below) = cur_num(wp, scope);
    let new = f(own.or(below).unwrap_or_default());
    TableEdit::with_table(wp, |e, t, r, c| {
        let cells = if scope == NumScope::Cell { cells_of(&t, from, r, c) } else { vec![(r, c)] };
        if new == own && cells.len() == 1 {
            return;
        }
        e.snapshot();
        // (the numbers in the cells stay the same numbers)
        let all: Vec<(usize, usize)> = (0..t.rows.len()).flat_map(|rr| (0..t.rows[rr].len()).map(move |cc| (rr, cc))).collect();
        let touched: Vec<(usize, usize)> = match scope {
            NumScope::Cell => cells.clone(),
            NumScope::Column => all.into_iter().filter(|x| x.1 == c).collect(),
            NumScope::Table => all,
        };
        crate::math::keep_values(&mut e.doc.els, t.def, &touched);
        for (rr, cc) in cells.into_iter().rev() {
            crate::math::set_num_type(&mut e.doc.els, t.def, rr, cc, scope, new);
        }
        // the numbers are written again in the new type
        crate::math::calc_table(&mut e.doc.els, t.def);
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r, c);
        }
    });
    wp.after_edit();
}

/// Table Edit, 2 Format, Number Type (of a cell or column) and 6 Options,
/// Number Type (of the table).  Exit returns to where it was called.
fn num_type_screen(scope: NumScope, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    use crate::formula::{CURRENCIES, DATE_FORMATS, typed};
    use crate::menus::{Edit, Form, Item};
    use std::rc::Rc;
    // what the screen shows: the type that counts
    let cur = move |wp: &Wp| {
        let (own, below) = cur_num(wp, scope);
        own.or(below).unwrap_or_default()
    };
    let yes = |b: bool| if b { "Yes".to_string() } else { "No".to_string() };
    let unset = match scope {
        NumScope::Cell => "Use Column",
        NumScope::Column => "Use Table",
        NumScope::Table => "None",
    };
    let items = vec![
        Item {
            key: '1',
            labels: vec!["~Type", "    Example"],
            value: Rc::new(move |wp| {
                let f = cur(wp);
                vec![num_type_name(wp, scope), format!("{}   {}", typed(1234.567, &f), typed(-1234.567, &f))]
            }),
            edit: Edit::Sub(Rc::new(move |_| {
                let mut rows: Vec<(String, String)> = NumKind::ALL
                    .iter()
                    .map(|k| {
                        let f = CellNum::of(*k);
                        (k.name().to_string(), if *k == NumKind::Text { "what is typed stays as it is".into() } else { format!("{}   {}", typed(1234.567, &f), typed(-1234.567, &f)) })
                    })
                    .collect();
                rows.push((unset.to_string(), "no number type of its own".into()));
                crate::math::pick_list("Number Type", "Enter chooses the type, with the options it starts with", rows, move |wp, k| {
                    let kind = NumKind::ALL.get(k).copied();
                    change_num(wp, scope, from, |_| kind.map(CellNum::of));
                    None
                })
            })),
        },
        Item {
            key: '2',
            labels: vec!["~Digits After Decimal"],
            value: Rc::new(move |wp| vec![cur(wp).digits.to_string()]),
            edit: Edit::Fields(Rc::new(move |wp, vals| {
                if let Some(n) = vals.first().and_then(|s| s.trim().parse::<u8>().ok()) {
                    change_num(wp, scope, from, |mut f| {
                        f.digits = n.min(15);
                        Some(f)
                    });
                }
            })),
        },
        Item {
            key: '3',
            labels: vec!["Use ~Commas"],
            value: Rc::new(move |wp| vec![yes(cur(wp).commas)]),
            edit: Edit::YesNo(Rc::new(move |wp, y| {
                change_num(wp, scope, from, |mut f| {
                    f.commas = y;
                    Some(f)
                })
            })),
        },
        Item {
            key: '4',
            labels: vec!["~Negative Numbers"],
            value: Rc::new(move |wp| vec![["Minus Sign", "Parentheses", "CR/DR"][cur(wp).neg as usize].into()]),
            edit: Edit::Choice(
                vec!["Minus Sign", "Parentheses", "CR/DR"],
                Rc::new(move |wp, k| {
                    change_num(wp, scope, from, |mut f| {
                        f.neg = [NegStyle::Minus, NegStyle::Paren, NegStyle::CrDr][k.min(2)];
                        Some(f)
                    });
                    // (6.x has no Display Negative Results of its own: the
                    // table's negative numbers set it for the cells without
                    // a number type, as 5.1 documents have it)
                    if crate::dlg::on() && scope == NumScope::Table && cur_opt(wp).neg_paren != (k == 1) {
                        change_opt(wp, |o| o.neg_paren = k == 1);
                    }
                }),
            ),
        },
        Item {
            key: '5',
            labels: vec!["Currency ~Symbol"],
            value: Rc::new(move |wp| {
                let f = cur(wp);
                vec![match (f.cur_on, f.cur_align) {
                    (false, _) => "No".into(),
                    (true, false) => "Yes".to_string(),
                    (true, true) => "Yes, before the sign".to_string(),
                }]
            }),
            edit: Edit::Choice(
                vec!["No", "Yes", "Before the Sign"],
                Rc::new(move |wp, k| {
                    change_num(wp, scope, from, |mut f| {
                        (f.cur_on, f.cur_align) = (k > 0, k == 2);
                        Some(f)
                    })
                }),
            ),
        },
        Item {
            key: '6',
            labels: vec!["~Which Symbol"],
            value: Rc::new(move |wp| {
                let c = CURRENCIES.get(cur(wp).currency as usize).unwrap_or(&CURRENCIES[0]);
                vec![format!("{}  {}", c.1, c.0)]
            }),
            edit: Edit::Sub(Rc::new(move |_| {
                let rows = CURRENCIES.iter().map(|c| (c.1.to_string(), c.0.to_string())).collect();
                crate::math::pick_list("Currency Symbol", "Enter chooses the symbol and switches it on", rows, move |wp, k| {
                    change_num(wp, scope, from, |mut f| {
                        (f.currency, f.cur_on) = (k as u8, true);
                        Some(f)
                    });
                    None
                })
            })),
        },
        Item {
            key: '7',
            labels: vec!["Date ~Format"],
            value: Rc::new(move |wp| vec![DATE_FORMATS.get(cur(wp).date as usize).unwrap_or(&DATE_FORMATS[0]).to_string()]),
            edit: Edit::Sub(Rc::new(move |_| {
                let rows = DATE_FORMATS.iter().map(|d| (d.to_string(), String::new())).collect();
                crate::math::pick_list("Date Format", "Enter chooses the format; the number type becomes Date", rows, move |wp, k| {
                    change_num(wp, scope, from, |f| Some(CellNum { date: k as u8, round: f.round, ..CellNum::of(NumKind::Date) }));
                    None
                })
            })),
        },
        Item {
            key: '8',
            labels: vec!["~Round for Calculation"],
            value: Rc::new(move |wp| vec![yes(cur(wp).round)]),
            edit: Edit::YesNo(Rc::new(move |wp, y| {
                change_num(wp, scope, from, |mut f| {
                    f.round = y;
                    Some(f)
                })
            })),
        },
    ];
    let title = match (scope, from) {
        (NumScope::Cell, Some(_)) => "Number Type: Block of Cells",
        (NumScope::Cell, None) => "Number Type: Cell",
        (NumScope::Column, _) => "Number Type: Column",
        (NumScope::Table, _) => "Number Type: Table",
    };
    Box::new(TableOptions { form: Form::new(title, items) })
}

impl TableEdit {
    fn with_table<R>(wp: &mut Wp, f: impl FnOnce(&mut Editor, Table, usize, usize) -> R) -> Option<R> {
        let e = wp.ed();
        let t = table_at(&e.doc.els, e.cursor)?;
        let (r, c) = t.locate(e.cursor)?;
        Some(f(e, t, r, c))
    }
}

pub(crate) fn set_cols(e: &mut Editor, t: &Table, cols: Vec<i32>) {
    e.snapshot();
    e.doc.els[t.def] = El::Code(Code::TblDef { cols });
    e.modified = true;
    e.relayout();
}

fn insert_rows(wp: &mut Wp, n: usize) {
    insert_rows_at(wp, n, false)
}

/// `n` rows before the row of the cursor, or after it (the Insert box of
/// 6.x).  They take the settings of the cells of the cursor's row (lines,
/// fill, attributes, justification…), not their text, as in 5.1 and 6.2;
/// the cursor goes to its column in the first new row.
pub(crate) fn insert_rows_at(wp: &mut Wp, n: usize, after: bool) {
    let rows = TableEdit::with_table(wp, |_, t, _, _| t.rows.len()).unwrap_or(0);
    if !size_ok(wp, 0, rows.saturating_add(n)) {
        return;
    }
    TableEdit::with_table(wp, |e, t, r, c| {
        e.snapshot();
        let at = if after { t.row_codes.get(r + 1).copied().unwrap_or(t.off) } else { t.row_codes[r] };
        let incoming = justs_at(e, &[at])[0];
        let cells = row_pattern(e, &t, r, n, after);
        let r = r + usize::from(after);
        joins_grow(&mut e.doc.els, &t, r, n, true);
        // (formulas follow their cells)
        tblops::shift(&mut e.doc.els, t.def, tblops::Shift::Rows { at: r, n: n as isize });
        put_cells(&mut e.doc.els, at, incoming, cells);
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r, c);
        }
    });
}

fn insert_cols(wp: &mut Wp, n: usize) {
    insert_cols_at(wp, n, false)
}

/// `n` columns before the column of the cursor, or after it (the Insert
/// box of 6.x).  Every new cell takes the settings of the cell of the
/// cursor's column in its row, the new columns those of that column.
pub(crate) fn insert_cols_at(wp: &mut Wp, n: usize, after: bool) {
    let cols = TableEdit::with_table(wp, |_, t, _, _| t.cols.len()).unwrap_or(0);
    if !size_ok(wp, cols.saturating_add(n), 0) {
        return;
    }
    TableEdit::with_table(wp, |e, t, r, old| {
        e.snapshot();
        let mut cols = t.cols.clone();
        // The new columns are as wide as the cursor's column where the
        // table still fits between the margins; else they share its width
        // (5.1 and 6.2 do both)
        let fs = e.format_state_at(t.def);
        let room = match opt_at(&e.doc.els, t.def).pos {
            TblPos::Set(x) => e.doc.init.page_width - fs.right - x,
            _ => e.doc.init.page_width - fs.left - fs.right,
        };
        // (5.1 shares the column's width also where the table would fit:
        // each new column halves the cursor's, see `halves`)
        let fits = crate::dlg::on() && cols.iter().sum::<i32>() + n as i32 * cols[old] <= room;
        let w = if fits { cols[old] } else { (cols[old] / (n as i32 + 1)).max(240) };
        let halved = (!crate::dlg::on()).then(|| halves(cols[old], n));
        // (the column the new ones stand in front of)
        let c = old + usize::from(after);
        // what the new cells of each row take: the cell of the cursor's
        // column (the settings of the column go into the first row)
        let end = |k: usize| t.row_codes.get(k + 1).copied().unwrap_or(t.off);
        let points: Vec<Option<usize>> = t.rows.iter().enumerate().map(|(k, row)| row.get(c).copied().or_else(|| (after && row.len() == c).then(|| end(k)))).collect();
        let srcs: Vec<Option<usize>> = t.rows.iter().map(|row| (old < row.len()).then_some(old)).collect();
        let (mut news, incoming) = col_pattern(e, &t, &srcs, &points, old, n, after);
        joins_grow(&mut e.doc.els, &t, c, n, false);
        tblops::shift(&mut e.doc.els, t.def, tblops::Shift::Cols { at: c, n: n as isize });
        for _ in 0..n {
            cols.insert(c, w);
        }
        if let Some(ws) = &halved {
            // (the new ones in front of the column: the smallest first)
            let (first, own) = if after { (old + 1, old) } else { (c, c + n) };
            cols[own] = ws[0];
            for (k, x) in ws[1..].iter().rev().enumerate() {
                cols[first + k] = *x;
            }
        } else if !fits {
            cols[if after { old } else { c + n }] = w;
        }
        // insert cells before column c in every row (from the end
        // backwards); behind the last column: at the end of the row
        for k in (0..t.rows.len()).rev() {
            if let Some(p) = points[k] {
                put_cells(&mut e.doc.els, p, incoming[k], std::mem::take(&mut news[k]));
            }
        }
        let def = t.def;
        e.doc.els[def] = El::Code(Code::TblDef { cols });
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, def) {
            goto_cell(e, &t, r, c);
        }
    });
}

/// `n` new cells for every row of a table, made after its cell `srcs[k]`
/// (none: plain cells), to go in front of it or (`after`) behind it at
/// `points[k]`; column `col` gives the settings of the column (into the
/// first row).  Also the justification in effect at each point.
fn col_pattern(e: &Editor, t: &Table, srcs: &[Option<usize>], points: &[Option<usize>], col: usize, n: usize, after: bool) -> (Vec<Vec<NewCell>>, Vec<Justify>) {
    let els = &e.doc.els;
    let starts: Vec<usize> = srcs.iter().enumerate().map(|(k, s)| s.map_or(0, |s| text_start(els, t, k, s))).collect();
    let froms: Vec<usize> = points.iter().map(|p| p.unwrap_or(0)).collect();
    let (justs, incoming) = (justs_at(e, &starts), justs_at(e, &froms));
    let colx = tblx::Info::of(els, t).col(col);
    let colnum = crate::math::NumTypes::of(els, t).cols.get(col).copied().flatten();
    let slots = t.slots(els);
    let mut news: Vec<Vec<NewCell>> = vec![];
    for (k, s) in srcs.iter().enumerate() {
        let mut codes = vec![];
        if let Some(s) = *s {
            codes = cell_codes(els, t, k, s);
            copy_sides(&mut codes, els, t, &slots, (false, s, k), after);
        }
        if k == 0 {
            if colx != tblx::ColX::default() {
                codes.push(El::Code(Code::TblX(tblx::TblX::Col(colx))));
            }
            if let Some(fmt) = colnum {
                codes.push(El::Code(Code::NumType { scope: NumScope::Column, fmt }));
            }
        }
        let just = if s.is_some() { justs[k] } else { incoming[k] };
        news.push((0..n).map(|_| NewCell { row: false, codes: codes.clone(), just }).collect());
    }
    (news, incoming)
}

/// Add `n` columns at the right edge (Table Edit, Size).
/// The widths a column of width `w` and `n` new ones get when 5.1 makes
/// room for them in it: each new column halves the one before it, so
/// the column keeps half, the first new one a quarter… and the last two
/// the same (sum: `w`).
fn halves(w: i32, n: usize) -> Vec<i32> {
    let mut v = vec![];
    let mut rest = w;
    for _ in 0..n {
        let h = rest / 2;
        v.push(rest - h);
        rest = h;
    }
    v.push(rest);
    v.into_iter().map(|x| x.max(240)).collect()
}

fn append_cols(wp: &mut Wp, n: usize) {
    TableEdit::with_table(wp, |e, t, _, _| {
        e.snapshot();
        let mut cols = t.cols.clone();
        // share the last column's width with the new ones (as real 5.1:
        // each new one takes half of the one before it)
        let last = cols.len() - 1;
        let ws = halves(cols[last], n);
        cols[last] = ws[0];
        cols.extend_from_slice(&ws[1..]);
        // new cells at the end of every row, with the settings of its
        // last cell (5.1: the rightmost column is the pattern)
        let points: Vec<Option<usize>> = (0..t.rows.len()).map(|k| Some(t.row_codes.get(k + 1).copied().unwrap_or(t.off))).collect();
        let srcs: Vec<Option<usize>> = t.rows.iter().map(|row| row.len().checked_sub(1)).collect();
        let (mut news, incoming) = col_pattern(e, &t, &srcs, &points, last, n, true);
        // (from the last row backwards)
        for k in (0..t.rows.len()).rev() {
            if let Some(p) = points[k] {
                put_cells(&mut e.doc.els, p, incoming[k], std::mem::take(&mut news[k]));
            }
        }
        let def = t.def;
        e.doc.els[def] = El::Code(Code::TblDef { cols });
        e.modified = true;
        e.relayout();
        // (the cursor goes to the last new column, in the first row)
        if let Some(t) = parse(&e.doc.els, def) {
            let c = t.rows[0].len().saturating_sub(1);
            goto_cell(e, &t, 0, c);
        }
    });
}

const KEEP_ONE: &str = "ERROR: A table needs one row and one column — to remove the table, delete its [Tbl Def] code";

/// Rows or columns go: the joins they are in get shorter (measured on
/// 5.1).  The text is in the first row and column of a join: it goes with
/// them, and the join goes on, empty, over the cells that stay; one that
/// is left with a single cell is none.  Before the cells are taken out.
fn joins_shrink(els: &mut Vec<El>, t: &Table, rows: std::ops::Range<usize>, cols: std::ops::Range<usize>) {
    let mut puts: Vec<(usize, bool, Option<Code>)> = vec![];
    for (r, row) in t.slots(els).iter().enumerate() {
        for (c, s) in row.iter().enumerate() {
            let Slot::Anchor { cols: cs, rows: rs } = *s else { continue };
            let left = |gone: &std::ops::Range<usize>, at: usize, len: usize| len - gone.end.min(at + len).saturating_sub(gone.start.max(at));
            let (rl, cl) = (left(&rows, r, rs), left(&cols, c, cs));
            if (rl, cl) == (rs, cs) || rl * cl == 0 {
                continue;
            }
            let join = (rl * cl > 1).then(|| Code::Join { cols: cl.min(255) as u8, rows: rl.min(255) as u8 });
            let first = (if rows.contains(&r) { rows.end } else { r }, if cols.contains(&c) { cols.end } else { c });
            if first == (r, c) {
                if let Some((at, ..)) = t.join_of(els, r, c) {
                    puts.push((at, true, join));
                }
            } else if let Some(cell) = t.rows.get(first.0).and_then(|x| x.get(first.1)) {
                puts.push((cell + 1, false, join));
            }
        }
    }
    puts.sort_by(|x, y| y.0.cmp(&x.0));
    for (at, over, join) in puts {
        els.splice(at..at + usize::from(over), join.map(El::Code));
    }
}

/// `n` rows or columns come in front of row or column `at`: a join that
/// has cells on both sides takes them in (measured on 5.1).
fn joins_grow(els: &mut [El], t: &Table, at: usize, n: usize, by_rows: bool) {
    for (r, row) in t.slots(els).iter().enumerate() {
        for (c, s) in row.iter().enumerate() {
            let Slot::Anchor { cols: cs, rows: rs } = *s else { continue };
            let (from, len) = if by_rows { (r, rs) } else { (c, cs) };
            if from < at && at < from + len {
                if let Some((k, ..)) = t.join_of(els, r, c) {
                    let more = (len + n).min(255) as u8;
                    let (cols, rows) = if by_rows { (cs.min(255) as u8, more) } else { (more, rs.min(255) as u8) };
                    els[k] = El::Code(Code::Join { cols, rows });
                }
            }
        }
    }
}

pub(crate) fn delete_rows(wp: &mut Wp, n: usize) {
    let refused = TableEdit::with_table(wp, |e, t, r, _| {
        // as many as there are from this row down, but not the whole table
        let n = n.min(t.rows.len() - r);
        if t.rows.len() <= n {
            return true;
        }
        e.snapshot();
        crate::math::keep_types(&mut e.doc.els, t.def, r..r + n, 0..0);
        tblx::keep(&mut e.doc.els, t.def, r..r + n, 0..0);
        // (a table that no longer reads: the text may have changed, the editor is told)
        let Some(t) = parse(&e.doc.els, t.def) else {
            e.dirty();
            return false;
        };
        joins_shrink(&mut e.doc.els, &t, r..r + n, 0..0);
        let Some(t) = parse(&e.doc.els, t.def) else {
            e.dirty();
            return false;
        };
        let a = t.row_codes[r];
        let b = t.row_codes.get(r + n).copied().unwrap_or(t.off);
        let removed: Vec<El> = e.doc.els.drain(a..b).collect();
        e.undelete.insert(0, removed);
        e.undelete.truncate(3);
        tblops::shift(&mut e.doc.els, t.def, tblops::Shift::Rows { at: r, n: -(n as isize) });
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r.min(t.rows.len() - 1), 0);
        }
        false
    });
    if refused == Some(true) {
        wp.flash(KEEP_ONE);
    }
}

pub(crate) fn delete_cols(wp: &mut Wp, n: usize) {
    let refused = TableEdit::with_table(wp, |e, t, r, c| {
        let n = n.min(t.cols.len() - c);
        if t.cols.len() <= n {
            return true;
        }
        e.snapshot();
        let def = t.def;
        crate::math::keep_types(&mut e.doc.els, def, 0..0, c..c + n);
        tblx::keep(&mut e.doc.els, def, 0..0, c..c + n);
        // (a table that no longer reads: the text may have changed, the editor is told)
        let Some(t) = parse(&e.doc.els, def) else {
            e.dirty();
            return false;
        };
        joins_shrink(&mut e.doc.els, &t, 0..0, c..c + n);
        let Some(t) = parse(&e.doc.els, def) else {
            e.dirty();
            return false;
        };
        // remove cells c..c+n in every row, from the end backwards
        let mut ranges: Vec<(usize, usize)> = vec![];
        for (ri, row) in t.rows.iter().enumerate() {
            if c < row.len() {
                let a = row[c];
                let last = (c + n - 1).min(row.len() - 1);
                let (_, b) = t.cell_range(&e.doc.els, ri, last);
                ranges.push((a, b));
            }
        }
        ranges.sort_unstable_by(|x, y| y.0.cmp(&x.0));
        let fixed: Vec<bool> = (0..t.cols.len()).filter(|k| !(c..c + n).contains(k)).map(|k| tblx::Info::of(&e.doc.els, &t).col(k).fixed).collect();
        for (a, b) in ranges {
            e.doc.els.drain(a..b);
        }
        let mut cols = t.cols.clone();
        let freed: i32 = cols.drain(c..c + n).sum();
        // (the last column that is not of fixed width takes the room)
        let k = fixed.iter().rposition(|f| !f).unwrap_or(cols.len().saturating_sub(1));
        if let Some(last) = cols.get_mut(k) {
            *last += freed;
        }
        e.doc.els[def] = El::Code(Code::TblDef { cols });
        tblops::shift(&mut e.doc.els, def, tblops::Shift::Cols { at: c, n: -(n as isize) });
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, def) {
            goto_cell(e, &t, r, c.min(t.cols.len() - 1));
        }
        false
    });
    if refused == Some(true) {
        wp.flash(KEEP_ONE);
    }
}

/// Table Edit, 1 Size: the table gets `n` rows (`k` 0) or columns; they
/// are added or removed at its end.
fn resize(wp: &mut Wp, k: usize, n: usize) -> Option<()> {
    let (rows, cols) = TableEdit::with_table(wp, |_, t, _, _| (t.rows.len(), t.cols.len()))?;
    // (5.1 says so and the table stays as it is; one read from a file
    // with more may get fewer)
    let grows = if k == 1 { n > cols } else { n > rows };
    if grows && !size_ok(wp, if k == 1 { n } else { 0 }, if k == 0 { n } else { 0 }) {
        return None;
    }
    if k == 0 {
        TableEdit::with_table(wp, |e, t, _, _| goto_cell(e, &t, t.rows.len() - 1, 0));
        if n > rows {
            // append rows after the last one, with the settings of its
            // cells (5.1: the last row is the pattern); the cursor goes
            // into the last new one, column A (as real 5.1)
            TableEdit::with_table(wp, |e, t, _, _| {
                let last = t.rows.len() - 1;
                let at = t.off.min(e.doc.els.len());
                let incoming = justs_at(e, &[at])[0];
                let cells = row_pattern(e, &t, last, n - rows, true);
                e.snapshot();
                put_cells(&mut e.doc.els, at, incoming, cells);
                e.modified = true;
                e.relayout();
                if let Some(t) = parse(&e.doc.els, t.def) {
                    goto_cell(e, &t, t.rows.len() - 1, 0);
                }
            });
        } else if n < rows {
            TableEdit::with_table(wp, |e, t, _, _| goto_cell(e, &t, n, 0));
            delete_rows(wp, rows - n);
        }
    } else if n > cols {
        append_cols(wp, n - cols);
    } else if n < cols {
        TableEdit::with_table(wp, |e, t, r, _| goto_cell(e, &t, r, n));
        delete_cols(wp, cols - n);
    }
    wp.after_edit();
    Some(())
}

/// Table Edit, 2 Format: justification of the cell (`scope` 0), of
/// every cell of the column (1) or of the table (2: 6.x, Table Format).
/// With Block on (`from`) all the cells, or all the columns, from there
/// to the cursor.
pub(crate) fn justify_cells(wp: &mut Wp, scope: usize, from: Option<(usize, usize)>, j: Justify) {
    TableEdit::with_table(wp, |e, t, r, c| {
        e.snapshot();
        let slots = t.slots(&e.doc.els);
        let (r0, r1, c0, c1) = area(&t, &slots, from.unwrap_or((r, c)), (r, c));
        let targets: Vec<(usize, usize)> = if scope == 0 {
            // (not the cells hidden under a joined one)
            (r0..=r1).flat_map(|rr| (c0..=c1).map(move |cc| (rr, cc))).filter(|&(rr, cc)| (rr, cc) == (r, c) || slots[rr].get(cc).is_some_and(|s| !matches!(s, Slot::Covered { .. }))).collect()
        } else if scope == 2 {
            (0..t.rows.len()).flat_map(|rr| (0..t.rows[rr].len()).map(move |cc| (rr, cc))).collect()
        } else {
            // (5.1: the cells of the column that have a justification of
            // their own keep it; the others follow the column)
            let info = tblx::Info::of(&e.doc.els, &t);
            let outside = e.format_state_at(t.def).just;
            let cols = if from.is_some() { c0..=c1 } else { c..=c };
            cols.flat_map(|c| {
                // (none set: the justification in force at the table, which a
                // cell without a code of its own has; checked on 5.1)
                let col = info.col(c).just.unwrap_or(outside);
                let e = &*e;
                let t = &t;
                (0..t.rows.len()).filter(move |&rr| c < t.rows[rr].len()).filter(move |&rr| {
                    let (a, b) = t.cell_range(&e.doc.els, rr, c);
                    e.format_state_at(a + table_move::lead(&e.doc.els[a..b])).just == col
                }).map(move |rr| (rr, c))
            }).collect()
        };
        // [Just:x] at the start of each cell, and the
        // justification that was in effect again where
        // the next cell (or the text after the table)
        // starts, so it stays in this cell (back to front)
        let mut spans: Vec<(usize, usize)> = targets
            .iter()
            .map(|&(rr, cc)| {
                let (s, end) = t.cell_range(&e.doc.els, rr, cc);
                // first place after the codes that end the cell
                // ([Cell], [Row][Cell] or [Tbl Off])
                let mut after = (end + 1).min(e.doc.els.len());
                if matches!(e.doc.els.get(end), Some(El::Code(Code::Row))) && matches!(e.doc.els.get(after), Some(El::Code(Code::Cell))) {
                    after += 1;
                }
                (s, after)
            })
            .collect();
        spans.sort_unstable_by(|a, b| b.0.cmp(&a.0));
        for (s, after) in spans {
            // (the [Just] of a cell is among the codes at its start)
            let lead_just = |els: &[El], from: usize| {
                (from..els.len()).take_while(|&k| matches!(&els[k], El::Code(c) if !matches!(c, Code::Cell | Code::Row | Code::TblOff | Code::HRt | Code::Tab))).find(|&k| matches!(els[k], El::Code(Code::Just(_))))
            };
            // what was in effect in this cell: its own code (which may be
            // the one that ends the justification of the cell before), else
            // what reaches it
            let before = match lead_just(&e.doc.els, s).map(|k| &e.doc.els[k]) {
                Some(El::Code(Code::Just(x))) => *x,
                _ => e.format_state_at(s).just,
            };
            if lead_just(&e.doc.els, after).is_none() {
                e.doc.els.insert(after, El::Code(Code::Just(before)));
            }
            match lead_just(&e.doc.els, s) {
                Some(k) => e.doc.els[k] = El::Code(Code::Just(j)),
                None => e.doc.els.insert(s, El::Code(Code::Just(j))),
            }
        }
        // the column (the table: every column) has this justification now
        if let (true, Some(t)) = (scope != 0, parse(&e.doc.els, t.def)) {
            let info = tblx::Info::of(&e.doc.els, &t);
            let cols: Vec<usize> = match (scope, from) {
                (1, None) => vec![c],
                (1, Some(_)) => (c0..=c1).collect(),
                _ => (0..t.cols.len()).collect(),
            };
            let xs: Vec<(usize, tblx::ColX)> = cols.into_iter().map(|cc| (cc, tblx::ColX { just: Some(j), ..info.col(cc) })).collect();
            tblx::write(&mut e.doc.els, t.def, &[], &xs, &[], &[]);
        }
        e.modified = true;
        e.relayout();
        if let Some(t) = parse(&e.doc.els, t.def) {
            goto_cell(e, &t, r, c);
        }
    });
    wp.after_edit();
}

impl TableEdit {
    /// The keys of Table Edit in 5.1, and what both interfaces share.
    fn input51(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.format = false;
        if let Some(out) = self.navigate(wp, i) {
            return out;
        }
        match i {
            // after Move or Copy: Enter retrieves at the cursor
            Input::Func(Func::Enter) if self.pending.get().is_some() => {
                if let Some(part) = self.pending.take() {
                    retrieve(wp, part);
                    wp.after_edit();
                }
            }
            Input::Func(Func::Cancel) if self.pending.get().is_some() => self.pending.set(None),
            Input::Func(Func::Cancel) if self.block.is_some() => {
                self.block = None;
                wp.ed().block_anchor = None;
            }
            Input::Func(Func::Exit) | Input::Func(Func::ColumnsTable) | Input::Func(Func::Cancel) => {
                wp.ed().block_anchor = None;
                return Outcome::Close;
            }
            // Move: a block of cells, rows or columns (with Block on: all
            // it reaches) are moved, copied or deleted; Retrieve puts the
            // last ones back at the cursor
            Input::Func(Func::Move) => {
                let from = self.block.take();
                wp.ed().block_anchor = None;
                self.pending.set(None);
                let pending = self.pending.clone();
                // (6.x has the single cell as a choice of its own)
                let boxes = crate::dlg::on();
                let items: &[&str] = if boxes { &["~Block", "~Row", "C~olumn", "~Cell", "R~etrieve"] } else { &["~Block", "~Row", "~Column", "R~etrieve"] };
                return Outcome::Push(
                    MenuLine::new(items, move |_wp, k| {
                        if k == if boxes { 4 } else { 3 } {
                            return Some(MenuLine::new(&["~Block", "~Row", "~Column"], |wp, k| {
                                retrieve(wp, PARTS[k.min(2)]);
                                wp.after_edit();
                                None
                            })
                            .prefix("Retrieve: ") as Box<dyn Screen>);
                        }
                        let (part, from) = if k == 3 { (Part::Block, None) } else { (PARTS[k], from) };
                        Some(MenuLine::new(&["~Move", "~Copy", "~Delete"], move |wp, act| {
                            if move_copy(wp, part, act, from) && act < 2 {
                                pending.set(Some(part));
                            }
                            wp.after_edit();
                            None
                        })
                        .title62(["Block", "Row", "Column"][part as usize]) as Box<dyn Screen>)
                    })
                    .prefix("Move: ")
                    .keys62("1234R"),
                );
            }
            // Block on/off: mark cells for Join
            Input::Func(Func::Block) => {
                if self.block.take().is_some() {
                    wp.ed().block_anchor = None;
                } else {
                    self.block = TableEdit::with_table(wp, |e, t, r, c| {
                        e.block_anchor = Some(t.cell_range(&e.doc.els, r, c).0);
                        (r, c)
                    });
                }
            }
            Input::Char('7') | Input::Char('j') | Input::Char('J') => {
                let Some(from) = self.block.take() else {
                    wp.flash("Block the cells first: Alt-F4, move to the last cell, then 7 Join");
                    return Outcome::Keep;
                };
                wp.ed().block_anchor = None;
                let Some(to) = TableEdit::with_table(wp, |_, _, r, c| (r, c)) else { return Outcome::Keep };
                return Outcome::Push(YesNo::new("Join cells?", false, move |wp, yes| {
                    if yes {
                        join_cells(wp, from, to);
                        wp.after_edit();
                    }
                    None
                }));
            }
            Input::Char('8') | Input::Char('p') | Input::Char('P') => {
                return Outcome::Push(if crate::dlg::on() { table62::split_box(wp) } else { tblcells::split_menu51() });
            }
            Input::Func(Func::Up) => tblnav::move_cell(wp, -1, 0),
            Input::Func(Func::Down) => tblnav::move_cell(wp, 1, 0),
            Input::Func(Func::Left) | Input::Func(Func::MarRel) => tblnav::move_cell(wp, 0, -1),
            Input::Func(Func::Right) | Input::Func(Func::Tab) => tblnav::move_cell(wp, 0, 1),
            Input::Func(Func::WordLeft) | Input::Func(Func::WordRight) => {
                let grow = matches!(i, Input::Func(Func::WordRight));
                tblx::set_width(wp, |_, t, c| t.cols[c] + if grow { 120 } else { -120 });
            }
            // (6.x: a box that also asks before or after the cursor)
            Input::Func(Func::Typeover) if crate::dlg::on() => return Outcome::Push(table62::insert_box()),
            Input::Func(Func::Typeover) => {
                return Outcome::Push(MenuLine::new(&["~Rows", "~Columns"], |_wp, k| {
                    let label = if k == 0 { "Number of Rows:" } else { "Number of Columns:" };
                    Some(Prompt::new(label, "1", move |wp, s| {
                        let n: usize = s?.trim().parse().ok().filter(|n| *n >= 1)?;
                        if k == 0 { insert_rows(wp, n) } else { insert_cols(wp, n) }
                        wp.after_edit();
                        None
                    }) as Box<dyn Screen>)
                }).prefix("Insert: ").keys62("21"));
            }
            Input::Func(Func::Del) => {
                return Outcome::Push(MenuLine::new(&["~Rows", "~Columns"], |_wp, k| {
                    let label = if k == 0 { "Number of Rows:" } else { "Number of Columns:" };
                    Some(Prompt::new(label, "1", move |wp, s| {
                        let n: usize = s?.trim().parse().ok().filter(|n| *n >= 1)?;
                        if k == 0 { delete_rows(wp, n) } else { delete_cols(wp, n) }
                        wp.after_edit();
                        None
                    }) as Box<dyn Screen>)
                }).prefix("Delete: ").keys62("21"));
            }
            Input::Char('1') | Input::Char('s') | Input::Char('S') => {
                // (behind the size of 5.1: the whole table joined with the
                // next one, or split in front of the row of the cursor)
                return Outcome::Push(MenuLine::new(&["~Rows", "~Columns", "~Join with Next Table", "~Split Table Here"], |wp, k| {
                    if k >= 2 {
                        tblops::join_or_split(wp, k == 3);
                        return None;
                    }
                    let cur = TableEdit::with_table(wp, |_, t, _, _| (t.rows.len(), t.cols.len())).unwrap_or((1, 1));
                    let (label, v) = if k == 0 { ("Number of Rows:", cur.0) } else { ("Number of Columns:", cur.1) };
                    Some(Prompt::new(label, &v.to_string(), move |wp, s| {
                        let n: usize = s?.trim().parse().ok().filter(|n| *n >= 1)?;
                        resize(wp, k, n);
                        None
                    }) as Box<dyn Screen>)
                }).prefix("Table Size: "));
            }
            Input::Char('2') | Input::Char('f') | Input::Char('F') => {
                // (the block ends with the menu; the cell settings work on it)
                let from = self.block.take();
                wp.ed().block_anchor = None;
                self.format = true;
                return Outcome::Push(tblui::format51(from));
            }
            Input::Char('3') | Input::Char('l') | Input::Char('L') => {
                // (the block ends with the menu, as with Join)
                let from = self.block.take();
                wp.ed().block_anchor = None;
                // (6.x: the box Table Lines, with Fill and the darkness of the fill)
                let boxes = crate::dlg::on();
                let items: &[&str] = if boxes { &["~Default Line...", "Bord~er/Fill...", "~Left...", "~Right...", "~Top...", "~Bottom...", "~Inside...", "~Outside...", "~All...", "~Fill..."] } else { &["~Left", "~Right", "~Top", "~Bottom", "~Inside", "~Outside", "~All", "~Shade"] };
                return Outcome::Push(MenuLine::new(items, move |wp, k| {
                    // (6.x: 1 and 2 are for the entire table, tbllook.rs)
                    let k = match (boxes, k) {
                        (true, 0) => return Some(crate::tbllook::default_line_screen(wp)),
                        (true, 1) => return Some(crate::tbllook::border_fill_screen(wp)),
                        (true, k) => k - 2,
                        (false, k) => k,
                    };
                    if k == 7 {
                        // (behind them: a fill with colours, a pattern or a gradient)
                        let items: &[&str] = if boxes { &["~On", "O~ff", "~Gray Shading (% of black)", "~Fill Style..."] } else { &["~On", "O~ff", "Fill ~Style..."] };
                        return Some(MenuLine::new(items, move |wp, on| {
                            if on == if boxes { 3 } else { 2 } {
                                let cur = tblx::cur_info(wp).and_then(|(n, r, c)| n.look(r, c).fill).unwrap_or(crate::linefill::Fill::gray(cur_opt(wp).gray));
                                return Some(crate::linefill_ui::fill_screen(wp, "Fill Style", cur, std::rc::Rc::new(move |wp, f| {
                                    set_lines(wp, from, Which::All, None, !f.is_none(), None, Some(f));
                                    wp.after_edit();
                                })));
                            }
                            if on == 2 {
                                return Some(Prompt::new("Gray Shading (% of black):", &cur_opt(wp).gray.to_string(), |wp, s| {
                                    let g: u32 = s?.trim().trim_end_matches('%').trim().parse().ok()?;
                                    change_opt(wp, |o| o.gray = g.min(100) as u8);
                                    wp.after_edit();
                                    None
                                }) as Box<dyn Screen>);
                            }
                            set_lines(wp, from, Which::All, None, on == 0, None, None);
                            wp.after_edit();
                            None
                        }).prefix("Shade: ").title62("Fill") as Box<dyn Screen>);
                    }
                    // (behind the seven of 5.1: every line style, and a colour)
                    Some(MenuLine::new(&["~None", "~Single", "~Double", "D~ashed", "D~otted", "~Thick", "~Extra Thick", "~More..."], move |wp, s| {
                        if s == 7 {
                            return Some(crate::linefill_ui::pen_screen(wp, "Line", crate::linefill::Pen::default(), std::rc::Rc::new(move |wp, pen| {
                                use crate::linefill as lf;
                                // the nearest of the seven, for where colours are not known
                                let near = match pen.style {
                                    0..=6 => LineStyle::from_index(pen.style as usize).unwrap_or_default(),
                                    lf::THIN_THICK | lf::THICK_THIN => LineStyle::Double,
                                    _ => LineStyle::Single,
                                };
                                let special = pen.color.is_some() || pen.style > lf::EXTRA_THICK;
                                set_lines(wp, from, WHICH[k], Some(near), false, special.then_some(pen), None);
                                wp.after_edit();
                            })));
                        }
                        set_lines(wp, from, WHICH[k], LineStyle::from_index(s), false, None, None);
                        wp.after_edit();
                        None
                    }).title62("Line Styles") as Box<dyn Screen>)
                }).prefix("Lines: ").title62("Table Lines").keys62("12345678AF"));
            }
            Input::Char('4') | Input::Char('h') | Input::Char('H') => {
                let cur = cur_opt(wp).header_rows;
                return Outcome::Push(Prompt::new("Number of header rows:", &cur.to_string(), |wp, s| {
                    let n: u16 = s?.trim().parse().ok()?;
                    let rows = TableEdit::with_table(wp, |_, t, _, _| t.rows.len())?;
                    change_opt(wp, |o| o.header_rows = n.min(rows as u16));
                    wp.after_edit();
                    None
                }));
            }
            Input::Char('6') | Input::Char('o') | Input::Char('O') => return Outcome::Push(table_options()),
            Input::Char('5') | Input::Char('m') | Input::Char('M') => {
                // (the block ends with the menu; Names and Fill work on it)
                let from = self.block.take();
                wp.ed().block_anchor = None;
                return Outcome::Push(crate::math::table_math_menu(from));
            }
            Input::Char(_) => {}
            _ => {}
        }
        Outcome::Keep
    }

    /// The bottom lines of Table Edit in 5.1.
    fn draw51(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let e = wp.ed_ref();
        let rows = g.rows;
        // (5.1, measured on 25 lines: the status line above a line of ═ and
        // the two lines of the menu; not on a very low screen)
        let own = rows >= wp.doc_top() + 10;
        let status_row = if own { rows - 4 } else { wp.status_row() };
        if own {
            wp.draw_status(g, status_row);
            g.fill_row(rows - 3, 0, g.cols, '═', st);
        }
        let addr = table_at(&e.doc.els, e.cursor)
            .and_then(|t| t.locate(e.cursor))
            .map(|(r, c)| tblnav::name51(&e.doc.els, e.cursor, r, c))
            .unwrap_or_default();
        // WP shows the table edit status at the status line position
        g.fill_row(status_row, 0, g.cols / 2, ' ', st);
        wp.press_line(g, status_row, "Table Edit:  Press Exit when done");
        if rows >= 3 {
            g.fill_row(rows - 2, 0, g.cols, ' ', st);
            g.fill_row(rows - 1, 0, g.cols, ' ', st);
            // (on a screen where the menu covers the status line, the
            // cell is shown at the end of the line above the menu)
            if self.block.is_some() || wp.ed_ref().cell_block.is_some() {
                // the cells from where Block started to the cursor are
                // what Lines and Join work on
                let c = g.text(0, rows - 2, "Block on", wp.theme.bold);
                g.text(c, rows - 2, "; move to the last cell, then 2 Format, 3 Lines, 5 Math or 7 Join", st);
            } else if let Some(l) = tblui::state51(wp).filter(|_| self.format && wp.screens.last().is_some_and(|s| s.kind() != self.kind())) {
                g.text(0, rows - 2, &l, st);
            } else if let Some(m) = &wp.message {
                // (the status line is covered: messages are shown here)
                g.text(0, rows - 2, m, st);
            } else if self.pending.get().is_some() {
                g.text(0, rows - 2, RETRIEVE_HINT, st);
            } else {
                g.text(0, rows - 2, "Ctrl-Arrows Column Widths; Ins Insert; Del Delete; Move Move/Copy;", st);
            }
            if status_row + 2 >= rows {
                g.text(g.cols.saturating_sub(addr.len() + 1), rows - 2, &addr, st);
            }
            const MENU: &str = "1 ~Size; 2 ~Format; 3 ~Lines; 4 ~Header; 5 ~Math; 6 ~Options; 7 ~Join; 8 S~plit: ";
            let c = g.text_menu(0, rows - 1, MENU, st, wp.theme.bold);
            // (a click on a choice takes it)
            let mut x = 0;
            for part in MENU.split_inclusive("; ") {
                let w = crate::dlg::width(part);
                if let Some(d) = part.chars().next() {
                    wp.hit(rows - 1, x, x + w.saturating_sub(2), crate::ui::HitAction::Input(Input::Char(d)));
                }
                x += w;
            }
            g.text(c, rows - 1, "0", wp.strong());
        }
    }
}

const RETRIEVE_HINT: &str = "Move cursor; press Enter to retrieve.";

impl Screen for TableEdit {
    fn hides_reveal(&self) -> bool {
        true
    }
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(298)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(b) = self.parked.take() {
            self.block = Some(b);
        }
        let out = if crate::dlg::on() { self.input_boxes(wp, i) } else { self.keep_block(wp, |s, wp| s.input51(wp, i)) };
        // (while a menu is open the block it was opened with stays marked)
        if !matches!(out, Outcome::Push(_)) || self.block.is_some() {
            wp.ed().cell_block = self.block;
        }
        out
    }
    fn mouse_at(&mut self, wp: &mut Wp, kind: crate::ui::MouseKind, col: usize, row: usize) -> bool {
        self.mouse(wp, kind, col, row);
        true
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 8 {
            self.draw62(wp, g);
        } else {
            self.draw51(wp, g);
        }
    }
}

impl TableEdit {
    fn input_boxes(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x interface: its own numbers and letters; Del and Move
        // open the boxes Delete and Move
        let out = match i {
            // Ctrl-Del, Ctrl-Ins: delete the row (asking first), insert one
            Input::Func(Func::Other(k @ (crate::keys::K62_CUT_PASTE | crate::keys::K62_COPY_PASTE))) if self.block.is_none() => {
                table_row_key(wp, *k == crate::keys::K62_CUT_PASTE);
                Outcome::Keep
            }
            Input::Char(ch) => self.input62(wp, ch.to_ascii_lowercase()),
            Input::Func(Func::Del) => self.input62(wp, 'd'),
            Input::Func(Func::Move) => self.input62(wp, 'm'),
            _ => self.keep_block(wp, |s, wp| s.input51(wp, i)),
        };
        table62::keep_clear(wp);
        out
    }
}

#[cfg(test)]
#[path = "tblx_tests.rs"]
mod tblx_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters() {
        assert_eq!(col_letter(0), "A");
        assert_eq!(col_letter(25), "Z");
        assert_eq!(col_letter(26), "AA");
    }
    #[test]
    fn structure() {
        let els = new_table(3, 2, 7200);
        let t = parse(&els, 0).unwrap();
        assert_eq!(t.rows.len(), 2);
        assert_eq!(t.rows[0].len(), 3);
        assert_eq!(t.off, els.len() - 1);
        let mut e = Editor::with_doc(Document::new(), None);
        e.doc.els = els;
        e.relayout();
        goto_cell(&mut e, &t, 1, 2);
        assert_eq!(t.locate(e.cursor), Some((1, 2)));
        // layout: top border, row 1, mid border, row 2, bottom border
        use crate::layout::VRow;
        let borders = e.layout.vrows.iter().filter(|v| matches!(v, VRow::Border { .. })).count();
        assert_eq!(borders, 3, "{:?}", e.layout.vrows);
        let text_rows = e.layout.vrows.iter().filter(|v| matches!(v, VRow::Lines(ls) if ls.len() == 3)).count();
        assert_eq!(text_rows, 2, "{:?}", e.layout.vrows);
    }

    // ---- regression tests from the table test pass (issue #1) ----

    fn codes(wp: &Wp) -> String {
        wp.ed_ref().doc.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(c) => crate::reveal::code_text(c),
        }).collect()
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    /// A 3×3 table a1…c3, cursor at the end of c3.
    fn table33() -> Wp {
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(Func::ColumnsTable));
        keys(&mut wp, "213");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "3");
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Exit));
        for (k, cell) in ["a1", "b1", "c1", "a2", "b2", "c2", "a3", "b3", "c3"].iter().enumerate() {
            if k > 0 {
                wp.input(Input::Func(Func::Tab));
            }
            keys(&mut wp, cell);
        }
        wp
    }

    fn f(wp: &mut Wp, func: Func) {
        wp.input(Input::Func(func));
    }

    #[test]
    fn left_and_right_stop_at_every_cell_edge() {
        let mut wp = table33();
        for _ in 0..3 {
            f(&mut wp, Func::Left);
        }
        keys(&mut wp, "L"); // end of b3, not inside it
        assert!(codes(&wp).contains("[Cell]b3L[Cell]c3"), "{}", codes(&wp));
        // from the end of a row, Right goes to the first cell of the next
        let mut wp = table33();
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Right);
        keys(&mut wp, "R");
        assert!(codes(&wp).contains("[Row][Cell]Ra3"), "{}", codes(&wp));
    }

    #[test]
    fn undo_takes_back_one_cell_at_a_time() {
        let mut wp = table33();
        wp.ed().undo();
        let c = codes(&wp);
        assert!(c.contains("[Cell]b3[Cell][Tbl Off]"), "{c}");
        wp.ed().undo();
        assert!(codes(&wp).contains("[Cell]a3[Cell][Cell][Tbl Off]"), "{}", codes(&wp));
    }

    /// Issue #20: in the 6.2 interface Tab in the last cell adds a row
    /// (Table Format, Auto Row Insert, on in a new table); in 5.1 it
    /// leaves the table.
    #[test]
    fn tab_in_the_last_cell_adds_a_row_in_6_2() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for page in [false, true] {
            crate::dlg::set(false);
            let mut wp = table33();
            if page {
                wp.settings.screen_view = "page".into();
            }
            // the cells of row 3 have lines, options and bold of their own
            let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
            let lines = CellFmt { shade: true, ..Default::default() };
            // (not locked: a locked cell takes no typing, in the new row too)
            let lock = CellOpt { ignore: true, ..Default::default() };
            let bold = tblx::TblX::Cell(tblx::CellX { attrs: Some(Attr::Bold.bit()), dec: None });
            let at = t.rows[2][0] + 1;
            wp.ed().doc.els.splice(at..at, [El::Code(Code::CellFmt(lines)), El::Code(Code::CellOpt(lock)), El::Code(Code::TblX(bold))]);
            wp.ed().relayout();
            wp.ed().cursor = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::TblOff))).unwrap();
            wp.ed().settle();
            let before = codes(&wp);
            crate::dlg::set(true);
            f(&mut wp, Func::Tab);
            keys(&mut wp, "a4");
            let c = codes(&wp);
            let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
            assert_eq!((t.rows.len(), t.rows[3].len()), (4, 3), "{c}");
            assert_eq!(t.locate(wp.ed_ref().cursor), Some((3, 0)), "{c}");
            // the new row has the settings of the row above, not its text
            let (s, e) = t.cell_range(&wp.ed_ref().doc.els, 3, 0);
            let els = &wp.ed_ref().doc.els[s..e];
            assert!(els.contains(&El::Code(Code::CellFmt(lines))) && els.contains(&El::Code(Code::CellOpt(lock))) && els.contains(&El::Code(Code::TblX(bold))), "{c}");
            assert!(c.contains("a4[Cell][Cell][Tbl Off]") && !c.contains("a3a4"), "{c}");
            // Undo: the typing, then the row
            wp.ed().undo();
            wp.ed().undo();
            assert_eq!(codes(&wp), before, "page mode {page}");
            // Auto Row Insert off (Table Format, R): Tab leaves the table
            change_opt(&mut wp, |o| o.no_auto_row = true);
            assert!(crate::reveal::code_text(&Code::TblOpt(opt_at(&wp.ed_ref().doc.els, t.def))).contains("No Auto Row"));
            wp.ed().cursor = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::TblOff))).unwrap();
            f(&mut wp, Func::Tab);
            assert!(table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_none());
            assert_eq!(parse(&wp.ed_ref().doc.els, t.def).unwrap().rows.len(), 3);
            // the 5.1 interface: Tab leaves the table as before
            crate::dlg::set(false);
            let mut wp = table33();
            f(&mut wp, Func::Tab);
            assert!(table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_none());
            assert_eq!(parse(&wp.ed_ref().doc.els, t.def).unwrap().rows.len(), 3);
        }
        crate::dlg::set(false);
    }

    #[test]
    fn deleting_part_of_a_table_keeps_its_structure() {
        let mut wp = table33();
        let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
        // from the middle of b2 to the middle of b3
        let from = t.rows[1][1] + 2;
        let to = t.rows[2][1] + 2;
        wp.ed().delete_range(from, to, true);
        let c = codes(&wp);
        assert!(c.ends_with("[Row][Cell]a2[Cell]b[Cell][Row][Cell][Cell]3[Cell]c3[Tbl Off]"), "{c}");
        // … and copying it gives text with tabs and returns
        let wp = table33();
        let got: String = copy_range(&wp.ed_ref().doc.els, from, to).iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(c) => crate::reveal::code_text(c),
        }).collect();
        assert_eq!(got, "2[Tab]c2[HRt]a3[Tab]b");
        // a whole table in the range goes as a whole
        let mut wp = table33();
        let n = wp.ed_ref().doc.els.len();
        wp.ed().delete_range(0, n, true);
        assert!(wp.ed_ref().doc.els.is_empty());
    }

    #[test]
    fn cell_justification_stays_in_its_cell() {
        let mut wp = table33();
        f(&mut wp, Func::Up);
        wp.input(Input::Func(Func::MarRel)); // Shift-Tab: b2
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "2cjr");
        f(&mut wp, Func::Exit);
        let c = codes(&wp);
        assert!(c.contains("[Cell][Just:Right]b2[Cell][Just:"), "{c}");
        assert!(!c.contains("[Just:Right]c2") && c.matches("[Just:Right]").count() == 1, "{c}");
    }

    /// A cell after a justified cell: what ends ITS justification is the
    /// justification of the text, not that of the cell before.
    #[test]
    fn justifying_the_cell_after_a_justified_cell_restores_the_text_justification() {
        let mut wp = table33();
        f(&mut wp, Func::Up);
        wp.input(Input::Func(Func::MarRel)); // b2
        let base = wp.ed_ref().format_state_at(0).just;
        justify_cells(&mut wp, 0, None, Justify::Center);
        f(&mut wp, Func::Tab); // c2
        justify_cells(&mut wp, 0, None, Justify::Right);
        let c = codes(&wp);
        assert!(c.contains(&format!("[Just:Center]b2[Cell][Just:Right]c2[Row][Cell][Just:{}]a3", base.name())), "{c}");
        // … and justifying the first of the two again changes only its code
        wp.input(Input::Func(Func::MarRel));
        justify_cells(&mut wp, 0, None, Justify::Full);
        let c = codes(&wp);
        assert!(c.contains(&format!("[Just:Full]b2[Cell][Just:Right]c2[Row][Cell][Just:{}]a3", base.name())), "{c}");
    }

    #[test]
    fn size_adds_columns_at_the_right_and_delete_is_clamped() {
        let mut wp = table33();
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "1c5");
        f(&mut wp, Func::Enter);
        let c = codes(&wp);
        assert!(c.contains("[Cell]a1[Cell]b1[Cell]c1[Cell][Cell][Row]"), "{c}");
        // deleting more rows than there are below: down to the last row,
        // and one Ctrl-Z brings them back
        let mut wp = table33();
        f(&mut wp, Func::Up);
        f(&mut wp, Func::ColumnsTable);
        f(&mut wp, Func::Del);
        keys(&mut wp, "r9");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        assert!(codes(&wp).ends_with("[Cell]c1[Tbl Off]"), "{}", codes(&wp));
        wp.ed().undo();
        assert!(codes(&wp).ends_with("[Cell]c3[Tbl Off]"), "{}", codes(&wp));
        // the whole table can't be deleted this way
        let mut wp = table33();
        f(&mut wp, Func::ColumnsTable);
        wp.ed().cursor = 3; // cell a1
        f(&mut wp, Func::Del);
        keys(&mut wp, "r3");
        f(&mut wp, Func::Enter);
        assert!(wp.message.as_deref().unwrap_or("").starts_with("ERROR"), "{:?}", wp.message);
    }

    #[test]
    fn plain_text_separates_cells_and_rows() {
        let wp = table33();
        let d = &wp.ed_ref().doc;
        assert_eq!(d.plain_text(0, d.len()), "a1\tb1\tc1\na2\tb2\tc2\na3\tb3\tc3\n");
    }

    #[test]
    fn join_and_split() {
        let mut wp = table33();
        // A1:B1 → one cell holding both texts
        f(&mut wp, Func::ColumnsTable);
        wp.ed().cursor = 3;
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        let c = codes(&wp);
        assert!(c.contains("[Row][Cell][Join:2x1]a1[TAB]b1[Cell][Cell]c1[Row]"), "{c}");
        let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
        let s = t.slots(&wp.ed_ref().doc.els);
        assert_eq!(s[0], vec![Slot::Anchor { cols: 2, rows: 1 }, Slot::Covered { r: 0, c: 0 }, Slot::Normal]);
        // Right in Table Edit goes to C1, not into the hidden cell
        f(&mut wp, Func::Right);
        assert_eq!(t.locate(wp.ed_ref().cursor), Some((0, 2)));
        f(&mut wp, Func::Left);
        assert_eq!(t.locate(wp.ed_ref().cursor), Some((0, 0)));
        f(&mut wp, Func::Exit);
        // Tab and the arrow keys skip the hidden cell too
        f(&mut wp, Func::Tab);
        assert_eq!(t.locate(wp.ed_ref().cursor), Some((0, 2)));
        f(&mut wp, Func::Left);
        keys(&mut wp, "!");
        assert!(codes(&wp).contains("a1[TAB]b1![Cell][Cell]c1"), "{}", codes(&wp));
        // the layout: the joined cell is as wide as two columns, no rule inside
        let lay = &wp.ed_ref().layout;
        assert!(!lay.tables[0].rule_v(0, 1) && lay.tables[0].rule_v(0, 2) && lay.tables[0].rule_v(1, 1));
        // 8 Split takes the join away again
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "82");
        f(&mut wp, Func::Enter);
        assert!(!codes(&wp).contains("[Join"), "{}", codes(&wp));
        // joining downwards
        let mut wp = table33();
        f(&mut wp, Func::ColumnsTable);
        wp.ed().cursor = 3;
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Down);
        keys(&mut wp, "7y");
        f(&mut wp, Func::Exit);
        assert!(codes(&wp).contains("[Cell][Join:1x2]a1[HRt]a2[Cell]b1"), "{}", codes(&wp));
        let lay = &wp.ed_ref().layout;
        assert!(!lay.tables[0].rule_h(0, 0) && lay.tables[0].rule_h(0, 1));
    }

    // ---- Table Edit: 3 Lines, 4 Header, 6 Options ----

    use crate::layout::MonoMetrics;
    use LineStyle::{Dashed, Dotted, ExtraThick, Thick};

    /// Table Edit with the cursor in cell (r, c) of a 3×3 table.
    fn edit33(r: usize, c: usize) -> Wp {
        let mut wp = table33();
        go(&mut wp, r, c);
        f(&mut wp, Func::ColumnsTable);
        wp
    }

    fn go(wp: &mut Wp, r: usize, c: usize) {
        let e = wp.ed();
        let t = table_at(&e.doc.els, e.cursor).unwrap();
        goto_cell(e, &t, r, c);
    }

    fn geom(wp: &Wp) -> &crate::layout::TableGeom {
        &wp.ed_ref().layout.tables[0]
    }

    /// The lines of the whole table as text: per row its vertical lines,
    /// then per border its horizontal ones (first letters; `-` = none).
    fn lines(wp: &Wp) -> String {
        let g = geom(wp);
        let ch = |s: LineStyle| ['-', 'S', 'D', 'a', 'o', 'T', 'E'][s as usize];
        let v: Vec<String> = (0..3).map(|r| (0..4).map(|k| ch(g.style_v(r, k))).collect()).collect();
        let h: Vec<String> = (0..4).map(|b| (0..3).map(|c| ch(g.line_above(b, c))).collect()).collect();
        format!("{} / {}", v.join(" "), h.join(" "))
    }

    const PLAIN: &str = "DSSD DSSD DSSD / DDD SSS SSS DDD";

    #[test]
    fn lines_of_a_single_cell() {
        // every choice on B2: (keys, the table's lines, the code it leaves)
        let cases = [
            ("313", "DSSD DDSD DSSD / DDD SSS SSS DDD", "[Cell][Cell Lines:Left Double]b2"),
            ("324", "DSSD DSaD DSSD / DDD SSS SSS DDD", "[Cell][Cell Lines:Left Dashed]c2"),
            ("331", "DSSD DSSD DSSD / DDD S-S SSS DDD", "[Cell][Cell Lines:Top None]b2"),
            ("346", "DSSD DSSD DSSD / DDD SSS STS DDD", "[Cell][Cell Lines:Top Thick]b3"),
            ("367", "DSSD DEED DSSD / DDD SES SES DDD", "[Cell][Cell Lines:Left Extra Thick;Top Extra Thick]b2[Cell][Cell Lines:Left Extra Thick]c2"),
            ("375", "DSSD DooD DSSD / DDD SoS SoS DDD", "[Cell][Cell Lines:Left Dotted;Top Dotted]b2"),
            // (a single cell has no lines inside)
            ("353", PLAIN, "[Cell]b2[Cell]c2"),
        ];
        for (k, want, code) in cases {
            let mut wp = edit33(1, 1);
            let before = codes(&wp);
            keys(&mut wp, k);
            assert_eq!(lines(&wp), want, "{k}");
            assert!(codes(&wp).contains(code), "{k}: {}", codes(&wp));
            // still in Table Edit, in the same cell; one undo step
            let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
            assert_eq!(t.locate(wp.ed_ref().cursor), Some((1, 1)), "{k}");
            if codes(&wp) != before {
                wp.ed().undo();
            }
            assert_eq!(codes(&wp), before, "{k}");
        }
        // letters work as well: Lines, Bottom, Double
        let mut wp = edit33(1, 1);
        keys(&mut wp, "lbd");
        assert_eq!(lines(&wp), "DSSD DSSD DSSD / DDD SSS SDS DDD");
        // the edges of the table: Right and Bottom of the last cell are
        // its own; None there removes the frame
        let mut wp = edit33(2, 2);
        keys(&mut wp, "321");
        keys(&mut wp, "341");
        assert_eq!(lines(&wp), "DSSD DSSD DSS- / DDD SSS SSS DD-");
        assert!(codes(&wp).contains("[Cell][Cell Lines:Right None;Bottom None]c3"), "{}", codes(&wp));
        // the default again: nothing is left behind
        keys(&mut wp, "323");
        keys(&mut wp, "343");
        assert_eq!(lines(&wp), PLAIN);
        assert!(!codes(&wp).contains("[Cell Lines"), "{}", codes(&wp));
    }

    #[test]
    fn a_line_set_last_counts() {
        // B2's left line from B2, then the same line as A2's right line
        let mut wp = edit33(1, 1);
        keys(&mut wp, "313");
        go(&mut wp, 1, 0);
        keys(&mut wp, "326");
        assert_eq!(lines(&wp), "DSSD DTSD DSSD / DDD SSS SSS DDD");
        assert_eq!(codes(&wp).matches("[Cell Lines").count(), 1, "{}", codes(&wp));
        // from a file both sides may be set: the left side of the cell on
        // the right counts, and the top of the cell below
        let mut wp = table33();
        let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
        let (a2, b2, b1) = (t.rows[1][0], t.rows[1][1], t.rows[0][1]);
        let e = wp.ed();
        e.doc.els.insert(b2 + 1, El::Code(Code::CellFmt(CellFmt { lines: [Some(Dotted), None, Some(Dashed), None], shade: false })));
        e.doc.els.insert(a2 + 1, El::Code(Code::CellFmt(CellFmt { lines: [None, Some(Thick), None, None], shade: false })));
        e.doc.els.insert(b1 + 1, El::Code(Code::CellFmt(CellFmt { lines: [None, None, None, Some(ExtraThick)], shade: false })));
        e.relayout();
        assert_eq!(lines(&wp), "DSSD DoSD DSSD / DDD SaS SSS DDD");
    }

    #[test]
    fn lines_of_a_block() {
        // Block A1..B2, then: (keys, the table's lines)
        let cases = [
            ("316", "TSSD TSSD DSSD / DDD SSS SSS DDD"),
            ("326", "DSTD DSTD DSSD / DDD SSS SSS DDD"),
            ("331", "DSSD DSSD DSSD / --D SSS SSS DDD"),
            ("344", "DSSD DSSD DSSD / DDD SSS aaS DDD"),
            ("351", "D-SD D-SD DSSD / DDD --S SSS DDD"),
            ("366", "TSTD TSTD DSSD / TTD SSS TTS DDD"),
            ("373", "DDDD DDDD DSSD / DDD DDS DDS DDD"),
        ];
        for (k, want) in cases {
            let mut wp = edit33(0, 0);
            let before = codes(&wp);
            f(&mut wp, Func::Block);
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Down);
            keys(&mut wp, k);
            assert_eq!(lines(&wp), want, "{k}");
            // Block is off again, and it was one undo step
            assert!(wp.ed_ref().block_anchor.is_none());
            wp.ed().undo();
            assert_eq!(codes(&wp), before, "{k}");
        }
        // a joined cell is one cell: no lines inside it, its outside set
        let mut wp = edit33(0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        keys(&mut wp, "376");
        assert_eq!(lines(&wp), "T-TD DSSD DSSD / TTD TTS SSS DDD");
        assert!(codes(&wp).contains("[Cell][Join:2x1][Cell Lines:Left Thick;Top Thick]a1"), "{}", codes(&wp));
    }

    #[test]
    fn shading() {
        let mut wp = edit33(1, 1);
        let before = codes(&wp);
        keys(&mut wp, "381");
        assert!(codes(&wp).contains("[Cell][Cell Lines:Shade On]b2"), "{}", codes(&wp));
        assert!(geom(&wp).shaded(1, 1) && !geom(&wp).shaded(1, 0) && !geom(&wp).shaded(0, 1));
        // … in print: one gray area, 10 % of black, between the cell's lines
        let e = wp.ed_ref();
        let pages = crate::page::build_pages(&e.doc, &e.layout, &MonoMetrics);
        let fills: Vec<_> = pages[0].images.iter().filter(|p| p.img.is_none()).collect();
        assert_eq!(fills.len(), 1);
        assert_eq!(fills[0].color >> 24, 25);
        let x = &e.layout.tables[0].x;
        assert_eq!((fills[0].dst.0, fills[0].dst.2), (x[1], x[2] - x[1]));
        // … on the edit screen: another background
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let row = (0..25).find(|&r| (0..80).any(|c| g.get(c, r).unwrap().ch == 'b') && (0..80).any(|c| g.get(c, r).unwrap().ch == '2')).unwrap();
        let col = (0..80).find(|&c| g.get(c, row).unwrap().ch == 'b').unwrap();
        assert_ne!(g.get(col, row).unwrap().bg, wp.theme.normal.bg);
        assert_eq!(g.get(col - 3, row).unwrap().bg, wp.theme.normal.bg);
        // Off: the code goes; one undo step each
        keys(&mut wp, "382");
        assert_eq!(codes(&wp), before);
        wp.ed().undo();
        assert!(codes(&wp).contains("Shade On"));
        wp.ed().undo();
        assert_eq!(codes(&wp), before);
        // a block; shading stays beside lines
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Left);
        keys(&mut wp, "38o");
        assert_eq!(codes(&wp).matches("[Cell Lines:Shade On]").count(), 4, "{}", codes(&wp));
        keys(&mut wp, "316");
        assert!(codes(&wp).contains("[Cell][Cell Lines:Left Thick;Shade On]a1"), "{}", codes(&wp));
        go(&mut wp, 0, 0);
        keys(&mut wp, "38f");
        assert!(codes(&wp).contains("[Cell][Cell Lines:Left Thick]a1"), "{}", codes(&wp));
    }

    #[test]
    fn line_characters_on_the_edit_screen() {
        let mut wp = edit33(0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Down);
        keys(&mut wp, "366"); // Outside, Thick
        go(&mut wp, 2, 2);
        keys(&mut wp, "374"); // All, Dashed
        f(&mut wp, Func::Block);
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let text: Vec<String> = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim().to_string()).collect();
        let row = |k: usize| text.iter().filter(|l| l.starts_with(['┌', '┃', '├', '╟', '║', '╚', '╔'])).nth(k).cloned().unwrap_or_default();
        assert!(row(0).starts_with("┌━━") && row(0).ends_with("═╗"), "{text:#?}");
        assert!(row(1).starts_with("┃a1") && row(1).contains("│b1") && row(1).contains("┃c1") && row(1).ends_with('║'), "{text:#?}");
        assert!(row(2).starts_with("├──") && row(2).ends_with("─╢"), "{text:#?}");
        assert!(row(4).contains("━┼╌╌") , "{text:#?}");
        assert!(row(5).starts_with("║a3") && row(5).contains("╎c3") && row(5).ends_with('╎'), "{text:#?}");
        assert!(row(6).starts_with("╚═") && row(6).contains("╧╌╌"), "{text:#?}");
        // the footer says that Block is on; the cell of the cursor is on the
        // status line above it (measured on 5.1, round 2.0.14)
        assert!(text[23].starts_with("Block on") && text[21].contains(" Cell C3 Doc 1 "), "{} {}", text[21], text[23]);
        assert!(text[24].starts_with("1 Size; 2 Format; 3 Lines; 4 Header; 5 Math; 6 Options; 7 Join; 8 Split:"), "{}", text[24]);
    }

    #[test]
    fn lines_in_print() {
        let rules = |k: &str| {
            let mut wp = edit33(1, 1);
            keys(&mut wp, k);
            let e = wp.ed_ref();
            let x = e.layout.tables[0].x.clone();
            let pages = crate::page::build_pages(&e.doc, &e.layout, &MonoMetrics);
            // what lies on B2's left line, beside its text
            let y = e.layout.lines[e.layout.line_of(e.cursor)].y + 100;
            // (a line lies right of the boundary, where the layout leaves room for it)
            let on: Vec<_> = pages[0].rules.iter().filter(|r| r.0 >= x[1] && r.0 + r.2 <= x[1] + 160 && r.1 <= y && r.1 + r.3 > y).cloned().collect();
            let all: Vec<_> = pages[0].rules.iter().filter(|r| r.0 >= x[1] && r.0 + r.2 <= x[1] + 160).cloned().collect();
            (on, all.len())
        };
        let (single, n_single) = rules("");
        assert_eq!(single.iter().map(|r| r.2).collect::<Vec<_>>(), vec![14]);
        assert_eq!(n_single, 3);
        assert!(rules("311").0.is_empty() && rules("311").1 == 2);
        // double: two thin rules side by side
        let (double, _) = rules("313");
        assert_eq!(double.len(), 2);
        assert!(double.iter().all(|r| r.2 == 12) && (double[0].0 - double[1].0).abs() == 32);
        // dashed and dotted: pieces
        assert!(rules("314").1 >= 4 && rules("315").1 > rules("314").1);
        assert_eq!(rules("316").0.iter().map(|r| r.2).collect::<Vec<_>>(), vec![30]);
        assert_eq!(rules("317").0.iter().map(|r| r.2).collect::<Vec<_>>(), vec![54]);
    }

    /// A table of two columns and `rows` one-line rows, "Head" in A1, the
    /// cursor in A1.
    fn long_table(rows: usize) -> Wp {
        let mut wp = Wp::new(80, 25);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "212");
        f(&mut wp, Func::Enter);
        keys(&mut wp, &rows.to_string());
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        keys(&mut wp, "Head");
        wp
    }

    #[test]
    fn header_rows() {
        let mut wp = edit33(1, 1);
        let before = codes(&wp);
        keys(&mut wp, "42");
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).contains("\"][Tbl Opt:Hdr 2][Row][Cell]a1"), "{}", codes(&wp));
        assert_eq!(geom(&wp).header_rows, 2);
        let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
        assert_eq!(t.locate(wp.ed_ref().cursor), Some((1, 1)));
        // the prompt shows the number; 0 takes the code away; undo
        keys(&mut wp, "4");
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let last: String = (0..80).map(|c| g.get(c, 24).unwrap().ch).collect();
        assert!(last.starts_with("Number of header rows: 2"), "{last}");
        keys(&mut wp, "0");
        f(&mut wp, Func::Enter);
        assert_eq!(codes(&wp), before);
        wp.ed().undo();
        assert!(codes(&wp).contains("[Tbl Opt:Hdr 2]"));
        wp.ed().undo();
        assert_eq!(codes(&wp), before);
        // not more than there are rows
        keys(&mut wp, "h9");
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).contains("[Tbl Opt:Hdr 3]"), "{}", codes(&wp));
    }

    #[test]
    fn header_rows_take_room_on_the_following_pages() {
        let mut wp = long_table(90);
        let plain = wp.ed_ref().layout.clone();
        assert_eq!(plain.pages, 3);
        assert!(plain.tbl_repeats.is_empty());
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "41");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        let e = wp.ed_ref();
        let lay = &e.layout;
        // one header row: top line and spacing, text (and the line below
        // it, in place of the line a page without header rows starts with)
        let h = lay.tables[0].border_height(crate::layout::BorderKind::Top, 0) + plain.lines[0].height;
        let reps: Vec<_> = lay.tbl_repeats.iter().map(|r| (r.table, r.page, r.y)).collect();
        assert_eq!(reps, vec![(0, 2, e.doc.init.top), (0, 3, e.doc.init.top)]);
        // the first line of page 2 stands lower by that; the edit screen
        // has the same rows as before
        let first2 = |l: &crate::layout::Layout| l.lines.iter().find(|x| x.page == 2).map(|x| x.y).unwrap();
        assert_eq!(first2(lay), first2(&plain) + h);
        assert_eq!(lay.drows.len(), plain.drows.len());
        // fewer rows fit on page 2: the last row stands lower on page 3
        let (a, b) = (plain.lines.last().unwrap(), lay.lines.last().unwrap());
        assert!(b.page == 3 && a.page == 3 && b.y > a.y + h, "{} {}", a.y, b.y);
        // printed: the header text on every page, with its lines
        let pages = crate::page::build_pages(&e.doc, lay, &MonoMetrics);
        assert_eq!(pages.len(), 3);
        let head = |p: &crate::page::Page| p.runs.iter().filter(|r| r.text.iter().collect::<String>() == "Head").map(|r| r.y).collect::<Vec<_>>();
        let y1 = head(&pages[0]);
        assert_eq!(y1.len(), 1);
        assert_eq!(head(&pages[1]), y1);
        assert_eq!(head(&pages[2]), y1);
        // (the table's double top line at the same place on each page)
        let top = |p: &crate::page::Page| p.rules.iter().filter(|r| r.2 > 1000).map(|r| r.1).min().unwrap();
        assert_eq!(top(&pages[1]), top(&pages[0]));
        let plain_pages = crate::page::build_pages(&e.doc, &plain, &MonoMetrics);
        assert!(pages[1].rules.len() > plain_pages[1].rules.len());
        // without header rows page 2 has no "Head"
        assert!(head(&plain_pages[1]).is_empty());
    }

    /// Keys; a line feed is Enter.
    fn typed(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            match c {
                '\n' => f(wp, Func::Enter),
                c => wp.input(Input::Char(c)),
            }
        }
    }

    #[test]
    fn options_spacing() {
        let mut wp = edit33(1, 1);
        let before = codes(&wp);
        let plain = wp.ed_ref().layout.clone();
        // the screen
        keys(&mut wp, "6");
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let text: Vec<String> = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string()).collect();
        assert_eq!(text[0], "Table Options");
        assert!(text[2].contains("1 - Spacing Between Text and Lines"), "{text:#?}");
        assert!(text[3].contains("Left") && text[3].ends_with("0.083\""), "{text:#?}");
        assert!(text[5].contains("Top") && text[5].ends_with("0.1\""), "{text:#?}");
        assert!(text[6].contains("Bottom") && text[6].ends_with("0\""), "{text:#?}");
        assert!(text[8].contains("2 - Display Negative Results") && text[8].ends_with('1'), "{text:#?}");
        assert!(text[12].contains("3 - Position of Table") && text[12].ends_with("Left"), "{text:#?}");
        assert!(text[14].contains("4 - Gray Shading (% of black)") && text[14].ends_with("10%"), "{text:#?}");
        // left 0.3", right 0", top 0.1", bottom 0.2"
        keys(&mut wp, "1.3");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "0");
        f(&mut wp, Func::Enter);
        keys(&mut wp, ".1");
        f(&mut wp, Func::Enter);
        keys(&mut wp, ".2");
        f(&mut wp, Func::Enter);
        // Exit leaves the screen for Table Edit, not for the document
        f(&mut wp, Func::Exit);
        assert_eq!(wp.screens.len(), 1);
        assert!(codes(&wp).contains("[Tbl Opt:Spacing 0.3\",0\",0.1\",0.2\"][Row]"), "{}", codes(&wp));
        let lay = &wp.ed_ref().layout;
        let x = lay.tables[0].x.clone();
        assert_eq!(x, plain.tables[0].x);
        // text starts 0.3" right of the line (behind the line, 0.013"),
        // and may reach the line on the right
        let li = lay.line_of(wp.ed_ref().cursor);
        assert_eq!(lay.lines[li].caret[0].1, x[1] + 16 + 360);
        assert_eq!(lay.lines[li].right, x[2]);
        assert_eq!(plain.lines[li].caret[0].1, x[1] + 16 + 100);
        assert_eq!(plain.lines[li].right, x[2] - 100);
        // rows stand 0.2" further apart (below the text); the first one
        // where it was (0.1" above the text, as before)
        assert_eq!(lay.lines[0].y, plain.lines[0].y);
        assert_eq!(lay.lines[li].y, plain.lines[li].y + 240);
        // the defaults again: no code; undo
        typed(&mut wp, "61.083\n.083\n.1\n0\n");
        f(&mut wp, Func::Exit);
        assert_eq!(codes(&wp), before);
        wp.ed().undo();
        assert!(codes(&wp).contains("[Tbl Opt:Spacing"));
        wp.ed().undo();
        assert_eq!(codes(&wp), before);
    }

    #[test]
    fn options_position() {
        let mut wp = edit33(1, 1);
        // a table of 3 × 1"
        wp.ed().cursor = 0;
        wp.ed().doc.els[0] = El::Code(Code::TblDef { cols: vec![1200; 3] });
        wp.ed().relayout();
        go_from_start(&mut wp);
        let before = codes(&wp);
        let init = wp.ed_ref().doc.init.clone();
        let (l, r) = (init.left, init.page_width - init.right);
        assert_eq!(geom(&wp).x, vec![l, l + 1200, l + 2400, l + 3600]);
        keys(&mut wp, "632");
        assert!(codes(&wp).contains("[Tbl Opt:Pos Right][Row]"), "{}", codes(&wp));
        assert_eq!(geom(&wp).x, vec![r - 3600, r - 2400, r - 1200, r]);
        keys(&mut wp, "3c");
        let c = l + (r - l - 3600) / 2;
        assert_eq!(geom(&wp).x, vec![c, c + 1200, c + 2400, c + 3600]);
        // the text moves with its cell
        let lay = &wp.ed_ref().layout;
        assert_eq!(lay.lines[lay.line_of(wp.ed_ref().cursor)].caret[0].1, c + 1200 + 16 + 100);
        // Full: the columns share the room between the margins
        keys(&mut wp, "34");
        let w = (r - l) / 3;
        assert_eq!(geom(&wp).x, vec![l, l + w, l + 2 * w, r]);
        assert!(codes(&wp).contains("[Tbl Def:I;3,1\",1\",1\"][Tbl Opt:Pos Full]"), "{}", codes(&wp));
        // Set Position: from the left edge of the paper
        keys(&mut wp, "35");
        keys(&mut wp, "2.5");
        f(&mut wp, Func::Enter);
        assert_eq!(geom(&wp).x[0], 3000);
        assert!(codes(&wp).contains("[Tbl Opt:Pos 2.5\"]"), "{}", codes(&wp));
        // Left: the default, no code; every change was one undo step
        keys(&mut wp, "31");
        assert_eq!(codes(&wp), before);
        for want in ["Pos 2.5\"", "Pos Full", "Pos Center", "Pos Right"] {
            wp.ed().undo();
            assert!(codes(&wp).contains(want), "{want}: {}", codes(&wp));
        }
        wp.ed().undo();
        assert_eq!(codes(&wp), before);
    }

    fn go_from_start(wp: &mut Wp) {
        let e = wp.ed();
        let t = parse(&e.doc.els, 0).unwrap();
        goto_cell(e, &t, 1, 1);
    }

    #[test]
    fn options_negative_results_and_gray() {
        // A1 = 2, B1 = 5, C1 = A1-B1
        let mut wp = Wp::new(80, 25);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "213");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "1");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        keys(&mut wp, "2");
        f(&mut wp, Func::Tab);
        keys(&mut wp, "5");
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "52A1-B1");
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).ends_with("-3.00[Tbl Off]"), "{}", codes(&wp));
        let before = codes(&wp);
        keys(&mut wp, "622");
        assert!(codes(&wp).contains("[Tbl Opt:Neg ()]") && codes(&wp).ends_with("(3.00)[Tbl Off]"), "{}", codes(&wp));
        // … and a result in parentheses still counts as negative
        keys(&mut wp, "0");
        keys(&mut wp, "51");
        assert!(codes(&wp).ends_with("(3.00)[Tbl Off]"), "{}", codes(&wp));
        keys(&mut wp, "621");
        assert_eq!(codes(&wp), before);
        wp.ed().undo();
        assert!(codes(&wp).ends_with("(3.00)[Tbl Off]"), "{}", codes(&wp));
        // gray shading: the darkness of shaded cells
        typed(&mut wp, "440\n");
        f(&mut wp, Func::Exit);
        assert!(codes(&wp).contains("[Tbl Opt:Neg ();Gray 40%]"), "{}", codes(&wp));
        keys(&mut wp, "381");
        let e = wp.ed_ref();
        assert_eq!(e.layout.tables[0].gray, 40);
        let pages = crate::page::build_pages(&e.doc, &e.layout, &MonoMetrics);
        assert_eq!(pages[0].images.iter().map(|p| p.color >> 24).collect::<Vec<_>>(), vec![102]);
        wp.ed().undo();
        wp.ed().undo();
        assert!(codes(&wp).contains("[Tbl Opt:Neg ()][Row]"), "{}", codes(&wp));
    }

    /// Ins in Table Edit: new rows take the settings of the cells of the
    /// cursor's row, new columns those of the cursor's column (lines,
    /// fill, attributes, justification; as real 5.1 and 6.2 do), and the
    /// cursor stays in its column.
    #[test]
    fn inserted_rows_and_columns_take_the_settings_of_the_cursors() {
        let just = |wp: &Wp, r: usize, c: usize| {
            let e = wp.ed_ref();
            let t = parse(&e.doc.els, 0).unwrap();
            e.format_state_at(text_start(&e.doc.els, &t, r, c)).just
        };
        let info = |wp: &Wp| tblx::Info::of(&wp.ed_ref().doc.els, &parse(&wp.ed_ref().doc.els, 0).unwrap());
        let at = |wp: &Wp| parse(&wp.ed_ref().doc.els, 0).unwrap().locate(wp.ed_ref().cursor).unwrap();
        let bold = Some(Attr::Bold.bit());
        for boxes in [false, true] {
            crate::dlg::set(false);
            // column B italic; row 1: bold and centred, a double line
            // below it, shaded
            let mut wp = edit33(0, 1);
            tblx::col_attrs(&mut wp, None, |_| Attr::Italic.bit());
            for c in 0..3 {
                go(&mut wp, 0, c);
                justify_cells(&mut wp, 0, None, Justify::Center);
                tblx::cell_attrs(&mut wp, None, |_| bold);
            }
            go(&mut wp, 0, 0);
            f(&mut wp, Func::Block);
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Right);
            keys(&mut wp, "343");
            f(&mut wp, Func::Block);
            f(&mut wp, Func::Left);
            f(&mut wp, Func::Left);
            keys(&mut wp, "381");
            assert!((0..3).all(|c| geom(&wp).line_above(1, c) == LineStyle::Double && geom(&wp).shaded(0, c)), "{}", codes(&wp));
            let plain = just(&wp, 2, 0);
            // one row before it, from C1
            go(&mut wp, 0, 2);
            crate::dlg::set(boxes);
            f(&mut wp, Func::Typeover);
            if boxes {
                keys(&mut wp, "2");
            } else {
                keys(&mut wp, "r");
            }
            f(&mut wp, Func::Enter);
            let c = codes(&wp);
            let t = parse(&wp.ed_ref().doc.els, 0).unwrap();
            assert_eq!((t.rows.len(), at(&wp)), (4, (0, 2)), "{c}");
            for col in 0..3 {
                assert_eq!((just(&wp, 0, col), info(&wp).cell(0, col).attrs), (Justify::Center, bold), "{col}: {c}");
                // (a double line below the new row as below the row of the cursor)
                let g = geom(&wp);
                assert!(g.shaded(0, col) && g.line_above(0, col) == LineStyle::Double && g.line_above(1, col) == LineStyle::Double && g.line_above(2, col) == LineStyle::Double && g.line_above(3, col) == LineStyle::Single, "{col}: {c}");
                assert_eq!(text_of(&wp, 0, col), "", "{c}");
            }
            // (the rows below keep what they had)
            assert_eq!((just(&wp, 1, 0), just(&wp, 2, 0), just(&wp, 3, 2), text_of(&wp, 1, 0)), (Justify::Center, plain, plain, "a1".to_string()), "{c}");
            assert!(c.contains("[Row][Cell][Just:Center]") && !c.contains("[Just:Center][Just:"), "{c}");
            // a column before B2, whose column is italic: the table fills
            // the margins, so the two share B's width
            go(&mut wp, 2, 1);
            let was = parse(&wp.ed_ref().doc.els, 0).unwrap().cols;
            f(&mut wp, Func::Typeover);
            if boxes {
                keys(&mut wp, "1");
            } else {
                keys(&mut wp, "c");
            }
            f(&mut wp, Func::Enter);
            let c = codes(&wp);
            let t = parse(&wp.ed_ref().doc.els, 0).unwrap();
            assert!(t.cols.len() == 4 && t.cols[1] + t.cols[2] >= was[1] - 1 && t.cols[1] == t.cols[2] && t.cols[3] == was[2], "{:?} {c}", t.cols);
            assert_eq!(at(&wp), (2, 1));
            let n = info(&wp);
            assert_eq!((n.col(1).attrs, n.cell(0, 1).attrs, n.cell(1, 1).attrs, n.cell(2, 1).attrs), (Attr::Italic.bit(), bold, bold, None), "{c}");
            assert_eq!((just(&wp, 0, 1), just(&wp, 1, 1), just(&wp, 2, 1), just(&wp, 2, 2)), (Justify::Center, Justify::Center, plain, plain), "{c}");
            let g = geom(&wp);
            assert!(g.shaded(0, 1) && g.shaded(1, 1) && !g.shaded(2, 1) && g.line_above(1, 1) == LineStyle::Double && g.line_above(2, 1) == LineStyle::Double, "{c}");
            // with room between the margins, a new column is as wide as the
            // cursor's column, and the others keep their widths
            let t = parse(&wp.ed_ref().doc.els, 0).unwrap();
            set_cols(wp.ed(), &t, vec![1440, 1000, 1440, 1440]);
            go(&mut wp, 0, 1);
            f(&mut wp, Func::Typeover);
            keys(&mut wp, if boxes { "1" } else { "c" });
            f(&mut wp, Func::Enter);
            // (5.1 shares the cursor's column all the same, as real 5.1)
            let want = if boxes { vec![1440, 1000, 1000, 1440, 1440] } else { vec![1440, 500, 500, 1440, 1440] };
            assert_eq!(parse(&wp.ed_ref().doc.els, 0).unwrap().cols, want);
            // Undo takes the column back in one step
            wp.ed().undo();
            assert_eq!(parse(&wp.ed_ref().doc.els, 0).unwrap().cols.len(), 4);
        }
        crate::dlg::set(false);
    }

    /// 1 Size: new rows take the settings of the last row, new columns
    /// those of the last column (as in 5.1); the cursor goes to the last
    /// new row, column A, or the last new column, first row (as real 5.1).
    #[test]
    fn size_takes_the_last_row_or_column_as_the_pattern() {
        crate::dlg::set(false);
        let bold = Some(Attr::Bold.bit());
        let mut wp = edit33(2, 2);
        tblx::cell_attrs(&mut wp, None, |_| bold);
        justify_cells(&mut wp, 0, None, Justify::Right);
        let at = |wp: &Wp| parse(&wp.ed_ref().doc.els, 0).unwrap().locate(wp.ed_ref().cursor).unwrap();
        keys(&mut wp, "1r5");
        f(&mut wp, Func::Enter);
        assert_eq!(at(&wp), (4, 0));
        keys(&mut wp, "1c4");
        f(&mut wp, Func::Enter);
        assert_eq!(at(&wp), (0, 3));
        let els = &wp.ed_ref().doc.els;
        let t = parse(els, 0).unwrap();
        let n = tblx::Info::of(els, &t);
        assert_eq!((t.rows.len(), t.cols.len()), (5, 4));
        // C3 was bold and right-aligned: so are C4, C5 and D3..D5, not D1
        for (r, c) in [(3, 2), (4, 2), (2, 3), (3, 3), (4, 3)] {
            assert_eq!((n.cell(r, c).attrs, wp.ed_ref().format_state_at(text_start(els, &t, r, c)).just), (bold, Justify::Right), "{r},{c}: {}", codes(&wp));
        }
        assert_eq!(n.cell(0, 3).attrs, None);
        assert_eq!(wp.ed_ref().format_state_at(text_start(els, &t, 4, 1)).just, wp.ed_ref().format_state_at(text_start(els, &t, 0, 0)).just);
    }

    #[test]
    fn table_codes_stay_in_place() {
        // header rows, B2 with lines and shading
        let setup = || {
            let mut wp = edit33(1, 1);
            keys(&mut wp, "41");
            f(&mut wp, Func::Enter);
            keys(&mut wp, "375");
            keys(&mut wp, "381");
            wp
        };
        let b2 = "[Cell][Cell Lines:Left Dotted;Top Dotted;Shade On]b2[Cell][Cell Lines:Left Dotted]c2";
        let wp = setup();
        assert!(codes(&wp).contains(b2) && codes(&wp).contains("[Tbl Opt:Hdr 1][Row][Cell]a1"), "{}", codes(&wp));
        // insert a row and a column in front: the codes move with their cells
        let mut wp = setup();
        f(&mut wp, Func::Typeover);
        keys(&mut wp, "r1");
        f(&mut wp, Func::Enter);
        go(&mut wp, 2, 1);
        f(&mut wp, Func::Typeover);
        keys(&mut wp, "c1");
        f(&mut wp, Func::Enter);
        let c = codes(&wp);
        assert!(c.contains("[Tbl Opt:Hdr 1][Row][Cell]a1[Cell][Cell]b1"), "{c}");
        assert!(c.contains("[Row][Cell]a2[Cell]") && c.contains(b2), "{c}");
        // (the new row took the settings of the row of B2, the new column
        // those of B's cells: the cells in front of B2 are shaded too)
        assert!(geom(&wp).shaded(2, 2) && geom(&wp).shaded(1, 1) && geom(&wp).shaded(1, 2) && !geom(&wp).shaded(0, 1));
        // delete the column and the row of B2: its codes go with it
        let mut wp = setup();
        f(&mut wp, Func::Del);
        keys(&mut wp, "c1");
        f(&mut wp, Func::Enter);
        let c = codes(&wp);
        assert!(c.contains("[Tbl Opt:Hdr 1][Row]") && c.contains("[Cell]a2[Cell][Cell Lines:Left Dotted]c2") && !c.contains("Shade"), "{c}");
        let mut wp = setup();
        f(&mut wp, Func::Del);
        keys(&mut wp, "r1");
        f(&mut wp, Func::Enter);
        let c = codes(&wp);
        assert!(c.contains("[Tbl Opt:Hdr 1][Row]") && c.contains("[Cell Lines:Top Dotted]b3") && !c.contains("Shade"), "{c}");
        // Join keeps the settings of the table and of the first cell
        let mut wp = setup();
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        let c = codes(&wp);
        assert!(c.contains("[Tbl Opt:Hdr 1][Row]"), "{c}");
        assert!(c.contains("[Cell][Join:2x1][Cell Lines:Left Dotted;Top Dotted;Shade On]b2[TAB]c2[Cell][Row]"), "{c}");
        assert!(geom(&wp).shaded(1, 1) && geom(&wp).shaded(1, 2));
        // … lines of the joined cell go behind [Join], and Split keeps them
        keys(&mut wp, "313");
        keys(&mut wp, "82");
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).contains("[Cell][Cell Lines:Left Double;Top Dotted;Shade On]b2"), "{}", codes(&wp));
        // deleting a part of the table leaves them, a copy doesn't take them
        let mut wp = setup();
        f(&mut wp, Func::Exit);
        let t = table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
        let (from, to) = (t.rows[0][2] + 1, t.rows[2][0] + 2);
        let got: String = copy_range(&wp.ed_ref().doc.els, from, to).iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(c) => crate::reveal::code_text(c),
        }).collect();
        assert_eq!(got, "c1[HRt]a2[Tab]b2[Tab]c2[HRt]a");
        wp.ed().delete_range(from, to, true);
        let c = codes(&wp);
        assert!(c.contains("[Cell][Cell Lines:Left Dotted;Top Dotted;Shade On][Cell][Cell Lines:Left Dotted][Row][Cell]3"), "{c}");
        // (from before the table into it: its settings stay, too)
        let mut wp = setup();
        f(&mut wp, Func::Exit);
        wp.ed().delete_range(0, 5, true);
        assert!(codes(&wp).contains("\"][Tbl Opt:Hdr 1][Row][Cell]1[Cell]b1"), "{}", codes(&wp));
        // plain text and the cursor don't notice the codes
        let wp = setup();
        let d = &wp.ed_ref().doc;
        assert_eq!(d.plain_text(0, d.len()), "a1\tb1\tc1\na2\tb2\tc2\na3\tb3\tc3\n");
        let mut wp = setup();
        f(&mut wp, Func::Exit);
        wp.ed().cursor = 0;
        f(&mut wp, Func::Right);
        keys(&mut wp, "X");
        assert!(codes(&wp).contains("[Tbl Opt:Hdr 1][Row][Cell]Xa1"), "{}", codes(&wp));
        // without its [Tbl Def] the table is text; what belongs to a table goes
        let mut wp = setup();
        f(&mut wp, Func::Exit);
        remove_structure(wp.ed(), 0);
        assert_eq!(codes(&wp), "a1[Tab]b1[Tab]c1[HRt]a2[Tab]b2[Tab]c2[HRt]a3[Tab]b3[Tab]c3[HRt]");
    }

    #[test]
    fn stream_round_trip() {
        let mut wp = edit33(1, 1);
        keys(&mut wp, "42");
        f(&mut wp, Func::Enter);
        typed(&mut wp, "61.2\n.05\n.1\n0\n223c435\n");
        f(&mut wp, Func::Exit);
        keys(&mut wp, "374");
        keys(&mut wp, "381");
        go(&mut wp, 2, 2);
        keys(&mut wp, "361");
        f(&mut wp, Func::Exit);
        let doc = &wp.ed_ref().doc;
        let c = codes(&wp);
        assert!(c.contains("[Tbl Opt:Hdr 2;Spacing 0.2\",0.05\",0.1\",0\";Neg ();Pos Center;Gray 35%]"), "{c}");
        assert!(c.contains("[Cell][Cell Lines:Left None;Right None;Top None;Bottom None]c3"), "{c}");
        let back = crate::stream::read(&crate::stream::write(doc)).unwrap();
        assert_eq!(back.els, doc.els);
        // Set Position, too
        let mut d = Document::new();
        d.els = new_table(2, 1, 4800);
        d.els.insert(1, El::Code(Code::TblOpt(TblOpt { pos: TblPos::Set(2040), ..Default::default() })));
        let back = crate::stream::read(&crate::stream::write(&d)).unwrap();
        assert_eq!(back.els, d.els);
    }

    #[test]
    fn autocorrect_does_not_read_across_cells() {
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(Func::ColumnsTable));
        keys(&mut wp, "213");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "1");
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Exit));
        keys(&mut wp, "Header A");
        wp.input(Input::Func(Func::Tab));
        keys(&mut wp, "Header B");
        wp.input(Input::Func(Func::Tab));
        keys(&mut wp, "Header C ");
        let c = codes(&wp);
        assert!(c.contains("[Cell]Header A[Cell]Header B[Cell]Header C"), "{c}");
    }

    // ---- number types, cell options, formula recognition (from 6.x) ----

    /// A 3×3 table with `cells` typed into it from A1 on, the cursor behind
    /// the last one.
    fn typed33(cells: &[&str]) -> Wp {
        let mut wp = Wp::new(80, 25);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "213");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        for (k, cell) in cells.iter().enumerate() {
            if k > 0 {
                f(&mut wp, Func::Tab);
            }
            keys(&mut wp, cell);
        }
        wp
    }

    fn text_of(wp: &Wp, r: usize, c: usize) -> String {
        let els = &wp.ed_ref().doc.els;
        let t = parse(els, 0).unwrap();
        let (a, b) = t.cell_range(els, r, c);
        els[a..b].iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
    }

    fn shown(wp: &mut Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    #[test]
    fn format_number_type() {
        let mut wp = typed33(&["1234.567", "-2", "3", "4", "5", "6", "7", "8", "9"]);
        go(&mut wp, 1, 1);
        f(&mut wp, Func::ColumnsTable);
        // 2 Format, 1 Cell: the five choices of 5.1 first, then what 6.x has
        keys(&mut wp, "2");
        assert!(shown(&mut wp).contains("Format: 1 Cell; 2 Column; 3 Row Height: 0"), "{}", shown(&mut wp));
        keys(&mut wp, "1");
        let s = shown(&mut wp);
        assert!(s.contains("Cell: 1 Type; 2 Attributes; 3 Justify; 4 Vertical Alignment; 5 Lock;") && s.contains("6 Number Type: 0") && s.contains("Cell: Top;Full;Normal") && s.contains("Col: 2.17\";Full;Normal"), "{s}");
        // 6 Number Type: the screen; 1 Type: the list, C goes to Currency
        keys(&mut wp, "6");
        let s = shown(&mut wp);
        assert!(s.contains("Number Type: Cell") && s.contains("1 - Type") && s.contains("None") && s.contains("8 - Round for Calculation"), "{s}");
        keys(&mut wp, "1");
        let s = shown(&mut wp);
        assert!(s.contains("Accounting") && s.contains("$(1,234.57)") && s.contains("Use Column"), "{s}");
        keys(&mut wp, "c");
        f(&mut wp, Func::Enter);
        assert_eq!(text_of(&wp, 1, 1), "$5.00");
        assert!(codes(&wp).contains("[Cell][Num Type:Currency][Value:5]$5.00[Cell]"), "{}", codes(&wp));
        let s = shown(&mut wp);
        assert!(s.contains("Currency") && s.contains("$1,234.57   ($1,234.57)"), "{s}");
        // the options: digits, negative numbers, the symbol
        typed(&mut wp, "23\n");
        keys(&mut wp, "43");
        assert_eq!(text_of(&wp, 1, 1), "$5.000 CR");
        keys(&mut wp, "6");
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        assert_eq!(text_of(&wp, 1, 1), "€5.000 CR");
        keys(&mut wp, "3n");
        keys(&mut wp, "51");
        assert!(codes(&wp).contains("[Num Type:Currency 3;No Commas;Neg CR/DR;No Symbol]"), "{}", codes(&wp));
        // Exit returns to Table Edit, one undo step per change
        f(&mut wp, Func::Exit);
        assert!(shown(&mut wp).contains("1 Size; 2 Format; 3 Lines; 4 Header; 5 Math; 6 Options; 7 Join; 8 Split: 0"));
        wp.ed().undo();
        assert_eq!(text_of(&wp, 1, 1), "€5.000 CR");
        // 2 Format, 2 Column: every cell of the column without a type of its own
        go(&mut wp, 2, 1);
        keys(&mut wp, "225");
        assert!(shown(&mut wp).contains("Number Type: Column"));
        keys(&mut wp, "1p");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        assert_eq!((text_of(&wp, 0, 1), text_of(&wp, 1, 1), text_of(&wp, 2, 1)), ("-200.00%".into(), "€5.000 CR".into(), "800.00%".into()));
        // 6 Options, 5 Number Type: the rest of the table
        keys(&mut wp, "6");
        assert!(shown(&mut wp).contains("5 - Number Type of the Table") && shown(&mut wp).contains("6 - Formula Recognition while Typing"));
        keys(&mut wp, "51f");
        f(&mut wp, Func::Enter);
        let s = shown(&mut wp);
        assert!(s.contains("Number Type: Table") && s.contains("Fixed") && s.contains("1234.57   -1234.57"), "{s}");
        f(&mut wp, Func::Exit);
        assert!(shown(&mut wp).contains("5 - Number Type of the Table") && shown(&mut wp).contains("Fixed"));
        f(&mut wp, Func::Exit);
        assert_eq!((text_of(&wp, 0, 0), text_of(&wp, 0, 1), text_of(&wp, 0, 2), text_of(&wp, 2, 2)), ("1234.57".into(), "-200.00%".into(), "3.00".into(), "9.00".into()));
        // the cell goes back to its column: 1 Type, Use Column
        go(&mut wp, 1, 1);
        keys(&mut wp, "2161u");
        f(&mut wp, Func::Enter);
        assert_eq!(text_of(&wp, 1, 1), "500.00%");
        let s = shown(&mut wp);
        assert!(s.contains("Percent (as the column or table)"), "{s}");
        f(&mut wp, Func::Exit);
        // Block: the type of several cells at once
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Down);
        keys(&mut wp, "216");
        assert!(shown(&mut wp).contains("Number Type: Block of Cells"));
        keys(&mut wp, "1i");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        assert_eq!((text_of(&wp, 0, 0), text_of(&wp, 1, 0), text_of(&wp, 2, 0)), ("1235".into(), "4".into(), "7.00".into()));
        // in the 6.2 dialog boxes the same screens are boxes
        crate::dlg::set(true);
        keys(&mut wp, "16"); // (6.2: 1 Cell, 6 Number Type)
        let s = shown(&mut wp);
        crate::dlg::set(false);
        assert!(s.contains("Number Type: Block of Cells") || s.contains("Number Type: Cell"), "{s}");
        assert!(s.contains("Digits After Decimal") && s.contains('║'), "{s}");
    }

    #[test]
    fn typed_numbers_take_the_type_when_the_cursor_leaves() {
        let mut wp = typed33(&["1", "2", "3"]);
        go(&mut wp, 0, 0);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "65");
        keys(&mut wp, "1cc");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        assert_eq!((text_of(&wp, 0, 0), text_of(&wp, 0, 2)), ("1.00".into(), "3.00".into()));
        // typing: nothing happens while the cursor is in the cell …
        go(&mut wp, 1, 0);
        keys(&mut wp, "1234567.891");
        assert_eq!(text_of(&wp, 1, 0), "1234567.891");
        // … when it leaves, the number is shown as Commas; the cursor is in the next cell
        f(&mut wp, Func::Tab);
        assert_eq!(text_of(&wp, 1, 0), "1,234,567.89");
        keys(&mut wp, "-8");
        f(&mut wp, Func::Down);
        assert_eq!((text_of(&wp, 1, 1), text_of(&wp, 2, 1)), ("(8.00)".into(), "".into()));
        // text stays text; a number typed over the old one counts
        keys(&mut wp, "n/a");
        f(&mut wp, Func::Up);
        assert_eq!(text_of(&wp, 2, 1), "n/a");
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Del);
        keys(&mut wp, "7");
        f(&mut wp, Func::Down);
        assert_eq!(text_of(&wp, 0, 0), "7.00");
        // one undo step takes the typed number back to how it was typed
        wp.ed().undo();
        assert_eq!(text_of(&wp, 0, 0), "7.00");
    }

    #[test]
    fn formula_recognition() {
        // off (as 5.1): what is typed is text
        let wp = typed33(&["5", "a1*2", "+a1+1", "x"]);
        assert_eq!((text_of(&wp, 0, 1), text_of(&wp, 0, 2)), ("a1*2".into(), "+a1+1".into()));
        assert!(!codes(&wp).contains("[Formula"));
        // Table Edit, 6 Options, 6 Formula Recognition: Yes
        let mut wp = typed33(&["5"]);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "66y");
        assert!(wp.settings.formula_recognition && shown(&mut wp).contains("Yes"));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        for cell in ["a1*2", "+a1+1", "222-5000", "sum(a1:b1)", "7/9/94", "(7/9/94)", "hello", "=c1+1"] {
            f(&mut wp, Func::Tab);
            keys(&mut wp, cell);
        }
        // (the last one is recognized when the cursor leaves it)
        assert_eq!(text_of(&wp, 2, 2), "=c1+1");
        f(&mut wp, Func::Up);
        let c = codes(&wp);
        assert!(c.contains("[Cell][Formula:A1*2]10.00[Cell][Formula:+A1+1]6.00[Row][Cell]222-5000[Cell][Formula:SUM(A1:B1)]15[Cell]7/9/94[Row][Cell][Formula:(7/9/94)]0.01[Cell]hello[Cell][Formula:C1+1]"), "{c}");
        // the cursor went up from C3 to C2 and stays there
        let e = wp.ed_ref();
        assert_eq!(table_at(&e.doc.els, e.cursor).unwrap().locate(e.cursor), Some((1, 2)));
        // a number is no formula, and nothing is recognized in a Text cell
        go(&mut wp, 1, 2);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "2161t");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        for _ in 0..6 {
            f(&mut wp, Func::Del);
        }
        keys(&mut wp, "a1+1");
        f(&mut wp, Func::Up);
        assert_eq!(text_of(&wp, 1, 2), "a1+1");
        assert_eq!(codes(&wp).matches("[Formula").count(), 5);
    }

    #[test]
    fn locked_cells() {
        let mut wp = typed33(&["5", "=", "c1"]);
        go(&mut wp, 0, 1);
        f(&mut wp, Func::ColumnsTable);
        // a formula, then 2 Format, 1 Cell, 6 Lock, 1 On
        keys(&mut wp, "52");
        for _ in 0..1 {
            f(&mut wp, Func::Backspace);
        }
        keys(&mut wp, "A1*3");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "2151");
        f(&mut wp, Func::Exit);
        let before = codes(&wp);
        assert!(before.contains("[Cell][Cell Opt:Lock][Formula:A1*3]15.00[Cell]c1"), "{before}");
        // typing, deleting, Enter in the cell: refused with a message
        for i in [Input::Char('x'), Input::Func(Func::Del), Input::Func(Func::Backspace), Input::Func(Func::Enter), Input::Func(Func::DelEol)] {
            go(&mut wp, 0, 1);
            f(&mut wp, Func::Right);
            wp.input(i.clone());
            assert_eq!(codes(&wp), before, "{i:?}");
            assert!(wp.message.as_deref().is_some_and(|m| m.contains("locked")), "{i:?}");
        }
        // the cursor moves through it, and the other cells are typed into as ever
        f(&mut wp, Func::Tab);
        assert!(wp.message.is_none());
        keys(&mut wp, "!");
        assert!(codes(&wp).contains("!c1"));
        // its formula still follows the cells it uses
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Del);
        keys(&mut wp, "7");
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "51");
        assert_eq!(text_of(&wp, 0, 1), "21.00");
        // 2 Format, 1 Cell, 6 Lock, 2 Off
        go(&mut wp, 0, 1);
        keys(&mut wp, "2152");
        f(&mut wp, Func::Exit);
        assert!(!codes(&wp).contains("[Cell Opt"));
        keys(&mut wp, "x");
        assert!(codes(&wp).contains("x21.00") && wp.message.is_none(), "{}", codes(&wp));
    }

    #[test]
    fn ignore_and_vertical_alignment() {
        // B1 has three lines; A1 and C1 one
        let mut wp = typed33(&["3", "b", "c", "2"]);
        go(&mut wp, 0, 1);
        f(&mut wp, Func::End);
        typed(&mut wp, "\nx\nx");
        let line_y = |wp: &Wp, r: usize, c: usize| {
            let e = wp.ed_ref();
            let t = parse(&e.doc.els, 0).unwrap();
            let l = &e.layout;
            let first = l.line_of(t.cell_range(&e.doc.els, r, c).1);
            (l.lines[first].y, l.lines[first].page)
        };
        let (top, bottom) = (line_y(&wp, 0, 0).0, line_y(&wp, 0, 1).0);
        assert!(bottom > top && line_y(&wp, 0, 2).0 == top);
        // 2 Format, 1 Cell, 4 Vertical Alignment: 2 Bottom, 3 Center, 1 Top
        go(&mut wp, 0, 2);
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "214");
        assert!(shown(&mut wp).contains("Vertical Alignment: 1 Top; 2 Bottom; 3 Center: 1"));
        keys(&mut wp, "2");
        assert!(codes(&wp).contains("[Cell][Cell Opt:Bottom]c"), "{}", codes(&wp));
        assert_eq!(line_y(&wp, 0, 2).0, bottom);
        // (on the text screen of 5.1 it stays at the top: measured)
        let s = shown(&mut wp);
        let rows: Vec<&str> = s.lines().filter(|l| l.contains('║') || l.contains('│')).collect();
        assert!(rows[0].contains('b') && rows[0].contains('c') && !rows[2].contains('c'), "{s}");
        keys(&mut wp, "2143");
        assert_eq!(line_y(&wp, 0, 2).0, (top + bottom) / 2);
        // in print the text stands where the layout has it
        let e = wp.ed_ref();
        let pages = crate::page::build_pages(&e.doc, &e.layout, &MonoMetrics);
        let y_of = |ch: char| pages[0].runs.iter().find(|r| r.text.contains(&ch)).map(|r| r.y);
        assert!(y_of('c') > y_of('b') && y_of('b').is_some(), "{:?} {:?}", y_of('b'), y_of('c'));
        keys(&mut wp, "2141");
        assert_eq!(line_y(&wp, 0, 2).0, top);
        assert!(!codes(&wp).contains("[Cell Opt"));
        // a cell as high as its row stays where it is
        go(&mut wp, 0, 1);
        keys(&mut wp, "2142");
        assert_eq!(line_y(&wp, 0, 1).0, bottom);
        // 1 Type, 2 Text: A2 = 2 is passed over by the subtotal in A3
        go(&mut wp, 2, 0);
        keys(&mut wp, "54");
        assert_eq!(text_of(&wp, 2, 0), "5.00");
        go(&mut wp, 1, 0);
        keys(&mut wp, "2112");
        assert!(codes(&wp).contains("[Cell Opt:Ignore]2"), "{}", codes(&wp));
        assert_eq!(text_of(&wp, 2, 0), "3.00");
        keys(&mut wp, "2111");
        assert_eq!(text_of(&wp, 2, 0), "5.00");
    }

    #[test]
    fn settings_of_cells_survive_table_edit() {
        let mut wp = typed33(&["1", "2", "3", "4", "5", "6", "7", "8", "9"]);
        go(&mut wp, 0, 0);
        f(&mut wp, Func::ColumnsTable);
        // table: Fixed; column B: Percent; A2 locked; then a formula in A1
        keys(&mut wp, "651f");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        go(&mut wp, 0, 1);
        keys(&mut wp, "2251p");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        go(&mut wp, 1, 0);
        keys(&mut wp, "2151");
        // lines of a cell with a formula and a number type are still its lines
        go(&mut wp, 0, 0);
        keys(&mut wp, "315");
        keys(&mut wp, "52C1*2");
        f(&mut wp, Func::Enter);
        let t = parse(&wp.ed_ref().doc.els, 0).unwrap();
        assert_eq!(t.fmt_of(&wp.ed_ref().doc.els, 0, 0).unwrap().1.lines[0], Some(LineStyle::Dotted));
        assert_eq!(text_of(&wp, 0, 0), "6.00");
        // justification finds its code among the others
        keys(&mut wp, "2133");
        keys(&mut wp, "2132");
        let c = codes(&wp);
        assert!(c.matches("[Just:Center]").count() == 1 && !c.contains("[Just:Right]"), "{c}");
        // deleting the first row and the first column keeps table and column types
        f(&mut wp, Func::Del);
        keys(&mut wp, "1");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Del);
        keys(&mut wp, "2");
        f(&mut wp, Func::Enter);
        let c = codes(&wp);
        assert!(c.contains("[Tbl Num Type:Fixed]") && c.contains("[Col Num Type:Percent]") && c.contains("500.00%") && c.contains("6.00[Row]"), "{c}");
        // joining cells: the joined cell keeps its own settings, the column types stay
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        let c = codes(&wp);
        assert!(c.contains("[Join:2x1]") && c.contains("[Tbl Num Type:Fixed]") && c.contains("[Col Num Type:Percent]"), "{c}");
        // copying text out of the table leaves the settings behind
        let e = wp.ed_ref();
        let part = copy_range(&e.doc.els, 2, e.doc.els.len() - 2);
        assert!(!part.iter().any(|e| matches!(e, El::Code(Code::NumType { .. } | Code::CellOpt(_) | Code::NumVal { .. }))));
    }
}
