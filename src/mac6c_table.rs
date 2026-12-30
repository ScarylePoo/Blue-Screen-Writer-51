//! Product commands of the 6.x macro language (see `mac6c.rs`): tables,
//! text columns, math columns, floating cells and spreadsheet import.
//!
//! The table commands work on the cell of the cursor, or, with Block on
//! inside the table, on the cells from where the block started to the
//! cursor; such a command ends the block, as Table Edit does.  The table
//! editor itself is not needed: the commands call what its choices call.

use crate::columns::{self, GoCol};
use crate::doc::*;
use crate::editor::Editor;
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, Stop, err, ok};
use crate::mac6c::{attr_of, code, ed, mark_prev};
use crate::math;
use crate::linefill::{self, Fill, Pen};
use crate::tables::tblx::{self, DecPos};
use crate::tables::{self, Part, Slot, Table, Which, tblops};
use crate::ui::Wp;
use std::cell::{Cell, RefCell};

thread_local! {
    /// TableMove / TableCopy: what TableMoveModeEnd retrieves.
    static PENDING: Cell<Option<Part>> = const { Cell::new(None) };
    /// TableBorderEditBegin … End: the border and the fill chosen between them.
    static BORDER: RefCell<Option<(Option<i64>, Option<i64>)>> = const { RefCell::new(None) };
    /// MathDefinitionStart … End: the columns being defined.
    static MATH_DEF: RefCell<Option<Vec<MathCol>>> = const { RefCell::new(None) };
    /// SpreadsheetImportFilename, …Range, …Type: (file, range, as a table).
    static SHEET: RefCell<(String, String, bool)> = const { RefCell::new((String::new(), String::new(), true)) };
}

const INVALID: &str = "Invalid parameter";

fn stop(m: &str) -> Stop {
    Stop::Error(m.to_string())
}

// ----------------------------------------------------------------- helpers

/// The table of the cursor and the cursor's cell.
fn cur(wp: &Wp) -> Result<(Table, usize, usize), Stop> {
    let e = wp.ed_ref();
    let t = tables::table_at(&e.doc.els, e.cursor).ok_or_else(|| stop("Not in a table"))?;
    let (r, c) = t.locate(e.cursor).ok_or_else(|| stop("Not in a table"))?;
    Ok((t, r, c))
}

thread_local! {
    /// The block a formatting command found: it stays on after the command (as in 6.2), see `go`.
    static KEEP: std::cell::Cell<Option<(usize, usize, usize)>> = const { std::cell::Cell::new(None) };
}

/// As `take_block`, for a command that formats the cells: the block is
/// on again after it (`go` puts it back), as 6.2 keeps it on.
fn keep_block(wp: &mut Wp, t: &Table) -> Option<(usize, usize)> {
    let from = take_block(wp, t);
    KEEP.with(|k| k.set(from.map(|(r, c)| (t.def, r, c))));
    from
}

/// The cell where Block was switched on, when that is in this table.  The block ends.
fn take_block(wp: &mut Wp, t: &Table) -> Option<(usize, usize)> {
    KEEP.with(|k| k.set(None));
    let e = wp.ed();
    let a = e.block_anchor.filter(|a| *a > t.def && *a <= t.off)?;
    e.block_anchor = None;
    t.locate(a)
}

/// The codes a cell starts with; the cursor goes behind them.
fn lead_code(c: &Code) -> bool {
    matches!(c, Code::Join { .. } | Code::CellFmt(_) | Code::TblName { .. } | Code::NumType { .. } | Code::CellOpt(_) | Code::Formula(_) | Code::NumVal { .. } | Code::Just(_) | Code::AttrOn(_) | Code::TblX(_))
}

/// The cursor into cell (r, c) of the table at `def` (the nearest there
/// is; the joined cell that covers it), behind the codes it starts with.
fn enter(e: &mut Editor, def: usize, r: usize, c: usize) {
    let Some(t) = tables::parse(&e.doc.els, def) else { return };
    if t.rows.is_empty() {
        return;
    }
    let r = r.min(t.rows.len() - 1);
    if t.rows[r].is_empty() {
        return;
    }
    let c = c.min(t.rows[r].len() - 1);
    let (r, c) = match t.slots(&e.doc.els)[r][c] {
        Slot::Covered { r, c } => (r, c),
        _ => (r, c),
    };
    let (a, b) = t.cell_range(&e.doc.els, r, c);
    let mut p = a;
    while p < b && matches!(&e.doc.els[p], El::Code(x) if lead_code(x)) {
        p += 1;
    }
    e.cursor = p;
}

fn go(wp: &mut Wp, def: usize, r: usize, c: usize) -> R {
    let keep = KEEP.with(|k| k.take()).filter(|k| k.0 == def);
    ed(wp, |e| {
        if let Some((_, br, bc)) = keep {
            enter(e, def, br, bc);
            e.block_anchor = Some(e.cursor);
        }
        enter(e, def, r, c)
    })
}

/// As the program's own functions leave the cursor (for the calls in between).
fn goto(wp: &mut Wp, def: usize, r: usize, c: usize) {
    let e = wp.ed();
    if let Some(t) = tables::parse(&e.doc.els, def) {
        tables::goto_cell(e, &t, r, c);
    }
}

/// An "ERROR: …" the program's function showed becomes the macro's error.
fn flashed(wp: &mut Wp) -> R {
    match wp.message.clone().filter(|m| m.starts_with("ERROR")) {
        Some(m) => {
            wp.message = None;
            err(m.trim_start_matches("ERROR:").trim())
        }
        None => ok(),
    }
}

/// The cells of a scope: 0 the cell (with a block: its cells), 1 the
/// column (the columns of the block), 2 the table.
fn targets(t: &Table, scope: usize, from: Option<(usize, usize)>, r: usize, c: usize) -> Vec<(usize, usize)> {
    let a = from.unwrap_or((r, c));
    let (r0, r1, c0, c1) = match scope {
        0 => (a.0.min(r), a.0.max(r), a.1.min(c), a.1.max(c)),
        1 => (0, usize::MAX, a.1.min(c), a.1.max(c)),
        _ => (0, usize::MAX, 0, usize::MAX),
    };
    let mut v = vec![];
    for (rr, row) in t.rows.iter().enumerate() {
        for cc in 0..row.len() {
            if rr >= r0 && rr <= r1 && cc >= c0 && cc <= c1 {
                v.push((rr, cc));
            }
        }
    }
    v
}

// ------------------------------------------------------- cursor in tables

/// One cell up, down, left or right; a joined cell is one cell.
fn step(wp: &mut Wp, dr: isize, dc: isize) -> R {
    let (t, r, c) = cur(wp)?;
    let slots = t.slots(&wp.ed_ref().doc.els);
    let owner = |r: usize, c: usize| {
        let c = c.min(slots[r].len().saturating_sub(1));
        match slots[r].get(c) {
            Some(Slot::Covered { r, c }) => (*r, *c),
            _ => (r, c),
        }
    };
    let here = owner(r, c);
    let (mut nr, mut nc) = (r as isize, c as isize);
    loop {
        let (tr, tc) = (nr + dr, nc + dc);
        if tr < 0 || tc < 0 || tr >= t.rows.len() as isize || tc >= t.cols.len() as isize {
            break;
        }
        (nr, nc) = (tr, tc);
        if owner(nr as usize, nc as usize) != here {
            break;
        }
    }
    go(wp, t.def, nr as usize, nc as usize)
}

/// The next or the previous cell in reading order.  `grow`: behind the
/// last cell a new row is added (what Tab does in 6.x).
fn flat_step(wp: &mut Wp, forward: bool, grow: bool) -> R {
    let (t, r, c) = cur(wp)?;
    let slots = t.slots(&wp.ed_ref().doc.els);
    let flat: Vec<(usize, usize)> = targets(&t, 2, None, r, c).into_iter().filter(|&(rr, cc)| (rr, cc) == (r, c) || !matches!(slots[rr][cc], Slot::Covered { .. })).collect();
    let k = flat.iter().position(|&x| x == (r, c)).unwrap_or(0);
    let next = if forward { flat.get(k + 1) } else { k.checked_sub(1).and_then(|k| flat.get(k)) };
    match next {
        Some(&(nr, nc)) => go(wp, t.def, nr, nc),
        None if forward && grow => {
            goto(wp, t.def, t.rows.len() - 1, 0);
            tables::insert_rows_at(wp, 1, true);
            go(wp, t.def, t.rows.len(), 0)
        }
        None => ok(),
    }
}

/// To a cell found from the table and the cursor's cell.
fn to_cell(wp: &mut Wp, far: bool, f: impl FnOnce(&Table, usize, usize) -> (usize, usize)) -> R {
    let (t, r, c) = cur(wp)?;
    if far {
        mark_prev(wp);
    }
    let (nr, nc) = f(&t, r, c);
    go(wp, t.def, nr, nc)
}

// ---------------------------------------------------- structure of tables

fn create(wp: &mut Wp, a: &Args) -> R {
    let (cols, rows) = (a.int(0), a.int_or(1, 1));
    if !(1..=32).contains(&cols) || !(1..=32765).contains(&rows) {
        return err(INVALID);
    }
    if cur(wp).is_ok() {
        return err("A table cannot be created inside a table");
    }
    // (as Tables, Create does)
    let e = wp.ed();
    let f = e.format_state_at(e.cursor);
    let width = e.doc.init.page_width - f.left - f.right;
    let els = tables::new_table(cols as usize, rows as usize, width);
    if e.cursor > 0 && !matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::HRt))) {
        e.insert_code(Code::HRt);
    }
    let at = e.cursor;
    e.insert_els(&els);
    e.relayout();
    enter(e, at, 0, 0);
    wp.after_edit();
    ok()
}

fn count(a: &Args) -> Result<usize, Stop> {
    match a.int_or(0, 1) {
        n @ 1..=32765 => Ok(n as usize),
        _ => err(INVALID),
    }
}

/// Split the cell of the cursor into `Number` rows or columns (none
/// given: into two, a joined cell into what it was joined of).
fn split(wp: &mut Wp, a: &Args, rows: bool) -> R {
    let (cs, rs) = tables::tblcells::span(wp);
    let n = match a.int(0) {
        n if n > 0 => n as usize,
        _ => (if rows { rs } else { cs }).max(2),
    };
    tables::split_cell(wp, rows, n);
    flashed(wp)
}

fn insert(wp: &mut Wp, a: &Args, rows: bool) -> R {
    let (t, r, c) = cur(wp)?;
    let n = count(a)?;
    let after = a.int_or(1, 0) == 1;
    if rows {
        tables::insert_rows_at(wp, n, after);
    } else {
        if t.cols.len() + n > 32 {
            return err(INVALID);
        }
        tables::insert_cols_at(wp, n, after);
    }
    // the cursor: the first of the new ones, in its row or column
    let k = usize::from(after);
    if rows { go(wp, t.def, r + k, c) } else { go(wp, t.def, r, c + k) }
}

