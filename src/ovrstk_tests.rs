//! Overstrike: characters with attributes of their own in the prompt, in
//! Reveal Codes, on the page, in the files and in Search.

use crate::doc::{Attr, AttrSet, Code, Document, El};
use crate::fmt::Fmt;
use crate::keys::{Func as F, Input};
use crate::layout::{layout, MonoMetrics};
use crate::ovrstk::{self, Item};
use crate::ui::Wp;

/// An H with a dot below: the dot a bold subscript.
const H: &str = "[SUBSCPT][BOLD].[bold][subscpt]H";

fn ov(s: &str) -> El {
    El::Code(Code::Fmt(Fmt::Ovrstk(ovrstk::parse(s))))
}

fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    d.els = els;
    d
}

fn chs(s: &str) -> Vec<El> {
    s.chars().map(El::Ch).collect()
}

fn around(o: &str) -> Document {
    doc([chs("x"), vec![ov(o)], chs("y")].concat())
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn new(boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    if boxes {
        wp.settings.interface = "62".into();
    }
    wp
}

fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

fn ovs(d: &Document) -> Vec<String> {
    d.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::Ovrstk(s))) = e { Some(ovrstk::reveal(s)) } else { None }).collect()
}

// ------------------------------------------------------------- the model

#[test]
fn reveal_codes_shows_the_attribute_codes_inside() {
    assert_eq!(ovrstk::reveal(&ovrstk::parse(H)), H);
    let El::Code(c) = ov(H) else { unreachable!() };
    assert_eq!(crate::reveal::code_text(&c), "[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt]H]");
    assert_eq!(ovrstk::items(&ovrstk::parse("[UND]a[und]b")), [Item::On(Attr::Underline), Item::Ch('a'), Item::Off(Attr::Underline), Item::Ch('b')]);
    // text in brackets that is no attribute stands for itself
    assert_eq!(ovrstk::reveal(&ovrstk::parse("[x]")), "[x]");
    let cs = ovrstk::chars(&ovrstk::parse(H), AttrSet::default());
    assert_eq!(cs.len(), 2);
    assert!(cs[0].0 == '.' && cs[0].1.has(Attr::Subscript) && cs[0].1.has(Attr::Bold));
    assert_eq!(cs[1], ('H', AttrSet::default()));
    // an off code inside does not end an attribute of the text around
    let bold = AttrSet(Attr::Bold.bit());
    assert_eq!(ovrstk::last(&ovrstk::parse("[BOLD]a[bold]b"), bold), ('b', bold));
}

#[test]
fn the_stream_keeps_it_and_the_plain_form_of_older_files_loads() {
    let d = around(H);
    let s = crate::stream::write(&d);
    assert_eq!(crate::stream::read(&s).unwrap().els, d.els);
    // what older versions wrote: the characters alone
    let old = crate::stream::write(&around("e´"));
    assert!(old.contains("OS;e´"), "{old}");
    let r = crate::stream::read(&old).unwrap();
    assert_eq!(r.els[1], El::Code(Code::Fmt(Fmt::Ovrstk("e´".into()))));
    assert_eq!(ovs(&r), ["e´"]);
}

// -------------------------------------------------------------- the page

fn runs(d: &Document) -> Vec<crate::page::Run> {
    let l = layout(d, &MonoMetrics);
    crate::page::build_pages(d, &l, &MonoMetrics).remove(0).runs
}

fn run_of(rs: &[crate::page::Run], c: char) -> crate::page::Run {
    rs.iter().find(|r| r.text.contains(&c)).unwrap_or_else(|| panic!("no {c} in {rs:?}")).clone()
}

/// The fault reported: View Document and print showed one character only.
#[test]
fn the_page_has_every_character_at_the_same_place() {
    let rs = runs(&around("o/"));
    let (o, s, y) = (run_of(&rs, 'o'), run_of(&rs, '/'), run_of(&rs, 'y'));
    assert_eq!((o.x, o.y), (s.x, s.y), "{rs:?}");
    assert_eq!(y.x, o.x + o.adv[0], "the text goes on behind the widest character");
    assert!(run_of(&rs, 'x').x < o.x);
}

