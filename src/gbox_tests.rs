//! Tests of what 6.x adds to graphics boxes (gbox.rs, gboxui.rs): the
//! model and its compatibility, the layout of each text flow, drawing,
//! the screens, and the file forms.

use crate::doc::*;
use crate::gbox::*;
use crate::gfx::*;
use crate::keys::{Func, Input};
use crate::layout::{MonoMetrics, VRow};
use crate::linefill::{Deco, Fill, Pen, Shadow};
use crate::raster::Raster;
use crate::ui::Wp;

fn gb(d: &Document) -> Vec<GBox> {
    d.els.iter().filter_map(|e| if let El::Code(Code::GBox(b)) = e { Some((**b).clone()) } else { None }).collect()
}

/// A picture 40 × 40: a triangle with its point at the top, the rest
/// transparent.
fn triangle() -> Vec<u8> {
    let mut r = Raster::new(40, 40, 0);
    for y in 0..40 {
        let half = y / 2;
        for x in 20 - half..(20 + half + 1).min(40) {
            r.px[y * 40 + x] = 0xFF2040C0;
        }
    }
    crate::raster::to_png(&r).unwrap()
}

fn solid_png() -> Vec<u8> {
    crate::raster::to_png(&Raster::new(8, 8, 0xFF336699)).unwrap()
}

fn user_box(w: i32, h: i32) -> GBox {
    let mut b = GBox::new(BoxKind::User);
    (b.auto, b.width, b.height) = (0, w, h);
    b
}

fn text_doc(b: GBox) -> Document {
    let mut d = Document::from_text(&"word ".repeat(400));
    d.els.insert(0, El::Code(Code::GBox(Box::new(b))));
    d
}

fn strip_stream(bytes: &[u8]) -> Vec<u8> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut out);
        for i in 0..z.len() {
            let mut f = z.by_index(i).unwrap();
            let name = f.name().to_string();
            let mut data = Vec::new();
            std::io::Read::read_to_end(&mut f, &mut data).unwrap();
            if name == "wp51/stream.txt" {
                data = b"#HASH 0\n".to_vec();
            }
            w.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut w, &data).unwrap();
        }
        w.finish().unwrap();
    }
    out.into_inner()
}

fn rich_box() -> GBox {
    let mut b = GBox::new(BoxKind::Figure);
    b.set_image("tri.png", triangle());
    b.set_flow(Flow::Left);
    b.x.contour = true;
    b.x.hoff = 300;
    b.x.deco = Some(Deco { radius: 120, shadow: Shadow { dir: 1, width: 100, color: Some((0, 0, 200)) }, ..Deco::plain(2, 20) });
    b.x.style = "Side; bar=1%".into();
    b.x.cap = Some(CapOpts { side: 3, place: 2, align: 1, offset: -40, width: CapW::Pct(60), rot: 90, num: 2 });
    b.x.counter = 2;
    (b.x.ch, b.x.cv, b.x.stretch) = (1, 3, true);
    (b.img.bright, b.img.contrast, b.img.fill) = (25, -40, 1);
    b
}

// ---------------------------------------------------------------- model

#[test]
fn gbox_model_defaults_are_the_box_of_51() {
    for k in BoxKind::ALL {
        let b = GBox::new(k);
        assert!(b.x.is_plain());
        assert_eq!(b.flow(), Flow::Larger);
        assert_eq!(b.attach(), Attach::Para);
        assert_eq!((b.img.bright, b.img.contrast, b.img.fill), (0, 0, 0));
        // written exactly as before: 15 fields, 8 image numbers
        let s = to_stream(&Code::GBox(Box::new(b.clone()))).unwrap();
        assert_eq!(s.matches('|').count(), 15, "{s}");
        assert_eq!(s.rsplit('|').next().unwrap().split(',').count(), 8, "{s}");
        // the looks are the box options'
        let o = BoxOpts::default_for(k);
        let lk = look_in(&[], &b, &o);
        assert_eq!(lk.o, o);
        assert!(lk.deco.is_none() && !lk.button);
    }
    // wrap off is "through the box"
    let mut b = GBox::new(BoxKind::Figure);
    b.wrap = false;
    assert_eq!(b.flow(), Flow::Through);
    b.set_flow(Flow::Both);
    assert!(b.wrap && b.x.flow == Flow::Both);
    b.set_flow(Flow::Through);
    assert!(!b.wrap && b.x.is_plain());
    // a record of an old document reads as a plain box
    let old = "GBox|0|0||||||0|S0|R|3900|3900|1|1|0,0,100,100,0,0,0,0";
    let Some(Code::GBox(o)) = from_stream(&old.split('|').collect::<Vec<_>>()) else { panic!() };
    assert_eq!(*o, GBox { caption: vec![], ..GBox::new(BoxKind::Figure) });
}

#[test]
fn gbox_stream_round_trip_of_everything() {
    let mut d = Document::from_text("x\n");
    let mut fixed = user_box(1200, 1200);
    fixed.set_attach(Attach::Fixed, 3);
    fixed.x.voff = 0;
    d.els.push(El::Code(Code::GBox(Box::new(rich_box()))));
    d.els.push(El::Code(Code::GBox(Box::new(fixed))));
    let mut st = builtin(BUTTON).unwrap();
    st.name = "My | Style".into();
    st.cap = CapOpts { side: 2, rot: 270, width: CapW::Set(900), ..Default::default() };
    st.deco = Deco { fill: Fill::gray(30), ..Deco::plain(5, 0) };
    d.box_styles.push(st);
    d.box_styles.push(BoxStyle { name: "Plain".into(), ..builtin("Text Box").unwrap() });
    let d2 = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!(d.els, d2.els);
    assert_eq!(d.box_styles, d2.box_styles);
    let g = gb(&d2);
    assert_eq!((g[1].attach(), g[1].x.fixed_page, g[1].hpos, g[1].vpos), (Attach::Fixed, 3, HPos::Set(1200), VPos::Set(1200)));
}

#[test]
fn gbox_reveal_codes_show_the_new_settings_briefly() {
    let plain = GBox::new(BoxKind::Figure);
    assert_eq!(reveal(&Code::GBox(Box::new(plain))).unwrap(), "[Fig Box:#;;]");
    let mut b = GBox::new(BoxKind::User);
    b.x.style = BUTTON.into();
    b.set_flow(Flow::Both);
    b.x.contour = true;
    b.img.bright = 20;
    b.x.fixed = true;
    b.x.fixed_page = 2;
    let t = reveal(&Code::GBox(Box::new(b))).unwrap();
    assert_eq!(t, "[Usr Box:#;;;Style:Button;Fixed Pg 2;Flow:Both,Contour;Bright:20%]");
}

#[test]
fn gbox_attach_changes_positions() {
    let mut b = GBox::new(BoxKind::Figure);
    b.set_attach(Attach::Fixed, 4);
    assert_eq!((b.anchor, b.x.fixed, b.x.fixed_page), (Anchor::Page, true, 4));
    assert!(matches!((b.hpos, b.vpos), (HPos::Set(_), VPos::Set(_))));
    b.set_attach(Attach::Page, 1);
    assert_eq!((b.anchor, b.x.fixed, b.x.fixed_page, b.vpos), (Anchor::Page, false, 0, VPos::Top));
    b.set_attach(Attach::Char, 1);
    assert_eq!((b.anchor, b.vpos), (Anchor::Char, VPos::Baseline));
    b.set_attach(Attach::Para, 1);
    assert_eq!((b.anchor, b.vpos), (Anchor::Para, VPos::Set(0)));
}

