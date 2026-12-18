//! The function keys of the 6.2 interface (keys::map62): each does what
//! the keyboard template of 6.2 names, the 5.1 interface keeps its keys,
//! a macro of 5.1 keeps the words of 5.1 for them; and keyboard files of
//! 6.2 can be selected and are used.

use crate::keys::{Func as F, Input, K, KeyIn, Mods};
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn key(k: K, shift: bool, ctrl: bool, alt: bool) -> KeyIn {
    KeyIn { k, m: Mods { shift, ctrl, alt } }
}

fn fresh(boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    let mut wp = Wp::new(80, 25);
    if boxes {
        wp.settings.interface = "62".into();
    }
    for c in "Dear Maria".chars() {
        wp.input(Input::Char(c));
    }
    wp
}

/// `k` pressed on the keyboard in use, in the interface chosen.
fn press(boxes: bool, k: KeyIn) -> Wp {
    let mut wp = fresh(boxes);
    crate::dispatch_key(&mut wp, k);
    wp
}

#[test]
fn the_function_keys_of_6_2_open_what_the_template_names() {
    for (k, want) in [
        (key(K::F(11), false, true, false), "═ Tab Set ═"),
        (key(K::F(11), true, false, false), "WordPerfect Characters"),
        (key(K::F(12), true, false, false), "═ Bookmark ═"),
        (key(K::F(12), false, false, true), "Envelope"),
        (key(K::F(12), false, true, false), "═ Save Document 1 ═"),
        (key(K::F(10), false, false, false), "═ Save Document 1 ═"),
        (key(K::F(5), false, true, false), "Move Family"),
        (key(K::F(5), true, false, false), "═ Date ═"),
        (key(K::F(1), false, false, true), "═ Writing Tools ═"),
        (key(K::F(3), false, false, false), "═ Switch to Document ═"),
        (key(K::Char('r'), false, true, false), "Repeat Value"),
    ] {
        let wp = press(true, k);
        let s = screen(&wp) + "\n" + wp.message.as_deref().unwrap_or("");
        assert!(s.contains(want), "{k:?}: no \"{want}\" in\n{s}");
    }
    crate::dlg::set(false);
}

#[test]
fn table_edit_is_alt_f11_in_a_table() {
    let mut wp = fresh(true);
    for i in [Input::Func(F::Enter), Input::Func(F::ColumnsTable), Input::Char('2'), Input::Char('1'), Input::Char('3'), Input::Func(F::Enter), Input::Char('3'), Input::Func(F::Enter), Input::Func(F::Exit)] {
        wp.input(i);
    }
    wp.close_menus();
    crate::dispatch_key(&mut wp, key(K::F(11), false, false, true));
    assert!(screen(&wp).contains("═ Table Edit ═"), "{}", screen(&wp));
    // outside a table: what Table, Edit does there (no table edited)
    let wp = press(true, key(K::F(11), false, false, true));
    assert!(!screen(&wp).contains("═ Table Edit ═"), "{}", screen(&wp));
    crate::dlg::set(false);
}

