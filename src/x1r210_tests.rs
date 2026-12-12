//! Round 2.0.10 (X1): the findings of review 3B on the borders and line
//! styles of the 6.2 interface: a border uses its style by name, styles
//! made, renamed and deleted as 6.2 does, boxes that change nothing, the
//! envelope page without headers and page numbers, the styles a 6.x file
//! keeps, and the smaller points (Box Options, Border Off, where border
//! codes go, the centred vertical line, the return address of 2.0.9, the
//! size 10.5pt).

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

fn fresh(text: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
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

fn para(d: Deco) -> El {
    El::Code(Code::Fmt(Fmt::ParaBorder(Some(Border::from_deco(d)))))
}

fn borders(d: &Document) -> Vec<Option<Deco>> {
    d.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::ParaBorder(b) | Fmt::PageBorder(b))) = e { Some(b.map(|b| b.deco())) } else { None }).collect()
}

fn named(n: &str, d: Deco) -> Deco {
    Deco { style: Some(style_ref(n)), ..d }
}

/// Two styles of the document that look alike; one border uses A, one
/// looks like it without using it.
fn twins() -> Document {
    let mut d = Document::from_text("one\ntwo\nthree");
    let look = Deco { shadow: Shadow { dir: 1, width: 100, color: None }, ..Deco::plain(DOUBLE, 0) };
    d.deco_defs.push(("A".into(), look));
    d.deco_defs.push(("B".into(), look));
    d.els.insert(8, para(look));
    d.els.insert(4, para(named("A", look)));
    d
}

// ------------------------------------------------ 1. a border uses its style

/// Review 3B, 1: editing a border style changes the borders that use it,
/// and only those: not a border of another style that looks the same,
/// not a border that only looks like it.
#[test]
fn x1_editing_a_style_changes_only_its_borders() {
    let mut d = twins();
    let look = d.deco_defs[0].1;
    let new = Deco { radius: 120, ..look };
    set_deco_def(&mut d, "B", new);
    assert_eq!(borders(&d), [Some(named("A", look)), Some(look)]);
    set_deco_def(&mut d, "a", new);
    assert_eq!(borders(&d), [Some(named("a", new)), Some(look)]);
    // rename: the border follows; a name in use is refused
    let k = d.deco_defs.iter().position(|x| x.0 == "a").unwrap();
    assert!(!rename_deco_def(&mut d, k, "b"));
    assert!(rename_deco_def(&mut d, k, "Frame"));
    assert_eq!(borders(&d)[0], Some(named("Frame", new)));
    assert_eq!(border_style_name(&d, &borders(&d)[0].unwrap()).as_deref(), Some("Frame"));
}

/// The style a border uses is kept in this program's own files (the name
/// behind the parts of the border that version 2.0.9 reads, which it
/// passes over); a file of 2.0.9 (no names) is read as 2.0.9 had it: a
/// border that is exactly one style of the document's own uses it.
#[test]
fn x1_the_style_of_a_border_in_our_files() {
    let d = twins();
    let text = crate::stream::write(&d);
    let r = crate::stream::read(&text).unwrap();
    assert_eq!(borders(&r), borders(&d));
    assert_eq!(r.deco_defs, d.deco_defs);
    // as 2.0.9 wrote it: the name parts gone
    let old: String = text.lines().map(|l| l.split(":N").next().unwrap().to_string() + "\n").collect();
    let r = crate::stream::read(&old).unwrap();
    // (two styles look alike: no border can be told to use one of them)
    assert_eq!(borders(&r), [Some(d.deco_defs[0].1), Some(d.deco_defs[0].1)]);
    let mut one = twins();
    one.deco_defs.pop();
    let text = crate::stream::write(&one);
    let old: String = text.lines().map(|l| l.split(":N").next().unwrap().to_string() + "\n").collect();
    let r = crate::stream::read(&old).unwrap();
    let look = one.deco_defs[0].1;
    assert_eq!(borders(&r), [Some(named("A", look)), Some(named("A", look))]);
    // a name with the characters the file uses itself
    let mut d = Document::from_text("x");
    d.deco_defs.push(("A:b|c;d,e é".into(), Deco::plain(THICK, 0)));
    d.els.insert(0, para(named("A:b|c;d,e é", Deco::plain(THICK, 0))));
    let r = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!(borders(&r), borders(&d));
}

