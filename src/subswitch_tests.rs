//! Round 2.0.8: a footnote, endnote, header, footer or watermark stays open
//! in its document when another document is switched to, as in the real
//! 5.1 and 6.2 (both measured): Shift-F3 from the note goes to the other
//! document, Shift-F3 back is in the note again, and the note's text only
//! ever goes into its own document.

use crate::doc::{Code, El, NoteKind, Occurrence};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::{BOTH_IN_EDIT, SUB_EDITOR_OPEN, Wp};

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

/// The letters of a list of elements.
fn letters(els: &[El]) -> String {
    els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
}

/// The letters of document `k` as it is kept (its own text, not a note on the screen).
fn body(wp: &Wp, k: usize) -> String {
    letters(&wp.docs[k].doc.els)
}

/// The letters of the footnotes of document `k`.
fn notes(wp: &Wp, k: usize) -> Vec<String> {
    wp.docs[k].doc.els.iter().filter_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(letters(els)) } else { None }).collect()
}

/// Ctrl-F7, Footnote, Create (both interfaces).
fn new_footnote(wp: &mut Wp) {
    f(wp, F::Footnote);
    keys(wp, "11");
    assert!(wp.in_sub_editor(), "{}", screen(wp));
}

/// The status line (the last row).
fn status(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or("").to_string()
}

/// Shift-F3 from a footnote: the other document, and back in the note;
/// typing in both goes where it belongs; Exit puts the note into its own
/// document (both interfaces).
#[test]
fn switch_from_a_footnote_and_back() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "doc one");
        new_footnote(&mut wp);
        keys(&mut wp, "note");
        assert!(status(&wp).contains("Footnote"), "{boxes}: {}", status(&wp));
        f(&mut wp, F::Switch);
        assert_eq!(wp.cur, 1, "{boxes}");
        assert!(!wp.in_sub_editor() && !wp.has_screens(), "{boxes}");
        // (as in 5.1 and 6.2: the plain status line of Doc 2)
        let st = status(&wp);
        assert!(st.contains("Doc 2") && !st.contains("Footnote") && !st.contains("Exit"), "{boxes}: {st}");
        assert!(wp.message.is_none(), "{boxes}: {:?}", wp.message);
        // Doc 1 is its own text meanwhile, without the note
        assert_eq!(body(&wp, 0), "doc one", "{boxes}");
        assert!(notes(&wp, 0).is_empty(), "{boxes}");
        assert!(wp.doc_in_use(0));
        keys(&mut wp, "two");
        assert_eq!(body(&wp, 1), "two");
        // back: in the note again, its text as it was
        f(&mut wp, F::Switch);
        assert_eq!(wp.cur, 0, "{boxes}");
        assert!(wp.in_sub_editor(), "{boxes}");
        assert!(letters(&wp.ed_ref().doc.els).ends_with("note"), "{boxes}");
        assert!(status(&wp).contains("Footnote") && status(&wp).contains("Doc 1"), "{boxes}: {}", status(&wp));
        keys(&mut wp, " more");
        f(&mut wp, F::Exit);
        assert!(!wp.in_sub_editor() && !wp.has_screens(), "{boxes}");
        assert_eq!(body(&wp, 0), "doc one", "{boxes}");
        assert_eq!(notes(&wp, 0), ["note more"], "{boxes}");
        assert_eq!(body(&wp, 1), "two", "{boxes}");
        assert!(notes(&wp, 1).is_empty(), "{boxes}");
        // the document is changed, the other one has only its own text
        assert!(wp.docs[0].modified);
    }
    crate::dlg::set(false);
}

/// A header (5.1: Format, Page, Headers; 6.2: the box Header/Footer/
/// Watermark): the menus it came from come back with it (5.1: Exit returns
/// to Format: Page, as measured on the real 5.1).
#[test]
fn switch_from_a_header_and_back() {
    for (boxes, path) in [(false, "2312"), (true, "5111c")] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        f(&mut wp, F::Format);
        keys(&mut wp, path);
        keys(&mut wp, "hdr");
        assert!(status(&wp).contains("Header A"), "{boxes}: {}", status(&wp));
        let depth = wp.screens.len();
        f(&mut wp, F::Switch);
        assert_eq!((wp.cur, wp.has_screens()), (1, false), "{boxes}");
        assert!(!screen(&wp).contains("Format"), "{boxes}: {}", screen(&wp));
        keys(&mut wp, "two");
        f(&mut wp, F::Switch);
        assert_eq!((wp.cur, wp.screens.len()), (0, depth), "{boxes}");
        keys(&mut wp, "X");
        f(&mut wp, F::Exit);
        if !boxes {
            assert!(screen(&wp).contains("Format: Page"), "{}", screen(&wp));
        }
        while wp.has_screens() {
            f(&mut wp, F::Exit);
        }
        assert_eq!(body(&wp, 0), "one", "{boxes}");
        let hf = wp.docs[0].doc.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els }) = e { Some(letters(els)) } else { None });
        assert_eq!(hf.as_deref(), Some("hdrX"), "{boxes}");
        assert_eq!(body(&wp, 1), "two", "{boxes}");
        assert!(!wp.docs[1].doc.els.iter().any(|e| matches!(e, El::Code(_))), "{boxes}");
    }
    crate::dlg::set(false);
}

