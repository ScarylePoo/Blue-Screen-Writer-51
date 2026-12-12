//! Round 2.0.10 (U6): the Drop Cap and Graphics Line boxes of the 6.2
//! interface, as measured on the real 6.2, and what they set reaching the
//! codes, the layout, the page and the files.  Where the screens of the
//! real program are at hand (test-out/r210/t1/screens, not part of the
//! tree) the boxes are compared with them cell by cell.

use crate::doc::*;
use crate::fmt::{DropOpt, Fmt};
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn lines(wp: &Wp) -> Vec<String> {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).iter().map(|l| l.trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn fresh(text: &str) -> Wp {
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    for c in text.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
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

fn done(wp: &mut Wp) {
    wp.close_menus();
    crate::dlg::set(false);
}

/// Cells `c0..c1` of lines `r0..r1`.
fn part(l: &[String], r0: usize, r1: usize, c0: usize, c1: usize) -> Vec<String> {
    l[r0..r1].iter().map(|s| s.chars().skip(c0).take(c1 - c0).collect::<String>().trim_end().to_string()).collect()
}

/// The same part of a screen of the real 6.2 (`<run>/Dnnn.txt`), when
/// those screens are at hand.
fn real(run: &str, n: usize, r0: usize, r1: usize, c0: usize, c1: usize) -> Option<Vec<String>> {
    let p = format!("{}/test-out/r210/t1/screens/{run}/D{n:03}.txt", env!("CARGO_MANIFEST_DIR"));
    let s = std::fs::read_to_string(p).ok()?;
    let l: Vec<String> = s.lines().map(|l| format!("{l:<80}")).collect();
    (l.len() >= r1).then(|| part(&l, r0, r1, c0, c1))
}

/// Column of `s` in line `r` (in characters).
fn col(l: &[String], r: usize, s: &str) -> Option<usize> {
    l[r].find(s).map(|b| l[r][..b].chars().count())
}

fn row(l: &[String], s: &str) -> usize {
    l.iter().position(|x| x.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", l.join("\n")))
}

fn codes(wp: &Wp) -> String {
    wp.ed_ref().doc.els.iter().filter_map(|e| e.code().map(crate::reveal::code_text)).collect::<Vec<_>>().join("")
}

fn glines(wp: &Wp) -> Vec<crate::gfx::GLine> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::GLine(l)) = e { Some(l.clone()) } else { None }).collect()
}

fn is_dim(wp: &Wp, r: usize, c: usize) -> bool {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells[r * wp.cols + c].fg == crate::dlg::dim().fg
}

// ------------------------------------------------------------ Drop Cap

/// Shift-F8, 6, 8: the box Drop Cap over Character Format, where the real
/// 6.2 has it (rows 7-17, columns 18-62), with its two pictures.
#[test]
fn u6_drop_cap_box_as_6_2() {
    let mut wp = fresh("Hello world");
    f(&mut wp, F::Format);
    keys(&mut wp, "68");
    let l = lines(&wp);
    let top = row(&l, "═ Drop Cap ═");
    assert_eq!((top, col(&l, top, "╔")), (7, Some(18)), "{}", screen(&wp));
    assert_eq!(col(&l, 17, "╚"), Some(18));
    assert_eq!((col(&l, 14, "1. In Text"), col(&l, 14, "2. In Margin")), (Some(20), Some(43)));
    assert_eq!([col(&l, 16, "Edit..."), col(&l, 16, "Use Previous"), col(&l, 16, "Off "), col(&l, 16, "Cancel")], [Some(21), Some(31), Some(46), Some(53)]);
    assert!(l[9].contains("│ ▄  ▄ ▄▄▄▄▄▄▄▄▄ │") && l[12].contains("│      ▄▄▄▄▄▄▄▄▄ │"), "{}", screen(&wp));
    if let Some(r) = real("dc1", 0, 7, 18, 19, 63) {
        assert_eq!(part(&l, 7, 18, 19, 63), r);
    }
    // 1 In Text: the code at the start of the paragraph, back to Character Format
    keys(&mut wp, "1");
    assert_eq!(codes(&wp), "[Drop Cap:3]");
    assert!(matches!(wp.ed_ref().doc.els[0], El::Code(Code::Fmt(Fmt::DropCap { lines: 3, margin: false }))));
    assert!(screen(&wp).contains("Character Format") && !screen(&wp).contains("═ Drop Cap ═"), "{}", screen(&wp));
    // M: In Margin
    keys(&mut wp, "8m");
    assert_eq!(codes(&wp), "[Drop Cap:3,Margin]");
    // O: Off takes it away
    keys(&mut wp, "8o");
    assert_eq!(codes(&wp), "");
    // F7 and Esc: back to Character Format, nothing inserted
    keys(&mut wp, "8");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Character Format") && !screen(&wp).contains("═ Drop Cap ═"));
    keys(&mut wp, "8");
    f(&mut wp, F::Esc);
    assert!(screen(&wp).contains("Character Format") && codes(&wp).is_empty());
    done(&mut wp);
}

