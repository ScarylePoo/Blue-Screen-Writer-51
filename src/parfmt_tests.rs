//! Paragraph format from 6.x: paragraph margins, first line indent,
//! paragraph spacing, Full All Lines justification, End
//! Centering/Alignment and the dot leader character: layout, the page
//! that is printed, the file formats and the menus of both interfaces.

use crate::doc::*;
use crate::fmt::Fmt;
use crate::keys::{Func as F, Input};
use crate::layout::{layout, LineEnd, MonoMetrics};
use crate::ui::Wp;

fn c(f: Fmt) -> El {
    El::Code(Code::Fmt(f))
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { El::Code(Code::HRt) } else { El::Ch(ch) }).collect()
}

/// Letter paper, 1" margins, left justified, 10 pitch: columns of 0.1".
fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    (d.init.page_width, d.init.page_height, d.init.justify) = (10200, 13200, Justify::Left);
    (d.init.left, d.init.right, d.init.top, d.init.bottom) = (1200, 1200, 1200, 1200);
    d.els = els;
    d
}

fn has(d: &Document, f: &Fmt) -> bool {
    d.els.contains(&c(f.clone()))
}

fn para_doc() -> Document {
    let long = "word ".repeat(30);
    doc([vec![c(Fmt::ParaLeft(600)), c(Fmt::ParaRight(900)), c(Fmt::FirstIndent(360)), c(Fmt::ParaSpacing(150))], text(&long), text("\nsecond\nthird")].concat())
}

#[test]
fn paragraph_margins_and_first_line_indent_in_the_layout() {
    let d = para_doc();
    let l = layout(&d, &MonoMetrics);
    // the first line: left margin + adjustment + indent; the next ones without the indent
    assert_eq!(l.lines[0].caret_of(l.lines[0].start).1, 1200 + 600 + 360);
    assert_eq!(l.lines[0].term, LineEnd::Soft);
    assert_eq!(l.lines[1].caret_of(l.lines[1].start).1, 1800);
    // the right edge moved in
    assert_eq!(l.lines[0].right, 10200 - 1200 - 900);
    assert!(l.lines[0].cells.iter().all(|x| x.col < 81));
    // every paragraph starts with the indent again
    let second = l.lines.iter().find(|ln| d.els.get(ln.start) == Some(&El::Ch('s'))).unwrap();
    assert_eq!(second.caret_of(second.start).1, 2160);
    // on the text screen: columns of a tenth of an inch from the paper edge
    assert_eq!(l.lines[0].cells[0].col, 18);
    assert_eq!(l.lines[1].cells[0].col, 15);
}

#[test]
fn a_negative_first_line_indent_hangs_the_first_line_out() {
    let d = doc([vec![c(Fmt::ParaLeft(600)), c(Fmt::FirstIndent(-300))], text(&"word ".repeat(30))].concat());
    let l = layout(&d, &MonoMetrics);
    assert_eq!(l.lines[0].caret_of(l.lines[0].start).1, 1500);
    assert_eq!(l.lines[1].caret_of(l.lines[1].start).1, 1800);
}

#[test]
fn paragraph_spacing_is_room_after_the_last_line_of_a_paragraph() {
    let d = para_doc();
    let l = layout(&d, &MonoMetrics);
    let soft = l.lines.iter().find(|ln| ln.term == LineEnd::Soft).unwrap().height;
    let hard = l.lines.iter().find(|ln| ln.term == LineEnd::Hard).unwrap();
    assert_eq!(hard.height, soft * 3 / 2);
    // the next paragraph starts that much lower
    let k = l.lines.iter().position(|ln| ln.term == LineEnd::Hard).unwrap();
    assert_eq!(l.lines[k + 1].y - l.lines[k].y, soft * 3 / 2);
    // without the code a hard return line is as high as any other
    let plain = layout(&doc(text("a\nb")), &MonoMetrics);
    assert_eq!(plain.lines[0].height, soft);
}

