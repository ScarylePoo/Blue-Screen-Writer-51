//! Dragging the Block with the mouse (from 6.x): the button pressed
//! inside the Block and let go somewhere else moves the blocked text
//! there; with Ctrl held down it is copied.  A click inside the Block
//! that does not leave it is the click it always was.

use crate::ui::{MouseKind, Wp};
use std::cell::Cell;

thread_local! {
    /// the Block the button went down in (start, end), and has the pointer left it?
    static DRAG: Cell<Option<(usize, usize, bool)>> = const { Cell::new(None) };
    static CTRL: Cell<bool> = const { Cell::new(false) };
}

/// The Ctrl key as the window sees it (tests set it themselves).
pub fn set_ctrl(down: bool) {
    CTRL.with(|c| c.set(down));
}

/// Is a Block being dragged (the pointer has left it)?
#[cfg(test)]
pub fn dragging() -> bool {
    DRAG.with(|d| d.get()).is_some_and(|d| d.2)
}

/// The button was let go where there is no text.
pub fn release() {
    DRAG.with(|d| d.set(None));
}

/// A mouse event on the text at element `i`.  True: it belongs to the
/// drag of a Block (nothing else is to be done with it).
pub fn mouse(wp: &mut Wp, i: usize, kind: MouseKind) -> bool {
    match kind {
        MouseKind::Down => {
            let inside = wp.ed_ref().block_range().filter(|&(s, e)| s <= i && i < e);
            DRAG.with(|d| d.set(inside.map(|(s, e)| (s, e, false))));
            inside.is_some()
        }
        MouseKind::Drag => {
            let Some((s, e, moved)) = DRAG.with(|d| d.get()) else { return false };
            if !moved && (i < s || i > e) {
                DRAG.with(|d| d.set(Some((s, e, true))));
                wp.message = Some(if CTRL.with(|c| c.get()) { "Copy Block: let go at the new place" } else { "Move Block: let go at the new place (Ctrl copies)" }.into());
            }
            true
        }
        MouseKind::Up => {
            let Some((s, e, moved)) = DRAG.with(|d| d.take()) else { return false };
            let ed = wp.ed();
            if ed.block_range() != Some((s, e)) {
                return false;
            }
            if !moved || (s..=e).contains(&i) {
                // (a click in the Block: Block off, the cursor there)
                if !moved {
                    ed.block_anchor = None;
                    ed.cursor = i.min(ed.doc.els.len());
                }
                wp.message = None;
                wp.after_edit();
                return true;
            }
            let copy = CTRL.with(|c| c.get());
            let block = ed.block_els().unwrap_or_default();
            let mut d = crate::doc::Document { els: ed.doc.els.clone(), nest_start: ed.doc.nest_start.clone(), ..Default::default() };
            let mut at = i.min(d.els.len());
            if !copy {
                let codes = crate::editor::drain_whole(&mut d, s, e);
                if at > e {
                    at = at + codes - (e - s);
                }
            }
            let block = crate::editor::attrs_fitted(&d, &block, at);
            let n = block.len();
            let mut els = d.els;
            els.splice(at..at, block);
            // (one step for Undo)
            ed.block_anchor = None;
            ed.set_els(els);
            ed.cursor = at + n;
            ed.doc.normalize_attrs_keep(&mut ed.cursor);
            ed.modified = true;
            ed.relayout();
            wp.message = None;
            wp.after_edit();
            true
        }
        _ => {
            DRAG.with(|d| d.set(None));
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Func, Input};

    fn text(wp: &Wp) -> String {
        wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len())
    }

    /// "one two three" with "two " blocked, drawn so that the mouse finds the text.
    fn sample() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(false);
        for c in "one two three".chars() {
            wp.input(Input::Char(c));
        }
        wp.ed().block_anchor = Some(4);
        wp.ed().cursor = 8;
        set_ctrl(false);
        draw(&wp);
        wp
    }

    fn draw(wp: &Wp) {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
    }

    /// The screen cell of element `i` of the first line.
    fn at(wp: &Wp, i: usize) -> (usize, usize) {
        let row = wp.doc_top();
        let col = (0..wp.cols).find(|&c| wp.doc_index_at(c, row) == Some(i)).unwrap();
        (col, row)
    }

    fn drag(wp: &mut Wp, from: usize, to: usize) {
        let (c, r) = at(wp, from);
        wp.mouse(MouseKind::Down, c, r);
        let (c, r) = at(wp, to);
        wp.mouse(MouseKind::Drag, c, r);
        draw(wp);
        wp.mouse(MouseKind::Up, c, r);
    }

    #[test]
    fn dragging_the_block_moves_it_and_undo_takes_it_back_in_one_step() {
        let mut wp = sample();
        drag(&mut wp, 5, 13);
        assert_eq!(text(&wp), "one threetwo ");
        assert!(wp.ed_ref().block_anchor.is_none() && wp.ed_ref().cursor == 13);
        wp.input(Input::Func(Func::CtrlLetter('Z')));
        assert_eq!(text(&wp), "one two three");
        // to a place before the Block
        let mut wp = sample();
        drag(&mut wp, 6, 0);
        assert_eq!(text(&wp), "two one three");
    }

    #[test]
    fn with_ctrl_the_block_is_copied() {
        let mut wp = sample();
        set_ctrl(true);
        drag(&mut wp, 5, 0);
        set_ctrl(false);
        assert_eq!(text(&wp), "two one two three");
    }

    #[test]
    fn a_click_inside_the_block_and_a_drag_from_outside_are_what_they_were() {
        let mut wp = sample();
        let (c, r) = at(&wp, 5);
        wp.mouse(MouseKind::Down, c, r);
        wp.mouse(MouseKind::Up, c, r);
        assert_eq!(text(&wp), "one two three");
        assert!(wp.ed_ref().block_anchor.is_none() && wp.ed_ref().cursor == 5);
        // a drag that starts outside the Block blocks anew
        let mut wp = sample();
        drag(&mut wp, 0, 3);
        assert_eq!(text(&wp), "one two three");
        assert_eq!(wp.ed_ref().block_range(), Some((0, 3)));
        // dragged about and let go inside the Block: nothing moves, the Block stays
        let mut wp = sample();
        let (c, r) = at(&wp, 5);
        wp.mouse(MouseKind::Down, c, r);
        let (c2, r2) = at(&wp, 12);
        wp.mouse(MouseKind::Drag, c2, r2);
        assert!(dragging() && wp.message.as_deref().unwrap_or("").starts_with("Move Block"));
        wp.mouse(MouseKind::Up, c, r);
        assert_eq!(text(&wp), "one two three");
        assert_eq!(wp.ed_ref().block_range(), Some((4, 8)));
    }

    /// Clicks in a row at one place, each with its let-go.
    fn clicks(wp: &mut Wp, n: u8, c: usize, r: usize) {
        for k in 1..=n {
            wp.mouse(crate::ui::multi_click(k), c, r);
            wp.mouse(MouseKind::Up, c, r);
            draw(wp);
        }
    }

    /// Two paragraphs, the first of two sentences.
    fn paragraphs() -> Wp {
        let mut wp = sample();
        wp.ed().block_anchor = None;
        wp.ed().cursor = 13;
        for c in ". Four five.".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        for c in "Six seven.".chars() {
            wp.input(Input::Char(c));
        }
        draw(&wp);
        wp
    }

    #[test]
    fn two_three_and_four_clicks_block_a_word_a_sentence_and_a_paragraph() {
        // "one two three. Four five.[HRt]Six seven."
        let mut wp = paragraphs();
        let (c, r) = at(&wp, 18);
        clicks(&mut wp, 1, c, r);
        assert!(wp.ed_ref().block_anchor.is_none() && wp.ed_ref().cursor == 18);
        let mut wp = paragraphs();
        clicks(&mut wp, 2, c, r);
        assert_eq!(wp.ed_ref().block_range(), Some((15, 19)));
        let mut wp = paragraphs();
        clicks(&mut wp, 3, c, r);
        assert_eq!(wp.ed_ref().block_range(), Some((15, 25)));
        let mut wp = paragraphs();
        clicks(&mut wp, 4, c, r);
        assert_eq!(wp.ed_ref().block_range(), Some((0, 26)));
        // an ordinary Block: Del deletes the paragraph
        wp.input(Input::Func(Func::Del));
        if wp.has_screens() {
            wp.input(Input::Char('y'));
        }
        assert_eq!(text(&wp), "Six seven.");
        // the first sentence: up to the space after its period
        let mut wp = paragraphs();
        let (c, r) = at(&wp, 5);
        clicks(&mut wp, 3, c, r);
        assert_eq!(wp.ed_ref().block_range(), Some((0, 15)));
    }

    #[test]
    fn clicks_in_the_margin_left_of_the_text_count_for_the_start_of_the_line() {
        let mut wp = paragraphs();
        let row = wp.doc_top() + 1;
        let (c0, _) = at(&wp, 0);
        // (whatever lies left of the text on the screen)
        for col in 0..=c0 {
            assert_eq!(wp.doc_index_at(col, row), Some(26), "column {col}");
        }
        clicks(&mut wp, 2, 0, row);
        assert_eq!(wp.ed_ref().block_range(), Some((26, 29)));
        let mut wp = paragraphs();
        clicks(&mut wp, 3, 0, row);
        assert_eq!(wp.ed_ref().block_range(), Some((26, 36)));
        let mut wp = paragraphs();
        clicks(&mut wp, 4, 0, row);
        assert_eq!(wp.ed_ref().block_range(), Some((26, 36)));
    }

    #[test]
    fn three_clicks_on_a_menu_are_one_more_click() {
        assert_eq!(MouseKind::Triple.simple(), MouseKind::Down);
        assert_eq!(MouseKind::Quad.simple(), MouseKind::Down);
        assert_eq!(MouseKind::Double.simple(), MouseKind::Double);
        assert_eq!(crate::ui::multi_click(5), MouseKind::Quad);
    }
}