/// Use Previous: with no drop cap before, nothing happens and the box
/// stays (as in 6.2); else the paragraph gets the one before.
#[test]
fn u6_drop_cap_use_previous() {
    let mut wp = fresh("First para\nSecond para");
    f(&mut wp, F::Format);
    keys(&mut wp, "68u");
    assert!(screen(&wp).contains("═ Drop Cap ═"), "{}", screen(&wp));
    assert_eq!(codes(&wp), "[HRt]");
    done(&mut wp);
    let mut wp = fresh("First para\nSecond para");
    wp.ed().cursor = 0;
    crate::extras::set_drop_opt(wp.ed(), 4, false, DropOpt { chars: 2, ..Default::default() });
    let n = wp.ed_ref().doc.els.len();
    wp.ed().cursor = n;
    f(&mut wp, F::Format);
    keys(&mut wp, "68u");
    assert_eq!(codes(&wp), "[Drop Cap Def:2 Chars][Drop Cap:4][HRt][Drop Cap:4]");
    done(&mut wp);
}

/// Edit...: Edit Drop Cap Definition with its three groups where the
/// real 6.2 has it (rows 3-20, columns 9-68); what this program does not
/// have is dim and answers no key.
#[test]
fn u6_edit_drop_cap_definition_as_6_2() {
    let mut wp = fresh("Hello world");
    f(&mut wp, F::Format);
    keys(&mut wp, "68e");
    let l = lines(&wp);
    let top = row(&l, "═ Edit Drop Cap Definition ═");
    assert_eq!((top, col(&l, top, "╔")), (3, Some(9)), "{}", screen(&wp));
    assert_eq!(col(&l, 20, "╚"), Some(9), "{}", screen(&wp));
    for (r, s) in [(4, "┌─Size"), (9, "┌─Position"), (14, "┌─Adjustments")] {
        assert_eq!(col(&l, r, s), Some(11), "{s}\n{}", screen(&wp));
    }
    assert_eq!((col(&l, 5, "1. Number"), col(&l, 5, "1  "), col(&l, 5, "▲▼")), (Some(13), Some(53), Some(60)));
    assert_eq!(col(&l, 12, "[No    ↕]"), Some(39));
    assert_eq!([col(&l, 19, "Font..."), col(&l, 19, "Border/Fill..."), col(&l, 19, "OK"), col(&l, 19, "Cancel")], [Some(13), Some(23), Some(51), Some(59)]);
    if let Some(r) = real("dc4", 0, 3, 21, 9, 69) {
        assert_eq!(part(&l, 3, 21, 9, 69), r);
    }
    assert!(is_dim(&wp, 11, 16), "Adjust Paragraph Text Down dim");
    assert!(is_dim(&wp, 16, 19), "Allow for Descender dim");
    assert!(!is_dim(&wp, 10, 16), "Move Into Margin");
    // the dim items and Border/Fill take no key
    keys(&mut wp, "58b");
    let s = screen(&wp);
    assert!(s.contains("═ Edit Drop Cap Definition ═") && s.contains("[ ] Allow for Descender"), "{s}");
    // Esc: nothing changes, back to Character Format
    f(&mut wp, F::Esc);
    assert!(screen(&wp).contains("Character Format") && codes(&wp).is_empty(), "{}", screen(&wp));
    done(&mut wp);
}

