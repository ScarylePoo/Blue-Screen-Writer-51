//! Round 2.0.11 (FA): fixes after the review of the 5.1 keys: Replace with
//! nothing, the mouse wheel in a menu, stray keys in the screens of this
//! program's own, the cursor in a typed field, Spacing of a graphics
//! line, Ctrl-F10 in a menu while a macro is recorded.

use crate::doc::El;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn c(x: char) -> Input {
    Input::Char(x)
}
fn f(x: F) -> Input {
    Input::Func(x)
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn first_line(wp: &Wp) -> String {
    screen(wp).lines().next().unwrap_or_default().to_string()
}

fn last_line(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or_default().to_string()
}

fn fresh() -> Wp {
    crate::dlg::set(false);
    crate::dlg::set_extras(false);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp.cwd = std::env::temp_dir();
    wp
}

fn typed(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(if ch == '\n' { f(F::Enter) } else { c(ch) });
    }
}

fn press(wp: &mut Wp, keys: &[Input]) {
    for k in keys {
        wp.input(k.clone());
    }
}

/// The document: characters, codes in brackets.
fn text(wp: &Wp) -> String {
    wp.ed_ref()
        .doc
        .els
        .iter()
        .map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(c) => crate::reveal::code_text(c),
        })
        .collect()
}

fn with_text(s: &str) -> Wp {
    let mut wp = fresh();
    typed(&mut wp, s);
    press(&mut wp, &[f(F::Home), f(F::Home), f(F::Up)]);
    wp
}

// ------------------------------------------------------------ 1 Replace

/// F2 at an empty "Replace with:" replaces with nothing (2.0.10 and the
/// real 5.1), with and without confirming, and in the extended replace.
#[test]
fn replace_with_nothing_deletes_each_occurrence() {
    // plain
    let mut wp = with_text("Hello world. Hello world.");
    press(&mut wp, &[f(F::Replace), c('n')]);
    typed(&mut wp, "world");
    wp.input(f(F::SearchFwd));
    assert!(last_line(&wp).starts_with("Replace with:"), "{}", last_line(&wp));
    wp.input(f(F::SearchFwd));
    assert_eq!(text(&wp), "Hello . Hello .");
    assert!(!wp.has_screens());
    // with confirm: Y at each
    let mut wp = with_text("Hello world. Hello world.");
    press(&mut wp, &[f(F::Replace), c('y')]);
    typed(&mut wp, "world");
    press(&mut wp, &[f(F::SearchFwd), f(F::SearchFwd)]);
    assert!(last_line(&wp).contains("Confirm"), "{}", last_line(&wp));
    press(&mut wp, &[c('y'), c('y')]);
    assert_eq!(text(&wp), "Hello . Hello .");
    assert!(!wp.has_screens());
    // Esc at the empty Replace with: the same (Enter there is a [HRt])
    let mut wp = with_text("Hello world. Hello world.");
    press(&mut wp, &[f(F::Replace), c('n')]);
    typed(&mut wp, "world");
    press(&mut wp, &[f(F::SearchFwd), f(F::Esc)]);
    assert_eq!(text(&wp), "Hello . Hello .");
    // extended (Home, Alt-F2)
    let mut wp = with_text("Hello world. Hello world.");
    press(&mut wp, &[f(F::Home), f(F::Replace), c('n')]);
    typed(&mut wp, "world");
    wp.input(f(F::SearchFwd));
    assert!(last_line(&wp).starts_with("Replace with:"), "{}", last_line(&wp));
    wp.input(f(F::SearchFwd));
    assert_eq!(text(&wp), "Hello . Hello .");
    assert!(!wp.has_screens());
}