fn delete(wp: &mut Wp, a: &Args, rows: bool) -> R {
    let (t, r, c) = cur(wp)?;
    let n = count(a)?;
    if rows { tables::delete_rows(wp, n) } else { tables::delete_cols(wp, n) }
    flashed(wp)?;
    if !rows {
        // (as in 6.x the table gets narrower: the other columns keep their widths)
        let e = wp.ed();
        let cols: Vec<i32> = t.cols.iter().enumerate().filter(|(k, _)| *k < c || *k >= c + n).map(|(_, w)| *w).collect();
        if let Some(El::Code(Code::TblDef { cols: now })) = e.doc.els.get_mut(t.def).filter(|_| !cols.is_empty()) {
            *now = cols;
            e.relayout();
        }
    }
    go(wp, t.def, r, c)
}

/// A setting of every column: the program's function for columns, with all of them blocked.
fn all_cols(wp: &mut Wp, t: &Table, r: usize, f: impl FnOnce(&mut Wp, Option<(usize, usize)>)) {
    wp.ed().block_anchor = None;
    goto(wp, t.def, r, t.cols.len() - 1);
    f(wp, Some((r, 0)));
}

/// The width of the column of the cursor, as Ctrl-Arrows and Width set it.
fn width(wp: &mut Wp, f: impl FnOnce(&Editor, &Table, usize) -> i32) -> R {
    let (t, r, c) = cur(wp)?;
    tblx::set_width(wp, f);
    go(wp, t.def, r, c)
}

/// Column widths: `f` gets a column and its width and gives the new one.
fn widths(wp: &mut Wp, f: impl Fn(usize, i32) -> Option<i32>) -> R {
    let (t, r, c) = cur(wp)?;
    let mut cols = t.cols.clone();
    for (k, w) in cols.iter_mut().enumerate() {
        if let Some(n) = f(k, *w) {
            *w = n.max(240);
        }
    }
    let e = wp.ed();
    tables::set_cols(e, &t, cols);
    enter(e, t.def, r, c);
    wp.after_edit();
    ok()
}

fn width_of(a: &Args, i: usize) -> Result<i32, Stop> {
    match a.wpu(i) {
        w if w > 0 => Ok(w),
        _ => err(INVALID),
    }
}

// -------------------------------------------------------- format of cells

/// Text attributes of the cell (`scope` 0; with a block: of its cells), of the column (1) or of every column (2).
fn cell_attrs(wp: &mut Wp, a: &Args, scope: usize, on: bool) -> R {
    let (t, r, c) = cur(wp)?;
    let mut mask = 0u32;
    for k in 0..a.len() {
        match a.int(k) {
            16 if !on => mask = u32::MAX,
            n => mask |= attr_of(n).ok_or_else(|| stop(INVALID))?.bit(),
        }
    }
    let f = move |b: u32| if on { b | mask } else { b & !mask };
    match scope {
        0 => {
            let from = keep_block(wp, &t);
            tblx::cell_attrs(wp, from, move |b| Some(f(b)));
        }
        1 => {
            let from = keep_block(wp, &t);
            tblx::col_attrs(wp, from, f);
        }
        _ => all_cols(wp, &t, r, |wp, from| tblx::col_attrs(wp, from, f)),
    }
    go(wp, t.def, r, c)
}

fn justify(wp: &mut Wp, a: &Args, scope: usize) -> R {
    let n = a.int(0);
    if !(0..=5).contains(&n) {
        return err(INVALID);
    }
    // (5: aligned on the decimal point; any other justification ends that, as in Table Edit)
    let dec = n == 5;
    let j = [Justify::Left, Justify::Full, Justify::Center, Justify::Right, Justify::FullAll][n.min(4) as usize];
    let (t, r, c) = cur(wp)?;
    match scope {
        0 => {
            let from = keep_block(wp, &t);
            let col_dec = tblx::cur_info(wp).is_some_and(|(i, _, c)| i.col(c).dec);
            tblx::cell_dec(wp, from, if dec { Some(true) } else if col_dec { Some(false) } else { None });
            if !dec {
                for (rr, cc) in targets(&t, 0, from, r, c) {
                    goto(wp, t.def, rr, cc);
                    tables::justify_cells(wp, 0, None, j);
                }
            }
        }
        1 => {
            tblx::col_dec(wp, None, dec);
            if !dec {
                tables::justify_cells(wp, 1, None, j);
            }
        }
        _ => {
            all_cols(wp, &t, r, |wp, from| tblx::col_dec(wp, from, dec));
            if !dec {
                goto(wp, t.def, r, c);
                tables::justify_cells(wp, 2, None, j);
            }
        }
    }
    go(wp, t.def, r, c)
}

/// A setting of the column of the cursor (with a block: of its columns), or of every column.
fn col_set(wp: &mut Wp, all: bool, f: impl Fn(&mut tblx::ColX)) -> R {
    let (t, r, c) = cur(wp)?;
    if all {
        all_cols(wp, &t, r, |wp, from| tblx::change_cols(wp, from, f));
    } else {
        let from = keep_block(wp, &t);
        tblx::change_cols(wp, from, f);
    }
    go(wp, t.def, r, c)
}

/// A setting of the row of the cursor (with a block: of its rows); `f` also gets the margins of the table.
fn row_set(wp: &mut Wp, f: impl Fn(&mut tblx::RowX, [i32; 2])) -> R {
    let (t, r, c) = cur(wp)?;
    let pad = tables::opt_at(&wp.ed_ref().doc.els, t.def).pad;
    let from = keep_block(wp, &t);
    tblx::change_rows(wp, from, |x| f(x, [pad[2], pad[3]]));
    go(wp, t.def, r, c)
}

fn row_margin(wp: &mut Wp, a: &Args, side: usize) -> R {
    let m = a.wpu(0).clamp(0, 1200);
    row_set(wp, |x, table| {
        let mut mar = x.mar.unwrap_or(table);
        mar[side] = m;
        // (margins that are those of the table are not stored with the row)
        x.mar = (mar != table).then_some(mar);
    })
}

fn cell_opt(wp: &mut Wp, f: impl Fn(&mut CellOpt)) -> R {
    let (t, r, c) = cur(wp)?;
    let from = keep_block(wp, &t);
    tables::change_cell_opt(wp, from, f);
    go(wp, t.def, r, c)
}

fn table_opt(wp: &mut Wp, f: impl FnOnce(&mut TblOpt)) -> R {
    let (t, r, c) = cur(wp)?;
    tables::change_opt(wp, f);
    go(wp, t.def, r, c)
}

/// A line style of the language: the nearest of the seven of 5.1, and the pen when it is one of the others.
fn line_style(n: i64) -> Result<(LineStyle, Option<Pen>), Stop> {
    Ok(match n {
        0 => (LineStyle::Single, None),
        1 => (LineStyle::Double, None),
        2 => (LineStyle::Dashed, None),
        3 => (LineStyle::Dotted, None),
        4 => (LineStyle::Thick, None),
        5 => (LineStyle::ExtraThick, None),
        6 => (LineStyle::Double, Some(Pen { style: linefill::THIN_THICK, color: None })),
        7 => (LineStyle::Double, Some(Pen { style: linefill::THICK_THIN, color: None })),
        127 => (LineStyle::None, None),
        _ => return err("Line style not available"),
    })
}

fn cell_line(wp: &mut Wp, a: &Args) -> R {
    let which = match a.int(0) {
        0 => Which::Left,
        1 => Which::Top,
        2 => Which::Inside,
        3 => Which::Right,
        4 => Which::Bottom,
        5 => Which::Outside,
        _ => return err(INVALID),
    };
    let (t, r, c) = cur(wp)?;
    if a.int(1) != 126 {
        let (style, pen) = line_style(a.int(1))?;
        let from = keep_block(wp, &t);
        tables::set_lines(wp, from, which, Some(style), false, pen, None);
        return go(wp, t.def, r, c);
    }
    // the table's own line again: double at its edge, single inside
    let b = keep_block(wp, &t).unwrap_or((r, c));
    let (r0, r1, c0, c1) = (b.0.min(r), b.0.max(r), b.1.min(c), b.1.max(c));
    let (out, inside) = (which == Which::Outside, which == Which::Inside);
    for rr in r0..=r1 {
        for cc in c0..=c1 {
            let sides = [
                (Which::Left, cc == c0 && (out || which == Which::Left) || cc > c0 && inside, cc == 0),
                (Which::Right, cc == c1 && (out || which == Which::Right), cc + 1 == t.cols.len()),
                (Which::Top, rr == r0 && (out || which == Which::Top) || rr > r0 && inside, rr == 0),
                (Which::Bottom, rr == r1 && (out || which == Which::Bottom), rr + 1 == t.rows.len()),
            ];
            for (side, wanted, edge) in sides {
                if wanted {
                    goto(wp, t.def, rr, cc);
                    tables::set_lines(wp, None, side, Some(if edge { LineStyle::Double } else { LineStyle::Single }), false, None, None);
                }
            }
        }
    }
    go(wp, t.def, r, c)
}

/// Darkness of a fill style, % of black (None: no fill).
fn fill_pct(n: i64) -> Result<Option<u8>, Stop> {
    match n {
        0..=9 => Ok(Some((n as u8 + 1) * 10)),
        127 => Ok(None),
        _ => err("Fill style not available"),
    }
}

/// Fill the cells from `from` to the cursor: the shading of the table
/// where it has this darkness, else a fill of the cells' own.
fn shade(wp: &mut Wp, def: usize, from: Option<(usize, usize)>, pct: Option<u8>) {
    let gray = tables::opt_at(&wp.ed_ref().doc.els, def).gray;
    let fill = match pct {
        Some(p) if p == gray => None,
        Some(p) => Some(Fill::gray(p)),
        None => Some(Fill::gray(0)),
    };
    tables::set_lines(wp, from, Which::All, None, pct.is_some(), None, fill);
}

fn cell_fill(wp: &mut Wp, a: &Args) -> R {
    let pct = fill_pct(a.int(0))?;
    let (t, r, c) = cur(wp)?;
    let from = keep_block(wp, &t);
    shade(wp, t.def, from, pct);
    go(wp, t.def, r, c)
}

/// The border of a table is the outer lines of its cells; its fill the shading of all of them.
fn table_border(wp: &mut Wp, border: Option<i64>, fill: Option<i64>) -> R {
    let style = match border {
        // (no border of its own: the edge keeps the lines of its cells, single
        // lines, as the real 6.2 leaves a table after TableBorder(NoBorder!))
        Some(127) => Some((LineStyle::Single, None)),
        Some(n @ 1..=8) => Some(line_style(n - 1)?),
        Some(_) => return err("Border style not available"),
        None => None,
    };
    let pct = fill.map(fill_pct).transpose()?;
    let (t, r, c) = cur(wp)?;
    goto(wp, t.def, t.rows.len() - 1, t.cols.len() - 1);
    if let Some((s, pen)) = style {
        tables::set_lines(wp, Some((0, 0)), Which::Outside, Some(s), false, pen, None);
    }
    if let Some(p) = pct {
        shade(wp, t.def, Some((0, 0)), p);
    }
    go(wp, t.def, r, c)
}