/// Every setting the definition can hold reaches the codes; OK gives the
/// paragraph its drop cap (6.2: Edit, OK inserts [Drop Cap]).
#[test]
fn u6_edit_drop_cap_settings_reach_the_code() {
    let mut wp = fresh("Hello world, a paragraph long enough to go on beside the cap for some lines of text.");
    f(&mut wp, F::Format);
    keys(&mut wp, "68e");
    // 3 Height 4; 1 two characters (with the arrow)
    keys(&mut wp, "34");
    f(&mut wp, F::Enter);
    keys(&mut wp, "1");
    f(&mut wp, F::Up);
    f(&mut wp, F::Enter);
    // 4 into the margin 40 %
    keys(&mut wp, "440");
    f(&mut wp, F::Enter);
    // 6 Shift Right 0.1": the distance beside the list
    keys(&mut wp, "6");
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    keys(&mut wp, "0.1\"");
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    assert_eq!((col(&l, 12, "[Right ↕]"), col(&l, 12, "0.1\"")), (Some(39), Some(53)), "{}", screen(&wp));
    // 7 no wrap
    keys(&mut wp, "7");
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "[Drop Cap Def:2 Chars;40% in Margin;No Wrap;Shift Right 0.1\"][Drop Cap:4]", "{}", screen(&wp));
    assert!(screen(&wp).contains("Character Format"), "{}", screen(&wp));
    // the box shows it again; 2 First Word dims 1; 4 at 100: In Margin; Shift Left
    keys(&mut wp, "8e");
    let s = screen(&wp);
    assert!(s.contains("Height in Lines:                     4.0") && s.contains("[Right ↕]") && s.contains("[ ] Wrap Text"), "{s}");
    keys(&mut wp, "2");
    assert!(is_dim(&wp, 5, 16), "1 dim with First Word");
    keys(&mut wp, "4100");
    f(&mut wp, F::Enter);
    keys(&mut wp, "6");
    f(&mut wp, F::Up);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "[Drop Cap Def:First Word;No Wrap;Shift Left 0.1\"][Drop Cap:4,Margin]", "{}", screen(&wp));
    // a value it cannot take is refused with a word, the old one stays
    keys(&mut wp, "8e3");
    keys(&mut wp, "12");
    f(&mut wp, F::Enter);
    assert_eq!(wp.message.as_deref(), Some("A drop cap is 2 to 9 lines high"));
    // (it stays in the field to be put right; Esc there: the old value)
    assert!(screen(&wp).contains("Height in Lines:                     12"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    assert!(screen(&wp).contains("Height in Lines:                     4.0"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    done(&mut wp);
}

/// Font...: Drop Cap Font where the real 6.2 has it (rows 4-20, columns
/// 10-67): the font, the appearance, the Resulting Font; Color... dim.
#[test]
fn u6_drop_cap_font_box() {
    let mut wp = fresh("Hello world");
    f(&mut wp, F::Format);
    keys(&mut wp, "68ef");
    let l = lines(&wp);
    let top = row(&l, "═ Drop Cap Font ═");
    assert_eq!((top, col(&l, top, "╔")), (4, Some(10)), "{}", screen(&wp));
    assert_eq!(col(&l, 20, "╚"), Some(10), "{}", screen(&wp));
    assert_eq!((col(&l, 7, "1. Font [ "), col(&l, 7, "↓]")), (Some(14), Some(62)), "{}", screen(&wp));
    assert_eq!(col(&l, 10, "2. Appearance"), Some(14));
    assert_eq!([col(&l, 11, "[ ] Bold"), col(&l, 11, "[ ] Italics"), col(&l, 11, "[ ] Small Caps")], [Some(16), Some(35), Some(50)]);
    assert_eq!([col(&l, 13, "[ ] Dbl Undline"), col(&l, 13, "[ ] Shadow"), col(&l, 13, "[ ] Strikeout")], [Some(16), Some(35), Some(50)]);
    assert_eq!(col(&l, 16, "─Resulting Font"), Some(13), "{}", screen(&wp));
    assert_eq!([col(&l, 19, "Normal"), col(&l, 19, "Color..."), col(&l, 19, "OK"), col(&l, 19, "Cancel")], [Some(14), Some(24), Some(50), Some(58)]);
    // (the font names of the two machines differ: the appearance and below)
    if let Some(r) = real("dc4", 2, 9, 15, 10, 68) {
        assert_eq!(part(&l, 9, 15, 10, 68), r);
    }
    // 2 then 1: Bold; 2 then C: Small Caps; the resulting font says so
    keys(&mut wp, "21");
    keys(&mut wp, "2c");
    let s = screen(&wp);
    assert!(s.contains("[X] Bold") && s.contains("[X] Small Caps"), "{s}");
    // Normal takes them away; then Bold again
    keys(&mut wp, "n21");
    assert!(screen(&wp).contains("[ ] Small Caps") && screen(&wp).contains("[X] Bold"));
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Edit Drop Cap Definition ═"), "F7: back to the definition {}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "[Drop Cap Def:BOLD][Drop Cap:3]", "{}", screen(&wp));
    // Esc in the font box: nothing of it stays
    keys(&mut wp, "8ef22");
    f(&mut wp, F::Esc);
    assert!(screen(&wp).contains("═ Edit Drop Cap Definition ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "[Drop Cap Def:BOLD][Drop Cap:3]");
    done(&mut wp);
}

/// Shift Text Left/Right moves the text beside the cap on the screen and
/// the page; the program's files keep it (a definition without one is
/// written as before); Word and RTF get the room; 6.x files say they
/// lose it.  An old `[Drop Cap:3]` lays out as it did.
#[test]
fn u6_drop_cap_shift_reaches_layout_and_files() {
    let text = "Once upon a time there was a paragraph long enough to stand beside a drop cap for three lines and more of them.";
    let doc = |shift: Option<i32>| {
        let mut d = Document::new();
        (d.init.page_width, d.init.page_height, d.init.justify) = (10200, 13200, Justify::Left);
        (d.init.left, d.init.right, d.init.top, d.init.bottom) = (1200, 1200, 1200, 1200);
        if let Some(shift) = shift {
            d.els.push(El::Code(Code::Fmt(Fmt::DropCapOpt(Box::new(DropOpt { shift, ..Default::default() })))));
        }
        d.els.push(El::Code(Code::Fmt(Fmt::DropCap { lines: 3, margin: false })));
        d.els.extend(text.chars().map(El::Ch));
        d
    };
    let m = crate::layout::MonoMetrics;
    let x2 = |d: &Document| {
        let l = crate::layout::layout(d, &m);
        l.lines[1].caret_of(l.lines[1].start).1
    };
    let (a, b, c) = (x2(&doc(Some(0))), x2(&doc(Some(120))), x2(&doc(Some(-60))));
    assert_eq!(b - a, 120);
    assert_eq!(a - c, 60);
    assert_eq!(x2(&doc(None)), a, "an old drop cap as before");
    // on the page: the second line's text
    let first_x = |d: &Document| {
        let l = crate::layout::layout(d, &m);
        let p = crate::page::build_pages(d, &l, &m);
        let y1 = p[0].runs.iter().filter(|r| r.size_cpt < 2000).map(|r| r.y).collect::<std::collections::BTreeSet<_>>().into_iter().nth(1).unwrap();
        p[0].runs.iter().filter(|r| r.size_cpt < 2000 && r.y == y1).map(|r| r.x).min().unwrap()
    };
    assert_eq!(first_x(&doc(Some(120))) - first_x(&doc(Some(0))), 120);
    // the program's files
    let c1 = Code::Fmt(Fmt::DropCapOpt(Box::new(DropOpt { shift: -60, chars: 2, ..Default::default() })));
    assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&c1)), Some(c1));
    let plain = crate::stream::code_to_str(&Code::Fmt(Fmt::DropCapOpt(Box::new(DropOpt { chars: 2, ..Default::default() }))));
    let old = crate::stream::code_to_str(&Code::Fmt(Fmt::DropCapOpt(Box::new(DropOpt { chars: 2, shift: 0, ..Default::default() }))));
    assert_eq!(plain, old);
    assert!(!crate::stream::code_to_str(&Code::Fmt(Fmt::DropCapOpt(Box::new(DropOpt { shift: 60, ..Default::default() })))).eq(&plain));
    // Word, RTF; 6.x
    let docx = crate::docx::document_xml(&doc(Some(120)), &mut crate::docx::Parts::default());
    assert!(docx.contains("w:hSpace=\"144\""), "{docx}");
    let rtf = crate::export::to_rtf(&doc(Some(120)));
    assert!(rtf.contains("\\dfrmtxtx144"), "{rtf}");
    let (_, lost) = crate::fmt_wp6w::report(&doc(Some(120)));
    assert!(lost.iter().any(|l| l.contains("shift of the text beside a drop cap")), "{lost:?}");
    let (_, lost) = crate::fmt_wp6w::report(&doc(Some(0)));
    assert!(!lost.iter().any(|l| l.contains("shift")), "{lost:?}");
}

// ------------------------------------------------------------ Graphics Lines

/// Alt-F9, 2, 1: one box Create Graphics Line with the eight items of
/// 6.2, where the real 6.2 has it (rows 2-22, columns 4-73), and its
/// defaults for a horizontal line.
#[test]
fn u6_create_graphics_line_as_6_2() {
    let mut wp = fresh("");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "21");
    let l = lines(&wp);
    let top = row(&l, "═ Create Graphics Line ═");
    assert_eq!((top, col(&l, top, "╔")), (2, Some(4)), "{}", screen(&wp));
    assert_eq!(col(&l, 22, "╚"), Some(4));
    for (r, s) in [(4, "1. Line Orientation     [Horizontal      ↕]"), (6, "2. Horizontal Position  [Full            ↕]"), (7, "3. Vertical Position    [Baseline        ↕]"), (9, "4. Thickness            [Auto            ↕]"), (11, "5. Length:              6.5\""), (13, "6. Line Style...        Single Line"), (15, "7. Color"), (19, "8. Spacing...           0\", 0\"")] {
        assert_eq!(col(&l, r, s), Some(8), "{s}\n{}", screen(&wp));
    }
    assert_eq!((col(&l, 16, "(■) Use Line Style Color"), col(&l, 17, "( ) Choose Color...")), (Some(14), Some(14)));
    assert_eq!((col(&l, 21, "OK"), col(&l, 21, "Cancel")), (Some(56), Some(64)));
    if let Some(r) = real("g1", 2, 2, 23, 4, 74) {
        assert_eq!(part(&l, 2, 23, 4, 74), r);
    }
    assert!(is_dim(&wp, 11, 11), "Length dim while Full");
    // 2: the choices of 6.2
    keys(&mut wp, "2");
    let s = screen(&wp);
    for c in ["Set", "Left", "Right", "Centered", "Full"] {
        assert!(s.contains(c), "{c}: {s}");
    }
    f(&mut wp, F::Esc);
    // F7: the line of 6.2's defaults
    f(&mut wp, F::Exit);
    let g = glines(&wp);
    assert_eq!(g.len(), 1, "{}", screen(&wp));
    assert!(!g[0].vertical && g[0].halign == 3 && g[0].valign == 0 && g[0].space == 0 && g[0].space2.is_none(), "{g:?}");
    assert_eq!(g[0].width, crate::linefill::pen_natural_width(&[], g[0].pen));
    done(&mut wp);
}

