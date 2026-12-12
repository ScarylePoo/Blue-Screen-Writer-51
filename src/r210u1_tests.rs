//! Round 2.0.10, fixes after the review (U1): Go To, PgDn and leaving View
//! Document on a page that begins inside a table (and the cases around
//! it), and leaving View Document from a footnote.

use crate::doc::{Code, ColKind, El, TblOpt};
use crate::keys::{Func, Input};
use crate::ui::Wp;

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn func(wp: &mut Wp, f: Func) {
    wp.input(Input::Func(f));
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
}

fn doc_top(wp: &mut Wp) {
    func(wp, Func::Home);
    func(wp, Func::Home);
    func(wp, Func::Up);
}

/// "intro", then a table of `cols` columns and `rows` rows (Alt-F7 2 1),
/// Table Edit left with F7.
fn with_table(cols: usize, rows: usize) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    typed(&mut wp, "intro");
    func(&mut wp, Func::Enter);
    func(&mut wp, Func::ColumnsTable);
    typed(&mut wp, "21");
    typed(&mut wp, &cols.to_string());
    func(&mut wp, Func::Enter);
    typed(&mut wp, &rows.to_string());
    func(&mut wp, Func::Enter);
    func(&mut wp, Func::Exit);
    assert!(!wp.has_screens());
    wp.ed().relayout();
    wp
}

fn cur_page(wp: &mut Wp) -> u32 {
    let e = wp.ed();
    e.ensure_layout();
    let li = e.layout.line_of(e.cursor);
    e.layout.lines[li].page
}

/// The cursor is at the start of the first cell of the first table row
/// that begins on page `p`.
fn in_first_cell_of_page(wp: &mut Wp, p: u32, what: &str) {
    assert_eq!(cur_page(wp), p, "{what}: page");
    let e = wp.ed_ref();
    let t = crate::tables::table_at(&e.doc.els, e.cursor).unwrap_or_else(|| panic!("{what}: not in the table"));
    let (r, c) = t.locate(e.cursor).unwrap();
    assert_eq!(c, 0, "{what}: column");
    let page_of = |i: usize| e.layout.lines[e.layout.line_of(i)].page;
    let first = (0..t.rows.len()).find(|&k| page_of(t.cell_range(&e.doc.els, k, 0).0) == p).unwrap();
    assert_eq!(r, first, "{what}: row");
    assert_eq!(e.cursor, t.cell_range(&e.doc.els, r, 0).0, "{what}: start of the cell");
}

/// Review of 2.0.10, finding 2: a page that begins inside a table.  Go To
/// (Ctrl-Home and the page number), PgDn, PgUp and View Document left on
/// that page all land in the first cell of its first row, not in the last
/// cell of the page before.
#[test]
fn a_page_that_begins_in_a_table_is_reached_in_its_first_cell() {
    let mut wp = with_table(3, 70);
    assert!(wp.ed_ref().layout.pages >= 2);
    wp.ed().goto_page(2);
    in_first_cell_of_page(&mut wp, 2, "goto_page");
    // Ctrl-Home 2 Enter
    doc_top(&mut wp);
    assert_eq!(cur_page(&mut wp), 1);
    func(&mut wp, Func::GoTo);
    typed(&mut wp, "2");
    func(&mut wp, Func::Enter);
    assert!(!wp.has_screens());
    in_first_cell_of_page(&mut wp, 2, "Ctrl-Home 2");
    // PgDn from page 1
    doc_top(&mut wp);
    func(&mut wp, Func::PgDn);
    in_first_cell_of_page(&mut wp, 2, "PgDn");
    // PgUp from page 3 back to page 2
    if wp.ed_ref().layout.pages >= 3 {
        wp.ed().goto_page(3);
        in_first_cell_of_page(&mut wp, 3, "goto_page 3");
        func(&mut wp, Func::PgUp);
        in_first_cell_of_page(&mut wp, 2, "PgUp");
    }
    // View Document: Shift-F7 6, PgDn to page 2, F7
    doc_top(&mut wp);
    func(&mut wp, Func::Print);
    typed(&mut wp, "6");
    func(&mut wp, Func::PgDn);
    func(&mut wp, Func::Exit);
    assert!(!wp.has_screens());
    in_first_cell_of_page(&mut wp, 2, "View Document");
    // (its row on the third row of the screen, as 5.1 draws it)
    let e = wp.ed();
    let li = e.cur_line();
    assert_eq!(e.layout.drow_of_line(li), e.top_row + 2);
}

