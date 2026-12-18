//! Round 2.0.10 (S2): the boxes of the 6.2 interface other than the Font
//! box: the keys of Setup and of every box that has lines of this
//! program's own, the Envelope box, Character Format with Special Codes,
//! the Graphics box.

use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn fresh() -> Wp {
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

fn has_all(s: &str, want: &[&str]) {
    for w in want {
        assert!(s.contains(w), "no {w} in\n{s}");
    }
}

// ------------------------------------------------------------ 1. the keys

/// The boxes drawn with the keys of `path` pressed (the top one last).
fn boxes_at(path: &[Input]) -> Vec<(String, crate::dlg::Answers, Vec<char>)> {
    let mut wp = fresh();
    for k in path {
        wp.input(k.clone());
    }
    crate::dlg::take_answers();
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    crate::dlg::take_answers()
}

/// Every box the keys reach from the boxes of the function keys: no two
/// items of one box answer to the same key (their number or letter, or
/// the letter marked in the label), so the marked letter always leads to
/// the item that shows it.
#[test]
fn no_two_items_of_a_box_answer_to_one_key() {
    let starts = [
        F::Setup,
        F::Format,
        F::Graphics,
        F::Print,
        F::ColumnsTable,
        F::MarkText,
        F::Footnote,
        F::Other(crate::keys::K62_ENVELOPE),
        F::Screen,
    ];
    let mut faults: Vec<String> = vec![];
    let mut seen: Vec<String> = vec![];
    let mut queue: Vec<Vec<Input>> = starts.iter().map(|&f| vec![Input::Func(f)]).collect();
    while let Some(path) = queue.pop() {
        let boxes = boxes_at(&path);
        for (title, items, _) in &boxes {
            for f in crate::dlg::clashes(title, items) {
                if !faults.contains(&f) {
                    faults.push(f);
                }
            }
        }
        let Some((title, _, subs)) = boxes.last() else { continue };
        if seen.contains(title) {
            continue;
        }
        seen.push(title.clone());
        if path.len() < 5 {
            for &k in subs {
                let mut p = path.clone();
                p.push(Input::Char(k));
                queue.push(p);
            }
        }
    }
    crate::dlg::set(false);
    for want in ["Setup", "Environment", "Format", "Character Format", "Graphics"] {
        assert!(seen.iter().any(|s| s == want), "{want} not reached: {seen:?}");
    }
    assert!(seen.len() > 30, "only {} boxes: {seen:?}", seen.len());
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The test above finds the fault of issue 28 (two items, one key).
#[test]
fn a_clash_is_found() {
    let items = vec![crate::dlg::answer('5', "~Location of Files..."), crate::dlg::answer('L', "Work ~Like")];
    assert_eq!(crate::dlg::clashes("Setup", &items).len(), 1);
    let items = vec![crate::dlg::answer('5', "~Location of Files..."), crate::dlg::answer('O', "W~ork Like")];
    assert!(crate::dlg::clashes("Setup", &items).is_empty());
}

/// Issue 28: in Setup L is Location of Files; Work Like is O, and its O
/// is the letter marked, in 5.1 too since 2.0.11 (issue 42).
#[test]
fn setup_l_is_location_of_files() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Setup));
    let s = screen(&wp);
    has_all(&s, &["5. Location of Files...", "O. Work Like"]);
    keys(&mut wp, "l");
    let s = screen(&wp);
    assert!(s.contains("═ Location of Files ═"), "{s}");
    let mut wp = fresh();
    wp.input(Input::Func(F::Setup));
    keys(&mut wp, "o");
    let s = screen(&wp);
    assert!(s.contains("Work Like"), "{s}");
    assert!(!s.contains("═ Location of Files ═"), "{s}");
    // (the menu bar: Work Like)
    let mut wp = fresh();
    assert!(crate::menubar::run_path(&mut wp, "File > Setup > Work Like"));
    assert!(screen(&wp).contains("Work Like"), "{}", screen(&wp));
    crate::dlg::set(false);
    // 5.1: the same since 2.0.11 (issue 42: L is 6 Location of Files there too)
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(F::Setup));
    assert!(screen(&wp).contains("O - Work Like"), "{}", screen(&wp));
    keys(&mut wp, "o");
    assert!(screen(&wp).contains("Setup: Work Like"), "{}", screen(&wp));
}

/// Environment: the letters marked in the numbered items work too (B
/// Backup Options, U Units of Measure), as in 6.2.
#[test]
fn environment_takes_the_marked_letters() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Setup));
    keys(&mut wp, "e");
    assert!(screen(&wp).contains("═ Environment ═"), "{}", screen(&wp));
    keys(&mut wp, "u");
    let s = screen(&wp);
    crate::dlg::set(false);
    assert!(s.contains("Units of Measure"), "{s}");
}

// ------------------------------------------------------------ 2. Envelope

/// The lines of the screen.
fn lines(wp: &Wp) -> Vec<String> {
    screen(wp).lines().map(|l| l.to_string()).collect()
}