/// Line Orientation Vertical: 6.2's defaults of a vertical line (Left,
/// Full, 9", Spacing 0.125") and its choices; Spacing... the box of a
/// vertical line, typed at once; the distance reaches the page.
#[test]
fn u6_vertical_line_defaults_and_spacing() {
    let mut wp = fresh("");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "21");
    keys(&mut wp, "1");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    if let Some(r) = real("u6d", 5, 2, 23, 5, 74) {
        // (the real screen is of Edit; the items are the same)
        assert_eq!(part(&l, 3, 21, 5, 74), r[1..19].to_vec());
    }
    let s = screen(&wp);
    assert!(s.contains("[Vertical        ↕]") && s.contains("[Left            ↕]") && s.contains("[Full            ↕]") && s.contains("5. Length:              9\"") && s.contains("8. Spacing...           0.125\""), "{s}");
    keys(&mut wp, "3");
    let s = screen(&wp);
    for c in ["Set", "Top", "Bottom", "Centered", "Full"] {
        assert!(s.contains(c), "{c}: {s}");
    }
    f(&mut wp, F::Esc);
    keys(&mut wp, "2");
    assert!(!screen(&wp).contains("Between Columns"));
    f(&mut wp, F::Esc);
    keys(&mut wp, "8");
    let l = lines(&wp);
    let top = row(&l, "═ Vertical Graphics Line Spacing ═");
    assert_eq!((top, col(&l, top, "╔")), (9, Some(19)), "{}", screen(&wp));
    // typed at once: 0.2"
    keys(&mut wp, "0.2");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("8. Spacing...           0.2\""), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    let g = glines(&wp);
    assert!(g[0].vertical && g[0].halign == 0 && g[0].valign == 0 && g[0].space2 == Some(240), "{g:?}");
    // on the page: 0.2" left of the left margin
    let d = &wp.ed_ref().doc;
    let m = crate::layout::MonoMetrics;
    let pages = crate::page::build_pages(d, &crate::layout::layout(d, &m), &m);
    assert!(pages[0].rules.iter().any(|r| r.0 + r.2 == d.init.left - 240 || r.0 == d.init.left - 240 - g[0].width), "{:?} {}", pages[0].rules, d.init.left);
    done(&mut wp);
}

