//! The Font dialog box of the 6.x interface (Ctrl-F8), laid out as 6.2's:
//! the font and its size in drop-down lists, appearance as check boxes,
//! relative size and position as radio buttons, the underlining of spaces
//! and tabs, the font that results, all applied at once with OK.  It
//! makes the same codes as the 5.1 menus (Base Font, the attributes,
//! Format: Other, Underline).

use crate::dlg::{self, BOX, MN, SEL};
use crate::doc::{Attr, Code, El, FontSpec};
use crate::fmt::Fmt;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::Cell;
use std::rc::Rc;

// (the order of the columns of 6.2: Bold, Underline, Dbl Undline in the first)
const APPEAR: [(&str, Attr); 9] = [
    ("~Bold", Attr::Bold),
    ("~Underline", Attr::Underline),
    ("~Dbl Undline", Attr::DblUnderline),
    ("~Italics", Attr::Italic),
    ("~Outline", Attr::Outline),
    ("Sh~adow", Attr::Shadow),
    ("Small ~Caps", Attr::SmallCaps),
    ("~Redline", Attr::Redline),
    ("~Strikeout", Attr::Strikeout),
];
const SIZES: [(&str, Option<Attr>); 6] = [
    ("~Normal", None),
    ("~Fine", Some(Attr::Fine)),
    ("~Small", Some(Attr::Small)),
    ("~Large", Some(Attr::Large)),
    ("~Very Large", Some(Attr::VeryLarge)),
    ("~Extra Large", Some(Attr::ExtraLarge)),
];
const POS: [(&str, Option<Attr>); 3] = [("~Normal", None), ("~Superscript", Some(Attr::Superscript)), ("Su~bscript", Some(Attr::Subscript))];
const UNDER: [&str; 2] = ["~Spaces", "~Tabs"];

/// The sizes the Size list offers, in points; any other can be typed.
const POINTS: [u32; 22] = [6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 22, 24, 28, 32, 36, 40, 48, 56, 64, 72];

/// Clicks arrive as these characters (never typed: private use area):
/// group * 100 + item; the buttons Normal and Color... behind them, then
/// the titles of the four groups, the two lists and Cancel.
const HIT: u32 = 0xE600;
const HIT_NORMAL: u32 = HIT + 400;
const HIT_COLOR: u32 = HIT + 401;
const HIT_TITLE: u32 = HIT + 410;
const HIT_FONT: u32 = HIT + 420;
const HIT_SIZE: u32 = HIT + 421;
const HIT_CANCEL: u32 = HIT + 422;
/// While a list or the Size field is open: a click outside it, on the
/// arrows of its scroll bar or on the bar above or below them, on the
/// arrow of the Size field (its list).
const HIT_OUTSIDE: u32 = HIT + 423;
const HIT_UP: u32 = HIT + 424;
const HIT_DOWN: u32 = HIT + 425;
const HIT_PGUP: u32 = HIT + 426;
const HIT_PGDN: u32 = HIT + 427;
const HIT_SIZE_LIST: u32 = HIT + 428;
const HIT_END: u32 = HIT + 429;

/// The items of each group in a column, as 6.2 sets them.
const PER_COL: [usize; 4] = [3, 2, 3, 2];

fn hit(n: u32) -> Input {
    Input::Char(char::from_u32(n).unwrap_or(' '))
}

/// A size in points as the box shows it: `12pt`, `10.5pt`.
fn points(cpt: u32) -> String {
    if cpt % 100 == 0 { format!("{}pt", cpt / 100) } else { format!("{}pt", cpt as f64 / 100.0) }
}

/// A size as 6.2 shows it in the Size field and Resulting Font: the
/// whole points right-aligned in two columns (` 8pt`, `12pt`, `10.5pt`).
pub(crate) fn shown_points(cpt: u32) -> String {
    let p = points(cpt);
    if p.len() < 4 { format!("{p:>4}") } else { p }
}

/// A typed size (`10`, `10.5`, `10,5pt`) in hundredths of a point.
fn parse_points(s: &str) -> Option<u32> {
    let v: f64 = s.trim().trim_end_matches("pt").trim().replace(',', ".").parse().ok()?;
    (1.0..=999.0).contains(&v).then(|| (v * 100.0).round() as u32)
}

/// The font families the list of fonts offers: those installed (under
/// test a fixed list, so that no test depends on the fonts of the system
/// it runs on).
#[cfg(not(test))]
pub(crate) fn families() -> Vec<String> {
    crate::fonts::families()
}

#[cfg(test)]
pub(crate) fn families() -> Vec<String> {
    TEST_FAMILIES.iter().map(|s| s.to_string()).collect()
}

/// (tests) The fonts the list of fonts offers under test.
#[cfg(test)]
pub(crate) const TEST_FAMILIES: [&str; 16] = ["Agency FB", "Arial", "Arial Black", "Bodoni MT", "Book Antiqua", "Calibri", "Cambria", "Candara", "Consolas", "Courier New", "Georgia", "Impact", "Segoe UI", "Tahoma", "Times New Roman", "Verdana"];

/// The open list of the fonts (1, F), as 6.2 draws it over the box: an
/// edit row for a name search, nine names, the font in use marked `*`.
/// The arrows show the font they reach in Resulting Font at once.
struct FontList {
    items: Vec<String>,
    sel: usize,
    top: usize,
    /// what was typed: the start of a name
    typed: String,
    /// the font when the list opened (Esc puts it back; marked `*`)
    old: String,
    /// moved with the arrows or the search: Enter takes the name
    /// highlighted (else nothing changes, also for a font not listed)
    moved: bool,
}

/// The Size field being edited (2, S), in its own frame as in 6.2: the
/// value selected, so that what is typed takes its place; Down opens the
/// list of sizes under it, whose arrows show the size in Resulting Font.
struct SizeEdit {
    text: String,
    /// the text as it came: the first key typed takes its place; left so,
    /// the size stays as it is (also a size that is not in the list)
    fresh: bool,
    /// the size when the field opened (Esc puts it back)
    old: u32,
    /// the open list: the entry highlighted and the first one shown
    list: Option<(usize, usize)>,
    /// the bar is shown on that entry (false: the size in use is not in
    /// the list; the entry is the nearest below it, where an arrow starts)
    bar: bool,
}

/// The rows of names a list of 6.2 shows.
const LIST_ROWS: usize = 9;

/// The places of the box in the order Tab takes them: 1 Font, 2 Size,
/// the four groups (3 to 6), then the buttons Setup, Normal, Color, OK
/// and Cancel.  On a group Enter or Space goes into it (`inside`).
const P_FONT: usize = 0;
const P_SIZE: usize = 1;
const P_GROUP: usize = 2;
const P_SETUP: usize = 6;
const P_NORMAL: usize = 7;
const P_COLOR: usize = 8;
const P_OK: usize = 9;
const P_CANCEL: usize = 10;
const PLACES: usize = 11;

pub struct FontDialog {
    appear: [bool; 9],
    size: usize,
    pos: usize,
    /// Underline: Spaces, Tabs
    under: (bool, bool),
    font: FontSpec,
    /// what the cursor stood in when the box opened (no Block)
    was: ([bool; 9], usize, usize),
    was_under: (bool, bool),
    was_font: FontSpec,
    /// the group the keys go to (0 Appearance, 1 Relative Size, 2 Position,
    /// 3 Underline), as in 6.2: its number or letter goes into it, its items
    /// then show their numbers and letters, and the choice of one (or Enter,
    /// Esc) takes the box back out of it; `None`, the box itself
    inside: Option<usize>,
    /// the item with the focus in the group the box is in
    at: [usize; 4],
    drop: Option<FontList>,
    sizes: Option<SizeEdit>,
    /// Color... put its codes around the block: the block goes off with
    /// the box (as after OK)
    colored_block: Rc<Cell<bool>>,
    /// the place with the focus (`P_FONT` …); it starts on OK, as in 6.2,
    /// so that Enter in the box as it opens changes nothing
    focus: dlg::Focus,
}

impl FontDialog {
    pub fn new(wp: &Wp) -> FontDialog {
        let e = wp.ed_ref();
        let at = e.block_range().map_or(e.cursor, |(s, _)| s);
        let on = if e.block_anchor.is_some() { Default::default() } else { e.doc.attrs_at(e.cursor) };
        let mut appear = [false; 9];
        for (k, (_, a)) in APPEAR.iter().enumerate() {
            appear[k] = on.has(*a);
        }
        let size = SIZES.iter().position(|(_, a)| a.is_some_and(|a| on.has(a))).unwrap_or(0);
        let pos = POS.iter().position(|(_, a)| a.is_some_and(|a| on.has(a))).unwrap_or(0);
        let under = crate::fmt::state_at(&e.doc, at).undrln;
        let font = e.format_state_at(at).font;
        FontDialog { appear, size, pos, under, font: font.clone(), was: (appear, size, pos), was_under: under, was_font: font, inside: None, at: [0; 4], drop: None, sizes: None, colored_block: Rc::new(Cell::new(false)), focus: dlg::Focus::new(P_OK) }
    }

    fn len(group: usize) -> usize {
        [APPEAR.len(), SIZES.len(), POS.len(), UNDER.len()][group.min(3)]
    }

