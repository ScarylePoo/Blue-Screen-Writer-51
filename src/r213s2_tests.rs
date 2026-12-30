//! Round 2.0.13, helper S2: the Outline box and the menu Outline of the
//! 6.2 interface (issue 62), and the box Date Formats.  Places and
//! effects as measured on the real 6.2 (runs S2o1 to S2v2).

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input, K62_OUTLINE};
use crate::ui::Wp;

fn grid(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn lines(wp: &Wp) -> Vec<String> {
    let g = grid(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).join("\n")
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn six() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp.settings.outline_bar = false;
    wp.settings.german_dates = false;
    wp
}

/// At its end a test leaves the usual settings and the 5.1 interface.
struct Usual;
impl Drop for Usual {
    fn drop(&mut self) {
        let _ = crate::settings::Settings::default().save();
        crate::dlg::set(false);
    }
}

fn has_box(wp: &Wp, x: usize, y: usize, want: &[&str]) {
    let l = lines(wp);
    for (k, w) in want.iter().enumerate() {
        let got: String = l[y + k].chars().skip(x).take(w.chars().count()).collect();
        assert_eq!(&got, w, "line {}\n{}", y + k, l.join("\n"));
    }
}

fn cursor(wp: &Wp) -> (usize, usize) {
    grid(wp).cursor.unwrap()
}

/// The cell where the words `w` start on the screen.
fn cell(wp: &Wp, w: &str) -> crate::grid::Cell {
    let g = grid(wp);
    let l = lines(wp);
    let (row, at) = l.iter().enumerate().find_map(|(r, s)| s.find(w).map(|b| (r, s[..b].chars().count()))).unwrap_or_else(|| panic!("no {w}\n{}", l.join("\n")));
    g.cells[row * g.cols + at]
}

fn outl(wp: &mut Wp, k: &str) {
    f(wp, F::Other(K62_OUTLINE));
    keys(wp, k);
}

/// The document in Reveal Codes' words.
fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

/// The text lines of the document window.
fn text(wp: &Wp) -> Vec<String> {
    lines(wp)[wp.doc_top()..wp.doc_top() + wp.doc_rows()].iter().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect()
}

/// The outline of the runs on the real 6.2: 1. One, body text, a. SubA,
/// b. SubB, i. Deep, 2. Two, typed the same way.
fn sample() -> Wp {
    let mut wp = six();
    outl(&mut wp, "1");
    f(&mut wp, F::Enter);
    keys(&mut wp, "One");
    f(&mut wp, F::Enter);
    crate::outline::toggle_item(&mut wp);
    keys(&mut wp, "body one");
    f(&mut wp, F::Enter);
    crate::outline::toggle_item(&mut wp);
    f(&mut wp, F::Tab);
    keys(&mut wp, "SubA");
    f(&mut wp, F::Enter);
    keys(&mut wp, "SubB");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Tab);
    keys(&mut wp, "Deep");
    f(&mut wp, F::Enter);
    f(&mut wp, F::MarRel);
    f(&mut wp, F::MarRel);
    keys(&mut wp, "Two");
    wp
}

const SAMPLE: [&str; 6] = ["1. One", "body one", "a. SubA", "b. SubB", "i. Deep", "2. Two"];

/// The cursor in front of the text `s`.
fn go(wp: &mut Wp, s: &str) {
    let t: Vec<El> = s.chars().map(El::Ch).collect();
    let k = wp.ed_ref().find(&t, 0, true, false).unwrap_or_else(|| panic!("{s} not in {}", codes(wp)));
    wp.ed().cursor = k;
    wp.after_edit();
    assert_eq!(wp.ed_ref().doc.els[wp.ed_ref().cursor], t[0], "{s}");
}