#[test]
fn each_character_is_printed_in_its_own_attributes() {
    let rs = runs(&around(H));
    let (dot, h) = (run_of(&rs, '.'), run_of(&rs, 'H'));
    assert_eq!(dot.x, h.x);
    assert!(dot.y > h.y, "a subscript stands lower");
    assert!(dot.attrs.has(Attr::Bold) && dot.attrs.has(Attr::Subscript) && dot.size_cpt < h.size_cpt);
    assert!(h.attrs.is_empty());
    // the room is that of the widest character in its own size
    let big = runs(&around("[EXT LARGE]W[ext large]i"));
    assert_eq!(run_of(&big, 'y').x, run_of(&big, 'W').x + run_of(&big, 'W').adv[0]);
    assert!(run_of(&big, 'W').adv[0] > run_of(&big, 'i').adv[0]);
    // underlined text around it: the line once, as wide as the widest
    let d = doc([vec![El::Code(Code::AttrOn(Attr::Underline))], chs("x"), vec![ov("a_")], chs("y"), vec![El::Code(Code::AttrOff(Attr::Underline))]].concat());
    let rs = runs(&d);
    let under: Vec<bool> = rs.iter().filter(|r| r.text == ['a'] || r.text == ['_']).map(|r| r.attrs.has(Attr::Underline)).collect();
    assert_eq!(under, [true, false], "{rs:?}");
    // the PDF writer takes these runs
    let l = layout(&around(H), &MonoMetrics);
    let pdf = crate::pdfw::write(&crate::page::build_pages(&around(H), &l, &MonoMetrics), "t");
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn the_text_screen_shows_the_last_character_as_5_1() {
    let d = around("[BOLD].[bold]H");
    let l = layout(&d, &MonoMetrics);
    let cell = l.lines[0].cells.iter().find(|c| c.el == 1).unwrap();
    assert_eq!(cell.ch, 'H');
    assert!(!cell.attrs.has(Attr::Bold));
    let d = around("H[BOLD].");
    let l = layout(&d, &MonoMetrics);
    let cell = l.lines[0].cells.iter().find(|c| c.el == 1).unwrap();
    assert!(cell.ch == '.' && cell.attrs.has(Attr::Bold));
    // the text behind it is not bold
    assert!(!l.lines[0].cells.iter().find(|c| c.el == 2).unwrap().attrs.has(Attr::Bold));
}

// ------------------------------------------------------------ the prompt

#[test]
fn the_prompt_of_5_1_takes_the_attribute_keys() {
    let mut wp = new(false);
    keys(&mut wp, "x");
    f(&mut wp, F::Format);
    keys(&mut wp, "45");
    assert!(screen(&wp).contains("1 Create; 2 Edit; 3 Convert to a single character: 0"), "{}", screen(&wp));
    keys(&mut wp, "1");
    assert!(screen(&wp).ends_with("[Ovrstk]"), "{}", screen(&wp));
    f(&mut wp, F::Font);
    assert!(screen(&wp).contains("1 Size; 2 Appearance; 3 Normal: 0"), "{}", screen(&wp));
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("1 Suprscpt; 2 Subscpt; 3 Fine; 4 Small; 5 Large; 6 Vry Large; 7 Ext Large: 0"), "{}", screen(&wp));
    keys(&mut wp, "2");
    f(&mut wp, F::Bold);
    keys(&mut wp, ".");
    f(&mut wp, F::Bold);
    f(&mut wp, F::Font);
    keys(&mut wp, "12");
    keys(&mut wp, "H");
    assert!(screen(&wp).ends_with(&format!("[Ovrstk] {H}")), "{}", screen(&wp));
    // Backspace takes a code as one
    f(&mut wp, F::Backspace);
    f(&mut wp, F::Backspace);
    assert!(screen(&wp).ends_with("[Ovrstk] [SUBSCPT][BOLD].[bold]"), "{}", screen(&wp));
    // Normal ends what is on; Appearance by its letter
    f(&mut wp, F::Font);
    keys(&mut wp, "3");
    f(&mut wp, F::Font);
    keys(&mut wp, "ai");
    keys(&mut wp, "H");
    f(&mut wp, F::Underline);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "x[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt][ITALC]H[UND]]");
    // Edit: the one before the cursor, as it is
    f(&mut wp, F::Format);
    keys(&mut wp, "452");
    assert!(screen(&wp).ends_with("[Ovrstk] [SUBSCPT][BOLD].[bold][subscpt][ITALC]H[UND]"), "{}", screen(&wp));
    for _ in 0..3 {
        f(&mut wp, F::Backspace);
    }
    keys(&mut wp, "H");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), format!("x[Ovrstk:{H}]"));
    // nothing typed: no code; no overstrike to edit: a message
    let mut wp = new(false);
    f(&mut wp, F::Format);
    keys(&mut wp, "451");
    f(&mut wp, F::Bold);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "");
    f(&mut wp, F::Format);
    keys(&mut wp, "452");
    assert!(wp.message.as_deref().unwrap_or("").contains("Not found"));
}