    fn labels(group: usize) -> Vec<&'static str> {
        match group {
            0 => APPEAR.iter().map(|x| x.0).collect(),
            1 => SIZES.iter().map(|x| x.0).collect(),
            2 => POS.iter().map(|x| x.0).collect(),
            _ => UNDER.to_vec(),
        }
    }

    fn marked(&self, group: usize, k: usize) -> bool {
        match group {
            0 => self.appear[k],
            1 => self.size == k,
            2 => self.pos == k,
            _ => [self.under.0, self.under.1][k],
        }
    }

    /// Mark item `k` of `group` (a check box on or off, a radio button on).
    fn choose(&mut self, group: usize, k: usize) {
        match group {
            0 => self.appear[k] = !self.appear[k],
            1 => self.size = k,
            2 => self.pos = k,
            _ if k == 0 => self.under.0 = !self.under.0,
            _ => self.under.1 = !self.under.1,
        }
    }

    /// Into a group: the focus on its marked radio button, or its first item.
    fn enter(&mut self, group: usize) {
        self.inside = Some(group);
        self.focus.at = P_GROUP + group;
        self.at[group] = match group {
            1 => self.size,
            2 => self.pos,
            _ => 0,
        };
    }

    /// Out of the group, the focus back on OK (as 6.2 does).
    fn leave(&mut self) {
        self.inside = None;
        self.focus.at = P_OK;
    }

    /// Normal is there while something is not normal (6.2 shows it dim else).
    fn normal_on(&self) -> bool {
        self.appear.iter().any(|&a| a) || self.size != 0 || self.pos != 0
    }

    /// Did anything change since the box opened?
    fn changed(&self) -> bool {
        (self.appear, self.size, self.pos) != self.was || self.under != self.was_under || self.font != self.was_font
    }

    /// Normal: no appearance, normal size and position.
    fn normal(&mut self) {
        self.appear = [false; 9];
        self.size = 0;
        self.pos = 0;
    }

    /// Open the list of the fonts, the font in use on its last row.
    fn open_fonts(&mut self) {
        self.sizes = None;
        let items = crate::fontsetup::visible(families(), &self.font.name);
        let sel = items.iter().position(|n| n.eq_ignore_ascii_case(&self.font.name)).unwrap_or(0);
        let top = sel.saturating_sub(LIST_ROWS - 1);
        self.drop = Some(FontList { items, sel, top, typed: String::new(), old: self.font.name.clone(), moved: false });
        self.focus.at = P_FONT;
    }

    /// Open the Size field for editing (`list`: its list too).
    fn open_size(&mut self, list: bool) {
        self.drop = None;
        if self.sizes.is_none() {
            self.sizes = Some(SizeEdit { text: points(self.font.size_cpt), fresh: true, old: self.font.size_cpt, list: None, bar: true });
        }
        if list {
            let cpt = self.font.size_cpt;
            if let Some(z) = self.sizes.as_mut().filter(|z| z.list.is_none()) {
                self.font.size_cpt = Self::open_list(z, cpt);
            }
        }
        self.focus.at = P_SIZE;
    }

    /// The list of sizes opens under the Size field with the bar on the
    /// size in use; a size the list does not have (10.5pt) stays in use,
    /// with no bar in the list (shown from the nearest size below it):
    /// Enter keeps it, as in the real 6.2, and Down or Up puts the bar on
    /// the size above or below it.  What the bar shows is always what Enter
    /// takes.  Returns the size now in use.
    fn open_list(z: &mut SizeEdit, cpt: u32) -> u32 {
        let k = POINTS.iter().rposition(|&p| p * 100 <= cpt).unwrap_or(0);
        let mut top = 0;
        Self::scroll(&mut top, k, LIST_ROWS);
        z.list = Some((k, top));
        z.bar = POINTS[k] * 100 == cpt;
        cpt
    }

    /// The font list ends: Enter (`take`) keeps the name it shows, Esc
    /// puts the old one back.
    fn close_fonts(&mut self, take: bool) {
        let Some(d) = self.drop.take() else { return };
        self.font.name = match d.items.get(d.sel) {
            Some(n) if take && d.moved => n.clone(),
            _ if take => self.font.name.clone(),
            _ => d.old,
        };
    }

    /// The Size field ends: Enter (`take`) keeps the size typed or shown,
    /// Esc puts the old one back.  A size typed that is none stays as it
    /// was.
    fn close_size(&mut self, take: bool) {
        let Some(z) = self.sizes.take() else { return };
        if !take {
            self.font.size_cpt = z.old;
        } else if !z.fresh {
            self.font.size_cpt = parse_points(&z.text).unwrap_or(z.old);
        }
    }

    /// The keys of the open font list: the arrows go from name to name
    /// and show it in Resulting Font, letters search by name, Enter takes
    /// the name and Esc puts the old one back (the focus then on OK, as
    /// in 6.2), Tab takes it and goes on to the Size field, F7 is OK.
    fn font_list_input(&mut self, wp: &mut Wp, i: &Input, block: bool) -> Outcome {
        let Some(d) = self.drop.as_mut() else { return Outcome::Keep };
        let n = d.items.len();
        let last = n.saturating_sub(1);
        let moved = match i {
            Input::Func(Func::Down) => Some((d.sel + 1).min(last)),
            Input::Func(Func::Up) => Some(d.sel.saturating_sub(1)),
            Input::Func(Func::PgDn | Func::ScreenDown) => Some((d.sel + LIST_ROWS).min(last)),
            Input::Func(Func::PgUp | Func::ScreenUp) => Some(d.sel.saturating_sub(LIST_ROWS)),
            Input::Func(Func::Home) => Some(0),
            Input::Func(Func::End) => Some(last),
            Input::Char(c) if *c as u32 == HIT_DOWN => Some((d.sel + 1).min(last)),
            Input::Char(c) if *c as u32 == HIT_UP => Some(d.sel.saturating_sub(1)),
            Input::Char(c) if *c as u32 == HIT_PGDN => Some((d.sel + LIST_ROWS).min(last)),
            Input::Char(c) if *c as u32 == HIT_PGUP => Some(d.sel.saturating_sub(LIST_ROWS)),
            _ => None,
        };
        if let Some(k) = moved {
            if n > 0 {
                d.sel = k;
                d.moved = true;
                self.font.name = d.items[k].clone();
            }
            Self::scroll(&mut d.top, d.sel, LIST_ROWS);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) => {
                self.close_fonts(true);
                self.focus.at = P_OK;
            }
            Input::Char(c) if *c as u32 == HIT_OUTSIDE => {
                self.close_fonts(true);
                self.focus.at = P_OK;
            }
            Input::Func(Func::Cancel | Func::Esc) => {
                self.close_fonts(false);
                self.focus.at = P_OK;
            }
            Input::Func(Func::Exit) => {
                self.close_fonts(true);
                self.apply(wp);
                return Outcome::Close;
            }
            Input::Func(Func::Tab) => {
                self.close_fonts(true);
                self.open_size(false);
            }
            Input::Func(Func::MarRel) => {
                self.close_fonts(true);
                self.focus.at = P_FONT;
                self.tab(i, block);
            }
            Input::Func(Func::Backspace) => {
                d.typed.pop();
            }
            Input::Char(c) if !c.is_control() && ((*c as u32) < HIT || (*c as u32) >= HIT_END) => {
                // a name: the first that starts with what was typed
                d.typed.push(*c);
                let t = d.typed.to_lowercase();
                // (the font found shows in Resulting Font at once, as with
                // the arrows; letters that match no name keep the last one
                // found, which is what Enter or F7 then takes)
                if let Some(k) = d.items.iter().position(|x| x.to_lowercase().starts_with(&t)) {
                    d.sel = k;
                    d.moved = true;
                    self.font.name = d.items[k].clone();
                    // (6.2: the name found on the last row)
                    if k < d.top || k >= d.top + LIST_ROWS {
                        d.top = k.saturating_sub(LIST_ROWS - 1);
                    }
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    /// The keys of the Size field being edited and of its list: typing
    /// takes the place of the value, Down opens the list (then the arrows
    /// go from size to size and show it in Resulting Font), Enter takes
    /// the size and puts the focus on OK, Esc puts the old one back, Tab
    /// takes it and goes on, F7 is OK.
    fn size_input(&mut self, wp: &mut Wp, i: &Input, block: bool) -> Outcome {
        let Some(z) = self.sizes.as_mut() else { return Outcome::Keep };
        let last = POINTS.len() - 1;
        let step = |z: &mut SizeEdit, k: usize| -> u32 {
            let (_, top) = z.list.unwrap_or((0, 0));
            let mut top = top;
            Self::scroll(&mut top, k, LIST_ROWS);
            z.list = Some((k, top));
            z.bar = true;
            z.text = points(POINTS[k] * 100);
            z.fresh = true;
            POINTS[k] * 100
        };
        let cur = z.list.map(|l| l.0);
        // (no bar yet, on a size between two of the list: the first arrow
        // goes to the one above or below it)
        let size = self.font.size_cpt;
        if let (false, Some(k)) = (z.bar, cur) {
            let to = match i {
                Input::Func(Func::Down) => Some(if POINTS[k] * 100 > size { k } else { (k + 1).min(last) }),
                Input::Func(Func::Up) => Some(if POINTS[k] * 100 < size { k } else { k.saturating_sub(1) }),
                _ => None,
            };
            if let Some(k) = to {
                self.font.size_cpt = step(z, k);
                return Outcome::Keep;
            }
        }
        let to = match (i, cur) {
            (Input::Func(Func::Down), None) => {
                // (a size typed in the field counts: the list opens on it)
                let now = if z.fresh { self.font.size_cpt } else { parse_points(&z.text).unwrap_or(self.font.size_cpt) };
                self.font.size_cpt = Self::open_list(z, now);
                return Outcome::Keep;
            }
            (Input::Char(c), None) if *c as u32 == HIT_SIZE_LIST => {
                let now = if z.fresh { self.font.size_cpt } else { parse_points(&z.text).unwrap_or(self.font.size_cpt) };
                self.font.size_cpt = Self::open_list(z, now);
                return Outcome::Keep;
            }
            (Input::Func(Func::Down), Some(k)) => Some((k + 1).min(last)),
            (Input::Func(Func::Up), Some(k)) => Some(k.saturating_sub(1)),
            (Input::Func(Func::PgDn | Func::ScreenDown), Some(k)) => Some((k + LIST_ROWS).min(last)),
            (Input::Func(Func::PgUp | Func::ScreenUp), Some(k)) => Some(k.saturating_sub(LIST_ROWS)),
            (Input::Func(Func::Home), Some(_)) => Some(0),
            (Input::Func(Func::End), Some(_)) => Some(last),
            (Input::Char(c), Some(k)) if *c as u32 == HIT_DOWN => Some((k + 1).min(last)),
            (Input::Char(c), Some(k)) if *c as u32 == HIT_UP => Some(k.saturating_sub(1)),
            (Input::Char(c), Some(k)) if *c as u32 == HIT_PGDN => Some((k + LIST_ROWS).min(last)),
            (Input::Char(c), Some(k)) if *c as u32 == HIT_PGUP => Some(k.saturating_sub(LIST_ROWS)),
            _ => None,
        };
        if let Some(k) = to {
            self.font.size_cpt = step(z, k);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) => {
                self.close_size(true);
                self.focus.at = P_OK;
            }
            Input::Char(c) if *c as u32 == HIT_OUTSIDE => {
                self.close_size(true);
                self.focus.at = P_OK;
            }
            Input::Func(Func::Cancel | Func::Esc) => {
                self.close_size(false);
                self.focus.at = P_OK;
            }
            Input::Func(Func::Exit) => {
                self.close_size(true);
                self.apply(wp);
                return Outcome::Close;
            }
            Input::Func(Func::Tab | Func::MarRel) => {
                self.close_size(true);
                self.focus.at = P_SIZE;
                self.tab(i, block);
            }
            Input::Func(Func::Backspace) => {
                if std::mem::take(&mut z.fresh) {
                    z.text.clear();
                }
                z.text.pop();
            }
            Input::Char(c) if c.is_ascii_digit() || matches!(c, '.' | ',' | 'p' | 'P' | 't' | 'T' | ' ') => {
                if std::mem::take(&mut z.fresh) {
                    z.text.clear();
                }
                if z.text.chars().count() < 8 {
                    z.text.push(*c);
                }
                // (an open list: the size typed highlighted, if it has it)
                if let (Some((_, top)), Some(k)) = (z.list, parse_points(&z.text).and_then(|v| POINTS.iter().position(|&p| p * 100 == v))) {
                    let mut top = top;
                    Self::scroll(&mut top, k, LIST_ROWS);
                    z.list = Some((k, top));
                    z.bar = true;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    /// `top` such that entry `sel` is among the `rows` shown.
    fn scroll(top: &mut usize, sel: usize, rows: usize) {
        if sel < *top {
            *top = sel;
        } else if sel >= *top + rows {
            *top = sel + 1 - rows;
        }
    }

    /// OK: the codes.  With Block on, the font and the underlining change
    /// for the block (their old values come back behind it) and every
    /// chosen attribute goes around it; without, the codes go in at the
    /// cursor and attributes are switched on or off there, as their keys do.
    fn apply(&self, wp: &mut Wp) {
        // (OK on the box as it opened: no code, the document not changed)
        if !self.changed() {
            return;
        }
        let mut want: Vec<(Attr, bool)> = APPEAR.iter().enumerate().map(|(k, (_, a))| (*a, self.appear[k])).collect();
        for (k, (_, a)) in SIZES.iter().enumerate() {
            if let Some(a) = a {
                want.push((*a, self.size == k));
            }
        }
        for (k, (_, a)) in POS.iter().enumerate() {
            if let Some(a) = a {
                want.push((*a, self.pos == k));
            }
        }
        let mut codes: Vec<(Code, Code)> = vec![];
        if self.font != self.was_font {
            codes.push((Code::Font(self.font.clone()), Code::Font(self.was_font.clone())));
        }
        if self.under != self.was_under {
            codes.push((Code::Fmt(Fmt::Undrln { spaces: self.under.0, tabs: self.under.1 }), Code::Fmt(Fmt::Undrln { spaces: self.was_under.0, tabs: self.was_under.1 })));
        }
        if let Some((s, e)) = wp.ed_ref().block_range() {
            if !codes.is_empty() {
                let ed = wp.ed();
                // (behind the block what was in force at its end)
                let end = ed.format_state_at(e).font;
                let end_under = crate::fmt::state_at(&ed.doc, e).undrln;
                let pairs: Vec<(Code, Code)> = codes
                    .iter()
                    .map(|(new, old)| {
                        let back = match old {
                            Code::Font(_) => Code::Font(end.clone()),
                            _ => Code::Fmt(Fmt::Undrln { spaces: end_under.0, tabs: end_under.1 }),
                        };
                        (new.clone(), back)
                    })
                    .collect();
                around_block(wp, &pairs);
            }
            let s = wp.ed_ref().block_range().map_or(s, |r| r.0);
            for (a, on) in want {
                if on {
                    if wp.ed_ref().block_anchor.is_none() {
                        wp.ed().block_anchor = Some(s);
                    }
                    wp.attr_block(a);
                }
            }
            if wp.ed_ref().block_anchor.is_some() && !codes.is_empty() && !wp.settings.block_stays {
                wp.ed().block_anchor = None;
            }
        } else {
            for (new, _) in codes {
                wp.ed().insert_format(new);
            }
            let mut had: Vec<(Attr, bool)> = APPEAR.iter().enumerate().map(|(k, (_, a))| (*a, self.was.0[k])).collect();
            had.extend(SIZES.iter().enumerate().filter_map(|(k, (_, a))| a.map(|a| (a, self.was.1 == k))));
            had.extend(POS.iter().enumerate().filter_map(|(k, (_, a))| a.map(|a| (a, self.was.2 == k))));
            // off first, so that a new size does not nest inside the old one
            for on_pass in [false, true] {
                for ((a, on), (_, was)) in want.iter().zip(&had) {
                    if on != was && *on == on_pass {
                        wp.ed().toggle_attr(*a);
                    }
                }
            }
        }
        wp.after_edit();
    }

    /// The font that results from what is marked, in words.
    fn resulting(&self) -> (String, String) {
        let mut v: Vec<&str> = APPEAR.iter().enumerate().filter(|(k, _)| self.appear[*k]).map(|(_, (l, _))| *l).collect();
        if self.size > 0 {
            v.push(SIZES[self.size].0);
        }
        if self.pos > 0 {
            v.push(POS[self.pos].0);
        }
        let v: Vec<String> = v.iter().map(|l| l.replace('~', "")).collect();
        (format!("{} {}", self.font.name, shown_points(self.font.size_cpt)), v.join(", "))
    }
}

/// With Block on: each first code of `pairs` before the block, each
/// second one behind it; the block stays the text between them and the
/// cursor where it was in it (as 6.2 leaves it: text typed next is in
/// the new font, before the code that ends it).
pub(crate) fn around_block(wp: &mut Wp, pairs: &[(Code, Code)]) {
    let Some((s, e)) = wp.ed_ref().block_range() else { return };
    // (not among the codes that start a table)
    let Some((s, e)) = crate::editor::insertion_range(&wp.ed_ref().doc.els, s, e) else { return };
    if pairs.is_empty() {
        return;
    }
    let ed = wp.ed();
    ed.snapshot();
    for (_, back) in pairs.iter().rev() {
        ed.doc.els.insert(e, El::Code(back.clone()));
    }
    for (new, _) in pairs.iter().rev() {
        ed.doc.els.insert(s, El::Code(new.clone()));
    }
    let n = pairs.len();
    let anchor_first = ed.block_anchor.is_some_and(|a| a <= ed.cursor);
    let (a, c) = if anchor_first { (s + n, e + n) } else { (e + n, s + n) };
    ed.block_anchor = Some(a);
    ed.cursor = c;
    ed.dirty();
}

/// The print colour in force before element `at` (red, green, blue in
/// percent; black where there is none).
fn color_at(doc: &crate::doc::Document, at: usize) -> (u8, u8, u8) {
    let mut cur = (0, 0, 0);
    for el in doc.initial_codes.iter().chain(doc.els[..at.min(doc.els.len())].iter()) {
        if let El::Code(Code::Fmt(Fmt::Color(r, g, b))) = el {
            cur = (*r, *g, *b);
        }
    }
    cur
}

/// Color... of the Font box (also for the Drop Cap Font box): the box
/// Color Selection over it, with the colours of the Color Printing Palette
/// in use (Standard: those of 5.1's Print Color; a palette of one's own:
/// its colours; Font Setup, C chooses it).  Select puts the colour code in
/// at once, as 6.2 does (Cancel of the Font box then keeps it): at the
/// cursor, or with Block on before the block, the colour in force at its
/// end behind it (`block` is then set).
pub(crate) fn color_selection(wp: &Wp, block: Option<Rc<Cell<bool>>>) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let range = e.block_range();
    let at = range.map_or(e.cursor, |r| r.0);
    let cur = color_at(&e.doc, at);
    let to_rgb = |(r, g, b): (u8, u8, u8)| {
        let v = crate::pcolor::rgb(r, g, b);
        ((v >> 16) as u8, (v >> 8) as u8, v as u8)
    };
    let p = crate::palette::in_use(wp);
    let mut colors = p.colors.clone();
    if p.name == crate::palette::STANDARD {
        // (in the order of 6.2's palette, those it has first)
        const ORDER: [&str; 11] = ["Black", "Red", "Green", "Blue", "Cyan", "Magenta", "Yellow", "White", "Gray", "Orange", "Brown"];
        colors.sort_by_key(|c| ORDER.iter().position(|n| *n == c.name).unwrap_or(ORDER.len()));
    }
    let pal: Vec<(String, (u8, u8, u8))> = colors.iter().map(|c| (c.name.clone(), to_rgb(c.rgb))).collect();
    let done: crate::linefill_ui::Done<Option<(u8, u8, u8)>> = Rc::new(move |wp: &mut Wp, c: Option<(u8, u8, u8)>| {
        let (r, g, b) = c.map_or((0, 0, 0), |c| crate::pcolor::from_rgb((c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32));
        let new = Code::Fmt(Fmt::Color(r, g, b));
        match wp.ed_ref().block_range() {
            Some((_, e)) => {
                let (br, bg, bb) = color_at(&wp.ed_ref().doc, e);
                around_block(wp, &[(new, Code::Fmt(Fmt::Color(br, bg, bb)))]);
                if let Some(f) = &block {
                    f.set(true);
                }
            }
            None => wp.ed().insert_format(new),
        }
        wp.after_edit();
    });
    crate::tables::fillsel62::color_box_from("Color Selection", pal, Some(to_rgb(cur)), (0, 0, 0), done)
}

impl Screen for FontDialog {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    /// F7 in Font Setup (or another box over this one) comes back here.
    fn ok_parent(&self) -> bool {
        true
    }

    /// A click in an open list takes what it points at; the focus goes
    /// on OK.
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if let Some(d) = self.drop.as_mut() {
            if let Some(name) = d.items.get(n) {
                d.sel = n;
                d.moved = true;
                self.font.name = name.clone();
            }
            self.close_fonts(true);
            self.focus.at = P_OK;
        } else if let Some(z) = self.sizes.as_mut() {
            if let Some(p) = POINTS.get(n) {
                z.text = points(p * 100);
                z.fresh = true;
                self.font.size_cpt = p * 100;
            }
            self.close_size(true);
            self.focus.at = P_OK;
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.input_box(wp, i);
        // (Color... with a block: the block goes off with the box)
        if matches!(out, Outcome::Close) && self.colored_block.get() && !wp.settings.block_stays {
            wp.ed().block_anchor = None;
        }
        out
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        // (6.2: the numbers and letters of the box only while no group,
        // list or field is open)
        let top = self.inside.is_none() && self.drop.is_none() && self.sizes.is_none();
        // (measured on 6.2: 80 columns, 19 lines with a printer that has
        // fonts; the column of each part as there)
        let w = 80.min(g.cols);
        let h = 19;
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Font");
        let mut cursor = None;
        // the type of the font and the printer
        let face = crate::fonts::find_face(&self.font.name, false, false);
        let ty = match face.map(|f| f.path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()) {
            Some(e) if e == "otf" => "OpenType",
            Some(_) => "TrueType",
            None => "",
        };
        g.text(x + 4, y + 1, "Type", BOX);
        g.text(x + 10, y + 1, ty, BOX);
        let px = x + w * 41 / 80;
        let printer: String = wp.printer_name().chars().take((x + w).saturating_sub(px + 3)).collect();
        g.text(px, y + 1, &printer, BOX);
        // 1 Font and 2 Size in a frame of their own; their numbers only
        // while the box is not in a group
        let num = |n: char| if top { format!("{n}. ") } else { "   ".to_string() };
        let mark = |l: &'static str| if top { l } else { &l[1..] };
        dlg::group(g, x + 2, y + 2, w.saturating_sub(4), 3, "");
        let fy = y + 3;
        let sx = x + w.saturating_sub(25);
        let c = g.text(x + 4, fy, &num('1'), MN);
        let c = dlg::label(g, c, fy, mark("~Font"), top && self.focus.is(P_FONT));
        let fx = g.text(c, fy, " [", BOX);
        let fw = sx.saturating_sub(fx + 3);
        let name: String = self.font.name.chars().take(fw.saturating_sub(1)).collect();
        g.text(fx, fy, &format!(" {name}"), BOX);
        g.text(fx + fw, fy, "↓]", BOX);
        wp.hit(fy, x + 4, fx + fw + 2, HitAction::Input(hit(HIT_FONT)));
        let size_w = 11;
        let c = g.text(sx, fy, &num('2'), MN);
        let c = dlg::label(g, c, fy, mark("~Size"), top && self.focus.is(P_SIZE));
        let zx = g.text(c, fy, " [", BOX);
        let shown: String = shown_points(self.font.size_cpt).chars().take(size_w - 2).collect();
        g.text(zx, fy, &format!(" {shown}"), BOX);
        g.text(zx + size_w, fy, "↓]", BOX);
        wp.hit(fy, sx, zx + size_w + 2, HitAction::Input(hit(HIT_SIZE)));
        wp.hit(fy, zx + size_w, zx + size_w + 1, HitAction::Input(hit(HIT_SIZE_LIST)));
        // the groups: 3 Appearance and 4 Relative Size on the left, 5
        // Position and 6 Underline on the right, one right below the other
        let aw = w.saturating_sub(26);
        let rw = 21;
        let rx = x + 3 + aw;
        const NAMES: [&str; 4] = ["Appearance", "Relative Size", "Position", "Underline"];
        // (the columns of the items in the frame of 6.2's, 54 wide)
        const COLS: [[usize; 3]; 2] = [[4, 23, 38], [4, 20, 36]];
        let groups: [(usize, usize, usize, usize); 4] = [(x + 2, y + 5, 5, aw), (x + 2, y + 10, 4, aw), (rx, y + 5, 5, rw), (rx, y + 10, 4, rw)];
        for (n, &(gx, gy, gh, gw)) in groups.iter().enumerate() {
            let name = NAMES[n];
            if top {
                dlg::group(g, gx, gy, gw, gh, &format!("{}. ~{name}", n + 3));
                if self.focus.is(P_GROUP + n) {
                    g.text(gx + 5, gy, name, SEL);
                    cursor = Some((gx + 5, gy));
                }
            } else {
                dlg::group(g, gx, gy, gw, gh, "");
                if gw > 5 {
                    g.text(gx + 5, gy, &name.chars().take(gw - 6).collect::<String>(), BOX);
                }
            }
            wp.hit(gy, gx + 2, gx + 5 + name.len(), HitAction::Input(hit(HIT_TITLE + n as u32)));
            let here = self.inside == Some(n);
            let check = n == 0 || n == 3;
            for (k, l) in Self::labels(n).iter().enumerate() {
                let col = k / PER_COL[n];
                let off = if n < 2 { COLS[n][col] * gw / 54 } else { 4 };
                let (cx, cy) = (gx + off, gy + 1 + k % PER_COL[n]);
                let on = self.marked(n, k);
                let (l0, r0) = if check { ('[', ']') } else { ('(', ')') };
                let m = if !on { ' ' } else if check { 'X' } else { '■' };
                // in the group the box is in: the numbers, the letters, the
                // X of a check box that is on, the item with the focus in
                // reverse with its brackets
                if here {
                    g.text(cx.saturating_sub(2), cy, &(k + 1).to_string(), MN);
                }
                let e = if here && self.at[n] == k {
                    cursor = Some((cx + 4, cy));
                    g.text(cx, cy, &format!("{l0}{m}{r0} {}", l.replace('~', "")), SEL)
                } else {
                    g.put(cx, cy, l0, BOX);
                    g.put(cx + 1, cy, m, if here && check { MN } else { BOX });
                    g.text(cx + 2, cy, &format!("{r0} "), BOX);
                    if here { g.text_mn(cx + 4, cy, l, BOX, MN) } else { g.text(cx + 4, cy, &l.replace('~', ""), BOX) }
                };
                wp.hit(cy, cx, e, HitAction::Input(hit(HIT + (n * 100 + k) as u32)));
            }
        }
        // the font that results: one line
        let ry = y + 14;
        dlg::group(g, x + 2, ry, w.saturating_sub(4), 3, "Resulting Font");
        let (name, attrs) = self.resulting();
        let line = if attrs.is_empty() { name } else { format!("{name}, {attrs}") };
        g.text(x + 4, ry + 1, &line.chars().take(w.saturating_sub(8)).collect::<String>(), BOX);
        // the buttons; in a group Normal and Color... without their letters
        let by = y + 17;
        let f = |k: usize| top && self.focus.is(k);
        let e = dlg::key_button(wp, g, x + 3, by, "Setup...", "Shft+F1", f(P_SETUP), Some(HitAction::Input(Input::Func(Func::Setup))));
        let nx = e + 2;
        let ne = dlg::button_hit(wp, g, nx, by, mark("~Normal"), f(P_NORMAL), self.normal_on().then_some(HitAction::Input(hit(HIT_NORMAL))));
        let kx = ne + 2;
        dlg::button_hit(wp, g, kx, by, mark("~Color..."), f(P_COLOR), Some(HitAction::Input(hit(HIT_COLOR))));
        let row = [dlg::Btn::key("OK", f(P_OK), Input::Func(Func::Exit)), dlg::Btn::key("Cancel", f(P_CANCEL), hit(HIT_CANCEL))];
        let ok = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row)[0];
        let at = match self.focus.at {
            P_FONT => Some((x + 7, fy)),
            P_SIZE => Some((sx + 3, fy)),
            P_SETUP => Some((x + 4, by)),
            P_NORMAL => Some((nx + 1, by)),
            P_COLOR => Some((kx + 1, by)),
            P_CANCEL => Some((ok + 11, by)),
            _ => Some((ok + 1, by)),
        };
        g.cursor = cursor.or(at);
        // an open list or the Size field, over the field as 6.2 draws it
        if self.drop.is_some() || self.sizes.is_some() {
            // (a click anywhere else ends it as Enter does)
            for r in 0..g.rows {
                wp.hit(r, 0, g.cols, HitAction::Input(hit(HIT_OUTSIDE)));
            }
        }
        if let Some(d) = &self.drop {
            let (x0, x1) = (fx.saturating_sub(1), fx + fw + 1);
            let typed: String = d.typed.chars().take(x1.saturating_sub(x0 + 3)).collect();
            edit_frame(g, x0, x1, fy, &typed, false);
            cursor = Some((x0 + 2 + typed.chars().count(), fy));
            let rows = LIST_ROWS.min(g.rows.saturating_sub(fy + 3));
            if rows > 0 {
                list_under(wp, g, x0, x1, fy, rows, d.top, d.items.len());
                for r in 0..rows {
                    let k = d.top + r;
                    let Some(item) = d.items.get(k) else { break };
                    let ry = fy + 2 + r;
                    let st = if k == d.sel { SEL } else { BOX };
                    g.fill_row(ry, x0 + 1, x1.saturating_sub(2), ' ', st);
                    if item.eq_ignore_ascii_case(&d.old) {
                        g.put(x0 + 1, ry, '*', st);
                    }
                    g.text(x0 + 2, ry, &item.chars().take(x1.saturating_sub(x0 + 4)).collect::<String>(), st);
                    wp.hit(ry, x0 + 1, x1.saturating_sub(2), HitAction::Select(k));
                }
                if d.items.is_empty() {
                    g.text(x0 + 2, fy + 2, &"(no fonts found)".chars().take(x1.saturating_sub(x0 + 4)).collect::<String>(), dlg::dim());
                }
            }
        }
        if let Some(z) = &self.sizes {
            let (x0, x1) = (zx.saturating_sub(1), zx + size_w + 1);
            // (the value as it came right-aligned and selected; typed, as typed)
            let t = if z.fresh { shown_points(self.font.size_cpt) } else { z.text.clone() };
            let t: String = t.chars().take(size_w.saturating_sub(2)).collect();
            edit_frame(g, x0, x1, fy, &t, z.fresh && z.list.is_none());
            cursor = Some((x0 + 2 + if z.fresh { 0 } else { t.chars().count() }, fy));
            // (the arrow of the open field opens its list: over the click
            // outside, which would end the field)
            if z.list.is_none() {
                wp.hit(fy, x1.saturating_sub(1), x1, HitAction::Input(hit(HIT_SIZE_LIST)));
            }
            if let Some((sel, top)) = z.list {
                let rows = LIST_ROWS.min(g.rows.saturating_sub(fy + 3));
                if rows > 0 {
                    list_under(wp, g, x0, x1, fy, rows, top, POINTS.len());
                    for r in 0..rows {
                        let k = top + r;
                        let Some(p) = POINTS.get(k) else { break };
                        let ry = fy + 2 + r;
                        let st = if k == sel && z.bar { SEL } else { BOX };
                        g.fill_row(ry, x0 + 1, x1.saturating_sub(2), ' ', st);
                        g.text(x0 + 1, ry, &format!("{p:>3}"), st);
                        wp.hit(ry, x0 + 1, x1.saturating_sub(2), HitAction::Select(k));
                    }
                }
            }
        }
        g.cursor = cursor.or(at);
    }
}

/// The frame of a field being edited, as 6.2 draws it over the field
/// from its `[` (column `x0`) to its `]` (`x1`): the text at the third
/// column (`sel`: selected, the first key takes its place), the arrow of
/// the list at the right.
fn edit_frame(g: &mut Grid, x0: usize, x1: usize, fy: usize, text: &str, sel: bool) {
    let top = fy.saturating_sub(1);
    g.put(x0, top, '┌', BOX);
    g.fill_row(top, x0 + 1, x1, '─', BOX);
    g.put(x1, top, '┐', BOX);
    g.put(x0, fy, '│', BOX);
    g.fill_row(fy, x0 + 1, x1, ' ', BOX);
    g.text(x0 + 2, fy, text, if sel { SEL } else { BOX });
    g.put(x1.saturating_sub(1), fy, '↓', BOX);
    g.put(x1, fy, '│', BOX);
    g.put(x0, fy + 1, '└', BOX);
    g.fill_row(fy + 1, x0 + 1, x1, '─', BOX);
    g.put(x1, fy + 1, '┘', BOX);
}

/// The list under a field being edited (`edit_frame`): `rows` rows and
/// a scroll bar, joined to the frame of the field; the arrows of the bar
/// and the bar above and below them take the mouse.
fn list_under(wp: &Wp, g: &mut Grid, x0: usize, x1: usize, fy: usize, rows: usize, top: usize, n: usize) {
    let w = x1.saturating_sub(x0 + 3);
    crate::tables::fillsel62::list_frame(g, x0, fy + 1, w, rows, top, n, "");
    g.put(x0, fy + 1, '├', BOX);
    g.put(x1, fy + 1, '┤', BOX);
    let bar = x1.saturating_sub(1);
    for r in 0..rows {
        let k = if r == 0 {
            HIT_UP
        } else if r + 1 == rows {
            HIT_DOWN
        } else if r < rows / 2 {
            HIT_PGUP
        } else {
            HIT_PGDN
        };
        wp.hit(fy + 2 + r, bar, bar + 1, HitAction::Input(hit(k)));
    }
}

impl FontDialog {
    /// The keys of the box: an open list or the Size field first, then
    /// the box itself or the group it is in.
    fn input_box(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let block = wp.ed_ref().block_anchor.is_some();
        if self.drop.is_some() {
            return self.font_list_input(wp, i, block);
        }
        if self.sizes.is_some() {
            return self.size_input(wp, i, block);
        }
        if let Input::Char(c) = i {
            if (HIT..HIT_END).contains(&(*c as u32)) {
                return self.click(wp, *c as u32, block);
            }
        }
        match i {
            Input::Func(Func::Exit) => {
                self.apply(wp);
                Outcome::Close
            }
            Input::Func(Func::Setup) => Outcome::Push(crate::fontsetup::screen()),
            _ => match self.inside {
                Some(g) => self.group_input(g, i, block),
                None => self.top_input(wp, i, block),
            },
        }
    }

    /// Color...: the box Color Selection over this one (`color_selection`);
    /// Select or Esc there comes back here, the focus on OK.
    fn color(&mut self, wp: &mut Wp, _block: bool) -> Outcome {
        self.inside = None;
        self.focus.at = P_OK;
        Outcome::Push(color_selection(wp, Some(self.colored_block.clone())))
    }

    /// Open the list of the fonts or the Size field (6.2: its list opens
    /// with Down), the focus on it.
    fn list(&mut self, size: bool) -> Outcome {
        if size { self.open_size(false) } else { self.open_fonts() }
        Outcome::Keep
    }

    /// The places Tab passes over: Normal while all is normal.
    fn tab(&mut self, i: &Input, _block: bool) -> bool {
        let normal = self.normal_on();
        self.focus.key_skip(i, PLACES, |p| p == P_NORMAL && !normal)
    }

    /// A click (`HIT` …).
    fn click(&mut self, wp: &mut Wp, n: u32, block: bool) -> Outcome {
        match n {
            HIT_NORMAL => self.normal(),
            HIT_COLOR => return self.color(wp, block),
            HIT_FONT => return self.list(false),
            HIT_SIZE => return self.list(true),
            HIT_SIZE_LIST => self.open_size(true),
            HIT_OUTSIDE | HIT_UP | HIT_DOWN | HIT_PGUP | HIT_PGDN => {}
            HIT_CANCEL => return Outcome::Close,
            _ if (HIT_TITLE..HIT_TITLE + 4).contains(&n) => self.enter((n - HIT_TITLE) as usize),
            _ => {
                let k = (n - HIT) as usize;
                let (group, item) = (k / 100, k % 100);
                if group < 4 && item < Self::len(group) {
                    self.choose(group, item);
                    match self.inside {
                        Some(g) if g == group => self.at[g] = item,
                        Some(_) => self.leave(),
                        None => {}
                    }
                }
            }
        }
        Outcome::Keep
    }

    /// The keys of the box when it is not in a group: Tab and the arrows
    /// go from place to place, the numbers and letters of 6.2 (1 F Font,
    /// 2 S Size, 3 A Appearance, 4 R Relative Size, 5 P Position,
    /// 6 U Underline, N Normal, C Color...), Enter presses what has the
    /// focus (OK as the box opens), Esc is Cancel.
    fn top_input(&mut self, wp: &mut Wp, i: &Input, block: bool) -> Outcome {
        let at = self.focus.at;
        // (Down on a list opens it)
        if *i == Input::Func(Func::Down) && at <= P_SIZE {
            if at == P_SIZE {
                self.open_size(true);
                return Outcome::Keep;
            }
            return self.list(false);
        }
        if self.tab(i, block) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => match at {
                // (6.2: Enter on the Font field opens its list)
                P_FONT | P_SIZE => self.list(at == P_SIZE),
                P_GROUP..=5 => {
                    self.enter(at - P_GROUP);
                    Outcome::Keep
                }
                P_SETUP => Outcome::Push(crate::fontsetup::screen()),
                P_NORMAL => {
                    self.normal();
                    self.focus.at = P_OK;
                    Outcome::Keep
                }
                P_COLOR => self.color(wp, block),
                P_CANCEL => Outcome::Close,
                _ if *i == Input::Char(' ') => Outcome::Keep,
                _ => {
                    self.apply(wp);
                    Outcome::Close
                }
            },
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'f' => self.list(false),
                '2' | 's' => self.list(true),
                d @ ('3'..='6' | 'a' | 'r' | 'p' | 'u') => {
                    let g = match d {
                        '3' | 'a' => 0,
                        '4' | 'r' => 1,
                        '5' | 'p' => 2,
                        _ => 3,
                    };
                    self.enter(g);
                    Outcome::Keep
                }
                'n' => {
                    self.normal();
                    Outcome::Keep
                }
                'c' => self.color(wp, block),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    /// The keys in group `g`: the arrows from item to item (Down and Up in
    /// the column, Right and Left to the next column), Space marks the item
    /// with the focus; Enter marks it too and leaves the group, as its
    /// number or letter does; Esc leaves it as it is, Tab goes on to the
    /// next place.  (6.2 does all this.)
    fn group_input(&mut self, g: usize, i: &Input, block: bool) -> Outcome {
        let n = Self::len(g);
        let per = PER_COL[g];
        let k = self.at[g].min(n - 1);
        let step = if n > per { per } else { 1 };
        match i {
            Input::Func(Func::Down) => self.at[g] = (k + 1) % n,
            Input::Func(Func::Up) => self.at[g] = (k + n - 1) % n,
            Input::Func(Func::Right) => self.at[g] = (k + step) % n,
            Input::Func(Func::Left) => self.at[g] = (k + n - step) % n,
            Input::Char(' ') => self.choose(g, k),
            Input::Func(Func::Enter) => {
                self.choose(g, k);
                self.leave();
            }
            Input::Func(Func::Cancel | Func::Esc) => self.leave(),
            Input::Func(Func::Tab | Func::MarRel) => {
                self.inside = None;
                self.focus.at = P_GROUP + g;
                self.tab(i, block);
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                let item = match c.to_digit(10) {
                    Some(d) if d >= 1 && (d as usize) <= n => Some(d as usize - 1),
                    Some(_) => None,
                    None => Self::labels(g).iter().position(|l| dlg::mnemonic(l) == Some(lc)),
                };
                if let Some(item) = item {
                    self.choose(g, item);
                    self.leave();
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
}

#[cfg(test)]
mod tests {
    use crate::keys::{Func as F, Input};
    use crate::ui::Wp;

    fn screen(wp: &Wp) -> String {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn open(f: F, k: &str) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(true);
        wp.settings.interface = "62".into();
        for c in "some text".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(f));
        for c in k.chars() {
            wp.input(Input::Char(c));
        }
        wp
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    fn has_all(s: &str, want: &[&str]) {
        for w in want {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
    }

    /// The lines of the box from its top frame line (`═ Font ═`) on.
    fn box_lines(wp: &Wp) -> Vec<String> {
        let s = screen(wp);
        let top = s.lines().position(|l| l.contains("═ Font ═")).unwrap_or_else(|| panic!("no Font box in\n{s}"));
        s.lines().skip(top).map(String::from).collect()
    }

    /// Round 2.0.10: the box as real 6.2 draws it with a printer that has
    /// fonts (measured there column by column): 19 lines, no blank line
    /// between the frames, one line for the Resulting Font, the buttons
    /// from the fourth column; Hidden Text and Drop Cap are not in it (6.2
    /// has them in the Font menu).
    #[test]
    fn the_font_box_is_laid_out_as_in_6_2() {
        let wp = open(F::Font, "");
        let b = box_lines(&wp);
        let s = b.join("\n");
        assert!(b[0].starts_with("╔═") && b[0].contains("═ Font ═") && b[18].starts_with("╚═"), "{s}");
        assert!(b[1].starts_with("║   Type  ") && b[1].chars().count() == 80, "{s}");
        let at = |l: &str, w: &str| l[..l.find(w).unwrap_or_else(|| panic!("no {w} in {l}"))].chars().count();
        assert_eq!(b[2], format!("║ ┌{}┐ ║", "─".repeat(74)));
        assert!(b[3].starts_with("║ │ 1. Font [ Courier New"), "{s}");
        assert_eq!((at(&b[3], "[ Courier"), at(&b[3], "↓] 2."), at(&b[3], "2. Size [ 12pt"), at(&b[3], "↓]│ ║")), (12, 52, 55, 75), "{s}");
        let want = [
            "║ ┌─3. Appearance──────────────────────────────────────┐ ┌─5. Position───────┐ ║",
            "║ │   [ ] Bold           [ ] Italics    [ ] Small Caps │ │   (■) Normal      │ ║",
            "║ │   [ ] Underline      [ ] Outline    [ ] Redline    │ │   ( ) Superscript │ ║",
            "║ │   [ ] Dbl Undline    [ ] Shadow     [ ] Strikeout  │ │   ( ) Subscript   │ ║",
            "║ └────────────────────────────────────────────────────┘ └───────────────────┘ ║",
            "║ ┌─4. Relative Size───────────────────────────────────┐ ┌─6. Underline──────┐ ║",
            "║ │   (■) Normal      ( ) Small       ( ) Very Large   │ │   [X] Spaces      │ ║",
            "║ │   ( ) Fine        ( ) Large       ( ) Extra Large  │ │   [ ] Tabs        │ ║",
            "║ └────────────────────────────────────────────────────┘ └───────────────────┘ ║",
            "║ ┌─Resulting Font───────────────────────────────────────────────────────────┐ ║",
        ];
        assert_eq!(b[5..15], want, "{s}");
        assert!(b[15].starts_with("║ │ Courier New 12pt ") && b[15].ends_with("│ ║"), "{s}");
        assert_eq!(b[16], format!("║ └{}┘ ║", "─".repeat(74)));
        assert_eq!(b[17], "║   Setup... Shft+F1    Normal    Color...                    OK      Cancel   ║", "{s}");
        assert!(!s.contains("Hidden Text") && !s.contains("Drop Cap") && !s.contains("Space or the highlighted"), "{s}");
        crate::dlg::set(false);
    }

    /// Round 2.0.10: the box opens with the focus on OK, so that Enter
    /// changes nothing: no code, the document not modified (with a block
    /// too); and the letters that 6.2 shows at the top: the numbers, F, S,
    /// the first letters of the groups, N and C on the buttons.
    #[test]
    fn the_font_box_opens_on_ok_and_enter_changes_nothing() {
        use crate::dlg::{MN, SEL};
        for block in [false, true] {
            let mut wp = open(F::Font, "");
            wp.input(Input::Func(F::Cancel));
            if block {
                wp.ed().block_anchor = Some(0);
            }
            wp.ed().modified = false;
            let before = codes(&wp);
            wp.input(Input::Func(F::Font));
            assert_eq!(bg(&wp, " OK "), SEL.bg, "{}", screen(&wp));
            for w in ["Bold", "Appearance", "Font [", "Normal "] {
                assert_ne!(bg(&wp, w), SEL.bg, "{w}");
            }
            wp.input(Input::Func(F::Enter));
            assert!(!wp.has_screens(), "{}", screen(&wp));
            assert_eq!(codes(&wp), before);
            assert!(!wp.ed_ref().modified, "block {block}");
        }
        // the letters of the top: 1 F, 2 S, 3 A, 4 R, 5 P, 6 U; the items no letters
        let wp = open(F::Font, "");
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let fg = |w: &str, k: usize| {
            let (c, r) = find(&wp, w, false);
            g.cells[r * g.cols + c + k].fg
        };
        for (w, k) in [("1. Font", 0), ("1. Font", 3), ("2. Size", 0), ("2. Size", 3), ("3. Appearance", 3), ("4. Relative", 3), ("5. Position", 3), ("6. Underline", 3)] {
            assert_eq!(fg(w, k), MN.fg, "{w} {k}");
        }
        for w in ["Bold", "Italics", "Strikeout", "Superscript", "Spaces", "Extra Large"] {
            assert_ne!(fg(w, 0), MN.fg, "{w}");
        }
        crate::dlg::set(false);
    }

    /// Round 2.0.10: the keys of the top of the box as in 6.2: F and 1 open
    /// the list of the fonts, S and 2 that of the sizes; A, R, P, U (or 3
    /// to 6) go into a group, whose items then show their numbers and
    /// letters (the other numbers go); a letter or number there marks the
    /// item and comes back out, to OK.  B at the top does nothing.
    #[test]
    fn the_letters_of_the_font_box_go_to_the_lists_and_groups() {
        use crate::dlg::{MN, SEL};
        let mut wp = open(F::Font, "f");
        assert!(screen(&wp).contains("┬─┤") && screen(&wp).contains("│↑│"), "the font list is open:\n{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        keys(&mut wp, "s");
        assert!(screen(&wp).contains("│ 12pt      ↓│"), "the Size field is open:\n{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        assert!(wp.has_screens());
        // B at the top: nothing; A: the group Appearance with its numbers
        let mut wp = open(F::Font, "b");
        assert!(screen(&wp).contains("[ ] Bold") && bg(&wp, " OK ") == SEL.bg, "{}", screen(&wp));
        keys(&mut wp, "a");
        let b = box_lines(&wp);
        let s = b.join("\n");
        assert!(b[3].starts_with("║ │    Font [") && b[3].contains("↓]    Size ["), "{s}");
        assert_eq!(b[5], "║ ┌────Appearance──────────────────────────────────────┐ ┌────Position───────┐ ║", "{s}");
        assert_eq!(b[6], "║ │ 1 [ ] Bold         4 [ ] Italics  7 [ ] Small Caps │ │   (■) Normal      │ ║", "{s}");
        assert_eq!(b[8], "║ │ 3 [ ] Dbl Undline  6 [ ] Shadow   9 [ ] Strikeout  │ │   ( ) Subscript   │ ║", "{s}");
        assert_eq!(b[10], "║ ┌────Relative Size───────────────────────────────────┐ ┌────Underline──────┐ ║", "{s}");
        assert_eq!(bg(&wp, "[ ] Bold"), SEL.bg);
        assert_ne!(bg(&wp, " OK "), SEL.bg);
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let (c, r) = find(&wp, "Sh", false);
        assert_eq!(g.cells[r * g.cols + c + 2].fg, MN.fg, "the a of Shadow");
        // S: Strikeout, out of the group, the focus on OK; then S is Size
        keys(&mut wp, "s");
        assert!(screen(&wp).contains("[X] Strikeout") && screen(&wp).contains("┌─3. Appearance"), "{}", screen(&wp));
        assert_eq!(bg(&wp, " OK "), SEL.bg);
        keys(&mut wp, "s");
        assert!(screen(&wp).contains("│ 12pt      ↓│"), "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        // R L: Large; P S: Superscript; U T: Tabs; 3 then 2: Underline
        keys(&mut wp, "rlpsut32");
        let s = screen(&wp);
        has_all(&s, &["(■) Large", "(■) Superscript", "[X] Tabs", "[X] Underline", "[X] Strikeout"]);
        // into Relative Size again: the focus on Large, the one marked
        keys(&mut wp, "4");
        assert_eq!(bg(&wp, "(■) Large"), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens());
        let c = codes(&wp);
        for w in ["[UND]", "[STKOUT]", "[LARGE]", "[SUPRSCPT]", "[Undrln:Spaces,Tabs]"] {
            assert!(c.contains(w), "no {w} in {c}");
        }
        crate::dlg::set(false);
    }

    /// Round 2.0.10: in a group as in 6.2: the arrows go from item to item
    /// (Right to the next column), Space marks and stays, Enter marks and
    /// leaves, Esc leaves and keeps what was marked, Tab leaves for the
    /// next place.  Tab at the top goes OK, Cancel, Font, Size, the four
    /// groups, Setup, Normal (only while something is not normal), Color...
    #[test]
    fn the_groups_and_the_focus_of_the_font_box() {
        use crate::dlg::SEL;
        let mut wp = open(F::Font, "a");
        f(&mut wp, F::Down, 1);
        assert_eq!(bg(&wp, "[ ] Underline"), SEL.bg);
        f(&mut wp, F::Right, 1);
        assert_eq!(bg(&wp, "[ ] Outline"), SEL.bg);
        keys(&mut wp, " ");
        assert_eq!(bg(&wp, "[X] Outline"), SEL.bg, "Space stays in the group");
        f(&mut wp, F::Left, 1);
        f(&mut wp, F::Enter, 1);
        assert!(screen(&wp).contains("[X] Underline") && screen(&wp).contains("┌─3. Appearance"), "{}", screen(&wp));
        assert_eq!(bg(&wp, " OK "), SEL.bg);
        keys(&mut wp, "3");
        assert_eq!(bg(&wp, "[ ] Bold"), SEL.bg, "the group starts on its first item");
        f(&mut wp, F::Esc, 1);
        assert!(wp.has_screens() && screen(&wp).contains("[X] Outline"), "Esc leaves the group only");
        // Tab from OK: Cancel, Font, Size, Appearance; Enter goes into it
        f(&mut wp, F::Tab, 1);
        assert_eq!(bg(&wp, " Cancel "), SEL.bg);
        f(&mut wp, F::Tab, 1);
        assert_eq!(bg(&wp, "Font ["), SEL.bg);
        f(&mut wp, F::Tab, 2);
        assert_eq!(bg(&wp, "Appearance"), SEL.bg);
        f(&mut wp, F::Enter, 1);
        assert_eq!(bg(&wp, "[ ] Bold"), SEL.bg);
        // Tab in the group: out of it, on Relative Size
        f(&mut wp, F::Tab, 1);
        assert_eq!(bg(&wp, "Relative Size"), SEL.bg, "{}", screen(&wp));
        assert!(screen(&wp).contains("┌─4. Relative Size"));
        // on past Position and Underline to Setup, Normal (Underline, Outline are on), Color..., OK
        f(&mut wp, F::Tab, 3);
        assert_eq!(bg(&wp, "Setup..."), SEL.bg);
        f(&mut wp, F::Right, 1);
        assert_eq!(bg(&wp, "Normal "), SEL.bg);
        f(&mut wp, F::Enter, 1);
        assert!(screen(&wp).contains("[ ] Underline") && screen(&wp).contains("[ ] Outline"), "{}", screen(&wp));
        // all normal: the focus on OK, Shift-Tab passes over Normal
        assert_eq!(bg(&wp, " OK "), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::MarRel, 1);
        assert_eq!(bg(&wp, "Color..."), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::MarRel, 1);
        assert_eq!(bg(&wp, "Setup..."), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        assert!(!wp.has_screens() && !codes(&wp).contains("[UND]"), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    /// Round 2.0.10: N is Normal, C is Color... (the box Color Selection); the mouse: an item, the
    /// title of a group, Cancel also from inside a group.
    #[test]
    fn normal_color_and_the_mouse_in_the_font_box() {
        use crate::dlg::SEL;
        let mut wp = open(F::Font, "3b3i");
        assert!(screen(&wp).contains("Bold, Italics"), "{}", screen(&wp));
        keys(&mut wp, "n");
        assert!(screen(&wp).contains("[ ] Bold") && screen(&wp).contains("[ ] Italics"), "{}", screen(&wp));
        keys(&mut wp, "c");
        assert!(screen(&wp).contains("═ Color Selection ═"), "{}", screen(&wp));
        f(&mut wp, F::Cancel, 1);
        // the mouse
        let mut wp = open(F::Font, "");
        click(&mut wp, "Underline");
        assert!(screen(&wp).contains("[X] Underline"), "{}", screen(&wp));
        click(&mut wp, "Relative Size");
        assert_eq!(bg(&wp, "(■) Normal    3"), SEL.bg, "{}", screen(&wp));
        click(&mut wp, "Cancel");
        assert!(!wp.has_screens() && !codes(&wp).contains("[UND]"), "{}", codes(&wp));
        let mut wp = open(F::Font, "");
        click(&mut wp, "Italics");
        click(&mut wp, " OK ");
        assert!(!wp.has_screens() && codes(&wp).contains("[ITALC]"), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    /// Round 2.0.10: black and white: the buttons between parentheses, OK
    /// in reverse; Normal, not available while all is normal, without them.
    #[test]
    fn the_font_box_in_black_and_white() {
        let wp = open(F::Font, "");
        crate::dlg::set_boxes(crate::mono::BOXES);
        let b = box_lines(&wp);
        crate::dlg::set_boxes(crate::dlg::STANDARD);
        let s = b.join("\n");
        assert!(b[17].starts_with("║  (Setup... Shft+F1)") && b[17].contains(" Normal ") && !b[17].contains("(Normal)"), "{s}");
        assert!(b[17].contains("(Color...)") && b[17].contains("( OK )") && b[17].contains("(Cancel)"), "{s}");
        let mut wp = open(F::Font, "3b");
        crate::dlg::set_boxes(crate::mono::BOXES);
        let b = box_lines(&wp);
        assert!(b[17].contains("(Normal)"), "{}", b.join("\n"));
        keys(&mut wp, "3");
        let b = box_lines(&wp);
        crate::dlg::set_boxes(crate::dlg::STANDARD);
        assert!(b[6].starts_with("║ │ 1 [X] Bold"), "{}", b.join("\n"));
        crate::dlg::set(false);
    }

    /// Round 2.0.10: the box on very small screens, in each of its states
    /// (a group, an open list, the focus on each place): no panic, no loop.
    #[test]
    fn the_font_box_on_tiny_screens() {
        for (rows, cols) in [(6, 20), (3, 10), (12, 40), (19, 79), (25, 30), (2, 2)] {
            for k in ["", "a", "r", "p", "u", "f", "s", "2", "\t", "3", "c"] {
                let mut wp = open(F::Font, "");
                wp.rows = rows;
                wp.cols = cols;
                match k {
                    "\t" => {
                        for _ in 0..12 {
                            f(&mut wp, F::Tab, 1);
                            let _ = screen(&wp);
                        }
                    }
                    _ => keys(&mut wp, k),
                }
                let _ = screen(&wp);
                for i in [F::Down, F::Right, F::Up, F::Left, F::Enter] {
                    f(&mut wp, i, 1);
                    let _ = screen(&wp);
                }
                wp.mouse(crate::ui::MouseKind::Down, 1, 1);
                let _ = screen(&wp);
                wp.close_menus();
            }
        }
        crate::dlg::set(false);
    }

    #[test]
    fn the_font_and_size_lists_of_the_font_box() {
        // (under test the list holds `TEST_FAMILIES`, whatever the system has)
        let other = "Georgia".to_string();
        let mut wp = open(F::Font, "1");
        let s = screen(&wp);
        assert!(s.contains("│*Courier New") && s.contains("│ Arial Black"), "the list is open:\n{s}");
        keys(&mut wp, &other);
        wp.input(Input::Func(F::Enter));
        let s = screen(&wp);
        assert!(s.contains(&format!("1. Font [ {}", other.chars().take(20).collect::<String>())), "{s}");
        // 2 Size: a typed size
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("│ 12pt      ↓│"), "{}", screen(&wp));
        keys(&mut wp, "10.5");
        assert!(screen(&wp).contains("│ 10.5      ↓│"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains(&format!("{other} 10.5pt")), "Resulting Font:\n{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens());
        assert!(codes(&wp).ends_with(&format!("[Font:{other} 10.5pt]")), "{}", codes(&wp));
        // Esc closes a list and changes nothing; Cancel closes the box
        let mut wp = open(F::Font, "2");
        keys(&mut wp, "20");
        wp.input(Input::Func(F::Esc));
        assert!(screen(&wp).contains("2. Size [ 12pt"), "{}", screen(&wp));
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.has_screens() && !codes(&wp).contains("[Font"), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn the_font_box_changes_a_block_and_the_underlining() {
        // 6 Underline, T: tabs are underlined from here on
        let mut wp = open(F::Font, "6t");
        assert!(screen(&wp).contains("[X] Tabs"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(codes(&wp).ends_with("[Undrln:Spaces,Tabs]"), "{}", codes(&wp));
        // Normal: the marks go
        let mut wp = open(F::Font, "3b3i");
        assert!(screen(&wp).contains("Bold, Italics"), "{}", screen(&wp));
        keys(&mut wp, "n");
        assert!(screen(&wp).contains("[ ] Bold") && screen(&wp).contains("[ ] Italics"), "{}", screen(&wp));
        // a block: the new size goes around it, the old one comes back behind it
        let mut wp = open(F::Font, "");
        wp.input(Input::Func(F::Cancel));
        wp.ed().block_anchor = Some(0);
        wp.input(Input::Func(F::Font));
        keys(&mut wp, "2");
        keys(&mut wp, "20");
        wp.input(Input::Func(F::Enter));
        keys(&mut wp, "3b");
        wp.input(Input::Func(F::Enter));
        let c = codes(&wp);
        assert!(c.starts_with("[Font:Courier New 20pt][BOLD]some text[bold][Font:Courier New 12pt]"), "{c}");
        crate::dlg::set(false);
    }

    /// Round 2.0.10, measured on the real 6.2 with a printer: 1 (or F)
    /// opens the font list over the box at once: an edit row for a name
    /// search, a line, nine names with the font in use marked `*` on the
    /// last row, a scroll bar; the numbers of the box hidden.  The arrows
    /// show the font in Resulting Font; Esc puts the old one back and Enter
    /// takes the new one, both with the focus on OK; Tab goes on to the
    /// Size field; a name typed and Enter takes the first that starts so.
    #[test]
    fn the_font_list_as_in_6_2() {
        use crate::dlg::SEL;
        let fams: Vec<String> = super::TEST_FAMILIES.iter().map(|s| s.to_string()).collect();
        let mut wp = open(F::Font, "1");
        let b = box_lines(&wp);
        let t = b.join("\n");
        assert_eq!(b[2], "║ ┌─────────┌────────────────────────────────────────┐───────────────────────┐ ║", "{t}");
        assert_eq!(b[3], "║ │    Font │                                       ↓│    Size [ 12pt      ↓]│ ║", "{t}");
        assert_eq!(b[4], "║ └─────────├──────────────────────────────────────┬─┤───────────────────────┘ ║", "{t}");
        assert_eq!(b[14], "║ ┌─Resultin└──────────────────────────────────────┴─┘───────────────────────┐ ║", "{t}");
        assert!(b[5].starts_with("║ ┌────Appea│"), "{t}");
        // the scroll bar and the frame of the list (columns 51 to 53)
        let col = |l: &str, c: usize| l.chars().nth(c).unwrap_or(' ');
        for (k, l) in b[5..14].iter().enumerate() {
            assert_eq!((col(l, 12), col(l, 51), col(l, 53)), ('│', '│', '│'), "row {k}\n{t}");
        }
        assert_eq!((col(&b[5], 52), col(&b[13], 52)), ('↑', '↓'), "{t}");
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        assert_eq!(g.cursor, Some((14, 6)), "the cursor in the edit row");
        let listed = crate::fontsetup::visible(fams.clone(), "Courier New");
        let k = listed.iter().position(|f| f == "Courier New");
        assert_eq!(k, Some(9), "{listed:?}");
        if let Some(k) = k.filter(|k| *k >= 8) {
            // the font in use on the last row, marked, highlighted
            assert!(b[13].starts_with("║ └─────────│*Courier New "), "{t}");
            assert_eq!(bg(&wp, "*Courier New"), SEL.bg);
            // Down: the next font in Resulting Font at once; Esc: back, focus on OK
            if let Some(next) = listed.get(k + 1) {
                f(&mut wp, F::Down, 1);
                assert!(box_lines(&wp)[15].starts_with(&format!("║ │ {next} 12pt")), "{}", screen(&wp));
                f(&mut wp, F::Esc, 1);
                assert!(box_lines(&wp)[15].starts_with("║ │ Courier New 12pt") && box_lines(&wp)[3].contains("1. Font [ Courier New"), "{}", screen(&wp));
                assert_eq!(bg(&wp, " OK "), SEL.bg);
                // Down and Enter: taken, focus on OK
                keys(&mut wp, "f");
                f(&mut wp, F::Down, 1);
                f(&mut wp, F::Enter, 1);
                assert!(box_lines(&wp)[3].contains(&format!("1. Font [ {}", next.chars().take(20).collect::<String>())), "{}", screen(&wp));
                assert_eq!(bg(&wp, " OK "), SEL.bg);
            }
        }
        // Enter on the Font field (Tab from Cancel) opens the list; Enter at once changes nothing
        let mut wp = open(F::Font, "");
        f(&mut wp, F::Tab, 2);
        f(&mut wp, F::Enter, 1);
        assert!(box_lines(&wp)[4].contains("├──"), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert!(box_lines(&wp)[3].contains("1. Font [ Courier New ") && bg(&wp, " OK ") == SEL.bg, "{}", screen(&wp));
        // Tab in the list: the Size field opens for editing
        keys(&mut wp, "1");
        f(&mut wp, F::Tab, 1);
        assert!(box_lines(&wp)[3].contains("Size │ 12pt      ↓│"), "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        // a name typed: the first that starts so; Enter takes it
        let (start, first) = ("Tim", "Times New Roman");
        keys(&mut wp, "1");
        keys(&mut wp, start);
        assert!(box_lines(&wp)[3].contains(&format!("│ {start} ")), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert!(box_lines(&wp)[15].starts_with(&format!("║ │ {first} 12pt")), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert!(codes(&wp).ends_with(&format!("[Font:{first} 12pt]")), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    /// Review 2B 3: a name search shows the font it finds in Resulting
    /// Font at once, as the arrows do, and Enter or F7 takes what is
    /// shown; letters that match no name keep the last font found shown
    /// (and taken); Esc puts the old one back.
    #[test]
    fn the_name_search_shows_what_it_takes() {
        let mut wp = open(F::Font, "f");
        keys(&mut wp, "ar");
        assert!(box_lines(&wp)[15].starts_with("║ │ Arial 12pt "), "{}", screen(&wp));
        f(&mut wp, F::Exit, 1);
        assert!(!wp.has_screens());
        assert_eq!(codes(&wp), "some text[Font:Arial 12pt]");
        // a typo: the last name found stays shown, and is what Enter takes
        let mut wp = open(F::Font, "f");
        keys(&mut wp, "boq");
        assert!(box_lines(&wp)[15].starts_with("║ │ Bodoni MT 12pt "), "{}", screen(&wp));
        keys(&mut wp, "qq");
        assert!(box_lines(&wp)[15].starts_with("║ │ Bodoni MT 12pt "), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert!(box_lines(&wp)[3].contains("1. Font [ Bodoni MT "), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert_eq!(codes(&wp), "some text[Font:Bodoni MT 12pt]");
        // Esc after a search: the old font back, nothing put in
        let mut wp = open(F::Font, "f");
        keys(&mut wp, "ver");
        assert!(box_lines(&wp)[15].starts_with("║ │ Verdana 12pt "), "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        assert!(box_lines(&wp)[15].starts_with("║ │ Courier New 12pt "), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert_eq!(codes(&wp), "some text");
        crate::dlg::set(false);
    }

    /// Review 2B 4 and 5: the list of sizes opens with the bar on the size
    /// in use (Enter there keeps it), or on the nearest size below one the
    /// list does not have, which is then shown and taken; a click on the ↓
    /// of the open Size field opens the list.
    #[test]
    fn the_size_list_opens_on_the_size_it_shows() {
        use crate::dlg::SEL;
        // 12pt: the bar on 12; Down, Enter: 13 is shown and taken
        let mut wp = open(F::Font, "s");
        f(&mut wp, F::Down, 1);
        assert_eq!(bg(&wp, " 12       │"), SEL.bg, "{}", screen(&wp));
        assert!(box_lines(&wp)[15].starts_with("║ │ Courier New 12pt "), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        f(&mut wp, F::Enter, 1);
        assert_eq!(codes(&wp), "some text", "Enter on the size in use changes nothing");
        let mut wp = open(F::Font, "s");
        f(&mut wp, F::Down, 2);
        let shown = box_lines(&wp)[15].clone();
        let bar = super::POINTS[super::POINTS.iter().position(|&p| p == 12).unwrap() + 1];
        assert!(shown.starts_with(&format!("║ │ Courier New {bar}pt ")), "{}", screen(&wp));
        f(&mut wp, F::Exit, 1);
        assert_eq!(codes(&wp), format!("some text[Font:Courier New {bar}pt]"));
        // 10.5pt (not in the list): no bar, 10.5 shown, and Enter keeps it
        // (as the real 6.2: review 3B, 10)
        let mut wp = open(F::Font, "s10.5");
        f(&mut wp, F::Enter, 2);
        wp.input(Input::Func(F::Font));
        keys(&mut wp, "s");
        f(&mut wp, F::Down, 1);
        assert_ne!(bg(&wp, " 10       │"), SEL.bg, "{}", screen(&wp));
        assert_ne!(bg(&wp, " 11       │"), SEL.bg, "{}", screen(&wp));
        assert!(box_lines(&wp)[15].starts_with("║ │ Courier New 10.5pt "), "{}", screen(&wp));
        f(&mut wp, F::Enter, 2);
        assert!(codes(&wp).ends_with("[Font:Courier New 10.5pt]"), "{}", codes(&wp));
        // Down from there: the size above it (11), Up: the one below (10)
        for (k, want) in [(F::Down, 11), (F::Up, 10)] {
            wp.input(Input::Func(F::Font));
            keys(&mut wp, "s");
            f(&mut wp, F::Down, 1);
            f(&mut wp, k, 1);
            assert_eq!(bg(&wp, &format!(" {want}       │")), SEL.bg, "{}", screen(&wp));
            assert!(box_lines(&wp)[15].starts_with(&format!("║ │ Courier New {want}pt ")), "{}", screen(&wp));
            f(&mut wp, F::Esc, 2);
            f(&mut wp, F::Esc, 1);
            assert!(!wp.has_screens());
        }
        // the ↓ of the open field: the list opens (the field stays open)
        let mut wp = open(F::Font, "s");
        let (c, r) = find(&wp, "↓││ ║", true);
        wp.mouse(crate::ui::MouseKind::Down, c, r);
        assert!(screen(&wp).contains("─┬─┤") && wp.has_screens(), "{}", screen(&wp));
        assert_eq!(bg(&wp, " 12       │"), SEL.bg, "{}", screen(&wp));
        crate::dlg::set(false);
    }

    /// Round 2.0.10, measured on the real 6.2: 2 (or S) opens the Size
    /// field in a frame of its own, the value selected: what is typed
    /// takes its place, Enter takes it and puts the focus on OK.  Down
    /// opens the list of sizes (right-aligned numbers, a scroll bar), whose
    /// arrows show the size in Resulting Font.  The closed field and
    /// Resulting Font show whole sizes right-aligned (` 8pt`).  A change of
    /// the size alone gives a font code with the same name (there is no
    /// code for the size alone).
    #[test]
    fn the_size_field_and_list_as_in_6_2() {
        use crate::dlg::SEL;
        let mut wp = open(F::Font, "2");
        let b = box_lines(&wp);
        let t = b.join("\n");
        assert_eq!(b[2], "║ ┌────────────────────────────────────────────────────────────┌────────────┐┐ ║", "{t}");
        assert!(b[3].starts_with("║ │    Font [ Courier New") && b[3].ends_with("↓]    Size │ 12pt      ↓││ ║"), "{t}");
        assert_eq!(b[4], "║ └────────────────────────────────────────────────────────────└────────────┘┘ ║", "{t}");
        assert_eq!(bg(&wp, "12pt      ↓│"), SEL.bg, "the value selected");
        keys(&mut wp, "14");
        assert!(box_lines(&wp)[3].contains("Size │ 14        ↓│"), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        let b = box_lines(&wp);
        assert!(b[3].ends_with("2. Size [ 14pt      ↓]│ ║") && b[15].starts_with("║ │ Courier New 14pt "), "{}", b.join("\n"));
        assert_eq!(bg(&wp, " OK "), SEL.bg);
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens());
        assert_eq!(codes(&wp), "some text[Font:Courier New 14pt]");
        // Down: the list, the bar on the size in use (review 2B 4); Down
        // again: 13, shown at once
        let mut wp = open(F::Font, "2");
        f(&mut wp, F::Down, 1);
        let b = box_lines(&wp);
        let t = b.join("\n");
        assert!(b[4].ends_with("─├──────────┬─┤┘ ║"), "{t}");
        assert!(b[5].ends_with("│  6       │↑│┐ ║") && b[13].ends_with("│ 14       │↓│┘ ║"), "{t}");
        assert!(b[14].ends_with("└──────────┴─┘┐ ║"), "{t}");
        assert!(b[15].starts_with("║ │ Courier New 12pt "), "{t}");
        assert_eq!(bg(&wp, " 12       │"), SEL.bg);
        f(&mut wp, F::Down, 1);
        assert!(box_lines(&wp)[15].starts_with("║ │ Courier New 13pt "), "{}", screen(&wp));
        assert_eq!(bg(&wp, " 13       │"), SEL.bg);
        f(&mut wp, F::Enter, 1);
        assert!(box_lines(&wp)[3].ends_with("2. Size [ 13pt      ↓]│ ║"), "{}", screen(&wp));
        assert_eq!(bg(&wp, " OK "), SEL.bg);
        // Esc in the list: the old size back
        keys(&mut wp, "s");
        f(&mut wp, F::Down, 4);
        f(&mut wp, F::Esc, 1);
        assert!(box_lines(&wp)[3].ends_with("2. Size [ 13pt      ↓]│ ║"), "{}", screen(&wp));
        // a click on a size in the list takes it; the arrow of the field opens the list
        let mut wp = open(F::Font, "");
        let (c, r) = find(&wp, "↓]│ ║", true);
        wp.mouse(crate::ui::MouseKind::Down, c, r);
        assert!(box_lines(&wp)[5].ends_with("│  6       │↑│┐ ║"), "{}", screen(&wp));
        click(&mut wp, " 10       │");
        assert!(box_lines(&wp)[3].ends_with("2. Size [ 10pt      ↓]│ ║"), "{}", screen(&wp));
        // the arrow of the scroll bar moves; a click outside ends the list as Enter
        keys(&mut wp, "2");
        f(&mut wp, F::Down, 1);
        let (c, r) = find(&wp, "│↓│", true);
        wp.mouse(crate::ui::MouseKind::Down, c + 1, r);
        assert!(box_lines(&wp)[15].starts_with("║ │ Courier New 11pt "), "{}", screen(&wp));
        wp.mouse(crate::ui::MouseKind::Down, 5, 24);
        assert!(box_lines(&wp)[3].ends_with("2. Size [ 11pt      ↓]│ ║") && wp.has_screens(), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    /// Review B 8: a size that is not in the list stays as it is when its
    /// field is opened and left with Enter, Tab or Esc, or its list with
    /// Esc.  (The list opens shown from the nearest size below it, with
    /// no bar, and Enter keeps it: `the_size_list_opens_on_the_size_it_shows`.)
    #[test]
    fn a_size_not_in_the_list_stays() {
        let mut wp = open(F::Font, "s10.5");
        f(&mut wp, F::Enter, 2);
        assert_eq!(codes(&wp), "some text[Font:Courier New 10.5pt]");
        for (k, ks) in [("s", vec![F::Enter]), ("s", vec![F::Down, F::Esc]), ("s", vec![F::Tab]), ("2", vec![F::Esc])] {
            wp.input(Input::Func(F::Font));
            keys(&mut wp, k);
            for i in &ks {
                f(&mut wp, *i, 1);
            }
            assert!(screen(&wp).contains("Courier New 10.5pt"), "{k} {ks:?}\n{}", screen(&wp));
            f(&mut wp, F::Exit, 1);
            assert!(!wp.has_screens());
            assert_eq!(codes(&wp), "some text[Font:Courier New 10.5pt]", "{k} {ks:?}");
        }
        crate::dlg::set(false);
    }

    /// Round 2.0.10, measured on the real 6.2: C opens Color Selection over
    /// the Font box (drawn inactive under it): the palette, 1 Select,
    /// 2 Shade, 3 Custom Color, N Name Search, red, green and blue of the
    /// colour highlighted; Graphics Mode dim.  Select comes back to the
    /// Font box with what was marked there, the colour code already in at
    /// the cursor (Cancel of the Font box keeps it, as in 6.2); Esc comes
    /// back with nothing put in.
    #[test]
    fn color_selection_over_the_font_box() {
        use crate::dlg::SEL;
        let mut wp = open(F::Font, "3b");
        wp.settings.font.palette = String::new();
        keys(&mut wp, "c");
        let s = screen(&wp);
        let b: Vec<&str> = s.lines().collect();
        assert!(b[3].starts_with("┌──────╔═══") && b[3].contains("═ Color Selection ═") && b[3].ends_with("╗────────┐"), "{s}");
        assert!(b[5].starts_with("│ ┌────║ ┌────Palette Colors────┬─┐"), "{s}");
        assert!(b[6].starts_with("│ │    ║ │Black                 │↑│  1.→Select ") || b[6].contains("║ │Black                 │↑│  1.→Select "), "{s}");
        for w in ["2. Shade (% of Color):  100  ▲▼", "3. Custom Color...", "N. Name Search", "    Red        0", "Graphics Mode", " Close ", " Cancel "] {
            assert!(s.contains(w), "no {w} in\n{s}");
        }
        let col = |l: &str, w: &str| l[..l.find(w).unwrap()].chars().count();
        assert_eq!((col(b[3], "╔"), col(b[6], "Black"), col(b[6], "1.→")), (7, 10, 37), "{s}");
        // the values follow the highlight: Red 255
        f(&mut wp, F::Down, 1);
        assert!(screen(&wp).contains("    Red        171"), "{}", screen(&wp));
        // Tab: Close, Cancel (past Shade and Graphics Mode); the 1 at the list then
        f(&mut wp, F::Tab, 1);
        let s = screen(&wp);
        assert!(s.contains("┌─1. Palette Colors") && !s.contains("1.→Select") && s.contains("     Select"), "{s}");
        assert_eq!(bg(&wp, "Close "), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Tab, 2);
        assert_eq!(bg(&wp, "Red                   │"), SEL.bg, "{}", screen(&wp));
        // Esc: back to the Font box, Bold still marked, nothing put in
        f(&mut wp, F::Esc, 1);
        assert!(screen(&wp).contains("═ Font ═") && screen(&wp).contains("[X] Bold") && !screen(&wp).contains("Color Selection"), "{}", screen(&wp));
        assert_eq!(codes(&wp), "some text");
        // Select (1): the code in at once; back to the Font box, focus on OK
        keys(&mut wp, "c");
        f(&mut wp, F::Down, 2);
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("═ Font ═") && screen(&wp).contains("[X] Bold"), "{}", screen(&wp));
        assert_eq!(codes(&wp), "some text[Color:Green]");
        assert_eq!(bg(&wp, " OK "), SEL.bg);
        // Cancel of the Font box keeps the colour (as 6.2), OK adds Bold behind it
        let mut w2 = open(F::Font, "c");
        f(&mut w2, F::Down, 1);
        keys(&mut w2, "1");
        f(&mut w2, F::Esc, 1);
        assert!(!w2.has_screens() && codes(&w2) == "some text[Color:Red]", "{}", codes(&w2));
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && codes(&wp) == "some text[Color:Green][BOLD][bold]", "{}", codes(&wp));
        // 3 Custom Color: red, green and blue; F7 back to the Font box with the code
        let mut wp = open(F::Font, "c3");
        assert!(screen(&wp).contains("Mixture"), "{}", screen(&wp));
        keys(&mut wp, "2");
        keys(&mut wp, "10");
        f(&mut wp, F::Enter, 1);
        keys(&mut wp, "20");
        f(&mut wp, F::Enter, 1);
        keys(&mut wp, "30");
        f(&mut wp, F::Enter, 1);
        f(&mut wp, F::Exit, 1);
        assert!(screen(&wp).contains("═ Font ═"), "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        assert_eq!(codes(&wp), "some text[Color:10%,20%,30%]");
        crate::dlg::set(false);
    }

    /// Review 2B 9: a palette colour at a shade, kept in percent, is the
    /// same palette colour and shade when Color Selection opens again (not
    /// a colour of its own because of the rounding).
    #[test]
    fn a_shaded_palette_colour_is_known_again() {
        let mut wp = open(F::Font, "");
        wp.settings.font.palette = String::new();
        keys(&mut wp, "c");
        f(&mut wp, F::Down, 1);
        keys(&mut wp, "250");
        f(&mut wp, F::Enter, 1);
        keys(&mut wp, "1");
        assert!(codes(&wp).starts_with("some text[Color:") && codes(&wp).contains(",50%,50%]"), "{}", codes(&wp));
        keys(&mut wp, "c");
        let s = screen(&wp);
        assert!(s.contains("Shade (% of Color):  50 "), "{s}");
        assert_eq!(bg(&wp, "Red                   │"), crate::dlg::SEL.bg, "{s}");
        f(&mut wp, F::Esc, 2);
        crate::dlg::set(false);
    }

    /// Color... with Block on: as 6.2, the colour goes before the block and
    /// the colour in force at its end behind it; the block goes off with
    /// the Font box.
    #[test]
    fn color_selection_with_a_block() {
        let mut wp = open(F::Font, "");
        wp.input(Input::Func(F::Cancel));
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 4;
        wp.input(Input::Func(F::Font));
        keys(&mut wp, "c");
        f(&mut wp, F::Down, 1);
        keys(&mut wp, "1");
        assert!(wp.has_screens() && wp.ed_ref().block_anchor.is_some());
        assert_eq!(codes(&wp), "[Color:Red]some[Color:Black] text");
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_none());
        assert_eq!(codes(&wp), "[Color:Red]some[Color:Black] text");
        crate::dlg::set(false);
    }

    /// Review B 7: F7 in Font Setup comes back to the Font box with what
    /// was marked there (Esc did already).
    #[test]
    fn f7_in_font_setup_comes_back_to_the_font_box() {
        let mut wp = open(F::Font, "3b");
        wp.input(Input::Func(F::Setup));
        assert!(screen(&wp).contains("Font Setup"), "{}", screen(&wp));
        f(&mut wp, F::Exit, 1);
        assert!(screen(&wp).contains("═ Font ═") && screen(&wp).contains("[X] Bold") && !screen(&wp).contains("Font Setup"), "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        keys(&mut wp, "X");
        assert_eq!(codes(&wp), "some text[BOLD]X[bold]");
        crate::dlg::set(false);
    }

    /// Review B 11, checked on the real 6.2 first: with a block, a size
    /// change leaves the cursor where it was in the block, before the code
    /// that ends the new size, so that text typed next is in the new size
    /// (6.2: `[+Font Size:14pt]AbcX[-Font Size:12pt]`); a block made
    /// backwards leaves it after the first code.  We do the same.
    #[test]
    fn a_size_change_on_a_block_leaves_the_cursor_as_6_2() {
        for back in [false, true] {
            let mut wp = open(F::Font, "");
            wp.input(Input::Func(F::Cancel));
            if back {
                wp.ed().block_anchor = Some(4);
                wp.ed().cursor = 0;
            } else {
                wp.ed().block_anchor = Some(0);
                wp.ed().cursor = 4;
            }
            wp.input(Input::Func(F::Font));
            keys(&mut wp, "214");
            f(&mut wp, F::Enter, 2);
            keys(&mut wp, "X");
            let want = if back { "[Font:Courier New 14pt]Xsome[Font:Courier New 12pt] text" } else { "[Font:Courier New 14pt]someX[Font:Courier New 12pt] text" };
            assert_eq!(codes(&wp), want);
        }
        crate::dlg::set(false);
    }

    /// Review B 2: the key habits of 2.0.9 in the Font box now mean what
    /// they mean in 6.2; none of them loses or changes text.
    #[test]
    fn old_key_habits_lose_no_text() {
        let runs: [(&str, &[F]); 8] = [("us", &[F::Enter]), ("p2", &[F::Enter]), ("b", &[F::Enter]), ("bi", &[F::Tab]), ("h12", &[F::Enter, F::Enter]), ("l3", &[F::Enter]), ("s14", &[F::Enter, F::Enter]), ("f", &[F::Down, F::Enter, F::Enter])];
        for (k, then) in runs {
            let mut wp = open(F::Font, k);
            for i in then {
                f(&mut wp, *i, 1);
            }
            while wp.has_screens() {
                f(&mut wp, F::Esc, 1);
            }
            assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "some text", "{k}: {}", codes(&wp));
        }
        crate::dlg::set(false);
    }

    /// Round 2.0.10: the lists, the Size field and Color Selection on very
    /// small screens and under the mouse anywhere: no panic, no loop.
    #[test]
    fn the_lists_on_tiny_screens_and_under_the_mouse() {
        for (rows, cols) in [(6, 20), (3, 10), (12, 40), (19, 79), (25, 30), (2, 2), (1, 1), (8, 80)] {
            for k in ["1", "2", "c", "1Tim", "s14"] {
                let mut wp = open(F::Font, k);
                wp.rows = rows;
                wp.cols = cols;
                if k == "2" {
                    f(&mut wp, F::Down, 1);
                }
                let _ = screen(&wp);
                for i in [F::Down, F::PgDn, F::End, F::Up, F::Home, F::Tab] {
                    f(&mut wp, i, 1);
                    let _ = screen(&wp);
                }
                for (c, r) in [(0, 0), (1, 1), (cols / 2, rows / 2), (cols.saturating_sub(1), rows.saturating_sub(1)), (13, 8), (52, 8), (52, 16), (66, 9)] {
                    wp.mouse(crate::ui::MouseKind::Down, c, r);
                    let _ = screen(&wp);
                }
                wp.close_menus();
            }
        }
        // the mouse at 80 x 25 on every cell of the open font list
        let mut wp = open(F::Font, "1");
        for r in 4..20 {
            for c in [12, 13, 30, 51, 52, 53, 60] {
                if !wp.has_screens() {
                    wp.input(Input::Func(F::Font));
                }
                if !screen(&wp).contains("├──") {
                    keys(&mut wp, "1");
                }
                wp.mouse(crate::ui::MouseKind::Down, c, r);
                let _ = screen(&wp);
            }
        }
        wp.close_menus();
        crate::dlg::set(false);
    }

    #[test]
    fn the_print_box_is_laid_out_as_in_6_2() {
        let wp = open(F::Print, "");
        let s = screen(&wp);
        has_all(&s, &["═ Print ═", "┌─Current Printer", "Select...", "┌─Print─", "1. (■) Full Document", "2. ( ) Page", "3. ( ) Document on Disk...", "4. ( ) Multiple Pages...", "5. ( ) Blocked Text"]);
        has_all(&s, &["┌─Output Options", "[ ] Print Job Graphically", "Number of Copies:", "Generated by", "Blue Screen Writer 51", "Output Options...", "No Options"]);
        has_all(&s, &["┌─Options", "6. Control Printer...", "7. Print Preview...", "8. Initialize Printer", "┌─Document Settings", "Text Quality", "Graphics Quality", "Print Color"]);
        has_all(&s, &["Setup... Shft+F1", "Print ", "Close", "Cancel"]);
        assert!(!s.contains("Fax") && !s.contains("Binding"), "{s}");
        crate::dlg::set(false);
    }

    #[test]
    fn the_print_box_marks_with_the_number_and_prints_with_print() {
        let printed = |wp: &Wp| wp.message.as_deref().is_some_and(|m| m.contains("Not printed"));
        // 2 marks Page and prints nothing yet; Enter (Print) prints it
        let mut wp = open(F::Print, "2");
        assert!(wp.has_screens() && !printed(&wp));
        assert!(screen(&wp).contains("2. (■) Page") && screen(&wp).contains("1. ( ) Full"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens() && printed(&wp), "{:?}", wp.message);
        // 5 Blocked Text is dim without a block and marked with one
        let mut wp = open(F::Print, "5");
        assert!(screen(&wp).contains("1. (■) Full"), "{}", screen(&wp));
        wp.input(Input::Func(F::Exit));
        assert!(!wp.has_screens() && !printed(&wp));
        wp.ed().block_anchor = Some(0);
        wp.input(Input::Func(F::Print));
        assert!(screen(&wp).contains("5. (■) Blocked Text"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(printed(&wp) && wp.message.as_deref().is_some_and(|m| m.contains("of Block")), "{:?}", wp.message);
        // Close keeps what was changed, Cancel puts it back
        let mut wp = open(F::Print, "jl");
        assert!(screen(&wp).contains("[X] Print Job Graphically") && screen(&wp).contains("[Black"), "{}", screen(&wp));
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.settings.print_graphically && !crate::print::print_black());
        wp.input(Input::Func(F::Print));
        keys(&mut wp, "l");
        wp.input(Input::Func(F::Exit));
        assert!(crate::print::print_black());
        wp.input(Input::Func(F::Print));
        keys(&mut wp, "l");
        wp.input(Input::Func(F::Exit));
        assert!(!crate::print::print_black());
        crate::dlg::set(false);
    }

    /// Where `w` begins on the screen (`last`: in the lowest line that has it).
    fn find(wp: &Wp, w: &str, last: bool) -> (usize, usize) {
        let s = screen(wp);
        let mut lines = s.lines().enumerate().filter(|(_, l)| l.contains(w));
        let found = if last { lines.last() } else { lines.next() };
        let (r, line) = found.unwrap_or_else(|| panic!("no {w} in\n{s}"));
        (line[..line.find(w).unwrap()].chars().count(), r)
    }

    /// The background of the cell where `w` begins on the screen (a `w`
    /// that ends in a blank: its lowest line, the buttons).
    fn bg(wp: &Wp, w: &str) -> crate::grid::Rgb {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let (c, r) = find(wp, w, w.ends_with(' '));
        g.cells[r * g.cols + c].bg
    }

    fn click(wp: &mut Wp, w: &str) {
        let (c, r) = find(wp, w, w.ends_with(' '));
        wp.mouse(crate::ui::MouseKind::Down, c + 1, r);
    }

    fn f(wp: &mut Wp, k: F, n: usize) {
        for _ in 0..n {
            wp.input(Input::Func(k));
        }
    }

    /// Round 2.0.6: the Print box has the focus of 6.2: it starts on Print,
    /// Tab goes round the choices and buttons (past Blocked Text without a
    /// block), Enter or Space does what has it; the mouse as the keys.
    #[test]
    fn the_print_box_has_a_focus_and_the_mouse() {
        use crate::dlg::SEL;
        let printed = |wp: &Wp| wp.message.as_deref().is_some_and(|m| m.contains("Not printed"));
        let mut wp = open(F::Print, "");
        assert_eq!(bg(&wp, " Print "), SEL.bg);
        // Tab: Close; Enter closes without printing
        f(&mut wp, F::Tab, 1);
        assert_eq!(bg(&wp, " Close "), SEL.bg);
        assert_ne!(bg(&wp, " Print "), SEL.bg);
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && !printed(&wp));
        // from Print: Cancel, Select, 1 to 4, then Print Job Graphically (5 is passed)
        let mut wp = open(F::Print, "");
        f(&mut wp, F::Tab, 7);
        assert_eq!(bg(&wp, "Multiple Pages"), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Tab, 1);
        assert_eq!(bg(&wp, "Print Job Graphically"), SEL.bg, "{}", screen(&wp));
        keys(&mut wp, " ");
        assert!(wp.settings.print_graphically);
        // Shift-Tab back to 2 Page, Enter marks it; Down to Print (from Setup) and Enter prints it
        f(&mut wp, F::MarRel, 3);
        assert_eq!(bg(&wp, "Page"), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert!(screen(&wp).contains("2. (■) Page") && wp.has_screens());
        f(&mut wp, F::Up, 6);
        assert_eq!(bg(&wp, "Setup..."), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Down, 1);
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && printed(&wp), "{:?}", wp.message);
        // the mouse: a choice marks it, Print prints whatever has the focus, Cancel puts back
        let mut wp = open(F::Print, "");
        click(&mut wp, "Page");
        assert!(screen(&wp).contains("2. (■) Page"));
        f(&mut wp, F::Tab, 2);
        click(&mut wp, " Print ");
        assert!(!wp.has_screens() && printed(&wp), "{:?}", wp.message);
        let mut wp = open(F::Print, "");
        click(&mut wp, "Print Job Graphically");
        assert!(wp.settings.print_graphically);
        click(&mut wp, "Cancel");
        assert!(!wp.has_screens() && !wp.settings.print_graphically);
        // Document on Disk: the file prompt box with File List and QuickList
        let mut wp = open(F::Print, "3");
        let s = screen(&wp);
        has_all(&s, &["═ Document on Disk ═", "Document Name:", "File List... F5", "QuickList... F6", " OK ", " Cancel "]);
        f(&mut wp, F::Cancel, 2);
        crate::dlg::set(false);
        // 5.1: the prompt as before, F5 is List Files
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(F::Print));
        keys(&mut wp, "3");
        assert!(screen(&wp).lines().last().unwrap_or("").starts_with("Document name:"), "{}", screen(&wp));
        f(&mut wp, F::List, 1);
        assert!(screen(&wp).lines().last().unwrap_or("").starts_with("Dir "), "{}", screen(&wp));
    }

    #[test]
    fn binding_offset_is_in_printer_functions_of_6_2() {
        let mut wp = open(F::Format, "79");
        assert!(screen(&wp).contains("2. Binding Offset (Add to Margin)"), "{}", screen(&wp));
        keys(&mut wp, "2.5");
        wp.input(Input::Func(F::Enter));
        assert_eq!(crate::pagex::binding(&wp.ed_ref().doc), 600);
        assert!(screen(&wp).contains("0.5\""), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn format_boxes_have_the_frames_of_6_2() {
        let s = screen(&open(F::Format, "2"));
        has_all(&s, &["┌─Document Margins", "│ 1. Left Margin", "│ 4. Bottom Margin", "┌─Paragraph Margins", "│ 8. Paragraph Spacing"]);
        let row = |s: &str, w: &str| s.lines().position(|l| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
        // the bottom of the last frame stands right above the buttons
        assert_eq!(row(&s, "Cancel") - 1, s.lines().collect::<Vec<_>>().iter().rposition(|l| l.contains("└───")).unwrap(), "{s}");
        let s = screen(&open(F::Format, "1"));
        has_all(&s, &["┌─Hyphenation", "6. [ ] Hyphenation", "7. Hyphenation Zone", "1. Tab Set", "8. Line Height"]);
        let s = screen(&open(F::Format, "3"));
        has_all(&s, &["┌─Center Page (Top to Bottom)", "2. [ ] Center Current Page", "3. [ ] Center Pages", "┌─Paper Sizes", "4. Paper Size/Type...", "7. Envelope", "8. Double-sided Printing", "9. Suppress", "┌─F. Force Page", "( ) Odd"]);
        assert!(s.lines().count() <= 25 && row(&s, "Cancel") < 25, "{s}");
        // a short screen: the same items without the frames
        let mut wp = open(F::Format, "2");
        wp.rows = 16;
        let s = screen(&wp);
        assert!(s.contains("8. Paragraph Spacing") && !s.contains("Document Margins"), "{s}");
        crate::dlg::set(false);
    }
}
