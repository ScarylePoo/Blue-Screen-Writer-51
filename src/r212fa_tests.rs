//! Round 2.0.12 (FA): fixes after the review of the notes behind a
//! `[Ftn Opt]` / `[End Opt]` code: what a style brings in front of the
//! code counts everywhere (real 5.1, run FAs1), the continued message of
//! notes in different fonts, the first-code rule with Block on and in
//! Initial Codes, margins a note starts with, the WordPerfect 6.x file.

use crate::doc::{Attr, Code, Document, El, FontSpec, NoteKind, StyleDef, StyleKind};
use crate::fmt::Fmt;
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::layout::{MonoMetrics, layout};
use crate::notes::NoteOpts;
use crate::page::{Page, Run};
use crate::ui::Wp;

fn like62(on: bool) {
    let mut s = crate::settings::Settings::default();
    crate::compat::set(&mut s, "headers", on);
    crate::compat::load(&s);
}

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    like62(false);
}

fn new_wp() -> Wp {
    setup();
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp.settings.initial_codes.clear();
    wp.cwd = std::env::temp_dir();
    wp
}

fn screen(wp: &Wp) -> Vec<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(Input::Char(ch));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn c(code: Code) -> El {
    El::Code(code)
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { c(Code::HRt) } else { El::Ch(ch) }).collect()
}

fn foot(s: &str) -> El {
    c(Code::Note { kind: NoteKind::Foot, els: text(s) })
}

fn endn(s: &str) -> El {
    c(Code::Note { kind: NoteKind::End, els: text(s) })
}

fn margins(l: i32, r: i32) -> El {
    c(Code::LRMargin { left: l, right: r })
}

fn opt(end: bool) -> El {
    c(Code::Fmt(Fmt::NoteOpt(Box::new(NoteOpts::new(end)))))
}

fn font(name: &str, size_cpt: u32) -> El {
    c(Code::Font(FontSpec { name: name.into(), size_cpt }))
}

fn doc(els: Vec<Vec<El>>) -> Document {
    let mut d = Document::new();
    d.init.page_width = 10200;
    d.init.page_height = 13200;
    d.els = els.into_iter().flatten().collect();
    d
}

fn printed(d: &Document) -> Vec<Page> {
    let m = MonoMetrics;
    let l = layout(d, &m);
    match crate::page::print_document(d, &l) {
        Some(pd) => crate::page::build_pages(&pd, &layout(&pd, &m), &m),
        None => crate::page::build_pages(d, &l, &m),
    }
}

fn screen_pages(d: &Document) -> u32 {
    layout(d, &MonoMetrics).lines.iter().map(|x| x.page).max().unwrap()
}

fn s(r: &Run) -> String {
    r.text.iter().collect()
}

fn run<'a>(ps: &'a [Page], t: &str) -> &'a Run {
    ps.iter().flat_map(|p| &p.runs).find(|r| s(r).contains(t)).unwrap_or_else(|| panic!("no run {t:?}"))
}

fn note_of(d: &Document, k: NoteKind) -> Vec<El> {
    d.els.iter().find_map(|e| if let El::Code(Code::Note { kind, els }) = e { (*kind == k).then(|| els.clone()) } else { None }).unwrap()
}

fn opt_codes(wp: &Wp) -> usize {
    wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::Fmt(Fmt::NoteOpt(_))))).count()
}

/// The reviewer's document: an open style "Big" (`[Font:Helvetica 24pt]
/// [L/R Mar:2",2"]`) in front of the `[Ftn Opt]`, the text in Courier 12
/// at 1", two long footnotes.
fn styled_doc() -> Document {
    let body: String = (0..30).map(|i| format!("line {i}\n")).collect();
    let long: String = (0..60).map(|i| format!("word{i} ")).collect();
    let mut d = doc(vec![
        vec![c(Code::OpenStyle("Big".into())), opt(false), font("Courier", 1200), margins(1200, 1200)],
        text(&body),
        text("call"),
        vec![foot(&long)],
        text(" x\n"),
        text("call2"),
        vec![foot(&long)],
        text(" y\n"),
        text(&body),
    ]);
    d.styles.push(StyleDef { name: "Big".into(), kind: StyleKind::Open, on: vec![font("Helvetica", 2400), margins(2400, 2400)], ..Default::default() });
    d
}

