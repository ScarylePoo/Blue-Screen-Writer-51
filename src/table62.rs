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
pub(crate) const FRAME: usize = 5;

/// A box opened from Table Edit with Block on: the block is off while it
/// is open; when it closes without changing anything (Cancel, Esc), the
/// block is on again as it was.
struct KeepBlock {
    inner: Box<dyn Screen>,
    els: Vec<El>,
    anchor: usize,
    from: (usize, usize),
    parked: Rc<std::cell::Cell<Option<(usize, usize)>>>,
    /// (a Copy chosen in the Move box leaves the document as it was but
    /// is waiting for Enter: that is no Cancel)
    pending: Rc<std::cell::Cell<Option<Part>>>,
}

impl KeepBlock {
    fn after(&mut self, wp: &mut Wp, out: Outcome) -> Outcome {
        match out {
            Outcome::Close | Outcome::CloseAll => {
                let e = wp.ed();
                e.cell_block = None;
                if e.doc.els == self.els && e.block_anchor.is_none() && self.pending.get().is_none() {
                    e.block_anchor = Some(self.anchor.min(e.doc.els.len()));
                    self.parked.set(Some(self.from));
                    e.cell_block = Some(self.from);
                }
                out
            }
            Outcome::Replace(b) => {
                let next = KeepBlock { inner: b, els: std::mem::take(&mut self.els), anchor: self.anchor, from: self.from, parked: self.parked.clone(), pending: self.pending.clone() };
                Outcome::Replace(Box::new(next))
            }
            out => out,
        }
    }
}

impl Screen for KeepBlock {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.inner.input(wp, i);
        self.after(wp, out)
    }
    fn kind(&self) -> crate::ui::ScreenKind {
        self.inner.kind()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        let out = self.inner.mouse_select(wp, n, double);
        self.after(wp, out)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.inner.draw(wp, g)
    }
    fn full_screen(&self) -> bool {
        self.inner.full_screen()
    }
    fn wheel(&mut self, wp: &mut Wp, n: i32) -> bool {
        self.inner.wheel(wp, n)
    }
    #[cfg(test)]
    fn is_form(&self) -> bool {
        self.inner.is_form()
    }
    fn keeps_help_key(&self) -> bool {
        self.inner.keeps_help_key()
    }
    fn take_text(&mut self, s: &str) -> bool {
        self.inner.take_text(s)
    }
    fn pastes(&self) -> bool {
        self.inner.pastes()
    }
    fn takes_file(&self) -> bool {
        self.inner.takes_file()
    }
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        let out = self.inner.take_file(wp, path, select);
        self.after(wp, out)
    }
    fn real_colors(&self) -> bool {
        self.inner.real_colors()
    }
    fn ok_parent(&self) -> bool {
        self.inner.ok_parent()
    }
    fn closing(&mut self, wp: &mut Wp) {
        self.inner.closing(wp);
        self.after(wp, Outcome::Close);
    }
}

impl TableEdit {
    fn take_block(&mut self, wp: &mut Wp) -> Option<(usize, usize)> {
        wp.ed().block_anchor = None;
        self.block.take()
    }

    /// Open box `f` makes for the block (or the cell): with Block on, a
    /// box that changes nothing leaves the block on.
    fn open(&mut self, wp: &mut Wp, f: impl FnOnce(&mut Wp, Option<(usize, usize)>) -> Box<dyn Screen>) -> Outcome {
        let anchor = wp.ed_ref().block_anchor;
        let from = self.take_block(wp);
        let b = f(wp, from);
        self.keep_open(wp, b, from, anchor)
    }

    /// `f`, a key of Table Edit: a menu it opens with Block on leaves the
    /// block on when nothing was chosen (as 5.1 and 6.2 do).
    pub(super) fn keep_block(&mut self, wp: &mut Wp, f: impl FnOnce(&mut Self, &mut Wp) -> Outcome) -> Outcome {
        let (from, anchor) = (self.block, wp.ed_ref().block_anchor);
        match f(self, wp) {
            Outcome::Push(b) if from.is_some() => {
                self.take_block(wp);
                self.keep_open(wp, b, from, anchor)
            }
            out => out,
        }
    }

    fn keep_open(&mut self, wp: &mut Wp, b: Box<dyn Screen>, from: Option<(usize, usize)>, anchor: Option<usize>) -> Outcome {
        wp.ed().cell_block = from;
        match (from, anchor) {
            (Some(from), Some(anchor)) => Outcome::Push(Box::new(KeepBlock { inner: b, els: wp.ed_ref().doc.els.clone(), anchor, from, parked: self.parked.clone(), pending: self.pending.clone() })),
            _ => Outcome::Push(b),
        }
    }

