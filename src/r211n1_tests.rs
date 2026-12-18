//! Round 2.0.11 (N1): what a header, a footer and a note start with, as
//! the real 5.1 and 6.2 print them (measured with a printer to a file:
//! runs N1m1 … N1en2 for 5.1, N1x1 and N1x2 for 6.2); graphics lines in
//! headers; the code menus of Shift-F8 in a note number style; Switch on
//! a block in a note or header.

use crate::doc::{Code, Document, El, FontSpec, Justify, NoteKind, Occurrence, TabKind, TabSet, TabStop};
use crate::layout::{MonoMetrics, layout};
use crate::page::{Page, Run};

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    like62(false);
}

/// "Work Like", Headers and Footers Start with: 5.1 or 6.2.
fn like62(on: bool) {
    let mut s = crate::settings::Settings::default();
    crate::compat::set(&mut s, "headers", on);
    crate::compat::load(&s);
}

fn c(code: Code) -> El {
    El::Code(code)
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { c(Code::HRt) } else if ch == '\t' { c(Code::Tab) } else { El::Ch(ch) }).collect()
}

fn head(s: &str) -> El {
    c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text(s) })
}

fn foot(s: &str) -> El {
    c(Code::Note { kind: NoteKind::Foot, els: text(s) })
}

fn margins(l: i32, r: i32) -> El {
    c(Code::LRMargin { left: l, right: r })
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

/// The run of a page that starts with `t`.
fn run<'a>(p: &'a Page, t: &str) -> &'a Run {
    p.runs.iter().find(|r| r.text.iter().collect::<String>().starts_with(t)).unwrap_or_else(|| panic!("no run {t:?} in {:?}", p.runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>()))
}

const LONG: &str = "The quick brown fox jumps over the lazy dog and runs far away from the big red barn again today";

#[test]
fn a_footnote_has_the_margins_of_the_initial_codes_not_of_the_text() {
    setup();
    // 5.1, N1m1: [L/R Mar:2",2"] in the text, the note prints at 1"
    let d = doc(vec![vec![margins(2400, 2400)], text("Body"), vec![foot("Note text")], text(" more")]);
    let p = &printed(&d)[0];
    assert_eq!(run(p, "Body").x, 2400);
    let at = run(p, " Note").x;
    assert!(at < 2400, "{at}");
    assert_eq!(p.rules.iter().map(|r| (r.0, r.2)).collect::<Vec<_>>(), vec![(1200, 2400)]);
    // N1m4: the same code in Format: Document, Initial Codes: the note and
    // the line above it start at 2"
    let mut d = doc(vec![text("Body"), vec![foot("Note text")], text(" more")]);
    d.initial_codes = vec![margins(2400, 2400)];
    let p = &printed(&d)[0];
    let with = run(p, " Note").x;
    assert_eq!(run(p, "Body").x, 2400);
    assert_eq!(p.rules.iter().map(|r| (r.0, r.2)).collect::<Vec<_>>(), vec![(2400, 2400)]);
    d.initial_codes.clear();
    assert_eq!((with - run(&printed(&d)[0], " Note").x, with - at), (1200, 1200));
}

