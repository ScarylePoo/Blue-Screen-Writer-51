//! The lists Specific Codes (Shift-F5) and Search Codes (F5) of the Search
//! boxes of the 6.2 interface, and the small boxes that ask for the value
//! of a specific code, as measured on the real 6.2 (round 2.0.11):
//!
//! * The list stands at the right over the Search box (which goes grey):
//!   an edit row for a name search, the entries with a scroll bar,
//!   `→ Select` and `Close` (Search Codes also `Add F9`, which puts the
//!   code in and keeps the list open).  Specific Codes holds fourteen
//!   entries in Search, thirteen in Search and Replace (no Style).
//! * Choosing an entry of Specific Codes takes the list away; the Search
//!   box stays grey behind a box `<Code> Search` (`… Search and Replace`)
//!   that asks the value: a field (margins, size, spacing, overstrike), a
//!   drop-down list (Font, Style) or radio buttons (Justification, the
//!   advances), with OK and Cancel (and `Search and Delete F4` in
//!   Replace).  Enter in a field goes on to the next place; OK puts the
//!   code with its value into Search For (and Replace With) and the
//!   focus on Search F2; Esc or Cancel goes back to the list.

use crate::dlg;
use crate::doc::*;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::search62::{self as s62, Field};
use crate::ui::{HitAction, Wp};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// a distance (margins, margin adjustments)
    Measure,
    /// Font Size
    Points,
    /// Line Spacing
    Spacing,
    Ovrstk,
    /// a drop-down list of the fonts
    Font,
    /// a drop-down list of the styles of the document
    Style,
    /// radio buttons
    Just,
    HAdv,
    VAdv,
}

/// An entry of Specific Codes: its name in the list, the name of its box,
/// what it asks, where its box stands on the 80×25 screen (column, row in
/// Search, row in Search and Replace).
pub struct Entry {
    pub name: &'static str,
    pub title: &'static str,
    pub kind: Kind,
    x: usize,
    y: usize,
    yr: usize,
}

const fn e(name: &'static str, title: &'static str, kind: Kind, x: usize, y: usize, yr: usize) -> Entry {
    Entry { name, title, kind, x, y, yr }
}

/// The entries of Specific Codes in 6.2's order (runs S1list, S1rep).
pub const ENTRIES: [Entry; 14] = [
    e("Bot Mar", "Bottom Margin", Kind::Measure, 14, 9, 8),
    e("Font", "Font", Kind::Font, 1, 7, 4),
    e("Font Size", "Font Size", Kind::Points, 15, 9, 8),
    e("HAdv", "Horizontal Advance", Kind::HAdv, 15, 8, 5),
    e("Just", "Justification", Kind::Just, 15, 5, 3),
    e("Lft Mar", "Left Margin", Kind::Measure, 14, 9, 8),
    e("Lft Mar Adj", "Left Margin Adjustment", Kind::Measure, 14, 9, 8),
    e("Ln Spacing", "Line Spacing", Kind::Spacing, 15, 9, 8),
    e("Ovrstk", "Overstrike", Kind::Ovrstk, 3, 9, 8),
    e("Rgt Mar", "Right Margin", Kind::Measure, 14, 9, 8),
    e("Rgt Mar Adj", "Right Margin Adjustment", Kind::Measure, 14, 9, 8),
    e("Style", "Style", Kind::Style, 1, 7, 7),
    e("Top Mar", "Top Margin", Kind::Measure, 14, 9, 8),
    e("VAdv", "Vertical Advance", Kind::VAdv, 15, 8, 5),
];

/// The radio buttons of an entry: label, the code (or value) each stands for.
fn radios(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Just => &[("~Left", "Left"), ("~Center", "Center"), ("~Right", "Right"), ("~Full", "Full"), ("Full, ~All Lines", "Full, All Lines")],
        Kind::HAdv => &[("~Left from Cursor:", "AdvLft"), ("~Right from Cursor:", "AdvRgt"), ("~From Left Edge of Page:", "AdvToPos")],
        Kind::VAdv => &[("~Up from Cursor:", "AdvUp"), ("~Down from Cursor:", "AdvDn"), ("From ~Top of Page:", "AdvToLn")],
        _ => &[],
    }
}

/// (tests) What the radio buttons of a box answer to: their numbers and
/// marked letters.
#[cfg(test)]
pub fn radio_answers(kind: Kind) -> crate::dlg::Answers {
    radios(kind).iter().enumerate().map(|(k, r)| dlg::answer(char::from(b'1' + k as u8), r.0)).collect()
}

// ================================================================ the list

/// What the list did.
pub enum ListOut {
    Keep,
    Close,
    /// Select: put this in and close the list (Search Codes)
    Insert(String),
    /// Add F9: put this in, the list stays
    Add(String),
    /// an entry of Specific Codes was chosen: ask its value
    Value(usize),
}

/// Specific Codes or Search Codes.
pub struct CodeList {
    specific: bool,
    /// (what the list shows, what goes into the text: the search text of
    /// a code, or the number of an entry of `ENTRIES`)
    items: Vec<(String, String)>,
    sel: usize,
    /// the name typed for a name search
    typed: String,
    /// 0 the list, 1 Add (Search Codes), 2 Select, 3 Close
    focus: usize,
}

