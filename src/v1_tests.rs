//! Round 2.0.10 (V1): the border boxes of the 6.2 interface (Graphics,
//! Borders: Paragraph, Page, Column, Styles; Customize and the boxes it
//! opens) as measured on the real 6.2, and the box options of a kind of
//! graphics box as a 6.2 box; what they set reaching the codes and the
//! page.  Where the screens of the real program are at hand
//! (test-out/r210/t1/screens, not part of the tree) the boxes are
//! compared with them cell by cell.

use crate::doc::*;
use crate::fmt::{ColSides, Fmt};
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn lines(wp: &Wp) -> Vec<String> {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).iter().map(|l| l.trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn fresh(text: &str) -> Wp {
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    for c in text.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn done(wp: &mut Wp) {
    wp.close_menus();
    crate::dlg::set(false);
}

/// Cells `c0..c1` of lines `r0..r1`.
fn part(l: &[String], r0: usize, r1: usize, c0: usize, c1: usize) -> Vec<String> {
    l[r0..r1].iter().map(|s| s.chars().skip(c0).take(c1 - c0).collect::<String>().trim_end().to_string()).collect()
}

/// The same part of a screen of the real 6.2 (`<run>/Dnnn.txt`), when
/// those screens are at hand.
fn real(run: &str, n: usize, r0: usize, r1: usize, c0: usize, c1: usize) -> Option<Vec<String>> {
    let p = format!("{}/test-out/r210/t1/screens/{run}/D{n:03}.txt", env!("CARGO_MANIFEST_DIR"));
    let s = std::fs::read_to_string(p).ok()?;
    let l: Vec<String> = s.lines().map(|l| format!("{l:<80}")).collect();
    (l.len() >= r1).then(|| part(&l, r0, r1, c0, c1))
}

fn row(l: &[String], s: &str) -> usize {
    l.iter().position(|x| x.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", l.join("\n")))
}

fn col(l: &[String], r: usize, s: &str) -> Option<usize> {
    l[r].find(s).map(|b| l[r][..b].chars().count())
}

fn codes(wp: &Wp) -> String {
    wp.ed_ref().doc.els.iter().filter_map(|e| e.code().map(crate::reveal::code_text)).collect::<Vec<_>>().join("")
}

fn is_dim(wp: &Wp, r: usize, c: usize) -> bool {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells[r * wp.cols + c].fg == crate::dlg::dim().fg
}

fn para_borders(wp: &Wp) -> Vec<Option<crate::fmt::Border>> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::ParaBorder(b))) = e { Some(*b) } else { None }).collect()
}

/// Opens a border box: Alt-F9, Borders, `k` (1 Paragraph, 2 Page,
/// 3 Column, 4 Styles), on "Para one", then `more` keys.
fn open(k: char, more: &str) -> Wp {
    let mut wp = fresh("Para one\nPara two");
    f(&mut wp, F::Up);
    f(&mut wp, F::Graphics);
    keys(&mut wp, &format!("o{k}{more}"));
    wp
}

