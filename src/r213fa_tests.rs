//! Round 2.0.13, fixes after the review of layout, fonts and files (RA):
//! 5.1 files this program wrote up to 2.0.12 open with their typewriter
//! fonts as before, a header through DOCX grows no empty lines, a header
//! or footer for every page is on even pages too when odd and even pages
//! differ, what a file says of a font changes no font that is in use,
//! short typewriter names as whole words, small capitals of a damaged font.

use crate::doc::{Attr, Code, Document, El, FontSpec, Occurrence};
use crate::layout::Metrics;

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

fn has(family: &str) -> bool {
    crate::fonts::find_face(family, false, false).is_some_and(|f| f.family.eq_ignore_ascii_case(family))
}

fn font(name: &str, size_cpt: u32) -> FontSpec {
    FontSpec { name: name.into(), size_cpt }
}

fn t(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { El::Code(Code::HRt) } else { El::Ch(ch) }).collect()
}

fn c(code: Code) -> El {
    El::Code(code)
}

// ------------------------------------------- 1: 5.1 files of 2.0.12 and before

/// The font descriptor as this program wrote it up to 2.0.12 (wp5w.rs of
/// c66dadc): proportional unless the name has one of seven words.
fn desc_2_0_12(f: &FontSpec) -> [u8; 27] {
    let mut d: [u8; 27] = [0xDB, 0x01, 0x78, 0x00, 0x14, 0x1E, 0x0C, 0x17, 0x8C, 0x0A, 0, 0, 0x00, 0x04, 0x11, 0x40, 0xC9, 0x00, 0x87, 0xCF, 0x01, 0x00, 0x01, 0x00, 0, 0, 0];
    let size = (f.size_cpt / 2).clamp(1, 0xFFFF);
    d[0..2].copy_from_slice(&((size * 475 / 600).clamp(1, 0xFFFF) as u16).to_le_bytes());
    d[2..4].copy_from_slice(&((size / 5).clamp(1, 0xFFFF) as u16).to_le_bytes());
    d[24..26].copy_from_slice(&(size as u16).to_le_bytes());
    let n = f.name.to_lowercase();
    let fixed = ["courier", "mono", "consolas", "typewriter", "pitch", "cpi", "terminal"].iter().any(|x| n.contains(x));
    d[26] = if n.contains("bold") { 0x80 } else { 0x40 } | if n.contains("ital") || n.contains("oblique") { 0x08 } else { 0 } | if fixed { 0 } else { 0x10 };
    d
}

/// A document in the font `name` (12 points, then 10) as a 5.1 file the
/// way 2.0.12 wrote it: the file of today with the descriptors of then
/// (they differ in the byte of flags: in the font records, in the printer
/// packet and in the font change codes).
fn file_of_2_0_12(name: &str) -> Vec<u8> {
    let mut d = Document::from_text("Maria\n");
    d.init.font = font(name, 1200);
    d.els.push(c(Code::Font(font(name, 1000))));
    d.els.push(El::Ch('x'));
    let mut b = crate::wp5w::write(&d);
    let mut patched = 0;
    for f in [font(name, 1200), font(name, 1000)] {
        let old = desc_2_0_12(&f);
        let mut p = 0;
        while p + 30 <= b.len() {
            if b[p..p + 24] != old[..24] {
                p += 1;
                continue;
            }
            let flags = |x: u8| x & !0x10 == old[26] & !0x10;
            let at = if b[p + 27..p + 29] == old[24..26] && flags(b[p + 29]) {
                p + 29 // a font change code: font, hash, size, flags
            } else if b[p + 24..p + 26] == old[24..26] && flags(b[p + 26]) {
                p + 26 // a font record
            } else if p + 40 <= b.len() && b[p + 24..p + 37].iter().all(|x| *x == 0) && b[p + 37..p + 39] == old[24..26] && flags(b[p + 39]) {
                p + 39 // the printer packet
            } else {
                panic!("a descriptor in an unknown place at {p}");
            };
            b[at] = old[26];
            patched += 1;
            p += 24;
        }
    }
    // two records, the printer packet, one code (the files are, byte for
    // byte, those the 2.0.12 program wrote for these documents: compared)
    assert_eq!(patched, 4, "{name}");
    if let Ok(dir) = std::env::var("FA_OUT") {
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("old_{}.wp5", name.replace(' ', "_"))), &b);
    }
    b
}

