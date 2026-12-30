//! Tests of round 2.0.14, helper XR: forum post 109.  Justification limits
//! and word spacing of 5.1 files, where a fully justified line ends, the
//! references to paragraph, note and box numbers, the codes of generated
//! tables.  What is called "measured" was measured on the real 5.1 with a
//! PostScript printer (files and prints under `test-out/r214/xr/`).

use crate::doc::*;
use crate::fmt::{Fmt, Spacing};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::layout::{layout, MonoMetrics};
use crate::marktext::generate_with;
use crate::ui::Wp;

fn c(x: Code) -> El {
    El::Code(x)
}

fn m(x: Mark) -> El {
    c(Code::Mark(x))
}

fn fm(x: Fmt) -> El {
    c(Code::Fmt(x))
}

fn t(s: &str) -> Vec<El> {
    Document::from_text(s).els
}

/// A document on Letter paper (the measurements were made on it).
fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    d.init.page_width = 10200;
    d.init.page_height = 13200;
    d.els = els;
    d
}

fn wp51() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp
}

fn screen(wp: &Wp) -> Vec<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(if ch == '\n' { Input::Func(F::Enter) } else { Input::Char(ch) });
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

/// 260 words (made up), the text of the measurements.
const WORDS: &str = "any fact every their between less during enough always not public the use made got new into use school does during while head out new took out part another the night not when fact that way was most during though another since while until used has came which for has however then made end go enough way off found same war should high away great away new own called was much public night look up look being school war course you better other took war most before there not again head again from still be old out to back since year we with less think with under something day got much found any for even in by were water upon his than great through put after more find that own good might would under under himself part same yet though called left you almost found where against took any way go made part way does own of year always good to under think something far has had took enough those house men why men public later much around to something had why to between such enough states years fact water work them came time good between though after years under you it course eyes their even small very better most may being time why go system look which you water life those end like right about this own system then course three where like we his general could good until some much see yet but almost still something their off through say where few still took year through off course";

/// The words on each line of the first paragraph.
fn per_line(d: &Document) -> Vec<usize> {
    let l = layout(d, &MonoMetrics);
    l.lines.iter().map(|ln| ln.cells.iter().map(|c| c.ch).collect::<String>().split_whitespace().count()).filter(|n| *n > 0).collect()
}

/// Where a fully justified line ends.  Real 5.1, Courier 10 pitch, 6.5"
/// lines: a word that begins at the right margin or before it stays when
/// it ends within the right hyphenation zone behind the margin (4 % of
/// the line: two characters; 8 %: five; 2 %: one; 1 %: none), whatever
/// the justification limits are.  The numbers are the words 5.1 put on
/// each line.
#[test]
fn full_justification_ends_lines_as_5_1() {
    let std = vec![11, 14, 13, 12, 13, 13, 12, 14, 12, 13, 12, 12, 13, 13, 11, 11, 12, 13, 12, 11, 11, 2];
    let left = vec![11, 13, 13, 11, 13, 12, 12, 13, 12, 13, 12, 11, 13, 12, 12, 11, 11, 12, 12, 12, 11, 8];
    let with = |codes: Vec<El>| per_line(&doc([codes, t(WORDS)].concat()));
    assert_eq!(with(vec![]), std);
    // the limits change nothing, not even 0 % (which let every space go)
    assert_eq!(with(vec![fm(Fmt::JustLim { compress: 100, expand: 400 })]), std);
    assert_eq!(with(vec![fm(Fmt::JustLim { compress: 0, expand: 0 })]), std);
    assert_eq!(with(vec![fm(Fmt::JustLim { compress: 60, expand: 100 })]), std);
    // the left zone has no part in it; nor has hyphenation switched on,
    // for words that are not divided (measured again with the code 0x9F
    // in the file: 24 lines the same; what a divided word may do is in
    // `hyphens_and_hard_spaces_at_the_end_of_a_line`)
    assert_eq!(with(vec![fm(Fmt::HZone { left: 4, right: 4 })]), std);
    // the right zone
    assert_eq!(with(vec![fm(Fmt::HZone { left: 10, right: 8 })]), [11, 14, 14, 12, 14, 13, 13, 14, 14, 13, 12, 14, 12, 13, 12, 12, 13, 12, 13, 11, 4]);
    assert_eq!(with(vec![fm(Fmt::HZone { left: 10, right: 2 })]), [11, 13, 13, 11, 13, 12, 12, 13, 12, 13, 12, 11, 14, 12, 12, 11, 11, 13, 12, 13, 11, 5]);
    assert_eq!(with(vec![fm(Fmt::HZone { left: 10, right: 1 })]), left);
    // margins of 2": the zone is 4 % of the shorter line, one character
    assert_eq!(with(vec![c(Code::LRMargin { left: 2400, right: 2400 })]), [7, 9, 9, 9, 8, 8, 9, 9, 8, 8, 8, 10, 8, 10, 8, 8, 8, 9, 9, 8, 9, 7, 8, 8, 8, 9, 9, 8, 9, 7, 8]);
    // left justification: nothing behind the margin
    assert_eq!(with(vec![c(Code::Just(Justify::Left))]), left);
}

/// A 5.1 file with `body` as its text.
fn wp5(body: &[u8]) -> Document {
    let mut b = vec![0xFF, b'W', b'P', b'C', 16, 0, 0, 0, 1, 10, 0, 1, 0, 0, 0, 0];
    b.extend_from_slice(body);
    crate::wp5::read(&b).unwrap()
}

/// The text part of a file we write.
fn body(d: &Document) -> Vec<u8> {
    let b = crate::wp5w::write(d);
    let at = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
    b[at..].to_vec()
}