/// A footnote in Doc 2 while the one of Doc 1 waits (allowed in both).
/// 5.1 then refuses to switch from the one note into the other document
/// ("ERROR: Unable to switch documents while in edit mode", measured);
/// 6.2 switches (measured): each note stays in its own document.
#[test]
fn notes_open_in_two_documents() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        new_footnote(&mut wp);
        keys(&mut wp, "n1");
        f(&mut wp, F::Switch);
        keys(&mut wp, "two");
        new_footnote(&mut wp);
        keys(&mut wp, "n2");
        f(&mut wp, F::Switch);
        if !boxes {
            assert_eq!(wp.cur, 1);
            assert_eq!(wp.message.as_deref(), Some(BOTH_IN_EDIT));
            assert!(letters(&wp.ed_ref().doc.els).ends_with("n2"));
            keys(&mut wp, "a");
            f(&mut wp, F::Exit);
            f(&mut wp, F::Switch);
        } else {
            assert_eq!(wp.cur, 0);
            assert!(letters(&wp.ed_ref().doc.els).ends_with("n1"));
            keys(&mut wp, "b");
            f(&mut wp, F::Switch);
            assert_eq!(wp.cur, 1);
            assert!(letters(&wp.ed_ref().doc.els).ends_with("n2"));
            keys(&mut wp, "a");
            f(&mut wp, F::Exit);
            f(&mut wp, F::Switch);
        }
        assert_eq!(wp.cur, 0, "{boxes}");
        assert!(wp.in_sub_editor(), "{boxes}");
        f(&mut wp, F::Exit);
        assert_eq!((body(&wp, 0).as_str(), body(&wp, 1).as_str()), ("one", "two"), "{boxes}");
        assert_eq!(notes(&wp, 0), [if boxes { "n1b" } else { "n1" }], "{boxes}");
        assert_eq!(notes(&wp, 1), ["n2a"], "{boxes}");
    }
    crate::dlg::set(false);
}

/// Exit (F7) of Doc 2 while the note of Doc 1 waits: back in the note (as
/// the real 5.1 and 6.2 do); a document with nothing but a new note waiting
/// counts as in use, so the program is not left.
#[test]
fn exit_of_the_other_document_returns_to_the_note() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        // (Doc 1 empty but for the note being made)
        new_footnote(&mut wp);
        keys(&mut wp, "n1");
        f(&mut wp, F::Switch);
        keys(&mut wp, "two");
        wp.exit_flow();
        // Save document? No; Exit doc 2? Yes
        keys(&mut wp, "n");
        assert!(screen(&wp).contains("2?"), "{boxes}: {}", screen(&wp));
        keys(&mut wp, "y");
        assert!(!wp.quit, "{boxes}");
        assert_eq!(wp.cur, 0, "{boxes}");
        assert!(wp.in_sub_editor(), "{boxes}: {}", screen(&wp));
        assert!(letters(&wp.ed_ref().doc.els).ends_with("n1"));
        keys(&mut wp, "x");
        f(&mut wp, F::Exit);
        assert_eq!(notes(&wp, 0), ["n1x"], "{boxes}");
        assert!(!wp.doc_in_use(1), "{boxes}");
    }
    crate::dlg::set(false);
}

/// Leaving the program while a note waits in another document: Exit All
/// (6.2) and the window's close button go back into the note first;
/// nothing is thrown away.  The 6.x macro commands that open, close or
/// switch documents are refused meanwhile.
#[test]
fn leaving_the_program_goes_back_into_the_waiting_note() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        new_footnote(&mut wp);
        keys(&mut wp, "n1");
        f(&mut wp, F::Switch);
        // Exit All: back in the note, the message says to finish it
        crate::menubar::exit_all(&mut wp);
        assert!(!wp.quit, "{boxes}");
        assert_eq!(wp.cur, 0, "{boxes}");
        assert!(wp.in_sub_editor(), "{boxes}");
        assert_eq!(wp.message.as_deref(), Some(SUB_EDITOR_OPEN), "{boxes}");
        // the macros: an error, nothing changed
        f(&mut wp, F::Switch);
        for m in ["SwitchDoc(1)", "CloseAllDocuments", "FileNew", "Close"] {
            crate::mac6_tests::start(&mut wp, &format!("{m} Type(\"!\")"));
            crate::mac6_tests::pump(&mut wp);
            while wp.has_screens() {
                wp.screens.pop();
            }
            assert_eq!(wp.cur, 1, "{boxes} {m}");
            assert!(!body(&wp, 1).contains('!'), "{boxes} {m}: the macro stops");
            assert_eq!(wp.waiting_sub_editor(), Some(0), "{boxes} {m}");
        }
        // the close button of the window from Doc 2: its questions, then the note
        f(&mut wp, F::CloseWindow);
        keys(&mut wp, "n");
        keys(&mut wp, "y");
        assert!(!wp.quit, "{boxes}");
        assert!(wp.cur == 0 && wp.in_sub_editor(), "{boxes}");
        f(&mut wp, F::Exit);
        assert_eq!(notes(&wp, 0), ["n1"], "{boxes}");
        assert_eq!(body(&wp, 0), "one", "{boxes}");
        assert_eq!(wp.waiting_sub_editor(), None);
    }
    crate::dlg::set(false);
}

