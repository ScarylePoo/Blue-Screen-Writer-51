//! Round 2.0.9: a footnote, header … is edited as part of its document.
//! What belongs to the whole document (its styles, box, line, border and
//! fill styles, summary, document dictionary, password, Format: Document
//! settings …) is the document's while the note is open: the Style list of
//! a note shows the document's styles, and what is changed there stays
//! when the note is left (`subedit::share`).  Measured on the real 5.1
//! and 6.2: a style turned on in a footnote is kept; Create and Edit in
//! the Style list of a footnote do nothing (both); Delete there takes the
//! style out of the document's list and leaves the codes in the text of
//! the document as they are (5.1); Ctrl-F5 Save As (and DOS Text, Save)
//! in a footnote writes the footnote's text (5.1).

use crate::doc::{Code, El, StyleDef, StyleKind};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn new_wp(boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if boxes { "62" } else { "51" }.into();
    wp
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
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

/// A document with the text "doc" and the paired style Zitat (italics).
fn with_style(boxes: bool) -> Wp {
    let mut wp = new_wp(boxes);
    keys(&mut wp, "doc");
    wp.ed().doc.styles = vec![StyleDef {
        name: "Zitat".into(),
        kind: StyleKind::Paired,
        description: "Quote".into(),
        on: vec![El::Code(Code::AttrOn(crate::doc::Attr::Italic))],
        off: vec![El::Code(Code::AttrOff(crate::doc::Attr::Italic))],
        ..Default::default()
    }];
    wp
}

/// Ctrl-F7, Footnote, Create, the text `t`.
fn footnote(wp: &mut Wp, t: &str) {
    f(wp, F::Footnote);
    keys(wp, "11");
    assert!(wp.in_sub_editor(), "{}", screen(wp));
    keys(wp, t);
}

/// The elements of the (first) footnote of the document on the screen.
fn note_els(wp: &Wp) -> Vec<El> {
    wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(els.clone()) } else { None }).unwrap_or_default()
}

#[test]
fn a_footnote_sees_and_keeps_the_document_s_styles() {
    for boxes in [false, true] {
        let mut wp = with_style(boxes);
        footnote(&mut wp, "n");
        // the Style list of the footnote: the document's styles
        f(&mut wp, F::Style);
        let s = screen(&wp);
        assert!(s.contains("Zitat"), "{boxes}: {s}");
        // turned on in the footnote: the code is in the note and stays
        // there when the note is left; the style is still the document's
        let k = crate::styles_ui::rows_for_tests(&wp).iter().position(|n| n == "Zitat").unwrap();
        for _ in 0..k {
            f(&mut wp, F::Down);
        }
        keys(&mut wp, "1");
        assert!(wp.in_sub_editor() && !screen(&wp).contains("Zitat"), "{boxes}: {}", screen(&wp));
        keys(&mut wp, "q");
        f(&mut wp, F::Exit);
        assert!(!wp.in_sub_editor());
        let els = note_els(&wp);
        assert!(els.contains(&El::Code(Code::StyleOn("Zitat".into()))), "{boxes}: {els:?}");
        assert_eq!(wp.ed_ref().doc.styles.len(), 1);
        assert_eq!(wp.ed_ref().doc.styles[0].name, "Zitat");
    }
    crate::dlg::set(false);
}

#[test]
fn create_and_edit_do_nothing_in_a_footnote_in_both_interfaces() {
    for boxes in [false, true] {
        let mut wp = with_style(boxes);
        // (in the document, 6.2: 2 opens the Create Style box)
        if boxes {
            f(&mut wp, F::Style);
            keys(&mut wp, "2");
            assert!(screen(&wp).contains("Create Style"), "{}", screen(&wp));
            wp.close_menus();
        }
        footnote(&mut wp, "n");
        f(&mut wp, F::Style);
        let before = screen(&wp);
        // (5.1: 3 Create, 4 Edit; 6.2: 2 Create, 3 Edit)
        let (create, edit) = if boxes { ("2", "3") } else { ("3", "4") };
        keys(&mut wp, create);
        assert_eq!(screen(&wp), before, "{boxes}: Create");
        keys(&mut wp, edit);
        assert_eq!(screen(&wp), before, "{boxes}: Edit");
        wp.close_menus();
        f(&mut wp, F::Exit);
        assert_eq!(wp.ed_ref().doc.styles.len(), 1);
    }
    crate::dlg::set(false);
}