#[test]
fn the_outline_box_is_laid_out_as_in_6_2() {
    let mut wp = six();
    outl(&mut wp, "");
    has_box(&wp, 3, 3, &[
        "╔═══════════════════════════════ Outline ══════════════════════════════╗",
        "║                                                                      ║",
        "║ ┌─Outline Options──────────────────────┐ ┌─9. Hide/Show────────────┐ ║",
        "║ │ 1. Begin New Outline...              │ │    - Hide Family        │ ║",
        "║ │ 2. Insert Outline Level (1-8):  1    │ │    + Show Family        │ ║",
        "║ │ 3. Outline Style...     Paragraph    │ │    Show Levels          │ ║",
        "║ │ 4. Set Paragraph Number:  1          │ │    Hide Outline         │ ║",
        "║ │ 5. End Outline                       │ │    Hide Body Text       │ ║",
        "║ └──────────────────────────────────────┘ └─────────────────────────┘ ║",
        "║ ┌─6. Adjust Levels─────────────────────┐ ┌─M. Move/Copy────────────┐ ║",
        "║ │    Next Level (Tab)                  │ │    Move Family          │ ║",
        "║ │    Previous Level (Shft+Tab)         │ │    Copy Family          │ ║",
        "║ │    Change to Body Text (Ctrl+T)      │ │    Cut Family           │ ║",
        "║ │    Change to Outline Level (Ctrl+T)  │ │    Paste                │ ║",
        "║ └──────────────────────────────────────┘ └─────────────────────────┘ ║",
        "║   7. [ ] Display Outline Bar                                         ║",
        "║   8. [ ] Edit in Outline Mode (Ctrl+O)              OK      Cancel   ║",
        "╚══════════════════════════════════════════════════════════════════════╝",
    ]);
    // no item here: Change to Body Text is dim; the letters 6.2 marks
    assert_eq!(cell(&wp, "Change to Body").fg, crate::dlg::resolve(crate::dlg::dim().fg));
    assert_ne!(cell(&wp, "Change to Outline").fg, crate::dlg::resolve(crate::dlg::dim().fg));
    for w in ["Begin New", "Insert Out", "Outline Style...", "Set Par", "End Out", "Adjust", "Display", "t in Outline Mode", "Hide/Show", "Move/Copy", "M. Move"] {
        assert_eq!(cell(&wp, w).fg, crate::dlg::MN.fg, "{w}");
    }
    assert_eq!(cell(&wp, "Next Level").fg, crate::dlg::BOX.fg);
    assert_eq!(cursor(&wp), (55, 19));
    // Tab: Cancel, the choices, the two groups on the right, OK (the cursor as measured)
    for at in [(65, 19), (10, 6), (39, 7), (10, 8), (33, 9), (10, 10), (10, 12), (10, 18), (10, 19), (51 - 3, 5), (51 - 3, 12)] {
        f(&mut wp, F::Tab);
        let (x, y) = cursor(&wp);
        // (the real cursor stands on the text of a check box and of a group's title)
        assert_eq!(y, at.1, "{at:?}");
        if ![5, 12, 18, 19].contains(&y) || at.0 == 65 {
            assert_eq!(x, at.0, "{at:?}");
        }
    }
    f(&mut wp, F::Tab);
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens() && wp.ed_ref().doc.is_empty());
    crate::dlg::set(false);
}

#[test]
fn groups_open_in_place_and_fields_are_typed_in_place() {
    let mut wp = six();
    outl(&mut wp, "6");
    has_box(&wp, 5, 5, &["┌─Outline Options──────────────────────┐ ┌────Hide/Show────────────┐", "│    Begin New Outline...              │ │    - Hide Family        │"]);
    has_box(&wp, 5, 12, &[
        "┌────Adjust Levels─────────────────────┐ ┌────Move/Copy────────────┐",
        "│ 1. Next Level (Tab)                  │ │    Move Family          │",
        "│ 2. Previous Level (Shft+Tab)         │ │    Copy Family          │",
        "│ 3. Change to Body Text (Ctrl+T)      │ │    Cut Family           │",
        "│ 4. Change to Outline Level (Ctrl+T)  │ │    Paste                │",
    ]);
    assert_eq!(cursor(&wp), (10, 13));
    // the dim entry is passed over and does nothing
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    assert_eq!(cursor(&wp), (10, 16));
    keys(&mut wp, "3");
    assert!(wp.has_screens() && wp.ed_ref().doc.is_empty());
    // Esc closes the whole box
    f(&mut wp, F::Esc);
    assert!(!wp.has_screens());
    // 4: the frame of the field
    outl(&mut wp, "4");
    has_box(&wp, 5, 8, &["│    Outline Style...     P┌──────────┐│", "│    Set Paragraph Number: │1         ││", "│    End Outline           └──────────┘│"]);
    f(&mut wp, F::Esc);
    // Show Levels: the list, its focus on Cancel; Esc goes back to the box
    outl(&mut wp, "9s");
    has_box(&wp, 48, 8, &["╔═ Show ═╗", "║        ║", "║ 1      ║", "║ 2      ║"]);
    assert_eq!(cursor(&wp), (50, 20));
    has_box(&wp, 48, 17, &["║ 8      ║", "║ All    ║", "║        ║", "║ Cancel ║", "╚════════╝"]);
    has_box(&wp, 3, 3, &["┌─────────────────────────────── Outline ──────────────────────────────┐"]);
    f(&mut wp, F::Esc);
    assert!(wp.has_screens() && !screen(&wp).contains(" Show ═") && screen(&wp).contains("9. Hide/Show"));
    // Block on: Move/Copy works on paragraphs
    f(&mut wp, F::Esc);
    keys(&mut wp, "abc");
    f(&mut wp, F::Block);
    f(&mut wp, F::Left);
    outl(&mut wp, "");
    for w in ["Move Paragraph", "Copy Paragraph", "Cut Paragraph"] {
        assert!(screen(&wp).contains(w));
    }
    crate::dlg::set(false);
}