/// Save (F10) in a footnote or header does nothing (the real 5.1 and 6.2):
/// the note's text is never saved as a document; the waiting document
/// cannot be saved from another one, and what is kept of it (crash
/// copies, autosave) is its own text.
#[test]
fn no_save_of_a_note_as_a_document() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        new_footnote(&mut wp);
        keys(&mut wp, "n1");
        f(&mut wp, F::Save);
        assert_eq!(wp.screens.len(), 1, "{boxes}: {}", screen(&wp));
        assert!(wp.in_sub_editor());
        f(&mut wp, F::Switch);
        // Save in Doc 2 is the save of Doc 2
        f(&mut wp, F::Save);
        assert!(wp.has_screens(), "{boxes}");
        for _ in 0..10 {
            if wp.has_screens() {
                f(&mut wp, F::Cancel);
            }
        }
        assert!(!wp.has_screens(), "{boxes}: {}", screen(&wp));
        assert_eq!(wp.cur, 1, "{boxes}");
        assert_eq!(body(&wp, 0), "one");
        f(&mut wp, F::Switch);
        f(&mut wp, F::Exit);
        assert_eq!(notes(&wp, 0), ["n1"], "{boxes}");
    }
    crate::dlg::set(false);
}

/// Undo works in each text by itself across the switch: Ctrl-Z in Doc 2
/// takes back what was typed there, never anything of the note or of Doc 1.
#[test]
fn undo_across_the_switch() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        new_footnote(&mut wp);
        keys(&mut wp, "abc");
        f(&mut wp, F::Switch);
        keys(&mut wp, "xyz");
        f(&mut wp, F::CtrlLetter('Z'));
        assert!(!body(&wp, 1).contains("xyz") && !body(&wp, 1).contains("abc"), "{boxes}: {}", body(&wp, 1));
        // more Undo in Doc 2: nothing of Doc 1 or the note
        for _ in 0..5 {
            f(&mut wp, F::CtrlLetter('Z'));
        }
        assert_eq!(body(&wp, 0), "one", "{boxes}");
        f(&mut wp, F::Switch);
        assert!(letters(&wp.ed_ref().doc.els).ends_with("abc"), "{boxes}");
        f(&mut wp, F::CtrlLetter('Z'));
        assert!(!letters(&wp.ed_ref().doc.els).contains("abc"), "{boxes}: {}", letters(&wp.ed_ref().doc.els));
        keys(&mut wp, "q");
        f(&mut wp, F::Exit);
        assert_eq!(body(&wp, 0), "one", "{boxes}");
        assert_eq!(notes(&wp, 0), ["q"], "{boxes}");
        assert!(!body(&wp, 1).contains("abc"), "{boxes}");
    }
    crate::dlg::set(false);
}

/// Three documents: a note waits in Doc 1, a header in Doc 2; Home and a
/// digit, the list of documents (5.1: Home, Shift-F3; 6.2: F3) go between
/// them; each text ends up in its own document.
#[test]
fn three_documents() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        new_footnote(&mut wp);
        keys(&mut wp, "n1");
        // Home, 2 from the note
        f(&mut wp, F::Home);
        keys(&mut wp, "2");
        assert_eq!(wp.cur, 1, "{boxes}");
        keys(&mut wp, "two");
        f(&mut wp, F::Format);
        keys(&mut wp, if boxes { "5111c" } else { "2312" });
        keys(&mut wp, "h2");
        // from the header to Doc 3 by the list of documents
        if boxes {
            f(&mut wp, F::Other(crate::keys::K62_SWITCH_TO));
        } else {
            f(&mut wp, F::Home);
            f(&mut wp, F::Switch);
        }
        assert!(wp.has_screens());
        keys(&mut wp, "3");
        assert_eq!(wp.cur, 2, "{boxes}: {}", screen(&wp));
        assert!(!wp.has_screens(), "{boxes}: {}", screen(&wp));
        keys(&mut wp, "three");
        // to Doc 1: its note
        f(&mut wp, F::Home);
        keys(&mut wp, "1");
        assert!(wp.cur == 0 && wp.in_sub_editor(), "{boxes}");
        keys(&mut wp, "+");
        // from the note to Doc 2 with its header open: 5.1 refuses, 6.2 goes
        f(&mut wp, F::Home);
        keys(&mut wp, "2");
        if boxes {
            assert_eq!(wp.cur, 1);
            assert!(letters(&wp.ed_ref().doc.els).ends_with("h2"));
            keys(&mut wp, "+");
            while wp.has_screens() {
                f(&mut wp, F::Exit);
            }
            f(&mut wp, F::Home);
            keys(&mut wp, "1");
        } else {
            assert_eq!(wp.cur, 0);
            assert_eq!(wp.message.as_deref(), Some(BOTH_IN_EDIT));
        }
        assert!(wp.cur == 0 && wp.in_sub_editor(), "{boxes}");
        f(&mut wp, F::Exit);
        if !boxes {
            f(&mut wp, F::Home);
            keys(&mut wp, "2");
            assert!(wp.cur == 1 && wp.in_sub_editor());
            keys(&mut wp, "+");
            while wp.has_screens() {
                f(&mut wp, F::Exit);
            }
        }
        assert_eq!(wp.waiting_sub_editor(), None, "{boxes}");
        assert_eq!([body(&wp, 0), body(&wp, 1), body(&wp, 2)], ["one", "two", "three"], "{boxes}");
        assert_eq!(notes(&wp, 0), ["n1+"], "{boxes}");
        let hf = wp.docs[1].doc.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(letters(els)) } else { None });
        assert_eq!(hf.as_deref(), Some("h2+"), "{boxes}");
        assert!(wp.docs[2].doc.els.iter().all(|e| matches!(e, El::Ch(_))), "{boxes}");
    }
    crate::dlg::set(false);
}