fn find(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// The codes of Printer Functions as the real 5.1 writes them (bytes of
/// files saved there): no upper limit is 0 and shows as `Unl`; word and
/// letter spacing are 0 for Normal, 100 for Optimal, else the percentage
/// (a pitch is kept as its percentage too).
#[test]
fn limits_and_spacing_of_a_5_1_file() {
    // [Just Lim:70,Unl] after the standard 60, 400
    let jl = [0xD3, 0x0B, 0x0C, 0, 0x3C, 0, 0x90, 1, 0x46, 0, 0, 0, 0x0C, 0, 0x0B, 0xD3];
    // [Wrd/Ltr Spacing:Normal,Normal], then 80% and 120% of Optimal, then Optimal
    let normal = [0xD3, 0x0A, 0x0C, 0, 0x64, 0, 0x64, 0, 0, 0, 0, 0, 0x0C, 0, 0x0A, 0xD3];
    let pct = [0xD3, 0x0A, 0x0C, 0, 0, 0, 0, 0, 0x78, 0, 0x50, 0, 0x0C, 0, 0x0A, 0xD3];
    let optimal = [0xD3, 0x0A, 0x0C, 0, 0x78, 0, 0x50, 0, 0x64, 0, 0x64, 0, 0x0C, 0, 0x0A, 0xD3];
    let d = wp5(&[&jl[..], b"a", &normal, b"b", &pct, b"c", &optimal, b"d"].concat());
    let codes: Vec<&Fmt> = d.els.iter().filter_map(|e| if let El::Code(Code::Fmt(x)) = e { Some(x) } else { None }).collect();
    assert_eq!(
        codes,
        [
            &Fmt::JustLim { compress: 70, expand: 0 },
            &Fmt::WrdLtr { word: Spacing::Normal, letter: Spacing::Normal },
            &Fmt::WrdLtr { word: Spacing::Percent(80), letter: Spacing::Percent(120) },
            &Fmt::WrdLtr { word: Spacing::Optimal, letter: Spacing::Optimal },
        ]
    );
    crate::dlg::set(false);
    let shown: Vec<String> = codes.iter().map(|x| x.reveal()).collect();
    assert_eq!(shown, ["[Just Lim:70,Unl]", "[Wrd/Ltr Spacing:Normal,Normal]", "[Wrd/Ltr Spacing:80% of Optimal,120% of Optimal]", "[Wrd/Ltr Spacing:Optimal,Optimal]"]);
    // written back: the same values in the same places
    let b = body(&d);
    for want in [&jl[8..], &normal[8..], &pct[8..], &optimal[8..]] {
        assert!(find(&b, want), "{want:02X?} in {b:02X?}");
    }
    // and our own file keeps them
    assert_eq!(crate::stream::read(&crate::stream::write(&d)).unwrap().els, d.els);
}

/// Shift-F8, 4, 6: the menu shows `Unlimited` and takes it as 5.1 does:
/// a number from 1000 on (or 0); the word works here as well.
#[test]
fn unlimited_in_the_menu() {
    let mut wp = wp51();
    wp.ed().doc = wp5(&[0xD3, 0x0B, 0x0C, 0, 0x3C, 0, 0x90, 1, 0x46, 0, 0, 0, 0x0C, 0, 0x0B, 0xD3, b'a']);
    wp.ed().cursor = 2;
    wp.after_edit();
    let limits = |wp: &Wp| {
        let s = screen(wp);
        let v = |label: &str| s.iter().find(|l| l.contains(label)).map(|l| l[l.find(')').unwrap() + 1..].trim().to_string()).unwrap_or_default();
        (v("Compressed to"), v("Expanded to"))
    };
    f(&mut wp, F::Format);
    keys(&mut wp, "46");
    assert_eq!(limits(&wp), ("70%".to_string(), "Unlimited".to_string()), "{:#?}", screen(&wp));
    for (typed, want) in [("50\n999\n", ("50%", "999%")), ("50\n1000\n", ("50%", "Unlimited")), ("150\n50\n", ("100%", "100%")), ("5\n0\n", ("5%", "Unlimited")), ("60\n400\n", ("60%", "400%")), ("60\nUnlimited\n", ("60%", "Unlimited")), ("60\n500%\n", ("60%", "500%")), ("60\nu\n", ("60%", "Unlimited"))] {
        keys(&mut wp, "4");
        keys(&mut wp, typed);
        assert_eq!(limits(&wp), (want.0.to_string(), want.1.to_string()), "{typed:?} {:#?}", screen(&wp));
    }
    f(&mut wp, F::Exit);
    let last = wp.ed().doc.els.iter().rev().find_map(|e| if let El::Code(Code::Fmt(x @ Fmt::JustLim { .. })) = e { Some(x.clone()) } else { None });
    assert_eq!(last, Some(Fmt::JustLim { compress: 60, expand: 0 }));
}

/// The lines of a document as the screen has them (the text at its
/// columns, the left margin taken off).
fn shown(d: &Document) -> Vec<String> {
    let l = layout(d, &MonoMetrics);
    l.lines
        .iter()
        .map(|line| {
            let mut s: Vec<char> = vec![];
            for c in &line.cells {
                let k = (c.col - 10).max(0) as usize;
                if s.len() <= k {
                    s.resize(k + 1, ' ');
                }
                s[k] = c.ch;
            }
            s.into_iter().collect::<String>().trim_end().to_string()
        })
        .collect()
}

fn generated(mut d: Document) -> Document {
    generate_with(&mut d, &mut |d| layout(d, &MonoMetrics), &|_| None);
    d
}

/// What every reference of a document shows, in order.
fn refs(d: &Document) -> Vec<String> {
    d.els.iter().filter_map(|e| if let El::Code(Code::Mark(Mark::Ref { text, .. })) = e { Some(text.clone()) } else { None }).collect()
}

fn target(n: &str) -> El {
    m(Mark::Target { name: n.into() })
}

fn reference(kind: u8, n: &str) -> El {
    m(Mark::Ref { name: n.into(), kind, text: "?".into() })
}

/// Cross-references tied to paragraph numbers, notes and boxes.  The same
/// document was typed in the real 5.1 and generated there; the values are
/// what it wrote.  (2.0.13 found no paragraph number and no box at all,
/// and took the nearest footnote, also one behind the target.)
#[test]
fn references_as_5_1() {
    let par = |l: Option<u8>| c(Code::ParNum(l));
    let note = |kind, text: &str, tg: Option<&str>| c(Code::Note { kind, els: [t(text), tg.map(target).into_iter().collect()].concat() });
    let fig = c(Code::GBox(Box::new(crate::gfx::GBox::new(crate::gfx::BoxKind::Figure))));
    let hrt = || c(Code::HRt);
    let mut e = [vec![par(None)], t("One"), vec![target("ta"), hrt()]].concat();
    e.extend([vec![c(Code::Tab), par(None)], t("Two"), vec![target("tb"), hrt()]].concat());
    e.extend([vec![par(Some(3))], t("Three"), vec![target("tc"), hrt()]].concat());
    e.extend([t("Foot"), vec![note(NoteKind::Foot, "note", Some("tf")), target("tg"), hrt()]].concat());
    e.extend([t("End"), vec![note(NoteKind::End, "enote", Some("te")), hrt()]].concat());
    e.extend([vec![fig, target("th")], t("box"), vec![hrt()]].concat());
    e.extend([t("plain"), vec![target("tp"), hrt(), c(Code::HPg)]].concat());
    let asked = [(0, "ta", "1"), (1, "ta", "I"), (1, "tb", "I.A"), (1, "tc", "I.A.1"), (2, "tf", "1"), (2, "tg", "1"), (3, "te", "1"), (4, "th", "Figure 1"), (1, "tp", "I.A.1"), (1, "tg", "I.A.1")];
    let later = [(0, "tz", "3"), (1, "ty", "II"), (1, "tx", "II.A"), (1, "ta", "I"), (2, "ta", "?"), (4, "tp", "Figure 1"), (1, "tf", "?"), (1, "tw", "II.A"), (2, "tw", "2"), (0, "none", "?")];
    for (kind, name, _) in asked.iter().chain(&later) {
        e.extend([reference(*kind, name), hrt()]);
    }
    e.push(c(Code::HPg));
    e.extend([vec![par(None)], t("Four"), vec![target("ty"), target("tz"), hrt()]].concat());
    e.extend([vec![c(Code::Tab), par(None)], t("Five"), vec![hrt()], t("text"), vec![target("tx"), hrt()]].concat());
    e.extend([t("wfoot"), vec![note(NoteKind::Foot, "n2", None), target("tw"), hrt()]].concat());
    let d = generated(doc(e));
    let want: Vec<&str> = asked.iter().chain(&later).map(|x| x.2).collect();
    assert_eq!(refs(&d), want);
}

/// A reference to a paragraph number shows the numbers of all levels down
/// to its own, as each level shows them (measured with the definitions
/// Paragraph, Outline, Legal and Bullets of 5.1, levels 1 to 8).
#[test]
fn paragraph_references_of_every_definition() {
    let want: [(usize, [&str; 9]); 4] = [
        (1, ["I", "I.A", "I.A.1", "I.A.1.a", "I.A.1.a.(1)", "I.A.1.a.(1)(a)", "I.A.1.a.(1)(a)i)", "I.A.1.a.(1)(a)i)a)", "I.B"]),
        (0, ["1", "1.a", "1.a.i", "1.a.i.(1)", "1.a.i.(1)(a)", "1.a.i.(1)(a)(i)", "1.a.i.(1)(a)(i)1)", "1.a.i.(1)(a)(i)1)a)", "1.b"]),
        (2, ["1", "1.1", "1.1.1", "1.1.1.1", "1.1.1.1.1", "1.1.1.1.1.1", "1.1.1.1.1.1.1", "1.1.1.1.1.1.1.1", "1.2"]),
        (3, ["\u{2022}", "\u{2022}o", "\u{2022}o-", "\u{2022}o-\u{25a0}", "\u{2022}o-\u{25a0}*", "\u{2022}o-\u{25a0}*+", "\u{2022}o-\u{25a0}*+\u{b7}", "\u{2022}o-\u{25a0}*+\u{b7}x", "\u{2022}o"]),
    ];
    for (preset, texts) in want {
        let mut e = vec![c(Code::ParNumDef(crate::styles::preset(preset)))];
        for k in 0..9usize {
            let level = if k == 8 { 1 } else { k };
            e.extend(std::iter::repeat_n(c(Code::Tab), level));
            e.extend([c(Code::ParNum(None)), El::Ch('x'), target(&format!("t{k}")), c(Code::HRt)]);
        }
        for k in 0..9 {
            e.push(reference(1, &format!("t{k}")));
        }
        let d = generated(doc(e));
        assert_eq!(refs(&d), texts, "definition {preset}");
        // (and through a 5.1 file: the first bullet of Bullets is the
        // character 0 of its set, which read as a number before)
        let mut back = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
        for e in back.els.iter_mut() {
            if let El::Code(Code::Mark(Mark::Ref { text, .. })) = e {
                *text = "?".into();
            }
        }
        assert_eq!(refs(&generated(back)), texts, "definition {preset} from a 5.1 file");
    }
}

/// A document of five pages with marks of every kind, and `defs` behind
/// it; what Generate puts behind each definition, the codes by name.
fn tables(defs: Vec<Mark>) -> Vec<String> {
    let idx = |h: &str, s: &str| m(Mark::Index { heading: h.into(), sub: s.into() });
    let short = |s: &str| m(Mark::ToA { section: 0, short: s.into(), full: String::new() });
    let toc = |n: u8, list: bool, s: &str| [vec![m(Mark::Begin { list, n })], t(s), vec![m(Mark::End { list, n }), c(Code::HRt)]].concat();
    let mut e = [toc(1, false, "Chapter 1"), toc(2, false, "Sec"), toc(3, false, "Third"), toc(1, true, "Listed 1")].concat();
    e.extend([idx("gap", ""), idx("three", ""), idx("sub", "three"), idx("two", "")]);
    e.push(m(Mark::ToA { section: 1, short: "oak".into(), full: "Oak v. Pine".into() }));
    e.push(c(Code::HPg));
    e.extend([toc(1, false, "Second"), toc(2, false, "Za"), toc(2, false, "Zb")].concat());
    e.extend([idx("gap", ""), idx("three", ""), idx("two", ""), idx("sub", "three"), short("oak"), c(Code::HPg)]);
    e.extend([idx("three", ""), idx("sub", "three"), short("oak"), c(Code::HPg)]);
    e.extend([idx("gap", ""), c(Code::HPg)]);
    e.extend([idx("gap", ""), idx("only", "under"), c(Code::HPg)]);
    for d in defs {
        e.extend([m(d), c(Code::HPg)]);
    }
    let d = generated(doc(e));
    let mut out = vec![];
    let mut on = false;
    for el in &d.els {
        match el {
            El::Code(Code::Mark(Mark::DefToc { .. } | Mark::DefList { .. } | Mark::DefIndex { .. } | Mark::DefToA { .. })) => {
                on = true;
                out.push(String::new());
            }
            El::Code(Code::Mark(Mark::EndDef)) => on = false,
            _ if !on => {}
            El::Ch(ch) => out.last_mut().unwrap().push(*ch),
            El::Code(code) => out.last_mut().unwrap().push_str(match code {
                Code::DblIndent => "[→Indent←]",
                Code::Indent => "[→Indent]",
                Code::MarRel => "[←Mar Rel]",
                Code::FlushRight => "[Flsh Rgt]",
                Code::FlushRightDot => "[Flsh Rgt…]",
                Code::HRt => "|",
                _ => "[?]",
            }),
        }
    }
    out
}

/// The codes Generate writes around the entries of a table of contents, a
/// list, an index and a table of authorities are those of 5.1.  The same
/// kinds of entries were marked in the real 5.1 and generated there with
/// these definitions (five runs); the lines here are what it wrote, with
/// this test's own words.
#[test]
fn generated_tables_have_the_codes_of_5_1() {
    let (d, i, r) = ("[→Indent←]", "[→Indent]", "[←Mar Rel]");
    // five levels: no number, number follows, in parentheses, flush right, with leader
    let got = tables(vec![Mark::DefToc { levels: 5, wrap_last: false, styles: [0, 1, 2, 3, 4] }]);
    assert_eq!(got, [format!("|{d}{r}Chapter 1|{d}{i}{r}Sec  1|{d}{i}{i}{r}Third (1)||{d}{r}Second|{d}{i}{r}Za  2|{d}{i}{r}Zb  2|")]);
    // every level flush right with leader: two spaces end the dots
    let got = tables(vec![Mark::DefToc { levels: 3, wrap_last: false, styles: [4, 3, 4, 4, 4] }]);
    assert_eq!(got, [format!("|{d}{r}Chapter 1[Flsh Rgt…]  1|{d}{i}{r}Sec[Flsh Rgt]1|{d}{i}{i}{r}Third[Flsh Rgt…]  1||{d}{r}Second[Flsh Rgt…]  2|{d}{i}{r}Za[Flsh Rgt]2|{d}{i}{r}Zb[Flsh Rgt]2|")]);
    // the last level wrapped: one paragraph, a flush right style becomes parentheses
    let got = tables(vec![Mark::DefToc { levels: 2, wrap_last: true, styles: [4, 4, 4, 4, 4] }]);
    assert_eq!(got, [format!("|{d}{r}Chapter 1[Flsh Rgt…]  1|{d}Sec (1)||{d}{r}Second[Flsh Rgt…]  2|{d}Za (2); Zb (2)|")]);
    // a list: as the first level, no empty lines
    let got = tables((0..5).map(|style| Mark::DefList { n: 1, style }).collect());
    assert_eq!(got, [format!("{d}{r}Listed 1|"), format!("{d}{r}Listed 1  1|"), format!("{d}{r}Listed 1 (1)|"), format!("{d}{r}Listed 1[Flsh Rgt]1|"), format!("{d}{r}Listed 1[Flsh Rgt…]  1|")]);
    // an index: a heading at the margin, a subheading at the first tab stop
    let (h, s) = (format!("{i}{d}{r}{r}"), format!("{i}{d}{r}"));
    let index = |pages: [&str; 5]| format!("{h}gap{}|{h}only|{s}under{}|{h}sub|{s}three{}|{h}three{}|{h}two{}|", pages[0], pages[1], pages[2], pages[2], pages[3]);
    let got = tables((0..5).map(|style| Mark::DefIndex { style, concordance: String::new() }).collect());
    assert_eq!(got[0], index([""; 5]));
    assert_eq!(got[1], index(["  1, 2, 4, 5", "  5", "  1-3", "  1, 2", ""]));
    assert_eq!(got[2], index([" (1), (2), (4), (5)", " (5)", " (1-3)", " (1), (2)", ""]));
    assert_eq!(got[3], index(["[Flsh Rgt]1, 2, 4, 5", "[Flsh Rgt]5", "[Flsh Rgt]1-3", "[Flsh Rgt]1, 2", ""]));
    assert_eq!(got[4], index(["[Flsh Rgt…]1, 2, 4, 5", "[Flsh Rgt…]5", "[Flsh Rgt…]1-3", "[Flsh Rgt…]1, 2", ""]));
    // authorities: the full form as it is, nothing in front
    let got = tables(vec![Mark::DefToA { section: 1, dots: true, underline: false, blank: true }, Mark::DefToA { section: 1, dots: false, underline: false, blank: false }]);
    assert_eq!(got, ["Oak v. Pine[Flsh Rgt…]1-3||", "Oak v. Pine[Flsh Rgt]1-3|"]);
}

/// The hanging indent of an authority (`[→Indent][←Mar Rel]` in its full
/// form, as 5.1 keeps it there) comes through Generate and through a 5.1
/// file; 2.0.13 lost the margin release, and the entry stood indented.
#[test]
fn a_full_form_keeps_its_hanging_indent() {
    let full = crate::marktext::full_text(&[vec![c(Code::Indent), c(Code::MarRel)], t("Maria v. Maria")].concat());
    let e = vec![m(Mark::ToA { section: 1, short: "maria".into(), full }), c(Code::HPg), m(Mark::DefToA { section: 1, dots: true, underline: false, blank: false })];
    let d = generated(doc(e));
    let k = d.els.iter().position(|e| matches!(e, El::Code(Code::Mark(Mark::DefToA { .. })))).unwrap();
    assert_eq!(d.els[k + 1..k + 3], [c(Code::Indent), c(Code::MarRel)]);
    assert!(shown(&d).iter().any(|l| l.starts_with("Maria v. Maria . . .") && l.ends_with('1')), "{:?}", shown(&d));
    let back = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    assert_eq!(back.els.iter().filter(|e| matches!(e, El::Code(Code::MarRel))).count(), 1);
    let full = back.els.iter().find_map(|e| if let El::Code(Code::Mark(Mark::ToA { full, .. })) = e { Some(crate::marktext::full_els(full)) } else { None }).unwrap();
    assert_eq!(full[..2], [c(Code::Indent), c(Code::MarRel)]);
}

/// Generated tables stand on the screen as in 5.1: an entry's first line
/// at its level, the lines it runs over to one tab stop further in, no
/// line of text nearer to the right margin than one tab stop, the page
/// number at the right margin itself.  The lines are those of the real
/// 5.1 for the same entries (10 pitch, Letter, the standard margins and
/// tab stops, full justification).
#[test]
fn generated_tables_stand_as_in_5_1() {
    let long = "a heading that is long enough to run over the end of one line of the table when it is generated there and then some";
    let idx = |h: &str, s: &str| m(Mark::Index { heading: h.into(), sub: s.into() });
    let toc = |n: u8, s: &str| [vec![m(Mark::Begin { list: false, n })], t(s), vec![m(Mark::End { list: false, n }), c(Code::HRt)]].concat();
    let mut e = [toc(1, "Chapter 1"), toc(2, "Sec"), toc(3, "Third")].concat();
    e.extend([idx("gap", ""), idx("three", ""), idx("sub", "three"), idx("two", ""), c(Code::HPg)]);
    e.extend([toc(1, long), toc(2, &format!("{long} b"))].concat());
    e.extend([idx("gap", ""), idx("three", ""), idx("two", ""), idx("sub", "three"), idx("sub", &long[..64]), c(Code::HPg)]);
    e.extend(toc(1, "Chapter 3"));
    e.extend([idx("three", ""), idx("sub", "three"), c(Code::HPg)]);
    e.extend([idx("gap", ""), c(Code::HPg), idx("gap", ""), c(Code::HPg), idx("gap", "deep"), idx("only", "under"), c(Code::HPg)]);
    e.extend([m(Mark::DefToc { levels: 3, wrap_last: false, styles: [4; 5] }), c(Code::HPg), m(Mark::DefIndex { style: 4, concordance: String::new() }), c(Code::HPg), m(Mark::DefIndex { style: 2, concordance: String::new() })]);
    let d = generated(doc(e));
    let lines = shown(&d);
    let at = |first: &str| lines.iter().position(|l| l == first).unwrap_or_else(|| panic!("no line {first:?} in {lines:#?}"));
    let want = [
        "",
        "Chapter 1. . . . . . . . . . . . . . . . . . . . . . . . . . .  1",
        "     Sec . . . . . . . . . . . . . . . . . . . . . . . . . . .  1",
        "          Third. . . . . . . . . . . . . . . . . . . . . . . .  1",
        "",
        "a heading that is long enough to run over the end of one line",
        "     of the table when it is generated there and then some . .  2",
        "     a heading that is long enough to run over the end of one",
        "          line of the table when it is generated there and",
        "          then some b. . . . . . . . . . . . . . . . . . . . .  2",
        "",
        "Chapter 3. . . . . . . . . . . . . . . . . . . . . . . . . . .  3",
    ];
    let k = at(want[1]);
    assert_eq!(lines[k - 1..k - 1 + want.len()], want, "{lines:#?}");
    let want = [
        "gap. . . . . . . . . . . . . . . . . . . . . . . . . . 1, 2, 4, 5",
        "     deep. . . . . . . . . . . . . . . . . . . . . . . . . . . .6",
        "only",
        "     under . . . . . . . . . . . . . . . . . . . . . . . . . . .6",
        "sub",
        "     a heading that is long enough to run over the end of one",
        "          line of. . . . . . . . . . . . . . . . . . . . . . . .2",
        "     three . . . . . . . . . . . . . . . . . . . . . . . . . .1-3",
        "three. . . . . . . . . . . . . . . . . . . . . . . . . . . . .1-3",
        "two. . . . . . . . . . . . . . . . . . . . . . . . . . . . . 1, 2",
    ];
    let k = at(want[0]);
    assert_eq!(lines[k..k + want.len()], want, "{lines:#?}");
    let want = ["gap (1), (2), (4), (5)", "     deep (6)", "only", "     under (6)", "sub", "     a heading that is long enough to run over the end of one", "          line of (2)", "     three (1-3)", "three (1-3)", "two (1), (2)"];
    let k = at(want[0]);
    assert_eq!(lines[k..k + want.len()], want, "{lines:#?}");
}

/// `[→Indent←]` holds the right end of its own line in too, by its own
/// step (after `[→Indent]`: one tab stop, not two), and Flush Right in
/// such a paragraph goes to the right margin itself (measured in 5.1 with
/// these lines typed there).
#[test]
fn flush_right_in_an_indented_paragraph() {
    let mut e = [vec![c(Code::DblIndent)], t("abc"), vec![c(Code::FlushRight)], t("1"), vec![c(Code::HRt)]].concat();
    e.extend([vec![c(Code::Indent), c(Code::DblIndent), c(Code::MarRel), c(Code::MarRel)], t("head"), vec![c(Code::FlushRightDot)], t("2"), vec![c(Code::HRt)]].concat());
    e.extend([vec![c(Code::DblIndent)], t("one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen"), vec![c(Code::FlushRight)], t("3"), vec![c(Code::HRt)]].concat());
    let lines = shown(&doc(e));
    let want = [
        "     abc                                                        1",
        "head . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .2",
        "     one two three four five six seven eight nine ten eleven",
        "     twelve thirteen fourteen fifteen                           3",
    ];
    assert_eq!(lines[..4], want, "{lines:#?}");
    // the text in front of Flush Right ends before the indented end of the
    // line (column 60 here): a word that reaches it goes to the next line
    // with the flushed text; the page number of a generated entry too
    let base = "of the table when it is generated there and then some";
    let para = |tail: &str, dots: bool, num: &str| [vec![c(Code::DblIndent)], t(&format!("{base}{tail}")), vec![c(if dots { Code::FlushRightDot } else { Code::FlushRight })], t(num), vec![c(Code::HRt)]].concat();
    let lines = shown(&doc([para("", false, "2"), para(" c", false, "2"), para(" cc", false, "2"), para(" cccc", false, "2"), para(" c", true, "  2"), para("", true, "  2")].concat()));
    let want = [
        "     of the table when it is generated there and then some      2",
        "     of the table when it is generated there and then some",
        "     c                                                          2",
        "     of the table when it is generated there and then some",
        "     cc                                                         2",
        "     of the table when it is generated there and then some",
        "     cccc                                                       2",
        "     of the table when it is generated there and then some",
        "     c . . . . . . . . . . . . . . . . . . . . . . . . . . . .  2",
        "     of the table when it is generated there and then some . .  2",
    ];
    assert_eq!(lines[..10], want, "{lines:#?}");
}

/// The advances of the first printed line: (of its spaces, of the letters
/// inside its words, where its last letter ends).
fn first_line_advances(d: &Document) -> (Vec<i32>, Vec<i32>, i32) {
    let l = layout(d, &MonoMetrics);
    let pages = crate::page::build_pages(d, &l, &MonoMetrics);
    let y = pages[0].runs[0].y;
    let (mut spaces, mut letters, mut end) = (vec![], vec![], 0);
    let mut all: Vec<(char, i32, i32)> = vec![];
    for r in pages[0].runs.iter().filter(|r| r.y == y) {
        let mut x = r.x;
        for (ch, a) in r.text.iter().zip(&r.adv) {
            all.push((*ch, x, *a));
            x += a;
        }
    }
    let last = all.iter().rposition(|x| x.0 != ' ').unwrap_or(0);
    for (k, (ch, at, a)) in all.iter().enumerate() {
        if *ch == ' ' {
            if k < last {
                spaces.push(*a);
            }
        } else {
            end = at + 120;
            if all.get(k + 1).is_some_and(|n| n.0 != ' ') {
                letters.push(*a);
            }
        }
    }
    (spaces, letters, end)
}

/// A fully justified line whose spaces would pass a limit of `[Just Lim]`
/// prints as 5.1 prints it (measured on its PostScript printer, the limits
/// 0 to 100 and 100 to unlimited): the spaces at the limit, the rest of
/// what the line needs between the letters of its words, each gap as
/// much.  2.0.13 left the line short at the upper limit and let the spaces
/// shrink to nothing: the crowded words of the forum's report.
#[test]
fn a_line_at_a_limit_prints_between_its_letters() {
    // (the code in front of the line: in force for that line already)
    let lim = |compress, expand| [c(Code::Fmt(Fmt::JustLim { compress, expand }))];
    // one space, the line four characters short: the space may grow to 400 %
    let loose = format!("{} {} {}", "a".repeat(30), "b".repeat(30), "c".repeat(40));
    let (spaces, letters, end) = first_line_advances(&doc(t(&loose)));
    assert_eq!(spaces, [480]);
    assert!(letters.iter().all(|a| (121..=123).contains(a)), "{letters:?}");
    assert!((end - 9000).abs() <= 2, "{end}");
    // no upper limit: the space takes all of it
    let (spaces, letters, end) = first_line_advances(&doc([lim(60, 0).to_vec(), t(&loose)].concat()));
    assert_eq!((spaces, end), (vec![600], 9000));
    assert!(letters.iter().all(|a| *a == 120));
    // [Just Lim:60,100]: the space as it is, the letters apart
    let (spaces, letters, end) = first_line_advances(&doc([lim(60, 100).to_vec(), t(&loose)].concat()));
    assert_eq!(spaces, [120]);
    assert!(letters.iter().all(|a| (128..=129).contains(a)), "{letters:?}");
    assert!((end - 9000).abs() <= 2, "{end}");
    // one space, the line two characters too long (within the zone): the
    // space shrinks to 60 %, the letters stand closer
    let tight = format!("{} {} {}", "a".repeat(33), "b".repeat(33), "c".repeat(40));
    let (spaces, letters, end) = first_line_advances(&doc(t(&tight)));
    assert_eq!(spaces, [72]);
    assert!(letters.iter().all(|a| (116..=118).contains(a)), "{letters:?}");
    assert!((end - 9000).abs() <= 2, "{end}");
    // [Just Lim:0,400]: the space may go, no letter moves further than that
    let (spaces, letters, end) = first_line_advances(&doc([lim(0, 400).to_vec(), t(&tight)].concat()));
    assert_eq!(spaces, [0]);
    assert!(letters.iter().all(|a| (117..=119).contains(a)), "{letters:?}");
    assert!((end - 9000).abs() <= 2, "{end}");
    // a line of many words: its spaces alone take it, as before
    let many = "ab ".repeat(40);
    let (spaces, letters, end) = first_line_advances(&doc(t(&many)));
    assert!(spaces.iter().all(|a| (100..=140).contains(a)), "{spaces:?}");
    assert!(letters.iter().all(|a| *a == 120));
    assert!((end - 9000).abs() <= 2, "{end}");
}

/// Word Spacing and Letter Spacing are asked for as 5.1 asks (its menu
/// lines, the setting in force offered); a pitch is kept as the
/// percentage it comes to, rounded up (5.1 at 10 pitch: 15 is 67 %).
#[test]
fn word_and_letter_spacing_asked_as_in_5_1() {
    let mut wp = wp51();
    f(&mut wp, F::Format);
    keys(&mut wp, "46");
    let last = |wp: &Wp| screen(wp).iter().rev().find(|l| !l.trim().is_empty()).cloned().unwrap_or_default();
    let code = |wp: &mut Wp| wp.ed().doc.els.iter().rev().find_map(|e| if let El::Code(Code::Fmt(x @ Fmt::WrdLtr { .. })) = e { Some(x.reveal()) } else { None });
    keys(&mut wp, "3");
    assert_eq!(last(&wp).trim_end(), "Word Spacing: 1 Normal; 2 Optimal; 3 Percent of Optimal; 4 Set Pitch: 2");
    keys(&mut wp, "3");
    assert_eq!(last(&wp).trim_end(), "Percent of Optimal: 0");
    keys(&mut wp, "80\n");
    assert_eq!(last(&wp).trim_end(), "Letter Spacing: 1 Normal; 2 Optimal; 3 Percent of Optimal; 4 Set Pitch: 2");
    keys(&mut wp, "1");
    assert_eq!(code(&mut wp).as_deref(), Some("[Wrd/Ltr Spacing:80% of Optimal,Normal]"));
    assert!(screen(&wp).iter().any(|l| l.contains("Word Spacing") && l.trim_end().ends_with("80% of Optimal")), "{:#?}", screen(&wp));
    // the setting in force is offered; Set Pitch shows the pitch it comes to
    keys(&mut wp, "3");
    assert!(last(&wp).trim_end().ends_with("Set Pitch: 3"), "{}", last(&wp));
    keys(&mut wp, "4");
    assert_eq!(last(&wp).trim_end(), "Pitch: 12.5");
    keys(&mut wp, "15\n");
    assert!(last(&wp).trim_end().ends_with("Set Pitch: 1"), "{}", last(&wp));
    keys(&mut wp, "2");
    assert_eq!(code(&mut wp).as_deref(), Some("[Wrd/Ltr Spacing:67% of Optimal,Optimal]"));
    // nothing chosen anew: no code
    let n = wp.ed().doc.els.len();
    keys(&mut wp, "33");
    keys(&mut wp, "\n");
    keys(&mut wp, "2");
    assert_eq!(wp.ed().doc.els.len(), n, "{:#?}", screen(&wp));
}

/// What stands behind each definition of a generated document: the text,
/// `|` for a hard return, `>` for a flush right code of either kind.
fn behind_defs(d: &Document) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut on = false;
    for el in &d.els {
        match el {
            El::Code(Code::Mark(Mark::DefToc { .. } | Mark::DefList { .. } | Mark::DefIndex { .. } | Mark::DefToA { .. })) => {
                on = true;
                out.push(String::new());
            }
            El::Code(Code::Mark(Mark::EndDef)) => on = false,
            _ if !on => {}
            El::Ch(ch) => out.last_mut().unwrap().push(*ch),
            El::Code(Code::HRt) => out.last_mut().unwrap().push('|'),
            El::Code(Code::FlushRight | Code::FlushRightDot) => out.last_mut().unwrap().push('>'),
            _ => {}
        }
    }
    out
}

