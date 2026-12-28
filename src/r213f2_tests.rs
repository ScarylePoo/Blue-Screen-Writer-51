//! Round 2.0.13 (F2): small capitals do not run into each other (the room
//! of a letter is that of what is drawn), the font's own small capitals
//! (OpenType `smcp`), characters that come from another font take that
//! font's width, the Unicode blocks of phonetic letters.

use crate::doc::{Attr, Code, El, FontSpec};
use crate::layout::Metrics;
use crate::page::Page;
use crate::smallcaps::Form;
use crate::ui::Wp;

fn fresh(six: bool) -> Wp {
    crate::dlg::set(six);
    crate::dlg::set_extras(true);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.cwd = std::env::temp_dir();
    wp
}

fn has(family: &str) -> bool {
    crate::fonts::find_face(family, false, false).is_some_and(|f| f.family.eq_ignore_ascii_case(family))
}

/// The document `text` in a font at 12 points, with attributes on.
fn doc(wp: &mut Wp, font: &str, attrs: &[Attr], text: &str) {
    let e = wp.ed();
    e.set_metrics(Box::new(crate::fonts::TtfMetrics::new()));
    e.doc.init.font = FontSpec { name: font.into(), size_cpt: 1200 };
    e.doc.els = attrs.iter().map(|a| El::Code(Code::AttrOn(*a))).chain(text.chars().map(El::Ch)).collect();
    e.cursor = 0;
    e.relayout();
}

fn paint(p: &Page, scale: f64) -> (Vec<u32>, usize, usize) {
    let (w, h) = ((p.width as f64 * scale) as usize, (p.height as f64 * scale / 5.0) as usize);
    let mut px = vec![0xFFFFFF; w * h];
    crate::pagerender::render_page(p, &mut px, w, h, 0, 0, scale);
    if let Ok(dir) = std::env::var("F2_PNG") {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let img = image::RgbImage::from_fn(w as u32, h as u32, |x, y| {
            let v = px[y as usize * w + x as usize];
            image::Rgb([(v >> 16) as u8, (v >> 8) as u8, v as u8])
        });
        img.save(format!("{dir}/p{:02}.png", N.fetch_add(1, Ordering::Relaxed))).unwrap();
    }
    (px, w, h)
}

/// The columns of ink of the page's text: how many letters stand apart.
fn apart(p: &Page) -> usize {
    // (at 1200 to the inch: the serifs of two capitals of Times New Roman are
    // less than a dot of 600 apart, and ran together with the font of macOS)
    let (px, w, h) = paint(p, 1.0);
    let ink: Vec<bool> = (0..w - 4).map(|x| (0..h).any(|y| px[y * w + x] & 0xFF < 0x60)).collect();
    ink.windows(2).filter(|v| v[1] && !v[0]).count()
}

fn letters(t: &str) -> usize {
    t.chars().filter(|c| *c != ' ').count()
}

fn shown(p: &Page) -> String {
    p.runs.iter().flat_map(|r| &r.text).collect()
}

/// The text of a PDF file as the program's importer reads it back.
fn pdf_text(pdf: &[u8]) -> String {
    let d = crate::fmt_pdf::read(pdf).unwrap();
    d.els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
}

const WORDS: &str = "Hillinfield uniform";