/// Issue 59 must not change what 2.0.12 wrote: its files call "Letter
/// Gothic" proportional (it knew seven words), and it showed such a font
/// in the typewriter font all the same.
#[test]
fn a_file_of_2_0_12_keeps_its_typewriter_font() {
    setup();
    for name in ["Letter Gothic", "Prestige Elite", "Line Printer", "Pica 10", "OCR-B", "Courier 12cpi"] {
        let b = file_of_2_0_12(name);
        let d = crate::wp5::read(&b).unwrap();
        assert_eq!(d.init.font, font(name, 1200), "{name}");
        let codes: Vec<&FontSpec> = d.els.iter().filter_map(|e| if let El::Code(Code::Font(f)) = e { Some(f) } else { None }).collect();
        assert_eq!(codes, [&font(name, 1000)], "{name}");
        assert!(crate::fonts::typewriter(name), "{name} is a typewriter font");
        if !has(name) && has("Courier New") {
            assert_eq!(crate::fonts::resolve_family(name), "Courier New", "{name}");
            let m = crate::fonts::TtfMetrics::new();
            assert_eq!(m.width(&d.init.font, 1200, 'i'), 120, "{name}: ten to the inch");
            assert_eq!(crate::layout::auto_line_height(&m, &d.init.font), 200, "{name}: no leading");
        }
        // saved again it is a typewriter font in the file
        let again = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
        assert_eq!(again.init.font, d.init.font, "{name}");
    }
    // a font that is no typewriter font by its name stays what the file says
    let d = crate::wp5::read(&file_of_2_0_12("Zzfa Humanist")).unwrap();
    assert_eq!(d.init.font, font("Zzfa Humanist", 1200));
    assert!(!crate::fonts::typewriter("Zzfa Humanist"));
}

// ------------------------------------------------------- 2: header through DOCX

fn strip_stream(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write as _;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut out);
        for i in 0..z.len() {
            let mut f = z.by_index(i).unwrap();
            let name = f.name().to_string();
            let mut data = Vec::new();
            std::io::Read::read_to_end(&mut f, &mut data).unwrap();
            if name == "wp51/stream.txt" {
                data = b"#HASH 0\n".to_vec();
            }
            w.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(&data).unwrap();
        }
        w.finish().unwrap();
    }
    out.into_inner()
}

/// Through DOCX as Word hands it back (without the private part).
fn word_trip(d: &Document) -> Document {
    crate::docx::read_docx(&strip_stream(&crate::docx::write_docx(d).unwrap())).unwrap()
}

fn head_of(d: &Document, which: u8) -> Vec<El> {
    d.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { which: w, els, .. }) = e { (*w == which).then(|| els.clone()) } else { None }).unwrap_or_default()
}

/// A header that ends in italics (bold, underlined) keeps its lines on
/// every trip: the empty line written below it is not read as text.
#[test]
fn a_header_with_attributes_grows_no_lines_through_docx() {
    setup();
    let wrap = |a: Attr, s: &str| -> Vec<El> { [c(Code::AttrOn(a))].into_iter().chain(t(s)).chain([c(Code::AttrOff(a))]).collect() };
    for (name, which, els) in [
        ("italic", 0u8, wrap(Attr::Italic, "Kopf")),
        ("bold, two lines", 0, wrap(Attr::Bold, "Kopf\nzwei")),
        ("italic in bold", 0, [c(Code::AttrOn(Attr::Bold))].into_iter().chain(wrap(Attr::Italic, "Kopf")).chain([c(Code::AttrOff(Attr::Bold))]).collect()),
        ("plain", 0, t("Kopf")),
        ("footer, underlined", 2, wrap(Attr::Underline, "Fuss")),
    ] {
        let mut d = Document::new();
        d.els = [c(Code::HeadFoot { which, occ: Occurrence::Every, els: els.clone() })].into_iter().chain(t("Text")).collect();
        let lines = |d: &Document| head_of(d, which).iter().filter(|e| matches!(e, El::Code(Code::HRt))).count();
        let want = lines(&d);
        let one = word_trip(&d);
        assert_eq!(lines(&one), want, "{name}, first trip: {:?}", head_of(&one, which));
        assert_eq!(head_of(&one, which), els, "{name}");
        let two = word_trip(&one);
        let three = word_trip(&two);
        assert_eq!(head_of(&three, which), head_of(&one, which), "{name}, third trip");
    }
}

