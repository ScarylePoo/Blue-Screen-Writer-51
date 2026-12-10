//! Table Edit: text attributes of cells and columns, decimal alignment,
//! fixed column width, row height and row margins — the menus of the 5.1
//! interface and the pieces of the 6.x boxes (see `tblx.rs` for what is
//! stored).

use super::tblx::*;
use super::*;
use crate::dlg;
use crate::menus::{Edit, Item};
use std::rc::Rc;

/// `bits` with `a` switched on: one position (super- or subscript) and
/// one size at a time.
pub fn with_attr(bits: u32, a: Attr) -> u32 {
    let pos = Attr::Superscript.bit() | Attr::Subscript.bit();
    let group = if a.bit() & pos != 0 {
        pos
    } else if a.bit() & size_mask() != 0 {
        size_mask() & !pos
    } else {
        0
    };
    bits & !group | a.bit()
}

/// Change the attributes of the cell (`scope` 0; with Block on of the
/// block) or of the column (1).
fn set_attrs(wp: &mut Wp, scope: usize, from: Option<(usize, usize)>, f: impl Fn(u32) -> u32) {
    if scope == 0 { cell_attrs(wp, from, |a| Some(f(a))) } else { col_attrs(wp, from, f) }
}

/// The attributes that count where the cursor is (`scope` 1: the column's).
fn cur_attrs(wp: &Wp, scope: usize) -> u32 {
    cur_info(wp).map_or(0, |(n, r, c)| if scope == 0 { n.attrs(r, c) } else { n.col(c).attrs })
}

/// 5.1: Table Edit, 2 Format, 1 Cell or 2 Column, Attributes.
pub(super) fn attributes51(scope: usize, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    // (behind the four of 5.1: the decimal alignment of the cell alone)
    let items: &[&str] = if scope == 0 { &["~Size", "~Appearance", "~Normal", "~Reset", "~Decimal Align"] } else { &["~Size", "~Appearance", "~Normal"] };
    MenuLine::new(items, move |wp, k| match k {
        0 => Some(MenuLine::new(&["Sup~rscpt", "~Subscpt", "~Fine", "S~mall", "~Large", "~Vry Large", "~Ext Large"], move |wp, n| {
            set_attrs(wp, scope, from, |b| with_attr(b, SIZES[n.min(6)]));
            None
        })
        .title62("Size") as Box<dyn Screen>),
        1 => Some(MenuLine::new(&["~Bold", "~Undln", "~Dbl Und", "~Italc", "~Outln", "Sh~adw", "Sm ~Cap", "~Redln", "~Stkout"], move |wp, n| {
            set_attrs(wp, scope, from, |b| with_attr(b, APPEARANCE[n.min(8)]));
            None
        })
        .title62("Appearance") as Box<dyn Screen>),
        2 => {
            set_attrs(wp, scope, from, |_| 0);
            None
        }
        3 => {
            // the attributes of the column again
            cell_attrs(wp, from, |_| None);
            None
        }
        _ => Some(on_off("Decimal Align", move |wp, on| pick_just(wp, 0, from, if on { 5 } else { 0 }))),
    })
    .prefix("Attributes: ")
    .title62("Attributes")
}

/// 5.1: Table Edit, 2 Format, 3 Row Height.
pub(super) fn row_height51(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let cur = |wp: &Wp| cur_info(wp).map(|(n, r, _)| n.row(r)).unwrap_or_default();
    MenuLine::new(&["Single ~Fixed", "Single ~Auto", "Multi-line Fi~xed", "Multi-line A~uto"], move |wp, k| {
        let single = k < 2;
        if k % 2 == 1 {
            change_rows(wp, from, |x| (x.single, x.height) = (single, None));
            return None;
        }
        let h = cur(wp).height.unwrap_or(400);
        Some(Prompt::new("Row Height:", &fmt_inches(h), move |wp, s| {
            let h = parse_measure(&s?)?.clamp(60, 24000);
            change_rows(wp, from, |x| (x.single, x.height) = (single, Some(h)));
            None
        }) as Box<dyn Screen>)
    })
    .prefix("Row: ")
    .title62("Row Height")
}

