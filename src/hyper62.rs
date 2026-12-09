//! Hypertext as 6.2 has it (Alt-F5, 6 in the 6.2 interface; Alt-F5, 8
//! Bookmark/Link in 5.1 with extras): a link jumps to a bookmark, to
//! another document (and a bookmark there) or runs a macro; it looks like
//! highlighted text or like a button; Return from Jump goes back (a stack
//! of places, across documents); Next and Previous Link; Edit and Delete;
//! "Hypertext is Active" lets Enter on a link jump.
//!
//! The target is the text of `[Link:…]`: `#name` a bookmark, `doc:file`
//! or `doc:file#name` another document, `macro:name` a macro, anything
//! else an address for the browser.  A button is a mark right behind the
//! `[Link:…]` code.

use crate::doc::*;
use crate::dlg;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;

/// What marks a `Code::Unknown` as the button mark of a link.
pub const BUTTON: &[u8] = b"\0hbtn";

pub fn button_mark() -> El {
    El::Code(Code::Unknown { name: "Hypertext Button".into(), data: BUTTON.to_vec() })
}

pub fn is_button(e: &El) -> bool {
    matches!(e, El::Code(Code::Unknown { data, .. }) if data == BUTTON)
}

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    /// Return from Jump: (document, cursor) before each jump
    static BACK: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
}

pub fn active() -> bool {
    ACTIVE.with(|a| a.get())
}

pub fn set_active(on: bool) {
    ACTIVE.with(|a| a.set(on));
}

/// The `[Link:…]` code of the link at element `i`: its index.
pub fn link_code_at(els: &[El], i: usize) -> Option<usize> {
    if matches!(els.get(i), Some(El::Code(Code::Link(_)))) {
        return Some(i);
    }
    for k in (0..i.min(els.len())).rev() {
        match &els[k] {
            El::Code(Code::Link(_)) => return Some(k),
            El::Code(Code::LinkEnd) => return None,
            _ => {}
        }
    }
    None
}

/// The whole link at `i`: from its `[Link:…]` to behind its `[Link End]`.
fn link_range(els: &[El], i: usize) -> Option<(usize, usize)> {
    let s = link_code_at(els, i)?;
    let e = (s + 1..els.len()).find(|&k| matches!(els[k], El::Code(Code::LinkEnd))).map_or(els.len(), |k| k + 1);
    Some((s, e))
}

/// The kind of a target: 0 bookmark, 1 other document, 2 macro, 3 address.
pub fn kind_of(url: &str) -> u8 {
    if url.starts_with('#') {
        0
    } else if url.starts_with("doc:") {
        1
    } else if url.starts_with("macro:") {
        2
    } else {
        3
    }
}

/// Jump/Run the link at the cursor.
pub fn jump(wp: &mut Wp) {
    let e = wp.ed_ref();
    match crate::links::link_at(&e.doc.els, e.cursor) {
        Some(u) => follow(wp, &u),
        None => wp.flash("No hypertext link at the cursor"),
    }
}

/// Follow a target; a jump can be gone back from.
pub fn follow(wp: &mut Wp, url: &str) {
    let here = (wp.cur, wp.ed_ref().cursor);
    match kind_of(url) {
        2 => {
            let name = url.trim_start_matches("macro:").trim().to_string();
            crate::macros::run_named(wp, &name);
        }
        1 => {
            let rest = url.trim_start_matches("doc:");
            let (file, mark) = match rest.rsplit_once('#') {
                Some((f, m)) => (f.trim(), Some(m.trim())),
                None => (rest.trim(), None),
            };
            let p = wp.resolve_path(file);
            if !p.exists() {
                return wp.flash(&format!("ERROR: File not found — {}", p.display()));
            }
            if !open_other(wp, &p) {
                return;
            }
            BACK.with(|b| b.borrow_mut().push(here));
            if let Some(m) = mark.filter(|m| !m.is_empty()) {
                crate::links::follow(wp, &format!("#{m}"));
            }
        }
        0 => {
            let found = crate::links::find_bookmark(&wp.ed_ref().doc.els, &url[1..]).is_some();
            if found {
                BACK.with(|b| b.borrow_mut().push(here));
            }
            crate::links::follow(wp, url);
        }
        _ => crate::links::follow(wp, url),
    }
}