fn border_part(wp: &mut Wp, border: Option<i64>, fill: Option<i64>) -> R {
    let waits = BORDER.with(|b| {
        let mut b = b.borrow_mut();
        if let Some(p) = b.as_mut() {
            (p.0, p.1) = (border.or(p.0), fill.or(p.1));
        }
        b.is_some()
    });
    if waits { ok() } else { table_border(wp, border, fill) }
}

// ----------------------------------------------------------- number types

/// The currency symbols this program has for the countries of the language.
fn currency(n: i64) -> Option<u8> {
    Some(match n {
        0 | 1 | 3 | 4 => 0,
        28 => 3,
        19 => 4,
        14 => 5,
        13 | 31 => 6,
        29 => 7,
        6 | 17 | 21 | 26 => 8,
        18 => 9,
        7 => 10,
        _ => return None,
    })
}

/// One setting of a number type: 0 the type, 1 digits, 2 negative
/// numbers, 3 round, 4 commas, 5 currency symbol, 6 symbol aligned,
/// 7 which symbol, 8 date format.
fn num(wp: &mut Wp, a: &Args, scope: NumScope, what: u8) -> R {
    let v = a.int(0);
    let yes = v != 0;
    let pick = match what {
        0 if !(0..=9).contains(&v) => return err(INVALID),
        1 if !(0..=15).contains(&v) => return err(INVALID),
        2 if !(0..=2).contains(&v) => return err(INVALID),
        7 => currency(v).ok_or_else(|| stop("Currency symbol not available"))?,
        8 if v < 1 || v as usize > crate::formula::DATE_FORMATS.len() => return err(INVALID),
        _ => v as u8,
    };
    let (t, r, c) = cur(wp)?;
    let from = if scope == NumScope::Cell { keep_block(wp, &t) } else { None };
    tables::change_num(wp, scope, from, move |mut f| {
        match what {
            0 => return Some(CellNum::of(NumKind::ALL[pick as usize])),
            1 => f.digits = pick,
            2 => f.neg = [NegStyle::Minus, NegStyle::Paren, NegStyle::CrDr][pick as usize],
            3 => f.round = yes,
            4 => f.commas = yes,
            5 => f.cur_on = yes,
            6 => (f.cur_on, f.cur_align) = (f.cur_on || yes, yes),
            7 => (f.currency, f.cur_on) = (pick, true),
            _ => return Some(CellNum { date: pick - 1, round: f.round, ..CellNum::of(NumKind::Date) }),
        }
        Some(f)
    });
    go(wp, t.def, r, c)
}

// ------------------------------------------------ formulas, names, moving

fn formula(wp: &mut Wp, f: String) -> R {
    let (t, r, c) = cur(wp)?;
    if f.trim().is_empty() || !math::valid_formula(&f) {
        return err("Invalid formula");
    }
    math::edit_table(wp, move |els, t, r, c| math::set_formula(els, t, r, c, Some(f)));
    go(wp, t.def, r, c)
}

fn name_add(wp: &mut Wp, a: &Args) -> R {
    let (t, r, c) = cur(wp)?;
    let name = a.s(1).trim().to_string();
    if !math::valid_name(&name) {
        return err("Invalid name");
    }
    let b = take_block(wp, &t).unwrap_or((r, c));
    let (r0, c0, cols, rows) = match a.int(0) {
        1 => (r.min(b.0), c.min(b.1), c.abs_diff(b.1) + 1, r.abs_diff(b.0) + 1),
        2 => (r, 0, 0, 1),
        3 => (0, c, 1, 0),
        4 => (r, c, 1, 1),
        5 => (0, 0, 0, 0),
        _ => return err(INVALID),
    };
    math::edit_table(wp, move |els, t, _, _| math::set_name(els, t.def, r0, c0, &name, cols as u16, rows as u16));
    go(wp, t.def, r, c)
}

/// A name of the document: `Name` or `Table_A.Name`.
fn find_name(wp: &Wp, full: &str) -> Result<math::NameInfo, Stop> {
    let (table, name) = match full.rsplit_once('.') {
        Some((t, n)) => (Some(t.trim().to_lowercase()), n.trim()),
        None => (None, full.trim()),
    };
    let fits = |n: &math::NameInfo| {
        let what = n.what.to_lowercase();
        n.name.eq_ignore_ascii_case(name) && table.as_ref().is_none_or(|t| what == *t || what.starts_with(&format!("{t},")))
    };
    math::names(&wp.ed_ref().doc.els).into_iter().find(fits).ok_or(Stop::NotFound)
}

/// Change the document where its names are, calculate, keep the cursor behind the same element.
fn edit_names(wp: &mut Wp, at: usize, f: impl FnOnce(&mut Vec<El>)) -> R {
    let e = wp.ed();
    let mut els = e.doc.els.clone();
    let before = els.len();
    f(&mut els);
    let cur = if e.cursor > at { (e.cursor + els.len()).saturating_sub(before) } else { e.cursor };
    let cur = math::calc_all_at(&mut els, cur);
    e.set_els(els);
    e.cursor = cur.min(e.doc.els.len());
    wp.after_edit();
    ok()
}

fn name_change(wp: &mut Wp, a: &Args) -> R {
    let n = find_name(wp, &a.s(0))?;
    let new = if a.has(1) { a.s(1).trim().to_string() } else { n.name.clone() };
    if !math::valid_name(&new) {
        return err("Invalid name");
    }
    let els = &wp.ed_ref().doc.els;
    let Some(El::Code(Code::TblName { cols, rows, .. })) = els.get(n.at).cloned() else { return Err(Stop::NotFound) };
    if !a.has(2) {
        return edit_names(wp, n.at, move |els| els[n.at] = El::Code(Code::TblName { name: new, cols, rows }));
    }
    // other cells of the same table
    let Some(((c0, r0), (c1, r1))) = crate::sheet::parse_range(&a.s(2)) else { return err(INVALID) };
    let Some(t) = tables::table_at(els, n.at) else { return Err(Stop::NotFound) };
    if r1 >= t.rows.len() || c1 >= t.cols.len() {
        return err(INVALID);
    }
    edit_names(wp, n.at, move |els| {
        els.remove(n.at);
        math::set_name(els, t.def, r0, c0, &new, (c1 - c0 + 1) as u16, (r1 - r0 + 1) as u16);
    })
}

fn part(n: i64) -> Result<Part, Stop> {
    Ok(match n {
        1 | 4 => Part::Block,
        2 => Part::Row,
        3 => Part::Column,
        _ => return err(INVALID),
    })
}

/// TableMove (`act` 0), TableCopy (1), TableDeleteBlock (2).
fn take(wp: &mut Wp, what: i64, act: usize) -> R {
    let p = part(what)?;
    let (t, _, _) = cur(wp)?;
    // (4: the cell of the cursor alone)
    let from = if what == 4 {
        wp.ed().block_anchor = None;
        None
    } else {
        take_block(wp, &t)
    };
    let got = tables::move_copy(wp, p, act, from);
    flashed(wp)?;
    if act < 2 {
        PENDING.with(|x| x.set(got.then_some(p)));
    }
    wp.after_edit();
    ok()
}

fn retrieve(wp: &mut Wp, p: Part) -> R {
    cur(wp)?;
    tables::retrieve(wp, p);
    flashed(wp)?;
    wp.after_edit();
    ok()
}

/// What stands in the cell of the cursor also into the cells `to`; a
/// formula is adjusted to its new place as Copy Formula does.
fn copy_cell(wp: &mut Wp, to: impl FnOnce(usize, usize) -> Vec<(usize, usize)>) -> R {
    let (t, r, c) = cur(wp)?;
    wp.ed().block_anchor = None;
    let to: Vec<(usize, usize)> = to(r, c).into_iter().filter(|&(rr, cc)| (rr, cc) != (r, c) && rr < t.rows.len() && cc < t.rows[rr].len()).collect();
    let f = math::cell_formula(&wp.ed_ref().doc.els, &t, r, c);
    tables::move_copy(wp, Part::Block, 1, None);
    for &(rr, cc) in &to {
        goto(wp, t.def, rr, cc);
        tables::retrieve(wp, Part::Block);
    }
    flashed(wp)?;
    if let Some(f) = f {
        goto(wp, t.def, r, c);
        math::edit_table(wp, move |els, t, _, _| {
            // from the far end backwards, so indices stay valid
            let mut to = to;
            to.sort_by(|a, b| b.cmp(a));
            for (rr, cc) in to {
                let nf = if matches!(f.as_str(), "+" | "=" | "*") { f.clone() } else { math::shift_formula(&f, rr as isize - r as isize, cc as isize - c as isize) };
                math::set_formula(els, t, rr, cc, Some(nf));
            }
        });
    }
    go(wp, t.def, r, c)
}

// ------------------------------------------------------------ text columns

fn col_def(wp: &mut Wp, kind: i64, cols: Vec<(i32, i32)>) -> R {
    let kind = match kind {
        // (balanced newspaper columns are newspaper columns here)
        0 | 1 => ColKind::Newspaper,
        2 => ColKind::Parallel,
        3 => ColKind::ParallelProtect,
        _ => return err(INVALID),
    };
    if cols.is_empty() || cols.len() > 24 || columns::overlap(&cols) || cols.iter().any(|c| c.1 <= c.0) {
        return err("Text columns do not fit between the margins");
    }
    let e = wp.ed();
    // (a definition right before the cursor is replaced, as on the definition screen)
    if e.cursor > 0 && matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::ColDef { .. }))) {
        // (the step Undo goes back to is taken first: the text with the old code)
        e.snapshot();
        e.doc.els.remove(e.cursor - 1);
        e.dirty(); // (the editor is told at once, not only by what is inserted next)
        e.cursor -= 1;
    }
    e.insert_code(Code::ColDef { kind, cols });
    e.insert_code(Code::ColOn);
    wp.after_edit();
    ok()
}

/// Left and right edge of the text at the cursor.
fn text_edges(wp: &mut Wp) -> (i32, i32) {
    let e = wp.ed();
    let f = e.format_state_at(e.cursor);
    (f.left, e.doc.init.page_width - f.right)
}

fn col_def_simple(wp: &mut Wp, a: &Args) -> R {
    let n = a.int_or(0, 2);
    let gap = a.wpu_or(3, columns::DEFAULT_GAP);
    if !(1..=24).contains(&n) || gap < 0 {
        return err(INVALID);
    }
    let (left, right) = text_edges(wp);
    col_def(wp, a.int_or(1, 0), columns::even_columns(n as usize, gap, left, right))
}

