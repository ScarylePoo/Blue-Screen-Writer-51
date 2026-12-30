//! Tests of fix helper FB of round 2.0.13: what the review found in the
//! editing engine (screen moves that never end, Join and Split of cells with
//! formulas and hidden text, the marks of List Files, Paste, page ranges).

use crate::doc::{Code, ColKind, Document, El, Mark, NoteKind};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::layout::{MonoMetrics, layout};
use crate::tables;
use crate::ui::{MouseKind, Wp};

struct Usual;
impl Drop for Usual {
    fn drop(&mut self) {
        crate::dlg::set(false);
        crate::compat::load(&crate::settings::Settings::default());
    }
}

fn fresh(six: bool, cols: usize, rows: usize) -> Wp {
    crate::dlg::set(six);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(cols, rows);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.settings.screen_mode = "text".into();
    wp.settings.default_dir = None;
    wp.cwd = std::env::temp_dir();
    wp
}
fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}
fn draw(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}
fn t(s: &str) -> Vec<El> {
    s.chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) }).collect()
}
fn c(x: Code) -> El {
    El::Code(x)
}

struct Rng(u64);
impl Rng {
    fn n(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % n as u64) as usize
    }
}

fn mkdoc(r: &mut Rng, subdocs: bool, spacing: bool) -> Vec<El> {
    let mut els = vec![];
    let mut in_cols = false;
    for _ in 0..(4 + r.n(14)) {
        match r.n(12) {
            0 | 1 if spacing => els.push(c(Code::LineSpacing([100, 150, 200, 300, 250, 120][r.n(6)]))),
            2 => els.extend(t(&"some words to wrap ".repeat(1 + r.n(30)))),
            3 => els.extend(t("line\nline\n")),
            4 => els.push(c(Code::Comment("a remark".into()))),
            5 if subdocs => els.push(c(Code::Mark([Mark::Subdoc("S.TXT".into()), Mark::SubdocStart("S.TXT".into()), Mark::SubdocEnd("S.TXT".into())][r.n(3)].clone()))),
            6 => els.push(c(Code::HPg)),
            7 if !in_cols => {
                // a table
                let (nr, nc) = (1 + r.n(3), 1 + r.n(3));
                els.push(c(Code::TblDef { cols: vec![7800 / nc as i32; nc] }));
                for _ in 0..nr {
                    els.push(c(Code::Row));
                    for _ in 0..nc {
                        els.push(c(Code::Cell));
                        if spacing && r.n(3) == 0 {
                            els.push(c(Code::LineSpacing([100, 200, 300][r.n(3)])));
                        }
                        if subdocs && r.n(4) == 0 {
                            els.push(c(Code::Mark(Mark::Subdoc("T.TXT".into()))));
                        }
                        els.extend(t(&"cell text ".repeat(r.n(5))));
                        if r.n(4) == 0 {
                            els.extend(t("\nmore"));
                        }
                    }
                }
                els.push(c(Code::TblOff));
            }
            8 if !in_cols => {
                els.push(c(Code::ColDef { kind: [ColKind::Newspaper, ColKind::Parallel][r.n(2)], cols: vec![(1200, 4500), (5100, 9000)] }));
                els.push(c(Code::ColOn));
                in_cols = true;
            }
            9 if in_cols => {
                els.push(c(Code::ColOff));
                in_cols = false;
            }
            10 => {
                let mut n = t("note text");
                if subdocs && r.n(2) == 0 {
                    n.insert(2, c(Code::Mark(Mark::Subdoc("N.TXT".into()))));
                }
                if spacing && r.n(2) == 0 {
                    n.insert(0, c(Code::LineSpacing(200)));
                }
                els.push(c(Code::Note { kind: NoteKind::Foot, els: n }));
            }
            _ => els.extend(t("ab cd\n")),
        }
    }
    els
}

fn set(wp: &mut Wp, els: Vec<El>) {
    wp.ed().doc.els = els;
    wp.ed().cursor = 0;
    wp.ed().relayout();
    wp.after_edit();
}

/// The places Down (or Up) goes round in from `from`, if it does.
fn cycle(wp: &mut Wp, down: bool, from: usize) -> Option<Vec<usize>> {
    let e = wp.ed();
    e.cursor = from;
    let mut seen = vec![from];
    for _ in 0..400 {
        let b = e.cursor;
        if down { e.down() } else { e.up() }
        if e.cursor == b {
            return None;
        }
        if let Some(k) = seen.iter().position(|x| *x == e.cursor) {
            return Some(seen[k..].to_vec());
        }
        seen.push(e.cursor);
    }
    Some(vec![])
}

