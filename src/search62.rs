//! The search options of 6.x, for both interfaces: Case Sensitive, Whole
//! Words Only, a limit on the number of matches of a replace, the list of
//! all codes and the codes with a certain value ("Specific Codes").
//!
//! A code of the list stands in the search text as its Reveal Codes name
//! (`[Footnote]`, `[Just]`); a code with a value as `[Just:Center]`,
//! `[Lft Mar:1.5"]`, `[Font:Courier New]`, `[Font Size:12pt]`.  Inside
//! `Wp::last_search` such a pattern is a marked `Code::Unknown`, which no
//! document holds.  A pattern with a value in Replace With changes that
//! value in the code that was found (or puts a code with it there).
//!
//! The 6.2 boxes are in `search62_box`; in the 5.1 interface the options
//! are extras of the search prompts: F5 the codes, Shift-F5 the codes with
//! a value, Shift-F1 the options (none of them with the extras hidden).

use crate::doc::*;
use crate::editor::{Editor, FormatState, code_matches};
use crate::grid::{Grid, Style};
use crate::keys::{Func, Input};
use crate::reveal::code_text;
use crate::screens::Prompt;
use crate::ui::{HitAction, Outcome, Screen, Wp, prompt_to_els};
use std::cell::{Cell, RefCell};

/// What marks a `Code::Unknown` as a search pattern.
const MARK: &[u8] = b"\0srch";

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Opts {
    pub case: bool,
    pub whole: bool,
    /// (the three of the 6.2 boxes; the 5.1 keys say them themselves)
    pub backward: bool,
    pub extended: bool,
    pub confirm: bool,
    /// 0: no limit
    pub limit: u32,
}

thread_local! {
    static OPTS: Cell<Opts> = const { Cell::new(Opts { case: false, whole: false, backward: false, extended: false, confirm: false, limit: 0 }) };
    /// the replace that runs: forward?, matches handled, replacements made
    static RUN: Cell<(bool, u32, u32)> = const { Cell::new((true, 0, 0)) };
    /// the end of the block a replace runs in (with Block on), moved as
    /// replacements change the length of the text
    static END: Cell<Option<usize>> = const { Cell::new(None) };
    /// earlier texts of Search For and Replace With, the newest first
    static HIST: RefCell<[Vec<String>; 2]> = const { RefCell::new([Vec::new(), Vec::new()]) };
}

/// The options in force (none while the extras are hidden in the 5.1 interface).
pub fn opts() -> Opts {
    if crate::dlg::extras() { OPTS.with(|o| o.get()) } else { Opts::default() }
}

pub fn set_opts(o: Opts) {
    OPTS.with(|c| c.set(o));
}

pub fn remember(which: usize, text: &str) {
    if !text.is_empty() {
        HIST.with(|h| {
            let v = &mut h.borrow_mut()[which.min(1)];
            v.retain(|t| t != text);
            v.insert(0, text.to_string());
            v.truncate(12);
        });
    }
}

pub fn history(which: usize) -> Vec<String> {
    HIST.with(|h| h.borrow()[which.min(1)].clone())
}

// ------------------------------------------------------------ patterns

/// The codes the list offers besides those the prompt always knew: the
/// names Reveal Codes shows them with.
const NAMES: &[&str] = &[
    "AdvDn", "AdvLft", "AdvRgt", "AdvToLn", "AdvToPos", "AdvUp", "Binding Width", "Bline", "Block Pro", "Bookmark", "Box Num", "Brdr Opt", "Cell", "Center Pg", "Cndl EOP", "Col Def", "Col Off", "Col On", "Color", "Comment", "Date", "Dbl-Sided Print", "Dec Tab", "Decml/Algn Char", "Def Mark", "Delay", "Dot Flsh Rgt", "Drop Cap", "End Def", "End Mark", "End Opt",
    "Endnote", "Endnote Placement", "Equ Box", "Equ Opt", "Fig Box", "Fig Opt", "Flt Cell Begin", "Flt Cell End", "Font", "Footer A", "Footer B", "Footnote", "Force", "Formula", "Ftn Opt", "HLine", "HZone", "Header A", "Header B", "Hyph Off", "Hyph On", "Index", "Insert Pg Num", "Just", "Just Lim", "Kern", "L/R Mar", "Lang", "Leading Adj", "Link", "Link End", "Ln Height",
    "Ln Num", "Ln Spacing", "Mark", "Math Def", "Math Off", "Math On", "Mrg", "New End Num", "New Ftn Num", "Num Form", "Open Style", "Outline Off", "Outline On", "Ovrstk", "Page Border", "Paper Sz/Typ", "Par Num", "Par Num Def", "Para Border", "Pg Num", "Pg Num Style", "Pg Numbering", "Ptr Cmnd", "Ref", "Row", "Style Off", "Style On", "Subdivide Page", "Subdoc", "Suppress", "T/B Mar",
    "Tab Set", "Target", "Tbl Box", "Tbl Def", "Tbl Off", "Tbl Opt", "Text Box", "ToA", "Undrln", "Usr Box", "Usr Opt", "VLine", "W/O Off", "W/O On", "Watermark A", "Watermark B", "Wrd/Ltr Spacing",
];

