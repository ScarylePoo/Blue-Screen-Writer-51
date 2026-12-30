//! Round 2.0.14 (RV): Reveal Codes with the menus and prompts of the 5.1
//! interface (issue 69) and after Exit (issue 68), as measured on the real
//! 5.1 (25 lines of 80) and the real 6.2.

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::{HitAction, MouseKind, Wp};

fn fresh(six: bool) -> Wp {
    crate::dlg::set(six);
    crate::dlg::set_extras(true);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.settings.reveal_rows = 10;
    wp.settings.reveal_pct = 0;
    wp.cwd = std::env::temp_dir();
    wp
}

fn draw(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn rows(wp: &Wp) -> Vec<String> {
    let g = draw(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

const RESTORE: &str = "Press Reveal Codes to restore screen";

/// A document of two lines with Reveal Codes on.
fn two_lines() -> Wp {
    let mut wp = fresh(false);
    typed(&mut wp, "Hello world");
    f(&mut wp, F::Enter);
    typed(&mut wp, "second line");
    f(&mut wp, F::RevealCodes);
    wp
}

/// The split screen is whole and only the status line's row has changed.
fn check(wp: &Wp, what: &str, row: usize) {
    let s = rows(wp);
    assert!(s[row].contains(what), "{what}: {s:#?}");
    assert!(s[row + 1].contains('▲'), "{what}: {s:#?}");
    assert_eq!(s[23], "", "{what}: {s:#?}");
    assert_eq!(s[24], RESTORE, "{what}");
    // (a window of one line has the line of the cursor)
    assert!(s[row + 2].starts_with(if row < 20 { "Hello world[HRt]" } else { "second line" }), "{what}: {s:#?}");
    assert_eq!(s.iter().filter(|r| r.contains(what)).count(), 1, "{what}: {s:#?}");
}

#[test]
fn the_screen_is_divided_as_in_5_1() {
    let mut wp = two_lines();
    let s = rows(&wp);
    assert!(s[11].contains("Doc 1 Pg 1"), "{s:#?}");
    check(&wp, "Doc 1 Pg 1", 11);
    // "Reveal Codes" bold, the rest not
    let g = draw(&wp);
    let fg = |c: usize| g.get(c, 24).unwrap().fg;
    assert!(fg(0) == wp.theme.normal.fg && fg(6) == wp.theme.bold.fg && fg(17) == wp.theme.bold.fg && fg(19) == wp.theme.normal.fg);
    // the window sizes of Setup: status line at 25 - 4 - size, at least two lines of text
    for (size, status) in [(1, 20), (5, 16), (9, 12), (15, 6), (18, 3), (20, 2), (24, 2)] {
        wp.settings.reveal_rows = size;
        assert_eq!((wp.doc_rows(), wp.status_row()), (status, status), "{size}");
        check(&wp, "Doc 1 Pg 1", status);
    }
}

#[test]
fn menus_and_prompts_take_the_status_line() {
    let cases: [(F, &str); 15] = [
        (F::Font, "1 Size; 2 Appearance"),
        (F::Move, "1 Sentence; 2 Para"),
        (F::SearchFwd, "Srch:"),
        (F::SearchBack, "Srch:"),
        (F::Replace, "w/Confirm?"),
        (F::Save, "Document to be saved:"),
        (F::Exit, "Save document?"),
        (F::Retrieve, "Document to be retrieved:"),
        (F::ColumnsTable, "1 Columns; 2 Tables"),
        (F::Screen, "1 Window"),
        (F::GoTo, "Go to"),
        (F::Macro, "Macro:"),
        (F::MacroDefine, "Define macro:"),
        (F::DateOutline, "1 Date Text"),
        (F::Graphics, "1 Figure"),
    ];
    for (k, what) in cases {
        let mut wp = two_lines();
        // (the menus of 5.1 alone: one line each)
        crate::dlg::set_extras(false);
        f(&mut wp, k);
        check(&wp, what, 11);
        let g = draw(&wp);
        assert_eq!(g.cursor.map(|c| c.1), Some(11), "{what}");
        f(&mut wp, F::Cancel);
        check(&wp, "Doc 1 Pg 1", 11);
        // and at the bottom without Reveal Codes
        f(&mut wp, F::RevealCodes);
        f(&mut wp, k);
        let s = rows(&wp);
        assert!(s[24].contains(what) && !s.iter().any(|r| r.contains(RESTORE)), "{what}: {s:#?}");
    }
    // Block, Typeover, a message
    let mut wp = two_lines();
    f(&mut wp, F::Block);
    check(&wp, "Block on", 11);
    f(&mut wp, F::Move);
    check(&wp, "1 Block; 2 Tab", 11);
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Typeover);
    check(&wp, "Typeover", 11);
    f(&mut wp, F::SearchFwd);
    typed(&mut wp, "zzz");
    f(&mut wp, F::SearchFwd);
    check(&wp, "* Not found *", 11);
}

#[test]
fn a_full_screen_menu_covers_all_and_the_split_screen_returns() {
    let mut wp = two_lines();
    f(&mut wp, F::Format);
    let s = rows(&wp);
    assert!(s[24].starts_with("Selection:") && !s.iter().any(|r| r.contains(RESTORE)), "{s:#?}");
    f(&mut wp, F::Cancel);
    check(&wp, "Doc 1 Pg 1", 11);
}

#[test]
fn table_edit_and_the_thesaurus_put_reveal_codes_away() {
    let mut wp = two_lines();
    f(&mut wp, F::Enter);
    f(&mut wp, F::ColumnsTable);
    typed(&mut wp, "21");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    let s = rows(&wp);
    assert!(s[24].starts_with("1 Size; 2 Format") && !s.iter().any(|r| r.contains("[HRt]") || r.contains(RESTORE)), "{s:#?}");
    // its own menus stay at the bottom
    typed(&mut wp, "1");
    let s = rows(&wp);
    assert!(s[24].starts_with("Table Size: 1 Rows; 2 Columns"), "{s:#?}");
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Exit);
    check(&wp, "Doc 1 Pg 1", 11);
    f(&mut wp, F::Thesaurus);
    let s = rows(&wp);
    assert!(!s.iter().any(|r| r.contains("[HRt]") || r.contains(RESTORE)), "{s:#?}");
    f(&mut wp, F::Cancel);
    while wp.has_screens() {
        f(&mut wp, F::Cancel);
    }
    check(&wp, "Doc 1 Pg 1", 11);
}

#[test]
fn a_click_hits_the_menu_where_it_is_now() {
    let mut wp = two_lines();
    f(&mut wp, F::Font);
    let s = rows(&wp);
    let col = s[11].find("2 Appearance").unwrap() + 3;
    assert!(wp.hits.borrow().iter().all(|h| h.row != 24), "nothing to click on the bottom line");
    wp.mouse(MouseKind::Down, col, 24);
    assert!(rows(&wp)[11].starts_with("1 Size"));
    wp.mouse(MouseKind::Down, col, 11);
    // (more than one line wide: the second one is on the status line)
    let s = rows(&wp);
    assert!(s[10].starts_with("1 Bold") && s[11].starts_with("9 Stkout: 0") && s[24] == RESTORE, "{s:#?}");
    // a click in the codes still goes to the text once the menu is gone
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Cancel);
    draw(&wp);
    assert!(wp.hits.borrow().iter().any(|h| h.row == 13 && matches!(h.action, HitAction::Cursor(_))));
}

