//! Tests of round 2.0.14, helper TB: tables on the text screen, as
//! measured on the real 5.1 (runs TBj1 …).

#[path = "r214tb_probe.rs"]
mod probe;

use crate::doc::{Attr, CellFmt, CellOpt, Code, Document, El, Justify, VAlign};

/// `cols;rows;r,c,w,h=text;…`: a table 6.5" wide, the text of its cells
/// (`|` a hard return, `{F} {f}` … attributes, `{C}` centred and so on).
fn table_of(spec: &str) -> Vec<El> {
    let mut parts = spec.split(';');
    let nc: usize = parts.next().unwrap().trim().parse().unwrap();
    let nr: usize = parts.next().unwrap().trim().parse().unwrap();
    let mut cells: Vec<Vec<El>> = vec![vec![]; nc * nr];
    for p in parts.filter(|p| !p.trim().is_empty()) {
        let (at, text) = p.split_once('=').unwrap();
        let n: Vec<usize> = at.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let cell = &mut cells[n[0] * nc + n[1]];
        if n.len() > 2 {
            cell.push(El::Code(Code::Join { cols: n[2] as u8, rows: n[3] as u8 }));
        }
        let mut it = text.chars();
        while let Some(ch) = it.next() {
            cell.push(match ch {
                '|' => El::Code(Code::HRt),
                '{' => El::Code(match it.by_ref().take_while(|c| *c != '}').collect::<String>().as_str() {
                    "F" => Code::AttrOn(Attr::Fine),
                    "f" => Code::AttrOff(Attr::Fine),
                    "S" => Code::AttrOn(Attr::Small),
                    "s" => Code::AttrOff(Attr::Small),
                    "L" => Code::AttrOn(Attr::Large),
                    "l" => Code::AttrOff(Attr::Large),
                    "E" => Code::AttrOn(Attr::ExtraLarge),
                    "e" => Code::AttrOff(Attr::ExtraLarge),
                    "C" => Code::Just(Justify::Center),
                    "R" => Code::Just(Justify::Right),
                    "J" => Code::Just(Justify::Left),
                    "vc" => Code::CellOpt(CellOpt { valign: VAlign::Center, ..Default::default() }),
                    "vb" => Code::CellOpt(CellOpt { valign: VAlign::Bottom, ..Default::default() }),
                    "sh" => Code::CellFmt(CellFmt { shade: true, ..Default::default() }),
                    "0" => Code::CellFmt(CellFmt { lines: [Some(crate::doc::LineStyle::None); 4], shade: false }),
                    x => panic!("{x}"),
                }),
                c => El::Ch(c),
            });
        }
    }
    let mut v = vec![];
    let mut k = 0;
    for el in crate::tables::new_table(nc, nr, 7800) {
        let cell = el == El::Code(Code::Cell);
        v.push(el);
        if cell {
            v.append(&mut cells[k]);
            k += 1;
        }
    }
    v
}

/// (Scratch) the documents of `test-out/r214/tb/gen.txt` (`name:spec`) as
// ------------------------------------------------------------ helpers

use crate::keys::{Func, Input};
use crate::ui::Wp;

fn wp_with(spec: &str, boxes: bool, rows: usize) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, rows);
    if boxes {
        wp.settings.interface = "62".into();
    }
    let mut d = Document::new();
    d.els = table_of(spec);
    d.els.extend("after".chars().map(El::Ch));
    wp.ed().doc = d;
    wp.ed().relayout();
    wp.ed().cursor = 0;
    wp.after_edit();
    wp
}
fn f(wp: &mut Wp, k: Func) {
    wp.input(Input::Func(k));
}
fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}
fn rows_of(wp: &mut Wp) -> Vec<String> {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    (0..wp.rows).map(|r| (0..wp.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string()).collect()
}
/// The first two columns of the table as shown, `-` for a line row: the
/// text of A and whether the row has the line to the right of it.
fn left_of(wp: &mut Wp) -> Vec<String> {
    let all = rows_of(wp);
    let from = all.iter().position(|l| l.contains('╔')).unwrap();
    let to = all.iter().position(|l| l.contains('╚')).unwrap();
    all[from + 1..to]
        .iter()
        .map(|l| {
            let t: Vec<char> = l.trim_start().chars().collect();
            let a: String = t[1..].iter().take_while(|c| !"│├┼┤".contains(**c)).filter(|c| **c != '─').collect();
            let b: String = t[1..].iter().skip_while(|c| !"│├┼┤".contains(**c)).skip(1).take_while(|c| !"│┼┤║╢".contains(**c)).collect();
            let line = b.contains('─');
            format!("{}{}", a.trim(), if line { "/-".to_string() } else { format!("/{}", b.trim()) })
        })
        .collect()
}
fn cell(wp: &Wp) -> String {
    let e = wp.ed_ref();
    let t = crate::tables::table_at(&e.doc.els, e.cursor).expect("in the table");
    let (r, c) = t.locate(e.cursor).unwrap();
    format!("{}{}", (b'A' + c as u8) as char, r + 1)
}
fn go(wp: &mut Wp, r: usize, c: usize) {
    let e = wp.ed();
    let t = crate::tables::table_at(&e.doc.els, e.cursor).or_else(|| crate::tables::parse(&e.doc.els, 0)).unwrap();
    crate::tables::goto_cell(e, &t, r, c);
}
fn lines(n: usize) -> String {
    (1..=n).map(|k| format!("l{k}")).collect::<Vec<_>>().join("|")
}

// ------------------------------------------------- issue 73: joined cells

/// A1:A3 joined with 1 to 10 lines: the lines run on beside the lines
/// between the rows; the row the cell starts in takes what one line for
/// each further row and the lines between them have no room for (5.1).
#[test]
fn a_cell_joined_downwards_on_the_screen_of_5_1() {
    for (n, first) in [(1, 1), (5, 1), (6, 2), (8, 4), (10, 6)] {
        let mut wp = wp_with(&format!("3;4;0,0,1,3={};0,1=b1;1,1=b2;2,1=b3;3,0=a4", lines(n)), false, 40);
        let got = left_of(&mut wp);
        let mut want = vec![];
        let l = |k: usize| if k <= n { format!("l{k}") } else { String::new() };
        for k in 1..=first {
            want.push(format!("{}/{}", l(k), if k == 1 { "b1" } else { "" }));
        }
        want.extend([format!("{}/-", l(first + 1)), format!("{}/b2", l(first + 2)), format!("{}/-", l(first + 3)), format!("{}/b3", l(first + 4)), "/-".into(), "a4/".into()]);
        assert_eq!(got, want, "{n} lines");
    }
}

/// 6.2 shares the lines out: every row as high as its part (measured with
/// 5 to 10 lines); a row with more text of its own is higher.
#[test]
fn a_cell_joined_downwards_on_the_screen_of_6_2() {
    for (n, each) in [(5, 1), (6, 2), (8, 2), (10, 3)] {
        let mut wp = wp_with(&format!("3;4;0,0,1,3={};0,1=b1;1,1=b2;2,1=b3;3,0=a4", lines(n)), true, 40);
        let got = left_of(&mut wp);
        assert_eq!(got.len(), 3 * each + 4, "{n}: {got:?}");
        assert_eq!(got[each + 1].split_once('/').unwrap().1, "b2", "{n}: {got:?}");
        assert!((1..=n).all(|k| got[k - 1].starts_with(&format!("l{k}/"))), "{n}: {got:?}");
    }
    crate::dlg::set(false);
}

/// Every place of a joined cell can be reached and is drawn, the cursor
/// on the screen row of its line, also beside a line between two rows.
#[test]
fn the_cursor_in_a_joined_cell_stands_beside_the_line() {
    let mut wp = wp_with(&format!("3;4;0,0,1,3={};0,1=b1;1,1=b2;2,1=b3;3,0=a4", lines(5)), false, 25);
    go(&mut wp, 0, 0);
    wp.after_edit();
    let mut at = vec![];
    for _ in 0..6 {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        at.push(g.cursor.unwrap().1);
        f(&mut wp, Func::Down);
    }
    assert_eq!(at.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>(), [1, 1, 1, 1, 2]);
    // up again: into the last line of the joined cell
    go(&mut wp, 3, 0);
    f(&mut wp, Func::Up);
    let li = wp.ed().cur_line();
    assert!(cell(&wp) == "A1" && wp.ed_ref().layout.lines[li].cells.iter().map(|c| c.ch).collect::<String>() == "l5");
}

/// The rows a joined cell covers share its height on paper (Ln of the
/// real 5.1, to a hundredth of an inch).
#[test]
fn the_rows_of_a_joined_cell_share_its_height_on_paper() {
    let lns = |n: usize| {
        let mut wp = wp_with(&format!("3;4;0,0,1,3={};0,1=b1;1,1=b2;2,1=b3;3,0=a4", lines(n)), false, 25);
        let e = wp.ed();
        e.ensure_layout();
        let l = &e.layout;
        ["b1", "b2", "b3", "a4", "after"].map(|w| l.lines.iter().find(|x| x.cells.iter().map(|c| c.ch).collect::<String>() == w).unwrap().y as f64 / 1200.0)
    };
    for (n, want) in [(1, [1.14, 1.42, 1.7, 1.98, 2.19]), (5, [1.14, 1.44, 1.76, 2.09, 2.29]), (7, [1.14, 1.55, 1.99, 2.42, 2.63]), (10, [1.14, 1.72, 2.32, 2.92, 3.13])] {
        let got = lns(n);
        assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.021), "{n}: {got:?} {want:?}");
    }
}

