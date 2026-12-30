//! Round 2.0.10 (V2): small open points, each measured on the real 5.1
//! and 6.2 first (the screens of the real programs, where they are at
//! hand, in test-out/r210/t1/screens, not part of the tree).

use crate::doc::*;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn lines(wp: &Wp) -> Vec<String> {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).join("\n")
}

fn fresh(six: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(six);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

/// A screen of the real program (`<run>/Dnnn.txt`), when at hand.
fn real(run: &str, n: usize) -> Option<Vec<String>> {
    let p = format!("{}/test-out/r210/t1/screens/{run}/D{n:03}.txt", env!("CARGO_MANIFEST_DIR"));
    let s = std::fs::read_to_string(p).ok()?;
    Some(s.lines().take(25).map(|l| l.trim_end().to_string()).collect())
}

fn col(l: &str, s: &str) -> Option<usize> {
    l.find(s).map(|b| l[..b].chars().count())
}

fn text(wp: &Wp) -> String {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
}

// --------------------------------------------- 2. 5.1 Format: Document

/// 5.1 interface, Shift-F8, 3: the values at column 35, Width under
/// Display Pitch at column 25, as on the real 5.1 (row by row the same
/// but the name of the initial font, which is the printer's there).
#[test]
fn v2_format_document_of_5_1_in_its_columns() {
    let mut wp = fresh(false);
    f(&mut wp, F::Format);
    keys(&mut wp, "3");
    let l = lines(&wp);
    assert_eq!(col(&l[2], "Yes"), Some(35), "{}", screen(&wp));
    assert_eq!((col(&l[3], "Width"), col(&l[3], "0.1\"")), (Some(25), Some(35)), "{}", screen(&wp));
    assert_eq!(col(&l[9], "Printer Dependent"), Some(35));
    if let Some(r) = real("u4m", 5) {
        for k in (0..13).filter(|&k| k != 7) {
            assert_eq!(l[k], r[k], "row {k}");
        }
        assert_eq!(col(&r[7], "Courier"), col(&l[7], "Courier"));
    }
    wp.close_menus();
}

/// 5.1 interface, Initial Codes: the title as the real 5.1 shows it (two
/// spaces after the colon) and only Ln and Pos at the right, no Doc and
/// Pg; Setup's Initial Codes (the real 5.1 titles both alike) keeps the
/// words that say they are for all new documents.
#[test]
fn v2_initial_codes_title_of_5_1() {
    let mut wp = fresh(false);
    f(&mut wp, F::Format);
    keys(&mut wp, "32");
    let s = screen(&wp);
    let t = s.lines().find(|l| l.starts_with("Initial Codes")).unwrap_or_else(|| panic!("{s}")).to_string();
    assert!(t.starts_with("Initial Codes:  Press Exit when done") && t.ends_with("Ln 1\" Pos 1\"") && !t.contains("Doc"), "{t}");
    f(&mut wp, F::Exit);
    wp.close_menus();
    crate::setup::edit_initial_codes(&mut wp);
    let s = screen(&wp);
    assert!(s.contains("Initial Codes (all new documents):  Press Exit when done") && !s.contains("Doc 1"), "{s}");
    f(&mut wp, F::Exit);
    wp.close_menus();
    // a footnote keeps its Doc and Pg (the real 5.1 shows them there)
    keys(&mut wp, "x");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    assert!(lines(&wp)[24].contains("Doc 1 Pg 1"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    // 6.2: its own words (round 2.0.14, as its other editing screens)
    let mut wp = fresh(true);
    f(&mut wp, F::Format);
    keys(&mut wp, "41");
    assert!(screen(&wp).contains("Initial Codes:  Press F7 when done.") && !screen(&wp).contains("Press Exit"), "{}", screen(&wp));
    wp.close_menus();
    crate::dlg::set(false);
}

// ---------------------------------------- 3. Print in the sub-editors

/// Shift-F7 in a footnote, endnote, header, a style's codes or a box's
/// text: nothing at all, no message (the real 5.1 in each; the real 6.2 in
/// a footnote and a header); the 6 typed after it is text.
#[test]
fn v2_print_does_nothing_in_a_sub_editor() {
    for six in [false, true] {
        for title in ["Footnote", "Endnote", "Header A", "Footer B", "Style", "Box"] {
            let mut wp = fresh(six);
            keys(&mut wp, "abc");
            crate::subedit::open(&mut wp, title, vec![], false, |_, _| {});
            let depth = wp.screens.len();
            keys(&mut wp, "n");
            f(&mut wp, F::Print);
            assert_eq!(wp.screens.len(), depth, "{six} {title}:\n{}", screen(&wp));
            assert!(wp.message.is_none(), "{six} {title}: {:?}", wp.message);
            keys(&mut wp, "6");
            assert_eq!(text(&wp), "n6", "{six} {title}");
            f(&mut wp, F::Exit);
        }
        // by the keys: Ctrl-F7, 1, 1 (5.1 and 6.2)
        let mut wp = fresh(six);
        keys(&mut wp, "abc");
        f(&mut wp, F::Footnote);
        keys(&mut wp, "11");
        assert!(wp.in_sub_editor());
        let depth = wp.screens.len();
        f(&mut wp, F::Print);
        assert_eq!(wp.screens.len(), depth, "{six}:\n{}", screen(&wp));
        f(&mut wp, F::Exit);
        // in the text Print opens as before
        assert!(!wp.in_sub_editor());
        f(&mut wp, F::Print);
        assert!(wp.has_screens());
        wp.close_menus();
    }
    crate::dlg::set(false);
}

// --------------------------------------- 4. Character Format of 6.2

/// Shift-F8, 6 in the 6.2 interface: the box at rows 2 to 22, as on the
/// real 6.2 (V of this program takes the blank line below 6); row by row
/// the same as the real screen but that line.
#[test]
fn v2_character_format_box_where_6_2_has_it() {
    let mut wp = fresh(true);
    keys(&mut wp, "x");
    f(&mut wp, F::Format);
    keys(&mut wp, "6");
    let l = lines(&wp);
    assert!(l[2].contains("═ Character Format ═") && l[22].contains('╚') && !l[23].contains('╚'), "{}", screen(&wp));
    assert!(l[16].contains("V. Convert Overstrike") && l[17].contains("7. Special Codes"), "{}", screen(&wp));
    if let Some(r) = real("u4g", 0) {
        for k in (2..23).filter(|&k| k != 16) {
            assert_eq!(l[k], r[k], "row {k}");
        }
    }
    wp.close_menus();
    crate::dlg::set(false);
}

// ----------------------------------------- 6. Font, Print Color of 6.2

/// The Font menu of 6.2, Print Color: the box Color Selection, as
/// Ctrl-F8, C; Select puts the colour in at the cursor.
#[test]
fn v2_font_menu_print_color_is_color_selection() {
    let mut wp = fresh(true);
    keys(&mut wp, "x");
    assert!(crate::menubar::run_path(&mut wp, "Font > Print Color"));
    assert!(screen(&wp).contains("═ Color Selection ═"), "{}", screen(&wp));
    // (Red, the second of the palette)
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::Color(..))))), "{:?}\n{}", wp.ed_ref().doc.els, screen(&wp));
    wp.close_menus();
    crate::dlg::set(false);
}