/// The document of file `p`: the one open already, else a free one.
fn open_other(wp: &mut Wp, p: &std::path::Path) -> bool {
    let same = |q: &Option<PathBuf>| q.as_ref().is_some_and(|q| crate::history::same_path(q, p));
    if let Some(k) = (0..wp.docs.len()).find(|&k| same(&wp.docs[k].path)) {
        wp.switch_to(k);
        return true;
    }
    match (0..wp.docs.len()).find(|&k| !wp.doc_in_use(k)) {
        Some(k) => {
            wp.switch_to(k);
            wp.retrieve(p);
            wp.after_edit();
            true
        }
        None => {
            wp.flash("ERROR: All documents are in use — exit one first (F7)");
            false
        }
    }
}

/// Return from Jump: back to where the last jump started.
pub fn back(wp: &mut Wp) {
    match BACK.with(|b| b.borrow_mut().pop()) {
        Some((d, c)) => {
            if d < wp.docs.len() {
                wp.switch_to(d);
                let e = wp.ed();
                e.block_anchor = None;
                e.cursor = c.min(e.doc.els.len());
                wp.after_edit();
            }
        }
        None => wp.flash("There is no jump to return from"),
    }
}

/// Go to Next / Previous Link.
pub fn step(wp: &mut Wp, next: bool) {
    let e = wp.ed();
    let els = &e.doc.els;
    let here = link_code_at(els, e.cursor);
    let is_link = |k: &usize| matches!(els[*k], El::Code(Code::Link(_)));
    let found = if next { (e.cursor.min(els.len())..els.len()).filter(|k| Some(*k) != here).find(is_link) } else { (0..here.unwrap_or(e.cursor).min(els.len())).rev().find(is_link) };
    match found {
        Some(k) => {
            e.block_anchor = None;
            e.cursor = k + 1 + usize::from(els.get(k + 1).is_some_and(is_button));
            wp.after_edit();
        }
        None => wp.flash(if next { "No more links" } else { "No link before the cursor" }),
    }
}

/// Delete the link at the cursor (its codes; the text stays), or every
/// link in the Block.
pub fn delete(wp: &mut Wp) {
    let e = wp.ed();
    let (s, t) = match e.block_range() {
        Some(r) => r,
        None => match link_range(&e.doc.els, e.cursor) {
            Some(r) => r,
            None => return wp.flash("No hypertext link at the cursor"),
        },
    };
    let mut els = e.doc.els.clone();
    let mut cur = e.cursor;
    let mut k = s.min(els.len());
    let mut end = t.min(els.len());
    let mut n = 0;
    while k < end {
        if matches!(els[k], El::Code(Code::Link(_) | Code::LinkEnd)) || is_button(&els[k]) {
            els.remove(k);
            end -= 1;
            cur -= usize::from(cur > k);
            n += 1;
        } else {
            k += 1;
        }
    }
    if n == 0 {
        return wp.flash("No hypertext link in the Block");
    }
    let e = wp.ed();
    e.block_anchor = None;
    e.set_els(els);
    e.cursor = cur.min(e.doc.els.len());
    e.settle();
    wp.after_edit();
}

/// Put a link with `url` (and a button mark) around the Block, or put
/// `text` in at the cursor as the text of the link.
fn create(wp: &mut Wp, url: &str, button: bool) {
    crate::links::insert_link(wp, url);
    if button {
        let e = wp.ed();
        if let Some(k) = (0..e.cursor.min(e.doc.els.len())).rev().find(|&k| matches!(&e.doc.els[k], El::Code(Code::Link(u)) if u == url)) {
            let mut els = e.doc.els.clone();
            els.insert(k + 1, button_mark());
            let c = e.cursor + 1;
            e.set_els(els);
            e.cursor = c.min(e.doc.els.len());
            e.settle();
            wp.after_edit();
        }
    }
}