/// A report: the letters ran into each other, as each had the room
/// of the small letter it is typed as.
#[test]
fn small_capitals_stand_apart() {
    let mut wp = fresh(false);
    // (the last two have none of their own: capitals at 4/5 of the size)
    for font in ["Cambria", "Times New Roman", "Arial", "Calibri", "Georgia", "Minion Pro", "Liberation Serif", "Tahoma"] {
        if !has(font) {
            continue;
        }
        for at in [&[Attr::SmallCaps][..], &[Attr::SmallCaps, Attr::Italic]] {
            doc(&mut wp, font, at, WORDS);
            let pages = crate::print::pages_of(&mut wp);
            // (upright letters: every one apart; slanted ones may lean over)
            if at.len() == 1 {
                // (one pair may touch by the font's own widths: the serifs of
                // two capitals in the Times New Roman of macOS; the room of
                // each letter is tested below)
                let n = apart(&pages[0]);
                assert!(n + 1 >= letters(WORDS) && n <= letters(WORDS), "{font}: {n}");
            }
            // each letter has the room of what is drawn there
            for r in &pages[0].runs {
                for (c, a) in r.text.iter().zip(&r.adv).filter(|(c, _)| **c != ' ' && at.len() == 1) {
                    let form = crate::pagerender::small_form(font, false, false, *c);
                    let em = if r.attrs.has(Attr::SmallCaps) {
                        assert!(matches!(form, Form::Glyph(_)), "{font} {c}");
                        crate::pagerender::small_width(font, false, false, *c).unwrap()
                    } else {
                        let m = crate::fonts::TtfMetrics::new();
                        m.width(&FontSpec { name: font.into(), size_cpt: 60000 }, 60000, *c) as f32 / 10000.0
                    };
                    assert!((*a as f32 - em * r.size_cpt as f32 / 6.0).abs() <= 1.5, "{font} {c} {a} {em}");
                }
            }
        }
    }
}

/// ß is two capitals where the font has no small capital for it: side by side.
#[test]
fn a_letter_of_two_capitals_has_room_for_both() {
    let mut wp = fresh(false);
    for font in ["Liberation Serif", "Tahoma", "Courier New"] {
        if !has(font) {
            continue;
        }
        doc(&mut wp, font, &[Attr::SmallCaps], "Hu\u{df}l");
        let pages = crate::print::pages_of(&mut wp);
        assert_eq!(shown(&pages[0]), "HUSSL", "{font}");
        assert_eq!(apart(&pages[0]), 5, "{font}");
    }
}

/// Page Mode draws the page before `print_effects`: the same picture.
#[test]
fn page_mode_and_print_draw_the_same() {
    let mut wp = fresh(false);
    for font in ["Cambria", "Liberation Serif", "Courier New"] {
        doc(&mut wp, font, &[Attr::SmallCaps], "Hillinfield 12 \u{df}");
        let e = wp.ed();
        let page_mode = crate::page::build_pages(&e.doc, &e.layout, e.metrics());
        let mut print = page_mode.clone();
        crate::page::print_effects(&mut print);
        let once = format!("{:?}", print[0].runs);
        let (a, b) = (paint(&page_mode[0], 0.4703).0, paint(&print[0], 0.4703).0);
        let off = a.iter().zip(&b).filter(|(a, b)| ((**a & 255) as i32 - (**b & 255) as i32).abs() > 0x80).count();
        assert!(off < 100, "{font}: {off}");
        // a second time changes nothing
        crate::page::print_effects(&mut print);
        assert_eq!(once, format!("{:?}", print[0].runs));
    }
}

/// Lines break by the room the small capitals take; without the attribute
/// they are where they were.
#[test]
fn lines_break_by_the_width_of_the_small_capitals() {
    if !has("Times New Roman") {
        return;
    }
    let mut wp = fresh(false);
    let text = "little lilies fill the hill ".repeat(12);
    let mut wide = |at: &[Attr]| {
        doc(&mut wp, "Times New Roman", at, &text);
        let right = wp.ed().doc.init.page_width - wp.ed().doc.init.right;
        let pages = crate::print::pages_of(&mut wp);
        for r in &pages[0].runs {
            let end = r.x + r.text.iter().zip(&r.adv).rev().skip_while(|(c, _)| **c == ' ').map(|(_, a)| a).sum::<i32>();
            assert!(end <= right + 2, "{end} {right}");
        }
        wp.ed().layout.lines.len()
    };
    let (plain, caps) = (wide(&[]), wide(&[Attr::SmallCaps]));
    assert!(caps > plain, "{plain} {caps}");
}

