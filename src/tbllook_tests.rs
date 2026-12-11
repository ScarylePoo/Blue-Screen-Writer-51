//! Tests of tbllook.rs: default line, border and fill of a whole table.

use crate::doc::*;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::layout::{MonoMetrics, layout};
use crate::linefill::*;
use crate::tables::tblx::{self, Info, LookX, TableX, TblX};
use crate::ui::Wp;

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, func: Func) {
    wp.input(Input::Func(func));
}

/// A table of `rows` × 2 cells, 2" wide each.
fn table_doc(rows: usize) -> Document {
    let mut d = Document::from_text("");
    d.init.page_width = 10200;
    d.init.page_height = 13200;
    d.els.push(El::Code(Code::TblDef { cols: vec![2400, 2400] }));
    for r in 0..rows {
        d.els.push(El::Code(Code::Row));
        for c in 0..2 {
            d.els.push(El::Code(Code::Cell));
            d.els.extend(format!("{r}{c}").chars().map(El::Ch));
        }
    }
    d.els.push(El::Code(Code::TblOff));
    d
}

fn red_dashes() -> Pen {
    Pen::rgb(DASHED, 255, 0, 0)
}

fn blue_frame() -> &'static Deco {
    intern(Deco { sides: [Pen::rgb(THICK, 0, 0, 255); 4], ..Deco::plain(NONE, 0) })
}

fn wide() -> TableX {
    TableX { line: Some(red_dashes()), border: Some(blue_frame()), fill: Some(Fill::gray(10)) }
}

fn info(d: &Document) -> Info {
    Info::of(&d.els, &crate::tables::parse(&d.els, 0).unwrap())
}