/// `{width; fixed; space; fixed; width; fixed …}`: what is not fixed
/// shares the room between the margins in proportion.
fn col_def_custom(wp: &mut Wp, a: &Args) -> R {
    let items: Vec<Val> = match a.val(2) {
        Val::Arr(v) => v.to_vec(),
        _ => (2..a.len()).map(|k| a.val(k)).collect(),
    };
    let parts: Vec<(f64, bool)> = items.chunks(2).map(|p| (p[0].wpu(a.unit), p.get(1).is_some_and(|f| f.num() != 0.0))).collect();
    if parts.is_empty() || parts.len() % 2 == 0 || parts.iter().any(|p| p.0 < 0.0) {
        return err(INVALID);
    }
    let (left, right) = text_edges(wp);
    let fixed: f64 = parts.iter().filter(|p| p.1).map(|p| p.0).sum();
    let free: f64 = parts.iter().filter(|p| !p.1).map(|p| p.0).sum();
    let scale = if free > 0.0 { ((right - left) as f64 - fixed) / free } else { 1.0 };
    if scale <= 0.0 {
        return err("Text columns do not fit between the margins");
    }
    let mut x = left as f64;
    let mut cols = vec![];
    for (k, &(w, fix)) in parts.iter().enumerate() {
        let w = if fix { w } else { w * scale };
        if k % 2 == 0 {
            cols.push((x.round() as i32, (x + w).round() as i32));
        }
        x += w;
    }
    col_def(wp, a.int(0), cols)
}

/// In text columns: 0 the top of the column, 1 the beginning of its last
/// line; parallel columns: 2 the row of columns above, 3 the one below.
fn col_line(wp: &mut Wp, what: u8) -> R {
    let e = wp.ed();
    e.ensure_layout();
    let lay = &e.layout;
    let li = lay.line_of(e.cursor);
    let Some(lc) = lay.line_col.get(li).copied().flatten() else {
        // (not in columns: the last line of the document)
        if what == 1 {
            e.doc_end();
            e.line_start();
            wp.after_edit();
        }
        return ok();
    };
    let parallel = |b: usize| lay.col_blocks[b].kind != ColKind::Newspaper;
    let page = lay.lines[li].page;
    let in_col = |k: usize| lay.line_col[k].filter(|x| x.col == lc.col);
    let k = if what < 2 {
        let fits = |k: &usize| in_col(*k).is_some_and(|x| x.block == lc.block && if parallel(lc.block) { x.group == lc.group } else { lay.lines[*k].page == page });
        let mut lines = (0..lay.lines.len()).filter(fits);
        if what == 1 { lines.last() } else { lines.next() }
    } else if !parallel(lc.block) {
        None
    } else {
        // (a row of parallel columns: a group of a block, or the block before or behind it)
        let row = |k: usize| in_col(k).filter(|x| parallel(x.block)).map(|x| (x.block, x.group));
        let here = Some((lc.block, lc.group));
        if what == 2 {
            let above = (0..li).rev().find_map(|k| row(k).filter(|r| Some(*r) != here));
            above.and_then(|r| (0..li).find(|&k| row(k) == Some(r)))
        } else {
            (li + 1..lay.lines.len()).find(|&k| row(k).is_some_and(|r| Some(r) != here))
        }
    };
    let Some(k) = k else { return ok() };
    let to = lay.lines[k].start;
    ed(wp, |e| {
        e.cursor = to;
        e.settle();
    })
}

// -------------------------------------------------- math and floating cells

fn math_column(a: &Args) -> R {
    let col = a.int(0);
    MATH_DEF.with(|d| {
        let mut d = d.borrow_mut();
        let Some(cols) = d.as_mut() else { return err("MathColumn belongs between MathDefinitionStart and MathDefinitionEnd") };
        if !(1..=cols.len() as i64).contains(&col) {
            return err(INVALID);
        }
        let k = col as usize - 1;
        if a.has(1) {
            let kind = match a.int(1) {
                1 => 1,
                2 => 2,
                3 => 3,
                4 => 0,
                _ => return err(INVALID),
            };
            if kind == 0 && cols[k].kind != 0 && cols.iter().filter(|x| x.kind == 0).count() >= 4 {
                return err("Only 4 calculation columns");
            }
            cols[k].kind = kind;
            if kind != 0 {
                cols[k].formula.clear();
            }
        }
        if a.has(2) {
            cols[k].paren = a.int(2) == 1;
        }
        if a.has(3) {
            cols[k].digits = a.int(3).clamp(0, 4) as u8;
        }
        if a.has(4) && cols[k].kind == 0 {
            cols[k].formula = a.s(4).trim().to_ascii_uppercase();
        }
        ok()
    })
}

fn math_def_end(wp: &mut Wp) -> R {
    let Some(cols) = MATH_DEF.with(|d| d.borrow_mut().take()) else { return ok() };
    // (as the Math Definition screen stores it)
    let e = wp.ed();
    if e.cursor > 0 && matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::MathDef(_)))) {
        let k = e.cursor - 1;
        let mut els = e.doc.els.clone();
        els[k] = El::Code(Code::MathDef(cols));
        e.set_els(els);
    } else {
        e.insert_code(Code::MathDef(cols));
    }
    wp.after_edit();
    ok()
}

/// The floating cell of the cursor: its `[Flt Cell Begin]` and `[Flt Cell End]`.
fn float(wp: &Wp) -> Option<(usize, usize)> {
    let e = wp.ed_ref();
    let i = math::float_at(&e.doc.els, e.cursor)?;
    Some((i, math::float_end(&e.doc.els, i)?))
}

fn float_formula(wp: &mut Wp, f: String) -> R {
    if f.trim().is_empty() || crate::formula::parse(&f).is_none() {
        return err("Invalid formula");
    }
    let Some((i, _)) = float(wp) else { return err("Not in a floating cell") };
    let e = wp.ed();
    let mut els = e.doc.els.clone();
    els[i] = El::Code(Code::FltCell(crate::formula::normalize(&f)));
    math::calc_all(&mut els);
    e.set_els(els);
    // behind the result
    e.cursor = math::float_end(&e.doc.els, i).unwrap_or(i + 1);
    wp.after_edit();
    ok()
}

// ------------------------------------------------------------- spreadsheet

/// Import (`mode` 0), create a link (1) or change the link of the cursor
/// (2); `data`: the cells of the spreadsheet are read now.
fn sheet(wp: &mut Wp, mode: u8, data: bool) -> R {
    let (mut file, mut range, table) = SHEET.with(|s| s.borrow().clone());
    let old = if mode == 2 {
        let e = wp.ed_ref();
        let Some((s, end)) = crate::sheet::link_at(&e.doc.els, e.cursor) else { return err("Not in a spreadsheet link") };
        // (what the commands before did not name stays as the link has it)
        if let (true, Some(El::Code(Code::SsLink { file: f, range: r, .. }))) = (file.trim().is_empty(), e.doc.els.get(s)) {
            (file, range) = (f.clone(), r.clone());
        }
        Some((s, end))
    } else {
        None
    };
    if file.trim().is_empty() {
        return err("No spreadsheet filename");
    }
    let cells = if data { crate::sheet::import_els(wp, &file, &range, table).map_err(|m| stop(&m))? } else { vec![] };
    let link = El::Code(Code::SsLink { file: file.trim().to_string(), range: range.trim().to_string(), table });
    let e = wp.ed();
    match old {
        None if mode == 0 => {
            if e.cursor > 0 && table && !matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::HRt))) {
                e.insert_code(Code::HRt);
            }
            e.insert_els(&cells);
        }
        None => {
            let mut v = vec![link];
            v.extend(cells);
            v.push(El::Code(Code::SsLinkEnd));
            e.insert_els(&v);
        }
        Some((s, end)) => {
            let mut els = e.doc.els.clone();
            let mut v = vec![link];
            if data {
                v.extend(cells);
            } else {
                v.extend(els[s + 1..end].iter().cloned());
            }
            v.push(El::Code(Code::SsLinkEnd));
            els.splice(s..=end, v);
            e.set_els(els);
        }
    }
    wp.after_edit();
    ok()
}

// ---------------------------------------------------------------- commands

