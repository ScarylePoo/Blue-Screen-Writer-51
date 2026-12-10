//! Tests of the Equation Editor, in both interfaces.

use super::*;
use crate::ui::MouseKind;
use std::cell::RefCell;
use std::rc::Rc;

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, func: Func) {
    wp.input(Input::Func(func));
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn setup(boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    dlg::set(boxes);
    dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    if boxes {
        wp.settings.interface = "62".into();
    }
    wp
}

type Got = Rc<RefCell<Option<Option<String>>>>;

/// The editor alone; what it hands back lands in the cell.
fn open(boxes: bool, src: &str) -> (Wp, Got) {
    let mut wp = setup(boxes);
    let got: Got = Rc::new(RefCell::new(None));
    let g2 = got.clone();
    wp.push(editor(src, move |_, s| {
        *g2.borrow_mut() = Some(s);
        None
    }));
    (wp, got)
}

#[test]
fn eq_editor_typing_palette_keyword_and_symbol_51() {
    let (mut wp, got) = open(false, "a");
    keys(&mut wp, "x");
    let s = screen(&wp);
    assert!(s.contains("Display") && s.contains("Editing") && s.contains("Commands") && s.contains("ax"), "{s}");
    // the key that cancels on the keyboard in use: Esc (Alternate), F1 (original)
    assert!(s.contains("F7 Exit; Esc Cancel; F5 Palette; Shift-F3 Switch; Ctrl-F3 Redisplay"), "{s}");
    wp.alternate_keys = false;
    assert!(screen(&wp).contains("F7 Exit; F1 Cancel; F5 Palette"), "{}", screen(&wp));
    // F5: the palette; PgDn: the next set; Enter: the keyword
    f(&mut wp, Func::List);
    assert!(screen(&wp).contains("F5 or F1 Back"), "{}", screen(&wp));
    wp.alternate_keys = true;
    assert!(screen(&wp).contains("F5 or Esc Back"), "{}", screen(&wp));
    f(&mut wp, Func::PgDn);
    let s = screen(&wp);
    assert!(s.contains(" Large ") && s.contains('∑') && s.contains("SUM  ∑  Sum sign, large"), "{s}");
    f(&mut wp, Func::Enter);
    // back in the text window: typing goes on there
    keys(&mut wp, "FROM");
    // Ctrl-Enter: the symbol itself
    f(&mut wp, Func::List);
    f(&mut wp, Func::Right);
    f(&mut wp, Func::HardPage);
    // Commands: no symbol, Ctrl-Enter puts the keyword
    f(&mut wp, Func::List);
    f(&mut wp, Func::PgUp);
    f(&mut wp, Func::HardPage);
    // Ctrl-F3: the drawing shows the text now
    f(&mut wp, Func::Screen);
    let s = screen(&wp);
    assert!(s.contains("ax SUM FROM∑ OVER"), "{s}");
    f(&mut wp, Func::Exit);
    assert_eq!(*got.borrow(), Some(Some("ax SUM FROM∑ OVER".to_string())));
    assert!(wp.screens.is_empty());
}

#[test]
fn eq_editor_lines_cursor_and_redisplay() {
    let (mut wp, got) = open(false, "");
    keys(&mut wp, "x sup 2");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "+ 1");
    f(&mut wp, Func::Home);
    f(&mut wp, Func::Backspace);
    f(&mut wp, Func::Del);
    keys(&mut wp, "-");
    f(&mut wp, Func::End);
    f(&mut wp, Func::Left);
    f(&mut wp, Func::Backspace);
    // the drawing shows what was there at the last Ctrl-F3
    assert!(!screen(&wp).contains("x² − 1"));
    f(&mut wp, Func::Screen);
    assert!(screen(&wp).contains("x² − 1"), "{}", screen(&wp));
    // Shift-F3: the drawing; arrows move it, Shift-F3 back
    f(&mut wp, Func::Switch);
    assert!(screen(&wp).contains("Arrows Move; PgUp/PgDn Zoom"));
    f(&mut wp, Func::Switch);
    f(&mut wp, Func::Exit);
    assert_eq!(*got.borrow(), Some(Some("x sup 2-1".to_string())));
}

#[test]
fn eq_editor_cancel_keeps_the_old_text() {
    let (mut wp, got) = open(false, "a over b");
    keys(&mut wp, "zz");
    f(&mut wp, Func::Cancel);
    assert!(screen(&wp).contains("Leave the equation as it was? Yes (No)"));
    keys(&mut wp, "n");
    assert!(got.borrow().is_none());
    f(&mut wp, Func::Cancel);
    keys(&mut wp, "y");
    assert_eq!(*got.borrow(), Some(None));
    // nothing changed: Cancel leaves at once
    let (mut wp, got) = open(false, "a");
    f(&mut wp, Func::Cancel);
    assert_eq!(*got.borrow(), Some(None));
}

#[test]
fn eq_editor_mouse_selects_and_inserts() {
    let (mut wp, got) = open(false, "");
    let s = screen(&wp);
    // the third command of the list: SUB
    let row = s.lines().position(|l| l.contains(" SUB ")).unwrap();
    let col = s.lines().nth(row).unwrap().chars().collect::<Vec<_>>().iter().position(|&c| c == 'S').unwrap() as usize;
    wp.mouse(MouseKind::Down, col, row);
    assert!(screen(&wp).contains("SUB or _  Subscript"));
    wp.mouse(MouseKind::Double, col, row);
    f(&mut wp, Func::Exit);
    assert_eq!(*got.borrow(), Some(Some("SUB".to_string())));
}

