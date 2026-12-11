//! Tests of the box editor of the 6.2 interface (gboxdlg.rs).

use super::*;
use crate::ui::MouseKind;

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}
fn f(wp: &mut Wp, k: Func) {
    wp.input(Input::Func(k));
}
fn lines(wp: &Wp) -> Vec<String> {
    let mut g = Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(80).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}
fn shown(wp: &Wp) -> String {
    lines(wp).join("\n")
}
/// A click on the first place `label` is on the screen.
fn click(wp: &mut Wp, label: &str) {
    let t = lines(wp);
    let (row, line) = t.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{}", t.join("\n")));
    let col = line[..line.find(label).unwrap()].chars().count();
    wp.mouse(MouseKind::Down, col + 1, row);
    wp.mouse(MouseKind::Up, col + 1, row);
}
fn boxes(wp: &Wp) -> Vec<GBox> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::GBox(b)) = e { Some((**b).clone()) } else { None }).collect()
}
fn new62() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    dlg::set(true);
    Wp::new(80, 25)
}

/// The arrangement of the box of 6.2, line by line, at the same columns.
#[test]
fn gboxdlg_arranged_as_the_box_of_6_2() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "11");
    let t = lines(&wp);
    let at = |row: usize, col: usize, s: &str| {
        let l: String = t[row].chars().skip(col).take(s.chars().count()).collect();
        assert_eq!(l, s, "row {row} col {col}:\n{}", t.join("\n"));
    };
    at(2, 1, "╔");
    assert!(t[2].contains("═ Create Graphics Box ═") && t[2].chars().nth(77) == Some('╗'), "{}", t[2]);
    at(3, 3, "┌");
    at(4, 3, "│1. Filename...");
    at(6, 4, "2. Contents  [None            ↕]│ 7. Attach To  [Paragraph           ↕]");
    at(8, 4, "3. Create Text...");
    at(8, 36, "│ 8. Position...");
    at(9, 41, "Horiz.  Right (Margin)");
    at(10, 4, "4. Create Caption...");
    at(10, 41, "Vert.   0\"");
    at(11, 4, "┌─────────────────────────────┐ │");
    at(12, 38, "9. Size...");
    at(13, 41, "Width   3.25\"");
    at(14, 4, "5. Options");
    at(14, 41, "Height  3.25\" (Automatic)");
    at(15, 7, "Content Options...");
    at(16, 7, "Caption Options...");
    at(16, 38, "T. Text Around the Box");
    at(17, 41, "Text Flows  [On Larger Side  ↕]");
    at(18, 4, "6. Border and Fill...");
    at(18, 41, "[ ] Contour Text Flow");
    at(20, 3, "│Y. Box Style...");
    at(20, 30, "Figure Box");
    at(22, 4, " Help ");
    at(22, 59, " OK ");
    at(22, 67, " Cancel ");
    at(23, 1, "╚");
    // 5 and T number their own two
    keys(&mut wp, "5");
    let t = shown(&wp);
    assert!(t.contains("  1. Content Options...") && t.contains("  2. Caption Options...") && !t.contains("2. Contents"), "{t}");
    f(&mut wp, Func::Esc);
    keys(&mut wp, "t");
    let t = shown(&wp);
    assert!(t.contains("1. Text Flows") && t.contains("2. [ ] Contour") && !t.contains("7. Attach"), "{t}");
    f(&mut wp, Func::Esc);
    assert!(shown(&wp).contains("7. Attach To"));
    // nothing is cut at 80 x 25
    assert!(lines(&wp).iter().all(|l| l.chars().count() <= 80));
    dlg::set(false);
}

