//! Help over a menu or box: the Help key (F1, F3 on the original keyboard)
//! opens the page that belongs to the screen that is open, by its title or
//! the function key that opened it; Cancel goes back to the screen as it was.

use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{ScreenKind, Wp};
use std::cell::Cell;

thread_local! {
    /// The function key pressed last on the document.
    static OPENER: Cell<Option<Func>> = const { Cell::new(None) };
}

/// `Wp::input`, before anything else: true when the key opened Help.
pub fn key(wp: &mut Wp, i: &Input) -> bool {
    let Some(t) = wp.screens.iter().rposition(|s| s.kind() != ScreenKind::Overlay) else {
        if let Input::Func(f) = i {
            OPENER.with(|o| o.set(Some(*f)));
        }
        return false;
    };
    if *i != Input::Func(Func::Help) {
        return false;
    }
    let s = &wp.screens[t];
    if matches!(s.kind(), ScreenKind::Help | ScreenKind::KeyCapture) || s.keeps_help_key() {
        return false;
    }
    let title = title_of(wp, t);
    let f = title.as_deref().and_then(page_for).or(OPENER.with(|o| o.get())).unwrap_or(Func::Help);
    crate::help::open_ctx(wp, f, title.unwrap_or_else(|| "this menu".into()));
    true
}

/// The title of screen `t`: that of its box (6.2), or its first line (a
/// full-screen menu of 5.1).
fn title_of(wp: &Wp, t: usize) -> Option<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    let s = &wp.screens[t];
    s.draw(wp, &mut g);
    let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
    for r in &rows {
        if let Some(p) = r.find("═ ") {
            let rest = &r[p + "═ ".len()..];
            if let Some(e) = rest.find(" ═") {
                return Some(rest[..e].trim().to_string()).filter(|t| !t.is_empty());
            }
        }
    }
    if s.full_screen() {
        let first = rows.iter().map(|r| r.trim()).find(|r| !r.is_empty())?;
        return Some(first.split("  ").next().unwrap_or(first).to_string());
    }
    None
}

/// The page for a title: the Help pages for Help's own screens, else the
/// feature of the index with that name.
fn page_for(title: &str) -> Option<Func> {
    let t = title.trim_start_matches("Help: ");
    if ["How Do I", "Coaches", "Tutorial", "Help"].contains(&t) {
        return Some(Func::Help);
    }
    let short = t.split(": ").last().unwrap_or(t);
    crate::help::feature_func(t).or_else(|| crate::help::feature_func(short))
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

    fn doc(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxes);
        let mut wp = Wp::new(80, 25);
        for c in "some text".chars() {
            wp.input(Input::Char(c));
        }
        wp
    }

    #[test]
    fn help_inside_a_box_and_back_unchanged() {
        for boxes in [false, true] {
            let mut wp = doc(boxes);
            wp.input(Input::Func(F::Format));
            wp.input(Input::Char('1'));
            let before = screen(&wp);
            let n = wp.screens.len();
            wp.input(Input::Func(F::Help));
            let s = screen(&wp);
            assert!(s.contains("Format (Shift-F8)") && s.contains("Help for"), "{boxes}: {s}");
            assert!(s.contains(if boxes { "Help for Line Format" } else { "Help for Format: Line" }), "{boxes}: {s}");
            // a function key there shows its page, as Help always does
            wp.input(Input::Func(F::Bold));
            assert!(screen(&wp).contains("Bold (F6)"));
            wp.input(Input::Func(F::Cancel));
            assert_eq!(wp.screens.len(), n);
            assert_eq!(screen(&wp), before, "{boxes}");
        }
        crate::dlg::set(false);
    }

    #[test]
    fn the_page_follows_the_box() {
        let mut wp = doc(true);
        wp.input(Input::Func(F::Print));
        wp.input(Input::Func(F::Help));
        assert!(screen(&wp).contains("Print (Shift-F7)"), "{}", screen(&wp));
        wp.input(Input::Func(F::Esc));
        assert!(!screen(&wp).contains("Help for"));
        wp.input(Input::Func(F::Cancel));
        // a prompt of 5.1
        let mut wp = doc(false);
        wp.input(Input::Func(F::SearchFwd));
        wp.input(Input::Char('x'));
        wp.input(Input::Func(F::Help));
        assert!(screen(&wp).contains("Search (F2)"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains("Srch:") && !screen(&wp).contains("Help for"), "{}", screen(&wp));
        wp.input(Input::Func(F::Cancel));
        // Help itself, How Do I
        let mut wp = doc(true);
        crate::howdoi::open(&mut wp);
        wp.input(Input::Func(F::Help));
        assert!(screen(&wp).contains("Help for How Do I"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn where_the_help_key_means_something_it_keeps_its_meaning() {
        // a screen that takes the key itself (the macro editor, the hyphenation prompt)
        struct Takes(std::rc::Rc<Cell<bool>>);
        impl crate::ui::Screen for Takes {
            fn input(&mut self, _: &mut Wp, i: &Input) -> crate::ui::Outcome {
                self.0.set(*i == Input::Func(F::Help));
                crate::ui::Outcome::Keep
            }
            fn draw(&self, _: &Wp, _: &mut Grid) {}
            fn keeps_help_key(&self) -> bool {
                true
            }
        }
        let got = std::rc::Rc::new(Cell::new(false));
        let mut wp = doc(false);
        wp.push(Box::new(Takes(got.clone())));
        wp.input(Input::Func(F::Help));
        assert!(got.get() && wp.screens.len() == 1);
        // the original keyboard: F1 is Cancel in a box, the Help key is F3
        let mut wp = doc(false);
        wp.alternate_keys = false;
        wp.input(Input::Func(F::Format));
        crate::dispatch_key(&mut wp, crate::keys::KeyIn { k: crate::keys::K::F(1), m: Default::default() });
        assert!(!wp.has_screens(), "{}", screen(&wp));
        wp.input(Input::Func(F::Format));
        crate::dispatch_key(&mut wp, crate::keys::KeyIn { k: crate::keys::K::F(3), m: Default::default() });
        assert!(screen(&wp).contains("Help for"), "{}", screen(&wp));
        // the alternate keyboard: F1 is Help, F3 is Repeat
        let mut wp = doc(false);
        wp.alternate_keys = true;
        wp.input(Input::Func(F::Format));
        crate::dispatch_key(&mut wp, crate::keys::KeyIn { k: crate::keys::K::F(1), m: Default::default() });
        assert!(screen(&wp).contains("Help for"), "{}", screen(&wp));
    }
}