#[test]
fn eq_editor_62_set_list_and_buttons() {
    let (mut wp, got) = open(true, "");
    let s = screen(&wp);
    assert!(s.contains("View Equation") && s.contains("Type Equation Text") && s.contains("Set [Commands ↕]") && s.contains(" Keyword ") && s.contains(" Symbol "), "{s}");
    // F5 to the palette, F5 again: the Set list
    f(&mut wp, Func::List);
    f(&mut wp, Func::List);
    let s = screen(&wp);
    assert!(s.contains("Functions"), "{s}");
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("Set [Greek    ↕]"));
    f(&mut wp, Func::Enter);
    // the Symbol button: the character
    f(&mut wp, Func::List);
    f(&mut wp, Func::Right);
    f(&mut wp, Func::HardPage);
    // Commands have no character: the Symbol button does nothing
    f(&mut wp, Func::List);
    f(&mut wp, Func::List);
    keys(&mut wp, "c");
    f(&mut wp, Func::HardPage);
    // a click on the Keyword button
    let s = screen(&wp);
    let row = s.lines().position(|l| l.contains(" Keyword ")).unwrap();
    let col = s.lines().nth(row).unwrap().find(" Keyword ").unwrap();
    let col = s.lines().nth(row).unwrap()[..col].chars().count() + 2;
    wp.mouse(MouseKind::Down, col, row);
    f(&mut wp, Func::Exit);
    assert_eq!(*got.borrow(), Some(Some("alpha β OVER".to_string())));
    // Esc in the text window: Cancel
    let (mut wp, got) = open(true, "x");
    f(&mut wp, Func::Esc);
    assert_eq!(*got.borrow(), Some(None));
}

#[test]
fn eq_editor_draws_the_equation_in_pixels() {
    let (mut wp, _) = open(false, "x OVER y");
    let _ = screen(&wp);
    let (w, h) = (800usize, 500usize);
    let mut buf = vec![0u32; w * h];
    assert!(wp.draw_pixels(&mut buf, w, h, 20));
    // white paper with dark ink in the drawing's window
    let (cw, ch) = (w / 80, 20);
    let (x0, y0, x1, y1) = (cw * 2, ch * 2, cw * 60, ch * 12);
    let mut ink = 0;
    let mut paper = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let p = buf[y * w + x] & 0xFFFFFF;
            if p == 0xFFFFFF {
                paper += 1;
            } else if (p >> 16) < 0x80 {
                ink += 1;
            }
        }
    }
    assert!(paper > 1000 && ink > 20, "paper {paper} ink {ink}");
    keys(&mut wp, "x");
    f(&mut wp, Func::Exit);
}

/// Through the Graphics key of 5.1: Equation, Create, Edit; F7 stores the
/// text in the box, Cancel does not.
#[test]
fn eq_editor_from_the_equation_box_51_and_62() {
    for boxes in [false, true] {
        let mut wp = setup(boxes);
        f(&mut wp, Func::Graphics);
        // (6.2: Graphics Boxes, Create, Y the style Equation Box, 3 Create Equation)
        keys(&mut wp, if boxes { "11y5" } else { "61" });
        let edit = if boxes { "3" } else { "9" };
        keys(&mut wp, edit);
        let s = screen(&wp);
        assert!(s.contains("Commands") && s.contains("Keyword") == boxes, "{s}");
        keys(&mut wp, "x OVER y");
        f(&mut wp, Func::Exit);
        // back in the box definition: Edit once more, then Cancel
        keys(&mut wp, edit);
        keys(&mut wp, "zz");
        f(&mut wp, Func::Cancel);
        keys(&mut wp, "y");
        f(&mut wp, Func::Exit);
        while !wp.screens.is_empty() {
            f(&mut wp, Func::Exit);
        }
        let eqs: Vec<String> = wp.ed_ref().doc.els.iter().filter_map(|e| match e {
            crate::doc::El::Code(crate::doc::Code::GBox(b)) => Some(b.equation.clone()),
            _ => None,
        }).collect();
        assert_eq!(eqs, vec!["x OVER y".to_string()], "6.2: {boxes}");
    }
}

#[test]
fn eq_editor_long_text_breaks_at_a_blank() {
    let (mut wp, got) = open(false, "");
    let long = "a SUP 2 + b SUP 2 = c SUP 2 + alpha + beta + gamma + delta + epsilon + zeta + eta";
    keys(&mut wp, long);
    let s = screen(&wp);
    assert!(s.contains("│a SUP 2 + b SUP 2 = c SUP 2 + alpha + beta + gamma +") && s.contains("│delta + epsilon + zeta + eta"), "{s}");
    f(&mut wp, Func::Exit);
    assert_eq!(*got.borrow(), Some(Some(long.to_string())));
    // a long equation opens on several lines
    let (wp, _) = open(false, long);
    assert!(screen(&wp).lines().filter(|l| l.contains('+')).count() >= 2);
}

#[test]
fn eq_editor_62_tab_moves_the_focus() {
    let (mut wp, got) = open(true, "");
    // Tab from the text: Set (Enter opens its list), the list, Keyword
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("Functions"), "{}", screen(&wp));
    for _ in 0..3 {
        f(&mut wp, Func::Down);
    }
    f(&mut wp, Func::Enter);
    assert!(screen(&wp).contains("Set [Greek    ↕]"));
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Enter);
    // the arrows of the list are its own; Tab, Tab, Tab to Symbol
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Right);
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Down);
    keys(&mut wp, " ");
    // Shift-Tab from the text goes back to the buttons; typing in the text
    f(&mut wp, Func::MarRel);
    f(&mut wp, Func::Tab);
    keys(&mut wp, "x");
    f(&mut wp, Func::Exit);
    let t = got.borrow().clone().flatten().unwrap_or_default();
    assert!(t.starts_with("alpha") && t.contains('β') && t.ends_with('x'), "{t:?}");
}
