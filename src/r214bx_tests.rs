//! Round 2.0.14, helper BX (issue 73): graphics boxes on the text screen
//! and the factory colours of the text attributes, as measured on real 5.1
//! and 6.2 with documents of our own (Courier 10 cpi, margins of 1").

use crate::doc::{Attr, AttrSet, Code, Document, El};
use crate::gbox::Flow;
use crate::gfx::{Anchor, BoxKind, GBox, HPos, VPos};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::layout::{MonoMetrics, VRow};
use crate::ui::{attr_byte, Theme, Wp};

/// A figure of 5.1 with nothing in it.
fn fig(w: i32, h: i32, hpos: HPos) -> GBox {
    let mut b = GBox::new(BoxKind::Figure);
    (b.width, b.height, b.auto, b.hpos) = (w, h, 0, hpos);
    (b.x.flow, b.x.out) = (Flow::Left, true);
    b
}

fn page(mut b: GBox, v: VPos) -> GBox {
    (b.anchor, b.vpos) = (Anchor::Page, v);
    b
}

/// The box, then a paragraph of `n` words of four letters (a001 a002 …).
fn doc(b: GBox, n: usize) -> Document {
    let mut d = Document::new();
    d.els = vec![El::Code(Code::GBox(Box::new(b)))];
    let t: Vec<String> = (1..=n).map(|k| format!("a{k:03}")).collect();
    d.els.extend(t.join(" ").chars().map(El::Ch));
    d
}

/// The document on the text screen, the left margin in column 0.
fn screen(d: Document) -> Vec<String> {
    let mut wp = Wp::new(120, 30);
    wp.settings.colors = "wp".into();
    wp.apply_doc_theme();
    let n = d.els.len();
    wp.ed().doc = d;
    wp.ed().cursor = n;
    wp.ed().relayout();
    wp.after_edit();
    let left = (1200 / 120 - wp.ed_ref().left_col) as usize;
    let mut g = Grid::new(120, 30, wp.theme.normal);
    wp.draw(&mut g);
    let rows: Vec<String> = g.cells.chunks(120).map(|r| r[left..].iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect();
    let top = rows.iter().position(|l| l.contains("a001") || l.contains('┌')).unwrap();
    rows[top..].to_vec()
}

/// The rows with a part of the outline: (row, first column, last column).
fn outline(s: &[String]) -> Vec<(usize, usize, usize)> {
    let part = |c: char| "┌┐└┘│▼".contains(c);
    s.iter().enumerate().filter_map(|(r, l)| Some((r, l.chars().position(part)?, l.chars().collect::<Vec<_>>().iter().rposition(|&c| part(c))?))).collect()
}

#[test]
fn a_box_on_the_left_as_5_1_shows_it() {
    let s = screen(doc(fig(2400, 1200, HPos::Left), 80));
    let want = [
        "┌FIG 1──────────────┐a001 a002 a003 a004 a005 a006 a007 a008 a009",
        "│                   │a010 a011 a012 a013 a014 a015 a016 a017 a018",
        "│                   │a019 a020 a021 a022 a023 a024 a025 a026 a027",
        "│                   │a028 a029 a030 a031 a032 a033 a034 a035 a036",
        "│                   │a037 a038 a039 a040 a041 a042 a043 a044 a045",
        "│                   │a046 a047 a048 a049 a050 a051 a052 a053 a054",
        "└───────────────────┘a055 a056 a057 a058 a059 a060 a061 a062 a063",
    ];
    assert_eq!(s[..7], want);
    assert!(s[7].starts_with("a064 "), "{}", s[7]);
}

#[test]
fn the_text_stays_left_of_a_box_in_the_middle() {
    let s = screen(doc(fig(2400, 1200, HPos::Center), 80));
    assert_eq!(s[0], "a001 a002 a003 a004 ┌FIG 1─────────────────┐");
    assert_eq!(s[6], "a025 a026 a027 a028 └──────────────────────┘");
    assert!(s[7].starts_with("a029 "));
    // also where there is more room on the right (page box at 2.0")
    let s = screen(doc(page(fig(2400, 600, HPos::Set(2400)), VPos::Top), 80));
    assert_eq!(s[..4], ["a001    ┌FIG 1────────────────┐", "a002    │                     │", "a003    │                     │", "a004    └─────────────────────┘"]);
    // room for two letters is used (0.23"), for one it is not (0.13")
    let s = screen(doc(page(fig(2400, 600, HPos::Set(1680)), VPos::Top), 80));
    assert!(s[0].starts_with("a0┌FIG 1"), "{}", s[0]);
    let s = screen(doc(page(fig(2400, 600, HPos::Set(1560)), VPos::Top), 80));
    assert_eq!(s[0], " ┌FIG 1────────────────┐a001 a002 a003 a004 a005 a006 a007 a008");
    // "On Larger Side" of 6.x goes by the room
    let mut b = page(fig(2400, 600, HPos::Set(2400)), VPos::Top);
    b.x.flow = Flow::Larger;
    let s = screen(doc(b, 80));
    assert!(s[0].starts_with("        ┌FIG 1") && s[0].contains("a001"), "{}", s[0]);
}

#[test]
fn a_box_with_an_offset_leaves_the_lines_above_it_full() {
    // 0.5" below the top of the paragraph: three full lines, then the box
    // with the space above it, eight rows
    let mut b = fig(2400, 1200, HPos::Right);
    b.vpos = VPos::Set(600);
    let d = doc(b, 130);
    let l = crate::layout::layout(&d, &MonoMetrics);
    assert_eq!(l.boxes[0].y, 1200 + 600 + 200, "the frame as 5.1 prints it");
    // a box of another format stands as this program had it before 2.0.14:
    // the frame 0.5" below (as 6.2 prints it), the text beside it from the
    // top of the paragraph
    let mut d6 = d.clone();
    let El::Code(Code::GBox(b)) = &mut d6.els[0] else { panic!() };
    (b.x.flow, b.x.out) = (Flow::Larger, false);
    let l6 = crate::layout::layout(&d6, &MonoMetrics);
    assert_eq!(l6.boxes[0].y, 1200 + 600);
    assert_eq!(l6.lines.iter().take_while(|x| x.right > 6600).count(), 0);
    // each writer gives the other program the distance it means
    let y = |d: &Document| crate::layout::layout(d, &MonoMetrics).boxes[0].y;
    for d in [&d, &d6] {
        assert_eq!(y(&crate::wp5::read(&crate::wp5w::write(d)).unwrap()), y(d));
        assert_eq!(y(&crate::fmt_wp6::read(&crate::fmt_wp6w::write(d)).unwrap()), y(d));
        assert_eq!(y(&crate::docx::read_docx(&crate::docx::write_docx(d).unwrap()).unwrap()), y(d));
    }
    let o = outline(&screen(d));
    assert_eq!((o[0].0, o.len()), (3, 8), "{o:?}");
    // 0.17": one line; without an offset none, and no space above the frame
    let mut b = fig(2400, 600, HPos::Right);
    b.vpos = VPos::Set(204);
    let o = outline(&screen(doc(b, 130)));
    assert_eq!((o[0].0, o.len()), (1, 6));
    let d = doc(fig(2400, 600, HPos::Right), 130);
    assert_eq!(crate::layout::layout(&d, &MonoMetrics).boxes[0].y, 1200);
}

#[test]
fn page_boxes_stand_on_the_margins() {
    let y = |v: VPos| {
        let l = crate::layout::layout(&doc(page(fig(2400, 1200, HPos::Right), v), 20), &MonoMetrics);
        (l.boxes[0].y, l.boxes[0].h)
    };
    // measured in the printout of 5.1 (11" page, margins of 1")
    assert_eq!(y(VPos::Top), (1200, 1200));
    assert_eq!(y(VPos::Center), (6000, 1200));
    assert_eq!(y(VPos::Bottom), (12000 - 1200, 1200));
    assert_eq!(y(VPos::Full), (1200, 10800));
    assert_eq!(y(VPos::Set(2400)), (2600, 1200));
    let o = outline(&screen(doc(page(fig(2400, 1200, HPos::Right), VPos::Top), 130)));
    assert_eq!((o[0].0, o.len()), (0, 7));
}

#[test]
fn a_box_the_text_runs_through_is_not_shown() {
    let mut b = fig(2400, 1200, HPos::Right);
    b.wrap = false;
    let s = screen(doc(b, 80));
    assert!(outline(&s).is_empty() && !s.iter().any(|l| l.contains("FIG")), "{s:#?}");
}

#[test]
fn a_character_box_is_one_block() {
    let mut b = fig(2400, 1200, HPos::Left);
    b.anchor = Anchor::Char;
    b.vpos = VPos::Bottom;
    let d = doc(b, 30);
    let l = crate::layout::layout(&d, &MonoMetrics);
    // (the line has room for the box all the same)
    assert_eq!(l.lines[0].caret_of(1).1 - l.lines[0].caret_of(0).1, 2400);
    assert!(screen(d)[0].starts_with("█a001 a002"));
}

#[test]
fn a_box_as_wide_as_the_page_keeps_its_rows_and_costs_no_text() {
    let mut b = fig(7800, 1200, HPos::Full);
    b.kind = BoxKind::Equation;
    let d = doc(b, 60);
    let l = crate::layout::layout(&d, &MonoMetrics);
    let gaps = l.vrows.iter().filter(|v| matches!(v, VRow::Gap(_))).count();
    let s = screen(d);
    assert!(s[0].starts_with("┌EQU 1───") && s[0].ends_with('┐'), "{}", s[0]);
    let o = outline(&s);
    assert_eq!((o.len(), o[0].1, o[0].2), (gaps, 0, 63));
    assert!(s[gaps].starts_with("a001 ") && s.iter().any(|l| l.contains("a060")));
}

#[test]
fn a_box_between_columns_ends_in_arrows_beside_the_shorter_column() {
    // as the last figure of a page with two parallel columns: the text
    // left of the box ends before the box does
    let mut d = Document::new();
    let b = page(fig(1200, 300, HPos::Set(4560)), VPos::Set(1200));
    let def = Code::ColDef { kind: crate::doc::ColKind::Parallel, cols: vec![(1200, 4300), (5960, 9000)] };
    d.els = vec![El::Code(Code::GBox(Box::new(b))), El::Code(Code::HRt), El::Code(def), El::Code(Code::ColOn)];
    d.els.extend("a001 a002 a003 a004 a005 a006 a007 a008 a009 a010".chars().map(El::Ch));
    d.els.push(El::Code(Code::HPg));
    d.els.extend("b001 b002 b003 b004 b005 b006 b007 b008 b009 b010 b011 b012 b013 b014 b015 b016 b017".chars().map(El::Ch));
    d.els.push(El::Code(Code::ColOff));
    let s = screen(d);
    let last = s.iter().rposition(|l| l.contains(" a0") || l.starts_with("a0")).unwrap();
    assert_eq!(s[last].matches('▼').count(), 2, "{s:#?}");
    assert!(s[last + 1].contains("b0") && !s[last + 1].contains('│'), "{s:#?}");
    // no letter of either column is covered
    for w in ["a010", "b001", "b017"] {
        assert!(s.iter().any(|l| l.contains(w)), "{w}: {s:#?}");
    }
}

#[test]
fn a_box_goes_by_its_column() {
    let mut d = doc(fig(1200, 600, HPos::Right), 40);
    let def = Code::ColDef { kind: crate::doc::ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] };
    d.els.splice(0..0, [El::Code(def), El::Code(Code::ColOn)]);
    let l = crate::layout::layout(&d, &MonoMetrics);
    // (on the first line of the columns already)
    assert_eq!((l.boxes[0].x, l.boxes[0].y), (4800 - 1200, 1200));
    let o = outline(&screen(d));
    assert_eq!((o[0].0, o[0].2, o.len()), (0, 29, 4), "{o:?}");
}

