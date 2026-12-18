//! Round 2.0.11, helper FB: fixes after the review of the paragraph
//! numbers in the file formats and of the layout of notes and headers.
#![allow(clippy::all)]

use crate::doc::*;
use crate::styles::GO_ON;
use crate::x6r210_tests::oracle;

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

fn c(code: Code) -> El {
    El::Code(code)
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { c(Code::HRt) } else if ch == '\t' { c(Code::Tab) } else { El::Ch(ch) }).collect()
}

fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    d.els = els;
    d
}

/// The text of a document as it shows: paragraph numbers and styles
/// expanded, a tab or indent as `>`, the end of a paragraph as a new
/// line, a note as `{its text}`.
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
            El::Code(Code::Cell) => s.push('|'),
            El::Code(Code::Row) => s.push('\n'),
            El::Code(Code::Note { els, .. }) => {
                let els = crate::styles::nested_numbers_as_text(d, els).unwrap_or_else(|| els.clone());
                s.push_str(&format!("{{{}}}", els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect::<String>()));
            }
            _ => {}
        }
    }
    s
}

/// The lines of `shown` without their tabs and spaces.
fn numbers(d: &Document) -> Vec<String> {
    shown(d).lines().map(|l| l.replace(['>', '^'], " ").split_whitespace().collect::<Vec<_>>().join("")).filter(|l| !l.is_empty()).collect()
}

/// A numbered paragraph on `l`: indents, the number, an indent, the text.
fn n(l: u8, t: &str) -> Vec<El> {
    let mut v = vec![c(Code::Indent); l as usize - 1];
    v.extend([c(Code::ParNum(Some(l))), c(Code::Indent)]);
    v.extend(text(t));
    v.push(c(Code::HRt));
    v
}

fn go_on(preset: usize) -> ParNumDef {
    let mut d = crate::styles::preset(preset);
    for l in d.levels.iter_mut() {
        l.start = GO_ON;
    }
    d
}

fn through_word(d: &Document) -> Document {
    crate::docx::tests::as_foreign(d).1
}
fn through_odt(d: &Document) -> Document {
    crate::odt::read_odt(&crate::odt::write_odt(d).unwrap()).unwrap()
}
fn through_rtf(d: &Document) -> Document {
    crate::rtf::read(crate::export::to_rtf(d).as_bytes()).unwrap()
}
fn through_wp5(d: &Document) -> Document {
    crate::wp5::read(&crate::wp5w::write(d)).unwrap()
}

/// The reviewer's shapes: presets, starts 0 (as 1), 1, 2, 5, 770 and
/// "go on", automatic and fixed levels 1 to 8, a definition in Initial
/// Codes, several definitions; `custom`: patterns of the user's own.
fn numdoc(seed: u64, custom: bool) -> Document {
    let mut r = oracle::Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..4 {
        r.next();
    }
    let def = |r: &mut oracle::Rng| {
        let mut d = crate::styles::preset(r.below(4));
        for l in d.levels.iter_mut() {
            if r.one_in(4) {
                l.start = [GO_ON, GO_ON, 2, 5, 770, 1, 0][r.below(7)];
            }
        }
        if custom && r.one_in(3) {
            let k = r.below(3);
            d.levels[k] = NumLevel { fmt: [NumFmt::Decimal, NumFmt::UpperLetter, NumFmt::LowerRoman][r.below(3)], text: ["C%1", "(%1)", "Sec %1:", "%1)", "[%1]"][r.below(5)].replace("%1", &format!("%{}", k + 1)), start: 1 + r.below(3) as u32 };
        }
        d
    };
    let mut d = Document::new();
    if r.one_in(4) {
        d.initial_codes.push(c(Code::ParNumDef(def(&mut r))));
    }
    let mut els = vec![];
    let count = 2 + r.below(14);
    for p in 0..count {
        if r.one_in(4) {
            els.push(c(Code::ParNumDef(def(&mut r))));
        }
        if r.one_in(5) {
            els.extend(text(&format!("plain{p}")));
        } else {
            let tabs = [0, 0, 1, 1, 2, 3][r.below(6)];
            for _ in 0..tabs {
                els.push(c(if r.one_in(2) { Code::Tab } else { Code::Indent }));
            }
            let level = if r.one_in(2) {
                None
            } else {
                let top = if r.one_in(6) { 8 } else { 3 };
                Some(1 + r.below(top) as u8)
            };
            els.push(c(Code::ParNum(level)));
            if r.one_in(2) {
                els.push(c(Code::Indent));
            } else {
                els.push(El::Ch(' '));
            }
            els.extend(text(&format!("p{p}")));
        }
        els.push(c(Code::HRt));
    }
    els.extend(text("end"));
    d.els = els;
    d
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

/// An OpenDocument text with these automatic styles and this body, read.
fn odt_of(styles: &str, body: &str) -> Document {
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:xml=\"http://www.w3.org/XML/1998/namespace\" office:version=\"1.3\"><office:automatic-styles>{styles}</office:automatic-styles><office:body><office:text>{body}</office:text></office:body></office:document-content>"
    );
    crate::odt::read_odt(&zip_of(&[("mimetype", "application/vnd.oasis.opendocument.text"), ("content.xml", &content)])).unwrap()
}

