//! Tests of round 2.0.14, helper MS: the merge boxes of 6.2, the status
//! line and the questions of 5.1 with their attributes, the code menus at
//! the 5.1 search prompt, the marked files of List Files.

use crate::doc::{Attr, AttrSet, Code, El};
use crate::grid::{Cell, Grid, F_BLINK};
use crate::keys::{Func as F, Input};
use crate::ui::Wp;
use std::path::PathBuf;

/// A folder, settings and an interface of the test's own.
struct Own(PathBuf);

impl Own {
    fn new(name: &str, six: bool) -> (Own, Wp) {
        let d = std::env::temp_dir().join(format!("bsw51_r214ms_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("work/sub")).unwrap();
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("config")));
        crate::mac6c::sandbox::set(&d.join("work"));
        let o = Own(d);
        let wp = o.wp(six);
        (o, wp)
    }
    fn wp(&self, six: bool) -> Wp {
        crate::dlg::set(six);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if six { "62" } else { "51" }.into();
        crate::compat::load(&wp.settings);
        wp.cwd = self.0.join("work");
        wp
    }
    fn at(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join("work").join(name)).unwrap_or_default()
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = None);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cells(wp: &Wp) -> Vec<Vec<Cell>> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.to_vec()).collect()
}

fn lines(wp: &Wp) -> Vec<String> {
    cells(wp).iter().map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn bottom(wp: &Wp) -> String {
    lines(wp).pop().unwrap()
}

fn screen(wp: &Wp) -> String {
    lines(wp).join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn cursor(wp: &Wp) -> (usize, usize) {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let (c, r) = g.cursor.unwrap();
    (r, c)
}

/// The style of the first cell of `s` on row `row`, all of `s` alike.
fn style_of(wp: &Wp, row: usize, s: &str) -> (crate::grid::Rgb, crate::grid::Rgb, u8) {
    let r = &cells(wp)[row];
    let t: Vec<char> = r.iter().map(|c| c.ch).collect();
    let want: Vec<char> = s.chars().collect();
    let at = t.windows(want.len()).position(|w| w == want).unwrap_or_else(|| panic!("no {s:?} in {}", t.iter().collect::<String>()));
    let c = r[at];
    for k in at..at + want.len() {
        assert_eq!((r[k].fg, r[k].bg, r[k].flags), (c.fg, c.bg, c.flags), "{s:?} in {}", t.iter().collect::<String>());
    }
    (c.fg, c.bg, c.flags)
}

fn is(s: crate::grid::Style) -> (crate::grid::Rgb, crate::grid::Rgb, u8) {
    let s = crate::dlg::resolve_style(s);
    (s.fg, s.bg, s.flags)
}

fn attrs(a: &[Attr]) -> AttrSet {
    let mut s = AttrSet::default();
    a.iter().for_each(|&x| s.set(x, true));
    s
}

fn text62(wp: &Wp) -> String {
    crate::merge::text62(&wp.ed_ref().doc.els)
}

// ------------------------------------------------------ merge (issue 64)

/// While Display of Merge Codes is open no other choice of the box has its
/// letter marked, the buttons neither, and none of them answers (6.2,
/// measured).
#[test]
fn display_of_merge_codes_open_nothing_else_is_marked() {
    let (_o, mut wp) = Own::new("disp", true);
    wp.settings.merge_display = 0;
    for (kind, open, buttons) in [("1", "6", vec!["Merge Codes... Shft+F9", "Change File Type..."]), ("2", "4", vec!["Merge Codes... Shft+F9", "Print", "Change File Type..."]), ("3", "8", vec!["Merge Codes... Shft+F9", "Change File Type..."])] {
        wp.ed().doc.opts.merge_kind = kind.parse().unwrap();
        f(&mut wp, F::MergeCodes);
        keys(&mut wp, open);
        let s = screen(&wp);
        assert!(s.contains("┌────Display of Merge Codes"), "{s}");
        for b in buttons {
            let row = lines(&wp).iter().position(|l| l.contains(b) && l.starts_with("   ║")).unwrap();
            style_of(&wp, row, b);
        }
        for k in ["m", "t", "p", "f", "9"] {
            keys(&mut wp, k);
            assert_eq!(screen(&wp), s, "{kind} {k}");
        }
        f(&mut wp, F::Cancel);
        assert!(screen(&wp).contains(&format!("{open}. Display of Merge Codes")), "{}", screen(&wp));
        // S: Show Full Codes
        keys(&mut wp, open);
        keys(&mut wp, "s");
        assert!(!wp.has_screens() && wp.settings.merge_display == 0);
    }
}

/// Parameter Entry: all parameters in one box (measured on 6.2).
#[test]
fn a_merge_command_asks_in_one_box() {
    let (_o, mut wp) = Own::new("param", true);
    crate::compat::set(&mut wp.settings, "merge", true);
    crate::compat::load(&wp.settings);
    wp.ed().doc.opts.merge_kind = 1;
    let open = |wp: &mut Wp, name: &str| {
        f(wp, F::MergeCodes);
        f(wp, F::MergeCodes);
        keys(wp, name);
        f(wp, F::Enter);
    };
    open(&mut wp, "fornext");
    let l = lines(&wp);
    for (r, want) in [
        (5, "     ╔═════════════════════════ Parameter Entry ════════════════════════╗"),
        (7, "║   FORNEXT(var;start;stop[;step])                                 ║"),
        (8, "║                ┌──────────────────────────────────────────────┐  ║"),
        (9, "║      Variable: │                                              │  ║"),
        (11, "║      Start:                                                      ║"),
        (13, "║      Stop:                                                       ║"),
        (15, "║      [Step]:                                                     ║"),
        (17, "║                                                 OK      Cancel   ║"),
        (18, "     ╚══════════════════════════════════════════════════════════════════╝"),
    ] {
        assert!(l[r].contains(want), "line {r}\n{}", l.join("\n"));
    }
    assert_eq!(cursor(&wp), (9, 23));
    keys(&mut wp, "n");
    f(&mut wp, F::Tab);
    assert_eq!(cursor(&wp), (11, 20));
    keys(&mut wp, "1");
    f(&mut wp, F::Down);
    keys(&mut wp, "9");
    // Enter: to OK, the numbers come; a number opens its field
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    assert!(l[9].contains("║   1. Variable:  n ") && l[15].contains("║   4. [Step]: ") && cursor(&wp) == (17, 53), "{}", l.join("\n"));
    keys(&mut wp, "3");
    keys(&mut wp, "77");
    f(&mut wp, F::Cancel);
    assert!(lines(&wp)[13].contains("Stop:  9 ") && cursor(&wp) == (17, 53), "Esc gives up what was typed: {}", screen(&wp));
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens());
    assert_eq!(text62(&wp), "FORNEXT(n;1;9;)");
    // a list is one field
    open(&mut wp, "foreach");
    assert!(lines(&wp)[11].contains("Expr1;...;exprN:"), "{}", screen(&wp));
    keys(&mut wp, "v");
    f(&mut wp, F::Tab);
    keys(&mut wp, "a;b;c");
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    open(&mut wp, "caseof");
    keys(&mut wp, "x;y\n\n");
    // a prompt with its title; an empty prompt
    open(&mut wp, "getstring");
    keys(&mut wp, "v");
    f(&mut wp, F::Tab);
    keys(&mut wp, "Name");
    f(&mut wp, F::Tab);
    keys(&mut wp, "Title\n\n");
    open(&mut wp, "keyboard");
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    assert_eq!(text62(&wp), "FORNEXT(n;1;9;)FOREACH(v;a;b;c)CASEOF(x;y)GETSTRING(v;Name;Title)KEYBOARD()");
    // the same codes as typed ones
    let typed: Vec<El> = text62(&wp).chars().map(El::Ch).collect();
    assert_eq!(crate::merge::parse62(&typed, true), wp.ed_ref().doc.els);
    // Cancel: nothing goes in
    let was = text62(&wp);
    open(&mut wp, "assign");
    keys(&mut wp, "zz\n");
    f(&mut wp, F::Tab);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("═ Merge Codes (Form File) ═") && text62(&wp) == was, "{}", screen(&wp));
}

/// Every command with parameters has its box, also on tiny screens.
#[test]
fn parameter_boxes_of_all_commands_and_screens() {
    let (_o, _) = Own::new("tiny", true);
    for (cols, rows) in [(80, 25), (40, 25), (20, 6), (80, 6), (132, 50)] {
        let mut wp = Wp::new(cols, rows);
        for c in crate::merge::COMMANDS.iter().chain(crate::merge::COMMANDS6).filter(|c| crate::merge::has_params(c.0)) {
            let s = crate::merge::pick_command(&mut wp, c.0).unwrap();
            wp.push(s);
            screen(&wp);
            for k in [F::Tab, F::Tab, F::Enter, F::Tab, F::Up] {
                f(&mut wp, k);
                screen(&wp);
            }
            while wp.has_screens() {
                f(&mut wp, F::Cancel);
            }
        }
    }
}

// ------------------------------------------- attributes of 5.1 (issue 55)

/// Measured on the real 5.1: the status line is bold but for the number
/// behind Pos, which has the attributes at the cursor.
#[test]
fn the_status_line_is_bold() {
    let (o, mut wp) = Own::new("status", false);
    let (bold, plain) = (is(wp.theme.bold), is(wp.theme.normal));
    keys(&mut wp, "ab");
    let last = |wp: &Wp, s: &str| style_of(wp, 24, s);
    assert_eq!(last(&wp, "Doc 1 Pg 1 Ln 1\" Pos"), bold);
    assert_eq!(last(&wp, "1.2\""), plain);
    f(&mut wp, F::Bold);
    assert_eq!(last(&wp, "1.2\""), is(wp.theme.for_attrs(attrs(&[Attr::Bold]))));
    f(&mut wp, F::Underline);
    assert_eq!(last(&wp, "1.2\""), is(wp.theme.for_attrs(attrs(&[Attr::Bold, Attr::Underline]))));
    f(&mut wp, F::Underline);
    f(&mut wp, F::Bold);
    assert_eq!(last(&wp, "1.2\""), plain);
    f(&mut wp, F::Typeover);
    assert_eq!(last(&wp, "Typeover"), bold);
    f(&mut wp, F::Typeover);
    // Block on, flashing; Pos in the colours of the block behind its start
    f(&mut wp, F::Block);
    assert_eq!(last(&wp, "Block on"), (bold.0, bold.1, bold.2 | F_BLINK));
    assert_eq!(last(&wp, "1.2\""), is(wp.theme.block));
    f(&mut wp, F::Left);
    assert_eq!(last(&wp, "1.1\""), plain);
    f(&mut wp, F::Cancel);
    // the name of the file
    wp.settings.filename_on_status = true;
    wp.ed().path = Some(o.0.join("work/a.wp"));
    assert_eq!(last(&wp, "a.wp"), bold);
    // a key to press
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    assert_eq!(last(&wp, "Footnote:"), bold);
    assert_eq!(last(&wp, "Press "), plain);
    assert_eq!(last(&wp, "Exit"), bold);
    assert_eq!(last(&wp, " when done"), plain);
}

