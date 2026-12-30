//! Tests of round 2.0.14, helper WD.

use crate::doc::{Attr, Code, Document, El, FontSpec, TblOpt, TblPos};
use crate::ui::Wp;

fn fresh(six: bool) -> Wp {
    crate::dlg::set(six);
    crate::dlg::set_extras(true);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.cwd = std::env::temp_dir();
    wp
}

fn has(family: &str) -> bool {
    crate::fonts::find_face(family, false, false).is_some_and(|f| f.family.eq_ignore_ascii_case(family))
}

// ---------------------------------------------------------------- packages as Word 2016 writes them

const NS: &str = "xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\" mc:Ignorable=\"w14\"";

fn theme(major: &str, minor: &str) -> String {
    format!("<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"Office Theme\"><a:themeElements><a:fontScheme name=\"Office\"><a:majorFont><a:latin typeface=\"{major}\" panose=\"020F0302020204030204\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/><a:font script=\"Jpan\" typeface=\"X\"/></a:majorFont><a:minorFont><a:latin typeface=\"{minor}\" panose=\"020F0502020204030204\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme></a:themeElements></a:theme>")
}

const DEFAULTS: &str = "<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:asciiTheme=\"minorHAnsi\" w:eastAsiaTheme=\"minorHAnsi\" w:hAnsiTheme=\"minorHAnsi\" w:cstheme=\"minorBidi\"/><w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/><w:lang w:val=\"en-US\" w:eastAsia=\"en-US\" w:bidi=\"ar-SA\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"160\" w:line=\"259\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults>";

/// A file of Word: `styles` behind the defaults, `body`, other parts.
fn word(styles: &str, body: &str, more: &[(&str, &str)]) -> Document {
    let st = format!("<?xml version=\"1.0\"?><w:styles {NS}>{DEFAULTS}{styles}</w:styles>");
    let doc = format!("<?xml version=\"1.0\"?><w:document {NS}><w:body>{body}</w:body></w:document>");
    let th = theme("Cambria", "Georgia");
    crate::docx::read_parts_with_media(
        &mut |p| match p {
            // (Word 2016 names itself)
            "word/settings.xml" if !more.iter().any(|m| m.0 == p) => Some(format!("<w:settings {NS}><w:compat><w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"15\"/></w:compat></w:settings>")),
            "word/document.xml" => Some(doc.clone()),
            "word/styles.xml" => Some(st.clone()),
            "word/theme/theme1.xml" => Some(th.clone()),
            _ => more.iter().find(|m| m.0 == p).map(|m| m.1.to_string()),
        },
        &Default::default(),
    )
    .unwrap()
}

const NORMAL: &str = "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style><w:style w:type=\"character\" w:default=\"1\" w:styleId=\"DefaultParagraphFont\"><w:name w:val=\"Default Paragraph Font\"/></w:style>";
const LAST: &str = "<w:sectPr w:rsidR=\"00AB12CD\"><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/><w:cols w:space=\"720\"/><w:docGrid w:linePitch=\"360\"/></w:sectPr>";

fn p(ppr: &str, runs: &[(&str, &str)]) -> String {
    let r: String = runs.iter().map(|(rpr, t)| format!("<w:r w:rsidRPr=\"00AB12CD\"><w:rPr>{rpr}</w:rPr><w:t xml:space=\"preserve\">{t}</w:t></w:r>")).collect();
    format!("<w:p w14:paraId=\"1A2B3C4D\" w14:textId=\"77777777\" w:rsidR=\"00AB12CD\" w:rsidRDefault=\"00AB12CD\"><w:pPr>{ppr}</w:pPr>{r}</w:p>")
}

/// What prints: the words (letters, however drawn), whether small
/// capitals are asked for, font and size.
fn printed(d: Document) -> Vec<(String, bool, String, u32)> {
    let d = crate::styles::flat_document(&d).unwrap_or(d);
    let mut font = d.init.font.clone();
    let mut on = false;
    let mut out: Vec<(String, bool, String, u32)> = vec![];
    for e in &d.els {
        match e {
            El::Code(Code::Font(f)) => font = f.clone(),
            El::Code(Code::AttrOn(Attr::SmallCaps)) => on = true,
            El::Code(Code::AttrOff(Attr::SmallCaps)) => on = false,
            El::Ch(c) => match out.last_mut().filter(|l| !l.0.ends_with(' ') && (l.1, &l.2, l.3) == (on, &font.name, font.size_cpt)) {
                Some(l) => l.0.push(*c),
                None => out.push((c.to_string(), on, font.name.clone(), font.size_cpt)),
            },
            _ => {}
        }
    }
    out.iter_mut().for_each(|x| x.0 = x.0.trim().to_string());
    out
}

fn w(t: &str, sc: bool, font: &str, size: u32) -> (String, bool, String, u32) {
    (t.into(), sc, font.into(), size)
}

/// The fonts of the theme, of the default style and of the runs.
#[test]
fn wd_word_theme_fonts_and_the_normal_style() {
    let sc = "<w:smallCaps/>";
    let direct = "<w:rFonts w:ascii=\"Minion Pro\" w:hAnsi=\"Minion Pro\"/><w:smallCaps/>";
    let major = "<w:rFonts w:ascii=\"Arial\" w:asciiTheme=\"majorHAnsi\" w:hAnsiTheme=\"majorHAnsi\" w:cstheme=\"majorHAnsi\"/><w:smallCaps w:val=\"1\"/>";
    let body = p("<w:rPr><w:smallCaps/></w:rPr>", &[("", "one "), (sc, "two "), (direct, "three "), (major, "four "), ("<w:smallCaps w:val=\"0\"/>", "five ")]) + &p("", &[("", "six")]) + LAST;
    let d = word(NORMAL, &body, &[]);
    assert_eq!((d.init.font.name.as_str(), d.init.font.size_cpt), ("Georgia", 1100));
    assert_eq!(printed(d), [w("one", false, "Georgia", 1100), w("two", true, "Georgia", 1100), w("three", true, "Minion Pro", 1100), w("four", true, "Cambria", 1100), w("five", false, "Georgia", 1100), w("six", false, "Georgia", 1100)]);
    // Normal with a font, a size and small capitals of its own
    let n = NORMAL.replace("<w:qFormat/>", "<w:qFormat/><w:rPr><w:rFonts w:ascii=\"Gabriola\" w:hAnsi=\"Gabriola\"/><w:smallCaps/><w:sz w:val=\"28\"/></w:rPr>");
    let d = word(&n, &(p("", &[("", "one "), ("<w:smallCaps w:val=\"false\"/>", "two ")]) + LAST), &[]);
    assert_eq!(printed(d), [w("one", true, "Gabriola", 1400), w("two", false, "Gabriola", 1400)]);
}

/// Small capitals that come from a paragraph or a character style, from
/// the style that one is based on, and switched off again.
#[test]
fn wd_word_small_capitals_of_styles() {
    let styles = NORMAL.to_string()
        + "<w:style w:type=\"paragraph\" w:styleId=\"Title1\"><w:name w:val=\"Title One\"/><w:basedOn w:val=\"Normal\"/><w:rPr><w:rFonts w:ascii=\"Constantia\" w:hAnsi=\"Constantia\"/><w:smallCaps/><w:sz w:val=\"32\"/></w:rPr></w:style>"
        + "<w:style w:type=\"paragraph\" w:styleId=\"Title2\"><w:name w:val=\"Title Two\"/><w:basedOn w:val=\"Title1\"/><w:rPr><w:sz w:val=\"26\"/></w:rPr></w:style>"
        + "<w:style w:type=\"paragraph\" w:styleId=\"Title3\"><w:name w:val=\"Title Three\"/><w:basedOn w:val=\"Title2\"/><w:rPr><w:smallCaps w:val=\"0\"/></w:rPr></w:style>"
        + "<w:style w:type=\"character\" w:customStyle=\"1\" w:styleId=\"Caps\"><w:name w:val=\"Caps\"/><w:basedOn w:val=\"DefaultParagraphFont\"/><w:rPr><w:smallCaps/></w:rPr></w:style>";
    let st = |s: &str| format!("<w:pStyle w:val=\"{s}\"/>");
    let sc = "<w:smallCaps/>";
    let off = "<w:smallCaps w:val=\"0\"/>";
    let caps = "<w:rStyle w:val=\"Caps\"/>";
    let body = p("", &[("", "a "), (caps, "b "), ("", "c "), (sc, "d ")])
        + &p(&st("Title1"), &[("", "e "), (off, "f "), ("", "g "), (sc, "h "), (caps, "i "), ("", "j ")])
        + &p(&st("Title2"), &[("", "k ")])
        + &p(&st("Title3"), &[("", "l "), (sc, "m ")])
        + &p("", &[("", "n "), (sc, "o ")])
        + LAST;
    let (g, c) = ("Georgia", "Constantia");
    let d = word(&styles, &body, &[]);
    // (saved and opened again, and after the codes were put in order)
    let mut again = crate::stream::read(&crate::stream::write(&d)).unwrap();
    again.normalize_attrs();
    for d in [d, again] {
        let s = crate::stream::write(&d);
        let want = [
            w("a", false, g, 1100), w("b", true, g, 1100), w("c", false, g, 1100), w("d", true, g, 1100),
            // (both styles have them: Word switches them off)
            w("e", true, c, 1600), w("f", false, c, 1600), w("g", true, c, 1600), w("h", true, c, 1600), w("i", false, c, 1600), w("j", true, c, 1600),
            w("k", true, c, 1300), w("l", false, c, 1300), w("m", true, c, 1300), w("n", false, g, 1100), w("o", true, g, 1100),
        ];
        assert_eq!(printed(d), want, "{s}");
    }
}

/// Text in small capitals as Word saves it again (runs split, the look on
/// the paragraph marks, all four fonts) prints as it did before.
#[test]
fn wd_small_capitals_are_the_same_after_word() {
    let mut wp = fresh(false);
    let mut ours = Document::new();
    let mut body = String::new();
    for f in ["Cambria", "Times New Roman", "Gabriola", "Lucida Sans Typewriter", "Courier New"] {
        ours.els.extend([El::Code(Code::Font(FontSpec { name: f.into(), size_cpt: 1400 })), El::Code(Code::AttrOn(Attr::SmallCaps))]);
        ours.els.extend("Hillinfield uniform".chars().map(El::Ch));
        ours.els.extend([El::Code(Code::AttrOff(Attr::SmallCaps)), El::Code(Code::HRt)]);
        let r = format!("<w:rFonts w:ascii=\"{f}\" w:eastAsia=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/><w:smallCaps/><w:sz w:val=\"28\"/><w:szCs w:val=\"28\"/>");
        body += &p(&format!("<w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/><w:rPr>{r}</w:rPr>"), &[(&r, "Hillin"), (&r, "field "), (&r, "uniform")]);
    }
    let theirs = word(NORMAL, &(body + LAST), &[]);
    let mut runs = |d: Document| {
        let e = wp.ed();
        e.doc = d;
        e.cursor = 0;
        e.relayout();
        let pages = crate::print::pages_of(&mut wp);
        let mut v: Vec<(char, String, u32, u32, i32)> = vec![];
        for r in &pages[0].runs {
            let mut x = r.x;
            for (c, a) in r.text.iter().zip(&r.adv) {
                v.push((*c, r.font.clone(), r.size_cpt, r.attrs.0, x));
                x += a;
            }
        }
        v
    };
    let (a, b) = (runs(ours), runs(theirs));
    assert!(a.len() > 80);
    assert_eq!(a, b);
}

// ---------------------------------------------------------------- sections

const RELS: &str = "<Relationships><Relationship Id=\"rId1\" Type=\"h\" Target=\"header1.xml\"/><Relationship Id=\"rId2\" Type=\"h\" Target=\"header2.xml\"/><Relationship Id=\"rId3\" Type=\"f\" Target=\"footer1.xml\"/><Relationship Id=\"rId4\" Type=\"f\" Target=\"footer2.xml\"/></Relationships>";

