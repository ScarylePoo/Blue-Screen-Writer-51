//! Round 2.0.12 (FG): fixes after the second review.  A note that starts
//! with `[L/R Mar]` is stored, shown and printed as in 2.0.11; the Smart
//! Quotes question of 5.1 changes nothing when it is only confirmed; the
//! options code a style brings counts for the files of other programs;
//! `~~` in a label is one character and no letter.

use crate::doc::{Attr, Code, Document, El, NoteKind, StyleDef, StyleKind};
use crate::fmt::Fmt;
use crate::grid::{F_BOLD, Grid, Style};
use crate::keys::{Func as F, Input};
use crate::layout::{MonoMetrics, layout};
use crate::notes::NoteOpts;
use crate::page::{Page, Run};
use crate::settings::Settings;
use crate::ui::Wp;

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut s = Settings::default();
    crate::compat::set(&mut s, "headers", false);
    crate::compat::load(&s);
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

/// The usual settings in the shared file, whatever the test saved.
struct Usual;
impl Drop for Usual {
    fn drop(&mut self) {
        let _ = Settings::default().save();
        crate::dlg::set(false);
    }
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        if ch == '\n' { wp.input(Input::Func(F::Enter)) } else { wp.input(Input::Char(ch)) }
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

fn margins(l: i32, r: i32) -> El {
    c(Code::LRMargin { left: l, right: r })
}

fn opt(end: bool) -> El {
    c(Code::Fmt(Fmt::NoteOpt(Box::new(NoteOpts::new(end)))))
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

fn s(r: &Run) -> String {
    r.text.iter().collect()
}

fn dump(p: &[Page]) -> Vec<(String, i32, i32)> {
    p.iter().flat_map(|p| &p.runs).map(|r| (s(r), r.x, r.y)).collect()
}

fn note_of(d: &Document) -> Vec<El> {
    d.els.iter().find_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(els.clone()) } else { None }).unwrap()
}

const LONG: &str = "Small note that is long enough to fill more than one line of the page between its margins and then some more words";

/// 1.  A note stored as `[L/R Mar]text`, no options code anywhere: the
/// number stands in front of the code as in 2.0.11 (the margin counts
/// from the second line), on paper, on the screen and in the note's
/// editing screen, and opening the note stores it unchanged.
#[test]
fn a_note_that_starts_with_margins_is_as_in_2_0_11() {
    setup();
    let mut n = vec![margins(2400, 2400)];
    n.extend(text(LONG));
    let a = doc(vec![text("Body text"), vec![c(Code::Note { kind: NoteKind::Foot, els: n.clone() })], text(" more")]);
    // what 2.0.11 laid out: the number in the style of the options, then
    // the note as it is stored
    let o = NoteOpts::new(false);
    let mut old = crate::notes::style_els(&o.note_style);
    old.extend(n.clone());
    let b = doc(vec![text("Body text"), vec![c(Code::Note { kind: NoteKind::Foot, els: old.clone() })], text(" more")]);
    let (pa, pb) = (dump(&printed(&a)), dump(&printed(&b)));
    assert_eq!(pa, pb);
    // (the values 2.0.11 prints: the number behind a tab from the left
    // margin of the page, the first line broken for that margin, the
    // rest at the note's)
    let num = pa.iter().find(|r| r.0 == "1" && r.2 > 6000).unwrap();
    assert_eq!(num.1, 1800, "{pa:?}");
    let lines: Vec<&(String, i32, i32)> = pa.iter().filter(|r| r.2 > num.2 && !r.0.trim().is_empty()).collect();
    assert!(lines[0].1 < 2400 && lines[0].2 - num.2 < 100, "{pa:?}");
    // (2.0.11 took "the" on this line too, by letting the spaces go to
    // 60 %.  Measured in round 2.0.14, real 5.1, PostScript printer,
    // Courier 10 pitch: a fully justified line of a footnote ends as one
    // of the text, by the right hyphenation zone, 4 % of the note's line:
    // a note between the margins of the page took 66 and 67 characters
    // on its 65, never more; a note with margins of 2" of its own took
    // 46 on its 45.  "of" begins in front of the margin and ends within
    // the zone, "the" begins behind the margin.)
    assert_eq!(lines[0].0.trim_end(), "Small note that is long enough to fill more than one line of", "{pa:?}");
    assert!(lines[1..].iter().all(|r| r.1 == 2400) && lines.len() >= 2, "{pa:?}");
    let (la, lb) = (layout(&a, &MonoMetrics), layout(&b, &MonoMetrics));
    assert_eq!(la.lines.iter().map(|x| (x.start, x.end, x.page)).collect::<Vec<_>>(), lb.lines.iter().map(|x| (x.start, x.end, x.page)).collect::<Vec<_>>());
    // the editing screen: the number first; back: the note as it was
    let (shown, at) = crate::notes::for_editing(&o, &n);
    assert_eq!((&shown, at), (&old, old.len() - n.len()));
    assert_eq!(crate::notes::after_editing(&o, shown), n);
    assert_eq!(crate::notes::with_number(&o, "1", &n)[..4], [c(Code::Tab), c(Code::AttrOn(Attr::Superscript)), El::Ch('1'), c(Code::AttrOff(Attr::Superscript))]);
}