/// 5.1: Table Edit, 2 Format, 2 Column, Decimal Position.
pub(super) fn dec_pos51(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    MenuLine::new(&["~Digits", "Di~stance from the Right Edge"], move |wp, k| {
        let pos = cur_info(wp).map(|(n, _, c)| n.col(c).pos).unwrap_or_default();
        if k == 0 {
            let cur = if let DecPos::Digits(n) = pos { n } else { 2 };
            return Some(Prompt::new("Digits after the decimal point:", &cur.to_string(), move |wp, s| {
                let n: u8 = s?.trim().parse().ok()?;
                change_cols(wp, from, |x| x.pos = DecPos::Digits(n.min(15)));
                None
            }) as Box<dyn Screen>);
        }
        let cur = if let DecPos::Dist(d) = pos { d } else { 600 };
        Some(Prompt::new("Distance from the right edge of the cell:", &fmt_inches(cur), move |wp, s| {
            let d = parse_measure(&s?)?.clamp(0, 12000);
            change_cols(wp, from, |x| x.pos = DecPos::Dist(d));
            None
        }) as Box<dyn Screen>)
    })
    .prefix("Decimal Position: ")
    .title62("Decimal Align Position")
}

/// On / Off for a setting of the cells or the column.
pub(super) fn on_off(label: &str, f: impl Fn(&mut Wp, bool) + 'static) -> Box<dyn Screen> {
    MenuLine::new(&["~On", "O~ff"], move |wp, k| {
        f(wp, k == 0);
        None
    })
    .prefix(&format!("{label}: "))
    .title62(label)
}

// ------------------------------------------------------------ 6.x boxes

/// A list of check boxes (Appearance, Size): a digit or a letter marks
/// and unmarks, Enter or F7 closes.
struct Checks {
    title: &'static str,
    names: &'static [&'static str],
    attrs: &'static [Attr],
    scope: usize,
    from: Option<(usize, usize)>,
    /// the focus: the check boxes, then OK
    focus: dlg::Focus,
}

impl Checks {
    fn new(title: &'static str, names: &'static [&'static str], attrs: &'static [Attr], scope: usize, from: Option<(usize, usize)>) -> Checks {
        Checks { title, names, attrs, scope, from, focus: dlg::Focus::new(names.len()) }
    }
}

impl Screen for Checks {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab and the arrows move the focus; Enter or Space on a check box ticks it
        if self.focus.key(i, self.names.len() + 1) {
            return Outcome::Keep;
        }
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            if self.focus.at < self.names.len() {
                return self.input(wp, &Input::Char(char::from_digit(self.focus.at as u32 + 1, 10).unwrap_or('0')));
            }
            return Outcome::Close;
        }
        match i {
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                let k = match c.to_digit(10) {
                    Some(d) if d >= 1 => Some(d as usize - 1),
                    _ => self.names.iter().position(|n| n.chars().next().is_some_and(|f| f.to_ascii_lowercase() == c)),
                };
                if let Some(a) = k.and_then(|k| self.attrs.get(k)).copied() {
                    let on = cur_attrs(wp, self.scope) & a.bit() != 0;
                    set_attrs(wp, self.scope, self.from, |b| if on { b & !a.bit() } else { with_attr(b, a) });
                }
                Outcome::Keep
            }
            Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (30.min(g.cols), (self.names.len() + 4).min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, self.title);
        let bits = cur_attrs(wp, self.scope);
        for (k, (name, a)) in self.names.iter().zip(self.attrs).enumerate() {
            if y + 1 + k + 2 >= y + h {
                break;
            }
            let key = char::from_digit(k as u32 + 1, 10).unwrap_or('0');
            let label = format!("[{}] {name}", if bits & a.bit() != 0 { 'X' } else { ' ' });
            dlg::choice(wp, g, x + 3, y + 1 + k, key, &label, false);
            if self.focus.is(k) {
                dlg::label(g, x + 6, y + 1 + k, &label, true);
            }
        }
        dlg::button(wp, g, x + w - 9, y + h - 2, "OK", true, Input::Func(Func::Exit));
        g.cursor = Some(if self.focus.at < self.names.len() { (x + 6, y + 1 + self.focus.at) } else { (x + w - 8, y + h - 2) });
    }
}

/// The names of the attributes of `set` that are on (`None`: none).
fn names_of(bits: u32, set: &[Attr], names: &[&str]) -> String {
    let v: Vec<&str> = set.iter().zip(names).filter(|(a, _)| bits & a.bit() != 0).map(|(_, n)| *n).collect();
    if v.is_empty() { "None".into() } else { v.join(", ") }
}