/// Thickness Set, Length, a position Set, Spacing above and below: each
/// reaches the code, the program's files and the layout.
#[test]
fn u6_line_settings_reach_the_code() {
    let mut wp = fresh("");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "21");
    // 4 Thickness Set: the measure beside it (6.2: 0.013")
    keys(&mut wp, "4");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    assert_eq!(col(&l, 9, "0.013\""), Some(52), "{}", screen(&wp));
    keys(&mut wp, "0.05");
    f(&mut wp, F::Enter);
    // 2 Left; 5 Length 3"
    keys(&mut wp, "2");
    f(&mut wp, F::Up);
    f(&mut wp, F::Up);
    f(&mut wp, F::Up);
    f(&mut wp, F::Enter);
    assert!(!is_dim(&wp, 11, 11), "Length with Left");
    keys(&mut wp, "53");
    f(&mut wp, F::Enter);
    // 3 Vertical Position Set, 2"
    keys(&mut wp, "3");
    f(&mut wp, F::Up);
    f(&mut wp, F::Enter);
    keys(&mut wp, "2");
    f(&mut wp, F::Enter);
    // 8 Spacing above and below
    keys(&mut wp, "8");
    let l = lines(&wp);
    let top = row(&l, "═ Horizontal Graphics Line Spacing ═");
    assert_eq!((top, col(&l, top, "╔")), (8, Some(17)), "{}", screen(&wp));
    if let Some(r) = real("g3", 4, 8, 16, 16, 62) {
        assert_eq!(part(&l, 8, 16, 16, 62), r);
    }
    keys(&mut wp, "10.1");
    f(&mut wp, F::Enter);
    keys(&mut wp, "20.2");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("8. Spacing...           0.1\", 0.2\""), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    let g = glines(&wp);
    let l = &g[0];
    assert_eq!((l.width, l.halign, l.length, l.valign, l.y, l.space, l.space2), (60, 0, 3600, 4, 2400, 120, Some(240)), "{l:?}");
    // kept in the program's files
    let c = Code::GLine(l.clone());
    assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&c)), Some(c));
    done(&mut wp);
    // on the base line: as high as the line and both spacings
    let mut d = Document::new();
    d.els.push(El::Code(Code::GLine(crate::gfx::GLine { space: 120, space2: Some(240), width: 20, ..crate::gfx::GLine::new(false, 0) })));
    d.els.push(El::Code(Code::HRt));
    d.els.extend("x".chars().map(El::Ch));
    let lay = crate::layout::layout(&d, &crate::layout::MonoMetrics);
    let one = |d: &Document| {
        let l = crate::layout::layout(d, &crate::layout::MonoMetrics);
        l.lines[1].y - l.lines[0].y
    };
    let mut same = d.clone();
    if let El::Code(Code::GLine(g)) = &mut same.els[0] {
        g.space2 = None;
    }
    assert_eq!(one(&d) - one(&same), 120, "{:?}", lay.lines.iter().map(|l| l.y).collect::<Vec<_>>());
}

