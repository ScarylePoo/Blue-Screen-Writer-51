//! Redline Method and Redline Character: the document option, the
//! character printed in the margin, the boxes of both interfaces and the
//! files that keep them.

use crate::doc::*;
use crate::fmt::DocOpts;
use crate::keys::{Func as F, Input};
use crate::layout::{layout, MonoMetrics};
use crate::ui::Wp;

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { El::Code(Code::HRt) } else { El::Ch(ch) }).collect()
}

fn red(s: &str) -> Vec<El> {
    [vec![El::Code(Code::AttrOn(Attr::Redline))], text(s), vec![El::Code(Code::AttrOff(Attr::Redline))]].concat()
}

/// Letter paper, 1" margins, left justified.
fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    (d.init.page_width, d.init.page_height, d.init.justify) = (10200, 13200, Justify::Left);
    (d.init.left, d.init.right, d.init.top, d.init.bottom) = (1200, 1200, 1200, 1200);
    d.els = els;
    d
}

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

fn hx(s: &str) -> Vec<u8> {
    let h: Vec<u8> = s.bytes().filter(|b| b.is_ascii_hexdigit()).collect();
    h.chunks(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect()
}

/// The marks in the margin of every page: (page, x, y) of the runs that
/// hold only `ch`.
fn marks(d: &Document, ch: char) -> Vec<(u32, i32, i32)> {
    let l = layout(d, &MonoMetrics);
    let pages = crate::page::build_pages(d, &l, &MonoMetrics);
    pages.iter().flat_map(|p| p.runs.iter().filter(|r| r.text == vec![ch]).map(|r| (p.number, r.x, r.y)).collect::<Vec<_>>()).collect()
}

/// The baselines of the runs that start with `ch` (the text of a line).
fn baseline_of(d: &Document, ch: char) -> i32 {
    let l = layout(d, &MonoMetrics);
    let pages = crate::page::build_pages(d, &l, &MonoMetrics);
    pages.iter().flat_map(|p| p.runs.iter()).find(|r| r.text.first() == Some(&ch)).unwrap().y
}

#[test]
fn the_options_line_keeps_method_and_character() {
    let mut o = DocOpts { redline: 3, redline_char: '*', ..DocOpts::default() };
    let line = o.to_line();
    assert!(line.ends_with("|42"), "{line}");
    assert_eq!(DocOpts::from_line(line.strip_prefix("#opts|").unwrap()), o);
    assert_eq!(o.redline_name(), "Right");
    // the bar itself is not taken for the separator
    o.redline_char = '|';
    assert_eq!(DocOpts::from_line(o.to_line().strip_prefix("#opts|").unwrap()), o);
    // an older line without the character: the bar
    let old = DocOpts::from_line("2|1|120|0|0|");
    assert_eq!((old.redline, old.redline_char), (2, '|'));
    let older = DocOpts::from_line("1|1|120|0");
    assert_eq!((older.redline, older.redline_char), (1, '|'));
    assert_eq!(DocOpts::default().redline_char, '|');
    // the whole document stream
    let mut d = Document::from_text("x");
    d.opts.redline = 3;
    d.opts.redline_char = '>';
    let r = crate::stream::read(&crate::stream::write(&d)).unwrap();
    assert_eq!((r.opts.redline, r.opts.redline_char), (3, '>'));
}

/// Line 1 redlined, line 2 not, a page break, line 3 redlined.
fn two_pages(method: u8, ch: char) -> Document {
    let mut d = doc([red("aaa"), text("\nbbb"), vec![El::Code(Code::HPg)], text("cc "), red("ddd")].concat());
    d.opts.redline = method;
    d.opts.redline_char = ch;
    d
}

#[test]
fn the_character_stands_in_the_margin_beside_redlined_lines() {
    let left_of = |x: i32| x < 1200 - 100;
    let right_of = |x: i32| x >= 10200 - 1200 + 100;
    // Left: on both pages, left of the text, on the baseline of the line
    let d = two_pages(1, '|');
    let m = marks(&d, '|');
    assert_eq!(m.len(), 2, "{m:?}");
    assert!(m.iter().all(|(_, x, _)| left_of(*x) && *x > 600), "{m:?}");
    assert_eq!((m[0].0, m[1].0), (1, 2));
    assert_eq!(m[0].2, baseline_of(&d, 'a'));
    assert_eq!(m[1].2, baseline_of(&d, 'c'));
    // Right: on both pages, right of the text
    let m = marks(&two_pages(3, '|'), '|');
    assert_eq!(m.len(), 2, "{m:?}");
    assert!(m.iter().all(|(_, x, _)| right_of(*x) && *x < 10200 - 600), "{m:?}");
    // Alternating: the odd page 1 at the right, the even page 2 at the left
    let m = marks(&two_pages(2, '|'), '|');
    assert_eq!(m.len(), 2, "{m:?}");
    assert!(m[0].0 == 1 && right_of(m[0].1), "{m:?}");
    assert!(m[1].0 == 2 && left_of(m[1].1), "{m:?}");
    // another character
    let m = marks(&two_pages(1, '*'), '*');
    assert_eq!(m.len(), 2, "{m:?}");
    assert!(marks(&two_pages(1, '*'), '|').is_empty());
    // printer dependent: no mark, and no thin rule either
    let d = two_pages(0, '|');
    assert!(marks(&d, '|').is_empty());
    let l = layout(&d, &MonoMetrics);
    assert!(crate::page::build_pages(&d, &l, &MonoMetrics).iter().all(|p| p.rules.is_empty()));
    // no redlined text: no mark
    let mut d = doc(text("aaa\nbbb"));
    d.opts.redline = 1;
    assert!(marks(&d, '|').is_empty());
}

#[test]
fn the_document_box_of_6_2_sets_method_and_character() {
    let mut wp = open(true, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "4");
    let s = screen(&wp);
    assert!(s.contains("5. Redline Method") && s.contains("6. Redline Character:"), "{s}");
    keys(&mut wp, "5");
    let s = screen(&wp);
    assert!(["Printer Dependent", "Left", "Alternating", "Right"].iter().all(|m| s.contains(m)), "{s}");
    keys(&mut wp, "4");
    assert_eq!(wp.ed_ref().doc.opts.redline, 3);
    keys(&mut wp, "6*\n");
    assert_eq!(wp.ed_ref().doc.opts.redline_char, '*');
    // nothing typed: the bar
    keys(&mut wp, "6");
    wp.input(Input::Func(F::Backspace));
    keys(&mut wp, "\n");
    let o = wp.ed_ref().doc.opts.clone();
    crate::dlg::set(false);
    assert_eq!((o.redline, o.redline_char), (3, '|'));
}

#[test]
fn the_5_1_menu_asks_for_the_character_and_has_right_as_an_extra() {
    let mut wp = open(false, "text");
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "34");
    let s = screen(&wp);
    assert!(s.contains("Alternating") && s.contains("Right"), "{s}");
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("Redline character: |"), "{}", screen(&wp));
    keys(&mut wp, "#\n");
    assert_eq!((wp.ed_ref().doc.opts.redline, wp.ed_ref().doc.opts.redline_char), (1, '#'));
    // Right (the extra), then the character again
    keys(&mut wp, "44");
    assert!(screen(&wp).contains("Redline character: #"), "{}", screen(&wp));
    keys(&mut wp, "\n");
    assert_eq!((wp.ed_ref().doc.opts.redline, wp.ed_ref().doc.opts.redline_char), (3, '#'));
    // printer dependent asks nothing
    keys(&mut wp, "41");
    assert!(!screen(&wp).contains("Redline character"), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.opts.redline, 0);
    // with the extras hidden: the three methods of 5.1
    crate::dlg::set_extras(false);
    let mut wp = Wp::new(80, 25);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "34");
    let s = screen(&wp);
    keys(&mut wp, "4");
    let o = wp.ed_ref().doc.opts.redline;
    crate::dlg::set_extras(true);
    assert!(s.contains("Alternating") && !s.contains("Right"), "{s}");
    assert_eq!(o, 0);
}

