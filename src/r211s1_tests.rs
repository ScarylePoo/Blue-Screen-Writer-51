//! Round 2.0.11 (S1): the Search boxes of the 6.2 interface with Specific
//! Codes and Search Codes (issue 30), and the Screen box (Ctrl-F3, issue
//! 41), as measured on the real 6.2 (runs S1list, S1v0-S1v2, S1e3-S1e12,
//! S1h1, S1h2, S1just, S1rep, S1r0-S1r6, S1del, S1add, S1scr-S1scr3).
//! Rows and columns are 0-based on the 80×25 screen.

use crate::doc::{Code, El, FontSpec, Justify};
use crate::keys::{Func as F, Input};
use crate::search62 as s62;
use crate::ui::Wp;

fn lines(wp: &Wp) -> Vec<String> {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).iter().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n")
}

fn cursor(wp: &Wp) -> Option<(usize, usize)> {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cursor
}

/// The style of the cell at (col, row).
fn cell(wp: &Wp, col: usize, row: usize) -> crate::grid::Cell {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells[row * g.cols + col].clone()
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

/// A document of the 6.2 interface with `text`, the cursor at its top.
fn doc(text: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    // (a setting changed applies the interface of the settings)
    wp.settings.interface = "62".into();
    crate::dlg::set(true);
    crate::dlg::set_extras(true);
    s62::set_opts(s62::Opts::default());
    keys(&mut wp, text);
    wp.ed().cursor = 0;
    wp
}

/// The column where `s` starts in row `r` (in characters).
fn col(l: &[String], r: usize, s: &str) -> Option<usize> {
    l[r].find(s).map(|b| l[r][..b].chars().count())
}

const ORDER: [&str; 14] = ["Bot Mar", "Font", "Font Size", "HAdv", "Just", "Lft Mar", "Lft Mar Adj", "Ln Spacing", "Ovrstk", "Rgt Mar", "Rgt Mar Adj", "Style", "Top Mar", "VAdv"];

/// Shift-F5 in the Search box: the list Specific Codes at the right as in
/// 6.2 (run S1list), its fourteen entries in 6.2's order, the Search box
/// grey (single lines) behind it; in Search and Replace no Style.
#[test]
fn the_list_specific_codes_as_in_6_2() {
    let mut wp = doc("text");
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::DateOutline);
    let l = lines(&wp);
    let t = screen(&wp);
    assert_eq!(&l[3][44..].chars().take(33).collect::<String>(), "╔═══════ Specific Codes ════════╗", "{t}");
    assert_eq!(l[6].chars().skip(44).take(33).collect::<String>(), "║ ├─────────────────────────┬─┤ ║", "{t}");
    for (k, name) in ORDER.iter().enumerate() {
        assert_eq!(col(&l, 7 + k, name), Some(48), "{name}\n{t}");
    }
    assert_eq!(l[22].chars().skip(44).take(33).collect::<String>(), "║           → Select    Close   ║", "{t}");
    assert_eq!(l[23].chars().nth(44), Some('╚'), "{t}");
    assert_eq!(cursor(&wp), Some((48, 7)));
    // the Search box under it: inactive (its frame single)
    assert!(l[14].starts_with(" ┌") && t.contains("Search For:"), "{t}");
    // the first entry highlighted; Down moves; a name typed goes to it
    assert_eq!(cell(&wp, 50, 7).bg, crate::dlg::SEL.bg);
    keys(&mut wp, "ov");
    assert_eq!(col(&lines(&wp), 5, "ov"), Some(48));
    assert_eq!(cell(&wp, 50, 15).bg, crate::dlg::SEL.bg, "Ovrstk\n{}", screen(&wp));
    // Esc: the Search box again, active
    f(&mut wp, F::Esc);
    assert!(!screen(&wp).contains("Specific Codes ═") && lines(&wp)[14].starts_with(" ╔"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    // Search and Replace: thirteen entries, no Style
    f(&mut wp, F::Replace);
    f(&mut wp, F::DateOutline);
    let l = lines(&wp);
    assert_eq!(col(&l, 18, "Top Mar"), Some(48), "{}", screen(&wp));
    assert!(!screen(&wp).contains("Style"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// Issue 30: Font Size: the list goes away, the Search box stays grey
/// behind, a small box asks the size: `Search for Point Size:` with the
/// size in force, OK and Cancel, nothing else (runs S1v2, S1e*).
#[test]
fn font_size_asks_in_a_small_box_as_in_6_2() {
    let mut wp = doc("text");
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::DateOutline);
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    let t = screen(&wp);
    assert!(!t.contains("Specific Codes ═") && !t.contains("Bot Mar"), "the list is gone\n{t}");
    assert_eq!(l[9].chars().skip(15).take(48).collect::<String>(), "╔══════════════ Font Size Search ══════════════╗", "{t}");
    assert_eq!(l[10].chars().skip(15).take(48).collect::<String>(), "║                             ┌──────────┐     ║", "{t}");
    assert_eq!(l[11].chars().skip(15).take(48).collect::<String>(), "║    Search for Point Size:   │12pt      │     ║", "{t}");
    assert_eq!(l[13].chars().skip(15).take(48).collect::<String>(), "║                             OK      Cancel   ║", "{t}");
    assert_eq!(l[14].chars().nth(15), Some('╚'), "{t}");
    assert!(!t.contains("Type a size") && !t.contains("Enter OK"), "{t}");
    // the Search box grey behind it
    assert!(t.contains("Search For:") && l[14].starts_with(" ┌"), "{t}");
    assert_eq!(cell(&wp, 46, 11).bg, crate::dlg::SEL.bg, "the size marked: typing replaces it");
    // Tab: OK, the numbers shown; Esc: back to the list
    f(&mut wp, F::Tab);
    assert_eq!(lines(&wp)[11].chars().skip(15).take(48).collect::<String>(), "║ 1. Search for Point Size:    12pt            ║", "{}", screen(&wp));
    f(&mut wp, F::Esc);
    assert!(screen(&wp).contains("Specific Codes ═"), "{}", screen(&wp));
    // 14, Enter (14pt, the focus on OK), Enter: in Search For, focus on Search F2
    f(&mut wp, F::Enter);
    keys(&mut wp, "14");
    f(&mut wp, F::Enter);
    assert!(lines(&wp)[11].contains("14pt"), "{}", screen(&wp));
    f(&mut wp, F::Enter);
    let t = screen(&wp);
    assert!(t.contains("[Font Size:14pt]") && !t.contains("Font Size Search ═"), "{t}");
    assert!(t.contains("1. Search For:"), "the focus out of the text: numbers shown\n{t}");
    crate::dlg::set(false);
}

/// A document with fonts and sizes: the search for a font with its value
/// finds that font and not another one.
#[test]
fn searching_a_font_or_size_with_its_value_works() {
    let mut wp = doc("");
    let font = |n: &str, cpt: u32| El::Code(Code::Font(FontSpec { name: n.into(), size_cpt: cpt }));
    let els = vec![El::Ch('a'), font("Arial", 1200), El::Ch('b'), font("Times New Roman", 1400), El::Ch('c')];
    wp.ed().insert_els(&els);
    wp.ed().cursor = 0;
    // Font: the list of fonts, Courier New marked (the font in force); Arial taken
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::DateOutline);
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    let t = screen(&wp);
    assert_eq!(l[7].chars().skip(1).take(76).collect::<String>(), format!("╔{}═ Font Search ═{}╗", "═".repeat(30), "═".repeat(29)), "{t}");
    assert_eq!(col(&l, 9, "Search For"), Some(6), "{t}");
    assert_eq!(l[10].chars().nth(19), Some('├'), "{t}");
    assert!(t.contains("*Courier New"), "{t}");
    assert!(l[15].contains("OK") && l[15].contains("Cancel"), "{t}");
    keys(&mut wp, "Ari");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("[Font:Arial]"), "{}", screen(&wp));
    f(&mut wp, F::SearchFwd);
    assert!(!wp.has_screens());
    assert_eq!(wp.ed_ref().cursor, 2, "behind the Arial code");
    // a font that is not in the document: not found
    wp.ed().cursor = 0;
    wp.last_search = s62::parse("[Font:Verdana]");
    assert!(!wp.do_search(true));
    // Font Size 14: the second code, not the first
    wp.ed().cursor = 0;
    f(&mut wp, F::SearchFwd);
    for _ in 0..30 {
        f(&mut wp, F::Backspace);
    }
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "font s");
    f(&mut wp, F::Enter);
    keys(&mut wp, "14");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 4, "behind the 14 point code\n{}", screen(&wp));
    wp.ed().cursor = 0;
    wp.last_search = s62::parse("[Font Size:10pt]");
    assert!(!wp.do_search(true));
    crate::dlg::set(false);
}

