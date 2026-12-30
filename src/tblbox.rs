//! The boxes of tables in the 6.2 interface, drawn as 6.2 draws them:
//! Create Table, Cell Format, Column Format, Table Format, Delete, Move
//! (with Copy Cell), Table Lines and Table Formula.  The 5.1 interface
//! keeps its menus (tables.rs).
//!
//! What a box changes is in the document at once (the table behind the
//! box shows it); OK keeps it as one step for Undo, Cancel takes it back.
//! The numbers of a box are shown while no field is being typed in; the
//! number of a group (Appearance, Justification…) numbers its entries,
//! and the number of an entry then sets it.  Tab, Shift-Tab and the
//! arrows move the focus; Enter or Space acts on it; F7 is OK, Esc and
//! F1 Cancel; the mouse clicks the items and buttons.

use super::tblx::{self, APPEARANCE, Info, SIZES};
use super::*;
use crate::dlg;
use crate::linefill::{Fill, Pen, Rgb3};
use crate::ui::HitAction;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn check(on: bool) -> &'static str {
    if on { "[X]" } else { "[ ]" }
}

fn radio(on: bool) -> &'static str {
    if on { "(■)" } else { "( )" }
}

/// Where a box of `w` × `h` stands: centred, but never with its shadow
/// off the screen.
fn place(g: &Grid, w: usize, h: usize) -> (usize, usize) {
    let (x, y) = dlg::place(g, w, h);
    // (6.2 centres a box as high as the screen but one in the whole
    // screen: Column and Table Format cover the line of the letters)
    let y = if h + 1 >= g.rows { g.rows.saturating_sub(h) / 2 } else { y };
    (x.min(g.cols.saturating_sub(w + 2)), y)
}

/// The document as a box found it: Cancel goes back to it (with Undo,
/// Redo and the mark of a changed document as they were), OK makes what
/// changed exactly one step for Undo.
pub(crate) struct Txn {
    els: Vec<El>,
    cursor: usize,
    log: crate::editor::UndoLog,
    modified: bool,
    /// the document (`wp.cur`) and how many sub-editors were open: the
    /// text, cursor and Undo kept here belong to that document only
    doc: usize,
    subs: usize,
}

fn sub_editors(wp: &Wp) -> usize {
    wp.screens.iter().filter(|s| s.kind() == crate::ui::ScreenKind::SubEdit).count()
}

impl Txn {
    pub(crate) fn new(wp: &Wp) -> Txn {
        let e = wp.ed_ref();
        Txn { els: e.doc.els.clone(), cursor: e.cursor, log: e.undo_save(), modified: e.modified, doc: wp.cur, subs: sub_editors(wp) }
    }

    /// Still the document the box started on (no other document switched
    /// to, no sub-editor opened or closed since)?  Else OK and Cancel leave
    /// the text alone: what is kept here is another document's.
    fn same(&self, wp: &Wp) -> bool {
        wp.cur == self.doc && sub_editors(wp) == self.subs
    }

    /// Back to where the box started.
    fn back(&self, wp: &mut Wp) {
        let e = wp.ed();
        e.undo_restore(self.log.clone());
        if e.doc.els != self.els {
            e.doc.els = self.els.clone();
        }
        e.cursor = self.cursor.min(e.doc.els.len());
        e.modified = self.modified;
        e.relayout();
    }

    pub(crate) fn cancel(&self, wp: &mut Wp) {
        if !self.same(wp) {
            return;
        }
        let changed = wp.ed_ref().doc.els != self.els;
        self.back(wp);
        if changed {
            wp.after_edit();
        }
        // (after_edit marks the document changed: it is as it was)
        wp.ed().modified = self.modified;
    }

    pub(crate) fn commit(&self, wp: &mut Wp) {
        if !self.same(wp) {
            return;
        }
        let (now, cur) = (wp.ed_ref().doc.els.clone(), wp.ed_ref().cursor);
        self.back(wp);
        if now == self.els {
            wp.ed().cursor = cur.min(wp.ed_ref().doc.els.len());
            return;
        }
        let e = wp.ed();
        e.snapshot();
        e.doc.els = now;
        e.cursor = cur.min(e.doc.els.len());
        e.modified = true;
        e.relayout();
        wp.after_edit();
    }
}

/// A number field being typed in: the first key takes the place of what
/// stood there (6.2 shows it selected).
#[derive(Default)]
struct Field {
    text: String,
    fresh: bool,
    /// what stood there before
    was: String,
}

impl Field {
    fn start(cur: String) -> Field {
        Field { text: cur.clone(), fresh: true, was: cur }
    }
    /// A key for the field: taken (true) or not.
    fn key(&mut self, i: &Input, max: usize) -> bool {
        match i {
            Input::Char(c) if !c.is_control() && !matches!(c, '▲' | '▼') => {
                if self.fresh {
                    self.text.clear();
                    self.fresh = false;
                }
                if self.text.chars().count() < max {
                    self.text.push(*c);
                }
                true
            }
            Input::Func(Func::Backspace) => {
                if self.fresh {
                    self.text.clear();
                    self.fresh = false;
                }
                self.text.pop();
                true
            }
            _ => false,
        }
    }
    /// Was anything typed?  A field only tabbed through is not (6.2,
    /// measured: Tab through Width of Table Format leaves the widths as
    /// they were, though it shows them rounded).
    fn edited(&self) -> bool {
        !self.fresh
    }
    /// The value typed (what stood there when nothing was).
    fn value(&self) -> &str {
        if self.text.trim().is_empty() { &self.was } else { &self.text }
    }
    /// Draw the field at (x, y) between the two lines 6.2 puts around a
    /// field being typed in, `w` wide; returns where the cursor stands.
    fn draw_in(&self, g: &mut Grid, x: usize, y: usize, w: usize) -> (usize, usize) {
        g.put(x.saturating_sub(1), y, '│', dlg::BOX);
        g.fill_row(y, x, x + w, ' ', VALUE);
        g.put(x + w, y, '│', dlg::BOX);
        self.draw(g, x, y)
    }
    /// Draw the field at (x, y); returns where the cursor stands.
    fn draw(&self, g: &mut Grid, x: usize, y: usize) -> (usize, usize) {
        let e = g.text(x, y, &self.text, if self.fresh { dlg::SEL } else { VALUE });
        (if self.fresh { x } else { e }, y)
    }
}

/// The colour of a value in a box (`0.083"`, `Black`, `[None]`): 6.2
/// shows values in the colour of the numbers and letters (red on grey in
/// the standard colours), as the graphics box of this program does too.
pub(crate) const VALUE: crate::grid::Style = dlg::MN;

/// A check box `[X]` at (x, y): its mark in the colour of a value, as
/// 6.2 draws it.  Returns the column behind it.
fn check_box(g: &mut Grid, x: usize, y: usize, on: bool, dim: bool) -> usize {
    if dim {
        return g.text(x, y, check(on), dlg::dim());
    }
    g.text(x, y, "[", dlg::BOX);
    g.text(x + 1, y, if on { "X" } else { " " }, VALUE);
    g.text(x + 2, y, "]", dlg::BOX)
}

/// A check box with its label, `[X] Label`; with the focus the two in
/// reverse, as 6.2 marks them.  Returns the column behind the label.
fn check_item(g: &mut Grid, x: usize, y: usize, on: bool, label: &str, focused: bool, dim: bool) -> usize {
    if dim {
        let c = g.text(x, y, &format!("{} ", check(on)), dlg::dim());
        return g.text_mn(c, y, label, dlg::dim(), dlg::dim());
    }
    if focused {
        return dlg::label(g, x, y, &format!("{} {label}", check(on)), true);
    }
    check_box(g, x, y, on, false);
    g.text(x + 3, y, " ", dlg::BOX);
    dlg::label(g, x + 4, y, label, false)
}

/// A value at (x, y), dim when its item is.
fn value(g: &mut Grid, x: usize, y: usize, v: &str, dim: bool) -> usize {
    g.text(x, y, v, if dim { dlg::dim() } else { VALUE })
}

/// The two buttons OK and Cancel at the right of the line `by` of a box
/// at `x` of width `w`, as 6.2 sets them; OK is the one Enter chooses
/// unless the focus is on Cancel.
fn ok_cancel(wp: &Wp, g: &mut Grid, x: usize, w: usize, by: usize, on_cancel: bool) -> (usize, usize) {
    let ok = dlg::ok_cancel(wp, g, x, w, by, !on_cancel, on_cancel, Input::Func(Func::Exit));
    (ok + 3, x + w - 10)
}

// ------------------------------------------------------------ Create Table

/// Create Table: Columns, Rows, Edit Table.  It opens typing the number
/// of columns; Enter goes on to the rows, and from there to OK.
struct CreateBox {
    vals: [String; 2],
    field: Option<(usize, Field)>,
    edit: bool,
    /// 0 Columns, 1 Rows, 2 Edit Table, 3 OK, 4 Cancel
    focus: dlg::Focus,
}

const CT_OK: usize = 3;
const CT_MAX: [usize; 2] = [32, 32765];

pub(crate) fn create_box() -> Box<dyn Screen> {
    Box::new(CreateBox { vals: ["3".into(), "1".into()], field: Some((0, Field::start("3".into()))), edit: true, focus: dlg::Focus::new(0) })
}

impl CreateBox {
    fn stop(&mut self) {
        if let Some((k, f)) = self.field.take().filter(|f| f.1.edited()) {
            let n = f.value().trim().parse::<usize>().unwrap_or(1);
            self.vals[k] = n.clamp(1, CT_MAX[k]).to_string();
        }
    }
    fn start(&mut self, k: usize) {
        self.stop();
        self.focus.at = k;
        self.field = Some((k, Field::start(self.vals[k].clone())));
    }
    /// Tab, Shift-Tab, the arrows: the focus moves on; Tab and Shift-Tab
    /// into Columns or Rows start typing there (as in 6.2: a number typed
    /// then is the number of columns or rows, not a choice of the box).
    fn step(&mut self, i: &Input) -> bool {
        if !self.focus.key(i, 5) {
            return false;
        }
        if dlg::is_tab(i) && self.focus.at < 2 {
            self.start(self.focus.at);
        }
        true
    }
    /// The arrows of a number: one more or one less.
    fn spin(&mut self, k: usize, up: bool) {
        self.stop();
        let n = self.vals[k].parse::<usize>().unwrap_or(1);
        let n = if up { n + 1 } else { n.saturating_sub(1) };
        self.vals[k] = n.clamp(1, CT_MAX[k]).to_string();
    }
    fn ok(&mut self, wp: &mut Wp) -> Outcome {
        self.stop();
        let n = |k: usize| self.vals[k].parse::<usize>().unwrap_or(1).clamp(1, CT_MAX[k]);
        create_table(wp, n(0), n(1));
        if self.edit { Outcome::Replace(Box::new(TableEdit::default())) } else { Outcome::Close }
    }
    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        match k {
            0 | 1 => self.start(k),
            2 => {
                self.stop();
                (self.edit, self.focus.at) = (!self.edit, 2);
            }
            CT_OK => return self.ok(wp),
            10..=13 => self.spin((k - 10) / 2, k % 2 == 0),
            _ => return Outcome::Close,
        }
        Outcome::Keep
    }
}

