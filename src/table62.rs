//! Table Edit in the 6.x interface: the framed commands at the bottom
//! (`1 Cell  2 Column  3 Row  4 Table  5 Formula  6 Lines/Fill  7 Join
//! 8 Split` under `Ins  Del  Move/Copy  AutoFill  Calc  Names  Close`),
//! column letters and row numbers around the table, and the boxes Cell
//! Format, Column Format, Row Format, Table Format and Table Formula.
//! They hold what 5.1 has under Size, Format, Header, Math and Options.

use super::*;
use crate::dlg;
use crate::menus::{Edit, Form, Item};
use crate::ui::HitAction;
use std::rc::Rc;

/// The commands of the upper line: label and what choosing it feeds.
const UPPER: [(&str, Input); 7] = [
    ("~Ins", Input::Func(Func::Typeover)),
    ("~Del", Input::Func(Func::Del)),
    ("~Move/Copy", Input::Func(Func::Move)),
    ("A~utoFill", Input::Char('u')),
    ("C~alc", Input::Char('a')),
    ("~Names", Input::Char('n')),
    ("Close", Input::Func(Func::Exit)),
];
const LOWER: [&str; 8] = ["~Cell", "C~olumn", "~Row", "~Table", "~Formula", "~Lines/Fill", "~Join", "~Split"];

/// How many rows of the document the frame covers above the two lines 5.1 has.
const FRAME: usize = 5;

impl TableEdit {
    fn take_block(&mut self, wp: &mut Wp) -> Option<(usize, usize)> {
        wp.ed().block_anchor = None;
        self.block.take()
    }

