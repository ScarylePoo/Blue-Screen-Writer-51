//! The Bookmark box of 6.2: the bookmarks of the document in a list, with
//! 1 Find, 2 Find and Block, 3 Create, 4 Rename, 5 Delete, 6 Move, Name
//! Search, and the QuickMark (Ctrl-Q sets it, Ctrl-F finds it; S: set it
//! at every save).  Alt-F5, 5 in the 6.2 interface; Alt-F5 or Ctrl-F5, 8,
//! 5 Bookmark List in the 5.1 interface.
//!
//! A bookmark made with Block on marks the Block: one `[Bookmark:name]`
//! in front of it and one of the same name behind it.  Find and Block
//! blocks what is between the two.

use crate::dlg;
use crate::doc::{Code, El};
use crate::editor::Editor;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::links::QUICKMARK;
use crate::screens::Prompt;
use crate::ui::{HitAction, Outcome, Screen, Wp};

/// A bookmark of the document: where its code is, and the code that ends
/// it when it marks a Block.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub name: String,
    pub at: usize,
    pub end: Option<usize>,
}

impl Mark {
    fn kind(&self) -> &'static str {
        if self.end.is_some() {
            "Block"
        } else if self.name == QUICKMARK {
            "Quick"
        } else {
            "Place"
        }
    }
}

/// The bookmarks in the order they stand in the text.
pub fn list(els: &[El]) -> Vec<Mark> {
    let mut v: Vec<Mark> = Vec::new();
    for (i, e) in els.iter().enumerate() {
        let El::Code(Code::Bookmark(n)) = e else { continue };
        match v.iter_mut().find(|m| m.name.eq_ignore_ascii_case(n)) {
            Some(m) => m.end = m.end.or(Some(i)),
            None => v.push(Mark { name: n.clone(), at: i, end: None }),
        }
    }
    v
}

fn is_named(e: &El, name: &str) -> bool {
    matches!(e, El::Code(Code::Bookmark(n)) if n.eq_ignore_ascii_case(name))
}

/// Take the codes of the bookmark `name` out (the cursor and the Block stay where they are in the text).
fn remove_named(e: &mut Editor, name: &str) {
    for i in (0..e.doc.els.len()).rev() {
        if is_named(&e.doc.els[i], name) {
            e.doc.els.remove(i);
            if i < e.cursor {
                e.cursor -= 1;
            }
            if let Some(a) = e.block_anchor.as_mut().filter(|a| i < **a) {
                *a -= 1;
            }
        }
    }
}

/// Put the bookmark `name` at the cursor, or around the Block (which goes off).
fn place(e: &mut Editor, name: &str) {
    let code = || El::Code(Code::Bookmark(name.to_string()));
    match e.block_range() {
        Some((s, t)) if s < t => {
            e.doc.els.insert(t, code());
            e.doc.els.insert(s, code());
            e.block_anchor = None;
            e.cursor = t + 2;
        }
        _ => {
            e.block_anchor = None;
            let c = e.cursor.min(e.doc.els.len());
            e.doc.els.insert(c, code());
            e.cursor = c + 1;
        }
    }
    e.dirty();
}

/// Is this a name a new bookmark can have?  (Says why not.)
fn name_ok(wp: &mut Wp, name: &str, but: Option<&str>) -> bool {
    if name.is_empty() {
        return false;
    }
    if name.eq_ignore_ascii_case(QUICKMARK) {
        wp.flash("ERROR: QuickMark is the name of the mark Ctrl-Q sets");
        return false;
    }
    if !but.is_some_and(|b| b.eq_ignore_ascii_case(name)) && list(&wp.ed_ref().doc.els).iter().any(|m| m.name.eq_ignore_ascii_case(name)) {
        wp.flash(&format!("ERROR: There is a bookmark {name} already"));
        return false;
    }
    true
}

