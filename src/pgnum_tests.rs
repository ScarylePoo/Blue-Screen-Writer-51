//! The page numbering of 6.x: secondary page, chapter and volume numbers,
//! numbering methods, the Page Number Format, Center Pages, Suppress for
//! watermarks, the room below headers and above footers — on the screen,
//! on the printed page, in the menus of both interfaces and in the files.

use crate::doc::*;
use crate::fmt::{Fmt, NumMethod, NumOp, NumState};
use crate::keys::{Func as F, Input};
use crate::layout::{MonoMetrics, layout};
use crate::ui::Wp;

fn f(x: Fmt) -> El {
    El::Code(Code::Fmt(x))
}
fn num(which: u8, op: NumOp) -> El {
    f(Fmt::PgNum { which, op })
}
fn texts(p: &crate::page::Page) -> Vec<String> {
    p.runs.iter().map(|r| r.text.iter().collect()).collect()
}
fn pages(d: &Document) -> Vec<crate::page::Page> {
    let l = layout(d, &MonoMetrics);
    crate::page::build_pages(d, &l, &MonoMetrics)
}
fn reveal(d: &Document) -> String {
    d.els.iter().filter_map(|e| if let El::Code(c) = e { Some(crate::reveal::code_text(c)) } else { None }).collect()
}

#[test]
fn numbering_methods() {
    assert_eq!(NumMethod::UpperRoman.text(14), "XIV");
    assert_eq!(NumMethod::LowerLetters.text(3), "c");
    assert_eq!(NumMethod::UpperLetters.text(27), "AA");
    assert_eq!(NumMethod::Numbers.text(0), "0");
    assert_eq!(NumMethod::parse("12", NumMethod::Numbers), Some((12, NumMethod::Numbers)));
    assert_eq!(NumMethod::parse("xii", NumMethod::Numbers), Some((12, NumMethod::LowerRoman)));
    assert_eq!(NumMethod::parse("C", NumMethod::Numbers), Some((100, NumMethod::UpperRoman)));
    assert_eq!(NumMethod::parse("C", NumMethod::UpperLetters), Some((3, NumMethod::UpperLetters)));
    assert_eq!(NumMethod::parse("bb", NumMethod::Numbers), Some((28, NumMethod::LowerLetters)));
    assert_eq!(NumMethod::parse("b2", NumMethod::Numbers), None);
}

#[test]
fn a_format_is_typed_with_names_and_shown_with_them() {
    let s = crate::fmt::parse_format("Chapter [chpt #], Page ^B of [Vol #] [scndy pg #][page #]");
    assert_eq!(s, "Chapter \u{4}, Page \u{2} of \u{5} \u{3}\u{2}");
    assert_eq!(crate::fmt::format_text(&s), "Chapter [chpt #], Page [page #] of [vol #] [scndy pg #][page #]");
    assert_eq!(crate::fmt::caret_text(&s), "Chapter [chpt #], Page ^B of [vol #] [scndy pg #]^B");
}

