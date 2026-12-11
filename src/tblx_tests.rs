//! Tests of `tblx.rs`, `tblui.rs` and `tblops.rs`.

use super::tblx::*;
use super::*;

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, func: Func) {
    wp.input(Input::Func(func));
}

/// A 3×3 table with the texts `cells` (row by row), the cursor in cell
/// (r, c), Table Edit open; `boxes`: the 6.2 interface.
fn edit(boxes: bool, cells: &[&str], r: usize, c: usize) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    if boxes {
        wp.settings.interface = "62".into();
    }
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "213");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "3");
    f(&mut wp, Func::Enter);
    // (6.2: the box Create Table, OK)
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Exit);
    for (k, cell) in cells.iter().enumerate() {
        if k > 0 {
            f(&mut wp, Func::Tab);
        }
        keys(&mut wp, cell);
    }
    let e = wp.ed();
    let t = parse(&e.doc.els, 0).unwrap();
    goto_cell(e, &t, r, c);
    wp.after_edit();
    // (6.2: Alt-F7 opens the box Columns/Tables in a table too; Alt-F11 is Table Edit)
    if boxes {
        wp.input(Input::Func(Func::Other(crate::keys::K62_TABLE_EDIT)));
    } else {
        f(&mut wp, Func::ColumnsTable);
    }
    wp
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

fn table(wp: &Wp) -> Table {
    parse(&wp.ed_ref().doc.els, 0).unwrap()
}

fn info(wp: &Wp) -> Info {
    Info::of(&wp.ed_ref().doc.els, &table(wp))
}

fn bits(a: &[Attr]) -> u32 {
    a.iter().fold(0, |m, a| m | a.bit())
}

/// The attributes the characters of cell (r, c) are shown with.
fn shown(wp: &mut Wp, r: usize, c: usize) -> Vec<u32> {
    let t = table(wp);
    let e = wp.ed();
    e.ensure_layout();
    let (a, b) = t.cell_range(&e.doc.els, r, c);
    e.layout.lines.iter().flat_map(|l| l.cells.iter()).filter(|x| x.el >= a && x.el < b).map(|x| x.attrs.0).collect()
}

const NINE: [&str; 9] = ["a1", "b1", "c1", "a2", "b2", "c2", "a3", "b3", "c3"];

#[test]
fn cell_and_column_attributes_in_5_1() {
    // 2 Format, 1 Cell, 9 Attributes, 2 Appearance, 1 Bold
    let mut wp = edit(false, &NINE, 1, 1);
    keys(&mut wp, "219");
    assert!(screen(&wp).contains("Attributes: 1 Size; 2 Appearance; 3 Normal; 4 Reset; 5 Decimal Align: 0"), "{}", screen(&wp));
    keys(&mut wp, "21");
    assert_eq!(info(&wp).attrs(1, 1), Attr::Bold.bit());
    assert!(codes(&wp).contains("[Cell][Cell Attr:Bold]b2"), "{}", codes(&wp));
    // 1 Size, 5 Large: beside the bold
    keys(&mut wp, "21915");
    assert_eq!(info(&wp).attrs(1, 1), bits(&[Attr::Bold, Attr::Large]));
    // another size takes the place of the first
    keys(&mut wp, "21916");
    assert_eq!(info(&wp).attrs(1, 1), bits(&[Attr::Bold, Attr::VeryLarge]));
    // the text of the cell is shown with them, the other cells are not
    assert!(shown(&mut wp, 1, 1).iter().all(|a| *a == bits(&[Attr::Bold, Attr::VeryLarge])) && shown(&mut wp, 1, 1).len() == 2);
    assert!(shown(&mut wp, 1, 2).iter().all(|a| *a == 0) && shown(&mut wp, 2, 1).iter().all(|a| *a == 0));
    // the column: 2 Format, 2 Column, 6 Attributes, 2 Appearance, 4 Italic —
    // every cell of the column but the one that has its own (as 5.1 does)
    keys(&mut wp, "22624");
    let bv = bits(&[Attr::Bold, Attr::VeryLarge]);
    assert_eq!(info(&wp).col(1).attrs, Attr::Italic.bit());
    assert_eq!((info(&wp).attrs(0, 1), info(&wp).attrs(1, 1), info(&wp).attrs(2, 1), info(&wp).attrs(1, 0)), (Attr::Italic.bit(), bv, Attr::Italic.bit(), 0));
    assert!(codes(&wp).contains("[Col Fmt:Italic]") && codes(&wp).contains("[Cell Attr"), "{}", codes(&wp));
    assert!(shown(&mut wp, 2, 1).iter().all(|a| *a == Attr::Italic.bit()));
    // a cell of its own again, 3 Normal: nothing in this cell
    keys(&mut wp, "2193");
    assert_eq!((info(&wp).attrs(1, 1), info(&wp).cell(1, 1).attrs), (0, Some(0)));
    assert!(shown(&mut wp, 1, 1).iter().all(|a| *a == 0));
    // 4 Reset: as the column again
    keys(&mut wp, "2194");
    assert_eq!((info(&wp).attrs(1, 1), info(&wp).cell(1, 1).attrs), (Attr::Italic.bit(), None));
    // with Block on: every cell of the block; 5.1 starts from the cell's
    // own attributes (none: Normal), not from the column's
    f(&mut wp, Func::Block);
    f(&mut wp, Func::Right);
    keys(&mut wp, "21928");
    assert_eq!((info(&wp).attrs(1, 1), info(&wp).attrs(1, 2)), (Attr::Redline.bit(), Attr::Redline.bit()));
    // a column's attributes leave such a cell as it is
    wp.ed().block_anchor = None;
    keys(&mut wp, "22621");
    assert_eq!((info(&wp).attrs(1, 2), info(&wp).attrs(2, 2), info(&wp).col(2).attrs), (Attr::Redline.bit(), Attr::Bold.bit(), Attr::Bold.bit()));
    wp.ed().undo();
    // undo takes one step back
    wp.ed().undo();
    assert_eq!(info(&wp).attrs(1, 2), 0);
    // without the extras, Attributes is the fifth choice
    crate::dlg::set_extras(false);
    keys(&mut wp, "21");
    assert!(screen(&wp).contains("Cell: 1 Left; 2 Center; 3 Right; 4 Full; 5 Attributes: 0"), "{}", screen(&wp));
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("Attributes: 1 Size; 2 Appearance; 3 Normal; 4 Reset: 0"), "{}", screen(&wp));
    keys(&mut wp, "21");
    assert!(info(&wp).attrs(1, 2) & Attr::Bold.bit() != 0);
    crate::dlg::set_extras(true);
}

#[test]
fn cell_and_column_attributes_in_6_2() {
    let mut wp = edit(true, &NINE, 0, 0);
    keys(&mut wp, "1");
    let s = screen(&wp);
    for w in ["Cell Format", "1. Appearance", "2. Size", "3. Normal", "4. Justification", "7. Use Column", "[ ] Bold", "[ ] Strikeout", "[ ] Extra Large"] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    // 1 Appearance: its entries get the numbers; a number ticks one at once
    keys(&mut wp, "1");
    let s = screen(&wp);
    assert!(s.contains("1. [ ] Bold") && s.contains("9. [ ] Strikeout") && !s.contains("4. Justification"), "{s}");
    keys(&mut wp, "1");
    keys(&mut wp, "12");
    assert!(screen(&wp).contains("[X] Bold") && screen(&wp).contains("[X] Underline"), "{}", screen(&wp));
    keys(&mut wp, "11");
    assert_eq!(info(&wp).attrs(0, 0), Attr::Underline.bit());
    assert!(screen(&wp).contains("[ ] Attributes"), "the cell has its own: {}", screen(&wp));
    // 2 Size, 5 Large: beside the underline
    keys(&mut wp, "25");
    assert_eq!(info(&wp).attrs(0, 0), bits(&[Attr::Underline, Attr::Large]));
    // 3 Normal: none
    keys(&mut wp, "3");
    assert_eq!(info(&wp).attrs(0, 0), 0);
    f(&mut wp, Func::Exit);
    // the column: the cells without their own take its attributes
    keys(&mut wp, "2");
    let s = screen(&wp);
    for w in ["Column Format", "1. Appearance", "2. Size", "3. Normal", "5. Decimal Align Position", "9. [ ] Fixed Width", "8. Width"] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    keys(&mut wp, "14");
    f(&mut wp, Func::Exit);
    assert_eq!((info(&wp).col(0).attrs, info(&wp).attrs(2, 0), info(&wp).attrs(0, 0)), (Attr::Italic.bit(), Attr::Italic.bit(), 0));
    // 7 Use Column, 1 Attributes: the cell takes the column's again
    keys(&mut wp, "171");
    assert_eq!((info(&wp).cell(0, 0).attrs, info(&wp).attrs(0, 0)), (None, Attr::Italic.bit()));
    assert!(screen(&wp).contains("[X] Italic") && screen(&wp).contains("[X] Attributes"), "{}", screen(&wp));
    // 6.2 starts from what the cell shows: Bold beside the column's Italic
    keys(&mut wp, "11");
    f(&mut wp, Func::Exit);
    assert_eq!(info(&wp).cell(0, 0).attrs, Some(bits(&[Attr::Italic, Attr::Bold])));
    // the box is one undo step
    wp.ed().undo();
    assert_eq!(info(&wp).cell(0, 0).attrs, Some(0));
    crate::dlg::set(false);
}

#[test]
fn row_height_and_single_line_rows() {
    use crate::layout::VRow;
    let long = "one two three four five six seven eight nine ten eleven twelve";
    // the visual rows of text of table row r
    let rows_of = |wp: &mut Wp, r: usize| {
        let e = wp.ed();
        e.ensure_layout();
        let mut n = vec![0usize; 4];
        let mut cur = 0;
        for v in &e.layout.vrows {
            match v {
                VRow::Border { row, .. } => cur = *row,
                VRow::Lines(_) => n[cur.min(3)] += 1,
                _ => {}
            }
        }
        n[r]
    };
    let mut wp = edit(false, &[long, "b1", "c1", "a2"], 0, 0);
    let auto = rows_of(&mut wp, 0);
    assert!(auto >= 3, "{auto}");
    // 2 Format, 3 Row Height
    keys(&mut wp, "23");
    assert!(screen(&wp).contains("Row: 1 Single Fixed; 2 Single Auto; 3 Multi-line Fixed; 4 Multi-line Auto: 0"), "{}", screen(&wp));
    // 2: one line, as high as its text; what does not fit is not shown
    keys(&mut wp, "2");
    assert_eq!(info(&wp).row(0), RowX { height: None, single: true, mar: None });
    assert!(codes(&wp).contains("[Row Fmt:Single Line]"), "{}", codes(&wp));
    assert_eq!(rows_of(&mut wp, 0), 1);
    let shown: String = {
        let e = wp.ed();
        e.layout.lines.iter().filter(|l| l.start < 60).flat_map(|l| l.cells.iter().map(|c| c.ch)).collect()
    };
    assert!(shown.starts_with("one two") && !shown.contains("twelve"), "{shown}");
    // 3: several lines, 1" high — its line above and the spacing above
    // the text in it (5.1, measured), five lines of 12 point, whatever the text
    keys(&mut wp, "2331");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).row(0), RowX { height: Some(1200), single: false, mar: None });
    assert_eq!(rows_of(&mut wp, 0), 5);
    // on paper the row is 1" high from the top of its line to the next one
    let e = wp.ed();
    e.ensure_layout();
    let l = &e.layout;
    let borders: Vec<usize> = l.vrows.iter().enumerate().filter(|(_, v)| matches!(v, VRow::Border { .. })).map(|x| x.0).collect();
    assert_eq!(l.vrow_y[borders[1]] - l.vrow_y[borders[0]], 1200);
    // the second row is as high as its text
    assert_eq!(rows_of(&mut wp, 1), 1);
    // 1: one line, 0.5" high
    keys(&mut wp, "231.5");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).row(0), RowX { height: Some(600), single: true, mar: None });
    assert_eq!(rows_of(&mut wp, 0), 2);
    // 4: as it was
    keys(&mut wp, "234");
    assert_eq!(info(&wp).row(0), RowX::default());
    assert!(!codes(&wp).contains("[Row Fmt") && rows_of(&mut wp, 0) == auto, "{}", codes(&wp));
}

