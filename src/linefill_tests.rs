//! Lines, borders and fills through the file formats and on the page:
//! graphics lines with line styles and colours, paragraph and page
//! borders with sides of their own, shadow, round corners and fills.

use crate::doc::*;
use crate::fmt::{Border, Fmt};
use crate::gfx::GLine;
use crate::layout::{MonoMetrics, layout};
use crate::linefill::*;

fn doc(text: &str) -> Document {
    let mut d = Document::from_text(text);
    d.init.page_width = 10200;
    d.init.page_height = 13200;
    d.init.justify = Justify::Left;
    d
}

fn para(d: Deco) -> El {
    El::Code(Code::Fmt(Fmt::ParaBorder(Some(Border::from_deco(d)))))
}

fn line(pen: Pen, width: i32) -> El {
    El::Code(Code::GLine(GLine { pen, width, ..GLine::new(false, 0) }))
}

fn fancy() -> Deco {
    Deco {
        sides: [Pen::rgb(DOUBLE, 255, 0, 0), Pen::OFF, Pen::of(THICK), Pen::of(DASHED)],
        fill: Fill { kind: FillKind::Linear, pct: 100, fg: Some((0, 0, 255)), bg: None, angle: 45 },
        inside: [60, 0, 0, 0],
        outside: [0, 0, 30, 0],
        radius: 200,
        shadow: Shadow { dir: 1, width: 100, color: Some((128, 128, 128)) },
        style: None,
    }
}

fn lines_of(d: &Document) -> Vec<GLine> {
    d.els.iter().filter_map(|e| if let El::Code(Code::GLine(l)) = e { Some(l.clone()) } else { None }).collect()
}

fn borders_of(d: &Document) -> Vec<Option<Deco>> {
    d.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::ParaBorder(b) | Fmt::PageBorder(b))) = e { Some(b.map(|b| b.deco())) } else { None }).collect()
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/tests/fixtures/lf6/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn linefill_graphics_lines_show_their_style_and_colour() {
    assert_eq!(crate::reveal::code_text(line(Pen::default(), 16).code().unwrap()), "[HLine:Full,Baseline,Auto,0.013\",100%]");
    assert_eq!(crate::reveal::code_text(line(Pen::rgb(DASHED, 171, 0, 0), 16).code().unwrap()), "[HLine:Full,Baseline,Auto,0.013\",100%,Dashed,Red]");
    let spaced = El::Code(Code::GLine(GLine { space: 150, ..GLine::new(true, 0) }));
    assert!(crate::reveal::code_text(spaced.code().unwrap()).ends_with(",Spacing 0.125\"]"), "{}", crate::reveal::code_text(spaced.code().unwrap()));
    // on the page: a double line in red is two red bars; a plain line stays one rule
    let mut d = doc("one\ntwo");
    d.els.insert(0, line(Pen::rgb(DOUBLE, 255, 0, 0), 48));
    let l = layout(&d, &MonoMetrics);
    let p = &crate::page::build_pages(&d, &l, &MonoMetrics)[0];
    assert!(p.rules.is_empty());
    let bars: Vec<_> = p.images.iter().map(|i| (i.clip.2, i.clip.3, i.color)).collect();
    assert_eq!(bars, [(7800, 16, 0xFFFF0000), (7800, 16, 0xFFFF0000)]);
    assert_eq!(p.images[1].clip.1 - p.images[0].clip.1, 32);
    d.els[0] = line(Pen::default(), 16);
    let p = &crate::page::build_pages(&d, &layout(&d, &MonoMetrics), &MonoMetrics)[0];
    assert_eq!((p.rules.len(), p.rules[0].2, p.rules[0].3, p.images.len()), (1, 7800, 16, 0));
    // dashes of a line style of the document; half the colour for 50 %
    d.line_defs.push(LineDef { name: "Rail".into(), pattern: vec![300, 100], width: 20 });
    d.els[0] = El::Code(Code::GLine(GLine { pen: Pen::of(USER), width: 20, gray: 50, ..GLine::new(false, 0) }));
    let p = &crate::page::build_pages(&d, &layout(&d, &MonoMetrics), &MonoMetrics)[0];
    assert_eq!(p.images.len(), 20);
    assert!(p.images.iter().all(|i| i.color == 0xFF808080 && i.clip.3 == 20 && i.clip.2 <= 300));
}

