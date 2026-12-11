//! The Format boxes of the 6.2 interface as the real 6.2 has them: the
//! Header/Footer/Watermark box, OK and Cancel, the values and controls.

use crate::keys::{Func as F, Input};
use crate::ui::Wp;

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

fn open_at(rows: usize, f: F, k: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, rows);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    keys(&mut wp, "some text");
    wp.input(Input::Func(f));
    keys(&mut wp, k);
    wp
}

fn row_of(s: &str, w: &str) -> usize {
    s.lines().position(|l| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"))
}

fn has_all(s: &str, want: &[&str]) {
    for w in want {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
}

fn click(wp: &mut Wp, label: &str) {
    let s = screen(wp);
    let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
    let col = line[..line.find(label).unwrap()].chars().count();
    wp.mouse(crate::ui::MouseKind::Down, col, row);
}

fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

fn hf(wp: &Wp, which: u8) -> Option<(Occurrence, Vec<El>)> {
    wp.ed_ref().doc.els.iter().find_map(|e| match e {
        El::Code(Code::HeadFoot { which: w, occ, els }) if *w == which => Some((*occ, els.clone())),
        _ => None,
    })
}

use crate::doc::{Code, El, Occurrence};

/// Header/Footer/Watermark as 6.2 has it: one box with the lists Headers,
/// Footers and Watermarks; a list opens in place, numbered.
#[test]
fn header_footer_watermark_box_lists_its_entries() {
    let s = screen(&open_at(25, F::Format, "5"));
    has_all(&s, &["═ Header/Footer/Watermark ═", "1. Headers", "Header A...", "Header B...", "Space Below Header:", "2. Footers", "Footer A...", "Space Above Footer:", "3. Watermarks", "Watermark B...", "OK      Cancel"]);
    assert!(row_of(&s, "1. Headers") + 1 == row_of(&s, "Header A..."), "{s}");
    assert!(!s.contains("B. Space") && !s.contains("Close"), "{s}");
    // 1: the list Headers open, its entries numbered, the other numbers hidden
    let s = screen(&open_at(25, F::Format, "51"));
    has_all(&s, &["1. Header A...", "2. Header B...", "3. Space Below Header:", "    Footers"]);
    assert!(!s.contains("2. Footers") && !s.contains("1. Headers"), "{s}");
    // 1 again: the small box of Header A
    let s = screen(&open_at(25, F::Format, "511"));
    has_all(&s, &["═ Header A ═", "1. (■) All Pages", "2. ( ) Even Pages", "3. ( ) Odd Pages", "Create", "Edit", "Off", "Cancel"]);
    let s = screen(&open_at(25, F::Format, "531"));
    has_all(&s, &["═ Watermark A ═", "(■) All Pages"]);
    crate::dlg::set(false);
}

/// Header A, Even Pages, Create: the header's own screen; F7 there goes
/// back to the text.  Edit takes the header again, Off ends it.
#[test]
fn a_header_is_created_edited_and_ended_from_its_box() {
    let mut wp = open_at(25, F::Format, "5112c");
    keys(&mut wp, "Top");
    wp.input(Input::Func(F::Exit));
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let (occ, els) = hf(&wp, 0).unwrap_or_else(|| panic!("{}", codes(&wp)));
    assert_eq!(occ, Occurrence::Even);
    assert!(crate::ui::els_to_prompt(&els).contains("Top"), "{}", codes(&wp));
    // Edit: its text again, its pages as chosen in the box (the one it has marked)
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "511");
    assert!(screen(&wp).contains("(■) Even Pages"), "{}", screen(&wp));
    keys(&mut wp, "1e");
    keys(&mut wp, "!");
    wp.input(Input::Func(F::Exit));
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let (occ, els) = hf(&wp, 0).unwrap();
    assert_eq!(occ, Occurrence::Every);
    assert!(crate::ui::els_to_prompt(&els).contains("Top!"), "{}", codes(&wp));
    // Off: back in the box; Cancel there takes the Off code back
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "511f");
    let s = screen(&wp);
    assert!(s.contains("═ Header/Footer/Watermark ═") && !s.contains("═ Header A ═"), "{s}");
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { occ: Occurrence::Discontinue, .. }))), "{}", codes(&wp));
    // (Esc closes the list Headers, a second Esc the box)
    wp.input(Input::Func(F::Esc));
    wp.input(Input::Func(F::Esc));
    assert!(!wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { occ: Occurrence::Discontinue, .. }))), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// The space below the header is typed in place; OK keeps it as one step