// ------------------------------------------ 3: every page, odd and even differ

/// The files of a zip package as text.
fn unzip(bytes: &[u8]) -> Vec<(String, String)> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    (0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut s = String::new();
            let _ = f.read_to_string(&mut s);
            (f.name().to_string(), s)
        })
        .collect()
}

/// The texts of the header or footer parts (`tag`: headerReference or
/// footerReference) the last section names for `ty` (default, even).
fn parts_of(files: &[(String, String)], tag: &str, ty: &str) -> Vec<String> {
    let get = |n: &str| files.iter().find(|f| f.0 == n).map(|f| f.1.clone()).unwrap_or_default();
    let (doc, rels) = (get("word/document.xml"), get("word/_rels/document.xml.rels"));
    let sect = &doc[doc.rfind("<w:sectPr").unwrap()..];
    let mut out = vec![];
    for r in sect.split(&format!("<w:{tag} ")).skip(1) {
        let r = &r[..r.find("/>").unwrap()];
        if !r.contains(&format!("w:type=\"{ty}\"")) {
            continue;
        }
        let id = r.split("r:id=\"").nth(1).unwrap().split('"').next().unwrap();
        let rel = rels.split("<Relationship ").find(|x| x.contains(&format!("Id=\"{id}\""))).unwrap();
        let target = rel.split("Target=\"").nth(1).unwrap().split('"').next().unwrap();
        let x = get(&format!("word/{target}"));
        // the text of its runs, a PAGE field as #
        let mut s = String::new();
        for piece in x.split("<w:t").skip(1) {
            if let Some(p) = piece.strip_prefix('>').or_else(|| piece.strip_prefix(" xml:space=\"preserve\">")) {
                s.push_str(&p[..p.find("</w:t>").unwrap()]);
            }
        }
        out.push(if x.contains(" PAGE ") { s.replacen('1', "#", 1) } else { s });
    }
    out
}