/// A title page as Word makes one: a section in the middle of its page
/// with no header on its first page; then the text.
#[test]
fn wd_word_title_page_and_page_numbers() {
    let head = format!("<w:hdr {NS}><w:p><w:pPr><w:pStyle w:val=\"Header\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Report </w:t></w:r><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> PAGE   \\* MERGEFORMAT </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:rPr><w:noProof/></w:rPr><w:t>2</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:hdr>");
    let foot = format!("<w:ftr {NS}><w:p><w:fldSimple w:instr=\" PAGE \"><w:r><w:t>2</w:t></w:r></w:fldSimple></w:p></w:ftr>");
    let empty = format!("<w:hdr {NS}><w:p><w:pPr><w:pStyle w:val=\"Header\"/></w:pPr></w:p></w:hdr>");
    let more = [("word/_rels/document.xml.rels", RELS), ("word/header1.xml", &head), ("word/header2.xml", &empty), ("word/footer1.xml", &foot), ("word/footer2.xml", &empty)];
    let refs = "<w:headerReference w:type=\"default\" r:id=\"rId1\"/><w:footerReference w:type=\"default\" r:id=\"rId3\"/><w:headerReference w:type=\"first\" r:id=\"rId2\"/><w:footerReference w:type=\"first\" r:id=\"rId4\"/>";
    let geo = "<w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"2160\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/>";
    let body = p("", &[("", "Title")])
        + &p(&format!("<w:sectPr>{refs}{geo}<w:cols w:space=\"720\"/><w:vAlign w:val=\"center\"/><w:titlePg/></w:sectPr>"), &[("", "Author")])
        + &p("", &[("", "Text")])
        + &format!("<w:sectPr>{geo}<w:cols w:space=\"720\"/></w:sectPr>");
    let d = word(NORMAL, &body, &more);
    assert_eq!(d.init.left, 1800);
    let s = crate::stream::write(&d);
    let code = |c: Code| d.els.iter().position(|e| *e == El::Code(c.clone())).unwrap_or_else(|| panic!("no {c:?} in {s}"));
    let text = |c: char| d.els.iter().position(|e| *e == El::Ch(c)).unwrap();
    assert!(code(Code::CenterPage) < text('T') && code(Code::Suppress(0x14)) < text('T'), "{s}");
    assert_eq!(d.els.iter().filter(|e| matches!(e, El::Code(Code::HPg))).count(), 1, "{s}");
    let brk = code(Code::HPg);
    assert!(brk > text('A') && brk < d.els.len() - 4 && d.els[brk - 1] == El::Ch('r'), "{s}");
    for (which, n) in [(0u8, "Report "), (2, "")] {
        let els = d.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { which: k, els, .. }) = e { (*k == which).then_some(els) } else { None }).unwrap();
        assert_eq!(els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect::<String>(), n);
        assert!(els.contains(&El::Code(Code::Fmt(crate::fmt::Fmt::InsertPgNum("\u{2}".into())))), "{els:?}");
    }
    // the pages as they print
    let mut wp = fresh(false);
    wp.ed().doc = d;
    wp.ed().relayout();
    let pages = crate::print::pages_of(&mut wp);
    let t = |k: usize| pages[k].runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join("|");
    assert_eq!(pages.len(), 2);
    assert!(!t(0).contains("Report") && t(1).contains("Report") && t(1).contains('2'), "{} / {}", t(0), t(1));
    assert!(pages[0].runs[0].y > 5000, "in the middle of the page");

    // a header for even pages counts only where the settings say so
    let refs = "<w:headerReference w:type=\"even\" r:id=\"rId2\"/><w:headerReference w:type=\"default\" r:id=\"rId1\"/>";
    for (set, want) in [("<w:compat/>", vec![(0u8, crate::doc::Occurrence::Every)]), ("<w:evenAndOddHeaders w:val=\"0\"/>", vec![(0, crate::doc::Occurrence::Every)]), ("<w:evenAndOddHeaders/>", vec![(1, crate::doc::Occurrence::Even), (0, crate::doc::Occurrence::Odd)])] {
        let st = format!("<w:settings {NS}>{set}</w:settings>");
        let more = [more[0], more[1], ("word/header2.xml", foot.as_str()), ("word/settings.xml", st.as_str())];
        let d = word(NORMAL, &(p("", &[("", "a")]) + &format!("<w:sectPr>{refs}{geo}</w:sectPr>")), &more);
        let got: Vec<_> = d.els.iter().filter_map(|e| if let El::Code(Code::HeadFoot { which, occ, .. }) = e { Some((*which, *occ)) } else { None }).collect();
        assert_eq!(got, want, "{set}");
    }

    // continuous sections do not break the page, one on an odd page says so
    let sec = |ty: &str| format!("<w:sectPr><w:type w:val=\"{ty}\"/>{geo}</w:sectPr>");
    let d = word(NORMAL, &(p(&sec("nextPage"), &[("", "a")]) + &p(&sec("continuous"), &[("", "b")]) + &p("", &[("", "c")]) + &sec("oddPage")), &[]);
    let t: Vec<El> = d.els.iter().filter(|e| matches!(e, El::Ch(_) | El::Code(Code::HRt | Code::HPg | Code::Fmt(crate::fmt::Fmt::Force { .. })))).cloned().collect();
    assert_eq!(t, [El::Ch('a'), El::Code(Code::HRt), El::Ch('b'), El::Code(Code::HPg), El::Code(Code::Fmt(crate::fmt::Fmt::Force { odd: true })), El::Ch('c')]);
}

// ---------------------------------------------------------------- number forms

use crate::doc::AttrSet;
use crate::fmt::Fmt;
use crate::smallcaps::{Form, Shapes};

fn nf(figures: u8, width: u8) -> El {
    El::Code(Code::Fmt(Fmt::NumForm { figures, width }))
}

fn chars(s: &str) -> impl Iterator<Item = El> + '_ {
    s.chars().map(El::Ch)
}

fn el_font(name: &str) -> El {
    El::Code(Code::Font(FontSpec { name: name.into(), size_cpt: 1400 }))
}

/// A `GSUB` table: script latn with `feats` (tag, lookup), each lookup a
/// list of glyphs and their substitutes.
fn gsub(feats: &[(&[u8; 4], u16)], lookups: &[&[(u16, u16)]]) -> Vec<u8> {
    fn w16(v: &mut Vec<u8>, xs: &[usize]) {
        xs.iter().for_each(|x| v.extend((*x as u16).to_be_bytes()));
    }
    let n = feats.len();
    // script list: one script, its default language with all features
    let mut scripts = vec![];
    w16(&mut scripts, &[1]);
    scripts.extend(b"latn");
    w16(&mut scripts, &[8, 4, 0, 0, 0xFFFF, n]);
    w16(&mut scripts, &(0..n).collect::<Vec<_>>());
    let mut fl = vec![];
    w16(&mut fl, &[n]);
    for (k, f) in feats.iter().enumerate() {
        fl.extend(f.0);
        w16(&mut fl, &[2 + 6 * n + 6 * k]);
    }
    for f in feats {
        w16(&mut fl, &[0, 1, f.1 as usize]);
    }
    let (mut ll, mut subs) = (vec![], vec![]);
    w16(&mut ll, &[lookups.len()]);
    for l in lookups {
        w16(&mut ll, &[2 + 2 * lookups.len() + subs.len()]);
        let c = l.len();
        w16(&mut subs, &[1, 0, 1, 8, 2, 6 + 2 * c, c]);
        w16(&mut subs, &l.iter().map(|x| x.1 as usize).collect::<Vec<_>>());
        w16(&mut subs, &[1, c]);
        w16(&mut subs, &l.iter().map(|x| x.0 as usize).collect::<Vec<_>>());
    }
    ll.extend(subs);
    let mut t = vec![0, 1, 0, 0];
    w16(&mut t, &[10, 10 + scripts.len(), 10 + scripts.len() + fl.len()]);
    t.extend(scripts.into_iter().chain(fl).chain(ll));
    t
}

/// The figure's glyph goes through the tables in the order of the font:
/// old style first, then the narrow one of that.
#[test]
fn wd_number_forms_of_a_font() {
    let t = gsub(&[(b"onum", 0), (b"pnum", 1), (b"tnum", 2)], &[&[(17, 100), (18, 101)], &[(17, 200), (100, 300)], &[(101, 900)]]);
    let s = Shapes::read(&t, 500);
    let none = |_: char| None;
    let at = |forms: u32, c: char, g: u16| s.shape(AttrSet(forms), c, g, &none);
    assert_eq!(at(AttrSet::OLD_STYLE, '1', 17), Form::Glyph(100));
    assert_eq!(at(AttrSet::PROPORTIONAL, '1', 17), Form::Glyph(200));
    assert_eq!(at(AttrSet::OLD_STYLE | AttrSet::PROPORTIONAL, '1', 17), Form::Glyph(300));
    // (none for it: plain; a glyph the font does not hold is none)
    assert_eq!(at(AttrSet::LINING, '1', 17), Form::Plain);
    assert_eq!(at(AttrSet::OLD_STYLE | AttrSet::TABULAR, '2', 18), Form::Glyph(101));
    // letters and spaces have no number form; without the code nothing
    assert_eq!((at(AttrSet::OLD_STYLE, 'a', 17), at(AttrSet::OLD_STYLE, ' ', 17), at(0, '1', 17)), (Form::Plain, Form::Plain, Form::Plain));
    // a table cut short says nothing, and does not panic
    for n in 0..t.len() {
        let _ = Shapes::read(&t[..n], 500);
    }
}

/// The code: its name, our own files, what holds where.
#[test]
fn wd_number_form_code() {
    assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::NumForm { figures: 2, width: 0 })), "[Num Form:Old Style]");
    assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::NumForm { figures: 1, width: 2 })), "[Num Form:Lining,Tabular]");
    assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::NumForm { figures: 0, width: 0 })), "[Num Form:Default]");
    let mut d = Document::new();
    d.els = chars("1").chain([nf(2, 1)]).chain(chars("2")).chain([nf(0, 0)]).chain(chars("3")).collect();
    assert_eq!(crate::stream::read(&crate::stream::write(&d)).unwrap().els, d.els);
    // WordPerfect files: the text stays, the code is left out
    for bytes in [crate::wp5w::write(&d), crate::fmt_wp6w::write(&d)] {
        let back = crate::fileio::load_bytes(std::path::Path::new("x.wpd"), &bytes, 0).unwrap();
        assert_eq!(back.plain_text(0, back.len()).trim_end(), "123");
        assert!(!back.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::NumForm { .. })))));
    }
}

/// In a font that has both kinds of figures: the screen lines, Page Mode,
/// print and PDF use the widths of the figures asked for, and the PDF
/// can be searched.
#[test]
fn wd_number_forms_are_measured_as_they_print() {
    let digits = "2024-1987 ";
    let mut found = 0;
    for font in ["Gabriola", "Candara", "Constantia", "Georgia", "Corbel", "Calibri", "Cambria"] {
        if !has(font) {
            continue;
        }
        let want = [(1u8, 0u8), (2, 0), (0, 1), (0, 2)].into_iter().filter(|(f, w)| crate::pagerender::has_figures(font, crate::fmt::num_forms(*f, *w)));
        for (f, wd) in want {
            found += 1;
            let mut wp = fresh(false);
            let mut d = Document::new();
            d.els = [el_font(font)].into_iter().chain(chars(digits)).chain([nf(f, wd)]).chain(chars(digits)).chain([nf(0, 0)]).chain(chars("end")).collect();
            wp.ed().doc = d;
            wp.ed().relayout();
            let pages = crate::print::pages_of(&mut wp);
            // (what a printer driver is given: the text goes on where the figures end)
            let mut x = pages[0].runs[0].x;
            for r in &pages[0].runs {
                assert!((r.x - x).abs() <= 1, "{font} {f}{wd}: {} at {} not {x}", r.text.iter().collect::<String>(), r.x);
                let forms = AttrSet(r.attrs.0);
                for (c, a) in r.text.iter().zip(&r.adv) {
                    if let Some(w) = crate::pagerender::shape_width(font, forms, *c) {
                        assert!((w * 14.0 * 1200.0 / 72.0 - *a as f32).abs() <= 1.5, "{font} {f}{wd} {c}: {a} for {w}");
                    }
                }
                x = r.x + r.adv.iter().sum::<i32>();
            }
            assert!(pages[0].runs.iter().any(|r| r.attrs.forms() != 0), "{font}");
            let pdf = crate::pdfw::write(&pages, "t");
            let t = crate::fmt_pdf::read(&pdf).unwrap();
            assert_eq!(t.plain_text(0, t.len()).trim(), format!("{digits}{digits}end"), "{font}");
        }
    }
    println!("{found} forms of the fonts here");
}

/// .docx: the run properties of Word 2010, and back; Initial Codes hold
/// for the whole text and for a header.
#[test]
fn wd_number_forms_in_docx() {
    let mut d = Document::new();
    d.els = chars("1").chain([nf(2, 2)]).chain(chars("2")).chain([nf(1, 0)]).chain(chars("3")).chain([nf(0, 0)]).chain(chars("4")).collect();
    let (xml, back) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains("<w14:numForm w14:val=\"oldStyle\"/><w14:numSpacing w14:val=\"tabular\"/></w:rPr>"), "{xml}");
    assert!(xml.contains("xmlns:w14=") && xml.contains("mc:Ignorable=\"w14\"") && xml.contains("w:name=\"compatibilityMode\""));
    let codes = |d: &Document| d.els.iter().filter(|e| matches!(e, El::Ch(_) | El::Code(Code::Fmt(Fmt::NumForm { .. })))).cloned().collect::<Vec<_>>();
    assert_eq!(codes(&back), d.els);
    // nothing of it in a file without number forms
    let (xml, _) = crate::docx::tests::as_foreign(&Document::from_text("1"));
    assert!(!xml.contains("w14") && !xml.contains("compatibilityMode"));
    let mut d = Document::from_text("12");
    d.initial_codes.push(nf(1, 0));
    let (xml, back) = crate::docx::tests::as_foreign(&d);
    assert_eq!(xml.matches("<w14:numForm").count(), 1);
    assert_eq!(codes(&back)[0], nf(1, 0));
    let mut wp = fresh(false);
    d.els.insert(0, El::Code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: chars("77").collect() }));
    wp.ed().doc = d;
    wp.ed().relayout();
    assert!(crate::print::pages_of(&mut wp)[0].runs.iter().all(|r| r.attrs.shaped() || !crate::pagerender::has_figures(&r.font, AttrSet::LINING)));
}