#[test]
fn files_of_5_1_keep_the_size_and_the_side() {
    let back = |b: &GBox| {
        let d = crate::wp5::read(&crate::wp5w::write(&doc(b.clone(), 5))).unwrap();
        d.els.iter().find_map(|e| if let El::Code(Code::GBox(b)) = e { Some((**b).clone()) } else { None }).unwrap()
    };
    // Set Both, Auto Height, Auto Width, Auto Both (the real 5.1 names the
    // four files so on its Definition screen)
    for auto in 0..4u8 {
        for kind in [BoxKind::Figure, BoxKind::Text] {
            let mut b = fig(2400, 1300, HPos::Right);
            (b.kind, b.auto) = (kind, auto);
            // twice: the second file is written from what was read
            for r in [back(&b), back(&back(&b))] {
                assert_eq!((r.auto, r.width, r.height, r.flow(), r.x.hcol), (auto, 2400, 1300, Flow::Left, false));
                assert!(r.x.is_plain());
            }
        }
    }
    // the bits as 5.1 sets them: 0x20 automatic height, 0x10 width; the
    // typed width of an automatic one is not the width in use
    let f = |auto: u8| {
        let bytes = crate::wp5w::write(&doc(GBox { auto, ..fig(2400, 1300, HPos::Right) }, 5));
        let at = (0..bytes.len()).find(|&i| bytes[i..].starts_with(&[0xDA, 0]) && bytes[i + 8..].starts_with(&[0x60, 0x09])).unwrap();
        (bytes[at + 7] & 0x30, u16::from_le_bytes([bytes[at + 107], bytes[at + 108]]))
    };
    assert_eq!([f(0), f(1), f(2), f(3)], [(0, 2400), (0x20, 2400), (0x10, 3900), (0x30, 3900)]);
    let mut b = fig(1200, 600, HPos::Right);
    b.anchor = Anchor::Page;
    b.x.hcol = true;
    assert_eq!((back(&b).x.hcol, back(&b).x.cols), (true, (1, 1)));
    (b.x.cols, b.x.skip) = ((2, 3), 20);
    assert_eq!(back(&back(&b)).x, b.x);
}