/// Delete in the Style list of a footnote (5.1, measured): the style is
/// gone from the document's list; the codes in the text of the document
/// stay as they are, those in the note go as asked.
#[test]
fn delete_in_a_footnote_is_the_document_s_definition() {
    let mut wp = with_style(false);
    wp.ed().doc.els.insert(0, El::Code(Code::StyleOn("Zitat".into())));
    wp.ed().doc.els.push(El::Code(Code::StyleOff("Zitat".into())));
    wp.ed().relayout();
    let body: Vec<El> = wp.ed_ref().doc.els.clone();
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    footnote(&mut wp, "n");
    wp.ed().insert_code(Code::StyleOn("Zitat".into()));
    keys(&mut wp, "x");
    wp.ed().insert_code(Code::StyleOff("Zitat".into()));
    f(&mut wp, F::Style);
    let k = crate::styles_ui::rows_for_tests(&wp).iter().position(|n| n == "Zitat").unwrap();
    for _ in 0..k {
        f(&mut wp, F::Down);
    }
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("Leaving Codes"), "{}", screen(&wp));
    keys(&mut wp, "1");
    wp.close_menus();
    f(&mut wp, F::Exit);
    assert!(wp.ed_ref().doc.styles.is_empty());
    // the note: its codes replaced by those of the style
    let els = note_els(&wp);
    assert!(!els.iter().any(|e| matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_)))), "{els:?}");
    assert!(els.contains(&El::Code(Code::AttrOn(crate::doc::Attr::Italic))), "{els:?}");
    // the text of the document: as it was
    let now: Vec<El> = wp.ed_ref().doc.els.iter().filter(|e| !matches!(e, El::Code(Code::Note { .. }))).cloned().collect();
    assert_eq!(now, body);
}

/// What is set for the whole document from inside a note goes into the
/// document (it was lost with the note's text before): also when another
/// document is switched to while the note waits.
#[test]
fn document_settings_made_in_a_note_are_the_document_s() {
    for boxes in [false, true] {
        let mut wp = with_style(boxes);
        wp.ed().doc.summary.author = "Maria".into();
        footnote(&mut wp, "n");
        // the note knows the document's summary
        assert_eq!(wp.ed_ref().doc.summary.author, "Maria");
        wp.ed().doc.summary.subject = "Budget".into();
        wp.ed().doc.sup_words.push(crate::suppdict::Entry::Skip("Maria".into()));
        wp.ed().doc.password = Some("pw".into());
        wp.ed().doc.styles.push(StyleDef { name: "Neu".into(), ..Default::default() });
        // to document 2 and back: the waiting document has it meanwhile
        f(&mut wp, F::Switch);
        assert_eq!(wp.cur, 1);
        assert_eq!(wp.docs[0].doc.summary.subject, "Budget");
        assert_eq!(wp.docs[0].doc.styles.len(), 2);
        f(&mut wp, F::Switch);
        assert!(wp.in_sub_editor());
        assert_eq!(wp.ed_ref().doc.styles.len(), 2);
        f(&mut wp, F::Exit);
        let d = &wp.ed_ref().doc;
        assert_eq!((d.summary.subject.as_str(), d.sup_words.len(), d.password.as_deref(), d.styles.len()), ("Budget", 1, Some("pw"), 2), "{boxes}");
        assert!(wp.ed_ref().modified);
    }
    crate::dlg::set(false);
}

/// Ctrl-F5 Save As in a footnote writes the footnote's text (5.1,
/// measured); the document keeps its name and stays as it was.
#[test]
fn save_as_in_a_footnote_writes_the_note() {
    let mut wp = with_style(false);
    footnote(&mut wp, "note");
    let p = std::env::temp_dir().join(format!("bsw51_q1_note_{}.txt", std::process::id()));
    crate::docinfo::save_as(&mut wp, &p, "txt", Some(crate::export::TextEnc::ALL[0]));
    let got = std::fs::read_to_string(&p).unwrap_or_default();
    let _ = std::fs::remove_file(&p);
    assert!(got.contains("note") && !got.contains("doc"), "{got:?}");
    f(&mut wp, F::Exit);
    assert!(wp.ed_ref().path.is_none());
}

/// The styles A, B (codes "bbb") and C ("ccc"), the text "doc".
fn abc(boxes: bool) -> Wp {
    let mut wp = new_wp(boxes);
    keys(&mut wp, "doc");
    let st = |n: &str, t: &str| StyleDef { name: n.into(), kind: StyleKind::Open, on: t.chars().map(El::Ch).collect(), ..Default::default() };
    wp.ed().doc.styles = vec![st("A", ""), st("B", "bbb"), st("C", "ccc")];
    wp.ed().modified = false;
    wp
}

fn codes_of(wp: &Wp, name: &str) -> String {
    let d = &wp.ed_ref().doc;
    d.styles.iter().find(|s| s.name == name).map(|s| s.on.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()).unwrap_or_else(|| "(gone)".into())
}