/// The name 6.2 gives a code that our list names by a sign.
fn label_of(token: &str) -> String {
    let t = &token[1..token.len() - 1];
    match t {
        " " => "HSpace".into(),
        "-" => "- Hyphen".into(),
        _ => t.to_string(),
    }
}

impl CodeList {
    pub fn new(specific: bool, replace: bool) -> CodeList {
        let items = if specific {
            ENTRIES.iter().enumerate().filter(|(_, e)| !(replace && e.kind == Kind::Style)).map(|(k, e)| (e.name.to_string(), k.to_string())).collect()
        } else {
            s62::code_items().into_iter().map(|t| (label_of(&t), t)).collect()
        };
        CodeList { specific, items, sel: 0, typed: String::new(), focus: 0 }
    }

    fn choose(&self) -> ListOut {
        let Some((_, v)) = self.items.get(self.sel) else { return ListOut::Keep };
        if self.specific { v.parse().map_or(ListOut::Keep, ListOut::Value) } else { ListOut::Insert(v.clone()) }
    }

    fn add(&self) -> ListOut {
        match self.items.get(self.sel) {
            Some((_, v)) if !self.specific => ListOut::Add(v.clone()),
            _ => ListOut::Keep,
        }
    }

    /// The first entry that starts with the name typed.
    fn name_search(&mut self) {
        let t = self.typed.to_lowercase();
        if let Some(k) = self.items.iter().position(|(l, _)| l.to_lowercase().starts_with(&t)) {
            self.sel = k;
        }
    }

    pub fn select(&mut self, n: usize, double: bool) -> ListOut {
        if n >= self.items.len() {
            return ListOut::Keep;
        }
        self.sel = n;
        self.focus = 0;
        if double { self.choose() } else { ListOut::Keep }
    }

    pub fn input(&mut self, i: &Input) -> ListOut {
        let n = self.items.len();
        let last = n.saturating_sub(1);
        let places: &[usize] = if self.specific { &[0, 2, 3] } else { &[0, 1, 2, 3] };
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return ListOut::Close,
            Input::Func(Func::Exit) => return self.choose(),
            Input::Func(Func::EndField) => return self.add(),
            Input::Func(Func::Tab | Func::MarRel) => {
                let at = places.iter().position(|&p| p == self.focus).unwrap_or(0);
                self.focus = places[dlg::step(at, places.len(), *i == Input::Func(Func::Tab))];
            }
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus != 0 => {
                return match self.focus {
                    1 => self.add(),
                    3 => ListOut::Close,
                    _ => self.choose(),
                };
            }
            Input::Func(Func::Enter) => return self.choose(),
            Input::Func(f @ (Func::Up | Func::Down | Func::PgUp | Func::PgDn | Func::ScreenUp | Func::ScreenDown | Func::Home | Func::End)) => {
                self.sel = match f {
                    Func::Up => self.sel.saturating_sub(1),
                    Func::Down => (self.sel + 1).min(last),
                    Func::PgUp | Func::ScreenUp => self.sel.saturating_sub(10),
                    Func::PgDn | Func::ScreenDown => (self.sel + 10).min(last),
                    Func::Home => 0,
                    _ => last,
                };
                self.typed.clear();
                self.focus = 0;
            }
            Input::Func(Func::Backspace) => {
                self.typed.pop();
                if !self.typed.is_empty() {
                    self.name_search();
                }
            }
            Input::Char(c) if !c.is_control() => {
                self.typed.push(*c);
                self.focus = 0;
                self.name_search();
            }
            _ => {}
        }
        ListOut::Keep
    }

    /// Measured (run S1list): 33 wide from column 44, rows 3 to 23 of 25;
    /// the edit row, fourteen entries, the buttons.
    pub fn draw(&self, wp: &Wp, g: &mut Grid) {
        let w = 33.min(g.cols);
        let x = g.cols.saturating_sub(36).min(g.cols - w);
        let h = 21.min(g.rows.saturating_sub(1)).max(g.rows.min(8));
        let y = g.rows.saturating_sub(1).saturating_sub(h).min(3);
        dlg::frame(g, x, y, w, h, if self.specific { "Specific Codes" } else { "Search Codes" });
        let rows = h.saturating_sub(7);
        let n = self.items.len();
        let top = crate::tables::fillsel62::top_for(self.sel, rows, n);
        // the edit row of the name search, the list joined to it
        dlg::inner(g, x + 2, y + 1, w.saturating_sub(4), 3, "");
        g.text(x + 4, y + 2, &self.typed.chars().take(w.saturating_sub(8)).collect::<String>(), dlg::BOX);
        if rows > 0 {
            crate::tables::fillsel62::list_frame(g, x + 2, y + 3, w.saturating_sub(8), rows, top, n, "");
            g.put(x + 2, y + 3, '├', dlg::BOX);
            g.put(x + w.saturating_sub(3), y + 3, '┤', dlg::BOX);
        }
        for (r, (k, (label, _))) in self.items.iter().enumerate().skip(top).take(rows).enumerate() {
            let row = y + 4 + r;
            let st = if k == self.sel && self.focus == 0 { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, x + 3, x + w.saturating_sub(5), ' ', st);
            g.text(x + 4, row, &label.chars().take(w.saturating_sub(10)).collect::<String>(), st);
            wp.hit(row, x + 3, x + w.saturating_sub(5), HitAction::Select(k));
        }
        // the buttons
        let by = y + h.saturating_sub(2);
        if !self.specific {
            dlg::key_button(wp, g, x + 3, by, "Add", "F9", self.focus == 1, Some(HitAction::Input(Input::Func(Func::EndField))));
        }
        let row = [
            dlg::Btn::key("Select", matches!(self.focus, 0 | 2), Input::Func(Func::Exit)),
            dlg::Btn::key("Close", self.focus == 3, Input::Func(Func::Cancel)),
        ];
        let at = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        if at[0] > 0 {
            g.put(at[0] - 1, by, '→', dlg::BOX);
        }
        g.cursor = Some(match self.focus {
            1 => (x + 4, by),
            2 => (at[0] + 1, by),
            3 => (at[1] + 1, by),
            _ if !self.typed.is_empty() => (x + 4 + self.typed.chars().count(), y + 2),
            _ => (x + 4, y + 4 + self.sel.saturating_sub(top)),
        });
    }
}