/// The other sub-editors keep the refusal: a document comment (the
/// message), Initial Codes and a style's codes (Switch does nothing, as in
/// 5.1); Ctrl-Y and the 6.x macro commands from a note too.
#[test]
fn other_sub_editors_do_not_switch() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        crate::subedit::open(&mut wp, "Document Comment", vec![], false, |wp, els| wp.ed().insert_code(Code::Comment(letters(&els))));
        keys(&mut wp, "c");
        f(&mut wp, F::Switch);
        assert_eq!(wp.cur, 0);
        // (2.0.9: a message that fits the screen, not "the footnote or header")
        assert_eq!(wp.message.as_deref(), Some(crate::subedit::SCREEN_OPEN), "{boxes}");
        f(&mut wp, F::Exit);
        // Initial Codes: nothing, no message
        crate::subedit::edit_initial_codes(&mut wp);
        wp.message = None;
        f(&mut wp, F::Switch);
        assert_eq!(wp.cur, 0);
        assert!(wp.in_sub_editor() && wp.message.is_none(), "{boxes}: {:?}", wp.message);
        f(&mut wp, F::Exit);
        // a style's codes (title Style): nothing
        crate::subedit::open(&mut wp, "Style", vec![], true, |_, _| {});
        wp.message = None;
        f(&mut wp, F::Switch);
        assert!(wp.cur == 0 && wp.in_sub_editor() && wp.message.is_none(), "{boxes}");
        f(&mut wp, F::Exit);
        // a note: Ctrl-Y does not switch (the message)
        crate::subedit::open_note(&mut wp, NoteKind::Foot, 3, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
        keys(&mut wp, "x");
        f(&mut wp, F::Switch);
        keys(&mut wp, "two");
        f(&mut wp, F::Switch);
        f(&mut wp, F::CtrlLetter('Y'));
        assert!(wp.cur == 0 && wp.in_sub_editor(), "{boxes}");
        f(&mut wp, F::Exit);
        assert_eq!(notes(&wp, 0), ["x"], "{boxes}");
        assert_eq!(body(&wp, 1), "two", "{boxes}");
    }
    crate::dlg::set(false);
}

/// In Initial Codes (and in a footnote or a header) Headers and Footers of
/// Format: Page do nothing, as measured on the real 5.1; Force Odd/Even,
/// Center Page, Page Numbering and Suppress still work there.
#[test]
fn no_headers_in_initial_codes() {
    let mut wp = new_wp(false);
    keys(&mut wp, "x");
    // Format, 3 Document, 2 Initial Codes, then Format, 2 Page
    f(&mut wp, F::Format);
    keys(&mut wp, "32");
    let depth = wp.screens.len();
    f(&mut wp, F::Format);
    keys(&mut wp, "2");
    let page = wp.screens.len();
    for k in ["3", "4", "h", "o", "w"] {
        keys(&mut wp, k);
        assert_eq!(wp.screens.len(), page, "{k}: {}", screen(&wp));
        assert!(screen(&wp).contains("Format: Page"), "{k}");
    }
    // 2 Force Odd/Even, 1 Odd: in the Initial Codes
    keys(&mut wp, "21");
    f(&mut wp, F::Exit);
    assert_eq!(wp.screens.len(), depth, "{}", screen(&wp));
    f(&mut wp, F::Exit);
    while wp.has_screens() {
        f(&mut wp, F::Exit);
    }
    // Graphics, Figure, Create: nothing either (5.1)
    f(&mut wp, F::Format);
    keys(&mut wp, "32");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "11");
    assert_eq!(wp.screens.len(), depth, "{}", screen(&wp));
    while wp.has_screens() {
        f(&mut wp, F::Exit);
    }
    let ic = &wp.ed_ref().doc.initial_codes;
    assert!(!ic.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { .. } | Code::GBox(_)))), "{ic:?}");
    assert!(ic.iter().any(|e| matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::Force { odd: true })))), "{ic:?}");
    // in a footnote: the same
    new_footnote(&mut wp);
    f(&mut wp, F::Format);
    keys(&mut wp, "23");
    assert!(screen(&wp).contains("Format: Page"));
    while wp.has_screens() {
        f(&mut wp, F::Exit);
    }
    assert!(!wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Note { els, .. }) if els.iter().any(|x| matches!(x, El::Code(Code::HeadFoot { .. }))))));
    // in the text: Headers as ever
    f(&mut wp, F::Format);
    keys(&mut wp, "23");
    assert!(screen(&wp).contains("Header A"), "{}", screen(&wp));
}

/// 6.2: Window, Next and Window, Switch from the menu bar opened over a
/// footnote: the note waits, the menu bar goes; back in the note without it.
#[test]
fn window_menu_from_a_note() {
    let mut wp = new_wp(true);
    f(&mut wp, F::Switch);
    keys(&mut wp, "two");
    f(&mut wp, F::Switch);
    keys(&mut wp, "one");
    new_footnote(&mut wp);
    keys(&mut wp, "n1");
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "wx");
    assert_eq!(wp.cur, 1, "{}", screen(&wp));
    assert!(!wp.has_screens(), "{}", screen(&wp));
    keys(&mut wp, "!");
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "ws");
    assert_eq!(wp.cur, 0, "{}", screen(&wp));
    assert_eq!(wp.screens.len(), 1, "only the note: {}", screen(&wp));
    assert!(wp.in_sub_editor());
    f(&mut wp, F::Exit);
    assert_eq!(notes(&wp, 0), ["n1"]);
    assert_eq!((body(&wp, 0).as_str(), body(&wp, 1).as_str()), ("one", "two!"));
    crate::dlg::set(false);
}