/// The boxes of ours and of the real 6.2 (when its screens are at hand)
/// the same, cell for cell: the three border boxes, the three Customize
/// boxes, Border Line Styles, Border Line Color, Border Spacing, Shadow,
/// Border Corners, Fill Style and Color, the lists Border Styles (to
/// choose, and of Graphics, Borders, Styles) and Line Styles.
#[test]
fn v1_compare_all() {
    // (keys, run, screen, lines, columns)
    let cases: [(char, &str, &str, usize, (usize, usize), (usize, usize)); 15] = [
        ('1', "", "v1pa", 0, (7, 17), (12, 66)),
        ('1', "3", "v1pa", 5, (2, 23), (5, 73)),
        ('2', "", "v1pg", 0, (7, 17), (12, 66)),
        ('2', "3", "v1pg", 3, (2, 22), (5, 73)),
        ('3', "", "v1co", 0, (7, 17), (12, 66)),
        ('3', "3", "v1co", 1, (2, 23), (5, 73)),
        ('1', "32", "v1cu", 1, (4, 20), (12, 66)),
        ('1', "33", "v1cu", 2, (7, 17), (12, 66)),
        ('1', "34", "v1cu", 3, (1, 23), (21, 57)),
        ('1', "1", "v1pa", 1, (4, 21), (1, 79)),
        ('4', "", "v1st", 0, (4, 21), (1, 79)),
        ('1', "323", "v1c2", 2, (4, 21), (1, 79)),
        ('2', "35", "v1c5", 0, (5, 20), (20, 58)),
        ('2', "36", "v1c4", 0, (8, 17), (20, 58)),
        ('2', "37", "v1c6", 0, (6, 18), (13, 72)),
    ];
    let mut bad = vec![];
    for (k, more, run, n, (r0, r1), (c0, c1)) in cases {
        let mut wp = open(k, more);
        let l = lines(&wp);
        if let Some(mut r) = real(run, n, r0, r1, c0, c1) {
            let mut o = part(&l, r0, r1, c0, c1);
            // (the lists: their scroll bar left aside, as the real lists
            // hold styles this program does not have)
            if c0 == 1 {
                let blank = |v: &mut Vec<String>| v.iter_mut().for_each(|s| *s = s.chars().enumerate().map(|(k, c)| if k == 54 { ' ' } else { c }).collect());
                blank(&mut o);
                blank(&mut r);
            }
            if o != r {
                bad.push(format!("{run}/{n} ({k}{more}):\nours:\n{}\nreal:\n{}", o.join("\n"), r.join("\n")));
            }
        }
        done(&mut wp);
    }
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}

fn page_borders(wp: &Wp) -> Vec<Option<crate::fmt::Border>> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::PageBorder(b))) = e { Some(*b) } else { None }).collect()
}

fn col_borders(wp: &Wp) -> Vec<Option<crate::fmt::ColBorder>> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::ColBorder(b))) = e { Some(*b) } else { None }).collect()
}

