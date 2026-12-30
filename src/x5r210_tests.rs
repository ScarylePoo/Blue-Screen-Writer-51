//! Round 2.0.10 (X5): review 5B on the line styles, borders, the native
//! stream, 6.x files and the settings: what is kept aside knows the
//! document it came from, a page border held in a `[Delay]`, names this
//! program made in a .wpd, the lists of styles, codes that come in from
//! another file, the return address in the settings, the file name in a
//! .wpd, tests that write in the project.

use crate::doc::*;
use crate::fmt::{Border, Fmt};
use crate::keys::{Func as F, Input};
use crate::linefill::*;
use crate::ui::Wp;

fn fresh(i62: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(i62);
    wp.settings.interface = if i62 { "62" } else { "51" }.into();
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn done(wp: &mut Wp) {
    wp.close_menus();
    crate::dlg::set(false);
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn ldef(name: &str, width: i32) -> LineDef {
    LineDef { name: name.into(), pattern: vec![], width }
}

fn para(d: Deco) -> El {
    El::Code(Code::Fmt(Fmt::ParaBorder(Some(Border::from_deco(d)))))
}

fn all_in(p: Pen) -> Deco {
    Deco { sides: [p; 4], ..Deco::plain(NONE, 0) }
}

fn gline(p: Pen) -> El {
    El::Code(Code::GLine(crate::gfx::GLine { pen: p, ..crate::gfx::GLine::new(false, 1200) }))
}

/// The line style numbers of the borders and lines of `els`, in order
/// (a border all in single lines too, which holds no pens of its own).
fn pens(els: &[El]) -> Vec<u8> {
    let mut v = els.to_vec();
    let mut out = vec![];
    each_code_in(&mut v, &mut |c| match c {
        Code::Fmt(Fmt::ParaBorder(Some(b))) => out.extend(b.deco().sides.iter().map(|p| p.style)),
        Code::GLine(l) => out.push(l.pen.style),
        _ => {}
    });
    out
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51_x5_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// Doc 1 with line styles LA and LB; Doc 2 with BONE and BTWO and a
/// paragraph whose border is all BTWO.  Doc 2 in front.
fn two_docs(wp: &mut Wp) {
    {
        let e = wp.ed();
        e.doc = Document::from_text("doc one");
        e.doc.line_defs = vec![ldef("LA", 6), ldef("LB", 12)];
        e.cursor = 0;
        e.relayout();
    }
    assert!(wp.switch_to(1));
    let e = wp.ed();
    e.doc = Document::from_text("p one\np two");
    e.doc.line_defs = vec![ldef("BONE", 5), ldef("BTWO", 20)];
    e.doc.els.insert(0, para(all_in(Pen::of(USER + 1))));
    e.cursor = 0;
    e.relayout();
}

// ------------------------------------------------------------ finding 1

/// Review 5B, 1: a line style deleted in Doc 1 renumbers only what was
/// copied or cut from Doc 1: the clipboard and the Ctrl-F4 block of
/// Doc 2 keep BTWO; a paste into a document without that line style is
/// a single line, into one with a line style of the same name and look
/// that one; what came from Doc 2 follows a delete in Doc 2.
#[test]
fn x5_a_line_style_deleted_renumbers_only_what_came_from_its_document() {
    let mut wp = fresh(false);
    two_docs(&mut wp);
    let n = wp.ed_ref().doc.els.len();
    // the clipboard (Ctrl-Ins) and the block (Ctrl-F4, Block, Copy)
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = n;
    f(&mut wp, F::Other(crate::clipboard::CLIP_COPY));
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = n;
    f(&mut wp, F::Move);
    keys(&mut wp, "12");
    f(&mut wp, F::Cancel);
    assert_eq!(pens(wp.block_buffer.as_ref().unwrap())[0], USER + 1);
    // LA deleted in Doc 1
    assert!(wp.switch_to(0));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    assert_eq!(wp.ed_ref().doc.line_defs, [ldef("LB", 12)]);
    // in Doc 2: still BTWO
    assert!(wp.switch_to(1));
    assert_eq!(pens(wp.block_buffer.as_ref().unwrap())[0], USER + 1, "the block of Doc 2 was renumbered");
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    f(&mut wp, F::Other(crate::clipboard::CLIP_PASTE));
    assert_eq!(pens(&wp.ed_ref().doc.els), [USER + 1; 8], "{:?}", wp.ed_ref().doc.els);
    f(&mut wp, F::Move);
    keys(&mut wp, "41");
    assert_eq!(pens(&wp.ed_ref().doc.els), [USER + 1; 12]);
    // into Doc 1 (no BTWO there): single lines, never LB
    assert!(wp.switch_to(0));
    wp.ed().cursor = 0;
    f(&mut wp, F::Other(crate::clipboard::CLIP_PASTE));
    assert_eq!(pens(&wp.ed_ref().doc.els), [SINGLE; 4]);
    // a BTWO of the same look there: that one; of another look: single
    crate::linefill_ui::set_line_def(&mut wp, None, ldef("btwo", 20));
    crate::linefill_ui::set_line_def(&mut wp, None, ldef("BONE", 99));
    let before = wp.ed_ref().doc.els.len();
    wp.ed().cursor = before;
    f(&mut wp, F::Move);
    keys(&mut wp, "41");
    assert_eq!(&pens(&wp.ed_ref().doc.els)[4..], [USER + 1; 4]);
    // a delete in Doc 2 itself: what came from it follows (BTWO moves
    // down to the first place)
    assert!(wp.switch_to(1));
    wp.ed().doc.els.retain(|e| !matches!(e, El::Code(_)));
    wp.ed().relayout();
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    assert_eq!(pens(wp.block_buffer.as_ref().unwrap())[0], USER);
    wp.ed().cursor = 0;
    f(&mut wp, F::Other(crate::clipboard::CLIP_PASTE));
    assert_eq!(pens(&wp.ed_ref().doc.els), [USER; 4]);
    done(&mut wp);
}

/// Review 5B, 1: the same from inside a note of Doc 1 (the note's text is
/// Doc 1): a block of Doc 2 is not touched.
#[test]
fn x5_a_delete_inside_a_note_leaves_other_documents_alone() {
    let mut wp = fresh(true);
    two_docs(&mut wp);
    let n = wp.ed_ref().doc.els.len();
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = n;
    f(&mut wp, F::Other(crate::clipboard::CLIP_COPY));
    assert!(wp.switch_to(0));
    crate::subedit::open_note(&mut wp, NoteKind::Foot, 1, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    f(&mut wp, F::Exit);
    assert!(wp.switch_to(1));
    wp.ed().cursor = 0;
    f(&mut wp, F::Other(crate::clipboard::CLIP_PASTE));
    assert_eq!(&pens(&wp.ed_ref().doc.els)[..4], [USER + 1; 4]);
    done(&mut wp);
}

/// Review 5B, 1 and 5: a tabular column kept aside (Ctrl-F4) follows a
/// delete in its own document only, and goes into another document with
/// single lines where that one has no such line style.
#[test]
fn x5_a_tabular_column_kept_aside_knows_its_document() {
    let mut wp = fresh(false);
    two_docs(&mut wp);
    // kept aside from Doc 2: a line in BTWO
    crate::colmove::BUFFER.with(|b| b.borrow_mut()[0] = Some(vec![vec![gline(Pen::of(USER + 1))]]));
    crate::carry::keep_shape(&wp, 0);
    assert!(wp.switch_to(0));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    let kept = || crate::colmove::BUFFER.with(|b| pens(&b.borrow()[0].clone().unwrap()[0]));
    assert_eq!(kept(), [USER + 1], "renumbered by a delete in another document");
    // into Doc 1: no BTWO there
    let mut rows = crate::colmove::BUFFER.with(|b| b.borrow()[0].clone().unwrap());
    crate::carry::shape_for(&wp, 0, &mut rows);
    assert_eq!(pens(&rows[0]), [SINGLE]);
    // a delete in Doc 2: follows
    assert!(wp.switch_to(1));
    wp.ed().doc.els.retain(|e| !matches!(e, El::Code(_)));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    assert_eq!(kept(), [USER]);
    let mut rows = crate::colmove::BUFFER.with(|b| b.borrow()[0].clone().unwrap());
    crate::carry::shape_for(&wp, 0, &mut rows);
    assert_eq!(pens(&rows[0]), [USER]);
    done(&mut wp);
}

// ------------------------------------------------------------ finding 2

fn delay_doc(wp: &mut Wp, held: Vec<El>) {
    let e = wp.ed();
    e.doc = Document::from_text("Before\u{c}page two\u{c}page three");
    e.doc.els.insert(0, El::Code(Code::Fmt(Fmt::Delay(1, held))));
    e.cursor = 0;
    e.relayout();
}

fn page_two(wp: &mut Wp) {
    let e = wp.ed();
    let at = e.doc.els.iter().position(|x| *x == El::Ch('p')).unwrap();
    e.cursor = at + 2;
    e.relayout();
}

fn states(wp: &mut Wp) -> Vec<Option<Border>> {
    let e = wp.ed();
    e.relayout();
    crate::borders::page_borders(&e.doc, &e.layout)
}

fn page_codes(els: &[El]) -> usize {
    let mut v = els.to_vec();
    let mut n = 0;
    each_code_in(&mut v, &mut |c| n += usize::from(matches!(c, Code::Fmt(Fmt::PageBorder(_)))));
    n
}

/// Review 5B, 2: a page border held in a `[Delay]` (left from a table
/// that is gone, or read from a 6.x file) is turned off on its own page,
/// replaced by a change there, never stacked; a Delay that holds other
/// codes too keeps them.
#[test]
fn x5_a_delayed_page_border_is_changed_on_its_own_page() {
    let mut wp = fresh(false);
    let thick = Border::from_deco(Deco::plain(THICK, 0));
    let dbl = Border::from_deco(Deco::plain(DOUBLE, 0));
    let pb = |b: Option<Border>| El::Code(Code::Fmt(Fmt::PageBorder(b)));
    // off on page 2: gone from there on, the Delay too
    delay_doc(&mut wp, vec![pb(Some(thick))]);
    assert_eq!(states(&mut wp), [None, Some(thick), Some(thick)]);
    page_two(&mut wp);
    assert_eq!(crate::borders::current_at(&wp, true), Some(thick), "the form sees it");
    crate::borders::set_page(wp.ed(), None);
    assert_eq!(states(&mut wp), [None, None, None]);
    assert!(!wp.ed_ref().doc.els.iter().any(|x| matches!(x, El::Code(Code::Fmt(Fmt::Delay(..))))));
    // Undo brings it back
    wp.ed().undo();
    assert_eq!(states(&mut wp), [None, Some(thick), Some(thick)]);
    // a change on page 2: replaced, one page border in all
    page_two(&mut wp);
    crate::borders::set_page(wp.ed(), Some(dbl));
    assert_eq!(states(&mut wp), [None, Some(dbl), Some(dbl)]);
    assert_eq!(page_codes(&wp.ed_ref().doc.els), 1);
    crate::borders::set_page(wp.ed(), Some(thick));
    assert_eq!(states(&mut wp), [None, Some(thick), Some(thick)]);
    assert_eq!(page_codes(&wp.ed_ref().doc.els), 1);
    // a Delay with other codes: only its page border goes
    let spacing = El::Code(Code::LineSpacing(200));
    delay_doc(&mut wp, vec![spacing.clone(), pb(Some(thick))]);
    page_two(&mut wp);
    crate::borders::set_page(wp.ed(), None);
    assert_eq!(states(&mut wp), [None, None, None]);
    assert_eq!(wp.ed_ref().doc.els[0], El::Code(Code::Fmt(Fmt::Delay(1, vec![spacing.clone()]))));
    // page 3: page 2 keeps it
    delay_doc(&mut wp, vec![pb(Some(thick))]);
    let at = wp.ed_ref().doc.els.iter().rposition(|x| *x == El::Ch('p')).unwrap();
    wp.ed().cursor = at + 1;
    crate::borders::set_page(wp.ed(), None);
    assert_eq!(states(&mut wp), [None, Some(thick), None]);
    done(&mut wp);
}

/// Review 5B, 2: a page that begins inside a table, with a `[Delay]`
/// there that holds other codes: the page border goes into it, a change
/// replaces it there, nothing stacks.
#[test]
fn x5_a_delay_with_other_codes_on_a_page_in_a_table() {
    let mut wp = fresh(false);
    let spacing = El::Code(Code::LineSpacing(200));
    {
        let e = wp.ed();
        e.doc = Document::from_text("Before\n");
        e.doc.els.insert(0, El::Code(Code::Fmt(Fmt::Delay(1, vec![spacing.clone()]))));
        e.doc.els.extend(crate::tables::new_table(2, 70, 4800));
        e.cursor = 0;
        e.relayout();
    }
    let e = wp.ed_ref();
    let at = e.layout.lines.iter().filter(|l| l.page == 2).nth(3).unwrap().start;
    let t = crate::tables::table_at(&e.doc.els, at).unwrap();
    let cell = t.rows.iter().flatten().copied().find(|&c| c >= at).unwrap() + 1;
    for b in [Deco::plain(THICK, 0), Deco::plain(DOUBLE, 0)] {
        wp.ed().cursor = cell;
        let b = Border::from_deco(b);
        crate::borders::set_page(wp.ed(), Some(b));
        let delays: Vec<&El> = wp.ed_ref().doc.els.iter().filter(|x| matches!(x, El::Code(Code::Fmt(Fmt::Delay(..))))).collect();
        assert_eq!(delays, [&El::Code(Code::Fmt(Fmt::Delay(1, vec![spacing.clone(), El::Code(Code::Fmt(Fmt::PageBorder(Some(b))))])))]);
        assert_eq!(states(&mut wp)[..2], [None, Some(b)]);
    }
    // off: the Delay keeps its other code
    wp.ed().cursor = cell;
    crate::borders::set_page(wp.ed(), None);
    assert_eq!(wp.ed_ref().doc.els[0], El::Code(Code::Fmt(Fmt::Delay(1, vec![spacing]))));
    assert_eq!(states(&mut wp)[..2], [None, None]);
    done(&mut wp);
}

// ------------------------------------------------------------ finding 3

/// Review 5B, 3: RTF and OpenDocument have no Delay Codes: the save line
/// names what is not kept.
#[test]
fn x5_rtf_and_odt_name_a_delayed_page_border() {
    let mut d = Document::from_text("x");
    d.els.insert(0, El::Code(Code::Fmt(Fmt::Delay(1, vec![El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(Deco::plain(THICK, 0))))))]))));
    for ext in ["rtf", "odt", "ott", "fodt"] {
        let lost = crate::borders::format_losses(std::path::Path::new(&format!("a.{ext}")), &d);
        assert_eq!(lost, ["page border in [Delay]"], "{ext}");
    }
    for ext in ["docx", "wpd", "bsw", "txt"] {
        assert!(crate::borders::format_losses(std::path::Path::new(&format!("a.{ext}")), &d).is_empty(), "{ext}");
    }
    assert!(crate::borders::format_losses(std::path::Path::new("a.rtf"), &Document::from_text("x")).is_empty());
    // Save As to RTF says so
    let mut wp = fresh(false);
    wp.ed().doc = d;
    let p = tmp("delay.rtf");
    crate::docinfo::save_as(&mut wp, &p, "rtf", None);
    assert!(wp.message.as_deref().is_some_and(|m| m.contains("not kept: page border in [Delay]")), "{:?}", wp.message);
    let _ = std::fs::remove_file(&p);
    done(&mut wp);
}

