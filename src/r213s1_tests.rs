//! Round 2.0.13, the 6.2 interface: the boxes of Exit (issue 58), the
//! Merge Codes boxes (issue 64), Ctrl-V and Edit, Paste with the
//! clipboard of the system (issue 63).  Places and keys as measured on
//! the real 6.2 (runs S1_ex*, S1_mc*, S1pr2).

use crate::doc::{Attr, Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;
use std::path::PathBuf;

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
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
}

fn six() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp
}

/// At its end a test leaves the 5.1 interface, as the others expect it.
struct Usual;
impl Drop for Usual {
    fn drop(&mut self) {
        crate::dlg::set(false);
    }
}

fn text(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51_r213s1_{name}_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The lines `rows` of the screen from column `x` on.
fn part(wp: &Wp, x: usize, from: usize, n: usize) -> Vec<String> {
    lines(wp)[from..from + n].iter().map(|l| l.chars().skip(x).collect()).collect()
}

fn cursor(wp: &Wp) -> (usize, usize) {
    grid(wp).cursor.map(|c| (c.1, c.0)).unwrap()
}

// ------------------------------------------------------------ F7 (issue 58)

#[test]
fn the_save_question_as_6_2() {
    let _u = Usual;
    let mut wp = six();
    keys(&mut wp, "hello");
    f(&mut wp, F::Exit);
    assert_eq!(
        part(&wp, 17, 8, 8),
        [
            "╔═══════════════ Document 1 ════════════════╗",
            "║                                           ║",
            "║             Save (Untitled)?              ║",
            "║                                           ║",
            "║        Document has been modified.        ║",
            "║                                           ║",
            "║   Save As...     Yes      No     Cancel   ║",
            "╚═══════════════════════════════════════════╝",
        ],
        "{}",
        screen(&wp)
    );
    // Yes has the focus; Tab: No, Cancel, Save As
    let mut at = vec![cursor(&wp)];
    for _ in 0..4 {
        f(&mut wp, F::Tab);
        at.push(cursor(&wp));
    }
    assert_eq!(at, [(14, 36), (14, 45), (14, 52), (14, 21), (14, 36)]);
    // F7 again: out of the box, the text is as it was
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens() && !wp.quit && text(&wp) == "hello");
}

#[test]
fn no_and_the_exit_box() {
    let _u = Usual;
    let mut wp = six();
    keys(&mut wp, "hello");
    f(&mut wp, F::Exit);
    keys(&mut wp, "n");
    assert_eq!(
        part(&wp, 19, 8, 9),
        [
            "╔════════════════ Exit ═════════════════╗",
            "║                                       ║",
            "║      Exit Blue Screen Writer 51?      ║",
            "║                                       ║",
            "║     Changes have not been saved.      ║",
            "║  Press Cancel to return to document.  ║",
            "║                                       ║",
            "║              Yes      No     Cancel   ║",
            "╚═══════════════════════════════════════╝",
        ],
        "{}",
        screen(&wp)
    );
    assert_eq!(cursor(&wp), (15, 50));
    // Enter is Cancel here, and so is F7: nothing is lost
    keys(&mut wp, "\n");
    assert!(!wp.has_screens() && text(&wp) == "hello");
    f(&mut wp, F::Exit);
    keys(&mut wp, "n");
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens() && text(&wp) == "hello");
    // No, No: an empty screen; No, Yes: out of the program
    f(&mut wp, F::Exit);
    keys(&mut wp, "nn");
    assert!(!wp.has_screens() && !wp.quit && text(&wp).is_empty());
    keys(&mut wp, "x");
    f(&mut wp, F::Exit);
    keys(&mut wp, "ny");
    assert!(wp.quit);
    // with another document in use
    let mut wp = six();
    keys(&mut wp, "one");
    f(&mut wp, F::Switch);
    keys(&mut wp, "two");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Document 2 ═"), "{}", screen(&wp));
    keys(&mut wp, "n");
    assert!(screen(&wp).contains("  Exit Document 2?  "), "{}", screen(&wp));
    keys(&mut wp, "y");
    assert!(!wp.quit && text(&wp) == "one");
}