/// Pages 1, 10, 100, 1000 to 1002 and iv to viii with marks, the
/// definitions behind them.
fn numbered(defs: Vec<Mark>) -> Document {
    let idx = |h: &str| m(Mark::Index { heading: h.into(), sub: String::new() });
    let mark = |n: u8, list: bool, s: &str| [vec![m(Mark::Begin { list, n })], t(s), vec![m(Mark::End { list, n }), c(Code::HRt)]].concat();
    let short = || m(Mark::ToA { section: 0, short: "oak".into(), full: String::new() });
    let pg = || c(Code::HPg);
    let mut e = [vec![c(Code::PageNumber(1))], mark(1, false, "One"), mark(2, false, "Sub one"), mark(1, true, "Listed one")].concat();
    e.extend([idx("alpha"), idx("beta"), m(Mark::ToA { section: 1, short: "oak".into(), full: "Oak v. Pine".into() }), pg()]);
    e.extend([vec![c(Code::PageNumber(10))], mark(1, false, "Ten"), mark(2, false, "Sub ten"), mark(1, true, "Listed ten"), vec![idx("alpha"), short(), pg()]].concat());
    e.extend([vec![c(Code::PageNumber(100))], mark(1, false, "Hundred"), mark(1, true, "Listed hundred"), vec![idx("alpha"), idx("gamma"), pg()]].concat());
    e.extend([vec![c(Code::PageNumber(1000))], mark(1, false, "Thousand"), mark(2, false, "Sub thousand"), mark(1, true, "Listed thousand")].concat());
    e.extend([idx("alpha"), idx("delta"), idx("epsilon"), short(), pg(), El::Ch('x'), idx("epsilon"), pg(), El::Ch('y'), idx("epsilon"), pg()]);
    e.extend([vec![fm(Fmt::PgNumRoman(4))], mark(1, false, "Roman"), mark(1, true, "Listed roman"), vec![idx("epsilon"), idx("delta"), short(), pg()]].concat());
    e.extend([El::Ch('z'), idx("epsilon"), pg(), El::Ch('w'), idx("epsilon"), idx("zeta"), pg(), El::Ch('v'), idx("zeta"), pg(), El::Ch('u'), idx("zeta"), m(Mark::Target { name: "T".into() }), pg()]);
    e.extend([m(Mark::Ref { name: "T".into(), kind: 0, text: "?".into() }), pg()]);
    for d in defs {
        e.extend([m(d), pg()]);
    }
    generated(doc(e))
}

