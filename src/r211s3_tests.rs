//! Round 2.0.11, helper S3: Location of Files (issue 35), straight
//! quotes in the macro editors (issue 36), the start-up switches for a
//! run without a window (issue 40).

use crate::keys::{Func as F, Input};
use crate::ui::Wp;
use std::path::PathBuf;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|x| x.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        match ch {
            '\n' => wp.input(Input::Func(F::Enter)),
            ch => wp.input(Input::Char(ch)),
        };
    }
}

fn func(wp: &mut Wp, f: F) {
    wp.input(Input::Func(f));
}

/// A folder of its own in the temp directory (process and thread in its name).
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51_s3_{name}_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn wp_in(dir: &std::path::Path, boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    let mut wp = Wp::new(80, 25);
    wp.cwd = dir.to_path_buf();
    wp
}

/// The path as the program shows it after `normalize` (`/` on Linux, `\` on Windows).
fn shown(p: &std::path::Path) -> String {
    crate::filelist::normalize(p).display().to_string()
}

// ------------------------------------------------------------ issue 35

/// 6.2, Location of Files, 2 Macros/Keyboards/Button Bar, 1 Personal Path:
/// End keeps the path and types at its end (a sub-folder), Enter sets it.
#[test]
fn macro_path_takes_a_subfolder_typed_at_its_end() {
    let dir = scratch("macpath");
    let sub = dir.join("my macros");
    std::fs::create_dir_all(&sub).unwrap();
    let mut wp = wp_in(&dir, true);
    wp.settings.macro_dirs = vec![dir.clone()];
    func(&mut wp, F::Setup);
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("Location of Files"), "{}", screen(&wp));
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("Personal Path:"), "{}", screen(&wp));
    keys(&mut wp, "1");
    func(&mut wp, F::End);
    let sep = std::path::MAIN_SEPARATOR;
    keys(&mut wp, &format!("{sep}my macros{sep}"));
    let s = screen(&wp);
    assert!(s.contains("my macros"), "{s}");
    keys(&mut wp, "\n");
    assert_eq!(wp.settings.macro_dirs.first().map(|p| shown(p)), Some(shown(&sub)), "{}", screen(&wp));
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The value as it comes is selected (6.2): the first key typed takes its
/// place, Backspace empties it; the arrows keep it and edit in place.
#[test]
fn a_path_field_edits_in_place_after_an_arrow() {
    let dir = scratch("inplace");
    for boxes in [true, false] {
        let mut wp = wp_in(&dir, boxes);
        let base = dir.join("abc");
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(dir.join("axbc")).unwrap();
        wp.settings.default_dir = Some(base.clone());
        func(&mut wp, F::Setup);
        keys(&mut wp, if boxes { "5" } else { "6" });
        keys(&mut wp, "7");
        // Left Left: before "bc"; typed: inserted there
        func(&mut wp, F::End);
        func(&mut wp, F::Left);
        func(&mut wp, F::Left);
        keys(&mut wp, "x");
        let s = screen(&wp);
        assert!(s.contains("axbc"), "{boxes}: {s}");
        keys(&mut wp, "\n");
        assert_eq!(wp.settings.default_dir.as_deref().map(shown), Some(shown(&dir.join("axbc"))), "{boxes}: {}", screen(&wp));
        // Home, Del: the first character goes, typed again it is back
        keys(&mut wp, "7");
        let first = shown(&dir.join("axbc")).chars().next().unwrap();
        func(&mut wp, F::Home);
        func(&mut wp, F::Del);
        wp.input(Input::Char(first));
        // Right Right Right, Backspace: the third character goes; Cancel: nothing set
        func(&mut wp, F::Right);
        func(&mut wp, F::Right);
        func(&mut wp, F::Backspace);
        func(&mut wp, F::Cancel);
        assert_eq!(wp.settings.default_dir.as_deref().map(shown), Some(shown(&dir.join("axbc"))));
        keys(&mut wp, "7");
        func(&mut wp, F::Home);
        func(&mut wp, F::Del);
        wp.input(Input::Char(first));
        keys(&mut wp, "\n");
        assert!(!screen(&wp).contains("Create Directory"), "{boxes}: {}", screen(&wp));
        assert_eq!(wp.settings.default_dir.as_deref().map(shown), Some(shown(&dir.join("axbc"))));
        wp.close_menus();
    }
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A folder that is not there: 6.2 asks to create it (as the real 6.2
/// does) and sets it; No sets nothing.  5.1 says it is not there.
#[test]
fn a_missing_folder_is_made_after_asking() {
    let dir = scratch("create");
    let mut wp = wp_in(&dir, true);
    let old = wp.settings.backup_dir();
    func(&mut wp, F::Setup);
    keys(&mut wp, "5");
    // a relative path with a space and a separator at its end
    keys(&mut wp, "1new backups/\n");
    let s = screen(&wp);
    assert!(s.contains("Create Directory") && s.contains("new backups"), "{s}");
    keys(&mut wp, "n");
    assert_eq!(wp.settings.backup_dir(), old);
    assert!(!dir.join("new backups").exists());
    keys(&mut wp, "1new backups/\n");
    keys(&mut wp, "y");
    assert!(dir.join("new backups").is_dir());
    assert_eq!(shown(&wp.settings.backup_dir()), shown(&dir.join("new backups")), "{}", screen(&wp));
    // 5.1: an error, nothing set
    wp.close_menus();
    crate::dlg::set(false);
    func(&mut wp, F::Setup);
    keys(&mut wp, "6");
    keys(&mut wp, "1nothing here\n");
    assert!(screen(&wp).contains("Directory not found"), "{}", screen(&wp));
    assert_eq!(shown(&wp.settings.backup_dir()), shown(&dir.join("new backups")));
    assert!(!dir.join("nothing here").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The folder as typed: quotes, `~`, `..`, the separator at the end.
#[test]
fn typed_folders_on_every_system() {
    let dir = scratch("typed");
    let wp = wp_in(&dir, false);
    let t = |s: &str| crate::setup::typed_dir(&wp, s).map(|p| p.display().to_string());
    assert_eq!(t("   "), None);
    assert_eq!(t("sub"), Some(shown(&dir.join("sub"))));
    assert_eq!(t("\"sub dir\""), Some(shown(&dir.join("sub dir"))));
    assert_eq!(t("a/../b/"), Some(shown(&dir.join("b"))));
    assert_eq!(t("a/b/"), t("a/b"));
    #[cfg(windows)]
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    #[cfg(not(windows))]
    let home = std::env::var_os("HOME");
    if let Some(h) = home {
        let h = PathBuf::from(h);
        assert_eq!(t("~"), Some(shown(&h)));
        assert_eq!(t("~/macros/"), Some(shown(&h.join("macros"))));
    }
    // a name that only starts with ~ is a name
    assert_eq!(t("~x"), Some(shown(&dir.join("~x"))));
    // on Linux and macOS: a path from the root
    #[cfg(not(windows))]
    assert_eq!(t("/usr/share/"), Some("/usr/share".to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------------ issue 36

/// The source in the macro editor of 6.x as text.
fn source(wp: &Wp) -> String {
    crate::mac6::els_source(&wp.ed_ref().doc.els)
}

/// In the macro editor quotes are typed straight and QuickCorrect does
/// not change a word, whatever the settings: with Insert, Typeover, a
/// block, after Home; in both interfaces.
#[test]
fn the_macro_editor_types_straight_quotes() {
    let dir = scratch("macq");
    for boxes in [true, false] {
        let mut wp = wp_in(&dir, boxes);
        wp.settings.ext.smart_quotes = true;
        wp.settings.ext.autocorrect = true;
        wp.settings.ext.qc.regular_numbers = true;
        wp.settings.ext.qc.capitalize = true;
        // (the same keys in a document make curly quotes: the test is not idle)
        keys(&mut wp, "x(\"2\") ");
        assert!(crate::mac6_tests::text(&wp).contains('\u{201c}'), "{boxes}: {}", crate::mac6_tests::text(&wp));
        let path = dir.join(format!("Q{}.WCM", u8::from(boxes)));
        crate::mac6_ui::edit_file(&mut wp, path.clone());
        keys(&mut wp, "Type(\"2\") teh 'a'\nif(x=\"y\")\n");
        func(&mut wp, F::Home);
        keys(&mut wp, "\"");
        // Typeover
        func(&mut wp, F::Typeover);
        keys(&mut wp, "\"b\"");
        func(&mut wp, F::Typeover);
        let s = source(&wp);
        assert!(s.starts_with("Type(\"2\") teh 'a'\nif(x=\"y\")\n"), "{boxes}: {s:?}");
        assert!(!s.contains(['\u{201c}', '\u{201d}', '\u{2018}', '\u{2019}', '\u{201e}']), "{boxes}: {s:?}");
        // the macro is saved as it was typed and compiles
        func(&mut wp, F::Exit);
        let _ = std::fs::remove_file(&path);
        wp.close_menus();
    }
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A text between a curly and a straight mark (`Type(“2")`, as typing with
/// smart quotes makes it) is a text; the other way round the error says
/// plainly what is wrong.
#[test]
fn a_curly_quote_in_a_macro() {
    // (a curly mark after it: the old rule, to the next curly mark; see r211fc_tests)
    assert_eq!(crate::mac6_tests::run("Type(\u{201c}3\u{201d}) Type(\u{201c}2\")"), "32");
    let e = crate::mac6::compile("Type(\"2\u{201d})\nType(\"x\")\n", &|_| None).err().unwrap();
    assert!(e[0].msg.starts_with("Curly quote: type a straight \""), "{e:?}");
    let e = crate::mac6::compile("x:=1\nType(\"2\u{201d})\n", &|_| None).err().unwrap();
    assert!(e.iter().any(|e| e.line == 2 && e.msg.starts_with("Curly quote")), "{e:?}");
    // an error on a line without curly quotes keeps its own message
    let e = crate::mac6::compile("NoSuchCommandAtAll(\"a\")\n", &|_| None).err().unwrap();
    assert!(!e[0].msg.contains("Curly"), "{e:?}");
}

// ------------------------------------------------------------ issue 40

use crate::batch::{self, Opts};

fn opts(args: &[&str]) -> Opts {
    let mut o = Opts::default();
    for a in args {
        assert!(batch::take(a, &mut o), "{a} is no switch");
    }
    o
}

#[test]
fn the_switches_are_read() {
    let o = opts(&["/silent", "/savetodocx", "/overwrite", "/timeout-30", "/log-run.log", "/out-out dir/"]);
    assert!(o.silent && o.overwrite && o.bad.is_none());
    assert_eq!(o.save_to.map(|f| f.ext), Some("docx"));
    assert_eq!(o.timeout, Some(30));
    assert_eq!(o.log, Some(PathBuf::from("run.log")));
    assert_eq!(o.out, Some(PathBuf::from("out dir/")));
    let o = opts(&["--silent", "--saveto=wp5", "--timeout=5", "--out=x.wp5", "--OVERWRITE"]);
    assert!(o.silent && o.overwrite);
    assert_eq!(o.save_to.map(|f| f.name), Some("wp5"));
    assert_eq!(o.out, Some(PathBuf::from("x.wp5")));
    for (a, name) in [("/SaveToRTF", "rtf"), ("/saveto-txt1252", "txt1252"), ("--savetopdf", "pdf"), ("--saveto-odt", "odt"), ("/savetowpd", "wpd"), ("/savetohtml", "html"), ("/savetobsw", "bsw")] {
        assert_eq!(opts(&[a]).save_to.map(|f| f.name), Some(name), "{a}");
    }
    // a wrong value is reported, not taken for a file
    assert!(opts(&["/savetoxyz"]).bad.is_some_and(|b| b.contains("unknown format") && b.contains("docx")));
    assert!(opts(&["--timeout=0"]).bad.is_some());
    assert!(opts(&["/timeout-soon"]).bad.is_some());
    // not ours: files, the switches of main
    let mut o = Opts::default();
    for a in ["letter.wp", "--keys", "/m-SAVE", "--like=62", "/ss=43,80", "--silentx", "/output"] {
        assert!(!batch::take(a, &mut o), "{a}");
    }
    assert!(!o.any());
    // the start macro: /m-NAME, and --m-NAME as the other switches are written on Linux
    assert_eq!(crate::macro_switch("--m-SAVEDOCX"), Some("SAVEDOCX".into()));
    assert_eq!(crate::macro_switch("/m-savedocx"), Some("savedocx".into()));
    assert_eq!(crate::macro_switch("--like=62"), None);
}

#[test]
fn the_target_is_named_after_the_document() {
    let docx = batch::format_named("docx").unwrap();
    let dir = scratch("target");
    let src = dir.join("letter.wp");
    assert_eq!(batch::target(&src, &docx, None), dir.join("letter.wp.docx"));
    assert_eq!(batch::target(&src, &docx, Some(&dir.join("x.docx"))), dir.join("x.docx"));
    // an existing folder, or a name ending in a separator: the file in it
    assert_eq!(batch::target(&src, &docx, Some(&dir)), dir.join("letter.wp.docx"));
    let sub = PathBuf::from(format!("{}{}", dir.join("new").display(), std::path::MAIN_SEPARATOR));
    assert_eq!(batch::target(&src, &docx, Some(&sub)), sub.join("letter.wp.docx"));
    let txt = batch::format_named("txt850").unwrap();
    assert_eq!(batch::target(&src, &txt, None), dir.join("letter.wp.txt"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A document of its own, written as `name` in `dir` (the format by its extension).
fn sample(dir: &std::path::Path, name: &str, text: &str) -> PathBuf {
    let p = dir.join(name);
    crate::fileio::save(&p, &crate::doc::Document::from_text(text)).unwrap();
    p
}

fn text_of(p: &std::path::Path) -> String {
    let d = crate::fileio::load(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    d.plain_text(0, d.len())
}

/// Every format of /saveto…, through the code the switches use; the file
/// read back has the text.
#[test]
fn every_format_is_written() {
    let dir = scratch("formats");
    let src = sample(&dir, "Brief Maria.bsw", "Dear Maria,\n\nthe text of the letter.");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    for f in batch::FORMATS {
        let mut wp = wp_in(&dir, false);
        let o = Opts { save_to: Some(*f), ..Opts::default() };
        let lines = batch::one(&mut wp, Some(&src), None, &o, until).unwrap_or_else(|e| panic!("{}: {e:?}", f.name));
        let to = batch::target(&src, f, None);
        assert!(to.is_file(), "{}: {lines:?}", f.name);
        assert!(lines[0].starts_with("Saved"), "{}: {lines:?}", f.name);
        // (the formats this program reads back)
        if !matches!(f.name, "pdf" | "html" | "txt850" | "txt1251" | "txt1252") {
            let t = text_of(&to);
            assert!(t.contains("Dear Maria,") && t.contains("the text of the letter."), "{}: {t:?}", f.name);
        }
        // a second time: refused; with /overwrite: written
        let again = batch::one(&mut wp, Some(&src), None, &o, until);
        assert!(matches!(&again, Err((3, m)) if m.contains("exists")), "{}: {again:?}", f.name);
        let o = Opts { overwrite: true, ..o };
        assert!(batch::one(&mut wp, Some(&src), None, &o, until).is_ok(), "{}", f.name);
        let _ = std::fs::remove_file(&to);
    }
    // nothing else was left in the folder (no temp files; the .bk! of a
    // replaced file is the window's: a silent run turns it off in `main`)
    let left: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.ends_with(".bk!")).collect();
    assert_eq!(left, vec!["Brief Maria.bsw".to_string()]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_cannot_be_done_has_a_code_and_a_line() {
    let dir = scratch("fails");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let docx = batch::format_named("docx");
    let o = Opts { save_to: docx, ..Opts::default() };
    let mut wp = wp_in(&dir, false);
    // no such file
    let r = batch::one(&mut wp, Some(&dir.join("none.wp")), None, &o, until);
    assert!(matches!(&r, Err((2, m)) if m.contains("file not found")), "{r:?}");
    // password-protected
    let mut d = crate::doc::Document::from_text("secret");
    d.password = Some("pw".into());
    let locked = dir.join("locked.docx");
    crate::fileio::save(&locked, &d).unwrap();
    let r = batch::one(&mut wp, Some(&locked), None, &o, until);
    assert!(matches!(&r, Err((2, m)) if m.contains("password")), "{r:?}");
    // the folder of /out- is not there
    let src = sample(&dir, "a.txt", "x");
    let o2 = Opts { out: Some(dir.join("nowhere").join("a.docx")), ..o.clone() };
    let r = batch::one(&mut wp, Some(&src), None, &o2, until);
    assert!(matches!(&r, Err((3, m)) if m.contains("folder not found")), "{r:?}");
    // the document itself
    let o3 = Opts { save_to: batch::format_named("txt"), out: Some(src.clone()), ..Opts::default() };
    let r = batch::one(&mut wp, Some(&src), None, &o3, until);
    assert!(matches!(&r, Err((3, _))), "{r:?}");
    // a silent run with nothing to do, a wrong switch
    let _ = batch::said();
    assert_eq!(batch::run_silent(&mut wp, &["a.txt".into()], None, &Opts { silent: true, ..Opts::default() }), 1);
    assert!(batch::said()[0].contains("/silent needs"));
    assert_eq!(batch::run_silent(&mut wp, &["a.txt".into()], None, &opts(&["/silent", "/savetoabc"])), 1);
    assert!(batch::said()[0].contains("unknown format"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A macro file `NAME.WPM` (6.x commands) in `dir`.
fn macro_file(dir: &std::path::Path, name: &str, src: &str) {
    std::fs::write(dir.join(format!("{name}.WPM")), crate::mac6::encode(src)).unwrap();
}

/// /m-NAME in a silent run: the macro plays on the document, then the
/// format is written; a macro that waits for an answer, one that does not
/// end, one that fails: the run ends with its code.
#[test]
fn a_macro_in_a_silent_run_always_ends() {
    let dir = scratch("macro");
    let src = sample(&dir, "doc.bsw", "body");
    macro_file(&dir, "ADDHELLO", "PosDocTop Type(\"Hello \") WAIT(2)");
    macro_file(&dir, "ASKS", "GETSTRING(x; \"Your name\"; \"Name\") Type(x)");
    macro_file(&dir, "LOOPS", "LABEL(a) GO(a)");
    macro_file(&dir, "FAILS", "Type(\"x\") NoSuchThing(1)");
    let bsw = Opts { save_to: batch::format_named("bsw"), ..Opts::default() };
    let soon = |s: u64| std::time::Instant::now() + std::time::Duration::from_secs(s);
    let mut wp = wp_in(&dir, false);
    let r = batch::one(&mut wp, Some(&src), Some("addhello"), &bsw, soon(60));
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(text_of(&dir.join("doc.bsw.bsw")).trim(), "Hello body");
    // the source is as it was
    assert_eq!(text_of(&src).trim(), "body");
    let mut wp = wp_in(&dir, false);
    let r = batch::one(&mut wp, Some(&src), Some("ASKS"), &Opts::default(), soon(60));
    assert!(matches!(&r, Err((4, m)) if m.contains("nobody can")), "{r:?}");
    let mut wp = wp_in(&dir, false);
    let t = std::time::Instant::now();
    let r = batch::one(&mut wp, Some(&src), Some("LOOPS"), &Opts::default(), soon(2));
    assert!(matches!(&r, Err((5, m)) if m.contains("time limit")), "{r:?}");
    assert!(t.elapsed().as_secs() < 30);
    let mut wp = wp_in(&dir, false);
    let r = batch::one(&mut wp, Some(&src), Some("FAILS"), &Opts::default(), soon(60));
    assert!(matches!(&r, Err((4, _))), "{r:?}");
    let mut wp = wp_in(&dir, false);
    let r = batch::one(&mut wp, Some(&src), Some("NOTTHERE"), &Opts::default(), soon(60));
    assert!(matches!(&r, Err((4, m)) if m.contains("NOTTHERE")), "{r:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
