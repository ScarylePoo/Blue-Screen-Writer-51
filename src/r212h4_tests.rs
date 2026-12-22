//! Round 2.0.12 (H4): footnotes behind a `[Ftn Opt]` code in the text take
//! the formatting in force at that code, as the real 5.1 prints them
//! (measured with a printer to a file: runs H4a2 … H4d*); leaving Footnote
//! Options puts the first code in without a change; a block operation in
//! a note or header shows at once.

use crate::doc::{Attr, Code, Document, El, FontSpec, Justify, NoteKind};
use crate::fmt::Fmt;
use crate::layout::{MonoMetrics, layout};
use crate::notes::NoteOpts;
use crate::page::{Page, Run};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn like62(on: bool) {
    let mut s = crate::settings::Settings::default();
    crate::compat::set(&mut s, "headers", on);
    crate::compat::load(&s);
}

fn new_wp(boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if boxes { "62" } else { "51" }.into();
    wp.settings.initial_codes.clear();
    wp.cwd = std::env::temp_dir();
    like62(false);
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

/// Issue 38: Shift-F3 with Block on in a footnote and a header: the
/// screen shows the change at once, without a further key.
#[test]
fn a_block_operation_in_a_note_or_header_shows_at_once() {
    let mut wp = new_wp(false);
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    keys(&mut wp, "note text");
    f(&mut wp, F::Block);
    for _ in 0..4 {
        f(&mut wp, F::Left);
    }
    f(&mut wp, F::Switch);
    keys(&mut wp, "1");
    assert!(screen(&wp)[0].contains("note TEXT"), "{}", screen(&wp).join("\n"));
    // Block, Ctrl-F4, 1 Block, 3 Delete
    f(&mut wp, F::Block);
    for _ in 0..4 {
        f(&mut wp, F::Right);
    }
    f(&mut wp, F::Move);
    keys(&mut wp, "13");
    let s = screen(&wp);
    assert!(s[0].contains("note") && !s[0].contains("TEXT"), "{}", s.join("\n"));
    f(&mut wp, F::Exit);
    // a header: Shift-F8, 2 Page, 3 Headers, 1 Header A, 2 Every Page
    let mut wp = new_wp(false);
    f(&mut wp, F::Format);
    keys(&mut wp, "2312");
    keys(&mut wp, "My Head");
    f(&mut wp, F::Block);
    for _ in 0..4 {
        f(&mut wp, F::Left);
    }
    f(&mut wp, F::Switch);
    keys(&mut wp, "2");
    assert!(screen(&wp)[0].contains("My head"), "{}", screen(&wp).join("\n"));
    f(&mut wp, F::Exit);
}

// ------------------------------------------------------ what prints

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    like62(false);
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

fn helv() -> FontSpec {
    FontSpec { name: "Helvetica".into(), size_cpt: 1000 }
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

/// The run of a page that holds `t`.
fn run<'a>(p: &'a Page, t: &str) -> &'a Run {
    p.runs.iter().find(|r| r.text.iter().collect::<String>().contains(t)).unwrap_or_else(|| panic!("no run {t:?} in {:?}", p.runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>()))
}