// ------------------------------------------- 7. the return address

/// The return address kept for envelopes keeps every character: `|` and
/// `\` of the text come back as they were; values of earlier versions
/// read as before.
#[test]
fn v2_return_address_keeps_bars_and_backslashes() {
    use crate::settings::{pack_lines, unpack_lines};
    for text in ["Maria | Co.\n1 Main St", "a\\b\nc\\|d\\", "x||y\n\n|", ""] {
        let v = pack_lines(text);
        assert!(!v.contains('\n'), "{v}");
        assert_eq!(unpack_lines(&v), text, "{v}");
    }
    assert_eq!(unpack_lines("Maria Sender|1 Sender Street"), "Maria Sender\n1 Sender Street");
    assert_eq!(unpack_lines("C:\\x|y"), "C:\\x\ny");
    // through the settings file
    let mut s = crate::settings::Settings::default();
    s.envelope_return = pack_lines("A | B\nC");
    let back = crate::settings::Settings::parse(&s.text());
    assert_eq!(unpack_lines(&back.envelope_return), "A | B\nC");
}

// ---------------------------------------------- 8. the status line of 6.2

/// 6.2 interface, Status Line Filename (the default): a document without
/// a name shows the font at the left, as the real 6.2 does, one with a
/// name its name; Nothing shows nothing.  The 5.1 interface as before.
#[test]
fn v2_status_line_of_6_2_shows_the_font_until_the_document_has_a_name() {
    let last = |wp: &Wp| lines(wp)[24].clone();
    let mut wp = fresh(true);
    keys(&mut wp, "Hello");
    let font = crate::setup::status_font_name(wp.ed_ref());
    assert!(wp.settings.filename_on_status && !wp.settings.status_font);
    assert!(last(&wp).starts_with(&font) && font.ends_with("12pt"), "{}", last(&wp));
    wp.ed().path = Some(std::path::PathBuf::from("C:\\docs\\v2s.wpd"));
    assert!(last(&wp).starts_with("C:\\docs\\v2s.wpd"), "{}", last(&wp));
    wp.ed().path = None;
    wp.settings.filename_on_status = false;
    assert!(last(&wp).starts_with("   "), "{}", last(&wp));
    let mut wp = fresh(false);
    keys(&mut wp, "Hello");
    assert!(!last(&wp).contains("pt "), "{}", last(&wp));
    crate::dlg::set(false);
}

// ------------------------------------- 9. centred with dot leader

fn codes(wp: &Wp) -> String {
    wp.ed_ref().doc.els.iter().map(|e| match e {
        El::Ch(c) => c.to_string(),
        El::Code(c) => crate::reveal::code_text(c),
    }).collect()
}