#[test]
fn a_header_has_the_margins_and_font_in_force_at_its_code() {
    setup();
    // 5.1, N1m5a: margins and font in front of the header code
    let d = doc(vec![vec![margins(2400, 2400), c(Code::Font(helv())), head("Head text")], text("Body A"), vec![c(Code::HPg)], text("Body B")]);
    for p in &printed(&d) {
        assert_eq!((run(p, "Head").x, run(p, "Head").font.as_str(), run(p, "Head").size_cpt), (2400, "Helvetica", 1000));
    }
    // N1m5b: behind it: the header keeps the initial ones on every page
    let d = doc(vec![vec![head("Head text"), margins(2400, 2400), c(Code::Font(helv()))], text("Body A"), vec![c(Code::HPg)], text("Body B")]);
    let pages = printed(&d);
    assert_eq!(pages.len(), 2);
    for p in &pages {
        assert_eq!((run(p, "Head").x, run(p, "Head").font == "Helvetica", run(p, "Body").x), (1200, false, 2400));
    }
    // N1m5c: Initial Codes reach it
    let mut d = doc(vec![vec![head("Head text")], text("Body A")]);
    d.initial_codes = vec![margins(2400, 2400)];
    assert_eq!(run(&printed(&d)[0], "Head").x, 2400);
    // 6.2 (N1x1): the Initial Codes only
    like62(true);
    let d = doc(vec![vec![margins(2400, 2400), c(Code::Font(helv())), head("Head text")], text("Body A")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Head").x, run(p, "Head").font == "Helvetica", run(p, "Body").x), (1200, false, 2400));
    like62(false);
}

#[test]
fn a_footer_follows_the_same_rule_and_its_height_is_that_of_its_own_margins() {
    setup();
    // a footer of two lines between narrow margins is three lines high
    // between wide ones: the text of the page ends higher
    let long = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo pppp qqqq rrrr ssss";
    let footer = |s: &str| c(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: text(s) });
    let wide = doc(vec![vec![footer(long)], text("Body")]);
    let narrow = doc(vec![vec![margins(3000, 3000), footer(long)], text("Body")]);
    let ys = |d: &Document| {
        let p = &printed(d)[0];
        let mut v: Vec<i32> = p.runs.iter().filter(|r| r.text.first().is_some_and(|ch| ch.is_ascii_lowercase())).map(|r| r.y).collect();
        v.dedup();
        (v.len(), p.runs.iter().filter(|r| r.text.first().is_some_and(|ch| ch.is_ascii_lowercase())).map(|r| r.x).min().unwrap())
    };
    assert_eq!(ys(&wide), (2, 1200));
    let (lines, x) = ys(&narrow);
    assert!(lines >= 3 && x == 3000, "{lines} {x}");
    // (all of it above the bottom margin)
    let p = &printed(&narrow)[0];
    assert!(p.runs.iter().all(|r| r.y < 13200 - 1200), "{:?}", p.runs.iter().map(|r| r.y).collect::<Vec<_>>());
}

#[test]
fn line_spacing_and_justification_come_from_the_initial_codes_tabs_from_the_text() {
    setup();
    let tabs = TabSet { stops: vec![TabStop { pos: 2400, kind: TabKind::Left, dot_leader: false }, TabStop { pos: 6000, kind: TabKind::Left, dot_leader: false }], relative: true };
    let fmt = vec![c(Code::LineSpacing(200)), c(Code::Just(Justify::Left)), c(Code::TabSet(tabs))];
    let lines = |p: &Page| -> Vec<(i32, i32, i32)> {
        let mut v: Vec<(i32, i32, i32)> = vec![];
        let body = run(p, "Body").y;
        for r in p.runs.iter().filter(|r| r.y < body - 100) {
            match v.last_mut() {
                Some(l) if l.1 == r.y => l.2 = r.x + r.adv.iter().sum::<i32>(),
                _ => v.push((r.x, r.y, r.x + r.adv.iter().sum::<i32>())),
            }
        }
        v
    };
    // 5.1, N1e1 and N1h1, N1h2: in the text in front of the header: it
    // keeps single spacing and Full justification and takes the tab
    // settings
    let d = doc(vec![fmt.clone(), vec![head(&format!("\t{LONG}"))], text("Body text"), vec![foot(&format!("\t{LONG}"))], text(" more")]);
    let p = &printed(&d)[0];
    let h = lines(p);
    assert_eq!(h.len(), 2, "{h:?}");
    assert_eq!((h[0].0, h[1].0, h[1].1 - h[0].1), (3600, 1200, 200), "{h:?}");
    // (Full: the line reaches the right margin)
    assert!(h[0].2 >= 8990, "{h:?}");
    // (the footnote: Full too)
    let n = p.runs.iter().filter(|r| r.y > 6000).map(|r| r.x + r.adv.iter().sum::<i32>()).max().unwrap();
    assert!(n >= 8990, "{n}");
    // N1e2: in the Initial Codes: the header is double spaced and flush
    // left; the note keeps the spacing of its options and is flush left
    let mut d = doc(vec![vec![head(&format!("\t{LONG}"))], text("Body text"), vec![foot(&format!("\t{LONG}"))], text(" more")]);
    d.initial_codes = fmt;
    let p = &printed(&d)[0];
    let h = lines(p);
    assert_eq!((h[0].0, h[1].0, h[1].1 - h[0].1), (3600, 1200, 400), "{h:?}");
    assert!(h[0].2 < 8990, "{h:?}");
    let mut ys: Vec<i32> = p.runs.iter().filter(|r| r.y > 6000 && r.size_cpt == 1200).map(|r| r.y).collect();
    ys.dedup();
    assert!(ys.len() >= 2 && ys.windows(2).all(|w| w[1] - w[0] == 200), "{ys:?}");
}

#[test]
fn endnotes_print_with_the_margins_of_the_initial_codes() {
    setup();
    let end = |s: &str| c(Code::Note { kind: NoteKind::End, els: text(s) });
    // 5.1, N1en1: margins in the text: the endnote prints at 1"
    let d = doc(vec![vec![margins(2400, 2400), c(Code::Font(helv()))], text("Body"), vec![end("Endnote text")], text(" more")]);
    let p = &printed(&d)[0];
    assert_eq!((run(p, "Body").x, run(p, "1.").x, run(p, "1.").font == "Helvetica"), (2400, 1200, false));
    // N1en2: in the Initial Codes: at 2"
    let mut d = doc(vec![text("Body"), vec![end("Endnote text")], text(" more")]);
    d.initial_codes = vec![margins(2400, 2400)];
    assert_eq!(run(&printed(&d)[0], "1.").x, 2400);
    // at an [Endnote Placement] in the middle the text goes on as before
    let d = doc(vec![vec![margins(2400, 2400)], text("Body"), vec![end("Endnote text")], text(" more\n"), vec![c(Code::Fmt(crate::fmt::Fmt::EndPlace)), c(Code::HPg)], text("After")]);
    let pages = printed(&d);
    assert_eq!(run(&pages[0], "1.").x, 1200);
    assert_eq!(run(pages.last().unwrap(), "After").x, 2400);
}

// ------------------------------------------------ graphics lines (37b)

#[test]
fn a_graphics_line_in_a_header_footer_or_footnote_is_drawn() {
    setup();
    let line = || c(Code::GLine(crate::gfx::GLine::new(false, 0)));
    let with_line = |s: &str| {
        let mut v = text(s);
        v.push(c(Code::HRt));
        v.push(line());
        v
    };
    let hf = |which: u8, s: &str| c(Code::HeadFoot { which, occ: Occurrence::Every, els: with_line(s) });
    // a header: text, and a line from margin to margin on the next line
    let d = doc(vec![vec![hf(0, "Head")], text("Body A"), vec![c(Code::HPg)], text("Body B")]);
    let pages = printed(&d);
    assert_eq!(pages.len(), 2);
    for p in &pages {
        let r: Vec<_> = p.rules.iter().filter(|r| r.2 == 7800).collect();
        assert_eq!(r.len(), 1, "{:?}", p.rules);
        let head = run(p, "Head").y;
        assert!(r[0].0 == 1200 && r[0].1 > head && r[0].1 < head + 300 && r[0].1 < run(p, "Body").y, "{:?} {head}", r[0]);
    }
    // … between the margins the header has (in force at its code)
    let d = doc(vec![vec![margins(2400, 2400), hf(0, "Head")], text("Body")]);
    assert!(printed(&d)[0].rules.iter().any(|r| (r.0, r.2) == (2400, 5400)), "{:?}", printed(&d)[0].rules);
    // a footer
    let d = doc(vec![vec![hf(2, "Foot")], text("Body")]);
    let p = &printed(&d)[0];
    assert!(p.rules.iter().any(|r| (r.0, r.2) == (1200, 7800) && r.1 > run(p, "Foot").y && r.1 < 13200 - 1200), "{:?}", p.rules);
    // a footnote: the line of the note below its text (the separator
    // above the notes is 2" long)
    let d = doc(vec![text("Body"), vec![c(Code::Note { kind: NoteKind::Foot, els: with_line("Note") })]]);
    let p = &printed(&d)[0];
    let note = run(p, " Note").y;
    assert!(p.rules.iter().any(|r| r.2 == 2400 && r.1 < note), "{:?}", p.rules);
    assert!(p.rules.iter().any(|r| (r.0, r.2) == (1200, 7800) && r.1 > note && r.1 < 13200 - 1200), "{:?} {note}", p.rules);
    // a vertical line "full page" in a header is as long as the page of
    // no end the header is laid out on: left out, nothing else is lost
    let d = doc(vec![vec![c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: vec![c(Code::GLine(crate::gfx::GLine::new(true, 0))), El::Ch('H')] })], text("Body")]);
    let p = &printed(&d)[0];
    assert!(p.rules.iter().all(|r| r.3 < 13200) && run(p, "H").x == 1200, "{:?}", p.rules);
}

