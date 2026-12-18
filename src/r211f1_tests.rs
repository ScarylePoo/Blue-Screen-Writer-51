//! Round 2.0.11, helper F1: formulas of 6.x tables (issue 34) and outline /
//! paragraph numbering through the file formats (issue 39).
#![allow(clippy::all)]

use crate::doc::*;

fn root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text of a document as it shows: paragraph numbers and styles
/// expanded, a tab or indent as `>`, the end of a paragraph as a new line.
fn shown(d: &Document) -> String {
    let flat = crate::styles::flat_document(d);
    let d = flat.as_ref().unwrap_or(d);
    let mut s = String::new();
    for e in &d.els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HRt | Code::HPg) => s.push('\n'),
            El::Code(Code::Tab | Code::Indent | Code::DblIndent) => s.push('>'),
            El::Code(Code::Fmt(crate::fmt::Fmt::HardTab(..))) => s.push('>'),
            El::Code(Code::Center) => s.push('^'),
            El::Code(Code::Cell) => s.push('|'),
            El::Code(Code::Row) => s.push('\n'),
            _ => {}
        }
    }
    s
}

fn dump(d: &Document) -> String {
    let mut s = crate::stream::write(d);
    s.push_str("\n#REVEAL\n");
    for e in &d.els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(c) => {
                s.push_str(&crate::reveal::doc_code_text(d, c));
                if matches!(c, Code::HRt | Code::HPg | Code::Row | Code::TblOff) {
                    s.push('\n');
                }
            }
        }
    }
    s.push_str("\n#SHOWN\n");
    s.push_str(&shown(d));
    s
}

/// The reporters' sample files as we read them, written under
/// `test-out/r211/F1/` (private; run by hand), and the one read from 6.x
/// written in the other formats and read again.
#[test]
#[ignore]
fn f1_dump_samples() {
    let dir = root().join("test-out/r211");
    let out = dir.join("F1");
    for f in ["34_timecac/TIMECAC.WPD", "39_numlist/NUMLIST.WP6", "39_numlist/numlist.docx", "39_numlist/numlist.odt", "39_numlist51/NUMLIST.WP5", "39_numlist51/NUMLIST-win.wp"] {
        let p = dir.join(f);
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        match crate::fileio::load(&p) {
            Ok(mut d) => {
                if name.starts_with("TIME") {
                    let mut s = dump(&d);
                    crate::math::calc_all(&mut d.els);
                    s.push_str("\n#CALCULATED\n");
                    s.push_str(&shown(&d));
                    std::fs::write(out.join(format!("{name}.stream.txt")), s).unwrap();
                } else {
                    std::fs::write(out.join(format!("{name}.stream.txt")), dump(&d)).unwrap();
                }
                if name == "NUMLIST.WP6" || name.starts_with("TIME") {
                    let stem = if name.starts_with("TIME") { "tc" } else { "nl" };
                    for ext in ["odt", "docx", "rtf", "wp5", "wp6"] {
                        let q = out.join(format!("{stem}_out.{ext}"));
                        crate::fileio::save(&q, &d).unwrap();
                        let back = crate::fileio::load(&q).map(|d| dump(&d)).unwrap_or_else(|e| format!("ERROR {e}"));
                        std::fs::write(out.join(format!("{stem}_out.{ext}.stream.txt")), back).unwrap();
                    }
                    // plain Word: without our private part
                    let (_, back) = crate::docx::tests::as_foreign(&d);
                    std::fs::write(out.join(format!("{stem}_out.docx.foreign.stream.txt")), dump(&back)).unwrap();
                }
            }
            Err(e) => std::fs::write(out.join(format!("{name}.stream.txt")), format!("ERROR {e}")).unwrap(),
        }
    }
}

fn c(code: Code) -> El {
    El::Code(code)
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(El::Ch).collect()
}

fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    d.init.justify = Justify::Left;
    d.els = els;
    d
}

// ---------------------------------------------------------------- issue 34