/// The PDF writer: the font's own glyphs, which still read as the letters
/// typed; and capitals where there are none.
#[test]
fn small_capitals_in_a_pdf_can_be_searched() {
    let mut wp = fresh(false);
    for (font, want) in [("Cambria", "Hillinfield uniform"), ("Minion Pro", "Hillinfield uniform"), ("Liberation Serif", "HILLINFIELD UNIFORM")] {
        if !has(font) {
            continue;
        }
        doc(&mut wp, font, &[Attr::SmallCaps], WORDS);
        let pages = crate::print::pages_of(&mut wp);
        // (Save As PDF on Windows: not by way of the Windows printer then)
        assert_eq!(crate::print::own_small_caps(&pages), want == WORDS, "{font}");
        let pdf = crate::pdfw::write(&pages, "t");
        if let Ok(dir) = std::env::var("F2_PNG") {
            std::fs::write(format!("{dir}/{font}.pdf"), &pdf).unwrap();
        }
        assert_eq!(pdf_text(&pdf).trim(), want, "{font}");
    }
}

/// A character printed from another font takes the width it has there.
#[test]
fn a_character_of_another_font_has_its_own_width() {
    use crate::fonts::{SYMBOL_FONTS, TtfMetrics, font_for_char, has_glyph};
    let m = TtfMetrics::new();
    let w = |f: &str, c| m.width(&FontSpec { name: f.into(), size_cpt: 60000 }, 60000, c);
    let mut seen = 0;
    for font in ["Georgia", "Minion Pro", "Verdana", "Courier New"] {
        for c in ['\u{262}', '\u{1D00}', '\u{261C}', '\u{2603}'] {
            if !has(font) || has_glyph(font, c) || !SYMBOL_FONTS.iter().any(|f| has_glyph(f, c)) {
                continue;
            }
            let other = font_for_char(font, c, false);
            assert_ne!(other, font);
            let want = if font == "Courier New" { w(&other, c).max(w(font, 'n')) } else { w(&other, c) };
            assert_eq!(w(font, c), want, "{font} {c}");
            seen += 1;
        }
    }
    assert!(seen > 0 || !has("Georgia"));
}

/// What becomes of a character, without any font installed.
#[test]
fn forms_of_small_capitals() {
    let all = |_: char| Some(1.0);
    let form = |c, own| crate::smallcaps::form(c, own, &all);
    assert_eq!(form('a', Some(7)), Form::Glyph(7));
    assert_eq!(form('a', None), Form::Shrunk(vec![('A', 0.0)]));
    assert_eq!(form('\u{df}', None), Form::Shrunk(vec![('S', 0.0), ('S', 0.5)]));
    // capitals, digits, signs; small capitals as characters; no capital at all
    for c in ['A', '1', '-', '\u{26A}', '\u{280}', '\u{1D00}', '\u{A731}', '\u{aa}', '\u{138}'] {
        assert_eq!(form(c, None), Form::Plain, "{c}");
        assert!("\u{aa}\u{138}".contains(c) || form(c, Some(9)) == Form::Plain, "{c}");
    }
    // the font has the letter but not its capital
    assert_eq!(crate::smallcaps::form('\u{250}', None, &|c| (c == '\u{250}').then_some(1.0)), Form::Plain);
}