/// The page numbers of generated tables.  Measured on the real 5.1 (a
/// document of these pages generated there with each style): behind dot
/// leaders the number of a table of contents and of a list stands at the
/// right in three columns (`  1`, ` 10`, `100`, `1000`, ` iv`); flush
/// right without dots, in an index and in a table of authorities it
/// stands alone.  A page numbered in roman numerals shows so; rows are
/// made of arabic numbers only (`1000-1002, iv, v, vi`).
#[test]
fn page_numbers_of_generated_tables_as_5_1() {
    let d = numbered(vec![
        Mark::DefToc { levels: 2, wrap_last: false, styles: [4, 3, 4, 4, 4] },
        Mark::DefList { n: 1, style: 4 },
        Mark::DefIndex { style: 4, concordance: String::new() },
        Mark::DefToA { section: 1, dots: true, underline: true, blank: false },
        Mark::DefToc { levels: 2, wrap_last: false, styles: [3, 4, 4, 4, 4] },
        Mark::DefList { n: 1, style: 3 },
        Mark::DefIndex { style: 2, concordance: String::new() },
    ]);
    // (without the return that may stand in front of the first entry)
    let got: Vec<String> = behind_defs(&d).into_iter().map(|s| s.trim_start_matches('|').to_string()).collect();
    assert_eq!(got[0], "One>  1|Sub one>1||Ten> 10|Sub ten>10||Hundred>100||Thousand>1000|Sub thousand>1000||Roman> iv|");
    assert_eq!(got[1], "Listed one>  1|Listed ten> 10|Listed hundred>100|Listed thousand>1000|Listed roman> iv|");
    assert_eq!(got[2], "alpha>1, 10, 100, 1000|beta>1|delta>1000, iv|epsilon>1000-1002, iv, v, vi|gamma>100|zeta>vi, vii, viii|");
    assert_eq!(got[3], "Oak v. Pine>1, 10, 1000, iv|");
    assert_eq!(got[4], "One>1|Sub one>  1||Ten>10|Sub ten> 10||Hundred>100||Thousand>1000|Sub thousand>1000||Roman>iv|");
    assert_eq!(got[5], "Listed one>1|Listed ten>10|Listed hundred>100|Listed thousand>1000|Listed roman>iv|");
    assert_eq!(got[6], "alpha (1), (10), (100), (1000)|beta (1)|delta (1000), (iv)|epsilon (1000-1002), (iv), (v), (vi)|gamma (100)|zeta (vi), (vii), (viii)|");
    // a reference to a page in roman numerals
    assert_eq!(refs(&d), ["viii"]);
}