/// The menus of both interfaces; with a block the text behind it keeps
/// what it had.
#[test]
fn wd_number_form_menu() {
    use crate::keys::{Func, Input};
    for six in [false, true] {
        let mut wp = fresh(six);
        wp.settings.block_stays = false;
        wp.ed().doc = Document::from_text("1234");
        wp.ed().cursor = 1;
        if six {
            crate::extras::number_form(&mut wp);
        } else {
            for k in [Input::Func(Func::Font), Input::Char('6'), Input::Char('5')] {
                wp.input(k);
            }
        }
        wp.input(Input::Char('3'));
        assert_eq!(wp.ed_ref().doc.els[1], nf(2, 0), "{six}");
        // a width beside it: one code; a block: what was in force behind it
        crate::extras::number_form(&mut wp);
        wp.input(Input::Char('5'));
        assert_eq!(wp.ed_ref().doc.els[1], nf(2, 2));
        wp.ed().block_anchor = Some(3);
        wp.ed().cursor = 4;
        crate::extras::number_form(&mut wp);
        wp.input(Input::Char('1'));
        let d = &wp.ed_ref().doc;
        assert_eq!(d.els.iter().filter(|e| matches!(e, El::Code(Code::Fmt(_)))).cloned().collect::<Vec<_>>(), [nf(2, 2), nf(0, 0), nf(2, 2)], "{six}");
        assert!(wp.ed_ref().block_anchor.is_none());
        wp.ed().undo();
        assert_eq!(wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(_))).count(), 1);
    }
    // very small screens
    for (c, r) in [(20, 25), (80, 6), (20, 6), (3, 3)] {
        for six in [false, true] {
            let mut wp = fresh(six);
            crate::extras::number_form(&mut wp);
            let mut g = crate::grid::Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
        }
    }
    crate::dlg::set(false);
}

// ---------------------------------------------------------------- tables behind other margins

fn make(pos: TblPos, moved: bool) -> Document {
    let mut d = Document::from_text("Text before\n");
    if moved {
        d.els.push(El::Code(Code::LRMargin { left: 2400, right: 1800 }));
    }
    d.els.push(El::Code(Code::TblDef { cols: vec![1200, 1200] }));
    d.els.push(El::Code(Code::TblOpt(TblOpt { pos, ..Default::default() })));
    d.els.extend([El::Code(Code::Row), El::Code(Code::Cell), El::Ch('a'), El::Code(Code::Cell), El::Ch('b'), El::Code(Code::TblOff)]);
    d.els.extend(chars("after the table"));
    d
}

#[test]
fn wd_tables_stand_between_the_margins_in_force() {
    // letter paper, margins 1": 2" and 1.5" leave 5"; the table is 2" wide
    for (pos, at, wide) in [(TblPos::Left, 1200, 2400), (TblPos::Right, 4800, 2400), (TblPos::Center, 3000, 2400), (TblPos::Full, 1200, 6000), (TblPos::Set(1800), 600, 2400)] {
        let d = make(pos, true);
        let odt = crate::odt::write_fodt(&d);
        assert!(odt.contains(&format!("style:width=\"{:.4}in\" table:align=\"left\" fo:margin-left=\"{:.4}in\"", wide as f64 / 1200.0, at as f64 / 1200.0)), "{pos:?} {odt}");
        let rtf = crate::export::to_rtf(&d);
        assert!(rtf.contains(&format!("\\trleft{}", at * 6 / 5)) && rtf.contains(&format!("\\cellx{}", (at + wide) * 6 / 5)), "{pos:?} {rtf}");
        let (docx, _) = crate::docx::tests::as_foreign(&d);
        // (the text of the first cell: 115 twips behind the edge)
        assert!(docx.contains(&format!("<w:tblInd w:w=\"{}\" w:type=\"dxa\"/>", at * 6 / 5 + 115)) && !docx.contains("<w:jc w:val=\"right\"/><w:tblB"), "{pos:?} {docx}");
        // between the margins of the page nothing changes
        let d = make(pos, false);
        let (odt, rtf) = (crate::odt::write_fodt(&d), crate::export::to_rtf(&d));
        let word = match pos {
            TblPos::Left => ("table:align=\"left\"/", ""),
            TblPos::Right => ("table:align=\"right\"/", "\\trqr"),
            TblPos::Center => ("table:align=\"center\"/", "\\trqc"),
            TblPos::Full => ("table:align=\"margins\"/", "\\trwWidth5000"),
            TblPos::Set(_) => ("table:align=\"left\" fo:margin-left=\"0.5000in\"", "\\trleft720"),
        };
        assert!(odt.contains(word.0) && rtf.contains(word.1), "{pos:?} {odt} {rtf}");
    }
}

// ---------------------------------------------------------------- indents

/// Every kind of indent we write, in one document.
fn indented() -> Document {
    let c = El::Code;
    let mar = |l: i32, r: i32| c(Code::LRMargin { left: l, right: r });
    let mut d = Document::from_text("One\n");
    for s in [vec![c(Code::Indent)], vec![c(Code::DblIndent)], vec![c(Code::Indent), c(Code::Indent), c(Code::MarRel)], vec![mar(1800, 1200)], vec![c(Code::Indent)], vec![mar(2400, 2400), c(Code::DblIndent), c(Code::MarRel)], vec![mar(1950, 1300), c(Code::Indent)], vec![mar(600, 1200), c(Code::Indent)], vec![mar(1200, 1200), c(Code::Fmt(Fmt::FirstIndent(300)))], vec![mar(2100, 1200), c(Code::MarRel)], vec![mar(2400, 1200), c(Code::MarRel)], vec![mar(1800, 1200), c(Code::DblIndent), c(Code::Indent)], vec![mar(1200, 1200), c(Code::Indent)]] {
        d.els.extend(s.into_iter().chain(chars("Text")).chain([c(Code::HRt)]));
    }
    d.els.extend(chars("End"));
    d
}

/// Headers, page numbers and odd pages that change.
fn sections() -> Document {
    let c = El::Code;
    let hd = |t: &str| c(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: chars(t).collect() });
    let mut d = Document::new();
    d.els = [hd("Letter")].into_iter().chain(chars("Dear Maria")).chain([c(Code::HRt), hd("Page two")]).chain(chars(&"word ".repeat(900)))
        .chain([c(Code::HPg), c(Code::Fmt(Fmt::Force { odd: true })), hd("Two"), c(Code::PageNumber(7))]).chain(chars("b")).chain([c(Code::HPg), c(Code::Fmt(Fmt::CenterPages(true)))]).chain(chars("c")).collect();
    d
}

/// The codes and the text, without what a file of Word brings by itself.
fn codes_of(d: &Document) -> String {
    let own = |e: &&El| match e {
        El::Ch(_) => true,
        El::Code(c) => matches!(c, Code::HRt | Code::HPg | Code::Indent | Code::DblIndent | Code::MarRel | Code::LRMargin { .. } | Code::TBMargin { .. } | Code::Fmt(Fmt::FirstIndent(_) | Fmt::ParaLeft(_) | Fmt::ParaRight(_) | Fmt::Paper(_))),
    };
    d.els.iter().filter(own).map(|e| match e {
        El::Ch(c) => c.to_string(),
        El::Code(c) => crate::reveal::code_text(c),
    }).collect()
}

