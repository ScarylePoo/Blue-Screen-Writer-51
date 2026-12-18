use super::*;
use crate::doc::{Code, El};
use crate::ui::MouseKind;

fn lines(wp: &Wp) -> Vec<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).iter().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn enter(wp: &mut Wp) {
    wp.input(Input::Func(Func::Enter));
}

/// A click on the first place `label` is on the screen.
fn click(wp: &mut Wp, label: &str) {
    let t = lines(wp);
    let (row, line) = t.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{}", t.join("\n")));
    let col = line[..line.find(label).unwrap()].chars().count();
    wp.mouse(MouseKind::Down, col + 1, row);
    wp.mouse(MouseKind::Up, col + 1, row);
}

/// Does the choice `label` on the screen have its number and letter
/// marked (available), or is it all dim?
fn marked(wp: &Wp, label: &str) -> bool {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let t = lines(wp);
    let (y, line) = t.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label}"));
    let x = line[..line.find(label).unwrap()].chars().count();
    (x..x + label.chars().count()).any(|c| g.cells[y * g.cols + c].fg == crate::dlg::MN.fg)
}

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

/// The tests that make and delete bar files in the shared test settings
/// folder take turns: the Select list is read again at every key, and a
/// bar another test makes or deletes meanwhile moves the one chosen (the
/// 6.2 test then deleted "Test Bar 51" instead of "Test Bar B").
static BAR_FILES: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn bar_files() -> std::sync::MutexGuard<'static, ()> {
    BAR_FILES.lock().unwrap_or_else(|e| e.into_inner())
}

fn bar(labels: &[&str]) -> Vec<Button> {
    labels.iter().map(|l| Button { label: l.to_string(), act: Act::Feature(Func::Bold) }).collect()
}

#[test]
fn bar_files_and_settings_round_trip() {
    let b = vec![
        Button { label: "Fat".into(), act: Act::Feature(Func::Bold) },
        Button { label: "Ruler".into(), act: Act::Menu("View > Ruler".into()) },
        Button { label: "Memo".into(), act: Act::Macro("MEMO".into()) },
        Button { label: "Undo".into(), act: Act::Feature(Func::CtrlLetter('Z')) },
    ];
    let t = text(&b);
    assert!(t.contains("\nfeature\tFat\tBold\n") && t.contains("\nmenu\tRuler\tView > Ruler\n") && t.contains("\nmacro\tMemo\tMEMO\n"), "{t}");
    assert_eq!(parse(&t), b);
    // wrong lines are left out
    assert_eq!(parse("feature\tX\tNo Such Thing\nnonsense\nother\ta\tb\n"), vec![]);
    // the settings: the built-in bar at the top unless set
    let s = crate::settings::Settings::default();
    assert_eq!((s.bars.name.as_str(), s.bars.pos, s.bars.buttons.len()), ("", Pos::Top, Wp::BUTTONS.len()));
    let mut s2 = s.clone();
    s2.bars.pos = Pos::Right;
    let l = crate::settings::Settings::parse(&s2.text());
    assert_eq!((l.bars.pos, l.bars.buttons, l.bars.name), (Pos::Right, builtin(), String::new()));
    // a bar whose file is missing: the buttons of the built-in one
    let l = crate::settings::Settings::parse("button_bar_name=No Such Bar\n");
    assert_eq!(l.bars.buttons, builtin());
}