/// Word shows a header or footer "for all pages" on odd pages only once
/// the document has one for even pages.  Page numbers on alternating
/// sides make that so (and Header A on odd with Header B on even pages):
/// the footer for every page is then written for even pages too.
#[test]
fn a_footer_for_every_page_is_on_even_pages_too() {
    setup();
    let hf = |which: u8, occ: Occurrence, s: &str| c(Code::HeadFoot { which, occ, els: t(s) });
    let doc = |lead: Vec<El>| {
        let mut d = Document::new();
        d.els = lead;
        d.els.extend(t("One"));
        d.els.push(c(Code::HPg));
        d.els.extend(t("Two"));
        d.els.push(c(Code::HPg));
        d.els.extend(t("Three"));
        let bytes = crate::docx::write_docx(&d).unwrap();
        // (for a look with another program)
        if let Ok(dir) = std::env::var("FA_OUT") {
            let n = std::fs::read_dir(&dir).map_or(0, |r| r.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("even_")).count());
            let _ = std::fs::write(std::path::Path::new(&dir).join(format!("even_{n}.docx")), &bytes);
        }
        unzip(&bytes)
    };
    let even_odd = |f: &[(String, String)]| f.iter().any(|x| x.0 == "word/settings.xml" && x.1.contains("<w:evenAndOddHeaders/>"));
    // numbers at the top, alternating; a footer for every page
    let f = doc(vec![c(Code::PageNumberPos(4)), hf(2, Occurrence::Every, "Footer every page")]);
    assert!(even_odd(&f));
    assert_eq!(parts_of(&f, "footerReference", "default"), ["Footer every page"]);
    assert_eq!(parts_of(&f, "footerReference", "even"), ["Footer every page"]);
    assert_eq!((parts_of(&f, "headerReference", "default"), parts_of(&f, "headerReference", "even")), (vec!["#".to_string()], vec!["#".to_string()]));
    // numbers at the bottom, alternating; a header for every page
    let f = doc(vec![c(Code::PageNumberPos(8)), hf(0, Occurrence::Every, "Header every page")]);
    assert_eq!(parts_of(&f, "headerReference", "default"), ["Header every page"]);
    assert_eq!(parts_of(&f, "headerReference", "even"), ["Header every page"]);
    assert_eq!(parts_of(&f, "footerReference", "even"), ["#"]);
    // Header A on odd, Header B on even pages; a footer for every page
    let f = doc(vec![hf(0, Occurrence::Odd, "Odd head"), hf(1, Occurrence::Even, "Even head"), hf(2, Occurrence::Every, "Footer every page")]);
    assert!(even_odd(&f));
    assert_eq!((parts_of(&f, "headerReference", "default"), parts_of(&f, "headerReference", "even")), (vec!["Odd head".to_string()], vec!["Even head".to_string()]));
    assert_eq!(parts_of(&f, "footerReference", "default"), ["Footer every page"]);
    assert_eq!(parts_of(&f, "footerReference", "even"), ["Footer every page"]);
    // a footer for even pages only stays alone
    let f = doc(vec![hf(0, Occurrence::Every, "Head"), hf(3, Occurrence::Even, "Even foot")]);
    assert_eq!((parts_of(&f, "footerReference", "default"), parts_of(&f, "footerReference", "even")), (vec![], vec!["Even foot".to_string()]));
    assert_eq!(parts_of(&f, "headerReference", "even"), ["Head"]);
    // nothing differs: no part for even pages, as it was
    let f = doc(vec![c(Code::PageNumberPos(6)), hf(0, Occurrence::Every, "Header every page")]);
    assert!(!even_odd(&f));
    assert!(parts_of(&f, "headerReference", "even").is_empty() && parts_of(&f, "footerReference", "even").is_empty());
    assert_eq!((parts_of(&f, "headerReference", "default"), parts_of(&f, "footerReference", "default")), (vec!["Header every page".to_string()], vec!["#".to_string()]));
}

// --------------------------------------------- 4: what a file says of a font

/// What a file says of a font that has its substitute already changes
/// nothing: the widths in use are those of the substitute.  And of two
/// files the first is believed.
#[test]
fn a_font_in_use_stays_what_it_is() {
    setup();
    if !has("Courier New") || !has("Times New Roman") || !has("Arial") {
        return;
    }
    let m = crate::fonts::TtfMetrics::new();
    let f = font("Zzfa Unknown Face", 1200);
    let look = |m: &crate::fonts::TtfMetrics| (crate::fonts::resolve_family(&f.name), m.width(&f, 1200, 'i'), m.width(&f, 1200, 'W'), m.fixed_pitch(&f), crate::layout::auto_line_height(m, &f));
    let before = look(&m);
    assert_eq!(before.0, "Times New Roman");
    crate::fonts::note_pitch(&f.name, true);
    crate::fonts::note_sans(&f.name, true);
    assert_eq!(look(&m), before, "the metrics in use");
    assert_eq!(look(&crate::fonts::TtfMetrics::new()), before, "new metrics");
    assert!(!crate::fonts::typewriter(&f.name));
    // the same through a file: an RTF that calls the font a typewriter font
    let r = br"{\rtf1\ansi\deff0{\fonttbl{\f0\fmodern\fprq1 Zzfa Unknown Face;}{\f1\fswiss\fprq2 Zzfa Seen Later;}}\pard\f0 Maria\par}";
    let d = crate::rtf::read(r).unwrap();
    assert_eq!(d.init.font.name, "Zzfa Unknown Face");
    assert_eq!(look(&m), before, "after the file");
    // (a font of that file nobody has used is what the file says)
    assert_eq!(crate::fonts::resolve_family("Zzfa Seen Later"), "Arial");
    // the first file is believed
    crate::fonts::note_pitch("Zzfa First Fixed", true);
    crate::fonts::note_pitch("Zzfa First Fixed", false);
    assert_eq!(crate::fonts::resolve_family("Zzfa First Fixed"), "Courier New");
    crate::fonts::note_sans("Zzfa First Sans", true);
    crate::fonts::note_sans("Zzfa First Sans", false);
    crate::fonts::note_pitch("Zzfa First Sans", false);
    assert_eq!(crate::fonts::resolve_family("Zzfa First Sans"), "Arial");
}