#[test]
fn gboxdlg_shows_the_values_of_a_box() {
    let mut wp = new62();
    let mut b = GBox::new(BoxKind::Figure);
    b.set_image("ARROW-R.WPG", crate::clipart::get("ARROW-R.WPG").unwrap());
    b.set_attach(crate::gbox::Attach::Page, 1);
    b.hpos = HPos::Center;
    b.x.hcol = true;
    b.set_flow(crate::gbox::Flow::Both);
    b.x.contour = true;
    b.x.style = BUTTON.into();
    b.caption = vec![El::Ch('C'), El::Ch('a'), El::Ch('p')];
    wp.push(Box::new(BoxDlg::new(b, None)));
    let t = shown(&wp);
    for s in ["1. Filename...  ARROW-R.WPG", "[Image           ↕]", "3. Image Editor...", "4. Edit Caption...", "│ Cap", "[Page                ↕]", "Horiz.  Center (Column)", "Vert.   Top (Margin)", "[On Both Sides   ↕]", "[X] Contour Text Flow", "Button Box"] {
        assert!(t.contains(s), "{s}:\n{t}");
    }
    // an equation box, a character box
    let mut b = GBox::new(BoxKind::Equation);
    b.set_attach(crate::gbox::Attach::Char, 1);
    b.equation = "x".into();
    wp.screens.clear();
    wp.push(Box::new(BoxDlg::new(b, None)));
    let t = shown(&wp);
    for s in ["[Equation        ↕]", "3. Edit Equation...", "Horiz.  Character Position", "Vert.   Baseline (Text Line)", "Equation Box", "[Character Position  ↕]"] {
        assert!(t.contains(s), "{s}:\n{t}");
    }
    dlg::set(false);
}

/// Every item changes the box as its twin of the 5.1 Definition screen
/// does; F7 puts the new box into the document.
#[test]
fn gboxdlg_items_change_the_model() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "11");
    // 2 Contents: a pop-up list; the first letter moves, Enter chooses
    keys(&mut wp, "2");
    let t = shown(&wp);
    assert!(t.contains("│ Image on Disk   │") && t.contains("│*None            │"), "{t}");
    keys(&mut wp, "t");
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("[Text            ↕]"), "{}", shown(&wp));
    // 7 Attach To: Page
    keys(&mut wp, "7p");
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("[Page                ↕]") && shown(&wp).contains("Top (Margin)"), "{}", shown(&wp));
    // 8 Position: horizontally centred
    keys(&mut wp, "824");
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("Horiz.  Center (Margin)"), "{}", shown(&wp));
    // 9 Size: 2" x 1.5"
    keys(&mut wp, "912\"");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "21.5\"");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("Width   2\"") && shown(&wp).contains("Height  1.5\""), "{}", shown(&wp));
    // T 1 Text Flows (a pop-up), T 2 contour
    keys(&mut wp, "t1o");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "t2");
    assert!(shown(&wp).contains("[On Left Side    ↕]") && shown(&wp).contains("[X] Contour"), "{}", shown(&wp));
    // 5 1 Content Options: at the right, stretched
    keys(&mut wp, "5114");
    keys(&mut wp, "3n");
    f(&mut wp, Func::Enter);
    // 5 2 Caption Options: above the box
    keys(&mut wp, "5212");
    f(&mut wp, Func::Enter);
    // 6 Border and Fill: the box's own
    keys(&mut wp, "6");
    assert!(shown(&wp).contains("Box Border and Fill"), "{}", shown(&wp));
    f(&mut wp, Func::Enter);
    // Y the box style: User Box
    keys(&mut wp, "y");
    assert!(shown(&wp).contains("Graphics Box Styles") && shown(&wp).contains("Inline Equation Box"), "{}", shown(&wp));
    keys(&mut wp, "4");
    assert!(shown(&wp).contains("User Box"), "{}", shown(&wp));
    f(&mut wp, Func::Exit);
    assert!(!wp.has_screens(), "{}", shown(&wp));
    let b = boxes(&wp)[0].clone();
    use crate::gbox::{Attach, Flow};
    assert_eq!((b.contents, b.attach(), b.hpos, b.width, b.height, b.flow(), b.x.contour), (Contents::Text, Attach::Page, HPos::Center, 2400, 1800, Flow::Left, true));
    assert_eq!((b.x.ch, b.x.stretch, b.kind), (3, true, BoxKind::User));
    assert!(b.x.deco.is_none() && b.x.cap.is_none(), "basing on a style takes the style's looks, as in 5.1");
    dlg::set(false);
}