#[test]
fn docx_round_trip() {
    let mut d = two_pages(3, '*');
    let b = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!((b.opts.redline, b.opts.redline_char), (3, '*'));
    d.opts.redline = 2;
    d.opts.redline_char = '|';
    let b = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
    assert_eq!((b.opts.redline, b.opts.redline_char), (2, '|'));
}

// Saved by the real 6.2: the document "x", Redline Method Alternating
// (the bar); and Right with the character "*".
const ALTERNATING: &str = "\
    ff57504331030000010a0201000000000200100000000000000000000000000901000000060000004b02000009250100000006000000f0000000082301000000\
    0f010000f600000000550100000018000000050200000b3002000000280000001d02000000090100000006000000450200000801010000000c00000051020000\
    080201000000100000005d020000083201000000180000006d020000083401000000140000008502000009290100000004000000990200000820010000001900\
    00009d0200000822010000007b000000b60200000000000000000000000000000000000000000000000000000000000001000400580200010000000000000000\
    00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
    00000000000000000000000000000000000000000000000000000000000000110000000000000000000000000000000000000000000000000000000000000000\
    00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
    00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
    00000000003c00141e0c178c0a000001390100706000280500001000000100000004002800000000000000000000000000000000000000011302002400a10000\
    00a1000000ffffc8360000ffff48360000020000005e010000263400000e237c007800010201000300000000004c004900420052004100520059002e00530054\
    00590000000000000000000000000000000000000000000000010000003c00141e0c178c0a00000139010070600028050000100000000000ffff7a004e007800\
    780078002c0101002c01010000000058027800555effffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
    ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffdd0a10008301050003000200211000\
    dddd0b0b00030000570b00dd78f1020200f1d4250d008001060000000d00d4f1020300f1d4250d008001010000000d00d4f1030300f1f1030200f1";