#[test]
fn saving_a_box_of_5_1_as_5_1_loses_nothing() {
    let lost = |b: GBox| crate::wp5w::report(&doc(b, 5)).1;
    for h in [HPos::Left, HPos::Right, HPos::Center, HPos::Full, HPos::Set(3000)] {
        for auto in 0..4 {
            let b = GBox { auto, ..fig(2400, 1200, h) };
            let d = crate::wp5::read(&crate::wp5w::write(&doc(b, 5))).unwrap();
            assert_eq!(crate::wp5w::report(&d).1, Vec::<String>::new(), "{h:?} {auto}");
        }
    }
    let with = |f: fn(&mut GBox)| {
        let mut b = fig(2400, 1200, HPos::Set(3000));
        f(&mut b);
        lost(b).join("; ")
    };
    assert!(with(|b| b.x.flow = Flow::Right).contains("text flow"));
    assert!(with(|b| b.x.contour = true).contains("text flow"));
    assert!(with(|b| b.x.hcol = true).contains("text column"));
    // (a column of its own is kept, no message)
    assert_eq!(with(|b| (b.x.hcol, b.x.cols, b.x.skip, b.hpos) = (true, (2, 2), 1, HPos::Right)), "");
}

#[test]
fn a_box_made_in_the_5_1_interface_has_the_text_on_its_left() {
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(false);
    assert_eq!(crate::gfxui::new_box(&wp, BoxKind::Figure).flow(), Flow::Left);
    crate::dlg::set(true);
    assert_eq!(crate::gfxui::new_box(&wp, BoxKind::Figure).flow(), Flow::Larger);
    crate::dlg::set(false);
    wp.input(Input::Func(Func::Cancel));
}

#[test]
fn classic_blue_is_the_factory_set() {
    let t = Theme::wp_blue();
    let one = |a: Attr| t.for_attrs(AttrSet(a.bit()));
    let is = |a: Attr, b: u8| {
        let (s, w) = (one(a), attr_byte(b));
        assert_eq!((s.fg, s.bg), (w.fg, w.bg), "{a:?}");
    };
    assert_eq!((t.normal, t.block, t.code, t.code_cursor), (attr_byte(0x17), attr_byte(0x47), attr_byte(0x1F), attr_byte(0x47)));
    for (a, b) in [
        (Attr::Underline, 0x71),
        (Attr::Strikeout, 0x30),
        (Attr::Bold, 0x1F),
        (Attr::DblUnderline, 0x31),
        (Attr::Redline, 0x74),
        (Attr::Shadow, 0x71),
        (Attr::Italic, 0x1E),
        (Attr::SmallCaps, 0x34),
        (Attr::Outline, 0x35),
        (Attr::Subscript, 0x74),
        (Attr::Superscript, 0x75),
        (Attr::Fine, 0x50),
        (Attr::Small, 0x57),
        (Attr::Large, 0x04),
        (Attr::VeryLarge, 0x03),
        (Attr::ExtraLarge, 0x07),
    ] {
        is(a, b);
    }
    let two = |a: Attr, b: Attr| t.for_attrs(AttrSet(a.bit() | b.bit()));
    assert_eq!((two(Attr::Bold, Attr::Underline).fg, two(Attr::Bold, Attr::Underline).bg), (attr_byte(0x7F).fg, attr_byte(0x7F).bg));
    assert_eq!((two(Attr::Bold, Attr::Italic).fg, two(Attr::Bold, Attr::Italic).bg), (attr_byte(0x60).fg, attr_byte(0x60).bg));
}

#[test]
fn a_note_number_in_the_text_has_the_colours_of_superscript() {
    let mut d = Document::from_text("note");
    d.els.push(El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: vec![El::Ch('x')] }));
    let mut wp = Wp::new(80, 25);
    wp.settings.colors = "wp".into();
    wp.apply_doc_theme();
    wp.ed().doc = d;
    wp.ed().relayout();
    wp.after_edit();
    let mut g = Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let k = g.cells.windows(5).position(|w| w.iter().map(|c| c.ch).collect::<String>() == "note1").unwrap();
    assert_eq!((g.cells[k + 4].fg, g.cells[k + 4].bg), (attr_byte(0x75).fg, attr_byte(0x75).bg));
}

#[test]
fn the_border_of_a_box_counts() {
    // heights 5.1 gives a box 3.25" wide with one line of text (automatic),
    // by the borders of its top and bottom: read from the files it saved
    let m = MonoMetrics;
    let auto = |kind: BoxKind, border: [u8; 4]| {
        let mut b = fig(3900, 1200, HPos::Right);
        (b.kind, b.contents, b.auto) = (kind, crate::gfx::Contents::Text, 1);
        b.text = "hello text".chars().map(El::Ch).collect();
        let mut d = doc(b, 60);
        let mut o = crate::gfx::BoxOpts::default_for(kind);
        if kind == BoxKind::Figure {
            o.border = border;
            d.els.insert(0, El::Code(Code::BoxOpt(Box::new(o))));
        }
        let l = crate::layout::layout(&d, &m);
        let p = crate::page::build_pages(&d, &l, &m);
        let run = |t: &str| p[0].runs.iter().find(|r| r.text.iter().collect::<String>().starts_with(t)).unwrap();
        let (r, a) = (run("hello"), run("a001"));
        (l.boxes[0].h, r.x, r.y - a.y)
    };
    let fg = |b| auto(BoxKind::Figure, b);
    // (height, left end of the text, its line below the first of the paragraph)
    assert_eq!(fg([0; 4]), (200, 5100, 0));
    assert_eq!(fg([1; 4]).0, 232);
    assert_eq!(fg([0, 0, 1, 0]).0, 216);
    assert_eq!(fg([0, 0, 2, 0]).0, 248);
    assert_eq!(fg([0, 0, 3, 0]).0, 216);
    assert_eq!(fg([0, 0, 4, 0]).0, 216);
    assert_eq!(fg([0, 0, 0, 5]).0, 275);
    assert_eq!(fg([0, 0, 6, 0]), (350, 5100, 150));
    assert_eq!(fg([5, 5, 0, 0]), (200, 5175, 0));
    assert_eq!(auto(BoxKind::User, [0; 4]).0, 200);
    assert_eq!(auto(BoxKind::Table, [0; 4]).0, 750);
    assert_eq!(auto(BoxKind::Text, [0; 4]), (750, 5300, 275));
}