    /// A number or letter of the 6.x arrangement.
    pub(super) fn input62(&mut self, wp: &mut Wp, ch: char) -> Outcome {
        match ch {
            '1' | 'c' => self.open(wp, |_, from| cell_format(from)),
            '2' | 'o' => self.open(wp, |_, from| column_format(from)),
            '3' | 'r' => self.open(wp, |wp, from| tblui::row_box(wp, from)),
            '4' | 't' => self.open(wp, |_, _| table_format()),
            '5' | 'f' => self.open(wp, |_, _| formula_box()),
            '6' | 'l' => self.open(wp, |_, from| tblbox::lines_box(from)),
            '7' | 'j' => self.keep_block(wp, |s, wp| s.input51(wp, &Input::Char('7'))),
            '8' | 's' => self.keep_block(wp, |s, wp| s.input51(wp, &Input::Char('8'))),
            'i' => self.keep_block(wp, |s, wp| s.input51(wp, &Input::Func(Func::Typeover))),
            'd' => self.open(wp, |_, from| tblbox::delete_box(from)),
            'm' => {
                self.pending.set(None);
                let pending = self.pending.clone();
                self.open(wp, move |_, from| tblbox::move_box(from, pending))
            }
            // Calc, AutoFill, Names: 5.1 has them under 5 Math
            'a' | 'u' | 'n' => {
                if ch != 'a' && self.block.is_some() {
                    return self.keep_block(wp, |s, wp| s.math_box(wp, ch));
                }
                self.math_box(wp, ch)
            }
            _ => Outcome::Keep,
        }
    }