// ------------------------------------------------- 5: names as whole words

#[test]
fn short_typewriter_names_are_whole_words() {
    for n in ["Tropical", "Typical Sans", "Epica", "Socrates", "Elitessa", "Draftsman Text", "Pitchfork"] {
        assert!(!crate::fonts::typewriter_name(n), "{n}");
    }
    for n in ["Pica 10", "Pica10", "Elite 12", "Prestige Elite", "OCR-B", "OCR A", "Draft 10cpi", "NLQ Draft", "Courier 10 Pitch", "10 pitch", "Letter Gothic", "Line Printer 16.67cpi", "Orator", "Roman 10cpi", "Lucida Console", "Zz Typewriter", "DejaVu Sans Mono"] {
        assert!(crate::fonts::typewriter_name(n), "{n}");
    }
    for n in ["Courier PS", "Prestige PS", "Pica Proportional"] {
        assert!(!crate::fonts::typewriter_name(n), "{n}");
    }
    if has("Times New Roman") && has("Arial") {
        let sub = |n: &str| if has(n) { String::new() } else { crate::fonts::resolve_family(n) };
        assert!(["Times New Roman", ""].contains(&sub("Zzfa Tropical").as_str()));
        assert!(["Times New Roman", ""].contains(&sub("Zzfa Socrates").as_str()));
        assert!(["Arial", ""].contains(&sub("Zzfa Typical Sans").as_str()));
    }
}

// ------------------------------------- 7: small capitals of a damaged font

/// A font whose table of small capitals names a glyph it does not hold
/// (an installed font with a table made by hand in the place of its own:
/// glyph 5 becomes glyph 65520): that is no small capital for the PDF
/// either.
#[test]
fn small_capitals_beyond_the_glyphs_of_a_font_are_none() {
    let b = |v: &[u16]| v.iter().flat_map(|x| x.to_be_bytes()).collect::<Vec<u8>>();
    let tag = |t: &[u8; 4]| [u16::from_be_bytes([t[0], t[1]]), u16::from_be_bytes([t[2], t[3]])];
    let (latn, smcp) = (tag(b"latn"), tag(b"smcp"));
    let scripts = b(&[1, latn[0], latn[1], 8, 4, 0, 0, 0xFFFF, 1, 0]);
    let features = b(&[1, smcp[0], smcp[1], 8, 0, 1, 0]);
    // (by difference, over a range of one glyph: 5 - 21, as 16 bits)
    let lookups = b(&[1, 4, 1, 0, 1, 8, 1, 6, 0xFFEB, 2, 1, 5, 5, 0]);
    let mut t = b(&[1, 0, 10, 10 + scripts.len() as u16, (10 + scripts.len() + features.len()) as u16]);
    t.extend([scripts, features, lookups].concat());
    assert_eq!(crate::smallcaps::substitutions(&t).into_iter().collect::<Vec<_>>(), [(5, 0xFFF0)]);
    let mut tried = 0;
    for family in ["Cambria", "Calibri", "Times New Roman", "Arial", "Liberation Serif"] {
        let Some(face) = crate::fonts::find_face(family, false, false).filter(|f| f.family.eq_ignore_ascii_case(family)) else { continue };
        let Ok(mut data) = std::fs::read(&face.path) else { continue };
        let Some((at, len)) = crate::pdfw::Sfnt::open(&data, face.index).and_then(|f| f.table(b"GSUB").map(|g| (g.as_ptr() as usize - data.as_ptr() as usize, g.len()))) else { continue };
        if len < t.len() || crate::pdfw::caps_held(data.clone(), face.index).is_none() {
            continue;
        }
        data[at..at + t.len()].copy_from_slice(&t);
        let got = crate::pdfw::caps_held(data, face.index);
        assert_eq!(got, Some((0, true)), "{family}: no small capital is left");
        tried += 1;
    }
    assert!(tried > 0 || !has("Arial"), "no font to try");
}
