//! Round 2.0.9 (Q4): the Format-side and tools boxes of the 6.2 interface
//! compared with the real 6.2.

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

/// The boxes of a pull-down path open.
fn by_path(path: &str) -> Wp {
    let mut wp = fresh();
    assert!(crate::menubar::run_path(&mut wp, path), "{path}");
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn has_all(s: &str, want: &[&str]) {
    for w in want {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
}

fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

fn fmts(wp: &Wp) -> Vec<crate::fmt::Fmt> {
    wp.ed_ref().doc.els.iter().filter_map(|e| match e {
        crate::doc::El::Code(crate::doc::Code::Fmt(f)) => Some(f.clone()),
        _ => None,
    }).collect()
}

/// Footnote Options and Endnote Options as 6.2 has them: its items with
/// colons and check boxes, OK and Cancel; Cancel puts nothing in, OK the
/// options changed; the styles (T, N) are still there for the Notes box.
#[test]
fn note_options_as_6_2() {
    let mut wp = by_path("Layout > Footnote > Options");
    let s = screen(&wp);
    has_all(&s, &["═ Footnote Options ═", "1. Spacing Between Footnotes:           0.", "2. Amount of Footnote to Keep Together: 0.5\"", "3. Footnote Separator Line...", "4. [ ] Restart Footnote Numbers each Page", "5. [X] Footnotes at Bottom of Page", "6. [ ] Print Continued Message", "OK      Cancel"]);
    assert!(!s.contains("Style for Number") && !s.contains("Numbering Method"), "{s}");
    // (over the document: the menu bar shows)
    assert!(s.starts_with(" File  Edit"), "{s}");
    // the letters of 6.2: P, B, C; Cancel takes them back
    keys(&mut wp, "pc");
    assert!(screen(&wp).contains("4. [X] Restart") && screen(&wp).contains("6. [X] Print Continued"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    assert!(!wp.has_screens() && !codes(&wp).contains("Ftn Opt"), "{}", codes(&wp));
    // OK: the options at the cursor
    let mut wp = by_path("Layout > Footnote > Options");
    keys(&mut wp, "b");
    keys(&mut wp, "1");
    keys(&mut wp, "0.25\"");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    let o = crate::notes::opts_at(&wp.ed_ref().doc, wp.ed_ref().cursor, false);
    assert!(!o.bottom && o.between == 300, "{o:?} {}", codes(&wp));
    // 3 Separator Line: its choices
    let mut wp = by_path("Layout > Footnote > Options");
    keys(&mut wp, "3");
    has_all(&screen(&wp), &["No Line", "2-inch Line", "Margin to Margin"]);
    // Endnote Options
    let wp = by_path("Layout > Endnote > Options");
    has_all(&screen(&wp), &["═ Endnote Options ═", "1. Spacing Between Endnotes:", "2. Minimum Amount of Endnote to Keep Together:  0.5\"", "OK      Cancel"]);
    // the Notes box: Edit Style in Document still opens the style of the number in the text
    let mut wp = fresh();
    wp.input(Input::Func(F::Footnote));
    keys(&mut wp, "1");
    keys(&mut wp, "5");
    assert!(screen(&wp).contains("Style for Number in Text"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// Text Columns as 6.2 has it: Column Type as radio buttons, colons, 4
/// Line Spacing Between Rows (dim), Off and Custom Widths... buttons, OK
/// and Cancel; Cancel takes back what the box changed.
#[test]
fn text_columns_as_6_2() {
    let mut wp = by_path("Layout > Columns");
    let s = screen(&wp);
    has_all(&s, &["═ Text Columns ═", "1. Column Type", "   (■) Newspaper", "( ) Parallel with Block Protect", "2. Number of Columns:          2", "3. Distance Between Columns:   0.5\"", "4. Line Spacing Between Rows:  1.0", "5. Column Borders...", " Off    Custom Widths...      OK      Cancel "]);
    // 1 opens the radio buttons numbered; 3 Parallel
    keys(&mut wp, "1");
    has_all(&screen(&wp), &["1. (■) Newspaper", "3. ( ) Parallel"]);
    keys(&mut wp, "3");
    assert!(screen(&wp).contains("(■) Parallel"), "{}", screen(&wp));
    // Custom Widths...: a box of its own
    keys(&mut wp, "w");
    has_all(&screen(&wp), &["═ Custom Widths ═", "1. Widths:", "3\", 0.5\", 3\""]);
    wp.input(Input::Func(F::Cancel));
    // Tab comes to Off and Custom Widths too
    let lit = |wp: &Wp, w: &str| {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let t = screen(wp);
        let (r, line) = t.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap();
        let c = line[..line.find(w).unwrap()].chars().count();
        g.cells[r * g.cols + c + 1].bg == crate::dlg::SEL.bg
    };
    let mut seen = (false, false);
    for _ in 0..12 {
        wp.input(Input::Func(F::Tab));
        seen = (seen.0 || lit(&wp, " Off "), seen.1 || lit(&wp, " Custom Widths... "));
    }
    assert_eq!(seen, (true, true), "{}", screen(&wp));
    // OK (F7): the definition and [Col On]
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("[Col Def:Parallel;2;") && codes(&wp).contains("[Col On]"), "{}", codes(&wp));
    // Cancel: the border made in the box goes too
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "5");
    wp.input(Input::Func(F::Exit));
    assert!(screen(&wp).contains("═ Text Columns ═"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    assert!(!wp.has_screens() && !codes(&wp).contains("Col"), "{}", codes(&wp));
    // Off: [Col Off]
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "f");
    assert!(codes(&wp).contains("[Col Off]") && !wp.has_screens(), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// Document Format: Display Pitch typed, Automatic and Manual as radio
/// buttons under it; 8 Baseline Placement a check box; Cancel puts the
/// pitch back.
#[test]
fn document_format_as_6_2() {
    let mut wp = by_path("Layout > Document");
    let s = screen(&wp);
    has_all(&s, &["═ Document Format ═", "  1. Document Initial Codes...", "  5. Redline Method       [Printer Dependent ↕]", "  6. Redline Character:   |", "  7. Display Pitch:       0.1\"", "        (■) Automatic", "        ( ) Manual", "  8. [ ] Baseline Placement for Typesetters", "         (First Baseline at Top Margin)"]);
    // (the box, not the status line, which shows the font in 6.2)
    assert!(!s.contains("code(s)") && !s.lines().take(24).any(|l| l.contains("Courier")), "{s}");
    keys(&mut wp, "7.2\"");
    wp.input(Input::Func(F::Enter));
    // P: the radio buttons, 2 Manual
    keys(&mut wp, "p");
    assert!(screen(&wp).contains("2. ( ) Manual"), "{}", screen(&wp));
    keys(&mut wp, "2");
    keys(&mut wp, "8");
    let s = screen(&wp);
    has_all(&s, &["7. Display Pitch:       0.2\"", "(■) Manual", "8. [X] Baseline"]);
    assert!(!wp.ed_ref().doc.opts.pitch_auto && wp.ed_ref().doc.opts.pitch == 240);
    wp.input(Input::Func(F::Cancel));
    assert!(wp.ed_ref().doc.opts.pitch_auto && wp.ed_ref().doc.opts.pitch == 120, "Cancel takes it back");
    assert!(!fmts(&wp).iter().any(|f| matches!(f, crate::fmt::Fmt::Bline(_))), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// Other Format: 1 Block Protect, check boxes for 2 to 4, the lines of
/// 2 typed below it, Language by name and from a list.
#[test]
fn other_format_as_6_2() {
    use crate::fmt::Fmt;
    let mut wp = by_path("Layout > Other");
    let s = screen(&wp);
    has_all(&s, &["═ Other Format ═", "1. [ ] Block Protect", "2. [ ] Conditional End of Page", "       Number of Lines to Keep Together:  0", "3. [ ] Widow/Orphan Protect", "4. [ ] End Centering/Alignment", "5. Insert Filename...", "7. Language...  English - U.S.", "9. Printer Functions..."]);
    assert!(!s.contains("Underline") && !s.contains("Border Options"), "{s}");
    keys(&mut wp, "23");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "4");
    has_all(&screen(&wp), &["2. [X] Conditional End of Page", "Keep Together:  3", "4. [X] End Centering"]);
    // 4 again: off; 2 with 0: off
    keys(&mut wp, "4");
    assert!(!fmts(&wp).contains(&Fmt::EndCenter), "{}", codes(&wp));
    wp.input(Input::Func(F::Exit));
    assert!(fmts(&wp).contains(&Fmt::CndlEop(3)), "{}", codes(&wp));
    // again: the box shows it; 0 takes it away
    assert!(crate::menubar::run_path(&mut wp, "Layout > Other"));
    assert!(screen(&wp).contains("2. [X] Conditional"), "{}", screen(&wp));
    keys(&mut wp, "20");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert!(!fmts(&wp).iter().any(|f| matches!(f, Fmt::CndlEop(_))), "{}", codes(&wp));
    // Block Protect: the block between the two codes; again: off
    let mut wp = fresh();
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Left));
    wp.input(Input::Func(F::Block));
    wp.input(Input::Func(F::End));
    assert!(crate::menubar::run_path(&mut wp, "Layout > Other"));
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("1. [X] Block Protect"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    assert!(codes(&wp).contains("[Block Pro:On]some text[Block Pro:Off]"), "{}", codes(&wp));
    // Cancel: no code
    let mut wp = by_path("Layout > Other");
    keys(&mut wp, "3");
    wp.input(Input::Func(F::Cancel));
    assert!(!codes(&wp).contains("W/O"), "{}", codes(&wp));
    // 7 Language: the list by name
    let mut wp = by_path("Layout > Other");
    keys(&mut wp, "7");
    has_all(&screen(&wp), &["Select Language", "English - U.S.", "German - National", "French - National"]);
    crate::dlg::set(false);
}

/// Margin Format: Paragraph Spacing with its spinner (in a box that is
/// not in bands); Line Format: `( ) Fixed:` and `10  %`.
#[test]
fn spinners_fixed_and_percent_as_6_2() {
    let mut wp = by_path("Layout > Margins");
    has_all(&screen(&wp), &["8. Paragraph Spacing:        1.0       ▲▼│"]);
    // a click on ▲: one step more
    let t = screen(&wp);
    let (r, line) = t.lines().enumerate().find(|(_, l)| l.contains("▲▼")).unwrap();
    let c = line[..line.find('▲').unwrap()].chars().count();
    wp.mouse(crate::ui::MouseKind::Down, c, r);
    assert!(screen(&wp).contains("8. Paragraph Spacing:        1.1"), "{}", screen(&wp));
    let wp = by_path("Layout > Line");
    has_all(&screen(&wp), &["( ) Fixed:", "Left:   10  %", "Right:  4   %"]);
    crate::dlg::set(false);
}

/// Hypertext: 8 Edit Hypertext Style (dim); Cancel takes back 9.
#[test]
fn hypertext_as_6_2() {
    let mut wp = by_path("Tools > Hypertext");
    has_all(&screen(&wp), &["═ Hypertext ═", "7. Go to Previous Link", "8. Edit Hypertext Style...", "9. [ ] Hypertext is Active"]);
    let was = crate::hyper62::active();
    keys(&mut wp, "9");
    assert_ne!(crate::hyper62::active(), was);
    wp.input(Input::Func(F::Cancel));
    assert_eq!(crate::hyper62::active(), was);
    crate::dlg::set(false);
}

/// QuickFormat: the box of 6.2; OK copies the format, Cancel does not.
#[test]
fn quickformat_as_6_2() {
    crate::extras::quick_set(None);
    let mut wp = by_path("Layout > QuickFormat");
    has_all(&screen(&wp), &["═ QuickFormat ═", "1. Style Name: [ QuickFmt1    ↓]", "2. [X] Allow Automatic Update of Style in Document", "OK      Cancel"]);
    wp.input(Input::Func(F::Cancel));
    assert!(crate::extras::quick_armed().is_none());
    let mut wp = by_path("Layout > QuickFormat");
    wp.input(Input::Func(F::Exit));
    assert!(crate::extras::quick_armed().is_some_and(|q| q.para.is_some()));
    crate::extras::quick_set(None);
    crate::dlg::set(false);
}

/// Sort: the file names in fields; Run Merge: 1 to 5 as 6.2 has them.
#[test]
fn sort_and_run_merge_as_6_2() {
    let wp = by_path("Tools > Sort");
    has_all(&screen(&wp), &["2. [ ] File:  [", "↓]│", " File List... F5 ", " QuickList... F6 "]);
    let mut wp = by_path("Tools > Merge");
    has_all(&screen(&wp), &["1. Form File:  [", "3. Output:  [", "4. Repeat Merge for Each Data Record:  1", " Data File Options... ", " Envelopes... "]);
    // Cancel puts the choices back
    let before = crate::merge::merge62::opts();
    keys(&mut wp, "4");
    keys(&mut wp, "7");
    wp.input(Input::Func(F::Enter));
    assert_eq!(crate::merge::merge62::opts().repeat, 7);
    wp.input(Input::Func(F::Cancel));
    assert_eq!(crate::merge::merge62::opts(), before);
    crate::dlg::set(false);
}

/// The changed boxes on small screens and in Black & White.
#[test]
fn changed_boxes_small_and_black_and_white() {
    let paths = ["Layout > Footnote > Options", "Layout > Endnote > Options", "Layout > Columns", "Layout > Document", "Layout > Other", "Layout > Margins", "Layout > QuickFormat", "Tools > Merge", "Tools > Sort", "Tools > Hypertext"];
    for p in paths {
        let mut wp = by_path(p);
        crate::dlg::set_boxes(crate::mono::BOXES);
        let s = screen(&wp);
        crate::dlg::set_boxes(crate::dlg::STANDARD);
        assert!(s.contains("Cancel"), "{p}\n{s}");
        for (c, r) in [(40, 12), (30, 8), (20, 6), (12, 4), (3, 2), (1, 1)] {
            wp.resize(c, r);
            let mut g = crate::grid::Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
            wp.input(Input::Func(F::Tab));
        }
    }
    crate::dlg::set(false);
}

/// `BSW_DUMP209=<dir>`: every box of the list drawn into a file there.
#[test]
fn dump_boxes() {
    let Ok(dir) = std::env::var("BSW_DUMP209") else { return };
    let paths = [
        "Layout > Footnote > Options",
        "Layout > Endnote > Options",
        "Layout > Columns",
        "Layout > Document",
        "Layout > Other",
        "Layout > Margins",
        "Layout > Line",
        "Layout > Character",
        "Layout > Page",
        "Layout > QuickFormat",
        "Layout > Envelope",
        "Layout > Make It Fit",
        "Layout > Tab Set",
        "Layout > Header/Footer/Watermark",
        "Layout > Styles",
        "Tools > Merge",
        "Tools > Sort",
        "Tools > Hypertext",
        "Tools > Writing Tools",
        "Tools > Merge Codes",
        "Tools > Spreadsheet",
        "Tools > Date > Format",
        "Tools > Outline > Outline Style",
        "Tools > Mark Text > Define",
        "Tools > Mark Text > Generate",
        "Tools > Mark Text > Bookmark",
        "Tools > Mark Text > Hidden Text",
        "Tools > Mark Text > Track Changes",
        "Tools > Math > Define",
        "Font > Font",
        "Font > Print Color",
        "Font > Characters",
        "Font > Hidden Text",
        "Font > Drop Cap",
        "Graphics > Graphics Boxes > Create",
        "Graphics > Graphics Boxes > Edit",
        "Graphics > Graphics Boxes > Numbering",
        "Graphics > Graphics Boxes > Styles",
        "Graphics > Graphics Boxes > Options > Figure Box",
        "Graphics > Graphics Lines > Create",
        "Graphics > Graphics Lines > Edit",
        "Graphics > Borders > Paragraph",
        "Graphics > Borders > Page",
        "Graphics > Fill Styles",
        "Graphics > Line Styles",
        "Help > Coaches",
    ];
    let mut out = String::new();
    for p in paths {
        let mut wp = fresh();
        let ok = crate::menubar::run_path(&mut wp, p);
        out.push_str(&format!("=== {p} ({ok})\n{}\n", screen(&wp)));
    }
    std::fs::write(format!("{dir}/boxes.txt"), out).unwrap();
}

// ------------------------------------------- fixes after the review (G3)

/// What a box may change: the codes and the cursor, the settings, the
/// choices of Run Merge, QuickFormat armed.
fn state(wp: &Wp) -> String {
    format!("{}\n@{}\n{:?}\n{:?}\n{}", codes(wp), wp.ed_ref().cursor, wp.settings, crate::merge::merge62::opts(), crate::extras::quick_armed().is_some())
}

fn func(wp: &mut Wp, k: F, n: usize) {
    for _ in 0..n {
        wp.input(Input::Func(k));
    }
}

/// A table of `cols` columns (7: widths of 0.929", shown rounded) after a
/// line of text, Table Edit open on its first cell.
fn table_edit(cols: usize) -> Wp {
    let mut wp = fresh();
    func(&mut wp, F::Enter, 1);
    crate::tables::create_table(&mut wp, cols, 2);
    let e = wp.ed();
    let def = e.doc.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap();
    let t = crate::tables::parse(&e.doc.els, def).unwrap();
    crate::tables::goto_cell(e, &t, 0, 0);
    wp.after_edit();
    wp.input(Input::Func(F::Other(crate::keys::K62_TABLE_EDIT)));
    assert!(wp.has_screens(), "{}", screen(&wp));
    wp
}

/// The boxes of the 6.2 interface with fields to type in: how to open
/// each, and whether F7 (OK) may be pressed in the test (Run Merge and
/// Sort would merge or sort: their choices are compared before).
fn boxes_with_fields() -> Vec<(&'static str, Box<dyn Fn() -> Wp>, bool)> {
    let path = |p: &'static str| -> Box<dyn Fn() -> Wp> { Box::new(move || by_path(p)) };
    let setup = |k: &'static str| -> Box<dyn Fn() -> Wp> {
        Box::new(move || {
            let mut wp = fresh();
            wp.input(Input::Func(F::Setup));
            keys(&mut wp, k);
            wp
        })
    };
    let table = |k: &'static str| -> Box<dyn Fn() -> Wp> {
        Box::new(move || {
            let mut wp = table_edit(7);
            keys(&mut wp, k);
            wp
        })
    };
    vec![
        ("Text Columns", path("Layout > Columns"), true),
        ("Footnote Options", path("Layout > Footnote > Options"), true),
        ("Endnote Options", path("Layout > Endnote > Options"), true),
        ("Document Format", path("Layout > Document"), true),
        ("Other Format", path("Layout > Other"), true),
        ("Margin Format", path("Layout > Margins"), true),
        ("Line Format", path("Layout > Line"), true),
        ("Character Format", path("Layout > Character"), true),
        ("Page Format", path("Layout > Page"), true),
        ("QuickFormat", path("Layout > QuickFormat"), true),
        ("Run Merge", path("Tools > Merge"), false),
        ("Sort", path("Tools > Sort"), false),
        ("Setup", setup(""), true),
        ("Mouse", setup("1"), true),
        ("Display", setup("2"), true),
        ("Environment", setup("3"), true),
        ("Location of Files", setup("5"), true),
        (
            "Create Table",
            Box::new(|| {
                let mut wp = fresh();
                wp.push(crate::tables::tblbox::create_box());
                wp
            }),
            true,
        ),
        ("Cell Format", table("1"), true),
        ("Column Format", table("2"), true),
        ("Table Format", table("4"), true),
        ("Table Formula", table("5"), true),
        ("Table Lines", table("6"), true),
        ("Fill Style and Color", table("6f"), true),
        ("Delete", table("d"), true),
        ("Copy Cell", table("m4p"), true),
        (
            "Color Selection",
            Box::new(|| {
                let mut wp = table_edit(7);
                keys(&mut wp, "6f1");
                func(&mut wp, F::Down, 2);
                func(&mut wp, F::Enter, 1);
                keys(&mut wp, "c");
                wp
            }),
            true,
        ),
    ]
}

/// Tab all the way round a box twice and OK changes nothing that OK
/// alone does not: a field Tab goes into and leaves untouched keeps its
/// value (6.2, measured: Tab through Width of Table Format leaves the
/// widths as they were, 0.928" shown and kept).
#[test]
fn tabbing_through_a_box_changes_nothing() {
    for (name, open, ok) in boxes_with_fields() {
        crate::extras::quick_set(None);
        crate::merge::merge62::set_opts(|o| *o = Default::default());
        let mut want = open();
        if ok {
            func(&mut want, F::Exit, 1);
        }
        let want = state(&want);
        crate::extras::quick_set(None);
        crate::merge::merge62::set_opts(|o| *o = Default::default());
        let mut wp = open();
        assert!(wp.has_screens(), "{name}: no box");
        let before = screen(&wp);
        func(&mut wp, F::Tab, 100);
        if ok {
            func(&mut wp, F::Exit, 1);
        }
        assert!(state(&wp) == want, "{name}: Tab round the box changed\n{}\nfrom\n{want}\n(the box:\n{before})", state(&wp));
    }
    crate::extras::quick_set(None);
    crate::dlg::set(false);
}

/// Table Format, Tab through Width of a table of 1", 2.17", 2.17": the
/// widths stay (it was 1", 1", 1"); a fresh table of three keeps its
/// widths too.
#[test]
fn table_format_tab_through_width_keeps_the_widths() {
    let mut wp = table_edit(3);
    let was = codes(&wp);
    keys(&mut wp, "4");
    func(&mut wp, F::Tab, 16);
    func(&mut wp, F::Exit, 1);
    assert_eq!(codes(&wp), was);
    // a column of 1": Column Format, Width 1, Enter, OK
    keys(&mut wp, "2");
    func(&mut wp, F::Tab, 8);
    keys(&mut wp, "1");
    func(&mut wp, F::Enter, 2);
    let was = codes(&wp);
    assert!(was.contains("[Tbl Def:I;3,1\","), "{was}");
    keys(&mut wp, "4");
    func(&mut wp, F::Tab, 16);
    func(&mut wp, F::Exit, 1);
    assert_eq!(codes(&wp), was);
    // typed: the width is set
    keys(&mut wp, "4");
    func(&mut wp, F::Tab, 11);
    keys(&mut wp, "1.5");
    func(&mut wp, F::Exit, 1);
    assert!(codes(&wp).contains("[Tbl Def:I;3,1.5\",1.5\",1.5\"]"), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// Color Selection: Tab into the shade takes it selected; the first digit
/// takes its place, the next ones add to it (10, then 2, 100: 100 %).
#[test]
fn color_shade_typing_replaces_once() {
    let mut wp = table_edit(3);
    keys(&mut wp, "6f1");
    func(&mut wp, F::Down, 2);
    func(&mut wp, F::Enter, 1);
    keys(&mut wp, "c");
    keys(&mut wp, "210");
    func(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("Shade (% of Color):  10 "), "{}", screen(&wp));
    keys(&mut wp, "2100");
    func(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("Shade (% of Color):  100"), "{}", screen(&wp));
    // Backspace on the value as it came: empty, then typed
    keys(&mut wp, "2");
    func(&mut wp, F::Backspace, 1);
    keys(&mut wp, "5");
    func(&mut wp, F::Enter, 1);
    assert!(screen(&wp).contains("Shade (% of Color):  5 "), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// A click on the first character of `w` on the screen (`off` further).
fn click(wp: &mut Wp, w: &str, off: usize) {
    let s = screen(wp);
    let (r, line) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
    let c = line[..line.find(w).unwrap()].chars().count() + off;
    wp.mouse(crate::ui::MouseKind::Down, c, r);
}

/// Run Merge: the file name is typed without the field around it;
/// Backspace on the name as it came takes it all; Enter on it alone
/// keeps it.
#[test]
fn run_merge_file_names_typed_without_the_field() {
    crate::merge::merge62::set_opts(|o| *o = Default::default());
    crate::merge::merge62::set_opts(|o| o.form = "abc.pf".into());
    let mut wp = by_path("Tools > Merge");
    keys(&mut wp, "1");
    func(&mut wp, F::Enter, 1);
    assert_eq!(crate::merge::merge62::opts().form, "abc.pf");
    keys(&mut wp, "1");
    func(&mut wp, F::Backspace, 1);
    keys(&mut wp, "new.pf");
    func(&mut wp, F::Enter, 1);
    assert_eq!(crate::merge::merge62::opts().form, "new.pf");
    keys(&mut wp, "2");
    keys(&mut wp, "d.dat");
    func(&mut wp, F::Backspace, 1);
    func(&mut wp, F::Enter, 1);
    assert_eq!(crate::merge::merge62::opts().data, "d.da");
    assert!(screen(&wp).contains("2. Data File:  [ d.da "), "{}", screen(&wp));
    // a click on a button ends the typing, keeping what was typed
    keys(&mut wp, "1");
    keys(&mut wp, "abc");
    click(&mut wp, " Data File Options... ", 1);
    assert_eq!(crate::merge::merge62::opts().form, "abc");
    assert!(screen(&wp).contains("═ Data File Options ═"), "{}", screen(&wp));
    crate::merge::merge62::set_opts(|o| *o = Default::default());
    crate::dlg::set(false);
}

/// QuickFormat (and every box with OK and Cancel): Enter or Space on
/// the Cancel button is Cancel.
#[test]
fn enter_or_space_on_cancel_is_cancel() {
    for k in [Input::Func(F::Enter), Input::Char(' ')] {
        crate::extras::quick_set(None);
        let mut wp = by_path("Layout > QuickFormat");
        func(&mut wp, F::Tab, 1);
        wp.input(k.clone());
        assert!(!wp.has_screens() && crate::extras::quick_armed().is_none(), "{k:?}");
        // the same in boxes that put a code in on closing
        for p in ["Layout > Footnote > Options", "Layout > Columns", "Layout > Other"] {
            let mut wp = by_path(p);
            keys(&mut wp, if p.ends_with("Columns") { "13" } else { "4" });
            let was = codes(&fresh());
            let mut n = 0;
            while n < 40 && !cancel_lit(&wp) {
                func(&mut wp, F::Tab, 1);
                n += 1;
            }
            assert!(cancel_lit(&wp), "{p}: no focus on Cancel\n{}", screen(&wp));
            wp.input(k.clone());
            assert!(!wp.has_screens() && codes(&wp) == was, "{p} {k:?}: {}\n{}", codes(&wp), screen(&wp));
        }
    }
    crate::extras::quick_set(None);
    crate::dlg::set(false);
}

/// Is Cancel the button Enter chooses (white on red)?
fn cancel_lit(wp: &Wp) -> bool {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let s = screen(wp);
    let Some((r, line)) = s.lines().enumerate().filter(|(_, l)| l.contains(" Cancel ")).last() else { return false };
    let c = line[..line.find(" Cancel ").unwrap()].chars().count() + 2;
    g.cells[r * g.cols + c].bg == crate::dlg::SEL.bg
}

/// F7 in a box opened over a 6.2 box is its OK and comes back to the box
/// under it; F7 there is its OK (Text Columns, Custom Widths; Column
/// Borders; Format, Line Format; Setup, Environment).
#[test]
fn f7_in_a_box_over_a_box_comes_back() {
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "w1");
    keys(&mut wp, "2\", 1\", 2\"");
    func(&mut wp, F::Exit, 2);
    assert!(screen(&wp).contains("═ Text Columns ═"), "{}", screen(&wp));
    assert!(!codes(&wp).contains("Col Def"), "{}", codes(&wp));
    func(&mut wp, F::Exit, 1);
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert!(codes(&wp).contains("[Col Def:Newspaper;2;1\",3\";4\",6\"][Col On]"), "{}", codes(&wp));
    // Cancel of the box takes back what the box over it did
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "w1");
    keys(&mut wp, "2\", 1\", 2\"");
    func(&mut wp, F::Exit, 2);
    func(&mut wp, F::Cancel, 1);
    assert!(!wp.has_screens() && !codes(&wp).contains("Col"), "{}", codes(&wp));
    // 5 Column Borders: F7 back to Text Columns, F7 there: both in
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "5");
    func(&mut wp, F::Exit, 1);
    assert!(screen(&wp).contains("═ Text Columns ═"), "{}", screen(&wp));
    func(&mut wp, F::Exit, 1);
    assert!(!wp.has_screens() && codes(&wp).contains("[Col Def:") && codes(&wp).contains("Col Border"), "{}", codes(&wp));
    // Format, Line Format, F7: Format again (as the real 6.2)
    let mut wp = fresh();
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("═ Line Format ═"), "{}", screen(&wp));
    func(&mut wp, F::Exit, 1);
    assert!(screen(&wp).contains("═ Format ═") && !screen(&wp).contains("Line Format"), "{}", screen(&wp));
    // Setup, Environment, F7: Setup again
    let mut wp = fresh();
    wp.input(Input::Func(F::Setup));
    keys(&mut wp, "3");
    func(&mut wp, F::Exit, 1);
    assert!(screen(&wp).contains("═ Setup ═") && !screen(&wp).contains("Environment ═"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// The menus closed over a 6.2 box (a box over it leaves them all): the
/// box does what its OK does, never nothing.
#[test]
fn boxes_closed_from_above_do_their_ok() {
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "w1");
    keys(&mut wp, "2\", 1\", 2\"");
    func(&mut wp, F::Enter, 1);
    wp.close_menus();
    assert!(codes(&wp).contains("[Col Def:Newspaper;2;1\",3\";4\",6\"][Col On]"), "{}", codes(&wp));
    // QuickFormat is armed, the footnote options go in
    crate::extras::quick_set(None);
    let mut wp = by_path("Layout > QuickFormat");
    wp.close_menus();
    assert!(crate::extras::quick_armed().is_some());
    crate::extras::quick_set(None);
    // Other Format: End Centering in, one step for Undo
    let mut wp = by_path("Layout > Other");
    keys(&mut wp, "4");
    keys(&mut wp, "9");
    wp.close_menus();
    assert!(fmts(&wp).contains(&crate::fmt::Fmt::EndCenter), "{}", codes(&wp));
    // Table Format: the width typed is kept
    let mut wp = table_edit(3);
    keys(&mut wp, "4");
    func(&mut wp, F::Tab, 11);
    keys(&mut wp, "1.5");
    wp.close_menus();
    assert!(codes(&wp).contains("[Tbl Def:I;3,1.5\",1.5\",1.5\"]"), "{}", codes(&wp));
    crate::dlg::set(false);
}

/// A click on a button while a value is typed: the value ends as typed,
/// the button is pressed (Text Columns, 2, Off: [Col Off], no `f`; 2, 3,
/// Custom Widths: the widths of three columns).
#[test]
fn click_on_a_button_ends_the_typing() {
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "2");
    click(&mut wp, " Off ", 1);
    assert!(!wp.has_screens() && codes(&wp).contains("[Col Off]") && !codes(&wp).contains("Col Def"), "{}", codes(&wp));
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "23");
    click(&mut wp, " Custom Widths... ", 1);
    let s = screen(&wp);
    assert!(s.contains("═ Custom Widths ═") && s.contains("1.83\", 0.5\", 1.83\", 0.5\", 1.83\""), "{s}");
    crate::dlg::set(false);
}

/// The radio buttons and check boxes of Text Columns, Footnote Options,
/// Endnote Options take a click.
#[test]
fn clicks_on_radio_buttons_and_check_boxes() {
    let mut wp = by_path("Layout > Columns");
    click(&mut wp, "( ) Parallel with", 1);
    assert!(screen(&wp).contains("(■) Parallel with Block Protect"), "{}", screen(&wp));
    func(&mut wp, F::Exit, 1);
    assert!(codes(&wp).contains("[Col Def:Parallel w/Block Protect;") || codes(&wp).contains("[Col Def:Par"), "{}", codes(&wp));
    let mut wp = by_path("Layout > Footnote > Options");
    click(&mut wp, "[ ] Restart Footnote", 1);
    assert!(screen(&wp).contains("[X] Restart Footnote"), "{}", screen(&wp));
    click(&mut wp, "[X] Footnotes at Bottom", 1);
    assert!(screen(&wp).contains("[ ] Footnotes at Bottom"), "{}", screen(&wp));
    func(&mut wp, F::Exit, 1);
    let o = crate::notes::opts_at(&wp.ed_ref().doc, wp.ed_ref().cursor, false);
    assert!(!o.bottom, "{}", codes(&wp));
    let mut wp = by_path("Layout > Endnote > Options");
    let s = screen(&wp);
    if let Some(l) = s.lines().find(|l| l.contains("[ ] ") || l.contains("[X] ")) {
        let w: String = l.chars().skip_while(|c| *c != '[').take(12).collect();
        let was = l.contains("[X] ");
        click(&mut wp, &w, 1);
        assert!(screen(&wp).contains(if was { "[ ] " } else { "[X] " }), "{}", screen(&wp));
    }
    crate::dlg::set(false);
}

/// Other Format, Block Protect with Block on, Cancel: the text and the
/// block as they were.
#[test]
fn other_format_cancel_keeps_the_block() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Left));
    wp.input(Input::Func(F::Block));
    wp.input(Input::Func(F::End));
    let (els, anchor, cur) = (wp.ed_ref().doc.els.clone(), wp.ed_ref().block_anchor, wp.ed_ref().cursor);
    assert!(anchor.is_some());
    assert!(crate::menubar::run_path(&mut wp, "Layout > Other"));
    keys(&mut wp, "1");
    assert!(wp.ed_ref().block_anchor.is_none() && wp.ed_ref().doc.els != els);
    wp.input(Input::Func(F::Cancel));
    assert_eq!((wp.ed_ref().doc.els.clone(), wp.ed_ref().block_anchor, wp.ed_ref().cursor), (els, anchor, cur));
    crate::dlg::set(false);
}

/// A box opened from the pull-down menus stands alone (as in 6.2): F7 or
/// Enter on OK goes back to the document, not to a box the keys of the
/// item passed through (Layout, Other: not the Format box).
#[test]
fn pull_down_boxes_stand_alone() {
    for k in [Input::Func(F::Exit), Input::Func(F::Enter)] {
        for p in ["Layout > Other", "Layout > Line", "Layout > Columns", "Layout > Footnote > Options"] {
            let mut wp = by_path(p);
            assert_eq!(wp.screens.len(), 1, "{p}");
            wp.input(k.clone());
            assert!(!wp.has_screens(), "{p} {k:?}\n{}", screen(&wp));
        }
    }
    crate::dlg::set(false);
}

/// A value entered with its number and left with Enter as it was shown
/// changes nothing (Text Columns: the widths typed stay; 2 and 3 would
/// make the columns even again).
#[test]
fn a_value_entered_and_left_as_shown_changes_nothing() {
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "w1");
    keys(&mut wp, "2\", 1\", 3\"");
    func(&mut wp, F::Enter, 1);
    func(&mut wp, F::Exit, 1);
    keys(&mut wp, "2");
    func(&mut wp, F::Enter, 1);
    keys(&mut wp, "3");
    func(&mut wp, F::Enter, 1);
    func(&mut wp, F::Exit, 1);
    assert!(codes(&wp).contains("[Col Def:Newspaper;2;1\",3\";4\",7\"]"), "{}", codes(&wp));
    // typed: as typed
    let mut wp = by_path("Layout > Columns");
    keys(&mut wp, "23");
    func(&mut wp, F::Enter, 1);
    func(&mut wp, F::Exit, 1);
    assert!(codes(&wp).contains("[Col Def:Newspaper;3;"), "{}", codes(&wp));
    crate::dlg::set(false);
}