/// 5.1, runs H4d1, H4d9, H4a2, H4a8: margins in front of a `[Ftn Opt]`
/// in the text are the footnotes' margins.
#[test]
fn footnotes_behind_ftn_opt_have_the_margins_in_force_at_the_code() {
    setup();
    let plain = doc(vec![text("Body"), vec![foot("Note text")], text(" more")]);
    let at = run(&printed(&plain)[0], "Note").x;
    // H4d1: [L/R Mar:2",2"][Ftn Opt]: note and line start at 2"
    let d = doc(vec![vec![margins(2400, 2400), opt(false)], text("Body"), vec![foot("Note text")], text(" more")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Body").x, run(p, "Note").x - at), (2400, 1200));
    assert_eq!(p.rules.iter().map(|r| (r.0, r.2)).collect::<Vec<_>>(), vec![(2400, 2400)]);
    // without the code (2.0.11, N1m1): the Initial Codes' margins
    let d = doc(vec![vec![margins(2400, 2400)], text("Body"), vec![foot("Note text")], text(" more")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Body").x, run(p, "Note").x - at), (2400, 0));
    // H4d9: a margin code behind the [Ftn Opt] changes the text only
    let d = doc(vec![vec![margins(2400, 2400), opt(false), margins(1800, 1800)], text("Body"), vec![foot("Note text")], text(" more")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Body").x, run(p, "Note").x - at), (1800, 1200));
    // H4a2: a note in front of the code keeps the Initial Codes' margins,
    // the line above the notes starts where the page's first note does
    let d = doc(vec![text("Body"), vec![foot("Note text")], text(" more\n"), vec![margins(2400, 2400), opt(false)], text("next"), vec![foot("Second one")], text(" end")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Note").x - at, run(p, "Second").x - at), (0, 1200));
    assert_eq!(p.rules.iter().map(|r| (r.0, r.2)).collect::<Vec<_>>(), vec![(1200, 2400)]);
    // H4a8: two codes: each note has the margins at the code nearest in front
    let d = doc(vec![vec![margins(2400, 2400), opt(false)], text("Body"), vec![foot("Note text")], text(" more\n"), vec![margins(1800, 1800), opt(false)], text("next"), vec![foot("Second one")], text(" end")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Note").x - at, run(p, "Second").x - at), (1200, 600));
    assert_eq!(p.rules.iter().map(|r| (r.0, r.2)).collect::<Vec<_>>(), vec![(2400, 2400)]);
    // the code in the Initial Codes does nothing of the kind
    let mut d = doc(vec![vec![margins(2400, 2400)], text("Body"), vec![foot("Note text")], text(" more")]);
    d.initial_codes = vec![opt(false)];
    assert_eq!(run(&printed(&d)[0], "Note").x - at, 0);
    // H4d11: an [End Opt] is nothing to a footnote
    let d = doc(vec![vec![margins(2400, 2400), opt(true)], text("Body"), vec![foot("Note text")], text(" more")]);
    assert_eq!(run(&printed(&d)[0], "Note").x - at, 0);
    // Work Like 6.2 (Headers and Footers Start with): the Initial Codes only
    like62(true);
    let d = doc(vec![vec![margins(2400, 2400), opt(false)], text("Body"), vec![foot("Note text")], text(" more")]);
    assert_eq!(run(&printed(&d)[0], "Note").x - at, 0);
    like62(false);
}

/// 5.1, runs H4d3, H4a4, H4b14, H4d5, H4b13, H4b15, H4d6.
#[test]
fn footnotes_behind_ftn_opt_have_the_attributes_and_font_at_the_code() {
    setup();
    let base = run(&printed(&doc(vec![text("Body"), vec![foot("Note text")]]))[0], "Note").size_cpt;
    // [SMALL][Ftn Opt][small]: the notes small, the text not
    let d = doc(vec![vec![c(Code::AttrOn(Attr::Small)), opt(false), c(Code::AttrOff(Attr::Small))], text("Body"), vec![foot("Note text")], text(" more")]);
    let p = &printed(&d)[0];
    assert!(run(p, "Note").size_cpt < base && run(p, "Note").attrs.has(Attr::Small), "{} {base}", run(p, "Note").size_cpt);
    assert!(run(p, "Body").size_cpt == base && !run(p, "Body").attrs.has(Attr::Small));
    // the same pair in the Initial Codes: nothing (H4b13)
    let mut d = doc(vec![text("Body"), vec![foot("Note text")]]);
    d.initial_codes = vec![c(Code::AttrOn(Attr::Small)), opt(false), c(Code::AttrOff(Attr::Small))];
    assert_eq!(run(&printed(&d)[0], "Note").size_cpt, base);
    // [BOLD][Ftn Opt][bold] and [UND][Ftn Opt][und]
    for a in [Attr::Bold, Attr::Underline] {
        let d = doc(vec![vec![c(Code::AttrOn(a)), opt(false), c(Code::AttrOff(a))], text("Body"), vec![foot("Note text")]]);
        let p = &printed(&d)[0];
        assert!(run(p, "Note").attrs.has(a) && !run(p, "Body").attrs.has(a), "{a:?}");
    }
    // an attribute on where the note is called does not reach it (H4b15)
    let d = doc(vec![text("Body "), vec![c(Code::AttrOn(Attr::Bold))], text("bold"), vec![foot("Note text"), c(Code::AttrOff(Attr::Bold))]]);
    assert!(!run(&printed(&d)[0], "Note").attrs.has(Attr::Bold));
    // [Font:Helvetica][Ftn Opt][Font:…]: the notes in Helvetica (H4d5)
    let other = FontSpec { name: "Times New Roman".into(), size_cpt: 1200 };
    let d = doc(vec![vec![c(Code::Font(helv())), opt(false), c(Code::Font(other))], text("Body"), vec![foot("Note text")]]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Note").font.as_str(), run(p, "Body").font.as_str()), ("Helvetica", "Times New Roman"));
    // justification and line spacing in front of the code stay out (H4d6)
    let long = "The quick brown fox jumps over the lazy dog and runs far away from the big red barn again today";
    let lines = |d: &Document| {
        let p = &printed(d)[0];
        let mut v: Vec<(i32, i32)> = p.runs.iter().filter(|r| r.y > 6000).map(|r| (r.y, r.x)).collect();
        v.sort();
        v.dedup_by_key(|x| x.0);
        v
    };
    let plain = doc(vec![text("Body"), vec![foot(long)]]);
    let d = doc(vec![vec![c(Code::LineSpacing(200)), c(Code::Just(Justify::Center)), opt(false)], text("Body"), vec![foot(long)]]);
    assert_eq!(lines(&d), lines(&plain));
}

/// 5.1, runs H4d10, H4b12, H4e1, H4e2: endnotes and `[End Opt]`.
#[test]
fn endnotes_behind_end_opt_have_the_formatting_at_the_code() {
    setup();
    let d = doc(vec![vec![margins(2400, 2400), opt(true), margins(1800, 1800)], text("Body"), vec![endn("Endnote text")], text(" more")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Body").x, run(p, "Endnote").x), (1800, 2400));
    // a [Ftn Opt] is nothing to an endnote (H4b12)
    let d = doc(vec![vec![margins(2400, 2400), opt(false)], text("Body"), vec![endn("Endnote text")], text(" more")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Body").x, run(p, "Endnote").x), (2400, 1200));
    // attributes and font
    let d = doc(vec![vec![c(Code::AttrOn(Attr::Small)), opt(true), c(Code::AttrOff(Attr::Small)), c(Code::Font(helv())), opt(true)], text("Body"), vec![endn("Endnote text")], text(" more\nlast")]);
    let p = &printed(&d)[0];
    assert!(!run(p, "Endnote").attrs.has(Attr::Small) && run(p, "Endnote").font == "Helvetica");
    let d = doc(vec![vec![c(Code::AttrOn(Attr::Small)), opt(true), c(Code::AttrOff(Attr::Small))], text("Body"), vec![endn("Endnote text"), endn("Another")], text(" more")]);
    let p = &printed(&d)[0];
    assert!(run(p, "Endnote").attrs.has(Attr::Small) && run(p, "Another").attrs.has(Attr::Small) && !run(p, "Body").attrs.has(Attr::Small));
}

/// The note's editing screen starts as the note prints.
#[test]
fn the_editing_screen_of_a_note_behind_ftn_opt() {
    // (a note of a plain document: where its text stands on the screen)
    let mut wp = new_wp(false);
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    keys(&mut wp, "Note");
    let plain = screen(&wp)[0].find("Note").unwrap();
    f(&mut wp, F::Exit);
    let mut wp = new_wp(false);
    wp.ed().doc.els = doc(vec![vec![margins(2400, 2400), c(Code::AttrOn(Attr::Bold)), opt(false), c(Code::AttrOff(Attr::Bold)), margins(1200, 1200)], text("Body")]).els;
    wp.ed().cursor = wp.ed_ref().doc.els.len();
    wp.ed().relayout();
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    assert_eq!(wp.ed_ref().doc.nest_start, vec![margins(2400, 2400), c(Code::AttrOn(Attr::Bold))]);
    keys(&mut wp, "Note");
    let s = screen(&wp);
    // (2" margins: the text ten columns further right than at 1")
    assert_eq!(s[0].find("Note"), Some(plain + 10), "{}", s.join("\n"));
    f(&mut wp, F::Exit);
    // the note itself holds nothing of it
    let note = wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(els.clone()) } else { None }).unwrap();
    assert!(!note.iter().any(|e| matches!(e, El::Code(Code::LRMargin { .. } | Code::AttrOn(Attr::Bold)))), "{note:?}");
    // an endnote there: not the footnotes' code
    f(&mut wp, F::Footnote);
    keys(&mut wp, "21");
    assert_eq!(wp.ed_ref().doc.nest_start, vec![]);
    f(&mut wp, F::Exit);
}

fn opt_codes(wp: &Wp) -> Vec<bool> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Fmt(Fmt::NoteOpt(o))) = e { Some(o.end) } else { None }).collect()
}

/// Issue 32: leaving Footnote Options without a change puts the first
/// `[Ftn Opt]` in, and no second one.
#[test]
fn leaving_the_options_puts_the_first_code_in() {
    let mut wp = new_wp(false);
    keys(&mut wp, "Body");
    // Ctrl-F7, 1 Footnote, 4 Options, Exit
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), vec![false]);
    keys(&mut wp, " more");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), vec![false], "no second code without a change");
    // a change: a second code
    f(&mut wp, F::Footnote);
    keys(&mut wp, "146y");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), vec![false, false]);
    // in front of the first code there is none in force: one goes in
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), vec![false, false, false]);
    // endnotes have their own: Ctrl-F7, 2 Endnote, 4 Options
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "24");
    f(&mut wp, F::Exit);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "24");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp).iter().filter(|e| **e).count(), 1);
    // Cancel: nothing
    let mut wp = new_wp(false);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Cancel);
    assert_eq!(opt_codes(&wp), Vec::<bool>::new());
    // Esc backs out: no code for nothing (5.1 with Cancel on Esc, H4e5);
    // Enter and 0 leave as Exit does
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Esc);
    assert_eq!(opt_codes(&wp), Vec::<bool>::new());
    f(&mut wp, F::Footnote);
    keys(&mut wp, "140");
    assert_eq!(opt_codes(&wp), vec![false]);
    // a code in the Initial Codes does not count: the text gets its own
    let mut wp = new_wp(false);
    wp.ed().doc.initial_codes = vec![opt(false)];
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    assert_eq!(opt_codes(&wp), vec![false]);
    // the 6.2 box: OK without a change puts no code in, as before
    let mut wp = new_wp(true);
    keys(&mut wp, "Body");
    let before = wp.ed_ref().doc.els.clone();
    wp.push(crate::notes::options(&wp, NoteKind::Foot));
    f(&mut wp, F::Exit);
    assert_eq!(wp.ed_ref().doc.els, before);
    crate::dlg::set(false);
}