/// 1 Appearance, 2 Size, 3 Normal of Cell Format (`scope` 0) and Column
/// Format (1).
pub(super) fn attr_items(scope: usize, from: Option<(usize, usize)>) -> Vec<Item> {
    vec![
        Item {
            key: '1',
            labels: vec!["~Appearance..."],
            value: Rc::new(move |wp| vec![names_of(cur_attrs(wp, scope), &APPEARANCE, &APPEARANCE_NAMES)]),
            edit: Edit::Sub(Rc::new(move |_| Box::new(Checks::new("Appearance", &APPEARANCE_NAMES, &APPEARANCE, scope, from)))),
        },
        Item {
            key: '2',
            labels: vec!["~Size..."],
            value: Rc::new(move |wp| vec![names_of(cur_attrs(wp, scope), &SIZES, &SIZE_NAMES)]),
            edit: Edit::Sub(Rc::new(move |_| Box::new(Checks::new("Size", &SIZE_NAMES, &SIZES, scope, from)))),
        },
        Item {
            key: '3',
            labels: vec!["~Normal"],
            value: Rc::new(move |wp| vec![(if cur_attrs(wp, scope) == 0 { "Yes" } else { "No" }).to_string()]),
            edit: Edit::YesNo(Rc::new(move |wp, y| {
                if y {
                    set_attrs(wp, scope, from, |_| 0);
                }
            })),
        },
    ]
}

/// 7 Use Column of Cell Format: the cell takes the attributes, the
/// decimal alignment or the number type of its column again.
pub(super) fn use_column_item(from: Option<(usize, usize)>) -> Item {
    Item {
        key: '7',
        labels: vec!["~Use Column"],
        value: Rc::new(|wp| {
            let own = cur_info(wp).map(|(n, r, c)| n.cell(r, c)).unwrap_or_default();
            vec![(if own.attrs.is_none() { "Attributes" } else { "Own Attributes" }).to_string()]
        }),
        edit: Edit::Choice(
            vec!["Attributes", "Decimal Alignment", "Number Type"],
            Rc::new(move |wp, k| match k {
                0 => cell_attrs(wp, from, |_| None),
                1 => cell_dec(wp, from, None),
                _ => change_num(wp, NumScope::Cell, from, |_| None),
            }),
        ),
    }
}

/// 5 Decimal Align Position and 9 Fixed Width of Column Format.
pub(super) fn column_items(from: Option<(usize, usize)>) -> Vec<Item> {
    let col = |wp: &Wp| cur_info(wp).map(|(n, _, c)| n.col(c)).unwrap_or_default();
    vec![
        Item {
            key: '5',
            labels: vec!["~Decimal Align Position", "   Digits", "   Distance (from Right of Cell)"],
            value: Rc::new(move |wp| match col(wp).pos {
                DecPos::Digits(n) => vec![String::new(), n.to_string(), String::new()],
                DecPos::Dist(d) => vec![String::new(), String::new(), fmt_inches(d)],
            }),
            edit: Edit::Fields(Rc::new(move |wp, vals| {
                let was = col(wp).pos;
                let digits = vals.get(1).and_then(|s| s.trim().parse::<u8>().ok()).map(|n| DecPos::Digits(n.min(15)));
                let dist = vals.get(2).filter(|s| !s.trim().is_empty()).and_then(|s| parse_measure(s)).map(|d| DecPos::Dist(d.clamp(0, 12000)));
                // (the one that was typed; a distance that was there before is not typed again)
                let new = match (digits, dist, was) {
                    (Some(d), Some(_), DecPos::Dist(_)) if vals.get(1).is_some_and(|s| !s.trim().is_empty()) => d,
                    (_, Some(s), _) => s,
                    (Some(d), None, _) => d,
                    _ => was,
                };
                change_cols(wp, from, |x| x.pos = new);
            })),
        },
        Item {
            key: '9',
            labels: vec!["Fi~xed Width"],
            value: Rc::new(move |wp| vec![(if col(wp).fixed { "Yes" } else { "No" }).to_string()]),
            edit: Edit::YesNo(Rc::new(move |wp, y| change_cols(wp, from, |x| x.fixed = y))),
        },
        Item {
            key: 'Z',
            labels: vec!["Si~ze Column to Fit"],
            value: Rc::new(|_| vec![String::new()]),
            edit: Edit::YesNo(Rc::new(|wp, y| {
                if y {
                    set_width(wp, fit_width);
                }
            })),
        },
    ]
}