    fn math_box(&mut self, wp: &mut Wp, ch: char) -> Outcome {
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

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let e = wp.ed_ref();
        let at = table_at(&e.doc.els, e.cursor).and_then(|t| t.locate(e.cursor).map(|rc| (t, rc)));
        let y = g.rows - 4;
        if let Some((t, _)) = &at {
            letters_and_numbers(wp, g, t, y - 1);
        }
        // the line above the frame: the status line, as 6.2 moves it there
        // (`Table_A.B2 Doc 1 Pg 1 …`), with Block on and messages
        wp.draw_status(g, y - 1);
        if self.block.is_none() && wp.message.is_none() && self.pending.get().is_some() {
            g.text(0, y - 1, RETRIEVE_HINT, st);
        }
        // (with a box over it, 6.2 draws the frame without its titles;
        // dlg::draw_stack makes it single-lined)
        let top = wp.screens.last().is_some_and(|s| std::ptr::addr_eq(&**s as *const dyn Screen, self as *const TableEdit));
        dlg::frame(g, 0, y, g.cols, 4, if top { "Table Edit" } else { "" });
        // the name of the table at the left of the frame
        if let (Some((t, _)), true) = (&at, top) {
            let name = table_name(&e.doc.els, t);
            if name.chars().count() + 30 < g.cols {
                g.put(4, y, ' ', dlg::BOX);
                let end = g.text(5, y, &name, dlg::MN);
                g.put(end, y, ' ', dlg::BOX);
            }
        }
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

/// The Split Cell box of 6.2: Columns or Rows, How Many (offered: as many
/// as the cell has, at least two).
struct Split62 {
    /// the columns and rows of the cell; `None` once a number was typed
    have: Option<(usize, usize)>,
    rows: bool,
    count: String,
    typing: bool,
    /// the number before How Many was typed over
    was: String,
    /// the places: the three items, OK, Cancel
    focus: dlg::Focus,
}

const SPLIT_OK: usize = 3;

pub(super) fn split_box(wp: &mut Wp) -> Box<dyn Screen> {
    let mut b = Split62 { have: Some(tblcells::span(wp)), rows: false, count: String::new(), typing: false, was: String::new(), focus: dlg::Focus::new(SPLIT_OK) };
    b.choose(false);
    Box::new(b)
}

impl Split62 {
    fn choose(&mut self, rows: bool) {
        self.rows = rows;
        if let Some((cs, rs)) = self.have {
            self.count = (if rows { rs } else { cs }).max(2).to_string();
        }
    }
    /// The focus came to a place: on How Many the typing starts.
    fn land(&mut self) {
        if self.focus.at == 2 {
            self.typing = true;
            self.was = std::mem::take(&mut self.count);
        }
    }
}

impl Screen for Split62 {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        const PLACES: usize = SPLIT_OK + 2;
        if self.typing {
            match i {
                Input::Char(c) if c.is_ascii_digit() && self.count.len() < 3 => self.count.push(*c),
                Input::Func(Func::Backspace) => {
                    self.count.pop();
                }
                Input::Func(Func::Enter | Func::Exit | Func::Tab | Func::MarRel | Func::Up | Func::Down | Func::Cancel | Func::Esc) => {
                    self.typing = false;
                    if matches!(i, Input::Func(Func::Cancel | Func::Esc)) || self.count.parse::<usize>().map_or(true, |n| n == 0) {
                        self.count = std::mem::take(&mut self.was);
                    } else {
                        self.have = None;
                    }
                    if matches!(i, Input::Func(Func::Enter)) {
                        self.focus.at = SPLIT_OK;
                    } else if !matches!(i, Input::Func(Func::Exit | Func::Cancel | Func::Esc)) && self.focus.key(i, PLACES) {
                        self.land();
                    }
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        if self.focus.key(i, PLACES) {
            self.land();
            return Outcome::Keep;
        }
        match (i, self.focus.at) {
            (Input::Func(Func::Enter) | Input::Char(' '), k @ 0..=2) => return self.input(wp, &Input::Char(char::from(b'1' + k as u8))),
            (Input::Func(Func::Enter) | Input::Char(' '), 4) => return Outcome::Close,
            _ => {}
        }
        match i {
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'c' => self.choose(false),
                '2' | 'r' => self.choose(true),
                '3' | 'h' => {
                    self.focus.at = 2;
                    self.land();
                }
                _ => {}
            },
            Input::Func(Func::Enter | Func::Exit) => {
                split_cell(wp, self.rows, self.count.parse().unwrap_or(1));
                wp.after_edit();
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (27.min(g.cols), 9.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Split Cell");
        let mark = |on: bool| if on { "(•)" } else { "( )" };
        for (k, (row, label, on)) in [(y + 2, "~Columns", !self.rows), (y + 3, "~Rows", self.rows)].into_iter().enumerate() {
            dlg::choice(wp, g, x + 2, row, char::from(b'1' + k as u8), &format!("{} {label}", mark(on)), false);
            if self.focus.is(k) {
                dlg::label(g, x + 9, row, label, true);
            }
        }
        let c = dlg::choice(wp, g, x + 2, y + 5, '3', "~How Many?", false);
        if self.focus.is(2) {
            dlg::label(g, x + 5, y + 5, "~How Many?", true);
        }
        let e = g.text(c + 4, y + 5, &self.count, dlg::BOX);
        g.text(c + 9, y + 5, "▲▼", dlg::BOX);
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, self.focus.is(SPLIT_OK), self.focus.is(SPLIT_OK + 1), Input::Func(Func::Exit)) + 8;
        g.cursor = match self.focus.at {
            _ if self.typing => Some((e, y + 5)),
            k @ 0..=2 => Some((x + 5, [y + 2, y + 3, y + 5][k])),
            SPLIT_OK => Some((x + w - 19, y + h - 2)),
            _ => Some((b + 3, y + h - 2)),
        };
    }
}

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
        // (as in 6.2: an empty line under the title)
        let (w, h) = (34.min(g.cols), 12.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Insert");
        let mark = |on: bool| if on { "(•)" } else { "( )" };
        // (the item with the focus: its label in reverse, behind the mark)
        let rows = [(y + 2, "~Columns", true), (y + 3, "~Rows", true), (y + 5, "~How Many?", false), (y + 7, "~Before Cursor Position", true), (y + 8, "~After Cursor Position", true)];
        let marks = [!self.rows, self.rows, false, !self.after, self.after];
        let mut e = 0;
        for (k, ((row, label, radio), on)) in rows.into_iter().zip(marks).enumerate() {
            let key = char::from(b'1' + k as u8);
            let c = if radio { dlg::choice(wp, g, x + 3, row, key, &format!("{} {label}", mark(on)), false) } else { dlg::choice(wp, g, x + 3, row, key, label, false) };
            if self.focus.is(k) {
                dlg::label(g, x + 6 + if radio { 4 } else { 0 }, row, label, true);
            }
            // (How Many? with its arrows, as 6.2 draws a number to count)
            if !radio {
                e = g.text(c + 3, row, &self.count, dlg::BOX);
                g.text(c + 7, row, "▲▼", dlg::BOX);
            }
        }
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, self.focus.is(INSERT_OK), self.focus.is(INSERT_OK + 1), Input::Func(Func::Exit)) + 8;
        g.cursor = match self.focus.at {
            _ if self.typing => Some((e, y + 5)),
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
    let Some(d) = (li < lay.lines.len()).then(|| lay.drow_of_line(li)) else { return };
    let free = rows.saturating_sub(FRAME - 1).max(1);
    if d >= e.top_row + free {
        e.top_row = d + 1 - free;
    }
}

/// Columns left of the table in Table Edit of 6.2: the row numbers stand
/// there, the left line of the table in the column behind them.
pub(crate) const ROW_NUMBERS: i32 = 4;

/// Is Table Edit of 6.2 open (under boxes opened from it too), with the
/// whole screen for the document?
fn table_edit_open(wp: &Wp) -> bool {
    crate::dlg::on() && wp.tiles().is_none() && wp.split.is_none() && wp.screens.iter().any(|s| s.kind() == crate::ui::ScreenKind::Menu(298))
}

/// The view of Table Edit in 6.2, after every key and click: the table
/// from the top of the screen (the column letters in the line of the menu
/// bar above it), its left line four columns from the left edge with the
/// row numbers before it; the view moves no more than it must to keep the
/// cursor's cell on the screen.  When Table Edit closes, the view of the
/// document is what it was before.
pub(crate) fn hold_view(wp: &mut Wp) {
    use crate::layout::{BorderKind, COL_WPU, DRow, VRow};
    if !table_edit_open(wp) {
        if let Some((top, left)) = wp.ed().table_view.take() {
            let e = wp.ed();
            e.top_row = top;
            e.left_col = left;
        }
        return;
    }
    let rows = wp.doc_rows().saturating_sub(FRAME - 1).max(1);
    let cols = wp.doc_cols() as i32;
    // (without the menu bar the letters take the line above the table)
    let lead = usize::from(wp.doc_top() == 0);
    let e = wp.ed();
    e.ensure_layout();
    let Some(t) = table_at(&e.doc.els, e.cursor) else { return };
    let entering = e.table_view.is_none();
    if entering {
        e.table_view = Some((e.top_row, e.left_col));
    }
    let lay = &e.layout;
    let ti = e.doc.els[..t.def.min(e.doc.els.len())].iter().filter(|el| matches!(el, El::Code(Code::TblDef { .. }))).count();
    let Some(x0) = lay.tables.get(ti).and_then(|g| g.x.first()).copied() else { return };
    let d0 = lay.drows.iter().position(|d| matches!(d, DRow::V(v) | DRow::Part { v, .. } if matches!(lay.vrows.get(*v), Some(VRow::Border { table, kind: BorderKind::Top, .. }) if *table == ti)));
    let li = lay.line_of(e.cursor);
    let Some(d) = (li < lay.lines.len()).then(|| lay.drow_of_line(li)) else { return };
    let caret = lay.lines.get(li).map_or(0, |l| l.caret_of(e.cursor).0);
    let first = d0.map_or(d, |d0| d0.saturating_sub(lead));
    let mut top = if entering { first } else { e.top_row.max(first.min(d)) };
    if d < top {
        top = d;
    } else if d >= top + rows {
        top = d + 1 - rows;
    }
    e.top_row = top;
    // (a table wider than the screen: it moves left as far as the cursor needs)
    let mut left = x0 / COL_WPU - ROW_NUMBERS;
    if caret >= left + cols - 1 {
        left = caret - cols + 10;
    }
    e.left_col = left;
}

/// The view of Table Edit of 6.2 held after what is not a key (`Wp::after_edit`:
/// a macro step, a resize, a run with --keys).  Only while Table Edit is
/// on the stack: in the middle of its own key it is not, and the key's
/// end (`hold_view`) sets the view.
pub(crate) fn keep_view(wp: &mut Wp) {
    if wp.ed_ref().table_view.is_some() && table_edit_open(wp) {
        hold_view(wp);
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
    // (6.2 shows the table alone: what follows it is not on the screen)
    let mut past = false;
    // (the first line on the screen the first of a row whose line above
    // it is scrolled away: its number all the same)
    if let Some(DRow::V(v) | DRow::Part { v, .. }) = e.top_row.checked_sub(1).and_then(|d| lay.drows.get(d)) {
        if let Some(VRow::Border { table, kind, row: tr }) = lay.vrows.get(*v) {
            if *table == ti && *kind != BorderKind::Bottom {
                next = Some(*tr);
            }
        }
    }
    for row in top..(top + wp.doc_rows()).min(below) {
        if past {
            g.fill_row(row, 0, g.cols, ' ', st);
            continue;
        }
        let Some(v) = lay.vrow_at(e.top_row + row - top) else { continue };
        match lay.vrows.get(v) {
            Some(VRow::Border { table, kind, row: tr }) if *table == ti => {
                past = *kind == BorderKind::Bottom;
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

/// 1 Cell: the box Cell Format.  With Block on, its settings go to all
/// the cells of the block.
pub(crate) fn cell_format(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    tblbox::format_box(0, from)
}

/// 2 Column: the box Column Format (with Block on: the columns of the block).
pub(crate) fn column_format(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    tblbox::format_box(1, from)
}

/// One side of the spacing between text and lines (5.1: 6 Options, 1).
fn pad_item(key: char, label: &'static str, side: usize) -> Item {
    Item {
        key,
        labels: vec![label],
        value: Rc::new(move |wp| vec![crate::doc::fmt_inches_fine(cur_opt(wp).pad[side])]),
        edit: Edit::Fields(Rc::new(move |wp, vals| {
            if let Some(m) = vals.first().and_then(|s| parse_measure(s)) {
                change_opt(wp, |o| o.pad[side] = m.clamp(0, 1200));
            }
        })),
    }
}

/// Row Format as a list (the macro command TableFormatRowDlg; Table Edit
/// has the box of tblui.rs).  The margins are those of every row of the
/// table (5.1: 6 Options, 1 Top and Bottom); Header Rows is 5.1's 4 Header.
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

/// 4 Table: the box Table Format.
pub(crate) fn table_format() -> Box<dyn Screen> {
    tblbox::format_box(2, None)
}

/// 5 Formula: the box Table Formula.
pub(crate) fn formula_box() -> Box<dyn Screen> {
    tblbox::formula_box()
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
        // (6.2: the box Create Table, OK)
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        let e = wp.ed();
        let t = table_at(&e.doc.els, e.cursor).unwrap();
        goto_cell(e, &t, r, c);
        wp.after_edit();
        // (6.2: Alt-F7 opens the box Columns/Tables in a table too; Alt-F11 is Table Edit)
        if boxes {
            wp.input(Input::Func(Func::Other(crate::keys::K62_TABLE_EDIT)));
        } else {
            f(&mut wp, Func::ColumnsTable);
        }
        wp
    }

    /// The cursor into cell (r, c).
    fn go(wp: &mut Wp, r: usize, c: usize) {
        let e = wp.ed();
        let t = table_at(&e.doc.els, e.cursor).unwrap();
        goto_cell(e, &t, r, c);
        wp.after_edit();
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
        assert!(screen(&wp).contains("How Many?   2"), "{}", screen(&wp));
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
        // (the status line above the frame, with the table and the cell;
        // the name of the table in the frame, as in 6.2)
        assert!(lines[20].contains("Table_A.B2 Doc 1 Pg 1 Ln "), "{s}");
        assert!(lines[21].starts_with("╔═══ Table_A ═══"), "{s}");
        // column letters above the table (in the line of the menu bar), row numbers beside it
        assert_eq!(lines[0].split_whitespace().collect::<Vec<_>>(), ["A", "B", "C"], "{s}");
        assert!(lines[1].trim_start().starts_with('╔') && lines[2].trim_start().starts_with("1║") && lines[4].trim_start().starts_with("2║") && lines[6].trim_start().starts_with("3║"), "{s}");
        // the cursor stays in the cell
        assert_eq!(grid(&wp).cursor.map(|c| c.1), Some(4));
        // Block on is shown above the frame
        let mut wp = wp;
        f(&mut wp, Func::Block);
        assert!(screen(&wp).lines().nth(20).unwrap().contains("Block on"));
        // out of Table Edit, the status line still names the table and the cell
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Exit);
        assert!(screen(&wp).lines().nth(24).unwrap().contains("Table_A.B2 Doc 1 Pg 1"), "{}", screen(&wp));
        // 5.1 is what it was
        let wp = edit(false, 3, 1, 1);
        let s = screen(&wp);
        assert!(!s.contains("Table_A"), "{s}");
        assert!(s.contains("1 Size; 2 Format; 3 Lines; 4 Header; 5 Math; 6 Options; 7 Join; 8 Split: 0") && s.contains("Ins Insert; Del Delete; Move Move/Copy;"), "{s}");
        assert!(!s.contains("Table Edit ═") && !s.contains("1║"), "{s}");
        crate::dlg::set(false);
    }

    #[test]
    fn numbers_and_letters_open_the_boxes_of_6_2() {
        for k in ["1", "c"] {
            shows(k, &["Cell Format", "Attributes", "1. Appearance", "2. Size", "[ ] Bold", "[ ] Extra Large", "3. Normal", "Alignment", "4. Justification", "( ) Decimal Align", "5. Vertical Alignment", "(■) Top", "6. Number Type...   General", "7. Use Column", "[X] Attributes", "[X] Justification", "[X] Number Type", "8. [ ] Lock", "9. [ ] Ignore When Calculating", " OK ", " Cancel "]);
        }
        for k in ["2", "o"] {
            shows(k, &["Column Format", "1. Appearance", "3. Normal", "4. Justification", "5. Decimal Align Position", "(■) Digits:    2", "( ) Distance:", "6. Number Type...", "Columns", "   Column Margins", "Left:   0.083\"", "8. Width:  2.17\"", "9. [ ] Fixed Width", "Size Column To Fit", " OK "]);
        }
        for k in ["3", "r"] {
            shows(k, &["Row Format", "Row Margins", "1. Top:", "2. Bottom:", "3. ( ) Fixed:", "4. (•) Auto", "5. ( ) Single", "6. (•) Multiple", "7. [ ] Header Row"]);
        }
        for k in ["4", "t"] {
            shows(k, &["Table Format", "4. Justification", "6. Number Type...", "7. Column Margins", "Table Position", "P. Position   [Left    ↕]", "Distance:  1\"", "R. [X] Auto Row Insert", " Cancel "]);
        }
        // Table Formula opens typing the formula: no numbers until Enter
        for k in ["5", "f"] {
            shows(k, &["Table Formula", "Formula:", "[ ] Formula Recognition at Document Level", "Functions... F5", "Point Mode... F4", "Names... F6", " OK "]);
        }
        let mut wp = edit(true, 3, 0, 0);
        keys(&mut wp, "5");
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("1. Formula:") && screen(&wp).contains("2. [ ] Formula Recognition"), "{}", screen(&wp));
        for k in ["6", "l"] {
            shows(k, &["Table Lines", "Entire Table", "1. Default Line...", "2. Border/Fill...", "Current Cell or Block", "3. Left...    [Default]", "4. Right...   [Default]", "5. Top...     [Default]", "6. Bottom...  [Default]", "7. Inside...", "8. Outside...", "9. Line Color", "(■) Use Current Color", "( ) Choose Color...", "F. Fill...    [None]", " Close "]);
        }
        shows("63", &["Line Styles", "[None]", "[Default]", "Double Line", "Extra Thick Line", "Thick Thin Line"]);
        shows("6f", &["Fill Style and Color", "1. Fill Style...           [None]", "2. Foreground Color...", "3. Background Color...", "Graphics Mode", " OK "]);
        shows("6f1", &["═ Fill Styles ═", "List Styles From:  (■) Document  ( ) Personal Library  ( ) Shared Library", "│  [None]", "│ •10% Shaded Fill", "1.→Select", "2. Create...", "N. Name Search", "• Denotes library style", " Close "]);
        shows("i", &["═ Insert ═", "1. (•) Columns", "2. ( ) Rows", "3. How Many?   1   ▲▼", "4. (•) Before Cursor Position", "5. ( ) After Cursor Position", " OK ", " Cancel "]);
        shows("d", &["═ Delete ═", "1. (■) Columns", "2. ( ) Rows", "3. ( ) Cell Contents", "4. How Many?   1    ▲▼", " OK ", " Cancel "]);
        shows("m", &["═ Move ═", "1. ( ) Block", "2. ( ) Row", "3. ( ) Column", "4. (■) Cell", " Move ", " Copy ", " Retrieve ", " Cancel "]);
        shows("mp", &["Copy Cell", "1. (■) To Cell", "2. ( ) Down", "3. ( ) Right", "4. How Many?"]);
        shows("n", &["Names", "1. Cell", "2. Column", "3. Row", "4. Table", "B. Block", "L. List"]);
        // the keys of 5.1 that 6.2 has not: nothing
        for k in ["h", "p", "9"] {
            let mut wp = edit(true, 3, 0, 0);
            let before = screen(&wp);
            keys(&mut wp, k);
            assert_eq!(screen(&wp), before, "{k}");
        }
        // with Block on, Delete and Move have the block
        let mut wp = edit(true, 3, 0, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Del);
        assert!(screen(&wp).contains("3. (■) Block") && screen(&wp).contains("4. How Many?   1"), "{}", screen(&wp));
        // (Esc: the block is still on)
        f(&mut wp, Func::Esc);
        f(&mut wp, Func::Move);
        assert!(screen(&wp).contains("1. (■) Block"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    /// The table's frame under a box: single lines, no titles (6.2).
    #[test]
    fn the_frame_of_table_edit_under_a_box() {
        let mut wp = edit(true, 3, 0, 0);
        assert!(screen(&wp).contains("═ Table Edit ═") && screen(&wp).contains("Table_A.A1"));
        keys(&mut wp, "d");
        let s = screen(&wp);
        assert!(!s.contains("Table Edit") && s.lines().nth(21).unwrap().starts_with('┌'), "{s}");
        crate::dlg::set(false);
    }

    #[test]
    fn the_numbers_of_6_2_do_what_they_name() {
        let opt = |wp: &Wp| opt_at(&wp.ed_ref().doc.els, 0);
        let cell = |wp: &Wp, r: usize, c: usize| crate::math::cell_opt(&wp.ed_ref().doc.els, &table(wp), r, c);
        // 1 Cell: justification, vertical alignment, lock, ignore
        let mut wp = edit(true, 3, 1, 1);
        keys(&mut wp, "142");
        assert_eq!(codes(&wp).matches("[Just:Center]").count(), 1, "{}", codes(&wp));
        assert!(screen(&wp).contains("Cell Format") && screen(&wp).contains("(■) Center"), "the box stays for the next setting");
        keys(&mut wp, "52");
        keys(&mut wp, "8");
        keys(&mut wp, "9");
        assert_eq!(cell(&wp, 1, 1), CellOpt { lock: true, ignore: true, valign: VAlign::Bottom });
        assert!(screen(&wp).contains("8. [X] Lock") && screen(&wp).contains("(■) Bottom"), "{}", screen(&wp));
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("Number Type: Cell"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        assert!(!screen(&wp).contains("Cell Format") && screen(&wp).contains("1 Cell  2 Column"), "F7 is OK: back to Table Edit");
        // the whole box is one undo step
        wp.ed().undo();
        assert_eq!((cell(&wp, 1, 1), codes(&wp).contains("[Just:Center]")), (CellOpt::default(), false));
        // Cancel takes back what the box did
        keys(&mut wp, "1118");
        assert!(codes(&wp).contains("[Cell Attr"), "{}", codes(&wp));
        f(&mut wp, Func::Esc);
        assert!(!codes(&wp).contains("[Cell Attr") && !cell(&wp, 1, 1).lock && !screen(&wp).contains("Cell Format"), "{}", codes(&wp));
        // with Block on: all its cells
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "c8");
        f(&mut wp, Func::Exit);
        assert!(cell(&wp, 1, 2).lock && cell(&wp, 1, 1).lock && !cell(&wp, 0, 2).lock);
        // 2 Column: justification of the column, its width (typed), fixed
        keys(&mut wp, "243");
        assert_eq!(codes(&wp).matches("[Just:Right]").count(), 3, "{}", codes(&wp));
        keys(&mut wp, "83");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "9");
        f(&mut wp, Func::Exit);
        assert_eq!(table(&wp).cols[2], 3600);
        assert!(tblx::Info::of(&wp.ed_ref().doc.els, &table(&wp)).col(2).fixed);
        // 3 Row: margins of the row, header rows
        keys(&mut wp, "31.05");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "2.1");
        f(&mut wp, Func::Enter);
        // (7 Header Row: this row, and so the one above it)
        keys(&mut wp, "7");
        f(&mut wp, Func::Exit);
        let row = tblx::Info::of(&wp.ed_ref().doc.els, &table(&wp)).row(1);
        assert_eq!((row.mar, opt(&wp).pad[2], opt(&wp).pad[3], opt(&wp).header_rows), (Some([60, 120]), crate::doc::PAD_51[2], crate::doc::PAD_51[3], 2));
        // 4 Table: position (a list), column margins, auto row insert, justification, number type
        keys(&mut wp, "4p");
        assert!(screen(&wp).contains("Position") && screen(&wp).contains("Center"), "{}", screen(&wp));
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("[Center  ↕]"), "{}", screen(&wp));
        // (6.2: Tab from Left types in Right)
        keys(&mut wp, "7.2");
        f(&mut wp, Func::Tab);
        keys(&mut wp, ".3");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "r");
        keys(&mut wp, "41");
        f(&mut wp, Func::Exit);
        assert_eq!((opt(&wp).pos, opt(&wp).pad[0], opt(&wp).pad[1], opt(&wp).no_auto_row), (TblPos::Center, 240, 360, true));
        assert_eq!(codes(&wp).matches("[Just:Right]").count(), 0, "{}", codes(&wp));
        keys(&mut wp, "46");
        assert!(screen(&wp).contains("Number Type: Table"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        // 6 Lines/Fill: a line (a list of styles), the fill, the colour
        keys(&mut wp, "63");
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("3. Left...    Dashed Line"), "{}", screen(&wp));
        // (F: the box Fill Style and Color; 1 the box Fill Styles, the
        // fourth fill, Enter Select, Enter OK)
        keys(&mut wp, "f1");
        for _ in 0..3 {
            f(&mut wp, Func::Down);
        }
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("F. Fill...    30% Shaded Fill"), "{}", screen(&wp));
        // (9 Line Color, 2 Choose Color: the box Color Selection, Red)
        keys(&mut wp, "92");
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("(■) Choose Color..."), "{}", screen(&wp));
        assert!(screen(&wp).contains("3. Left...    Dashed Line"), "a colour keeps the style: {}", screen(&wp));
        f(&mut wp, Func::Exit);
        let t = table(&wp);
        let (r, c) = t.locate(wp.ed_ref().cursor).unwrap();
        let fmt = t.fmt_of(&wp.ed_ref().doc.els, r, c).unwrap().1;
        assert!(fmt.lines[0] == Some(LineStyle::Dashed), "{fmt:?}");
        // Ins and Del: Rows, How Many
        keys(&mut wp, "i232");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).rows.len(), 5);
        f(&mut wp, Func::Typeover);
        keys(&mut wp, "1");
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).cols.len(), 4);
        keys(&mut wp, "d243");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        assert_eq!(table(&wp).rows.len(), 2);
        f(&mut wp, Func::Del);
        f(&mut wp, Func::Exit);
        assert_eq!((table(&wp).rows.len(), table(&wp).cols.len()), (2, 3));
        // 3 Cell Contents: the text goes, the cell stays
        f(&mut wp, Func::Exit);
        keys(&mut wp, "Maria");
        wp.input(Input::Func(Func::Other(crate::keys::K62_TABLE_EDIT)));
        assert!(codes(&wp).contains("Maria") && screen(&wp).contains("1 Cell  2 Column"));
        keys(&mut wp, "d3");
        f(&mut wp, Func::Exit);
        assert!(!codes(&wp).contains("Maria") && table(&wp).cols.len() == 3);
        // 7 Join, 8 Split (and their letters)
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "7y");
        assert!(codes(&wp).contains("[Join:2x1]"));
        // (Split Cell: Columns, 2; Enter is OK)
        keys(&mut wp, "s");
        f(&mut wp, Func::Enter);
        assert!(!codes(&wp).contains("[Join:"));
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        keys(&mut wp, "jy8");
        f(&mut wp, Func::Enter);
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
        let formula = |wp: &Wp, r: usize, c: usize| crate::math::cell_formula(&wp.ed_ref().doc.els, &table(wp), r, c);
        // 5 Formula: typing at once; Enter ends it, OK (Enter again) sets it
        let mut wp = edit(true, 3, 0, 0);
        keys(&mut wp, "5");
        keys(&mut wp, "2*21");
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("Table Formula") && formula(&wp, 0, 0).is_none());
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp, 0, 0), 42.0);
        // the formula there is marked: typing takes its place; Cancel keeps the cell as it was
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("2*21"));
        keys(&mut wp, "7");
        assert!(screen(&wp).contains("Formula:│ 7 ") && !screen(&wp).contains("2*21"), "{}", screen(&wp));
        f(&mut wp, Func::Esc);
        assert_eq!(formula(&wp, 0, 0).as_deref(), Some("2*21"));
        // a formula that is not one: an error, the box stays
        keys(&mut wp, "5");
        keys(&mut wp, "2*(");
        // (F7 ends the typing, F7 again is OK)
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("Table Formula") && wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR")));
        f(&mut wp, Func::Esc);
        // 2: formula recognition
        let was = wp.settings.formula_recognition;
        keys(&mut wp, "f");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "2");
        f(&mut wp, Func::Exit);
        assert_eq!(wp.settings.formula_recognition, !was);
        // Copy Formula is Move, 4 Cell, Copy: Copy Cell Down 2
        keys(&mut wp, "m4p24");
        keys(&mut wp, "2");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        assert_eq!((text(&wp, 1, 0), text(&wp, 2, 0)), (42.0, 42.0));
        // F5: the functions; the one chosen goes into the formula
        keys(&mut wp, "5");
        f(&mut wp, Func::List);
        assert!(screen(&wp).contains("Functions") && screen(&wp).contains("ABS(number)"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("Table Formula") && screen(&wp).contains("ABS(2*21"), "{}", screen(&wp));
        f(&mut wp, Func::Esc);
        // F4: Point Mode puts the cell pointed at into the formula
        go(&mut wp, 0, 1);
        keys(&mut wp, "5");
        keys(&mut wp, "A1+");
        f(&mut wp, Func::Indent);
        f(&mut wp, Func::Left);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("A1+A2"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        assert_eq!(text(&wp, 0, 1), 84.0);
        // + in the last cell of the column: the subtotal of what stands above
        go(&mut wp, 2, 0);
        keys(&mut wp, "5+");
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
        assert_eq!(text(&wp, 2, 0), 84.0);
        // AutoFill needs a block, and fills it
        keys(&mut wp, "u");
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("AutoFill")), "{:?}", wp.message);
        // Names: 1 Cell
        keys(&mut wp, "n1total");
        f(&mut wp, Func::Enter);
        assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::TblName { name, .. }) if name == "total")));
        // F6: the names, into the formula
        keys(&mut wp, "5");
        f(&mut wp, Func::Bold);
        assert!(screen(&wp).contains("total"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        // (the cursor stands before the formula of the cell, as in 6.2)
        assert!(screen(&wp).contains("total+"), "{}", screen(&wp));
        f(&mut wp, Func::Esc);
        // Calc leaves Table Edit where it is
        keys(&mut wp, "a");
        assert!(screen(&wp).contains("1 Cell  2 Column"));
        crate::dlg::set(false);
    }

    #[test]
    fn the_mouse_chooses_the_commands_of_6_2() {
        for (label, want) in [("Names", "1. Cell"), ("4 Table", "Table Format"), ("Move/Copy", " Retrieve "), ("Ins", "1. (•) Columns"), ("6 Lines/Fill", "Table Lines"), ("1 Cell", "Cell Format")] {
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
        assert!(screen(&wp).lines().nth(20).unwrap().contains("Table_A.A14 Doc"));
        crate::dlg::set(false);
    }
}