/// OK puts the border in at the start of the paragraph; in it the box is
/// Edit Paragraph Border; Off takes it away; Cancel leaves all as it was.
#[test]
fn v1_paragraph_border_in_and_out() {
    let mut wp = open('1', "");
    assert!(screen(&wp).contains("═ Create Paragraph Border ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(!screen(&wp).contains("Paragraph Border"), "{}", screen(&wp));
    let b = para_borders(&wp);
    assert_eq!(b.len(), 1, "{}", codes(&wp));
    assert_eq!(b[0].map(|b| b.line), Some(LineStyle::Single));
    assert!(matches!(wp.ed_ref().doc.els[0], El::Code(Code::Fmt(Fmt::ParaBorder(Some(_))))));
    f(&mut wp, F::Graphics);
    keys(&mut wp, "o1");
    assert!(screen(&wp).contains("═ Edit Paragraph Border ═"), "{}", screen(&wp));
    // O: Off
    keys(&mut wp, "o");
    assert!(para_borders(&wp).iter().all(|b| b.is_none()), "{}", codes(&wp));
    done(&mut wp);
    // Esc: nothing
    let mut wp = open('1', "");
    f(&mut wp, F::Esc);
    assert!(codes(&wp).is_empty() || !codes(&wp).contains("Border"), "{}", codes(&wp));
    // Border Style...: the list; Double Border chosen, OK
    let mut wp = open('1', "1");
    assert!(screen(&wp).contains("═ Border Styles ═"), "{}", screen(&wp));
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("1. Border Style...  Double Border"), "{}", screen(&wp));
    // 2 Fill Style...: 20% Shaded Fill
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("═ Fill Styles ═"), "{}", screen(&wp));
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("2. Fill Style...    20% Shaded Fill"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    let d = para_borders(&wp)[0].unwrap().deco();
    assert_eq!((d.sides[0].style, d.fill.pct), (crate::linefill::DOUBLE, 20));
    done(&mut wp);
}

/// Customize (of a page border): Shadow, Corners and Spacing reach the
/// code; F7 in each box goes back to the box below; Esc takes back what
/// was changed in the box.
#[test]
fn v1_customize_reaches_the_code() {
    let mut wp = open('2', "3");
    // 5 Shadow: 1 opens Shadow Type, 5 Lower Right (0.125" wide)
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("═ Shadow ═"));
    assert!(is_dim(&wp, 14, 22), "Shadow Color dim without a shadow");
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("5. ( ) Lower Right"), "{}", screen(&wp));
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("3. Shadow Width:  0.125\""), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("5. Shadow...    Lower Right"), "{}", screen(&wp));
    // 6 Corners: Rounded
    keys(&mut wp, "62");
    assert!(screen(&wp).contains("3. Corner Radius:  0.325\""), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("6. Corners...   Rounded"));
    // 4 Spacing: Automatic off, Outside Set All 0.2", then Inside one by one
    keys(&mut wp, "4");
    assert!(is_dim(&wp, 5, 24), "Set All dim with Automatic Spacing");
    keys(&mut wp, "12");
    keys(&mut wp, "0.2");
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("Left:                0.2\""), "{}", screen(&wp));
    // (5: Left typed at once, Enter goes on to Right)
    keys(&mut wp, "5");
    keys(&mut wp, "0.1");
    f(&mut wp, F::Enter);
    keys(&mut wp, "0.05");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Customize Page Border ═"), "{}", screen(&wp));
    let l = lines(&wp);
    let r = row(&l, "│ Left ");
    assert_eq!((col(&l, r, "0.2\""), col(&l, r, "0.1\"")), (Some(46), Some(57)), "{}", screen(&wp));
    // Esc in a box: what was changed there goes back
    keys(&mut wp, "5");
    keys(&mut wp, "1");
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("(■) None"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    assert!(screen(&wp).contains("5. Shadow...    Lower Right"), "{}", screen(&wp));
    // Close: back to Create Page Border; OK puts it in
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Create Page Border ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    let d = page_borders(&wp)[0].unwrap().deco();
    assert_eq!((d.shadow.dir, d.shadow.width, d.radius), (1, 150, 390));
    assert_eq!((d.outside, d.inside), ([240; 4], [120, 60, 0, 0]));
    // (the page has it)
    let e = wp.ed();
    e.ensure_layout();
    let pages = crate::page::build_pages(&e.doc, &e.layout, &crate::layout::MonoMetrics);
    assert!(!pages[0].rules.is_empty() || !pages[0].images.is_empty());
    done(&mut wp);
}

