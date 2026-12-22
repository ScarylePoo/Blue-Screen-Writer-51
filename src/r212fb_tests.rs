//! Round 2.0.12, fixes to the 6.2 boxes after the review: Smart Quotes of
//! 5.1 beside QuickCorrect, the old numbers of the Date box, the marks of
//! QuickCorrect, the buttons of directories on a narrow screen, the
//! Characters box on a place without a character.

use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::settings::Settings;
use crate::ui::{HitAction, Wp};

fn grid(wp: &Wp) -> Grid {
    wp.hits.borrow_mut().clear();
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn screen(wp: &Wp) -> String {
    let g = grid(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string() + "\n").collect()
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn text(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

fn fresh(six: bool, cols: usize, rows: usize) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(six);
    let mut wp = Wp::new(cols, rows);
    wp.settings = Settings::parse("quote_lang=US\n");
    wp.settings.interface = if six { "62" } else { "51" }.into();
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

fn typed(wp: &mut Wp) -> String {
    wp.ed().doc.els.clear();
    wp.ed().cursor = 0;
    keys(wp, "\"a 'b' don't\" ");
    text(wp)
}

/// B1: the 5.1 line says what is on, and has a way back.
#[test]
fn smart_quotes_of_5_1_shows_what_applies_and_resets_it() {
    let _usual = Usual;
    // (double, single, open double) and the line
    for (double, single, mark, want) in [
        (true, None, None, "Yes"),
        (false, None, None, "No"),
        (true, Some(false), None, "Double only"),
        (false, Some(true), None, "Single only"),
        (true, None, Some('‟'), "Yes  ‟…”"),
        (false, Some(true), Some('‟'), "Single only"),
    ] {
        for (key, text) in [('y', "“a ‘b’ don’t” "), ('n', "\"a 'b' don't\" ")] {
            let mut wp = fresh(false, 80, 25);
            wp.settings.ext.smart_quotes = double;
            wp.settings.ext.qc.single = single;
            wp.settings.ext.qc.marks[2] = mark;
            wp.push(crate::aids::setup_screen());
            let s = screen(&wp);
            let line = s.lines().find(|l| l.contains("Smart Quotes")).unwrap();
            assert!(line.ends_with(&format!("  {want}")), "{want}\n{s}");
            keys(&mut wp, "1");
            wp.input(Input::Char(key));
            let s = screen(&wp);
            let line = s.lines().find(|l| l.contains("Smart Quotes")).unwrap();
            // (the state it has confirmed: nothing changes, the marks
            // of the QuickCorrect box stay; N and then Y is the way back)
            let same = mark.is_some() && double && single.is_none() && key == 'y';
            assert!(line.ends_with(if same { want } else if key == 'y' { "  Yes" } else { "  No" }), "{s}");
            wp.close_menus();
            assert_eq!(typed(&mut wp), if same { text.replace('“', "‟") } else { text.to_string() }, "{want} {key}");
        }
    }
}

/// The keys of a person: Double off in the box of 6.2, then Setup of 5.1.
#[test]
fn double_quotes_off_in_6_2_is_seen_in_5_1() {
    let _usual = Usual;
    let mut wp = fresh(true, 80, 25);
    f(&mut wp, F::Thesaurus);
    keys(&mut wp, "68");
    f(&mut wp, F::Exit);
    wp.close_menus();
    crate::dlg::set(false);
    wp.settings.interface = "51".into();
    f(&mut wp, F::Setup);
    keys(&mut wp, "3t");
    let s = screen(&wp);
    assert!(s.lines().any(|l| l.contains("Smart Quotes") && l.ends_with("Single only")), "{s}");
}

/// A settings file of a version before the two kinds were separate.
#[test]
fn an_old_settings_file_with_only_smart_quotes() {
    for (v, on) in [("yes", true), ("no", false)] {
        let mut wp = fresh(false, 80, 25);
        wp.settings = Settings::parse(&format!("smart_quotes={v}\nquote_lang=US\n"));
        let x = &wp.settings.ext;
        assert_eq!((x.smart_quotes, x.qc.single_on(x.smart_quotes), x.qc.marks), (on, on, [None; 4]));
        assert!(!wp.settings.text().contains("qc_"), "{}", wp.settings.text());
        assert_eq!(typed(&mut wp), if on { "“a ‘b’ don’t” " } else { "\"a 'b' don't\" " });
    }
}

/// B2: 4, 5 and 6 of Shift-F5 as in 5.1 and before 2.0.12.
#[test]
fn the_date_box_takes_the_old_numbers() {
    for (digit, letter, want) in [('4', 'o', "Outline"), ('5', 'p', "Paragraph Level"), ('6', 'd', "Paragraph Number Definition")] {
        let by = |k: char| {
            let mut wp = fresh(true, 80, 25);
            f(&mut wp, F::DateOutline);
            assert!(!screen(&wp).contains(&format!("{digit}.")), "{}", screen(&wp));
            wp.input(Input::Char(k));
            assert!(text(&wp).is_empty());
            screen(&wp)
        };
        let s = by(digit);
        assert!(s.contains(want) && !s.contains("═ Date ═"), "{s}");
        assert_eq!(s, by(letter));
    }
    // a macro of 2.0.11: Outline On, then text
    let mut wp = fresh(true, 80, 25);
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "41");
    assert!(!wp.has_screens() && text(&wp).is_empty() && wp.ed_ref().doc.len() == 1, "{}", screen(&wp));
    crate::dlg::set(false);
}

/// B4, as the real 6.2 (run FBqc): what is typed in a field Open or Close
/// is the mark; the numbers of the box act again outside of it.
#[test]
fn a_character_typed_in_a_quote_field_is_the_mark() {
    let _usual = Usual;
    let mut wp = fresh(true, 80, 25);
    f(&mut wp, F::Thesaurus);
    keys(&mut wp, "677");
    for (c, n) in [('8', "8  0,56"), ('s', "s  0,115"), ('"', "\"  0,34"), ('«', "«  4,9")] {
        wp.input(Input::Char(c));
        let s = screen(&wp);
        assert!(s.contains(n) && s.contains("[X] Turn on Double Quotes") && s.contains("[X] Turn on Single Quotes") && s.contains("List Quotes..."), "{n}\n{s}");
    }
    // (a space is no mark)
    keys(&mut wp, " ");
    assert!(screen(&wp).contains("«  4,9"));
    f(&mut wp, F::Tab);
    keys(&mut wp, "»");
    f(&mut wp, F::Tab);
    keys(&mut wp, "8");
    assert!(screen(&wp).contains("8. [ ] Turn on Double Quotes"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(wp.settings.ext.qc.marks, [Some('«'), Some('»'), None, None]);
    wp.close_menus();
    assert_eq!(typed(&mut wp), "\"a «b» don»t\" ");
}

/// B5: with List Quotes open only its lines and buttons take clicks.
#[test]
fn a_click_beside_the_list_of_quotes_chooses_nothing() {
    let mut wp = fresh(true, 80, 25);
    f(&mut wp, F::Thesaurus);
    keys(&mut wp, "677");
    grid(&wp);
    assert!(wp.hits.borrow().len() > 10);
    f(&mut wp, F::List);
    let g = grid(&wp);
    let row = |r: usize| g.cells[r * g.cols..(r + 1) * g.cols].iter().map(|c| c.ch).collect::<String>();
    let hits = wp.hits.borrow();
    let own: Vec<_> = hits.iter().filter(|h| matches!(h.action, HitAction::Select(_))).collect();
    assert_eq!(own.len(), 5);
    for h in own {
        assert!([",", "Neutral"].iter().any(|w| row(h.row).contains(w)) && !row(h.row)[..].contains("OK"), "{}", row(h.row));
    }
    assert_eq!(hits.iter().filter(|h| matches!(h.action, HitAction::Input(_))).count(), 2, "Select and Cancel");
    drop(hits);
    crate::dlg::set(false);
}

/// B6: no stops of Tab on the two buttons where they are not drawn.
#[test]
fn tab_passes_the_buttons_of_directories_only_where_they_are() {
    // what Enter does after so many Tabs from OK: Cancel, the two paths, (the buttons,) OK
    let after = |cols: usize, tabs: usize| {
        let mut wp = fresh(true, cols, 25);
        wp.push(crate::setup::locations());
        keys(&mut wp, "2");
        assert_eq!(screen(&wp).contains("Directory Tree..."), cols == 80, "{}", screen(&wp));
        for _ in 0..tabs {
            f(&mut wp, F::Tab);
            grid(&wp);
        }
        f(&mut wp, F::Enter);
        let s = screen(&wp);
        if s.contains("Directory Tree ═") {
            "tree"
        } else if s.contains("QuickList ═") {
            "list"
        } else if wp.screens.len() == 1 {
            "closed"
        } else {
            "path"
        }
    };
    let round = |cols| (1..=6).map(|n| after(cols, n)).collect::<Vec<_>>();
    assert_eq!(round(80), ["closed", "path", "path", "tree", "list", "closed"]);
    assert_eq!(round(60), ["closed", "path", "path", "closed", "closed", "path"]);
    // the key works without the button
    let mut wp = fresh(true, 60, 25);
    wp.push(crate::setup::locations());
    keys(&mut wp, "2");
    f(&mut wp, F::Underline);
    assert!(screen(&wp).contains("Directory Tree ═"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// B7: a place without a character.
#[test]
fn the_characters_box_opens_on_a_character() {
    for place in [(0, 5), (0, 32), (1, 5000)] {
        crate::chargrid::set_last(place.0, place.1);
        let mut wp = fresh(true, 80, 25);
        f(&mut wp, F::Compose);
        let first = if place.0 == 0 { "0,33 " } else { "1,0 " };
        assert!(screen(&wp).contains(first), "{place:?}\n{}", screen(&wp));
        f(&mut wp, F::Enter);
        assert!(!wp.has_screens() && text(&wp).chars().count() == 1, "{place:?}");
    }
    // Enter on an empty place says so, the box stays
    crate::chargrid::set_last(0, 48);
    let mut wp = fresh(true, 80, 25);
    f(&mut wp, F::Compose);
    while !screen(&wp).contains("3. ") {
        f(&mut wp, F::Tab);
    }
    keys(&mut wp, "3");
    f(&mut wp, F::Home);
    assert!(wp.message.is_none());
    f(&mut wp, F::Enter);
    assert!(wp.has_screens() && text(&wp).is_empty() && wp.message.as_deref() == Some("No such character"), "{}", screen(&wp));
    crate::dlg::set(false);
}

/// B8: PgDn and PgUp by the rows shown, two on a screen of 12 lines.
#[test]
fn paging_the_characters_box_on_a_small_screen() {
    for (rows, want) in [(25, ["1,95 ", "1,191 ", "1,96 "]), (12, ["1,31 ", "1,63 ", "1,32 "])] {
        crate::chargrid::set_last(1, 1);
        let mut wp = fresh(true, 80, rows);
        f(&mut wp, F::Compose);
        for _ in 0..3 {
            f(&mut wp, F::Tab);
        }
        for (k, w) in [F::PgDn, F::PgDn, F::PgUp].into_iter().zip(want) {
            f(&mut wp, k);
            assert!(screen(&wp).contains(&format!("Number:  {w}")), "{rows} {w}\n{}", screen(&wp));
        }
    }
    crate::dlg::set(false);
}