#[test]
fn lines_of_the_window_moves_the_split() {
    // (typed, lines over the codes), measured
    for (n, status) in [("5", 5), ("12", 12), ("20", 20), ("0", 20), ("24", 20), ("1", 2), ("2", 2)] {
        let mut wp = two_lines();
        f(&mut wp, F::Screen);
        typed(&mut wp, "1");
        check(&wp, "Number of lines in this window: 11", 11);
        typed(&mut wp, n);
        f(&mut wp, F::Enter);
        check(&wp, "Doc 1 Pg 1", status);
        assert!(wp.split.is_none() && wp.settings.reveal_rows == 10);
        // it stays so when Reveal Codes comes back
        f(&mut wp, F::RevealCodes);
        assert_eq!(wp.status_row(), 24);
        f(&mut wp, F::RevealCodes);
        assert_eq!(wp.status_row(), status, "{n}");
    }
}

#[test]
fn reveal_codes_stays_on_after_exit() {
    for six in [false, true] {
        let mut wp = fresh(six);
        typed(&mut wp, "abc");
        f(&mut wp, F::RevealCodes);
        f(&mut wp, F::Exit);
        typed(&mut wp, "nn");
        assert!(!wp.quit && !wp.has_screens() && wp.ed_ref().is_empty() && wp.ed_ref().reveal, "{six}\n{:#?}", rows(&wp));
        // and off stays off
        f(&mut wp, F::RevealCodes);
        typed(&mut wp, "abc");
        f(&mut wp, F::Exit);
        typed(&mut wp, "nn");
        assert!(!wp.quit && wp.ed_ref().is_empty() && !wp.ed_ref().reveal, "{six}");
        // the other document, left for good: on in the one it goes to
        typed(&mut wp, "one");
        f(&mut wp, F::RevealCodes);
        f(&mut wp, F::Switch);
        assert!(wp.cur == 1 && wp.ed_ref().reveal);
        typed(&mut wp, "two");
        f(&mut wp, F::Exit);
        typed(&mut wp, "ny");
        assert!(wp.cur == 0 && !wp.quit && wp.ed_ref().reveal, "{six}");
    }
}

