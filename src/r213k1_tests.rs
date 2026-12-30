//! Round 2.0.13 (K1, issue 61): line spacing on the text editing screen,
//! F5 F5 on a long list, Shift-F10 with no name, and special characters
//! in the Search prompt.  The screens expected were measured on the real
//! 5.1 (and 6.2, the first test).

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input, K, KeyIn, Mods};
use crate::ui::{MouseKind, Wp};
use crate::wpk::{KeyAction, Keyboard};

fn fresh(six: bool) -> Wp {
    crate::dlg::set(six);
    crate::dlg::set_extras(true);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.settings.screen_mode = "text".into();
    wp.settings.default_dir = None;
    wp.cwd = std::env::temp_dir();
    wp
}

fn screen(wp: &Wp) -> Vec<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn cursor(wp: &Wp) -> (usize, usize) {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cursor.unwrap()
}

/// The rows of the text from its first one, without the blank rows at the end.
fn text_rows(wp: &Wp) -> Vec<String> {
    let mut v: Vec<String> = screen(wp)[wp.doc_top()..wp.doc_top() + wp.doc_rows()].iter().map(|l| l.trim().to_string()).collect();
    while v.last().is_some_and(|l| l.is_empty()) {
        v.pop();
    }
    v
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
}

fn spacing(wp: &mut Wp, s: u32) {
    wp.ed().insert_code(Code::LineSpacing(s));
}

fn press(wp: &mut Wp, k: K, ctrl: bool, alt: bool, shift: bool) {
    crate::dispatch_key(wp, KeyIn { k, m: Mods { ctrl, alt, shift } });
    crate::pump(wp);
}

