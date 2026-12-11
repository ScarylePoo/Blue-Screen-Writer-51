//! Every box and menu that a function key, a letter of the menu bar and the
//! keys after them open, drawn on very small screens, in the 6.2 and in
//! the 5.1 interface: none may panic (a width made by subtracting from a
//! narrow box used to wrap round to a huge number).

use crate::grid::Grid;
use crate::keys::{Func, Input, K, KeyIn, Mods, default_map};
use crate::ui::Wp;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

/// The screens tried: small, smaller, a single cell.
const SIZES: [(usize, usize); 5] = [(30, 8), (20, 6), (12, 4), (3, 2), (1, 1)];

fn fresh(i62: bool, dir: &Path) -> Wp {
    crate::dlg::set(i62);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = if i62 { "62" } else { "51" }.into();
    wp.cwd = dir.to_path_buf();
    wp.settings.default_dir = None;
    for c in "Maria wrote a letter.\tTwo\tthree".chars() {
        wp.ed().insert_char(c);
    }
    wp
}

/// The first keys: F1 to F12 with and without Shift, Ctrl and Alt, and
/// Alt and a letter (the menu bar of 6.2).
fn first_keys() -> Vec<Input> {
    let mut v = vec![Input::Func(Func::MenuBar)];
    let mods = [Mods::default(), Mods { shift: true, ..Default::default() }, Mods { ctrl: true, ..Default::default() }, Mods { alt: true, ..Default::default() }];
    for m in mods {
        for n in 1..=12 {
            if let Some(i) = default_map(KeyIn { k: K::F(n), m }) {
                v.push(i);
            }
        }
    }
    for c in 'a'..='z' {
        if let Some(i) = default_map(KeyIn { k: K::Char(c), m: Mods { alt: true, ..Default::default() } }) {
            v.push(i);
        }
    }
    v.dedup();
    v
}

/// The keys tried after the first: the numbers, the letters, Enter, Down.
fn next_keys() -> Vec<Input> {
    let mut v: Vec<Input> = "1234567890abcdefghijklmnopqrstuvwxyz".chars().map(Input::Char).collect();
    v.extend([Input::Func(Func::Enter), Input::Func(Func::Down), Input::Func(Func::Tab)]);
    v
}

/// What the screen is now (to see whether a key opened something), and
/// how many boxes are open.
fn shown(wp: &Wp) -> (String, usize) {
    let mut g = Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    (g.cells.iter().map(|c| c.ch).collect(), wp.screens.len())
}

/// Press `keys` on a fresh program, then draw it on every small size;
/// a panic is written into `bad`.  Gives what the screen showed at
/// 80x25 (None: it panicked).
fn try_keys(i62: bool, dir: &Path, keys: &[Input], bad: &mut Vec<String>) -> Option<(String, usize)> {
    let name = format!("{} {:?}", if i62 { "6.2" } else { "5.1" }, keys);
    let t0 = std::time::Instant::now();
    if std::env::var_os("BSW_TINY_VERBOSE").is_some() {
        eprintln!("> {name}");
    }
    let _show = Verbose(&name, t0);
    let wp = catch_unwind(AssertUnwindSafe(|| {
        let mut wp = fresh(i62, dir);
        for k in keys {
            wp.input(k.clone());
        }
        let s = shown(&wp);
        (wp, s)
    }));
    let (mut wp, s) = match wp {
        Ok(x) => x,
        Err(e) => {
            bad.push(format!("{name} at 80x25: {}", why(&e)));
            return None;
        }
    };
    for (c, r) in SIZES {
        if std::env::var_os("BSW_TINY_VERBOSE").is_some() {
            eprintln!("  {c}x{r}");
        }
        let ok = catch_unwind(AssertUnwindSafe(|| {
            wp.resize(c, r);
            let mut g = Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
        }));
        if let Err(e) = ok {
            bad.push(format!("{name} at {c}x{r}: {}", why(&e)));
            return None;
        }
    }
    Some(s)
}

