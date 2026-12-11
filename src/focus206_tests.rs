//! Round 2.0.6: the focus (Tab, Shift-Tab, the arrows, Enter or Space)
//! and the mouse in the boxes of the 6.2 interface that the first part of
//! the round made: Writing Tools, QuickCorrect and its list, the file
//! prompt box with Select List and File List, Specify File Manager List,
//! Look at Document, the QuickFinder boxes.

use crate::dlg::{self, SEL};
use crate::grid::{Grid, Rgb};
use crate::keys::{Func as F, Input};
use crate::ui::{MouseKind, ScreenKind, Wp};
use std::path::PathBuf;

fn wp62() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp
}

/// A folder of three files and a sub-folder, the current directory of `wp`.
fn folder(wp: &mut Wp, tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51-focus206-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("sub")).unwrap();
    for (n, t) in [("a.txt", "first apple words"), ("b.txt", "second pear words"), ("c.txt", "third plum words")] {
        std::fs::write(d.join(n), t).unwrap();
    }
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

fn key(wp: &mut Wp, c: char) {
    wp.input(Input::Char(c));
}

#[test]
fn writing_tools_and_quickcorrect_have_the_focus_and_the_mouse() {
    let mut wp = wp62();
    crate::wtools::writing_tools(&mut wp);
    assert!(focused(&wp, " Cancel "));
    // Right goes round to Speller, Left back to Cancel; Space presses it
    f(&mut wp, F::Right, 1);
    assert!(focused(&wp, "Speller") && !focused(&wp, " Cancel "), "{}", screen(&wp));
    f(&mut wp, F::Left, 1);
    key(&mut wp, ' ');
    assert!(!wp.has_screens());
    // QuickCorrect: on OK; Tab to Cancel and Space leaves it as it was
    let before = wp.settings.ext.autocorrect;
    crate::wtools::writing_tools(&mut wp);
    key(&mut wp, '6');
    assert!(focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Up, 2);
    key(&mut wp, ' ');
    assert_eq!(wp.settings.ext.autocorrect, before);
    f(&mut wp, F::Tab, 3);
    assert!(focused(&wp, " Cancel "));
    key(&mut wp, ' ');
    assert!(!wp.has_screens() && wp.settings.ext.autocorrect == before);
    // the Replacement Word List: the list first, Tab to its buttons
    crate::wtools::writing_tools(&mut wp);
    key(&mut wp, '6');
    f(&mut wp, F::MarRel, 1);
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("Replacement Word List ═"), "{}", screen(&wp));
    assert!(!focused(&wp, " Close "));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Add Entry"), "{}", screen(&wp));
    f(&mut wp, F::Right, 3);
    assert!(focused(&wp, " Close "));
    key(&mut wp, ' ');
    assert!(screen(&wp).contains("═ QuickCorrect ═"), "{}", screen(&wp));
    // the mouse: the list by its choice, Add Entry by its button, Close
    click(&mut wp, "Replacement Word List...");
    click(&mut wp, "Add Entry");
    assert!(screen(&wp).contains("═ Word ═"), "{}", screen(&wp));
    f(&mut wp, F::Cancel, 1);
    click(&mut wp, " Close ");
    assert!(screen(&wp).contains("═ QuickCorrect ═"));
    // Black & White: the buttons in parentheses
    wp.settings.colors = "mono".into();
    wp.apply_doc_theme();
    assert!(screen(&wp).contains("(Cancel)"), "{}", screen(&wp));
    dlg::set_boxes(dlg::STANDARD);
    dlg::set(false);
}

