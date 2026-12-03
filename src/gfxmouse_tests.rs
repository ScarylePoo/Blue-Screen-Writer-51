//! Tests of `gfxmouse.rs`: graphics boxes and lines under the mouse.

use super::*;
use crate::grid::Grid;
use crate::pagemode::Paper;

const W: usize = 1040;
const H: usize = 650;

fn text(s: &str) -> Vec<El> {
    s.chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) }).collect()
}

fn gb(b: GBox) -> El {
    El::Code(Code::GBox(Box::new(b)))
}

/// An empty box without lines, 2" × 1.5", sizes set.
fn plain(kind: BoxKind) -> GBox {
    GBox { contents: Contents::Empty, width: 2400, height: 1800, auto: 0, caption: vec![], ..GBox::new(kind) }
}

/// A figure with a picture twice as wide as high, automatic height.
fn picture() -> GBox {
    let mut b = GBox { width: 2400, caption: vec![], ..GBox::new(BoxKind::Figure) };
    b.set_image("p.png", crate::png::encode(&vec![0x40_80C0u32; 40 * 20], 40, 20));
    b
}

fn wp_with(view: &str, els: Vec<El>) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    set_shift(false);
    let mut wp = Wp::new(80, 25);
    wp.settings.screen_view = view.into();
    let e = wp.ed();
    e.doc.els = els;
    e.cursor = 0;
    e.relayout();
    wp.after_edit();
    wp
}

fn show(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    pagemode::prime(wp, &g, W, H);
    g
}

/// A mouse event at a point of the paper; returns the point as the
/// program saw it (a pixel is about 10 WPU).
fn ev(wp: &mut Wp, kind: MouseKind, page: usize, x: i32, y: i32) -> Paper {
    show(wp);
    let (px, py, c, r) = pagemode::pixel_of_paper(page, x, y);
    pagemode::pointer(px, py);
    let seen = pagemode::paper_at_cell(wp, c, r).unwrap();
    wp.mouse(kind, c, r);
    seen
}

fn click(wp: &mut Wp, x: i32, y: i32) {
    ev(wp, MouseKind::Down, 0, x, y);
    ev(wp, MouseKind::Up, 0, x, y);
}

/// Press at `a`, move to `b`, let go: how far the pointer went.
fn drag(wp: &mut Wp, a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    let p = ev(wp, MouseKind::Down, 0, a.0, a.1);
    let q = ev(wp, MouseKind::Drag, 0, b.0, b.1);
    ev(wp, MouseKind::Up, 0, b.0, b.1);
    (q.x - p.x, q.y - p.y)
}

fn geom(wp: &mut Wp, el: usize) -> BoxGeom {
    wp.ed().ensure_layout();
    wp.ed_ref().layout.boxes.iter().find(|g| g.el == el).cloned().expect("a box there")
}

fn the_box(wp: &Wp, el: usize) -> GBox {
    match &wp.ed_ref().doc.els[el] {
        El::Code(Code::GBox(b)) => (**b).clone(),
        e => panic!("no box: {e:?}"),
    }
}

fn mid(g: &BoxGeom) -> (i32, i32) {
    (g.x + g.w / 2, g.y + g.h / 2)
}

fn undo(wp: &mut Wp) {
    assert!(wp.ed().undo());
    wp.ed().relayout();
    wp.after_edit();
}