/// 5.1's Row Height offers the height the row has (its line above, its
/// spacing and text, in the last row the bottom line: 0.307", 0.28",
/// 0.32" in a new table, measured), takes any height above 0 (0.01" too:
/// the next row starts that far below the top of this one), ignores 0;
/// the last row's height ends the table.
#[test]
fn row_height_offers_the_row_s_own_height() {
    use crate::layout::VRow;
    let border_y = |wp: &mut Wp| {
        let e = wp.ed();
        e.ensure_layout();
        let l = &e.layout;
        let v: Vec<(i32, i32)> = l.vrows.iter().enumerate().filter_map(|(v, r)| if let VRow::Border { table, kind, row } = r { Some((l.vrow_y[v], l.tables[*table].border_height(*kind, *row))) } else { None }).collect();
        v
    };
    for (r, want) in [(0, "0.307\""), (1, "0.28\""), (2, "0.32\"")] {
        let mut wp = edit(false, &["a", "b", "c", "d", "e", "f", "g", "h", "i"], r, 0);
        keys(&mut wp, "231");
        assert!(screen(&wp).contains(&format!("Enter fixed height for row: {want}")), "{}", screen(&wp));
        // taken as offered: the table as it was
        let before = border_y(&mut wp);
        f(&mut wp, Func::Enter);
        assert_eq!(info(&wp).row(r).height, Some([368, 336, 384][r]));
        assert_eq!(border_y(&mut wp), before);
    }
    // 0.2": as in 5.1, the next row 0.2" below the top of this one
    let mut wp = edit(false, &["a", "b", "c", "d", "e", "f", "g", "h", "i"], 1, 0);
    keys(&mut wp, "231.2");
    f(&mut wp, Func::Enter);
    let b = border_y(&mut wp);
    assert_eq!(b[2].0 - b[1].0, 240);
    // 0.01" is taken; 5.1 would start the next row 0.01" below this
    // one's top, its text over this one's: here the next row's text
    // starts where this one's ends (0.167" down, a line of 12 point
    // below), never higher; 0: no change
    keys(&mut wp, "231.01");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).row(1).height, Some(12));
    let b = border_y(&mut wp);
    assert_eq!(b[2].0 - b[1].0, 200);
    assert_eq!(b[2].0 + b[2].1 - (b[1].0 + b[1].1), 200);
    keys(&mut wp, "2310");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).row(1).height, Some(12));
    // the fixed height is offered again as it is
    keys(&mut wp, "231");
    assert!(screen(&wp).contains("Enter fixed height for row: 0.01\""), "{}", screen(&wp));
    // the last row 0.5": the table ends 0.5" below its top
    let mut wp = edit(false, &["a", "b", "c", "d", "e", "f", "g", "h", "i"], 2, 0);
    keys(&mut wp, "231.5");
    f(&mut wp, Func::Enter);
    let b = border_y(&mut wp);
    assert_eq!(b[3].0 + b[3].1 - b[2].0, 600, "{b:?}");
}

#[test]
fn row_format_box_of_6_2() {
    let mut wp = edit(true, &NINE, 1, 0);
    keys(&mut wp, "3");
    let s = screen(&wp);
    for w in ["═ Row Format ═", "Row Margins", "1. Top:", "2. Bottom:", "Row Height", "3. ( ) Fixed:", "4. (•) Auto", "Lines of Text", "5. ( ) Single", "6. (•) Multiple", "7. [ ] Header Row", " OK ", " Cancel "] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    keys(&mut wp, "1.2");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "3.75");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("3. (•) Fixed:") && screen(&wp).contains("5. (•) Single"), "{}", screen(&wp));
    // 7 Header Row: this second row, and so the first too
    keys(&mut wp, "7");
    assert!(screen(&wp).contains("7. [X] Header Row"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).row(1), RowX { height: Some(900), single: true, mar: Some([240, 0]) });
    assert_eq!((info(&wp).row(0), opt_at(&wp.ed_ref().doc.els, 0).header_rows), (RowX::default(), 2));
    // the margins of this row only: the line above it is farther from its text
    let e = wp.ed();
    e.ensure_layout();
    let g = &e.layout.tables[0];
    use crate::layout::BorderKind;
    assert_eq!((g.border_height(BorderKind::Top, 0), g.border_height(BorderKind::Mid, 1), g.border_height(BorderKind::Mid, 2)), (48 + 120, 16 + 240, 16 + 120));
    // Cancel leaves everything; 4 Auto and 6 Multiple with OK take it back
    keys(&mut wp, "34");
    f(&mut wp, Func::Cancel);
    assert_eq!(info(&wp).row(1).height, Some(900));
    keys(&mut wp, "346");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).row(1), RowX { height: None, single: false, mar: Some([240, 0]) });
    // with Block on: every row of the block
    f(&mut wp, Func::Block);
    f(&mut wp, Func::Down);
    keys(&mut wp, "35");
    f(&mut wp, Func::Enter);
    assert!(info(&wp).row(1).single && info(&wp).row(2).single && !info(&wp).row(0).single);
    crate::dlg::set(false);
}

#[test]
fn decimal_alignment_and_its_position() {
    // the screen column of the decimal point of cell (r, 1)
    let point = |wp: &mut Wp, r: usize| {
        let t = table(wp);
        let e = wp.ed();
        e.ensure_layout();
        let (a, b) = t.cell_range(&e.doc.els, r, 1);
        e.layout.lines.iter().flat_map(|l| l.cells.iter()).find(|x| x.el >= a && x.el < b && x.ch == '.').map(|x| x.col)
    };
    let mut wp = edit(false, &["a1", "1.5", "c1", "a2", "123.456", "c2", "a3", "77", "c3"], 0, 1);
    assert_ne!(point(&mut wp, 0), None);
    let left = point(&mut wp, 0).unwrap();
    // 2 Format, 2 Column, 7 Decimal Align, 1 On
    keys(&mut wp, "2271");
    assert!(info(&wp).col(1).dec && codes(&wp).contains("[Col Fmt:Dec Align]"), "{}", codes(&wp));
    let (p0, p1) = (point(&mut wp, 0).unwrap(), point(&mut wp, 1).unwrap());
    assert!(p0 == p1 && p0 > left, "{p0} {p1} {left}");
    // two digits fit behind the point: the cell is 21 columns wide, its text ends 1 before its right line
    let right = {
        let e = wp.ed();
        e.layout.tables[0].x[2] / crate::layout::COL_WPU
    };
    assert_eq!(p0, right - 1 - 2);
    // a number without a point ends where the points stand
    let last7 = {
        let t = table(&wp);
        let e = wp.ed();
        let (a, b) = t.cell_range(&e.doc.els, 2, 1);
        e.layout.lines.iter().flat_map(|l| l.cells.iter()).filter(|x| x.el >= a && x.el < b).map(|x| x.col).max().unwrap()
    };
    assert_eq!(last7 + 1, p0);
    // 8 Decimal Position, 1 Digits: 4
    keys(&mut wp, "22814");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).col(1).pos, DecPos::Digits(4));
    assert_eq!(point(&mut wp, 0), Some(right - 1 - 4));
    // 2 Distance from the right edge: 1"
    keys(&mut wp, "22821");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).col(1).pos, DecPos::Dist(1200));
    assert_eq!(point(&mut wp, 1), Some(right - 10));
    // one cell not: 2 Format, 1 Cell, 9 Attributes, 5 Decimal Align, 2 Off
    keys(&mut wp, "21952");
    assert_eq!((info(&wp).cell(0, 1).dec, info(&wp).dec(0, 1), info(&wp).dec(1, 1)), (Some(false), None, Some(DecPos::Dist(1200))));
    assert_eq!(point(&mut wp, 0), Some(left));
    // a justification for the column ends the decimal alignment
    keys(&mut wp, "223");
    assert!(!info(&wp).col(1).dec && info(&wp).cell(0, 1).dec.is_none());
    // (the cell with a justification of its own keeps it, as in 5.1)
    assert_eq!(codes(&wp).matches("[Just:Right]").count(), 2, "{}", codes(&wp));
    // 6.2: Cell Format, 4 Justification, 6 Decimal Align
    let mut wp = edit(true, &["a1", "1.5"], 0, 1);
    keys(&mut wp, "14");
    assert!(screen(&wp).contains("6. ( ) Decimal Align") && screen(&wp).contains("5. ( ) Full, All Lines"), "{}", screen(&wp));
    keys(&mut wp, "6");
    assert_eq!(info(&wp).cell(0, 1).dec, Some(true));
    assert!(screen(&wp).contains("(■) Decimal Align"), "{}", screen(&wp));
    f(&mut wp, Func::Exit);
    // Column Format, 5 Decimal Align Position: 1 Digits or 2 Distance, typed
    keys(&mut wp, "251");
    keys(&mut wp, "3");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).col(1).pos, DecPos::Digits(3));
    keys(&mut wp, "52");
    assert_eq!(info(&wp).col(1).pos, DecPos::Dist(600));
    keys(&mut wp, ".75");
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("(■) Distance:  0.75\""), "{}", screen(&wp));
    f(&mut wp, Func::Exit);
    assert_eq!(info(&wp).col(1).pos, DecPos::Dist(900));
    crate::dlg::set(false);
}

/// Size Column to Fit counts the line at the left of the cells, which the
/// layout puts in front of their text: with an Extra Thick line the
/// longest line of the column still fits on one line after it.
#[test]
fn size_to_fit_counts_the_left_line() {
    let mut wp = edit(true, &["a1", "the longest b", "c1", "a2", "b2", "c2", "a3", "b3", "c3"], 0, 1);
    let t = table(&wp);
    let e = wp.ed();
    for r in (0..3).rev() {
        let at = t.rows[r][1];
        e.doc.els.insert(at + 1, El::Code(Code::CellFmt(CellFmt { lines: [Some(LineStyle::ExtraThick), None, None, None], shade: false })));
    }
    e.relayout();
    let t = table(&wp);
    goto_cell(wp.ed(), &t, 0, 1);
    wp.after_edit();
    set_width(&mut wp, fit_width);
    assert_eq!(table(&wp).cols[1], 14 * 120 + 200 + crate::layout::line_w(LineStyle::ExtraThick));
    wp.ed().ensure_layout();
    let t = table(&wp);
    let e = wp.ed_ref();
    let (a, b) = t.cell_range(&e.doc.els, 0, 1);
    let lines: Vec<usize> = (a..b).filter(|k| matches!(e.doc.els[*k], El::Ch(_))).map(|k| e.layout.line_of(k)).collect();
    assert!(lines.windows(2).all(|w| w[0] == w[1]), "the text of B1 wraps: {lines:?}");
    crate::dlg::set(false);
}