#[test]
fn an_outline_is_written_as_in_6_2() {
    let mut wp = sample();
    assert_eq!(text(&wp)[..6], SAMPLE, "{}", codes(&wp));
    // on an item: Change to Outline Level is dim, the level is its own
    go(&mut wp, "SubB");
    outl(&mut wp, "");
    assert!(screen(&wp).contains("(1-8):  2 "));
    assert_eq!(cell(&wp, "Change to Outline").fg, crate::dlg::resolve(crate::dlg::dim().fg));
    f(&mut wp, F::Cancel);
    // Next Level and Previous Level: this item alone, not its family
    go(&mut wp, "One");
    outl(&mut wp, "61");
    assert!(!wp.has_screens());
    assert_eq!(text(&wp)[..6], ["a. One", "body one", "b. SubA", "c. SubB", "i. Deep", "1. Two"]);
    outl(&mut wp, "6p");
    assert_eq!(text(&wp)[..6], SAMPLE);
    outl(&mut wp, "6p");
    assert_eq!(text(&wp)[..6], SAMPLE, "on level 1 already");
    // body text behind SubB: an item on its level; Next Level, one below
    go(&mut wp, "SubB");
    f(&mut wp, F::End);
    f(&mut wp, F::Enter);
    crate::outline::toggle_item(&mut wp);
    keys(&mut wp, "body b");
    let body = codes(&wp);
    assert_eq!(text(&wp)[4], "body b");
    outl(&mut wp, "64");
    assert_eq!(text(&wp)[4], "c. body b");
    outl(&mut wp, "63");
    assert_eq!(codes(&wp), body);
    outl(&mut wp, "6n");
    assert_eq!(text(&wp)[4..6], ["i. body b", "ii. Deep"]);
    // Insert Outline Level: the digit acts at once, Enter goes on there
    outl(&mut wp, "24");
    assert!(!wp.has_screens());
    assert_eq!(text(&wp)[4], "(1) body b");
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp)[5], "(2)");
    // Undo takes one step back
    f(&mut wp, F::CtrlLetter('Z'));
    crate::dlg::set(false);
}

#[test]
fn insert_outline_level_starts_an_outline() {
    let mut wp = six();
    outl(&mut wp, "23");
    assert_eq!(text(&wp), ["i."]);
    keys(&mut wp, "abc");
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp), ["i. abc", "ii."]);
    // body text behind it, Enter there: no number
    crate::outline::toggle_item(&mut wp);
    keys(&mut wp, "x");
    f(&mut wp, F::Enter);
    keys(&mut wp, "y");
    assert_eq!(text(&wp), ["i. abc", "x", "y"]);
    // a block: every paragraph of it
    let n = wp.ed_ref().doc.els.len();
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = n;
    outl(&mut wp, "21");
    assert_eq!(text(&wp), ["1. abc", "2. x", "3. y"]);
    // 9 is no level
    outl(&mut wp, "29");
    assert!(wp.has_screens());
    f(&mut wp, F::Cancel);
    crate::dlg::set(false);
}