/// Where the boxes and the lines are: `box page x y w h`, `page y x
/// first..last word`.
fn places(d: &Document) -> Vec<String> {
    let l = crate::layout::layout(d, &MonoMetrics);
    let mut v: Vec<String> = l.boxes.iter().map(|b| format!("box p{} {} {} {} {}", b.page, b.x, b.y, b.w, b.h)).collect();
    v.extend(l.lines.iter().map(|x| {
        let t: String = d.els[x.start..x.end].iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect();
        let t = t.trim();
        format!("p{} {} {} {}..{}", x.page, x.y, x.caret.first().map_or(-1, |c| c.1), t.get(..4).unwrap_or(t), t.get(t.len().saturating_sub(4)..).unwrap_or(t))
    }));
    v
}

#[test]
fn files_of_2_0_13_lay_out_as_they_did() {
    // files 2.0.13 wrote (its own tree, documents of our own), and where
    // it had the boxes and lines when it read them back
    macro_rules! files {
        ($($n:literal),*) => { [$(($n, include_bytes!(concat!("../tests/fixtures/r214bx/", $n, ".docx")).as_slice(), include_bytes!(concat!("../tests/fixtures/r214bx/", $n, ".wp5")).as_slice(), include_bytes!(concat!("../tests/fixtures/r214bx/", $n, ".wpd")).as_slice(), include_str!(concat!("../tests/fixtures/r214bx/", $n, ".txt")))),*] };
    }
    for (n, docx, wp5, wpd, want) in files!("set20", "center", "usrtxt", "two", "offset", "pgtop", "pgtopl", "pgbottom", "pgset", "pgfull", "txt", "figtxt", "colr", "colc", "nowrap", "first_news_left", "first_news_right", "first_news_center", "first_news_full", "first_par_left") {
        let want: Vec<&str> = want.lines().collect();
        for (f, d) in [("docx", crate::docx::read_docx(docx).unwrap()), ("5.1", crate::wp5::read(wp5).unwrap()), ("6.x", crate::fmt_wp6::read(wpd).unwrap())] {
            assert_eq!(places(&d), want, "{n} {f}");
            // saved as .wp5 and opened again, twice: still the same
            let mut d = d;
            for k in 1..=2 {
                d = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
                assert_eq!(places(&d), want, "{n} {f}, saved as .wp5 {k}\u{d7}");
                assert!(boxes_of(&d).iter().all(|b| !b.x.out), "{n} {f}");
            }
        }
    }
}

/// Page, frame of the boxes of `d`.
fn frames(d: &Document) -> Vec<(u32, i32, i32, i32, i32)> {
    crate::layout::layout(d, &MonoMetrics).boxes.iter().map(|b| (b.page, b.x, b.y, b.w, b.h)).collect()
}

fn gb(b: GBox) -> El {
    El::Code(Code::GBox(Box::new(b)))
}

/// `lines` empty lines, then the boxes, then 130 words (as the documents
/// measured with 5.1).
fn after(lines: usize, bs: Vec<GBox>) -> Document {
    let mut d = Document::new();
    d.els = vec![El::Code(Code::HRt); lines];
    let words = doc(fig(100, 100, HPos::Left), 130).els.split_off(1);
    d.els.extend(bs.into_iter().map(gb));
    d.els.extend(words);
    d
}