// ------------------------------------------------------------ finding 4

/// Review 5B, 4: a border style named just like the text this program
/// makes for its look (what 2.0.9 and the round before wrote for every
/// border) is a name the program made, at any length: no style of the
/// document after reading, the border keeps its look; a name of one's
/// own is a style.
#[test]
fn x5_a_made_name_in_a_wpd_is_not_a_style() {
    let look = Deco { sides: [Pen::of(DOUBLE), Pen::of(SINGLE), Pen::of(SINGLE), Pen::of(SINGLE)], ..Deco::plain(NONE, 0) };
    for (name, kept) in [(deco_text(&look), false), ("Thin Thick".to_string(), false), ("Frame".to_string(), true)] {
        let d0 = if name == "Thin Thick" { Deco::plain(THIN_THICK, 0) } else { look };
        assert!(name != "Thin Thick" || deco_text(&d0) == "Thin Thick", "{}", deco_text(&d0));
        let mut d = Document::from_text("one");
        d.deco_defs = vec![(name.clone(), d0)];
        d.els.insert(0, para(Deco { style: Some(style_ref(&name)), ..d0 }));
        let r = crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap();
        assert_eq!(!r.deco_defs.is_empty(), kept, "{name}: {:?}", r.deco_defs);
        let b: Vec<Deco> = r.els.iter().filter_map(|e| match e {
            El::Code(Code::Fmt(Fmt::ParaBorder(Some(b)))) => Some(b.deco()),
            _ => None,
        }).collect();
        assert_eq!(b.iter().map(|x| x.look()).collect::<Vec<_>>(), [d0.look()], "{name}");
        // read and written again: no style comes in
        let again = crate::stream::write(&crate::fmt_wp6::read(&crate::fmt_wp6w::write(&r)).unwrap());
        assert_eq!(again.contains("#bdef"), kept, "{name}: {again}");
    }
    // the file of the corpus (written by this program; "Thin Thick" is
    // not a name of the real 6.2, whose style is "Thin Thick Border")
    let p = std::path::Path::new("test-out/g3/lf/G3CTBL.WPD");
    if let Ok(b) = std::fs::read(p) {
        let r = crate::fmt_wp6::read(&b).unwrap();
        assert!(r.deco_defs.is_empty(), "{:?}", r.deco_defs);
        assert!(!crate::stream::write(&r).contains("#bdef"));
    }
}

