//! Round 2.0.11, helper FE: the lists of a Word document (.docx) read
//! with the numbers Word shows — a list taken up again behind another
//! list, text or a table, lists that say where they start, lists that
//! count together, lists a paragraph style brings, lists in notes and
//! headers; and the numbers a style of ours brings behind text, written
//! to the Word part of a .docx.
#![allow(clippy::all)]

use crate::doc::*;

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

/// The text of `els` as it shows in `d`: paragraph numbers and styles
/// expanded, the end of a paragraph or of a table cell as a new line,
/// a note as `{its text}`; tabs and spaces left out.
fn shown(d: &Document) -> Vec<String> {
    let flat = crate::styles::flat_document(d);
    let d = flat.as_ref().unwrap_or(d);
    let mut s = String::new();
    for e in &d.els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HRt | Code::HPg | Code::Row | Code::TblOff | Code::Cell) => s.push('\n'),
            El::Code(Code::Note { els, .. }) => s.push_str(&format!("{{{}}}", nested(d, els))),
            _ => {}
        }
    }
    s.lines().map(|l| l.split_whitespace().collect::<String>()).filter(|l| !l.is_empty()).collect()
}

/// The text of a note or header with its numbers, paragraphs parted by `/`.
fn nested(d: &Document, els: &[El]) -> String {
    let els = crate::styles::nested_numbers_as_text(d, els).unwrap_or_else(|| els.to_vec());
    els.iter().filter_map(|e| match e {
        El::Ch(' ') => None,
        El::Ch(c) => Some(*c),
        El::Code(Code::HRt) => Some('/'),
        _ => None,
    })
    .collect()
}

fn header(d: &Document) -> Option<String> {
    d.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(nested(d, els)) } else { None })
}

const W: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"";

fn lvl(i: u8, fmt: &str, text: &str, start: u32, extra: &str) -> String {
    format!("<w:lvl w:ilvl=\"{i}\"><w:start w:val=\"{start}\"/><w:numFmt w:val=\"{fmt}\"/>{extra}<w:lvlText w:val=\"{text}\"/><w:lvlJc w:val=\"left\"/></w:lvl>")
}

/// A list of three levels `1.`, `a)`, `i.`; the second starts at `sub`.
fn abs(k: u8, sub: u32) -> String {
    format!("<w:abstractNum w:abstractNumId=\"{k}\"><w:multiLevelType w:val=\"multilevel\"/>{}{}{}</w:abstractNum>", lvl(0, "decimal", "%1.", 1, ""), lvl(1, "lowerLetter", "%2)", sub, ""), lvl(2, "lowerRoman", "%3.", 1, ""))
}

/// Bullets `-` and `o` (abstractNum 9).
fn bullets() -> String {
    format!("<w:abstractNum w:abstractNumId=\"9\"><w:multiLevelType w:val=\"hybridMultilevel\"/>{}{}</w:abstractNum>", lvl(0, "bullet", "-", 1, ""), lvl(1, "bullet", "o", 1, ""))
}

fn num(i: u8, a: u8, over: &str) -> String {
    format!("<w:num w:numId=\"{i}\"><w:abstractNumId w:val=\"{a}\"/>{over}</w:num>")
}

fn over(l: u8, v: u32) -> String {
    format!("<w:lvlOverride w:ilvl=\"{l}\"><w:startOverride w:val=\"{v}\"/></w:lvlOverride>")
}

/// A paragraph; `list`: (numId, level).
fn p(t: &str, list: Option<(u8, u8)>, style: &str) -> String {
    let mut pr = String::new();
    if !style.is_empty() {
        pr.push_str(&format!("<w:pStyle w:val=\"{style}\"/>"));
    }
    if let Some((i, l)) = list {
        pr.push_str(&format!("<w:numPr><w:ilvl w:val=\"{l}\"/><w:numId w:val=\"{i}\"/></w:numPr>"));
    }
    if !pr.is_empty() {
        pr = format!("<w:pPr>{pr}</w:pPr>");
    }
    format!("<w:p>{pr}<w:r><w:t>{t}</w:t></w:r></w:p>")
}

/// An item of list `i` on level `l`.
fn it(t: &str, i: u8, l: u8) -> String {
    p(t, Some((i, l)), "")
}