/// Lines and Color of Customize: a line of each side, one colour for all;
/// the separator of a paragraph border is dim (not in this program).
#[test]
fn v1_lines_and_color() {
    let mut wp = open('1', "32");
    assert!(screen(&wp).contains("═ Border Line Styles ═"));
    let l = lines(&wp);
    let r = row(&l, "6. Separator Line...");
    assert!(is_dim(&wp, r, 17));
    // 2 Left Line: Line Styles, Down to Double, Enter
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("═ Line Styles ═"));
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("2. Left Line...      Double Line"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("│ Left       Double Line"), "{}", screen(&wp));
    // 3 Color: 2 Choose One Color, Red
    keys(&mut wp, "32");
    assert!(screen(&wp).contains("Color Selection"), "{}", screen(&wp));
    f(&mut wp, F::Down);
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("Color:  Red"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("3. Color...     Red"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    let d = para_borders(&wp)[0].unwrap().deco();
    assert_eq!(d.sides.map(|p| p.style), [crate::linefill::DOUBLE, 1, 1, 1]);
    assert!(d.sides.iter().all(|p| p.color == Some((255, 0, 0))));
    done(&mut wp);
}

/// Column borders: between the columns at first; the lines around them
/// too (Select All), the separator taken away.
#[test]
fn v1_column_border() {
    let mut wp = open('3', "");
    assert!(screen(&wp).contains("1. Border Style...  Column Border (Between Only)"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(col_borders(&wp)[0].map(|c| c.sides), Some(ColSides::Between));
    f(&mut wp, F::Graphics);
    keys(&mut wp, "o3");
    assert!(screen(&wp).contains("═ Edit Column Border ═"), "{}", screen(&wp));
    keys(&mut wp, "321");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Column Border (All)"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(col_borders(&wp).last().copied().flatten().map(|c| c.sides), Some(ColSides::All), "{}", codes(&wp));
    // the separator to [None]: the lines around the columns only
    f(&mut wp, F::Graphics);
    keys(&mut wp, "o3326");
    f(&mut wp, F::Home);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    assert_eq!(col_borders(&wp).last().copied().flatten().map(|c| c.sides), Some(ColSides::Outside), "{}", codes(&wp));
    done(&mut wp);
}

/// Graphics, Borders, Styles: Create Border Style (the name first),
/// Edit, Delete of the document's own; Edit of one of the library keeps
/// it as the document's own.
#[test]
fn v1_border_styles_of_the_document() {
    let mut wp = open('4', "");
    let l = lines(&wp);
    let r = row(&l, "4. Delete");
    assert!(is_dim(&wp, r, 61), "Delete of a style of the library");
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("═ New Border Style Name ═"), "{}", screen(&wp));
    keys(&mut wp, "Mine");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Create Border Style ═") && screen(&wp).contains("1. Border Style Name:   Mine"), "{}", screen(&wp));
    let l = lines(&wp);
    if let Some(r) = real("v1s2", 0, 2, 23, 5, 73) {
        // (the real one: the focus on the field; ours on OK)
        assert_eq!(part(&l, 2, 23, 5, 73)[3..], r[3..]);
    }
    keys(&mut wp, "21");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    assert_eq!(wp.ed_ref().doc.deco_defs[0].0, "Mine");
    assert_eq!(wp.ed_ref().doc.deco_defs[0].1.sides[0].style, crate::linefill::DOUBLE);
    f(&mut wp, F::End);
    assert!(screen(&wp).contains("│  Mine"), "{}", screen(&wp));
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("═ Edit Border Style ═"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    // (Delete asks first, as 6.2 does: review 3B, 4)
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("Delete: Mine?"), "{}", screen(&wp));
    keys(&mut wp, "y");
    assert!(wp.ed_ref().doc.deco_defs.is_empty());
    // Edit of Double Border (the library's): the document's own now
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("Border Style Name:   Double Border"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    done(&mut wp);
}

/// The box options of a kind of box as a 6.2 box: the gray shading and
/// the left border line reach the code; the 5.1 interface keeps its
/// Options screen.
#[test]
fn v1_box_options() {
    let mut wp = fresh("Hello");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "bb51");
    assert!(screen(&wp).contains("═ Figure Box Options ═"), "{}", screen(&wp));
    keys(&mut wp, "9");
    keys(&mut wp, "30");
    f(&mut wp, F::Enter);
    keys(&mut wp, "11");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("[Double"), "{}", screen(&wp));
    // (2: Outside Border Space, Left typed at once)
    keys(&mut wp, "2");
    keys(&mut wp, "0.5");
    f(&mut wp, F::Exit);
    let o = wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::BoxOpt(o)) = e { Some((**o).clone()) } else { None }).expect("no box options");
    assert_eq!((o.kind, o.gray, o.border[0], o.outside[0]), (crate::gfx::BoxKind::Figure, 30, 2, 600));
    done(&mut wp);
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(false);
    f(&mut wp, F::Graphics);
    keys(&mut wp, "14");
    assert!(screen(&wp).contains("Options: Figure"), "{}", screen(&wp));
    wp.close_menus();
}

