//! Round 2.0.10, fixes after the second review (W2): the boxes built on
//! `ibox62.rs` (Drop Cap, Graphics Lines, Borders, Box Options), what the
//! graphics lines and drop caps keep in the files, the start macro and the
//! keys a 6.x keyboard gives no action.

use crate::doc::*;
use crate::fmt::{DropOpt, Fmt};
use crate::gfx::GLine;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn lines(wp: &Wp) -> Vec<String> {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).iter().map(|l| l.trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn fresh(text: &str) -> Wp {
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(true);
    wp.settings.interface = "62".into();
    for c in text.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
    wp
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn done(wp: &mut Wp) {
    wp.close_menus();
    crate::dlg::set(false);
}

fn glines(wp: &Wp) -> Vec<GLine> {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::GLine(l)) = e { Some(l.clone()) } else { None }).collect()
}

/// Three lines: two horizontal ones, then a vertical one; the cursor at
/// the top.
fn three_lines() -> Wp {
    let mut wp = fresh("");
    for _ in 0..2 {
        f(&mut wp, F::Graphics);
        keys(&mut wp, "21");
        f(&mut wp, F::Exit);
        f(&mut wp, F::Enter);
    }
    f(&mut wp, F::Graphics);
    keys(&mut wp, "211");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(glines(&wp).iter().map(|l| l.vertical).collect::<Vec<_>>(), [false, false, true]);
    wp.ed().cursor = 0;
    wp
}

// ------------------------------------------------------------------ F1

/// A vertical line keeps its spacing through a file of 6.x: 0.125" (the
/// spacing a new line of the 6.2 box has) comes back as 0.125", a line
/// whose spacing was never set as such.  Written as the real 6.2 writes
/// them: 150 and 0 for a spacing never set, the distance twice for one set.
#[test]
fn w2_vertical_line_spacing_survives_a_6x_file() {
    let mut d = Document::from_text("x");
    for g in [None, Some(150), Some(240), Some(0), Some(100)] {
        d.els.push(El::Code(Code::GLine(GLine { space2: g, ..GLine::new(true, 0) })));
    }
    let bytes = crate::fmt_wp6w::write(&d);
    let back = crate::fmt_wp6::read(&bytes).unwrap();
    let got: Vec<Option<i32>> = back.els.iter().filter_map(|e| if let El::Code(Code::GLine(l)) = e { Some(l.space2) } else { None }).collect();
    assert_eq!(got, [None, Some(150), Some(240), Some(0), Some(100)]);
    // the spacing words of each line in the file
    let words: Vec<(u16, u16)> = spacing_words(&bytes);
    assert_eq!(words, [(150, 0), (150, 150), (240, 240), (0, 0), (100, 100)]);
    // nothing lost on the save line
    let (_, lost) = crate::fmt_wp6w::report(&d);
    assert!(!lost.iter().any(|l| l.contains("graphics lines")), "{lost:?}");
    // a file of the real 6.2 (one line Spacing 0.2", one untouched, one
    // Centered), when at hand: read as before for the untouched one
    let p = format!("{}/test-out/r210/w2/V1.WPD", env!("CARGO_MANIFEST_DIR"));
    if let Ok(real) = std::fs::read(p) {
        assert_eq!(spacing_words(&real), [(240, 240), (150, 0), (150, 0)]);
        let r = crate::fmt_wp6::read(&real).unwrap();
        let l: Vec<GLine> = r.els.iter().filter_map(|e| if let El::Code(Code::GLine(l)) = e { Some(l.clone()) } else { None }).collect();
        assert_eq!(l.iter().map(|l| (l.halign, l.space2)).collect::<Vec<_>>(), [(0, Some(240)), (0, None), (2, None)]);
    }
}

/// The two spacing words of each vertical line (group DF/03) in a file of 6.x.
fn spacing_words(b: &[u8]) -> Vec<(u16, u16)> {
    let u = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let start = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
    let mut out = vec![];
    let mut i = start;
    while i + 4 < b.len() {
        if b[i] == 0xDF && b[i + 1] == 3 {
            let size = u(i + 2) as usize;
            if size >= 10 && i + size <= b.len() && b[i + size - 1] == 0xDF && u(i + size - 3) as usize == size {
                let g = &b[i..i + size];
                let mut q = 5;
                if g[4] & 0x80 != 0 {
                    q += 1 + 2 * g[5] as usize;
                }
                let d = &g[q + 2 + 16..];
                if d[0] & 1 != 0 {
                    out.push((u16::from_le_bytes([d[12], d[13]]), u16::from_le_bytes([d[14], d[15]])));
                }
                i += size;
                continue;
            }
        }
        i += 1;
    }
    out
}