fn table(cells: &[String]) -> String {
    let c: String = cells.iter().map(|c| format!("<w:tc><w:tcPr><w:tcW w:w=\"4000\" w:type=\"dxa\"/></w:tcPr>{c}</w:tc>")).collect();
    format!("<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/></w:tblPr><w:tblGrid><w:gridCol w:w=\"4000\"/><w:gridCol w:w=\"4000\"/></w:tblGrid><w:tr>{c}</w:tr></w:tbl>")
}

/// The bytes of a .docx as another program writes it.
fn docx(body: &str, numbering: &str, styles: &str, foot: &str, hdr: &str) -> Vec<u8> {
    use std::io::Write;
    let x = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";
    let wml = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let mut ct = format!("{x}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"{wml}.document.main+xml\"/><Override PartName=\"/word/numbering.xml\" ContentType=\"{wml}.numbering+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{wml}.styles+xml\"/>");
    let mut rels = format!("{x}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{rel}/numbering\" Target=\"numbering.xml\"/><Relationship Id=\"rId2\" Type=\"{rel}/styles\" Target=\"styles.xml\"/>");
    let mut files: Vec<(String, String)> = vec![];
    let mut sect = String::new();
    if !foot.is_empty() {
        ct.push_str(&format!("<Override PartName=\"/word/footnotes.xml\" ContentType=\"{wml}.footnotes+xml\"/>"));
        rels.push_str(&format!("<Relationship Id=\"rId3\" Type=\"{rel}/footnotes\" Target=\"footnotes.xml\"/>"));
        files.push(("word/footnotes.xml".into(), format!("{x}<w:footnotes {W}><w:footnote w:type=\"separator\" w:id=\"-1\"><w:p><w:r><w:separator/></w:r></w:p></w:footnote><w:footnote w:type=\"continuationSeparator\" w:id=\"0\"><w:p><w:r><w:continuationSeparator/></w:r></w:p></w:footnote>{foot}</w:footnotes>")));
    }
    if !hdr.is_empty() {
        ct.push_str(&format!("<Override PartName=\"/word/header1.xml\" ContentType=\"{wml}.header+xml\"/>"));
        rels.push_str(&format!("<Relationship Id=\"rId4\" Type=\"{rel}/header\" Target=\"header1.xml\"/>"));
        files.push(("word/header1.xml".into(), format!("{x}<w:hdr {W}>{hdr}</w:hdr>")));
        sect = "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"rId4\"/><w:pgSz w:w=\"12240\" w:h=\"15840\"/></w:sectPr>".into();
    }
    files.push(("[Content_Types].xml".into(), format!("{ct}</Types>")));
    files.push(("_rels/.rels".into(), format!("{x}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{rel}/officeDocument\" Target=\"word/document.xml\"/></Relationships>")));
    files.push(("word/_rels/document.xml.rels".into(), format!("{rels}</Relationships>")));
    files.push(("word/document.xml".into(), format!("{x}<w:document {W}><w:body>{body}{sect}</w:body></w:document>")));
    files.push(("word/numbering.xml".into(), format!("{x}<w:numbering {W}>{numbering}</w:numbering>")));
    files.push(("word/styles.xml".into(), format!("{x}<w:styles {W}><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>{styles}</w:styles>")));
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut out);
        for (n, data) in &files {
            w.start_file(n.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(data.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }
    out.into_inner()
}

/// The fixtures: name, the file, what a word processor shows (LibreOffice
/// 25 for all of them but `first_level2`, see there).
fn fixtures() -> Vec<(&'static str, Vec<u8>, Vec<&'static str>)> {
    // lists 5, 7 and 8 are one list of Word (abstractNum 0); 7 says that
    // it starts at 1; 6 is the bullets
    let n = [abs(0, 1), bullets(), num(5, 0, ""), num(6, 9, ""), num(7, 0, &over(0, 1)), num(8, 0, "")].concat();
    let plain = |t: &str| p(t, None, "");
    let mut v = vec![];
    // behind another list: the first level goes on, the second starts at a) again
    v.push((
        "after_list",
        docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 1), it("X", 6, 0), it("D", 5, 0), it("E", 5, 1), it("F", 5, 1), it("G", 5, 0)].concat(), &n, "", "", ""),
        vec!["1.A", "a)B", "b)C", "-X", "2.D", "a)E", "b)F", "3.G"],
    ));
    v.push((
        "after_plain",
        docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 1), plain("plain"), plain("more"), it("D", 5, 0), it("E", 5, 1), it("G", 5, 0)].concat(), &n, "", "", ""),
        vec!["1.A", "a)B", "b)C", "plain", "more", "2.D", "a)E", "3.G"],
    ));
    // a table between, with another list and the list itself in its cells
    v.push((
        "table_between",
        docx(&[it("A", 5, 0), it("B", 5, 1), table(&[[it("X", 6, 0), it("Y", 6, 0)].concat(), [it("T1", 5, 0), it("T2", 5, 1)].concat()]), it("D", 5, 0), it("E", 5, 1)].concat(), &n, "", "", ""),
        vec!["1.A", "a)B", "-X", "-Y", "2.T1", "a)T2", "3.D", "a)E"],
    ));
    // a list that starts again (w:startOverride) does so once; behind it
    // the lists of the same abstractNum count on together
    v.push((
        "override",
        docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 0), plain("plain"), it("R1", 7, 0), it("R1a", 7, 1), it("R2", 7, 0), plain("more"), it("back5", 5, 0), it("back5a", 5, 1), it("back7", 7, 0)].concat(), &n, "", "", ""),
        vec!["1.A", "a)B", "2.C", "plain", "1.R1", "a)R1a", "2.R2", "more", "3.back5", "a)back5a", "4.back7"],
    ));
    // two lists of one abstractNum, neither saying where it starts: one list
    v.push((
        "shared_abstract",
        docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 0), plain("plain"), it("S1", 8, 0), it("S1a", 8, 1), it("S2", 8, 0), it("back5", 5, 0)].concat(), &n, "", "", ""),
        vec!["1.A", "a)B", "2.C", "plain", "3.S1", "a)S1a", "4.S2", "5.back5"],
    ));
    // taken up again on the second level: it goes on there, and starts
    // at a) under the next number
    v.push((
        "sub_continued",
        docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 1), it("X", 6, 0), it("D", 5, 1), it("E", 5, 0), it("F", 5, 1)].concat(), &n, "", "", ""),
        vec!["1.A", "a)B", "b)C", "-X", "c)D", "2.E", "a)F"],
    ));
    // … three levels deep
    v.push((
        "deep_continued",
        docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 1), it("c1", 5, 2), it("X", 6, 0), it("c2", 5, 2), it("D", 5, 1), it("d1", 5, 2), it("E", 5, 0), it("F", 5, 1), it("f1", 5, 2)].concat(), &n, "", "", ""),
        vec!["1.A", "a)B", "b)C", "i.c1", "-X", "ii.c2", "c)D", "i.d1", "2.E", "a)F", "i.f1"],
    ));
    // a second level that starts at e): it goes on behind the other
    // list, and starts at e) again every time
    let n5 = [abs(0, 5), bullets(), num(5, 0, ""), num(6, 9, "")].concat();
    v.push((
        "sub_start5",
        docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 1), it("X", 6, 0), it("D", 5, 1), it("E", 5, 0), it("F", 5, 1), it("X", 6, 0), it("G", 5, 0), it("H", 5, 1)].concat(), &n5, "", "", ""),
        vec!["1.A", "e)B", "f)C", "-X", "g)D", "2.E", "e)F", "-X", "3.G", "e)H"],
    ));
    // a start set for the second level alone: once, then a) again
    let n3 = [abs(0, 1), num(7, 0, &over(1, 3))].concat();
    v.push(("override_sub", docx(&[it("A", 7, 0), it("B", 7, 1), it("C", 7, 1), it("D", 7, 0), it("E", 7, 1)].concat(), &n3, "", "", ""), vec!["1.A", "c)B", "d)C", "2.D", "a)E"]));
    // a list that writes a level anew for itself (w:lvl in w:lvlOverride):
    // its pattern; it goes on counting (the start of such a level sets no number)
    let n4 = [abs(0, 1), bullets(), num(5, 0, ""), num(7, 0, &format!("<w:lvlOverride w:ilvl=\"0\">{}</w:lvlOverride>", lvl(0, "upperRoman", "(%1)", 4, "")))].concat();
    v.push(("override_lvl", docx(&[it("A", 5, 0), it("B", 5, 0), plain("plain"), it("R1", 7, 0), it("R1a", 7, 1), it("R2", 7, 0)].concat(), &n4, "", "", ""), vec!["1.A", "2.B", "plain", "(III)R1", "a)R1a", "(IV)R2"]));
    // lists paragraph styles bring (headings with numbers, List Bullet);
    // numId 0 in the paragraph takes the number away
    let nh = format!("<w:abstractNum w:abstractNumId=\"0\"><w:multiLevelType w:val=\"multilevel\"/>{}{}</w:abstractNum>{}{}{}", lvl(0, "decimal", "%1.", 1, "<w:pStyle w:val=\"H1\"/>"), lvl(1, "decimal", "%1.%2", 1, "<w:pStyle w:val=\"H2\"/>"), bullets(), num(5, 0, ""), num(6, 9, ""));
    let st = "<w:style w:type=\"paragraph\" w:styleId=\"H1\"><w:name w:val=\"heading 1\"/><w:pPr><w:numPr><w:numId w:val=\"5\"/></w:numPr></w:pPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"H2\"><w:name w:val=\"heading 2\"/><w:pPr><w:numPr><w:ilvl w:val=\"1\"/><w:numId w:val=\"5\"/></w:numPr></w:pPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"LB\"><w:name w:val=\"List Bullet\"/><w:pPr><w:numPr><w:numId w:val=\"6\"/></w:numPr></w:pPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"LB2\"><w:name w:val=\"List Bullet Mine\"/><w:basedOn w:val=\"LB\"/></w:style>";
    v.push((
        "style_numbers",
        docx(&[p("One", None, "H1"), p("Sub", None, "H2"), plain("text"), p("dot", None, "LB"), p("dot2", None, "LB2"), p("Sub2", None, "H2"), p("Two", None, "H1"), p("nonum", Some((0, 0)), "H1"), p("Sub3", None, "H2")].concat(), &nh, st, "", ""),
        vec!["1.One", "1.1Sub", "text", "-dot", "-dot2", "1.2Sub2", "2.Two", "nonum", "2.1Sub3"],
    ));
    // a list whose first item is on its second level.  (LibreOffice
    // counts the item above it that is not there and shows `2.A`; we
    // show 1., as before this round.)
    v.push(("first_level2", docx(&[it("B", 5, 1), it("C", 5, 1), it("A", 5, 0), it("D", 5, 1), it("E", 5, 2), it("F", 5, 0)].concat(), &n, "", "", ""), vec!["a)B", "b)C", "1.A", "a)D", "i.E", "2.F"]));
    v
}

