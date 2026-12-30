//! Round 2.0.8 (P3): the Format, Screen Setup and menu boxes of the 6.2
//! interface compared with the real 6.2.

use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn fresh() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    for c in "some text".chars() {
        wp.input(Input::Char(c));
    }
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn open(f: F, k: &str) -> Wp {
    let mut wp = fresh();
    wp.input(Input::Func(f));
    keys(&mut wp, k);
    wp
}

fn has_all(s: &str, want: &[&str]) {
    for w in want {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
}

/// Screen Setup, 5 Reveal Codes: Window Percentage as 6.2 has it, with
/// its arrows; a percentage typed sets the size of the window of Reveal
/// Codes (kept as typed, and in lines of a 25-line screen for 5.1).
#[test]
fn reveal_codes_window_percentage() {
    let mut wp = open(F::Setup, "23");
    wp.settings.reveal_rows = 10;
    has_all(&screen(&wp), &["┌─5. Reveal Codes", "Window Percentage:  40  ▲▼", "Show Graphics  [Always   ↕]"]);
    // 5, 2: typed in place (the arrows are not part of it), Enter keeps it
    keys(&mut wp, "52");
    let s = screen(&wp);
    assert!(s.contains("Window Percentage: 40") && !s.contains("40  ▲▼"), "{s}");
    keys(&mut wp, "60");
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.reveal_rows, 15);
    assert!(screen(&wp).contains("Window Percentage:  60  ▲▼"), "{}", screen(&wp));
    assert_eq!(wp.reveal_window_rows(), 15);
    // Up and Down while it is typed: one more, one less (the group is still open: 2)
    keys(&mut wp, "2");
    wp.input(Input::Func(F::Up));
    assert!(screen(&wp).contains("Window Percentage: 61"), "{}", screen(&wp));
    wp.input(Input::Func(F::Down));
    wp.input(Input::Func(F::Down));
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.reveal_rows, 15);
    // what is typed is what shows (kept as a percentage; in lines too, for 5.1):
    // Up then Enter is one more, 27 stays 27; as in the real 6.2 (run f2rev2)
    // 5 to 95, less is 5, more is 95, however long the number
    assert!(screen(&wp).contains("Window Percentage:  59  ▲▼"), "{}", screen(&wp));
    for (typed, up, shows, rows) in [("27", false, 27, 7), ("27", true, 28, 7), ("0", false, 5, 1), ("100", false, 95, 20), ("99999999999999999999999", false, 95, 20), ("-5", false, 5, 1), ("x", false, 5, 1)] {
        keys(&mut wp, "2");
        for _ in 0..3 {
            wp.input(Input::Func(F::Backspace));
        }
        keys(&mut wp, typed);
        if up {
            wp.input(Input::Func(F::Up));
        }
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains(&format!("Window Percentage:  {shows:<3} ▲▼")), "{typed}: {}", screen(&wp));
        assert_eq!((wp.settings.reveal_pct, wp.settings.reveal_rows), (shows, rows), "{typed}");
    }
    assert_eq!(wp.reveal_window_rows(), 1);
    // Cancel (the group, then the box) takes it back
    wp.input(Input::Func(F::Cancel));
    wp.input(Input::Func(F::Cancel));
    assert!(!screen(&wp).contains("═ Screen Setup ═"), "{}", screen(&wp));
    assert_eq!(wp.settings.reveal_rows, 10);
    crate::dlg::set(false);
}