/// A time sheet as in the report: hours from two times of day.
fn time_table() -> Document {
    let fixed1 = CellNum { digits: 1, ..CellNum::of(NumKind::Fixed) };
    let mut els = vec![c(Code::TblDef { cols: vec![1500, 1500, 1000] }), c(Code::Row), c(Code::Cell)];
    els.extend(text("In"));
    els.push(c(Code::Cell));
    els.extend(text("Out"));
    els.push(c(Code::Cell));
    els.extend(text("Hours"));
    for (a, b) in [("8:00 am", "4:30 pm"), ("", "")] {
        let r = if a.is_empty() { 3 } else { 2 };
        els.extend([c(Code::Row), c(Code::Cell)]);
        els.extend(text(a));
        els.push(c(Code::Cell));
        els.extend(text(b));
        els.extend([c(Code::Cell), c(Code::NumType { scope: NumScope::Cell, fmt: fixed1.clone() }), c(Code::Formula(format!("(TIMEVALUE(B{r})-TIMEVALUE(A{r}))*24")))]);
        els.extend(text("??"));
    }
    els.push(c(Code::TblOff));
    doc(els)
}

fn formulas(d: &Document) -> Vec<String> {
    d.els.iter().filter_map(|e| if let El::Code(Code::Formula(f)) = e { Some(f.clone()) } else { None }).collect()
}

#[test]
fn a_time_formula_of_6x_is_read_written_and_calculated() {
    crate::formula::set_normal_order(false);
    let d = time_table();
    // written as 6.x without a loss, and read again with its formulas
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    let mut back = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(formulas(&back), formulas(&d));
    assert!(formulas(&back)[0].contains("TIMEVALUE(B2)"), "{:?}", formulas(&back));
    // Calculate: 8:00 am to 4:30 pm are 8.5 hours; a row without times shows ??
    crate::math::calc_all(&mut back.els);
    let shown = shown(&back);
    assert!(shown.contains("|8:00 am|4:30 pm|8.5\n"), "{shown}");
    assert!(shown.ends_with("|||??"), "{shown}");
    // our own format keeps the formulas; another program gets the results
    let mut calc = d.clone();
    crate::math::calc_all(&mut calc.els);
    let own = crate::docx::read_docx(&crate::docx::write_docx(&calc).unwrap()).unwrap();
    assert_eq!(formulas(&own), formulas(&d));
    let (_, foreign) = crate::docx::tests::as_foreign(&calc);
    assert!(formulas(&foreign).is_empty());
    assert!(self::shown(&foreign).contains("|8:00 am|4:30 pm|8.5"), "{}", self::shown(&foreign));
    // 5.1 has no place for them: the results stay, and the loss is told
    let (b5, lost5) = crate::wp5w::report(&calc);
    assert!(lost5.iter().any(|l| l.contains("table formulas")), "{lost5:?}");
    assert!(self::shown(&crate::wp5::read(&b5).unwrap()).contains("|8:00 am|4:30 pm|8.5"));
}

#[test]
fn every_6x_function_code_has_one_name() {
    let f = crate::fmt_wp6::FUNCTIONS;
    assert!(f.contains(&(0x0D45, "TIMEVALUE")));
    for (k, a) in f.iter().enumerate() {
        assert!(!f[..k].iter().any(|b| b.0 == a.0 || b.1 == a.1), "{a:?}");
    }
}

// ---------------------------------------------------------------- issue 39

/// Plain numbering, an outline of three levels, and numbers with a letter
/// before them that start at 770 (the text of 6.x, with a blank or an
/// indent behind the number).
fn numbered() -> Document {
    let mut els = vec![];
    let mut para = |lead: Vec<El>, t: &str| {
        els.extend(lead);
        els.extend(text(t));
        els.push(c(Code::HRt));
    };
    para(vec![c(Code::ParNumDef(crate::styles::preset(0))), c(Code::ParNum(Some(1)))], " first");
    para(vec![c(Code::ParNum(Some(1)))], " second");
    para(vec![], "between");
    let n = |l: u8| {
        let mut v = vec![c(Code::Indent); l as usize - 1];
        v.extend([c(Code::ParNum(Some(l))), c(Code::Indent)]);
        v
    };
    let mut outline = vec![c(Code::ParNumDef(crate::styles::preset(1)))];
    outline.extend(n(1));
    para(outline, "top");
    para(n(2), "under");
    para(n(2), "under too");
    para(n(3), "deep");
    para(n(1), "top again");
    para(vec![c(Code::Center)], "1970");
    let mut cdef = crate::styles::preset(0);
    cdef.levels[0] = NumLevel { fmt: NumFmt::Decimal, text: "C%1".into(), start: 770 };
    para(vec![c(Code::ParNumDef(cdef)), c(Code::AttrOn(Attr::Bold)), c(Code::ParNum(Some(1))), El::Ch(' '), El::Ch(' '), c(Code::AttrOff(Attr::Bold))], "item");
    para(vec![c(Code::AttrOn(Attr::Bold)), c(Code::ParNum(Some(1))), El::Ch(' '), El::Ch(' '), c(Code::AttrOff(Attr::Bold))], "next item");
    els.extend(text("end"));
    doc(els)
}