/// Our own indents and margins come back from a file without our part.
#[test]
fn wd_our_indents_come_back_from_word() {
    let (i, dbl, back) = (|| El::Code(Code::Indent), || El::Code(Code::DblIndent), || El::Code(Code::MarRel));
    let mar = |l: i32, r: i32| El::Code(Code::LRMargin { left: l, right: r });
    let starts: Vec<Vec<El>> = vec![
        vec![],
        vec![i()],
        vec![i(), i(), i()],
        vec![dbl()],
        vec![dbl(), dbl()],
        vec![i(), back()],
        vec![i(), i(), back()],
        vec![mar(1800, 1200)],
        vec![mar(2400, 1800)],
        vec![mar(1950, 1200)],
        vec![mar(1800, 1200), i()],
        vec![mar(1800, 1800), i(), back()],
        vec![mar(2400, 2400), dbl()],
        vec![mar(1200, 1800), i()],
        vec![mar(600, 1200)],
        vec![mar(1500, 1300), i()],
        vec![El::Code(Code::Fmt(Fmt::FirstIndent(300)))],
        // (second review: what a mark in the measures themselves misread)
        vec![mar(1800, 1200), back()],
        vec![mar(2400, 1200), back()],
        vec![mar(2100, 1200), back()],
        vec![mar(1800, 1800), dbl(), dbl(), back()],
        vec![i(); 11],
    ];
    let mut wrong = vec![];
    for s in &starts {
        for next in [vec![], vec![i()]] {
            let mut d = Document::from_text("One\n");
            d.els.extend(s.iter().cloned().chain(chars("Two")).chain([El::Code(Code::HRt)]).chain(next).chain(chars("Three")));
            let (_, b) = crate::docx::tests::as_foreign(&d);
            if codes_of(&d) != codes_of(&b) {
                wrong.push(format!("{} -> {}", codes_of(&d), codes_of(&b)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Indents as Word writes them: direct, from styles, in lists.
#[test]
fn wd_word_indents() {
    let one = |ppr: &str| {
        let d = word(NORMAL, &(p("", &[("", "a")]) + &p(ppr, &[("", "b")]) + &p("", &[("", "c")]) + LAST), &[]);
        codes_of(&d)
    };
    let ind = |a: &str| one(&format!("<w:ind {a}/>"));
    let back = "[L/R Mar:1\",1\"]";
    assert_eq!(ind("w:left=\"720\""), "a[HRt][\u{2192}Indent]b[HRt]c");
    assert_eq!(ind("w:start=\"1440\" w:end=\"0\""), "a[HRt][\u{2192}Indent][\u{2192}Indent]b[HRt]c");
    assert_eq!(ind("w:left=\"720\" w:right=\"720\""), "a[HRt][\u{2192}Indent\u{2190}]b[HRt]c");
    assert_eq!(ind("w:left=\"720\" w:hanging=\"720\""), "a[HRt][\u{2192}Indent][\u{2190}Mar Rel]b[HRt]c");
    assert_eq!(ind("w:left=\"500\""), format!("a[HRt][L/R Mar:1.35\",1\"]b[HRt]{back}c"));
    assert_eq!(ind("w:right=\"1440\""), format!("a[HRt][L/R Mar:1\",2\"]b[HRt]{back}c"));
    assert_eq!(ind("w:firstLine=\"720\""), "a[HRt][First Ln Ind:0.5\"]b[HRt][First Ln Ind:0\"]c");
    // (to a tab stop of the paragraph)
    assert_eq!(one("<w:tabs><w:tab w:val=\"left\" w:pos=\"500\"/></w:tabs><w:ind w:left=\"500\"/>"), "a[HRt][\u{2192}Indent]b[HRt]c");
    // more than the paper holds: left out, the text stays
    assert_eq!(ind("w:left=\"20000\""), "a[HRt]b[HRt]c");
    // a style, one based on it, a paragraph that takes it back
    let styles = NORMAL.to_string()
        + "<w:style w:type=\"paragraph\" w:styleId=\"Q\"><w:name w:val=\"Quote In\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:ind w:left=\"720\" w:right=\"720\"/></w:pPr></w:style>"
        + "<w:style w:type=\"paragraph\" w:styleId=\"R\"><w:name w:val=\"Quote More\"/><w:basedOn w:val=\"Q\"/><w:pPr><w:ind w:right=\"0\"/></w:pPr></w:style>";
    let s = |n: &str, more: &str| p(&format!("<w:pStyle w:val=\"{n}\"/>{more}"), &[("", "x")]);
    let d = word(&styles, &(p("", &[("", "a")]) + &s("Q", "") + &s("R", "") + &s("Q", "<w:ind w:left=\"0\" w:right=\"0\"/>") + LAST), &[]);
    assert_eq!(codes_of(&d), "a[HRt][\u{2192}Indent\u{2190}]x[HRt][\u{2192}Indent]x[HRt]x");
    // (a list indents its items by itself)
    let num = format!("<w:numbering {NS}><w:abstractNum w:abstractNumId=\"0\"><w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/><w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr></w:lvl></w:abstractNum><w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num></w:numbering>");
    let li = p("<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/></w:numPr><w:ind w:left=\"720\" w:hanging=\"360\"/>", &[("", "x")]);
    let d = word(NORMAL, &(li + LAST), &[("word/numbering.xml", &num)]);
    assert!(!codes_of(&d).contains("Mar"), "{}", codes_of(&d));
}

/// Paper and margins of later sections, and a header of its own on the
/// first page.
#[test]
fn wd_word_sections_and_the_first_header() {
    let sec = |w: i32, h: i32, l: i32, t: i32| format!("<w:sectPr><w:pgSz w:w=\"{w}\" w:h=\"{h}\"/><w:pgMar w:top=\"{t}\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"{l}\"/></w:sectPr>");
    let body = p(&sec(12240, 15840, 1440, 1440), &[("", "a")]) + &p(&sec(15840, 12240, 2160, 720), &[("", "b")]) + &p("<w:ind w:left=\"720\"/>", &[("", "c")]) + &sec(12240, 15840, 1440, 1440);
    let d = word(NORMAL, &body, &[]);
    let paper: Vec<_> = d.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::Paper(p))) = e { Some((p.w, p.h)) } else { None }).collect();
    assert_eq!(paper, [(13200, 10200), (10200, 13200)], "{}", codes_of(&d));
    let s = codes_of(&d);
    assert!(s.contains("[T/B Mar:0.5\",1\"]") && s.contains("[L/R Mar:1.5\",1\"]b[HPg]") && s.ends_with("[L/R Mar:1\",1\"][\u{2192}Indent]c"), "{s}");
    let mut wp = fresh(false);
    wp.ed().doc = d;
    wp.ed().relayout();
    let pages = crate::print::pages_of(&mut wp);
    assert_eq!(pages.iter().map(|p| (p.width, p.height)).collect::<Vec<_>>(), [(10200, 13200), (13200, 10200), (10200, 13200)]);

    let hdr = |t: &str| format!("<w:hdr {NS}><w:p><w:r><w:t>{t}</w:t></w:r></w:p></w:hdr>");
    let (a, b) = (hdr("Running"), hdr("Letterhead"));
    let more = [("word/_rels/document.xml.rels", RELS), ("word/header1.xml", a.as_str()), ("word/header2.xml", b.as_str())];
    let refs = "<w:headerReference w:type=\"default\" r:id=\"rId1\"/><w:headerReference w:type=\"first\" r:id=\"rId2\"/>";
    let body = p("", &[("", "Dear Maria")]) + "<w:p><w:r><w:br w:type=\"page\"/><w:t>next</w:t></w:r></w:p>" + &LAST.replace("<w:pgSz", &format!("{refs}<w:pgSz")).replace("<w:docGrid", "<w:titlePg/><w:docGrid");
    let mut wp = fresh(false);
    wp.ed().doc = word(NORMAL, &body, &more);
    wp.ed().relayout();
    let pages = crate::print::pages_of(&mut wp);
    let t = |k: usize| pages[k].runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join("|");
    assert_eq!(pages.len(), 2, "{}", crate::stream::write(&wp.ed_ref().doc));
    assert!(t(0).contains("Letterhead") && !t(0).contains("Running") && t(1).contains("Running") && !t(1).contains("Letterhead"), "{} / {}", t(0), t(1));
}

/// The number form code in the ways text is worked with.
#[test]
fn wd_number_form_in_use() {
    let codes = |wp: &Wp| wp.ed_ref().doc.els.clone();
    let mut wp = fresh(false);
    wp.ed().doc = Document::from_text("1234");
    // undo and redo
    wp.ed().cursor = 1;
    wp.ed().insert_format(Code::Fmt(Fmt::NumForm { figures: 2, width: 0 }));
    let with = codes(&wp);
    assert_eq!(with[1], nf(2, 0));
    wp.ed().undo();
    assert_eq!(codes(&wp), chars("1234").collect::<Vec<_>>());
    wp.ed().redo();
    assert_eq!(codes(&wp), with);
    // Search finds it by its name in Reveal Codes
    crate::dlg::set_extras(true);
    let find = |els: &[El], what: &str| crate::search62::find_with(els, &crate::search62::parse(what), 0, true, Default::default());
    assert_eq!(find(&with, "[Num Form]"), Some(1));
    assert_eq!(find(&chars("1234").collect::<Vec<_>>(), "[Num Form]"), None);
    // copied into another document: it stands there as here, the text
    // before it stays as it was
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = 3;
    let cut = wp.ed_ref().block_els().unwrap();
    let mut other = fresh(false);
    other.ed().doc = Document::from_text("99");
    other.ed().cursor = 1;
    other.ed().insert_els(&cut);
    assert_eq!(codes(&other), [El::Ch('9'), El::Ch('1'), nf(2, 0), El::Ch('2'), El::Ch('9')]);
    // deleted in Reveal Codes
    wp.ed().block_anchor = None;
    wp.ed().reveal = true;
    wp.ed().cursor = 1;
    wp.ed().delete_at(1);
    assert_eq!(codes(&wp), chars("1234").collect::<Vec<_>>());

    // what each figure prints with
    let forms = |d: Document| {
        let mut wp = fresh(false);
        wp.ed().doc = d;
        wp.ed().relayout();
        crate::print::pages_of(&mut wp).iter().flat_map(|p| p.runs.iter()).flat_map(|r| r.text.iter().map(|c| (*c, r.attrs.forms() & AttrSet::OLD_STYLE != 0, r.attrs.has(Attr::SmallCaps))).collect::<Vec<_>>()).filter(|c| c.0.is_ascii_digit()).collect::<Vec<_>>()
    };
    let font = ["Candara", "Constantia", "Gabriola", "Calibri"].into_iter().find(|f| has(f) && crate::pagerender::has_figures(f, AttrSet::OLD_STYLE));
    let Some(font) = font else { return };
    // a header and a note: in force from the start (Initial Codes) they have it
    let mut d = Document::new();
    d.init.font.name = font.into();
    d.initial_codes.push(nf(2, 0));
    d.els = [El::Code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: chars("7").collect() })].into_iter().chain(chars("1")).chain([El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: chars("8").collect() })]).collect();
    let f = forms(d);
    assert!(f.iter().filter(|c| c.0 == '7' || c.0 == '8').all(|c| c.1) && f.iter().any(|c| c.0 == '8'), "{f:?}");
    // with small capitals; another font keeps the code in force, and the
    // first font has the figures again behind it
    let mut d = Document::new();
    d.els = [el_font(font), nf(2, 0), El::Code(Code::AttrOn(Attr::SmallCaps))].into_iter().chain(chars("1")).chain([El::Code(Code::AttrOff(Attr::SmallCaps)), el_font("Courier New")]).chain(chars("2")).chain([el_font(font)]).chain(chars("3")).collect();
    let f = forms(d);
    assert_eq!((f[0], f[2]), (('1', true, true), ('3', true, false)));
    // a style (with its code for [Style Off], as a font has one)
    let mut d = Document::new();
    d.init.font.name = font.into();
    d.styles.push(crate::doc::StyleDef { name: "Old".into(), on: vec![nf(2, 0)], off: vec![nf(0, 0)], ..Default::default() });
    d.els = chars("1").chain([El::Code(Code::StyleOn("Old".into()))]).chain(chars("2")).chain([El::Code(Code::StyleOff("Old".into()))]).chain(chars("3")).collect();
    let f = forms(d);
    assert_eq!(f.iter().map(|c| c.1).collect::<Vec<_>>(), [false, true, false]);

    // Page Mode: the cursor stands where the figures print
    let mut wp = fresh(false);
    let mut d = Document::new();
    d.init.font.name = font.into();
    d.els = [nf(2, 1)].into_iter().chain(chars("1111x")).collect();
    wp.ed().doc = d;
    wp.ed().relayout();
    let pages = crate::print::pages_of(&mut wp);
    let r = &pages[0].runs[0];
    for k in 0..4 {
        let x = r.x + r.adv[..k].iter().sum::<i32>();
        let got = crate::pagemode::pos_of(&wp, 1 + k).x;
        assert!((got - x).abs() <= 2, "{k}: {got} for {x}");
    }

    // what WordPerfect files do not keep is told
    let mut d = Document::from_text("12");
    d.els.insert(1, nf(2, 0));
    for lost in [crate::wp5w::report(&d).1, crate::fmt_wp6w::report(&d).1] {
        assert!(lost.iter().any(|l| l.starts_with("number forms")), "{lost:?}");
    }
}

// ---------------------------------------------------------------- what Word reads

/// The runs of `xml` as Word reads them: text, bold, italic, font, figures.
fn word_runs(xml: &str) -> Vec<String> {
    let body = &xml[xml.find("<w:body>").unwrap()..xml.find("</w:body>").unwrap()];
    body.split("<w:r>").skip(1).filter_map(|r| {
        let r = &r[..r.find("</w:r>")?];
        let t = r.split("<w:t").nth(1)?.split('>').nth(1)?.split('<').next()?;
        let on = |x: &str, n: &str| if r.contains(x) { format!(" {n}") } else { String::new() };
        let font = r.split("w:ascii=\"").nth(1).and_then(|x| x.split('"').next()).map(|f| format!(" {f}")).unwrap_or_default();
        Some(format!("{t}{}{}{font}{}", on("<w:b/>", "bold"), on("<w:i/>", "italic"), on("oldStyle", "old")))
    }).collect()
}

/// What a table cell switches on or off holds in the cells behind it and
/// behind the table; attributes end in front of a table of Word.
#[test]
fn wd_formats_go_on_through_table_cells() {
    let (on, off) = (|a| El::Code(Code::AttrOn(a)), |a| El::Code(Code::AttrOff(a)));
    let c = El::Code;
    let mut d = Document::new();
    d.els = [on(Attr::Bold)].into_iter().chain(chars("Heading")).chain([c(Code::HRt), c(Code::TblDef { cols: vec![1200, 1200] }), c(Code::Row), c(Code::Cell), off(Attr::Bold)])
        .chain(chars("c11")).chain([on(Attr::Italic), nf(2, 0), el_font("Georgia"), c(Code::Cell)]).chain(chars("c12")).chain([off(Attr::Italic), c(Code::TblOff)]).chain(chars("after")).chain([nf(0, 0), c(Code::HRt)]).chain(chars("next")).collect();
    let (xml, _) = crate::docx::tests::as_foreign(&d);
    assert_eq!(word_runs(&xml), ["Heading bold", "c11", "c12 italic Georgia old", "after Georgia old", "next Georgia"], "{xml}");

    let cell = |s: &str| format!("<w:tc>{}</w:tc>", p("", &[("", s)]));
    let body = p("", &[("<w:b/>", "Heading")]) + &format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell("c11"), cell("c12")) + &p("", &[("", "after")]) + LAST;
    let d = word(NORMAL, &body, &[]);
    let off = d.els.iter().position(|e| *e == El::Code(Code::AttrOff(Attr::Bold))).unwrap();
    assert_eq!(d.els[off + 1], El::Code(Code::HRt), "{}", crate::stream::write(&d));
    let (xml, _) = crate::docx::tests::as_foreign(&d);
    assert!(word_runs(&xml).iter().skip(1).all(|r| !r.contains("bold")), "{:?}", word_runs(&xml));
}

/// Number forms in the codes of a style; the formats that have none say so.
#[test]
fn wd_number_forms_of_a_style_in_word() {
    let mut d = Document::from_text("x");
    d.styles.push(crate::doc::StyleDef { name: "Old".into(), on: vec![nf(2, 2)], off: vec![nf(0, 0)], ..Default::default() });
    d.els = [El::Code(Code::StyleOn("Old".into()))].into_iter().chain(chars("12")).chain([El::Code(Code::StyleOff("Old".into()))]).chain(chars("3")).collect();
    let bytes = crate::docx::write_docx(&d).unwrap();
    let part = |n: &str| {
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut s = String::new();
        std::io::Read::read_to_string(&mut z.by_name(n).unwrap(), &mut s).unwrap();
        s
    };
    let st = part("word/styles.xml");
    assert!(st.contains("<w14:numForm w14:val=\"oldStyle\"/><w14:numSpacing w14:val=\"tabular\"/></w:rPr></w:style>") && st.contains("xmlns:w14=") && st.contains("mc:Ignorable=\"w14\""), "{st}");
    assert!(part("word/settings.xml").contains("compatibilityMode"));
    let (_, b) = crate::docx::tests::as_foreign(&d);
    let s = b.styles.iter().find(|s| s.name == "Old").unwrap();
    assert!(s.on.contains(&nf(2, 2)) && s.off.contains(&nf(0, 0)), "{s:?}");
    for ext in ["odt", "rtf"] {
        assert!(crate::borders::format_losses(std::path::Path::new(&format!("a.{ext}")), &d).iter().any(|l| l.starts_with("number forms")));
    }
}