const RIGHT_STAR: &str = "\
    ff57504337030000010a0201000000000200100000000000000000000000000900000100060000004b02000009250100000006000000f0000000082301000000\
    0f010000f600000000550100000018000000050200000b3002000000280000001d02000000090100000006000000450200000009010000000600000051020000\
    0801010000000c0000005702000008020100000010000000630200000832010000001800000073020000083401000000140000008b0200000929010000000400\
    00009f02000008200100000019000000a30200000822010000007b000000bc020000000000000000000000000000000001000400580200010000000000000000\
    00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
    00000000000000000000000000000000000000000000000000000000000000110000000000000000000000000000000000000000000000000000000000000000\
    00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
    00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
    00000000003c00141e0c178c0a000001390100706000280500001000000100000004002800000000000000000000000000000000000000011302002400a10000\
    00a1000000ffff48360000ffffc8360000ffffc8360000020000005e010000263400000a232a007800010201000500000000004c004900420052004100520059\
    002e0053005400590000000000000000000000000000000000000000000000010000003c00141e0c178c0a00000139010070600028050000100000000000ffff\
    7a004e007800780078002c0101002c01010000000058027800555effffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
    ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffdd0a10008301050003\
    000200211000dddd0b0b00030000570b00dd78f1000400f1d4250d008001010000000d00d4f1010400f1f1020400f1d4250d008001070000000d00d4f1020500\
    f1d4250d008001060000000d00d4f1030500f1f1030400f1";

/// Where the document-format packet of a 6.x file starts (its first
/// bytes: method, 0x23, the character, 0x78 0 1 2 1).
fn doc_format_at(b: &[u8]) -> usize {
    (1..b.len() - 7).find(|&i| b[i] == 0x23 && b[i + 3..i + 7] == [0x78, 0, 1, 2]).unwrap() - 1
}

#[test]
fn files_of_the_real_6_2_and_ours() {
    let a = hx(ALTERNATING);
    let d = crate::fmt_wp6::read(&a).unwrap();
    assert_eq!((d.opts.redline, d.opts.redline_char), (2, '|'));
    let r = hx(RIGHT_STAR);
    let d = crate::fmt_wp6::read(&r).unwrap();
    assert_eq!((d.opts.redline, d.opts.redline_char), (3, '*'));
    // the first bytes of the packet in the files of the real 6.2 with
    // Printer Dependent, Left (the bar) and Left with "*"
    let k = doc_format_at(&a);
    assert_eq!(&a[k..k + 4], &[0x0e, 0x23, 0x7c, 0x00]);
    for (packet, want) in [([0x08, 0x23, 0x7c, 0x00], (0, '|')), ([0x0c, 0x23, 0x7c, 0x00], (1, '|')), ([0x0c, 0x23, 0x2a, 0x00], (1, '*'))] {
        let mut f = a.clone();
        f[k..k + 4].copy_from_slice(&packet);
        let d = crate::fmt_wp6::read(&f).unwrap();
        assert_eq!((d.opts.redline, d.opts.redline_char), want, "{packet:02x?}");
    }
    // what we write: the same bytes, and back
    for (method, ch, first) in [(0u8, '|', 0x08u8), (1, '|', 0x0c), (2, '|', 0x0e), (3, '*', 0x0a), (1, '>', 0x0c)] {
        let mut d = two_pages(method, ch);
        d.opts.redline_char = ch;
        let (b, _) = crate::fmt_wp6w::report(&d);
        let k = doc_format_at(&b);
        assert_eq!(&b[k..k + 4], &[first, 0x23, ch as u8, 0x00], "{method}");
        let back = crate::fmt_wp6::read(&b).unwrap();
        assert_eq!((back.opts.redline, back.opts.redline_char), (method, ch));
    }
}