/// F2 or Shift-F2 again at an empty search prompt still leaves it (the
/// rule of this round), and the search at the Srch prompt of Replace too.
#[test]
fn f2_at_an_empty_search_prompt_still_leaves() {
    for (open, again) in [(F::SearchFwd, F::SearchFwd), (F::SearchFwd, F::SearchBack), (F::SearchBack, F::SearchBack), (F::SearchBack, F::SearchFwd)] {
        let mut wp = with_text("Hello world.");
        wp.input(f(open));
        assert!(last_line(&wp).contains("Srch:"), "{}", last_line(&wp));
        wp.input(f(again));
        assert!(!wp.has_screens(), "{open:?} {again:?}: {}", last_line(&wp));
        assert_eq!(text(&wp), "Hello world.");
    }
    // extended search
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::Home), f(F::SearchFwd)]);
    assert!(last_line(&wp).contains("srch:"), "{}", last_line(&wp));
    wp.input(f(F::SearchFwd));
    assert!(!wp.has_screens(), "{}", last_line(&wp));
    // the Srch prompt of Replace: F2 at nothing leaves, nothing changes
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::Replace), c('n'), f(F::SearchFwd)]);
    assert!(!wp.has_screens(), "{}", last_line(&wp));
    assert_eq!(text(&wp), "Hello world.");
}

// ------------------------------------------------------------ 2 wheel

/// The mouse wheel in a 5.1 menu that has nothing to scroll does nothing
/// (2.0.10): the menu stays, no code goes in, the cursor stays.
#[test]
fn the_wheel_leaves_no_menu_and_puts_in_no_code() {
    let paths: [&[Input]; 6] = [&[f(F::Format)], &[f(F::Format), c('1')], &[f(F::Font)], &[f(F::Graphics), c('7'), c('1')], &[f(F::Graphics), c('3'), c('4')], &[f(F::Graphics), c('5'), c('1')]];
    for path in paths {
        for notch in [-1, 1] {
            let mut wp = with_text("Hello world.\nLine two.\nLine three.");
            crate::dlg::set_extras(true);
            wp.input(f(F::Down));
            let (doc, at) = (text(&wp), wp.ed_ref().cursor);
            press(&mut wp, path);
            let (n, top) = (wp.screens.len(), screen(&wp));
            wp.mouse(crate::ui::MouseKind::Wheel(notch), 10, 10);
            assert_eq!((wp.screens.len(), screen(&wp)), (n, top), "{path:?} {notch}");
            assert_eq!((text(&wp), wp.ed_ref().cursor), (doc.clone(), at), "{path:?} {notch}");
            // (a key still leaves as before)
            wp.input(f(F::Cancel));
        }
    }
    crate::dlg::set_extras(false);
    // in the document the wheel still moves the cursor
    let mut wp = with_text("1\n2\n3\n4\n5\n6\n7");
    wp.mouse(crate::ui::MouseKind::Wheel(-1), 10, 10);
    assert!(wp.ed_ref().cursor > 0);
}