/// A1.  Real 5.1 (run FAs1: an open style holding `[L/R Mar:2",2"]`, then
/// `[Ftn Opt]`, then `[L/R Mar:1.5",1.5"]`): the footnote and the line
/// above it print at 2", the text at 1.5".  Screen pagination, print, the
/// note's editing screen and the exports give one answer.
#[test]
fn what_a_style_brings_in_front_of_ftn_opt_counts_everywhere() {
    setup();
    let d = styled_doc();
    let big = vec![margins(2400, 2400), font("Helvetica", 2400)];
    let pages = printed(&d);
    // print: the note in Helvetica 24 between 2" margins, the text not
    let r = run(&pages, "word1 ");
    assert_eq!((r.font.as_str(), r.size_cpt), ("Helvetica", 2400));
    assert!(r.x >= 2400, "{}", r.x);
    let b = run(&pages, "line 0");
    assert_eq!((b.font.as_str(), b.size_cpt, b.x), ("Courier", 1200, 1200));
    // the screen has as many pages as the print, with the same lines
    assert_eq!(screen_pages(&d) as usize, pages.len());
    assert_eq!(pages.len(), 3);
    let l = layout(&d, &MonoMetrics);
    for p in &pages {
        let on_screen = l.lines.iter().filter(|x| x.page == p.number && x.end > x.start).count();
        let on_paper = p.runs.iter().filter(|r| s(r).starts_with("line") || s(r).starts_with("call")).count();
        assert!(on_screen.abs_diff(on_paper) <= 1, "page {}: {on_screen} lines on the screen, {on_paper} printed", p.number);
    }
    // the editing screen of the note and the files of other programs
    let at = d.els.iter().position(|e| matches!(e, El::Code(Code::Note { .. }))).unwrap();
    assert_eq!(crate::layout::note_start_at(&d, at, false), big);
    let baked = crate::notes::for_export(&d).expect("something to write");
    assert_eq!(note_of(&baked, NoteKind::Foot)[..2], big[..]);
    // FAs1 itself: margins only
    let mut d = doc(vec![vec![c(Code::OpenStyle("M".into())), opt(false), margins(1800, 1800)], text("Body text"), vec![foot("Note text")], text(" more")]);
    d.styles.push(StyleDef { name: "M".into(), kind: StyleKind::Open, on: vec![margins(2400, 2400)], ..Default::default() });
    let plain = run(&printed(&doc(vec![text("Body"), vec![foot("Note text")]])), "Note").x;
    let p = printed(&d);
    assert_eq!((run(&p, "Body").x, run(&p, "Note").x - plain), (1800, 1200));
    assert_eq!(p[0].rules.iter().map(|r| (r.0, r.2)).collect::<Vec<_>>(), vec![(2400, 2400)]);
    assert_eq!(crate::layout::note_start_at(&d, 12, false), vec![margins(2400, 2400)]);
    // a paired style around the code: its attributes
    let mut d = doc(vec![vec![c(Code::StyleOn("B".into())), opt(false), c(Code::StyleOff("B".into()))], text("Body text"), vec![foot("Note text")], text(" more")]);
    d.styles.push(StyleDef { name: "B".into(), kind: StyleKind::Paired, on: vec![c(Code::AttrOn(Attr::Bold)), c(Code::AttrOn(Attr::Large))], off: vec![c(Code::AttrOff(Attr::Large)), c(Code::AttrOff(Attr::Bold))], ..Default::default() });
    let p = printed(&d);
    let (n, b) = (run(&p, "Note"), run(&p, "Body"));
    assert!(n.attrs.has(Attr::Bold) && n.attrs.has(Attr::Large) && !b.attrs.has(Attr::Bold) && n.size_cpt > b.size_cpt);
    let at = d.els.iter().position(|e| matches!(e, El::Code(Code::Note { .. }))).unwrap();
    assert_eq!(crate::layout::note_start_at(&d, at, false), vec![c(Code::AttrOn(Attr::Bold)), c(Code::AttrOn(Attr::Large))]);
    assert_eq!(note_of(&crate::notes::for_export(&d).unwrap(), NoteKind::Foot)[..2], [c(Code::AttrOn(Attr::Bold)), c(Code::AttrOn(Attr::Large))]);
    // endnotes behind a style and an [End Opt]
    let mut d = doc(vec![vec![c(Code::OpenStyle("M".into())), opt(true), margins(1800, 1800)], text("Body text"), vec![endn("Endnote text")], text(" more")]);
    d.styles.push(StyleDef { name: "M".into(), kind: StyleKind::Open, on: vec![margins(2400, 2400)], ..Default::default() });
    let p = printed(&d);
    assert_eq!((run(&p, "Body").x, run(&p, "Endnote").x), (1800, 2400));
    assert_eq!(crate::layout::note_start_at(&d, 12, true), vec![margins(2400, 2400)]);
    assert_eq!(crate::layout::note_start_at(&d, 12, false), vec![]);
    // Work Like 6.2: nothing of it, as before
    like62(true);
    assert_eq!(crate::layout::note_start_at(&styled_doc(), at, false), vec![]);
    like62(false);
    // a style in a document without the code: what a header starts with
    // is what it was (the style's codes do not count there on the screen)
    let mut d = doc(vec![vec![c(Code::OpenStyle("M".into())), c(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: text("Head") })], text("Body")]);
    d.styles.push(StyleDef { name: "M".into(), kind: StyleKind::Open, on: vec![margins(2400, 2400)], ..Default::default() });
    assert_eq!(crate::layout::start_at(&d, 1, true), vec![]);
    d.els.insert(1, opt(false));
    assert_eq!(crate::layout::start_at(&d, 2, true), vec![]);
}