#[test]
fn begin_end_style_and_number() {
    // text in front of the cursor keeps its line
    let mut wp = six();
    keys(&mut wp, "Middle");
    go(&mut wp, "le");
    outl(&mut wp, "1");
    assert!(screen(&wp).contains("═ Outline Style List ═"));
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp), ["Midd", "1. le"]);
    // End Outline there: on a line of its own
    outl(&mut wp, "5");
    assert_eq!(text(&wp), ["Midd", "1.", "le"]);
    assert!(codes(&wp).contains("[HRt][Outline Off]le"), "{}", codes(&wp));
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp), ["Midd", "1.", "le"], "Enter makes no number any more");
    // the style of the whole outline, from an item in its middle
    let mut wp = sample();
    go(&mut wp, "SubA");
    outl(&mut wp, "3");
    f(&mut wp, F::Up);
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp)[..6], ["I. One", "body one", "A. SubA", "B. SubB", "1. Deep", "II. Two"], "{}", codes(&wp));
    outl(&mut wp, "");
    assert!(screen(&wp).contains("3. Outline Style...     Outline  "));
    f(&mut wp, F::Cancel);
    // a new outline in front of an item: a line of its own, what follows goes on in it
    outl(&mut wp, "1");
    // (Legal: above it Legal 2, as in the list of the real 6.2)
    for _ in 0..3 {
        f(&mut wp, F::Up);
    }
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp)[..7], ["I. One", "body one", "1", "1.1 SubA", "1.2 SubB", "1.2.1 Deep", "2 Two"], "{}", codes(&wp));
    // Set Paragraph Number: the first level goes on from 5, the others start again
    let mut wp = sample();
    go(&mut wp, "SubB");
    outl(&mut wp, "45");
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens());
    assert_eq!(text(&wp)[..6], ["1. One", "body one", "a. SubA", "a. SubB", "i. Deep", "5. Two"], "{}", codes(&wp));
    go(&mut wp, "Two");
    outl(&mut wp, "47");
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp)[5], "7. Two");
    // the same place again: one code, not two
    let n = wp.ed_ref().doc.els.len();
    outl(&mut wp, "49");
    f(&mut wp, F::Enter);
    assert_eq!((text(&wp)[5].as_str(), wp.ed_ref().doc.els.len()), ("9. Two", n));
    // nothing that is no number
    outl(&mut wp, "4");
    f(&mut wp, F::Backspace);
    f(&mut wp, F::Enter);
    assert!(wp.has_screens() && wp.message.as_deref() == Some("ERROR: Invalid entry"));
    crate::dlg::set(false);
}

#[test]
fn hide_and_show_in_the_box() {
    let mut wp = sample();
    let whole = codes(&wp);
    outl(&mut wp, "9s1");
    assert!(!wp.has_screens());
    assert_eq!(text(&wp)[..3], ["1. One", "body one", "2. Two"]);
    outl(&mut wp, "9sa");
    assert_eq!(text(&wp)[..6], SAMPLE);
    // Hide Outline: the body text alone; Body Text too: nothing; the label changes
    outl(&mut wp, "9o");
    assert_eq!(text(&wp)[0], "body one");
    assert!(!screen(&wp).contains("SubA") && !screen(&wp).contains("Two"));
    outl(&mut wp, "9b");
    assert!(!screen(&wp).contains("body one"));
    outl(&mut wp, "");
    assert!(screen(&wp).contains("Show Body Text"));
    keys(&mut wp, "95");
    assert_eq!(text(&wp)[0], "body one");
    // All: the items and the body text, too
    outl(&mut wp, "9b");
    outl(&mut wp, "9sa");
    assert_eq!(text(&wp)[..6], SAMPLE);
    assert_eq!(codes(&wp), whole, "nothing left the document");
    // Hide Family and Show Family; outside an outline the box stays
    go(&mut wp, "One");
    outl(&mut wp, "9-");
    assert!(!screen(&wp).contains("SubA"));
    outl(&mut wp, "9+");
    assert_eq!((text(&wp)[..6].join("|"), codes(&wp)), (SAMPLE.join("|"), whole));
    let mut wp = six();
    outl(&mut wp, "91");
    assert!(wp.has_screens() && wp.message.as_deref() == Some("ERROR: Not positioned in an outline family"));
    f(&mut wp, F::Cancel);
    crate::dlg::set(false);
}