// --------------------------------------------------------- keys

use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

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

fn plain(els: &[El]) -> String {
    els.iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).collect()
}

/// Issue 38a: Shift-F3 with a block on, inside a footnote and a header.
#[test]
fn switch_on_a_block_changes_the_case_in_a_note_and_a_header() {
    let mut wp = new_wp(false);
    keys(&mut wp, "Body");
    // Ctrl-F7, 1 Footnote, 1 Create
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    keys(&mut wp, "note text");
    f(&mut wp, F::Block);
    for _ in 0..4 {
        f(&mut wp, F::Left);
    }
    f(&mut wp, F::Switch);
    let s = screen(&wp);
    assert!(s[24].starts_with("1 Uppercase; 2 Lowercase"), "{}", s.join("\n"));
    keys(&mut wp, "1");
    assert!(wp.in_sub_editor(), "still in the note");
    f(&mut wp, F::Exit);
    let note = wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(plain(els)) } else { None });
    assert_eq!(note.as_deref(), Some("note TEXT"));
    // without a block Shift-F3 still goes to the other document and the
    // note stays open in its own
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    keys(&mut wp, "second");
    f(&mut wp, F::Switch);
    assert_eq!(wp.cur, 1);
    f(&mut wp, F::Switch);
    assert!(wp.cur == 0 && wp.in_sub_editor());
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
    assert!(screen(&wp)[24].starts_with("1 Uppercase; 2 Lowercase"));
    keys(&mut wp, "2");
    f(&mut wp, F::Block);
    f(&mut wp, F::Home);
    f(&mut wp, F::Left);
    f(&mut wp, F::Switch);
    keys(&mut wp, "u");
    f(&mut wp, F::Exit);
    let hf = wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(plain(els)) } else { None });
    assert_eq!(hf.as_deref(), Some("MY head"));
}