fn screen(wp: &Wp) -> String {
    let g = show(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

const BODY: &str = "One one one.\nTwo two two.\nThree three three.\nFour four four.\nFive five five.\nSix six six.\n";

fn para_doc(b: GBox) -> Vec<El> {
    let mut els = vec![gb(b)];
    els.extend(text(BODY));
    els
}

#[test]
fn gfxmouse_hit_testing_of_boxes_handles_and_lines() {
    let o = Obj { el: 3, page: 0, x: 1000, y: 2000, w: 2400, h: 1800, line: None };
    let h = handles(&o);
    assert_eq!(h.len(), 8);
    assert_eq!((h[0], h[4], h[7]), ((0, 1000, 2000), (4, 3400, 3800), (7, 1000, 2900)));
    assert_eq!(handle_at(&o, 1030, 1980, 50), Some(0));
    assert_eq!(handle_at(&o, 2200, 3810, 50), Some(5));
    assert_eq!(handle_at(&o, 3400, 2900, 50), Some(3));
    assert_eq!(handle_at(&o, 2200, 2900, 50), None);
    let line = Obj { el: 9, page: 0, x: 1200, y: 2500, w: 7800, h: 16, line: Some(false) };
    assert_eq!(handles(&line).iter().map(|h| h.0).collect::<Vec<_>>(), [7, 3]);
    let upright = Obj { line: Some(true), w: 16, h: 5000, ..line };
    assert_eq!(handles(&upright).iter().map(|h| h.0).collect::<Vec<_>>(), [1, 5]);
    let objs = [o, Obj { el: 5, x: 3000, ..o }, line];
    // (the box drawn last is on top; a line lies on the boxes; other pages do not count)
    assert_eq!(object_at(&objs, 0, 1500, 3000, 40).map(|o| o.el), Some(3));
    assert_eq!(object_at(&objs, 0, 3200, 3000, 40).map(|o| o.el), Some(5));
    assert_eq!(object_at(&objs, 0, 3200, 2530, 40).map(|o| o.el), Some(9));
    assert_eq!(object_at(&objs, 0, 8000, 2700, 40), None);
    assert_eq!(object_at(&objs, 1, 1500, 3000, 40), None);
    assert_eq!(object_at(&objs, 0, 900, 3000, 40), None);
}

#[test]
fn gfxmouse_sized_keeps_the_page_the_least_size_and_the_proportions() {
    let r = [1000, 2000, 2400, 1200];
    // sides: one measure
    assert_eq!(sized(r, 3, 600, 300, false, 10200, 13200), [1000, 2000, 3000, 1200]);
    assert_eq!(sized(r, 7, 600, 300, false, 10200, 13200), [1600, 2000, 1800, 1200]);
    assert_eq!(sized(r, 1, 600, -300, false, 10200, 13200), [1000, 1700, 2400, 1500]);
    assert_eq!(sized(r, 5, 600, 300, false, 10200, 13200), [1000, 2000, 2400, 1500]);
    // corners: both; with `keep` the side that went further leads
    assert_eq!(sized(r, 4, 600, 100, false, 10200, 13200), [1000, 2000, 3000, 1300]);
    assert_eq!(sized(r, 4, 600, 100, true, 10200, 13200), [1000, 2000, 3000, 1500]);
    assert_eq!(sized(r, 0, -600, 0, true, 10200, 13200), [400, 1700, 3000, 1500]);
    // the least size, the edges of the page
    assert_eq!(sized(r, 3, -9000, 0, false, 10200, 13200), [1000, 2000, MIN, 1200]);
    assert_eq!(sized(r, 7, 9000, 0, false, 10200, 13200), [3400 - MIN, 2000, MIN, 1200]);
    assert_eq!(sized(r, 3, 90000, 0, false, 10200, 13200), [1000, 2000, 9200, 1200]);
    assert_eq!(sized(r, 0, -90000, -90000, false, 10200, 13200), [0, 0, 3400, 3200]);
    let k = sized(r, 4, 90000, 0, true, 10200, 13200);
    assert_eq!((k[2], k[3]), (9200, 4600));
    let k = sized(r, 4, -90000, -90000, true, 10200, 13200);
    assert_eq!((k[0], k[1], k[3]), (1000, 2000, MIN));
    assert_eq!(k[2], MIN * 2);
}

#[test]
fn gfxmouse_click_selects_names_and_esc_or_typing_lets_go() {
    let mut wp = wp_with("page", para_doc(plain(BoxKind::Figure)));
    let g = geom(&mut wp, 0);
    let (cx, cy) = mid(&g);
    assert_eq!(selected(&wp), None);
    click(&mut wp, cx, cy);
    assert_eq!(selected(&wp), Some(0));
    assert_eq!(wp.message.as_deref(), Some("Figure 1"));
    assert_eq!(wp.ed_ref().cursor, 0, "the cursor stays");
    // Esc: let go, nothing else (no Undelete)
    let before = wp.ed_ref().doc.els.clone();
    wp.input(Input::Func(Func::Cancel));
    assert_eq!(selected(&wp), None);
    assert!(!wp.has_screens() && wp.message.is_none());
    // a typing key: let go, and the key is typed
    click(&mut wp, cx, cy);
    assert!(live());
    wp.ed().cursor = 1;
    wp.input(Input::Char('x'));
    assert!(!live());
    assert_eq!(wp.ed_ref().doc.els.len(), before.len() + 1);
    assert_eq!(wp.ed_ref().doc.els[1], El::Ch('x'));
    // the second box is named by its number
    let mut els = para_doc(plain(BoxKind::Figure));
    els.insert(14, gb(GBox { hpos: HPos::Left, ..plain(BoxKind::Figure) }));
    let mut wp = wp_with("page", els);
    let g = geom(&mut wp, 14);
    click(&mut wp, mid(&g).0, mid(&g).1);
    assert_eq!((selected(&wp), wp.message.as_deref()), (Some(14), Some("Figure 2")));
}

#[test]
fn gfxmouse_move_paragraph_box_sets_offsets_is_clamped_and_undone_in_one_step() {
    let mut wp = wp_with("page", para_doc(plain(BoxKind::Figure)));
    let before = wp.ed_ref().doc.els.clone();
    let g = geom(&mut wp, 0);
    assert_eq!(the_box(&wp, 0).hpos, HPos::Right);
    let (cx, cy) = mid(&g);
    let (dx, dy) = drag(&mut wp, (cx, cy), (cx - 1500, cy + 600));
    assert!((dx + 1500).abs() <= 12 && (dy - 600).abs() <= 12, "{dx} {dy}");
    let b = the_box(&wp, 0);
    assert_eq!((b.anchor, b.hpos, b.vpos), (Anchor::Para, HPos::Set(g.x + dx), VPos::Set(dy)));
    assert_eq!((b.width, b.height, b.auto), (2400, 1800, 0));
    let n = geom(&mut wp, 0);
    assert_eq!((n.x, n.y, n.w, n.h), (g.x + dx, g.y + dy, g.w, g.h));
    assert_eq!(selected(&wp), Some(0), "it stays picked");
    // one step back: the box exactly as it was
    undo(&mut wp);
    assert_eq!(wp.ed_ref().doc.els, before);
    // beyond the left edge of the page: at the edge
    let (cx, cy) = mid(&geom(&mut wp, 0));
    drag(&mut wp, (cx, cy), (cx - 30000, cy));
    assert_eq!(the_box(&wp, 0).hpos, HPos::Set(0));
    assert_eq!(the_box(&wp, 0).vpos, VPos::Set(0));
    // … and the right one
    let (cx, cy) = mid(&geom(&mut wp, 0));
    drag(&mut wp, (cx, cy), (cx + 30000, cy));
    assert_eq!(the_box(&wp, 0).hpos, HPos::Set(wp.ed_ref().doc.init.page_width - 2400));
    // a press and a release at the same place change nothing
    let els = wp.ed_ref().doc.els.clone();
    let (cx, cy) = mid(&geom(&mut wp, 0));
    drag(&mut wp, (cx, cy), (cx, cy));
    assert_eq!(wp.ed_ref().doc.els, els);
}

#[test]
fn gfxmouse_paragraph_box_dropped_above_goes_to_that_paragraph() {
    // the box stands before "Five"
    let mut els = text(BODY);
    let at = BODY.find("Five").unwrap();
    els.insert(at, gb(plain(BoxKind::Figure)));
    let mut wp = wp_with("page", els);
    let before = wp.ed_ref().doc.els.clone();
    let g = geom(&mut wp, at);
    let (cx, cy) = mid(&g);
    let lh = wp.ed_ref().layout.lines[0].height;
    let (dx, dy) = drag(&mut wp, (cx, cy), (cx, cy - 3 * lh));
    let now = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::GBox(_)))).unwrap();
    assert!(now < at, "the code went up: {now}");
    assert!(now == 0 || wp.ed_ref().doc.els[now - 1] == El::Code(Code::HRt), "to the start of a paragraph");
    assert_eq!(wp.ed_ref().doc.els.len(), before.len());
    assert_eq!(selected(&wp), Some(now));
    let n = geom(&mut wp, now);
    assert_eq!(n.x, g.x + dx);
    assert!((n.y - (g.y + dy)).abs() <= 220, "{} {}", n.y, g.y + dy);
    assert!(matches!(the_box(&wp, now).vpos, VPos::Set(v) if v >= 0));
    undo(&mut wp);
    assert_eq!(wp.ed_ref().doc.els, before);
}