/// Every entry of Specific Codes opens its box (title as 6.2), OK puts a
/// code with a value into Search For, and a document with that code finds it.
#[test]
fn every_entry_opens_its_box_and_its_code_is_found() {
    let titles = [
        "Bottom Margin Search",
        "Font Search",
        "Font Size Search",
        "Horizontal Advance Search",
        "Justification Search",
        "Left Margin Search",
        "Left Margin Adjustment Search",
        "Line Spacing Search",
        "Overstrike Search",
        "Right Margin Search",
        "Right Margin Adjustment Search",
        "Style Search",
        "Top Mar",
        "Vertical Advance Search",
    ];
    for (k, title) in titles.iter().enumerate() {
        let mut wp = doc("x");
        wp.ed().doc.styles.push(crate::doc::StyleDef { name: "Heading".into(), ..Default::default() });
        f(&mut wp, F::SearchFwd);
        f(&mut wp, F::DateOutline);
        for _ in 0..k {
            f(&mut wp, F::Down);
        }
        f(&mut wp, F::Enter);
        let t = screen(&wp);
        let want = if k == 12 { "Top Margin Search" } else { title };
        assert!(t.contains(&format!("═ {want} ═")), "{want}\n{t}");
        assert!(!t.contains("Specific Codes ═"), "{t}");
        // something to search for, then OK
        match k {
            3 | 13 => {
                keys(&mut wp, "2");
                keys(&mut wp, "1");
                f(&mut wp, F::Enter);
            }
            8 => keys(&mut wp, "ab"),
            _ => {}
        }
        // F7: OK (from a field: first out of the field)
        for _ in 0..3 {
            if screen(&wp).contains(&format!("═ {want} ═")) {
                f(&mut wp, F::Exit);
            }
        }
        let t = screen(&wp);
        assert!(!t.contains(&format!("═ {want} ═")), "{want}: OK\n{t}");
        let field = t.lines().find(|l| l.contains("Search For:")).unwrap_or("").to_string();
        let tok = field.split('[').nth(1).map(|s| s.split(']').next().unwrap_or("").to_string()).unwrap_or_default();
        assert!(!tok.is_empty(), "{want}: {field}");
        // the code it names is found
        let code = match k {
            0 => Code::TBMargin { top: 1200, bottom: 1200 },
            1 => Code::Font(FontSpec { name: "Courier New".into(), size_cpt: 1200 }),
            2 => Code::Font(FontSpec { name: "Arial".into(), size_cpt: 1200 }),
            3 => Code::Fmt(crate::fmt::Fmt::Adv(crate::fmt::Adv::Right, 1200)),
            4 => Code::Just(Justify::Full),
            5 | 9 => Code::LRMargin { left: 1200, right: 1200 },
            6 => Code::Fmt(crate::fmt::Fmt::ParaLeft(0)),
            7 => Code::LineSpacing(100),
            8 => Code::Fmt(crate::fmt::Fmt::Ovrstk(crate::ovrstk::parse("ab"))),
            10 => Code::Fmt(crate::fmt::Fmt::ParaRight(0)),
            11 => Code::StyleOn("Heading".into()),
            12 => Code::TBMargin { top: 1200, bottom: 1200 },
            _ => Code::Fmt(crate::fmt::Fmt::Adv(crate::fmt::Adv::Down, 1200)),
        };
        f(&mut wp, F::Esc);
        wp.ed().cursor = 1;
        wp.ed().insert_code(code);
        wp.ed().cursor = 0;
        wp.last_search = s62::parse(&format!("[{tok}]"));
        assert!(wp.do_search(true), "{want}: [{tok}] not found");
        crate::dlg::set(false);
    }
}