#[test]
fn the_extra_of_the_menu_goes_with_the_extras() {
    let mut wp = new(false);
    crate::dlg::set_extras(false);
    f(&mut wp, F::Format);
    keys(&mut wp, "45");
    assert!(screen(&wp).ends_with("1 Create; 2 Edit: 0"), "{}", screen(&wp));
    keys(&mut wp, "3");
    // (3 is no choice of 5.1: as in 5.1 such a key leaves the line, back
    // to Format: Other, and does nothing else)
    assert!(screen(&wp).starts_with("Format: Other") && codes(&wp).is_empty(), "3 is no choice of 5.1: {}", screen(&wp));
}

#[test]
fn the_box_of_6_2_takes_them_too() {
    let mut wp = new(true);
    keys(&mut wp, "x");
    f(&mut wp, F::Format);
    keys(&mut wp, "65");
    let s = screen(&wp);
    assert!(s.contains("Create Overstrike") && s.contains("Overstrike Characters:") && s.contains("Attributes... Ctrl+F8"), "{s}");
    f(&mut wp, F::Font);
    let s = screen(&wp);
    assert!(s.contains("Overstrike Attributes") && s.contains("1. Position") && s.contains("2. Size") && s.contains("3. Appearance"), "{s}");
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("2. Subscript"), "{}", screen(&wp));
    keys(&mut wp, "2");
    f(&mut wp, F::Bold);
    keys(&mut wp, ".");
    f(&mut wp, F::Bold);
    f(&mut wp, F::Font);
    keys(&mut wp, "12H");
    assert!(screen(&wp).contains(&format!("Overstrike Characters: {H}")), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(codes(&wp).ends_with(&format!("x[Ovrstk:{H}]")), "{}", codes(&wp));
    // 2 Size is Fine … Extra Large, 3 Appearance has nine
    f(&mut wp, F::Format);
    keys(&mut wp, "65a");
    f(&mut wp, F::Font);
    keys(&mut wp, "23");
    f(&mut wp, F::Font);
    keys(&mut wp, "34");
    keys(&mut wp, "q");
    f(&mut wp, F::Enter);
    assert!(codes(&wp).ends_with("[Ovrstk:a[LARGE][ITALC]q]"), "{}", codes(&wp));
    // the Ctrl-letter keys of 6.2, where they are on
    wp.settings.like62.insert("shortcuts".into());
    crate::compat::load(&wp.settings);
    f(&mut wp, F::Format);
    keys(&mut wp, "65");
    f(&mut wp, F::CtrlLetter('B'));
    keys(&mut wp, "a");
    f(&mut wp, F::CtrlLetter('B'));
    f(&mut wp, F::CtrlLetter('I'));
    keys(&mut wp, "b");
    f(&mut wp, F::CtrlLetter('U'));
    f(&mut wp, F::Enter);
    assert!(codes(&wp).ends_with("[Ovrstk:[BOLD]a[bold][ITALC]b[UND]]"), "{}", codes(&wp));
    // Edit Overstrike is 6
    wp.ed().cursor = 0;
    f(&mut wp, F::Format);
    keys(&mut wp, "66");
    let s = screen(&wp);
    assert!(s.contains("Edit Overstrike") && s.contains(H), "{s}");
    wp.settings.like62.remove("shortcuts");
    crate::compat::load(&wp.settings);
    crate::dlg::set(false);
}