// ---------------------------------------------------------------- layout

/// (left, right, y) of the lines of the first page beside the box.
fn beside(_d: &Document, l: &crate::layout::Layout) -> Vec<(i32, i32, i32)> {
    let g = &l.boxes[0];
    l.lines.iter().filter(|x| x.page == g.page && x.y + x.height > g.y && x.y < g.y + g.h && x.end > x.start).map(|x| (x.caret_of(x.start).1, x.right, x.y)).collect()
}

#[test]
fn gbox_layout_text_flow_sides() {
    let m = MonoMetrics;
    let mut b = user_box(2400, 1800);
    b.hpos = HPos::Center;
    let (lm, rm) = (1200, 8500 * 1200 / 1000 - 1200);
    // on the left side only
    b.set_flow(Flow::Left);
    let d = text_doc(b.clone());
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    let rows = beside(&d, &l);
    assert!(rows.len() >= 5, "{rows:?}");
    assert!(rows.iter().all(|(a, r, _)| *a == lm && *r <= g.x), "{rows:?} {g:?}");
    // on the right side only
    b.set_flow(Flow::Right);
    let d = text_doc(b.clone());
    let l = crate::layout::layout(&d, &m);
    let rows = beside(&d, &l);
    assert!(rows.len() >= 5 && rows.iter().all(|(a, r, _)| *a >= g.x + g.w && *r == rm), "{rows:?}");
    // on neither side: empty rows as high as the box, the text below
    b.set_flow(Flow::Neither);
    b.hpos = HPos::Right;
    let d = text_doc(b.clone());
    let l = crate::layout::layout(&d, &m);
    assert!(beside(&d, &l).is_empty());
    assert!(l.vrows.iter().filter(|v| matches!(v, VRow::Gap(_))).count() >= 5);
    // through the box: every line from margin to margin
    b.set_flow(Flow::Through);
    let d = text_doc(b.clone());
    let l = crate::layout::layout(&d, &m);
    let rows = beside(&d, &l);
    assert!(rows.len() >= 5 && rows.iter().all(|(a, r, _)| *a == lm && *r == rm), "{rows:?}");
    // on the larger side (5.1): a box at the right leaves the left
    b.set_flow(Flow::Larger);
    let d = text_doc(b.clone());
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    assert!(beside(&d, &l).iter().all(|(a, r, _)| *a == lm && *r <= g.x));
}

#[test]
fn gbox_layout_text_on_both_sides() {
    let m = MonoMetrics;
    let mut b = user_box(2400, 1800);
    b.hpos = HPos::Center;
    b.set_flow(Flow::Both);
    let d = text_doc(b);
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    // rows with two lines: one left of the box, one right of it, same y
    let two: Vec<&Vec<usize>> = l.vrows.iter().filter_map(|v| if let VRow::Lines(ls) = v { (ls.len() == 2).then_some(ls) } else { None }).collect();
    assert!(two.len() >= 5, "{}", two.len());
    for ls in &two {
        let (a, b) = (&l.lines[ls[0]], &l.lines[ls[1]]);
        assert_eq!((a.y, a.page), (b.y, b.page));
        assert!(a.right <= g.x && b.caret_of(b.start).1 >= g.x + g.w, "{} {} {:?}", a.right, b.caret_of(b.start).1, g);
        assert_eq!(a.end, b.start, "the text runs from the left part to the right part");
    }
    // below the box the lines are whole again and nothing is lost
    let last = l.lines.iter().rfind(|x| x.end > x.start).unwrap();
    assert_eq!(last.end, d.els.len());
    assert_eq!(last.caret_of(last.start).1, 1200);
    let n: usize = l.lines.iter().map(|x| x.end - x.start).sum();
    assert_eq!(n, d.els.len());
    // the pages draw every part
    let pages = crate::page::build_pages(&d, &l, &m);
    let words: usize = pages.iter().flat_map(|p| &p.runs).map(|r| r.text.iter().filter(|c| **c == 'w').count()).sum();
    assert_eq!(words, 400);
}

#[test]
fn gbox_layout_contour_follows_the_picture() {
    let m = MonoMetrics;
    let mut b = GBox::new(BoxKind::Figure);
    b.set_image("tri.png", triangle());
    b.caption.clear();
    (b.auto, b.width, b.height) = (0, 3600, 3600);
    b.hpos = HPos::Right;
    b.x.contour = true;
    b.set_flow(Flow::Left);
    let d = text_doc(b.clone());
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    // no lines and no fill around a contour box
    assert!(g.deco.is_some_and(|d| d.sides.iter().all(|p| p.is_none())) && g.opts.border == [0; 4]);
    let rows = beside(&d, &l);
    assert!(rows.len() >= 8, "{rows:?}");
    // near the point of the triangle the lines are long, at its foot short
    let (top, foot) = (rows[1].1, rows[rows.len() - 2].1);
    assert!(top > foot + 1200, "{rows:?}");
    assert!(rows.windows(2).all(|w| w[1].1 <= w[0].1 + 150), "ever shorter: {rows:?}");
    assert!(top > g.x && foot >= g.x - g.opts.outside[0] - 150, "{rows:?} {g:?}");
    // a picture without transparent parts: the rectangle
    let mut sq = b.clone();
    sq.set_image("sq.png", solid_png());
    (sq.auto, sq.width, sq.height) = (0, 3600, 3600);
    sq.caption.clear();
    sq.x.contour = true;
    let d = text_doc(sq);
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    assert!(beside(&d, &l).iter().all(|r| r.1 <= g.x));
    // the outline itself
    let r = crate::raster::decode(&triangle()).unwrap();
    let s = silhouette(&r, 4).unwrap();
    assert!(s[0].unwrap().1 - s[0].unwrap().0 < s[3].unwrap().1 - s[3].unwrap().0);
    assert!(silhouette(&Raster::new(4, 4, 0xFF000000), 4).is_none());
}