/// Files for a look in LibreOffice (by hand): `test-out/r211/FB/lo`.
#[test]
#[ignore]
fn fb_write_for_lo() {
    setup();
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-out").join("r211").join("FB").join("lo");
    let _ = std::fs::create_dir_all(&dir);
    let mut docs: Vec<(String, Document)> = vec![];
    for (name, d) in shapes() {
        docs.push((name.to_string(), d));
    }
    // (the shapes of the review that skip no level: those Word and
    // LibreOffice count as we do)
    for s in 0..600u64 {
        let d = numdoc(s, false);
        if !skips(&d) && docs.len() < 70 {
            docs.push((format!("s{s}"), d));
        }
    }
    for (name, d) in &docs {
        std::fs::write(dir.join(format!("{name}.odt")), crate::odt::write_odt(d).unwrap()).unwrap();
        std::fs::write(dir.join(format!("{name}_w.docx")), foreign_docx(d)).unwrap();
        std::fs::write(dir.join(format!("{name}_r.rtf")), crate::export::to_rtf(d)).unwrap();
        std::fs::write(dir.join(format!("{name}.want")), numbers(d).join("\n")).unwrap();
    }
}

/// The .docx without our own part: what Word and LibreOffice read.
fn foreign_docx(d: &Document) -> Vec<u8> {
    let bytes = crate::docx::write_docx(d).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let name = f.name().to_string();
        if name.starts_with("wp51/") {
            continue;
        }
        let mut buf = vec![];
        std::io::Read::read_to_end(&mut f, &mut buf).unwrap();
        out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut out, &buf).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// The shapes of the review: a definition that goes on, numbers behind
/// text, two in a paragraph, in a note and a header, a definition in
/// Initial Codes.
fn shapes() -> Vec<(&'static str, Document)> {
    let mut els = vec![c(Code::ParNumDef(crate::styles::preset(1)))];
    els.extend(n(1, "one"));
    els.extend(n(2, "a"));
    els.extend(n(2, "b"));
    els.push(c(Code::ParNumDef(go_on(1))));
    els.extend(n(2, "c"));
    els.extend(n(1, "two"));
    els.extend(n(2, "a2"));
    els.extend(text("end"));
    let goon = doc(els);
    let mut els = vec![c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: vec![c(Code::ParNum(Some(1))), El::Ch('h')] })];
    els.push(c(Code::ParNumDef(crate::styles::preset(1))));
    for t in ["one", "two"] {
        els.extend(text("Article "));
        els.push(c(Code::ParNum(Some(1))));
        els.extend(text(&format!(" {t}\n")));
    }
    els.push(c(Code::ParNum(Some(1))));
    els.extend(text(" three and "));
    els.push(c(Code::ParNum(Some(2))));
    els.extend(text(" inside"));
    els.push(c(Code::Note { kind: NoteKind::Foot, els: vec![c(Code::ParNum(Some(1))), El::Ch('n')] }));
    els.extend(text("\n"));
    els.extend(n(1, "four"));
    els.extend(text("end"));
    let behind = doc(els);
    let mut init = Document::new();
    init.initial_codes = vec![c(Code::ParNumDef(crate::styles::preset(0)))];
    init.els = n(1, "one");
    let mut bullet = Document::new();
    bullet.initial_codes = vec![c(Code::ParNumDef(crate::styles::preset(3)))];
    bullet.els = n(1, "dot");
    vec![("goon", goon), ("behind", behind), ("initdef", init), ("initbullet", bullet)]
}

/// Does a number of the document stand on a level whose level above has
/// no number yet in its list (an outline that skips a level)?
fn skips(d: &Document) -> bool {
    let mut counted = [false; 8];
    for (k, e) in d.els.iter().enumerate() {
        match e {
            El::Code(Code::ParNumDef(_)) => counted = [false; 8],
            El::Code(Code::ParNum(_)) => {
                let l = crate::styles::par_num_level(&d.els, k) as usize;
                if l > 1 && !counted[l - 2] {
                    return true;
                }
                counted[l - 1] = true;
                for c in counted[l..].iter_mut() {
                    *c = false;
                }
            }
            _ => {}
        }
    }
    false
}

// ------------------------------------------------------------- numbers

/// Point 1: a definition that goes on (0xFFFF in a 5.1 file) continues
/// the run of numbers it meets, and a level starts at 1 again when the
/// level above it counts: the same in the lists of Word, OpenDocument
/// and RTF as on our screen.
#[test]
fn a_definition_that_goes_on_restarts_its_sub_levels_in_every_format() {
    setup();
    for (name, d) in shapes() {
        let want = numbers(&d);
        assert_eq!(numbers(&through_word(&d)), want, "{name} docx");
        assert_eq!(numbers(&through_odt(&d)), want, "{name} odt");
        assert_eq!(numbers(&through_rtf(&d)), want, "{name} rtf");
        assert_eq!(numbers(&through_wp5(&d)), want, "{name} wp5");
    }
    assert_eq!(numbers(&shapes()[0].1), ["I.one", "A.a", "B.b", "C.c", "II.two", "A.a2", "end"]);
    // the review's own case: I. A. B., the definition, II., a second level
    let mut els = vec![c(Code::ParNumDef(crate::styles::preset(1)))];
    els.extend([n(1, "one"), n(2, "a"), n(2, "b")].concat());
    els.push(c(Code::ParNumDef(go_on(1))));
    els.extend([n(1, "two"), n(2, "a2"), n(3, "deep"), n(2, "b2")].concat());
    let d = doc(els);
    let want = ["I.one", "A.a", "B.b", "II.two", "A.a2", "1.deep", "B.b2"];
    assert_eq!(numbers(&d), want);
    for (name, back) in [("docx", through_word(&d)), ("odt", through_odt(&d)), ("rtf", through_rtf(&d)), ("wp5", through_wp5(&d))] {
        assert_eq!(numbers(&back), want, "{name}");
    }
    // what the lists say: the list of the definition starts its second
    // level at 3 (C. would come next), and a new list begins at II. whose
    // second level starts at 1
    let flat = crate::styles::numbered_flat(&d).unwrap();
    let starts: Vec<[u32; 2]> = flat.els.iter().filter_map(|e| if let El::Code(Code::ParNumDef(x)) = e { Some([x.levels[0].start, x.levels[1].start]) } else { None }).collect();
    assert_eq!(starts, [[1, 1], [2, 3], [2, 1]]);
    assert!(flat.els.iter().all(|e| !matches!(e, El::Code(Code::ParNumDef(x)) if x.levels.iter().any(|l| l.start == GO_ON))));
    // a start of 770 on the level that goes on: no long row of letters
    let mut def = go_on(1);
    def.levels[1].start = 770;
    let mut els = n(1, "one");
    els.push(c(Code::ParNumDef(def)));
    els.extend([n(1, "two"), n(2, "x"), n(1, "three"), n(2, "y")].concat());
    let d = doc(els);
    let want = numbers(&d);
    for (name, back) in [("docx", through_word(&d)), ("odt", through_odt(&d)), ("rtf", through_rtf(&d)), ("wp5", through_wp5(&d))] {
        assert_eq!(numbers(&back), want, "{name}");
    }
}

