//! Home, Shift-F3: the list of documents (Doc 1 … Doc 9).
//!
//! 5.1 for DOS had two documents and Shift-F3 switched between them; that
//! still works (Switch goes to the document used before).  As in 5.1 for
//! Unix there are nine: Home, 1-9 goes to one directly, and this list shows
//! them all.
//!
//! In the 6.2 interface F3 (and Home, Shift-F3, Window, Switch to) opens
//! the box Switch to Document of 6.2 instead: lines 1. to 9. with the path
//! of each document that is open ("(Untitled)" for one without a name),
//! nothing behind the number of one that is not, and the button Cancel.

use crate::grid::*;
use crate::keys::{Func, Input};
use crate::ui::{Outcome, Screen, Wp};

pub struct DocList {
    sel: usize,
}

pub fn open(wp: &mut Wp) {
    if crate::dlg::on() {
        wp.push(Box::new(SwitchBox { focus: crate::dlg::Focus::new(CANCEL) }));
        return;
    }
    wp.push(Box::new(DocList { sel: wp.cur }));
}

/// The box Switch to Document (6.2 interface).  The focus goes round the
/// nine lines and Cancel (where it starts, as in 6.2); a line with the
/// focus has only the cursor, as 6.2 shows it.  A digit, Enter on a line
/// or a click on it goes to that document; one that is not open is
/// opened there, empty (6.2 does the same).
struct SwitchBox {
    focus: crate::dlg::Focus,
}

/// The place of Cancel among the places of the focus (after the nine lines).
const CANCEL: usize = 9;

/// What the line of document `k` shows: its path; "(Untitled)" when it
/// is open without a name; nothing when it is not open.
fn line62(wp: &Wp, k: usize) -> String {
    match &wp.docs[k].path {
        Some(p) => p.display().to_string(),
        None if k == wp.cur || wp.doc_in_use(k) => "(Untitled)".into(),
        None => String::new(),
    }
}

impl Screen for SwitchBox {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Prompt
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.focus.key(i, CANCEL + 1) {
            return Outcome::Keep;
        }
        match i {
            Input::Char(c @ '1'..='9') => {
                let _ = wp.switch_to(*c as usize - '1' as usize);
                Outcome::Close
            }
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus.at < CANCEL => {
                let _ = wp.switch_to(self.focus.at);
                Outcome::Close
            }
            Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc | Func::Switch) | Input::Char(' ') => Outcome::Close,
            Input::Func(Func::Other(crate::keys::K62_SWITCH_TO)) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg;
        // (as wide as 6.2 has it; wider for a long path, as far as the screen allows)
        let long = (0..9).map(|k| line62(wp, k).chars().count()).max().unwrap_or(0);
        let (w, h) = ((long + 7).max(48).min(g.cols.saturating_sub(2)), 15.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Switch to Document");
        let room = w.saturating_sub(7);
        let mut cursor = None;
        for k in 0..9 {
            let row = y + 3 + k;
            if row + 3 >= y + h {
                break;
            }
            let c = g.text(x + 2, row, &format!("{}.", k + 1), dlg::MN);
            let t = line62(wp, k);
            // (of a long path the end is shown: the file name counts)
            let n = t.chars().count();
            let t: String = if n > room { std::iter::once('…').chain(t.chars().skip(n + 1 - room)).collect() } else { t };
            g.text(c + 1, row, &t, dlg::BOX);
            wp.hit(row, x + 1, x + w - 1, crate::ui::HitAction::Input(Input::Char(char::from(b'1' + k as u8))));
            if self.focus.is(k) {
                cursor = Some((c + 1, row));
            }
        }
        let by = y + h - 2;
        let bx = x + w - 11;
        dlg::button(wp, g, bx, by, "Cancel", self.focus.is(CANCEL), Input::Func(Func::Cancel));
        g.cursor = Some(cursor.unwrap_or((bx + 1, by)));
    }
}