impl Screen for CreateBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Exit) => return self.ok(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        if let Some((k, f)) = &mut self.field {
            let k = *k;
            if matches!(i, Input::Char(c) if c.is_ascii_digit()) || matches!(i, Input::Func(Func::Backspace)) {
                f.key(i, 5);
                return Outcome::Keep;
            }
            if *i == Input::Func(Func::Enter) {
                // (Enter: from the columns to the rows, from there to OK)
                if k == 0 {
                    self.start(1);
                } else {
                    self.stop();
                    self.focus.at = CT_OK;
                }
                return Outcome::Keep;
            }
            // (6.2: Up and Down leave the field as Shift-Tab and Tab do;
            // Left and Right stay in it)
            if dlg::focus_step(i).is_some() && !matches!(i, Input::Func(Func::Left | Func::Right)) {
                self.stop();
                self.focus.at = k;
                self.step(i);
            }
            return Outcome::Keep;
        }
        if self.step(i) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let k = self.focus.at;
                self.press(wp, k)
            }
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'c' => self.press(wp, 0),
                '2' | 'r' => self.press(wp, 1),
                '3' | 'e' => self.press(wp, 2),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (27, 9);
        let (x, y) = place(g, w, h);
        dlg::frame(g, x, y, w, h, "Create Table");
        let nums = self.field.is_none();
        let mut cur = None;
        for (k, (key, label)) in [('1', "~Columns:"), ('2', "~Rows:")].into_iter().enumerate() {
            let row = y + 2 + k;
            if nums {
                g.text(x + 2, row, &format!("{key}."), dlg::MN);
            }
            let typing = matches!(&self.field, Some((f, _)) if *f == k);
            // (6.2: the label of the field being typed in, in the colour of a value)
            let e = if typing { g.text_mn(x + 5, row, label, VALUE, VALUE) } else { dlg::label(g, x + 5, row, label, nums && self.focus.is(k)) };
            wp.hit(row, x + 2, e, HitAction::Select(k));
            match &self.field {
                Some((f, field)) if *f == k => cur = Some(field.draw(g, x + 16, row)),
                _ => {
                    value(g, x + 16, row, &self.vals[k], false);
                }
            }
            g.text(x + 23, row, "▲▼", VALUE);
            wp.hit(row, x + 23, x + 24, HitAction::Select(10 + 2 * k));
            wp.hit(row, x + 24, x + 25, HitAction::Select(11 + 2 * k));
            if nums && self.focus.is(k) {
                cur = Some((x + 5, row));
            }
        }
        if nums {
            g.text(x + 2, y + 5, "3.", dlg::MN);
        }
        let e = check_item(g, x + 5, y + 5, self.edit, "~Edit Table", nums && self.focus.is(2), false);
        wp.hit(y + 5, x + 2, e, HitAction::Select(2));
        if nums && self.focus.is(2) {
            cur = Some((x + 9, y + 5));
        }
        let (ok, cancel) = ok_cancel(wp, g, x, w, y + h - 2, self.focus.is(CT_OK + 1));
        g.cursor = cur.or(Some(if self.focus.is(CT_OK + 1) { (cancel, y + h - 2) } else { (ok, y + h - 2) }));
    }
}

// ------------------------------------------- Cell, Column and Table Format

/// A place of the format boxes that takes the focus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum P {
    /// an attribute: 0..9 the appearance, 9..16 the sizes
    Attr(usize),
    Normal,
    Num,
    Just(usize),
    VAl(usize),
    Digits,
    Dist,
    Use(usize),
    Lock,
    Ignore,
    MarL,
    MarR,
    Width,
    Fixed,
    Pos,
    PosDist,
    AutoRow,
    Fit,
    /// (Table Format: Join with Next Table, Split Table Here — 6.2 has
    /// them under Alt-F7, Tables, which here opens Table Edit in a table)
    Join,
    Split,
    Ok,
    Cancel,
    /// a group as a whole (Appearance, Justification…): where Tab stops
    /// in 6.2; Enter or Space then numbers its entries
    G(Grp),
}

/// A group whose entries a number numbers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Grp {
    App,
    Size,
    Just,
    VAl,
    Dec,
    Use,
}

const APP_LABELS: [&str; 9] = ["~Bold", "~Underline", "~Dbl Underline", "~Italic", "~Outline", "Sh~adow", "Small ~Caps", "~Redline", "~Strikeout"];
const SIZE_LABELS: [&str; 7] = ["Su~perscript", "Su~bscript", "~Fine", "~Small", "~Large", "~Very Large", "~Extra Large"];
const JUST_LABELS: [&str; 6] = ["~Left", "~Center", "~Right", "~Full", "Full, ~All Lines", "~Decimal Align"];
const JUSTS: [Justify; 5] = [Justify::Left, Justify::Center, Justify::Right, Justify::Full, Justify::FullAll];
const VAL_LABELS: [&str; 3] = ["~Top", "~Bottom", "~Center"];
const VALS: [VAlign; 3] = [VAlign::Top, VAlign::Bottom, VAlign::Center];
const USE_LABELS: [&str; 3] = ["~Attributes", "~Justification", "~Number Type"];
const POS_NAMES: [&str; 5] = ["Left", "Right", "Center", "Full", "Set"];

impl Grp {
    fn entries(self) -> Vec<P> {
        match self {
            Grp::App => (0..9).map(P::Attr).collect(),
            Grp::Size => (9..16).map(P::Attr).collect(),
            Grp::Just => (0..6).map(P::Just).collect(),
            Grp::VAl => (0..3).map(P::VAl).collect(),
            Grp::Dec => vec![P::Digits, P::Dist],
            Grp::Use => (0..3).map(P::Use).collect(),
        }
    }
}

/// The field a format box is typing in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fld {
    Digits,
    Dist,
    MarL,
    MarR,
    Width,
    PosDist,
}

/// The narrowest a column gets when Table Format gives every column a
/// width the text width has no room for (6.2: 0.08").
const MIN_COL: i32 = 96;

/// What the format boxes show of the table at the cursor.
struct Now {
    info: Info,
    t: Table,
    r: usize,
    c: usize,
    opt: TblOpt,
}

fn now(wp: &Wp) -> Option<Now> {
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor)?;
    let (r, c) = t.locate(e.cursor)?;
    Some(Now { info: Info::of(&e.doc.els, &t), opt: opt_at(&e.doc.els, t.def), t, r, c })
}

/// The justification of cell (r, c) (5: decimal aligned).
fn just_of(wp: &Wp, n: &Now, r: usize, c: usize) -> usize {
    if n.info.dec(r, c).is_some() {
        return 5;
    }
    let e = wp.ed_ref();
    let (a, b) = n.t.cell_range(&e.doc.els, r, c);
    let j = e.format_state_at(a + table_move::lead(&e.doc.els[a..b])).just;
    JUSTS.iter().position(|x| *x == j).unwrap_or(0)
}

/// The justification of the column of cell (r, c): the one set for it,
/// else the justification in force at the table (what a cell without a
/// code of its own has).
fn col_just(wp: &Wp, n: &Now, c: usize) -> usize {
    let x = n.info.col(c);
    if x.dec {
        return 5;
    }
    let j = x.just.unwrap_or_else(|| wp.ed_ref().format_state_at(n.t.def).just);
    JUSTS.iter().position(|y| *y == j).unwrap_or(0)
}

pub(crate) struct FormatBox {
    /// 0 Cell Format, 1 Column Format, 2 Table Format
    scope: usize,
    from: Option<(usize, usize)>,
    /// (taken when the box gets its first key)
    txn: Option<Txn>,
    /// where the focus was before a number: it goes back there once the
    /// number has done its work (so that Enter is still OK)
    back: P,
    group: Option<Grp>,
    field: Option<(Fld, Field)>,
    /// the place with the focus
    focus: P,
}

/// Cell Format (0), Column Format (1) or Table Format (2) of 6.2.  With
/// Block on, the cells or columns of the block.
pub(crate) fn format_box(scope: usize, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    Box::new(FormatBox { scope, from, txn: None, back: P::Ok, group: None, field: None, focus: P::Ok })
}

impl FormatBox {
    fn places(&self) -> Vec<P> {
        let mut v: Vec<P> = (0..16).map(P::Attr).collect();
        v.extend([P::Normal, P::Num]);
        v.extend((0..6).map(P::Just));
        if self.scope == 0 {
            v.extend((0..3).map(P::VAl));
            v.extend((0..3).map(P::Use));
            v.extend([P::Lock, P::Ignore]);
        } else {
            v.extend([P::Digits, P::Dist]);
            // (the margins of one column: neither this program's tables
            // nor a 5.1 file have them, so Column Format shows them dim;
            // Table Format sets those of the whole table)
            if self.scope == 2 {
                v.extend([P::MarL, P::MarR]);
            }
            v.extend([P::Width, P::Fixed]);
            if self.scope == 2 {
                v.extend([P::Pos, P::PosDist, P::AutoRow, P::Join, P::Split]);
            } else {
                v.push(P::Fit);
            }
        }
        v.extend([P::Ok, P::Cancel]);
        v
    }

    /// Where Tab stops, in 6.2's order: the groups as a whole and the
    /// single items, a field only while it is available.  (6.2's Table
    /// Format goes from Appearance to Auto Row Insert and back to Size.)
    fn tab_places(&self, wp: &Wp) -> Vec<P> {
        let mut v = vec![P::G(Grp::App)];
        if self.scope == 2 {
            v.push(P::AutoRow);
        }
        v.extend([P::G(Grp::Size), P::Normal, P::G(Grp::Just)]);
        if self.scope == 0 {
            v.extend([P::G(Grp::VAl), P::Num, P::G(Grp::Use), P::Lock, P::Ignore]);
        } else {
            v.extend([P::G(Grp::Dec), P::Num]);
            if self.scope == 2 {
                v.extend([P::MarL, P::MarR]);
            }
            v.extend([P::Width, P::Fixed]);
            if self.scope == 2 {
                v.push(P::Pos);
                if now(wp).is_some_and(|n| matches!(n.opt.pos, TblPos::Set(_))) {
                    v.push(P::PosDist);
                }
                v.extend([P::Join, P::Split]);
            } else {
                v.push(P::Fit);
            }
        }
        v.extend([P::Ok, P::Cancel]);
        v
    }

    /// The field a place types in, if it is one.
    fn field_of(p: P) -> Option<Fld> {
        match p {
            P::MarL => Some(Fld::MarL),
            P::MarR => Some(Fld::MarR),
            P::Width => Some(Fld::Width),
            P::PosDist => Some(Fld::PosDist),
            _ => None,
        }
    }

    /// Tab, Shift-Tab or an arrow at the top level: the focus to the next
    /// place; Tab and Shift-Tab into a field start typing in it.
    fn step(&mut self, wp: &Wp, i: &Input) -> bool {
        let Some(fwd) = dlg::focus_step(i) else { return false };
        let places = self.tab_places(wp);
        // (from an entry of a group: from the group)
        let at = places.iter().position(|p| *p == self.focus).or_else(|| places.iter().position(|p| matches!(p, P::G(g) if g.entries().contains(&self.focus)))).unwrap_or(places.len() - 2);
        self.focus = places[dlg::step(at, places.len(), fwd)];
        if dlg::is_tab(i) {
            if let Some(f) = Self::field_of(self.focus) {
                let p = self.focus;
                self.back = P::Ok;
                self.start(wp, f, p);
            }
        }
        true
    }

    fn size(&self) -> (usize, usize) {
        if self.scope == 0 { (75, 22) } else { (78, 24) }
    }

    /// A group of the top level, or what its number does at once.
    fn top_key(&self, c: char) -> Option<Result<Grp, P>> {
        let cell = self.scope == 0;
        Some(match c {
            '1' | 'a' => Ok(Grp::App),
            '2' | 's' => Ok(Grp::Size),
            '3' | 'n' => Err(P::Normal),
            '4' | 'j' => Ok(Grp::Just),
            '5' | 'v' if cell => Ok(Grp::VAl),
            '5' | 'd' if !cell => Ok(Grp::Dec),
            '6' | 't' => Err(P::Num),
            '7' | 'u' if cell => Ok(Grp::Use),
            '7' | 'c' if self.scope == 2 => Err(P::MarL),
            '8' | 'l' if cell => Err(P::Lock),
            '8' | 'w' if !cell => Err(P::Width),
            '9' | 'i' if cell => Err(P::Ignore),
            '9' | 'f' if !cell => Err(P::Fixed),
            'p' if self.scope == 2 => Err(P::Pos),
            'r' if self.scope == 2 => Err(P::AutoRow),
            'z' if self.scope == 1 => Err(P::Fit),
            'o' if self.scope == 2 => Err(P::Join),
            'h' if self.scope == 2 => Err(P::Split),
            _ => return None,
        })
    }