pub const CMDS: &[(&str, H)] = &[
    // ---- create, the table editor, block
    ("TableCreate", create),
    // (the commands work without the table editor; outside a table: the one before the cursor, else the next)
    ("TableEdit", |wp, _| {
        if cur(wp).is_ok() {
            return ok();
        }
        let e = wp.ed_ref();
        let is = |el: &El| matches!(el, El::Code(Code::TblDef { .. }));
        match e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rposition(is).or_else(|| e.doc.els.iter().position(is)) {
            Some(def) => go(wp, def, 0, 0),
            None => Err(Stop::NotFound),
        }
    }),
    ("TableBlockOn", |wp, _| {
        cur(wp)?;
        ed(wp, |e| {
            if e.block_anchor.is_none() {
                e.block_anchor = Some(e.cursor);
            }
        })
    }),
    ("TableBlockOff", |wp, _| ed(wp, |e| e.block_anchor = None)),
    // ---- cursor
    ("PosTableBeg", |wp, _| to_cell(wp, true, |_, _, _| (0, 0))),
    ("PosTableEnd", |wp, _| to_cell(wp, true, |t, _, _| (t.rows.len() - 1, usize::MAX))),
    ("PosTableCell", |wp, a| {
        let Some((r, c)) = math::parse_ref(&a.s(0)) else { return err(INVALID) };
        let (t, _, _) = cur(wp)?;
        if r >= t.rows.len() || c >= t.cols.len() {
            return err(INVALID);
        }
        to_cell(wp, true, |_, _, _| (r, c))
    }),
    ("PosTableCellTop", |wp, _| to_cell(wp, false, |_, r, c| (r, c))),
    ("PosTableCellBottom", |wp, _| {
        let (t, r, c) = cur(wp)?;
        ed(wp, |e| {
            // the beginning of the last line of the cell
            let (a, b) = t.cell_range(&e.doc.els, r, c);
            match (a..b).rev().find(|&k| matches!(e.doc.els[k], El::Code(Code::HRt))) {
                Some(k) => e.cursor = k + 1,
                None => enter(e, t.def, r, c),
            }
        })
    }),
    ("PosTableCellUp", |wp, _| step(wp, -1, 0)),
    ("PosTableCellDown", |wp, _| step(wp, 1, 0)),
    ("PosTableCellNext", |wp, _| flat_step(wp, true, false)),
    ("PosTableCellPrevious", |wp, _| flat_step(wp, false, false)),
    ("PosTableTopCellNext", |wp, _| flat_step(wp, true, true)),
    ("PosTableTopCellPrevious", |wp, _| flat_step(wp, false, false)),
    ("PosTableColTop", |wp, _| to_cell(wp, false, |_, _, c| (0, c))),
    ("PosTableColBottom", |wp, _| to_cell(wp, false, |t, _, c| (t.rows.len() - 1, c))),
    ("PosTableRowBeg", |wp, _| to_cell(wp, false, |_, r, _| (r, 0))),
    ("PosTableRowEnd", |wp, _| to_cell(wp, false, |_, r, _| (r, usize::MAX))),
    // (a table is never wider than the screen shows: its left and right edge)
    ("PosTableScreenLeft", |wp, _| to_cell(wp, false, |_, r, _| (r, 0))),
    ("PosTableScreenRight", |wp, _| to_cell(wp, false, |_, r, _| (r, usize::MAX))),
    ("PosTableScreenUp", |wp, a| crate::mac6c::lookup("posscreenup").map_or_else(ok, |h| h(wp, a))),
    ("PosTableScreenDown", |wp, a| crate::mac6c::lookup("posscreendown").map_or_else(ok, |h| h(wp, a))),
    ("PosTableGoPrevious", |wp, a| crate::mac6c::lookup("posgoprevious").map_or_else(ok, |h| h(wp, a))),
    ("PosTableBlockBeg", |wp, _| {
        let (t, r, c) = cur(wp)?;
        let Some(b) = wp.ed_ref().block_anchor.filter(|a| *a > t.def && *a <= t.off).and_then(|a| t.locate(a)) else { return ok() };
        // the block stays: it now starts at its last cell
        ed(wp, |e| {
            e.block_anchor = Some(t.cell_range(&e.doc.els, r.max(b.0), c.max(b.1)).0);
            enter(e, t.def, r.min(b.0), c.min(b.1));
        })
    }),
    // ---- rows and columns
    ("TableInsertRow", |wp, a| insert(wp, a, true)),
    ("TableInsertColumn", |wp, a| insert(wp, a, false)),
    ("TableDeleteRow", |wp, a| delete(wp, a, true)),
    ("TableDeleteColumn", |wp, a| delete(wp, a, false)),
    ("TableCellsJoin", |wp, _| {
        let (t, r, c) = cur(wp)?;
        // (without a block the real program ends the macro with an error too)
        let Some(from) = take_block(wp, &t) else { return err("Block the cells first") };
        tables::join_cells(wp, from, (r, c));
        go(wp, t.def, r.min(from.0), c.min(from.1))
    }),
    ("TableSplitColumn", |wp, a| {
        let (t, r, c) = cur(wp)?;
        split(wp, a, false)?;
        go(wp, t.def, r, c)
    }),
    ("TableSplitRow", |wp, a| {
        let (t, r, c) = cur(wp)?;
        split(wp, a, true)?;
        go(wp, t.def, r, c)
    }),
    ("TableSplit", |wp, _| {
        cur(wp)?;
        tblops::join_or_split(wp, true);
        flashed(wp)
    }),
    ("TableJoin", |wp, _| {
        cur(wp)?;
        tblops::join_or_split(wp, false);
        flashed(wp)
    }),
    // (blocked text outside a table becomes a table)
    ("TableConvertFrom", |wp, a| {
        if !(0..=1).contains(&a.int(0)) {
            return err(INVALID);
        }
        tblops::from_block(wp, a.int(0) == 1);
        flashed(wp)?;
        wp.after_edit();
        ok()
    }),
    ("TableColumnWidth", |wp, a| {
        let w = width_of(a, 0)?;
        let (t, r, c) = cur(wp)?;
        let b = take_block(wp, &t).map_or(c, |f| f.1);
        for k in b.min(c)..=b.max(c) {
            goto(wp, t.def, r, k);
            tblx::set_width(wp, |_, _, _| w);
        }
        go(wp, t.def, r, c)
    }),
    ("TableFormatWidths", |wp, a| {
        let w = width_of(a, 0)?;
        widths(wp, |_, _| Some(w))
    }),
    ("TableColumnWidthGrow", |wp, _| width(wp, |_, t, c| t.cols[c] + 120)),
    ("TableColumnWidthShrink", |wp, _| width(wp, |_, t, c| t.cols[c] - 120)),
    ("TableColumnSize2Fit", |wp, _| width(wp, tblx::fit_width)),
    ("TableColumnFixedWidth", |wp, a| {
        let y = a.on(0, true);
        col_set(wp, false, |x| x.fixed = y)
    }),
    ("TableColumnsFixedWidth", |wp, a| {
        let y = a.on(0, true);
        col_set(wp, true, |x| x.fixed = y)
    }),
    ("TableColumnDecimalAlignDigits", |wp, a| {
        let n = a.int(0).clamp(0, 15) as u8;
        col_set(wp, false, |x| x.pos = DecPos::Digits(n))
    }),
    ("TableColumnDecimalAlignDist", |wp, a| {
        let d = a.wpu(0).max(0);
        col_set(wp, false, |x| x.pos = DecPos::Dist(d))
    }),
    ("TableDecimalAlignmentDigits", |wp, a| {
        let n = a.int(0).clamp(0, 15) as u8;
        col_set(wp, true, |x| x.pos = DecPos::Digits(n))
    }),
    ("TableDecimalAlignmentDistance", |wp, a| {
        let d = a.wpu(0).max(0);
        col_set(wp, true, |x| x.pos = DecPos::Dist(d))
    }),
    ("TableRowHeight", |wp, a| {
        let h = match a.int(0) {
            0 => None,
            1 if a.has(1) => Some(a.wpu(1).clamp(60, 24000)),
            _ => return err(INVALID),
        };
        row_set(wp, |x, _| x.height = h)
    }),
    ("TableRowNumberOfLines", |wp, a| {
        let single = a.int(0) == 1;
        row_set(wp, |x, _| x.single = single)
    }),
    ("TableRowMarginTop", |wp, a| row_margin(wp, a, 0)),
    ("TableRowMarginBottom", |wp, a| row_margin(wp, a, 1)),
    ("TableAdjustColumnWidth", |wp, a| {
        let (n, w) = (a.int(0), width_of(a, 1)?);
        if n < 1 || n as usize > cur(wp)?.0.cols.len() {
            return err(INVALID);
        }
        widths(wp, |k, _| (k + 1 == n as usize).then_some(w))
    }),
    ("TableAdjustPosition", |wp, a| {
        let x = a.wpu(0).max(0);
        table_opt(wp, |o| o.pos = TblPos::Set(x))
    }),
    // ---- table-wide settings
    ("TablePosition", |wp, a| {
        let pos = match a.int(0) {
            0 => TblPos::Left,
            1 => TblPos::Right,
            2 => TblPos::Center,
            3 => TblPos::Full,
            4 if a.has(1) => TblPos::Set(a.wpu(1).max(0)),
            _ => return err(INVALID),
        };
        table_opt(wp, |o| o.pos = pos)
    }),
    // (header rows are the first rows of a table: the row of the cursor joins them when it follows them, or they end before it)
    ("TableHeader", |wp, a| {
        let (yes, r) = (a.on(0, true), cur(wp)?.1 as u16);
        table_opt(wp, |o| o.header_rows = if yes && r <= o.header_rows { o.header_rows.max(r + 1) } else if yes { o.header_rows } else { o.header_rows.min(r) })
    }),
    ("TableMarginLeft", |wp, a| {
        let m = a.wpu(0).clamp(0, 1200);
        table_opt(wp, |o| o.pad[0] = m)
    }),
    ("TableMarginRight", |wp, a| {
        let m = a.wpu(0).clamp(0, 1200);
        table_opt(wp, |o| o.pad[1] = m)
    }),
    ("TableAutoFormulaEntry", |wp, a| {
        tables::set_recognition(wp, a.on(0, true));
        ok()
    }),
    // ---- attributes, justification, cell settings
    ("TableCellAttributeOn", |wp, a| cell_attrs(wp, a, 0, true)),
    ("TableCellAttributeOff", |wp, a| cell_attrs(wp, a, 0, false)),
    ("TableColumnAttributeOn", |wp, a| cell_attrs(wp, a, 1, true)),
    ("TableColumnAttributeOff", |wp, a| cell_attrs(wp, a, 1, false)),
    ("TableAttributeOn", |wp, a| cell_attrs(wp, a, 2, true)),
    ("TableAttributeOff", |wp, a| cell_attrs(wp, a, 2, false)),
    ("TableCellJustification", |wp, a| justify(wp, a, 0)),
    ("TableColumnJustification", |wp, a| justify(wp, a, 1)),
    ("TableFormatJustification", |wp, a| justify(wp, a, 2)),
    // (Yes: the attributes of the column again; No: the cell keeps those that count now as its own)
    ("TableCellUseColumnAttribute", |wp, a| {
        let (yes, (t, r, c)) = (a.on(0, true), cur(wp)?);
        let from = keep_block(wp, &t);
        tblx::cell_attrs(wp, from, |b| (!yes).then_some(b));
        go(wp, t.def, r, c)
    }),
    // (Yes: the justification of its column again, as Use Column of Cell Format; No: the cell
    // keeps the one it has as its own)
    ("TableCellUseColumnJust", |wp, a| {
        let (yes, (t, r, c)) = (a.on(0, true), cur(wp)?);
        let from = keep_block(wp, &t);
        if yes {
            let info = tblx::Info::of(&wp.ed_ref().doc.els, &t);
            let in_force = wp.ed_ref().format_state_at(t.def).just;
            for (rr, cc) in targets(&t, 0, from, r, c) {
                goto(wp, t.def, rr, cc);
                tblx::cell_dec(wp, None, None);
                if !info.col(cc).dec {
                    tables::justify_cells(wp, 0, None, info.col(cc).just.unwrap_or(in_force));
                }
            }
        }
        go(wp, t.def, r, c)
    }),
    ("TableCellLock", |wp, a| {
        let y = a.on(0, true);
        cell_opt(wp, |o| o.lock = y)
    }),
    ("TableCellIgnoreCalculation", |wp, a| {
        let y = a.on(0, true);
        cell_opt(wp, |o| o.ignore = y)
    }),
    ("TableCellVerticalAlignment", |wp, a| {
        let v = match a.int(0) {
            1 => VAlign::Top,
            2 => VAlign::Center,
            4 => VAlign::Bottom,
            _ => return err(INVALID),
        };
        cell_opt(wp, |o| o.valign = v)
    }),
    // ---- lines and fill
    ("TableCellLine", cell_line),
    ("TableCellFillStyle", cell_fill),
    // (the colours by their values; a name alone says nothing here)
    ("TableCellFillColors", |wp, a| {
        let rgb = |k: usize| (a.has(k) && a.has(k + 1) && a.has(k + 2)).then(|| (a.int(k).clamp(0, 255) as u8, a.int(k + 1).clamp(0, 255) as u8, a.int(k + 2).clamp(0, 255) as u8));
        let (Some(fg), bg) = (rgb(1), rgb(6)) else { return err(INVALID) };
        let (t, r, c) = cur(wp)?;
        let from = keep_block(wp, &t);
        let now = tblx::cur_info(wp).and_then(|(i, r, c)| i.look(r, c).fill).filter(|f| !f.is_none()).unwrap_or(Fill::gray(a.int_or(4, 100).clamp(1, 100) as u8));
        tables::set_lines(wp, from, Which::All, None, true, None, Some(Fill { fg: Some(fg), bg, ..now }));
        go(wp, t.def, r, c)
    }),
    ("TableBorderEditBegin", |wp, _| {
        cur(wp)?;
        BORDER.with(|b| *b.borrow_mut() = Some((None, None)));
        ok()
    }),
    ("TableBorder", |wp, a| border_part(wp, Some(a.int(0)), None)),
    ("TableFill", |wp, a| border_part(wp, None, Some(a.int(0)))),
    ("TableBorderEditEnd", |wp, a| match BORDER.with(|b| b.borrow_mut().take()) {
        Some((border, fill)) if a.on(0, true) => table_border(wp, border, fill),
        _ => ok(),
    }),
    // ---- number types
    ("TableCellNumberFormat", |wp, a| num(wp, a, NumScope::Cell, 0)),
    ("TableCellNumberDecimalDigits", |wp, a| num(wp, a, NumScope::Cell, 1)),
    ("TableCellNumberNegativeNumber", |wp, a| num(wp, a, NumScope::Cell, 2)),
    ("TableCellNumberRound", |wp, a| num(wp, a, NumScope::Cell, 3)),
    ("TableCellNumberUseCommas", |wp, a| num(wp, a, NumScope::Cell, 4)),
    ("TableCellNumberUseCurrency", |wp, a| num(wp, a, NumScope::Cell, 5)),
    ("TableCellNumberAlignCurrency", |wp, a| num(wp, a, NumScope::Cell, 6)),
    ("TableCellNumberSelectCurrency", |wp, a| num(wp, a, NumScope::Cell, 7)),
    ("TableCellNumberDateFormat", |wp, a| num(wp, a, NumScope::Cell, 8)),
    ("TableColumnNumberFormat", |wp, a| num(wp, a, NumScope::Column, 0)),
    ("TableColumnNumberDecimalDigits", |wp, a| num(wp, a, NumScope::Column, 1)),
    ("TableColumnNumberNegNumber", |wp, a| num(wp, a, NumScope::Column, 2)),
    ("TableColumnNumberRound", |wp, a| num(wp, a, NumScope::Column, 3)),
    ("TableColumnNumberUseCommas", |wp, a| num(wp, a, NumScope::Column, 4)),
    ("TableColumnNumberUseCurrency", |wp, a| num(wp, a, NumScope::Column, 5)),
    ("TableColumnNumberAlignCurrency", |wp, a| num(wp, a, NumScope::Column, 6)),
    ("TableColumnNumberSelCurrency", |wp, a| num(wp, a, NumScope::Column, 7)),
    ("TableColumnNumberDateFormat", |wp, a| num(wp, a, NumScope::Column, 8)),
    ("TableNumberFormat", |wp, a| num(wp, a, NumScope::Table, 0)),
    ("TableNumberDecimalDigits", |wp, a| num(wp, a, NumScope::Table, 1)),
    ("TableNumberNegativeNumber", |wp, a| num(wp, a, NumScope::Table, 2)),
    ("TableNumberRound", |wp, a| num(wp, a, NumScope::Table, 3)),
    ("TableNumberUseCommas", |wp, a| num(wp, a, NumScope::Table, 4)),
    ("TableNumberUseCurrency", |wp, a| num(wp, a, NumScope::Table, 5)),
    ("TableNumberAlignCurrency", |wp, a| num(wp, a, NumScope::Table, 6)),
    ("TableNumberSelectCurrency", |wp, a| num(wp, a, NumScope::Table, 7)),
    ("TableNumberDateFormat", |wp, a| num(wp, a, NumScope::Table, 8)),
    // (Yes: the cell has no number type of its own any more; No: it keeps the one that counts now as its own)
    ("TableCellUseColumnNumberType", |wp, a| {
        let (yes, (t, r, c)) = (a.on(0, true), cur(wp)?);
        let from = keep_block(wp, &t);
        tables::change_num(wp, NumScope::Cell, from, |f| (!yes).then_some(f));
        go(wp, t.def, r, c)
    }),
    // ---- formulas and calculating
    ("TableFormula", |wp, a| formula(wp, a.s(0))),
    ("TableTextToFormula", |wp, _| {
        let (t, r, c) = cur(wp)?;
        let els = &wp.ed_ref().doc.els;
        if math::cell_formula(els, &t, r, c).is_some() {
            return ok();
        }
        let (s, end) = t.cell_range(els, r, c);
        let text: String = els[s..end].iter().filter_map(|el| if let El::Ch(ch) = el { Some(*ch) } else { None }).collect();
        formula(wp, text)
    }),
    ("TableCalculate", |wp, _| {
        let (t, r, c) = cur(wp)?;
        math::table_math_pick(wp, 0, None);
        go(wp, t.def, r, c)
    }),
    ("TableCalculateAll", |wp, _| {
        math::recalc(wp, false);
        ok()
    }),
    // (the numbers of every table are written again in their number types)
    ("TableReformatAll", |wp, _| {
        math::recalc(wp, false);
        ok()
    }),
    ("TableDataFill", |wp, _| {
        let (t, r, c) = cur(wp)?;
        let Some(from) = take_block(wp, &t) else { return err("Block the cells first") };
        math::table_math_pick(wp, 8, Some(from));
        go(wp, t.def, r, c)
    }),
    // ---- names
    ("TableNameAdd", name_add),
    ("TableNameDelete", |wp, a| {
        let n = find_name(wp, &a.s(0))?;
        edit_names(wp, n.at, |els| {
            els.remove(n.at);
        })
    }),
    ("TableNameChange", name_change),
    // ---- move, copy, delete
    ("TableMove", |wp, a| take(wp, a.int(0), 0)),
    ("TableCopy", |wp, a| take(wp, a.int(0), 1)),
    ("TableDeleteBlock", |wp, _| take(wp, 1, 2)),
    ("TableMoveModeEnd", |wp, _| match PENDING.with(|x| x.take()) {
        Some(p) => retrieve(wp, p),
        None => ok(),
    }),
    ("TableMoveModeCancel", |_, _| {
        PENDING.with(|x| x.set(None));
        ok()
    }),
    ("TableRetrieve", |wp, a| retrieve(wp, part(a.int(0))?)),
    ("TableCellCopy", |wp, a| {
        let n = a.int_or(1, 1).clamp(1, 32765) as usize;
        match a.int(0) {
            0 => copy_cell(wp, |r, c| (1..=n).map(|i| (r + i, c)).collect()),
            3 => copy_cell(wp, |r, c| (1..=n).map(|i| (r, c + i)).collect()),
            // (to a cell: TableMoveModeEnd puts it where the cursor is then)
            4 => take(wp, 4, 1),
            _ => err(INVALID),
        }
    }),
    ("TableCellCopyTo", |wp, a| {
        // `B3`, also written `3B`
        let s = a.s(0);
        let digits: String = s.chars().filter(|ch| ch.is_ascii_digit()).collect();
        let letters: String = s.chars().filter(|ch| ch.is_ascii_alphabetic()).collect();
        let Some(to) = math::parse_ref(&format!("{letters}{digits}")) else { return err(INVALID) };
        let (t, _, _) = cur(wp)?;
        if to.0 >= t.rows.len() || to.1 >= t.cols.len() {
            return err(INVALID);
        }
        copy_cell(wp, |_, _| vec![to])
    }),
    // ---- text columns
    ("ColumnsDefinitionSimple", col_def_simple),
    ("ColumnsDefinition", col_def_custom),
    ("ColumnsOff", |wp, _| code(wp, Code::ColOff)),
    ("HardColumnBreak", |wp, _| ed(wp, columns::hard_page)),
    ("PosColNext", |wp, _| ed(wp, |e| {
        columns::goto_column(e, GoCol::Next);
    })),
    ("PosColPrevious", |wp, _| ed(wp, |e| {
        columns::goto_column(e, GoCol::Prev);
    })),
    ("PosColNextWP51", |wp, _| ed(wp, |e| {
        columns::goto_column(e, GoCol::Next);
    })),
    ("PosColPreviousWP51", |wp, _| ed(wp, |e| {
        columns::goto_column(e, GoCol::Prev);
    })),
    ("PosColFirst", |wp, _| ed(wp, |e| {
        columns::goto_column(e, GoCol::First);
    })),
    ("PosColLast", |wp, _| ed(wp, |e| {
        columns::goto_column(e, GoCol::Last);
    })),
    ("PosColTop", |wp, _| col_line(wp, 0)),
    ("PosColBottom", |wp, _| col_line(wp, 1)),
    ("PosColUp", |wp, _| col_line(wp, 2)),
    ("PosColDown", |wp, _| col_line(wp, 3)),
    // ---- math columns
    ("Math", |wp, a| code(wp, Code::Math(a.on(0, true)))),
    ("MathCalculate", |wp, _| {
        math::recalc(wp, true);
        ok()
    }),
    ("MathDefinitionStart", |wp, _| {
        // the definition in effect at the cursor is what the columns start as
        let e = wp.ed_ref();
        let now = e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rev().find_map(|el| if let El::Code(Code::MathDef(d)) = el { Some(d.clone()) } else { None });
        MATH_DEF.with(|d| *d.borrow_mut() = Some(now.unwrap_or_else(MathCol::defaults)));
        ok()
    }),
    ("MathColumn", |_, a| math_column(a)),
    ("MathDefinitionEnd", |wp, _| math_def_end(wp)),
    // ---- floating cells
    ("FloatingCellCreate", |wp, _| ed(wp, |e| {
        // (the formula comes with FloatingCellFormula; the cursor waits inside)
        e.insert_els(&[El::Code(Code::FltCell(String::new())), El::Code(Code::FltCellEnd)]);
        e.cursor -= 1;
    })),
    ("FloatingCellEdit", |wp, _| {
        if float(wp).is_some() {
            return ok();
        }
        // the one before the cursor, else the next
        let e = wp.ed_ref();
        let is = |el: &El| matches!(el, El::Code(Code::FltCell(_)));
        match e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rposition(is).or_else(|| e.doc.els.iter().position(is)) {
            Some(i) => ed(wp, |e| e.cursor = i + 1),
            None => Err(Stop::NotFound),
        }
    }),
    ("FloatingCellFormula", |wp, a| float_formula(wp, a.s(0))),
    ("FloatingCellBegin", |wp, _| match float(wp) {
        Some((i, _)) => ed(wp, |e| e.cursor = i + 1),
        None => ok(),
    }),
    ("FloatingCellEnd", |wp, _| match float(wp) {
        Some((_, j)) => ed(wp, |e| e.cursor = j + 1),
        None => ok(),
    }),
    // ---- spreadsheet
    ("SpreadsheetImportFilename", |_, a| {
        SHEET.with(|s| s.borrow_mut().0 = a.s(0));
        ok()
    }),
    ("SpreadsheetImportRange", |_, a| {
        SHEET.with(|s| s.borrow_mut().1 = a.s(0));
        ok()
    }),
    ("SpreadsheetImportType", |_, a| {
        let table = match a.int(0) {
            1 => false,
            5 => true,
            _ => return err(INVALID),
        };
        SHEET.with(|s| s.borrow_mut().2 = table);
        ok()
    }),
    ("SpreadsheetImportPerform", |wp, _| sheet(wp, 0, true)),
    ("SpreadsheetCreateLink", |wp, _| sheet(wp, 1, false)),
    ("SpreadsheetCreateLinkPerform", |wp, _| sheet(wp, 1, true)),
    ("SpreadsheetEditLink", |wp, _| sheet(wp, 2, false)),
    ("SpreadsheetEditLinkPerform", |wp, _| sheet(wp, 2, true)),
    ("SpreadsheetUpdateLinks", |wp, _| {
        crate::sheet::update_links(wp);
        flashed(wp)
    }),
];

