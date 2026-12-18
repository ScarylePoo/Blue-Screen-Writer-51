//! Round 2.0.10 (X3): review 4B on the borders and line styles: the look
//! stored in a code is what a border is (its style's name only a link),
//! the line and border styles of the whole document (notes, headers,
//! boxes, tables, Initial Codes, also from inside a note), Undo and the
//! styles, a page border on a page that begins inside a table, old files,
//! the note number, and a battery of random sequences.

use crate::doc::*;
use crate::fmt::{Border, ColBorder, ColSides, Fmt};
use crate::keys::{Func as F, Input};
use crate::linefill::*;
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn fresh(text: &str, i62: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(i62);
    wp.settings.interface = if i62 { "62" } else { "51" }.into();
    for c in text.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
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

// ------------------------------------------------------------ helpers

fn pen_look(defs: &[LineDef], p: Pen) -> String {
    if p.style >= USER {
        match defs.get((p.style - USER) as usize) {
            Some(d) => format!("L{:?}/{}:{:?}", d.pattern, d.width, p.color),
            None => format!("{SINGLE}:{:?}", p.color),
        }
    } else {
        format!("{}:{:?}", p.style, p.color)
    }
}

fn deco_look(defs: &[LineDef], d: &Deco) -> String {
    let sides: Vec<String> = d.sides.iter().map(|p| pen_look(defs, *p)).collect();
    format!("{sides:?} {:?}", Deco { sides: [Pen::OFF; 4], style: None, ..*d })
}

/// What a document's borders and lines look like (on the screen and on
/// paper): every one, wherever it is, by what its line styles are.
fn looks(doc: &Document) -> Vec<String> {
    let mut d = doc.clone();
    let defs = doc.line_defs.clone();
    let mut v = vec![];
    each_code(&mut d, &mut |c| match c {
        Code::GLine(l) => v.push(format!("G{}", pen_look(&defs, l.pen))),
        Code::Fmt(Fmt::ParaBorder(b)) => v.push(format!("P{}", b.map_or("-".into(), |b| deco_look(&defs, &b.deco())))),
        Code::Fmt(Fmt::PageBorder(b)) => v.push(format!("Q{}", b.map_or("-".into(), |b| deco_look(&defs, &b.deco())))),
        Code::Fmt(Fmt::ColBorder(b)) => v.push(format!("C{}", b.map_or("-".into(), |b| format!("{:?}{}", b.sides, deco_look(&defs, &b.b.deco()))))),
        Code::Fmt(Fmt::Delay(n, _)) => v.push(format!("D{n}")),
        _ => {}
    });
    v
}

/// Pens with no line style of the document behind them.
fn dangling(doc: &Document) -> Vec<String> {
    let mut d = doc.clone();
    let n = doc.line_defs.len();
    let mut v = vec![];
    let mut see = |p: &mut Pen| {
        if p.style >= USER && (p.style - USER) as usize >= n {
            v.push(format!("{p:?}"));
        }
    };
    each_pen(&mut d, &mut see);
    each_def_pen(&mut d, &mut see);
    v
}

/// Borders that name a style the document does not have, or has with
/// another look.
fn mismatched(doc: &Document) -> Vec<String> {
    let mut d = doc.clone();
    let defs = doc.deco_defs.clone();
    let mut v = vec![];
    each_deco(&mut d, &mut |x| {
        if let Some(n) = x.style {
            if !defs.iter().any(|s| s.0.eq_ignore_ascii_case(n) && s.1.look() == x.look()) {
                v.push(format!("{n}: {x:?}"));
            }
        }
    });
    v
}

/// The file as version 2.0.9 reads it: the names behind the borders are
/// not there for it (it reads the look stored in the code).
fn as_209(s: &str) -> Document {
    crate::stream::read_raw(&strip_names(s)).unwrap().0
}

/// The file without the names behind the borders (`:N` and the name in
/// hexadecimal), as 2.0.9 wrote it.
fn strip_names(s: &str) -> String {
    let mut out = String::new();
    for l in s.lines() {
        if l.starts_with('t') {
            out.push_str(l);
        } else {
            let mut rest = l;
            while let Some(k) = rest.find(":N") {
                out.push_str(&rest[..k]);
                let tail = &rest[k + 2..];
                let n = tail.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(tail.len());
                rest = &tail[n..];
            }
            out.push_str(rest);
        }
        out.push('\n');
    }
    out
}

/// Save and read back: what is on the screen before is what is there
/// after, in this version and (the looks) in 2.0.9.
fn reload(doc: &Document, why: &str) -> Document {
    assert!(dangling(doc).is_empty(), "{why}: dangling before saving {:?}", dangling(doc));
    assert!(mismatched(doc).is_empty(), "{why}: mismatched before saving {:?}", mismatched(doc));
    let s = crate::stream::write(doc);
    let r = crate::stream::read(&s).unwrap();
    assert_eq!(looks(&r), looks(doc), "{why}: looks after reload\n{s}");
    assert_eq!(r.els, doc.els, "{why}: text after reload\n{s}");
    assert_eq!(r.initial_codes, doc.initial_codes, "{why}: initial codes after reload");
    assert_eq!(looks(&as_209(&s)), looks(doc), "{why}: looks in 2.0.9\n{s}");
    r
}

fn para(d: Deco) -> El {
    El::Code(Code::Fmt(Fmt::ParaBorder(Some(Border::from_deco(d)))))
}

fn named(n: &str, d: Deco) -> Deco {
    Deco { style: Some(style_ref(n)), ..d }
}

fn ldef(name: &str, width: i32) -> LineDef {
    LineDef { name: name.into(), pattern: vec![], width }
}

fn all_borders(doc: &Document) -> Vec<Deco> {
    let mut d = doc.clone();
    let mut v = vec![];
    each_deco(&mut d, &mut |x| v.push(*x));
    v
}

fn ctrl(wp: &mut Wp, c: char) {
    wp.input(Input::Func(F::CtrlLetter(c)));
}

// ------------------------------- 1. nested texts read as they are written

/// A document whose line styles are used in every kind of text a code
/// can hold: a header, a footnote, a box's text and caption, a style's
/// codes, delayed codes, Initial Codes, a table and a box's border.
fn nested_doc() -> Document {
    use crate::gfx::{BoxKind, GBox, GLine};
    let mut d = Document::from_text("main text");
    d.line_defs = vec![ldef("LA", 60), ldef("LB", 20)];
    let la = Pen::of(USER);
    let lb = Pen::of(USER + 1);
    let gl = |p: Pen| El::Code(Code::GLine(GLine { pen: p, ..GLine::new(false, 7800) }));
    let sides = Deco { sides: [lb, Pen::of(SINGLE), Pen::of(SINGLE), Pen::of(SINGLE)], ..Deco::plain(NONE, 0) };
    d.els.insert(0, El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: vec![El::Ch('H'), gl(la)] }));
    d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: vec![para(sides), El::Ch('n')] }));
    let mut b = GBox::new(BoxKind::Text);
    b.text = vec![gl(lb), El::Ch('t')];
    b.caption = vec![para(sides)];
    b.x.deco = Some(Deco { sides: [la; 4], ..Deco::plain(NONE, 0) });
    d.els.push(El::Code(Code::GBox(Box::new(b))));
    d.els.push(El::Code(Code::Fmt(Fmt::Delay(1, vec![El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(sides)))))]))));
    d.initial_codes.push(gl(lb));
    d.styles.push(StyleDef { name: "S".into(), on: vec![gl(la)], ..StyleDef::default() });
    let mut t = crate::tables::new_table(2, 1, 4800);
    let at = t.iter().position(|e| matches!(e, El::Code(Code::Cell))).unwrap() + 1;
    t.insert(at, El::Code(Code::TblX(crate::tables::tblx::TblX::Look(crate::tables::tblx::LookX { pens: [Some(lb), None, Some(la), None], fill: None }))));
    d.els.extend(t);
    d
}