#[test]
fn gfxmouse_move_page_fixed_and_character_boxes() {
    // a page box: from the edges of the page
    let b = GBox { anchor: Anchor::Page, vpos: VPos::Top, hpos: HPos::Left, ..plain(BoxKind::Figure) };
    let mut wp = wp_with("page", para_doc(b));
    let g = geom(&mut wp, 0);
    let (cx, cy) = mid(&g);
    let (dx, dy) = drag(&mut wp, (cx, cy), (cx + 1000, cy + 800));
    let b = the_box(&wp, 0);
    assert_eq!((b.anchor, b.x.fixed), (Anchor::Page, false));
    assert_eq!((b.hpos, b.vpos), (HPos::Set(g.x + dx), VPos::Set(g.y + dy - g.opts.outside[2])));
    let n = geom(&mut wp, 0);
    assert_eq!((n.x, n.y), (g.x + dx, g.y + dy));
    // a full page box keeps the size it had
    let b = GBox { anchor: Anchor::Page, vpos: VPos::Full, hpos: HPos::Full, ..plain(BoxKind::User) };
    let mut wp = wp_with("page", para_doc(b));
    let g = geom(&mut wp, 0);
    let (dx, _) = drag(&mut wp, (g.x + 500, g.y + 500), (g.x - 300, g.y + 500));
    let b = the_box(&wp, 0);
    assert_eq!((b.hpos, b.width, b.height), (HPos::Set(g.x + dx), g.w, g.h));
    assert!(matches!(b.vpos, VPos::Set(_)));
    // a box at a fixed place
    let mut b = GBox { anchor: Anchor::Page, vpos: VPos::Set(2000), hpos: HPos::Set(2000), ..plain(BoxKind::Figure) };
    b.x.fixed = true;
    let mut wp = wp_with("page", para_doc(b));
    let g = geom(&mut wp, 0);
    assert_eq!((g.x, g.y), (2000, 2000));
    let (dx, dy) = drag(&mut wp, (2500, 2500), (3700, 2100));
    let b = the_box(&wp, 0);
    assert_eq!((b.hpos, b.vpos, b.x.fixed, b.anchor), (HPos::Set(2000 + dx), VPos::Set(2000 + dy), true, Anchor::Page));
    drag(&mut wp, (2000 + dx + 100, 2000 + dy + 100), (-9000, -9000));
    assert_eq!((the_box(&wp, 0).hpos, the_box(&wp, 0).vpos), (HPos::Set(0), VPos::Set(0)));
    // a box at a character: picked, not moved, and the status line says so
    let mut els = text("Some words ");
    els.push(gb(GBox { anchor: Anchor::Char, vpos: VPos::Baseline, ..plain(BoxKind::User) }));
    els.extend(text(" and more.\n"));
    let mut wp = wp_with("page", els);
    let before = wp.ed_ref().doc.els.clone();
    let g = geom(&mut wp, 11);
    let (cx, cy) = mid(&g);
    drag(&mut wp, (cx, cy), (cx + 1500, cy + 900));
    assert_eq!(wp.ed_ref().doc.els, before);
    assert_eq!(selected(&wp), Some(11));
    assert!(wp.message.as_deref().unwrap_or("").contains("attached to a character"), "{:?}", wp.message);
    // … but it can be sized
    click(&mut wp, cx, cy);
    let (dx, _) = drag(&mut wp, (g.x + g.w, g.y + g.h / 2), (g.x + g.w + 600, g.y + g.h / 2));
    let b = the_box(&wp, 11);
    assert_eq!((b.width, b.anchor, b.hpos), (2400 + dx, Anchor::Char, HPos::Right));
}