/// Change the target and the look of the link at `at` (its `[Link:…]`).
fn change(wp: &mut Wp, at: usize, url: &str, button: bool) {
    let e = wp.ed();
    let mut els = e.doc.els.clone();
    let mut cur = e.cursor;
    els[at] = El::Code(Code::Link(url.to_string()));
    let has = els.get(at + 1).is_some_and(is_button);
    if has && !button {
        els.remove(at + 1);
        cur -= usize::from(cur > at + 1);
    } else if !has && button {
        els.insert(at + 1, button_mark());
        cur += usize::from(cur > at);
    }
    e.set_els(els);
    e.cursor = cur.min(e.doc.els.len());
    e.settle();
    wp.after_edit();
}

// ================================================================ boxes

/// The Hypertext box of 6.2 (Alt-F5, 6), or its choices in 5.1 (extras).
pub fn menu() -> Box<dyn Screen> {
    Box::new(Menu)
}

struct Menu;

const ITEMS: [(char, &str); 8] = [
    ('1', "~Create Link..."),
    ('2', "~Edit Link..."),
    ('3', "~Delete Link(s)"),
    ('4', "~Jump/Run"),
    ('5', "~Return from Jump"),
    ('6', "Go to ~Next Link"),
    ('7', "Go to ~Previous Link"),
    ('9', "Hypertext is ~Active"),
];

impl Screen for Menu {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let c = match i {
            Input::Char(c) => c.to_ascii_lowercase(),
            Input::Func(Func::Exit | Func::Cancel | Func::Esc | Func::Enter) => return Outcome::Close,
            _ => return Outcome::Keep,
        };
        let k = ITEMS.iter().position(|(n, l)| *n == c || dlg::mnemonic(l) == Some(c));
        match k.map(|k| ITEMS[k].0) {
            Some('1') => return Outcome::Replace(Box::new(LinkBox::new(wp, None))),
            Some('2') => {
                let e = wp.ed_ref();
                return match link_code_at(&e.doc.els, e.cursor) {
                    Some(at) => Outcome::Replace(Box::new(LinkBox::new(wp, Some(at)))),
                    None => {
                        wp.flash("No hypertext link at the cursor");
                        Outcome::Keep
                    }
                };
            }
            Some('3') => delete(wp),
            Some('4') => jump(wp),
            Some('5') => back(wp),
            Some('6') => step(wp, true),
            Some('7') => step(wp, false),
            Some('9') => {
                set_active(!active());
                return Outcome::Keep;
            }
            _ => return Outcome::Keep,
        }
        Outcome::Close
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if dlg::on() {
            let (w, h) = (34, ITEMS.len() + 6);
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, "Hypertext");
            // what has nothing to work on now is dim: no link at the
            // cursor, no jump to return from, no link in the document
            let e = wp.ed_ref();
            let at = link_code_at(&e.doc.els, e.cursor).is_some();
            let any = e.doc.els.iter().any(|el| matches!(el, El::Code(Code::Link(_))));
            let back = BACK.with(|b| !b.borrow().is_empty());
            for (k, (n, l)) in ITEMS.iter().enumerate() {
                let label = if *n == '9' { format!("{} {l}", if active() { "[X]" } else { "[ ]" }) } else { l.to_string() };
                let row = y + 2 + k + usize::from(*n == '9');
                let off = match n {
                    '2' | '4' => !at,
                    '3' => !at && e.block_range().is_none(),
                    '5' => !back,
                    '6' | '7' => !any,
                    _ => false,
                };
                if off {
                    dlg::choice_off(g, x + 2, row, *n, &label);
                } else {
                    dlg::choice(wp, g, x + 2, row, *n, &label, false);
                }
            }
            let by = y + h - 2;
            let b = dlg::button(wp, g, x + w - 19, by, "OK", true, Input::Func(Func::Exit));
            dlg::button(wp, g, b + 1, by, "Cancel", false, Input::Func(Func::Cancel));
            g.cursor = Some((x + w - 18, by));
            return;
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row - 1, 0, g.cols, ' ', st);
        g.text(0, row - 1, &format!("Hypertext is Active: {}", if active() { "Yes" } else { "No" }), st);
        g.fill_row(row, 0, g.cols, ' ', st);
        let mut c = 0;
        for (n, l) in ITEMS {
            let _ = l;
            let l = ["~Create", "~Edit", "~Delete", "~Jump", "~Return", "~Next", "~Previous", "~Active"][ITEMS.iter().position(|x| x.0 == n).unwrap_or(0)];
            let c0 = c;
            c = g.text(c, row, &format!("{n} "), st);
            c = g.text_mn(c, row, l, st, wp.theme.bold);
            wp.hit(row, c0, c, HitAction::Input(Input::Char(n)));
            c = g.text(c, row, "; ", st);
        }
        let c = g.text(c.saturating_sub(2), row, ": 0", st);
        g.cursor = Some((c - 1, row));
    }
}