#[test]
fn one_switch_in_5_1_and_one_for_each_document_in_6_2() {
    for six in [false, true] {
        let mut wp = fresh(six);
        typed(&mut wp, "abc");
        f(&mut wp, F::RevealCodes);
        f(&mut wp, F::Switch);
        assert!(wp.cur == 1 && wp.ed_ref().reveal, "a new document starts as the one before it");
        f(&mut wp, F::RevealCodes);
        f(&mut wp, F::Switch);
        assert_eq!((wp.cur, wp.ed_ref().reveal), (0, six));
        f(&mut wp, F::Switch);
        assert_eq!((wp.cur, wp.ed_ref().reveal), (1, false));
    }
}

#[test]
fn a_footnote_has_reveal_codes_as_its_document() {
    for six in [false, true] {
        let mut wp = fresh(six);
        typed(&mut wp, "abc");
        f(&mut wp, F::RevealCodes);
        crate::subedit::open_note(&mut wp, crate::doc::NoteKind::Foot, 3, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: crate::doc::NoteKind::Foot, els }));
        assert!(wp.ed_ref().reveal);
        if !six {
            let s = rows(&wp);
            assert!(s[11].starts_with("Footnote:") && s[24] == RESTORE, "{s:#?}");
            f(&mut wp, F::Move);
            let s = rows(&wp);
            assert!(s[11].starts_with("1 Sentence; 2 Para") && !s[11].contains("Footnote"), "{s:#?}");
            f(&mut wp, F::Cancel);
        }
        // off in the note: 5.1 has it on again behind it, 6.2 stays off
        f(&mut wp, F::RevealCodes);
        assert!(!wp.ed_ref().reveal);
        f(&mut wp, F::Exit);
        assert!(!wp.has_screens() && wp.ed_ref().reveal != six, "{six}");
    }
}

#[test]
fn initial_codes_always_shows_its_codes() {
    let mut wp = fresh(false);
    typed(&mut wp, "abc");
    crate::subedit::open_initial(&mut wp, "Initial Codes", vec![], |_, _| {});
    let s = rows(&wp);
    assert!(s[11].starts_with("Initial Codes:") && s[24].is_empty() && s[12].contains('▲'), "{s:#?}");
    f(&mut wp, F::RevealCodes);
    assert!(wp.ed_ref().reveal);
    f(&mut wp, F::Move);
    let s = rows(&wp);
    assert!(s[11].contains("1 Sentence; 2 Para") && s[24].is_empty(), "{s:#?}");
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens() && !wp.ed_ref().reveal);
}

