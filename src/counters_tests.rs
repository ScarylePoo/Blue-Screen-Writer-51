//! Counters and Insert Filename: the codes, what they show in every view,
//! the box numbers, the file formats, the menus of both interfaces.

use crate::counters::{CountOp, CounterDef};
use crate::doc::*;
use crate::fmt::Fmt;
use crate::keys::{Func as F, Input};
use crate::layout::{layout, MonoMetrics};
use crate::ui::Wp;

fn c(f: Fmt) -> El {
    El::Code(Code::Fmt(f))
}

fn cnt(name: &str, level: u8, op: CountOp) -> El {
    c(Fmt::Counter { name: name.into(), level, op })
}

fn file(path: bool) -> El {
    c(Fmt::FileName { path })
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { El::Code(Code::HRt) } else { El::Ch(ch) }).collect()
}

fn fig() -> El {
    El::Code(Code::GBox(Box::new(crate::gfx::GBox::new(crate::gfx::BoxKind::Figure))))
}

/// Letter paper, 1" margins, left justified, a file name.
fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    (d.init.page_width, d.init.page_height, d.init.justify) = (10200, 13200, Justify::Left);
    (d.init.left, d.init.right, d.init.top, d.init.bottom) = (1200, 1200, 1200, 1200);
    d.file_path = "C:\\WORK\\LETTER.WPD".into();
    d.opts.counters.push(CounterDef { name: "Step".into(), methods: vec![0, 4] });
    d.els = els;
    d
}

fn chars(els: &[El]) -> String {
    els.iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).collect()
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|x| x.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        match ch {
            '\n' => wp.input(Input::Func(F::Enter)),
            ch => wp.input(Input::Char(ch)),
        };
    }
}

fn open(boxes: bool, typed: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    if boxes {
        wp.settings.interface = "62".into();
    }
    keys(&mut wp, typed);
    wp
}

fn fmts(wp: &Wp) -> Vec<Fmt> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Fmt(f)) = e { Some(f.clone()) } else { None }).collect()
}

/// The text of the laid-out lines.
fn lines(d: &Document) -> Vec<String> {
    layout(d, &MonoMetrics).lines.iter().map(|l| l.cells.iter().map(|x| x.ch).collect()).collect()
}

/// All text printed on the first page, run after run.
fn printed(d: &Document) -> String {
    let l = layout(d, &MonoMetrics);
    let pages = crate::page::build_pages(d, &l, &MonoMetrics);
    pages[0].runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join("|")
}

#[test]
fn counter_reveal_names_and_stream() {
    let all = [
        (cnt("Step", 2, CountOp::Set(9)), "[Count Set:Step;Start Lev 2;9]"),
        (cnt("Step", 1, CountOp::Inc), "[Count Inc:Step;Lev 1]"),
        (cnt("Step", 2, CountOp::Dec), "[Count Dec:Step;Lev 2]"),
        (cnt("Figure Box", 1, CountOp::Disp), "[Count Disp:Figure Box;Lev 1]"),
        (cnt("Step", 1, CountOp::Method(2)), "[Count Meth:Step;Lev 1;Uppercase Letters]"),
        (file(false), "[Filename]"),
        (file(true), "[Filename;Path]"),
    ];
    for (e, name) in all {
        let El::Code(code) = e else { unreachable!() };
        assert_eq!(crate::reveal::code_text(&code), name);
        assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&code)), Some(code.clone()));
    }
    // a shown counter and a file name take room; several stand in one document
    let f = |e: El| if let El::Code(Code::Fmt(f)) = e { f } else { unreachable!() };
    assert!(f(cnt("a", 1, CountOp::Disp)).occupies_space() && f(file(true)).occupies_space());
    assert!(!f(cnt("a", 1, CountOp::Inc)).occupies_space());
    assert!(!f(cnt("a", 1, CountOp::Set(1))).same_kind(&f(cnt("a", 1, CountOp::Set(2)))));
    assert!(!f(file(false)).same_kind(&f(file(false))));
}

