//! The look of a whole table (6.x: Table Lines, Entire Table): its
//! default line, the border around it and its fill.  The model is
//! `tables::tblx::TableX` (the code `[Tbl Look]` in one cell of the
//! table); layout.rs gives the lines without a setting of their own the
//! default line, the outer lines the border, and the cells without a
//! fill of their own the fill.  Here: reading and changing it for the
//! table of the cursor, and the screens.
//!
//! * 6.2 interface: Table Edit, 6 Lines/Fill, 1 Default Line and
//!   2 Border/Fill.
//! * 5.1 interface (an extra): Table Edit, 6 Options, L Default Line and
//!   B Border/Fill.

use crate::linefill::{Deco, Fill, Pen};
use crate::menus::{Edit, Item};
use crate::tables::tblx::{self, TableX};
use crate::ui::{Screen, Wp};
use std::rc::Rc;

/// The table-wide look of the table the cursor is in.
pub fn current(wp: &Wp) -> TableX {
    let e = wp.ed_ref();
    crate::tables::table_at(&e.doc.els, e.cursor).map(|t| tblx::Info::of(&e.doc.els, &t).table).unwrap_or_default()
}

/// Change it (the cursor stays where it is in the text).
pub fn change(wp: &mut Wp, f: impl FnOnce(&mut TableX)) {
    let e = wp.ed();
    let Some(t) = crate::tables::table_at(&e.doc.els, e.cursor) else { return };
    let old = tblx::Info::of(&e.doc.els, &t).table;
    let mut new = old;
    f(&mut new);
    if new == old {
        return;
    }
    e.snapshot();
    let before = e.doc.els.len();
    tblx::write_table(&mut e.doc.els, t.def, new);
    // (the code stands at the start of the first cell, in front of every
    // place the cursor can be in the table)
    e.cursor = (e.cursor + e.doc.els.len()).saturating_sub(before);
    e.modified = true;
    e.relayout();
    wp.after_edit();
}

/// The border as the screens show it: what is set, or the double line a
/// table has by itself; the fill with it.
fn shown_border(x: &TableX) -> Deco {
    Deco { fill: x.fill.unwrap_or_default(), ..x.border.copied().unwrap_or(Deco::plain(crate::linefill::DOUBLE, 0)) }
}

/// Default Line: the style and colour of every line inside the table
/// that has none of its own.
pub fn default_line_screen(wp: &Wp) -> Box<dyn Screen> {
    let cur = current(wp).line.unwrap_or_default();
    crate::linefill::pen_screen(wp, "Default Table Lines", cur, Rc::new(|wp, p| change(wp, |x| x.line = (p != Pen::default()).then_some(p))))
}

/// Border/Fill: 1 the border style around the table, 2 the fill of the
/// table, 3 Customize (each side its own line and colour).
pub fn border_fill_screen(wp: &Wp) -> Box<dyn Screen> {
    let cur = shown_border(&current(wp));
    crate::linefill::border_fill_screen(wp, "Table Border/Fill", cur, Rc::new(|wp, d| {
        change(wp, |x| {
            let border = Deco { fill: Fill::default(), ..d };
            x.border = (border != Deco::plain(crate::linefill::DOUBLE, 0)).then(|| crate::linefill::intern(border));
            x.fill = (!d.fill.is_none()).then_some(d.fill);
        })
    }))
}

/// The two choices for the Table Options screen of the 5.1 interface.
pub fn option_items() -> Vec<Item> {
    vec![
        Item {
            key: 'L',
            labels: vec!["Default ~Line of the Table"],
            value: Rc::new(|wp| vec![crate::linefill::pen_name(&wp.ed_ref().doc, current(wp).line.unwrap_or_default())]),
            edit: Edit::Sub(Rc::new(|wp| default_line_screen(wp))),
        },
        Item {
            key: 'B',
            labels: vec!["~Border/Fill of the Table"],
            value: Rc::new(|wp| vec![crate::linefill::deco_text_in(&wp.ed_ref().doc.line_defs, &shown_border(&current(wp)))]),
            edit: Edit::Sub(Rc::new(|wp| border_fill_screen(wp))),
        },
    ]
}