/// Point 1, the comparison: the numbers we show against the numbers our
/// own readers find in what each format got, over the shapes of the
/// review (3,000 documents; with patterns of the user's own, too).
#[test]
fn the_numbers_of_every_format_are_the_numbers_we_show() {
    setup();
    let mut bad: Vec<String> = vec![];
    for custom in [false, true] {
        for seed in 0..1500u64 {
            let d = numdoc(seed, custom);
            let want = numbers(&d);
            let native = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
            for (name, got) in [("wp5", through_wp5(&d)), ("docx own part", native), ("docx", through_word(&d)), ("odt", through_odt(&d)), ("rtf", through_rtf(&d))] {
                let g = numbers(&got);
                if g != want && bad.len() < 5 {
                    bad.push(format!("{name} seed {seed} custom {custom}\n  codes {}\n  want {want:?}\n  got  {g:?}", crate::ui::els_to_prompt(&d.els)));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Point 2: "go on" is the value a 5.1 file has for it, 0xFFFF; a start
/// of 0 is a start of 1, as up to 2.0.10.
#[test]
fn a_start_of_0_is_1_and_go_on_is_what_5_1_writes() {
    setup();
    // typed as Starting Paragraph Number
    let mut def = crate::styles::preset(0);
    def.set_start_text("0");
    let mut els = n(1, "a");
    els.push(c(Code::ParNumDef(def.clone())));
    els.extend(n(1, "b"));
    assert_eq!(numbers(&doc(els)), ["I.a", "1.b"]);
    assert_eq!(def.start_text(), "1");
    // a definition as 2.0.10 kept it in a .docx (a Word list with w:start="0")
    let kept = crate::styles::def_to_str(&def);
    assert!(kept.starts_with("10\u{1e}"), "{kept:?}");
    let back = crate::styles::str_to_def(&kept);
    let mut els = n(1, "a");
    els.push(c(Code::ParNumDef(back)));
    els.extend(n(1, "b"));
    let d = doc(els);
    assert_eq!(numbers(&d), ["I.a", "1.b"]);
    for (name, back) in [("docx", through_word(&d)), ("odt", through_odt(&d)), ("rtf", through_rtf(&d)), ("wp5", through_wp5(&d))] {
        assert_eq!(numbers(&back), ["I.a", "1.b"], "{name}");
    }
    // a 5.1 file: 0xFFFF for every level of a definition that goes on,
    // and so it comes back; through our own part of a .docx too
    let mut els = n(1, "a");
    els.push(c(Code::ParNumDef(go_on(0))));
    els.extend(n(1, "b"));
    let d = doc(els);
    assert_eq!(numbers(&d), ["I.a", "2.b"]);
    let bytes = crate::wp5w::write(&d);
    let at = bytes.windows(4).position(|w| w == [0xD2, 0x02, 0x8C, 0x00]).unwrap();
    assert!(bytes[at + 68..at + 84].iter().all(|b| *b == 0xFF));
    let is_go_on = |d: &Document| d.els.iter().any(|e| matches!(e, El::Code(Code::ParNumDef(x)) if x.levels.iter().all(|l| l.start == GO_ON)));
    assert!(is_go_on(&crate::wp5::read(&bytes).unwrap()));
    let native = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert!(is_go_on(&native));
    assert_eq!(numbers(&native), ["I.a", "2.b"]);
    // what 2.0.10 made of such a 5.1 file (a start of 65535, shown as
    // that number) and saved: it goes on now
    let kept = crate::styles::def_to_str(&crate::styles::preset(0)).replace("1\u{1e}", "65535\u{1e}");
    assert!(kept.starts_with("165535\u{1e}%1.\u{1f}a65535\u{1e}"), "{kept:?}");
    let from_2_0_10 = crate::styles::str_to_def(&kept);
    assert!(from_2_0_10.levels.iter().all(|l| l.start == GO_ON));
    let mut els = n(1, "a");
    els.push(c(Code::ParNumDef(from_2_0_10)));
    els.extend(n(1, "b"));
    assert_eq!(numbers(&doc(els)), ["I.a", "2.b"]);
    // the Define screen shows 1 for it, as 5.1 does (measured, FBdef1),
    // and a number typed there is a start
    assert_eq!(go_on(1).start_text(), "1");
    let mut typed = go_on(1);
    typed.set_start_text("3.2");
    assert_eq!(typed.levels.iter().map(|l| l.start).collect::<Vec<_>>(), [3, 2, 1, 1, 1, 1, 1, 1]);
    typed.set_start_text("65535");
    assert_ne!(typed.levels[0].start, GO_ON);
}

fn odt_list_styles() -> String {
    let level = |n: u32, more: &str| format!("<text:list-level-style-number text:level=\"{n}\" {more}><style:list-level-properties text:list-level-position-and-space-mode=\"label-alignment\"><style:list-level-label-alignment text:label-followed-by=\"listtab\"/></style:list-level-properties></text:list-level-style-number>");
    let bullet = |n: u32| format!("<text:list-level-style-bullet text:level=\"{n}\" text:bullet-char=\"\u{2022}\"/>");
    format!("<text:list-style style:name=\"L1\">{}{}</text:list-style><text:list-style style:name=\"L2\">{}{}</text:list-style>", level(1, "style:num-suffix=\".\" style:num-format=\"1\""), level(2, "style:num-suffix=\".\" style:num-format=\"a\""), bullet(1), bullet(2))
}

/// Point 3: an OpenDocument list that continues an earlier one behind
/// another list goes on counting.
#[test]
fn an_odt_list_continued_behind_another_list_goes_on() {
    setup();
    let styles = odt_list_styles();
    let p = |t: &str| format!("<text:p>{t}</text:p>");
    let item = |t: &str| format!("<text:list-item>{}</text:list-item>", p(t));
    let sub = |t: &str, u: &str| format!("<text:list-item>{}<text:list>{}</text:list></text:list-item>", p(t), item(u));
    // by the id of the list
    let b = format!("<text:list xml:id=\"list1\" text:style-name=\"L1\">{}{}</text:list><text:list xml:id=\"list2\" text:style-name=\"L2\">{}{}</text:list><text:list xml:id=\"list3\" text:continue-list=\"list1\" text:style-name=\"L1\">{}</text:list>{}", item("one"), item("two"), item("dot"), item("dot2"), item("three"), p("end"));
    assert_eq!(numbers(&odt_of(&styles, &b)), ["1.one", "2.two", "\u{2022}dot", "\u{2022}dot2", "3.three", "end"]);
    // a list that continues one that itself continued the first; a second
    // level that goes on, and starts at a. again under the next number
    let b = format!(
        "<text:list xml:id=\"a\" text:style-name=\"L1\">{}</text:list><text:list xml:id=\"x\" text:style-name=\"L2\">{}</text:list><text:list xml:id=\"b\" text:continue-list=\"a\" text:style-name=\"L1\">{}</text:list><text:list xml:id=\"y\" text:style-name=\"L2\">{}</text:list><text:list xml:id=\"c\" text:continue-list=\"b\" text:style-name=\"L1\"><text:list-item><text:list>{}</text:list></text:list-item>{}</text:list>",
        item("one"),
        item("dot"),
        sub("two", "sub a"),
        item("dot"),
        item("sub b"),
        sub("three", "sub a again")
    );
    assert_eq!(numbers(&odt_of(&styles, &b)), ["1.one", "\u{2022}dot", "2.two", "a.suba", "\u{2022}dot", "b.subb", "3.three", "a.subaagain"]);
    // text:continue-numbering: with the list before it of the same style,
    // text between them or not; without either the list starts again
    let b = format!("<text:list text:style-name=\"L1\">{}{}</text:list>{}<text:list text:continue-numbering=\"true\" text:style-name=\"L1\">{}</text:list><text:list text:style-name=\"L1\">{}</text:list>", item("one"), item("two"), p("between"), item("three"), item("again"));
    assert_eq!(numbers(&odt_of(&styles, &b)), ["1.one", "2.two", "between", "3.three", "1.again"]);
    // what we write ourselves comes back the same, a bullet list between
    let mut els = vec![c(Code::ParNumDef(crate::styles::preset(0)))];
    els.extend([n(1, "one"), n(2, "sub")].concat());
    els.push(c(Code::ParNumDef(crate::styles::preset(3))));
    els.extend(n(1, "dot"));
    let mut on = crate::styles::preset(0);
    on.levels[0].start = 2;
    els.push(c(Code::ParNumDef(on)));
    els.extend(n(1, "two"));
    let d = doc(els);
    assert_eq!(numbers(&through_odt(&d)), numbers(&d));
}

/// Point 4: a number that cannot be the number of a list item (behind
/// text, a second one in its paragraph, in a note or a header) is written
/// as the text it shows; nothing is dropped, and the list items behind it
/// count on from it.
#[test]
fn a_number_behind_text_is_written_as_its_text() {
    setup();
    let d = shapes().into_iter().find(|x| x.0 == "behind").unwrap().1;
    let want = ["ArticleI.one", "ArticleII.two", "III.threeandA.inside{I.n}", "IV.four", "end"];
    assert_eq!(numbers(&d), want);
    let (xml, word) = crate::docx::tests::as_foreign(&d);
    assert_eq!(numbers(&word), want);
    assert!(xml.contains("Article I. one") && xml.contains("three and A. inside"), "{xml}");
    let fodt = crate::odt::write_fodt(&d);
    assert!(fodt.contains("Article I. one") && fodt.contains("three and A. inside") && fodt.contains(">I.h<"), "{fodt}");
    assert_eq!(numbers(&through_odt(&d)), want);
    let rtf = crate::export::to_rtf(&d);
    assert!(rtf.contains("Article I. one") && rtf.contains("{\\listtext III.}") && rtf.contains("{\\listtext IV.}"), "{rtf}");
    assert_eq!(numbers(&through_rtf(&d)), want);
    assert_eq!(numbers(&through_wp5(&d)), want);
    // the header and the note: their numbers as text in the Word part
    let hdr = |d: &Document| d.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect::<String>()) } else { None });
    assert_eq!(hdr(&word).as_deref(), Some("I.h"));
    assert_eq!(hdr(&through_odt(&d)).as_deref(), Some("I.h"));
    // numbers in the cells of a table
    let item = |t: &str| format!("<text:list-item><text:p>{t}</text:p></text:list-item>");
    let b = format!("<text:p>before</text:p><table:table><table:table-column/><table:table-column/><table:table-row><table:table-cell><text:list text:style-name=\"L1\">{}{}</text:list></table:table-cell><table:table-cell><text:p>right</text:p></table:table-cell></table:table-row></table:table><text:list text:style-name=\"L1\">{}</text:list><text:p>after</text:p>", item("c1"), item("c2"), item("after table"));
    let d = odt_of(&odt_list_styles(), &b);
    let want = numbers(&d);
    assert!(want.iter().any(|l| l.contains("1.c1")) && want.iter().any(|l| l.contains("2.c2")), "{want:?}");
    for (name, back) in [("docx", through_word(&d)), ("odt", through_odt(&d)), ("rtf", through_rtf(&d)), ("wp5", through_wp5(&d))] {
        assert_eq!(numbers(&back), want, "{name}");
    }
    // an empty last paragraph behind a list item is no item (RTF)
    let rtf = crate::export::to_rtf(&doc(n(1, "one")));
    assert!(rtf.ends_with("one\\par\n\\pard\\par\n}"), "{}", &rtf[rtf.len() - 60..]);
}

/// Point 5: a definition in Initial Codes is the list of the Word part.
#[test]
fn a_definition_in_initial_codes_reaches_word() {
    setup();
    for (name, d) in shapes().into_iter().filter(|x| x.0.starts_with("init")) {
        let bytes = foreign_docx(&d);
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut z.by_name("word/numbering.xml").unwrap(), &mut xml).unwrap();
        let first = &xml[xml.find("<w:lvl w:ilvl=\"0\">").unwrap()..xml.find("<w:lvl w:ilvl=\"1\">").unwrap()];
        if name == "initdef" {
            assert!(first.contains("<w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/>"), "{first}");
            assert_eq!(numbers(&through_word(&d)), ["1.one"]);
        } else {
            assert!(first.contains("<w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"\u{2022}\"/>"), "{first}");
            assert_eq!(numbers(&through_word(&d)), ["\u{2022}dot"]);
        }
        assert_eq!(numbers(&through_odt(&d)), numbers(&d));
        assert_eq!(numbers(&through_rtf(&d)), numbers(&d));
    }
}

/// Point 6: a list whose pattern 5.1 cannot hold is written to a 5.1
/// file as the text of its numbers, and the report says so; the four
/// formats of the Define screen are held, wherever they start.
#[test]
fn a_list_5_1_cannot_hold_is_text_in_a_5_1_file() {
    setup();
    // as lists of Word and OpenDocument come: something before the
    // number of a first level the others hang on (5.1 would repeat it:
    // `C1.1`), more than one character around a number
    let mut legal = crate::styles::preset(2);
    legal.levels[0].text = "C%1".into();
    let mut sec = crate::styles::preset(0);
    sec.levels[0].text = "Sec %1:".into();
    let mut els = vec![c(Code::ParNumDef(legal.clone()))];
    els.extend([n(1, "one"), n(2, "sub"), n(3, "deep"), n(1, "two")].concat());
    els.push(c(Code::ParNumDef(sec)));
    els.extend([n(1, "s"), n(2, "t")].concat());
    els.push(c(Code::ParNumDef(go_on(1))));
    els.extend([n(1, "goes on"), n(2, "under")].concat());
    let d = doc(els);
    let want = ["C1one", "1.1sub", "1.1.1deep", "C2two", "Sec1:s", "a.t", "II.goeson", "A.under"];
    assert_eq!(numbers(&d), want);
    let (bytes, lost) = crate::wp5w::report(&d);
    let back = crate::wp5::read(&bytes).unwrap();
    assert_eq!(numbers(&back), want);
    assert!(lost.iter().any(|l| l.starts_with("paragraph numbers of a list 5.1 cannot hold (written as text)") && l.ends_with("2")), "{lost:?}");
    // (text in the file: the numbers of the two lists are no codes there,
    // those of the list behind them are)
    assert_eq!(back.els.iter().filter(|e| matches!(e, El::Code(Code::ParNum(_)))).count(), 2);
    // the formats of the screen with any start: held, nothing reported
    for k in 0..4 {
        for start in [0, 1, 2, 5, 770, GO_ON] {
            let mut def = crate::styles::preset(k);
            for l in def.levels.iter_mut() {
                l.start = start;
            }
            assert!(crate::wp5w::holds_def(&def), "{k} {start}");
            let mut els = n(1, "x");
            els.push(c(Code::ParNumDef(def)));
            els.extend([n(1, "a"), n(2, "b"), n(3, "c"), n(1, "d")].concat());
            let d = doc(els);
            let (bytes, lost) = crate::wp5w::report(&d);
            assert!(lost.is_empty(), "{lost:?}");
            let back = crate::wp5::read(&bytes).unwrap();
            assert_eq!(numbers(&back), numbers(&d), "{k} {start}");
            assert_eq!(back.els.iter().filter(|e| matches!(e, El::Code(Code::ParNum(_)))).count(), 5);
        }
    }
    assert!(!crate::wp5w::holds_def(&legal));
}

// ---------------------------------------------------- notes and headers

use crate::keys::{Func as F, Input};
use crate::layout::{MonoMetrics, layout};
use crate::page::Page;
use crate::ui::Wp;

/// "Work Like", Headers and Footers Start with: 5.1 or 6.2.
fn like62(on: bool) {
    let mut s = crate::settings::Settings::default();
    crate::compat::set(&mut s, "headers", on);
    crate::compat::load(&s);
}

fn new_wp(boxes: bool) -> Wp {
    setup();
    like62(false);
    crate::dlg::set(boxes);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if boxes { "62" } else { "51" }.into();
    wp.settings.initial_codes.clear();
    wp.cwd = std::env::temp_dir();
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(Input::Char(ch));
    }
}