/// 5.1: the name in "Replace …? No (Yes)" is bold and underlined.
#[test]
fn the_name_in_the_replace_question_is_underlined() {
    let (o, mut wp) = Own::new("replace", false);
    for scheme in [false, true] {
        if scheme {
            wp.settings.colors = "mono".into();
            wp.theme = crate::ui::Theme::mono();
        }
        let name = o.0.join("work/a.wp").display().to_string();
        wp.push(crate::screens::YesNo::new(&format!("Replace {name}?"), false, |_, _| None).names_file());
        let row = &cells(&wp)[24];
        let t: String = row.iter().map(|c| c.ch).collect();
        assert!(t.starts_with("Replace ") && t.contains("a.wp? No (Yes)"), "{t}");
        let q = t.chars().position(|c| c == '?').unwrap();
        for (k, c) in row.iter().enumerate().take(q + 1) {
            assert_eq!(c.flags & crate::grid::F_UNDER != 0, (8..q).contains(&k), "{k} in {t}");
        }
        f(&mut wp, F::Cancel);
    }
    for q in ["Replace the current text with this version?", "Replace Existing Styles?"] {
        wp.push(crate::screens::YesNo::new(q, false, |_, _| None));
        assert!(cells(&wp)[24].iter().all(|c| c.flags & crate::grid::F_UNDER == 0), "{q}");
        f(&mut wp, F::Cancel);
    }
    // a name with wide characters, a reason behind the question
    wp.push(crate::screens::YesNo::new("Replace 日本.wp? (note)", false, |_, _| None).names_file());
    let row = &cells(&wp)[24];
    let under: String = row.iter().filter(|c| c.flags & crate::grid::F_UNDER != 0).map(|c| c.ch).filter(|c| *c > ' ').collect();
    assert_eq!(under, "日本.wp");
}

// ------------------------------------------- the search prompt (issue 61)

/// The menus of 5.1 at "-> Srch:" (measured).
#[test]
fn code_menus_at_the_search_prompt() {
    let (_o, mut wp) = Own::new("srch", false);
    let ask = |wp: &mut Wp, k: F, s: &str| {
        f(wp, F::SearchFwd);
        f(wp, k);
        keys(wp, s);
        let b = bottom(wp);
        while wp.has_screens() {
            f(wp, F::Cancel);
        }
        b
    };
    for (k, s, want) in [
        (F::Format, "", "1 Line; 2 Page; 3 Other: 0"),
        (F::Format, "36", "-> Srch: [Ovrstk]"),
        (F::Format, "oo", "-> Srch: [Ovrstk]"),
        (F::Format, "37b", "-> Srch: [Bline]"),
        (F::Format, "185", "-> Srch:"),
        // (what a macro for an overstrike types: measured)
        (F::Format, "451H.", "-> Srch: 51H."),
        (F::Font, "21", "-> Srch: [BOLD]"),
        (F::Font, "ap", "-> Srch:"),
        (F::Font, "sb", "-> Srch: [SUBSCPT]"),
        (F::Footnote, "1u", "-> Srch: [New Ftn Num]"),
        (F::ColumnsTable, "3a", "-> Srch: [Math N]"),
        (F::MergeCodes, "3", "-> Srch: [Mrg:INPUT]"),
        (F::EndField, "", "-> Srch: [Mrg:END FIELD]"),
    ] {
        let b = ask(&mut wp, k, s);
        assert!(b.starts_with(want) && b[want.len()..].trim_start().chars().next().is_none_or(|c| c == '('), "{k:?} {s}: {b}");
    }
    assert_eq!(ask(&mut wp, F::Format, "3"), "6 Overstrike; 7 Printer Functions; 8 Underline Spaces/Tabs; 9 Border Opt: 0");
    // twice the same attribute: its end
    f(&mut wp, F::SearchFwd);
    for _ in 0..2 {
        f(&mut wp, F::Font);
        keys(&mut wp, "24");
    }
    assert!(bottom(&wp).starts_with("-> Srch: [ITALC][italc]"), "{}", bottom(&wp));
    f(&mut wp, F::Cancel);
    // the overstrike is found, also with the extras hidden
    keys(&mut wp, "ab");
    wp.ed().insert_code(Code::Fmt(crate::fmt::Fmt::Ovrstk("H.".into())));
    keys(&mut wp, "cd");
    for extras in [true, false] {
        crate::dlg::set_extras(extras);
        wp.ed().cursor = 0;
        f(&mut wp, F::SearchFwd);
        f(&mut wp, F::Format);
        keys(&mut wp, "36");
        f(&mut wp, F::SearchFwd);
        assert_eq!(wp.ed_ref().cursor, 3, "{extras}");
    }
    crate::dlg::set_extras(true);
}

/// Every name the menus put in is one the search knows as a code, and its
/// letters and numbers give the same choice.
#[test]
fn every_choice_of_the_search_menus_is_a_code() {
    let (_o, _) = Own::new("names", false);
    fn walk(m: &crate::srchmenu51::Menu, n: &mut usize) {
        use crate::srchmenu51::Go;
        for key in "123456789A".chars() {
            match m.pick(key) {
                Some(Go::M(s)) => walk(s, n),
                Some(Go::C(c)) => {
                    *n += 1;
                    let p = crate::search62::parse(&format!("[{c}]"));
                    assert!(p.len() == 1 && crate::search62::pat_of(&p[0]) == Some(c), "{c}: {p:?}");
                }
                _ => {}
            }
        }
        assert!(m.pick('0').is_none());
    }
    let mut n = 0;
    for k in [F::Format, F::Font, F::Style, F::MarkText, F::ColumnsTable, F::Footnote, F::Graphics, F::DateOutline, F::TextInOut, F::MergeCodes] {
        walk(crate::srchmenu51::menu(k).unwrap(), &mut n);
    }
    assert!(n > 90, "{n}");
}

// ------------------------------------------------ List Files, marked files

fn listed(o: &Own, six: bool) -> Wp {
    let dir = o.0.join("work");
    for n in ["one.txt", "three.txt", "two.txt"] {
        std::fs::write(dir.join(n), n).unwrap();
    }
    for n in ["one.txt", "three.txt", "two.txt"] {
        let _ = std::fs::remove_file(dir.join("sub").join(n));
    }
    let mut wp = o.wp(six);
    wp.push(Box::new(crate::filelist::FileList::open(dir, "*.txt".into())));
    while wp.last_list.as_ref().map(|l| l.2.as_str()) != Some("one.txt") {
        f(&mut wp, F::Down);
    }
    // one and three marked, the bar on two
    keys(&mut wp, "**");
    wp
}

/// Measured on the real 5.1 (the question itself on 6.2 too): with marked
/// files the question whether these are meant; No: the file at the cursor.
#[test]
fn marked_files_are_asked_about() {
    let (o, _) = Own::new("marked", false);
    // Copy
    let mut wp = listed(&o, false);
    keys(&mut wp, "8");
    assert_eq!(bottom(&wp), "Copy marked files? No (Yes)");
    keys(&mut wp, "y");
    assert_eq!(bottom(&wp), "Copy all marked files to:");
    keys(&mut wp, "sub\n");
    assert_eq!((o.at("sub/one.txt"), o.at("sub/three.txt"), o.at("sub/two.txt")), ("one.txt".into(), "three.txt".into(), String::new()));
    // … to a name that is no directory
    keys(&mut wp, "8ynew.txt\n");
    assert!(screen(&wp).contains("ERROR: Marked files must be copied to a directory or drive") && o.at("new.txt").is_empty(), "{}", screen(&wp));
    let mut wp = listed(&o, false);
    keys(&mut wp, "8n");
    assert_eq!(bottom(&wp), "Copy this file to:");
    keys(&mut wp, "sub\n");
    assert_eq!((o.at("sub/one.txt"), o.at("sub/two.txt")), (String::new(), "two.txt".into()));
    // Move: a file that is there is asked about
    for six in [false, true] {
        let mut wp = listed(&o, six);
        std::fs::write(o.0.join("work/sub/one.txt"), "old").unwrap();
        keys(&mut wp, if six { "5" } else { "3" });
        assert!(screen(&wp).contains("Move marked files?"), "{}", screen(&wp));
        keys(&mut wp, "ysub\n");
        assert!(screen(&wp).contains("one.txt?"), "{}", screen(&wp));
        keys(&mut wp, "n");
        assert_eq!((o.at("sub/one.txt"), o.at("one.txt"), o.at("sub/three.txt"), o.at("three.txt")), ("old".into(), "one.txt".into(), "three.txt".into(), String::new()), "{six}");
    }
    let mut wp = listed(&o, false);
    keys(&mut wp, "3");
    assert_eq!(bottom(&wp), "Move marked files? No (Yes)");
    keys(&mut wp, "n");
    assert!(bottom(&wp).starts_with("New name: ") && bottom(&wp).ends_with("two.txt"), "{}", bottom(&wp));
    // Delete asks twice
    let mut wp = listed(&o, false);
    keys(&mut wp, "2");
    assert_eq!(bottom(&wp), "Delete marked files? No (Yes)");
    keys(&mut wp, "y");
    assert_eq!(bottom(&wp), "Marked files will be deleted.  Continue? No (Yes)");
    keys(&mut wp, "n");
    assert_eq!(o.at("one.txt"), "one.txt");
    keys(&mut wp, "2yy");
    assert_eq!((o.at("one.txt"), o.at("three.txt"), o.at("two.txt")), (String::new(), String::new(), "two.txt".into()));
    // No: the file at the cursor, its name underlined
    let mut wp = listed(&o, false);
    keys(&mut wp, "2n");
    assert!(bottom(&wp).starts_with("Delete ") && bottom(&wp).ends_with("two.txt? No (Yes)"), "{}", bottom(&wp));
    let c = cells(&wp)[24].clone();
    assert!(c[7].flags & crate::grid::F_UNDER != 0 && c[6].flags & crate::grid::F_UNDER == 0);
    keys(&mut wp, "y");
    assert_eq!((o.at("one.txt"), o.at("two.txt")), ("one.txt".into(), String::new()));
    // Print
    let mut wp = listed(&o, false);
    keys(&mut wp, "4");
    assert_eq!(bottom(&wp), "Print marked files? No (Yes)");
    keys(&mut wp, "n");
    assert!(bottom(&wp).starts_with("Print ") && bottom(&wp).ends_with("two.txt? No (Yes)"), "{}", bottom(&wp));
    keys(&mut wp, "y");
    assert_eq!(bottom(&wp), "Page(s): (All)");
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("*one.txt") && bottom(&wp).starts_with("7 Other"), "{}", screen(&wp));
    keys(&mut wp, "4y");
    assert_eq!(bottom(&wp), "Page(s): (All)");
    f(&mut wp, F::Enter);
    assert!(wp.message.as_deref().is_some_and(|m| m.contains("1 page(s)")), "{:?}", wp.message);
    keys(&mut wp, "4y7\n");
    assert!(wp.message.as_deref().is_some_and(|m| m.contains("No pages in that range")), "{:?}", wp.message);
}

// ------------------------------------------------ master document, macros