fn describe(wp: &Wp, k: usize) -> String {
    let e = &wp.docs[k];
    match (&e.path, e.is_empty()) {
        (Some(p), _) => p.display().to_string(),
        (None, true) => "(empty)".into(),
        (None, false) => {
            // a document without a name: its first words
            let text = e.doc.plain_text(0, e.doc.len().min(400));
            let words: Vec<&str> = text.split_whitespace().take(8).collect();
            format!("(no name)  {}", words.join(" "))
        }
    }
}

impl Screen for DocList {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        true
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(wp.docs.len() - 1);
        if double {
            let _ = wp.switch_to(self.sel);
            return Outcome::Close;
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = wp.docs.len();
        match i {
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n - 1),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Enter) => {
                let _ = wp.switch_to(self.sel);
                return Outcome::Close;
            }
            Input::Char(c @ '1'..='9') => {
                let _ = wp.switch_to(*c as usize - '1' as usize);
                return Outcome::Close;
            }
            Input::Func(Func::Exit) | Input::Func(Func::Cancel) | Input::Func(Func::Switch) | Input::Char('0') | Input::Char(' ') => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, "Documents", wp.strong());
        g.text(1, 2, "Doc   Name", wp.theme.bold);
        for k in 0..wp.docs.len() {
            let e = &wp.docs[k];
            let mark = if k == wp.cur { '>' } else { ' ' };
            let changed = if e.modified && !e.is_empty() { "  (not saved)" } else { "" };
            let mut line = format!("{mark}{}    {}{changed}", k + 1, describe(wp, k));
            let max = g.cols.saturating_sub(2);
            if line.chars().count() > max {
                line = line.chars().take(max).collect();
            }
            let row = 3 + k;
            g.text(1, row, &line, if k == self.sel { wp.theme.block } else { st });
            wp.hit(row, 0, g.cols, crate::ui::HitAction::Select(k));
        }
        let row = g.rows - 1;
        let c = g.text(0, row, "Type the number of a document, or move the cursor and press Enter: ", wp.strong());
        let c = g.text(c, row, &(wp.cur + 1).to_string(), wp.strong());
        g.cursor = Some((c - 1, row));
    }
}

#[cfg(test)]
mod tests {
    use crate::keys::{Func, Input};
    use crate::ui::Wp;