#[test]
fn fixed_width_columns_keep_their_width() {
    let mut i = Info { cols: vec![ColX::default(); 4], ..Default::default() };
    // room: the table takes from the last column, then from the one before
    assert_eq!(sized(&[1000, 1000, 1000, 1000], &i, 0, 1500, 4000), vec![1500, 1000, 1000, 500]);
    assert_eq!(sized(&[1000, 1000, 1000, 1000], &i, 0, 2000, 4000), vec![2000, 1000, 760, 240]);
    // a fixed column is passed over
    i.cols[3].fixed = true;
    assert_eq!(sized(&[1000, 1000, 1000, 1000], &i, 0, 1500, 4000), vec![1500, 1000, 500, 1000]);
    // a table that is narrower than the text grows
    assert_eq!(sized(&[1000, 1000, 1000, 1000], &i, 1, 1500, 6000), vec![1000, 1500, 1000, 1000]);
    // narrower: nothing else changes
    assert_eq!(sized(&[1000, 1000, 1000, 1000], &i, 1, 500, 4000), vec![1000, 500, 1000, 1000]);
    // in Table Edit: 2 Format, 2 Column, 9 Fixed Width, 1 On for the last column;
    // Ctrl-Right in the first takes from the second
    let mut wp = edit(false, &NINE, 0, 2);
    let w = table(&wp).cols.clone();
    keys(&mut wp, "2291");
    assert!(info(&wp).col(2).fixed && codes(&wp).contains("[Col Fmt:Fixed Width]"), "{}", codes(&wp));
    f(&mut wp, Func::Left);
    f(&mut wp, Func::Left);
    f(&mut wp, Func::WordRight);
    assert_eq!(table(&wp).cols, vec![w[0] + 120, w[1] - 120, w[2]]);
    // deleting the first column: the room goes to the second, not to the fixed one
    f(&mut wp, Func::Del);
    keys(&mut wp, "2");
    f(&mut wp, Func::Enter);
    assert_eq!(table(&wp).cols, vec![w[0] + w[1], w[2]]);
    assert!(info(&wp).col(1).fixed && !info(&wp).col(0).fixed);
    // Size Column to Fit of 6.2
    let mut wp = edit(true, &NINE, 0, 0);
    keys(&mut wp, "2zy");
    // (the text, the spacing and the double line at the left)
    assert_eq!(table(&wp).cols[0], 3 * 120 + 200 + crate::layout::line_w(LineStyle::Double));
    crate::dlg::set(false);
}

#[test]
fn settings_stay_with_columns_and_rows() {
    let mut wp = edit(false, &NINE, 0, 1);
    keys(&mut wp, "22621"); // column B bold
    keys(&mut wp, "232"); // row 1 single line
    // deleting the first row: the column keeps its attribute, the row setting goes with its row
    f(&mut wp, Func::Del);
    keys(&mut wp, "1");
    f(&mut wp, Func::Enter);
    assert_eq!((table(&wp).rows.len(), info(&wp).col(1).attrs, info(&wp).row(0)), (2, Attr::Bold.bit(), RowX::default()));
    // a row in front of the first: the column setting is still found
    f(&mut wp, Func::Typeover);
    keys(&mut wp, "1");
    f(&mut wp, Func::Enter);
    assert_eq!((info(&wp).col(1).attrs, info(&wp).attrs(0, 1), info(&wp).attrs(2, 1)), (Attr::Bold.bit(), Attr::Bold.bit(), Attr::Bold.bit()));
    // deleting column A: B becomes A and keeps it
    keys(&mut wp, "232");
    f(&mut wp, Func::Left);
    f(&mut wp, Func::Del);
    keys(&mut wp, "2");
    f(&mut wp, Func::Enter);
    assert_eq!((info(&wp).col(0).attrs, info(&wp).col(1).attrs), (Attr::Bold.bit(), 0));
    assert!(info(&wp).row(0).single, "{}", codes(&wp));
    // the codes go when the table becomes text
    f(&mut wp, Func::Exit);
    let e = wp.ed();
    remove_structure(e, 0);
    assert!(!codes(&wp).contains("Fmt:"), "{}", codes(&wp));
}

#[test]
fn stream_and_reveal_codes() {
    use crate::linefill::{Fill, FillKind, Pen};
    let all = [
        TblX::Cell(CellX { attrs: Some(bits(&[Attr::Bold, Attr::Large])), dec: Some(false) }),
        TblX::Cell(CellX { attrs: None, dec: Some(true) }),
        TblX::Col(ColX { attrs: Attr::Italic.bit(), dec: true, pos: DecPos::Digits(3), fixed: true, just: None }),
        TblX::Col(ColX { attrs: 0, dec: false, pos: DecPos::Dist(840), fixed: false, just: None }),
        TblX::Row(RowX { height: Some(600), single: true, mar: Some([100, 50]) }),
        TblX::Row(RowX { height: None, single: true, mar: None }),
        TblX::Look(LookX { pens: [Some(Pen { style: 2, color: Some((255, 0, 16)) }), None, Some(Pen::of(17)), None], fill: Some(Fill { kind: FillKind::Pattern(4), pct: 30, fg: Some((0, 0, 255)), bg: None, angle: 45 }) }),
        TblX::Look(LookX::default()),
    ];
    for x in all {
        let s = crate::stream::code_to_str(&Code::TblX(x));
        assert_eq!(crate::stream::str_to_code(&s), Some(Code::TblX(x)), "{s}");
    }
    assert_eq!(crate::stream::code_to_str(&Code::TblX(all[2])), "TblX|O|8|1|D|3|1");
    let shown: Vec<String> = all.iter().map(reveal).collect();
    assert_eq!(shown[0], "[Cell Attr:Bold, Large;No Dec Align]");
    assert_eq!(shown[2], "[Col Fmt:Italic;Dec Align;Digits 3;Fixed Width]");
    assert_eq!(shown[3], "[Col Fmt:Dec 0.7\"]");
    assert_eq!(shown[4], "[Row Fmt:Hgt 0.5\";Single Line;Margins 0.08\",0.04\"]");
    assert_eq!(shown[6], "[Cell Look:Left Double FF0010;Top Style 2;Fill Crosshatch 0000FF]");
}

// ---------------------------------------------------------------- tblops

#[test]
fn references_follow_their_cells() {
    use tblops::{Shift, map_refs};
    let ins = |f: &str, s: Shift| map_refs(f, &|r, c| s.map(r, c));
    assert_eq!(ins("A1+B3*SUM(A2:C4)", Shift::Rows { at: 1, n: 2 }), "A1+B5*SUM(A4:C6)");
    assert_eq!(ins("A1+B3*SUM(A2:C4)", Shift::Cols { at: 1, n: 1 }), "A1+C3*SUM(A2:D4)");
    // rows 2 and 3 taken out: what was below moves up, what is gone keeps its address
    assert_eq!(ins("A1+A2+A3+A4", Shift::Rows { at: 1, n: -2 }), "A1+A2+A3+A2");
    assert_eq!(ins("D1-B1", Shift::Cols { at: 0, n: -1 }), "C1-A1");
    // absolute addresses, other tables, names, functions and texts stay
    assert_eq!(ins("[A4]+TABLE_A.A4+TOTAL4+LOG10(A4)+\"A4\"", Shift::Rows { at: 0, n: 1 }), "[A4]+TABLE_A.A4+TOTAL4+LOG10(A5)+\"A4\"");
    // in Table Edit: a formula in C3, then rows and columns come and go
    let formula = |wp: &Wp| wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::Formula(f)) = e { Some(f.clone()) } else { None }).unwrap();
    let mut wp = edit(false, &["1", "2", "", "3", "4", "", "5", "6", ""], 2, 2);
    keys(&mut wp, "52");
    keys(&mut wp, "A1+B2+[A3]");
    f(&mut wp, Func::Enter);
    assert_eq!(formula(&wp), "A1+B2+[A3]");
    let at = |wp: &mut Wp, r: usize, c: usize| {
        let t = table(wp);
        goto_cell(wp.ed(), &t, r, c);
    };
    // a row in front of row 2
    at(&mut wp, 1, 0);
    f(&mut wp, Func::Typeover);
    keys(&mut wp, "1");
    f(&mut wp, Func::Enter);
    assert_eq!(formula(&wp), "A1+B3+[A3]");
    // a column in front of column A
    at(&mut wp, 0, 0);
    f(&mut wp, Func::Typeover);
    keys(&mut wp, "2");
    f(&mut wp, Func::Enter);
    assert_eq!(formula(&wp), "B1+C3+[A3]");
    // both away again
    f(&mut wp, Func::Del);
    keys(&mut wp, "2");
    f(&mut wp, Func::Enter);
    at(&mut wp, 1, 0);
    f(&mut wp, Func::Del);
    keys(&mut wp, "1");
    f(&mut wp, Func::Enter);
    assert_eq!(formula(&wp), "A1+B2+[A3]");
    // Move: row 1 is taken out and retrieved in front of row 2 (now the last but one)
    at(&mut wp, 0, 0);
    f(&mut wp, Func::Move);
    keys(&mut wp, "21");
    assert_eq!(formula(&wp), "A1+B1+[A3]");
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Enter);
    assert_eq!(table(&wp).rows.len(), 3);
    assert_eq!(formula(&wp), "A1+B1+[A3]");
}

fn two_tables() -> Vec<El> {
    let mut els = new_table(2, 2, 4800);
    els.push(El::Code(Code::HRt));
    els.extend(new_table(2, 2, 2400));
    els
}

