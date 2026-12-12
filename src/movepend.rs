//! Ctrl-F4 Move or Copy: "Move cursor; press Enter to retrieve."
//!
//! As in 5.1 the waiting is not a screen of its own: every key keeps its
//! function (cursor keys, Switch, Exit, Format, Footnote, List Files …)
//! and the prompt stays on the status line until Enter retrieves the text
//! wherever the cursor then is (another document, a header or note, the
//! Initial Codes) or Cancel ends the waiting (the text stays in the move
//! buffer for Ctrl-F4, 4 Retrieve).  One such state for the whole program.

use crate::colmove::Shape;
use crate::keys::{Func, Input};
use crate::ui::{ScreenKind, Wp};

pub const PROMPT: &str = "Move cursor; press Enter to retrieve.";

/// What Enter will retrieve.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Block,
    /// A tabular column or a rectangle.
    Shape(Shape),
}

/// Move or Copy has put text in the buffer: wait for Enter.
pub fn start(wp: &mut Wp, w: What) {
    wp.move_pending = Some(w);
}

/// Is text being edited in front (the document, or a header, note,
/// Initial Codes … on their editing screen) — not a menu or a prompt?
pub fn on_text(wp: &Wp) -> bool {
    wp.screens.last().is_none_or(|s| s.kind() == ScreenKind::SubEdit)
}