/// Create Hypertext Link / Edit Hypertext Link.
struct LinkBox {
    /// the `[Link:…]` edited (None: a new one)
    at: Option<usize>,
    /// 0 bookmark, 1 other document, 2 macro, 3 address
    kind: u8,
    /// bookmark, document, bookmark there, macro, address
    f: [String; 5],
    button: bool,
    /// the field being typed
    typing: Option<usize>,
}

impl LinkBox {
    fn new(wp: &Wp, at: Option<usize>) -> LinkBox {
        let mut b = LinkBox { at, kind: 0, f: Default::default(), button: false, typing: Some(0) };
        let els = &wp.ed_ref().doc.els;
        if let Some(El::Code(Code::Link(u))) = at.and_then(|k| els.get(k)) {
            b.typing = None;
            b.kind = kind_of(u);
            b.button = els.get(at.unwrap() + 1).is_some_and(is_button);
            match b.kind {
                0 => b.f[0] = u[1..].to_string(),
                1 => {
                    let r = u.trim_start_matches("doc:");
                    let (d, m) = r.rsplit_once('#').unwrap_or((r, ""));
                    (b.f[1], b.f[2]) = (d.into(), m.into());
                }
                2 => b.f[3] = u.trim_start_matches("macro:").into(),
                _ => b.f[4] = u.clone(),
            }
        }
        b
    }

    fn url(&self) -> String {
        match self.kind {
            0 => format!("#{}", self.f[0].trim()),
            1 if self.f[2].trim().is_empty() => format!("doc:{}", self.f[1].trim()),
            1 => format!("doc:{}#{}", self.f[1].trim(), self.f[2].trim()),
            2 => format!("macro:{}", self.f[3].trim()),
            _ => crate::links::normalize_url(&self.f[4]),
        }
    }

    fn ok(&self, wp: &mut Wp) {
        let main = [0, 1, 3, 4][self.kind as usize];
        if self.f[main].trim().is_empty() {
            return;
        }
        let url = self.url();
        match self.at {
            Some(at) => change(wp, at, &url, self.button),
            None => create(wp, &url, self.button),
        }
    }
}

const FIELD_OF: [(char, u8, usize); 5] = [('1', 0, 0), ('2', 1, 1), ('b', 1, 2), ('3', 2, 3), ('4', 3, 4)];

