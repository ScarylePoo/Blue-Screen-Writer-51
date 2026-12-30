//! Printing as 5.1 prints its own PRINTER.TST (GitHub issue #9): footnotes
//! below the text when a [T/B Mar] code sets the margins, graphics lines
//! that stack into one bar, word spacing that shrinks to take in a word,
//! the hyphen of a soft hyphen at a line end, [Ln Spacing] before the
//! [HRt] of a line, [Date] codes, and symbols the font lacks.

use crate::doc::*;
use crate::layout::{MonoMetrics, layout};
use crate::page::{Run, build_pages};

fn text(s: &str) -> Vec<El> {
    s.chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) }).collect()
}

fn doc(els: Vec<El>) -> Document {
    let mut d = Document::from_text("");
    d.els = els;
    d
}

fn s(r: &Run) -> String {
    r.text.iter().collect()
}

/// A [T/B Mar] code at the top of the text: the footnotes stand at the
/// foot of the page above its bottom margin, under the last line of text,
/// not over it (they went by the margin of the document's settings).
#[test]
fn footnotes_go_below_the_text_with_margins_set_in_the_text() {
    let mut els = vec![El::Code(Code::TBMargin { top: 600, bottom: 600 })];
    els.extend(text("Text"));
    els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: text("The note") }));
    for n in 0..80 {
        els.extend(text(&format!("\nline {n}")));
    }
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    let pages = build_pages(&d, &l, &MonoMetrics);
    let p = &pages[0];
    let note = p.runs.iter().find(|r| s(r).contains("The note")).expect("the note prints on page 1");
    let body_end = p.runs.iter().filter(|r| s(r).starts_with("line ")).map(|r| r.y).max().unwrap();
    assert!(note.y > body_end, "note at {} over the text down to {body_end}", note.y);
    assert!(note.y <= p.height - 600, "note at {} below the margin", note.y);
    // the separator between them
    let sep = p.rules.iter().find(|r| r.2 == 2400).expect("separator");
    assert!(sep.1 > body_end && sep.1 < note.y, "{sep:?}");
    // the text fills the page down to the notes: a 0.5" bottom margin
    assert!(body_end > 13200 - 600 - 1000, "{body_end}");
}

/// A footer placed by a [T/B Mar] code in the text sits on that bottom margin.
#[test]
fn footer_sits_on_the_bottom_margin_set_in_the_text() {
    let mut els = vec![El::Code(Code::TBMargin { top: 600, bottom: 600 }), El::Code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: text("Foot") })];
    els.extend(text("Text"));
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    let pages = build_pages(&d, &l, &MonoMetrics);
    let foot = pages[0].runs.iter().find(|r| s(r) == "Foot").unwrap();
    assert!(foot.y > 13200 - 600 - 200 && foot.y <= 13200 - 600, "{}", foot.y);
}

/// Horizontal lines on lines of their own ([HLine][HRt] three times) stack
/// into one bar: such a line is only as high as the graphics line.
#[test]
fn graphics_lines_on_lines_of_their_own_stack() {
    let hl = |gray| El::Code(Code::GLine(crate::gfx::GLine { width: 25, gray, ..crate::gfx::GLine::new(false, 0) }));
    let mut els = text("Title\n");
    for g in [50, 75, 100] {
        els.push(hl(g));
        els.push(El::Code(Code::HRt));
    }
    els.extend(text("\nBody"));
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    assert_eq!(l.lines[1..4].iter().map(|x| x.height).collect::<Vec<_>>(), vec![25, 25, 25]);
    // the blank line and the text below come right after the bar
    assert_eq!(l.lines[5].y, l.lines[1].y + 75 + 200);
    let pages = build_pages(&d, &l, &MonoMetrics);
    // (gray lines are gray fills, black ones rules)
    let mut bars: Vec<_> = pages[0].rules.iter().filter(|r| r.2 == 7800).cloned().collect();
    bars.extend(pages[0].images.iter().map(|i| i.clip).filter(|r| r.2 == 7800));
    bars.sort_by_key(|r| r.1);
    assert_eq!(bars.len(), 3, "{bars:?}");
    // no gap between them, all between the title and the text
    for w in bars.windows(2) {
        assert!(w[1].1 <= w[0].1 + w[0].3, "{bars:?}");
    }
    let title = pages[0].runs.iter().find(|r| s(r) == "Title").unwrap();
    let body = pages[0].runs.iter().find(|r| s(r) == "Body").unwrap();
    assert!(bars[0].1 > title.y && bars[2].1 + bars[2].3 < body.y - 150, "{bars:?}");
    // a line with text keeps its height
    let mut d2 = doc(text("Words "));
    d2.els.push(hl(100));
    d2.els.extend(text("\nMore"));
    let l2 = layout(&d2, &MonoMetrics);
    assert_eq!(l2.lines[0].height, 200);
}