// =========================================================== the value box

#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    /// the field (list, group) of Search For (0) or Replace With (1)
    Value(usize),
    Attrs,
    Delete,
    Ok,
    Cancel,
}

/// What the value box did.
pub enum ValOut {
    Keep,
    /// Esc, Cancel: back to the list
    Back,
    /// OK: the text for Search For, and for Replace With (`Some("")`:
    /// Search and Delete)
    Done(String, Option<String>),
}

/// The box Overstrike Attributes over the overstrike box: its entries
/// in 6.2's three groups (Position, Size, Appearance).
const ATTRS: [(usize, Attr); 16] = [
    (0, Attr::Superscript),
    (0, Attr::Subscript),
    (1, Attr::Fine),
    (1, Attr::Small),
    (1, Attr::Large),
    (1, Attr::VeryLarge),
    (1, Attr::ExtraLarge),
    (2, Attr::Bold),
    (2, Attr::Underline),
    (2, Attr::DblUnderline),
    (2, Attr::Italic),
    (2, Attr::Outline),
    (2, Attr::Shadow),
    (2, Attr::SmallCaps),
    (2, Attr::Redline),
    (2, Attr::Strikeout),
];

fn attr_label(a: Attr) -> &'static str {
    match a {
        Attr::Superscript => "Superscript",
        Attr::Subscript => "Subscript",
        Attr::Fine => "Fine",
        Attr::Small => "Small",
        Attr::Large => "Large",
        Attr::VeryLarge => "Very Large",
        Attr::ExtraLarge => "Extra Large",
        Attr::Bold => "Bold",
        Attr::Underline => "Underline",
        Attr::DblUnderline => "Double Underline",
        Attr::Italic => "Italic",
        Attr::Outline => "Outline",
        Attr::Shadow => "Shadow",
        Attr::SmallCaps => "Small Capitals",
        Attr::Redline => "Redline",
        _ => "Strikeout",
    }
}

pub struct ValueBox {
    entry: usize,
    replace: bool,
    /// the texts of Search For and Replace With
    f: [Field; 2],
    /// a text field being typed in (its frame shown, the numbers hidden)
    editing: bool,
    /// the fonts or styles of a drop-down list; the one chosen on each side
    items: Vec<String>,
    pick: [usize; 2],
    /// the name typed in the edit row of a list
    typed: [String; 2],
    /// the radio button chosen on each side
    radio: [usize; 2],
    /// in a group of radio buttons (their numbers shown)
    in_group: bool,
    focus: Place,
    /// the box Overstrike Attributes is open: the entry chosen there
    attrs: Option<usize>,
    /// the distance of an advance was asked once (it shows from then on)
    opened: [bool; 2],
}

const HIT_OK: usize = 9000;
const HIT_CANCEL: usize = 9001;
const HIT_DELETE: usize = 9002;
const HIT_ATTRS: usize = 9003;
/// (+ the side: a click on the label of a value)
const HIT_VALUE: usize = 9010;

fn kind_of(entry: usize) -> Kind {
    ENTRIES[entry.min(ENTRIES.len() - 1)].kind
}

/// A number as 6.2 shows a line spacing (`1.0`, `1.5`).
fn spacing_text(s: u32) -> String {
    if s % 10 == 0 { format!("{:.1}", s as f64 / 100.0) } else { format!("{:.2}", s as f64 / 100.0) }
}

fn points_text(cpt: u32) -> String {
    let p = cpt as f64 / 100.0;
    format!("{}pt", if cpt % 100 == 0 { format!("{}", cpt / 100) } else { format!("{p}") })
}