/// Expand with a subdocument that is not there (5.1, measured): asked with
/// its name; Enter leaves it out, another name takes its place.
#[test]
fn a_missing_subdocument_is_asked_for() {
    use crate::doc::Mark;
    let (o, mut wp) = Own::new("subdoc", false);
    let sub = |n: &str| El::Code(Code::Mark(Mark::Subdoc(n.into())));
    let mut d = crate::doc::Document::new();
    d.els = "inner".chars().map(El::Ch).collect();
    crate::fileio::save(&o.0.join("work/yes.docx"), &d).unwrap();
    let els = vec![sub("no1.docx"), sub("no2.docx"), sub("yes.docx"), El::Ch('z')];
    let start = |wp: &mut Wp| {
        wp.ed().set_els(els.clone());
        f(wp, F::MarkText);
        keys(wp, "63");
    };
    let names = |wp: &Wp| -> Vec<String> {
        wp.ed_ref().doc.els.iter().filter_map(|e| match e {
            El::Code(Code::Mark(Mark::Subdoc(n))) => Some(format!("-{n}")),
            El::Code(Code::Mark(Mark::SubdocStart(n))) => Some(format!("+{n}")),
            _ => None,
        }).collect()
    };
    start(&mut wp);
    assert_eq!(bottom(&wp), "Subdoc not found (Press Enter to skip): no1.docx");
    keys(&mut wp, "yes.docx\n");
    assert_eq!(bottom(&wp), "Subdoc not found (Press Enter to skip): no2.docx");
    keys(&mut wp, "\n");
    assert!(!wp.has_screens());
    assert_eq!(names(&wp), ["+yes.docx", "-no2.docx", "+yes.docx"]);
    // one Undo takes all of it back
    wp.ed().undo();
    assert_eq!(wp.ed_ref().doc.els, els);
    // a name that is not there either is asked about again; Cancel ends
    start(&mut wp);
    keys(&mut wp, "no3.docx\n");
    assert_eq!(bottom(&wp), "Subdoc not found (Press Enter to skip): no3.docx");
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens());
    assert!(names(&wp).iter().all(|n| n.starts_with('-')), "{:?}", names(&wp));
}

/// Condense never writes over a file it cannot read.
#[test]
fn condense_leaves_a_file_it_cannot_read() {
    let (o, wp) = Own::new("condense", false);
    let p = o.0.join("work/bad.docx");
    let mut d = crate::doc::Document::from_text("old");
    d.password = Some("secret".into());
    crate::fileio::save(&p, &d).unwrap();
    let was = std::fs::read(&p).unwrap();
    let sub: Vec<El> = "new".chars().map(El::Ch).collect();
    if crate::fileio::load(&p).is_err() {
        assert!(crate::marktext::save_sub(&wp, &p, &sub).is_err());
        assert!(std::fs::read(&p).unwrap() == was);
    } else {
        panic!("the file was read");
    }
    let q = o.0.join("work/new.docx");
    crate::marktext::save_sub(&wp, &q, &sub).unwrap();
    assert!(q.is_file());
}

/// The date format with seconds (C in the box of 6.2).
#[test]
fn a_time_with_seconds() {
    let _own = Own::new("secs", true);
    let s = crate::menus::format_date("%7:%9:%s", false);
    let v: Vec<u32> = s.split(':').map(|x| x.parse().unwrap()).collect();
    assert!(s.len() == 8 && v[0] < 24 && v[1] < 60 && v[2] < 60, "{s}");
    // a given time has no seconds, nothing else changes
    assert_eq!(crate::menus::format_date_of("(%s) %7", false, (2024, 3, 5, 9, 7, 2)), "(%s) 09");
}

/// The Outline box on 40 columns shows all four groups, and no screen is
/// too small for it.
#[test]
fn the_outline_box_on_a_narrow_screen() {
    let (_o, _) = Own::new("obox", true);
    for (cols, rows) in [(40, 25), (60, 25), (80, 25), (72, 20), (20, 8), (10, 4)] {
        let mut wp = Wp::new(cols, rows);
        wp.push(crate::outline62::open());
        assert!(wp.has_screens());
        let s = screen(&wp);
        if cols >= 40 && rows >= 25 {
            for w in ["1. Begin New Outline...", "3. Outline Style...", "6. Adjust Levels", "Next Level (Tab)", "Change to Outline Level (Ctrl+T)", "9. Hide/Show", "- Hide Family", "Show Levels", "Hide Body Text", "M. Move/Copy", "Move Family", "Paste", "7. [ ] Display Outline Bar", "8. [ ] Edit in Outline Mode (Ctrl+O)", "OK", "Cancel"] {
                assert!(s.contains(w), "{cols}: no {w}\n{s}");
            }
        }
        for k in ["9", "m", "6", "2", "4"] {
            keys(&mut wp, k);
            screen(&wp);
            f(&mut wp, F::Cancel);
            if !wp.has_screens() {
                wp.push(crate::outline62::open());
            }
        }
    }
}

// ------------------------------------------- attributes turned on and off

/// The codes of the document: B U I L F for Bold, Underline, Italics, Large,
/// Fine; `[B]` on, `[b]` off.
fn shown(els: &[El]) -> String {
    els.iter()
        .map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::HRt) => "/".into(),
            El::Code(c) => c.attr().map_or("?".into(), |(a, on)| {
                let l = match a {
                    Attr::Bold => 'b',
                    Attr::Underline => 'u',
                    Attr::Italic => 'i',
                    Attr::Large => 'l',
                    Attr::Fine => 'f',
                    _ => '?',
                };
                format!("[{}]", if on { l.to_ascii_uppercase() } else { l })
            }),
        })
        .collect()
}

/// Types `s` into an empty document: B U I L F turn an attribute on or off,
/// `<` is Left, `>` Right, `/` Enter, `{` Block, small letters are text.
fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        match c {
            'B' => f(wp, F::Bold),
            'U' => f(wp, F::Underline),
            'I' => wp.ed().toggle_attr(Attr::Italic),
            'L' => wp.ed().toggle_attr(Attr::Large),
            'F' => wp.ed().toggle_attr(Attr::Fine),
            '<' => f(wp, F::Left),
            '>' => f(wp, F::Right),
            '/' => f(wp, F::Enter),
            '{' => f(wp, F::Block),
            c => keys(wp, &c.to_string()),
        }
    }
}

fn attribute_cases(six: bool, cases: &[(&str, &str)]) {
    let (o, _) = Own::new(if six { "attr62" } else { "attr51" }, six);
    let mut bad = String::new();
    for (k, want) in cases {
        let mut wp = o.wp(six);
        typed(&mut wp, k);
        let got = shown(&wp.ed_ref().doc.els);
        if got != *want {
            bad += &format!("{k}: {got}, measured {want}\n");
        }
        // Undo takes all of it back
        for _ in 0..40 {
            wp.ed().undo();
        }
        if !wp.ed_ref().doc.els.is_empty() {
            bad += &format!("{k}: Undo leaves {}\n", shown(&wp.ed_ref().doc.els));
        }
    }
    assert!(bad.is_empty(), "{bad}");
}

/// Each case typed into the real 5.1 and read in Reveal Codes.
#[test]
fn attributes_turned_off_and_on_in_51() {
    attribute_cases(
        false,
        &[
            // the everyday ones
            ("BaBb", "[B]a[b]b"),
            ("BaUbUBc", "[B]a[U]b[u][b]c"),
            ("Ba/Bb", "[B]a/[b]b"),
            ("BBx", "x"),
            // off in the other order: the off-code goes to the cursor
            ("BaUbBc", "[B]a[U]b[b]c[u]"),
            ("BaUbBcUd", "[B]a[U]b[b]c[u]d"),
            ("BUBx", "[B][U][b]x[u]"),
            ("BUBUx", "[B][U][b][u]x"),
            ("BaUBb", "[B]a[U][b]b[u]"),
            ("BaUbIcUd", "[B]a[U]b[I]c[u]d[i][b]"),
            ("BaUbIcBd", "[B]a[U]b[I]c[b]d[i][u]"),
            // on and off with nothing between
            ("BUUx", "[B]x[b]"),
            ("UaBBb", "[U]ab[u]"),
            // off and on again
            ("BaBBb", "[B]a[b][B]b[b]"),
            ("BaBBBb", "[B]a[b]b"),
            ("BaBbBc", "[B]a[b]b[B]c[b]"),
            ("BaUbUUc", "[B]a[U]b[u][U]c[u][b]"),
            ("BaUbBBc", "[B]a[U]b[b][B]c[b][u]"),
            ("BaUbBUBc", "[B]a[U]b[b][u][B]c[b]"),
            ("BaUbBUUc", "[B]a[U]b[b][u][U]c[u]"),
            // sizes
            ("LaBbLc", "[L]a[B]b[l]c[b]"),
            ("LaFc", "[L]a[F]c[f][l]"),
            ("LaFbFcLd", "[L]a[F]b[f]c[l]d"),
            // inside the text
            ("Bab<Bx", "[B]a[b]x[B]b[b]"),
            ("Bab<BBx", "[B]a[b][B]x[b][B]b[b]"),
            ("BaUbc<Bx", "[B]a[U]b[b]x[B]c[u][b]"),
            ("Bab<UxBy", "[B]a[U]x[b]y[B][u]b[b]"),
            ("Bab<<Bx", "[B][b]x[B]ab[b]"),
            ("xy<BaUbBc", "x[B]a[U]b[b]c[u]y"),
            ("xy<BaBBb", "x[B]a[b][B]b[b]y"),
        ],
    );
}

/// The same on the real 6.2, which drops the codes that do nothing.
#[test]
fn attributes_turned_off_and_on_in_62() {
    attribute_cases(
        true,
        &[
            ("BaBb", "[B]a[b]b"),
            ("BaUbUBc", "[B]a[U]b[u][b]c"),
            ("BBx", "x"),
            ("BaUbBc", "[B]a[U]b[b]c[u]"),
            ("BUBx", "[U]x[u]"),
            ("BUBUx", "x"),
            ("BaUBb", "[B]a[U][b]b[u]"),
            ("BaUbIcUd", "[B]a[U]b[I]c[u]d[i][b]"),
            ("BaUbIcBd", "[B]a[U]b[I]c[b]d[i][u]"),
            ("BaBBb", "[B]ab[b]"),
            ("BaBBBb", "[B]a[b]b"),
            ("BaBbBBc", "[B]a[b]bc"),
            ("BaUbUUc", "[B]a[U]bc[u][b]"),
            ("BaUbBBc", "[B]a[U]bc[b][u]"),
            ("BaUbBUBc", "[B]a[U]b[u]c[b]"),
            ("BaUbUBBc", "[B]a[U]b[u]c[b]"),
            ("BaUbBUUc", "[B]a[U]b[b]c[u]"),
            ("Bab<Bx", "[B]a[b]x[B]b[b]"),
            ("Bab<BBx", "[B]axb[b]"),
            ("Bab<<Bx", "x[B]ab[b]"),
            ("Bab<UxBy", "[B]a[U]x[b]y[B][u]b[b]"),
            ("Ba>Bx", "[B]ax[b]"),
        ],
    );
}

/// What Pos shows: the attributes of the next letter typed.
#[test]
fn pos_shows_the_attributes_left_on() {
    for six in [false, true] {
        let (_o, mut wp) = Own::new("attrpos", six);
        typed(&mut wp, "BaUb");
        assert_eq!(wp.ed_ref().doc.attrs_at(wp.ed_ref().cursor), attrs(&[Attr::Bold, Attr::Underline]), "{six}");
        typed(&mut wp, "B");
        assert_eq!(wp.ed_ref().doc.attrs_at(wp.ed_ref().cursor), attrs(&[Attr::Underline]), "{six}");
        typed(&mut wp, "U");
        assert_eq!(wp.ed_ref().doc.attrs_at(wp.ed_ref().cursor), attrs(&[]), "{six}");
    }
}

/// Bold on a block: where the cursor is then (a letter typed shows it).
#[test]
fn the_cursor_after_bold_on_a_block() {
    for (six, k, want) in [
        // (the first Left after Block takes no letter in the real 5.1: the
        // cursor stands behind the code [Block], and that Left passes it,
        // seen in Reveal Codes, run MSbl; not the rig: Right behind
        // Block, and Left in 6.2, lose nothing.  Here Left takes the letter)
        (false, "abc{<Bx", "ab[B]xc[b]"),
        (false, "abc<<<{>>Bx", "[B]ab[b]xc"),
        (true, "abc{<<Bx", "a[B]xbc[b]"),
        (true, "abc<<<{>>Bx", "[B]abx[b]c"),
    ] {
        let (_o, mut wp) = Own::new("attrblock", six);
        typed(&mut wp, k);
        assert_eq!(shown(&wp.ed_ref().doc.els), want, "{six} {k}");
    }
}