/// The same with a header row that is printed again on every page: the
/// first row of the table's own on the page.
#[test]
fn a_page_in_a_table_with_a_header_row() {
    let mut wp = with_table(2, 80);
    let e = wp.ed();
    let def = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::TblDef { .. }))).unwrap();
    e.doc.els.insert(def + 1, El::Code(Code::TblOpt(TblOpt { header_rows: 1, ..TblOpt::default() })));
    e.relayout();
    assert!(!e.layout.tbl_repeats.is_empty(), "the header is repeated");
    e.goto_page(2);
    in_first_cell_of_page(&mut wp, 2, "header row");
    let e = wp.ed_ref();
    let t = crate::tables::table_at(&e.doc.els, e.cursor).unwrap();
    assert!(t.locate(e.cursor).unwrap().0 > 1);
}

/// A page break inside a cell of many lines, a page that begins in
/// newspaper columns, and a page of plain text: the cursor goes to the
/// first line of the page, on that page.
#[test]
fn pages_beginning_in_a_long_cell_in_columns_and_in_text() {
    // a cell of 80 lines in a table of 2 x 3
    let mut wp = with_table(2, 3);
    let e = wp.ed();
    let def = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::TblDef { .. }))).unwrap();
    let t = crate::tables::parse(&e.doc.els, def).unwrap();
    let (s, _) = t.cell_range(&e.doc.els, 1, 0);
    let mut text = vec![];
    for k in 0..80 {
        text.extend(format!("x{k}").chars().map(El::Ch));
        text.push(El::Code(Code::HRt));
    }
    text.pop();
    e.doc.els.splice(s..s, text);
    e.relayout();
    assert!(e.layout.pages >= 2);
    e.goto_page(2);
    let c = e.cursor;
    let li = e.layout.line_of(c);
    assert_eq!(e.layout.lines[li].page, 2, "long cell");
    assert!(crate::tables::table_at(&e.doc.els, c).is_some());
    assert_eq!(c, e.line_home(li));
    // newspaper columns over several pages
    let mut wp = Wp::new(80, 25);
    let e = wp.ed();
    let mut els = vec![El::Code(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)];
    for k in 0..250 {
        els.extend(format!("c{k}").chars().map(El::Ch));
        els.push(El::Code(Code::HRt));
    }
    e.doc.els = els;
    e.cursor = 0;
    e.relayout();
    assert!(e.layout.pages >= 2);
    e.goto_page(2);
    let li = e.layout.line_of(e.cursor);
    assert_eq!(e.layout.lines[li].page, 2, "columns");
    assert_eq!(li, e.layout.lines.iter().position(|l| l.page == 2).unwrap());
    // plain text: the start of the first line, as before
    let mut wp = Wp::new(80, 25);
    let e = wp.ed();
    let mut els = vec![];
    for k in 0..120 {
        els.extend(format!("p{k}").chars().map(El::Ch));
        els.push(El::Code(Code::HRt));
    }
    e.doc.els = els;
    e.cursor = 0;
    e.relayout();
    e.goto_page(2);
    let first = e.layout.lines.iter().find(|l| l.page == 2).unwrap().start;
    assert_eq!(e.cursor, first);
}

/// Review of 2.0.10, finding 1: View Document from a footnote.  Round
/// 2.0.10 (V2): Print does nothing in a footnote, as measured on the real
/// 5.1 and 6.2, so View Document cannot be reached from there; Print and
/// what is typed after it leave the note's cursor where it was.
#[test]
fn leaving_view_document_from_a_footnote_keeps_the_note_cursor() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    for k in 0..80 {
        typed(&mut wp, &format!("line {k}"));
        func(&mut wp, Func::Enter);
    }
    typed(&mut wp, "abc");
    func(&mut wp, Func::Footnote);
    typed(&mut wp, "11");
    typed(&mut wp, "note text");
    assert!(wp.in_sub_editor());
    // (the note's editing screen is one of the screens)
    let depth = wp.screens.len();
    func(&mut wp, Func::Print);
    assert_eq!(wp.screens.len(), depth, "{}", screen(&wp));
    assert!(wp.in_sub_editor());
    typed(&mut wp, "X");
    let text: String = wp.ed_ref().doc.els.iter().filter_map(|x| if let El::Ch(c) = x { Some(*c) } else { None }).collect();
    assert!(text.ends_with("note textX"), "{text}");
}