impl ValueBox {
    /// The box of `ENTRIES[entry]`, its values those in force at the cursor.
    pub fn new(wp: &Wp, entry: usize, replace: bool) -> ValueBox {
        let entry = entry.min(ENTRIES.len() - 1);
        let ed = wp.ed_ref();
        let st = ed.format_state_at(ed.cursor);
        let fs = crate::fmt::state_at(&ed.doc, ed.cursor);
        let kind = kind_of(entry);
        let value = match (ENTRIES[entry].name, kind) {
            ("Bot Mar", _) => fmt_inches(st.bottom),
            ("Top Mar", _) => fmt_inches(st.top),
            ("Lft Mar", _) => fmt_inches(st.left),
            ("Rgt Mar", _) => fmt_inches(st.right),
            ("Lft Mar Adj", _) => fmt_inches(fs.par_left),
            ("Rgt Mar Adj", _) => fmt_inches(fs.par_right),
            (_, Kind::Points) => points_text(st.font.size_cpt),
            (_, Kind::Spacing) => spacing_text(st.spacing),
            (_, Kind::HAdv | Kind::VAdv) => fmt_inches(0),
            _ => String::new(),
        };
        let mut items = Vec::new();
        let mut pick = 0;
        match kind {
            Kind::Font => {
                items = crate::fontsetup::visible(crate::dlg_font::families(), &st.font.name);
                if !items.iter().any(|f| f.eq_ignore_ascii_case(&st.font.name)) {
                    items.push(st.font.name.clone());
                    items.sort_by_key(|f| f.to_lowercase());
                }
                pick = items.iter().position(|f| f.eq_ignore_ascii_case(&st.font.name)).unwrap_or(0);
            }
            Kind::Style => items = ed.doc.styles.iter().map(|s| s.name.clone()).collect(),
            _ => {}
        }
        let rep = if kind == Kind::Ovrstk { String::new() } else { value.clone() };
        let radio = match kind {
            Kind::Just => [Justify::Left, Justify::Center, Justify::Right, Justify::Full, Justify::FullAll].iter().position(|j| *j == st.just).unwrap_or(0),
            _ => 0,
        };
        let group = matches!(kind, Kind::Just | Kind::HAdv | Kind::VAdv);
        ValueBox {
            entry,
            replace,
            f: [Field::new(&value, true), Field::new(&rep, true)],
            editing: !group,
            items,
            pick: [pick; 2],
            typed: [String::new(), String::new()],
            radio: [radio; 2],
            in_group: group,
            focus: Place::Value(0),
            attrs: None,
            opened: [false; 2],
        }
    }

    pub fn kind(&self) -> Kind {
        kind_of(self.entry)
    }

    /// The title of the box.
    pub fn title(&self) -> String {
        format!("{} Search{}", ENTRIES[self.entry].title, if self.replace { " and Replace" } else { "" })
    }

    fn sides(&self) -> usize {
        if self.replace { 2 } else { 1 }
    }

    /// The places Tab goes to, in their order.
    fn places(&self) -> Vec<Place> {
        let mut v: Vec<Place> = (0..self.sides()).map(Place::Value).collect();
        if self.kind() == Kind::Ovrstk {
            v.push(Place::Attrs);
        }
        if self.replace {
            v.push(Place::Delete);
        }
        v.extend([Place::Ok, Place::Cancel]);
        v
    }

    fn to(&mut self, p: Place) {
        self.focus = p;
        let group = matches!(self.kind(), Kind::Just | Kind::HAdv | Kind::VAdv);
        let field = matches!(self.kind(), Kind::Measure | Kind::Points | Kind::Spacing | Kind::Ovrstk);
        self.editing = field && matches!(p, Place::Value(_));
        self.in_group = group && matches!(p, Place::Value(_));
        if let Place::Value(s) = p {
            self.f[s].fresh = true;
            self.f[s].pos = self.f[s].text.len();
            self.typed[s].clear();
        }
    }

    /// Enter on a value: the next value (Replace With), else OK.
    fn next(&mut self, side: usize) {
        if side == 0 && self.replace {
            self.to(Place::Value(1));
        } else {
            self.to(Place::Ok);
        }
    }

    /// The text that stands for side `s`, or None: not a value.
    fn token(&self, s: usize) -> Option<String> {
        let name = ENTRIES[self.entry].name;
        let v = self.f[s].string();
        match self.kind() {
            Kind::Font | Kind::Style => self.items.get(self.pick[s]).and_then(|it| s62::token(name, it)),
            Kind::Just => s62::token("Just", radios(Kind::Just)[self.radio[s].min(4)].1),
            Kind::HAdv | Kind::VAdv => s62::token(radios(self.kind())[self.radio[s].min(2)].1, &v),
            _ => s62::token(name, &v),
        }
    }

    fn ok(&mut self, wp: &mut Wp, delete: bool) -> ValOut {
        let find = self.token(0);
        let rep = if !self.replace {
            Some(None)
        } else if delete {
            Some(Some(String::new()))
        } else {
            self.token(1).map(Some)
        };
        match (find, rep) {
            (Some(a), Some(b)) => ValOut::Done(a, b),
            _ => {
                wp.flash("Invalid entry");
                ValOut::Keep
            }
        }
    }

    /// A value typed: as 6.2 shows it after Enter (`14` → `14pt`).
    fn tidy(&mut self, s: usize) {
        let v = self.f[s].string();
        match self.kind() {
            Kind::Points => {
                if let Some(t) = s62::token("Font Size", &v) {
                    let n = t.trim_start_matches("[Font Size:").trim_end_matches(']').to_string();
                    self.f[s].set(&n);
                }
            }
            Kind::Measure | Kind::HAdv | Kind::VAdv => {
                if let Some(m) = parse_measure(&v) {
                    self.f[s].set(&fmt_inches(m));
                }
            }
            _ => {}
        }
    }