/// Where Left and Right leave the cursor beside attribute codes, a letter
/// typed there: 5.1 passes one code with every key; 6.2 rests behind the
/// character, in front of the codes, but behind those a line starts with.
/// (Runs MSmv1, MSmv4 on the real 5.1, MSmv3, MSmv6, MSmv7 on the real 6.2,
/// and the cases of the second review, R2Ca to R2Ce.)
#[test]
fn left_and_right_beside_attribute_codes() {
    attribute_cases(
        false,
        &[
            ("BaUb<>Bc", "[B]a[U]b[b]c[u]"),
            ("xy<BaUb<>c", "x[B]a[U]bc[u][b]y"),
            ("BaUb>Bc", "[B]a[U]b[u][b]c"),
            ("BaUbB<c", "[B]a[U]bc[b][u]"),
            ("abBcBd<q", "ab[B]c[b]qd"),
            ("abBcBd<<q", "ab[B]cq[b]d"),
            ("abBcBd<<<q", "ab[B]qc[b]d"),
            ("abBcBd<<<<q", "abq[B]c[b]d"),
            ("abBcBd<<<<<q", "aqb[B]c[b]d"),
            ("abBcBd<<<<<<>>>q", "ab[B]qc[b]d"),
            ("abBcBd<<<<<<>>>>q", "ab[B]cq[b]d"),
            ("abBcBd<<<<<<>>>>>q", "ab[B]c[b]qd"),
            ("aBUcBUd<<<<q", "a[B][U]qc[b][u]d"),
            ("aBUcBUd<<<<<q", "a[B]q[U]c[b][u]d"),
            ("aBbUcBdUe<<<q", "a[B]b[U]c[b]qd[u]e"),
            ("aBbUcBdUe<<<<<<<<<>>>>>>q", "a[B]b[U]c[b]qd[u]e"),
        ],
    );
    attribute_cases(
        true,
        &[
            ("BaUb<>Bc", "[B]a[U]b[b]c[u]"),
            ("BaUbB<c", "[B]ac[U]b[b][u]"),
            ("BaUb>Bc", "[B]a[U]b[u]c[b]"),
            ("abBcBd<q", "ab[B]cq[b]d"),
            ("abBcBd<<q", "abq[B]c[b]d"),
            ("abBcBd<<<q", "aqb[B]c[b]d"),
            ("abBcBd<<<<>>q", "abq[B]c[b]d"),
            ("abBcBd<<<<>>>q", "ab[B]cq[b]d"),
            ("aBUcBUd<<q", "aq[B][U]c[b][u]d"),
            ("aBbUcBdUe<<<q", "a[B]bq[U]c[b]d[u]e"),
            ("aBbUcBdUe<<<<<>>>>q", "a[B]b[U]c[b]dq[u]e"),
            // at the start of a line behind the codes, at its end in front
            ("gh/BcdB/ef<<<q", "gh/[B]cdq[b]/ef"),
            ("gh/BcdB/ef<<<<<q", "gh/[B]qcd[b]/ef"),
            ("gh/BcdB/ef<<<<<<>q", "gh/[B]qcd[b]/ef"),
        ],
    );
    // Reveal Codes: the same place; without codes a key is a letter
    for six in [false, true] {
        let (_o, mut wp) = Own::new("beside", six);
        typed(&mut wp, "abBcBd<<");
        let at = wp.ed_ref().cursor;
        assert_eq!(at, if six { 2 } else { 4 });
        f(&mut wp, F::RevealCodes);
        assert_eq!(wp.ed_ref().cursor, at, "{six}");
        typed(&mut wp, "/abc def");
        for k in 1..8 {
            let was = wp.ed_ref().cursor;
            f(&mut wp, F::Left);
            assert_eq!(wp.ed_ref().cursor, was - 1, "{six} {k}");
        }
    }
    // Typeover in 6.2: over the letter behind the codes
    let (_o, mut wp) = Own::new("beside62", true);
    typed(&mut wp, "xyz<<<");
    wp.ed().typeover = true;
    typed(&mut wp, "BaBb");
    assert_eq!(shown(&wp.ed_ref().doc.els), "[B][b]a[B][b]bz");
}

/// Redo of an attribute key puts the cursor where the key had put it.
#[test]
fn redo_of_an_attribute_key() {
    for six in [false, true] {
        let (o, _) = Own::new("redoattr", six);
        for k in ["U", "abU", "BaU", "BaUbB", "BaBB", "BUB", "BaUbBUUB", "Bab<B", "BB"] {
            let mut wp = o.wp(six);
            typed(&mut wp, &k[..k.len() - 1]);
            let before = wp.ed_ref().doc.els.clone();
            typed(&mut wp, &k[k.len() - 1..]);
            // (only a key that changed the text has a step of its own)
            if wp.ed_ref().doc.els == before {
                continue;
            }
            let (els, at) = (wp.ed_ref().doc.els.clone(), wp.ed_ref().cursor);
            assert!(wp.ed().undo() && wp.ed().redo(), "{six} {k}");
            assert_eq!((shown(&wp.ed_ref().doc.els), wp.ed_ref().cursor), (shown(&els), at), "{six} {k}");
        }
    }
}

/// Repeat: 5.1 takes any number of digits and counts with the low 16 bits;
/// with a window a long one runs in parts, Cancel stops it.
#[test]
fn repeat_with_a_large_count() {
    let (_o, mut wp) = Own::new("repeat", false);
    let repeat = |wp: &mut Wp, n: &str, k: char| {
        f(wp, F::Esc);
        keys(wp, n);
        assert!(bottom(wp).contains(&format!("Repeat Value = {n}")), "{}", bottom(wp));
        keys(wp, &k.to_string());
    };
    repeat(&mut wp, "65536", 'a');
    assert!(wp.ed_ref().doc.els.is_empty());
    repeat(&mut wp, "65539", 'c');
    assert_eq!(text62(&wp), "ccc");
    repeat(&mut wp, "66536", 'a');
    assert_eq!(wp.ed_ref().doc.els.len(), 3 + 1000);
    crate::ui::REPEAT_IN_STEPS.with(|s| s.set(true));
    repeat(&mut wp, "65535", 'b');
    let some = wp.ed_ref().doc.els.len();
    assert!(some > 1003 && some < 1003 + 65535 && wp.repeat_rest.is_some());
    crate::pump(&mut wp);
    keys(&mut wp, "z");
    let more = wp.ed_ref().doc.els.len();
    assert!(more > some);
    // the mouse and a dropped file wait for no place in the middle of it
    let at = wp.ed_ref().cursor;
    wp.mouse(crate::ui::MouseKind::Down, 3, 3);
    wp.mouse(crate::ui::MouseKind::Up, 3, 3);
    let p = _o.0.join("work").join("maria.txt");
    std::fs::write(&p, "Maria").unwrap();
    let docs = wp.ed_ref().path.clone();
    wp.open_dropped(&p);
    assert!(wp.ed_ref().cursor == at && wp.ed_ref().path == docs && !wp.has_screens());
    // Cancel ends it; the keys pressed meanwhile come after it, as when it
    // ends by itself
    f(&mut wp, F::Cancel);
    assert!(wp.repeat_rest.is_none() && !crate::pump(&mut wp));
    assert_eq!(wp.ed_ref().doc.els.len(), more + 1);
    keys(&mut wp, "y");
    assert_eq!(wp.ed_ref().doc.els.len(), more + 2);
    assert!(text62(&wp).ends_with("bzy"));
    crate::ui::REPEAT_IN_STEPS.with(|s| s.set(false));
}

// ------------------------------------------------------ small differences

/// 5.1 shows no position beside "* Not found *"; in the text of a note
/// two blanks stand behind the colon, and 6.2 names the key F7.
#[test]
fn not_found_alone_and_the_line_of_a_note() {
    for six in [false, true] {
        let (_o, mut wp) = Own::new("small", six);
        wp.flash("* Not found *");
        assert_eq!(bottom(&wp).contains("Doc 1"), six, "{}", bottom(&wp));
        wp.message = None;
        crate::subedit::open(&mut wp, "Header A", vec![], false, |_, _| {});
        let s = screen(&wp);
        let l = s.lines().find(|l| l.starts_with("Header A:")).unwrap_or_else(|| panic!("{s}"));
        assert!(l.starts_with(if six { "Header A:  Press F7 when done." } else { "Header A:  Press Exit when done" }), "{l}");
        assert_eq!(l.contains("Doc 1 Pg 1"), six, "{l}");
    }
}

/// F5 at the field of FIELD (6.2): a data file, the list of its names.
#[test]
fn field_names_from_a_data_file() {
    let (o, mut wp) = Own::new("fnames", true);
    std::fs::write(o.0.join("work/d.csv"), "Name,City,Zip,Größe,Straße,Prénom,Post Code\nMaria,Rom,1,10,Weg 1,Zoé,12\n").unwrap();
    let open = |wp: &mut Wp| {
        let b = crate::merge::pick_command(wp, "FIELD").unwrap();
        wp.push(b);
        assert!(screen(wp).contains("List Field Names... F5"), "{}", screen(wp));
        f(wp, F::List);
        assert!(screen(wp).contains("Data File Name"), "{}", screen(wp));
    };
    open(&mut wp);
    keys(&mut wp, "none.csv");
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("Parameter Entry"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    f(&mut wp, F::Esc);
    open(&mut wp);
    keys(&mut wp, "d.csv");
    f(&mut wp, F::Enter);
    let s = screen(&wp);
    let at = |w: &str| s.find(w).unwrap_or_else(|| panic!("no {w}\n{s}"));
    assert!(at("CITY") < at("NAME ") && at("NAME ") < at("ZIP") && s.contains("Change Data File... F4"), "{s}");
    keys(&mut wp, "n");
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens());
    // (as the file spells it: the merge finds a name by its ASCII letters
    // in either case, GRÖSSE is not Größe)
    assert_eq!(text62(&wp), "FIELD(Name)");
    let data = crate::merge::Data::from_rows(vec![vec!["Größe".into(), "Straße".into(), "Prénom".into(), "Post Code".into()], vec!["10".into(), "Weg 1".into(), "Zoé".into(), "12".into()]]);
    for (typed, name, value) in [("grö", "Größe", "10"), ("str", "Straße", "Weg 1"), ("pré", "Prénom", "Zoé"), ("post ", "Post Code", "12")] {
        wp.ed().doc.els.clear();
        wp.ed().cursor = 0;
        wp.after_edit();
        open(&mut wp);
        keys(&mut wp, "d.csv");
        f(&mut wp, F::Enter);
        assert!(screen(&wp).contains(&name.to_uppercase()), "{}", screen(&wp));
        keys(&mut wp, typed);
        f(&mut wp, F::Enter);
        assert_eq!(text62(&wp), format!("FIELD({name})"));
        assert_eq!(data.field(0, name).map(|e| shown(e)), Some(value.to_string()));
    }
}

// ------------------------------------------------------------- Legal 2

/// Legal 2 of 6.2: from the second level on two digits (1.01 … 1.09, 1.10).
#[test]
fn legal_2_has_a_leading_zero() {
    let d = crate::styles::legal_2();
    let n = |k: usize, v: u32| crate::styles::fmt_number(v, d.levels[k].fmt);
    assert_eq!((n(0, 1), n(1, 1), n(1, 9), n(1, 10), n(2, 1)), ("1".into(), "01".into(), "09".into(), "10".into(), "01".into()));
    assert_eq!(crate::styles_sys::outline_def("Legal 2"), Some(d));
}