fn page_doc(els: Vec<Vec<El>>) -> Document {
    let mut d = Document::new();
    d.init.page_width = 10200;
    d.init.page_height = 13200;
    d.els = els.into_iter().flatten().collect();
    d
}

fn printed(d: &Document) -> Vec<Page> {
    let m = MonoMetrics;
    let l = layout(d, &m);
    match crate::page::print_document(d, &l) {
        Some(pd) => crate::page::build_pages(&pd, &layout(&pd, &m), &m),
        None => crate::page::build_pages(d, &l, &m),
    }
}

/// The screen column where `t` stands.
fn col_of(wp: &Wp, t: &str) -> usize {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
    rows.iter().find_map(|l| l.find(t).map(|b| l[..b].chars().count())).unwrap_or_else(|| panic!("{t} not on {rows:?}"))
}

/// Where the run that starts with `t` stands: (x, y).
fn at(p: &Page, t: &str) -> (i32, i32) {
    let r = p.runs.iter().find(|r| r.text.iter().collect::<String>().starts_with(t)).unwrap_or_else(|| panic!("no run {t:?} in {:?}", p.runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>()));
    (r.x, r.y)
}

/// Point 8: every way of opening a header, footer or note for editing
/// gives its editing screen what it prints with (`subedit::open_at`).
#[test]
fn every_way_of_opening_a_header_sets_what_it_starts_with() {
    let margins = Code::LRMargin { left: 2400, right: 2400 };
    let start = vec![c(margins.clone())];
    let body = |wp: &mut Wp| {
        wp.ed().insert_code(Code::LRMargin { left: 2400, right: 2400 });
        keys(wp, "Body");
    };
    // the 6.2 box: Create, then Edit
    let mut wp = new_wp(true);
    body(&mut wp);
    wp.push(crate::fmtbox62::hfw_box());
    keys(&mut wp, "11");
    if !wp.in_sub_editor() {
        wp.input(Input::Func(F::Enter));
    }
    assert!(wp.in_sub_editor());
    assert_eq!(wp.ed_ref().doc.nest_start, start);
    keys(&mut wp, "Head");
    // (the text stands at the margin of 2": ten columns right of where
    // the header of a document without the margin code stands)
    let col62 = col_of(&wp, "Head");
    let mut plain = new_wp(true);
    crate::subedit::open(&mut plain, "Header A", vec![], false, |_, _| {});
    keys(&mut plain, "Head");
    assert_eq!(col62, col_of(&plain, "Head") + 10);
    wp.input(Input::Func(F::Exit));
    assert!(!wp.in_sub_editor());
    wp.close_menus();
    wp.push(crate::fmtbox62::hfw_box());
    keys(&mut wp, "11");
    for _ in 0..3 {
        if !wp.in_sub_editor() {
            wp.input(Input::Func(F::Enter));
        }
    }
    if wp.in_sub_editor() {
        assert_eq!(wp.ed_ref().doc.nest_start, start);
        wp.input(Input::Func(F::Exit));
    }
    crate::dlg::set(false);
    // the macro commands of 6.x: create, edit; a note has nothing of the text's
    let mut wp = crate::mac6_tests::wp();
    like62(false);
    body(&mut wp);
    crate::mac6_tests::start(&mut wp, "HeaderA(Create!;AllPages!) Type(\"h\")");
    assert!(wp.in_sub_editor());
    assert_eq!(wp.ed_ref().doc.nest_start, start);
    crate::mac6_tests::start(&mut wp, "SubstructureExit HeaderA(Edit!)");
    assert!(wp.in_sub_editor());
    assert_eq!(wp.ed_ref().doc.nest_start, start);
    crate::mac6_tests::start(&mut wp, "SubstructureExit FooterB(Create!;AllPages!)");
    assert_eq!(wp.ed_ref().doc.nest_start, start);
    crate::mac6_tests::start(&mut wp, "SubstructureExit FootnoteCreate");
    assert!(wp.in_sub_editor() && wp.ed_ref().doc.nest_start.is_empty());
    crate::mac6_tests::start(&mut wp, "SubstructureExit");
    // a watermark starts with nothing; a header the plain `open` opens
    // takes the place of its own code, wherever the cursor is
    crate::subedit::open(&mut wp, "Watermark A", vec![], false, |_, _| {});
    assert!(wp.ed_ref().doc.nest_start.is_empty());
    wp.input(Input::Func(F::Exit));
    let mut wp = new_wp(false);
    let head = text("early");
    wp.ed().insert_code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: head.clone() });
    body(&mut wp);
    crate::subedit::open(&mut wp, "Header A", head, false, |_, _| {});
    assert!(wp.ed_ref().doc.nest_start.is_empty());
    wp.input(Input::Func(F::Exit));
    crate::subedit::open(&mut wp, "Header A", vec![], false, |_, _| {});
    assert_eq!(wp.ed_ref().doc.nest_start, start);
    wp.input(Input::Func(F::Exit));
    // the 6.2 way: the Initial Codes alone, whichever way it is opened
    like62(true);
    crate::subedit::open(&mut wp, "Header A", vec![], false, |_, _| {});
    assert!(wp.ed_ref().doc.nest_start.is_empty());
    wp.input(Input::Func(F::Exit));
    like62(false);
    // the 5.1 menu, and Switch to the other document and back
    let mut wp = new_wp(false);
    body(&mut wp);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "2312");
    assert!(wp.in_sub_editor());
    assert_eq!(wp.ed_ref().doc.nest_start, start);
    wp.input(Input::Func(F::Switch));
    wp.input(Input::Func(F::Switch));
    if wp.in_sub_editor() {
        assert_eq!(wp.ed_ref().doc.nest_start, start);
    }
}

