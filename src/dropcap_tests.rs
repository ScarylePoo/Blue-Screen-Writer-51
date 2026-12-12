//! The Drop Cap options of 6.x (`[Drop Cap Def]`): layout, the page, the
//! menus of both interfaces, .docx / RTF / ODT; and the 6.x file of the
//! drop cap, of the POSTNET bar code, of the counter codes and of the
//! file name code, with bytes of the real program.

use crate::doc::*;
use crate::extras::{drop_cap_of, drop_opt_at, set_drop_opt};
use crate::fmt::{DropOpt, Fmt};
use crate::keys::{Func as F, Input};
use crate::layout::{layout, MonoMetrics};
use crate::ui::Wp;

fn c(f: Fmt) -> El {
    El::Code(Code::Fmt(f))
}

fn def(o: DropOpt) -> El {
    c(Fmt::DropCapOpt(Box::new(o)))
}

fn cap(lines: u8, margin: bool) -> El {
    c(Fmt::DropCap { lines, margin })
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { El::Code(Code::HRt) } else { El::Ch(ch) }).collect()
}

fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    (d.init.page_width, d.init.page_height, d.init.justify) = (10200, 13200, Justify::Left);
    (d.init.left, d.init.right, d.init.top, d.init.bottom) = (1200, 1200, 1200, 1200);
    d.els = els;
    d
}

/// With `BSW51_WPD_OUT` set to a folder: the file is kept there, to be
/// opened in the real program (test-out/g2/rv8.sh).
fn keep(name: &str, bytes: &[u8]) {
    if let Ok(dir) = std::env::var("BSW51_WPD_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(name), bytes);
    }
}

fn rc(els: &[El]) -> String {
    els.iter()
        .map(|e| match e {
            El::Ch(ch) => ch.to_string(),
            El::Code(Code::HRt) => "/".into(),
            El::Code(code) => crate::reveal::code_text(code),
        })
        .collect()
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

fn open(boxes: bool, d: Document) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    wp.ed().doc = d;
    wp.ed().relayout();
    wp
}

fn long() -> String {
    "Once upon a time there was a paragraph long enough to fill three lines of the page, so that the text beside the cap can be seen to step back to the margin when the cap has ended, as it should do.".into()
}

#[test]
fn drop_cap_def_names_and_stream() {
    let o = DropOpt { chars: 2, font: "Arial".into(), attrs: AttrSet(Attr::Bold.bit() | Attr::Italic.bit()), pct: 50, wrap: false, shift: 0 };
    let f = Fmt::DropCapOpt(Box::new(o.clone()));
    assert_eq!(f.reveal(), "[Drop Cap Def:2 Chars;Arial;BOLD;ITALC;50% in Margin;No Wrap]");
    assert_eq!(Fmt::DropCapOpt(Box::new(DropOpt { chars: 0, ..Default::default() })).reveal(), "[Drop Cap Def:First Word]");
    assert_eq!(Fmt::DropCapOpt(Box::default()).reveal(), "[Drop Cap Def:Default]");
    assert_eq!(Fmt::from_stream(&f.to_stream()), Some(f.clone()));
    // a new definition right behind one takes its place
    assert!(f.same_kind(&Fmt::DropCapOpt(Box::default())));
    // how many characters are dropped
    assert_eq!(o.count("Once upon".chars()), 2);
    assert_eq!(DropOpt { chars: 0, ..Default::default() }.count("Once upon".chars()), 4);
    assert_eq!(DropOpt::default().count("Once".chars()), 1);
    let els = [vec![def(o.clone()), cap(3, false)], text("On\nce")].concat();
    assert_eq!(DropOpt::before(&els, 1), o);
    assert_eq!(DropOpt { chars: 9, ..Default::default() }.span(&els, 2), 2, "only what the paragraph has before a code or its end");
}