/// Create the bookmark `name` at the cursor, or around the Block.
pub fn create(wp: &mut Wp, name: &str) -> bool {
    let name = name.trim();
    if !name_ok(wp, name, None) {
        return false;
    }
    let e = wp.ed();
    e.snapshot();
    place(e, name);
    wp.after_edit();
    true
}

/// Go to the bookmark; `block`: block what it marks.
pub fn find(wp: &mut Wp, name: &str, block: bool) -> bool {
    let Some(m) = list(&wp.ed_ref().doc.els).into_iter().find(|m| m.name.eq_ignore_ascii_case(name)) else {
        wp.flash(&format!("ERROR: Bookmark not found — {name}"));
        return false;
    };
    let e = wp.ed();
    e.block_anchor = None;
    e.cursor = m.at + 1;
    let mut found = true;
    if block {
        match m.end {
            Some(end) => {
                e.block_anchor = Some(m.at + 1);
                e.cursor = end;
            }
            None => {
                wp.flash(&format!("{} marks a place, not a Block", m.name));
                found = false;
            }
        }
    }
    wp.after_edit();
    found
}

pub fn rename(wp: &mut Wp, old: &str, new: &str) -> bool {
    let new = new.trim();
    if old.eq_ignore_ascii_case(QUICKMARK) {
        wp.flash("ERROR: The QuickMark keeps its name");
        return false;
    }
    if !name_ok(wp, new, Some(old)) {
        return false;
    }
    let e = wp.ed();
    e.snapshot();
    for el in e.doc.els.iter_mut() {
        if is_named(el, old) {
            *el = El::Code(Code::Bookmark(new.to_string()));
        }
    }
    e.dirty();
    wp.after_edit();
    true
}

pub fn delete(wp: &mut Wp, name: &str) {
    let e = wp.ed();
    e.snapshot();
    remove_named(e, name);
    e.dirty();
    wp.after_edit();
}

/// Bring the bookmark to the cursor (with Block on: around the Block).
pub fn move_here(wp: &mut Wp, name: &str) {
    let e = wp.ed();
    e.snapshot();
    remove_named(e, name);
    place(e, name);
    wp.after_edit();
}

/// A save (Setup of the box, S): the QuickMark goes where the cursor is.
pub fn before_save(wp: &mut Wp) {
    if !wp.settings.quickmark_on_save || !wp.ed_ref().has_content() {
        return;
    }
    let e = wp.ed();
    // (already there: nothing to do)
    if e.cursor > 0 && is_named(&e.doc.els[e.cursor - 1], QUICKMARK) && list(&e.doc.els).iter().any(|m| m.name == QUICKMARK && m.end.is_none()) {
        return;
    }
    let anchor = e.block_anchor.take();
    e.snapshot();
    remove_named(e, QUICKMARK);
    place(e, QUICKMARK);
    e.block_anchor = anchor;
}

/// The name 6.2 offers: the text that follows.
fn suggest(e: &Editor) -> String {
    let from = e.block_range().map_or(e.cursor, |(s, _)| s);
    let mut s = String::new();
    for el in e.doc.els.iter().skip(from) {
        match el {
            El::Ch(c) if s.chars().count() < 30 => s.push(*c),
            El::Code(Code::Bookmark(_) | Code::AttrOn(_) | Code::AttrOff(_)) => {}
            _ => break,
        }
    }
    s.trim().to_string()
}

pub struct BookmarkBox {
    sel: usize,
    /// Name Search: what was typed
    search: Option<String>,
    /// the focus: 0 the list (Up and Down are its own), 1 to 7 the
    /// choices, 8 the check box, then the buttons of `BUTTONS`
    focus: dlg::Focus,
}

pub fn screen() -> Box<dyn Screen> {
    Box::new(BookmarkBox { sel: 0, search: None, focus: dlg::Focus::new(0) })
}