/// Point 9: a settings file written before the row "Headers and Footers
/// Start with" existed.
#[test]
fn everything_like_6_2_stays_everything_like_6_2() {
    setup();
    use crate::settings::Settings;
    // as 2.0.10 wrote "Everything like WordPerfect 6.2"
    let all62 = "interface=62\nformula_order=62\nlike_codes=62\nlike_digits=62\nlike_macros=62\nlike_merge=62\nlike_newdoc=62\nlike_rightclick=62\nlike_shortcuts=62\n";
    let s = Settings::parse(all62);
    assert!(crate::compat::get(&s, "headers"));
    assert_eq!(crate::compat::summary(&s), "WordPerfect 6.2");
    // "Everything like 5.1" and a mix: the new row is the 5.1 way
    let s = Settings::parse("interface=51\nformula_order=51\n");
    assert!(!crate::compat::get(&s, "headers"));
    assert_eq!(crate::compat::summary(&s), "WordPerfect 5.1");
    let s = Settings::parse(&all62.replace("like_macros=62\n", ""));
    assert!(!crate::compat::get(&s, "headers") && !crate::compat::get(&s, "macros") && crate::compat::get(&s, "merge"));
    assert_eq!(crate::compat::summary(&s), "Custom");
    let s = Settings::parse(&all62.replace("interface=62", "interface=51"));
    assert!(!crate::compat::get(&s, "headers"));
    // from now on the file names every row, so a row set back to 5.1
    // among 6.2 rows stays that
    let mut s = Settings::parse(all62);
    crate::compat::set(&mut s, "headers", false);
    let t = s.text();
    assert!(t.contains("like_headers=51\n") && t.contains("like_macros=62\n"), "{t}");
    let s = Settings::parse(&t);
    assert!(!crate::compat::get(&s, "headers") && crate::compat::get(&s, "macros"));
    assert_eq!(crate::compat::summary(&s), "Custom");
    let mut s = Settings::parse(all62);
    crate::compat::set_all(&mut s, true);
    let s = Settings::parse(&s.text());
    assert_eq!(crate::compat::summary(&s), "WordPerfect 6.2");
    // a file of 2.0.10 read by 2.0.10 again after this version wrote it:
    // it takes `like_x=62` and passes over `like_x=51`
    assert!(Settings::parse("interface=51\nlike_headers=51\nlike_macros=62\n").like62.contains("macros"));
}