    pub fn select(&mut self, wp: &mut Wp, n: usize) -> ValOut {
        // (the buttons: OK, Cancel, Search and Delete, Attributes)
        match n {
            HIT_OK => return self.ok(wp, false),
            HIT_CANCEL => return ValOut::Back,
            HIT_DELETE => return self.ok(wp, true),
            HIT_ATTRS => {
                self.attrs = Some(7);
                return ValOut::Keep;
            }
            n if (HIT_VALUE..HIT_VALUE + 2).contains(&n) && n - HIT_VALUE < self.sides() => {
                self.to(Place::Value(n - HIT_VALUE));
                return ValOut::Keep;
            }
            _ => {}
        }
        // (a click on a radio button: 1000 + side·10 + its number; on a
        // name of a list: 2000 + side·1000 + its number)
        if (1000..1100).contains(&n) {
            let (s, k) = ((n - 1000) / 10, (n - 1000) % 10);
            if s < self.sides() {
                self.radio[s] = k;
                self.to(Place::Value(s));
            }
        } else if (2000..4000).contains(&n) {
            let (s, k) = ((n - 2000) / 1000, (n - 2000) % 1000);
            if s < self.sides() && k < self.items.len() {
                self.pick[s] = k;
                self.to(Place::Value(s));
            }
        }
        ValOut::Keep
    }