#[test]
fn codes_have_the_names_of_6_2_and_survive_the_stream() {
    let all = vec![
        num(0, NumOp::Method(NumMethod::UpperRoman)),
        num(1, NumOp::Set(3)),
        num(1, NumOp::Method(NumMethod::LowerLetters)),
        num(2, NumOp::Inc),
        num(3, NumOp::Dec),
        num(2, NumOp::Disp),
        f(Fmt::CenterPages(true)),
        f(Fmt::CenterPages(false)),
        f(Fmt::HfSep { footer: false, dist: 600 }),
        f(Fmt::HfSep { footer: true, dist: 360 }),
        El::Code(Code::Suppress(0xC4)),
    ];
    let mut d = Document::from_text("x");
    d.els.splice(0..0, all.clone());
    assert_eq!(
        reveal(&d),
        "[Pg Num Meth:Uppercase Roman][Sec Pg Num Set:3][Sec Pg Num Meth:Lowercase Letters][Chap Num Inc][Vol Num Dec][Chap Num Disp][Cntr Pgs:On][Cntr Pgs:Off][Header Sep:0.5\"][Footer Sep:0.3\"][Suppress:HA,WA,WB]"
    );
    let back = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!(back.els, d.els);
    // .docx keeps them (its private part), and Word gets the start of the numbering
    d.els.insert(0, El::Code(Code::PageNumber(5)));
    let bytes = crate::docx::write_docx(&d).unwrap();
    assert_eq!(crate::docx::read_docx(&bytes).unwrap().els, d.els);
    let xml = crate::fmtdocx::pg_num_xml(crate::fmtdocx::start_numbering(&d));
    assert_eq!(xml, "<w:pgNumType w:fmt=\"upperRoman\" w:start=\"5\"/>");
    d.els.retain(|e| *e != f(Fmt::CenterPages(false)));
    assert!(crate::fmtdocx::pg_num_xml(crate::fmtdocx::start_numbering(&d)).ends_with("<w:vAlign w:val=\"center\"/>"));
}

#[test]
fn word_numbering_of_a_section_is_read() {
    // (the whole reader: the middle of the page is read with the sections)
    let xml = "<w:document><w:body><w:p/><w:sectPr><w:pgSz w:w=\"12240\"/><w:pgNumType w:fmt=\"upperLetter\" w:start=\"3\"/><w:vAlign w:val=\"center\"/></w:sectPr></w:body></w:document>";
    let d = crate::docx::read_parts_with_media(&mut |p| (p == "word/document.xml").then(|| xml.to_string()), &Default::default()).unwrap();
    assert_eq!(reveal(&d), "[Pg Num:3][Pg Num Meth:Uppercase Letters][Cntr Pgs:On]");
}

#[test]
fn numbers_count_and_print() {
    // three pages; page 2 starts chapter 2 and sets the secondary page
    // number to 7; a page number at the bottom centre in a format with
    // all four numbers; the numbers shown in the text
    let mut d = Document::from_text("a\u{c}b\u{c}c");
    let p2 = d.els.iter().position(|e| *e == El::Ch('b')).unwrap();
    d.els.splice(p2..p2, [num(2, NumOp::Inc), num(1, NumOp::Set(7)), num(2, NumOp::Disp)]);
    d.els.splice(
        0..0,
        [
            El::Code(Code::PageNumberPos(6)),
            f(Fmt::PgNumStyle(crate::fmt::parse_format("[vol #]-[chpt #]-[scndy pg #]-[page #]"))),
            num(3, NumOp::Set(4)),
            num(3, NumOp::Method(NumMethod::UpperLetters)),
            num(1, NumOp::Method(NumMethod::LowerRoman)),
            num(2, NumOp::Disp),
        ],
    );
    let pg = pages(&d);
    assert!(texts(&pg[0]).contains(&"D-1-i-1".to_string()), "{:?}", texts(&pg[0]));
    assert!(texts(&pg[1]).contains(&"D-2-vii-2".to_string()), "{:?}", texts(&pg[1]));
    assert!(texts(&pg[2]).contains(&"D-2-viii-3".to_string()), "{:?}", texts(&pg[2]));
    // the chapter number in the text: 1 on page 1, 2 on page 2
    assert!(texts(&pg[0]).contains(&"1".to_string()) && texts(&pg[1]).contains(&"2".to_string()), "{:?} {:?}", texts(&pg[0]), texts(&pg[1]));
    // … and on the text screen
    let l = layout(&d, &MonoMetrics);
    let line: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
    assert_eq!(line, "1a");
    let p2 = d.els.iter().position(|e| *e == El::Ch('b')).unwrap();
    let line2: String = l.lines[l.line_of(p2)].cells.iter().map(|c| c.ch).collect();
    assert_eq!(line2, "2b");
    // the state at a place in the text
    let ns = NumState::at(&d, d.els.len(), |k| l.lines[l.line_of(k)].page);
    assert_eq!((ns.text(0, 3), ns.text(1, 3), ns.text(2, 3), ns.text(3, 3)), ("3".into(), "viii".into(), "2".into(), "D".into()));
}

