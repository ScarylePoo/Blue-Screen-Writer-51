//! Round 2.0.13 (T1): Table Edit (issues 56 and 57).  The cell of the
//! cursor and the block of cells are filled, Format works on the whole
//! block, Join and Split of cells, the mouse in the table: as measured on
//! the real 5.1 (runs T1a to T1u) and 6.2 (T162a to T162d).

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::tables::{self, Slot};
use crate::ui::{MouseKind, Wp};

fn wp(six: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(six);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.cwd = std::env::temp_dir();
    wp
}

/// Leaves the usual interface to the next test of this thread.
struct Usual;
impl Drop for Usual {
    fn drop(&mut self) {
        crate::dlg::set(false);
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn go(wp: &mut Wp, r: usize, c: usize) {
    let e = wp.ed();
    let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
    tables::goto_cell(e, &t, r, c);
}

/// Four columns, four rows: a1, b1 … d4 in the cells.
fn table(six: bool) -> Wp {
    let mut wp = wp(six);
    tables::create_table(&mut wp, 4, 4);
    for r in 0..4 {
        for c in 0..4 {
            go(&mut wp, r, c);
            keys(&mut wp, &format!("{}{}", (b'a' + c as u8) as char, r + 1));
        }
    }
    wp
}

/// … with Table Edit open and the cursor in cell (r, c).
fn edit(six: bool, r: usize, c: usize) -> Wp {
    let mut wp = table(six);
    go(&mut wp, r, c);
    wp.push(Box::new(tables::TableEdit::default()));
    wp.after_edit();
    wp
}

fn cur(wp: &Wp) -> (usize, usize) {
    let e = wp.ed_ref();
    tables::table_at(&e.doc.els, e.cursor).unwrap().locate(e.cursor).unwrap()
}

fn grid(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn lines(wp: &Wp) -> Vec<String> {
    let g = grid(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
}

/// Where a text stands on the screen: (column, row).
fn find(wp: &Wp, s: &str) -> (usize, usize) {
    let l = lines(wp);
    let r = l.iter().position(|x| x.contains(s)).unwrap_or_else(|| panic!("no {s}\n{}", l.join("\n")));
    (l[r][..l[r].find(s).unwrap()].chars().count(), r)
}

/// The names among a1 … d4 that are in the Block colours, and how many
/// screen cells are.
fn marked(wp: &Wp) -> (String, usize) {
    let g = grid(wp);
    let th = wp.theme_for(wp.cur).block;
    let hi = |c: usize, r: usize| g.get(c, r).is_some_and(|x| x.bg == th.bg && x.fg == th.fg);
    let top = wp.doc_top();
    let n = (top..top + 12).map(|r| (0..g.cols).filter(|&c| hi(c, r)).count()).sum();
    let l = lines(wp);
    let mut v = vec![];
    for r in 1..=4 {
        for c in 'a'..='d' {
            let s = format!("{c}{r}");
            if let Some(y) = l.iter().position(|x| x.contains(&s)) {
                let x = l[y][..l[y].find(&s).unwrap()].chars().count();
                if hi(x, y) && hi(x + 1, y) {
                    v.push(s);
                }
            }
        }
    }
    (v.join(" "), n)
}

fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

/// The text of the cell (r, c).
fn cell(wp: &Wp, r: usize, c: usize) -> String {
    let e = wp.ed_ref();
    let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
    let (a, b) = t.cell_range(&e.doc.els, r, c);
    e.doc.els[a..b].iter().filter_map(|x| match x {
        El::Ch(c) => Some(*c),
        El::Code(Code::Fmt(crate::fmt::Fmt::HardTab(_))) => Some('>'),
        El::Code(Code::HRt) => Some('/'),
        _ => None,
    }).collect()
}

fn slots(wp: &Wp) -> Vec<Vec<Slot>> {
    let e = wp.ed_ref();
    tables::table_at(&e.doc.els, e.cursor).unwrap().slots(&e.doc.els)
}

fn cols(wp: &Wp) -> Vec<i32> {
    let e = wp.ed_ref();
    tables::table_at(&e.doc.els, e.cursor).unwrap().cols
}

/// The justification of the text of a cell.
fn just(wp: &Wp, r: usize, c: usize) -> crate::doc::Justify {
    let e = wp.ed_ref();
    let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
    let (_, b) = t.cell_range(&e.doc.els, r, c);
    e.format_state_at(b).just
}

#[test]
fn the_cell_of_the_cursor_is_filled() {
    let _u = Usual;
    for six in [false, true] {
        let mut wp = edit(six, 1, 1);
        let (names, n) = marked(&wp);
        assert_eq!(names, "b2", "{six}");
        // (the whole cell between its lines: 16 columns of the table less one line)
        assert!((14..=16).contains(&n), "{six} {n}");
        f(&mut wp, F::Down);
        assert_eq!(marked(&wp).0, "b3");
        // back in the document nothing is marked
        f(&mut wp, F::Exit);
        assert_eq!(marked(&wp), (String::new(), 0));
    }
}

#[test]
fn block_marks_a_rectangle_of_cells() {
    let _u = Usual;
    for six in [false, true] {
        let mut wp = edit(six, 1, 1);
        let one = marked(&wp).1;
        f(&mut wp, F::Block);
        f(&mut wp, F::Down);
        let (names, n) = marked(&wp);
        assert_eq!(names, "b2 b3", "{six}");
        // (5.1: the line between them too, 6.2 the cells only)
        assert_eq!(n, if six { 2 * one } else { 3 * one });
        f(&mut wp, F::Right);
        assert_eq!(marked(&wp).0, "b2 c2 b3 c3");
        f(&mut wp, F::Up);
        f(&mut wp, F::Up);
        assert_eq!(marked(&wp).0, "b1 c1 b2 c2");
        // Block again: off
        f(&mut wp, F::Block);
        assert_eq!(marked(&wp).0, "c1");
        // the document screen: the text from the block's start on, as ever
        f(&mut wp, F::Exit);
        go(&mut wp, 1, 1);
        f(&mut wp, F::Block);
        f(&mut wp, F::Down);
        assert_eq!(marked(&wp).0, "b2 c2 d2 a3");
    }
}

#[test]
fn a_menu_left_without_a_choice_keeps_the_block() {
    let _u = Usual;
    let mut wp = edit(false, 1, 1);
    f(&mut wp, F::Block);
    f(&mut wp, F::Down);
    for open in ["2", "3", "5", "7", "8", "1", "4"] {
        keys(&mut wp, open);
        assert_eq!(marked(&wp).0, "b2 b3", "the menu of {open}");
        f(&mut wp, F::Cancel);
        assert_eq!(marked(&wp).0, "b2 b3", "after {open}");
        assert_eq!(wp.screens.len(), 1);
    }
    // what was chosen ends it
    keys(&mut wp, "2132");
    assert_eq!(marked(&wp).0, "b3");
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens() && wp.ed_ref().cell_block.is_none() && wp.ed_ref().block_anchor.is_none());
}

#[test]
fn format_works_on_every_blocked_cell() {
    use crate::doc::Justify::*;
    let _u = Usual;
    // 5.1: 2 Format, 1 Cell, 3 Justify, 2 Center / 3 Right
    let mut wp = edit(false, 1, 1);
    let before = codes(&wp);
    f(&mut wp, F::Block);
    f(&mut wp, F::Down);
    f(&mut wp, F::Right);
    keys(&mut wp, "2133");
    for r in 0..4 {
        for c in 0..4 {
            assert_eq!(just(&wp, r, c) == Right, (1..=2).contains(&r) && (1..=2).contains(&c), "{r} {c} {}", codes(&wp));
        }
    }
    // (one Undo for all of them)
    assert!(codes(&wp) != before && wp.ed().undo());
    assert_eq!(codes(&wp), before);
    // 6.2: 1 Cell, Justification in the box
    let mut wp = edit(true, 1, 1);
    f(&mut wp, F::Block);
    f(&mut wp, F::Down);
    tables::justify_cells(&mut wp, 0, Some((1, 1)), Center);
    assert_eq!((just(&wp, 1, 1), just(&wp, 2, 1), just(&wp, 1, 2), just(&wp, 3, 1)), (Center, Center, Full, Full));
    // 5.1: 2 Format, 2 Column, with a block over two columns
    let mut wp = edit(false, 1, 1);
    f(&mut wp, F::Block);
    f(&mut wp, F::Right);
    keys(&mut wp, "2232");
    for r in 0..4 {
        for c in 0..4 {
            assert_eq!(just(&wp, r, c) == Center, (1..=2).contains(&c), "{r} {c}");
        }
    }
}

#[test]
fn join_collects_the_text_as_5_1_does() {
    let _u = Usual;
    let mut wp = edit(false, 1, 1);
    f(&mut wp, F::Block);
    f(&mut wp, F::Down);
    f(&mut wp, F::Right);
    keys(&mut wp, "7y");
    assert_eq!(cell(&wp, 1, 1), "b2>c2/b3>c3");
    assert_eq!(slots(&wp)[1][1], Slot::Anchor { cols: 2, rows: 2 });
    assert_eq!((cell(&wp, 1, 0), cell(&wp, 1, 3), cell(&wp, 2, 0), cell(&wp, 2, 3), cell(&wp, 3, 1)), ("a2".into(), "d2".into(), "a3".into(), "d3".into(), "b4".into()));
    // the joined cell is the cell of the cursor, all of it is filled
    assert_eq!(cur(&wp), (1, 1));
    assert_eq!(marked(&wp).0, "b2 c2 b3 c3");
    // whole rows: the second is gone, as in 5.1
    let mut wp = edit(false, 0, 0);
    f(&mut wp, F::Block);
    f(&mut wp, F::Down);
    for _ in 0..3 {
        f(&mut wp, F::Right);
    }
    keys(&mut wp, "7y");
    assert_eq!(cell(&wp, 0, 0), "a1>b1>c1>d1/a2>b2>c2>d2");
    assert_eq!((slots(&wp).len(), cell(&wp, 1, 0)), (3, "a3".into()));
    f(&mut wp, F::Exit);
    assert!(wp.ed().undo());
    assert_eq!((slots(&wp).len(), cell(&wp, 1, 0)), (4, "a2".into()));
    // whole columns: one column of the width of both
    let mut wp = edit(false, 0, 1);
    let w = cols(&wp);
    f(&mut wp, F::Block);
    for _ in 0..3 {
        f(&mut wp, F::Down);
    }
    f(&mut wp, F::Right);
    keys(&mut wp, "7y");
    assert_eq!(cols(&wp), [w[0], w[1] + w[2], w[3]]);
    assert_eq!(cell(&wp, 0, 1), "b1>c1/b2>c2/b3>c3/b4>c4");
}

#[test]
fn join_leaves_empty_cells_out() {
    let _u = Usual;
    let mut wp = wp(false);
    tables::create_table(&mut wp, 3, 5);
    for (r, c, s) in [(0, 0, "a"), (0, 2, "c"), (2, 2, "f"), (3, 0, "g")] {
        go(&mut wp, r, c);
        keys(&mut wp, s);
    }
    tables::join_cells(&mut wp, (0, 0), (3, 2));
    assert_eq!(cell(&wp, 0, 0), "a>c/>f/g");
}

#[test]
fn split_divides_one_cell_only() {
    let _u = Usual;
    // three rows: the cells beside it reach over the new ones
    let mut wp = edit(false, 1, 1);
    let w = cols(&wp);
    keys(&mut wp, "81");
    assert!(lines(&wp)[24].starts_with("Number of Rows: 1"), "{}", lines(&wp)[24]);
    keys(&mut wp, "3");
    f(&mut wp, F::Enter);
    let s = slots(&wp);
    assert_eq!(s.len(), 6);
    assert!(s[1][1] == Slot::Normal && s[2][1] == Slot::Normal && s[3][1] == Slot::Normal);
    for c in [0, 2, 3] {
        assert_eq!(s[1][c], Slot::Anchor { cols: 1, rows: 3 });
    }
    assert_eq!((cell(&wp, 1, 1), cell(&wp, 4, 1), cur(&wp)), ("b2".into(), "b3".into(), (1, 1)));
    // two columns: the cells above and below too; the table is as wide as before
    keys(&mut wp, "822");
    f(&mut wp, F::Enter);
    let s = slots(&wp);
    assert!(s.iter().all(|r| r.len() == 5));
    assert_eq!(cols(&wp), [w[0], w[1] / 2, w[1] - w[1] / 2, w[2], w[3]]);
    assert!(s[1][1] == Slot::Normal && s[1][2] == Slot::Normal);
    for r in [0, 2, 3, 4, 5] {
        assert_eq!(s[r][1], Slot::Anchor { cols: 2, rows: 1 }, "{r}");
    }
    // the cell above into two as well: the columns are there already
    f(&mut wp, F::Up);
    keys(&mut wp, "822");
    f(&mut wp, F::Enter);
    assert_eq!((cols(&wp).len(), slots(&wp)[0][1], cell(&wp, 0, 3)), (5, Slot::Normal, "c1".into()));
}

#[test]
fn split_takes_a_join_apart_again() {
    let _u = Usual;
    let mut wp = edit(false, 1, 1);
    let before = codes(&wp);
    f(&mut wp, F::Block);
    f(&mut wp, F::Down);
    f(&mut wp, F::Right);
    keys(&mut wp, "7y");
    // (offered: the rows the cell has)
    keys(&mut wp, "81");
    assert!(lines(&wp)[24].starts_with("Number of Rows: 2"), "{}", lines(&wp)[24]);
    f(&mut wp, F::Enter);
    assert_eq!((cell(&wp, 1, 1), cell(&wp, 2, 1)), ("b2>c2".into(), "b3>c3".into()));
    keys(&mut wp, "82");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Down);
    keys(&mut wp, "82");
    f(&mut wp, F::Enter);
    assert_eq!(codes(&wp), before);
    // fewer than it has: 5.1 asks first; every piece takes two columns
    go(&mut wp, 0, 0);
    f(&mut wp, F::Block);
    for _ in 0..3 {
        f(&mut wp, F::Right);
    }
    keys(&mut wp, "7y");
    keys(&mut wp, "822");
    f(&mut wp, F::Enter);
    assert!(lines(&wp)[24].starts_with("Cells will be deleted.  Continue? No (Yes)"), "{}", lines(&wp)[24]);
    keys(&mut wp, "y");
    let s = slots(&wp);
    assert_eq!((s[0][0], s[0][2]), (Slot::Anchor { cols: 2, rows: 1 }, Slot::Anchor { cols: 2, rows: 1 }));
    assert_eq!((cell(&wp, 0, 0), cell(&wp, 0, 2)), ("a1".into(), "b1>c1>d1".into()));
}

#[test]
fn the_pieces_keep_format_and_attributes() {
    use crate::doc::Justify::*;
    let _u = Usual;
    let mut wp = edit(false, 1, 1);
    keys(&mut wp, "2133");
    keys(&mut wp, "316");
    keys(&mut wp, "822");
    f(&mut wp, F::Enter);
    assert_eq!((just(&wp, 1, 1), just(&wp, 1, 2), just(&wp, 1, 3), just(&wp, 0, 1)), (Right, Right, Full, Full));
    let e = wp.ed_ref();
    let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
    for c in [1, 2] {
        assert_eq!(t.fmt_of(&e.doc.els, 1, c).unwrap().1.lines[0], Some(crate::doc::LineStyle::Thick));
    }
    // bold text over two lines: bold in both cells
    let mut wp = edit(false, 1, 1);
    let e = wp.ed();
    let at = e.cursor;
    e.doc.els.splice(at..at + 2, [El::Code(Code::AttrOn(crate::doc::Attr::Bold)), El::Ch('x'), El::Code(Code::HRt), El::Ch('y'), El::Code(Code::AttrOff(crate::doc::Attr::Bold))]);
    e.relayout();
    keys(&mut wp, "812");
    f(&mut wp, F::Enter);
    assert_eq!((cell(&wp, 1, 1), cell(&wp, 2, 1)), ("x".into(), "y".into()));
    assert!(codes(&wp).contains("[BOLD]x[bold][Cell]") && codes(&wp).contains("[BOLD]y[bold][Cell]"), "{}", codes(&wp));
}

#[test]
fn the_split_box_of_6_2() {
    let _u = Usual;
    let mut wp = edit(true, 1, 1);
    f(&mut wp, F::Block);
    f(&mut wp, F::Down);
    f(&mut wp, F::Right);
    keys(&mut wp, "7y");
    assert_eq!(cell(&wp, 1, 1), "b2>c2/b3>c3");
    keys(&mut wp, "8");
    let s = lines(&wp).join("\n");
    assert!(s.contains("═ Split Cell ═") && s.contains("1. (•) Columns") && s.contains("2. ( ) Rows") && s.contains("3. How Many?    2    ▲▼"), "{s}");
    // How Many, 3: three columns of one width, the text at its tabs
    keys(&mut wp, "33");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    assert_eq!(cols(&wp).len(), 5);
    assert_eq!((cell(&wp, 1, 1), cell(&wp, 1, 2), cell(&wp, 1, 3), cell(&wp, 0, 2)), ("b2".into(), "c2/b3".into(), "c3".into(), "c1".into()));
    // Cancel leaves everything
    let was = codes(&wp);
    keys(&mut wp, "8");
    f(&mut wp, F::Cancel);
    assert_eq!((codes(&wp), wp.screens.len()), (was, 1));
}

/// Issue 57: a click goes to the cell, dragging blocks cells.
#[test]
fn the_mouse_in_table_edit() {
    let _u = Usual;
    for six in [false, true] {
        let mut wp = edit(six, 0, 0);
        let (x, y) = find(&wp, "c3");
        // (anywhere in the cell, not only on its text)
        wp.mouse(MouseKind::Down, x + 9, y);
        wp.mouse(MouseKind::Up, x + 9, y);
        assert_eq!((cur(&wp), marked(&wp).0), ((2, 2), "c3".into()), "{six}");
        assert_eq!(wp.screens.len(), 1);
        let (x, y) = find(&wp, "b2");
        wp.mouse(MouseKind::Down, x, y);
        let (x, y) = find(&wp, "d3");
        wp.mouse(MouseKind::Drag, x, y);
        wp.mouse(MouseKind::Up, x, y);
        assert_eq!((cur(&wp), marked(&wp).0), ((2, 3), "b2 c2 d2 b3 c3 d3".into()));
        // the block is one like that of Alt-F4: Join takes it
        keys(&mut wp, "7y");
        assert_eq!(cell(&wp, 1, 1), "b2>c2>d2/b3>c3>d3");
        // a click inside the joined cell, one outside of the table
        go(&mut wp, 0, 0);
        let (x, y) = find(&wp, "b3");
        wp.mouse(MouseKind::Down, x + 20, y);
        assert_eq!(cur(&wp), (1, 1));
        let y = wp.doc_top() + 14;
        wp.mouse(MouseKind::Down, 40, y);
        assert_eq!((cur(&wp), wp.screens.len()), ((1, 1), 1));
    }
    // 5.1: the choices of the menu line
    let mut wp = edit(false, 1, 1);
    let (x, y) = find(&wp, "8 Split");
    wp.mouse(MouseKind::Down, x + 3, y);
    assert!(lines(&wp)[24].starts_with("Split: 1 Rows; 2 Columns: 0"), "{}", lines(&wp)[24]);
    let (x, y) = find(&wp, "1 Rows");
    wp.mouse(MouseKind::Down, x + 3, y);
    assert!(lines(&wp)[24].starts_with("Number of Rows: 1"));
    // 6.2: the choices of the frame
    let mut wp = edit(true, 1, 1);
    let (x, y) = find(&wp, "8 Split");
    wp.mouse(MouseKind::Down, x + 3, y);
    assert!(lines(&wp).join("\n").contains("═ Split Cell ═"));
    let (x, y) = find(&wp, "Rows");
    wp.mouse(MouseKind::Down, x, y);
    let (x, y) = find(&wp, "OK ");
    wp.mouse(MouseKind::Down, x, y);
    assert_eq!((slots(&wp).len(), wp.screens.len()), (5, 1), "{}", lines(&wp).join("\n"));
}

/// Joins and splits one after the other: the table stays whole, no text
/// is lost, Undo gives everything back.
#[test]
fn many_joins_and_splits_lose_nothing() {
    let _u = Usual;
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut rnd = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    for round in 0..60 {
        let mut wp = table(round % 2 == 1);
        let letters = |wp: &Wp| {
            let mut v: Vec<char> = wp.ed_ref().doc.els.iter().filter_map(|x| if let El::Ch(c) = x { Some(*c) } else { None }).collect();
            v.sort_unstable();
            v
        };
        let all = letters(&wp);
        for step in 0..12 {
            let before = codes(&wp);
            let s = slots(&wp);
            let (nr, nc) = (s.len(), s[0].len());
            let (r, c) = (rnd(nr), rnd(nc));
            go(&mut wp, r, c);
            match rnd(5) {
                0 => tables::join_cells(&mut wp, (r, c), (rnd(nr), rnd(nc))),
                1 | 2 => tables::join_cells(&mut wp, (r, c), ((r + rnd(2)).min(nr - 1), (c + rnd(2)).min(nc - 1))),
                3 => { tables::split_cell(&mut wp, true, 1 + rnd(4)); },
                _ => { tables::split_cell(&mut wp, false, 1 + rnd(4)); },
            }
            let what = || format!("round {round} step {step}\n{before}\n{}", codes(&wp));
            assert_eq!(letters(&wp), all, "{}", what());
            let s = slots(&wp);
            assert!(s.iter().all(|row| row.len() == cols(&wp).len()), "{}", what());
            // every hidden cell is under a joined cell and empty
            for (r, row) in s.iter().enumerate() {
                for (c, x) in row.iter().enumerate() {
                    if matches!(x, Slot::Covered { .. }) {
                        assert_eq!(cell(&wp, r, c), "", "{r} {c} {}", what());
                    }
                }
            }
            if codes(&wp) != before {
                let at = wp.ed_ref().cursor;
                let after = codes(&wp);
                assert!(wp.ed().undo());
                assert_eq!(codes(&wp), before, "undo of round {round} step {step}");
                assert!(wp.ed().redo());
                assert_eq!(codes(&wp), after);
                wp.ed().cursor = at;
            }
        }
    }
}

/// Small screens, Reveal Codes, two halves, Page Mode: drawn, clicked and
/// dragged over without harm.
#[test]
fn small_screens_and_other_views() {
    let _u = Usual;
    for six in [false, true] {
        for view in 0..4 {
            for (w, h) in [(20, 6), (31, 10), (80, 25), (120, 40)] {
                let mut wp = edit(six, 1, 1);
                (wp.cols, wp.rows) = (w, h);
                match view {
                    1 => wp.ed().reveal = true,
                    2 => wp.split = Some(h / 2),
                    3 => wp.settings.screen_view = "page".into(),
                    _ => {}
                }
                wp.after_edit();
                f(&mut wp, F::Block);
                f(&mut wp, F::Down);
                let _ = grid(&wp);
                for y in 0..h {
                    wp.mouse(MouseKind::Down, 5, y);
                    wp.mouse(MouseKind::Drag, w - 1, h - 1 - y);
                    wp.mouse(MouseKind::Up, w - 1, h - 1 - y);
                    let _ = grid(&wp);
                    while wp.screens.len() > 1 {
                        f(&mut wp, F::Cancel);
                    }
                }
                if wp.screens.is_empty() {
                    continue;
                }
                keys(&mut wp, "8");
                let _ = grid(&wp);
            }
        }
    }
}