#[test]
fn linefill_borders_on_the_page_take_their_room() {
    let mut d = doc("one\ntwo\nthree");
    let plain = layout(&d, &MonoMetrics);
    // (a small radius: the box of one line is low)
    let fancy = || Deco { radius: 40, ..fancy() };
    d.els.insert(4, para(fancy()));
    d.els.insert(9, El::Code(Code::Fmt(Fmt::ParaBorder(None))));
    let l = layout(&d, &MonoMetrics);
    let g = crate::borders::geom(Border::from_deco(fancy()), [67, 67, 33, 33]);
    // above: gap, the thick line and the room outside; below: gap, the dashed line, the shadow
    assert_eq!((g.room[2], g.room[3]), (33 + 30 + 30, 33 + 6 + 100));
    assert_eq!(l.lines[1].y, plain.lines[1].y + g.room[2]);
    assert_eq!(l.lines[2].y, plain.lines[2].y + g.room[2] + g.room[3]);
    let p = &crate::page::build_pages(&d, &l, &MonoMetrics)[0];
    // the fill and the shadow lie behind (first), the red side and the corners after them
    let first_line = p.images.iter().position(|i| i.color == 0xFFFF0000).unwrap();
    assert!(p.images[..first_line].iter().any(|i| i.color == 0xFF808080));
    assert!(p.images[..first_line].iter().any(|i| i.img.is_some()));
    // the left line stands the room inside further out
    let left = p.images[first_line].clip.0;
    assert!(left < 1200 - 67 - 60 && left > 1200 - 67 - 60 - 20, "{left}");
    // no line at the right, a thick one above
    assert!(p.rules.iter().any(|r| r.3 == 30 && r.2 > 6000));
    assert!(!p.rules.iter().any(|r| r.0 > 9000 && r.3 > 100));
    // a page border with round corners and a fill: painted corners on every page
    let mut d = doc("one\u{c}two");
    d.els.insert(0, El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(Deco { radius: 300, ..Deco::plain(THICK, 10) }))))));
    let pp = crate::page::build_pages(&d, &layout(&d, &MonoMetrics), &MonoMetrics);
    for p in &pp {
        assert_eq!(p.images.iter().filter(|i| i.img.is_some()).count(), 4);
        assert_eq!(p.images.iter().filter(|i| i.img.is_none() && i.color == 25 << 24).count(), 3);
        assert_eq!(p.rules.len(), 4);
    }
}

#[test]
fn linefill_stream_and_our_docx_keep_everything() {
    let mut d = doc("one\ntwo");
    d.line_defs.push(LineDef { name: "Rail|way".into(), pattern: vec![300, 100, 20, 100], width: 20 });
    d.els.insert(0, para(fancy()));
    d.els.insert(0, El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(Deco { radius: 300, ..Deco::plain(THIN_THICK, 10) }))))));
    d.els.insert(0, El::Code(Code::GLine(GLine { pen: Pen::rgb(USER, 0, 128, 0), width: 20, space: 150, ..GLine::new(false, 0) })));
    d.els.insert(0, line(Pen::default(), 16));
    let r = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!((&r.els, &r.line_defs), (&d.els, &d.line_defs));
    // a plain line and a plain border are written as before
    let s = crate::stream::write(&d);
    assert!(s.contains("kGLine|0|3|0|0|0|0|16|100\n") && s.contains("#ldef|Rail\\pway|20|300,100,20,100\n"), "{s}");
    let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!((&r.els, &r.line_defs), (&d.els, &d.line_defs));
}