/// Page numbers, odd pages, centred pages and headers of later sections,
/// both ways.
#[test]
fn wd_later_sections_keep_what_they_ask_for() {
    let c = El::Code;
    let hd = |t: &str| c(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: chars(t).collect() });
    let f = |f| c(Code::Fmt(f));
    let mut d = Document::new();
    d.els = [hd("One"), f(Fmt::CenterPages(true))].into_iter().chain(chars("a")).chain([c(Code::HPg), f(Fmt::Force { odd: true }), c(Code::PageNumber(7)), f(Fmt::CenterPages(false)), hd("Two")]).chain(chars("b"))
        .chain([c(Code::HPg), c(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Discontinue, els: vec![] }), f(Fmt::PgNumRoman(4))]).chain(chars("c")).collect();
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    let sects: Vec<&str> = xml.split("<w:sectPr>").skip(1).map(|s| &s[..s.find("</w:sectPr>").unwrap()]).collect();
    assert_eq!(sects.len(), 3, "{xml}");
    assert!(sects[0].contains("<w:vAlign w:val=\"center\"/>") && !sects[0].contains("pgNumType"));
    assert!(sects[1].contains("<w:type w:val=\"oddPage\"/>") && sects[1].contains("<w:pgNumType w:start=\"7\"/>") && !sects[1].contains("vAlign"), "{}", sects[1]);
    assert!(sects[2].contains("<w:pgNumType w:fmt=\"lowerRoman\" w:start=\"4\"/>") && sects[2].contains("headerReference"), "{}", sects[2]);
    // on which page what stands
    let at = |d: &Document| {
        let mut page = 0;
        d.els.iter().filter_map(|e| {
            if *e == c(Code::HPg) {
                page += 1;
            }
            match e {
                El::Code(x @ (Code::PageNumber(_) | Code::HeadFoot { .. } | Code::Fmt(Fmt::Force { .. } | Fmt::CenterPages(_) | Fmt::PgNumRoman(_)))) => Some(format!("{page} {}", crate::reveal::code_text(x))),
                _ => None,
            }
        }).collect::<std::collections::BTreeSet<_>>()
    };
    let (was, is) = (at(&d), at(&b));
    // (one page in the middle: [Center Pg])
    let is: std::collections::BTreeSet<String> = is.into_iter().filter(|x| !x.contains("Cntr Pgs")).collect();
    let was: std::collections::BTreeSet<String> = was.into_iter().filter(|x| !x.contains("Cntr Pgs")).collect();
    assert_eq!(was, is);

    // a header behind the first paragraph is that of the second page
    let mut d = Document::new();
    d.els = [hd("Letter")].into_iter().chain(chars("Dear Maria\n").map(|e| if e == El::Ch('\n') { c(Code::HRt) } else { e })).chain([hd("Page two")]).chain(chars(&"word ".repeat(900))).collect();
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains("<w:titlePg/>") && xml.contains("w:type=\"first\""), "{xml}");
    let text = |d: Document| {
        let mut wp = fresh(false);
        wp.ed().doc = d;
        wp.ed().relayout();
        crate::print::pages_of(&mut wp).iter().map(|p| p.runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<String>().replace(' ', "")).map(|t| (t.contains("Letter"), t.contains("Pagetwo"))).collect::<Vec<_>>()
    };
    let (a, b) = (text(d), text(b));
    assert_eq!(a[..2], [(true, false), (false, true)]);
    assert_eq!(a, b);

    // … and one in the first line that of the first
    let mut d = Document::new();
    d.els = chars("Dear").chain([hd("Letter")]).chain(chars(" Maria")).collect();
    let (xml, _) = crate::docx::tests::as_foreign(&d);
    assert!(!xml.contains("titlePg") && xml.contains("w:type=\"default\""), "{xml}");

    // `<w:sectPr/>` breaks the page too; a size out of all bounds
    let d = word(NORMAL, &("<w:p><w:pPr><w:sectPr/></w:pPr><w:r><w:t>a</w:t></w:r></w:p>".to_string() + &p("", &[("<w:sz w:val=\"4294967295\"/>", "b")]) + LAST), &[]);
    assert_eq!(d.els.iter().filter(|e| **e == c(Code::HPg)).count(), 1);
    assert!(d.els.iter().all(|e| !matches!(e, El::Code(Code::Font(f)) if f.size_cpt > 163_800)));
}

/// By hand (WD_DIR=folder): files to look at in LibreOffice (tables
/// behind other margins, a title page, indents, sections, number forms as
/// .docx and .pdf);
/// every .docx in its folder `back` is read and told.
#[test]
#[ignore]
fn by_hand() {
    let dir = std::path::PathBuf::from(std::env::var("WD_DIR").unwrap());
    for (n, pos, moved) in [("left", TblPos::Left, true), ("right", TblPos::Right, true), ("center", TblPos::Center, true), ("full", TblPos::Full, true), ("pleft", TblPos::Left, false), ("pright", TblPos::Right, false), ("pfull", TblPos::Full, false), ("pset", TblPos::Set(1800), false)] {
        let d = make(pos, moved);
        std::fs::write(dir.join(format!("{n}.odt")), crate::odt::write_odt(&d).unwrap()).unwrap();
        std::fs::write(dir.join(format!("{n}.rtf")), crate::export::to_rtf(&d)).unwrap();
        std::fs::write(dir.join(format!("{n}.docx")), crate::docx::write_docx(&d).unwrap()).unwrap();
    }
    std::fs::write(dir.join("indents.docx"), crate::docx::write_docx(&indented()).unwrap()).unwrap();
    let mut d = Document::new();
    let (h, s) = (|h| Code::Fmt(Fmt::LnHeight(h)), |s| Code::Fmt(Fmt::ParaSpacing(s)));
    for (n, c) in [vec![], vec![Code::LineSpacing(150)], vec![Code::LineSpacing(200)], vec![Code::LineSpacing(100), h(Some(400))], vec![h(None), s(200)], vec![s(100)]].into_iter().enumerate() {
        d.els.extend(c.into_iter().map(El::Code));
        d.els.extend(chars(&format!("P{n} {}", "word ".repeat(30))).chain([El::Code(Code::HRt)]));
    }
    let dec = || El::Code(Code::Fmt(Fmt::DecTab));
    d.els.extend([El::Code(Code::TblDef { cols: vec![2400, 2400] }), El::Code(Code::Row), El::Code(Code::Cell), dec()]);
    d.els.extend(chars("12.5").chain([El::Code(Code::Cell)]).chain(chars("x")).chain([El::Code(Code::Row), El::Code(Code::Cell), dec()]).chain(chars("3.75")).chain([El::Code(Code::Cell)]).chain(chars("y")).chain([El::Code(Code::TblOff)]).chain(chars("end")));
    std::fs::write(dir.join("spacing.docx"), crate::docx::write_docx(&d).unwrap()).unwrap();
    println!("spacing: {}", lines_of(&d));
    std::fs::write(dir.join("notes.docx"), crate::docx::write_docx(&noted()).unwrap()).unwrap();
    println!("notes: {:?}", notes_of(&noted()));
    println!("indents: {}", codes_of(&indented()));
    let hd = |w: u8, o, t: &str| El::Code(Code::HeadFoot { which: w, occ: o, els: chars(t).collect() });
    let pages = |v: Vec<El>| Document { els: v.into_iter().chain(["one", "two", "three", "four"].iter().flat_map(|t| chars(t).chain([El::Code(Code::HPg)]))).chain(chars("five")).collect(), ..Document::new() };
    use crate::doc::Occurrence as O;
    let every = pages(vec![hd(0, O::Every, "EVERY"), hd(2, O::Every, "Page \u{2}")]);
    let sides = pages(vec![hd(0, O::Odd, "ODD"), hd(1, O::Even, "EVEN"), hd(2, O::Every, "Page \u{2}")]);
    for (n, d) in [("every", every), ("sides", sides)] {
        std::fs::write(dir.join(format!("{n}.rtf")), crate::export::to_rtf(&d)).unwrap();
        std::fs::write(dir.join(format!("{n}.odt")), crate::odt::write_odt(&d).unwrap()).unwrap();
    }
    std::fs::write(dir.join("sections.docx"), crate::docx::write_docx(&sections()).unwrap()).unwrap();
    println!("sections: {}", crate::stream::write(&sections()));
    let mut d = Document::new();
    d.els = vec![El::Code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: chars("Head \u{2}").collect() }), El::Code(Code::CenterPage), El::Code(Code::Suppress(4))];
    d.els.extend(chars("Title").chain([El::Code(Code::HPg)]).chain(chars("Second page")).chain([El::Code(Code::HPg)]).chain(chars("Third page")));
    std::fs::write(dir.join("title.docx"), crate::docx::write_docx(&d).unwrap()).unwrap();
    println!("title as a foreign file: {}", crate::stream::write(&crate::docx::tests::as_foreign(&d).1));
    let mut d = Document::new();
    for f in ["Gabriola", "Candara", "Constantia", "Georgia", "Corbel", "Calibri", "Cambria"].into_iter().filter(|f| has(f)) {
        d.els.push(el_font(f));
        d.els.extend(chars(f));
        for (g, w) in [(0, 0), (1, 0), (2, 0), (0, 1), (0, 2), (2, 2)] {
            println!("{f} {g}{w}: {}", crate::pagerender::has_figures(f, crate::fmt::num_forms(g, w)));
            d.els.push(nf(g, w));
            d.els.extend(chars(" 0123456789"));
        }
        d.els.extend([nf(0, 0), El::Code(Code::HRt)]);
    }
    std::fs::write(dir.join("numbers.docx"), crate::docx::write_docx(&d).unwrap()).unwrap();
    let mut wp = fresh(false);
    wp.ed().doc = d;
    wp.ed().relayout();
    std::fs::write(dir.join("numbers.pdf"), crate::pdfw::write(&crate::print::pages_of(&mut wp), "t")).unwrap();
    use crate::keys::{Func, Input};
    [Input::Func(Func::Font), Input::Char('6')].into_iter().for_each(|k| {
        wp.input(k);
    });
    for _ in 0..2 {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (21..25).for_each(|r| println!("|{}|", (0..80).map(|c| g.cells[r * 80 + c].ch).collect::<String>()));
        wp.input(Input::Char('5'));
    }
    for e in std::fs::read_dir(dir.join("back")).into_iter().flatten().flatten() {
        println!("=== {}\n{}", e.path().display(), crate::stream::write(&crate::fileio::load(&e.path()).unwrap()));
    }
}

// ---------------------------------------------------------------- second review

/// The `w:ind` of the paragraphs of a document made of Word's paragraph
/// with `ind`, read and written again.
fn ind_again(ind: &str) -> Vec<String> {
    let d = word(NORMAL, &(p("", &[("", "a")]) + &p(&format!("<w:ind {ind}/>"), &[("", "b")]) + LAST), &[]);
    let (xml, _) = crate::docx::tests::as_foreign(&d);
    xml.split("<w:ind ").skip(1).map(|x| x.split("/>").next().unwrap().to_string()).collect()
}

/// Word's indents that are not at a tab stop, and those a few twips beside
/// one, are written back as they were.
#[test]
fn wd_word_indents_are_written_back() {
    for (l, r, h) in [(1080, 0, -720), (1134, 0, -720), (1800, 0, -720), (900, 300, -720), (0, 0, -720), (720, 0, -720), (360, 0, -360), (706, 0, -706), (709, 0, -709), (2880, 0, -1423), (1440, 0, 12), (2880, 1440, 0), (1440, 0, -720)] {
        let first = |r: &str| match h {
            0 => String::new(),
            1.. => format!("{r}w:firstLine=\"{h}\""),
            _ => format!("{r}w:hanging=\"{}\"", -h),
        };
        assert_eq!(ind_again(&format!("w:left=\"{l}\" w:right=\"{r}\"{}", first(" "))), [format!("w:left=\"{l}\" w:right=\"{r}\"{}", first(" "))]);
    }
}

/// The bookmark counts only for the indent it was written with, and is no
/// bookmark of the document.
#[test]
fn wd_the_mark_of_an_indent_is_for_that_indent() {
    let mut d = Document::from_text("a\n");
    d.els.extend([El::Code(Code::LRMargin { left: 1800, right: 1200 }), El::Code(Code::Indent)].into_iter().chain(chars("b")));
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    let body = &xml[xml.find("<w:body>").unwrap() + 8..xml.find("</w:body>").unwrap()];
    assert_eq!(body.matches("w:name=\"_bsw").count(), 1, "{body}");
    assert_eq!(codes_of(&b), codes_of(&d));
    assert!(!b.els.iter().any(|e| matches!(e, El::Code(Code::Bookmark(_)))));
    // (somebody moved the paragraph in Word)
    assert!(body.contains("w:left=\"1440\""), "{body}");
    let e = word(NORMAL, &body.replace("w:left=\"1440\"", "w:left=\"1000\""), &[]);
    assert!(!codes_of(&e).contains("Indent") && codes_of(&e).contains("[L/R Mar:"), "{}", codes_of(&e));
    // (names somebody else might have given)
    for n in ["_bsw", "_bsw1", "_bsw1_", "_bsw1_zzzzzzzzzzzzzzzzzzz", "_bsw1_\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}x"] {
        word(NORMAL, &(p("<w:ind w:left=\"720\"/>", &[]).replace("</w:pPr>", &format!("</w:pPr><w:bookmarkStart w:id=\"1\" w:name=\"{n}\"/><w:bookmarkEnd w:id=\"1\"/>")) + LAST), &[]);
    }
}