/// A line style number no line style of the document has (a file
/// damaged, or written by a version with a style deleted badly) reads as
/// a single line.
#[test]
fn x1_a_dangling_line_style_reads_as_single() {
    let mut d = Document::from_text("x");
    let pen = Pen::of(USER + 3);
    d.els.insert(0, para(Deco { sides: [pen; 4], ..Deco::plain(NONE, 0) }));
    d.deco_defs.push(("S".into(), Deco { sides: [pen; 4], ..Deco::plain(NONE, 0) }));
    d.els.push(El::Code(Code::GLine(crate::gfx::GLine { pen, ..crate::gfx::GLine::new(false, 1200) })));
    let r = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!(borders(&r)[0].unwrap().sides, [Pen::of(SINGLE); 4]);
    assert_eq!(r.deco_defs[0].1.sides, [Pen::of(SINGLE); 4]);
    assert!(r.els.iter().any(|e| matches!(e, El::Code(Code::GLine(l)) if l.pen.style == SINGLE)));
}

// ------------------------------------------- 2. a name in use is refused

/// Review 3B, 2, measured on the real 6.2: Create with the name of a style
/// there is (case aside) says "Style name already exists" and keeps the
/// name box open; the same for a line style.
#[test]
fn x1_create_with_a_name_in_use_is_refused() {
    let mut wp = fresh("text");
    wp.ed().doc.deco_defs.push(("Mine".into(), Deco::plain(DOUBLE, 0)));
    let b = crate::border62::styles_box(&wp);
    wp.push(b);
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("New Border Style Name"), "{}", screen(&wp));
    keys(&mut wp, "mine");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("New Border Style Name"), "{}", screen(&wp));
    assert_eq!(wp.message.as_deref(), Some(crate::border62::NAME_TAKEN));
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    // another name: Create Border Style opens with it
    f(&mut wp, F::Esc);
    keys(&mut wp, "2Yours");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Create Border Style") && screen(&wp).contains("Yours"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(wp.ed_ref().doc.deco_defs.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Mine", "Yours"]);
    assert!(wp.ed_ref().modified);
    // line styles: the same
    wp.ed().doc.line_defs.push(LineDef { name: "Dash".into(), pattern: vec![], width: 16 });
    wp.close_menus();
    let b = crate::border62::line_styles_list(&wp, None, None, None);
    wp.push(b);
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("New Line Style Name"), "{}", screen(&wp));
    keys(&mut wp, "DASH");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("New Line Style Name"), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.line_defs.len(), 1);
    done(&mut wp);
}

// ------------------------------------------ 3, 4. delete as 6.2 does it

/// Review 3B, 4: Delete asks "Delete: name?" (No as it opens); No keeps
/// the style, Yes deletes it and the document counts as changed.  A
/// style a border uses cannot be deleted (6.2 shows Delete dimmed).
#[test]
fn x1_delete_asks_and_a_style_in_use_stays() {
    let mut wp = fresh("text");
    wp.ed().doc = twins();
    wp.ed().relayout();
    wp.ed().modified = false;
    let b = crate::border62::styles_box(&wp);
    wp.push(b);
    // B (the last): not used
    f(&mut wp, F::End);
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("Delete: B?"), "{}", screen(&wp));
    f(&mut wp, F::Enter);
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 2, "No is the default");
    assert!(!wp.ed_ref().modified);
    keys(&mut wp, "4y");
    assert_eq!(wp.ed_ref().doc.deco_defs.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["A"]);
    assert!(wp.ed_ref().modified);
    // A (now the last): used by a border, Delete does nothing
    f(&mut wp, F::End);
    keys(&mut wp, "4");
    assert!(!screen(&wp).contains("Delete: A?"), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.deco_defs.len(), 1);
    done(&mut wp);
}