#[test]
fn linefill_word_gets_sides_colours_shadow_and_patterns() {
    let mut d = doc("one\ntwo");
    let deco = Deco { fill: Fill { kind: FillKind::Pattern(4), pct: 0, fg: Some((255, 0, 0)), bg: None, angle: 0 }, radius: 0, ..fancy() };
    d.els.insert(0, para(deco));
    d.els.insert(0, El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(Deco { sides: [Pen::rgb(THIN_THICK, 0, 0, 255); 4], ..Deco::plain(NONE, 0) }))))));
    d.els.push(El::Code(Code::HRt));
    d.els.push(line(Pen::rgb(DASHED, 0, 128, 0), 20));
    let xml = crate::docx::document_xml(&d, &mut Default::default());
    assert!(xml.contains("<w:pBdr><w:top w:val=\"single\" w:sz=\"12\" w:space=\"2\" w:color=\"auto\" w:shadow=\"1\"/><w:left w:val=\"double\" w:sz=\"4\" w:space=\"8\" w:color=\"FF0000\" w:shadow=\"1\"/><w:bottom w:val=\"dashed\" w:sz=\"4\" w:space=\"2\" w:color=\"auto\" w:shadow=\"1\"/><w:right w:val=\"nil\"/></w:pBdr><w:shd w:val=\"horzCross\" w:color=\"FF0000\" w:fill=\"auto\"/>"), "{xml}");
    assert!(xml.contains("<w:pgBorders w:offsetFrom=\"text\"><w:top w:val=\"thinThickSmallGap\" w:sz=\"12\" w:space=\"12\" w:color=\"0000FF\"/>"), "{xml}");
    assert!(xml.contains("prst=\"line\"") && xml.contains("<a:srgbClr val=\"008000\"/></a:solidFill><a:prstDash val=\"dash\"/>"), "{xml}");
    // from the XML alone (as Word would hand it back): sides, colours, shadow and pattern
    let mut r = crate::docx::parse_document_xml(&xml, None);
    crate::borders::page_from_word(&mut r, &xml);
    let got = borders_of(&r);
    assert_eq!(got[0].unwrap().sides, [Pen::rgb(THIN_THICK, 0, 0, 255); 4]);
    let p = got[1].unwrap();
    assert_eq!((p.sides, p.fill), (deco.sides, deco.fill));
    assert_eq!((p.shadow.dir, p.radius), (1, 0));
    // a gradient: Word's paragraph shading shows the colour halfway
    d.els[1] = para(fancy());
    let xml = crate::docx::document_xml(&d, &mut Default::default());
    assert!(xml.contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"8080FF\"/>"), "{xml}");
}

#[test]
fn linefill_rtf_and_odt_get_the_sides_and_colours() {
    let mut d = doc("one\ntwo");
    d.els.insert(0, para(Deco { fill: Fill { kind: FillKind::Shade, pct: 100, fg: Some((255, 255, 0)), bg: None, angle: 0 }, ..fancy() }));
    let rtf = crate::export::to_rtf(&d);
    assert!(rtf.contains("\\brdrt\\brdrs\\brdrw30\\brdrsh\\brsp40"), "{rtf}");
    assert!(rtf.contains("\\brdrl\\brdrdb\\brdrw10\\brdrsh\\brdrcf") && rtf.contains("\\brsp152") && rtf.contains("\\red255\\green0\\blue0;"), "{rtf}");
    assert!(rtf.contains("\\brdrb\\brdrdash\\brdrw10\\brdrsh\\brsp40") && !rtf.contains("\\brdrr"), "{rtf}");
    assert!(rtf.contains("\\cbpat") && rtf.contains("\\red255\\green255\\blue0;"), "{rtf}");
    let odt = crate::odt::write_fodt(&d);
    assert!(odt.contains(" fo:border-left=\"1.5pt double #ff0000\" style:border-line-width-left=\"0.5pt 0.5pt 0.5pt\"") && odt.contains(" fo:border-right=\"none\"") && odt.contains(" fo:border-top=\"1.5pt solid #000000\"") && odt.contains(" fo:border-bottom=\"0.5pt dashed #000000\""), "{odt}");
    assert!(odt.contains(" fo:background-color=\"#ffff00\"") && odt.contains(" style:shadow=\"#808080 0.0833in 0.0833in\""), "{odt}");
    // a plain border is written as ever
    let mut d = doc("one");
    d.els.insert(0, para(Deco::plain(DOUBLE, 10)));
    assert!(crate::export::to_rtf(&d).contains("\\brdrt\\brdrdb\\brdrw10\\brsp40"));
}