#[cfg(test)]
mod tests {
    use crate::mac6_tests::{keys, press, run, start, text, wp};

    const T32: &str = "[Tbl Def:I;3,2.17\",2.17\",2.17\"]";
    const T22: &str = "[Tbl Def:I;2,3.25\",3.25\"]";

    /// What the reader of this program makes of the documents the real 6.2 saved for these macros.
    #[test]
    fn tables_as_the_real_6_2() {
        let cases: [(&str, &str); 7] = [
            // as the real 6.2
            ("TableCreate(3;2) Type(\"a\") PosTableCellNext Type(\"b\") PosTableCellDown Type(\"c\") PosTableRowBeg Type(\"d\") PosTableEnd Type(\"e\") PosTableBeg Type(\"f\") PosTableCell(\"B2\") Type(\"g\")", "[Tbl Def:I;3,2.17\",2.17\",2.17\"][Row][Cell]fa[Cell]b[Cell][Row][Cell]d[Cell]gc[Cell]e[Tbl Off]"),
            ("TableCreate(3;3) Type(\"x\") TableInsertRow(1;Before!) Type(\"r\") PosTableCellNext TableInsertColumn(1;After!) Type(\"c\") PosTableEnd TableDeleteRow(1) Type(\"z\")", "[Tbl Def:I;4,2.17\",1.08\",1.08\",2.17\"][Row][Cell]r[Cell][Cell]c[Cell][Row][Cell]x[Cell][Cell][Cell][Row][Cell][Cell][Cell][Cell]z[Tbl Off]"),
            ("TableCreate(3;3) BlockOn(CharMode!) PosTableCellNext PosTableCellDown TableCellsJoin Type(\"j\")", "[Tbl Def:I;3,2.17\",2.17\",2.17\"][Row][Cell][Join:2x2]j[Cell][Cell][Row][Cell][Cell][Cell][Row][Cell][Cell][Cell][Tbl Off]"),
            ("TableCreate(2;2) TableCellAttributeOn(Bold!) Type(\"b\") PosTableCellNext TableColumnAttributeOn(Italics!) Type(\"i\")", "[Tbl Def:I;2,3.25\",3.25\"][Row][Cell][Cell Attr:Bold]b[Cell][Col Fmt:Italic]i[Row][Cell][Cell][Tbl Off]"),
            // (the real 6.2 shows the result of this formula as 5: a plain formula has two digits here)
            ("TableCreate(3;2) Type(\"2\") PosTableCellNext Type(\"3\") PosTableCellNext TableFormula(\"A1+B1\") PosTableCellDown TableCellNumberFormat(Currency!) Type(\"5\") TableCalculate", "[Tbl Def:I;3,2.17\",2.17\",2.17\"][Row][Cell]2[Cell]3[Cell][Formula:A1+B1]5.00[Row][Cell][Cell][Cell][Num Type:Currency][Value:5]$5.00[Tbl Off]"),
            ("TableCreate(2;3) TableHeader(Yes!) TablePosition(AlignCenter!) TableCellLock(Yes!) PosTableCellDown TableCellVerticalAlignment(Bottom!)", "[Tbl Def:I;2,3.25\",3.25\"][Tbl Opt:Hdr 1;Pos Center][Row][Cell][Cell Opt:Lock][Cell][Row][Cell][Cell Opt:Bottom][Cell][Row][Cell][Cell][Tbl Off]"),
            // (the real 6.2 has no return between the two tables)
            ("TableCreate(2;2) Type(\"a\") PosTableCellNext Type(\"b\") PosTableCellNext Type(\"c\") PosTableTopCellNext Type(\"d\") PosTableTopCellNext Type(\"e\") TableSplit", "[Tbl Def:I;2,3.25\",3.25\"][Row][Cell]a[Cell]b[Row][Cell]c[Cell]d[Tbl Off]\n[Tbl Def:I;2,3.25\",3.25\"][Row][Cell]e[Cell][Tbl Off]"),
        ];
        for (src, want) in cases {
            assert_eq!(run(src), want, "{src}");
        }
    }