    /// The attributes the box shows.
    fn attrs(&self, n: &Now) -> u32 {
        match self.scope {
            0 => n.info.attrs(n.r, n.c),
            1 => n.info.col(n.c).attrs,
            _ => tblx::table_attrs_of(&n.info),
        }
    }

    /// The attributes of the cells, the column or the table: `f` gives the new set.
    fn set_attrs(&self, wp: &mut Wp, f: impl Fn(u32) -> u32) {
        match self.scope {
            // (6.2: a cell that used its column's attributes starts from them)
            0 => tblx::cell_attrs(wp, self.from, |b| Some(f(b))),
            1 => tblx::col_attrs(wp, self.from, f),
            _ => tblx::table_cols(wp, |x| x.attrs = f(x.attrs)),
        }
    }

    fn cols(&self, wp: &mut Wp, f: impl Fn(&mut tblx::ColX)) {
        if self.scope == 2 { tblx::table_cols(wp, f) } else { tblx::change_cols(wp, self.from, f) }
    }

    fn num_scope(&self) -> NumScope {
        [NumScope::Cell, NumScope::Column, NumScope::Table][self.scope.min(2)]
    }

    /// The value a field starts typing with.
    fn field_value(&self, wp: &Wp, f: Fld) -> String {
        let Some(n) = now(wp) else { return String::new() };
        let col = n.info.col(n.c);
        match f {
            Fld::Digits => match col.pos {
                tblx::DecPos::Digits(d) => d.to_string(),
                _ => "2".into(),
            },
            Fld::Dist => match col.pos {
                tblx::DecPos::Dist(d) => fmt_inches(d),
                _ => String::new(),
            },
            Fld::MarL => crate::doc::fmt_inches_fine(n.opt.pad[0]),
            Fld::MarR => crate::doc::fmt_inches_fine(n.opt.pad[1]),
            Fld::Width => n.t.cols.get(n.c).map(|w| fmt_inches(*w)).unwrap_or_default(),
            Fld::PosDist => fmt_inches(pos_dist(wp, &n)),
        }
    }

    fn start(&mut self, wp: &Wp, f: Fld, p: P) {
        self.group = None;
        self.focus = p;
        self.field = Some((f, Field::start(self.field_value(wp, f))));
    }

    /// The end of the typing: what was typed is set (`keep`).
    fn stop(&mut self, wp: &mut Wp, keep: bool) {
        let Some((f, field)) = self.field.take() else { return };
        if !keep || !field.edited() || field.text.trim().is_empty() {
            return;
        }
        let v = field.text.trim().to_string();
        match f {
            Fld::Digits => {
                if let Ok(d) = v.parse::<u8>() {
                    self.cols(wp, |x| x.pos = tblx::DecPos::Digits(d.min(15)));
                }
            }
            Fld::Dist => {
                if let Some(d) = parse_measure(&v) {
                    self.cols(wp, |x| x.pos = tblx::DecPos::Dist(d.clamp(0, 12000)));
                }
            }
            Fld::MarL | Fld::MarR => {
                if let Some(m) = parse_measure(&v) {
                    let k = usize::from(f == Fld::MarR);
                    change_opt(wp, |o| o.pad[k] = m.clamp(0, 1200));
                }
            }
            Fld::Width => {
                if let Some(w) = parse_measure(&v).filter(|w| *w > 0) {
                    if self.scope == 2 {
                        TableEdit::with_table(wp, |e, t, _, _| {
                            // (6.2, measured: the columns get the width one
                            // after the other while the text width has room;
                            // those that come after take what is left, 0.08"
                            // at least: the table stays between the margins)
                            let fs = e.format_state_at(t.def);
                            let room = (e.doc.init.page_width - fs.left - fs.right).max(t.cols.iter().sum::<i32>().min(w.saturating_mul(t.cols.len() as i32)));
                            let n = t.cols.len();
                            let mut left = room;
                            let cols: Vec<i32> = (0..n)
                                .map(|k| {
                                    let rest = (n - k - 1) as i32 * MIN_COL;
                                    let v = w.max(MIN_COL).min((left - rest).max(MIN_COL));
                                    left -= v;
                                    v
                                })
                                .collect();
                            if cols != t.cols {
                                set_cols(e, &t, cols);
                            }
                        });
                        wp.after_edit();
                    } else {
                        tblx::set_widths(wp, self.from, w);
                    }
                }
            }
            Fld::PosDist => {
                if let Some(d) = parse_measure(&v) {
                    change_opt(wp, |o| o.pos = TblPos::Set(d.max(0)));
                }
            }
        }
    }

    /// A place chosen by its number or letter: done, and the focus goes
    /// back where it was (unless a value is being typed there).
    fn pick(&mut self, wp: &mut Wp, p: P) -> Outcome {
        let o = self.press(wp, p);
        if self.field.is_none() {
            self.focus = self.back;
        }
        o
    }

    /// Act on a place: Enter or Space on it, its number, the mouse.
    fn press(&mut self, wp: &mut Wp, p: P) -> Outcome {
        self.group = None;
        self.focus = p;
        let Some(n) = now(wp) else { return Outcome::Close };
        match p {
            P::Attr(k) => {
                let a = if k < 9 { APPEARANCE[k] } else { SIZES[k - 9] };
                let on = self.attrs(&n) & a.bit() != 0;
                self.set_attrs(wp, |b| if on { b & !a.bit() } else { tblui::with_attr(b, a) });
            }
            P::Normal => self.set_attrs(wp, |_| 0),
            P::Num => return Outcome::Push(num_type_screen(self.num_scope(), self.from)),
            P::Just(k) => {
                if self.scope == 2 {
                    tblx::table_cols(wp, |x| x.dec = k == 5);
                    if k < 5 {
                        justify_cells(wp, 2, None, JUSTS[k]);
                    }
                } else {
                    tblui::pick_just(wp, self.scope, self.from, k);
                }
            }
            P::VAl(k) => change_cell_opt(wp, self.from, |o| o.valign = VALS[k]),
            P::Digits | P::Dist => {
                let digits = p == P::Digits;
                let pos = if digits {
                    match n.info.col(n.c).pos {
                        tblx::DecPos::Digits(d) => tblx::DecPos::Digits(d),
                        _ => tblx::DecPos::Digits(2),
                    }
                } else {
                    match n.info.col(n.c).pos {
                        tblx::DecPos::Dist(d) => tblx::DecPos::Dist(d),
                        _ => tblx::DecPos::Dist(600),
                    }
                };
                self.cols(wp, |x| x.pos = pos);
                self.start(wp, if digits { Fld::Digits } else { Fld::Dist }, p);
            }
            P::Use(k) => {
                let used = use_column(wp, &n, k);
                match (k, used) {
                    (0, true) => tblx::cell_attrs(wp, self.from, Some),
                    (0, false) => tblx::cell_attrs(wp, self.from, |_| None),
                    (1, false) => {
                        let j = col_just(wp, &n, n.c);
                        if n.info.col(n.c).dec {
                            tblx::cell_dec(wp, self.from, None);
                        } else {
                            tblui::pick_just(wp, 0, self.from, j.min(4));
                        }
                    }
                    // (the justification the cell has is its own already)
                    (1, true) => {}
                    (_, true) => change_num(wp, NumScope::Cell, self.from, Some),
                    _ => change_num(wp, NumScope::Cell, self.from, |_| None),
                }
            }
            P::Lock => {
                let on = crate::math::cell_opt(&wp.ed_ref().doc.els, &n.t, n.r, n.c).lock;
                change_cell_opt(wp, self.from, |o| o.lock = !on);
            }
            P::Ignore => {
                let on = crate::math::cell_opt(&wp.ed_ref().doc.els, &n.t, n.r, n.c).ignore;
                change_cell_opt(wp, self.from, |o| o.ignore = !on);
            }
            P::MarL => self.start(wp, Fld::MarL, p),
            P::MarR => self.start(wp, Fld::MarR, p),
            P::Width => self.start(wp, Fld::Width, p),
            P::Fixed => {
                let on = n.info.col(n.c).fixed;
                self.cols(wp, |x| x.fixed = !on);
            }
            P::Pos => {
                let cur = match n.opt.pos {
                    TblPos::Left => 0,
                    TblPos::Right => 1,
                    TblPos::Center => 2,
                    TblPos::Full => 3,
                    TblPos::Set(_) => 4,
                };
                let at = pos_dist(wp, &n);
                return Outcome::Push(crate::linefill_ui::list_screen(
                    "Position",
                    POS_NAMES.iter().map(|s| s.to_string()).collect(),
                    cur,
                    Rc::new(move |wp, k| {
                        let pos = [TblPos::Left, TblPos::Right, TblPos::Center, TblPos::Full, TblPos::Set(at)][k.min(4)];
                        change_opt(wp, |o| o.pos = pos);
                    }),
                ));
            }
            P::PosDist => {
                if matches!(n.opt.pos, TblPos::Set(_)) {
                    self.start(wp, Fld::PosDist, p);
                }
            }
            P::AutoRow => change_opt(wp, |o| o.no_auto_row = !o.no_auto_row),
            P::Fit => tblx::set_width(wp, tblx::fit_width),
            P::Join | P::Split => {
                if let Some(t) = &self.txn {
                    t.commit(wp);
                }
                tblops::join_or_split(wp, p == P::Split);
                return Outcome::Close;
            }
            P::Ok => {
                if let Some(t) = &self.txn {
                    t.commit(wp);
                }
                return Outcome::Close;
            }
            P::Cancel => {
                if let Some(t) = &self.txn {
                    t.cancel(wp);
                }
                return Outcome::Close;
            }
            // (a group: its entries numbered, the focus on the first)
            P::G(gr) => {
                self.group = Some(gr);
                self.focus = gr.entries()[0];
            }
        }
        Outcome::Keep
    }
}

/// Where the table stands from the left edge of the page: its position
/// set, else the left margin.
fn pos_dist(wp: &Wp, n: &Now) -> i32 {
    match n.opt.pos {
        TblPos::Set(x) => x,
        _ => wp.ed_ref().format_state_at(n.t.def).left,
    }
}

/// Use Column of Cell Format: does the cell use its column's attributes
/// (`k` 0), justification (1) or number type (2)?
fn use_column(wp: &Wp, n: &Now, k: usize) -> bool {
    match k {
        0 => n.info.cell(n.r, n.c).attrs.is_none(),
        1 => n.info.cell(n.r, n.c).dec.is_none() && just_of(wp, n, n.r, n.c) == col_just(wp, n, n.c),
        _ => cur_num(wp, NumScope::Cell).0.is_none(),
    }
}