/// A2.  "(continued...)" below a footnote that runs over several pages:
/// its height is that of the note's own font, also when an earlier note
/// of the page has another.  Nothing prints below the bottom margin,
/// above the top margin or into the text.
#[test]
fn the_continued_message_of_notes_in_two_fonts() {
    setup();
    let long: String = (0..400).map(|i| format!("word{i} ")).collect();
    let mut o = NoteOpts::new(false);
    o.continued = true;
    let body: String = (0..40).map(|i| format!("line {i}\n")).collect();
    let mk = |first_note: bool, big_first: bool| {
        let (a, b) = if big_first { (3000, 1200) } else { (1200, 3000) };
        let mut v = vec![vec![font("Courier", a), c(Code::Fmt(Fmt::NoteOpt(Box::new(o.clone())))), font("Courier", 1200)], text("Start")];
        if first_note {
            v.push(vec![foot("tiny")]);
        }
        v.push(text("\n"));
        v.push(vec![font("Courier", b), c(Code::Fmt(Fmt::NoteOpt(Box::new(o.clone())))), font("Courier", 1200)]);
        v.push(text(&body));
        v.push(text("call"));
        v.push(vec![foot(&long)]);
        v.push(text(" end\n"));
        doc(v)
    };
    let mut shapes = vec![];
    for big_first in [false, true] {
        for first in [false, true] {
            let d = mk(first, big_first);
            let pages = printed(&d);
            assert!(pages.len() >= 2, "the note runs over pages");
            let low = 13200 - d.init.bottom;
            for p in &pages {
                let is_body = |r: &Run| s(r).contains("line") || s(r).contains("call") || s(r).contains("Start") || s(r).contains(" end");
                let body = p.runs.iter().filter(|r| is_body(r)).map(|r| r.y).max();
                let notes: Vec<&Run> = p.runs.iter().filter(|r| s(r).contains("word") || s(r).contains("tiny") || s(r).contains("continued")).collect();
                let lowest = p.runs.iter().map(|r| r.y).max().unwrap();
                assert!(lowest <= low, "{big_first} {first} page {}: a line at {lowest}, below the bottom margin {low}", p.number);
                let top = notes.iter().map(|r| r.y - r.size_cpt as i32 / 6).min().unwrap();
                assert!(top >= d.init.top, "{big_first} {first} page {}: the notes start at {top}, above the top margin", p.number);
                if let Some(b) = body {
                    assert!(top >= b, "{big_first} {first} page {}: the notes start at {top}, the text ends at {b}", p.number);
                }
                // the line above the notes too
                for r in &p.rules {
                    assert!(body.is_none_or(|b| r.1 >= b) && r.1 >= d.init.top, "{big_first} {first} page {}: rule {r:?}", p.number);
                }
            }
            let msg = pages[0].runs.iter().find(|r| s(r).contains("continued")).expect("the message on page 1");
            shapes.push((pages.len(), msg.size_cpt));
        }
    }
    // the short note in front changes nothing of the long one's pages:
    // its message is as high with it as without (it was the first
    // note's before)
    assert_eq!(shapes[0].1, shapes[1].1);
    assert_eq!(shapes[2].1, shapes[3].1);
    assert_eq!((shapes[0].1, shapes[2].1), (3000, 1200));
    assert_eq!(shapes[0].0, shapes[1].0);
    assert_eq!(shapes[2].0, shapes[3].0);
}