#[test]
fn join_and_split_whole_tables() {
    use tblops::*;
    let mut els = two_tables();
    // the second table has a formula, a column attribute and options of its own
    let def2 = els.iter().rposition(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
    let t2 = parse(&els, def2).unwrap();
    crate::math::set_formula(&mut els, &t2, 1, 1, Some("A1+B1".into()));
    tblx::write(&mut els, def2, &[], &[(0, ColX { attrs: 1, ..Default::default() })], &[(1, RowX { single: true, ..Default::default() })], &[]);
    els.insert(def2 + 1, El::Code(Code::TblOpt(TblOpt { gray: 50, ..Default::default() })));
    assert_eq!(join_tables(&mut els, 0), Ok(()));
    let t = parse(&els, 0).unwrap();
    assert_eq!((t.rows.len(), t.cols.clone(), t.off, els.len()), (4, vec![2400, 2400], els.len() - 1, t.off + 1));
    assert_eq!(els.iter().filter(|e| matches!(e, El::Code(Code::TblDef { .. } | Code::TblOff | Code::TblOpt(_) | Code::HRt))).count(), 2);
    // its formula counts the rows of the whole table; its row keeps its setting; the column's is gone
    assert!(els.iter().any(|e| matches!(e, El::Code(Code::Formula(f)) if f == "A3+B3")), "{}", crate::ui::els_to_prompt(&els));
    let i = Info::of(&els, &t);
    assert_eq!((i.row(3).single, i.row(1).single, i.col(0).attrs), (true, false, 0));
    // nothing below, text between, other columns: no
    assert_eq!(join_tables(&mut els, 0), Err(NOT_BELOW));
    let mut other = new_table(2, 1, 2400);
    other.push(El::Ch('x'));
    other.extend(new_table(2, 1, 2400));
    assert_eq!(join_tables(&mut other, 0), Err(NOT_BELOW));
    let mut other = new_table(2, 1, 2400);
    other.extend(new_table(3, 1, 2400));
    assert_eq!(join_tables(&mut other, 0), Err(OTHER_COLUMNS));
    // split in front of row 3: two tables of two rows, the second with the columns,
    // the options and the column settings of the first
    tblx::write(&mut els, 0, &[], &[(1, ColX { fixed: true, ..Default::default() })], &[], &[]);
    els.insert(1, El::Code(Code::TblOpt(TblOpt { header_rows: 3, gray: 30, ..Default::default() })));
    crate::math::set_num_type(&mut els, 0, 0, 0, NumScope::Column, Some(CellNum::of(NumKind::Currency)));
    assert_eq!(split_table(&mut els, 0, 0), Err(FIRST_ROW));
    let def2 = split_table(&mut els, 0, 2).unwrap();
    let (a, b) = (parse(&els, 0).unwrap(), parse(&els, def2).unwrap());
    assert_eq!((a.rows.len(), b.rows.len(), a.cols.clone(), b.cols.clone()), (2, 2, vec![2400, 2400], vec![2400, 2400]));
    assert!(matches!(els[a.off + 1], El::Code(Code::HRt)) && def2 == a.off + 2);
    assert_eq!((opt_at(&els, 0), opt_at(&els, def2)), (TblOpt { header_rows: 2, gray: 30, ..Default::default() }, TblOpt { gray: 30, ..Default::default() }));
    assert!(Info::of(&els, &a).col(1).fixed && Info::of(&els, &b).col(1).fixed && Info::of(&els, &b).row(1).single);
    assert_eq!(crate::math::NumTypes::of(&els, &b).cols[0].map(|f| f.kind), Some(NumKind::Currency));
    assert_eq!(crate::math::NumTypes::of(&els, &a).cols[0].map(|f| f.kind), Some(NumKind::Currency));
    assert!(els.iter().any(|e| matches!(e, El::Code(Code::Formula(f)) if f == "A1+B1")));
    // and joined again: one table as before
    assert_eq!(join_tables(&mut els, 0), Ok(()));
    assert_eq!(parse(&els, 0).unwrap().rows.len(), 4);
}

#[test]
fn join_and_split_in_table_edit() {
    // 5.1: 1 Size, 4 Split Table Here; 3 Join with Next Table
    let mut wp = edit(false, &NINE, 1, 1);
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("1 Rows; 2 Columns; 3 Join with Next Table; 4 Split Table Here: 0"), "{}", screen(&wp));
    keys(&mut wp, "4");
    let defs = |wp: &Wp| wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::TblDef { .. }))).count();
    assert_eq!((defs(&wp), table(&wp).rows.len()), (2, 1));
    // the cursor is in the first row of the new table, in its column
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor).unwrap();
    assert!(t.def > 0 && t.locate(e.cursor) == Some((0, 1)) && t.rows.len() == 2);
    // in the first row: no
    keys(&mut wp, "14");
    assert_eq!(wp.message.as_deref(), Some(tblops::FIRST_ROW));
    // undo joins them again
    wp.ed().undo();
    assert_eq!((defs(&wp), table(&wp).rows.len()), (1, 3));
    wp.ed().redo();
    // Join from the first table
    f(&mut wp, Func::Exit);
    wp.ed().cursor = 3;
    wp.after_edit();
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "13");
    assert_eq!((defs(&wp), table(&wp).rows.len()), (1, 3));
    assert!(codes(&wp).contains("a2") && !codes(&wp).contains("[HRt]"), "{}", codes(&wp));
    keys(&mut wp, "13");
    assert_eq!(wp.message.as_deref(), Some(tblops::NOT_BELOW));
    // without the extras the menu is that of 5.1
    crate::dlg::set_extras(false);
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("1 Rows; 2 Columns: 0"), "{}", screen(&wp));
    crate::dlg::set_extras(true);
    // 6.2: Table Format, the buttons Join with Next Table (O) and Split Table Here (H)
    let mut wp = edit(true, &NINE, 2, 0);
    keys(&mut wp, "4");
    assert!(screen(&wp).contains(" Join with Next Table ") && screen(&wp).contains(" Split Table Here "), "{}", screen(&wp));
    keys(&mut wp, "h");
    assert_eq!((defs(&wp), table(&wp).rows.len()), (2, 2));
    f(&mut wp, Func::Exit);
    wp.ed().cursor = 3;
    wp.after_edit();
    wp.input(Input::Func(Func::Other(crate::keys::K62_TABLE_EDIT)));
    keys(&mut wp, "4o");
    assert_eq!((defs(&wp), table(&wp).rows.len()), (1, 3));
    crate::dlg::set(false);
}

#[test]
fn a_table_from_tabular_text_and_parallel_columns() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    keys(&mut wp, "Intro");
    f(&mut wp, Func::Enter);
    let from = wp.ed_ref().cursor;
    for (k, line) in [["Name", "Town", "Age"], ["Ann", "York", "31"], ["Bo", "", "7"]].iter().enumerate() {
        if k > 0 {
            f(&mut wp, Func::Enter);
        }
        for (j, cell) in line.iter().enumerate() {
            if j > 0 {
                f(&mut wp, Func::Tab);
            }
            keys(&mut wp, cell);
        }
    }
    f(&mut wp, Func::Enter);
    keys(&mut wp, "After");
    // block the three lines (the hard return of the last one too)
    let to = wp.ed_ref().cursor - 5;
    wp.ed().cursor = from;
    f(&mut wp, Func::Block);
    wp.ed().cursor = to;
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "21");
    assert!(screen(&wp).contains("Create Table from: 1 Tabular Text; 2 Parallel Columns: 0"), "{}", screen(&wp));
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("1 Size; 2 Format; 3 Lines"), "Table Edit opens: {}", screen(&wp));
    let e = wp.ed_ref();
    let t = table_at(&e.doc.els, e.cursor).unwrap();
    assert_eq!((t.rows.len(), t.cols.len(), t.locate(e.cursor)), (3, 3, Some((0, 0))));
    assert_eq!(codes(&wp), "Intro[HRt][Tbl Def:I;3,2.17\",2.17\",2.17\"][Row][Cell]Name[Cell]Town[Cell]Age[Row][Cell]Ann[Cell]York[Cell]31[Row][Cell]Bo[Cell][Cell]7[Tbl Off]After");
    assert!(wp.ed_ref().block_anchor.is_none());
    // one undo brings the text back
    wp.ed().undo();
    assert!(!codes(&wp).contains("[Tbl Def") && codes(&wp).contains("Ann[Tab]York[Tab]31[HRt]"), "{}", codes(&wp));
    // parallel columns: every group a row, the widths of the columns
    use tblops::*;
    let c = |c: Code| El::Code(c);
    let t = |s: &str| s.chars().map(El::Ch).collect::<Vec<_>>();
    let mut els = vec![c(Code::ColDef { kind: ColKind::Parallel, cols: vec![(1200, 3600), (4200, 9000)] }), c(Code::ColOn)];
    els.extend(t("Monday"));
    els.push(c(Code::HPg));
    els.extend(t("Wash"));
    els.push(c(Code::HRt));
    els.extend(t("Iron"));
    els.extend([c(Code::ColOff), c(Code::HRt), c(Code::ColOn)]);
    els.extend(t("Tuesday"));
    els.push(c(Code::HPg));
    els.extend(t("Rest"));
    els.push(c(Code::HRt));
    els.push(c(Code::ColOff));
    let (rows, widths) = parallel_cells(&els);
    assert_eq!(widths, Some(vec![2400, 4800]));
    let v = table_of(rows, 7800, widths);
    assert_eq!(crate::ui::els_to_prompt(&v), "[Tbl Def:I;2,2\",4\"][Row][Cell]Monday[Cell]Wash[HRt]Iron[Row][Cell]Tuesday[Cell]Rest[Tbl Off]");
    // tabular text: a line that starts with a tab, a line with more tabs than the others
    let mut els = vec![c(Code::Tab)];
    els.extend(t("a"));
    els.push(c(Code::Tab));
    els.extend(t("b"));
    els.push(c(Code::HRt));
    els.extend(t("c"));
    let rows = tabular_cells(&els);
    assert_eq!(rows.iter().map(|r| r.len()).collect::<Vec<_>>(), vec![2, 1]);
    assert_eq!(crate::ui::els_to_prompt(&table_of(rows, 4800, None)), "[Tbl Def:I;2,2\",2\"][Row][Cell]a[Cell]b[Row][Cell]c[Cell][Tbl Off]");
    // a block that reaches into a table is refused
    let mut wp = edit(false, &NINE, 0, 0);
    f(&mut wp, Func::Exit);
    wp.ed().cursor = 0;
    f(&mut wp, Func::Block);
    wp.ed().cursor = 6;
    assert!(!from_block(&mut wp, false));
    assert!(wp.message.as_deref().is_some_and(|m| m.contains("outside a table")));
}

#[test]
fn point_mode_puts_cells_into_the_formula() {
    for boxes in [false, true] {
        let mut wp = edit(boxes, &["1", "2", "", "3", "4", "", "5", "6", ""], 2, 2);
        keys(&mut wp, if boxes { "5" } else { "52" });
        keys(&mut wp, "SUM(");
        // F4: the cursor walks; the prompt (the box) waits
        f(&mut wp, Func::Indent);
        assert!(screen(&wp).contains(if boxes { "Use arrow keys to define block." } else { "Point Mode: move to a cell; Alt-F4 starts a block; Enter takes the cell" }), "{}", screen(&wp));
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Left);
        f(&mut wp, Func::Left);
        assert!(screen(&wp).contains(if boxes { "Table_A.A1 Doc" } else { "Cell A1" }), "{}", screen(&wp));
        f(&mut wp, Func::Block);
        assert!(boxes || screen(&wp).contains("Point Mode: Block on"), "{}", screen(&wp));
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("SUM(A1:B2"), "{}", screen(&wp));
        // a single cell; the cursor is back in the cell of the formula
        keys(&mut wp, ")+");
        f(&mut wp, Func::Indent);
        f(&mut wp, Func::Left);
        f(&mut wp, Func::Enter);
        keys(&mut wp, "+");
        // Cancel in Point Mode: back to the formula, nothing put in
        f(&mut wp, Func::Indent);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Cancel);
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("SUM(A1:B2)+B3+1"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        if boxes {
            // (Enter ends the typing; Enter again is OK)
            f(&mut wp, Func::Enter);
        }
        let e = wp.ed_ref();
        let t = table(&wp);
        assert_eq!(t.locate(e.cursor), Some((2, 2)));
        assert_eq!(crate::math::cell_formula(&e.doc.els, &t, 2, 2).as_deref(), Some("SUM(A1:B2)+B3+1"));
        let (a, b) = t.cell_range(&e.doc.els, 2, 2);
        let text: String = e.doc.els[a..b].iter().filter_map(|x| if let El::Ch(c) = x { Some(*c) } else { None }).collect();
        assert_eq!(text, "17");
        assert!(e.block_anchor.is_none());
    }
    crate::dlg::set(false);
}