/// Border and caption options of the box's own stay when no style is chosen after them.
#[test]
fn gboxdlg_border_and_caption_options_of_the_box() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "11");
    keys(&mut wp, "5212");
    f(&mut wp, Func::Enter);
    keys(&mut wp, "6");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Exit);
    let b = boxes(&wp)[0].clone();
    assert_eq!(b.x.cap.map(|c| c.side), Some(1));
    assert!(b.x.deco.is_some());
    dlg::set(false);
}

/// 1 Filename: a built-in picture by its name, or F5 and the list.
#[test]
fn gboxdlg_filename_with_a_built_in_picture() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "11");
    keys(&mut wp, "1");
    assert!(shown(&wp).contains("Filename:") && shown(&wp).contains("Built-in Pictures F5"), "{}", shown(&wp));
    keys(&mut wp, "arrow-u.wpg");
    f(&mut wp, Func::Enter);
    let t = shown(&wp);
    assert!(t.contains("1. Filename...  ARROW-U.WPG") && t.contains("[Image           ↕]") && t.contains("3. Image Editor..."), "{t}");
    // F5 at the name: the list of the built-in pictures
    keys(&mut wp, "1");
    f(&mut wp, Func::List);
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("Filename...  ARROW-L.WPG"), "{}", shown(&wp));
    // 3: the image editor, and back
    keys(&mut wp, "3");
    assert!(shown(&wp).contains("Bright"), "{}", shown(&wp));
    keys(&mut wp, "4");
    f(&mut wp, Func::Exit);
    assert!(shown(&wp).contains("Create Graphics Box"), "{}", shown(&wp));
    f(&mut wp, Func::Exit);
    let b = boxes(&wp)[0].clone();
    assert_eq!((b.file.as_str(), b.img.invert, b.data.is_some()), ("ARROW-L.WPG", true, true));
    // Graphics, Retrieve Image of the menu bar: the name is asked at once
    let mut wp = new62();
    retrieve_image(&mut wp);
    assert!(shown(&wp).contains("Filename:") && shown(&wp).contains("Create Graphics Box"), "{}", shown(&wp));
    dlg::set(false);
}

/// 3 and 4: the text and the caption are typed in the sub-editor; the box comes back.
#[test]
fn gboxdlg_text_and_caption() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "11");
    keys(&mut wp, "3");
    assert!(!shown(&wp).contains("Create Graphics Box"));
    keys(&mut wp, "Hello");
    f(&mut wp, Func::Exit);
    let t = shown(&wp);
    assert!(t.contains("[Text            ↕]") && t.contains("3. Edit Text..."), "{t}");
    keys(&mut wp, "4");
    keys(&mut wp, " Cap");
    f(&mut wp, Func::Exit);
    assert!(shown(&wp).contains("│ Figure 1 Cap"), "{}", shown(&wp));
    f(&mut wp, Func::Exit);
    let b = boxes(&wp)[0].clone();
    assert_eq!(crate::fmt_build::plain(&b.text).trim(), "Hello");
    assert_eq!(b.caption.len(), 5);
    dlg::set(false);
}

/// Which Box to Edit: the Kind line names its key; a letter after a
/// number is a choice, not part of the number.
#[test]
fn which_box_kind_key_and_letters() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "12");
    assert!(shown(&wp).contains("K. Kind    [Figure Box"), "{}", shown(&wp));
    keys(&mut wp, "13z");
    assert!(shown(&wp).contains("Document Box Number:  3 "), "{}", shown(&wp));
    keys(&mut wp, "k");
    assert!(shown(&wp).contains("Kind of Box"), "{}", shown(&wp));
    f(&mut wp, Func::Cancel);
    keys(&mut wp, "22x");
    let s = shown(&wp);
    assert!(s.contains("Number:  2 ") && s.contains("(■) Next Box"), "{s}");
    dlg::set(false);
}