#[test]
fn drop_cap_def_in_the_layout_and_on_the_page() {
    let m = MonoMetrics;
    let lay = |els: Vec<El>| {
        let d = doc(els);
        let l = layout(&d, &m);
        let pages = crate::page::build_pages(&d, &l, &m);
        (d, l, pages)
    };
    let x_of = |l: &crate::layout::Layout, li: usize, el: usize| l.lines[li].caret_of(el).1;
    // one letter (as before): the text of lines 1 to 3 starts right of it
    let (_, l, p) = lay([vec![cap(3, false)], text(&long())].concat());
    let one = x_of(&l, 0, 2) - 1200;
    assert!(one > 120, "{one}");
    assert_eq!(x_of(&l, 1, l.lines[1].start), 1200 + one);
    assert_eq!(x_of(&l, 3, l.lines[3].start), 1200);
    let big = p[0].runs.iter().find(|r| r.size_cpt > 2000).unwrap();
    assert_eq!((big.text.clone(), big.x), (vec!['O'], 1200));
    // the first word: four letters in one run, the text behind them
    let (_, l, p) = lay([vec![def(DropOpt { chars: 0, ..Default::default() }), cap(3, false)], text(&long())].concat());
    let word = x_of(&l, 0, 6) - 1200;
    assert!(word > 3 * one, "{word} {one}");
    assert_eq!(x_of(&l, 1, l.lines[1].start), 1200 + word);
    let big = p[0].runs.iter().find(|r| r.size_cpt > 2000).unwrap();
    assert_eq!((big.text.iter().collect::<String>(), big.x, big.els.clone()), ("Once".to_string(), 1200, vec![2, 3, 4, 5]));
    let rest: String = p[0].runs.iter().filter(|r| r.size_cpt < 2000).flat_map(|r| r.text.iter()).collect();
    assert!(rest.starts_with(" upon a time"), "{rest}");
    // two letters, half of them in the margin: half the room in the text
    let (_, l, p) = lay([vec![def(DropOpt { chars: 2, pct: 50, ..Default::default() }), cap(3, false)], text(&long())].concat());
    let two = x_of(&l, 0, 4) - 1200;
    let big = p[0].runs.iter().find(|r| r.size_cpt > 2000).unwrap();
    assert_eq!(big.text, vec!['O', 'n']);
    assert!(big.x < 1200 && (1200 - big.x - two).abs() <= 2, "{} {two}", big.x);
    // no wrap: the cap stands at the margin and the text runs through it
    let (_, l, p) = lay([vec![def(DropOpt { wrap: false, ..Default::default() }), cap(3, false)], text(&long())].concat());
    assert_eq!((x_of(&l, 0, 3), x_of(&l, 1, l.lines[1].start)), (1200, 1200));
    assert_eq!(p[0].runs.iter().find(|r| r.size_cpt > 2000).unwrap().x, 1200);
    // font and attributes of the cap alone
    let (_, _, p) = lay([vec![def(DropOpt { font: "Arial".into(), attrs: AttrSet(Attr::Bold.bit()), ..Default::default() }), cap(2, false)], text(&long())].concat());
    let big = p[0].runs.iter().find(|r| r.size_cpt > 1500).unwrap();
    assert!(big.font == "Arial" && big.attrs.has(Attr::Bold), "{} {:?}", big.font, big.attrs);
    assert!(p[0].runs.iter().filter(|r| r.size_cpt < 1500).all(|r| r.font != "Arial" && !r.attrs.has(Attr::Bold)));
    // the definition lasts until the next one; Default ends it
    let (_, _, p) = lay([vec![def(DropOpt { chars: 3, ..Default::default() }), cap(2, false)], text("First one\n"), vec![cap(2, false)], text("Second\n"), vec![def(DropOpt::default()), cap(2, false)], text("Third")].concat());
    let caps: Vec<String> = p[0].runs.iter().filter(|r| r.size_cpt > 1500).map(|r| r.text.iter().collect()).collect();
    assert_eq!(caps, ["Fir", "Sec", "T"]);
}