/// 6 Line Style...: the Line Styles list; Auto thickness follows the
/// style.  7 Color: Choose Color... opens Color Selection; Use Line Style
/// Color goes back.
#[test]
fn u6_line_style_and_color() {
    let mut wp = fresh("");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "216");
    let s = screen(&wp);
    assert!(s.contains("Line Styles") && s.contains("Single Line") && s.contains("Double Line") && s.contains("Thick Line"), "{s}");
    // Down to Thick (Single, Double, Dashed, Dotted, Thick), Enter
    for _ in 0..4 {
        f(&mut wp, F::Down);
    }
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("6. Line Style...        Thick Line"), "{}", screen(&wp));
    keys(&mut wp, "7c");
    assert!(screen(&wp).contains("Color Selection"), "{}", screen(&wp));
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    let s = screen(&wp);
    assert!(s.contains("(■) Choose Color...") && s.contains("( ) Use Line Style Color"), "{s}");
    f(&mut wp, F::Exit);
    let g = glines(&wp);
    assert_eq!(g[0].pen.style, 5, "{g:?}");
    assert!(g[0].pen.color.is_some(), "{g:?}");
    assert_eq!(g[0].width, crate::linefill::pen_natural_width(&[], g[0].pen));
    // Edit it: Use Line Style Color
    f(&mut wp, F::Graphics);
    keys(&mut wp, "22");
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("═ Edit Graphics Line ═"), "{}", screen(&wp));
    keys(&mut wp, "7u");
    f(&mut wp, F::Exit);
    assert!(glines(&wp)[0].pen.color.is_none(), "{:?}", glines(&wp));
    done(&mut wp);
}