/// The codes the prompt always knew (`ui::prompt_to_els`), without the attributes.
const PLAIN: &[&str] = &["HRt", "HPg", "Tab", "Center", "Flsh Rgt", " ", "-", "\u{2192}Indent", "\u{2192}Indent\u{2190}", "\u{2190}Mar Rel"];

#[derive(Clone, Copy, PartialEq)]
enum Val {
    Measure,
    Text,
    Points,
    /// (a code that is found by its whole Reveal Codes text)
    Exact,
}

/// The codes that can be searched for by value: name in the list, what
/// the value is, what to type.
const SPEC: &[(&str, Val, &str)] = &[
    ("AdvDn", Val::Measure, "a distance, as 0.5\""),
    ("AdvLft", Val::Measure, "a distance, as 0.5\""),
    ("AdvRgt", Val::Measure, "a distance, as 0.5\""),
    ("AdvToLn", Val::Measure, "a distance from the top edge, as 3\""),
    ("AdvToPos", Val::Measure, "a distance from the left edge, as 3\""),
    ("AdvUp", Val::Measure, "a distance, as 0.5\""),
    ("Bot Mar", Val::Measure, "a margin, as 1\""),
    ("Font", Val::Text, "the name of a font"),
    ("Font Size", Val::Points, "a size in points, as 12"),
    ("Just", Val::Exact, "Left, Center, Right or Full"),
    ("Lft Mar", Val::Measure, "a margin, as 1.5\""),
    ("Ln Spacing", Val::Exact, "a number, as 1.5"),
    ("Ovrstk", Val::Text, "the characters; codes as [SUBSCPT].[subscpt]H"),
    ("Rgt Mar", Val::Measure, "a margin, as 1\""),
    ("Top Mar", Val::Measure, "a margin, as 1\""),
    // (the entries of 6.2's list the prompts of 5.1 do not offer)
    ("Lft Mar Adj", Val::Measure, "a distance, as 0.5\""),
    ("Rgt Mar Adj", Val::Measure, "a distance, as 0.5\""),
    ("Style", Val::Text, "the name of a style"),
];

/// The entries of `SPEC` the list of the 5.1 prompts offers (those before
/// the ones 6.2's list added).
const SPEC51: usize = 15;

fn spec(kind: &str) -> Option<&'static (&'static str, Val, &'static str)> {
    SPEC.iter().find(|s| s.0 == kind)
}

fn pat(text: &str) -> El {
    El::Code(Code::Unknown { name: text.to_string(), data: MARK.to_vec() })
}

/// The text of a search pattern (`Just`, `Just:Center`).
pub fn pat_of(e: &El) -> Option<&str> {
    match e {
        El::Code(Code::Unknown { name, data }) if data == MARK => Some(name),
        _ => None,
    }
}

fn points(v: &str) -> Option<u32> {
    let v = v.trim().trim_end_matches(|c: char| c.is_ascii_alphabetic()).trim().replace(',', ".");
    let p: f64 = v.parse().ok()?;
    (p > 0.0 && p < 2000.0).then(|| (p * 100.0).round() as u32)
}

fn adv(kind: &str) -> Option<crate::fmt::Adv> {
    use crate::fmt::Adv::*;
    [Up, Down, ToLine, Left, Right, ToPos].into_iter().find(|a| a.name() == kind)
}

/// The code a value says, the rest of it from `old` (the code that was
/// found, if it is of this kind) or from the format in force.
fn made(kind: &str, v: &str, old: Option<&Code>, st: &FormatState) -> Option<Code> {
    let m = || parse_measure(v);
    Some(match kind {
        "Lft Mar" | "Rgt Mar" => {
            let (l, r) = match old {
                Some(Code::LRMargin { left, right }) => (*left, *right),
                _ => (st.left, st.right),
            };
            if kind == "Lft Mar" { Code::LRMargin { left: m()?, right: r } } else { Code::LRMargin { left: l, right: m()? } }
        }
        "Top Mar" | "Bot Mar" => {
            let (t, b) = match old {
                Some(Code::TBMargin { top, bottom }) => (*top, *bottom),
                _ => (st.top, st.bottom),
            };
            if kind == "Top Mar" { Code::TBMargin { top: m()?, bottom: b } } else { Code::TBMargin { top: t, bottom: m()? } }
        }
        "Font" | "Font Size" => {
            let f = match old {
                Some(Code::Font(f)) => f.clone(),
                _ => st.font.clone(),
            };
            if v.trim().is_empty() {
                return None;
            }
            if kind == "Font" { Code::Font(FontSpec { name: v.trim().to_string(), size_cpt: f.size_cpt }) } else { Code::Font(FontSpec { name: f.name, size_cpt: points(v)? }) }
        }
        "Just" => {
            let v = v.trim().to_lowercase();
            let all = [Justify::Left, Justify::Center, Justify::Right, Justify::Full, Justify::FullAll];
            // (the whole name first: Full is not Full, All Lines)
            Code::Just(*all.iter().find(|j| j.name().to_lowercase() == v).or_else(|| all.iter().find(|j| !v.is_empty() && j.name().to_lowercase().starts_with(&v)))?)
        }
        "Lft Mar Adj" => Code::Fmt(crate::fmt::Fmt::ParaLeft(m()?)),
        "Rgt Mar Adj" => Code::Fmt(crate::fmt::Fmt::ParaRight(m()?)),
        // (a style is searched for by its name only; nothing is made of it)
        "Style" => return None,
        "Ln Spacing" => {
            let n: f64 = v.trim().replace(',', ".").parse().ok()?;
            if !(n > 0.0 && n < 100.0) {
                return None;
            }
            Code::LineSpacing((n * 100.0).round() as u32)
        }
        // (its attribute codes as Reveal Codes writes them: `[BOLD].[bold]H`)
        "Ovrstk" if !v.is_empty() => Code::Fmt(crate::fmt::Fmt::Ovrstk(crate::ovrstk::parse(v))),
        _ => Code::Fmt(crate::fmt::Fmt::Adv(adv(kind)?, m()?)),
    })
}