impl Screen for LinkBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(k) = self.typing {
            match i {
                Input::Char(c) => self.f[k].push(*c),
                Input::Func(Func::Backspace) => {
                    self.f[k].pop();
                }
                Input::Func(Func::Enter | Func::Tab) => self.typing = None,
                Input::Func(Func::Exit) => {
                    self.ok(wp);
                    return Outcome::Close;
                }
                Input::Func(Func::Cancel | Func::Esc) => self.typing = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        match i {
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                if let Some((_, kind, f)) = FIELD_OF.iter().find(|x| x.0 == c) {
                    self.kind = *kind;
                    self.typing = Some(*f);
                }
                match c {
                    '5' | 'h' => self.button = false,
                    '6' | 'u' => self.button = true,
                    _ => {}
                }
            }
            Input::Func(Func::Enter | Func::Exit) => {
                self.ok(wp);
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let title = if self.at.is_some() { "Edit Hypertext Link" } else { "Create Hypertext Link" };
        let labels = ["Go to Bookmark:", "Go to Other Document:", "Bookmark:", "Run Macro:", "Web or E-mail Address:"];
        if !dlg::on() {
            let st = wp.theme.normal;
            let base = g.rows.saturating_sub(10);
            for r in base..g.rows {
                g.fill_row(r, 0, g.cols, ' ', st);
            }
            g.text(0, base, &format!("{title}: "), st);
            let mut cursor = None;
            for (n, (key, kind, f)) in FIELD_OF.iter().enumerate() {
                let r = base + 2 + n;
                let mark = if *f == 2 { "   " } else if self.kind == *kind { "(*)" } else { "( )" };
                let c = g.text(2, r, &format!("{} {mark} {:<24}", key.to_ascii_uppercase(), labels[n]), st);
                let e = g.text(c, r, &self.f[*f], st);
                if self.typing == Some(*f) {
                    cursor = Some((e, r));
                }
            }
            g.text(2, base + 8, &format!("5 ({}) Highlighted Text   6 ({}) Button", if self.button { ' ' } else { '*' }, if self.button { '*' } else { ' ' }), st);
            let row = g.rows - 1;
            g.text(0, row, if self.typing.is_some() { "Type, then Enter; F7 makes the link" } else { "1-4 B: the target; 5 6: the look; F7 or Enter makes the link; Esc cancels" }, st);
            g.cursor = cursor.or(Some((0, row)));
            return;
        }
        let (w, h) = (70.min(g.cols), 15);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        dlg::inner(g, x + 2, y + 1, w - 4, 7, "Hypertext Action");
        let fx = x + 36;
        let mut cursor = None;
        for (n, (key, kind, f)) in FIELD_OF.iter().enumerate() {
            let r = y + 2 + n;
            let label = if *f == 2 { format!("    ~{}", labels[n]) } else { format!("{} {}", if self.kind == *kind { "(•)" } else { "( )" }, labels[n]) };
            dlg::choice(wp, g, x + 4, r, key.to_ascii_uppercase(), &label, false);
            g.fill_row(r, fx, x + w - 4, ' ', dlg::BTN);
            let e = g.text(fx, r, &self.f[*f].chars().take(x + w - 5 - fx).collect::<String>(), dlg::BTN);
            if self.typing == Some(*f) {
                cursor = Some((e, r));
            }
        }
        dlg::inner(g, x + 2, y + 8, 30, 4, "Hypertext Appearance");
        dlg::choice(wp, g, x + 4, y + 9, '5', &format!("{} ~Highlighted Text", if self.button { "( )" } else { "(•)" }), false);
        dlg::choice(wp, g, x + 4, y + 10, '6', &format!("{} B~utton (Graphic)", if self.button { "(•)" } else { "( )" }), false);
        let by = y + h - 2;
        let b = dlg::button(wp, g, x + w - 21, by, "OK", true, Input::Func(Func::Exit));
        dlg::button(wp, g, b + 1, by, "Cancel", false, Input::Func(Func::Cancel));
        g.cursor = cursor.or(Some((x + w - 20, by)));
    }
}

/// Enter in the text while Hypertext is Active: the link at the cursor jumps.
pub fn enter(wp: &mut Wp) -> bool {
    if !active() || wp.has_screens() || wp.ed_ref().reveal || wp.ed_ref().block_anchor.is_some() {
        return false;
    }
    let e = wp.ed_ref();
    match crate::links::link_at(&e.doc.els, e.cursor) {
        Some(u) => {
            follow(wp, &u);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn f(wp: &mut Wp, x: Func) {
        wp.input(Input::Func(x));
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

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    /// "Start here" with a bookmark "end" behind "the end", the cursor on "Start".
    fn doc(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxes);
        set_active(false);
        let mut wp = Wp::new(80, 25);
        keys(&mut wp, "Start here and ");
        wp.ed().insert_code(Code::Bookmark("end".into()));
        keys(&mut wp, "the end");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        wp
    }

    /// Block the first word, Alt-F5, 6 (6.2) and Create Link.
    fn create_on_first_word(wp: &mut Wp) {
        f(wp, Func::Block);
        f(wp, Func::WordRight);
        f(wp, Func::Left);
        wp.push(menu());
        keys(wp, "1");
    }

    #[test]
    fn the_hypertext_box_jumps_and_returns() {
        let mut wp = doc(true);
        wp.push(menu());
        let s = screen(&wp);
        for w in ["═ Hypertext ═", "1. Create Link...", "2. Edit Link...", "3. Delete Link(s)", "4. Jump/Run", "5. Return from Jump", "6. Go to Next Link", "7. Go to Previous Link", "9. [ ] Hypertext is Active", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // no link yet: only Create and Active
        for (w, on) in [("1. Create Link...", true), ("2. Edit Link...", false), ("3. Delete Link(s)", false), ("4. Jump/Run", false), ("5. Return from Jump", false), ("6. Go to Next Link", false), ("7. Go to Previous Link", false), ("9. [ ] Hypertext is Active", true)] {
            assert_eq!(marked(&wp, w), on, "{w}");
        }
        f(&mut wp, Func::Cancel);
        create_on_first_word(&mut wp);
        let s = screen(&wp);
        for w in ["═ Create Hypertext Link ═", "Hypertext Action", "1. (•) Go to Bookmark:", "2. ( ) Go to Other Document:", "B.     Bookmark:", "3. ( ) Run Macro:", "4. ( ) Web or E-mail Address:", "Hypertext Appearance", "5. (•) Highlighted Text", "6. ( ) Button (Graphic)"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "end");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "6");
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).starts_with("[Link:#end][Hypertext Button]Start[Link End] here"), "{}", codes(&wp));
        // Jump/Run, Return from Jump
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Right);
        let start = wp.ed_ref().cursor;
        wp.push(menu());
        for w in ["2. Edit Link...", "3. Delete Link(s)", "4. Jump/Run", "6. Go to Next Link", "7. Go to Previous Link"] {
            assert!(marked(&wp, w), "{w}");
        }
        assert!(!marked(&wp, "5. Return from Jump"));
        keys(&mut wp, "4");
        let bm = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Bookmark(_)))).unwrap();
        assert_eq!(wp.ed_ref().cursor, bm + 1);
        wp.push(menu());
        assert!(marked(&wp, "5. Return from Jump") && !marked(&wp, "2. Edit Link..."));
        keys(&mut wp, "5");
        assert_eq!(wp.ed_ref().cursor, start);
        // Hypertext is Active: Enter on the link jumps
        wp.push(menu());
        keys(&mut wp, "9");
        assert!(screen(&wp).contains("9. [X] Hypertext is Active"));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Enter);
        assert_eq!(wp.ed_ref().cursor, bm + 1, "{}", codes(&wp));
        back(&mut wp);
        set_active(false);
        // Edit: another target, highlighted text
        wp.push(menu());
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("═ Edit Hypertext Link ═") && screen(&wp).contains("6. (•) Button"), "{}", screen(&wp));
        keys(&mut wp, "3mymacro");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "5");
        f(&mut wp, Func::Exit);
        assert!(codes(&wp).starts_with("[Link:macro:mymacro]Start[Link End]"), "{}", codes(&wp));
        // a macro link runs the macro (here: not found)
        jump(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("MYMACRO")), "{:?}", wp.message);
        // Next / Previous link, Delete
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        step(&mut wp, true);
        assert_eq!(wp.ed_ref().cursor, 1);
        step(&mut wp, true);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("No more")));
        delete(&mut wp);
        assert!(codes(&wp).starts_with("Start here"), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn a_link_to_another_document_and_back() {
        let mut wp = doc(false);
        let p = std::env::temp_dir().join("bsw51_hyper_other.bsw");
        let mut other = Document::from_text("Other text ");
        other.els.push(El::Code(Code::Bookmark("there".into())));
        other.els.extend(Document::from_text("here").els);
        crate::fileio::save(&p, &other).unwrap();
        // 5.1: the choices on the bottom line (extras)
        wp.push(menu());
        assert!(screen(&wp).contains("1 Create; 2 Edit; 3 Delete; 4 Jump; 5 Return; 6 Next; 7 Previous; 9 Active: 0"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        create_on_first_word(&mut wp);
        f(&mut wp, Func::Enter);
        keys(&mut wp, "2");
        keys(&mut wp, &p.display().to_string());
        f(&mut wp, Func::Enter);
        keys(&mut wp, "bthere");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).starts_with("[Link:doc:"), "{}", codes(&wp));
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Right);
        jump(&mut wp);
        assert_eq!(wp.cur, 1);
        let e = wp.ed_ref();
        assert!(matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::Bookmark(n))) if n == "there"), "{}", codes(&wp));
        back(&mut wp);
        assert_eq!(wp.cur, 0);
        back(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("no jump")));
        let _ = std::fs::remove_file(&p);
    }
}