/// The editing screen of an endnote behind an `[End Opt]`.
#[test]
fn the_editing_screen_of_an_endnote_behind_end_opt() {
    let mut wp = new_wp();
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "21");
    keys(&mut wp, "Note");
    let plain = screen(&wp)[0].find("Note").unwrap();
    f(&mut wp, F::Exit);
    let mut wp = new_wp();
    wp.ed().doc.els = doc(vec![vec![margins(2400, 2400), c(Code::AttrOn(Attr::Underline)), opt(true), c(Code::AttrOff(Attr::Underline)), margins(1200, 1200)], text("Body")]).els;
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    wp.ed().relayout();
    f(&mut wp, F::Footnote);
    keys(&mut wp, "21");
    assert_eq!(wp.ed_ref().doc.nest_start, vec![margins(2400, 2400), c(Code::AttrOn(Attr::Underline))]);
    keys(&mut wp, "Note");
    let sc = screen(&wp);
    assert_eq!(sc[0].find("Note"), Some(plain + 10), "{}", sc.join("\n"));
    f(&mut wp, F::Exit);
    let note = note_of(&wp.ed_ref().doc, NoteKind::End);
    assert!(!note.iter().any(|e| matches!(e, El::Code(Code::LRMargin { .. } | Code::AttrOn(Attr::Underline)))), "{note:?}");
    // Edit (Ctrl-F7, 2, 2, Enter) opens it the same way
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "22");
    f(&mut wp, F::Enter);
    assert_eq!(wp.ed_ref().doc.nest_start, vec![margins(2400, 2400), c(Code::AttrOn(Attr::Underline))], "{}", screen(&wp).join("\n"));
    f(&mut wp, F::Exit);
    // a footnote there: the [End Opt] is nothing to it
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    assert_eq!(wp.ed_ref().doc.nest_start, vec![]);
    f(&mut wp, F::Exit);
    // behind a style that brings the margins
    let mut wp = new_wp();
    wp.ed().doc.els = doc(vec![vec![c(Code::OpenStyle("M".into())), opt(true), margins(1200, 1200)], text("Body")]).els;
    wp.ed().doc.styles.push(StyleDef { name: "M".into(), kind: StyleKind::Open, on: vec![margins(2400, 2400)], ..Default::default() });
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    wp.ed().relayout();
    f(&mut wp, F::Footnote);
    keys(&mut wp, "21");
    assert_eq!(wp.ed_ref().doc.nest_start, vec![margins(2400, 2400)]);
    keys(&mut wp, "Note");
    assert_eq!(screen(&wp)[0].find("Note"), Some(plain + 10));
    f(&mut wp, F::Exit);
}