/// Justification has Full, All Lines; the advances ask their distance
/// beside the radio button chosen (runs S1e3, S1h1, S1just).
#[test]
fn justification_and_advances_as_in_6_2() {
    let mut wp = doc("x");
    wp.ed().doc.init.justify = Justify::Left;
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "j");
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    let t = screen(&wp);
    assert_eq!(l[5].chars().nth(15), Some('╔'), "{t}");
    assert_eq!(l[8].chars().skip(15).take(48).collect::<String>(), "║    1. (■) Left    4. ( ) Full                ║", "{t}");
    assert_eq!(l[9].chars().skip(15).take(48).collect::<String>(), "║    2. ( ) Center  5. ( ) Full, All Lines     ║", "{t}");
    assert_eq!(cursor(&wp), Some((27, 8)));
    keys(&mut wp, "5");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("[Just:Full, All Lines]"), "{}", screen(&wp));
    // a horizontal advance: 1 opens the distance of Left from Cursor
    let mut wp = doc("x");
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "h");
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    assert_eq!(l[11].chars().skip(15).take(48).collect::<String>(), "║    1. (■) Left from Cursor:                  ║", "{}", screen(&wp));
    keys(&mut wp, "1");
    let l = lines(&wp);
    assert_eq!(l[11].chars().skip(15).take(48).collect::<String>(), "║       (■) Left from Cursor:       │0\"      │ ║", "{}", screen(&wp));
    keys(&mut wp, "0.5");
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    assert_eq!(l[11].chars().skip(15).take(48).collect::<String>(), "║       (■) Left from Cursor:        0.5\"      ║", "{}", screen(&wp));
    assert_eq!(col(&l, 10, "1. Search For"), Some(17));
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("[AdvLft:0.5\"]"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// Search and Replace: the box asks both values; Search and Delete F4
/// leaves Replace With empty, and the replace then deletes the codes.
#[test]
fn replace_with_a_specific_code_and_search_and_delete() {
    let mut wp = doc("");
    let font = |cpt: u32| El::Code(Code::Font(FontSpec { name: "Arial".into(), size_cpt: cpt }));
    wp.ed().insert_els(&[El::Ch('a'), font(1200), El::Ch('b'), font(1400), El::Ch('c'), font(1200)]);
    wp.ed().cursor = 0;
    f(&mut wp, F::Replace);
    f(&mut wp, F::DateOutline);
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    let t = screen(&wp);
    assert_eq!(l[8].chars().skip(15).take(48).collect::<String>(), "╔════════ Font Size Search and Replace ════════╗", "{t}");
    assert_eq!(col(&l, 12, "Replace with Point Size:"), Some(20), "{t}");
    assert_eq!(col(&l, 14, "Search and Delete F4"), Some(19), "{t}");
    // 12 → 16: Enter goes to Replace With, then OK
    keys(&mut wp, "12");
    f(&mut wp, F::Enter);
    keys(&mut wp, "16");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    let t = screen(&wp);
    assert!(t.contains("[Font Size:12pt]") && t.contains("[Font Size:16pt]"), "{t}");
    f(&mut wp, F::SearchFwd);
    let sizes: Vec<u32> = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Font(f)) = e { Some(f.size_cpt) } else { None }).collect();
    assert_eq!(sizes, vec![1600, 1400, 1600]);
    // Search and Delete: the 14 point code goes
    wp.ed().cursor = 0;
    f(&mut wp, F::Replace);
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "font s");
    f(&mut wp, F::Enter);
    keys(&mut wp, "14");
    f(&mut wp, F::Indent);
    let t = screen(&wp);
    assert!(t.contains("[Font Size:14pt]") && !t.contains("Search and Replace ═══ F"), "{t}");
    f(&mut wp, F::SearchFwd);
    let sizes: Vec<u32> = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Font(f)) = e { Some(f.size_cpt) } else { None }).collect();
    assert_eq!(sizes, vec![1600, 1600]);
    crate::dlg::set(false);
}