/// Review 4B, 1: a line style of the document's own inside a header, a
/// footnote, a box, a style, delayed codes, Initial Codes or a table
/// keeps its line style when the file is read again (2.0.9 kept it; the
/// repair of line style numbers made every one of them single).
#[test]
fn x3_line_styles_in_nested_texts_survive_a_reload() {
    let d = nested_doc();
    let s = crate::stream::write(&d);
    let r = crate::stream::read(&s).unwrap();
    assert_eq!(looks(&r), looks(&d), "{s}");
    assert_eq!(r.els, d.els);
    assert_eq!(r.initial_codes, d.initial_codes);
    assert_eq!(r.styles, d.styles);
    // the reviewer's recipe as text: a header rule in line style LA
    let file = "#WPSTREAM 1\n#ldef|LA|60|\nkHF|0|1|tHead\\nkGLine\\p0\\p3\\p0\\p0\\p0\\p7800\\p16\\p100\\p16\\p0\ntx\n";
    let r = crate::stream::read(file).unwrap();
    let w = crate::stream::write(&r);
    assert!(w.contains("\\p16\\p100\\p16\\p0"), "{w}");
    // a pen that really dangles still reads as single, wherever it is
    let mut bad = d.clone();
    bad.line_defs.truncate(1);
    let r = crate::stream::read(&crate::stream::write(&bad)).unwrap();
    assert!(dangling(&r).is_empty(), "{:?}", dangling(&r));
    assert_eq!(looks(&r), looks(&bad));
}

/// Review 4B, 1: recovery copies and history read exactly as written
/// (no repair), and so does a text inside a code.
#[test]
fn x3_recovery_and_history_read_as_written() {
    let mut d = nested_doc();
    d.line_defs.clear();
    let s = crate::stream::write(&d);
    let (raw, _) = crate::stream::read_raw(&s).unwrap();
    assert_eq!(raw.els, d.els);
    assert_eq!(raw.initial_codes, d.initial_codes);
    // (the history reads its files with read_raw: by reading history.rs)
    let src = include_str!("history.rs");
    assert!(!src.contains("crate::stream::read("), "history.rs reads with the repair");
}

/// Review 4B, 1: every file of the test folder, read and written in this
/// program's own format, reads the same with the repair as without it,
/// unless a line style number really has no line style.
#[test]
fn x3_corpus_reads_the_same_with_and_without_the_repair() {
    fn walk(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else {
                    out.push(p);
                }
            }
        }
    }
    let mut files = vec![];
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"), &mut files);
    files.sort();
    let (mut n, mut same, mut dangles) = (0, 0, 0);
    for p in &files {
        let Ok(doc) = crate::fileio::load(p) else { continue };
        n += 1;
        let s = crate::stream::write(&doc);
        let on = crate::stream::write(&crate::stream::read(&s).unwrap());
        let off = crate::stream::write(&without_repair(|| crate::stream::read(&s).unwrap()));
        if on == off {
            same += 1;
        } else {
            assert!(!dangling(&crate::stream::read_raw(&s).unwrap().0).is_empty(), "{}: the repair changed a file without a dangling pen", p.display());
            dangles += 1;
        }
    }
    assert!(n >= 40, "{n} files read");
    assert_eq!(same + dangles, n);
    println!("corpus: {n} files, {same} the same, {dangles} with a dangling pen");
}

// ------------------------- 2. the look in the code is what a border is

/// Review 4B, 2a (5.1 interface): style Mine made Double on a border,
/// saved as Mine again with Extra Thick from the next paragraph (the
/// border follows), then Undo: the screen shows Double; saved and read
/// back it is Double, a border of its own.
#[test]
fn x3_way_a_undo_after_a_style_saved_again() {
    let mut wp = fresh("one\ntwo\n", false);
    wp.ed().cursor = 0;
    f(&mut wp, F::Graphics);
    keys(&mut wp, "71c2213");
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    keys(&mut wp, "n1Mine");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let double = all_borders(&wp.ed_ref().doc)[0];
    assert_eq!(double.style, Some("Mine"));
    assert_eq!(double.sides[0], Pen::of(DOUBLE));
    f(&mut wp, F::Down);
    f(&mut wp, F::Graphics);
    keys(&mut wp, "71c217");
    // (7 is no choice of Border Line Styles, a screen of this program's
    // own: it changes nothing there, as in 2.0.10)
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    keys(&mut wp, "n1Mine");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let b = all_borders(&wp.ed_ref().doc);
    assert!(b.iter().all(|x| x.look() == wp.ed_ref().doc.deco_defs[0].1), "the border follows the style: {b:?}");
    ctrl(&mut wp, 'Z');
    let before = looks(&wp.ed_ref().doc);
    assert!(before.iter().any(|l| l.contains(&format!("\"{DOUBLE}:None\""))), "{before:?}");
    let r = reload(&wp.ed_ref().doc, "way a");
    assert_eq!(looks(&r), before);
    done(&mut wp);
}

fn mine_doc(wp: &mut Wp) {
    let dbl = Deco::plain(DOUBLE, 0);
    let e = wp.ed();
    e.doc = Document::from_text("one\ntwo\nthree");
    e.doc.deco_defs.push(("Mine".into(), dbl));
    e.doc.els.insert(0, para(named("Mine", dbl)));
    e.cursor = 1;
    e.relayout();
}

/// Review 4B, 2b (6.2): the border of style Mine off, Mine edited (no
/// code changes, Undo is kept), Undo brings the border back: with the
/// look it had, as a border of its own; saved and read back the same.
#[test]
fn x3_way_b_undo_brings_back_a_border_of_an_edited_style() {
    let mut wp = fresh("", true);
    mine_doc(&mut wp);
    crate::borders::set_para(wp.ed(), None);
    wp.after_edit();
    assert!(all_borders(&wp.ed_ref().doc).is_empty());
    let ev = deco_set_event(&wp.ed_ref().doc, "Mine", Deco::plain(EXTRA_THICK, 0));
    crate::border62::defs_event(&mut wp, ev);
    ctrl(&mut wp, 'Z');
    let b = all_borders(&wp.ed_ref().doc);
    assert_eq!(b, [Deco::plain(DOUBLE, 0)], "back with its look, no longer of the style");
    reload(&wp.ed_ref().doc, "way b");
    done(&mut wp);
}

