//! Random tables, random keys in and around Table Edit (from the review of
//! round 2.0.14): no panic, no text changed without a word to Undo, the
//! cursor on the screen and on its character, no two lines on one place.
use crate::doc::{CellOpt, Code, Document, El, TblOpt, VAlign};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::{MouseKind, Wp};

struct Rng(u64);
impl Rng {
    fn n(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % n as u64) as usize
    }
}
fn t(s: &str) -> Vec<El> {
    s.chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) }).collect()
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
static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
thread_local! { static TRACE: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
fn f(wp: &mut Wp, k: F) {
    TRACE.with(|t| t.borrow_mut().push(format!("{k:?}")));
    *LAST.lock().unwrap() = format!("{} | cursor {} top {} | {}", trace(), wp.ed_ref().cursor, wp.ed_ref().top_row, crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
    wp.input(Input::Func(k));
    said(wp);
}
fn ch(wp: &mut Wp, c: char) {
    TRACE.with(|t| t.borrow_mut().push(format!("'{c}'")));
    *LAST.lock().unwrap() = format!("{} | cursor {} top {} | {}", trace(), wp.ed_ref().cursor, wp.ed_ref().top_row, crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
    wp.input(Input::Char(c));
    said(wp);
}
fn said(wp: &mut Wp) {
    assert!(wp.ed_ref().since_fits(), "text changed without a word");
}
fn click(wp: &mut Wp, x: usize, y: usize) {
    TRACE.with(|t| t.borrow_mut().push(format!("Click {x},{y}")));
    *LAST.lock().unwrap() = format!("{} | cursor {} top {} | {}", trace(), wp.ed_ref().cursor, wp.ed_ref().top_row, crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
    wp.mouse(MouseKind::Down, x, y);
    wp.mouse(MouseKind::Up, x, y);
    said(wp);
}
fn about(e: &crate::editor::Editor) -> String {
    let l = &e.layout;
    let (d, li) = (l.drow_of(e.cursor), l.line_of(e.cursor));
    let near: Vec<String> = (d.saturating_sub(2)..(d + 3).min(l.drows.len())).map(|k| format!("{k} {:?} {:?}", l.drows[k], l.lines_at(k))).collect();
    let ln = &l.lines[li];
    format!("drow {d}/{} line {li} {}..{} col {:?} left {} cells {:?} vrow {:?} near {near:?}", l.drows.len(), ln.start, ln.end, ln.caret_of(e.cursor), e.left_col, ln.cells.iter().map(|c| (c.ch, c.col)).take(6).collect::<Vec<_>>(), l.line_vrow.get(li))
}
/// Rows of one line (the rest of their text is not shown), or columns
/// switched on in a cell.
fn single(els: &[El]) -> bool {
    els.iter().any(|e| matches!(e, El::Code(Code::TblX(crate::tables::tblx::TblX::Row(x))) if x.single) || matches!(e, El::Code(Code::ColOn)))
}
fn trace() -> String {
    TRACE.with(|t| { let t = t.borrow(); t[t.len().saturating_sub(40)..].join(" ") })
}
fn draw(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}
fn mkdoc(r: &mut Rng, valid: bool) -> Vec<El> {
    let mut els = vec![];
    if r.n(3) > 0 {
        els.extend(t("before the table\n"));
    }
    let nt = 1 + r.n(2);
    for _ in 0..nt {
        let nc = 1 + r.n(5);
        let nr = if r.n(6) == 0 { 30 + r.n(30) } else { 1 + r.n(9) };
        let mut covered = vec![vec![false; nc]; nr];
        let mut k = 0usize;
        for el in crate::tables::new_table(nc, nr, [7800, 3000, 6000][r.n(3)]) {
            let cell = el == El::Code(Code::Cell);
            let def = matches!(el, El::Code(Code::TblDef { .. }));
            els.push(el);
            if def && r.n(4) == 0 {
                els.push(El::Code(Code::TblOpt(TblOpt { header_rows: r.n(4).min(nr) as u16, ..Default::default() })));
            }
            if cell {
                let (row, col) = (k / nc, k % nc);
                k += 1;
                if valid && covered[row][col] {
                    continue;
                }
                if r.n(6) == 0 {
                    let big = if r.n(8) == 0 { 60 } else { 4 };
                    let (mut jc, mut jr) = (1 + r.n(3), 1 + r.n(big));
                    if valid {
                        jc = jc.min(nc - col);
                        jr = jr.min(nr - row);
                        while jc > 1 && (col..col + jc).any(|c| covered[row][c]) { jc -= 1; }
                        // (the rows below are all free still)
                        for rr in row..row + jr { for cc in col..col + jc { covered[rr][cc] = true; } }
                    }
                    if jc * jr > 1 {
                        els.push(El::Code(Code::Join { cols: jc as u8, rows: jr as u8 }));
                    }
                }
                if r.n(9) == 0 {
                    els.push(El::Code(Code::CellOpt(CellOpt { valign: [VAlign::Center, VAlign::Bottom][r.n(2)], ..Default::default() })));
                }
                match r.n(8) {
                    0 => {}
                    1 => els.extend(t(&"word ".repeat(1 + r.n(25)))),
                    2 => els.extend(t(&"l\n".repeat(1 + r.n(12)))),
                    3 => els.extend(t("x\n\n\n")),
                    4 => els.extend(t("\n")),
                    _ => els.extend(t("ab")),
                }
            }
        }
        if r.n(3) > 0 {
            els.extend(t("between\n"));
        }
    }
    if r.n(2) == 0 {
        els.extend(t("after the table"));
    }
    els
}

/// Two lines of a table that stand in the same screen row and share a column.
fn hidden(wp: &mut Wp) -> Option<String> {
    let e = wp.ed();
    e.ensure_layout();
    let l = &e.layout;
    let mut seen: std::collections::HashMap<(usize, i32), usize> = Default::default();
    for (li, ln) in l.lines.iter().enumerate() {
        if crate::tables::table_at(&e.doc.els, ln.start).is_none() {
            continue;
        }
        let d = l.drow_of_line(li);
        for c in &ln.cells {
            if c.ch == ' ' {
                continue;
            }
            if let Some(o) = seen.insert((d, c.col), li) {
                if o != li {
                    return Some(format!("lines {o} and {li} both at screen row {d} col {}", c.col));
                }
            }
        }
    }
    None
}

thread_local! { static JOINED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn run(seed: u64) -> Result<(), String> {
    let mut r = Rng(seed * 7919 + 11);
    let valid = seed % 4 != 3;
    let els = mkdoc(&mut r, valid);
    let (cols, rows) = [(80, 25), (40, 10), (80, 8), (80, 43), (40, 25)][seed as usize % 5];
    let six = seed % 3 == 2;
    let mut wp = fresh(six, cols, rows);
    wp.ed().doc = Document::new();
    wp.ed().doc.els = els.clone();
    wp.ed().relayout();
    wp.ed().cursor = 0;
    if seed % 7 == 1 {
        wp.ed().reveal = true;
    }
    wp.after_edit();
    let doc = crate::ui::els_to_prompt(&els);
    let mut log: Vec<usize> = vec![];
    let mut before = (String::new(), 0usize, 0usize);
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if valid && cols >= 80 {
            if let Some(h) = hidden(&mut wp) {
                return Err(format!("at start: {h}"));
            }
        }
        for step in 0..160 {
            // (a table that has grown to hundreds of rows: slow, nothing new)
            if wp.ed_ref().doc.els.len() > 4000 {
                break;
            }
            let k = r.n(28);
            log.push(k);
            before = (crate::ui::els_to_prompt(&wp.ed_ref().doc.els), wp.ed_ref().cursor, wp.ed_ref().top_row);
            match k {
                0 => f(&mut wp, F::Up),
                1 | 16 | 17 => f(&mut wp, F::Down),
                2 => f(&mut wp, F::Left),
                3 => f(&mut wp, F::Right),
                4 => { f(&mut wp, F::Home); f(&mut wp, F::Up) }
                5 => { f(&mut wp, F::Home); f(&mut wp, F::Down) }
                6 => f(&mut wp, F::ScreenUp),
                7 => f(&mut wp, F::ScreenDown),
                8 => f(&mut wp, F::PgUp),
                9 => f(&mut wp, F::PgDn),
                10 => { f(&mut wp, F::Home); f(&mut wp, F::Home); f(&mut wp, if r.n(2) == 0 { F::Up } else { F::Down }) }
                11 => f(&mut wp, F::End),
                12 | 13 => { let (x, y) = (r.n(cols), r.n(rows)); click(&mut wp, x, y) }
                14 => f(&mut wp, F::Enter),
                15 => ch(&mut wp, 'q'),
                18 => f(&mut wp, F::Tab),
                19 => f(&mut wp, F::Backspace),
                20 => f(&mut wp, F::Del),
                _ => {
                    // Table Edit and some of its keys
                    f(&mut wp, F::ColumnsTable);
                    if !wp.has_screens() { continue; }
                    if wp.ed_ref().doc.els.get(wp.ed_ref().cursor).is_some() && crate::tables::table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_none() {
                        // (the Columns/Tables menu outside a table)
                        while wp.has_screens() { f(&mut wp, F::Cancel); }
                        continue;
                    }
                    for _ in 0..(1 + r.n(8)) {
                        let q = r.n(22);
                        log.push(100 + q);
                        match q {
                            0 => f(&mut wp, F::Up),
                            1 => f(&mut wp, F::Down),
                            2 => f(&mut wp, F::Left),
                            3 => f(&mut wp, F::Right),
                            4 => f(&mut wp, F::Home),
                            5 => f(&mut wp, F::PgDn),
                            6 => f(&mut wp, F::PgUp),
                            7 => f(&mut wp, F::End),
                            8 => { f(&mut wp, F::GoTo); for ch in ["a1", "zz99", "c3", "b70", "9", "aa"][r.n(6)].chars() { self::ch(&mut wp, ch); } f(&mut wp, F::Enter) }
                            9 => { f(&mut wp, F::Block); f(&mut wp, [F::Down, F::Right, F::Up, F::Left][r.n(4)]); f(&mut wp, [F::Down, F::Right][r.n(2)]); ch(&mut wp, '7'); ch(&mut wp, 'y') }
                            10 => { for ch in ["2133", "2142", "2143", "2141", "2235", "232", "234", "2112", "2151", "2244"][r.n(10)].chars() { self::ch(&mut wp, ch); } f(&mut wp, F::Enter) }
                            11 => { ch(&mut wp, '8'); ch(&mut wp, ['1', '2'][r.n(2)]); ch(&mut wp, '2'); f(&mut wp, F::Enter) }
                            12 => { f(&mut wp, F::Typeover); ch(&mut wp, ['1', '2'][r.n(2)]); f(&mut wp, F::Enter) }
                            13 => { f(&mut wp, F::Del); ch(&mut wp, ['1', '2'][r.n(2)]); f(&mut wp, F::Enter) }
                            14 => { ch(&mut wp, '4'); ch(&mut wp, ['0', '1', '3', '9'][r.n(4)]); f(&mut wp, F::Enter) }
                            15 => { let (x, y) = (r.n(cols), r.n(rows)); click(&mut wp, x, y) }
                            16 => { f(&mut wp, F::Home); f(&mut wp, F::Home); f(&mut wp, [F::Up, F::Down][r.n(2)]) }
                            _ => { f(&mut wp, F::Home); f(&mut wp, [F::Up, F::Down, F::Left, F::Right][r.n(4)]) }
                        }
                        let _ = draw(&wp);
                    }
                    for _ in 0..6 {
                        if wp.has_screens() { f(&mut wp, F::Exit); }
                    }
                }
            }
            for _ in 0..6 {
                if wp.has_screens() { f(&mut wp, F::Cancel); }
            }
            if wp.has_screens() { return Err(format!("step {step}: screens stay open")); }
            let g = draw(&wp);
            let e = wp.ed_ref();
            if e.cursor > e.doc.els.len() { return Err(format!("step {step}: cursor out")); }
            match g.cursor {
                None => return Err(format!("step {step} key {k}: no cursor on screen (cursor {} top_row {}) rows {} msg {:?} reveal {} windows {:?} piece {:?} {}", e.cursor, e.top_row, wp.doc_rows(), wp.message, wp.reveal_shown(), wp.windows(), e.layout.piece(e.layout.drow_of(e.cursor)), about(e))),
                Some((_, y)) if y >= rows => return Err(format!("step {step}: cursor row {y}")),
                Some((x, y)) => {
                    if !e.reveal && crate::tables::table_at(&e.doc.els, e.cursor).is_some() {
                        if let Some(El::Ch(ch)) = e.doc.els.get(e.cursor) {
                            let shown = g.get(x, y).map(|c| c.ch);
                            // (not: what a row of one line or a narrow cell cuts off)
                            let cut = single(&e.doc.els) || e.layout.lines[e.layout.line_of(e.cursor)].caret_of(e.cursor).0 - e.left_col != x as i32 || shown.is_some_and(|c| "│║".contains(c));
                            if valid && shown != Some(*ch) && cols >= 80 && !cut {
                                return Err(format!("step {step} key {k}: cursor on {ch:?} but the screen shows {shown:?} at {x},{y} (cursor {}) {}\nNOW {}", e.cursor, about(e), crate::ui::els_to_prompt(&e.doc.els)));
                            }
                        }
                    }
                }
            }
            if let Some(h) = hidden(&mut wp).filter(|_| valid && cols >= 80 && !single(&wp.ed_ref().doc.els) && !JOINED.with(|j| j.get())) {
                return Err(format!("step {step} key {k}: {h}\nNOW {}", crate::ui::els_to_prompt(&wp.ed_ref().doc.els)));
            }
        }
        Ok(())
    }));
    let tail = &log[log.len().saturating_sub(10)..];
    match res {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(format!("seed {seed} {cols}x{rows} six {six}: {e} keys {tail:?}\nTRACE {}\nBEFORE cursor {} top {}: {}\n{doc}", trace(), before.1, before.2, before.0)),
        Err(p) => Err(format!("seed {seed} {cols}x{rows} six {six}: PANIC {:?} keys {tail:?}\nTRACE {}\nBEFORE cursor {} top {}: {}\n{doc}", p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())), trace(), before.1, before.2, before.0)),
    }
}

#[test]
fn random_tables() {
    let from: u64 = std::env::var("RBT_FROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let n: u64 = std::env::var("RBT_N").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    let mut fails = vec![];
    for seed in from..from + n {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(run(seed));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(60)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => fails.push(e),
            Err(_) => fails.push(format!("seed {seed}: HANG {}", LAST.lock().unwrap())),
        }
        if fails.len() >= 25 { break; }
    }
    for x in &fails {
        let s: String = x.chars().take(std::env::var("RBT_LEN").ok().and_then(|s| s.parse().ok()).unwrap_or(1200)).collect();
        println!("FAIL {s}\n");
    }
    assert!(fails.is_empty(), "{} failures", fails.len());
}