fn row_of(l: &[String], s: &str) -> usize {
    l.iter().position(|x| x.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", l.join("\n")))
}

fn col_of(l: &[String], s: &str) -> usize {
    let r = row_of(l, s);
    l[r].chars().collect::<String>().find(s).map(|b| l[r][..b].chars().count()).unwrap_or(0)
}

/// The character at a column of a line of the screen.
fn at(l: &[String], row: usize, col: usize) -> char {
    l.get(row).and_then(|r| r.chars().nth(col)).unwrap_or(' ')
}

fn cursor(wp: &Wp) -> (usize, usize) {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cursor.unwrap_or((999, 999))
}

fn press(wp: &mut Wp, f: F) {
    wp.input(Input::Func(f));
}

const LETTER: &str = "\nMs Ada Example\n4 Mill Lane\nOldtown AB1 2CD\n\nDear Ms Example,\n";

/// The file of addresses of a test: its process and thread in the name.
fn env_file() -> std::path::PathBuf {
    let name = format!("bsw51_env210_{}_{:?}.txt", std::process::id(), std::thread::current().id()).replace(['(', ')'], "");
    std::env::temp_dir().join(name)
}

/// A letter in the 6.2 interface, the Envelope box open (Alt-F12); the
/// addresses used before in a file of the test's own (none at first).
fn envelope() -> Wp {
    envelope_with(LETTER)
}

fn envelope_with(text: &str) -> Wp {
    let p = env_file();
    let _ = std::fs::remove_file(&p);
    crate::envbox62::use_file(Some(p));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    wp.settings.envelope_bar = 1;
    wp.settings.envelope_bar_below = false;
    wp.settings.envelope_return = "Maria Sender|1 Sender Street".into();
    for c in text.chars() {
        if c == '\n' { wp.input(Input::Func(F::Enter)) } else { wp.input(Input::Char(c)) }
    }
    wp.input(Input::Func(F::Other(crate::keys::K62_ENVELOPE)));
    wp
}

/// The end of a test with the Envelope box: its file of addresses gone.
fn env_done() {
    let p = env_file();
    let _ = std::fs::remove_file(&p);
    crate::envbox62::use_file(None);
    crate::dlg::set(false);
}

fn text_of(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

/// Issue 25, as measured on 6.2: the Envelope box at the left edge right
/// below the menu bar (78 columns, 20 lines), the items, the two framed
/// addresses (the text right inside the frame line), the drop-downs, the
/// bar code, the buttons with Insert chosen; the mailing address the
/// first lines of the letter, the return address the default one.
#[test]
fn envelope_box_as_6_2() {
    let wp = envelope();
    let l = lines(&wp);
    let top = row_of(&l, "═ Envelope ═");
    assert_eq!((top, l[top].chars().position(|c| c == '╔')), (1, Some(0)), "{}", l.join("\n"));
    assert_eq!(l[top].chars().count(), 78);
    for (s, row, col) in [
        ("1. Envelope Size [", 2, 3),
        ("[ Envelope (COM 10)", 2, 20),
        ("9.5\" x 4.13\"", 2, 47),
        ("2. [ ] Omit Return Address", 3, 3),
        ("3. [ ] Save Return Address as Default", 4, 3),
        ("┌─4. Return Address", 6, 1),
        ("┌─5. Mailing Address", 6, 39),
        ("Maria Sender", 7, 2),
        ("Ms Ada Example", 7, 40),
        ("Oldtown AB1 2CD", 9, 40),
        ("6. Last Return Addresses", 13, 3),
        ("7. Last Mailing Addresses", 13, 41),
        ("8. POSTNET Bar Code:", 16, 41),
        ("Setup... Shft+F1", 18, 4),
        ("Print", 18, 31),
        ("Insert", 18, 40),
        ("Close", 18, 50),
        ("Cancel", 18, 59),
    ] {
        assert_eq!((row_of(&l, s) - top, col_of(&l, s)), (row, col), "{s}\n{}", l.join("\n"));
    }
    assert_eq!((at(&l, top + 2, 64), at(&l, top + 2, 65)), ('↓', ']'));
    assert_eq!((at(&l, top + 14, 3), at(&l, top + 14, 38), at(&l, top + 14, 41), at(&l, top + 14, 76)), ('[', ']', '[', ']'));
    assert_eq!(l[top + 19].chars().position(|c| c == '╚'), Some(0));
    // (Enter is Insert: the cursor on it)
    assert_eq!(cursor(&wp), (40, top + 18));
    env_done();
}

/// An address typed in its frame (6.2): the numbers hidden, the frame's
/// label without its number, "Press F7 when done." on its bottom line;
/// Tab is a tab (to the next fifth column), Shift-Tab goes back to it;
/// Esc changes nothing and stays in it (review 2B 2); more lines than the
/// frame has scroll; only F7 ends it, the focus then on Insert and the
/// frame shown from its top.
#[test]
fn envelope_typing_in_a_frame() {
    let mut wp = envelope();
    keys(&mut wp, "4");
    let l = lines(&wp);
    let top = row_of(&l, "═ Envelope ═");
    assert!(!screen(&wp).contains("1. Envelope Size"), "{}", screen(&wp));
    assert!(l[top + 6].starts_with("║┌────Return Address") && l[top + 6].contains("┌────Mailing Address"), "{}", l.join("\n"));
    assert!(l[top + 12].starts_with("║└Press F7 when done.  ──"), "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (17, top + 8));
    press(&mut wp, F::Tab);
    keys(&mut wp, "x");
    let l = lines(&wp);
    assert_eq!(at(&l, top + 8, 22), 'x', "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (23, top + 8));
    press(&mut wp, F::MarRel);
    assert_eq!(cursor(&wp), (22, top + 8));
    // Esc: nothing lost, still typing
    press(&mut wp, F::Esc);
    let s = screen(&wp);
    assert!(s.contains("1 Sender Street") && at(&lines(&wp), top + 8, 22) == 'x' && !s.contains("1. Envelope Size"), "{s}");
    assert!(s.contains("Press F7 when done."), "{s}");
    assert_eq!(wp.screens.len(), 1);
    keys(&mut wp, "y");
    assert_eq!(at(&lines(&wp), top + 8, 22), 'y', "typed at the cursor, before the x");
    press(&mut wp, F::Backspace);
    // seven lines: the last five shown while typing
    for t in ["L3", "L4", "L5", "L6", "L7"] {
        press(&mut wp, F::Enter);
        keys(&mut wp, t);
    }
    let l = lines(&wp);
    assert!(at(&l, top + 7, 2) == 'L' && l[top + 11].contains("L7") && !screen(&wp).contains("Maria Sender"), "{}", l.join("\n"));
    // F7: shown from the top, the focus on Insert, the numbers back
    press(&mut wp, F::Exit);
    let l = lines(&wp);
    assert!(l[top + 7].contains("Maria Sender") && screen(&wp).contains("1. Envelope Size"), "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (40, top + 18));
    assert_eq!(crate::envelope::draft().ret.lines().count(), 7);
    wp.close_menus();
    env_done();
}

/// 2 and 3 change their check box and leave the focus on Insert (6.2);
/// a click does too.  Tab goes Insert, Close, Cancel, 1, 2, 3 and into
/// 4 (typing there); Shift-Tab from Insert goes Print, Setup, into 8,
/// then 7 and 6.  The bar code is typed in a frame of its own and stands
/// two blanks after the colon.
#[test]
fn envelope_check_boxes_focus_and_bar_code() {
    let mut wp = envelope();
    let top = 1;
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("2. [X] Omit Return Address"), "{}", screen(&wp));
    assert_eq!(cursor(&wp), (40, top + 18));
    let l = lines(&wp);
    let r = row_of(&l, "3. [ ] Save");
    wp.mouse(crate::ui::MouseKind::Down, col_of(&l, "Save Return"), r);
    assert!(screen(&wp).contains("3. [X] Save"), "{}", screen(&wp));
    keys(&mut wp, "3");
    // Tab from Insert
    for want in [(50, top + 18), (59, top + 18), (6, top + 2), (10, top + 3), (10, top + 4)] {
        press(&mut wp, F::Tab);
        assert_eq!(cursor(&wp), want);
    }
    press(&mut wp, F::Tab);
    assert!(screen(&wp).contains("Press F7 when done."), "{}", screen(&wp));
    press(&mut wp, F::Exit);
    assert_eq!(cursor(&wp), (40, top + 18));
    // Shift-Tab from Insert
    press(&mut wp, F::MarRel);
    assert_eq!(cursor(&wp), (31, top + 18));
    press(&mut wp, F::MarRel);
    assert_eq!(cursor(&wp), (4, top + 18));
    press(&mut wp, F::MarRel);
    let l = lines(&wp);
    assert_eq!((at(&l, top + 15, 62), at(&l, top + 15, 76), at(&l, top + 17, 62)), ('┌', '┐', '└'), "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (63, top + 16));
    press(&mut wp, F::MarRel);
    assert_eq!(cursor(&wp), (44, top + 13));
    press(&mut wp, F::MarRel);
    assert_eq!(cursor(&wp), (7, top + 13));
    // 8: the bar code
    keys(&mut wp, "b12345");
    press(&mut wp, F::Enter);
    let l = lines(&wp);
    assert_eq!(col_of(&l, "12345"), 63, "{}", l.join("\n"));
    assert!(l[top + 16].contains("8. POSTNET Bar Code:  12345"), "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (40, top + 18));
    keys(&mut wp, "i");
    let t = text_of(&wp);
    assert!(!t.contains("Maria Sender") && t.trim_end().ends_with("Oldtown AB1 2CD"), "{t:?}");
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::Fmt(crate::fmt::Fmt::BarCode(b))) if b == "12345")));
    env_done();
}

/// Close (F7) with a mailing address asks first, as 6.2 does: "Close the
/// Envelope dialog and clear the address fields?", No the default; Yes
/// closes and keeps nothing (only a return address saved with 3, which is
/// unchecked again).  Without a mailing address it closes at once.
/// Cancel (Esc) closes without asking.
#[test]
fn envelope_close_asks_and_keeps_nothing() {
    let mut wp = envelope();
    keys(&mut wp, "4");
    keys(&mut wp, " Jr");
    press(&mut wp, F::Exit);
    keys(&mut wp, "2");
    press(&mut wp, F::Exit);
    let l = lines(&wp);
    assert_eq!((row_of(&l, "Close the Envelope dialog"), col_of(&l, "Close the Envelope dialog")), (11, 25), "{}", l.join("\n"));
    assert_eq!(row_of(&l, "and clear the address fields?"), 12);
    assert_eq!((col_of(&l, "Yes"), col_of(&l, " No ") + 1), (38, 49));
    assert_eq!((at(&l, 1, 0), at(&l, 9, 22)), ('┌', '╔'), "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (49, 14));
    // No, Esc, Enter (on No): back to the box
    keys(&mut wp, "n");
    assert!(screen(&wp).contains("═ Envelope ═") && !screen(&wp).contains("Close the Envelope"));
    press(&mut wp, F::Exit);
    press(&mut wp, F::Esc);
    press(&mut wp, F::Exit);
    press(&mut wp, F::Enter);
    assert!(screen(&wp).contains("═ Envelope ═") && !screen(&wp).contains("Close the Envelope"));
    // Yes: closed, nothing kept
    press(&mut wp, F::Exit);
    keys(&mut wp, "y");
    assert!(wp.screens.is_empty());
    let n = wp.ed_ref().doc.els.len();
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    let s = screen(&wp);
    assert!(s.contains("1 Sender Street") && !s.contains("Jr") && s.contains("2. [ ] Omit"), "{s}");
    assert!(crate::envbox62::last_addresses(false).is_empty() && crate::envbox62::last_addresses(true).is_empty());
    // 3: the return address the default from now on; 3 unchecked again
    keys(&mut wp, "3");
    keys(&mut wp, "4");
    keys(&mut wp, " Jr");
    press(&mut wp, F::Exit);
    // (no mailing address: no question)
    keys(&mut wp, "5");
    for _ in 0..60 {
        press(&mut wp, F::Backspace);
    }
    press(&mut wp, F::Exit);
    press(&mut wp, F::Exit);
    assert!(wp.screens.is_empty(), "{}", screen(&wp));
    assert_eq!(wp.settings.envelope_return, "Maria Sender|1 Sender Street Jr");
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    let s = screen(&wp);
    assert!(s.contains("1 Sender Street Jr") && s.contains("3. [ ] Save"), "{s}");
    // Cancel: no question
    press(&mut wp, F::Esc);
    assert!(wp.screens.is_empty());
    assert_eq!(wp.ed_ref().doc.els.len(), n, "nothing put in the document");
    env_done();
}

/// After Insert (or Print) the box opens empty again (the default return
/// address, the letter's address) and the addresses head the lists 6 and
/// 7: the closed drop-downs show the last one on a line.  6 and 7 open as
/// 6.2's drop-down lists (an edit line, a line, the entries, a scroll
/// bar); Enter puts the address back with its lines, the focus on Insert.
#[test]
fn envelope_last_addresses() {
    let mut wp = envelope();
    keys(&mut wp, "4");
    for _ in 0..40 {
        press(&mut wp, F::Backspace);
    }
    keys(&mut wp, "Zelda Earlier");
    press(&mut wp, F::Enter);
    keys(&mut wp, "2 Old Road");
    press(&mut wp, F::Exit);
    keys(&mut wp, "i");
    assert!(wp.screens.is_empty());
    assert_eq!(crate::envbox62::last_addresses(false), ["Zelda Earlier\n2 Old Road"]);
    assert_eq!(crate::envbox62::last_addresses(true), ["Ms Ada Example\n4 Mill Lane\nOldtown AB1 2CD"]);
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    let top = 1;
    let l = lines(&wp);
    assert!(l[top + 7].contains("Maria Sender"), "{}", l.join("\n"));
    assert_eq!(col_of(&l, "Zelda Earlier 2 Old Road"), 5, "{}", l.join("\n"));
    assert_eq!(col_of(&l, "Ms Ada Example 4 Mill Lane"), 43);
    keys(&mut wp, "6");
    let l = lines(&wp);
    assert_eq!((at(&l, top + 13, 3), at(&l, top + 13, 38), at(&l, top + 14, 37)), ('┌', '┐', '↓'), "{}", l.join("\n"));
    assert_eq!((at(&l, top + 15, 3), at(&l, top + 15, 36), at(&l, top + 15, 38)), ('├', '┬', '┤'));
    assert_eq!((row_of(&l, "Zelda Earlier 2 Old Road"), col_of(&l, "Zelda Earlier 2 Old Road")), (top + 16, 5), "{}", l.join("\n"));
    assert_eq!((at(&l, top + 16, 37), at(&l, top + 21, 37), at(&l, top + 22, 3)), ('↑', '↓', '└'));
    assert_eq!(cursor(&wp), (5, top + 14));
    press(&mut wp, F::Enter);
    let l = lines(&wp);
    assert!(l[top + 7].contains("Zelda Earlier") && l[top + 8].contains("2 Old Road"), "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (40, top + 18));
    // a click on an entry of 7
    keys(&mut wp, "7");
    let l = lines(&wp);
    let r = row_of(&l[top + 15..], "Ms Ada Example") + top + 15;
    wp.mouse(crate::ui::MouseKind::Down, 50, r);
    assert!(!screen(&wp).contains("├"), "{}", screen(&wp));
    press(&mut wp, F::Esc);
    env_done();
}

/// 1 opens the size list as 6.2 draws it over the field: the edit line
/// (a name search), the sizes (`*` before the one chosen) with their
/// measurements, a scroll bar.  The same size chosen again keeps Setup's
/// address positions; another size drops them.
#[test]
fn envelope_size_list() {
    let mut wp = envelope();
    let top = 1;
    keys(&mut wp, "1");
    let l = lines(&wp);
    assert_eq!((at(&l, top + 1, 20), at(&l, top + 1, 65), at(&l, top + 2, 64), at(&l, top + 3, 63)), ('┌', '┐', '↓', '┬'), "{}", l.join("\n"));
    assert_eq!((row_of(&l, "*Envelope (COM 10)"), col_of(&l, "*Envelope (COM 10)")), (top + 4, 21));
    assert_eq!(l[top + 4].chars().collect::<String>().find("9.5\"").map(|b| l[top + 4][..b].chars().count()), Some(47));
    assert_eq!((at(&l, top + 4, 64), at(&l, top + 8, 64), at(&l, top + 9, 20)), ('↑', '↓', '└'));
    assert_eq!(cursor(&wp), (22, top + 2));
    crate::envelope::change(|d| d.pos = Some(((600, 600), (6000, 2400))));
    press(&mut wp, F::Enter);
    assert!(crate::envelope::draft().pos.is_some(), "the same size keeps the positions");
    // a name search
    keys(&mut wp, "1");
    keys(&mut wp, "envelope (dl");
    let l = lines(&wp);
    assert!(l[top + 2].contains("envelope (dl"), "{}", l.join("\n"));
    press(&mut wp, F::Enter);
    let l = lines(&wp);
    assert!(l[top + 2].contains("[ Envelope (DL)") && l[top + 2].contains("8.66\" x 4.33\""), "{}", l.join("\n"));
    assert!(crate::envelope::draft().pos.is_none());
    wp.close_menus();
    env_done();
}

/// Envelope Setup (Shift-F1) as 6.2 lays it out: 1 Envelope Size with
/// Select, Create..., Address Positions..., Name Search; 2 Bar Code
/// Creation; 3 Bar Code Position; OK with the focus.  2 opens its group
/// in place; Automatically makes the bar code from a ZIP code at the end
/// of the mailing address.  Cancel puts back what was changed.
#[test]
fn envelope_setup_as_6_2() {
    let mut wp = envelope();
    keys(&mut wp, "5");
    for _ in 0..60 {
        press(&mut wp, F::Backspace);
    }
    keys(&mut wp, "Anna");
    press(&mut wp, F::Enter);
    keys(&mut wp, "Rome IL 62701");
    press(&mut wp, F::Exit);
    press(&mut wp, F::Setup);
    let l = lines(&wp);
    assert_eq!((row_of(&l, "═ Envelope Setup ═"), at(&l, 3, 2)), (3, '╔'), "{}", l.join("\n"));
    for (s, row, col) in [
        ("┌─1. Envelope Size", 5, 4),
        ("Envelope (COM 10)", 6, 6),
        ("Select", 6, 55),
        ("Create...", 7, 55),
        ("Address Positions...", 8, 55),
        ("Name Search", 9, 55),
        ("┌─2. Bar Code Creation", 11, 4),
        ("( ) Automatically Create Bar Code", 12, 9),
        ("(■) Manually Enter Bar Code", 13, 9),
        ("( ) Remove Bar Code Option", 14, 9),
        ("┌─3. Bar Code Position", 16, 4),
        ("(■) Above Address", 17, 9),
        ("( ) Below Address", 18, 9),
        ("Cancel", 20, 67),
    ] {
        assert_eq!((row_of(&l, s), col_of(&l, s)), (row, col), "{s}\n{}", l.join("\n"));
    }
    assert_eq!((at(&l, 5, 47), at(&l, 6, 48), at(&l, 9, 48), at(&l, 10, 47)), ('┬', '↑', '↓', '┴'));
    assert_eq!(cursor(&wp), (57, 20));
    // 2: the group open in place, numbered
    keys(&mut wp, "2");
    let l = lines(&wp);
    assert_eq!((col_of(&l, "1. ( ) Automatically"), col_of(&l, "┌────Bar Code Creation")), (6, 4), "{}", l.join("\n"));
    assert_eq!(cursor(&wp), (13, 13));
    keys(&mut wp, "a");
    assert_eq!(wp.settings.envelope_bar, 0);
    assert_eq!(cursor(&wp), (57, 20));
    // 3, Below; then Cancel puts both back
    keys(&mut wp, "3b");
    assert!(wp.settings.envelope_bar_below);
    press(&mut wp, F::Esc);
    assert!(!wp.settings.envelope_bar_below && wp.settings.envelope_bar == 1);
    // again, OK (F7) this time: back to the box, the bar code made
    press(&mut wp, F::Setup);
    keys(&mut wp, "2a");
    press(&mut wp, F::Exit);
    let s = screen(&wp);
    assert!(s.contains("═ Envelope ═") && s.contains("8. POSTNET Bar Code:  62701"), "{s}");
    // Address Positions: those of 6.2 for the size until set
    press(&mut wp, F::Setup);
    keys(&mut wp, "a");
    let s = screen(&wp);
    assert!(s.contains("Envelope Address Positions") && s.contains("4.5\"") && s.contains("2.06\""), "{s}");
    wp.close_menus();
    env_done();
}

/// Insert writes the codes 6.2 writes (in this program's codes): margins
/// of 0.3" (360, shown `0.3"`; review 2B 1), line numbering off, the paper with the envelope's name, the
/// return address, the left margin and an advance to the line of the
/// mailing address (4.5" and 2.06" on a COM 10 envelope), the address.
/// In an empty document no page break; no message.  On paper: the return
/// address in the top left corner, the mailing address at 4.5", 2.06".
#[test]
fn envelope_insert_writes_the_codes_of_6_2() {
    use crate::doc::{Code, El};
    use crate::fmt::{Adv, Fmt, Paper};
    let mut wp = envelope_with("");
    wp.settings.envelope_return = "Ret One".into();
    press(&mut wp, F::Esc);
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    keys(&mut wp, "5Mail One");
    press(&mut wp, F::Enter);
    keys(&mut wp, "Line Two");
    press(&mut wp, F::Exit);
    wp.message = None;
    keys(&mut wp, "i");
    assert!(wp.screens.is_empty() && wp.message.is_none(), "{:?}", wp.message);
    let ch = |s: &str| s.chars().map(El::Ch).collect::<Vec<_>>();
    let mut want = vec![
        El::Code(Code::LRMargin { left: 360, right: 360 }),
        El::Code(Code::TBMargin { top: 360, bottom: 360 }),
        El::Code(Code::Fmt(Fmt::LnNum(None))),
        El::Code(Code::Fmt(Fmt::Paper(Paper { w: 11400, h: 4950, ty: "Envelope (COM 10)".into(), labels: None }))),
    ];
    want.extend(ch("Ret One"));
    want.push(El::Code(Code::HRt));
    want.push(El::Code(Code::LRMargin { left: 5400, right: 360 }));
    want.push(El::Code(Code::Fmt(Fmt::Adv(Adv::ToLine, 2475))));
    want.extend(ch("Mail One"));
    want.push(El::Code(Code::HRt));
    want.extend(ch("Line Two"));
    let els = wp.ed_ref().doc.els.clone();
    assert_eq!(els, want);
    assert_eq!(Fmt::Adv(Adv::ToLine, 2475).reveal(), "[AdvToLn:2.06\"]");
    // as Reveal Codes shows them: 0.3", 4.5", 2.06"
    let shown = crate::ui::els_to_prompt(&els);
    assert!(shown.starts_with("[L/R Mar:0.3\",0.3\"][T/B Mar:0.3\",0.3\"]"), "{shown}");
    assert!(shown.contains("[L/R Mar:4.5\",0.3\"][AdvToLn:2.06\"]Mail One"), "{shown}");
    // on paper
    let d = crate::doc::Document { els, ..Default::default() };
    let m = crate::layout::MonoMetrics;
    let l = crate::layout::layout(&d, &m);
    let pages = crate::page::build_pages(&d, &l, &m);
    let p = pages.last().unwrap();
    assert_eq!((pages.len(), p.width, p.height), (1, 11400, 4950));
    let run = |c: char| p.runs.iter().find(|r| r.text.first() == Some(&c)).unwrap().clone();
    assert_eq!(run('R').x, 360);
    assert!((360..660).contains(&run('R').y), "{}", run('R').y);
    assert_eq!(run('M').x, 5400);
    assert!((2475..2800).contains(&run('M').y), "{}", run('M').y);
    // Omit: an empty line for the return address; with a bar code below
    // the address (Setup), after it
    let mut wp = envelope_with("");
    wp.settings.envelope_bar_below = true;
    keys(&mut wp, "2");
    keys(&mut wp, "5Anna");
    press(&mut wp, F::Exit);
    keys(&mut wp, "b12345");
    press(&mut wp, F::Enter);
    keys(&mut wp, "i");
    let els = &wp.ed_ref().doc.els;
    assert_eq!(els[4], El::Code(Code::HRt));
    assert!(matches!(els[5], El::Code(Code::LRMargin { left: 5400, .. })), "{els:?}");
    assert_eq!(els.last(), Some(&El::Code(Code::Fmt(Fmt::BarCode("12345".into())))));
    assert_eq!(els[els.len() - 2], El::Code(Code::HRt));
    env_done();
}

/// A document with text: the envelope after a page break at its end (none
/// more when it ends with one); columns still on are turned off first.
#[test]
fn envelope_insert_after_text_and_columns() {
    use crate::doc::{Code, El};
    let mut wp = envelope();
    keys(&mut wp, "i");
    let els = &wp.ed_ref().doc.els;
    let k = els.iter().position(|e| *e == El::Code(Code::HPg)).expect("a page break");
    assert!(text_of(&wp)[..].starts_with("\nMs Ada Example") && matches!(els[k + 1], El::Code(Code::LRMargin { left: 360, .. })));
    assert_eq!(els.iter().filter(|e| **e == El::Code(Code::HPg)).count(), 1);
    // ending with a page break
    let mut wp = envelope_with("Text");
    press(&mut wp, F::Esc);
    wp.ed().insert_code(Code::HPg);
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    keys(&mut wp, "i");
    assert_eq!(wp.ed_ref().doc.els.iter().filter(|e| **e == El::Code(Code::HPg)).count(), 1);
    // columns on
    let mut wp = envelope_with("Text");
    press(&mut wp, F::Esc);
    let def = crate::doc::Code::ColDef { kind: crate::doc::ColKind::Newspaper, cols: vec![(1200, 5000), (5600, 9600)] };
    let e = wp.ed();
    e.cursor = 0;
    e.insert_els(&[El::Code(def), El::Code(Code::ColOn)]);
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    keys(&mut wp, "i");
    let els = &wp.ed_ref().doc.els;
    let k = els.iter().position(|e| *e == El::Code(Code::ColOff)).expect("columns off");
    assert_eq!(els[k + 1], El::Code(Code::HPg));
    assert_eq!(&els[k - 4..k], &"Text".chars().map(El::Ch).collect::<Vec<_>>()[..]);
    env_done();
}

/// Review B 9: Alt-F12 in a footnote does nothing (as in 6.2, measured);
/// the envelope of 5.1 is refused there with the message of a note open.
/// Nothing goes into the note or the document.
#[test]
fn envelope_not_from_a_note() {
    let mut wp = envelope_with("Body");
    press(&mut wp, F::Esc);
    let before = wp.ed_ref().doc.els.clone();
    crate::subedit::open(&mut wp, "Footnote", vec![], false, |_, _| {});
    keys(&mut wp, "note");
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    assert!(!screen(&wp).contains("═ Envelope ═"), "{}", screen(&wp));
    assert_eq!(crate::subedit::current(&wp).map(|_| ()), Some(()));
    let note: String = wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len());
    assert_eq!(note, "note");
    press(&mut wp, F::Exit);
    wp.close_menus();
    assert_eq!(wp.ed_ref().doc.els.iter().filter(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::HPg))).count(), 0);
    assert!(wp.ed_ref().doc.els.len() <= before.len() + 1);
    // 5.1: Shift-F8, Page, Envelope in a note: refused with a message
    crate::dlg::set(false);
    wp.settings.interface = "51".into();
    crate::subedit::open(&mut wp, "Footnote", vec![], false, |_, _| {});
    wp.message = None;
    crate::envelope::menu(&mut wp);
    assert!(wp.message.is_some() && !screen(&wp).contains("Envelope size:"), "{}", screen(&wp));
    wp.close_menus();
    env_done();
}

/// Review B 5: wide (CJK) characters take two columns in the frames and
/// the lists: nothing runs over a frame line.
#[test]
fn envelope_wide_characters_stay_in_their_frames() {
    let mut wp = envelope();
    keys(&mut wp, "5");
    for _ in 0..60 {
        press(&mut wp, F::Backspace);
    }
    let wide: String = std::iter::repeat_n('漢', 30).collect();
    keys(&mut wp, &wide);
    let top = 1;
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let cell = |c: usize, r: usize| g.get(c, r).map_or(' ', |c| c.ch);
    assert_eq!((cell(38, top + 7), cell(39, top + 7), cell(76, top + 7), cell(77, top + 7)), ('│', '│', '│', '║'));
    let (cx, _) = g.cursor.unwrap();
    assert!((40..=76).contains(&cx), "{cx}");
    press(&mut wp, F::Exit);
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let cell = |c: usize, r: usize| g.get(c, r).map_or(' ', |c| c.ch);
    assert_eq!((cell(76, top + 7), cell(77, top + 7)), ('│', '║'));
    keys(&mut wp, "i");
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    keys(&mut wp, "7");
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let cell = |c: usize, r: usize| g.get(c, r).map_or(' ', |c| c.ch);
    assert_eq!((cell(41, top + 13), cell(76, top + 13), cell(75, top + 16), cell(76, top + 16)), ('┌', '┐', '↑', '│'));
    assert_eq!((cell(76, top + 14), cell(76, top + 18)), ('│', '│'));
    wp.close_menus();
    env_done();
}

/// Review B 6: the coach's flag follows a click that starts typing in a
/// frame, and is off once the box is gone however it went.
#[test]
fn envelope_typing_flag_for_the_coach() {
    let mut wp = envelope();
    assert!(!crate::envbox62::typing());
    screen(&wp);
    wp.mouse(crate::ui::MouseKind::Down, 10, 1 + 9);
    assert!(crate::envbox62::typing() && screen(&wp).contains("Press F7 when done."), "{}", screen(&wp));
    wp.close_menus();
    assert!(!crate::envbox62::typing());
    env_done();
}

/// Print prints the envelope alone (in a test: the message that nothing
/// is printed); the document stays as it was, the box closes.  Setup
/// (Shift-F1) opens Envelope Setup; F7 there comes back to the box.
#[test]
fn envelope_print_and_setup() {
    let mut wp = envelope();
    wp.input(Input::Func(F::Setup));
    assert!(screen(&wp).contains("Envelope Setup"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    assert!(screen(&wp).contains("═ Envelope ═"), "{}", screen(&wp));
    let n = wp.ed_ref().doc.els.len();
    keys(&mut wp, "p");
    assert!(wp.screens.is_empty());
    assert_eq!(wp.ed_ref().doc.els.len(), n);
    let s = screen(&wp);
    assert!(s.contains("1 page(s) of Envelope"), "{s}");
    assert_eq!(crate::envbox62::last_addresses(true).len(), 1);
    env_done();
}

/// Review 2B 7: a return address saved as the default with a `|` and a
/// blank at its start comes back as it was, also through the settings
/// file: Alt-F12, 3, 4, ` a|b`, F7, Insert, Alt-F12 again.
#[test]
fn envelope_default_return_address_keeps_every_character() {
    let mut wp = envelope();
    keys(&mut wp, "3");
    keys(&mut wp, "4");
    for _ in 0..40 {
        press(&mut wp, F::Backspace);
    }
    keys(&mut wp, " a|b");
    press(&mut wp, F::Exit);
    keys(&mut wp, "i");
    assert!(wp.screens.is_empty(), "{}", screen(&wp));
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    assert_eq!(crate::envelope::draft().ret, " a|b");
    assert!(lines(&wp)[1 + 7].starts_with("║│ a|b"), "{}", screen(&wp));
    wp.close_menus();
    // the settings written and read again
    wp.settings = crate::settings::Settings::parse(&wp.settings.text());
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    assert_eq!(crate::envelope::draft().ret, " a|b");
    wp.close_menus();
    env_done();
}

/// Review 2B 2: Esc while an address is typed loses nothing, however
/// often it is pressed; F7 then keeps all of it.
#[test]
fn envelope_esc_while_typing_loses_nothing() {
    let mut wp = envelope();
    keys(&mut wp, "5");
    press(&mut wp, F::Enter);
    keys(&mut wp, "USA");
    for _ in 0..3 {
        press(&mut wp, F::Esc);
        press(&mut wp, F::Cancel);
    }
    assert!(screen(&wp).contains("Press F7 when done.") && screen(&wp).contains("USA"), "{}", screen(&wp));
    press(&mut wp, F::Exit);
    assert_eq!(crate::envelope::draft().mail, "Ms Ada Example\n4 Mill Lane\nOldtown AB1 2CD\nUSA");
    wp.close_menus();
    env_done();
}

/// Review 2B 8, as measured on the real 6.2: a mailing address longer
/// than the envelope has room for goes on on the next page (13 lines on a
/// COM 10 envelope: 10 on it, the page breaks before the 11th); nothing
/// is printed into the bottom margin.
#[test]
fn envelope_a_long_address_goes_on_on_the_next_page() {
    let mut wp = envelope_with("");
    keys(&mut wp, "5");
    for k in 1..=13 {
        if k > 1 {
            press(&mut wp, F::Enter);
        }
        keys(&mut wp, &format!("Line{k}"));
    }
    press(&mut wp, F::Exit);
    keys(&mut wp, "i");
    let d = wp.ed_ref().doc.clone();
    let m = crate::layout::MonoMetrics;
    let l = crate::layout::layout(&d, &m);
    let pages = crate::page::build_pages(&d, &l, &m);
    assert_eq!(pages.len(), 2);
    let text = |p: &crate::page::Page| p.runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join("|");
    let (one, two) = (text(&pages[0]), text(&pages[1]));
    assert!(one.contains("Line10") && !one.contains("Line11"), "{one}");
    assert!(two.contains("Line11") && two.contains("Line13"), "{two}");
    let p = &pages[0];
    assert_eq!((p.width, p.height), (11400, 4950));
    let line1 = p.runs.iter().find(|r| r.text.iter().collect::<String>().starts_with("Line1")).unwrap();
    assert!((2475..2800).contains(&line1.y), "{}", line1.y);
    for r in &p.runs {
        assert!(r.y <= 4950 - 360, "{} at {}", r.text.iter().collect::<String>(), r.y);
    }
    env_done();
}

/// Review 2B 9: a document that holds only a footnote (or a tab) is not
/// empty: the envelope goes in after a page break; with Track Changes on
/// the envelope is marked as inserted (in both interfaces).
#[test]
fn envelope_after_a_note_and_with_track_changes() {
    use crate::doc::{Code, El, NoteKind};
    let mut wp = envelope_with("");
    press(&mut wp, F::Esc);
    wp.ed().insert_els(&[El::Code(Code::Note { kind: NoteKind::Foot, els: "note".chars().map(El::Ch).collect() })]);
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    keys(&mut wp, "5Ann");
    press(&mut wp, F::Exit);
    keys(&mut wp, "i");
    let els = &wp.ed_ref().doc.els;
    assert!(matches!(els[0], El::Code(Code::Note { .. })) && els[1] == El::Code(Code::HPg), "{els:?}");
    let mut wp = envelope_with("");
    press(&mut wp, F::Esc);
    wp.ed().insert_code(Code::Tab);
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    keys(&mut wp, "5Ann");
    press(&mut wp, F::Exit);
    keys(&mut wp, "i");
    assert_eq!(wp.ed_ref().doc.els[1], El::Code(Code::HPg));
    // Track Changes (6.2)
    let mut wp = envelope();
    wp.ed().doc.track = true;
    let n = wp.ed_ref().doc.els.len();
    keys(&mut wp, "i");
    let els = &wp.ed_ref().doc.els;
    assert!(matches!(&els[n], El::Code(Code::RevOn { del: false, .. })) && els[n + 1] == El::Code(Code::HPg), "{:?}", &els[n..]);
    assert_eq!(els.last(), Some(&El::Code(Code::RevOff { del: false })));
    assert_eq!(crate::track::count_changes(&wp.ed_ref().doc), 1);
    env_done();
    // (5.1)
    let mut wp = Wp::new(80, 25);
    wp.settings.envelope_bar = 1;
    keys(&mut wp, "Dear Sir,");
    wp.ed().doc.track = true;
    let n = wp.ed_ref().doc.els.len();
    crate::envelope::menu(&mut wp);
    keys(&mut wp, "1");
    press(&mut wp, F::Exit);
    keys(&mut wp, "Ada");
    press(&mut wp, F::Exit);
    let els = &wp.ed_ref().doc.els;
    assert!(matches!(&els[n], El::Code(Code::RevOn { del: false, .. })) && els[n + 1] == El::Code(Code::HPg), "{:?}", &els[n..]);
    assert_eq!(els.last(), Some(&El::Code(Code::RevOff { del: false })));
}

/// Review 2B 9: Print makes its page as Insert would at the end of the
/// document: with the document's Initial Codes and the font in force at
/// its end.
#[test]
fn envelope_print_uses_the_documents_codes_and_font() {
    use crate::doc::{Code, El};
    let mut wp = envelope();
    press(&mut wp, F::Esc);
    let mut f = wp.ed_ref().doc.init.font.clone();
    f.name = "Arial".into();
    f.size_cpt = 1400;
    wp.ed().doc.initial_codes.push(El::Code(Code::Just(crate::doc::Justify::Center)));
    let end = wp.ed_ref().doc.els.len();
    wp.ed().cursor = end;
    wp.ed().insert_code(Code::Font(f.clone()));
    press(&mut wp, F::Other(crate::keys::K62_ENVELOPE));
    let d = crate::envelope::print_document(&wp);
    assert_eq!(d.els[0], El::Code(Code::Font(f)));
    assert_eq!(d.initial_codes, wp.ed_ref().doc.initial_codes);
    assert!(!d.plain_text(0, d.len()).contains("Dear"), "only the envelope");
    wp.close_menus();
    env_done();
}

/// The block is the mailing address when the box opens.
#[test]
fn envelope_takes_the_block() {
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    keys(&mut wp, "To Bob Block, Town");
    wp.ed().block_anchor = Some(3);
    wp.input(Input::Func(F::Other(crate::keys::K62_ENVELOPE)));
    let l = lines(&wp);
    let top = row_of(&l, "═ Envelope ═");
    assert_eq!(row_of(&l[top..], "Bob Block, Town"), 7, "{}", l.join("\n"));
    assert!(!l[top + 7].contains("To Bob"));
    wp.close_menus();
    crate::dlg::set(false);
}

// ------------------------------------------------- 3. Character Format

/// Issue 25: Character Format as 6.2 has it: 7 Special Codes, 8 Drop
/// Cap, the values in 6.2's column; V of this program stays with the
/// overstrikes.
#[test]
fn character_format_as_6_2() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "6");
    let l = lines(&wp);
    has_all(&screen(&wp), &["5. Create Overstrike...", "6. Edit Overstrike...", "V. Convert Overstrike to a Character", "7. Special Codes...", "8. Drop Cap..."]);
    let frame = l[row_of(&l, "Decimal/Align")].chars().position(|c| c == '║').unwrap();
    for s in ["Decimal/Align Character:", "Thousands Separator:", "Spaces Between Dots:"] {
        let r = row_of(&l, s);
        let v = l[r].chars().enumerate().skip(frame + 1).filter(|&(_, c)| c != ' ' && c != '║').last().map(|p| p.0).unwrap();
        assert_eq!(v, frame + 32, "{s}\n{}", l.join("\n"));
    }
    assert_eq!(row_of(&l, "8. Drop Cap") - row_of(&l, "7. Special Codes"), 2);
    // (the box 45 wide, as 6.2's)
    let top = &l[row_of(&l, "═ Character Format ═")];
    assert_eq!(top.chars().position(|c| c == '╗'), Some(frame + 44), "{}", l.join("\n"));
    crate::dlg::set(false);
    // (5.1: as before, no Special Codes)
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "4");
    assert!(!screen(&wp).contains("Special Codes"));
}