/// Files for a look in LibreOffice (by hand): `test-out/r211/FE/lo2`.
#[test]
#[ignore]
fn fe_write_for_lo() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-out").join("r211").join("FE").join("lo2");
    let _ = std::fs::create_dir_all(&dir);
    for (name, bytes, want) in fixtures() {
        std::fs::write(dir.join(format!("{name}.docx")), bytes).unwrap();
        std::fs::write(dir.join(format!("{name}.want")), want.join("\n")).unwrap();
    }
    std::fs::write(dir.join("notes.docx"), notes_docx()).unwrap();
    setup();
    for (name, d) in style_docs() {
        std::fs::write(dir.join(format!("{name}_w.docx")), crate::docx::write_docx(&d).unwrap()).unwrap();
        std::fs::write(dir.join(format!("{name}_w.want")), shown(&d).join("\n")).unwrap();
    }
}

/// A Word list reads with the numbers Word shows, whatever stands
/// between its items.
#[test]
fn a_word_list_reads_with_the_numbers_word_shows() {
    setup();
    for (name, bytes, want) in fixtures() {
        let d = crate::docx::read_docx(&bytes).unwrap();
        assert_eq!(shown(&d), want, "{name}");
        // and what we write of it reads the same: our own part, the Word
        // part alone, OpenDocument, RTF
        assert_eq!(shown(&crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap()), want, "{name}: .docx");
        assert_eq!(shown(&crate::docx::tests::as_foreign(&d).1), want, "{name}: the Word part");
        if !name.contains("table") {
            assert_eq!(shown(&crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap()), want, "{name}: .odt");
            assert_eq!(shown(&crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap()), want, "{name}: .rtf");
        }
    }
}