/// The choices beside the list: key and label.
const CHOICES: [(char, &str); 7] = [('1', "~Find"), ('2', "Find and ~Block"), ('3', "~Create..."), ('4', "~Rename..."), ('5', "~Delete"), ('6', "~Move"), ('N', "~Name Search")];
/// The buttons, in the order of Tab, and their keys.
const BUTTONS: [(&str, Func); 4] = [("Set QuickMark Ctrl+Q", Func::CtrlLetter('Q')), ("Find QuickMark Ctrl+F", Func::CtrlLetter('F')), ("OK", Func::Enter), ("Cancel", Func::Cancel)];
/// The place of the check box (the buttons follow it).
const CHECK: usize = CHOICES.len() + 1;

const VIS: usize = 11;

impl Screen for BookmarkBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let marks = list(&wp.ed_ref().doc.els);
        self.sel = self.sel.min(marks.len().saturating_sub(1));
        let cur = marks.get(self.sel).map(|m| m.name.clone());
        if let Some(s) = &mut self.search {
            match i {
                Input::Char(c) => {
                    s.push(*c);
                    let low = s.to_lowercase();
                    match marks.iter().position(|m| m.name.to_lowercase().starts_with(&low)) {
                        Some(k) => self.sel = k,
                        None => {
                            s.pop();
                        }
                    }
                }
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
                Input::Func(Func::Down) => self.sel = (self.sel + 1).min(marks.len().saturating_sub(1)),
                _ => self.search = None,
            }
            return Outcome::Keep;
        }
        // Tab and the arrows move the focus (Up and Down stay the list's
        // while it has it); Enter or Space acts on the place with it
        // (the 6.2 interface: the 5.1 one has this box as an extra, as it was)
        let list = self.focus.at == 0;
        if dlg::on() && !(list && matches!(i, Input::Func(Func::Up | Func::Down))) && self.focus.key(i, CHECK + 1 + BUTTONS.len()) {
            return Outcome::Keep;
        }
        if !list && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            let k = match self.focus.at {
                k if k < CHECK => Input::Char(CHOICES[k - 1].0.to_ascii_lowercase()),
                CHECK => Input::Char('s'),
                k => Input::Func(BUTTONS[k - CHECK - 1].1),
            };
            if k != *i {
                return self.input(wp, &k);
            }
        }
        let none = |wp: &mut Wp| {
            wp.flash("No bookmark in this document: 3 creates one");
            Outcome::Keep
        };
        match i {
            Input::Char(c) => match (c.to_ascii_lowercase(), cur) {
                ('3' | 'c', _) => self.create(wp),
                ('n', _) => {
                    self.search = Some(String::new());
                    Outcome::Keep
                }
                ('s', _) => {
                    crate::setup::change(wp, |s| s.quickmark_on_save = !s.quickmark_on_save);
                    Outcome::Keep
                }
                ('1' | 'f' | '2' | 'b' | '4' | 'r' | '5' | 'd' | '6' | 'm', None) => none(wp),
                ('1' | 'f', Some(n)) => {
                    find(wp, &n, false);
                    Outcome::Close
                }
                ('2' | 'b', Some(n)) => {
                    if find(wp, &n, true) {
                        Outcome::Close
                    } else {
                        Outcome::Keep
                    }
                }
                ('4' | 'r', Some(n)) => {
                    let sel = self.sel;
                    Outcome::Replace(Prompt::new("New bookmark name:", &n.clone(), move |wp, s| {
                        if let Some(s) = s {
                            rename(wp, &n, &s);
                        }
                        Some(Box::new(BookmarkBox { sel, search: None, focus: dlg::Focus::new(0) }) as Box<dyn Screen>)
                    })
                    .keep_text())
                }
                ('5' | 'd', Some(n)) => {
                    delete(wp, &n);
                    Outcome::Keep
                }
                ('6' | 'm', Some(n)) => {
                    move_here(wp, &n);
                    Outcome::Close
                }
                _ => Outcome::Keep,
            },
            Input::Func(f) => match f {
                Func::Up => {
                    self.sel = self.sel.saturating_sub(1);
                    Outcome::Keep
                }
                Func::Down => {
                    self.sel = (self.sel + 1).min(marks.len().saturating_sub(1));
                    Outcome::Keep
                }
                Func::PgUp | Func::ScreenUp => {
                    self.sel = self.sel.saturating_sub(VIS);
                    Outcome::Keep
                }
                Func::PgDn | Func::ScreenDown => {
                    self.sel = (self.sel + VIS).min(marks.len().saturating_sub(1));
                    Outcome::Keep
                }
                Func::Home => {
                    self.sel = 0;
                    Outcome::Keep
                }
                Func::End => {
                    self.sel = marks.len().saturating_sub(1);
                    Outcome::Keep
                }
                // Enter: Find, or Create when there is nothing to find
                Func::Enter => match cur {
                    Some(n) => {
                        find(wp, &n, false);
                        Outcome::Close
                    }
                    None => self.create(wp),
                },
                Func::Del => {
                    if let Some(n) = cur {
                        delete(wp, &n);
                    }
                    Outcome::Keep
                }
                Func::CtrlLetter('Q') => {
                    crate::links::set_quickmark(wp);
                    Outcome::Close
                }
                Func::CtrlLetter('F') => {
                    crate::links::find_quickmark(wp);
                    Outcome::Close
                }
                Func::Exit | Func::Cancel | Func::Esc => Outcome::Close,
                _ => Outcome::Keep,
            },
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.search = None;
        self.sel = n;
        if double {
            return self.input(wp, &Input::Func(Func::Enter));
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (75.min(g.cols), 18.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Bookmark");
        let lw = 52;
        dlg::inner(g, x + 2, y + 1, lw, VIS + 2, "");
        g.text(x + 7, y + 1, "Bookmark", dlg::BOX);
        g.text(x + 43, y + 1, "Type", dlg::BOX);
        let marks = list(&wp.ed_ref().doc.els);
        let sel = self.sel.min(marks.len().saturating_sub(1));
        let top = (sel + 1).saturating_sub(VIS);
        let mut cursor = (x + 4, y + 2);
        for (r, (k, m)) in marks.iter().enumerate().skip(top).take(VIS).enumerate() {
            let row = y + 2 + r;
            let st = if k == sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, x + 3, x + 1 + lw, ' ', st);
            g.text(x + 4, row, &m.name.chars().take(37).collect::<String>(), st);
            g.text(x + 43, row, m.kind(), st);
            wp.hit(row, x + 3, x + 1 + lw, HitAction::Select(k));
            if k == sel {
                cursor = (x + 4, row);
            }
        }
        let dflt = if marks.is_empty() { '3' } else { '1' };
        let at = self.focus.at;
        for (k, (key, label)) in CHOICES.into_iter().enumerate() {
            // with no bookmark, what works on the highlighted one is dim
            if marks.is_empty() && "12456".contains(key) {
                dlg::choice_off(g, x + 56, y + 2 + k, key, label);
            } else {
                dlg::choice(wp, g, x + 56, y + 2 + k, key, label, key == dflt);
                if at == k + 1 {
                    dlg::label(g, x + 59, y + 2 + k, label, true);
                }
            }
            if at == k + 1 {
                cursor = (x + 59, y + 2 + k);
            }
        }
        if let Some(s) = &self.search {
            let c = g.text(x + 56, y + 10, &s.chars().take(14).collect::<String>(), dlg::SEL);
            cursor = (c, y + 10);
        }
        let check = format!("{} ~Set QuickMark in Document on Save", if wp.settings.quickmark_on_save { "[X]" } else { "[ ]" });
        dlg::choice(wp, g, x + 4, y + VIS + 3, 'S', &check, false);
        if at == CHECK {
            dlg::label(g, x + 7, y + VIS + 3, &check, true);
            cursor = (x + 7, y + VIS + 3);
        }
        let by = y + h - 2;
        let mut c = x + 4;
        for (k, (label, f)) in BUTTONS.iter().enumerate().take(2) {
            let place = CHECK + 1 + k;
            if at == place {
                cursor = (c + 1, by);
            }
            c = dlg::button(wp, g, c, by, label, at == place, Input::Func(*f)) + 2;
        }
        // (OK is the default while the list or a choice has the focus)
        let ok = dlg::ok_cancel(wp, g, x, w, by, at == CHECK + 3 || at < CHECK, at == CHECK + 4, Input::Func(BUTTONS[2].1));
        if at == CHECK + 3 {
            cursor = (ok + 3, by);
        } else if at == CHECK + 4 {
            cursor = (ok + 11, by);
        }
        g.cursor = Some(cursor);
    }
}