/// The definitions in a 5.1 file, as the real 5.1 writes them (bytes of
/// files saved there): a table of contents has 0x10 in the style of its
/// last level when that level is wrapped; a list and an index have their
/// style once, the other four bytes 0.
#[test]
fn definitions_of_a_5_1_file() {
    // two levels, the second wrapped with its numbers in parentheses
    let real = [0xD7, 2, 0x0A, 0, 0x01, 0x04, 0x12, 0x04, 0x04, 0x04, 0x0A, 0, 2, 0xD7];
    let d = wp5(&real);
    assert_eq!(d.els, [m(Mark::DefToc { levels: 2, wrap_last: true, styles: [4, 2, 4, 4, 4] })]);
    assert!(find(&body(&d), &real), "{:02X?}", body(&d));
    // not wrapped: the styles alone
    let d = doc(vec![m(Mark::DefToc { levels: 3, wrap_last: false, styles: [4, 3, 2, 4, 4] })]);
    assert!(find(&body(&d), &[0xD7, 2, 0x0A, 0, 0x02, 4, 3, 2, 4, 4, 0x0A, 0, 2, 0xD7]), "{:02X?}", body(&d));
    assert_eq!(wp5(&body(&d)).els.last(), d.els.last());
    // list 1 and an index, flush right with dot leaders
    let d = doc(vec![m(Mark::DefList { n: 1, style: 4 }), m(Mark::DefIndex { style: 4, concordance: String::new() })]);
    let b = body(&d);
    assert!(find(&b, &[0xD7, 2, 0x0A, 0, 0x20, 4, 0, 0, 0, 0, 0x0A, 0, 2, 0xD7]), "{b:02X?}");
    assert!(find(&b, &[0xD7, 2, 0x0B, 0, 0x10, 4, 0, 0, 0, 0, 0, 0x0B, 0, 2, 0xD7]), "{b:02X?}");
    let back = wp5(&b);
    assert!(back.els.contains(&m(Mark::DefList { n: 1, style: 4 })) && back.els.contains(&m(Mark::DefIndex { style: 4, concordance: String::new() })), "{:?}", back.els);
    // a limits code too short for its numbers is none (it read as 0 %, Unlimited)
    let d = wp5(&[0xD3, 0x0B, 0x02, 0, 60, 0, 0x02, 0, 0x0B, 0xD3, b'a']);
    assert!(!d.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::JustLim { .. })))), "{:?}", d.els);
}

/// Generate is an undo step of its own: Undo takes the tables back and
/// leaves what was typed before; the next Undo takes the typing.
#[test]
fn generate_is_an_undo_step() {
    let mut wp = wp51();
    wp.ed().doc.els = [vec![m(Mark::Begin { list: false, n: 1 })], t("Head"), vec![m(Mark::End { list: false, n: 1 }), c(Code::HRt), m(Mark::DefToc { levels: 1, wrap_last: false, styles: [4; 5] }), c(Code::HRt)]].concat();
    wp.ed().cursor = wp.ed().doc.els.len();
    wp.after_edit();
    keys(&mut wp, "typed");
    let before = wp.ed().doc.els.clone();
    crate::marktext::run_generate(&mut wp);
    assert_ne!(wp.ed().doc.els, before);
    assert!(wp.ed().undo());
    assert_eq!(wp.ed().doc.els, before);
    assert!(wp.ed().undo());
    let n = wp.ed().doc.len();
    assert!(!wp.ed().doc.plain_text(0, n).contains("typed"));
}

/// Entries that end near the end of their line.  Measured on the real
/// 5.1 (a table generated there, entries of 55 to 67 characters): an
/// entry marked with a blank behind it keeps its last word, and the dots
/// and the number stand alone on the next line; an entry of the third
/// level takes one column past its end, not two (the zone is 4 % of the
/// line its indents leave).
#[test]
fn entries_at_the_end_of_their_line() {
    let long = "a heading that is long enough to run over the end of one line of";
    let toc = |n: u8, s: &str| [vec![m(Mark::Begin { list: false, n })], t(s), vec![m(Mark::End { list: false, n }), c(Code::HRt)]].concat();
    let mut e = [toc(1, &long[..61]), toc(1, &long[..62]), toc(3, &long[..61]), vec![c(Code::HPg)]].concat();
    e.push(m(Mark::DefToc { levels: 3, wrap_last: false, styles: [4; 5] }));
    let d = generated(doc(e));
    let lines: Vec<String> = shown(&d).into_iter().filter(|l| !l.is_empty()).collect();
    let at = |first: &str| lines.iter().rposition(|l| l == first).map(|k| lines[k + 1].clone()).unwrap_or_else(|| panic!("{first:?} in {lines:#?}"));
    // 61 characters, no blank: the last word goes down with the number
    let k = lines.iter().position(|l| l == "a heading that is long enough to run over the end of one").unwrap();
    assert!(lines[k + 1].starts_with("     line. . . ") && lines[k + 1].ends_with(".  1"), "{lines:#?}");
    // with the blank: the word stays, 61 columns in a line of 60
    let next = at("a heading that is long enough to run over the end of one line");
    assert!(next.trim_start().starts_with(". . .") && next.ends_with(".  1") && !next.contains("line"), "{lines:#?}");
    // the third level: "of" would end two columns past the end
    let next = at("          a heading that is long enough to run over the end");
    assert!(next.starts_with("               of one line . . ."), "{lines:#?}");
}

/// The widths of a Times Roman as a PostScript printer has them (in
/// thousandths of the size, a to z), and a space of a third of the size:
/// the space the real 5.1 gives such a font at Word Spacing Optimal
/// (measured: 67 of 1200 to the inch at 12 points, 56 at 10).
struct Times;
impl crate::layout::Metrics for Times {
    fn width(&self, _f: &FontSpec, size_cpt: u32, ch: char) -> i32 {
        const W: [i32; 26] = [444,500,444,500,444,333,500,500,278,278,500,278,778,500,500,500,500,333,389,278,500,500,722,500,500,444];
        let pt = size_cpt as f64 / 100.0;
        match ch {
            'a'..='z' => (W[ch as usize - 'a' as usize] as f64 * pt / 60.0).round() as i32,
            ' ' => (pt * 1200.0 / 72.0 / 3.0).round() as i32,
            _ => (500.0 * pt / 60.0).round() as i32,
        }
    }
}

const TIMES_12: &str = "three left house three thought something could time went during far think time which take way what they upon going took that though while three better think system when hand the general not had for could may water was few being right fact than say new head back home in told but himself better much great got but knew also good these went must was be number were last were through same be and eyes a other do he use under knew while off at number far than end where own from even those the great we has first later one of had house place them called left could take thought could their off yet same her while off other a where fact way to do time know less yet until one that will other used made of put day back same at by they do away took man the water between both hand states been something again until has same some enough more even these put first could when far got than eyes another again less this off as you were for went also may later know also off though around back part who be been these without left better think think at much other only and be most old take first had with them before between general war their they might would three day set find part away would fact his and during over asked even his to water took by again be even work has at by three every between with later their see men but eyes during by year was home war the hand told never never away the public at this they head her also year day another going always himself right few school but say went was even water from again to these look";
const TIMES_10: &str = "during most set general nothing should what never of both again many yet himself find water these united a told hand will right between up own do had until its by went eyes own called us from and had told thought like they come used all told come has school good hand united up look he united about found but last public off night though use without public same school was yet but into told made over might find same end even her such any those came both thought war small them was never against his say it very end since with another only public you does very them by look many for against many home still less head he went himself between do own before states during look again may no few does came some could very public in most see them may of small that first almost her might every small more it life night much head we these once small without around enough men after eyes used up take through think with much day went head look used later other before part also was called a going it their united most off would may its go use had left course hand made that year against something they us than always united still between head same number up and find knew more was for at year high its never one knew men could even where find eyes school around hand put there other high water asked why know always man at great over life but eyes those what eyes they even even look some why set head go came them was do place hand used place them she nothing though see states may being which like in might came much its find against back very say will small";

/// The zone rule in proportional fonts of two sizes: the words on each
/// line as the real 5.1 broke these texts in Times Roman 12 and 10 point
/// with the PostScript printer (31 lines; the other zones and four more
/// paragraphs measured there agree line for line as well).
#[test]
fn full_justification_in_proportional_fonts() {
    let lines = |text: &str, size_cpt: u32| {
        let mut d = doc(t(text));
        d.init.font = FontSpec { name: "Times Roman".into(), size_cpt };
        let l = layout(&d, &Times);
        l.lines.iter().map(|ln| ln.cells.iter().map(|c| c.ch).collect::<String>().split_whitespace().count()).filter(|n| *n > 0).collect::<Vec<_>>()
    };
    assert_eq!(lines(TIMES_12, 1200), [16, 16, 20, 18, 20, 19, 20, 21, 15, 20, 17, 18, 18, 20, 19, 17, 6]);
    assert_eq!(lines(TIMES_10, 1000), [20, 23, 22, 22, 22, 21, 23, 21, 22, 21, 22, 21, 22, 18]);
}