/// Alt-F8, the bar on B, Edit, Codes: the codes screen of B.
fn edit_codes_of_b(wp: &mut Wp, boxes: bool) {
    f(wp, F::Style);
    f(wp, F::Down);
    keys(wp, if boxes { "34" } else { "44" });
    assert!(wp.in_sub_editor() && screen(wp).contains("Style: Press Exit"), "{boxes}: {}", screen(wp));
}

/// The codes of a style go back into that style on Exit, found by its
/// name: also when the list changed meanwhile (another style deleted, or
/// the style itself), nothing else is written over.
#[test]
fn style_codes_go_back_into_their_style_by_name() {
    for boxes in [false, true] {
        // the list changes while B's codes are open (A goes)
        let mut wp = abc(boxes);
        edit_codes_of_b(&mut wp, boxes);
        keys(&mut wp, "ZZ");
        wp.ed().doc.styles.remove(0);
        f(&mut wp, F::Exit);
        wp.close_menus();
        assert_eq!((codes_of(&wp, "A"), codes_of(&wp, "B"), codes_of(&wp, "C")), ("(gone)".into(), "bbbZZ".into(), "ccc".into()), "{boxes}");
        // B itself goes: nothing written anywhere
        let mut wp = abc(boxes);
        edit_codes_of_b(&mut wp, boxes);
        keys(&mut wp, "ZZ");
        wp.ed().doc.styles.retain(|s| s.name != "B");
        f(&mut wp, F::Exit);
        wp.close_menus();
        assert_eq!((codes_of(&wp, "A"), codes_of(&wp, "B"), codes_of(&wp, "C")), ("".into(), "(gone)".into(), "ccc".into()), "{boxes}");
    }
    crate::dlg::set(false);
}

/// In a style's codes the Style list cannot be changed: 5.1 ignores
/// Alt-F8 there (measured, the keys after it are typed as text); in 6.2
/// the list opens, but Create, Edit, Delete, Save, Retrieve, Update and
/// Copy do nothing.  The review's case: Delete of A with Definition Only
/// from B's codes left C with B's codes.
#[test]
fn the_style_list_stays_as_it_is_in_a_style_s_codes() {
    // 5.1: Alt-F8, 5 Delete, 3 Definition Only: text
    let mut wp = abc(false);
    edit_codes_of_b(&mut wp, false);
    keys(&mut wp, "ZZ");
    let depth = wp.screens.len();
    f(&mut wp, F::Style);
    assert_eq!(wp.screens.len(), depth, "{}", screen(&wp));
    keys(&mut wp, "53");
    f(&mut wp, F::Exit);
    wp.close_menus();
    assert_eq!((codes_of(&wp, "A"), codes_of(&wp, "B"), codes_of(&wp, "C")), ("".into(), "bbbZZ53".into(), "ccc".into()));
    // 6.2: the list, the bar on A, 4 Delete, 2 Create, 3 Edit, 8 Retrieve,
    // 7 Save, 5 Copy, U Update: nothing opens, nothing changes
    let mut wp = abc(true);
    edit_codes_of_b(&mut wp, true);
    keys(&mut wp, "ZZ");
    f(&mut wp, F::Style);
    let s = screen(&wp);
    assert!(s.contains("Style List"), "{s}");
    let depth = wp.screens.len();
    for k in ["4", "2", "3", "8", "7", "5", "u"] {
        keys(&mut wp, k);
        assert_eq!(wp.screens.len(), depth, "{k}: {}", screen(&wp));
    }
    wp.close_menus();
    assert!(wp.in_sub_editor());
    f(&mut wp, F::Exit);
    wp.close_menus();
    assert_eq!((codes_of(&wp, "A"), codes_of(&wp, "B"), codes_of(&wp, "C")), ("".into(), "bbbZZ".into(), "ccc".into()));
    crate::dlg::set(false);
}

