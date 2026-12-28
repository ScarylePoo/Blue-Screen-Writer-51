//! Round 2.0.13, helper F1: automatic line height as 5.1 and 6.2 (forum
//! post 97) and substitutes for printer fonts that are not installed
//! (issue 59).
//!
//! Line Height: Auto, measured on the real 5.1 with its two PostScript
//! printers (PostScript Level 3 Mono, Apple LaserWriter IINTX) in 1200ths
//! of an inch, by the `Ln` of consecutive lines and by the value Format,
//! Line, Line Height, Fixed offers: Times Roman, Helvetica and Palatino
//! 6 pt 133, 8 pt 166, 9 pt 183, 10 pt 200, 10.5 pt 208, 12 pt 233, 14 pt
//! 266, 18 pt 333, 24 pt 433 (the point size and 2 points); Courier 8 pt
//! 133, 9 pt 150, 10 pt 167, 12 pt 200, 14 pt 233, 18 pt 300, 24 pt 400
//! (the point size).  Line Spacing 2 with Times 12 pt: 466, 1.5: 349.
//! Printed to a file, the base line of a line is where it was (the
//! leading lies under it).  The real 6.2 (Apple LaserWriter, and its
//! graphics font Helve-WP): Times 9 pt 0.153", 12 pt 0.194", 24 pt
//! 0.361", Helve-WP 10 pt 0.167", Courier 12 pt 0.167", 9 pt 0.125": the
//! same rule.  The fonts of a dot matrix or a LaserJet cartridge have a
//! height of their own in the printer file (Star NX-2400: 200 for every
//! font; LaserJet II Line Printer 16.67cpi: 150); the fonts of Windows
//! are scalable ones.

use crate::doc::{Code, Document, El, FontSpec};
use crate::layout::{auto_height, layout, MonoMetrics};
use crate::x6r210_tests::oracle::Prop;

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

fn has(family: &str) -> bool {
    crate::fonts::find_face(family, false, false).is_some_and(|f| f.family.eq_ignore_ascii_case(family))
}

fn font(name: &str, size_cpt: u32) -> FontSpec {
    FontSpec { name: name.into(), size_cpt }
}

fn lines_doc(n: usize, size_cpt: u32) -> Document {
    let mut d = Document::from_text(&"Maria\n".repeat(n));
    d.init.font = font("Some Font", size_cpt);
    d
}

// ------------------------------------------------- forum post 97: leading

/// The numbers measured on the real 5.1 (see the head of this file).
#[test]
fn auto_line_height_is_the_size_and_two_points_for_a_proportional_font() {
    for (cpt, want) in [(600, 133), (800, 166), (900, 183), (1000, 200), (1050, 208), (1200, 233), (1400, 266), (1800, 333), (2400, 433)] {
        assert_eq!(auto_height(cpt, false), want, "proportional, {cpt}");
    }
    // a typewriter font: no leading (as every release so far; 5.1 has 167
    // at 10 points where this program has 166)
    for (cpt, want) in [(800, 133), (900, 150), (1000, 166), (1200, 200), (1400, 233), (1800, 300), (2400, 400)] {
        assert_eq!(auto_height(cpt, true), want, "typewriter, {cpt}");
    }
}

#[test]
fn lines_of_a_proportional_font_stand_as_far_apart_as_in_5_1() {
    setup();
    let tops = |d: &Document, m: &dyn crate::layout::Metrics| layout(d, m).lines.iter().map(|l| (l.y, l.height)).collect::<Vec<_>>();
    // 12 points: 233 a line (5.1: Ln 1200, 1433, 1666)
    let d = lines_doc(3, 1200);
    assert_eq!(tops(&d, &Prop)[..3], [(1200, 233), (1433, 233), (1666, 233)]);
    // the same text in a typewriter font: 200 a line, as it was
    assert_eq!(tops(&d, &MonoMetrics)[..3], [(1200, 200), (1400, 200), (1600, 200)]);
    // 9 points on 11
    assert_eq!(tops(&lines_doc(3, 900), &Prop)[..3], [(1200, 183), (1383, 183), (1566, 183)]);
    // Line Spacing 2 and 1.5 (5.1: 1666, 2132, 2598 and then 349 a line)
    let mut d = lines_doc(3, 1200);
    d.init.line_spacing = 200;
    assert_eq!(tops(&d, &Prop)[..3], [(1200, 466), (1666, 466), (2132, 466)]);
    d.init.line_spacing = 150;
    assert_eq!(tops(&d, &Prop)[1], (1549, 349));
    // Line Height: Fixed is what it says
    let mut d = lines_doc(3, 1200);
    d.els.insert(0, El::Code(Code::Fmt(crate::fmt::Fmt::LnHeight(Some(250)))));
    assert_eq!(tops(&d, &Prop)[..2], [(1200, 250), (1450, 250)]);
}