    /// A number or letter of the 6.x arrangement.
    pub(super) fn input62(&mut self, wp: &mut Wp, ch: char) -> Outcome {
        match ch {
            '1' | 'c' => Outcome::Push(cell_format(self.take_block(wp))),
            '2' | 'o' => Outcome::Push(column_format(self.take_block(wp))),
            '3' | 'r' => {
                let from = self.take_block(wp);
                Outcome::Push(tblui::row_box(wp, from))
            }
            '4' | 't' => Outcome::Push(table_format()),
            '5' | 'f' => Outcome::Push(formula_box()),
            '6' | 'l' => self.input51(wp, &Input::Char('3')),
            '7' | 'j' => self.input51(wp, &Input::Char('7')),
            '8' | 's' => self.input51(wp, &Input::Char('8')),
            'i' => self.input51(wp, &Input::Func(Func::Typeover)),
            'd' => self.input51(wp, &Input::Func(Func::Del)),
            'm' => self.input51(wp, &Input::Func(Func::Move)),
            // Calc, AutoFill, Names: 5.1 has them under 5 Math
            'a' | 'u' | 'n' => {
                let from = if ch == 'a' { None } else { self.take_block(wp) };
                let k = match ch {
                    'a' => 0,
                    'u' => 8,
                    _ => 7,
                };
                match crate::math::table_math_pick(wp, k, from) {
                    Some(s) => Outcome::Push(s),
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let e = wp.ed_ref();
        let at = table_at(&e.doc.els, e.cursor).and_then(|t| t.locate(e.cursor).map(|rc| (t, rc)));
        let y = g.rows - 4;
        if let Some((t, _)) = &at {
            letters_and_numbers(wp, g, t, y - 1);
        }
        // the line above the frame: Block on, messages, the cell
        g.fill_row(y - 1, 0, g.cols, ' ', st);
        if self.block.is_some() {
            g.text(4, y - 1, "Block on", wp.theme.bold);
        } else if let Some(m) = &wp.message {
            g.text(0, y - 1, m, st);
        } else if self.pending.get().is_some() {
            g.text(0, y - 1, RETRIEVE_HINT, st);
        }
        if let (Some((_, (r, c))), true) = (&at, self.block.is_some() || wp.message.is_none()) {
            let addr = format!("Cell {}{}", col_letter(*c), r + 1);
            g.text(g.cols.saturating_sub(addr.len() + 1), y - 1, &addr, st);
        }
        dlg::frame(g, 0, y, g.cols, 4, "Table Edit");
        let mut c = g.text(2, y + 1, "Col Width Ctrl ->", dlg::BOX) + 3;
        for (label, key) in UPPER {
            let end = g.text_mn(c, y + 1, label, dlg::BOX, dlg::MN);
            wp.hit(y + 1, c, end, HitAction::Input(key));
            c = end + 3;
        }
        let mut c = 3;
        for (k, label) in LOWER.iter().enumerate() {
            let key = char::from_digit(k as u32 + 1, 10).unwrap_or('0');
            let c1 = g.text(c, y + 2, &format!("{key} "), dlg::MN);
            let end = g.text_mn(c1, y + 2, label, dlg::BOX, dlg::MN);
            wp.hit(y + 2, c, end, HitAction::Input(Input::Char(key)));
            c = end + 2;
        }
    }
}

/// The Insert box of 6.2: Columns or Rows, How Many, Before or After the
/// Cursor Position.
struct Insert62 {
    rows: bool,
    count: String,
    after: bool,
    typing: bool,
    /// the number before How Many was typed over
    was: String,
    /// the places: the five items, OK, Cancel
    focus: dlg::Focus,
}

const INSERT_OK: usize = 5;

pub(crate) fn insert_box() -> Box<dyn Screen> {
    Box::new(Insert62 { rows: false, count: "1".into(), after: false, typing: false, was: "1".into(), focus: dlg::Focus::new(INSERT_OK) })
}

impl Insert62 {
    /// The focus came to a place: on How Many the typing starts.
    fn land(&mut self) {
        if self.focus.at == 2 {
            self.typing = true;
            self.was = std::mem::take(&mut self.count);
        }
    }
}

impl Screen for Insert62 {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.typing {
            match i {
                Input::Char(c) if c.is_ascii_digit() && self.count.len() < 3 => self.count.push(*c),
                Input::Func(Func::Backspace) => {
                    self.count.pop();
                }
                Input::Func(Func::Enter | Func::Exit | Func::Tab | Func::MarRel | Func::Up | Func::Down | Func::Cancel | Func::Esc) => {
                    self.typing = false;
                    if self.count.parse::<usize>().map_or(true, |n| n == 0) {
                        self.count = if self.was.parse::<usize>().is_ok_and(|n| n > 0) { self.was.clone() } else { "1".into() };
                    }
                    // (Tab, Shift-Tab and the arrows go on to the next
                    // place, Enter to OK, as out of a text field of 6.2)
                    if matches!(i, Input::Func(Func::Enter)) {
                        self.focus.at = INSERT_OK;
                    } else if !matches!(i, Input::Func(Func::Exit | Func::Cancel | Func::Esc)) && self.focus.key(i, 7) {
                        self.land();
                    }
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        if self.focus.key(i, 7) {
            self.land();
            return Outcome::Keep;
        }
        match (i, self.focus.at) {
            (Input::Func(Func::Enter) | Input::Char(' '), k @ 0..=4) => return self.input(wp, &Input::Char(char::from(b'1' + k as u8))),
            (Input::Func(Func::Enter) | Input::Char(' '), 6) => return Outcome::Close,
            _ => {}
        }
        match i {
            Input::Char(c) => {
                let k = match c.to_ascii_lowercase() {
                    '1' | 'c' => 0,
                    '2' | 'r' => 1,
                    '3' | 'h' => 2,
                    '4' | 'b' => 3,
                    '5' | 'a' => 4,
                    _ => return Outcome::Keep,
                };
                // (the letters act where the focus is; How Many takes it)
                match k {
                    0 | 1 => self.rows = k == 1,
                    2 => {
                        self.focus.at = 2;
                        self.land();
                        self.count.clear();
                    }
                    _ => self.after = k == 4,
                }
            }
            Input::Func(Func::Enter | Func::Exit) => {
                let n = self.count.parse::<usize>().unwrap_or(1).max(1);
                if self.rows { insert_rows_at(wp, n, self.after) } else { insert_cols_at(wp, n, self.after) }
                wp.after_edit();
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (40.min(g.cols), 11.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Insert");
        let mark = |on: bool| if on { "(•)" } else { "( )" };
        // (the item with the focus: its label in reverse, behind the mark)
        let rows = [(y + 1, "~Columns", true), (y + 2, "~Rows", true), (y + 4, "~How Many?", false), (y + 6, "~Before Cursor Position", true), (y + 7, "~After Cursor Position", true)];
        let marks = [!self.rows, self.rows, false, !self.after, self.after];
        let mut e = 0;
        for (k, ((row, label, radio), on)) in rows.into_iter().zip(marks).enumerate() {
            let key = char::from(b'1' + k as u8);
            let c = if radio { dlg::choice(wp, g, x + 3, row, key, &format!("{} {label}", mark(on)), false) } else { dlg::choice(wp, g, x + 3, row, key, label, false) };
            if self.focus.is(k) {
                dlg::label(g, x + 6 + if radio { 4 } else { 0 }, row, label, true);
            }
            if !radio {
                e = g.text(c + 1, row, &self.count, dlg::BOX);
            }
        }
        let b = dlg::button(wp, g, x + w - 20, y + h - 2, "OK", self.focus.is(INSERT_OK), Input::Func(Func::Exit));
        dlg::button(wp, g, b + 2, y + h - 2, "Cancel", self.focus.is(INSERT_OK + 1), Input::Func(Func::Cancel));
        g.cursor = match self.focus.at {
            _ if self.typing => Some((e, y + 4)),
            k @ 0..=4 => Some((x + 6, rows[k].0)),
            INSERT_OK => Some((x + w - 19, y + h - 2)),
            _ => Some((b + 3, y + h - 2)),
        };
    }
}

/// The frame covers more of the document than the two lines of 5.1: keep
/// the cursor's row above it.
pub(super) fn keep_clear(wp: &mut Wp) {
    let rows = wp.doc_rows();
    let e = wp.ed();
    e.ensure_layout();
    let lay = &e.layout;
    let li = lay.line_of(e.cursor);
    let Some(d) = lay.line_vrow.get(li).and_then(|v| lay.vrow_drow.get(*v)).copied() else { return };
    let free = rows.saturating_sub(FRAME - 1).max(1);
    if d >= e.top_row + free {
        e.top_row = d + 1 - free;
    }
}

/// Column letters above the table and row numbers beside it, as far as
/// the table is on the screen (rows `..below`).
fn letters_and_numbers(wp: &Wp, g: &mut Grid, t: &Table, below: usize) {
    use crate::layout::{BorderKind, COL_WPU, DRow, VRow};
    if wp.tiles().is_some() || wp.split.is_some() {
        return;
    }
    let st = wp.theme.normal;
    let e = wp.ed_ref();
    let lay = &e.layout;
    // which of the document's tables this is
    let ti = e.doc.els[..t.def.min(e.doc.els.len())].iter().filter(|el| matches!(el, El::Code(Code::TblDef { .. }))).count();
    let Some(geom) = lay.tables.get(ti) else { return };
    let col_of = |x: i32| x / COL_WPU - e.left_col;
    let top = wp.doc_top();
    // (the first row of the table on the screen, is it its top line)
    let mut first: Option<(usize, bool)> = None;
    let mut next: Option<usize> = None;
    for row in top..(top + wp.doc_rows()).min(below) {
        let Some(DRow::V(v)) = lay.drows.get(e.top_row + row - top) else { continue };
        match lay.vrows.get(*v) {
            Some(VRow::Border { table, kind, row: tr }) if *table == ti => {
                first.get_or_insert((row, *kind == BorderKind::Top));
                next = (*kind != BorderKind::Bottom).then_some(*tr);
            }
            Some(VRow::Border { .. }) => next = None,
            Some(VRow::Lines(_)) => {
                if let Some(tr) = next.take() {
                    let n = (tr + 1).to_string();
                    let x = col_of(geom.x[0]) - n.len() as i32;
                    if x >= 0 {
                        g.text(x as usize, row, &n, st);
                    }
                }
            }
            _ => {}
        }
    }
    // the letters: in the row above the table (above the first row of
    // the text that is the line of the menu bar, as in 6.x)
    let row = match first {
        Some((r, true)) if r > 0 => r - 1,
        _ if top > 0 => top - 1,
        _ => return,
    };
    g.fill_row(row, 0, g.cols, ' ', st);
    for c in 0..geom.x.len().saturating_sub(1) {
        let x = (col_of(geom.x[c]) + col_of(geom.x[c + 1])) / 2;
        if x >= 0 && (x as usize) < g.cols {
            g.text(x as usize, row, &col_letter(c), st);
        }
    }
}

fn form(title: &str, items: Vec<Item>) -> Box<dyn Screen> {
    let mut form = Form::new(title, items);
    form.headings = true;
    Box::new(TableOptions { form })
}

fn yes(b: bool) -> Vec<String> {
    vec![(if b { "Yes" } else { "No" }).to_string()]
}

/// The justification of the cell at the cursor.
fn just_name(wp: &Wp, scope: usize) -> Vec<String> {
    if scope < 2 && tblui::cur_dec(wp, scope) {
        return vec!["Decimal Align".into()];
    }
    let e = wp.ed_ref();
    let j = table_at(&e.doc.els, e.cursor).and_then(|t| {
        let (r, c) = t.locate(e.cursor)?;
        let (a, b) = t.cell_range(&e.doc.els, r, c);
        Some(e.format_state_at(a + table_move::lead(&e.doc.els[a..b])).just)
    });
    vec![j.map_or("", |j| j.name()).to_string()]
}

fn just_item(scope: usize) -> Item {
    // (decimal alignment is a matter of cells and columns)
    let names = if scope < 2 { vec!["Left", "Center", "Right", "Full", "Full, All Lines", "Decimal Align"] } else { vec!["Left", "Center", "Right", "Full", "Full, All Lines"] };
    Item { key: '4', labels: vec!["~Justification"], value: Rc::new(move |wp| just_name(wp, scope)), edit: Edit::Choice(names, Rc::new(move |wp, k| tblui::pick_just(wp, scope, None, k))) }
}

fn num_item(scope: NumScope, from: Option<(usize, usize)>) -> Item {
    Item { key: '6', labels: vec!["~Number Type..."], value: Rc::new(move |wp| vec![num_type_name(wp, scope)]), edit: Edit::Sub(Rc::new(move |_| num_type_screen(scope, from))) }
}

fn cur_cell_opt(wp: &Wp) -> CellOpt {
    let e = wp.ed_ref();
    table_at(&e.doc.els, e.cursor).and_then(|t| t.locate(e.cursor).map(|(r, c)| crate::math::cell_opt(&e.doc.els, &t, r, c))).unwrap_or_default()
}

/// 1 Cell: Cell Format (5.1: 2 Format, 1 Cell).  With Block on, 5, 6, 8
/// and 9 work on all its cells.
pub(crate) fn cell_format(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let mut items = tblui::attr_items(0, from);
    items.extend(vec![
        just_item(0),
        Item {
            key: '5',
            labels: vec!["~Vertical Alignment"],
            value: Rc::new(|wp| {
                vec![match cur_cell_opt(wp).valign {
                    VAlign::Top => "Top".into(),
                    VAlign::Center => "Center".into(),
                    VAlign::Bottom => "Bottom".into(),
                }]
            }),
            edit: Edit::Choice(vec!["Top", "Bottom", "Center"], Rc::new(move |wp, k| change_cell_opt(wp, from, |o| o.valign = [VAlign::Top, VAlign::Bottom, VAlign::Center][k.min(2)]))),
        },
        num_item(NumScope::Cell, from),
        tblui::use_column_item(from),
        Item { key: '8', labels: vec!["~Lock"], value: Rc::new(|wp| yes(cur_cell_opt(wp).lock)), edit: Edit::YesNo(Rc::new(move |wp, y| change_cell_opt(wp, from, |o| o.lock = y))) },
        Item { key: '9', labels: vec!["~Ignore When Calculating"], value: Rc::new(|wp| yes(cur_cell_opt(wp).ignore)), edit: Edit::YesNo(Rc::new(move |wp, y| change_cell_opt(wp, from, |o| o.ignore = y))) },
    ]);
    form(if from.is_some() { "Cell Format: Block" } else { "Cell Format" }, items)
}

/// 2 Column: Column Format (5.1: 2 Format, 2 Column, and Ctrl-Arrows for the width).
pub(crate) fn column_format(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let mut items = tblui::attr_items(1, from);
    let mut more = tblui::column_items(from);
    items.push(just_item(1));
    items.push(more.remove(0));
    items.extend(vec![
        num_item(NumScope::Column, from),
        Item {
            key: '8',
            labels: vec!["~Width"],
            value: Rc::new(|wp| {
                let e = wp.ed_ref();
                let w = table_at(&e.doc.els, e.cursor).and_then(|t| t.locate(e.cursor).and_then(|(_, c)| t.cols.get(c).copied()));
                vec![w.map(fmt_inches).unwrap_or_default()]
            }),
            edit: Edit::Fields(Rc::new(|wp, vals| {
                let Some(w) = vals.first().and_then(|s| parse_measure(s)) else { return };
                tblx::set_width(wp, |_, _, _| w);
            })),
        },
    ]);
    items.extend(more);
    form("Column Format", items)
}

/// One side of the spacing between text and lines (5.1: 6 Options, 1).
fn pad_item(key: char, label: &'static str, side: usize) -> Item {
    Item {
        key,
        labels: vec![label],
        value: Rc::new(move |wp| vec![fmt_inches(cur_opt(wp).pad[side])]),
        edit: Edit::Fields(Rc::new(move |wp, vals| {
            if let Some(m) = vals.first().and_then(|s| parse_measure(s)) {
                change_opt(wp, |o| o.pad[side] = m.clamp(0, 1200));
            }
        })),
    }
}

/// 3 Row: Row Format.  The margins are those of every row of the table
/// (5.1: 6 Options, 1 Top and Bottom); Header Rows is 5.1's 4 Header.
pub(crate) fn row_format() -> Box<dyn Screen> {
    let items = vec![
        pad_item('1', "Row Margin ~Top", 2),
        pad_item('2', "Row Margin ~Bottom", 3),
        Item {
            key: '7',
            labels: vec!["~Header Rows"],
            value: Rc::new(|wp| vec![cur_opt(wp).header_rows.to_string()]),
            edit: Edit::Fields(Rc::new(|wp, vals| {
                let Some(n) = vals.first().and_then(|s| s.trim().parse::<u16>().ok()) else { return };
                let Some(rows) = TableEdit::with_table(wp, |_, t, _, _| t.rows.len()) else { return };
                change_opt(wp, |o| o.header_rows = n.min(rows as u16));
            })),
        },
    ];
    form("Row Format", items)
}

/// 4 Table: Table Format (5.1: 6 Options and 1 Size).
pub(crate) fn table_format() -> Box<dyn Screen> {
    let mut opts = option_items();
    let mut take = |key: char, new: char, label: &'static str| {
        let mut it = opts.remove(opts.iter().position(|it| it.key == key).unwrap_or(0));
        (it.key, it.labels) = (new, vec![label]);
        it
    };
    let mut neg = take('2', 'D', "~Display Negative Results");
    neg.value = Rc::new(|wp| vec![(if cur_opt(wp).neg_paren { "Parentheses" } else { "Minus Signs" }).to_string()]);
    let items = vec![
        just_item(2),
        take('5', '6', "~Number Type..."),
        Item {
            key: '7',
            labels: vec!["Column ~Margins", "   Left", "   Right"],
            value: Rc::new(|wp| vec![String::new(), fmt_inches(cur_opt(wp).pad[0]), fmt_inches(cur_opt(wp).pad[1])]),
            edit: Edit::Fields(Rc::new(|wp, vals| {
                change_opt(wp, |o| {
                    for k in 0..2 {
                        if let Some(m) = vals.get(k + 1).and_then(|s| parse_measure(s)) {
                            o.pad[k] = m.clamp(0, 1200);
                        }
                    }
                })
            })),
        },
        take('3', 'P', "~Position"),
        neg,
        // Tab in the last cell adds a row (on in a new table, as in 6.2)
        Item { key: 'R', labels: vec!["Auto ~Row Insert"], value: Rc::new(|wp| yes(!cur_opt(wp).no_auto_row)), edit: Edit::YesNo(Rc::new(|wp, y| change_opt(wp, |o| o.no_auto_row = !y))) },
        Item {
            key: 'S',
            labels: vec!["Table ~Size", "   Rows", "   Columns"],
            value: Rc::new(|wp| {
                let e = wp.ed_ref();
                let (r, c) = table_at(&e.doc.els, e.cursor).map_or((0, 0), |t| (t.rows.len(), t.cols.len()));
                vec![String::new(), r.to_string(), c.to_string()]
            }),
            edit: Edit::Fields(Rc::new(|wp, vals| {
                for k in 0..2 {
                    if let Some(n) = vals.get(k + 1).and_then(|s| s.trim().parse::<usize>().ok()).filter(|n| (1..=32765).contains(n) && (k == 0 || *n <= 32)) {
                        resize(wp, k, n);
                    }
                }
            })),
        },
        // (6.2 has these two under Alt-F7, Tables: Join and Split)
        Item { key: 'J', labels: vec!["~Join with Next Table"], value: Rc::new(|_| vec![String::new()]), edit: Edit::Action(Rc::new(|wp| tblops::join_or_split(wp, false))) },
        Item { key: 'H', labels: vec!["Split Table ~Here"], value: Rc::new(|_| vec![String::new()]), edit: Edit::Action(Rc::new(|wp| tblops::join_or_split(wp, true))) },
    ];
    form("Table Format", items)
}

/// 5 Formula: Table Formula (5.1: 5 Math, and 6 Options for the recognition).
pub(crate) fn formula_box() -> Box<dyn Screen> {
    MenuLine::new(&["~Formula...", "Formula ~Recognition while Typing", "Co~py Formula...", "Subtotal", "Total", "Grand Total", "F~unctions..."], |wp, k| match k {
        0 => crate::math::table_math_pick(wp, 1, None),
        1 => Some(YesNo::new("Formula Recognition while Typing?", wp.settings.formula_recognition, |wp, y| {
            set_recognition(wp, y);
            None
        })),
        // (Copy Formula, + = * and Functions are where 5 Math has them)
        _ => crate::math::table_math_pick(wp, k, None),
    })
    .title62("Table Formula")
    .keys62("12P+=*U")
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

    /// Table Edit in a `rows`×3 table, the cursor in cell (r, c); `boxes`: the 6.2 interface.
    fn edit(boxes: bool, rows: usize, r: usize, c: usize) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxes);
        let mut wp = Wp::new(80, 25);
        if boxes {
            wp.settings.interface = "62".into();
        }
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "213");
        f(&mut wp, Func::Enter);
        keys(&mut wp, &rows.to_string());
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        let e = wp.ed();
        let t = table_at(&e.doc.els, e.cursor).unwrap();
        goto_cell(e, &t, r, c);
        wp.after_edit();
        f(&mut wp, Func::ColumnsTable);
        wp
    }

    fn grid(wp: &Wp) -> Grid {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g
    }

    fn screen(wp: &Wp) -> String {
        let g = grid(wp);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    fn table(wp: &Wp) -> Table {
        parse(&wp.ed_ref().doc.els, 0).unwrap()
    }

    /// In the 6.2 interface, `k` typed in Table Edit shows all of `want`.
    fn shows(k: &str, want: &[&str]) {
        let mut wp = edit(true, 3, 0, 0);
        keys(&mut wp, k);
        let s = screen(&wp);
        for w in want {
            assert!(s.contains(w), "{k}: no \"{w}\" in\n{s}");
        }
    }

    #[test]
    fn insert_before_or_after_the_cursor() {
        let at = |wp: &Wp| table(wp).locate(wp.ed_ref().cursor).unwrap();
        // the last cell of a 2x3 table: a row after it
        let mut wp = edit(true, 2, 1, 2);
        keys(&mut wp, "i25");
        assert!(screen(&wp).contains("2. (•) Rows") && screen(&wp).contains("5. (•) After Cursor Position"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert_eq!((table(&wp).rows.len(), at(&wp).0), (3, 2));
        // two columns after the last one: every row has five cells
        keys(&mut wp, "i1532");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        let t = table(&wp);
        assert!(t.cols.len() == 5 && t.rows.iter().all(|r| r.len() == 5), "{:?}", t.rows);
        // one column before the cursor (the standard of the box, and what 5.1 does)
        let c = at(&wp).1;
        keys(&mut wp, "i");
        f(&mut wp, Func::Enter);
        let t = table(&wp);
        assert!(t.cols.len() == 6 && t.rows.iter().all(|r| r.len() == 6) && at(&wp).1 == c, "{:?}", t.rows);
        // a row after the first of three: the cursor is in the new second row
        let mut wp = edit(true, 3, 0, 1);
        keys(&mut wp, "ira");
        f(&mut wp, Func::Enter);
        assert_eq!((table(&wp).rows.len(), at(&wp).0), (4, 1));
        // 5.1 asks as it did
        let mut wp = edit(false, 2, 0, 0);
        f(&mut wp, Func::Typeover);
        assert!(screen(&wp).contains("Insert: 1 Rows; 2 Columns: 0"), "{}", screen(&wp));
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("Number of Rows: 1"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn insert_box_has_a_focus() {
        // Tab from OK: Cancel, Columns, Rows (Space chooses it), How Many
        // (the number typed into it), Before, After, OK
        let mut wp = edit(true, 2, 0, 0);
        keys(&mut wp, "i");
        for _ in 0..3 {
            f(&mut wp, Func::Tab);
        }
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("2. (•) Rows"), "{}", screen(&wp));
        f(&mut wp, Func::Tab);
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("How Many? 2"), "{}", screen(&wp));
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::Down);
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("5. (•) After Cursor Position"), "{}", screen(&wp));
        f(&mut wp, Func::Tab);
        let g = grid(&wp);
        let s = screen(&wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(" OK ")).unwrap();
        let col = line[..line.find(" OK ").unwrap()].chars().count();
        assert_eq!(g.cells[row * g.cols + col + 1].bg, dlg::SEL.bg, "OK has the focus\n{s}");
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).rows.len(), 4);
        // Enter on Cancel inserts nothing; the numbers still choose at once
        keys(&mut wp, "i");
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).rows.len(), 4);
        keys(&mut wp, "i2");
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).rows.len(), 5);
        crate::dlg::set(false);
    }

    #[test]
    fn the_screen_of_6_2() {
        let wp = edit(true, 3, 1, 1);
        let s = screen(&wp);
        let lines: Vec<&str> = s.lines().collect();
        assert!(lines[21].contains("═ Table Edit ═") && lines[21].starts_with('╔') && lines[24].starts_with('╚'), "{s}");
        assert_eq!(lines[22], "║ Col Width Ctrl ->   Ins   Del   Move/Copy   AutoFill   Calc   Names   Close  ║");
        assert_eq!(lines[23], "║  1 Cell  2 Column  3 Row  4 Table  5 Formula  6 Lines/Fill  7 Join  8 Split  ║");
        assert!(lines[20].ends_with("Cell B2"), "{s}");
        // column letters above the table (in the line of the menu bar), row numbers beside it
        assert_eq!(lines[0].split_whitespace().collect::<Vec<_>>(), ["A", "B", "C"], "{s}");
        assert!(lines[1].trim_start().starts_with('╔') && lines[2].trim_start().starts_with("1║") && lines[4].trim_start().starts_with("2║") && lines[6].trim_start().starts_with("3║"), "{s}");
        // the cursor stays in the cell
        assert_eq!(grid(&wp).cursor.map(|c| c.1), Some(4));
        // Block on is shown above the frame
        let mut wp = wp;
        f(&mut wp, Func::Block);
        assert!(screen(&wp).lines().nth(20).unwrap().contains("Block on"));
        // 5.1 is what it was
        let wp = edit(false, 3, 1, 1);
        let s = screen(&wp);
        assert!(s.contains("1 Size; 2 Format; 3 Lines; 4 Header; 5 Math; 6 Options; 7 Join; 8 Split: 0") && s.contains("Ins Insert; Del Delete; Move Move/Copy;"), "{s}");
        assert!(!s.contains("Table Edit ═") && !s.contains("1║"), "{s}");
        crate::dlg::set(false);
    }

    #[test]
    fn numbers_and_letters_open_the_boxes_of_6_2() {
        for k in ["1", "c"] {
            shows(k, &["Cell Format", "1. Appearance...", "2. Size...", "3. Normal", "4. Justification", "5. Vertical Alignment", "6. Number Type...", "7. Use Column", "8. Lock", "9. Ignore When Calculating", "Close"]);
        }
        for k in ["2", "o"] {
            shows(k, &["Column Format", "1. Appearance...", "2. Size...", "3. Normal", "4. Justification", "5. Decimal Align Position", "6. Number Type...", "8. Width", "9. Fixed Width", "Z. Size Column to Fit"]);
        }
        for k in ["3", "r"] {
            shows(k, &["Row Format", "Row Margins", "1. Top:", "2. Bottom:", "3. ( ) Fixed:", "4. (•) Auto", "5. ( ) Single", "6. (•) Multiple", "7. Header Rows:"]);
        }
        for k in ["4", "t"] {
            shows(k, &["Table Format", "4. Justification", "6. Number Type...", "7. Column Margins", "P. Position", "D. Display Negative Results", "R. Auto Row Insert", "S. Table Size"]);
        }
        for k in ["5", "f"] {
            shows(k, &["Table Formula", "1. Formula...", "2. Formula Recognition while Typing", "P. Copy Formula...", "+. Subtotal", "=. Total", "*. Grand Total", "U. Functions..."]);
        }
        for k in ["6", "l"] {
            shows(k, &["Table Lines", "3. Left...", "4. Right...", "5. Top...", "6. Bottom...", "7. Inside...", "8. Outside...", "A. All...", "F. Fill..."]);
        }
        shows("63", &["Line Styles", "1. None", "3. Double", "7. Extra Thick"]);
        shows("6f", &["Fill", "1. On", "2. Off", "3. Gray Shading (% of black)"]);
        shows("i", &["═ Insert ═", "1. (•) Columns", "2. ( ) Rows", "3. How Many? 1", "4. (•) Before Cursor Position", "5. ( ) After Cursor Position", " OK ", " Cancel "]);
        shows("d", &["Delete", "1. Columns", "2. Rows"]);
        shows("m", &["Move", "1. Block", "2. Row", "3. Column", "4. Cell", "R. Retrieve"]);
        shows("m2", &["Row", "1. Move", "2. Copy", "3. Delete"]);
        shows("n", &["Names", "1. Cell", "2. Column", "3. Row", "4. Table", "B. Block", "L. List"]);
        // the keys of 5.1 that 6.2 has not: nothing
        for k in ["h", "p", "9"] {
            let mut wp = edit(true, 3, 0, 0);
            let before = screen(&wp);
            keys(&mut wp, k);
            assert_eq!(screen(&wp), before, "{k}");
        }
        crate::dlg::set(false);
    }

    #[test]
    fn the_numbers_of_6_2_do_what_they_name() {
        let opt = |wp: &Wp| opt_at(&wp.ed_ref().doc.els, 0);
        let cell = |wp: &Wp, r: usize, c: usize| crate::math::cell_opt(&wp.ed_ref().doc.els, &table(wp), r, c);
        // 1 Cell: justification, vertical alignment, lock, ignore
        let mut wp = edit(true, 3, 1, 1);
        keys(&mut wp, "14c");
        assert_eq!(codes(&wp).matches("[Just:Center]").count(), 1, "{}", codes(&wp));
        assert!(screen(&wp).contains("Cell Format"), "the box stays for the next setting");
        keys(&mut wp, "52");
        keys(&mut wp, "8y");
        keys(&mut wp, "9y");
        assert_eq!(cell(&wp, 1, 1), CellOpt { lock: true, ignore: true, valign: VAlign::Bottom });
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("Number Type: Cell"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        assert!(!screen(&wp).contains("Cell Format") && screen(&wp).contains("1 Cell  2 Column"), "F7 returns to Table Edit");
        // with Block on: all its cells
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "c8y");
        assert!(cell(&wp, 1, 2).lock && !cell(&wp, 0, 2).lock);
        f(&mut wp, Func::Exit);
        // 2 Column: justification of the column, its width
        keys(&mut wp, "24r");
        assert_eq!(codes(&wp).matches("[Just:Right]").count(), 3, "{}", codes(&wp));
        keys(&mut wp, "83");
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).cols[2], 3600);
        f(&mut wp, Func::Exit);
        // 3 Row: margins of the row, header rows
        keys(&mut wp, "31.05");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "2.1");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "72");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        let row = tblx::Info::of(&wp.ed_ref().doc.els, &table(&wp)).row(1);
        assert_eq!((row.mar, opt(&wp).pad[2], opt(&wp).pad[3], opt(&wp).header_rows), (Some([60, 120]), 0, 0, 2));
        // 4 Table: position, negative results, column margins, size, justification, number type
        keys(&mut wp, "4p3");
        keys(&mut wp, "d2");
        keys(&mut wp, "7.2");
        f(&mut wp, Func::Enter);
        keys(&mut wp, ".3");
        f(&mut wp, Func::Enter);
        assert_eq!((opt(&wp).pos, opt(&wp).neg_paren, opt(&wp).pad[0], opt(&wp).pad[1]), (TblPos::Center, true, 240, 360));
        keys(&mut wp, "s5");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "4");
        f(&mut wp, Func::Enter);
        assert_eq!((table(&wp).rows.len(), table(&wp).cols.len()), (5, 4));
        keys(&mut wp, "4l");
        assert_eq!(codes(&wp).matches("[Just:Right]").count(), 0, "{}", codes(&wp));
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("Number Type: Table"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        // 6 Lines/Fill: a line, the fill and its darkness
        keys(&mut wp, "634");
        keys(&mut wp, "lf1");
        keys(&mut wp, "6f325");
        f(&mut wp, Func::Enter);
        let t = table(&wp);
        let (r, c) = t.locate(wp.ed_ref().cursor).unwrap();
        let fmt = t.fmt_of(&wp.ed_ref().doc.els, r, c).unwrap().1;
        assert!(fmt.shade && fmt.lines[0] == Some(LineStyle::Dashed) && opt(&wp).gray == 25, "{fmt:?}");
        // Ins and Del: 1 Columns, 2 Rows
        keys(&mut wp, "i232");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).rows.len(), 7);
        f(&mut wp, Func::Typeover);
        keys(&mut wp, "1");
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).cols.len(), 5);
        keys(&mut wp, "d23");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Del);
        keys(&mut wp, "1");
        f(&mut wp, Func::Enter);
        assert_eq!((table(&wp).rows.len(), table(&wp).cols.len()), (4, 4));
        // 7 Join, 8 Split (and their letters)
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        assert!(codes(&wp).contains("[Join:2x1]"));
        keys(&mut wp, "s");
        assert!(!codes(&wp).contains("[Join:"));
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "jy8");
        assert!(!codes(&wp).contains("[Join:"));
        crate::dlg::set(false);
    }

    #[test]
    fn formula_calc_autofill_and_names_of_6_2() {
        let text = |wp: &Wp, r: usize, c: usize| {
            let (t, els) = (table(wp), &wp.ed_ref().doc.els);
            let (a, b) = t.cell_range(els, r, c);
            els[a..b].iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect::<String>().parse::<f64>().unwrap_or(f64::NAN)
        };
        // 5 Formula, 1 Formula
        let mut wp = edit(true, 3, 0, 0);
        keys(&mut wp, "51");
        keys(&mut wp, "2*21");
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp, 0, 0), 42.0);
        // 2: formula recognition
        let was = wp.settings.formula_recognition;
        keys(&mut wp, if was { "f2n" } else { "f2y" });
        assert_eq!(wp.settings.formula_recognition, !was);
        // P: copy the formula down
        keys(&mut wp, "5p22");
        f(&mut wp, Func::Enter);
        assert_eq!((text(&wp, 1, 0), text(&wp, 2, 0)), (42.0, 42.0));
        // U: the functions
        keys(&mut wp, "5u");
        assert!(screen(&wp).contains("Functions") && screen(&wp).contains("ABS(number)"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        // + in the last cell of the column: the subtotal of what stands above
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Down);
        keys(&mut wp, "5+");
        assert_eq!(text(&wp, 2, 0), 84.0);
        // AutoFill needs a block, and fills it
        keys(&mut wp, "u");
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("AutoFill")), "{:?}", wp.message);
        // Names: 1 Cell
        keys(&mut wp, "n1total");
        f(&mut wp, Func::Enter);
        assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::TblName { name, .. }) if name == "total")));
        // Calc leaves Table Edit where it is
        keys(&mut wp, "a");
        assert!(screen(&wp).contains("1 Cell  2 Column"));
        crate::dlg::set(false);
    }

    #[test]
    fn the_mouse_chooses_the_commands_of_6_2() {
        for (label, want) in [("Names", "1. Cell"), ("4 Table", "Table Format"), ("Move/Copy", "R. Retrieve"), ("Ins", "1. (•) Columns"), ("6 Lines/Fill", "Table Lines"), ("1 Cell", "Cell Format")] {
            let mut wp = edit(true, 3, 0, 0);
            let s = screen(&wp);
            let (row, line) = s.lines().enumerate().skip(21).find(|(_, l)| l.contains(label)).unwrap();
            let col = line[..line.find(label).unwrap()].chars().count();
            wp.mouse(crate::ui::MouseKind::Down, col + 2, row);
            assert!(screen(&wp).contains(want), "{label}: {}", screen(&wp));
        }
        // Close leaves Table Edit
        let mut wp = edit(true, 3, 0, 0);
        let s = screen(&wp);
        let line = s.lines().nth(22).unwrap();
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find("Close").unwrap()].chars().count() + 1, 22);
        assert!(!wp.has_screens());
        crate::dlg::set(false);
    }

    #[test]
    fn the_frame_does_not_hide_the_cell_of_the_cursor() {
        let mut wp = edit(true, 14, 0, 0);
        for _ in 0..13 {
            f(&mut wp, Func::Down);
            let g = grid(&wp);
            let (_, row) = g.cursor.unwrap();
            assert!(row < 20, "row {row}\n{}", screen(&wp));
        }
        assert!(screen(&wp).lines().nth(20).unwrap().ends_with("Cell A14"));
        crate::dlg::set(false);
    }
}