/// Random keys: no panic, no hang, the cursor on the screen, the text unchanged.
fn random_run(seed: u64) -> Result<(), String> {
    let mut r = Rng(seed * 104729 + 3);
    let els = mkdoc(&mut r, true, true);
    let (cols, rows) = [(80, 25), (40, 10), (80, 6), (20, 8), (80, 25)][seed as usize % 5];
    let mut wp = fresh(seed % 3 == 2, cols, rows);
    set(&mut wp, els.clone());
    match seed % 6 { 1 => { wp.ed().reveal = true; } 2 => { wp.split = Some(rows / 2); } _ => {} }
    wp.after_edit();
    let mut log = vec![];
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for step in 0..250 {
            let k = r.n(16);
            log.push(k);
                        match k {
                0 => f(&mut wp, F::Up),
                1 => f(&mut wp, F::Down),
                2 => f(&mut wp, F::Left),
                3 => f(&mut wp, F::Right),
                4 => { f(&mut wp, F::Home); f(&mut wp, F::Up) }
                5 => { f(&mut wp, F::Home); f(&mut wp, F::Down) }
                6 => f(&mut wp, F::ScreenUp),
                7 => f(&mut wp, F::ScreenDown),
                8 => f(&mut wp, F::PgUp),
                9 => f(&mut wp, F::PgDn),
                10 => { f(&mut wp, F::Home); f(&mut wp, F::Home); f(&mut wp, if r.n(2) == 0 { F::Up } else { F::Down }) }
                11 => f(&mut wp, F::Block),
                12 => f(&mut wp, F::End),
                13 | 14 => { let (x, y) = (r.n(cols), r.n(rows)); wp.mouse(MouseKind::Down, x, y); wp.mouse(MouseKind::Up, x, y) }
                _ => { f(&mut wp, F::Home); f(&mut wp, F::Left) }
            }
            while wp.has_screens() { f(&mut wp, F::Cancel); }
            let g = draw(&wp);
            let e = wp.ed_ref();
            if wp.cur == 0 && e.doc.els != els { return Err(format!("step {step}: text changed")); }
            if e.cursor > e.doc.els.len() { return Err(format!("step {step}: cursor out")); }
            match g.cursor {
                None => return Err(format!("step {step} key {k}: no cursor on screen (cursor {} top_row {})", e.cursor, e.top_row)),
                Some((_, y)) if y >= rows => return Err(format!("step {step}: cursor row {y}")),
                _ => {}
            }
        }
        Ok(())
    }));
    let doc = crate::ui::els_to_prompt(&els);
    match res {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(format!("seed {seed} {cols}x{rows} mode {}: {e} keys {:?}\n{doc}", seed % 6, &log[log.len().saturating_sub(8)..])),
        Err(p) => Err(format!("seed {seed} {cols}x{rows} mode {}: PANIC {:?} keys {:?}\n{doc}", seed % 6, p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())), &log[log.len().saturating_sub(8)..])),
    }
}


// ------------------------------------- 1: screen moves that never end

/// The random documents and keys of seeds `seeds`, each with a watchdog.
fn random_keys(seeds: impl Iterator<Item = u64>) {
    let mut fails = vec![];
    for seed in seeds {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(random_run(seed));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(20)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => fails.push(e),
            Err(_) => fails.push(format!("seed {seed}: HANG")),
        }
    }
    let lines: Vec<&str> = fails.iter().filter_map(|x| x.lines().next()).collect();
    assert!(fails.is_empty(), "{} fail\n{}", fails.len(), lines.join("\n"));
}

/// (seeds 79 and 115 ran for ever: Reveal Codes on, line spacing, columns
/// followed by a table; Home,Down and Screen Down)
#[test]
fn random_keys_never_hang() {
    random_keys((0..30).chain([79, 115]));
}

/// The whole probe of the reviewer: `cargo test --release -- --ignored random_keys_long`.
#[test]
#[ignore]
fn random_keys_long() {
    random_keys(0..400);
}

/// Down and Up never run in a circle, with Reveal Codes on either.
#[test]
fn down_and_up_have_no_circle_under_reveal() {
    let mut found = vec![];
    for seed in (0..60u64).chain([79, 115]) {
        let mut r = Rng(seed * 104729 + 3);
        let mut wp = fresh(false, 80, 25);
        set(&mut wp, mkdoc(&mut r, true, true));
        wp.ed().reveal = true;
        wp.after_edit();
        let starts: Vec<usize> = wp.ed_ref().layout.lines.iter().map(|l| l.start).collect();
        for from in starts {
            found.extend([true, false].into_iter().filter_map(|down| cycle(&mut wp, down, from).map(|c| (seed, down, c))));
        }
    }
    assert!(found.is_empty(), "{found:?}");
}