/// The 5.1 interface keeps its Borders screens; the Format boxes and Text
/// Columns of 6.2 open the 6.2 boxes, and F7 there goes back to them.
#[test]
fn v1_other_ways_in() {
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(false);
    f(&mut wp, F::Graphics);
    keys(&mut wp, "71");
    let s = screen(&wp);
    assert!(s.contains("Paragraph Border") && !s.contains("═"), "{s}");
    wp.close_menus();
    let mut wp = fresh("Para one");
    f(&mut wp, F::Format);
    keys(&mut wp, "15");
    assert!(screen(&wp).contains("═ Create Paragraph Border ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Line Format"), "{}", screen(&wp));
    assert_eq!(para_borders(&wp).len(), 1);
    done(&mut wp);
}

/// The new boxes: no two items answer to one key; on small screens they
/// are drawn without a panic and their keys still work.
#[test]
fn v1_new_boxes_keys_and_small_screens() {
    let paths: [&str; 16] = ["o1", "o13", "o132", "o1322", "o133", "o134", "o135", "o236", "o137", "o11", "o4", "o42", "o3", "o332", "o2", "bb51"];
    for path in paths {
        for (cols, rows) in [(80, 25), (60, 18), (30, 8), (20, 6), (12, 4), (1, 1)] {
            let mut wp = fresh("Para one\nPara two");
            f(&mut wp, F::Graphics);
            keys(&mut wp, path);
            if cols == 80 {
                crate::dlg::take_answers();
                let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
                wp.draw(&mut g);
                let boxes = crate::dlg::take_answers();
                assert!(!boxes.is_empty(), "{path}");
                for (title, items, _) in &boxes {
                    assert!(crate::dlg::clashes(title, items).is_empty(), "{:?}", crate::dlg::clashes(title, items));
                }
            }
            wp.resize(cols, rows);
            for k in [Input::Char('4'), Input::Func(F::Tab), Input::Func(F::Down), Input::Char('x'), Input::Func(F::Enter), Input::Func(F::Home), Input::Func(F::PgDn), Input::Func(F::Esc), Input::Func(F::Exit)] {
                let mut g = crate::grid::Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
                wp.input(k);
            }
            done(&mut wp);
        }
    }
}

/// Tab goes OK, Cancel, then the items, as in 6.2; the mouse clicks an
/// item and a style of a list (a double click chooses it).
#[test]
fn v1_tab_and_mouse() {
    let mut wp = open('1', "");
    let cur = |wp: &Wp| {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        g.cursor
    };
    // (as the real 6.2: OK, Cancel, 1, 2)
    assert_eq!(cur(&wp), Some((46, 15)));
    f(&mut wp, F::Tab);
    assert_eq!(cur(&wp), Some((56, 15)));
    f(&mut wp, F::Tab);
    assert_eq!(cur(&wp), Some((17, 9)));
    f(&mut wp, F::Tab);
    assert_eq!(cur(&wp), Some((17, 11)));
    // a click on 1 Border Style: the list; a double click on Double Border
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let hit = wp.hits.borrow().iter().rev().find(|h| h.row == 9 && h.c0 <= 20 && 20 < h.c1).map(|h| h.action.clone());
    let Some(crate::ui::HitAction::Select(n)) = hit else { panic!("no item") };
    let top = wp.screens.len() - 1;
    let mut s = wp.screens.remove(top);
    let o = s.mouse_select(&mut wp, n, false);
    wp.screens.push(s);
    if let crate::ui::Outcome::Push(x) = o {
        wp.push(x);
    }
    assert!(screen(&wp).contains("═ Border Styles ═"), "{}", screen(&wp));
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let l = lines(&wp);
    let r = row(&l, "Double Border");
    let hit = wp.hits.borrow().iter().rev().find(|h| h.row == r && h.c0 <= 10 && 10 < h.c1).map(|h| h.action.clone());
    let Some(crate::ui::HitAction::Select(n)) = hit else { panic!("no entry") };
    let top = wp.screens.len() - 1;
    let mut s = wp.screens.remove(top);
    let o = s.mouse_select(&mut wp, n, true);
    if !matches!(o, crate::ui::Outcome::Close) {
        wp.screens.push(s);
    }
    assert!(screen(&wp).contains("1. Border Style...  Double Border"), "{}", screen(&wp));
    done(&mut wp);
}