#[test]
fn counter_and_file_name_in_lines_pages_and_headers() {
    // raised three times before it shows: 1 + 3; the second level in upper roman
    let hdr = El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: [text("Hd "), vec![cnt("Step", 1, CountOp::Disp), El::Ch(' '), file(false)]].concat() });
    let d = doc([
        vec![cnt("Step", 1, CountOp::Inc), cnt("Step", 1, CountOp::Inc), hdr, cnt("Step", 1, CountOp::Inc)],
        text("No "),
        vec![cnt("Step", 1, CountOp::Disp), El::Ch('.'), cnt("Step", 2, CountOp::Set(4)), cnt("Step", 2, CountOp::Disp)],
        text(" in "),
        vec![file(true)],
    ]
    .concat());
    assert_eq!(lines(&d)[0], "No 4.IV in C:\\WORK\\LETTER.WPD");
    // print, PDF, Page Mode: the page model; the header with the value where it stands
    let p = printed(&d);
    assert!(p.contains('4') && p.contains("IV") && p.contains("C:\\WORK\\LETTER.WPD"), "{p}");
    assert!(p.contains("Hd 3 LETTER.WPD"), "{p}");
    // a long name wraps like typed text
    let mut d = doc([text(&"word ".repeat(12)), vec![file(true)]].concat());
    d.file_path = format!("C:\\{}\\X.WPD", "LONGFOLDER".repeat(3));
    let ls = lines(&d);
    assert_eq!(ls.len(), 2, "{ls:?}");
    assert!(ls[1].starts_with("C:\\LONGFOLDER"), "{ls:?}");
}

#[test]
fn system_counters_are_the_box_numbers() {
    let d = doc(vec![
        fig(),
        cnt("Figure Box", 1, CountOp::Set(5)),
        fig(),
        cnt("Figure Box", 1, CountOp::Inc),
        fig(),
        cnt("Figure Box", 1, CountOp::Disp),
        cnt("Table Box", 1, CountOp::Disp),
        cnt("Figure Box", 1, CountOp::Dec),
        cnt("Figure Box", 1, CountOp::Dec),
        fig(),
    ]);
    let l = layout(&d, &MonoMetrics);
    assert_eq!(l.boxes.iter().map(|b| b.num.clone()).collect::<Vec<_>>(), ["1", "5", "7", "6"]);
    let nums: Vec<String> = crate::gfx::boxes_of(&d, crate::gfx::BoxKind::Figure).into_iter().map(|x| x.1).collect();
    assert_eq!(nums, ["1", "5", "7", "6"]);
    // shown: the number the next box gets
    let s = crate::counters::shown(&d, &d.els);
    assert_eq!((s[&5].as_str(), s[&6].as_str()), ("8", "1"));
}

#[test]
fn counter_docx_round_trip_and_the_filename_field() {
    let d = doc([text("a"), vec![cnt("Step", 1, CountOp::Set(3)), cnt("Step", 1, CountOp::Disp)], text(" "), vec![file(false), file(true)]].concat());
    // our own file: the private stream, the definitions with the options
    let bytes = crate::docx::write_docx(&d).unwrap();
    let back = crate::docx::read_docx(&bytes).unwrap();
    assert_eq!(back.els, d.els);
    assert_eq!(back.opts.counters, d.opts.counters);
    // what Word gets: the number as text, FILENAME fields with their result
    let (xml, f) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains("<w:instrText xml:space=\"preserve\"> FILENAME </w:instrText>") && xml.contains(" FILENAME \\p "), "{xml}");
    assert!(xml.contains(">LETTER.WPD</w:t>") && xml.contains(">C:\\WORK\\LETTER.WPD</w:t>"), "{xml}");
    assert!(f.els.contains(&file(false)) && f.els.contains(&file(true)), "{:?}", f.els);
    assert_eq!(chars(&f.els), "a3 ");
    // a simple field of Word
    let w = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    let xml = format!("<w:document {w}><w:body><w:p><w:r><w:t>x</w:t></w:r><w:fldSimple w:instr=\" FILENAME \\p \\* MERGEFORMAT \"><w:r><w:t>C:\\a.docx</w:t></w:r></w:fldSimple></w:p></w:body></w:document>");
    let r = crate::docx::parse_document_xml(&xml, None);
    assert!(r.els.contains(&file(true)), "{:?}", r.els);
    assert_eq!(chars(&r.els), "x");
}