    fn typed(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    #[test]
    fn nine_documents() {
        let mut wp = Wp::new(80, 25);
        assert_eq!(wp.docs.len(), 9);
        typed(&mut wp, "one");
        // Shift-F3 still toggles between Doc 1 and Doc 2
        wp.input(Input::Func(Func::Switch));
        assert_eq!(wp.cur, 1);
        typed(&mut wp, "two");
        wp.input(Input::Func(Func::Switch));
        assert_eq!(wp.cur, 0);
        // Home, 5 goes to Doc 5; Switch then goes back to where we were
        wp.input(Input::Func(Func::Home));
        typed(&mut wp, "5");
        assert_eq!(wp.cur, 4);
        typed(&mut wp, "five");
        assert_eq!(wp.docs[4].doc.plain_text(0, 99), "five");
        assert_eq!(wp.docs[0].doc.plain_text(0, 99), "one");
        wp.input(Input::Func(Func::Switch));
        assert_eq!(wp.cur, 0);
        // a digit without Home is just typed
        typed(&mut wp, "7");
        assert_eq!(wp.docs[0].doc.plain_text(0, 99), "one7");
        // the list: Home, Shift-F3, then a number
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Switch));
        assert!(wp.has_screens());
        typed(&mut wp, "2");
        assert!(!wp.has_screens());
        assert_eq!(wp.cur, 1);
    }

    #[test]
    fn exit_moves_on_to_a_document_in_use() {
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "one");
        wp.input(Input::Func(Func::Home));
        typed(&mut wp, "3");
        typed(&mut wp, "three");
        // F7, don't save, "Exit doc 3?" Yes → back in Doc 1, not out
        wp.input(Input::Func(Func::Exit));
        typed(&mut wp, "ny");
        assert!(!wp.quit);
        assert_eq!(wp.cur, 0);
        assert!(wp.docs[2].is_empty());
        // the last document in use: now the program ends
        wp.input(Input::Func(Func::Exit));
        typed(&mut wp, "ny");
        assert!(wp.quit);
    }

    #[test]
    fn a_dropped_file_opens_in_a_free_document() {
        let dir = std::env::temp_dir().join(format!("bsw51-drop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("dropped.txt");
        std::fs::write(&p, "dropped text").unwrap();
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "busy");
        wp.open_dropped(&p);
        assert_eq!(wp.cur, 1, "Doc 1 is in use: the file goes to Doc 2");
        assert_eq!(wp.docs[1].doc.plain_text(0, 99), "dropped text");
        assert_eq!(wp.docs[0].doc.plain_text(0, 99), "busy");
        // into the current document when that is empty
        let mut wp = Wp::new(80, 25);
        wp.open_dropped(&p);
        assert_eq!(wp.cur, 0);
        assert_eq!(wp.docs[0].doc.plain_text(0, 99), "dropped text");
    }

    #[test]
    fn a_dropped_startup_file_is_offered_for_the_settings_folder() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join(format!("bsw51-dropcfg-{}", std::process::id())));
        let dest = crate::settings::config_dir().join("startup.txt");
        let _ = std::fs::remove_file(&dest);
        let dir = std::env::temp_dir().join(format!("bsw51-drop2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("startup.txt");
        std::fs::write(&p, "/ss=43,80").unwrap();
        // 2: open as text, nothing copied
        let mut wp = Wp::new(80, 25);
        wp.open_dropped(&p);
        assert!(wp.docs[0].is_empty(), "asked first");
        typed(&mut wp, "2");
        assert_eq!(wp.docs[0].doc.plain_text(0, 99), "/ss=43,80");
        assert!(!dest.exists());
        // 1: copied; an existing file is only replaced after Yes
        let mut wp = Wp::new(80, 25);
        wp.open_dropped(&p);
        typed(&mut wp, "1");
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "/ss=43,80");
        assert!(wp.docs[0].is_empty());
        std::fs::write(&p, "/ss=50,100").unwrap();
        wp.open_dropped(&p);
        typed(&mut wp, "1n");
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "/ss=43,80");
        wp.open_dropped(&p);
        typed(&mut wp, "1y");
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "/ss=50,100");
        // the file in the settings folder itself opens as a document
        let mut wp = Wp::new(80, 25);
        wp.open_dropped(&dest);
        assert_eq!(wp.docs[0].doc.plain_text(0, 99), "/ss=50,100");
        let _ = std::fs::remove_file(&dest);
    }
    #[test]
    fn block_options_from_6_2() {
        use crate::doc::{Attr, Code, El};
        use crate::keys::{Func, Input};
        // as in 5.1: typing with Block on extends the block (nothing is typed), formatting turns it off
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "hello world");
        wp.ed().block_anchor = Some(6);
        typed(&mut wp, "x");
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "hello world");
        assert!(wp.ed_ref().block_anchor.is_some());
        wp.attr_block(Attr::Bold);
        assert!(wp.ed_ref().block_anchor.is_none());
        // Typing Replaces Blocked Text
        let mut wp = Wp::new(80, 25);
        wp.settings.typing_replaces_block = true;
        typed(&mut wp, "hello world");
        wp.ed().block_anchor = Some(6);
        typed(&mut wp, "you");
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "hello you");
        assert!(wp.ed_ref().block_anchor.is_none());
        // Leave Block On After Formatting: a second attribute goes on the same text, a movement ends the block
        let mut wp = Wp::new(80, 25);
        wp.settings.block_stays = true;
        typed(&mut wp, "hello world");
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 5;
        wp.attr_block(Attr::Bold);
        assert!(wp.ed_ref().block_anchor.is_some() && wp.ed_ref().block_kept);
        wp.attr_block(Attr::Underline);
        let codes: Vec<&Code> = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(c) = e { Some(c) } else { None }).collect();
        assert!(codes.contains(&&Code::AttrOn(Attr::Bold)) && codes.contains(&&Code::AttrOn(Attr::Underline)), "{codes:?}");
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "hello world");
        wp.edit_input(Input::Func(Func::Right));
        assert!(wp.ed_ref().block_anchor.is_none());
    }

    #[test]
    fn double_click_on_a_code_opens_its_dialog() {
        use crate::doc::{Code, El, NoteKind};
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "ab");
        let note = Code::Note { kind: NoteKind::Foot, els: "old".chars().map(El::Ch).collect() };
        wp.ed().doc.els.insert(1, El::Code(note));
        wp.ed().doc.els.insert(0, El::Code(Code::CenterPage));
        // a format code: its menu opens, the cursor right behind the code
        wp.edit_code_at(0);
        assert!(wp.has_screens());
        assert_eq!(wp.ed_ref().cursor, 1);
        // a footnote opens for editing; what is typed goes back into the code
        let mut wp2 = Wp::new(80, 25);
        typed(&mut wp2, "ab");
        wp2.ed().doc.els.insert(1, El::Code(Code::Note { kind: NoteKind::Foot, els: "old".chars().map(El::Ch).collect() }));
        wp2.edit_code_at(1);
        typed(&mut wp2, " new");
        wp2.input(crate::keys::Input::Func(crate::keys::Func::Exit));
        match &wp2.ed_ref().doc.els[1] {
            El::Code(Code::Note { els, .. }) => assert_eq!(crate::fmt_build::plain(els), "old new"),
            x => panic!("{x:?}"),
        }
        // a character is not a code
        wp2.edit_code_at(0);
    }

    #[test]
    fn the_dialog_box_interface_draws_menus_over_the_document() {
        use crate::keys::{Func, Input};
        let text_of = |wp: &Wp| {
            let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>().join("\n")
        };
        // 5.1 (the default): the Format menu takes the whole screen
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "body text");
        wp.input(Input::Func(Func::Format));
        let t = text_of(&wp);
        assert!(!t.contains("body text") && !t.contains('╔') && t.contains("1 - Line"), "{t}");
        // 6.2 look: a box over the document, the same numbers, the menu bar on top
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        crate::dlg::set(true);
        typed(&mut wp, "body text");
        wp.input(Input::Func(Func::Format));
        let t = text_of(&wp);
        assert!(t.contains("body text") && t.contains('╔') && t.contains("1. Line") && t.contains("Close") && t.starts_with(" File"), "{t}");
        // the keys are the same: 1 opens Format: Line as a box
        typed(&mut wp, "1");
        let t = text_of(&wp);
        assert!(t.contains("Line Format") && t.contains("3. Line Spacing") && t.contains("8. Line Height"), "{t}");
        // a yes/no question and a one-line menu are boxes too
        wp.input(Input::Func(Func::Exit));
        wp.input(Input::Func(Func::Exit));
        wp.input(Input::Func(Func::Exit));
        let t = text_of(&wp);
        assert!(t.contains("Save (Untitled)?") && t.contains(" Yes ") && t.contains(" No "), "{t}");
        crate::dlg::set(false);
    }

    /// Exit's "Save document?" says whether the text changed: 5.1
    /// "(Text was not modified)" at the right end of the line when it did
    /// not, 6.2 "Document has been modified." in the box when it did.
    #[test]
    fn save_document_says_whether_the_text_changed() {
        use crate::keys::{Func, Input};
        let text_of = |wp: &Wp| {
            let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
        };
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let q = if boxes { "Save (Untitled)?" } else { "Save document?" };
            let mut wp = Wp::new(80, 25);
            wp.input(Input::Func(Func::Exit));
            let t = text_of(&wp);
            assert!(t.contains(q), "{t}");
            assert_eq!(t.contains("(Text was not modified)"), !boxes, "{t}");
            assert!(!t.contains("Document has been modified."), "{t}");
            if !boxes {
                let last = t.lines().nth(24).unwrap();
                assert!(last.starts_with("Save document? No (Yes)") && last.ends_with("(Text was not modified)"), "{last}");
            }
            wp.input(Input::Func(Func::Cancel));
            typed(&mut wp, "changed");
            wp.input(Input::Func(Func::Exit));
            let t = text_of(&wp);
            assert!(t.contains(q) && !t.contains("(Text was not modified)"), "{t}");
            assert_eq!(t.contains("Document has been modified."), boxes, "{t}");
        }
        crate::dlg::set(false);
    }

    #[test]
    fn the_font_dialog_box_applies_what_is_marked() {
        use crate::keys::{Func, Input};
        let codes = |wp: &Wp| crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        crate::dlg::set(true);
        typed(&mut wp, "plain ");
        wp.input(Input::Func(Func::Font));
        // (6.2: the number of a group, then the letter of its item)
        typed(&mut wp, "3b3i4l");
        wp.input(Input::Func(Func::Enter));
        typed(&mut wp, "fancy");
        let c = codes(&wp);
        assert!(c.contains("[BOLD]") && c.contains("[ITALC]") && c.contains("[LARGE]fancy"), "{c}");
        // inside the bold text the box shows Bold marked; unmarking it and OK ends bold
        wp.input(Input::Func(Func::Font));
        typed(&mut wp, "3b");
        wp.input(Input::Func(Func::Enter));
        typed(&mut wp, "x");
        let c = codes(&wp);
        assert!(c.contains("[bold]") && !c.contains("x[bold]"), "{c}");
        // Cancel changes nothing
        let before = codes(&wp);
        wp.input(Input::Func(Func::Font));
        typed(&mut wp, "3u");
        wp.input(Input::Func(Func::Cancel));
        assert_eq!(codes(&wp), before);
        // with Block on, every marked attribute goes around the block
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        typed(&mut wp, "hello world");
        wp.ed().block_anchor = Some(0);
        wp.input(Input::Func(Func::Font));
        typed(&mut wp, "3u3s");
        wp.input(Input::Func(Func::Enter));
        let c = codes(&wp);
        assert!(c.contains("[UND]") && c.contains("[STKOUT]") && c.contains("hello world[") && wp.ed_ref().block_anchor.is_none(), "{c}");
        crate::dlg::set(false);
    }

    #[test]
    fn shift_arrows_block_and_quickmark_comes_back() {
        use crate::keys::{Func, Input, SEL_KEYS};
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "hello world");
        // Shift-Left three times blocks "rld"; a plain Left ends the block
        for _ in 0..3 {
            wp.input(Input::Func(Func::Other(SEL_KEYS)));
        }
        assert_eq!(wp.ed_ref().block_range(), Some((8, 11)));
        // Shift-Right takes one back
        wp.input(Input::Func(Func::Other(SEL_KEYS + 1)));
        assert_eq!(wp.ed_ref().block_range(), Some((9, 11)));
        wp.input(Input::Func(Func::Left));
        assert!(wp.ed_ref().block_anchor.is_none());
        // back to where it started: no block is left on
        wp.input(Input::Func(Func::Other(SEL_KEYS)));
        wp.input(Input::Func(Func::Other(SEL_KEYS + 1)));
        assert!(wp.ed_ref().block_anchor.is_none());
        // QuickMark: Ctrl-Q here, move away, Ctrl-F comes back; a second Ctrl-Q moves the mark
        let at = wp.ed_ref().cursor;
        wp.input(Input::Func(Func::CtrlLetter('Q')));
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Up));
        assert_eq!(wp.ed_ref().cursor, 0);
        wp.input(Input::Func(Func::CtrlLetter('F')));
        assert_eq!(wp.ed_ref().cursor, at + 1);
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::CtrlLetter('Q')));
        let marks = wp.ed_ref().doc.els.iter().filter(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::Bookmark(n)) if n == crate::links::QUICKMARK)).count();
        assert_eq!(marks, 1);
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "hello world");
    }

    #[test]
    fn ruler_and_scroll_bar_take_their_places() {
        let text_of = |wp: &Wp| {
            let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>()
        };
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "text");
        let plain = text_of(&wp);
        assert!(plain[0].contains("text") && !plain.iter().any(|l| l.contains('▲')));
        wp.settings.ruler = true;
        wp.settings.scroll_bar = true;
        let t = text_of(&wp);
        // the ruler in the first row, the document one row lower, the bar in the last column
        assert!(t[0].contains('▲') && t[0].contains('{') && t[1].contains("text"), "{t:?}");
        assert!(t[1].ends_with('▲') && t.iter().any(|l| l.ends_with('█')) && t[23].ends_with('▼'), "{t:?}");
        assert_eq!(wp.doc_rows(), 23);
    }

    #[test]
    fn tile_and_cascade_show_the_open_documents() {
        let text_of = |wp: &Wp| {
            let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>()
        };
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "first document");
        assert!(wp.switch_to(2));
        typed(&mut wp, "third document");
        // one document in use besides the current one: two frames, twelve rows each
        wp.tile_mode = 1;
        let t = text_of(&wp);
        assert!(t[0].contains("1-(Untitled)") && t[1].contains("first document"), "{t:?}");
        assert!(t[12].contains("3-(Untitled)") && t[13].contains("third document"), "{t:?}");
        assert_eq!(wp.doc_rows(), 10);
        // a click in the other window goes to that document
        wp.mouse(crate::ui::MouseKind::Down, 9, 1);
        assert_eq!(wp.cur, 0);
        // Cascade: the frames a step apart, the current one on top
        wp.tile_mode = 2;
        let t = text_of(&wp);
        assert!(t[0].contains("3-(Untitled)") && t[1].contains("1-(Untitled)") && t[2].contains("first document"), "{t:?}");
        assert_eq!(wp.doc_rows(), 21);
        // one document alone is tiled as one frame
        let mut wp = Wp::new(80, 25);
        wp.tile_mode = 1;
        assert!(wp.tiles().is_some());
        assert_eq!(wp.doc_rows(), 22);
        wp.tile_mode = 0;
        assert_eq!(wp.doc_rows(), 24);
    }

    #[test]
    fn the_extras_of_6_can_be_hidden_in_the_5_1_menus() {
        use crate::keys::{Func, Input};
        let text_of = |wp: &Wp| {
            let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>().join("\n")
        };
        let screen = |hide: bool, keys: &[Input]| {
            let mut wp = Wp::new(80, 25);
            // (the 5.1 interface, whatever another test left in the shared settings file)
            crate::dlg::set(false);
            crate::dlg::set_extras(!hide);
            for k in keys {
                wp.input(k.clone());
            }
            let t = text_of(&wp);
            crate::dlg::set_extras(true);
            t
        };
        let page = [Input::Func(Func::Format), Input::Char('2')];
        // shown (the standard): the letters below the eight 5.1 choices
        let t = screen(false, &page);
        assert!(t.contains("8 - Suppress") && t.contains("W - Watermarks") && t.contains("E - Envelope"), "{t}");
        // hidden: the menu of 5.1
        let t = screen(true, &page);
        assert!(t.contains("8 - Suppress") && !t.contains("Watermarks") && !t.contains("Envelope") && !t.contains("Delay"), "{t}");
        let t = screen(true, &[Input::Func(Func::Format)]);
        assert!(!t.contains("Make It Fit") && !t.contains("QuickFormat"), "{t}");
        // one-line menus end with their last 5.1 choice, and the hidden number does nothing
        let t = screen(false, &[Input::Func(Func::Font)]);
        assert!(t.contains("5 Print Color; 6 Other"), "{t}");
        let t = screen(true, &[Input::Func(Func::Font)]);
        assert!(t.contains("5 Print Color: 0") && !t.contains("Other"), "{t}");
        let t = screen(true, &[Input::Func(Func::MarkText)]);
        assert!(t.contains("7 Track Changes") && !t.contains("Bookmark"), "{t}");
        let t = screen(true, &[Input::Func(Func::Graphics)]);
        assert!(t.contains("6 Equation") && !t.contains("Borders"), "{t}");
        let t = screen(true, &[Input::Func(Func::Screen)]);
        assert!(t.contains("3 Rewrite") && !t.contains("Page Mode"), "{t}");
        // Alt-F7, Math ends with 4 Calculate
        let math = [Input::Func(Func::ColumnsTable), Input::Char('3')];
        assert!(screen(false, &math).contains("5 Floating Cell: 0"));
        let t = screen(true, &math);
        assert!(t.contains("4 Calculate: 0") && !t.contains("Floating"), "{t}");
        // Table Edit, Options: the four choices of 5.1
        let c = Input::Char;
        let f = |f: Func| Input::Func(f);
        let options = [f(Func::ColumnsTable), c('2'), c('1'), f(Func::Enter), f(Func::Enter), c('6')];
        assert!(screen(false, &options).contains("5 - Number Type of the Table"));
        let t = screen(true, &options);
        assert!(t.contains("4 - Gray Shading") && !t.contains("Number Type") && !t.contains("Formula Recognition"), "{t}");
        // the menu bar: what 5.1 had (Help keeps How Do I and Coaches)
        let bar = |hide: bool, menu: char, sub: &str| {
            let mut keys = vec![f(Func::MenuBar), c(menu)];
            keys.extend(sub.chars().map(Input::Char));
            screen(hide, &keys)
        };
        for (menu, sub, extras, stays) in [
            ('f', "", &["New", "Open as Copy", "Template", "Exit All Docs"][..], "Retrieve"),
            ('e', "", &["Tile Windows", "Cascade Windows", "Window Frame"][..], "Switch Document"),
            ('l', "m", &["Floating Cell"][..], "Calculate"),
            ('t', "", &["Grammar"][..], "Thesaurus"),
            ('t', "o", &["Edit Outline", "Show Levels", "Hide/Show Body Text", "Outline Bar"][..], "Delete Family"),
            ('o', "", &["Hidden Text", "Drop Cap"][..], "Print Color"),
            ('g', "", &["Borders"][..], "Equation"),
        ] {
            let (with, without) = (bar(false, menu, sub), bar(true, menu, sub));
            assert!(with.contains(stays) && without.contains(stays), "{menu}{sub}: {without}");
            for x in extras {
                assert!(with.contains(x), "{menu}{sub}: no {x} in\n{with}");
                assert!(!without.contains(x), "{menu}{sub}: {x} in\n{without}");
            }
        }
        let t = bar(true, 'h', "");
        assert!(t.contains("How Do I") && t.contains("Coaches"), "{t}");
        // a hidden choice does not act either: G in the Speller, K and Q in List Files, O at Print
        for (hide, opens) in [(false, true), (true, false)] {
            crate::dlg::set_extras(!hide);
            let mut wp = Wp::new(80, 25);
            wp.input(f(Func::Spell));
            let before = text_of(&wp);
            assert_eq!(before.contains("G Grammar"), opens);
            wp.input(c('g'));
            // (hidden: G is no choice, and as in 5.1 such a key leaves the line)
            assert_eq!(wp.has_screens(), opens, "G in the Speller: {}", text_of(&wp));
            let dir = std::env::temp_dir().join(format!("bsw51-extras-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("a.txt"), "a").unwrap();
            for key in [c('k'), c('q'), f(Func::Indent), f(Func::Bold)] {
                let mut wp = Wp::new(80, 25);
                wp.push(Box::new(crate::filelist::FileList::open(dir.clone(), "*.*".into())));
                // (without the line of the free space: other tests write files meanwhile)
                let list = |wp: &Wp| text_of(wp).lines().filter(|l| !l.contains("Free:")).collect::<Vec<_>>().join("\n");
                let before = list(&wp);
                wp.input(key.clone());
                assert_eq!(list(&wp) != before, opens, "{key:?} in List Files: {}", text_of(&wp));
            }
            let _ = std::fs::remove_dir_all(&dir);
            let mut wp = Wp::new(80, 25);
            wp.input(f(Func::Print));
            assert_eq!(text_of(&wp).contains("Booklet"), opens);
            wp.input(c('o'));
            assert_eq!(wp.message.is_some(), opens, "O at Print: {:?}", wp.message);
            crate::dlg::set_extras(true);
        }
        // the 6.x interface always has them
        let mut wp = Wp::new(80, 25);
        crate::dlg::set_extras(false);
        crate::dlg::set(true);
        wp.input(Input::Func(Func::Format));
        let t = text_of(&wp);
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        assert!(t.contains("Make It Fit"), "{t}");
    }

}