/// A substitution table made by hand: the feature `smcp` of latn, a wide
/// offset (type 7), both kinds of lists, and Turkish left alone.
#[test]
fn the_smcp_feature_is_read() {
    let b = |v: &[u16]| v.iter().flat_map(|x| x.to_be_bytes()).collect::<Vec<u8>>();
    let tag = |t: &[u8; 4]| [u16::from_be_bytes([t[0], t[1]]), u16::from_be_bytes([t[2], t[3]])];
    let (latn, trk, smcp, liga) = (tag(b"latn"), tag(b"TRK "), tag(b"smcp"), tag(b"liga"));
    // scripts at 10: latn, its default language and Turkish
    let scripts = b(&[1, latn[0], latn[1], 8, 10, 1, trk[0], trk[1], 20, 0, 0xFFFF, 2, 0, 1, 0, 0xFFFF, 1, 2]);
    // features: liga (lookup 0), smcp (1, 2), smcp of Turkish (0)
    let features = b(&[3, liga[0], liga[1], 20, smcp[0], smcp[1], 26, smcp[0], smcp[1], 34, 0, 1, 0, 0, 2, 1, 2, 0, 1, 0]);
    // lookups: 0 one by one 5 -> 99; 1 by difference, 10..=12 + 100; 2 (7)
    // to a list 20, 30 -> 220, 230, and 10 again (the first one holds)
    let single = |sub: &[u16]| [&[1u16, 0, 1, 8][..], sub].concat();
    let l0 = b(&single(&[2, 8, 1, 99, 1, 1, 5]));
    let l1 = b(&single(&[1, 6, 100, 2, 1, 10, 12, 0]));
    let l2 = b(&[7, 0, 1, 8, 1, 1, 0, 8, 2, 12, 3, 230, 220, 231, 1, 3, 10, 20, 30]);
    let at = |n: usize| (8 + n) as u16;
    let lookups = [b(&[3, at(0), at(l0.len()), at(l0.len() + l1.len())]), l0, l1, l2].concat();
    let mut t = b(&[1, 0, 10, 10 + scripts.len() as u16, (10 + scripts.len() + features.len()) as u16]);
    t.extend([scripts, features, lookups].concat());
    let mut got: Vec<_> = crate::smallcaps::substitutions(&t).into_iter().collect();
    got.sort();
    assert_eq!(got, [(10, 110), (11, 111), (12, 112), (20, 220), (30, 231)]);
    // cut short anywhere: no panic
    for n in 0..t.len() {
        crate::smallcaps::substitutions(&t[..n]);
    }
}

/// The blocks of phonetic letters in both character tables.
#[test]
fn phonetic_letters_in_the_character_tables() {
    use crate::keys::{Func as F, Input};
    let screen = |wp: &Wp| {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.hits.borrow_mut().clear();
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>().join("\n")
    };
    for six in [false, true] {
        for (c, name) in [('\u{1D0D}', "Phonetic Extensions"), ('\u{1DA6}', "Phonetic Extensions Supplement"), ('\u{2C6F}', "Latin Extended-C"), ('\u{A731}', "Latin Extended-D"), ('\u{AB53}', "Latin Extended-E"), ('\u{501}', "Cyrillic Supplement")] {
            let mut wp = fresh(six);
            let s = crate::chargrid::screen_at(&mut wp, c);
            wp.push(s);
            let t = screen(&wp);
            assert!(t.contains(name.get(..19).unwrap_or(name)) && t.contains(c), "{six} {name}\n{t}");
            wp.input(Input::Func(F::Enter));
            assert_eq!(wp.ed_ref().doc.els, [El::Ch(c)], "{six} {name}");
            // the built-in screen font or one of those it falls back to has it
            let built_in = crate::fonts::load_font(crate::pagerender::FALLBACK.to_vec(), 0).unwrap().lookup_glyph_index(c) != 0;
            // (with the fonts of Windows; those of another system need not have them all)
            assert!(!cfg!(windows) || built_in || !has("Arial") || crate::fonts::SYMBOL_FONTS.iter().any(|f| crate::fonts::has_glyph(f, c)), "{c}");
            assert!(!cfg!(windows) || !has("Arial") || crate::fonts::has_glyph(&crate::fonts::font_for_char("Georgia", c, false), c), "{c}");
        }
    }
    crate::chargrid::set_last(1, 23);
    crate::dlg::set(false);
}

/// By hand (F2_PNG=folder): Save As PDF by way of Windows, to look at.
#[cfg(windows)]
#[test]
#[ignore]
fn windows_pdf() {
    let dir = std::env::var("F2_PNG").unwrap();
    let mut wp = fresh(false);
    for font in ["Cambria", "Minion Pro", "Times New Roman", "Liberation Serif"] {
        doc(&mut wp, font, &[Attr::SmallCaps], WORDS);
        let pages = crate::print::pages_of(&mut wp);
        crate::print::sysprint::print_pages_to("Microsoft Print to PDF", "t", &pages, Some(&format!("{dir}\\win {font}.pdf"))).unwrap();
    }
}