/// No line of a joined cell is lost or stands twice, whatever the table
/// is like: at the foot of a page, longer than a page.
#[test]
fn no_text_of_a_joined_cell_is_lost() {
    for (before, n) in [(0, 60), (20, 9), (28, 12), (30, 3), (0, 120)] {
        let mut spec = format!("2;{};{before},0,1,3={}", before + 5, lines(n));
        for r in 0..before + 5 {
            spec += &format!(";{r},1=b{r}");
        }
        let mut wp = wp_with(&spec, false, 25);
        let e = wp.ed();
        e.ensure_layout();
        let l = &e.layout;
        let mut seen = vec![0; l.lines.len()];
        for d in 0..l.drows.len() {
            l.lines_at(d).iter().for_each(|&li| seen[li] += 1);
        }
        assert!(seen.iter().all(|n| *n == 1), "{before} {n}: {seen:?}");
        let text = |li: usize| l.lines[li].cells.iter().map(|c| c.ch).collect::<String>();
        let own: Vec<(u32, i32)> = (0..l.lines.len()).filter(|&li| text(li).starts_with('l')).map(|li| (l.lines[li].page, l.lines[li].y)).collect();
        assert!(own.len() == n && own.windows(2).all(|w| w[0] < w[1]), "{before} {n}: {own:?}");
        let foot = e.doc.init.page_height - e.doc.init.bottom;
        assert!(own.iter().all(|p| p.1 < foot), "{before} {n}: {own:?}");
    }
}

/// The lines between columns: 5.1 puts them 1/300" left of their place.
#[test]
fn the_column_lines_stand_where_5_1_has_them() {
    let mut wp = wp_with("4;2;0,0=a", false, 25);
    wp.ed().ensure_layout();
    let mut g = wp.ed_ref().layout.tables[0].clone();
    g.x = vec![0, 2044, 3962, 5880, 7800];
    assert_eq!((0..5).map(|k| g.rule_col(k)).collect::<Vec<_>>(), [0, 17, 32, 48, 64]);
    crate::dlg::set(true);
    assert_eq!((0..5).map(|k| g.rule_col(k)).collect::<Vec<_>>(), [0, 17, 33, 49, 65]);
    crate::dlg::set(false);
}

/// Fine print longer than its cell on the screen is cut at the line of
/// the cell (5.1), never drawn over it.
#[test]
fn small_print_does_not_run_over_the_line_of_its_cell() {
    let mut wp = wp_with("3;2;0,0={F}this is fine text that goes on for more than one line of the cell and wraps{f};0,1=b1", false, 25);
    let s = rows_of(&mut wp);
    let l = s.iter().find(|l| l.contains("this is fine")).unwrap();
    assert!(l.trim_start().chars().nth(21) == Some('│') && l.contains("│b1"), "{l}");
}

/// Shaded cells look like the others on the text screen (5.1 and 6.2),
/// and a double line that goes on single has the block between them.
#[test]
fn shading_is_not_shown_and_a_double_line_meets_a_single_one() {
    let wp = wp_with("3;2;0,0={sh}a1;0,1=b1", false, 25);
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let r = (0..25).find(|&r| (0..80).any(|c| g.get(c, r).unwrap().ch == '║')).unwrap();
    assert_eq!(g.get(12, r).unwrap().bg, g.get(75, r).unwrap().bg);
    use crate::doc::LineStyle::{Double, None, Single};
    assert_eq!(crate::ui::junction_char(Double, Single, Single, Single), '■');
    assert_eq!(crate::ui::junction_char(Double, Double, None, Single), '╤');
}

// ------------------------------------------------------ issue 67: Enter

#[test]
fn enter_at_the_end_of_a_cell_makes_it_higher_at_once() {
    for boxes in [false, true] {
        for (r, c) in [(0, 0), (0, 1), (0, 2), (1, 1), (2, 0), (2, 2)] {
            for text in ["", "abc", "abc|"] {
                let mut wp = wp_with(&format!("3;3;{r},{c}={text}"), boxes, 25);
                go(&mut wp, r, c);
                f(&mut wp, Func::End);
                f(&mut wp, Func::End);
                let name = cell(&wp);
                let e = wp.ed();
                let t = crate::tables::parse(&e.doc.els, 0).unwrap();
                e.cursor = t.cell_range(&e.doc.els, r, c).1;
                wp.after_edit();
                let at = |wp: &mut Wp| {
                    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
                    wp.draw(&mut g);
                    (g.cursor.unwrap(), left_of(wp).len())
                };
                let before = at(&mut wp);
                let ln = wp.ed().status_pos().1;
                f(&mut wp, Func::Enter);
                let after = at(&mut wp);
                assert_eq!((cell(&wp), after.0.1, after.1), (name.clone(), before.0.1 + 1, before.1 + 1), "{boxes} {name} {text:?}");
                assert!(wp.ed().status_pos().1 > ln, "{boxes} {name} {text:?}");
                // typing goes on there, Backspace takes the line back
                keys(&mut wp, "z");
                assert_eq!(cell(&wp), name);
                f(&mut wp, Func::Backspace);
                f(&mut wp, Func::Backspace);
                assert_eq!(at(&mut wp).1, before.1, "{boxes} {name} {text:?}");
            }
        }
    }
    crate::dlg::set(false);
}