/// The numbers of a document with its text, without what differs between
/// formats (tabs, indents and blanks around them).
fn numbers(d: &Document) -> Vec<String> {
    shown(d).lines().map(|l| l.replace(['>', '^'], " ").split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect()
}

const NUMBERS: [&str; 12] = ["1. first", "2. second", "between", "I. top", "A. under", "B. under too", "1. deep", "II. top again", "1970", "C770 item", "C771 next item", "end"];

fn par_nums(d: &Document) -> usize {
    d.els.iter().filter(|e| matches!(e, El::Code(Code::ParNum(_)))).count()
}

#[test]
fn numbering_survives_word_opendocument_and_5_1() {
    let d = numbered();
    assert_eq!(numbers(&d), NUMBERS);
    // Word (without our private part): lists, read again as paragraph numbers
    let (xml, word) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains("<w:numPr>") && xml.contains("w:start w:val=\"770\""), "{xml}");
    assert_eq!((numbers(&word), par_nums(&word)), (NUMBERS.map(String::from).to_vec(), 9));
    // OpenDocument: lists, read again as paragraph numbers
    let odt = crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap();
    assert_eq!((numbers(&odt), par_nums(&odt)), (NUMBERS.map(String::from).to_vec(), 9));
    let fodt = crate::odt::write_fodt(&d);
    assert!(fodt.contains("<text:list-level-style-number text:level=\"1\" style:num-format=\"1\" style:num-prefix=\"C\" text:start-value=\"770\">"), "{fodt}");
    assert!(fodt.contains("text:continue-numbering=\"true\"") && !fodt.contains("office:annotation"), "{fodt}");
    // 5.1: the definitions and the numbers as codes
    let (b5, lost) = crate::wp5w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    let wp5 = crate::wp5::read(&b5).unwrap();
    assert_eq!((numbers(&wp5), par_nums(&wp5)), (NUMBERS.map(String::from).to_vec(), 9));
    let starts: Vec<u32> = wp5.els.iter().filter_map(|e| if let El::Code(Code::ParNumDef(d)) = e { Some(d.levels[0].start) } else { None }).collect();
    assert_eq!(starts, [1, 1, 770]);
    // RTF: lists for Word, with each number written out for a program without lists
    let rtf = crate::export::to_rtf(&d);
    assert!(rtf.contains("{\\*\\listtable{\\list") && rtf.contains("\\levelstartat770{\\leveltext\\'02C\\'00;}{\\levelnumbers\\'02;}"), "{rtf}");
    assert!(rtf.contains("\\li1440\\ri0\\sl240\\slmult1\\ls2\\ilvl1\\fi-720") && rtf.contains("{\\listtext A.\\tab }under\\par") && rtf.contains("{\\listtext C771}"), "{rtf}");
    assert_eq!(numbers(&crate::rtf::read(rtf.as_bytes()).unwrap()), NUMBERS);
}

#[test]
fn a_definition_of_5_1_that_does_not_start_again_goes_on_counting() {
    // (0xFFFF in the file: a start of 0 here)
    let mut go_on = crate::styles::preset(1);
    for l in go_on.levels.iter_mut() {
        l.start = crate::styles::GO_ON;
    }
    let mut els = vec![c(Code::ParNumDef(crate::styles::preset(0))), c(Code::ParNum(Some(1))), El::Ch('a'), c(Code::HRt), c(Code::ParNum(Some(1))), El::Ch('b'), c(Code::HRt)];
    els.extend([c(Code::ParNumDef(go_on.clone())), c(Code::ParNum(Some(1))), El::Ch('c'), c(Code::HRt), c(Code::Tab), c(Code::ParNum(None)), El::Ch('d')]);
    let d = doc(els);
    assert_eq!(numbers(&d), ["1.a", "2.b", "III.c", "A.d"]);
    // through a 5.1 file: the same, and the definition still does not start again
    let back = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    assert_eq!(numbers(&back), ["1.a", "2.b", "III.c", "A.d"]);
    assert!(back.els.iter().any(|e| matches!(e, El::Code(Code::ParNumDef(x)) if x.levels.iter().all(|l| l.start == crate::styles::GO_ON))));
    // a format whose lists say where they start gets the next number
    let started = crate::styles::explicit_starts(&d).unwrap();
    let starts: Vec<u32> = started.els.iter().filter_map(|e| if let El::Code(Code::ParNumDef(d)) = e { Some(d.levels[0].start) } else { None }).collect();
    assert_eq!(starts, [1, 3]);
    let (_, word) = crate::docx::tests::as_foreign(&d);
    assert_eq!(numbers(&word), ["1. a", "2. b", "III. c", "A. d"]);
    // the Define screen shows such a start as 1
    assert_eq!(go_on.start_text(), "1");
}