/// (BSW_TINY_VERBOSE set: each try and its time, on stderr)
struct Verbose<'a>(&'a str, std::time::Instant);

impl Drop for Verbose<'_> {
    fn drop(&mut self) {
        if std::env::var_os("BSW_TINY_VERBOSE").is_some() {
            eprintln!("{} ms  {}", self.1.elapsed().as_millis(), self.0);
        }
    }
}

fn why(e: &Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
}

/// No follow-up keys: Shell (it could start a program).
fn stop_after(k: &Input) -> bool {
    matches!(k, Input::Func(Func::Shell))
}

fn sweep(i62: bool, dir: &Path, deep: bool) -> Vec<String> {
    let base = try_keys(i62, dir, &[], &mut vec![]).unwrap_or_default();
    let firsts = first_keys();
    // (the first keys shared out among a few threads: each has its own program)
    let parts: Vec<Vec<Input>> = firsts.chunks(firsts.len().div_ceil(8)).map(|c| c.to_vec()).collect();
    let mut bad = vec![];
    std::thread::scope(|sc| {
        let base = &base;
        let hs: Vec<_> = parts.iter().map(|part| sc.spawn(move || sweep_part(i62, dir, part, base, deep))).collect();
        for h in hs {
            bad.extend(h.join().unwrap_or_else(|_| vec!["a thread of the sweep died".into()]));
        }
    });
    crate::dlg::set(false);
    bad
}

fn sweep_part(i62: bool, dir: &Path, firsts: &[Input], base: &(String, usize), deep: bool) -> Vec<String> {
    let mut bad = vec![];
    for k1 in firsts {
        let Some(s1) = try_keys(i62, dir, std::slice::from_ref(k1), &mut bad) else { continue };
        if !deep || s1.0 == base.0 || stop_after(k1) {
            continue;
        }
        for k2 in next_keys() {
            let keys = [k1.clone(), k2.clone()];
            let Some(s2) = try_keys(i62, dir, &keys, &mut bad) else { continue };
            // (deeper only where the key opened another box or menu)
            if s2.1 <= s1.1 && !matches!(k2, Input::Char('0'..='9') | Input::Func(Func::Enter)) || s2.0 == s1.0 || s2.0 == base.0 {
                continue;
            }
            for d in '1'..='9' {
                try_keys(i62, dir, &[k1.clone(), k2.clone(), Input::Char(d)], &mut bad);
            }
        }
    }
    crate::dlg::set(false);
    bad
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51-tiny-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("a.txt"), "apple").unwrap();
    d
}

/// The sweep presses every key and choice: it changes settings, the
/// language of the Speller and the like, in memory and in the settings
/// folder.  So it runs in a program of its own (this test program
/// started once more for the test `sweep_child`), with a settings folder
/// of its own, and nothing of it reaches the other tests.  A box that
/// loops for ever on a tiny screen must not hang the suite: after
/// `limit` seconds the program is stopped and the test fails.
fn sweep_apart(i62: bool, deep: bool, limit: u64) {
    let tag = if i62 { "62" } else { "51" };
    let d = scratch(&format!("{tag}{}", if deep { "d" } else { "q" }));
    let out = d.join("out.txt");
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["tiny207_tests::sweep_child", "--exact", "--ignored", "--test-threads=1"])
        .env("BSW_TINY_CHILD", tag)
        .env("BSW_TINY_DIR", &d)
        .env("BSW_TINY_DEEP", if deep { "1" } else { "0" })
        .current_dir(&d)
        .stdout(std::fs::File::create(&out).unwrap())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let t0 = std::time::Instant::now();
    let status = loop {
        if let Some(st) = child.try_wait().unwrap() {
            break Some(st);
        }
        if t0.elapsed().as_secs() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let text = std::fs::read_to_string(&out).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&d);
    let Some(status) = status else { panic!("the sweep did not end in {limit} s (a box loops for ever on a tiny screen?)\n{text}") };
    assert!(status.success() && text.contains("1 passed"), "{text}");
}