/// Two columns of 3" with 0.5" between them, 30 words and a column break
/// in front of the box when it is to be in the second.
fn columns(second: bool, b: GBox) -> Document {
    let mut d = Document::new();
    d.els = vec![El::Code(Code::ColDef { kind: crate::doc::ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)];
    if second {
        d.els.extend(after(0, vec![]).els.into_iter().take(30 * 5 - 1));
        d.els.push(El::Code(Code::HPg));
    }
    d.els.push(gb(b));
    d.els.extend(after(0, vec![]).els);
    d
}

#[test]
fn a_box_stands_in_the_column_of_its_code() {
    // all of these printed by the real 5.1
    let b = |h| fig(1200, 600, h);
    let one = |d: &Document| frames(d)[0];
    assert_eq!(one(&columns(true, b(HPos::Left))), (1, 5400, 1200, 1200, 600));
    assert_eq!(one(&columns(true, b(HPos::Right))), (1, 7800, 1200, 1200, 600));
    // a page box as well, `Margins` or `Columns`
    assert_eq!(one(&columns(false, page(b(HPos::Right), VPos::Top))), (1, 3600, 1200, 1200, 600));
    assert_eq!(one(&columns(false, page(b(HPos::Center), VPos::Top))), (1, 2400, 1200, 1200, 600));
    assert_eq!(one(&columns(true, page(b(HPos::Left), VPos::Set(2400)))), (1, 5400, 2600, 1200, 600));
    assert_eq!(one(&columns(true, page(b(HPos::Right), VPos::Set(2400)))), (1, 7800, 2600, 1200, 600));
    // (no wider than the column without the space on both sides)
    assert_eq!(one(&columns(false, page(fig(3600, 600, HPos::Center), VPos::Top))), (1, 1400, 1200, 3200, 600));
    let named = |h, c| {
        let mut b = page(b(h), VPos::Top);
        (b.x.hcol, b.x.cols) = (true, c);
        one(&columns(false, b))
    };
    assert_eq!(named(HPos::Right, (2, 2)), (1, 7800, 1200, 1200, 600));
    assert_eq!(named(HPos::Center, (1, 2)), (1, 4500, 1200, 1200, 600));
    // the text of the second column goes round it, the outline stands in
    // that column and covers no letter of the first
    let s = screen(columns(true, b(HPos::Left)));
    assert!(s[0].starts_with("a001 a002 a003 a004 a005 a006      ┌FIG 1────┐a001 a002 a003 a004"), "{s:#?}");
    assert!(s[3].starts_with("a019 a020 a021 a022 a023 a024      └─────────┘a013"), "{s:#?}");
    assert!(s[4].starts_with("a025 a026 a027 a028 a029 a030      a017 a018 a019 a020 a021 a022"), "{s:#?}");
    let s = screen(columns(false, b(HPos::Left)));
    assert!(s[0].starts_with("┌FIG 1────┐a001 a002 a003 a004") && s[3].starts_with("└─────────┘a013") && s[4].starts_with("a017 "), "{s:#?}");
}

#[test]
fn a_box_at_the_end_of_a_page() {
    let at = |lines, v| {
        let mut b = fig(2400, 1200, HPos::Right);
        b.vpos = VPos::Set(v);
        let (p, _, y, ..) = frames(&after(lines, vec![b]))[0];
        (p, y)
    };
    // (54 lines of a page: the box and the space below it take seven)
    assert_eq!([at(47, 0), at(48, 0)], [(1, 10600), (2, 1200)]);
    // with a distance that does not fit it stands as low as it can
    assert_eq!([at(43, 600), at(45, 600), at(46, 600)], [(1, 9800 + 600 + 200), (1, 10600), (1, 10600)]);
    assert_eq!(at(47, 600), (2, 1200));
    // seven rows on the next page, from its first line on
    let mut d = after(48, vec![fig(2400, 1200, HPos::Right)]);
    d.els.push(El::Code(Code::HRt));
    d.els.extend(after(0, vec![]).els);
    let l = crate::layout::layout(&d, &MonoMetrics);
    let beside: Vec<i32> = l.lines.iter().filter(|x| x.page == 2 && x.right < 9000).map(|x| x.y).collect();
    assert_eq!((beside[0], beside.len()), (1200, 7));
    // a box of another format as before 2.0.14: to the next page when its
    // distance does not fit, there with the space above the frame
    let mut b = fig(2400, 1200, HPos::Right);
    (b.x.flow, b.x.out, b.vpos) = (Flow::Larger, false, VPos::Set(600));
    assert_eq!(frames(&after(45, vec![b.clone()]))[0].2, 1400);
    assert_eq!(frames(&after(44, vec![b]))[0], (1, 6600, 10600, 2400, 1200));
}

#[test]
fn a_page_box_whose_place_has_passed_goes_to_the_next_page() {
    let at = |lines, v, skip| {
        let mut b = page(fig(2400, 2400, HPos::Right), v);
        b.x.skip = skip;
        let (p, _, y, ..) = frames(&after(lines, vec![b]))[0];
        (p, y)
    };
    assert_eq!([at(0, VPos::Top, 0), at(1, VPos::Top, 0)], [(1, 1200), (2, 1200)]);
    assert_eq!([at(7, VPos::Set(2400), 0), at(8, VPos::Set(2400), 0)], [(1, 2600), (2, 2600)]);
    assert_eq!([at(42, VPos::Bottom, 0), at(50, VPos::Bottom, 0)], [(1, 9600), (2, 9600)]);
    // `Number of pages to skip:`
    assert_eq!([at(0, VPos::Top, 1), at(3, VPos::Top, 1)], [(2, 1200), (3, 1200)]);
    // (the line of the code counts, not the next one)
    let mut d = after(0, vec![]);
    d.els.insert(7, gb(page(fig(2400, 1200, HPos::Right), VPos::Top)));
    assert_eq!(frames(&d)[0].0, 1);
}

#[test]
fn two_boxes_stand_beside_each_other() {
    // the frames as 5.1 prints them (to 0.002")
    let f = |a: GBox, b: GBox| frames(&after(0, vec![a, b])).iter().map(|x| (x.1, x.2, x.3)).collect::<Vec<_>>();
    use HPos::{Center, Left, Right};
    assert_eq!(f(fig(2400, 1200, Left), fig(1800, 600, Left)), [(1200, 1200, 2400), (3800, 1200, 1800)]);
    assert_eq!(f(fig(4800, 1200, Left), fig(3600, 600, Left)), [(1200, 1200, 4800), (6200, 1200, 2600)]);
    assert_eq!(f(fig(4800, 1200, Right), fig(3600, 600, Right)), [(4200, 1200, 4800), (1400, 1200, 2600)]);
    assert_eq!(f(fig(4800, 1200, Left), fig(4800, 600, Right)), [(1200, 1200, 4800), (6400, 1200, 2600)]);
    assert_eq!(f(fig(2400, 1200, Center), fig(1800, 600, Center)), [(3900, 1200, 2400), (1550, 1200, 1800)]);
    // no box is wider than the margins without the space on its other side
    let w = |w, h| frames(&after(0, vec![fig(w, 600, h)]))[0];
    assert_eq!((w(7800, Right), w(8400, Left), w(7680, Center)), ((1, 1400, 1200, 7600, 600), (1, 1200, 1200, 7600, 600), (1, 1400, 1200, 7400, 600)));
    let s = screen(after(0, vec![fig(2400, 1200, Left), fig(1800, 600, Left)]));
    assert_eq!(s[..4], [
        "┌FIG 1──────────────┐┌FIG 2──────────┐a001 a002 a003 a004 a005",
        "│                   ││               │a006 a007 a008 a009 a010",
        "│                   ││               │a011 a012 a013 a014 a015",
        "│                   │└───────────────┘a016 a017 a018 a019 a020",
    ]);
}

/// Keys on the Definition screen of 5.1, then the document.
fn define(keys: &[Input]) -> Wp {
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(false);
    wp.input(Input::Func(Func::Graphics));
    for k in keys {
        wp.input(k.clone());
    }
    wp
}

fn text_of(wp: &Wp) -> String {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
}

fn rows_of(wp: &mut Wp) -> Vec<String> {
    let mut g = Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(80).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

#[test]
fn the_definition_screen_asks_what_5_1_asks() {
    let c = |s: &str| s.chars().map(Input::Char).collect::<Vec<_>>();
    let enter = Input::Func(Func::Enter);
    let boxed = |wp: &Wp| wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::GBox(b)) = e { Some((**b).clone()) } else { None });
    // Anchor Type, Page: the number of pages to skip
    let mut wp = define(&c("1142"));
    assert_eq!(rows_of(&mut wp).last().unwrap(), "Number of pages to skip: 0");
    wp.input(enter.clone());
    assert!(rows_of(&mut wp).iter().any(|l| l.contains("Anchor Type") && l.ends_with(" Page")));
    // Horizontal Position, Columns: which
    for k in c("62") {
        wp.input(k);
    }
    assert_eq!(rows_of(&mut wp).last().unwrap(), "Enter column(s): 1");
    for k in c("2-3").into_iter().chain([enter.clone()]).chain(c("2")) {
        wp.input(k);
    }
    assert!(rows_of(&mut wp).iter().any(|l| l.ends_with(" Column(s) 2-3, Right")));
    // back on the margins
    for k in c("611") {
        wp.input(k);
    }
    assert!(rows_of(&mut wp).iter().any(|l| l.ends_with(" Margin, Left")));
    wp.input(Input::Func(Func::Exit));
    let b = boxed(&wp).unwrap();
    assert_eq!((b.anchor, b.hpos, b.x.hcol, b.x.cols, b.x.skip), (Anchor::Page, HPos::Left, false, (0, 0), 0));
    assert_eq!(text_of(&wp), "");
    let mut wp = define(&c("11421"));
    wp.input(enter);
    assert!(rows_of(&mut wp).iter().any(|l| l.ends_with(" Page, Skip 1 page(s)")));
    wp.input(Input::Func(Func::Exit));
    assert_eq!((boxed(&wp).unwrap().x.skip, text_of(&wp).as_str()), (1, ""));
}

