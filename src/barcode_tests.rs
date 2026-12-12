//! POSTNET bar code and the Envelope options: the code, its layout and
//! drawing, .docx, the menus of both interfaces, the envelope.

use crate::doc::*;
use crate::envelope::{page_els, Env};
use crate::fmt::{Adv, Fmt};
use crate::keys::{Func as F, Input};
use crate::layout::{layout, MonoMetrics};
use crate::ui::Wp;

fn c(f: Fmt) -> El {
    El::Code(Code::Fmt(f))
}

fn bar(d: &str) -> El {
    c(Fmt::BarCode(d.into()))
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { El::Code(Code::HRt) } else { El::Ch(ch) }).collect()
}

/// Letter paper, 1" margins, left justified.
fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    (d.init.page_width, d.init.page_height, d.init.justify) = (10200, 13200, Justify::Left);
    (d.init.left, d.init.right, d.init.top, d.init.bottom) = (1200, 1200, 1200, 1200);
    d.els = els;
    d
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

/// The bars of the page model as `|` (tall) and `.` (short).
fn bars_of(p: &crate::page::Page) -> String {
    p.rules.iter().filter(|r| r.2 == crate::barcode::BAR_W).map(|r| if r.3 == crate::barcode::TALL { '|' } else { '.' }).collect()
}

#[test]
fn reveal_name_and_stream() {
    let f = Fmt::BarCode("123456789".into());
    assert_eq!(f.reveal(), "[Bar Code:123456789]");
    assert_eq!(Fmt::BarCode("12345".into()).reveal(), "[Bar Code:12345]");
    assert_eq!(Fmt::BarCode("12345678901".into()).reveal(), "[Bar Code:12345678901]");
    assert_eq!(Fmt::from_stream(&f.to_stream()), Some(f.clone()));
    let code = Code::Fmt(f);
    assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&code)), Some(code.clone()));
    assert_eq!(crate::reveal::code_text(&code), "[Bar Code:123456789]");
    // a code that takes room: several may stand in one document
    assert!(Fmt::BarCode("12345".into()).occupies_space());
    assert!(!Fmt::BarCode("12345".into()).same_kind(&Fmt::BarCode("54321".into())));
}

#[test]
fn the_code_takes_its_width_and_prints_its_bars() {
    let d = doc([text("a"), vec![bar("12345")], text("b\nnext")].concat());
    let l = layout(&d, &MonoMetrics);
    let ln = &l.lines[0];
    // the room of the bars, and blank cells on the screen (1.47": 15 columns of 0.1")
    assert_eq!(ln.caret_of(2).1 - ln.caret_of(1).1, crate::barcode::width("12345"));
    assert_eq!(ln.cells.iter().filter(|x| x.el == 1).count(), 15);
    assert!(ln.cells.iter().filter(|x| x.el == 1).all(|x| x.ch == '\u{a0}'));
    // the line is as tall as the bars
    assert!(ln.height >= crate::barcode::TALL && ln.height > l.lines[1].height, "{} {}", ln.height, l.lines[1].height);
    // the page: the bars from where the code is, on the baseline of the line
    let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
    let p = &pages[0];
    assert_eq!(bars_of(p), "|...||..|.|..||..|..|.|.|..|.|.|");
    let x0 = ln.caret_of(1).1;
    let base = p.runs.iter().find(|r| r.text.first() == Some(&'b')).unwrap().y;
    assert_eq!(p.rules[0], (x0, base - crate::barcode::TALL, crate::barcode::BAR_W, crate::barcode::TALL));
    assert_eq!(p.rules[1], (x0 + crate::barcode::PITCH, base - crate::barcode::SHORT, crate::barcode::BAR_W, crate::barcode::SHORT));
    // the bars stay below the top of their line
    assert!(base - crate::barcode::TALL >= ln.y, "{base} {}", ln.y);
    // no text is printed for the code
    assert!(p.runs.iter().all(|r| !r.text.contains(&'\u{a0}')));
}

