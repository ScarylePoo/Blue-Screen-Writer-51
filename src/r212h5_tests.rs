//! Round 2.0.12 (H5): View Document opens as it was left and where the
//! cursor is (issue 53), the table of characters from Reveal Codes (53),
//! keys that leave the Print screens and the Thesaurus as in 5.1 (44),
//! how long "* Not found *" stays (33).

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::preview::ViewDoc;
use crate::ui::{MouseKind, Screen, Wp};

fn fresh(six: bool) -> Wp {
    crate::dlg::set(six);
    crate::dlg::set_extras(true);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.cwd = std::env::temp_dir();
    wp
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.hits.borrow_mut().clear();
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn last(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or_default().to_string()
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

/// `n` lines "L001" ...
fn lines(wp: &mut Wp, n: usize) {
    let mut els = vec![];
    for k in 1..=n {
        els.extend(format!("L{k:03}").chars().map(El::Ch));
        els.push(El::Code(Code::HRt));
    }
    let e = wp.ed();
    e.doc.els = els;
    e.cursor = 0;
    e.relayout();
}

fn line_no(wp: &Wp) -> usize {
    let e = wp.ed_ref();
    e.layout.line_of(e.cursor)
}

/// The preview on the cursor's page, drawn in a window of `w` x `h`.
fn view(wp: &mut Wp, w: usize, h: usize) -> ViewDoc {
    let pg = crate::print::current_page(wp);
    let v = ViewDoc::new(wp, pg);
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    v.draw(wp, &mut g);
    let mut buf = vec![0; w * h];
    v.draw_pixels(wp, &mut buf, w, h, h / wp.rows);
    v
}

/// The lines of the cursor's page wholly in view: first and last.
fn seen(v: &ViewDoc, wp: &Wp) -> (usize, usize) {
    let (a, b) = v.range_seen(wp);
    let e = wp.ed_ref();
    let pg = e.layout.lines[line_no(wp)].page;
    let on: Vec<usize> = (0..e.layout.lines.len()).filter(|&k| e.layout.lines[k].page == pg && e.layout.lines[k].y >= a - 2 && e.layout.lines[k].y + e.layout.lines[k].height <= b + 2).collect();
    (on[0], on[on.len() - 1])
}

#[test]
fn view_document_opens_in_the_view_it_was_left_in() {
    // (leaving the preview saves the settings: not into the folder all tests share)
    let dir = std::env::temp_dir().join(format!("bsw51_h5view_{}", std::process::id()));
    crate::settings::TEST_DIR.with(|d| *d.borrow_mut() = Some(dir.clone()));
    for six in [false, true] {
        let mut wp = fresh(six);
        lines(&mut wp, 20);
        for (key, name) in [('2', "zoom 200"), ('4', "facing"), ('1', "zoom 100"), ('3', "full")] {
            // (Shift-F7, 6; the 6.2 box: 7)
            for close in [F::Exit, F::Cancel] {
                f(&mut wp, F::Print);
                typed(&mut wp, if six { "7" } else { "6" });
                typed(&mut wp, &key.to_string());
                f(&mut wp, close);
                wp.close_menus();
                assert_eq!(wp.settings.preview_view, name);
                let v = view(&mut wp, 1040, 650);
                assert_eq!(v.view_name(), name, "{six} {key}");
            }
        }
        f(&mut wp, F::Print);
        typed(&mut wp, if six { "72" } else { "62" });
        f(&mut wp, F::Exit);
        wp.close_menus();
        // the next start of the program
        let kept = crate::settings::Settings::parse(&wp.settings.text());
        assert_eq!(kept.preview_view, "zoom 200");
        if !six {
            f(&mut wp, F::Print);
            typed(&mut wp, "6");
            assert!(last(&wp).contains(" 6 Zoom: 2"), "{}", last(&wp));
        }
    }
    // what a settings file cannot mean
    for t in ["", "zoom", "zoom x", "thumbs 0", "zoom 9999999", "zoom 0", "facing 3 4"] {
        let mut wp = fresh(false);
        lines(&mut wp, 3);
        wp.settings.preview_view = t.into();
        view(&mut wp, 300, 200);
    }
    crate::dlg::set(false);
    crate::settings::TEST_DIR.with(|d| *d.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(dir);
}

/// Measured on 5.1 (a page of 54 lines, 100% and 200%).
#[test]
fn an_enlarged_page_opens_where_the_cursor_is() {
    for pct in [100, 200] {
        let mut wp = fresh(false);
        lines(&mut wp, 130);
        wp.settings.preview_view = format!("zoom {pct}");
        let first_of_2 = wp.ed_ref().layout.lines.iter().position(|l| l.page == 2).unwrap();
        // the top of the document: the top of the page
        screen(&wp);
        assert_eq!(view(&mut wp, 1040, 650).range_seen(&wp).0, 0, "{pct}");
        // 30 lines down: the top line of the text screen at the top
        for _ in 0..30 {
            f(&mut wp, F::Down);
        }
        screen(&wp);
        let top = wp.ed_ref().top_row;
        assert!(top > 0);
        let v = view(&mut wp, 1040, 650);
        let (a, b) = seen(&v, &wp);
        assert!(a >= top && b >= line_no(&wp), "{pct}: {a}..{b}, window from {top}, cursor {}", line_no(&wp));
        if pct == 100 {
            assert_eq!(a, top);
        }
        // the last lines of the page: its bottom
        while line_no(&wp) + 1 < first_of_2 {
            f(&mut wp, F::Down);
        }
        let v = view(&mut wp, 1040, 650);
        let (a, b) = seen(&v, &wp);
        assert!(a > 0 && b == line_no(&wp), "{pct}: {a}..{b}");
        // the first lines of page 2, with page 1 above them on the screen: its top
        for _ in 0..3 {
            f(&mut wp, F::Down);
        }
        assert!(line_no(&wp) >= first_of_2);
        assert_eq!(view(&mut wp, 1040, 650).range_seen(&wp).0, 0, "{pct}");
        // small and odd windows
        for (w, h) in [(1, 1), (60, 25), (300, 90), (4000, 3000)] {
            view(&mut wp, w, h);
        }
    }
}

#[test]
fn a_page_opened_scrolled_down_leaves_the_cursor_where_it_was() {
    let mut wp = fresh(false);
    lines(&mut wp, 130);
    wp.settings.preview_view = "zoom 200".into();
    for _ in 0..30 {
        f(&mut wp, F::Down);
    }
    screen(&wp);
    let at = wp.ed_ref().cursor;
    // left at once: nothing moves
    let mut v = view(&mut wp, 1040, 650);
    v.input(&mut wp, &Input::Func(F::Exit));
    assert_eq!(wp.ed_ref().cursor, at);
    // an arrow scrolls on from there, and the cursor goes to the part seen
    let mut v = view(&mut wp, 1040, 650);
    let a = v.range_seen(&wp).0;
    for _ in 0..4 {
        v.input(&mut wp, &Input::Func(F::Down));
    }
    assert!(v.range_seen(&wp).0 > a);
    v.input(&mut wp, &Input::Func(F::Exit));
    assert_ne!(wp.ed_ref().cursor, at);
    // another view from the keys: the top of the page (as 5.1), the cursor stays
    wp.ed().cursor = at;
    let mut v = view(&mut wp, 1040, 650);
    v.input(&mut wp, &Input::Char('1'));
    assert_eq!(v.range_seen(&wp).0, 0);
    v.input(&mut wp, &Input::Func(F::Exit));
    assert_eq!(wp.ed_ref().cursor, at);
    // 6.2 (measured): the view is kept, the page starts at its top
    let mut wp = fresh(true);
    lines(&mut wp, 130);
    for _ in 0..40 {
        f(&mut wp, F::Down);
    }
    screen(&wp);
    wp.settings.preview_view = "zoom 100".into();
    let v = view(&mut wp, 1040, 650);
    assert_eq!((v.view_name().as_str(), v.range_seen(&wp).0), ("zoom 100", 0));
    crate::dlg::set(false);
}

/// (row, column) of `what` on the screen.
fn find(wp: &Wp, what: &str) -> (usize, usize) {
    let s = screen(wp);
    s.lines().enumerate().filter_map(|(r, l)| l.find(what).map(|b| (r, l[..b].chars().count()))).last().unwrap_or_else(|| panic!("no {what}\n{s}"))
}

/// Two clicks, the screen drawn between them as in the window.
fn double(wp: &mut Wp, row: usize, col: usize) {
    for k in [MouseKind::Down, MouseKind::Up, MouseKind::Double, MouseKind::Up] {
        wp.mouse(k, col, row);
        screen(wp);
    }
}

#[test]
fn double_click_on_a_special_character_opens_its_table() {
    for six in [false, true] {
        let mut wp = fresh(six);
        lines(&mut wp, 60);
        // two lines with special characters far apart, so that the codes
        // are drawn anew around the first click
        let at = wp.ed_ref().layout.lines[30].start;
        wp.ed().doc.els.splice(at..at, "a\u{101}b\u{1E24}c".chars().map(El::Ch));
        wp.ed().relayout();
        wp.ed().cursor = at + 20;
        wp.ed().reveal = true;
        for (ch, code) in [('\u{101}', "1,93"), ('\u{1E24}', "U,1E24")] {
            let (r, c) = find(&wp, &ch.to_string());
            double(&mut wp, r, c);
            assert!(wp.has_screens(), "{six} {ch}");
            let s = screen(&wp);
            assert!(s.contains(code), "{six} {code}\n{s}");
            // Cancel leaves it
            let before = wp.ed_ref().doc.els.clone();
            f(&mut wp, F::Cancel);
            assert!(!wp.has_screens() && wp.ed_ref().doc.els == before);
            // the next one instead: Right, Enter
            let (r, c) = find(&wp, &ch.to_string());
            double(&mut wp, r, c);
            let i = wp.ed_ref().cursor;
            assert_eq!(wp.ed_ref().doc.els[i], El::Ch(ch));
            f(&mut wp, F::Right);
            f(&mut wp, F::Enter);
            assert!(!wp.has_screens());
            let now = wp.ed_ref().doc.els.clone();
            assert_eq!(now.len(), before.len());
            assert_eq!((0..now.len()).filter(|&k| now[k] != before[k]).collect::<Vec<_>>(), [i], "{six} {ch}");
            // one Undo brings it back
            wp.ed().undo();
            assert_eq!(wp.ed_ref().doc.els, before);
            wp.ed().relayout();
        }
        // a plain word is marked as before
        let (r, c) = find(&wp, "L030");
        double(&mut wp, r, c);
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_some());
    }
    crate::dlg::set(false);
}

#[test]
fn the_print_screens_are_left_as_in_51() {
    // (measured: Shift-F7, a letter that is no choice, an arrow, PgDn, Tab, F2)
    for k in [Input::Func(F::Print), Input::Char('q'), Input::Char('9'), Input::Func(F::Left), Input::Func(F::PgDn), Input::Func(F::Tab), Input::Func(F::SearchFwd), Input::Char(' ')] {
        let mut wp = fresh(false);
        lines(&mut wp, 3);
        let before = wp.ed_ref().doc.els.clone();
        f(&mut wp, F::Print);
        assert!(screen(&wp).starts_with("Print\n"));
        wp.input(k.clone());
        assert!(!wp.has_screens(), "{k:?}");
        assert!(wp.ed_ref().doc.els == before && wp.ed_ref().cursor == 0, "{k:?}: the key does nothing else");
    }
    // Control Printer and the lines under Print go back to Print
    for (open, k) in [("4", Input::Func(F::Print)), ("4", Input::Char('q')), ("g", Input::Func(F::Print)), ("u", Input::Func(F::Print))] {
        let mut wp = fresh(false);
        f(&mut wp, F::Print);
        typed(&mut wp, open);
        wp.input(k.clone());
        assert_eq!(wp.screens.len(), 1, "{open} {k:?}");
        assert!(screen(&wp).starts_with("Print\n") && last(&wp) == "Selection: 0", "{open} {k:?}\n{}", screen(&wp));
        f(&mut wp, F::Print);
        assert!(!wp.has_screens());
    }
    // the wheel is no key, and the 6.2 box keeps its rules
    let mut wp = fresh(false);
    f(&mut wp, F::Print);
    wp.mouse(MouseKind::Wheel(-1), 5, 5);
    assert!(wp.has_screens());
    let mut wp = fresh(true);
    f(&mut wp, F::Print);
    f(&mut wp, F::Print);
    typed(&mut wp, "q");
    assert!(wp.has_screens());
    crate::dlg::set(false);
}

/// Screens of 5.1 that another key leaves, each measured there: what is
/// shown after the key ("" the document).
#[test]
fn other_screens_are_left_as_in_51() {
    let mut bad = vec![];
    for (open, keys, key, first) in [
        (F::Setup, "", Input::Func(F::Setup), ""),
        (F::Setup, "", Input::Char('q'), ""),
        (F::Setup, "", Input::Func(F::Left), ""),
        (F::Setup, "3", Input::Func(F::Setup), "Setup"),
        (F::Setup, "3", Input::Char('q'), "Setup"),
        (F::Setup, "2", Input::Func(F::Setup), "Setup"),
        (F::Setup, "1", Input::Func(F::Setup), "Setup"),
        (F::Setup, "6", Input::Func(F::Setup), "Setup"),
        (F::Format, "2", Input::Func(F::Format), "Format"),
        (F::Format, "3", Input::Func(F::Format), "Format"),
        (F::Format, "4", Input::Func(F::Format), "Format"),
        (F::Format, "26", Input::Func(F::Format), "Format: Page"),
        (F::Format, "35", Input::Func(F::Format), ""),
        (F::Format, "35", Input::Char(' '), ""),
        (F::Format, "35", Input::Func(F::Enter), ""),
        (F::Format, "35", Input::Func(F::Exit), ""),
        (F::Format, "35", Input::Char('q'), ""),
        (F::Format, "35", Input::Func(F::Cancel), "Format: Document"),
        (F::ColumnsTable, "13", Input::Func(F::ColumnsTable), "|Columns: 1 On"),
        (F::ColumnsTable, "13", Input::Char('q'), "|Columns: 1 On"),
    ] {
        let mut wp = fresh(false);
        typed(&mut wp, "house");
        f(&mut wp, open);
        typed(&mut wp, keys);
        let opened = screen(&wp).lines().next().unwrap_or_default().to_string();
        wp.input(key.clone());
        let ok = match first.strip_prefix('|') {
            Some(l) => last(&wp).starts_with(l),
            None if first.is_empty() => !wp.has_screens(),
            None => screen(&wp).lines().next() == Some(first),
        };
        if !ok {
            bad.push(format!("{open:?} {keys} ({opened}) {key:?}: wanted {first:?}, shows {:?} / {:?}", screen(&wp).lines().next(), last(&wp)));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_thesaurus_keys_of_51() {
    if crate::spell::thesaurus_for("US").is_none() {
        return;
    }
    const MENU: &str = "1 Replace Word; 2 View Doc; 3 Look Up Word; 4 Clear Column";
    let open = |text: &str| {
        let mut wp = fresh(false);
        // (a Language code: the setting other tests share stays as it is)
        wp.ed().insert_code(Code::Fmt(crate::fmt::Fmt::Lang("US".into())));
        typed(&mut wp, text);
        f(&mut wp, F::Thesaurus);
        wp
    };
    let quit = [Input::Char(' '), Input::Func(F::Enter), Input::Func(F::Cancel), Input::Func(F::Exit)];
    // no word: `Word:`, the choices, the document
    for a in &quit {
        for b in &quit {
            let mut wp = open("");
            assert_eq!(last(&wp), "Word:");
            f(&mut wp, F::Thesaurus);
            assert_eq!(last(&wp), "Word:");
            wp.input(a.clone());
            assert!(last(&wp).starts_with(MENU), "{a:?}: {}", last(&wp));
            // (nothing to replace or clear)
            typed(&mut wp, "14");
            f(&mut wp, F::Thesaurus);
            assert!(last(&wp).starts_with(MENU), "{}", last(&wp));
            wp.input(b.clone());
            assert!(!wp.has_screens(), "{a:?} {b:?}");
            assert_eq!(wp.ed_ref().doc.els.len(), 1);
        }
    }
    // a word looked up in vain: the message, with the choices
    let mut wp = open("");
    typed(&mut wp, "zzqq");
    f(&mut wp, F::Enter);
    assert!(last(&wp).starts_with(MENU) && screen(&wp).contains("Word not found"), "{}", screen(&wp));
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens());
    // a word of the text: the choices at once; View Doc, Look Up, Clear Column
    let mut wp = open("house");
    assert!(last(&wp).starts_with(MENU));
    typed(&mut wp, "2 q");
    assert!(!last(&wp).starts_with(MENU));
    f(&mut wp, F::Enter);
    assert!(last(&wp).starts_with(MENU));
    typed(&mut wp, "3 ");
    assert!(last(&wp).starts_with(MENU), "{}", last(&wp));
    typed(&mut wp, "3ice cream");
    assert_eq!(last(&wp), "Word: ice cream");
    f(&mut wp, F::Cancel);
    typed(&mut wp, "4");
    assert!(last(&wp).starts_with(MENU));
    typed(&mut wp, " ");
    assert!(!wp.has_screens());
}

#[test]
fn not_found_leaves_the_screen_on_time_and_loses_no_key() {
    let mut wp = fresh(false);
    typed(&mut wp, "abc");
    f(&mut wp, F::SearchFwd);
    typed(&mut wp, "zzz");
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.message.as_deref(), Some("* Not found *"));
    let due = wp.message_due().unwrap();
    assert!(!wp.expire_message(due - std::time::Duration::from_millis(100)));
    // a key: the message goes, the key is typed
    typed(&mut wp, "x");
    assert_eq!((wp.message.as_deref(), wp.message_due()), (None, None));
    assert_eq!(wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len()), "abcx");
    f(&mut wp, F::SearchFwd);
    typed(&mut wp, "zzz");
    f(&mut wp, F::SearchFwd);
    let due = wp.message_due().unwrap();
    assert!(wp.expire_message(due) && wp.message.is_none());
}