/// A paragraph style whose list shows nothing on its level (headings
/// tied to a list without numbers) brings no number and no indent.
#[test]
fn a_style_list_that_shows_nothing_adds_nothing() {
    setup();
    let n = format!("<w:abstractNum w:abstractNumId=\"0\"><w:multiLevelType w:val=\"multilevel\"/>{}</w:abstractNum>{}", lvl(0, "none", "", 1, "<w:pStyle w:val=\"H1\"/>"), num(5, 0, ""));
    let st = "<w:style w:type=\"paragraph\" w:styleId=\"H1\"><w:name w:val=\"heading 1\"/><w:pPr><w:numPr><w:numId w:val=\"5\"/></w:numPr></w:pPr></w:style>";
    let d = crate::docx::read_docx(&docx(&[p("One", None, "H1"), p("text", None, "")].concat(), &n, st, "", "")).unwrap();
    assert_eq!(shown(&d), ["One", "text"]);
    assert!(!d.els.iter().any(|e| matches!(e, El::Code(Code::ParNum(_) | Code::ParNumDef(_) | Code::Tab | Code::Indent))), "{:?}", d.els);
}

/// A list that was read right before reads with the same codes: one
/// definition where the list begins, one where it is taken up again.
#[test]
fn a_simple_list_reads_with_the_codes_it_had() {
    setup();
    let n = [abs(0, 1), bullets(), num(5, 0, ""), num(6, 9, "")].concat();
    let defs = |d: &Document| d.els.iter().filter_map(|e| if let El::Code(Code::ParNumDef(def)) = e { Some(def.levels.iter().take(3).map(|l| l.start).collect::<Vec<_>>()) } else { None }).collect::<Vec<_>>();
    // one list
    let d = crate::docx::read_docx(&docx(&[it("A", 5, 0), it("B", 5, 1), it("C", 5, 0), p("plain", None, ""), it("D", 5, 0)].concat(), &n, "", "", "")).unwrap();
    assert_eq!(defs(&d), [vec![1, 1, 1]]);
    assert_eq!(shown(&d), ["1.A", "a)B", "2.C", "plain", "3.D"]);
    // bullets between: the list starts at 3 behind them
    let d = crate::docx::read_docx(&docx(&[it("A", 5, 0), it("C", 5, 0), it("X", 6, 0), it("D", 5, 0), it("E", 5, 1)].concat(), &n, "", "", "")).unwrap();
    assert_eq!(defs(&d), [vec![1, 1, 1], vec![1, 1, 1], vec![3, 1, 1]]);
    // taken up below the first level: the numbers set, and before the
    // next number above a definition that goes on
    let d = crate::docx::read_docx(&docx(&[it("A", 5, 0), it("B", 5, 1), it("X", 6, 0), it("C", 5, 1), it("c", 5, 2), it("D", 5, 1), it("E", 5, 0), it("F", 5, 1)].concat(), &n, "", "", "")).unwrap();
    assert_eq!(defs(&d), [vec![1, 1, 1], vec![1, 1, 1], vec![2, 2, 1], vec![2, 1, 1]]);
    assert_eq!(shown(&d), ["1.A", "a)B", "-X", "b)C", "i.c", "c)D", "2.E", "a)F"]);
}