// ----------------------------------------------------------------- files

/// A 2×2 table with attributes of a column and a cell, decimal alignment,
/// a fixed width, a fixed single-line row with margins.
fn formatted() -> Document {
    let mut d = Document::new();
    let mut els: Vec<El> = "vor".chars().map(El::Ch).collect();
    els.push(El::Code(Code::HRt));
    let def = els.len();
    els.extend(new_table(2, 2, 4800));
    let t = parse(&els, def).unwrap();
    for (r, c, s) in [(1, 1, "4.25"), (1, 0, "c"), (0, 1, "1.5"), (0, 0, "a")] {
        let at = t.cell_range(&els, r, c).0;
        els.splice(at..at, s.chars().map(El::Ch));
    }
    write(
        &mut els,
        def,
        &[((1, 0), CellX { attrs: Some(bits(&[Attr::Italic, Attr::Large])), dec: None }), ((1, 1), CellX { attrs: None, dec: Some(false) })],
        &[(0, ColX { attrs: Attr::Bold.bit(), ..Default::default() }), (1, ColX { dec: true, pos: DecPos::Digits(3), fixed: true, attrs: 0, just: None })],
        &[(0, RowX { height: Some(720), single: true, mar: Some([240, 120]) }), (1, RowX { single: true, ..Default::default() })],
        &[],
    );
    d.els = els;
    d
}

fn info_of(d: &Document) -> Info {
    let def = d.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
    Info::of(&d.els, &parse(&d.els, def).unwrap())
}

#[test]
fn files_docx_and_rtf() {
    let d = formatted();
    let want = info_of(&d);
    // .docx: everything comes back; Word sees run properties, an exact row height, cells that do not wrap
    let mut parts = crate::docx::Parts::default();
    let xml = crate::docx::document_xml(&d, &mut parts);
    assert!(xml.contains("<w:trHeight w:val=\"864\" w:hRule=\"exact\"/>") && xml.matches("<w:noWrap/>").count() == 4, "{xml}");
    assert!(xml.contains("<w:tcMar><w:top w:w=\"288\" w:type=\"dxa\"/><w:bottom w:w=\"144\" w:type=\"dxa\"/></w:tcMar>"), "{xml}");
    assert!(xml.matches("<w:b/>").count() == 1 && xml.matches("<w:i/>").count() == 1, "the bold of column A in a1, the cell's own in c: {xml}");
    let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!(back.els, d.els);
    // … and without our own part: the height of the row and its single line
    let plain = crate::docx::parse_document_xml(&xml, None);
    let got = info_of(&plain);
    assert_eq!((got.row(0).height, got.row(0).single, got.row(1).single, got.row(1).height), (Some(720), true, true, None));
    assert!(plain.els.contains(&El::Code(Code::AttrOn(Attr::Bold))) && plain.els.contains(&El::Code(Code::AttrOn(Attr::Italic))));
    // RTF: attributes as text attributes, the exact height
    let rtf = crate::export::to_rtf(&d);
    assert!(rtf.contains("\\trrh-864") && rtf.contains("\\b") && rtf.contains("\\i"), "{rtf}");
    let back = crate::rtf::read(rtf.as_bytes()).unwrap();
    assert_eq!(info_of(&back).row(0).height, Some(720));
    assert!(back.els.contains(&El::Code(Code::AttrOn(Attr::Bold))));
    let _ = want;
}

#[test]
fn files_wp5_and_wp6() {
    let d = formatted();
    let want = info_of(&d);
    // 5.1 has attributes of cells and columns, decimal alignment with its digits and
    // the row height; the fixed width and the margins of one row are reported
    let (f, lost) = crate::wp5w::report(&d);
    assert_eq!(lost, ["fixed width of table columns", "margins of single table rows"]);
    let got = info_of(&crate::wp5::read(&f).unwrap());
    assert_eq!((got.col(0).attrs, got.col(1).dec, got.col(1).pos), (Attr::Bold.bit(), true, DecPos::Digits(3)));
    assert_eq!((got.attrs(0, 0), got.attrs(1, 0), got.attrs(0, 1)), (want.attrs(0, 0), want.attrs(1, 0), 0));
    assert_eq!((got.dec(0, 1), got.dec(1, 1), got.dec(0, 0)), (Some(DecPos::Digits(3)), None, None));
    assert_eq!((got.row(0), got.row(1)), (RowX { height: Some(720), single: true, mar: None }, RowX { single: true, ..Default::default() }));
    // 6.x has all of it
    let (f, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    let got = info_of(&crate::fmt_wp6::read(&f).unwrap());
    assert_eq!(got.cols, want.cols);
    assert_eq!(got.rows, want.rows);
    assert_eq!(got.cells, want.cells);
    // a distance instead of digits
    let mut d2 = d.clone();
    let def = d2.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
    write(&mut d2.els, def, &[], &[(1, ColX { dec: true, pos: DecPos::Dist(600), ..Default::default() })], &[], &[]);
    let got = info_of(&crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d2)).unwrap());
    assert_eq!(got.col(1), ColX { dec: true, pos: DecPos::Dist(600), ..Default::default() });
    assert_eq!(crate::wp5w::report(&d2).1, ["decimal align position as a distance (two digits are written)", "margins of single table rows"]);
}

/// A table made in the real 6.2: column A bold, fixed width, decimal
/// aligned with 4 digits; column B decimal aligned 0.5" from the right;
/// row 1 fixed 0.5", one line, margins 0.2" and 0.1"; row 2 one line;
/// cell B2 italic and large.
const REAL_62: &str = "ff575043d0040000010a02010000000002001f00000000000000000000000801010000000c000000db02000009250100000006000000270300000823010000000f0100002d03000000550100000018000000050200000b3002000000280000001d0200000942020000001d000000450200000942050000002a00000062020000094402000000330000008c02000000660100000002000000bf02000000610100000014000000c102000000090100000006000000d502000008020100000010000000e702000008320100000018000000f7020000083401000000140000000f0300000929010000000400000023030000082001000000190000003c0400000822010000007b000000550400000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000003c00141e0c178c0a000001390100706000280500001000000100000004002800000000000000000000000000000000000000011302002400a1000000a1000000000019000400000100001100001000010b0000100000000000006400000000260004000001ffff1e00003000020b0000100010000000006400000b00001000000000000064000004000700070007000700270004000001feff1f000f0000000000000000000000000000000000000000000064007800000000640000140000005400610062006c0065005f0041000000ffff483600000c000000920800002634000008237c007800010201000900000000004c004900420052004100520059002e005300540059000000000000000000000000000000000000000000000001000000010004005802000100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000110000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000003c00141e0c178c0a00000139010070600028050000100000000000ffff7a004e007800780078002c0101002c01010000000058027800555effffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffdd0a10008301050003000200211000dddd0b0b00030000570b00ddf1020800f16161e0110c0000000008070c00e06262f1020900f1d4250d0080010b0000000d00d4f1030900f1f1030800f178f1000800f1b9b9b9d0171500000b00090001b0040000000001201500d0d0171500000b00090001b0040000000001201500d0f1010800f1d0171500000b00090001b0040000000001201500d0d42a680083040900080006000a000c00000000000000006402000000030001000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000006800d4d42c1b00001100019e0764006400001000004500000000001b00d4d42c1b00001100009e0764006400000000002d58020000001b00d4d42c1b00001100009e0764006400000000002000000000001b00d4d42c1b00001100009e0764006400000000002000000000001b00d4d42b0a000300000a00d4d00b23000019000a00017805c8000100011f20800358028082f00082837800832300d088d00a1500000b000900016806b801020001201500d088d00a1500000b000900016806b801020001201500d0d00a1500000b000900016806b801020001201500d0d00b2500001b001400016806b8010200010af00078000a0b0358020b2080010000802500d088d00a1e0000140009000134088403040001208401050004010000841e00d088d00a1c000012001000013408840304000103015500040103201c00d0d00a1500000b0009000134088403040001201500d0d00b1a000010000e0001340884030400010b0100000b201a00d088d00a1500000b000900019009e004060001201500d088d00a1500000b000900019009e004060001201500d0d00a1500000b000900019009e004060001201500d0d00b1500000b000900019009e004060001201500d088d00a1500000b00090001ec0a3c06080001201500d088d00a1500000b00090001ec0a3c06080001201500d0d00a1500000b00090001ec0a3c06080001201500d0d0111900000f000d0001ec0a3c060800010d03000d201900d0";

#[test]
fn a_table_of_the_real_6_2() {
    let bytes: Vec<u8> = (0..REAL_62.len() / 2).map(|k| u8::from_str_radix(&REAL_62[2 * k..2 * k + 2], 16).unwrap()).collect();
    let d = crate::fmt_wp6::read(&bytes).unwrap();
    let i = info_of(&d);
    assert_eq!(i.col(0), ColX { attrs: Attr::Bold.bit(), dec: true, pos: DecPos::Digits(4), fixed: true, just: None });
    assert_eq!(i.col(1), ColX { attrs: 0, dec: true, pos: DecPos::Dist(600), fixed: false, just: None });
    assert_eq!((i.col(2), i.col(3)), (ColX::default(), ColX::default()));
    assert_eq!(i.row(0), RowX { height: Some(600), single: true, mar: Some([240, 120]) });
    assert_eq!((i.row(1), i.row(2), i.row(3)), (RowX { single: true, ..Default::default() }, RowX::default(), RowX::default()));
    assert_eq!(i.cell(1, 1), CellX { attrs: Some(bits(&[Attr::Italic, Attr::Large])), dec: None });
    assert_eq!((i.attrs(0, 0), i.attrs(3, 0), i.attrs(1, 1), i.attrs(0, 1)), (Attr::Bold.bit(), Attr::Bold.bit(), bits(&[Attr::Italic, Attr::Large]), 0));
    // written again and read again: the same
    let again = info_of(&crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap());
    assert_eq!((again.cols, again.rows, again.cells), (i.cols, i.rows, i.cells));
}

// ---------------------------------------------------- lines and fills

