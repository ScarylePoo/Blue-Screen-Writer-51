//! Table Edit, Ctrl-F4 Move: a block of cells, rows or columns are moved,
//! copied or deleted, and retrieved at the cursor.
//!
//! The work is done on the cell contents of the table (`contents` /
//! `rebuild`): what stands in a cell travels with it — its text, its
//! `[Join]`, its lines and shading, its settings.  The number type of a
//! column or of the table and the names stay where they are.

use super::*;
use std::cell::RefCell;

/// What Move works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Block,
    Row,
    Column,
}

pub(crate) const PARTS: [Part; 3] = [Part::Block, Part::Row, Part::Column];

type Cells = Vec<Vec<Vec<El>>>;

/// Cells taken with Move or Copy (rows × cells); for columns also their widths.
#[derive(Clone, Default)]
struct Clip {
    cells: Cells,
    widths: Vec<i32>,
    /// the settings of the rows or columns themselves (`[Row Fmt]`, `[Col Fmt]`): they travel too
    rowx: Vec<tblx::RowX>,
    colx: Vec<tblx::ColX>,
    /// the document they came from (its line styles: `carry`)
    from: crate::carry::Origin,
}

thread_local! {
    /// The last block, rows and columns that were moved or copied: what Retrieve brings back.
    static CLIPS: RefCell<[Option<Clip>; 3]> = const { RefCell::new([None, None, None]) };
}

const IN_THE_WAY: &str = "ERROR: Joined cells in the way — split them first (8 Split), or retrieve in another cell";
const NOTHING: &str = "ERROR: Nothing to retrieve — move or copy a block, a row or a column first";

/// Codes that belong to the place, not to what stands in the cell.
pub(super) fn stays(el: &El) -> bool {
    matches!(el, El::Code(Code::NumType { scope: NumScope::Column | NumScope::Table, .. } | Code::TblName { .. } | Code::TblX(tblx::TblX::Col(_) | tblx::TblX::Row(_))))
}

/// How many codes a cell starts with (its `[Join]`, lines, justification…).
pub(super) fn lead(cell: &[El]) -> usize {
    cell.iter().take_while(|el| matches!(el, El::Code(c) if !matches!(c, Code::HRt | Code::Tab))).count()
}

/// The `[Join]` of a cell: (index, columns, rows).
pub(super) fn lead_join(cell: &[El]) -> Option<(usize, usize, usize)> {
    cell[..lead(cell)].iter().enumerate().find_map(|(i, el)| match el {
        El::Code(Code::Join { cols, rows }) => Some((i, (*cols).max(1) as usize, (*rows).max(1) as usize)),
        _ => None,
    })
}

pub(super) fn put_join(cell: &mut Vec<El>, cols: usize, rows: usize) {
    if let Some((i, _, _)) = lead_join(cell) {
        cell.remove(i);
    }
    if cols * rows > 1 {
        cell.insert(0, El::Code(Code::Join { cols: cols.min(255) as u8, rows: rows.min(255) as u8 }));
    }
}

pub(super) fn just_of(el: &El) -> Option<Justify> {
    match el {
        El::Code(Code::Just(j)) => Some(*j),
        _ => None,
    }
}

fn strip_just(cell: &mut Vec<El>) {
    let n = lead(cell);
    let mut k = 0;
    cell.retain(|el| {
        k += 1;
        !(k <= n && just_of(el).is_some())
    });
}

/// Every cell gets its justification as a code of its own at its start,
/// so that it travels with the cell (in the text a cell only has one
/// where its justification changes).
pub(super) fn explicit(e: &Editor, t: &Table, cells: &mut Cells) {
    for (r, row) in cells.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            let at = t.cell_range(&e.doc.els, r, c).0 + lead(cell);
            let j = e.format_state_at(at).just;
            strip_just(cell);
            cell.insert(0, El::Code(Code::Just(j)));
        }
    }
}

/// The other way round: a `[Just]` only where the justification changes.
/// `run` is the one in effect in front of the table; returns the one
/// behind its last cell.
fn implicit(cells: &mut Cells, mut run: Justify) -> Justify {
    for cell in cells.iter_mut().flatten() {
        let want = cell[..lead(cell)].iter().find_map(just_of).unwrap_or(run);
        strip_just(cell);
        if want != run {
            let at = cell.iter().take_while(|el| is_table_code(el)).count();
            cell.insert(at, El::Code(Code::Just(want)));
        }
        run = cell.iter().rev().find_map(just_of).unwrap_or(want);
    }
    run
}

/// Empty a cell, but for what `f` keeps (and its justification).
fn keep(cell: &mut Vec<El>, f: impl Fn(&El) -> bool) {
    let j = cell.first().filter(|el| just_of(el).is_some()).cloned();
    cell.retain(f);
    cell.splice(0..0, j);
}