#[test]
fn gfxmouse_resize_by_side_and_corner_handles() {
    // a picture, automatic height: 2400 wide, so 1200 high
    let mut wp = wp_with("page", para_doc(picture()));
    let before = wp.ed_ref().doc.els.clone();
    let g = geom(&mut wp, 0);
    assert_eq!((g.w, g.h, the_box(&wp, 0).auto), (2400, 1200, 1));
    click(&mut wp, mid(&g).0, mid(&g).1);
    // the left side: the width is set, the height still follows it; the
    // right edge stays where it was
    let (dx, _) = drag(&mut wp, (g.x, g.y + g.h / 2), (g.x - 600, g.y + g.h / 2 + 300));
    let b = the_box(&wp, 0);
    assert_eq!((b.width, b.auto, b.hpos), (2400 - dx, 1, HPos::Set(g.x + dx)));
    let n = geom(&mut wp, 0);
    assert_eq!((n.x + n.w, n.w, n.h), (g.x + g.w, 2400 - dx, (2400 - dx) / 2));
    undo(&mut wp);
    assert_eq!(wp.ed_ref().doc.els, before, "one step back");
    // a corner: both set, the proportions of the picture kept
    click(&mut wp, mid(&g).0, mid(&g).1);
    let (dx, _) = drag(&mut wp, (g.x, g.y + g.h), (g.x - 800, g.y + g.h + 100));
    let b = the_box(&wp, 0);
    assert_eq!((b.width, b.auto), (2400 - dx, 0));
    assert!((b.height - (2400 - dx) / 2).abs() <= 1, "{} {}", b.height, b.width);
    undo(&mut wp);
    // … with Shift: as the pointer goes
    set_shift(true);
    click(&mut wp, mid(&g).0, mid(&g).1);
    let (dx, dy) = drag(&mut wp, (g.x, g.y + g.h), (g.x - 800, g.y + g.h + 100));
    set_shift(false);
    let b = the_box(&wp, 0);
    assert_eq!((b.width, b.height, b.auto), (2400 - dx, 1200 + dy, 0));
    undo(&mut wp);
    assert_eq!(wp.ed_ref().doc.els, before);
    // the bottom side: the height is set, no longer automatic
    click(&mut wp, mid(&g).0, mid(&g).1);
    let (_, dy) = drag(&mut wp, (g.x + g.w / 2, g.y + g.h), (g.x + g.w / 2 + 500, g.y + g.h + 700));
    let b = the_box(&wp, 0);
    assert_eq!((b.width, b.height, b.auto, b.hpos), (2400, 1200 + dy, 0, HPos::Right));
    // the least size
    let n = geom(&mut wp, 0);
    click(&mut wp, mid(&n).0, mid(&n).1);
    drag(&mut wp, (n.x, n.y + n.h / 2), (n.x + 9000, n.y + n.h / 2));
    assert_eq!(the_box(&wp, 0).width, MIN);

    // a box without a picture: a corner changes both freely; a text box
    // of automatic height gets a set one
    let mut tb = GBox { width: 3000, ..GBox::new(BoxKind::Text) };
    tb.text = text("In the box.");
    let mut wp = wp_with("page", para_doc(tb));
    let g = geom(&mut wp, 0);
    assert_eq!(the_box(&wp, 0).auto, 1);
    click(&mut wp, mid(&g).0, mid(&g).1);
    let (dx, dy) = drag(&mut wp, (g.x, g.y + g.h), (g.x - 500, g.y + g.h + 900));
    let b = the_box(&wp, 0);
    assert_eq!((b.width, b.height, b.auto), (3000 - dx, g.h + dy, 0));
    // a page box by its top left corner: the place goes with it
    let b = GBox { anchor: Anchor::Page, vpos: VPos::Set(3000), hpos: HPos::Set(3000), ..plain(BoxKind::User) };
    let mut wp = wp_with("page", para_doc(b));
    let g = geom(&mut wp, 0);
    click(&mut wp, mid(&g).0, mid(&g).1);
    let (dx, dy) = drag(&mut wp, (g.x, g.y), (g.x - 400, g.y - 300));
    let b = the_box(&wp, 0);
    assert_eq!((b.hpos, b.width, b.height), (HPos::Set(3000 + dx), 2400 - dx, 1800 - dy));
    let n = geom(&mut wp, 0);
    assert_eq!((n.x, n.y, n.x + n.w, n.y + n.h), (g.x + dx, g.y + dy, g.x + g.w, g.y + g.h));
}