// ------------------------------------------------------- findings 5, 6

/// Review 5B, 5: Graphics, Line Styles, Delete (Alt-F9 2 3 3 in the 6.2
/// interface; the same screen in 5.1) refuses a line style in use, as
/// the Line Styles list of a border box does, and asks before deleting
/// one that is not.
#[test]
fn x5_delete_line_style_refuses_one_in_use_and_asks() {
    for i62 in [false, true] {
        let mut wp = fresh(i62);
        {
            let e = wp.ed();
            e.doc = Document::from_text("x");
            e.doc.line_defs = vec![ldef("LA", 6), ldef("LB", 12)];
            e.doc.els.insert(0, gline(Pen::of(USER)));
            e.relayout();
        }
        let s = crate::linefill_ui::line_styles_screen(&wp);
        wp.push(s);
        keys(&mut wp, "31");
        assert_eq!(wp.message.as_deref(), Some(crate::border62::STYLE_IN_USE), "{i62}");
        assert_eq!(wp.ed_ref().doc.line_defs.len(), 2);
        keys(&mut wp, "32");
        assert!(screen(&wp).contains("Delete: LB?"), "{}", screen(&wp));
        keys(&mut wp, "n");
        assert_eq!(wp.ed_ref().doc.line_defs.len(), 2);
        keys(&mut wp, "32y");
        assert_eq!(wp.ed_ref().doc.line_defs, [ldef("LA", 6)], "{i62}");
        assert_eq!(pens(&wp.ed_ref().doc.els), [USER]);
        done(&mut wp);
    }
}

/// Review 5B, 5 and 6: the border styles of the document (Customize
/// Border, Border Styles of the Document; macro BorderStyleDlg): Delete
/// refuses one in use and asks first; it goes the way of the Border
/// Styles list (the borders that use it keep their look, Undo cleared
/// when codes changed).  Macro BorderStyleDelete goes that way too.
#[test]
fn x5_border_styles_deleted_the_way_of_the_list() {
    let mine = Deco::plain(DOUBLE, 0);
    let setup = |wp: &mut Wp, used: bool| {
        let e = wp.ed();
        e.doc = Document::from_text("x");
        e.doc.deco_defs = vec![("Mine".into(), mine)];
        if used {
            e.doc.els.insert(0, para(Deco { style: Some(style_ref("Mine")), ..mine }));
        }
        e.relayout();
    };
    let mut wp = fresh(false);
    setup(&mut wp, true);
    let s = crate::linefill_ui::border_named_screen("Border Styles of the Document", std::rc::Rc::new(std::cell::RefCell::new(mine)));
    wp.push(s);
    keys(&mut wp, "21");
    assert_eq!(wp.message.as_deref(), Some(crate::border62::STYLE_IN_USE));
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    done(&mut wp);
    let mut wp = fresh(false);
    setup(&mut wp, false);
    let s = crate::linefill_ui::border_named_screen("Border Styles of the Document", std::rc::Rc::new(std::cell::RefCell::new(mine)));
    wp.push(s);
    keys(&mut wp, "21");
    assert!(screen(&wp).contains("Delete: Mine?"), "{}", screen(&wp));
    keys(&mut wp, "y");
    assert!(wp.ed_ref().doc.deco_defs.is_empty());
    done(&mut wp);
    // the macro command: the border keeps its look, loses the name
    let mut w = crate::mac6_tests::wp();
    setup(&mut w, true);
    crate::mac6_tests::start(&mut w, "BorderStyleDelete(\"Mine\";0)");
    assert_eq!(crate::mac6_vm::last_error(&w), None);
    assert!(w.ed_ref().doc.deco_defs.is_empty());
    let mut els = w.ed_ref().doc.els.clone();
    let mut seen = vec![];
    each_deco_in(&mut els, &mut |d| seen.push(*d));
    assert_eq!(seen, [mine]);
}