#[test]
fn the_bar_at_the_bottom_and_at_the_sides() {
    let mut wp = Wp::new(80, 25);
    keys(&mut wp, "hello world");
    wp.settings.button_bar = true;
    wp.after_edit();
    assert_eq!((wp.doc_top(), wp.doc_rows(), wp.doc_cols()), (1, 23, 80));
    // at the bottom: above the status line
    wp.settings.bars.pos = Pos::Bottom;
    wp.after_edit();
    assert_eq!((wp.doc_top(), wp.doc_rows(), wp.status_row()), (0, 23, 24));
    let t = lines(&wp);
    assert!(t[0].trim_start().starts_with("hello world") && t[23].contains(" Files  Save ") && t[24].contains("Doc 1"), "{t:#?}");
    click(&mut wp, " Codes ");
    assert!(wp.ed_ref().reveal);
    // (Reveal Codes has the bar at the top)
    assert!(lines(&wp)[0].contains(" Files "), "{:#?}", lines(&wp));
    wp.input(Input::Func(Func::RevealCodes));
    // at the left: the document beside it, a click in the text still finds its place
    wp.settings.bars.pos = Pos::Left;
    wp.after_edit();
    let w = side_cols(&wp);
    assert!(w >= 8 && wp.doc_cols() == 80 - w && wp.doc_top() == 0 && wp.doc_rows() == 24);
    let t = lines(&wp);
    assert!(t[0].starts_with(" Files") && t[0][w..].trim_start().starts_with("hello world") && t[10].contains("Undo"), "{t:#?}");
    let row_of = |t: &[String], l: &str| t.iter().position(|x| x.contains(l)).unwrap();
    let h = t[0].find("hello").unwrap();
    wp.mouse(MouseKind::Down, h + 3, 0);
    wp.mouse(MouseKind::Up, h + 3, 0);
    assert_eq!(wp.ed_ref().cursor, 3);
    wp.mouse(MouseKind::Down, 2, row_of(&t, "Codes"));
    assert!(wp.ed_ref().reveal);
    wp.input(Input::Func(Func::RevealCodes));
    // at the right
    wp.settings.bars.pos = Pos::Right;
    wp.after_edit();
    let t = lines(&wp);
    assert!(t[0].trim_start().starts_with("hello world") && t[0].trim_end().ends_with("Files") && t[0].chars().nth(80 - w + 1) == Some('F'), "{t:#?}");
    wp.settings.bars.pos = Pos::Top;
    wp.settings.button_bar = false;
}

#[test]
fn a_long_bar_scrolls_with_arrows() {
    let mut wp = Wp::new(60, 25);
    wp.settings.button_bar = true;
    let names: Vec<String> = (0..30).map(|k| format!("Btn{k:02}")).collect();
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    wp.settings.bars.buttons = bar(&names);
    wp.after_edit();
    let t = lines(&wp);
    assert!(t[0].starts_with("◄ Btn00 ") && t[0].ends_with('►') && !t[0].contains("Btn19"), "{}", t[0]);
    wp.mouse(MouseKind::Down, 59, 0);
    wp.mouse(MouseKind::Down, 59, 0);
    assert!(lines(&wp)[0].starts_with("◄ Btn02 "), "{}", lines(&wp)[0]);
    wp.mouse(MouseKind::Down, 0, 0);
    assert!(lines(&wp)[0].starts_with("◄ Btn01 "), "{}", lines(&wp)[0]);
    // a click on a button does its feature (Bold)
    click(&mut wp, "Btn01");
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::AttrOn(crate::doc::Attr::Bold)))), "{:?}", wp.ed_ref().doc.els);
    // at a side: as many as there are rows, with arrows up and down
    wp.settings.bars.pos = Pos::Left;
    wp.after_edit();
    let t = lines(&wp);
    assert!(t[0].contains('▲') && t[23].contains('▼') && t[1].starts_with(" Btn01"), "{t:#?}");
    wp.mouse(MouseKind::Down, 1, 23);
    assert!(lines(&wp)[1].starts_with(" Btn02"));
    OFFSET.with(|o| o.set(0));
    wp.settings.bars = Setup::default();
    wp.settings.button_bar = false;
}