/// Full justification takes in a word that begins at the right margin or
/// before it and ends within the right hyphenation zone behind it (4 % of
/// the line: two characters here), and prints the line from margin to
/// margin.  [Just Lim] does not change where the line ends (measured in
/// 5.1, round 2.0.14: nine pairs of limits, the same lines); it says how
/// the line prints: with no compression allowed the spaces keep their
/// width and the letters stand closer.
#[test]
fn full_justification_shrinks_spaces_to_take_in_a_word() {
    // a word two characters too long stays on the line
    let line = "spreadsheet imports, tab sets relative to margins, pull-down menus, more words here";
    let ends = |d: &Document| {
        let l = layout(d, &MonoMetrics);
        let first: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
        let pages = build_pages(d, &l, &MonoMetrics);
        let runs: Vec<&Run> = pages[0].runs.iter().filter(|r| r.y == pages[0].runs[0].y).collect();
        let r = runs.last().unwrap();
        let spaces: Vec<i32> = runs.iter().flat_map(|r| r.text.iter().zip(&r.adv).filter(|x| *x.0 == ' ').map(|x| *x.1)).collect();
        (first.trim_end().to_string(), r.x + r.adv[..r.text.iter().rposition(|c| *c != ' ').unwrap() + 1].iter().sum::<i32>(), spaces)
    };
    let d = doc(text(line));
    let (first, end, spaces) = ends(&d);
    assert_eq!(first, "spreadsheet imports, tab sets relative to margins, pull-down menus,");
    assert!((end - 9000).abs() <= 2, "the line ends at {end}");
    assert!(spaces.iter().all(|w| (90..120).contains(w)), "{spaces:?}");
    // [Just Lim:100,400]: the same line; its spaces do not shrink, the
    // letters take it
    let mut els = vec![El::Code(Code::Fmt(crate::fmt::Fmt::JustLim { compress: 100, expand: 400 }))];
    els.extend(text(line));
    let (first, end, spaces) = ends(&doc(els));
    assert_eq!(first, "spreadsheet imports, tab sets relative to margins, pull-down menus,");
    assert!((end - 9000).abs() <= 2, "the line ends at {end}");
    assert!(spaces.iter().all(|w| *w == 120), "{spaces:?}");
    // a word three characters too long goes to the next line
    let d = doc(text(&line.replace("menus,", "menus;,")));
    assert_eq!(ends(&d).0, "spreadsheet imports, tab sets relative to margins, pull-down");
    // left justified: no word past the margin
    let mut d = doc(text(line));
    d.init.justify = Justify::Left;
    let l = layout(&d, &MonoMetrics);
    assert!(l.lines[0].cells.len() <= 65);
}

/// A word broken at its soft hyphen: the hyphen prints right after the
/// first part, inside the right margin (it stood out in the margin, where
/// the rest of the word would have ended).
#[test]
fn soft_hyphen_at_a_line_end_prints_after_the_word() {
    let mut els = vec![El::Code(Code::Fmt(crate::fmt::Fmt::JustLim { compress: 100, expand: 400 }))];
    els.extend(text("menus, mouse support, and more advanced macro and merge func"));
    els.push(El::Code(Code::SoftHyphen));
    // (a word that would end within the hyphenation zone behind the right
    // margin stays whole on a fully justified line, as in 5.1; this one
    // ends well past it)
    els.extend(text("tionality.  WordPerfect also supplements your printer's characters."));
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    assert!(l.lines[0].hyph);
    let pages = build_pages(&d, &l, &MonoMetrics);
    let y = pages[0].runs[0].y;
    let line: Vec<&Run> = pages[0].runs.iter().filter(|r| r.y == y).collect();
    let hy = line.iter().find(|r| s(r).ends_with('-')).expect("the hyphen");
    let hx = hy.x + hy.adv[..hy.text.len() - 1].iter().sum::<i32>();
    let word = line.iter().find(|r| s(r).ends_with("func") || s(r).ends_with("func-")).unwrap();
    let word_end = word.x + word.adv[..s(word).trim_end_matches('-').chars().count()].iter().sum::<i32>();
    assert_eq!(hx, word_end, "the hyphen follows the word");
    assert!(hx + 120 <= 9000 + 2, "the hyphen at {hx} stands in the margin");
}