impl Screen for FormatBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.txn.is_none() {
            self.txn = Some(Txn::new(wp));
        }
        match i {
            Input::Func(Func::Exit) => {
                self.stop(wp, true);
                return self.press(wp, P::Ok);
            }
            Input::Func(Func::Cancel | Func::Esc) if self.field.is_some() || self.group.is_some() => {
                self.stop(wp, false);
                if self.group.take().is_some() {
                    self.focus = self.back;
                }
                return Outcome::Keep;
            }
            Input::Func(Func::Cancel | Func::Esc) => return self.press(wp, P::Cancel),
            _ => {}
        }
        if self.field.is_some() {
            if let Some((_, f)) = &mut self.field {
                if f.key(i, 10) {
                    return Outcome::Keep;
                }
            }
            // (Left and Right stay in the field, as in 6.2)
            if *i == Input::Func(Func::Enter) || (dlg::focus_step(i).is_some() && !matches!(i, Input::Func(Func::Left | Func::Right))) {
                self.stop(wp, true);
                if *i == Input::Func(Func::Enter) {
                    self.focus = self.back;
                } else {
                    self.step(wp, i);
                }
            }
            return Outcome::Keep;
        }
        if let Some(gr) = self.group {
            // (Space ticks the entry with the focus and stays in the group)
            if *i == Input::Char(' ') {
                let p = self.focus;
                let o = self.press(wp, p);
                if self.field.is_none() {
                    (self.group, self.focus) = (Some(gr), p);
                }
                return o;
            }
            if let Input::Char(c) = i {
                let c = c.to_ascii_lowercase();
                let entries = gr.entries();
                let labels: &[&str] = match gr {
                    Grp::App => &APP_LABELS,
                    Grp::Size => &SIZE_LABELS,
                    Grp::Just => &JUST_LABELS,
                    Grp::VAl => &VAL_LABELS,
                    Grp::Dec => &["~Digits:", "D~istance:"],
                    Grp::Use => &USE_LABELS,
                };
                let k = c.to_digit(10).filter(|d| *d >= 1).map(|d| d as usize - 1).or_else(|| labels.iter().position(|l| dlg::mnemonic(l) == Some(c)));
                if let Some(p) = k.and_then(|k| entries.get(k)).copied() {
                    return self.pick(wp, p);
                }
                return Outcome::Keep;
            }
            // (6.2: Enter in a group sets the entry with the focus, and the
            // focus goes back where it was, as a number does)
            if matches!(i, Input::Func(Func::Enter)) {
                let p = self.focus;
                self.group = None;
                return self.pick(wp, p);
            }
            // (the arrows go among the entries of the group; Tab leaves it)
            if let (Some(fwd), false) = (dlg::focus_step(i), dlg::is_tab(i)) {
                let entries = gr.entries();
                let at = entries.iter().position(|p| *p == self.focus).unwrap_or(0);
                self.focus = entries[dlg::step(at, entries.len(), fwd)];
                return Outcome::Keep;
            }
            self.group = None;
            if dlg::is_tab(i) {
                self.focus = P::G(gr);
            }
        }
        if self.step(wp, i) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let p = self.focus;
                self.back = p;
                self.press(wp, p)
            }
            Input::Char(c) => match self.top_key(c.to_ascii_lowercase()) {
                Some(Ok(g)) => {
                    self.back = self.focus;
                    self.group = Some(g);
                    self.focus = g.entries()[0];
                    Outcome::Keep
                }
                Some(Err(p)) => {
                    self.back = self.focus;
                    self.pick(wp, p)
                }
                None => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if self.txn.is_none() {
            self.txn = Some(Txn::new(wp));
        }
        self.stop(wp, true);
        match self.places().get(n).copied() {
            Some(p) => self.press(wp, p),
            None => Outcome::Keep,
        }
    }

    fn ok_parent(&self) -> bool {
        true
    }
    /// (closed with the boxes over it: what its OK does)
    fn closing(&mut self, wp: &mut Wp) {
        self.stop(wp, true);
        if let Some(t) = self.txn.take() {
            t.commit(wp);
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let Some(n) = now(wp) else { return };
        let (w, h) = self.size();
        let (x, y) = place(g, w, h);
        dlg::frame(g, x, y, w, h, ["Cell Format", "Column Format", "Table Format"][self.scope.min(2)]);
        let places = self.places();
        let nums = self.field.is_none() && self.group.is_none();
        let in_group = |p: P| self.group.is_some_and(|gr| gr.entries().contains(&p));
        let cur: Cell<Option<(usize, usize)>> = Cell::new(None);
        // a number of the top level, or (dashes in a frame title) none
        let num = |g: &mut Grid, dx: usize, dy: usize, key: &str| {
            if nums {
                g.text(x + dx, y + dy, &format!("{key}."), dlg::MN);
            }
        };
        // an entry: its mark, its label, the focus, the mouse, its number in its group
        let entry = |g: &mut Grid, p: P, dx: usize, dy: usize, mark: Option<&str>, label: &str, dim: bool| {
            if in_group(p) {
                let k = self.group.map_or(0, |gr| gr.entries().iter().position(|q| *q == p).unwrap_or(0));
                g.text(x + dx - 3, y + dy, &format!("{}.", k + 1), dlg::MN);
            }
            let mut lx = x + dx;
            let focused = self.focus == p && self.field.is_none();
            // (6.2 marks the check box or radio button and the label together)
            if let Some(m) = mark {
                if dim {
                    g.text(lx, y + dy, m, dlg::dim());
                } else if focused {
                    g.text(lx, y + dy, &format!("{m} "), dlg::SEL);
                } else if m.starts_with('[') {
                    check_box(g, lx, y + dy, m == "[X]", false);
                } else {
                    g.text(lx, y + dy, m, dlg::BOX);
                }
                lx += 4;
            }
            let typing = self.field.is_some() && self.focus == p;
            let e = if dim {
                g.text_mn(lx, y + dy, label, dlg::dim(), dlg::dim())
            } else if typing {
                g.text_mn(lx, y + dy, label, VALUE, VALUE)
            } else {
                dlg::label(g, lx, y + dy, label, focused)
            };
            if let Some(k) = places.iter().position(|q| *q == p).filter(|_| !dim) {
                wp.hit(y + dy, x + dx, e, HitAction::Select(k));
            }
            if focused {
                cur.set(Some((lx, y + dy)));
            }
            e
        };
        // the label of a group: in reverse while Tab has put the focus on it
        let glabel = |g: &mut Grid, dx: usize, dy: usize, label: &str, gr: Grp| {
            if nums && self.focus == P::G(gr) {
                cur.set(Some((x + dx, y + dy)));
                dlg::label(g, x + dx, y + dy, label, true)
            } else {
                g.text_mn(x + dx, y + dy, label, dlg::BOX, if nums { dlg::MN } else { dlg::BOX })
            }
        };
        // Attributes
        let attrs = self.attrs(&n);
        dlg::group(g, x + 2, y + 1, 44, 12, "Attributes");
        num(g, 4, 2, "1");
        glabel(g, 7, 2, "~Appearance", Grp::App);
        num(g, 26, 2, "2");
        glabel(g, 29, 2, "~Size", Grp::Size);
        for (k, l) in APP_LABELS.iter().enumerate() {
            entry(g, P::Attr(k), 7, 3 + k, Some(check(attrs & APPEARANCE[k].bit() != 0)), l, false);
        }
        for (k, l) in SIZE_LABELS.iter().enumerate() {
            entry(g, P::Attr(9 + k), 29, 3 + k, Some(check(attrs & SIZES[k].bit() != 0)), l, false);
        }
        num(g, 26, 11, "3");
        entry(g, P::Normal, 29, 11, None, "~Normal", false);
        // Number Type
        dlg::group(g, x + 2, y + 13, 44, 3, "");
        num(g, 4, 14, "6");
        let e = entry(g, P::Num, 7, 14, None, "Number ~Type...", false);
        let (own, below) = cur_num(wp, self.num_scope());
        g.text(e.max(x + 24), y + 14, own.or(below).map_or("General", |f| f.kind.name()), dlg::BOX);
        // Alignment
        let aw = if self.scope == 0 { 26 } else { 29 };
        dlg::group(g, x + 47, y + 1, aw, 15, "Alignment");
        num(g, 49, 2, "4");
        glabel(g, 52, 2, "~Justification", Grp::Just);
        let j = just_of(wp, &n, n.r, n.c);
        let j = if self.scope == 1 && n.info.col(n.c).dec { 5 } else { j };
        for (k, l) in JUST_LABELS.iter().enumerate() {
            entry(g, P::Just(k), 52, 3 + k, Some(radio(j == k)), l, false);
        }
        let col = n.info.col(n.c);
        if self.scope == 0 {
            num(g, 49, 10, "5");
            glabel(g, 52, 10, "~Vertical Alignment", Grp::VAl);
            let v = crate::math::cell_opt(&wp.ed_ref().doc.els, &n.t, n.r, n.c).valign;
            for (k, l) in VAL_LABELS.iter().enumerate() {
                entry(g, P::VAl(k), 52, 11 + k, Some(radio(VALS[k] == v)), l, false);
            }
            // Use Column
            dlg::group(g, x + 2, y + 16, 24, 5, "");
            if nums {
                g.text(x + 4, y + 16, "7. ", dlg::MN);
            }
            glabel(g, 7, 16, "~Use Column", Grp::Use);
            for (k, l) in USE_LABELS.iter().enumerate() {
                entry(g, P::Use(k), 7, 17 + k, Some(check(use_column(wp, &n, k))), l, false);
            }
            let o = crate::math::cell_opt(&wp.ed_ref().doc.els, &n.t, n.r, n.c);
            num(g, 35, 17, "8");
            entry(g, P::Lock, 38, 17, Some(check(o.lock)), "~Lock", false);
            num(g, 35, 18, "9");
            entry(g, P::Ignore, 38, 18, Some(check(o.ignore)), "~Ignore When Calculating", false);
        } else {
            num(g, 49, 10, "5");
            glabel(g, 52, 10, "~Decimal Align Position", Grp::Dec);
            g.text(x + 52, y + 11, "(From Right of Cell)", dlg::BOX);
            let (digits, val) = match col.pos {
                tblx::DecPos::Digits(d) => (true, d.to_string()),
                tblx::DecPos::Dist(d) => (false, fmt_inches(d)),
            };
            for (p, f, row, label, on) in [(P::Digits, Fld::Digits, 12, "~Digits:", digits), (P::Dist, Fld::Dist, 13, "D~istance:", !digits)] {
                entry(g, p, 52, row, Some(radio(on)), label, false);
                match &self.field {
                    Some((ff, field)) if *ff == f => cur.set(Some(field.draw_in(g, x + 67, y + row, 7))),
                    _ if on => {
                        value(g, x + 67, y + row, &val, false);
                    }
                    _ => {}
                }
            }
            // Columns
            dlg::group(g, x + 2, y + 16, 44, 5, "Columns");
            let margins = self.scope == 2;
            if margins {
                num(g, 4, 17, "7");
                g.text_mn(x + 7, y + 17, "~Column Margins", dlg::BOX, if nums { dlg::MN } else { dlg::BOX });
            } else {
                g.text_mn(x + 7, y + 17, "~Column Margins", dlg::dim(), dlg::dim());
            }
            let width = n.t.cols.get(n.c).copied().unwrap_or(0);
            for (p, f, row, label, v, vx) in [(P::MarL, Fld::MarL, 18, "Left:", n.opt.pad[0], 15), (P::MarR, Fld::MarR, 19, "Right:", n.opt.pad[1], 15), (P::Width, Fld::Width, 18, "~Width:", width, 37)] {
                if p == P::Width {
                    num(g, 26, 18, "8");
                }
                let dim = p != P::Width && !margins;
                entry(g, p, if p == P::Width { 29 } else { 7 }, row, None, label, dim);
                match &self.field {
                    Some((ff, field)) if *ff == f => cur.set(Some(field.draw_in(g, x + vx, y + row, if p == P::Width { 6 } else { 9 }))),
                    _ => {
                        value(g, x + vx, y + row, &if p == P::Width { fmt_inches(v) } else { crate::doc::fmt_inches_fine(v) }, dim);
                    }
                }
            }
            num(g, 26, 19, "9");
            entry(g, P::Fixed, 29, 19, Some(check(col.fixed)), "~Fixed Width", false);
            if self.scope == 2 {
                dlg::group(g, x + 47, y + 16, 29, 4, "Table Position");
                num(g, 49, 17, "P");
                entry(g, P::Pos, 52, 17, None, "~Position", false);
                let pos = match n.opt.pos {
                    TblPos::Left => 0,
                    TblPos::Right => 1,
                    TblPos::Center => 2,
                    TblPos::Full => 3,
                    TblPos::Set(_) => 4,
                };
                value(g, x + 63, y + 17, &format!("[{:<8}↕]", POS_NAMES[pos]), false);
                let set = pos == 4;
                entry(g, P::PosDist, 52, 18, None, "Distance:", !set);
                match &self.field {
                    Some((Fld::PosDist, field)) => cur.set(Some(field.draw_in(g, x + 63, y + 18, 9))),
                    _ => {
                        value(g, x + 63, y + 18, &fmt_inches(pos_dist(wp, &n)), !set);
                    }
                }
                num(g, 49, 20, "R");
                entry(g, P::AutoRow, 52, 20, Some(check(!n.opt.no_auto_row)), "Auto ~Row Insert", false);
            }
        }
        let by = y + h - 2;
        if self.scope == 1 {
            let focused = self.focus == P::Fit;
            let k = places.iter().position(|q| *q == P::Fit).unwrap_or(0);
            dlg::button_hit(wp, g, x + 3, by, "Si~ze Column To Fit", focused, Some(HitAction::Select(k)));
            if focused {
                cur.set(Some((x + 4, by)));
            }
        }
        if self.scope == 2 {
            for (p, bx, label) in [(P::Join, 3, "J~oin with Next Table"), (P::Split, 27, "Split Table ~Here")] {
                let focused = self.focus == p;
                let k = places.iter().position(|q| *q == p).unwrap_or(0);
                dlg::button_hit(wp, g, x + bx, by, label, focused, Some(HitAction::Select(k)));
                if focused {
                    cur.set(Some((x + bx + 1, by)));
                }
            }
        }
        let (ok, cancel) = ok_cancel(wp, g, x, w, by, self.focus == P::Cancel);
        g.cursor = cur.get().or(Some(if self.focus == P::Cancel { (cancel, by) } else { (ok, by) }));
    }
}