#[test]
fn end_centering_lets_text_begin_at_the_centre() {
    let d = doc([vec![El::Code(Code::Center), c(Fmt::EndCenter)], text("abc")].concat());
    let l = layout(&d, &MonoMetrics);
    // the middle of the line: 4.25" from the paper edge
    assert_eq!(l.lines[0].caret_of(2).1, 5100);
    assert_eq!(l.lines[0].cells[0].ch, 'a');
    assert_eq!(l.lines[0].cells[0].col, 42);
    // without the code the text is centred around the middle
    let d = doc([vec![El::Code(Code::Center)], text("abc")].concat());
    let l = layout(&d, &MonoMetrics);
    assert!(l.lines[0].cells[0].col < 42);
    // centred text before the code stays centred, what follows goes on from there
    let d = doc([vec![El::Code(Code::Center)], text("ab"), vec![c(Fmt::EndCenter)], text("cd")].concat());
    let l = layout(&d, &MonoMetrics);
    let cols: Vec<i32> = l.lines[0].cells.iter().map(|x| x.col).collect();
    assert_eq!(cols, [41, 42, 43, 44]);
}

#[test]
fn dot_leader_character_and_spaces() {
    let leader = |f: Option<Fmt>| {
        let d = doc([f.map(c).into_iter().collect(), text("aa"), vec![El::Code(Code::FlushRightDot)], text("b")].concat());
        let l = layout(&d, &MonoMetrics);
        // (the line as the screen shows it, blank columns too)
        let mut row = vec![' '; 90];
        for x in &l.lines[0].cells {
            row[x.col as usize] = x.ch;
        }
        (row.iter().collect::<String>().trim().to_string(), crate::page::build_pages(&d, &l, &MonoMetrics))
    };
    // (5.1 interface: the dots on the columns real 5.1 uses)
    crate::dlg::set(false);
    // without the code: a dot and a blank, as real 5.1 and 6.2 (round 2.0.10)
    let (plain, _) = leader(None);
    assert!(plain.contains(". . . .") && !plain.contains(".."), "{plain}");
    let (dash, pages) = leader(Some(Fmt::DotLeader { ch: '-', spaces: 1 }));
    assert!(dash.contains("- - - -") && !dash.contains('.') && !dash.contains("--"), "{dash}");
    // the dash before the text that is flush right stands a column before it
    assert!(dash.ends_with("-b"), "{dash}");
    // printed: dashes, each as wide as a dash and a space
    let run = pages[0].runs.iter().find(|r| r.text.first() == Some(&'-')).expect("a run of dashes");
    assert!(run.text.len() > 10 && run.text.iter().all(|x| *x == '-'));
    assert!(run.adv.iter().all(|w| *w == 240));
    let (wide, _) = leader(Some(Fmt::DotLeader { ch: '*', spaces: 2 }));
    assert!(wide.contains("*  *  *") && wide.ends_with("*  b"), "{wide}");
}

#[test]
fn full_all_lines_stretches_the_last_line_too() {
    let end_of = |j: Justify| {
        let mut d = doc(text(&format!("{}\nlast line here\n", "word ".repeat(20).trim_end())));
        d.init.justify = j;
        let l = layout(&d, &MonoMetrics);
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        let y = pages[0].runs.iter().filter(|r| r.text.contains(&'l')).map(|r| r.y).max().unwrap();
        pages[0].runs.iter().filter(|r| r.y == y).map(|r| r.x + r.adv.iter().sum::<i32>()).max().unwrap()
    };
    // "last line here": 14 characters from the left margin
    assert_eq!(end_of(Justify::Full), 1200 + 14 * 120);
    assert_eq!(end_of(Justify::FullAll), 10200 - 1200);
    assert_eq!(Justify::FullAll.name(), "Full, All Lines");
    // the code at the start of a one-line paragraph counts for that line
    let d = doc([vec![El::Code(Code::Just(Justify::FullAll))], text("two words\n")].concat());
    let l = layout(&d, &MonoMetrics);
    let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
    assert_eq!(pages[0].runs.iter().map(|r| r.x + r.adv.iter().sum::<i32>()).max(), Some(9000));
}

#[test]
fn reveal_codes_names_and_the_stream() {
    for (f, name) in [
        (Fmt::ParaLeft(600), "[Lft Mar Adj:0.5\"]"),
        (Fmt::ParaRight(900), "[Rgt Mar Adj:0.75\"]"),
        (Fmt::FirstIndent(-300), "[First Ln Ind:-0.25\"]"),
        (Fmt::ParaSpacing(150), "[Para Spacing:1.5]"),
        (Fmt::ParaSpacing(200), "[Para Spacing:2.0]"),
        (Fmt::EndCenter, "[End Cntr/Align]"),
        (Fmt::DotLeader { ch: '-', spaces: 2 }, "[Dot Lead Char:-,2]"),
    ] {
        assert_eq!(f.reveal(), name);
        assert_eq!(Fmt::from_stream(&f.to_stream()), Some(f.clone()));
        let code = Code::Fmt(f);
        assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&code)), Some(code));
    }
    let j = Code::Just(Justify::FullAll);
    assert_eq!(crate::reveal::code_text(&j), "[Just:Full, All Lines]");
    assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&j)), Some(j));
}