/// Edit: the box that asks which box, the box editor of an existing box,
/// Cancel, OK, Home PgDn to the next one; the mouse.
#[test]
fn gboxdlg_edit_ok_and_cancel() {
    let mut wp = new62();
    let mut d = Document::from_text("one two three");
    d.els.insert(0, El::Code(Code::GBox(Box::new(GBox::new(BoxKind::Figure)))));
    d.els.push(El::Code(Code::GBox(Box::new(GBox::new(BoxKind::Table)))));
    wp.ed().doc = d;
    wp.after_edit();
    let before = wp.ed_ref().doc.els.clone();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "12");
    assert!(shown(&wp).contains("Which Box to Edit") && shown(&wp).contains("Document Box Number:  1"), "{}", shown(&wp));
    keys(&mut wp, "12");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    let t = shown(&wp);
    assert!(t.contains("Edit Graphics Box (2)") && t.contains("Table Box") && t.contains("Previous Home,PgUp") && t.contains("Next Home,PgDn"), "{t}");
    // Cancel: nothing changes
    keys(&mut wp, "t2");
    f(&mut wp, Func::Cancel);
    assert!(!wp.has_screens());
    assert_eq!(wp.ed_ref().doc.els, before);
    // the number of its kind
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "12k1");
    keys(&mut wp, "21");
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("Edit Graphics Box (1)"), "{}", shown(&wp));
    // Home, PgDn: this box goes in, the next comes up
    keys(&mut wp, "t2");
    f(&mut wp, Func::Home);
    f(&mut wp, Func::PgDn);
    assert!(shown(&wp).contains("Edit Graphics Box (2)"), "{}", shown(&wp));
    // the mouse: the contour box, then OK
    click(&mut wp, "Contour Text Flow");
    assert!(shown(&wp).contains("[X] Contour"), "{}", shown(&wp));
    click(&mut wp, " OK ");
    assert!(!wp.has_screens(), "{}", shown(&wp));
    let b = boxes(&wp);
    assert_eq!(b.len(), 2);
    assert!(b[0].x.contour && b[1].x.contour && b[1].kind == BoxKind::Table);
    // the 6.2 entry the mouse double-click calls
    let idx = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::GBox(_)))).unwrap();
    assert!(crate::gboxui::edit_box_at(&mut wp, idx));
    assert!(shown(&wp).contains("Edit Graphics Box (1)"));
    // arrows and Enter: from OK down to Cancel
    f(&mut wp, Func::Down);
    f(&mut wp, Func::Enter);
    assert!(!wp.has_screens());
    // the mouse on a pop-up list
    assert!(crate::gboxui::edit_box_at(&mut wp, idx));
    click(&mut wp, "[Paragraph");
    click(&mut wp, "Character Position");
    assert!(shown(&wp).contains("[Character Position  ↕]"), "{}", shown(&wp));
    f(&mut wp, Func::Exit);
    assert_eq!(boxes(&wp)[0].anchor, Anchor::Char);
    dlg::set(false);
}

/// Numbering and Styles of Alt-F9, Graphics Boxes; a new box of a style
/// comes up in the 6.2 box.
#[test]
fn gboxdlg_numbering_and_styles() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "13");
    assert!(shown(&wp).contains("Counters") && shown(&wp).contains("Figure Box"), "{}", shown(&wp));
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "14");
    assert!(shown(&wp).contains("Graphics Box Styles"), "{}", shown(&wp));
    keys(&mut wp, "16");
    assert!(shown(&wp).contains("Create Graphics Box") && shown(&wp).contains("Button Box"), "{}", shown(&wp));
    f(&mut wp, Func::Exit);
    assert!(!wp.has_screens(), "{}", shown(&wp));
    assert_eq!(boxes(&wp)[0].x.style, BUTTON);
    dlg::set(false);
}