#[test]
fn gfxmouse_double_click_opens_the_box_editor() {
    let mut wp = wp_with("page", para_doc(plain(BoxKind::Figure)));
    let g = geom(&mut wp, 0);
    let (cx, cy) = mid(&g);
    click(&mut wp, cx, cy);
    ev(&mut wp, MouseKind::Double, 0, cx, cy);
    assert!(wp.has_screens());
    assert!(screen(&wp).contains("Definition: Figure"), "{}", screen(&wp));
    assert_eq!(selected(&wp), None);
    // … of 6.2 too
    let mut wp = wp_with("page", para_doc(plain(BoxKind::Figure)));
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    ev(&mut wp, MouseKind::Double, 0, cx, cy);
    assert!(wp.has_screens());
    crate::dlg::set(false);
}

#[test]
fn gfxmouse_del_deletes_the_box_and_undo_brings_it_back() {
    let mut wp = wp_with("page", para_doc(picture()));
    let before = wp.ed_ref().doc.els.clone();
    let g = geom(&mut wp, 0);
    click(&mut wp, mid(&g).0, mid(&g).1);
    wp.input(Input::Func(Func::Del));
    // asked for as for any code that is not seen
    let s = screen(&wp);
    assert!(s.contains("Delete [Fig Box:1"), "{s}");
    wp.input(Input::Char('n'));
    assert_eq!(wp.ed_ref().doc.els, before);
    assert_eq!(selected(&wp), None);
    click(&mut wp, mid(&g).0, mid(&g).1);
    wp.input(Input::Func(Func::Del));
    wp.input(Input::Char('y'));
    assert!(!wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::GBox(_)))));
    assert_eq!(wp.ed_ref().doc.els.len(), before.len() - 1);
    undo(&mut wp);
    assert_eq!(wp.ed_ref().doc.els, before);
    // with Reveal Codes on: at once
    wp.input(Input::Func(Func::RevealCodes));
    let g = geom(&mut wp, 0);
    click(&mut wp, mid(&g).0, mid(&g).1);
    assert_eq!(selected(&wp), Some(0));
    wp.input(Input::Func(Func::Del));
    assert!(!wp.has_screens());
    assert_eq!(wp.ed_ref().doc.els.len(), before.len() - 1);
    undo(&mut wp);
    assert_eq!(wp.ed_ref().doc.els, before);
}