// ---------------------------------------------------- keys and the menus

#[test]
fn down_and_up_stay_in_the_column() {
    let mut wp = wp_with("3;3;0,0=a|a|a;0,1=b;1,1=c|c;2,1=d", false, 25);
    go(&mut wp, 0, 1);
    let mut way = vec![];
    for _ in 0..4 {
        way.push(cell(&wp));
        f(&mut wp, Func::Down);
    }
    assert_eq!(way, ["B1", "B2", "B2", "B3"]);
    // out of the table, and back into the last row
    assert!(crate::tables::table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_none());
    f(&mut wp, Func::Up);
    assert!(cell(&wp).ends_with('3'));
}

#[test]
fn table_edit_moves_by_the_keys_of_5_1() {
    for boxes in [false, true] {
        let mut spec = String::from("3;70");
        for r in 0..70 {
            spec += &format!(";{r},0=x");
        }
        let mut wp = wp_with(&spec, boxes, 25);
        go(&mut wp, 3, 1);
        f(&mut wp, if boxes { Func::Other(crate::keys::K62_TABLE_EDIT) } else { Func::ColumnsTable });
        let press = |wp: &mut Wp, ks: &[Func]| {
            ks.iter().for_each(|k| f(wp, *k));
            cell(wp)
        };
        use Func::*;
        assert_eq!(press(&mut wp, &[Home, Up]), "B1", "{boxes}");
        assert_eq!(press(&mut wp, &[Home, Down]), "B70");
        assert_eq!(press(&mut wp, &[Home, Left]), "A70");
        assert_eq!(press(&mut wp, &[End]), "C70");
        assert_eq!(press(&mut wp, &[Home, Home, Up]), "A1");
        assert_eq!(press(&mut wp, &[Home, Home, Down]), "C70");
        assert_eq!(press(&mut wp, &[Home, Home, Home, Up]), "A1");
        // a screen at a time, and back to where it began
        let mut far = 1;
        for _ in 0..3 {
            let c = press(&mut wp, &[PgDn]);
            let r: usize = c[1..].parse().unwrap();
            assert!(c.starts_with('A') && r > far + 5 && r <= far + 12, "{boxes} {c} {far}");
            far = r;
        }
        for _ in 0..12 {
            press(&mut wp, &[PgDn]);
        }
        assert_eq!(cell(&wp), "A70");
        for _ in 0..12 {
            press(&mut wp, &[PgUp]);
        }
        assert_eq!(cell(&wp), "A1");
        // Go To
        let to = |wp: &mut Wp, s: &str| {
            f(wp, GoTo);
            keys(wp, s);
            f(wp, Enter);
            cell(wp)
        };
        assert_eq!(to(&mut wp, "b3"), "B3");
        assert_eq!(to(&mut wp, "12"), "B3");
        assert_eq!(to(&mut wp, "b"), "B3");
        assert_eq!(to(&mut wp, "z99"), "C70");
        assert_eq!(press(&mut wp, &[GoTo, Home, Up]), "C1");
        assert_eq!(press(&mut wp, &[GoTo, Down]), "C2");
        assert_eq!(press(&mut wp, &[GoTo, Cancel]), "C2");
    }
    crate::dlg::set(false);
}

#[test]
fn the_format_menus_are_those_of_5_1() {
    let mut wp = wp_with("3;3;0,0=1;0,1=2", false, 25);
    go(&mut wp, 0, 0);
    f(&mut wp, Func::ColumnsTable);
    let shown = |wp: &mut Wp| rows_of(wp)[22..].join("\n");
    keys(&mut wp, "2");
    let s = shown(&mut wp);
    assert!(s.contains("Format: 1 Cell; 2 Column; 3 Row Height: 0") && s.contains("Cell: Top;Full;Normal") && s.contains("Col: 2.17\";Full;Normal"), "{s}");
    keys(&mut wp, "l");
    assert!(shown(&mut wp).contains("Column: 1 Width; 2 Attributes; 3 Justify; 4 # Digits; 5 Number Type;"), "{}", shown(&mut wp));
    // the width of the column, typed
    keys(&mut wp, "w");
    f(&mut wp, Func::End);
    (0..8).for_each(|_| f(&mut wp, Func::Backspace));
    keys(&mut wp, "1.5\"");
    f(&mut wp, Func::Enter);
    let col = |wp: &Wp| match &wp.ed_ref().doc.els[0] {
        El::Code(Code::TblDef { cols }) => cols[0],
        _ => 0,
    };
    assert_eq!(col(&wp), 1800);
    // Cell, Justify, Right; Reset: as its column (centred) again
    keys(&mut wp, "2cjr");
    keys(&mut wp, "2ljc");
    keys(&mut wp, "2");
    assert!(shown(&mut wp).contains("Cell: Top;Right;Normal") && shown(&mut wp).contains("Col: 1.5\";Center;Normal"), "{}", shown(&mut wp));
    keys(&mut wp, "cj");
    assert!(shown(&mut wp).contains("Justification: 1 Left; 2 Center; 3 Right; 4 Full; 5 Decimal Align; 6 Reset: 1"), "{}", shown(&mut wp));
    keys(&mut wp, "6");
    keys(&mut wp, "2");
    assert!(shown(&mut wp).contains("Cell: Top;Center;Normal"), "{}", shown(&mut wp));
    f(&mut wp, Func::Cancel);
    // a locked cell in brackets
    keys(&mut wp, "2cl1");
    f(&mut wp, Func::Cancel);
    if wp.has_screens() {
        assert!(rows_of(&mut wp).join("\n").contains("Cell [A1]"));
    }
    // no menu fails on a small screen
    for (cols, rows) in [(80, 6), (20, 25), (20, 6)] {
        for k in ["2c1", "2c2", "2c3", "2c4", "2c5", "2l1", "2l2", "2l3", "2l4", "23"] {
            let mut wp = wp_with("3;3;0,0=1;0,1=2", false, rows);
            wp.resize(cols, rows);
            go(&mut wp, 0, 0);
            f(&mut wp, Func::ColumnsTable);
            keys(&mut wp, k);
            rows_of(&mut wp);
            f(&mut wp, Func::GoTo);
            rows_of(&mut wp);
        }
    }
}

