//! Round 2.0.9 (Q3): the Setup boxes, the row of buttons and the
//! pull-down menus of the 6.2 interface compared with the real 6.2.

use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn fresh() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn open(f: F, k: &str) -> Wp {
    let mut wp = fresh();
    wp.input(Input::Func(f));
    keys(&mut wp, k);
    wp
}

fn has_all(s: &str, want: &[&str]) {
    for w in want {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
}

fn line_of<'a>(s: &'a str, w: &str) -> &'a str {
    s.lines().find(|l| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"))
}

/// The row of buttons as 6.2 sets it: OK as wide as Cancel, two blanks
/// between them, two before the frame; the one Enter chooses white on
/// red over its whole width.
#[test]
fn the_row_of_buttons_is_set_as_in_6_2() {
    let wp = fresh();
    let mut g = crate::grid::Grid::new(40, 5, wp.theme.normal);
    crate::dlg::frame(&mut g, 0, 0, 40, 5, "Box");
    let at = crate::dlg::ok_cancel(&wp, &mut g, 0, 40, 3, true, false, Input::Func(F::Exit));
    let row: String = (0..40).map(|c| g.get(c, 3).unwrap().ch).collect();
    assert!(row.ends_with("   OK      Cancel   ║"), "{row}");
    assert_eq!(at, 40 - 1 - 2 - 8 - 2 - 8);
    for c in at..at + 8 {
        assert_eq!(g.get(c, 3).unwrap().bg, crate::dlg::SEL.bg, "{c}");
    }
    assert_eq!(g.get(at + 8, 3).unwrap().bg, crate::dlg::BOX.bg);
    // (a click anywhere on OK is OK)
    let hits = wp.hits.borrow();
    assert!(hits.iter().any(|h| h.row == 3 && h.c0 == at && h.c1 == at + 8));
    drop(hits);
    // black and white: between parentheses, the one Enter chooses in reverse
    crate::dlg::set_boxes(crate::mono::BOXES);
    let mut g = crate::grid::Grid::new(40, 5, wp.theme.normal);
    crate::dlg::frame(&mut g, 0, 0, 40, 5, "Box");
    crate::dlg::ok_cancel(&wp, &mut g, 0, 40, 3, false, true, Input::Func(F::Exit));
    let row: String = (0..40).map(|c| g.get(c, 3).unwrap().ch).collect();
    assert!(row.contains("(OK)") && row.contains("( Cancel )"), "{row}");
    crate::dlg::set_boxes(crate::dlg::STANDARD);
    // a screen too narrow: what does not fit is left out, nothing breaks
    let mut g = crate::grid::Grid::new(12, 3, wp.theme.normal);
    crate::dlg::ok_cancel(&wp, &mut g, 0, 12, 1, true, false, Input::Func(F::Exit));
    crate::dlg::ok_cancel(&wp, &mut g, 0, 3, 1, true, false, Input::Func(F::Exit));
}

/// The boxes that drew `OK    Cancel` draw `OK      Cancel` now.
#[test]
fn boxes_draw_ok_and_cancel_as_6_2() {
    for (f, k) in [(F::Retrieve, ""), (F::Save, ""), (F::Font, ""), (F::Setup, "3"), (F::Setup, "1"), (F::Setup, "5")] {
        let s = screen(&open(f, k));
        let l = s.lines().filter(|l| l.contains("Cancel")).last().unwrap_or("");
        assert!(l.contains("OK      Cancel   ║"), "{f:?} {k}:\n{s}");
    }
}