/// Review 4B, 2c: a paragraph with a Mine border copied, another document
/// with a Mine of another look, paste: the border keeps its look there
/// as a border of its own; saved and read back the same.
#[test]
fn x3_way_c_paste_into_a_document_with_another_style_of_that_name() {
    let mut wp = fresh("", true);
    mine_doc(&mut wp);
    wp.ed().block_anchor = Some(0);
    wp.ed().cursor = 5;
    wp.input(Input::Func(F::Other(crate::clipboard::CLIP_COPY)));
    assert!(wp.switch_to(1));
    {
        let e = wp.ed();
        e.doc = Document::from_text("other");
        e.doc.deco_defs.push(("Mine".into(), Deco::plain(EXTRA_THICK, 0)));
        e.cursor = 0;
        e.relayout();
    }
    wp.input(Input::Func(F::Other(crate::clipboard::CLIP_PASTE)));
    let b = all_borders(&wp.ed_ref().doc);
    assert_eq!(b, [Deco::plain(DOUBLE, 0)], "{:?}", wp.ed_ref().doc.els);
    reload(&wp.ed_ref().doc, "way c");
    // the same style there: it stays of the style
    assert!(wp.switch_to(0));
    wp.input(Input::Func(F::Other(crate::clipboard::CLIP_PASTE)));
    assert!(all_borders(&wp.ed_ref().doc).iter().all(|x| x.style == Some("Mine")));
    done(&mut wp);
}

/// Review 4B, 2d: style Mine edited from inside a footnote: the border
/// of the text below follows at once (not only after a reload).
#[test]
fn x3_way_d_a_style_edited_in_a_footnote_reaches_the_text() {
    let mut wp = fresh("", false);
    mine_doc(&mut wp);
    crate::subedit::open_note(&mut wp, NoteKind::Foot, 3, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
    let thick = Deco::plain(EXTRA_THICK, 0);
    let ev = deco_set_event(&wp.ed_ref().doc, "Mine", thick);
    crate::border62::defs_event(&mut wp, ev);
    // the text below, while the note is open
    let below = crate::border62::chain(&wp).last().map(|e| all_borders(&e.doc)).unwrap();
    assert_eq!(below, [named("Mine", thick)]);
    keys(&mut wp, "note");
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens());
    assert_eq!(all_borders(&wp.ed_ref().doc), [named("Mine", thick)]);
    reload(&wp.ed_ref().doc, "way d");
    // the 5.1 way (Customize Border, Border Styles of the Document, Save)
    // from a note: the same
    crate::subedit::open_note(&mut wp, NoteKind::Foot, 3, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
    crate::border62::each_doc(&mut wp, |d| set_deco_def(d, "Mine", Deco::plain(DOUBLE, 0)));
    f(&mut wp, F::Exit);
    assert_eq!(all_borders(&wp.ed_ref().doc), [named("Mine", Deco::plain(DOUBLE, 0))]);
    reload(&wp.ed_ref().doc, "way d, 5.1");
    done(&mut wp);
}

/// Review 4B, 2: loading never changes a look: a border that names a
/// style it does not look like (a file of the round before) keeps its
/// look and loses the name.
#[test]
fn x3_a_named_border_of_another_look_keeps_its_look_on_load() {
    let mut d = Document::from_text("x");
    d.deco_defs.push(("Mine".into(), Deco::plain(EXTRA_THICK, 0)));
    d.els.insert(0, para(named("Mine", Deco::plain(DOUBLE, 0))));
    let s = crate::stream::write(&d);
    let r = crate::stream::read(&s).unwrap();
    assert_eq!(all_borders(&r), [Deco::plain(DOUBLE, 0)]);
    assert_eq!(looks(&r), looks(&d));
}

// ----------------------------------- 3, 4, 7. line styles of the document

fn two_lines(wp: &mut Wp) {
    let e = wp.ed();
    e.doc = Document::from_text("one\ntwo\nthree");
    e.doc.line_defs = vec![ldef("LA", 6), ldef("LB", 12)];
    e.cursor = 0;
    e.relayout();
}

/// Review 4B, 3 and 7: Undo after deleting an unused line style cannot
/// bring back a border with the wrong line style: the steps are gone,
/// and the status line says so once.  Undelete is emptied; a block or
/// the clipboard keep their lines.
#[test]
fn x3_deleting_a_line_style_drops_undo_and_says_so() {
    let mut wp = fresh("", true);
    two_lines(&mut wp);
    let la = Deco { sides: [Pen::of(USER), Pen::of(SINGLE), Pen::of(SINGLE), Pen::of(SINGLE)], ..Deco::plain(NONE, 0) };
    crate::borders::set_para(wp.ed(), Some(Border::from_deco(la)));
    wp.after_edit();
    // on the clipboard and in Undelete: a line in LB
    let lb_line = El::Code(Code::GLine(crate::gfx::GLine { pen: Pen::of(USER + 1), ..crate::gfx::GLine::new(false, 1200) }));
    crate::clipboard::put_els(std::slice::from_ref(&lb_line), &wp.ed_ref().doc).unwrap();
    crate::carry::keep_block(&mut wp, vec![lb_line.clone()]);
    wp.ed().undelete.push(vec![El::Ch('q')]);
    crate::borders::set_para(wp.ed(), None);
    wp.after_edit();
    wp.message = None;
    assert!(!crate::border62::line_used(&wp, USER));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    assert_eq!(wp.message.as_deref(), Some(crate::border62::HISTORY_CLEARED));
    ctrl(&mut wp, 'Z');
    assert_eq!(wp.message.as_deref(), Some("Nothing to undo"));
    assert!(all_borders(&wp.ed_ref().doc).is_empty());
    assert!(wp.ed_ref().undelete.is_empty());
    // the clipboard and the block: still LB (now number 16)
    let one = |els: &[El]| match &els[0] {
        El::Code(Code::GLine(l)) => l.pen.style,
        _ => 0,
    };
    assert_eq!(one(wp.block_buffer.as_ref().unwrap()), USER);
    wp.ed().cursor = 0;
    wp.input(Input::Func(F::Other(crate::clipboard::CLIP_PASTE)));
    assert_eq!(one(&wp.ed_ref().doc.els), USER);
    assert_eq!(wp.ed_ref().doc.line_defs[0].name, "LB");
    // nothing to drop: nothing said
    wp.message = None;
    crate::linefill_ui::set_line_def(&mut wp, None, ldef("LC", 30));
    assert_eq!(wp.message, None);
    done(&mut wp);
}

/// Review 4B, 3: a line style number that comes in from elsewhere (Undo
/// of another time, a block of another document) with no line style
/// here reads as single.
#[test]
fn x3_pens_coming_in_without_a_line_style_read_as_single() {
    let mut wp = fresh("", true);
    two_lines(&mut wp);
    let far = El::Code(Code::GLine(crate::gfx::GLine { pen: Pen::of(USER + 5), ..crate::gfx::GLine::new(false, 1200) }));
    wp.ed().insert_els(&[far]);
    assert!(dangling(&wp.ed_ref().doc).is_empty());
    done(&mut wp);
}

/// Review 4B, 4: a line style in use cannot be deleted from inside a note
/// (the text below uses it), and one deleted there renumbers the text
/// below; the other way round the same for a note's lines.
#[test]
fn x3_line_styles_are_the_whole_documents_from_a_note() {
    let mut wp = fresh("", false);
    two_lines(&mut wp);
    let lb = Deco { sides: [Pen::of(USER + 1); 4], ..Deco::plain(NONE, 0) };
    wp.ed().doc.els.insert(0, para(lb));
    wp.ed().relayout();
    crate::subedit::open_note(&mut wp, NoteKind::Foot, 3, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
    assert!(crate::border62::line_used(&wp, USER + 1), "LB is used by the text below");
    assert!(!crate::border62::line_used(&wp, USER));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    f(&mut wp, F::Exit);
    let d = &wp.ed_ref().doc;
    assert_eq!(d.line_defs, [ldef("LB", 12)]);
    assert_eq!(all_borders(d)[0].sides, [Pen::of(USER); 4], "renumbered");
    reload(d, "note deletes");
    // LB used only in a footnote: LA deleted from the text renumbers it
    let mut wp = fresh("", false);
    two_lines(&mut wp);
    wp.ed().doc.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: vec![para(lb), El::Ch('n')] }));
    wp.ed().relayout();
    assert!(crate::border62::line_used(&wp, USER + 1));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    assert_eq!(all_borders(&wp.ed_ref().doc)[0].sides, [Pen::of(USER); 4]);
    reload(&wp.ed_ref().doc, "text deletes");
    // tables and boxes are reached too
    let mut d = nested_doc();
    assert!(line_def_used(&d, USER + 1));
    d.els.retain(|e| !matches!(e, El::Code(Code::Note { .. } | Code::HeadFoot { .. } | Code::GBox(_) | Code::GLine(_) | Code::Fmt(Fmt::Delay(..)))));
    d.initial_codes.clear();
    d.styles.clear();
    assert!(line_def_used(&d, USER + 1), "the table's [Cell Look]");
    apply_event(&mut d, &DefEvent::LineDeleted(1), false);
    assert!(!line_def_used(&d, USER + 1));
    done(&mut wp);
}

