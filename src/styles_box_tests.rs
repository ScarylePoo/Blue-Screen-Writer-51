//! The boxes of the styles of 6.x, driven by keys: the list's source
//! (document, personal or shared library), Copy with its replace question,
//! Options and the system styles, Based On, Enter "link to", Create from
//! the current paragraph, the style codes in Reveal Codes, the outline
//! styles, and the 5.1 Style List as it was.

use crate::doc::*;
use crate::keys::{Func, Input};
use crate::styles_sys::{read_library, write_library, Src};
use crate::ui::Wp;
use std::path::{Path, PathBuf};

/// A directory of its own for the library files of one test.
fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51_stylebox_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn open(boxes: bool, d: &Path) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.style_dir = None;
    wp.settings.style_library = Some(d.join("PERSONAL.STY"));
    wp.settings.style_library_shared = Some(d.join("SHARED.STY"));
    wp
}

fn st(name: &str, kind: StyleKind, a: Attr) -> StyleDef {
    StyleDef { name: name.into(), kind, description: format!("{name} here"), on: vec![El::Code(Code::AttrOn(a))], off: vec![El::Code(Code::AttrOff(a))], ..Default::default() }
}

fn names(v: &[StyleDef]) -> Vec<String> {
    v.iter().map(|s| s.name.clone()).collect()
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|x| x.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

/// Keys: `\n` is Enter, `\t` Tab, `^` Exit (F7), `~` Up.
fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(match ch {
            '\n' => Input::Func(Func::Enter),
            '\t' => Input::Func(Func::Tab),
            '^' => Input::Func(Func::Exit),
            '~' => Input::Func(Func::Up),
            c => Input::Char(c),
        });
    }
}

fn style<'a>(wp: &'a Wp, name: &str) -> &'a StyleDef {
    wp.ed_ref().doc.styles.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no style {name}"))
}