#[test]
fn select_create_edit_and_use_a_bar_in_the_6_2_interface() {
    setup();
    let _turn = bar_files();
    for n in ["Test Bar A", "Test Bar B", "Standard (own)"] {
        let _ = std::fs::remove_file(file(n));
    }
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    crate::dlg::set(true);
    // View, Button Bar Setup, Select (the menu bar: Alt-=)
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "ves");
    let s = screen(&wp);
    for w in ["═ Select Button Bar ═", "─Button Bars─", "[Standard]", "1.→Select", "2. Create...", "3. Edit...", "4. Delete", "5. Rename...", "N. Name Search", " OK ", " Cancel "] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    // the built-in bar cannot be deleted (or renamed): dim
    assert!(!marked(&wp, "4. Delete") && !marked(&wp, "5. Rename...") && marked(&wp, "3. Edit..."));
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("[Standard]"));
    // Create: an empty bar, then its editor
    keys(&mut wp, "2Test Bar A");
    enter(&mut wp);
    assert_eq!((wp.settings.bars.name.as_str(), wp.settings.button_bar), ("Test Bar A", true));
    let s = screen(&wp);
    for w in ["═ Edit Button Bar - Test Bar A ═", "(no buttons yet)", "1. Add Menu Item...", "2. Add Feature...", "3. Add Macro...", "4. Delete Button", "5. Move Button"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    // no button to delete or move yet
    assert!(!marked(&wp, "4. Delete Button") && !marked(&wp, "5. Move Button") && marked(&wp, "3. Add Macro..."));
    // Add Feature: Bold; Add Menu Item: View > Ruler; Add Macro: MEMO
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("═ Add Feature ═"), "{}", screen(&wp));
    keys(&mut wp, "bold");
    enter(&mut wp);
    // one button: it can be deleted, not moved
    assert!(marked(&wp, "4. Delete Button") && !marked(&wp, "5. Move Button"));
    keys(&mut wp, "1");
    keys(&mut wp, "view > ruler");
    enter(&mut wp);
    keys(&mut wp, "3memo");
    enter(&mut wp);
    let s = screen(&wp);
    assert!(s.contains("Bold          Feature Bold") && s.contains("Ruler         Menu View > Ruler") && s.contains("memo          Macro memo"), "{s}");
    // Move Button: the macro to the top; Delete Button: Bold
    assert!(marked(&wp, "5. Move Button"));
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("Move with the arrows"));
    wp.input(Input::Func(Func::Home));
    enter(&mut wp);
    wp.input(Input::Func(Func::End));
    wp.input(Input::Func(Func::Up));
    keys(&mut wp, "d");
    let labels = |b: &[Button]| b.iter().map(|b| b.label.clone()).collect::<Vec<_>>();
    // OK: saved and in use
    click(&mut wp, " OK ");
    assert!(screen(&wp).contains("═ Select Button Bar ═") && !screen(&wp).contains("Edit Button Bar"));
    wp.input(Input::Func(Func::Cancel));
    assert!(!wp.has_screens());
    assert_eq!(labels(&load("Test Bar A").unwrap()), ["memo", "Ruler"]);
    assert_eq!(labels(&wp.settings.bars.buttons), ["memo", "Ruler"]);
    let t = lines(&wp);
    assert!(t[1].starts_with("  memo  Ruler "), "{t:#?}");
    // the menu-item button does the item
    let ruler = wp.settings.ruler;
    click(&mut wp, " Ruler ");
    assert_eq!(wp.settings.ruler, !ruler);
    click(&mut wp, " Ruler ");
    // a macro that is not there: a message, nothing else
    click(&mut wp, " memo ");
    assert!(!wp.has_screens());
    // Cancel in the editor leaves the bar as it was
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "vee");
    keys(&mut wp, "4");
    wp.input(Input::Func(Func::Cancel));
    assert_eq!(labels(&load("Test Bar A").unwrap()), ["memo", "Ruler"]);
    // Rename, then Select the built-in bar
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "ves");
    keys(&mut wp, "5");
    wp.input(Input::Func(Func::Home));
    wp.input(Input::Func(Func::DelEol));
    keys(&mut wp, "Test Bar B");
    enter(&mut wp);
    assert_eq!(wp.settings.bars.name, "Test Bar B");
    assert!(file("Test Bar B").exists() && !file("Test Bar A").exists());
    wp.input(Input::Func(Func::Home));
    keys(&mut wp, "1");
    assert_eq!((wp.settings.bars.name.as_str(), wp.settings.bars.buttons.len()), ("", Wp::BUTTONS.len()));
    // Edit of the built-in bar makes a copy
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "vee");
    assert!(screen(&wp).contains("Standard (own)"), "{}", screen(&wp));
    enter(&mut wp);
    assert!(screen(&wp).contains("Edit Button Bar - Standard (own)"), "{}", screen(&wp));
    wp.input(Input::Func(Func::Exit));
    assert_eq!(wp.settings.bars.name, "Standard (own)");
    assert_eq!(load("Standard (own)").unwrap(), builtin());
    // Delete: the bar in use goes back to the built-in one
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "ves");
    keys(&mut wp, "4y");
    assert_eq!(wp.settings.bars.name, "");
    keys(&mut wp, "ntest bar b");
    enter(&mut wp);
    keys(&mut wp, "4y");
    assert!(own().iter().all(|n| n != "Test Bar B" && n != "Standard (own)"), "{:?}", own());
    wp.input(Input::Func(Func::Cancel));
    // Options: at the bottom
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "veo");
    let s = screen(&wp);
    for w in ["═ Button Bar Options ═", "─Position─", "1. (■) Top", "2. ( ) Bottom", "3. ( ) Left Side", "4. ( ) Right Side", "─Style─", "Text Only"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    keys(&mut wp, "2");
    enter(&mut wp);
    assert_eq!(wp.settings.bars.pos, Pos::Bottom);
    crate::setup::change(&mut wp, |s| {
        s.bars = Setup::default();
        s.button_bar = false;
        s.interface = "51".into();
    });
    crate::dlg::set(false);
}