// ------------------------------------------------------------------ F2

/// The shift of the text beside a drop cap comes back from RTF and ODT;
/// what a file of 6.x cannot keep is named on the save line.
#[test]
fn w2_drop_cap_shift_read_back_and_losses_named() {
    let doc = |shift: i32| {
        let mut d = Document::from_text("Once upon a time\nnext");
        d.els.insert(0, El::Code(Code::Fmt(Fmt::DropCap { lines: 3, margin: false })));
        d.els.insert(0, El::Code(Code::Fmt(Fmt::DropCapOpt(Box::new(DropOpt { shift, ..Default::default() })))));
        d
    };
    let shift_of = |d: &Document| {
        let at = d.els.iter().position(|e| matches!(e, El::Code(Code::Fmt(Fmt::DropCap { .. })))).expect("no drop cap");
        DropOpt::before(&d.els, at).shift
    };
    for s in [0, 1, 75, 120, 600, 2400] {
        let rtf = crate::export::to_rtf(&doc(s));
        let r = crate::rtf::read(rtf.as_bytes()).unwrap();
        assert_eq!(shift_of(&r), s, "RTF {s}");
        let odt = crate::odt::write_odt(&doc(s)).unwrap();
        let o = crate::odt::read_odt(&odt).unwrap();
        assert_eq!(shift_of(&o), s, "ODT {s}");
    }
    // a drop cap without a shift reads as before: no definition in front
    let r = crate::rtf::read(crate::export::to_rtf(&doc(0)).as_bytes()).unwrap();
    assert!(!r.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::DropCapOpt(_))))), "{:?}", r.els);
    // 6.x: the save line names the shift and the room above and below a line
    let mut d = doc(120);
    d.els.push(El::Code(Code::GLine(GLine { space: 60, space2: Some(240), ..GLine::new(false, 0) })));
    let dir = std::env::temp_dir().join(format!("bsw_w2f2_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("x.wpd");
    let mut wp = Wp::new(80, 25);
    wp.ed().doc = d;
    wp.do_save(&p);
    let m = wp.message.clone().unwrap_or_default();
    assert!(m.contains("Saved in WordPerfect 6 format — not kept:") && m.contains("the shift of the text beside a drop cap") && m.contains("the spacing of graphics lines"), "{m}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------------------ F3

/// Select Graphics Line To Edit: Next chosen, then Tab into the number
/// field and a number typed: that number is used (Tab chooses the field
/// as its key or a click does).
#[test]
fn w2_tab_into_the_number_chooses_it() {
    let mut wp = three_lines();
    f(&mut wp, F::Graphics);
    keys(&mut wp, "22");
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("2. (■) Next Graphics Line"), "{}", screen(&wp));
    // Tab until the number is being typed
    for _ in 0..6 {
        if !screen(&wp).contains("2. (") {
            break;
        }
        f(&mut wp, F::Tab);
    }
    assert!(screen(&wp).contains("(■) Graphics Line Number"), "{}", screen(&wp));
    keys(&mut wp, "3");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("═ Edit Graphics Line ═") && screen(&wp).contains("[Vertical"), "{}", screen(&wp));
    done(&mut wp);
}

// ------------------------------------------------------------------ F4

/// F7 while a value that cannot be taken is being typed: its message, and
/// the box stays with the value being typed (as Enter does); nothing is
/// done to the document.
#[test]
fn w2_f7_with_a_bad_value_stays() {
    let mut wp = three_lines();
    let before = wp.ed_ref().doc.els.clone();
    f(&mut wp, F::Graphics);
    keys(&mut wp, "22");
    keys(&mut wp, "10");
    f(&mut wp, F::Exit);
    assert_eq!(wp.message.as_deref(), Some("A graphics line number is 1 or more"));
    assert!(screen(&wp).contains("═ Select Graphics Line To Edit ═") && !screen(&wp).contains("Edit Graphics Line ═"), "{}", screen(&wp));
    // Enter likewise; a good number then goes on
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("═ Select Graphics Line To Edit ═"));
    f(&mut wp, F::Backspace);
    keys(&mut wp, "2");
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("═ Edit Graphics Line ═"), "{}", screen(&wp));
    f(&mut wp, F::Esc);
    wp.close_menus();
    // Create: Horizontal Position Set, 5abc, F7
    f(&mut wp, F::Graphics);
    keys(&mut wp, "21");
    keys(&mut wp, "2");
    f(&mut wp, F::Home);
    f(&mut wp, F::Enter);
    keys(&mut wp, "5abc");
    f(&mut wp, F::Exit);
    assert_eq!(wp.message.as_deref(), Some("Not a measure: 5abc"));
    assert!(screen(&wp).contains("═ Create Graphics Line ═") && screen(&wp).contains("5abc"), "{}", screen(&wp));
    assert_eq!(wp.ed_ref().doc.els, before);
    // a click on Cancel still cancels
    f(&mut wp, F::Esc);
    f(&mut wp, F::Esc);
    assert!(!screen(&wp).contains("═ Create Graphics Line ═"), "{}", screen(&wp));
    wp.close_menus();
    assert_eq!(wp.ed_ref().doc.els, before);
    done(&mut wp);
}