#[test]
fn linefill_real_6x_files_lines_with_style_and_colour() {
    // made with the real program: a dashed line, a thick thin line in red
    let d = crate::fmt_wp6::read(&fixture("lines.wpd")).unwrap();
    let l = lines_of(&d);
    assert_eq!(l.len(), 2);
    assert_eq!((l[0].pen, l[0].width, l[0].gray), (Pen::of(DASHED), 16, 100));
    assert_eq!((l[1].pen, l[1].width), (Pen::rgb(THICK_THIN, 255, 0, 0), 112));
}

#[test]
fn linefill_real_6x_files_borders_with_sides_of_their_own() {
    // made with the real program: left double, top thick, a 20 % fill in red
    let d = crate::fmt_wp6::read(&fixture("border.wpd")).unwrap();
    let b = borders_of(&d);
    let deco = b[0].unwrap();
    assert_eq!(deco.sides, [Pen::of(DOUBLE), Pen::of(SINGLE), Pen::of(THICK), Pen::of(SINGLE)]);
    assert_eq!(deco.fill, Fill::gray(20));
    // … and one with a colour for all lines and a shadow (in the code: not read)
    let d = crate::fmt_wp6::read(&fixture("border2.wpd")).unwrap();
    assert_eq!(borders_of(&d)[0].unwrap().sides, [Pen::of(SINGLE); 4]);
}

#[test]
fn linefill_6x_files_of_ours_keep_lines_and_borders() {
    let mut d = doc("one\ntwo");
    d.line_defs.push(LineDef { name: "Rail".into(), pattern: vec![200, 120], width: 20 });
    let deco = Deco { sides: [Pen::of(DOUBLE), Pen::OFF, Pen::rgb(THICK, 255, 0, 0), Pen::of(THIN_THICK)], fill: Fill::gray(20), shadow: Shadow { dir: 1, width: 120, color: None }, ..Deco::plain(NONE, 0) };
    d.els.insert(0, para(deco));
    d.els.push(El::Code(Code::HRt));
    d.els.extend([line(Pen::of(THICK_THIN), 112), line(Pen::rgb(DOTTED, 0, 0, 255), 16), line(Pen::of(USER), 20), line(Pen::default(), 16)]);
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    // (to look at the file in the real program: set LF_OUT to a folder)
    if let Ok(dir) = std::env::var("LF_OUT") {
        std::fs::write(format!("{dir}/G3COURS.WPD"), &bytes).unwrap();
    }
    let r = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(borders_of(&r)[0], Some(deco));
    let l = lines_of(&r);
    assert_eq!(l.iter().map(|x| (x.pen, x.width)).collect::<Vec<_>>(), [(Pen::of(THICK_THIN), 112), (Pen::rgb(DOTTED, 0, 0, 255), 16), (Pen::of(USER), 20), (Pen::default(), 16)]);
    assert_eq!(r.line_defs, [LineDef { name: "Rail".into(), pattern: vec![200, 120], width: 20 }]);
    // every shadow comes back where it was
    for dir in 1..=4 {
        let mut d = doc("one");
        let deco = Deco { shadow: Shadow { dir, width: 60, color: Some((0, 128, 0)) }, ..Deco::plain(SINGLE, 0) };
        d.els.insert(0, para(deco));
        assert_eq!(borders_of(&crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap())[0], Some(deco));
    }
    // what a 6.x file of ours does not hold is reported
    let mut d = doc("one");
    d.els.insert(0, para(fancy()));
    d.els.push(El::Code(Code::GLine(GLine { space: 100, ..GLine::new(false, 0) })));
    let (_, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.iter().any(|l| l.contains("round corners and spacing of borders")) && lost.iter().any(|l| l.contains("fill patterns, gradients")) && lost.iter().any(|l| l.contains("spacing of graphics lines")), "{lost:?}");
}

