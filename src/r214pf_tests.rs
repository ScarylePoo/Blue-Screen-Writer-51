//! Tests of round 2.0.14, helper PF.
//! Large documents (issue 66, forum post 109): generated documents of
//! several hundred pages; the quick paths of the layout against the full
//! pass; Compare on two such documents; what a key costs.

use crate::doc::{Attr, Code, Document, El, FontSpec, Justify, Mark, NoteKind, Occurrence};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

/// A small generator of numbers (the same on every machine).
pub(crate) struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) ^ (self.0 >> 17)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

const WORDS: &[&str] = &[
    "the", "of", "and", "a", "to", "in", "is", "that", "it", "was", "for", "on", "are", "as", "with", "his", "they", "at", "be", "this", "from", "have", "or", "by", "one", "had", "not", "but", "what", "all", "were", "when", "we", "there",
    "can", "an", "your", "which", "their", "said", "if", "do", "will", "each", "about", "how", "up", "out", "them", "then", "she", "many", "some", "so", "these", "would", "other", "into", "has", "more", "her", "two", "like", "him",
    "see", "time", "could", "no", "make", "than", "first", "been", "its", "who", "now", "people", "my", "made", "over", "did", "down", "only", "way", "find", "use", "may", "water", "long", "little", "very", "after", "words",
    "called", "just", "where", "most", "know", "translation", "chapter", "authority", "reference", "paragraph", "considerable", "understanding", "nevertheless", "responsibility", "Maria", "harbour", "window", "morning",
];

fn push_str(els: &mut Vec<El>, s: &str) {
    els.extend(s.chars().map(El::Ch));
}

fn words(els: &mut Vec<El>, r: &mut Rng, n: usize) {
    for k in 0..n {
        if k > 0 {
            els.push(El::Ch(' '));
        }
        push_str(els, WORDS[r.below(WORDS.len())]);
    }
}

/// A document of about `paras` paragraphs as a long real one has them:
/// attributes, font changes, footnotes and endnotes, a header and a
/// footer, tabs and indents, small tables, index marks, targets and
/// references, hard pages; all from `seed`.
pub(crate) fn big_doc(seed: u64, paras: usize) -> Document {
    let mut r = Rng(seed);
    let mut els: Vec<El> = Vec::new();
    let mut hd = vec![];
    push_str(&mut hd, "A long document");
    els.push(El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: hd }));
    let mut ft = vec![El::Code(Code::Center)];
    push_str(&mut ft, "Page ^B");
    els.push(El::Code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: ft }));
    let mut targets = 0usize;
    for p in 0..paras {
        match r.below(40) {
            0 => {
                // a heading
                els.push(El::Code(Code::AttrOn(Attr::Bold)));
                els.push(El::Code(Code::Center));
                words(&mut els, &mut r, 4);
                els.push(El::Code(Code::AttrOff(Attr::Bold)));
                els.push(El::Code(Code::HRt));
                els.push(El::Code(Code::HRt));
                continue;
            }
            1 => {
                // a small table
                els.push(El::Code(Code::TblDef { cols: vec![2400, 2400, 2400] }));
                for row in 0..3 {
                    els.push(El::Code(Code::Row));
                    for _ in 0..3 {
                        els.push(El::Code(Code::Cell));
                        words(&mut els, &mut r, 2 + row);
                    }
                }
                els.push(El::Code(Code::TblOff));
                els.push(El::Code(Code::HRt));
                continue;
            }
            2 => {
                // lines with tabs
                for _ in 0..4 {
                    words(&mut els, &mut r, 1);
                    els.push(El::Code(Code::Tab));
                    words(&mut els, &mut r, 2);
                    els.push(El::Code(Code::Tab));
                    words(&mut els, &mut r, 1);
                    els.push(El::Code(Code::HRt));
                }
                els.push(El::Code(Code::HRt));
                continue;
            }
            3 if p % 3 == 0 => {
                els.push(El::Code(Code::HPg));
                continue;
            }
            4 => {
                els.push(El::Code(Code::Font(FontSpec { name: if r.below(2) == 0 { "Times New Roman".into() } else { "Courier New".into() }, size_cpt: 1200 })));
            }
            5 => els.push(El::Code(Code::Indent)),
            _ => els.push(El::Code(Code::Tab)),
        }
        let n = 30 + r.below(90);
        let mut k = 0;
        while k < n {
            if k > 0 {
                els.push(El::Ch(' '));
            }
            match r.below(60) {
                0 => {
                    let a = [Attr::Bold, Attr::Underline, Attr::Italic][r.below(3)];
                    els.push(El::Code(Code::AttrOn(a)));
                    words(&mut els, &mut r, 3);
                    els.push(El::Code(Code::AttrOff(a)));
                    k += 3;
                }
                1 => {
                    words(&mut els, &mut r, 1);
                    let mut note = vec![];
                    words(&mut note, &mut r, 8 + p % 20);
                    els.push(El::Code(Code::Note { kind: if r.below(8) == 0 { NoteKind::End } else { NoteKind::Foot }, els: note }));
                    k += 1;
                }
                2 if r.below(2) == 0 => {
                    els.push(El::Code(Code::Mark(Mark::Index { heading: WORDS[90 + r.below(18)].into(), sub: String::new() })));
                    words(&mut els, &mut r, 1);
                    k += 1;
                }
                3 if r.below(4) == 0 => {
                    targets += 1;
                    els.push(El::Code(Code::Mark(Mark::Target { name: format!("t{targets}") })));
                    words(&mut els, &mut r, 1);
                    k += 1;
                }
                4 if r.below(4) == 0 && targets > 0 => {
                    push_str(&mut els, "see page ");
                    els.push(El::Code(Code::Mark(Mark::Ref { name: format!("t{}", 1 + r.below(targets)), kind: 0, text: "?".into() })));
                    k += 2;
                }
                _ => {
                    words(&mut els, &mut r, 1);
                    k += 1;
                }
            }
        }
        els.push(El::Ch('.'));
        els.push(El::Code(Code::HRt));
        if r.below(3) > 0 {
            els.push(El::Code(Code::HRt));
        }
    }
    let mut d = Document::new();
    d.els = els;
    d
}

fn fresh() -> Wp {
    crate::dlg::set(false);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp.settings.screen_mode = "text".into();
    wp.settings.default_dir = None;
    wp.cwd = std::env::temp_dir();
    wp
}