/// for Undo.
#[test]
fn the_space_below_the_header_is_typed_in_place() {
    let mut wp = open_at(25, F::Format, "513");
    keys(&mut wp, "0.5");
    assert!(screen(&wp).contains("Space Below Header:   0.5"), "{}", screen(&wp));
    wp.input(Input::Func(F::Enter));
    assert!(codes(&wp).contains("Header Sep:0.5"), "{}", codes(&wp));
    assert!(screen(&wp).contains("═ Header/Footer/Watermark ═"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("Header Sep:0.5"), "{}", codes(&wp));
    wp.ed().undo();
    assert!(!codes(&wp).contains("Header Sep"), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// The Format boxes have OK and Cancel: Cancel (Esc) takes back what was
/// changed in the box, OK keeps it as one step for Undo.
#[test]
fn format_boxes_have_ok_and_cancel() {
    for k in ["1", "2", "3", "4", "6", "7"] {
        let s = screen(&open_at(25, F::Format, k));
        assert!(s.contains("OK      Cancel") && !s.contains("Close"), "{k}:\n{s}");
    }
    // Line Format: Hyphenation and Full, All Lines; Esc: neither is there
    let hy = |wp: &Wp| wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Hyphenation(true))));
    let mut wp = open_at(25, F::Format, "16");
    keys(&mut wp, "25");
    assert!(hy(&wp));
    wp.input(Input::Func(F::Esc));
    assert!(!hy(&wp) && !codes(&wp).contains("Just"), "{}", codes(&wp));
    assert!(screen(&wp).contains("═ Format ═"), "{}", screen(&wp));
    // OK (F7): kept, and one Undo takes both back
    let mut wp = open_at(25, F::Format, "16");
    keys(&mut wp, "25");
    wp.input(Input::Func(F::Exit));
    assert!(hy(&wp) && codes(&wp).contains("Just"), "{}", codes(&wp));
    wp.ed().undo();
    assert!(!hy(&wp) && !codes(&wp).contains("Just"), "{}", codes(&wp));
    // a click on Cancel
    let mut wp = open_at(25, F::Format, "16");
    click(&mut wp, "Cancel");
    assert!(!hy(&wp), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// Line Format as 6.2 has it: no margins (they are in Margin Format), the
/// line spacing `1.0` with a spinner.
#[test]
fn line_spacing_has_a_spinner() {
    let mut wp = open_at(25, F::Format, "1");
    let s = screen(&wp);
    assert!(s.contains("3. Line Spacing:  1.0") && s.contains("▲▼") && !s.contains("Margins"), "{s}");
    // a click on ▲: 1.1
    let line = s.lines().nth(row_of(&s, "▲▼")).unwrap();
    let col = line[..line.find('▲').unwrap()].chars().count();
    wp.mouse(crate::ui::MouseKind::Down, col, row_of(&s, "▲▼"));
    assert!(screen(&wp).contains("Line Spacing:  1.1"), "{}", screen(&wp));
    // typed: Up twice, Down once, Enter: 1.2
    keys(&mut wp, "3");
    wp.input(Input::Func(F::Up));
    wp.input(Input::Func(F::Up));
    wp.input(Input::Func(F::Down));
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.ed_ref().format_state_at(wp.ed_ref().cursor).spacing, 120);
    crate::dlg::set(false);
}

/// Page Format: Page Numbering with its value, Force Page with Odd, Even,
/// New and None, Subdivide Page as a box of its own.
#[test]
fn page_format_values_and_force_page() {
    let s = screen(&open_at(25, F::Format, "3"));
    has_all(&s, &["1. Page Numbering...  None", "( ) Odd      ( ) New", "( ) Even     (■) None", "4. Paper Size/Type...  Standard (Portrait)", "6. Subdivide Page..."]);
    assert!(!s.contains("Type          Standard"), "{s}");
    // F, 1: Odd; then None takes it away
    let mut wp = open_at(25, F::Format, "3f1");
    assert!(codes(&wp).contains("Force:Odd"), "{}", codes(&wp));
    assert!(screen(&wp).contains("(■) Odd"), "{}", screen(&wp));
    keys(&mut wp, "f4");
    assert!(!codes(&wp).contains("Force"), "{}", codes(&wp));
    // Subdivide Page: 2 columns, OK
    let mut wp = open_at(25, F::Format, "36");
    has_all(&screen(&wp), &["═ Subdivide Page ═", "1. Number of Columns:", "2. Number of Rows:", "Off", "OK", "Cancel"]);
    keys(&mut wp, "12");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert_eq!(crate::fmt::state_at(&wp.ed_ref().doc, wp.ed_ref().cursor).subdiv, Some((2, 1)), "{}", codes(&wp));
    assert!(screen(&wp).contains("═ Page Format ═"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// Screen Setup as 6.2 has it: six numbered groups in two columns, what
/// this program lacks dim; Cancel puts the settings back.
#[test]
fn screen_setup_as_in_6_2() {
    let wp = open_at(25, F::Setup, "23");
    let s = screen(&wp);
    has_all(
        &s,
        &[
            "┌─1. Screen Options",
            "[ ] Ribbon (Graphics)",
            "Ribbon (Text)",
            "Button Bar (Text)",
            "Show Graphics  [Always   ↕]",
            "┌─2. Display Characters",
            "┌─3. Display of Merge Codes",
            "(■) Show Full Codes",
            "( ) Hide Codes",
            "┌─4. Window Options",
            "Hor. Scroll Bar (Graphics)",
            "Status Line  [Filename ↕]",
            "Quick Table Lines (Graphics)",
            "┌─5. Reveal Codes",
            "Display Details",
            "┌─6. Zoom",
            "(■) Page Width",
            "OK      Cancel",
        ],
    );
    assert_eq!(row_of(&s, "┌─1. Screen Options"), row_of(&s, "┌─4. Window Options"), "{s}");
    assert!(s.lines().count() <= 25 && s.lines().last().is_some_and(|l| l.contains("Doc 1")), "{s}");
    // 3, 3: Hide Codes; Esc: back to Show Full Codes
    let mut wp = open_at(25, F::Setup, "23");
    keys(&mut wp, "33");
    assert_eq!(wp.settings.merge_display, 2);
    let rib = wp.settings.ribbon;
    keys(&mut wp, "14");
    assert_eq!(wp.settings.ribbon, !rib);
    // (a dim entry does nothing)
    keys(&mut wp, "3");
    assert_eq!(wp.settings.ribbon, !rib);
    // (Esc closes the group, a second Esc the box)
    wp.input(Input::Func(F::Esc));
    wp.input(Input::Func(F::Esc));
    assert_eq!((wp.settings.merge_display, wp.settings.ribbon), (0, rib));
    crate::dlg::set(false);
}

/// Columns/Tables, Notes, Mark and Graphics with the entries of the real
/// boxes; what this program lacks dim.
#[test]
fn boxes_of_choices_have_the_entries_of_6_2() {
    let s = screen(&open_at(25, F::ColumnsTable, ""));
    has_all(&s, &["Create...", "Edit...", "Join", "Split", "Calculate All", "Reformat All Numbers", "OK      Cancel"]);
    // 2, 3 Join outside a table: the message
    let wp = open_at(25, F::ColumnsTable, "23");
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let s = screen(&open_at(25, F::Footnote, ""));
    has_all(&s, &["Edit Style in Document", "Edit Style in Note", "Insert Style in Note", "OK      Cancel"]);
    // Footnote, Edit Style in Document: the style of Footnote Options
    let s = screen(&open_at(25, F::Footnote, "15"));
    assert!(s.contains("Footnote Options") || s.contains("Number in Text"), "{s}");
    let s = screen(&open_at(25, F::MarkText, ""));
    has_all(&s, &["Edit ToA Full Form...", "Cross-Reference Target...", "Both Reference & Target...", "4. Generate... (Tables, Indexes", "OK      Cancel"]);
    assert_eq!(row_of(&s, "ToA Short Form..."), row_of(&s, "Cross-Reference Target..."), "{s}");
    let wp = open_at(25, F::MarkText, "15");
    assert!(screen(&wp).contains("Target Name"), "{}", screen(&wp));
    let s = screen(&open_at(25, F::Graphics, ""));
    has_all(&s, &["4. Fill Styles...", "Retrieve Image... Shft+F10", "Close", "Styles..."]);
    assert!(!s.contains("Cancel"), "{s}");
    let wp = open_at(25, F::Graphics, "4");
    assert!(screen(&wp).contains("Fill Styles"), "{}", screen(&wp));
    let mut wp = open_at(25, F::Graphics, "");
    wp.input(Input::Func(F::Retrieve));
    assert!(wp.has_screens() && !screen(&wp).contains("═ Graphics ═"), "{}", screen(&wp));
    // Window: no Split Screen (the View and Window menus have it)
    let s = screen(&open_at(25, F::Screen, "1"));
    assert!(s.contains("S. Size") && !s.contains("Split Screen"), "{s}");
    crate::dlg::set(false);
}

/// Esc with a group open in place closes only the group (its box stays,
/// with all its numbers); a second Esc closes the box.  As in 6.2.
#[test]
fn esc_closes_an_open_group_first() {
    // a box of choices (Notes)
    let mut wp = open_at(25, F::Footnote, "1");
    assert!(screen(&wp).contains("1. Create") && !screen(&wp).contains("3. Endnote"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    let s = screen(&wp);
    assert!(s.contains("═ Notes ═") && s.contains("1. Footnote") && s.contains("3. Endnote"), "{s}");
    wp.input(Input::Func(F::Cancel));
    assert!(!wp.has_screens(), "{}", screen(&wp));
    // a Format box (Header/Footer/Watermark)
    let mut wp = open_at(25, F::Format, "51");
    wp.input(Input::Func(F::Cancel));
    let s = screen(&wp);
    assert!(s.contains("═ Header/Footer/Watermark ═") && s.contains("1. Headers") && s.contains("2. Footers"), "{s}");
    wp.input(Input::Func(F::Cancel));
    assert!(screen(&wp).contains("═ Format ═"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// A typed letter in an open list of radio buttons of a 6.2 box takes the
/// option whose mnemonic it is (the letter after `~`), else the first
/// whose label starts with it: every list with mnemonics that the Format,
/// Setup and other boxes give to `Edit::Choice`.
#[test]
fn letters_in_radio_lists_take_their_mnemonics() {
    let lists: [&[&str]; 8] = [
        &["~Odd", "~Even", "Ne~w", "~None"],
        &["Left", "Center", "Right", "Full", "Full, ~All Lines"],
        &["~Percentage", "~Margin Width", "Page ~Width", "~Full Page"],
        &["~Filename", "~Nothing"],
        &["Show ~Full Codes", "Show Codes as ~Icons", "~Hide Codes"],
        &["~Newspaper", "Balanced N~ewspaper", "~Parallel", "Parallel with ~Block Protect"],
        &["~Between Columns", "~Outside", "Outside ~and Between"],
        &["Printer Dependent", "Left", "Alternating", "Right"],
    ];
    for l in lists {
        for (k, o) in l.iter().enumerate() {
            if let Some(m) = crate::dlg::mnemonic(o) {
                assert_eq!(crate::menus::choice_by_letter(l, m), Some(k), "{o} in {l:?}");
                assert_eq!(crate::menus::choice_by_letter(l, m.to_ascii_uppercase()), Some(k), "{o} in {l:?}");
            }
        }
    }
    // without a mnemonic: the first letter (as before)
    assert_eq!(crate::menus::choice_by_letter(&["Left", "Center", "Right", "Full", "Full, ~All Lines"], 'f'), Some(3));
    assert_eq!(crate::menus::choice_by_letter(&["Printer Dependent", "Left", "Alternating", "Right"], 'a'), Some(2));
    assert_eq!(crate::menus::choice_by_letter(&["~Odd", "~Even"], 'z'), None);
    // Page Format, F, then O, E, W, N
    let force = |wp: &Wp| wp.ed_ref().doc.els.iter().find_map(|e| match e {
        El::Code(Code::Fmt(crate::fmt::Fmt::Force { odd })) => Some(*odd),
        _ => None,
    });
    let mut wp = open_at(25, F::Format, "3fo");
    assert_eq!(force(&wp), Some(true), "{}", codes(&wp));
    keys(&mut wp, "fe");
    assert_eq!(force(&wp), Some(false), "{}", codes(&wp));
    keys(&mut wp, "fn");
    assert_eq!(force(&wp), None, "{}", codes(&wp));
    assert!(!codes(&wp).contains("HPg"), "{}", codes(&wp));
    keys(&mut wp, "fw");
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::HPg))), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// The 5.1 interface keeps its way: a letter takes the first option that
/// starts with it.
#[test]
fn letters_in_51_lists_are_as_before() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    keys(&mut wp, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "2");
    keys(&mut wp, "2o");
    assert!(codes(&wp).contains("Force:Odd"), "{}", codes(&wp));
}

/// With the cursor before the codes at the top of the page (Home, Home,
/// Home, Up), Page Format sees what they set: None takes [Force:Odd]
/// away, Subdivide Page shows its numbers and Off takes them away, Center
/// Pages shows Yes and No takes it away.
#[test]
fn page_format_sees_the_codes_after_the_cursor() {
    use crate::fmt::Fmt;
    let mut wp = open_at(25, F::Format, "3f1");
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("Force:Odd"), "{}", codes(&wp));
    let at_top = |wp: &mut Wp, els: &[El]| {
        let e = wp.ed();
        for (k, el) in els.iter().enumerate() {
            e.doc.els.insert(k, el.clone());
        }
        e.cursor = 0;
        e.dirty();
        e.relayout();
    };
    // (the Force code first)
    let i = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Fmt(Fmt::Force { .. })))).unwrap();
    let c = wp.ed().doc.els.remove(i);
    at_top(&mut wp, &[c]);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("(■) Odd"), "{}", screen(&wp));
    keys(&mut wp, "f4");
    assert!(!codes(&wp).contains("Force"), "{}", codes(&wp));
    wp.input(Input::Func(F::Exit));
    assert!(!codes(&wp).contains("Force"), "{}", codes(&wp));
    // Subdivide Page 2 x 1 after the cursor: shown, Off takes it away
    at_top(&mut wp, &[El::Code(Code::Fmt(Fmt::Subdivide(Some((2, 1)))))]);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "36");
    let s = screen(&wp);
    let line = s.lines().nth(row_of(&s, "Number of Columns:")).unwrap();
    assert!(line.contains(" 2"), "{s}");
    keys(&mut wp, "f");
    wp.input(Input::Func(F::Exit));
    let st = crate::fmt::state_at(&wp.ed_ref().doc, wp.ed_ref().doc.els.len());
    assert_eq!(st.subdiv, None, "{}", codes(&wp));
    // Center Pages on after the cursor: Yes; No takes it away
    wp.ed().cursor = 0;
    at_top(&mut wp, &[El::Code(Code::Fmt(Fmt::CenterPages(true)))]);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("[X] Center Pages") || screen(&wp).contains("Center Pages  Yes"), "{}", screen(&wp));
    keys(&mut wp, "3");
    wp.input(Input::Func(F::Exit));
    let st = crate::fmt::state_at(&wp.ed_ref().doc, wp.ed_ref().doc.els.len());
    assert!(!st.center_pages, "{}", codes(&wp));
    crate::dlg::set(false);
}