/// Review 3B, 3: deleting a line style renumbers the ones behind it in the
/// text, in the document's border styles and in the border being made;
/// its own lines become single.  Undo cannot bring back the old numbers.
#[test]
fn x1_deleting_a_line_style_renumbers_everything() {
    let mut wp = fresh("text");
    let defs = vec![LineDef { name: "One".into(), pattern: vec![], width: 16 }, LineDef { name: "Two".into(), pattern: vec![], width: 30 }];
    let two = Pen::of(USER + 1);
    {
        let e = wp.ed();
        e.doc.line_defs = defs;
        e.doc.deco_defs.push(("Box".into(), Deco { sides: [two; 4], ..Deco::plain(NONE, 0) }));
        e.insert_code(Code::GLine(crate::gfx::GLine { pen: Pen::of(USER), ..crate::gfx::GLine::new(false, 1200) }));
        e.insert_code(Code::GLine(crate::gfx::GLine { pen: two, ..crate::gfx::GLine::new(false, 1200) }));
    }
    wp.ed().doc.els.insert(0, para(named("Box", Deco { sides: [two; 4], ..Deco::plain(NONE, 0) })));
    wp.ed().relayout();
    assert!(line_def_used(&wp.ed_ref().doc, USER));
    crate::linefill_ui::delete_line_def(&mut wp, 0);
    let d = &wp.ed_ref().doc;
    assert_eq!(d.line_defs.len(), 1);
    let pens: Vec<u8> = d.els.iter().filter_map(|e| if let El::Code(Code::GLine(l)) = e { Some(l.pen.style) } else { None }).collect();
    assert_eq!(pens, [SINGLE, USER]);
    assert_eq!(d.deco_defs[0].1.sides, [Pen::of(USER); 4]);
    assert_eq!(borders(d)[0].unwrap().sides, [Pen::of(USER); 4]);
    assert_eq!(borders(d)[0].unwrap().style, Some("Box"));
    assert!(wp.ed_ref().modified);
    assert!(!wp.ed().undo(), "no step from before the delete");
    done(&mut wp);
}

/// Review 3B, 4, measured on the real 6.2: a style made inside Create
/// Paragraph Border stays when that box is cancelled; the document
/// counts as changed.
#[test]
fn x1_cancel_of_the_border_box_keeps_a_new_style() {
    let mut wp = fresh("text");
    wp.ed().modified = false;
    let els = wp.ed_ref().doc.els.clone();
    let b = crate::border62::para_box(&wp);
    wp.push(b);
    keys(&mut wp, "1");
    keys(&mut wp, "2Zz");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Create Border Style"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    f(&mut wp, F::Esc);
    f(&mut wp, F::Esc);
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.els, els);
    assert_eq!(wp.ed_ref().doc.deco_defs.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Zz"]);
    assert!(wp.ed_ref().modified);
    done(&mut wp);
}

// ------------------------------------ 5, 6. boxes that change nothing

/// Every kind of border code, one in force in the paragraph of the
/// cursor.
fn battery() -> Vec<(&'static str, Fmt)> {
    let col = |b: Border, sides| Fmt::ColBorder(Some(ColBorder { b, sides }));
    let sides = Deco { sides: [Pen::of(DOUBLE), Pen::of(THICK), Pen::OFF, Pen::of(DASHED)], ..Deco::plain(NONE, 0) };
    let fancy = Deco { radius: 100, inside: [60, 60, 30, 30], shadow: Shadow { dir: 2, width: 80, color: None }, ..Deco::plain(SINGLE, 20) };
    let filled = Deco { fill: Fill::gray(30), ..Deco::plain(NONE, 0) };
    vec![
        ("para plain", Fmt::ParaBorder(Some(Border::from_deco(Deco::plain(DOUBLE, 10))))),
        ("para sides", Fmt::ParaBorder(Some(Border::from_deco(sides)))),
        ("para fancy", Fmt::ParaBorder(Some(Border::from_deco(fancy)))),
        ("para fill only", Fmt::ParaBorder(Some(Border::from_deco(filled)))),
        ("para styled", Fmt::ParaBorder(Some(Border::from_deco(named("A", twins().deco_defs[0].1))))),
        ("page plain", Fmt::PageBorder(Some(Border::from_deco(Deco::plain(THICK, 0))))),
        ("page sides", Fmt::PageBorder(Some(Border::from_deco(sides)))),
        ("col between", col(Border::from_deco(Deco::plain(SINGLE, 0)), ColSides::Between)),
        ("col outside", col(Border::from_deco(Deco::plain(DOUBLE, 0)), ColSides::Outside)),
        ("col all", col(Border::from_deco(Deco::plain(SINGLE, 0)), ColSides::All)),
        ("col between sides", col(Border::from_deco(sides), ColSides::Between)),
        ("col outside sides", col(Border::from_deco(sides), ColSides::Outside)),
        ("col all fancy", col(Border::from_deco(fancy), ColSides::All)),
        ("col fill outside", col(Border::from_deco(filled), ColSides::Outside)),
        ("col fill all", col(Border::from_deco(filled), ColSides::All)),
    ]
}