fn notes_docx() -> Vec<u8> {
    let n = [abs(0, 1), bullets(), num(5, 0, ""), num(6, 9, "")].concat();
    let note = |i: u8, b: &str| format!("<w:footnote w:id=\"{i}\">{b}</w:footnote>");
    let r = |i: u8| format!("<w:r><w:footnoteReference w:id=\"{i}\"/></w:r>");
    let body = format!("<w:p><w:r><w:t>text</w:t></w:r>{}<w:r><w:t> more</w:t></w:r>{}</w:p>{}{}", r(1), r(2), it("A", 5, 0), it("B", 5, 0));
    // (the first paragraph of a note: its number mark and plain text)
    let first = "<w:p><w:r><w:footnoteRef/></w:r><w:r><w:t xml:space=\"preserve\"> note</w:t></w:r></w:p>";
    docx(&body, &n, "", &[note(1, &[first.to_string(), it("n1", 5, 0), it("n2", 5, 0), it("nb", 6, 0)].concat()), note(2, &[first.to_string(), it("m1", 5, 0), it("m2", 5, 1)].concat())].concat(), &[it("h1", 5, 0), it("h2", 5, 0), it("hb", 6, 0)].concat())
}

/// Lists in footnotes and in a header: the pattern of the list (a bullet
/// was read as `1.`), the numbers going on from one note to the next,
/// the text, the notes and the header each counting for themselves
/// (so LibreOffice 25 shows this file).
#[test]
fn lists_in_notes_and_headers_have_their_pattern() {
    setup();
    let d = crate::docx::read_docx(&notes_docx()).unwrap();
    assert_eq!(shown(&d), ["text{note/1.n1/2.n2/-nb}more{note/3.m1/a)m2}", "1.A", "2.B"]);
    assert_eq!(header(&d).as_deref(), Some("1.h1/2.h2/-hb"));
    // written and read again: our own part and the Word part alone
    let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!(shown(&back), shown(&d));
    let (xml, word) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains(">1.</w:t><w:tab/><w:t xml:space=\"preserve\">n1<") && xml.contains(">a)</w:t>") && xml.contains(">-</w:t><w:tab/><w:t xml:space=\"preserve\">hb<"), "{xml}");
    assert_eq!(shown(&word), shown(&d));
    assert_eq!(header(&word), header(&d));
}