/// Before a key goes anywhere: on an editing screen Enter retrieves and
/// Cancel ends the waiting.  true = the key was taken.
pub fn key(wp: &mut Wp, i: &Input) -> bool {
    let Some(w) = wp.move_pending else { return false };
    if !on_text(wp) {
        return false;
    }
    match i {
        Input::Func(Func::Enter) => {
            wp.move_pending = None;
            wp.message = None;
            match w {
                What::Block => {
                    if let Some(c) = crate::carry::block_for(wp) {
                        wp.ed().insert_els(&c);
                    }
                    wp.after_edit();
                }
                What::Shape(s) => crate::colmove::retrieve(wp, s),
            }
            true
        }
        Input::Func(Func::Cancel) => {
            wp.move_pending = None;
            wp.message = None;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Code, El};
    use crate::grid::Grid;

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }
    fn f(wp: &mut Wp, x: Func) {
        wp.input(Input::Func(x));
    }
    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }
    fn text(wp: &Wp, k: usize) -> String {
        let d = &wp.docs[k].doc;
        d.plain_text(0, d.len())
    }
    /// "abc def" in Doc 1 with "abc " blocked, then Ctrl-F4, 1 Block, Move (1) or Copy (2).
    fn moved(copy: bool) -> Wp {
        let mut wp = Wp::new(80, 25);
        keys(&mut wp, "abc def");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Left);
        f(&mut wp, Func::Block);
        for _ in 0..4 {
            f(&mut wp, Func::Right);
        }
        f(&mut wp, Func::Move);
        // (the box Move Block of the 6.2 interface: 1 Cut and Paste, 2 Copy and Paste)
        let k = match (crate::dlg::on(), copy) {
            (true, c) => if c { "2" } else { "1" },
            (false, c) => if c { "12" } else { "11" },
        };
        keys(&mut wp, k);
        wp
    }

    /// Switch to Doc 2 while the prompt is up; Enter retrieves there.
    #[test]
    fn moves_into_the_other_document() {
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut wp = moved(false);
            assert!(!wp.has_screens() && screen(&wp).contains(PROMPT), "{boxes}: {}", screen(&wp));
            assert_eq!(text(&wp, 0), "def");
            f(&mut wp, Func::Switch);
            assert_eq!(wp.cur, 1);
            assert!(screen(&wp).contains(PROMPT));
            keys(&mut wp, "xyz");
            assert!(screen(&wp).contains(PROMPT));
            f(&mut wp, Func::Enter);
            assert_eq!(text(&wp, 1), "xyzabc ");
            assert!(!screen(&wp).contains(PROMPT));
            // Enter again is an ordinary Enter
            f(&mut wp, Func::Enter);
            assert_eq!(wp.docs[1].doc.els.last(), Some(&El::Code(Code::HRt)));
        }
        crate::dlg::set(false);
    }

    /// Cancel ends the waiting; the block is still there for Retrieve.
    #[test]
    fn cancel_ends_it_and_retrieve_still_works() {
        let mut wp = moved(true);
        f(&mut wp, Func::End);
        f(&mut wp, Func::Cancel);
        assert!(wp.move_pending.is_none() && !screen(&wp).contains(PROMPT));
        // (Cancel did not open Undelete either)
        assert!(!wp.has_screens());
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp, 0), "abc def\n");
        f(&mut wp, Func::Move);
        keys(&mut wp, "41");
        assert_eq!(text(&wp, 0), "abc def\nabc ");
    }

    /// From the text into a footnote and the Initial Codes and back; the
    /// prompt is on the status line of the note screen, menus answer Enter
    /// themselves.
    #[test]
    fn moves_into_and_out_of_sub_editors() {
        let mut wp = moved(true);
        // Ctrl-F7, 1 Footnote, 1 Create
        f(&mut wp, Func::Footnote);
        assert!(screen(&wp).contains("Footnote"));
        keys(&mut wp, "11");
        let s = screen(&wp);
        assert!(s.contains(PROMPT) && !s.contains("Footnote: Press Exit"), "{s}");
        f(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.contains("Footnote: Press Exit") && s.contains("abc"), "{s}");
        f(&mut wp, Func::Exit);
        let note = wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(els.clone()) } else { None }).unwrap();
        assert!(note.contains(&El::Ch('a')) && note.contains(&El::Ch(' ')), "{note:?}");
        // the other way: copy in a header, retrieve in the text
        f(&mut wp, Func::Format);
        keys(&mut wp, "2312header");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Left);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::End);
        f(&mut wp, Func::Move);
        keys(&mut wp, "12");
        assert!(screen(&wp).contains(PROMPT));
        for _ in 0..5 {
            if wp.has_screens() {
                f(&mut wp, Func::Exit);
            }
        }
        assert!(!wp.has_screens() && screen(&wp).contains(PROMPT), "{}", screen(&wp));
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        assert!(text(&wp, 0).ends_with("header"), "{}", text(&wp, 0));
    }

    /// Into the Initial Codes (Shift-F8, 3 Document, 2): a code moved there.
    #[test]
    fn moves_a_code_into_initial_codes() {
        let mut wp = Wp::new(80, 25);
        f(&mut wp, Func::Center);
        keys(&mut wp, "x");
        // (Home three times: in front of the codes)
        for _ in 0..3 {
            f(&mut wp, Func::Home);
        }
        f(&mut wp, Func::Left);
        assert_eq!(wp.ed_ref().cursor, 0);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Move);
        keys(&mut wp, "12");
        f(&mut wp, Func::Format);
        keys(&mut wp, "32");
        assert!(screen(&wp).contains(PROMPT), "{}", screen(&wp));
        assert_eq!(wp.block_buffer, Some(vec![El::Code(Code::Center), El::Ch('x')]));
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        assert_eq!(wp.ed_ref().doc.initial_codes, vec![El::Code(Code::Center)]);
        assert_eq!(text(&wp, 0), "x");
    }

    /// A tabular column waits the same way: into the other document.
    #[test]
    fn column_moves_into_the_other_document() {
        let mut wp = Wp::new(80, 25);
        keys(&mut wp, "a");
        f(&mut wp, Func::Tab);
        keys(&mut wp, "b");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "c");
        f(&mut wp, Func::Tab);
        keys(&mut wp, "d");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Move);
        keys(&mut wp, "21");
        assert_eq!(wp.move_pending, Some(What::Shape(Shape::Column)), "{}", screen(&wp));
        f(&mut wp, Func::Switch);
        assert!(screen(&wp).contains(PROMPT));
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp, 1), "b\nd");
    }
}