/// A list that scrolls still scrolls with the wheel: each notch is three
/// times Down or Up (as 2.0.10), which moves the bar and, past the last
/// row, the view.  A list of files the test makes (List Files), so that
/// the fonts installed do not matter.
#[test]
fn the_wheel_still_scrolls_a_list() {
    let dir = std::env::temp_dir().join(format!("bsw51-fa-wheel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for k in 0..60 {
        std::fs::write(dir.join(format!("w{k:02}.txt")), "x").unwrap();
    }
    let mut wp = with_text("Hello");
    wp.cwd = dir.clone();
    wp.input(f(F::List));
    typed(&mut wp, &dir.display().to_string());
    wp.input(f(F::Enter));
    let at = |wp: &Wp| wp.last_list.as_ref().map(|l| l.2.clone()).unwrap_or_default();
    let (n, before, first) = (wp.screens.len(), screen(&wp), at(&wp));
    assert!(n > 0 && before.contains("w00.txt"), "{before}");
    // one notch down: the bar moves, the list stays
    wp.mouse(crate::ui::MouseKind::Wheel(-1), 10, 10);
    assert_eq!(wp.screens.len(), n);
    assert_ne!(at(&wp), first, "the bar should move");
    // more notches: the view moves too
    for _ in 0..12 {
        wp.mouse(crate::ui::MouseKind::Wheel(-1), 10, 10);
    }
    assert_eq!(wp.screens.len(), n);
    assert_ne!(screen(&wp), before, "the list should move");
    // and back up to the top
    for _ in 0..30 {
        wp.mouse(crate::ui::MouseKind::Wheel(1), 10, 10);
    }
    assert_eq!((wp.screens.len(), at(&wp)), (n, first));
    wp.input(f(F::Cancel));
    assert_eq!(text(&wp), "Hello");
    let _ = std::fs::remove_dir_all(&dir);
    // the Base Font list: the bar moves (a cell of another colour), down
    // or up, wherever the installed fonts put it
    let shown = |wp: &Wp| {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.iter().map(|c| (c.ch, c.bg == wp.theme.normal.bg)).collect::<Vec<_>>()
    };
    let mut wp = with_text("Hello");
    press(&mut wp, &[f(F::Font), c('4')]);
    let names = screen(&wp).lines().skip(2).take_while(|l| !l.trim().is_empty()).count();
    let (n, before) = (wp.screens.len(), shown(&wp));
    wp.mouse(crate::ui::MouseKind::Wheel(-1), 10, 10);
    let down = shown(&wp);
    wp.mouse(crate::ui::MouseKind::Wheel(1), 10, 10);
    wp.mouse(crate::ui::MouseKind::Wheel(1), 10, 10);
    assert_eq!(wp.screens.len(), n);
    if names > 1 {
        assert!(down != before || shown(&wp) != down, "the bar should move in the Base Font list");
    }
    assert_eq!(text(&wp), "Hello");
}

// ------------------------------------------------------------ 3 strays

/// The border screens (this program's own): a stray key changes nothing
/// and the screen stays, as before this round; F7 still puts the border in.
#[test]
fn a_stray_key_in_a_border_screen_puts_in_nothing() {
    let strays = [f(F::Up), f(F::Down), f(F::Left), c('q'), c(';'), f(F::Move), f(F::Bold), f(F::Home)];
    let opens: [&[Input]; 3] = [&[f(F::Graphics), c('7'), c('1')], &[f(F::Graphics), c('7'), c('2')], &[f(F::Graphics), c('7'), c('3')]];
    for open in opens {
        for x in &strays {
            let mut wp = with_text("Hello world.");
            crate::dlg::set_extras(true);
            press(&mut wp, open);
            let top = first_line(&wp);
            assert!(wp.has_screens() && top.contains("Border"), "{open:?}: {top}");
            wp.input(x.clone());
            assert_eq!(text(&wp), "Hello world.", "{open:?} {x:?}");
            assert_eq!(first_line(&wp), top, "{open:?} {x:?}");
        }
    }
    let mut wp = with_text("Hello world.");
    crate::dlg::set_extras(true);
    press(&mut wp, &[f(F::Graphics), c('7'), c('1'), f(F::Up), f(F::Exit)]);
    assert!(text(&wp).contains("[Para Border"), "{}", text(&wp));
    // Shift-F8, Page, B: Page Borders
    let mut wp = with_text("Hello world.");
    crate::dlg::set_extras(true);
    press(&mut wp, &[f(F::Format), c('2'), c('b')]);
    assert!(first_line(&wp).contains("Border"), "{}", first_line(&wp));
    wp.input(f(F::Down));
    assert_eq!(text(&wp), "Hello world.");
    assert!(first_line(&wp).contains("Border"));
    crate::dlg::set_extras(false);
}

/// The real 5.1 screens where a stray key leaves as Space and puts the
/// code in (measured on the real 5.1: a letter, an arrow and Ctrl-F4 on
/// Figure Options put [Fig Opt] in; a letter and an arrow on the
/// Horizontal Line put [HLine] in).
#[test]
fn a_stray_key_on_a_real_51_options_screen_accepts_as_measured() {
    for x in [c('q'), f(F::Up), f(F::Move)] {
        let mut wp = with_text("Hello world.");
        press(&mut wp, &[f(F::Graphics), c('1'), c('4')]);
        assert!(first_line(&wp).starts_with("Options: Figure"), "{}", first_line(&wp));
        wp.input(x.clone());
        assert!(!wp.has_screens(), "{x:?}");
        assert!(text(&wp).contains("[Fig Opt"), "{x:?}: {}", text(&wp));
    }
    for x in [c('q'), f(F::Up)] {
        let mut wp = with_text("Hello world.");
        press(&mut wp, &[f(F::Graphics), c('5'), c('1')]);
        assert!(first_line(&wp).starts_with("Graphics: Horizontal Line"), "{}", first_line(&wp));
        wp.input(x.clone());
        assert!(!wp.has_screens(), "{x:?}");
        assert!(text(&wp).contains("[HLine"), "{x:?}: {}", text(&wp));
    }
}

/// Paragraph Number Definition: the letters marked on it choose (L the
/// Legal numbering), a letter that is no choice leaves for the Shift-F5
/// menu as Space does (measured).
#[test]
fn par_num_def_letters_choose_and_a_stray_letter_leaves() {
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::DateOutline), c('6')]);
    assert!(first_line(&wp).starts_with("Paragraph Number Definition"), "{}", first_line(&wp));
    wp.input(c('l'));
    assert!(first_line(&wp).starts_with("Paragraph Number Definition"), "L chooses: {}", first_line(&wp));
    wp.input(c('q'));
    assert!(last_line(&wp).contains("Date Text"), "{}", last_line(&wp));
    assert!(text(&wp).contains("[Par Num Def"), "{}", text(&wp));
}

