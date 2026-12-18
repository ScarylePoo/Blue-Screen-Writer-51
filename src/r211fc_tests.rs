//! Round 2.0.11, helper FC: fixes after the review of the round's new
//! code: the switches of a run without a window (`batch`), the curly
//! quotes of 6.x macros, the keyboard editors' Save Macro, the macro
//! search order.

use crate::batch::{self, Opts};
use crate::keys::{Func as F, Input, K, KeyIn, Mods};
use crate::mac6::{HRT_IN_TEXT, Tok, WPU};
use crate::ui::Wp;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|x| x.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(Input::Char(ch));
    }
}

/// A folder of its own in the temp directory (process and thread in its name).
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51_fc_{name}_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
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

fn text_of(p: &Path) -> String {
    let d = crate::fileio::load(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    d.plain_text(0, d.len())
}

fn macro_file(dir: &Path, name: &str, src: &str) {
    std::fs::write(dir.join(format!("{name}.WPM")), crate::mac6::encode(src)).unwrap();
}

fn soon(s: u64) -> Instant {
    Instant::now() + Duration::from_secs(s)
}

// ------------------------------------------------- 1: relative names

/// Relative names of the command line are the folder the run was started
/// in, not the Documents folder of Location of Files (which `Settings::apply`
/// makes `wp.cwd`).
#[test]
fn relative_names_are_the_folder_the_run_started_in() {
    let root = scratch("rel");
    let (docs, here) = (root.join("docs"), root.join("here"));
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::create_dir_all(&here).unwrap();
    std::fs::write(docs.join("a.txt"), "FROM DOCS").unwrap();
    std::fs::write(here.join("a.txt"), "FROM HERE").unwrap();
    let mut wp = wp_in(&docs, false);
    let mut files = vec!["a.txt".to_string()];
    let mut o = Opts { silent: true, save_to: batch::format_named("txt"), out: Some(PathBuf::from("rel.txt")), log: Some(PathBuf::from("run.log")), ..Opts::default() };
    batch::start_paths(&mut wp, &here, &mut files, &mut o);
    assert_eq!(PathBuf::from(&files[0]), here.join("a.txt"));
    // (a silent run works in the folder it was started in: its macro too)
    assert_eq!(wp.cwd, here);
    let _ = batch::said();
    let code = batch::run_silent(&mut wp, &files, None, &o);
    assert_eq!(code, 0, "{:?}", batch::said());
    assert_eq!(std::fs::read_to_string(here.join("rel.txt")).unwrap().trim(), "FROM HERE");
    assert!(!docs.join("rel.txt").exists());
    assert!(std::fs::read_to_string(here.join("run.log")).unwrap().contains("rel.txt"));
    // a folder of /out- ending in a separator, relative
    let mut wp = wp_in(&docs, false);
    let mut files = vec!["a.txt".to_string()];
    let mut o = Opts { silent: true, save_to: batch::format_named("bsw"), out: Some(PathBuf::from(format!("sub{}", std::path::MAIN_SEPARATOR))), ..Opts::default() };
    std::fs::create_dir_all(here.join("sub")).unwrap();
    batch::start_paths(&mut wp, &here, &mut files, &mut o);
    assert_eq!(batch::run_silent(&mut wp, &files, None, &o), 0, "{:?}", batch::said());
    assert_eq!(text_of(&here.join("sub").join("a.txt.bsw")).trim(), "FROM HERE");
    // (a macro's own file names: tests keep them in a sandbox, so that is
    // checked with the program itself, see the report)
    // with the window (no /silent): the names are made whole the same way,
    // the current folder of the window stays the Documents folder
    let mut wp = wp_in(&docs, false);
    let mut files = vec!["a.txt".to_string(), root.join("x.txt").display().to_string()];
    let mut o = Opts { save_to: batch::format_named("docx"), out: Some(PathBuf::from("o.docx")), ..Opts::default() };
    batch::start_paths(&mut wp, &here, &mut files, &mut o);
    assert_eq!(PathBuf::from(&files[0]), here.join("a.txt"));
    assert_eq!(PathBuf::from(&files[1]), root.join("x.txt"));
    assert_eq!(o.out, Some(here.join("o.docx")));
    assert_eq!(wp.cwd, docs);
    let _ = std::fs::remove_dir_all(&root);
}

// ---------------------------------------- 2: a macro ends in a sub-editor

/// A macro that ends inside a header or a footnote: the sub-editor is
/// closed as F7 closes it, the whole document is written, and the next
/// document starts on its own screen.
#[test]
fn a_macro_ending_in_a_header_or_note_saves_the_whole_document() {
    for boxes in [false, true] {
        let dir = scratch(if boxes { "sub62" } else { "sub51" });
        sample(&dir, "doc.bsw", "BODYTEXT");
        sample(&dir, "doc2.bsw", "SECOND");
        macro_file(&dir, "HEAD", "HeaderA(Create!;AllPages!) Type(\"HEADTEXT\")");
        macro_file(&dir, "NOTE", "FootnoteCreate Type(\"NOTETEXT\")");
        for (mac, word) in [("HEAD", "HEADTEXT"), ("NOTE", "NOTETEXT")] {
            for n in ["doc.bsw.bsw", "doc2.bsw.bsw"] {
                let _ = std::fs::remove_file(dir.join(n));
            }
            let mut wp = wp_in(&dir, boxes);
            let o = Opts { silent: true, save_to: batch::format_named("bsw"), ..Opts::default() };
            let _ = batch::said();
            let code = batch::run_silent(&mut wp, &["doc.bsw".into(), "doc2.bsw".into()], Some(mac.into()), &o);
            let said = batch::said();
            assert_eq!(code, 0, "{boxes} {mac}: {said:?}");
            for (n, body) in [("doc.bsw.bsw", "BODYTEXT"), ("doc2.bsw.bsw", "SECOND")] {
                let t = std::fs::read_to_string(dir.join(n)).unwrap();
                assert!(t.contains(body) && t.contains(word), "{boxes} {mac} {n}: {t}");
                // (one header or note each: the second document did not
                // start inside the first one's)
                assert_eq!(t.matches(word).count(), 1, "{boxes} {mac} {n}: {t}");
                assert!(!t.contains(if body == "SECOND" { "BODYTEXT" } else { "SECOND" }), "{t}");
            }
            assert!(wp.screens.is_empty());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    crate::dlg::set(false);
}

// --------------------------------------- 3: the switch decides the format

/// What the file `p` is, by its first bytes (and our reader for text).
fn kind_of_file(p: &Path) -> String {
    let b = std::fs::read(p).unwrap();
    let has = |s: &[u8]| b.windows(s.len()).any(|w| w == s);
    if b.starts_with(b"%PDF") {
        "pdf".into()
    } else if b.starts_with(b"PK") && has(b"word/document.xml") {
        "docx".into()
    } else if b.starts_with(b"PK") && has(b"opendocument.text-template") {
        "ott".into()
    } else if b.starts_with(b"PK") && has(b"opendocument.text") {
        "odt".into()
    } else if b.starts_with(b"{\\rtf") {
        "rtf".into()
    } else if b.starts_with(b"#WPSTREAM") {
        "bsw".into()
    } else if b.starts_with(&[0xFF, b'W', b'P', b'C']) && b[8] == 1 && b[9] == 10 {
        if b[10] == 0 { "wp5" } else { "wpd" }.into()
    } else if has(b"<office:document") {
        "fodt".into()
    } else if has(b"<html") || has(b"<HTML") {
        "html".into()
    } else {
        "txt".into()
    }
}

/// `/saveto<format>` with `/out-FILE`: the switch decides the format of
/// all fourteen, whatever the file is called.
#[test]
fn the_switch_decides_the_format_not_the_name() {
    let dir = scratch("fmt");
    let src = sample(&dir, "doc.bsw", "caf\u{e9} \u{436}");
    let names = ["t.rtf", "t.docx", "t.txt", "t.bsw", "t.wpd", "t.html", "t.odt", "t.pdf", "t.wp5", "e", "t.fodt", "t.ott", "t.doc"];
    for (k, f) in batch::FORMATS.iter().enumerate() {
        // (every name but its own)
        for name in names.iter().filter(|n| Path::new(n).extension().is_none_or(|e| e != f.ext)).skip(k % 4).step_by(4) {
            let to = dir.join(format!("{}_{name}", f.name));
            let mut wp = wp_in(&dir, false);
            let o = Opts { save_to: Some(*f), out: Some(to.clone()), overwrite: true, ..Opts::default() };
            let r = batch::one(&mut wp, Some(&src), None, &o, soon(60));
            assert!(r.is_ok(), "{} {name}: {r:?}", f.name);
            let want = if f.name.starts_with("txt") { "txt" } else { f.ext };
            assert_eq!(kind_of_file(&to), want, "{} into {name}", f.name);
            let b = std::fs::read(&to).unwrap();
            match f.name {
                "txt" => assert!(b.starts_with("caf\u{e9} \u{436}".as_bytes()), "{b:?}"),
                "txt1252" => assert!(b.starts_with(b"caf\xe9 ?"), "{b:?}"),
                "txt850" => assert!(b.starts_with(b"caf\x82 ?"), "{b:?}"),
                "txt1251" => assert!(b.starts_with(b"caf? \xe6"), "{b:?}"),
                "pdf" => {}
                _ => {
                    // (our own reader takes it back: the text is there)
                    let copy = dir.join(format!("back_{}.{}", f.name, f.ext));
                    std::fs::copy(&to, &copy).unwrap();
                    assert!(text_of(&copy).contains("caf\u{e9}"), "{} {name}: {}", f.name, text_of(&copy));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------ 4: the time limit

#[test]
fn the_time_limit_is_capped_and_nonsense_refused() {
    let take = |a: &str| {
        let mut o = Opts::default();
        assert!(batch::take(a, &mut o), "{a}");
        o
    };
    assert_eq!(take("/timeout-60").timeout, Some(60));
    assert_eq!(take("--timeout=60").timeout, Some(60));
    for big in ["/timeout-18446744073709551615", "/timeout-18446744073709551616", "/timeout-99999999999999999999999999", "/timeout-86401"] {
        let o = take(big);
        assert_eq!((o.timeout, o.bad.clone()), (Some(batch::MAX_TIMEOUT), None), "{big}");
    }
    for bad in ["/timeout-0", "/timeout-000", "/timeout--5", "/timeout-abc", "/timeout-", "/timeout-1.5", "/timeout-1e3", "/timeout-+5", "/timeout- "] {
        let o = take(bad);
        assert!(o.bad.as_deref().is_some_and(|b| b.contains("seconds")), "{bad}: {o:?}");
        assert_eq!(o.timeout, None, "{bad}");
    }
    // a whole run with the largest number does not overflow
    let dir = scratch("tmo");
    let src = sample(&dir, "a.bsw", "x");
    let mut wp = wp_in(&dir, false);
    let o = Opts { silent: true, save_to: batch::format_named("txt"), timeout: Some(u64::MAX), ..Opts::default() };
    assert_eq!(batch::run_silent(&mut wp, &[src.display().to_string()], None, &o), 0);
    let mut wp = wp_in(&dir, false);
    let o = take("/timeout-abc");
    let _ = batch::said();
    assert_eq!(batch::run_silent(&mut wp, &[src.display().to_string()], None, &Opts { silent: true, save_to: batch::format_named("txt"), ..o }), 1);
    assert!(batch::said()[0].contains("seconds"));
    let _ = std::fs::remove_dir_all(&dir);
}

// ----------------------------------------- 5: one target twice in a run

/// Two documents of the same name into one `/out-` folder, `/overwrite`
/// given: the second does not replace what the first wrote (code 3).
#[test]
fn a_run_never_replaces_what_it_wrote_itself() {
    let dir = scratch("twice");
    let (a, b, out) = (dir.join("a"), dir.join("b"), dir.join("out"));
    for d in [&a, &b, &out] {
        std::fs::create_dir_all(d).unwrap();
    }
    sample(&a, "x.bsw", "FIRST");
    sample(&b, "x.bsw", "SECOND");
    std::fs::write(out.join("x.bsw.txt"), "OLD").unwrap();
    let files = [a.join("x.bsw").display().to_string(), b.join("x.bsw").display().to_string()];
    let o = Opts { silent: true, save_to: batch::format_named("txt"), out: Some(out.clone()), overwrite: true, ..Opts::default() };
    let mut wp = wp_in(&dir, false);
    let _ = batch::said();
    let code = batch::run_silent(&mut wp, &files, None, &o);
    let said = batch::said();
    assert_eq!(code, 3, "{said:?}");
    // (the file of an earlier run is replaced, /overwrite: the first document's)
    assert_eq!(std::fs::read_to_string(out.join("x.bsw.txt")).unwrap().trim(), "FIRST");
    assert!(said.iter().any(|l| l.contains("already written by this run")), "{said:?}");
    // a new run may replace it again
    let mut wp = wp_in(&dir, false);
    assert_eq!(batch::run_silent(&mut wp, &files[1..], None, &o), 0);
    assert_eq!(std::fs::read_to_string(out.join("x.bsw.txt")).unwrap().trim(), "SECOND");
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------- 6: a macro leaves the program

/// A macro that leaves the program in a silent run (6.x ExitWordPerfect;
/// 5.1 F7, N, Y) ends there; /saveto writes the document as it then is,
/// code 0, and the next document gets the macro again.
#[test]
fn a_macro_that_leaves_the_program_ends_and_the_document_is_saved() {
    let dir = scratch("quit");
    sample(&dir, "one.bsw", "body1");
    sample(&dir, "two.bsw", "body2");
    macro_file(&dir, "QUITS", "PosDocTop Type(\"A\") ExitWordPerfect Type(\"B\")");
    // 5.1: A, F7, N (do not save), Y (leave), then B
    std::fs::write(dir.join("QUIT51.WPM"), crate::wpm::encode_wpm("quit", &[0x41, 0x8026, 0x6E, 0x79, 0x42])).unwrap();
    for boxes in [false, true] {
        for mac in ["QUITS", "QUIT51"] {
            for n in ["one.bsw.bsw", "two.bsw.bsw"] {
                let _ = std::fs::remove_file(dir.join(n));
            }
            let mut wp = wp_in(&dir, boxes);
            let o = Opts { silent: true, save_to: batch::format_named("bsw"), ..Opts::default() };
            let _ = batch::said();
            let code = batch::run_silent(&mut wp, &["one.bsw".into(), "two.bsw".into()], Some(mac.into()), &o);
            let said = batch::said();
            assert_eq!(code, 0, "{boxes} {mac}: {said:?}");
            let (t1, t2) = (text_of(&dir.join("one.bsw.bsw")), text_of(&dir.join("two.bsw.bsw")));
            if mac == "QUITS" {
                assert_eq!((t1.trim(), t2.trim()), ("Abody1", "Abody2"), "{boxes} {mac}");
            } else {
                // (5.1 types at the cursor: the end of the text it was opened with … or its start)
                assert!(t1.contains('A') && !t1.contains('B') && t1.contains("body1"), "{boxes} {mac}: {t1:?}");
                assert!(t2.contains('A') && !t2.contains('B') && t2.contains("body2"), "{boxes} {mac}: {t2:?}");
            }
            assert!(!wp.quit);
        }
    }
    // outside a silent run (a test, the window's headless runs) nothing changes
    assert!(!batch::playing());
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------ 7: a file that looks like a switch

/// An argument that names an existing file is a file, on every system.
#[test]
fn an_existing_file_is_no_switch() {
    let dir = scratch("sw");
    let root_like = dir.join("savetoday.txt");
    std::fs::write(&root_like, "x").unwrap();
    // (`/x` names a file only where it is a path: on Windows the root of the
    // drive, elsewhere the root folder; test with a full path that starts
    // with / where that is a path)
    let mut o = Opts::default();
    if cfg!(windows) {
        // on Windows a name starting with "/" is on the current drive: take the drive off
        let s = root_like.display().to_string();
        let no_drive = s.get(2..).unwrap_or(&s).replace('\\', "/");
        if std::env::current_dir().ok().and_then(|c| c.display().to_string().get(..2).map(String::from)) == s.get(..2).map(String::from) {
            assert!(!batch::take(&no_drive, &mut o), "{no_drive}");
        }
    } else {
        assert!(!batch::take(&root_like.display().to_string(), &mut o));
    }
    // switches that name nothing stay switches
    for a in ["/silent", "/savetodocx", "/overwrite", "--silent", "/timeout-5"] {
        let mut o = Opts::default();
        assert!(batch::take(a, &mut o), "{a}");
    }
    let mut o = Opts::default();
    assert!(batch::take("/savetoday.txt", &mut o) == !Path::new("/savetoday.txt").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------ 8: macro search order

/// Alt-letter macros and the macros of the program are found in the old
/// order; a differently-capitalised file in the current folder only for a
/// name typed by the user, and only after the macro folders.
#[test]
fn the_macro_search_order_is_the_old_one() {
    let root = scratch("order");
    let (cur, mdir) = (root.join("cur"), root.join("mdir"));
    std::fs::create_dir_all(&cur).unwrap();
    std::fs::create_dir_all(&mdir).unwrap();
    let mut wp = wp_in(&cur, false);
    wp.macro_dirs = vec![mdir.clone()];
    macro_file(&mdir, "SAVE", "Type(\"m\")");
    std::fs::write(cur.join("save.wpm"), crate::mac6::encode("Type(\"c\")")).unwrap();
    // exact case in the current folder first (2.0.10 asks the file system
    // for SAVE.WPM there: one that does not tell the cases apart, as
    // Windows and macOS do, says yes for save.wpm)
    let folds = cur.join("SAVE.WPM").exists();
    let found = crate::macros::find_macro(&wp, "save").unwrap();
    let typed = crate::macros::find_macro_typed(&wp, "save").unwrap();
    if folds {
        assert_eq!(found.parent(), Some(cur.as_path()));
    } else {
        assert_eq!(found, mdir.join("SAVE.WPM"));
        assert_eq!(typed, mdir.join("SAVE.WPM"));
    }
    // only in the current folder, other capitals: the typed name finds it
    std::fs::write(cur.join("only.wpm"), crate::mac6::encode("Type(\"o\")")).unwrap();
    let t = crate::macros::find_macro_typed(&wp, "ONLY").unwrap();
    assert_eq!(t.parent(), Some(cur.as_path()));
    if !folds {
        assert!(crate::macros::find_macro(&wp, "ONLY").is_none());
        // an Alt-letter key plays no such file
        std::fs::write(cur.join("altq.wpm"), crate::mac6::encode("Type(\"q\")")).unwrap();
        crate::macros::run_alt(&mut wp, 'Q');
        crate::pump(&mut wp);
        assert!(!wp.ed_ref().doc.plain_text(0, 10).contains('q'));
    }
    let _ = std::fs::remove_dir_all(&root);
}

// --------------------------------------------------- 6.x macro quotes

/// The lexer of 2.0.10, kept as it was: every text it read must give the
/// same tokens now.
const PUNCT: [&str; 27] = [":=", "<>", "<=", ">=", "<<", ">>", "(", ")", ";", ",", "{", "}", "[", "]", ":", "=", "<", ">", "+", "-", "*", "/", "%", "&", "|", "^", "~"];

fn lex_2_0_10(src: &str) -> Result<Vec<(Tok, u32)>, (u32, String)> {
    let c: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let (mut i, mut line) = (0usize, 1u32);
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            line += 1;
            i += 1;
        } else if ch.is_whitespace() || ch == '\u{a0}' {
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '\u{201c}' || ch == '\u{201d}' {
            // typographic quotation marks delimit a text too (6.2 plays such macros)
            let start = line;
            let mut s = String::new();
            i += 1;
            loop {
                match c.get(i) {
                    None => return Err((start, "A text has no closing quotation mark".into())),
                    Some('\u{201c}') | Some('\u{201d}') => {
                        i += 1;
                        break;
                    }
                    Some(&HRT_IN_TEXT) => {
                        line += 1;
                        i += 1;
                    }
                    Some(&x) => {
                        if x == '\n' {
                            line += 1;
                        }
                        s.push(x);
                        i += 1;
                    }
                }
            }
            out.push((Tok::Str(s), start));
        } else if ch == '"' {
            let start = line;
            let mut s = String::new();
            i += 1;
            loop {
                match c.get(i) {
                    None => return Err((start, "A text has no closing quotation mark".into())),
                    Some('"') if c.get(i + 1) == Some(&'"') => {
                        s.push('"');
                        i += 2;
                    }
                    Some('"') => {
                        i += 1;
                        break;
                    }
                    Some(&HRT_IN_TEXT) => {
                        line += 1;
                        i += 1;
                    }
                    Some(&x) => {
                        if x == '\n' {
                            line += 1;
                        }
                        s.push(x);
                        i += 1;
                    }
                }
            }
            out.push((Tok::Str(s), start));
        } else if ch.is_ascii_digit() || (ch == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let st = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            let n: f64 = c[st..i].iter().collect::<String>().parse().map_err(|_| (line, "A number is not written correctly".to_string()))?;
            let after = c.get(i + 1).copied().unwrap_or(' ');
            let unit = match c.get(i) {
                Some('"') => Some(WPU),
                Some(u @ ('i' | 'c' | 'm' | 'p' | 'w' | 'u')) if !(after.is_alphanumeric() || after == '_') => Some(match u {
                    'i' => WPU,
                    'c' => WPU / 2.54,
                    'm' => WPU / 25.4,
                    'p' => WPU / 72.0,
                    'w' => 1.0,
                    _ => 120.0,
                }),
                _ => None,
            };
            match unit {
                Some(f) => {
                    i += 1;
                    out.push((Tok::Unit((n * f).round()), line));
                }
                None => out.push((Tok::Num(n), line)),
            }
        } else if ch.is_alphabetic() || ch == '_' || ch == '?' {
            let st = i;
            i += 1;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            if c.get(i) == Some(&'!') {
                i += 1;
            }
            out.push((Tok::Id(c[st..i].iter().collect()), line));
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            let one = ch.to_string();
            match PUNCT.iter().find(|p| **p == two).or_else(|| PUNCT.iter().find(|p| **p == one)) {
                Some(p) => {
                    out.push((Tok::P(p), line));
                    i += p.len();
                }
                None => return Err((line, format!("The character {ch} has no meaning here"))),
            }
        }
    }
    Ok(out)
}

#[test]
fn texts_that_compiled_in_2_0_10_give_the_same_tokens() {
    let (o, c, s) = ('\u{201c}', '\u{201d}', '"');
    let mut list: Vec<String> = [
        "Type(\u{201c}say \"hi\" now\u{201d})",
        "Type(\u{201c}5\" disk\u{201d})",
        "Type(\u{201c}a\"+\"b\"+\u{201d}c\u{201d})",
        "Type(\"it\u{2019}s \u{201c}q\u{201d}\")",
        "// \u{201c}note\" x\nType(\"a\")",
        "Type(\u{201c}ab\u{201d}) Type(\"c\u{201d}d\")",
        "Type(\u{201d}x\u{201c})",
        "Type(\u{201c}a\u{201c}) Type(\"b\")",
        "x:=\u{201c}1\"\u{201d}+\"2\" Type(x)",
        "Type(\u{201c}line one\nline two\u{201d})",
        "Type(\u{201c}tab\u{1F}more\u{201d})",
        "IF(x=\u{201c}\"\u{201d}) Type(\"q\") ENDIF",
        "Type(\u{201c}\u{201d}) Type(\"\"\"\")",
        "Type(\u{201c}2\" x \u{201d}) Type(\u{201c}3\u{201d})",
        "Type(\"5\"\" disk\") Type(\u{201c}a\u{201d})",
    ]
    .iter()
    .map(|t| t.to_string())
    .collect();
    // every short mix of the three marks and some text
    let parts = [o, c, s, 'a', ' ', '+'];
    for n in 1..=5u32 {
        for k in 0..6usize.pow(n) {
            let mut t = String::from("Type(");
            let mut m = k;
            for _ in 0..n {
                t.push(parts[m % 6]);
                m /= 6;
            }
            t.push(')');
            list.push(t);
        }
    }
    let mut compared = 0;
    for t in &list {
        if let Ok(old) = lex_2_0_10(t) {
            assert_eq!(crate::mac6::lex(t), Ok(old), "{t:?}");
            compared += 1;
        }
    }
    assert!(compared > 2000, "{compared}");
    // the texts of the review read as before
    let str_of = |t: &str| crate::mac6::lex(t).unwrap().into_iter().filter_map(|(t, _)| if let Tok::Str(s) = t { Some(s) } else { None }).collect::<Vec<_>>();
    assert_eq!(str_of("Type(\u{201c}say \"hi\" now\u{201d})"), ["say \"hi\" now"]);
    assert_eq!(str_of("Type(\u{201c}5\" disk\u{201d})"), ["5\" disk"]);
    // and a curly text with no curly mark after it ends at a straight one
    assert_eq!(crate::mac6_tests::run("Type(\u{201c}3\u{201d}) Type(\u{201c}2\")"), "32");
    assert_eq!(crate::mac6_tests::run("Type(\u{201c}2\") Type(\"x\")"), "2x");
}

// ------------------------------------- keyboard editors: Save Macro asks

/// 6.2 Edit Key, 5 Macro, 3 Save Macro onto an existing macro file:
/// asked first, No as the answer of Enter.
#[test]
fn edit_key_save_macro_asks_before_replacing() {
    let dir = scratch("kb62");
    let mut wp = wp_in(&dir, true);
    crate::kbedit::files_changed();
    wp.input(Input::Func(F::Setup));
    keys(&mut wp, "42mine");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "1");
    crate::dispatch_key(&mut wp, KeyIn { k: K::Char('m'), m: Mods { alt: true, ..Default::default() } });
    keys(&mut wp, "5e");
    for ch in "Type(\"xy\")".chars() {
        wp.ed().insert_char(ch);
    }
    wp.after_edit();
    wp.input(Input::Func(F::Exit));
    let other = dir.join("OTHER.WPM");
    let precious = crate::mac6::encode("Type(\"PRECIOUS\")");
    std::fs::write(&other, &precious).unwrap();
    keys(&mut wp, "53other");
    wp.input(Input::Func(F::Enter));
    let s = screen(&wp);
    assert!(s.to_uppercase().contains("REPLACE OTHER.WPM?"), "{s}");
    assert_eq!(std::fs::read(&other).unwrap(), precious);
    // Enter: No
    wp.input(Input::Func(F::Enter));
    assert_eq!(std::fs::read(&other).unwrap(), precious);
    // again, Yes
    keys(&mut wp, "53other");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "y");
    let now = std::fs::read(&other).unwrap();
    assert_ne!(now, precious);
    assert!(matches!(crate::mac6::kind_of(&now), crate::mac6::Kind::Wp6(s) if s.contains("xy")));
    // a new name is written at once
    keys(&mut wp, "53fresh");
    wp.input(Input::Func(F::Enter));
    assert!(dir.join("FRESH.WPM").is_file());
    wp.close_menus();
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The 5.1 keyboard editor, 6 Save as Macro onto an existing file: asked
/// first ("Replace …? No (Yes)").
#[test]
fn save_as_macro_of_the_51_keyboard_editor_asks_before_replacing() {
    let dir = scratch("kb51");
    let mut wp = wp_in(&dir, false);
    let key = KeyIn { k: K::Char('q'), m: Mods { alt: true, ..Default::default() } };
    let def = crate::wpk::KeyDef::new(key, vec![0x68, 0x69], "hi");
    wp.push(crate::kbedit::KbEdit::open(&dir.join("MINE.WPK"), vec![def]));
    let other = dir.join("OTHER.WPM");
    std::fs::write(&other, b"precious").unwrap();
    keys(&mut wp, "6other");
    wp.input(Input::Func(F::Enter));
    let s = screen(&wp);
    assert!(s.lines().any(|l| l.to_uppercase().contains("REPLACE OTHER.WPM? NO (YES)")), "{s}");
    keys(&mut wp, "n");
    assert_eq!(std::fs::read(&other).unwrap(), b"precious");
    keys(&mut wp, "6other");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "y");
    let now = std::fs::read(&other).unwrap();
    assert_eq!(now, crate::wpm::encode_wpm("hi", &[0x68, 0x69]));
    wp.close_menus();
    let _ = std::fs::remove_dir_all(&dir);
}