#[test]
fn linefill_5_1_files_report_what_they_lose() {
    let mut d = doc("one");
    d.els.insert(0, para(fancy()));
    d.els.push(line(Pen::rgb(DASHED, 255, 0, 0), 16));
    d.els.push(line(Pen::default(), 16));
    let (file, lost) = crate::wp5w::report(&d);
    assert!(lost.iter().any(|l| l.starts_with("paragraph and page borders")), "{lost:?}");
    assert!(lost.iter().any(|l| l.starts_with("line styles, colours and spacing of graphics lines")) && lost.len() == 2, "{lost:?}");
    // the lines are still lines
    assert_eq!(lines_of(&crate::wp5::read(&file).unwrap()).len(), 2);
}

#[test]
fn linefill_graphics_line_screen_has_style_colour_and_spacing() {
    use crate::keys::{Func, Input};
    let mut wp = crate::ui::Wp::new(80, 25);
    wp.ed().doc = doc("one");
    wp.ed().relayout();
    let keys = |wp: &mut crate::ui::Wp, s: &str| s.chars().for_each(|c| wp.input(Input::Char(c)));
    // Alt-F9, 5 Line, 1 Horizontal; 6 Line Style: 1 the list, 3 Double; 2 colour: 1 the list, 4 Red
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "51");
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let screen: String = g.cells.iter().map(|c| c.ch).collect();
    assert!(screen.contains("6 - Line Style") && screen.contains("7 - Color") && screen.contains("8 - Spacing"), "{screen}");
    keys(&mut wp, "613214");
    wp.input(Input::Func(Func::Enter));
    wp.input(Input::Func(Func::Enter));
    // 8 Spacing 0.1
    keys(&mut wp, "80.1");
    wp.input(Input::Func(Func::Enter));
    wp.input(Input::Func(Func::Exit));
    assert!(!wp.has_screens());
    let l = &lines_of(&wp.ed_ref().doc)[0];
    assert_eq!((l.pen, l.width, l.space), (Pen::rgb(DOUBLE, 171, 0, 0), 48, 120));
    // without the extras the 5.1 screen is as 5.1 has it
    crate::dlg::set_extras(false);
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "51");
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let screen: String = g.cells.iter().map(|c| c.ch).collect();
    crate::dlg::set_extras(true);
    assert!(screen.contains("5 - Gray Shading") && !screen.contains("Line Style"), "{screen}");
}

#[test]
fn linefill_border_form_styles_fill_style_and_customize() {
    use crate::keys::{Func, Input};
    let mut wp = crate::ui::Wp::new(80, 25);
    wp.ed().doc = doc("one\ntwo");
    wp.ed().relayout();
    let keys = |wp: &mut crate::ui::Wp, s: &str| s.chars().for_each(|c| wp.input(Input::Char(c)));
    let shown = |wp: &crate::ui::Wp| wp.ed_ref().doc.els.iter().filter_map(|e| e.code().filter(|c| matches!(c, Code::Fmt(_))).map(crate::reveal::code_text)).collect::<Vec<_>>();
    // Alt-F9, 7 Borders, 1 Paragraph; 1 Border Style: A = the tenth, Shadow
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "711a");
    // L Fill Style: 1 the list, 8 = Dots; C Customize: 6 corners 0.2"
    keys(&mut wp, "l18");
    wp.input(Input::Func(Func::Enter));
    keys(&mut wp, "c60.2");
    wp.input(Input::Func(Func::Enter));
    wp.input(Input::Func(Func::Enter));
    wp.input(Input::Func(Func::Exit));
    assert!(!wp.has_screens());
    assert_eq!(shown(&wp), ["[Para Border:Single;Fill Dots;Round;Shadow]"]);
    let d = borders_of(&wp.ed_ref().doc)[0].unwrap();
    assert_eq!((d.radius, d.shadow, d.fill.kind), (240, Shadow { dir: 1, width: 100, color: None }, FillKind::Pattern(5)));
    // the form shows what is there
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "71");
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let screen: String = g.cells.iter().map(|c| c.ch).collect();
    assert!(screen.contains("(customized)") && screen.contains("Dots") && screen.contains("Single;Fill Dots;Round;Shadow"), "{screen}");
    // 1 Border Style 3 Double: lines, corners and shadow of the style; the fill stays
    keys(&mut wp, "13");
    wp.input(Input::Func(Func::Exit));
    assert_eq!(shown(&wp), ["[Para Border:Double;Fill Dots]"]);
}