// ------------------------------------------------------------------ Delete

/// Delete: Columns, Rows or Cell Contents (with Block on: Block), and How
/// Many of the columns or rows.
struct DeleteBox {
    from: Option<(usize, usize)>,
    /// 0 Columns, 1 Rows, 2 Cell Contents (Block)
    kind: usize,
    count: String,
    field: Option<Field>,
    /// 0..3 the radio buttons, 3 How Many, 4 OK, 5 Cancel
    focus: dlg::Focus,
}

const DEL_OK: usize = 4;

pub(crate) fn delete_box(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    Box::new(DeleteBox { from, kind: if from.is_some() { 2 } else { 0 }, count: "1".into(), field: None, focus: dlg::Focus::new(DEL_OK) })
}

impl DeleteBox {
    /// A radio button by its number: the focus stays.
    fn pick(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        let at = self.focus.at;
        let o = self.press(wp, k);
        self.focus.at = at;
        o
    }
    /// How Many counts only columns and rows without a block.
    fn counts(&self) -> bool {
        self.kind < 2 && self.from.is_none()
    }
    fn stop(&mut self) {
        if let Some(f) = self.field.take().filter(Field::edited) {
            let n = f.value().trim().parse::<usize>().unwrap_or(1);
            self.count = n.clamp(1, 32765).to_string();
        }
    }
    fn ok(&mut self, wp: &mut Wp) -> Outcome {
        self.stop();
        let n = self.count.parse::<usize>().unwrap_or(1).max(1);
        match (self.kind, self.from) {
            (2, from) => {
                table_move::move_copy(wp, Part::Block, 2, from);
            }
            (k, Some(from)) => {
                table_move::move_copy(wp, if k == 0 { Part::Column } else { Part::Row }, 2, Some(from));
            }
            (0, None) => delete_cols(wp, n),
            _ => delete_rows(wp, n),
        }
        wp.after_edit();
        Outcome::Close
    }
    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        self.stop();
        match k {
            0..=2 => (self.kind, self.focus.at) = (k, k),
            3 if self.counts() => {
                self.focus.at = 3;
                self.field = Some(Field::start(self.count.clone()));
            }
            3 => {}
            DEL_OK => return self.ok(wp),
            10 | 11 if self.counts() => {
                let n = self.count.parse::<usize>().unwrap_or(1);
                self.count = (if k == 10 { n + 1 } else { n.saturating_sub(1) }).clamp(1, 32765).to_string();
            }
            10 | 11 => {}
            _ => return Outcome::Close,
        }
        Outcome::Keep
    }
}

impl Screen for DeleteBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Exit) => return self.ok(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        if let Some(f) = &mut self.field {
            if matches!(i, Input::Char(c) if c.is_ascii_digit()) || *i == Input::Func(Func::Backspace) {
                f.key(i, 5);
            } else if *i == Input::Func(Func::Enter) {
                self.stop();
                self.focus.at = DEL_OK;
            } else if dlg::focus_step(i).is_some() {
                self.stop();
                self.focus.key(i, DEL_OK + 2);
            }
            return Outcome::Keep;
        }
        let counts = self.counts();
        if self.focus.key_skip(i, DEL_OK + 2, |k| k == 3 && !counts) {
            // (Tab into How Many types in it)
            if self.focus.at == 3 && dlg::is_tab(i) {
                self.press(wp, 3);
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let k = self.focus.at;
                self.press(wp, k)
            }
            // (a number chooses; the focus stays where it is, so that
            // Enter is OK — How Many takes it, to be typed)
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'o' => self.pick(wp, 0),
                '2' | 'r' => self.pick(wp, 1),
                '3' | 'c' | 'b' => self.pick(wp, 2),
                '4' | 'h' => self.press(wp, 3),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (26, 10);
        let (x, y) = place(g, w, h);
        dlg::frame(g, x, y, w, h, "Delete");
        let nums = self.field.is_none();
        let mut cur = None;
        let third = if self.from.is_some() { "~Block" } else { "~Cell Contents" };
        for (k, label) in ["C~olumns", "~Rows", third].into_iter().enumerate() {
            let row = y + 2 + k;
            if nums {
                g.text(x + 2, row, &format!("{}.", k + 1), dlg::MN);
            }
            g.text(x + 5, row, radio(self.kind == k), dlg::BOX);
            let on = nums && self.focus.is(k);
            let e = dlg::label(g, x + 9, row, label, on);
            wp.hit(row, x + 2, e, HitAction::Select(k));
            if on {
                cur = Some((x + 9, row));
            }
        }
        let row = y + 6;
        let counts = self.counts();
        if nums {
            g.text(x + 2, row, "4.", if counts { dlg::MN } else { dlg::dim() });
        }
        if counts {
            let on = nums && self.focus.is(3);
            let e = dlg::label(g, x + 5, row, "~How Many?", on);
            wp.hit(row, x + 2, e, HitAction::Select(3));
            wp.hit(row, x + 22, x + 23, HitAction::Select(10));
            wp.hit(row, x + 23, x + 24, HitAction::Select(11));
            if on {
                cur = Some((x + 5, row));
            }
        } else {
            g.text_mn(x + 5, row, "~How Many?", dlg::dim(), dlg::dim());
        }
        match &self.field {
            Some(f) => cur = Some(f.draw(g, x + 17, row)),
            None => {
                value(g, x + 17, row, &self.count, !counts);
            }
        }
        value(g, x + 22, row, "▲▼", !counts);
        let (ok, cancel) = ok_cancel(wp, g, x, w, y + h - 2, self.focus.is(DEL_OK + 1));
        g.cursor = cur.or(Some(if self.focus.is(DEL_OK + 1) { (cancel, y + h - 2) } else { (ok, y + h - 2) }));
    }
}

// -------------------------------------------------------- Move, Copy Cell

/// Move: Block, Row, Column or Cell, and the buttons Move, Copy, Retrieve,
/// Cancel.  Move and Copy take the cells (Copy of a Cell opens Copy
/// Cell); then Enter in Table Edit puts them where the cursor is.
struct MoveBox {
    from: Option<(usize, usize)>,
    /// 0 Block, 1 Row, 2 Column, 3 Cell
    part: usize,
    pending: Rc<Cell<Option<Part>>>,
    /// 0..4 the radio buttons, 4 Move, 5 Copy, 6 Retrieve, 7 Cancel
    focus: dlg::Focus,
}

const MV_MOVE: usize = 4;

pub(crate) fn move_box(from: Option<(usize, usize)>, pending: Rc<Cell<Option<Part>>>) -> Box<dyn Screen> {
    Box::new(MoveBox { from, part: if from.is_some() { 0 } else { 3 }, pending, focus: dlg::Focus::new(MV_MOVE) })
}

impl MoveBox {
    fn what(&self) -> (Part, Option<(usize, usize)>) {
        match self.part {
            0 => (Part::Block, self.from),
            1 => (Part::Row, self.from),
            2 => (Part::Column, self.from),
            _ => (Part::Block, None),
        }
    }
    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        match k {
            // (Block only with Block on)
            0 if self.from.is_none() => {}
            0..=3 => (self.part, self.focus.at) = (k, k),
            4 | 5 => {
                if k == 5 && self.part == 3 {
                    return Outcome::Replace(copy_cell_box(self.pending.clone()));
                }
                let (part, from) = self.what();
                self.pending.set(None);
                if table_move::move_copy(wp, part, k - 4, from) {
                    self.pending.set(Some(part));
                }
                wp.after_edit();
                return Outcome::Close;
            }
            6 => {
                retrieve(wp, self.what().0);
                wp.after_edit();
                return Outcome::Close;
            }
            _ => return Outcome::Close,
        }
        Outcome::Keep
    }
}

impl Screen for MoveBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return Outcome::Close,
            _ => {}
        }
        let block = self.from.is_some();
        if self.focus.key_skip(i, 8, |k| k == 0 && !block) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let k = self.focus.at;
                self.press(wp, k)
            }
            Input::Char(c) => match c.to_ascii_lowercase() {
                d @ ('1' | 'b' | '2' | 'r' | '3' | 'o' | '4' | 'c') => {
                    // (the part by its number; the focus stays on the button)
                    let k = match d {
                        '1' | 'b' => 0,
                        '2' | 'r' => 1,
                        '3' | 'o' => 2,
                        _ => 3,
                    };
                    let at = self.focus.at;
                    let o = self.press(wp, k);
                    self.focus.at = at;
                    o
                }
                'm' => self.press(wp, 4),
                'p' => self.press(wp, 5),
                'e' => self.press(wp, 6),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (42, 9);
        let (x, y) = place(g, w, h);
        dlg::frame(g, x, y, w, h, "Move");
        let mut cur = None;
        for (k, label) in ["~Block", "~Row", "C~olumn", "~Cell"].into_iter().enumerate() {
            let row = y + 2 + k;
            let off = k == 0 && self.from.is_none();
            if off {
                g.text(x + 3, row, &format!("{}.", k + 1), dlg::dim());
                g.text(x + 6, row, radio(false), dlg::dim());
                g.text_mn(x + 10, row, label, dlg::dim(), dlg::dim());
                continue;
            }
            g.text(x + 3, row, &format!("{}.", k + 1), dlg::MN);
            g.text(x + 6, row, radio(self.part == k), dlg::BOX);
            let e = dlg::label(g, x + 10, row, label, self.focus.is(k));
            wp.hit(row, x + 3, e, HitAction::Select(k));
            if self.focus.is(k) {
                cur = Some((x + 10, row));
            }
        }
        let by = y + h - 2;
        for (k, (bx, label)) in [(3, "~Move"), (11, "Co~py"), (19, "R~etrieve"), (31, "Cancel")].into_iter().enumerate() {
            dlg::button_hit(wp, g, x + bx, by, label, self.focus.is(MV_MOVE + k), Some(HitAction::Select(MV_MOVE + k)));
            if self.focus.is(MV_MOVE + k) {
                cur = Some((x + bx + 1, by));
            }
        }
        g.cursor = cur;
    }
}

/// Copy Cell (Move, Cell, Copy): To Cell (Enter in Table Edit puts it
/// where the cursor is), or Down or Right How Many times; a formula is
/// copied with its cells counted from the new place.
struct CopyCellBox {
    pending: Rc<Cell<Option<Part>>>,
    /// 0 To Cell, 1 Down, 2 Right
    way: usize,
    count: String,
    field: Option<Field>,
    /// 0..3 the radio buttons, 3 How Many, 4 OK, 5 Cancel
    focus: dlg::Focus,
}

fn copy_cell_box(pending: Rc<Cell<Option<Part>>>) -> Box<dyn Screen> {
    Box::new(CopyCellBox { pending, way: 0, count: "1".into(), field: None, focus: dlg::Focus::new(4) })
}