/// Screen Setup, 4 Window Options, Status Line: Filename, Font or Nothing,
/// as in 6.2.  Font shows the font in force at the cursor; the 5.1
/// interface keeps its Filename Yes/No.
#[test]
fn status_line_shows_the_font() {
    let mut wp = open(F::Setup, "23");
    wp.settings.filename_on_status = true;
    wp.settings.status_font = false;
    assert!(screen(&wp).contains("Status Line  [Filename ↕]"), "{}", screen(&wp));
    // 4, 8: the list of the three; 2 Font
    keys(&mut wp, "48");
    // (Q3, 2.0.9: a drop-down in place, as in 6.2)
    has_all(&screen(&wp), &["│ Filename │", "│ Font     │", "│ Nothing  │"]);
    keys(&mut wp, "2");
    assert!(wp.settings.status_font && wp.settings.filename_on_status);
    // (Cancel: out of the box Window Options the entry opened, to Screen Setup)
    wp.input(Input::Func(F::Cancel));
    assert!(screen(&wp).contains("Status Line  [Font     ↕]"), "{}", screen(&wp));
    // (F7 goes back through Display and Setup, as in 6.2)
    for _ in 0..3 {
        wp.input(Input::Func(F::Exit));
    }
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let s = screen(&wp);
    let last = s.lines().last().unwrap().to_string();
    let font = crate::setup::status_font_name(wp.ed_ref());
    assert!(font.ends_with("pt") && last.starts_with(&font), "{last}");
    // a font code before the cursor: its font
    wp.ed().insert_code(crate::doc::Code::Font(crate::doc::FontSpec { name: "Maria Sans".into(), size_cpt: 1400 }));
    assert!(screen(&wp).lines().last().unwrap().starts_with("Maria Sans 14pt"), "{}", screen(&wp));
    // the 5.1 interface: the file name as before
    crate::dlg::set(false);
    assert!(!screen(&wp).lines().last().unwrap().starts_with("Maria Sans"), "{}", screen(&wp));
    crate::dlg::set(true);
    // Nothing: neither
    let mut wp2 = open(F::Setup, "23");
    wp2.settings = wp.settings.clone();
    keys(&mut wp2, "483");
    assert!(!wp2.settings.status_font && !wp2.settings.filename_on_status);
    crate::dlg::set(false);
}