#[test]
fn gfxmouse_click_outside_lets_go_and_places_the_cursor() {
    let mut wp = wp_with("page", para_doc(GBox { hpos: HPos::Right, ..plain(BoxKind::Figure) }));
    let g = geom(&mut wp, 0);
    click(&mut wp, mid(&g).0, mid(&g).1);
    assert_eq!(selected(&wp), Some(0));
    // in the text of the third line, left of the box
    let at = 1 + BODY.find("Three").unwrap() + 4;
    let p = pagemode::pos_of(&wp, at);
    click(&mut wp, p.x + 5, p.y + p.h / 2);
    assert_eq!(selected(&wp), None);
    assert!(wp.message.is_none());
    assert_eq!(wp.ed_ref().cursor, at);
    assert_eq!(wp.ed_ref().doc.els, para_doc(GBox { hpos: HPos::Right, ..plain(BoxKind::Figure) }));
    // a drag there blocks text as ever, it moves no box
    let q = pagemode::pos_of(&wp, at + 6);
    drag(&mut wp, (p.x + 5, p.y + p.h / 2), (q.x + 5, q.y + q.h / 2));
    assert_eq!(wp.ed_ref().block_range(), Some((at, at + 6)));
    assert_eq!(selected(&wp), None);
}

#[test]
fn gfxmouse_nothing_in_text_mode() {
    let mut wp = wp_with("text", para_doc(plain(BoxKind::Figure)));
    let before = wp.ed_ref().doc.els.clone();
    let s = screen(&wp);
    let row = s.lines().position(|l| l.contains("FIG 1")).expect("the outline of the box");
    let col = s.lines().nth(row).unwrap().find("FIG 1").unwrap();
    for kind in [MouseKind::Down, MouseKind::Drag, MouseKind::Up, MouseKind::Double] {
        show(&wp);
        assert!(!mouse(&mut wp, kind, col + 2, row + 1));
    }
    show(&wp);
    wp.mouse(MouseKind::Down, col + 2, row + 1);
    wp.mouse(MouseKind::Drag, col - 20, row + 3);
    wp.mouse(MouseKind::Up, col - 20, row + 3);
    assert!(!live());
    assert_eq!(wp.ed_ref().doc.els, before);
    // a box picked in Page Mode is let go when the screen becomes text
    let mut wp = wp_with("page", para_doc(plain(BoxKind::Figure)));
    let g = geom(&mut wp, 0);
    click(&mut wp, mid(&g).0, mid(&g).1);
    assert!(live());
    pagemode::view_text(&mut wp);
    show(&wp);
    wp.mouse(MouseKind::Down, 5, 5);
    assert!(!live());
}