// ------------------------------------------------------------ 4 caret

/// Margins: Home in the Left field, Enter, then Backspace in the Right
/// field removes its last character and typing goes at the end (2.0.10).
#[test]
fn backspace_in_the_next_field_after_home_edits_at_its_end() {
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::Format), c('1'), c('7'), f(F::Home), f(F::Enter), f(F::Backspace), c('.'), c('5'), f(F::Enter)]);
    wp.input(f(F::Exit));
    assert!(text(&wp).contains("[L/R Mar:1\",1.5\"]"), "{}", text(&wp));
    // Left in the first field, Enter, then typing in the second: a new value
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::Format), c('1'), c('7'), f(F::Left), f(F::Enter), c('2'), f(F::Enter)]);
    wp.input(f(F::Exit));
    assert!(text(&wp).contains("[L/R Mar:1\",2\"]"), "{}", text(&wp));
    // Home, then Cancel; the field opened again: Backspace at its end
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::Format), c('1'), c('7'), f(F::Home), f(F::Cancel), c('7'), f(F::Backspace), f(F::Backspace), c('2'), f(F::Enter), f(F::Enter)]);
    wp.input(f(F::Exit));
    assert!(text(&wp).contains("[L/R Mar:2\",1\"]"), "{}", text(&wp));
    // Home, then F7 back to the menu; another field: Backspace at its end
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::Format), c('1'), c('7'), f(F::Home), f(F::Exit), c('7'), f(F::Enter), f(F::Backspace), f(F::Backspace), c('3'), f(F::Enter)]);
    wp.input(f(F::Exit));
    assert!(text(&wp).contains("[L/R Mar:1\",3\"]"), "{}", text(&wp));
}

/// The cursor in the field still moves where it was asked to (the round's
/// change stays): Home, Del takes the first character, typing goes in front.
#[test]
fn the_cursor_in_a_field_still_moves() {
    let mut wp = with_text("Hello world.");
    press(&mut wp, &[f(F::Format), c('1'), c('7'), f(F::Home), f(F::Del), c('2'), f(F::Enter), f(F::Enter)]);
    wp.input(f(F::Exit));
    assert!(text(&wp).contains("[L/R Mar:2\",1\"]"), "{}", text(&wp));
}

// ------------------------------------------------------------ 5 gline

/// Graphics Line with the 6.x choices: 8 or P opens Spacing with its
/// value, not a single space.
#[test]
fn graphics_line_spacing_shows_its_value() {
    for k in ['8', 'p'] {
        let mut wp = with_text("Hello");
        crate::dlg::set_extras(true);
        press(&mut wp, &[f(F::Graphics), c('5'), c('1'), c(k)]);
        let l = last_line(&wp);
        crate::dlg::set_extras(false);
        assert!(l.contains("Spacing"), "{k}: {l}");
        let v = l.split_once(':').map(|x| x.1).unwrap_or_default();
        assert!(!v.trim().is_empty() && !v.ends_with("  "), "{k}: [{l}]");
        assert!(first_line(&wp).starts_with("Graphics: Horizontal Line"), "{k}: {}", first_line(&wp));
    }
}