/// Word and OpenDocument keep Legal 2; RTF has it as a list with its
/// numbers; the 5.1 and 6.x files get the
/// numbers as text.
#[test]
fn legal_2_in_files() {
    use crate::doc::NumFmt;
    let (o, _) = Own::new("legal2", true);
    let mut d = crate::doc::Document::default();
    d.els = vec![El::Code(Code::ParNumDef(crate::styles::legal_2()))];
    for l in [1u8, 2, 2, 3] {
        d.els.extend([El::Code(Code::ParNum(Some(l))), El::Ch('x'), El::Code(Code::HRt)]);
    }
    for ext in ["docx", "odt", "rtf", "wpd", "5.wpd"] {
        let p = o.0.join(format!("work/l.{ext}"));
        if ext == "5.wpd" {
            std::fs::write(&p, crate::wp5w::report(&d).0).unwrap();
        } else {
            crate::fileio::save(&p, &d).unwrap();
        }
        let back = crate::fileio::load(&p).unwrap();
        let def = back.els.iter().find_map(|e| match e {
            El::Code(Code::ParNumDef(d)) => Some(d.levels[1].fmt),
            _ => None,
        });
        let text = back.plain_text(0, back.len());
        if ext.ends_with("wpd") || ext == "rtf" {
            // (an RTF file read here has its list numbers as text)
            assert!(text.contains("1.02") && text.contains("1.02.01"), "{ext}: {text}\n{:?}", back.els);
        } else {
            assert_eq!(def, Some(NumFmt::Decimal2), "{ext}: {text}");
        }
    }
}

// --------------------------------------------- date codes in other files

/// `[Date:…]` in Word, RTF and OpenDocument files is a live field with the
/// nearest format, and comes back as the code; in 6.x files with its format.
#[test]
fn date_codes_in_files() {
    let (o, _) = Own::new("dates", false);
    let formats = ["3 1, 4", "2/1/5", "%3 1, 4", "1 3 4", "6, 3 1, 4", "8:9 0", "%1%35", "3 1, 4 (8:90)", "4-%2-%1", "%7:%9:%s", "%6 1. 3 4, 7:9 Uhr"];
    for f in formats {
        let mut d = crate::doc::Document::default();
        d.els = vec![El::Ch('a'), El::Code(Code::DateCode(f.into())), El::Ch('b')];
        let today = crate::menus::format_date(f, false);
        for ext in ["docx", "odt", "fodt", "rtf", "wpd"] {
            let p = o.0.join(format!("work/d.{ext}"));
            crate::fileio::save(&p, &d).unwrap();
            let back = crate::fileio::load(&p).unwrap();
            let got: Vec<String> = back.els.iter().filter_map(|e| if let El::Code(Code::DateCode(f)) = e { Some(f.replace("%9", "9")) } else { None }).collect();
            assert_eq!(got, [f.replace("%9", "9")], "{ext}: {:?}", back.els);
            assert_eq!(back.plain_text(0, back.len()).trim(), "ab", "{ext}");
        }
        if !f.contains('9') {
            let p = o.0.join("work/d.rtf");
            assert!(std::fs::read_to_string(&p).unwrap().contains(&format!("{{\\fldrslt{{{today}}}}}")), "{f}");
        }
    }
    // 5.1: the token of the seconds goes, text that looks like it stays
    let mut d = crate::doc::Document::default();
    d.els = vec![El::Code(Code::DateCode("7:9:%s".into())), El::Code(Code::DateCode("%sure 4".into()))];
    let p = o.0.join("work/d5.wpd");
    std::fs::write(&p, crate::wp5w::report(&d).0).unwrap();
    let back = crate::fileio::load(&p).unwrap();
    let got: Vec<&El> = back.els.iter().filter(|e| matches!(e, El::Code(Code::DateCode(_)))).collect();
    assert_eq!(got, [&El::Code(Code::DateCode("7:9".into())), &El::Code(Code::DateCode("%sure 4".into()))]);
    assert!(crate::menus::format_date("%sure", false) == "%sure" && !crate::menus::format_date("9:%s", false).contains('%'));
}

#[test]
fn date_fields_of_word() {
    use crate::datefmt51::{from_word, word_instr};
    assert_eq!(word_instr("6, 3 1, 4 (8:90)"), "DATE \\@ \"dddd, MMMM d, yyyy (h:mmam/pm)\"");
    assert_eq!(word_instr("1 Uhr ab 7"), "DATE \\@ \"d 'Uhr ab 'H\"");
    for (i, f) in [
        (" DATE \\@ \"d. MMMM yyyy\" \\* MERGEFORMAT ", Some("1. 3 4")),
        ("TIME \\@ \"HH:mm:ss\"", Some("%7:9:%s")),
        ("DATE", Some("2/1/4")),
        ("date \\@ yyyy-MM-dd", Some("4-%2-%1")),
        ("DATE \\@ \"'Q1' yyyy\"", None),
        ("DATE \\h", None),
        ("CREATEDATE \\@ \"d\"", None),
        ("PAGE", None),
    ] {
        assert_eq!(from_word(i).as_deref(), f, "{i}");
    }
}

/// The group D4/22 of the real 6.2 (`[Hour(24)0#]:[Minute0#]:[Second0#]`).
#[test]
fn date_formats_of_62() {
    use crate::datefmt51::{Part, code6, from_code6};
    let v: Vec<u8> = crate::datefmt51::parts("%7:9:%s").iter().filter_map(|p| if let Part::Date(c, z) = p { Some(code6(*c, *z)) } else { None }).collect();
    assert_eq!(v, [0x1B, 0x21, 0x24]);
    let all: Vec<Option<Part>> = [0x01, 0x06, 0x0E, 0x1C, 0x28].map(from_code6).into();
    assert_eq!(all, [('6', '0'), ('1', '_'), ('2', '_'), ('7', '_'), ('0', ' ')].map(|(c, z)| Some(Part::Date(c, z))));
}

/// A status line that only looks like one that names a key.
#[test]
fn odd_status_lines_are_drawn() {
    for six in [false, true] {
        let (_o, mut wp) = Own::new("odd", six);
        for t in ["ress Exit when done", "éress Exit when done", "…ress Reveal Codes to restore", "ress Enter to retrieve", "Press Exit when done", "日本 Press Exit when done é", "Press Enter to retrieve Press Enter to retrieve", "Press Exit when", "ress F7 when done", ""] {
            wp.flash(t);
            assert!(bottom(&wp).starts_with(t), "{t}: {}", bottom(&wp));
        }
        let bold = is(wp.theme.bold);
        wp.flash("éress Exit when done");
        assert_eq!(style_of(&wp, 24, "when"), bold);
        wp.flash("A: Press Exit when done");
        assert!(style_of(&wp, 24, "Exit") == bold && style_of(&wp, 24, "when") == is(wp.theme.normal));
    }
}

/// With the extras hidden a name in brackets that is typed is text, as in
/// 5.1 (measured); the keys and the menus put in codes.
#[test]
fn typed_brackets_are_text_with_the_extras_hidden() {
    let (_o, mut wp) = Own::new("brackets", false);
    let start = |wp: &mut Wp| {
        wp.ed().doc.els.clear();
        wp.ed().cursor = 0;
        wp.after_edit();
        f(wp, F::Bold);
        keys(wp, "a");
        f(wp, F::Bold);
        keys(wp, "[BOLD]b");
        wp.ed().cursor = 0;
    };
    let replace = |wp: &mut Wp, typed: bool| {
        f(wp, F::Replace);
        keys(wp, "n");
        if typed {
            keys(wp, "[BOLD]");
        } else {
            f(wp, F::Bold);
        }
        assert!(bottom(wp).contains("-> Srch: [BOLD]"), "{}", bottom(wp));
        f(wp, F::SearchFwd);
        keys(wp, "x");
        f(wp, F::SearchFwd);
    };
    crate::dlg::set_extras(false);
    start(&mut wp);
    replace(&mut wp, true);
    assert_eq!(shown(&wp.ed_ref().doc.els), "[B]a[b]xb");
    // the search before is offered again as text
    wp.ed().cursor = 0;
    start(&mut wp);
    for _ in 0..2 {
        wp.ed().cursor = 0;
        f(&mut wp, F::SearchFwd);
        if wp.last_search.is_empty() {
            keys(&mut wp, "[BOLD]");
        }
        f(&mut wp, F::SearchFwd);
        assert_eq!(wp.ed_ref().cursor, 9);
    }
    start(&mut wp);
    replace(&mut wp, false);
    assert!(shown(&wp.ed_ref().doc.els).contains("xa"), "{}", shown(&wp.ed_ref().doc.els));
    // the extras shown: a typed name is a code
    crate::dlg::set_extras(true);
    start(&mut wp);
    replace(&mut wp, true);
    assert!(shown(&wp.ed_ref().doc.els).ends_with("[BOLD]b"), "{}", shown(&wp.ed_ref().doc.els));
}

// ------------------------------------------- blocks with half a pair

fn paired(els: &[El]) -> bool {
    let mut on = AttrSet::default();
    for (a, o) in els.iter().filter_map(|e| e.code().and_then(|c| c.attr())) {
        if on.has(a) == o {
            return false;
        }
        on.set(a, o);
    }
    on.0 == 0
}

/// Everything but the attribute codes, each with its attributes.
fn letters(els: &[El]) -> Vec<(El, u32)> {
    let mut on = AttrSet::default();
    let mut v = vec![];
    for e in els {
        match e.code().and_then(|c| c.attr()) {
            Some((a, o)) => on.set(a, o),
            None => v.push((e.clone(), on.0)),
        }
    }
    v
}

fn move_block(wp: &mut Wp, six: bool, copy: bool) {
    if six {
        f(wp, F::Other(if copy { crate::keys::K62_COPY_PASTE } else { crate::keys::K62_CUT_PASTE }));
    } else {
        f(wp, F::Move);
        keys(wp, if copy { "12" } else { "11" });
    }
}

/// A block with one half of an attribute pair: what it takes along and what
/// it leaves are whole pairs, every letter as it was (runs MSbk1 and MSbk4
/// on the real 5.1, MSbk2 and MSbk3 on the real 6.2).
#[test]
fn a_block_takes_whole_attribute_pairs() {
    for six in [false, true] {
        let (o, _) = Own::new("wholepairs", six);
        // (els of the block, what it takes, what it leaves)
        for (s, e, takes, leaves) in [
            (3, 6, "[B]cd[b]", "ab  ef"),
            (5, 10, "[B]d[b] ef", "ab [B]c[b]"),
            (1, 5, "b [B]c[b]", "a[B]d[b] ef"),
            (4, 6, "[B]cd[b]", "ab  ef"),
            (0, 10, "ab [B]cd[b] ef", ""),
            // only one code of the pair (run MSbk5)
            (3, 4, "[B][b]", "ab [B]cd[b] ef"),
            (6, 7, "", "ab [B]cd[b] ef"),
            (4, 7, "[B]cd[b]", "ab  ef"),
        ] {
            let make = || {
                let mut wp = o.wp(six);
                typed(&mut wp, "ab BcdB ef");
                wp.ed().block_anchor = Some(s);
                wp.ed().cursor = e;
                wp
            };
            let mut wp = make();
            assert_eq!(shown(&wp.ed_ref().block_els().unwrap()), takes, "{six} {s} {e}");
            wp.ed().delete_block();
            // (an empty pair may stay where the text was, as in 5.1)
            assert_eq!(shown(&wp.ed_ref().doc.els).replace("[B][b]", ""), leaves, "{six} {s} {e}");
            wp.ed().undelete_restore(0);
            assert!(paired(&wp.ed_ref().doc.els), "{six} {s} {e}");
            assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "ab cd ef");
            // Undelete at the end of the text
            let mut wp = make();
            wp.ed().delete_block();
            wp.ed().cursor = wp.ed_ref().doc.els.len();
            typed(&mut wp, "x");
            wp.ed().undelete_restore(0);
            let got = shown(&wp.ed_ref().doc.els).replace("[B][b]", "");
            assert!(got == format!("{leaves}x{takes}").replace("[B][b]", "") || leaves.ends_with("[b]") && paired(&wp.ed_ref().doc.els), "{six} {s} {e} {got}");
            for copy in [false, true] {
                let mut wp = make();
                move_block(&mut wp, six, copy);
                wp.ed().cursor = 0;
                f(&mut wp, F::Enter);
                let left = if copy { "ab [B]cd[b] ef" } else { leaves };
                let got = shown(&wp.ed_ref().doc.els).replace("[B][b]", "");
                assert_eq!(got, format!("{takes}{left}").replace("[B][b]", ""), "{six} {s} {e} {copy}");
                // what is typed in front of the text behind stays plain
                assert_eq!(wp.ed_ref().doc.attrs_at(wp.ed_ref().doc.els.len()).0, 0);
            }
        }
    }
}