#[test]
fn a_document_with_a_name() {
    let _u = Usual;
    let d = folder("named");
    let p = d.join("abc.docx");
    let mut wp = six();
    wp.cwd = d.clone();
    keys(&mut wp, "hello");
    wp.do_save(&p);
    // not changed: no remark, Enter is No, then the plain Exit box with No
    f(&mut wp, F::Exit);
    let s = screen(&wp);
    assert!(s.contains("═ Document 1 ═") && s.contains("abc.docx?") && !s.contains("modified"), "{s}");
    keys(&mut wp, "\n");
    let s = screen(&wp);
    assert!(s.contains("═ Exit ═") && s.contains("Exit Blue Screen Writer 51?") && !s.contains("Changes"), "{s}");
    // F7 there goes back to the text too
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens() && text(&wp) == "hello");
    // changed: Yes saves under the name at once, then Exit
    keys(&mut wp, "!");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Document has been modified."), "{}", screen(&wp));
    keys(&mut wp, "y");
    let s = screen(&wp);
    assert!(s.contains("═ Exit ═") && !s.contains("Replace") && !s.contains("Changes"), "{s}");
    let now = crate::fileio::load(&p).unwrap();
    assert!(now.plain_text(0, now.len()).starts_with("hello!"));
    f(&mut wp, F::Cancel);
    // Save As: the box with the name to change, then Exit
    f(&mut wp, F::Exit);
    keys(&mut wp, "s");
    let s = screen(&wp);
    assert!(s.contains("Save Document 1") && s.contains("abc.docx"), "{s}");
    f(&mut wp, F::Cancel);
    // a file another program changed: asked first
    std::thread::sleep(std::time::Duration::from_millis(30));
    std::fs::write(&p, b"something else, and longer").unwrap();
    keys(&mut wp, "?");
    f(&mut wp, F::Exit);
    keys(&mut wp, "y");
    assert!(screen(&wp).contains("Replace"), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    assert_eq!(std::fs::read(&p).unwrap(), b"something else, and longer");
    // a save that fails: the document stays, no Exit question
    wp.ed().path = Some(d.join("no such folder").join("x.docx"));
    wp.ed().modified = true;
    f(&mut wp, F::Exit);
    keys(&mut wp, "y");
    assert!(!wp.has_screens() && wp.message.as_deref().is_some_and(|m| m.contains("ERROR")), "{:?}\n{}", wp.message, screen(&wp));
    let _ = std::fs::remove_dir_all(&d);
}

/// The box on the screen `g`: its frame is whole, and outside of it (but
/// for its shadow) the screen is as `plain`, without the box.
fn whole_box(plain: &Grid, g: &Grid, what: &str) {
    let at = |g: &Grid, x: usize, y: usize| g.cells[y * g.cols + x].ch;
    let all = || g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>().join("\n");
    let find = |ch: char| {
        let v: Vec<usize> = (0..g.cells.len()).filter(|&k| g.cells[k].ch == ch).collect();
        assert_eq!(v.len(), 1, "{what} {ch}: \n{}", all());
        (v[0] % g.cols, v[0] / g.cols)
    };
    let ((x0, y0), (x1, y1)) = (find('╔'), find('╝'));
    assert_eq!((find('╗'), find('╚')), ((x1, y0), (x0, y1)), "{what}\n{}", all());
    for y in y0 + 1..y1 {
        assert!(at(g, x0, y) == '║' && at(g, x1, y) == '║', "{what}, line {y}:\n{}", all());
    }
    assert!((x0 + 1..x1).all(|x| at(g, x, y1) == '═'), "{what}, below:\n{}", all());
    for y in 0..g.rows {
        for x in (0..g.cols).filter(|&x| y < y0 || y > y1 || x < x0 || x > x1) {
            assert_eq!(at(g, x, y), at(plain, x, y), "{what}, {x},{y} outside:\n{}", all());
        }
    }
    assert!(y1 < g.rows - 1, "{what}, the status line:\n{}", all());
}

