//! Round 2.0.7, second wave (issue 23 and what came of it, all checked on
//! the real 5.1): the page number of the document on the status line, in
//! Go To and in the "Page(s):" list of Print; the headers and footers in
//! force beside 3 Headers and 4 Footers of Format: Page; the keys Initial
//! Codes ignores; Exit from a header opened by a double click.

use crate::doc::{Code, El, Occurrence};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::{ScreenKind, Wp};

fn wp51() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    crate::dlg::set_extras(true);
    Wp::new(80, 25)
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn status(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or_default().to_string()
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

/// Shift-F8, 2 Page, 6 Page Numbering, 1 New Page Number, `n`, Exit.
fn new_number(wp: &mut Wp, n: &str) {
    f(wp, F::Format);
    keys(wp, "261");
    keys(wp, n);
    f(wp, F::Enter);
    f(wp, F::Exit);
}

fn page_of_cursor(wp: &mut Wp) -> u32 {
    let e = wp.ed();
    e.ensure_layout();
    e.layout.lines[e.layout.line_of(e.cursor)].page
}

fn go_to(wp: &mut Wp, n: &str) {
    f(wp, F::GoTo);
    keys(wp, n);
    f(wp, F::Enter);
}

/// Pages a, b, c with New Page Numbers where `nums` says (None: none).
fn three(wp: &mut Wp, nums: [Option<&str>; 3]) {
    for (k, (t, n)) in ["aaa", "bbb", "ccc"].iter().zip(nums).enumerate() {
        if let Some(n) = n {
            new_number(wp, n);
        }
        keys(wp, t);
        if k < 2 {
            f(wp, F::HardPage);
        }
    }
}

#[test]
fn status_line_shows_the_number_of_the_document() {
    let mut wp = wp51();
    new_number(&mut wp, "30");
    assert!(status(&wp).contains("Pg 30 "), "{}", status(&wp));
    keys(&mut wp, "a");
    f(&mut wp, F::HardPage);
    keys(&mut wp, "b");
    assert!(status(&wp).contains("Pg 31 "), "{}", status(&wp));
    // a code in the middle of a page counts from where it stands
    let mut wp = wp51();
    keys(&mut wp, "abc");
    f(&mut wp, F::Enter);
    new_number(&mut wp, "30");
    keys(&mut wp, "def");
    assert!(status(&wp).contains("Pg 30 "), "{}", status(&wp));
    f(&mut wp, F::Up);
    assert!(status(&wp).contains("Pg 1 "), "{}", status(&wp));
    // Roman numbers: in digits on the status line
    let mut wp = wp51();
    new_number(&mut wp, "iv");
    assert!(status(&wp).contains("Pg 4 "), "{}", status(&wp));
    // 6.2 the same
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.ed().insert_code(Code::PageNumber(30));
    wp.after_edit();
    assert!(status(&wp).contains("Pg 30 "), "{}", status(&wp));
    crate::dlg::set(false);
}

#[test]
fn go_to_takes_the_numbers_of_the_document() {
    let mut wp = wp51();
    three(&mut wp, [Some("30"), None, None]);
    go_to(&mut wp, "31");
    assert_eq!(page_of_cursor(&mut wp), 2);
    go_to(&mut wp, "30");
    assert_eq!(page_of_cursor(&mut wp), 1);
    go_to(&mut wp, "32");
    assert_eq!(page_of_cursor(&mut wp), 3);
    // a number before the first: the first page; past the last: the last
    go_to(&mut wp, "1");
    assert_eq!(page_of_cursor(&mut wp), 1);
    go_to(&mut wp, "99");
    assert_eq!(page_of_cursor(&mut wp), 3);
    // two pages numbered 5 (5, 5, 6): from the last page 5 is the first
    // of them, as in 5.1; 6 from there the second page
    let mut wp = wp51();
    three(&mut wp, [Some("5"), Some("5"), None]);
    go_to(&mut wp, "5");
    assert_eq!(page_of_cursor(&mut wp), 1);
    go_to(&mut wp, "6");
    assert_eq!(page_of_cursor(&mut wp), 2);
    // without New Page Numbers: the pages as they are
    let mut wp = wp51();
    three(&mut wp, [None, None, None]);
    go_to(&mut wp, "2");
    assert_eq!(page_of_cursor(&mut wp), 2);
    go_to(&mut wp, "1");
    assert_eq!(page_of_cursor(&mut wp), 1);
}

/// The pages "Page(s):" of 5.1 prints for `answer`.
fn printed(wp: &mut Wp, answer: &str) -> Vec<usize> {
    let (pages, nums) = crate::printx::numbered_pages(wp);
    let keys = crate::printx::page_keys(wp, pages.len()).expect("one page a sheet");
    crate::printx::select_51(&crate::printx::parse_51(answer), &keys, &nums)
}

#[test]
fn page_list_of_print_takes_numbers_and_sections() {
    let mut wp = wp51();
    three(&mut wp, [Some("30"), None, None]);
    assert_eq!(printed(&mut wp, "2"), Vec::<usize>::new());
    assert_eq!(printed(&mut wp, "1"), Vec::<usize>::new());
    assert_eq!(printed(&mut wp, "31"), [1]);
    assert_eq!(printed(&mut wp, "30-31"), [0, 1]);
    assert_eq!(printed(&mut wp, "31-"), [1, 2]);
    assert_eq!(printed(&mut wp, "-31"), [0, 1]);
    assert_eq!(printed(&mut wp, ""), [0, 1, 2]);
    // two sections that both have a page 5
    let mut wp = wp51();
    three(&mut wp, [Some("5"), Some("5"), None]);
    assert_eq!(printed(&mut wp, "5"), [0]);
    assert_eq!(printed(&mut wp, "2:5"), [1]);
    assert_eq!(printed(&mut wp, "6"), [2]);
    assert_eq!(printed(&mut wp, "5-6"), [0, 1, 2]);
    assert_eq!(printed(&mut wp, "2:5-2:6"), [1, 2]);
    assert_eq!(printed(&mut wp, "3:5"), Vec::<usize>::new());
    // Roman numbers by their letters
    let mut wp = wp51();
    three(&mut wp, [Some("iv"), None, None]);
    assert_eq!(printed(&mut wp, "iv"), [0]);
    assert_eq!(printed(&mut wp, "4"), Vec::<usize>::new());
    assert_eq!(printed(&mut wp, "iv-v"), [0, 1]);
    assert_eq!(printed(&mut wp, "VI"), [2]);
}

fn format_page_line(wp: &Wp, label: &str) -> String {
    screen(wp).lines().find(|l| l.contains(label)).unwrap_or_default().to_string()
}

#[test]
fn format_page_shows_the_headers_and_footers() {
    let mut wp = wp51();
    f(&mut wp, F::Format);
    keys(&mut wp, "2");
    assert!(format_page_line(&wp, "3 - Headers").ends_with("Headers"), "{}", screen(&wp));
    // Header A, Every Page; Footer A, Odd Pages; Header B, Even Pages
    for (k, t) in [("312", "hdr"), ("413", "ftr"), ("324", "hb")] {
        keys(&mut wp, k);
        keys(&mut wp, t);
        f(&mut wp, F::Exit);
    }
    assert!(screen(&wp).contains("Format: Page"), "{}", screen(&wp));
    assert!(format_page_line(&wp, "3 - Headers").ends_with(" HA Every page, HB Even pages"), "{}", screen(&wp));
    assert!(format_page_line(&wp, "4 - Footers").ends_with("FA Odd pages"), "{}", screen(&wp));
    // Discontinue Header A: it is no longer named
    keys(&mut wp, "311");
    assert!(format_page_line(&wp, "3 - Headers").ends_with("Headers") == false && format_page_line(&wp, "3 - Headers").ends_with(" HB Even pages"), "{}", screen(&wp));
    // before the codes: none in force
    f(&mut wp, F::Exit);
    wp.ed().cursor = 0;
    f(&mut wp, F::Format);
    keys(&mut wp, "2");
    assert!(format_page_line(&wp, "3 - Headers").ends_with("Headers"), "{}", screen(&wp));
    assert!(format_page_line(&wp, "4 - Footers").ends_with("Footers"), "{}", screen(&wp));
}

#[test]
fn initial_codes_ignore_keys_as_the_real_programs() {
    for six in [false, true] {
        let mut wp = wp51();
        crate::dlg::set(six);
        crate::subedit::edit_initial_codes(&mut wp);
        let n = wp.screens.len();
        for k in [F::MergeSort, F::EndField, F::Save, F::Setup, F::Switch, F::Print, F::MergeCodes] {
            f(&mut wp, k);
            assert_eq!(wp.screens.len(), n, "{six} {k:?}: {}", screen(&wp));
            assert!(wp.ed_ref().doc.els.is_empty(), "{six} {k:?}");
        }
        // Style and Screen: nothing in 5.1, their boxes in 6.2
        for k in [F::Style, F::Screen] {
            f(&mut wp, k);
            assert_eq!(wp.screens.len() > n, six, "{six} {k:?}: {}", screen(&wp));
            wp.screens.truncate(n);
        }
        // the keys that work there still do (Ctrl-F8: the font menu)
        f(&mut wp, F::Font);
        assert!(wp.screens.len() > n);
        wp.screens.truncate(n);
        assert!(matches!(wp.screens.last().map(|s| s.kind()), Some(ScreenKind::SubEdit)));
        crate::dlg::set(false);
    }
}

#[test]
fn exit_from_a_header_opened_by_a_double_click() {
    // 5.1 interface: back in Format: Page, as when Edit of Format: Page
    // opened it
    let mut wp = wp51();
    wp.ed().insert_code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: vec![El::Ch('h')] });
    wp.after_edit();
    wp.edit_code_at(0);
    assert!(screen(&wp).contains("Header A:  Press Exit when done"), "{}", screen(&wp));
    keys(&mut wp, "x");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Format: Page") && format_page_line(&wp, "3 - Headers").ends_with("HA Every page"), "{}", screen(&wp));
    assert!(matches!(&wp.ed_ref().doc.els[0], El::Code(Code::HeadFoot { els, .. }) if els.len() == 2));
    f(&mut wp, F::Exit);
    assert!(wp.screens.is_empty());
    // 6.2: back in the text (as Edit of the 6.2 box)
    crate::dlg::set(true);
    wp.edit_code_at(0);
    f(&mut wp, F::Exit);
    assert!(wp.screens.is_empty());
    crate::dlg::set(false);
}