/// Document Format, Cancel: the Redline Method and Character, the
/// Display Pitch and the Summary come back, the document is as changed
/// as it was; the Document Initial Codes stay (the real 6.2 keeps them
/// once F7 has closed them).  OK with nothing changed leaves the document
/// unchanged; OK after a change marks it.
#[test]
fn document_format_cancel_takes_back_what_is_outside_the_text() {
    let fresh = || {
        let mut wp = open_at(25, F::Format, "");
        wp.screens.clear();
        wp.ed().modified = false;
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("═ Document Format ═"), "{}", screen(&wp));
        wp
    };
    let mut wp = fresh();
    let before = (wp.ed_ref().doc.opts.clone(), wp.ed_ref().doc.summary.clone());
    keys(&mut wp, "6x");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "52");
    wp.ed().doc.summary.subject = "Maria's notes".into();
    assert_eq!(wp.ed_ref().doc.opts.redline_char, 'x', "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.opts.redline, 1, "{}", screen(&wp));
    wp.input(Input::Func(F::Esc));
    while screen(&wp).contains("═ Document Format ═") {
        wp.input(Input::Func(F::Esc));
    }
    assert_eq!((wp.ed_ref().doc.opts.clone(), wp.ed_ref().doc.summary.clone()), before);
    assert!(!wp.ed_ref().modified);
    // OK with nothing changed: not marked
    let mut wp = fresh();
    wp.input(Input::Func(F::Exit));
    assert!(!wp.ed_ref().modified);
    // OK after a change: kept and marked
    let mut wp = fresh();
    keys(&mut wp, "6x");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert_eq!(wp.ed_ref().doc.opts.redline_char, 'x');
    assert!(wp.ed_ref().modified);
    // Document Initial Codes: F7 there, Cancel in the box: they stay
    let mut wp = fresh();
    keys(&mut wp, "1");
    wp.ed().insert_code(Code::Fmt(crate::fmt::Fmt::CenterPages(true)));
    wp.input(Input::Func(F::Exit));
    assert!(screen(&wp).contains("═ Document Format ═"), "{}", screen(&wp));
    wp.input(Input::Func(F::Esc));
    assert_eq!(wp.ed_ref().doc.initial_codes.len(), 1, "{}", screen(&wp));
    assert!(wp.ed_ref().modified);
    crate::dlg::set(false);
}