/// Setup, Environment as 6.2 has it: drop-downs, check boxes, OK and Cancel.
#[test]
fn environment_is_the_box_of_6_2() {
    let mut wp = open(F::Setup, "3");
    let s = screen(&wp);
    has_all(&s, &["═ Environment ═", "1. Backup Options...", "4. Language...", "5. Delimited Text Options...", "6. Cursor Speed", "[Normal  ↕]", "7. Prompt for Hyphenation", "A. [X] Allow Undo", "K. [ ] WP 5.1 Keyboard (F1 = Cancel)", "T. [", "V. [ ] Leave Block On After Block Operation", "Y. [ ] Typing Replaces Blocked Text", "X. Extras of This Program..."]);
    assert_eq!(line_of(&s, "6. Cursor Speed").find('['), line_of(&s, "7. Prompt").find('['));
    // a check box goes on and off; Cancel puts it back
    let was = wp.settings.typing_replaces_block;
    keys(&mut wp, "y");
    assert_ne!(wp.settings.typing_replaces_block, was);
    assert!(screen(&wp).contains(&format!("Y. [{}] Typing", if was { ' ' } else { 'X' })));
    // the drop-down opens in place; its numbers hidden meanwhile
    keys(&mut wp, "6");
    let s = screen(&wp);
    has_all(&s, &["2 Steps", "4 Steps"]);
    assert!(!s.contains("1. Backup Options"), "{s}");
    wp.input(Input::Func(F::Down));
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.env.cursor_speed, 2);
    assert!(screen(&wp).contains("[2 Steps ↕]"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    assert_eq!(wp.settings.typing_replaces_block, was);
    assert_eq!(wp.settings.env.cursor_speed, 1);
    // OK keeps
    let mut wp = open(F::Setup, "3");
    keys(&mut wp, "v");
    let now = wp.settings.block_stays;
    wp.input(Input::Func(F::Exit));
    assert_eq!(wp.settings.block_stays, now);
    assert!(!screen(&wp).contains("═ Environment ═"));
    // what is dim does nothing
    let mut wp = open(F::Setup, "3");
    keys(&mut wp, "a");
    assert!(screen(&wp).contains("A. [X] Allow Undo"));
    // X: this program's own settings
    keys(&mut wp, "x");
    has_all(&screen(&wp), &["Environment Extras", "1. Typing Aids", "2. Default Save Format", "3. Formula Order in Tables"]);
}

/// Tab moves the focus over the rows that do something and the buttons;
/// Enter acts on the row with it.
#[test]
fn environment_focus_and_mouse() {
    let mut wp = open(F::Setup, "3");
    // (on OK at first; Tab: Cancel, then the first row)
    wp.input(Input::Func(F::Tab));
    wp.input(Input::Func(F::Tab));
    wp.input(Input::Func(F::Enter));
    assert!(screen(&wp).contains("═ Backup ═"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    assert!(screen(&wp).contains("═ Environment ═"));
    // a click on a check box
    let s = screen(&wp);
    let r = s.lines().position(|l| l.contains("V. [")).unwrap();
    let was = wp.settings.block_stays;
    let c = s.lines().nth(r).unwrap().find("V.").unwrap();
    wp.mouse(crate::ui::MouseKind::Down, c + 4, r);
    assert_ne!(wp.settings.block_stays, was, "{}", screen(&wp));
}

/// Setup, Mouse: the port a dim drop-down, the double-click interval a
/// spinner, Left-handed a check box; no blank line above the buttons.
#[test]
fn mouse_is_the_box_of_6_2() {
    let mut wp = open(F::Setup, "1");
    let s = screen(&wp);
    has_all(&s, &["═ Mouse ═", "1. Type...", "2. Port                     [N/A  ↕]", "3. Double-click Interval    45   ▲▼ (100ths of a second)", "4. Acceleration Factor", "▲▼ (0=None,  100=Fast)", "5. [ ] Left-handed Mouse"]);
    let lines: Vec<&str> = s.lines().collect();
    let r = lines.iter().position(|l| l.contains("Left-handed")).unwrap();
    assert!(lines[r + 1].contains("OK      Cancel"), "{s}");
    // typed: the numbers go, the value takes the keys; Enter takes it
    keys(&mut wp, "3");
    keys(&mut wp, "80");
    assert!(!screen(&wp).contains("1. Type"));
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.env.double_click, 80);
    // the arrows of the spinner
    keys(&mut wp, "3");
    wp.input(Input::Func(F::Up));
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.env.double_click, 81);
    // too much: the highest it takes
    keys(&mut wp, "3");
    keys(&mut wp, "999");
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.env.double_click, 200);
    // Cancel: as it was
    wp.input(Input::Func(F::Cancel));
    assert_eq!(wp.settings.env.double_click, 45);
}

/// Setup, Location of Files: the numbers and labels of 6.2.
#[test]
fn location_of_files_as_6_2() {
    let mut wp = open(F::Setup, "5");
    let s = screen(&wp);
    has_all(&s, &["1. Backup Files:", "2. Macros/Keyboards/Button Bar...", "3. Writing Tools...", "4. Printer Files...", "5. Style Files...", "6. Graphics Files...", "7. Documents:", "8. Spreadsheet Files...", "9. QuickFinder Files...", "T. Template Files...", "R. WP.DRS File and *.WFW Files:", "F. Graphics Fonts Data Files...", "OK      Cancel"]);
    // (a blank line after 5 and after 9, as in 6.2)
    let lines: Vec<&str> = s.lines().collect();
    for k in ["5. Style", "9. QuickFinder"] {
        let r = lines.iter().position(|l| l.contains(k)).unwrap();
        assert!(lines[r + 1].trim_matches(|c| c == '║' || c == ' ').is_empty(), "{s}");
    }
    keys(&mut wp, "2");
    has_all(&screen(&wp), &["═ Macros/Keyboards/Button Bar ═", "1. Personal Path:", "2. Shared Path:"]);
    wp.input(Input::Func(F::Cancel));
    keys(&mut wp, "5");
    has_all(&screen(&wp), &["═ Style Files ═", "Directory:", "Personal Library Filename:"]);
    wp.input(Input::Func(F::Cancel));
    keys(&mut wp, "3");
    has_all(&screen(&wp), &["═ Writing Tools ═", "Grammar Checker (LanguageTool):"]);
}