#[test]
fn docx_round_trip_and_the_barcode_field() {
    let d = doc([text("To "), vec![bar("123456789")], text(" here")].concat());
    // our own file: the private stream
    let bytes = crate::docx::write_docx(&d).unwrap();
    assert_eq!(crate::docx::read_docx(&bytes).unwrap().els, d.els);
    // what Word gets: the field, the digits as its result; read back from it alone
    let (xml, f) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains(" BARCODE \"12345-6789\" \\u "), "{xml}");
    assert!(xml.contains("<w:t>12345-6789</w:t>"), "{xml}");
    assert!(f.els.contains(&bar("123456789")), "{:?}", f.els);
    let t: String = f.els.iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).collect();
    assert_eq!(t, "To  here");
    // a field of Word: simple, with a whole address; and not a POSTNET code
    let w = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    let xml = format!("<w:document {w}><w:body><w:p><w:fldSimple w:instr=\" BARCODE &quot;54321&quot; \\u \"><w:r><w:t>54321</w:t></w:r></w:fldSimple></w:p><w:p><w:fldSimple w:instr=\" BARCODE &quot;5\\n Oldtown NY 13579-2468&quot; \\u \"><w:r><w:t>x</w:t></w:r></w:fldSimple></w:p><w:p><w:fldSimple w:instr=\" BARCODE &quot;ABC&quot; \\t CODE39 \"><w:r><w:t>ABC</w:t></w:r></w:fldSimple></w:p></w:body></w:document>");
    let r = crate::docx::parse_document_xml(&xml, None);
    assert!(r.els.contains(&bar("54321")) && r.els.contains(&bar("135792468")), "{:?}", r.els);
    let t: String = r.els.iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).collect();
    assert_eq!(t, "ABC");
}

#[test]
fn a_wp5_file_names_the_loss() {
    let d = doc([text("a"), vec![bar("12345")], text("b")].concat());
    let (bytes, lost) = crate::wp5w::report(&d);
    assert!(lost.join("; ").contains("POSTNET bar codes"), "{lost:?}");
    let b = crate::wp5::read(&bytes).unwrap();
    assert!(!b.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::BarCode(_))))));
    // (a 6.x file keeps it: dropcap_tests.rs)
    let (_, lost) = crate::fmt_wp6w::report(&d);
    assert!(!lost.join("; ").contains("bar code"), "{lost:?}");
}

#[test]
fn the_other_format_box_of_6_2_inserts_the_code() {
    let mut wp = open(true, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "7");
    assert!(screen(&wp).contains("8. Bar Code..."), "{}", screen(&wp));
    keys(&mut wp, "8");
    assert!(screen(&wp).contains("POSTNET Bar Code"), "{}", screen(&wp));
    // too few digits: nothing
    keys(&mut wp, "1234\n");
    assert!(!fmts(&wp).iter().any(|f| matches!(f, Fmt::BarCode(_))));
    wp.input(Input::Func(F::Exit));
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "78");
    keys(&mut wp, "12345-6789\n");
    assert!(fmts(&wp).contains(&Fmt::BarCode("123456789".into())), "{:?}", fmts(&wp));
    // a double click on the code changes it
    wp.input(Input::Func(F::Exit));
    let k = wp.ed_ref().doc.els.iter().position(|e| *e == bar("123456789")).unwrap();
    wp.edit_code_at(k);
    assert!(screen(&wp).contains("12345-6789"), "{}", screen(&wp));
    keys(&mut wp, "54321\n");
    let n = fmts(&wp).iter().filter(|f| matches!(f, Fmt::BarCode(_))).count();
    crate::dlg::set(false);
    assert_eq!(n, 1);
    assert_eq!(wp.ed_ref().doc.els[k], bar("54321"));
}

#[test]
fn the_5_1_menu_has_it_as_an_extra() {
    let mut wp = open(false, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("Bar Code"), "{}", screen(&wp));
    keys(&mut wp, "r12345\n");
    assert!(fmts(&wp).contains(&Fmt::BarCode("12345".into())), "{:?}", fmts(&wp));
    // with the extras hidden: the menu of 5.1
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "4");
    let s = screen(&wp);
    crate::dlg::set_extras(true);
    assert!(!s.contains("Bar Code"), "{s}");
}