/// 1, by the keys: Ctrl-F7 1 1, Shift-F8 1 7 (2", 2"), text, F7; then the
/// note opened and left again.
#[test]
fn a_margin_typed_in_a_note_stays_behind_the_number() {
    let mut wp = new_wp();
    keys(&mut wp, "Body");
    f(&mut wp, F::Footnote);
    keys(&mut wp, "11");
    f(&mut wp, F::Format);
    keys(&mut wp, "17");
    // the unit is typed: the units setting is shared by all tests
    keys(&mut wp, "2\"\n2\"\n");
    f(&mut wp, F::Exit);
    keys(&mut wp, "note text");
    f(&mut wp, F::Exit);
    let n1 = note_of(&wp.ed_ref().doc);
    let mut want = vec![margins(2400, 2400)];
    want.extend(text("note text"));
    assert_eq!(n1, want);
    let p1 = dump(&printed(&wp.ed_ref().doc));
    wp.ed().cursor = 0;
    wp.ed().modified = false;
    f(&mut wp, F::Footnote);
    keys(&mut wp, "12");
    f(&mut wp, F::Enter);
    // (the number in front, the code behind it)
    let shown = wp.ed_ref().doc.els.clone();
    let k = shown.iter().position(|e| *e == margins(2400, 2400)).unwrap();
    assert!(shown[..k].iter().any(crate::notes::is_num), "{shown:?}");
    f(&mut wp, F::Exit);
    assert_eq!(note_of(&wp.ed_ref().doc), n1);
    let p2 = dump(&printed(&wp.ed_ref().doc));
    assert_eq!(p1, p2);
    let num = p1.iter().find(|r| r.0 == "1" && r.2 > 6000).unwrap();
    assert_eq!(num.1, 1800, "{p1:?}");
}