#[test]
fn the_5_1_interface_has_it_as_an_extra() {
    setup();
    let _turn = bar_files();
    let _ = std::fs::remove_file(file("Test Bar 51"));
    let mut wp = Wp::new(80, 25);
    // Setup, Display, P Button Bar Setup (T is 3 Text Screen Type, issue 42)
    wp.input(Input::Func(Func::Setup));
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("P - Button Bar Setup"), "{}", screen(&wp).replace("  ", ""));
    keys(&mut wp, "p");
    assert!(screen(&wp).contains("Button Bar: 1 Edit; 2 Select; 3 Options"), "{}", screen(&wp));
    keys(&mut wp, "2");
    let s = screen(&wp);
    assert!(s.starts_with("Button Bar Setup: Select") && s.contains("[Standard]  *") && s.contains("1 Select; 2 Create; 3 Edit; 4 Delete; 5 Rename; N Name Search: 1"), "{s}");
    keys(&mut wp, "2Test Bar 51");
    enter(&mut wp);
    let s = screen(&wp);
    assert!(s.starts_with("Button Bar Setup: Edit  Test Bar 51") && s.contains("1 Add Menu Item; 2 Add Feature; 3 Add Macro; 4 Delete Button; 5 Move Button: 0"), "{s}");
    keys(&mut wp, "2");
    keys(&mut wp, "spell");
    enter(&mut wp);
    wp.input(Input::Func(Func::Exit));
    assert_eq!(load("Test Bar 51").unwrap(), vec![Button { label: "Spell".into(), act: Act::Feature(Func::Spell) }]);
    assert!(!wp.has_screens());
    assert!(lines(&wp)[0].starts_with("  Spell "), "{}", lines(&wp)[0]);
    // Options: the position on the menu line
    wp.input(Input::Func(Func::Setup));
    keys(&mut wp, "2p3");
    assert!(screen(&wp).contains("Button Bar Position: 1 Top; 2 Bottom; 3 Left Side; 4 Right Side"), "{}", screen(&wp));
    keys(&mut wp, "4");
    assert_eq!(wp.settings.bars.pos, Pos::Right);
    wp.input(Input::Func(Func::Exit));
    // the menu bar: File, Setup, Button Bar
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "ftb");
    assert!(screen(&wp).contains("Show/Hide"), "{}", screen(&wp));
    keys(&mut wp, "s");
    assert!(!wp.settings.button_bar);
    // hidden with the extras
    crate::dlg::set_extras(false);
    wp.input(Input::Func(Func::Setup));
    keys(&mut wp, "2");
    assert!(!screen(&wp).contains("Button Bar Setup"), "{}", screen(&wp));
    wp.input(Input::Func(Func::Exit));
    crate::dlg::set_extras(true);
    let _ = std::fs::remove_file(file("Test Bar 51"));
    crate::setup::change(&mut wp, |s| {
        s.bars = Setup::default();
        s.button_bar = false;
    });
}