/// Take row `k` out.  A joined cell that reaches over it gets shorter;
/// one that starts in it goes on in the row below.
pub(super) fn take_row(cells: &mut Cells, k: usize) -> Vec<Vec<El>> {
    for (r, row) in cells.iter_mut().enumerate().take(k) {
        for cell in row.iter_mut() {
            if let Some((_, cs, rs)) = lead_join(cell).filter(|j| r + j.2 > k) {
                put_join(cell, cs, rs - 1);
            }
        }
    }
    for c in 0..cells[k].len() {
        if let Some((_, cs, rs)) = lead_join(&cells[k][c]).filter(|j| j.2 > 1) {
            put_join(&mut cells[k][c], cs, 1);
            if let Some(below) = cells.get_mut(k + 1).and_then(|row| row.get_mut(c)) {
                put_join(below, cs, rs - 1);
            }
        }
    }
    cells.remove(k)
}

/// Put a row in front of row `k`.  A joined cell that reaches over this
/// place gets longer.
fn put_row(cells: &mut Cells, k: usize, row: Vec<Vec<El>>) {
    let k = k.min(cells.len());
    for (r, row) in cells.iter_mut().enumerate().take(k) {
        for cell in row.iter_mut() {
            if let Some((_, cs, rs)) = lead_join(cell).filter(|j| r + j.2 > k) {
                put_join(cell, cs, rs + 1);
            }
        }
    }
    cells.insert(k, row);
}

/// Take column `k` out: one cell per row.
pub(super) fn take_col(cells: &mut Cells, k: usize) -> Vec<Vec<El>> {
    let mut out = Vec::new();
    for row in cells.iter_mut() {
        if k >= row.len() {
            out.push(Vec::new());
            continue;
        }
        for (c, cell) in row.iter_mut().enumerate().take(k) {
            if let Some((_, cs, rs)) = lead_join(cell).filter(|j| c + j.1 > k) {
                put_join(cell, cs - 1, rs);
            }
        }
        if let Some((_, cs, rs)) = lead_join(&row[k]).filter(|j| j.1 > 1) {
            put_join(&mut row[k], 1, rs);
            if let Some(next) = row.get_mut(k + 1) {
                put_join(next, cs - 1, rs);
            }
        }
        out.push(row.remove(k));
    }
    out
}

/// Put a column (one cell per row) in front of column `k`.
fn put_col(cells: &mut Cells, k: usize, col: Vec<Vec<El>>) {
    for (row, new) in cells.iter_mut().zip(col) {
        let k = k.min(row.len());
        for (c, cell) in row.iter_mut().enumerate().take(k) {
            if let Some((_, cs, rs)) = lead_join(cell).filter(|j| c + j.1 > k) {
                put_join(cell, cs + 1, rs);
            }
        }
        row.insert(k, new);
    }
}

/// Write the table back from `cells` (as `explicit` left them) with the
/// column widths `cols`, and calculate it again.
pub(super) fn write(e: &mut Editor, t: &Table, mut cells: Cells, cols: Vec<i32>) {
    let base = e.format_state_at(t.def).just;
    // the justification behind the table stays what it was
    let mut p = (t.off + 1).min(e.doc.els.len());
    while e.doc.els.get(p).is_some_and(|el| just_of(el).is_some()) {
        p += 1;
    }
    let tail = e.format_state_at(p).just;
    let run = implicit(&mut cells, base);
    rebuild(e, &Table { cols, ..t.clone() }, cells);
    if let Some(t) = parse(&e.doc.els, t.def) {
        let q = t.off + 1;
        if run != tail && t.off < e.doc.els.len() && !e.doc.els.get(q).is_some_and(|el| just_of(el).is_some()) {
            e.doc.els.insert(q, El::Code(Code::Just(tail)));
        }
    }
    crate::math::calc_table(&mut e.doc.els, t.def);
    e.modified = true;
    e.relayout();
}

/// The cursor to cell (r, c) of the table at `def`, or the nearest there
/// is; in a joined cell to where it starts.
pub(super) fn settle(e: &mut Editor, def: usize, r: usize, c: usize) {
    let Some(t) = parse(&e.doc.els, def) else { return };
    let r = r.min(t.rows.len().saturating_sub(1));
    // (a table that is not whole: a row without cells, or none)
    let Some(c) = t.rows.get(r).filter(|row| !row.is_empty()).map(|row| c.min(row.len() - 1)) else { return };
    let (r, c) = match t.slots(&e.doc.els).get(r).and_then(|row| row.get(c)) {
        Some(Slot::Covered { r, c }) => (*r, *c),
        _ => (r, c),
    };
    goto_cell(e, &t, r, c);
}