/// Copy the cell of the cursor into the `n` cells below it (`down`) or
/// to its right; its formula is moved along with it.
pub(crate) fn copy_cell(wp: &mut Wp, down: bool, n: usize) {
    let Some((r0, c0, formula)) = TableEdit::with_table(wp, |e, t, r, c| (r, c, crate::math::cell_formula(&e.doc.els, &t, r, c))) else { return };
    // (all the copies are one step for Undo)
    let txn = Txn::new(wp);
    if !table_move::move_copy(wp, Part::Block, 1, None) {
        return;
    }
    for k in 1..=n {
        let (r, c) = if down { (r0 + k, c0) } else { (r0, c0 + k) };
        let there = TableEdit::with_table(wp, |e, t, _, _| {
            let ok = r < t.rows.len() && c < t.rows[r].len();
            if ok {
                goto_cell(e, &t, r, c);
            }
            ok
        });
        if there != Some(true) {
            break;
        }
        retrieve(wp, Part::Block);
        if let Some(f) = &formula {
            let nf = if matches!(f.as_str(), "+" | "=" | "*") { f.clone() } else { crate::math::shift_formula(f, (r - r0) as isize, (c - c0) as isize) };
            crate::math::edit_table(wp, move |els, t, r, c| crate::math::set_formula(els, t, r, c, Some(nf)));
        }
    }
    TableEdit::with_table(wp, |e, t, _, _| goto_cell(e, &t, r0, c0));
    txn.commit(wp);
    wp.after_edit();
}

impl CopyCellBox {
    /// A radio button by its number: the focus stays.
    fn pick(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        let at = self.focus.at;
        let o = self.press(wp, k);
        self.focus.at = at;
        o
    }
    fn counts(&self) -> bool {
        self.way > 0
    }
    fn stop(&mut self) {
        if let Some(f) = self.field.take().filter(Field::edited) {
            self.count = f.value().trim().parse::<usize>().unwrap_or(1).clamp(1, 32765).to_string();
        }
    }
    fn ok(&mut self, wp: &mut Wp) -> Outcome {
        self.stop();
        if self.way == 0 {
            self.pending.set(None);
            if table_move::move_copy(wp, Part::Block, 1, None) {
                self.pending.set(Some(Part::Block));
            }
        } else {
            copy_cell(wp, self.way == 1, self.count.parse::<usize>().unwrap_or(1).max(1));
        }
        wp.after_edit();
        Outcome::Close
    }
    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        self.stop();
        match k {
            0..=2 => (self.way, self.focus.at) = (k, k),
            3 if self.counts() => {
                self.focus.at = 3;
                self.field = Some(Field::start(self.count.clone()));
            }
            3 => {}
            4 => return self.ok(wp),
            _ => return Outcome::Close,
        }
        Outcome::Keep
    }
}

impl Screen for CopyCellBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Exit) => return self.ok(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        if let Some(f) = &mut self.field {
            if matches!(i, Input::Char(c) if c.is_ascii_digit()) || *i == Input::Func(Func::Backspace) {
                f.key(i, 5);
            } else if *i == Input::Func(Func::Enter) {
                self.stop();
                self.focus.at = 4;
            } else if dlg::focus_step(i).is_some() {
                self.stop();
                self.focus.key(i, 6);
            }
            return Outcome::Keep;
        }
        let counts = self.counts();
        if self.focus.key_skip(i, 6, |k| k == 3 && !counts) {
            // (Tab into How Many types in it)
            if self.focus.at == 3 && dlg::is_tab(i) {
                self.press(wp, 3);
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let k = self.focus.at;
                self.press(wp, k)
            }
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'c' => self.pick(wp, 0),
                '2' | 'd' => self.pick(wp, 1),
                '3' | 'r' => self.pick(wp, 2),
                '4' | 'h' => self.press(wp, 3),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (32, 10);
        let (x, y) = place(g, w, h);
        dlg::frame(g, x, y, w, h, "Copy Cell");
        let nums = self.field.is_none();
        let mut cur = None;
        for (k, label) in ["To ~Cell", "~Down", "~Right"].into_iter().enumerate() {
            let row = y + 2 + k;
            if nums {
                g.text(x + 2, row, &format!("{}.", k + 1), dlg::MN);
            }
            g.text(x + 5, row, radio(self.way == k), dlg::BOX);
            let on = nums && self.focus.is(k);
            let e = dlg::label(g, x + 9, row, label, on);
            wp.hit(row, x + 2, e, HitAction::Select(k));
            if on {
                cur = Some((x + 9, row));
            }
        }
        let row = y + 6;
        let counts = self.counts();
        if nums {
            g.text(x + 2, row, "4.", if counts { dlg::MN } else { dlg::dim() });
        }
        if counts {
            let on = nums && self.focus.is(3);
            let e = dlg::label(g, x + 5, row, "~How Many?", on);
            wp.hit(row, x + 2, e, HitAction::Select(3));
            if on {
                cur = Some((x + 5, row));
            }
        } else {
            g.text_mn(x + 5, row, "~How Many?", dlg::dim(), dlg::dim());
        }
        match &self.field {
            Some(f) => cur = Some(f.draw(g, x + 16, row)),
            None => {
                value(g, x + 16, row, &self.count, !counts);
            }
        }
        let (ok, cancel) = ok_cancel(wp, g, x, w, y + h - 2, self.focus.is(5));
        g.cursor = cur.or(Some(if self.focus.is(5) { (cancel, y + h - 2) } else { (ok, y + h - 2) }));
    }
}

// ------------------------------------------------------------- Table Lines

/// The line on `side` (0 left, 1 right, 2 top, 3 bottom) of cell (r, c)
/// that is set for it (`None`: the table's default line).
fn side_pen(els: &[El], t: &Table, info: &Info, r: usize, c: usize, side: usize) -> Option<Pen> {
    let slots = t.slots(els);
    let owner = |r: usize, c: usize| match slots.get(r).and_then(|row| row.get(c)) {
        Some(Slot::Covered { r, c }) => Some((*r, *c)),
        Some(_) => Some((r, c)),
        None => None,
    };
    let o = owner(r, c)?;
    let nb = match side {
        0 => c.checked_sub(1).and_then(|cc| owner(r, cc)),
        1 => owner(r, c + 1),
        2 => r.checked_sub(1).and_then(|rr| owner(rr, c)),
        _ => owner(r + 1, c),
    }
    .filter(|x| *x != o);
    let theirs = [1, 0, 3, 2][side.min(3)];
    let fmt = |rc: (usize, usize)| t.fmt_of(els, rc.0, rc.1).map(|x| x.1).unwrap_or_default();
    info.look(o.0, o.1).pens[side].or_else(|| nb.and_then(|x| info.look(x.0, x.1).pens[theirs])).or_else(|| fmt(o).lines[side].or_else(|| nb.and_then(|x| fmt(x).lines[theirs])).map(|s| Pen::of(s as u8)))
}

/// A line as Table Lines shows it.
fn pen_label(p: Option<Pen>) -> String {
    match p {
        None => "[Default]".into(),
        Some(p) if p.style == 0 => "[None]".into(),
        Some(p) => match crate::linefill::PEN_NAMES.get(p.style as usize) {
            Some(n) => format!("{n} Line"),
            None => tblx::pen_text(p),
        },
    }
}

/// The line styles of the list: [None], [Default], the nine built in.
const LINE_LIST: [&str; 10] = ["[None]", "[Default]", "Single Line", "Double Line", "Dashed Line", "Dotted Line", "Thick Line", "Extra Thick Line", "Thin Thick Line", "Thick Thin Line"];

const WHICH6: [Which; 6] = [Which::Left, Which::Right, Which::Top, Which::Bottom, Which::Inside, Which::Outside];

/// Give the lines `which` of the cell or block the style of entry `k` of
/// `LINE_LIST`, in `color` (`None`: the current colour).
fn set_style(wp: &mut Wp, from: Option<(usize, usize)>, which: Which, k: usize, color: Option<Rgb3>) {
    use crate::linefill as lf;
    if k == 1 {
        let pen = color.map(|c| Pen { style: 1, color: Some(c) });
        set_lines_to(wp, from, which, Some(LineStyle::Single), pen.is_none(), false, pen, None);
        return;
    }
    let style = if k == 0 { 0 } else { (k - 1) as u8 };
    let near = match style {
        0..=6 => LineStyle::from_index(style as usize).unwrap_or_default(),
        lf::THIN_THICK | lf::THICK_THIN => LineStyle::Double,
        _ => LineStyle::Single,
    };
    let special = style > lf::EXTRA_THICK || (color.is_some() && style > 0);
    set_lines(wp, from, which, Some(near), false, special.then_some(Pen { style, color: color.filter(|_| style > 0) }), None);
}

/// Table Lines: Entire Table (Default Line, Border/Fill) and Current Cell
/// or Block (the six lines with what they are, Line Color, Fill).
struct LinesBox {
    from: Option<(usize, usize)>,
    /// Line Color entered with its number: its two entries numbered
    color_group: bool,
    /// 0 Default Line, 1 Border/Fill, 2..8 the lines, 8 Use Current Color,
    /// 9 Choose Color, 10 Fill, 11 Close
    focus: dlg::Focus,
}

const LN_CLOSE: usize = 11;

pub(crate) fn lines_box(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    Box::new(LinesBox { from, color_group: false, focus: dlg::Focus::new(LN_CLOSE) })
}

/// The colour the lines of the cell at the cursor have (`None`: the current one).
fn cell_color(wp: &Wp) -> Option<Rgb3> {
    let n = now(wp)?;
    let els = &wp.ed_ref().doc.els;
    (0..4).find_map(|s| side_pen(els, &n.t, &n.info, n.r, n.c, s).and_then(|p| p.color))
}

/// Line Color: the lines around the cell or block (and inside a block)
/// keep their styles and get `color`.
fn set_color(wp: &mut Wp, from: Option<(usize, usize)>, color: Option<Rgb3>) {
    let Some(n) = now(wp) else { return };
    let sides: &[usize] = if from.is_some() { &[0, 1, 2, 3, 4] } else { &[0, 1, 2, 3] };
    for &s in sides {
        let p = {
            let els = &wp.ed_ref().doc.els;
            side_pen(els, &n.t, &n.info, n.r, n.c, s.min(3))
        };
        // (a line not set: the table's default, single inside, double outside)
        let outer = match s {
            0 => n.c == 0,
            1 => n.c + 1 == n.t.cols.len(),
            2 => n.r == 0,
            3 => n.r + 1 == n.t.rows.len(),
            _ => false,
        };
        let k = match p {
            Some(p) => p.style as usize + 1,
            None if color.is_none() => 1,
            None => if outer { 3 } else { 2 },
        };
        set_style(wp, from, WHICH6[s], k, color);
    }
}

/// Where Table Lines stands (6.2: a line lower than the middle).
fn lines_xy(g: &Grid) -> (usize, usize) {
    let (w, h) = (47, 20);
    let (x, y) = place(g, w, h);
    (x, if h + 5 <= g.rows { y + 1 } else { y })
}

impl LinesBox {
    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        self.color_group = false;
        self.focus.at = k;
        let from = self.from;
        match k {
            0 => Outcome::Push(crate::tbllook::default_line_screen(wp)),
            1 => Outcome::Push(crate::tbllook::border_fill_screen(wp)),
            2..=7 => {
                let cur = now(wp).map_or(1, |n| match side_pen(&wp.ed_ref().doc.els, &n.t, &n.info, n.r, n.c, (k - 2).min(3)) {
                    None => 1,
                    Some(p) => (p.style as usize + 1).min(LINE_LIST.len() - 1),
                });
                let which = WHICH6[k - 2];
                let color = cell_color(wp);
                Outcome::Push(crate::linefill_ui::list_screen("Line Styles", LINE_LIST.iter().map(|s| s.to_string()).collect(), cur, Rc::new(move |wp, s| set_style(wp, from, which, s, color))))
            }
            8 => {
                set_color(wp, from, None);
                Outcome::Keep
            }
            9 => {
                let cur = cell_color(wp);
                Outcome::Push(super::fillsel62::color_box("Line Color", cur, (0, 0, 0), Rc::new(move |wp, c| set_color(wp, from, c))))
            }
            10 => Outcome::Push(fill_box(from)),
            _ => Outcome::Close,
        }
    }
}