/// Page Format, 8 Double-sided Printing: a drop-down as in 6.2; its list
/// starts on the choice shown.
#[test]
fn double_sided_printing_is_a_drop_down() {
    let mut wp = open(F::Format, "3");
    assert!(screen(&wp).contains("8. Double-sided Printing  [None       ↕]"), "{}", screen(&wp));
    keys(&mut wp, "82");
    assert!(screen(&wp).contains("8. Double-sided Printing  [Long Edge  ↕]"), "{}", screen(&wp));
    keys(&mut wp, "8");
    has_all(&screen(&wp), &["1. None", "2. Long Edge", "3. Short Edge"]);
    // (Enter keeps the choice the list starts on)
    wp.input(Input::Func(F::Enter));
    // (F7: back to the Format box, as in 6.2; F7 there leaves it)
    wp.input(Input::Func(F::Exit));
    assert!(screen(&wp).contains("═ Format ═"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    assert!(!wp.has_screens());
    let codes = crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
    assert_eq!(codes.matches("[Dbl-Sided Print:Long Edge]").count(), 1, "{codes}");
    crate::dlg::set(false);
}

/// The pull-down `menu` of the 6.2 bar as drawn: its items, `-` for a
/// separator line, a dim item in brackets.
fn pulldown(wp: &mut Wp, menu: char) -> Vec<String> {
    wp.input(Input::Func(F::MenuBar));
    wp.input(Input::Char(menu));
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let mut out = Vec::new();
    // (the column of the left side of the pull-down: under the bar entry)
    let row1: String = (0..g.cols).map(|c| g.get(c, 1).unwrap().ch).collect();
    let x = row1.chars().position(|c| c == '│').unwrap();
    for r in 1..g.rows {
        let ch = g.get(x, r).unwrap().ch;
        if ch == '└' {
            break;
        }
        if ch == '├' {
            out.push("-".to_string());
            continue;
        }
        let line: String = (x + 2..g.cols).map(|c| g.get(c, r).unwrap().ch).collect();
        // (the label: up to two spaces or the key beside it)
        let label = line.split("  ").next().unwrap_or("").split(" Alt+").next().unwrap_or("").trim().to_string();
        // (dim: every letter in another colour than the frame's, on its background)
        let f = g.get(x, r).unwrap();
        let is_dim = (x + 2..x + 2 + label.chars().count()).all(|c| {
            let t = g.get(c, r).unwrap();
            t.bg == f.bg && t.fg != f.fg
        });
        out.push(if is_dim { format!("[{label}]") } else { label });
    }
    wp.input(Input::Func(F::Cancel));
    wp.input(Input::Func(F::Cancel));
    out
}

/// The separators and order of the pull-downs of 6.2 (Edit, View, Tools,
/// Font, Graphics), the items of this program's own in a group of them;
/// Convert Case dim without a Block, as Cut and Copy.
#[test]
fn pull_downs_have_the_groups_of_6_2() {
    let mut wp = fresh();
    let edit = pulldown(&mut wp, 'e');
    assert_eq!(
        edit.join("|"),
        "Undo|Redo|Undelete...|Repeat...|-|[Cut and Paste]|[Copy and Paste]|[Cut]|[Copy]|[Paste]|Append|-|Block|Select|[Convert Case]|-|Search...|Replace...|-|Bookmark...|Go to..."
    );
    let view = pulldown(&mut wp, 'v');
    assert_eq!(
        view.join("|").replace('\u{221A}', ""),
        "Text Mode|Graphics Mode|Page Mode|-|Reveal Codes|Ribbon|Ruler|Outline Bar|Pull-Down Menus|-|Button Bar|Button Bar Setup|-|Zoom|Split Window|Print Preview...|-|Horizontal Scroll Bar|Vertical Scroll Bar|-|Screen Setup..."
    );
    let tools = pulldown(&mut wp, 't');
    assert_eq!(tools.join("|"), "Writing Tools...|-|Macro|Outline|Merge|Sort...|Date|-|Index|Table of Contents|List|Cross-Reference|Table of Authorities|Generate...|-|Math|Spreadsheet...|-|Hypertext...");
    let font = pulldown(&mut wp, 'o');
    // (behind the list of 6.2, between lines of its own: this program's Number Form)
    assert_eq!(
        font.join("|"),
        "Font...|-|Normal|Size/Position|Bold|Underline|Double Underline|Italics|Outline|Shadow|Small Caps|Redline|Strikeout|-|Print Color...|-|Characters...|Hidden Text...|Drop Cap...|-|Number Form..."
    );
    let graphics = pulldown(&mut wp, 'g');
    assert_eq!(graphics.join("|"), "Retrieve Image...|-|Graphics Boxes|Graphics Lines|Borders|-|Fill Styles...|Line Styles...|-|Line Draw...");
    // with a Block, Convert Case can be chosen
    wp.input(Input::Func(F::Block));
    wp.input(Input::Func(F::Left));
    let edit = pulldown(&mut wp, 'e');
    assert!(edit.contains(&"Convert Case".to_string()) && edit.contains(&"Cut".to_string()), "{edit:?}");
    // Copy: then, without the Block, Paste can be chosen
    assert!(crate::menubar::run_path(&mut wp, "Edit > Copy"));
    assert!(wp.ed_ref().block_anchor.is_none());
    let edit = pulldown(&mut wp, 'e');
    assert!(edit.contains(&"Paste".to_string()), "{edit:?}");
    crate::dlg::set(false);
}

/// Graphics, Fill Styles opens the box of the fills of the document.
#[test]
fn graphics_fill_styles() {
    let mut wp = fresh();
    assert!(crate::menubar::run_path(&mut wp, "Graphics > Fill Styles"));
    assert!(screen(&wp).contains("Fill Styles"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// Document Format, 5 Redline Method: a drop-down with the four methods
/// of 6.2; Character Format with the labels of 6.2.
#[test]
fn document_and_character_format_as_in_6_2() {
    let mut wp = open(F::Format, "4");
    assert!(screen(&wp).contains("5. Redline Method") && screen(&wp).contains("[Printer Dependent ↕]"), "{}", screen(&wp));
    keys(&mut wp, "5");
    has_all(&screen(&wp), &["1. Printer Dependent", "2. Left", "3. Alternating", "4. Right"]);
    keys(&mut wp, "a");
    assert!(screen(&wp).contains("[Alternating       ↕]"), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.opts.redline, 2);
    // Cancel takes it back
    wp.input(Input::Func(F::Cancel));
    assert_eq!(wp.ed_ref().doc.opts.redline, 0);
    crate::dlg::set(false);
    let mut wp = open(F::Format, "6");
    let s = screen(&wp);
    has_all(&s, &["1. Decimal/Align Character:", "2. Thousands Separator:", "3. Dot Leader Character", "Character:", "Spaces Between Dots:"]);
    // 3: the character, then the spaces
    keys(&mut wp, "3-");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "2");
    wp.input(Input::Func(F::Enter));
    assert_eq!(crate::fmt::state_at(&wp.ed_ref().doc, wp.ed_ref().cursor).dot_leader, Some(('-', 2)));
    crate::dlg::set(false);
}

/// The boxes changed here on very small screens (no panic, no loop) and
/// in Black & White (the drop-downs, the arrows and the buttons there; a
/// dim entry without the bright letter).
#[test]
fn changed_boxes_on_small_screens_and_in_black_and_white() {
    let opens: [(F, &str); 6] = [(F::Setup, "23"), (F::Setup, "2352"), (F::Setup, "2348"), (F::Format, "3"), (F::Format, "4"), (F::Format, "6")];
    for (f, k) in opens {
        let mut wp = open(f, k);
        for (c, r) in [(30, 8), (20, 6), (12, 4), (3, 2), (1, 1)] {
            wp.resize(c, r);
            let mut g = crate::grid::Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
        }
        wp.resize(80, 25);
        crate::dlg::set_boxes(crate::mono::BOXES);
        let s = screen(&wp);
        crate::dlg::set_boxes(crate::dlg::STANDARD);
        assert!(s.contains("( Cancel )") || s.contains("(Cancel)") || k.len() > 2, "{k}\n{s}");
    }
    for m in ['e', 'v', 't', 'o', 'g'] {
        let mut wp = fresh();
        wp.input(Input::Func(F::MenuBar));
        wp.input(Input::Char(m));
        for (c, r) in [(30, 8), (20, 6), (12, 4), (3, 2), (1, 1)] {
            wp.resize(c, r);
            let mut g = crate::grid::Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
        }
    }
    // Black & White: Screen Setup with its drop-downs and arrows
    let mut wp = open(F::Setup, "23");
    crate::dlg::set_boxes(crate::mono::BOXES);
    let s = screen(&wp);
    has_all(&s, &["Status Line  [Filename ↕]", "Window Percentage:", "▲▼", "Show Graphics  [Always   ↕]"]);
    keys(&mut wp, "52");
    wp.input(Input::Func(F::Up));
    wp.input(Input::Func(F::Enter));
    crate::dlg::set_boxes(crate::dlg::STANDARD);
    crate::dlg::set(false);
}

/// Make It Fit as 6.2 has it: the frames Pages and Items to Adjust, its
/// labels; D (the letter of 6.2) types the number of pages.
#[test]
fn make_it_fit_as_in_6_2() {
    let mut wp = open(F::Format, "8");
    let s = screen(&wp);
    has_all(&s, &["═ Make It Fit ═", "┌─Pages", "Current Number of Pages:", "1. Desired Number of Filled Pages:", "┌─Items to Adjust", "[ ] Left Margin", "[X] Font Size", "Make It Fit", "Cancel"]);
    assert!(s.find("Make It Fit ").unwrap() < s.rfind(" Cancel ").unwrap(), "{s}");
    keys(&mut wp, "d3");
    assert!(screen(&wp).contains("Desired Number of Filled Pages:  3") || screen(&wp).lines().any(|l| l.contains("Filled Pages:") && l.contains('3')), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    crate::dlg::set(false);
}