// ------------------------------------------------------------ 6 macros

fn macro_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51_r211fa_{tag}_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn play(wp: &mut Wp, name: &str) {
    wp.input(f(F::Macro));
    typed(wp, name);
    wp.input(f(F::Enter));
    for _ in 0..100_000 {
        if !crate::wpm::step(wp) {
            break;
        }
    }
}

fn record(wp: &mut Wp, name: &str) {
    wp.input(f(F::MacroDefine));
    typed(wp, name);
    wp.input(f(F::Enter));
    assert!(last_line(wp).starts_with("Description"), "{}", last_line(wp));
    wp.input(f(F::Enter));
    assert!(wp.recording.is_some());
}

/// Ctrl-F10 in a menu while recording ends the recording and the menu
/// stays (measured on the real 5.1); played back, the macro opens the menu
/// and a later key leaves it, as the real 5.1 does.
#[test]
fn ctrl_f10_in_a_menu_ends_the_recording() {
    let dir = macro_dir("cf10");
    let mut wp = with_text("Hello");
    wp.macro_dirs = vec![dir.clone()];
    record(&mut wp, "fat");
    press(&mut wp, &[c('a'), f(F::Format)]);
    assert!(first_line(&wp).starts_with("Format"));
    wp.input(f(F::MacroDefine));
    assert!(wp.recording.is_none(), "the recording ends");
    assert!(first_line(&wp).starts_with("Format"), "the menu stays: {}", first_line(&wp));
    wp.input(c('Q'));
    assert!(!wp.has_screens());
    assert_eq!(text(&wp), "aHello");
    assert!(dir.join("FAT.WPM").exists());
    play(&mut wp, "fat");
    assert!(first_line(&wp).starts_with("Format"), "{}", first_line(&wp));
    wp.input(c('W'));
    assert!(!wp.has_screens());
    assert_eq!(text(&wp), "aaHello");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A recording that presses a stray key in a menu replays to the same
/// state (measured on the real 5.1: the key leaves the menu there too).
#[test]
fn a_stray_key_recorded_in_a_menu_replays_the_same() {
    let dir = macro_dir("stray");
    let strays = [c('q'), c(' '), f(F::Up), f(F::Move), f(F::Format), f(F::Home)];
    for (k, x) in strays.iter().enumerate() {
        let mut wp = with_text("Hello");
        wp.macro_dirs = vec![dir.clone()];
        let name = format!("st{k}");
        record(&mut wp, &name);
        press(&mut wp, &[c('a'), f(F::Format), x.clone(), c('b')]);
        wp.input(f(F::MacroDefine));
        assert!(wp.recording.is_none());
        let (doc, at, open) = (text(&wp), wp.ed_ref().cursor, wp.screens.len());
        assert_eq!(open, 0, "{x:?}: {}", screen(&wp));
        // played on the same text from the same place
        let mut w2 = with_text("Hello");
        w2.macro_dirs = vec![dir.clone()];
        play(&mut w2, &name);
        assert_eq!((text(&w2), w2.ed_ref().cursor, w2.screens.len()), (doc.clone(), at, 0), "{x:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------------ 7

/// Home, Home, Up in a menu: Home leaves it (as the real 5.1, measured at
/// Shift-F8) and the rest moves in the document.
#[test]
fn home_home_up_in_a_menu() {
    let mut wp = with_text("one\ntwo\nthree");
    press(&mut wp, &[f(F::Home), f(F::Home), f(F::Down)]);
    let end = wp.ed_ref().cursor;
    press(&mut wp, &[f(F::Format), f(F::Home)]);
    assert!(!wp.has_screens(), "{}", first_line(&wp));
    assert_eq!(text(&wp), "one[HRt]two[HRt]three");
    press(&mut wp, &[f(F::Home), f(F::Up)]);
    assert!(wp.ed_ref().cursor < end);
}

/// The 6.2 interface: none of this changes a box (a stray key and the
/// wheel leave no box).
#[test]
fn the_62_interface_is_untouched() {
    let mut wp = fresh();
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    typed(&mut wp, "Hello");
    wp.input(f(F::Format));
    let n = wp.screens.len();
    assert!(n > 0);
    wp.mouse(crate::ui::MouseKind::Wheel(-1), 10, 10);
    wp.input(c('q'));
    assert!(wp.has_screens());
    assert_eq!(text(&wp), "Hello");
    crate::dlg::set(false);
}


/// An Alt-letter in a 5.1 menu plays its macro, whose keys go to the menu
/// (measured: a macro that types k, played in Format, leaves the menu and
/// types nothing); without such a macro the error, and the menu stays.
#[test]
fn an_alt_letter_in_a_menu_plays_its_macro_there() {
    let dir = macro_dir("alt");
    let mut wp = with_text("Hello");
    wp.macro_dirs = vec![dir.clone()];
    wp.input(f(F::MacroDefine));
    wp.input(f(F::AltLetter('b')));
    assert!(last_line(&wp).starts_with("Description"), "{}", last_line(&wp));
    wp.input(f(F::Enter));
    press(&mut wp, &[c('k'), f(F::MacroDefine)]);
    assert!(wp.recording.is_none() && dir.join("ALTB.WPM").exists());
    assert_eq!(text(&wp), "kHello");
    wp.input(f(F::Format));
    wp.input(f(F::AltLetter('b')));
    for _ in 0..100_000 {
        if !crate::wpm::step(&mut wp) {
            break;
        }
    }
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert_eq!(text(&wp), "kHello");
    // no such macro: the error, the menu stays
    wp.input(f(F::Format));
    wp.input(f(F::AltLetter('z')));
    assert!(wp.has_screens() && first_line(&wp).starts_with("Format"), "{}", first_line(&wp));
    assert!(wp.message.as_deref().is_some_and(|m| m.contains("ALTZ.WPM")), "{:?}", wp.message);
    wp.input(c('Z'));
    assert!(!wp.has_screens());
    assert_eq!(text(&wp), "kHello");
    // in the document an Alt-letter plays it as before
    wp.input(f(F::AltLetter('b')));
    for _ in 0..100_000 {
        if !crate::wpm::step(&mut wp) {
            break;
        }
    }
    assert_eq!(text(&wp), "kkHello");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The number screens from 6.x (Shift-F8, Page, Page Numbering, Chapter
/// Number): a stray key changes nothing and the screen stays.
#[test]
fn a_stray_key_on_a_number_screen_of_6x_puts_in_nothing() {
    for x in [f(F::Up), c('q'), f(F::Move)] {
        let mut wp = with_text("Hello");
        crate::dlg::set_extras(true);
        press(&mut wp, &[f(F::Format), c('2'), c('6'), c('c')]);
        let top = first_line(&wp);
        assert!(top.contains("Chapter Number"), "{top}");
        wp.input(x.clone());
        crate::dlg::set_extras(false);
        assert_eq!(first_line(&wp), top, "{x:?}");
        assert_eq!(text(&wp), "Hello", "{x:?}");
    }
}

/// F2, F2 at an empty search prompt recorded in a macro: played back, the
/// prompt is left as well and no screen stays open (a playing macro keeps
/// the older rule: the empty search finds nothing and the macro ends there,
/// which old looping macros rely on; the real 5.1 goes on with the macro).
#[test]
fn an_empty_search_recorded_replays_without_a_prompt_left_open() {
    let dir = macro_dir("srch");
    let mut wp = with_text("Hello");
    wp.macro_dirs = vec![dir.clone()];
    record(&mut wp, "fas");
    press(&mut wp, &[f(F::SearchFwd), f(F::SearchFwd), f(F::MacroDefine)]);
    let (doc, at) = (text(&wp), wp.ed_ref().cursor);
    assert_eq!((doc.as_str(), wp.screens.len()), ("Hello", 0));
    let mut w2 = with_text("Hello");
    w2.macro_dirs = vec![dir.clone()];
    play(&mut w2, "fas");
    assert_eq!((text(&w2), w2.ed_ref().cursor, w2.screens.len()), (doc, at, 0));
    let _ = std::fs::remove_dir_all(&dir);
}