// ---------------------------------------------------------------- files

fn all_codes() -> Document {
    let mut els = vec![c(Fmt::ParaLeft(600)), c(Fmt::ParaRight(900)), c(Fmt::FirstIndent(360)), c(Fmt::ParaSpacing(150))];
    els.extend(text("one\n"));
    els.push(El::Code(Code::Just(Justify::FullAll)));
    els.extend(text("two\n"));
    els.push(c(Fmt::DotLeader { ch: '-', spaces: 2 }));
    els.extend(text("aa"));
    els.push(El::Code(Code::FlushRightDot));
    els.extend(text("b\n"));
    els.extend([El::Code(Code::Center), c(Fmt::EndCenter)]);
    els.extend(text("ctr\n"));
    els.push(c(Fmt::FirstIndent(-300)));
    els.extend(text("neg"));
    doc(els)
}

#[test]
fn wpd_keeps_every_code() {
    let d = all_codes();
    let (bytes, lost) = crate::fmt_wp6w::report(&d);
    assert!(lost.is_empty(), "{lost:?}");
    let b = crate::fmt_wp6::read(&bytes).unwrap();
    for f in [Fmt::ParaLeft(600), Fmt::ParaRight(900), Fmt::FirstIndent(360), Fmt::ParaSpacing(150), Fmt::DotLeader { ch: '-', spaces: 2 }, Fmt::EndCenter, Fmt::FirstIndent(-300)] {
        assert!(has(&b, &f), "{f:?} in {:?}", b.els);
    }
    assert!(b.els.contains(&El::Code(Code::Just(Justify::FullAll))));
    // the end of centering stands behind its [Center]
    let k = b.els.iter().position(|e| *e == c(Fmt::EndCenter)).unwrap();
    assert_eq!(b.els[k - 1], El::Code(Code::Center));
}

/// The codes as WordPerfect 6.2 wrote them (Margins 5 to 8, Justification
/// 5, Character 3, Other 4), cut from a file it saved.
#[test]
fn wpd_of_the_real_program_is_read() {
    let hex = "d3 0b 0e 00 00 02 00 68 01 00 00 0e 00 d3 d3 0c 0e 00 00 02 00 58 02 00 00 0e 00 d3 d3 0d 0e 00 00 02 00 84 03 00 00 0e 00 d3 \
               d3 0a 12 00 00 04 00 00 80 01 00 00 00 01 00 12 00 d3 78 cc \
               d3 05 0c 00 00 01 00 04 00 0c 00 d3 74 cc \
               d4 1e 10 00 00 03 00 2d 00 01 2e 00 01 10 00 d4 61 cc \
               e0 40 10 00 00 00 00 56 13 29 00 56 13 10 00 e0 89 63 cc \
               d3 0b 0e 00 00 02 00 d4 fe 68 01 0e 00 d3 6e cc";
    let body: Vec<u8> = hex.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect();
    let d = crate::fmt_wp6::read(&crate::fmt_wp6::tests::build(&[], &body)).unwrap();
    let rc: String = d.els.iter().map(|e| match e {
        El::Ch(ch) => ch.to_string(),
        El::Code(code) => crate::reveal::code_text(code),
    }).collect();
    assert_eq!(
        rc,
        "[First Ln Ind:0.3\"][Lft Mar Adj:0.5\"][Rgt Mar Adj:0.75\"][Para Spacing:1.5]x[HRt][Just:Full, All Lines]t[HRt][Dot Lead Char:-,1]a[HRt][Center][End Cntr/Align]c[HRt][First Ln Ind:-0.25\"]n"
    );
}