/// Centred and right-aligned text of 1 to 9 letters in columns of twelve
/// widths: the screen columns of the real 5.1 (three tables of four
/// columns; per table the lines, where one letter and four letters start).
#[test]
fn centred_and_flushed_cells_stand_on_the_columns_of_5_1() {
    let real: [([i32; 4], [i32; 5], [i32; 4], [i32; 4], [i32; 4]); 3] = [
        ([1560, 1603, 1644, 1680], [0, 12, 26, 40, 53], [6, 19, 33, 46], [4, 17, 31, 44], [12, 25, 39, 52]),
        ([1918, 1500, 1444, 2044], [0, 15, 28, 40, 56], [8, 22, 34, 48], [6, 20, 32, 46], [15, 27, 39, 56]),
        ([1207, 1333, 1111, 1777], [0, 10, 21, 30, 44], [5, 15, 25, 37], [3, 13, 23, 35], [9, 20, 29, 44]),
    ];
    for (w, lines, one, four, end) in real {
        for (mark, right) in [("{C}", false), ("{R}", true)] {
            let spec = (0..8).map(|k| format!(";{},{}={mark}{}", k / 4, k % 4, if k < 4 { "a" } else { "abcd" })).collect::<String>();
            let mut wp = wp_with(&format!("4;2{spec}"), false, 25);
            wp.ed().doc.els[0] = El::Code(Code::TblDef { cols: w.to_vec() });
            wp.ed().relayout();
            wp.ed().ensure_layout();
            let l = &wp.ed_ref().layout;
            let at0 = l.tables[0].rule_col(0);
            assert_eq!((0..5).map(|k| l.tables[0].rule_col(k) - at0).collect::<Vec<_>>(), lines);
            let texts: Vec<(i32, i32)> = l.lines.iter().filter(|x| x.cells.first().is_some_and(|c| c.ch == 'a') && x.cells.len() <= 5).map(|x| (x.cells[0].col - at0, x.cells.last().unwrap().col + 1 - at0)).collect();
            assert_eq!(texts.len(), 9, "(the word behind the table begins with a too)");
            for k in 0..4 {
                if right {
                    assert_eq!((texts[k].1, texts[k + 4].1), (end[k], end[k]), "{w:?} {k}");
                } else {
                    assert_eq!((texts[k].0, texts[k + 4].0), (one[k], four[k]), "{w:?} {k}");
                }
            }
        }
    }
}

/// Up and Down through random tables with joined cells always end, and
/// Down from the top reaches the text behind the table.
#[test]
fn down_always_gets_out_of_the_table() {
    let mut x = 7u64;
    let mut r = |n: u64| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) % n
    };
    for boxes in [false, true] {
        for _ in 0..60 {
            let (nc, nr) = (1 + r(4), 1 + r(6));
            let mut spec = format!("{nc};{nr}");
            for row in 0..nr {
                for col in 0..nc {
                    let (n, tall) = (1 + r(6) as usize, r(4) == 0 && row + 1 < nr);
                    spec += &format!(";{row},{col},1,{}={}{}", if tall { 2 } else { 1 }, ["", "{vc}", "{vb}"][r(3) as usize], lines(n));
                }
            }
            for reveal in [false, true] {
                let mut wp = wp_with(&spec, boxes, 25);
                wp.ed().reveal = reveal;
                let all = wp.ed_ref().layout.lines.len();
                let mut n = 0;
                while crate::tables::table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_some() || n == 0 {
                    f(&mut wp, Func::Down);
                    rows_of(&mut wp);
                    n += 1;
                    assert!(n <= all + 2, "{spec}");
                }
                let mut way = vec![];
                for _ in 0..all + 2 {
                    way.push((wp.ed().cur_line(), wp.ed().caret_col()));
                    f(&mut wp, Func::Up);
                }
                assert_eq!(wp.ed().cur_line(), 0, "{boxes} {reveal} {way:?}\n{spec}");
            }
        }
    }
    crate::dlg::set(false);
}

/// Vertical alignment on the text screen: 6.2 shows it, 5.1 does not
/// (both measured).
#[test]
fn vertical_alignment_shows_in_6_2_only() {
    for (mark, want) in [("{vc}", 1), ("{vb}", 2)] {
        for boxes in [false, true] {
            let mut wp = wp_with(&format!("2;2;0,0=l1|l2|l3;0,1={mark}x"), boxes, 25);
            let got = left_of(&mut wp).iter().position(|l| l.ends_with("/x"));
            assert_eq!(got, Some(if boxes { want } else { 0 }), "{mark} {boxes}");
        }
    }
    crate::dlg::set(false);
}

/// Codes alone in front of a table take no line (5.1, runs TBt1 and TBu1:
/// `Ln 1.14"` in A1 behind margins, justification, a header, Center Page
/// and a comment as with nothing, `1.31"` one line further down; 6.2 with
/// Bold the same), and the cursor among them stands in the row of the
/// table's top line, at `Ln 1"`.
#[test]
fn codes_in_front_of_a_table_take_no_line() {
    let codes = [
        Code::LRMargin { left: 1800, right: 1200 },
        Code::Just(Justify::Left),
        Code::CenterPage,
        Code::AttrOn(Attr::Small),
        Code::Font(Document::new().init.font),
        Code::Fmt(crate::fmt::Fmt::Paper(crate::fmt::Paper { w: 10200, h: 13200, ty: "Standard".into(), labels: None })),
    ];
    let mut sets: Vec<Vec<Code>> = codes.iter().map(|c| vec![c.clone()]).collect();
    sets.push(codes.to_vec());
    for (front, line, page) in [("", 0, 1), ("|", 1, 1), ("abc|", 1, 1), ("abc^", 0, 2)] {
        for set in &sets {
            for boxes in [false, true] {
                let mut wp = wp_with("2;2;0,0=x", boxes, 25);
                let mut els: Vec<El> = front.chars().map(|c| match c {
                    '|' => El::Code(Code::HRt),
                    '^' => El::Code(Code::HPg),
                    c => El::Ch(c),
                }).collect();
                let at = els.len();
                let with = |codes: &[Code]| {
                    let mut d = Document::new();
                    d.els = els.iter().cloned().chain(codes.iter().cloned().map(El::Code)).chain(table_of("2;2;0,0=x")).collect();
                    d
                };
                let place = |wp: &mut Wp, d: Document| {
                    let x = d.els.iter().position(|e| *e == El::Ch('x')).unwrap();
                    wp.ed().doc = d;
                    wp.ed().relayout();
                    let l = &wp.ed_ref().layout;
                    let li = l.line_of(x);
                    ((l.lines[li].page, l.lines[li].y), l.drow_of(x))
                };
                let plain = with(&[]);
                let coded = with(set);
                let want = place(&mut wp, plain);
                let got = place(&mut wp, coded.clone());
                assert_eq!(got, want, "{front:?} {set:?}");
                assert_eq!(got.0 .0, page);
                let l = &wp.ed_ref().layout;
                assert_eq!(l.drow_of(at), got.1 - 1, "{front:?} {set:?}");
                assert_eq!(l.lines[l.line_of(at)].y, 1200 + line * l.lines[0].height, "{front:?} {set:?}");
                // (the cursor there is drawn in that row)
                let mut row = |cursor: usize| {
                    wp.ed().cursor = cursor;
                    wp.ed().top_row = 0;
                    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
                    wp.draw(&mut g);
                    g.cursor.map(|c| c.1)
                };
                let x = coded.els.iter().position(|e| *e == El::Ch('x')).unwrap();
                assert_eq!(row(at).map(|r| r + 1), row(x), "{front:?} {set:?}");
                // … and after a way through a 5.1 file
                let back = crate::wp5::read(&crate::wp5w::write(&coded)).unwrap();
                assert_eq!(place(&mut wp, back), want, "file: {front:?} {set:?}");
                // (typed there: a line of its own above the table)
                wp.ed().doc = coded;
                wp.ed().relayout();
                wp.ed().cursor = at;
                wp.input(Input::Char('q'));
                let l = &wp.ed_ref().layout;
                let x = wp.ed_ref().doc.els.iter().position(|e| *e == El::Ch('x')).unwrap();
                assert_eq!(l.drow_of(x), got.1 + 1, "{front:?} {set:?}");
                els.truncate(at);
            }
        }
    }
    crate::dlg::set(false);
}