impl Screen for LinesBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Exit) => return Outcome::Close,
            Input::Func(Func::Cancel | Func::Esc) if self.color_group => {
                self.color_group = false;
                return Outcome::Keep;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        if self.color_group {
            self.color_group = false;
            match i {
                Input::Char('1' | 'u' | 'U') => return self.press(wp, 8),
                Input::Char('2' | 'c' | 'C') => return self.press(wp, 9),
                _ => {}
            }
        }
        if self.focus.key(i, LN_CLOSE + 1) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let k = self.focus.at;
                self.press(wp, k)
            }
            Input::Char(c) => match c.to_ascii_lowercase() {
                d @ '1'..='8' => self.press(wp, d as usize - '1' as usize),
                'd' => self.press(wp, 0),
                'e' => self.press(wp, 1),
                'l' => self.press(wp, 2),
                'r' => self.press(wp, 3),
                't' => self.press(wp, 4),
                'b' => self.press(wp, 5),
                'i' => self.press(wp, 6),
                'o' => self.press(wp, 7),
                '9' | 'c' => {
                    self.color_group = true;
                    self.focus.at = 8;
                    Outcome::Keep
                }
                'f' => self.press(wp, 10),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (47, 20);
        let (x, y) = lines_xy(g);
        dlg::frame(g, x, y, w, h, "Table Lines");
        let nums = !self.color_group;
        let n = now(wp);
        let els = &wp.ed_ref().doc.els;
        let cur = Cell::new(None);
        let item = |g: &mut Grid, k: usize, dy: usize, key: &str, label: &str| {
            if nums {
                g.text(x + 4, y + dy, &format!("{key}."), dlg::MN);
            }
            let on = self.focus.is(k);
            let e = dlg::label(g, x + 7, y + dy, label, on);
            wp.hit(y + dy, x + 4, e, HitAction::Select(k));
            if on {
                cur.set(Some((x + 7, y + dy)));
            }
        };
        dlg::group(g, x + 2, y + 1, 43, 4, "Entire Table");
        item(g, 0, 2, "1", "~Default Line...");
        item(g, 1, 3, "2", "Bord~er/Fill...");
        dlg::group(g, x + 2, y + 5, 43, 13, "Current Cell or Block");
        for (k, label) in ["~Left...", "~Right...", "~Top...", "~Bottom...", "~Inside...", "~Outside..."].into_iter().enumerate() {
            item(g, 2 + k, 6 + k, &(k + 3).to_string(), label);
            if let (Some(n), true) = (&n, k < 4) {
                g.text(x + 18, y + 6 + k, &pen_label(side_pen(els, &n.t, &n.info, n.r, n.c, k)), VALUE);
            }
        }
        if nums {
            g.text(x + 4, y + 13, "9.", dlg::MN);
        }
        g.text_mn(x + 7, y + 13, "Line ~Color", dlg::BOX, if nums { dlg::MN } else { dlg::BOX });
        let colored = cell_color(wp).is_some();
        for (j, label) in ["~Use Current Color", "~Choose Color..."].into_iter().enumerate() {
            let (k, row) = (8 + j, y + 14 + j);
            if self.color_group {
                g.text(x + 7, row, &format!("{}.", j + 1), dlg::MN);
            }
            g.text(x + 10, row, radio(colored == (j == 1)), dlg::BOX);
            let on = self.focus.is(k);
            let e = dlg::label(g, x + 14, row, label, on);
            wp.hit(row, x + 10, e, HitAction::Select(k));
            if on {
                cur.set(Some((x + 14, row)));
            }
        }
        item(g, 10, 16, "F", "~Fill...");
        if let Some(n) = &n {
            let fill = match (n.info.look(n.r, n.c).fill, n.t.fmt_of(els, n.r, n.c).is_some_and(|x| x.1.shade)) {
                (Some(f), _) if f.kind == crate::linefill::FillKind::Shade => format!("{}% Shaded Fill", f.pct),
                (Some(f), _) => tblx::fill_text(f),
                (None, true) => format!("{}% Shaded Fill", n.opt.gray),
                (None, false) => "[None]".into(),
            };
            g.text(x + 18, y + 16, &fill, VALUE);
        }
        let by = y + h - 2;
        dlg::button_hit(wp, g, x + w - 12, by, "Close", true, Some(HitAction::Select(LN_CLOSE)));
        g.cursor = cur.get().or(Some((x + w - 11, by)));
    }
}

// ------------------------------------------------------ Fill Style and Color

/// The fill of the cell at the cursor: its own, else the shading of 5.1
/// (the table's shade of grey).
fn cell_fill(wp: &Wp) -> Option<Fill> {
    let n = now(wp)?;
    let shade = n.t.fmt_of(&wp.ed_ref().doc.els, n.r, n.c).is_some_and(|x| x.1.shade);
    match n.info.look(n.r, n.c).fill {
        Some(f) if f.kind != crate::linefill::FillKind::None => Some(f),
        _ if shade => Some(Fill::gray(n.opt.gray)),
        _ => None,
    }
}

/// The cells of the block (or the cell) get fill `f` (None: no fill).
fn set_fill(wp: &mut Wp, from: Option<(usize, usize)>, f: Option<Fill>) {
    set_lines(wp, from, Which::All, None, f.is_some(), None, f);
    wp.after_edit();
}

/// The name of a fill as the box shows it.
fn fill_name(f: Option<Fill>) -> String {
    match f {
        None => "[None]".into(),
        Some(f) => match f.kind {
            crate::linefill::FillKind::Shade => format!("{}% Shaded Fill", f.pct),
            crate::linefill::FillKind::Pattern(p) => crate::linefill::PATTERN_NAMES.get(p as usize).map_or_else(|| tblx::fill_text(f), |s| s.to_string()),
            _ => tblx::fill_text(Fill { fg: None, bg: None, ..f }),
        },
    }
}

/// Fill Style and Color (Table Lines, F Fill): the fill of the cell or
/// the block, its foreground and background colour; what is chosen is in
/// the table at once, OK keeps it (one step for Undo), Cancel and Esc take
/// it back.  Graphics Mode (a picture of the fill) is not in this program.
struct FillBox {
    from: Option<(usize, usize)>,
    txn: Option<Txn>,
    /// 0 Fill Style, 1 Foreground Color, 2 Background Color, 3 OK, 4 Cancel
    focus: dlg::Focus,
}

const FB_OK: usize = 3;

pub(crate) fn fill_box(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    Box::new(FillBox { from, txn: None, focus: dlg::Focus::new(FB_OK) })
}

/// Where the box Fill Style and Color stands: over Table Lines, three
/// columns to the left and three lines down of it, as in 6.2.
fn fill_xy(g: &Grid, w: usize, h: usize) -> (usize, usize) {
    let (lx, ly) = lines_xy(g);
    let x = lx.saturating_sub(3).min(g.cols.saturating_sub(w + 2));
    let y = (ly + 3).min(g.rows.saturating_sub(h + 1));
    (x, y)
}

impl FillBox {
    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        if self.txn.is_none() {
            self.txn = Some(Txn::new(wp));
        }
        let from = self.from;
        let cur = cell_fill(wp);
        // (the colours: only with a fill to colour)
        if matches!(k, 1 | 2) && cur.is_none() {
            return Outcome::Keep;
        }
        // (a number leaves the focus where it was: Enter is still OK, as in 6.2)
        match k {
            0 => Outcome::Push(super::fillsel62::fill_styles_box(
                wp,
                cur,
                Some(Rc::new(move |wp, f: Option<Fill>| {
                    // (a new style keeps the colours chosen)
                    let f = f.map(|f| Fill { fg: cur.and_then(|c| c.fg).or(f.fg), bg: cur.and_then(|c| c.bg).or(f.bg), ..f });
                    set_fill(wp, from, f);
                })),
            )),
            1 | 2 => {
                let fg = k == 1;
                let (title, dflt) = if fg { ("Foreground Color", (0, 0, 0)) } else { ("Background Color", (255, 255, 255)) };
                let now = cur.and_then(|f| if fg { f.fg } else { f.bg });
                Outcome::Push(super::fillsel62::color_box(
                    title,
                    now,
                    dflt,
                    Rc::new(move |wp, c| {
                        let Some(f) = cell_fill(wp) else { return };
                        let f = if fg { Fill { fg: c, ..f } } else { Fill { bg: c, ..f } };
                        set_fill(wp, from, Some(f));
                    }),
                ))
            }
            FB_OK => {
                if let Some(t) = &self.txn {
                    t.commit(wp);
                }
                Outcome::Close
            }
            _ => {
                if let Some(t) = &self.txn {
                    t.cancel(wp);
                }
                Outcome::Close
            }
        }
    }
}

impl Screen for FillBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.txn.is_none() {
            self.txn = Some(Txn::new(wp));
        }
        match i {
            Input::Func(Func::Exit) => return self.press(wp, FB_OK),
            Input::Func(Func::Cancel | Func::Esc) => return self.press(wp, FB_OK + 1),
            _ => {}
        }
        // (the colours are dim without a fill: Tab passes over them)
        let none = cell_fill(wp).is_none();
        if self.focus.key_skip(i, FB_OK + 2, |k| none && matches!(k, 1 | 2)) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let k = self.focus.at;
                self.press(wp, k)
            }
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'y' => self.press(wp, 0),
                '2' | 'c' => self.press(wp, 1),
                '3' | 'l' => self.press(wp, 2),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }

    fn ok_parent(&self) -> bool {
        true
    }
    /// (closed with the boxes over it: what its OK does)
    fn closing(&mut self, wp: &mut Wp) {
        if let Some(t) = self.txn.take() {
            t.commit(wp);
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (59, 12);
        let (x, y) = fill_xy(g, w, h);
        dlg::frame(g, x, y, w, h, "Fill Style and Color");
        let fill = cell_fill(wp);
        let mut cur = None;
        for (k, (label, value)) in [
            ("Fill St~yle...", Some(fill_name(fill))),
            ("Foreground ~Color...", fill.map(|f| super::fillsel62::color_label(f.fg, "Black"))),
            ("Background Co~lor...", fill.map(|f| super::fillsel62::color_label(f.bg, "White"))),
        ]
        .into_iter()
        .enumerate()
        {
            let row = y + 2 + 2 * k;
            // (no fill: no colours to choose)
            let dim = k > 0 && fill.is_none();
            let st = if dim { dlg::dim() } else { dlg::MN };
            g.text(x + 2, row, &format!("{}.", k + 1), st);
            let on = self.focus.is(k);
            let e = if dim { g.text_mn(x + 5, row, label, dlg::dim(), dlg::dim()) } else { dlg::label(g, x + 5, row, label, on) };
            if !dim {
                wp.hit(row, x + 2, e, HitAction::Select(k));
            }
            if on {
                cur = Some((x + 5, row));
            }
            if let Some(v) = value {
                g.text(x + 29, row, &v, VALUE);
            }
        }
        let by = y + h - 2;
        // (Graphics Mode shows the fill in a picture: not in this program)
        dlg::button_hit(wp, g, x + 2, by, "~Graphics Mode", false, None);
        let (ok, cancel) = ok_cancel(wp, g, x, w, by, self.focus.is(FB_OK + 1));
        g.cursor = cur.or(Some(if self.focus.is(FB_OK + 1) { (cancel, by) } else { (ok, by) }));
    }
}

// ----------------------------------------------------------- Table Formula

/// Table Formula: the formula of the cell, Formula Recognition at
/// Document Level, and the buttons Functions (F5), Point Mode (F4) and
/// Names (F6).  It opens typing the formula; Enter ends the typing, OK
/// puts the formula into the cell.
struct FormulaBox {
    text: Rc<RefCell<String>>,
    /// where the cursor stands in the text (characters)
    pos: Rc<Cell<usize>>,
    typing: bool,
    recog: Cell<bool>,
    /// the formula of the cell and the recognition are read when the box
    /// is first drawn or gets its first key
    loaded: Cell<bool>,
    /// the formula the cell has, marked: the first character typed takes its place
    fresh: Cell<bool>,
    /// 0 Formula, 1 Recognition, 2 Functions, 3 Point Mode, 4 Names, 5 OK, 6 Cancel
    focus: dlg::Focus,
    /// Point Mode: where the cursor was, and the cell a block started in
    point: Option<(usize, Option<(usize, usize)>)>,
}

