//! Tables as a whole: joining two tables, splitting one, making a table
//! from tabular text or parallel columns; cell references that follow
//! their cells when rows or columns are inserted or deleted; Point Mode
//! when a formula is written.

use super::*;

// ------------------------------------------------ references that adjust

/// What happened to the rows or columns of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shift {
    /// `n` rows were put in before row `at` (`n` < 0: rows `at..at - n`
    /// were taken out).
    Rows { at: usize, n: isize },
    Cols { at: usize, n: isize },
}

impl Shift {
    /// Where the cell (r, c) is afterwards.  A cell that was taken out
    /// keeps its address.
    pub fn map(self, r: usize, c: usize) -> (usize, usize) {
        let one = |x: usize, at: usize, n: isize| {
            if n >= 0 {
                if x >= at { x + n as usize } else { x }
            } else if x >= at + (-n) as usize {
                x - (-n) as usize
            } else {
                x
            }
        };
        match self {
            Shift::Rows { at, n } => (one(r, at, n), c),
            Shift::Cols { at, n } => (r, one(c, at, n)),
        }
    }
}

/// The formula with every relative cell reference of its own table put
/// through `map`.  Texts in quotes, function names, names, cells of other
/// tables (`TABLE_A.B2`) and absolute addresses (`[C4]`) stay.
pub fn map_refs(f: &str, map: &dyn Fn(usize, usize) -> (usize, usize)) -> String {
    let cs: Vec<char> = f.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '"' || cs[i] == '[' {
            let close = if cs[i] == '"' { '"' } else { ']' };
            let end = (i + 1..cs.len()).find(|&k| cs[k] == close).unwrap_or(cs.len() - 1);
            out.extend(&cs[i..=end]);
            i = end + 1;
        } else if cs[i].is_alphabetic() || cs[i] == '_' {
            let mut s = String::new();
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_' || cs[i] == '.') {
                s.push(cs[i]);
                i += 1;
            }
            let is_call = cs[i..].iter().find(|c| !c.is_whitespace()) == Some(&'(');
            match crate::math::parse_ref(&s).filter(|_| !is_call && !s.contains('.')) {
                Some((r, c)) => {
                    let (nr, nc) = map(r, c);
                    out.push_str(&format!("{}{}", col_letter(nc), nr + 1));
                }
                None => out.push_str(&s),
            }
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}

/// The formulas of the table whose `[Tbl Def]` is at `def` (those in
/// rows `rows` only, when given) follow their cells.
pub fn adjust(els: &mut [El], def: usize, map: &dyn Fn(usize, usize) -> (usize, usize)) {
    let Some(t) = parse(els, def) else { return };
    let end = t.off.min(els.len());
    for el in els[t.def..end].iter_mut() {
        if let El::Code(Code::Formula(f)) = el {
            if !matches!(f.as_str(), "+" | "=" | "*") {
                *f = map_refs(f, map);
            }
        }
    }
}

pub fn shift(els: &mut [El], def: usize, s: Shift) {
    adjust(els, def, &|r, c| s.map(r, c));
}

// ------------------------------------------------- join and split tables

pub const NOT_BELOW: &str = "ERROR: The table to join must follow this table directly";
pub const OTHER_COLUMNS: &str = "ERROR: Both tables must have the same number of columns";
pub const FIRST_ROW: &str = "ERROR: A table cannot be split in its first row";

/// The codes of a column or of the whole table that stand in a cell.
fn scoped(el: &El) -> bool {
    matches!(el, El::Code(Code::NumType { scope: NumScope::Column | NumScope::Table, .. } | Code::TblX(tblx::TblX::Col(_))))
}

/// Join the table at `def` with the table that follows it directly (only
/// hard returns may stand between them).  The second table takes the
/// format of the first: its columns, options, column settings.
pub fn join_tables(els: &mut Vec<El>, def: usize) -> Result<(), &'static str> {
    let t1 = parse(els, def).ok_or(NOT_BELOW)?;
    let mut k = t1.off + 1;
    while matches!(els.get(k), Some(El::Code(Code::HRt))) {
        k += 1;
    }
    if t1.off >= els.len() || !matches!(els.get(k), Some(El::Code(Code::TblDef { .. }))) {
        return Err(NOT_BELOW);
    }
    let t2 = parse(els, k).ok_or(NOT_BELOW)?;
    if t2.cols.len() != t1.cols.len() {
        return Err(OTHER_COLUMNS);
    }
    // the formulas of the second table: its rows come behind those of the first
    let n1 = t1.rows.len();
    adjust(els, k, &|r, c| (r + n1, c));
    let first = t2.row_codes.first().copied().unwrap_or(t2.off);
    // what belonged to the columns of the second table goes
    for i in (first..t2.off.min(els.len())).rev() {
        if scoped(&els[i]) {
            els.remove(i);
        }
    }
    // [Tbl Off] … [Tbl Def][Tbl Opt] go: the rows follow the rows
    els.drain(t1.off..first);
    Ok(())
}