/// Text in front of the codes keeps its line, and codes in front of a
/// table that goes to the next page go with it.
#[test]
fn the_codes_in_front_of_a_table_go_with_it() {
    for n in 48..56 {
        let mut d = Document::new();
        d.els = (0..n).flat_map(|_| [El::Ch('a'), El::Code(Code::HRt)]).collect();
        let at = d.els.len();
        d.els.push(El::Code(Code::Just(Justify::Left)));
        d.els.extend(table_of("2;1;0,0=x"));
        let mut wp = wp_with("2;2;0,0=x", false, 25);
        wp.ed().doc = d;
        wp.ed().relayout();
        let e = wp.ed_ref();
        let l = &e.layout;
        let v = l.line_vrow[l.line_of(at)];
        assert!(l.codes_row(v), "{n}");
        assert_eq!((l.lines[l.line_of(at)].page, l.drow_of(at)), (l.vrow_page[v + 1], l.vrow_drow[v + 1]), "{n}");
    }
}

/// Table Edit, 1 Size, as on 5.1 (run TBg1): `Table Size: 1 Rows; …`.
#[test]
fn the_size_menu_has_its_title() {
    let mut wp = wp_with("2;2;0,0=x", false, 25);
    wp.ed().cursor = wp.ed_ref().doc.els.iter().position(|e| *e == El::Ch('x')).unwrap();
    f(&mut wp, Func::ColumnsTable);
    wp.input(Input::Char('1'));
    assert!(rows_of(&mut wp)[24].starts_with("Table Size: 1 Rows; 2 Columns"));
    wp.input(Input::Char('1'));
    assert!(rows_of(&mut wp)[24].starts_with("Number of Rows: 2"));
}

/// A hard return at the end of a cell is text of the cell in a 5.1 file
/// (files saved by the real 5.1, run TBw7: `p` is 70, `q[HRt]` 71 0A,
/// `r[HRt][HRt]` 72 0A 0A in front of the next [Cell]).
#[test]
fn a_hard_return_at_the_end_of_a_cell_stays_in_a_5_1_file() {
    let mut d = Document::new();
    d.els = table_of("2;2;0,0=p;0,1=q|;1,0=r||");
    let f = crate::wp5w::write(&d);
    for (text, next) in [(&b"p"[..], 0xDC), (b"q\n", 0xDC), (b"r\n\n", 0xDC)] {
        assert!(f.windows(text.len() + 2).any(|w| w[0] == 0xDC && w[1..].starts_with(text) && w[text.len() + 1] == next), "{text:?}");
    }
    let back = crate::wp5::read(&f).unwrap();
    let show = |d: &Document| crate::ui::els_to_prompt(&d.els[d.els.iter().position(|e| *e == El::Code(Code::Row)).unwrap()..]);
    assert_eq!(show(&back), show(&d));
    // a file of 2.0.13 (and of 2.0.8) has one hard return more in q and r
    let p6 = f.windows(4).position(|w| w == b"BSW5").unwrap();
    let mut old: Vec<u8> = vec![];
    for (k, x) in f.iter().enumerate() {
        old.push(*x);
        if *x == b'\n' && f[k + 1] == 0xDC {
            old.push(b'\n');
        }
    }
    old[p6 + 7] = 0;
    assert_eq!(old.len(), f.len() + 2);
    assert_eq!(show(&crate::wp5::read(&old).unwrap()), show(&d));
    old[p6..p6 + 8].fill(0);
    assert_eq!(show(&crate::wp5::read(&old).unwrap()), show(&d));
}

/// The same in a 6.x file (the real 6.2 writes q and a hard return as
/// 71 CC, r and two as 72 CC CC, and nothing more).
#[test]
fn a_hard_return_at_the_end_of_a_cell_stays_in_a_6_x_file() {
    let mut d = Document::new();
    d.els = table_of("2;2;0,0=p;0,1=q|;1,0=r||");
    let f = crate::fmt_wp6w::write(&d);
    let back = crate::fmt_wp6::read(&f).unwrap();
    let cells = |d: &Document| {
        let t = crate::ui::els_to_prompt(&d.els);
        t[t.find("[Row]").unwrap()..].split("[Cell]").skip(1).map(|c| c.matches("[HRt]").count()).collect::<Vec<_>>()
    };
    assert_eq!(cells(&back)[..4], [0, 1, 2, 0]);
}

/// Rows and columns that go or come under a joined cell (5.1, runs TBx2
/// and TBx3: 2 columns of 5 rows, A2 to A4 joined; 5 columns of 2 rows, B1
/// to D1 joined).
#[test]
fn a_join_follows_the_rows_and_columns_under_it() {
    let run = |by_rows: bool, cell: (usize, usize), n: usize, del: bool| {
        let mut wp = Wp::new(80, 25);
        let (rows, cols) = if by_rows { (5, 2) } else { (2, 5) };
        let mut els = crate::tables::new_table(cols, rows, 7800);
        let at = |els: &[El], r: usize, c: usize| {
            let def = els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
            crate::tables::parse(els, def).unwrap().rows[r][c]
        };
        let k = at(&els, if by_rows { 1 } else { 0 }, if by_rows { 0 } else { 1 });
        let join = if by_rows { Code::Join { cols: 1, rows: 3 } } else { Code::Join { cols: 3, rows: 1 } };
        els.splice(k + 1..k + 1, [El::Code(join), El::Ch('t')]);
        let to = at(&els, cell.0, cell.1) + 1;
        let mut d = Document::new();
        d.els = els;
        wp.ed().doc = d;
        wp.ed().cursor = to;
        wp.ed().relayout();
        match (by_rows, del) {
            (true, true) => crate::tables::delete_rows(&mut wp, n),
            (false, true) => crate::tables::delete_cols(&mut wp, n),
            (true, false) => crate::tables::insert_rows_at(&mut wp, n, false),
            (false, false) => crate::tables::insert_cols_at(&mut wp, n, false),
        }
        let e = wp.ed_ref();
        let def = e.doc.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let t = crate::tables::parse(&e.doc.els, def).unwrap();
        let mut found = String::new();
        for (r, row) in t.slots(&e.doc.els).iter().enumerate() {
            for (c, s) in row.iter().enumerate() {
                if let crate::tables::Slot::Anchor { cols, rows } = s {
                    found += &format!("{}{} {cols}x{rows}", (b'A' + c as u8) as char, r + 1);
                }
            }
        }
        (found, e.doc.els.contains(&El::Ch('t')))
    };
    let y = |s: &str, t: bool| (s.to_string(), t);
    // the first row of the join (its text goes), the last, two at its end
    assert_eq!(run(true, (1, 1), 1, true), y("A2 1x2", false));
    assert_eq!(run(true, (3, 1), 1, true), y("A2 1x2", true));
    assert_eq!(run(true, (2, 1), 2, true), y("", true));
    // two rows from the one above it: it goes on over the two that stay
    assert_eq!(run(true, (0, 1), 2, true), y("A1 1x2", false));
    // a row in front of its second row; in front of its first
    assert_eq!(run(true, (2, 1), 1, false), y("A2 1x4", true));
    assert_eq!(run(true, (1, 1), 1, false), y("A3 1x3", true));
    // columns: B, C, D, C and D
    assert_eq!(run(false, (1, 1), 1, true), y("B1 2x1", false));
    assert_eq!(run(false, (1, 2), 1, true), y("B1 2x1", true));
    assert_eq!(run(false, (1, 3), 1, true), y("B1 2x1", true));
    assert_eq!(run(false, (1, 2), 2, true), y("", true));
    assert_eq!(run(false, (1, 2), 1, false), y("B1 4x1", true));
}