/// The document of the export tests: `[L/R Mar:2",2"][SMALL][Ftn Opt]
/// [small][L/R Mar:1",1"]`, text with a footnote; an endnote with no
/// options code.
fn export_doc() -> Document {
    doc(vec![
        vec![margins(2400, 2400), c(Code::AttrOn(Attr::Small)), opt(false), c(Code::AttrOff(Attr::Small)), margins(1200, 1200)],
        text("Body text"),
        vec![foot("Small note")],
        text(" more"),
        vec![endn("Plain endnote")],
        text(" end"),
    ])
}

/// Word, OpenDocument and RTF have no options code at a place of the
/// text: the note itself is written small and between its margins.
#[test]
fn the_exports_write_the_formatting_into_the_note() {
    setup();
    let d = export_doc();
    let baked = crate::notes::for_export(&d).unwrap();
    let note = |d: &Document, k: NoteKind| d.els.iter().find_map(|e| if let El::Code(Code::Note { kind, els }) = e { (*kind == k).then(|| els.clone()) } else { None }).unwrap();
    assert_eq!(note(&baked, NoteKind::Foot), [vec![margins(2400, 2400), c(Code::AttrOn(Attr::Small))], text("Small note"), vec![c(Code::AttrOff(Attr::Small))]].concat());
    assert_eq!(note(&baked, NoteKind::End), text("Plain endnote"));
    // nothing to write: the document as it is
    assert!(crate::notes::for_export(&doc(vec![vec![opt(false)], text("Body"), vec![foot("n")]])).is_none());
    assert!(crate::notes::for_export(&doc(vec![text("Body"), vec![foot("n")]])).is_none());
    // Word: the note's run is smaller than the text's, the endnote's not
    let mut parts = crate::docx::Parts::default();
    let body = crate::docx::document_xml(&d, &mut parts);
    let size = |x: &str, t: &str| -> Option<u32> {
        let run = &x[..x.find(t)?];
        let run = &run[run.rfind("<w:r>").or_else(|| run.rfind("<w:r "))?..];
        let k = run.find("<w:sz w:val=\"")? + 13;
        run[k..k + run[k..].find('"')?].parse().ok()
    };
    let base = size(&body, "Body text");
    let small = size(&parts.foot[0], "Small note").expect("a size in the note");
    assert!(base.is_none_or(|b| small < b) && small < 24, "{small} {base:?}\n{}", parts.foot[0]);
    assert!(parts.foot[0].contains("<w:ind "), "{}", parts.foot[0]);
    assert_eq!(size(&parts.end[0], "Plain endnote"), base, "{}", parts.end[0]);
    // the file itself, by its Word XML (not by this program's own stream
    // in it): the paragraph of the footnote in word/footnotes.xml is
    // indented 1" on each side (2" margins on a page with 1") and its
    // text is smaller than 12 pt; the endnote's paragraph is neither
    let bytes = crate::docx::write_docx(&d).unwrap();
    let part = |name: &str| {
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).unwrap();
        let mut x = String::new();
        std::io::Read::read_to_string(&mut z.by_name(name).unwrap(), &mut x).unwrap();
        x
    };
    let para = |x: &str, t: &str| {
        let k = x.find(t).unwrap_or_else(|| panic!("no {t:?} in {x}"));
        x[x[..k].rfind("<w:p>").or_else(|| x[..k].rfind("<w:p ")).unwrap()..k].to_string()
    };
    let val = |p: &str, tag: &str, name: &str| -> Option<i32> {
        let k = p.find(tag)?;
        let t = &p[k..k + p[k..].find('>')?];
        let j = t.find(&format!("{name}=\""))? + name.len() + 2;
        t[j..j + t[j..].find('"')?].parse().ok()
    };
    let fp = para(&part("word/footnotes.xml"), "Small note");
    assert_eq!((val(&fp, "<w:ind ", "w:left"), val(&fp, "<w:ind ", "w:right")), (Some(1440), Some(1440)), "{fp}");
    assert!(size(&part("word/footnotes.xml"), "Small note").is_some_and(|z| z < 24), "{fp}");
    let ep = para(&part("word/endnotes.xml"), "Plain endnote");
    assert!(val(&ep, "<w:ind ", "w:left").is_none_or(|v| v == 0) && val(&ep, "<w:ind ", "w:right").is_none_or(|v| v == 0), "{ep}");
    assert!(size(&part("word/endnotes.xml"), "Plain endnote").is_none_or(|z| z >= 24), "{ep}");
    // (and this program reads its own file back as the document it was)
    assert_eq!(crate::docx::read_docx(&bytes).unwrap().els, d.els);
    // (kept for a look with another program when H4_KEEP names a folder)
    if let Ok(dir) = std::env::var("H4_KEEP") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("h4notes.docx"), &bytes).unwrap();
        std::fs::write(dir.join("h4notes.odt"), crate::odt::write_odt(&d).unwrap()).unwrap();
        std::fs::write(dir.join("h4notes.rtf"), crate::export::to_rtf(&d)).unwrap();
    }
    // OpenDocument and RTF: the note small and between its margins, the
    // endnote and the text not
    let plain = doc(vec![text("Body text"), vec![foot("Small note")], text(" more"), vec![endn("Plain endnote")], text(" end")]);
    let rtf = crate::export::to_rtf(&d);
    let small = rtf.find("Small note").unwrap();
    let group = &rtf[rtf[..small].rfind("{\\footnote").unwrap()..small];
    assert!(group.ends_with("\\fs19 ") && group.contains("\\li1440\\ri1440"), "{group}");
    assert!(rtf.contains("Small note\\fs24 }") && !rtf[rtf.find("Plain endnote").unwrap() - 12..].starts_with("\\fs19"), "{rtf}");
    assert!(!crate::export::to_rtf(&plain).contains("\\fs19"));
    let odt = crate::odt::write_fodt(&d);
    let style = |x: &str, t: &str| {
        let before = &x[..x.find(t).unwrap()];
        let k = before.rfind("text:style-name=\"").unwrap() + 17;
        before[k..k + before[k..].find('"').unwrap()].to_string()
    };
    assert_ne!(style(&odt, "Small note"), style(&odt, "Plain endnote"), "{odt}");
    let po = crate::odt::write_fodt(&plain);
    assert_eq!(style(&po, "Small note"), style(&po, "Plain endnote"));
}