// ------------------------------------------------------------ finding 7

/// A document with a line style Rail (a graphics line in it) and a border
/// style Frame (a paragraph border of it, its left side in Rail).
fn source_doc() -> Document {
    let mut d = Document::from_text("from the file");
    d.line_defs = vec![ldef("Unused", 3), ldef("Rail", 30)];
    let frame = Deco { sides: [Pen::of(USER + 1), Pen::of(SINGLE), Pen::of(SINGLE), Pen::of(SINGLE)], ..Deco::plain(NONE, 0) };
    d.deco_defs = vec![("Frame".into(), frame)];
    d.els.insert(0, para(Deco { style: Some(style_ref("Frame")), ..frame }));
    d.els.push(gline(Pen::of(USER + 1)));
    d
}

fn looks_of(doc: &Document) -> Vec<String> {
    let mut d = doc.clone();
    let defs = doc.line_defs.clone();
    let mut v = vec![];
    each_pen(&mut d, &mut |p| {
        v.push(match p.style {
            s if s >= USER => defs.get((s - USER) as usize).map_or("single".into(), |x| format!("{}/{:?}", x.width, x.pattern)),
            s => s.to_string(),
        })
    });
    v
}

/// Review 5B, 7: Retrieve into a document that is not empty: the line
/// and border styles the codes use come with them (under their names;
/// a name the document gives another look: the line style gets ` 2`, the
/// border keeps its look and loses the name).
#[test]
fn x5_retrieve_brings_the_line_and_border_styles() {
    let src = source_doc();
    let p = tmp("source.bsw");
    crate::fileio::save(&p, &src).unwrap();
    // a document with a Rail of another look and a Frame of another look
    let mut wp = fresh(false);
    {
        let e = wp.ed();
        e.doc = Document::from_text("here ");
        e.doc.line_defs = vec![ldef("Rail", 10)];
        e.doc.deco_defs = vec![("Frame".into(), Deco::plain(THICK, 0))];
        e.cursor = 5;
        e.relayout();
    }
    wp.retrieve(&p);
    keys(&mut wp, "y");
    let d = &wp.ed_ref().doc;
    assert_eq!(d.line_defs, [ldef("Rail", 10), ldef("Rail 2", 30)], "the look kept under a name of its own");
    assert!(!d.line_defs.iter().any(|x| x.name == "Unused"), "only what the codes use");
    assert_eq!(pens(&d.els), [USER + 1, SINGLE, SINGLE, SINGLE, USER + 1]);
    let mut els = d.els.clone();
    let mut names = vec![];
    each_deco_in(&mut els, &mut |x| names.push(x.style));
    assert_eq!(names, [None], "Frame is another look here");
    let piece: Vec<El> = d.els[5..].to_vec();
    let mut want = src.clone();
    want.els = piece;
    want.line_defs = d.line_defs.clone();
    assert_eq!(looks_of(&want), looks_of(&src));
    // a document without them: they come under their names
    let mut wp = fresh(false);
    {
        let e = wp.ed();
        e.doc = Document::from_text("here ");
        e.cursor = 5;
        e.relayout();
    }
    wp.retrieve(&p);
    keys(&mut wp, "y");
    let d = &wp.ed_ref().doc;
    assert_eq!(d.line_defs, [ldef("Rail", 30)]);
    assert_eq!(d.deco_defs.len(), 1);
    assert_eq!(d.deco_defs[0].0, "Frame");
    let mut els = d.els.clone();
    let mut names = vec![];
    each_deco_in(&mut els, &mut |x| names.push(x.style));
    assert_eq!(names, [Some("Frame")]);
    assert_eq!(pens(&d.els), [USER, SINGLE, SINGLE, SINGLE, USER]);
    let _ = std::fs::remove_file(&p);
    done(&mut wp);
}

/// Review 5B, 7: a subdocument expanded into a master document, and a
/// style library retrieved: their line styles come with their codes.
#[test]
fn x5_subdocuments_and_style_libraries_bring_their_line_styles() {
    let mut wp = fresh(false);
    wp.ed().doc = Document::from_text("master ");
    let mut sub = source_doc();
    crate::marktext::adopt_sub(&mut wp, &mut sub);
    assert_eq!(wp.ed_ref().doc.line_defs, [ldef("Rail", 30)]);
    assert_eq!(pens(&sub.els), [USER, SINGLE, SINGLE, SINGLE, USER]);
    // a style library saved with the line styles of its document
    let mut d = source_doc();
    d.styles.push(StyleDef { name: "Ruled".into(), on: vec![gline(Pen::of(USER + 1))], ..StyleDef::default() });
    let p = tmp("lib.sty");
    crate::styles::save_library_with(&p, &d.styles, &d).unwrap();
    // (earlier versions read the styles of it as before)
    assert_eq!(crate::styles::load_library(&p).unwrap(), d.styles);
    let lib = crate::styles::load_library_with(&p).unwrap();
    assert_eq!(lib.lines, d.line_defs);
    let mut wp = fresh(false);
    wp.ed().doc.line_defs = vec![ldef("Other", 7)];
    crate::styles::merge_library(&mut wp, lib, false);
    let doc = &wp.ed_ref().doc;
    assert_eq!(doc.line_defs, [ldef("Other", 7), ldef("Rail", 30)]);
    assert_eq!(pens(&doc.styles[0].on), [USER + 1]);
    let _ = std::fs::remove_file(&p);
    done(&mut wp);
}

// ------------------------------------------------------------ finding 8

/// Review 5B, 8: "Undo history cleared" also when only Redo steps were
/// dropped.
#[test]
fn x5_history_cleared_also_for_redo_only() {
    let mut wp = fresh(false);
    wp.ed().doc.line_defs = vec![ldef("LA", 6)];
    keys(&mut wp, "a");
    while wp.ed().undo() {}
    wp.message = None;
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    assert_eq!(wp.message.as_deref(), Some(crate::border62::HISTORY_CLEARED));
    assert!(!wp.ed().redo());
    done(&mut wp);
}

// ------------------------------------------------------------ finding 9

/// 2.0.9 as it read and wrote the return address (a66737f:src/settings.rs
/// and envelope.rs): the value trimmed, every `|` a line break; on saving
/// only the keys it knows.
fn read_209(text: &str) -> String {
    text.lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| k.trim() == "envelope_return").map(|(_, v)| v.trim().to_string()).last().unwrap_or_default()
}

fn shown_209(v: &str) -> String {
    v.replace('|', "\n")
}

fn write_209(v: &str) -> String {
    format!("# Blue Screen Writer 51 settings\nenvelope_return={v}\n")
}