/// `[Kind:value]` as the search text holds it, the value in its usual
/// form; `None`: not a value of this kind.
pub fn token(kind: &str, v: &str) -> Option<String> {
    let (_, val, _) = spec(kind)?;
    if kind == "Style" {
        return (!v.trim().is_empty()).then(|| format!("[Style:{}]", v.trim()));
    }
    let st = FormatState::from_init(&InitialFormat::default());
    let c = made(kind, v, None, &st)?;
    Some(match (val, &c) {
        (Val::Text, _) if kind == "Font" => format!("[Font:{}]", v.trim()),
        (Val::Points, _) => format!("[{kind}:{}]", code_text(&c).rsplit(' ').next().unwrap_or("").trim_end_matches(']')),
        (Val::Measure, Code::LRMargin { .. } | Code::TBMargin { .. }) => format!("[{kind}:{}]", fmt_inches(parse_measure(v)?)),
        _ => code_text(&c),
    })
}

/// The pattern a bracketed name of the search text stands for.
fn pattern(name: &str) -> Option<El> {
    match name.split_once(':') {
        None => (NAMES.contains(&name) || crate::srchmenu51::NAMES.contains(&name)).then(|| pat(name)),
        // (the values are extras; 5.1 has the names of its menus)
        Some((k, _)) if !crate::dlg::extras() && k != "Mrg" => None,
        Some((k, v)) if spec(k).is_some() => {
            let t = token(k, v)?;
            Some(pat(&t[1..t.len() - 1]))
        }
        Some((k, v)) => (NAMES.contains(&k) && !v.is_empty()).then(|| pat(name)),
    }
}

/// In the text of a search prompt: a bracket that was typed, where a typed
/// name in brackets is text.
pub const TYPED: char = '\u{F05B}';

/// Does a name in brackets that is typed at the prompt stand for a code?
/// In 5.1 it is text (measured: `[Bold]` finds these six characters; the
/// codes come from their keys and menus); here it is a code as long as the
/// extras are shown.
fn brackets_are_text() -> bool {
    !crate::dlg::on() && !crate::dlg::extras()
}

/// A character typed at the prompt.
pub fn typed(c: char) -> char {
    if c == '[' && brackets_are_text() { TYPED } else { c }
}

/// What a search prompt shows for `els`, the search before.
pub fn prompt_text(els: &[El]) -> String {
    els.iter()
        .map(|e| match e {
            El::Ch('[') => typed('[').to_string(),
            e => crate::ui::els_to_prompt(std::slice::from_ref(e)),
        })
        .collect()
}

/// The text of a search prompt as elements: what `prompt_to_els` knows,
/// and the patterns (those with a value not with the extras hidden).
pub fn parse(s: &str) -> Vec<El> {
    let (mut out, mut rest) = (Vec::new(), s);
    while !rest.is_empty() {
        let end = if rest.starts_with('[') {
            match close_of(rest) {
                Some(e) => {
                    if let Some(p) = pattern(&rest[1..e]) {
                        out.push(p);
                        rest = &rest[e + 1..];
                        continue;
                    }
                    e + 1
                }
                None => rest.len(),
            }
        } else {
            rest.find('[').unwrap_or(rest.len())
        };
        out.extend(prompt_to_els(&rest[..end]));
        rest = &rest[end..];
    }
    out
}