/// The focus (forum): Tab goes from the characters to Attributes, OK
/// and Cancel; Left and Right stay the keys of the characters.
#[test]
fn tab_moves_the_focus_in_the_overstrike_box() {
    let mut wp = new(true);
    let bg = |wp: &Wp, s: &str| {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let t = screen(wp);
        let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
        g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
    };
    keys(&mut wp, "x");
    f(&mut wp, F::Format);
    keys(&mut wp, "65");
    keys(&mut wp, "ac");
    f(&mut wp, F::Left);
    keys(&mut wp, "b");
    // Tab: Attributes, Enter opens its box; 3 4: italic
    f(&mut wp, F::Tab);
    assert_eq!(bg(&wp, "Attributes... Ctrl+F8"), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("Overstrike Attributes"), "{}", screen(&wp));
    keys(&mut wp, "34");
    // Tab Tab: Cancel; Shift-Tab: OK, Space makes it
    f(&mut wp, F::Tab);
    f(&mut wp, F::Tab);
    assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg, "{}", screen(&wp));
    f(&mut wp, F::MarRel);
    keys(&mut wp, " ");
    assert!(codes(&wp).ends_with("x[Ovrstk:ab[ITALC]c]"), "{}", codes(&wp));
    // Cancel with the focus: nothing made
    f(&mut wp, F::Format);
    keys(&mut wp, "65q");
    f(&mut wp, F::Up);
    f(&mut wp, F::Enter);
    assert!(codes(&wp).ends_with("x[Ovrstk:ab[ITALC]c]"), "{}", codes(&wp));
    crate::dlg::set(false);
}

#[test]
fn a_double_click_on_the_code_edits_it() {
    let mut wp = new(false);
    wp.ed().doc.els = [chs("ab"), vec![ov("o/")], chs("c"), vec![ov(H)]].concat();
    wp.ed().relayout();
    wp.ed().cursor = 0;
    wp.edit_code_at(2);
    assert!(screen(&wp).ends_with("[Ovrstk] o/"), "{}", screen(&wp));
}

// ---------------------------------------------------- a single character

#[test]
fn a_letter_with_its_marks_is_one_character() {
    let single = |s: &str| ovrstk::single(&ovrstk::parse(s));
    assert_eq!(single(H), Some('Ḥ'));
    assert_eq!(single("H[SUBSCPT].[subscpt]"), Some('Ḥ'));
    assert_eq!(single("H[SUPRSCPT]."), Some('Ḣ'));
    assert_eq!(single("e´"), Some('é'));
    assert_eq!(single("`a"), Some('à'));
    assert_eq!(single("c,"), Some('ç'));
    assert_eq!(single("s[SUBSCPT],"), Some('ș'));
    assert_eq!(single("o/"), Some('ø'));
    assert_eq!(single("=/"), Some('≠'));
    assert_eq!(single("a^´"), Some('ấ'));
    // a dot on the base line is no mark; two letters are no character
    assert_eq!(single("H."), None);
    assert_eq!(single("ab"), None);
    assert_eq!(single("x"), None);
    // an attribute that shows (of the mark or of the letter) keeps it an overstrike
    assert_eq!(single("[SUBSCPT][UND].[und][subscpt]H"), None);
    assert_eq!(single("[SUBSCPT].[subscpt][BOLD]H"), None);
    // no character of its own: the letter and the combining mark
    assert_eq!(ovrstk::composed(&ovrstk::parse("q~")).as_deref(), Some("q\u{303}"));
    assert_eq!(single("q~"), None);
    assert_eq!(ovrstk::text_of(&ovrstk::parse("ab")), "b");
}

#[test]
fn convert_replaces_the_overstrike_by_its_character() {
    let mut wp = new(false);
    wp.ed().doc.els = [chs("x"), vec![ov(H)], chs("y"), vec![ov("ab")]].concat();
    wp.ed().relayout();
    wp.ed().cursor = 0;
    f(&mut wp, F::Format);
    keys(&mut wp, "453");
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "xḤy[Ovrstk:ab]");
    // one that is no character stays, with a message
    wp.ed().cursor = 3;
    assert!(ovrstk::menu_do(&mut wp, 2).is_none());
    assert_eq!(codes(&wp), "xḤy[Ovrstk:ab]");
    assert!(wp.message.as_deref().unwrap_or("").contains("no single character"));
    // 6.2: V in Character Format
    let mut wp = new(true);
    wp.ed().doc.els = vec![ov("e´")];
    wp.ed().relayout();
    f(&mut wp, F::Format);
    keys(&mut wp, "6");
    assert!(screen(&wp).contains("Convert Overstrike to a Character"), "{}", screen(&wp));
    keys(&mut wp, "v");
    assert!(codes(&wp).ends_with('é') && !codes(&wp).contains("Ovrstk"), "{}", codes(&wp));
    crate::dlg::set(false);
}

// -------------------------------------------------------------- the files

const TWO: &str = "a/[LARGE][ITALC]q";