#[test]
fn drop_cap_options_in_the_menus_of_both_interfaces() {
    // 5.1: Ctrl-F8, 6 Other, 3 Drop Cap: 5 Edit, 6 Use Previous behind the four choices
    let mut wp = open(false, doc(text("First paragraph.\nSecond one.\nThird.")));
    wp.input(Input::Func(F::Font));
    keys(&mut wp, "63");
    let s = screen(&wp);
    assert!(s.contains("1 In Text; 2 In Margin; 3 Height in Lines: 3; 4 Off; 5 Edit;") && s.contains("6 Previous"), "{s}");
    keys(&mut wp, "5");
    let s = screen(&wp);
    for w in ["Edit Drop Cap Definition", "1 - Number of Characters To Drop", "2 - Drop First Word of Paragraph", "3 - Height in Lines", "4 - Move Into Margin (Percent)", "7 - Wrap Text Around Drop Cap", "F - Font", "B - Bold", "I - Italics"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    // the first word, 4 lines, 25 % in the margin, bold
    keys(&mut wp, "2y34\n425\nby");
    wp.input(Input::Func(F::Exit));
    assert_eq!(rc(&wp.ed_ref().doc.els), "[Drop Cap Def:First Word;BOLD;25% in Margin][Drop Cap:4]First paragraph./Second one./Third.");
    // 100 % is the cap in the margin
    wp.input(Input::Func(F::Font));
    keys(&mut wp, "635");
    keys(&mut wp, "4100\n");
    wp.input(Input::Func(F::Exit));
    assert_eq!(rc(&wp.ed_ref().doc.els), "[Drop Cap Def:First Word;BOLD][Drop Cap:4,Margin]First paragraph./Second one./Third.");
    // Use Previous in the third paragraph; a plain one in the second then
    // leaves the third as it is
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    wp.input(Input::Func(F::Font));
    keys(&mut wp, "636");
    assert_eq!(rc(&wp.ed_ref().doc.els), "[Drop Cap Def:First Word;BOLD][Drop Cap:4,Margin]First paragraph./Second one./[Drop Cap:4,Margin]Third.");
    let second = wp.ed_ref().doc.els.iter().position(|e| *e == El::Ch('S')).unwrap();
    wp.ed().cursor = second + 2;
    set_drop_opt(wp.ed(), 2, false, DropOpt::default());
    assert_eq!(rc(&wp.ed_ref().doc.els), "[Drop Cap Def:First Word;BOLD][Drop Cap:4,Margin]First paragraph./[Drop Cap Def:Default][Drop Cap:2]Second one./[Drop Cap Def:First Word;BOLD][Drop Cap:4,Margin]Third.");
    let k = drop_cap_of(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap().0;
    assert_eq!(drop_opt_at(&wp.ed_ref().doc, k), DropOpt::default());
    // the same options again: the definition of its own goes
    let end = wp.ed_ref().doc.els.len();
    wp.ed().cursor = end;
    set_drop_opt(wp.ed(), 4, true, DropOpt::default());
    assert!(rc(&wp.ed_ref().doc.els).ends_with("Second one./[Drop Cap:4,Margin]Third."), "{}", rc(&wp.ed_ref().doc.els));
    // a double click on the code opens the Drop Cap choices
    wp.edit_code_at(0);
    assert!(screen(&wp).contains("6 Previous"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));

    // 6.2: Shift-F8, 6 Character, 8 Drop Cap: the box, E Edit
    let mut wp = open(true, doc(text("First paragraph.")));
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "68");
    let s = screen(&wp);
    for w in ["═ Drop Cap ═", "1.", "In Text", "2.", "In Margin", "Edit", "Previous", "Off"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    keys(&mut wp, "e");
    let s = screen(&wp);
    for w in ["═ Edit Drop Cap Definition ═", "1. Number of Characters To Drop", "Drop First Word of Paragraph", "3. Height in Lines", "4. Move Into Margin (Percent)", "Wrap Text Around Drop Cap"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    keys(&mut wp, "13\n7n");
    wp.input(Input::Func(F::Exit));
    assert_eq!(rc(&wp.ed_ref().doc.els), "[Drop Cap Def:3 Chars;No Wrap][Drop Cap:3]First paragraph.");
    crate::dlg::set(false);
}

#[test]
fn drop_cap_options_in_docx_rtf_and_odt() {
    let o = DropOpt { chars: 0, font: "Arial".into(), attrs: AttrSet(Attr::Bold.bit()), pct: 0, wrap: false, shift: 0 };
    let d = doc([vec![def(o.clone()), cap(3, false)], text("Once upon a time\n"), vec![def(DropOpt::default()), cap(2, true)], text("Next one")].concat());
    // .docx: the word in the framed paragraph, in its font, bold, text through it
    let mut parts = crate::docx::Parts::default();
    let x = crate::docx::document_xml(&d, &mut parts);
    assert!(x.contains("<w:framePr w:dropCap=\"drop\" w:lines=\"3\" w:wrap=\"through\""), "{x}");
    let frame = &x[x.find("w:dropCap=\"drop\"").unwrap()..x.find("w:dropCap=\"margin\"").unwrap()];
    assert!(frame.contains("<w:t>Once</w:t>") && frame.contains("w:ascii=\"Arial\"") && frame.contains("<w:b/>"), "{frame}");
    assert!(frame.contains("> upon a time<") && !frame[frame.find("</w:p>").unwrap()..].contains("<w:b/>"), "{frame}");
    let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!(rc(&back.els), "[Drop Cap Def:First Word;Arial;BOLD;No Wrap][Drop Cap:3]Once upon a time/[Drop Cap Def:Default][Drop Cap:2,Margin]Next one");
    // as Word has it: two bold letters in the frame, in a font of their
    // own, then the paragraph; no font or attribute codes are left behind
    let w = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    let xml = format!("<w:document {w}><w:body><w:p><w:pPr><w:keepNext/><w:framePr w:dropCap=\"drop\" w:lines=\"3\" w:wrap=\"around\" w:vAnchor=\"text\" w:hAnchor=\"text\"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii=\"Georgia\" w:hAnsi=\"Georgia\"/><w:b/><w:sz w:val=\"116\"/></w:rPr><w:t>On</w:t></w:r></w:p><w:p><w:r><w:t>ce upon</w:t></w:r></w:p><w:p><w:pPr><w:framePr w:dropCap=\"margin\" w:lines=\"2\" w:wrap=\"around\"/></w:pPr><w:r><w:t>N</w:t></w:r></w:p><w:p><w:r><w:t>ext</w:t></w:r></w:p></w:body></w:document>");
    let r = crate::docx::parse_document_xml(&xml, None);
    assert_eq!(rc(&r.els).replace("[Just:Left]", ""), "[Drop Cap Def:2 Chars;Georgia;BOLD][Drop Cap:3]Once upon/[Drop Cap Def:Default][Drop Cap:2,Margin]Next");
    // half or more in the margin is Word's cap in the margin
    let h = doc([vec![def(DropOpt { pct: 60, ..Default::default() }), cap(3, false)], text("Once")].concat());
    assert!(crate::docx::document_xml(&h, &mut crate::docx::Parts::default()).contains("w:dropCap=\"margin\""));
    // RTF: the characters in the drop cap paragraph, font and bold
    let r = crate::export::to_rtf(&d);
    assert!(r.contains("\\dropcapli3\\dropcapt1") && r.contains("\\b Once\\par"), "{r}");
    let back = crate::rtf::read(r.as_bytes()).unwrap();
    let got = rc(&back.els);
    assert!(got.contains("[Drop Cap Def:4 Chars]") && got.contains("[Drop Cap:3]") && got.contains("[Drop Cap Def:Default]") && got.contains("[Drop Cap:2,Margin]N"), "{got}");
    let t: String = back.els.iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).collect();
    assert_eq!(t, "Once upon a timeNext one");
    // ODT: the length of the drop cap, a number or `word`
    let f = crate::odt::write_fodt(&d);
    assert!(f.contains("<style:drop-cap style:lines=\"3\" style:length=\"word\"") && f.contains("<style:drop-cap style:lines=\"2\" style:length=\"1\""), "{f}");
    let back = crate::odt::read_fodt(f.as_bytes()).unwrap();
    let got = rc(&back.els);
    assert!(got.contains("[Drop Cap Def:First Word][Drop Cap:3]Once upon a time") && got.contains("[Drop Cap Def:Default][Drop Cap:2]Next one"), "{got}");
    let n = doc([vec![def(DropOpt { chars: 2, ..Default::default() }), cap(3, false)], text("Once")].concat());
    let f = crate::odt::write_fodt(&n);
    assert!(f.contains("style:length=\"2\""), "{f}");
    assert!(rc(&crate::odt::read_fodt(f.as_bytes()).unwrap().els).contains("[Drop Cap Def:2 Chars][Drop Cap:3]Once"));
}

/// The definition and the marks around the dropped characters as
/// WordPerfect 6.2 wrote them: two characters, 4 lines, 50 % in the
/// margin, no wrap (G2FD2); one character in the margin (G2FD4).
#[test]
fn drop_cap_wpd_of_the_real_program_is_read() {
    let hex = "d3 17 2f 00 80 03 00 00 00 00 00 00 1e 00 02 00 00 00 00 00 00 00 00 00 00 00 64 00 00 04 00 00 00 00 00 00 00 00 80 08 02 00 00 00 2f 00 d3 \
               e2 05 0e 00 00 04 00 00 00 00 00 0e 00 e2 64 74 e2 04 0e 00 00 04 00 00 00 00 00 0e 00 e2 e2 08 0b 00 00 01 00 00 0b 00 e2 65 78 74 cc \
               d3 17 2f 00 80 03 00 00 00 00 00 00 1e 00 01 00 00 00 00 00 00 00 00 00 00 00 64 00 00 03 00 00 00 00 00 00 00 ff ff 00 02 00 00 00 2f 00 d3 \
               e2 05 0e 00 00 04 00 00 00 00 00 0e 00 e2 64 e2 04 0e 00 00 04 00 00 00 00 00 0e 00 e2 e2 08 0b 00 00 01 00 00 0b 00 e2 74 65 78 74";
    let body: Vec<u8> = hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
    let d = crate::fmt_wp6::read(&crate::fmt_wp6::tests::build(&[], &body)).unwrap();
    assert_eq!(rc(&d.els), "[Drop Cap Def:2 Chars;50% in Margin;No Wrap][Drop Cap:4]dtext/[Drop Cap Def:Default][Drop Cap:3,Margin]dtext");
    // the first word, bold and italics (G2FD6); underline, outline and
    // shadow; small caps; double underline, redline and strikeout (G2FD8)
    let d17 = |nd: &str| format!("d3 17 2f 00 80 03 00 00 00 00 00 00 1e 00 {nd} 00 00 00 00 00 00 00 64 00 00 03 00 00 00 00 00 00 00 00 00 00 02 00 00 00 2f 00 d3 e2 05 0e 00 00 04 00 00 00 00 00 0e 00 e2 64 74 65 78 74 e2 04 0e 00 00 04 00 00 00 00 00 0e 00 e2 80 e2 08 0b 00 00 01 00 01 0b 00 e2 68 cc");
    let hex = [d17("00 00 11 00 11"), d17("01 80 42 80 42"), d17("01 00 80 00 80"), d17("01 00 2c 00 2c")].join(" ");
    let body: Vec<u8> = hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
    let d = crate::fmt_wp6::read(&crate::fmt_wp6::tests::build(&[], &body)).unwrap();
    assert_eq!(
        rc(&d.els),
        "[Drop Cap Def:First Word;BOLD;ITALC][Drop Cap:3]dtext h/[Drop Cap Def:UND;OUTLN;SHADW][Drop Cap:3]dtext h/[Drop Cap Def:SM CAP][Drop Cap:3]dtext h/[Drop Cap Def:DBL UND;REDLN;STKOUT][Drop Cap:3]dtext h"
    );
}

#[test]
fn drop_cap_wpd_is_written_as_the_real_program_writes_it() {
    let o = DropOpt { chars: 2, pct: 50, wrap: false, ..Default::default() };
    let d = doc([vec![def(o), cap(4, false)], text("dtext\n"), vec![def(DropOpt { chars: 0, ..Default::default() }), cap(3, true)], text("word two")].concat());
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    keep("G2FW1.WPD", &bytes);
    let has = |hex: &str| {
        let want: Vec<u8> = hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
        bytes.windows(want.len()).any(|w| w == want)
    };
    // the definition of G2FD2 byte for byte, the marks around "dt"
    assert!(has("d3 17 2f 00 80 03 00 00 00 00 00 00 1e 00 02 00 00 00 00 00 00 00 00 00 00 00 64 00 00 04 00 00 00 00 00 00 00 00 80 08 02 00 00 00 2f 00 d3"));
    assert!(has("e2 05 0e 00 00 04 00 00 00 00 00 0e 00 e2 64 74 e2 04 0e 00 00 04 00 00 00 00 00 0e 00 e2 e2 08 0b 00 00 01 00 00 0b 00 e2 65 78 74"));
    // the first word in the margin: 0 characters, ff ff; the end mark behind "word"
    assert!(has("1e 00 00 00 00 00 00 00 00 00 00 00 00 00 64 00 00 03 00 00 00 00 00 00 00 ff ff 00 02"));
    assert!(has("77 6f 72 64 e2 04 0e 00 00 04 00 00 00 00 00 0e 00 e2 80 e2 08 0b 00 00 01 00 01 0b 00 e2 74 77 6f"));
    let back = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(rc(&back.els), "[Drop Cap Def:2 Chars;50% in Margin;No Wrap][Drop Cap:4]dtext/[Drop Cap Def:First Word][Drop Cap:3,Margin]word two");
    // the font of the cap is named as lost; its attributes are kept
    let f = doc([vec![def(DropOpt { font: "Arial".into(), attrs: AttrSet(Attr::Bold.bit() | Attr::Italic.bit()), ..Default::default() }), cap(3, false)], text("x")].concat());
    let (bytes, lost) = crate::fmt_wp6w::report(&f);
    assert_eq!(lost, ["the font of a drop cap"]);
    assert_eq!(rc(&crate::fmt_wp6::read(&bytes).unwrap().els), "[Drop Cap Def:BOLD;ITALC][Drop Cap:3]x");
    // a 5.1 file has no drop caps
    assert!(crate::wp5w::report(&d).1.join("; ").contains("drop cap"));
}

/// POSTNET bar codes of 5, 9 and 11 digits as WordPerfect 6.2 wrote them
/// (G2EBAR.WPD): `D4/30`.
#[test]
fn bar_code_wpd_of_the_real_program_is_read_and_written() {
    let hex = "61 d4 30 19 00 00 0d 00 00 0a 00 e0 06 98 00 31 32 33 34 35 00 28 05 19 00 d4 cc \
               d4 30 1d 00 00 11 00 00 0e 00 40 0b 98 00 31 32 33 34 35 36 37 38 39 00 b0 04 1d 00 d4 cc \
               d4 30 1f 00 00 13 00 00 10 00 70 0d 98 00 31 32 33 34 35 36 37 38 39 30 31 00 b0 04 1f 00 d4 62";
    let body: Vec<u8> = hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
    let d = crate::fmt_wp6::read(&crate::fmt_wp6::tests::build(&[], &body)).unwrap();
    assert_eq!(rc(&d.els), "a[Bar Code:12345]/[Bar Code:123456789]/[Bar Code:12345678901]b");
    // written: the same bytes (the position behind the data is that of a line start)
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    keep("G2FW2.WPD", &bytes);
    for want in ["d4 30 19 00 00 0d 00 00 0a 00 e0 06 98 00 31 32 33 34 35 00 b0 04 19 00 d4", "d4 30 1d 00 00 11 00 00 0e 00 40 0b 98 00 31 32 33 34 35 36 37 38 39 00 b0 04 1d 00 d4", "d4 30 1f 00 00 13 00 00 10 00 70 0d 98 00 31 32 33 34 35 36 37 38 39 30 31 00 b0 04 1f 00 d4"] {
        let want: Vec<u8> = want.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
        assert!(bytes.windows(want.len()).any(|w| w == want));
    }
    assert_eq!(rc(&crate::fmt_wp6::read(&bytes).unwrap().els), rc(&d.els));
}

/// A counter packet as 6.2 writes it: the name, at 32 the levels and
/// five methods, from 38 the names of the levels.
fn counter_packet(name: &[u16], levels: u8, method: u8) -> Vec<u8> {
    let mut d = vec![0x53u8; 198];
    for (k, u) in name.iter().chain([0u16].iter()).enumerate() {
        d[2 * k..2 * k + 2].copy_from_slice(&u.to_le_bytes());
    }
    d[30..38].copy_from_slice(&[2, 0, levels, method, method, method, method, method]);
    for l in 0..5 {
        for (k, u) in format!("  Level {}\0", l + 1).encode_utf16().enumerate() {
            d[38 + 32 * l + 2 * k..38 + 32 * l + 2 * k + 2].copy_from_slice(&u.to_le_bytes());
        }
    }
    d
}

/// The counter codes and the file name codes as WordPerfect 6.2 wrote
/// them (G2FC2, G2FC3, G2FC4): a counter "abc" shown, set to 7, raised,
/// shown, lowered, its method upper roman; "lv" of two levels set to 3
/// and 1; the system counter of the figure boxes raised; the file name
/// without and with its path.
#[test]
fn counter_wpd_of_the_real_program_is_read() {
    use crate::counters::{CounterDef, CountOp};
    let abc: Vec<u16> = "abc".encode_utf16().collect();
    let lv: Vec<u16> = "lv".encode_utf16().collect();
    let packets = vec![(0x11u8, counter_packet(&abc, 1, 0)), (0x11, counter_packet(&lv, 2, 3)), (0x65, vec![2]), (0x11, counter_packet(&[0x81], 1, 0))];
    let hex = "78 da 00 0e 00 83 01 01 00 01 00 00 0e 00 da 31 da 01 0a 00 03 00 00 0a 00 da 79 \
               d8 00 1c 00 80 01 01 00 04 00 01 00 07 00 05 01 00 01 00 01 00 01 00 01 00 1c 00 d8 \
               db 00 19 00 80 01 01 00 01 00 00 05 07 00 01 00 01 00 01 00 01 00 19 00 db \
               da 00 0e 00 83 01 01 00 01 00 00 0e 00 da 38 da 01 0a 00 03 00 00 0a 00 da 7a \
               dc 00 19 00 80 01 01 00 01 00 00 05 08 00 01 00 01 00 01 00 01 00 19 00 dc \
               d9 00 15 00 80 01 01 00 02 00 00 04 05 00 00 00 00 00 15 00 d9 \
               da 00 0e 00 83 01 01 00 01 00 00 0e 00 da 56 49 49 da 01 0a 00 03 00 00 0a 00 da cc \
               d8 00 1e 00 80 01 02 00 06 00 02 00 03 00 01 00 05 01 00 01 00 01 00 01 00 01 00 1e 00 d8 \
               da 00 0e 00 83 01 02 00 01 00 00 0e 00 da 33 da 01 0a 00 03 00 00 0a 00 da cc \
               db 00 19 00 80 01 04 00 01 00 00 05 01 00 01 00 01 00 01 00 01 00 19 00 db cc \
               d4 2e 0e 00 83 01 03 00 01 00 00 0e 00 d4 d4 2f 0a 00 03 00 00 0a 00 d4 80 \
               d4 2e 0e 00 83 01 03 00 01 00 01 0e 00 d4 41 2e 57 d4 2f 0a 00 03 00 00 0a 00 d4";
    let body: Vec<u8> = hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
    let d = crate::fmt_wp6::read(&crate::fmt_wp6::tests::build(&packets, &body)).unwrap();
    assert_eq!(
        rc(&d.els),
        "x[Count Disp:abc;Lev 1]y[Count Set:abc;Start Lev 1;7][Count Inc:abc;Lev 1][Count Disp:abc;Lev 1]z[Count Dec:abc;Lev 1][Count Meth:abc;Lev 1;Uppercase Roman][Count Disp:abc;Lev 1]/\
         [Count Set:lv;Start Lev 1;3][Count Set:lv;Start Lev 2;1][Count Disp:lv;Lev 1]/[Count Inc:Figure Box;Lev 1]/[Filename] [Filename;Path]"
    );
    // the definitions: the system counter is the program's own
    assert_eq!(d.opts.counters, vec![CounterDef { name: "abc".into(), methods: vec![0] }, CounterDef { name: "lv".into(), methods: vec![3, 3] }]);
    // the numbers come out as the real program showed them: 1, 8, VII
    let sh = crate::counters::shown(&d, &d.els);
    let mut got: Vec<(usize, String)> = sh.into_iter().collect();
    got.sort();
    assert_eq!(got.iter().map(|g| g.1.as_str()).collect::<Vec<_>>(), ["1", "8", "VII", "iii"]);
    let _ = CountOp::Inc;
}

#[test]
fn counter_wpd_is_written_as_the_real_program_writes_it() {
    use crate::counters::{CounterDef, CountOp};
    let cnt = |name: &str, level: u8, op: CountOp| c(Fmt::Counter { name: name.into(), level, op });
    let mut d = doc(
        [
            text("x"),
            vec![cnt("abc", 1, CountOp::Disp)],
            text("y"),
            vec![cnt("abc", 1, CountOp::Set(7)), cnt("abc", 1, CountOp::Inc), cnt("abc", 1, CountOp::Disp)],
            text("z"),
            vec![cnt("abc", 1, CountOp::Dec), cnt("abc", 1, CountOp::Method(4)), cnt("abc", 1, CountOp::Disp)],
            text("\n"),
            vec![cnt("lv", 2, CountOp::Set(3)), cnt("lv", 2, CountOp::Disp), cnt("Figure Box", 1, CountOp::Inc), cnt("Equation Box", 1, CountOp::Disp)],
            text("\n"),
            vec![c(Fmt::FileName { path: false })],
            text(" "),
            vec![c(Fmt::FileName { path: true })],
        ]
        .concat(),
    );
    d.opts.counters = vec![CounterDef { name: "abc".into(), methods: vec![0] }, CounterDef { name: "lv".into(), methods: vec![0, 3] }];
    d.file_path = "C:\\OUT\\A.WPD".into();
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    keep("G2FW3.WPD", &bytes);
    let has = |hex: &str| {
        let want: Vec<u8> = hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
        bytes.windows(want.len()).any(|w| w == want)
    };
    // the codes of G2FC2 byte for byte, but for the number of the packet (6 there)
    let at = bytes.windows(7).position(|w| w == [0x78, 0xDA, 0x00, 0x0E, 0x00, 0x83, 0x01]).expect("x[Count Disp]");
    let p = format!("{:02x}", bytes[at + 7]);
    assert!(has(&format!("78 da 00 0e 00 83 01 {p} 00 01 00 00 0e 00 da 31 da 01 0a 00 03 00 00 0a 00 da 79")));
    assert!(has(&format!("d8 00 1c 00 80 01 {p} 00 04 00 01 00 07 00 05 01 00 01 00 01 00 01 00 01 00 1c 00 d8 db 00 19 00 80 01 {p} 00 01 00 00 05 07 00 01 00 01 00 01 00 01 00 19 00 db")));
    assert!(has("01 00 00 05 08 00 01 00 01 00 01 00 01 00 19 00 dc d9 00 15 00 80 01"), "lowered from 8, then the method");
    assert!(has("02 00 00 04 05 00 00 00 00 00 15 00 d9"));
    assert!(has("0e 00 da 56 49 49 da 01 0a 00 03 00 00 0a 00 da cc"), "VII");
    // level 2 of "lv" set to 3: one value, from level 1 (counted from 0) on
    assert!(has("04 00 01 01 03 00 05 01 00 01 00 01 00 01 00 01 00 1c 00 d8"));
    // the file name with its path, the name as it shows
    assert!(has("01 00 01 0e 00 d4 43 3a 5c 4f 55 54 5c 41 2e 57 50 44 d4 2f"));
    // the packets: "abc", and the figure boxes' counter by its character
    assert!(has("61 00 62 00 63 00 00 00") && has("20 00 20 00 4c 00 65 00 76 00 65 00 6c 00 20 00 35 00 00 00"));
    assert!(bytes.windows(4).any(|w| w == [0x81, 0, 0, 0]) && bytes.windows(4).any(|w| w == [0x85, 0, 0, 0]));
    let back = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(rc(&back.els), rc(&d.els));
    assert_eq!(back.opts.counters, d.opts.counters);
}