#[test]
fn linefill_named_border_and_fill_styles_of_the_document() {
    use crate::keys::{Func, Input};
    let mut wp = crate::ui::Wp::new(80, 25);
    wp.ed().doc = doc("one\ntwo");
    wp.ed().relayout();
    let keys = |wp: &mut crate::ui::Wp, s: &str| s.chars().for_each(|c| wp.input(Input::Char(c)));
    let enter = |wp: &mut crate::ui::Wp| wp.input(Input::Func(Func::Enter));
    let screen = |wp: &crate::ui::Wp| {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.iter().map(|c| c.ch).collect::<String>()
    };
    // Alt-F9, 7, 1; C Customize: 5 Shadow 2 Lower Right, 6 corners 0.1"; N: 1 save as "Notice"
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "71c5260.1");
    enter(&mut wp);
    keys(&mut wp, "n1Notice");
    enter(&mut wp);
    assert!(screen(&wp).contains("Notice"), "{}", screen(&wp));
    enter(&mut wp);
    // the Customize screen names the style now; back, and put the border in
    assert!(screen(&wp).contains("Based on Border Style") && screen(&wp).contains("Notice"), "{}", screen(&wp));
    enter(&mut wp);
    wp.input(Input::Func(Func::Exit));
    assert!(!wp.has_screens());
    let notice = Deco { radius: 120, shadow: Shadow { dir: 1, width: 100, color: None }, ..Deco::plain(SINGLE, 0) };
    assert_eq!(wp.ed_ref().doc.deco_defs, [("Notice".to_string(), notice)]);
    // (the border uses the style: review 3B, 1)
    assert_eq!(borders_of(&wp.ed_ref().doc), [Some(Deco { style: Some(style_ref("Notice")), ..notice })]);
    // a fill style: L Fill Style, 2 percent 30, N: 1 save as "Soft"
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "71l230");
    enter(&mut wp);
    keys(&mut wp, "n1Soft");
    enter(&mut wp);
    enter(&mut wp);
    assert!(screen(&wp).contains("Soft"), "{}", screen(&wp));
    wp.input(Input::Func(Func::Cancel));
    wp.input(Input::Func(Func::Cancel));
    assert_eq!(wp.ed_ref().doc.fill_defs, [("Soft".to_string(), Fill::gray(30))]);
    // in the last paragraph: 1 Border Style — the list has the style behind the ones built in (J)
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "7111");
    wp.input(Input::Func(Func::Exit));
    wp.input(Input::Func(Func::Graphics));
    keys(&mut wp, "711");
    assert!(screen(&wp).contains("J Notice") || screen(&wp).contains("J. Notice"), "{}", screen(&wp));
    keys(&mut wp, "j");
    // L Fill Style, 1: the fill styles list ends with Soft (C: the twelfth)
    keys(&mut wp, "l1c");
    enter(&mut wp);
    wp.input(Input::Func(Func::Exit));
    // (a fill of its own: no longer the style, a border of its own)
    let b = borders_of(&wp.ed_ref().doc);
    assert_eq!(b.last().unwrap().unwrap(), Deco { fill: Fill::gray(30), ..notice });
    // saving under the same name again changes the style and the borders that use it
    let d = &mut wp.ed().doc;
    set_deco_def(d, "notice", Deco { radius: 0, ..notice });
    assert_eq!(d.deco_defs.len(), 1);
    assert_eq!(borders_of(d)[0], Some(Deco { radius: 0, style: Some(style_ref("notice")), ..notice }));
    assert_eq!(borders_of(d).last().unwrap().unwrap(), Deco { fill: Fill::gray(30), ..notice });
    set_fill_def(d, "Soft", Fill::gray(40));
    assert_eq!(borders_of(d).last().unwrap().unwrap().fill, Fill::gray(40));
    assert_eq!(border_style_name(d, &Deco { radius: 0, style: Some(style_ref("notice")), ..notice }).as_deref(), Some("notice"));
    // (a border that only looks like it is not it)
    assert_ne!(border_style_name(d, &Deco { radius: 0, ..notice }).as_deref(), Some("notice"));
    assert_eq!(border_style_name(d, &Deco::plain(DOUBLE, 10)).as_deref(), Some("Double"));
    assert_eq!(fill_style_name(d, &Fill::gray(40)).as_deref(), Some("Soft"));
}

