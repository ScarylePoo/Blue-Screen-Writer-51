//! Table Edit: text attributes of cells and columns, decimal alignment,
//! fixed column width, row height and row margins — the menus of the 5.1
//! interface and the pieces of the 6.x boxes (see `tblx.rs` for what is
//! stored).

use super::tblx::*;
use super::*;
use crate::dlg;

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

/// The attributes of the cell (`scope` 0; with Block on of the block) or
/// of the column (1), the 5.1 way: a cell's attributes start from its own
/// (Normal when it has none), not from its column's.
fn set_attrs51(wp: &mut Wp, scope: usize, from: Option<(usize, usize)>, f: impl Fn(u32) -> u32) {
    if scope == 0 { cell_attrs51(wp, from, f) } else { col_attrs(wp, from, f) }
}

/// 5.1: Table Edit, 2 Format, 1 Cell or 2 Column, Attributes.
pub(super) fn attributes51(scope: usize, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let items: &[&str] = if scope == 0 { &["~Size", "~Appearance", "~Normal", "~Reset"] } else { &["~Size", "~Appearance", "~Normal"] };
    MenuLine::new(items, move |wp, k| match k {
        0 => Some(MenuLine::new(&[crate::dlg::by_ui("Su~prscpt", "Sup~rscpt"), crate::dlg::by_ui("Su~bscpt", "~Subscpt"), "~Fine", crate::dlg::by_ui("~Small", "S~mall"), "~Large", "~Vry Large", "~Ext Large"], move |wp, n| {
            set_attrs51(wp, scope, from, |b| with_attr(b, SIZES[n.min(6)]));
            None
        })
        .title62("Size") as Box<dyn Screen>),
        1 => Some(MenuLine::new(&["~Bold", "~Undln", "~Dbl Und", "~Italc", "~Outln", "Sh~adw", "Sm ~Cap", "~Redln", "~Stkout"], move |wp, n| {
            set_attrs51(wp, scope, from, |b| with_attr(b, APPEARANCE[n.min(8)]));
            None
        })
        .title62("Appearance") as Box<dyn Screen>),
        2 => {
            set_attrs51(wp, scope, from, |_| 0);
            None
        }
        _ => {
            // the attributes of the column again
            cell_attrs(wp, from, |_| None);
            None
        }
    })
    .title62("Attributes")
}

/// 5.1: Table Edit, 2 Format: Cell, Column, Row Height, arranged as the
/// real 5.1 has them (measured, round 2.0.14); what 6.x has besides comes
/// behind its choices.
pub(super) fn format51(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    MenuLine::new(&["~Cell", "Co~lumn", "~Row Height"], move |wp, k| match k {
        0 => Some(cell51(wp, from)),
        1 => Some(column51(wp, from)),
        _ => Some(row_height51(from)),
    })
    .prefix("Format: ")
}

fn cell51(wp: &Wp, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    MenuLine::new(&["~Type", "~Attributes", "~Justify", "~Vertical Alignment", "~Lock", "~Number Type"], move |_wp, k| {
        Some(match k {
            // (a Text cell counts for nothing in the math of the table:
            // what 6.x calls Ignore When Calculating)
            0 => MenuLine::new(&["~Numeric", "~Text"], move |wp, k| {
                change_cell_opt(wp, from, |o| o.ignore = k == 1);
                None
            })
            .prefix("Cell Type: ")
            .default_choice("1") as Box<dyn Screen>,
            1 => attributes51(0, from),
            2 => justify51(0, from),
            3 => MenuLine::new(&["~Top", "~Bottom", "~Center"], move |wp, k| {
                change_cell_opt(wp, from, |o| o.valign = [VAlign::Top, VAlign::Bottom, VAlign::Center][k.min(2)]);
                None
            })
            .prefix("Vertical Alignment: ")
            .default_choice("1"),
            4 => on_off("Lock", move |wp, on| change_cell_opt(wp, from, |o| o.lock = on)),
            _ => num_type_screen(NumScope::Cell, from),
        })
    })
    .prefix("Cell: ")
    .above(state51(wp))
}