/// 5.1, Initial Codes: Columns/Table, 2 Tables does nothing (measured on
/// the real 5.1); in the text it opens Create/Edit as ever.
#[test]
fn no_tables_in_initial_codes() {
    let mut wp = new_wp(false);
    f(&mut wp, F::Format);
    keys(&mut wp, "32");
    f(&mut wp, F::ColumnsTable);
    let menu = wp.screens.len();
    keys(&mut wp, "2");
    assert!(wp.screens.len() <= menu, "{}", screen(&wp));
    assert!(screen(&wp).contains("Initial Codes"), "{}", screen(&wp));
    assert!(!screen(&wp).contains("Create"), "{}", screen(&wp));
    while wp.has_screens() {
        f(&mut wp, F::Exit);
    }
    assert!(!wp.ed_ref().doc.initial_codes.iter().any(|e| matches!(e, El::Code(Code::TblDef { .. }))));
    f(&mut wp, F::ColumnsTable);
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("Create"), "{}", screen(&wp));
}

/// A fresh folder of the temp folder for one test.
fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51-subswitch-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The window's close button ends the program at once only when nothing
/// is changed and no footnote or header is open or waits in a document.
#[test]
fn the_close_button_counts_a_note_open_or_waiting() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        assert!(wp.may_close_at_once(), "{boxes}");
        // a new note, nothing typed: open
        new_footnote(&mut wp);
        assert!(!wp.docs.iter().any(|d| d.modified), "{boxes}");
        assert!(!wp.may_close_at_once(), "{boxes}: the note is open");
        keys(&mut wp, "n1");
        // waiting in Doc 1, nothing changed anywhere
        f(&mut wp, F::Switch);
        for d in wp.docs.iter_mut() {
            d.modified = false;
        }
        assert!(!wp.may_close_at_once(), "{boxes}: the note waits");
        // the close request goes back into the note
        f(&mut wp, F::CloseWindow);
        keys(&mut wp, "n");
        keys(&mut wp, "y");
        assert!(!wp.quit && wp.cur == 0 && wp.in_sub_editor(), "{boxes}");
        f(&mut wp, F::Exit);
        assert_eq!(notes(&wp, 0), ["n1"], "{boxes}");
        for d in wp.docs.iter_mut() {
            d.modified = false;
        }
        assert!(wp.may_close_at_once(), "{boxes}");
    }
    crate::dlg::set(false);
}

