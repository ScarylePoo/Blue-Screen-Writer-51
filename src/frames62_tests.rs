//! The 6.2 boxes with their groups in titled frames, side by side where
//! the real 6.2 sets them so (issue 14).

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

/// The box stands whole on the screen: its top and bottom lines are there.
fn whole(s: &str, rows: usize) {
    assert!(s.lines().count() <= rows, "{s}");
    let top = s.lines().position(|l| l.contains('╔')).unwrap_or_else(|| panic!("{s}"));
    let bottom = s.lines().collect::<Vec<_>>().iter().rposition(|l| l.contains('╚')).unwrap_or_else(|| panic!("{s}"));
    assert!(top < bottom && bottom < rows, "{s}");
}

fn click(wp: &mut Wp, label: &str) {
    let s = screen(wp);
    let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
    let col = line[..line.find(label).unwrap()].chars().count() + 1;
    wp.mouse(crate::ui::MouseKind::Down, col, row);
}

/// Issue #14: Line Format as in 6.2: Justification and Line Height as
/// framed radio buttons beside the frame Hyphenation.
#[test]
fn line_format_has_its_groups_side_by_side() {
    for rows in [25, 43] {
        let s = screen(&open_at(rows, F::Format, "1"));
        has_all(&s, &["1. Tab Set", "┌─2. Justification", "( ) Left", "(■) Full", "┌─Hyphenation", "6. Hyphenation", "7. Hyphenation Zone", "┌─8. Line Height", "(■) Auto", "( ) Fixed", "3. Line Spacing", "4. Line Numbering", "5. Paragraph Borders", "Close"]);
        assert_eq!(row_of(&s, "┌─2. Justification"), row_of(&s, "┌─Hyphenation"), "{s}");
        whole(&s, rows);
    }
    // 2: the bar in the radio buttons, on the one marked; Up, Enter: Right
    let mut wp = open_at(25, F::Format, "12");
    wp.input(Input::Func(F::Up));
    wp.input(Input::Func(F::Enter));
    let s = screen(&wp);
    assert!(s.contains("(■) Right") && s.contains("( ) Full"), "{s}");
    assert!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els).contains("Just"), "{}", crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
    // a click on a radio button chooses it
    click(&mut wp, "( ) Center");
    assert!(screen(&wp).contains("(■) Center"), "{}", screen(&wp));
    // a digit in the open radio buttons: 1 Left
    keys(&mut wp, "21");
    assert!(screen(&wp).contains("(■) Left"), "{}", screen(&wp));
    // the focus still goes round the items in their order
    let mut wp = open_at(25, F::Format, "1");
    wp.input(Input::Func(F::Tab));
    wp.input(Input::Func(F::Tab));
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Up));
    wp.input(Input::Func(F::Enter));
    assert!(screen(&wp).contains("(■) Right"), "Tab, Tab, Enter: 2 Justification open\n{}", screen(&wp));
    // a short screen: the single column of the first wave
    let mut wp = open_at(25, F::Format, "1");
    wp.rows = 18;
    let s = screen(&wp);
    assert!(s.contains("2. Justification") && !s.contains("┌─2. Justification"), "{s}");
    crate::dlg::set(false);
}

#[test]
fn page_format_has_force_page_beside_center_page() {
    for rows in [25, 43] {
        let s = screen(&open_at(rows, F::Format, "3"));
        has_all(&s, &["1. Page Numbering", "┌─Center Page (Top to Bottom)", "2. Center Current Page", "┌─F. Force Page", "( ) Odd", "( ) Even", "┌─Paper Sizes", "4. Paper Size/Type...", "7. Envelope", "8. Double-sided Printing", "9. Suppress", "D. Delay Codes"]);
        assert_eq!(row_of(&s, "┌─Center Page"), row_of(&s, "┌─F. Force Page"), "{s}");
        whole(&s, rows);
    }
    // F, 2: Force Even Page
    let wp = open_at(25, F::Format, "3f2");
    assert!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els).contains("Force"), "{}", crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
    crate::dlg::set(false);
}