/// Where the bracket that opens `rest` closes (an overstrike holds
/// attribute codes in brackets of their own).
fn close_of(rest: &str) -> Option<usize> {
    if !rest.starts_with("[Ovrstk:") {
        return rest.find(']');
    }
    let mut depth = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '[' => depth += 1,
            ']' if depth <= 1 => return Some(i),
            ']' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// Does the pattern `p` stand for the code `c`?
fn matches(p: &str, c: &Code) -> bool {
    if matches!(c, Code::Unknown { data, .. } if data == MARK) {
        return false;
    }
    let near = |a: i32, v: &str| parse_measure(v).is_some_and(|m| (m - a).abs() <= 6);
    match p.split_once(':') {
        // (5.1's menus at the prompt: Advance of any kind, a sign of Math)
        None if p == "Adv" => code_text(c).starts_with("[Adv"),
        None if p.starts_with("Math ") && p.chars().count() == 6 => matches!(c, Code::MathOp(o) if p.ends_with(*o)),
        None => code_text(c).strip_prefix('[').and_then(|t| t.strip_prefix(p)).is_some_and(|r| r.starts_with([']', ':', '('])),
        Some((k, v)) => match (k, c) {
            ("Lft Mar", Code::LRMargin { left, .. }) => near(*left, v),
            ("Rgt Mar", Code::LRMargin { right, .. }) => near(*right, v),
            ("Top Mar", Code::TBMargin { top, .. }) => near(*top, v),
            ("Bot Mar", Code::TBMargin { bottom, .. }) => near(*bottom, v),
            ("Font", Code::Font(f)) => f.name.eq_ignore_ascii_case(v) || code_text(c).eq_ignore_ascii_case(&format!("[{p}]")),
            ("Font Size", Code::Font(f)) => points(v) == Some(f.size_cpt),
            ("Lft Mar Adj", Code::Fmt(crate::fmt::Fmt::ParaLeft(a))) => near(*a, v),
            ("Rgt Mar Adj", Code::Fmt(crate::fmt::Fmt::ParaRight(a))) => near(*a, v),
            ("Style", Code::StyleOn(n) | Code::OpenStyle(n)) => n.eq_ignore_ascii_case(v.trim()),
            ("Lft Mar Adj" | "Rgt Mar Adj" | "Style", _) => false,
            ("Lft Mar" | "Rgt Mar" | "Top Mar" | "Bot Mar" | "Font Size", _) => false,
            // (`[BOLD]` and `[bold]` are different codes)
            ("Ovrstk", _) => code_text(c) == format!("[{p}]"),
            _ => code_text(c).eq_ignore_ascii_case(&format!("[{p}]")),
        },
    }
}

/// Can every code of a Replace With text be put into the document?  (A
/// code of the list without a value cannot.)
pub fn rep_ok(rep: &[El]) -> bool {
    rep.iter().all(|e| pat_of(e).is_none_or(|p| p.split_once(':').is_some_and(|(k, _)| spec(k).is_some() && k != "Style")))
}

// -------------------------------------------------------------- engine

/// Where `needle` starts in `els`: the first place from `from` on, or
/// the last one that starts before `from`.  Without Case Sensitive a
/// small letter of the needle stands for both cases, a capital for itself.
pub fn find_with(els: &[El], needle: &[El], from: usize, forward: bool, o: Opts) -> Option<usize> {
    if needle.is_empty() || needle.len() > els.len() {
        return None;
    }
    let word = |e: Option<&El>| matches!(e, Some(El::Ch(c)) if c.is_alphanumeric());
    let at = |i: usize| {
        if i + needle.len() > els.len() {
            return false;
        }
        let ok = needle.iter().zip(&els[i..]).all(|(n, e)| match (n, e) {
            (El::Ch(a), El::Ch(b)) => a == b || (!o.case && a.is_lowercase() && a.to_lowercase().eq(b.to_lowercase())),
            (El::Code(a), El::Code(b)) => match pat_of(n) {
                Some(p) => matches(p, b),
                None => code_matches(a, b),
            },
            _ => false,
        });
        // (a whole word: no letter or digit goes on at an end that is one)
        ok && !(o.whole && ((word(needle.first()) && i > 0 && word(els.get(i - 1))) || (word(needle.last()) && word(els.get(i + needle.len())))))
    };
    if forward { (from..els.len()).find(|&i| at(i)) } else { (0..from.min(els.len())).rev().find(|&i| at(i)) }
}

/// The next match from the cursor on, or the last one that ends at or
/// before it, with the options in force.
pub fn find(els: &[El], needle: &[El], cursor: usize, forward: bool) -> Option<usize> {
    let from = if forward { cursor } else { (cursor + 1).saturating_sub(needle.len()) };
    find_with(els, needle, from, forward, opts())
}

/// Put `rep` in the place of the `n` elements at `i`; how many stand there then.
pub fn replace_at(e: &mut Editor, i: usize, n: usize, rep: &[El]) -> usize {
    let st = e.format_state_at(i);
    let old = match e.doc.els.get(i) {
        Some(El::Code(c)) if n == 1 => Some(c.clone()),
        _ => None,
    };
    let new: Vec<El> = rep
        .iter()
        .filter_map(|r| match pat_of(r) {
            None => Some(r.clone()),
            Some(p) => p.split_once(':').and_then(|(k, v)| made(k, v, old.as_ref(), &st)).map(El::Code),
        })
        .collect();
    e.delete_range(i, i + n, false);
    e.cursor = i.min(e.doc.els.len());
    let at = e.cursor;
    e.insert_els(&new);
    e.cursor.saturating_sub(at)
}

/// A replace starts: its direction; nothing counted yet.
pub fn begin(forward: bool) {
    RUN.with(|r| r.set((forward, 0, 0)));
    END.with(|b| b.set(None));
}

/// With Block on, a replace runs in the block only, as in the real 5.1
/// and 6.2 (measured): from the start of the block forward whichever way
/// the block was made or the search was asked, a match that starts in the
/// block counts, the block goes off.  Where the cursor stood before.
fn confine(wp: &mut Wp) -> Option<usize> {
    let e = wp.ed();
    let (lo, hi) = e.block_range()?;
    let was = e.cursor;
    e.note_block();
    e.block_anchor = None;
    e.cursor = lo;
    END.with(|b| b.set(Some(hi)));
    RUN.with(|r| {
        let (_, n, d) = r.get();
        r.set((true, n, d));
    });
    Some(was)
}

/// The replace in a block is over (nothing left of it for a later search).
pub fn end() {
    END.with(|b| b.set(None));
}

/// The end of the block the replace runs in, moved by a replacement that
/// made the text `before` elements long `after` long (the whole text: a
/// code deleted can take its partner along).
fn shift(before: usize, after: usize) {
    END.with(|b| b.set(b.get().map(|h| (h + after).saturating_sub(before))));
}

/// The next match of a replace with Confirm, in the block it runs in (if
/// any); as `Wp::do_search` otherwise.
pub fn search_next(wp: &mut Wp) -> bool {
    let Some(hi) = END.with(|b| b.get()) else { return wp.do_search(forward()) };
    let needle = wp.last_search.clone();
    let e = wp.ed();
    match find(&e.doc.els, &needle, e.cursor, true) {
        Some(i) if i < hi => {
            e.cursor = i + needle.len();
            true
        }
        _ => {
            wp.flash("* Not found *");
            false
        }
    }
}

/// A replace with Confirm starts (after `begin`): in the block when Block
/// is on; the first match, or false.
pub fn start_confirm(wp: &mut Wp, fwd: bool) -> bool {
    let was = confine(wp);
    let found = if was.is_some() { search_next(wp) } else { wp.do_search(fwd) };
    if !found {
        if let Some(c) = was {
            // (nothing in the block: the cursor stays where it was)
            wp.ed().cursor = c;
        }
        end();
    }
    found
}

/// The direction of the replace that runs.
pub fn forward() -> bool {
    RUN.with(|r| r.get().0)
}

/// How many replacements the last replace made.
pub fn replaced() -> u32 {
    RUN.with(|r| r.get().2)
}

/// One more match was dealt with (replaced or not).  False: that was the
/// last one the limit allows.
pub fn more() -> bool {
    let (f, n, d) = RUN.with(|r| r.get());
    RUN.with(|r| r.set((f, n + 1, d)));
    let l = opts().limit;
    l == 0 || n + 1 < l
}

/// Replace the match the search just stopped at (the cursor behind it,
/// or before it in a backward replace) with `wp.last_replace`.
pub fn replace_here(wp: &mut Wp) {
    let (n, rep, fwd) = (wp.last_search.len(), wp.last_replace.clone(), forward());
    let e = wp.ed();
    let start = if fwd { e.cursor.saturating_sub(n) } else { e.cursor };
    let len = e.doc.els.len();
    let k = replace_at(e, start, n, &rep);
    shift(len, e.doc.els.len());
    e.cursor = if fwd { start + k } else { start };
    RUN.with(|r| {
        let (f, n, d) = r.get();
        r.set((f, n, d + 1));
    });
}

/// Replace without confirming, in the text of the document, from the
/// cursor on (or back); at most as many as the limit says.  With Block on
/// in the block only (`confine`).
pub fn replace_all(wp: &mut Wp, fwd: bool) -> u32 {
    begin(fwd);
    let was = confine(wp);
    let fwd = fwd || was.is_some();
    let (needle, rep, limit) = (wp.last_search.clone(), wp.last_replace.clone(), opts().limit);
    let e = wp.ed();
    let (mut at, mut n) = (e.cursor, 0u32);
    while let Some(i) = find(&e.doc.els, &needle, at, fwd) {
        if END.with(|b| b.get()).is_some_and(|hi| i >= hi) {
            break;
        }
        let len = e.doc.els.len();
        let k = replace_at(e, i, needle.len(), &rep);
        shift(len, e.doc.els.len());
        at = if fwd { i + k } else { i };
        n += 1;
        if n >= 1_000_000 || (limit > 0 && n >= limit) {
            break;
        }
    }
    if n > 0 {
        e.cursor = at.min(e.doc.els.len());
    } else if let Some(c) = was {
        // (nothing in the block: the cursor stays where it was)
        e.cursor = c.min(e.doc.els.len());
    }
    end();
    RUN.with(|r| r.set((fwd, n, n)));
    n
}

/// The text of Replace With as elements, if all of it can be put into a
/// document; otherwise a message says why not.
pub fn parse_rep(wp: &mut Wp, s: &str) -> Option<Vec<El>> {
    let rep = parse(s);
    if !rep_ok(&rep) {
        wp.flash("Replace With: a code of the list needs a value (Shift-F5)");
        return None;
    }
    Some(rep)
}

// ---------------------------------------------------------- text field

/// One line of text of a box.
#[derive(Clone, Default)]
pub struct Field {
    pub text: Vec<char>,
    pub pos: usize,
    /// the first character typed replaces what is there
    pub fresh: bool,
}

impl Field {
    pub fn new(s: &str, fresh: bool) -> Field {
        let text: Vec<char> = s.chars().collect();
        Field { pos: text.len(), text, fresh }
    }
    pub fn string(&self) -> String {
        self.text.iter().collect()
    }
    pub fn set(&mut self, s: &str) {
        *self = Field::new(s, false);
    }
    pub fn insert(&mut self, s: &str) {
        if std::mem::take(&mut self.fresh) {
            self.text.clear();
            self.pos = 0;
        }
        for c in s.chars() {
            self.text.insert(self.pos, c);
            self.pos += 1;
        }
    }
    /// A key of the field; false: not one of its keys.
    pub fn key(&mut self, i: &Input) -> bool {
        match i {
            Input::Char(c) => {
                self.insert(&c.to_string());
                return true;
            }
            Input::Func(Func::Left) => self.pos = self.pos.saturating_sub(1),
            Input::Func(Func::Right) => self.pos = (self.pos + 1).min(self.text.len()),
            Input::Func(Func::Home) => self.pos = 0,
            Input::Func(Func::End) => self.pos = self.text.len(),
            Input::Func(Func::Backspace) => {
                if self.pos > 0 {
                    self.pos -= 1;
                    self.text.remove(self.pos);
                }
            }
            Input::Func(Func::Del) => {
                if self.pos < self.text.len() {
                    self.text.remove(self.pos);
                }
            }
            Input::Func(Func::DelEol) => self.text.truncate(self.pos),
            _ => return false,
        }
        self.fresh = false;
        true
    }
    /// Draw it `w` cells wide; the column of its cursor.
    pub fn draw(&self, g: &mut Grid, x: usize, y: usize, w: usize, st: Style) -> usize {
        g.fill_row(y, x, x + w, ' ', st);
        let avail = w.saturating_sub(1);
        let start = self.pos.saturating_sub(avail);
        g.text(x, y, &self.text[start..].iter().take(avail).collect::<String>(), st);
        x + self.pos - start
    }
}

/// The code a function key types into a search text.
pub fn key_code(text: &str, f: Func) -> Option<String> {
    let toggle = |on: &str, off: &str| if text.matches(on).count() > text.matches(off).count() { off.to_string() } else { on.to_string() };
    Some(match f {
        Func::HardPage => "[HPg]".into(),
        Func::Indent => "[\u{2192}Indent]".into(),
        Func::DblIndent => "[\u{2192}Indent\u{2190}]".into(),
        Func::Center => "[Center]".into(),
        Func::FlushRight => "[Flsh Rgt]".into(),
        Func::HardSpace => "[ ]".into(),
        Func::Bold => toggle("[BOLD]", "[bold]"),
        Func::Underline => toggle("[UND]", "[und]"),
        _ => return None,
    })
}

// ------------------------------------------------------- the code lists

/// Every code a search can name: as the search text holds it.
pub fn code_items() -> Vec<String> {
    let mut v: Vec<String> = PLAIN.iter().chain(NAMES).map(|n| format!("[{n}]")).collect();
    for a in Attr::ALL {
        v.push(format!("[{}]", a.mnemonic()));
        v.push(format!("[{}]", a.mnemonic().to_lowercase()));
    }
    v.sort_by_key(|s| (s.trim_matches(['[', ']', '\u{2192}', '\u{2190}']).to_lowercase(), s.chars().nth(1).is_some_and(|c| c.is_lowercase())));
    v.dedup();
    v
}

pub enum Picked {
    Keep,
    Cancel,
    /// the text for the prompt
    Insert(String),
}

/// The list of the codes (F5) or of the codes with a value (Shift-F5),
/// and the question for the value.
pub struct Pick {
    specific: bool,
    items: Vec<String>,
    sel: usize,
    /// asking the value(s) of `items[sel]`: the fields, the one typed in
    value: Option<([Field; 2], usize)>,
    err: bool,
}

impl Pick {
    pub fn new(specific: bool) -> Pick {
        let items = if specific { SPEC[..SPEC51].iter().map(|s| s.0.to_string()).collect() } else { code_items() };
        Pick { specific, items, sel: 0, value: None, err: false }
    }

    fn choose(&mut self) -> Picked {
        if self.specific {
            self.value = Some(([Field::default(), Field::default()], 0));
            self.err = false;
            return Picked::Keep;
        }
        Picked::Insert(self.items[self.sel].clone())
    }

    /// A click on entry `n`; a double click chooses it.
    pub fn select(&mut self, n: usize, double: bool) -> Picked {
        if self.value.is_some() || n >= self.items.len() {
            return Picked::Keep;
        }
        self.sel = n;
        if double { self.choose() } else { Picked::Keep }
    }

    pub fn input(&mut self, i: &Input) -> Picked {
        let kind = self.items[self.sel].clone();
        if let Some((f, cur)) = &mut self.value {
            match i {
                Input::Func(Func::Cancel | Func::Esc) => self.value = None,
                Input::Func(Func::Enter | Func::Exit | Func::SearchFwd) => match token(&kind, &f[0].string()) {
                    Some(a) => return Picked::Insert(a),
                    None => self.err = true,
                },
                // an overstrike: Bold and Underline type their codes
                Input::Func(k @ (Func::Bold | Func::Underline)) if kind == "Ovrstk" => {
                    let (on, off) = if *k == Func::Bold { ("[BOLD]", "[bold]") } else { ("[UND]", "[und]") };
                    let s = f[*cur].string();
                    for c in (if s.matches(on).count() > s.matches(off).count() { off } else { on }).chars() {
                        f[*cur].key(&Input::Char(c));
                    }
                }
                _ => {
                    f[*cur].key(i);
                    self.err = false;
                }
            }
            return Picked::Keep;
        }
        let n = self.items.len();
        match i {
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return Picked::Cancel,
            Input::Func(Func::Enter) => return self.choose(),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n - 1),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(10),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + 10).min(n - 1),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = n - 1,
            // (a letter: the next code that begins with it)
            Input::Char(c) => {
                let c = c.to_lowercase().next().unwrap_or(*c);
                let starts = |s: &String| s.trim_start_matches(['[', '\u{2192}', '\u{2190}']).to_lowercase().starts_with(c);
                if let Some(k) = (1..=n).map(|d| (self.sel + d) % n).find(|&k| starts(&self.items[k])) {
                    self.sel = k;
                }
            }
            _ => {}
        }
        Picked::Keep
    }

    pub fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = crate::dlg::on();
        let (st, hi, sel) = if boxed { (crate::dlg::BOX, crate::dlg::MN, crate::dlg::SEL) } else { (wp.theme.normal, wp.theme.bold, wp.theme.normal.reverse()) };
        let frame = |g: &mut Grid, x: usize, y: usize, w: usize, h: usize, title: &str| {
            if boxed {
                crate::dlg::frame(g, x, y, w, h, title);
            } else {
                for r in 0..h {
                    let (a, m, b) = if r == 0 { ('┌', '─', '┐') } else if r == h - 1 { ('└', '─', '┘') } else { ('│', ' ', '│') };
                    g.fill_row(y + r, x, x + w, m, st);
                    g.put(x, y + r, a, st);
                    g.put(x + w - 1, y + r, b, st);
                }
                g.text(x + 2, y, &format!(" {title} "), hi);
            }
        };
        let (w, h) = (44.min(g.cols), 17.min(g.rows.saturating_sub(2)).max(6));
        let (x, y) = ((g.cols - w) / 2, (g.rows - h) / 2);
        frame(g, x, y, w, h, if self.specific { "Specific Codes" } else { "Search Codes" });
        let vis = h - 4;
        let top = (self.sel + 1).saturating_sub(vis).min(self.items.len().saturating_sub(vis));
        for (r, (k, it)) in self.items.iter().enumerate().skip(top).take(vis).enumerate() {
            let s = if k == self.sel { sel } else { st };
            g.fill_row(y + 1 + r, x + 2, x + w - 2, ' ', s);
            g.text(x + 3, y + 1 + r, &it.chars().take(w - 6).collect::<String>(), s);
            wp.hit(y + 1 + r, x + 2, x + w - 2, HitAction::Select(k));
        }
        g.text(x + 2, y + h - 2, &"Enter Select; a letter: Name Search; Esc Close".chars().take(w - 4).collect::<String>(), st);
        g.cursor = Some((x + 3, y + 1 + self.sel - top));
        if let Some((f, cur)) = &self.value {
            let kind = &self.items[self.sel];
            let (vw, vh) = (60.min(g.cols), 7);
            let (vx, vy) = ((g.cols - vw) / 2, (g.rows - vh) / 2);
            frame(g, vx, vy, vw, vh, &format!("{kind} Search"));
            let fst = if boxed { crate::dlg::BTN } else { wp.theme.normal.reverse() };
            let mut cursor = None;
            for (k, label) in ["Search For:"].iter().enumerate() {
                g.text(vx + 3, vy + 2 + k, label, st);
                let c = f[k].draw(g, vx + 18, vy + 2 + k, vw - 21, fst);
                if k == *cur {
                    cursor = Some((c, vy + 2 + k));
                }
            }
            let hint = spec(kind).map_or("", |s| s.2);
            let line = if self.err { format!("Not {hint}") } else { format!("Type {hint}") };
            g.text(vx + 3, vy + vh - 3, &line.chars().take(vw - 6).collect::<String>(), if self.err { hi } else { st });
            g.text(vx + 3, vy + vh - 2, "Enter OK; Esc Cancel", st);
            g.cursor = cursor;
        }
    }
}