/// Issue 32b: Shift-F8 in "Style for Number in Note" gives the lines of
/// choices of 5.1 and puts the code chosen into the style.
#[test]
fn shift_f8_in_a_note_number_style_gives_the_code_menus() {
    let mut wp = new_wp(false);
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "14");
    assert_eq!(screen(&wp)[0], "Footnote Options");
    keys(&mut wp, "4");
    f(&mut wp, F::Format);
    assert_eq!(screen(&wp)[24], "1 Line; 2 Page; 3 Other: 0");
    assert_eq!(screen(&wp)[0], "Footnote Options", "the options stay on the screen");
    keys(&mut wp, "1");
    assert_eq!(screen(&wp)[24], "1 Hyphen; 2 HZone; 3 /; 4 Justification; 5 Line; 6 Margins; 7 Tab Set; 8 W/O: 0");
    keys(&mut wp, "6");
    assert!(screen(&wp)[24].ends_with("[SUPRSCPT][Note Num][suprscpt] [L/R Mar]"), "{}", screen(&wp)[24]);
    // the other levels, by number and by letter
    for (path, want, code) in [
        ("2", "1 Cntr; 2 Force; 3 Hdr; 4 Ftr; 5 T/B Mar; 6 PgNum; 7 Sz/Typ; 8 Sup: 0", ""),
        ("2n", "Page Number: 1 New; 2 Style; 3 Insert; 4 Position: 0", ""),
        ("2n3", "", "[Insert Pg Num]"),
        ("23", "1 Header A; 2 Header B: 0", ""),
        ("p4b", "", "[Footer B]"),
        ("11", "1 On; 2 Off: 0", ""),
        ("1y2", "", "[Hyph Off]"),
        ("15", "1 Line Height; 2 Line Numbering; 3 Line Spacing: 0", ""),
        ("1ls", "", "[Ln Spacing]"),
        ("18", "1 On; 2 Off: 0", ""),
        ("1w1", "", "[W/O On]"),
        ("37", "1 Kerning; 2 Ptr Cmnd; 3 Width Adj; 4 Just Lim; 5 BLine; 6 Leading: 0", ""),
        ("3p3", "", "[Wrd/Ltr Spacing]"),
        ("o9", "", "[Brdr Opt]"),
    ] {
        f(&mut wp, F::Format);
        keys(&mut wp, path);
        let s = screen(&wp);
        if code.is_empty() {
            assert_eq!(s[24], want, "{path}");
            f(&mut wp, F::Cancel);
        } else {
            assert!(s[24].ends_with(code), "{path}: {}", s[24]);
            f(&mut wp, F::Backspace);
        }
    }
    // 3 Other: two rows, as 5.1 breaks it
    f(&mut wp, F::Format);
    keys(&mut wp, "3");
    let s = screen(&wp);
    assert_eq!((s[23].as_str(), s[24].as_str()), ("1 Advance; 2 Block Protect; 3 Conditional EOP; 4 Decimal Char; 5 Language;", "6 Overstrike; 7 Printer Functions; 8 Underline Spaces/Tabs; 9 Border Opt: 0"));
    f(&mut wp, F::Cancel);
    // every code of the menus can be held by the prompt and comes back
    for l in crate::stylecodes::LEVELS {
        for it in l.items {
            if let crate::stylecodes::Pick::Code(n) = it.1 {
                assert!(crate::stylecodes::ch(n).is_some(), "{n}");
            }
        }
    }
    let all: String = crate::stylecodes::NAMES.concat();
    assert_eq!(crate::stylecodes::reveal(&crate::stylecodes::parse(&all)), all);
    assert_eq!(crate::stylecodes::strip(&format!("[Tab]{all}[Note Num]")), "[Tab][Note Num]");
    // Enter keeps the style, Exit leaves the options: [Ftn Opt] holds it
    f(&mut wp, F::Enter);
    assert_eq!(screen(&wp)[24], "Selection: 0");
    f(&mut wp, F::Exit);
    let o = crate::notes::opts_at(&wp.ed_ref().doc, wp.ed_ref().cursor, false);
    assert_eq!(o.note_style, "[Tab][SUPRSCPT][Note Num][suprscpt] [L/R Mar]");
    // a note prints as with the style without the code: it has no values
    // and changes nothing (5.1: run N1g4)
    wp.ed().insert_code(Code::Note { kind: NoteKind::Foot, els: text("Note text") });
    let mut d = wp.ed_ref().doc.clone();
    let with: Vec<(i32, i32, String)> = printed(&d)[0].runs.iter().map(|r| (r.x, r.y, r.text.iter().collect())).collect();
    d.els.retain(|e| !matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::NoteOpt(_)))));
    let without: Vec<(i32, i32, String)> = printed(&d)[0].runs.iter().map(|r| (r.x, r.y, r.text.iter().collect())).collect();
    assert_eq!(with, without);
    assert!(with.iter().all(|r| !r.2.contains('[')), "{with:?}");
    // the editing screen of the note shows no such code either
    f(&mut wp, F::Footnote);
    keys(&mut wp, "12");
    f(&mut wp, F::Enter);
    assert!(wp.in_sub_editor());
    assert!(!screen(&wp).join("\n").contains("L/R"), "{}", screen(&wp).join("\n"));
    f(&mut wp, F::Exit);
}