#[test]
fn counter_wp5_and_wpd_keep_the_text_and_name_the_losses() {
    let d = doc([text("a"), vec![cnt("Step", 1, CountOp::Inc), cnt("Step", 1, CountOp::Disp)], text("b"), vec![file(false)]].concat());
    let (bytes, lost) = crate::wp5w::report(&d);
    let l = lost.join("; ");
    assert!(l.contains("counters (written as the numbers they show)") && l.contains("counter settings") && l.contains("file name codes"), "{l}");
    let b = crate::wp5::read(&bytes).unwrap();
    assert_eq!(chars(&b.els), "a2bLETTER.WPD");
    // a 6.x file keeps the codes (dropcap_tests.rs has the bytes of the real program)
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    let b = crate::fmt_wp6::read(&bytes).unwrap();
    assert!(b.els.contains(&cnt("Step", 1, CountOp::Inc)) && b.els.contains(&cnt("Step", 1, CountOp::Disp)) && b.els.contains(&file(false)), "{:?}", b.els);
    assert_eq!(chars(&b.els), "ab");
    // RTF: the number as text, the file name a field; ODT and plain text: the text
    let r = crate::export::to_rtf(&d);
    assert!(r.contains("a2b") && r.contains("{\\field{\\*\\fldinst{FILENAME}}{\\fldrslt{LETTER.WPD}}}"), "{r}");
    let t = String::from_utf8_lossy(&crate::export::to_text(&d, crate::export::TextEnc::Utf8).0).to_string();
    assert!(t.contains("a2bLETTER.WPD"), "{t}");
    assert!(crate::odt::write_fodt(&d).contains("a2bLETTER.WPD"));
}

#[test]
fn counter_boxes_of_6_2_and_the_5_1_extras() {
    // Format, 6 Character, 4 Counters
    let mut wp = open(true, "x");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "6");
    assert!(screen(&wp).contains("4. Counters..."), "{}", screen(&wp));
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("Counters") && screen(&wp).contains("Increment & Display F8"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    while !wp.screens.is_empty() {
        wp.input(Input::Func(F::Cancel));
    }
    // Format, 7 Other, 5 Insert Filename, 2 path and name
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "7");
    assert!(screen(&wp).contains("5. Insert Filename..."), "{}", screen(&wp));
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("Insert Path and Filename"), "{}", screen(&wp));
    keys(&mut wp, "2");
    crate::dlg::set(false);
    assert!(fmts(&wp).contains(&Fmt::FileName { path: true }), "{:?}", fmts(&wp));
    // 5.1: Format: Other has them as extras
    let mut wp = open(false, "x");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "4f1");
    assert!(fmts(&wp).contains(&Fmt::FileName { path: false }), "{:?}", fmts(&wp));
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "4");
    let s = screen(&wp);
    crate::dlg::set_extras(true);
    assert!(!s.contains("Counters") && !s.contains("Insert Filename"), "{s}");
}

#[test]
fn counter_double_click_opens_the_screens() {
    let mut wp = open(false, "");
    wp.ed().doc.opts.counters.push(CounterDef { name: "Step".into(), methods: vec![0, 1] });
    wp.ed().insert_els(&[cnt("Step", 2, CountOp::Inc), file(false)]);
    wp.after_edit();
    wp.edit_code_at(0);
    let s = screen(&wp);
    assert!(s.contains("Counters") && s.contains("Level 2"), "{s}");
    wp.input(Input::Func(F::Cancel));
    wp.edit_code_at(1);
    assert!(screen(&wp).contains("Insert Filename"), "{}", screen(&wp));
}

#[test]
fn counter_file_path_follows_open_and_save_as() {
    let dir = std::env::temp_dir().join("bsw51_counters_test");
    let _ = std::fs::create_dir_all(&dir);
    let (a, b) = (dir.join("first.docx"), dir.join("second.docx"));
    let mut wp = open(false, "x");
    assert_eq!(wp.ed_ref().doc.file_path, "");
    wp.ed().insert_code(Code::Fmt(Fmt::FileName { path: false }));
    wp.after_edit();
    wp.do_save(&a);
    assert_eq!(wp.ed_ref().doc.file_path, a.display().to_string());
    assert!(wp.ed_ref().layout.lines[0].cells.iter().map(|x| x.ch).collect::<String>().contains("first.docx"));
    wp.do_save(&b);
    assert_eq!(wp.ed_ref().doc.file_path, b.display().to_string());
    assert!(wp.ed_ref().layout.lines[0].cells.iter().map(|x| x.ch).collect::<String>().contains("second.docx"));
    // opened: the name it was opened from
    let mut wp = open(false, "");
    wp.retrieve(&a);
    assert_eq!(wp.ed_ref().doc.file_path, a.display().to_string());
    assert!(wp.ed_ref().layout.lines[0].cells.iter().map(|x| x.ch).collect::<String>().contains("first.docx"));
    let _ = std::fs::remove_dir_all(&dir);
}