// --------------------------------------------------- 2, 3: Join and Split

fn keys(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(Input::Char(ch));
    }
}
fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}
fn text(wp: &Wp) -> String {
    wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len())
}
fn screen(wp: &Wp) -> Vec<String> {
    draw(wp).cells.chunks(wp.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}
fn go(wp: &mut Wp, r: usize, c: usize) {
    let e = wp.ed();
    let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
    tables::goto_cell(e, &t, r, c);
}
/// A table with the texts `rows`; a text that starts with `=` is a formula.
fn table(rows: &[&[&str]]) -> Wp {
    let mut wp = fresh(false, 80, 25);
    tables::create_table(&mut wp, rows[0].len(), rows.len());
    for formulas in [false, true] {
        for (r, row) in rows.iter().enumerate() {
            for (k, s) in row.iter().enumerate().filter(|x| x.1.starts_with('=') == formulas) {
                go(&mut wp, r, k);
                if !formulas {
                    keys(&mut wp, s);
                    continue;
                }
                let e = wp.ed();
                let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
                crate::math::set_formula(&mut e.doc.els, &t, r, k, Some(s[1..].into()));
                crate::math::calc_table(&mut e.doc.els, t.def);
                e.relayout();
            }
        }
    }
    go(&mut wp, 0, 0);
    wp
}
/// Table Edit, Block, Right, 7 Join, Yes; then Calculate.
fn join_right(wp: &mut Wp) -> String {
    go(wp, 0, 0);
    wp.push(Box::new(tables::TableEdit::default()));
    wp.after_edit();
    f(wp, F::Block);
    f(wp, F::Right);
    keys(wp, "7y");
    f(wp, F::Exit);
    assert!(!wp.has_screens());
    let e = wp.ed();
    let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
    crate::math::calc_table(&mut e.doc.els, t.def);
    let t = tables::table_at(&e.doc.els, e.cursor).unwrap();
    let (a, b) = t.cell_range(&e.doc.els, 0, 0);
    crate::ui::els_to_prompt(&e.doc.els[a..b])
}

#[test]
fn join_keeps_the_text_beside_a_formula() {
    let _u = Usual;
    // (the real 5.1: the result stays as text, the joined cell has no formula)
    let mut wp = table(&[&["Total", "=A2+B2"], &["5", "7"]]);
    let cell = join_right(&mut wp);
    assert!(cell.contains("Total") && cell.ends_with("12.00") && !cell.contains("Formula"), "{cell}");
    // the first cell the formula: nothing is written over the second one's text
    let mut wp = table(&[&["=A2+B2", "Paid"], &["5", "7"]]);
    let cell = join_right(&mut wp);
    assert!(cell.contains("12.00") && cell.ends_with("Paid") && !cell.contains("Formula"), "{cell}");
    // both, also over each other
    let mut wp = table(&[&["=A2+B2", "=A2*B2"], &["5", "7"]]);
    let cell = join_right(&mut wp);
    assert!(cell.contains("12.00") && cell.ends_with("35.00"), "{cell}");
    // with nothing beside it the formula stays, and goes on calculating
    let mut wp = table(&[&["=A2+B2", ""], &["5", "7"]]);
    let cell = join_right(&mut wp);
    assert!(cell.contains("Formula") && cell.ends_with("12.00"), "{cell}");
}

/// Two numbers joined in a cell with a number type are not one number.
#[test]
fn join_keeps_numbers_apart_in_a_cell_with_a_number_type() {
    use crate::doc::NumScope;
    let _u = Usual;
    let mut wp = table(&[&["5", "7"], &["1", "2"]]);
    let def = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Cell))).unwrap();
    let fmt = crate::doc::CellNum { kind: crate::doc::NumKind::Fixed, ..Default::default() };
    wp.ed().doc.els.insert(def + 1, c(Code::NumType { scope: NumScope::Cell, fmt }));
    wp.ed().relayout();
    let cell = join_right(&mut wp);
    assert!(cell.contains('5') && cell.contains('7') && !cell.contains("57"), "{cell}");
}