/// Review 5B, 9: a return address with `|` or `\` is kept under a key of
/// its own; the old key holds the form 2.0.9 reads (no control
/// character, no doubled backslashes); a value 2.0.9 changed afterwards
/// wins.  The rounds new, 2.0.9, new, 2.0.9.
#[test]
fn x5_return_address_for_both_versions() {
    use crate::settings::{Settings, pack_lines, unpack_lines};
    let addr = "A | B\nC:\\dir";
    let mut s = Settings::default();
    s.envelope_return = pack_lines(addr);
    let t1 = s.text();
    assert!(!t1.contains('\u{1f}') || t1.lines().filter(|l| l.contains('\u{1f}')).all(|l| l.starts_with("envelope_return2=")), "{t1}");
    let old = read_209(&t1);
    assert_eq!(old, "A | B|C:\\dir");
    assert_eq!(shown_209(&old), "A \n B\nC:\\dir", "2.0.9: no control character, the backslash once");
    // new reads its own file
    assert_eq!(unpack_lines(&Settings::parse(&t1).envelope_return), addr);
    // 2.0.9 saves (it drops the new key); new reads the old form
    let t2 = write_209(&old);
    let back = unpack_lines(&Settings::parse(&t2).envelope_return);
    assert_eq!(back, "A \n B\nC:\\dir");
    // new writes again (what it read), 2.0.9 reads it the same
    let mut s3 = Settings::parse(&t2);
    s3.envelope_return = pack_lines(&back);
    let t3 = s3.text();
    assert_eq!(shown_209(&read_209(&t3)), back);
    // 2.0.9 changed the old key while the new one is still there: the old wins
    let t4 = t1.replace("envelope_return=A | B|C:\\dir", "envelope_return=Maria|Street 1");
    assert_ne!(t4, t1);
    assert_eq!(unpack_lines(&Settings::parse(&t4).envelope_return), "Maria\nStreet 1");
    // a value without `|` and `\`: one key, as 2.0.9 wrote it
    let mut s5 = Settings::default();
    s5.envelope_return = pack_lines("Maria\nStreet 1");
    let t5 = s5.text();
    assert!(t5.contains("envelope_return=Maria|Street 1\n") && !t5.contains("envelope_return2"), "{t5}");
    // a value of the round before (the mark in the old key) still reads
    assert_eq!(unpack_lines(&Settings::parse("envelope_return=\u{1f}A \\| B\n").envelope_return), "A | B");
}

// ----------------------------------------------------------- finding 10

/// Review 5B, 10: the file name with its path (`[Filename;Path]`) as it
/// shows is not read as text: write, read, write is stable however long
/// the path (the text grew by the name at every save).
#[test]
fn x5_file_name_text_does_not_pile_up() {
    let long = format!("C:\\{}\\deeper folder\\G2FC1.WPD", "a long folder name ".repeat(6).trim());
    assert!(long.chars().count() > 100);
    let mut d = Document::from_text("before  after");
    d.els.insert(7, El::Code(Code::Fmt(Fmt::FileName { path: true })));
    d.els.insert(8, El::Code(Code::Fmt(Fmt::FileName { path: false })));
    d.file_path = long.clone();
    let b1 = crate::fmt_wp6w::write(&d);
    let mut r = crate::fmt_wp6::read(&b1).unwrap();
    assert_eq!(r.els, d.els, "no text of the name read");
    r.file_path = long.clone();
    let b2 = crate::fmt_wp6w::write(&r);
    assert_eq!(b1.len(), b2.len());
    // the files of the corpus that grew
    for n in ["test-out/g2/f/G2FC1.WPD", "test-out/g2/f/G2FC2.WPD"] {
        let Ok(b) = std::fs::read(n) else { continue };
        let mut a = crate::fmt_wp6::read(&b).unwrap();
        a.file_path = long.clone();
        let w1 = crate::fmt_wp6w::write(&a);
        let mut a2 = crate::fmt_wp6::read(&w1).unwrap();
        assert_eq!(a2.els, a.els, "{n}");
        a2.file_path = long.clone();
        assert_eq!(crate::fmt_wp6w::write(&a2).len(), w1.len(), "{n}");
    }
}

// ======================================================= review 6B (X8)

/// The file with its `#id` line left out (it differs on every save).
fn no_id(p: &std::path::Path) -> String {
    std::fs::read_to_string(p).unwrap().lines().filter(|l| !l.starts_with("#id")).collect::<Vec<_>>().join("\n")
}

/// A subdocument with `Unused` and `Rail`, two paragraph borders in Rail.
fn rail_sub() -> Document {
    let mut d = Document::from_text("one\ntwo\n");
    d.line_defs = vec![ldef("Unused", 3), ldef("Rail", 30)];
    d.els.insert(4, para(all_in(Pen::of(USER + 1))));
    d.els.insert(0, para(all_in(Pen::of(USER + 1))));
    d
}

/// Alt-F5 in either interface: the subdocument code, Expand, Condense
/// with Save.
fn sub_keys(wp: &mut Wp, i62: bool, step: usize, name: &str) {
    f(wp, F::MarkText);
    match (i62, step) {
        (false, 0) => {
            keys(wp, &format!("2{name}"));
            f(wp, F::Enter);
        }
        (true, 0) => {
            keys(wp, &format!("33{name}"));
            f(wp, F::Enter);
        }
        (false, 1) => keys(wp, "63"),
        (true, 1) => keys(wp, "31"),
        (false, _) => keys(wp, "64y"),
        (true, _) => keys(wp, "32y"),
    }
    wp.close_menus();
}