/// F5: the list Search Codes with the same look (name search, Add F9,
/// Select, Close); Add puts the code in and keeps the list (run S1add).
#[test]
fn the_list_search_codes_adds_and_selects() {
    let mut wp = doc("x");
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::List);
    let l = lines(&wp);
    assert_eq!(l[3].chars().skip(44).take(33).collect::<String>(), "╔════════ Search Codes ═════════╗", "{}", screen(&wp));
    assert_eq!(l[22].chars().skip(44).take(33).collect::<String>(), "║   Add F9  → Select    Close   ║", "{}", screen(&wp));
    keys(&mut wp, "hrt");
    f(&mut wp, F::EndField);
    f(&mut wp, F::EndField);
    let t = screen(&wp);
    assert!(t.contains("Search Codes ═") && t.contains("[HRt][HRt]"), "{t}");
    f(&mut wp, F::Enter);
    let t = screen(&wp);
    assert!(!t.contains("Search Codes ═") && t.contains("[HRt][HRt][HRt]"), "{t}");
    crate::dlg::set(false);
}

/// Every box of a value on a very small screen: no panic, no endless loop.
#[test]
fn the_boxes_of_values_on_tiny_screens() {
    for replace in [false, true] {
        for k in 0..14 {
            if replace && k == 11 {
                continue;
            }
            let mut wp = doc("x");
            f(&mut wp, if replace { F::Replace } else { F::SearchFwd });
            f(&mut wp, F::DateOutline);
            for (c, r) in [(20, 25), (80, 6), (20, 6), (3, 3)] {
                let mut g = crate::grid::Grid::new(c, r, wp.theme.normal);
                wp.draw(&mut g);
            }
            for _ in 0..k {
                f(&mut wp, F::Down);
            }
            f(&mut wp, F::Enter);
            for key in [F::Tab, F::Tab, F::Font, F::Enter, F::Tab] {
                for (c, r) in [(20, 25), (80, 6), (20, 6), (3, 3)] {
                    let mut g = crate::grid::Grid::new(c, r, wp.theme.normal);
                    wp.draw(&mut g);
                }
                f(&mut wp, key);
            }
        }
        let mut wp = doc("x");
        f(&mut wp, F::Screen);
        for (c, r) in [(20, 25), (80, 6), (20, 6), (3, 3)] {
            let mut g = crate::grid::Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
        }
    }
    crate::dlg::set(false);
}