#[test]
fn a_header_shows_chapter_and_formatted_number() {
    let mut d = Document::from_text("a\u{c}b");
    let mut hels: Vec<El> = "Ch ".chars().map(El::Ch).collect();
    hels.push(num(2, NumOp::Disp));
    hels.push(El::Ch(' '));
    hels.push(f(Fmt::InsertPgNum("p\u{2}/\u{5}".into())));
    d.els.splice(0..0, [num(2, NumOp::Set(9)), num(0, NumOp::Method(NumMethod::UpperLetters)), El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: hels })]);
    let pg = pages(&d);
    let all: String = texts(&pg[1]).join("");
    assert!(all.contains("Ch 9 pB/1") || (all.contains("Ch") && all.contains("9") && all.contains("pB/1")), "{all}");
}

#[test]
fn center_pages_until_switched_off() {
    let mut d = Document::from_text("a\u{c}b\u{c}c");
    let p3 = d.els.iter().position(|e| *e == El::Ch('c')).unwrap();
    d.els.insert(p3, f(Fmt::CenterPages(false)));
    d.els.insert(0, f(Fmt::CenterPages(true)));
    let pg = pages(&d);
    let y = |k: usize, s: &str| pg[k].runs.iter().find(|r| r.text.iter().collect::<String>() == s).unwrap().y;
    let mid = d.init.page_height / 2 - 600;
    assert!(y(0, "a") > mid && y(1, "b") > mid && y(2, "c") < mid, "{} {} {}", y(0, "a"), y(1, "b"), y(2, "c"));
}

#[test]
fn suppress_takes_a_watermark_off_one_page() {
    let mut d = Document::from_text("a\u{c}b\u{c}c");
    let p2 = d.els.iter().position(|e| *e == El::Ch('b')).unwrap();
    d.els.insert(p2, El::Code(Code::Suppress(crate::fmt::SUP_WM_A)));
    d.els.insert(0, El::Code(Code::HeadFoot { which: HF_WATERMARK, occ: Occurrence::Every, els: "DRAFT".chars().map(El::Ch).collect() }));
    let pg = pages(&d);
    let has = |k: usize| texts(&pg[k]).iter().any(|t| t.contains("DRAFT"));
    assert!(has(0) && !has(1) && has(2));
}

#[test]
fn the_room_below_a_header_moves_the_text() {
    let head = || El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: "head".chars().map(El::Ch).collect() });
    let foot = || El::Code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: "foot".chars().map(El::Ch).collect() });
    let y_of = |d: &Document, s: &str| pages(d)[0].runs.iter().find(|r| r.text.iter().collect::<String>() == s).unwrap().y;
    let mut d = Document::from_text("body");
    d.els.splice(0..0, [head(), foot()]);
    let (y0, n0) = (y_of(&d, "body"), layout(&d, &MonoMetrics).lines.len());
    d.els.insert(0, f(Fmt::HfSep { footer: false, dist: 800 }));
    assert_eq!(y_of(&d, "body") - y0, 800 - crate::layout::HF_GAP);
    assert_eq!(y_of(&d, "head"), y_of(&Document::from_text("head"), "head"));
    // a wider room above the footer: fewer lines fit on the page
    let long = |sep: Option<i32>| {
        let mut d = Document::from_text(&"line\n".repeat(80));
        d.els.splice(0..0, [foot()]);
        if let Some(s) = sep {
            d.els.insert(0, f(Fmt::HfSep { footer: true, dist: s }));
        }
        let l = layout(&d, &MonoMetrics);
        l.lines.iter().filter(|x| x.page == 1).count()
    };
    assert!(long(Some(1400)) < long(None), "{} {}", long(Some(1400)), long(None));
    let _ = n0;
}