/// 5.  An options code that only a style brings: the files of other
/// programs get the formatting of the note as the print has it.
#[test]
fn the_options_code_of_a_style_counts_for_other_files() {
    setup();
    let mut d = doc(vec![vec![margins(2400, 2400), c(Code::OpenStyle("O".into())), margins(1200, 1200)], text("Body text"), vec![c(Code::Note { kind: NoteKind::Foot, els: text("Note text") })], text(" more")]);
    d.styles.push(StyleDef { name: "O".into(), kind: StyleKind::Open, on: vec![c(Code::AttrOn(Attr::Bold)), opt(false), c(Code::AttrOff(Attr::Bold))], ..Default::default() });
    assert!(crate::layout::has_note_opt(&d));
    let at = d.els.iter().position(|e| matches!(e, El::Code(Code::Note { .. }))).unwrap();
    let start = crate::layout::note_start_at(&d, at, false);
    assert_eq!(start, vec![margins(2400, 2400), c(Code::AttrOn(Attr::Bold))]);
    let baked = crate::notes::for_export(&d).expect("the note takes something");
    let n = note_of(&baked);
    assert_eq!(n[..2], start[..]);
    assert_eq!(n.last(), Some(&c(Code::AttrOff(Attr::Bold))));
    // the print has it too
    let p = printed(&d);
    let r = p.iter().flat_map(|p| &p.runs).find(|r| s(r).contains("Note text")).unwrap();
    assert!(r.attrs.has(Attr::Bold) && r.x >= 2400, "{}", r.x);
    // the file: the paragraph of the note is indented, its text bold
    // (the XML written, not this program's reading of it)
    let x = crate::odt::write_fodt(&d);
    let k = x.find("Note text").unwrap();
    let span = &x[x[..k].rfind("<text:span").unwrap()..k];
    let name = &span[span.find("text:style-name=\"").unwrap() + 17..];
    let name = &name[..name.find('"').unwrap()];
    let st = &x[x.find(&format!("<style:style style:name=\"{name}\"")).unwrap()..];
    assert!(st[..st.find("</style:style>").unwrap()].contains("fo:font-weight=\"bold\""), "{name}");
    // a style that is not used, or no options code: nothing to write
    let mut e = d.clone();
    e.els.retain(|x| !matches!(x, El::Code(Code::OpenStyle(_))));
    assert!(!crate::layout::has_note_opt(&e) && crate::notes::for_export(&e).is_none());
}

/// 6.  `Starts` from the styles written out that the layout already has
/// is the one it makes itself.
#[test]
fn starts_with_the_given_stream_are_the_same() {
    setup();
    let mut d = doc(vec![
        vec![c(Code::OpenStyle("M".into())), opt(false), margins(1800, 1800)],
        text("Body text"),
        vec![c(Code::Note { kind: NoteKind::Foot, els: text("Note text") })],
        text(" more\n"),
        vec![c(Code::StyleOn("B".into())), opt(true), c(Code::StyleOff("B".into())), c(Code::Note { kind: NoteKind::End, els: text("End text") })],
    ]);
    d.styles.push(StyleDef { name: "M".into(), kind: StyleKind::Open, on: vec![margins(2400, 2400)], ..Default::default() });
    d.styles.push(StyleDef { name: "B".into(), kind: StyleKind::Paired, on: vec![c(Code::AttrOn(Attr::Bold))], off: vec![c(Code::AttrOff(Attr::Bold))], ..Default::default() });
    let v = crate::styles::virtual_stream(&d).unwrap();
    let (a, b) = (crate::layout::Starts::new(&d), crate::layout::Starts::with(&d, Some(&v)));
    let mut seen = 0;
    for (i, e) in d.els.iter().enumerate() {
        if let El::Code(Code::Note { kind, .. }) = e {
            let end = *kind == NoteKind::End;
            assert_eq!(a.note_codes(&d, i, end), b.note_codes(&d, i, end));
            assert!(!a.note_codes(&d, i, end).is_empty());
            seen += 1;
        }
        assert_eq!(a.codes(&d, i, true), b.codes(&d, i, true));
    }
    assert_eq!(seen, 2);
}

fn aids_line(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect();
    rows.into_iter().find(|l| l.contains("Smart Quotes")).unwrap()
}