#[test]
fn the_start_of_a_5_1_definition_is_the_number_before_the_first() {
    let mut def = crate::styles::preset(1);
    def.levels[0].start = 5;
    let d = doc(vec![c(Code::ParNumDef(def)), c(Code::ParNum(Some(1))), El::Ch('x')]);
    let bytes = crate::wp5w::write(&d);
    // (as 5.1 itself writes "5": a 4 at +68 of the definition, the number V. in the code)
    let at = bytes.windows(4).position(|w| w == [0xD2, 0x02, 0x8C, 0x00]).unwrap();
    assert_eq!(&bytes[at + 68..at + 72], &[4, 0, 0, 0]);
    assert_eq!(&bytes[at + 44..at + 50], b" I. A.");
    let pn = bytes.windows(2).position(|w| w == [0xD8, 0x01]).unwrap();
    assert_eq!(&bytes[pn + 4..pn + 7], &[0, 4, 0]);
    assert_eq!(&bytes[pn + 21..pn + 23], b"V.");
    assert_eq!(numbers(&crate::wp5::read(&bytes).unwrap()), ["V.x"]);
}

#[test]
fn an_outline_style_of_5_1_with_its_number_is_not_indented_twice() {
    // 5.1's outline style: a level style holds the number between indents
    let mut def = crate::styles::preset(1);
    def.outline_style = "Outline".into();
    let mut d = doc(vec![c(Code::ParNumDef(def)), c(Code::OpenStyle("Outline 1".into())), El::Ch('a'), c(Code::HRt), c(Code::OpenStyle("Outline 2".into())), El::Ch('b'), c(Code::HRt), c(Code::ParNum(Some(2))), El::Ch('c')]);
    d.styles.push(StyleDef { name: "Outline 1".into(), kind: StyleKind::Outline, on: vec![c(Code::ParNum(Some(1))), c(Code::Indent)], ..Default::default() });
    d.styles.push(StyleDef { name: "Outline 2".into(), kind: StyleKind::Outline, on: vec![c(Code::Indent), c(Code::ParNum(Some(2))), c(Code::Indent)], ..Default::default() });
    // (a number of its own under that definition gets the level style around it)
    assert_eq!(shown(&d), "I.>a\n>A.>b\n>B.>c");
    // Word and OpenDocument get the levels
    let (_, word) = crate::docx::tests::as_foreign(&d);
    assert_eq!(numbers(&word), ["I. a", "A. b", "B. c"]);
    let odt = crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap();
    assert_eq!(shown(&odt), "I.>a\n>A.>b\n>B.>c");
}

fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
    use std::io::Write;
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut out);
        for (n, data) in files {
            w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(data.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }
    out.into_inner()
}