/// Track Changes marks the document's own text only: a footnote, a
/// style's codes, Initial Codes and Setup's Initial Codes get no marks
/// (what Accept, Reject, Next Change and the count could not reach), and
/// the switch is not turned in them (the message says so).
#[test]
fn track_changes_marks_only_the_document_s_text() {
    let marks = |els: &[El]| els.iter().filter(|e| matches!(e, El::Code(Code::RevOn { .. }))).count();
    for boxes in [false, true] {
        let mut wp = abc(boxes);
        wp.ed().doc.track = true;
        footnote(&mut wp, "xy");
        assert!(!wp.ed_ref().doc.track);
        // Alt-F5, Track Changes, Track On/Off: refused here
        crate::track::menu(&mut wp);
        keys(&mut wp, "1");
        assert_eq!(wp.message.as_deref(), Some(crate::ui::SUB_EDITOR_OPEN), "{boxes}: {}", screen(&wp));
        wp.close_menus();
        f(&mut wp, F::Exit);
        assert!(wp.ed_ref().doc.track, "{boxes}");
        assert_eq!(marks(&note_els(&wp)), 0, "{boxes}: {:?}", note_els(&wp));
        // the style's codes
        edit_codes_of_b(&mut wp, boxes);
        keys(&mut wp, "Q");
        f(&mut wp, F::Exit);
        wp.close_menus();
        assert_eq!(codes_of(&wp, "B"), "bbbQ", "{boxes}");
        assert!(wp.ed_ref().doc.styles.iter().all(|s| marks(&s.on) + marks(&s.off) == 0));
        // Initial Codes (of the document and of Setup)
        // (a letter typed there goes, its marks would stay)
        crate::subedit::edit_initial_codes(&mut wp);
        keys(&mut wp, "q");
        f(&mut wp, F::Exit);
        assert_eq!(marks(&wp.ed_ref().doc.initial_codes), 0, "{boxes}: {:?}", wp.ed_ref().doc.initial_codes);
        crate::setup::edit_initial_codes(&mut wp);
        keys(&mut wp, "q");
        f(&mut wp, F::Exit);
        assert_eq!(marks(&wp.settings.initial_code_els()), 0, "{boxes}");
        wp.settings.initial_codes.clear();
        assert!(wp.ed_ref().doc.track);
    }
    crate::dlg::set(false);
}

/// Setup's Initial Codes (and the other editors of no part of the
/// document) leave the document as it was: not marked modified, its
/// styles, password and summary kept, also over a timed backup.
#[test]
fn setup_initial_codes_change_nothing_of_the_document() {
    for boxes in [false, true] {
        let mut wp = abc(boxes);
        wp.ed().doc.password = Some("pw".into());
        wp.ed().doc.summary.author = "Maria".into();
        wp.ed().modified = false;
        crate::setup::edit_initial_codes(&mut wp);
        assert!(wp.ed_ref().doc.styles.is_empty(), "nothing of the document there");
        wp.ed().insert_code(Code::CenterPage);
        wp.maybe_backup();
        f(&mut wp, F::Exit);
        wp.close_menus();
        let e = wp.ed_ref();
        assert!(!e.modified, "{boxes}");
        assert_eq!((e.doc.styles.len(), e.doc.password.as_deref(), e.doc.summary.author.as_str()), (3, Some("pw"), "Maria"), "{boxes}");
        assert!(!wp.settings.initial_code_els().is_empty());
        wp.settings.initial_codes.clear();
        // the macro editor and an envelope's address: the same
        for title in ["Macro (Ctrl-PgUp lists the commands)", "Envelope: Mailing Address"] {
            crate::subedit::open(&mut wp, title, vec![], false, |_, _| {});
            assert!(wp.ed_ref().doc.styles.is_empty(), "{title}");
            keys(&mut wp, "abc");
            wp.ed().doc.styles.clear();
            f(&mut wp, F::Exit);
            let e = wp.ed_ref();
            assert!(!e.modified && e.doc.styles.len() == 3 && e.doc.password.as_deref() == Some("pw"), "{boxes} {title}");
        }
    }
    crate::dlg::set(false);
}

/// Restore and Compare of the revision list do nothing in a footnote (the
/// message says so): the note's text is not the document.
#[test]
fn revisions_restore_and_compare_refused_in_a_footnote() {
    let mut wp = abc(false);
    wp.ed().doc.id = crate::doc::new_doc_id();
    let mut old = wp.ed_ref().doc.clone();
    old.els = "an old text".chars().map(El::Ch).collect();
    old.initial_codes = vec![El::Code(Code::AttrOn(crate::doc::Attr::Bold))];
    crate::history::record(&old, None, "test");
    footnote(&mut wp, "n");
    for k in ["4", "3"] {
        crate::revisions::open(&mut wp);
        assert!(screen(&wp).contains("Compare with current"), "{}", screen(&wp));
        wp.message = None;
        keys(&mut wp, k);
        assert_eq!(wp.message.as_deref(), Some(crate::ui::SUB_EDITOR_OPEN), "{k}: {}", screen(&wp));
        while wp.screens.last().is_some_and(|s| s.kind() != crate::ui::ScreenKind::SubEdit) {
            wp.screens.pop();
        }
    }
    f(&mut wp, F::Exit);
    let n: String = note_els(&wp).iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect();
    assert!(n.ends_with('n') && !n.contains("old"), "{n:?}");
    assert!(wp.ed_ref().doc.initial_codes.is_empty());
}