/// Alt-F9, 2, 2: Select Graphics Line To Edit (the number of the line
/// before the cursor), then Edit Graphics Line with Previous and Next.
#[test]
fn u6_edit_graphics_line_as_6_2() {
    let mut wp = fresh("");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "21");
    f(&mut wp, F::Exit);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Graphics);
    keys(&mut wp, "211");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(glines(&wp).len(), 2);
    f(&mut wp, F::Graphics);
    keys(&mut wp, "22");
    let l = lines(&wp);
    let top = row(&l, "═ Select Graphics Line To Edit ═");
    assert_eq!((top, col(&l, top, "╔")), (7, Some(17)), "{}", screen(&wp));
    assert_eq!(col(&l, 9, "1. (■) Graphics Line Number:  2"), Some(19), "{}", screen(&wp));
    assert_eq!((col(&l, 11, "2. ( ) Next Graphics Line"), col(&l, 13, "3. ( ) Previous Graphics Line")), (Some(19), Some(19)));
    assert_eq!((col(&l, 15, "Edit Line"), col(&l, 15, "Cancel")), (Some(39), Some(52)));
    if let Some(r) = real("u6d", 0, 7, 17, 22, 63) {
        assert_eq!(part(&l, 7, 17, 22, 63), r);
    }
    // 1, a number: line 1
    keys(&mut wp, "11");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    let l = lines(&wp);
    assert!(l[2].contains("═ Edit Graphics Line ═") && l[4].contains("[Horizontal"), "{}", screen(&wp));
    assert_eq!((col(&l, 21, "Previous Home,PgUp"), col(&l, 21, "Next Home,PgDn")), (Some(7), Some(29)), "{}", screen(&wp));
    if let Some(r) = real("u6d", 4, 2, 23, 4, 74) {
        assert_eq!(part(&l, 2, 23, 4, 74), r);
    }
    // Home,PgDn: the next line, what was changed kept
    keys(&mut wp, "4");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    keys(&mut wp, "0.1");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Home);
    f(&mut wp, F::PgDn);
    assert!(screen(&wp).contains("[Vertical"), "{}", screen(&wp));
    assert_eq!(glines(&wp)[0].width, 120);
    // no line after it: the message, the box stays
    f(&mut wp, F::Home);
    f(&mut wp, F::PgDn);
    assert_eq!(wp.message.as_deref(), Some("ERROR: Graphics line not found"));
    assert!(screen(&wp).contains("═ Edit Graphics Line ═"));
    // Home,PgUp: back to the first
    f(&mut wp, F::Home);
    f(&mut wp, F::PgUp);
    assert!(screen(&wp).contains("[Horizontal"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    wp.close_menus();
    assert_eq!(glines(&wp).len(), 2);
    // 2 Next with no line after the cursor: the message, the box stays
    f(&mut wp, F::Graphics);
    keys(&mut wp, "22");
    keys(&mut wp, "2");
    f(&mut wp, F::Exit);
    assert_eq!(wp.message.as_deref(), Some("ERROR: Graphics line not found"));
    assert!(screen(&wp).contains("Select Graphics Line To Edit"));
    // 3 Previous: the one before the cursor (the vertical one)
    keys(&mut wp, "3");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Edit Graphics Line ═") && screen(&wp).contains("[Vertical"), "{}", screen(&wp));
    done(&mut wp);
}

/// The Graphics Lines box has Create, Edit and Styles as 6.2 (no chooser
/// of a direction, no entries of one direction); a double click on a
/// line opens Edit Graphics Line; 5.1 keeps its Graphics: Horizontal Line.
#[test]
fn u6_graphics_lines_box_as_6_2() {
    let mut wp = fresh("");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "ll");
    let s = screen(&wp);
    assert!(s.contains("1. Create...") && s.contains("2. Edit...") && s.contains("3. Styles...") && !s.contains("Horizontal"), "{s}");
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("═ Create Graphics Line ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    wp.close_menus();
    assert!(crate::gfxui::edit_line_at(&mut wp, 0));
    assert!(screen(&wp).contains("═ Edit Graphics Line ═"), "{}", screen(&wp));
    done(&mut wp);
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(false);
    f(&mut wp, F::Graphics);
    keys(&mut wp, "51");
    assert!(screen(&wp).contains("Graphics: Horizontal Line"), "{}", screen(&wp));
    wp.close_menus();
}

// ------------------------------------------------------------ all of them

/// The new boxes: no two items answer to one key; on small screens they
/// are drawn without a panic and their keys still work.
#[test]
fn u6_new_boxes_keys_and_small_screens() {
    let paths: [(F, &str); 7] = [(F::Format, "68"), (F::Format, "68e"), (F::Format, "68ef"), (F::Graphics, "21"), (F::Graphics, "218"), (F::Graphics, "22"), (F::Graphics, "217c")];
    for (start, path) in paths {
        for (cols, rows) in [(80, 25), (60, 18), (30, 8), (20, 6), (12, 4), (1, 1)] {
            let mut wp = fresh("Hello world");
            f(&mut wp, start);
            keys(&mut wp, path);
            if cols == 80 {
                crate::dlg::take_answers();
                let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
                wp.draw(&mut g);
                let boxes = crate::dlg::take_answers();
                for (title, items, _) in &boxes {
                    assert!(crate::dlg::clashes(title, items).is_empty(), "{:?}", crate::dlg::clashes(title, items));
                }
            }
            wp.resize(cols, rows);
            for k in [Input::Char('4'), Input::Func(F::Tab), Input::Func(F::Down), Input::Char('x'), Input::Func(F::Enter), Input::Func(F::Home), Input::Func(F::PgDn), Input::Func(F::Esc), Input::Func(F::Exit)] {
                let mut g = crate::grid::Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
                wp.input(k);
            }
            done(&mut wp);
        }
    }
}

/// The mouse: the up arrow of Height in Lines.
#[test]
fn u6_new_boxes_take_the_mouse() {
    let mut wp = fresh("Hello world");
    f(&mut wp, F::Format);
    keys(&mut wp, "68e");
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let hit = wp.hits.borrow().iter().rev().find(|h| h.row == 7 && h.c0 <= 60 && 60 < h.c1).map(|h| h.action.clone());
    let Some(crate::ui::HitAction::Select(n)) = hit else { panic!("no arrow") };
    let top = wp.screens.len() - 1;
    let mut s = wp.screens.remove(top);
    s.mouse_select(&mut wp, n, false);
    wp.screens.push(s);
    assert!(screen(&wp).contains("Height in Lines:                     4.0"), "{}", screen(&wp));
    done(&mut wp);
}