#[test]
fn auto_both_is_as_wide_as_the_text() {
    // Alt-F9, Text Box, Create, Size, Auto Both, Edit, "hello text"
    let mut keys: Vec<Input> = "31749hello text".chars().map(Input::Char).collect();
    keys.push(Input::Func(Func::Exit));
    let mut wp = define(&keys);
    let size = |wp: &mut Wp| rows_of(wp).into_iter().find(|l| l.contains("Size")).unwrap();
    assert!(size(&mut wp).ends_with("1.33\" (wide) x 0.63\" (high)"), "{}", size(&mut wp));
    wp.input(Input::Func(Func::Exit));
    let d = &wp.ed_ref().doc;
    let b = |d: &Document| d.els.iter().find_map(|e| if let El::Code(Code::GBox(b)) = e { Some((**b).clone()) } else { None }).unwrap();
    assert_eq!((b(d).auto, frames(d)[0].3, frames(d)[0].4), (3, 1600, 750));
    // saved and opened again, twice; the other formats keep it too
    let again = crate::wp5::read(&crate::wp5w::write(d)).unwrap();
    let twice = crate::wp5::read(&crate::wp5w::write(&again)).unwrap();
    let docx = crate::docx::read_docx(&crate::docx::write_docx(d).unwrap()).unwrap();
    for r in [&again, &twice, &docx] {
        assert_eq!((b(r).auto, frames(r)), (3, frames(d)));
    }
    // a text that needs more room: 3.25"
    let mut long = b(d);
    long.text = "one two three four five six seven eight nine ten eleven twelve".chars().map(El::Ch).collect();
    assert_eq!(frames(&after(0, vec![long]))[0].3, 3900);
}

#[test]
fn boxes_of_other_formats_keep_what_is_theirs() {
    let mut b = fig(2400, 600, HPos::Set(1680));
    b.x.out = false;
    // Reveal Codes names the side where it is not the usual one …
    assert!(crate::gbox::reveal_more(&b).contains(";Flow:Left"));
    assert_eq!(crate::gbox::reveal_more(&fig(2400, 600, HPos::Left)), "");
    // … and the text needs its 0.6" there, below the box without it
    let l = |b: &GBox| crate::layout::layout(&after(0, vec![b.clone()]), &MonoMetrics).lines[0].y;
    assert!(l(&b) > 1700);
    b.x.out = true;
    assert_eq!(l(&b), 1200);
}

#[test]
fn a_box_of_no_size_a_page_has_stays_on_its_page() {
    for out in [false, true] {
        for an in [Anchor::Para, Anchor::Page, Anchor::Char] {
            for (w, h) in [(i32::MAX / 4, i32::MAX / 4), (300, 40_000_000), (-500, -500)] {
                let mut b = fig(w, h, HPos::Right);
                (b.anchor, b.x.out) = (an, out);
                let l = crate::layout::layout(&after(1, vec![b]), &MonoMetrics);
                assert!(l.pages <= 4 && l.boxes[0].w <= 10200 && l.boxes[0].h <= 13200, "{an:?} {w}x{h}: {} pages", l.pages);
            }
        }
    }
}

fn boxes_of(d: &Document) -> Vec<GBox> {
    d.els.iter().filter_map(|e| if let El::Code(Code::GBox(b)) = e { Some((**b).clone()) } else { None }).collect()
}

/// A few boxes of each sort: beside text, with a distance, on the page,
/// with text in them.
fn some_boxes() -> Vec<GBox> {
    let mut v = vec![fig(2400, 1200, HPos::Left), fig(2400, 1200, HPos::Center), page(fig(2400, 1200, HPos::Right), VPos::Top), page(fig(2400, 1200, HPos::Set(1680)), VPos::Set(2400))];
    for y in [1, 100, 199, 201, 600] {
        v.push(GBox { vpos: VPos::Set(y), ..fig(2400, 1200, HPos::Right) });
    }
    for auto in 0..4 {
        v.push(GBox { kind: BoxKind::Text, contents: crate::gfx::Contents::Text, text: "hello text".chars().map(El::Ch).collect(), auto, ..fig(2400, 1300, HPos::Right) });
    }
    v
}

#[test]
fn the_wp5_file_says_whose_box_it_is() {
    let again = |d: &Document| crate::wp5::read(&crate::wp5w::write(d)).unwrap();
    for b in some_boxes() {
        for (out, flow) in [(true, Flow::Left), (false, Flow::Larger), (false, Flow::Left)] {
            let mut b = b.clone();
            (b.x.out, b.x.flow) = (out, flow);
            let d = after(3, vec![b.clone()]);
            let (one, two) = (again(&d), again(&again(&d)));
            for r in [&one, &two] {
                let g = &boxes_of(r)[0];
                assert_eq!((g.x.out, g.x.flow, g.auto, g.vpos, g.width, g.height), (out, flow, b.auto, b.vpos, b.width, b.height));
                assert_eq!(places(r), places(&d), "{out} {flow:?} {:?}", b.vpos);
            }
            assert_eq!(crate::wp5w::report(&d).1, Vec::<String>::new());
        }
    }
    // (an empty line at the end of the text of a box counts)
    let mut b = GBox { kind: BoxKind::Text, contents: crate::gfx::Contents::Text, text: "hello".chars().map(El::Ch).collect(), auto: 1, ..fig(2400, 1300, HPos::Right) };
    b.text.push(El::Code(Code::HRt));
    (b.x.out, b.x.flow) = (false, Flow::Larger);
    let d = after(0, vec![b]);
    assert_eq!(places(&again(&again(&d))), places(&d));
    // the sign is where 5.1 has the place, the space, the size of the
    // contents and the page of every box: each of them alone is enough
    let mut b = fig(2400, 1200, HPos::Right);
    (b.x.out, b.x.flow) = (false, Flow::Larger);
    let bytes = crate::wp5w::write(&after(0, vec![b]));
    let at = (0..bytes.len()).find(|&i| bytes[i..].starts_with(&[0xDA, 0]) && bytes[i + 8..].starts_with(&[0x60, 0x09])).unwrap();
    assert!(!boxes_of(&crate::wp5::read(&bytes).unwrap())[0].x.out);
    for k in [14, 16, 38, 40, 103] {
        let mut v = bytes.clone();
        v[at + k] = 1;
        assert!(boxes_of(&crate::wp5::read(&v).unwrap())[0].x.out, "{k}");
    }
    // a side .wp5 has no place for is named
    let lost = |out, flow| {
        let mut b = fig(2400, 1200, HPos::Right);
        (b.x.out, b.x.flow) = (out, flow);
        crate::wp5w::report(&after(0, vec![b])).1.join("; ").contains("text flow")
    };
    assert_eq!([lost(true, Flow::Larger), lost(true, Flow::Right), lost(false, Flow::Right), lost(true, Flow::Left)], [true, true, true, false]);
}

