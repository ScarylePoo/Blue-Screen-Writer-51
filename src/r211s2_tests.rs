//! Round 2.0.11 (S2, issue 31): Edit Keyboard of the 6.2 interface as 6.2
//! has it (over the whole screen, the boxes it came from not seen), its
//! keys edited in Create Key / Edit Key (Text, Command, Macro with
//! Edit/Create, Retrieve and Save Macro), Keyboard Commands and Name
//! Search; keyboards of 6.x made and written here, keyboards of 5.1
//! through the same boxes.

use crate::grid::Grid;
use crate::keys::{Func, Input, K, KeyIn, Mods};
use crate::ui::Wp;
use crate::wpk::Six;
use std::path::{Path, PathBuf};

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn has_all(s: &str, want: &[&str]) {
    for w in want {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
}

fn has_none(s: &str, want: &[&str]) {
    for w in want {
        assert!(!s.contains(w), "\"{w}\" in\n{s}");
    }
}

/// A folder of the test's own (the tests run side by side).
fn folder(name: &str) -> PathBuf {
    let t: String = format!("{:?}", std::thread::current().id()).chars().filter(|c| c.is_ascii_digit()).collect();
    let d = std::env::temp_dir().join(format!("bsw51-r211s2-{name}-{}-{t}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The 6.2 interface, keyboards and macros in `dir`.
fn fresh(dir: &Path) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp.macro_dirs = vec![dir.to_path_buf()];
    wp.cwd = dir.to_path_buf();
    crate::kbedit::files_changed();
    wp
}

fn typ(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, x: Func) {
    wp.input(Input::Func(x));
}

/// A key pressed on the keyboard (a key field takes it as it is).
fn press(wp: &mut Wp, k: KeyIn) {
    crate::dispatch_key(wp, k);
}

fn alt(c: char) -> KeyIn {
    KeyIn { k: K::Char(c), m: Mods { alt: true, ..Default::default() } }
}

/// Setup, 4 Keyboard Layout, 2 Create NAME: Edit Keyboard of the new keyboard.
fn new_keyboard(wp: &mut Wp, name: &str) {
    f(wp, Func::Setup);
    typ(wp, "4");
    assert!(screen(wp).contains("═ Keyboard Layout ═"), "{}", screen(wp));
    typ(wp, "2");
    typ(wp, name);
    f(wp, Func::Enter);
}

/// The line of the screen with `w` in it.
fn line_of(wp: &Wp, w: &str) -> String {
    let s = screen(wp);
    s.lines().find(|l| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}")).to_string()
}

/// The background where `w` begins.
fn bg(wp: &Wp, w: &str) -> crate::grid::Rgb {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let s = screen(wp);
    let (r, line) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
    g.cells[r * g.cols + line[..line.find(w).unwrap()].chars().count()].bg
}

fn click(wp: &mut Wp, w: &str) {
    let s = screen(wp);
    let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
    wp.mouse(crate::ui::MouseKind::Down, line[..line.find(w).unwrap()].chars().count() + 1, row);
    wp.mouse(crate::ui::MouseKind::Up, line[..line.find(w).unwrap()].chars().count() + 1, row);
}

/// In Edit Keyboard: 1 Create, the key, 5 Macro, Edit/Create Macro with
/// `src`, OK.
fn macro_key(wp: &mut Wp, key: KeyIn, src: &str) {
    typ(wp, "1");
    press(wp, key);
    typ(wp, "5");
    typ(wp, "e");
    assert!(wp.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::SubEdit), "{}", screen(wp));
    assert!(screen(wp).contains("Macro of Alt+"), "{}", screen(wp));
    // (put straight into the text: how quotes are typed is not this test's)
    for c in src.chars() {
        if c == '\n' {
            wp.ed().insert_code(crate::doc::Code::HRt);
        } else {
            wp.ed().insert_char(c);
        }
    }
    wp.after_edit();
    f(wp, Func::Exit);
    let s = screen(wp);
    has_all(&s, &["═ Create Key ═", "(■) Macro"]);
    f(wp, Func::Enter);
}

/// 1. Edit Keyboard takes the whole screen; its choices are those of 6.2
/// (Move, this program's own, beside them).
#[test]
fn edit_keyboard_as_6_2_over_the_boxes_it_came_from() {
    let dir = folder("look");
    let mut wp = fresh(&dir);
    new_keyboard(&mut wp, "mine");
    let s = screen(&wp);
    has_all(&s, &["═ Edit Keyboard ═", "Name:  MINE", "┌─Key───────────Action", "Description", "1. Create...", "2.→Edit...", "3. Delete Mapping", "N. Key Name Search", "M. Move...", " OK ", " Cancel "]);
    // the boxes under it are not seen; Description, Save and Retrieve are in Edit Key now
    has_none(&s, &["Setup", "Keyboard Layout", "Save as Macro", "Retrieve Macro", "Description..."]);
    let rows: Vec<&str> = s.lines().collect();
    assert!(rows[1].starts_with('╔') && rows[23].starts_with('╚') && rows[1].ends_with('╗'), "{s}");
    // as 6.2 places them
    assert_eq!(rows[3].find("Name:").map(|b| rows[3][..b].chars().count()), Some(4), "{s}");
    let head = rows[5];
    assert_eq!((head.chars().position(|c| c == 'K'), head.find("Action").map(|b| head[..b].chars().count()), head.find("Description").map(|b| head[..b].chars().count())), (Some(4), Some(18), Some(46)), "{head}");
    // nothing to edit, delete or move yet
    for c in ["2", "3", "m"] {
        typ(&mut wp, c);
        assert!(screen(&wp).contains("═ Edit Keyboard ═") && !screen(&wp).contains("Edit Key ═"), "{c}: {}", screen(&wp));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 2. Create Key: the key pressed, then a text, a command from the list
/// or a macro made in the macro editor of 6.x; the keyboard is written as
/// a keyboard of 6.x and its keys do what was given them.
#[test]
fn create_keys_with_text_command_and_macro() {
    let dir = folder("create");
    let mut wp = fresh(&dir);
    new_keyboard(&mut wp, "mine");
    typ(&mut wp, "1");
    let s = screen(&wp);
    has_all(&s, &["═ Create Key ═", "Key:", "Description:", "Action Type", "( ) Text:", "Command...", "Macro", "Edit/Create Macro...", "Retrieve Macro...", "Save Macro..."]);
    // (no numbers while the key is awaited)
    has_none(&s, &["1. Key:", "Edit Keyboard ═"]);
    press(&mut wp, alt('i'));
    let s = screen(&wp);
    has_all(&s, &["1. Key:          Alt+I", "2. Description:", "Action Type   ALTI", "3. ( ) Text:", "4. (■) Command...", "5. ( ) Macro"]);
    // 2 Description, 3 Text
    typ(&mut wp, "2");
    typ(&mut wp, "Greeting");
    f(&mut wp, Func::Enter);
    typ(&mut wp, "3");
    assert!(screen(&wp).contains("(■) Text:"), "{}", screen(&wp));
    typ(&mut wp, "hello");
    f(&mut wp, Func::Enter);
    assert!(line_of(&wp, "Action Type").contains("hello"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    let l = line_of(&wp, "Alt+I");
    assert!(l.contains("TEXT") && l.contains("Greeting"), "{}", screen(&wp));
    // 4 Command: the list of 6.2's commands, typing finds one
    typ(&mut wp, "1");
    press(&mut wp, alt('k'));
    typ(&mut wp, "4");
    let s = screen(&wp);
    has_all(&s, &["═ Keyboard Commands ═", "AdvanceDlg", "*ALTK", "Select", "Close"]);
    typ(&mut wp, "bold");
    assert_eq!(bg(&wp, "BoldKey"), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(line_of(&wp, "Action Type").contains("BoldKey"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(line_of(&wp, "Alt+K").contains("BoldKey"), "{}", screen(&wp));
    // 5 Macro, Edit/Create Macro: the macro editor of 6.x macros
    macro_key(&mut wp, alt('m'), "Type(\"xy\")");
    assert!(line_of(&wp, "Alt+M").contains("MACRO"), "{}", screen(&wp));
    // OK: written as a keyboard of 6.x, no copy kept of a keyboard just made
    f(&mut wp, Func::Exit);
    let p = dir.join("MINE.WPK");
    let data = std::fs::read(&p).unwrap();
    assert!(crate::wpk::is_v6(&data));
    assert!(!crate::wpk::original_copy(&p).exists());
    let defs = crate::wpk::read_defs(&data).unwrap();
    let def = |c: char| defs.iter().find(|d| d.key == alt(c)).unwrap_or_else(|| panic!("no Alt-{c} in {defs:?}"));
    assert_eq!(def('i').words, "hello".chars().map(|c| c as u16).collect::<Vec<_>>());
    assert_eq!(def('i').desc, "Greeting");
    assert!(def('k').six == Some(Six::Word(0xE025)) || def('k').words.len() == 1, "{:?}", def('k'));
    assert!(matches!(&def('m').six, Some(Six::Macro(m)) if crate::mac6::source_of(m).contains("Type(\"xy\")")), "{:?}", def('m'));
    // select it: its keys do it
    assert!(screen(&wp).contains("═ Keyboard Layout ═"), "{}", screen(&wp));
    let kb = crate::wpk::load(&p).unwrap();
    assert!(kb.unknown.is_empty(), "{:?}", kb.unknown);
    crate::setup::change(&mut wp, |s| s.keyboard = Some(p.clone()));
    wp.close_menus();
    crate::dlg::set(true);
    press(&mut wp, alt('m'));
    crate::pump(&mut wp);
    press(&mut wp, alt('i'));
    crate::pump(&mut wp);
    let t = wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len());
    assert_eq!(t, "xyhello");
    crate::setup::change(&mut wp, |s| s.keyboard = None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 3. Edit Key: Save Macro and Retrieve Macro are its own (under 5 Macro);
/// Edit/Create Macro opens the key's macro again; Name Search, Delete
/// Mapping (asked, No first), Cancel asks when something changed.
#[test]
fn edit_key_save_and_retrieve_macro_name_search_delete() {
    let dir = folder("edit");
    let mut wp = fresh(&dir);
    new_keyboard(&mut wp, "mine");
    macro_key(&mut wp, alt('m'), "Type(\"xy\")");
    typ(&mut wp, "1");
    press(&mut wp, alt('k'));
    f(&mut wp, Func::Enter);
    // the list: Alt+K (ALTK), Alt+M (MACRO); 2 Edit on Alt+M
    f(&mut wp, Func::Down);
    typ(&mut wp, "2");
    let s = screen(&wp);
    has_all(&s, &["═ Edit Key ═", "1. Key:          Alt+M", "5. (■) Macro"]);
    // the focus on OK, as 6.2 opens it
    assert_eq!(bg(&wp, "  OK  "), crate::dlg::SEL.bg, "{s}");
    // 5: the entries of Macro numbered 1 2 3, the others not
    typ(&mut wp, "5");
    let s = screen(&wp);
    has_all(&s, &["1. Edit/Create Macro...", "2. Retrieve Macro...", "3. Save Macro..."]);
    has_none(&s, &["1. Key:", "5. (■) Macro"]);
    // 3 Save Macro: a file of 6.x
    typ(&mut wp, "3");
    has_all(&screen(&wp), &["═ Save Macro to File ═", "Filename:"]);
    typ(&mut wp, "keymac");
    f(&mut wp, Func::Enter);
    let saved = std::fs::read(dir.join("KEYMAC.WPM")).unwrap();
    assert!(matches!(crate::mac6::kind_of(&saved), crate::mac6::Kind::Wp6(s) if s.contains("Type(\"xy\")")));
    // 5, 2 Retrieve Macro: another macro file becomes the key's
    std::fs::write(dir.join("OTHER.WPM"), crate::mac6::encode("Type(\"zz\")")).unwrap();
    typ(&mut wp, "5");
    typ(&mut wp, "2");
    has_all(&screen(&wp), &["═ Retrieve Macro ═", "Macro Name:", "File List... F5"]);
    typ(&mut wp, "other");
    f(&mut wp, Func::Enter);
    // 5, 1 Edit/Create Macro: the macro retrieved, in the editor
    typ(&mut wp, "5");
    typ(&mut wp, "1");
    assert!(wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len()).contains("Type(\"zz\")"), "{}", screen(&wp));
    f(&mut wp, Func::Exit);
    assert!(screen(&wp).contains("═ Edit Key ═"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    // N Key Name Search: a box that waits for the key
    typ(&mut wp, "n");
    has_all(&screen(&wp), &["═ Name Search ═", "Key:"]);
    press(&mut wp, alt('k'));
    assert_eq!(bg(&wp, "Alt+K"), crate::dlg::SEL.bg, "{}", screen(&wp));
    // 3 Delete Mapping: asked, No first
    typ(&mut wp, "3");
    assert!(screen(&wp).contains("Delete mapping for Alt+K"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("Alt+K"), "{}", screen(&wp));
    typ(&mut wp, "3");
    typ(&mut wp, "y");
    assert!(!screen(&wp).contains("Alt+K") && screen(&wp).contains("Alt+M"), "{}", screen(&wp));
    // Cancel with changes: asked
    f(&mut wp, Func::Cancel);
    assert!(screen(&wp).contains("Cancel changes?"), "{}", screen(&wp));
    typ(&mut wp, "n");
    f(&mut wp, Func::Exit);
    let defs = crate::wpk::read_defs(&std::fs::read(dir.join("MINE.WPK")).unwrap()).unwrap();
    assert_eq!(defs.len(), 1);
    assert!(matches!(&defs[0].six, Some(Six::Macro(m)) if crate::mac6::source_of(m).contains("zz")), "{defs:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 4. Move (this program's own) still moves a mapping to another key.
#[test]
fn move_stays() {
    let dir = folder("move");
    let mut wp = fresh(&dir);
    new_keyboard(&mut wp, "mine");
    typ(&mut wp, "1");
    press(&mut wp, alt('k'));
    f(&mut wp, Func::Enter);
    typ(&mut wp, "m");
    has_all(&screen(&wp), &["═ Move ═", "Key:"]);
    press(&mut wp, alt('q'));
    assert!(screen(&wp).contains("Alt+Q") && !screen(&wp).contains("Alt+K"), "{}", screen(&wp));
    let _ = std::fs::remove_dir_all(&dir);
}

/// 5. The focus (Tab, arrows, Enter) and the mouse in the new boxes.
#[test]
fn focus_and_mouse_in_the_key_boxes() {
    let sel = crate::dlg::SEL.bg;
    let dir = folder("focus");
    let mut wp = fresh(&dir);
    new_keyboard(&mut wp, "mine");
    // Edit Keyboard: Tab to Create, Enter opens Create Key
    f(&mut wp, Func::Tab);
    assert_eq!(bg(&wp, "Create..."), sel);
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("═ Create Key ═"));
    press(&mut wp, alt('i'));
    // Edit Key: Tab from OK to Cancel, round to Key, Description, Text
    f(&mut wp, Func::Tab);
    assert_eq!(bg(&wp, " Cancel "), sel);
    f(&mut wp, Func::Tab);
    assert_eq!(bg(&wp, "Key:"), sel);
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Down);
    assert_eq!(bg(&wp, "Text:"), sel);
    // (the entries of Macro are passed over while Macro is not chosen)
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Down);
    assert_eq!(bg(&wp, "  OK  "), sel, "{}", screen(&wp));
    // the mouse: Command... opens its list, Close closes it, Text: its field
    click(&mut wp, "Command...");
    assert!(screen(&wp).contains("═ Keyboard Commands ═"), "{}", screen(&wp));
    click(&mut wp, " Close ");
    assert!(!screen(&wp).contains("Keyboard Commands"), "{}", screen(&wp));
    click(&mut wp, "Text:");
    typ(&mut wp, "ab");
    f(&mut wp, Func::Enter);
    assert!(line_of(&wp, "Action Type").contains("ab"));
    // an entry of Macro while Text is chosen: Macro, its entries numbered
    click(&mut wp, "Save Macro...");
    has_all(&screen(&wp), &["(■) Macro", "3. Save Macro..."]);
    click(&mut wp, "Retrieve Macro...");
    assert!(screen(&wp).contains("═ Retrieve Macro ═"), "{}", screen(&wp));
    f(&mut wp, Func::Cancel);
    // OK with Macro chosen and no macro: it says so, the box stays
    click(&mut wp, "  OK  ");
    assert!(screen(&wp).contains("═ Create Key ═") && wp.message.as_deref().is_some_and(|m| m.contains("no macro yet")), "{}", screen(&wp));
    // Text again: its text is still there
    click(&mut wp, "Text:");
    f(&mut wp, Func::Enter);
    assert!(line_of(&wp, "Action Type").contains("ab"), "{}", screen(&wp));
    click(&mut wp, "  OK  ");
    assert!(line_of(&wp, "Alt+I").contains("TEXT"), "{}", screen(&wp));
    let _ = std::fs::remove_dir_all(&dir);
}

/// 6. No two items of these boxes answer to one key.
#[test]
fn no_two_items_answer_to_one_key() {
    let dir = folder("keys");
    let mut wp = fresh(&dir);
    new_keyboard(&mut wp, "mine");
    let mut boxes = vec![];
    let mut grab = |wp: &Wp| {
        crate::dlg::take_answers();
        let _ = screen(wp);
        boxes.extend(crate::dlg::take_answers());
    };
    grab(&wp);
    typ(&mut wp, "1");
    press(&mut wp, alt('i'));
    grab(&wp);
    typ(&mut wp, "5");
    grab(&wp);
    let titles: Vec<&str> = boxes.iter().map(|b| b.0.as_str()).collect();
    for t in ["Edit Keyboard", "Create Key", "Edit Key: Macro"] {
        assert!(titles.contains(&t), "{t} not drawn: {titles:?}");
    }
    let faults: Vec<String> = boxes.iter().flat_map(|(t, a, _)| crate::dlg::clashes(t, a)).collect();
    assert!(faults.is_empty(), "{faults:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 7. On very small screens the new boxes draw without a fault.
#[test]
fn the_key_boxes_on_tiny_screens() {
    let dir = folder("tiny");
    let mut wp = fresh(&dir);
    new_keyboard(&mut wp, "mine");
    let draw_all = |wp: &Wp| {
        for (c, r) in [(30, 8), (20, 6), (12, 4), (3, 2), (1, 1), (50, 15), (79, 24)] {
            let mut g = Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
        }
    };
    draw_all(&wp);
    typ(&mut wp, "1");
    draw_all(&wp);
    press(&mut wp, alt('i'));
    draw_all(&wp);
    typ(&mut wp, "2");
    draw_all(&wp);
    f(&mut wp, Func::Enter);
    typ(&mut wp, "4");
    draw_all(&wp);
    f(&mut wp, Func::Cancel);
    typ(&mut wp, "5");
    draw_all(&wp);
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Cancel);
    typ(&mut wp, "n");
    draw_all(&wp);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 8. A keyboard of 5.1 goes through the same boxes: text, a command of
/// those a keyboard of 5.1 can hold, a macro of keystrokes (the key macro
/// editor); it stays a keyboard of 5.1.
#[test]
fn a_keyboard_of_5_1_through_the_same_boxes() {
    let dir = folder("k51");
    let p = dir.join("OLD.WPK");
    std::fs::write(&p, crate::wpk::encode(&[])).unwrap();
    let mut wp = fresh(&dir);
    f(&mut wp, Func::Setup);
    typ(&mut wp, "4");
    typ(&mut wp, "3");
    assert!(screen(&wp).contains("Name:  OLD"), "{}", screen(&wp));
    typ(&mut wp, "1");
    press(&mut wp, alt('q'));
    typ(&mut wp, "3");
    typ(&mut wp, "ab");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    typ(&mut wp, "1");
    press(&mut wp, alt('w'));
    typ(&mut wp, "4");
    typ(&mut wp, "boldkey");
    f(&mut wp, Func::Enter);
    assert!(line_of(&wp, "Action Type").contains("BoldKey"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    // 5, Edit/Create Macro: the key macro editor of 5.1 keyboards
    typ(&mut wp, "1");
    press(&mut wp, alt('e'));
    typ(&mut wp, "5");
    typ(&mut wp, "e");
    assert!(screen(&wp).contains("Key: Action"), "{}", screen(&wp));
    wp.screens.pop();
    f(&mut wp, Func::Cancel);
    assert!(screen(&wp).contains("═ Edit Keyboard ═") && !screen(&wp).contains("Alt+E"), "{}", screen(&wp));
    f(&mut wp, Func::Exit);
    let data = std::fs::read(&p).unwrap();
    assert!(!crate::wpk::is_v6(&data));
    let defs = crate::wpk::read_defs(&data).unwrap();
    let q = defs.iter().find(|d| d.key == alt('q')).unwrap();
    assert_eq!(q.words, vec![b'a' as u16, b'b' as u16]);
    let w = defs.iter().find(|d| d.key == alt('w')).unwrap();
    assert_eq!(w.words.len(), 1);
    assert_eq!(crate::wpk::word6_of(w.words[0]), Some(0xE025), "{w:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
