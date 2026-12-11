//! Round 2.0.7, fixes after the review: the "Page(s):" answer of 5.1 on a
//! document without New Page Numbers, Edit > Cut and Paste of 6.2 in a
//! table with no block, and the cost of the page number on the status line.

use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn wp_in(boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    if boxes {
        wp.settings.interface = "62".into();
    }
    wp
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

/// "Page(s):" of 5.1 on a plain document of six pages gives what the
/// selection by plain numbers (`printx::select`, what it was before the
/// pages were taken by the numbers they print with) gives, except where
/// the real 5.1 was seen to do otherwise (printed to a file, the file
/// read back: test-out/wp51rig, runs f2p*, f2q*).
#[test]
fn page_list_of_5_1_on_a_plain_document_is_as_before() {
    let mut wp = wp_in(false);
    for k in 1..=6 {
        if k > 1 {
            f(&mut wp, F::HardPage);
        }
        keys(&mut wp, &format!("p{k}"));
    }
    let (pages, nums) = crate::printx::numbered_pages(&mut wp);
    assert_eq!(pages.len(), 6);
    let page_keys = crate::printx::page_keys(&mut wp, pages.len()).expect("one page a sheet");
    let new = |a: &str| crate::printx::select_51(&crate::printx::parse_51(a), &page_keys, &nums);
    let old = |a: &str| crate::printx::select(&crate::printx::parse_51(a), &nums);
    let all: Vec<usize> = (0..6).collect();
    let none: Vec<usize> = vec![];
    let same = [
        "1-3", "2,5-7,10-", "-", "5-", "-3", "", "   ", "all", "(all)", "7", "2-99", "03", "01-03", "00003", "6", "1,3,5", "1 3", "1 - 3", "1;4", "2:", ":", ",", "--", "1--3", "4294967295", "2-4294967295", "2-99999999999", "99999999999", "o", "e", "d", "s", "2-5o", "e1-", "d-3", "s2", "3,1", "1-3,2-4", "x", "6-6", "2:2",
    ];
    for a in same {
        assert_eq!(new(a), old(a), "{a:?}");
    }
    // the deliberate differences, as the real 5.1 does them:
    // a range whose end lies before its start runs to the last page
    assert_eq!(new("3-1"), [2, 3, 4, 5]);
    assert_eq!(old("3-1"), none);
    assert_eq!(new("5-3"), [4, 5]);
    // there is no page 0: nothing (before: from the first page)
    assert_eq!(new("0-3"), none);
    assert_eq!(old("0-3"), [0, 1, 2]);
    // a start no page has prints nothing (before: from the first page, as
    // a start that was not a number counted as 1)
    assert_eq!(new("iv-"), none);
    assert_eq!(old("iv-"), all);
    assert_eq!(new("99999999999-"), none);
    assert_eq!(new("x-3"), none);
    assert_eq!(old("x-3"), [0, 1, 2]);
    // the pages of a section (`1:2`: page 2 of the first section; before:
    // no number, so nothing, or a range from the first page to the last)
    assert_eq!(new("1:2"), [1]);
    assert_eq!(old("1:2"), none);
    assert_eq!(new("1:2-1:4"), [1, 2, 3]);
    assert_eq!(old("1:2-1:4"), all);
    // "-0": from the first page to a page 0 that does not exist
    assert_eq!(new("-0"), all);
    assert_eq!(old("-0"), none);
}

/// Real 6.2: in a table, with no block, Cut and Paste and Copy and Paste
/// of the Edit menu are dimmed and do nothing (the key Ctrl-Del deletes
/// the row, the menu does not).
#[test]
fn edit_cut_and_paste_of_6_2_in_a_table_without_a_block_does_nothing() {
    let mut wp = wp_in(true);
    // Create Table: 3 columns, 1 row, OK; Close
    f(&mut wp, F::ColumnsTable);
    keys(&mut wp, "213");
    f(&mut wp, F::Enter);
    keys(&mut wp, "1");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    let before = wp.ed_ref().doc.els.clone();
    let e = wp.ed_ref();
    assert!(crate::tables::table_at(&e.doc.els, e.cursor).is_some(), "{}", screen(&wp));
    for item in ['e', 'y'] {
        f(&mut wp, F::MenuBar);
        keys(&mut wp, "e");
        keys(&mut wp, &item.to_string());
        let s = screen(&wp);
        assert!(!s.contains("Delete Row?") && wp.ed_ref().doc.els == before, "{item}: {s}");
        // (the menu is still open: the item is dimmed)
        assert!(s.contains("Cut and Paste"), "{item}: {s}");
        for _ in 0..3 {
            if wp.has_screens() {
                f(&mut wp, F::Esc);
            }
        }
        assert!(!wp.has_screens(), "{}", screen(&wp));
    }
    assert_eq!(wp.ed_ref().doc.els, before);
    // (the key still does it)
    f(&mut wp, F::Other(crate::keys::K62_CUT_PASTE));
    assert!(screen(&wp).contains("Delete Row?"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// The page number on the status line is drawn on every key: in a long
/// document it must cost next to nothing.
#[test]
fn page_number_of_the_status_line_is_quick_in_a_long_document() {
    let mut wp = wp_in(false);
    let para = "The quick brown fox jumps over the lazy dog and keeps running. ".repeat(8);
    let text: String = (0..2100).map(|_| format!("{para}\n")).collect();
    let e = wp.ed();
    e.doc = crate::doc::Document::from_text(&text);
    e.relayout();
    e.cursor = e.doc.els.len();
    let pages = e.layout.pages;
    assert!(pages >= 300, "{pages} pages");
    let time = |wp: &Wp| {
        let t = std::time::Instant::now();
        let mut sum = 0u64;
        for _ in 0..1000 {
            let e = wp.ed_ref();
            sum += crate::fmt::page_num_at(&e.doc, &e.layout, e.cursor) as u64;
        }
        assert_eq!(sum, pages as u64 * 1000);
        // (seconds for 1000 calls: milliseconds a call)
        t.elapsed().as_secs_f64()
    };
    let plain = time(&wp);
    // a New Page Number (1) at the top: the codes are counted
    let e = wp.ed();
    e.doc.els.insert(0, crate::doc::El::Code(crate::doc::Code::PageNumber(1)));
    e.relayout();
    e.cursor = e.doc.els.len();
    let numbered = time(&wp);
    eprintln!("page_num_at, {} elements, {pages} pages: {plain:.4} ms a call, {numbered:.4} ms with a New Page Number", wp.ed_ref().doc.els.len());
    assert!(plain < 0.1 && numbered < 0.1, "{plain} {numbered} ms a call");
}