#[test]
fn gbox_layout_fixed_page_position_and_offsets() {
    let m = MonoMetrics;
    let mut b = user_box(2400, 1200);
    b.set_attach(Attach::Fixed, 2);
    (b.hpos, b.vpos) = (HPos::Set(3000), VPos::Set(4800));
    let mut d = Document::from_text(&"word ".repeat(1500));
    d.els.insert(40, El::Code(Code::GBox(Box::new(b))));
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    assert_eq!((g.page, g.x, g.y, g.fixed), (2, 3000, 4800, 2));
    // the text of page 2 goes around it, that of page 1 does not
    let hit = |p: u32| l.lines.iter().filter(|x| x.page == p && x.y + x.height > g.y && x.y < g.y + g.h && x.end > x.start).all(|x| x.right <= g.x || x.caret_of(x.start).1 >= g.x + g.w);
    assert!(hit(2));
    assert!(!hit(1));
    // more text before it: the box stays where it is
    let mut d2 = d.clone();
    for _ in 0..600 {
        d2.els.insert(0, El::Ch('x'));
        d2.els.insert(0, El::Ch(' '));
    }
    let l2 = crate::layout::layout(&d2, &m);
    assert_eq!((l2.boxes[0].page, l2.boxes[0].x, l2.boxes[0].y), (2, 3000, 4800));
    let pages = crate::page::build_pages(&d2, &l2, &m);
    assert!(pages.len() >= 2);
    // a fixed box without a page of its own: on the page of its code,
    // at the place set
    let mut b = user_box(1200, 1200);
    b.set_attach(Attach::Fixed, 0);
    (b.hpos, b.vpos) = (HPos::Set(600), VPos::Set(700));
    let d = text_doc(b);
    let l = crate::layout::layout(&d, &m);
    assert_eq!((l.boxes[0].page, l.boxes[0].x, l.boxes[0].y), (1, 600, 700));
    // offsets from a named position
    let mut b = user_box(1200, 1200);
    b.hpos = HPos::Left;
    b.x.hoff = 600;
    let d = text_doc(b.clone());
    assert_eq!(crate::layout::layout(&d, &m).boxes[0].x, 1200 + 600);
    b.set_attach(Attach::Page, 1);
    (b.hpos, b.vpos, b.x.hoff, b.x.voff) = (HPos::Right, VPos::Top, -300, 480);
    let d = text_doc(b);
    let g = crate::layout::layout(&d, &m).boxes[0].clone();
    assert_eq!((g.x, g.y), (10200 - 1200 - 1200 - 300, 1200 + 480 + g.opts.outside[2]));
}

// ---------------------------------------------------------------- looks

#[test]
fn gbox_border_of_its_own_and_styles() {
    let m = MonoMetrics;
    let mut b = user_box(2400, 1200);
    let deco = Deco { radius: 200, shadow: Shadow { dir: 1, width: 120, color: Some((200, 0, 0)) }, fill: Fill { fg: Some((0, 0, 255)), ..Fill::gray(100) }, inside: [50; 4], outside: [300; 4], ..Deco::plain(1, 0) };
    b.x.deco = Some(deco);
    let d = text_doc(b.clone());
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    assert_eq!((g.deco, g.opts.outside, g.opts.inside, g.opts.border), (Some(deco), [300; 4], [50; 4], [0; 4]));
    let pages = crate::page::build_pages(&d, &l, &m);
    // the shadow (red) lies outside the frame, the fill (blue) inside
    let has = |c: u32, inside: bool| pages[0].images.iter().any(|p| p.img.is_none() && p.color == c && (p.clip.0 >= g.x + g.w || p.clip.1 >= g.y + g.h) != inside);
    assert!(has(0xFFC80000, false), "{:?}", pages[0].images.iter().map(|p| (p.clip, p.color)).collect::<Vec<_>>());
    assert!(pages[0].images.iter().any(|p| p.color == 0xFF0000FF || p.img.as_ref().is_some_and(|r| r.px.contains(&0xFF0000FF))));
    // round corners: painted corner pieces
    assert!(pages[0].images.iter().any(|p| p.img.is_some()));

    // a style of the document: the box takes its looks from the style,
    // not from the [Usr Opt] code
    let mut d = text_doc(GBox { x: BoxX { style: "Sidebar".into(), ..Default::default() }, ..user_box(2400, 1200) });
    let mut o = BoxOpts::default_for(BoxKind::User);
    o.border = [6; 4];
    d.els.insert(0, El::Code(Code::BoxOpt(Box::new(o))));
    let st = BoxStyle { name: "Sidebar".into(), deco: Deco { outside: [111; 4], ..Deco::plain(2, 10) }, num1: 3, cap_style: "Side 1".into(), ..builtin("User Box").unwrap() };
    assert!(set_style(&mut d, st.clone()));
    assert!(!set_style(&mut d, BoxStyle { name: "Button".into(), ..st.clone() }), "built-in names are taken");
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    assert_eq!((g.deco, g.opts.outside, g.opts.border, g.num.as_str()), (Some(st.deco), [111; 4], [0; 4], "I"));
    // a box without a style still takes the [Usr Opt]
    let mut plain = d.clone();
    if let El::Code(Code::GBox(b)) = &mut plain.els[1] {
        b.x.style.clear();
    }
    let g = crate::layout::layout(&plain, &m).boxes[0].clone();
    assert_eq!((g.deco, g.opts.border), (None, [6; 4]));
    // a new box of the style; the style list
    let nb = new_from_style(&d, "sidebar").unwrap();
    assert_eq!((nb.kind, nb.x.style.as_str()), (BoxKind::User, "Sidebar"));
    assert_eq!(new_from_style(&d, "Table Box").unwrap(), GBox { caption: vec![], ..GBox::new(BoxKind::Table) });
    assert_eq!(style_names(&d), ["Figure", "Table Box", "Text Box", "User Box", "Equation", "Button", "Watermark Image", "Inline Equation", "Sidebar"]);
    // deleting the style: the boxes keep their looks as their own
    assert!(delete_style(&mut d, "SIDEBAR"));
    let b = gb(&d)[0].clone();
    assert_eq!((b.x.style.as_str(), b.x.deco), ("", Some(st.deco)));
    assert!(d.box_styles.is_empty());
}

#[test]
fn gbox_button_watermark_and_inline_equation() {
    let m = MonoMetrics;
    let mut b = new_from_style(&Document::new(), BUTTON).unwrap();
    assert_eq!((b.kind, b.anchor, b.contents, b.flow()), (BoxKind::User, Anchor::Char, Contents::Text, Flow::Through));
    b.text = "OK".chars().map(El::Ch).collect();
    let mut d = Document::from_text("Press  now");
    d.els.insert(6, El::Code(Code::GBox(Box::new(b))));
    let l = crate::layout::layout(&d, &m);
    let g = l.boxes[0].clone();
    assert!(g.button);
    let pages = crate::page::build_pages(&d, &l, &m);
    let solid = |c: u32| pages[0].images.iter().filter(|p| p.img.is_none() && p.color == c).map(|p| p.clip).collect::<Vec<_>>();
    // grey face, light at the top and left, dark at the bottom and right
    assert_eq!(solid(0xFFC0C0C0), [(g.x, g.y, g.w, g.h)]);
    let (light, dark) = (solid(0xFFFFFFFF), solid(0xFF808080));
    assert!(light.iter().any(|c| c.1 == g.y && c.2 == g.w) && light.iter().any(|c| c.0 == g.x && c.3 == g.h), "{light:?}");
    assert!(dark.iter().any(|c| c.1 + c.3 == g.y + g.h && c.2 == g.w) && dark.iter().any(|c| c.0 + c.2 == g.x + g.w && c.3 == g.h), "{dark:?}");
    // its text is inside
    assert!(pages[0].runs.iter().any(|r| r.text.iter().collect::<String>().contains("OK") && r.x >= g.x && r.x < g.x + g.w && r.y > g.y && r.y <= g.y + g.h));
    // watermark image: the whole page, behind the text, pale
    let mut w = new_from_style(&Document::new(), WATERMARK).unwrap();
    assert_eq!((w.anchor, w.vpos, w.hpos, w.flow()), (Anchor::Page, VPos::Full, HPos::Full, Flow::Through));
    w.data = Some(std::sync::Arc::new(solid_png()));
    let d = text_doc(w);
    let l = crate::layout::layout(&d, &m);
    assert!(l.boxes[0].wash);
    let pages = crate::page::build_pages(&d, &l, &m);
    let img = pages[0].images.iter().find_map(|p| p.img.clone()).unwrap();
    assert!(img.px.iter().all(|p| (p >> 16) & 255 > 180 && p & 255 > 200), "{:x}", img.px[0]);
    assert!(pages[0].runs.iter().any(|r| r.y > l.boxes[0].y && r.y < l.boxes[0].y + l.boxes[0].h), "text over the picture");
    // inline equation: in the line, no border
    let e = new_from_style(&Document::new(), INLINE_EQ).unwrap();
    assert_eq!((e.kind, e.anchor, e.contents), (BoxKind::Equation, Anchor::Char, Contents::Equation));
    assert!(look_in(&[], &e, &BoxOpts::default_for(BoxKind::Equation)).deco.is_some_and(|d| d.sides.iter().all(|p| p.is_none())));
}