/// Columns/Tables, Notes, Mark: the choices an item opens stand in its
/// frame, as 6.2 lists them; its number (or a click in the frame) opens them.
#[test]
fn boxes_of_choices_list_their_groups_in_frames() {
    for rows in [25, 43] {
        let s = screen(&open_at(rows, F::ColumnsTable, ""));
        has_all(&s, &["1. Columns...", "┌─2. Tables", "Create...", "┌─4. Floating Cell", "┌─3. Math", "Calculate", "┌─5. Spreadsheet", "Link Options...", "Cancel"]);
        assert_eq!(row_of(&s, "┌─2. Tables"), row_of(&s, "┌─4. Floating Cell"), "{s}");
        assert_eq!(row_of(&s, "┌─3. Math"), row_of(&s, "┌─5. Spreadsheet"), "{s}");
        whole(&s, rows);
        let s = screen(&open_at(rows, F::Footnote, ""));
        has_all(&s, &["┌─1. Footnote", "┌─3. Endnote", "┌─2. Comment", "Convert to Text", "4. Endnote Placement..."]);
        assert_eq!(row_of(&s, "┌─1. Footnote"), row_of(&s, "┌─3. Endnote"), "{s}");
        whole(&s, rows);
        let s = screen(&open_at(rows, F::MarkText, ""));
        has_all(&s, &["┌─1. Mark Text", "┌─2. Define", "┌─3. Master Document", "4. Generate...", "5. Bookmark...", "┌─Compare Documents", "8. Add Markings...", "9. Remove Markings...", "C. Track Changes..."]);
        assert_eq!(row_of(&s, "5. Bookmark"), row_of(&s, "┌─Compare Documents"), "{s}");
        whole(&s, rows);
        let s = screen(&open_at(rows, F::Graphics, ""));
        has_all(&s, &["1. Graphics Boxes", "│ 3. Borders", "Numbering...", "2. Graphics Lines", "Paragraph..."]);
        whole(&s, rows);
        let s = screen(&open_at(rows, F::Screen, "1"));
        has_all(&s, &["1. Minimize", "3. Maximize", "4. Tile", "8. Switch to...", "S. Size"]);
        assert!(s.lines().nth(row_of(&s, "3. Maximize") + 1).is_some_and(|l| l.contains("───")), "{s}");
        whole(&s, rows);
    }
    // the number opens the group's choices; so does a click in its frame
    let wp = open_at(25, F::ColumnsTable, "2");
    assert!(screen(&wp).contains("═ Tables ═"), "{}", screen(&wp));
    let mut wp = open_at(25, F::ColumnsTable, "");
    click(&mut wp, "Calculate");
    let s = screen(&wp);
    assert!(s.contains("Math ═") && s.contains("Define"), "{s}");
    let wp = open_at(25, F::Footnote, "2");
    assert!(screen(&wp).contains("Convert to Text") && !screen(&wp).contains("┌─2. Comment"), "{}", screen(&wp));
    // Tab moves the focus over the groups in their order, Enter opens
    let mut wp = open_at(25, F::Footnote, "");
    wp.input(Input::Func(F::Tab));
    wp.input(Input::Func(F::Tab));
    wp.input(Input::Func(F::Enter));
    assert!(screen(&wp).contains("Convert to Text") && !screen(&wp).contains("┌─2. Comment"), "{}", screen(&wp));
    // a screen too small for the bands: the single column
    let mut wp = open_at(25, F::MarkText, "");
    wp.rows = 18;
    let s = screen(&wp);
    assert!(s.contains("1. Mark Text") && !s.contains("┌─1. Mark Text"), "{s}");
    crate::dlg::set(false);
}

/// Black & White: the frames are plain lines, the titles plain text.
#[test]
fn frames_in_black_and_white() {
    let mut wp = open_at(25, F::Format, "");
    wp.settings.colors = "mono".into();
    wp.apply_doc_theme();
    keys(&mut wp, "1");
    let s = screen(&wp);
    has_all(&s, &["┌─2. Justification", "(■) Full", "┌─Hyphenation"]);
    crate::dlg::set(false);
}

/// Screen Setup: its groups in frames, two columns, as 6.2 has them; the
/// number of a group opens its box.
#[test]
fn screen_setup_has_its_groups_side_by_side() {
    for rows in [25, 43] {
        let s = screen(&open_at(rows, F::Setup, "23"));
        has_all(&s, &["┌─1. Screen Options", "Pull-Down Menus", "┌─2. Display Characters", "┌─4. Window Options", "Status Line Filename", "┌─Reveal Codes", "5. Reveal Codes Window Size", "┌─Zoom", "6. Zoom", "7. Window Margin"]);
        assert_eq!(row_of(&s, "┌─1. Screen Options"), row_of(&s, "┌─4. Window Options"), "{s}");
    }
    let wp = open_at(25, F::Setup, "231");
    assert!(screen(&wp).contains("═ Screen Options ═") && screen(&wp).contains("1. Pull-Down Menus"), "{}", screen(&wp));
    crate::dlg::set(false);
}