/// The zone is a part of the line as its indents leave it, on the first
/// line too (measured by the layout review on the real 5.1: a paragraph
/// behind [→Indent] and [→Indent←], 100 of 100 lines;
/// not behind tabs): a paragraph behind an indent breaks as the same text
/// between margins that far in.
#[test]
fn the_zone_of_an_indented_paragraph() {
    for font in [None, Some(FontSpec { name: "Times Roman".into(), size_cpt: 1200 })] {
        let lines = |codes: Vec<El>| {
            let mut d = doc([codes, t(WORDS)].concat());
            let m: &dyn crate::layout::Metrics = if let Some(f) = &font {
                d.init.font = f.clone();
                &Times
            } else {
                &MonoMetrics
            };
            let l = layout(&d, m);
            l.lines.iter().map(|ln| ln.cells.iter().map(|c| c.ch).collect::<String>().split_whitespace().count()).filter(|n| *n > 0).collect::<Vec<_>>()
        };
        // margins of 3" and 1": the zone is 4 % of 4.5", one column of ten to the inch
        let narrow = lines(vec![c(Code::LRMargin { left: 3600, right: 1200 })]);
        assert_eq!(lines(vec![c(Code::Indent); 4]), narrow, "{font:?}");
        // both sides in: as margins of 3" on both
        assert_eq!(lines(vec![c(Code::DblIndent); 4]), lines(vec![c(Code::LRMargin { left: 3600, right: 3600 })]), "{font:?}");
    }
}

/// Where each line of a document prints: (x of its first run, x behind
/// its last character, the widest advance of a space).
fn printed_lines(d: &Document) -> Vec<(i32, i32, i32)> {
    let l = layout(d, &MonoMetrics);
    let mut by_y: std::collections::BTreeMap<i32, (i32, i32, i32)> = Default::default();
    for p in crate::page::build_pages(d, &l, &MonoMetrics) {
        for r in &p.runs {
            let e = by_y.entry(r.y).or_insert((r.x, r.x, 0));
            let mut x = r.x;
            for (k, ch) in r.text.iter().enumerate() {
                if *ch == ' ' {
                    e.2 = e.2.max(r.adv[k]);
                } else {
                    e.1 = e.1.max(x + r.adv[k].min(120));
                }
                x += r.adv[k];
            }
            e.0 = e.0.min(r.x);
        }
    }
    by_y.into_values().collect()
}

/// A justification code at the start of a paragraph holds for all its
/// lines on paper (up to 2.0.13 for the first line only: Left behind Full
/// printed its later lines stretched, Full behind Left stretched only the
/// first, centred paragraphs were stretched from the second line on).
#[test]
fn a_justification_code_holds_for_the_whole_paragraph_in_print() {
    let two = |first: Justify, then: Justify| {
        let mut d = doc([t("first paragraph"), vec![c(Code::HRt), c(Code::Just(then))], t(&WORDS[..600]), vec![c(Code::HRt)], t(&WORDS[..300])].concat());
        d.init.justify = first;
        printed_lines(&d)
    };
    // Left behind Full: no space wider than its own
    let l = two(Justify::Full, Justify::Left);
    assert!(l.len() > 8 && l.iter().all(|x| x.2 <= 120), "{l:?}");
    // Full behind Left: every line that wraps ends at the margin
    let l = two(Justify::Left, Justify::Full);
    let ends: Vec<i32> = l.iter().map(|x| x.1).collect();
    assert!(ends.iter().filter(|e| **e == 9000).count() >= l.len() - 3, "{ends:?}");
    // Centre behind Full: nothing stretched, the lines not at the margin
    let l = two(Justify::Full, Justify::Center);
    assert!(l[1..].iter().all(|x| x.2 <= 120) && l[1..l.len() - 1].iter().any(|x| x.0 > 1200), "{l:?}");
}

/// A justification code behind text ends the line in front of it, as in
/// 5.1 (measured: 5.1 puts a return of its own there, which goes with
/// the code; under Full the line is stretched like one that wrapped).
#[test]
fn a_justification_code_behind_text_starts_a_line() {
    let d = doc([t("one two three "), vec![c(Code::Just(Justify::Left))], t("four five six"), vec![c(Code::HRt)], t("seven "), vec![c(Code::Just(Justify::Right))], t("eight")].concat());
    assert_eq!(shown(&d), ["one two three", "four five six", "seven", format!("{:>65}", "eight").as_str()]);
    // on paper the first line reaches the right margin
    let p = printed_lines(&d);
    assert_eq!((p[0].0, p[0].1), (1200, 9000), "{p:?}");
    assert!(p[1].1 < 3000, "{p:?}");
}

/// Hyphens and the zone.  Measured on the real 5.1: with hyphenation on,
/// a fully justified line may end in a hyphenated part within the zone
/// (lines of 66 characters in a line of 65); a line ends at a soft hyphen
/// only when the hyphen itself still fits (up to 2.0.13 the hyphen could
/// stand one character past the end); a hard space keeps its width when
/// the spaces of a line stretch.
#[test]
fn hyphens_and_hard_spaces_at_the_end_of_a_line() {
    let soft = |lead: usize, just: Justify| {
        let mut d = doc([t(&format!("{} organi", "x".repeat(lead))), vec![c(Code::SoftHyphen)], t("za"), vec![c(Code::SoftHyphen)], t("tion and more")].concat());
        d.init.justify = just;
        shown(&d)[0].clone()
    };
    // "organiza-" would end at column 66: one past a line of 65
    assert!(soft(56, Justify::Left).ends_with("organi-"), "{}", soft(56, Justify::Left));
    assert!(soft(55, Justify::Left).ends_with("organiza-"));
    // fully justified: within the zone of two columns, not past it
    assert!(soft(56, Justify::Full).ends_with("organiza-"));
    assert!(soft(57, Justify::Full).ends_with("organiza-"), "{}", soft(57, Justify::Full));
    assert!(soft(58, Justify::Full).ends_with("organi-"), "{}", soft(58, Justify::Full));
    // a hard space is not stretched
    let d = doc([t("aa"), vec![c(Code::HardSpace)], t("bb cc dd ee ff "), t(&"word ".repeat(20))].concat());
    let l = layout(&d, &MonoMetrics);
    let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
    let r = &pages[0].runs[0];
    let advs: Vec<i32> = r.text.iter().zip(&r.adv).filter(|(ch, _)| **ch == ' ').map(|(_, a)| *a).collect();
    assert_eq!(advs[0], 120, "{advs:?}");
    assert!(advs[1] != 120 && advs[1..].iter().all(|a| (a - advs[1]).abs() <= 1), "{advs:?}");
}

/// Where each line prints with the given widths: (x of its first
/// character, x behind its last character that is no space,
/// the advances of its characters).
fn printed_in(d: &Document, m: &dyn crate::layout::Metrics) -> Vec<(i32, i32, Vec<(char, i32)>)> {
    let l = layout(d, m);
    let mut by_y: std::collections::BTreeMap<(usize, i32), (i32, i32, Vec<(char, i32)>)> = Default::default();
    for (pi, p) in crate::page::build_pages(d, &l, m).iter().enumerate() {
        for r in &p.runs {
            let e = by_y.entry((pi, r.y)).or_insert((r.x, r.x, vec![]));
            e.0 = e.0.min(r.x);
            let shown = r.text.iter().rposition(|c| *c != ' ').map_or(0, |k| k + 1);
            e.1 = e.1.max(r.x + r.adv[..shown].iter().sum::<i32>());
            e.2.extend(r.text.iter().copied().zip(r.adv.iter().copied()));
        }
    }
    by_y.into_values().collect()
}

/// A fully justified line whose only spaces are hard spaces ends at the
/// right margin: a hard space gives up nothing in print, so the layout
/// may not take a word into the zone on its account (the layout reference
/// of round 2.0.14: such a line printed to 9120 with the margin at 9000).
#[test]
fn a_line_of_hard_spaces_stays_inside_the_margin() {
    let d = doc([t(&"a".repeat(59)), vec![c(Code::HardSpace)], t("bbbbbbb and the rest of the paragraph goes on for a while to wrap")].concat());
    let p = printed_in(&d, &MonoMetrics);
    assert!(p.len() >= 2 && p.iter().all(|x| x.1 <= 9000), "{:?}", p.iter().map(|x| x.1).collect::<Vec<_>>());
    // with a space that shrinks in the line the word is taken in as before
    let d = doc([t("aa "), t(&"a".repeat(56)), vec![c(Code::HardSpace)], t("bbbbbbb and the rest of the paragraph goes on for a while to wrap")].concat());
    assert_eq!(shown(&d)[0].len(), 67);
    assert_eq!(printed_in(&d, &MonoMetrics)[0].1, 9000);
}