#[test]
fn wp5_writes_margins_for_the_adjustments_and_reports_the_rest() {
    let d = all_codes();
    let (bytes, lost) = crate::wp5w::report(&d);
    let lost = lost.join("; ");
    for what in ["paragraph margin adjustments (written as left and right margins)", "first line indent", "paragraph spacing", "end of centering/alignment", "dot leader character", "Full, All Lines justification (written as Full)"] {
        assert!(lost.contains(what), "{what}: {lost}");
    }
    let b = crate::wp5::read(&bytes).unwrap();
    assert!(b.els.contains(&El::Code(Code::LRMargin { left: 1800, right: 2100 })), "{:?}", b.els);
    assert!(b.els.contains(&El::Code(Code::Just(Justify::Full))));
    assert_eq!(b.els.iter().filter(|e| matches!(e, El::Ch(_))).count(), d.els.iter().filter(|e| matches!(e, El::Ch(_))).count());
}

#[test]
fn docx_has_indents_spacing_and_distribute() {
    let d = all_codes();
    let mut parts = crate::docx::Parts::default();
    let x = crate::docx::document_xml(&d, &mut parts);
    // 0.5" and 0.75" = 720 and 1080 twips, first line 0.3" = 432; half a line of 12 points = 120
    assert!(x.contains("<w:ind w:left=\"720\" w:right=\"1080\" w:firstLine=\"432\"/>"), "{x}");
    assert!(x.contains("w:after=\"120\""), "{x}");
    assert!(x.contains("<w:jc w:val=\"distribute\"/>"), "{x}");
    assert!(x.contains("w:hanging=\"360\""), "{x}");
    // read as a file of another program (no private stream)
    let r = crate::docx::parse_document_xml(&x, None);
    assert!(has(&r, &Fmt::FirstIndent(360)), "{:?}", r.els);
    assert!(has(&r, &Fmt::ParaSpacing(150)));
    assert!(r.els.contains(&El::Code(Code::Just(Justify::FullAll))));
    // our own file: every code as it was
    let b = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!(b.els, d.els);
}

#[test]
fn rtf_has_indents_and_spacing() {
    let d = all_codes();
    let x = crate::export::to_rtf(&d);
    assert!(x.contains("\\li720\\ri1080") && x.contains("\\fi432") && x.contains("\\sa120") && x.contains("\\qd"), "{x}");
    let r = crate::rtf::read(x.as_bytes()).unwrap();
    assert!(has(&r, &Fmt::FirstIndent(360)), "{:?}", r.els);
    assert!(has(&r, &Fmt::ParaSpacing(150)));
    assert!(r.els.contains(&El::Code(Code::Just(Justify::FullAll))));
}

#[test]
fn odt_has_indents_and_spacing() {
    let d = all_codes();
    let r = crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap();
    assert!(has(&r, &Fmt::FirstIndent(360)), "{:?}", r.els);
    assert!(has(&r, &Fmt::ParaSpacing(150)));
    assert!(r.els.contains(&El::Code(Code::Just(Justify::FullAll))));
    // the adjustments are margins there
    assert!(r.els.contains(&El::Code(Code::LRMargin { left: 1800, right: 2100 })), "{:?}", r.els);
}

// ---------------------------------------------------------------- menus

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|x| x.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        match ch {
            '\n' => wp.input(Input::Func(F::Enter)),
            ch => wp.input(Input::Char(ch)),
        };
    }
}

fn open(boxes: bool, typed: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    if boxes {
        wp.settings.interface = "62".into();
    }
    keys(&mut wp, typed);
    wp
}

fn fmts(wp: &Wp) -> Vec<Fmt> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Fmt(f)) = e { Some(f.clone()) } else { None }).collect()
}