#[test]
fn gbox_caption_options() {
    let m = MonoMetrics;
    let cap = |c: CapOpts| {
        let mut b = user_box(3000, 1500);
        b.caption = "Caption".chars().map(El::Ch).collect();
        b.hpos = HPos::Left;
        b.x.cap = Some(c);
        let d = text_doc(b);
        let l = crate::layout::layout(&d, &m);
        let pages = crate::page::build_pages(&d, &l, &m);
        (l.boxes[0].clone(), pages)
    };
    let run_of = |pages: &Vec<crate::page::Page>| pages[0].runs.iter().find(|r| r.text.iter().collect::<String>().starts_with("Caption")).map(|r| (r.x, r.y));
    // below (as ever), above
    let (g, pages) = cap(CapOpts::default());
    let (x, y) = run_of(&pages).unwrap();
    assert!(x == g.x && y > g.y + g.h && g.cap.ext[3] > 0 && g.cap_h == g.cap.ext[3]);
    let (g, pages) = cap(CapOpts { side: 1, ..Default::default() });
    assert!(run_of(&pages).unwrap().1 < g.y && g.cap.ext[2] > 0);
    // centred and at the right end of the side; an offset
    let (g, pages) = cap(CapOpts { align: 1, ..Default::default() });
    let x1 = run_of(&pages).unwrap().0;
    assert!(x1 > g.x + g.w / 3 && x1 < g.x + g.w / 2, "{x1} {g:?}");
    let (g, pages) = cap(CapOpts { align: 2, width: CapW::Pct(50), offset: -100, ..Default::default() });
    assert_eq!((g.cap.col, g.cap.rect.0), (1500, 1500 - 100));
    assert!(run_of(&pages).unwrap().0 > g.x + g.w / 2);
    // inside the border: within the frame; on the border: across its line
    let (g, pages) = cap(CapOpts { place: 1, ..Default::default() });
    let y = run_of(&pages).unwrap().1;
    assert!(y > g.y && y <= g.y + g.h && g.cap.ext == [0; 4] && g.cap.inset[3] > 0, "{y} {g:?}");
    let (g, _) = cap(CapOpts { place: 2, ..Default::default() });
    assert!(g.cap.rect.1 < g.h && g.cap.rect.1 + g.cap.rect.3 > g.h);
    // left of the box: the box moves in, the text keeps clear of both
    let (g, pages) = cap(CapOpts { side: 2, width: CapW::Set(1200), ..Default::default() });
    assert_eq!((g.cap.ext[0], g.x), (1200 + CAP_GAP, 1200 + 1200 + CAP_GAP));
    let (x, y) = run_of(&pages).unwrap();
    assert!(x == 1200 && y > g.y && y < g.y + g.h);
    assert_eq!(g.outer().0, 1200 - g.opts.outside[0]);
    // right of the box, at the bottom
    let (g, pages) = cap(CapOpts { side: 3, align: 2, ..Default::default() });
    let (x, y) = run_of(&pages).unwrap();
    assert!(x == g.x + g.w + CAP_GAP && y > g.y + g.h / 2, "{x} {y} {g:?}");
    // turned by 90 degrees: painted and placed as a turned picture
    let (g, pages) = cap(CapOpts { side: 2, rot: 90, ..Default::default() });
    assert!(run_of(&pages).is_none());
    let p = pages[0].images.iter().find(|p| p.rot == 90).expect("a turned caption");
    assert_eq!(p.clip, (g.x + g.cap.rect.0, g.y + g.cap.rect.1, g.cap.rect.2, g.cap.rect.3));
    assert!(g.cap.rect.2 < g.cap.rect.3, "upright: {:?}", g.cap.rect);
    // the numbering method of the caption
    let mut b = GBox::new(BoxKind::Figure);
    b.x.cap = Some(CapOpts { num: 2, ..Default::default() });
    let mut d = text_doc(b.clone());
    d.els.insert(0, El::Code(Code::GBox(Box::new(b.clone()))));
    assert_eq!(crate::layout::layout(&d, &m).boxes.iter().map(|g| g.num.clone()).collect::<Vec<_>>(), ["A", "B"]);
    // counting with the boxes of another kind
    let mut t = GBox::new(BoxKind::Text);
    t.x.counter = 1;
    d.els.push(El::Code(Code::GBox(Box::new(t))));
    d.els.push(El::Code(Code::GBox(Box::new(GBox::new(BoxKind::Text)))));
    assert_eq!(crate::layout::layout(&d, &m).boxes.iter().map(|g| g.num.clone()).collect::<Vec<_>>(), ["A", "B", "3", "1"]);
}

#[test]
fn gbox_content_options() {
    let m = MonoMetrics;
    let img_at = |f: &dyn Fn(&mut GBox)| {
        let mut b = GBox::new(BoxKind::User);
        b.set_image("s.png", solid_png());
        (b.auto, b.width, b.height) = (0, 3000, 1000);
        f(&mut b);
        let d = text_doc(b);
        let l = crate::layout::layout(&d, &m);
        let pages = crate::page::build_pages(&d, &l, &m);
        (l.boxes[0].clone(), pages[0].images.iter().find(|p| p.img.is_some()).unwrap().dst)
    };
    // a square picture in a wide box: in the middle, as high as the box
    let (g, dst) = img_at(&|_| {});
    assert_eq!(dst, (g.x + 1000, g.y, 1000, 1000));
    let (g, dst) = img_at(&|b| b.x.ch = 1);
    assert_eq!(dst.0, g.x);
    let (g, dst) = img_at(&|b| b.x.ch = 3);
    assert_eq!(dst.0, g.x + 2000);
    // stretched to the box
    let (g, dst) = img_at(&|b| b.x.stretch = true);
    assert_eq!(dst, (g.x, g.y, 3000, 1000));
    // a tall box: top, bottom
    let (g, dst) = img_at(&|b| (b.width, b.height, b.x.cv) = (1000, 3000, 1));
    assert_eq!(dst.1, g.y);
    let (g, dst) = img_at(&|b| (b.width, b.height, b.x.cv) = (1000, 3000, 3));
    assert_eq!(dst.1, g.y + 2000);
    // text at the bottom of its box
    let txt = |cv: u8| {
        let mut b = user_box(3000, 3000);
        b.contents = Contents::Text;
        b.text = "Inside".chars().map(El::Ch).collect();
        b.x.cv = cv;
        let d = text_doc(b);
        let l = crate::layout::layout(&d, &m);
        let pages = crate::page::build_pages(&d, &l, &m);
        let y = pages[0].runs.iter().find(|r| r.text.iter().collect::<String>().starts_with("Inside")).unwrap().y;
        y - l.boxes[0].y
    };
    assert!(txt(0) < 400 && txt(2) > 1300 && txt(2) < 1800 && txt(3) > 2600, "{} {} {}", txt(0), txt(2), txt(3));
}