    #[test]
    fn cursor_in_tables() {
        let t = |moves: &str| run(&format!("TableCreate(3;2) {moves} Type(\"x\")"));
        let cells = |k: usize| {
            let mut s = T32.to_string();
            for i in 0..6 {
                s += if i % 3 == 0 { "[Row][Cell]" } else { "[Cell]" };
                if i == k {
                    s += "x";
                }
            }
            s + "[Tbl Off]"
        };
        assert_eq!(t("PosTableEnd"), cells(5));
        assert_eq!(t("PosTableEnd PosTableBeg"), cells(0));
        assert_eq!(t("PosTableCellNext PosTableCellNext PosTableCellNext"), cells(3));
        assert_eq!(t("PosTableEnd PosTableCellNext"), cells(5));
        assert_eq!(t("PosTableCellPrevious"), cells(0));
        assert_eq!(t("PosTableEnd PosTableCellPrevious PosTableCellUp"), cells(1));
        assert_eq!(t("PosTableCellDown PosTableCellDown PosTableRowEnd"), cells(5));
        assert_eq!(t("PosTableCell(\"C2\") PosTableRowBeg"), cells(3));
        assert_eq!(t("PosTableCell(\"b2\") PosTableColTop"), cells(1));
        assert_eq!(t("PosTableCellNext PosTableColBottom"), cells(4));
        assert_eq!(t("PosTableCell(\"C2\") PosTableGoPrevious"), cells(0));
        assert_eq!(t("PosTableTopCellNext PosTableTopCellPrevious PosTableTopCellNext"), cells(1));
        assert_eq!(t("PosTableCell(\"B1\") TableBlockOn PosTableCell(\"C2\") PosTableBlockBeg TableBlockOff"), cells(1));
        // top and bottom of a cell; outside a table the commands are errors
        assert_eq!(run("TableCreate(1;1) Type(\"a\") HardReturn Type(\"b\") PosTableCellTop Type(\"1\") PosTableCellBottom Type(\"2\")"), "[Tbl Def:I;1,6.5\"][Row][Cell]1a\n2b[Tbl Off]");
        assert_eq!(run("ONERROR(e) PosTableCellNext Type(\"no\") QUIT LABEL(e) Type(\"err\")"), "err");
        // TableEdit finds the table before the cursor
        assert_eq!(run("TableCreate(1;1) PosDocBottom Type(\"z\") TableEdit Type(\"in\")"), "[Tbl Def:I;1,6.5\"][Row][Cell]in[Tbl Off]z");
    }

    #[test]
    fn rows_columns_and_widths() {
        assert_eq!(run("TableCreate(2;2) Type(\"a\") TableInsertRow(2;After!) Type(\"n\")"), format!("{T22}[Row][Cell]a[Cell][Row][Cell]n[Cell][Row][Cell][Cell][Row][Cell][Cell][Tbl Off]"));
        assert_eq!(run("TableCreate(2;2) PosTableCellNext Type(\"b\") TableDeleteColumn(1) Type(\"a\")"), "[Tbl Def:I;1,3.25\"][Row][Cell]a[Row][Cell][Tbl Off]");
        assert_eq!(run("ONERROR(e) TableCreate(2;1) TableDeleteRow(1) QUIT LABEL(e) Type(\"kept\")"), format!("{T22}[Row][Cell]kept[Cell][Tbl Off]"));
        assert_eq!(run("TableCreate(2;1) TableColumnWidth(1\") PosTableCellNext TableColumnWidthShrink TableColumnWidthGrow TableColumnWidthGrow"), "[Tbl Def:I;2,1\",3.35\"][Row][Cell][Cell][Tbl Off]");
        assert_eq!(run("TableCreate(2;1) TableFormatWidths(2\") TableAdjustBegin TableAdjustColumnWidth(2;1.5\") TableAdjustEnd"), "[Tbl Def:I;2,2\",1.5\"][Row][Cell][Cell][Tbl Off]");
        // joined cells come apart again; two tables become one
        assert_eq!(run("TableCreate(2;1) BlockOn(CharMode!) PosTableCellNext TableCellsJoin TableSplitColumn(2) Type(\"s\")"), format!("{T22}[Row][Cell]s[Cell][Tbl Off]"));
        assert_eq!(run("TableCreate(2;2) PosTableCellDown TableSplit PosDocTop TableEdit TableJoin Type(\"j\")"), format!("{T22}[Row][Cell]j[Cell][Row][Cell][Cell][Tbl Off]"));
    }

    #[test]
    fn format_of_cells() {
        // justification stays in its cells
        assert_eq!(run("TableCreate(2;1) TableCellJustification(Center!) Type(\"m\")"), format!("{T22}[Row][Cell][Just:Center]m[Cell][Just:Full][Tbl Off]"));
        assert_eq!(run("TableCreate(2;2) PosTableCellNext TableColumnJustification(Right!) Type(\"r\")"), format!("{T22}[Row][Cell][Cell][Col Fmt:Right][Just:Right]r[Row][Cell][Just:Full][Cell][Just:Right][Tbl Off][Just:Full]"));
        // attributes: around what stands in the cells; Off takes them away
        assert_eq!(run("TableCreate(2;1) Type(\"a\") PosTableCellNext Type(\"b\") TableAttributeOn(Bold!;Underline!)"), format!("{T22}[Row][Cell][Col Fmt:Bold, Underline]a[Cell][Col Fmt:Bold, Underline]b[Tbl Off]"));
        assert_eq!(run("TableCreate(2;1) Type(\"a\") TableCellAttributeOn(Bold!) TableCellAttributeOn(Italics!) TableCellAttributeOff(Every!) TableCellUseColumnAttribute(Yes!)"), format!("{T22}[Row][Cell]a[Cell][Tbl Off]"));
        // lines, fill, border
        assert_eq!(run("TableCreate(2;2) TableCellFillStyle(Fill10!) Type(\"s\") PosTableCellNext TableCellLine(Outside!;DoubleLine!)"), format!("{T22}[Row][Cell][Cell Lines:Shade On]s[Cell][Cell Lines:Left Double][Row][Cell][Cell][Cell Lines:Top Double][Tbl Off]"));
        assert_eq!(run("TableCreate(2;1) PosTableCellNext TableCellLine(Left!;ThickLine!) TableCellLine(Left!;TableDefaultLine!) TableCellFillStyle(Fill30!) TableCellFillStyle(NoFill!)"), format!("{T22}[Row][Cell][Cell][Tbl Off]"));
        assert_eq!(run("TableCreate(1;1) TableBorderEditBegin TableBorder(ThickBorder!) TableBorderEditEnd(Save!) TableBorderEditBegin TableBorder(NoBorder!) TableBorderEditEnd(Cancel!)"), "[Tbl Def:I;1,6.5\"][Row][Cell][Cell Lines:Left Thick;Right Thick;Top Thick;Bottom Thick][Tbl Off]");
        // settings of cells and of the table
        assert_eq!(run("TableCreate(1;2) TableCellIgnoreCalculation(Yes!) TableCellLock(Yes!) TableCellLock(No!) TablePosition(AlignAbsolute!;2\") TableMarginLeft(0.2\") TableHeader(Yes!) PosTableCellDown TableHeader(Yes!)"), "[Tbl Def:I;1,6.5\"][Tbl Opt:Hdr 2;Spacing 0.2\",0.083\",0.1\",0\";Pos 2\"][Row][Cell][Cell Opt:Ignore][Row][Cell][Tbl Off]");
    }

