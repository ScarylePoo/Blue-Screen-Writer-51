//! Round 2.0.10, fixes after the fourth review (X4): text among the codes
//! that start a table (nested texts, malformed input, every insertion
//! path), Full justification that ends every line at its edge, Advance in
//! headers, footers, cells and columns, Center twice, the table size limit.

use crate::doc::{Attr, Code, Document, El, NoteKind, Occurrence};
use crate::ui::Wp;

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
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

fn wp62() -> Wp {
    setup();
    crate::dlg::set(true);
    Wp::new(80, 25)
}

fn prompt(els: &[El]) -> String {
    crate::ui::els_to_prompt(els)
}

fn chars(s: &str) -> Vec<El> {
    s.chars().map(El::Ch).collect()
}

fn para(s: &str) -> Vec<El> {
    s.chars().map(El::Ch).chain([El::Code(Code::HRt)]).collect()
}

/// A table of `n` rows and `cols` columns, "r0c0" … in its cells.
fn table(n: usize, cols: usize) -> Vec<El> {
    let rows = (0..n).map(|r| (0..cols).map(|c| chars(&format!("r{r}c{c}"))).collect()).collect();
    crate::tables::tblops::table_of(rows, 6500, None)
}

/// Nothing but the table's own codes between `[Tbl Def]` and its first
/// `[Cell]`, nor between a `[Row]` and its `[Cell]`; in nested texts too.
fn starts_clean(els: &[El]) -> Result<(), String> {
    for (i, e) in els.iter().enumerate() {
        match e {
            El::Code(Code::TblDef { .. }) | El::Code(Code::Row) => {
                let mut j = i + 1;
                while matches!(els.get(j), Some(El::Code(Code::TblOpt(_) | Code::Row))) && matches!(e, El::Code(Code::TblDef { .. })) {
                    j += 1;
                }
                if !matches!(els.get(j), Some(El::Code(Code::Cell))) {
                    return Err(format!("{:?} at {i} followed by {:?}: {}", e, els.get(j), prompt(els)));
                }
            }
            El::Code(Code::Note { els: inner, .. } | Code::HeadFoot { els: inner, .. }) => starts_clean(inner)?,
            El::Code(Code::GBox(g)) => {
                starts_clean(&g.text)?;
                starts_clean(&g.caption)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn count_ch(els: &[El], ch: char) -> usize {
    els.iter()
        .map(|e| match e {
            El::Ch(c) if *c == ch => 1,
            El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) => count_ch(els, ch),
            El::Code(Code::GBox(g)) => count_ch(&g.text, ch) + count_ch(&g.caption, ch),
            _ => 0,
        })
        .sum()
}

fn temp(name: &str, ext: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("bsw51_x4_{name}_{}_{:?}.{ext}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""))
}

fn round_trip(d: &Document, ext: &str) -> Document {
    let p = temp("rt", ext);
    crate::fileio::save(&p, d).unwrap();
    let back = crate::fileio::load(&p).unwrap();
    let _ = std::fs::remove_file(&p);
    let _ = std::fs::remove_file(p.with_extension(format!("{ext}.bk!")));
    back
}

// ------------------------------------------- finding 1: strays, nested

/// A table whose `[Tbl Def]` and second `[Row]` have a stray `X` behind them.
fn stray_table() -> Vec<El> {
    let mut t = table(2, 2);
    t.insert(1, El::Ch('X'));
    let row = t.iter().rposition(|x| matches!(x, El::Code(Code::Row))).unwrap();
    t.insert(row + 1, El::Ch('X'));
    t
}

#[test]
fn strays_in_nested_texts_are_kept_in_every_format() {
    setup();
    let nested = |e: El| {
        let mut d = Document::new();
        d.els = para("Body.");
        d.els.insert(0, e);
        d
    };
    let mut boxed = crate::gfx::GBox::new(crate::gfx::BoxKind::Text);
    boxed.text = stray_table();
    let docs = [
        ("header", nested(El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: stray_table() }))),
        ("footer", nested(El::Code(Code::HeadFoot { which: 2, occ: Occurrence::Every, els: stray_table() }))),
        ("footnote", nested(El::Code(Code::Note { kind: NoteKind::Foot, els: stray_table() }))),
        ("endnote", nested(El::Code(Code::Note { kind: NoteKind::End, els: stray_table() }))),
        ("box", nested(El::Code(Code::GBox(Box::new(boxed))))),
    ];
    for (what, d) in docs {
        assert_eq!(count_ch(&d.els, 'X'), 2);
        let l = crate::editor::lift_table_strays_doc(&d).unwrap_or_else(|| panic!("{what}: nothing lifted"));
        starts_clean(&l.els).unwrap();
        assert_eq!(count_ch(&l.els, 'X'), 2, "{what}");
        assert!(crate::editor::lift_table_strays_doc(&l).is_none(), "{what}");
        for ext in ["wp5", "wpd", "odt", "rtf", "bsw", "docx"] {
            // (boxes: only the formats that keep a text box's text)
            if what == "box" && matches!(ext, "rtf" | "odt") {
                continue;
            }
            let back = round_trip(&d, ext);
            assert_eq!(count_ch(&back.els, 'X'), 2, "{what} {ext}: {}", prompt(&back.els));
        }
    }
    // a style's codes
    let mut d = Document::new();
    d.els = para("Body.");
    d.styles.push(crate::doc::StyleDef { name: "T".into(), on: stray_table(), ..Default::default() });
    let l = crate::editor::lift_table_strays_doc(&d).unwrap();
    starts_clean(&l.styles[0].on).unwrap();
    assert_eq!(count_ch(&l.styles[0].on, 'X'), 2);
}

#[test]
fn malformed_table_starts_never_lose_text() {
    let x = El::Ch('X');
    let def = || El::Code(Code::TblDef { cols: vec![3000, 3000] });
    let cases: Vec<(&str, Vec<El>)> = vec![
        ("[Row]X[Tbl Off]", {
            let mut t = table(1, 2);
            let off = t.len() - 1;
            t.splice(off..off, [El::Code(Code::Row), x.clone()]);
            t
        }),
        ("[Tbl Def]X[Tbl Def]", {
            let mut t = vec![def(), x.clone()];
            t.extend(table(1, 2));
            t
        }),
        ("[Tbl Def]X at the end", {
            let mut t = para("a");
            t.extend([def(), x.clone()]);
            t
        }),
        ("[Tbl Def][Row]X at the end", {
            let mut t = para("a");
            t.extend([def(), El::Code(Code::Row), x.clone()]);
            t
        }),
    ];
    for (what, els) in cases {
        let l = crate::editor::lift_table_strays(&els).unwrap_or_else(|| panic!("{what}: nothing lifted"));
        assert_eq!(count_ch(&l, 'X'), 1, "{what}: {}", prompt(&l));
        let at = l.iter().position(|e| *e == x).unwrap();
        assert!(at == 0 || !matches!(l[at - 1], El::Code(Code::TblDef { .. } | Code::Row | Code::TblOpt(_))), "{what}: {}", prompt(&l));
        let mut d = Document::new();
        d.els = els.clone();
        for ext in ["wp5", "odt", "bsw", "wpd"] {
            let back = round_trip(&d, ext);
            assert_eq!(count_ch(&back.els, 'X'), 1, "{what} {ext}: {}", prompt(&back.els));
        }
    }
}

/// A stray of codes only (Bold off of a block that ended among the start
/// codes) goes in front of the table without an empty line, and the table
/// is not bold.
#[test]
fn a_stray_code_goes_before_the_table_without_an_empty_line() {
    setup();
    let mut els = vec![El::Code(Code::AttrOn(Attr::Bold))];
    els.extend(para("Before."));
    let t0 = els.len();
    els.extend(table(2, 2));
    els.insert(t0 + 1, El::Code(Code::AttrOff(Attr::Bold)));
    els.extend(para("After."));
    let mut d = Document::new();
    d.els = els;
    for ext in ["wp5", "odt", "bsw", "wpd", "docx"] {
        let back = round_trip(&d, ext);
        let t = prompt(&back.els);
        starts_clean(&back.els).map_err(|e| format!("{ext}: {e}")).unwrap();
        assert!(!t.contains("[HRt][HRt]"), "{ext}: {t}");
        let def = back.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let r = def + back.els[def..].iter().position(|e| *e == El::Ch('r')).unwrap();
        assert!(!back.attrs_at(r).has(Attr::Bold), "{ext}: {t}");
        let b = back.els.iter().position(|e| *e == El::Ch('B')).unwrap();
        assert!(back.attrs_at(b).has(Attr::Bold), "{ext}: {t}");
    }
}

// ------------------------------- finding 2: every path of insertion

/// The fixture documents of the review: "Before.", a table of 2×2 (with
/// `[Tbl Opt]` or without), "After.".
fn fixture(opt: bool) -> Vec<El> {
    let mut v = para("Before.");
    let mut t = table(2, 2);
    if opt {
        t.insert(1, El::Code(Code::TblOpt(crate::doc::TblOpt { header_rows: 1, ..Default::default() })));
    }
    v.extend(t);
    v.extend(para("After."));
    v
}

/// The block operations of the review's set (keys of the interface).
fn block_ops(on62: bool) -> Vec<&'static str> {
    if on62 {
        vec![
            "{Ctrl-b}", "{Ctrl-u}", "{Ctrl-i}", "{F9}{Enter}", "{Shift-F6}", "{Alt-F6}", "{Ctrl-x}{Home}{Home}{Down}{Ctrl-v}", "{Ctrl-c}{Ctrl-v}",
            "{Del}", "{Shift-F8}\"9\"{Enter}", "{Ctrl-F8}\"1\"", "{Ctrl-F8}\"2\"\"4\"", "{Shift-F3}\"1\"", "{Ctrl-F8}{Down}{Enter}", "{Alt-F8}",
        ]
    } else {
        vec![
            "{F6}", "{F8}", "{Ctrl-F8}\"1\"\"1\"", "{Ctrl-F8}\"1\"\"5\"", "{Ctrl-F8}\"2\"\"4\"", "{Ctrl-F8}\"2\"\"8\"", "{Ctrl-F8}\"4\"{Down}{Enter}", "{Shift-F6}",
            "{Alt-F6}", "{Shift-F3}\"1\"", "{Ctrl-F4}\"1\"\"1\"{Home}{Home}{Down}{Enter}", "{Ctrl-F4}\"1\"\"2\"{Enter}", "{Del}\"y\"", "{Shift-F8}\"y\"", "{Shift-F8}\"q\"\"2\"",
        ]
    }
}

/// Runs `script` on a fixture key by key; after every key nothing but the
/// table's own codes may stand among the codes that start a table.  The
/// net of `after_edit` is off: every path has to find the place itself.
fn clean_after_every_key(on62: bool, start: &[El], script: &str) -> Result<(), String> {
    let mut wp = if on62 { wp62() } else { wp51() };
    // (whatever a file prompt might take goes to the temp folder)
    wp.cwd = std::env::temp_dir();
    wp.ed().doc.els = start.to_vec();
    wp.ed().cursor = 0;
    wp.ed().relayout();
    crate::editor::NO_SETTLE.with(|n| n.set(true));
    let mut res = Ok(());
    for (k, key) in crate::script_keys(script).into_iter().enumerate() {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        crate::dispatch_key(&mut wp, key);
        crate::pump(&mut wp);
        wp.after_edit();
        if let Err(e) = starts_clean(&wp.ed_ref().doc.els) {
            res = Err(format!("after key {k}: {e}"));
            break;
        }
    }
    crate::editor::NO_SETTLE.with(|n| n.set(false));
    res
}

/// The review's set of 4,800 scripts: the fixtures with and without
/// `[Tbl Opt]`, Reveal Codes on and off, a block from the top to 6 … 25
/// Rights or from there to the end, 15 block operations, both interfaces;
/// then "Z" typed.
#[test]
fn block_operations_never_put_codes_among_the_start_codes() {
    let mut bad = vec![];
    let mut n = 0;
    for on62 in [false, true] {
        for opt in [false, true] {
            let start = fixture(opt);
            for reveal in [false, true] {
                for rights in 6..26 {
                    for down in [false, true] {
                        for op in block_ops(on62) {
                            let mut s = String::from(if reveal { "{Alt-F3}" } else { "" });
                            let r = "{Right}".repeat(rights);
                            if down {
                                s += &format!("{r}{{Alt-F4}}{{Home}}{{Home}}{{Down}}");
                            } else {
                                s += &format!("{{Alt-F4}}{r}");
                            }
                            s += op;
                            s += "\"Z\"{Esc}{Esc}";
                            n += 1;
                            if let Err(e) = clean_after_every_key(on62, &start, &s) {
                                if bad.len() < 12 {
                                    bad.push(format!("62 {on62} opt {opt}: {s}: {e}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(n, 4800);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The review's cases a), b) and d) by their keys, and that the net of
/// `after_edit` moves out what a path still put there.
#[test]
fn the_review_cases_of_insertion() {
    let start = r#""Before."{Enter}{Alt-F7}"21""2"{Enter}"2"{Enter}{F7}"r0c0"{Tab}"r0c1"{Tab}"r1c0"{Home}{Home}{Down}"After."{Home}{Home}{Up}"#;
    for (case, script) in [
        ("a", format!("{start}{{Alt-F3}}{{Alt-F4}}{}{{F6}}", "{Right}".repeat(9))),
        ("b", format!("{start}{{Alt-F3}}{}{{Alt-F4}}{{Home}}{{Home}}{{Down}}{{F8}}", "{Right}".repeat(9))),
    ] {
        let mut wp = wp51();
        keys(&mut wp, &script);
        let els = &wp.ed_ref().doc.els;
        starts_clean(els).map_err(|e| format!("{case}: {e}")).unwrap();
        assert_eq!(count_ch(els, 'c'), 3, "{case}: {}", prompt(els));
    }
    let d = r#""Before."{Enter}{Shift-F8}"16""2"{Enter}{F7}{Alt-F7}"21""2"{Enter}"2"{Enter}{F7}"r0c0"{Home}{Home}{Down}"After."{Home}{Home}{Up}"#;
    for reveal in ["", "{Alt-F3}"] {
        let mut wp = wp51();
        keys(&mut wp, &format!(r#"{d}{reveal}{{Shift-F8}}"q""2"{{End}}{{Right}}{{Right}}{{Alt-F4}}{{Shift-F8}}"LOST""#));
        let els = &wp.ed_ref().doc.els;
        starts_clean(els).unwrap();
        let t = prompt(els);
        assert_eq!(count_ch(els, 'c'), 1, "{reveal}: {t}");
        // (the review's keys, Reveal Codes off: typing lands before the table)
        assert!(!reveal.is_empty() || t.contains("LOST"), "{reveal}: {t}\n{}", screen(&wp));
    }
    // the net: a stray put there directly goes out on the next key
    let mut wp = wp51();
    wp.ed().doc.els = fixture(true);
    wp.ed().doc.els.insert(9, El::Code(Code::AttrOff(Attr::Bold)));
    wp.ed().doc.els.insert(10, El::Ch('Q'));
    wp.ed().cursor = 11;
    wp.ed().dirty();
    wp.after_edit();
    let els = &wp.ed_ref().doc.els;
    starts_clean(els).unwrap();
    assert_eq!(count_ch(els, 'Q'), 1);
    assert_eq!(els[wp.ed_ref().cursor - 1], El::Ch('Q'), "{}", prompt(els));
}

/// A small random source (the same numbers every run).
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

/// Random key scripts on the fixtures (Table Edit left out, as in the
/// review): after every key nothing among the start codes, with the net
/// of `after_edit` off.
fn fuzz(n: usize, seed: u64) -> Vec<String> {
    // (no key that saves or prints: Ctrl-F5, F10, Shift-F7 are left out)
    const KEYS: [&str; 44] = [
        "{Right}", "{Right}", "{Right}", "{Left}", "{Left}", "{Up}", "{Down}", "{Home}{Left}", "{Home}{Home}{Up}", "{End}", "{Ctrl-Home}{Ctrl-Home}", "{Alt-F3}",
        "{Alt-F4}", "{Alt-F4}", "{F6}", "{F8}", "\"Q\"", "\"ab \"", "{Enter}", "{Del}", "{Bksp}", "{Tab}", "{Shift-F6}", "{Alt-F6}", "{Ctrl-z}", "{Esc}",
        "{Shift-F8}\"q\"\"2\"", "{Shift-F8}\"q\"", "{Shift-F8}\"16\"\"2\"{Enter}{F7}", "{Shift-F8}\"13\"\"4\"{F7}", "{Ctrl-F8}\"1\"\"5\"",
        "{Ctrl-F8}\"2\"\"8\"", "{Ctrl-F8}\"4\"{Down}{Enter}", "{Ctrl-F4}\"1\"\"1\"", "{Ctrl-F4}\"1\"\"2\"", "{Enter}", "{Shift-F3}\"1\"",
        "{Del}\"y\"", "{Ctrl-Home}", "{Shift-Tab}", "{F4}", "{Home}{Home}{Home}{Up}", "{Ctrl-End}", "{Shift-F8}\"y\"",
    ];
    let mut r = Rng(seed);
    let mut bad = vec![];
    for k in 0..n {
        let on62 = r.below(4) == 0;
        let start = fixture(r.below(2) == 0);
        let len = 8 + r.below(30);
        let script: String = (0..len).map(|_| KEYS[r.below(KEYS.len())]).collect();
        if let Err(e) = clean_after_every_key(on62, &start, &script) {
            bad.push(format!("#{k} 62 {on62}: {script}: {e}"));
        }
    }
    bad
}

#[test]
fn random_keys_never_put_anything_among_the_start_codes() {
    let bad = fuzz(600, 0x2010_4a);
    assert!(bad.is_empty(), "{} of 600:\n{}", bad.len(), bad.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
}

/// The same with 12,000 scripts (cargo test --release -- --ignored).
#[test]
#[ignore]
fn random_keys_never_put_anything_among_the_start_codes_full() {
    let bad = fuzz(12_000, 0x2010_4b);
    assert!(bad.is_empty(), "{} of 12000:\n{}", bad.len(), bad.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
}

// ------------------------- finding 5: Full justification ends at the edge

/// A proportional font whose widths grow with its size (WPU).
struct Prop;
impl crate::layout::Metrics for Prop {
    fn width(&self, _f: &crate::doc::FontSpec, s: u32, ch: char) -> i32 {
        let w = match ch {
            '.' | ',' => 50,
            ' ' => 67,
            'i' | 'l' | 't' | '1' | '-' => 55,
            'm' | 'W' | 'M' => 170,
            'A'..='Z' => 144,
            _ => 100,
        };
        w * s as i32 / 1200
    }
}

/// A random Full justified text: words of every length, soft hyphens in
/// some, hyphenation on or off, font changes (proportional only), in a
/// paragraph, a table cell or a newspaper column.
fn full_doc(r: &mut Rng, prop: bool) -> Document {
    let mut d = Document::new();
    d.init.justify = if r.below(8) == 0 { crate::doc::Justify::FullAll } else { crate::doc::Justify::Full };
    let mut els = vec![];
    if r.below(3) == 0 {
        els.push(El::Code(Code::Hyphenation(true)));
    }
    const WORDS: [&str; 16] = ["a", "of", "the", "thank", "well-known", "information", "Mississippi", "co", "operation", "x", "WWWM", "lit", "remarkable", "it", "consequently", "Maria"];
    for p in 0..1 + r.below(3) {
        if p > 0 {
            els.push(El::Code(Code::HRt));
        }
        for w in 0..10 + r.below(60) {
            if w > 0 {
                els.push(El::Ch(' '));
                if r.below(12) == 0 {
                    els.push(El::Ch(' '));
                }
            }
            if prop && r.below(15) == 0 {
                let size = [900, 1000, 1200, 1400, 1800][r.below(5)];
                els.push(El::Code(Code::Font(crate::doc::FontSpec { name: "Times".into(), size_cpt: size })));
            }
            if r.below(20) == 0 {
                els.push(El::Code(Code::AttrOn(Attr::Bold)));
            }
            let word: Vec<char> = WORDS[r.below(WORDS.len())].chars().collect();
            let cut = (r.below(3) == 0 && word.len() > 3).then(|| 1 + r.below(word.len() - 2));
            for (k, ch) in word.iter().enumerate() {
                if Some(k) == cut {
                    els.push(El::Code(Code::SoftHyphen));
                }
                els.push(El::Ch(*ch));
            }
        }
    }
    d.els = match r.below(5) {
        0 => crate::tables::tblops::table_of(vec![vec![els, chars("b")]], 6500, Some(vec![[1500, 2400, 3300][r.below(3)], 2000])),
        1 => crate::tables::tblops::table_of(vec![vec![chars("a"), els]], 6500, None),
        2 => {
            let mut v = vec![El::Code(Code::ColDef { kind: crate::doc::ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)];
            v.extend(els);
            v.push(El::Code(Code::ColOff));
            v
        }
        _ => els,
    };
    d
}

/// Per line of the layout: its Full justified soft lines, as 2.0.9
/// justified them (`a66737f:src/page.rs`): the x of every character, and
/// whether 2.0.9 had a space go backwards there.
fn oracle_209(d: &Document, l: &crate::layout::Layout, m: &dyn crate::layout::Metrics) -> Vec<Option<(Vec<(usize, i32)>, bool, bool)>> {
    let mut font = d.init.font.clone();
    let mut scan = 0;
    let (compress, expand) = crate::fmt::FmtState::default().just_lim;
    let scaled = |a: crate::doc::AttrSet, b: u32| crate::fontsetup::scaled(a, b);
    l.lines
        .iter()
        .map(|line| {
            while scan < line.start {
                if let El::Code(Code::Font(f)) = &d.els[scan] {
                    font = f.clone();
                }
                scan += 1;
            }
            let all_lines = d.init.justify == crate::doc::Justify::FullAll && matches!(line.term, crate::layout::LineEnd::Hard | crate::layout::LineEnd::HardPage | crate::layout::LineEnd::Eof);
            let soft = line.term == crate::layout::LineEnd::Soft || all_lines;
            let ln = line.cells.iter().rposition(|c| c.ch != ' ')?;
            let last = &line.cells[ln];
            // (the last character in its own font: 2.0.9 took the font of
            // the line start, and a line whose last word is in another font
            // ended off the edge; the one change made to its arithmetic)
            let lf = d.els[line.start..last.el.min(line.end)].iter().rev().find_map(|e| if let El::Code(Code::Font(f)) = e { Some(f) } else { None }).unwrap_or(&font);
            // (and the hyphen of hyphenation behind the word's last letter,
            // not in front of it: the other change)
            let hyphen = line.hyph && last.ch == '-' && ln + 1 == line.cells.len();
            let letter = line.cells[..ln].last().filter(|c| hyphen && c.el == last.el && matches!(d.els.get(c.el), Some(El::Ch(_))));
            let x_last = match letter {
                Some(c) => line.paper_x(c.el) + m.width(lf, scaled(c.attrs, lf.size_cpt), c.ch),
                None => line.paper_x(last.el),
            };
            let end = x_last + m.width(lf, scaled(last.attrs, lf.size_cpt), last.ch);
            let spaces = line.cells[..ln].iter().filter(|c| c.ch == ' ').count();
            let rm = line.right;
            let mut extra = 0f64;
            // (round 2.0.14: a line whose spaces would pass a limit of
            // [Just Lim] prints as real 5.1 does, the rest between the
            // letters; 2.0.9 left it short or shrank the spaces further.
            // Such a line is not held to the places 2.0.9 printed at:
            // r214xr_tests.  It is still held to the two properties, no
            // negative advance and nothing past the edge.  The limits are
            // those in force, the standard ones: the documents here have
            // no [Just Lim])
            let mut at_limit = false;
            if spaces > 0 && (end > rm || soft && end < rm) {
                extra = (rm - end) as f64 / spaces as f64;
                let sw = m.width(&font, font.size_cpt, ' ') as f64;
                at_limit = extra < -sw * (100.0 - compress.min(100) as f64) / 100.0;
                if expand > 100 && !all_lines && extra > 0.0 {
                    at_limit = extra > sw * (expand as f64 - 100.0) / 100.0;
                    extra = extra.min(sw * (expand as f64 - 100.0) / 100.0);
                }
            }
            // (the spaces as they print, each in its own font)
            let mut f = font.clone();
            let mut narrowest = i32::MAX;
            let mut ci = 0;
            for k in line.start..line.end {
                match &d.els[k] {
                    El::Code(Code::Font(x)) => f = x.clone(),
                    El::Ch(' ') => {
                        while ci < line.cells.len() && line.cells[ci].el < k {
                            ci += 1;
                        }
                        if let Some(c) = line.cells.get(ci).filter(|c| c.el == k) {
                            narrowest = narrowest.min(m.width(&f, scaled(c.attrs, f.size_cpt), ' '));
                        }
                    }
                    _ => {}
                }
            }
            let backwards = extra < -(narrowest as f64);
            let mut acc = 0f64;
            let xs = line
                .cells
                .iter()
                .map(|c| {
                    let x = line.caret_of(c.el).1 + crate::page::rnd(acc) as i32;
                    if c.ch == ' ' && extra != 0.0 {
                        acc += extra;
                    }
                    (c.el, x)
                })
                .collect();
            soft.then_some((xs, backwards, at_limit))
        })
        .collect()
}

/// Runs over `n` random layouts: every Full justified soft line ends at
/// its right edge (never past it by more than rounding) unless 2.0.9 had to
/// move text back over text there; every character prints where 2.0.9
/// printed it; no advance is negative but where 2.0.9 had one (as 2.0.9
/// prints such a line, review 6A).  (layouts, lines checked, lines
/// 2.0.9 printed over themselves, faults).
fn full_battery(n: usize, seed: u64) -> (usize, usize, usize, Vec<String>) {
    let mut r = Rng(seed);
    let (mut lines, mut back) = (0, 0);
    let mut bad = vec![];
    for k in 0..n {
        let prop = r.below(2) == 0;
        let m: &dyn crate::layout::Metrics = if prop { &Prop } else { &crate::layout::MonoMetrics };
        let d = full_doc(&mut r, prop);
        let l = crate::layout::layout(&d, m);
        let pages = crate::page::build_pages(&d, &l, m);
        // where every element printed, and the right end of each line
        let mut at: std::collections::HashMap<usize, i32> = Default::default();
        let mut ends: std::collections::HashMap<usize, i32> = Default::default();
        let mut neg: std::collections::HashSet<Option<usize>> = Default::default();
        for p in &pages {
            for run in &p.runs {
                let mut x = run.x;
                let mut li = None;
                for (j, ch) in run.text.iter().enumerate() {
                    let el = run.els.get(j).copied().unwrap_or(crate::page::NO_EL);
                    if el != crate::page::NO_EL {
                        at.insert(el as usize, x);
                        li = Some(l.line_of(el as usize));
                    }
                    if run.adv[j] < 0 {
                        neg.insert(li);
                    }
                    if *ch != ' ' {
                        if let Some(li) = li {
                            let w = m.width(&crate::doc::FontSpec { name: run.font.clone(), size_cpt: run.size_cpt }, run.size_cpt, *ch);
                            let e = ends.entry(li).or_insert(i32::MIN);
                            *e = (*e).max(x + w);
                        }
                    }
                    x += run.adv[j];
                }
            }
        }
        for (li, o) in oracle_209(&d, &l, m).into_iter().enumerate() {
            let Some((xs, backwards, at_limit)) = o else { continue };
            lines += 1;
            if neg.contains(&Some(li)) && !backwards {
                bad.push(format!("#{k}: negative advance in line {li}, 2.0.9 had none"));
            }
            if backwards {
                back += 1;
                continue;
            }
            let line = &l.lines[li];
            if line.cells.iter().any(|c| c.ch == ' ') {
                if let Some(&e) = ends.get(&li) {
                    if e > line.right + 2 {
                        bad.push(format!("#{k} prop {prop} line {li}: ends at {e}, right edge {}: {}", line.right, prompt(&d.els[line.start..line.end])));
                    }
                }
            }
            for (el, x) in xs {
                if at_limit {
                    break;
                }
                if let Some(&got) = at.get(&el) {
                    if got != x {
                        bad.push(format!("#{k} prop {prop} line {li}: el {el} at {got}, 2.0.9 {x}: {}", prompt(&d.els[line.start..line.end])));
                        break;
                    }
                }
            }
        }
    }
    (n, lines, back, bad)
}

#[test]
fn full_justified_lines_end_at_the_edge_as_in_2_0_9() {
    let (n, lines, back, bad) = full_battery(40_000, 0x2010_45);
    eprintln!("{n} layouts, {lines} Full soft lines, {back} where 2.0.9 moved text back");
    assert!(bad.is_empty(), "{} faults, the first:\n{}", bad.len(), bad.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
    assert!(lines > 100_000, "{lines}");
}

/// The review's line: "thank of well-known a-" in a cell, mono, ends at
/// the cell's right edge.
#[test]
fn a_line_ending_in_a_soft_hyphen_ends_at_the_edge() {
    let mut cell = chars("thank of well-known a");
    cell.push(El::Code(Code::SoftHyphen));
    cell.extend(chars("bcdefgh and more text here to wrap"));
    let mut d = Document::new();
    d.init.justify = crate::doc::Justify::Full;
    d.els = crate::tables::tblops::table_of(vec![vec![cell, chars("x")]], 6500, Some(vec![2700, 2000]));
    let m = crate::layout::MonoMetrics;
    let l = crate::layout::layout(&d, &m);
    for p in crate::page::build_pages(&d, &l, &m) {
        for run in &p.runs {
            if run.text.last() == Some(&'-') && !run.els.is_empty() {
                let end = run.x + run.adv.iter().sum::<i32>();
                let right = l.lines[l.line_of(run.els[0] as usize)].right;
                assert!(end <= right + 1, "{:?} ends at {end}, edge {right}", run.text);
            }
        }
    }
}

// ------------------------------------- findings 3, 4, 7: Advance

const IN: i32 = 1200;

fn adv(a: crate::fmt::Adv, v: i32) -> El {
    El::Code(Code::Fmt(crate::fmt::Fmt::Adv(a, v)))
}

fn hrt() -> El {
    El::Code(Code::HRt)
}

fn hf(which: u8, els: Vec<El>) -> El {
    El::Code(Code::HeadFoot { which, occ: Occurrence::Every, els })
}

fn lines_of(pre: &str, n: usize) -> Vec<El> {
    (1..=n).flat_map(|k| [chars(&format!("{pre}{k:02}")), vec![hrt()]].concat()).collect()
}

fn doc_of(els: Vec<El>) -> Document {
    let mut d = Document::new();
    d.els = els;
    d
}

/// Where the first run that starts with `w` prints: page and the top of
/// its line (baseline back to the top of a 12pt line).
fn printed(pages: &[crate::page::Page], w: &str) -> Option<(u32, i32)> {
    let base = IN / 6 * 4 / 5;
    pages.iter().find_map(|p| {
        p.runs.iter().find(|r| r.text.iter().collect::<String>().starts_with(w)).map(|r| (p.number, r.y - base))
    })
}

fn print(d: &Document) -> (crate::layout::Layout, Vec<crate::page::Page>) {
    let l = crate::layout::layout(d, &crate::layout::MonoMetrics);
    let p = crate::page::build_pages(d, &l, &crate::layout::MonoMetrics);
    (l, p)
}

/// Finding 3, as real 5.1 (runs x4f0966 … x4hd867, x4pfoot5, x4phead3): a
/// header or footer may reach down to the text area less one line from the
/// top margin; one higher is refused on leaving its editor with "ERROR: Too
/// much text" (the editor stays open); one read from a file is laid out
/// without its advances.  A footer's `[AdvToLn:5"]` prints at 5", the page
/// keeping the footer's height free; a header's at 3", the text below.
#[test]
fn advance_in_headers_and_footers_as_5_1() {
    use crate::fmt::Adv::{Down, ToLine};
    let m = crate::layout::MonoMetrics;
    let d = Document::new();
    let high = |els: Vec<El>| crate::layout::hf_too_high(&d, &els, &m);
    assert!(!high([vec![adv(Down, 866 * IN / 100)], chars("h")].concat()));
    assert!(high([vec![adv(Down, 867 * IN / 100)], chars("h")].concat()));
    assert!(!high([vec![adv(ToLine, 966 * IN / 100)], chars("f")].concat()));
    assert!(high([vec![adv(ToLine, 967 * IN / 100)], chars("f")].concat()));
    let mut d2 = Document::new();
    d2.init.bottom = 2 * IN;
    assert!(!crate::layout::hf_too_high(&d2, &[adv(ToLine, 866 * IN / 100), El::Ch('f')], &m));
    assert!(crate::layout::hf_too_high(&d2, &[adv(ToLine, 867 * IN / 100), El::Ch('f')], &m));
    // the keys of the review: refused, still in the footer editor
    let mut wp = wp51();
    keys(&mut wp, r#"{Shift-F8}"2412"{Shift-F8}"41""3""10.5"{Enter}{F7}"foot"{F7}"#);
    assert!(screen(&wp).contains("ERROR: Too much text"), "{}", screen(&wp));
    assert!(wp.in_sub_editor());
    // (a footer that fits is taken)
    let mut wp = wp51();
    keys(&mut wp, r#"{Shift-F8}"2412"{Shift-F8}"41""3""5"{Enter}{F7}"foot"{F7}{F7}"#);
    assert!(!wp.in_sub_editor());
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { .. }))));
    // from a file: 60 lines on 2 pages, not one a page; the footer on the paper
    let d = doc_of([vec![hf(2, [vec![adv(ToLine, 21 * IN / 2)], chars("foot")].concat())], lines_of("l", 60)].concat());
    let (l, p) = print(&d);
    assert!(l.pages <= 2, "{}", l.pages);
    for pg in &p {
        assert!(pg.runs.iter().all(|r| r.y > 0 && r.y < 11 * IN));
    }
    // a footer [AdvToLn:5"]: at 5", 28 lines on page 1 (x4pfoot5)
    let d = doc_of([vec![hf(2, [vec![adv(ToLine, 5 * IN)], chars("foot")].concat())], lines_of("l", 41)].concat());
    let (_, p) = print(&d);
    assert_eq!(printed(&p, "foot"), Some((1, 5 * IN)));
    assert_eq!(printed(&p, "l28").map(|x| x.0), Some(1));
    assert_eq!(printed(&p, "l29").map(|x| x.0), Some(2));
    // a header [AdvToLn:3"]head: at 3", the text below it (x4phead3; the
    // room between header and text is as before this round)
    let d = doc_of([vec![hf(0, [vec![adv(ToLine, 3 * IN)], chars("head")].concat())], lines_of("l", 3)].concat());
    let (_, p) = print(&d);
    assert_eq!(printed(&p, "head"), Some((1, 3 * IN)));
    let (pg, y) = printed(&p, "l01").unwrap();
    assert!(pg == 1 && y > 3 * IN && y <= 3 * IN + 2 * IN / 6, "{y}");
}

/// Finding 7, as real 5.1 prints it (x4advtop, x4advhdr): lines advanced
/// above the top margin print at the top margin, over each other; a
/// header's `[AdvUp:1"]h3` prints over h1.
#[test]
fn advance_above_the_top_margin_as_5_1() {
    use crate::fmt::Adv::{ToLine, Up};
    let d = doc_of([vec![adv(ToLine, IN / 5)], chars("L1"), vec![hrt(), adv(ToLine, IN / 5)], chars("L2"), vec![hrt(), adv(ToLine, IN / 5)], chars("L3"), vec![hrt()], chars("L4")].concat());
    let (_, p) = print(&d);
    for w in ["L1", "L2", "L3"] {
        assert_eq!(printed(&p, w), Some((1, IN)), "{w}");
    }
    assert_eq!(printed(&p, "L4"), Some((1, IN + IN / 6)));
    let d = doc_of([vec![hf(0, [chars("h1"), vec![hrt()], chars("h2"), vec![hrt(), adv(Up, IN)], chars("h3")].concat())], chars("body")].concat());
    let (_, p) = print(&d);
    assert_eq!(printed(&p, "h1"), Some((1, IN)));
    assert_eq!(printed(&p, "h2"), Some((1, IN + IN / 6)));
    assert_eq!(printed(&p, "h3"), Some((1, IN)));
}

/// Finding 4, as real 5.1 prints it (x4tbdn2, x4tbln5, x4colnews,
/// x4colpar): an advance in a table cell moves that cell's text and makes
/// the row higher, the cell beside it unchanged; to a line: that place on
/// the page; in newspaper and parallel columns from where the column is.
#[test]
fn advance_in_cells_and_columns_as_5_1() {
    use crate::fmt::Adv::{Down, ToLine};
    let line = IN / 6;
    for (a, want) in [(adv(Down, 2 * IN), None), (adv(ToLine, 5 * IN), Some(5 * IN))] {
        let mut els = chars("top");
        els.push(hrt());
        els.extend(crate::tables::tblops::table_of(vec![vec![[vec![a.clone()], chars("a1")].concat(), chars("b1")], vec![chars("a2"), chars("b2")]], 6500, None));
        els.extend(chars("after"));
        let d = doc_of(els);
        let (_, p) = print(&d);
        let (_, a1) = printed(&p, "a1").unwrap();
        let (_, b1) = printed(&p, "b1").unwrap();
        let (_, a2) = printed(&p, "a2").unwrap();
        let (_, b2) = printed(&p, "b2").unwrap();
        let (_, after) = printed(&p, "after").unwrap();
        assert_eq!(a1, want.unwrap_or(b1 + 2 * IN), "a1, b1 at {b1}");
        // (the next row as far below a1 as it would be below b1)
        assert_eq!(a2, b2);
        assert!(a2 > a1 + line && a2 < a1 + 3 * line, "a1 {a1} a2 {a2}");
        assert!(after > a2, "{after}");
    }
    // newspaper and parallel columns
    for kind in [crate::doc::ColKind::Newspaper, crate::doc::ColKind::Parallel] {
        let mut els = vec![El::Code(Code::ColDef { kind, cols: vec![(1200, 4800), (5400, 9000)] }), El::Code(Code::ColOn)];
        els.extend(chars("c1"));
        els.extend([hrt(), adv(Down, 2 * IN)]);
        els.extend(chars("c1b"));
        els.extend([El::Code(Code::HPg), adv(Down, 2 * IN)]);
        els.extend(chars("c2 down"));
        els.extend([hrt()]);
        els.extend(chars("c2b"));
        els.push(El::Code(Code::ColOff));
        let d = doc_of(els);
        let (_, p) = print(&d);
        let (_, c1) = printed(&p, "c1").unwrap();
        assert_eq!(c1, IN, "{kind:?}");
        assert_eq!(printed(&p, "c1b").map(|x| x.1), Some(IN + line + 2 * IN), "{kind:?}");
        assert_eq!(printed(&p, "c2 down").map(|x| x.1), Some(IN + 2 * IN), "{kind:?}");
        assert_eq!(printed(&p, "c2b").map(|x| x.1), Some(IN + 2 * IN + line), "{kind:?}");
    }
}

// ---------------------- finding 6: tabs under Full justification

/// Real 5.1 (x4fjR, x4fjD, x4fjC, x4fjR2): a Full justified line that
/// wraps and holds a right, centre or decimal tab is stretched to the right
/// margin by the spaces behind its last tab only; the text before and the
/// aligned text keep their places.  (X6, review 5A: a line that took in
/// more text by counting all its spaces, as in 2.0.9, is squeezed as in
/// 2.0.9, over all its spaces; it ends at the margin either way.)
#[test]
fn full_justified_tab_lines_as_5_1() {
    use crate::doc::{TabKind, TabSet, TabStop};
    let mut stretched = 0;
    for kind in [TabKind::Right, TabKind::Center, TabKind::Decimal] {
        for tail in ["then a long text that goes on and on until it wraps at the end of the line and further", "then a internationalization and internationalization"] {
            let mut d = Document::new();
            d.init.justify = crate::doc::Justify::Full;
            d.init.tabs = TabSet { stops: vec![TabStop { pos: 2 * IN, kind, dot_leader: false }, TabStop { pos: 3 * IN, kind: TabKind::Left, dot_leader: false }], relative: true };
            let mut els = chars("ab cd");
            els.push(El::Code(Code::Tab));
            els.extend(chars("12.50"));
            els.push(El::Code(Code::Tab));
            els.extend(chars(tail));
            els.push(hrt());
            let d = doc_of_with(d, els);
            let (l, p) = print(&d);
            let first = &l.lines[0];
            assert_eq!(first.term, crate::layout::LineEnd::Soft);
            let mut xs: Vec<(char, i32, i32)> = vec![];
            for r in &p[0].runs {
                let mut x = r.x;
                for (j, ch) in r.text.iter().enumerate() {
                    if let Some(&el) = r.els.get(j).filter(|e| (**e as usize) < first.end) {
                        xs.push((*ch, x, first.caret_of(el as usize).1));
                    }
                    x += r.adv[j];
                }
            }
            let last = xs.iter().rev().find(|c| c.0 != ' ').unwrap();
            assert_eq!(last.1 + 120, 9000, "{kind:?}: {xs:?}");
            let lay_end = first.cells.iter().rev().find(|c| c.ch != ' ').map(|c| first.caret_of(c.el).1 + 120).unwrap();
            if lay_end <= 9000 {
                // stretched: by the spaces behind the last tab only
                stretched += 1;
                let tab2 = first.tab_kinds.iter().map(|t| t.0).max().unwrap();
                for &(_, x, laid) in &xs {
                    if laid < first.caret_of(tab2 + 1).1 {
                        assert_eq!(x, laid, "{kind:?}: {xs:?}");
                    }
                }
                assert_eq!(xs[3].1 - xs[2].1, 120, "{kind:?}");
            } else {
                // squeezed as in 2.0.9: nothing moves to the right
                assert!(xs.iter().all(|c| c.1 <= c.2), "{kind:?}: {xs:?}");
            }
        }
    }
    assert!(stretched >= 3, "{stretched}");
}

fn doc_of_with(mut d: Document, els: Vec<El>) -> Document {
    d.els = els;
    d
}

/// Finding 6, side effect: on a wrapped flush right line the status line
/// Pos agrees with the screen column again (the paper keeps the place
/// without the line's last spaces).
#[test]
fn pos_agrees_with_the_column_on_a_wrapped_flush_right_line() {
    let mut wp = wp51();
    keys(&mut wp, r#"{F4}"Indented paragraph that is long "{Alt-F6}"X enough to wrap around the margin of the page and more""#);
    let e = wp.ed();
    e.ensure_layout();
    let x = e.doc.els.iter().position(|el| *el == El::Ch('X')).unwrap();
    e.cursor = x + 1;
    let (_, _, pos) = e.status_pos();
    let col = e.caret_col();
    assert_eq!(pos, col * 120, "Pos {pos}, column {col}");
}

// ------------------------------------------- finding 8: Center twice

#[test]
fn center_after_arrows_and_with_reveal_codes_as_5_1() {
    for (script, want) in [
        // (x4ctrA … x4ctrD)
        (r#"{Shift-F6}"mid"{Home}{Left}{Right}{Left}{Shift-F6}"Q""#, "[Center]Qmid"),
        (r#""one"{Enter}{Shift-F6}"mid"{Home}{Home}{Up}{Down}{Shift-F6}"Q""#, "one[HRt][Center]Qmid"),
        (r#"{Alt-F3}{Shift-F6}"mid"{Home}{Left}{Shift-F6}"Q""#, "[Center]Qmid"),
        (r#"{Shift-F6}"mid"{Home}{Left}{Shift-F6}"Q""#, "[Center]Qmid"),
        // (measured in the round before: x2kd)
        (r#"{Shift-F6}"mid"{Left}{Left}{Left}{Shift-F6}"#, "[Dot Center]mid"),
        (r#"{Shift-F6}{Shift-F6}"Chapter""#, "[Dot Center]Chapter"),
    ] {
        let mut wp = wp51();
        keys(&mut wp, script);
        assert_eq!(prompt(&wp.ed_ref().doc.els), want, "{script}");
    }
}

// ------------------------------------------ finding 9: table size

/// Real 5.1 (x4tb33, x4tbsz, x4tbrows, x4tbszr): 32 columns and 32765 rows
/// at most, at creation and in Table Edit, Size: "ERROR: Too many
/// columns" / "ERROR: Too many rows", nothing made or changed.
#[test]
fn table_size_is_limited_as_in_5_1() {
    let mut wp = wp51();
    keys(&mut wp, r#"{Alt-F7}"21""33"{Enter}"#);
    assert!(screen(&wp).contains("ERROR: Too many columns"), "{}", screen(&wp));
    assert!(!wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::TblDef { .. }))));
    let mut wp = wp51();
    keys(&mut wp, r#"{Alt-F7}"21""2"{Enter}"32766"{Enter}"#);
    assert!(screen(&wp).contains("ERROR: Too many rows"), "{}", screen(&wp));
    assert!(!wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::TblDef { .. }))));
    // Size, Columns 2000: refused, the table as it was
    let mut wp = wp51();
    keys(&mut wp, r#"{Alt-F7}"21""2"{Enter}"2"{Enter}{F7}"a1"{Alt-F7}"12""2000"{Enter}"#);
    assert!(screen(&wp).contains("ERROR: Too many columns"), "{}", screen(&wp));
    let cols = |wp: &Wp| wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::TblDef { cols }) = e { Some(cols.len()) } else { None });
    assert_eq!(cols(&wp), Some(2));
    keys(&mut wp, r#"{F7}{Alt-F7}"12""32"{Enter}{F7}"#);
    assert_eq!(cols(&wp), Some(32));
    keys(&mut wp, r#"{Alt-F7}{Ins}"2""1"{Enter}{F7}"#);
    assert_eq!(cols(&wp), Some(32));
    // a file with more columns loads and is laid out
    let mut d = Document::new();
    d.els = crate::tables::tblops::table_of(vec![(0..200).map(|k| chars(&format!("{k}"))).collect(); 3], 6500, None);
    let back = round_trip(&d, "bsw");
    let l = crate::layout::layout(&back, &crate::layout::MonoMetrics);
    assert!(l.pages >= 1);
}