/// Review 4B, 7: a style made or changed that no code uses keeps Undo,
/// also when made in Line Format, Paragraph Borders and the box is left
/// with Esc.
#[test]
fn x3_a_style_no_code_uses_keeps_undo() {
    let mut wp = fresh("abc", true);
    let b = crate::border62::styles_box(&wp);
    wp.push(b);
    keys(&mut wp, "2Zz");
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    done(&mut wp);
    crate::dlg::set(true);
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    assert!(wp.ed().undo(), "typing can still be taken back");
    wp.ed().redo();
    // Shift-F8, 1 Line, 5 Paragraph Borders: a style made there, Esc
    f(&mut wp, F::Format);
    keys(&mut wp, "15");
    assert!(screen(&wp).contains("Paragraph Border"), "{}", screen(&wp));
    keys(&mut wp, "1");
    keys(&mut wp, "2Yy");
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    for _ in 0..8 {
        if wp.has_screens() {
            // (the Format box itself closes with Close)
            let k = if screen(&wp).contains("═ Format ═") { F::Exit } else { F::Esc };
            f(&mut wp, k);
        }
    }
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 2, "{:?}", wp.ed_ref().doc.deco_defs);
    assert!(wp.ed().undo(), "typing can still be taken back");
    done(&mut wp);
}

/// Review 4B, 9: Cancel of a box in which a line style was deleted and
/// another made (the same number of them): the deleted style's lines in
/// the text that comes back are single, never the new style.
#[test]
fn x3_cancel_follows_the_styles_not_their_count() {
    let mut d = Document::from_text("x");
    d.line_defs = vec![ldef("LA", 6), ldef("LB", 12)];
    let gl = |s: u8| El::Code(Code::GLine(crate::gfx::GLine { pen: Pen::of(s), ..crate::gfx::GLine::new(false, 1200) }));
    d.els = vec![gl(USER), gl(USER + 1)];
    let old = d.els.clone();
    let mark = events_mark();
    log_event(DefEvent::LineDeleted(0));
    apply_event(&mut d, &DefEvent::LineDeleted(0), false);
    d.line_defs.push(ldef("LC", 30));
    // (Cancel: the text from before, the changes made to it again)
    d.els = old;
    replay_text(&mut d, &events_since(mark));
    let pens: Vec<u8> = d.els.iter().filter_map(|e| if let El::Code(Code::GLine(l)) = e { Some(l.pen.style) } else { None }).collect();
    assert_eq!(pens, [SINGLE, USER], "LA single, LB where it is now; never LC");
}

// ---------------------------------------- 5. a page border in a table

fn table_doc(wp: &mut Wp) {
    let e = wp.ed();
    e.doc = Document::from_text("Before\n");
    e.doc.els.extend(crate::tables::new_table(2, 70, 4800));
    e.cursor = 0;
    e.relayout();
}

/// Review 4B, 5, measured on the real 6.2 (x3tbl9, x3tbl10: a page that
/// begins inside a table gets `[Delay]` with the border at the top of the
/// page the table begins on; the border shows from the cursor's page): no
/// code among the table's, the page before keeps its border.
#[test]
fn x3_page_border_on_a_page_that_begins_inside_a_table() {
    let mut wp = fresh("", false);
    table_doc(&mut wp);
    let pages = wp.ed_ref().layout.pages;
    assert!(pages >= 2, "{pages}");
    // a cell some rows into page 2
    let e = wp.ed_ref();
    let at = e.layout.lines.iter().filter(|l| l.page == 2).nth(3).unwrap().start;
    let t = crate::tables::table_at(&e.doc.els, at).unwrap();
    let cell = t.rows.iter().flatten().copied().find(|&c| c >= at).unwrap() + 1;
    wp.ed().cursor = cell;
    let thick = Border::from_deco(Deco::plain(THICK, 0));
    crate::borders::set_page(wp.ed(), Some(thick));
    wp.after_edit();
    let e = wp.ed_ref();
    let t = crate::tables::table_at(&e.doc.els, cell).unwrap();
    assert!(!e.doc.els[t.def..t.off].iter().any(|x| matches!(x, El::Code(Code::Fmt(Fmt::PageBorder(_) | Fmt::Delay(..))))), "no code among the table's");
    let k = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::Fmt(Fmt::Delay(..))))).expect("a [Delay]");
    assert_eq!(k, 0, "at the top of page 1, where the table begins: {:?}", &e.doc.els[..4]);
    let states = crate::borders::page_borders(&e.doc, &e.layout);
    assert_eq!(states[0], None, "page 1 keeps no border");
    assert_eq!(states[1], Some(thick));
    // the Page Border form of each page shows its own
    wp.ed().cursor = 3;
    assert_eq!(crate::borders::current_at(&wp, true), None);
    wp.ed().cursor = cell;
    assert_eq!(crate::borders::current_at(&wp, true), Some(thick));
    // the pages as they print: the same
    let m = crate::layout::MonoMetrics;
    let d = wp.ed_ref().doc.clone();
    let (ex, l) = crate::pagex::expand(&d, &m).unwrap();
    let printed = crate::borders::page_borders(&ex.doc, &l);
    assert_eq!(&printed[..2], &states[..2]);
    // again with another: replaced, not a second one
    let dbl = Border::from_deco(Deco::plain(DOUBLE, 0));
    crate::borders::set_page(wp.ed(), Some(dbl));
    let e = wp.ed_ref();
    assert_eq!(e.doc.els.iter().filter(|x| matches!(x, El::Code(Code::Fmt(Fmt::Delay(..))))).count(), 1);
    assert_eq!(crate::borders::page_borders(&e.doc, &e.layout)[1], Some(dbl));
    reload(&wp.ed_ref().doc, "page border in a table");
    done(&mut wp);
}

/// Review 4B, 9: with Block on, a page border code in front of the block
/// that goes first does not move the new one behind the block's start.
#[test]
fn x3_block_page_border_lands_at_the_block_start() {
    let mut wp = fresh("aaa bbb ccc", false);
    wp.ed().doc.els.insert(0, El::Code(Code::Fmt(Fmt::PageBorder(Some(Border::from_deco(Deco::plain(DOUBLE, 0)))))));
    wp.ed().relayout();
    // block over "bbb"
    wp.ed().block_anchor = Some(5);
    wp.ed().cursor = 8;
    crate::borders::set_page(wp.ed(), Some(Border::from_deco(Deco::plain(THICK, 0))));
    let els = &wp.ed_ref().doc.els;
    let k = els.iter().position(|x| matches!(x, El::Code(Code::Fmt(Fmt::PageBorder(Some(b)))) if b.line == crate::doc::LineStyle::Thick)).unwrap();
    assert_eq!(els.get(k + 1), Some(&El::Ch('b')), "{els:?}");
    done(&mut wp);
}