    pub fn input(&mut self, wp: &mut Wp, i: &Input) -> ValOut {
        if let Some(a) = self.attrs {
            self.attrs_input(a, i);
            return ValOut::Keep;
        }
        let kind = self.kind();
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return ValOut::Back,
            Input::Func(Func::Indent) if self.replace => return self.ok(wp, true),
            Input::Func(Func::Font) if kind == Kind::Ovrstk => {
                self.attrs = Some(7);
                return ValOut::Keep;
            }
            // F7: as Enter in a field, else OK
            Input::Func(Func::Exit) => match self.focus {
                Place::Value(s) if self.editing || matches!(kind, Kind::Font | Kind::Style) => {
                    self.tidy(s);
                    self.next(s);
                    return ValOut::Keep;
                }
                _ => return self.ok(wp, false),
            },
            _ => {}
        }
        if let Place::Value(s) = self.focus {
            match kind {
                Kind::Font | Kind::Style => return self.list_input(wp, s, i),
                Kind::Just | Kind::HAdv | Kind::VAdv if !self.editing => return self.group_input(s, i),
                _ => return self.field_input(s, i),
            }
        }
        // a button has the focus; the numbers choose
        if dlg::is_tab(i) || matches!(i, Input::Func(Func::Up | Func::Down | Func::Left | Func::Right)) {
            self.step(dlg::focus_step(i).unwrap_or(true));
            return ValOut::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => match self.focus {
                Place::Cancel => return ValOut::Back,
                Place::Delete => return self.ok(wp, true),
                Place::Attrs => self.attrs = Some(7),
                _ => return self.ok(wp, false),
            },
            Input::Char(c @ ('1' | '2')) => {
                let s = (*c as usize) - ('1' as usize);
                if s < self.sides() {
                    self.to(Place::Value(s));
                }
            }
            _ => {}
        }
        ValOut::Keep
    }

    fn step(&mut self, fwd: bool) {
        let p = self.places();
        let at = p.iter().position(|&x| x == self.focus).unwrap_or(0);
        self.to(p[dlg::step(at, p.len(), fwd)]);
    }

    fn field_input(&mut self, s: usize, i: &Input) -> ValOut {
        let kind = self.kind();
        match i {
            Input::Func(Func::Enter) => {
                self.tidy(s);
                // (an advance: its field closes, the focus on OK)
                if matches!(kind, Kind::HAdv | Kind::VAdv) {
                    self.editing = false;
                }
                self.next(s);
            }
            Input::Func(Func::Tab | Func::MarRel) => {
                self.tidy(s);
                self.step(*i == Input::Func(Func::Tab));
            }
            // (▲▼ of Line Spacing: half a line more or less)
            Input::Func(f @ (Func::Up | Func::Down)) if kind == Kind::Spacing => {
                let cur = self.f[s].string().trim().replace(',', ".").parse::<f64>().unwrap_or(1.0);
                let n = if *f == Func::Up { cur + 0.5 } else { (cur - 0.5).max(0.5) };
                self.f[s].set(&spacing_text((n * 100.0).round() as u32));
            }
            // an overstrike: Bold, Underline and the 6.2 shortcuts type their codes
            Input::Func(Func::Bold) if kind == Kind::Ovrstk => self.toggle(s, Attr::Bold),
            Input::Func(Func::Underline) if kind == Kind::Ovrstk => self.toggle(s, Attr::Underline),
            Input::Func(Func::CtrlLetter(c @ ('B' | 'I' | 'U'))) if kind == Kind::Ovrstk => {
                self.toggle(s, match c {
                    'B' => Attr::Bold,
                    'I' => Attr::Italic,
                    _ => Attr::Underline,
                })
            }
            _ => {
                self.f[s].key(i);
            }
        }
        ValOut::Keep
    }

    /// The code of `a` into the overstrike: on, or off when it is on.
    fn toggle(&mut self, s: usize, a: Attr) {
        let (on, off) = (format!("[{}]", a.mnemonic()), format!("[{}]", a.mnemonic().to_lowercase()));
        let t = self.f[s].string();
        let code = if t.matches(&on).count() > t.matches(&off).count() { off } else { on };
        self.f[s].insert(&code);
    }

    fn attrs_input(&mut self, a: usize, i: &Input) {
        let n = ATTRS.len();
        match i {
            Input::Func(Func::Cancel | Func::Esc) => self.attrs = None,
            Input::Func(Func::Up | Func::MarRel | Func::Left) => self.attrs = Some(a.checked_sub(1).unwrap_or(n - 1)),
            Input::Func(Func::Down | Func::Tab | Func::Right) => self.attrs = Some((a + 1) % n),
            // 1 Position, 2 Size, 3 Appearance: the first of the group
            Input::Char(c @ '1'..='3') => {
                let g = (*c as usize) - ('1' as usize);
                self.attrs = ATTRS.iter().position(|x| x.0 == g);
            }
            Input::Func(Func::Enter | Func::Exit) | Input::Char(' ') => {
                let s = match self.focus {
                    Place::Value(s) => s,
                    _ => 0,
                };
                self.attrs = None;
                self.toggle(s, ATTRS[a.min(n - 1)].1);
                self.to(Place::Value(s));
                self.f[s].fresh = false;
            }
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                if let Some(k) = (1..=n).map(|d| (a + d) % n).find(|&k| attr_label(ATTRS[k].1).to_lowercase().starts_with(c)) {
                    self.attrs = Some(k);
                }
            }
            _ => {}
        }
    }

    /// A group of radio buttons (Justification, the advances).
    fn group_input(&mut self, s: usize, i: &Input) -> ValOut {
        let kind = self.kind();
        let n = radios(kind).len();
        match i {
            Input::Func(Func::Up | Func::Left) => self.radio[s] = self.radio[s].checked_sub(1).unwrap_or(n - 1),
            Input::Func(Func::Down | Func::Right) => self.radio[s] = (self.radio[s] + 1) % n,
            Input::Func(Func::Tab | Func::MarRel) => self.step(*i == Input::Func(Func::Tab)),
            Input::Func(Func::Enter) => {
                if kind == Kind::Just {
                    self.next(s);
                } else {
                    self.editing = true;
                    self.opened[s] = true;
                    self.f[s].fresh = true;
                }
            }
            Input::Char(c) => {
                // the number or the letter of a radio button: chosen; an
                // advance then asks its distance (run S1h1)
                let c = c.to_ascii_lowercase();
                let k = c.to_digit(10).and_then(|d| (d as usize).checked_sub(1)).filter(|&k| k < n).or_else(|| radios(kind).iter().position(|r| dlg::mnemonic(r.0) == Some(c)));
                if let Some(k) = k {
                    self.radio[s] = k;
                    if kind != Kind::Just {
                        self.editing = true;
                        self.opened[s] = true;
                        self.f[s].fresh = true;
                    }
                }
            }
            _ => {}
        }
        ValOut::Keep
    }

    /// A drop-down list (Font, Style): the arrows choose, letters search by name.
    fn list_input(&mut self, _wp: &mut Wp, s: usize, i: &Input) -> ValOut {
        let n = self.items.len();
        let last = n.saturating_sub(1);
        match i {
            Input::Func(Func::Up) => self.pick[s] = self.pick[s].saturating_sub(1),
            Input::Func(Func::Down) => self.pick[s] = (self.pick[s] + 1).min(last),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.pick[s] = self.pick[s].saturating_sub(3),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.pick[s] = (self.pick[s] + 3).min(last),
            Input::Func(Func::Home) => self.pick[s] = 0,
            Input::Func(Func::End) => self.pick[s] = last,
            Input::Func(Func::Enter) => self.next(s),
            Input::Func(Func::Tab | Func::MarRel) => self.step(*i == Input::Func(Func::Tab)),
            Input::Func(Func::Backspace) => {
                self.typed[s].pop();
            }
            Input::Char(c) if !c.is_control() => {
                self.typed[s].push(*c);
                let t = self.typed[s].to_lowercase();
                if let Some(k) = self.items.iter().position(|it| it.to_lowercase().starts_with(&t)) {
                    self.pick[s] = k;
                }
            }
            _ => {}
        }
        ValOut::Keep
    }

    // -------------------------------------------------------------- draw

    /// Where the box stands and how big it is.
    fn rect(&self, g: &Grid) -> (usize, usize, usize, usize) {
        let e = &ENTRIES[self.entry];
        let (w, h) = match (self.kind(), self.replace) {
            (Kind::Font | Kind::Style, false) => (76, 10),
            (Kind::Font | Kind::Style, true) => (76, 17),
            (Kind::Ovrstk, false) => (73, 6),
            (Kind::Ovrstk, true) => (73, 8),
            (Kind::Just | Kind::HAdv | Kind::VAdv, false) => (48, 9),
            (Kind::Just | Kind::HAdv | Kind::VAdv, true) => (48, 14),
            (_, false) => (48, 6),
            (_, true) => (48, 8),
        };
        let (w, h) = (w.min(g.cols), h.min(g.rows));
        // (as measured on 80×25; on another screen as far from the middle)
        let x = (e.x + g.cols / 2).saturating_sub(40).min(g.cols - w);
        let y = ((if self.replace { e.yr } else { e.y }) + g.rows / 2).saturating_sub(12).min(g.rows - h);
        (x, y, w, h)
    }

    pub fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (x, y, w, h) = self.rect(g);
        dlg::frame(g, x, y, w, h, &self.title());
        let kind = self.kind();
        let nums = !self.editing && !self.in_group;
        let mut cursor = None;
        let label = |s: usize| -> &'static str {
            match (kind, s) {
                (Kind::Points, 0) => "Search for Point Size:",
                (Kind::Points, _) => "Replace with Point Size:",
                (Kind::Spacing, 0) => "Search for Line Spacing:",
                (Kind::Spacing, _) => "Replace with Line Spacing:",
                (Kind::Ovrstk, 0) => "Search for Overstrike:",
                (Kind::Ovrstk, _) => "Replace with Overstrike:",
                (Kind::Measure, 0) => "Search For:",
                (Kind::Measure, _) => "Replace With:",
                (_, 0) => "Search For",
                _ => "Replace With",
            }
        };
        for s in 0..self.sides() {
            let focused = self.focus == Place::Value(s);
            match kind {
                Kind::Measure | Kind::Points | Kind::Spacing | Kind::Ovrstk => {
                    let fy = y + 2 + 2 * s;
                    // (the column of the text and the width of the field, measured)
                    let (fx, fw) = match kind {
                        Kind::Measure => (x + 18, 8),
                        Kind::Points => (x + 31, 10),
                        Kind::Spacing => (x + 33, 9),
                        _ => (x + 31, 39),
                    };
                    if nums {
                        g.text(x + 2, fy, &format!("{}.", s + 1), dlg::MN);
                    }
                    let e = g.text(x + 5, fy, label(s), dlg::BOX);
                    wp.hit(fy, x + 2, e, HitAction::Select(HIT_VALUE + s));
                    if focused && self.editing {
                        dlg::inner(g, fx - 1, fy - 1, fw + 2, 3, "");
                        let st = if self.f[s].fresh { dlg::SEL } else { dlg::BOX };
                        let shown = self.f[s].string();
                        if self.f[s].fresh {
                            g.text(fx, fy, &shown.chars().take(fw).collect::<String>(), st);
                            cursor = Some((fx, fy));
                        } else {
                            cursor = Some((self.f[s].draw(g, fx, fy, fw, dlg::BOX).min(fx + fw.saturating_sub(1)), fy));
                        }
                    } else {
                        g.text(fx, fy, &self.f[s].string().chars().take(fw).collect::<String>(), dlg::BOX);
                    }
                    if kind == Kind::Spacing {
                        g.text(fx + fw + 1, fy, "▲▼", dlg::BOX);
                    }
                }
                Kind::Font | Kind::Style => {
                    let top = y + 1 + 7 * s;
                    let (lx, cx, cw) = if kind == Kind::Font { (x + 5, x + 18, w.saturating_sub(21)) } else { (x + 4, x + 15, w.saturating_sub(17)) };
                    if nums {
                        g.text(x + 2, top + 1, &format!("{}.", s + 1), dlg::MN);
                    }
                    let e = g.text(lx, top + 1, label(s), dlg::BOX);
                    wp.hit(top + 1, x + 2, e, HitAction::Select(HIT_VALUE + s));
                    dlg::inner(g, cx, top, cw + 2, 3, "");
                    let edit = if focused { self.typed[s].clone() } else if s == 1 { self.items.get(self.pick[s]).cloned().unwrap_or_default() } else { String::new() };
                    g.text(cx + 2, top + 1, &edit.chars().take(cw.saturating_sub(2)).collect::<String>(), dlg::BOX);
                    let rows = 3;
                    let n = self.items.len();
                    let first = crate::tables::fillsel62::top_for(self.pick[s], rows, n);
                    crate::tables::fillsel62::list_frame(g, cx, top + 2, cw.saturating_sub(2), rows, first, n, "");
                    g.put(cx, top + 2, '├', dlg::BOX);
                    g.put(cx + cw + 1, top + 2, '┤', dlg::BOX);
                    for (r, (k, it)) in self.items.iter().enumerate().skip(first).take(rows).enumerate() {
                        let row = top + 3 + r;
                        let st = if k == self.pick[s] && focused { dlg::SEL } else { dlg::BOX };
                        g.fill_row(row, cx + 1, cx + cw.saturating_sub(1), ' ', st);
                        if k == self.pick[s] {
                            g.put(cx + 1, row, '*', st);
                        }
                        g.text(cx + 2, row, &it.chars().take(cw.saturating_sub(4)).collect::<String>(), st);
                        wp.hit(row, cx + 1, cx + cw.saturating_sub(1), HitAction::Select(2000 + 1000 * s + k));
                    }
                    if focused {
                        cursor = Some((cx + 2 + self.typed[s].chars().count(), top + 1));
                    }
                }
                Kind::Just | Kind::HAdv | Kind::VAdv => {
                    let hy = y + 2 + 5 * s;
                    let group = focused && self.in_group;
                    if nums {
                        g.text(x + 2, hy, &format!("{}.", s + 1), dlg::MN);
                    }
                    let e = g.text(x + 5, hy, label(s), dlg::BOX);
                    wp.hit(hy, x + 2, e, HitAction::Select(HIT_VALUE + s));
                    for (k, (lab, _)) in radios(kind).iter().enumerate() {
                        // (Justification in two columns: Left Center Right, Full and Full, All Lines)
                        let (cx, ry) = if kind == Kind::Just && k >= 3 { (x + 20, hy + 1 + k - 3) } else { (x + 5, hy + 1 + k) };
                        if group && !self.editing {
                            g.text(cx, ry, &format!("{}.", k + 1), dlg::MN);
                        }
                        g.text(cx + 3, ry, if self.radio[s] == k { "(■)" } else { "( )" }, dlg::BOX);
                        let e = g.text_mn(cx + 7, ry, lab, dlg::BOX, if group { dlg::MN } else { dlg::BOX });
                        wp.hit(ry, cx + 3, e, HitAction::Select(1000 + 10 * s + k));
                        if group && self.radio[s] == k && !self.editing {
                            cursor = Some((cx + 7, ry));
                        }
                    }
                    if kind != Kind::Just {
                        let ry = hy + 1 + self.radio[s].min(2);
                        let fx = x + 37;
                        if focused && self.editing {
                            dlg::inner(g, fx - 1, ry - 1, 10, 3, "");
                            let st = if self.f[s].fresh { dlg::SEL } else { dlg::BOX };
                            if self.f[s].fresh {
                                g.text(fx, ry, &self.f[s].string(), st);
                                cursor = Some((fx, ry));
                            } else {
                                cursor = Some((self.f[s].draw(g, fx, ry, 8, dlg::BOX), ry));
                            }
                        } else if self.opened[s] {
                            // (6.2 shows the distance only once its field was opened)
                            g.text(fx, ry, &self.f[s].string(), dlg::BOX);
                        }
                    }
                }
            }
        }
        // the buttons
        let by = y + h.saturating_sub(2);
        if kind == Kind::Ovrstk {
            let e = dlg::key_button(wp, g, x + 3, by, "Attributes...", "Ctrl+F8", self.focus == Place::Attrs, Some(HitAction::Select(HIT_ATTRS)));
            if self.focus == Place::Attrs {
                cursor = Some((x + 4, by));
            }
            let _ = e;
        }
        if self.replace {
            let dx = if kind == Kind::Ovrstk { x + 28 } else if matches!(kind, Kind::Font | Kind::Style) { x + 30 } else { x + 3 };
            dlg::key_button(wp, g, dx, by, "Search and Delete", "F4", self.focus == Place::Delete, Some(HitAction::Select(HIT_DELETE)));
            if self.focus == Place::Delete {
                cursor = Some((dx + 1, by));
            }
        }
        let row = [dlg::Btn::hit("OK", self.focus == Place::Ok, Some(HitAction::Select(HIT_OK))), dlg::Btn::hit("Cancel", self.focus == Place::Cancel, Some(HitAction::Select(HIT_CANCEL)))];
        let at = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        match self.focus {
            Place::Ok => cursor = Some((at[0] + 1, by)),
            Place::Cancel => cursor = Some((at[1] + 1, by)),
            _ => {}
        }
        g.cursor = cursor.or(g.cursor);
        if let Some(a) = self.attrs {
            self.draw_attrs(wp, g, a);
        }
    }

    /// The box Overstrike Attributes (run S1just): three groups, Cancel.
    fn draw_attrs(&self, _wp: &Wp, g: &mut Grid, a: usize) {
        let under = g.cells.clone();
        let (w, h) = (51.min(g.cols), 17.min(g.rows));
        let x = (g.cols / 2).saturating_sub(26).min(g.cols - w);
        let y = (g.rows / 2).saturating_sub(7).min(g.rows - h);
        dlg::make_inactive(g, &under);
        dlg::frame(g, x, y, w, h, "Overstrike Attributes");
        let groups = [("1. Position", x + 2, y + 2, 4), ("2. Size", x + 2, y + 6, 7), ("3. Appearance", x + 26, y + 2, 11)];
        let mut cursor = None;
        for (k, (title, gx, gy, gh)) in groups.iter().enumerate() {
            dlg::group(g, *gx, *gy, 23, *gh, title);
            let mut r = 0;
            for (i, (gk, at)) in ATTRS.iter().enumerate() {
                if *gk != k {
                    continue;
                }
                let row = gy + 1 + r;
                r += 1;
                let st = if i == a { dlg::SEL } else { dlg::BOX };
                g.text(gx + 5, row, attr_label(*at), st);
                if i == a {
                    cursor = Some((gx + 5, row));
                }
            }
        }
        let by = y + h.saturating_sub(2);
        let e = (x + w).saturating_sub(3);
        g.text(e.saturating_sub(7), by, " Cancel ", dlg::BTN);
        g.cursor = cursor;
    }
}