#[test]
fn move_and_copy_a_family_wait_for_enter() {
    let mut wp = sample();
    go(&mut wp, "One");
    outl(&mut wp, "mc");
    assert!(!wp.has_screens() && screen(&wp).contains("press Enter to retrieve"));
    go(&mut wp, "Two");
    let k = wp.ed_ref().doc.els[..wp.ed_ref().cursor].iter().rposition(|e| *e == El::Code(Code::HRt)).unwrap() + 1;
    wp.ed().cursor = k;
    f(&mut wp, F::Enter);
    let t = text(&wp);
    assert_eq!(t.iter().filter(|l| l.contains("SubA")).count(), 2, "{t:?}");
    assert!(t.iter().any(|l| l == "3. Two") && t.iter().any(|l| l == "2. One"), "{t:?}");
    // Move: it is gone until Enter
    let mut wp = sample();
    go(&mut wp, "One");
    outl(&mut wp, "mm");
    assert_eq!(text(&wp)[0], "1. Two");
    assert!(codes(&wp).starts_with("[Outline On][Par Num Def]"), "{}", codes(&wp));
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp).iter().filter(|l| l.contains("SubA")).count(), 1);
    // no family: the box stays
    let mut wp = six();
    outl(&mut wp, "m1");
    assert!(wp.has_screens() && wp.message.as_deref() == Some("ERROR: Not positioned in an outline family"));
    crate::dlg::set(false);
}

#[test]
fn the_bar_and_outline_edit_from_the_box() {
    let _usual = Usual;
    let mut wp = sample();
    outl(&mut wp, "7");
    assert!(wp.settings.outline_bar && !wp.has_screens());
    outl(&mut wp, "");
    assert!(screen(&wp).contains("7. [X] Display Outline Bar"));
    keys(&mut wp, "8");
    assert!(wp.has_screens() && screen(&wp).contains("Outline Edit:"), "{}", screen(&wp));
    // Ctrl-F5 there: the box over it, 8 checked, and 8 ends Outline Edit
    outl(&mut wp, "");
    assert!(screen(&wp).contains("8. [X] Edit in Outline Mode"), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    assert!(wp.has_screens());
    outl(&mut wp, "8");
    assert!(!wp.has_screens());
    outl(&mut wp, "7");
    assert!(!wp.settings.outline_bar);
}

#[test]
fn the_menu_outline_has_the_choices_of_6_2() {
    let mut wp = sample();
    let menu = |wp: &mut Wp, k: &str| {
        crate::menubar::open(wp, None);
        keys(wp, "to");
        keys(wp, k);
    };
    menu(&mut wp, "");
    let s = screen(&wp);
    let mut from = 0;
    for w in ["Outline Options...", "Begin New Outline...", "Outline Style...", "End Outline", "Next Level", "Previous Level", "Change to Body Text", "Hide Family", "Show Family", "Hide Body Text", "Move Family", "Copy Family", "Cut Family", "Paste"] {
        from += s[from..].find(w).unwrap_or_else(|| panic!("no {w} in its place\n{s}")) + w.len();
    }
    for w in ["Delete Family", "Paragraph Number", "Edit Outline"] {
        assert!(!s.contains(w), "{w}\n{s}");
    }
    f(&mut wp, F::Exit);
    // each does what the box does
    go(&mut wp, "SubA");
    menu(&mut wp, "n");
    assert_eq!(text(&wp)[2], "i. SubA");
    menu(&mut wp, "p");
    menu(&mut wp, "c");
    assert_eq!(text(&wp)[2], "SubA");
    menu(&mut wp, "");
    assert!(screen(&wp).contains("Change to Outline Level"));
    f(&mut wp, F::Exit);
    menu(&mut wp, "t");
    assert!(!screen(&wp).contains("body one"));
    menu(&mut wp, "");
    assert!(screen(&wp).contains("Show Body Text"));
    f(&mut wp, F::Exit);
    menu(&mut wp, "l");
    assert!(screen(&wp).contains("═ Outline ═"));
    f(&mut wp, F::Cancel);
    menu(&mut wp, "b");
    assert!(screen(&wp).contains("═ Outline Style List ═"));
    f(&mut wp, F::Cancel);
    menu(&mut wp, "e");
    assert!(codes(&wp).contains("[Outline Off]"));
    crate::dlg::set(false);
}

/// The 5.1 interface: Enter, Ctrl-T and the menu of Shift-F5, 4 as before.
#[test]
fn the_5_1_outline_is_untouched() {
    let _ = six();
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("1 On; 2 Off; 3 Move Family"), "{}", screen(&wp));
    keys(&mut wp, "1");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Tab);
    f(&mut wp, F::Indent);
    keys(&mut wp, "x");
    f(&mut wp, F::Enter);
    assert!(codes(&wp).ends_with("x[HRt][Par Num:Auto]"), "{}", codes(&wp));
}

