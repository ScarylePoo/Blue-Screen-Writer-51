//! Round 2.0.11 (K2): the keys of the 5.1 interface: Alt alone and Alt with
//! the number pad (issues 29, 43, 44), Alt-F4 over the menu bar (44), the
//! Delete key and the Home keys in the lists (38, 43, 44), Space in Tree
//! and Sort/Setup, the time of "Not found" (33), and no two choices of a
//! 5.1 menu answering to one key (42).

use crate::altkeys::{Act, AltKeys, Key};
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn last_line(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or_default().to_string()
}

fn fresh() -> Wp {
    crate::dlg::set(false);
    crate::dlg::set_extras(true);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp
}

fn keys(wp: &mut Wp, ks: &[Input]) {
    for k in ks {
        wp.input(k.clone());
    }
}

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn home() -> Input {
    Input::Func(F::Home)
}
fn up() -> Input {
    Input::Func(F::Up)
}
fn down() -> Input {
    Input::Func(F::Down)
}

/// A folder of its own in the temp directory with `n` files.
fn folder(name: &str, n: usize) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bsw51-k2-{name}-{}-{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for k in 0..n {
        std::fs::write(dir.join(format!("f{k:02}.txt")), "x").unwrap();
    }
    dir
}

// ------------------------------------------------- 1, 2: the Alt key alone

/// Alt pressed and let go alone opens the menu bar; Alt with another key,
/// with Ctrl (AltGr), after a click or a change of window does not; Alt-F4
/// (which Windows turns into a close request: the F4 never arrives) is no
/// tap either: the fault of issue 44.
#[test]
fn alt_alone_is_a_tap_and_nothing_else_is() {
    let mut a = AltKeys::default();
    // pressed, held (repeats), let go
    assert_eq!(a.press(Key::Alt, false, false, false, false), Act::Pass);
    a.press(Key::Alt, true, true, false, false);
    assert_eq!(a.release(Key::Alt), Act::MenuBar);
    // the second let go of nothing pressed: nothing
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // Alt-F4: the window gets the close request and nothing of the F4
    a.press(Key::Alt, false, false, false, false);
    a.other();
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // Alt with a letter (an Alt-letter macro), with F4 where it arrives
    a.press(Key::Alt, false, false, false, false);
    assert_eq!(a.press(Key::Other, false, true, false, false), Act::Pass);
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // AltGr: Ctrl and Alt
    a.press(Key::Alt, false, false, true, false);
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // Shift-Alt (Windows changes the keyboard language with it)
    a.press(Key::Alt, false, false, false, true);
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // Alt-Tab away and back (the window loses the focus)
    a.press(Key::Alt, false, false, false, false);
    a.other();
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // a key let go while Alt is down does not end the tap
    a.press(Key::Alt, false, false, false, false);
    assert_eq!(a.release(Key::Other), Act::Pass);
    assert_eq!(a.release(Key::Alt), Act::MenuBar);
}

/// Setup, Display, Menu Options, 4 Alt Key Selects Pull-Down Menu (5.1,
/// default No as in 5.1): Yes, and Alt alone opens the bar; again closes it.
#[test]
fn the_tap_opens_and_closes_the_bar_when_setup_says_so() {
    let mut wp = fresh();
    assert!(!wp.settings.alt_menu, "5.1 has No");
    assert!(!crate::altkeys::tap(&mut wp));
    assert!(!wp.has_screens());
    wp.settings.alt_menu = true;
    assert!(crate::altkeys::tap(&mut wp));
    assert!(screen(&wp).starts_with("File Edit Search Layout Mark Tools Font Graphics Help"), "{}", screen(&wp));
    assert!(crate::altkeys::tap(&mut wp));
    assert!(!wp.has_screens(), "{}", screen(&wp));
    // over a menu of its own (Setup) it does nothing
    wp.input(Input::Func(F::Setup));
    assert!(!crate::altkeys::tap(&mut wp));
    assert!(screen(&wp).starts_with("Setup"), "{}", screen(&wp));
    // the setting is where 5.1 has it
    let mut wp = fresh();
    wp.input(Input::Func(F::Setup));
    typed(&mut wp, "24");
    let s = screen(&wp);
    assert!(s.contains("4 - Alt Key Selects Pull-Down Menu"), "{s}");
    typed(&mut wp, "4y");
    assert!(wp.settings.alt_menu);
}