#[test]
fn gfxmouse_works_in_graphics_mode() {
    let mut wp = wp_with("graphics", para_doc(plain(BoxKind::Figure)));
    let g = geom(&mut wp, 0);
    let (cx, cy) = mid(&g);
    click(&mut wp, cx, cy);
    assert_eq!((selected(&wp), wp.message.as_deref()), (Some(0), Some("Figure 1")));
    let (dx, dy) = drag(&mut wp, (cx, cy), (cx - 2000, cy + 400));
    let n = geom(&mut wp, 0);
    assert_eq!((n.x, n.y), (g.x + dx, g.y + dy));
    assert_eq!(the_box(&wp, 0).hpos, HPos::Set(g.x + dx));
}

#[test]
fn gfxmouse_handles_are_painted() {
    let mut wp = wp_with("page", para_doc(plain(BoxKind::User)));
    let g = geom(&mut wp, 0);
    let frame = |wp: &Wp| {
        let gr = show(wp);
        let mut buf = vec![0x12_3456u32; W * H];
        assert!(pagemode::paint(wp, &gr, &mut buf, W, H, (0, 0, W / wp.cols, H / wp.rows), true));
        buf
    };
    let px = |x: i32, y: i32| {
        let (px, py, ..) = pagemode::pixel_of_paper(0, x, y);
        py.round() as usize * W + px.round() as usize
    };
    let plain = frame(&wp);
    click(&mut wp, mid(&g).0, mid(&g).1);
    let picked = frame(&wp);
    for (_, hx, hy) in handles(&Obj { el: 0, page: 0, x: g.x, y: g.y, w: g.w, h: g.h, line: None }) {
        let k = px(hx, hy);
        assert_eq!((plain[k], picked[k]), (0xFF_FFFF, 0x00_0000), "handle at {hx},{hy}");
    }
    let changed = plain.iter().zip(&picked).filter(|(a, b)| a != b).count();
    assert!((8 * 40..=8 * 81).contains(&changed), "{changed}");
    // during a drag: the outline of the new place
    ev(&mut wp, MouseKind::Down, 0, mid(&g).0, mid(&g).1);
    ev(&mut wp, MouseKind::Drag, 0, mid(&g).0 - 3000, mid(&g).1 + 1000);
    let dragging = frame(&wp);
    assert!(dragging.iter().zip(&picked).filter(|(a, b)| a != b).count() > 200);
    ev(&mut wp, MouseKind::Up, 0, mid(&g).0 - 3000, mid(&g).1 + 1000);
    wp.input(Input::Func(Func::Cancel));
    assert_eq!(frame(&wp).iter().filter(|p| **p == 0).count(), plain.iter().filter(|p| **p == 0).count(), "no handles left");
}