// ------------------------------------------------------ 6. old files

fn old_file(d: &Document) -> String {
    strip_names(&crate::stream::write(d))
}

/// Review 4B, 6: a file of 2.0.9 with a style that looks like a plain
/// border: the border that is exactly it uses it (2.0.9 changed it when
/// the style was edited); two styles alike: neither; a border in a
/// footnote, which 2.0.9 did not change: not.  No look changes.
#[test]
fn x3_old_files_adopt_a_plain_looking_style() {
    let dbl = Deco::plain(DOUBLE, 0);
    let mut d = Document::from_text("x");
    d.deco_defs.push(("Dbl".into(), dbl));
    d.els.insert(0, para(dbl));
    d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: vec![para(dbl)] }));
    let r = crate::stream::read(&old_file(&d)).unwrap();
    let b = all_borders(&r);
    assert_eq!(b[0], named("Dbl", dbl));
    assert_eq!(b[1], dbl, "the footnote's: not");
    assert_eq!(looks(&r), looks(&d));
    // editing Dbl now changes it, as 2.0.9 did
    let mut r = r;
    set_deco_def(&mut r, "Dbl", Deco::plain(THICK, 0));
    assert_eq!(all_borders(&r)[0].look(), Deco::plain(THICK, 0));
    // two alike: neither
    d.deco_defs.push(("Two".into(), dbl));
    let r = crate::stream::read(&old_file(&d)).unwrap();
    assert!(all_borders(&r).iter().all(|x| x.style.is_none()));
    // stable: save, load, save
    let once = crate::stream::write(&crate::stream::read(&old_file(&d)).unwrap());
    assert_eq!(crate::stream::write(&crate::stream::read(&once).unwrap()), once);
}

// --------------------------------------------- 8. behind the note number

/// Review 4B, 8: in a footnote, page and column border codes go behind
/// the note's number, as 2.0.9 put them; a paragraph border at the start
/// of the note, as 2.0.9 put it.
#[test]
fn x3_borders_in_a_note_go_behind_its_number() {
    let num = || El::Code(Code::Unknown { name: crate::notes::NUM_NAME.into(), data: vec![] });
    let mut wp = fresh("", false);
    crate::subedit::open_note(&mut wp, NoteKind::Foot, 0, 1, vec![El::Code(Code::Tab), El::Code(Code::AttrOn(Attr::Superscript)), num(), El::Code(Code::AttrOff(Attr::Superscript)), El::Ch(' '), El::Ch('n')], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
    let n = wp.ed_ref().doc.els.len();
    wp.ed().cursor = n;
    crate::borders::set_page(wp.ed(), Some(Border::from_deco(Deco::plain(THICK, 0))));
    crate::borders::set_col(wp.ed(), Some(ColBorder { b: Border::from_deco(Deco::plain(SINGLE, 0)), sides: ColSides::Between }));
    crate::borders::set_para(wp.ed(), Some(Border::from_deco(Deco::plain(DOUBLE, 0))));
    let els = wp.ed_ref().doc.els.clone();
    let at = |p: fn(&El) -> bool| els.iter().position(p).unwrap();
    let k = at(crate::notes::is_num);
    assert!(at(|e| matches!(e, El::Code(Code::Fmt(Fmt::PageBorder(_))))) > k, "{els:?}");
    assert!(at(|e| matches!(e, El::Code(Code::Fmt(Fmt::ColBorder(_))))) > k, "{els:?}");
    assert_eq!(at(|e| matches!(e, El::Code(Code::Fmt(Fmt::ParaBorder(_))))), 0, "{els:?}");
    done(&mut wp);
}

// ------------------------------------------------------------- 9. smaller

/// Review 4B, 9: a 6.x file: a style name over 40 characters is cut and
/// the save says so; the styles keep the document's order.  Review 5B, 4:
/// a style named just like what it is (the name 2.0.9 wrote for every
/// border) is taken for a name the program made: not a style after the
/// .wpd, the border keeps its look.
#[test]
fn x3_6x_style_names_and_order() {
    let mut d = Document::from_text("one");
    let sides = Deco { sides: [Pen::of(DOUBLE), Pen::of(SINGLE), Pen::of(SINGLE), Pen::of(SINGLE)], ..Deco::plain(NONE, 0) };
    let made = deco_text(&sides);
    let long = "A".repeat(45);
    let thick = Deco { shadow: Shadow { dir: 1, width: 100, color: None }, ..Deco::plain(THICK, 0) };
    d.deco_defs = vec![("Zed".into(), Deco { sides: [Pen::of(THICK); 4], ..Deco::plain(NONE, 0) }), (made.clone(), sides), (long.clone(), thick)];
    d.els.insert(0, para(named(&made, sides)));
    d.els.insert(0, para(named(&long, thick)));
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.iter().any(|l| l.contains("names of border styles beyond 40 characters")), "{lost:?}");
    let r = crate::fmt_wp6::read(&bytes).unwrap();
    let names: Vec<String> = r.deco_defs.iter().map(|x| x.0.clone()).collect();
    assert_eq!(names, ["Zed".to_string(), "A".repeat(40)], "the document's order");
    let look = |d: &Document| d.els.iter().find_map(|e| match e {
        El::Code(Code::Fmt(Fmt::ParaBorder(Some(b)))) if b.deco().look().sides == sides.sides => Some(b.deco()),
        _ => None,
    });
    assert_eq!(look(&r).map(|x| (x.look(), x.style)), Some((sides.look(), None)), "{:?}", r.els);
    // an unnamed border of a look of its own: no style made of it
    let mut u = Document::from_text("x");
    u.els.insert(0, para(sides));
    let r = crate::fmt_wp6::read(&crate::fmt_wp6w::write(&u)).unwrap();
    assert!(r.deco_defs.is_empty(), "{:?}", r.deco_defs);
}

/// Review 4B, 9: Reveal Codes names a line style of the document by its
/// name.
#[test]
fn x3_reveal_codes_name_the_line_style() {
    let mut d = Document::from_text("x");
    d.line_defs = vec![ldef("Hairline", 3)];
    let b = Code::Fmt(Fmt::ParaBorder(Some(Border::from_deco(Deco { sides: [Pen::of(USER); 4], ..Deco::plain(NONE, 0) }))));
    let t = crate::reveal::doc_code_text(&d, &b);
    assert!(t.contains("Hairline"), "{t}");
    assert!(!crate::reveal::code_text(&b).contains("Hairline"));
}

// ------------------------------------------------------------ the battery

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

const NAMES: [&str; 5] = ["Mine", "Box", "frame", "Zed", "MINE2"];

fn random_pen(r: &mut Rng, lines: usize) -> Pen {
    match r.below(4) {
        0 if lines > 0 => Pen::of(USER + r.below(lines) as u8),
        1 => Pen::OFF,
        _ => Pen::of(1 + r.below(8) as u8),
    }
}