#[test]
fn linefill_named_styles_in_our_files_and_6x_files() {
    let mut d = doc("one\ntwo");
    let frame = Deco { sides: [Pen::of(THICK), Pen::of(THICK), Pen::of(DOUBLE), Pen::of(DOUBLE)], fill: Fill::gray(15), shadow: Shadow { dir: 1, width: 60, color: None }, ..Deco::plain(NONE, 0) };
    d.deco_defs.push(("Frame|1".into(), frame));
    d.deco_defs.push(("Round".into(), fancy()));
    d.fill_defs.push(("Mist".into(), Fill::gray(15)));
    d.fill_defs.push(("Sky".into(), Fill { kind: FillKind::Linear, pct: 100, fg: Some((0, 0, 255)), bg: None, angle: 90 }));
    // (the border uses the style Frame|1)
    let used = Deco { style: Some(style_ref("Frame|1")), ..frame };
    d.els.insert(0, para(used));
    let r = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!((&r.deco_defs, &r.fill_defs, &r.els), (&d.deco_defs, &d.fill_defs, &d.els));
    let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!((&r.deco_defs, &r.fill_defs), (&d.deco_defs, &d.fill_defs));
    // a 6.x file: the styles keep their names; the one no border uses
    // (Round) its lines and shadow, as 6.2 keeps a style (review 3B, 8)
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.iter().any(|l| l.starts_with("fills, round corners and spacing of border styles")), "{lost:?}");
    let r = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(borders_of(&r)[0], Some(used));
    let round = Deco { fill: Fill::default(), radius: 0, inside: [0; 4], outside: [0; 4], ..fancy() };
    assert_eq!(r.deco_defs, [("Frame|1".to_string(), frame), ("Round".to_string(), round)]);
    assert_eq!(r.fill_defs, [("Mist".to_string(), Fill::gray(15))]);
    // a border without a name gets none on the way
    let mut d = doc("one");
    d.els.insert(0, para(Deco { fill: Fill::gray(15), ..frame }));
    let r = crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap();
    assert!(r.deco_defs.is_empty() && r.fill_defs.is_empty(), "{:?} {:?}", r.deco_defs, r.fill_defs);
}