fn column51(wp: &Wp, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let width = |wp: &Wp| {
        let e = wp.ed_ref();
        let t = table_at(&e.doc.els, e.cursor)?;
        let (_, c) = t.locate(e.cursor)?;
        t.cols.get(c).copied()
    };
    let width = width(wp).unwrap_or(1200);
    MenuLine::new(&["~Width", "~Attributes", "~Justify", "# ~Digits", "~Number Type", "Fi~xed Width", "Decimal Di~stance"], move |wp, k| {
        let pos = cur_info(wp).map(|(n, _, c)| n.col(c).pos).unwrap_or_default();
        Some(match k {
            0 => Prompt::new("Column width:", &fmt_inches(width), move |wp, s| {
                let w = parse_measure(&s?).filter(|w| *w > 0)?;
                set_widths(wp, from, w);
                None
            }) as Box<dyn Screen>,
            1 => attributes51(1, from),
            2 => justify51(1, from),
            3 => {
                let cur = if let DecPos::Digits(n) = pos { n } else { 2 };
                Prompt::new("Number of decimal places (0-15):", &cur.to_string(), move |wp, s| {
                    let n: u8 = s?.trim().parse().ok()?;
                    change_cols(wp, from, |x| x.pos = DecPos::Digits(n.min(15)));
                    None
                })
            }
            4 => num_type_screen(NumScope::Column, from),
            5 => on_off("Fixed Width", move |wp, on| change_cols(wp, from, |x| x.fixed = on)),
            _ => {
                let cur = if let DecPos::Dist(d) = pos { d } else { 600 };
                Prompt::new("Distance of the decimal point from the right edge of the cell:", &fmt_inches(cur), move |wp, s| {
                    let d = parse_measure(&s?)?.clamp(0, 12000);
                    change_cols(wp, from, |x| x.pos = DecPos::Dist(d));
                    None
                })
            }
        })
    })
    .prefix("Column: ")
    .above(state51(wp))
}

/// Justify of a cell or a column; Reset: the cell as its column again.
fn justify51(scope: usize, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let items: &[&str] = &["~Left", "~Center", "~Right", "~Full", "~Decimal Align", "Re~set"];
    MenuLine::new(&items[..6 - scope], move |wp, k| {
        match k {
            // (a justification ends the decimal alignment)
            0..=3 if cur_dec(wp, scope) || from.is_some() => pick_just(wp, scope, from, k),
            0..=3 => justify_cells(wp, scope, from, [Justify::Left, Justify::Center, Justify::Right, Justify::Full][k]),
            4 => pick_just(wp, scope, from, 5),
            _ => reset_just(wp, from),
        }
        None
    })
    .prefix("Justification: ")
    .default_choice("1")
}

/// The cells with the justification of their columns again.
fn reset_just(wp: &mut Wp, from: Option<(usize, usize)>) {
    let Some((_, r, c)) = cur_info(wp) else { return };
    let at = from.unwrap_or((r, c));
    for cc in at.1.min(c)..=at.1.max(c) {
        // (each column has one of its own)
        let go = |wp: &mut Wp, r: usize, c: usize| {
            TableEdit::with_table(wp, |e, t, _, _| goto_cell(e, &t, r, c));
        };
        go(wp, r, cc);
        let j = TableEdit::with_table(wp, |e, t, _, _| Info::of(&e.doc.els, &t).col(cc).just.unwrap_or(e.format_state_at(t.def).just)).unwrap_or(Justify::Left);
        justify_cells(wp, 0, Some((at.0, cc)), j);
        cell_dec(wp, Some((at.0, cc)), None);
        go(wp, r, c);
    }
}

/// The line 5.1 shows above the menu while Format is open: how the cell
/// and the column of the cursor are set.
pub(super) fn state51(wp: &Wp) -> Option<String> {
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor)?;
    let (n, r, c) = cur_info(wp)?;
    let just = |j: Justify, dec: bool| match j {
        _ if dec => "Dec Algn",
        Justify::Left => "Left",
        Justify::Center => "Center",
        Justify::Right => "Right",
        Justify::Full | Justify::FullAll => "Full",
    };
    let attrs = |a: u32| if a == 0 { "Normal".to_string() } else { attr_names(a) };
    let (a, b) = t.cell_range(&e.doc.els, r, c);
    let cell = e.format_state_at(a + table_move::lead(&e.doc.els[a..b])).just;
    let col = n.col(c);
    let valign = match crate::math::cell_opt(&e.doc.els, &t, r, c).valign {
        VAlign::Top => "Top",
        VAlign::Center => "Center",
        VAlign::Bottom => "Bottom",
    };
    let left = format!("Cell: {valign};{};{}", just(cell, n.dec(r, c).is_some()), attrs(n.attrs(r, c)));
    let right = format!("Col: {};{};{}", fmt_inches(*t.cols.get(c)?), just(col.just.unwrap_or(e.format_state_at(t.def).just), col.dec), attrs(col.attrs));
    Some(format!("{left:<44}{right}"))
}