/// Review 6B, 1: Expand, then Condense with Save writes the subdocument
/// with its own line styles: nothing edited, the file is what 2.0.9
/// leaves (its codes and list as they were); with an edit and a master
/// document with line styles of its own, the looks are right after
/// reload, and Initial Codes stay out of the text.  Both interfaces.
#[test]
fn x8_condense_writes_the_subdocument_with_its_own_line_styles() {
    for i62 in [false, true] {
        for master_defs in [vec![], vec![ldef("Rail", 10), ldef("Mine", 50)]] {
            let sub = tmp("sub1.bsw");
            let mut s = rail_sub();
            s.initial_codes = vec![El::Code(Code::Fmt(Fmt::LnHeight(Some(300)))), para(all_in(Pen::of(USER + 1)))];
            crate::fileio::save(&sub, &s).unwrap();
            // what 2.0.9 leaves: the subdocument loaded and saved again
            let want = tmp("want.bsw");
            crate::fileio::save(&want, &crate::fileio::load(&sub).unwrap()).unwrap();
            let mut wp = fresh(i62);
            {
                let e = wp.ed();
                e.doc = Document::from_text("master ");
                e.doc.line_defs = master_defs.clone();
                e.path = Some(tmp("master.bsw"));
                e.cursor = 7;
                e.relayout();
            }
            sub_keys(&mut wp, i62, 0, "sub1.bsw");
            sub_keys(&mut wp, i62, 1, "");
            let before: Vec<u8> = pens(&wp.ed_ref().doc.els);
            assert!(before.len() >= 8, "{i62} expanded: {:?}", wp.ed_ref().doc.els);
            sub_keys(&mut wp, i62, 2, "");
            assert_eq!(no_id(&sub), no_id(&want), "{i62} {master_defs:?}: nothing edited, the file as 2.0.9 leaves it");
            // an edit: a line in the master's own Mine (or Rail of the
            // master) put in the subdocument's text
            sub_keys(&mut wp, i62, 1, "");
            {
                let e = wp.ed();
                let at = e.doc.els.iter().position(|x| matches!(x, El::Ch('t'))).unwrap();
                let k = e.doc.line_defs.len() as u8 - 1;
                e.doc.els.insert(at, gline(Pen::of(USER + k)));
                e.relayout();
            }
            let master = wp.ed_ref().doc.clone();
            sub_keys(&mut wp, i62, 2, "");
            let back = crate::fileio::load(&sub).unwrap();
            assert_eq!(back.initial_codes, s.initial_codes, "{i62}");
            assert!(!back.els.iter().any(|x| matches!(x, El::Code(Code::Fmt(Fmt::LnHeight(_))))), "{i62}: Initial Codes not in the text");
            assert_eq!(&back.line_defs[..2], &s.line_defs[..], "{i62}: its own list first, unchanged");
            let lb = looks_of(&back);
            // the master's look of every pen of the subdocument's text
            let sub_part: Vec<El> = {
                let st = master.els.iter().position(|x| matches!(x, El::Code(Code::Mark(Mark::SubdocStart(_))))).unwrap();
                let en = master.els.iter().position(|x| matches!(x, El::Code(Code::Mark(Mark::SubdocEnd(_))))).unwrap();
                master.els[st + 1..en].to_vec()
            };
            let mut m2 = master.clone();
            m2.els = sub_part;
            assert_eq!(lb, looks_of(&m2), "{i62} {master_defs:?}: the looks after reload");
            done(&mut wp);
            for p in [sub, want] {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

/// Review 6B, 2: a line style of another look under a name the document
/// has is added once, however often it comes (`Rail 2` reused).
#[test]
fn x8_a_clashing_line_style_is_added_once() {
    let mut src = Document::from_text("x");
    src.line_defs = vec![ldef("Rail", 30)];
    src.els.push(gline(Pen::of(USER)));
    let p = tmp("rail.bsw");
    crate::fileio::save(&p, &src).unwrap();
    let mut wp = fresh(false);
    {
        let e = wp.ed();
        e.doc = Document::from_text("here ");
        e.doc.line_defs = vec![ldef("Rail", 10)];
        e.cursor = 5;
        e.relayout();
    }
    for _ in 0..3 {
        wp.retrieve(&p);
        keys(&mut wp, "y");
    }
    let d = &wp.ed_ref().doc;
    assert_eq!(d.line_defs, [ldef("Rail", 10), ldef("Rail 2", 30)]);
    assert_eq!(pens(&d.els), [USER + 1; 3]);
    // brought back to a document of the first look: its own Rail again
    let mut back = Document::from_text("");
    back.line_defs = vec![ldef("Rail", 30)];
    let mut els = d.els.clone();
    let (l, _) = crate::carry::adopt_defs(&back, &d.line_defs, &d.deco_defs, &mut els);
    assert!(l.is_empty());
    assert_eq!(pens(&els), [USER; 3]);
    let _ = std::fs::remove_file(&p);
    done(&mut wp);
}

/// A document in front with line styles HA and HB, the cursor after
/// "here ".
fn ha_hb(i62: bool) -> Wp {
    let mut wp = fresh(i62);
    let e = wp.ed();
    e.doc = Document::from_text("here ");
    e.doc.line_defs = vec![ldef("HA", 6), ldef("HB", 12)];
    e.cursor = 5;
    e.relayout();
    wp
}

/// The looks of what came in after "here ".
fn came_in(wp: &Wp) -> Vec<String> {
    let mut d = wp.ed_ref().doc.clone();
    d.els.drain(..5);
    looks_of(&d)
}

/// Review 6B, 3: the other ways in bring the line and border styles of
/// their file (6.2 Open into the current document, the macro command
/// FileRetrieve, Merge with a form from a file); Block Save and Append
/// write the ones their codes use into the file.  Without line styles
/// of its own a file is written as before.
#[test]
fn x8_every_way_in_and_out_brings_the_line_styles() {
    let src = source_doc();
    let want = looks_of(&src);
    let p = tmp("form.bsw");
    crate::fileio::save(&p, &src).unwrap();
    // 6.2 Open box, Retrieve into Current Document
    let mut wp = ha_hb(true);
    crate::open62::open_file(&mut wp, &p, 1);
    assert_eq!(came_in(&wp), want, "6.2 Open");
    assert_eq!(wp.ed_ref().doc.line_defs[2], ldef("Rail", 30));
    done(&mut wp);
    // macro FileRetrieve
    let mut wp = ha_hb(false);
    let h = crate::mac6c::lookup("fileretrieve").unwrap();
    // (a macro reaches only the folder of its test)
    let pm = crate::mac6c::sandbox::dir().join("form.bsw");
    crate::fileio::save(&pm, &src).unwrap();
    let a = crate::mac6_vm::Args { v: vec![crate::mac6::Val::Str(pm.display().to_string())], unit: 1200.0 };
    let r = h(&mut wp, &a);
    assert!(r.is_ok(), "{:?}", r.err());
    assert_eq!(came_in(&wp), want, "FileRetrieve");
    done(&mut wp);
    // Merge, the form from a file (into a document with text, and into
    // an empty one)
    let mut wp = ha_hb(false);
    crate::merge::start_merge(&mut wp, &p.display().to_string(), "");
    assert_eq!(came_in(&wp), want, "Merge");
    let mut wp2 = fresh(false);
    crate::merge::start_merge(&mut wp2, &p.display().to_string(), "");
    assert_eq!(looks_of(&wp2.ed_ref().doc), want, "Merge into an empty document");
    done(&mut wp);
    // Block Save: a new file with the line and border styles of the block
    let mut wp = fresh(false);
    {
        let e = wp.ed();
        e.doc = src.clone();
        e.cursor = 0;
        e.relayout();
    }
    f(&mut wp, F::Block);
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    f(&mut wp, F::Save);
    let out = tmp("part.bsw");
    keys(&mut wp, &out.display().to_string());
    f(&mut wp, F::Enter);
    let back = crate::fileio::load(&out).unwrap();
    assert_eq!(back.line_defs, [ldef("Rail", 30)], "Block Save");
    assert_eq!(back.deco_defs.len(), 1);
    assert_eq!(looks_of(&back), want);
    // Append: to a new file, then to a file with a Rail of another look
    let new = tmp("app_new.bsw");
    let _ = std::fs::remove_file(&new);
    crate::fileio::append(&new, &src.els, &src).unwrap();
    let back = crate::fileio::load(&new).unwrap();
    assert_eq!(back.line_defs, [ldef("Rail", 30)], "Append to a new file");
    assert_eq!(looks_of(&back), want);
    let mut old = Document::from_text("old");
    old.line_defs = vec![ldef("Rail", 10)];
    old.els.push(gline(Pen::of(USER)));
    let have = tmp("app_old.bsw");
    crate::fileio::save(&have, &old).unwrap();
    for _ in 0..2 {
        crate::fileio::append(&have, &src.els, &src).unwrap();
    }
    let back = crate::fileio::load(&have).unwrap();
    assert_eq!(back.line_defs, [ldef("Rail", 10), ldef("Rail 2", 30)], "Append to a file: once");
    let mut tail = back.clone();
    tail.els.drain(..old.els.len());
    assert_eq!(looks_of(&tail), [want.clone(), want.clone()].concat());
    // without line styles: as before
    let plain = Document::from_text("plain text\n");
    let a = tmp("plain_a.bsw");
    let b = tmp("plain_b.bsw");
    crate::fileio::save(&a, &Document { els: plain.els.clone(), ..Document::new() }).unwrap();
    crate::fileio::save(&b, &crate::carry::doc_of(&wp.ed_ref().doc, plain.els.clone())).unwrap();
    assert_eq!(no_id(&a), no_id(&b));
    done(&mut wp);
    for x in [p, out, new, have, a, b] {
        let _ = std::fs::remove_file(x);
    }
}

/// Review 6B, 6: a border style in use is not deleted, and the 5.1
/// Customize form and the 6.2 Border Styles list say so (as the Line
/// Styles list does).
#[test]
fn x8_a_border_style_in_use_says_so() {
    // 5.1: a paragraph border saved as Mine, then Delete on it
    let mut wp = fresh(false);
    keys(&mut wp, "text");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "72C13N1Mine");
    f(&mut wp, F::Enter);
    for _ in 0..3 {
        f(&mut wp, F::Exit);
    }
    wp.close_menus();
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1, "{}", screen(&wp));
    f(&mut wp, F::Graphics);
    keys(&mut wp, "72CN21");
    assert_eq!(wp.message.as_deref(), Some(crate::border62::STYLE_IN_USE));
    assert!(screen(&wp).lines().last().unwrap().starts_with(crate::border62::STYLE_IN_USE), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    // (until the next key)
    f(&mut wp, F::Down);
    assert!(screen(&wp).lines().last().unwrap().starts_with("Selection"), "{}", screen(&wp));
    done(&mut wp);
    // 6.2: Graphics, Borders, Styles: Mine in use, Delete
    let mut wp = fresh(true);
    let mine = Deco::plain(DOUBLE, 0);
    {
        let e = wp.ed();
        e.doc = Document::from_text("x");
        e.doc.deco_defs = vec![("Mine".into(), mine)];
        e.doc.els.insert(0, para(Deco { style: Some(style_ref("Mine")), ..mine }));
        e.relayout();
    }
    f(&mut wp, F::Graphics);
    keys(&mut wp, "34NMine");
    f(&mut wp, F::Enter);
    keys(&mut wp, "4");
    assert_eq!(wp.message.as_deref(), Some(crate::border62::STYLE_IN_USE), "{}", screen(&wp));
    assert!(screen(&wp).contains(crate::border62::STYLE_IN_USE), "{}", screen(&wp));
    assert!(screen(&wp).contains("Border Styles") && !screen(&wp).contains("Delete: Mine?"), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    done(&mut wp);
}

fn ks(wp: &mut Wp, seq: &[Result<F, &str>]) {
    for k in seq {
        match k {
            Ok(x) => f(wp, x.clone()),
            Err(s) => keys(wp, s),
        }
    }
}

/// Review 6B, 4: a rectangle through the start of a table is refused
/// (as a tabular column is), and the table edit that stopped the
/// program on a table cut apart finds nothing to stop at.  The recipes
/// of the review in both interfaces.
#[test]
fn x8_a_rectangle_through_a_table_is_refused() {
    use F::*;
    let mut wp = fresh(false);
    ks(&mut wp, &[Err("Before qq table."), Ok(Enter), Ok(ColumnsTable), Err("21"), Err("2"), Ok(Enter), Err("2"), Ok(Enter), Ok(Exit)]);
    ks(&mut wp, &[Err("qq0"), Ok(Tab), Err("qq1"), Ok(Tab), Err("qq2"), Ok(Tab), Err("qq3"), Ok(Home), Ok(Home), Ok(Down), Err("After the table."), Ok(Enter)]);
    let tbl = |wp: &Wp| wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::TblDef { .. }))).count();
    assert_eq!(tbl(&wp), 1, "{}", screen(&wp));
    ks(&mut wp, &[Ok(Home), Ok(Home), Ok(Up), Ok(SearchFwd), Err("qq"), Ok(SearchFwd), Ok(Down), Ok(Block), Ok(PgDn), Ok(Move), Err("3")]);
    assert_eq!(wp.message.as_deref(), Some("ERROR: A table has cells, not rectangles (Table Edit moves them)"), "{}", screen(&wp));
    let before = wp.ed_ref().doc.els.clone();
    ks(&mut wp, &[Ok(Enter), Ok(SearchFwd), Ok(SearchFwd), Ok(Down), Ok(ColumnsTable), Ok(Move), Err("33")]);
    wp.close_menus();
    assert_eq!(tbl(&wp), 1);
    let _ = before;
    done(&mut wp);
    // 6.2: on a table, Table Edit, F7, Block, Ctrl-Right, Ctrl-F4 r 2 …
    let mut wp = fresh(true);
    ks(&mut wp, &[Err("Before qq table."), Ok(Enter), Ok(ColumnsTable), Err("21"), Err("2"), Ok(Enter), Err("2"), Ok(Enter), Ok(Exit)]);
    wp.close_menus();
    ks(&mut wp, &[Err("qq0"), Ok(Tab), Err("qq1"), Ok(Home), Ok(Home), Ok(Up)]);
    let n = tbl(&wp);
    ks(&mut wp, &[Ok(Other(crate::keys::K62_TABLE_EDIT)), Ok(Exit), Ok(Block), Ok(WordRight), Ok(Move), Err("r2"), Ok(Enter), Ok(SearchFwd), Ok(SearchFwd), Ok(Right), Ok(Other(crate::keys::K62_TABLE_EDIT)), Ok(Del), Ok(Exit)]);
    wp.close_menus();
    assert_eq!(tbl(&wp), n);
    done(&mut wp);
}

/// Re-check of review 6B: Table Create with the cursor in a cell (6.2)
/// put a hard return into the cell and made no table.  It is refused and
/// nothing changes.
#[test]
fn x8_table_create_inside_a_cell_changes_nothing() {
    use F::*;
    let mut wp = fresh(true);
    ks(&mut wp, &[Ok(ColumnsTable), Err("21"), Err("2"), Ok(Enter), Err("2"), Ok(Enter), Ok(Exit)]);
    wp.close_menus();
    ks(&mut wp, &[Err("q"), Ok(Tab), Err("q4"), Ok(Left)]);
    let before = wp.ed_ref().doc.els.clone();
    ks(&mut wp, &[Ok(ColumnsTable), Err("21"), Err("2"), Ok(Enter), Err("2"), Ok(Enter), Ok(Exit)]);
    assert_eq!(wp.message.as_deref(), Some("ERROR: A table cannot be created inside a table"), "{}", screen(&wp));
    wp.close_menus();
    assert_eq!(wp.ed_ref().doc.els, before);
    done(&mut wp);
}

struct Rng(u64);
impl Rng {
    fn n(&mut self, k: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % k.max(1)
    }
}

/// Review 6B, 4: every kind of block through a table (ordinary block
/// moved and copied, tabular column, rectangle, deleted), a table file
/// retrieved into a line of text, then the table edited (rows, columns,
/// a block of cells moved, copied, deleted, joined): never a stop.
/// Both interfaces; `X8_SEQS` scripts each (default 120).
#[test]
fn x8_battery_of_blocks_through_tables() {
    use F::*;
    let seqs: u64 = std::env::var("X8_SEQS").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
    let tf = tmp("table.bsw");
    {
        let mut wp = fresh(false);
        ks(&mut wp, &[Ok(ColumnsTable), Err("21"), Err("3"), Ok(Enter), Err("2"), Ok(Enter), Ok(Exit)]);
        wp.close_menus();
        ks(&mut wp, &[Err("t0"), Ok(Tab), Err("t1"), Ok(Tab), Err("t2")]);
        crate::fileio::save(&tf, &wp.ed_ref().doc).unwrap();
        done(&mut wp);
    }
    let nav = [Up, Down, Left, Right, Home, End, WordRight, PgDn, PgUp, Tab];
    let mut stopped = vec![];
    // (steps after which a table was not whole: start and end codes apart)
    let cut = std::cell::Cell::new(0usize);
    for i62 in [false, true] {
        for seed in 0..seqs {
            let mut r = Rng(seed * 7919 + 13 + i62 as u64);
            let mut log: Vec<String> = vec![];
            let tf = tf.clone();
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut wp = fresh(i62);
                ks(&mut wp, &[Err("Before qq table."), Ok(Enter), Ok(ColumnsTable), Err("21"), Err("2"), Ok(Enter), Err("2"), Ok(Enter), Ok(Exit)]);
                wp.close_menus();
                ks(&mut wp, &[Err("qq0"), Ok(Tab), Err("qq1"), Ok(Tab), Err("qq2"), Ok(Tab), Err("qq3"), Ok(Home), Ok(Home), Ok(Down), Err("After the table."), Ok(Enter)]);
                for _ in 0..6 {
                    let go = |wp: &mut Wp, r: &mut Rng, log: &mut Vec<String>| {
                        for _ in 0..1 + r.n(5) {
                            let k = nav[r.n(nav.len() as u64) as usize].clone();
                            log.push(format!("{k:?}"));
                            f(wp, k);
                        }
                    };
                    go(&mut wp, &mut r, &mut log);
                    let op = r.n(7);
                    log.push(format!("op{op}"));
                    match op {
                        0..=3 => {
                            f(&mut wp, Block);
                            go(&mut wp, &mut r, &mut log);
                            f(&mut wp, Move);
                            // 1 Block (Move, Copy), 2 Tabular Column, 3 Rectangle
                            let what = ["1", "2", "3"][r.n(3) as usize];
                            let how = if op == 3 { "3" } else { ["1", "2"][r.n(2) as usize] };
                            log.push(format!("{what}{how}"));
                            keys(&mut wp, what);
                            keys(&mut wp, how);
                            if how == "3" {
                                keys(&mut wp, "y");
                            }
                            wp.close_menus();
                            go(&mut wp, &mut r, &mut log);
                            f(&mut wp, Enter);
                        }
                        4 => {
                            wp.retrieve(&tf);
                            keys(&mut wp, "y");
                        }
                        _ => {
                            // table edit
                            if i62 {
                                f(&mut wp, Other(crate::keys::K62_TABLE_EDIT));
                            } else {
                                f(&mut wp, ColumnsTable);
                            }
                            for _ in 0..1 + r.n(4) {
                                let t = r.n(9);
                                log.push(format!("t{t}"));
                                match t {
                                    0 => ks(&mut wp, &[Ok(Move), Err("33")]),
                                    1 => ks(&mut wp, &[Ok(Move), Err("23")]),
                                    2 => ks(&mut wp, &[Ok(Move), Err("12"), Ok(Down), Ok(Move), Err("4")]),
                                    3 => ks(&mut wp, &[Ok(Del), Err("1"), Ok(Enter)]),
                                    4 => ks(&mut wp, &[Ok(Del), Err("2"), Ok(Enter)]),
                                    5 => ks(&mut wp, &[Ok(Typeover), Err("1"), Ok(Enter)]),
                                    6 => ks(&mut wp, &[Ok(Block), Ok(Right), Err("jy")]),
                                    7 => ks(&mut wp, &[Ok(Right), Ok(Down)]),
                                    _ => ks(&mut wp, &[Ok(Move), Err("13")]),
                                }
                            }
                            f(&mut wp, Exit);
                            wp.close_menus();
                        }
                    }
                    wp.close_menus();
                    let _ = screen(&wp);
                    let els = &wp.ed_ref().doc.els;
                    let defs = els.iter().filter(|e| matches!(e, El::Code(Code::TblDef { .. }))).count();
                    let offs = els.iter().filter(|e| matches!(e, El::Code(Code::TblOff))).count();
                    if defs != offs {
                        cut.set(cut.get() + 1);
                        if std::env::var("X8_SHOW").is_ok() {
                            eprintln!("NOTWHOLE {i62} {seed}: {}\n  {}", log.join(" "), crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
                        }
                    }
                }
                done(&mut wp);
            }));
            if res.is_err() {
                stopped.push(format!("{i62} {seed}: {}", log.join(" ")));
                crate::dlg::set(false);
            }
        }
    }
    let _ = std::fs::remove_file(&tf);
    eprintln!("x8 battery: {} scripts, {} steps with a table not whole", 2 * seqs, cut.get());
    assert!(stopped.is_empty(), "{} of {}:\n{}", stopped.len(), 2 * seqs, stopped.join("\n"));
    assert_eq!(cut.get(), 0, "a table cut apart (X8_SHOW=1 shows the scripts)");
}