/// Style (Alt-F8) in a footnote: the note and its document stay as they
/// are.  Create and Edit of the list do nothing there (measured on the
/// real 5.1 and 6.2).
#[test]
fn styles_in_a_footnote_keep_the_document() {
    // 5.1: "doc one", Ctrl-F7 1 1 "note", Alt-F8, 3, 4, then Exit
    let mut wp = new_wp(false);
    keys(&mut wp, "doc one");
    new_footnote(&mut wp);
    keys(&mut wp, "note");
    f(&mut wp, F::Style);
    let list = wp.screens.len();
    assert_eq!(list, 2, "{}", screen(&wp));
    keys(&mut wp, "34");
    assert_eq!(wp.screens.len(), list, "{}", screen(&wp));
    assert!(wp.in_sub_editor());
    f(&mut wp, F::Exit);
    assert_eq!(wp.screens.len(), 1, "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(!wp.in_sub_editor());
    assert_eq!(body(&wp, 0), "doc one");
    assert_eq!(notes(&wp, 0), ["note"]);
    // 6.2: Create and Edit do nothing in a note either (2.0.9: measured
    // on the real 6.2; the list is the document's, `subedit::share`)
    let mut wp = new_wp(true);
    keys(&mut wp, "doc one");
    new_footnote(&mut wp);
    keys(&mut wp, "note");
    f(&mut wp, F::Style);
    let list = wp.screens.len();
    keys(&mut wp, "2");
    assert_eq!(wp.screens.len(), list, "{}", screen(&wp));
    keys(&mut wp, "3");
    assert_eq!(wp.screens.len(), list, "{}", screen(&wp));
    let subs = wp.screens.iter().filter(|s| s.kind() == crate::ui::ScreenKind::SubEdit).count();
    assert_eq!(subs, 1, "{}", screen(&wp));
    wp.close_menus();
    assert!(wp.in_sub_editor() && letters(&wp.ed_ref().doc.els).ends_with("note"), "{}", letters(&wp.ed_ref().doc.els));
    f(&mut wp, F::Exit);
    assert!(!wp.in_sub_editor());
    assert_eq!(body(&wp, 0), "doc one");
    assert_eq!(notes(&wp, 0), ["note"]);
    // the style InitialCodes from a note: refused
    new_footnote(&mut wp);
    let out = crate::styles_ui::initial_codes_for_tests(&mut wp);
    assert!(matches!(out, crate::ui::Outcome::Keep));
    assert_eq!(wp.message.as_deref(), Some(SUB_EDITOR_OPEN));
    assert_eq!(wp.screens.len(), 1);
    f(&mut wp, F::Exit);
    assert_eq!(body(&wp, 0), "doc one");
    crate::dlg::set(false);
}

/// The timed backup (and the crash-recovery and autosave copies) while a
/// footnote is open: the copy is of the document's own text, not of the
/// note; the note stays open as it was.
#[test]
fn the_timed_backup_is_of_the_document_while_a_note_is_open() {
    let dir = scratch("backup");
    let mut wp = new_wp(false);
    wp.settings.backup_dir = Some(dir.clone());
    wp.settings.backup_minutes = 1;
    keys(&mut wp, "doc one");
    new_footnote(&mut wp);
    keys(&mut wp, "note text");
    if let Some(t) = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(120)) {
        wp.last_backup = t;
    }
    wp.maybe_backup();
    let d = crate::fileio::load(&dir.join("BSW51.BK1.docx")).expect("the backup");
    assert_eq!(letters(&d.els), "doc one");
    assert!(wp.in_sub_editor());
    assert!(letters(&wp.ed_ref().doc.els).ends_with("note text"));
    f(&mut wp, F::Exit);
    assert_eq!(body(&wp, 0), "doc one");
    assert_eq!(notes(&wp, 0), ["note text"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// No save of a note as a document by any way: Ctrl-F12 (6.2), File, Save
/// and Save As of the menu bar, the macro commands Save and FileSave; a
/// block in the note is still saved (Block name).
#[test]
fn no_save_of_a_note_by_any_way() {
    let dir = scratch("save");
    let file = dir.join("note.docx");
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        wp.cwd = dir.clone();
        keys(&mut wp, "one");
        new_footnote(&mut wp);
        keys(&mut wp, "n1");
        f(&mut wp, F::Other(crate::keys::K62_SAVE));
        assert_eq!(wp.screens.len(), 1, "{boxes} Ctrl-F12: {}", screen(&wp));
        if boxes {
            for k in ["fs", "fa"] {
                crate::menubar::open(&mut wp, None);
                keys(&mut wp, k);
                assert_eq!(wp.screens.len(), 1, "{boxes} {k}: {}", screen(&wp));
            }
        }
        let name = file.display().to_string().replace('\\', "\\\\");
        for m in ["Save".to_string(), format!("FileSave(\"{name}\")"), format!("FileSave(\"{name}\"; 4)")] {
            crate::mac6_tests::start(&mut wp, &format!("{m} Type(\"!\")"));
            crate::mac6_tests::pump(&mut wp);
            while wp.screens.last().is_some_and(|s| s.kind() != crate::ui::ScreenKind::SubEdit) {
                wp.screens.pop();
            }
            assert!(wp.in_sub_editor(), "{boxes} {m}");
        }
        assert!(!file.exists(), "{boxes}: the note was saved");
        assert!(wp.ed_ref().path.is_none());
        // a block: Block name
        f(&mut wp, F::Block);
        f(&mut wp, F::Left);
        f(&mut wp, F::Other(crate::keys::K62_SAVE));
        assert!(screen(&wp).contains("Block name"), "{boxes}: {}", screen(&wp));
        f(&mut wp, F::Cancel);
        while wp.screens.last().is_some_and(|s| s.kind() != crate::ui::ScreenKind::SubEdit) {
            wp.screens.pop();
        }
        f(&mut wp, F::Exit);
        assert_eq!(body(&wp, 0), "one", "{boxes}");
        assert!(notes(&wp, 0)[0].starts_with("n1"), "{boxes}: {:?}", notes(&wp, 0));
    }
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// Home, then a key a screen takes (F10 in a note, Ctrl-F7 and its menu):
/// the Home is over, a digit after it is typed, no switch.
#[test]
fn home_is_over_after_a_key_a_screen_takes() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        new_footnote(&mut wp);
        f(&mut wp, F::Home);
        f(&mut wp, F::Save);
        keys(&mut wp, "2");
        assert_eq!(wp.cur, 0, "{boxes}");
        assert!(wp.in_sub_editor() && letters(&wp.ed_ref().doc.els).ends_with('2'), "{boxes}");
        f(&mut wp, F::Home);
        f(&mut wp, F::Footnote);
        // (5.1: Ctrl-F7 in a note puts the number in at once; 6.x asks first)
        if boxes {
            keys(&mut wp, "1");
        }
        keys(&mut wp, "3");
        assert_eq!(wp.cur, 0, "{boxes}");
        assert!(wp.in_sub_editor() && letters(&wp.ed_ref().doc.els).ends_with('3'), "{boxes}: {}", screen(&wp));
        // Home, 2 still switches
        f(&mut wp, F::Home);
        keys(&mut wp, "2");
        assert_eq!(wp.cur, 1, "{boxes}");
        f(&mut wp, F::Switch);
        f(&mut wp, F::Exit);
        assert!(notes(&wp, 0)[0].ends_with("23"), "{boxes}: {:?}", notes(&wp, 0));
    }
    crate::dlg::set(false);
}

/// 6.2: a header opened with a double click on its code in Reveal Codes
/// is a header like any other: it stays open in its document across a
/// switch, and has no headers in it.
#[test]
fn a_header_opened_from_its_code_waits_too() {
    let mut wp = new_wp(true);
    wp.ed().doc.els = vec![El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: vec![El::Ch('h')] }), El::Ch('o')];
    wp.ed().relayout();
    wp.edit_code_at(0);
    assert!(wp.in_sub_editor());
    let sub = crate::subedit::current(&wp).unwrap();
    assert!(sub.suspendable() && sub.takes_no_headers() && sub.sub_kind() == crate::subedit::SubKind::HeadFoot);
    keys(&mut wp, "x");
    f(&mut wp, F::Switch);
    assert_eq!(wp.cur, 1);
    assert!(wp.message.is_none(), "{:?}", wp.message);
    keys(&mut wp, "two");
    f(&mut wp, F::Switch);
    assert!(wp.cur == 0 && wp.in_sub_editor());
    f(&mut wp, F::Exit);
    let hf = wp.docs[0].doc.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(letters(els)) } else { None });
    assert_eq!(hf.as_deref(), Some("hx"));
    assert_eq!((body(&wp, 0).as_str(), body(&wp, 1).as_str()), ("o", "two"));
    crate::dlg::set(false);
}