impl BookmarkBox {
    fn create(&mut self, wp: &mut Wp) -> Outcome {
        let init = suggest(wp.ed_ref());
        Outcome::Replace(Prompt::new("Bookmark name:", &init, |wp, s| {
            if let Some(s) = s {
                create(wp, &s);
            }
            None
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Func as F;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    /// Does the choice `label` on the screen have its number and letter
    /// marked (available), or is it all dim?
    fn marked(wp: &Wp, label: &str) -> bool {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        let (y, line) = rows.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label}"));
        let x = line[..line.find(label).unwrap()].chars().count();
        (x..x + label.chars().count()).any(|c| g.cells[y * g.cols + c].fg == crate::dlg::MN.fg)
    }

    fn text(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    fn new(boxes: bool, typed: &str) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxes);
        crate::dlg::set_extras(true);
        let mut wp = Wp::new(80, 25);
        if boxes {
            wp.settings.interface = "62".into();
        }
        wp.settings.quickmark_on_save = false;
        keys(&mut wp, typed);
        wp
    }

    /// "one two three" with the bookmarks first (a place, in front of
    /// "two") and pair (around "three"), the box open.
    fn sample() -> Wp {
        let mut wp = new(true, "one two three");
        wp.ed().cursor = 4;
        assert!(create(&mut wp, "first"));
        wp.ed().block_anchor = Some(9);
        wp.ed().cursor = 14;
        assert!(create(&mut wp, "pair"));
        assert_eq!(text(&wp), "one [Bookmark:first]two [Bookmark:pair]three[Bookmark:pair]");
        wp.ed().cursor = 0;
        wp.push(super::screen());
        wp
    }

    #[test]
    fn the_box_of_6_2_is_behind_mark_5() {
        let mut wp = new(true, "some text");
        wp.input(Input::Func(F::MarkText));
        keys(&mut wp, "5");
        let s = screen(&wp);
        for want in ["═ Bookmark ═", "Bookmark", "Type", "1. Find", "2. Find and Block", "3.→Create...", "4. Rename...", "5. Delete", "6. Move", "N. Name Search", "S. [ ] Set QuickMark in Document on Save", "Set QuickMark Ctrl+Q", "Find QuickMark Ctrl+F", " OK ", " Cancel "] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // with nothing in the list, what works on a bookmark is dim
        for (want, on) in [("1. Find", false), ("2. Find and Block", false), ("3.→Create...", true), ("4. Rename...", false), ("5. Delete", false), ("6. Move", false), ("N. Name Search", true)] {
            assert_eq!(marked(&wp, want), on, "{want}");
        }
        // 1 with nothing in the list says so and stays
        keys(&mut wp, "1");
        assert!(wp.has_screens() && wp.message.as_deref().unwrap_or("").contains("No bookmark"));
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.has_screens());
        crate::dlg::set(false);
    }

    /// The focus (forum): the list has it, Up and Down stay its own; Tab
    /// goes on to the choices, the check box and the buttons, Enter acts.
    #[test]
    fn tab_moves_the_focus_in_the_bookmark_box() {
        let mut wp = sample();
        let bg = |wp: &Wp, s: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let t = screen(wp);
            let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
            g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
        };
        // Down: pair; Tab: 1 Find, Tab: 2 Find and Block, Enter blocks it
        wp.input(Input::Func(F::Down));
        wp.input(Input::Func(F::Tab));
        wp.input(Input::Func(F::Tab));
        assert_eq!(bg(&wp, "Find and Block"), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens());
        assert!(wp.ed_ref().block_anchor.is_some());
        wp.ed().block_anchor = None;
        // Shift-Tab from the list: Cancel; Shift-Tab: OK, Enter finds the first
        wp.push(super::screen());
        wp.input(Input::Func(F::MarRel));
        assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(F::MarRel));
        assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
        // back three: the check box, Space ticks it
        for _ in 0..3 {
            wp.input(Input::Func(F::Left));
        }
        keys(&mut wp, " ");
        assert!(wp.settings.quickmark_on_save, "{}", screen(&wp));
        keys(&mut wp, "s");
        // the numbers still work
        keys(&mut wp, "1");
        assert!(!wp.has_screens());
        assert_eq!(wp.ed_ref().cursor, 5);
        crate::dlg::set(false);
    }

    #[test]
    fn the_5_1_menus_have_the_list_as_an_extra() {
        for f in [F::MarkText, F::TextInOut] {
            let mut wp = new(false, "some text");
            wp.input(Input::Func(f));
            keys(&mut wp, "8");
            let s = screen(&wp);
            assert!(s.contains("1 Hyperlink; 2 Bookmark; 3 Go to Bookmark; 4 Open Link at Cursor;") && s.contains("5 Bookmark List"), "{s}");
            keys(&mut wp, "5");
            assert!(screen(&wp).contains("2. Find and Block"), "{}", screen(&wp));
            wp.input(Input::Func(F::Exit));
            assert!(!wp.has_screens());
        }
    }

    #[test]
    fn create_offers_the_text_that_follows_and_enter_takes_it() {
        let mut wp = new(true, "alpha beta");
        wp.ed().cursor = 6;
        wp.push(super::screen());
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("Bookmark name"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "alpha [Bookmark:beta]beta");
        // a typed name replaces the offer; the same name twice is refused
        wp.ed().cursor = 0;
        wp.push(super::screen());
        keys(&mut wp, "cBETA");
        wp.input(Input::Func(F::Enter));
        assert_eq!(text(&wp), "alpha [Bookmark:beta]beta");
        assert!(wp.message.as_deref().unwrap_or("").contains("already"));
        wp.push(super::screen());
        keys(&mut wp, "cquickmark");
        wp.input(Input::Func(F::Enter));
        assert!(wp.message.as_deref().unwrap_or("").contains("Ctrl-Q") && !text(&wp).contains("uick"));
        crate::dlg::set(false);
    }

    #[test]
    fn find_and_find_and_block() {
        let mut wp = sample();
        let s = screen(&wp);
        assert!(s.contains("first") && s.contains("Place") && s.contains("pair") && s.contains("Block") && s.contains("1.→Find"), "{s}");
        assert!(["1.→Find", "2. Find and Block", "4. Rename...", "5. Delete", "6. Move"].iter().all(|l| marked(&wp, l)));
        // 2 on a bookmark that marks a place: said, the box stays
        keys(&mut wp, "2");
        assert!(wp.has_screens() && wp.message.as_deref().unwrap_or("").contains("not a Block"));
        // 1 goes there
        keys(&mut wp, "1");
        assert!(!wp.has_screens());
        assert_eq!((wp.ed_ref().cursor, wp.ed_ref().block_anchor), (5, None));
        // Down, 2: "three" is blocked
        wp.push(super::screen());
        wp.input(Input::Func(F::Down));
        keys(&mut wp, "b");
        assert!(!wp.has_screens());
        let e = wp.ed_ref();
        assert_eq!(e.block_els().map(|b| crate::ui::els_to_prompt(&b)).as_deref().map(|s| s.trim_end_matches("[Bookmark:pair]")), Some("three"));
        crate::dlg::set(false);
    }

    #[test]
    fn rename_delete_move_and_name_search() {
        let mut wp = sample();
        // Name Search: p goes to pair; Enter ends the search
        keys(&mut wp, "np");
        wp.input(Input::Func(F::Enter));
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("New bookmark name"), "{}", screen(&wp));
        for _ in 0..4 {
            wp.input(Input::Func(F::Backspace));
        }
        keys(&mut wp, "last");
        wp.input(Input::Func(F::Enter));
        assert_eq!(text(&wp), "one [Bookmark:first]two [Bookmark:last]three[Bookmark:last]");
        // back in the box, on the same line; 5 deletes both codes
        assert!(screen(&wp).contains("Find and Block"));
        keys(&mut wp, "5");
        assert_eq!(text(&wp), "one [Bookmark:first]two three");
        assert!(wp.has_screens());
        // 6 moves the one that is left to the cursor (the start)
        keys(&mut wp, "6");
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "[Bookmark:first]one two three");
        // Undo brings it back in one step
        wp.input(Input::Func(F::CtrlLetter('Z')));
        assert_eq!(text(&wp), "one [Bookmark:first]two three");
        // 6 with Block on: the bookmark marks the Block
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 3;
        wp.push(super::screen());
        keys(&mut wp, "m");
        assert_eq!(text(&wp), "[Bookmark:first]one[Bookmark:first] two three");
        crate::dlg::set(false);
    }

    #[test]
    fn the_mouse_selects_and_a_double_click_finds() {
        let mut wp = sample();
        let s = screen(&wp);
        let row = s.lines().position(|l| l.contains("pair") && l.contains("Block")).unwrap();
        let col = s.lines().nth(row).unwrap().find("pair").map(|b| s.lines().nth(row).unwrap()[..b].chars().count()).unwrap();
        wp.mouse(crate::ui::MouseKind::Down, col, row);
        assert!(wp.has_screens());
        keys(&mut wp, "2");
        assert!(wp.ed_ref().block_anchor.is_some() && !wp.has_screens());
        wp.push(super::screen());
        wp.mouse(crate::ui::MouseKind::Double, col, row - 1);
        assert!(!wp.has_screens());
        assert_eq!(wp.ed_ref().cursor, 5);
        // the choices are clickable
        wp.push(super::screen());
        let s = screen(&wp);
        let row = s.lines().position(|l| l.contains("5. Delete")).unwrap();
        let line = s.lines().nth(row).unwrap();
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find("5. Delete").unwrap()].chars().count() + 1, row);
        assert_eq!(text(&wp), "one two [Bookmark:pair]three[Bookmark:pair]");
        crate::dlg::set(false);
    }

    #[test]
    fn the_quickmark_from_the_box_and_at_a_save() {
        let mut wp = new(true, "abc def");
        wp.ed().cursor = 3;
        wp.push(super::screen());
        wp.input(Input::Func(F::CtrlLetter('Q')));
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "abc[Bookmark:QuickMark] def");
        wp.ed().cursor = 0;
        wp.push(super::screen());
        assert!(screen(&wp).contains("Quick"));
        wp.input(Input::Func(F::CtrlLetter('F')));
        assert_eq!(wp.ed_ref().cursor, 4);
        // it keeps its name
        wp.push(super::screen());
        keys(&mut wp, "4x");
        wp.input(Input::Func(F::Enter));
        assert_eq!(text(&wp), "abc[Bookmark:QuickMark] def");
        wp.input(Input::Func(F::Cancel));
        // S: at a save the mark goes to the cursor
        wp.push(super::screen());
        keys(&mut wp, "s");
        assert!(wp.settings.quickmark_on_save && screen(&wp).contains("S. [X] Set QuickMark"));
        wp.input(Input::Func(F::Cancel));
        let e = wp.ed();
        e.cursor = e.doc.els.len();
        before_save(&mut wp);
        assert_eq!(text(&wp), "abc def[Bookmark:QuickMark]");
        let t = crate::settings::Settings::parse(&wp.settings.text());
        assert!(t.quickmark_on_save);
        wp.settings.quickmark_on_save = false;
        wp.ed().cursor = 0;
        before_save(&mut wp);
        assert_eq!(text(&wp), "abc def[Bookmark:QuickMark]");
        crate::dlg::set(false);
    }
}