/// Split the table at `def` in front of row `r`: the rows from `r` on
/// become a table of their own with the same columns, options and column
/// settings, one empty line below the first.  Returns where the new
/// table's `[Tbl Def]` is.
pub fn split_table(els: &mut Vec<El>, def: usize, r: usize) -> Result<usize, &'static str> {
    let t = parse(els, def).ok_or(FIRST_ROW)?;
    if r == 0 || r >= t.rows.len() {
        return Err(FIRST_ROW);
    }
    let types = crate::math::NumTypes::of(els, &t);
    let info = tblx::Info::of(els, &t);
    // column settings that stand in the rows that leave stay with the
    // first table too (the settings of the rows go with their rows)
    crate::math::keep_types(els, def, r..t.rows.len(), 0..0);
    let cols: Vec<(usize, tblx::ColX)> = info.cols.iter().copied().enumerate().collect();
    tblx::write(els, def, &[], &cols, &[], &[]);
    let t = parse(els, def).ok_or(FIRST_ROW)?;
    let at = t.row_codes[r];
    let mut head = vec![El::Code(Code::TblOff), El::Code(Code::HRt), El::Code(Code::TblDef { cols: t.cols.clone() })];
    let opt = opt_at(els, def);
    let opt2 = TblOpt { header_rows: 0, ..opt };
    if !opt2.is_default() {
        head.push(El::Code(Code::TblOpt(opt2)));
    }
    if opt.header_rows as usize > r {
        write_opt(els, def, TblOpt { header_rows: r as u16, ..opt });
    }
    let at = parse(els, def).map_or(at, |t| t.row_codes[r]);
    let def2 = at + 2;
    els.splice(at..at, head);
    // the rows that left: their formulas count from the new first row
    adjust(els, def2, &|rr, c| (rr.saturating_sub(r), c));
    // the second table has the column settings of the first
    for (c, f) in types.cols.iter().enumerate() {
        if f.is_some() {
            crate::math::set_num_type(els, def2, 0, c, NumScope::Column, *f);
        }
    }
    if types.table.is_some() {
        crate::math::set_num_type(els, def2, 0, 0, NumScope::Table, types.table);
    }
    tblx::write(els, def2, &[], &cols, &[], &[]);
    Ok(def2)
}

/// Join (`split` false) or split the table of the cursor (one undo step).
pub fn join_or_split(wp: &mut Wp, split: bool) {
    let res = TableEdit::with_table(wp, |e, t, r, c| {
        let mut els = e.doc.els.clone();
        let res = if split { split_table(&mut els, t.def, r).map(Some) } else { join_tables(&mut els, t.def).map(|_| None) };
        let def2 = res?;
        crate::math::calc_all(&mut els);
        e.set_els(els);
        // the cursor stays in its cell
        if let Some(t) = parse(&e.doc.els, def2.unwrap_or(t.def)) {
            goto_cell(e, &t, if def2.is_some() { 0 } else { r }, c);
        }
        Ok::<(), &'static str>(())
    });
    match res {
        Some(Err(m)) => wp.flash(m),
        Some(Ok(())) => wp.after_edit(),
        None => wp.flash("ERROR: Not in a table"),
    }
}

// --------------------------------------------- a table from blocked text

/// Rows of cells from tabular text: a hard return ends a row, a tab a cell.
pub fn tabular_cells(els: &[El]) -> Vec<Vec<Vec<El>>> {
    let mut rows: Vec<Vec<Vec<El>>> = vec![vec![vec![]]];
    for el in els {
        match el {
            El::Code(Code::HRt | Code::HPg) => rows.push(vec![vec![]]),
            El::Code(Code::Tab | Code::Indent) => rows.last_mut().unwrap().push(vec![]),
            El::Code(c) if matches!(c, Code::Fmt(f) if f.tab_kind().is_some()) => rows.last_mut().unwrap().push(vec![]),
            // (tab settings mean nothing in a cell)
            El::Code(Code::TabSet(_) | Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff) => {}
            other => rows.last_mut().unwrap().last_mut().unwrap().push(other.clone()),
        }
    }
    // a line that starts with a tab: the tab is its indent, not a cell
    for row in rows.iter_mut() {
        if row.len() > 1 && row[0].is_empty() {
            row.remove(0);
        }
    }
    while rows.len() > 1 && rows.last().is_some_and(|r| r.iter().all(|c| c.is_empty())) {
        rows.pop();
    }
    rows
}