#[test]
fn lines_with_colours_and_fill_styles() {
    use crate::linefill::{Fill, FillKind, Pen};
    let red = Pen { style: crate::linefill::DASHED, color: Some((255, 0, 0)) };
    let mut wp = edit(false, &NINE, 1, 1);
    // the menus: every line style and a colour behind the seven of 5.1; a fill style behind On and Off
    keys(&mut wp, "31");
    assert!(screen(&wp).contains("6 Thick; 7 Extra Thick;") && screen(&wp).contains("8 More...: 0"), "{}", screen(&wp));
    keys(&mut wp, "8");
    assert!(screen(&wp).contains("Line Style") && screen(&wp).contains("Color"), "{}", screen(&wp));
    f(&mut wp, Func::Cancel);
    keys(&mut wp, "38");
    assert!(screen(&wp).contains("Shade: 1 On; 2 Off; 3 Fill Style...: 0"), "{}", screen(&wp));
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("Fill Style"), "{}", screen(&wp));
    f(&mut wp, Func::Cancel);
    while wp.has_screens() {
        f(&mut wp, Func::Cancel);
    }
    f(&mut wp, Func::ColumnsTable);
    // the left line of B2: dashed and red — stored where the style is stored
    set_lines(&mut wp, None, Which::Left, Some(LineStyle::Dashed), false, Some(red), None);
    assert_eq!(info(&wp).look(1, 1).pens, [Some(red), None, None, None]);
    assert!(codes(&wp).contains("[Cell Lines:Left Dashed][Cell Look:Left Dashed FF0000]") || codes(&wp).contains("[Cell Look:Left Dashed FF0000][Cell Lines:Left Dashed]"), "{}", codes(&wp));
    // the right line of A2 is the same line: it takes the pen's place
    wp.ed().undo();
    f(&mut wp, Func::Left);
    set_lines(&mut wp, None, Which::Right, Some(LineStyle::Dashed), false, Some(red), None);
    assert_eq!((info(&wp).look(1, 1).pens[0], info(&wp).look(1, 0).pens[1]), (Some(red), None));
    f(&mut wp, Func::Right);
    // a fill: crosshatch, blue on yellow
    let hatch = Fill { kind: FillKind::Pattern(4), pct: 0, fg: Some((0, 0, 255)), bg: Some((255, 255, 0)), angle: 0 };
    set_lines(&mut wp, None, Which::All, None, true, None, Some(hatch));
    assert_eq!(info(&wp).look(1, 1).fill, Some(hatch));
    // the layout and the page know them
    let e = wp.ed();
    e.ensure_layout();
    let g = &e.layout.tables[0];
    assert_eq!((g.pen_v(1, 1), g.pen_v(0, 1), g.pen_v(1, 2), g.fill_of(1, 1), g.fill_of(1, 0)), (Some(red), None, None, Some(hatch), None));
    assert!(g.shaded(1, 1) && g.style_v(1, 1) == LineStyle::Dashed, "the nearest of the seven for the text screen");
    let pages = crate::page::build_pages(&e.doc, &e.layout, &crate::layout::MonoMetrics);
    let x = g.x[1];
    assert!(pages[0].images.iter().any(|p| (p.clip.0 - x).abs() < 40 && p.clip.2 < 60), "the red line is drawn as a coloured piece");
    assert!(pages[0].images.iter().any(|p| p.clip.0 >= x - 10 && p.clip.2 > 600), "the fill of B2");
    // .docx: the colour of the line, the pattern and colours of the fill; and all of it back
    let mut parts = crate::docx::Parts::default();
    let xml = crate::docx::document_xml(&e.doc, &mut parts);
    assert!(xml.contains("<w:left w:val=\"dashed\" w:sz=\"4\" w:space=\"0\" w:color=\"FF0000\"/>"), "{xml}");
    assert!(xml.contains("<w:shd w:val=\"horzCross\" w:color=\"0000FF\" w:fill=\"FFFF00\"/>"), "{xml}");
    let back = crate::docx::read_docx(&crate::docx::write_docx(&e.doc).unwrap()).unwrap();
    assert_eq!(back.els, e.doc.els);
    // 5.1 and 6.x files: the nearest line and the grey shading, and a report
    assert!(crate::wp5w::report(&e.doc).1.iter().any(|m| m.contains("colours")));
    assert!(crate::fmt_wp6w::report(&e.doc).1.iter().any(|m| m.contains("colours")));
    // a line of the seven again, Shade Off: the codes go
    set_lines(&mut wp, None, Which::Left, Some(LineStyle::Single), false, None, None);
    set_lines(&mut wp, None, Which::All, None, false, None, None);
    assert!(!codes(&wp).contains("[Cell Look") && !codes(&wp).contains("[Cell Lines"), "{}", codes(&wp));
}

/// Decimal aligned numbers on paper: the point and the two digits behind
/// it stay inside the cell, and a comma between thousands is not taken
/// for the point (PRINTER.TST: 567,845.56 ran into the next cell).
#[test]
fn decimal_aligned_numbers_stay_in_their_cell_on_paper() {
    let mut wp = edit(false, &["a1", "567,845.56", "c1", "a2", "67,887.47", "c2", "a3", "1,5", "c3"], 0, 1);
    // 2 Format, 2 Column, 7 Decimal Align, 1 On
    keys(&mut wp, "2271");
    f(&mut wp, Func::Exit);
    let e = wp.ed();
    e.ensure_layout();
    let m = crate::layout::MonoMetrics;
    let x = e.layout.tables[0].x.clone();
    let pages = crate::page::build_pages(&e.doc, &e.layout, &m);
    let run_of = |s: &str| pages[0].runs.iter().find(|r| r.text.iter().collect::<String>().contains(s)).unwrap_or_else(|| panic!("{s}")).clone();
    let end = |s: &str| {
        let r = run_of(s);
        r.x + r.adv.iter().sum::<i32>()
    };
    let point = |s: &str, c: char| {
        let r = run_of(s);
        let k = r.text.iter().position(|ch| *ch == c).unwrap();
        r.x + r.adv[..k].iter().sum::<i32>()
    };
    // the points one above the other, the numbers inside column B
    assert_eq!(point("567,845", '.'), point("67,887", '.'));
    for s in ["567,845", "67,887"] {
        assert!(end(s) <= x[2] && run_of(s).x > x[1], "{s}: {} {} {:?}", run_of(s).x, end(s), x);
    }
    // the last digit as far from the right line as the left margin of a
    // cell is from the left line
    assert!(x[2] - end("567,845") <= 2 * crate::layout::COL_WPU, "{} {:?}", end("567,845"), x);
    // a number with only a comma aligns on the comma
    assert_eq!(point("1,5", ','), point("567,845", '.'));
}

/// The focus (forum): in Appearance and Row Format Tab and the arrows
/// reach the items and the buttons, Enter or Space acts on them.
#[test]
fn tab_moves_the_focus_in_the_table_boxes() {
    let bg = |wp: &Wp, s: &str| {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let t = screen(wp);
        let lines: Vec<&str> = t.lines().collect();
        let (y, line) = lines.iter().enumerate().rev().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
        g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
    };
    let mut wp = edit(true, &NINE, 0, 0);
    keys(&mut wp, "1");
    // Cell Format from OK: Tab Cancel, Tab Appearance (6.2: the group),
    // Enter into it: Bold, Space ticks it, Down, Space; Shift-Tab out of
    // the group: Cancel, Enter takes it back
    assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Tab);
    assert_eq!(bg(&wp, "Appearance"), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert_eq!(bg(&wp, "[ ] Bold"), crate::dlg::SEL.bg, "{}", screen(&wp));
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("[X] Bold"), "{}", screen(&wp));
    f(&mut wp, Func::Down);
    keys(&mut wp, " ");
    assert_eq!(info(&wp).attrs(0, 0), bits(&[Attr::Bold, Attr::Underline]));
    f(&mut wp, Func::MarRel);
    assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(!screen(&wp).contains("Cell Format"), "{}", screen(&wp));
    assert_eq!(info(&wp).attrs(0, 0), 0);
    // again, OK keeps them
    keys(&mut wp, "1");
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Enter);
    keys(&mut wp, " ");
    f(&mut wp, Func::MarRel);
    f(&mut wp, Func::MarRel);
    assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).attrs(0, 0), Attr::Bold.bit());
    // Delete: Tab from OK to Cancel, to Columns; Down Rows, Space marks it
    keys(&mut wp, "d");
    f(&mut wp, Func::Tab);
    assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Down);
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("2. (■) Rows"), "{}", screen(&wp));
    f(&mut wp, Func::Esc);
    // Move: the focus starts on Move; Tab: Copy
    keys(&mut wp, "m");
    assert_eq!(bg(&wp, " Move "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Tab);
    assert_eq!(bg(&wp, " Copy "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Esc);
    // Row Format: Shift-Tab from OK: 7 Header Row, Enter ticks it
    // (the cursor is in the second row: the first becomes one too)
    let mut wp = edit(true, &NINE, 1, 0);
    keys(&mut wp, "3");
    f(&mut wp, Func::MarRel);
    assert_eq!(bg(&wp, "Header Row"), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    // Up twice: 5 Single, Space marks it
    f(&mut wp, Func::Up);
    f(&mut wp, Func::Up);
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("5. (•) Single") && screen(&wp).contains("7. [X] Header Row"), "{}", screen(&wp));
    // Tab Tab Tab: OK, Enter
    for _ in 0..3 {
        f(&mut wp, Func::Tab);
    }
    assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(info(&wp).row(1).single);
    assert_eq!(opt_at(&wp.ed_ref().doc.els, 0).header_rows, 2);
    // ticked off again: the rows from this one down are no header rows
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("7. [X] Header Row"), "{}", screen(&wp));
    keys(&mut wp, "7");
    f(&mut wp, Func::Enter);
    assert_eq!(opt_at(&wp.ed_ref().doc.els, 0).header_rows, 1);
    crate::dlg::set(false);
}

// ------------------------------------------------- the boxes of tblbox.rs

/// A click on the first place (from the top) where `s` stands, `dx` into it.
fn click(wp: &mut Wp, s: &str, dx: usize) {
    let t = screen(wp);
    let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
    let x = line[..line.find(s).unwrap()].chars().count() + dx;
    wp.mouse(crate::ui::MouseKind::Down, x, y);
}

fn wp62() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp
}

#[test]
fn create_table_box_of_6_2() {
    // Columns/Tables, 2 Tables, 1 Create: the box, typing the columns
    let mut wp = wp62();
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "21");
    let s = screen(&wp);
    for w in ["═ Create Table ═", "Columns:   3", "Rows:      1", "▲▼", "[X] Edit Table", " OK ", " Cancel "] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    assert!(!s.contains("1. Columns"), "no numbers while typing:\n{s}");
    // what is typed takes the place of the 3; Enter: the rows; Enter: OK, the numbers
    keys(&mut wp, "4");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "2");
    f(&mut wp, Func::Enter);
    let s = screen(&wp);
    assert!(s.contains("1. Columns:   4") && s.contains("2. Rows:      2") && s.contains("3. [X] Edit Table"), "{s}");
    // ▲ of the rows (a click): one more; 3 Edit Table off
    let t = screen(&wp);
    let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains("2. Rows:")).unwrap();
    let x = line.chars().position(|c| c == '▲').unwrap();
    wp.mouse(crate::ui::MouseKind::Down, x, y);
    assert!(screen(&wp).contains("2. Rows:      3"), "{}", screen(&wp));
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("3. [ ] Edit Table"), "{}", screen(&wp));
    // F7 (OK): a 4×3 table, and the document (Table Edit only with Edit Table)
    f(&mut wp, Func::Exit);
    let t = table(&wp);
    assert_eq!((t.cols.len(), t.rows.len(), wp.has_screens()), (4, 3, false));
    // with Edit Table: Table Edit; numbers above the limits are the limits
    let mut wp = wp62();
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "2199");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("1. Columns:   32"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert_eq!(table(&wp).cols.len(), 32);
    assert!(screen(&wp).contains("Table Edit"), "{}", screen(&wp));
    // Up from the columns: the focus on Cancel; Enter: no table
    let mut wp = wp62();
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "21");
    f(&mut wp, Func::Up);
    f(&mut wp, Func::Enter);
    assert!(!wp.has_screens() && !codes(&wp).contains("[Tbl Def"), "{}", codes(&wp));
    // Esc: no table either
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "21");
    f(&mut wp, Func::Esc);
    assert!(!wp.has_screens() && !codes(&wp).contains("[Tbl Def"), "{}", codes(&wp));
    // 5.1 asks as it did
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "21");
    assert!(screen(&wp).contains("Number of Columns: 3"), "{}", screen(&wp));
}