#[test]
fn files_of_5_1_keep_the_overstrike_with_its_attributes() {
    let d = doc([chs("x"), vec![ov(H)], chs("y"), vec![ov(TWO)], chs("z")].concat());
    let (bytes, lost) = crate::wp5w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    // D8/2: the characters from +6, attribute codes as in text (C3 n C3 on, C4 n C4 off)
    let code = [0xD8, 2, 0x14, 0, 0, 1, 0xC3, 6, 0xC3, 0xC3, 12, 0xC3, b'.', 0xC4, 12, 0xC4, 0xC4, 6, 0xC4, b'H', 0x14, 0, 2, 0xD8];
    assert!(bytes.windows(code.len()).any(|w| w == code));
    let b = crate::wp5::read(&bytes).unwrap();
    assert_eq!(ovs(&b), [H, TWO]);
    assert_eq!(b.plain_text(0, usize::MAX), "xyz");
}

/// A file the real WordPerfect 6.2 saved in 5.1 format: x, an overstrike
/// of a bold subscript dot and h, y, one of a, / and a large italic q, z.
#[test]
fn an_overstrike_of_a_real_5_1_file_is_read() {
    let d = crate::wp5::read(include_bytes!("../tests/fixtures/ovrstk/ova5.wp5")).unwrap();
    assert_eq!(ovs(&d), ["[SUBSCPT][BOLD].[bold][subscpt]h", TWO]);
    assert_eq!(d.plain_text(0, usize::MAX), "xyz");
}

#[test]
fn files_of_6_x_keep_them_too() {
    let d = doc([chs("x"), vec![ov(H)], chs("y"), vec![ov(TWO)], chs("z")].concat());
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    // D4/29: character words; set 0xFC is an attribute code
    let words = [0x6C, 0xFC, 0x72, 0xFC, b'.', 0, 0x82, 0xFC, 0x7C, 0xFC, b'H', 0, 0, 0];
    assert!(bytes.windows(words.len()).any(|w| w == words));
    let b = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(ovs(&b), [H, TWO]);
    // … and the file the real 6.2 wrote
    let d = crate::fmt_wp6::read(include_bytes!("../tests/fixtures/ovrstk/ova.wpd")).unwrap();
    assert_eq!(ovs(&d), ["[SUBSCPT][BOLD].[bold][subscpt]h", TWO]);
}

#[test]
fn word_gets_the_character_or_the_eq_field() {
    // a letter with its mark: the character Unicode has, as text
    let (xml, back) = crate::docx::tests::as_foreign(&around(H));
    assert!(xml.contains(">Ḥy<") && !xml.contains("EQ "), "{xml}");
    assert_eq!(back.plain_text(0, usize::MAX), "xḤy");
    // any other: EQ \o, each character in its attributes
    let d = around("[BOLD]a[bold]b");
    let (xml, back) = crate::docx::tests::as_foreign(&d);
    assert!(xml.contains("<w:b/><w:bCs/></w:rPr><w:instrText xml:space=\"preserve\">a</w:instrText>"), "{xml}");
    assert!(xml.contains(" EQ \\o\\al("), "{xml}");
    assert_eq!(ovs(&back), ["[BOLD]a[bold]b"]);
    assert_eq!(back.plain_text(0, usize::MAX), "xy");
    // our own file comes back as it was
    let d = around(H);
    let r = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!(ovs(&r), [H]);
}

#[test]
fn an_eq_field_of_word_is_an_overstrike() {
    let plain = |s: &str| ovrstk::from_eq_field(&[(s.to_string(), AttrSet::default())], AttrSet::default()).map(|o| ovrstk::reveal(&o));
    assert_eq!(plain(" EQ \\o(a,/) ").as_deref(), Some("a/"));
    assert_eq!(plain("eq \\O \\ac(=;/)").as_deref(), Some("=/"));
    assert_eq!(plain("EQ \\o\\al(\\,,\\(,\\\\)").as_deref(), Some(",(\\"));
    // other equations, and an overstrike of more than characters, are none
    assert_eq!(plain("EQ \\f(1,2)"), None);
    assert_eq!(plain("EQ \\o(\\s\\up8(a),b)"), None);
    assert_eq!(plain("EQ \\o(a,b"), None);
    assert_eq!(plain("SEQ \\o(a,b)"), None);
    // the pieces of the field in their attributes
    let sub = AttrSet(Attr::Subscript.bit());
    let pieces = [(" EQ \\o(".to_string(), AttrSet::default()), (".".to_string(), sub), (",H)".to_string(), AttrSet::default())];
    assert_eq!(ovrstk::from_eq_field(&pieces, AttrSet::default()).map(|o| ovrstk::reveal(&o)).as_deref(), Some("[SUBSCPT].[subscpt]H"));
    // … and what we write reads back
    let o = ovrstk::parse("[UND]a,[und][SUPRSCPT])[suprscpt]");
    assert_eq!(ovrstk::from_eq_field(&ovrstk::eq_field(&o, AttrSet::default()), AttrSet::default()), Some(o));
}