/// 6.2 asks nothing about attribute codes: Delete takes the letter behind
/// them, Backspace what stands in front (runs MSmv6, R3Amv1).
#[test]
fn delete_and_backspace_beside_codes_in_62() {
    let (o, _) = Own::new("del62", true);
    for (k, d, want) in [
        ("abBcdBef<<", 1, "ab[B]cd[b]f"),
        ("abBcdBef<<<<", 1, "ab[B]d[b]ef"),
        ("abBcdBef<<", 2, "ab[B]cd[b]"),
        ("abBcdB", 1, "ab[B]cd[b]"),
        ("gh/BcdBef<<<<", -1, "gh[B]cd[b]ef"),
        ("abBcdBef<<", -1, "ab[B]c[b]ef"),
    ] {
        let mut wp = o.wp(true);
        typed(&mut wp, k);
        for _ in 0..i32::abs(d) {
            f(&mut wp, if d > 0 { F::Del } else { F::Backspace });
            assert!(!wp.has_screens(), "{k}");
        }
        assert_eq!(shown(&wp.ed_ref().doc.els), want, "{k} {d}");
    }
}

/// Opening and closing Reveal Codes leaves the cursor where it is, at every
/// place in front of, between and behind attribute codes.
#[test]
fn reveal_codes_never_moves_the_cursor() {
    for six in [false, true] {
        let (o, _) = Own::new("revealkeeps", six);
        let mut wp = o.wp(six);
        typed(&mut wp, "abBUcdUBef/BgBh/BUIxIUB");
        for i in 0..=wp.ed_ref().doc.els.len() {
            for _ in 0..2 {
                wp.ed().cursor = i;
                f(&mut wp, F::RevealCodes);
                assert_eq!(wp.ed_ref().cursor, i, "{six}");
                f(&mut wp, F::RevealCodes);
                assert_eq!(wp.ed_ref().cursor, i, "{six}");
            }
        }
    }
}

/// End, Up and Down of 6.2 rest in front of the codes, as its arrows do
/// (run R3Amv1); 5.1 is as before.
#[test]
fn end_up_and_down_beside_codes_in_62() {
    let (o, _) = Own::new("endup", true);
    for (k, func, want) in [("BcdB<<", F::End, "[B]cdq[b]"), ("aBbB/cd<", F::Up, "aq[B]b[b]/cd"), ("cd/aBbB<<<<", F::Down, "cd/aq[B]b[b]")] {
        let mut wp = o.wp(true);
        typed(&mut wp, k);
        f(&mut wp, func);
        typed(&mut wp, "q");
        assert_eq!(shown(&wp.ed_ref().doc.els), want, "{k}");
    }
    // Underline on a block round a bold word: nested
    let mut wp = o.wp(true);
    typed(&mut wp, "abBcdBef");
    wp.ed().block_anchor = Some(2);
    wp.ed().cursor = 5;
    f(&mut wp, F::Underline);
    assert_eq!(shown(&wp.ed_ref().doc.els), "ab[B][U]cd[u][b]ef");
}