fn c(code: Code) -> El {
    El::Code(code)
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { c(Code::HRt) } else { El::Ch(ch) }).collect()
}

/// Documents with numbers that styles bring: at the start of the
/// paragraph, behind text of the paragraph, behind text of the style.
fn style_docs() -> Vec<(&'static str, Document)> {
    let style = |name: &str, kind: StyleKind, on: Vec<El>| StyleDef { name: name.into(), kind, on, off: vec![], enter: EnterAction::HRt, ..Default::default() };
    let num = || vec![c(Code::ParNum(Some(1))), El::Ch(' ')];
    let on = |n: &str| c(Code::StyleOn(n.into()));
    let off = |n: &str| c(Code::StyleOff(n.into()));
    let mut v = vec![];
    for (name, kind) in [("paired", StyleKind::Paired), ("para", StyleKind::Paragraph), ("char", StyleKind::Character)] {
        let mut d = Document::new();
        d.styles.push(style("Num", kind, num()));
        d.styles.push(style("Art", kind, [text("Article "), num()].concat()));
        d.els = [
            vec![c(Code::ParNumDef(crate::styles::preset(1)))],
            // the number first in its paragraph: an item of the list
            vec![on("Num")], text("one"), vec![off("Num")], text("\n"),
            // behind text of the paragraph
            text("See "), vec![on("Num")], text("two"), vec![off("Num")], text("\n"),
            // behind text of the style
            vec![on("Art")], text("three"), vec![off("Art")], text("\n"),
            // a number of the text, then one of a style in the same paragraph
            vec![c(Code::ParNum(Some(1))), c(Code::Indent)], text("four and "), vec![on("Num")], text("five"), vec![off("Num")], text("\n"),
            // and the list goes on behind them
            vec![c(Code::ParNum(Some(1))), c(Code::Indent)], text("six"),
        ]
        .concat();
        v.push((name, d));
    }
    // an open style with a number behind its own text
    let mut d = Document::new();
    d.styles.push(style("Open", StyleKind::Open, [text("Part "), num()].concat()));
    d.els = [vec![c(Code::OpenStyle("Open".into()))], text("one\n"), text("then "), vec![c(Code::OpenStyle("Open".into()))], text("two\n"), vec![c(Code::ParNum(Some(1))), c(Code::Indent)], text("three")].concat();
    v.push(("open", d));
    v
}

/// A number a style brings behind text is in the Word part of a .docx,
/// as the text it shows; nothing Word shows is missing, and the items
/// behind it count on from it.
#[test]
fn a_number_a_style_brings_behind_text_reaches_word() {
    setup();
    for (name, d) in style_docs() {
        let want = shown(&d);
        if name == "open" {
            assert_eq!(want, ["PartI.one", "thenPartII.two", "III.three"]);
        } else {
            assert_eq!(want, ["I.one", "SeeII.two", "ArticleIII.three", "IV.fourandV.five", "VI.six"], "{name}");
        }
        let (xml, word) = crate::docx::tests::as_foreign(&d);
        assert_eq!(shown(&word), want, "{name}: {xml}");
        // our own part holds the document as it is
        assert_eq!(crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap().els, d.els, "{name}");
        // (the other formats, as before)
        assert_eq!(shown(&crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap()), want, "{name}: .odt");
        assert_eq!(shown(&crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap()), want, "{name}: .rtf");
    }
}
