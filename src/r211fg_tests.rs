//! Round 2.0.11, helper FG: fixes after the second review of the start-up
//! code: a relative name on the command line of a windowed start, and a
//! silent run whose 5.1 keystroke macro ends inside a header.

use crate::batch::{self, Opts};
use crate::keys::{Func as F, Input};
use crate::ui::Wp;
use std::path::{Path, PathBuf};

fn c(x: char) -> Input {
    Input::Char(x)
}
fn f(x: F) -> Input {
    Input::Func(x)
}

/// A folder of its own in the temp directory (process and thread in its name).
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51_fg_{name}_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn wp_in(dir: &Path, boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if boxes { "62" } else { "51" }.into();
    wp.cwd = dir.to_path_buf();
    wp.macro_dirs = vec![dir.to_path_buf()];
    wp
}

fn sample(dir: &Path, name: &str, text: &str) -> PathBuf {
    let p = dir.join(name);
    crate::fileio::save(&p, &crate::doc::Document::from_text(text)).unwrap();
    p
}

/// A 5.1 keystroke macro.
fn wpm(dir: &Path, name: &str, keys: &[Input]) {
    let words: Vec<u16> = keys.iter().map(|k| crate::wpm::input_word(k).unwrap()).collect();
    std::fs::write(dir.join(format!("{name}.WPM")), crate::wpm::encode_wpm("fg", &words)).unwrap();
}

fn typed(s: &str) -> Vec<Input> {
    s.chars().map(c).collect()
}