/// A4.  Leaving the options without a change puts no first code in with
/// Block on (it went into the block, which lost its last character) and
/// none in the Initial Codes screens; a change puts one in as before.
#[test]
fn no_first_code_with_block_on_or_in_initial_codes() {
    // Block on
    let mut wp = new_wp();
    keys(&mut wp, "Body text");
    f(&mut wp, F::Block);
    f(&mut wp, F::Left);
    f(&mut wp, F::Left);
    let (anchor, cursor) = (wp.ed_ref().block_anchor, wp.ed_ref().cursor);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    assert_eq!(wp.ed_ref().doc.els, text("Body text"));
    assert_eq!((wp.ed_ref().block_anchor, wp.ed_ref().cursor), (anchor, cursor), "the block as it was");
    // a change there: one code, as in 2.0.11
    f(&mut wp, F::Footnote);
    keys(&mut wp, "146y");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), 1);
    // the document's Initial Codes: Shift-F8, 3, 2
    let mut wp = new_wp();
    keys(&mut wp, "Body");
    f(&mut wp, F::Format);
    keys(&mut wp, "32");
    for k in ["14", "24"] {
        f(&mut wp, F::Footnote);
        keys(&mut wp, k);
        f(&mut wp, F::Exit);
        assert_eq!(wp.ed_ref().doc.els, vec![], "{k}: nothing in Initial Codes for nothing");
    }
    f(&mut wp, F::Footnote);
    keys(&mut wp, "146y");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), 1, "a change goes in");
    while wp.has_screens() {
        f(&mut wp, F::Exit);
    }
    assert_eq!(wp.ed_ref().doc.initial_codes.len(), 1);
    assert_eq!(wp.ed_ref().doc.els, text("Body"));
    // in the text the first code still goes in without a change
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), 1, "{}", screen(&wp).join("\n"));
    // Setup's Initial Codes
    let mut wp = new_wp();
    crate::setup::edit_initial_codes(&mut wp);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    assert_eq!(wp.ed_ref().doc.els, vec![]);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "2452");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), 1);
    // (Setup is left as it was found: no codes)
    wp.ed().doc.els.clear();
    while wp.has_screens() {
        f(&mut wp, F::Exit);
    }
    wp.settings.initial_codes.clear();
}

/// The attributes of a `<style:style>` / of the paragraph an XML text
/// stands in: the text of the tag `open` nearest in front of `t`.
fn tag_before<'a>(x: &'a str, t: &str, open: &str) -> &'a str {
    let before = &x[..x.find(t).unwrap_or_else(|| panic!("no {t:?}"))];
    let k = before.rfind(open).unwrap_or_else(|| panic!("no {open} in front of {t:?}"));
    &before[k..k + before[k..].find('>').unwrap()]
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let k = tag.find(&format!("{name}=\""))? + name.len() + 2;
    Some(&tag[k..k + tag[k..].find('"')?])
}

