//! Round 2.0.10, fixes after the second review (W1): dot leaders whose
//! text after them does not fit (the layout panicked), the cursor among the
//! codes that start a table, and Button Bar buttons of 2.0.9 for menu items
//! renamed since.

use crate::doc::{Code, ColKind, Document, El, FontSpec, Justify, TabKind, TabSet, TabStop, TblOpt};
use crate::keys::{Func, Input};
use crate::layout::{layout, Layout, Metrics, MonoMetrics};
use crate::ui::Wp;

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn func(wp: &mut Wp, f: Func) {
    wp.input(Input::Func(f));
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
}

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

// ------------------------------------------------------------ dot leaders

/// A proportional font (widths of Times-like letters, WPU at 12pt).
struct Prop;
impl Metrics for Prop {
    fn width(&self, _f: &FontSpec, _s: u32, ch: char) -> i32 {
        match ch {
            '.' | ',' => 50,
            ' ' => 67,
            'i' | 'l' | 't' | '1' => 55,
            'm' | 'W' | 'M' => 170,
            'A'..='Z' => 144,
            _ => 100,
        }
    }
}

/// The leader of a test line.
#[derive(Clone, Copy, Debug)]
enum Lead {
    /// `[Dot Flsh Rgt]`
    Flush,
    /// centre with a dot leader (Center pressed twice)
    Centre,
    /// a tab, on a stop of this kind with a dot leader
    Tab(TabKind),
}

/// Where the line stands.
#[derive(Clone, Copy, Debug)]
enum Place {
    Plain,
    /// in the first cell of a table of so many columns (or of the widths given)
    Cell(usize),
    Widths(&'static [i32]),
    /// in the first of two newspaper columns
    Columns,
}

#[derive(Clone, Copy, Debug)]
struct Case {
    before: usize,
    before_spaces: bool,
    lead: Lead,
    after: usize,
    after_spaces: bool,
    place: Place,
    just: Justify,
    dots: Option<u8>,
    prop: bool,
    on62: bool,
}

fn text(n: usize, spaces: bool, digits: bool) -> Vec<El> {
    let words = if digits { "1234.56 78,9 0.5 " } else { "Wim lot Chapter the first x " };
    let solid = if digits { "1234567.890123456789" } else { "abcdefghijklmnopqrstuvwxyzABCDEFGHIJ" };
    let src: Vec<char> = if spaces { words.chars().collect() } else { solid.chars().collect() };
    (0..n).map(|k| El::Ch(src[k % src.len()])).collect()
}

fn doc_of(c: &Case) -> Document {
    let mut d = Document::new();
    d.init.justify = c.just;
    let stop = |pos, kind| TabStop { pos, kind, dot_leader: true };
    let kind = match c.lead {
        Lead::Tab(k) => k,
        Lead::Flush | Lead::Centre => TabKind::Left,
    };
    // (stops in the line, a cell and a column: from the edge of the paper)
    d.init.tabs = TabSet { stops: vec![stop(1800, kind), stop(3000, kind), stop(4200, kind), stop(5400, kind), stop(6600, kind), stop(7800, kind), stop(8700, kind)], relative: false };
    let mut line: Vec<El> = Vec::new();
    if let Some(n) = c.dots {
        line.push(El::Code(Code::Fmt(crate::fmt::Fmt::DotLeader { ch: '.', spaces: n })));
    }
    line.extend(text(c.before, c.before_spaces, false));
    line.push(El::Code(match c.lead {
        Lead::Flush => Code::FlushRightDot,
        Lead::Centre => Code::CenterDot,
        Lead::Tab(_) => Code::Tab,
    }));
    line.extend(text(c.after, c.after_spaces, matches!(c.lead, Lead::Tab(TabKind::Decimal))));
    d.els = match c.place {
        Place::Plain => {
            let mut v = line;
            v.push(El::Code(Code::HRt));
            v.extend(text(12, true, false));
            v
        }
        Place::Cell(n) => crate::tables::tblops::table_of(vec![(0..n).map(|k| if k == 0 { line.clone() } else { text(5, true, false) }).collect()], 6500, None),
        Place::Widths(w) => crate::tables::tblops::table_of(vec![(0..w.len()).map(|k| if k == 0 { line.clone() } else { text(3, true, false) }).collect()], 6500, Some(w.to_vec())),
        Place::Columns => {
            let mut v = vec![El::Code(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)];
            v.extend(line);
            v.push(El::Code(Code::HRt));
            v.extend(text(30, true, false));
            v.push(El::Code(Code::ColOff));
            v
        }
    };
    d
}

/// Lays the case out and checks it: no panic; on the screen no dot before
/// the end of the text before it or at or after the start of the text
/// after it, and no dot in a column of another cell; on paper no dot over a
/// character and none past the right edge of its line; every character of
/// the document on exactly one line.  The faults found, as text.
fn check(c: &Case) -> Result<(), String> {
    check_doc(&doc_of(c), c.prop, c.on62).map_err(|e| format!("{c:?}: {e}"))
}

/// `check` for a document of any kind.
fn check_doc(d: &Document, prop: bool, on62: bool) -> Result<(), String> {
    crate::dlg::set(on62);
    let d = d.clone();
    let m: &dyn Metrics = if prop { &Prop } else { &MonoMetrics };
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let l = layout(&d, m);
        let pages = crate::page::build_pages(&d, &l, m);
        (l, pages)
    }));
    let res = match got {
        Err(e) => Err(format!("panic: {:?}", e.downcast_ref::<String>().map(|s| s.as_str()).or(e.downcast_ref::<&str>().copied()))),
        Ok((l, pages)) => invariants(&d, &l, &pages, m),
    };
    crate::dlg::set(false);
    res
}

fn invariants(d: &Document, l: &Layout, pages: &[crate::page::Page], m: &dyn Metrics) -> Result<(), String> {
    let is_ch = |el: usize| matches!(d.els.get(el), Some(El::Ch(_)));
    // every character on exactly one line
    let mut seen = vec![0u32; d.els.len()];
    for line in &l.lines {
        let mut mine: Vec<usize> = line.cells.iter().map(|c| c.el).filter(|&e| is_ch(e)).collect();
        mine.dedup();
        for e in mine {
            seen[e] += 1;
        }
    }
    if let Some(k) = (0..d.els.len()).find(|&k| is_ch(k) && seen[k] != 1) {
        return Err(format!("character {k} on {} lines", seen[k]));
    }
    // the screen
    for (li, line) in l.lines.iter().enumerate() {
        // (every cell of the line belongs to it: dots of a leader that
        // went to the next line are not left behind)
        if let Some(c) = line.cells.iter().find(|c| c.el < line.start || c.el > line.end || c.el == line.end && line.end > line.start && matches!(line.term, crate::layout::LineEnd::Soft)) {
            return Err(format!("line {li} ({}..{}): a cell of element {} {:?}", line.start, line.end, c.el, c.ch));
        }
        for &(el, _) in &line.leaders {
            let dots: Vec<i32> = line.cells.iter().filter(|c| c.el == el).map(|c| c.col).collect();
            let before = line.cells.iter().filter(|c| c.el < el && is_ch(c.el)).map(|c| c.col).max();
            let after = line.cells.iter().filter(|c| c.el > el && is_ch(c.el)).map(|c| c.col).min();
            for &col in &dots {
                if before.is_some_and(|b| col <= b) || after.is_some_and(|a| col >= a) {
                    return Err(format!("line {li}: dot at column {col}, text before up to {before:?}, after from {after:?}"));
                }
                if line.cells.iter().any(|c| c.col == col && c.el != el) {
                    return Err(format!("line {li}: dot at column {col} on another cell"));
                }
            }
        }
    }
    // the paper
    let fs = FontSpec { name: String::new(), size_cpt: 1200 };
    for p in pages {
        for r in p.runs.iter().filter(|r| r.els.is_empty() && !r.text.is_empty() && r.text.iter().all(|c| *c == '.')) {
            let dw = m.width(&fs, 1200, '.');
            let end = r.x + r.adv.iter().take(r.text.len() - 1).sum::<i32>() + dw;
            for o in p.runs.iter().filter(|o| o.y == r.y && !o.els.is_empty()) {
                let mut x = o.x;
                for (k, ch) in o.text.iter().enumerate() {
                    let w = o.adv[k];
                    if *ch != ' ' && x < end && x + w > r.x && w > 0 {
                        // (a glyph overlapping the dots: only if it is
                        // between two of them)
                        let off = x - r.x;
                        let step = r.adv[0].max(1);
                        let k0 = off.div_euclid(step);
                        let dx = off - k0 * step;
                        if (0..r.text.len() as i32).contains(&k0) && dx < dw || x < r.x && x + w > r.x {
                            return Err(format!("page {}: dots {}..{end} over {ch:?} at {x}", p.number, r.x));
                        }
                    }
                    x += w;
                }
            }
            let fits = l.lines.iter().filter(|line| line.page == p.number && !line.leaders.is_empty()).any(|line| line.leaders.iter().any(|&(_, g)| g <= r.x) && r.x < line.right && end <= line.right);
            if !fits {
                return Err(format!("page {}: dots {}..{end} past the right edge of their line", p.number, r.x));
            }
        }
    }
    Ok(())
}