/// Numbers no document has: no more is made of them than there can be.
#[test]
fn wd_counts_of_a_file_are_bounded() {
    let cols = |d: &Document| d.els.iter().filter_map(|e| if let El::Code(Code::ColDef { cols, .. }) = e { Some(cols.len()) } else { None }).max().unwrap_or(0);
    for n in ["24", "25", "100000", "2147483647", "99999999999"] {
        assert_eq!(cols(&word(NORMAL, &(p("", &[("", "a")]) + &LAST.replace("<w:cols w:space=\"720\"/>", &format!("<w:cols w:num=\"{n}\" w:space=\"99999999\"/>"))), &[])), 24, "{n}");
    }
    let many = format!("<w:cols w:num=\"2\">{}</w:cols>", "<w:col w:w=\"100\" w:space=\"10\"/>".repeat(1000));
    assert_eq!(cols(&word(NORMAL, &(p("", &[("", "a")]) + &LAST.replace("<w:cols w:space=\"720\"/>", &many)), &[])), 24);
    assert_eq!(crate::columns::even_columns(usize::MAX, 100, 0, 9000).len(), 24);

    // page, note and list numbers: as roman numbers they are text
    let d = word(NORMAL, &(p("", &[("", "a")]) + &LAST.replace("<w:cols", "<w:pgNumType w:fmt=\"lowerRoman\" w:start=\"4294967295\"/><w:cols")), &[]);
    assert!(d.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::PgNumRoman(32_767))))), "{}", crate::stream::write(&d));

    // a page, tab stops, cells
    let mad = p("<w:tabs><w:tab w:val=\"left\" w:pos=\"2147483647\"/></w:tabs><w:ind w:left=\"2147483647\"/>", &[("", "a")]) + "<w:sectPr><w:pgSz w:w=\"2147483647\" w:h=\"0\"/><w:pgMar w:left=\"2147483647\" w:right=\"-2147483648\" w:top=\"99999999\" w:bottom=\"99999999\"/></w:sectPr>";
    let (d, new) = (word(NORMAL, &mad, &[]), Document::new());
    assert_eq!((d.init.page_width, d.init.page_height, d.init.left, d.init.right), (new.init.page_width, new.init.page_height, new.init.left, new.init.right));
    assert!(!d.els.iter().any(|e| matches!(e, El::Code(Code::TabSet(_) | Code::LRMargin { .. }))));

    // .rtf
    let d = crate::rtf::read(b"{\\rtf1 \\pard\\fi2147483647\\sa2147483647 a\\par\\trowd\\trrh-2147483648\\trleft-2147483648\\cellx2147483647\\intbl b\\cell\\row\\pard c}").unwrap();
    assert!(d.els.iter().all(|e| !matches!(e, El::Code(Code::Fmt(Fmt::FirstIndent(_))))));

    // .odt: rows, cells and spaces that repeat
    let cell = format!("<table:table-cell table:number-columns-repeated=\"4000000000\"><text:p>{}</text:p></table:table-cell>", "x".repeat(3000));
    let row = format!("<table:table-row table:number-rows-repeated=\"4000000000\">{cell}</table:table-row>");
    let x = format!("<?xml version=\"1.0\"?><office:document xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:mimetype=\"application/vnd.oasis.opendocument.text\"><office:body><office:text><text:p>a<text:s text:c=\"4000000000\"/></text:p><table:table>{row}</table:table></office:text></office:body></office:document>");
    let d = crate::odt::read_fodt(x.as_bytes()).unwrap();
    assert!((1_000_000..1_200_000).contains(&d.els.len()), "{}", d.els.len());
}

/// 60,000 paragraphs with indents of their own (each looked through the
/// whole section up to it).
#[test]
fn wd_many_indented_paragraphs() {
    let body: String = (0..60_000).map(|k| format!("<w:p><w:pPr><w:ind w:left=\"{}\"/></w:pPr><w:r><w:t>text</w:t></w:r></w:p>", 100 + k * 7 % 5000)).collect();
    let t = std::time::Instant::now();
    let d = word(NORMAL, &(body + LAST), &[]);
    assert!(d.els.len() > 300_000);
    assert!(t.elapsed().as_secs() < 15, "{:?}", t.elapsed());
}

/// A header behind a table at the top of a page is that of the next page.
#[test]
fn wd_a_header_behind_a_table_at_the_top() {
    let hd = |t: &str| El::Code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: chars(t).collect() });
    let mut d = Document::new();
    d.els = chars("one").chain([El::Code(Code::HPg), hd("FIRST")]).chain(crate::tables::new_table(2, 1, 4800)).chain([hd("REST")]).chain(chars(&"text ".repeat(700))).collect();
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains("FIRST") && xml.contains("REST"), "{}", &xml[..2000]);
    let heads: Vec<String> = b.els.iter().filter_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(crate::fmt_build::plain(els)) } else { None }).collect();
    assert!(heads.contains(&"FIRST".into()) && heads.contains(&"REST".into()), "{heads:?}");
}

/// Codes behind a page break in front of columns make no empty line.
#[test]
fn wd_codes_in_front_of_columns_at_the_top_of_a_page() {
    let mut d = Document::new();
    let def = El::Code(Code::ColDef { kind: crate::doc::ColKind::Newspaper, cols: vec![(1200, 4200), (4800, 7800)] });
    d.els = chars("a").chain([El::Code(Code::HPg), El::Code(Code::Fmt(Fmt::Force { odd: false })), El::Code(Code::PageNumber(10)), def, El::Code(Code::ColOn)]).chain(chars("b")).chain([El::Code(Code::ColOff)]).chain(chars("c")).collect();
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    let (_, b2) = crate::docx::tests::as_foreign(&b);
    let n = |c: fn(&Code) -> bool, d: &Document| d.els.iter().filter(|e| e.code().is_some_and(c)).count();
    for x in [&b, &b2] {
        let s = crate::stream::write(x);
        assert_eq!((n(|c| *c == Code::HPg, x), n(|c| matches!(c, Code::Fmt(Fmt::Force { odd: false })), x), n(|c| *c == Code::PageNumber(10), x), n(|c| *c == Code::ColOn, x)), (1, 1, 1, 1), "{s}\n{xml}");
        assert!(n(|c| *c == Code::HRt, x) <= 1, "{s}");
    }
}

/// Date fields: the language they are worked out in, and those without a
/// result.
#[test]
fn wd_date_fields_language_and_no_result() {
    let mut d = Document::new();
    d.els = vec![El::Code(Code::DateCode("3 1, 4".into()))];
    let styles = |d: &Document| part_of(&crate::docx::write_docx(d).unwrap(), "word/styles.xml");
    assert!(styles(&d).contains("<w:lang w:val=\"en-US\"/>"));
    assert!(crate::odt::write_fodt(&d).contains("fo:language=\"en\" fo:country=\"US\""));
    d.els.insert(0, El::Code(Code::Fmt(Fmt::Lang("DE".into()))));
    assert!(styles(&d).contains("<w:lang w:val=\"de-DE\"/>"));
    assert!(crate::odt::write_fodt(&d).contains("fo:language=\"de\" fo:country=\"DE\""));

    let ch = |t: &str| format!("<w:r><w:fldChar w:fldCharType=\"{t}\"/></w:r>");
    let ins = "<w:r><w:instrText xml:space=\"preserve\"> DATE \\@ \"MMMM d, yyyy\" </w:instrText></w:r>";
    let text = "<w:r><w:t>behind</w:t></w:r>";
    let dates = |d: &Document| d.els.iter().filter(|e| matches!(e, El::Code(Code::DateCode(f)) if f == "3 1, 4")).count();
    let d = word(NORMAL, &format!("<w:p>{}{ins}{}{text}</w:p>{LAST}", ch("begin"), ch("end")), &[]);
    assert!(dates(&d) == 1 && d.plain_text(0, d.len()).contains("behind"), "{}", crate::stream::write(&d));
    // (its end is missing: the next paragraph is text)
    let d = word(NORMAL, &format!("<w:p>{}{ins}{}<w:r><w:t>x</w:t></w:r></w:p><w:p>{text}</w:p>{LAST}", ch("begin"), ch("separate")), &[]);
    assert!(dates(&d) == 1 && d.plain_text(0, d.len()).contains("behind"), "{}", crate::stream::write(&d));

    let rtf = |f: &str| crate::rtf::read(format!("{{\\rtf1 a{f}behind\\par next}}").as_bytes()).unwrap();
    for f in ["{\\field{\\*\\fldinst{ DATE \\\\@ \"MMMM d, yyyy\" }}}", "{\\field{\\*\\fldinst DATE \\\\@ \"MMMM d, yyyy\"}{\\fldrslt x}}"] {
        let d = rtf(f);
        assert!(dates(&d) == 1 && d.plain_text(0, d.len()).contains("behind") && d.els[1].code().is_some(), "{f}: {}", crate::stream::write(&d));
    }
}

fn part_of(bytes: &[u8], n: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    std::io::Read::read_to_string(&mut z.by_name(n).unwrap(), &mut s).unwrap();
    s
}

/// The order of the elements the schema wants.
#[test]
fn wd_element_order() {
    let mut d = Document::new();
    let hd = |w: u8, o| El::Code(Code::HeadFoot { which: w, occ: o, els: chars("H").collect() });
    d.els = [hd(0, crate::doc::Occurrence::Odd), hd(1, crate::doc::Occurrence::Even), El::Code(Code::Hyphenation(true)), El::Code(Code::ParNum(Some(1))), El::Code(Code::Indent)].into_iter().chain(chars("x")).collect();
    d.track = true;
    let b = crate::docx::write_docx(&d).unwrap();
    let ordered = |x: &str, tags: &[&str]| {
        let at: Vec<usize> = tags.iter().map(|t| x.find(t).unwrap_or_else(|| panic!("{t}: {x}"))).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{tags:?}: {x}");
    };
    ordered(&part_of(&b, "word/settings.xml"), &["<w:trackRevisions", "<w:defaultTabStop", "<w:autoHyphenation", "<w:evenAndOddHeaders", "<w:footnotePr"]);
    let x = part_of(&b, "word/document.xml");
    ordered(&x[x.find("<w:pPr>").unwrap()..], &["<w:widowControl", "<w:numPr", "<w:spacing", "<w:jc"]);
}

/// .odt: what a table cell switches on or off holds in the next cells and
/// behind the table, as in .docx.
#[test]
fn wd_formats_go_on_through_table_cells_in_odt() {
    let (on, off) = (|a| El::Code(Code::AttrOn(a)), |a| El::Code(Code::AttrOff(a)));
    let c = El::Code;
    let mut d = Document::new();
    d.els = [on(Attr::Bold)].into_iter().chain(chars("Heading")).chain([c(Code::HRt), c(Code::TblDef { cols: vec![1200, 1200] }), c(Code::Row), c(Code::Cell), off(Attr::Bold)])
        .chain(chars("c11")).chain([on(Attr::Italic), on(Attr::Underline), c(Code::Cell)]).chain(chars("c12")).chain([off(Attr::Italic), c(Code::TblOff)]).chain(chars("after")).chain([off(Attr::Underline), c(Code::HRt)]).chain(chars("next")).collect();
    let want = [("Heading", "b"), ("c11", ""), ("c12", "iu"), ("after", "u"), ("next", "")];
    let look = |d: &Document| {
        let mut a = crate::doc::AttrSet::default();
        let mut v: Vec<(String, String)> = vec![];
        for e in &d.els {
            match e {
                El::Ch(ch) => {
                    let s: String = [(Attr::Bold, 'b'), (Attr::Italic, 'i'), (Attr::Underline, 'u')].iter().filter(|x| a.has(x.0)).map(|x| x.1).collect();
                    match v.last_mut() {
                        Some(l) if l.1 == s && !l.0.ends_with('|') => l.0.push(*ch),
                        _ => v.push((ch.to_string(), s)),
                    }
                }
                El::Code(Code::AttrOn(x)) => a.set(*x, true),
                El::Code(Code::AttrOff(x)) => a.set(*x, false),
                El::Code(Code::HRt | Code::Cell | Code::Row | Code::TblOff | Code::TblDef { .. }) => {
                    if let Some(l) = v.last_mut().filter(|l| !l.0.ends_with('|')) {
                        l.0.push('|');
                    }
                }
                _ => {}
            }
        }
        v.into_iter().map(|(t, s)| (t.trim_end_matches('|').to_string(), s)).collect::<Vec<_>>()
    };
    let want: Vec<(String, String)> = want.iter().map(|w| (w.0.into(), w.1.into())).collect();
    assert_eq!(look(&d), want);
    // (our own part is of the XML only in .docx: these are read as they are)
    let x = crate::odt::write_fodt(&d);
    assert_eq!(look(&crate::odt::read_fodt(x.as_bytes()).unwrap()), want, "{x}");
    assert_eq!(look(&crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap()), want);
}