#[test]
fn gbox_brightness_contrast_and_fill() {
    let im = |bright: i8, contrast: i8, fill: u8| ImgEdit { bright, contrast, fill, ..Default::default() };
    assert_eq!(adjust_px(0xFF406080, &im(0, 0, 0), false), 0xFF406080);
    assert_eq!(adjust_px(0xFF406080, &im(100, 0, 0), false), 0xFFFFFFFF);
    assert_eq!(adjust_px(0xFF406080, &im(-100, 0, 0), false), 0xFF000000);
    assert_eq!(adjust_px(0x80406080, &im(50, 0, 0), false), 0x809FAFBF);
    assert_eq!(adjust_px(0xFF406080, &im(0, -100, 0), false), 0xFF808080);
    let c = adjust_px(0xFF4060C0, &im(0, 50, 0), false);
    assert_eq!(c, 0xFF0040FF);
    // fill: white parts open, or everything but the outlines white
    assert_eq!(adjust_px(0xFFFFFFFF, &im(0, 0, 1), false) >> 24, 0);
    assert_eq!(adjust_px(0xFF406080, &im(0, 0, 1), false), 0xFF406080);
    assert_eq!(adjust_px(0xFFE0C040, &im(0, 0, 2), false), 0xFFFFFFFF);
    assert_eq!(adjust_px(0xFF101010, &im(0, 0, 2), false), 0xFF101010);
    // on the page: the picture placed is the adjusted one
    let m = MonoMetrics;
    let mut b = GBox::new(BoxKind::Figure);
    b.set_image("s.png", solid_png());
    b.img.bright = 50;
    let d = text_doc(b);
    let l = crate::layout::layout(&d, &m);
    let pages = crate::page::build_pages(&d, &l, &m);
    let img = pages[0].images.iter().find_map(|p| p.img.clone()).unwrap();
    assert_eq!(img.px[0], 0xFF99B2CC);
    // the levels as typed: percent, or the -1.0 to 1.0 of 6.x
    use crate::gboxui::parse_level;
    assert_eq!((parse_level("20", 0), parse_level("-35%", 0), parse_level("0.5", 0), parse_level("-1.0", 0), parse_level("x", 7), parse_level("900", 0)), (20, -35, 50, -100, 7, 100));
}

// ---------------------------------------------------------------- screens

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}
fn enter(wp: &mut Wp) {
    wp.input(Input::Func(Func::Enter));
}
fn shown(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(80).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

#[test]
fn gbox_definition_screen_extras() {
    crate::dlg::set(false);
    // hidden with the extras off: the screen of 5.1 and nothing more
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    wp.push(Box::new(crate::gfxui::DefScreen::new(GBox::new(BoxKind::Figure), None)));
    let t = shown(&wp);
    assert!(t.contains("Definition: Figure") && t.contains("8 - Wrap Text Around Box") && !t.contains("Text Flow") && !t.contains("Box Style"), "{t}");
    keys(&mut wp, "l");
    assert!(!shown(&wp).contains("Text Flows"));
    wp.input(Input::Func(Func::Cancel));
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    wp.push(Box::new(crate::gfxui::DefScreen::new(GBox::new(BoxKind::Figure), None)));
    let t = shown(&wp);
    for s in ["A - Attach To", "Paragraph", "L - Text Flow", "Larger Side", "B - Border/Fill", "N - Caption", "P - Content Pos", "Y - Box Style"] {
        assert!(t.contains(s), "{s}: {t}");
    }
    // L: text flow on the left side, contour
    keys(&mut wp, "l");
    assert!(shown(&wp).contains("Text Flow Around Box"), "{}", shown(&wp));
    keys(&mut wp, "122y");
    enter(&mut wp);
    assert!(shown(&wp).contains("Left Side, Contour"), "{}", shown(&wp));
    // A: fixed page position
    keys(&mut wp, "a11");
    enter(&mut wp);
    assert!(shown(&wp).contains("Fixed Page Position"), "{}", shown(&wp));
    // P: content at the right, stretched
    keys(&mut wp, "p143n");
    enter(&mut wp);
    assert!(shown(&wp).contains("Right/-, stretched"), "{}", shown(&wp));
    // N: caption above, turned
    keys(&mut wp, "n1263");
    enter(&mut wp);
    assert!(shown(&wp).contains("Above, Outside, 180°"), "{}", shown(&wp));
    // Y: based on the Button style
    keys(&mut wp, "y16");
    enter(&mut wp);
    assert!(shown(&wp).contains("Definition: Button"), "{}", shown(&wp));
    // F7: the box goes into the document
    wp.input(Input::Func(Func::Exit));
    assert!(!wp.has_screens());
    let b = gb(&wp.ed_ref().doc)[0].clone();
    assert_eq!((b.flow(), b.x.contour, b.attach(), b.x.fixed_page, b.x.ch, b.x.stretch, b.x.style.as_str(), b.kind), (Flow::Left, true, Attach::Fixed, 1, 3, true, "Button", BoxKind::User));
    assert_eq!(b.x.cap, None, "basing a box on a style takes the style's caption options");
    // opening the editor at an element index
    let idx = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::GBox(_)))).unwrap();
    assert!(crate::gboxui::edit_box_at(&mut wp, idx));
    assert!(shown(&wp).contains("Definition: Button"));
    keys(&mut wp, "l16");
    enter(&mut wp);
    wp.input(Input::Func(Func::Exit));
    let g = gb(&wp.ed_ref().doc);
    assert_eq!((g.len(), g[0].flow()), (1, Flow::Through));
    assert!(!crate::gboxui::edit_box_at(&mut wp, 9999));
}