#[test]
fn cross_references_to_chapter_volume_and_secondary_page() {
    let m = |x: Mark| El::Code(Code::Mark(x));
    let mut d = Document::from_text("a\u{c}b");
    d.els.push(m(Mark::Target { name: "t".into() }));
    let p2 = d.els.iter().position(|e| *e == El::Ch('b')).unwrap();
    d.els.splice(p2..p2, [num(2, NumOp::Set(6)), num(3, NumOp::Method(NumMethod::UpperRoman)), num(3, NumOp::Set(2)), num(1, NumOp::Set(40))]);
    for k in [9, 10, 11] {
        d.els.insert(0, m(Mark::Ref { name: "t".into(), kind: k, text: "?".into() }));
    }
    let mut d2 = d.clone();
    crate::marktext::generate_with(&mut d2, &mut |d| layout(d, &MonoMetrics), &|_| None);
    assert!(reveal(&d2).starts_with("[Ref(t):Vol II][Ref(t):Chap 6][Ref(t):Sec Pg 40]"), "{}", reveal(&d2));
}

#[test]
fn a_file_of_the_real_6_2_is_read() {
    // made in WordPerfect 6.2: page number 5 in capital roman numerals,
    // secondary page number 3 in small letters, chapter 2 and one more,
    // volume 7 in capital letters and one less, each shown in the text;
    // the format "ch [vol #] pg [scndy pg #][page #]" and a formatted
    // page number; Center Pages; Suppress header A and both watermarks;
    // 0.5" below headers, 0.3" above footers
    let d = crate::fmt_wp6::read(&std::fs::read("tests/data/formats/wp62_pagenum.wpd").unwrap()).unwrap();
    let r = reveal(&d);
    for want in [
        "[Pg Num:5][Pg Num Meth:Uppercase Roman]",
        "[Sec Pg Num Set:3][Sec Pg Num Meth:Lowercase Letters]",
        "[Chap Num Set:2]",
        "[Vol Num Set:7][Vol Num Meth:Uppercase Letters]",
        "[Pg Num Style:ch [vol #] pg [scndy pg #]^B]",
        "[Cntr Pgs:On]",
        "[Suppress:HA,WA,WB]",
        "[Header Sep:0.5\"]",
        "[Footer Sep:0.3\"]",
        "[Pg Num Disp][Sec Pg Num Disp][Chap Num Disp][Chap Num Inc][Vol Num Dec][Insert Pg Num:",
        "[Insert Pg Num:ch [vol #] pg [scndy pg #]^B]",
    ] {
        assert!(r.contains(want), "no {want} in {r}");
    }
    // what the real program showed on its screen: xVc2ch F pg cV
    let l = layout(&d, &MonoMetrics);
    let line: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
    assert_eq!(line, "xVc2ch F pg cV");
    // written again and read again: the same codes
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(!lost.iter().any(|x| x.contains("page") || x.contains("Center") || x.contains("header")), "{lost:?}");
    if let Ok(p) = std::env::var("BSW_G2B_OUT") {
        std::fs::write(p, &bytes).unwrap();
    }
    let d2 = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(reveal(&d2), r);
}

#[test]
fn a_5_1_file_names_what_it_cannot_keep() {
    let mut d = Document::from_text("x");
    d.els.splice(0..0, [num(2, NumOp::Set(3)), num(0, NumOp::Disp), f(Fmt::CenterPages(true)), f(Fmt::HfSep { footer: false, dist: 600 }), El::Code(Code::Suppress(crate::fmt::SUP_WM_A | 4))]);
    let (bytes, lost) = crate::wp5w::report(&d);
    let all = lost.join("; ");
    for want in ["chapter", "Center Pages", "distance between header", "Suppress for watermarks"] {
        assert!(all.contains(want), "{all}");
    }
    // the page number in the text stays (^B), Suppress keeps header A
    let back = crate::wp5::read(&bytes).unwrap();
    assert!(reveal(&back).contains("[Insert Pg Num:") && reveal(&back).contains("[Suppress:HA]"), "{}", reveal(&back));
}