#[test]
fn a_long_name_and_a_small_screen() {
    let _u = Usual;
    let mut wp = six();
    keys(&mut wp, "x");
    wp.ed().path = Some(PathBuf::from(format!("C:\\{}\\letter.docx", "a long folder name\\".repeat(9))));
    f(&mut wp, F::Exit);
    let s = screen(&wp);
    assert!(s.contains("letter.docx?") && s.contains("Save C:\\"), "{s}");
    for (c, r) in [(40, 25), (40, 20), (80, 20), (72, 25)] {
        for col in [false, true] {
            let mut wp = six();
            wp.cols = c;
            wp.rows = r;
            keys(&mut wp, "x");
            let plain = grid(&wp);
            f(&mut wp, F::Exit);
            whole_box(&plain, &grid(&wp), "Exit");
            assert!(screen(&wp).contains("Save As...") && screen(&wp).contains("Cancel"), "{}", screen(&wp));
            keys(&mut wp, "n");
            whole_box(&plain, &grid(&wp), "Exit, no");
            f(&mut wp, F::Cancel);
            for k in 1..4u8 {
                wp.ed().doc.opts.merge_kind = 0;
                f(&mut wp, F::MergeCodes);
                whole_box(&plain, &grid(&wp), "the kind");
                if col {
                    f(&mut wp, F::Tab);
                    whole_box(&plain, &grid(&wp), "the kind, Tab");
                    f(&mut wp, F::MarRel);
                    keys(&mut wp, "1");
                }
                keys(&mut wp, &k.to_string());
                for n in 0..14 {
                    whole_box(&plain, &grid(&wp), &format!("kind {k}, Tab {n}"));
                    f(&mut wp, F::Tab);
                }
                let s = screen(&wp);
                for t in ["Merge Codes... Shft+F9", "Show Full Codes", "Hide Codes", "Change File Type...", "Display of Merge Codes"] {
                    assert!(s.contains(t), "{t} on {c}x{r}: {s}");
                }
                assert_eq!(s.contains("Print"), k == 2, "{s}");
                keys(&mut wp, "d");
                whole_box(&plain, &grid(&wp), "Display");
                f(&mut wp, F::Cancel);
                f(&mut wp, F::Cancel);
                assert!(!wp.has_screens());
            }
        }
    }
    for (c, r) in [(20, 6), (30, 8), (12, 4), (200, 60)] {
        let mut wp = six();
        wp.cols = c;
        wp.rows = r;
        keys(&mut wp, "x");
        f(&mut wp, F::Exit);
        grid(&wp);
        keys(&mut wp, "n");
        grid(&wp);
        for k in 1..4u8 {
            let mut wp = six();
            wp.cols = c;
            wp.rows = r;
            f(&mut wp, F::MergeCodes);
            grid(&wp);
            f(&mut wp, F::Tab);
            grid(&wp);
            f(&mut wp, F::MarRel);
            keys(&mut wp, "1");
            keys(&mut wp, &k.to_string());
            grid(&wp);
            keys(&mut wp, "d");
            grid(&wp);
        }
    }
}

/// The 5.1 interface asks as before.
#[test]
fn exit_in_5_1_is_what_it_was() {
    let _u = Usual;
    let mut wp = six();
    crate::dlg::set(false);
    wp.settings.interface = "51".into();
    keys(&mut wp, "hello");
    f(&mut wp, F::Exit);
    assert!(lines(&wp)[24].starts_with("Save document? Yes (No)"), "{}", screen(&wp));
    keys(&mut wp, "n");
    assert!(lines(&wp)[24].starts_with("Exit Blue Screen Writer 51? No (Yes)"), "{}", screen(&wp));
    keys(&mut wp, "n");
    assert!(text(&wp).is_empty() && !wp.quit);
}

// ------------------------------------------------------ Shift-F9 (issue 64)