/// Rows of cells from parallel columns: every group of columns is a row,
/// a column break (`[HPg]`) ends a cell.  Also the widths of the columns
/// when the block holds their definition.
pub fn parallel_cells(els: &[El]) -> (Vec<Vec<Vec<El>>>, Option<Vec<i32>>) {
    let mut rows: Vec<Vec<Vec<El>>> = vec![];
    let mut widths = None;
    let mut open = false;
    for el in els {
        match el {
            El::Code(Code::ColDef { cols, .. }) => widths = Some(cols.iter().map(|(a, b)| (b - a).max(240)).collect::<Vec<i32>>()),
            El::Code(Code::ColOn) => {
                rows.push(vec![vec![]]);
                open = true;
            }
            El::Code(Code::ColOff) => open = false,
            El::Code(Code::HPg) if open => rows.last_mut().unwrap().push(vec![]),
            El::Code(Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff) => {}
            // (between two groups: the hard return that separates them)
            _ if !open && !rows.is_empty() => {}
            other => {
                if rows.is_empty() {
                    rows.push(vec![vec![]]);
                    open = true;
                }
                rows.last_mut().unwrap().last_mut().unwrap().push(other.clone());
            }
        }
    }
    // the hard return that ends the text of a column is not text of the cell
    for cell in rows.iter_mut().flatten() {
        while matches!(cell.last(), Some(El::Code(Code::HRt))) {
            cell.pop();
        }
    }
    rows.retain(|r| r.iter().any(|c| !c.is_empty()));
    (rows, widths)
}

/// The table made of `rows`, `width` wide (or with the widths given).
pub fn table_of(rows: Vec<Vec<Vec<El>>>, width: i32, widths: Option<Vec<i32>>) -> Vec<El> {
    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(1).clamp(1, 32);
    let cols = match widths {
        Some(w) if w.len() == ncols => w,
        _ => vec![(width / ncols as i32).max(240); ncols],
    };
    let mut v = vec![El::Code(Code::TblDef { cols })];
    for row in rows {
        v.push(El::Code(Code::Row));
        let mut cells = row.into_iter();
        for k in 0..ncols {
            v.push(El::Code(Code::Cell));
            v.extend(cells.next().unwrap_or_default());
            // (what is beyond the last column stays in it)
            if k + 1 == ncols {
                for rest in cells.by_ref() {
                    v.push(El::Ch(' '));
                    v.extend(rest);
                }
            }
        }
    }
    v.push(El::Code(Code::TblOff));
    v
}

/// Alt-F7, Tables, Create with Block on: the block becomes a table
/// (`parallel`: it is parallel columns; otherwise tabular text).
pub fn from_block(wp: &mut Wp, parallel: bool) -> bool {
    let e = wp.ed();
    let Some((a, b)) = e.block_range() else { return false };
    if a >= b || e.doc.els[a..b].iter().any(|el| matches!(el, El::Code(Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff))) || table_at(&e.doc.els, a).is_some() {
        e.block_anchor = None;
        wp.flash("ERROR: The block must be text outside a table");
        return false;
    }
    let f = e.format_state_at(a);
    let width = e.doc.init.page_width - f.left - f.right;
    let (rows, widths) = if parallel { parallel_cells(&e.doc.els[a..b]) } else { (tabular_cells(&e.doc.els[a..b]), None) };
    if rows.is_empty() {
        e.block_anchor = None;
        wp.flash("ERROR: No text to make a table of");
        return false;
    }
    // (no more columns and rows than a table may have)
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let n = rows.len();
    if !crate::tables::size_ok(wp, cols, n) {
        wp.ed().block_anchor = None;
        return false;
    }
    let e = wp.ed();
    let mut v = table_of(rows, width, widths);
    // a table starts on its own line, and text goes on below it
    let lead = a > 0 && !matches!(e.doc.els[a - 1], El::Code(Code::HRt | Code::HPg | Code::TblOff));
    if lead {
        v.insert(0, El::Code(Code::HRt));
    }
    e.snapshot();
    e.block_anchor = None;
    e.doc.els.splice(a..b, v);
    e.modified = true;
    e.relayout();
    let def = a + usize::from(lead);
    if let Some(t) = parse(&e.doc.els, def) {
        goto_cell(e, &t, 0, 0);
    }
    wp.after_edit();
    true
}

