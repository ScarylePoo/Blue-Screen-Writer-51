//! Round 2.0.7 (6.2 interface): the box Switch to Document (F3), "=" at
//! Specify File Manager List and H in the File Manager (the box Change
//! Default Directory), the Edit menu with Cut and Paste and Copy and Paste
//! (Ctrl-Del, Ctrl-Ins), and the focus in the boxes that had none yet.

use crate::dlg::{self, SEL};
use crate::grid::{Grid, Rgb};
use crate::keys::{Func as F, Input, K, KeyIn, Mods};
use crate::ui::{MouseKind, Wp};
use std::path::PathBuf;

fn wp62() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp
}

/// A folder with a sub-folder, the current directory of `wp`.
fn folder(wp: &mut Wp, tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51-b207-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("a.txt"), "apple").unwrap();
    wp.cwd = d.clone();
    wp.settings.default_dir = None;
    d
}

fn grid(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn screen(wp: &Wp) -> String {
    let g = grid(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

/// Where `w` begins on the screen; a `w` that ends in a blank (a button)
/// in the lowest line that has it.
fn find(wp: &Wp, w: &str) -> (usize, usize) {
    let s = screen(wp);
    let mut lines = s.lines().enumerate().filter(|(_, l)| l.contains(w));
    let found = if w.ends_with(' ') { lines.last() } else { lines.next() };
    let (r, line) = found.unwrap_or_else(|| panic!("no {w} in\n{s}"));
    (line[..line.find(w).unwrap()].chars().count(), r)
}

fn bg(wp: &Wp, w: &str) -> Rgb {
    let g = grid(wp);
    let (c, r) = find(wp, w);
    g.cells[r * g.cols + c].bg
}

fn focused(wp: &Wp, w: &str) -> bool {
    bg(wp, w) == SEL.bg
}

fn click(wp: &mut Wp, w: &str) {
    let (c, r) = find(wp, w);
    wp.mouse(MouseKind::Down, c + 1, r);
}

fn f(wp: &mut Wp, k: F, n: usize) {
    for _ in 0..n {
        wp.input(Input::Func(k));
    }
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn text(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

/// A key with Ctrl as the keyboard gives it.
fn ctrl(k: K) -> Input {
    crate::keys::default_map(KeyIn { k, m: Mods { ctrl: true, ..Default::default() } }).unwrap()
}

// ------------------------------------------------------ Switch to Document

#[test]
fn f3_opens_switch_to_document_as_in_6_2() {
    let mut wp = wp62();
    keys(&mut wp, "one");
    let named = std::env::temp_dir().join("TWO.WP6");
    wp.docs[1].path = Some(named.clone());
    wp.input(Input::Func(F::Other(crate::keys::K62_SWITCH_TO)));
    let s = screen(&wp);
    let lines: Vec<&str> = s.lines().collect();
    assert!(s.contains("═ Switch to Document ═"), "{s}");
    // the lines: an open document without a name, one with its path, the others empty
    assert!(s.contains("1. (Untitled)"), "{s}");
    assert!(s.contains(&format!("2. {}", named.display())), "the whole path, the box wide enough:\n{s}");
    for n in 3..=9 {
        let l = lines.iter().find(|l| l.contains(&format!(" {n}."))).unwrap_or_else(|| panic!("no {n}. in\n{s}"));
        assert!(l.split(&format!("{n}.")).nth(1).unwrap().trim_matches([' ', '║']).is_empty(), "{l}");
    }
    // the focus starts on Cancel, which Enter presses
    assert!(focused(&wp, " Cancel "), "{s}");
    f(&mut wp, F::Enter, 1);
    assert!(!wp.has_screens() && wp.cur == 0);
    // a digit goes to that document
    wp.input(Input::Func(F::Other(crate::keys::K62_SWITCH_TO)));
    keys(&mut wp, "2");
    assert!(!wp.has_screens() && wp.cur == 1);
    // Up from Cancel: line 9 (Cancel loses the focus, the cursor stands on the line); Enter opens it
    wp.input(Input::Func(F::Other(crate::keys::K62_SWITCH_TO)));
    f(&mut wp, F::Up, 1);
    assert!(!focused(&wp, " Cancel "));
    let g = grid(&wp);
    let (_, r9) = find(&wp, " 9.");
    assert_eq!(g.cursor.map(|c| c.1), Some(r9));
    f(&mut wp, F::Enter, 1);
    assert!(!wp.has_screens() && wp.cur == 8);
    // Tab from Cancel: line 1; Space takes it
    wp.input(Input::Func(F::Other(crate::keys::K62_SWITCH_TO)));
    f(&mut wp, F::Tab, 1);
    keys(&mut wp, " ");
    assert!(!wp.has_screens() && wp.cur == 0);
    // the mouse: a click on a line; Esc leaves
    wp.input(Input::Func(F::Other(crate::keys::K62_SWITCH_TO)));
    click(&mut wp, " 3.");
    assert!(!wp.has_screens() && wp.cur == 2);
    wp.input(Input::Func(F::Other(crate::keys::K62_SWITCH_TO)));
    f(&mut wp, F::Cancel, 1);
    assert!(!wp.has_screens() && wp.cur == 2);
    // Home, Shift-F3 opens the same box; Shift-F3 alone still switches
    f(&mut wp, F::Home, 1);
    f(&mut wp, F::Switch, 1);
    assert!(screen(&wp).contains("═ Switch to Document ═"));
    f(&mut wp, F::Cancel, 1);
    f(&mut wp, F::Switch, 1);
    assert!(!wp.has_screens() && wp.cur == 0, "{}", wp.cur);
    // Window, Switch to (the box Window: 8)
    wp.push(crate::frames::window_box());
    keys(&mut wp, "8");
    assert!(screen(&wp).contains("═ Switch to Document ═"), "{}", screen(&wp));
    // black and white: (Cancel)
    dlg::set_boxes(crate::mono::BOXES);
    assert!(screen(&wp).contains("( Cancel )"), "{}", screen(&wp));
    dlg::set_boxes(dlg::STANDARD);
    f(&mut wp, F::Cancel, 1);
    dlg::set(false);
}

#[test]
fn the_5_1_interface_keeps_its_list_of_documents() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    dlg::set(false);
    let mut wp = Wp::new(80, 25);
    f(&mut wp, F::Home, 1);
    f(&mut wp, F::Switch, 1);
    let s = screen(&wp);
    assert!(s.starts_with("Documents") && !s.contains("Switch to Document"), "{s}");
}

// ------------------------------------------------- Change Default Directory

#[test]
fn equals_at_the_file_manager_prompt_opens_change_default_directory() {
    let mut wp = wp62();
    let d = folder(&mut wp, "eq");
    f(&mut wp, F::List, 1);
    let s = screen(&wp);
    assert!(s.contains("═ Specify File Manager List ═") && !s.contains("Change Default Dir"), "no hint about = any more:\n{s}");
    keys(&mut wp, "=");
    let s = screen(&wp);
    for w in ["Specify File Manager List", "═ Change Default Directory ═", "New Directory:", "Directory Tree... F8", "QuickList... F6", " OK ", " Cancel "] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    // the box over the lower part of Specify File Manager List, the present directory in the field, selected
    let (_, row) = find(&wp, "═ Change Default Directory ═");
    assert_eq!(row, 14);
    // (the buttons where 6.2 has them)
    assert_eq!(find(&wp, "Directory Tree... F8"), (6, 18));
    assert_eq!(find(&wp, "QuickList... F6 "), (30, 18));
    assert_eq!(find(&wp, " OK ").0 + 1, 58);
    assert_eq!(find(&wp, " Cancel ").0 + 1, 66);
    let tail: String = d.display().to_string().chars().rev().take(20).collect::<Vec<_>>().into_iter().rev().collect();
    assert!(s.contains(&tail), "{s}");
    let (_, r) = find(&wp, "New Directory:");
    let line = s.lines().nth(r).unwrap();
    let c = line[..line.find(&tail).unwrap()].chars().count();
    assert_eq!(grid(&wp).cells[r * 80 + c].bg, SEL.bg, "the suggestion is selected");
    // typed text replaces it; OK: the new default directory, back in Specify File Manager List
    keys(&mut wp, "sub");
    f(&mut wp, F::Enter, 1);
    assert_eq!(wp.cwd, d.join("sub"));
    let s = screen(&wp);
    assert!(s.contains("═ Specify File Manager List ═") && !s.contains("Change Default Directory"), "{s}");
    assert!(s.contains(&format!("sub{}*.*", std::path::MAIN_SEPARATOR)), "{s}");
    // a directory that is not there: asked for (No is the suggestion), No goes back to the list box
    for no in [true, false] {
        keys(&mut wp, "=");
        f(&mut wp, F::Home, 1);
        f(&mut wp, F::DelEol, 1);
        keys(&mut wp, &d.join("made").display().to_string());
        f(&mut wp, F::Enter, 1);
        assert!(screen(&wp).contains("Create Directory"), "{}", screen(&wp));
        if no {
            f(&mut wp, F::Enter, 1);
            let s = screen(&wp);
            assert!(s.contains("═ Specify File Manager List ═") && !s.contains("Change Default Directory") && !d.join("made").exists(), "{s}");
        }
    }
    // Yes creates it; the default directory stays (real 6.2)
    keys(&mut wp, "y");
    assert!(d.join("made").is_dir());
    assert_eq!(wp.cwd, d.join("sub"));
    assert!(screen(&wp).contains("═ Specify File Manager List ═") && screen(&wp).contains("made"), "{}", screen(&wp));
    // the focus: Tab goes round Directory Tree, QuickList, OK, Cancel; Space on Cancel leaves the box only
    keys(&mut wp, "=");
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Directory Tree... F8"), "{}", screen(&wp));
    f(&mut wp, F::Right, 1);
    // (a blank at the end: the lowest line that has it, the box on top)
    assert!(focused(&wp, "QuickList... F6 ") && !focused(&wp, "Directory Tree... F8"), "{}", screen(&wp));
    f(&mut wp, F::Right, 2);
    assert!(focused(&wp, " Cancel "), "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("═ Specify File Manager List ═") && !screen(&wp).contains("Change Default Directory"));
    // the mouse: Cancel of the box
    keys(&mut wp, "=");
    click(&mut wp, " Cancel ");
    assert!(!screen(&wp).contains("Change Default Directory") && wp.has_screens());
    // F6: QuickList over it, Cancel back
    keys(&mut wp, "=");
    f(&mut wp, F::Bold, 1);
    assert!(screen(&wp).contains("QuickList"), "{}", screen(&wp));
    f(&mut wp, F::Cancel, 1);
    wp.close_menus();
    // H in the File Manager: the same box over the list
    wp.cwd = d.clone();
    f(&mut wp, F::List, 1);
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ File Manager ═"));
    keys(&mut wp, "h");
    let s = screen(&wp);
    assert!(s.contains("═ Change Default Directory ═") && s.contains("File Manager"), "{s}");
    keys(&mut wp, "sub");
    f(&mut wp, F::Enter, 1);
    assert_eq!(wp.cwd, d.join("sub"));
    // (as 6.2: Specify File Manager List with it, the File Manager under it)
    let s = screen(&wp);
    assert!(s.contains("Sort by") && s.contains("═ Specify File Manager List ═"), "{s}");
    f(&mut wp, F::Enter, 1);
    let s = screen(&wp);
    assert!(s.contains("═ File Manager ═") && !s.contains("Specify File Manager List"), "{s}");
    wp.close_menus();
    let _ = std::fs::remove_dir_all(&d);
    dlg::set(false);
}

// ------------------------------------------------------------ the Edit menu

#[test]
fn edit_menu_of_6_2_has_cut_and_paste_and_copy_and_paste() {
    let mut wp = wp62();
    keys(&mut wp, "x");
    f(&mut wp, F::MenuBar, 1);
    keys(&mut wp, "e");
    let s = screen(&wp);
    let order = ["Undo", "Undelete", "Repeat", "Cut and Paste", "Ctrl+Del", "Copy and Paste", "Ctrl+Ins", "Cut ", "Copy ", "Paste", "Append", "Block", "Select", "Convert Case", "Search...", "Replace...", "Bookmark...", "Go to..."];
    let mut at = 0;
    for w in order {
        let p = s[at..].find(w).unwrap_or_else(|| panic!("no {w} after the items before it in\n{s}"));
        at += p + w.len();
    }
    wp.close_menus();
    dlg::set(false);
}

#[test]
fn ctrl_del_and_ctrl_ins_cut_and_copy_and_paste_with_a_block() {
    let mut wp = wp62();
    keys(&mut wp, "one two three");
    // Ctrl-Del with a block: Cut and Paste, Enter where the text goes
    wp.ed().cursor = 0;
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = 4;
    wp.input(ctrl(K::Del));
    assert_eq!(text(&wp), "two three");
    assert!(screen(&wp).contains(crate::movepend::PROMPT), "{}", screen(&wp));
    wp.ed().cursor = 9;
    f(&mut wp, F::Enter, 1);
    assert_eq!(text(&wp), "two threeone ");
    // Ctrl-Ins with a block: Copy and Paste
    wp.ed().cursor = 0;
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = 4;
    wp.input(ctrl(K::Ins));
    assert_eq!(text(&wp), "two threeone ");
    assert!(screen(&wp).contains(crate::movepend::PROMPT));
    wp.ed().cursor = 0;
    f(&mut wp, F::Enter, 1);
    assert_eq!(text(&wp), "two two threeone ");
    // Ctrl-Del without a block: the word (as in 6.2)
    wp.ed().cursor = 0;
    wp.input(ctrl(K::Del));
    assert_eq!(text(&wp), "two threeone ");
    // the 5.1 interface keeps its keys
    dlg::set(false);
    assert_eq!(ctrl(K::Ins), Input::Func(F::Other(crate::clipboard::CLIP_COPY)));
    assert_eq!(ctrl(K::Del), Input::Func(F::Del));
}

#[test]
fn cut_and_copy_of_the_edit_menu_need_no_enter() {
    let mut wp = wp62();
    keys(&mut wp, "one two");
    wp.ed().cursor = 0;
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = 4;
    crate::move62::cut(&mut wp);
    assert_eq!(text(&wp), "two");
    assert!(wp.move_pending.is_none() && !screen(&wp).contains(crate::movepend::PROMPT));
    wp.ed().cursor = 3;
    crate::move62::paste(&mut wp);
    assert_eq!(text(&wp), "twoone ");
    wp.ed().cursor = 0;
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = 3;
    crate::move62::copy(&mut wp);
    assert!(wp.move_pending.is_none() && wp.ed_ref().block_anchor.is_none());
    assert_eq!(text(&wp), "twoone ");
    wp.ed().cursor = 0;
    crate::move62::paste(&mut wp);
    assert_eq!(text(&wp), "twotwoone ");
    dlg::set(false);
}

// ------------------------------------------- the focus in the other boxes

#[test]
fn directory_tree_has_the_focus() {
    let mut wp = wp62();
    let d = folder(&mut wp, "tree");
    f(&mut wp, F::List, 1);
    f(&mut wp, F::Underline, 1);
    assert!(screen(&wp).contains("═ Directory Tree ═"), "{}", screen(&wp));
    // the tree first; Tab: Select Directory, Down: Other Drive
    assert!(!focused(&wp, "Select Directory"));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Select Directory"), "{}", screen(&wp));
    f(&mut wp, F::Down, 1);
    assert!(focused(&wp, "Other Drive") && !focused(&wp, "Select Directory"));
    // on to Print Tree, then Cancel; Space presses it: Specify File Manager List again
    f(&mut wp, F::Tab, 4);
    assert!(focused(&wp, "Print Tree"), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, " Cancel "), "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("═ Specify File Manager List ═") && !screen(&wp).contains("Directory Tree ═"), "{}", screen(&wp));
    // Enter on Use as Pattern: the directory into the field
    f(&mut wp, F::Underline, 1);
    f(&mut wp, F::Tab, 4);
    assert!(focused(&wp, "Use as Pattern"), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ Specify File Manager List ═"), "{}", screen(&wp));
    wp.close_menus();
    let _ = std::fs::remove_dir_all(&d);
    dlg::set(false);
}

#[test]
fn font_setup_lists_have_the_focus() {
    let mut wp = wp62();
    // Color Printing Palette: the list, then its choices and Close
    wp.push(crate::palette::list());
    assert!(screen(&wp).contains("Color Printing Palette"), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Select"), "{}", screen(&wp));
    f(&mut wp, F::Down, 1);
    assert!(focused(&wp, "Create...") && !focused(&wp, "Select"));
    // Display Units, the last choice: Enter changes the units
    let hls = wp.settings.font.hls;
    f(&mut wp, F::Down, 6);
    assert!(focused(&wp, "Display Units"), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert_eq!(wp.settings.font.hls, !hls);
    keys(&mut wp, " ");
    assert_eq!(wp.settings.font.hls, hls);
    // Close; Shift-Tab back to the list, where Up and Down choose
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, " Close "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(!wp.has_screens());
    // Select Graphics Fonts: Home,* (Un)mark All with the focus
    wp.push(crate::fontsetup::screen());
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("Select Graphics Fonts"), "{}", screen(&wp));
    f(&mut wp, F::MarRel, 2);
    assert!(focused(&wp, "Home,* (Un)mark All"), "{}", screen(&wp));
    f(&mut wp, F::MarRel, 3);
    assert!(!focused(&wp, "(Un)mark Font"));
    f(&mut wp, F::Cancel, 1);
    wp.close_menus();
    dlg::set(false);
}

#[test]
fn open_document_has_the_focus() {
    let mut wp = wp62();
    let d = folder(&mut wp, "open");
    f(&mut wp, F::Retrieve, 1);
    assert!(focused(&wp, " OK "));
    // Tab: Method, where Down chooses the next method
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Open into New Document"), "{}", screen(&wp));
    f(&mut wp, F::Down, 1);
    assert!(screen(&wp).contains("═ Retrieve Document ═") && focused(&wp, "Retrieve into Current Document"), "{}", screen(&wp));
    // Right: Templates, File Manager, QuickList, OK, Cancel
    f(&mut wp, F::Right, 1);
    assert!(focused(&wp, "Templates...") && !focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Right, 4);
    assert!(focused(&wp, " Cancel "), "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(!wp.has_screens());
    // Shift-Tab from the field: Cancel; again: OK, Enter opens the name typed
    f(&mut wp, F::Retrieve, 1);
    keys(&mut wp, "a.txt");
    f(&mut wp, F::MarRel, 2);
    assert!(focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(!wp.has_screens() && text(&wp) == "apple", "{}", text(&wp));
    let _ = std::fs::remove_dir_all(&d);
    dlg::set(false);
}

#[test]
fn output_options_and_control_printer_have_the_focus() {
    let mut wp = wp62();
    wp.push(Box::new(crate::printx::OutputBox::new()));
    assert!(focused(&wp, " Close "), "{}", screen(&wp));
    // Down from Close: round to 1 Sort; Down: 2 Group, Space chooses it
    f(&mut wp, F::Down, 1);
    assert!(focused(&wp, "Sort"), "{}", screen(&wp));
    let collate = wp.settings.print_collate;
    f(&mut wp, F::Down, 1);
    keys(&mut wp, " ");
    assert!(!wp.settings.print_collate);
    f(&mut wp, F::Up, 1);
    f(&mut wp, F::Enter, 1);
    assert!(wp.settings.print_collate);
    crate::setup::change(&mut wp, |s| s.print_collate = collate);
    f(&mut wp, F::MarRel, 1);
    assert!(focused(&wp, " Close "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(!wp.has_screens());
    // Control Printer: the job list, Tab to the commands, round to Close
    wp.push(Box::new(crate::printx::ControlPrinter::new(&wp)));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Cancel Job"), "{}", screen(&wp));
    f(&mut wp, F::Down, 6);
    assert!(focused(&wp, "Update"), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, " Close ") && !focused(&wp, "Update"), "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(!wp.has_screens());
    dlg::set(false);
}

#[test]
fn file_manager_sort_setup_has_the_focus() {
    let mut wp = wp62();
    let d = folder(&mut wp, "sort");
    f(&mut wp, F::List, 1);
    f(&mut wp, F::Enter, 1);
    f(&mut wp, F::Setup, 1);
    assert!(screen(&wp).contains("═ File Manager Sort/Setup ═"), "{}", screen(&wp));
    assert!(focused(&wp, " OK "));
    // Tab: Cancel; Tab: Sort List by, where Down chooses the next order
    f(&mut wp, F::Tab, 2);
    let before = screen(&wp);
    f(&mut wp, F::Down, 1);
    assert_ne!(before, screen(&wp));
    // Right: Display List Mode; Right: Descending Sort, Space checks it
    f(&mut wp, F::Right, 2);
    assert!(focused(&wp, "Descending Sort"), "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("[X] Descending Sort"), "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("[ ] Descending Sort"), "{}", screen(&wp));
    // on to Save Defaults, OK, Cancel: Enter on Cancel leaves the box
    f(&mut wp, F::Right, 4);
    assert!(focused(&wp, "Save Defaults to Setup File"), "{}", screen(&wp));
    f(&mut wp, F::Right, 2);
    assert!(focused(&wp, " Cancel "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ File Manager ═") && !screen(&wp).contains("Sort/Setup ═"), "{}", screen(&wp));
    wp.close_menus();
    let _ = std::fs::remove_dir_all(&d);
    dlg::set(false);
}

#[test]
fn overstrike_attributes_have_the_focus() {
    let mut wp = wp62();
    keys(&mut wp, "x");
    f(&mut wp, F::Format, 1);
    keys(&mut wp, "65");
    keys(&mut wp, "ab");
    f(&mut wp, F::Font, 1);
    assert!(screen(&wp).contains("Overstrike Attributes") && focused(&wp, " Cancel "), "{}", screen(&wp));
    // Down from Cancel: Position; Down Down: Appearance, Enter opens it on its first choice
    f(&mut wp, F::Down, 1);
    assert!(focused(&wp, "Position"), "{}", screen(&wp));
    f(&mut wp, F::Down, 2);
    assert!(focused(&wp, "Appearance"), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(focused(&wp, "Bold"), "{}", screen(&wp));
    // Down: Underline, Space chooses it; the box closes
    f(&mut wp, F::Down, 1);
    assert!(focused(&wp, "Underline"), "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(!screen(&wp).contains("Overstrike Attributes"), "{}", screen(&wp));
    f(&mut wp, F::Cancel, 1);
    wp.close_menus();
    dlg::set(false);
}

/// From a footnote another document can be switched to (2.0.8, as in 5.1
/// and 6.2): the note stays open in its document, which is its own text
/// meanwhile; back in it the note is finished into its own document, never
/// into the other one (both interfaces).  (2.0.7 refused the switch.)
#[test]
fn switch_from_a_sub_editor_keeps_the_note_in_its_document() {
    for boxes in [false, true] {
        let mut wp = wp62();
        dlg::set(boxes);
        wp.settings.interface = if boxes { "62" } else { "51" }.into();
        let typed = |wp: &mut Wp, s: &str| s.chars().for_each(|c| wp.input(Input::Char(c)));
        typed(&mut wp, "doc one");
        wp.input(Input::Func(F::Switch));
        typed(&mut wp, "doc two");
        wp.input(Input::Func(F::Switch));
        let cur = wp.cur;
        wp.input(Input::Func(F::Footnote));
        typed(&mut wp, "11note");
        assert!(wp.switch_to(1 - cur));
        assert_eq!(wp.cur, 1 - cur, "{boxes}");
        assert!(!wp.in_sub_editor() && wp.waiting_sub_editor() == Some(cur), "{boxes}");
        typed(&mut wp, "!");
        assert!(wp.switch_to(cur));
        assert!(wp.in_sub_editor(), "{boxes}");
        assert_eq!(wp.cur, cur, "{boxes}");
        while wp.has_screens() {
            wp.input(Input::Func(F::Exit));
        }
        let text = |k: usize| wp.docs[k].doc.els.iter().filter_map(|e| if let crate::doc::El::Ch(c) = e { Some(*c) } else { None }).collect::<String>();
        assert_eq!(wp.cur, cur, "{boxes}");
        assert!(text(cur).contains("doc one") && !text(cur).contains("doc two"), "{boxes}: {}", text(cur));
        assert_eq!(text(1 - cur), "doc two!", "{boxes}");
        assert!(wp.docs[cur].doc.els.iter().any(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::Note { .. }))), "{boxes}");
        assert!(!wp.docs[1 - cur].doc.els.iter().any(|e| matches!(e, crate::doc::El::Code(_))), "{boxes}");
    }
    dlg::set(false);
}