/// Review 6B, 5: Block with Undo, Redo, a delete and Undelete as 2.0.9
/// left it (the anchor is not moved to the cursor when the text behind
/// it goes for a while): 144 key scripts with what the 2.0.9 program
/// gave (`--like 51`/`62`, `--keys`, `--dump`: cursor and codes) in
/// `x8r210_block209.txt`; where 2.0.9 stopped, nothing stops now.
#[test]
fn x8_block_with_undo_redo_and_deletes_as_2_0_9() {
    // (ten lines have the cursor of 2.0.14: Bold on a block made backward
    // leaves it at the start of the block, measured on 5.1 and 6.2)
    let data = include_str!("x8r210_block209.txt");
    let (mut same, mut stops, mut diff) = (0, 0, vec![]);
    for line in data.lines().filter(|l| !l.trim().is_empty()) {
        let v: Vec<&str> = line.split('\t').collect();
        let (like, script, cursor, codes) = (v[0], v[1], v[2], v[3]);
        let got = std::panic::catch_unwind(|| {
            let mut wp = fresh(like == "62");
            let mut st = wp.settings.clone();
            crate::compat::set_all(&mut st, like == "62");
            st.apply(&mut wp);
            crate::pump(&mut wp);
            wp.after_edit();
            for k in crate::script_keys(script) {
                let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
                wp.draw(&mut g);
                crate::dispatch_key(&mut wp, k);
                crate::pump(&mut wp);
                wp.after_edit();
            }
            let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let c = g.cursor.map(|(c, r)| format!("cursor col {c} row {r}")).unwrap_or_default();
            let s = crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
            done(&mut wp);
            (c, s)
        });
        crate::dlg::set(false);
        let Ok((c, s)) = got else {
            diff.push(format!("{like} {script}: stops"));
            continue;
        };
        if cursor == "PANIC" {
            stops += 1;
        } else if (c.as_str(), s.as_str()) == (cursor, codes) {
            same += 1;
        } else {
            diff.push(format!("{like} {script}\n   2.0.9: {cursor} {codes}\n   now:   {c} {s}"));
        }
    }
    eprintln!("x8 block: {same} as 2.0.9, {stops} where 2.0.9 stopped, {} differ", diff.len());
    assert!(diff.is_empty(), "{}", diff.join("\n"));
    assert_eq!(same + stops, 144);
}