/// A 3×3 table with Table Edit open, the cursor in its first cell.
fn edit(boxes: bool) -> Wp {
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
    if boxes {
        // (the box Create Table: OK)
        f(&mut wp, Func::Enter);
    }
    wp
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

#[test]
fn tbllook_code_stream_and_reveal() {
    let mut d = table_doc(2);
    tblx::write_table(&mut d.els, 0, wide());
    assert_eq!(info(&d).table, wide());
    // the code stands at the start of the first cell
    let code = d.els[3].code().unwrap().clone();
    assert_eq!(code, Code::TblX(TblX::Table(wide())));
    assert_eq!(crate::reveal::code_text(&code), "[Tbl Look:Line Dashed FF0000;Border Thick,0%,0%,100%;Fill 10%]");
    let r = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!(r.els, d.els);
    // nothing set: the code goes
    tblx::write_table(&mut d.els, 0, TableX::default());
    assert_eq!(d.els, table_doc(2).els);
    assert!(info(&d).plain);
    // the code stays with the table when its first row or column goes
    tblx::write_table(&mut d.els, 0, wide());
    tblx::keep(&mut d.els, 0, 0..1, 0..0);
    let t = crate::tables::parse(&d.els, 0).unwrap();
    let (a, b) = t.cell_range(&d.els, 1, 0);
    assert!(d.els[a..b].contains(&El::Code(Code::TblX(TblX::Table(wide())))));
    assert_eq!(info(&d).table, wide());
}

#[test]
fn tbllook_lines_and_fill_of_the_layout() {
    let mut d = table_doc(3);
    tblx::write_table(&mut d.els, 0, wide());
    let l = layout(&d, &MonoMetrics);
    let g = &l.tables[0];
    // inside: the default line; outside: the border; behind: the fill
    assert_eq!((g.pen_v(0, 1), g.pen_v(2, 1)), (Some(red_dashes()), Some(red_dashes())));
    assert_eq!((g.pen_v(0, 0), g.pen_v(1, 2)), (Some(blue_frame().sides[0]), Some(blue_frame().sides[1])));
    assert_eq!((g.pen_above(0, 0), g.pen_above(1, 1), g.pen_above(3, 0)), (Some(blue_frame().sides[2]), Some(red_dashes()), Some(blue_frame().sides[3])));
    assert_eq!((g.style_v(0, 0), g.style_v(0, 1), g.line_above(0, 0), g.line_above(1, 0), g.line_above(3, 1)), (LineStyle::Thick, LineStyle::Dashed, LineStyle::Thick, LineStyle::Dashed, LineStyle::Thick));
    assert!((0..3).all(|r| (0..2).all(|c| g.fill_of(r, c) == Some(Fill::gray(10)))));
    // on the page: blue and red lines, the fill behind every cell
    let p = &crate::page::build_pages(&d, &l, &MonoMetrics)[0];
    assert!(p.images.iter().any(|i| i.color == 0xFF0000FF) && p.images.iter().any(|i| i.color == 0xFFFF0000));
    assert!(p.images.iter().filter(|i| i.color == 25 << 24).count() >= 3);
    // a cell with a line, a pen or a fill of its own keeps it
    let own = LookX { pens: [None, None, None, Some(Pen::rgb(SINGLE, 0, 128, 0))], fill: Some(Fill::gray(50)) };
    tblx::write(&mut d.els, 0, &[], &[], &[], &[((0, 0), own)]);
    let t = crate::tables::parse(&d.els, 0).unwrap();
    let (a, _) = t.cell_range(&d.els, 1, 1);
    d.els.insert(a, El::Code(Code::CellFmt(CellFmt { lines: [Some(LineStyle::Double), None, None, None], shade: false })));
    let l = layout(&d, &MonoMetrics);
    let g = &l.tables[0];
    assert_eq!((g.pen_above(1, 0), g.fill_of(0, 0), g.fill_of(0, 1)), (Some(Pen::rgb(SINGLE, 0, 128, 0)), Some(Fill::gray(50)), Some(Fill::gray(10))));
    assert_eq!((g.pen_v(1, 1), g.style_v(1, 1), g.pen_v(0, 1)), (None, LineStyle::Double, Some(red_dashes())));
    // a line that is just the nearest of the seven to the default line takes its colour
    let (a, _) = crate::tables::parse(&d.els, 0).unwrap().cell_range(&d.els, 2, 1);
    d.els.insert(a, El::Code(Code::CellFmt(CellFmt { lines: [Some(LineStyle::Dashed), None, None, None], shade: false })));
    assert_eq!(layout(&d, &MonoMetrics).tables[0].pen_v(2, 1), Some(red_dashes()));
    // no border lines at all
    let mut d = table_doc(2);
    tblx::write_table(&mut d.els, 0, TableX { border: Some(intern(Deco::plain(NONE, 0))), ..Default::default() });
    let l = layout(&d, &MonoMetrics);
    let g = &l.tables[0];
    assert_eq!((g.style_v(0, 0), g.style_v(0, 2), g.line_above(0, 0), g.line_above(2, 0), g.style_v(0, 1)), (LineStyle::None, LineStyle::None, LineStyle::None, LineStyle::None, LineStyle::Single));
}

#[test]
fn tbllook_table_lines_box_of_6_2() {
    let mut wp = edit(true);
    // 6 Lines/Fill: the box has 1 Default Line and 2 Border/Fill for the entire table
    keys(&mut wp, "6");
    let s = screen(&wp);
    assert!(s.contains("1. Default Line...") && s.contains("2. Border/Fill...") && s.contains("3. Left..."), "{s}");
    // 1 Default Line: 1 Line Style, 4 = Dashed; 2 Color, 1, 4 = Red
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("Default Table Lines") && screen(&wp).contains("Line Style"), "{}", screen(&wp));
    keys(&mut wp, "14214");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    let d = &wp.ed_ref().doc;
    assert_eq!(info(d).table, TableX { line: Some(Pen::rgb(DASHED, 171, 0, 0)), ..Default::default() });
    // 2 Border/Fill: 1 Border Style 6 = Thick; 2 Fill Style: 2 percent 20; 3 Customize
    while wp.has_screens() && !screen(&wp).contains("Table Edit") {
        f(&mut wp, Func::Cancel);
    }
    keys(&mut wp, "62");
    let s = screen(&wp);
    assert!(s.contains("Table Border/Fill") && s.contains("1. Border Style") && s.contains("Double") && s.contains("2. Fill Style") && s.contains("3. Customize"), "{s}");
    keys(&mut wp, "16");
    keys(&mut wp, "2220");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    crate::dlg::set(false);
    let x = info(&wp.ed_ref().doc).table;
    assert_eq!((x.border.copied(), x.fill), (Some(Deco::plain(THICK, 0)), Some(Fill::gray(20))));
    assert_eq!(x.line, Some(Pen::rgb(DASHED, 171, 0, 0)));
}