#[test]
fn delete_and_move_boxes_of_6_2() {
    // Delete, 3 Cell Contents: the text goes; How Many is dim and takes no keys
    let mut wp = edit(true, &NINE, 0, 0);
    f(&mut wp, Func::Del);
    keys(&mut wp, "34");
    assert!(screen(&wp).contains("3. (■) Cell Contents"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(!codes(&wp).contains("a1") && table(&wp).rows.len() == 3, "{}", codes(&wp));
    // Columns, How Many 2 (typed), OK by a click
    f(&mut wp, Func::Del);
    keys(&mut wp, "142");
    f(&mut wp, Func::Enter);
    click(&mut wp, " OK ", 1);
    assert_eq!(table(&wp).cols.len(), 1);
    // with Block on: Rows takes the rows of the block
    let mut wp = edit(true, &NINE, 0, 0);
    f(&mut wp, Func::Block);
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Del);
    keys(&mut wp, "2");
    f(&mut wp, Func::Exit);
    assert_eq!(table(&wp).rows.len(), 1);
    assert!(codes(&wp).contains("a3") && !codes(&wp).contains("a2"), "{}", codes(&wp));
    // Move: a click on Row, a click on Copy; Enter in the first row puts it there
    let mut wp = edit(true, &NINE, 2, 0);
    f(&mut wp, Func::Move);
    click(&mut wp, "Row", 0);
    assert!(screen(&wp).contains("2. (■) Row"), "{}", screen(&wp));
    click(&mut wp, " Copy ", 1);
    assert!(!screen(&wp).contains("═ Move ═"));
    let e = wp.ed();
    let t = parse(&e.doc.els, 0).unwrap();
    goto_cell(e, &t, 0, 0);
    wp.after_edit();
    f(&mut wp, Func::Enter);
    assert_eq!(table(&wp).rows.len(), 4);
    assert!(codes(&wp).starts_with("[Tbl Def") && codes(&wp).find("a3").unwrap() < codes(&wp).find("a1").unwrap(), "{}", codes(&wp));
    // Retrieve (E): the row once more
    f(&mut wp, Func::Move);
    keys(&mut wp, "2e");
    assert_eq!(table(&wp).rows.len(), 5);
    // Copy Cell: Right 2 copies the cell and its formula
    let mut wp = edit(true, &["1", "", "", "2", "", "", "", "", ""], 2, 0);
    keys(&mut wp, "5");
    keys(&mut wp, "A1+A2");
    f(&mut wp, Func::Exit);
    f(&mut wp, Func::Exit);
    f(&mut wp, Func::Move);
    keys(&mut wp, "4p34");
    keys(&mut wp, "2");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    let els = &wp.ed_ref().doc.els;
    let t = table(&wp);
    assert_eq!([1, 2].map(|c| crate::math::cell_formula(els, &t, 2, c)), [Some("B1+B2".to_string()), Some("C1+C2".to_string())]);
    // Black & White: the buttons in parentheses
    crate::dlg::set_boxes(crate::mono::BOXES);
    f(&mut wp, Func::Move);
    let s = screen(&wp);
    crate::dlg::set_boxes(crate::dlg::STANDARD);
    assert!(s.contains("( Move )") && s.contains("(Copy)") && s.contains("(Retrieve)") && s.contains("4. (■) Cell"), "{s}");
    crate::dlg::set(false);
}

#[test]
fn lines_box_of_6_2() {
    let side = |wp: &Wp, r: usize, c: usize, k: usize| {
        let t = table(wp);
        t.fmt_of(&wp.ed_ref().doc.els, r, c).map(|x| x.1.lines[k]).unwrap_or_default()
    };
    // with Block on: 7 Inside, Double Line (4 in the list)
    let mut wp = edit(true, &NINE, 0, 0);
    f(&mut wp, Func::Block);
    f(&mut wp, Func::Right);
    keys(&mut wp, "l");
    assert!(screen(&wp).contains("═ Table Lines ═"), "{}", screen(&wp));
    keys(&mut wp, "74");
    let inside = side(&wp, 0, 0, 1).or(side(&wp, 0, 1, 0));
    assert_eq!(inside, Some(LineStyle::Double));
    // 8 Outside, [None] (1 in the list)
    // (the cursor is in B1: its left line is the inside one)
    keys(&mut wp, "81");
    assert!(screen(&wp).contains("3. Left...    Double Line") && screen(&wp).contains("4. Right...   [None]") && screen(&wp).contains("5. Top...     [None]"), "{}", screen(&wp));
    // 4 Right, [Default]: the table's own line again
    keys(&mut wp, "42");
    assert!(screen(&wp).contains("4. Right...   [Default]"), "{}", screen(&wp));
    // Close
    f(&mut wp, Func::Exit);
    assert!(!screen(&wp).contains("Table Lines") && screen(&wp).contains("1 Cell  2 Column"));
    // 1 Default Line, 2 Border/Fill: their boxes
    let out = |wp: &mut Wp| {
        for _ in 0..6 {
            if screen(wp).contains("Table Lines") {
                f(wp, Func::Cancel);
            }
        }
        assert!(screen(wp).contains("1 Cell  2 Column") && !screen(wp).contains("Table Lines"), "{}", screen(wp));
    };
    keys(&mut wp, "61");
    assert!(screen(&wp).contains("Default Line") || screen(&wp).contains("Line Style"), "{}", screen(&wp));
    out(&mut wp);
    keys(&mut wp, "62");
    assert!(screen(&wp).contains("Border"), "{}", screen(&wp));
    out(&mut wp);
    // the mouse: a click on Fill, then on 50% Shaded Fill
    keys(&mut wp, "6");
    click(&mut wp, "F. Fill...", 3);
    // (the box Fill Style and Color: a click on Fill Style, the list)
    click(&mut wp, "Fill Style...", 0);
    click(&mut wp, "50% Shaded Fill", 0);
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("Fill Style...           50% Shaded Fill"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("F. Fill...    50% Shaded Fill"), "{}", screen(&wp));
    // 9 Line Color, 1 Use Current Color
    // (Choose Color: the box Color Selection, Green)
    keys(&mut wp, "92");
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("(■) Choose Color"), "{}", screen(&wp));
    keys(&mut wp, "91");
    assert!(screen(&wp).contains("(■) Use Current Color"), "{}", screen(&wp));
    crate::dlg::set(false);
}

// ------------------------------------------------- round 2.0.7, second wave

/// "a", a 2×2 table, "mid", a 3×1 table, "xyz": the document, with the
/// positions of the two [Tbl Def] codes; `boxes`: the 6.2 interface.
fn near_tables(boxes: bool) -> (Wp, usize, usize) {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    if boxes {
        wp.settings.interface = "62".into();
    }
    let mut els = vec![El::Ch('a'), El::Code(Code::HRt)];
    let d1 = els.len();
    els.extend(new_table(2, 2, 4800));
    els.extend("mid".chars().map(El::Ch));
    els.push(El::Code(Code::HRt));
    let d2 = els.len();
    els.extend(new_table(3, 1, 4800));
    els.extend("xyz".chars().map(El::Ch));
    let e = wp.ed();
    e.doc.els = els;
    e.cursor = 0;
    e.relayout();
    (wp, d1, d2)
}

#[test]
fn tables_edit_finds_the_table_before_else_after_the_cursor() {
    for boxes in [false, true] {
        for (at, want) in [("start", 0), ("mid", 0), ("end", 1)] {
            let (mut wp, d1, d2) = near_tables(boxes);
            let e = wp.ed();
            e.cursor = match at {
                "start" => 0,
                "mid" => d2 - 2,
                _ => e.doc.els.len(),
            };
            f(&mut wp, Func::ColumnsTable);
            keys(&mut wp, "22");
            let s = screen(&wp);
            assert!(s.contains("Table Edit") || s.contains("1 Size; 2 Format"), "{at}: {s}");
            let e = wp.ed_ref();
            let t = table_at(&e.doc.els, e.cursor).unwrap();
            assert_eq!((t.def, t.locate(e.cursor)), ([d1, d2][want], Some((0, 0))), "{at} ({boxes})");
        }
        // no table at all: the message as before
        let mut wp = Wp::new(80, 25);
        if boxes {
            wp.settings.interface = "62".into();
        }
        f(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "22");
        assert_eq!(wp.message.as_deref(), Some("ERROR: Not in a table"));
    }
}