#[test]
fn a_style_is_created_in_the_personal_library_and_selected_from_it() {
    let d = dir("personal");
    let mut wp = open(true, &d);
    wp.edit_func(Func::Style, 0);
    keys(&mut wp, "l");
    assert!(screen(&wp).contains("( ) Document  (■) Personal Library  ( ) Shared Library"), "{}", screen(&wp));
    // 2 Create: the name, then OK; Edit Style follows; Exit back to the list
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("═ Create Style ═") && screen(&wp).contains("[Paragraph"), "{}", screen(&wp));
    keys(&mut wp, "Mine\n");
    assert!(screen(&wp).contains("═ Edit Style ═") && screen(&wp).contains("Mine"), "{}", screen(&wp));
    keys(&mut wp, "2Kept in the library\n^");
    let lib = read_library(&wp.settings, Src::Personal).unwrap();
    assert_eq!(names(&lib), ["Mine"]);
    assert_eq!((lib[0].kind, lib[0].enter, lib[0].description.as_str()), (StyleKind::Paragraph, EnterAction::OffOn, "Kept in the library"));
    assert!(wp.ed_ref().doc.styles.is_empty(), "the document has not got it");
    assert!(screen(&wp).contains("Mine") && screen(&wp).contains("Kept in the library"));
    // 1 Select: into the document, and on
    keys(&mut wp, "1");
    assert!(!wp.has_screens());
    assert_eq!(names(&wp.ed_ref().doc.styles), ["Mine"]);
    assert!(wp.ed_ref().doc.els.contains(&El::Code(Code::StyleOn("Mine".into()))));
    // the shared library is empty, the document lists Mine with the mark of the personal library
    wp.edit_func(Func::Style, 0);
    assert!(screen(&wp).contains("Mine         •Paragraph"), "{}", screen(&wp));
    keys(&mut wp, "h");
    assert!(screen(&wp).contains("(■) Shared Library") && !screen(&wp).contains("Mine"), "{}", screen(&wp));
    // a library without a file name: the list stays where it is
    wp.settings.style_library = None;
    keys(&mut wp, "l");
    assert!(screen(&wp).contains("(■) Shared Library"));
    assert!(wp.message.as_deref().unwrap_or("").contains("personal library"), "{:?}", wp.message);
    crate::dlg::set(false);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn copy_to_the_shared_library_asks_before_it_replaces() {
    let d = dir("copy");
    let mut wp = open(true, &d);
    let mut old = st("Alpha", StyleKind::Paragraph, Attr::Italic);
    old.description = "the old one".into();
    write_library(&wp.settings, Src::Shared, &[old]).unwrap();
    wp.ed().doc.styles = vec![st("Alpha", StyleKind::Paragraph, Attr::Bold), st("Beta", StyleKind::Character, Attr::Underline)];
    wp.edit_func(Func::Style, 0);
    // Beta: no question
    wp.input(Input::Func(Func::Down));
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("═ Copy the Style to ═") && screen(&wp).contains("3. Shared Library"), "{}", screen(&wp));
    keys(&mut wp, "3");
    assert_eq!(names(&read_library(&wp.settings, Src::Shared).unwrap()), ["Alpha", "Beta"]);
    assert!(screen(&wp).contains("═ Style List ═"));
    // Alpha: the shared library has one; No keeps it, Yes replaces it
    keys(&mut wp, "~5");
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("Replace the style Alpha there?"), "{}", screen(&wp));
    keys(&mut wp, "n");
    assert_eq!(read_library(&wp.settings, Src::Shared).unwrap()[0].description, "the old one");
    keys(&mut wp, "53y");
    assert_eq!(read_library(&wp.settings, Src::Shared).unwrap()[0].description, "Alpha here");
    // in the shared library under another name, then to the document and the personal library
    keys(&mut wp, "h");
    keys(&mut wp, "53");
    assert!(screen(&wp).contains("Copy to style name"), "{}", screen(&wp));
    keys(&mut wp, "Gamma\n");
    assert_eq!(names(&read_library(&wp.settings, Src::Shared).unwrap()), ["Alpha", "Beta", "Gamma"]);
    keys(&mut wp, "51");
    assert_eq!(names(&wp.ed_ref().doc.styles), ["Alpha", "Beta", "Gamma"]);
    keys(&mut wp, "52");
    assert_eq!(names(&read_library(&wp.settings, Src::Personal).unwrap()), ["Gamma"]);
    // marked styles go together
    keys(&mut wp, "t");
    keys(&mut wp, "99");
    assert!(screen(&wp).contains("*Alpha") && screen(&wp).contains("*Beta"), "{}", screen(&wp));
    keys(&mut wp, "52");
    assert_eq!(names(&read_library(&wp.settings, Src::Personal).unwrap()), ["Alpha", "Beta", "Gamma"]);
    assert!(!screen(&wp).contains("*Alpha"));
    crate::dlg::set(false);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn options_list_the_system_styles_select_copies_one_in_and_delete_resets_it() {
    let d = dir("system");
    let mut wp = open(true, &d);
    wp.ed().doc.styles = vec![st("Alpha", StyleKind::Paragraph, Attr::Bold)];
    wp.edit_func(Func::Style, 0);
    assert!(!screen(&wp).contains("Heading 1"));
    keys(&mut wp, "6");
    assert!(screen(&wp).contains("═ Style Options ═") && screen(&wp).contains("2. [X] List") && screen(&wp).contains("3. [ ] List"), "{}", screen(&wp));
    keys(&mut wp, "3\n");
    let s = screen(&wp);
    assert!(s.contains("Alpha") && s.contains("Heading 1    •Paragraph") && s.contains("Caption      •Open") && s.contains("HeaderA"), "{s}");
    // 2 off: only what is not the user's
    keys(&mut wp, "62\n");
    assert!(!screen(&wp).contains("Alpha") && screen(&wp).contains("Heading 1"));
    keys(&mut wp, "62\n");
    // Select Heading 2: copied into the document and on
    keys(&mut wp, "nHeading 2\n1");
    assert!(!wp.has_screens());
    assert_eq!(names(&wp.ed_ref().doc.styles), ["Alpha", "Heading 2"]);
    assert_eq!(wp.ed_ref().doc.els[0], El::Code(Code::StyleOn("Heading 2".into())));
    // changed in the document it loses the mark; Delete asks and resets it
    wp.edit_func(Func::Style, 0);
    assert!(screen(&wp).contains("Heading 2    •Paragraph"), "{}", screen(&wp));
    keys(&mut wp, "nHeading 2\n32 mine\n^");
    assert!(screen(&wp).contains("Heading 2     Paragraph"), "{}", screen(&wp));
    keys(&mut wp, "nHeading 2\n4");
    assert!(screen(&wp).contains("Reset Heading 2 to the system style?"), "{}", screen(&wp));
    keys(&mut wp, "y");
    assert_eq!(names(&wp.ed_ref().doc.styles), ["Alpha"]);
    assert!(wp.ed_ref().doc.els.contains(&El::Code(Code::StyleOn("Heading 2".into()))), "the codes stay");
    // InitialCodes: the document's initial codes
    keys(&mut wp, "63\nnInit\n3");
    assert!(screen(&wp).contains("Initial Codes:  Press "), "{}", screen(&wp));
    crate::dlg::set(false);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn based_on_is_set_in_the_edit_box_and_a_loop_is_refused() {
    let d = dir("based");
    for boxes in [true, false] {
        let mut wp = open(boxes, &d);
        wp.ed().doc.styles = vec![st("a", StyleKind::Paragraph, Attr::Bold), st("b", StyleKind::Paragraph, Attr::Italic)];
        wp.edit_func(Func::Style, 0);
        // Edit "a" (3 in 6.x, 4 in 5.1), B Based On b
        keys(&mut wp, if boxes { "3" } else { "4" });
        keys(&mut wp, "bb\n");
        assert_eq!(style(&wp, "a").based, "b");
        assert!(screen(&wp).contains(if boxes { "B. Based On: b" } else { "B - Based On" }), "{}", screen(&wp));
        // the codes of "a" now begin with those of "b"
        assert_eq!(crate::styles::on_els(&wp.ed_ref().doc, style(&wp, "a"))[0], El::Code(Code::AttrOn(Attr::Italic)));
        // "b" on "a": a loop
        keys(&mut wp, "^");
        wp.input(Input::Func(Func::Down));
        keys(&mut wp, if boxes { "3" } else { "4" });
        keys(&mut wp, "ba\n");
        assert_eq!(style(&wp, "b").based, "");
        assert!(wp.message.as_deref().unwrap_or("").contains("based on itself"), "{:?}", wp.message);
        // a system style as the base is taken into the list
        keys(&mut wp, "bHeading 3\n");
        assert_eq!(style(&wp, "b").based, "Heading 3");
        assert!(wp.ed_ref().doc.styles.iter().any(|s| s.name == "Heading 3"));
        // empty: none
        keys(&mut wp, "b");
        wp.input(Input::Func(Func::DelEol));
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::DelEol));
        keys(&mut wp, "\n");
        assert_eq!(style(&wp, "b").based, "");
    }
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn enter_key_action_links_to_another_style() {
    let d = dir("link");
    let mut wp = open(true, &d);
    wp.ed().doc.styles = vec![st("Head", StyleKind::Paragraph, Attr::Bold), st("Text", StyleKind::Paragraph, Attr::Italic)];
    wp.edit_func(Func::Style, 0);
    keys(&mut wp, "36");
    let s = screen(&wp);
    for w in ["═ Enter Key Action ═", "1. Insert a Hard Return", "2. Style Off", "3. Off, Then On Again", "4. Off, Then Link to..."] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    keys(&mut wp, "4");
    keys(&mut wp, "Nothing\n");
    assert!(style(&wp, "Head").link.is_empty() && wp.message.as_deref().unwrap_or("").contains("not found"));
    keys(&mut wp, "64Text\n");
    assert_eq!((style(&wp, "Head").enter, style(&wp, "Head").link.as_str()), (EnterAction::Off, "Text"));
    assert!(screen(&wp).contains("6. Enter Key Action...  Link: Text"), "{}", screen(&wp));
    // another choice takes the link away
    keys(&mut wp, "63");
    assert_eq!((style(&wp, "Head").enter, style(&wp, "Head").link.as_str()), (EnterAction::OffOn, ""));
    keys(&mut wp, "64Text\n^^");
    // Enter in a heading: the next paragraph is in Text
    wp.edit_func(Func::Style, 0);
    keys(&mut wp, "1Title\nx");
    let els = &wp.ed_ref().doc.els;
    assert!(els.contains(&El::Code(Code::StyleOn("Head".into()))) && els.contains(&El::Code(Code::StyleOn("Text".into()))), "{els:?}");
    // 5.1 (extras): a fourth choice on the menu line, gone with the extras
    crate::dlg::set(false);
    wp.edit_func(Func::Style, 0);
    keys(&mut wp, "45");
    assert!(screen(&wp).contains("4 Link"), "{}", screen(&wp));
    wp.input(Input::Func(Func::Esc));
    crate::dlg::set_extras(false);
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("3 Off/On") && !screen(&wp).contains("4 Link"), "{}", screen(&wp));
    crate::dlg::set_extras(true);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn create_from_the_current_paragraph_takes_its_format() {
    let d = dir("frompara");
    let mut wp = open(true, &d);
    let c = |c: Code| El::Code(c);
    wp.ed().doc.els = vec![c(Code::Just(Justify::Center)), c(Code::LineSpacing(200)), c(Code::Fmt(crate::fmt::Fmt::FirstIndent(600))), c(Code::AttrOn(Attr::Bold)), El::Ch('a'), El::Ch('b'), c(Code::AttrOff(Attr::Bold))];
    wp.ed().cursor = 5;
    wp.ed().relayout();
    wp.edit_func(Func::Style, 0);
    keys(&mut wp, "2Par\t");
    assert!(screen(&wp).contains("3. [ ] From the Current Paragraph"), "{}", screen(&wp));
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("3. [X] From the Current Paragraph"));
    // (F7 is OK: Enter would act on the item Tab gave the focus to)
    keys(&mut wp, "^");
    let s = style(&wp, "Par").clone();
    for want in [Code::Just(Justify::Center), Code::LineSpacing(200), Code::Fmt(crate::fmt::Fmt::FirstIndent(600)), Code::AttrOn(Attr::Bold)] {
        assert!(s.on.contains(&El::Code(want.clone())), "no {want:?} in {:?}", s.on);
    }
    assert_eq!(s.off, vec![c(Code::AttrOff(Attr::Bold))]);
    assert_eq!((s.kind, s.enter), (StyleKind::Paragraph, EnterAction::OffOn));
    // a character style: the font and the attributes only
    keys(&mut wp, "^2Chr\t22\t3^");
    let s = style(&wp, "Chr").clone();
    assert_eq!((s.kind, s.enter), (StyleKind::Character, EnterAction::HRt));
    assert_eq!(s.on, vec![c(Code::AttrOn(Attr::Bold))]);
    // without the check box: empty
    keys(&mut wp, "^2Empty\n");
    assert!(style(&wp, "Empty").on.is_empty());
    crate::dlg::set(false);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn reveal_codes_names_paragraph_and_character_styles() {
    let d = dir("reveal");
    let mut wp = open(false, &d);
    wp.ed().doc.styles = vec![st("P", StyleKind::Paragraph, Attr::Bold), st("C", StyleKind::Character, Attr::Italic), st("Q", StyleKind::Paired, Attr::Underline)];
    let on = |n: &str| El::Code(Code::StyleOn(n.into()));
    let off = |n: &str| El::Code(Code::StyleOff(n.into()));
    wp.ed().doc.els = vec![on("P"), El::Ch('x'), off("P"), El::Code(Code::HRt), on("C"), El::Ch('y'), off("C"), on("Q"), El::Ch('z'), off("Q")];
    wp.ed().relayout();
    wp.input(Input::Func(Func::RevealCodes));
    let s = screen(&wp);
    for w in ["[Para Style:P]x[Para Style End:P][HRt]", "[Char Style On:C]y[Char Style Off:C][Style On:Q]z[Style Off:Q]"] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    let doc = &wp.ed_ref().doc;
    assert_eq!(crate::reveal::doc_code_text(doc, &Code::StyleOn("unknown".into())), "[Style On:unknown]");
    crate::dlg::set(false);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn the_outline_style_list_selects_creates_and_finds_again() {
    let d = dir("outline");
    let mut wp = open(true, &d);
    // Ctrl-F5 Outline, 3 Outline Style
    wp.edit_func(Func::Other(crate::keys::K62_OUTLINE), 0);
    assert!(screen(&wp).contains("3. Outline Style..."), "{}", screen(&wp));
    keys(&mut wp, "3");
    let s = screen(&wp);
    for w in ["═ Outline Style List ═", "Bullets      •Outline", "Headings", "Legal", "Numbers", "Outline", "Paragraph", "1.→Select", "2. Create...", "In use at the cursor: Paragraph"] {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
    assert!(s.contains("Legal 2      •Outline"), "{s}");
    // Legal: the third row
    keys(&mut wp, "~~~~~~");
    wp.input(Input::Func(Func::Down));
    wp.input(Input::Func(Func::Down));
    keys(&mut wp, "1");
    assert!(!wp.has_screens());
    assert!(matches!(&wp.ed_ref().doc.els[0], El::Code(Code::ParNumDef(d)) if d.preset_index() == Some(2)), "{:?}", wp.ed_ref().doc.els);
    // create "Mine": 5 the bullets of the Definition screen
    let end = wp.ed_ref().doc.els.len();
    wp.ed().cursor = end;
    wp.edit_func(Func::Other(crate::keys::K62_OUTLINE), 0);
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("In use at the cursor: Legal"), "{}", screen(&wp));
    keys(&mut wp, "2Mine\n");
    assert!(screen(&wp).contains("Outline Style: Mine"), "{}", screen(&wp));
    keys(&mut wp, "5^");
    let m = style(&wp, "Mine");
    assert_eq!(m.kind, StyleKind::Outline);
    assert!(matches!(&m.on[..], [El::Code(Code::ParNumDef(d))] if d.outline_style == "Mine" && d.levels == crate::styles::preset(3).levels), "{:?}", m.on);
    // found again in the list, and selected
    let s = screen(&wp);
    assert!(s.contains("═ Outline Style List ═") && s.contains("Mine          Outline"), "{s}");
    keys(&mut wp, "~~~~~~~~");
    // (behind Bullets, Headings, Legal and Legal 2)
    for _ in 0..4 {
        wp.input(Input::Func(Func::Down));
    }
    keys(&mut wp, "1");
    assert!(matches!(wp.ed_ref().doc.els.last(), Some(El::Code(Code::ParNumDef(d))) if d.outline_style == "Mine"), "{:?}", wp.ed_ref().doc.els);
    // the 5.1 interface: 6 on the Outline line with the extras, not without
    crate::dlg::set(false);
    wp.edit_func(Func::DateOutline, 0);
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("6 Outline Style"), "{}", screen(&wp));
    keys(&mut wp, "6");
    assert!(screen(&wp).contains("Outline Styles") && screen(&wp).contains("In use: Mine"), "{}", screen(&wp));
    keys(&mut wp, "^");
    crate::dlg::set_extras(false);
    wp.edit_func(Func::DateOutline, 0);
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("5 Delete Family") && !screen(&wp).contains("Outline Style"), "{}", screen(&wp));
    crate::dlg::set_extras(true);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn the_5_1_style_list_is_as_it_was_without_the_extras() {
    let d = dir("five");
    let mut wp = open(false, &d);
    crate::dlg::set_extras(false);
    for (n, desc) in [("Alpha", "the first"), ("Beta", "the second")] {
        wp.ed().doc.styles.push(StyleDef { name: n.into(), description: desc.into(), ..Default::default() });
    }
    wp.edit_func(Func::Style, 0);
    let s = screen(&wp);
    let lines: Vec<&str> = s.lines().collect();
    assert_eq!(lines[0], "Styles");
    assert_eq!(lines[1], "");
    assert_eq!(lines[2], "  Name         Type     Description");
    assert_eq!(lines[3], "  Alpha        Paired   the first");
    assert_eq!(lines[4], "  Beta         Paired   the second");
    assert_eq!(*lines.last().unwrap(), "1 On; 2 Off; 3 Create; 4 Edit; 5 Delete; 6 Save; 7 Retrieve; 8 Update: 1");
    // L and P are nothing here; Edit has no Based On
    keys(&mut wp, "lp");
    assert_eq!(screen(&wp), s);
    keys(&mut wp, "4");
    assert!(!screen(&wp).contains("Based On") && screen(&wp).contains("5 - Enter"), "{}", screen(&wp));
    // (B is no choice here: as in 5.1 such a key goes back to the list)
    keys(&mut wp, "b");
    assert!(screen(&wp).starts_with("Styles\n"), "{}", screen(&wp));
    // with the extras: L the source, P Copy (to the personal library), B Based On
    crate::dlg::set_extras(true);
    let s = screen(&wp);
    assert!(s.lines().next().unwrap().contains("L List from: Document") && s.lines().next().unwrap().contains("P Copy"), "{s}");
    keys(&mut wp, "p");
    assert!(screen(&wp).contains("Copy to: 1 Document; 2 Personal Library; 3 Shared Library"), "{}", screen(&wp));
    keys(&mut wp, "2");
    assert_eq!(names(&read_library(&wp.settings, Src::Personal).unwrap()), ["Alpha"]);
    keys(&mut wp, "l");
    assert!(screen(&wp).contains("L List from: Personal Library") && !screen(&wp).contains("Beta"), "{}", screen(&wp));
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("B - Based On"));
    std::fs::remove_dir_all(&d).ok();
}