#[test]
fn tbllook_table_options_of_5_1() {
    let mut wp = edit(false);
    // 6 Options: L Default Line, B Border/Fill (extras)
    keys(&mut wp, "6");
    let s = screen(&wp);
    assert!(s.contains("Default Line of the Table") && s.contains("Border/Fill of the Table"), "{s}");
    keys(&mut wp, "l13");
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("Table Options") && screen(&wp).contains("Double"), "{}", screen(&wp));
    // B: 3 Customize, 2 Lines, 4 Top Line: 1, 1 = None
    keys(&mut wp, "b32411");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    let x = info(&wp.ed_ref().doc).table;
    assert_eq!(x.line, Some(Pen::of(DOUBLE)));
    assert_eq!(x.border.map(|d| d.sides), Some([Pen::of(DOUBLE), Pen::of(DOUBLE), Pen::OFF, Pen::of(DOUBLE)]));
    // back to the usual: the code goes
    crate::tbllook::change(&mut wp, |x| *x = TableX::default());
    assert!(info(&wp.ed_ref().doc).plain);
    // without the extras the screen is 5.1's
    crate::dlg::set_extras(false);
    f(&mut wp, Func::Exit);
    keys(&mut wp, "6");
    let s = screen(&wp);
    crate::dlg::set_extras(true);
    assert!(!s.contains("Default Line of the Table"), "{s}");
}

#[test]
fn tbllook_in_the_files() {
    let mut d = table_doc(2);
    tblx::write_table(&mut d.els, 0, wide());
    // our own .docx: all of it; Word's XML: every cell its lines with their colours, and the fill
    let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!(r.els, d.els);
    let xml = crate::docx::document_xml(&d, &mut Default::default());
    assert!(xml.contains("w:color=\"FF0000\"") && xml.contains("w:color=\"0000FF\"") && xml.contains("w:val=\"dashed\""), "{xml}");
    assert!(xml.contains("w:fill=\"E5E5E5\""), "{xml}");
    // a 6.x file: the default line and the border with their colours
    let mut d = table_doc(2);
    let frame = intern(Deco { sides: [Pen::of(THIN_THICK); 4], ..Deco::plain(NONE, 0) });
    tblx::write_table(&mut d.els, 0, TableX { line: Some(red_dashes()), border: Some(frame), fill: Some(Fill::gray(10)) });
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    // (to look at the file in the real program: set LF_OUT to a folder)
    if let Ok(dir) = std::env::var("LF_OUT") {
        std::fs::write(format!("{dir}/G3CTBL.WPD"), &bytes).unwrap();
    }
    let r = crate::fmt_wp6::read(&bytes).unwrap();
    let x = info(&r).table;
    assert_eq!((x.line, x.border), (Some(red_dashes()), Some(frame)));
    let l = layout(&r, &MonoMetrics);
    let g = &l.tables[0];
    assert_eq!((g.pen_v(0, 1), g.pen_v(0, 0), g.pen_above(1, 0)), (Some(red_dashes()), Some(Pen::of(THIN_THICK)), Some(red_dashes())));
    // (the gray fill comes back as the shading of the cells)
    assert!(g.shaded(0, 0) || g.fill_of(0, 0).is_some());
    // a plain table gets no code on the way
    let r = crate::fmt_wp6::read(&crate::fmt_wp6w::write(&table_doc(2))).unwrap();
    assert!(info(&r).plain);
    // what a 6.x file does not hold, and a 5.1 file
    let mut d = table_doc(2);
    tblx::write_table(&mut d.els, 0, TableX { fill: Some(Fill { kind: FillKind::Linear, pct: 100, fg: None, bg: None, angle: 0 }), border: Some(intern(Deco { radius: 100, ..Deco::plain(SINGLE, 0) })), line: None });
    let (_, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.iter().any(|l| l.contains("of a whole table")) && lost.iter().any(|l| l.contains("round corners and shadow of a table border")), "{lost:?}");
    let (_, lost) = crate::wp5w::report(&d);
    assert!(lost.iter().any(|l| l.contains("default line, border and fill of a whole table")), "{lost:?}");
}