/// Is the cell of the cursor (`scope` 0) or its column decimal aligned?
pub(super) fn cur_dec(wp: &Wp, scope: usize) -> bool {
    cur_info(wp).is_some_and(|(n, r, c)| if scope == 0 { n.dec(r, c).is_some() } else { n.col(c).dec })
}

/// Justification of a cell, a column or the table chosen in a 6.x box
/// (`k`: Left, Center, Right, Full, Full All Lines, Decimal Align).
pub(super) fn pick_just(wp: &mut Wp, scope: usize, from: Option<(usize, usize)>, k: usize) {
    const JUST: [Justify; 5] = [Justify::Left, Justify::Center, Justify::Right, Justify::Full, Justify::FullAll];
    let dec = k >= 5;
    match scope {
        0 => {
            // (a cell of a decimal aligned column says that it is not)
            let col_dec = cur_info(wp).is_some_and(|(n, _, c)| n.col(c).dec);
            cell_dec(wp, from, if dec { Some(true) } else if col_dec { Some(false) } else { None });
        }
        1 => col_dec(wp, from, dec),
        _ => {}
    }
    if !dec {
        justify_cells(wp, scope, JUST[k.min(4)]);
    }
}

/// Row Format of 6.x: margins, height, lines of text and the header rows.
struct RowBox {
    from: Option<(usize, usize)>,
    /// top, bottom, fixed height, header rows — as typed
    vals: [String; 4],
    fixed: bool,
    single: bool,
    /// the field being typed
    typing: Option<usize>,
    /// the focus: 0 to 6 the items 1 to 7, 7 OK, 8 Cancel
    focus: dlg::Focus,
}

/// The place of OK in the Row Format box.
const ROW_OK: usize = 7;

pub(super) fn row_box(wp: &Wp, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let (row, pad, hdr) = table_at(&e.doc.els, e.cursor)
        .and_then(|t| {
            let (r, _) = t.locate(e.cursor)?;
            let o = opt_at(&e.doc.els, t.def);
            Some((Info::of(&e.doc.els, &t).row(r), [o.pad[2], o.pad[3]], o.header_rows))
        })
        .unwrap_or_default();
    let mar = row.mar.unwrap_or(pad);
    Box::new(RowBox { from, vals: [fmt_inches(mar[0]), fmt_inches(mar[1]), row.height.map(fmt_inches).unwrap_or_default(), hdr.to_string()], fixed: row.height.is_some(), single: row.single, typing: None, focus: dlg::Focus::new(ROW_OK) })
}

impl RowBox {
    /// The end of the typing (a fixed height that is none: Auto).
    fn stop_typing(&mut self) {
        if self.typing.take() == Some(2) && parse_measure(&self.vals[2]).is_none_or(|h| h <= 0) {
            (self.fixed, self.vals[2]) = (false, String::new());
        }
    }

    fn apply(&self, wp: &mut Wp) {
        let pad = cur_opt(wp);
        let mar = [parse_measure(&self.vals[0]).unwrap_or(pad.pad[2]).clamp(0, 1200), parse_measure(&self.vals[1]).unwrap_or(pad.pad[3]).clamp(0, 1200)];
        let height = if self.fixed { parse_measure(&self.vals[2]).map(|h| h.clamp(60, 24000)) } else { None };
        let single = self.single;
        // (margins that are those of the table are not stored with the row)
        let mar = (mar != [pad.pad[2], pad.pad[3]]).then_some(mar);
        change_rows(wp, self.from, |x| *x = RowX { height, single, mar });
        if let Ok(n) = self.vals[3].trim().parse::<u16>() {
            if let Some(rows) = TableEdit::with_table(wp, |_, t, _, _| t.rows.len()) {
                change_opt(wp, |o| o.header_rows = n.min(rows as u16));
            }
        }
        wp.after_edit();
    }
}