#[test]
fn every_menu_item_path_can_be_found_again() {
    setup();
    crate::dlg::set(true);
    let paths = crate::menubar::item_paths();
    assert!(paths.contains(&"View > Ruler".to_string()) && paths.contains(&"File > Save As".to_string()), "{paths:?}");
    crate::dlg::set(false);
    let p51 = crate::menubar::item_paths();
    assert!(p51.contains(&"Edit > Block".to_string()) && !p51.contains(&"View > Ruler".to_string()));
    // a path of the other bar still works
    let mut wp = Wp::new(80, 25);
    let r = wp.settings.ruler;
    assert!(crate::menubar::run_path(&mut wp, "View > Ruler"));
    assert_eq!(wp.settings.ruler, !r);
    assert!(!crate::menubar::run_path(&mut wp, "View > No Such Thing"));
    wp.settings.ruler = r;
}

/// The background colour of the cell where `s` begins on the screen.
fn bg(wp: &Wp, s: &str) -> crate::grid::Rgb {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let t = lines(wp);
    let (y, line) = t.iter().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", t.join("\n")));
    g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
}

/// The focus (forum): in Select Button Bar the list has it, Up and Down
/// stay its own; Tab goes on to the choices and the buttons, Enter does
/// what the key does; in Button Bar Options Tab reaches the positions.
#[test]
fn tab_moves_the_focus_in_the_button_bar_boxes() {
    setup();
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    crate::dlg::set(true);
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "ves");
    // Tab to 3 Edit: Enter edits the built-in bar (its copy)
    for _ in 0..3 {
        wp.input(Input::Func(Func::Tab));
    }
    assert_eq!(bg(&wp, "Edit..."), crate::dlg::SEL.bg, "{}", screen(&wp));
    // Shift-Tab back to the list, Down stays in it
    for _ in 0..3 {
        wp.input(Input::Func(Func::MarRel));
    }
    wp.input(Input::Func(Func::Down));
    assert_eq!(bg(&wp, " OK "), crate::dlg::BTN.bg, "{}", screen(&wp));
    // Shift-Tab twice from the list: Cancel, Enter closes
    wp.input(Input::Func(Func::MarRel));
    assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg, "{}", screen(&wp));
    enter(&mut wp);
    assert!(!screen(&wp).contains("Select Button Bar"), "{}", screen(&wp));
    // Options: the focus on OK; Up to Right Side, Space marks it, Tab to OK, Enter
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "veo");
    assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
    wp.input(Input::Func(Func::Up));
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("4. (■) Right Side"), "{}", screen(&wp));
    wp.input(Input::Func(Func::Tab));
    enter(&mut wp);
    assert_eq!(wp.settings.bars.pos, Pos::Right);
    // the number still chooses
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "veo");
    keys(&mut wp, "1");
    enter(&mut wp);
    assert_eq!(wp.settings.bars.pos, Pos::Top);
    crate::setup::change(&mut wp, |s| {
        s.bars = Setup::default();
        s.button_bar = false;
        s.interface = "51".into();
    });
    crate::dlg::set(false);
}