/// Special Codes: a number or letter picks a code, Insert (Enter) puts it
/// in and goes back to the document; dim codes cannot be picked; Esc goes
/// back to Character Format; F7 inserts too.
#[test]
fn special_codes_insert_the_code() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "67");
    let l = lines(&wp);
    let top = row_of(&l, "═ Special Codes ═");
    assert_eq!(col_of(&l, "Hard Tab Codes with Dot Leaders"), 39);
    assert_eq!((row_of(&l, "1. ( ) Left (Home,Tab)") - top, col_of(&l, "1. ( ) Left (Home,Tab)")), (3, 5));
    assert_eq!((row_of(&l, "5. ( ) Left (Home,Home,Tab)") - top, col_of(&l, "5. ( ) Left (Home,Home,Tab)")), (3, 40));
    assert_eq!((row_of(&l, "W. ( ) Hyphenation Ignore Word") - top, row_of(&l, "H. ( ) Hard Space") - top), (13, 9));
    assert_eq!(row_of(&l, "Insert    Cancel") - top, 15);
    // a dim one: nothing
    keys(&mut wp, "5");
    assert!(!screen(&wp).contains("(■)"), "{}", screen(&wp));
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("2. (■) Center"), "{}", screen(&wp));
    let n = wp.ed_ref().doc.els.len();
    wp.input(Input::Func(F::Enter));
    assert!(wp.screens.is_empty(), "{}", screen(&wp));
    let e = wp.ed_ref();
    assert_eq!(e.doc.els.len(), n + 1);
    assert_eq!(e.doc.els[e.cursor - 1], crate::doc::El::Code(crate::doc::Code::Fmt(crate::fmt::Fmt::HardTab(crate::doc::TabKind::Center))));
    // the others, by their letters, with F7
    for (k, code) in [("h", crate::doc::Code::HardSpace), ("a", crate::doc::Code::HardHyphen), ("s", crate::doc::Code::SoftHyphen), ("f", crate::doc::Code::Fmt(crate::fmt::Fmt::ISRt)), ("w", crate::doc::Code::Fmt(crate::fmt::Fmt::CancelHyph))] {
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "67");
        keys(&mut wp, k);
        wp.input(Input::Func(F::Exit));
        assert!(wp.screens.is_empty(), "{k}");
        let e = wp.ed_ref();
        assert_eq!(e.doc.els[e.cursor - 1], crate::doc::El::Code(code), "{k}");
    }
    // Y: a hyphen
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "67y");
    wp.input(Input::Func(F::Enter));
    let e = wp.ed_ref();
    assert_eq!(e.doc.els[e.cursor - 1], crate::doc::El::Ch('-'));
    // Esc, and Insert with none picked: back to Character Format
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "67");
    wp.input(Input::Func(F::Esc));
    assert!(screen(&wp).contains("═ Character Format ═") && !screen(&wp).contains("Special Codes ═"), "{}", screen(&wp));
    keys(&mut wp, "7");
    wp.input(Input::Func(F::Enter));
    assert!(screen(&wp).contains("═ Character Format ═"), "{}", screen(&wp));
    crate::dlg::set(false);
}