/// Point 10: endnotes print as before where the text changes neither
/// margins nor font nor justification; behind such a change they take
/// what the document starts with.
#[test]
fn endnotes_print_as_before_unless_the_text_changed_its_margins() {
    setup();
    let end = |s: &str| c(Code::Note { kind: NoteKind::End, els: text(s) });
    // (a) nothing changes in the text: the document that prints has the
    // notes at its end and not one margin, font or justification code
    let d = page_doc(vec![text("Body one"), vec![end("first note")], text(" and two"), vec![end("second note")], text("\nLast line")]);
    let l = layout(&d, &MonoMetrics);
    let pd = crate::page::print_document(&d, &l).unwrap();
    let t = crate::ui::els_to_prompt(&pd.els);
    assert!(!t.contains("L/R Mar") && !t.contains("Font") && !t.contains("Just"), "{t}");
    assert!(t.starts_with("Body one[Endnote") && t.contains("Last line[HRt][HRt]"), "{t}");
    let p = printed(&d);
    // the places as 2.0.10 printed them: text at the left margin of 1",
    // six lines to the inch from the top margin of 1"; the notes two
    // lines below the text, each with its number at the margin
    assert_eq!(at(&p[0], "Body one"), (1200, 1200 + 160));
    assert_eq!(at(&p[0], "Last line"), (1200, 1400 + 160));
    assert_eq!(at(&p[0], "1."), (1200, 1800 + 160));
    assert_eq!(at(&p[0], "2."), (1200, 2000 + 160));
    let first = p[0].runs.iter().find(|r| r.text.iter().collect::<String>().contains("first note")).unwrap();
    assert_eq!(first.y, 1800 + 160);
    // the same with margins in Initial Codes: the notes at those margins,
    // as the text
    let mut di = d.clone();
    di.initial_codes = vec![c(Code::LRMargin { left: 1800, right: 1800 })];
    let pi = printed(&di);
    assert_eq!(at(&pi[0], "Body one").0, 1800);
    assert_eq!(at(&pi[0], "1."), (1800, 1800 + 160));
    let t = crate::ui::els_to_prompt(&crate::page::print_document(&di, &layout(&di, &MonoMetrics)).unwrap().els);
    assert!(!t.contains("L/R Mar"), "{t}");
    // (b) the text changes its margins and justification: the notes take
    // those of the start, and the text behind them has its own again
    let d = page_doc(vec![vec![c(Code::LRMargin { left: 2400, right: 2400 }), c(Code::Just(Justify::Center))], text("Body"), vec![end("note text")], text("\n"), vec![c(Code::Fmt(crate::fmt::Fmt::EndPlace))], text("After")]);
    let p = printed(&d);
    let all: Vec<&Page> = p.iter().collect();
    let find = |t: &str| all.iter().find_map(|p| p.runs.iter().find(|r| r.text.iter().collect::<String>().starts_with(t))).unwrap_or_else(|| panic!("{t}"));
    assert!(find("Body").x > 2400);
    assert_eq!(find("1.").x, 1200);
    assert!(find("After").x > 2400);
}