/// 4.  Typing Aids of 5.1, 1 Smart Quotes: the state confirmed (Enter, or
/// the answer it already has) keeps the marks chosen in the QuickCorrect
/// box of 6.2; with one kind on, Enter leaves it so; a real change sets
/// both kinds and clears the marks.
#[test]
fn smart_quotes_confirmed_keeps_the_marks() {
    let _usual = Usual;
    let marks = [Some('‹'), None, Some('‟'), None];
    let fresh = |double: bool, single: Option<bool>| {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        wp.settings = Settings::parse("quote_lang=US\n");
        wp.settings.interface = "51".into();
        wp.settings.ext.smart_quotes = double;
        wp.settings.ext.qc.single = single;
        wp.settings.ext.qc.marks = marks;
        wp.push(crate::aids::setup_screen());
        wp
    };
    let state = |wp: &Wp| (wp.settings.ext.smart_quotes, wp.settings.ext.qc.single, wp.settings.ext.qc.marks);
    let enter = Input::Func(F::Enter);
    let (y, n) = (Input::Char('y'), Input::Char('n'));
    // (double, single, the key, changed to)
    for (double, single, key, to) in [
        (true, None, &enter, None),
        (true, None, &y, None),
        (true, None, &n, Some(false)),
        (false, None, &enter, None),
        (false, None, &n, None),
        (false, None, &y, Some(true)),
        (true, Some(false), &enter, None),
        (false, Some(true), &enter, None),
        (true, Some(false), &Input::Func(F::Down), None),
        (true, Some(false), &y, Some(true)),
        (true, Some(false), &n, Some(false)),
        (false, Some(true), &y, Some(true)),
        (false, Some(true), &n, Some(false)),
    ] {
        let mut wp = fresh(double, single);
        let (before, line) = (state(&wp), aids_line(&wp));
        wp.input(Input::Char('1'));
        wp.input(key.clone());
        match to {
            None => {
                assert_eq!(state(&wp), before, "{double} {single:?} {key:?}");
                assert_eq!(aids_line(&wp), line);
            }
            Some(on) => {
                assert_eq!(state(&wp), (on, None, [None; 4]), "{double} {single:?} {key:?}");
                assert!(aids_line(&wp).ends_with(if on { "  Yes" } else { "  No" }));
            }
        }
        // the question is gone either way: 1 asks again
        wp.input(Input::Char('1'));
        wp.input(Input::Func(F::Cancel));
        assert!(aids_line(&wp).contains("Smart Quotes"));
    }
}

/// 7.  `~~` in a label is one `~` on the screen and marks no letter: the
/// key behind it is bold where it stands, the widths count it once.
#[test]
fn a_tilde_of_a_name_is_one_character() {
    let st = Style::new(crate::grid::Rgb(0xffffff), crate::grid::Rgb(0));
    let hi = st.flags(F_BOLD);
    let mut g = Grid::new(40, 2, st);
    let label = "LETTER~~1 ~Replace; 2 ~Look";
    let end = g.text_menu(0, 0, label, st, hi);
    let row: String = g.cells[..40].iter().map(|c| c.ch).collect();
    assert_eq!(row.trim_end(), "LETTER~1 Replace; 2 Look");
    assert_eq!(end, 24);
    let bold: Vec<usize> = (0..40).filter(|&k| g.cells[k].flags & F_BOLD != 0).collect();
    // R of Replace, 2, L of Look: nothing in the name
    assert_eq!(bold, vec![9, 18, 20]);
    assert_eq!(crate::grid::width(label), 24);
    assert_eq!(crate::dlg::width(label), 24);
    assert_eq!(crate::dlg::mnemonic(label), Some('r'));
    assert_eq!(crate::dlg::mnemonic("A~~B"), None);
    assert_eq!(crate::dlg::mnemonic("A~~~B"), Some('b'));
    assert_eq!(crate::dlg::width("A~~~B"), 3);
    assert_eq!(crate::dlg::mnemonic("~Plain"), Some('p'));
    assert_eq!(crate::dlg::width("~Plain"), 5);
    // a key behind the name
    let mut g = Grid::new(40, 1, st);
    g.text_menu(0, 0, "X~~1: 1 ~Yes", st, hi);
    let row: String = g.cells.iter().map(|c| c.ch).collect();
    assert_eq!(row.trim_end(), "X~1: 1 Yes");
    let bold: Vec<usize> = (0..40).filter(|&k| g.cells[k].flags & F_BOLD != 0).collect();
    assert_eq!(bold, vec![5, 7]);
}