// ------------------------------------------------------------ 4. Graphics

/// Issue 25: the Graphics box as 6.2's: 55 wide, Retrieve Image one
/// column further right (under the numbers), Graphics Lines Create, Edit,
/// Styles; Options and the lines of one direction in the boxes the groups
/// open (B or L again).
#[test]
fn graphics_box_as_6_2() {
    let mut wp = fresh();
    wp.input(Input::Func(F::Graphics));
    let l = lines(&wp);
    let top = row_of(&l, "═ Graphics ═");
    let x = l[top].chars().position(|c| c == '╔').unwrap();
    assert_eq!(l[top].chars().count() - x, 55, "{}", l.join("\n"));
    assert_eq!(col_of(&l, "Retrieve Image... Shft+F10"), x + 3, "{}", l.join("\n"));
    assert_eq!(col_of(&l, "1. Graphics Boxes"), x + 2);
    assert_eq!(col_of(&l, "3. Borders"), x + 28);
    assert!(!screen(&wp).contains("Options") && !screen(&wp).contains("Horizontal"), "{}", screen(&wp));
    let r = row_of(&l, "2. Graphics Lines");
    assert!(l[r + 1].contains("Create...") && l[r + 2].contains("Edit...") && l[r + 3].contains("Styles..."), "{}", l.join("\n"));
    // Lines, Create: the box Create Graphics Line, 1 Line Orientation Vertical
    keys(&mut wp, "21");
    assert!(screen(&wp).contains("Create Graphics Line"), "{}", screen(&wp));
    keys(&mut wp, "1");
    wp.input(Input::Func(F::Down));
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    wp.close_menus();
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::GLine(g)) if g.vertical)));
    // Lines, Edit: Select Graphics Line To Edit, then Edit Graphics Line
    wp.input(Input::Func(F::Graphics));
    keys(&mut wp, "22");
    assert!(screen(&wp).contains("Select Graphics Line To Edit"), "{}", screen(&wp));
    wp.input(Input::Func(F::Enter));
    assert!(screen(&wp).contains("Edit Graphics Line") && screen(&wp).contains("[Vertical"), "{}", screen(&wp));
    wp.close_menus();
    // the Options of the boxes: B again
    let mut wp = fresh();
    wp.input(Input::Func(F::Graphics));
    keys(&mut wp, "bb5");
    assert!(screen(&wp).contains("Box Options"), "{}", screen(&wp));
    crate::dlg::set(false);
}