/// .rtf and .odt: a header for every page, the page number, and what is
/// said to be lost.
#[test]
fn wd_headers_of_rtf_and_odt() {
    use crate::doc::Occurrence as O;
    let hd = |w: u8, o, t: &str| El::Code(Code::HeadFoot { which: w, occ: o, els: chars(t).collect() });
    let lost = |d: &Document, e: &str| crate::borders::format_losses(std::path::Path::new(&format!("a.{e}")), d);
    let mut d = Document::from_text("text");
    d.els.splice(0..0, [hd(0, O::Every, "Top"), hd(2, O::Every, "Page \u{2}")]);
    let r = crate::export::to_rtf(&d);
    assert!(!r.contains("\\facingp") && r.contains("{\\header\\pard") && r.contains("{\\footer\\pard") && r.contains("PAGE"), "{r}");
    assert!(crate::odt::write_fodt(&d).contains("Page <text:page-number"));
    assert!(lost(&d, "rtf").is_empty() && lost(&d, "odt").is_empty());
    for b in [crate::rtf::read(r.as_bytes()).unwrap(), crate::odt::read_fodt(crate::odt::write_fodt(&d).as_bytes()).unwrap()] {
        let foot = b.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { which: 2, els, .. }) = e { Some(els.clone()) } else { None }).unwrap();
        assert!(foot.iter().any(|e| *e == El::Code(Code::Fmt(Fmt::InsertPgNum("\u{2}".into())))), "{foot:?}");
    }
    // odd and even pages: the footer for every page stands on both
    d.els[0] = hd(0, O::Odd, "Odd");
    d.els.insert(1, hd(1, O::Even, "Even"));
    let r = crate::export::to_rtf(&d);
    for x in ["\\facingp", "{\\headerr\\", "{\\headerl\\", "{\\footerr\\", "{\\footerl\\"] {
        assert_eq!(r.matches(x).count(), 1, "{x}: {r}");
    }
    assert!(lost(&d, "rtf").is_empty());
    // what only a page or a part of the text has
    d.els.extend([El::Code(Code::HPg), hd(0, O::Odd, "Other"), El::Code(Code::PageNumber(1)), El::Code(Code::Fmt(Fmt::Force { odd: true })), El::Code(Code::Suppress(1)), El::Code(Code::CenterPage)]);
    assert_eq!(crate::export::to_rtf(&d).matches("{\\headerr\\").count(), 1);
    for e in ["rtf", "odt"] {
        assert_eq!(lost(&d, e).len(), 5, "{:?}", lost(&d, e));
    }
    assert!(lost(&d, "docx").is_empty());
}

/// Every margin with every indent, behind one another: the codes come back,
/// and the second time as the first.
#[test]
fn wd_grid_of_margins_and_indents() {
    let (i, dbl, back) = (|| El::Code(Code::Indent), || El::Code(Code::DblIndent), || El::Code(Code::MarRel));
    let kinds = [vec![], vec![i()], vec![i(), i()], vec![dbl()], vec![dbl(), dbl()], vec![back()], vec![i(), back()], vec![dbl(), back()], vec![i(), i(), back()], vec![i(), i(), back(), back()]];
    let mut wrong = vec![];
    let mut n = 0;
    for l in [600, 1100, 1200, 1210, 1800, 2100, 2400, 3000] {
        for r in [600, 1200, 1500, 1800] {
            for (k, a) in kinds.iter().enumerate() {
                let mut d = Document::from_text("One\n");
                d.els.extend([El::Code(Code::LRMargin { left: l, right: r })].into_iter().filter(|_| (l, r) != (1200, 1200)).chain(a.clone()).chain(chars("Two")).chain([El::Code(Code::HRt)]).chain(kinds[(k * 3 + 1) % kinds.len()].clone()).chain(chars("Three")));
                let (_, b) = crate::docx::tests::as_foreign(&d);
                let (_, b2) = crate::docx::tests::as_foreign(&b);
                n += 1;
                if codes_of(&d) != codes_of(&b) || codes_of(&b2) != codes_of(&b) {
                    wrong.push(format!("{} -> {} -> {}", codes_of(&d), codes_of(&b), codes_of(&b2)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {n}\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

// ---------------------------------------------------------------- the last pass

/// The codes for the room between lines and paragraphs, and the text.
fn lines_of(d: &Document) -> String {
    d.els.iter().filter_map(|e| match e {
        El::Ch(c) => Some(c.to_string()),
        El::Code(c @ (Code::LineSpacing(_) | Code::HRt | Code::Fmt(Fmt::LnHeight(_) | Fmt::ParaSpacing(_)))) => Some(crate::reveal::code_text(c)),
        _ => None,
    }).collect()
}

/// `w:spacing`: of the paragraph, its style, a table, the document; it is
/// written back as it was.
#[test]
fn wd_line_spacing_of_word() {
    let at = |ppr: &str, t: &str| p(ppr, &[("", t)]);
    let flat = "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"Wide\"><w:name w:val=\"Wide\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:spacing w:line=\"480\" w:lineRule=\"auto\"/></w:pPr></w:style>";
    let body = at("", "a") + &at("<w:spacing w:line=\"360\" w:lineRule=\"auto\"/>", "b") + &at("<w:pStyle w:val=\"Wide\"/>", "c") + &at("<w:spacing w:line=\"400\" w:lineRule=\"exact\"/>", "d")
        + &at("<w:spacing w:line=\"600\" w:lineRule=\"atLeast\"/>", "e") + &at("<w:spacing w:line=\"200\" w:lineRule=\"atLeast\"/>", "f") + &at("<w:spacing w:after=\"220\"/>", "g") + &at("", "h") + LAST;
    let d = word(flat, &body, &[]);
    assert_eq!(d.init.line_spacing, 100);
    assert_eq!(lines_of(&d), "a[HRt][Ln Spacing:1.5]b[HRt][Ln Spacing:2]c[HRt][Ln Spacing:1][Ln Height:0.28\"]d[HRt][Ln Height:0.42\"]e[HRt][Ln Height:Auto]f[HRt][Para Spacing:1.85]g[HRt][Para Spacing:1.0]h"); // (11 points on a line of 11 and 2 points)
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    let main = &xml[xml.find("<w:body>").unwrap()..];
    let sp: Vec<&str> = main.split("<w:spacing ").skip(1).map(|x| x.split("/>").next().unwrap()).collect();
    let want: Vec<String> = [(0, 240, "auto"), (0, 360, "auto"), (0, 480, "auto"), (0, 400, "exact"), (0, 600, "exact"), (0, 240, "auto"), (220, 240, "auto"), (0, 240, "auto")].iter().map(|(a, l, r)| format!("w:before=\"0\" w:after=\"{a}\" w:line=\"{l}\" w:lineRule=\"{r}\"")).collect();
    assert_eq!(sp[..8], want.iter().map(|s| s.as_str()).collect::<Vec<_>>()[..]);
    assert_eq!(lines_of(&b), lines_of(&d));

    // Word 2016: 1.08 lines and 8 points behind a paragraph, a table without
    let grid = "<w:style w:type=\"table\" w:styleId=\"TableGrid\"><w:name w:val=\"Table Grid\"/><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr></w:style>";
    let tbl = format!("<w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/></w:tblPr><w:tblGrid><w:gridCol w:w=\"2000\"/></w:tblGrid><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>", at("", "cell"));
    let hdr = format!("<w:hdr {NS}><w:p><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr></w:p></w:hdr>");
    let rels = "<Relationships><Relationship Id=\"rId7\" Type=\"x\" Target=\"header1.xml\"/></Relationships>";
    let last = LAST.replace("<w:pgSz", "<w:headerReference w:type=\"default\" r:id=\"rId7\"/><w:pgSz");
    let d = word(&format!("{NORMAL}{grid}"), &(at("", "a") + &at("", "b") + &tbl + &at("", "c") + &last), &[("word/header1.xml", &hdr), ("word/_rels/document.xml.rels", rels)]);
    assert_eq!(d.init.line_spacing, 108);
    let s = lines_of(&d);
    assert!(s.starts_with("[Para Spacing:1.57]a[HRt]b") && s.contains("[Ln Spacing:1][Para Spacing:1.0]cell[Ln Spacing:1.08][Para Spacing:1.57]c"), "{s}");
    assert!(!d.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { els, .. }) if !els.is_empty())), "{}", crate::stream::write(&d));
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    assert!(xml.matches("w:line=\"259\"").count() >= 3, "{xml}");
    assert_eq!(lines_of(&b).replace("[HRt]", ""), s.replace("[HRt]", ""));
}

/// [Dec Tab] in a cell comes back.
#[test]
fn wd_decimal_tab_in_a_cell() {
    let (dec, cell) = (|| El::Code(Code::Fmt(Fmt::DecTab)), || El::Code(Code::Cell));
    let mut d = Document::new();
    d.els = vec![El::Code(Code::TblDef { cols: vec![2400, 2400, 2400] }), El::Code(Code::Row), cell(), dec()];
    d.els.extend(chars("12.5").chain([cell()]).chain(chars("x")).chain([cell(), dec()]).chain(chars("3")).chain([El::Code(Code::TblOff)]).chain(chars("end")));
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    assert_eq!(xml.matches("<w:tab w:val=\"decimal\"").count(), 2, "{xml}");
    let s = |d: &Document| d.els.iter().filter(|e| matches!(e, El::Ch(_) | El::Code(Code::Cell | Code::TabSet(_) | Code::Fmt(Fmt::DecTab)))).cloned().collect::<Vec<_>>();
    assert_eq!(s(&b), s(&d));
}

/// Dates without a picture, times, quotes; one header of a kind at the top
/// of a page.
#[test]
fn wd_dates_and_first_headers() {
    use crate::datefmt51::{from_word, from_word_in, word_instr};
    assert_eq!(from_word_in("DATE", true).as_deref(), Some("%1.%2.4"));
    assert_eq!(from_word_in("TIME", true).as_deref(), Some("%7:9"));
    assert!(word_instr("8:9 0").starts_with("TIME ") && word_instr("3 1").starts_with("DATE ") && word_instr("no date").starts_with("DATE "));
    for f in ["8:90", "3 1 o'clock", "\"3\" 1"] {
        assert_eq!(from_word(&word_instr(f)).as_deref(), Some(f));
    }
    let (_, b) = crate::docx::tests::as_foreign(&sections());
    let heads: Vec<String> = b.els.iter().filter_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(crate::fmt_build::plain(els)) } else { None }).collect();
    assert_eq!(heads, ["Letter", "Page two", "Two"]);
}

// ---------------------------------------------------------------- the third review

/// What a tracked change of format keeps of the old format is not read:
/// spacing, indents, tabs, justification, font, attributes, margins, cells.
#[test]
fn wd_the_old_format_of_a_tracked_change_is_not_read() {
    let who = "w:id=\"9\" w:author=\"Maria > M\" w:date=\"2026-01-01T00:00:00Z\"";
    let ppr = "<w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>";
    let ppo = format!("<w:pPrChange {who}><w:pPr><w:pStyle w:val=\"X\"/><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/></w:numPr><w:tabs><w:tab w:val=\"right\" w:pos=\"5000\"/></w:tabs><w:spacing w:after=\"200\" w:line=\"480\" w:lineRule=\"auto\"/><w:ind w:left=\"1000\"/><w:jc w:val=\"center\"/></w:pPr></w:pPrChange>");
    let rpo = format!("<w:rPrChange {who}><w:rPr><w:rFonts w:ascii=\"Arial\" w:hAnsi=\"Arial\"/><w:b/><w:sz w:val=\"40\"/></w:rPr></w:rPrChange>");
    let seo = format!("<w:sectPrChange {who}><w:sectPr><w:pgSz w:w=\"9000\" w:h=\"9000\"/><w:pgMar w:top=\"99\" w:right=\"99\" w:bottom=\"99\" w:left=\"99\"/><w:cols w:num=\"2\"/></w:sectPr></w:sectPrChange>");
    let make = |old: bool| {
        let o = |s: &str| if old { s.to_string() } else { String::new() };
        let par = |t: &str| format!("<w:p><w:pPr>{ppr}{}</w:pPr><w:r><w:rPr><w:i/>{}</w:rPr><w:t>{t}</w:t></w:r></w:p>", o(&ppo), o(&rpo));
        let tc = format!("<w:tcPr><w:tcW w:w=\"2000\" w:type=\"dxa\"/>{}</w:tcPr>", o(&format!("<w:tcPrChange {who}><w:tcPr><w:tcW w:w=\"900\" w:type=\"dxa\"/><w:gridSpan w:val=\"3\"/><w:shd w:val=\"clear\" w:fill=\"888888\"/></w:tcPr></w:tcPrChange>")));
        let tbl = format!("<w:tbl><w:tblPr>{}</w:tblPr><w:tblGrid><w:gridCol w:w=\"2000\"/>{}</w:tblGrid><w:tr><w:trPr>{}</w:trPr><w:tc>{tc}{}</w:tc></w:tr></w:tbl>",
            o(&format!("<w:tblPrChange {who}><w:tblPr><w:jc w:val=\"right\"/></w:tblPr></w:tblPrChange>")), o("<w:tblGridChange w:id=\"8\"><w:tblGrid><w:gridCol w:w=\"500\"/><w:gridCol w:w=\"500\"/></w:tblGrid></w:tblGridChange>"),
            o(&format!("<w:trPrChange {who}><w:trPr><w:tblHeader/></w:trPr></w:trPrChange>")), par("cell"));
        word(NORMAL, &(par("The PrChange one") + &tbl + &par("two") + &LAST.replace("</w:sectPr>", &format!("{}</w:sectPr>", o(&seo)))), &[])
    };
    let mut d = [make(false), make(true)];
    d.iter_mut().for_each(|d| d.id.clear());
    assert_eq!(crate::stream::write(&d[1]), crate::stream::write(&d[0]));
    assert!(lines_of(&d[1]).contains("The PrChange one"));
}

/// The 8 points behind a paragraph of Word are 8 points in the layout, and
/// are written as they were, in every format.
#[test]
fn wd_room_after_a_paragraph_is_that_of_word() {
    use crate::layout::{para_line, room_of_spacing, spacing_of_room};
    for line in [100, 183, 200, 233, 251, 466] {
        for t in [60, 100, 120, 160, 200, 240, 400] {
            assert_eq!(room_of_spacing(line, spacing_of_room(line, t)), t, "{line}");
        }
        for s in 100..=2000 {
            assert_eq!(spacing_of_room(line, room_of_spacing(line, s)), s, "{line}");
        }
    }
    let d = word(NORMAL, &(p("", &[("", "one")]) + &p("", &[("", "two")]) + LAST), &[]);
    let mut wp = fresh(false);
    wp.ed().doc = d.clone();
    wp.ed().relayout();
    let l = &wp.ed().layout.lines;
    let room = l[1].y - l[0].y - para_line(&d.init.font, 108, None);
    assert!((room - 133).abs() <= 2, "{room}");
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains("w:after=\"160\" w:line=\"259\""), "{xml}");
    assert_eq!(lines_of(&b), lines_of(&d));
    let rtf = crate::export::to_rtf(&d);
    assert!(rtf.contains("\\sa160"), "{rtf}");
    let sp = |d: &Document| d.els.iter().find_map(|e| if let El::Code(Code::Fmt(Fmt::ParaSpacing(s))) = e { Some(*s) } else { None });
    let o = crate::odt::read_fodt(crate::odt::write_fodt(&d).as_bytes()).unwrap();
    assert!(sp(&o).unwrap().abs_diff(sp(&d).unwrap()) <= 1, "{:?} {:?}", sp(&o), sp(&d));
    // (22 inches are the most Word takes)
    let mut d = Document::new();
    d.els = [El::Code(Code::Fmt(Fmt::LnHeight(Some(60000))))].into_iter().chain(chars("x")).collect();
    assert!(crate::docx::tests::as_foreign(&d).0.contains("w:line=\"31680\" w:lineRule=\"exact\""));
}

/// An indented last line: no empty line comes back behind it.
#[test]
fn wd_an_indented_last_line_of_a_header_comes_back() {
    let text = || -> Vec<El> { [El::Code(Code::LRMargin { left: 1800, right: 1200 })].into_iter().chain(chars("Text")).chain([El::Code(Code::HRt), El::Code(Code::Indent)]).chain(chars("x")).collect() };
    let mut d = Document::new();
    d.els = [0u8, 2].into_iter().map(|which| El::Code(Code::HeadFoot { which, occ: crate::doc::Occurrence::Every, els: text() })).collect();
    d.els.extend(chars("a").chain([El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: text() })]).chain(chars("b")));
    let (_, b) = crate::docx::tests::as_foreign(&d);
    let nested: Vec<String> = b.els.iter().filter_map(|e| match e {
        El::Code(Code::HeadFoot { els, .. } | Code::Note { els, .. }) => Some(codes_of(&Document { els: els.clone(), ..Document::new() })),
        _ => None,
    }).collect();
    assert_eq!(nested.len(), 3);
    assert!(nested.iter().all(|n| n.ends_with('x') && n.matches("[HRt]").count() == 1), "{nested:?}");
}