/// The 5.1 interface keeps the Definition screen everywhere.
#[test]
fn gboxdlg_51_keeps_the_definition_screen() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    dlg::set(false);
    let mut wp = Wp::new(80, 25);
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "11");
    assert!(shown(&wp).contains("Definition: Figure"), "{}", shown(&wp));
    f(&mut wp, Func::Exit);
    let idx = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::GBox(_)))).unwrap();
    assert!(crate::gboxui::edit_box_at(&mut wp, idx));
    assert!(shown(&wp).contains("Definition: Figure") && !shown(&wp).contains("Graphics Box"), "{}", shown(&wp));
}

/// The style of the cell where `s` begins on the screen.
fn cell(wp: &Wp, s: &str) -> crate::grid::Cell {
    let mut g = Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let t = lines(wp);
    let (r, line) = t.iter().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", t.join("\n")));
    g.cells[r * 80 + line[..line.find(s).unwrap()].chars().count()]
}

/// The focus (forum): Shift-Tab goes back, Space acts as Enter; in the
/// file name box and in Which Box to Edit Tab reaches the buttons.
#[test]
fn gboxdlg_focus_moves_with_tab_and_acts_with_enter() {
    let mut wp = new62();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "11");
    // from OK: Shift-Tab back to Help, Tab twice to Cancel, Space closes
    f(&mut wp, Func::MarRel);
    assert_eq!(cell(&wp, " Help ").bg, dlg::SEL.bg, "{}", shown(&wp));
    f(&mut wp, Func::Tab);
    f(&mut wp, Func::Tab);
    assert_eq!(cell(&wp, " Cancel ").bg, dlg::SEL.bg, "{}", shown(&wp));
    keys(&mut wp, " ");
    assert!(!wp.has_screens(), "{}", shown(&wp));
    // the file name box: Tab to Built-in Pictures, Enter opens the list
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "111");
    keys(&mut wp, "arrow");
    f(&mut wp, Func::Tab);
    assert_eq!(cell(&wp, " Built-in Pictures").bg, dlg::SEL.bg, "{}", shown(&wp));
    f(&mut wp, Func::Enter);
    f(&mut wp, Func::Cancel);
    // Tab twice more: Cancel, Enter leaves the name
    keys(&mut wp, "1");
    keys(&mut wp, "x.wpg");
    for _ in 0..3 {
        f(&mut wp, Func::Tab);
    }
    f(&mut wp, Func::Enter);
    assert!(!shown(&wp).contains("Filename:") && !shown(&wp).contains("X.WPG"), "{}", shown(&wp));
    f(&mut wp, Func::Cancel);
    // Which Box to Edit: the focus on Edit; Up is Previous Box, Enter chooses it
    let mut d = Document::from_text("one two");
    d.els.insert(0, El::Code(Code::GBox(Box::new(GBox::new(BoxKind::Figure)))));
    wp.ed().doc = d;
    wp.after_edit();
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    f(&mut wp, Func::Graphics);
    keys(&mut wp, "12");
    assert_eq!(cell(&wp, " Edit    Cancel").bg, dlg::SEL.bg, "{}", shown(&wp));
    f(&mut wp, Func::Up);
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("(■) Previous Box"), "{}", shown(&wp));
    // Tab: Edit, Enter edits it; the letters still choose
    f(&mut wp, Func::Tab);
    keys(&mut wp, "3");
    assert!(shown(&wp).contains("(■) Next Box"), "{}", shown(&wp));
    keys(&mut wp, "4");
    f(&mut wp, Func::Enter);
    assert!(shown(&wp).contains("Edit Graphics Box (1)"), "{}", shown(&wp));
    f(&mut wp, Func::Cancel);
    dlg::set(false);
}