/// Point 11: a watermark lays out as up to 2.0.10: nothing of the
/// Initial Codes reaches it, and nothing of the text.
#[test]
fn a_watermark_takes_nothing_from_initial_codes() {
    setup();
    let wm = |s: &str| c(Code::HeadFoot { which: crate::doc::HF_WATERMARK, occ: Occurrence::Every, els: text(s) });
    let head = |s: &str| c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text(s) });
    let plain = page_doc(vec![vec![wm("Mark"), head("Head")], text("Body")]);
    let p0 = printed(&plain);
    let (mark, top) = (at(&p0[0], "Mark"), at(&p0[0], "Head"));
    assert_eq!(mark, (1200, 1200 + 160));
    for like in [false, true] {
        like62(like);
        let mut d = plain.clone();
        d.initial_codes = vec![c(Code::LRMargin { left: 2400, right: 2400 }), c(Code::Just(Justify::Right)), c(Code::LineSpacing(200))];
        d.els.insert(0, c(Code::LRMargin { left: 3000, right: 3000 }));
        let p = printed(&d);
        assert_eq!(at(&p[0], "Mark"), mark, "{like}");
        // (the header beside it does take them: flush right, at the margin)
        assert!(at(&p[0], "Head").0 > top.0 + 1200, "{like}");
    }
    like62(false);
}