#[test]
fn what_is_the_document() {
    let _u = Usual;
    let mut wp = six();
    f(&mut wp, F::MergeCodes);
    let l = lines(&wp);
    let at = |r: usize, s: &str| assert!(l[r].chars().skip(9).collect::<String>().starts_with(s), "line {r}: {}\n{}", l[r], l.join("\n"));
    at(1, "╔═══════════════════════ Merge Codes ══════════════════════╗");
    at(3, "║    Select the type of merge document you are creating.   ║");
    at(5, "║ ──────────────────────────────────────────────────────── ║");
    at(7, "║    1. (■) Form                                           ║");
    at(14, "║    2. ( ) Data [Text]                                    ║");
    at(15, "║    3. ( ) Data [Table]                                   ║");
    at(20, "║       This list can be in a normal document or a table.  ║");
    at(22, "╚══════════════════════════════════════════════════════════╝");
    assert_eq!(cursor(&wp), (7, 21));
    // Down goes through the three (the mark stays), Tab to OK
    f(&mut wp, F::Down);
    assert_eq!(cursor(&wp), (14, 21));
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    assert_eq!(cursor(&wp), (7, 21));
    f(&mut wp, F::Tab);
    assert_eq!(cursor(&wp), (21, 49));
    assert!(lines(&wp)[3].contains("║ 1. Select the type") && lines(&wp)[7].contains("║       (■) Form"), "{}", screen(&wp));
    f(&mut wp, F::Tab);
    assert_eq!(cursor(&wp), (21, 59));
    f(&mut wp, F::Tab);
    assert_eq!(cursor(&wp), (3, 14));
    // Shift-F9 does nothing here; Esc leaves, the kind stays unsaid
    f(&mut wp, F::MergeCodes);
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens() && wp.ed_ref().doc.opts.merge_kind == 0);
    // Enter takes the one with the focus
    f(&mut wp, F::MergeCodes);
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("═ Merge Codes (Text Data File) ═"), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    // Change File Type: the kind is marked; the choice ends the boxes
    f(&mut wp, F::MergeCodes);
    keys(&mut wp, "t");
    assert!(lines(&wp)[14].contains("2. (■) Data [Text]") && cursor(&wp) == (14, 21), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("═ Merge Codes (Text Data File) ═"), "{}", screen(&wp));
    keys(&mut wp, "t1");
    assert!(!wp.has_screens() && wp.ed_ref().doc.opts.merge_kind == 1);
}