#[test]
fn ctrl_del_and_ctrl_ins_delete_and_insert_rows_in_6_2() {
    use crate::keys::{K62_COPY_PASTE, K62_CUT_PASTE};
    let rows = |wp: &Wp| table(wp).rows.len();
    for in_edit in [false, true] {
        let mut wp = edit(true, &NINE, 1, 1);
        if !in_edit {
            f(&mut wp, Func::Exit);
        }
        // Ctrl-Del: "Delete Row?", No unless Yes is chosen
        f(&mut wp, Func::Other(K62_CUT_PASTE));
        assert!(screen(&wp).contains("Delete Row?"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert_eq!(rows(&wp), 3);
        f(&mut wp, Func::Other(K62_CUT_PASTE));
        keys(&mut wp, "y");
        assert_eq!(rows(&wp), 2);
        assert!(!codes(&wp).contains("a2"), "{}", codes(&wp));
        // Ctrl-Ins: a row before the cursor's, the cursor in it
        f(&mut wp, Func::Other(K62_COPY_PASTE));
        assert_eq!(rows(&wp), 3);
        let e = wp.ed_ref();
        assert_eq!(table(&wp).locate(e.cursor).map(|x| x.0), Some(1));
        assert!(codes(&wp).contains("a1"), "{}", codes(&wp));
        // still in Table Edit (or editing)
        assert_eq!(screen(&wp).contains("Table Edit"), in_edit, "{}", screen(&wp));
    }
}

#[test]
fn a_format_box_is_one_step_for_undo_and_cancel_none() {
    let mut wp = edit(true, &NINE, 0, 0);
    let before = wp.ed_ref().doc.els.clone();
    // Column Format: Bold on, Bold off, OK: nothing to undo of it
    keys(&mut wp, "2");
    keys(&mut wp, "11");
    keys(&mut wp, "11");
    f(&mut wp, Func::Exit);
    assert_eq!(wp.ed_ref().doc.els, before);
    wp.ed().undo();
    assert_eq!(info(&wp).col(0).attrs, 0, "no stray step that makes the column bold");
    // Bold on, off, Italic on, OK: one step
    let mut wp = edit(true, &NINE, 0, 0);
    let before = wp.ed_ref().doc.els.clone();
    keys(&mut wp, "2");
    keys(&mut wp, "11");
    keys(&mut wp, "11");
    keys(&mut wp, "14");
    f(&mut wp, Func::Exit);
    assert_eq!(info(&wp).col(0).attrs, Attr::Italic.bit());
    assert!(wp.ed().undo());
    assert_eq!(wp.ed_ref().doc.els, before);
    // Cancel: the document, Undo, Redo and the mark of a change as they were
    let mut wp = edit(true, &NINE, 0, 0);
    wp.ed().modified = false;
    let before = wp.ed_ref().doc.els.clone();
    keys(&mut wp, "2");
    keys(&mut wp, "11");
    keys(&mut wp, "14");
    f(&mut wp, Func::Cancel);
    assert_eq!(wp.ed_ref().doc.els, before);
    assert!(!wp.ed_ref().modified);
    assert!(!wp.ed().redo());
}

#[test]
fn copy_cell_and_row_format_are_one_step_for_undo() {
    let mut wp = edit(true, &NINE, 0, 0);
    let before = wp.ed_ref().doc.els.clone();
    super::tblbox::copy_cell(&mut wp, true, 2);
    assert!(codes(&wp).matches("a1").count() >= 3, "{}", codes(&wp));
    assert!(wp.ed().undo());
    assert_eq!(wp.ed_ref().doc.els, before);
    // Row Format with Header Row ticked: one step
    let mut wp = edit(true, &NINE, 0, 0);
    let before = wp.ed_ref().doc.els.clone();
    keys(&mut wp, "3");
    let s = screen(&wp);
    assert!(s.contains("Header Row"), "{s}");
    keys(&mut wp, "h");
    f(&mut wp, Func::Exit);
    assert_ne!(wp.ed_ref().doc.els, before, "{}", screen(&wp));
    assert!(wp.ed().undo());
    assert_eq!(wp.ed_ref().doc.els, before);
}

#[test]
fn a_box_cancelled_leaves_the_block_on() {
    let mut wp = edit(true, &NINE, 0, 0);
    f(&mut wp, Func::Block);
    f(&mut wp, Func::Right);
    let anchor = wp.ed_ref().block_anchor;
    assert!(anchor.is_some());
    f(&mut wp, Func::Del);
    assert!(screen(&wp).contains("Delete"), "{}", screen(&wp));
    f(&mut wp, Func::Esc);
    assert_eq!(wp.ed_ref().block_anchor, anchor);
    // the next box has the block again
    let before = wp.ed_ref().doc.els.clone();
    keys(&mut wp, "2");
    f(&mut wp, Func::Esc);
    assert_eq!((wp.ed_ref().block_anchor, &wp.ed_ref().doc.els), (anchor, &before));
    // Column Format with Block on: the width is that of every column of the block
    keys(&mut wp, "2");
    keys(&mut wp, "8");
    keys(&mut wp, "1\"");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Exit);
    assert_eq!(&table(&wp).cols[..2], &[1200, 1200]);
}

#[test]
fn the_column_justification_keeps_the_cells_own_as_5_1() {
    let just = |wp: &Wp, r: usize| {
        let t = table(wp);
        let e = wp.ed_ref();
        let (a, b) = t.cell_range(&e.doc.els, r, 0);
        e.format_state_at(a + table_move::lead(&e.doc.els[a..b])).just
    };
    let mut wp = edit(false, &NINE, 0, 0);
    // Format, Cell, Right; then Format, Column, Center
    keys(&mut wp, "213");
    keys(&mut wp, "222");
    assert_eq!((just(&wp, 0), just(&wp, 1), just(&wp, 2)), (Justify::Right, Justify::Center, Justify::Center));
    assert_eq!(info(&wp).col(0).just, Some(Justify::Center));
    // the cell set like the column follows it from then on
    keys(&mut wp, "212");
    keys(&mut wp, "224");
    assert_eq!((just(&wp, 0), just(&wp, 1)), (Justify::Full, Justify::Full));
    // the column's justification goes through the stream and 5.1 files
    let x = TblX::Col(ColX { just: Some(Justify::Right), ..Default::default() });
    let s = to_stream(&x);
    let parts: Vec<&str> = s.split('|').skip(1).collect();
    assert_eq!(from_stream(&parts), Some(x));
    let bytes = crate::wp5w::write(&wp.ed_ref().doc);
    let doc = crate::wp5::read(&bytes).unwrap();
    let t = doc.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).and_then(|d| parse(&doc.els, d)).unwrap();
    assert_eq!(Info::of(&doc.els, &t).col(0).just, Some(Justify::Full));
}

#[test]
fn the_formula_box_marks_the_formula_and_f7_ends_the_typing() {
    let mut wp = edit(true, &NINE, 0, 0);
    keys(&mut wp, "5");
    keys(&mut wp, "1+2");
    // F7 while typing: the typing ends (the numbers show), F7 again: OK
    f(&mut wp, Func::Exit);
    assert!(screen(&wp).contains("1. Formula:"), "{}", screen(&wp));
    f(&mut wp, Func::Exit);
    assert!(!screen(&wp).contains("Table Formula"), "{}", screen(&wp));
    // again: the formula marked, the cursor before it; Point Mode puts the
    // cell before it, the mark gone
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("1+2"), "{}", screen(&wp));
    f(&mut wp, Func::Indent);
    let s = screen(&wp);
    assert!(s.contains("Use arrow keys to define block.") && s.contains("Press Enter to exit.") && s.contains("Start Block F4"), "{s}");
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("A21+2"), "{}", screen(&wp));
}

#[test]
fn enter_in_a_group_sets_its_entry_and_the_focus_goes_back() {
    // (real 6.2: Cell Format, 2 Size, Enter ticks Superscript; Enter again is OK)
    let mut wp = edit(true, &NINE, 0, 0);
    keys(&mut wp, "1");
    keys(&mut wp, "2");
    f(&mut wp, Func::Enter);
    assert_eq!(info(&wp).attrs(0, 0), Attr::Superscript.bit());
    assert!(screen(&wp).contains("Cell Format"), "{}", screen(&wp));
    f(&mut wp, Func::Enter);
    assert!(!screen(&wp).contains("Cell Format"), "{}", screen(&wp));
}

/// The justification cell (r, c) of the first table has.
fn just_at(wp: &Wp, r: usize, c: usize) -> Justify {
    let e = wp.ed_ref();
    let (a, b) = table(wp).cell_range(&e.doc.els, r, c);
    e.format_state_at(a + table_move::lead(&e.doc.els[a..b])).just
}

#[test]
fn column_justification_leaves_the_cells_set_by_hand() {
    // (real 5.1: a cell set to Right, then the column to Center: only the
    // other cells change.)  A1 Center and A2 Left (or Full) by hand, A3 as
    // the table: the column to Right changes A3 alone, though no
    // justification is the most common one (before: the first one won)
    for boxes in [false, true] {
        let mut wp = edit(boxes, &NINE, 0, 0);
        let table_just = wp.ed_ref().format_state_at(0).just;
        // (A2: Left, or Full where the table is Left)
        let (other, other_just) = if table_just == Justify::Left { ('4', Justify::Full) } else { ('1', Justify::Left) };
        if boxes {
            // Cell Format, 4 Justification, 2 Center; again in A2, 1 Left;
            // Column Format, 4 Justification, 3 Right
            keys(&mut wp, "142");
            f(&mut wp, Func::Exit);
            f(&mut wp, Func::Down);
            keys(&mut wp, &format!("14{other}"));
            f(&mut wp, Func::Exit);
            keys(&mut wp, "243");
            f(&mut wp, Func::Exit);
        } else {
            // 2 Format, 1 Cell, 2 Center; A2: 1 Left; 2 Format, 2 Column,
            // 3 Right
            keys(&mut wp, "212");
            f(&mut wp, Func::Down);
            keys(&mut wp, &format!("21{other}"));
            keys(&mut wp, "223");
        }
        assert_eq!([just_at(&wp, 0, 0), just_at(&wp, 1, 0), just_at(&wp, 2, 0)], [Justify::Center, other_just, Justify::Right], "{boxes} {}", codes(&wp));
        // (the other columns are as they were)
        assert_eq!(just_at(&wp, 0, 1), table_just, "{boxes} {}", codes(&wp));
    }
    crate::dlg::set(false);
}

#[test]
fn copy_in_the_move_box_of_6_2_ends_the_block() {
    // Table Edit, Block, Left, Ctrl-F4, Copy; Right, Right, Enter: the copy
    // arrives and Block is off (before: on again with the old anchor)
    let mut wp = edit(true, &["a", "b", "c"], 0, 1);
    f(&mut wp, Func::Block);
    f(&mut wp, Func::Left);
    assert!(screen(&wp).contains("Block on"), "{}", screen(&wp));
    f(&mut wp, Func::Move);
    assert!(screen(&wp).contains("Copy"), "{}", screen(&wp));
    keys(&mut wp, "p");
    f(&mut wp, Func::Right);
    f(&mut wp, Func::Right);
    f(&mut wp, Func::Enter);
    assert!(wp.ed_ref().block_anchor.is_none() && !screen(&wp).contains("Block on"), "{}", screen(&wp));
    assert!(codes(&wp).matches('b').count() >= 2, "the copy arrived: {}", codes(&wp));
    // a box that is cancelled still leaves the block on
    f(&mut wp, Func::Block);
    f(&mut wp, Func::Left);
    keys(&mut wp, "1");
    f(&mut wp, Func::Cancel);
    assert!(wp.ed_ref().block_anchor.is_some() && screen(&wp).contains("Block on"), "{}", screen(&wp));
    crate::dlg::set(false);
}

#[test]
fn tables_edit_passes_over_a_damaged_table_definition() {
    // a [Tbl Def] with no cells before the cursor, a table after it: Tables,
    // Edit opens Table Edit on that table (before: "Not in a table")
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    let mut els = vec![El::Code(Code::TblDef { cols: vec![2400, 2400] }), El::Code(Code::TblOff), El::Code(Code::HRt), El::Ch('x'), El::Code(Code::HRt)];
    els.extend(new_table(2, 2, 4800));
    let def = els.len() - 8;
    let e = wp.ed();
    e.doc.els = els;
    e.cursor = 3;
    e.relayout();
    f(&mut wp, Func::ColumnsTable);
    keys(&mut wp, "22");
    assert_ne!(wp.message.as_deref(), Some("ERROR: Not in a table"), "{:?} {}", wp.message, codes(&wp));
    let e = wp.ed_ref();
    assert_eq!(table_at(&e.doc.els, e.cursor).map(|t| t.def), Some(def), "{}", screen(&wp));
    assert!(screen(&wp).contains("1 Size; 2 Format"), "{}", screen(&wp));
}