/// Center and Right justification place a line by the width of its text
/// on paper, as real 5.1 prints it (round 2.0.14, its PostScript printer:
/// Courier 12 pitch, Times 12 and Helvetica 12; every line of a Right
/// paragraph ends at the right margin to less than a unit, every line of
/// a Center paragraph has its middle at 5100 of 10200; the space a line
/// ends in before its hard return counts, the one a wrapped line ends in
/// does not).  Up to 2.0.13 the line was moved by its free screen
/// columns, a tenth of an inch each: right at 10 pitch only.
#[test]
fn center_and_right_justification_by_printed_width() {
    let para = [t(&WORDS[..200]), vec![c(Code::HRt)], t("short line"), vec![c(Code::HRt)], t("two words here "), vec![c(Code::HRt)], t("a"), vec![c(Code::HRt)]].concat();
    let font = |name: &str, cpt: u32| c(Code::Font(FontSpec { name: name.to_string(), size_cpt: cpt }));
    let shapes: [(&dyn crate::layout::Metrics, Option<El>); 5] =
        [(&MonoMetrics, None), (&MonoMetrics, Some(font("Courier", 1000))), (&MonoMetrics, Some(font("Courier", 1800))), (&Times, Some(font("Times", 1200))), (&Times, Some(font("Times", 1000)))];
    for (k, (m, f)) in shapes.iter().enumerate() {
        for just in [Justify::Right, Justify::Center] {
            let mut els = vec![c(Code::Just(just))];
            els.extend(f.clone());
            els.extend(para.clone());
            let d = doc(els);
            let p = printed_in(&d, *m);
            assert!(p.len() >= 5, "{k} {p:?}");
            for (x, end, chars) in &p {
                // (a wrapped line: without the space it ends in)
                let wrapped = chars.len() > 20;
                let end = if !wrapped && chars.last().is_some_and(|c| c.0 == ' ') { end + chars.last().unwrap().1 } else { *end };
                if just == Justify::Right {
                    assert!((end - 9000).abs() <= 1, "shape {k}: {x}..{end}");
                } else {
                    assert!((x + end - 10200).abs() <= 2, "shape {k}: {x}..{end}");
                }
                assert!(*x >= 1200 && end <= 9000, "shape {k}: {x}..{end}");
            }
        }
    }
    // the same in a header, in a footnote and in newspaper columns: no
    // line past its right side, each ending at it under Right
    let mut d = doc([vec![c(Code::Just(Justify::Right)), font("Courier", 1000)], t(&WORDS[..300])].concat());
    d.els.insert(0, c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: [vec![c(Code::Just(Justify::Right)), font("Courier", 1000)], t("Maria reads")].concat() }));
    let p = printed_in(&d, &MonoMetrics);
    assert!(p.len() >= 4 && p.iter().all(|x| x.1 == 9000), "{:?}", p.iter().map(|x| (x.0, x.1)).collect::<Vec<_>>());
    // a line that ends in the hyphen of a broken word: the hyphen at the margin
    let d = doc([vec![c(Code::Just(Justify::Right))], t(&"x".repeat(56)), t(" organi"), vec![c(Code::SoftHyphen)], t("zation and more")].concat());
    let p = printed_in(&d, &MonoMetrics);
    assert_eq!((p[0].2.last().unwrap().0, p[0].1), ('-', 9000), "{p:?}");
    // (the same where the program broke the word)
    let mut d = doc([vec![c(Code::Just(Justify::Right)), c(Code::Hyphenation(true))], t(&"x".repeat(50)), t(" internationalization and more")].concat());
    d.init.page_width = 10200;
    let p = printed_in(&d, &MonoMetrics);
    assert_eq!((p[0].2.last().unwrap().0, p[0].1), ('-', 9000), "{p:?}");
    // on the screen the line moves by its free columns as before
    let d = doc([vec![c(Code::Just(Justify::Right))], t("abc"), vec![c(Code::HRt), c(Code::Just(Justify::Center))], t("abcde")].concat());
    assert_eq!(shown(&d), [format!("{:>65}", "abc"), format!("{:>35}", "abcde")]);
    // the cursor stands where the text prints
    let d = doc([vec![c(Code::Just(Justify::Right)), font("Courier", 1000)], t("abc")].concat());
    let l = layout(&d, &MonoMetrics);
    let line = l.lines.iter().find(|x| !x.cells.is_empty()).unwrap();
    assert_eq!(line.caret_of(2).1, 8700);
    assert_eq!(line.caret_of(5).1, 9000);
}

/// A short fully justified line, as real 5.1 prints it (round 2.0.14, two
/// lines on its PostScript printer at the limits 60 % and 400 %): 5.1
/// does stretch a line of few words that wraps, between its letters too;
/// once the letters stand further apart than a third of the widened
/// space, the space is three times the gap between two letters ("aa bb"
/// in a line of 1.5": 264 between the letters, 792 for the space; "one
/// two three" in a line of 6.5": 462 and 1392).  The line a paragraph
/// ends in is not stretched.
#[test]
fn a_short_full_line_as_5_1_prints_it() {
    let d = doc([vec![c(Code::LRMargin { left: 1200, right: 7200 })], t("aa bb internationalization cc dd ee"), vec![c(Code::HRt)], t("it is so")].concat());
    let p = printed_in(&d, &MonoMetrics);
    assert_eq!(p[0].2[..5], [('a', 120 + 264), ('a', 120), (' ', 792), ('b', 120 + 264), ('b', 120)], "{p:?}");
    assert_eq!((p[0].0, p[0].1), (1200, 3000));
    // (the word wider than the line is cut at the margin, nothing pushed together)
    assert_eq!(p[1].2.iter().map(|c| c.0).collect::<String>(), "internationaliz");
    assert!(p[1].2.iter().all(|c| c.1 == 120));
    // (the last line of the paragraph and the one before a hard return)
    assert!(p.last().unwrap().2.iter().all(|c| c.1 == 120), "{p:?}");
    let d = doc([t("one two three "), vec![c(Code::Just(Justify::Left))], t("four")].concat());
    let p = printed_in(&d, &MonoMetrics);
    let (letters, spaces): (Vec<(char, i32)>, Vec<(char, i32)>) = p[0].2[..12].iter().copied().partition(|c| c.0 != ' ');
    assert!(spaces.iter().all(|c| (1388..=1392).contains(&c.1)), "{spaces:?}");
    assert!(letters.iter().all(|c| c.1 == 120 || (120 + 462..=120 + 463).contains(&c.1)), "{letters:?}");
    assert!((p[0].1 - 9000).abs() <= 2, "{}", p[0].1);
}

/// A fully justified line with an aligned tab, as real 5.1 prints it
/// (round 2.0.14, two lines: a decimal tab, and a decimal tab followed by
/// a left one): the text up to the last tab stands where the tabs put it,
/// only the spaces behind it take up what the line needs, and no letter
/// is moved.
#[test]
fn a_full_line_with_an_aligned_tab_as_5_1_prints_it() {
    let d = doc([t("ab"), vec![c(Code::Fmt(Fmt::DecTab))], t("1.5"), vec![c(Code::Tab)], t("cd ef gh ij kl mn op qr st uv wx yz ab cd ef gh ij kl mn op qr st uv wx yz")].concat());
    let p = printed_in(&d, &MonoMetrics);
    let chars = &p[0].2;
    assert!(chars.iter().filter(|c| c.0 != ' ').all(|c| c.1 == 120), "{chars:?}");
    let spaces: Vec<i32> = chars.iter().skip_while(|c| c.0 != 'c').filter(|c| c.0 == ' ').map(|c| c.1).collect();
    assert!(spaces.len() >= 15 && spaces[..spaces.len() - 1].iter().all(|a| (110..=116).contains(a)), "{spaces:?}");
    assert_eq!(shown(&d)[0].trim_end().len(), 66);
}

#[allow(dead_code)]
#[path = "x6r210_oracle.rs"]
mod oracle;