// ------------------------------------------------------------- menus

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}
fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}
fn open(boxes: bool, k: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    if boxes {
        wp.settings.interface = "62".into();
    }
    keys(&mut wp, "some text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, k);
    wp
}
fn codes(wp: &Wp) -> String {
    reveal(&wp.ed_ref().doc)
}

#[test]
fn the_boxes_of_6_2() {
    let wp = open(true, "31");
    let s = screen(&wp);
    for w in ["Page Numbering", "1. Page Number Position...", "2. Page Number...", "3. Secondary Page Number...", "4. Chapter...", "5. Volume...", "6. Page Number Format", "[page #]", "7. Insert Formatted Page Number"] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    let wp = open(true, "314");
    let s = screen(&wp);
    for w in ["Set Chapter Number", "1. New Number", "2. Numbering Method", "3. Increment Number", "4. Decrement Number", "5. Display in Document"] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    // chapter 4 in capital roman numerals, shown in the text
    let mut wp = open(true, "3141iv");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "255y");
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("[Chap Num Set:4][Chap Num Meth:Uppercase Roman][Chap Num Disp]"), "{}\n{}", codes(&wp), screen(&wp));
    // page number: a new number in letters
    let mut wp = open(true, "3121c");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "22");
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("[Pg Num:3][Pg Num Meth:Lowercase Letters]"), "{}", codes(&wp));
    // the format, typed with the names of the numbers
    let mut wp = open(true, "316Vol [vol #] - [page #]");
    wp.input(Input::Func(F::Enter));
    assert!(codes(&wp).contains("[Pg Num Style:Vol [vol #] - ^B]"), "{}", codes(&wp));
    // Center Pages is 3 of Page Format; Suppress has the watermarks on 5 and 6
    let wp = open(true, "33y");
    assert!(codes(&wp).contains("[Cntr Pgs:On]"), "{}\n{}", codes(&wp), screen(&wp));
    let wp = open(true, "39");
    let s = screen(&wp);
    assert!(s.contains("5. Watermark A") && s.contains("6. Watermark B"), "{s}");
    let mut wp = open(true, "395y");
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("[Suppress:WA]"), "{}", codes(&wp));
    // Header/Footer/Watermark: the room below headers
    let wp = open(true, "5");
    let s = screen(&wp);
    assert!(s.contains("Space Below Header") && s.contains("Space Above Footer") && s.contains("0.16"), "{s}");
    let mut wp = open(true, "5130.5");
    wp.input(Input::Func(F::Enter));
    assert!(codes(&wp).contains("[Header Sep:0.5\"]"), "{}", codes(&wp));
}

#[test]
fn the_5_1_menus_have_them_as_extras() {
    let wp = open(false, "26");
    let s = screen(&wp);
    for w in ["Format: Page Numbering", "1 - New Page Number", "2 - Page Number Style", "3 - Insert Page Number", "4 - Page Number Position", "M - Numbering Method", "E - Secondary Page Number", "C - Chapter Number", "V - Volume Number"] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    let mut wp = open(false, "26v3y");
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("[Vol Num Inc]"), "{}\n{}", codes(&wp), screen(&wp));
    let wp = open(false, "2gy");
    assert!(codes(&wp).contains("[Cntr Pgs:On]"), "{}", codes(&wp));
    let mut wp = open(false, "2t20.4");
    wp.input(Input::Func(F::Enter));
    assert!(codes(&wp).contains("[Footer Sep:0.4\"]"), "{}\n{}", codes(&wp), screen(&wp));
    // without the extras the 5.1 menus are what they were
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "26");
    let s = screen(&wp);
    crate::dlg::set_extras(true);
    assert!(!s.contains("Chapter") && !s.contains("Volume") && s.contains("4 - Page Number Position"), "{s}");
}