fn random_look(r: &mut Rng, lines: usize) -> Deco {
    let p = random_pen(r, lines);
    let mut d = if r.below(2) == 0 { Deco { sides: [p; 4], ..Deco::plain(NONE, 0) } } else { Deco { sides: [p, random_pen(r, lines), random_pen(r, lines), random_pen(r, lines)], ..Deco::plain(NONE, 0) } };
    if r.below(3) == 0 {
        d.shadow = Shadow { dir: 1 + r.below(4) as u8, width: 50 + 10 * r.below(5) as i32, color: None };
    }
    if r.below(4) == 0 {
        d.radius = 100;
    }
    if d.sides.iter().all(|p| p.is_none()) {
        d.sides[0] = Pen::of(SINGLE);
    }
    d
}

/// A border for a code: off, one of the document's styles, or a look of
/// its own.
fn random_border(wp: &Wp, r: &mut Rng) -> Option<Border> {
    let doc = &wp.ed_ref().doc;
    match r.below(4) {
        0 => None,
        1 if !doc.deco_defs.is_empty() => styled(doc, r.below(doc.deco_defs.len())).map(Border::from_deco),
        _ => Some(Border::from_deco(random_look(r, doc.line_defs.len()))),
    }
}

fn in_sub(wp: &Wp) -> bool {
    wp.screens.iter().any(|s| s.sub_edit().is_some())
}

fn check_memory(wp: &Wp, why: &str) {
    for e in crate::border62::chain(wp) {
        assert!(dangling(&e.doc).is_empty(), "{why}: dangling {:?}", dangling(&e.doc));
        assert!(mismatched(&e.doc).is_empty(), "{why}: mismatched {:?}", mismatched(&e.doc));
    }
}

/// Random sequences of what changes styles and borders (border styles
/// made, edited, renamed, deleted; line styles made, edited, deleted;
/// paragraph, page and column borders on and off in the text, a
/// footnote and a header; typing, Undo, Redo, Undelete, copy and paste,
/// another document): after every step no line style number without its
/// line style and no border that names a style it does not look like;
/// after every save and reload the looks, the text and the codes are what
/// they were (and the looks in 2.0.9 too).
#[test]
fn x3_battery_of_style_sequences() {
    let seqs: u64 = std::env::var("X3_SEQS").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let (mut steps, mut reloads) = (0usize, 0usize);
    for seed in 1..=seqs {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut wp = fresh("", false);
        let mut log: Vec<String> = vec![];
        for step in 0..30 {
            let op = r.below(22);
            log.push(format!("{op}"));
            let why = format!("seed {seed} step {step} ops {}", log.join(","));
            let lines = wp.ed_ref().doc.line_defs.len();
            match op {
                0 | 1 => {
                    let n = wp.ed_ref().doc.els.len();
                    wp.ed().cursor = r.below(n + 1);
                    wp.ed().settle();
                    let w = ["ab", "cd ", "x", "word "][r.below(4)];
                    keys(&mut wp, w);
                    if r.below(3) == 0 {
                        f(&mut wp, F::Enter);
                    }
                }
                2 => {
                    let name = NAMES[r.below(NAMES.len())];
                    let ev = deco_set_event(&wp.ed_ref().doc, name, random_look(&mut r, lines));
                    crate::border62::defs_event(&mut wp, ev);
                }
                3 => {
                    let defs = wp.ed_ref().doc.deco_defs.clone();
                    if let Some(old) = defs.get(r.below(defs.len())).map(|x| x.0.clone()) {
                        let new = NAMES[r.below(NAMES.len())];
                        if !defs.iter().any(|x| x.0.eq_ignore_ascii_case(new)) {
                            crate::border62::defs_event(&mut wp, DefEvent::DecoRenamed { old, new: new.into() });
                        }
                    }
                }
                4 => {
                    let defs = wp.ed_ref().doc.deco_defs.clone();
                    if let Some(name) = defs.get(r.below(defs.len())).map(|x| x.0.clone()) {
                        if !crate::border62::deco_used(&wp, &name) {
                            crate::border62::defs_event(&mut wp, DefEvent::DecoDeleted(name));
                        }
                    }
                }
                5 => {
                    let w = [3, 12, 30, 60][r.below(4)];
                    let pat = if r.below(2) == 0 { vec![] } else { vec![w * 4, w * 2] };
                    crate::linefill_ui::set_line_def(&mut wp, None, LineDef { name: format!("L{}", r.below(1000)), pattern: pat, width: w });
                }
                6 if lines > 0 => {
                    let k = r.below(lines);
                    crate::linefill_ui::set_line_def(&mut wp, Some(k), LineDef { name: format!("E{k}"), pattern: vec![], width: 6 + 6 * r.below(8) as i32 });
                }
                7 if lines > 0 => {
                    let k = r.below(lines);
                    if !crate::border62::line_used(&wp, USER + k as u8) {
                        crate::linefill_ui::delete_line_def(&mut wp, k);
                    }
                }
                8..=10 => {
                    let n = wp.ed_ref().doc.els.len();
                    wp.ed().cursor = r.below(n + 1);
                    wp.ed().settle();
                    let b = random_border(&wp, &mut r);
                    match op {
                        8 => crate::borders::set_para(wp.ed(), b),
                        9 => crate::borders::set_page(wp.ed(), b),
                        _ => crate::borders::set_col(wp.ed(), b.map(|b| ColBorder { b, sides: [ColSides::Between, ColSides::All, ColSides::Outside][r.below(3)] })),
                    }
                    wp.after_edit();
                }
                11 if !in_sub(&wp) => {
                    // a footnote: a new one, or the first there is
                    let at = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Note { .. })));
                    match at {
                        Some(idx) if r.below(2) == 0 => {
                            let els = match &wp.ed_ref().doc.els[idx] {
                                El::Code(Code::Note { els, .. }) => els.clone(),
                                _ => vec![],
                            };
                            crate::subedit::open_note(&mut wp, NoteKind::Foot, idx, 1, els, move |wp, els| {
                                if let Some(El::Code(Code::Note { els: old, .. })) = wp.ed().doc.els.get_mut(idx) {
                                    *old = els;
                                }
                                wp.ed().relayout();
                            });
                        }
                        _ => {
                            let n = wp.ed_ref().doc.els.len();
                            wp.ed().cursor = r.below(n + 1);
                            wp.ed().settle();
                            crate::subedit::open_note(&mut wp, NoteKind::Foot, 0, 1, vec![], |wp, els| wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els }));
                        }
                    }
                }
                12 if !in_sub(&wp) => {
                    wp.ed().cursor = 0;
                    crate::subedit::open(&mut wp, "Header A", vec![], false, |wp, els| {
                        wp.ed().insert_code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els });
                    });
                }
                13 if in_sub(&wp) => f(&mut wp, F::Exit),
                14 => ctrl(&mut wp, 'Z'),
                15 => ctrl(&mut wp, 'Y'),
                16 => {
                    let n = wp.ed_ref().doc.els.len();
                    if n > 1 {
                        let a = r.below(n);
                        wp.ed().block_anchor = Some(a);
                        wp.ed().cursor = (a + 1 + r.below(8)).min(n);
                        wp.input(Input::Func(F::Other(crate::clipboard::CLIP_COPY)));
                        wp.ed().block_anchor = None;
                    }
                }
                17 => {
                    let n = wp.ed_ref().doc.els.len();
                    wp.ed().cursor = r.below(n + 1);
                    wp.ed().settle();
                    wp.input(Input::Func(F::Other(crate::clipboard::CLIP_PASTE)));
                }
                18 if !in_sub(&wp) => {
                    let k = 1 - wp.cur.min(1);
                    let _ = wp.switch_to(k);
                }
                19 => {
                    let n = wp.ed_ref().doc.els.len();
                    if n > 2 {
                        let a = r.below(n - 1);
                        let e = wp.ed();
                        e.snapshot();
                        e.delete_range(a, (a + 1 + r.below(4)).min(n), true);
                        e.cursor = r.below(e.doc.els.len() + 1);
                        e.settle();
                        e.undelete_restore(0);
                        wp.after_edit();
                    }
                }
                20 | 21 if !in_sub(&wp) => {
                    let doc = wp.ed_ref().doc.clone();
                    let back = reload(&doc, &why);
                    reloads += 1;
                    if r.below(2) == 0 {
                        // opened again: a new editor's state
                        let e = wp.ed();
                        e.doc = back;
                        e.undo_restore(Default::default());
                        e.cursor = 0;
                        e.relayout();
                    }
                }
                _ => {}
            }
            if wp.has_screens() && !in_sub(&wp) {
                wp.close_menus();
            }
            check_memory(&wp, &why);
            steps += 1;
        }
        while in_sub(&wp) {
            f(&mut wp, F::Exit);
        }
        for k in 0..2 {
            let _ = wp.switch_to(k);
            let doc = wp.ed_ref().doc.clone();
            reload(&doc, &format!("seed {seed} end doc {k}: {}", log.join(",")));
            reloads += 1;
        }
        done(&mut wp);
    }
    println!("battery: {seqs} sequences, {steps} steps, {reloads} saves and reloads");
}