/// The choice Alt-F7, Tables, Create shows with Block on.
pub fn from_block_menu() -> Box<dyn Screen> {
    MenuLine::new(&["~Tabular Text", "~Parallel Columns"], |wp, k| {
        if from_block(wp, k == 1) {
            return Some(Box::new(TableEdit::default()) as Box<dyn Screen>);
        }
        None
    })
    .prefix("Create Table from: ")
    .title62("Create Table from Block")
}

// ------------------------------------------------------------ Point Mode

/// The formula prompt of Table Edit with Point Mode: F4 lets the cursor
/// walk through the table; Alt-F4 (or F4 again) starts a block; Enter
/// puts the cell or the block into the formula.
pub struct FormulaEntry {
    prompt: Box<Prompt>,
    /// Point Mode: where the cursor was, and the cell a block started in.
    point: Option<(usize, Option<(usize, usize)>)>,
}

pub fn formula_entry(prompt: Box<Prompt>) -> Box<dyn Screen> {
    Box::new(FormulaEntry { prompt, point: None })
}

impl FormulaEntry {
    fn leave(&mut self, wp: &mut Wp, take: bool) {
        let Some((home, anchor)) = self.point.take() else { return };
        let here = TableEdit::with_table(wp, |_, _, r, c| (r, c));
        let e = wp.ed();
        e.block_anchor = None;
        e.cursor = home.min(e.doc.els.len());
        e.settle_kept();
        wp.after_edit();
        let (Some((r, c)), true) = (here, take) else { return };
        let cell = |r: usize, c: usize| format!("{}{}", col_letter(c), r + 1);
        let text = match anchor.filter(|a| *a != (r, c)) {
            Some(a) => format!("{}:{}", cell(a.0.min(r), a.1.min(c)), cell(a.0.max(r), a.1.max(c))),
            None => cell(r, c),
        };
        let p = &mut self.prompt;
        p.first_key = false;
        for ch in text.chars() {
            p.text.insert(p.pos.min(p.text.len()), ch);
            p.pos += 1;
        }
    }
}

impl Screen for FormulaEntry {
    fn kind(&self) -> crate::ui::ScreenKind {
        if self.point.is_some() { crate::ui::ScreenKind::Other } else { self.prompt.kind() }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some((_, anchor)) = self.point else {
            if matches!(i, Input::Func(Func::Indent)) {
                self.point = Some((wp.ed_ref().cursor, None));
                return Outcome::Keep;
            }
            return self.prompt.input(wp, i);
        };
        let step = |wp: &mut Wp, dr: isize, dc: isize| {
            TableEdit::with_table(wp, |e, t, r, c| {
                let nr = (r as isize + dr).clamp(0, t.rows.len() as isize - 1) as usize;
                // (a row without cells: the cursor stays)
                if t.rows[nr].is_empty() {
                    return;
                }
                let nc = (c as isize + dc).clamp(0, t.rows[nr].len() as isize - 1) as usize;
                goto_cell(e, &t, nr, nc);
            });
            wp.after_edit();
        };
        match i {
            Input::Func(Func::Up) => step(wp, -1, 0),
            Input::Func(Func::Down) => step(wp, 1, 0),
            Input::Func(Func::Left | Func::MarRel) => step(wp, 0, -1),
            Input::Func(Func::Right | Func::Tab) => step(wp, 0, 1),
            Input::Func(Func::Block | Func::Indent) => {
                let at = TableEdit::with_table(wp, |e, t, r, c| {
                    e.block_anchor = if anchor.is_some() { None } else { Some(t.cell_range(&e.doc.els, r, c).0) };
                    (r, c)
                });
                if let Some(p) = self.point.as_mut() {
                    p.1 = if anchor.is_some() { None } else { at };
                }
            }
            Input::Func(Func::Enter | Func::Exit) => self.leave(wp, true),
            Input::Func(Func::Cancel | Func::Esc) => self.leave(wp, false),
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let Some((_, anchor)) = self.point else {
            self.prompt.draw(wp, g);
            return;
        };
        let st = wp.theme.normal;
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', st);
        let c = g.text(0, row, "Point Mode", wp.theme.bold);
        let c = g.text(c, row, if anchor.is_some() { ": Block on; move to the last cell; Enter takes the block" } else { ": move to a cell; Alt-F4 starts a block; Enter takes the cell" }, st);
        let e = wp.ed_ref();
        if let Some((r, cc)) = table_at(&e.doc.els, e.cursor).and_then(|t| t.locate(e.cursor)) {
            let addr = format!("Cell {}{}", col_letter(cc), r + 1);
            if c + addr.len() + 2 < g.cols {
                g.text(g.cols - addr.len() - 1, row, &addr, st);
            }
        }
    }
}