#[test]
fn linefill_rtf_and_odt_read_sides_colours_shadow_and_fill() {
    let deco = Deco {
        sides: [Pen::rgb(DOUBLE, 255, 0, 0), Pen::OFF, Pen::of(THICK), Pen::rgb(THIN_THICK, 0, 0, 255)],
        fill: Fill { kind: FillKind::Shade, pct: 100, fg: Some((255, 255, 0)), bg: None, angle: 0 },
        shadow: Shadow { dir: 1, width: 60, color: None },
        ..Deco::plain(NONE, 0)
    };
    let below = Deco { sides: [Pen::OFF, Pen::OFF, Pen::OFF, Pen::of(SINGLE)], ..Deco::plain(NONE, 0) };
    let mut d = doc("one\ntwo\nthree");
    d.els.insert(8, El::Code(Code::Fmt(Fmt::ParaBorder(None))));
    d.els.insert(4, para(below));
    d.els.insert(0, para(deco));
    d.els.insert(0, El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(Deco { sides: [Pen::of(THICK), Pen::of(THICK), Pen::of(THICK_THIN), Pen::OFF], ..Deco::plain(NONE, 0) }))))));
    // RTF: every side, the colours of the paragraph's lines, the shadow, the fill as one colour
    let r = crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap();
    let got = borders_of(&r);
    assert_eq!(got.len(), 4, "{got:?}");
    assert_eq!(got[0].unwrap().sides, [Pen::of(THICK), Pen::of(THICK), Pen::of(THICK_THIN), Pen::OFF]);
    let p = got[1].unwrap();
    assert_eq!((p.sides, p.fill, p.shadow.dir), (deco.sides, deco.fill, 1));
    assert_eq!((got[2], got[3]), (Some(below), None));
    // a plain border comes back plain
    let mut plain = doc("one");
    plain.els.insert(0, para(Deco::plain(DOUBLE, 10)));
    assert_eq!(borders_of(&crate::rtf::read(crate::export::to_rtf(&plain).as_bytes()).unwrap()), [Some(Deco::plain(DOUBLE, 10))]);
    // OpenDocument: the same, and the shadow with its width; one page border for the document
    let r = crate::odt::read_fodt(crate::odt::write_fodt(&d).as_bytes()).unwrap();
    let got = borders_of(&r);
    assert_eq!(got.len(), 4, "{got:?}");
    assert_eq!(got[0].unwrap().sides, [Pen::of(THICK), Pen::of(THICK), Pen::of(THICK_THIN), Pen::OFF]);
    let p = got[1].unwrap();
    assert_eq!((p.sides, p.fill), (deco.sides, deco.fill));
    assert_eq!((p.shadow.dir, (p.shadow.width - 60).abs() <= 1), (1, true));
    assert_eq!((got[2], got[3]), (Some(below), None));
    assert_eq!(borders_of(&crate::odt::read_fodt(crate::odt::write_fodt(&plain).as_bytes()).unwrap()), [Some(Deco::plain(DOUBLE, 10))]);
}

#[test]
fn linefill_column_rule_in_colour_and_page_border_spacing() {
    use crate::fmt::{ColBorder, ColSides};
    // the line between text columns takes the pen of the border
    let cb = ColBorder { b: Border::from_deco(Deco { sides: [Pen::rgb(DASHED, 255, 0, 0); 4], ..Deco::plain(NONE, 0) }), sides: ColSides::Between };
    let mut d = doc("Intro\n");
    d.els.push(El::Code(Code::Fmt(Fmt::ColBorder(Some(cb)))));
    d.els.extend([El::Code(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)]);
    d.els.extend(Document::from_text(&"line\n".repeat(10)).els);
    d.els.push(El::Code(Code::ColOff));
    let l = layout(&d, &MonoMetrics);
    let p = &crate::page::build_pages(&d, &l, &MonoMetrics)[0];
    // red dashes, 6 wide, in the gutter (x 5100)
    let dashes: Vec<_> = p.images.iter().filter(|i| i.color == 0xFFFF0000).map(|i| i.clip).collect();
    assert!(dashes.len() >= 2 && dashes.iter().all(|c| c.2 == 6 && c.0 == 5097), "{dashes:?}");
    // spacing outside moves a page border in towards the text
    let at = |outside: i32| {
        let mut d = doc("one");
        d.els.insert(0, El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(Deco { outside: [outside; 4], sides: [Pen::of(THICK); 4], ..Deco::plain(NONE, 0) }))))));
        let p = &crate::page::build_pages(&d, &layout(&d, &MonoMetrics), &MonoMetrics)[0];
        p.rules.iter().map(|r| r.0).min().unwrap()
    };
    assert_eq!(at(100) - at(0), 100);
    assert!(at(5000) < 1200);
}