/// Review 3B, 5 and 6: the border box of every kind of border code,
/// opened on it and left with OK (also after Customize and its Close,
/// after the list of styles and Esc, after Spacing and Close) or closed
/// from outside, leaves the code exactly as it was and the document
/// unchanged.
#[test]
fn x1_border_boxes_with_nothing_changed_change_nothing() {
    type Way = (&'static str, fn(&mut Wp));
    let ways: Vec<Way> = vec![
        ("F7", |wp| f(wp, F::Exit)),
        ("Customize, Close, F7", |wp| {
            keys(wp, "3");
            f(wp, F::Exit);
            f(wp, F::Exit);
        }),
        ("Border Style list, Esc, F7", |wp| {
            keys(wp, "1");
            f(wp, F::Esc);
            f(wp, F::Exit);
        }),
        ("Customize, Spacing, Close, Close, F7", |wp| {
            keys(wp, "34");
            f(wp, F::Exit);
            f(wp, F::Exit);
            f(wp, F::Exit);
        }),
        ("Customize, Lines, Close, Close, F7", |wp| {
            keys(wp, "32");
            f(wp, F::Exit);
            f(wp, F::Exit);
            f(wp, F::Exit);
        }),
        ("closed from outside", |wp| {
            keys(wp, "34");
            wp.close_menus();
        }),
    ];
    for (name, code) in battery() {
        for (how, way) in &ways {
            let mut wp = fresh("one two\nthree four");
            {
                let e = wp.ed();
                e.doc = twins();
                e.doc.els.retain(|x| !matches!(x, El::Code(_)) || matches!(x, El::Code(Code::HRt)));
                e.doc.els.insert(0, El::Code(Code::Fmt(code.clone())));
                e.cursor = 3;
                e.relayout();
                e.modified = false;
            }
            let els = wp.ed_ref().doc.els.clone();
            let b = match &code {
                Fmt::ParaBorder(_) => crate::border62::para_box(&wp),
                Fmt::PageBorder(_) => crate::border62::page_box(&wp),
                _ => crate::border62::col_box(&wp),
            };
            wp.push(b);
            assert!(screen(&wp).contains("Edit "), "{name} {how}: {}", screen(&wp));
            way(&mut wp);
            assert!(!wp.has_screens(), "{name} {how}: {}", screen(&wp));
            assert_eq!(wp.ed_ref().doc.els, els, "{name} {how}");
            assert!(!wp.ed_ref().modified, "{name} {how}");
            done(&mut wp);
        }
    }
}

/// Review 3B, 6: a value typed and not ended (Enter, Tab) is not taken
/// when the box is closed from outside; one that cannot be taken means
/// nothing of the box is.
#[test]
fn x1_closed_from_outside_typing_not_ended_is_not_taken() {
    use crate::gfx::BoxKind;
    let opts = |wp: &Wp| wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::BoxOpt(_)))).count();
    let mut wp = fresh("text");
    let b = crate::boxopt62::options_box(&wp, BoxKind::Figure);
    wp.push(b);
    keys(&mut wp, "80.5");
    wp.close_menus();
    assert_eq!(opts(&wp), 0);
    // something changed, then a value that cannot be taken: nothing
    let b = crate::boxopt62::options_box(&wp, BoxKind::Figure);
    wp.push(b);
    keys(&mut wp, "80.5");
    f(&mut wp, F::Enter);
    keys(&mut wp, "8zz");
    wp.close_menus();
    assert_eq!(opts(&wp), 0, "{:?}", wp.ed_ref().doc.els);
    // ended: taken
    let b = crate::boxopt62::options_box(&wp, BoxKind::Figure);
    wp.push(b);
    keys(&mut wp, "80.5");
    f(&mut wp, F::Enter);
    wp.close_menus();
    assert_eq!(opts(&wp), 1);
    done(&mut wp);
}