/// Issue 44: Alt-F4 turns Block on and off; over the menu bar (5.1,
/// measured) it closes the bar and turns Block on.
#[test]
fn alt_f4_turns_block_on_and_off_also_over_the_bar() {
    let mut wp = fresh();
    typed(&mut wp, "hello");
    wp.input(Input::Func(F::Block));
    assert!(wp.ed_ref().block_anchor.is_some());
    wp.input(Input::Func(F::Block));
    assert!(wp.ed_ref().block_anchor.is_none());
    wp.input(Input::Func(F::MenuBar));
    assert!(wp.has_screens());
    wp.input(Input::Func(F::Block));
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert!(wp.ed_ref().block_anchor.is_some());
    assert!(screen(&wp).contains("Block on"), "{}", screen(&wp));
    wp.input(Input::Func(F::Block));
    assert!(wp.ed_ref().block_anchor.is_none());
    // the 6.2 interface: Alt-F4 is Block there too
    let mut wp = fresh();
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    typed(&mut wp, "hello");
    wp.input(Input::Func(F::Block));
    assert!(wp.ed_ref().block_anchor.is_some());
    wp.input(Input::Func(F::Block));
    assert!(wp.ed_ref().block_anchor.is_none());
    crate::dlg::set(false);
}

// --------------------------------------------- 3: Alt and the number pad

/// The characters of the real 5.1 (measured: Alt with 130, 225, 21, 1, 176,
/// 20, 254 typed é ß § ☺ ░ ¶ ■), by the number modulo 256.
#[test]
fn alt_and_a_number_is_the_character_of_code_page_437() {
    let want = [(130, 'é'), (225, 'ß'), (21, '§'), (1, '☺'), (176, '░'), (20, '¶'), (254, '■'), (65, 'A'), (164, 'ñ'), (165, 'Ñ'), (168, '¿'), (173, '¡'), (127, '⌂'), (386, 'é')];
    for (n, c) in want {
        assert_eq!(crate::altkeys::char_of(n), Some(c), "{n}");
    }
    assert_eq!(crate::altkeys::char_of(0), None);
    assert_eq!(crate::altkeys::char_of(256), None);
    let mut a = AltKeys::default();
    let num = |a: &mut AltKeys, digits: &[u8]| {
        a.press(Key::Alt, false, false, false, false);
        for &d in digits {
            assert_eq!(a.press(Key::Pad(d), false, true, false, false), Act::Swallow);
        }
        a.release(Key::Alt)
    };
    assert_eq!(num(&mut a, &[1, 6, 4]), Act::Char('ñ'));
    // a leading zero changes nothing (as in DOS)
    assert_eq!(num(&mut a, &[0, 1, 3, 0]), Act::Char('é'));
    // 0 alone: nothing, and no menu bar
    assert_eq!(num(&mut a, &[0]), Act::Swallow);
    // the digits without Alt: ordinary keys
    assert_eq!(a.press(Key::Pad(1), false, false, false, false), Act::Pass);
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // Ctrl-Alt with the pad (AltGr): not a number
    a.press(Key::Alt, false, false, true, false);
    assert_eq!(a.press(Key::Pad(1), false, true, true, false), Act::Pass);
    assert_eq!(a.release(Key::Alt), Act::Pass);
    // another key between the digits ends the number
    a.press(Key::Alt, false, false, false, false);
    a.press(Key::Pad(6), false, true, false, false);
    a.press(Key::Other, false, true, false, false);
    assert_eq!(a.release(Key::Alt), Act::Pass);
}