/// 5.1: Table Edit, 2 Format, 3 Row Height.
pub(super) fn row_height51(from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let cur = |wp: &Wp| cur_info(wp).map(|(n, r, _)| n.row(r)).unwrap_or_default();
    MenuLine::new(&["~Fixed", "Au~to", "Fi~xed", "~Auto"], move |wp, k| {
        let single = k < 2;
        if k % 2 == 1 {
            change_rows(wp, from, |x| (x.single, x.height) = (single, None));
            return None;
        }
        // (the row's height as it stands, as 5.1 offers it; 5.1 takes any
        // height above 0, even one lower than the line and spacing of the
        // row, and ignores 0: measured)
        let h = cur(wp).height.or_else(|| laid_out_height(wp)).unwrap_or(368);
        Some(Prompt::new("Enter fixed height for row:", &crate::doc::fmt_inches_fine(h), move |wp, s| {
            let h = parse_measure(&s?)?;
            if h <= 0 {
                return None;
            }
            let h = h.min(24000);
            change_rows(wp, from, |x| (x.single, x.height) = (single, Some(h)));
            None
        }) as Box<dyn Screen>)
    })
    .prefix("Row Height -- Single line: ")
    .word_before(2, "Multi-line:")
    .default_choice("4")
}

/// The height of the cursor's row as laid out (`Layout::row_height`).
fn laid_out_height(wp: &Wp) -> Option<i32> {
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor)?;
    let (r, _) = t.locate(e.cursor)?;
    // (which of the document's tables this is)
    let ti = e.doc.els[..t.def.min(e.doc.els.len())].iter().filter(|el| matches!(el, El::Code(Code::TblDef { .. }))).count();
    e.layout.tables.get(ti).filter(|g| g.x.len() == t.cols.len() + 1)?;
    e.layout.row_height(ti, r)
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
        justify_cells(wp, scope, from, JUST[k.min(4)]);
    }
}

/// Row Format of 6.x: margins, height, lines of text and the header rows.
struct RowBox {
    from: Option<(usize, usize)>,
    /// top, bottom, fixed height — as typed
    vals: [String; 3],
    fixed: bool,
    single: bool,
    /// Header Row: the row (with Block on: the rows) repeated at the top
    /// of every page, and what it was; the rows of the cursor or block
    header: bool,
    was_header: bool,
    rows: (usize, usize),
    /// the field being typed
    typing: Option<usize>,
    /// the focus: 0 to 6 the items 1 to 7, 7 OK, 8 Cancel
    focus: dlg::Focus,
}

/// The place of OK in the Row Format box.
const ROW_OK: usize = 7;

pub(super) fn row_box(wp: &Wp, from: Option<(usize, usize)>) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let (row, pad, hdr, r) = table_at(&e.doc.els, e.cursor)
        .and_then(|t| {
            let (r, _) = t.locate(e.cursor)?;
            let o = opt_at(&e.doc.els, t.def);
            Some((Info::of(&e.doc.els, &t).row(r), [o.pad[2], o.pad[3]], o.header_rows, r))
        })
        .unwrap_or_default();
    let mar = row.mar.unwrap_or(pad);
    let rows = from.map_or((r, r), |b| (b.0.min(r), b.0.max(r)));
    // (the header rows are the first rows of the table: the row is one
    // when it is among them)
    let header = rows.0 < hdr as usize;
    Box::new(RowBox { from, vals: [fmt_inches(mar[0]), fmt_inches(mar[1]), row.height.map(fmt_inches).unwrap_or_default()], fixed: row.height.is_some(), single: row.single, header, was_header: header, rows, typing: None, focus: dlg::Focus::new(ROW_OK) })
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
        // (the row and its header are one step for Undo)
        let txn = super::tblbox::Txn::new(wp);
        change_rows(wp, self.from, |x| *x = RowX { height, single, mar });
        // a header row makes the rows above it header rows too; one that
        // is no longer a header row, those below it
        if self.header != self.was_header {
            if let Some(rows) = TableEdit::with_table(wp, |_, t, _, _| t.rows.len()) {
                let n = if self.header { self.rows.1 + 1 } else { self.rows.0 };
                change_opt(wp, |o| o.header_rows = n.min(rows) as u16);
            }
        }
        txn.commit(wp);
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
                '7' | 'h' => self.header = !self.header,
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
        let check = |on: bool| if on { "[X]" } else { "[ ]" };
        dlg::choice(wp, g, x + 4, y + 14, '7', &format!("{} ~Header Row", check(self.header)), false);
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
                format!("{} ~Header Row", check(self.header)),
            ];
            dlg::label(g, x + 7, y + rows[at], &labels[at], true);
            cur = Some((x + 7, y + rows[at]));
        }
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, at != ROW_OK + 1, at == ROW_OK + 1, Input::Func(Func::Exit)) + 8;
        g.cursor = cur.or(Some(if at > ROW_OK { (b + 3, y + h - 2) } else { (x + w - 19, y + h - 2) }));
    }
}