// ------------------------------- the battery between documents (5B, X5)

/// What a pen looks like, for comparing across documents: a line style
/// built in by its number, one of a document's own by its name and look
/// (a number without its line style is a single line).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Tag {
    Built(u8),
    Own(String, i32, Vec<i32>),
}

fn tag(defs: &[LineDef], p: Pen) -> Tag {
    if p.style >= USER {
        match defs.get((p.style - USER) as usize) {
            Some(d) => Tag::Own(d.name.trim().to_lowercase(), d.width, d.pattern.clone()),
            None => Tag::Built(SINGLE),
        }
    } else {
        Tag::Built(p.style)
    }
}

/// The looks of the lines of `els` in order: graphics lines, the sides
/// of paragraph borders (also those all single), the lines of table
/// cells.
fn tags(defs: &[LineDef], els: &[El]) -> Vec<Tag> {
    let mut v = els.to_vec();
    let mut out = vec![];
    each_code_in(&mut v, &mut |c| match c {
        Code::GLine(l) => out.push(tag(defs, l.pen)),
        Code::Fmt(Fmt::ParaBorder(Some(b))) => out.extend(b.deco().sides.iter().map(|p| tag(defs, *p))),
        Code::TblX(crate::tables::tblx::TblX::Look(l)) => out.extend(l.pens.iter().flatten().map(|p| tag(defs, *p))),
        _ => {}
    });
    out
}

/// What was pasted shows the source's look or a single line, and the
/// source's look whenever the document has a line style of that name and
/// look.
fn check_paste(defs: &[LineDef], got: &[Tag], want: &[Tag], why: &str) {
    assert_eq!(got.len(), want.len(), "{why}: {got:?} {want:?}");
    for (g, w) in got.iter().zip(want) {
        let here = match w {
            Tag::Own(n, wd, pat) => defs.iter().any(|d| d.name.trim().eq_ignore_ascii_case(n) && d.width == *wd && d.pattern == *pat),
            Tag::Built(_) => true,
        };
        assert!(g == w || (!here && *g == Tag::Built(SINGLE)), "{why}: got {g:?}, source {w:?} (here: {here})\n{got:?}\n{want:?}");
    }
}

/// The lines that came in at `c`: the looks of the document after, less
/// those in front of `c` and behind it before.
fn inserted(defs: &[LineDef], before: &[El], after: &[El], c: usize, why: &str) -> Vec<Tag> {
    let pre = tags(defs, &before[..c.min(before.len())]);
    let suf = tags(defs, &before[c.min(before.len())..]);
    let all = tags(defs, after);
    assert!(all.len() >= pre.len() + suf.len() && all[..pre.len()] == pre[..] && all[all.len() - suf.len()..] == suf[..], "{why}: the lines around the paste changed");
    all[pre.len()..all.len() - suf.len()].to_vec()
}

fn check_both(wp: &Wp, why: &str) {
    for (k, e) in wp.docs.iter().enumerate().take(2) {
        assert!(dangling(&e.doc).is_empty(), "{why} doc {k}: dangling {:?}", dangling(&e.doc));
        assert!(mismatched(&e.doc).is_empty(), "{why} doc {k}: mismatched {:?}", mismatched(&e.doc));
    }
}

const LNAMES: [&str; 4] = ["Rail", "Hair", "rail", "Bar"];

/// A document of the battery: text, two line styles, a border style
/// that uses one, a paragraph border of it, a graphics line, and a table
/// whose first cell has its lines.
fn battery_doc(r: &mut Rng) -> Document {
    let mut d = Document::from_text("start text\nmore text\n");
    let w = |r: &mut Rng| [6, 12, 30][r.below(3)];
    d.line_defs = vec![LineDef { name: LNAMES[r.below(2)].into(), pattern: vec![], width: w(r) }, LineDef { name: "Bar".into(), pattern: vec![], width: w(r) }];
    let look = Deco { sides: [Pen::of(USER), Pen::of(USER + 1), Pen::of(SINGLE), Pen::of(DOUBLE)], ..Deco::plain(NONE, 0) };
    d.deco_defs = vec![("Frame".into(), look)];
    d.els.insert(0, para(named("Frame", look)));
    d.els.insert(11, El::Code(Code::GLine(crate::gfx::GLine { pen: Pen::of(USER + 1), ..crate::gfx::GLine::new(false, 1200) })));
    let mut t = crate::tables::new_table(2, 2, 4800);
    let at = t.iter().position(|e| matches!(e, El::Code(Code::Cell))).unwrap() + 1;
    t.insert(at, El::Code(Code::TblX(crate::tables::tblx::TblX::Look(crate::tables::tblx::LookX { pens: [Some(Pen::of(USER)), Some(Pen::of(USER + 1)), None, None], fill: None }))));
    t.insert(at + 1, El::Ch('q'));
    d.els.extend(t);
    d.els.extend("end".chars().map(El::Ch));
    d
}