/// A3.  The margins a note takes from its options code are written into
/// an OpenDocument file: judged by the XML written (the note's paragraph
/// has the margin, no first-line indent of its own).  Read again, the note
/// starts with `[L/R Mar]`, which is stored, shown and printed as every
/// such note was in 2.0.11 (second review, FG): the number in front of
/// the code, so the first line stands at the page's margin and the rest at
/// the note's; round after round the same.
#[test]
fn a_note_that_starts_with_margins_has_its_first_line_there() {
    setup();
    let d = doc(vec![
        text("Intro\n"),
        vec![margins(2400, 2400), c(Code::AttrOn(Attr::Small)), opt(false), c(Code::AttrOff(Attr::Small)), margins(1200, 1200)],
        text("Body text"),
        vec![foot("Small note that is long enough to fill more than one line of the page between its margins and then a good many more words so that the note goes on to a further line whatever the margin of its first line is, zebra")],
        text(" more"),
    ]);
    let orig = printed(&d);
    let (first, rest) = (run(&orig, "Small").x, run(&orig, "margins").x);
    assert_eq!(rest, 2400);
    assert!(first > 2400);
    // the XML: the paragraph of the note has 1" more margin on each side
    // than the page (fo:margin-left of its style), the text's has none
    let x = crate::odt::write_fodt(&d);
    let style = |t: &str| attr(tag_before(&x, t, "<text:p "), "text:style-name").unwrap().to_string();
    let props = |name: &str| {
        let k = x.find(&format!("<style:style style:name=\"{name}\"")).unwrap_or_else(|| panic!("style {name}"));
        let end = k + x[k..].find("</style:style>").unwrap();
        let p = &x[k..end];
        let pp = p.find("<style:paragraph-properties").map(|j| &p[j..j + p[j..].find('>').unwrap()]).unwrap_or("");
        (attr(pp, "fo:margin-left").map(str::to_string), attr(pp, "fo:margin-right").map(str::to_string), attr(pp, "fo:text-indent").map(str::to_string))
    };
    let inch = |v: &Option<String>| v.as_deref().map_or(0.0, |v| v.trim_end_matches("in").parse::<f64>().unwrap_or(f64::NAN));
    let (l, r, _) = props(&style("Small note"));
    assert!((inch(&l) - 1.0).abs() < 0.01 && (inch(&r) - 1.0).abs() < 0.01, "{l:?} {r:?}");
    let (l, _, _) = props(&style("Body text"));
    assert!(inch(&l).abs() < 0.01, "{l:?}");
    // read again (the content of the XML: this program's own stream is
    // not in a flat .fodt … the .odt is read through its XML too)
    let mut back = d.clone();
    let mut seen = vec![];
    for round in 0..3 {
        back = crate::odt::read_odt(&crate::odt::write_odt(&back).unwrap()).unwrap();
        let note = note_of(&back, NoteKind::Foot);
        assert_eq!(note[0], margins(2400, 2400), "round {round}: {note:?}");
        let p = printed(&back);
        // (the number in front of the code, behind a tab from the page's
        // margin, as in 2.0.11; the note's margin from the second line)
        let x = run(&p, "Small").x;
        assert!(x < 2400 && run(&p, "zebra").x == rest, "round {round}: {x} {first}");
        let num = p.iter().flat_map(|p| &p.runs).filter(|r| s(r) == "1").max_by_key(|r| r.y).unwrap();
        assert_eq!(num.x, 1800, "the number where 2.0.11 has it");
        assert!(run(&p, "Small").attrs.has(Attr::Small), "round {round}");
        seen.push(note);
    }
    assert_eq!(seen[0], seen[2], "no codes gained from round to round");
    // the editing screen shows the number in front of the code, and the
    // note is stored as it was
    let mut wp = new_wp();
    wp.ed().doc.els = back.els.clone();
    wp.ed().cursor = 0;
    wp.ed().relayout();
    f(&mut wp, F::Footnote);
    keys(&mut wp, "12");
    f(&mut wp, F::Enter);
    let at = wp.ed_ref().doc.els.iter().position(|e| *e == margins(2400, 2400)).unwrap();
    assert!(wp.ed_ref().doc.els[..at].iter().any(crate::notes::is_num), "{:?}", wp.ed_ref().doc.els);
    f(&mut wp, F::Exit);
    assert_eq!(note_of(&wp.ed_ref().doc, NoteKind::Foot), note_of(&back, NoteKind::Foot));
    let p = printed(&wp.ed_ref().doc);
    assert!(run(&p, "Small").x < 2400 && run(&p, "zebra").x == rest);
    // a note of this program's own (it holds its number) is as it was:
    // a margin code behind the number counts from the next line
    let mut own = vec![c(Code::Tab), crate::notes::num_code(), El::Ch(' '), margins(2400, 2400)];
    own.extend(text("Small note that is long enough to fill more than one line of the page between its margins"));
    let d = doc(vec![text("Body text"), vec![c(Code::Note { kind: NoteKind::Foot, els: own })], text(" more")]);
    let p = printed(&d);
    assert!(run(&p, "Small").x < 2400 && run(&p, "margins").x == 2400);
}

/// A6.  A WordPerfect 6.x file has no `[Ftn Opt]` the notes take their
/// formatting from: the notes are written with it.  Judged by the bytes
/// of the file.
#[test]
fn the_6x_file_writes_the_formatting_into_the_note() {
    setup();
    let mk = |with: bool| {
        let mut v = vec![];
        if with {
            v.push(vec![margins(2400, 2400), c(Code::AttrOn(Attr::Small)), opt(false), c(Code::AttrOff(Attr::Small)), margins(1200, 1200)]);
        }
        v.push(text("Body text"));
        v.push(vec![foot("Small note")]);
        v.push(text(" more"));
        v.push(vec![endn("Plain endnote")]);
        v.push(text(" end"));
        doc(v)
    };
    let d = mk(true);
    let before = d.clone();
    let bytes = crate::fmt_wp6w::write(&d);
    assert_eq!(d.els, before.els);
    // the left margin function of 6.x (D2 00 … with 2" = 2400 = 60 09)
    // stands in the file twice: in the text and in the footnote
    let lmar = |b: &[u8]| (0..b.len().saturating_sub(12)).filter(|&k| b[k] == 0xD2 && b[k + 1] == 0 && b[k + 2..k + 12].windows(2).any(|w| w == [0x60, 0x09])).count();
    assert_eq!(lmar(&bytes), 2);
    // read again (this program's reader of 6.x files takes attributes in
    // a note, and no margins there, as before): the note is small, the
    // endnote not
    let back = crate::fmt_wp6::read(&bytes).unwrap();
    let note = note_of(&back, NoteKind::Foot);
    assert!(note.contains(&c(Code::AttrOn(Attr::Small))), "{note:?}");
    let end = note_of(&back, NoteKind::End);
    assert!(!end.contains(&c(Code::AttrOn(Attr::Small))), "{end:?}");
    // Work Like 6.2 (the notes start with the Initial Codes alone): as before
    like62(true);
    let plain = crate::fmt_wp6w::write(&d);
    like62(false);
    assert_eq!(lmar(&plain), 1);
    assert!(!note_of(&crate::fmt_wp6::read(&plain).unwrap(), NoteKind::Foot).contains(&c(Code::AttrOn(Attr::Small))));
    // a document without the code: the same bytes as ever (nothing baked)
    assert!(crate::notes::for_export(&mk(false)).is_none());
}