/// Point 12: the lines of a table in a footnote that is split between
/// two pages stay with the part of the note on each page.
#[test]
fn the_lines_of_a_table_in_a_split_footnote_stay_on_their_page() {
    setup();
    // a note of 40 table rows at the end of a full page of text
    let mut table = vec![c(Code::TblDef { cols: vec![3000, 3000] })];
    for r in 0..40 {
        table.extend([c(Code::Row), c(Code::Cell)]);
        table.extend(text(&format!("row{r}")));
        table.push(c(Code::Cell));
        table.push(El::Ch('b'));
    }
    table.push(c(Code::TblOff));
    let mut note = text("Note ");
    note.push(c(Code::HRt));
    note.extend(table);
    let body: String = (0..30).map(|i| format!("line {i}\n")).collect();
    let d = page_doc(vec![text(&body), text("here"), vec![c(Code::Note { kind: NoteKind::Foot, els: note })], text(" end")]);
    let p = printed(&d);
    assert!(p.len() >= 2, "{}", p.len());
    let rows_on = |p: &Page| p.runs.iter().filter(|r| r.text.iter().collect::<String>().starts_with("row")).count();
    let (r0, r1) = (rows_on(&p[0]), rows_on(&p[1]));
    assert!(r0 > 0 && r1 > 0 && r0 + r1 <= 40, "{r0} {r1}");
    for (k, pg) in p.iter().enumerate().take(2) {
        let bottom = pg.height - 1200;
        // nothing is drawn below the bottom margin, and the lines going
        // down end where the rows of this page end
        let last_row = pg.runs.iter().filter(|r| r.text.iter().collect::<String>().starts_with("row")).map(|r| r.y).max().unwrap();
        let first_row = pg.runs.iter().filter(|r| r.text.iter().collect::<String>().starts_with("row")).map(|r| r.y).min().unwrap();
        let tall: Vec<_> = pg.rules.iter().filter(|r| r.3 > r.2).collect();
        assert!(!tall.is_empty(), "page {k}: no lines going down: {:?}", pg.rules);
        let (lo, hi) = (tall.iter().map(|r| r.1).min().unwrap(), tall.iter().map(|r| r.1 + r.3).max().unwrap());
        assert!(hi <= bottom + 8, "page {k}: a line down to {hi}, the margin at {bottom}");
        assert!(hi >= last_row && hi <= last_row + 200, "page {k}: lines down to {hi}, last row at {last_row}");
        assert!(lo <= first_row && lo >= first_row - 500, "page {k}: lines from {lo}, first row at {first_row}; rules {:?}", pg.rules);
        assert!(pg.rules.iter().all(|r| r.1 + r.3 <= bottom + 8), "page {k}: {:?}", pg.rules);
    }
}