/// Review 5B (X5): two documents; the clipboard, the Ctrl-F4 block and
/// a table's rows go between them; line styles made and deleted in
/// either; a file retrieved: after every step no line style number
/// without its line style and no border that names a style it does not
/// look like in either document, and a paste never shows a line style
/// other than the source's look or a single line (the source's look
/// whenever the document has it); a file retrieved keeps its looks.
#[test]
fn x3_battery_of_buffers_between_documents() {
    let seqs: u64 = std::env::var("X3_SEQS2").ok().and_then(|s| s.parse().ok()).unwrap_or(25);
    let file = std::env::temp_dir().join(format!("bsw51_x5_battery_{}_{:?}.bsw", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    let (mut steps, mut pastes) = (0usize, 0usize);
    for seed in 1..=seqs {
        let mut r = Rng(seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
        let mut wp = fresh("", false);
        for k in 0..2 {
            assert!(wp.switch_to(k));
            let e = wp.ed();
            e.doc = battery_doc(&mut r);
            e.relayout();
        }
        // what is kept aside: (the document it came from, its looks)
        let mut clip: Option<(usize, Vec<Tag>)> = None;
        let mut block: Option<(usize, Vec<Tag>)> = None;
        let mut row: Option<(usize, Vec<Tag>)> = None;
        let mut log: Vec<String> = vec![];
        for step in 0..25 {
            let op = r.below(12);
            log.push(format!("{op}@{}", wp.cur));
            let why = format!("seed {seed} step {step} ops {}", log.join(","));
            let cur = wp.cur;
            let defs = wp.ed_ref().doc.line_defs.clone();
            let n = wp.ed_ref().doc.els.len();
            let outside = |wp: &Wp, k: usize| crate::tables::table_at(&wp.ed_ref().doc.els, k).is_none();
            let spot = |wp: &mut Wp, r: &mut Rng| {
                let mut c = r.below(n + 1);
                while c > 0 && !outside(wp, c) {
                    c -= 1;
                }
                wp.ed().cursor = c;
                c
            };
            match op {
                0 => {
                    spot(&mut wp, &mut r);
                    keys(&mut wp, "ab ");
                }
                1 => {
                    let c = spot(&mut wp, &mut r);
                    let p = if defs.is_empty() || r.below(3) == 0 { Pen::of(DOUBLE) } else { Pen::of(USER + r.below(defs.len()) as u8) };
                    let e = wp.ed();
                    e.snapshot();
                    e.doc.els.insert(c, El::Code(Code::GLine(crate::gfx::GLine { pen: p, ..crate::gfx::GLine::new(false, 600) })));
                    wp.after_edit();
                }
                2 | 3 if n > 2 => {
                    let a = spot(&mut wp, &mut r).min(n - 1);
                    let mut z = (a + 1 + r.below(30)).min(n);
                    while z > a + 1 && !outside(&wp, z) {
                        z -= 1;
                    }
                    let got = tags(&defs, &wp.ed_ref().doc.els[a..z]);
                    wp.ed().block_anchor = Some(a);
                    wp.ed().cursor = z;
                    if op == 2 {
                        f(&mut wp, F::Other(crate::clipboard::CLIP_COPY));
                        clip = Some((cur, got));
                    } else {
                        f(&mut wp, F::Move);
                        keys(&mut wp, "12");
                        f(&mut wp, F::Cancel);
                        clip = Some((cur, got.clone()));
                        block = Some((cur, got));
                    }
                    wp.ed().block_anchor = None;
                }
                4 | 5 => {
                    let want = if op == 4 { clip.clone() } else { block.clone() };
                    if let Some((_, want)) = want {
                        let c = spot(&mut wp, &mut r);
                        let before = wp.ed_ref().doc.els.clone();
                        if op == 4 {
                            f(&mut wp, F::Other(crate::clipboard::CLIP_PASTE));
                        } else {
                            f(&mut wp, F::Move);
                            keys(&mut wp, "41");
                        }
                        let d = &wp.ed_ref().doc;
                        let got = inserted(&d.line_defs, &before, &d.els, c, &why);
                        check_paste(&d.line_defs, &got, &want, &why);
                        pastes += 1;
                    }
                }
                6 if !defs.is_empty() => {
                    // a line style deleted (used or not: lines become single)
                    let k = r.below(defs.len());
                    let gone = Tag::Own(defs[k].name.trim().to_lowercase(), defs[k].width, defs[k].pattern.clone());
                    crate::linefill_ui::delete_line_def(&mut wp, k);
                    for b in [&mut clip, &mut block, &mut row].into_iter().flatten() {
                        if b.0 == cur {
                            for t in b.1.iter_mut() {
                                if *t == gone {
                                    *t = Tag::Built(SINGLE);
                                }
                            }
                        }
                    }
                }
                7 => {
                    let name = LNAMES[r.below(LNAMES.len())];
                    if !defs.iter().any(|d| d.name.eq_ignore_ascii_case(name)) {
                        crate::linefill_ui::set_line_def(&mut wp, None, LineDef { name: name.into(), pattern: vec![], width: [6, 12, 30][r.below(3)] });
                    }
                }
                8 => {
                    let _ = wp.switch_to(1 - cur.min(1));
                }
                // (only while the documents are small: each Retrieve
                // makes one the size of both)
                9 if wp.docs[0].doc.els.len() + wp.docs[1].doc.els.len() < 600 => {
                    // the other document, saved and retrieved here
                    let other = wp.docs[1 - cur.min(1)].doc.clone();
                    crate::fileio::save(&file, &other).unwrap();
                    let want = tags(&other.line_defs, &other.els);
                    let c = spot(&mut wp, &mut r);
                    let before = wp.ed_ref().doc.els.clone();
                    wp.retrieve(&file);
                    keys(&mut wp, "y");
                    let d = &wp.ed_ref().doc;
                    let got = inserted(&d.line_defs, &before, &d.els, c, &why);
                    // (the looks; a name this document gives another look
                    // comes with a number behind it)
                    let look = |v: Vec<Tag>| v.into_iter().map(|t| match t {
                        Tag::Own(_, w, p) => (w, p),
                        Tag::Built(n) => (-(n as i32), vec![]),
                    }).collect::<Vec<_>>();
                    assert_eq!(look(got), look(want), "{why}: a file retrieved keeps its looks");
                }
                10 | 11 => {
                    // a table row: copied, or retrieved
                    let Some(q) = wp.ed_ref().doc.els.iter().position(|e| *e == El::Ch('q')) else { continue };
                    if op == 11 && row.is_none() {
                        continue;
                    }
                    wp.ed().cursor = q;
                    let before = wp.ed_ref().doc.els.clone();
                    f(&mut wp, F::ColumnsTable);
                    f(&mut wp, F::Move);
                    if op == 10 {
                        keys(&mut wp, "22");
                        f(&mut wp, F::Cancel);
                        let t = crate::tables::table_at(&before, q).unwrap();
                        let (rr, _) = t.locate(q).unwrap();
                        let (s, e) = (t.rows[rr][0], t.rows.get(rr + 1).map_or(t.off, |x| x[0]));
                        row = Some((cur, tags(&defs, &before[s..e])));
                    } else {
                        keys(&mut wp, "42");
                        let d = &wp.ed_ref().doc;
                        let mut a = tags(&d.line_defs, &d.els);
                        let mut b = tags(&d.line_defs, &before);
                        // (what came in: what is there now less what was)
                        for t in b.drain(..) {
                            if let Some(i) = a.iter().position(|x| *x == t) {
                                a.remove(i);
                            }
                        }
                        let (_, want) = row.clone().unwrap();
                        for g in &a {
                            assert!(*g == Tag::Built(SINGLE) || want.contains(g), "{why}: a row retrieved shows {g:?}, source {want:?}");
                        }
                        pastes += 1;
                    }
                    wp.close_menus();
                }
                _ => {}
            }
            if wp.has_screens() {
                wp.close_menus();
            }
            check_both(&wp, &why);
            steps += 1;
        }
        for k in 0..2 {
            let _ = wp.switch_to(k);
            let doc = wp.ed_ref().doc.clone();
            reload(&doc, &format!("seed {seed} end doc {k}: {}", log.join(",")));
        }
        done(&mut wp);
    }
    let _ = std::fs::remove_file(&file);
    println!("battery between documents: {seqs} sequences, {steps} steps, {pastes} pastes");
}