fn text_of(p: &Path) -> String {
    let d = crate::fileio::load(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    d.plain_text(0, d.len())
}

// ------------------------------------- 1: a relative name with the window

/// The three folders of a test: the Documents folder (Location of Files,
/// `wp.cwd` after `Settings::apply`) and the folder the program was
/// started in, both under `root`.
fn folders(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root = scratch(tag);
    let (docs, here) = (root.join("docs"), root.join("here"));
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::create_dir_all(&here).unwrap();
    std::fs::write(docs.join("both.txt"), "DOCS BOTH").unwrap();
    std::fs::write(here.join("both.txt"), "HERE BOTH").unwrap();
    std::fs::write(docs.join("docsonly.txt"), "DOCS ONLY").unwrap();
    std::fs::write(here.join("hereonly.txt"), "HERE ONLY").unwrap();
    std::fs::write(root.join("up.txt"), "UP").unwrap();
    (root, docs, here)
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// A windowed start: a relative name is the start folder's when it is
/// there, else the Documents folder's (as 2.0.10), also where it exists
/// nowhere; every file argument the same; absolute names as given.
#[test]
fn fg_window_relative_names() {
    let (root, docs, here) = folders("win");
    let abs = root.join("abs.txt");
    let mut wp = wp_in(&docs, false);
    let mut files = names(&["both.txt", "docsonly.txt", "new.txt", "hereonly.txt", &abs.display().to_string(), &format!("..{}up.txt", std::path::MAIN_SEPARATOR), &format!("..{}nothere.txt", std::path::MAIN_SEPARATOR)]);
    let mut o = Opts::default();
    batch::start_paths(&mut wp, &here, &mut files, &mut o);
    let got: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    assert_eq!(got[0], here.join("both.txt"));
    assert_eq!(got[1], docs.join("docsonly.txt"));
    assert_eq!(got[2], docs.join("new.txt"));
    assert_eq!(got[3], here.join("hereonly.txt"));
    assert_eq!(got[4], abs);
    // (`..`: from the start folder when it is there, else from Documents)
    assert_eq!(got[5], here.join("..").join("up.txt"));
    assert_eq!(std::fs::read_to_string(&got[5]).unwrap(), "UP");
    assert_eq!(got[6], docs.join("..").join("nothere.txt"));
    // the window stays in the Documents folder
    assert_eq!(wp.cwd, docs);
    assert_eq!(o, Opts::default());
    let _ = std::fs::remove_dir_all(&root);
}

/// `/silent` or `/saveto…` (with or without the window): every relative
/// name is the start folder's, as before; one only in Documents is not
/// found (exit code 2, nothing written).
#[test]
fn fg_silent_and_saveto_names_stay_in_the_start_folder() {
    let (root, docs, here) = folders("sil");
    for silent in [true, false] {
        let mut wp = wp_in(&docs, false);
        let mut files = names(&["both.txt", "docsonly.txt"]);
        let mut o = Opts { silent, save_to: if silent { None } else { batch::format_named("docx") }, ..Opts::default() };
        if silent {
            o.save_to = batch::format_named("txt");
        }
        batch::start_paths(&mut wp, &here, &mut files, &mut o);
        assert_eq!(PathBuf::from(&files[0]), here.join("both.txt"));
        assert_eq!(PathBuf::from(&files[1]), here.join("docsonly.txt"));
        assert_eq!(wp.cwd, if silent { here.clone() } else { docs.clone() });
    }
    // /silent alone (a macro): the same
    let mut wp = wp_in(&docs, false);
    let mut files = names(&["docsonly.txt"]);
    let mut o = Opts { silent: true, ..Opts::default() };
    batch::start_paths(&mut wp, &here, &mut files, &mut o);
    assert_eq!(PathBuf::from(&files[0]), here.join("docsonly.txt"));
    // and the run: not found, nothing written
    let mut wp = wp_in(&docs, false);
    let mut files = names(&["docsonly.txt"]);
    let mut o = Opts { silent: true, save_to: batch::format_named("txt"), ..Opts::default() };
    batch::start_paths(&mut wp, &here, &mut files, &mut o);
    let _ = batch::said();
    assert_eq!(batch::run_silent(&mut wp, &files, None, &o), 2, "{:?}", batch::said());
    assert!(!docs.join("docsonly.txt.txt").exists() && !here.join("docsonly.txt.txt").exists());
    let _ = std::fs::remove_dir_all(&root);
}

/// A windowed start with a name that is a FOLDER of the start folder
/// (`bsw51 letters`): not taken as a file found there: the name goes to
/// the Documents folder as in 2.0.10; a file of that name is still found.
#[test]
fn fg_window_name_of_a_folder_in_the_start_folder() {
    let (root, docs, here) = folders("dir");
    std::fs::create_dir_all(here.join("letters")).unwrap();
    let mut wp = wp_in(&docs, false);
    let mut files = names(&["letters", "hereonly.txt"]);
    let mut o = Opts::default();
    batch::start_paths(&mut wp, &here, &mut files, &mut o);
    assert_eq!(PathBuf::from(&files[0]), docs.join("letters"));
    assert_eq!(PathBuf::from(&files[1]), here.join("hereonly.txt"));
    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------- 2: a 5.1 macro ends in a header or note

fn sub_macros(dir: &Path) {
    // Shift-F8 2 3 1 2: Format, Page, Headers, Header A, Every Page
    wpm(dir, "HEAD51", &[vec![f(F::Format), c('2'), c('3'), c('1'), c('2')], typed("HEADTEXT")].concat());
    // Shift-F8 2 4 2 2: Footer B, Every Page
    wpm(dir, "FOOTB51", &[vec![f(F::Format), c('2'), c('4'), c('2'), c('2')], typed("FOOTTEXT")].concat());
    // Ctrl-F7 1 1: Footnote, Create
    wpm(dir, "NOTE51", &[vec![f(F::Footnote), c('1'), c('1')], typed("NOTETEXT")].concat());
    // Ctrl-F7 2 1: Endnote, Create
    wpm(dir, "ENDN51", &[vec![f(F::Footnote), c('2'), c('1')], typed("ENDTEXT")].concat());
    // Alt-F8 3 1 MINE Enter 4: Styles, Create, Name, Codes (F7 there:
    // the style's menu, the Styles list, the document)
    wpm(dir, "STYLE51", &[vec![f(F::Style), c('3'), c('1')], typed("MINE"), vec![f(F::Enter), c('4')], typed("STYLETEXT")].concat());
    // only a menu left open
    wpm(dir, "MENU51", &[c('M'), f(F::Format)]);
    // a header, and in it the macro opens Format itself
    wpm(dir, "HEADMENU", &[vec![f(F::Format), c('2'), c('3'), c('1'), c('2')], typed("HEADTEXT"), vec![f(F::Format)]].concat());
}

/// 5.1 keystroke macros ending in Header A, Footer B, a footnote, an
/// endnote and a style's codes: closed as F7, the Format menus under a
/// header left as F7 leaves them, both documents written whole.
#[test]
fn fg_51_macro_ending_in_a_sub_editor_saves() {
    let dir = scratch("sub");
    sample(&dir, "one.bsw", "BODYTEXT");
    sample(&dir, "two.bsw", "SECOND");
    sub_macros(&dir);
    for (mac, word) in [("HEAD51", "HEADTEXT"), ("FOOTB51", "FOOTTEXT"), ("NOTE51", "NOTETEXT"), ("ENDN51", "ENDTEXT"), ("STYLE51", "STYLETEXT")] {
        for n in ["one.bsw.bsw", "two.bsw.bsw"] {
            let _ = std::fs::remove_file(dir.join(n));
        }
        let mut wp = wp_in(&dir, false);
        let o = Opts { silent: true, save_to: batch::format_named("bsw"), ..Opts::default() };
        let _ = batch::said();
        let code = batch::run_silent(&mut wp, &names(&["one.bsw", "two.bsw"]), Some(mac.into()), &o);
        let said = batch::said();
        assert_eq!(code, 0, "{mac}: {said:?}");
        for (n, body, other) in [("one.bsw.bsw", "BODYTEXT", "SECOND"), ("two.bsw.bsw", "SECOND", "BODYTEXT")] {
            let t = std::fs::read_to_string(dir.join(n)).unwrap();
            assert!(t.contains(body), "{mac} {n}: {t}");
            assert_eq!(t.matches(word).count(), 1, "{mac} {n}: {t}");
            assert!(!t.contains(other), "{mac} {n}: {t}");
            // (the body is the document's, not the header's or note's)
            assert_eq!(text_of(&dir.join(n)).trim(), body, "{mac} {n}");
        }
        assert!(wp.screens.is_empty(), "{mac}");
        if mac == "STYLE51" {
            let d = crate::fileio::load(&dir.join("two.bsw.bsw")).unwrap();
            assert!(format!("{:?}", d.styles).contains("MINE"), "{:?}", d.styles);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A macro that ends in a menu it opened itself (on the document, or over
/// a header it is in): not finished, exit code 4, nothing written; the
/// Exit of the run never reaches that menu.
#[test]
fn fg_51_macro_ending_in_its_own_menu_is_code_4() {
    let dir = scratch("menu");
    sample(&dir, "one.bsw", "BODYTEXT");
    sample(&dir, "two.bsw", "SECOND");
    sub_macros(&dir);
    for mac in ["MENU51", "HEADMENU"] {
        let mut wp = wp_in(&dir, false);
        let o = Opts { silent: true, save_to: batch::format_named("bsw"), ..Opts::default() };
        let _ = batch::said();
        let code = batch::run_silent(&mut wp, &names(&["one.bsw", "two.bsw"]), Some(mac.into()), &o);
        let said = batch::said();
        assert_eq!(code, 4, "{mac}: {said:?}");
        assert!(said.iter().filter(|l| l.contains("nobody can answer")).count() == 2, "{mac}: {said:?}");
        assert!(!dir.join("one.bsw.bsw").exists() && !dir.join("two.bsw.bsw").exists(), "{mac}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the window does with F7 there is what the run did: the header of
/// HEAD51 closed with F7, F7 again (Format: Page) back to the document,
/// the same document as the silent run wrote.
#[test]
fn fg_51_header_as_f7_in_the_window() {
    let dir = scratch("f7");
    let p = sample(&dir, "one.bsw", "BODYTEXT");
    sub_macros(&dir);
    let mut wp = wp_in(&dir, false);
    wp.retrieve(&p);
    for k in [vec![f(F::Format), c('2'), c('3'), c('1'), c('2')], typed("HEADTEXT")].concat() {
        wp.input(k);
    }
    wp.input(f(F::Exit));
    assert!(matches!(wp.screens.last().map(|s| s.kind()), Some(crate::ui::ScreenKind::Menu(_))));
    wp.input(f(F::Exit));
    assert!(wp.screens.is_empty());
    let window = format!("{:?}", wp.ed_ref().doc.els);
    let mut wp = wp_in(&dir, false);
    let o = Opts { silent: true, save_to: batch::format_named("bsw"), out: Some(dir.join("o.bsw")), ..Opts::default() };
    let _ = batch::said();
    assert_eq!(batch::run_silent(&mut wp, &names(&["one.bsw"]), Some("HEAD51".into()), &o), 0, "{:?}", batch::said());
    let silent = crate::fileio::load(&dir.join("o.bsw")).unwrap();
    assert_eq!(format!("{:?}", silent.els), window);
    let _ = std::fs::remove_dir_all(&dir);
}


/// The macros above as files, for a run of the program itself
/// (`FG_MACROS=<folder>`; nothing without it).
#[test]
fn fg_make_macros() {
    if let Ok(d) = std::env::var("FG_MACROS") {
        let d = PathBuf::from(d);
        std::fs::create_dir_all(&d).unwrap();
        sub_macros(&d);
    }
}
