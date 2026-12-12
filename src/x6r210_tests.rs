//! Round 2.0.10, fixes after the fifth review (X6): the layout and print
//! oracle against 2.0.9 (`x6r210_oracle.rs`, reference digests written by
//! the 2.0.9 tree in `x6r210_oracle.txt`), Advance kept on the paper, one
//! squeeze rule for Full justification, the cursor at a centred line, the
//! header/footer that is too high.

#[path = "x6r210_oracle.rs"]
pub mod oracle;

use crate::doc::{Code, Document, El};

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

fn env(n: &str, d: u64) -> u64 {
    std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}

/// The reference digests, one line per document (seed = line number).
const REFERENCE: &str = include_str!("x6r210_oracle.txt");

/// Differences against the reference, per category: line breaks and
/// pages (`b`), screen cells (`c`), printed places (`x`), headers,
/// footers, notes and rules (`n`): (count, first seeds); the ordinary
/// documents; the lines held to a condition (b, d) and those failing it.
fn oracle_run(from: usize, to: usize) -> ([usize; 4], [Vec<u64>; 4], usize, [usize; 2], Vec<String>) {
    let want: Vec<&str> = REFERENCE.lines().collect();
    let to = to.min(want.len());
    let threads = 8usize;
    type Res = (Vec<(u64, [bool; 4])>, [usize; 2], Vec<String>);
    let results: Vec<Res> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                let want = &want;
                s.spawn(move || {
                    let mut out = vec![];
                    let mut held = [0; 2];
                    let mut faults = vec![];
                    let mut seed = from + t;
                    while seed < to {
                        let (d, f, h) = oracle::compare(seed as u64, want[seed]);
                        if d.iter().any(|x| *x) {
                            out.push((seed as u64, d));
                        }
                        held[0] += h[0];
                        held[1] += h[1];
                        faults.extend(f);
                        seed += threads;
                    }
                    (out, held, faults)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all: Vec<(u64, [bool; 4])> = vec![];
    let mut held = [0; 2];
    let mut faults = vec![];
    for (a, h, f) in results {
        all.extend(a);
        held[0] += h[0];
        held[1] += h[1];
        faults.extend(f);
    }
    all.sort();
    faults.sort();
    let mut n = [0; 4];
    let mut first: [Vec<u64>; 4] = Default::default();
    for (seed, d) in &all {
        for k in 0..4 {
            if d[k] {
                n[k] += 1;
                if first[k].len() < 8 {
                    first[k].push(*seed);
                }
            }
        }
    }
    let ordinary = want[from.min(want.len())..to].iter().map(|w| w.split(' ').filter(|p| *p != "-").count()).sum();
    (n, first, ordinary, held, faults)
}

/// THE ORACLE: random ordinary documents are laid out and printed as
/// 2.0.9 did, each monospaced and proportional in the 5.1 interface and
/// every eighth in the 6.2 interface too: every line break, page, line
/// top and height, screen cell, printed place of every character, where
/// the lines of headers, footers and notes start on the page and how they
/// print.  Left out of the print digest and held to a condition line by
/// line instead (`oracle::checked`, `oracle::compare`): (b) a Full line
/// with a hyphen (of hyphenation or a soft one) at its end or a font
/// change in front of its last character ends at its right edge (within 2
/// units), nearer to it than 2.0.9 on the same side, or where 2.0.9 ended
/// it; (d) a justified line with a right, centre or decimal tab ends so,
/// or has everything up to its last such tab where the layout put it and
/// ends no farther past its edge than 2.0.9's.  Left out of the screen and
/// print digests: (c) a continuation line under Center or Right
/// justification.  Every other line, overprinting spaces of a line that
/// took in more than fits included, as 2.0.9.  The reference,
/// `x6r210_oracle.txt`, is made by
/// `oracle::reference_line` in the 2.0.9 tree (a66737f with this module
/// and its `x6_write_reference` test), seeds 0..24000.
#[test]
fn layout_and_print_as_2_0_9() {
    setup();
    if crate::hyph::prompt_mode() > 1 {
        crate::hyph::PROMPT.store(1, std::sync::atomic::Ordering::Relaxed);
    }
    let (n, first, ordinary, held, faults) = oracle_run(0, usize::MAX);
    eprintln!("oracle: {ordinary} layouts of ordinary documents; differ: breaks/pages {}, screen {}, print {}, nested/rules {}; first {first:?}; lines held to (b) {} and (d) {}, failing {}", n[0], n[1], n[2], n[3], held[0], held[1], faults.len());
    assert!(ordinary >= 40_000);
    // (what differs, for a machine where it does: the lines of the first
    // such document)
    if let Some(seed) = first.iter().flatten().min() {
        for (pi, g) in oracle::parts(*seed).iter().enumerate() {
            eprintln!("D {seed} part {pi} {}", oracle::line_of(g));
            for (k, l) in g.lines.iter().enumerate() {
                eprintln!("{k} {}", oracle::show_line(l));
            }
        }
    }
    assert_eq!(n, [0; 4], "first: {first:?}");
    assert!(faults.is_empty(), "{}", faults.iter().take(6).cloned().collect::<Vec<_>>().join("\n"));
}

/// (Scratch) the lines of the documents in X6_DETAIL (seeds) to X6_OUT.
#[test]
#[ignore]
fn x6_detail() {
    setup();
    crate::dlg::set(false);
    let out = std::env::var("X6_OUT").unwrap();
    let seeds: Vec<u64> = std::env::var("X6_DETAIL").unwrap_or_default().split(',').filter_map(|s| s.trim().parse().ok()).collect();
    let mut det = String::new();
    let part: usize = env("X6_PART", 1) as usize;
    for seed in seeds {
        let Some(g) = oracle::parts(seed).into_iter().nth(part) else { continue };
        det += &format!("D {seed} {}\n", oracle::line_of(&g));
        for (k, l) in g.lines.iter().enumerate() {
            det += &format!("{k} {}\n", oracle::show_line(l));
        }
        for r in &g.nested {
            det += &format!("N {r}\n");
        }
    }
    std::fs::write(format!("{out}.detail"), det).unwrap();
}

/// (Scratch) the faults of the Advance documents X6_DETAIL, the codes.
#[test]
#[ignore]
fn x6_adv_detail() {
    setup();
    crate::dlg::set(false);
    for seed in std::env::var("X6_DETAIL").unwrap_or_default().split(',').filter_map(|s| s.trim().parse::<u64>().ok()) {
        let (d, _) = adv_doc(seed);
        let f = adv_faults(&d, oracle::metrics(seed));
        eprintln!("== seed {seed}: bottom {} {:#?}", d.init.bottom, &f[..f.len().min(4)]);
        let m = oracle::metrics(seed);
        let l = crate::layout::layout(&d, m);
        for (li, line) in l.lines.iter().enumerate() {
            if line.y + line.height > 13200 - d.init.bottom / 2 || line.y < 0 {
                let from = l.lines.get(li.saturating_sub(2)).map_or(line.start, |x| x.start);
                eprintln!("  line {li} p{} y{} h{} vrow {:?} col {:?}: {}", line.page, line.y, line.height, l.line_vrow.get(li), l.line_col.get(li), crate::ui::els_to_prompt(&d.els[from.min(d.els.len())..line.end.min(d.els.len())]));
            }
        }
        for e in &d.els {
            if let El::Code(Code::HeadFoot { which, els, .. }) = e {
                eprintln!("  hf {which}: {}", crate::ui::els_to_prompt(els));
            }
            if let El::Code(Code::Note { els, .. }) = e {
                if els.iter().any(|x| matches!(x, El::Code(Code::Fmt(crate::fmt::Fmt::Adv(..))))) {
                    eprintln!("  note: {}", crate::ui::els_to_prompt(els));
                }
            }
        }
    }
}

/// (Scratch) finding 7, what prints.
#[test]
#[ignore]
fn x6_just_recipe() {
    for l in oracle::just_recipe() {
        eprintln!("{l}");
    }
}

/// (Scratch) the oracle over X6_FROM..X6_TO with the differing seeds.
#[test]
#[ignore]
fn x6_oracle_part() {
    setup();
    let (n, first, ordinary, held, faults) = oracle_run(env("X6_FROM", 0) as usize, env("X6_TO", 100) as usize);
    eprintln!("oracle: {ordinary} layouts; differ: breaks/pages {}, screen {}, print {}, nested/rules {}; first {first:?}; held {held:?}; failing {}", n[0], n[1], n[2], n[3], faults.len());
    for f in faults.iter().take(10) {
        eprintln!("{f}");
    }
}

// ------------------------------------------------ the Advance battery

fn adv_code(r: &mut oracle::Rng) -> El {
    use crate::fmt::{Adv, Fmt};
    let (a, v) = match r.below(8) {
        0 | 1 => (Adv::Down, [240, 600, 1200, 2400, 6000, 14000][r.below(6)]),
        2 | 3 => (Adv::Up, [240, 600, 1200, 4800, 14000][r.below(5)]),
        _ => (Adv::ToLine, [0, 300, 1200, 2400, 3600, 6000, 9600, 11400, 11800, 12600, 20000][r.below(11)]),
    };
    El::Code(Code::Fmt(Fmt::Adv(a, v)))
}

/// Advance codes among `els` (and in the notes in them), about one in `every`.
fn sprinkle(r: &mut oracle::Rng, els: &mut Vec<El>, every: usize) -> usize {
    let mut n = 0;
    let mut k = 0;
    while k < els.len() {
        if let El::Code(Code::Note { els: inner, .. }) = &mut els[k] {
            if r.one_in(3) {
                n += sprinkle(r, inner, 4);
            }
        }
        let ok = k == 0 || matches!(els[k - 1], El::Ch(_) | El::Code(Code::HRt | Code::Cell | Code::ColOn | Code::HPg | Code::Tab));
        if ok && r.one_in(every) {
            els.insert(k, adv_code(r));
            n += 1;
            k += 1;
        }
        k += 1;
    }
    n
}

/// Document `seed` of the oracle with Advance codes in its body, cells,
/// columns, headers, footers and notes.
fn adv_doc(seed: u64) -> (Document, usize) {
    let mut d = oracle::doc(seed);
    let mut r = oracle::Rng(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
    r.next();
    let every = [15, 40, 120, 400][r.below(4)];
    let mut n = sprinkle(&mut r, &mut d.els, every);
    for e in d.els.iter_mut() {
        if let El::Code(Code::HeadFoot { els, .. }) = e {
            if r.one_in(2) {
                n += sprinkle(&mut r, els, 6);
                els.insert(0, adv_code(&mut r));
                n += 1;
            }
        }
    }
    if r.one_in(4) {
        let mut h = vec![adv_code(&mut r)];
        h.extend("advanced header or footer".chars().map(El::Ch));
        d.els.insert(0, El::Code(Code::HeadFoot { which: r.below(4) as u8, occ: crate::doc::Occurrence::Every, els: h }));
        n += 1;
    }
    if r.one_in(5) {
        d.init.bottom = [300, 600, 240][r.below(3)];
    }
    (d, n)
}

/// What is wrong with a document as laid out and printed: text above the
/// top or below the bottom of the paper, a page count print does not
/// keep, a line printed on another page than laid out or not at all.
fn adv_faults(d: &Document, m: &dyn crate::layout::Metrics) -> Vec<String> {
    let l = crate::layout::layout(d, m);
    let pages = crate::page::build_pages(d, &l, m);
    let mut bad = vec![];
    if pages.len() != l.pages as usize {
        bad.push(format!("{} pages laid out, {} printed", l.pages, pages.len()));
    }
    let mut at: std::collections::HashMap<u32, usize> = Default::default();
    for (pi, p) in pages.iter().enumerate() {
        for run in &p.runs {
            for (k, ch) in run.text.iter().enumerate() {
                let e = run.els.get(k).copied().unwrap_or(crate::page::NO_EL);
                if e != crate::page::NO_EL {
                    at.entry(e).or_insert(pi);
                }
                if *ch != ' ' && (run.y <= 0 || run.y > p.height) {
                    let what = if run.els.iter().all(|e| *e == crate::page::NO_EL) { "header, footer or note" } else { "text" };
                    bad.push(format!("page {} of {}: {what} {:?} at y {} on paper {} high", pi + 1, pages.len(), run.text.iter().take(20).collect::<String>(), run.y, p.height));
                    break;
                }
            }
        }
    }
    for (li, line) in l.lines.iter().enumerate() {
        let Some(c) = line.cells.iter().find(|c| c.ch != ' ' && matches!(d.els.get(c.el), Some(El::Ch(_)))) else { continue };
        match at.get(&(c.el as u32)) {
            Some(&pi) if pi as u32 + 1 == line.page => {}
            Some(&pi) => bad.push(format!("line {li} laid out on page {}, printed on {}", line.page, pi + 1)),
            None => bad.push(format!("line {li} not printed: {:?}", line.cells.iter().map(|c| c.ch).collect::<String>())),
        }
    }
    bad
}

/// (documents, Advance codes, faulty documents, the first faults).
fn adv_battery(from: u64, to: u64) -> (usize, usize, usize, Vec<String>) {
    let threads = 8u64;
    let res: Vec<(usize, usize, Vec<String>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    crate::dlg::set(false);
                    let (mut docs, mut codes) = (0, 0);
                    let mut bad = vec![];
                    let mut seed = from + t;
                    while seed < to {
                        let (d, n) = adv_doc(seed);
                        docs += 1;
                        codes += n;
                        let f = adv_faults(&d, oracle::metrics(seed));
                        if !f.is_empty() {
                            bad.push(format!("seed {seed}: {} faults, first {}", f.len(), f[0]));
                        }
                        seed += threads;
                    }
                    (docs, codes, bad)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let docs = res.iter().map(|r| r.0).sum();
    let codes = res.iter().map(|r| r.1).sum();
    let mut bad: Vec<String> = res.into_iter().flat_map(|r| r.2).collect();
    bad.sort();
    (docs, codes, bad.len(), bad)
}

/// Findings 1 and 2: Advance codes everywhere in 20,000 random documents
/// never put text off the paper, every page laid out is printed, every
/// line prints on its page.  (Without the codes they are the oracle's
/// documents: `layout_and_print_as_2_0_9`.)
#[test]
fn advance_keeps_text_on_the_paper() {
    setup();
    let (docs, codes, n, bad) = adv_battery(0, env("X6_ADV", 20_000));
    eprintln!("advance battery: {docs} documents, {codes} Advance codes, {n} with faults");
    assert_eq!(n, 0, "the first: {:#?}", &bad[..bad.len().min(12)]);
}

// ------------------------- finding 8: the cursor at a centred line

/// Scripts of typing, Enter, Center, Flush Right, arrows, Home, Reveal
/// Codes, and what the 2.0.9 program (`bsw51.exe` 2.0.9, `--keys` and
/// `--dump`) made of each: its codes and where its cursor stood.
const CENTER_REF: &str = include_str!("x6r210_center.txt");

/// The script in its keys (a quoted text is one).
fn tokens(script: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut in_q = false;
    for ch in script.chars() {
        cur.push(ch);
        match ch {
            '"' if !in_q => in_q = true,
            '"' => {
                in_q = false;
                out.push(std::mem::take(&mut cur));
            }
            '}' if !in_q => out.push(std::mem::take(&mut cur)),
            _ => {}
        }
    }
    out
}

/// The cursor stands right behind (or, Reveal Codes on, right in front
/// of) a centre or flush right code: a Center or Flush Right key pressed
/// there is "pressed twice", which is not 2.0.9's.
fn at_own_code(wp: &crate::ui::Wp) -> bool {
    let e = wp.ed_ref();
    let is = |k: Option<&El>| matches!(k, Some(El::Code(Code::Center | Code::CenterDot | Code::FlushRight | Code::FlushRightDot)));
    is(e.cursor.checked_sub(1).and_then(|k| e.doc.els.get(k))) || e.reveal && is(e.doc.els.get(e.cursor))
}

/// Finding 8: Left, Right and typing at a line that starts with `[Center]`
/// or `[Flsh Rgt]` are as in 2.0.9: the codes and the cursor after every
/// recorded script are 2.0.9's, apart from scripts that press Center or
/// Flush Right at such a code (what the key does there follows 5.1).
#[test]
fn cursor_at_a_centred_line_as_2_0_9() {
    setup();
    let scratch = std::env::temp_dir().join(format!("x6_center_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&scratch);
    let (mut same, mut skipped) = (0, 0);
    let mut bad = vec![];
    for line in CENTER_REF.lines() {
        let mut f = line.split('\t');
        let (Some(script), Some(codes), Some(cursor)) = (f.next(), f.next(), f.next()) else { continue };
        crate::dlg::set(false);
        let mut wp = crate::ui::Wp::new(80, 25);
        wp.settings.interface = "51".into();
        wp.cwd = scratch.clone();
        let mut own = false;
        for t in tokens(script) {
            if (t == "{Shift-F6}" || t == "{Alt-F6}") && at_own_code(&wp) {
                own = true;
                break;
            }
            for k in crate::script_keys(&t) {
                let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
                wp.draw(&mut g);
                crate::dispatch_key(&mut wp, k);
                crate::pump(&mut wp);
                wp.after_edit();
            }
        }
        if own {
            skipped += 1;
            continue;
        }
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let got_codes = crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
        let got_cursor = g.cursor.map(|(c, r)| format!("cursor col {c} row {r}")).unwrap_or_default();
        if got_codes == codes && got_cursor == cursor {
            same += 1;
        } else {
            bad.push(format!("{script}\n  2.0.9: {codes} / {cursor}\n  now:   {got_codes} / {got_cursor}"));
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    eprintln!("center scripts: {same} as 2.0.9, {skipped} press Center or Flush Right at its code, {} differ", bad.len());
    assert!(bad.is_empty(), "{}", bad.iter().take(6).cloned().collect::<Vec<_>>().join("\n"));
    assert!(same >= 200, "{same}");
}

// ------------------------------------------- key recipes of the review

fn wp51() -> crate::ui::Wp {
    setup();
    crate::dlg::set(false);
    crate::ui::Wp::new(80, 25)
}

/// Plays a key script as `--keys` does (mouse clicks too).
fn keys(wp: &mut crate::ui::Wp, script: &str) {
    for a in crate::parse_script(script) {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        match a {
            crate::Act::Key(k) => crate::dispatch_key(wp, k),
            crate::Act::Mouse(kind, c, r) => wp.mouse(kind, c, r),
        }
        crate::pump(wp);
        wp.after_edit();
    }
}

fn screen(wp: &crate::ui::Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
}

const LONG: &str = "The quick brown fox jumps over the lazy dog and then goes on to write a long paragraph about nothing in particular, which takes a while. Maria reads it twice and finds that it says the same thing in many words, over and over again, until the page is full. Then she writes a letter to the department about the organization of the paragraph and its responsibility to the reader.";

/// Review finding 1: an Advance in a table cell no longer puts the cell's
/// text off the paper; the row goes to the next page as in 5.1 (measured:
/// run x6celladv, the row with the advanced cell starts page 2), and what
/// is laid out is printed where it is laid out.
#[test]
fn advance_in_a_cell_stays_on_the_paper() {
    let mut wp = wp51();
    keys(&mut wp, &format!(r#""top"{{Enter}}{{Alt-F7}}"21""2"{{Enter}}"2"{{Enter}}{{F7}}"a "{{Shift-F8}}"41""3""9.5"{{Enter}}{{F7}}"{LONG}""#));
    let e = wp.ed_ref();
    let f = adv_faults(&e.doc, e.metrics());
    assert!(f.is_empty(), "{f:?}");
    let l = &e.layout;
    let a = l.lines.iter().find(|x| x.cells.iter().any(|c| c.ch == 'q')).unwrap();
    assert_eq!(a.page, 2, "the row of the advanced cell on page 2");
    assert!(a.y + a.height <= 13200, "{}", a.y);
}

/// Review finding 2: a line with an Advance of its own after a line
/// advanced to the bottom goes to the next page; with a small bottom
/// margin no line ends below the paper.
#[test]
fn an_advanced_line_after_one_at_the_bottom_goes_to_the_next_page() {
    let mut wp = wp51();
    keys(&mut wp, r#"{Shift-F8}"25""1"{Enter}"0.25"{Enter}{F7}"start "{Shift-F8}"41""3""10.7"{Enter}{F7}"The quick brown fox jumps over the lazy dog and then goes on to write a long paragraph "{Shift-F8}"41""3""3"{Enter}{F7}"tail""#);
    let e = wp.ed_ref();
    let f = adv_faults(&e.doc, e.metrics());
    assert!(f.is_empty(), "{f:?}");
    for line in &e.layout.lines {
        assert!(line.y + line.height <= 13200, "line at {} high {}", line.y, line.height);
    }
    let t = e.layout.lines.iter().find(|x| x.cells.iter().any(|c| c.ch == 't') && x.cells.iter().any(|c| c.ch == 'l')).unwrap();
    assert!(t.page >= 1);
    let last = e.layout.lines.last().unwrap();
    assert_eq!(last.page, 2, "the line with \"tail\" at {} on page {}", last.y, last.page);
}

/// Review finding 6 (old, also in 2.0.9): creating a table right after a
/// block in a new document no longer stops the program.
#[test]
fn creating_a_table_after_a_block_does_not_stop() {
    let mut wp = wp51();
    keys(&mut wp, r#"{Ctrl-F8}"1""4"{F6}{F8}{Ctrl-F4}"3""2"{Alt-F7}"21"{Enter}{Enter}"#);
    let els = &wp.ed_ref().doc.els;
    assert!(els.iter().any(|e| matches!(e, El::Code(Code::TblDef { .. }))), "{}", crate::ui::els_to_prompt(els));
    // (as a table made in an empty document: no empty line before it)
    let mut plain = wp51();
    keys(&mut plain, r#"{Alt-F7}"21"{Enter}{Enter}"#);
    assert!(matches!(els.first(), Some(El::Code(Code::TblDef { .. }))), "{}", crate::ui::els_to_prompt(els));
    assert_eq!(crate::ui::els_to_prompt(els), crate::ui::els_to_prompt(&plain.ed_ref().doc.els));
}

/// Review finding 10: a footer too high is refused only when it was
/// changed; one a file brought can be looked at and left unchanged; F1
/// (Cancel) there is Undelete as anywhere, nothing new; the paper and
/// margins are those in force where the footer stands; a body never gets
/// one line a page because of a header's advance.
#[test]
fn too_much_text_only_for_a_changed_header_or_footer() {
    use crate::fmt::Adv::{Down, ToLine};
    let mut wp = wp51();
    keys(&mut wp, r#"{Shift-F8}"2412"{Shift-F8}"41""3""10.5"{Enter}{F7}"foot"{F7}"#);
    assert!(screen(&wp).contains("ERROR: Too much text"));
    assert!(wp.in_sub_editor());
    // (F1 there does what it does in a footer that is not refused)
    keys(&mut wp, "{F1}");
    let s = screen(&wp);
    let mut ok = wp51();
    keys(&mut ok, r#"{Shift-F8}"2412"{Shift-F8}"41""3""5"{Enter}{F7}"foot"{F1}"#);
    assert_eq!(s, screen(&ok));
    assert!(!s.contains("Too much"), "{s}");
    // from a file: opened and left unchanged
    let mut wp = wp51();
    let foot = El::Code(Code::HeadFoot { which: 2, occ: crate::doc::Occurrence::Every, els: [vec![El::Code(Code::Fmt(crate::fmt::Fmt::Adv(ToLine, 126 * 100)))], "foot".chars().map(El::Ch).collect()].concat() });
    wp.ed().doc.els = vec![foot.clone(), El::Ch('x')];
    wp.ed().cursor = 1;
    wp.after_edit();
    keys(&mut wp, r#"{Shift-F8}"245"{F7}"#);
    assert!(!wp.in_sub_editor(), "{}", screen(&wp));
    keys(&mut wp, r#"{F7}"#);
    assert_eq!(wp.ed_ref().doc.els[0], foot);
    // a 4" paper: a header [AdvDn:1.5"] is too high there, not on Letter
    let m = crate::layout::MonoMetrics;
    let paper = El::Code(Code::Fmt(crate::fmt::Fmt::Paper(crate::fmt::Paper { w: 10200, h: 4800, ty: "Standard".into(), labels: None })));
    let head = [vec![El::Code(Code::Fmt(crate::fmt::Fmt::Adv(Down, 1800)))], "head".chars().map(El::Ch).collect()].concat();
    let mut d = Document::new();
    d.els = vec![paper.clone(), El::Code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: head.clone() })];
    for k in 0..40 {
        d.els.extend(format!("line {k}").chars().map(El::Ch));
        d.els.push(El::Code(Code::HRt));
    }
    let mut d2 = d.clone();
    d2.els[0] = El::Code(Code::Fmt(crate::fmt::Fmt::Paper(crate::fmt::Paper { w: 10200, h: 3600, ty: "Standard".into(), labels: None })));
    assert!(crate::layout::hf_too_high_at(&d2, &head, &m, 1));
    assert!(!crate::layout::hf_too_high_at(&d2, &head, &m, 0));
    // (5.1 takes it on the 4" paper, where it would leave one line a
    // page: it keeps the room of two)
    assert!(!crate::layout::hf_too_high_at(&d, &head, &m, 1));
    let l = crate::layout::layout(&d, &m);
    // (two lines a page; the empty line after the last return, too)
    assert!(l.pages <= 21, "{} pages for 40 lines", l.pages);
    let f = adv_faults(&d, &m);
    assert!(f.is_empty(), "{f:?}");
}

/// Review finding 8: the recipes, with 2.0.9's results.
#[test]
fn left_right_and_typing_at_a_centred_line_as_2_0_9() {
    let mut wp = wp51();
    keys(&mut wp, r#""one"{Enter}{Shift-F6}"mid"{Enter}"three"{Home}{Home}{Up}{Down}{Right}"X""#);
    assert!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els).contains("[Center]mXid"), "{}", crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
    let mut wp = wp51();
    keys(&mut wp, r#""one"{Enter}{Shift-F6}"mid"{Left}{Left}{Left}{Left}"X""#);
    assert_eq!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els), "oneX[HRt][Center]mid");
    let mut wp = wp51();
    keys(&mut wp, r#"{Shift-F6}"Centred title"{Enter}"x"{Home}{Home}{Up}{Right}{Right}{Right}"Q""#);
    assert!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els).starts_with("[Center]CenQ"), "{}", crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
}

/// Review finding 9, measured on real 5.1 (runs x6foot5, x6footup2,
/// x6footup2b, printed to PostScript): a footer `[AdvToLn:5"]foot` prints
/// at 5" on every page and the page keeps 28 lines (it prints over the
/// text there, as in 5.1); a footer `[AdvUp:2"]foot` prints 2" above its
/// place (baseline 9537 from the top of a Letter page), the page keeping
/// only its one line: 52 lines of 60 on page 1.
#[test]
fn advanced_footers_print_as_measured_on_5_1() {
    use crate::fmt::Adv::{ToLine, Up};
    let m = crate::layout::MonoMetrics;
    let doc = |a: crate::fmt::Adv, v: i32, n: usize| {
        let mut d = Document::new();
        let foot = [vec![El::Code(Code::Fmt(crate::fmt::Fmt::Adv(a, v)))], "foot".chars().map(El::Ch).collect()].concat();
        d.els.push(El::Code(Code::HeadFoot { which: 2, occ: crate::doc::Occurrence::Every, els: foot }));
        for k in 1..=n {
            d.els.extend(format!("b{k:02}").chars().map(El::Ch));
            d.els.push(El::Code(Code::HRt));
        }
        d
    };
    let at = |pages: &[crate::page::Page], w: &str| pages.iter().find_map(|p| p.runs.iter().find(|r| r.text.iter().collect::<String>() == w).map(|r| (p.number, r.y)));
    let d = doc(ToLine, 5 * 1200, 45);
    let l = crate::layout::layout(&d, &m);
    let p = crate::page::build_pages(&d, &l, &m);
    assert_eq!(at(&p, "b28").map(|x| x.0), Some(1));
    assert_eq!(at(&p, "b29").map(|x| x.0), Some(2));
    // (5.1: baseline 13200 - 7063 = 6137 from the top)
    let (_, y) = at(&p, "foot").unwrap();
    assert!((y - 6137).abs() <= 30, "{y}");
    let d = doc(Up, 2 * 1200, 60);
    let l = crate::layout::layout(&d, &m);
    let p = crate::page::build_pages(&d, &l, &m);
    assert_eq!(at(&p, "b52").map(|x| x.0), Some(1));
    assert_eq!(at(&p, "b53").map(|x| x.0), Some(2));
    let (_, y) = at(&p, "foot").unwrap();
    assert!((y - 9537).abs() <= 30, "{y}");
}

/// Review 6A, finding 2: a header with Advance and a footer together leave
/// two lines of text a page (they counted each alone: one line a page);
/// the refusal counts the others in force, too.
#[test]
fn an_advanced_header_and_a_footer_leave_two_lines() {
    let mut wp = wp51();
    let mut script = String::from(r#"{Shift-F8}"2312"{Shift-F8}"41""2""8.5"{Enter}{F7}"head"{F7}{F7}{Shift-F8}"2412""foot"{F7}{F7}"#);
    for k in 1..=30 {
        script += &format!("\"Line {k} of the body.\"{{Enter}}");
    }
    keys(&mut wp, &script);
    let e = wp.ed_ref();
    assert!(e.doc.els.iter().filter(|x| matches!(x, El::Code(Code::HeadFoot { .. }))).count() == 2, "{}", crate::ui::els_to_prompt(&e.doc.els));
    assert!(e.layout.pages <= 16, "{} pages", e.layout.pages);
    let f = adv_faults(&e.doc, e.metrics());
    assert!(f.is_empty(), "{f:?}");
    // (header A [AdvDn:8.66"] fits alone, not with a footer of a line)
    use crate::fmt::Adv::Down;
    let m = crate::layout::MonoMetrics;
    let head = [vec![El::Code(Code::Fmt(crate::fmt::Fmt::Adv(Down, 866 * 12)))], "h".chars().map(El::Ch).collect()].concat();
    let mut d = Document::new();
    assert!(!crate::layout::hf_too_high_for(&d, &head, &m, 0, 0));
    d.els = vec![El::Code(Code::HeadFoot { which: 2, occ: crate::doc::Occurrence::Every, els: "foot".chars().map(El::Ch).collect() })];
    assert!(crate::layout::hf_too_high_for(&d, &head, &m, 1, 0));
}

/// Review 6A, finding 4: after a click the Center key does what it does
/// at that place reached any other way.
#[test]
fn a_click_forgets_the_place_in_front_of_a_centre_code() {
    for (a, b) in [
        (r#"{Home}{Left}{Click 39,1}{Click 38,1}{Shift-F6}"#, r#"{Left}{Left}{Left}{Click 38,1}{Shift-F6}"#),
        (r#"{Home}{Left}{Right}{Click 39,1}{Left}{Shift-F6}"#, r#"{Click 39,1}{Left}{Shift-F6}"#),
    ] {
        let run = |s: &str| {
            let mut wp = wp51();
            keys(&mut wp, &format!(r#"{{Shift-F6}}"mid"{{Enter}}{{Shift-F6}}"two"{s}"#));
            crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
        };
        assert_eq!(run(a), run(b), "{a}");
    }
}

/// (Scratch) runs of one line: X6_DETAIL=seed, X6_LINE=line, X6_PART.
#[test]
#[ignore]
fn x6_line_runs() {
    setup();
    let seed = env("X6_DETAIL", 0);
    let li = env("X6_LINE", 0) as usize;
    let m: &dyn crate::layout::Metrics = if env("X6_PART", 1) == 0 { &crate::layout::MonoMetrics } else { &oracle::Prop };
    let d = oracle::doc(seed);
    let l = crate::layout::layout(&d, m);
    let line = &l.lines[li];
    eprintln!("line {li}: right {} cells {:?}", line.right, line.cells.iter().map(|c| (c.ch, c.el, line.caret_of(c.el).1)).collect::<Vec<_>>());
    for p in crate::page::build_pages(&d, &l, m) {
        let ys: Vec<i32> = p.runs.iter().filter(|r| r.els.iter().any(|e| (*e as usize) >= line.start && (*e as usize) < line.end)).map(|r| r.y).collect();
        for r in &p.runs {
            if ys.iter().any(|y| (r.y - y).abs() < 200) {
                let ws: Vec<i32> = r.text.iter().map(|c| m.width(&crate::doc::FontSpec { name: r.font.clone(), size_cpt: r.size_cpt }, r.size_cpt, *c)).collect();
                eprintln!("run x{} font {} {} text {:?} adv {:?} widths {:?}", r.x, r.font, r.size_cpt, r.text.iter().collect::<String>(), r.adv, ws);
            }
        }
    }
}