// ================================================================ Screen

/// Issue 41: Ctrl-F3 in the 6.2 interface is 6.2's Screen box (runs
/// S1scr, ex1): the same items, numbers, groups and buttons, the focus
/// on Rewrite; Zoom dim in Text Mode.
#[test]
fn the_screen_box_as_in_6_2() {
    let mut wp = doc("x");
    wp.settings.screen_view = "text".into();
    wp.settings.reveal_pct = 25;
    f(&mut wp, F::Screen);
    let l = lines(&wp);
    let t = screen(&wp);
    let want = [
        "╔═══════════════════════ Screen ════════════════════════╗",
        "║                                                       ║",
        "║   1. Window... (Move, Size, Switch, etc.)             ║",
        "║                                                       ║",
        "║ ┌─Display Mode──────┐ ┌─7. Zoom─────────────────────┐ ║",
        "║ │ 2. (■) Text       │ │    ( ) Percentage:  0    ▲▼ │ ║",
        "║ │ 3. ( ) Graphics   │ │    ( ) Margin Width         │ ║",
        "║ │ 4. ( ) Page       │ │    ( ) Page Width           │ ║",
        "║ └───────────────────┘ │    ( ) Full Page            │ ║",
        "║   5. Line Draw...     └─────────────────────────────┘ ║",
        "║                                                       ║",
        "║   6. Reveal Codes Window Percentage:  25  ▲▼          ║",
        "║                                                       ║",
        "║   Setup... Shft+F1    Rewrite        OK      Cancel   ║",
        "╚═══════════════════════════════════════════════════════╝",
    ];
    for (k, w) in want.iter().enumerate() {
        assert_eq!(&l[5 + k].chars().skip(11).take(57).collect::<String>(), w, "row {}\n{t}", 5 + k);
    }
    assert_eq!(cursor(&wp), Some((35, 18)), "the focus on Rewrite");
    assert_eq!(cell(&wp, 35, 18).bg, crate::dlg::SEL.bg);
    // the Tab order of 6.2: OK, Cancel, Window, Text, Graphics, Page, Line Draw, percentage, Setup, Rewrite
    let order = [(48, 18), (58, 18), (18, 7), (22, 10), (22, 11), (22, 12), (18, 14), (51, 16), (15, 18), (35, 18)];
    for (k, at) in order.iter().enumerate() {
        f(&mut wp, F::Tab);
        assert_eq!(cursor(&wp), Some(*at), "Tab {}", k + 1);
    }
    // Zoom dim in Text Mode: 7 does nothing
    assert_eq!(cell(&wp, 44, 10).fg, crate::dlg::dim().fg);
    keys(&mut wp, "7");
    assert!(screen(&wp).contains("═ Screen ═"));
    // R: Rewrite, the box goes
    keys(&mut wp, "r");
    assert!(!wp.has_screens());
    crate::dlg::set(false);
}