/// Headers of odd and even pages through .rtf; what is said to be lost.
#[test]
fn wd_rtf_headers_of_both_sides() {
    use crate::doc::Occurrence::{Discontinue, Even, Every, Odd};
    let make = |v: &[(u8, crate::doc::Occurrence, &str)]| {
        let mut d = Document::from_text("text");
        d.els.splice(0..0, v.iter().map(|h| El::Code(Code::HeadFoot { which: h.0, occ: h.1, els: chars(h.2).collect() })));
        d
    };
    let heads = |d: &Document| d.els.iter().filter_map(|e| if let El::Code(Code::HeadFoot { which, occ, els }) = e { Some((*which, *occ, crate::fmt_build::plain(els))) } else { None }).collect::<Vec<_>>();
    for v in [vec![(0, Every, "Top")], vec![(0, Odd, "O"), (1, Even, "E")], vec![(0, Every, "Top"), (2, Odd, "FO"), (3, Even, "FE")], vec![(0, Odd, "O")], vec![(1, Even, "E")]] {
        let d = make(&v);
        let b = crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap();
        assert_eq!(heads(&b), heads(&d));
        assert!(crate::borders::format_losses(std::path::Path::new("a.rtf"), &d).is_empty());
    }
    let lost = |v: &[(u8, crate::doc::Occurrence, &str)]| crate::borders::format_losses(std::path::Path::new("a.odt"), &make(v)).concat();
    assert_eq!(lost(&[(0, Every, "A"), (1, Every, "B")]), "a second header or footer on the same page");
    assert!(lost(&[(0, Every, "A"), (0, Every, "C")]).contains("change in the text"));
    assert!(lost(&[(0, Every, "A"), (0, Discontinue, "")]).contains("change in the text"));
    assert!(lost(&[(0, Every, "A"), (1, Discontinue, "")]).is_empty());
}

/// A table made of a whole sheet: the empty rows and columns to its end
/// are none; a few empty cells that repeat stay.
#[test]
fn wd_a_sheet_in_an_odt_ends_with_its_cells() {
    let mut d = Document::new();
    d.els = [El::Code(Code::TblDef { cols: vec![1200] }), El::Code(Code::Row), El::Code(Code::Cell)].into_iter().chain(chars("QQ")).chain([El::Code(Code::TblOff)]).chain(chars("end")).collect();
    let x = crate::odt::write_fodt(&d);
    let (a, b) = (x.find("<table:table ").unwrap(), x.find("</table:table>").unwrap());
    let read = |n: u32, m: u32| {
        let t = format!("<table:table><table:table-column table:number-columns-repeated=\"{n}\"/><table:table-row><table:table-cell><text:p>one</text:p></table:table-cell><table:table-cell table:number-columns-repeated=\"{}\"/></table:table-row><table:table-row table:number-rows-repeated=\"{m}\"><table:table-cell table:number-columns-repeated=\"{n}\"/></table:table-row>", n - 1);
        let d = crate::odt::read_fodt(format!("{}{t}{}", &x[..a], &x[b..]).as_bytes()).unwrap();
        (d.els.iter().filter(|e| matches!(e, El::Code(Code::Row))).count(), d.els.iter().filter(|e| matches!(e, El::Code(Code::Cell))).count())
    };
    assert_eq!(read(1024, 1_048_570), (2, 2));
    assert_eq!(read(3, 2), (3, 9));
    // what repeats between data stays: the last of 80 columns, 70 rows
    let cell = |t: &str| format!("<table:table-cell><text:p>{t}</text:p></table:table-cell>");
    let gap = |n: u32| format!("<table:table-cell table:number-columns-repeated=\"{n}\"/>");
    let rows = |t: &str| crate::odt::read_fodt(format!("{}<table:table><table:table-column table:number-columns-repeated=\"1024\"/>{t}{}", &x[..a], &x[b..]).as_bytes()).unwrap();
    let shape = |d: &Document| -> Vec<Vec<String>> {
        let k = d.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let t = crate::tables::parse(&d.els, k).unwrap();
        t.rows.iter().enumerate().map(|(r, row)| (0..row.len()).map(|c| { let (a, b) = t.cell_range(&d.els, r, c); crate::fmt_build::plain(&d.els[a..b]) }).collect()).collect()
    };
    let d = rows(&format!("<table:table-row>{}{}{}{}</table:table-row><table:table-row table:number-rows-repeated=\"70\">{}</table:table-row><table:table-row>{}{}</table:table-row><table:table-row table:number-rows-repeated=\"1048504\">{}</table:table-row>", cell("a"), gap(78), cell("z"), gap(944), gap(1024), cell("last"), gap(1023), gap(1024)));
    let s = shape(&d);
    assert_eq!((s.len(), s[0].len(), s[0][79].as_str(), s[71][0].as_str()), (73, 80, "z", "last"));
    assert!(s.iter().all(|r| r.len() == 80));
    // (few bytes that say very many cells make no more than so many)
    let many = format!("<table:table-row table:number-rows-repeated=\"100000\">{}{}{}</table:table-row>", cell("a"), gap(100_000), cell("z")).repeat(3);
    let d = rows(&many);
    assert!(d.els.len() < 2_500_000, "{}", d.els.len());
}

/// Footnotes and an endnote whose first paragraph has moved margins.
fn noted() -> Document {
    let mut d = Document::new();
    for (kind, left) in [(crate::doc::NoteKind::Foot, 1800), (crate::doc::NoteKind::Foot, 2400), (crate::doc::NoteKind::End, 1800)] {
        let m = |left| El::Code(Code::LRMargin { left, right: 1200 });
        let els = [m(left)].into_iter().chain(chars("Head moved")).chain([El::Code(Code::HRt), m(1200)]).chain(chars("Head back")).collect();
        d.els.extend(chars("text").chain([El::Code(Code::Note { kind, els })]));
    }
    d
}

fn notes_of(d: &Document) -> Vec<String> {
    d.els.iter().filter_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(codes_of(&Document { els: els.clone(), ..Document::new() })) } else { None }).collect()
}

/// The mark behind the number of a note is read; the one of a paragraph
/// that was joined to another is not.
#[test]
fn wd_moved_margins_at_the_start_of_a_note() {
    let d = noted();
    let (xml, b) = crate::docx::tests::as_foreign(&d);
    assert_eq!(notes_of(&d)[0], "[L/R Mar:1.5\",1\"]Head moved[HRt][L/R Mar:1\",1\"]Head back");
    assert_eq!(notes_of(&b), notes_of(&d));
    let k = xml.find("\"_bsw").unwrap() + 1;
    let mark = |front: &str| {
        let ind = xml[..k].rfind("<w:ind ").map(|a| &xml[a..a + xml[a..].find("/>").unwrap() + 2]).unwrap();
        let name = xml[k..].split('"').next().unwrap();
        let d = word(NORMAL, &format!("<w:p><w:r><w:t>before</w:t></w:r></w:p><w:p><w:pPr>{ind}</w:pPr>{front}<w:bookmarkStart w:id=\"1\" w:name=\"{name}\"/><w:bookmarkEnd w:id=\"1\"/><w:r><w:t>x</w:t></w:r></w:p>{LAST}"), &[]);
        codes_of(&d)
    };
    assert_eq!(mark("<w:r><w:rPr><w:rStyle w:val=\"a\"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space=\"preserve\"> </w:t></w:r>").matches("[L/R Mar").count(), 1);
    assert!(!mark("<w:r><w:t>first</w:t></w:r>").contains("[L/R Mar"));
}

/// A text that names the element of a tracked change is no tag.
#[test]
fn wd_text_that_names_a_tracked_change() {
    let old = "<w:pPrChange w:id=\"1\" w:author=\"Maria\"><w:pPr><w:jc w:val=\"center\"/></w:pPr></w:pPrChange>";
    let d = word(NORMAL, &(p("", &[("", "the element w:pPrChange isn't read, w:rPrChange > and pPrChange ")]) + &p(&format!("<w:jc w:val=\"right\"/>{old}"), &[("", "right")]) + LAST), &[]);
    assert!(d.els.contains(&El::Code(Code::Just(crate::doc::Justify::Right))) && !d.els.contains(&El::Code(Code::Just(crate::doc::Justify::Center))));
}

/// Line and paragraph spacing through .rtf: the same codes and the same
/// file in every generation, whatever the font.
#[test]
fn wd_spacing_is_stable_through_rtf() {
    for (f, size) in [("Courier New", 1000), ("Courier New", 1200), ("Arial", 1100), ("Times New Roman", 1800)] {
        for lines in [100, 108, 150, 200] {
            for room in [120, 150, 157, 200, 300] {
                let mut d = Document::new();
                d.init.font = crate::doc::FontSpec { name: f.into(), size_cpt: size };
                d.els = vec![El::Code(Code::LineSpacing(lines)), El::Code(Code::Fmt(Fmt::ParaSpacing(room)))];
                d.els.extend(chars("one").chain([El::Code(Code::HRt)]).chain(chars("two")).chain([El::Code(Code::HRt), El::Code(Code::LineSpacing(100)), El::Code(Code::Fmt(Fmt::ParaSpacing(100)))]).chain(chars("three")));
                let mut v = vec![];
                for _ in 0..4 {
                    let r = crate::export::to_rtf(&d);
                    let said = |k: &str| r.match_indices(k).map(|(a, _)| r[a..].chars().take(9).collect::<String>()).collect::<Vec<_>>();
                    v.push((said("\\sa"), said("\\sl"), if lines == 100 { lines_of(&d).replace("[Ln Spacing:1]", "") } else { lines_of(&d) }));
                    d = crate::rtf::read(r.as_bytes()).unwrap();
                }
                assert!(v.windows(2).all(|w| w[0] == w[1]), "{f} {size} {lines} {room}: {v:#?}");
            }
        }
    }
}