/// Review 3B, 10: Box Options, F7 with nothing changed puts in no code;
/// a change with the options code of that kind right before the cursor
/// replaces it.
#[test]
fn x1_box_options_insert_only_a_change_and_replace() {
    use crate::gfx::BoxKind;
    let opts = |wp: &Wp| -> Vec<i32> { wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::BoxOpt(o)) = e { Some(o.min_offset) } else { None }).collect() };
    let mut wp = fresh("text");
    wp.ed().modified = false;
    let b = crate::boxopt62::options_box(&wp, BoxKind::Figure);
    wp.push(b);
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens());
    assert!(opts(&wp).is_empty() && !wp.ed_ref().modified);
    for v in ["0.5", "0.75"] {
        let b = crate::boxopt62::options_box(&wp, BoxKind::Figure);
        wp.push(b);
        keys(&mut wp, "8");
        keys(&mut wp, v);
        f(&mut wp, F::Enter);
        f(&mut wp, F::Exit);
    }
    assert_eq!(opts(&wp), [900]);
    // the same again: nothing
    let n = wp.ed_ref().doc.els.len();
    let b = crate::boxopt62::options_box(&wp, BoxKind::Figure);
    wp.push(b);
    f(&mut wp, F::Exit);
    assert_eq!(wp.ed_ref().doc.els.len(), n);
    done(&mut wp);
}

// ------------------------------------------------------ 7. the envelope

fn env_file() -> std::path::PathBuf {
    let name = format!("bsw51_envx1_{}_{:?}.txt", std::process::id(), std::thread::current().id()).replace(['(', ')'], "");
    std::env::temp_dir().join(name)
}

/// Review 3B, 7, measured on the real 6.2 (Insert into a document with
/// Header A and page numbering writes `[Pg Num Pos]` and `[Header A]`
/// among the codes of the envelope page): the envelope page, inserted or
/// printed, has no header, footer, watermark or page number.
#[test]
fn x1_the_envelope_page_has_no_header_or_page_number() {
    let p = env_file();
    let _ = std::fs::remove_file(&p);
    crate::envbox62::use_file(Some(p.clone()));
    let mut wp = fresh("");
    wp.settings.envelope_bar = 1;
    wp.settings.envelope_return = "Maria Sender|1 Sender Street".into();
    {
        let e = wp.ed();
        e.insert_code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: "HEADERTXT".chars().map(El::Ch).collect() });
        e.insert_code(Code::HeadFoot { which: 4, occ: Occurrence::Odd, els: "WMARK".chars().map(El::Ch).collect() });
        e.insert_code(Code::PageNumberPos(6));
    }
    for c in "Maria Example\n4 Mill Lane\n\nDear Maria,".chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
    wp.input(Input::Func(F::Other(crate::keys::K62_ENVELOPE)));
    assert!(screen(&wp).contains("Envelope"), "{}", screen(&wp));
    // Print: the page it prints
    let d = crate::envelope::print_document(&wp);
    let off = |els: &[El]| {
        els.iter().any(|e| matches!(e, El::Code(Code::PageNumberPos(0))))
            && els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Discontinue, .. })))
            && els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: 4, occ: Occurrence::Discontinue, .. })))
            && !els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: 1 | 2 | 3 | 5, .. })))
    };
    assert!(off(&d.els), "{:?}", d.els);
    // Insert (Enter): the last page
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let d = wp.ed_ref().doc.clone();
    let hpg = d.els.iter().rposition(|e| *e == El::Code(Code::HPg)).unwrap();
    assert!(off(&d.els[hpg..]), "{:?}", &d.els[hpg..]);
    let m = crate::layout::MonoMetrics;
    let pages = crate::page::build_pages(&d, &crate::layout::layout(&d, &m), &m);
    let text = |p: &crate::page::Page| p.runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join("|");
    let last = text(pages.last().unwrap());
    assert!(!last.contains("HEADERTXT") && !last.contains("WMARK") && last.contains("Maria Example"), "{last}");
    assert!(text(&pages[0]).contains("HEADERTXT"), "{}", text(&pages[0]));
    // (the page number of 6.2's Bottom Center: on the letter, not the envelope)
    assert!(!last.split('|').any(|r| r.trim() == "2"), "{last}");
    let _ = std::fs::remove_file(&p);
    crate::envbox62::use_file(None);
    done(&mut wp);
}