/// (only as the program of its own that `sweep_apart` starts)
#[test]
#[ignore]
fn sweep_child() {
    let (Some(tag), Some(dir)) = (std::env::var_os("BSW_TINY_CHILD"), std::env::var_os("BSW_TINY_DIR")) else { return };
    let dir = PathBuf::from(dir);
    // (before anything reads it: a settings folder of this program's own)
    let cfg = dir.join("config");
    std::fs::create_dir_all(&cfg).unwrap();
    assert!(crate::settings::CONFIG_OVERRIDE.set(cfg).is_ok(), "the settings folder was set already");
    let deep = std::env::var_os("BSW_TINY_DEEP").is_some_and(|v| v == "1");
    let bad = sweep(tag == "62", &dir, deep);
    assert!(bad.is_empty(), "{} panics:\n{}", bad.len(), bad.join("\n"));
}

/// The boxes the function keys and the menu bar open (a few seconds).
#[test]
fn the_first_boxes_of_6_2_on_tiny_screens() {
    sweep_apart(true, false, 120);
}

#[test]
fn the_first_boxes_of_5_1_on_tiny_screens() {
    sweep_apart(false, false, 120);
}

/// Every box two and three keys deep (about a minute each; run by hand:
/// `cargo test --release tiny207 -- --ignored`).
#[test]
#[ignore]
fn every_box_of_6_2_on_tiny_screens() {
    sweep_apart(true, true, 900);
}

#[test]
#[ignore]
fn every_box_of_5_1_on_tiny_screens() {
    sweep_apart(false, true, 900);
}

/// The boxes of Table Edit in the 6.2 interface (round 2.0.8): from a
/// table, Alt-F11 or Alt-F7 and the keys that open each box (Cell,
/// Column, Row and Table Format, Formula, Lines with Fill Style and
/// Color and its lists, Insert, Delete, Move), drawn on the small screens.
#[test]
fn the_boxes_of_table_edit_on_tiny_screens() {
    let dir = scratch("tbl");
    let c = Input::Char;
    let f = Input::Func;
    let te = f(Func::Other(crate::keys::K62_TABLE_EDIT));
    let seqs: Vec<Vec<Input>> = vec![
        vec![te.clone()],
        vec![f(Func::ColumnsTable)],
        vec![f(Func::ColumnsTable), c('2')],
        vec![te.clone(), c('1')],
        vec![te.clone(), c('2')],
        vec![te.clone(), c('2'), c('7')],
        vec![te.clone(), c('3')],
        vec![te.clone(), c('4')],
        vec![te.clone(), c('4'), c('7')],
        vec![te.clone(), c('5')],
        vec![te.clone(), c('6')],
        vec![te.clone(), c('6'), c('f')],
        vec![te.clone(), c('6'), c('f'), c('1')],
        vec![te.clone(), c('6'), c('f'), c('1'), f(Func::Down), f(Func::Enter)],
        vec![te.clone(), c('6'), c('f'), c('1'), f(Func::Down), f(Func::Enter), c('2')],
        vec![te.clone(), c('6'), c('f'), c('1'), f(Func::Down), f(Func::Enter), c('3')],
        // (round 2.0.9: Fill Styles with Name Search and Create, Color Selection with Shade)
        vec![te.clone(), c('6'), c('f'), c('1'), c('n'), c('3')],
        vec![te.clone(), c('6'), c('f'), c('1'), c('2')],
        vec![te.clone(), c('6'), c('9'), c('2'), c('2')],
        vec![te.clone(), c('6'), c('9'), c('2'), c('n'), c('g')],
        vec![te.clone(), c('i')],
        vec![te.clone(), c('d')],
        vec![te.clone(), c('m')],
    ];
    let mut bad = vec![];
    for keys in &seqs {
        let name = format!("{keys:?}");
        let wp = catch_unwind(AssertUnwindSafe(|| {
            let mut wp = fresh(true, &dir);
            crate::tables::create_table(&mut wp, 3, 4);
            let e = wp.ed();
            let def = e.doc.els.iter().position(|el| matches!(el, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))).unwrap();
            let t = crate::tables::parse(&e.doc.els, def).unwrap();
            crate::tables::goto_cell(e, &t, 1, 1);
            wp.after_edit();
            for k in keys {
                wp.input(k.clone());
            }
            wp
        }));
        let mut wp = match wp {
            Ok(wp) => wp,
            Err(e) => {
                bad.push(format!("{name} at 80x25: {}", why(&e)));
                continue;
            }
        };
        for (cols, rows) in SIZES {
            let ok = catch_unwind(AssertUnwindSafe(|| {
                wp.resize(cols, rows);
                let mut g = Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
                // (a key on the small screen too: the view of Table Edit follows)
                wp.input(Input::Func(Func::Tab));
                let mut g = Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
            }));
            if let Err(e) = ok {
                bad.push(format!("{name} at {cols}x{rows}: {}", why(&e)));
                break;
            }
        }
    }
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(bad.is_empty(), "{} panics:\n{}", bad.len(), bad.join("\n"));
}