/// Cancel puts Undo and Redo back as they were (nothing new to Redo, the
/// next Undo is the one before the box); OK is exactly one step.
#[test]
fn cancel_and_ok_keep_undo_as_it_was() {
    let mut plain = open_at(25, F::Format, "");
    plain.screens.clear();
    plain.ed().undo();
    let mut wp = open_at(25, F::Format, "16");
    keys(&mut wp, "25");
    wp.input(Input::Func(F::Esc));
    assert!(!wp.ed().redo(), "{}", codes(&wp));
    wp.ed().undo();
    assert_eq!(wp.ed_ref().doc.els, plain.ed_ref().doc.els);
    // OK: one Undo takes both back, one Redo brings both again
    let mut wp = open_at(25, F::Format, "16");
    keys(&mut wp, "25");
    wp.input(Input::Func(F::Exit));
    let after = wp.ed_ref().doc.els.clone();
    wp.ed().undo();
    assert!(!codes(&wp).contains("Just") && !codes(&wp).contains("Hyph"), "{}", codes(&wp));
    assert!(wp.ed().redo());
    assert_eq!(wp.ed_ref().doc.els, after);
    crate::dlg::set(false);
}

/// Header A that exists, Create again (Enter: Create has the focus, as in
/// the real 6.2, run f3hdr): with Auto Code Placement the new header
/// takes the place of the old one in the paragraph, as the real 6.2
/// does, and one Undo brings the old one back with its text.  Off does
/// the same with an Off code.  The box the header was opened from is
/// closed by F7 in the header: what it had saved is never applied later.
#[test]
fn a_new_header_over_an_old_one_is_one_undo_away() {
    let mut wp = open_at(25, F::Format, "511c");
    crate::compat::set(&mut wp.settings, "codes", true);
    crate::compat::load(&wp.settings);
    keys(&mut wp, "Old");
    wp.input(Input::Func(F::Exit));
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "511");
    let s = screen(&wp);
    let line = s.lines().nth(row_of(&s, "Create")).unwrap();
    assert!(line.contains("Create"), "{s}");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "New");
    wp.input(Input::Func(F::Exit));
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let heads: Vec<_> = wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::HeadFoot { which: 0, .. }))).cloned().collect();
    assert_eq!(heads.len(), 1, "{}", codes(&wp));
    assert!(crate::ui::els_to_prompt(&hf(&wp, 0).unwrap().1).contains("New"), "{}", codes(&wp));
    // more typing, then Undo twice: the typing, then the old header
    keys(&mut wp, " more");
    wp.ed().undo();
    assert!(crate::ui::els_to_prompt(&hf(&wp, 0).unwrap().1).contains("New"), "{}", codes(&wp));
    wp.ed().undo();
    assert!(crate::ui::els_to_prompt(&hf(&wp, 0).unwrap().1).contains("Old"), "{}", codes(&wp));
    // a box opened and cancelled afterwards does not touch the header
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "1");
    wp.input(Input::Func(F::Esc));
    assert!(crate::ui::els_to_prompt(&hf(&wp, 0).unwrap().1).contains("Old"), "{}", codes(&wp));
    crate::compat::set(&mut wp.settings, "codes", false);
    crate::compat::load(&wp.settings);
    crate::dlg::set(false);
}