/// Move (`act` 0), Copy (1) or Delete (2) the block of cells, the rows
/// or the columns from `from` (Block on; otherwise the cursor's) to the
/// cursor.  Returns whether there is something to retrieve now.
///
/// Move and Copy keep what they took for Retrieve.  Moving a block
/// empties its cells; deleting one removes their text and leaves their
/// lines, joins and settings.  Rows and columns are taken out of the table.
pub(crate) fn move_copy(wp: &mut Wp, part: Part, act: usize, from: Option<(usize, usize)>) -> bool {
    let res = TableEdit::with_table(wp, |e, t, r, c| -> Result<(), &'static str> {
        let slots = t.slots(&e.doc.els);
        let a = from.unwrap_or((r, c));
        let (r0, r1, c0, c1) = match part {
            Part::Block => area(&t, &slots, a, (r, c)),
            Part::Row => (a.0.min(r), a.0.max(r).min(t.rows.len() - 1), 0, t.cols.len() - 1),
            Part::Column => (0, t.rows.len() - 1, a.1.min(c), a.1.max(c).min(t.cols.len() - 1)),
        };
        let removes = act != 1 && part != Part::Block;
        if removes && ((part == Part::Row && r1 - r0 + 1 >= t.rows.len()) || (part == Part::Column && c1 - c0 + 1 >= t.cols.len())) {
            return Err(KEEP_ONE);
        }
        let def = t.def;
        let info = tblx::Info::of(&e.doc.els, &t);
        if act != 1 {
            e.snapshot();
        }
        if removes {
            let (rows, cols) = if part == Part::Row { (r0..r1 + 1, 0..0) } else { (0..0, c0..c1 + 1) };
            crate::math::keep_types(&mut e.doc.els, def, rows.clone(), cols.clone());
            tblx::keep(&mut e.doc.els, def, rows, cols);
        }
        // (a table that no longer reads: the text may have changed, the editor is told)
        let Some(t) = parse(&e.doc.els, def) else {
            e.dirty();
            return Ok(());
        };
        let mut cells = contents(&e.doc.els, &t);
        explicit(e, &t, &mut cells);
        let mut cols = t.cols.clone();
        let mut clip = Clip { from: crate::carry::Origin::of(&e.doc), ..Clip::default() };
        match part {
            Part::Row => clip.rowx = (r0..=r1).map(|k| info.row(k)).collect(),
            Part::Column => clip.colx = (c0..=c1).map(|k| info.col(k)).collect(),
            Part::Block => {}
        }
        match part {
            Part::Block => {
                for row in cells.iter_mut().take(r1 + 1).skip(r0) {
                    let mut taken = Vec::new();
                    for cell in row.iter_mut().take(c1 + 1).skip(c0) {
                        taken.push(cell.clone());
                        match act {
                            0 => keep(cell, stays),
                            2 => keep(cell, |x| stays(x) || matches!(x, El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_)))),
                            _ => {}
                        }
                    }
                    clip.cells.push(taken);
                }
            }
            Part::Row => {
                for k in r0..=r1 {
                    if act == 1 {
                        // (a copy of a row is one row high)
                        let mut row = cells[k].clone();
                        for cell in row.iter_mut() {
                            if let Some((_, cs, _)) = lead_join(cell) {
                                put_join(cell, cs, 1);
                            }
                        }
                        clip.cells.push(row);
                    } else {
                        clip.cells.push(take_row(&mut cells, r0));
                    }
                }
            }
            Part::Column => {
                clip.widths = cols[c0..=c1].to_vec();
                clip.cells = vec![Vec::new(); cells.len()];
                for k in c0..=c1 {
                    let col: Vec<Vec<El>> = if act == 1 {
                        cells
                            .iter()
                            .map(|row| {
                                let mut cell = row.get(k).cloned().unwrap_or_default();
                                if let Some((_, _, rs)) = lead_join(&cell) {
                                    put_join(&mut cell, 1, rs);
                                }
                                cell
                            })
                            .collect()
                    } else {
                        take_col(&mut cells, c0)
                    };
                    for (row, cell) in clip.cells.iter_mut().zip(col) {
                        row.push(cell);
                    }
                }
                if act != 1 {
                    let freed: i32 = cols.drain(c0..=c1).sum();
                    // (deleted for good: the table keeps its width)
                    if let (2, Some(last)) = (act, cols.last_mut()) {
                        *last += freed;
                    }
                }
            }
        }
        for cell in clip.cells.iter_mut().flatten() {
            cell.retain(|x| !stays(x));
        }
        if act != 2 {
            CLIPS.with(|c| c.borrow_mut()[part as usize] = Some(clip));
        }
        if act != 1 {
            write(e, &t, cells, cols);
            // (formulas follow their cells)
            match part {
                Part::Row => tblops::shift(&mut e.doc.els, def, tblops::Shift::Rows { at: r0, n: -((r1 - r0 + 1) as isize) }),
                Part::Column => tblops::shift(&mut e.doc.els, def, tblops::Shift::Cols { at: c0, n: -((c1 - c0 + 1) as isize) }),
                Part::Block => {}
            }
            // (the formulas were rewritten in place: the editor is told)
            if part != Part::Block {
                e.relayout();
            }
            // (the cursor stays in its row when columns go, in its column when rows go)
            let (tr, tc) = match part {
                Part::Block => (r, c),
                Part::Row => (r0, c),
                Part::Column => (r, c0),
            };
            settle(e, def, tr, tc);
        }
        Ok(())
    });
    match res {
        Some(Err(m)) => {
            wp.flash(m);
            false
        }
        Some(Ok(())) => act != 2,
        None => false,
    }
}