/// A macro of 5.1: {CHAR} and {PROMPT} write on the status line; a message
/// with a position goes where it says, the bottom line too.
#[test]
fn macro_messages_go_over_the_status_line() {
    let w = |s: &str| s.chars().map(|c| c as u16).collect::<Vec<_>>();
    let mut m = vec![0xFC0A];
    m.extend(w("1~Pick one: ~"));
    m.push(0xFC0A);
    m.extend(w("1~"));
    m.extend([0x8010, 0x8005, 0x8018]);
    m.extend(w("at the bottom~"));
    m.extend(w("z"));
    let mut wp = two_lines();
    crate::wpm::run_body(&mut wp, "T", m);
    while crate::wpm::step(&mut wp) {}
    check(&wp, "Pick one:", 11);
    crate::wpm::feed_key(&mut wp, &Input::Char('x'));
    while crate::wpm::step(&mut wp) {}
    let s = rows(&wp);
    assert!(s[24].contains("at the bottom") && s[11].contains("Doc 1 Pg 1"), "{s:#?}");
    crate::wpm::feed_key(&mut wp, &Input::Char('x'));
    while crate::wpm::step(&mut wp) {}
    check(&wp, "Doc 1 Pg 1", 11);
    // over an open menu the message is on top
    let mut m = vec![0xFC0A];
    m.extend(w("1~Pick one: ~"));
    let mut wp2 = two_lines();
    f(&mut wp2, F::Move);
    crate::wpm::run_body(&mut wp2, "T", m);
    while crate::wpm::step(&mut wp2) {}
    check(&wp2, "Pick one:", 11);
    assert!(wp.ed_ref().doc.els.contains(&El::Ch('z')));
}

#[test]
fn reveal_codes_in_6_2_keeps_the_status_line_at_the_bottom() {
    let mut wp = fresh(true);
    typed(&mut wp, "abc");
    let before = (wp.rows - 3 - wp.reveal_window_rows()).saturating_sub(wp.doc_top());
    f(&mut wp, F::RevealCodes);
    assert_eq!(wp.doc_rows(), before);
    f(&mut wp, F::SearchFwd);
    assert!(!rows(&wp).iter().any(|r| r.contains(RESTORE)));
}

#[test]
fn the_menu_bar_leaves_the_lines_of_reveal_codes() {
    let mut wp = two_lines();
    crate::dlg::set_extras(false);
    f(&mut wp, F::MenuBar);
    let s = rows(&wp);
    assert!(s[0].starts_with("File Edit") && s[11].contains("Doc 1 Pg 1") && s[24] == RESTORE, "{s:#?}");
    typed(&mut wp, "f");
    let s = rows(&wp);
    assert!(s[1].contains("Retrieve") && s[11].contains("Doc 1 Pg 1") && s[15].contains("│") && s[24] == RESTORE, "{s:#?}");
}

/// Small and narrow screens: nothing panics, and the prompt is on the screen.
#[test]
fn small_screens() {
    for (cols, h) in [(40, 25), (40, 10), (80, 6), (80, 7), (80, 8), (80, 9), (20, 6), (20, 12), (132, 50)] {
        for size in [1, 10, 20] {
            for bar in [false, true] {
                let mut wp = two_lines();
                wp.settings.reveal_rows = size;
                wp.settings.menu_bar_visible = bar;
                wp.resize(cols, h);
                for k in [F::Font, F::Move, F::SearchFwd, F::Save, F::Exit, F::ColumnsTable, F::Graphics, F::Spell, F::List] {
                    f(&mut wp, k);
                    let g = draw(&wp);
                    if let Some((c, r)) = g.cursor {
                        assert!(r < h, "{k:?} {cols}x{h}: {c} {r}");
                    }
                    for x in wp.hits.borrow().iter() {
                        assert!(x.row < h, "{k:?} {cols}x{h}");
                    }
                    for _ in 0..4 {
                        f(&mut wp, F::Cancel);
                    }
                }
                f(&mut wp, F::Save);
                let s = rows(&wp);
                assert!(s.iter().any(|r| r.contains("Document to be")), "{cols}x{h} {size} {bar}: {s:#?}");
            }
        }
    }
}