// ------------------------------------------------------------------ F5

/// One change of a line is one step of Undo, in the box of 6.2 and on the
/// line screen of 5.1.
#[test]
fn w2_one_edit_of_a_line_is_one_undo_step() {
    let mut wp = three_lines();
    let before = wp.ed_ref().doc.els.clone();
    f(&mut wp, F::Graphics);
    keys(&mut wp, "22");
    keys(&mut wp, "11");
    f(&mut wp, F::Exit);
    keys(&mut wp, "4");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    keys(&mut wp, "0.1");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens() || !screen(&wp).contains("Edit Graphics Line"), "{}", screen(&wp));
    wp.close_menus();
    assert_eq!(glines(&wp)[0].width, 120);
    assert!(wp.ed().undo());
    assert_eq!(wp.ed_ref().doc.els, before, "one Undo brings the old line back");
    crate::dlg::set(false);
    // 5.1: the line screen
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(false);
    wp.ed().doc.els = vec![El::Code(Code::GLine(GLine::new(false, 0))), El::Ch('x')];
    wp.ed().cursor = 2;
    let before = wp.ed_ref().doc.els.clone();
    assert!(crate::gfxui::edit_line_at(&mut wp, 0));
    keys(&mut wp, "4");
    for _ in 0..10 {
        f(&mut wp, F::Backspace);
    }
    keys(&mut wp, "0.1");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert_eq!(glines(&wp)[0].width, 120);
    assert_eq!(wp.ed_ref().cursor, 1, "the cursor after the line, as before");
    assert!(wp.ed().undo());
    assert_eq!(wp.ed_ref().doc.els, before);
}

// ------------------------------------------------------------------ F6

/// Every box built on ibox62 opened and left untouched, then the menus
/// closed from outside (`close_menus`, as a macro or the coach does):
/// the document is not changed and not marked changed.  A box where
/// something was changed does its OK, as the other boxes of 6.2 do.
#[test]
fn w2_untouched_boxes_closed_from_outside_change_nothing() {
    type Open = (&'static str, fn(&mut Wp));
    let opens: Vec<Open> = vec![
        ("Drop Cap", |wp| {
            f(wp, F::Format);
            keys(wp, "68");
        }),
        ("Edit Drop Cap Definition", |wp| {
            f(wp, F::Format);
            keys(wp, "68e");
        }),
        ("Drop Cap Font", |wp| {
            f(wp, F::Format);
            keys(wp, "68ef");
        }),
        ("Drop Cap Font", |wp| {
            let b = crate::dropcap62::font_box_alone(wp);
            wp.push(b);
        }),
        ("Create Graphics Line", |wp| {
            f(wp, F::Graphics);
            keys(wp, "21");
        }),
        ("Horizontal Graphics Line Spacing", |wp| {
            f(wp, F::Graphics);
            keys(wp, "218");
        }),
        // (over Edit Graphics Line of the vertical line: a new one would
        // be a changed Create box)
        ("Vertical Graphics Line Spacing", |wp| {
            f(wp, F::Graphics);
            keys(wp, "2213");
            f(wp, F::Exit);
            keys(wp, "8");
        }),
        ("Select Graphics Line To Edit", |wp| {
            f(wp, F::Graphics);
            keys(wp, "22");
        }),
        ("Edit Graphics Line", |wp| {
            f(wp, F::Graphics);
            keys(wp, "22");
            f(wp, F::Exit);
        }),
        ("Paragraph Border", |wp| {
            let b = crate::border62::para_box(wp);
            wp.push(b);
        }),
        ("Page Border", |wp| {
            let b = crate::border62::page_box(wp);
            wp.push(b);
        }),
        ("Column Border", |wp| {
            let b = crate::border62::col_box(wp);
            wp.push(b);
        }),
        ("Border Styles", |wp| {
            let b = crate::border62::styles_box(wp);
            wp.push(b);
        }),
        ("Options", |wp| {
            let b = crate::boxopt62::options_box(wp, crate::gfx::BoxKind::Figure);
            wp.push(b);
        }),
    ];
    for (name, open) in opens {
        let mut wp = three_lines();
        wp.ed().cursor = wp.ed_ref().doc.els.len();
        keys(&mut wp, "Some text");
        wp.ed().cursor = wp.ed_ref().doc.els.len() - 4;
        wp.ed().modified = false;
        let (els, cursor) = (wp.ed_ref().doc.els.clone(), wp.ed_ref().cursor);
        open(&mut wp);
        let s = screen(&wp);
        assert!(s.contains(name), "{name}: not open\n{s}");
        wp.close_menus();
        assert!(!wp.has_screens(), "{name}");
        assert_eq!(wp.ed_ref().doc.els, els, "{name}: the document changed");
        assert!(!wp.ed_ref().modified, "{name}: marked changed");
        assert_eq!(wp.ed_ref().cursor, cursor, "{name}");
        crate::dlg::set(false);
    }
    // something changed: as its OK
    let mut wp = fresh("Hello world");
    f(&mut wp, F::Format);
    keys(&mut wp, "68e3");
    f(&mut wp, F::Up);
    wp.close_menus();
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::DropCap { lines: 4, .. })))), "{:?}", wp.ed_ref().doc.els);
    // a value only tabbed through changes nothing
    let mut wp = fresh("Hello world");
    let els = wp.ed_ref().doc.els.clone();
    f(&mut wp, F::Format);
    keys(&mut wp, "68e");
    for _ in 0..4 {
        f(&mut wp, F::Tab);
    }
    wp.close_menus();
    assert_eq!(wp.ed_ref().doc.els, els);
    done(&mut wp);
}