#[test]
fn gbox_screens_in_both_interfaces() {
    use std::cell::RefCell;
    use std::rc::Rc;
    for box62 in [false, true] {
        crate::dlg::set(box62);
        let mut wp = Wp::new(80, 25);
        let got: Rc<RefCell<Option<GBox>>> = Default::default();
        let g2 = got.clone();
        let done: crate::linefill::Done<GBox> = Rc::new(move |_, b| *g2.borrow_mut() = Some(b));
        let b = GBox::new(BoxKind::Figure);
        // caption options
        let s = crate::gboxui::caption_screen(&wp, &b, None, done.clone());
        wp.push(s);
        let t = shown(&wp);
        assert!(t.contains("Caption Options") && t.contains("Below Box") && t.contains("Outside of Border") && t.contains("Auto"), "{t}");
        keys(&mut wp, "14");
        keys(&mut wp, "550%");
        enter(&mut wp);
        keys(&mut wp, "82");
        enter(&mut wp);
        assert!(!wp.has_screens());
        let nb = got.borrow_mut().take().unwrap();
        assert_eq!((nb.x.cap, nb.x.counter), (Some(CapOpts { side: 3, width: CapW::Pct(50), ..Default::default() }), 1));
        // size
        let s = crate::gboxui::size_screen(&wp, &b, done.clone());
        wp.push(s);
        keys(&mut wp, "12\"");
        enter(&mut wp);
        keys(&mut wp, "21.5\"");
        enter(&mut wp);
        enter(&mut wp);
        let nb = got.borrow_mut().take().unwrap();
        assert_eq!((nb.width, nb.height, nb.auto), (2400, 1800, 0));
        // image values
        let s = crate::gboxui::image_screen(&wp, &b, done.clone());
        wp.push(s);
        keys(&mut wp, "130");
        enter(&mut wp);
        keys(&mut wp, "2-0.5");
        enter(&mut wp);
        keys(&mut wp, "32");
        enter(&mut wp);
        let nb = got.borrow_mut().take().unwrap();
        assert_eq!((nb.img.bright, nb.img.contrast, nb.img.fill), (30, -50, 1));
        // Cancel hands nothing on
        let s = crate::gboxui::flow_screen(&wp, &b, done.clone());
        wp.push(s);
        keys(&mut wp, "13");
        wp.input(Input::Func(Func::Cancel));
        assert!(!wp.has_screens() && got.borrow().is_none());
        // a style of the document: create, then a box based on it
        let s = crate::gboxui::styles_screen(&wp, "Figure", None);
        wp.push(s);
        keys(&mut wp, "21Margin Note");
        enter(&mut wp);
        keys(&mut wp, "f3");
        enter(&mut wp);
        assert_eq!(wp.ed_ref().doc.box_styles.len(), 1, "{}", shown(&wp));
        let st = wp.ed_ref().doc.box_styles[0].clone();
        assert_eq!((st.name.as_str(), st.flow, st.kind), ("Margin Note", Flow::Right, BoxKind::Figure));
        wp.input(Input::Func(Func::Cancel));
        crate::dlg::set(false);
        assert!(!wp.has_screens(), "{}", shown(&wp));
        // delete it again
        crate::gboxui::remove_style(&mut wp, "Margin Note");
        assert!(wp.ed_ref().doc.box_styles.is_empty());
    }
    crate::dlg::set(false);
}

/// Alt-F9, 8 Box Styles, 1, Button: the Definition screen of a new
/// button box; its text is typed in the box editor; F7 puts it in the
/// document and nothing stays open.
#[test]
fn gbox_new_box_from_the_styles_menu() {
    crate::dlg::set(false);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(Func::Graphics));
    let t = shown(&wp);
    assert!(t.contains("7 Borders; 8 Box Styles"), "{t}");
    keys(&mut wp, "81");
    assert!(shown(&wp).contains("6. Button") && shown(&wp).contains("8. Inline Equation"), "{}", shown(&wp));
    keys(&mut wp, "6");
    assert!(shown(&wp).contains("Definition: Button"), "{}", shown(&wp));
    keys(&mut wp, "9Go");
    wp.input(Input::Func(Func::Exit));
    assert!(shown(&wp).contains("Definition: Button"), "{}", shown(&wp));
    wp.input(Input::Func(Func::Exit));
    assert!(!wp.has_screens(), "{}", shown(&wp));
    let b = gb(&wp.ed_ref().doc)[0].clone();
    assert_eq!((b.x.style.as_str(), crate::fmt_build::plain(&b.text).trim().to_string(), b.anchor), (BUTTON, "Go".to_string(), Anchor::Char));
    // hidden with the extras: the menu of 5.1
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(Func::Graphics));
    let t = shown(&wp);
    assert!(t.contains("6 Equation: 0") && !t.contains("Box Styles") && !t.contains("Borders"), "{t}");
    crate::dlg::set_extras(true);
}

#[test]
fn gbox_image_editor_extras() {
    crate::dlg::set(false);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    let mut b = GBox::new(BoxKind::Figure);
    b.set_image("s.png", solid_png());
    wp.push(Box::new(crate::gfxui::DefScreen::new(b, None)));
    keys(&mut wp, "9");
    assert!(shown(&wp).contains("6 Bright; 7 Contrast; 8 Fill: 0"), "{}", shown(&wp));
    // period: brighter by the step (10); < more contrast; 8 fill
    keys(&mut wp, "..<");
    // the figures stand on the line above: 8 Fill stays whole
    let s = shown(&wp);
    let l: Vec<&str> = s.lines().collect();
    assert!(l[24].ends_with("8 Fill: 0") && l[23].trim_end().ends_with("20/10 (10%)"), "{s}");
    keys(&mut wp, "82");
    keys(&mut wp, "7-30");
    enter(&mut wp);
    wp.input(Input::Func(Func::Exit));
    wp.input(Input::Func(Func::Exit));
    let b = gb(&wp.ed_ref().doc)[0].clone();
    assert_eq!((b.img.bright, b.img.contrast, b.img.fill), (20, -30, 1));
}

// ---------------------------------------------------------------- files