#[test]
fn the_file_prompt_box_select_list_and_file_list_have_the_focus() {
    let mut wp = wp62();
    let d = folder(&mut wp, "prompt");
    wp.push(crate::colmove::append_prompt(vec![]));
    // the field has it (Enter is OK); Tab: File List, QuickList, OK, Cancel
    assert!(focused(&wp, " OK "));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "File List... F5") && !focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ Select List ═"), "{}", screen(&wp));
    // Select List: Tab to OK, to Cancel; Enter there goes back
    f(&mut wp, F::Tab, 2);
    assert!(focused(&wp, " Cancel "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ Append To ═"), "{}", screen(&wp));
    // File List: Tab to its choices, Close
    f(&mut wp, F::List, 1);
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ File List ═"), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Select"), "{}", screen(&wp));
    f(&mut wp, F::Down, 1);
    assert!(focused(&wp, "Directory"));
    f(&mut wp, F::MarRel, 3);
    assert!(focused(&wp, " Close "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ Append To ═"), "{}", screen(&wp));
    // Shift-Tab: Cancel; Space closes the prompt
    f(&mut wp, F::MarRel, 1);
    assert!(focused(&wp, " Cancel "));
    key(&mut wp, ' ');
    assert!(!wp.has_screens(), "{}", screen(&wp));
    // the mouse: File List opens Select List, its Cancel goes back; OK
    // takes the name wherever the focus is
    wp.push(crate::colmove::append_prompt(vec![crate::doc::El::Ch('x')]));
    click(&mut wp, "File List... F5");
    assert!(screen(&wp).contains("═ Select List ═"));
    click(&mut wp, " Cancel ");
    assert!(screen(&wp).contains("═ Append To ═"));
    for c in d.join("a.txt").display().to_string().chars() {
        key(&mut wp, c);
    }
    f(&mut wp, F::Tab, 2);
    click(&mut wp, " OK ");
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert!(std::fs::read_to_string(d.join("a.txt")).unwrap().contains('x'));
    dlg::set(false);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn specify_file_manager_list_and_look_have_the_focus() {
    let mut wp = wp62();
    let d = folder(&mut wp, "specify");
    f(&mut wp, F::List, 1);
    assert!(screen(&wp).contains("Specify File Manager List"), "{}", screen(&wp));
    assert!(focused(&wp, " OK "));
    // Tab: QuickList, QuickFinder, Directory Tree, (Redo is dim) OK, Cancel
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "QuickList... F6") && !focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Tab, 2);
    assert!(focused(&wp, "Directory Tree... F8"));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, " OK "));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, " Cancel "));
    // a click on OK lists the directory, wherever the focus is
    click(&mut wp, " OK ");
    assert_eq!(wp.screens.last().map(|s| s.kind()), Some(ScreenKind::List), "{}", screen(&wp));
    // Look at the first file: Tab to its choices (Previous is dim at the first)
    f(&mut wp, F::SearchFwd, 1);
    for c in "a.txt".chars() {
        key(&mut wp, c);
    }
    f(&mut wp, F::Enter, 1);
    key(&mut wp, '3');
    assert!(screen(&wp).contains("═ Look at Document ═"), "{}", screen(&wp));
    assert!(focused(&wp, " Close "), "Enter in the text closes");
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Next") && !focused(&wp, " Close "), "{}", screen(&wp));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Open"), "{}", screen(&wp));
    // Next by Space: the next file, the focus stays on Next
    f(&mut wp, F::Left, 1);
    key(&mut wp, ' ');
    assert!(screen(&wp).contains("second pear") && focused(&wp, "Next"), "{}", screen(&wp));
    // the mouse: Scroll
    click(&mut wp, "Scroll");
    assert!(screen(&wp).contains("Scroll (on)"), "{}", screen(&wp));
    // back to the text, then Close by Shift-Tab and Enter
    f(&mut wp, F::MarRel, 2);
    assert!(focused(&wp, " Close "));
    f(&mut wp, F::Enter, 1);
    assert!(!screen(&wp).contains("Look at Document"), "{}", screen(&wp));
    wp.close_menus();
    dlg::set(false);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_quickfinder_boxes_have_the_focus() {
    let mut wp = wp62();
    let d = folder(&mut wp, "qf");
    // the search box: on OK; Tab: Cancel, then the lines
    wp.push(crate::qfsearch::open(None, d.clone()));
    assert!(focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Tab, 2);
    assert!(focused(&wp, "Search For") && !focused(&wp, " OK "), "{}", screen(&wp));
    f(&mut wp, F::Down, 2);
    assert!(focused(&wp, "File Pattern"));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("File pattern"), "{}", screen(&wp));
    f(&mut wp, F::Cancel, 1);
    // Operators... by Tab and Space
    f(&mut wp, F::MarRel, 7);
    assert!(focused(&wp, "Operators..."), "{}", screen(&wp));
    key(&mut wp, ' ');
    assert!(screen(&wp).contains("═ QuickFinder Operators ═"), "{}", screen(&wp));
    // Operators: the list first (Enter inserts), Tab to the kinds, Insert, Cancel
    assert!(focused(&wp, " Insert "));
    f(&mut wp, F::Tab, 1);
    assert!(!focused(&wp, " Insert "));
    f(&mut wp, F::Tab, 5);
    assert!(focused(&wp, " Cancel "), "{}", screen(&wp));
    f(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("═ QuickFinder Search ═"), "{}", screen(&wp));
    // the mouse: Cancel
    click(&mut wp, " Cancel ");
    assert!(!wp.has_screens(), "{}", screen(&wp));
    // the File Indexer: the list first, Tab to the choices, Close
    wp.push(crate::qfbox::indexer(None, d.clone(), ""));
    f(&mut wp, F::Tab, 1);
    assert!(focused(&wp, "Create Index Definition"), "{}", screen(&wp));
    // (before the list: List Indexes from, at the top of the box)
    f(&mut wp, F::MarRel, 2);
    assert!(focused(&wp, "Personal"), "{}", screen(&wp));
    f(&mut wp, F::MarRel, 1);
    assert!(focused(&wp, " Close "), "{}", screen(&wp));
    key(&mut wp, ' ');
    assert!(!wp.has_screens(), "{}", screen(&wp));
    dlg::set(false);
    let _ = std::fs::remove_dir_all(&d);
}