// ------------------------------------------------------------------ F7

/// The start macro is left only when a crash copy was recovered, never
/// because the document changed (a key typed ahead, another macro).
#[test]
fn w2_start_macro_not_dropped_for_a_changed_document() {
    let dir = std::env::temp_dir().join(format!("bsw_w2f7_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("GREET.WPM"), "Type(\"hello\")").unwrap();
    let mut w = crate::mac6_tests::wp();
    w.macro_dirs = vec![dir.clone()];
    crate::queue_start_macro(&w, Some("GREET".into()));
    // a key typed before the first pump
    w.input(Input::Char('a'));
    assert!(w.ed_ref().modified);
    crate::pump(&mut w);
    for _ in 0..20 {
        if !crate::pump(&mut w) {
            break;
        }
    }
    let t = w.ed_ref().doc.plain_text(0, w.ed_ref().doc.len());
    assert!(t.contains("hello"), "{t:?} {:?}", w.message);
    // a crash copy recovered meanwhile: left for the user, with the reason
    let mut w = crate::mac6_tests::wp();
    w.macro_dirs = vec![dir.clone()];
    crate::queue_start_macro(&w, Some("GREET".into()));
    w.take_recovered(Document::from_text("saved"), None);
    crate::pump(&mut w);
    let t = w.ed_ref().doc.plain_text(0, w.ed_ref().doc.len());
    assert_eq!(t, "saved");
    assert!(w.message.as_deref().is_some_and(|m| m.contains("GREET") && m.contains("not played")), "{:?}", w.message);
    crate::queue_start_macro(&w, None);
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------------------------ F8

/// A 6.x keyboard that gives Esc (Cancel) no action: in a header the note
/// is shown and Esc still does its usual action.
#[test]
fn w2_cancel_and_exit_keep_their_action() {
    use crate::keys::{K, KeyIn, Mods};
    let lacking = (0xE000u16..=0xEFFF).find(|&v| crate::wpk::word_action(v).is_none() && !crate::wpk::word6_name(v).starts_with("Command ")).unwrap();
    let d = crate::wpk::tests::v6_file(&[(crate::wpk::tests::ext_off(0x41), lacking)], &[], &[], &[]);
    let mut w = crate::mac6_tests::wp();
    w.alternate_keys = false;
    w.keyboard = Some(crate::wpk::parse(&d, "MINE.WPK").unwrap());
    let f7 = KeyIn { k: K::F(7), m: Mods::default() };
    crate::subedit::open(&mut w, "Header A", vec![], false, |_, _| {});
    assert!(w.screens.iter().any(|s| s.kind() == crate::ui::ScreenKind::SubEdit));
    crate::dispatch_key(&mut w, f7);
    assert!(!w.screens.iter().any(|s| s.kind() == crate::ui::ScreenKind::SubEdit), "shut in the header");
}

// ------------------------------------------------------------------ F9

/// A vertical line Centered in the box of 6.2 is named Centered in Reveal
/// Codes of 6.2 (Between Columns in 5.1, where that is its name) and is
/// drawn halfway between the margins; Spacing shows as the box shows it;
/// a Centered line of a real 6.2 file is read as centred.
#[test]
fn w2_centered_vertical_line_and_spacing_names() {
    let mut wp = fresh("");
    f(&mut wp, F::Graphics);
    keys(&mut wp, "211");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    keys(&mut wp, "2");
    f(&mut wp, F::End);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("[Centered        ↕]"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    let l = glines(&wp)[0].clone();
    let code = crate::reveal::code_text(&Code::GLine(l.clone()));
    assert!(code.starts_with("[VLine:Centered,") && code.ends_with(",Spacing 0.125\"]"), "{code}");
    let d = &wp.ed_ref().doc;
    let m = crate::layout::MonoMetrics;
    let pages = crate::page::build_pages(d, &crate::layout::layout(d, &m), &m);
    let mid = d.init.left + (d.init.page_width - d.init.left - d.init.right) / 2;
    assert!(pages[0].rules.iter().any(|r| (r.0 + r.2 / 2 - mid).abs() <= 1), "{:?}", pages[0].rules);
    crate::dlg::set(false);
    assert!(crate::reveal::code_text(&Code::GLine(l)).starts_with("[VLine:Between Columns,"));
    // the reader of 6.x: Centered (9) is centred, Between Columns (2) as before
    let mut d = Document::from_text("x");
    d.els.push(El::Code(Code::GLine(GLine { halign: 2, ..GLine::new(true, 0) })));
    let mut bytes = crate::fmt_wp6w::write(&d);
    let back = crate::fmt_wp6::read(&bytes).unwrap();
    assert!(back.els.iter().any(|e| matches!(e, El::Code(Code::GLine(l)) if l.halign == 2)));
    // (the byte of the horizontal position: 2 Between Columns → 9 Centered)
    let at = (0..bytes.len() - 2).find(|&i| bytes[i] == 0xDF && bytes[i + 1] == 3).unwrap();
    let hk = (at..bytes.len() - 1).find(|&i| bytes[i] == 1 && bytes[i + 1] == 2).unwrap() + 1;
    bytes[hk] = 9;
    let back = crate::fmt_wp6::read(&bytes).unwrap();
    assert!(back.els.iter().any(|e| matches!(e, El::Code(Code::GLine(l)) if l.halign == 2)), "{:?}", back.els);
}

/// SHOWCODE moving the screen up: the places the mouse clicks follow the
/// painted screen (none of the editing screen while it is cleared).
#[test]
fn w2_mouse_follows_a_scrolled_macro_screen() {
    let mut w = crate::mac6_tests::wp();
    for c in "line one".chars() {
        w.input(Input::Char(c));
    }
    // (Reveal Codes: its codes and characters are places to click)
    w.ed().reveal = true;
    let hits = |w: &Wp| {
        let mut g = crate::grid::Grid::new(w.cols, w.rows, w.theme.normal);
        w.draw(&mut g);
        w.hits.borrow().iter().map(|h| h.row).collect::<Vec<_>>()
    };
    let rows = hits(&w);
    assert!(!rows.is_empty());
    // two lines below the bottom line, then a PAUSE to look at it
    crate::mac6_vm::run_source(&mut w, "S", "SHOWPOSITION(0;-1) SHOWCODE(6) SHOWCODE(6) PAUSE").unwrap();
    crate::pump(&mut w);
    assert!(crate::mac6_vm::is_running(&w));
    let mut want: Vec<usize> = rows.iter().filter_map(|r| r.checked_sub(2)).collect();
    let mut moved = hits(&w);
    want.sort();
    moved.sort();
    assert_eq!(moved, want, "{rows:?}");
    // cleared (SHOWCODE 8): none
    for k in [crate::keys::K::Esc, crate::keys::K::F(1)] {
        if crate::mac6_vm::is_running(&w) {
            crate::dispatch_key(&mut w, crate::keys::KeyIn { k, m: crate::keys::Mods::default() });
            crate::pump(&mut w);
        }
    }
    assert!(!crate::mac6_vm::is_running(&w));
    crate::mac6_vm::run_source(&mut w, "S", "SHOWCODE(8) PAUSE").unwrap();
    crate::pump(&mut w);
    assert!(crate::mac6_vm::is_running(&w) && hits(&w).is_empty());
    for k in [crate::keys::K::Esc, crate::keys::K::F(1)] {
        crate::dispatch_key(&mut w, crate::keys::KeyIn { k, m: crate::keys::Mods::default() });
    }
}