#[test]
fn ctrl_f12_saves_a_document_with_a_name_at_once() {
    let dir = std::env::temp_dir().join(format!("bsw51-save62-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let p = dir.join("letter.docx");
    let _ = std::fs::remove_file(&p);
    let mut wp = fresh(true);
    wp.ed().path = Some(p.clone());
    crate::dispatch_key(&mut wp, key(K::F(12), false, true, false));
    assert!(p.is_file() && !wp.ed_ref().modified && !wp.has_screens(), "{}", screen(&wp));
    // again, after a change: no question, the file is written
    wp.input(Input::Char('!'));
    crate::dispatch_key(&mut wp, key(K::F(12), false, true, false));
    assert!(!wp.ed_ref().modified && !wp.has_screens(), "{}", screen(&wp));
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// F1, F3 and Esc: the keyboard of 6.2 (Alternate) or the original one.
#[test]
fn f1_f3_and_esc_follow_the_keyboard_setting() {
    let mut wp = fresh(true);
    wp.alternate_keys = false;
    crate::dispatch_key(&mut wp, key(K::F(3), false, false, false));
    assert!(screen(&wp).contains("═ Help ═"), "{}", screen(&wp));
    let mut wp = fresh(true);
    crate::dispatch_key(&mut wp, key(K::F(1), false, false, false));
    assert!(screen(&wp).contains("═ Help ═"), "{}", screen(&wp));
    crate::dlg::set(false);
}

#[test]
fn the_5_1_interface_keeps_its_keys() {
    // Shift-F11 and Alt-F11 are Reveal Codes, Shift-F12 and Alt-F12 Block, Ctrl-F11 and Ctrl-F12 nothing
    for k in [key(K::F(11), true, false, false), key(K::F(11), false, false, true)] {
        let wp = press(false, k);
        assert!(wp.ed_ref().reveal && !wp.has_screens(), "{k:?}");
    }
    for k in [key(K::F(12), true, false, false), key(K::F(12), false, false, true)] {
        let wp = press(false, k);
        assert!(wp.ed_ref().block_anchor.is_some() && !wp.has_screens(), "{k:?}");
    }
    for k in [key(K::F(11), false, true, false), key(K::F(12), false, true, false)] {
        let wp = press(false, k);
        assert!(!wp.has_screens() && !wp.ed_ref().reveal && wp.ed_ref().block_anchor.is_none(), "{k:?}");
    }
    // F3 is Repeat on the Alternate keyboard, Ctrl-F5 Text In/Out, F10 the prompt
    let wp = press(false, key(K::F(3), false, false, false));
    assert!(wp.message.as_deref().unwrap_or("").contains("Repeat Value"), "{:?}", wp.message);
    let wp = press(false, key(K::F(5), false, true, false));
    assert!(screen(&wp).contains("Dos Text"), "{}", screen(&wp));
    let wp = press(false, key(K::F(10), false, false, false));
    assert!(screen(&wp).contains("Document to be saved:"), "{}", screen(&wp));
}

/// A macro of 5.1 recorded in the 6.2 interface keeps the words of 5.1
/// for the keys (`{Ctrl F11}` …) and plays them as the keys of 6.2.
#[test]
fn macro_words_of_the_new_keys() {
    crate::dlg::set(true);
    let w = crate::wpm::input_word(&crate::keys::default_map(key(K::F(11), false, true, false)).unwrap()).unwrap();
    assert_eq!(crate::macroedit::word_name(w), "{Ctrl F11}");
    assert_eq!(crate::wpm::key_func(w), F::Other(crate::keys::K62_TAB_SET));
    assert_eq!(crate::wpm::key_func(0x8036), F::Compose);
    let w = crate::wpm::input_word(&crate::keys::alternate_map(key(K::F(3), false, false, false)).unwrap()).unwrap();
    assert_eq!(crate::macroedit::word_name(w), "{Switch To}");
    // 5.1: the words stay Reveal Codes and Block
    crate::dlg::set(false);
    assert_eq!(crate::wpm::key_func(0x804E), F::RevealCodes);
    assert_eq!(crate::wpm::key_func(0x8043), F::Block);
}

/// The page of a new key in Help, and its key in the title.
#[test]
fn help_has_a_page_for_each_new_key() {
    let mut wp = fresh(true);
    crate::help::open(&mut wp);
    crate::dispatch_key(&mut wp, key(K::F(11), false, true, false));
    let s = screen(&wp);
    assert!(s.contains("Tab Set (Ctrl-F11)") && s.contains("tab stops"), "{s}");
    crate::dispatch_key(&mut wp, key(K::F(12), false, false, true));
    assert!(screen(&wp).contains("Envelope (Alt-F12)"), "{}", screen(&wp));
    crate::dispatch_key(&mut wp, key(K::F(3), false, false, false));
    assert!(screen(&wp).contains("Switch To (F3)"), "{}", screen(&wp));
    crate::dlg::set(false);
}

// ------------------------------------------------- keyboards of 6.2

/// A folder with a keyboard of 6.2 (Alt-K plays a macro of the file, F9
/// types a text, F5 is Tab Set) and a damaged one; the 6.2 list on it.
fn keyboards(tag: &str) -> (Wp, std::path::PathBuf) {
    use crate::wpk::tests::{ext_off, v6_file};
    let dir = std::env::temp_dir().join(format!("bsw51-kb6-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let d = v6_file(&[(ext_off(0x25), 0xFE03), (ext_off(0x43), 0xFF01), (ext_off(0x3F), 0xE1B1)], &[(3, "Type(\"hello\")")], &[(1, "Maria")], &[(ext_off(0x25), "Greeting")]);
    std::fs::write(dir.join("MINE.wpk"), d).unwrap();
    std::fs::write(dir.join("BROKEN.WPK"), b"\xFFWPC\0\0\0\0\x01\x03\x02\0\0\0\0\0").unwrap();
    let mut wp = fresh(true);
    wp.macro_dirs = vec![dir.clone()];
    crate::kbedit::files_changed();
    (wp, dir)
}

#[test]
fn a_keyboard_of_6_2_is_selected_shown_and_used() {
    let (mut wp, dir) = keyboards("sel");
    crate::setup::keyboard_layout(&mut wp);
    let s = screen(&wp);
    assert!(s.contains("BROKEN.WPK") && s.contains("MINE.wpk"), "{s}");
    // a file that cannot be read: said so, the list stays, nothing changes
    wp.input(Input::Char('1'));
    let msg = wp.message.clone().unwrap_or_default();
    assert!(msg.contains("BROKEN.WPK cannot be used") && screen(&wp).contains("═ Keyboard Layout ═") && wp.settings.keyboard.is_none(), "{msg}\n{}", screen(&wp));
    // the other one: in use at once, named
    wp.input(Input::Func(F::Down));
    wp.input(Input::Char('1'));
    assert_eq!(wp.settings.keyboard, Some(dir.join("MINE.wpk")));
    assert!(wp.keyboard.as_ref().is_some_and(|k| k.v6), "{:?}", wp.message);
    assert!(wp.message.as_deref().unwrap_or("").contains("MINE.wpk is the keyboard of WordPerfect 6 in use"), "{:?}", wp.message);
    // (the settings were applied: the folder of this test again)
    wp.macro_dirs = vec![dir.clone()];
    // Setup shows it, the list marks it
    wp.message = None;
    wp.input(Input::Func(F::Setup));
    assert!(screen(&wp).contains("MINE.wpk") && !screen(&wp).contains("ALTRNAT"), "{}", screen(&wp));
    wp.close_menus();
    crate::setup::keyboard_layout(&mut wp);
    assert!(screen(&wp).contains("*MINE.wpk"), "{}", screen(&wp));
    wp.close_menus();
    // its keys: a macro of the file, a text, a command; the others as 6.2 has them
    crate::dispatch_key(&mut wp, key(K::Char('k'), false, false, true));
    crate::pump(&mut wp);
    crate::dispatch_key(&mut wp, key(K::F(9), false, false, false));
    crate::pump(&mut wp);
    let text = crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
    assert!(text.ends_with("helloMaria"), "{text}");
    crate::dispatch_key(&mut wp, key(K::F(5), false, false, false));
    assert!(screen(&wp).contains("═ Tab Set ═"), "{}", screen(&wp));
    wp.close_menus();
    crate::dispatch_key(&mut wp, key(K::F(1), false, false, false));
    assert!(screen(&wp).contains("═ Help ═"), "{}", screen(&wp));
    wp.close_menus();
    // after a restart (the settings applied again) it is still in use
    let s = wp.settings.clone();
    let mut wp2 = Wp::new(80, 25);
    wp2.macro_dirs = vec![dir.clone()];
    s.apply(&mut wp2);
    assert!(wp2.keyboard.as_ref().is_some_and(|k| k.v6 && k.name == "MINE.wpk"));
    // Edit opens it: its keys with what they do
    crate::setup::keyboard_layout(&mut wp);
    wp.input(Input::Char('3'));
    let s = screen(&wp);
    assert!(s.contains("═ Edit Keyboard ═") && s.contains("Alt+K") && s.contains("MACRO") && s.contains("Greeting"), "{s}");
    wp.close_menus();
    // the built-in keyboard again
    crate::setup::keyboard_layout(&mut wp);
    wp.input(Input::Char('a'));
    assert!(wp.keyboard.is_none() && wp.settings.keyboard.is_none());
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// A keyboard of 6.2 edited: a key added, the file stays a keyboard of
/// 6.2 with its macro, the file as it was is kept as MINE.wpk.original (once).
#[test]
fn a_keyboard_of_6_2_is_edited_and_stays_one() {
    let (mut wp, dir) = keyboards("edit");
    let p = dir.join("MINE.wpk");
    let before = std::fs::read(&p).unwrap();
    crate::setup::keyboard_layout(&mut wp);
    wp.input(Input::Func(F::Down));
    wp.input(Input::Char('3'));
    assert!(screen(&wp).contains("═ Edit Keyboard ═"), "{}", screen(&wp));
    // 1 Create, the key Ctrl-J, 3 Text "hi", OK
    wp.input(Input::Char('1'));
    crate::dispatch_key(&mut wp, key(K::Char('j'), false, true, false));
    wp.input(Input::Char('3'));
    for c in "hi".chars() {
        wp.input(Input::Char(c));
    }
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Enter));
    let s = screen(&wp);
    assert!(s.lines().any(|l| l.contains("Ctrl+J") && l.contains("TEXT")), "{s}");
    // OK: written as a keyboard of 6.2, the old file kept
    wp.input(Input::Func(F::Exit));
    let msg = wp.message.clone().unwrap_or_default();
    assert!(msg.contains("saved as a keyboard of WordPerfect 6") && msg.contains("MINE.wpk.original"), "{msg}");
    let after = std::fs::read(&p).unwrap();
    assert!(crate::wpk::is_v6(&after));
    assert_eq!(std::fs::read(crate::wpk::original_copy(&p)).unwrap(), before);
    let kb = crate::wpk::parse(&after, "MINE.wpk").unwrap();
    let alt_k = key(K::Char('k'), false, false, true);
    assert!(matches!(kb.map.get(&alt_k), Some(crate::wpk::KeyAction::Macro6 { name, src: Ok(s) }) if name == "Greeting" && s.contains("hello")), "{:?}", kb.map.get(&alt_k));
    assert!(kb.map.get(&key(K::Char('j'), false, true, false)).is_some());
    // used: Ctrl-J types its text
    wp.close_menus();
    crate::setup::change(&mut wp, |s| s.keyboard = Some(p.clone()));
    wp.macro_dirs = vec![dir.clone()];
    crate::dispatch_key(&mut wp, key(K::Char('j'), false, true, false));
    crate::pump(&mut wp);
    assert!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els).ends_with("hi"));
    // a second change: the copy of the first file stays as it was
    wp.close_menus();
    crate::setup::keyboard_layout(&mut wp);
    wp.input(Input::Char('3'));
    wp.input(Input::Char('3'));
    assert!(screen(&wp).contains("Delete mapping for"), "{}", screen(&wp));
    wp.input(Input::Char('y'));
    wp.input(Input::Func(F::Exit));
    assert_eq!(std::fs::read(crate::wpk::original_copy(&p)).unwrap(), before);
    assert!(crate::wpk::is_v6(&std::fs::read(&p).unwrap()));
    // Copy takes it as it is (saving the keyboard in use applied the settings again: this folder)
    wp.close_menus();
    wp.macro_dirs = vec![dir.clone()];
    crate::setup::keyboard_layout(&mut wp);
    wp.input(Input::Char('5'));
    for c in "OTHER".chars() {
        wp.input(Input::Char(c));
    }
    wp.input(Input::Func(F::Enter));
    assert!(dir.join("OTHER.WPK").exists(), "{}\n{:?}", screen(&wp), wp.message);
    assert_eq!(std::fs::read(dir.join("OTHER.WPK")).unwrap(), std::fs::read(&p).unwrap());
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// The map of a keyboard of 6.2: M under a key with a macro, C under a
/// command; the 6.2 keys the file leaves alone as 6.2 has them.
#[test]
fn the_map_of_a_keyboard_of_6_2() {
    let (mut wp, dir) = keyboards("map");
    crate::setup::keyboard_layout(&mut wp);
    wp.input(Input::Func(F::Down));
    wp.input(Input::Char('7'));
    let s = screen(&wp);
    assert!(s.contains("═ Keyboard Map ═"), "{s}");
    // the Alt row: K (the 11th key) has M under it
    let lines: Vec<&str> = s.lines().collect();
    let row = lines.iter().position(|l| l.contains("Alt Key")).unwrap();
    let col = lines[row].find("ABCDEFGHIJK").unwrap() + 10;
    assert_eq!(lines[row + 1].chars().nth(lines[row][..col].chars().count()), Some('M'), "{s}");
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}