/// The character arrives as typed: in the document and in the macro editor.
#[test]
fn the_character_goes_into_the_document_and_the_macro_editor() {
    let mut wp = fresh();
    for c in ['é', '☺', '§'] {
        crate::dispatch_key(&mut wp, crate::keys::KeyIn { k: crate::keys::K::Char(c), m: crate::keys::Mods::default() });
    }
    assert_eq!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els), "é☺§");
    // the macro editor
    let dir = folder("mac", 0);
    let p = dir.join("ALTK.WPM");
    std::fs::write(&p, crate::wpm::encode_wpm("k2", &[b'a' as u16])).unwrap();
    let mut wp = fresh();
    crate::macroedit::MacroEdit::open_file(&mut wp, p.clone(), None);
    for c in ['é', '☺'] {
        crate::dispatch_key(&mut wp, crate::keys::KeyIn { k: crate::keys::K::Char(c), m: crate::keys::Mods::default() });
    }
    let s = screen(&wp);
    assert!(s.contains("aé☺"), "{s}");
    wp.input(Input::Func(F::Cancel));
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------ 4, 5: the lists of 5.1

fn list_files(wp: &mut Wp, dir: &std::path::Path) {
    wp.input(Input::Func(F::List));
    // (the suggestion goes at the first key)
    typed(wp, &dir.display().to_string());
    wp.input(Input::Func(F::Enter));
    assert!(screen(wp).contains("Directory"), "{}", screen(wp));
}

fn at(wp: &Wp) -> String {
    wp.last_list.as_ref().map(|l| l.2.clone()).unwrap_or_default()
}