#[test]
fn gfxmouse_graphics_lines_move_and_change_their_length() {
    let mut els = text("One one.\n");
    els.push(El::Code(Code::GLine(GLine::new(false, 0))));
    els.extend(text("\nThree.\n"));
    let at = 9;
    let mut wp = wp_with("page", els);
    let before = wp.ed_ref().doc.els.clone();
    let o = objects(wp.ed_ref()).into_iter().find(|o| o.line.is_some()).unwrap();
    let init = wp.ed_ref().doc.init.clone();
    assert_eq!((o.el, o.x, o.w, o.line), (at, init.left, init.page_width - init.left - init.right, Some(false)));
    // a click on it picks it
    click(&mut wp, o.x + 3000, o.y);
    assert_eq!((selected(&wp), wp.message.as_deref()), (Some(at), Some("Horizontal Line")));
    // the right end: shorter
    let (dx, _) = drag(&mut wp, (o.x + o.w, o.y), (o.x + o.w - 2000, o.y + 500));
    let El::Code(Code::GLine(l)) = wp.ed_ref().doc.els[at].clone() else { panic!() };
    assert_eq!((l.length, l.halign, l.x, l.valign), (o.w + dx, 4, o.x, 0));
    // dragged: both positions set
    let (mx, my) = drag(&mut wp, (o.x + 1000, o.y), (o.x + 1600, o.y + 1200));
    let El::Code(Code::GLine(l)) = wp.ed_ref().doc.els[at].clone() else { panic!() };
    assert_eq!((l.halign, l.valign, l.x, l.y, l.length), (4, 4, o.x + mx, o.y + my, o.w + dx));
    let n = objects(wp.ed_ref()).into_iter().find(|o| o.line.is_some()).unwrap();
    assert_eq!((n.x, n.y, n.w), (o.x + mx, o.y + my, o.w + dx));
    undo(&mut wp);
    undo(&mut wp);
    assert_eq!(wp.ed_ref().doc.els, before);
    // a vertical line
    let mut els = vec![El::Code(Code::GLine(GLine { halign: 3, x: 5000, valign: 4, y: 1500, ..GLine::new(true, 3000) }))];
    els.extend(text("Text.\n"));
    let mut wp = wp_with("page", els);
    let o = objects(wp.ed_ref())[0];
    assert_eq!((o.x, o.y, o.h, o.line), (5000, 1500, 3000, Some(true)));
    click(&mut wp, o.x, o.y + 1000);
    assert_eq!(wp.message.as_deref(), Some("Vertical Line"));
    let (_, dy) = drag(&mut wp, (o.x, o.y + o.h), (o.x + 300, o.y + o.h + 900));
    let El::Code(Code::GLine(l)) = wp.ed_ref().doc.els[0].clone() else { panic!() };
    assert_eq!((l.length, l.x, l.y), (3000 + dy, 5000, 1500));
    // a double click: its screen
    ev(&mut wp, MouseKind::Double, 0, o.x, o.y + 1000);
    assert!(wp.has_screens());
}