/// A joined cell of a file from elsewhere, with text in the cell it covers.
#[test]
fn split_keeps_the_text_under_a_joined_cell() {
    let _u = Usual;
    let note = c(Code::Note { kind: NoteKind::Foot, els: t("n") });
    for (own, hidden) in [("left\tmid", t("HIDDEN")), ("left", t("HIDDEN")), ("left\tmid", [vec![note.clone()], t("HIDDEN")].concat())] {
        let own: Vec<El> = own.chars().map(|x| if x == '\t' { c(Code::Tab) } else { El::Ch(x) }).collect();
        let els = [
            vec![c(Code::TblDef { cols: vec![3000, 3000] }), c(Code::Row), c(Code::Cell), c(Code::Join { cols: 2, rows: 1 })],
            own.clone(),
            vec![c(Code::Cell)],
            hidden.clone(),
            vec![c(Code::Row), c(Code::Cell), El::Ch('a'), c(Code::Cell), El::Ch('b'), c(Code::TblOff)],
        ]
        .concat();
        let mut wp = fresh(false, 80, 25);
        set(&mut wp, els);
        wp.ed().cursor = 5;
        go(&mut wp, 0, 0);
        assert!(tables::split_cell(&mut wp, false, 2));
        let s = codes(&wp);
        assert!(s.contains("left") && s.contains("HIDDEN") && s.contains("mid") == (own.len() > 4) && !s.contains("midHIDDEN"), "{s}");
        let notes = |els: &[El]| els.iter().filter(|e| matches!(e, El::Code(Code::Note { .. }))).count();
        assert_eq!(notes(&wp.ed_ref().doc.els), notes(&hidden), "{s}");
    }
}

// --------------------------------------------------------- 4: List Files

#[test]
fn list_files_keeps_the_marks_and_the_new_name_replaces_the_old() {
    let _u = Usual;
    let dir = std::env::temp_dir().join(format!("bsw51_fb_{}_{:?}", std::process::id(), std::thread::current().id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    for k in 0..4 {
        std::fs::write(dir.join(format!("f{k}.txt")), "x").unwrap();
    }
    let mut wp = fresh(false, 80, 25);
    wp.cwd = dir.clone();
    f(&mut wp, F::List);
    f(&mut wp, F::Enter);
    let stars = |wp: &Wp| screen(wp).iter().filter(|l| l.contains(".txt*") || l.contains('*') && l.contains(".txt")).count();
    // (to the first file, then two marks: f0 and f1)
    keys(&mut wp, "nf0");
    f(&mut wp, F::Enter);
    keys(&mut wp, "**");
    assert_eq!(stars(&wp), 2, "{}", screen(&wp).join("\n"));
    // 7 Other Directory, 8 Copy, 2 Delete, 3 Move/Rename: Cancel leaves them
    for k in ["7", "8", "2", "3"] {
        keys(&mut wp, k);
        f(&mut wp, F::Cancel);
        assert_eq!(stars(&wp), 2, "after {k} and Cancel\n{}", screen(&wp).join("\n"));
    }
    // a directory that is not there, No; and the prompt left empty
    keys(&mut wp, "7nowhere");
    f(&mut wp, F::Enter);
    keys(&mut wp, "n");
    assert_eq!(stars(&wp), 2, "{}", screen(&wp).join("\n"));
    assert!(!dir.join("nowhere").exists());
    // Copy: the marks stay on the same files, also when others come before them
    // (the real 5.1 asks "Copy marked files? No (Yes)" first, measured in
    // round 2.0.14, rig runs MSl3 and MSc3: y goes on to "Copy all marked files to:")
    keys(&mut wp, "8ysub");
    f(&mut wp, F::Enter);
    assert!(dir.join("sub").join("f1.txt").exists());
    assert_eq!(stars(&wp), 2);
    std::fs::write(dir.join("a.txt"), "x").unwrap();
    keys(&mut wp, "7");
    f(&mut wp, F::Cancel);
    let s = screen(&wp);
    assert_eq!(stars(&wp), 2);
    assert!(s.iter().any(|l| l.contains("a.txt") && !l.contains('*')), "{}", s.join("\n"));
    // 3 Move/Rename: the first letter replaces the name shown; a cursor key keeps it
    // (behind "Move marked files? No (Yes)" and its No, as measured on the
    // real 5.1 in round 2.0.14, rig runs MSl4 and MSs3: then it is the file at the bar)
    keys(&mut wp, "3n");
    f(&mut wp, F::End);
    keys(&mut wp, "Q");
    assert!(screen(&wp).pop().unwrap().ends_with(".txtQ"), "{}", screen(&wp).join("\n"));
    f(&mut wp, F::Cancel);
    keys(&mut wp, "3nZ");
    assert_eq!(screen(&wp).pop().unwrap(), "New name: Z");
    f(&mut wp, F::Cancel);
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------------- 5: Paste, page ranges

/// Edit, Paste of the 5.1 menu bar, Ctrl-V where it is Paste, and Paste in
/// a macro: what was copied last, here or elsewhere; Retrieve stays the
/// block of this program.
#[test]
fn paste_takes_what_is_newer_everywhere() {
    let _u = Usual;
    let from_menu = |wp: &mut Wp| {
        f(wp, F::MenuBar);
        keys(wp, "ep");
        assert!(!wp.has_screens());
    };
    let ctrl_v = |wp: &mut Wp| {
        let mut s = crate::settings::Settings::default();
        crate::compat::set(&mut s, "shortcuts", true);
        crate::compat::load(&s);
        f(wp, F::CtrlLetter('V'));
        crate::compat::load(&crate::settings::Settings::default());
    };
    let ways: [&dyn Fn(&mut Wp); 3] = [&from_menu, &ctrl_v, &|wp| wp.shortcut62('V')];
    for paste in ways {
        let mut wp = fresh(false, 80, 25);
        wp.ed().set_els(vec![c(Code::AttrOn(crate::doc::Attr::Bold)), El::Ch('b'), c(Code::AttrOff(crate::doc::Attr::Bold)), El::Ch('c')]);
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 3;
        f(&mut wp, F::Move);
        keys(&mut wp, "12");
        f(&mut wp, F::Cancel);
        wp.ed().cursor = 4;
        let bolds = |wp: &Wp| wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::AttrOn(_)))).count();
        // copied here: with its codes
        paste(&mut wp);
        assert_eq!((text(&wp).as_str(), bolds(&wp)), ("bcb", 2));
        // copied elsewhere since: that
        crate::clipboard::from_another_program("new");
        paste(&mut wp);
        assert_eq!(text(&wp), "bcbnew");
        // Ctrl-F4, 4 Retrieve, 1 Block, and Shift-F10 Enter: the own block
        f(&mut wp, F::Move);
        keys(&mut wp, "41");
        assert_eq!(text(&wp), "bcbnewb");
        f(&mut wp, F::Retrieve);
        f(&mut wp, F::Enter);
        assert_eq!(text(&wp), "bcbnewbb");
        // Undo takes one paste back
        assert!(wp.ed().undo());
        assert_eq!(text(&wp), "bcbnewb");
    }
}