/// Ctrl-F3, 1 as measured: the lines of the two windows, each with its
/// status line, for every number typed.
#[test]
fn two_windows_have_a_status_line_each() {
    // (typed in the upper window; its status line, the ruler)
    for (n, status) in [("1", 2), ("2", 2), ("3", 3), ("11", 11), ("20", 20), ("21", 23), ("22", 23), ("23", 23), ("24", 24), ("0", 24), ("30", 24)] {
        let mut wp = fresh(false);
        typed(&mut wp, "Hello world");
        f(&mut wp, F::Screen);
        typed(&mut wp, "1");
        typed(&mut wp, n);
        f(&mut wp, F::Enter);
        let s = rows(&wp);
        assert!(s[status].contains("Doc 1 Pg 1"), "{n} {s:#?}");
        assert!(status == 24 || s[status + 1].contains('▲'), "{n} {s:#?}");
        assert_eq!(s[24].contains("Doc 2 Pg 1"), status <= 20, "{n} {s:#?}");
    }
    // the lower window
    for (n, ruler) in [("1", 21), ("2", 21), ("3", 20), ("11", 12), ("20", 3)] {
        let mut wp = fresh(false);
        typed(&mut wp, "Hello world");
        f(&mut wp, F::Switch);
        typed(&mut wp, "low");
        f(&mut wp, F::Screen);
        typed(&mut wp, "1");
        typed(&mut wp, n);
        f(&mut wp, F::Enter);
        let s = rows(&wp);
        assert!(s[ruler].contains('▼') && s[ruler - 1].contains("Doc 1 Pg 1") && s[ruler + 1].trim() == "low" && s[24].contains("Doc 2 Pg 1"), "{n} {s:#?}");
    }
    // 21 to 23: the lower document alone with the bar below
    let mut wp = fresh(false);
    f(&mut wp, F::Switch);
    typed(&mut wp, "low");
    wp.set_window(22);
    let s = rows(&wp);
    assert!(s[0].trim() == "low" && s[23].contains("Doc 2 Pg 1") && s[24].contains('▲'), "{s:#?}");
}

fn windows() -> Wp {
    let mut wp = fresh(false);
    typed(&mut wp, "Hello world");
    f(&mut wp, F::Enter);
    typed(&mut wp, "second line");
    f(&mut wp, F::Screen);
    typed(&mut wp, "111");
    f(&mut wp, F::Enter);
    wp
}

#[test]
fn prompts_of_the_upper_window_are_on_its_status_line() {
    let keys: [(F, &str); 7] = [(F::Move, "1 Sentence"), (F::Save, "Document to be saved:"), (F::SearchFwd, "-> Srch:"), (F::Retrieve, "Document to be retrieved:"), (F::MergeSort, "1 Merge"), (F::Exit, "Save document?"), (F::MacroDefine, "Define macro:")];
    for (k, what) in keys {
        let mut wp = windows();
        crate::dlg::set_extras(false);
        f(&mut wp, k);
        let s = rows(&wp);
        assert!(s[11].contains(what) && s[12].contains('▲') && s[24].contains("Doc 2 Pg 1") && !s[24].contains(what), "{what} {s:#?}");
        assert!(draw(&wp).cursor.is_none_or(|c| c.1 == 11), "{what}");
        // in the lower window: the bottom line
        let mut wp = windows();
        crate::dlg::set_extras(false);
        f(&mut wp, F::Switch);
        typed(&mut wp, "low");
        f(&mut wp, k);
        let s = rows(&wp);
        assert!(s[24].contains(what) && s[11].contains("Doc 1 Pg 1") && s[13].trim() == "low", "{what} {s:#?}");
    }
    crate::dlg::set_extras(true);
    // Block on, a message
    let mut wp = windows();
    f(&mut wp, F::Block);
    let s = rows(&wp);
    assert!(s[11].starts_with("Block on") && s[11].contains("Doc 1") && s[24].trim_start().starts_with("Doc 2"), "{s:#?}");
    // a full-screen menu covers all; Table Edit has the whole screen
    let mut wp = windows();
    f(&mut wp, F::Format);
    assert!(!rows(&wp).iter().any(|r| r.contains("Doc 2")));
    let mut wp = windows();
    f(&mut wp, F::ColumnsTable);
    typed(&mut wp, "21");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    let s = rows(&wp);
    assert!(s[2].starts_with('╔') || s[2].contains('╔'), "{s:#?}");
    assert!(s[24].starts_with("1 Size;") && !s[11].contains("Doc"), "{s:#?}");
    f(&mut wp, F::Exit);
    let s = rows(&wp);
    assert!(s[11].contains("Doc 1 Pg 1") && s[24].contains("Doc 2 Pg 1"), "{s:#?}");
    // Reveal Codes of the current document has the whole screen
    f(&mut wp, F::RevealCodes);
    let s = rows(&wp);
    assert!(s[24] == RESTORE && !s.iter().any(|r| r.contains("Doc 2")), "{s:#?}");
}