fn body(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

fn last(wp: &Wp) -> String {
    screen(wp).last().unwrap().clone()
}

/// 1 to 1.49: one screen row a line; 1.5 to 2.49 two; 2.5 to 3.49 three.
/// The blank rows stand below the line; 6.2 shows the same.
#[test]
fn steps_of_the_line_spacing() {
    for six in [false, true] {
        for (s, rows) in [(50, 1), (100, 1), (140, 1), (149, 1), (150, 2), (190, 2), (200, 2), (249, 2), (250, 3), (300, 3), (400, 4)] {
            let mut wp = fresh(six);
            typed(&mut wp, "aaa\n");
            spacing(&mut wp, s);
            typed(&mut wp, "bbb\nccc");
            let mut want = vec!["aaa".to_string(), "bbb".into()];
            want.extend(vec![String::new(); rows - 1]);
            want.push("ccc".into());
            assert_eq!(text_rows(&wp), want, "{six} {s}");
            assert_eq!(cursor(&wp).1, wp.doc_top() + 1 + rows, "{six} {s}");
            f(&mut wp, F::Up);
            assert_eq!(cursor(&wp).1, wp.doc_top() + 1, "{six} {s}: over the blank rows");
            f(&mut wp, F::Up);
            assert_eq!(cursor(&wp).1, wp.doc_top());
            f(&mut wp, F::Down);
            f(&mut wp, F::Down);
            assert_eq!(cursor(&wp).1, wp.doc_top() + 1 + rows);
        }
    }
}

/// The spacing at the end of a line counts, both can be on one screen, and
/// the pages do not change.
#[test]
fn spacing_within_a_text() {
    let mut wp = fresh(false);
    typed(&mut wp, "aaa");
    spacing(&mut wp, 200);
    typed(&mut wp, "bbb\nccc");
    spacing(&mut wp, 100);
    typed(&mut wp, "ddd\neee\n");
    assert_eq!(text_rows(&wp), ["aaabbb", "", "cccddd", "eee"]);
    assert!(last(&wp).contains("Ln 1.67"), "{}", last(&wp));
    // only the editor's display rows: the layout that prints has none
    let e = wp.ed_ref();
    let l = crate::layout::layout(&e.doc, e.metrics());
    assert!(l.parts.is_empty() && l.line_drow.is_empty() && l.drows.len() == 4);
    let y = |l: &crate::layout::Layout| l.lines.iter().map(|x| (x.y, x.page)).collect::<Vec<_>>();
    assert_eq!(y(&l), y(&e.layout));
    // Reveal Codes: the same in the upper window
    f(&mut wp, F::RevealCodes);
    assert_eq!(&screen(&wp)[..4].iter().map(|l| l.trim()).collect::<Vec<_>>()[..], ["aaabbb", "", "cccddd", "eee"]);
    // a click on a blank row: the line above it
    wp.mouse(MouseKind::Down, 1, 1);
    assert_eq!((cursor(&wp).1, wp.ed_ref().layout.line_of(wp.ed_ref().cursor)), (0, 0));
}

/// Notes and headers on their editing screens.
#[test]
fn spacing_in_a_note_and_a_header() {
    for keys in ["note", "header"] {
        let mut wp = fresh(false);
        typed(&mut wp, "text\n");
        if keys == "note" {
            f(&mut wp, F::Footnote);
            typed(&mut wp, "11");
        } else {
            f(&mut wp, F::Format);
            typed(&mut wp, "2312");
        }
        assert!(wp.in_sub_editor(), "{keys}: {:?}", screen(&wp));
        spacing(&mut wp, 200);
        typed(&mut wp, "one\ntwo\nx");
        let t = text_rows(&wp);
        assert!(t.len() == 5 && t[0].ends_with("one") && t[1].is_empty() && t[2] == "two" && t[3].is_empty() && t[4] == "x", "{keys}: {t:?}");
        assert_eq!(cursor(&wp).1, 4);
    }
}

/// A soft and a hard page: the blank row stands above the line across.
#[test]
fn spacing_at_a_page_break() {
    let mut wp = fresh(false);
    wp.ed().insert_code(Code::TBMargin { top: 1200, bottom: 10200 });
    spacing(&mut wp, 200);
    typed(&mut wp, "a\nb\nc\nd\ne\nf");
    f(&mut wp, F::HardPage);
    typed(&mut wp, "g");
    let t = text_rows(&wp);
    let k = t.iter().position(|l| l.starts_with('─')).unwrap();
    assert!(t[k - 1].is_empty() && !t[k - 2].is_empty() && t[k + 1].len() == 1, "{t:?}");
    let k = t.iter().position(|l| l.starts_with('═')).unwrap();
    assert!(t[k - 1].is_empty() && t[k - 2] == "f" && t[k + 1] == "g", "{t:?}");
}

/// The cells of a row go down each at their own spacing.
#[test]
fn spacing_in_table_cells() {
    let mut wp = fresh(false);
    f(&mut wp, F::ColumnsTable);
    typed(&mut wp, "212\n1\n");
    f(&mut wp, F::Exit);
    typed(&mut wp, "a1\na2\na3\na4\na5");
    f(&mut wp, F::Tab);
    spacing(&mut wp, 200);
    typed(&mut wp, "b1\nb2\nb3");
    let t: Vec<String> = text_rows(&wp).iter().map(|l| l.split(['│', '║']).map(|c| c.trim()).collect::<Vec<_>>().join("|")).collect();
    assert_eq!(&t[1..7], ["|a1|b1|", "|a2||", "|a3|b2|", "|a4||", "|a5|b3|", "|||"], "{t:?}");
    assert!(t[7].starts_with('╚') && t.len() == 8, "{t:?}");
    assert_eq!(cursor(&wp).1, 5);
    // a click beside a blank row of the second cell stays in that cell
    let (x, _) = cursor(&wp);
    wp.mouse(MouseKind::Down, x, 4);
    let e = wp.ed_ref();
    let line = &e.layout.lines[e.layout.line_of(e.cursor)];
    assert_eq!(e.doc.plain_text(line.start, line.end).trim(), "b2");
    f(&mut wp, F::Up);
    assert_eq!(cursor(&wp).1, 1);
}

/// Text columns side by side.
#[test]
fn spacing_in_columns() {
    let mut wp = fresh(false);
    typed(&mut wp, "abc\n");
    f(&mut wp, F::ColumnsTable);
    typed(&mut wp, "13");
    f(&mut wp, F::Exit);
    typed(&mut wp, "1");
    typed(&mut wp, "c1\nc2\nc3\nc4");
    f(&mut wp, F::HardPage);
    spacing(&mut wp, 200);
    typed(&mut wp, "d1\nd2\nd3");
    let t: Vec<String> = text_rows(&wp).iter().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    assert_eq!(t, ["abc", "c1 d1", "c2", "c3 d2", "c4", "d3"]);
}

/// Home,Up and Home,Down go by the rows of the screen.
#[test]
fn a_screen_up_and_down() {
    let mut wp = fresh(false);
    typed(&mut wp, "abc\n");
    spacing(&mut wp, 200);
    for k in 0..24 {
        typed(&mut wp, &format!("r{k}\n"));
    }
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    let line = |wp: &Wp| wp.ed_ref().layout.line_of(wp.ed_ref().cursor);
    // (abc on row 0, r0 on row 1, r1 on 3 … r11 on row 23)
    f(&mut wp, F::ScreenDown);
    assert_eq!((line(&wp), cursor(&wp).1, screen(&wp)[0].trim()), (12, 23, "abc"));
    // a screen of 24 rows on: the first row is blank (that of r11), r23 at the foot
    f(&mut wp, F::ScreenDown);
    assert_eq!((line(&wp), cursor(&wp).1), (24, 23), "{:?}", screen(&wp));
    assert_eq!((screen(&wp)[0].trim(), screen(&wp)[1].trim()), ("", "r12"));
    // the end of the text (a line without text) is on the next screen
    f(&mut wp, F::ScreenDown);
    assert_eq!((line(&wp), cursor(&wp).1), (25, 1));
    f(&mut wp, F::ScreenDown);
    assert_eq!((line(&wp), cursor(&wp).1), (25, 1));
    f(&mut wp, F::Up);
    assert_eq!((line(&wp), cursor(&wp).1), (24, 0));
    f(&mut wp, F::ScreenUp);
    assert_eq!((line(&wp), cursor(&wp).1), (12, 0));
    f(&mut wp, F::ScreenUp);
    assert_eq!((line(&wp), cursor(&wp).1), (0, 0));
}

/// Random texts with spacings, tables, columns, comments: every line has
/// its row, in order, and nothing is lost.
#[test]
fn every_line_has_its_row() {
    let mut seed = 77u64;
    let mut r = |n: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % n
    };
    for _ in 0..60 {
        let mut wp = fresh(false);
        for _ in 0..12 {
            match r(8) {
                0 => {
                    f(&mut wp, F::ColumnsTable);
                    typed(&mut wp, "212\n2\n");
                    f(&mut wp, F::Exit);
                }
                1 => wp.ed().insert_code(Code::Comment("a remark".into())),
                2 | 3 => spacing(&mut wp, [100, 150, 200, 300][r(4) as usize]),
                4 => f(&mut wp, F::HardPage),
                5 => f(&mut wp, F::Tab),
                6 => typed(&mut wp, &"some words to wrap ".repeat(1 + r(8) as usize)),
                _ => typed(&mut wp, "line\nline\n"),
            }
        }
        while wp.has_screens() {
            f(&mut wp, F::Cancel);
        }
        wp.ed().relayout();
        let l = &wp.ed_ref().layout;
        for li in 0..l.lines.len() {
            let d = l.drow_of_line(li);
            assert!(l.lines_at(d).contains(&li), "line {li} at {d}");
        }
        // (a line parted by a comment's box goes on in rows of its own)
        let shown: usize = (0..l.drows.len()).filter(|&d| !matches!(l.drows[d], crate::layout::DRow::Rest { .. })).map(|d| l.lines_at(d).len()).sum();
        assert_eq!(shown, l.lines.len());
        for row in 0..24 {
            for col in [0, 10, 45, 79] {
                wp.mouse(MouseKind::Down, col, row);
                wp.mouse(MouseKind::Up, col, row);
            }
        }
        let _ = screen(&wp);
    }
}