// ------------------------------------------------------------ small screens

/// The new boxes on small screens: drawn without a panic, their keys
/// still work.
#[test]
fn new_boxes_on_small_screens() {
    for (cols, rows) in [(80, 25), (60, 18), (30, 8), (20, 6), (12, 4), (1, 1)] {
        for path in ["env", "spc"] {
            let mut wp = if path == "env" { envelope() } else { fresh() };
            if path == "spc" {
                wp.input(Input::Func(F::Format));
                keys(&mut wp, "67");
            }
            wp.resize(cols, rows);
            // (the Envelope box: its lists, a frame typed in with wide
            // characters and many lines, the question of Close, the bar
            // code, Setup and its groups)
            let steps: &[&str] = if path == "env" {
                &["", "4", "x", "\u{1}", "1", "en", "\u{2}", "6", "\u{2}", "7", "\u{2}", "5", "漢字漢字漢字漢字漢字漢字漢字漢字漢字漢字", "\u{3}", "\u{3}", "\u{3}", "\u{1}", "\u{1}", "\u{2}", "8", "123", "\u{2}", "\u{4}", "2", "\u{2}", "a", "\u{2}", "\u{1}", "\u{1}"]
            } else {
                &["", "4", "x", "\u{1}"]
            };
            for k in steps {
                match *k {
                    "\u{1}" => wp.input(Input::Func(F::Exit)),
                    "\u{2}" => wp.input(Input::Func(F::Esc)),
                    "\u{3}" => wp.input(Input::Func(F::Enter)),
                    "\u{4}" => wp.input(Input::Func(F::Setup)),
                    k => keys(&mut wp, k),
                }
                let mut g = crate::grid::Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
            }
            for f in [F::Tab, F::Down, F::Enter, F::Esc] {
                wp.input(Input::Func(f));
                let mut g = crate::grid::Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
            }
        }
    }
    env_done();
}