#[test]
fn the_box_of_each_kind() {
    let _u = Usual;
    let mut wp = six();
    wp.settings.merge_display = 0;
    f(&mut wp, F::MergeCodes);
    keys(&mut wp, "1");
    assert_eq!(
        part(&wp, 3, 6, 12),
        [
            "╔═══════════════════════ Merge Codes (Form File) ═══════════════════════╗",
            "║                                                                       ║",
            "║ ┌─Common Merge Codes───────────┐ ┌─6. Display of Merge Codes────────┐ ║",
            "║ │ 1. Field                     │ │                                  │ ║",
            "║ │ 2. Keyboard                  │ │    (■) Show Full Codes           │ ║",
            "║ │ 3. Page Off                  │ │    ( ) Show Codes as Icons       │ ║",
            "║ │ 4. Comment                   │ │    ( ) Hide Codes                │ ║",
            "║ │ 5. Variable                  │ │                                  │ ║",
            "║ └──────────────────────────────┘ └──────────────────────────────────┘ ║",
            "║                                                                       ║",
            "║   Merge Codes... Shft+F9    Change File Type...      OK      Cancel   ║",
            "╚═══════════════════════════════════════════════════════════════════════╝",
        ],
        "{}",
        screen(&wp)
    );
    assert_eq!(cursor(&wp), (16, 56));
    // 6: its three choices have the numbers now
    keys(&mut wp, "6");
    let s = screen(&wp);
    assert!(s.contains("┌────Display of Merge Codes────────┐") && s.contains("│ 2. ( ) Show Codes as Icons") && s.contains("│    Keyboard  ") && cursor(&wp) == (10, 47), "{s}");
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("2. Keyboard"), "{}", screen(&wp));
    // Field without its name: back to the box; with it: both boxes go
    // (the first Esc leaves the field, the second the box)
    keys(&mut wp, "1");
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("═ Merge Codes (Form File) ═"), "{}", screen(&wp));
    keys(&mut wp, "1nm\n\n");
    assert!(!wp.has_screens() && text(&wp).contains("nm"), "{}", screen(&wp));
    // Shift-F9 twice: all codes, Esc: the box again
    f(&mut wp, F::MergeCodes);
    f(&mut wp, F::MergeCodes);
    assert!(screen(&wp).contains("All Merge Codes"));
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("═ Merge Codes (Form File) ═"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens());

    let mut wp = six();
    wp.settings.merge_display = 0;
    f(&mut wp, F::MergeCodes);
    keys(&mut wp, "2");
    assert_eq!(
        part(&wp, 3, 7, 12),
        [
            "╔════════════════════ Merge Codes (Text Data File) ═════════════════════╗",
            "║                                                                       ║",
            "║ ┌─Common Merge Codes────────────┐ ┌─4. Display of Merge Codes───────┐ ║",
            "║ │  1. End Field                 │ │    (■) Show Full Codes          │ ║",
            "║ │  2. End Record                │ │    ( ) Show Codes as Icons      │ ║",
            "║ │  3. Field Names...            │ │    ( ) Hide Codes               │ ║",
            "║ └───────────────────────────────┘ └─────────────────────────────────┘ ║",
            "║                                                                       ║",
            "║   Merge Codes... Shft+F9                                              ║",
            "║                                                                       ║",
            "║           Print             Change File Type...      OK      Cancel   ║",
            "╚═══════════════════════════════════════════════════════════════════════╝",
        ],
        "{}",
        screen(&wp)
    );
    // Tab in the order of 6.2
    let mut at = vec![cursor(&wp)];
    for _ in 0..9 {
        f(&mut wp, F::Tab);
        at.push(cursor(&wp));
    }
    assert_eq!(at, [(17, 56), (17, 66), (15, 7), (17, 15), (10, 11), (11, 11), (12, 11), (17, 45), (9, 44), (17, 56)]);

    let mut wp = six();
    wp.settings.merge_display = 0;
    f(&mut wp, F::MergeCodes);
    keys(&mut wp, "3");
    assert_eq!(
        part(&wp, 3, 4, 16),
        [
            "╔════════════════════ Merge Codes (Table Data File) ════════════════════╗",
            "║ ┌───────────────────────────────────────────────────────────────────┐ ║",
            "║ │ 1. Create a Table with Field Names...                             │ ║",
            "║ └───────────────────────────────────────────────────────────────────┘ ║",
            "║ ┌─Table Edit──────────────────────┐ ┌─8. Display of Merge Codes─────┐ ║",
            "║ │  2. Add a Row (above)           │ │    (■) Show Full Codes        │ ║",
            "║ │  3. Add a Row (below)           │ │    ( ) Show Codes as Icons    │ ║",
            "║ │  4. Delete a Row                │ │    ( ) Hide Codes             │ ║",
            "║ │  ─────────────────────────────  │ └───────────────────────────────┘ ║",
            "║ │  5. Add a Column (left)         │                                   ║",
            "║ │  6. Add a Column (right)        │                                   ║",
            "║ │  7. Delete a Column             │                                   ║",
            "║ └─────────────────────────────────┘                                   ║",
            "║                                                                       ║",
            "║   Merge Codes... Shft+F9    Change File Type...      OK      Cancel   ║",
            "╚═══════════════════════════════════════════════════════════════════════╝",
        ],
        "{}",
        screen(&wp)
    );
}

/// Print of a text data file: the records on one page (as the real 6.2
/// prints them), the document itself unchanged.
#[test]
fn print_of_a_data_file_has_no_page_breaks() {
    let _u = Usual;
    let mut wp = six();
    f(&mut wp, F::MergeCodes);
    keys(&mut wp, "2");
    f(&mut wp, F::Cancel);
    for w in ["aa", "bb"] {
        keys(&mut wp, w);
        f(&mut wp, F::EndField);
        f(&mut wp, F::MergeCodes);
        keys(&mut wp, "2");
    }
    let breaks = |wp: &Wp| wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::HPg))).count();
    assert_eq!(breaks(&wp), 2);
    f(&mut wp, F::MergeCodes);
    keys(&mut wp, "p");
    assert!(!wp.has_screens() && breaks(&wp) == 2);
    assert!(wp.message.as_deref().is_some_and(|m| m.contains("1 page(s)")), "{:?}", wp.message);
}