    #[test]
    fn rows_columns_fills_of_6_x_and_tables_from_text() {
        let has = |src: &str, want: &[&str]| {
            let got = run(src);
            for w in want {
                assert!(got.contains(w), "{src}: {w} not in {got}");
            }
        };
        has("TableCreate(2;2) TableRowHeight(Fixed!;0.5\") TableRowNumberOfLines(Single!) PosTableCellDown TableRowMarginTop(0.05\")", &["[Row][Cell][Row Fmt:Hgt 0.5\"", "[Row][Cell][Row Fmt:"]);
        has("TableCreate(2;1) TableRowHeight(Fixed!;0.5\") TableRowHeight(Auto!) Type(\"x\")", &["[Row][Cell]x[Cell]"]);
        has("TableCreate(2;1) PosTableCellNext TableColumnJustification(DecAlign!) TableColumnDecimalAlignDigits(3) TableColumnFixedWidth(Yes!)", &["[Cell][Cell][Col Fmt:Dec Align;Digits 3;Fixed Width]"]);
        has("TableCreate(2;1) TableCellJustification(DecAlign!) TableColumnsFixedWidth(Yes!) TableDecimalAlignmentDistance(0.7\")", &["Dec Align", "[Cell][Col Fmt:Dec 0.7\";Fixed Width]"]);
        has("TableCreate(2;1) Type(\"abcdefghij\") TableColumnSize2Fit", &["[Tbl Def:I;2,1.", ",3.25\"]"]);
        has("TableCreate(1;1) TableCellFillStyle(Fill30!) TableCellLine(Left!;ThinThickLine!)", &["[Cell Look:"]);
        has("TableCreate(1;1) TableCellFillColors(\"Cyan\";0;255;255;100;\"Magenta\";255;0;255;100)", &["[Cell Look:"]);
        has("Type(\"a\") Tab Type(\"b\") HardReturn Type(\"c\") Tab Type(\"d\") PosDocTop BlockOn(CharMode!) PosDocBottom TableConvertFrom(TabularColumns!)", &["[Row][Cell]a[Cell]b[Row][Cell]c[Cell]d[Tbl Off]"]);
    }

    #[test]
    fn number_types_formulas_names() {
        assert_eq!(run("TableCreate(2;1) TableColumnNumberFormat(Fixed2!) TableColumnNumberDecimalDigits(3) Type(\"2\") PosTableCellNext TableFormula(\"A1*2\")"), format!("{T22}[Row][Cell][Col Num Type:Fixed 3][Value:2]2.000[Cell][Formula:A1*2]4.00[Tbl Off]"));
        assert_eq!(run("TableCreate(1;1) TableNumberFormat(Currency!) TableNumberSelectCurrency(UnitedKingdom!) TableNumberNegativeNumber(Minus!) Type(\"-3\") TableCalculate"), "[Tbl Def:I;1,6.5\"][Row][Cell][Tbl Num Type:Currency;Neg -;£][Value:-3]£-3.00[Tbl Off]");
        assert_eq!(run("TableCreate(1;1) TableCellNumberFormat(Percent!) TableCellUseColumnNumberType(Yes!) Type(\"1+2\") TableTextToFormula"), "[Tbl Def:I;1,6.5\"][Row][Cell][Formula:1+2]3.00[Tbl Off]");
        // a formula copied down is adjusted; AutoFill continues a series
        assert_eq!(run("TableCreate(2;2) Type(\"1\") PosTableCellNext TableFormula(\"A1+1\") TableCellCopy(Down!;1) PosTableCellDown PosTableCellPrevious Type(\"5\") TableCalculateAll"), format!("{T22}[Row][Cell]1[Cell][Formula:A1+1]2.00[Row][Cell]5[Cell][Formula:A2+1]6.00[Tbl Off]"));
        assert_eq!(run("TableCreate(3;1) Type(\"1\") PosTableCellNext Type(\"2\") PosTableBeg TableBlockOn PosTableEnd TableDataFill"), format!("{T32}[Row][Cell]1[Cell]2[Cell]3[Tbl Off]"));
        assert_eq!(run("TableCreate(2;1) Type(\"k\") TableCellCopyTo(\"B1\")"), format!("{T22}[Row][Cell]k[Cell]k[Tbl Off]"));
        // names
        let named = run("TableCreate(2;1) Type(\"4\") TableNameAdd(Cell!;\"Tot\") PosTableCellNext TableFormula(\"Tot*2\")");
        assert!(named.ends_with("[Cell][Formula:TOT*2]8.00[Tbl Off]") || named.ends_with("[Cell][Formula:Tot*2]8.00[Tbl Off]"), "{named}");
        let gone = run("TableCreate(2;1) TableNameAdd(Cell!;\"Tot\") TableNameChange(\"Tot\";\"Sum\") TableNameDelete(\"Table_A.Sum\") ONNOTFOUND(n) TableNameDelete(\"Sum\") QUIT LABEL(n) Type(\"none\")");
        assert_eq!(gone, format!("{T22}[Row][Cell]none[Cell][Tbl Off]"));
    }

    #[test]
    fn move_copy_and_retrieve() {
        let abc = "TableCreate(2;2) Type(\"a\") PosTableCellNext Type(\"b\") PosTableCellNext Type(\"c\") PosTableCellNext Type(\"d\") PosTableBeg ";
        assert_eq!(run(&format!("{abc}TableMove(Row!) TableMoveModeEnd TableRetrieve(Row!)")).replace("[Just:Left]", ""), format!("{T22}[Row][Cell]a[Cell]b[Row][Cell]a[Cell]b[Row][Cell]c[Cell]d[Tbl Off]"));
        assert_eq!(run(&format!("{abc}TableCopy(Cell!) PosTableEnd TableMoveModeEnd")).replace("[Just:Left]", ""), format!("{T22}[Row][Cell]a[Cell]b[Row][Cell]c[Cell]a[Tbl Off]"));
        assert_eq!(run(&format!("{abc}TableBlockOn PosTableCellNext TableDeleteBlock TableCopy(Row!) TableMoveModeCancel TableMoveModeEnd")).replace("[Just:Left]", ""), format!("{T22}[Row][Cell][Cell][Row][Cell]c[Cell]d[Tbl Off]"));
    }

    #[test]
    fn text_columns() {
        // as the real 6.2 (its column break in the last parallel column is a new row of columns here)
        assert_eq!(run("ColumnsDefinitionSimple(2;Newspaper!;1.0;0.5\") Type(\"one\") HardColumnBreak Type(\"two\") ColumnsOff Type(\"after\")"), "[Col Def:Newspaper;2;1\",4\";4.5\",7.5\"][Col On]one[HPg]two[Col Off]after");
        assert_eq!(run("ColumnsDefinition(Parallel!; 1.0; {2\"; NotFixed!; 1\"; Fixed!; 3\"; NotFixed!}) Type(\"l\") HardColumnBreak Type(\"r\")"), "[Col Def:Parallel;2;1\",3.2\";4.2\",7.5\"][Col On]l[HPg]r");
        // moving between columns and rows of columns
        let p = "ColumnsDefinitionSimple(2;Parallel!) Type(\"a\") HardColumnBreak Type(\"b\") HardColumnBreak Type(\"c\") HardColumnBreak Type(\"d\") ";
        let moved = |m: &str| run(&format!("{p}{m} Type(\"*\")")).replace("[Col Def:Parallel;2;1\",4\";4.5\",7.5\"]", "");
        assert_eq!(moved(""), "[Col On]a[HPg]b[Col Off]\n[Col On]c[HPg]d*");
        assert_eq!(moved("PosColPrevious"), "[Col On]a[HPg]b[Col Off]\n[Col On]c*[HPg]d");
        assert_eq!(moved("PosColUp PosColTop"), "[Col On]a[HPg]*b[Col Off]\n[Col On]c[HPg]d");
        assert_eq!(moved("PosColUp PosColFirst PosColDown PosColLast"), "[Col On]a[HPg]b[Col Off]\n[Col On]c[HPg]*d");
    }

    #[test]
    fn math_floating_cells_and_spreadsheet_state() {
        assert_eq!(run("MathDefinitionStart MathColumn(1;MathNumeric!;Parentheses!;3) MathColumn(2;MathCalculate!;MinusSign!;2;\"A*2\") MathDefinitionEnd Math(On!) Tab Type(\"5\") HardReturn Tab Type(\"7\") HardReturn Math(Off!)"), "[Math Def][Math On][Tab]5\n[Tab]7\n[Math Off]");
        assert_eq!(run("ONERROR(e) MathColumn(1;MathText!) QUIT LABEL(e) Type(\"err\")"), "err");
        // (the real 6.2 shows the result as 5: a plain formula has two digits here)
        assert_eq!(run("Type(\"v=\") FloatingCellCreate FloatingCellFormula(\"2+3\") FloatingCellEnd Type(\" end\") TableCalculateAll"), "v=[Flt Cell Begin:2+3]5.00[Flt Cell End] end");
        assert_eq!(run("FloatingCellCreate FloatingCellFormula(\"2*4\") PosDocBottom FloatingCellEdit FloatingCellFormula(\"1+1\") FloatingCellBegin Type(\"<\")"), "[Flt Cell Begin:1+1]<2.00[Flt Cell End]");
        // a link without a file is an error; the keys of the user are not needed anywhere
        let mut w = wp();
        start(&mut w, "ONERROR(e) SpreadsheetImportType(Table!) SpreadsheetImportRange(\"A1:B2\") SpreadsheetImportPerform QUIT LABEL(e) Type(\"nofile\")");
        press(&mut w, crate::keys::Input::Char('!'));
        keys(&mut w, "");
        assert_eq!(text(&w), "nofile!");
    }
}