// ------------------------------------------------- 8. a 6.x file keeps them

/// Review 3B, 8, measured on the real 6.2 (a file of it keeps a border
/// style no border uses as a packet of its own): saved as a 6.x file,
/// a style no border uses is kept, with its lines and shadow.
#[test]
fn x1_a_6x_file_keeps_unused_border_styles() {
    let mut d = Document::from_text("one");
    let zed = Deco { sides: [Pen::of(DOUBLE), Pen::of(SINGLE), Pen::of(THICK), Pen::OFF], shadow: Shadow { dir: 1, width: 100, color: None }, ..Deco::plain(NONE, 0) };
    d.deco_defs.push(("Zed".into(), zed));
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    let r = crate::fmt_wp6::read(&bytes).unwrap();
    assert_eq!(r.deco_defs, [("Zed".to_string(), zed)]);
    // twice: the same
    let r2 = crate::fmt_wp6::read(&crate::fmt_wp6w::write(&r)).unwrap();
    assert_eq!(r2.deco_defs, r.deco_defs);
    // one with a fill: kept without it, and said so
    d.deco_defs[0].1.fill = Fill::gray(20);
    let (_, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.iter().any(|l| l.contains("border styles no border uses")), "{lost:?}");
}

/// The file of the real 6.2 with the style Zed no border uses (its packet
/// as 6.2 wrote it, taken from a file of the real program when at hand).
#[test]
fn x1_the_unused_style_of_a_real_6_2_file() {
    let Ok(b) = std::fs::read(format!("{}/test-out/r210/t1/x1/ZED.WPD", env!("CARGO_MANIFEST_DIR"))) else { return };
    let r = crate::fmt_wp6::read(&b).unwrap();
    assert_eq!(r.deco_defs.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["Zed"]);
}

// ------------------------------------------------------- 10. smaller ones

/// Review 3B, 10: Border Off where a border began leaves no Off behind it
/// that would do nothing.
#[test]
fn x1_border_off_leaves_no_redundant_off() {
    let mut wp = fresh("one\ntwo\nthree");
    let d = Deco::plain(DOUBLE, 0);
    wp.ed().doc.els.insert(4, para(d));
    let n = wp.ed_ref().doc.els.len();
    wp.ed().doc.els.insert(n - 5, El::Code(Code::Fmt(Fmt::ParaBorder(None))));
    wp.ed().cursor = 5;
    wp.ed().relayout();
    crate::borders::set_para(wp.ed(), None);
    assert!(borders(&wp.ed_ref().doc).is_empty(), "{:?}", wp.ed_ref().doc.els);
    done(&mut wp);
}

/// Review 3B, 10, measured on the real 6.2: a page border goes to the top
/// of the page, a column border to the start of the paragraph, never
/// inside a word.
#[test]
fn x1_page_and_column_borders_go_where_6_2_puts_them() {
    let mut wp = fresh("One two\nthree four five");
    wp.ed().cursor = 14;
    crate::borders::set_page(wp.ed(), Some(Border::from_deco(Deco::plain(DOUBLE, 0))));
    assert!(matches!(wp.ed_ref().doc.els[0], El::Code(Code::Fmt(Fmt::PageBorder(Some(_))))), "{:?}", wp.ed_ref().doc.els);
    let mut wp = fresh("One two\nthree four five");
    wp.ed().cursor = 14;
    crate::borders::set_col(wp.ed(), Some(ColBorder { b: Border::from_deco(Deco::plain(SINGLE, 0)), sides: ColSides::Between }));
    let k = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Fmt(Fmt::ColBorder(_))))).unwrap();
    assert_eq!(wp.ed_ref().doc.els[k - 1], El::Code(Code::HRt));
    // again: replaced, not a second one
    wp.ed().cursor = 16;
    crate::borders::set_col(wp.ed(), Some(ColBorder { b: Border::from_deco(Deco::plain(DOUBLE, 0)), sides: ColSides::Between }));
    assert_eq!(wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::Fmt(Fmt::ColBorder(_))))).count(), 1);
    done(&mut wp);
}