/// Shift-F6 twice: the line centred with dots from the margin, one code
/// `[Dot Center]`; in the 5.1 interface the dots on the odd columns, in
/// 6.2 on the even ones, as the real programs show them (cell for cell
/// against their screens where at hand).
#[test]
fn v2_center_twice_makes_a_dot_leader() {
    for six in [false, true] {
        let mut wp = fresh(six);
        keys(&mut wp, "Plain");
        f(&mut wp, F::Center);
        keys(&mut wp, "Mid");
        f(&mut wp, F::Enter);
        f(&mut wp, F::Center);
        f(&mut wp, F::Center);
        keys(&mut wp, "Title");
        f(&mut wp, F::Enter);
        assert_eq!(codes(&wp), "Plain[Center]Mid[HRt][Dot Center]Title[HRt]", "{six}");
        let l = lines(&wp);
        let top = usize::from(six);
        // (the text from where the screen shows the left edge of the paper)
        let off = col(&l[top], "Plain").unwrap();
        let l: Vec<String> = l.iter().map(|x| x.chars().skip(off).collect()).collect();
        let dots = if six { ". . . . . . . . . . . . . . . Title" } else { " . . . . . . . . . . . . . . .Title" };
        assert_eq!(l[top + 1], dots, "{six}\n{}", screen(&wp));
        assert_eq!(l[top], "Plain                          Mid", "{six}");
        if let Some(r) = real(if six { "v2ctr62b" } else { "v2ctr2" }, 0) {
            assert_eq!(l[top..top + 2], r[top..top + 2], "{six}");
        }
        crate::dlg::set(false);
    }
}

/// The code in the files: 5.1 `C1 F0` (centre `E0` with bit 0x10), 6.x
/// `E0 42` (centre 0x40 with bit 2), our own `Ctr|D`; read back as it
/// was.  A version before 2.0.10 reads each as a plain centre: `C1 F0`
/// has the bits of a centre, `E0 42` the type of one, and `Ctr|D` begins
/// with `Ctr` (the rest of the line is not read there).  The files the
/// real programs saved (when at hand) come in with the code.  A dot
/// leader flush right comes back from a 6.x file too.
#[test]
fn v2_center_with_dot_leader_in_the_files() {
    let mut d = Document::new();
    d.els = vec![El::Code(Code::CenterDot), El::Ch('T'), El::Code(Code::HRt), El::Code(Code::Center), El::Ch('M'), El::Code(Code::HRt), El::Ch('x'), El::Code(Code::FlushRightDot), El::Ch('R')];
    let has = |d: &Document, c: &Code| d.els.iter().any(|e| e == &El::Code(c.clone()));
    // ours
    let s = crate::stream::write(&d);
    assert!(s.lines().any(|l| l == "kCtr|D") && s.lines().any(|l| l == "kCtr"), "{s}");
    assert_eq!(crate::stream::read(&s).unwrap().els, d.els);
    // 5.1
    let b = crate::wp5w::write(&d);
    assert!(b.windows(2).any(|w| w == [0xC1, 0xF0]) && b.windows(2).any(|w| w == [0xC1, 0xE0]));
    let back = crate::fileio::load_bytes(std::path::Path::new("v2.wp5"), &b, 0).unwrap();
    assert!(has(&back, &Code::CenterDot) && has(&back, &Code::Center) && has(&back, &Code::FlushRightDot), "{:?}", back.els);
    // 6.x
    let b = crate::fmt_wp6w::write(&d);
    assert!(b.windows(2).any(|w| w == [0xE0, 0x42]) && b.windows(2).any(|w| w == [0xE0, 0x40]));
    let back = crate::fileio::load_bytes(std::path::Path::new("v2.wpd"), &b, 0).unwrap();
    assert!(has(&back, &Code::CenterDot) && has(&back, &Code::Center) && has(&back, &Code::FlushRightDot), "{:?}", back.els);
    // a document without it: no trace of it
    let plain = Document { els: d.els.iter().filter(|e| **e != El::Code(Code::CenterDot)).cloned().collect(), ..Document::new() };
    assert!(!crate::stream::write(&plain).contains("Ctr|D"));
    assert!(!crate::wp5w::write(&plain).windows(2).any(|w| w == [0xC1, 0xF0]));
    // the files of the real programs
    let dir = format!("{}/test-out/r210/t1", env!("CARGO_MANIFEST_DIR"));
    for p in [format!("{dir}/run51_v2ctr/c/V2C.WP"), format!("{dir}/run62_v2ct62/i/V2C.WPD")] {
        if let Ok(b) = std::fs::read(&p) {
            let d = crate::fileio::load_bytes(std::path::Path::new(&p), &b, 0).unwrap();
            assert!(has(&d, &Code::CenterDot) && has(&d, &Code::Center), "{p}: {:?}", d.els);
        }
    }
}