// ------------------------------------------------------------ envelope

const LETTER: &str = "Ms Ada Example\n4 Mill Lane\nOldtown, NY 12345-6789\n\nDear Ms Example,\n\nThank you for your letter of last week, which reached us on Monday and which we read with interest.\n";

/// The page the envelope added (from its [HPg]).
fn envelope_of(wp: &Wp) -> Vec<El> {
    let els = &wp.ed_ref().doc.els;
    let k = els.iter().rposition(|e| *e == El::Code(Code::HPg)).expect("an envelope");
    els[k..].to_vec()
}

fn margins(els: &[El]) -> Vec<i32> {
    els.iter().filter_map(|e| if let El::Code(Code::LRMargin { left, .. }) = e { Some(*left) } else { None }).collect()
}

#[test]
fn the_envelope_page_with_a_bar_code_and_positions() {
    let mut env = Env::new(11400, 4950);
    env.bar = Some("123456789".into());
    let els = page_els(&env, "Sender\nStreet 1", "Ms Ada Example\n4 Mill Lane");
    // the bar code on its own line right above the mailing address
    let k = els.iter().position(|e| *e == bar("123456789")).unwrap();
    assert_eq!(els[k + 1], El::Code(Code::HRt));
    assert_eq!(els[k + 2], El::Ch('M'));
    assert_eq!(margins(&els), [300, 4560]);
    assert!(!els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::Adv(..))))));
    // positions of one's own: margins for the return address, an advance to the line of the mailing address
    env.ret = (1200, 600);
    env.mail = (6000, 3000);
    env.bar = None;
    let els = page_els(&env, "Sender", "Ada Example\nOldtown");
    assert_eq!(margins(&els), [1200, 6000]);
    assert!(els.contains(&El::Code(Code::TBMargin { top: 600, bottom: 300 })));
    assert!(els.contains(&c(Fmt::Adv(Adv::ToLine, 3000))));
    // printed there
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
    let p = pages.last().unwrap();
    assert_eq!((p.width, p.height), (11400, 4950));
    let run = |ch: char| p.runs.iter().find(|r| r.text.first() == Some(&ch)).unwrap().clone();
    let (s, a) = (run('S'), run('A'));
    assert_eq!(s.x, 1200);
    assert!((600..900).contains(&s.y), "{}", s.y);
    assert_eq!(a.x, 6000);
    assert!((3000..3300).contains(&a.y), "{}", a.y);
}

#[test]
fn the_envelope_box_of_6_2_makes_the_bar_code_from_the_address() {
    let mut wp = open(true, LETTER);
    wp.settings.envelope_bar = 0;
    crate::envelope::menu(&mut wp);
    let s = screen(&wp);
    for want in ["Envelope", "Envelope Size", "Omit Return Address", "Save Return Address as Default", "Mailing Address", "POSTNET Bar Code", "Setup"] {
        assert!(s.contains(want), "no {want} in\n{s}");
    }
    keys(&mut wp, "i");
    crate::dlg::set(false);
    let env = envelope_of(&wp);
    let k = env.iter().position(|e| *e == bar("123456789")).unwrap_or_else(|| panic!("{env:?}"));
    assert_eq!(env[k + 2], El::Ch('M'));
}

#[test]
fn the_envelope_box_omits_the_return_address_and_takes_a_typed_bar_code() {
    let mut wp = open(true, LETTER);
    wp.settings.envelope_bar = 1;
    wp.settings.envelope_return = "Sender Name|1 Sender Street".into();
    crate::envelope::menu(&mut wp);
    keys(&mut wp, "o");
    keys(&mut wp, "y");
    keys(&mut wp, "b54321\n");
    assert!(screen(&wp).contains("54321"), "{}", screen(&wp));
    keys(&mut wp, "i");
    crate::dlg::set(false);
    let env = envelope_of(&wp);
    let t: String = env.iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).collect();
    assert!(!t.contains("Sender") && t.starts_with("Ms Ada Example"), "{t}");
    assert!(env.contains(&bar("54321")));
}