#[test]
fn lists_of_a_libreoffice_document_are_paragraph_numbers() {
    // (as LibreOffice writes lists: nested lists for the levels, a list
    // style with prefix, suffix, format and first number)
    let level = |n: u32, more: &str| format!("<text:list-level-style-number text:level=\"{n}\" {more}><style:list-level-properties text:list-level-position-and-space-mode=\"label-alignment\"><style:list-level-label-alignment text:label-followed-by=\"listtab\"/></style:list-level-properties></text:list-level-style-number>");
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" office:version=\"1.3\"><office:automatic-styles>\
         <style:style style:name=\"P1\" style:family=\"paragraph\"><style:paragraph-properties fo:text-align=\"center\"/></style:style>\
         <style:style style:name=\"P2\" style:family=\"paragraph\"><style:paragraph-properties fo:text-align=\"left\"/></style:style>\
         <text:list-style style:name=\"L1\">{}{}{}</text:list-style>\
         <text:list-style style:name=\"L2\">{}</text:list-style></office:automatic-styles><office:body><office:text>\
         <text:p text:style-name=\"P1\">Maria</text:p>\
         <text:list text:style-name=\"L1\"><text:list-item><text:p text:style-name=\"P2\">one</text:p></text:list-item><text:list-item><text:p text:style-name=\"P2\">two</text:p><text:p text:style-name=\"P2\">more of two</text:p>\
         <text:list><text:list-item><text:p text:style-name=\"P2\">under</text:p><text:list><text:list-item><text:p text:style-name=\"P2\">deep</text:p></text:list-item></text:list></text:list-item><text:list-item><text:p text:style-name=\"P2\">under too</text:p></text:list-item></text:list>\
         </text:list-item><text:list-item><text:p text:style-name=\"P2\">three</text:p></text:list-item></text:list>\
         <text:p text:style-name=\"P2\">between</text:p>\
         <text:list text:style-name=\"L2\"><text:list-item><text:p text:style-name=\"P2\">item</text:p></text:list-item><text:list-item><text:p text:style-name=\"P2\">next</text:p></text:list-item></text:list>\
         <text:list text:style-name=\"L2\" text:continue-numbering=\"true\"><text:list-item><text:p text:style-name=\"P2\">goes on</text:p></text:list-item></text:list>\
         <text:list text:style-name=\"L2\"><text:list-item><text:p text:style-name=\"P2\">again</text:p></text:list-item></text:list>\
         </office:text></office:body></office:document-content>",
        level(1, "style:num-prefix=\" \" style:num-suffix=\".\" style:num-format=\"I\""),
        level(2, "style:num-suffix=\".\" style:num-format=\"A\""),
        level(3, "style:num-suffix=\")\" style:num-format=\"1\" text:display-levels=\"2\""),
        level(1, "style:num-prefix=\"C\" style:num-format=\"1\" text:start-value=\"770\""),
    );
    let d = crate::odt::read_odt(&zip_of(&[("mimetype", "application/vnd.oasis.opendocument.text"), ("content.xml", &content)])).unwrap();
    assert_eq!(numbers(&d), ["Maria", "I. one", "II. two", "more of two", "A. under", "A.1) deep", "B. under too", "III. three", "between", "C770 item", "C771 next", "C772 goes on", "C770 again"]);
    assert_eq!(par_nums(&d), 10);
    // a level is a tab before the number, the text stands behind an indent,
    // and the justification stands before the number
    let codes: String = d.els.iter().filter_map(|e| e.code().map(crate::reveal::code_text)).collect();
    assert_eq!(d.init.justify, Justify::Center);
    assert!(codes.starts_with("[HRt][Just:Left][Par Num Def][Par Num:Auto][→Indent][HRt]"), "{codes}");
    assert!(codes.contains("[HRt][Tab][Par Num:Auto][→Indent][HRt][Tab][Tab][Par Num:Auto][→Indent]"), "{codes}");
    // … and the document can be saved in the other formats with its numbers
    let (_, word) = crate::docx::tests::as_foreign(&d);
    assert_eq!(numbers(&word), numbers(&d));
    assert_eq!(numbers(&crate::wp5::read(&crate::wp5w::write(&d)).unwrap()), numbers(&d));
    assert_eq!(numbers(&crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap()), numbers(&d));
}

#[test]
fn a_numbered_paragraph_of_word_behind_a_centred_one_is_not_centred() {
    // (as Word writes it: the centred paragraph, then a list paragraph with jc left)
    let d0 = doc([vec![c(Code::Just(Justify::Center))], text("1970"), vec![c(Code::HRt), c(Code::Just(Justify::Left)), c(Code::ParNumDef(crate::styles::preset(0))), c(Code::ParNum(Some(1))), c(Code::Indent)], text("item")].concat());
    let (xml, d) = crate::docx::tests::as_foreign(&d0);
    assert!(xml.contains("<w:jc w:val=\"center\"/>"), "{xml}");
    let codes: String = d.els.iter().filter_map(|e| e.code().map(crate::reveal::code_text)).collect();
    let (just, num) = (codes.rfind("[Just:Left]").expect("left again"), codes.find("[Par Num:Auto]").unwrap());
    assert!(codes.find("[HRt]").unwrap() < just && just < num && just < codes.find("[Par Num Def]").unwrap(), "{codes}");
}