/// Reveal Codes on in the note: the other document comes up with it on,
/// as the screen showed it.
#[test]
fn reveal_codes_of_the_note_go_with_the_switch() {
    let mut wp = new_wp(false);
    keys(&mut wp, "one");
    new_footnote(&mut wp);
    f(&mut wp, F::RevealCodes);
    assert!(wp.ed_ref().reveal);
    f(&mut wp, F::Switch);
    assert_eq!(wp.cur, 1);
    assert!(wp.ed_ref().reveal);
}

/// Go to a link's document (6.2 hypertext) or Return from Jump into a
/// document whose note waits: refused, nothing done in the note.
#[test]
fn a_jump_into_a_document_whose_note_waits_is_refused() {
    let dir = scratch("jump");
    let (p0, p1) = (dir.join("zero.txt"), dir.join("one.txt"));
    std::fs::write(&p0, "zero").unwrap();
    std::fs::write(&p1, "one").unwrap();
    let mut wp = new_wp(true);
    keys(&mut wp, "zero");
    wp.ed().path = Some(p0.clone());
    wp.docs[1].path = Some(p1.clone());
    // a jump from Doc 1 into Doc 2 (Return from Jump goes back to Doc 1)
    crate::hyper62::follow(&mut wp, &format!("doc:{}", p1.display()));
    assert_eq!(wp.cur, 1);
    assert!(wp.switch_to(0));
    new_footnote(&mut wp);
    keys(&mut wp, "n");
    f(&mut wp, F::Switch);
    assert_eq!(wp.cur, 1);
    wp.message = None;
    crate::hyper62::back(&mut wp);
    assert_eq!(wp.cur, 1);
    assert_eq!(wp.message.as_deref(), Some(SUB_EDITOR_OPEN));
    wp.message = None;
    crate::hyper62::follow(&mut wp, &format!("doc:{}#mark", p0.display()));
    assert_eq!(wp.cur, 1);
    assert_eq!(wp.message.as_deref(), Some(SUB_EDITOR_OPEN));
    f(&mut wp, F::Switch);
    f(&mut wp, F::Exit);
    assert_eq!(notes(&wp, 0), ["n"]);
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// A 6.x macro started in a note: SwitchKey goes to the other document
/// and back into the note; what it types lands in each.
#[test]
fn a_macro_switches_from_a_note_and_back() {
    let mut wp = new_wp(true);
    keys(&mut wp, "one");
    new_footnote(&mut wp);
    crate::mac6_tests::start(&mut wp, "SwitchKey Type(\"a\") SwitchKey Type(\"b\")");
    crate::mac6_tests::pump(&mut wp);
    assert!(wp.cur == 0 && wp.in_sub_editor(), "{}", screen(&wp));
    assert_eq!(body(&wp, 1), "a");
    f(&mut wp, F::Exit);
    assert_eq!(notes(&wp, 0), ["b"]);
    assert_eq!(body(&wp, 0), "one");
    crate::dlg::set(false);
}

/// The timed copies (autosave, backup, crash recovery) whatever is open
/// on a footnote or header: Setup's Initial Codes, an envelope's address
/// or the macro editor in it (no part of the document), a style's codes
/// in it (6.2), a note waiting in another document.  The copies are of
/// the document's own text with its styles, summary, initial codes and
/// password, never of the note's text or of an editor apart.
#[test]
fn timed_copies_keep_the_document_whatever_is_open_on_a_note() {
    use crate::doc::StyleDef;
    let dir = scratch("stacked");
    let ago = || std::time::Instant::now().checked_sub(std::time::Duration::from_secs(3600));
    for case in 0..5 {
        let boxes = case == 3;
        let mut wp = new_wp(boxes);
        wp.settings.backup_dir = Some(dir.join(format!("bk{case}")));
        wp.settings.backup_minutes = 1;
        wp.settings.autosave_minutes = 1;
        keys(&mut wp, "doc one");
        {
            let d = &mut wp.ed().doc;
            d.styles.push(StyleDef { name: "Mine".into(), ..Default::default() });
            d.summary.author = "Maria".into();
            d.initial_codes = vec![El::Code(Code::CenterPage)];
            d.password = Some("pw".into());
        }
        let p = dir.join(format!("d{case}.docx"));
        wp.do_save(&p);
        keys(&mut wp, "!");
        match case {
            // a footnote, Setup's Initial Codes in it
            0 => {
                new_footnote(&mut wp);
                keys(&mut wp, "note");
                crate::setup::edit_initial_codes(&mut wp);
                wp.ed().insert_code(Code::CenterPage);
            }
            // a footnote, an envelope's address in it
            1 => {
                new_footnote(&mut wp);
                keys(&mut wp, "note");
                crate::subedit::open(&mut wp, "Envelope: Mailing Address", vec![], false, |_, _| {});
                keys(&mut wp, "addr");
            }
            // a header, the macro editor in it
            2 => {
                crate::subedit::open(&mut wp, "Header A", vec![], false, |_, _| {});
                keys(&mut wp, "head");
                crate::subedit::open(&mut wp, "Macro (Ctrl-PgUp lists the commands)", vec![], false, |_, _| {});
                keys(&mut wp, "mac");
            }
            // 6.2: a style's codes in a footnote (a style made there is the document's)
            3 => {
                new_footnote(&mut wp);
                keys(&mut wp, "note");
                crate::subedit::open_kind(&mut wp, "Style", crate::subedit::SubKind::Style, vec![], false, |_, _| {});
                wp.ed().doc.styles.push(StyleDef { name: "Made".into(), ..Default::default() });
                keys(&mut wp, "codes");
            }
            // a footnote waiting in document 1, document 2 in front
            _ => {
                new_footnote(&mut wp);
                keys(&mut wp, "note");
                f(&mut wp, F::Switch);
                assert_eq!(wp.cur, 1);
                keys(&mut wp, "two");
            }
        }
        let subs = wp.screens.iter().filter(|s| s.sub_edit().is_some()).count();
        // (the backup first: an autosave leaves the document unchanged, and
        // only a changed one is backed up)
        wp.settings.autosave_minutes = 0;
        if let Some(t) = ago() {
            wp.timers.last_recovery = t;
            wp.last_backup = t;
        }
        wp.maybe_backup();
        wp.settings.autosave_minutes = 1;
        if let Some(t) = ago() {
            wp.timers.last_autosave = t;
        }
        wp.maybe_backup();
        // the stack as it was
        assert_eq!(wp.screens.iter().filter(|s| s.sub_edit().is_some()).count(), subs, "{case}");
        let check = |what: &str, f: &std::path::Path, styles: &[&str]| {
            assert!(crate::fileio::load(f).is_err(), "{case} {what}: saved without its password");
            let d = crate::fileio::load_with_password(f, "pw").unwrap_or_else(|e| panic!("{case} {what}: {e}"));
            assert_eq!(letters(&d.els), "doc one!", "{case} {what}");
            assert_eq!(d.styles.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), styles, "{case} {what}");
            assert_eq!(d.summary.author, "Maria", "{case} {what}");
            assert_eq!(d.initial_codes, vec![El::Code(Code::CenterPage)], "{case} {what}");
        };
        let styles: &[&str] = if case == 3 { &["Mine", "Made"] } else { &["Mine"] };
        check("autosave", &p, styles);
        check("backup", &dir.join(format!("bk{case}")).join("BSW51.BK1.docx"), styles);
        // and the document itself, once all is closed
        if case == 4 {
            f(&mut wp, F::Switch);
        }
        while wp.in_sub_editor() {
            f(&mut wp, F::Exit);
            wp.close_menus();
        }
        assert_eq!(wp.cur, 0, "{case}");
        let d = &wp.ed_ref().doc;
        assert_eq!((letters(&d.els).as_str(), d.password.as_deref(), d.summary.author.as_str()), ("doc one!", Some("pw"), "Maria"), "{case}");
        assert_eq!(d.initial_codes, vec![El::Code(Code::CenterPage)], "{case}");
        assert_eq!(d.styles.len(), styles.len(), "{case}");
        wp.settings.initial_codes.clear();
    }
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The refusal says what to leave: "the footnote or header" in a note or
/// header, "this screen" in Initial Codes, a style's codes, Setup's
/// Initial Codes and a comment (Track Changes on/off, and Switch from a
/// comment).
#[test]
fn the_refusal_fits_the_screen() {
    for boxes in [false, true] {
        let mut wp = new_wp(boxes);
        keys(&mut wp, "one");
        let track = |wp: &mut Wp| {
            wp.message = None;
            crate::track::menu(wp);
            keys(wp, "1");
            let m = wp.message.clone();
            wp.close_menus();
            m
        };
        new_footnote(&mut wp);
        assert_eq!(track(&mut wp).as_deref(), Some(SUB_EDITOR_OPEN), "{boxes} note");
        f(&mut wp, F::Exit);
        crate::subedit::open(&mut wp, "Header A", vec![], false, |_, _| {});
        assert_eq!(track(&mut wp).as_deref(), Some(SUB_EDITOR_OPEN), "{boxes} header");
        f(&mut wp, F::Exit);
        crate::subedit::edit_initial_codes(&mut wp);
        assert_eq!(track(&mut wp).as_deref(), Some(crate::subedit::SCREEN_OPEN), "{boxes} initial codes");
        f(&mut wp, F::Exit);
        crate::setup::edit_initial_codes(&mut wp);
        assert_eq!(track(&mut wp).as_deref(), Some(crate::subedit::SCREEN_OPEN), "{boxes} Setup's initial codes");
        f(&mut wp, F::Exit);
        wp.close_menus();
        crate::subedit::open(&mut wp, "Style", vec![], true, |_, _| {});
        assert_eq!(track(&mut wp).as_deref(), Some(crate::subedit::SCREEN_OPEN), "{boxes} style");
        f(&mut wp, F::Exit);
        wp.settings.initial_codes.clear();
        assert!(!wp.in_sub_editor());
    }
    crate::dlg::set(false);
}