#[test]
fn the_margins_box_of_6_2_sets_the_paragraph_margins() {
    let mut wp = open(true, "first\nsecond");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "2");
    let s = screen(&wp);
    for want in ["Margin Format", "5. Left Margin Adjustment", "6. Right Margin Adjustment", "7. First Line Indent", "8. Paragraph Spacing"] {
        assert!(s.contains(want), "no {want} in\n{s}");
    }
    keys(&mut wp, "50.5\n60.75\n7-0.25\n81.5\n");
    let s = screen(&wp);
    assert!(s.contains("0.5\"") && s.contains("0.75\"") && s.contains("-0.25\"") && s.contains("1.5"), "{s}");
    wp.input(Input::Func(F::Exit));
    // the codes stand at the start of the paragraph the cursor is in
    let els = &wp.ed_ref().doc.els;
    let k = els.iter().position(|e| *e == El::Code(Code::HRt)).unwrap();
    let lead: Vec<&El> = els[k + 1..].iter().take_while(|e| matches!(e, El::Code(_))).collect();
    assert_eq!(lead.len(), 4, "{els:?}");
    // (in the order of the menu)
    let want: Vec<El> = [Fmt::ParaLeft(600), Fmt::ParaRight(900), Fmt::FirstIndent(-300), Fmt::ParaSpacing(150)].into_iter().map(c).collect();
    assert_eq!(lead, want.iter().collect::<Vec<_>>());
    // setting one again changes its code
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "251\n");
    crate::dlg::set(false);
    let f = fmts(&wp);
    assert_eq!(f.iter().filter(|x| matches!(x, Fmt::ParaLeft(_))).count(), 1);
    assert!(f.contains(&Fmt::ParaLeft(1200)));
}