#[test]
fn the_envelope_box_sets_positions_and_a_size_of_ones_own() {
    let mut wp = open(true, LETTER);
    wp.settings.envelope_bar = 2;
    wp.settings.envelope_sizes.clear();
    crate::envelope::menu(&mut wp);
    // no bar code with Bar Code None in Setup
    assert!(!screen(&wp).contains("POSTNET"), "{}", screen(&wp));
    // Setup (Shift-F1), Create...: name, width, height
    wp.input(Input::Func(F::Setup));
    keys(&mut wp, "c");
    keys(&mut wp, "Card\n5\n3.5\n");
    assert!(wp.settings.envelope_sizes.contains("Card;6000;4200"), "{}", wp.settings.envelope_sizes);
    // Setup, Address Positions...: the return and the mailing address
    assert!(screen(&wp).contains("Address Positions..."), "{}", screen(&wp));
    keys(&mut wp, "a");
    keys(&mut wp, "r1\n0.5\n");
    keys(&mut wp, "m2.5\n2\n");
    // (F7: back to Setup; F7: its OK, back to the box)
    wp.input(Input::Func(F::Exit));
    assert!(screen(&wp).contains("Envelope Setup"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    keys(&mut wp, "i");
    crate::dlg::set(false);
    let env = envelope_of(&wp);
    assert!(env.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::Paper(p))) if p.w == 6000 && p.h == 4200)), "{env:?}");
    assert_eq!(margins(&env), [1200, 3000]);
    assert!(env.contains(&El::Code(Code::TBMargin { top: 600, bottom: 360 })));
    assert!(env.contains(&c(Fmt::Adv(Adv::ToLine, 2400))), "{env:?}");
    assert!(!env.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::BarCode(_))))));
}

#[test]
fn the_5_1_envelope_keeps_its_steps_and_has_the_box_as_an_extra() {
    // as before: a size, the return address, the mailing address
    let mut wp = open(false, LETTER);
    wp.settings.envelope_bar = 1;
    crate::envelope::menu(&mut wp);
    let s = screen(&wp);
    assert!(s.contains("Envelope size:") && s.contains("Options"), "{s}");
    wp.input(Input::Char('1'));
    wp.input(Input::Func(F::Exit));
    wp.input(Input::Func(F::Exit));
    let env = envelope_of(&wp);
    assert!(env.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::Paper(p))) if p.w == 11400)));
    assert!(!env.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::BarCode(_))))));
    // the last choice: the Envelope box
    let mut wp = open(false, LETTER);
    wp.settings.envelope_bar = 0;
    wp.settings.envelope_sizes.clear();
    crate::envelope::menu(&mut wp);
    let n = crate::envelope::sizes(&wp).len();
    keys(&mut wp, &format!("{}", n + 1));
    assert!(screen(&wp).contains("POSTNET Bar Code"), "{}", screen(&wp));
    keys(&mut wp, "i");
    assert!(envelope_of(&wp).contains(&bar("123456789")));
    // with the extras hidden: the sizes alone
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    crate::envelope::menu(&mut wp);
    let s = screen(&wp);
    crate::dlg::set_extras(true);
    assert!(s.contains("Envelope size:") && !s.contains("Options"), "{s}");
}

/// A second advance to a line on one page starts from where the first
/// advance left the text, not from where the line would stand without it.
#[test]
fn a_second_advance_to_line_counts_the_first() {
    let d = doc([vec![c(Fmt::Adv(Adv::ToLine, 3000))], text("A\n"), vec![c(Fmt::Adv(Adv::ToLine, 6000))], text("B\n"), vec![c(Fmt::Adv(Adv::Down, 1200)), c(Fmt::Adv(Adv::ToLine, 9000))], text("C")].concat());
    let l = layout(&d, &MonoMetrics);
    let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
    let y = |ch: char| pages[0].runs.iter().find(|r| r.text.first() == Some(&ch)).unwrap().y;
    let first = y('A') - 3000;
    assert!((0..300).contains(&first), "{}", y('A'));
    assert_eq!((y('B') - 6000, y('C') - 9000), (first, first));
}