/// Line style `k` of document `key` was deleted: the rows, columns and
/// blocks taken from it read as before (those of other documents stay).
pub(crate) fn line_deleted(key: u64, k: usize) {
    CLIPS.with(|c| {
        for clip in c.borrow_mut().iter_mut().flatten() {
            let mut all: Vec<El> = clip.cells.iter().flatten().flatten().cloned().collect();
            if clip.from.line_deleted(key, k, &mut all) {
                let mut it = all.into_iter();
                for x in clip.cells.iter_mut().flatten().flatten() {
                    *x = it.next().unwrap_or_else(|| x.clone());
                }
            }
        }
    });
}

/// Retrieve what Move or Copy took last: a block over the cells from the
/// cursor on (to the right and down, as far as the table goes), rows
/// above the cursor's row, columns to the left of its column.
pub(crate) fn retrieve(wp: &mut Wp, part: Part) {
    let Some(mut clip) = CLIPS.with(|c| c.borrow()[part as usize].clone()) else {
        wp.flash(NOTHING);
        return;
    };
    // (its line styles as this document has them, as for any paste)
    for cell in clip.cells.iter_mut().flatten() {
        crate::carry::bring(&clip.from, &wp.ed_ref().doc, cell);
        crate::linefill::fit_in(&wp.ed_ref().doc, cell);
    }
    let err = TableEdit::with_table(wp, |e, t, r, c| -> Option<&'static str> {
        let mut cells = contents(&e.doc.els, &t);
        let (nrows, ncols) = (cells.len(), t.cols.len());
        let mut cols = t.cols.clone();
        // the block's place in this table
        let h = clip.cells.len().min(nrows - r);
        let w = clip.cells.first().map_or(0, |row| row.len()).min(ncols - c);
        if part == Part::Block {
            // a joined cell must lie in it as a whole, or not at all
            let slots = t.slots(&e.doc.els);
            for (ar, row) in slots.iter().enumerate() {
                for (ac, slot) in row.iter().enumerate() {
                    let Slot::Anchor { cols, rows } = *slot else { continue };
                    let touches = ar < r + h && ar + rows > r && ac < c + w && ac + cols > c;
                    let inside = ar >= r && ar + rows <= r + h && ac >= c && ac + cols <= c + w;
                    if touches && !inside {
                        return Some(IN_THE_WAY);
                    }
                }
            }
        }
        e.snapshot();
        // (formulas follow their cells; those that come in are as they were)
        match part {
            Part::Row => tblops::shift(&mut e.doc.els, t.def, tblops::Shift::Rows { at: r, n: clip.cells.len() as isize }),
            Part::Column => tblops::shift(&mut e.doc.els, t.def, tblops::Shift::Cols { at: c, n: clip.widths.len() as isize }),
            Part::Block => {}
        }
        if part != Part::Block {
            cells = contents(&e.doc.els, &t);
        }
        explicit(e, &t, &mut cells);
        match part {
            Part::Row => {
                for (i, row) in clip.cells.iter().enumerate() {
                    let mut row = row.clone();
                    row.resize(ncols, Vec::new());
                    put_row(&mut cells, r + i, row);
                }
            }
            Part::Column => {
                for (j, width) in clip.widths.iter().enumerate() {
                    let col = (0..nrows).map(|rr| clip.cells.get(rr).and_then(|row| row.get(j)).cloned().unwrap_or_default()).collect();
                    put_col(&mut cells, c + j, col);
                    cols.insert((c + j).min(cols.len()), *width);
                }
                // a table that would get wider than the text (or than it was) is squeezed
                let f = e.format_state_at(t.def);
                let room = (e.doc.init.page_width - f.left - f.right).max(t.cols.iter().sum());
                let total: i32 = cols.iter().sum();
                if total > room {
                    for w in cols.iter_mut() {
                        *w = ((*w as i64 * room as i64 / total as i64) as i32).max(240);
                    }
                }
            }
            Part::Block => {
                for (i, row) in clip.cells.iter().enumerate().take(h) {
                    for (j, cell) in row.iter().enumerate().take(w) {
                        let mut cell = cell.clone();
                        if let Some((_, cs, rs)) = lead_join(&cell) {
                            put_join(&mut cell, cs.min(w - j), rs.min(h - i));
                        }
                        let Some(dst) = cells[r + i].get_mut(c + j) else { continue };
                        dst.retain(stays);
                        dst.extend(cell);
                    }
                }
            }
        }
        write(e, &t, cells, cols);
        // the rows and columns that came in get their own settings again
        let rowx: Vec<(usize, tblx::RowX)> = clip.rowx.iter().enumerate().map(|(i, x)| (r + i, *x)).collect();
        let colx: Vec<(usize, tblx::ColX)> = clip.colx.iter().enumerate().map(|(j, x)| (c + j, *x)).collect();
        if rowx.iter().any(|x| x.1 != Default::default()) || colx.iter().any(|x| x.1 != Default::default()) {
            tblx::write(&mut e.doc.els, t.def, &[], &colx, &rowx, &[]);
            e.relayout();
        }
        settle(e, t.def, r, c);
        None
    });
    if let Some(Some(m)) = err {
        wp.flash(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn f(wp: &mut Wp, func: Func) {
        wp.input(Input::Func(func));
    }

    /// Table Edit, Move (5.1 keys: part 1..3, then 1 Move, 2 Copy, 3
    /// Delete; or 4 Retrieve and the part); in 6.2 the boxes Move (part,
    /// then Move, Copy or Retrieve) and Delete (Del; Block, Rows or Columns, OK).
    fn mv(wp: &mut Wp, k51: &str) {
        let k: Vec<char> = k51.chars().collect();
        if !crate::dlg::on() {
            f(wp, Func::Move);
            return keys(wp, k51);
        }
        match (k[0], k[1]) {
            ('4', part) => {
                f(wp, Func::Move);
                keys(wp, &format!("{part}e"));
            }
            (part, '3') => {
                f(wp, Func::Del);
                keys(wp, match part {
                    '1' => "3",
                    '2' => "2",
                    _ => "1",
                });
                f(wp, Func::Exit);
            }
            (part, act) => {
                f(wp, Func::Move);
                keys(wp, &format!("{part}{}", if act == '1' { 'm' } else { 'p' }));
            }
        }
    }

    /// Table Edit in a 3×3 table a1…c3, the cursor in cell (r, c); `boxes`: the 6.2 interface.
    fn edit33(boxes: bool, r: usize, c: usize) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxes);
        let mut wp = Wp::new(80, 25);
        if boxes {
            wp.settings.interface = "62".into();
        }
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "213");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        f(&mut wp, Func::Enter);
        // (6.2: the box Create Table, OK)
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        for (k, cell) in ["a1", "b1", "c1", "a2", "b2", "c2", "a3", "b3", "c3"].iter().enumerate() {
            if k > 0 {
                f(&mut wp, Func::Tab);
            }
            keys(&mut wp, cell);
        }
        go(&mut wp, r, c);
        // (6.2: Alt-F11 is Table Edit; Alt-F7 opens Columns/Tables in a table too)
        if boxes {
            wp.input(Input::Func(Func::Other(crate::keys::K62_TABLE_EDIT)));
        } else {
            f(&mut wp, Func::ColumnsTable);
        }
        wp
    }

    fn go(wp: &mut Wp, r: usize, c: usize) {
        let e = wp.ed();
        let t = table_at(&e.doc.els, e.cursor).unwrap();
        goto_cell(e, &t, r, c);
    }

    /// The table as text: cells with their codes, `|` between cells, ` / ` between rows.
    fn grid(wp: &Wp) -> String {
        let els = &wp.ed_ref().doc.els;
        let t = parse(els, 0).unwrap();
        let cell = |v: &Vec<El>| -> String {
            v.iter()
                .map(|e| match e {
                    El::Ch(c) => c.to_string(),
                    El::Code(c) => crate::reveal::code_text(c),
                })
                .collect()
        };
        contents(els, &t).iter().map(|row| row.iter().map(cell).collect::<Vec<_>>().join("|")).collect::<Vec<_>>().join(" / ")
    }

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    const PLAIN: &str = "a1|b1|c1 / a2|b2|c2 / a3|b3|c3";

    /// A moved row keeps its `[Row Fmt]`, a moved column its `[Col Fmt]`;
    /// the rows and columns that stay keep theirs.
    #[test]
    fn a_moved_row_or_column_keeps_its_own_format() {
        let info = |wp: &Wp| {
            let e = wp.ed_ref();
            let t = table_at(&e.doc.els, e.cursor).unwrap();
            tblx::Info::of(&e.doc.els, &t)
        };
        let set = |wp: &mut Wp| {
            let e = wp.ed();
            let t = table_at(&e.doc.els, e.cursor).unwrap();
            let fixed = tblx::RowX { height: Some(900), single: true, mar: None };
            let low = tblx::RowX { height: Some(400), ..Default::default() };
            let bold = tblx::ColX { attrs: Attr::Bold.bit(), ..Default::default() };
            let ital = tblx::ColX { attrs: Attr::Italic.bit(), ..Default::default() };
            tblx::write(&mut e.doc.els, t.def, &[], &[(0, bold), (2, ital)], &[(0, fixed), (2, low)], &[]);
            e.relayout();
            (fixed, low, bold, ital)
        };
        let none = (tblx::RowX::default(), tblx::ColX::default());
        // the first row goes below the second
        let mut wp = edit33(false, 0, 1);
        let (fixed, low, bold, ital) = set(&mut wp);
        f(&mut wp, Func::Move);
        keys(&mut wp, "21");
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        assert!(grid(&wp).contains("a2|b2|") && grid(&wp).contains("a1|b1|c1 / "), "{}", grid(&wp));
        let n = info(&wp);
        assert_eq!([n.row(0), n.row(1), n.row(2)], [none.0, fixed, low]);
        assert_eq!([n.col(0), n.col(1), n.col(2)], [bold, none.1, ital]);
        // a copy of it takes the format along as well
        f(&mut wp, Func::Move);
        keys(&mut wp, "22");
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Enter);
        let n = info(&wp);
        assert_eq!([n.row(0), n.row(1), n.row(2), n.row(3)], [fixed, none.0, fixed, low]);
        // the first column goes behind the second
        let mut wp = edit33(false, 0, 0);
        set(&mut wp);
        f(&mut wp, Func::Move);
        keys(&mut wp, "31");
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Enter);
        assert!(grid(&wp).contains("b2|a2|c2"), "{}", grid(&wp));
        let n = info(&wp);
        assert_eq!([n.col(0), n.col(1), n.col(2)], [none.1, bold, ital]);
        assert_eq!([n.row(0), n.row(1), n.row(2)], [fixed, none.0, low]);
    }

    /// Review 5B, 5: a row copied, a line style of the document deleted,
    /// the row retrieved: its cell lines keep their line style (the clip
    /// follows the delete as the text does); from another document they
    /// are fitted to this one (a single line where it has no such style).
    #[test]
    fn retrieved_rows_keep_their_line_styles() {
        use crate::linefill::{LineDef, Pen, SINGLE, USER};
        let lb = |wp: &Wp| -> Vec<u8> {
            let mut v = vec![];
            for e in &wp.ed_ref().doc.els {
                if let El::Code(Code::TblX(tblx::TblX::Look(l))) = e {
                    v.extend(l.pens.iter().flatten().map(|p| p.style));
                }
            }
            v
        };
        let mut wp = edit33(false, 0, 0);
        {
            let e = wp.ed();
            e.doc.line_defs = ["LA", "LB", "LC"].iter().map(|n| LineDef { name: n.to_string(), pattern: vec![], width: 10 + n.len() as i32 }).collect();
            let at = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::Cell))).unwrap() + 1;
            e.doc.els.insert(at, El::Code(Code::TblX(tblx::TblX::Look(tblx::LookX { pens: [Some(Pen::of(USER + 1)), None, None, None], fill: None }))));
            e.relayout();
        }
        go(&mut wp, 0, 0);
        mv(&mut wp, "22");
        f(&mut wp, Func::Cancel);
        crate::linefill_ui::delete_line_def(&mut wp, 0);
        assert_eq!(lb(&wp), [USER], "the original row: LB, now the first");
        mv(&mut wp, "42");
        assert_eq!(lb(&wp), [USER, USER], "the retrieved row is LB too, not LC");
        // into another document without these line styles: single
        wp.close_menus();
        assert!(wp.switch_to(1));
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "213");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::ColumnsTable);
        mv(&mut wp, "42");
        assert_eq!(lb(&wp), [SINGLE]);
        wp.close_menus();
    }

    #[test]
    fn rows_move_copy_delete_and_retrieve_in_both_interfaces() {
        for boxes in [false, true] {
            // Move: the row leaves the table, Enter puts it in above the cursor's row
            let mut wp = edit33(boxes, 0, 1);
            f(&mut wp, Func::Move);
            assert!(screen(&wp).contains(if boxes { "2. ( ) Row" } else { "Move: 1 Block; 2 Row; 3 Column; 4 Retrieve: 0" }), "{}", screen(&wp));
            keys(&mut wp, if boxes { "2m" } else { "21" });
            assert_eq!(grid(&wp), "a2|b2|c2 / a3|b3|c3");
            assert!(screen(&wp).contains("Move cursor; press Enter to retrieve."), "{}", screen(&wp));
            f(&mut wp, Func::Down);
            f(&mut wp, Func::Enter);
            assert_eq!(grid(&wp), "a2|b2|c2 / a1|b1|c1 / a3|b3|c3");
            assert!(!screen(&wp).contains("press Enter to retrieve"));
            // Retrieve brings the same row once more
            mv(&mut wp, "42");
            assert_eq!(grid(&wp), "a2|b2|c2 / a1|b1|c1 / a1|b1|c1 / a3|b3|c3");
            // every step is one undo step
            wp.ed().undo();
            assert_eq!(grid(&wp), "a2|b2|c2 / a1|b1|c1 / a3|b3|c3");
            // Copy leaves the table as it is until Enter
            let mut wp = edit33(boxes, 2, 0);
            mv(&mut wp, "22");
            assert_eq!(grid(&wp), PLAIN);
            go(&mut wp, 0, 2);
            f(&mut wp, Func::Enter);
            assert_eq!(grid(&wp), "a3|b3|c3 / a1|b1|c1 / a2|b2|c2 / a3|b3|c3");
            // Delete; with Block on all the rows the block reaches
            let mut wp = edit33(boxes, 0, 0);
            f(&mut wp, Func::Block);
            f(&mut wp, Func::Down);
            mv(&mut wp, "23");
            assert_eq!(grid(&wp), "a3|b3|c3");
            assert!(!screen(&wp).contains("press Enter to retrieve"));
            // the last row stays
            mv(&mut wp, "23");
            assert_eq!(grid(&wp), "a3|b3|c3");
            assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR")));
            // Esc ends the waiting for Enter, not Table Edit
            let mut wp = edit33(boxes, 0, 0);
            mv(&mut wp, "22");
            f(&mut wp, Func::Cancel);
            assert!(wp.has_screens() && !screen(&wp).contains("press Enter to retrieve"));
            f(&mut wp, Func::Enter);
            assert_eq!(grid(&wp), PLAIN);
        }
        crate::dlg::set(false);
    }

    #[test]
    fn columns_move_copy_delete_and_retrieve_in_both_interfaces() {
        for boxes in [false, true] {
            let mut wp = edit33(boxes, 1, 0);
            let widths = |wp: &Wp| parse(&wp.ed_ref().doc.els, 0).unwrap().cols;
            let before = widths(&wp);
            mv(&mut wp, "31");
            assert_eq!(grid(&wp), "b1|c1 / b2|c2 / b3|c3");
            assert_eq!(widths(&wp), before[1..].to_vec());
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Enter);
            assert_eq!(grid(&wp), "b1|a1|c1 / b2|a2|c2 / b3|a3|c3");
            assert_eq!(widths(&wp), before, "a moved column keeps its width");
            // Copy: the table does not get wider than the text
            mv(&mut wp, "32");
            go(&mut wp, 0, 0);
            f(&mut wp, Func::Enter);
            assert_eq!(grid(&wp), "a1|b1|a1|c1 / a2|b2|a2|c2 / a3|b3|a3|c3");
            assert!(widths(&wp).iter().sum::<i32>() <= before.iter().sum::<i32>());
            // Delete: the last column takes the room
            go(&mut wp, 0, 2);
            mv(&mut wp, "33");
            assert_eq!(grid(&wp), "a1|b1|c1 / a2|b2|c2 / a3|b3|c3");
            // Retrieve without Enter: the column copied last
            go(&mut wp, 2, 2);
            mv(&mut wp, "43");
            assert_eq!(grid(&wp), "a1|b1|a1|c1 / a2|b2|a2|c2 / a3|b3|a3|c3");
        }
        crate::dlg::set(false);
    }

    #[test]
    fn blocks_move_copy_delete_and_retrieve_in_both_interfaces() {
        for boxes in [false, true] {
            // Copy a1..b2 over b2..c3
            let mut wp = edit33(boxes, 0, 0);
            f(&mut wp, Func::Block);
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Down);
            mv(&mut wp, "12");
            assert_eq!(grid(&wp), PLAIN);
            go(&mut wp, 1, 1);
            f(&mut wp, Func::Enter);
            assert_eq!(grid(&wp), "a1|b1|c1 / a2|a1|b1 / a3|a2|b2");
            // at the edge of the table: as much as fits
            go(&mut wp, 2, 2);
            mv(&mut wp, "41");
            assert_eq!(grid(&wp), "a1|b1|c1 / a2|a1|b1 / a3|a2|a1");
            // Move empties the cells it takes; without Block on it is the cell
            let mut wp = edit33(boxes, 0, 0);
            mv(&mut wp, "11");
            assert_eq!(grid(&wp), "|b1|c1 / a2|b2|c2 / a3|b3|c3");
            go(&mut wp, 2, 2);
            f(&mut wp, Func::Enter);
            assert_eq!(grid(&wp), "|b1|c1 / a2|b2|c2 / a3|b3|a1");
            // Delete removes the text
            go(&mut wp, 1, 0);
            f(&mut wp, Func::Block);
            f(&mut wp, Func::Right);
            mv(&mut wp, "13");
            assert_eq!(grid(&wp), "|b1|c1 / ||c2 / a3|b3|a1");
        }
        // 6.2 has the single cell as 4 Cell
        let mut wp = edit33(true, 1, 1);
        f(&mut wp, Func::Move);
        assert!(screen(&wp).contains("4. (■) Cell"), "{}", screen(&wp));
        // (Copy of a cell: the box Copy Cell, To Cell)
        keys(&mut wp, "p");
        assert!(screen(&wp).contains("Copy Cell") && screen(&wp).contains("1. (■) To Cell"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Enter);
        assert_eq!(grid(&wp), "b2|b1|c1 / a2|b2|c2 / a3|b3|c3");
        // nothing taken yet (a thread of its own has no block, row or column)
        std::thread::spawn(|| {
            let mut wp = edit33(false, 0, 0);
            f(&mut wp, Func::Move);
            keys(&mut wp, "42");
            assert!(wp.message.as_deref().is_some_and(|m| m.contains("Nothing to retrieve")));
            assert_eq!(grid(&wp), PLAIN);
        })
        .join()
        .unwrap();
        crate::dlg::set(false);
    }

    #[test]
    fn joined_cells_and_cell_lines_travel_with_their_cells() {
        // a1+b1 joined, a2 with a double line on its left, b2 shaded
        let mut wp = edit33(false, 0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        go(&mut wp, 1, 0);
        keys(&mut wp, "314");
        go(&mut wp, 1, 1);
        keys(&mut wp, "381");
        let g0 = grid(&wp);
        let row = |g: &str, k: usize| g.split(" / ").nth(k).unwrap().to_string();
        assert!(row(&g0, 0).starts_with("[Join:2x1]a1") && row(&g0, 1).contains("[Cell Lines") && row(&g0, 1).matches("[Cell Lines").count() == 2, "{g0}");
        // rows: the joined row to the end, the row with the lines to the top
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Move);
        keys(&mut wp, "21");
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        assert_eq!(grid(&wp), format!("{} / {} / {}", row(&g0, 1), row(&g0, 0), row(&g0, 2)));
        let slots = |wp: &Wp| parse(&wp.ed_ref().doc.els, 0).unwrap().slots(&wp.ed_ref().doc.els);
        assert_eq!(slots(&wp)[1][0], Slot::Anchor { cols: 2, rows: 1 });
        assert_eq!(slots(&wp)[1][1], Slot::Covered { r: 1, c: 0 });
        // a copy of the row has them too
        f(&mut wp, Func::Move);
        keys(&mut wp, "22");
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Enter);
        assert_eq!(row(&grid(&wp), 0), row(&g0, 0));
        assert_eq!(slots(&wp)[0][0], Slot::Anchor { cols: 2, rows: 1 });
        // a block: the joined cell is taken as a whole and arrives joined
        let mut wp = edit33(false, 0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        keys(&mut wp, "314");
        f(&mut wp, Func::Move);
        keys(&mut wp, "12");
        go(&mut wp, 2, 1);
        f(&mut wp, Func::Enter);
        let g = grid(&wp);
        assert_eq!(row(&g, 2), format!("a3|{}|", row(&g, 0).split('|').next().unwrap()), "{g}");
        assert!(row(&g, 2).contains("[Join:2x1]") && row(&g, 2).contains("[Cell Lines"), "{g}");
        assert_eq!(slots(&wp)[2][1], Slot::Anchor { cols: 2, rows: 1 });
        // …but not half over another joined cell
        go(&mut wp, 1, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Move);
        keys(&mut wp, "12");
        go(&mut wp, 2, 0);
        let before = grid(&wp);
        f(&mut wp, Func::Enter);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("Joined cells in the way")), "{:?}", wp.message);
        assert_eq!(grid(&wp), before);
        // a column out of a cell joined across: the joined cell gets narrower
        let mut wp = edit33(false, 0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        go(&mut wp, 1, 1);
        f(&mut wp, Func::Move);
        keys(&mut wp, "31");
        assert_eq!(slots(&wp)[0], vec![Slot::Anchor { cols: 2, rows: 1 }, Slot::Covered { r: 0, c: 0 }]);
        // …and wider again when the column comes back inside it
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Enter);
        assert_eq!(slots(&wp)[0][0], Slot::Anchor { cols: 3, rows: 1 });
        assert!(grid(&wp).ends_with("a2|b2|c2 / a3|b3|c3"), "{}", grid(&wp));
        // a row out of a cell joined downwards, and the row the joined cell starts in
        let mut wp = edit33(false, 0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Down);
        keys(&mut wp, "7y");
        go(&mut wp, 1, 1);
        f(&mut wp, Func::Move);
        keys(&mut wp, "23");
        assert_eq!(slots(&wp)[0][0], Slot::Anchor { cols: 1, rows: 2 });
        go(&mut wp, 0, 1);
        f(&mut wp, Func::Move);
        keys(&mut wp, "23");
        assert_eq!(slots(&wp), vec![vec![Slot::Normal; 3]]);
        crate::dlg::set(false);
    }

    #[test]
    fn justification_of_a_cell_travels_with_it() {
        // b2 flush right
        let mut wp = edit33(false, 1, 1);
        keys(&mut wp, "2cjr");
        let just = |wp: &Wp, r: usize, c: usize| {
            let e = wp.ed_ref();
            let t = parse(&e.doc.els, 0).unwrap();
            let (a, b) = t.cell_range(&e.doc.els, r, c);
            e.format_state_at(a + lead(&e.doc.els[a..b])).just
        };
        let all = |wp: &Wp| (0..3).flat_map(|r| (0..3).map(move |c| (r, c))).filter(|&(r, c)| just(wp, r, c) == Justify::Right).collect::<Vec<_>>();
        assert_eq!(all(&wp), vec![(1, 1)]);
        let after = |wp: &Wp| {
            let e = wp.ed_ref();
            e.format_state_at(e.doc.els.len()).just
        };
        let behind = after(&wp);
        // its row to the top
        f(&mut wp, Func::Move);
        keys(&mut wp, "21");
        go(&mut wp, 0, 0);
        f(&mut wp, Func::Enter);
        assert_eq!(all(&wp), vec![(0, 1)]);
        // its column to the end… in front of the last one
        go(&mut wp, 0, 1);
        f(&mut wp, Func::Move);
        keys(&mut wp, "31");
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Enter);
        assert_eq!(all(&wp), vec![(0, 1)]);
        assert_eq!(grid(&wp).replace("[Just:Right]", "").replace("[Just:Full]", "").replace("[Just:Left]", ""), "a2|b2|c2 / a1|b1|c1 / a3|b3|c3");
        // the cell alone into the last cell of the table (the emptied
        // cell stays as it was set): the text behind the table keeps its own
        f(&mut wp, Func::Move);
        keys(&mut wp, "11");
        go(&mut wp, 2, 2);
        f(&mut wp, Func::Enter);
        assert_eq!(all(&wp), vec![(0, 1), (2, 2)]);
        assert_eq!(after(&wp), behind);
    }
}