/// 9 inches of text: 46 lines of 12 points proportional (10800 / 233), 54
/// in a typewriter font.
#[test]
fn a_page_holds_46_lines_of_12_point_proportional_text() {
    setup();
    let d = lines_doc(120, 1200);
    let on_first = |m: &dyn crate::layout::Metrics| layout(&d, m).lines.iter().filter(|l| l.page == 1).count();
    assert_eq!(on_first(&Prop), 46);
    assert_eq!(on_first(&MonoMetrics), 54);
}

/// With the fonts of this computer: Courier New has no leading, Times New
/// Roman has it, and a line with both is as high as the higher.
#[test]
fn installed_fonts_typewriter_and_proportional() {
    setup();
    if !has("Courier New") || !has("Times New Roman") {
        return;
    }
    let m = crate::fonts::TtfMetrics::new();
    let mut d = Document::from_text("Maria one\nMaria two\nMaria three\nMaria four\n");
    d.init.font = font("Courier New", 1200);
    // Times from the middle of the second line, 9 points from the end of the third
    d.els.insert(13, El::Code(Code::Font(font("Times New Roman", 1200))));
    let at = d.els.iter().rposition(|e| matches!(e, El::Ch('f'))).unwrap();
    d.els.insert(at - 7, El::Code(Code::Font(font("Times New Roman", 900))));
    let l = layout(&d, &m);
    let h: Vec<i32> = l.lines.iter().take(4).map(|x| x.height).collect();
    assert_eq!(h, [200, 233, 233, 183], "{:?}", l.lines.iter().map(|x| (x.y, x.height)).collect::<Vec<_>>());
    assert_eq!(crate::layout::auto_line_height(&m, &font("Courier New", 900)), 150);
    assert_eq!(crate::layout::auto_line_height(&m, &font("Times New Roman", 900)), 183);
}

fn wp51() -> crate::ui::Wp {
    setup();
    crate::dlg::set(false);
    let mut wp = crate::ui::Wp::new(80, 25);
    wp.cwd = std::env::temp_dir();
    wp
}

fn keys(wp: &mut crate::ui::Wp, script: &str) {
    for a in crate::parse_script(script) {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        match a {
            crate::Act::Key(k) => crate::dispatch_key(wp, k),
            crate::Act::Mouse(kind, c, r) => wp.mouse(kind, c, r),
        }
        crate::pump(wp);
        wp.after_edit();
    }
}

fn screen(wp: &crate::ui::Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
}

/// Format, Line, Line Height, Fixed offers the height Auto gives (5.1:
/// 233w for Times 12 pt, 200w for Courier 12 pt).
#[test]
fn fixed_line_height_offers_what_auto_gives() {
    if !has("Courier New") || !has("Times New Roman") {
        return;
    }
    for (name, want) in [("Times New Roman", 233), ("Courier New", 200)] {
        let mut wp = wp51();
        wp.ed().doc.init.font = font(name, 1200);
        wp.ed().relayout();
        keys(&mut wp, "{Shift-F8}\"142\"");
        let s = screen(&wp);
        let auto = crate::layout::auto_line_height(wp.ed_ref().metrics(), &font(name, 1200));
        assert_eq!(auto, want, "{name}");
        let offered = crate::doc::fmt_inches(auto);
        assert!(s.contains(&offered), "{name}: {offered} in\n{s}");
    }
}