// ---------------------------------------------------------- F5, F5

/// The list comes back as it was left, also in Short Display (two files on
/// a row: there it was empty).
#[test]
fn f5_f5_shows_the_end_of_a_long_list() {
    let dir = std::env::temp_dir().join(format!("bsw51_k1_{}_{:?}", std::process::id(), std::thread::current().id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for k in 0..101 {
        std::fs::write(dir.join(format!("f{k:03}.txt")), "x").unwrap();
    }
    for short in [false, true] {
        let mut wp = fresh(false);
        wp.cwd = dir.clone();
        f(&mut wp, F::List);
        f(&mut wp, F::Enter);
        // (a test thread starts with Long Display)
        if short {
            typed(&mut wp, "5");
        }
        assert_eq!(screen(&wp).iter().any(|l| l.contains("f000") && l.contains("f001")), short, "{:?}", screen(&wp));
        for ups in [0, 5] {
            for k in [F::Home, F::Home, F::Down] {
                f(&mut wp, k);
            }
            for _ in 0..ups {
                f(&mut wp, F::Up);
            }
            let left = (screen(&wp)[2..].to_vec(), cursor(&wp));
            assert!(left.0.iter().any(|l| l.contains("f100")), "{left:?}");
            f(&mut wp, F::Cancel);
            assert!(!wp.has_screens());
            f(&mut wp, F::List);
            f(&mut wp, F::List);
            assert_eq!((screen(&wp)[2..].to_vec(), cursor(&wp)), left, "short {short} ups {ups}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------- Shift-F10

#[test]
fn retrieve_with_no_name_is_the_block() {
    let mut wp = fresh(false);
    // nothing moved or copied yet: nothing
    f(&mut wp, F::Retrieve);
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens() && wp.message.is_none() && body(&wp).is_empty());
    typed(&mut wp, "abc\n");
    f(&mut wp, F::Block);
    f(&mut wp, F::Up);
    f(&mut wp, F::Move);
    typed(&mut wp, "12");
    f(&mut wp, F::Cancel);
    assert!(wp.move_pending.is_none());
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    for n in 1..4 {
        f(&mut wp, F::Retrieve);
        assert!(last(&wp).contains("Document to be retrieved:"));
        // (blanks are no name either)
        typed(&mut wp, if n == 3 { "  \n" } else { "\n" });
        assert!(!wp.has_screens());
        assert_eq!(body(&wp), "abc\n".repeat(n + 1));
    }
    // Cancel at the prompt: nothing
    f(&mut wp, F::Retrieve);
    f(&mut wp, F::Cancel);
    assert_eq!(body(&wp), "abc\n".repeat(4));
}

// ------------------------------------------------- the Search prompt

fn keyboard(acts: Vec<(KeyIn, KeyAction)>) -> Keyboard {
    Keyboard { name: "T.WPK".into(), map: acts.into_iter().collect(), ..Default::default() }
}

/// Keys of a keyboard: a character, a macro that types text, a macro that
/// makes a character with Compose — in the prompts as in the text.
#[test]
fn keyboard_keys_type_in_the_prompts() {
    let ctrl = |c| KeyIn { k: K::Char(c), m: Mods { ctrl: true, alt: false, shift: false } };
    let alt = |c| KeyIn { k: K::Char(c), m: Mods { ctrl: false, alt: true, shift: false } };
    let word = |c: char| crate::wpm::char_word(c).unwrap();
    let mut compose = vec![crate::wpm::input_word(&Input::Func(F::Compose)).unwrap()];
    compose.extend("U,1E24".chars().map(word));
    compose.push(crate::wpm::input_word(&Input::Func(F::Enter)).unwrap());
    let kb = || {
        keyboard(vec![
            (alt('h'), KeyAction::Input(Input::Char('ḥ'))),
            (ctrl('k'), KeyAction::Macro { name: "K1".into(), body: "ab".chars().map(word).chain([word('é')]).collect() }),
            (ctrl('h'), KeyAction::Macro { name: "K2".into(), body: compose.clone() }),
        ])
    };
    let all = |wp: &mut Wp| {
        press(wp, K::Char('x'), false, false, false);
        press(wp, K::Char('h'), false, true, false);
        press(wp, K::Char('k'), true, false, false);
        press(wp, K::Char('h'), true, false, false);
    };
    for back in [false, true] {
        let mut wp = fresh(false);
        wp.keyboard = Some(kb());
        all(&mut wp);
        assert_eq!(body(&wp), "xḥabéḤ");
        typed(&mut wp, " ");
        if !back {
            wp.ed().cursor = 0;
        }
        f(&mut wp, if back { F::SearchBack } else { F::SearchFwd });
        all(&mut wp);
        assert!(last(&wp).contains("Srch: xḥabéḤ"), "{}", last(&wp));
        f(&mut wp, F::SearchFwd);
        assert_eq!(wp.ed_ref().cursor, if back { 0 } else { 6 });
    }
    // Replace: both prompts
    let mut wp = fresh(false);
    wp.keyboard = Some(kb());
    typed(&mut wp, "a xḥabéḤ b");
    wp.ed().cursor = 0;
    f(&mut wp, F::Replace);
    typed(&mut wp, "n");
    all(&mut wp);
    f(&mut wp, F::SearchFwd);
    press(&mut wp, K::Char('h'), true, false, false);
    assert!(last(&wp).contains("Replace with: Ḥ"), "{}", last(&wp));
    f(&mut wp, F::SearchFwd);
    assert_eq!(body(&wp), "a Ḥ b");
}

/// An Alt-letter plays its macro at a prompt, as in 5.1.
#[test]
fn an_alt_macro_types_in_the_search_prompt() {
    let dir = std::env::temp_dir().join(format!("bsw51_k1alt_{}_{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&dir).unwrap();
    let words: Vec<u16> = "qux".chars().map(|c| crate::wpm::char_word(c).unwrap()).collect();
    let mut wp = fresh(false);
    wp.cwd = dir.clone();
    std::fs::write(dir.join("ALTQ.WPM"), crate::wpm::encode_wpm("", &words)).unwrap();
    typed(&mut wp, "one qux two");
    wp.ed().cursor = 0;
    f(&mut wp, F::SearchFwd);
    press(&mut wp, K::Char('q'), false, true, false);
    assert!(last(&wp).contains("Srch: qux"), "{}", last(&wp));
    // (no such macro: the prompt stays as it is)
    press(&mut wp, K::Char('z'), false, true, false);
    assert!(wp.has_screens());
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 7);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shift_ins_pastes_into_the_prompts() {
    for six in [false, true] {
        let mut wp = fresh(six);
        // the block of the program while the clipboard has no text
        crate::clipboard::set_text("").unwrap();
        wp.block_buffer = Some("Ḥasan\nsecond".chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) }).collect());
        f(&mut wp, F::SearchFwd);
        press(&mut wp, K::Ins, false, false, true);
        let shown = |wp: &Wp| screen(wp).join("\n");
        assert!(shown(&wp).contains("Ḥasan") && !shown(&wp).contains("second"), "{}", shown(&wp));
        f(&mut wp, F::Cancel);
        // the clipboard's text first; its first line, at the cursor
        crate::clipboard::set_text("\nṬūsī\nnext line").unwrap();
        f(&mut wp, F::SearchFwd);
        typed(&mut wp, "al-");
        press(&mut wp, K::Ins, false, false, true);
        assert!(shown(&wp).contains("al-Ṭūsī") && !shown(&wp).contains("next"), "{}", shown(&wp));
        f(&mut wp, F::Cancel);
        assert!(body(&wp).is_empty());
    }
    // Compose (Ctrl-V in the 5.1 interface, Ctrl-2) still works there
    for k in ['v', '2'] {
        let mut wp = fresh(false);
        wp.settings.interface = "51".into();
        f(&mut wp, F::SearchFwd);
        press(&mut wp, K::Char(k), true, false, false);
        typed(&mut wp, "e'");
        typed(&mut wp, "x");
        assert!(last(&wp).contains("Srch: éx"), "{}", last(&wp));
    }
}