#[test]
fn the_other_boxes_of_6_2() {
    // Line, 2 Justification, 5 Full, All Lines
    let mut wp = open(true, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "12");
    assert!(screen(&wp).contains("( ) Full, All Lines"), "{}", screen(&wp));
    keys(&mut wp, "5");
    assert!(wp.ed_ref().doc.els.contains(&El::Code(Code::Just(Justify::FullAll))));
    // Character, 3 Dot Leader Character
    let mut wp = open(true, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "6");
    let s = screen(&wp);
    assert!(s.contains("3. Dot Leader Character") && s.contains("Spaces Between Dots"), "{s}");
    keys(&mut wp, "3-\n2\n");
    assert!(fmts(&wp).contains(&Fmt::DotLeader { ch: '-', spaces: 2 }), "{:?}", fmts(&wp));
    // Other, 4 End Centering/Alignment
    let mut wp = open(true, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "7");
    assert!(screen(&wp).contains("4. [ ] End Centering/Alignment"), "{}", screen(&wp));
    keys(&mut wp, "4");
    assert!(screen(&wp).contains("4. [X] End Centering/Alignment"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    assert!(fmts(&wp).contains(&Fmt::EndCenter));
    crate::dlg::set(false);
}

#[test]
fn the_5_1_menus_have_them_as_extras() {
    // Format, Line, P Paragraph Margins
    let mut wp = open(false, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("Paragraph Margins"), "{}", screen(&wp));
    keys(&mut wp, "p");
    let s = screen(&wp);
    assert!(s.contains("Format: Paragraph Margins") && s.contains("First Line Indent"), "{s}");
    keys(&mut wp, "30.3\n");
    assert!(fmts(&wp).contains(&Fmt::FirstIndent(360)));
    // Format, Line, 3 Justification: a fifth choice
    let mut wp = open(false, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "135");
    assert!(wp.ed_ref().doc.els.contains(&El::Code(Code::Just(Justify::FullAll))));
    // Format, Other: E and T
    let mut wp = open(false, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "4");
    let s = screen(&wp);
    assert!(s.contains("End Centering/Alignment") && s.contains("Dot Leader Character"), "{s}");
    keys(&mut wp, "t*\n1\n");
    assert!(fmts(&wp).contains(&Fmt::DotLeader { ch: '*', spaces: 1 }), "{:?}", fmts(&wp));
    // with the extras hidden the 5.1 menus are those of 5.1
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "1");
    assert!(!screen(&wp).contains("Paragraph Margins"));
    wp.input(Input::Func(F::Cancel));
    keys(&mut wp, "4");
    let s = screen(&wp);
    assert!(!s.contains("End Centering") && !s.contains("Dot Leader"), "{s}");
    crate::dlg::set_extras(true);
}

/// Auto Code Placement (Work Like, `codes`) also moves the paragraph and
/// page codes of 6.x that are `Fmt` codes; other codes stay at the cursor.
#[test]
fn auto_code_placement_moves_the_6_x_paragraph_and_page_codes() {
    use crate::fmt::NumOp;
    let mut wp = Wp::new(80, 25);
    let e = wp.ed();
    for ch in "one".chars() {
        e.insert_char(ch);
    }
    e.insert_code(Code::HRt);
    for ch in "two".chars() {
        e.insert_char(ch);
    }
    let mut s = crate::settings::Settings::default();
    crate::compat::set(&mut s, "codes", true);
    crate::compat::load(&s);
    // a paragraph code goes to the start of the paragraph
    e.insert_code(Code::Fmt(Fmt::LnHeight(Some(200))));
    assert_eq!((&e.doc.els[4], e.cursor, e.doc.els.len()), (&c(Fmt::LnHeight(Some(200))), 8, 8));
    // another kind stands beside it, the same kind replaces it
    e.insert_code(Code::Fmt(Fmt::HZone { left: 8, right: 3 }));
    assert_eq!((e.doc.els.len(), e.cursor), (9, 9));
    e.insert_code(Code::Fmt(Fmt::LnHeight(None)));
    assert_eq!(e.doc.els.len(), 9);
    assert!(e.doc.els[4..6].contains(&c(Fmt::LnHeight(None))) && e.doc.els[4..6].contains(&c(Fmt::HZone { left: 8, right: 3 })));
    // a page code goes to the top of the page
    e.insert_code(Code::Fmt(Fmt::CenterPages(true)));
    assert_eq!((&e.doc.els[0], e.cursor), (&c(Fmt::CenterPages(true)), 10));
    // (behind the one placed before, as the real 6.2 orders them)
    e.insert_code(Code::Fmt(Fmt::PgNum { which: 2, op: NumOp::Set(3) }));
    assert_eq!((&e.doc.els[1], e.cursor), (&c(Fmt::PgNum { which: 2, op: NumOp::Set(3) }), 11));
    // a number shown in the text stays where the cursor is
    e.insert_code(Code::Fmt(Fmt::PgNum { which: 2, op: NumOp::Disp }));
    assert_eq!((&e.doc.els[11], e.cursor), (&c(Fmt::PgNum { which: 2, op: NumOp::Disp }), 12));
    crate::compat::load(&crate::settings::Settings::default());
}

/// Auto Code Placement, as the real 6.2 does it (captures fxa1 to fxa3):
/// with the cursor in the middle of the second paragraph, Center Page, the
/// top margin, Suppress and the page number position all go to the top of
/// the page, the newer code in front (`[Top Mar][Cntr Cur Pg]xfirst para`);
/// on a second page they go behind the page break.
#[test]
fn auto_code_placement_puts_page_codes_at_the_top_of_the_page() {
    let typed = |text: &str| {
        let mut wp = Wp::new(80, 25);
        for ch in text.chars() {
            wp.input(match ch {
                '\n' => Input::Func(F::Enter),
                '\u{c}' => Input::Func(F::HardPage),
                ch => Input::Char(ch),
            });
        }
        for _ in 0..4 {
            wp.input(Input::Func(F::Left));
        }
        wp
    };
    let mut s = crate::settings::Settings::default();
    crate::compat::set(&mut s, "codes", true);
    crate::compat::load(&s);
    let mut wp = typed("xfirst para\nsecond para word");
    let e = wp.ed();
    e.insert_code(Code::CenterPage);
    e.insert_code(Code::TBMargin { top: 2400, bottom: 1200 });
    assert_eq!(e.doc.els[..3], [El::Code(Code::TBMargin { top: 2400, bottom: 1200 }), El::Code(Code::CenterPage), El::Ch('x')]);
    e.insert_code(Code::Suppress(1));
    e.insert_code(Code::PageNumberPos(6));
    assert!(e.doc.els[..4].iter().all(|x| matches!(x, El::Code(_))) && e.doc.els[4] == El::Ch('x'));
    // the cursor stays in its word
    assert_eq!(e.doc.els[e.cursor], El::Ch('w'));
    // on page 2: behind the hard page break, not at the start of the paragraph
    let mut wp = typed("xfirst para\u{c}page two\nsecond para word");
    let e = wp.ed();
    let brk = e.doc.els.iter().position(|x| *x == El::Code(Code::HPg)).unwrap();
    e.insert_code(Code::PageNumberPos(6));
    assert_eq!(e.doc.els[brk + 1], El::Code(Code::PageNumberPos(6)));
    assert_eq!(e.doc.els[brk + 2], El::Ch('p'));
    // the 5.1 way: at the cursor
    crate::compat::load(&crate::settings::Settings::default());
    let mut wp = typed("xfirst para\nsecond para word");
    let e = wp.ed();
    let at = e.cursor;
    e.insert_code(Code::CenterPage);
    assert_eq!(e.doc.els[at], El::Code(Code::CenterPage));
}