/// The Format and Tools boxes rebuilt as 6.2 has them (round 2.0.9):
/// Footnote and Endnote Options, Text Columns with its radio buttons open,
/// Document Format with Pitch open, Other Format and its Language list,
/// Margin Format, QuickFormat, Run Merge and Data File Options, Sort and
/// Hypertext, drawn on the small screens with a key on each.
#[test]
fn the_format_and_tools_boxes_of_6_2_on_tiny_screens() {
    let dir = scratch("q4");
    let c = Input::Char;
    let f = Input::Func;
    let seqs: Vec<Vec<Input>> = vec![
        vec![f(Func::Footnote), c('1'), c('4')],
        vec![f(Func::Footnote), c('3'), c('4')],
        vec![f(Func::Footnote), c('1'), c('4'), c('3')],
        vec![f(Func::ColumnsTable), c('1')],
        vec![f(Func::ColumnsTable), c('1'), c('1')],
        vec![f(Func::ColumnsTable), c('1'), c('w')],
        vec![f(Func::Format), c('4')],
        vec![f(Func::Format), c('4'), c('p')],
        vec![f(Func::Format), c('7')],
        vec![f(Func::Format), c('7'), c('7')],
        vec![f(Func::Format), c('2')],
        vec![f(Func::Format), c('9')],
        vec![f(Func::MergeSort), c('1')],
        vec![f(Func::MergeSort), c('1'), c('o')],
        vec![f(Func::MergeSort), c('2')],
    ];
    let mut bad = vec![];
    for keys in &seqs {
        let name = format!("{keys:?}");
        let wp = catch_unwind(AssertUnwindSafe(|| {
            let mut wp = fresh(true, &dir);
            for k in keys {
                wp.input(k.clone());
            }
            wp
        }));
        let mut wp = match wp {
            Ok(wp) => wp,
            Err(e) => {
                bad.push(format!("{name} at 80x25: {}", why(&e)));
                continue;
            }
        };
        for (cols, rows) in SIZES {
            let ok = catch_unwind(AssertUnwindSafe(|| {
                wp.resize(cols, rows);
                let mut g = Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
                wp.input(Input::Func(Func::Tab));
                let mut g = Grid::new(cols, rows, wp.theme.normal);
                wp.draw(&mut g);
            }));
            if let Err(e) = ok {
                bad.push(format!("{name} at {cols}x{rows}: {}", why(&e)));
                break;
            }
        }
    }
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(bad.is_empty(), "{} panics:\n{}", bad.len(), bad.join("\n"));
}