/// (For the coordinator.)  The reference of the layout oracle with the
/// lines of proportional documents 2 points farther apart: writes the
/// file named in `F1_ORACLE_OUT` (to be copied over
/// `src/x6r210_oracle.txt` once that is decided), seeds 0..24000.
#[test]
#[ignore]
fn f1_write_oracle_reference() {
    setup();
    let out = std::env::var("F1_ORACLE_OUT").expect("F1_ORACLE_OUT=<file to write>");
    if crate::hyph::prompt_mode() > 1 {
        crate::hyph::PROMPT.store(1, std::sync::atomic::Ordering::Relaxed);
    }
    let n = 24_000u64;
    let threads = 8u64;
    let mut all: Vec<(u64, String)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|t| s.spawn(move || (t..n).step_by(threads as usize).map(|seed| (seed, crate::x6r210_tests::oracle::reference_line(seed))).collect::<Vec<_>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    all.sort();
    std::fs::write(out, all.into_iter().map(|(_, l)| l + "\n").collect::<String>()).unwrap();
}

// ------------------------------------------------ issue 59: printer fonts

const PRESTIGE: &[u8] = include_bytes!("../tests/fixtures/r213f1/prestige.wp5");
const STAR: &[u8] = include_bytes!("../tests/fixtures/r213f1/starfonts.wp5");
const PRINTER62: &[u8] = include_bytes!("../tests/fixtures/r213f1/printerfont.wpd");

fn font_codes(d: &Document) -> Vec<String> {
    d.els.iter().filter_map(|e| if let El::Code(c @ Code::Font(_)) = e { Some(crate::reveal::code_text(c)) } else { None }).collect()
}

/// A document of the real 5.1 (Star NX-2400) whose initial font is
/// "Prestige 12cpi": the name stays, the size is that of the pitch (12 to
/// the inch: 10 points), and the font it is shown and printed in is the
/// typewriter font.
#[test]
fn a_typewriter_font_of_a_printer_keeps_its_name_and_its_pitch() {
    setup();
    let d = crate::wp5::read(PRESTIGE).unwrap();
    assert_eq!(d.init.font.name, "Prestige 12cpi");
    assert!(crate::fonts::typewriter(&d.init.font.name));
    if has("Prestige 12cpi") || !has("Courier New") {
        return;
    }
    assert_eq!(d.init.font.size_cpt, 1000);
    assert_eq!(crate::fonts::resolve_family(&d.init.font.name), "Courier New");
    // twelve characters to the inch, 78 on a line of 6.5 inches, as on the printer
    let m = crate::fonts::TtfMetrics::new();
    assert_eq!(crate::layout::Metrics::width(&m, &d.init.font, d.init.font.size_cpt, 'M'), 100);
    // and no leading
    assert_eq!(crate::layout::auto_line_height(&m, &d.init.font), 166);
}

/// The fonts of the same printer in one document: the typewriter fonts by
/// their pitch, the proportional ones ("PS") at their size and in a
/// proportional font.
#[test]
fn fonts_of_a_dot_matrix_printer_by_their_nature() {
    setup();
    let d = crate::wp5::read(STAR).unwrap();
    assert_eq!(d.init.font.name, "Courier 10cpi");
    assert_eq!(d.init.font.size_cpt, 1200);
    let codes = font_codes(&d);
    if ["Prestige 12cpi", "Courier PS", "Orator 10cpi", "Script PS", "Courier 17cpi"].iter().any(|f| has(f)) || !has("Courier New") || !has("Times New Roman") {
        return;
    }
    assert_eq!(codes, ["[Font:Prestige 12cpi 10pt]", "[Font:Courier PS 12pt]", "[Font:Orator 10cpi 12pt]", "[Font:Script PS 12pt]", "[Font:Courier 17cpi 7pt]"]);
    let sub = crate::fonts::resolve_family;
    assert_eq!(sub("Prestige 12cpi"), "Courier New");
    assert_eq!(sub("Orator 10cpi"), "Courier New");
    assert_eq!(sub("Courier 17cpi"), "Courier New");
    // the file says they are proportional, whatever the name suggests
    assert_eq!(sub("Courier PS"), "Times New Roman");
    assert_eq!(sub("Script PS"), "Times New Roman");
}

/// Saved again as WordPerfect 5.1 the document names its own font, not
/// the substitute, and says that it is a typewriter font of that pitch
/// (read here from the bytes of the file: the name in the list of names,
/// the font record with its width and without the proportional flag).
#[test]
fn saved_again_the_document_keeps_the_name_of_its_font() {
    setup();
    let d = crate::wp5::read(PRESTIGE).unwrap();
    let out = crate::wp5w::write(&d);
    assert!(out.windows(15).any(|w| w == b"Prestige 12cpi\0"), "the name is in the file");
    assert!(!out.windows(11).any(|w| w == b"Courier New"), "the substitute is not");
    // the prefix index: packet 15, its first record
    let word = |o: usize| u16::from_le_bytes([out[o], out[o + 1]]) as usize;
    let long = |o: usize| u32::from_le_bytes([out[o], out[o + 1], out[o + 2], out[o + 3]]) as usize;
    let mut rec = None;
    let mut pos = 16;
    while pos != 0 && word(pos) == 0xFFFB && rec.is_none() {
        for k in 1..word(pos + 2) {
            if word(pos + 10 * k) == 15 {
                rec = Some(long(pos + 10 * k + 6));
            }
        }
        pos = long(pos + 6);
    }
    let r = rec.expect("a font record");
    assert_eq!(out[r + 49] & 0x10, 0, "not proportional");
    if !has("Prestige 12cpi") && has("Courier New") {
        assert_eq!(word(r + 25), 100, "twelve to the inch");
    }
    let again = crate::wp5::read(&out).unwrap();
    assert_eq!(again.init.font, d.init.font);
    // a second document, with font codes
    let d = crate::wp5::read(STAR).unwrap();
    let again = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    assert_eq!(font_codes(&again), font_codes(&d));
    assert_eq!(again.init.font, d.init.font);
}

/// A document typed in the real 6.2 without choosing a font: its font is
/// the one the printer starts with (Courier 12 pt on the PostScript
/// printer of the test), not Times New Roman.
#[test]
fn a_6_2_document_in_the_font_of_its_printer() {
    setup();
    let d = crate::fmt_wp6::read(PRINTER62).unwrap();
    assert_eq!(d.init.font, font("Courier", 1200));
    if !has("Courier") && has("Courier New") {
        assert_eq!(crate::fonts::resolve_family(&d.init.font.name), "Courier New");
    }
}

/// Fonts that are not installed, by their names.
#[test]
fn substitutes_by_name() {
    setup();
    if !has("Courier New") || !has("Times New Roman") || !has("Arial") {
        return;
    }
    let sub = |n: &str| if has(n) { String::new() } else { crate::fonts::resolve_family(n) };
    for n in ["Prestige Elite 10pt", "Prestige Elite", "Letter Gothic 12cpi", "Line Printer 16.67cpi", "Pica 10", "Elite 12", "Orator", "OCR-B", "Courier 10 Pitch", "Roman 10cpi", "Zz Typewriter"] {
        assert!(["Courier New", ""].contains(&sub(n).as_str()), "{n}: {}", sub(n));
    }
    for n in ["Helv 10pt", "Swiss Roman 12pt", "Univers Medium", "ITC Avant Garde Gothic Book", "CG Omega Sans", "Zz Grotesk Sans"] {
        assert!(["Arial", ""].contains(&sub(n).as_str()), "{n}: {}", sub(n));
    }
    for n in ["Dutch Roman 12pt", "Tms Rmn 10pt", "CG Times", "Zz Albertina Text", "Prestige PS", "Courier PS"] {
        assert!(["Times New Roman", ""].contains(&sub(n).as_str()), "{n}: {}", sub(n));
    }
    // a font without a name is the typewriter font, as it was
    assert_eq!(crate::fonts::resolve_family("Font #3"), "Courier New");
    // an installed font is itself
    for n in ["Arial", "Times New Roman", "Courier New"] {
        assert_eq!(crate::fonts::resolve_family(n), n);
    }
}

/// What an RTF file and a Word file say of their fonts.
#[test]
fn substitutes_by_what_the_file_says() {
    setup();
    if !has("Courier New") || !has("Times New Roman") || !has("Arial") {
        return;
    }
    let r = br"{\rtf1\ansi\deff0{\fonttbl{\f0\fmodern\fprq1 Zzrtf Fixedface;}{\f1\fswiss\fprq2 Zzrtf Swissface;}{\f2\froman\fprq2 Zzrtf Romanface;}{\f3\fmodern\fprq2 Zzrtf Modernprop;}}\pard\f0 Maria\par}";
    let d = crate::rtf::read(r).unwrap();
    assert_eq!(d.init.font.name, "Zzrtf Fixedface", "the name stays");
    let sub = crate::fonts::resolve_family;
    assert_eq!(sub("Zzrtf Fixedface"), "Courier New");
    assert_eq!(sub("Zzrtf Swissface"), "Arial");
    assert_eq!(sub("Zzrtf Romanface"), "Times New Roman");
    assert_eq!(sub("Zzrtf Modernprop"), "Times New Roman");
    crate::fonts::note_font_table(
        "<w:fonts><w:font w:name=\"Zzdocx Fixedface\"><w:panose1 w:val=\"02070309020205020404\"/><w:charset w:val=\"00\"/><w:family w:val=\"modern\"/><w:pitch w:val=\"fixed\"/></w:font><w:font w:name=\"Zzdocx Swissface\"><w:family w:val=\"swiss\"/><w:pitch w:val=\"variable\"/></w:font><w:font w:name=\"Zzdocx Romanface\"><w:family w:val=\"roman\"/><w:pitch w:val=\"variable\"/></w:font></w:fonts>",
    );
    assert_eq!(sub("Zzdocx Fixedface"), "Courier New");
    assert_eq!(sub("Zzdocx Swissface"), "Arial");
    assert_eq!(sub("Zzdocx Romanface"), "Times New Roman");
}

/// A document with installed fonts is read as it was: its sizes are not
/// taken from a pitch (Courier New at 11.25 points, a narrower typewriter
/// font at 12).
#[test]
fn installed_fonts_keep_their_sizes() {
    setup();
    for (name, size) in [("Courier New", 1126), ("Courier New", 1200), ("Consolas", 1200), ("Lucida Console", 1000), ("Times New Roman", 1100), ("Arial", 900)] {
        if !has(name) {
            continue;
        }
        let mut d = Document::from_text("Maria\n");
        d.init.font = font(name, size);
        d.els.insert(2, El::Code(Code::Font(font(name, size + 200))));
        let again = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
        assert_eq!(again.init.font, font(name, size), "{name}");
        assert_eq!(font_codes(&again), font_codes(&d), "{name}");
    }
}

/// The Base Font list (Ctrl-F8, 4) has the font of the document under its
/// own name, marked as the current one, though it is not installed; Reveal
/// Codes shows the name too.
#[test]
fn the_base_font_list_names_the_font_of_the_document() {
    if has("Prestige 12cpi") {
        return;
    }
    let mut wp = wp51();
    wp.ed().doc = crate::wp5::read(STAR).unwrap();
    wp.ed().relayout();
    // into the text in Prestige
    let at = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Font(f)) if f.name == "Prestige 12cpi")).unwrap();
    wp.ed().cursor = at + 3;
    keys(&mut wp, "{Ctrl-F8}\"4\"");
    let s = screen(&wp);
    assert!(s.starts_with("Base Font"), "{s}");
    assert!(s.lines().any(|l| l == "* Prestige 12cpi"), "{s}");
    wp.input(crate::keys::Input::Func(crate::keys::Func::Cancel));
    assert!(wp.screens.is_empty(), "{}", screen(&wp));
    keys(&mut wp, "{Alt-F3}");
    let s = screen(&wp);
    assert!(s.contains("[Font:Prestige 12cpi"), "{s}");
}