// ------------------------------------------- extras of the 5.1 prompts

/// Is `f` one of the extra keys of a search prompt?  (F5 the codes,
/// Shift-F5 the codes with a value, Shift-F1 the options; the menu keys
/// of 5.1, `srchmenu51`.)
pub fn prompt_key(f: Func) -> bool {
    crate::dlg::extras() && matches!(f, Func::List | Func::DateOutline | Func::Setup) || !crate::dlg::on() && crate::srchmenu51::menu(f).is_some()
}

enum What {
    Pick(Pick),
    /// the options; typing the limit
    Opts(Option<Field>),
    /// a code menu of 5.1
    Menu(&'static crate::srchmenu51::Menu),
}

/// A list or the options over a search prompt, which comes back after it.
struct OverPrompt {
    prompt: Option<Box<Prompt>>,
    /// what is picked replaces the text the prompt suggested
    clear: bool,
    what: What,
}

/// The extra key `f` in the search prompt `p` (`first`: its first key).
pub fn from_prompt(p: &mut Prompt, f: Func, first: bool) -> Outcome {
    let mut q = Prompt::new(&p.label, "", |_, _| None);
    q.text = std::mem::take(&mut p.text);
    q.pos = p.pos;
    q.first_key = false;
    q.on_done = p.on_done.take();
    q.replace_on_type = p.replace_on_type;
    q.codes = p.codes;
    q.alt_letters = p.alt_letters;
    let what = match f {
        Func::Setup => What::Opts(None),
        Func::DateOutline if crate::dlg::extras() => What::Pick(Pick::new(true)),
        _ if crate::srchmenu51::menu(f).is_some() && !crate::dlg::on() => What::Menu(crate::srchmenu51::menu(f).unwrap()),
        f => What::Pick(Pick::new(f == Func::DateOutline)),
    };
    Outcome::Replace(Box::new(OverPrompt { clear: first && p.replace_on_type, prompt: Some(q), what }))
}

impl OverPrompt {
    fn back(&mut self, insert: Option<&str>) -> Outcome {
        let mut p = self.prompt.take().unwrap();
        if let Some(s) = insert {
            if self.clear {
                p.text.clear();
                p.pos = 0;
            }
            for c in s.chars() {
                p.text.insert(p.pos, c);
                p.pos += 1;
            }
        } else if self.clear {
            // (nothing picked: the next key still replaces the suggestion)
            p.first_key = true;
        }
        Outcome::Replace(p)
    }
    fn picked(&mut self, r: Picked) -> Outcome {
        match r {
            Picked::Keep => Outcome::Keep,
            Picked::Cancel => self.back(None),
            Picked::Insert(s) => self.back(Some(&s)),
        }
    }
}

impl Screen for OverPrompt {
    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        match &mut self.what {
            What::Pick(p) => {
                let r = p.input(i);
                self.picked(r)
            }
            // (a key that is no choice: the menu goes, the key is lost, as
            // measured on 5.1)
            What::Menu(m) => {
                use crate::srchmenu51::Go;
                let go = if let Input::Char(c) = i { m.pick(*c) } else { None };
                match go {
                    Some(Go::M(sub)) => {
                        self.what = What::Menu(sub);
                        Outcome::Keep
                    }
                    Some(Go::C(name)) => self.back(Some(&format!("[{name}]"))),
                    Some(Go::A(a)) => {
                        let (on, off) = (format!("[{}]", a.mnemonic()), format!("[{}]", a.mnemonic().to_lowercase()));
                        let text: String = self.prompt.as_ref().map(|p| p.text.iter().collect()).unwrap_or_default();
                        let is_on = !self.clear && text.matches(&on).count() > text.matches(&off).count();
                        self.back(Some(if is_on { &off } else { &on }))
                    }
                    Some(Go::No) | None => self.back(None),
                }
            }
            What::Opts(Some(f)) => {
                match i {
                    Input::Char(c) if c.is_ascii_digit() => {
                        f.key(i);
                    }
                    Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => {
                        let mut o = opts();
                        o.limit = f.string().parse().unwrap_or(0);
                        set_opts(o);
                        self.what = What::Opts(None);
                    }
                    _ => {
                        f.key(i);
                    }
                }
                Outcome::Keep
            }
            What::Opts(None) => {
                let mut o = opts();
                match i {
                    Input::Char(c) => match c.to_ascii_lowercase() {
                        '1' | 'c' => o.case = !o.case,
                        '2' | 'w' => o.whole = !o.whole,
                        '3' | 'l' => self.what = What::Opts(Some(Field::new(&if o.limit > 0 { o.limit.to_string() } else { String::new() }, true))),
                        '0' => return self.back(None),
                        _ => {}
                    },
                    Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc | Func::Setup) => return self.back(None),
                    _ => {}
                }
                set_opts(o);
                Outcome::Keep
            }
        }
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, double: bool) -> Outcome {
        match &mut self.what {
            What::Pick(p) => {
                let r = p.select(n, double);
                self.picked(r)
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if let Some(p) = &self.prompt {
            p.draw(wp, g);
        }
        match &self.what {
            What::Pick(p) => p.draw(wp, g),
            What::Menu(m) => m.draw(wp, g),
            What::Opts(edit) => {
                let (o, row, st) = (opts(), g.rows - 1, wp.theme.normal);
                g.fill_row(row, 0, g.cols, ' ', st);
                let yn = |b: bool| if b { "Yes" } else { "No" };
                let limit = match edit {
                    Some(f) => f.string(),
                    None if o.limit > 0 => o.limit.to_string(),
                    None => "None".into(),
                };
                let mut c = 0;
                for (k, label) in [format!("Case Sensitive: {}", yn(o.case)), format!("Whole Words Only: {}", yn(o.whole)), format!("Limit Number of Matches: {limit}")].iter().enumerate() {
                    c = g.text(c, row, &(k + 1).to_string(), wp.theme.bold);
                    c = g.text(c, row, &format!(" {label}"), st);
                    if k == 2 && edit.is_some() {
                        g.cursor = Some((c, row));
                    }
                    c = g.text(c, row, "; ", st);
                }
                if edit.is_none() {
                    let c = g.text(c.saturating_sub(2), row, ": ", st);
                    let e = g.text(c, row, "0", wp.theme.bold);
                    g.cursor = Some((e - 1, row));
                }
            }
        }
    }
}