#[test]
fn a_click_goes_to_the_window_it_is_in() {
    for bar in [false, true] {
        let mut wp = windows();
        f(&mut wp, F::Switch);
        typed(&mut wp, "low");
        wp.settings.menu_bar_visible = bar;
        let top = wp.doc_top();
        draw(&wp);
        wp.mouse(MouseKind::Down, 9, top + 1);
        assert!(wp.cur == 0 && wp.ed_ref().cursor == 14, "{bar} {} {}", wp.cur, wp.ed_ref().cursor);
        draw(&wp);
        wp.mouse(MouseKind::Down, 8, top + 13);
        assert!(wp.cur == 1 && wp.ed_ref().cursor == 1, "{bar} {} {}", wp.cur, wp.ed_ref().cursor);
        // the status line and the ruler between them are no text
        draw(&wp);
        wp.mouse(MouseKind::Down, 1, top + 11);
        wp.mouse(MouseKind::Down, 1, top + 12);
        assert_eq!(wp.cur, 1);
    }
}

/// Up and Down at "Number of lines in this window:" move the bar at once.
#[test]
fn up_and_down_move_the_bar_at_the_prompt() {
    let says = |wp: &Wp, n: usize, row: usize| {
        let s = rows(wp);
        assert_eq!(s[row], format!("Number of lines in this window: {n}"), "{s:#?}");
        assert_eq!(draw(wp).cursor, Some((32, row)));
    };
    // one window: up from 24
    let mut wp = fresh(false);
    typed(&mut wp, "Hello world");
    f(&mut wp, F::Screen);
    typed(&mut wp, "1");
    says(&wp, 24, 24);
    for n in [23, 20, 19, 18] {
        f(&mut wp, F::Up);
        says(&wp, n, n);
    }
    f(&mut wp, F::Down);
    says(&wp, 19, 19);
    for n in [20, 23, 24, 2, 3] {
        f(&mut wp, F::Down);
        says(&wp, n, n);
    }
    for n in [2, 24] {
        f(&mut wp, F::Up);
        says(&wp, n, n);
    }
    f(&mut wp, F::Up);
    // Cancel leaves the bar where it is
    f(&mut wp, F::Up);
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens() && wp.status_row() == 20);
    // a number typed after an arrow counts
    f(&mut wp, F::Screen);
    typed(&mut wp, "1");
    f(&mut wp, F::Up);
    typed(&mut wp, "5");
    f(&mut wp, F::Enter);
    assert_eq!(wp.status_row(), 5);
    // the lower window: the prompt at the bottom, Up gives it lines
    let mut wp = windows();
    f(&mut wp, F::Switch);
    f(&mut wp, F::Screen);
    typed(&mut wp, "1");
    says(&wp, 11, 24);
    f(&mut wp, F::Up);
    says(&wp, 12, 24);
    f(&mut wp, F::Cancel);
    wp.set_window(24);
    f(&mut wp, F::Screen);
    typed(&mut wp, "1");
    says(&wp, 24, 24);
    f(&mut wp, F::Down);
    says(&wp, 20, 24);
    f(&mut wp, F::Up);
    says(&wp, 24, 24);
    f(&mut wp, F::Up);
    says(&wp, 23, 23);
    for n in [2, 3, 4] {
        f(&mut wp, F::Up);
        says(&wp, n, 24);
    }
    // Reveal Codes: 2 to 20 and round
    let mut wp = two_lines();
    f(&mut wp, F::Screen);
    typed(&mut wp, "1");
    for (k, n) in [(F::Up, 10), (F::Up, 9), (F::Down, 10), (F::Down, 11)] {
        f(&mut wp, k);
        says(&wp, n, n);
        assert_eq!(rows(&wp)[24], RESTORE);
    }
    wp.reveal_lines = Some(3);
    for (k, n) in [(F::Up, 2), (F::Up, 20), (F::Down, 2), (F::Down, 3)] {
        f(&mut wp, k);
        says(&wp, n, n);
    }
}