/// (Scratch, for the coordinator.)  Which documents of the layout oracle
/// differ from the reference, by what they contain: seeds 0..F1_WHO_TO
/// (2000).  Run with BSW51_NO_AUTO_LEADING=1 it shows what differs for
/// other reasons than the leading.
#[test]
#[ignore]
fn f1_oracle_who() {
    setup();
    if crate::hyph::prompt_mode() > 1 {
        crate::hyph::PROMPT.store(1, std::sync::atomic::Ordering::Relaxed);
    }
    let reference: Vec<&str> = include_str!("x6r210_oracle.txt").lines().collect();
    let to: usize = std::env::var("F1_WHO_TO").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let mut by: std::collections::BTreeMap<String, usize> = Default::default();
    let mut same = 0;
    for seed in 0..to.min(reference.len()) {
        let (d, _, _) = crate::x6r210_tests::oracle::compare(seed as u64, reference[seed]);
        if !d.iter().any(|x| *x) {
            same += 1;
            continue;
        }
        let doc = crate::x6r210_tests::oracle::doc(seed as u64);
        let mut what = vec![];
        let dbg = format!("{:?}", doc.els);
        for (name, pat) in [("table", "TblDef"), ("small caps", "SmallCaps"), ("columns", "ColDef"), ("note", "Note {"), ("header/footer", "HeadFoot")] {
            if dbg.contains(pat) {
                what.push(name);
            }
        }
        *by.entry(format!("{} [{}{}{}{}]", what.join("+"), d[0] as u8, d[1] as u8, d[2] as u8, d[3] as u8)).or_default() += 1;
    }
    eprintln!("same {same}");
    for (k, n) in by {
        eprintln!("{n:6} {k}");
    }
}