/// A [TAB] typed in a cell (Home, Tab) is a tab in the files of other
/// programs too, not nothing.
#[test]
fn a_tab_in_a_cell_is_in_every_file() {
    let mut d = Document::new();
    d.els = table_of("2;1;0,0=ab;0,1=c");
    let at = d.els.iter().position(|e| *e == El::Ch('b')).unwrap();
    d.els.insert(at, El::Code(Code::Fmt(crate::fmt::Fmt::HardTab(crate::doc::TabKind::Left))));
    let dir = std::env::temp_dir().join(format!("bsw51_tb_tab_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for ext in ["docx", "odt", "rtf", "wp5", "wpd"] {
        let p = dir.join(format!("t.{ext}"));
        crate::fileio::save(&p, &d).unwrap();
        let back = crate::fileio::load(&p).unwrap();
        let text = crate::ui::els_to_prompt(&back.els);
        assert!(text.contains("a[TAB]b") || text.contains("a[Tab]b"), "{ext}: {text}");
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(d.plain_text(0, d.len()).contains("a\tb"));
}

/// The rows under a joined cell part at the end of a page as others do;
/// only those its own text needs stay together (5.1; and 40 rows of one
/// column, run TBx1: rows 1 to 32 on the first page), and the page is the
/// one in force, not that of the start of the document.
#[test]
fn a_joined_cell_lets_its_rows_break_across_pages() {
    let pages = |lines: usize, bottom: Option<i32>| {
        let mut els = table_of(&format!("3;40;24,0,1,10=j{}", "|j".repeat(lines - 1)));
        for r in (0..40).rev() {
            let t = crate::tables::parse(&els, 0).unwrap();
            els.insert(t.rows[r][1] + 1, El::Ch('x'));
        }
        if let Some(b) = bottom {
            els.insert(0, El::Code(Code::TBMargin { top: 1200, bottom: b }));
        }
        let mut wp = Wp::new(80, 25);
        let mut d = Document::new();
        (d.init.page_width, d.init.page_height) = (10200, 13200);
        d.els = els;
        wp.ed().doc = d;
        wp.ed().relayout();
        let e = wp.ed_ref();
        let xs: Vec<usize> = e.doc.els.iter().enumerate().filter(|(_, x)| **x == El::Ch('x')).map(|(k, _)| k).collect();
        xs.iter().filter(|&&k| e.layout.lines[e.layout.line_of(k)].page == 1).count()
    };
    let plain = pages(1, None);
    assert!(plain == 32, "{plain}");
    // (a margin code makes the page shorter: 9 inches less 4.8 of the rows)
    let short = pages(1, Some(2400));
    assert!((25..=29).contains(&short), "{short}");
    // text of eight lines (it needs more than the rows left on the page)
    let long = pages(16, None);
    assert_eq!(long, 24);
}

/// Table Edit in 6.2: Go To in its box; 5.1: on the bottom line.
#[test]
fn go_to_in_table_edit() {
    for six in [false, true] {
        crate::dlg::set(six);
        let mut wp = Wp::new(80, 25);
        wp.settings.screen_mode = "text".into();
        let mut d = Document::new();
        d.els = crate::tables::new_table(2, 2, 7800);
        wp.ed().doc = d;
        wp.ed().relayout();
        wp.ed().cursor = 3;
        let key = |wp: &mut Wp, f| wp.input(Input::Func(f));
        key(&mut wp, if six { Func::Other(crate::keys::K62_TABLE_EDIT) } else { Func::ColumnsTable });
        key(&mut wp, Func::GoTo);
        for c in "b2".chars() {
            wp.input(Input::Char(c));
        }
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let row = |y: usize| (0..80).map(|x| g.get(x, y).unwrap().ch).collect::<String>();
        if six {
            assert_eq!(row(11)[..].chars().skip(23).take(33).collect::<String>(), format!("║ Go to: │b2{} │ ║", " ".repeat(17)));
            assert!(row(13).contains("Cancel   ║"), "{}", row(13));
            assert_eq!(g.cursor, Some((35, 11)));
        } else {
            assert!(row(24).starts_with("Go to b2"), "{}", row(24));
        }
        key(&mut wp, Func::Enter);
        let e = wp.ed_ref();
        let t = crate::tables::parse(&e.doc.els, 0).unwrap();
        assert!(e.cursor > t.rows[1][1]);
    }
    crate::dlg::set(false);
}

/// The line of the page break stands above the line between two rows
/// (5.1, run TBw8; 6.2, run TBy3, which starts the new page with corners).
#[test]
fn the_page_break_is_drawn_above_the_line_of_the_next_row() {
    for six in [false, true] {
        crate::dlg::set(six);
        let mut wp = Wp::new(80, 100);
        wp.settings.screen_mode = "text".into();
        let mut d = Document::new();
        (d.init.page_width, d.init.page_height) = (10200, 13200);
        d.els = crate::tables::new_table(2, 40, 7800);
        wp.ed().doc = d;
        wp.ed().relayout();
        let l = &wp.ed_ref().layout;
        let b = l.drows.iter().position(|d| matches!(d, crate::layout::DRow::Break(_))).unwrap();
        let border = |d: usize| matches!(l.drows[d], crate::layout::DRow::V(v) if matches!(l.vrows[v], crate::layout::VRow::Border { .. }));
        assert!(!border(b - 1) && border(b + 1) && !border(b + 2));
        let mut g = crate::grid::Grid::new(80, 100, wp.theme.normal);
        wp.draw(&mut g);
        let rows: Vec<String> = (0..100).map(|y| (0..80).map(|x| g.get(x, y).unwrap().ch).collect()).collect();
        let at = rows.iter().position(|r| r.starts_with("──────────")).unwrap();
        assert!(rows[at + 1].contains(if six { "┬" } else { "┼" }), "{}", rows[at + 1]);
    }
    crate::dlg::set(false);
}

/// Tab stops relative to the margin count from the text of the cell (5.1,
/// run TBx4: 1.62 and 2.12 in A1, 3.76 in B1; 6.2 the same); absolute
/// ones from the edge of the paper (5.1, run TBy1: 1.5 and 2, 3.5 in B1).
#[test]
fn tab_stops_in_a_cell() {
    for (relative, want) in [(true, [1.62, 2.12, 3.76]), (false, [1.5, 2.0, 3.5])] {
        let mut d = Document::new();
        d.els = crate::tables::new_table(3, 2, 7800);
        if !relative {
            let stops = (1..15).map(|k| crate::doc::TabStop { pos: k * 600, kind: crate::doc::TabKind::Left, dot_leader: false }).collect();
            d.els.insert(0, El::Code(Code::TabSet(crate::doc::TabSet { stops, relative })));
        }
        let def = d.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let tab = El::Code(Code::Fmt(crate::fmt::Fmt::HardTab(crate::doc::TabKind::Left)));
        let t = crate::tables::parse(&d.els, def).unwrap();
        let (a1, b1) = (t.rows[0][0] + 1, t.rows[0][1] + 1);
        d.els.splice(b1..b1, [tab.clone(), El::Ch('z')]);
        d.els.splice(a1..a1, [tab.clone(), El::Ch('x'), tab, El::Ch('y')]);
        let mut wp = Wp::new(80, 25);
        wp.ed().doc = d;
        wp.ed().relayout();
        let e = wp.ed_ref();
        for (c, w) in ['x', 'y', 'z'].iter().zip(want) {
            let k = e.doc.els.iter().position(|x| *x == El::Ch(*c)).unwrap();
            let p = e.layout.lines[e.layout.line_of(k)].caret_of(k).1 as f32 / 1200.0;
            assert!((p - w).abs() < 0.0101, "{relative} {c}: {p} {w}");
        }
    }
}

// ------------------------------------------------------- damaged files

/// Damage to a file of the program's own format that broke the reader or
/// the layout (review of round 2.0.14): characters that are no letters of
/// a number, a tab stop that ends in one, a table without columns.
#[test]
fn a_damaged_file_of_our_own_is_read() {
    let head = "#WPSTREAM 1\n";
    for body in [
        "kUnk|x|\u{e9}1\u{e9}2\u{e9}3\n",
        "#init|10200|13200|1200|1200|1200|1200|Courier New|1200|r,-1200L,600\u{e9},|L|100\nta\n",
        "kTabs|r,600\u{e9}\nta\n",
        "kTbl|\nkRow\nkCell\nta\nkCell\ntb\nkRow\nkCell\nkTblE\n",
        "kTbl|x,y\nkRow\nkCell\nta\n",
    ] {
        let d = crate::stream::read(&format!("{head}{body}")).unwrap();
        let mut wp = Wp::new(80, 25);
        wp.ed().doc = d;
        wp.ed().relayout();
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
    }
    // (the layout, whoever made the table)
    let mut wp = Wp::new(80, 25);
    let mut d = Document::new();
    d.els = vec![El::Code(Code::TblDef { cols: vec![] }), El::Code(Code::Row), El::Code(Code::Cell), El::Ch('a'), El::Code(Code::Cell), El::Ch('b'), El::Code(Code::TblOff)];
    wp.ed().doc = d;
    wp.ed().relayout();
}

/// A reader that breaks down on a file is an error on the bottom line; the
/// document in the window stays, and the next file opens.
#[test]
fn a_file_that_breaks_its_reader_is_an_error() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    let dir = std::env::temp_dir().join(format!("bsw51_tb_break_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (bad, good) = (dir.join("bad.txt"), dir.join("good.txt"));
    std::fs::write(&bad, b"BSW: a reader that panics").unwrap();
    std::fs::write(&good, b"text").unwrap();
    let e = crate::fileio::load(&bad).unwrap_err();
    assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
    let mut wp = Wp::new(80, 25);
    for typed in ["", "abc"] {
        let mut d = Document::new();
        d.els = typed.chars().map(El::Ch).collect();
        wp.ed().doc = d;
        wp.ed().relayout();
        wp.retrieve(&bad);
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR: File cannot be read")), "{:?}", wp.message);
        assert!(!wp.has_screens() && wp.ed_ref().path.is_none());
        assert_eq!(wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len()), typed);
    }
    // (a file that is not there: as before)
    wp.retrieve(&dir.join("none.txt"));
    assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR: File not found")), "{:?}", wp.message);
    let mut d = Document::new();
    d.els = vec![];
    wp.ed().doc = d;
    wp.ed().relayout();
    wp.retrieve(&good);
    assert_eq!(wp.ed_ref().doc.plain_text(0, 9.min(wp.ed_ref().doc.len())).trim_end(), "text");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The first row of a table at the foot of a page (real 5.1, measured with
/// 2 x 3 tables under 51 to 54 empty lines): a row of one line stays on the
/// page as long as the line the table starts in does, one of two lines goes
/// to the next page whole when its second line has no room, and codes in
/// front of the table (`[BOLD]`) make no difference.
#[test]
fn a_first_row_at_the_foot_of_the_page() {
    crate::dlg::set(false);
    let mut bad = vec![];
    // empty lines, page of a1 with one and with two lines in b1
    for (k, one, two) in [(51, 1, 1), (52, 1, 2), (53, 1, 2), (54, 2, 2)] {
        for bold in [false, true] {
            for (lines, page) in [(1, one), (2, two)] {
                let mut d = Document::new();
                d.els = vec![El::Code(Code::HRt); k];
                if bold {
                    d.els.push(El::Code(Code::AttrOn(Attr::Bold)));
                }
                let mut cell = 0;
                for e in crate::tables::new_table(2, 3, 7800) {
                    let c = e == El::Code(Code::Cell);
                    d.els.push(e);
                    if c {
                        d.els.extend(["a", if lines == 2 { "b\nB" } else { "b" }, "c"].get(cell).unwrap_or(&"").chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) }));
                        cell += 1;
                    }
                }
                let l = crate::layout::layout(&d, &crate::layout::MonoMetrics);
                let at = |ch: char| d.els.iter().position(|e| *e == El::Ch(ch)).map(|i| &l.lines[l.line_of(i)]).map(|x| (x.page, x.y));
                let got = (at('a'), at('b'), at('B'), at('c'));
                if got.0.unwrap().0 != page || got.1.unwrap().0 != page || got.2.is_some_and(|x| x.0 != page) {
                    bad.push(format!("{k} lines, bold {bold}, {lines} in b1: 5.1 has page {page}; here a, b, B, c {got:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// A wrapped last level of a table of contents with flush right page
/// numbers, which 5.1 does not have, is written as the nearest style, and
/// the report of the file says so.
#[test]
fn a_wrapped_last_level_flush_right_is_reported() {
    let lost = |wrap_last: bool, last: u8| {
        let mut d = Document::new();
        d.els = vec![El::Code(Code::Mark(crate::doc::Mark::DefToc { levels: 2, wrap_last, styles: [4, last, 0, 0, 0] })), El::Ch('x')];
        crate::wp5w::report(&d).1.iter().filter(|l| l.contains("wrapped last level")).count()
    };
    assert_eq!([lost(true, 0), lost(true, 1), lost(true, 2), lost(true, 3), lost(true, 4)], [0, 0, 0, 1, 1]);
    assert_eq!([lost(false, 3), lost(false, 4)], [0, 0]);
}

/// A large empty table is laid out in time that grows with it, not with its
/// square (2,241 rows of 32 columns took 5 s, with joined cells 12 s).
#[test]
fn a_large_empty_table_is_laid_out_quickly() {
    let time = |rows: usize| {
        let mut d = Document::new();
        for (k, e) in crate::tables::new_table(32, rows, 7800).into_iter().enumerate() {
            let cell = e == El::Code(Code::Cell);
            d.els.push(e);
            if cell && k % 66 == 2 {
                d.els.push(El::Code(Code::Join { cols: 2, rows: 2 }));
            }
        }
        // (the best of three: the machine has other work)
        (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                drop(crate::layout::layout(&d, &crate::layout::MonoMetrics));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let (a, b) = (time(250), time(2000));
    assert!(b < a * 30.0 || b < 0.3, "250 rows {a} s, 2000 rows {b} s");
}

/// A small file of our own format with characters changed, lost and
/// doubled and numbers out of reach: read, laid out and written again
/// without breaking down (`BSW51_TB_ROUNDS`: more of them).
#[test]
fn damage_anywhere_in_a_file_of_our_own() {
    use crate::doc::{ColKind, Mark, TabKind, TabSet, TabStop};
    let mut d = Document::new();
    let c = El::Code;
    d.els = vec![c(Code::TabSet(TabSet { stops: vec![TabStop { pos: 600, kind: TabKind::Decimal, dot_leader: true }], relative: true })), c(Code::Unknown { name: "x".into(), data: vec![1, 2, 255] })];
    d.els.extend(table_of("3;4;0,0=ab|c;0,1,2,2=joined;2,0={F}x{f}"));
    d.els.extend("some t\u{e9}xt\\|;".chars().map(El::Ch));
    d.els.extend([c(Code::HRt), c(Code::Mark(Mark::DefToc { levels: 3, wrap_last: true, styles: [4, 1, 2, 0, 0] })), c(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4500), (5100, 9000)] }), c(Code::ColOn), El::Ch('n'), c(Code::HRt), c(Code::ColOff)]);
    let seed = crate::stream::write(&d);
    let lines: Vec<Vec<char>> = seed.lines().map(|l| l.chars().collect()).collect();
    let mut n = 0x9E37_79B9_7F4A_7C15u64;
    let mut below = |m: usize| {
        n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((n >> 33) % m as u64) as usize
    };
    let rounds = std::env::var("BSW51_TB_ROUNDS").ok().and_then(|r| r.parse().ok()).unwrap_or(400);
    let mut bad = vec![];
    for round in 0..rounds {
        let mut ls = lines.clone();
        for _ in 0..1 + below(3) {
            let k = 1 + below(ls.len() - 1);
            let l = &mut ls[k];
            if l.is_empty() {
                continue;
            }
            let at = below(l.len());
            match below(9) {
                0 => l[at] = '|',
                1 => l[at] = ',',
                2 => l[at] = '\\',
                3 => l[at] = '\u{e9}',
                4 => l.truncate(at),
                5 => drop(l.remove(at)),
                6 => {
                    let x = l[at];
                    l.insert(at, x);
                }
                7 => {
                    // (a number out of reach in place of one)
                    if let Some(p) = (at..l.len()).find(|&p| l[p].is_ascii_digit()) {
                        let e = (p..l.len()).find(|&e| !l[e].is_ascii_digit()).unwrap_or(l.len());
                        l.splice(p..e, ["2147483647", "-1", "0", "99999999999", "65536"][below(5)].chars());
                    }
                }
                _ => {
                    let to = 1 + below(lines.len() - 1);
                    ls.swap(k, to);
                }
            }
        }
        let text = ls.iter().map(|l| l.iter().collect::<String>() + "\n").collect::<String>();
        let r = std::panic::catch_unwind(|| {
            if let Some(d) = crate::stream::read(&text) {
                let l = crate::layout::layout(&d, &crate::layout::MonoMetrics);
                let _ = crate::stream::write(&d);
                drop(l);
            }
        });
        if r.is_err() {
            let changed: Vec<String> = ls.iter().zip(&lines).filter(|(a, b)| a != b).map(|(a, _)| a.iter().collect()).collect();
            bad.push(format!("round {round}: {changed:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {rounds}: {}", bad.len(), bad[..bad.len().min(6)].join("\n"));
}

/// Where the texts `a`, `b` … of a document stand, in 1/1200".
fn tops(wp: &mut Wp, els: Vec<El>, what: &str) -> Vec<i32> {
    let mut d = Document::new();
    d.els = els;
    wp.ed().doc = d;
    wp.ed().relayout();
    let e = wp.ed_ref();
    let at = |ch: char| e.doc.els.iter().position(|x| *x == El::Ch(ch)).unwrap();
    what.chars().map(|c| e.layout.lines[e.layout.line_of(at(c))].y - 1200).collect()
}

fn as_5_1(got: &[i32], want: &[f32], what: &str) {
    for (g, w) in got.iter().zip(want) {
        assert!((*g as f32 / 1200.0 - w).abs() < 0.0101, "{what}: {got:?} {want:?}");
    }
}

/// Five and seven lines in a cell joined over all three rows (5.1, run
/// TBw5: B1, B2, B3 and the line below the table), the line above B3 single
/// or double: the last row has the table's bottom line in its share.
#[test]
fn a_cell_joined_to_the_foot_of_the_table() {
    let mut wp = wp_with("2;2;0,0=x", false, 25);
    let double = Code::CellFmt(CellFmt { lines: [None, None, Some(crate::doc::LineStyle::Double), None], shade: false });
    for (lines, dbl, want) in [
        ("1|2|3|4|5", false, [0.14, 0.44, 0.76, 0.97]),
        ("1|2|3|4|5", true, [0.14, 0.44, 0.79, 1.0]),
        ("1|2|3|4|5|6|7", false, [0.14, 0.55, 0.99, 1.31]),
        ("1|2|3|4|5|6|7", true, [0.14, 0.55, 1.01, 1.31]),
    ] {
        let mut els = table_of(&format!("2;3;0,0,1,3={lines};0,1=a;1,1=b;2,1=c"));
        if dbl {
            let c = els.iter().position(|e| *e == El::Ch('c')).unwrap();
            els.insert(c, El::Code(double.clone()));
        }
        els.push(El::Ch('d'));
        as_5_1(&tops(&mut wp, els, "abcd"), &want, lines);
    }
}

/// Lines of different widths above the cells of a row: every text starts
/// below its own line, and the row is as high as its highest cell needs
/// (5.1, run TBw7).
#[test]
fn a_cell_starts_below_its_own_line() {
    use crate::doc::LineStyle as L;
    let mut wp = wp_with("2;2;0,0=x", false, 25);
    let mut els = table_of("4;4;1,0=a;1,1=b;2,0=c|1|2;2,2=d;2,3=e;3,0=f;3,2=g");
    for (ch, w) in [('a', L::None), ('b', L::ExtraThick), ('d', L::ExtraThick), ('g', L::Thick)] {
        let c = els.iter().position(|e| *e == El::Ch(ch)).unwrap();
        els.insert(c, El::Code(Code::CellFmt(CellFmt { lines: [None, None, Some(w), None], shade: false })));
    }
    // (row 2 of the measured table: C2 and D2 had a thick line too)
    let got = tops(&mut wp, els, "abcdefg");
    as_5_1(&got, &[0.41, 0.53, 0.81, 0.92, 0.81, 1.43, 1.47], "own lines");
}