#[test]
fn a_small_screen_draws_the_boxes() {
    for (c, r) in [(80, 25), (72, 18), (60, 14), (40, 10), (20, 6), (9, 3), (1, 1)] {
        for k in ["", "2", "4", "6", "9", "9s", "m"] {
            let mut wp = six();
            outl(&mut wp, k);
            wp.resize(c, r);
            let mut g = Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
        }
        let mut wp = six();
        f(&mut wp, F::DateOutline);
        keys(&mut wp, "3");
        wp.resize(c, r);
        let mut g = Grid::new(c, r, wp.theme.normal);
        wp.draw(&mut g);
    }
    crate::dlg::set(false);
}

#[test]
fn the_box_date_formats() {
    let _usual = Usual;
    let mut wp = six();
    wp.settings.date_format = "3 1, 4".into();
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "3");
    let row = |k: char, on: bool, f: &str| format!("║ {:<60}║", format!("{k}. ({}) {}", if on { '■' } else { ' ' }, crate::menus::format_date(f, false)));
    has_box(&wp, 8, 2, &[
        "╔═══════════════════════ Date Formats ════════════════════════╗",
        "║                                                             ║",
        &format!("║ {:<60}║", format!("Current Format:  {}", crate::menus::format_date("3 1, 4", false))),
        "║                                                             ║",
        &row('1', true, "3 1, 4"),
        &row('2', false, "2/1/5"),
        &row('3', false, "%3 1, 4"),
        &row('4', false, "1 3 4"),
        &row('5', false, "6, 3 1, 4"),
    ]);
    has_box(&wp, 8, 19, &["║   Edit...                                  OK      Cancel   ║", "╚═════════════════════════════════════════════════════════════╝"]);
    for w in ["6. ( ) ", "7. ( ) ", "8. ( ) ", "9. ( ) ", "A. ( ) ", "B. ( ) ", "C. ( ) "] {
        assert!(screen(&wp).contains(w));
    }
    // a number chooses, the box stays; Cancel puts back
    keys(&mut wp, "7");
    assert!(screen(&wp).contains("7. (■)") && wp.date_format() == "%1%35");
    f(&mut wp, F::Cancel);
    assert_eq!(wp.date_format(), "3 1, 4");
    assert!(screen(&wp).contains("═ Date ═"));
    // OK keeps; C is the time with seconds
    keys(&mut wp, "3c");
    assert!(screen(&wp).contains("C. (■)") && wp.date_format() == "%7:%9:%s", "{}", screen(&wp));
    keys(&mut wp, "9");
    f(&mut wp, F::Enter);
    assert_eq!(wp.date_format(), "4-%2-%1");
    assert!(screen(&wp).contains("═ Date ═"));
    // Edit: a format of one's own, none of the twelve is marked then
    keys(&mut wp, "3e");
    f(&mut wp, F::Home);
    f(&mut wp, F::DelEol);
    keys(&mut wp, "1.2.4 (6)");
    f(&mut wp, F::Enter);
    assert_eq!(wp.date_format(), "1.2.4 (6)");
    assert!(screen(&wp).contains("═ Date Formats ═") && !screen(&wp).contains("(■)"));
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens());
    // the examples of the real box: 3 January 1998, 7:05:04
    let of = |f: &str| crate::menus::format_date_of(f, false, (1998, 1, 3, 7, 5, 6));
    assert_eq!([of("2/1/5"), of("%3 1, 4"), of("6, 3 1, 4"), of("8:9 0"), of("%1%35"), of("3 1, 4 (8:90)")], ["1/3/98", "Jan 3, 1998", "Saturday, January 3, 1998", "7:05 am", "03Jan98", "January 3, 1998 (7:05am)"]);
}