/// Review 3B, 10: the Border Styles list shows an edited style of the
/// library once (the document's own), and the mark on the style the
/// border uses, also after Create.
#[test]
fn x1_border_styles_list_shows_an_edited_style_once() {
    let mut wp = fresh("text");
    wp.ed().doc.deco_defs.push(("Double Border".into(), Deco::plain(THICK, 0)));
    let b = crate::border62::para_box(&wp);
    wp.push(b);
    keys(&mut wp, "1");
    let s = screen(&wp);
    assert!(s.contains("Single Border                                   │█│ 2.") || s.contains("•Single Border"), "{s}");
    let at = |s: &str, t: &str| s.lines().position(|l| l.contains(t));
    assert_eq!(at(&s, "•Dashed Border"), at(&s, "•Single Border").map(|k| k + 1), "{s}");
    f(&mut wp, F::End);
    let s = screen(&wp);
    assert_eq!(s.matches("Double Border").count(), 1, "{s}");
    f(&mut wp, F::Esc);
    f(&mut wp, F::Esc);
    // a border of the style: the list marks it
    let mut wp = fresh("text");
    wp.ed().doc = twins();
    wp.ed().cursor = 6;
    wp.ed().relayout();
    let b = crate::border62::para_box(&wp);
    wp.push(b);
    keys(&mut wp, "1");
    let s = screen(&wp);
    let row = s.lines().find(|l| l.contains(" A ") || l.trim_end().ends_with(" A") || l.contains("*A") || l.contains("* A")).unwrap_or("");
    assert!(row.contains('*'), "{s}");
    assert_eq!(s.matches('*').count(), 1, "{s}");
    done(&mut wp);
}

/// Review 3B, 10: a vertical line Centered in a 6.x file is written back
/// as Centered; one this program calls Between Columns stays that.
#[test]
fn x1_a_centred_vertical_line_stays_centred_in_a_6x_file() {
    use crate::gfx::GLine;
    let hk = |b: &[u8]| -> u8 {
        let at = (0..b.len() - 2).find(|&i| b[i] == 0xDF && b[i + 1] == 3).unwrap();
        b[(at..b.len() - 1).find(|&i| b[i] == 1 && matches!(b[i + 1], 2 | 9)).unwrap() + 1]
    };
    let mut d = Document::from_text("x");
    d.els.push(El::Code(Code::GLine(GLine { halign: 2, ..GLine::new(true, 0) })));
    let b = crate::fmt_wp6w::write(&d);
    assert_eq!(hk(&b), 2);
    let mut c = b.clone();
    let at = (0..c.len() - 2).find(|&i| c[i] == 0xDF && c[i + 1] == 3).unwrap();
    let k = (at..c.len() - 1).find(|&i| c[i] == 1 && c[i + 1] == 2).unwrap() + 1;
    c[k] = 9;
    let r = crate::fmt_wp6::read(&c).unwrap();
    assert!(r.els.iter().any(|e| matches!(e, El::Code(Code::GLine(l)) if l.halign == 2 && l.centered)));
    assert_eq!(hk(&crate::fmt_wp6w::write(&r)), 9);
    // through this program's own file too
    let r2 = crate::stream::read(&crate::stream::write(&r)).unwrap();
    assert_eq!(hk(&crate::fmt_wp6w::write(&r2)), 9);
}

/// Review 3B, 10: a return address as version 2.0.9 kept it in the
/// settings is read exactly as 2.0.9 read it (every `|` a new line, a `\`
/// as it is); one with a `|` or `\` of its own is marked.
#[test]
fn x1_return_address_of_2_0_9_reads_as_it_did() {
    use crate::settings::{pack_lines, unpack_lines};
    for (old, lines) in [("Maria|1 Street", "Maria\n1 Street"), ("C:\\x|y", "C:\\x\ny"), ("a\\|b", "a\\\nb"), ("x\\\\y", "x\\\\y"), ("\\#z", "\\#z"), ("\\#a\\|b", "\\#a\\\nb")] {
        // (review 4B, 9: a value of 2.0.9 that begins with `\#` too)
        assert_eq!(unpack_lines(old), lines, "{old}");
    }
    for text in ["Maria\n1 Street", "a|b\nc", "C:\\x", "\\#z"] {
        let v = pack_lines(text);
        assert_eq!(unpack_lines(&v), text, "{v}");
    }
    assert_eq!(pack_lines("Maria\n1 Street"), "Maria|1 Street");
}