#[test]
fn gbox_docx_round_trip() {
    let mut d = Document::from_text("Before\nAfter");
    let mut a = rich_box();
    a.x.style = "Sidebar".into();
    d.box_styles.push(BoxStyle { name: "Sidebar".into(), ..builtin("Figure").unwrap() });
    let mut fixed = GBox::new(BoxKind::Figure);
    fixed.set_image("s.png", solid_png());
    fixed.caption.clear();
    fixed.set_attach(Attach::Fixed, 1);
    (fixed.hpos, fixed.vpos) = (HPos::Set(2400), VPos::Set(3600));
    fixed.set_flow(Flow::Neither);
    fixed.img.bright = 30;
    fixed.img.contrast = -20;
    let mut both = GBox::new(BoxKind::Figure);
    both.set_image("t.png", triangle());
    both.caption.clear();
    both.set_flow(Flow::Both);
    both.x.contour = true;
    let mut txt = GBox::new(BoxKind::Text);
    txt.text = "Boxed".chars().map(El::Ch).collect();
    txt.set_flow(Flow::Right);
    txt.hpos = HPos::Left;
    txt.x.deco = Some(Deco { radius: 150, shadow: Shadow { dir: 1, width: 100, color: None }, fill: Fill { fg: Some((255, 255, 0)), ..Fill::gray(100) }, ..Deco::plain(1, 0) });
    let button = GBox { text: "Go".chars().map(El::Ch).collect(), ..new_from_style(&d, BUTTON).unwrap() };
    for b in [a, fixed, both, txt, button] {
        d.els.push(El::Code(Code::GBox(Box::new(b))));
    }
    let bytes = crate::docx::write_docx(&d).unwrap();
    // exact through the project's own part
    let d2 = crate::docx::read_docx(&bytes).unwrap();
    assert_eq!(d.els, d2.els);
    assert_eq!(d.box_styles, d2.box_styles);
    // Word's own forms are written …
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    let mut x = String::new();
    std::io::Read::read_to_string(&mut z.by_name("word/document.xml").unwrap(), &mut x).unwrap();
    for s in ["<wp:wrapTight wrapText=\"left\">", "<wp:wrapPolygon", "<wp:wrapTopAndBottom/>", "<wp:wrapTight wrapText=\"bothSides\">", "<wp:wrapSquare wrapText=\"right\"/>", "<a:lum bright=\"30000\" contrast=\"-20000\"/>", "prst=\"roundRect\"", "<a:outerShdw", "FFFF00", "prst=\"bevel\"", "relativeFrom=\"page\"><wp:posOffset>1828800<"] {
        assert!(x.contains(s), "{s}\n{x}");
    }
    // … and read back from a file that has only them
    let d3 = crate::docx::read_docx(&strip_stream(&bytes)).unwrap();
    let g = gb(&d3);
    assert_eq!(g.len(), 5, "{:?}", g.iter().map(|b| b.kind).collect::<Vec<_>>());
    assert_eq!((g[0].flow(), g[0].x.contour, g[0].img.bright, g[0].img.contrast), (Flow::Left, true, 25, -40));
    assert!(g[0].x.deco.is_some_and(|d| d.radius > 0 && d.shadow.dir == 1 && d.shadow.color == Some((0, 0, 200))), "{:?}", g[0].x.deco);
    assert_eq!((g[1].attach(), g[1].hpos, g[1].vpos, g[1].flow(), g[1].img.bright, g[1].img.contrast), (Attach::Fixed, HPos::Set(2400), VPos::Set(3600), Flow::Neither, 30, -20));
    assert_eq!((g[2].flow(), g[2].x.contour, g[2].x.deco), (Flow::Both, true, None));
    assert_eq!((g[3].kind, g[3].flow()), (BoxKind::Text, Flow::Right));
    let dk = g[3].x.deco.unwrap();
    assert!(dk.radius > 100 && dk.shadow.dir == 1 && dk.fill.fg == Some((255, 255, 0)), "{dk:?}");
    assert_eq!((g[4].x.style.as_str(), g[4].kind), (BUTTON, BoxKind::User));
    // a plain picture of Word keeps being a plain Figure
    let mut p = Document::from_text("x");
    let mut f = GBox::new(BoxKind::Figure);
    f.set_image("s.png", solid_png());
    f.caption.clear();
    p.els.push(El::Code(Code::GBox(Box::new(f))));
    let g = gb(&crate::docx::read_docx(&strip_stream(&crate::docx::write_docx(&p).unwrap())).unwrap());
    assert!(g[0].x.is_plain() && g[0].wrap, "{:?}", g[0].x);
    let _ = Pen::OFF;
}

/// Files made with the real WordPerfect 6.2 (the Create Graphics Box
/// dialog): each text flow, contour, the four attachments, the Button
/// and Inline Equation styles; content options; caption options.
#[test]
fn gbox_wp6_reads_real_62_files() {
    let rd = |name: &str| gb(&crate::fmt_wp6::read(&std::fs::read(format!("tests/data/formats/{name}")).unwrap()).unwrap());
    let g = rd("wp62_box_flow.wpd");
    assert_eq!(g.len(), 13);
    let flows: Vec<(Flow, bool)> = g[..7].iter().map(|b| (b.flow(), b.x.contour)).collect();
    assert_eq!(flows, [(Flow::Larger, false), (Flow::Left, false), (Flow::Right, false), (Flow::Both, false), (Flow::Neither, false), (Flow::Through, false), (Flow::Larger, true)]);
    assert!(g[..7].iter().all(|b| b.attach() == Attach::Page && b.kind == BoxKind::Figure && b.x.style.is_empty()));
    assert_eq!((g[7].attach(), g[7].hpos, g[7].vpos), (Attach::Fixed, HPos::Set(0), VPos::Set(0)));
    assert_eq!((g[8].attach(), g[9].attach()), (Attach::Para, Attach::Char));
    assert_eq!((g[10].x.style.as_str(), g[10].kind, g[10].anchor), (BUTTON, BoxKind::User, Anchor::Char));
    assert_eq!((g[11].x.style.as_str(), g[11].kind, g[11].anchor, g[12].x.style.as_str()), (INLINE_EQ, BoxKind::Equation, Anchor::Char, INLINE_EQ));
    // content options: left, top, picture not kept in proportion
    let g = rd("wp62_box_opts.wpd");
    assert_eq!(g.len(), 3);
    assert_eq!((g[1].x.ch, g[1].x.cv, g[1].x.stretch), (1, 1, true));
    assert_eq!((g[0].x.ch, g[0].x.cv, g[0].x.stretch), (0, 0, false));
    // caption options: top, inside, right, 90 degrees; 50 % wide
    assert_eq!(g[0].x.cap, Some(CapOpts { side: 1, place: 1, align: 2, rot: 90, ..Default::default() }));
    assert_eq!(g[2].x.cap, Some(CapOpts { width: CapW::Pct(50), ..Default::default() }));
    // 90 and 180 degrees, a set width of 1", an offset of 0.5"
    let g = rd("wp62_box_caption.wpd");
    let caps: Vec<CapOpts> = g.iter().map(|b| b.x.cap.unwrap()).collect();
    assert_eq!(caps[0], CapOpts { rot: 90, ..Default::default() });
    assert_eq!(caps[1], CapOpts { rot: 180, ..Default::default() });
    assert_eq!(caps[2], CapOpts { width: CapW::Set(1200), ..Default::default() });
    assert_eq!(caps[3], CapOpts { offset: 600, ..Default::default() });
}

#[test]
fn gbox_wp6_write_and_read_back() {
    let mut d = Document::from_text("Text\n");
    let mk = |f: &dyn Fn(&mut GBox)| {
        let mut b = user_box(2400, 1800);
        f(&mut b);
        El::Code(Code::GBox(Box::new(b)))
    };
    for f in [Flow::Left, Flow::Right, Flow::Both, Flow::Neither, Flow::Through] {
        d.els.push(mk(&|b| b.set_flow(f)));
    }
    d.els.push(mk(&|b| {
        b.set_flow(Flow::Left);
        b.x.contour = true;
    }));
    d.els.push(mk(&|b| {
        b.set_attach(Attach::Fixed, 0);
        (b.hpos, b.vpos) = (HPos::Set(2400), VPos::Set(3600));
    }));
    d.els.push(mk(&|b| (b.x.ch, b.x.cv, b.x.stretch) = (3, 2, true)));
    d.els.push(mk(&|b| {
        b.caption = "Cap".chars().map(El::Ch).collect();
        b.x.cap = Some(CapOpts { side: 3, place: 2, align: 1, offset: 300, width: CapW::Set(1500), rot: 270, num: 0 });
    }));
    d.els.push(mk(&|b| b.x.cap = Some(CapOpts { side: 1, width: CapW::Pct(50), ..Default::default() })));
    let mut button = new_from_style(&d, BUTTON).unwrap();
    button.text = "Go".chars().map(El::Ch).collect();
    d.els.push(El::Code(Code::GBox(Box::new(button))));
    d.els.push(El::Code(Code::GBox(Box::new(GBox { equation: "x over y".into(), ..new_from_style(&d, INLINE_EQ).unwrap() }))));
    d.els.push(El::Code(Code::GBox(Box::new(GBox { contents: Contents::Empty, ..new_from_style(&d, WATERMARK).unwrap() }))));
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    // (for opening it in the real 6.2: in the temp folder, never in the
    // project, where another test compares the files)
    let _ = std::fs::write(std::env::temp_dir().join("bsw51_G3BW.WPD"), &bytes);
    let want = gb(&d);
    let got = gb(&crate::fmt_wp6::read(&bytes).unwrap());
    assert_eq!(got.len(), want.len());
    for (k, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!((g.flow(), g.x.contour, g.attach(), g.x.ch, g.x.cv, g.x.stretch, &g.x.style, g.x.cap), (w.flow(), w.x.contour, w.attach(), w.x.ch, w.x.cv, w.x.stretch, &w.x.style, w.x.cap), "box {k}");
        assert_eq!((g.kind, g.anchor), (w.kind, w.anchor), "box {k}");
    }
    assert_eq!((got[6].hpos, got[6].vpos), (HPos::Set(2400), VPos::Set(3600)));
    // what a 6.x file does not take is reported
    let mut d = Document::from_text("x");
    let mut b = rich_box();
    b.x.cap = None;
    d.els.push(El::Code(Code::GBox(Box::new(b))));
    let (_, lost) = crate::fmt_wp6w::report(&d);
    for s in ["box styles of the document", "borders and fills of single boxes", "the counter and the position offsets", "brightness, contrast and fill"] {
        assert!(lost.iter().any(|l| l.contains(s)), "{s}: {lost:?}");
    }
}