/// The status line above the bar is bold with Reveal Codes on as it is
/// without, but for the number behind Pos (measured), and the bottom line
/// has "Reveal Codes" bold in every colour scheme.
#[test]
fn the_status_line_above_the_bar_is_bold() {
    for colors in ["her", "wp", "mono"] {
        let mut wp = two_lines();
        wp.settings.colors = colors.into();
        wp.apply_doc_theme();
        let g = draw(&wp);
        let at = |r: usize, c: usize| (g.get(c, r).unwrap().fg, g.get(c, r).unwrap().flags);
        let s = rows(&wp);
        let doc = s[11].find("Doc 1").unwrap();
        let pos = s[11].find("Pos").unwrap() + 4;
        assert_eq!(at(11, doc), at(24, 6), "{colors}");
        assert_eq!(at(11, pos), at(24, 0), "{colors}");
        assert_ne!(at(24, 5 + 1), at(24, 0), "{colors}");
        assert_eq!(at(24, 17), at(24, 6), "{colors}");
        assert_eq!(at(24, 19), at(24, 0), "{colors}");
        assert!(s[24] == RESTORE);
    }
}

/// Table Edit and the comment screen entered with Reveal Codes on: the
/// whole screen, and the split screen again behind them.
#[test]
fn table_edit_and_the_comment_screen_with_reveal_codes() {
    let mut wp = two_lines();
    f(&mut wp, F::ColumnsTable);
    typed(&mut wp, "21");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    let s = rows(&wp);
    assert!(s[23].starts_with("Ctrl-Arrows") && s[24].starts_with("1 Size;") && !s[12].contains('▲'), "{s:#?}");
    typed(&mut wp, "2");
    let s = rows(&wp);
    assert!(s[23].starts_with("Cell:") && s[24].starts_with("Format:"), "{s:#?}");
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Exit);
    let s = rows(&wp);
    assert!(s[11].contains("Cell A1 Doc 1") && s[12].contains('▲') && s[24] == RESTORE, "{s:#?}");
    // Ctrl-F5, 4, 1
    let mut wp = two_lines();
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "41");
    let s = rows(&wp);
    assert!(s[0] == "Document Comment" && s[24] == "Press Exit when done" && !s.iter().any(|r| r.contains('▲')), "{s:#?}");
    typed(&mut wp, "cmt");
    f(&mut wp, F::Exit);
    let s = rows(&wp);
    assert!(s[11].contains("Doc 1 Pg 1") && s[24] == RESTORE && s.iter().any(|r| r.contains("[Comment]")), "{s:#?}");
}

#[test]
fn the_hyphenation_prompt_is_on_the_status_line() {
    if crate::hyph::prompt_mode() == 0 {
        return;
    }
    let mut wp = two_lines();
    let before = wp.ed_ref().doc.els.len();
    wp.push(Box::new(crate::fmtmenu::HyphPrompt { a: 0, letters: (0..5).collect(), pos: 3 }));
    assert_eq!(before, wp.ed_ref().doc.els.len());
    check(&wp, "Position hyphen; Press ESC Hel-lo", 11);
    assert_eq!(draw(&wp).cursor, Some((30, 11)));
    let g = draw(&wp);
    assert_eq!(g.get(0, 11).unwrap().fg, wp.theme.bold.fg);
}

/// A screen with three lines at the bottom stays there; what it leaves free
/// of the last one shows the line of Reveal Codes, not a second status line
/// (review of round 2.0.14, number 10).  The menus have two lines at most.
#[test]
fn three_lines_at_the_bottom_leave_no_second_status_line() {
    struct Three;
    impl crate::ui::Screen for Three {
        fn input(&mut self, _wp: &mut Wp, _i: &Input) -> crate::ui::Outcome {
            crate::ui::Outcome::Close
        }
        fn draw(&self, wp: &Wp, g: &mut Grid) {
            let row = g.rows - 1;
            g.text(0, row - 2, "one", wp.theme.normal);
            g.text(0, row - 1, "two", wp.theme.normal);
            g.text(0, row, "a b c", wp.theme.normal);
            wp.hit(row, 0, 5, HitAction::Input(Input::Char('a')));
        }
    }
    let mut wp = two_lines();
    wp.push(Box::new(Three));
    let s = rows(&wp);
    assert!(s[22].starts_with("one") && s[23] == "two" && s[24] == "a b c Reveal Codes to restore screen", "{s:#?}");
    assert_eq!(s.iter().filter(|r| r.contains("Doc 1 Pg 1")).count(), 1, "{s:#?}");
    assert_eq!(wp.hits.borrow().iter().filter(|h| h.row == 24).count(), 1);
}