impl Screen for RowBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab and the arrows end the typing and move the focus; Enter ends
        // the typing (once more: OK); Enter or Space acts on the place
        if dlg::focus_step(i).is_some() {
            self.stop_typing();
            self.focus.key(i, ROW_OK + 2);
            return Outcome::Keep;
        }
        if self.typing.is_some() && *i == Input::Func(Func::Enter) {
            self.focus.at = ROW_OK;
        } else if self.typing.is_none() && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at != ROW_OK {
            if self.focus.at > ROW_OK {
                return Outcome::Close;
            }
            return self.input(wp, &Input::Char(char::from_digit(self.focus.at as u32 + 1, 10).unwrap_or('0')));
        }
        if let Some(k) = self.typing {
            match i {
                Input::Char(c) if self.vals[k].chars().count() < 8 => self.vals[k].push(*c),
                Input::Func(Func::Backspace) => {
                    self.vals[k].pop();
                }
                Input::Func(Func::Enter | Func::Exit | Func::Tab | Func::Cancel | Func::Esc) => self.stop_typing(),
                _ => {}
            }
            return Outcome::Keep;
        }
        let edit = |s: &mut Self, k: usize| {
            s.typing = Some(k);
            s.vals[k].clear();
        };
        match i {
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 't' => edit(self, 0),
                '2' | 'b' => edit(self, 1),
                '3' | 'f' => {
                    self.fixed = true;
                    edit(self, 2);
                }
                '4' | 'a' => (self.fixed, self.vals[2]) = (false, String::new()),
                '5' | 's' => self.single = true,
                '6' | 'm' => self.single = false,
                '7' | 'h' => edit(self, 3),
                _ => {}
            },
            Input::Func(Func::Enter | Func::Exit) => {
                self.apply(wp);
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (36.min(g.cols), 19.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, if self.from.is_some() { "Row Format: Block" } else { "Row Format" });
        let mark = |on: bool| if on { "(•)" } else { "( )" };
        let mut cur = None;
        let at = self.focus.at;
        g.text(x + 2, y + 2, "Row Margins", dlg::BOX);
        for (k, (row, key, label)) in [(3, '1', "~Top:"), (4, '2', "~Bottom:")].into_iter().enumerate() {
            dlg::choice(wp, g, x + 4, y + row, key, label, false);
            let e = g.text(x + 20, y + row, &self.vals[k], dlg::BOX);
            if self.typing == Some(k) {
                cur = Some((e, y + row));
            }
        }
        g.text(x + 2, y + 6, "Row Height", dlg::BOX);
        let c = dlg::choice(wp, g, x + 4, y + 7, '3', &format!("{} ~Fixed:", mark(self.fixed)), false);
        let e = g.text(c.max(x + 20), y + 7, &self.vals[2], dlg::BOX);
        if self.typing == Some(2) {
            cur = Some((e, y + 7));
        }
        dlg::choice(wp, g, x + 4, y + 8, '4', &format!("{} ~Auto", mark(!self.fixed)), false);
        g.text(x + 2, y + 10, "Lines of Text", dlg::BOX);
        dlg::choice(wp, g, x + 4, y + 11, '5', &format!("{} ~Single", mark(self.single)), false);
        dlg::choice(wp, g, x + 4, y + 12, '6', &format!("{} ~Multiple", mark(!self.single)), false);
        let c = dlg::choice(wp, g, x + 4, y + 14, '7', "~Header Rows:", false);
        let e = g.text(c + 1, y + 14, &self.vals[3], dlg::BOX);
        if self.typing == Some(3) {
            cur = Some((e, y + 14));
        }
        // (the item with the focus: its label in reverse)
        if at < ROW_OK && self.typing.is_none() {
            let rows = [3, 4, 7, 8, 11, 12, 14];
            let labels = [
                "~Top:".to_string(),
                "~Bottom:".to_string(),
                format!("{} ~Fixed:", mark(self.fixed)),
                format!("{} ~Auto", mark(!self.fixed)),
                format!("{} ~Single", mark(self.single)),
                format!("{} ~Multiple", mark(!self.single)),
                "~Header Rows:".to_string(),
            ];
            dlg::label(g, x + 7, y + rows[at], &labels[at], true);
            cur = Some((x + 7, y + rows[at]));
        }
        let b = dlg::button(wp, g, x + w - 20, y + h - 2, "OK", at != ROW_OK + 1, Input::Func(Func::Exit));
        dlg::button(wp, g, b + 2, y + h - 2, "Cancel", at == ROW_OK + 1, Input::Func(Func::Cancel));
        g.cursor = cur.or(Some(if at > ROW_OK { (b + 3, y + h - 2) } else { (x + w - 19, y + h - 2) }));
    }
}