/// The page numbers of an index: a row (`1-3`) only of pages that follow
/// each other in the document.
#[test]
fn page_ranges_join_only_pages_that_follow_each_other() {
    let index = |pages: &[(bool, bool)]| {
        let mut d = Document::new();
        for &(restart, marked) in pages {
            if restart {
                d.els.push(c(Code::PageNumber(1)));
            }
            d.els.push(El::Ch('x'));
            if marked {
                d.els.push(c(Code::Mark(Mark::Index { heading: "Apple".into(), sub: String::new() })));
                d.els.push(c(Code::Mark(Mark::ToA { section: 1, short: "Roe".into(), full: "Roe".into() })));
            }
            d.els.push(c(Code::HPg));
        }
        d.els.push(c(Code::Mark(Mark::DefIndex { style: 2, concordance: String::new() })));
        d.els.push(c(Code::HPg));
        d.els.push(c(Code::Mark(Mark::DefToA { section: 1, dots: false, underline: true, blank: false })));
        crate::marktext::generate_with(&mut d, &mut |d| layout(d, &MonoMetrics), &|_| None);
        let s = d.plain_text(0, d.len());
        // the whole entry without its heading
        let of = |w: &str| s.split(['\n', '\u{c}']).rev().find(|l| l.contains(w)).unwrap_or("").replace(w, "").trim().to_string();
        // the index is defined with "(Page #) follows entry": the real 5.1
        // puts every page and every row of pages in parentheses of its
        // own, `(1), (2), (4), (5)` (measured in round 2.0.14, real 5.1,
        // an index of this definition generated there); the table of
        // authorities has the same pages without them
        let pages = of("Roe");
        assert_eq!(of("Apple"), pages.split(", ").map(|p| format!("({p})")).collect::<Vec<_>>().join(", "));
        pages
    };
    let (y, n) = ((false, true), (false, false));
    assert_eq!(index(&[y, y, y, y, n, y, y]), "1-4, 6, 7");
    // numbers that start again: as the real 5.1, in the order of the document
    assert_eq!(index(&[n, y, y, (true, true), n, y, y]), "2, 3, 1, 3, 4");
    assert_eq!(index(&[y, y, y, (true, true), n, y, y]), "1-3, 1, 3, 4");
    assert_eq!(index(&[y, y, (true, false), n, y, y]), "1, 2, 3, 4");
}