/// "…text[Ln Spacing:1][HRt]" after double spacing: that line is single
/// spaced (the spacing at the end of a line is the line's own).
#[test]
fn line_spacing_code_before_the_hard_return_counts_for_its_line() {
    let mut els = vec![El::Code(Code::LineSpacing(200))];
    els.extend(text("first"));
    els.push(El::Code(Code::LineSpacing(100)));
    els.extend(text("\nnext\nlast"));
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    assert_eq!(l.lines.iter().map(|x| x.height).collect::<Vec<_>>(), vec![200, 200, 200]);
    let mut els = vec![El::Code(Code::LineSpacing(200))];
    els.extend(text("first\nnext"));
    let l = layout(&doc(els), &MonoMetrics);
    assert_eq!(l.lines[0].height, 400);
}

/// [Date] shows and prints today's date in its format — in a footer too.
#[test]
fn date_code_prints_the_date() {
    let year = crate::menus::format_date("4", false);
    let month = crate::menus::format_date("3", false);
    let mut foot = text("Printed ");
    foot.push(El::Code(Code::DateCode("3 1, 4  8:9 0".into())));
    foot.extend(text("."));
    let mut els = vec![El::Code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: foot })];
    els.extend(text("On "));
    els.push(El::Code(Code::DateCode("4".into())));
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    let shown: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
    assert_eq!(shown, format!("On {year}"));
    let pages = build_pages(&d, &l, &MonoMetrics);
    let all: String = pages[0].runs.iter().map(s).collect::<Vec<_>>().join("|");
    assert!(all.contains(&year) && all.contains(&month) && (all.contains(" am") || all.contains(" pm")), "{all}");
    assert!(all.contains("Printed ") && all.contains(&format!("On |{year}")) || all.contains(&format!("On {year}")), "{all}");
}

/// The hand (WP character 5,22) and other symbols the document's font
/// lacks print in a font that has them (Windows printing does not look for
/// them in other fonts; the box it printed instead).
#[test]
fn symbols_the_font_lacks_print_in_a_font_that_has_them() {
    assert_eq!(crate::wpchars::wp_to_unicode(5, 22), Some('\u{261C}'));
    let hand = '\u{261C}';
    // (only where some font of the system has the hand at all)
    if !crate::fonts::SYMBOL_FONTS.iter().any(|f| crate::fonts::has_glyph(f, hand)) {
        return;
    }
    let f = crate::fonts::font_for_char("Courier", hand, false);
    assert_eq!(crate::fonts::font_for_char("Courier", 'a', false), "Courier");
    assert!(crate::fonts::has_glyph(&f, hand), "{f}");
    let d = doc(text("Hand \u{261C} A"));
    let l = layout(&d, &MonoMetrics);
    let pages = build_pages(&d, &l, &MonoMetrics);
    let r = pages[0].runs.iter().find(|r| r.text.contains(&hand)).unwrap();
    assert_eq!(r.text, vec![hand]);
    assert!(crate::fonts::has_glyph(&r.font, hand), "{}", r.font);
    // ordinary letters stay in the document's font
    assert!(pages[0].runs.iter().any(|r| s(r).starts_with("Hand") && r.font == d.init.font.name));
}

/// A centred line of small print with more characters than the screen has
/// columns (PRINTER.TST's footer with its date) is centred on paper all the
/// same.
#[test]
fn centred_small_print_longer_than_the_screen_line() {
    let mut els = vec![El::Code(Code::Just(Justify::Center)), El::Code(Code::AttrOn(Attr::Fine))];
    els.extend(text(&"word ".repeat(16)));
    els.extend(text("end"));
    els.push(El::Code(Code::AttrOff(Attr::Fine)));
    let d = doc(els);
    let l = layout(&d, &MonoMetrics);
    assert_eq!(l.lines.len(), 1);
    let pages = build_pages(&d, &l, &MonoMetrics);
    let r = pages[0].runs.iter().find(|r| s(r).starts_with("word")).unwrap();
    let end = pages[0].runs.iter().map(|r| r.x + r.adv.iter().sum::<i32>()).max().unwrap();
    // 83 characters of 72 WPU: 5976 wide in 7800
    assert!((r.x - 1200 - (9000 - end)).abs() <= 80, "{} … {end}", r.x);
    assert!(r.x > 1200 + 800, "{}", r.x);
}