fn draw(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn ms(t: std::time::Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// What one key and the redraw after it cost, in a generated document.
/// Not a test of anything: `--ignored --nocapture pf_timing` prints the table.
#[test]
#[ignore]
fn pf_timing() {
    let paras: usize = std::env::var("PF_PARAS").ok().and_then(|s| s.parse().ok()).unwrap_or(2600);
    let t = std::time::Instant::now();
    let doc = big_doc(7, paras);
    println!("generated {} elements in {:.0} ms; size of El {} bytes", doc.els.len(), ms(t), std::mem::size_of::<El>());
    let mut wp = fresh();
    crate::editor::VERIFY_QUICK.with(|v| v.set(false));
    crate::layout::VERIFY_SCOPE.with(|v| v.set(false));
    let t = std::time::Instant::now();
    *wp.ed() = crate::editor::Editor::with_doc(doc, None);
    let (a, b, c) = (ms(t), wp.ed().layout.pages, wp.ed().layout.lines.len());
    println!("first layout {a:.0} ms; pages {b}; lines {c}");
    let t = std::time::Instant::now();
    wp.ed().relayout();
    println!("relayout {:.0} ms", ms(t));
    for reveal in [false, true] {
        if reveal {
            wp.input(Input::Func(F::RevealCodes));
        }
        for (name, frac) in [("start", 0.0), ("middle", 0.5), ("end", 1.0)] {
            let n = wp.ed().doc.els.len();
            let mut at = ((n as f64) * frac) as usize;
            // a place in plain text
            while at > 0 && at < n && !(matches!(wp.ed().doc.els[at], El::Ch(' ')) && matches!(wp.ed().doc.els[at - 1], El::Ch(c) if c != ' ')) {
                at -= 1;
            }
            if frac == 1.0 {
                at = n;
            }
            wp.ed().cursor = at;
            wp.input(Input::Func(F::Left));
            wp.input(Input::Func(F::Right));
            let _ = draw(&wp);
            let mut row = format!("{:6} reveal={:5}", name, reveal);
            let mut step = |label: &str, wp: &mut Wp, i: Input| {
                let t = std::time::Instant::now();
                wp.input(i);
                let a = ms(t);
                let t = std::time::Instant::now();
                let _ = draw(wp);
                let b = ms(t);
                row.push_str(&format!(" | {label} {a:.1}+{b:.1}"));
            };
            step("char", &mut wp, Input::Char('x'));
            step("char", &mut wp, Input::Char('y'));
            step("space", &mut wp, Input::Char(' '));
            step("bksp", &mut wp, Input::Func(F::Backspace));
            step("enter", &mut wp, Input::Func(F::Enter));
            step("left", &mut wp, Input::Func(F::Left));
            step("up", &mut wp, Input::Func(F::Up));
            step("down", &mut wp, Input::Func(F::Down));
            step("scrdn", &mut wp, Input::Func(F::ScreenDown));
            step("pgdn", &mut wp, Input::Func(F::PgDn));
            step("pgup", &mut wp, Input::Func(F::PgUp));
            println!("{row}");
        }
    }
}

#[test]
#[ignore]
fn pf_profile() {
    let m = crate::fonts::TtfMetrics::new();
    for paras in [650usize, 1300, 2600] {
        let base = big_doc(7, paras);
        for variant in ["full", "nonotes", "notables", "nomarks", "nohf", "nofont"] {
            if paras != 1300 && variant != "full" {
                continue;
            }
            let mut d = base.clone();
            d.els.retain(|e| match variant {
                "nonotes" => !matches!(e, El::Code(Code::Note { .. })),
                "notables" => !matches!(e, El::Code(Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff)),
                "nomarks" => !matches!(e, El::Code(Code::Mark(_))),
                "nohf" => !matches!(e, El::Code(Code::HeadFoot { .. })),
                "nofont" => !matches!(e, El::Code(Code::Font(_))),
                _ => true,
            });
            let t = std::time::Instant::now();
            let l = crate::layout::layout(&d, &m);
            println!("{paras} {variant}: {:.0} ms, {} els, {} pages, {} lines", ms(t), d.els.len(), l.pages, l.lines.len());
        }
    }
}

// ------------------------------------------------- the quick relayout

use crate::layout::{differ, layout, relayout_edit, Splice};

/// One random edit of simple elements in `els`: what `Editor` reports
/// after typing, Backspace, Enter, Tab or deleting a piece of plain text.
fn random_splice(r: &mut Rng, els: &mut Vec<El>) -> Splice {
    let n = els.len();
    match r.below(10) {
        // a piece of text goes
        0 | 1 | 2 if n > 0 => {
            let at = r.below(n);
            let want = if r.below(4) == 0 { 1 + r.below(300) } else { 1 };
            let len = els[at..].iter().take(want).take_while(|e| crate::layout::ordinary_el(e)).count();
            let gone: Vec<El> = els.drain(at..at + len).collect();
            Splice { at, removed: len, removed_codes: gone.iter().filter(|e| !e.is_char()).count(), inserted: 0 }
        }
        // a return, a tab
        3 => {
            let at = r.below(n + 1);
            els.insert(at, El::Code(if r.below(3) == 0 { Code::Tab } else { Code::HRt }));
            Splice { at, removed: 0, removed_codes: 0, inserted: 1 }
        }
        // an attribute: one code of it, both, both around a word
        5 => {
            let at = r.below(n + 1);
            let a = [Attr::Bold, Attr::Italic, Attr::Underline, Attr::Large, Attr::Superscript][r.below(5)];
            let (on, off) = (El::Code(Code::AttrOn(a)), El::Code(Code::AttrOff(a)));
            let w: Vec<El> = match r.below(4) {
                0 => vec![on],
                1 => vec![off],
                2 => vec![on, off],
                _ => std::iter::once(on).chain(" wider words ".chars().map(El::Ch)).chain([off]).collect(),
            };
            let k = w.len();
            els.splice(at..at, w);
            Splice { at, removed: 0, removed_codes: 0, inserted: k }
        }
        // a character over a character
        4 if n > 0 => {
            let at = r.below(n);
            if !matches!(els[at], El::Ch(_)) {
                return Splice { at, removed: 0, removed_codes: 0, inserted: 0 };
            }
            els[at] = El::Ch('W');
            Splice { at, removed: 1, removed_codes: 0, inserted: 1 }
        }
        // a character, a word
        _ => {
            let at = r.below(n + 1);
            let w: Vec<El> = match r.below(6) {
                0 => " ".chars().map(El::Ch).collect(),
                1 => " internationalization ".chars().map(El::Ch).collect(),
                2 => "-".chars().map(El::Ch).collect(),
                _ => "e".chars().map(El::Ch).collect(),
            };
            let k = w.len();
            els.splice(at..at, w);
            Splice { at, removed: 0, removed_codes: 0, inserted: k }
        }
    }
}

/// The layout made from the one before is the layout of the whole
/// document, edit after edit, on the documents of the layout oracle
/// (tables, tabs of all kinds, fonts, hyphenation, headers, footers and
/// notes; those with columns are always laid out whole) and with both
/// its metrics.  Returns how many layouts were made the quick way.
fn quick_equals_whole(seeds: std::ops::Range<u64>, edits: usize) -> (usize, usize) {
    use crate::x6r210_tests::oracle;
    let (mut quick, mut whole) = (0, 0);
    for seed in seeds {
        let mut d = oracle::doc(seed);
        let m = oracle::metrics(seed);
        let mut r = Rng(seed * 77 + 5);
        let mut l = layout(&d, m);
        for step in 0..edits {
            let s = random_splice(&mut r, &mut d.els);
            let full = layout(&d, m);
            match relayout_edit(&d, m, l, s) {
                Some(q) => {
                    quick += 1;
                    if let Some(x) = differ(&q, &full) {
                        panic!("document {seed}, edit {step} {s:?}: {x}");
                    }
                    l = q;
                }
                None => {
                    whole += 1;
                    l = full;
                }
            }
        }
    }
    (quick, whole)
}

#[test]
fn pf_quick_layout_is_the_whole_layout() {
    let (quick, whole) = quick_equals_whole(0..400, 12);
    // (most of the oracle's documents have no columns)
    assert!(quick > 2000, "{quick} quick, {whole} whole");
}

/// The same on documents of some forty pages with notes, tables, marks
/// and hard pages, a few hundred edits each, with the real font metrics.
#[test]
fn pf_quick_layout_in_long_documents() {
    let m = crate::fonts::TtfMetrics::new();
    for seed in [3u64, 11] {
        let mut d = big_doc(seed, 220);
        let mut r = Rng(seed);
        let mut l = layout(&d, &m);
        let mut quick = 0;
        for step in 0..160 {
            let s = random_splice(&mut r, &mut d.els);
            let full = layout(&d, &m);
            // (a test beside this one may change a setting of the program
            // for a moment, a box of the 6.2 interface open: the layout is
            // then made whole, as it must; that is not this test's matter)
            let Some(q) = relayout_edit(&d, &m, l, s) else {
                l = full;
                continue;
            };
            if let Some(x) = differ(&q, &full) {
                panic!("document {seed}, edit {step} {s:?}: {x}");
            }
            quick += 1;
            l = q;
        }
        assert!(quick >= 120, "{quick} of 160 layouts made from the one before");
    }
}

/// Widow/orphan protection, block protection, a conditional end of page,
/// double spacing, paragraph borders, advances, comments, a new page
/// number: pagination is made whole after every edit, from the codes.
#[test]
fn pf_quick_layout_with_page_rules() {
    use crate::fmt::{Adv, Fmt};
    let m = crate::fonts::TtfMetrics::new();
    for seed in 0..6u64 {
        let mut d = big_doc(40 + seed, 90);
        let mut r = Rng(seed + 900);
        // (codes of the page rules at paragraph starts)
        let starts: Vec<usize> = (1..d.els.len()).filter(|&k| matches!(d.els[k - 1], El::Code(Code::HRt)) && matches!(d.els[k], El::Code(Code::Tab | Code::Indent))).collect();
        let put = |d: &mut Document, c: Code, r: &mut Rng| {
            let at = starts[r.below(starts.len())];
            d.els.insert(at, El::Code(c));
        };
        d.els.insert(0, El::Code(Code::WidowOrphan(true)));
        for _ in 0..3 {
            put(&mut d, Code::Fmt(Fmt::BlockPro(true)), &mut r);
            put(&mut d, Code::Fmt(Fmt::BlockPro(false)), &mut r);
            put(&mut d, Code::Fmt(Fmt::CndlEop(4)), &mut r);
            put(&mut d, Code::LineSpacing(if r.below(2) == 0 { 200 } else { 100 }), &mut r);
            put(&mut d, Code::Fmt(Fmt::Adv(Adv::Down, 300)), &mut r);
            put(&mut d, Code::Comment("a comment".into()), &mut r);
            put(&mut d, Code::PageNumber(7), &mut r);
            put(&mut d, Code::TBMargin { top: 1500, bottom: 900 }, &mut r);
            put(&mut d, Code::LRMargin { left: 1500, right: 1500 }, &mut r);
        }
        let mut l = layout(&d, &m);
        let mut quick = 0;
        for step in 0..60 {
            let s = random_splice(&mut r, &mut d.els);
            let full = layout(&d, &m);
            let Some(q) = relayout_edit(&d, &m, l, s) else {
                l = full;
                continue;
            };
            if let Some(x) = differ(&q, &full) {
                panic!("document {seed}, edit {step} {s:?}: {x}");
            }
            quick += 1;
            l = q;
        }
        assert!(quick >= 45, "document {seed}: {quick} of 60 layouts made from the one before");
    }
}

/// What a layout is never continued from, and what is never continued.
#[test]
fn pf_quick_layout_falls_back() {
    use crate::fmt::Fmt;
    let m = crate::fonts::TtfMetrics::new();
    let base = big_doc(5, 40);
    assert!(layout(&base, &m).inc.kept());
    // a document with something in it that needs the whole layout
    let spoil: Vec<(&str, El)> = vec![
        ("columns", El::Code(Code::ColOn)),
        ("merge code", El::Code(Code::Merge("FIELD".into()))),
        ("date", El::Code(Code::DateCode("3 1, 4".into()))),
        ("page number in the text", El::Code(Code::Fmt(Fmt::InsertPgNum("Page ^B".into())))),
        ("math", El::Code(Code::Math(true))),
        ("style", El::Code(Code::StyleOn("Heading".into()))),
        ("paragraph number", El::Code(Code::ParNum(None))),
        ("right-to-left text", El::Ch('\u{5d0}')),
        ("drop cap", El::Code(Code::Fmt(Fmt::DropCap { lines: 3, margin: false }))),
    ];
    for (name, e) in spoil {
        let mut d = base.clone();
        let at = d.els.len() / 2;
        d.els.insert(at, e);
        let l = layout(&d, &m);
        assert!(!l.inc.kept(), "{name}: kept for the next layout");
        d.els.insert(10, El::Ch('x'));
        assert!(relayout_edit(&d, &m, l, Splice { at: 10, removed: 0, removed_codes: 0, inserted: 1 }).is_none(), "{name}");
    }
    let typed = |d: &mut Document, at: usize, e: El| {
        d.els.insert(at, e);
        Splice { at, removed: 0, removed_codes: 0, inserted: 1 }
    };
    // an element that is not a character, a return, a tab or an attribute
    let mut d = base.clone();
    let l = layout(&d, &m);
    let s = typed(&mut d, 30, El::Code(Code::Center));
    assert!(relayout_edit(&d, &m, l, s).is_none(), "a [Center] code");
    // (an attribute is one of them since the second pass of round 2.0.14)
    let mut d = base.clone();
    let l = layout(&d, &m);
    let s = typed(&mut d, 30, El::Code(Code::AttrOn(Attr::Bold)));
    let q = relayout_edit(&d, &m, l, s).expect("an attribute code");
    assert!(differ(&q, &layout(&d, &m)).is_none());
    let mut d = base.clone();
    let l = layout(&d, &m);
    let s = typed(&mut d, 30, El::Ch('\u{5d0}'));
    assert!(relayout_edit(&d, &m, l, s).is_none(), "a Hebrew letter");
    // other settings than the layout was made with
    let mut d = base.clone();
    let l = layout(&d, &m);
    let s = typed(&mut d, 30, El::Ch('x'));
    d.init.left += 100;
    assert!(relayout_edit(&d, &m, l, s).is_none(), "another margin");
    let mut d = base.clone();
    let l = layout(&d, &m);
    let s = typed(&mut d, 30, El::Ch('x'));
    d.initial_codes.push(El::Code(Code::LineSpacing(200)));
    assert!(relayout_edit(&d, &m, l, s).is_none(), "other initial codes");
    // a text that is not the old one with that edit
    let mut d = base.clone();
    let l = layout(&d, &m);
    let s = typed(&mut d, 30, El::Ch('x'));
    d.els.push(El::Ch('y'));
    assert!(relayout_edit(&d, &m, l, s).is_none(), "another length");
    let mut d = base.clone();
    let l = layout(&d, &m);
    let k = d.els.iter().position(|e| matches!(e, El::Code(Code::HRt))).unwrap();
    d.els.remove(k);
    assert!(relayout_edit(&d, &m, l, Splice { at: k, removed: 1, removed_codes: 0, inserted: 0 }).is_none(), "a code that went, not counted");
    // a wide character: this layout is made, the next one whole
    let mut d = base.clone();
    let l = layout(&d, &m);
    let s = typed(&mut d, 30, El::Ch('\u{4e2d}'));
    let q = relayout_edit(&d, &m, l, s).expect("a wide character");
    assert!(differ(&q, &layout(&d, &m)).is_none());
    assert!(q.wide_cols > 0);
    let s = typed(&mut d, 30, El::Ch('x'));
    assert!(relayout_edit(&d, &m, q, s).is_none(), "behind a wide character");
}

/// The editor: typing, Backspace, Del, Enter and Tab go the quick way
/// (compared with the whole layout each time, `VERIFY_QUICK`); two edits
/// before a layout, a code, Undo and a block operation do not.
#[test]
fn pf_editor_takes_the_quick_way_only_after_one_simple_edit() {
    crate::editor::VERIFY_EVERY.with(|v| v.set(1));
    use crate::editor::QUICK_COUNT;
    let count = || QUICK_COUNT.with(|c| c.get());
    let mut wp = fresh();
    *wp.ed() = crate::editor::Editor::with_doc(big_doc(9, 60), None);
    let n = wp.ed().doc.els.len();
    let mut at = n / 2;
    while !matches!(wp.ed().doc.els[at], El::Ch(' ')) {
        at += 1;
    }
    wp.ed().cursor = at;
    let before = count();
    for c in "A few words typed in the middle of it. ".chars() {
        wp.input(Input::Char(c));
    }
    for k in [F::Backspace, F::Backspace, F::Enter, F::Tab, F::Left, F::Left, F::Del, F::Enter, F::Backspace] {
        wp.input(Input::Func(k));
    }
    let after = count();
    assert_eq!(after.1, before.1, "made whole though asked for the quick way");
    assert!(after.0 - before.0 >= 44, "{} quick layouts", after.0 - before.0);
    // two characters typed one behind the other, then the layout: one edit
    let e = wp.ed();
    e.insert_char('a');
    e.insert_char('b');
    let c = count();
    e.ensure_layout();
    assert_eq!(count(), (c.0 + 1, c.1), "two characters typed before a layout");
    // … two deleted one before the other
    e.delete_at(e.cursor - 1);
    e.delete_at(e.cursor - 1);
    e.ensure_layout();
    assert_eq!(count(), (c.0 + 2, c.1), "two characters deleted before a layout");
    // two edits apart from each other: the whole layout, not asked for the quick way
    e.insert_char('a');
    e.cursor -= 40;
    e.settle();
    e.insert_char('b');
    e.ensure_layout();
    assert_eq!(count(), (c.0 + 2, c.1), "two edits before a layout");
    // typed and deleted
    e.insert_char('a');
    e.delete_at(e.cursor - 1);
    e.ensure_layout();
    assert_eq!(count(), (c.0 + 2, c.1), "typed and deleted before a layout");
    // an attribute: its codes, text typed between them, the piece deleted
    // as a block (round 2.0.14, second pass)
    let c = count();
    e.toggle_attr(Attr::Bold);
    e.ensure_layout();
    assert_eq!(count(), (c.0 + 1, c.1), "an attribute turned on");
    for ch in "bold".chars() {
        e.insert_char(ch);
        e.ensure_layout();
    }
    assert_eq!(count(), (c.0 + 5, c.1));
    let at = e.cursor;
    e.delete_range(at - 5, at + 1, false);
    e.ensure_layout();
    assert_eq!(count(), (c.0 + 6, c.1), "a piece with both codes of an attribute deleted");
    // a code that is not one of them
    let c = count();
    e.insert_code(Code::Center);
    e.ensure_layout();
    assert_eq!(count().0, c.0, "a [Center] code");
    // Undo
    e.insert_char('c');
    e.ensure_layout();
    let c = count();
    e.undo();
    e.ensure_layout();
    assert_eq!(count(), c, "Undo");
    // the text set from outside behind an edit
    e.insert_char('d');
    let mut els = e.doc.els.clone();
    els.truncate(els.len() / 2);
    e.set_els(els);
    e.ensure_layout();
    assert_eq!(count(), c, "the text replaced");
    assert!(crate::layout::differ(&{ let mut l = layout(&e.doc, e.metrics()); crate::rowspace::apply(&mut l); l }, &e.layout).is_none());
}

// ------------------------------------------------------------ Compare

/// `doc` with `changes` changes spread over it: words replaced, a few
/// words put in, a few taken out, a paragraph put in.
fn changed(doc: &Document, seed: u64, changes: usize) -> Document {
    let mut d = doc.clone();
    let mut r = Rng(seed);
    for _ in 0..changes {
        let n = d.els.len();
        let mut at = r.below(n);
        while at < n && !matches!(d.els[at], El::Ch(' ')) {
            at += 1;
        }
        if at >= n {
            continue;
        }
        match r.below(4) {
            0 => {
                let w: Vec<El> = " entirely new words".chars().map(El::Ch).collect();
                d.els.splice(at..at, w);
            }
            1 => {
                let len = d.els[at..].iter().take(40).take_while(|e| e.is_char()).count();
                d.els.drain(at..at + len);
            }
            2 => {
                let len = d.els[at + 1..].iter().take_while(|e| matches!(e, El::Ch(c) if c.is_alphanumeric())).count();
                let w: Vec<El> = "replaced".chars().map(El::Ch).collect();
                d.els.splice(at + 1..at + 1 + len, w);
            }
            _ => {
                let mut w: Vec<El> = " A paragraph that was not there.".chars().map(El::Ch).collect();
                w.push(El::Code(Code::HRt));
                d.els.splice(at..at, w);
            }
        }
    }
    d
}

/// What a compared document is with all its marks accepted (true) or
/// rejected (false).
fn resolved(els: &[El], accept: bool) -> Vec<El> {
    let mut out = vec![];
    let mut state: Option<bool> = None;
    for e in els {
        match e {
            El::Code(Code::RevOn { del, .. }) => state = Some(*del),
            El::Code(Code::RevOff { .. }) => state = None,
            // (deleted text stays when rejected, inserted text when accepted)
            _ if state.is_none_or(|del| del != accept) => out.push(e.clone()),
            _ => {}
        }
    }
    out
}

/// Two documents of some four hundred pages that differ in places are
/// compared (issue 66: "Documents too large to compare"), and the marks
/// say what differs: all accepted it is the document on the screen, all
/// rejected the one on disk.  Also where they differ in thousands of
/// places (compared paragraph by paragraph first).
#[test]
fn pf_compare_two_long_documents() {
    let old = big_doc(21, 2200);
    for (changes, most) in [(150usize, 150 * 3), (4000, 4000 * 3)] {
        let new = changed(&old, 5, changes);
        let mut wp = fresh();
        crate::editor::VERIFY_QUICK.with(|v| v.set(false));
    crate::layout::VERIFY_SCOPE.with(|v| v.set(false));
        *wp.ed() = crate::editor::Editor::with_doc(new.clone(), None);
        assert!(wp.ed().layout.pages > 380, "{} pages", wp.ed().layout.pages);
        let t = std::time::Instant::now();
        crate::track::compare_into_current(&mut wp, &old);
        let took = ms(t);
        let out = &wp.ed_ref().doc.els;
        let marks = out.iter().filter(|e| matches!(e, El::Code(Code::RevOn { .. }))).count();
        println!("compare: {} and {} elements, {changes} changes made, {marks} marks, {took:.0} ms", old.els.len(), new.els.len());
        assert!(resolved(out, true) == new.els, "{changes} changes: accepted, it is not the document on the screen");
        assert!(resolved(out, false) == old.els, "{changes} changes: rejected, it is not the document on disk");
        // (the marks are where the changes are, not the whole text marked)
        assert!(marks >= changes / 2 && marks <= most, "{marks} marks for {changes} changes");
        let marked = out.len() - resolved(out, true).len().min(resolved(out, false).len());
        assert!(marked < out.len() / 4, "{marked} of {} elements marked", out.len());
    }
}

/// A document compared with one that has nothing in common with it, and
/// with an empty one.
#[test]
fn pf_compare_documents_with_nothing_in_common() {
    let a = big_doc(1, 60);
    let mut b = Document::default();
    for k in 0..3000 {
        for c in format!("zz{k} ").chars() {
            b.els.push(El::Ch(c));
        }
        if k % 50 == 49 {
            b.els.push(El::Code(Code::HRt));
        }
    }
    for (old, new) in [(&a, &b), (&b, &a), (&a, &Document::default()), (&Document::default(), &a)] {
        let mut wp = fresh();
        *wp.ed() = crate::editor::Editor::with_doc(new.clone(), None);
        crate::track::compare_into_current(&mut wp, old);
        let out = &wp.ed_ref().doc.els;
        assert!(resolved(out, true) == new.els);
        assert!(resolved(out, false) == old.els);
    }
}

/// What the larger operations cost on the long document (a probe: run
/// with `--ignored --nocapture`).
#[test]
#[ignore]
fn pf_costs() {
    let doc = big_doc(7, 2600);
    let mut wp = fresh();
    crate::editor::VERIFY_QUICK.with(|v| v.set(false));
    crate::layout::VERIFY_SCOPE.with(|v| v.set(false));
    crate::layout::REWIND_CHECK.with(|v| v.set(false));
    *wp.ed() = crate::editor::Editor::with_doc(doc.clone(), None);
    let seq = |name: &str, wp: &mut Wp, keys: Vec<Input>| {
        let t = std::time::Instant::now();
        for k in keys {
            wp.input(k);
        }
        let a = ms(t);
        let t = std::time::Instant::now();
        let _ = draw(wp);
        println!("{name}: {a:.1} ms + draw {:.1} ms (cursor {} of {})", ms(t), wp.ed_ref().cursor, wp.ed_ref().doc.els.len());
    };
    let f = |k: F| Input::Func(k);
    let typed = |t: &str| t.chars().map(Input::Char).collect::<Vec<_>>();
    seq("Home Home Down", &mut wp, vec![f(F::Home), f(F::Home), f(F::Down)]);
    seq("Home Home Up", &mut wp, vec![f(F::Home), f(F::Home), f(F::Up)]);
    let mut go = vec![f(F::GoTo)];
    go.extend(typed("300"));
    go.push(f(F::Enter));
    seq("Go To page 300", &mut wp, go);
    seq("Block, 3 x PgDn, Del, Y", &mut wp, vec![f(F::Block), f(F::PgDn), f(F::PgDn), f(F::PgDn), f(F::Del), Input::Char('y')]);
    let t = std::time::Instant::now();
    wp.ed().undo();
    wp.ed().ensure_layout();
    println!("Undo that: {:.1} ms", ms(t));
    seq("Home Home Up", &mut wp, vec![f(F::Home), f(F::Home), f(F::Up)]);
    let mut find = vec![f(F::SearchFwd)];
    find.extend(typed("zzzz not there"));
    find.push(f(F::SearchFwd));
    seq("Search for a text that is not there", &mut wp, find);
    seq("(any key)", &mut wp, vec![f(F::Left)]);
    // Page Mode: a key and the window painted
    wp.settings.screen_view = "page".into();
    crate::pagemode::PRINTED_CHECK.with(|c| c.set(false));
    for (name, frac) in [("start", 0usize), ("middle", 1), ("end", 2)] {
        let n = wp.ed().doc.els.len();
        let mut at = n * frac / 2;
        while at > 0 && at < n && !matches!(wp.ed().doc.els[at], El::Ch(' ')) {
            at -= 1;
        }
        wp.ed().cursor = at;
        wp.input(f(F::Left));
        let paint = |wp: &Wp| {
            let g = draw(wp);
            let (w, h) = (1040usize, 650usize);
            let mut buf = vec![0u32; w * h];
            crate::pagemode::paint(wp, &g, &mut buf, w, h, (0, 0, w / wp.cols, h / wp.rows), true);
        };
        paint(&wp);
        let mut row = format!("Page Mode {name}:");
        for (label, k) in [("char", Input::Char('x')), ("char", Input::Char('y')), ("bksp", f(F::Backspace)), ("left", f(F::Left)), ("down", f(F::Down)), ("pgdn", f(F::PgDn))] {
            let t = std::time::Instant::now();
            wp.input(k);
            let a = ms(t);
            let t = std::time::Instant::now();
            paint(&wp);
            row.push_str(&format!(" | {label} {a:.1}+{:.1}", ms(t)));
        }
        println!("{row}");
    }
    wp.settings.screen_view = "text".into();
    // saving, opening, the copies made by the clock
    let t = std::time::Instant::now();
    let fp = crate::history::fingerprint(&doc);
    println!("fingerprint (every 30 s while there are changes): {:.0} ms ({fp:x})", ms(t));
    let t = std::time::Instant::now();
    let text = crate::stream::write(&doc);
    println!("the text of a recovery copy: {:.0} ms, {} bytes", ms(t), text.len());
    let t = std::time::Instant::now();
    let bytes = crate::wp5w::write(&doc);
    println!("save as 5.1: {:.0} ms, {} bytes", ms(t), bytes.len());
    let t = std::time::Instant::now();
    let back = crate::wp5::read(&bytes).unwrap();
    println!("open 5.1: {:.0} ms, {} elements", ms(t), back.els.len());
    let t = std::time::Instant::now();
    let e = crate::editor::Editor::with_doc(back, None);
    println!("first layout: {:.0} ms, {} pages", ms(t), e.layout.pages);
    // a document of one page: a typed character, whole and from the layout before
    {
        let m = crate::fonts::TtfMetrics::new();
        // (one page; just below and just above `QUICK_FROM` of the
        // program as released, 20,000 elements; 20 pages)
        for paras in [6usize, 52, 56, 108] {
            let mut d = big_doc(3, paras);
            let n0 = d.els.len();
            let t = std::time::Instant::now();
            for _ in 0..200 {
                let mut l = layout(&d, &m);
                crate::rowspace::apply(&mut l);
            }
            let whole = ms(t) / 200.0;
            let t = std::time::Instant::now();
            for _ in 0..200 {
                std::hint::black_box(d.els.clone());
            }
            let copy = ms(t) / 200.0;
            let mut l = layout(&d, &m);
            let at = d.els.len() / 2;
            let t = std::time::Instant::now();
            for _ in 0..200 {
                d.els.insert(at, El::Ch('x'));
                l = relayout_edit(&d, &m, l, Splice { at, removed: 0, removed_codes: 0, inserted: 1 }).expect("quick");
            }
            println!("{} pages, {n0} elements: whole layout {whole:.3} ms + a copy of the text for Undo {copy:.3} ms; the layout from the one before {:.3} ms", l.pages, ms(t) / 200.0);
        }
    }
    // the pieces of one typed character
    let m = crate::fonts::TtfMetrics::new();
    let mut d = doc.clone();
    let mut l = layout(&d, &m);
    for (name, at) in [("start", 40usize), ("middle", d.els.len() / 2), ("end", d.els.len())] {
        let t = std::time::Instant::now();
        d.els.insert(at, El::Ch('x'));
        let a = ms(t);
        let t = std::time::Instant::now();
        l = relayout_edit(&d, &m, l, Splice { at, removed: 0, removed_codes: 0, inserted: 1 }).expect("quick");
        println!("a character at the {name}: into the text {a:.1} ms, layout {:.1} ms", ms(t));
    }
    // widow/orphan protection on: a pass of pagination for every page end it moves
    let mut d = doc.clone();
    d.els.insert(0, El::Code(Code::WidowOrphan(true)));
    let t = std::time::Instant::now();
    let mut l = layout(&d, &m);
    println!("widow/orphan on: whole layout {:.0} ms, {} pages", ms(t), l.pages);
    for (name, at) in [("start", 40usize), ("end", d.els.len())] {
        d.els.insert(at, El::Ch('x'));
        let t = std::time::Instant::now();
        l = relayout_edit(&d, &m, l, Splice { at, removed: 0, removed_codes: 0, inserted: 1 }).expect("quick");
        println!("widow/orphan on: a character at the {name}: layout {:.1} ms", ms(t));
    }
    let t = std::time::Instant::now();
    let c = doc.els.clone();
    println!("a copy of the text (an undo step that knows nothing): {:.0} ms", ms(t));
    let t = std::time::Instant::now();
    let same = c == doc.els;
    println!("the text compared with it: {:.0} ms {same}", ms(t));
}

// ------------------------------------------ what stands in front of a place

/// A long document with the codes the screen asks about in front of every
/// line: languages, attributes, math, outline, the checking off and on,
/// margins, tabs, fonts, spacing.
fn asked_doc(seed: u64, quick: bool) -> Document {
    use crate::fmt::Fmt;
    let mut d = big_doc(seed, 80);
    let mut r = Rng(seed + 31);
    let starts: Vec<usize> = (1..d.els.len()).filter(|&k| matches!(d.els[k - 1], El::Code(Code::HRt)) && matches!(d.els[k], El::Code(Code::Tab | Code::Indent))).collect();
    let mut codes = vec![];
    for k in 0..6 {
        codes.push(Code::Fmt(Fmt::Lang(["DE", "FR", "US"][k % 3].into())));
        codes.push(Code::Unknown { name: (if k % 2 == 0 { crate::wtools::OFF } else { crate::wtools::ON }).to_string(), data: vec![] });
        codes.push(Code::Unknown { name: "Lang:IT".into(), data: vec![] });
        // (math and outline: such a document is always laid out whole)
        if !quick {
            codes.push(Code::Math(k % 2 == 0));
            codes.push(Code::Outline(k % 2 == 0));
        }
        codes.push(Code::LRMargin { left: 1200 + 100 * k as i32, right: 1300 });
        codes.push(Code::TBMargin { top: 1000 + 50 * k as i32, bottom: 1100 });
        codes.push(Code::LineSpacing(if k % 2 == 0 { 150 } else { 100 }));
        codes.push(Code::Just(if k % 2 == 0 { Justify::Left } else { Justify::Full }));
        codes.push(Code::Hyphenation(k % 2 == 0));
        codes.push(Code::WidowOrphan(k % 2 == 0));
        codes.push(Code::PageNumber(3 + k as u32));
        codes.push(Code::Fmt(Fmt::Color(200, 10 * k as u8, 0)));
    }
    for c in codes {
        let at = starts[r.below(starts.len())];
        d.els.insert(at, El::Code(c));
    }
    d
}

/// All that is asked about the codes in front of a place.
fn answers(wp: &Wp, at: usize) -> String {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    format!(
        "{:?} {} {} {:?} {} {:?} {:?}",
        e.doc.attrs_at(at),
        crate::math::in_math_area(els, at),
        crate::styles::outline_mode(&e.doc, at),
        crate::aids::lang_code_at(els, at),
        crate::wtools::proof_off_at(els, at),
        e.format_state_at(at),
        crate::fmtmenu::doc_lang_at_cursor(wp),
    )
}

/// With the list of codes of the layout announced (as while a screen is
/// drawn) every such question has the answer it has from the whole text;
/// also after typing, when the list was carried on from the layout before.
#[test]
fn pf_questions_about_codes_have_the_same_answers() {
    crate::editor::VERIFY_EVERY.with(|v| v.set(1));
    for seed in [2u64, 8] {
        let mut wp = fresh();
        *wp.ed() = crate::editor::Editor::with_doc(asked_doc(seed, seed == 8), None);
        let mut r = Rng(seed);
        for round in 0..40 {
            let n = wp.ed().doc.els.len();
            let at = r.below(n + 1);
            let mut c = r.below(n);
            while c < n && !matches!(wp.ed().doc.els[c], El::Ch(' ')) {
                c += 1;
            }
            wp.ed().cursor = c.min(n);
            if round % 2 == 1 {
                // (through the quick layout)
                for ch in "ab ".chars() {
                    wp.input(Input::Char(ch));
                }
                wp.input(Input::Func(F::Enter));
                wp.input(Input::Func(F::Backspace));
            }
            wp.ed().ensure_layout();
            let n = wp.ed().doc.els.len();
            let at = at.min(n);
            let plain = answers(&wp, at);
            let scoped = {
                let _codes = wp.ed_ref().codes_scope().expect("the layout keeps the list of codes");
                assert!(crate::layout::scope_gen(&wp.ed_ref().doc.els).is_some());
                // (ascending places as the lines of a screen ask, then this one)
                let _ = (answers(&wp, at / 2), answers(&wp, at / 2 + 1));
                answers(&wp, at)
            };
            assert!(crate::layout::scope_gen(&wp.ed_ref().doc.els).is_none());
            assert_eq!(plain, scoped, "document {seed}, round {round}, element {at}");
            // (the codes of a kind, as the status line and the colours ask)
            let e = wp.ed_ref();
            for (kind, is) in [(crate::layout::K_NUM, (|c: &Code| crate::fmt::NumState::cares(c)) as fn(&Code) -> bool), (crate::layout::K_COLOR, |c: &Code| matches!(c, Code::Fmt(crate::fmt::Fmt::Color(..))))] {
                let all: Vec<usize> = (0..e.doc.els.len()).filter(|&k| e.doc.els[k].code().is_some_and(is)).collect();
                assert_eq!(e.code_places(kind), Some(all), "document {seed}, round {round}, kind {kind}");
            }
            // (and the screen, which announces the list itself)
            let _ = draw(&wp);
        }
    }
}

/// The codes `FormatState::apply` reads are the codes of `K_FORMAT`.
#[test]
fn pf_format_codes_are_of_their_kind() {
    use crate::editor::FormatState;
    let a = FormatState::from_init(&Document::default().init);
    let mut b = a.clone();
    b.left += 7;
    b.right += 7;
    b.top += 7;
    b.bottom += 7;
    b.spacing += 7;
    b.just = if a.just == Justify::Center { Justify::Right } else { Justify::Center };
    b.font.size_cpt += 7;
    b.tabs.stops.truncate(1);
    b.hyph = !a.hyph;
    b.widow = !a.widow;
    let mut seen = std::collections::HashSet::new();
    let docs = (0..40).map(crate::x6r210_tests::oracle::doc).chain([asked_doc(1, false), big_doc(2, 60)]);
    for d in docs {
        for c in d.els.iter().chain(&d.initial_codes).filter_map(|e| e.code()) {
            let (mut x, mut y) = (a.clone(), b.clone());
            x.apply(c);
            y.apply(c);
            let read = format!("{x:?}") != format!("{a:?}") || format!("{y:?}") != format!("{b:?}");
            assert_eq!(read, crate::layout::kind_of(c) == crate::layout::K_FORMAT, "{c:?}");
            seen.insert(std::mem::discriminant(c));
        }
    }
    assert!(seen.len() > 20, "{} kinds of codes seen", seen.len());
}

/// What the small things cost that every test does thousands of times
/// (a probe: run with `--ignored --nocapture`).
#[test]
#[ignore]
fn pf_small() {
    let _ = fresh();
    let t = std::time::Instant::now();
    let mut kept = vec![];
    for _ in 0..20 {
        kept.push(Wp::new(80, 25));
    }
    println!("a new program: {:.3} ms", ms(t) / 20.0);
    let t = std::time::Instant::now();
    drop(kept);
    println!("... dropped: {:.3} ms", ms(t) / 20.0);
    let t = std::time::Instant::now();
    for _ in 0..20 {
        let _ = crate::fonts::TtfMetrics::new();
    }
    println!("font metrics: {:.3} ms", ms(t) / 20.0);
    let t = std::time::Instant::now();
    let mut eds = vec![];
    for _ in 0..20 {
        eds.push(crate::editor::Editor::with_doc(Document::default(), None));
    }
    println!("an editor: {:.3} ms", ms(t) / 20.0);
    let m = crate::fonts::TtfMetrics::new();
    let d = Document::from_text("a few words");
    let t = std::time::Instant::now();
    for _ in 0..200 {
        let _ = layout(&d, &m);
    }
    println!("a layout of one line: {:.3} ms", ms(t) / 200.0);
    let t = std::time::Instant::now();
    for _ in 0..200 {
        let _ = crate::layout::Layout::default();
    }
    println!("an empty layout: {:.3} ms", ms(t) / 200.0);
    let mut wp = fresh();
    for c in "A few words, typed. ".chars() {
        wp.input(Input::Char(c));
    }
    let t = std::time::Instant::now();
    for _ in 0..2000 {
        let _ = draw(&wp);
    }
    println!("a screen drawn: {:.3} ms", ms(t) / 2000.0);
    let t = std::time::Instant::now();
    for k in 0..2000 {
        wp.input(Input::Func(if k % 2 == 0 { F::Left } else { F::Right }));
    }
    println!("an arrow key: {:.3} ms", ms(t) / 2000.0);
    let t = std::time::Instant::now();
    for _ in 0..2000 {
        wp.input(Input::Char('x'));
    }
    println!("a typed character: {:.3} ms", ms(t) / 2000.0);
    let t = std::time::Instant::now();
    for _ in 0..300 {
        wp.input(Input::Func(F::Format));
        let _ = draw(&wp);
        wp.input(Input::Func(F::Cancel));
        let _ = draw(&wp);
    }
    println!("a menu opened, drawn, closed, drawn: {:.3} ms", ms(t) / 300.0);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    let t = std::time::Instant::now();
    for _ in 0..300 {
        wp.input(Input::Func(F::Format));
        let _ = draw(&wp);
        wp.input(Input::Func(F::Cancel));
        let _ = draw(&wp);
    }
    println!("6.2: a box opened, drawn, closed, drawn: {:.3} ms", ms(t) / 300.0);
    crate::dlg::set(false);
}

/// Backspace in Typeover puts a space where the character was: the screen
/// shows it at once, the document counts as changed, and Undo brings the
/// character back (the editor was not told before: found by the audit of
/// what changes the text without saying so).
#[test]
fn pf_backspace_in_typeover_tells_the_editor() {
    let mut wp = fresh();
    for c in "one two three".chars() {
        wp.input(Input::Char(c));
    }
    let _ = draw(&wp);
    wp.ed().modified = false;
    wp.ed().typeover = true;
    wp.input(Input::Func(F::Backspace));
    wp.input(Input::Func(F::Backspace));
    let text = |wp: &mut Wp| { let n = wp.ed().doc.len(); wp.ed().doc.plain_text(0, n) };
    assert_eq!(text(&mut wp), "one two thr  ");
    assert!(wp.ed().modified);
    let g = draw(&wp);
    let screen: String = (0..wp.rows).flat_map(|r| (0..wp.cols).map(move |c| (c, r))).map(|(c, r)| g.get(c, r).unwrap().ch).collect();
    assert!(screen.contains("one two thr ") && !screen.contains("three"), "the screen still shows the old text");
    // typing goes on through the layout made from the one before, compared with the whole
    wp.ed().typeover = false;
    wp.input(Input::Char('x'));
    let _ = draw(&wp);
    wp.ed().undo();
    wp.ed().undo();
    assert_eq!(text(&mut wp), "one two thre ", "one Undo for each Backspace");
}

// ------------------- pagination that goes back to the start of the page

/// The layout of `d` with pagination going back to the start of the page
/// where rows must stay together, and the old way (a whole pass again for
/// every break moved): how often it went back (of those: for a row with
/// an advanced cell), and how the two layouts differ.
fn rewind_both(d: &Document, m: &dyn crate::layout::Metrics) -> (usize, usize, Option<String>) {
    use crate::layout::{REWIND, REWINDS, REWINDS_ROW, REWIND_CHECK};
    // (the comparison built into `paginate` is off: this is the comparison)
    REWIND_CHECK.with(|c| c.set(false));
    REWINDS.with(|r| r.set(0));
    REWINDS_ROW.with(|r| r.set(0));
    let a = layout(d, m);
    let n = (REWINDS.with(|r| r.get()), REWINDS_ROW.with(|r| r.get()));
    REWIND.with(|r| r.set(false));
    let b = layout(d, m);
    REWIND.with(|r| r.set(true));
    REWIND_CHECK.with(|c| c.set(true));
    assert_eq!(REWINDS.with(|r| r.get()), n.0, "the old way does not go back");
    (n.0, n.1, differ(&a, &b))
}

/// A generated document with what keeps rows together and what a page
/// start depends on: Widow/Orphan (`wo`), Block Protect, Conditional End
/// of Page, tables (with header rows, with an advance in a cell),
/// footnotes, hard pages, double spacing, advances, headers and footers
/// that change and end, their distance, margins, a new page number.
fn rewind_doc(seed: u64, paras: usize, wo: bool) -> Document {
    use crate::fmt::{Adv, Fmt};
    let mut d = big_doc(300 + seed, paras);
    let mut r = Rng(seed + 7000);
    let starts = |d: &Document| -> Vec<usize> { (1..d.els.len()).filter(|&k| matches!(d.els[k - 1], El::Code(Code::HRt)) && matches!(d.els[k], El::Code(Code::Tab | Code::Indent))).collect() };
    let put = |d: &mut Document, c: Code, r: &mut Rng| {
        let s = starts(d);
        let at = s[r.below(s.len())];
        d.els.insert(at, El::Code(c));
        at
    };
    for round in 0..4 {
        // (a protected block: from one paragraph start to a later one)
        let s = starts(&d);
        let k = r.below(s.len() - 3);
        d.els.insert(s[k + 1 + r.below(2)], El::Code(Code::Fmt(Fmt::BlockPro(false))));
        d.els.insert(s[k], El::Code(Code::Fmt(Fmt::BlockPro(true))));
        put(&mut d, Code::Fmt(Fmt::CndlEop(3 + r.below(6) as u32)), &mut r);
        put(&mut d, Code::LineSpacing(if r.below(3) == 0 { 100 } else { 200 }), &mut r);
        put(&mut d, Code::Fmt(Fmt::Adv(Adv::Down, 200 + 300 * r.below(4) as i32)), &mut r);
        put(&mut d, Code::Fmt(Fmt::Adv(Adv::ToLine, 2400 + 1200 * r.below(7) as i32)), &mut r);
        put(&mut d, Code::Fmt(Fmt::Adv(Adv::Up, 240)), &mut r);
        put(&mut d, Code::PageNumber(3 + r.below(40) as u32), &mut r);
        put(&mut d, Code::TBMargin { top: 600 + 300 * r.below(4) as i32, bottom: 600 + 300 * r.below(4) as i32 }, &mut r);
        put(&mut d, Code::Fmt(Fmt::HfSep { footer: r.below(2) == 0, dist: 100 + 100 * r.below(4) as i32 }), &mut r);
        let mut h = vec![];
        push_str(&mut h, "Another header");
        if round % 2 == 0 {
            h.push(El::Code(Code::HRt));
            push_str(&mut h, "of two lines");
        }
        put(&mut d, Code::HeadFoot { which: (r.below(4)) as u8, occ: [Occurrence::Every, Occurrence::Odd, Occurrence::Even, Occurrence::Discontinue][r.below(4)], els: h }, &mut r);
        // a table of many rows, one or two of them header rows, the text
        // of some cells of several lines, an advance in one cell
        let at = put(&mut d, Code::HRt, &mut r);
        let mut t = vec![El::Code(Code::TblDef { cols: vec![2400, 2400, 2400] })];
        if round % 2 == 1 {
            t.push(El::Code(Code::TblOpt(crate::doc::TblOpt { header_rows: 1 + r.below(2) as u16, ..Default::default() })));
        }
        for row in 0..6 + r.below(14) {
            t.push(El::Code(Code::Row));
            for col in 0..3 {
                t.push(El::Code(Code::Cell));
                if col == 1 && r.below(5) == 0 {
                    words(&mut t, &mut r, 2);
                    t.push(El::Code(Code::Fmt(Fmt::Adv(Adv::Down, 600 + 600 * r.below(4) as i32))));
                }
                words(&mut t, &mut r, 1 + (row + col) % 3 * 5);
            }
        }
        t.push(El::Code(Code::TblOff));
        d.els.splice(at..at, t);
    }
    if wo {
        d.els.insert(0, El::Code(Code::WidowOrphan(true)));
    }
    d
}

/// Rows that must stay together move a page end: the pass of pagination
/// goes back to the start of that page and goes on with the break forced.
/// The layout is the one the old way gives, which made a whole pass again
/// from the first row for every such break.
#[test]
fn pf_rewind_gives_the_layout_of_the_old_way() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let ttf = crate::fonts::TtfMetrics::new();
    let mut back = [0usize; 2];
    let mut rows = 0;
    for seed in 0..24u64 {
        for wo in [true, false] {
            let d = rewind_doc(seed, 60 + (seed as usize % 4) * 20, wo);
            let m: &dyn crate::layout::Metrics = if seed % 3 == 2 { &crate::layout::MonoMetrics } else { &ttf };
            let (n, row, x) = rewind_both(&d, m);
            if let Some(x) = x {
                panic!("document {seed}, widow/orphan {wo}, {n} times back: {x}");
            }
            back[wo as usize] += n;
            rows += row;
        }
    }
    assert!(back[1] > 200, "with Widow/Orphan Protection: {} times back", back[1]);
    assert!(back[0] > 40, "Block Protect, Conditional End of Page and tables alone: {} times back", back[0]);
    assert!(rows > 0, "no row with an advanced cell was moved");
}

/// The same with the comparison that every pagination under test makes
/// itself (`paginate`: the layout and the forced breaks of both ways), for
/// whole layouts and for layouts made from the one before an edit.
#[test]
fn pf_rewind_is_checked_in_every_layout_under_test() {
    use crate::layout::REWINDS;
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let m = crate::fonts::TtfMetrics::new();
    REWINDS.with(|r| r.set(0));
    let mut quick = 0;
    for seed in 30..34u64 {
        let mut d = rewind_doc(seed, 70, true);
        let mut r = Rng(seed + 50);
        let mut l = layout(&d, &m);
        assert!(REWINDS.with(|r| r.get()) > 0, "document {seed}");
        for step in 0..25 {
            let s = random_splice(&mut r, &mut d.els);
            let before = REWINDS.with(|r| r.get());
            let full = layout(&d, &m);
            let whole = REWINDS.with(|r| r.get()) - before;
            let Some(q) = relayout_edit(&d, &m, l, s) else {
                l = full;
                continue;
            };
            assert_eq!(REWINDS.with(|r| r.get()) - before, 2 * whole, "document {seed}, edit {step}: as often back from the layout before as in the whole one");
            if let Some(x) = differ(&q, &full) {
                panic!("document {seed}, edit {step} {s:?}: {x}");
            }
            quick += 1;
            l = q;
        }
    }
    assert!(quick >= 50, "{quick} of 100 layouts made from the one before");
    // the switch: the old way goes back nowhere
    let d = rewind_doc(30, 70, true);
    crate::layout::REWIND.with(|r| r.set(false));
    REWINDS.with(|r| r.set(0));
    let _ = layout(&d, &m);
    crate::layout::REWIND.with(|r| r.set(true));
    assert_eq!(REWINDS.with(|r| r.get()), 0);
}

/// The documents of the layout oracle (`x6r210_oracle.rs`) with
/// Widow/Orphan Protection on: both ways give the same layout.
#[test]
fn pf_rewind_in_the_oracle_documents() {
    use crate::x6r210_tests::oracle;
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let (mut back, mut docs) = (0, 0);
    for seed in 0..400u64 {
        let mut d = oracle::doc(seed);
        d.els.insert(0, El::Code(Code::WidowOrphan(true)));
        let (n, _, x) = rewind_both(&d, oracle::metrics(seed));
        if let Some(x) = x {
            panic!("oracle document {seed}, {n} times back: {x}");
        }
        back += n;
        docs += (n > 0) as usize;
    }
    assert!(docs >= 30 && back >= 50, "{back} times back in {docs} of 400 documents");
}

/// Newspaper columns in front of rows that stay together: the layout
/// with pagination going back is the old way's (a page that begins inside
/// the columns has no place to go back to).
#[test]
fn pf_rewind_with_newspaper_columns() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let m = crate::fonts::TtfMetrics::new();
    let mut backs = 0;
    for (seed, kind) in [(40u64, crate::doc::ColKind::Newspaper), (41, crate::doc::ColKind::Balanced), (42, crate::doc::ColKind::Newspaper)] {
        let mut d = rewind_doc(seed, 60, true);
        let plain = rewind_both(&d, &m);
        assert!(plain.0 > 0 && plain.2.is_none(), "{plain:?}");
        let mut cols = vec![El::Code(Code::HRt), El::Code(Code::ColDef { kind, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)];
        let mut r = Rng(5 + seed);
        words(&mut cols, &mut r, 400);
        cols.push(El::Code(Code::ColOff));
        cols.push(El::Code(Code::HRt));
        // (at the end, and in the middle of the text)
        let n = if seed == 42 { (1..d.els.len() / 2).rev().find(|&k| matches!(d.els[k - 1], El::Code(Code::HRt)) && matches!(d.els[k], El::Code(Code::Tab | Code::Indent))).unwrap() } else { d.els.len() };
        d.els.splice(n..n, cols);
        let (back, _, x) = rewind_both(&d, &m);
        assert!(x.is_none(), "document {seed}: {x:?}");
        assert!(layout(&d, &m).col_blocks.iter().any(|b| b.kind.newspaper()), "no newspaper columns in the layout");
        backs += back;
    }
    assert!(backs > 0, "no pass went back in a document with newspaper columns");
}

// ------------- newspaper columns in front of a break that rows move

/// The lines of text columns and what is printed of them: for each line
/// its place in the columns, its right end, the column of its first cell
/// and its first caret place; for each printed run of the text in front
/// of element `upto` its page, place and text.
fn column_lines(d: &Document, m: &dyn crate::layout::Metrics, upto: usize) -> (Vec<String>, Vec<String>, Vec<u32>) {
    let l = layout(d, m);
    let screen = (0..l.lines.len())
        .filter(|&li| l.line_col[li].is_some())
        .map(|li| format!("{:?} right {} first col {:?} caret {:?}", l.line_col[li].unwrap(), l.lines[li].right, l.lines[li].cells.first().map(|c| c.col), l.lines[li].caret.first()))
        .collect();
    let pages = crate::page::build_pages(d, &l, m);
    let print = pages
        .iter()
        .flat_map(|p| p.runs.iter().filter(|r| r.els.iter().any(|&e| (e as usize) < upto)).map(move |r| format!("page {} x {} y {} {:?}", p.number, r.x, r.y, r.text.iter().collect::<String>())))
        .collect();
    (screen, print, l.lines.iter().map(|x| x.page).collect())
}

/// Text columns, then text with a protected block (or with Widow/Orphan
/// protection on, or a Conditional End of Page) that moves a page break
/// behind them: the lines of the columns stand and print where they do
/// without it.  Up to 2.0.13 every further pass of pagination moved the
/// lines of the second newspaper column right again by the distance of
/// the columns (found by the second review of round 2.0.14; its test
/// `r2a_news_keep_shift`, here with columns of unequal width, three
/// columns, balanced and parallel columns, and with what is printed).
#[test]
fn pf_columns_stay_where_they_are_when_rows_move_a_break() {
    use crate::doc::ColKind;
    use crate::fmt::Fmt;
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let ttf = crate::fonts::TtfMetrics::new();
    let kinds: [(&str, ColKind, Vec<(i32, i32)>, usize); 6] = [
        ("two equal", ColKind::Newspaper, vec![(1200, 4800), (5400, 9000)], 30),
        ("two unequal", ColKind::Newspaper, vec![(1200, 3600), (4200, 9000)], 30),
        ("three", ColKind::Newspaper, vec![(1200, 3400), (4000, 6200), (6800, 9000)], 44),
        ("three unequal", ColKind::Newspaper, vec![(1200, 2800), (3400, 6600), (7200, 9000)], 44),
        ("balanced", ColKind::Balanced, vec![(1200, 4800), (5400, 9000)], 14),
        ("parallel", ColKind::Parallel, vec![(1200, 4800), (5400, 9000)], 8),
    ];
    for (name, kind, cols, paras) in kinds {
        for mono in [true, false] {
            let m: &dyn crate::layout::Metrics = if mono { &crate::layout::MonoMetrics } else { &ttf };
            // `keep`: the paragraph behind the columns a protected block
            // of three starts at; or Widow/Orphan on; or a Conditional
            // End of Page in front of that paragraph
            let build = |keep: Option<(u8, usize)>| {
                let mut els = vec![];
                if matches!(keep, Some((1, _))) {
                    els.push(El::Code(Code::WidowOrphan(true)));
                }
                els.push(El::Code(Code::ColDef { kind, cols: cols.clone() }));
                els.push(El::Code(Code::ColOn));
                let mut r = Rng(5);
                for p in 0..paras {
                    words(&mut els, &mut r, 12);
                    // (parallel columns: a group of two)
                    els.push(El::Code(if kind == ColKind::Parallel && p % 2 == 0 { Code::HPg } else { Code::HRt }));
                }
                els.push(El::Code(Code::ColOff));
                els.push(El::Code(Code::HRt));
                let upto = els.len();
                for p in 0..40 {
                    match keep {
                        Some((0, k)) if p == k => els.push(El::Code(Code::Fmt(Fmt::BlockPro(true)))),
                        Some((2, k)) if p == k => els.push(El::Code(Code::Fmt(Fmt::CndlEop(9)))),
                        _ => {}
                    }
                    words(&mut els, &mut r, 60);
                    els.push(El::Code(Code::HRt));
                    if matches!(keep, Some((0, k)) if p == k + 2) {
                        els.push(El::Code(Code::Fmt(Fmt::BlockPro(false))));
                    }
                }
                let mut d = Document::new();
                d.els = els;
                (d, upto)
            };
            let (d0, upto0) = build(None);
            let (s0, p0, pages0) = column_lines(&d0, m, upto0);
            if kind.newspaper() {
                assert!(s0.iter().any(|s| s.contains("col: 1,")), "{name}: the second column is not used");
            }
            assert!(!p0.is_empty(), "{name}: nothing printed of the columns");
            let mut moved = 0;
            for keep in (0..36).map(|k| (0u8, k)).chain([(1, 0)]).chain((0..36).step_by(5).map(|k| (2, k))) {
                let (d, upto) = build(Some(keep));
                let (s, p, pages) = column_lines(&d, m, upto);
                // (the lines are the same but for the codes: their pages tell that a break moved)
                if pages.len() != pages0.len() || pages == pages0 {
                    continue;
                }
                moved += 1;
                if let Some((x, y)) = s.iter().zip(&s0).find(|(x, y)| x != y) {
                    panic!("{name}, mono {mono}, {keep:?}: a line of the columns\nwith:    {x}\nwithout: {y}");
                }
                // (the element numbers behind a code put in front differ: the places and the text are compared)
                if let Some((x, y)) = p.iter().zip(&p0).find(|(x, y)| x != y) {
                    panic!("{name}, mono {mono}, {keep:?}: printed\nwith:    {x}\nwithout: {y}");
                }
                assert_eq!((s.len(), p.len()), (s0.len(), p0.len()), "{name}, mono {mono}, {keep:?}: {:?} / {:?}", p.last(), p0.last());
            }
            assert!(moved > 0, "{name}, mono {mono}: no break was moved");
        }
    }
}

// --------------------------------- the table of the cursor, at every key

/// Left, Right and typing ask for the table and the cell of the cursor:
/// answered from the layout's list of codes, or not at all in a text known
/// to have no table; every answer is compared with the text itself
/// (`Editor::code_before`, `table_code_before`, under test).
#[test]
fn pf_table_of_the_cursor_from_the_list_of_codes() {
    for seed in 0..3u64 {
        let mut wp = fresh();
        wp.ed().doc = rewind_doc(seed, 60, false);
        wp.ed().relayout();
        wp.ed().cursor = 0;
        wp.ed().settle();
        assert!(!wp.ed().knows_no_table(), "the generated document has tables");
        let n = wp.ed().doc.els.len();
        let mut r = Rng(seed + 77);
        let (mut steps, mut in_table) = (0, 0);
        while wp.ed().cursor < n && steps < 6000 {
            let was = wp.ed().cursor;
            wp.input(Input::Func(F::Right));
            steps += 1;
            let e = wp.ed_ref();
            let (c, by_text) = (e.cursor, crate::tables::table_at(&e.doc.els, e.cursor).map(|t| t.def));
            assert_eq!(e.table_def_before(c), by_text);
            in_table += usize::from(by_text.is_some());
            match r.below(40) {
                0 => {
                    let _ = draw(&wp);
                }
                // (typed text, layout not yet made: the same answers)
                1 => {
                    wp.input(Input::Char('x'));
                    let e = wp.ed_ref();
                    assert_eq!(e.table_def_before(e.cursor), crate::tables::table_at(&e.doc.els, e.cursor).map(|t| t.def));
                    wp.input(Input::Func(F::Left));
                    wp.input(Input::Func(F::Right));
                }
                _ => {}
            }
            if wp.ed().cursor == was {
                break;
            }
        }
        assert!(in_table > 50, "the cursor went through tables ({in_table} of {steps} steps)");
        for _ in 0..400 {
            wp.input(Input::Func(F::Left));
        }
    }
    // a text without a table: known after the first layout, kept while
    // typing, forgotten when anything else changes the text
    let mut wp = fresh();
    for c in "one two three".chars() {
        wp.input(Input::Char(c));
    }
    let _ = draw(&wp);
    assert!(wp.ed().knows_no_table());
    wp.input(Input::Char('x'));
    wp.input(Input::Func(F::Enter));
    assert!(wp.ed().knows_no_table());
    wp.input(Input::Func(F::Left));
    wp.input(Input::Func(F::Left));
    let e = wp.ed();
    let at = e.cursor;
    e.snapshot();
    e.doc.els.splice(at..at, [El::Code(Code::TblDef { cols: vec![1440, 1440] }), El::Code(Code::Row), El::Code(Code::Cell), El::Ch('a'), El::Code(Code::Cell), El::Ch('b'), El::Code(Code::TblOff)]);
    e.dirty();
    assert!(!e.knows_no_table());
    e.cursor = at + 4;
    assert_eq!(e.table_def_before(e.cursor), Some(at));
    assert_eq!(e.cell_before(e.cursor), Some(at + 2));
    let _ = draw(&wp);
    wp.input(Input::Func(F::Right));
    wp.input(Input::Func(F::Left));
    assert!(!wp.ed().knows_no_table());
    let e = wp.ed_ref();
    assert_eq!(e.table_def_before(e.cursor), Some(at));
}


// ------------------------- Page Mode at the end of a text with endnotes

/// Page Mode at the end of a document with endnotes lays out the document
/// with the endnotes behind it: after an edit of simple elements from the
/// layout it had (compared with the whole layout each time, under test).
#[test]
fn pf_page_mode_behind_the_endnotes_from_the_layout_before() {
    use crate::pagemode::PRINTED_QUICK;
    let mut wp = fresh();
    *wp.ed() = crate::editor::Editor::with_doc(big_doc(21, 60), None);
    assert!(wp.ed().doc.els.iter().any(|e| matches!(e, El::Code(Code::Note { kind: NoteKind::End, .. }))), "the generated document has endnotes");
    wp.settings.screen_view = "page".into();
    let n = wp.ed().doc.els.len();
    wp.ed().cursor = n;
    wp.ed().settle();
    let paint = |wp: &Wp| {
        let g = draw(wp);
        let (w, h) = (1040usize, 650usize);
        let mut buf = vec![0u32; w * h];
        assert!(crate::pagemode::paint(wp, &g, &mut buf, w, h, (0, 0, w / wp.cols, h / wp.rows), true));
    };
    paint(&wp);
    let before = PRINTED_QUICK.with(|c| c.get());
    let keys: Vec<Input> = "Some words at the end. ".chars().map(Input::Char).chain([F::Backspace, F::Backspace, F::Enter, F::Tab, F::Left, F::Del].map(Input::Func)).collect();
    let k = keys.len();
    for key in keys {
        wp.input(key);
        paint(&wp);
    }
    let quick = PRINTED_QUICK.with(|c| c.get()) - before;
    assert!(quick >= k - 4, "{quick} of {k} from the layout before");
    // an edit that is not of simple elements: the whole layout
    wp.ed().insert_code(Code::Center);
    paint(&wp);
    wp.input(Input::Char('x'));
    paint(&wp);
    wp.settings.screen_view = "text".into();
}

// ------------------------------ attributes and what notes start with

/// A footnote behind `[Ftn Opt]` starts with the attributes in force at
/// that code: an attribute put in front of the code or taken away there
/// changes the heights of the notes behind it.  The layout made from the
/// one before takes those heights anew.
#[test]
fn pf_attribute_in_front_of_note_options() {
    use crate::fmt::Fmt;
    for (seed, mono) in [(31u64, false), (32, true), (33, false)] {
        let ttf = crate::fonts::TtfMetrics::new();
        let m: &dyn crate::layout::Metrics = if mono { &crate::layout::MonoMetrics } else { &ttf };
        let mut d = big_doc(seed, 40);
        assert!(d.els.iter().any(|e| matches!(e, El::Code(Code::Note { kind: NoteKind::Foot, .. }))));
        let at = d.els.len() / 5;
        let at = at + d.els[at..].iter().position(|e| matches!(e, El::Code(Code::HRt))).unwrap() + 1;
        d.els.insert(at, El::Code(Code::Fmt(Fmt::NoteOpt(Box::new(crate::notes::NoteOpts::new(false))))));
        let mut l = layout(&d, m);
        let mut heights = vec![format!("{:?}", l.page_notes)];
        for (k, a) in [Attr::ExtraLarge, Attr::Bold, Attr::Fine].into_iter().enumerate() {
            // on in front of the code, then off again behind the first: both stay
            let (p, e) = if k % 2 == 0 { (at, El::Code(Code::AttrOn(a))) } else { (at + 1, El::Code(Code::AttrOff(Attr::ExtraLarge))) };
            d.els.insert(p, e);
            let _ = a;
            let q = relayout_edit(&d, m, l, Splice { at: p, removed: 0, removed_codes: 0, inserted: 1 }).expect("made from the one before");
            if let Some(x) = differ(&q, &layout(&d, m)) {
                panic!("document {seed}, step {k}: {x}");
            }
            heights.push(format!("{:?}", q.page_notes));
            l = q;
        }
        // and taken away again
        d.els.remove(at);
        let q = relayout_edit(&d, m, l, Splice { at, removed: 1, removed_codes: 1, inserted: 0 }).expect("made from the one before");
        if let Some(x) = differ(&q, &layout(&d, m)) {
            panic!("document {seed}, the code taken away: {x}");
        }
        assert!(heights[0] != heights[1], "document {seed}: the attribute changes the notes on the pages");
    }
}

// ------------------------------------- a text changed without a word

/// The belt of the program as released: a text of a long document that
/// was changed without the editor being told is found when the text is
/// compared with the copy for Undo (now and then, `Editor::snapshot`);
/// from there the undo step and the layout are those of the whole text.
#[test]
fn pf_a_text_changed_without_a_word_is_found() {
    crate::editor::VERIFY_QUICK.with(|v| v.set(false));
    crate::layout::VERIFY_SCOPE.with(|v| v.set(false));
    let mut wp = fresh();
    *wp.ed() = crate::editor::Editor::with_doc(big_doc(11, 60), None);
    let n = wp.ed().doc.els.len();
    let mut at = n / 2;
    while !matches!(wp.ed().doc.els[at], El::Ch(' ')) {
        at += 1;
    }
    wp.ed().cursor = at;
    for c in "typed ".chars() {
        wp.input(Input::Char(c));
        let _ = draw(&wp);
    }
    assert!(wp.ed().text_as_told(), "typing is told");
    // a character far from there changes, and nothing is said
    // (not at the start of the text, where every undo step looks)
    let far = (400..n / 4).find(|&k| matches!(wp.ed().doc.els[k], El::Ch('e'))).unwrap();
    // (an undo step is taken: the text as it is)
    wp.ed().snapshot();
    let before = wp.ed().doc.els.clone();
    wp.ed().doc.els[far] = El::Ch('W');
    wp.input(Input::Char('x'));
    let e = wp.ed();
    assert!(!e.text_as_told(), "the change is found");
    assert!(e.text_as_told(), "… and is known from then on");
    // the layout is the whole one, the undo steps give the texts there were
    e.insert_char('y');
    e.ensure_layout();
    let mut whole = layout(&e.doc, e.metrics());
    crate::rowspace::apply(&mut whole);
    assert!(differ(&whole, &e.layout).is_none(), "the layout shows the change");
    assert!(matches!(e.doc.els[far], El::Ch('W')));
    e.snapshot();
    let mut back = false;
    for _ in 0..3 {
        e.undo();
        back |= e.doc.els == before;
    }
    assert!(back, "Undo goes back to the text before the change");
}

// ------------------------------------------ settings and the tests

/// A setting of the program changed by one test (a thread) is not the
/// setting of the tests that run beside it: the units of measure, the
/// comments shown, German dates, the question of hyphenation, the backup
/// of the original (second review of round 2.0.14:
/// a test that goes through Setup changed the units of the table tests).
#[test]
fn pf_settings_of_one_test_stay_with_it() {
    use std::sync::atomic::Ordering::Relaxed;
    let read = || {
        (
            crate::doc::UNIT_ENTRY.load(Relaxed),
            crate::doc::UNIT_STATUS.load(Relaxed),
            crate::layout::COMMENTS_DISPLAY.load(Relaxed),
            crate::layout::GERMAN_DATES.load(Relaxed),
            crate::hyph::PROMPT.load(Relaxed),
            crate::fileio::ORIGINAL_BACKUP.load(Relaxed),
        )
    };
    let start = (b'"', b'"', true, false, 1, true);
    assert_eq!(std::thread::spawn(read).join().unwrap(), start);
    crate::doc::UNIT_ENTRY.store(b'c', Relaxed);
    crate::doc::UNIT_STATUS.store(b'u', Relaxed);
    assert!(crate::layout::COMMENTS_DISPLAY.swap(false, Relaxed));
    crate::layout::GERMAN_DATES.store(true, Relaxed);
    crate::hyph::PROMPT.store(2, Relaxed);
    crate::fileio::ORIGINAL_BACKUP.store(false, Relaxed);
    assert_eq!(read(), (b'c', b'u', false, true, 2, false));
    assert!(crate::doc::fmt_inches(1200).ends_with('c'), "{}", crate::doc::fmt_inches(1200));
    // another thread: as the program starts
    assert_eq!(std::thread::spawn(read).join().unwrap(), start);
    assert!(std::thread::spawn(|| crate::doc::fmt_inches(1200)).join().unwrap().ends_with('"'));
}