#[test]
fn a_wpd_file_says_when_it_moves_a_box_of_5_1() {
    let said = |d: &Document| crate::fmt_wp6w::report(d).1.iter().any(|l| l.contains("boxes of 5.1"));
    let mut quiet = 0;
    for b in some_boxes() {
        let d = after(3, vec![b.clone()]);
        let back = crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap();
        // no box visibly elsewhere without a word
        let at = |d: &Document| crate::layout::layout(d, &MonoMetrics).boxes.iter().map(|b| [b.x, b.y, b.w, b.h]).collect::<Vec<_>>();
        assert!(said(&d) || at(&back).iter().flatten().zip(at(&d).iter().flatten()).all(|(a, b)| (a - b).abs() <= 200), "{b:?}");
        quiet += !said(&d) as u32;
        // a box of another format has nothing to say
        let mut o = b;
        (o.x.out, o.x.flow) = (false, Flow::Larger);
        assert!(!said(&after(3, vec![o])));
    }
    // (and no word where nothing changes)
    assert!(quiet >= 4, "{quiet}");
    let mut b = fig(2400, 1200, HPos::Right);
    b.vpos = VPos::Set(600);
    assert!(said(&after(0, vec![b.clone()])));
    // also in a header
    let mut d = after(0, vec![]);
    let els = after(0, vec![b]).els;
    d.els.insert(0, El::Code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els }));
    assert!(said(&d));
}

/// 2.0.13 had the two size bits the other way round and no mark (`BSW`).
/// Its files, one for each size mode, with its own layout of them.
#[test]
fn the_size_modes_of_2_0_13_are_read_as_it_did() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/r214bx");
    for kind in ["txt", "fig"] {
        for auto in 0..4 {
            let n = format!("size_{kind}{auto}");
            let want: Vec<String> = std::fs::read_to_string(dir.join(format!("{n}.txt"))).unwrap().lines().map(String::from).collect();
            let mut d = crate::wp5::read(&std::fs::read(dir.join(format!("{n}.wp5"))).unwrap()).unwrap();
            for k in 0..3 {
                let b = &boxes_of(&d)[0];
                assert_eq!((b.x.out, b.auto & 1, b.width, b.height), (false, auto & 1, 2400, 2000), "{n} {k}");
                assert_eq!(places(&d), want, "{n} {k}");
                d = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
            }
        }
    }
}

/// Every character and its place on the pages, with headers, notes and boxes.
fn printed(d: &Document) -> Vec<(usize, i32, i32, char)> {
    let l = crate::layout::layout(d, &MonoMetrics);
    let mut v = vec![];
    for (p, g) in crate::page::build_pages(d, &l, &MonoMetrics).iter().enumerate() {
        for r in &g.runs {
            let mut x = r.x;
            for (c, a) in r.text.iter().zip(&r.adv) {
                v.push((p, r.y, x, *c));
                x += a;
            }
        }
    }
    v.retain(|c| c.3 != ' ');
    v.sort();
    v
}

/// Real 5.1 (printed): text in headers, notes and boxes has the spacing and
/// the justification, notes also the margins, of the initial codes and not
/// of codes at the top of the text.
#[test]
fn the_initial_settings_reach_headers_notes_and_boxes_in_a_wp5_file() {
    let w = |p: char, n: usize| -> Vec<El> { (1..=n).flat_map(|k| format!("{p}{k:03} ").chars().collect::<Vec<_>>()).map(El::Ch).collect() };
    let c = El::Code;
    let nested = |k: usize| match k {
        0 => c(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: w('h', 30) }),
        1 => c(Code::HeadFoot { which: 2, occ: crate::doc::Occurrence::Every, els: w('q', 30) }),
        2 => c(Code::Note { kind: crate::doc::NoteKind::Foot, els: w('f', 30) }),
        3 => c(Code::Note { kind: crate::doc::NoteKind::End, els: w('e', 30) }),
        _ => {
            let mut b = GBox { kind: BoxKind::Text, contents: crate::gfx::Contents::Text, text: w('b', 14), auto: 1, caption: w('c', 9), ..fig(3000, 1300, HPos::Right) };
            (b.x.out, b.x.flow) = (false, Flow::Larger);
            c(Code::GBox(Box::new(b)))
        }
    };
    for set in 0..6 {
        for k in 0..6 {
            let mut d = Document::new();
            match set {
                0 => d.init.justify = crate::doc::Justify::Left,
                1 => d.init.line_spacing = 200,
                2 => (d.init.left, d.init.right) = (1800, 2400),
                3 => d.init.tabs.stops.retain(|s| s.pos % 1800 == 0),
                4 => d.init.font.size_cpt = 1000,
                _ => (d.init.justify, d.init.line_spacing, d.init.left, d.init.top) = (crate::doc::Justify::Left, 150, 1800, 1500),
            }
            if k < 5 {
                d.els.push(nested(k));
            }
            d.els.extend(w('a', 60));
            let mut r = d.clone();
            for n in 1..=2 {
                r = crate::wp5::read(&crate::wp5w::write(&r)).unwrap();
                assert!(printed(&r) == printed(&d), "set {set}, text {k}, {n}\u{d7}");
                assert_eq!((&r.init.font, r.init.justify == d.init.justify || k == 5), (&d.init.font, true));
            }
            // nothing nested: the codes stay at the top of the text
            assert!(k < 5 || r.initial_codes.is_empty());
        }
    }
    // the reported case: a Word or 6.x file with Left
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/r214bx");
    for (f, d) in [("docx", crate::docx::read_docx(&std::fs::read(dir.join("just_left.docx")).unwrap()).unwrap()), ("wpd", crate::fmt_wp6::read(&std::fs::read(dir.join("just_left.wpd")).unwrap()).unwrap())] {
        let one = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
        let two = crate::wp5::read(&crate::wp5w::write(&one)).unwrap();
        assert_eq!((places(&one), places(&two)), (places(&d), places(&d)), "{f}");
    }
}