/// Bold on a block of which a part is bold already: all of it is bold, and
/// what is bold behind it stays so (runs MSab1, MSab2).
#[test]
fn bold_on_a_block_that_is_partly_bold() {
    let (o, _) = Own::new("partbold", false);
    for (s, e, want) in [(0, 10, "[B]xy cd ef[b]"), (0, 5, "[B]xy cd[b] ef"), (4, 10, "xy [B]cd ef[b]"), (4, 5, "xy [B]cd[b] ef")] {
        let mut wp = o.wp(false);
        typed(&mut wp, "xy BcdB ef");
        wp.ed().block_anchor = Some(s);
        wp.ed().cursor = e;
        f(&mut wp, F::Bold);
        assert_eq!(shown(&wp.ed_ref().doc.els), want, "{s} {e}");
    }
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Block, Move, Copy, Delete, Undelete, Paste, a block file, Undo and Redo
/// among letters and attribute keys: after every key all attributes are in
/// pairs, and the text outside the piece keeps what it had on every letter.
#[test]
fn blocks_among_attributes_fuzz() {
    let seeds: u64 = std::env::var("MS_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
    let mut bad = vec![];
    for six in [false, true] {
        let (o, _) = Own::new(&format!("blockfuzz{six}"), six);
        let file = o.0.join("work").join("piece.wp5");
        for seed in 1..=seeds {
            let mut r = Rng(seed * 0x2545_F491_4F6C_DD1D | 1);
            let mut wp = o.wp(six);
            let mut hist = String::new();
            let mut held: Option<Vec<(El, u32)>> = None;
            let _ = std::fs::remove_file(&file);
            let mut saved: Option<Vec<(El, u32)>> = None;
            for _ in 0..50 {
                let was = letters(&wp.ed_ref().doc.els);
                // (letters in front of the cursor and of the block's start)
                let count = |wp: &Wp, i: usize| letters(&wp.ed_ref().doc.els[..i]).len();
                let c = count(&wp, wp.ed_ref().cursor);
                let block = wp.ed_ref().block_range().map(|(s, e)| (count(&wp, s), count(&wp, e)));
                // what must be there afterwards: (at, taken out, put in)
                let mut want: Option<(usize, usize, Vec<(El, u32)>)> = None;
                let k = r.below(26);
                let name: String = match (k, block) {
                    (0..=5, _) => {
                        let s = ["a", "b", "c", " ", "d", "/"][k];
                        if block.is_some() { f(&mut wp, F::Cancel) }
                        typed(&mut wp, s);
                        s.into()
                    }
                    (6 | 7, _) => { typed(&mut wp, "B"); "B".into() }
                    (8, _) => { typed(&mut wp, "U"); "U".into() }
                    (9..=11, _) => { typed(&mut wp, "<"); "<".into() }
                    (12 | 13, _) => { typed(&mut wp, ">"); ">".into() }
                    (14, _) => { f(&mut wp, F::End); "E".into() }
                    (15, _) => { f(&mut wp, F::Up); "^".into() }
                    (16, _) => { f(&mut wp, F::RevealCodes); "R".into() }
                    (17, _) => { wp.ed().undo(); wp.after_edit(); "(Undo)".into() }
                    (18, _) => { wp.ed().redo(); wp.after_edit(); "(Redo)".into() }
                    (19..=21, None) => { typed(&mut wp, "{"); "{".into() }
                    (19 | 20, Some((s, e))) => {
                        held = Some(was[s..e].to_vec());
                        want = Some((s, e, vec![]));
                        move_block(&mut wp, six, false);
                        f(&mut wp, F::Cancel);
                        "(Cut)".into()
                    }
                    (21, Some((s, e))) => {
                        held = Some(was[s..e].to_vec());
                        want = Some((0, 0, vec![]));
                        move_block(&mut wp, six, true);
                        f(&mut wp, F::Cancel);
                        "(Copy)".into()
                    }
                    (22, Some((s, e))) => {
                        want = Some((s, e, vec![]));
                        wp.ed().delete_block();
                        "(Delete)".into()
                    }
                    (22 | 23, None) => {
                        if let (Some(h), Some(els)) = (&held, crate::carry::block_for(&mut wp)) {
                            want = Some((c, c, h.clone()));
                            wp.ed().insert_els(&els);
                        }
                        "(Paste)".into()
                    }
                    (24, None) => {
                        let u = wp.ed_ref().undelete.first().map(|u| letters(u));
                        if let Some(u) = u {
                            want = Some((c, c, u));
                            wp.ed().undelete_restore(0);
                        }
                        "(Undelete)".into()
                    }
                    (25, Some((s, e))) => {
                        let els = wp.ed_ref().block_els().unwrap();
                        crate::fileio::save(&file, &crate::doc::Document { els, ..Default::default() }).unwrap();
                        saved = Some(was[s..e].to_vec());
                        "(Save)".into()
                    }
                    (25, None) => {
                        if let Some(v) = &saved {
                            let d = crate::fileio::load(&file).unwrap();
                            // (the file may end with a return of its own)
                            if letters(&d.els).len() == v.len() {
                                want = Some((c, c, v.clone()));
                                wp.ed().insert_els(&d.els);
                            }
                        }
                        "(Retrieve)".into()
                    }
                    _ => String::new(),
                };
                wp.after_edit();
                hist += &name;
                let els = &wp.ed_ref().doc.els;
                let mut wrong = (!paired(els)).then_some("not paired");
                if let Some((s, e, put)) = want {
                    let got = letters(els);
                    let n = put.len();
                    if got.len() != was.len() - (e - s) + n || got[..s] != was[..s] || got[s + n..] != was[e..] {
                        wrong = Some("text outside changed");
                        hist += &format!(" <<{s} {e} {n}; {:?}>>", was.iter().map(|w| shown(&[w.0.clone()])).collect::<String>());
                    } else if (0..n).any(|i| got[s + i].0 != put[i].0 || got[s + i].1 & put[i].1 != put[i].1) {
                        wrong = Some("the piece lost attributes");
                    }
                }
                if let Some(w) = wrong {
                    bad.push(format!("{six} seed {seed} {w}: {hist}: {}", shown(els)));
                    break;
                }
                assert!(!wp.has_screens(), "{six} {seed} {hist}");
            }
        }
    }
    assert!(bad.is_empty(), "{} bad\n{}", bad.len(), bad[..bad.len().min(12)].join("\n"));
}

/// Undo and Redo after typing between them: all steps back and forth give
/// the same text (the reviewer's seeds 1767, 2212, 2368 and more).
#[test]
fn undo_and_redo_with_typing_between() {
    let seeds: u64 = std::env::var("MS_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(200);
    let mut bad = vec![];
    for six in [false, true] {
        let (o, _) = Own::new(&format!("undoredo{six}"), six);
        for seed in (1..=seeds).chain([1767, 2212, 2368]) {
            let mut r = Rng(seed * 0x2545_F491_4F6C_DD1D | 1);
            let mut wp = o.wp(six);
            let mut hist = String::new();
            let mut states = vec![vec![]];
            for _ in 0..40 {
                let k = r.below(16);
                let s = ["a", "b", "c", " ", "/", "B", "U", "<", "<", ">", "(Undo)", "(Undo)", "(Redo)", "K", "a", "b"][k];
                hist += s;
                match s {
                    "(Undo)" => { wp.ed().undo(); }
                    "(Redo)" => { wp.ed().redo(); }
                    "K" => { if wp.ed_ref().cursor > 0 { f(&mut wp, F::Backspace); f(&mut wp, F::Cancel); } }
                    s => typed(&mut wp, s),
                }
                states.push(wp.ed_ref().doc.els.clone());
            }
            let end = wp.ed_ref().doc.els.clone();
            let mut n = 0;
            while wp.ed().undo() {
                n += 1;
                if !states.contains(&wp.ed_ref().doc.els) && !paired(&wp.ed_ref().doc.els) {
                    bad.push(format!("{six} {seed} Undo {n}: {hist}: {}", shown(&wp.ed_ref().doc.els)));
                }
            }
            if !wp.ed_ref().doc.els.is_empty() {
                bad.push(format!("{six} {seed} Undo leaves {}: {hist}", shown(&wp.ed_ref().doc.els)));
            }
            for _ in 0..n {
                wp.ed().redo();
            }
            if wp.ed_ref().doc.els != end {
                bad.push(format!("{six} {seed} Redo {} for {}: {hist}", shown(&wp.ed_ref().doc.els), shown(&end)));
            }
        }
    }
    assert!(bad.is_empty(), "{} bad\n{}", bad.len(), bad[..bad.len().min(12)].join("\n"));
}

/// Tabular columns, rectangles and a block dragged with the mouse: pairs,
/// and every letter keeps what it had.
#[test]
fn columns_and_dragged_blocks_keep_attributes() {
    use crate::ui::MouseKind;
    let bits = |els: &[El]| -> std::collections::BTreeMap<char, u32> { letters(els).into_iter().filter_map(|(e, a)| if let El::Ch(c) = e { (c != ' ').then_some((c, a)) } else { None }).collect() };
    for six in [false, true] {
        let (o, _) = Own::new(&format!("colattr{six}"), six);
        for seed in 1..=400u64 {
            let mut r = Rng(seed * 0x2545_F491_4F6C_DD1D | 1);
            let mut wp = o.wp(six);
            // three lines of three columns, all letters different
            let mut els = vec![];
            let mut on = AttrSet::default();
            for (n, c) in ('a'..='z').take(18).enumerate() {
                for a in [Attr::Bold, Attr::Underline] {
                    if r.below(5) == 0 {
                        els.push(El::Code(if on.has(a) { Code::AttrOff(a) } else { Code::AttrOn(a) }));
                        on.set(a, !on.has(a));
                    }
                }
                els.push(El::Ch(c));
                match n % 6 {
                    1 | 3 => els.push(El::Code(Code::Tab)),
                    5 => els.push(El::Code(Code::HRt)),
                    _ => {}
                }
            }
            for a in [Attr::Bold, Attr::Underline] {
                if on.has(a) {
                    els.push(El::Code(Code::AttrOff(a)));
                }
            }
            wp.ed().set_els(els);
            wp.ed().doc.normalize_attrs();
            wp.ed().relayout();
            let was = bits(&wp.ed_ref().doc.els);
            let n = wp.ed_ref().doc.els.len();
            let (a, b) = (r.below(n), r.below(n));
            let (s, e) = (a.min(b), a.max(b));
            wp.ed().block_anchor = Some(s);
            wp.ed().cursor = e;
            let what = r.below(3);
            let moved: Vec<char> = if what == 2 {
                let m = bits(&wp.ed_ref().doc.els[s..e]).into_keys().collect();
                let to = r.below(n + 1);
                crate::dragblock::mouse(&mut wp, s, MouseKind::Down);
                crate::dragblock::mouse(&mut wp, to, MouseKind::Drag);
                crate::dragblock::mouse(&mut wp, to, MouseKind::Up);
                m
            } else {
                let shape = if what == 0 { crate::colmove::Shape::Column } else { crate::colmove::Shape::Rect };
                let p = crate::colmove::pieces(wp.ed(), shape);
                let rows = crate::colmove::rows_of(wp.ed_ref(), &p);
                crate::colmove::cut(wp.ed(), &p);
                assert!(paired(&wp.ed_ref().doc.els), "{six} {seed} cut {}", shown(&wp.ed_ref().doc.els));
                wp.ed().cursor = r.below(wp.ed_ref().doc.els.len() + 1);
                if what == 0 {
                    crate::colmove::insert_column(wp.ed(), &rows);
                } else {
                    crate::colmove::insert_rect(wp.ed(), &rows);
                }
                rows.iter().flat_map(|r| bits(r).into_keys().collect::<Vec<_>>()).collect()
            };
            let els = &wp.ed_ref().doc.els;
            let now = bits(els);
            let ctx = format!("{six} {seed} {what} {s} {e}: {}", shown(els));
            assert!(paired(els), "{ctx}");
            assert_eq!(now.len(), was.len(), "{ctx}");
            for (c, a) in &was {
                assert!(now[c] == *a || moved.contains(c) && now[c] & a == *a, "{c} {ctx}");
            }
        }
    }
}

// ------------------------------------------ what belongs together stays so

fn on(a: Attr) -> El {
    El::Code(Code::AttrOn(a))
}

fn off(a: Attr) -> El {
    El::Code(Code::AttrOff(a))
}

/// `text` with attributes turned on and off at random places, whole pairs.
fn strewn(r: &mut Rng, text: &[El]) -> Vec<El> {
    let mut set = AttrSet::default();
    let mut v = vec![];
    for e in text {
        // (never among the codes that start a row or a cell)
        if !matches!(e, El::Code(Code::TblDef { .. } | Code::Row | Code::Cell | Code::Join { .. } | Code::CellFmt(_))) {
            for a in [Attr::Bold, Attr::Underline] {
                if r.below(5) == 0 {
                    v.push(if set.has(a) { off(a) } else { on(a) });
                    set.set(a, !set.has(a));
                }
            }
        }
        v.push(e.clone());
    }
    v.extend([Attr::Bold, Attr::Underline].into_iter().filter(|&a| set.has(a)).map(off));
    v
}

/// The attributes of every letter (all letters are different).
fn by_letter(els: &[El]) -> std::collections::BTreeMap<char, u32> {
    letters(els).into_iter().filter_map(|(e, a)| if let El::Ch(c) = e { c.is_alphabetic().then_some((c, a)) } else { None }).collect()
}

fn seeds(n: u64) -> u64 {
    std::env::var("MS_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(n)
}

/// A table of 2 by 2 with a letter in every cell, the first cell joined
/// with the one beside it, codes at the start of the cells.
fn joined_table(from: char) -> Vec<El> {
    let mut v = vec![];
    let mut k = 0u8;
    for e in crate::tables::new_table(2, 2, 7800) {
        let cell = e == El::Code(Code::Cell);
        v.push(e);
        if cell {
            let lines = || El::Code(Code::CellFmt(crate::doc::CellFmt { shade: true, ..Default::default() }));
            match k {
                0 => v.extend([El::Code(Code::Join { cols: 2, rows: 1 }), lines()]),
                2 => v.push(lines()),
                _ => {}
            }
            if k != 1 {
                v.push(El::Ch((from as u8 + k) as char));
            }
            k += 1;
        }
    }
    v
}

/// Reveal Codes closed with the cursor anywhere, a letter typed: nothing
/// that belongs together is torn apart.
#[test]
fn a_letter_after_reveal_codes_tears_nothing_apart() {
    use crate::doc::ColKind;
    let b = |v: Vec<El>| v;
    let mut els = vec![El::Ch('p'), El::Code(Code::HRt)];
    els.extend(joined_table('a'));
    els.extend(b(vec![
        El::Code(Code::HRt),
        El::Code(Code::ParNumDef(crate::doc::ParNumDef { levels: vec![], enter_inserts: false, auto_adjust: false, outline_style: String::new() })),
        El::Code(Code::Outline(true)),
        El::Code(Code::StyleOn("x".into())),
        El::Code(Code::ParNum(None)),
        on(Attr::Bold),
        El::Ch('q'),
        off(Attr::Bold),
        El::Code(Code::StyleOff("x".into())),
        El::Code(Code::HRt),
        El::Code(Code::Outline(false)),
        El::Code(Code::Comment("Maria".into())),
        El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: vec![El::Ch('n')] }),
        El::Code(Code::MathDef(vec![])),
        El::Code(Code::Math(true)),
        El::Ch('r'),
        El::Code(Code::Math(false)),
        El::Code(Code::HRt),
        El::Code(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }),
        El::Code(Code::ColOn),
        El::Ch('s'),
        El::Code(Code::ColOff),
        El::Code(Code::HRt),
    ]));
    // attribute codes among those of a cell
    let mut more = joined_table('e');
    let j = more.iter().position(|e| matches!(e, El::Code(Code::Join { .. }))).unwrap();
    more.insert(j, on(Attr::Bold));
    more.insert(j + 4, off(Attr::Bold));
    els.extend(more);
    let tables = |els: &[El]| -> Vec<_> {
        (0..els.len()).filter(|&i| matches!(els[i], El::Code(Code::TblDef { .. }))).filter_map(|i| {
            let t = crate::tables::table_at(els, i + 3)?;
            let fmts: Vec<bool> = (0..2).flat_map(|r| (0..2).map(move |c| (r, c))).map(|(r, c)| t.fmt_of(els, r, c).is_some()).collect();
            Some((t.slots(els), fmts))
        }).collect()
    };
    let was = tables(&els);
    assert_eq!(was.len(), 2);
    for six in [false, true] {
        let (o, _) = Own::new("tears", six);
        for p in 0..=els.len() {
            for how in 0..3 {
                let mut wp = o.wp(six);
                wp.ed().set_els(els.clone());
                wp.ed().reveal = true;
                wp.ed().cursor = p;
                wp.after_edit();
                if how < 2 {
                    f(&mut wp, F::RevealCodes);
                }
                if how == 1 {
                    f(&mut wp, F::Left);
                    f(&mut wp, F::Right);
                }
                keys(&mut wp, "Q");
                let new = &wp.ed_ref().doc.els;
                let ctx = format!("{six} {p} {how}: {new:?}");
                assert!(tables(new) == was, "{ctx}");
                let q = new.iter().position(|e| *e == El::Ch('Q')).expect("typed");
                assert!(!matches!(new.get(q + 1), Some(El::Code(Code::Row | Code::Join { .. } | Code::CellFmt(_)))) || matches!(new[q + 1], El::Code(Code::Row)) && q > 0 && !matches!(new[q - 1], El::Code(Code::TblDef { .. })), "{ctx}");
                if how < 2 {
                    assert!(!matches!(new.get(q + 1), Some(El::Code(Code::ColOn | Code::Math(true)))), "{ctx}");
                }
                let rest: Vec<El> = new.iter().filter(|e| **e != El::Ch('Q')).cloned().collect();
                assert!(rest == els, "{ctx}");
            }
        }
    }
}

/// A block of table codes and one code of a pair: the letters beside it
/// keep the attribute (the reviewer's case: behind P, Right, Right, Del).
#[test]
fn a_block_over_a_table_border_leaves_attributes() {
    let (o, _) = Own::new("border", false);
    let mut els = vec![];
    for e in crate::tables::new_table(2, 1, 7800) {
        let cell = e == El::Code(Code::Cell);
        els.push(e);
        if cell && !els.contains(&El::Ch('O')) {
            els.extend([on(Attr::Underline), El::Ch('O')]);
        } else if cell {
            els.push(El::Ch('P'));
        }
    }
    els.extend([off(Attr::Underline), El::Ch('b'), El::Ch('c')]);
    let mut wp = o.wp(false);
    wp.ed().set_els(els.clone());
    wp.ed().cursor = els.iter().position(|e| *e == El::Ch('P')).unwrap() + 1;
    wp.after_edit();
    typed(&mut wp, "{>>");
    f(&mut wp, F::Del);
    keys(&mut wp, "y");
    assert_eq!(by_letter(&wp.ed_ref().doc.els), by_letter(&els));
    // any block, deleted, in a text with a table
    for six in [false, true] {
        let (o, _) = Own::new(&format!("tblblock{six}"), six);
        for seed in 1..=seeds(400) {
            let mut r = Rng(seed * 0x2545_F491_4F6C_DD1D | 1);
            let mut text: Vec<El> = "mno".chars().map(El::Ch).collect();
            text.extend(joined_table('a'));
            text.extend("xyz".chars().map(El::Ch));
            let els = strewn(&mut r, &text);
            let was = by_letter(&els);
            let mut wp = o.wp(six);
            wp.ed().set_els(els.clone());
            let (a, b) = (r.below(els.len() + 1), r.below(els.len() + 1));
            wp.ed().block_anchor = Some(a);
            wp.ed().cursor = b;
            let held = by_letter(&wp.ed_ref().block_els().unwrap());
            wp.ed().delete_block();
            let now = by_letter(&wp.ed_ref().doc.els);
            let ctx = || format!("{six} {seed} {a} {b} {els:?} -> {:?}", wp.ed_ref().doc.els);
            assert!(paired(&wp.ed_ref().doc.els), "{}", ctx());
            assert!(was.iter().all(|(c, x)| now.get(c).or(held.get(c)) == Some(x)), "{}", ctx());
            wp.ed().undelete_restore(0);
            assert!(paired(&wp.ed_ref().doc.els), "undelete {seed}");
            let now = by_letter(&wp.ed_ref().doc.els);
            assert!(was.iter().all(|(c, x)| now.get(c).is_some_and(|n| n & x == *x)), "undelete {six} {seed}");
        }
    }
}

/// Sort: every letter keeps its attributes, the text behind the sorted
/// lines as well.
#[test]
fn sort_keeps_attributes() {
    use crate::sort::{sort_els, sort_from, RecType, SortDef};
    let doc = |s: &str| -> Vec<El> {
        s.chars().map(|c| match c { '/' => El::Code(Code::HRt), 'B' => on(Attr::Bold), 'P' => off(Attr::Bold), c => El::Ch(c) }).collect()
    };
    for (text, want) in [
        ("Bcherry/apple/bananaP/plain/", "[B]apple/banana/cherry[b]/plain/"),
        ("zebra Bone/apple/mango tPwo/beta/", "[B]apple/[b]beta[B]/mango t[b]wo/zebra [B]one[b]/"),
        // (nothing to change: nothing changes)
        ("BaP/bBcP/d/", "[B]a[b]/b[B]c[b]/d/"),
    ] {
        let got = sort_els(&doc(text), &SortDef::new(RecType::Line)).unwrap();
        let shown = shown(&got);
        assert_eq!(by_attrs(&got), by_attrs(&doc(text)), "{shown}");
        assert_eq!(shown, want, "{text}");
    }
    for seed in 1..=seeds(400) {
        let mut r = Rng(seed * 0x2545_F491_4F6C_DD1D | 1);
        // letters all different, records in any order
        let mut abc: Vec<char> = ('a'..='z').collect();
        for i in (1..abc.len()).rev() {
            abc.swap(i, r.below(i + 1));
        }
        let kind = [RecType::Line, RecType::Para, RecType::Merge, RecType::Table][r.below(4)];
        let mut text = vec![El::Ch('A'), El::Code(Code::HRt)];
        let start = if kind == RecType::Table { text.extend(crate::tables::new_table(1, 1, 7800).into_iter().take_while(|e| *e != El::Code(Code::Row))); text.len() } else { 2 };
        for w in abc.chunks(3) {
            if kind == RecType::Table {
                text.extend([El::Code(Code::Row), El::Code(Code::Cell)]);
            }
            text.extend(w.iter().map(|c| El::Ch(*c)));
            match kind {
                RecType::Line => text.push(El::Code(Code::HRt)),
                RecType::Para => text.extend([El::Code(Code::HRt), El::Code(Code::HRt)]),
                RecType::Merge => text.extend([El::Code(Code::Merge("END RECORD".into())), El::Code(Code::HPg)]),
                _ => {}
            }
        }
        let end = text.len();
        if kind == RecType::Table {
            text.push(El::Code(Code::TblOff));
        }
        text.extend("XYZ".chars().map(El::Ch));
        let els = strewn(&mut r, &text);
        let at = |n: usize| els.iter().enumerate().filter(|(_, e)| !e.code().is_some_and(|c| c.attr().is_some())).nth(n).unwrap().0;
        let (s, e) = (at(start), at(end));
        let d = crate::doc::Document { els: els.clone(), ..Default::default() };
        let mut def = SortDef::new(kind);
        def.descending = r.below(2) == 0;
        let part = sort_from(&els[s..e], &def, crate::editor::attrs_open(&d, s), true).unwrap();
        let mut new = els.clone();
        new.splice(s..e, part);
        assert_eq!(by_letter(&new), by_letter(&els), "{seed} {kind:?} {} -> {}", shown(&els), shown(&new));
        let mut on = AttrSet::default();
        assert!(new.iter().filter_map(|x| x.code()?.attr()).all(|(a, o)| { let ok = on.has(a) != o; on.set(a, o); ok }) && on.0 == 0, "{seed} {kind:?} {} -> {}", shown(&els), shown(&new));
        assert_eq!(new.iter().zip(&new[1..]).filter(|(a, b)| **a == El::Code(Code::Row) && **b == El::Code(Code::Cell)).count(), if kind == RecType::Table { 9 } else { 0 });
        // into a file: whole by itself
        let part = sort_from(&els[s..e], &def, crate::editor::attrs_open(&d, s), false).unwrap();
        assert!(paired(&part) && by_letter(&part).iter().all(|(c, a)| by_letter(&els)[c] == *a), "{seed}");
    }
}

/// Sorted pairs of letter and attributes, also of letters that repeat.
fn by_attrs(els: &[El]) -> Vec<(String, u32)> {
    let mut v: Vec<_> = letters(els).into_iter().filter(|x| x.0.is_char()).map(|x| (shown(&[x.0]), x.1)).collect();
    v.sort();
    v
}

/// The Sort screen on a document: the text behind the block stays plain.
#[test]
fn sort_of_a_block_on_the_screen() {
    for six in [false, true] {
        let (_o, mut wp) = Own::new("sortblock", six);
        typed(&mut wp, "Bc/a/bB/p");
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 6;
        crate::sort::open_block(&mut wp);
        if six {
            f(&mut wp, F::Enter);
        } else {
            keys(&mut wp, "1");
        }
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert!(paired(&wp.ed_ref().doc.els));
        assert_eq!((text62(&wp), by_letter(&wp.ed_ref().doc.els)[&'p']), ("a\nb\nc\np".into(), 0));
    }
}

/// A family of the outline moved up or down, or taken with Move Family:
/// every letter keeps its attributes.
#[test]
fn families_moved_keep_attributes() {
    for six in [false, true] {
        let (o, _) = Own::new(&format!("family{six}"), six);
        let mut moved = 0;
        for seed in 1..=seeds(400) {
            let mut r = Rng(seed * 0x2545_F491_4F6C_DD1D | 1);
            let mut text = vec![El::Code(Code::Outline(true))];
            for (k, w) in "abcdefghijklmnopqr".as_bytes().chunks(3).enumerate() {
                if k > 0 && r.below(3) == 0 {
                    text.push(El::Code(Code::Tab));
                }
                text.push(El::Code(Code::ParNum(None)));
                text.extend(w.iter().map(|c| El::Ch(*c as char)));
                if k < 5 || r.below(2) == 0 {
                    text.push(El::Code(Code::HRt));
                }
            }
            let els = strewn(&mut r, &text);
            let mut wp = o.wp(six);
            wp.ed().set_els(els.clone());
            wp.ed().cursor = r.below(els.len() + 1);
            wp.after_edit();
            let was = by_letter(&els);
            for _ in 0..3 {
                let before = shown(&wp.ed_ref().doc.els);
                let c = wp.ed_ref().cursor;
                let near = wp.ed_ref().doc.els[..c].iter().rev().find(|e| !e.code().is_some_and(|c| c.attr().is_some())).cloned();
                crate::outline::move_family(&mut wp, r.below(2) == 0);
                let els = &wp.ed_ref().doc.els;
                let ctx = format!("{six} {seed} {before} {c} -> {} {}", shown(els), wp.ed_ref().cursor);
                assert!(paired(els), "{ctx}");
                assert_eq!(by_letter(els), was, "{ctx}");
                if shown(els) != before {
                    moved += 1;
                    if let Some(El::Ch(x)) = near {
                        let now = els[..wp.ed_ref().cursor].iter().rev().find(|e| !e.code().is_some_and(|c| c.attr().is_some()));
                        assert_eq!(now, Some(&El::Ch(x)), "{ctx}");
                    }
                }
            }
            // Move Family of the menu: taken out, put in elsewhere
            let e = wp.ed();
            if let Some((s, t)) = crate::outline::family(e) {
                let piece = e.range_els(s, t);
                e.delete_range(s, t, false);
                assert!(paired(&e.doc.els) && paired(&piece), "{six} {seed}");
                assert!(by_letter(&e.doc.els).iter().chain(&by_letter(&piece)).all(|(c, a)| was[c] == *a), "{six} {seed}");
                e.cursor = r.below(e.doc.els.len() + 1);
                e.insert_els(&piece);
                assert!(paired(&e.doc.els) && by_letter(&e.doc.els).iter().all(|(c, a)| was[c] & a == was[c]), "{six} {seed}");
            }
        }
        assert!(moved > 100, "{moved}");
    }
}

/// 6.2: Del in front of attribute codes with a code behind them that is
/// asked about; No leaves the cursor where it was.
#[test]
fn no_to_a_question_behind_attribute_codes() {
    let (o, _) = Own::new("askno", true);
    let font = || El::Code(Code::Font(crate::doc::FontSpec { name: "Courier".into(), size_cpt: 1200 }));
    let b = |s: &str| -> Vec<El> { s.chars().map(El::Ch).collect() };
    let hidden = [b("a"), vec![on(Attr::Bold), on(Attr::Hidden)], b("s"), vec![off(Attr::Hidden)], b("x"), vec![off(Attr::Bold)]].concat();
    for (els, c, back, hide) in [
        (vec![on(Attr::Bold), El::Ch('a'), off(Attr::Bold), font(), El::Ch('x')], 2, false, false),
        (vec![El::Ch('x'), font(), on(Attr::Bold), El::Ch('a'), off(Attr::Bold)], 3, true, false),
        (hidden, 1, false, true),
    ] {
        for yes in [false, true] {
            let mut wp = o.wp(true);
            wp.ed().set_els(els.clone());
            wp.ed().doc.opts.hide_hidden = hide;
            wp.ed().relayout();
            wp.ed().cursor = c;
            f(&mut wp, if back { F::Backspace } else { F::Del });
            if !wp.has_screens() {
                assert!(hide, "{els:?}");
                continue;
            }
            keys(&mut wp, if yes { "y" } else { "n" });
            assert!(!wp.has_screens());
            if yes {
                assert!(wp.ed_ref().doc.els.len() < els.len());
            } else {
                assert_eq!((wp.ed_ref().cursor, &wp.ed_ref().doc.els), (c, &els), "{back}");
            }
        }
    }
}