/// A count over the documents of the layout reference (run by name with
/// `--ignored --nocapture`; `XR_A` documents, default 24000): printed lines
/// that end past their right side, by kind, with the first of each.
#[test]
#[ignore]
fn count_lines_beyond_their_margin() {
    use crate::layout::Metrics;
    use std::collections::BTreeMap;
    let n: u64 = std::env::var("XR_A").ok().and_then(|s| s.parse().ok()).unwrap_or(24000);
    type M = BTreeMap<String, (usize, std::collections::BTreeSet<u64>, Vec<String>)>;
    // (`XR_B`: one document only, its lines shown)
    let only: Option<u64> = std::env::var("XR_B").ok().and_then(|s| s.parse().ok());
    let parts: Vec<M> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..8u64)
            .map(|t| {
                s.spawn(move || {
                    let mut map: M = Default::default();
                    let mut seed = t;
                    while seed < n {
                        if only.is_some_and(|o| o != seed) {
                            seed += 8;
                            continue;
                        }
                        for mono in [true, false] {
                            let d = oracle::doc(seed);
                            let m: &dyn Metrics = if mono { &MonoMetrics } else { &oracle::Prop };
                            crate::dlg::set(false);
                            let l = layout(&d, m);
                            let pages = crate::page::build_pages(&d, &l, m);
                            let kinds = oracle::kinds(&d, &l);
                            let mut in_tbl = vec![false; d.els.len() + 1];
                            let mut open = false;
                            for (k, e) in d.els.iter().enumerate() {
                                open |= matches!(e, El::Code(Code::TblDef { .. }));
                                in_tbl[k] = open;
                                open &= !matches!(e, El::Code(Code::TblOff));
                            }
                            let mut line_of = vec![usize::MAX; d.els.len() + 1];
                            for (li, line) in l.lines.iter().enumerate() {
                                for k in line.start..line.end.min(d.els.len()) {
                                    line_of[k] = li;
                                }
                            }
                            // per line: end, least space, least and most letter gap (shares of the width)
                            let mut per = vec![(i32::MIN, 9e9f64, 0f64, 0f64, i32::MAX, i32::MIN); l.lines.len()];
                            for p in &pages {
                                let mut prev_el = crate::page::NO_EL;
                                for r in &p.runs {
                                    let fs = FontSpec { name: r.font.clone(), size_cpt: r.size_cpt };
                                    let mut x = r.x;
                                    for (k, ch) in r.text.iter().enumerate() {
                                        let a = r.adv.get(k).copied().unwrap_or(0);
                                        // (the hyphen of a broken word belongs to no element: with the letter before it)
                                        let own = r.els.get(k).copied().unwrap_or(crate::page::NO_EL);
                                        let e = if own == crate::page::NO_EL && *ch == '-' { prev_el } else { own } as usize;
                                        prev_el = e as u32;
                                        if let Some(q) = line_of.get(e).and_then(|li| per.get_mut(*li)) {
                                            let w = m.width(&fs, r.size_cpt, *ch) as f64;
                                            q.4 = q.4.min(x);
                                            q.5 = q.5.max(x + a);
                                            if *ch == ' ' {
                                                if w > 0.0 && k + 1 < r.text.len() {
                                                    q.1 = q.1.min(a as f64 / w);
                                                }
                                            } else {
                                                q.0 = q.0.max(x + a);
                                                if w > 0.0 && k + 1 < r.text.len() {
                                                    q.2 = q.2.min((a as f64 - w) / w);
                                                    q.3 = q.3.max((a as f64 - w) / w);
                                                }
                                            }
                                        }
                                        x += a;
                                    }
                                }
                            }
                            let mut just = d.init.justify;
                            let mut scan = 0usize;
                            for (li, line) in l.lines.iter().enumerate() {
                                let q = per[li];
                                let (s0, e0) = (line.start.min(d.els.len()), line.end.min(d.els.len()));
                                // (the justification of the line: the codes in front of its first character)
                                let first = line.cells.first().map_or(s0, |c| c.el).clamp(s0, e0);
                                while scan < first {
                                    if let El::Code(Code::Just(j)) = &d.els[scan] {
                                        just = *j;
                                    }
                                    scan += 1;
                                }
                                if q.0 == i32::MIN {
                                    continue;
                                }
                                let over = q.0 - line.right;
                                let words = line.cells.iter().filter(|c| c.ch == ' ').count() + 1;
                                let pfull = kinds[li] & oracle::K_PFULL != 0;
                                let atab = kinds[li] & oracle::K_ATAB != 0;
                                let aligned = d.els[s0..e0].iter().any(|e| matches!(e, El::Code(Code::Center | Code::CenterDot | Code::FlushRight | Code::FlushRightDot)));
                                let body = !in_tbl[s0] && l.line_col.get(li).is_none_or(|c| c.is_none());
                                let font = if mono { "mono" } else { "prop" };
                                let mut classes: Vec<String> = vec![];
                                if over > 2 && words > 1 {
                                    let place = if body { "body" } else { "table or column" };
                                    let kind = if atab { "aligned tab" } else if aligned { "centred or flush right text" } else if pfull { "Full" } else { "not Full" };
                                    classes.push(format!("past its right side: {place}, {kind}, {font}"));
                                    if q.0 > d.init.page_width {
                                        classes.push(format!("past the paper edge: {place}, {kind}, {font}"));
                                    }
                                }
                                // (Center and Right in plain body paragraphs: no indent, tab, margin or format code so far)
                                let para0 = (0..s0).rev().find(|&k| matches!(d.els[k], El::Code(Code::HRt | Code::HPg))).map_or(0, |k| k + 1);
                                let para_plain = !d.els[para0..e0].iter().any(|e| matches!(e, El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel | Code::LRMargin { .. } | Code::Fmt(_))));
                                if body && !aligned && !atab && para_plain && matches!(just, Justify::Center | Justify::Right) {
                                    let end = if line.term == crate::layout::LineEnd::Soft { q.0 } else { q.5 };
                                    let lm = d.els[..s0].iter().rev().find_map(|e| if let El::Code(Code::LRMargin { left, .. }) = e { Some(*left) } else { None }).unwrap_or(d.init.left);
                                    let how = if line.hyph { "hyphen of hyphenation" } else if e0 > s0 && matches!(d.els[e0 - 1], El::Ch('-') | El::Code(Code::HardHyphen)) { "typed hyphen" } else { "other" };
                                    if just == Justify::Right && end < line.right - 2 {
                                        classes.push(format!("Right: ends short of its right side, {how}, {font}"));
                                    }
                                    if just == Justify::Center && ((q.4 - lm) - (line.right - end)).abs() > 2 && q.4 >= lm - 2 && end <= line.right + 2 {
                                        classes.push(format!("Center: off centre, {how}, {font}"));
                                    }
                                }
                                if over > 2 && words == 1 {
                                    classes.push(format!("past its right side: one word, {font}"));
                                }
                                if q.1 < 0.0 {
                                    classes.push("a space printed backwards".to_string());
                                }
                                if q.2 < -0.25 {
                                    classes.push(format!("letters closer by more than a quarter{}", if body && !atab { ", ordinary body line" } else { "" }));
                                }
                                if q.3 > 0.5 {
                                    classes.push("letters apart by more than half".to_string());
                                }
                                if body && !aligned && !atab && pfull && line.term == crate::layout::LineEnd::Soft && over < -2 && !line.hyph && words > 1 {
                                    classes.push("Full, wrapped, short of its right side".to_string());
                                }
                                if only.is_some() && !classes.is_empty() {
                                    let codes: Vec<String> = d.els[s0.saturating_sub(3)..e0].iter().filter(|e| matches!(e, El::Code(_))).map(|e| format!("{e:?}").chars().take(50).collect()).collect();
                                    println!("{font} line {li} k{:04x} {:?} hyph {} right {} ends {} {classes:?} {codes:?} |{}|", kinds[li], line.term, line.hyph, line.right, q.0, line.cells.iter().map(|c| c.ch).collect::<String>());
                                }
                                for cl in classes {
                                    let e = map.entry(cl).or_default();
                                    e.0 += 1;
                                    e.1.insert(seed);
                                    if e.2.len() < 3 {
                                        e.2.push(format!("seed {seed} {font} line {li}: ends {} right {} sp {:.2} let {:.2}..{:.2} |{}|", q.0, line.right, q.1, q.2, q.3, line.cells.iter().map(|c| c.ch).collect::<String>()));
                                    }
                                }
                            }
                        }
                        seed += 8;
                    }
                    map
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all: M = Default::default();
    for p in parts {
        for (k, v) in p {
            let e = all.entry(k).or_default();
            e.0 += v.0;
            e.1.extend(v.1);
            e.2.extend(v.2);
        }
    }
    for (k, v) in &mut all {
        v.2.sort();
        println!("== {k}: {} lines in {} documents", v.0, v.1.len());
        for x in v.2.iter().take(4) {
            println!("   {x}");
        }
    }
}

/// A first row of one line kept at the foot of a page (it stands a little
/// below the bottom margin, as 5.1 prints it) and what is under it: the
/// lowest text of the row and the highest of a footer or of a footnote on
/// that page, for every number of lines in front of the table that keeps
/// the row.  (run by name with `--ignored --nocapture`)
#[test]
#[ignore]
fn a_kept_first_row_over_a_footer_or_a_footnote() {
    crate::dlg::set(false);
    for shape in 0..5 {
        for k in 30..100 {
            let mut d = Document::new();
            let foot = |txt: &str| c(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: t(txt) });
            match shape {
                0 => d.els.push(foot("Maria, footer")),
                1 => d.els.push(foot("Maria, footer\nof two lines")),
                2 => d.els.push(c(Code::Font(FontSpec { name: "Courier".to_string(), size_cpt: 800 }))),
                4 => d.els.push(c(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: [vec![c(Code::Font(FontSpec { name: "Courier".to_string(), size_cpt: 800 }))], t("Maria, small footer")].concat() })),
                _ => {}
            }
            if shape == 2 {
                d.els.push(foot("Maria, small footer"));
            }
            d.els.extend(vec![c(Code::HRt); k]);
            if shape == 3 {
                // a footnote in the line above the table
                d.els.extend(t("text"));
                d.els.push(c(Code::Note { kind: NoteKind::Foot, els: t("Maria, a footnote") }));
                d.els.push(c(Code::HRt));
            }
            let mut cell = 0;
            for e in crate::tables::new_table(2, 3, 7800) {
                let is = e == c(Code::Cell);
                d.els.push(e);
                if is {
                    d.els.extend(["a", "b", "c"].get(cell).unwrap_or(&"").chars().map(El::Ch));
                    cell += 1;
                }
            }
            let l = layout(&d, &MonoMetrics);
            let a = d.els.iter().position(|e| *e == El::Ch('a')).unwrap();
            let cc = d.els.iter().position(|e| *e == El::Ch('c')).unwrap();
            let (la, lc) = (&l.lines[l.line_of(a)], &l.lines[l.line_of(cc)]);
            if la.page != 1 || lc.page != 2 {
                continue;
            }
            let bottom = d.init.page_height - d.init.bottom;
            let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
            let row = pages[0].runs.iter().filter(|r| r.text == ['a']).map(|r| r.y).max().unwrap_or(0);
            let under: Vec<(i32, String)> = pages[0].runs.iter().filter(|r| r.text.iter().collect::<String>().contains("Maria") || r.text.iter().collect::<String>().contains("of two")).map(|r| (r.y, r.text.iter().collect())).collect();
            println!("shape {shape}, {k} lines: row line y {} h {} (bottom margin {bottom}), baseline {row}; under it {under:?}", la.y, la.height);
        }
    }
}

/// A Center or Right line that wraps where no space stands (behind a typed
/// hyphen, a hard hyphen, a soft hyphen, a dash, a slash) is placed by the
/// text that stays on it: up to the final check of round 2.0.14 its width
/// was taken with the letters of the next word that had still fitted, and
/// the line stood that much too far left.  Body and table cell, 10 pitch
/// and a proportional font, also with a size change in the line.
#[test]
fn a_center_or_right_line_that_wraps_behind_a_hyphen() {
    let big = |on: bool| if on { c(Code::AttrOn(Attr::Large)) } else { c(Code::AttrOff(Attr::Large)) };
    let joins: Vec<(&str, Vec<El>)> = vec![
        ("typed hyphen", t("-")),
        ("hard hyphen", vec![c(Code::HardHyphen)]),
        ("soft hyphen", vec![c(Code::SoftHyphen)]),
        ("dash", t("--")),
        ("slash", t("/")),
        ("hyphen in front of large text", [t("-"), vec![big(true)]].concat()),
        ("hyphen behind large text", [vec![big(true)], t("well"), vec![big(false)], t("-")].concat()),
    ];
    // the minimal document of the check: 1440..9000 and 1320..8880
    for (just, want) in [(Justify::Right, (1440, 9000)), (Justify::Center, (1320, 8880))] {
        let d = doc([vec![c(Code::Just(just))], t("Maria reads the letter twice and finds that it is the old well-knownxyz thing again, and so on.")].concat());
        let p = printed_in(&d, &MonoMetrics);
        assert_eq!((p[0].0, p[0].1), want, "{just:?}");
    }
    let metrics: [&dyn crate::layout::Metrics; 2] = [&MonoMetrics, &Times];
    for (mi, m) in metrics.iter().enumerate() {
        for (name, join) in &joins {
            for pad in 0..14 {
                for just in [Justify::Right, Justify::Center] {
                    for cell in [false, true] {
                        let mut text = t(&format!("{}Maria reads the letter twice and finds that it is the old well", "a ".repeat(pad)));
                        text.extend(join.clone());
                        text.extend(t("knownxyz"));
                        text.push(big(false));
                        text.extend(t(" thing again, and so on, well"));
                        text.extend(join.clone());
                        text.extend(t("knownxyz"));
                        text.push(big(false));
                        text.extend(t(" once more."));
                        let mut els = vec![];
                        if cell {
                            let mut done = false;
                            for e in crate::tables::new_table(1, 1, 7800) {
                                let is = e == c(Code::Cell);
                                els.push(e);
                                if is && !done {
                                    els.push(c(Code::Just(just)));
                                    els.extend(text.clone());
                                    done = true;
                                }
                            }
                        } else {
                            els.push(c(Code::Just(just)));
                            els.extend(text);
                        }
                        let d = doc(els);
                        let p = printed_in(&d, *m);
                        assert!(p.len() >= 2, "{name}");
                        let key = |x: &(i32, i32, Vec<(char, i32)>)| if just == Justify::Right { x.1 } else { x.0 + x.1 };
                        let first = key(&p[0]);
                        assert!(p.iter().all(|x| (key(x) - first).abs() <= 2), "{name}, metric {mi}, pad {pad}, {just:?}, cell {cell}: {:?}", p.iter().map(|x| (x.0, x.1, x.2.iter().map(|c| c.0).collect::<String>())).collect::<Vec<_>>());
                        if !cell {
                            assert!((first - if just == Justify::Right { 9000 } else { 10200 }).abs() <= 2, "{name}: {first}");
                        }
                    }
                }
            }
        }
    }
}