const FM_OK: usize = 5;

pub(crate) fn formula_box() -> Box<dyn Screen> {
    Box::new(FormulaBox { text: Rc::new(RefCell::new(String::new())), pos: Rc::new(Cell::new(0)), typing: true, recog: Cell::new(false), loaded: Cell::new(false), fresh: Cell::new(false), focus: dlg::Focus::new(0), point: None })
}

impl FormulaBox {
    fn load(&self, wp: &Wp) {
        if self.loaded.replace(true) {
            return;
        }
        let e = wp.ed_ref();
        let cur = table_at(&e.doc.els, e.cursor).and_then(|t| t.locate(e.cursor).and_then(|(r, c)| crate::math::cell_formula(&e.doc.els, &t, r, c))).unwrap_or_default();
        // (6.2: the formula the cell has is marked, the cursor before it)
        self.pos.set(0);
        self.fresh.set(!cur.is_empty());
        *self.text.borrow_mut() = cur;
        self.recog.set(wp.settings.formula_recognition);
    }

    /// Put `s` into the formula where the cursor stands.
    fn insert(text: &RefCell<String>, pos: &Cell<usize>, s: &str) {
        let mut t = text.borrow_mut();
        let at = t.char_indices().nth(pos.get()).map_or(t.len(), |x| x.0);
        t.insert_str(at, s);
        pos.set(pos.get() + s.chars().count());
    }

    /// A list (Functions, Names) whose choice goes into the formula.
    fn list(&mut self, title: &str, hint: &str, rows: Vec<(String, String)>, put: Vec<String>) -> Outcome {
        self.fresh.set(false);
        self.typing = true;
        self.focus.at = 0;
        let (text, pos) = (self.text.clone(), self.pos.clone());
        let s = crate::math::pick_list(title, hint, rows, move |_wp, k| {
            if let Some(s) = put.get(k) {
                FormulaBox::insert(&text, &pos, s);
            }
            None
        });
        Outcome::Push(s)
    }

    fn ok(&mut self, wp: &mut Wp) -> Outcome {
        let f = self.text.borrow().trim().to_string();
        if !crate::math::valid_formula(&f) {
            wp.flash("ERROR: Invalid formula");
            self.typing = true;
            self.focus.at = 0;
            return Outcome::Keep;
        }
        if self.recog.get() != wp.settings.formula_recognition {
            set_recognition(wp, self.recog.get());
        }
        let had = TableEdit::with_table(wp, |e, t, r, c| crate::math::cell_formula(&e.doc.els, &t, r, c)).flatten();
        if !(f.is_empty() && had.is_none()) && had.as_deref() != Some(f.as_str()) {
            crate::math::edit_table(wp, move |els, t, r, c| crate::math::set_formula(els, t, r, c, (!f.is_empty()).then_some(f)));
        }
        wp.after_edit();
        Outcome::Close
    }

    /// Point Mode ends: the cell (or the cells) pointed at go into the
    /// formula (`take`), the cursor goes back to the cell of the formula.
    fn leave_point(&mut self, wp: &mut Wp, take: bool) {
        let Some((home, anchor)) = self.point.take() else { return };
        let here = TableEdit::with_table(wp, |_, _, r, c| (r, c));
        let e = wp.ed();
        e.block_anchor = None;
        e.cursor = home.min(e.doc.els.len());
        e.settle_kept();
        wp.after_edit();
        self.typing = true;
        self.focus.at = 0;
        let (Some((r, c)), true) = (here, take) else { return };
        let cell = |r: usize, c: usize| format!("{}{}", col_letter(c), r + 1);
        let s = match anchor.filter(|a| *a != (r, c)) {
            Some(a) => format!("{}:{}", cell(a.0.min(r), a.1.min(c)), cell(a.0.max(r), a.1.max(c))),
            None => cell(r, c),
        };
        FormulaBox::insert(&self.text, &self.pos, &s);
        self.typing = true;
        self.focus.at = 0;
    }

    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        self.load(wp);
        self.focus.at = k;
        if k != 0 {
            self.fresh.set(false);
        }
        match k {
            0 => {
                self.typing = true;
                self.pos.set(self.text.borrow().chars().count());
            }
            1 => self.recog.set(!self.recog.get()),
            2 => {
                let rows = crate::formula::FUNCS.iter().map(|f| (format!("{}({})", f.0, f.3), f.4.to_string())).collect();
                let put = crate::formula::FUNCS.iter().map(|f| format!("{}(", f.0)).collect();
                return self.list("Functions", "Enter puts the function into the formula; a letter goes to its functions", rows, put);
            }
            3 => {
                self.typing = false;
                self.point = Some((wp.ed_ref().cursor, None));
            }
            4 => {
                let names = crate::math::names(&wp.ed_ref().doc.els);
                if names.is_empty() {
                    wp.flash("No names in this document");
                    return Outcome::Keep;
                }
                let rows = names.iter().map(|n| (n.name.clone(), n.what.clone())).collect();
                let put = names.into_iter().map(|n| n.name).collect();
                return self.list("Names", "Enter puts the name into the formula", rows, put);
            }
            FM_OK => return self.ok(wp),
            _ => return Outcome::Close,
        }
        Outcome::Keep
    }
}

impl Screen for FormulaBox {
    fn kind(&self) -> crate::ui::ScreenKind {
        if self.point.is_some() { crate::ui::ScreenKind::Other } else { crate::ui::ScreenKind::Menu(0) }
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.load(wp);
        // Point Mode: the arrows go from cell to cell, Block (or F4) starts
        // a block of cells, Enter takes the cell or block, Esc returns
        if let Some((_, anchor)) = self.point {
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
                Input::Func(Func::Enter | Func::Exit) => self.leave_point(wp, true),
                Input::Func(Func::Cancel | Func::Esc) => self.leave_point(wp, false),
                _ => {}
            }
            return Outcome::Keep;
        }
        match i {
            // (6.2: F7 while the formula is typed ends the typing, as Enter)
            Input::Func(Func::Exit) if self.typing => {
                self.fresh.set(false);
                self.typing = false;
                self.focus.at = FM_OK;
                return Outcome::Keep;
            }
            Input::Func(Func::Exit) => return self.ok(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::List) => return self.press(wp, 2),
            Input::Func(Func::Indent) => return self.press(wp, 3),
            Input::Func(Func::Bold) => return self.press(wp, 4),
            _ => {}
        }
        if self.typing {
            if self.fresh.replace(false) && matches!(i, Input::Char(c) if !c.is_control()) {
                self.text.borrow_mut().clear();
                self.pos.set(0);
            }
            let n = self.text.borrow().chars().count();
            let p = self.pos.get().min(n);
            match i {
                Input::Char(c) if !c.is_control() => FormulaBox::insert(&self.text, &self.pos, &c.to_string()),
                Input::Func(Func::Backspace) if p > 0 => {
                    let mut t = self.text.borrow_mut();
                    if let Some((at, _)) = t.char_indices().nth(p - 1) {
                        t.remove(at);
                    }
                    self.pos.set(p - 1);
                }
                Input::Func(Func::Del) if p < n => {
                    let mut t = self.text.borrow_mut();
                    if let Some((at, _)) = t.char_indices().nth(p) {
                        t.remove(at);
                    }
                }
                Input::Func(Func::Left) => self.pos.set(p.saturating_sub(1)),
                Input::Func(Func::Right) => self.pos.set((p + 1).min(n)),
                Input::Func(Func::Home) => self.pos.set(0),
                Input::Func(Func::End) => self.pos.set(n),
                Input::Func(Func::Enter) => {
                    self.typing = false;
                    self.focus.at = FM_OK;
                }
                _ if dlg::focus_step(i).is_some() => {
                    self.typing = false;
                    self.focus.at = 0;
                    self.focus.key(i, FM_OK + 2);
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        if self.focus.key(i, FM_OK + 2) {
            // (Tab into the formula types in it, as in 6.2)
            if self.focus.at == 0 && dlg::is_tab(i) {
                let o = self.press(wp, 0);
                self.fresh.set(!self.text.borrow().is_empty());
                return o;
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let k = self.focus.at;
                self.press(wp, k)
            }
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'f' => self.press(wp, 0),
                '2' | 'o' => self.press(wp, 1),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.typing = false;
        self.press(wp, n)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.load(wp);
        if self.point.is_some() {
            // (the box is out of the way: the cells can be seen; the frame
            // of Table Edit says what to do, as 6.2 has it)
            let y = g.rows.saturating_sub(4);
            dlg::frame(g, 0, y, g.cols, 4, "");
            let e = wp.ed_ref();
            if let Some(t) = table_at(&e.doc.els, e.cursor) {
                let name = table_name(&e.doc.els, &t);
                if name.chars().count() + 30 < g.cols {
                    g.put(4, y, ' ', dlg::BOX);
                    let end = g.text(5, y, &name, dlg::MN);
                    g.put(end, y, ' ', dlg::BOX);
                }
            }
            g.text(2, y + 1, "Use arrow keys to define block.", dlg::BOX);
            g.text(2, y + 2, "Press Enter to exit.", dlg::BOX);
            dlg::key_button(wp, g, 40, y + 2, "Start Block", "F4", false, Some(HitAction::Input(Input::Func(Func::Indent))));
            let at = dlg::buttons(wp, g, g.cols.saturating_sub(1), y + 2, &[dlg::Btn::key("OK", true, Input::Func(Func::Enter)), dlg::Btn::key("Cancel", false, Input::Func(Func::Esc))]);
            g.cursor = Some((at[0] + 3, y + 2));
            return;
        }
        let (w, h) = (78, 11);
        let x = g.cols.saturating_sub(w + 2) / 2;
        let y = g.rows.saturating_sub(h + 1);
        dlg::frame(g, x, y, w, h, "Table Formula");
        let nums = !self.typing;
        let mut cur = None;
        dlg::inner(g, x + 13, y + 1, 62, 3, "");
        if nums {
            g.text(x + 2, y + 2, "1.", dlg::MN);
            g.text(x + 2, y + 7, "2.", dlg::MN);
        }
        let e = dlg::label(g, x + 5, y + 2, "~Formula:", nums && self.focus.is(0));
        wp.hit(y + 2, x + 2, e, HitAction::Select(0));
        // the formula, from where the cursor can be seen
        let text = self.text.borrow();
        let room = 58;
        let p = self.pos.get().min(text.chars().count());
        let first = p.saturating_sub(room - 1);
        let shown: String = text.chars().skip(first).take(room).collect();
        g.text(x + 15, y + 2, &shown, if self.typing && self.fresh.get() { dlg::SEL } else { VALUE });
        if self.typing {
            cur = Some((x + 15 + p - first, y + 2));
        } else if self.focus.is(0) {
            cur = Some((x + 5, y + 2));
        }
        let on = nums && self.focus.is(1);
        let e = check_item(g, x + 5, y + 7, self.recog.get(), "F~ormula Recognition at Document Level", on, false);
        wp.hit(y + 7, x + 2, e, HitAction::Select(1));
        if on {
            cur = Some((x + 9, y + 7));
        }
        let by = y + h - 2;
        for (k, (bx, label, key)) in [(3, "Functions...", "F5"), (22, "Point Mode...", "F4"), (42, "Names...", "F6")].into_iter().enumerate() {
            dlg::key_button(wp, g, x + bx, by, label, key, nums && self.focus.is(2 + k), Some(HitAction::Select(2 + k)));
            if nums && self.focus.is(2 + k) {
                cur = Some((x + bx + 1, by));
            }
        }
        let (ok, cancel) = ok_cancel(wp, g, x, w, by, self.focus.is(FM_OK + 1));
        if cur.is_none() {
            cur = Some(if self.focus.is(FM_OK + 1) { (cancel, by) } else { (ok, by) });
        }
        g.cursor = cur;
    }
}