#[test]
fn gbox_wp5_reports_what_51_cannot_keep() {
    let mut d = Document::from_text("x");
    d.els.push(El::Code(Code::GBox(Box::new(rich_box()))));
    let mut f = user_box(1200, 1200);
    f.set_attach(Attach::Fixed, 2);
    d.els.push(El::Code(Code::GBox(Box::new(f))));
    let (bytes, lost) = crate::wp5w::report(&d);
    for s in ["text flow around a box", "fixed page position", "box styles and borders", "caption options, content options", "brightness, contrast and fill"] {
        assert!(lost.iter().any(|l| l.contains(s)), "{s}: {lost:?}");
    }
    // the boxes themselves are kept, with nothing of 6.x
    let g = gb(&crate::wp5::read(&bytes).unwrap());
    assert_eq!(g.len(), 2);
    // (the text on the left of the first one is kept, `wp5::gbox`)
    assert_eq!((g[0].x.flow, g[1].x.flow), (Flow::Left, Flow::Larger));
    assert!(g.iter().all(|b| BoxX { flow: Flow::Larger, ..b.x.clone() }.is_plain()));
    assert_eq!((g[1].anchor, g[1].hpos, g[1].vpos), (Anchor::Page, HPos::Set(1200), VPos::Set(1200)));
    // a plain document loses nothing
    let mut p = Document::from_text("x");
    p.els.push(El::Code(Code::GBox(Box::new(user_box(1200, 1200)))));
    assert!(crate::wp5w::report(&p).1.is_empty());
}


// ---------------------------------------------------- user boxes as rules

/// PRINTER.TST: a user box of numbers at one margin and an empty user
/// box with lines left and right at another, both at the top of one
/// paragraph, make numbered and ruled paper.
fn ruled_paper() -> Document {
    let mut d = Document::from_text("");
    d.els.clear();
    let mut nums = GBox::new(BoxKind::User);
    nums.contents = Contents::Text;
    nums.hpos = HPos::Left;
    nums.wrap = false;
    nums.width = 8200;
    for k in 1..=8 {
        nums.text.extend([El::Code(Code::HRt), El::Ch(char::from(b'0' + k))]);
        if k < 8 {
            nums.text.push(El::Code(Code::HRt));
        }
    }
    let mut frame = GBox::new(BoxKind::User);
    frame.contents = Contents::Text;
    frame.hpos = HPos::Left;
    frame.wrap = false;
    (frame.width, frame.height) = (8460, 3468);
    let mut o = BoxOpts::default_for(BoxKind::User);
    o.border = [2, 1, 0, 0];
    o.outside = [0; 4];
    o.inside = [0; 4];
    d.els.extend([
        El::Code(Code::LRMargin { left: 600, right: 1200 }),
        El::Code(Code::GBox(Box::new(nums))),
        El::Code(Code::LRMargin { left: 840, right: 900 }),
        El::Code(Code::BoxOpt(Box::new(o))),
        El::Code(Code::GBox(Box::new(frame))),
        El::Code(Code::HRt),
        El::Code(Code::LRMargin { left: 1200, right: 1200 }),
    ]);
    d.els.extend("You can create ruled and numbered paper.".chars().map(El::Ch));
    d
}

#[test]
fn user_boxes_at_the_margins_of_their_own_codes() {
    let d = ruled_paper();
    let l = crate::layout::layout(&d, &MonoMetrics);
    assert_eq!(l.boxes.len(), 2);
    let (nums, frame) = (&l.boxes[0], &l.boxes[1]);
    // each box at the left margin of the [L/R Mar] before it
    assert_eq!((nums.x, frame.x), (600, 840));
    // the empty one keeps its height (it was a stub of 0.2")
    assert_eq!((frame.w, frame.h), (8460, 3468));
    // the numbers: one double spaced line each
    assert_eq!(nums.h, 16 * 200);
    // both at the top of the paragraph (the space outside a border does
    // not move a box down), on the first page
    assert_eq!((nums.page, frame.page), (1, 1));
    assert_eq!(nums.y, frame.y);
    // on paper: the eight numbers inside the box, the lines the full
    // height of the frame (double at the left, single at the right)
    let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
    let numbers: Vec<_> = pages[0].runs.iter().filter(|r| r.text.len() == 1 && r.text[0].is_ascii_digit()).collect();
    assert_eq!(numbers.len(), 8);
    assert!(numbers.iter().all(|r| r.x == 600 && r.y > nums.y && r.y <= nums.y + nums.h));
    let tall: Vec<_> = pages[0].rules.iter().filter(|r| r.3 == 3468 && r.1 == frame.y).collect();
    assert_eq!(tall.len(), 3, "{:?}", pages[0].rules);
    assert!(tall.iter().filter(|r| r.0 < 1000).count() == 2 && tall.iter().any(|r| r.0 > 9000));
}

/// A box after a table is not pushed to the next page for lines the
/// cells of one row have side by side.
#[test]
fn a_box_after_a_tall_table_row_stays_on_the_page() {
    let mut d = Document::from_text("");
    d.els.clear();
    d.els.push(El::Code(Code::TblDef { cols: vec![1950; 4] }));
    d.els.push(El::Code(Code::Row));
    for _ in 0..4 {
        d.els.push(El::Code(Code::Cell));
        for k in 0..12 {
            if k > 0 {
                d.els.push(El::Code(Code::HRt));
            }
            d.els.push(El::Ch('x'));
        }
    }
    d.els.push(El::Code(Code::TblOff));
    d.els.push(El::Code(Code::GBox(Box::new(user_box(3000, 4800)))));
    d.els.extend("After the table.".chars().map(El::Ch));
    let l = crate::layout::layout(&d, &MonoMetrics);
    // 12 lines of the row: 2.4", the box 4" below them fits on page 1
    assert_eq!(l.boxes.len(), 1);
    assert_eq!(l.boxes[0].page, 1, "{:?}", l.boxes[0]);
}