const PLACES: [Place; 6] = [Place::Plain, Place::Cell(2), Place::Cell(3), Place::Widths(&[1500, 3000, 2000]), Place::Widths(&[4200, 600]), Place::Columns];
const LEADS: [Lead; 6] = [Lead::Flush, Lead::Centre, Lead::Tab(TabKind::Left), Lead::Tab(TabKind::Right), Lead::Tab(TabKind::Center), Lead::Tab(TabKind::Decimal)];
const JUSTS: [Justify; 4] = [Justify::Left, Justify::Full, Justify::Center, Justify::Right];

/// The battery: every text length before (0..=90) and after (0..=40) the
/// leader, with and without spaces, for each leader kind in the plain line
/// (mono, 5.1); the other settings (place, justification, font widths,
/// interface, spaces between dots) taken in turn, or (`all`) every one of
/// them for every other length.  Returns the number of layouts.
fn battery(all: bool) -> usize {
    let mut n = 0;
    let mut bad: Vec<String> = Vec::new();
    let mut k = 0usize;
    for before in 0..=90 {
        for after in 0..=40 {
            for sp in 0..4 {
                for lead in LEADS {
                    k += 1;
                    let base = Case { before, before_spaces: sp & 1 == 0, lead, after, after_spaces: sp & 2 == 0, place: Place::Plain, just: Justify::Left, dots: None, prop: false, on62: false };
                    let mut cases = vec![base];
                    if all && (before + after) % 2 == 0 {
                        for place in PLACES {
                            for just in JUSTS {
                                for (prop, on62) in [(false, false), (true, false), (false, true), (true, true)] {
                                    for dots in [None, Some(0), Some(2)] {
                                        cases.push(Case { place, just, prop, on62, dots, ..base });
                                    }
                                }
                            }
                        }
                    } else {
                        // (one more of the other settings, in turn)
                        cases.push(Case {
                            place: PLACES[k % PLACES.len()],
                            just: JUSTS[(k / 6) % JUSTS.len()],
                            prop: k % 7 < 3,
                            on62: k % 5 < 2,
                            dots: [None, Some(0), Some(2), None][(k / 11) % 4],
                            ..base
                        });
                    }
                    for c in cases {
                        n += 1;
                        if let Err(e) = check(&c) {
                            if bad.len() < 20 {
                                bad.push(e);
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} faults, the first:\n{}", bad.len(), bad.join("\n"));
    n
}

/// Second review of 2.0.10, finding 1: a leader whose text after it does
/// not fit on the line made the layout panic (the segment of the flush
/// right was stale after the wrap).  About 180,000 layouts.
#[test]
fn leader_battery() {
    let t = std::time::Instant::now();
    let n = battery(false);
    assert!(n > 70_000, "{n}");
    eprintln!("leader battery: {n} layouts in {:?}", t.elapsed());
}

/// The same with every setting for every other length (about 13 million
/// layouts; some 8 minutes by the speed of the small one): `cargo test --release -- --ignored leader_battery_full`.
#[test]
#[ignore]
fn leader_battery_full() {
    let t = std::time::Instant::now();
    let n = battery(true);
    eprintln!("full leader battery: {n} layouts in {:?}", t.elapsed());
}

/// The reproductions of the review, typed: 65 characters, Alt-F6 Alt-F6,
/// "9"; 63 characters and "123"; in a table cell; both interfaces.  The
/// last word goes to the next line with the leader (as 2.0.9 did); the
/// document saved as .wp5 opens again.
#[test]
fn leader_after_a_full_line_wraps_with_the_last_word() {
    setup();
    for on62 in [false, true] {
        crate::dlg::set(on62);
        for (n, after) in [(65, "9"), (63, "123"), (37, "abcdefghijklmnopqrstuvwxyzabc")] {
            let mut wp = Wp::new(80, 25);
            if on62 {
                wp.settings.interface = "62".into();
            }
            let words: String = "Wim lot ".repeat(12).chars().take(n).collect();
            typed(&mut wp, &words);
            func(&mut wp, Func::FlushRight);
            func(&mut wp, Func::FlushRight);
            typed(&mut wp, after);
            let s = screen(&wp);
            let e = wp.ed();
            e.ensure_layout();
            assert!(e.doc.els.iter().any(|x| matches!(x, El::Code(Code::FlushRightDot))), "{s}");
            if n > 40 {
                // the line that does not hold "9": "Wim lot … Wim" and "lot . . . 9"
                let li = e.layout.line_of(e.cursor);
                assert!(li >= 1, "{s}");
                let line = &e.layout.lines[li];
                assert!(matches!(e.doc.els[line.start], El::Ch(_)) && line.leaders.len() == 1, "{s}");
                assert!(s.lines().any(|l| l.trim_end().ends_with(after) && l.contains(". .")), "{on62} {n}: {s}");
            }
            // saved as .wp5 and opened again
            let p = std::env::temp_dir().join(format!("bsw51_w1_lead_{}_{n}_{on62}.wp5", std::process::id()));
            crate::fileio::save(&p, &wp.ed_ref().doc).unwrap();
            let back = crate::fileio::load(&p).unwrap();
            let _ = std::fs::remove_file(&p);
            let l = layout(&back, &MonoMetrics);
            assert!(l.lines.len() >= 1);
            let want: String = words.chars().chain(after.chars()).collect();
            assert_eq!(crate::ui::els_to_prompt(&back.els.iter().filter(|x| matches!(x, El::Ch(_))).cloned().collect::<Vec<_>>()), want);
        }
        // in a table cell of the default width: Alt-F7 2 1, 3 columns
        let mut wp = Wp::new(80, 25);
        if on62 {
            wp.settings.interface = "62".into();
        }
        let e = wp.ed();
        e.doc.els = crate::tables::new_table(3, 1, 6500);
        e.cursor = 3;
        e.relayout();
        for (before, after) in [("Chapter the first", "123"), ("Chapter the first x", "1")] {
            wp.ed().cursor = 3;
            typed(&mut wp, before);
            func(&mut wp, Func::FlushRight);
            func(&mut wp, Func::FlushRight);
            typed(&mut wp, after);
            let _ = screen(&wp);
            let e = wp.ed();
            e.ensure_layout();
            let d = e.doc.clone();
            invariants(&d, &e.layout, &crate::page::build_pages(&d, &e.layout, &MonoMetrics), &MonoMetrics).unwrap();
        }
    }
    crate::dlg::set(false);
}

/// Finding 6: an old `[Dot Lead Char:.,0]` in the 5.1 interface keeps a
/// blank on each side of its dots, on the screen and on paper (5.1 has no
/// spaces between dots of its own; 6.2 shows and prints them touching, as
/// measured); a left tab with a leader does not count in a centred line;
/// no dot past the right margin on an overlong line.
#[test]
fn leaders_with_no_spaces_and_at_the_edges() {
    let mut d = Document::new();
    d.init.justify = Justify::Left;
    d.els = vec![El::Code(Code::Fmt(crate::fmt::Fmt::DotLeader { ch: '.', spaces: 0 }))];
    d.els.extend("Ab".chars().map(El::Ch));
    d.els.push(El::Code(Code::FlushRightDot));
    d.els.extend("Xyz1".chars().map(El::Ch));
    let row = |on62: bool| {
        crate::dlg::set(on62);
        let l = layout(&d, &MonoMetrics);
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        crate::dlg::set(false);
        let mut row = vec![' '; 90];
        for c in &l.lines[0].cells {
            row[c.col as usize] = c.ch;
        }
        let dots = pages[0].runs.iter().find(|r| r.els.is_empty() && r.text.iter().all(|c| *c == '.')).map(|r| (r.x, r.text.len())).unwrap();
        (row[10..].iter().collect::<String>().trim_end().to_string(), dots)
    };
    let (s51, p51) = row(false);
    assert_eq!(s51, format!("Ab {} Xyz1", ".".repeat(57)));
    // (on paper: from a space behind "Ab" to a space before "Xyz1" at 7.1")
    assert_eq!(p51, (1560, 57));
    let (s62, p62) = row(true);
    assert_eq!(s62, format!("Ab{}Xyz1", ".".repeat(59)));
    assert_eq!(p62, (1560, 58));
    // a centred line ending in a left tab with a leader: placed by its text
    let mut d = Document::new();
    d.init.justify = Justify::Center;
    d.init.tabs = TabSet { stops: vec![TabStop { pos: 6000, kind: TabKind::Left, dot_leader: true }], relative: false };
    d.els = "Name".chars().map(El::Ch).chain([El::Code(Code::Tab)]).collect();
    let l = layout(&d, &MonoMetrics);
    let first = l.lines[0].cells.iter().find(|c| c.ch == 'N').unwrap().col;
    // (65 columns, "Name" 4 of them: (65 - 4) / 2 = 30 to the right)
    assert_eq!(first, 10 + 30, "{:?}", l.lines[0].cells);
    // an overlong line: no dots past the margin
    let mut d = Document::new();
    d.init.justify = Justify::Right;
    d.init.tabs = TabSet { stops: vec![TabStop { pos: 8900, kind: TabKind::Right, dot_leader: true }], relative: false };
    d.els = "x".chars().map(El::Ch).chain([El::Code(Code::Tab)]).chain("abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopq".chars().map(El::Ch)).collect();
    let l = layout(&d, &Prop);
    invariants(&d, &l, &crate::page::build_pages(&d, &l, &Prop), &Prop).unwrap();
}

// -------------------------------------------- the cursor and table codes

/// The table codes are whole: `[Tbl Def]`, its `[Tbl Opt]` codes, `[Row]`
/// and `[Cell]` with nothing between them, and every `[Row]` followed by
/// a `[Cell]`.
fn tables_whole(els: &[El]) -> Result<(), String> {
    for (i, e) in els.iter().enumerate() {
        match e {
            El::Code(Code::TblDef { .. }) => {
                let mut j = i + 1;
                while matches!(els.get(j), Some(El::Code(Code::TblOpt(_)))) {
                    j += 1;
                }
                if !matches!(els.get(j), Some(El::Code(Code::Row))) {
                    return Err(format!("[Tbl Def] at {i} followed by {:?}", els.get(j)));
                }
            }
            El::Code(Code::Row) if !matches!(els.get(i + 1), Some(El::Code(Code::Cell))) => return Err(format!("[Row] at {i} followed by {:?}", els.get(i + 1))),
            _ => {}
        }
    }
    Ok(())
}

fn opt(header_rows: u16) -> El {
    El::Code(Code::TblOpt(TblOpt { header_rows, ..TblOpt::default() }))
}

fn rows(n: usize, cols: usize) -> Vec<Vec<Vec<El>>> {
    (0..n).map(|r| (0..cols).map(|c| format!("r{r}c{c}").chars().map(El::Ch).collect()).collect()).collect()
}

/// A table with `[Tbl Opt]` (or without, `None`) behind its `[Tbl Def]`.
fn table(n: usize, cols: usize, header: Option<u16>) -> Vec<El> {
    let mut t = crate::tables::tblops::table_of(rows(n, cols), 6500, None);
    if let Some(h) = header {
        t.insert(1, opt(h));
    }
    t
}

fn para(s: &str) -> Vec<El> {
    s.chars().map(El::Ch).chain([El::Code(Code::HRt)]).collect()
}

/// The documents of the battery.
fn table_docs() -> Vec<(&'static str, Vec<El>)> {
    let hpg = El::Code(Code::HPg);
    let mut v = vec![];
    // the review's: "intro", a hard page, a table with a header row
    v.push(("after a hard page", [para("intro"), vec![hpg.clone()], table(3, 3, Some(1))].concat()));
    v.push(("at the start, Tbl Opt", table(3, 3, Some(1))));
    v.push(("at the start, no Tbl Opt", table(3, 3, None)));
    v.push(("at the start, Tbl Opt, no header", table(4, 2, Some(0))));
    v.push(("long, header row", [para("intro"), table(90, 3, Some(1)), para("after")].concat()));
    v.push(("long, no Tbl Opt", [para("intro"), table(90, 2, None)].concat()));
    v.push(("two Tbl Opt", {
        let mut t = table(40, 2, Some(1));
        t.insert(1, opt(0));
        [vec![hpg.clone()], t].concat()
    }));
    let cols = El::Code(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] });
    let mut c = vec![cols, El::Code(Code::ColOn)];
    for k in 0..120 {
        c.extend(para(&format!("col{k}")));
    }
    c.push(El::Code(Code::ColOff));
    v.push(("after columns", [c.clone(), vec![hpg.clone()], table(30, 3, Some(1))].concat()));
    v.push(("after columns, no page break", [c, table(30, 3, Some(2))].concat()));
    v
}

fn moves() -> Vec<(&'static str, fn(&mut Wp))> {
    fn goto(wp: &mut Wp, p: u32) {
        func(wp, Func::GoTo);
        typed(wp, &p.to_string());
        func(wp, Func::Enter);
    }
    vec![
        ("PgDn", |wp| func(wp, Func::PgDn)),
        ("PgDn twice", |wp| {
            func(wp, Func::PgDn);
            func(wp, Func::PgDn);
        }),
        ("PgUp", |wp| func(wp, Func::PgUp)),
        ("Go To 1", |wp| goto(wp, 1)),
        ("Go To 2", |wp| goto(wp, 2)),
        ("Go To 3", |wp| goto(wp, 3)),
        ("Ctrl-Home Up", |wp| {
            func(wp, Func::GoTo);
            func(wp, Func::Up);
        }),
        ("Ctrl-Home Down", |wp| {
            func(wp, Func::GoTo);
            func(wp, Func::Down);
        }),
        ("Home Home Up", |wp| {
            func(wp, Func::Home);
            func(wp, Func::Home);
            func(wp, Func::Up);
        }),
        ("Home Home Down", |wp| {
            func(wp, Func::Home);
            func(wp, Func::Home);
            func(wp, Func::Down);
        }),
        ("Home Left", |wp| {
            func(wp, Func::Home);
            func(wp, Func::Left);
        }),
        ("Up", |wp| func(wp, Func::Up)),
        ("Down", |wp| func(wp, Func::Down)),
        ("View Document", |wp| {
            func(wp, Func::Print);
            typed(wp, "6");
            func(wp, Func::Exit);
        }),
        ("View Document, PgDn", |wp| {
            func(wp, Func::Print);
            typed(wp, "6");
            func(wp, Func::PgDn);
            func(wp, Func::Exit);
        }),
        ("View Document, PgUp", |wp| {
            func(wp, Func::Print);
            typed(wp, "6");
            func(wp, Func::PgUp);
            func(wp, Func::Exit);
        }),
    ]
}

/// Second review of 2.0.10, finding 2: from several places of each
/// document, Reveal Codes off and on, every movement that goes to the top
/// of a page or line; then a letter typed.  The table codes stay whole, the
/// cursor never rests inside `[Tbl Def][Tbl Opt][Row][Cell]`, and the
/// letter is there after a save and load in our own format and as .wp5.
#[test]
fn movements_never_leave_the_cursor_among_table_codes() {
    setup();
    crate::dlg::set(false);
    let mut n = 0;
    let mut bad = vec![];
    for (name, els) in table_docs() {
        for reveal in [false, true] {
            for (mv, go) in moves() {
                for from in 0..4 {
                    let mut wp = Wp::new(80, 25);
                    let e = wp.ed();
                    e.doc.els = els.clone();
                    e.doc.init.justify = Justify::Left;
                    e.reveal = reveal;
                    e.cursor = match from {
                        0 => 0,
                        1 => els.len(),
                        2 => els.len() / 2,
                        _ => els.iter().position(|x| matches!(x, El::Code(Code::Cell))).unwrap() + 1,
                    };
                    e.relayout();
                    go(&mut wp);
                    wp.close_menus();
                    let e = wp.ed();
                    let at = e.cursor;
                    if crate::editor::in_table_start(&e.doc.els, at) {
                        bad.push(format!("{name}, {mv} from {from}, reveal {reveal}: the cursor at {at} among the table codes"));
                        continue;
                    }
                    typed(&mut wp, "Q");
                    n += 1;
                    let d = wp.ed_ref().doc.clone();
                    if let Err(x) = tables_whole(&d.els) {
                        bad.push(format!("{name}, {mv} from {from}, reveal {reveal}: {x}"));
                        continue;
                    }
                    // (the saves for one movement of each document)
                    if from == 0 && !reveal || mv == "PgDn" {
                        for ext in ["bsw", "wp5"] {
                            let p = std::env::temp_dir().join(format!("bsw51_w1_tbl_{}_{:?}.{ext}", std::process::id(), std::thread::current().id()));
                            crate::fileio::save(&p, &d).unwrap();
                            let back = crate::fileio::load(&p).unwrap();
                            let _ = std::fs::remove_file(&p);
                            let q = back.els.iter().filter(|x| matches!(x, El::Ch('Q'))).count();
                            if q != 1 || tables_whole(&back.els).is_err() {
                                bad.push(format!("{name}, {mv} from {from}, reveal {reveal}, .{ext}: {q} Q, {:?}", tables_whole(&back.els)));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
    assert!(n > 1000, "{n}");
}

/// The review's keys: "intro", a page break, a table of 3 x 4 with a
/// header row; Ctrl-Home Up from the table, Home Home Up, PgDn, typing:
/// the text goes into the first cell (2.0.10 put it between `[Tbl Opt]`
/// and `[Row]`), Reveal Codes off and on; the editor's movements as well
/// in the 6.2 interface.
#[test]
fn the_review_keys_put_the_text_in_the_first_cell() {
    setup();
    for reveal in [false, true] {
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "intro");
        func(&mut wp, Func::HardPage);
        func(&mut wp, Func::ColumnsTable);
        typed(&mut wp, "21");
        typed(&mut wp, "3");
        func(&mut wp, Func::Enter);
        typed(&mut wp, "4");
        func(&mut wp, Func::Enter);
        // (a header row: Table Edit, Options, Header)
        let e = wp.ed();
        let def = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::TblDef { .. }))).unwrap();
        e.doc.els.insert(def + 1, opt(1));
        func(&mut wp, Func::Exit);
        wp.close_menus();
        wp.ed().reveal = reveal;
        wp.ed().relayout();
        func(&mut wp, Func::GoTo);
        func(&mut wp, Func::Up);
        func(&mut wp, Func::Home);
        func(&mut wp, Func::Home);
        func(&mut wp, Func::Up);
        func(&mut wp, Func::PgDn);
        typed(&mut wp, "LOST TEXT");
        let e = wp.ed_ref();
        tables_whole(&e.doc.els).unwrap();
        // (the table is made on a line of its own: page 2 starts with the
        // empty line before it, where the text goes; else the first cell)
        let def = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::TblDef { .. }))).unwrap();
        if let Some(t) = crate::tables::table_at(&e.doc.els, e.cursor) {
            assert_eq!(t.locate(e.cursor).map(|x| (x.0, x.1)), Some((0, 0)), "reveal {reveal}");
        } else {
            assert!(e.cursor <= def, "reveal {reveal}: {:?}", &e.doc.els[..e.doc.els.len().min(30)]);
        }
    }
    // 6.2: the editor's page movements
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    for reveal in [false, true] {
        let e = wp.ed();
        e.doc.els = [para("intro"), vec![El::Code(Code::HPg)], table(3, 3, Some(1))].concat();
        e.reveal = reveal;
        e.cursor = 0;
        e.relayout();
        e.page_move(1);
        assert!(!crate::editor::in_table_start(&e.doc.els, e.cursor), "page_move {reveal}");
        e.goto_page(2);
        assert!(!crate::editor::in_table_start(&e.doc.els, e.cursor), "goto_page {reveal}");
        e.page_top();
        assert!(!crate::editor::in_table_start(&e.doc.els, e.cursor), "page_top {reveal}");
    }
    crate::dlg::set(false);
}

// ---------------------------------------- Button Bar paths of 2.0.9

/// Finding 6, last point: a button of 2.0.9 for Graphics, Graphics Lines,
/// Create Horizontal / Create Vertical / Edit Horizontal / Edit Vertical
/// (6.2 bar) opens the box of 6.2 that does it now (Create with its Line
/// Orientation, the box to pick the line to edit), and in the 5.1
/// interface 5.1's own Graphics, Line screens as before.
#[test]
fn button_bar_paths_of_2_0_9_for_graphics_lines() {
    setup();
    let open = |on62: bool, path: &str| {
        crate::dlg::set(on62);
        let mut wp = Wp::new(80, 25);
        if on62 {
            wp.settings.interface = "62".into();
        }
        // (a line to edit)
        wp.ed().doc.els.push(El::Code(Code::GLine(crate::gfx::GLine::new(false, 6500))));
        wp.ed().cursor = 1;
        wp.ed().relayout();
        assert!(crate::menubar::run_path(&mut wp, path), "{path}");
        let s = screen(&wp);
        crate::dlg::set(false);
        s
    };
    let s = open(true, "Graphics > Graphics Lines > Create Horizontal");
    assert!(s.contains("Create Graphics Line") && s.contains("Horizontal"), "{s}");
    let s = open(true, "Graphics > Graphics Lines > Create Vertical");
    assert!(s.contains("Create Graphics Line"), "{s}");
    let line = s.lines().find(|l| l.contains("Line Orientation")).unwrap_or_default().to_string();
    assert!(line.contains("Vertical"), "{s}");
    for p in ["Graphics > Graphics Lines > Edit Horizontal", "Graphics > Graphics Lines > Edit Vertical"] {
        let s = open(true, p);
        assert!(s.contains("Select Graphics Line To Edit") || s.contains("Edit Graphics Line"), "{p}: {s}");
    }
    let s = open(false, "Graphics > Graphics Lines > Create Horizontal");
    assert!(s.contains("Graphics: Horizontal Line"), "{s}");
    let s = open(false, "Graphics > Graphics Lines > Create Vertical");
    assert!(s.contains("Graphics: Vertical Line"), "{s}");
    // (the paths of now still work; an unknown one is refused)
    assert!(open(true, "Graphics > Graphics Lines > Create").contains("Create Graphics Line"));
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    assert!(!crate::menubar::run_path(&mut wp, "Graphics > Graphics Lines > Create Diagonal"));
    crate::dlg::set(false);
}

// ------------------------------------------- third review of 2.0.10 (X2)

/// A small random source for the batteries (the same numbers every run).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// Random text: words with spaces, hyphens or none, digits with points.
fn random_text(r: &mut Rng, n: usize) -> Vec<El> {
    const SRC: [&str; 4] = ["Wim lot Chapter the first x ", "self-made co-op well-known ", "abcdefghijklmnopqrstuvwxyzABCDEFGHIJ", "1234.56 78,9 0.5 "];
    let src: Vec<char> = SRC[r.below(SRC.len())].chars().collect();
    let o = r.below(src.len());
    (0..n).map(|k| El::Ch(src[(o + k) % src.len()])).collect()
}

/// A document whose lines hold several aligned codes (centre and flush
/// right, with and without dots, tabs of every kind with and without a
/// leader, `[End Cntr/Align]`), with text between them of every length, in
/// a line, a table cell or a newspaper column.
fn several_aligned(r: &mut Rng) -> (Document, bool, bool) {
    let mut d = Document::new();
    d.init.justify = JUSTS[r.below(JUSTS.len())];
    let kinds = [TabKind::Left, TabKind::Right, TabKind::Center, TabKind::Decimal];
    d.init.tabs = TabSet { stops: [1800, 3000, 4200, 5400, 6600, 7800, 8700].iter().map(|&pos| TabStop { pos, kind: kinds[r.below(4)], dot_leader: r.below(2) == 0 }).collect(), relative: false };
    let mut line: Vec<El> = Vec::new();
    match r.below(4) {
        0 => line.push(El::Code(Code::Fmt(crate::fmt::Fmt::DotLeader { ch: '.', spaces: 0 }))),
        1 => line.push(El::Code(Code::Fmt(crate::fmt::Fmt::DotLeader { ch: '.', spaces: 2 }))),
        _ => {}
    }
    let n = r.below(30);
    line.extend(random_text(r, n));
    for _ in 0..2 + r.below(3) {
        line.push(El::Code(match r.below(7) {
            0 => Code::Center,
            1 => Code::CenterDot,
            2 => Code::FlushRight,
            3 => Code::FlushRightDot,
            4 => Code::Fmt(crate::fmt::Fmt::EndCenter),
            _ => Code::Tab,
        }));
        let n = [r.below(6), r.below(20), r.below(70)][r.below(3)];
        line.extend(random_text(r, n));
    }
    if r.below(2) == 0 {
        line.push(El::Code(Code::HRt));
        let n = r.below(40);
        line.extend(random_text(r, n));
    }
    d.els = match PLACES[r.below(PLACES.len())] {
        Place::Cell(n) => crate::tables::tblops::table_of(vec![(0..n).map(|k| if k == 0 { line.clone() } else { text(5, true, false) }).collect()], 6500, None),
        Place::Widths(w) => crate::tables::tblops::table_of(vec![(0..w.len()).map(|k| if k == 0 { line.clone() } else { text(3, true, false) }).collect()], 6500, Some(w.to_vec())),
        Place::Columns => {
            let mut v = vec![El::Code(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)];
            v.extend(line);
            v.push(El::Code(Code::ColOff));
            v
        }
        Place::Plain => line,
    };
    (d, r.below(2) == 0, r.below(3) == 0)
}

/// Third review, finding A: a leader segment followed by `[Center]` or
/// `[Flsh Rgt]` and text that overflows left characters on no line (the
/// dots spliced in made the last break count the wrong cells).  Lines with
/// several aligned codes, 20,000 random layouts: every character on exactly
/// one line, the dots between their texts, none over a character on paper.
#[test]
fn several_aligned_codes_on_a_line_battery() {
    let mut r = Rng(0x2010_3a);
    let mut bad: Vec<String> = vec![];
    let mut faults = 0;
    let n = 20_000;
    for k in 0..n {
        let (d, prop, on62) = several_aligned(&mut r);
        if let Err(e) = check_doc(&d, prop, on62) {
            faults += 1;
            if bad.len() < 10 {
                bad.push(format!("#{k} {:?} prop {prop} 62 {on62} {}: {e}", d.init.justify, crate::ui::els_to_prompt(&d.els)));
            }
        }
    }
    assert!(bad.is_empty(), "{faults} of {n} layouts with faults, the first:\n{}", bad.join("\n"));
}

/// Plays a key script as `--keys` does.
fn keys(wp: &mut Wp, script: &str) {
    for k in crate::script_keys(script) {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        crate::dispatch_key(wp, k);
        crate::pump(wp);
        wp.after_edit();
    }
}

fn wp51() -> Wp {
    setup();
    crate::dlg::set(false);
    Wp::new(80, 25)
}

/// Finding A, the reviewer's keys: "Middle" and "aa" are on a line.
#[test]
fn text_after_a_leader_and_a_centre_is_on_a_line() {
    for (script, word) in [
        (r#"{Shift-F6}{Shift-F6}"Middle text"{Alt-F6}"abcdefghijklmnopqrstuvwxyzabcdefgh""#, "Middle"),
        (r#""printer"{Alt-F6}{Alt-F6}"aa bb"{Shift-F6}"international""#, "aa"),
    ] {
        let mut wp = wp51();
        keys(&mut wp, script);
        let s = screen(&wp);
        assert!(s.contains(word), "{script}\n{s}");
        let e = wp.ed();
        e.ensure_layout();
        let d = e.doc.clone();
        invariants(&d, &e.layout, &crate::page::build_pages(&d, &e.layout, &MonoMetrics), &MonoMetrics).unwrap();
    }
}

/// Finding F: under Full justification an overlong line in a narrow cell
/// is not shrunk below what the compression limit allows: no space
/// advances backwards, nothing after it is printed over the text before.
/// (The tab of this line goes to a stop with a dot leader.  Only such a
/// line is held to this: an ordinary line prints as 2.0.9 printed it,
/// spaces below nothing included, review 6A; the dots of a leader must
/// never stand over its text.)
#[test]
fn full_justification_never_moves_text_back() {
    for prop in [false, true] {
        let c = Case { before: 9, before_spaces: true, lead: Lead::Tab(TabKind::Center), after: 3, after_spaces: true, place: Place::Widths(&[1500, 3000, 2000]), just: Justify::Full, dots: None, prop, on62: false };
        let d = doc_of(&c);
        let m: &dyn Metrics = if prop { &Prop } else { &MonoMetrics };
        let l = layout(&d, m);
        assert!(l.lines.iter().any(|x| !x.leaders.is_empty()));
        for p in crate::page::build_pages(&d, &l, m) {
            for r in &p.runs {
                assert!(r.adv.iter().all(|&a| a >= 0), "{:?} {:?}", r.text, r.adv);
            }
        }
        check(&c).unwrap();
    }
}

/// Third review (sweep), crashes that lost the open document: Block on
/// over text that gets shorter (Undo, a deletion), then Bold, Underline or
/// a case conversion; text columns with a column break in the last column.
#[test]
fn block_over_text_that_is_gone_does_not_crash() {
    for script in [
        r#""abcdef ghi"{Alt-F4}{Ctrl-z}{F6}"#,
        r#""abcdef ghi"{Alt-F4}{Ctrl-z}{F8}"#,
        r#""abcdef ghi"{Alt-F4}{Home}{Left}{Ctrl-End}{F6}"#,
        // (walks-00897 of the sweep, made short)
        r#""abcdef ghi"{Alt-F4}{Ctrl-z}{Shift-F3}"1""#,
        r#""abcdef ghi"{Alt-F4}{Ctrl-Home}{Down}"ab"{Ctrl-Bksp}{Shift-F3}"1""#,
    ] {
        let mut wp = wp51();
        keys(&mut wp, script);
        let e = wp.ed_ref();
        assert!(script.contains("Ctrl-End") || e.doc.els.iter().any(|x| matches!(x, El::Ch('a'))), "{script}");
        assert!(e.block_anchor.is_none_or(|a| a <= e.doc.els.len()), "{script}");
    }
    let mut wp = wp51();
    keys(&mut wp, r#""The quick brown fox jumps."{Enter}"Second line of text here."{Enter}"Third."{Enter}{Alt-F7}"13"{F7}"1""col one text"{Ctrl-Enter}"col two"{Left}{Ctrl-Enter}"#);
    let e = wp.ed();
    e.ensure_layout();
    assert_eq!(e.layout.page_paper.len(), e.layout.pages as usize);
    assert!(screen(&wp).contains("col one text"));
}

/// The 48 key scripts of the sweep that crashed 2.0.9 and the first build
/// of this round (44 in text columns, 4 with a block over text that was
/// gone): none crashes, the text typed first is still there.
#[test]
fn the_sweep_scripts_that_crashed() {
    let list = include_str!("w1r210_panics.txt");
    let mut n = 0;
    for line in list.lines().filter(|l| !l.trim().is_empty()) {
        let (id, script) = line.split_once('\t').unwrap();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut wp = wp51();
            keys(&mut wp, script);
            let _ = screen(&wp);
        }));
        assert!(got.is_ok(), "{id}: {script}");
        n += 1;
    }
    assert_eq!(n, 48);
}

/// A table at the start of the document: `[Tbl Def][Tbl Opt][Row][Cell]`.
fn table_at_start(opt: bool) -> Vec<El> {
    let mut v = table(2, 2, opt.then_some(1));
    v.extend(para("After."));
    v
}

/// Finding E: nothing can be inserted among the codes that start a table;
/// with the cursor there (Reveal Codes) it goes in front of the table, for
/// a later row into its first cell; deleting `[Tbl Opt]` stays possible.
#[test]
fn nothing_goes_among_the_codes_that_start_a_table() {
    for opt in [false, true] {
        let start = table_at_start(opt);
        let unit = if opt { 3 } else { 2 };
        for at in 1..=unit {
            let insert: [(&str, fn(&mut crate::editor::Editor)); 6] = [
                ("typing", |e| e.insert_char('Q')),
                ("Enter", |e| e.insert_code(Code::HRt)),
                ("a code", |e| e.insert_format(Code::Just(Justify::Center))),
                ("Margin Release", |e| e.insert_code(Code::MarRel)),
                ("paste", |e| e.insert_els(&[El::Ch('Q'), El::Ch('R')])),
                ("Bold", |e| e.toggle_attr(crate::doc::Attr::Bold)),
            ];
            for (what, f) in insert {
                let mut e = crate::editor::Editor::new();
                e.doc.els = start.clone();
                e.reveal = true;
                e.cursor = at;
                f(&mut e);
                tables_whole(&e.doc.els).map_err(|x| format!("{what} at {at}: {x}")).unwrap();
                let def = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::TblDef { .. }))).unwrap();
                assert!(def > 0 && e.cursor <= def, "{what} at {at}: {}", crate::ui::els_to_prompt(&e.doc.els));
            }
        }
    }
    // a later row: into its first cell
    let mut e = crate::editor::Editor::new();
    e.doc.els = table(2, 2, None);
    let row = e.doc.els.iter().rposition(|x| matches!(x, El::Code(Code::Row))).unwrap();
    e.reveal = true;
    e.cursor = row + 1;
    e.insert_char('Q');
    tables_whole(&e.doc.els).unwrap();
    assert_eq!(e.doc.els[row + 2], El::Ch('Q'));
    // keys: Reveal Codes, Home Home Home Up, Right, typed; [Tbl Opt]
    // deleted with Del, then typed; Shift-Tab
    for script in [
        r#"{Alt-F3}{Home}{Home}{Home}{Up}{Right}"LOST""#,
        r#"{Alt-F3}{Home}{Home}{Home}{Up}{Right}{Del}"LOST""#,
        r#"{Alt-F3}{Home}{Home}{Home}{Up}{Right}{Shift-Tab}"LOST""#,
        r#"{Alt-F3}{Home}{Home}{Home}{Up}{Right}{Right}{Enter}"LOST""#,
    ] {
        let mut wp = wp51();
        wp.ed().doc.els = table_at_start(true);
        wp.ed().relayout();
        keys(&mut wp, script);
        let els = wp.ed_ref().doc.els.clone();
        tables_whole(&els).map_err(|x| format!("{script}: {x}")).unwrap();
        let t = crate::ui::els_to_prompt(&els);
        assert!(t.contains("LOST"), "{script}: {t}");
        if script.contains("{Del}") {
            assert!(!els.iter().any(|x| matches!(x, El::Code(Code::TblOpt(_)))), "{script}: {t}");
        }
    }
}

/// Finding E, second layer: a document that already has text among the
/// start codes (an earlier version let it in) keeps it in every format:
/// written before the table, and moved there when it is read.
#[test]
fn text_among_the_start_codes_is_kept_in_every_format() {
    setup();
    for opt in [false, true] {
        let mut els = table_at_start(opt);
        // [Tbl Def]LOST[Tbl Opt][Row]… and a stray between a later [Row] and its [Cell]
        els.insert(1, El::Ch('L'));
        els.insert(2, El::Ch('O'));
        els.insert(3, El::Ch('S'));
        els.insert(4, El::Ch('T'));
        let row = els.iter().rposition(|x| matches!(x, El::Code(Code::Row))).unwrap();
        els.insert(row + 1, El::Ch('Z'));
        let mut d = Document::new();
        d.els = els;
        let fixed = crate::editor::lift_table_strays(&d.els).unwrap();
        tables_whole(&fixed).unwrap();
        assert!(crate::ui::els_to_prompt(&fixed).starts_with("LOST"), "{}", crate::ui::els_to_prompt(&fixed));
        assert_eq!(crate::editor::lift_table_strays(&fixed), None);
        for ext in ["wp5", "odt", "bsw", "docx", "wpd", "rtf", "htm", "fodt"] {
            let p = std::env::temp_dir().join(format!("bsw51_x2_stray_{}_{opt}.{ext}", std::process::id()));
            crate::fileio::save(&p, &d).unwrap();
            let back = crate::fileio::load(&p).unwrap();
            let _ = std::fs::remove_file(&p);
            let _ = std::fs::remove_file(p.with_extension(format!("{ext}.bk!")));
            let t = crate::ui::els_to_prompt(&back.els);
            assert!(t.contains("LOST") && t.contains('Z'), "{ext}: {t}");
            if matches!(ext, "wp5" | "odt" | "bsw" | "docx" | "wpd") {
                tables_whole(&back.els).map_err(|x| format!("{ext}: {x}: {t}")).unwrap();
                assert!(t.find("LOST") < t.find("[Tbl Def"), "{ext}: {t}");
            }
        }
    }
}

/// Finding K: Spaces Between Dots set to 0 on purpose (`[Dot Lead Char:.,0]`,
/// no longer the default) gives dots with no blanks between them in 6.2 and
/// a blank on each side in 5.1 (as before), and it is kept in the native
/// file and in .wpd (a .wp5 file has no such code: Save reports it lost, as
/// for every `[Dot Lead Char]`).
#[test]
fn spaces_between_dots_zero_is_kept() {
    setup();
    let mut d = Document::new();
    d.init.justify = Justify::Left;
    d.els = vec![El::Code(Code::Fmt(crate::fmt::Fmt::DotLeader { ch: '.', spaces: 0 }))];
    d.els.extend("Ab".chars().map(El::Ch));
    d.els.push(El::Code(Code::FlushRightDot));
    d.els.extend("12".chars().map(El::Ch));
    for ext in ["bsw", "wpd"] {
        let p = std::env::temp_dir().join(format!("bsw51_x2_dots0_{}.{ext}", std::process::id()));
        crate::fileio::save(&p, &d).unwrap();
        let back = crate::fileio::load(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        assert!(back.els.iter().any(|x| matches!(x, El::Code(Code::Fmt(crate::fmt::Fmt::DotLeader { ch: '.', spaces: 0 })))), "{ext}: {}", crate::ui::els_to_prompt(&back.els));
        for on62 in [false, true] {
            crate::dlg::set(on62);
            let l = layout(&back, &MonoMetrics);
            crate::dlg::set(false);
            let row: String = {
                let mut row = vec![' '; 90];
                for c in &l.lines[0].cells {
                    row[c.col as usize] = c.ch;
                }
                row[10..].iter().collect::<String>().trim_end().to_string()
            };
            let want = if on62 { format!("Ab{}12", ".".repeat(61)) } else { format!("Ab {} 12", ".".repeat(59)) };
            assert_eq!(row, want, "{ext} {on62}");
        }
    }
}

/// The codes of the document as Reveal Codes names them.
fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

/// Finding D, as real 5.1 does it (measured, runs x2kd01 … x2kd65): Center
/// (Flush Right) pressed right behind its code makes it dotted, wherever
/// the code stands and whether text follows or not; once more, plain
/// again; at the start of a line that begins with the code (Home Left)
/// nothing changes.  The change is one undo step.
#[test]
fn center_twice_as_in_5_1() {
    for (key, plain, dotted) in [("{Shift-F6}", "[Center]", "[Dot Center]"), ("{Alt-F6}", "[Flsh Rgt]", "[Dot Flsh Rgt]")] {
        let k2 = format!("{key}{key}");
        for (script, want) in [
            (format!(r#"{k2}"Chapter""#), format!("{dotted}Chapter")),
            (format!(r#"{k2}{key}"x""#), format!("{plain}x")),
            (format!(r#""abc"{k2}"mid""#), format!("abc{dotted}mid")),
            (format!(r#"{key}"mid"{{Home}}{{Left}}{key}"Q""#), format!("{plain}Qmid")),
            (format!(r#"{key}"mid"{{Home}}{{Home}}{{Left}}{key}"Q""#), format!("{plain}Qmid")),
            (format!(r#"{key}"a"{{Bksp}}{key}"x""#), format!("{dotted}x")),
            (format!(r#"{key}{{Left}}{{Right}}{key}"x""#), format!("{dotted}x")),
            (format!(r#"{key}"mid"{{Left}}{{Left}}{{Left}}{key}"#), format!("{dotted}mid")),
            (format!(r#"{key}"mid"{{Home}}{{Left}}{{Right}}{{Home}}{{Left}}{key}"#), format!("{plain}mid")),
        ] {
            let mut wp = wp51();
            keys(&mut wp, &script);
            assert_eq!(codes(&wp), want, "{script}");
        }
        // one undo step
        let mut wp = wp51();
        keys(&mut wp, &format!(r#"{key}"mid"{{Left}}{{Left}}{{Left}}{key}"#));
        assert_eq!(codes(&wp), format!("{dotted}mid"));
        assert!(wp.ed().undo());
        assert_eq!(codes(&wp), format!("{plain}mid"));
    }
}

/// Finding J: the dots of a leader on the 5.1 screen stand on every odd
/// column counted from the edge of the paper (1.1", 1.3" …), as in real
/// 5.1 (runs x2kj1 … x2kj6): a one-cell gap on an odd column shows a dot
/// touching both texts, on an even one a blank; there is no blank of its
/// own before the text after.
#[test]
fn leader_gaps_of_a_few_cells_on_the_5_1_screen() {
    crate::dlg::set(false);
    for gap in 1..=6usize {
        for before in ["Flush", "Flushx"] {
            let mut d = Document::new();
            d.init.justify = Justify::Left;
            d.els = before.chars().map(El::Ch).collect();
            d.els.push(El::Code(Code::FlushRightDot));
            // (the right margin at column 75, the text before from column 10)
            let r = 75 - 10 - before.len() - gap;
            d.els.extend(text(r, false, false));
            let l = layout(&d, &MonoMetrics);
            let mut row = vec![' '; 90];
            for c in &l.lines[0].cells {
                row[c.col as usize] = c.ch;
            }
            let c0 = 10 + before.len();
            let got: String = row[c0..c0 + gap].iter().collect();
            let want: String = (c0..c0 + gap).map(|c| if c % 2 == 1 { '.' } else { ' ' }).collect();
            assert_eq!(got, want, "{before} gap {gap}: {:?}", row.iter().collect::<String>());
        }
    }
}

/// Finding G, as real 5.1 does it (runs x2kg01 … x2kg54): PgUp, Go To a
/// page, Ctrl-Home Up and Home Home Up onto a page that begins with a table
/// put the cursor before `[Tbl Def]` (no "Cell" on the status line); a
/// letter typed goes in front of the table.
#[test]
fn a_page_that_begins_with_a_table_is_entered_before_it() {
    let hpg = El::Code(Code::HPg);
    let docs: Vec<(Vec<El>, u32)> = vec![
        ([table(2, 2, None), para("After."), vec![hpg.clone()], para("P2")].concat(), 1),
        ([table(2, 2, Some(1)), para("After."), vec![hpg.clone()], para("P2")].concat(), 1),
        ([para("text"), vec![hpg.clone()], table(2, 2, None), para("After."), vec![hpg.clone()], para("P3")].concat(), 2),
    ];
    for (els, page) in docs {
        for script in ["{PgUp}", "GOTO", "{Ctrl-Home}{Up}", "{Home}{Home}{Up}"] {
            if script == "{Home}{Home}{Up}" && page != 1 {
                continue;
            }
            let mut wp = wp51();
            wp.ed().doc.els = els.clone();
            wp.ed().cursor = els.len();
            wp.ed().relayout();
            match script {
                // (from the page after: PgUp; from its own last line: Ctrl-Home Up)
                "GOTO" => keys(&mut wp, &format!(r#"{{Ctrl-Home}}"{page}"{{Enter}}"#)),
                "{Ctrl-Home}{Up}" => {
                    let off = els.iter().position(|x| matches!(x, El::Code(Code::TblOff))).unwrap();
                    wp.ed().cursor = off + 1;
                    keys(&mut wp, script);
                }
                _ => keys(&mut wp, script),
            }
            let def = wp.ed_ref().doc.els.iter().position(|x| matches!(x, El::Code(Code::TblDef { .. }))).unwrap();
            assert_eq!(wp.ed_ref().cursor, def, "{script} page {page}: {}", codes(&wp));
            keys(&mut wp, r#""Z""#);
            let t = codes(&wp);
            assert!(t.contains("Z[Tbl Def"), "{script} page {page}: {t}");
        }
    }
}

// ------------------------------------------------------------- Advance

const IN: i32 = 1200;

fn adv(a: crate::fmt::Adv, v: i32) -> El {
    El::Code(Code::Fmt(crate::fmt::Fmt::Adv(a, v)))
}

fn words(s: &str) -> Vec<El> {
    s.chars().map(El::Ch).collect()
}

/// Page and top of the line holding element `el`, and the top its text
/// there prints at (behind an advance on the line).
fn place_of(l: &Layout, el: usize) -> (u32, i32, i32) {
    let line = &l.lines[l.line_of(el)];
    (line.page, line.y, line.adv.iter().rev().find(|a| a.0 < el).map_or(line.y, |a| a.1))
}

fn find(d: &Document, s: &str) -> usize {
    let v: Vec<El> = words(s);
    (0..d.els.len()).find(|&k| d.els[k..].starts_with(&v)).unwrap_or_else(|| panic!("{s}"))
}

/// Finding C, as real 5.1 places and prints the lines (runs x2bc01 …
/// x2bc22, Letter paper, 1" margins, lines of 1/6"): an advance to a line
/// is a place on the page, at most the bottom margin; a line it takes
/// there that does not fit goes to the next page and to that place again,
/// unless it is the first of its page or the last of the document; the
/// lines after it follow it; an advance behind text on the line moves the
/// text after it; advances up overprint.  Pagination and the printed page
/// agree; nothing is printed off the paper.
#[test]
fn advance_places_lines_as_5_1() {
    use crate::fmt::Adv::{Down, ToLine, Up};
    let line = IN / 6;
    let lines = |pre: &str, n: usize| -> Vec<El> { (1..=n).flat_map(|k| [words(&format!("{pre}{k:02}")), vec![El::Code(Code::HRt)]].concat()).collect() };
    let doc = |els: Vec<El>| {
        let mut d = Document::new();
        d.els = els;
        d
    };
    let check = |d: &Document, want: &[(&str, u32, i32)]| {
        let l = layout(d, &MonoMetrics);
        for &(w, page, top) in want {
            let (p, _, t) = place_of(&l, find(d, w));
            assert_eq!((w, p, t), (w, page, top), "{}", crate::ui::els_to_prompt(&d.els));
        }
        // printed where the layout has it, never off the paper
        for p in crate::page::build_pages(d, &l, &MonoMetrics) {
            for r in &p.runs {
                assert!(r.y > 0 && r.y < 11 * IN, "{:?} at {}", r.text, r.y);
            }
            for &(w, page, top) in want {
                if page == p.number {
                    let first = w.chars().next().unwrap();
                    assert!(p.runs.iter().any(|r| r.text.first() == Some(&first) && r.y > top && r.y < top + line), "{w} printed at {top}: {:?}", p.runs.iter().map(|r| (r.text.iter().collect::<String>(), r.y)).collect::<Vec<_>>());
                }
            }
        }
    };
    let hrt = || vec![El::Code(Code::HRt)];
    // 1. five lines, [AdvToLn:10.3"]bottom, the end of the document: page 1 at 10"
    check(&doc([lines("l", 5), vec![adv(ToLine, 10 * IN + 360)], words("bottom")].concat()), &[("l05", 1, IN + 4 * line), ("bottom", 1, 10 * IN)]);
    // … with a return and a line after it: page 2 at 10", that one on page 3
    check(&doc([lines("l", 5), vec![adv(ToLine, 10 * IN + 360)], words("bottom"), hrt(), words("next")].concat()), &[("bottom", 2, 10 * IN), ("next", 3, IN)]);
    check(&doc([lines("l", 5), vec![adv(ToLine, 10 * IN - 60)], words("bottom"), hrt(), words("next")].concat()), &[("bottom", 2, 10 * IN - 60), ("next", 3, IN)]);
    // 2. [AdvToLn:9.9"] first: b1 stays on page 1, b2 and b3 on page 2
    check(&doc([vec![adv(ToLine, 9 * IN + 1080)], words("b1"), hrt(), words("b2"), hrt(), words("b3")].concat()), &[("b1", 1, 9 * IN + 1080), ("b2", 2, IN), ("b3", 2, IN + line)]);
    // 3. 30 lines, [AdvToLn:2"], 30 lines: all on page 1, over the first ones
    check(&doc([lines("a", 30), vec![adv(ToLine, 2 * IN)], lines("b", 30)].concat()), &[("a30", 1, IN + 29 * line), ("b01", 1, 2 * IN), ("b30", 1, 2 * IN + 29 * line)]);
    // 4. past the page: at 10"
    check(&doc([vec![adv(ToLine, 12 * IN)], words("p1"), hrt(), words("p2")].concat()), &[("p1", 1, 10 * IN), ("p2", 2, IN)]);
    // 5. behind text, 6. behind a tab: the text after it 3" down, the next line below it
    check(&doc([words("abc"), vec![adv(ToLine, 3 * IN)], words("def"), hrt(), words("next")].concat()), &[("abc", 1, IN), ("def", 1, 3 * IN), ("next", 1, 3 * IN + line)]);
    check(&doc([vec![El::Code(Code::Tab), adv(ToLine, 3 * IN)], words("ghi"), hrt(), words("next")].concat()), &[("ghi", 1, 3 * IN), ("next", 1, 3 * IN + line)]);
    // 7. [AdvDn:3"] and 50 lines: d1 at 4", 36 lines on page 1
    check(&doc([vec![adv(Down, 3 * IN)], words("d1"), hrt(), lines("n", 50)].concat()), &[("d1", 1, 4 * IN), ("n35", 1, 4 * IN + 35 * line), ("n36", 2, IN)]);
    // 8. [AdvUp:1"] after ten lines
    check(&doc([lines("a", 10), vec![adv(Up, IN)], words("up"), hrt(), words("after")].concat()), &[("up", 1, IN + 10 * line - IN), ("after", 1, IN + 11 * line - IN)]);
    // behind a bold code, on page 2, two on a page
    check(&doc([lines("a", 3), vec![El::Code(Code::HPg), El::Code(Code::AttrOn(crate::doc::Attr::Bold)), adv(ToLine, 5 * IN)], words("bold"), vec![El::Code(Code::AttrOff(crate::doc::Attr::Bold))], hrt(), vec![adv(ToLine, 7 * IN)], words("seven")].concat()), &[("bold", 2, 5 * IN), ("seven", 2, 7 * IN)]);
}

/// Finding C in headers, footers and notes (runs x2bc09, x2bc19, x2bc21,
/// x2bc16): in a header an advance to a line is a place on the page, the
/// text of the page goes below it (one above the header's top is not made);
/// a footer prints its advanced line there; in a footnote an advance is not
/// made (5.1 prints it at that place on the page with the note's room above
/// it, which here would be off the page or over the text).
#[test]
fn advance_in_headers_footers_and_notes() {
    use crate::fmt::Adv::ToLine;
    let line = IN / 6;
    let hf = |which: u8, els: Vec<El>| El::Code(Code::HeadFoot { which, occ: crate::doc::Occurrence::Every, els });
    let run_y = |pages: &[crate::page::Page], s: &str| -> Option<(u32, i32)> {
        let w = s.split(' ').next().unwrap();
        pages.iter().find_map(|p| p.runs.iter().find(|r| r.text.iter().collect::<String>().split(' ').any(|x| x == w)).map(|r| (p.number, r.y)))
    };
    let base = |top: i32| top + 2 * IN / 12 * 4 / 5;
    let page = |els: Vec<El>| {
        let mut d = Document::new();
        d.els = els;
        let l = layout(&d, &MonoMetrics);
        let p = crate::page::build_pages(&d, &l, &MonoMetrics);
        (d, l, p)
    };
    // [AdvToLn:0.5"]head: not above the header's top; the body below it
    let (d, l, p) = page([vec![hf(0, [vec![adv(ToLine, IN / 2)], words("head")].concat())], words("body")].concat());
    assert_eq!(run_y(&p, "head"), Some((1, base(IN))));
    let (d1, l1, _) = page([vec![hf(0, words("head"))], words("body")].concat());
    let plain = place_of(&l1, find(&d1, "body")).1;
    assert_eq!(place_of(&l, find(&d, "body")).1, plain);
    // hone / [AdvToLn:1.5"]htwo / hthree: htwo at 1.5", the body at 2"
    let (d, l, p) = page([vec![hf(0, [words("hone"), vec![El::Code(Code::HRt), adv(ToLine, IN * 3 / 2)], words("htwo"), vec![El::Code(Code::HRt)], words("hthree")].concat())], words("body")].concat());
    assert_eq!(run_y(&p, "htwo"), Some((1, base(IN * 3 / 2))));
    assert_eq!(run_y(&p, "hthree"), Some((1, base(IN * 3 / 2 + line))));
    // (the header 1/2" taller than its three lines: to 1.5" and two lines)
    assert_eq!(place_of(&l, find(&d, "body")).1, plain + IN / 2 + line);
    // a footer [AdvToLn:9.5"]foot: printed at 9.5"
    let (_, _, p) = page([vec![hf(2, [vec![adv(ToLine, IN * 19 / 2)], words("foot")].concat())], words("body")].concat());
    assert_eq!(run_y(&p, "foot"), Some((1, base(IN * 19 / 2))));
    // a footer at 10.5": at the bottom margin, on the paper
    let (_, _, p) = page([vec![hf(2, [vec![adv(ToLine, IN * 21 / 2)], words("foot")].concat())], words("body")].concat());
    let (_, y) = run_y(&p, "foot").unwrap_or_else(|| panic!("{:?}", p.iter().map(|p| p.runs.iter().map(|r| (r.text.iter().collect::<String>(), r.y)).collect::<Vec<_>>()).collect::<Vec<_>>()));
    assert!(y > 0 && y < 11 * IN, "{y}");
    // a footnote [AdvToLn:9"]note text: printed with the note, on page 1
    let (_, _, p) = page([words("text"), vec![El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: [vec![adv(ToLine, 9 * IN)], words("note text")].concat() })], words(" more")].concat());
    let (pg, y) = run_y(&p, "note text").unwrap();
    assert!(pg == 1 && y > IN && y < 10 * IN, "{pg} {y}");
}
