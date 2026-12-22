//! Double-click on a special character in Reveal Codes: the table of
//! characters (`chargrid`) opens with that character selected; the one
//! chosen there takes its place, Cancel leaves it.

use crate::doc::El;
use crate::grid::Grid;
use crate::keys::Input;
use crate::ui::{Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// Is element `i` a character Reveal Codes shows with its number (`[ä:1,31]`)?
pub fn takes(wp: &Wp, i: usize) -> bool {
    matches!(wp.ed_ref().doc.els.get(i), Some(El::Ch(c)) if crate::reveal::char_text(*c).is_some())
}

pub fn open(wp: &mut Wp, i: usize) {
    let Some(El::Ch(c)) = wp.ed_ref().doc.els.get(i).cloned() else { return };
    let e = wp.ed();
    e.block_anchor = None;
    e.cursor = i;
    let table = crate::chargrid::screen_at(wp, c);
    wp.push(Box::new(Swap { table, at: i, old: c }));
}

/// Stands under the table while it has a key or click, and takes the
/// character it gives (`menus::put_composed`).
struct Catch(Rc<RefCell<String>>);

impl Screen for Catch {
    fn input(&mut self, _: &mut Wp, _: &Input) -> Outcome {
        Outcome::Keep
    }
    fn draw(&self, _: &Wp, _: &mut Grid) {}
    fn take_text(&mut self, s: &str) -> bool {
        self.0.borrow_mut().push_str(s);
        true
    }
}

struct Swap {
    table: Box<dyn Screen>,
    /// the character that was clicked, and where
    at: usize,
    old: char,
}

impl Swap {
    fn run(&mut self, wp: &mut Wp, f: impl FnOnce(&mut dyn Screen, &mut Wp) -> Outcome) -> Outcome {
        let got = Rc::new(RefCell::new(String::new()));
        let base = wp.screens.len();
        wp.push(Box::new(Catch(got.clone())));
        let out = f(self.table.as_mut(), wp);
        wp.screens.truncate(base);
        let new = got.take();
        let e = wp.ed();
        if !new.is_empty() && new != self.old.to_string() && e.doc.els.get(self.at) == Some(&El::Ch(self.old)) {
            e.snapshot();
            e.doc.els.splice(self.at..self.at + 1, new.chars().map(El::Ch));
            e.dirty();
            wp.after_edit();
        }
        out
    }
}

impl Screen for Swap {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.run(wp, |t, wp| t.input(wp, i))
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.run(wp, |t, wp| t.mouse_select(wp, n, double))
    }
    fn wheel(&mut self, wp: &mut Wp, n: i32) -> bool {
        self.table.wheel(wp, n)
    }
    fn kind(&self) -> ScreenKind {
        self.table.kind()
    }
    fn full_screen(&self) -> bool {
        self.table.full_screen()
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.table.draw(wp, g)
    }
}