/// Subdivide Page: C and R (the letters its labels show) type the
/// numbers, as 1 and 2 do; a click on a number types it too.
#[test]
fn subdivide_page_letters_and_clicks() {
    let mut wp = open_at(25, F::Format, "36");
    keys(&mut wp, "c3");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "r4");
    wp.input(Input::Func(F::Enter));
    assert!(screen(&wp).contains("═ Subdivide Page ═"), "{}", screen(&wp));
    let s = screen(&wp);
    let line = s.lines().nth(row_of(&s, "Number of Rows:")).unwrap();
    assert!(line.contains(" 4"), "{s}");
    keys(&mut wp, "R");
    keys(&mut wp, "2");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert!(screen(&wp).contains("═ Page Format ═"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    assert_eq!(crate::fmt::state_at(&wp.ed_ref().doc, wp.ed_ref().doc.els.len()).subdiv, Some((3, 2)), "{}", codes(&wp));
    // a click on the number of columns: typed in place
    let mut wp = open_at(25, F::Format, "36");
    let s = screen(&wp);
    let r = row_of(&s, "Number of Columns:");
    let line = s.lines().nth(r).unwrap();
    let col = line.find("▲").map(|b| line[..b].chars().count() - 4).unwrap();
    wp.mouse(crate::ui::MouseKind::Down, col, r);
    keys(&mut wp, "5");
    let s = screen(&wp);
    assert!(s.lines().nth(r).unwrap().contains(" 5"), "{s}");
    crate::dlg::set(false);
}

/// Header A that exists: Create keeps the focus, as in the real 6.2.
#[test]
fn create_has_the_focus_in_the_box_of_an_existing_header() {
    let mut wp = open_at(25, F::Format, "511c");
    keys(&mut wp, "Old");
    wp.input(Input::Func(F::Exit));
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "511");
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let s = screen(&wp);
    let r = row_of(&s, " Create ");
    let line = s.lines().nth(r).unwrap();
    let at = |w: &str| g.cells[r * g.cols + line[..line.find(w).unwrap()].chars().count() + 1].bg;
    assert_eq!(at("Create"), crate::dlg::SEL.bg, "{s}");
    assert_ne!(at("Edit"), crate::dlg::SEL.bg, "{s}");
    crate::dlg::set(false);
}

/// Page Format, D. Delay Codes: the codes typed on their own screen and
/// F7 there are kept whatever is pressed afterwards (the box they were
/// opened from does not take them back later).
#[test]
fn delay_codes_from_page_format_are_kept() {
    let mut wp = open_at(25, F::Format, "3d");
    wp.input(Input::Func(F::Enter));
    wp.ed().insert_code(Code::Fmt(crate::fmt::Fmt::CenterPages(true)));
    wp.input(Input::Func(F::Exit));
    let delay = |wp: &Wp| wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::Delay(..)))));
    assert!(delay(&wp), "{}\n{}", codes(&wp), screen(&wp));
    for _ in 0..4 {
        wp.input(Input::Func(F::Esc));
    }
    assert!(delay(&wp), "{}\n{}", codes(&wp), screen(&wp));
    wp.ed().undo();
    assert!(!delay(&wp), "{}", codes(&wp));
    crate::dlg::set(false);
}
