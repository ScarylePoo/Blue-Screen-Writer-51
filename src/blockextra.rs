//! Two things 6.2 does with a Block that 5.1 does not: Convert Case has
//! Initial Caps (Shift-F3 with Block on, 3), and the Block can be appended
//! to the clipboard (Ctrl-F4 with Block on, 5).  In the 5.1 interface both
//! are extras: hidden when Setup hides the extras.

use crate::doc::El;
use crate::editor::Editor;
use crate::screens::MenuLine;
use crate::ui::{Screen, Wp};

/// Shift-F3 with Block on: 1 Uppercase; 2 Lowercase (and 3 Initial Caps).
pub fn case_menu() -> Box<dyn Screen> {
    let items: &[&str] = if crate::dlg::extras() { &["~Uppercase", "~Lowercase", "~Initial Caps"] } else { &["~Uppercase", "~Lowercase"] };
    MenuLine::new(items, |wp, k| {
        let range = wp.ed_ref().block_range();
        if k == 2 {
            initial_caps(wp.ed());
        } else {
            wp.ed().block_case(k == 0);
        }
        wp.keep_block(range);
        None
    })
    .title62("Convert Case")
}

/// Every word of the Block: its first letter a capital, the others small.
pub fn initial_caps(e: &mut Editor) {
    let Some((s, t)) = e.block_range() else { return };
    e.snapshot();
    // (a word that began before the Block goes on in small letters)
    let mut inside = s > 0 && matches!(e.doc.els[s - 1], El::Ch(c) if c.is_alphanumeric() || c == '\'' || c == '\u{2019}');
    for i in s..t {
        let El::Ch(c) = e.doc.els[i] else { continue };
        if c.is_alphanumeric() {
            let n: String = if inside { c.to_lowercase().collect() } else { c.to_uppercase().collect() };
            if n.chars().count() == 1 {
                e.doc.els[i] = El::Ch(n.chars().next().unwrap());
            }
            inside = true;
        } else if c != '\'' && c != '\u{2019}' {
            inside = false;
        }
    }
    e.block_anchor = None;
    e.dirty();
}

/// The choices of Ctrl-F4 for a Block, a sentence, a paragraph or a page.
pub fn move_items() -> &'static [&'static str] {
    if crate::dlg::extras() { &["~Move", "~Copy", "~Delete", "~Append", "Append to C~lipboard"] } else { &["~Move", "~Copy", "~Delete", "~Append"] }
}

/// Put `els` behind what the clipboard holds: the system's and the
/// program's own (what Ctrl-F4, 4 Retrieve brings back).
pub fn append_clip(wp: &mut Wp, els: &[El]) {
    wp.ed().block_anchor = None;
    if els.is_empty() {
        return;
    }
    let mut own = wp.block_buffer.take().unwrap_or_default();
    own.extend_from_slice(els);
    wp.block_buffer = Some(own);
    let mut all = match crate::clipboard::get_els() {
        Ok(Some(old)) => old,
        _ => Vec::new(),
    };
    all.extend_from_slice(els);
    wp.flash("Block appended to the clipboard");
    crate::clipboard::export_block(wp, &all);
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

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn text(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    /// `typed` in a new document, all of it blocked.
    fn blocked(boxes: bool, typed: &str) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxes);
        crate::dlg::set_extras(true);
        let mut wp = Wp::new(80, 25);
        keys(&mut wp, typed);
        wp.ed().block_anchor = Some(0);
        wp
    }

    #[test]
    fn initial_caps_is_the_third_choice_of_convert_case() {
        let mut wp = blocked(false, "the QUICK brown fox's den");
        wp.input(Input::Func(F::Switch));
        assert!(screen(&wp).contains("1 Uppercase; 2 Lowercase; 3 Initial Caps: 0"), "{}", screen(&wp));
        keys(&mut wp, "3");
        assert_eq!(text(&wp).replace('\u{2019}', "'"), "The Quick Brown Fox's Den");
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_none());
        // one step back
        wp.input(Input::Func(F::CtrlLetter('Z')));
        assert_eq!(text(&wp).replace('\u{2019}', "'"), "the QUICK brown fox's den");
        // 1 and 2 are what they were
        wp.ed().block_anchor = Some(0);
        wp.input(Input::Func(F::Switch));
        keys(&mut wp, "1");
        assert_eq!(text(&wp).replace('\u{2019}', "'"), "THE QUICK BROWN FOX'S DEN");
    }

    #[test]
    fn initial_caps_is_hidden_with_the_extras_and_in_the_box_of_6_2() {
        let mut wp = blocked(false, "one two");
        crate::dlg::set_extras(false);
        wp.input(Input::Func(F::Switch));
        let s = screen(&wp);
        assert!(s.contains("1 Uppercase; 2 Lowercase: 0") && !s.contains("Initial"), "{s}");
        crate::dlg::set_extras(true);
        let mut wp = blocked(true, "one two");
        wp.input(Input::Func(F::Switch));
        let s = screen(&wp);
        assert!(s.contains("Convert Case") && s.contains("3. Initial Caps"), "{s}");
        keys(&mut wp, "i");
        assert_eq!(text(&wp), "One Two");
        crate::dlg::set(false);
    }

    #[test]
    fn a_block_is_appended_to_the_clipboard() {
        let mut wp = blocked(false, "abc def");
        // copy "abc " the 5.1 way, then append "def"
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 4;
        wp.input(Input::Func(F::Move));
        assert!(screen(&wp).contains("1 Block; 2 Tabular Column; 3 Rectangle: 0"));
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("1 Move; 2 Copy; 3 Delete; 4 Append; 5 Append to Clipboard: 0"), "{}", screen(&wp));
        keys(&mut wp, "2");
        wp.input(Input::Func(F::Cancel));
        wp.ed().block_anchor = Some(4);
        wp.ed().cursor = 7;
        wp.input(Input::Func(F::Move));
        keys(&mut wp, "15");
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_none());
        assert_eq!(wp.message.as_deref(), Some("Block appended to the clipboard"));
        assert_eq!(wp.block_buffer.as_ref().map(|b| crate::ui::els_to_prompt(b)).as_deref(), Some("abc def"));
        assert_eq!(text(&wp), "abc def", "the text stays");
        // the clipboard holds both: Shift-Ins pastes them
        wp.input(Input::Func(F::Other(crate::clipboard::CLIP_PASTE)));
        assert_eq!(text(&wp), "abc defabc def");
        // with nothing copied before, the Block alone is what it holds
        let mut wp = blocked(false, "xy");
        wp.input(Input::Func(F::Move));
        keys(&mut wp, "1l");
        assert_eq!(wp.block_buffer.as_ref().map(|b| b.len()), Some(2));
    }

    #[test]
    fn append_to_the_clipboard_is_an_extra_of_the_5_1_menu() {
        let mut wp = blocked(false, "abc");
        crate::dlg::set_extras(false);
        wp.input(Input::Func(F::Move));
        keys(&mut wp, "1");
        let s = screen(&wp);
        assert!(s.contains("1 Move; 2 Copy; 3 Delete; 4 Append: 0"), "{s}");
        crate::dlg::set_extras(true);
        // the box Move of the 6.2 interface has the actions of 6.2 (its
        // Edit, Append, To Clipboard does that there)
        let mut wp = blocked(true, "abc");
        wp.ed().block_anchor = None;
        wp.input(Input::Func(F::Move));
        keys(&mut wp, "2");
        let s = screen(&wp);
        assert!(s.contains("5. Delete and Append...") && !s.contains("Append to Clipboard"), "{s}");
        crate::dlg::set(false);
    }
}