#[test]
fn formats_without_overstrike_get_text() {
    let d = doc([chs("x"), vec![ov(H)], chs("y"), vec![ov("ab")], vec![El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: vec![ov("e´")] })]].concat());
    let flat = ovrstk::flat_doc(&d).unwrap();
    assert_eq!(flat.plain_text(0, usize::MAX), "xḤyb");
    assert!(matches!(&flat.els[4], El::Code(Code::Note { els, .. }) if els == &chs("é")));
    assert!(ovrstk::flat_doc(&doc(chs("abc"))).is_none());
    let dir = std::env::temp_dir().join("bsw51_ovrstk_test");
    std::fs::create_dir_all(&dir).unwrap();
    for ext in ["rtf", "odt", "html"] {
        let p = dir.join(format!("o.{ext}"));
        crate::fileio::save(&p, &d).unwrap();
        let back = crate::fileio::load(&p).unwrap();
        assert!(back.plain_text(0, usize::MAX).starts_with("xḤyb"), "{ext}: {}", back.plain_text(0, usize::MAX));
    }
}

// ----------------------------------------------------------------- search

#[test]
fn search_finds_any_overstrike_or_a_specific_one() {
    use crate::search62 as s62;
    for boxes in [false, true] {
        let mut wp = new(boxes);
        s62::set_opts(s62::Opts::default());
        wp.ed().doc.els = [chs("a"), vec![ov("o/")], chs("b"), vec![ov(H)], chs("c"), vec![ov("[SUBSCPT][BOLD].[bold][subscpt]h")]].concat();
        wp.ed().relayout();
        let els = wp.ed_ref().doc.els.clone();
        // the code as 5.1 searches for it
        let any = s62::parse("[Ovrstk]");
        assert_eq!(s62::find(&els, &any, 0, true), Some(1), "boxes {boxes}");
        assert_eq!(s62::find(&els, &any, 2, true), Some(3));
        // with its content: that one only (capital and small letter apart, on and off code apart)
        let one = s62::parse(&format!("[Ovrstk:{H}]"));
        assert_eq!(one.len(), 1, "{one:?}");
        assert_eq!(s62::find(&els, &one, 0, true), Some(3));
        assert_eq!(s62::find(&els, &one, 4, true), None);
        assert_eq!(s62::find(&els, &s62::parse("[Ovrstk:o/]b"), 0, true), Some(1));
        assert_eq!(s62::token("Ovrstk", H).as_deref(), Some("[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt]H]"));
        // replaced by another
        let rep = s62::parse("[Ovrstk:[SUPRSCPT].[suprscpt]H]");
        assert!(s62::rep_ok(&rep));
        s62::replace_at(wp.ed(), 3, 1, &rep);
        assert_eq!(codes(&wp), "a[Ovrstk:o/]b[Ovrstk:[SUPRSCPT].[suprscpt]H]c[Ovrstk:[SUBSCPT][BOLD].[bold][subscpt]h]");
    }
    crate::dlg::set(false);
}

#[test]
fn the_specific_codes_list_asks_for_the_content() {
    let mut wp = new(false);
    wp.ed().doc.els = [chs("a"), vec![ov("o/")], chs("b"), vec![ov("[BOLD].[bold]H")], chs("c")].concat();
    wp.ed().relayout();
    wp.ed().cursor = 0;
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "o");
    assert!(screen(&wp).contains("Ovrstk"), "{}", screen(&wp));
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("codes as [SUBSCPT].[subscpt]H"), "{}", screen(&wp));
    f(&mut wp, F::Bold);
    keys(&mut wp, ".");
    f(&mut wp, F::Bold);
    keys(&mut wp, "H");
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("[Ovrstk:[BOLD].[bold]H]"), "{}", screen(&wp));
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 4, "behind the overstrike found");
}