/// The editing screen of a header shows it between the margins it prints
/// with: those in force where its code stands or goes in (5.1).
#[test]
fn the_editing_screen_of_a_header_has_the_margins_in_force_at_its_code() {
    let mut wp = new_wp(false);
    wp.ed().insert_code(Code::LRMargin { left: 2400, right: 2400 });
    keys(&mut wp, "Body");
    f(&mut wp, F::Format);
    keys(&mut wp, "2312");
    keys(&mut wp, "Head");
    assert!(wp.in_sub_editor());
    assert_eq!(wp.ed_ref().doc.nest_start, vec![margins(2400, 2400)]);
    let s = screen(&wp);
    // (2" from the left edge)
    let wide = s[0].find("Head").unwrap();
    assert!(s[24].ends_with("Pos 2.4\""), "{}", s.join("\n"));
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    // nothing of it went into the document: its Initial Codes are empty,
    // the header holds its text alone
    let d = &wp.ed_ref().doc;
    assert!(d.initial_codes.is_empty() && d.nest_start.is_empty());
    assert!(d.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { els, .. }) if *els == text("Head"))), "{:?}", d.els);
    // the header in front of the margin code: the document's own margins
    let mut wp = new_wp(false);
    f(&mut wp, F::Format);
    keys(&mut wp, "2312");
    keys(&mut wp, "Head");
    assert!(wp.ed_ref().doc.nest_start.is_empty());
    let s = screen(&wp);
    assert!(s[24].ends_with("Pos 1.4\"") && s[0].find("Head").unwrap() < wide, "{}", s.join("\n"));
    f(&mut wp, F::Exit);
    f(&mut wp, F::Exit);
    // a footnote: the margins of the text do not reach it (5.1: N1m1b)
    let mut wp = new_wp(false);
    wp.ed().insert_code(Code::LRMargin { left: 2400, right: 2400 });
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    assert!(wp.ed_ref().doc.nest_start.is_empty());
    f(&mut wp, F::Exit);
    // 6.2: the header starts with the Initial Codes only (N1x1)
    let mut wp = new_wp(false);
    like62(true);
    wp.ed().insert_code(Code::LRMargin { left: 2400, right: 2400 });
    f(&mut wp, F::Format);
    keys(&mut wp, "2312");
    assert!(wp.in_sub_editor() && wp.ed_ref().doc.nest_start.is_empty());
    like62(false);
}

/// A table in a header has its lines; what a header starts with is never
/// part of what is saved.
#[test]
fn a_table_in_a_header_has_its_lines_and_nothing_new_is_stored() {
    setup();
    let table = vec![c(Code::TblDef { cols: vec![3000, 3000] }), c(Code::Row), c(Code::Cell), El::Ch('a'), c(Code::Cell), El::Ch('b'), c(Code::TblOff)];
    let d = doc(vec![vec![c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: table })], text("Body")]);
    let p = &printed(&d)[0];
    let body = run(p, "Body").y;
    assert!(p.rules.len() >= 4 && p.rules.iter().all(|r| r.1 >= 1200 && r.1 < body), "{:?} {body}", p.rules);
    // the stored document: the same with and without what the layout
    // gives a header to start with
    let mut d = doc(vec![vec![margins(2400, 2400), head("Head")], text("Body"), vec![foot("Note")]]);
    let before = crate::stream::write(&d);
    let _ = printed(&d);
    d.nest_start = vec![margins(1, 1)];
    assert_eq!(crate::stream::write(&d), before);
    assert!(!before.contains("nest"));
}