/// Screen Setup, Zoom: `( ) Percentage:    0    ▲▼` and the radio
/// buttons under the check boxes, as 6.2 has them.
#[test]
fn screen_setup_zoom_percentage() {
    let wp = open(F::Setup, "2");
    let mut wp = wp;
    keys(&mut wp, "3");
    let s = screen(&wp);
    has_all(&s, &["│    ( ) Percentage:    0    ▲▼", "│    (■) Page Width", "│    (■) Show Full Codes"]);
}

fn menu(wp: &mut Wp, k: usize) -> String {
    crate::menubar::open(wp, Some(k));
    screen(wp)
}

/// The File menu of 6.2: its groups on the whole screen, Exit All Docs
/// with its key; Home,F7 leaves when nothing is unsaved.
#[test]
fn file_menu_as_6_2() {
    let mut wp = fresh();
    let s = menu(&mut wp, 0);
    let lines: Vec<&str> = s.lines().collect();
    let setup = lines.iter().position(|l| l.contains("Setup") && l.contains("Shft+F1")).unwrap();
    assert!(lines[setup + 1].contains("├"), "{s}");
    assert!(lines[setup + 2].contains("Print..."), "{s}");
    assert!(line_of(&s, "Exit All Docs").contains("Home,F7"), "{s}");
    assert!(lines.iter().any(|l| l.contains("└")), "{s}");
    assert!(!s.contains("Password"), "{s}");
    let mut wp = fresh();
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Exit));
    assert!(wp.quit);
    // (with text: asked about, as F7 does)
    let mut wp = fresh();
    keys(&mut wp, "abc");
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Exit));
    assert!(!wp.quit && screen(&wp).contains("Save (Untitled)?"), "{}", screen(&wp));
}

/// View: Screen Setup shows Ctrl+F3 and opens the box; Tools: Index,
/// Table of Contents, List directly, Merge a submenu.
#[test]
fn view_and_tools_menus_as_6_2() {
    let mut wp = fresh();
    let s = menu(&mut wp, 2);
    assert!(line_of(&s, "Screen Setup...").contains("Ctrl+F3"), "{s}");
    let mut wp = fresh();
    let s = menu(&mut wp, 4);
    for w in ["Index", "Table of Contents", "List", "Cross-Reference", "Table of Authorities", "Generate...", "Merge"] {
        assert!(line_of(&s, w).contains("Alt+F5") || w == "Table of Authorities" || w == "Merge", "{w}\n{s}");
    }
    assert!(line_of(&s, "Merge").contains("Shft+F9 ►"), "{s}");
    assert!(!s.contains("Mark Text"), "{s}");
    assert!(crate::menubar::run_path(&mut wp, "View > Screen Setup"));
    assert!(screen(&wp).contains("═ Screen Setup ═"));
}

/// The new boxes on very small screens: drawn without a panic, keys work.
#[test]
fn setup_boxes_on_tiny_screens() {
    for (cols, rows) in [(80, 6), (20, 25), (20, 6), (12, 3)] {
        for k in ["1", "3", "5"] {
            let mut wp = fresh();
            wp.resize(cols, rows);
            wp.input(Input::Func(F::Setup));
            keys(&mut wp, k);
            let _ = screen(&wp);
            for i in [Input::Char('6'), Input::Func(F::Down), Input::Char('3'), Input::Char('5'), Input::Func(F::Tab), Input::Func(F::Enter)] {
                wp.input(i);
                let _ = screen(&wp);
            }
            wp.input(Input::Func(F::Cancel));
            let _ = screen(&wp);
        }
    }
}

/// Screen Setup, Window Options, 8 Status Line: the drop-down opens in
/// place over the group, as in 6.2; Enter chooses and the group stays.
#[test]
fn status_line_drops_down_in_place() {
    let mut wp = open(F::Setup, "234");
    keys(&mut wp, "8");
    let s = screen(&wp);
    // (the box under the list stays as it is: its frame double)
    has_all(&s, &["═ Screen Setup ═", "│ Filename │", "│ Font     │", "│ Nothing  │"]);
    assert!(!s.contains("═ Window Options ═") && !s.contains("═ Status Line ═"), "{s}");
    keys(&mut wp, "n");
    wp.input(Input::Func(F::Enter));
    assert!(!wp.settings.filename_on_status && !wp.settings.status_font);
    let s = screen(&wp);
    assert!(s.contains("[Nothing  ↕]") && s.contains("═ Screen Setup ═"), "{s}");
    // Esc: closes the list only
    keys(&mut wp, "8");
    wp.input(Input::Func(F::Cancel));
    assert!(screen(&wp).contains("═ Screen Setup ═"));
    // Cancel of the box: as it was
    wp.input(Input::Func(F::Cancel));
    wp.input(Input::Func(F::Cancel));
    assert!(wp.settings.filename_on_status || wp.settings.status_font, "{}", screen(&wp));
}