/// Real 5.1 and 6.2 (text mode, a .wpd file of 2.0.13): a character box is
/// one full block in its line, whosever box it is.
#[test]
fn a_character_box_is_one_block_in_the_line() {
    for out in [true, false] {
        let mut b = GBox { anchor: Anchor::Char, ..fig(2400, 1200, HPos::Left) };
        b.x.out = out;
        let mut d = Document::from_text("out");
        d.els.push(El::Code(Code::GBox(Box::new(b))));
        d.els.extend("any".chars().map(El::Ch));
        let l = crate::layout::layout(&d, &MonoMetrics);
        assert_eq!(l.lines[0].cells.iter().map(|c| c.ch).collect::<String>().trim_end(), "out\u{2588}any", "{out}");
    }
}

/// Every setting of the initial format, with text of all kinds: the same
/// pages after three saves as .wp5, and the same codes from the first on.
#[test]
fn the_initial_format_lasts_through_wp5_saves() {
    use crate::doc::{Justify, NoteKind};
    let c = El::Code;
    let w = |p: char, n: usize| -> Vec<El> { (1..=n).flat_map(|k| format!("{p}{k:03} ").chars().collect::<Vec<_>>()).map(El::Ch).collect() };
    let table = |just: Option<Justify>| -> Vec<El> {
        let mut v = vec![c(Code::HRt), c(Code::TblDef { cols: vec![3000, 3000] }), c(Code::Row), c(Code::Cell)];
        v.extend(just.map(|j| c(Code::Just(j))));
        v.extend(w('c', 3));
        v.push(c(Code::Cell));
        v.extend(w('d', 3));
        v.push(c(Code::TblOff));
        v
    };
    let nested: Vec<Vec<El>> = vec![
        vec![],
        vec![c(Code::Note { kind: NoteKind::Foot, els: w('f', 30) })],
        vec![c(Code::Note { kind: NoteKind::End, els: w('e', 30) })],
        vec![c(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: w('h', 30) })],
        vec![c(Code::GBox(Box::new({
            let mut b = GBox { kind: BoxKind::Text, contents: crate::gfx::Contents::Text, text: [w('b', 8), table(None), w('x', 8)].concat(), auto: 1, ..fig(3000, 1300, HPos::Right) };
            (b.x.out, b.x.flow) = (false, Flow::Larger);
            b
        })))],
    ];
    let cols = vec![c(Code::ColDef { kind: crate::doc::ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), c(Code::ColOn)];
    let inner: Vec<Vec<El>> = vec![
        table(None),
        table(Some(Justify::Center)),
        table(Some(Justify::Full)),
        [table(Some(Justify::Right)), w('m', 20), table(None)].concat(),
        [cols, w('k', 40), vec![c(Code::ColOff)]].concat(),
        [vec![c(Code::HRt), c(Code::Just(Justify::Center))], w('j', 20), table(Some(Justify::Left))].concat(),
        [vec![c(Code::Hyphenation(true)), c(Code::Tab)], w('t', 30), vec![c(Code::HRt), c(Code::Tab)]].concat(),
    ];
    for set in 0..7 {
        for (n, nest) in nested.iter().enumerate() {
            for (k, mid) in inner.iter().enumerate() {
                let mut d = Document::new();
                match set {
                    0 => d.init.justify = Justify::Left,
                    1 => d.init.justify = Justify::Center,
                    2 => d.init.justify = Justify::Right,
                    3 => d.init.line_spacing = 200,
                    4 => (d.init.left, d.init.right) = (1800, 2400),
                    5 => d.init.tabs.stops.retain(|s| s.pos % 1800 == 0),
                    _ => {
                        // the document's own initial codes win
                        (d.init.justify, d.init.line_spacing, d.init.left) = (Justify::Left, 200, 1500);
                        d.initial_codes = vec![c(Code::Just(Justify::Center)), c(Code::LineSpacing(150))];
                    }
                }
                d.els = [nest.clone(), w('a', 60), mid.clone(), w('z', 60)].concat();
                let name = format!("set {set}, nested {n}, text {k}");
                let mut files = vec![];
                let mut r = d.clone();
                // (text in a box is laid out here by the initial format,
                // in the file, as in 5.1, by the initial codes)
                let mut want = (set != 6 || n != 4).then(|| printed(&d));
                for g in 1..=3 {
                    files.push(crate::wp5w::write(&r));
                    r = crate::wp5::read(files.last().unwrap()).unwrap();
                    let now = printed(&r);
                    assert!(now == *want.get_or_insert_with(|| now.clone()), "{name}, {g}\u{d7}");
                }
                assert!(files[0] == files[1] && files[1] == files[2], "{name}: another file each time");
            }
        }
    }
}

/// Real 5.1, printed: under [Ln Spacing:2] in the Initial Codes headers
/// and boxes are double spaced, foot- and endnotes single.
#[test]
fn notes_have_their_own_spacing_in_a_file_of_5_1() {
    let foot = El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: "word ".repeat(40).chars().map(El::Ch).collect() });
    let steps = |d: &Document| {
        let l = crate::layout::layout(d, &MonoMetrics);
        let mut y: Vec<i32> = crate::page::build_pages(d, &l, &MonoMetrics)[0].runs.iter().filter(|r| r.y > 8000 && r.text.iter().collect::<String>().contains("word")).map(|r| r.y).collect();
        y.dedup();
        y.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()
    };
    let mut d = Document::from_text("Body");
    d.els.push(foot);
    // typed in the Initial Codes
    let mut five = d.clone();
    five.initial_codes = vec![El::Code(Code::LineSpacing(200))];
    let r = crate::wp5::read(&crate::wp5w::write(&five)).unwrap();
    assert_eq!((steps(&five), steps(&r)), (vec![200; 3], vec![200; 3]));
    // from a file of another format, whose notes are double spaced
    d.init.line_spacing = 200;
    let r = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    assert_eq!((steps(&d), steps(&r)), (vec![400; 3], vec![400; 3]));
}

/// The look at the boxes of 5.1 for the message changes nothing.
#[test]
fn asking_what_wpd_loses_leaves_the_document_alone() {
    let mut wp = Wp::new(80, 25);
    let mut b = fig(2400, 1200, HPos::Right);
    b.vpos = VPos::Set(600);
    wp.ed().doc.els = after(0, vec![b]).els;
    let show = |wp: &Wp| (crate::stream::write(&wp.ed_ref().doc), wp.ed_ref().modified, wp.ed_ref().cursor);
    let before = show(&wp);
    let first = crate::fmt_wp6w::report(&wp.ed_ref().doc);
    assert_eq!(first, crate::fmt_wp6w::report(&wp.ed_ref().doc));
    assert_eq!(show(&wp), before);
    // another document is asked anew
    let mut d = wp.ed_ref().doc.clone();
    assert!(crate::gbox::five_moves(&d, &d.els));
    d.els.retain(|e| !matches!(e, El::Code(Code::GBox(_))));
    assert!(!crate::gbox::five_moves(&d, &d.els));
}