/// The choices of the Screen box do what they say: Window... and Line
/// Draw... in its place, the display modes, the percentage of Reveal
/// Codes (Cancel takes it back), Setup over it and F7 back with the focus
/// on OK; Zoom in Page Mode.
#[test]
fn the_choices_of_the_screen_box() {
    let mut wp = doc("x");
    wp.settings.screen_view = "text".into();
    wp.settings.reveal_pct = 25;
    f(&mut wp, F::Screen);
    keys(&mut wp, "1");
    let t = screen(&wp);
    assert!(t.contains("1. Minimize") && !t.contains("═ Screen ═"), "{t}");
    f(&mut wp, F::Esc);
    assert!(!wp.has_screens(), "Esc in Window: all gone, as 6.2");
    f(&mut wp, F::Screen);
    keys(&mut wp, "5");
    assert!(!screen(&wp).contains("═ Screen ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    while wp.has_screens() {
        f(&mut wp, F::Esc);
    }
    // the percentage: typed, Enter; Cancel takes it back, OK keeps it
    f(&mut wp, F::Screen);
    keys(&mut wp, "6");
    assert!(!screen(&wp).contains("1. Window"), "no numbers while typing\n{}", screen(&wp));
    keys(&mut wp, "40");
    f(&mut wp, F::Enter);
    assert_eq!(wp.settings.reveal_pct, 40, "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    assert_eq!(wp.settings.reveal_pct, 25);
    f(&mut wp, F::Screen);
    assert!(screen(&wp).contains("═ Screen ═"), "{}", screen(&wp));
    keys(&mut wp, "c");
    assert!(!screen(&wp).contains("1. Window"), "{}", screen(&wp));
    keys(&mut wp, "40");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens());
    assert_eq!(wp.settings.reveal_pct, 40);
    // Setup: Screen Setup over it; F7 there: back, the focus on OK
    f(&mut wp, F::Screen);
    f(&mut wp, F::Setup);
    assert!(screen(&wp).contains("═ Screen Setup ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Screen ═"), "{}", screen(&wp));
    assert_eq!(cursor(&wp), Some((48, 18)));
    // Page: the mode at once, Zoom no longer dim; Page Width
    keys(&mut wp, "4");
    assert_eq!(wp.settings.screen_view, "page");
    f(&mut wp, F::Screen);
    assert_eq!(lines(&wp)[12].chars().skip(11).take(57).collect::<String>(), "║ │ 4. (■) Page       │ │    (■) Page Width           │ ║");
    assert_ne!(cell(&wp, 44, 10).fg, crate::dlg::dim().fg);
    // 7: the bar on the way in use; Up passes over the dim Margin Width
    keys(&mut wp, "7");
    f(&mut wp, F::Up);
    f(&mut wp, F::Enter);
    keys(&mut wp, "150");
    f(&mut wp, F::Enter);
    assert_eq!(wp.settings.page_zoom, 150);
    keys(&mut wp, "2");
    assert_eq!(wp.settings.screen_view, "text");
    crate::dlg::set(false);
    // 5.1: Ctrl-F3 as it was
    let mut wp = Wp::new(80, 25);
    f(&mut wp, F::Screen);
    let t = screen(&wp);
    assert!(t.contains("1 Window") && t.contains("2 Line Draw") && t.contains("3 Rewrite"), "{t}");
}

/// The 2.0.10 test of clashing keys: the Screen box and the boxes of the
/// values have none.
#[test]
fn no_two_items_answer_to_one_key_here() {
    let mut wp = doc("x");
    crate::dlg::take_answers();
    f(&mut wp, F::Screen);
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let a = crate::dlg::take_answers();
    let (title, items, _) = a.last().expect("the Screen box notes its keys");
    assert_eq!(title, "Screen");
    assert!(crate::dlg::clashes(title, items).is_empty(), "{:?}", crate::dlg::clashes(title, items));
    for kind in [crate::srchval62::Kind::Just, crate::srchval62::Kind::HAdv, crate::srchval62::Kind::VAdv] {
        let r = crate::srchval62::radio_answers(kind);
        assert!(crate::dlg::clashes("value", &r).is_empty(), "{:?}", crate::dlg::clashes("value", &r));
    }
    crate::dlg::set(false);
}