// ------------------------------------------------------ Ctrl-V (issue 63)

fn ctrl_v(wp: &mut Wp) {
    wp.shortcut62('V');
}

fn block(wp: &mut Wp, a: usize, b: usize) {
    wp.ed().cursor = b;
    wp.ed().block_anchor = Some(a);
}

#[test]
fn ctrl_v_takes_what_was_copied_last() {
    let _u = Usual;
    // text of another program is there when the program starts
    crate::clipboard::from_another_program("from outside");
    let mut wp = six();
    assert!(crate::move62::can_paste(&wp));
    ctrl_v(&mut wp);
    assert_eq!(text(&wp), "from outside");
    assert!(crate::menubar::run_path(&mut wp, "Edit > Paste"));
    assert_eq!(text(&wp), "from outsidefrom outside");
    // copied here: with its codes
    let mut wp = six();
    wp.ed().set_els(vec![El::Code(Code::AttrOn(Attr::Bold)), El::Ch('b'), El::Code(Code::AttrOff(Attr::Bold)), El::Ch('c')]);
    block(&mut wp, 0, 3);
    wp.shortcut62('C');
    wp.ed().cursor = 4;
    ctrl_v(&mut wp);
    assert_eq!(text(&wp), "bcb");
    assert_eq!(wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::AttrOn(Attr::Bold)))).count(), 2);
    // another program copied something since: that
    crate::clipboard::from_another_program("new");
    ctrl_v(&mut wp);
    assert_eq!(text(&wp), "bcbnew");
    // Ctrl-F4, Paste Block stays the block of this program
    f(&mut wp, F::Move);
    keys(&mut wp, "p");
    assert_eq!(text(&wp), "bcbnewb");
    // cut here once more: that
    let n = wp.ed_ref().doc.els.len();
    keys(&mut wp, "zz");
    block(&mut wp, n, n + 2);
    assert!(crate::menubar::run_path(&mut wp, "Edit > Cut"));
    ctrl_v(&mut wp);
    ctrl_v(&mut wp);
    assert_eq!(text(&wp), "bcbnewbzzzz");
}

/// A rectangle (or tabular column) is kept in the program only: it goes in until
/// something is copied after it.
#[test]
fn a_rectangle_kept_after_the_clipboard_goes_in() {
    let _u = Usual;
    crate::clipboard::from_another_program("old");
    let mut wp = six();
    keys(&mut wp, "ab");
    block(&mut wp, 1, 2);
    f(&mut wp, F::Move);
    keys(&mut wp, "r2");
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens() && wp.move_pending.is_none(), "{}", screen(&wp));
    ctrl_v(&mut wp);
    assert!(!text(&wp).contains("old") && text(&wp).matches('b').count() == 2, "{:?}\n{}", text(&wp), screen(&wp));
    crate::clipboard::from_another_program("newer");
    ctrl_v(&mut wp);
    assert!(text(&wp).contains("newer"), "{:?}", text(&wp));
}

/// F7 in the boxes of Font, Format and Print leaves them, and in a box
/// over Format it goes back to Format (as the real 6.2).
#[test]
fn f7_in_other_boxes() {
    let _u = Usual;
    let mut wp = six();
    keys(&mut wp, "hello");
    for k in [F::Font, F::Format, F::Print] {
        f(&mut wp, k);
        assert!(wp.has_screens(), "{k:?}");
        f(&mut wp, F::Exit);
        assert!(!wp.has_screens() && text(&wp) == "hello", "{k:?}\n{}", screen(&wp));
    }
    f(&mut wp, F::Format);
    keys(&mut wp, "1");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Format ═"), "{}", screen(&wp));
}