/// `[SMALL][Ftn Opt][small]` as the reporter makes it: the code, then
/// Block over it and Ctrl-F8, 1 Size, 4 Small; the notes typed after it
/// are small on their editing screen and in print.
#[test]
fn small_footnotes_by_keys() {
    let mut wp = new_wp(false);
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    f(&mut wp, F::Exit);
    // (Reveal Codes on: the cursor steps over the code alone)
    f(&mut wp, F::RevealCodes);
    f(&mut wp, F::Left);
    f(&mut wp, F::Block);
    f(&mut wp, F::Right);
    f(&mut wp, F::Font);
    keys(&mut wp, "14");
    f(&mut wp, F::RevealCodes);
    assert_eq!(wp.ed_ref().doc.els, vec![c(Code::AttrOn(Attr::Small)), opt(false), c(Code::AttrOff(Attr::Small))]);
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    assert_eq!(wp.ed_ref().doc.nest_start, vec![c(Code::AttrOn(Attr::Small))]);
    keys(&mut wp, "Note");
    f(&mut wp, F::Exit);
    let d = wp.ed_ref().doc.clone();
    let p = &printed(&d)[0];
    assert!(run(p, "Note").attrs.has(Attr::Small) && !run(p, "Body").attrs.has(Attr::Small));
    // the file of 5.1 keeps the three codes where they are
    let back = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    let k = back.els.iter().position(|e| *e == c(Code::AttrOn(Attr::Small))).expect("[SMALL]");
    assert!(matches!(&back.els[k + 1], El::Code(Code::Fmt(Fmt::NoteOpt(o))) if !o.end) && back.els[k + 2] == c(Code::AttrOff(Attr::Small)), "{:?}", &back.els[..k + 3]);
    assert!(run(&printed(&back)[0], "Note").attrs.has(Attr::Small));
}