/// Issue 38 and 44: Home,Home,Up / Down the first / last entry, Home,Up /
/// Down the first / last entry of the screen and then a screen further, as
/// measured on the real 5.1 (two columns: the last entry of a screen is at
/// the bottom right).
#[test]
fn home_keys_in_list_files() {
    let dir = folder("home", 80);
    let mut wp = fresh();
    wp.cwd = dir.clone();
    list_files(&mut wp, &dir);
    assert_eq!(at(&wp), ".");
    keys(&mut wp, &[home(), home(), down()]);
    assert_eq!(at(&wp), "f79.txt");
    keys(&mut wp, &[home(), home(), up()]);
    assert_eq!(at(&wp), ".");
    // the entries per screen: rows x 2
    // (the entries on a screen: one or two columns, as Short/Long Display says)
    let s = screen(&wp);
    let per = s.matches(".txt").count() + s.matches("Current").count() + s.matches("Parent").count();
    assert!(per > 10, "{s}");
    let name = |k: usize| if k == 0 { ".".to_string() } else if k == 1 { "..".to_string() } else { format!("f{:02}.txt", k - 2) };
    keys(&mut wp, &[home(), down()]);
    assert_eq!(at(&wp), name(per - 1));
    keys(&mut wp, &[home(), down()]);
    assert_eq!(at(&wp), name(2 * per - 1));
    keys(&mut wp, &[home(), up()]);
    assert_eq!(at(&wp), name(per));
    keys(&mut wp, &[home(), up()]);
    assert_eq!(at(&wp), ".");
    // Home then another key: that key as usual
    keys(&mut wp, &[home(), Input::Func(F::Right)]);
    assert_eq!(at(&wp), "..");
    // Home,*: all marked
    keys(&mut wp, &[home(), Input::Char('*')]);
    assert!(screen(&wp).contains("*f00.txt") || screen(&wp).contains("* f00") || screen(&wp).contains("f00.txt*") || screen(&wp).matches('*').count() > 20, "{}", screen(&wp));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Issue 43 and 44: the Delete key in List Files is 2 Delete (measured:
/// "Delete C:\WP51\WP{WP}US.HYC? No (Yes)"), also for marked files.
#[test]
fn delete_key_in_list_files() {
    let dir = folder("del", 3);
    let mut wp = fresh();
    wp.cwd = dir.clone();
    list_files(&mut wp, &dir);
    keys(&mut wp, &[home(), home(), down()]);
    assert_eq!(at(&wp), "f02.txt");
    wp.input(Input::Func(F::Del));
    let l = last_line(&wp);
    assert!(l.starts_with("Delete ") && l.contains("f02"), "{l}");
    wp.input(Input::Char('n'));
    assert!(dir.join("f02.txt").exists());
    assert!(screen(&wp).contains("Directory"), "{}", screen(&wp));
    wp.input(Input::Func(F::Del));
    wp.input(Input::Char('y'));
    assert!(!dir.join("f02.txt").exists());
    assert!(screen(&wp).contains("Directory"), "{}", screen(&wp));
    // marked files
    keys(&mut wp, &[home(), home(), up(), Input::Func(F::Right), Input::Func(F::Right)]);
    assert_eq!(at(&wp), "f00.txt");
    keys(&mut wp, &[Input::Char('*'), Input::Char('*')]);
    wp.input(Input::Func(F::Del));
    assert!(last_line(&wp).starts_with("Delete marked files?"), "{}", last_line(&wp));
    wp.input(Input::Char('y'));
    // (and once more, as 5.1 asks)
    assert!(last_line(&wp).starts_with("Marked files will be deleted.  Continue?"), "{}", last_line(&wp));
    wp.input(Input::Char('y'));
    assert!(!dir.join("f00.txt").exists() && !dir.join("f01.txt").exists());
    // on . nothing
    keys(&mut wp, &[home(), home(), up(), Input::Func(F::Del)]);
    assert!(screen(&wp).contains("Directory") && !last_line(&wp).starts_with("Delete"), "{}", screen(&wp));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Issue 33: Space leaves Tree (F8) and Sort/Setup (Shift-F1) for the list.
#[test]
fn space_leaves_tree_and_sort_setup() {
    let dir = folder("space", 2);
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    for k in [Input::Func(F::Underline), Input::Func(F::Setup)] {
        let mut wp = fresh();
        wp.cwd = dir.clone();
        list_files(&mut wp, &dir);
        wp.input(k.clone());
        assert!(!screen(&wp).contains("Document size"), "{k:?}: {}", screen(&wp));
        wp.input(Input::Char(' '));
        let s = screen(&wp);
        assert!(s.contains("Directory") && s.contains("Document size"), "{k:?}: {s}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Issue 33: "* Not found *" goes after 14 ticks (measured on 5.1), in
/// the 6.2 interface after three seconds; other messages as before.
#[test]
fn not_found_goes_after_14_ticks() {
    crate::dlg::set(true);
    assert_eq!(crate::ui::message_time("* Not found *").as_millis(), 3000);
    crate::dlg::set(false);
    assert_eq!(crate::ui::message_time("* Not found *").as_millis(), 770);
    assert_eq!(crate::ui::message_time("ERROR: File not found").as_secs(), 7);
    assert_eq!(crate::ui::message_time("* Please wait *").as_secs(), 4);
    let mut wp = fresh();
    typed(&mut wp, "abc");
    wp.input(Input::Func(F::SearchFwd));
    typed(&mut wp, "zzz");
    wp.input(Input::Func(F::SearchFwd));
    assert_eq!(wp.message.as_deref(), Some("* Not found *"));
    let t = std::time::Instant::now();
    assert!(!wp.expire_message(t + std::time::Duration::from_millis(500)));
    assert!(wp.expire_message(t + std::time::Duration::from_millis(800)));
    assert_eq!(wp.message, None);
}

/// Styles (Alt-F8): the Delete key is 5 Delete (measured: "Delete Styles:
/// 1 Leaving Codes; 2 Including Codes; 3 Definition Only: 0"), and the
/// Home keys move as in List Files.
#[test]
fn delete_and_home_keys_in_the_styles_list() {
    let mut wp = fresh();
    for k in 0..40 {
        wp.ed().doc.styles.push(crate::doc::StyleDef { name: format!("K2 Style {k:02}"), description: "a style".into(), ..Default::default() });
    }
    wp.input(Input::Func(F::Style));
    let names = crate::styles_ui::rows_for_tests(&wp);
    let last = names.last().cloned().unwrap();
    keys(&mut wp, &[home(), home(), down()]);
    wp.input(Input::Func(F::Del));
    let l = last_line(&wp);
    assert!(l.starts_with("Delete Styles:"), "{l}");
    wp.input(Input::Char('3'));
    let after = crate::styles_ui::rows_for_tests(&wp);
    assert!(!after.contains(&last) && after.len() + 1 == names.len(), "{last}: {after:?}");
    // Home,Home,Up: the first; Home,Down: the last of the screen
    keys(&mut wp, &[home(), home(), up(), home(), down()]);
    let vis = 25 - 5;
    let s = screen(&wp);
    let row: Vec<&str> = s.lines().collect();
    assert!(row[2 + vis].contains(after[vis - 1].as_str()), "{s}");
    wp.input(Input::Func(F::Del));
    wp.input(Input::Char('3'));
    let again = crate::styles_ui::rows_for_tests(&wp);
    assert!(!again.contains(&after[vis - 1]), "{again:?}");
}

/// Ctrl-F8, 4 Base Font: the Home keys.
#[test]
fn home_keys_in_the_base_font_list() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Font));
    typed(&mut wp, "4");
    let first = screen(&wp);
    assert!(first.starts_with("Base Font"), "{first}");
    let font_rows = |wp: &Wp| screen(wp).lines().skip(2).take(21).map(|l| l.trim().trim_start_matches('*').trim().to_string()).collect::<Vec<_>>();
    keys(&mut wp, &[home(), home(), up()]);
    let top = font_rows(&wp);
    keys(&mut wp, &[home(), home(), down()]);
    let bottom = font_rows(&wp);
    if top == bottom {
        return; // (few fonts on this machine: one screen)
    }
    keys(&mut wp, &[home(), home(), up()]);
    assert_eq!(font_rows(&wp), top);
    keys(&mut wp, &[home(), down(), home(), down()]);
    assert_ne!(font_rows(&wp), top, "a screen further");
    keys(&mut wp, &[home(), up(), home(), up()]);
    assert_eq!(font_rows(&wp), top, "a screen back");
}

/// Setup, 5 Keyboard Layout: the Home keys and the Delete key (2 Delete,
/// measured "Delete US.WPK? No (Yes)").
#[test]
fn home_and_delete_keys_in_the_keyboard_list() {
    let dir = folder("kb", 0);
    for n in ["AAA", "BBB", "CCC", "DDD"] {
        std::fs::write(dir.join(format!("{n}.WPK")), crate::wpk::encode(&[])).unwrap();
    }
    let mut wp = fresh();
    wp.cwd = dir.clone();
    wp.macro_dirs = vec![dir.clone()];
    wp.input(Input::Func(F::Setup));
    typed(&mut wp, "5");
    assert!(screen(&wp).contains("Keyboard Layout"), "{}", screen(&wp));
    keys(&mut wp, &[home(), home(), down(), Input::Func(F::Del)]);
    let l = last_line(&wp);
    assert!(l.starts_with("Delete DDD.WPK?"), "{l}");
    wp.input(Input::Char('y'));
    assert!(!dir.join("DDD.WPK").exists());
    keys(&mut wp, &[home(), home(), up(), Input::Func(F::Del)]);
    assert!(last_line(&wp).starts_with("Delete AAA.WPK?"), "{}", last_line(&wp));
    wp.input(Input::Char('n'));
    keys(&mut wp, &[home(), down(), Input::Func(F::Del)]);
    assert!(last_line(&wp).starts_with("Delete CCC.WPK?"), "{}", last_line(&wp));
    wp.input(Input::Char('n'));
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------- 7: one key, one choice, in 5.1 menus

/// The menus drawn with the keys of `path` pressed (the top one last), and
/// whether the top one is a full-screen form (only those are walked on).
fn menus_at(path: &[Input]) -> (Vec<(String, crate::dlg::Answers, Vec<char>)>, bool) {
    let mut wp = fresh();
    typed(&mut wp, "some text");
    for k in path {
        wp.input(k.clone());
    }
    crate::dlg::take_answers();
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let form = wp.screens.last().is_some_and(|s| s.is_form());
    (crate::dlg::take_answers(), form)
}

/// Issue 42: no two choices of a menu of the 5.1 interface (with the
/// extras shown) answer to the same key (number or letter, or the letter
/// shown bold), as the test of 2.0.10 holds for the 6.2 boxes.
#[test]
fn no_two_choices_of_a_5_1_menu_answer_to_one_key() {
    let c = |ch: char| Input::Char(ch);
    let mut queue: Vec<Vec<Input>> = [F::Setup, F::Format, F::Print, F::Font, F::Graphics, F::ColumnsTable, F::MarkText, F::Footnote, F::DateOutline, F::TextInOut, F::Move, F::MergeSort, F::MergeCodes, F::Style, F::List]
        .iter()
        .map(|&f| vec![Input::Func(f)])
        .collect();
    // (menus behind a menu line)
    for p in [
        vec![Input::Func(F::Graphics), c('1')],
        vec![Input::Func(F::Graphics), c('1'), c('1')],
        vec![Input::Func(F::Graphics), c('1'), c('4')],
        vec![Input::Func(F::Graphics), c('5')],
        vec![Input::Func(F::ColumnsTable), c('1')],
        vec![Input::Func(F::ColumnsTable), c('1'), c('3')],
        vec![Input::Func(F::ColumnsTable), c('3')],
        vec![Input::Func(F::Footnote), c('1')],
        vec![Input::Func(F::Footnote), c('1'), c('4')],
        vec![Input::Func(F::Footnote), c('2'), c('4')],
        vec![Input::Func(F::MarkText), c('5')],
        vec![Input::Func(F::DateOutline), c('6')],
        vec![Input::Func(F::Font), c('1')],
        vec![Input::Func(F::Font), c('2')],
    ] {
        queue.push(p);
    }
    let mut faults: Vec<String> = vec![];
    let mut seen: Vec<String> = vec![];
    while let Some(path) = queue.pop() {
        let (menus, form) = menus_at(&path);
        for (title, items, _) in &menus {
            for f in crate::dlg::clashes(title, items) {
                if !faults.contains(&f) {
                    faults.push(f);
                }
            }
        }
        let Some((title, _, subs)) = menus.last() else { continue };
        if seen.contains(title) {
            continue;
        }
        seen.push(title.clone());
        if form && path.len() < 5 {
            for &k in subs {
                let mut p = path.clone();
                p.push(Input::Char(k));
                queue.push(p);
            }
        }
    }
    assert!(faults.is_empty(), "{} clashes:\n{}", faults.len(), faults.join("\n"));
    for want in ["Setup", "Setup: Display", "Setup: Environment", "Format", "Format: Line", "Format: Page"] {
        assert!(seen.iter().any(|s| s == want), "{want} not reached: {seen:?}");
    }
    assert!(seen.len() > 25, "only {} menus: {seen:?}", seen.len());
}

/// Issue 42: in Setup, Display, 3 and T are Text Screen Type (5.1);
/// Button Bar Setup gives way.
#[test]
fn setup_display_t_is_text_screen_type() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Setup));
    typed(&mut wp, "2");
    let s = screen(&wp);
    assert!(s.contains("3 - Text Screen Type"), "{s}");
    typed(&mut wp, "t");
    let l = last_line(&wp);
    assert!(!l.starts_with("Button Bar"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    let s = screen(&wp);
    assert!(s.starts_with("Setup: Display") && s.contains("P - Button Bar Setup") && s.contains("G - Window Margin"), "{s}");
    typed(&mut wp, "p");
    assert!(last_line(&wp).starts_with("Button Bar: 1 Edit"), "{}", screen(&wp));
}