/// A5.  Real 5.1 (run FAb1: `[BOLD][Ftn Opt][bold]`, then a footnote
/// typed as aa, F6, bb, F6, cc): the note holds `aa [bold]bb[BOLD] cc`
/// and prints aa bold, bb plain, cc bold: F6 in a note that starts bold
/// turns bold off, and on again.
#[test]
fn f6_in_a_note_that_starts_bold() {
    let mut wp = new_wp();
    wp.ed().doc.els = doc(vec![vec![c(Code::AttrOn(Attr::Bold)), opt(false), c(Code::AttrOff(Attr::Bold))], text("Body")]).els;
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    wp.ed().relayout();
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    keys(&mut wp, "aa ");
    f(&mut wp, F::Bold);
    keys(&mut wp, "bb");
    f(&mut wp, F::Bold);
    keys(&mut wp, " cc");
    let els = wp.ed_ref().doc.els.clone();
    let k = els.iter().position(|e| *e == El::Ch('b')).unwrap();
    assert_eq!(els[k - 1], c(Code::AttrOff(Attr::Bold)), "{els:?}");
    assert_eq!(els[k + 2], c(Code::AttrOn(Attr::Bold)), "{els:?}");
    f(&mut wp, F::Exit);
    let d = wp.ed_ref().doc.clone();
    let p = printed(&d);
    let bold = |t: &str| p[0].runs.iter().filter(|r| r.y > 6000).find(|r| s(r).contains(t)).unwrap_or_else(|| panic!("{t}")).attrs.has(Attr::Bold);
    assert_eq!((bold("aa"), bold("bb"), bold("cc")), (true, false, true), "{:?}\n{:?}", note_of(&d, NoteKind::Foot), p[0].runs.iter().map(|r| (s(r), r.y, r.attrs.has(Attr::Bold))).collect::<Vec<_>>());
    assert!(!run(&p, "Body").attrs.has(Attr::Bold));
    // opened again and left: the same; and through a 5.1 file
    f(&mut wp, F::Footnote);
    keys(&mut wp, "12");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(note_of(&wp.ed_ref().doc, NoteKind::Foot), note_of(&d, NoteKind::Foot));
    let back = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    let p = printed(&back);
    let bold = |t: &str| p[0].runs.iter().filter(|r| r.y > 6000).find(|r| s(r).contains(t)).unwrap_or_else(|| panic!("{t}")).attrs.has(Attr::Bold);
    assert_eq!((bold("aa"), bold("bb"), bold("cc")), (true, false, true), "{:?}", note_of(&back, NoteKind::Foot));
    // a note that does not start bold, and the text: F6 as ever
    let mut wp = new_wp();
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    keys(&mut wp, "aa ");
    f(&mut wp, F::Bold);
    keys(&mut wp, "bb");
    f(&mut wp, F::Bold);
    keys(&mut wp, " cc");
    f(&mut wp, F::Exit);
    let p = printed(&wp.ed_ref().doc);
    let bold = |t: &str| p[0].runs.iter().filter(|r| r.y > 6000).find(|r| s(r).contains(t)).unwrap().attrs.has(Attr::Bold);
    assert_eq!((bold("aa"), bold("bb"), bold("cc")), (false, true, false));
}
