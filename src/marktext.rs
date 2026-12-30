//! Mark Text (Alt-F5): tables of contents, lists, indexes, tables of
//! authorities, cross-references and master documents — marking, defining
//! and generating, as in WordPerfect 5.1.
//!
//! Generation fills the text between each `[Def Mark]` and its `[End Def]`
//! with entries and real page numbers taken from the layout, and updates
//! every `[Ref]` code.  Because the inserted text can move pages, it is
//! repeated until the result no longer changes (WP's "passes").

use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::layout::Layout;
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

// ================================================================ engine

/// Page-number style names (Mark Text definitions).
pub const STYLE_NAMES: [&str; 5] = ["No page number", "Page # follows entry", "(Page #) follows entry", "Flush right", "Flush right with leader"];

#[derive(Debug, Default, Clone, PartialEq)]
pub struct GenStats {
    /// Definitions ([Def Mark]) filled.
    pub regions: usize,
    /// Cross-references updated.
    pub refs: usize,
    /// Reference names without a target.
    pub unresolved: Vec<String>,
    pub passes: usize,
}

fn is_def(e: &El) -> bool {
    matches!(e, El::Code(Code::Mark(Mark::DefToc { .. } | Mark::DefList { .. } | Mark::DefIndex { .. } | Mark::DefToA { .. })))
}

fn is_end_def(e: &El) -> bool {
    matches!(e, El::Code(Code::Mark(Mark::EndDef)))
}

/// Printed page number of every element (honouring `[Pg Num:n]`).
#[allow(dead_code)] // tests
pub fn printed_pages(doc: &Document, lay: &Layout) -> Vec<i64> {
    pages_of(doc, lay).into_iter().map(|p| p.1 % ROMAN).collect()
}

/// A page number in roman numerals (`[Pg Num:iv]`) is kept as the number
/// and this: it shows as `iv`, and it never makes a row with others.
const ROMAN: i64 = 1 << 40;

/// A page number as it prints: `4`, `iv`.
fn page_text(x: i64) -> String {
    if x >= ROMAN { crate::fmt::roman((x - ROMAN).clamp(0, u32::MAX as i64) as u32) } else { x.to_string() }
}

/// The page number of every element as `page_text` shows it.
fn shown_pages(doc: &Document, lay: &Layout) -> Vec<i64> {
    pages_of(doc, lay).into_iter().map(|p| p.1).collect()
}

/// The page of every element: which page of the document it is, and the
/// number that prints on it.
type PageNo = (i64, i64);
fn pages_of(doc: &Document, lay: &Layout) -> Vec<PageNo> {
    let n = doc.els.len();
    let mut out = vec![(1i64, 1i64); n + 1];
    let mut off: i64 = 0;
    let mut roman = false;
    for line in &lay.lines {
        for k in line.start..line.end.min(n) {
            match &doc.els[k] {
                El::Code(Code::PageNumber(p)) => (off, roman) = (*p as i64 - line.page as i64, false),
                El::Code(Code::Fmt(crate::fmt::Fmt::PgNumRoman(p))) => (off, roman) = (*p as i64 - line.page as i64, true),
                _ => {}
            }
            out[k] = (line.page as i64, line.page as i64 + off + if roman { ROMAN } else { 0 });
        }
    }
    if n > 0 {
        out[n] = out[n - 1];
    }
    out
}

/// Text of marked elements: characters, spaces for tabs/returns.
fn plain_of(els: &[El]) -> String {
    let mut s = String::new();
    for e in els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HardSpace | Code::HRt | Code::Tab | Code::Indent | Code::DblIndent | Code::HPg) => s.push(' '),
            El::Code(Code::HardHyphen) => s.push('-'),
            _ => {}
        }
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn text_els(s: &str) -> Vec<El> {
    Document::from_text(s).els
}

/// The page numbers of an entry: three pages or more in a row as `1-3`,
/// the others one by one (`1, 2`), as in 5.1.  They stand in the order of
/// the document; only pages that follow each other in it make a row (5.1,
/// measured, with the numbers starting again: `2, 3, 1, 3, 4`).  Roman
/// numbers are never joined (5.1, measured: `1000-1002, iv, v, vi`).
fn pages_str(p: &BTreeSet<PageNo>) -> String {
    let mut runs: Vec<(i64, i64)> = vec![];
    let mut before = None;
    for &(at, x) in p {
        match runs.last_mut() {
            Some(r) if x < ROMAN && before == Some((at - 1, x - 1)) => r.1 = x,
            _ => runs.push((x, x)),
        }
        before = Some((at, x));
    }
    let one = |&(a, b): &(i64, i64)| match b - a {
        0 => page_text(a),
        1 => format!("{a}, {b}"),
        _ => format!("{a}-{b}"),
    };
    runs.iter().map(one).collect::<Vec<_>>().join(", ")
}

// ---- the full form of an authority
//
// It is a text with codes (indents, attributes …), kept as a string: the
// codes that count are characters of their own in it, from the block
// U+FDD0..U+FDEF that is never text.

// (the margin release makes the hanging indent of an entry: an indent,
// then back to the margin for the first line)
const FULL_CODES: [Code; 5] = [Code::Indent, Code::DblIndent, Code::Center, Code::FlushRight, Code::MarRel];
const FULL_ATTRS: [Attr; 8] = [Attr::Bold, Attr::Underline, Attr::DblUnderline, Attr::Italic, Attr::SmallCaps, Attr::Superscript, Attr::Subscript, Attr::Shadow];
const FULL_CODE: u32 = 0xFDD0;
const FULL_ON: u32 = 0xFDD8;
const FULL_OFF: u32 = 0xFDE0;

/// A text with codes as the full form of an authority.
pub fn full_text(els: &[El]) -> String {
    let sign = |base: u32, k: usize| char::from_u32(base + k as u32);
    let mut s = String::new();
    let mut open: Vec<Attr> = vec![];
    for e in els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HRt | Code::HPg) => s.push('\n'),
            El::Code(Code::Tab) => s.push('\t'),
            El::Code(Code::HardSpace) => s.push('\u{a0}'),
            El::Code(Code::HardHyphen) => s.push('-'),
            El::Code(Code::AttrOn(a)) => {
                if let Some(k) = FULL_ATTRS.iter().position(|x| x == a) {
                    open.push(*a);
                    s.extend(sign(FULL_ON, k));
                }
            }
            // (the end of an attribute that began in front of the text: nothing)
            El::Code(Code::AttrOff(a)) => {
                if let Some(o) = open.iter().rposition(|x| x == a) {
                    open.remove(o);
                    s.extend(FULL_ATTRS.iter().position(|x| x == a).and_then(|k| sign(FULL_OFF, k)));
                }
            }
            El::Code(c) => s.extend(FULL_CODES.iter().position(|x| x == c).and_then(|k| sign(FULL_CODE, k))),
        }
    }
    // (an attribute still on ends with the text)
    s.extend(open.iter().rev().filter_map(|a| FULL_ATTRS.iter().position(|x| x == a).and_then(|k| sign(FULL_OFF, k))));
    s
}

/// The full form as text with codes.
pub fn full_els(s: &str) -> Vec<El> {
    s.chars()
        .filter_map(|c| {
            let u = c as u32;
            Some(match u {
                FULL_CODE..=0xFDD7 => El::Code(FULL_CODES.get((u - FULL_CODE) as usize)?.clone()),
                FULL_ON..=0xFDDF => El::Code(Code::AttrOn(FULL_ATTRS[(u - FULL_ON) as usize])),
                FULL_OFF..=0xFDE7 => El::Code(Code::AttrOff(FULL_ATTRS[(u - FULL_OFF) as usize])),
                _ => match c {
                    '\n' => El::Code(Code::HRt),
                    '\t' => El::Code(Code::Tab),
                    c => El::Ch(c),
                },
            })
        })
        .collect()
}

/// The full form without its codes (an indent as a space).
pub fn full_plain(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c as u32 {
            0xFDD0..=0xFDD3 => Some(' '),
            0xFDD4..=0xFDEF => None,
            _ => Some(c),
        })
        .collect()
}

/// The page-number part after an entry, by style (0..4), as 5.1 writes it
/// (measured): two spaces and the number; a space and the number in
/// parentheses; `[Flsh Rgt]` and the number; `[Flsh Rgt]` with dot leader,
/// in a table of contents and a list (`gap`) two spaces before the number,
/// which end the dots.
fn page_part(style: u8, pages: &str, gap: bool) -> Vec<El> {
    if pages.is_empty() {
        return vec![];
    }
    let mut out = vec![];
    match style {
        0 => {}
        1 => out.extend(text_els(&format!("  {pages}"))),
        2 => out.extend(text_els(&format!(" ({pages})"))),
        3 => {
            out.push(El::Code(Code::FlushRight));
            out.extend(text_els(pages));
        }
        _ => {
            // (a table of contents and a list: the number stands at the
            // right in three columns, `  1`, ` 10`, `100`, `1000`, ` iv`,
            // measured; an index and a table of authorities, and flush
            // right without the dots, have the number alone)
            out.push(El::Code(Code::FlushRightDot));
            out.extend(text_els(&if gap { format!("{pages:>3}") } else { pages.to_string() }));
        }
    }
    out
}

#[derive(Default)]
struct Collected {
    /// (level, text, page) — ToC
    toc: Vec<(u8, String, i64)>,
    /// list number → (text, page)
    lists: BTreeMap<u8, Vec<(String, i64)>>,
    /// (heading, subheading, page)
    index: Vec<(String, String, PageNo)>,
    /// key (lower-case short form) → (section, full form)
    authorities: HashMap<String, (u8, String)>,
    /// (key, page)
    toa_refs: Vec<(String, PageNo)>,
    /// key → the short form as typed
    toa_short: BTreeMap<String, String>,
    /// target name → element index (a note index if the target is inside a note)
    targets: HashMap<String, usize>,
    /// the targets that stand inside a note
    in_note: std::collections::HashSet<String>,
}

fn find_targets(els: &[El], at: Option<usize>, out: &mut HashMap<String, usize>, in_note: &mut std::collections::HashSet<String>) {
    for (i, e) in els.iter().enumerate() {
        match e {
            El::Code(Code::Mark(Mark::Target { name })) => {
                if !out.contains_key(name) {
                    out.insert(name.clone(), at.unwrap_or(i));
                    if at.is_some() {
                        in_note.insert(name.clone());
                    }
                }
            }
            El::Code(Code::Note { els: nels, .. }) if at.is_none() => find_targets(nels, Some(i), out, in_note),
            _ => {}
        }
    }
}

/// The marks of a text; `page` (None: skipped) by its element.  Those in
/// a note count as standing where the note does (as in 5.1).
fn collect_marks(els: &[El], page: &dyn Fn(usize) -> Option<PageNo>, c: &mut Collected) {
    let n = els.len();
    for i in 0..n {
        let Some(pg) = page(i) else { continue };
        if let El::Code(Code::Note { els: note, .. }) = &els[i] {
            collect_marks(note, &|_| Some(pg), c);
        }
        let El::Code(Code::Mark(m)) = &els[i] else { continue };
        match m {
            Mark::Begin { list, n: lv } => {
                let end = (i + 1..n).find(|&j| matches!(&els[j], El::Code(Code::Mark(Mark::End { list: l2, n: n2 })) if l2 == list && n2 == lv));
                let Some(j) = end else { continue };
                // (a blank at the end of what was marked stays, as in 5.1,
                // measured: the dots or the number begin one column on)
                let mut text = plain_of(&els[i + 1..j]);
                if !text.is_empty() && matches!(els[j - 1], El::Ch(' ')) {
                    text.push(' ');
                }
                if *list {
                    c.lists.entry(*lv).or_default().push((text, pg.1));
                } else {
                    c.toc.push((*lv, text, pg.1));
                }
            }
            Mark::Index { heading, sub } => c.index.push((heading.clone(), sub.clone(), pg)),
            Mark::ToA { section, short, full } => {
                let shown = if short.trim().is_empty() { full_plain(full).trim().to_string() } else { short.trim().to_string() };
                let key = shown.to_lowercase();
                if *section > 0 {
                    // (a full form without text: the short form stands for it)
                    let full = if full_plain(full).trim().is_empty() { shown.clone() } else { full.clone() };
                    c.authorities.entry(key.clone()).or_insert((*section, full));
                }
                c.toa_short.entry(key.clone()).or_insert(shown);
                c.toa_refs.push((key, pg));
            }
            _ => {}
        }
    }
}

fn collect(doc: &Document, pages: &[PageNo], in_region: &[bool], conc: &[String]) -> Collected {
    let els = &doc.els;
    let mut c = Collected::default();
    collect_marks(els, &|i| (!in_region[i]).then(|| pages[i]), &mut c);
    find_targets(els, None, &mut c.targets, &mut c.in_note);
    // concordance phrases: every occurrence in the text is an index entry
    if !conc.is_empty() {
        let mut chars: Vec<(char, usize)> = vec![];
        for (i, e) in els.iter().enumerate() {
            if in_region[i] {
                chars.push(('\n', i));
                continue;
            }
            match e {
                El::Ch(ch) => chars.push((ch.to_lowercase().next().unwrap_or(*ch), i)),
                El::Code(Code::HardSpace | Code::HRt | Code::Tab | Code::Indent | Code::DblIndent) => chars.push((' ', i)),
                _ => {}
            }
        }
        for phrase in conc {
            let p: Vec<char> = phrase.trim().to_lowercase().chars().collect();
            if p.is_empty() {
                continue;
            }
            let mut k = 0;
            while k + p.len() <= chars.len() {
                let hit = (0..p.len()).all(|q| chars[k + q].0 == p[q])
                    && (k == 0 || !chars[k - 1].0.is_alphanumeric())
                    && chars.get(k + p.len()).is_none_or(|x| !x.0.is_alphanumeric());
                if hit {
                    c.index.push((phrase.trim().to_string(), String::new(), pages[chars[k].1]));
                    k += p.len();
                } else {
                    k += 1;
                }
            }
        }
    }
    c
}

/// The entries of a table of contents (or of a list: one level), with the
/// codes 5.1 generates (measured): an entry of level L is
/// `[→Indent←]`, L-1 times `[→Indent]`, `[←Mar Rel]`, its text and the
/// page part: the first line stands at its level, the lines after it one
/// tab stop further in, and none comes nearer to the right margin than
/// one tab stop, which leaves the page numbers a column of their own.
/// The last level in wrapped format is one paragraph for the entries that
/// follow each other, `[→Indent←]` alone in front.  A table of contents
/// has an empty line before every entry of the first level.
fn toc_els(levels: u8, wrap_last: bool, styles: &[u8; 5], entries: &[(u8, String, i64)], list: bool) -> Vec<El> {
    let mut out = vec![];
    let mut k = 0;
    while k < entries.len() {
        let (lv, text, pg) = &entries[k];
        if *lv == 0 || *lv > levels {
            k += 1;
            continue;
        }
        let style = styles[(*lv as usize - 1).min(4)];
        if *lv == 1 && !list {
            out.push(El::Code(Code::HRt));
        }
        out.push(El::Code(Code::DblIndent));
        if wrap_last && levels > 1 && *lv == levels {
            for _ in 2..*lv {
                out.push(El::Code(Code::Indent));
            }
            let mut first = true;
            while k < entries.len() && entries[k].0 == levels {
                if !first {
                    out.extend(text_els("; "));
                }
                out.extend(text_els(&entries[k].1));
                out.extend(page_part(style.min(2), &page_text(entries[k].2), true));
                first = false;
                k += 1;
            }
            out.push(El::Code(Code::HRt));
            continue;
        }
        for _ in 1..*lv {
            out.push(El::Code(Code::Indent));
        }
        out.push(El::Code(Code::MarRel));
        out.extend(text_els(text));
        out.extend(page_part(style, &page_text(*pg), true));
        out.push(El::Code(Code::HRt));
        k += 1;
    }
    out
}

/// The page numbers of an index entry in parentheses: 5.1 puts every
/// number or range in its own (`(1), (2), (4-6)`, measured).
fn pages_in_parens(pages: &str) -> String {
    pages.split(", ").map(|p| format!("({p})")).collect::<Vec<_>>().join(", ")
}

/// The entries of an index with the codes 5.1 generates (measured): a
/// heading is `[→Indent][→Indent←][←Mar Rel][←Mar Rel]` and its text, at
/// the margin, a subheading the same with one `[←Mar Rel]`, at the first
/// tab stop; the lines either runs over to stand at the second.
fn index_els(style: u8, entries: &[(String, String, PageNo)]) -> Vec<El> {
    // heading (lower) → (shown heading, pages, sub (lower) → (shown, pages))
    type Subs = BTreeMap<String, (String, BTreeSet<PageNo>)>;
    let mut h: BTreeMap<String, (String, BTreeSet<PageNo>, Subs)> = BTreeMap::new();
    for (head, sub, pg) in entries {
        if head.trim().is_empty() {
            continue;
        }
        let e = h.entry(head.trim().to_lowercase()).or_insert_with(|| (head.trim_start().to_string(), BTreeSet::new(), BTreeMap::new()));
        if sub.trim().is_empty() {
            e.1.insert(*pg);
        } else {
            e.2.entry(sub.trim().to_lowercase()).or_insert_with(|| (sub.trim().to_string(), BTreeSet::new())).1.insert(*pg);
        }
    }
    let part = |p: &BTreeSet<PageNo>| {
        let s = pages_str(p);
        if style == 2 {
            text_els(&format!(" {}", pages_in_parens(&s))).into_iter().filter(|_| !s.is_empty()).collect()
        } else {
            page_part(style, &s, false)
        }
    };
    let mut out = vec![];
    for (_, (shown, pages, subs)) in h {
        out.extend([El::Code(Code::Indent), El::Code(Code::DblIndent), El::Code(Code::MarRel), El::Code(Code::MarRel)]);
        out.extend(text_els(&shown));
        out.extend(part(&pages));
        out.push(El::Code(Code::HRt));
        for (_, (s, p)) in subs {
            out.extend([El::Code(Code::Indent), El::Code(Code::DblIndent), El::Code(Code::MarRel)]);
            out.extend(text_els(&s));
            out.extend(part(&p));
            out.push(El::Code(Code::HRt));
        }
    }
    out
}

/// The entries of a table of authorities.  `first`: the first table in the
/// document, which also shows the short forms no full form belongs to,
/// with an asterisk (as in 5.1).
fn toa_els(section: u8, (dots, underline, blank): (bool, bool, bool), first: bool, c: &Collected) -> Vec<El> {
    let mut list: Vec<(&String, String)> = c.authorities.iter().filter(|(_, (s, _))| *s == section).map(|(k, (_, f))| (k, f.clone())).collect();
    if first {
        list.extend(c.toa_short.iter().filter(|(k, s)| !s.is_empty() && !c.authorities.contains_key(*k)).map(|(k, s)| (k, format!("*{s}"))));
    }
    list.sort_by_key(|(k, f)| (full_plain(f).trim().to_lowercase(), *k));
    let mut out = vec![];
    for (key, full) in list {
        let pages: BTreeSet<PageNo> = c.toa_refs.iter().filter(|(k, _)| k == key).map(|(_, p)| *p).collect();
        let mut text = full_els(&full);
        // (returns and spaces at its end would part the page numbers from it)
        while let Some(k) = text.iter().rposition(|e| !matches!(e, El::Code(Code::AttrOff(_)))) {
            if !matches!(text[k], El::Ch(' ') | El::Code(Code::HRt | Code::Tab)) {
                break;
            }
            text.remove(k);
        }
        if !underline {
            text.retain(|e| !matches!(e, El::Code(Code::AttrOn(Attr::Underline | Attr::DblUnderline) | Code::AttrOff(Attr::Underline | Attr::DblUnderline))));
        }
        out.extend(text);
        out.extend(page_part(if dots { 4 } else { 3 }, &pages_str(&pages), false));
        out.push(El::Code(Code::HRt));
        if blank {
            out.push(El::Code(Code::HRt));
        }
    }
    out
}

/// What a reference to a paragraph number shows, as 5.1 writes it
/// (measured with the four definitions of its screen): the numbers of the
/// levels down to the paragraph's own, each as its level shows it, one
/// behind the other, without the full stop at the end (`I.A.1` for the
/// third level of an outline, `1.a.i.(1)(a)` for the fifth of Paragraph,
/// `1.1.1` of Legal, the bullets in a row).
fn par_ref_text(num: &crate::styles::Numberer, level: u8) -> String {
    let c = num.counters();
    let mut s: String = (0..level.clamp(1, 8) as usize).filter_map(|k| num.def.levels.get(k).map(|l| crate::styles::level_own(l, k + 1, c[k].max(1)))).collect();
    if s.ends_with('.') {
        s.pop();
    }
    s
}

/// What the references of a document are tied to, found once for a pass.
struct RefSources {
    /// (element, text) of every paragraph number, in order
    pars: Vec<(usize, String)>,
    /// per kind of box: (element, the number in its caption style)
    boxes: [Vec<(usize, String)>; 5],
}

impl RefSources {
    fn of(doc: &Document) -> RefSources {
        let pars = crate::styles::par_numbers(doc).into_iter().map(|(at, lvl, num)| (at, par_ref_text(&num, lvl))).collect();
        let boxes = crate::gfx::BoxKind::ALL.map(|kind| {
            crate::gfx::boxes_of(doc, kind)
                .into_iter()
                .map(|(at, num)| (at, plain_of(&crate::gfx::style_els(&crate::gfx::opts_before(&doc.els, at, kind).cap_style, &num))))
                .collect()
        });
        RefSources { pars, boxes }
    }
}

/// The last of `list` at or before the element `t`.
fn last_before(list: &[(usize, String)], t: usize) -> Option<String> {
    let k = list.partition_point(|(at, _)| *at <= t);
    k.checked_sub(1).map(|k| list[k].1.clone())
}

/// What a reference shows.  As in 5.1 (measured, round 2.0.14): a number
/// of a paragraph, a note or a box is that of the last one at or before
/// the target; with none before it, the reference stays `?`.
fn ref_value(doc: &Document, lay: &Layout, pages: &[i64], c: &Collected, src: &RefSources, name: &str, kind: u8) -> Option<String> {
    let t = *c.targets.get(name)?;
    let els = &doc.els;
    match kind {
        0 => Some(page_text(pages[t])),
        // (6.x) the secondary page, chapter or volume number at the target
        9..=11 => {
            let page_of = |k: usize| lay.lines[lay.line_of(k)].page;
            Some(crate::fmt::NumState::at(doc, t, page_of).text(kind - 8, page_of(t)))
        }
        // (a target in a note has no paragraph number: 5.1 leaves `?`)
        1 if c.in_note.contains(name) => None,
        1 => last_before(&src.pars, t),
        2 | 3 => {
            let nk = if kind == 2 { NoteKind::Foot } else { NoteKind::End };
            let best = els[..=t.min(els.len().saturating_sub(1))].iter().rposition(|e| matches!(e, El::Code(Code::Note { kind: k, .. }) if *k == nk))?;
            lay.note_nums.get(&best).map(|n| n.to_string())
        }
        _ => last_before(&src.boxes[(kind as usize - 4).min(4)], t),
    }
}

/// One generation pass: the new element stream.
fn generate_once(doc: &Document, lay: &Layout, conc: &HashMap<String, Vec<String>>, stats: &mut GenStats) -> Vec<El> {
    let els = &doc.els;
    let n = els.len();
    let pages = shown_pages(doc, lay);
    let mut regions: Vec<(usize, Option<usize>)> = vec![];
    let mut in_region = vec![false; n];
    for i in 0..n {
        if !is_def(&els[i]) {
            continue;
        }
        let mut end = None;
        for j in i + 1..n {
            if is_def(&els[j]) {
                break;
            }
            if is_end_def(&els[j]) {
                end = Some(j);
                break;
            }
        }
        if let Some(e) = end {
            for r in in_region.iter_mut().take(e).skip(i + 1) {
                *r = true;
            }
        }
        regions.push((i, end));
    }
    let phrases: Vec<String> = els
        .iter()
        .filter_map(|e| match e {
            El::Code(Code::Mark(Mark::DefIndex { concordance, .. })) if !concordance.is_empty() => conc.get(concordance).cloned(),
            _ => None,
        })
        .flatten()
        .collect();
    let c = collect(doc, &pages_of(doc, lay), &in_region, &phrases);
    *stats = GenStats { passes: stats.passes, ..Default::default() };
    let has_refs = els.iter().any(|e| matches!(e, El::Code(Code::Mark(Mark::Ref { kind: 1 | 4..=8, .. }))));
    let src = if has_refs { RefSources::of(doc) } else { RefSources { pars: vec![], boxes: Default::default() } };
    let mut out = Vec::with_capacity(n + 64);
    let mut i = 0;
    let mut ri = 0;
    while i < n {
        if let Some(&(d, e)) = regions.get(ri).filter(|r| r.0 == i) {
            ri += 1;
            stats.regions += 1;
            out.push(els[d].clone());
            let generated = match &els[d] {
                El::Code(Code::Mark(Mark::DefToc { levels, wrap_last, styles })) => toc_els(*levels, *wrap_last, styles, &c.toc, false),
                El::Code(Code::Mark(Mark::DefList { n: ln, style })) => {
                    let entries: Vec<(u8, String, i64)> = c.lists.get(ln).map(|v| v.iter().map(|(t, p)| (1, t.clone(), *p)).collect()).unwrap_or_default();
                    toc_els(1, false, &[*style; 5], &entries, true)
                }
                El::Code(Code::Mark(Mark::DefIndex { style, .. })) => index_els(*style, &c.index),
                El::Code(Code::Mark(Mark::DefToA { section, dots, underline, blank })) => {
                    let first = !els[..d].iter().any(|e| matches!(e, El::Code(Code::Mark(Mark::DefToA { .. }))));
                    toa_els(*section, (*dots, *underline, *blank), first, &c)
                }
                _ => vec![],
            };
            out.extend(generated);
            match e {
                Some(e) => i = e,
                None => {
                    out.push(El::Code(Code::Mark(Mark::EndDef)));
                    i = d + 1;
                }
            }
            continue;
        }
        match &els[i] {
            El::Code(Code::Mark(Mark::Ref { name, kind, text })) if !in_region[i] => {
                stats.refs += 1;
                let v = ref_value(doc, lay, &pages, &c, &src, name, *kind);
                if v.is_none() && !stats.unresolved.contains(name) {
                    stats.unresolved.push(name.clone());
                }
                let v = v.unwrap_or_else(|| "?".into());
                let _ = text;
                out.push(El::Code(Code::Mark(Mark::Ref { name: name.clone(), kind: *kind, text: v })));
            }
            e => out.push(e.clone()),
        }
        i += 1;
    }
    out
}

/// Generate tables, lists, indexes and cross-references.  `lay` lays out a
/// document; `conc` loads a concordance file (one phrase per line).
pub fn generate_with(doc: &mut Document, lay: &mut dyn FnMut(&Document) -> Layout, conc: &dyn Fn(&str) -> Option<Vec<String>>) -> GenStats {
    let mut conc_cache: HashMap<String, Vec<String>> = HashMap::new();
    for e in &doc.els {
        if let El::Code(Code::Mark(Mark::DefIndex { concordance, .. })) = e {
            if !concordance.is_empty() && !conc_cache.contains_key(concordance) {
                conc_cache.insert(concordance.clone(), conc(concordance).unwrap_or_default());
            }
        }
    }
    let mut stats = GenStats::default();
    for pass in 1..=6 {
        stats.passes = pass;
        let l = lay(doc);
        let new = generate_once(doc, &l, &conc_cache, &mut stats);
        if new == doc.els {
            break;
        }
        doc.els = new;
    }
    stats
}

/// Generate → 1: remove redline markings, delete strikeout text, and accept
/// tracked changes (insertions stay, deletions go).
pub fn remove_redline(els: &[El]) -> Vec<El> {
    let mut out = Vec::with_capacity(els.len());
    let mut strike = false;
    let mut deleted = false;
    for e in els {
        match e {
            El::Code(Code::AttrOn(Attr::Redline) | Code::AttrOff(Attr::Redline)) => {}
            El::Code(Code::AttrOn(Attr::Strikeout)) => strike = true,
            El::Code(Code::AttrOff(Attr::Strikeout)) => strike = false,
            El::Code(Code::RevOn { del, .. }) => deleted = *del,
            El::Code(Code::RevOff { .. }) => deleted = false,
            _ if strike || deleted => {}
            _ => out.push(e.clone()),
        }
    }
    out
}

/// A subdocument's text back from the master document (Condense with
/// Save) into its document `d`: its line styles are the subdocument's
/// own again (by name and look: `carry::adopt_into`; one the text now
/// uses and `d` lacks is added), and the Initial Codes that Expand put
/// in front of it are left out again.
pub fn sub_back(master: &Document, d: &mut Document, mut sub: Vec<El>) {
    crate::carry::adopt_into(d, &master.line_defs, &master.deco_defs, &mut sub);
    let ic = d.initial_codes.len();
    d.els = if ic > 0 && sub.len() >= ic && sub[..ic] == d.initial_codes[..] { sub[ic..].to_vec() } else { sub };
}

/// A subdocument about to be expanded into the master document in front:
/// the line and border styles its codes use come with them
/// (`carry::adopt`).
pub fn adopt_sub(wp: &mut Wp, d: &mut Document) {
    let (lines, decos) = (d.line_defs.clone(), d.deco_defs.clone());
    crate::carry::adopt(wp, &lines, &decos, &mut d.initial_codes);
    crate::carry::adopt(wp, &lines, &decos, &mut d.els);
}

/// Generate → 3: replace each `[Subdoc:FILE]` by the file's text between
/// `[Subdoc Start]` / `[Subdoc End]`.  Returns (expanded, errors).
pub fn expand_master(els: &[El], load: &dyn Fn(&str) -> Option<Document>) -> (Vec<El>, usize, Vec<String>) {
    let mut out = Vec::with_capacity(els.len());
    let mut n = 0;
    let mut errs = vec![];
    for e in els {
        if let El::Code(Code::Mark(Mark::Subdoc(f))) = e {
            match load(f) {
                Some(d) => {
                    out.push(El::Code(Code::Mark(Mark::SubdocStart(f.clone()))));
                    out.extend(d.initial_codes.iter().cloned());
                    out.extend(d.els);
                    out.push(El::Code(Code::Mark(Mark::SubdocEnd(f.clone()))));
                    n += 1;
                }
                None => {
                    errs.push(f.clone());
                    out.push(e.clone());
                }
            }
            continue;
        }
        out.push(e.clone());
    }
    (out, n, errs)
}

/// Generate → 4: collapse expanded subdocuments back into `[Subdoc]`
/// codes; `save` is called with each subdocument's text first (false: it
/// is not in its file, the subdocument stays expanded).
pub fn condense_master(els: &[El], save: &mut dyn FnMut(&str, &[El]) -> bool) -> (Vec<El>, usize) {
    let mut out = Vec::with_capacity(els.len());
    let mut n = 0;
    let mut i = 0;
    while i < els.len() {
        if let El::Code(Code::Mark(Mark::SubdocStart(f))) = &els[i] {
            let end = (i + 1..els.len()).find(|&j| matches!(&els[j], El::Code(Code::Mark(Mark::SubdocEnd(g))) if g == f));
            if let Some(j) = end.filter(|&j| save(f, &els[i + 1..j])) {
                out.push(El::Code(Code::Mark(Mark::Subdoc(f.clone()))));
                n += 1;
                i = j + 1;
                continue;
            }
        }
        out.push(els[i].clone());
        i += 1;
    }
    (out, n)
}

// ==================================================================== UI

pub(crate) fn path_for(wp: &Wp, name: &str) -> std::path::PathBuf {
    let p = std::path::Path::new(name.trim());
    if p.is_relative() {
        if let Some(dir) = wp.ed_ref().path.as_ref().and_then(|p| p.parent()) {
            let cand = dir.join(p);
            if cand.exists() || !wp.resolve_path(name).exists() {
                return cand;
            }
        }
    }
    wp.resolve_path(name)
}

fn mk(m: Mark) -> Code {
    Code::Mark(m)
}

fn ins(wp: &mut Wp, m: Mark) {
    wp.ed().insert_code(mk(m));
    wp.after_edit();
}

/// The word at (or just before) the cursor — default index heading.
pub(crate) fn word_at_cursor(wp: &Wp) -> String {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let isw = |k: usize| matches!(els.get(k), Some(El::Ch(c)) if c.is_alphanumeric() || *c == '-' || *c == '\'');
    let mut a = e.cursor.min(els.len());
    if !isw(a) && a > 0 && isw(a - 1) {
        a -= 1;
    }
    if !isw(a) {
        return String::new();
    }
    let mut s = a;
    while s > 0 && isw(s - 1) {
        s -= 1;
    }
    let mut t = a;
    while isw(t) {
        t += 1;
    }
    plain_of(&els[s..t])
}

/// Insert a paired mark around the block.
pub(crate) fn mark_block(wp: &mut Wp, list: bool, n: u8) {
    let e = wp.ed();
    let Some((s, t)) = e.block_range() else { return };
    e.block_anchor = None;
    e.cursor = t;
    e.insert_code(mk(Mark::End { list, n }));
    e.cursor = s;
    e.insert_code(mk(Mark::Begin { list, n }));
    e.cursor = t + 2;
    wp.after_edit();
}

fn index_prompts(default: String, at: Option<usize>) -> Next {
    let shown = default.clone();
    Some(Prompt::new("Index heading:", &shown, move |_wp, h| {
        let h = h?;
        let h = if h.trim().is_empty() { default.clone() } else { h };
        if h.trim().is_empty() {
            return None;
        }
        Some(Prompt::new("Subheading:", "", move |wp, s| {
            let s = s?;
            if let Some(at) = at {
                wp.ed().cursor = at;
            }
            ins(wp, Mark::Index { heading: h.trim().to_string(), sub: s.trim().to_string() });
            None
        }) as Box<dyn Screen>)
    }) as Box<dyn Screen>)
}

fn last_short_form(wp: &Wp) -> String {
    let e = wp.ed_ref();
    e.doc.els[..e.cursor.min(e.doc.els.len())]
        .iter()
        .rev()
        .find_map(|x| match x {
            El::Code(Code::Mark(Mark::ToA { short, .. })) => Some(short.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn short_form_prompt(default: String, at: usize, section: u8, full: String) -> Box<dyn Screen> {
    Prompt::new("Short Form:", &default, move |wp, s| {
        let s = s?;
        if s.trim().is_empty() && full.trim().is_empty() {
            return None;
        }
        let e = wp.ed();
        e.cursor = at.min(e.doc.els.len());
        ins(wp, Mark::ToA { section, short: s.trim().to_string(), full });
        None
    })
}

/// Alt-F5 with Block on: `Mark for: 1 ToC; 2 List; 3 Index; 4 ToA`, as in
/// 5.1.  What this program adds to the key works on a Block too (Accept
/// and Reject inside it, a link made of it): unless the extras are hidden,
/// two more choices lead there, with the Block kept.
fn block_menu(wp: &mut Wp) {
    let items: &[&str] = if crate::dlg::extras() { &["To~C", "~List", "~Index", "To~A", "~Track Changes", "~Bookmark/Link"] } else { &["To~C", "~List", "~Index", "To~A"] };
    wp.push(
        MenuLine::new(items, |wp, k| match k {
            4 => {
                crate::track::menu(wp);
                None
            }
            5 => Some(crate::docinfo::link_menu()),
            0 => Some(Prompt::new("ToC Level:", "", |wp, s| {
                let n: u8 = s?.trim().parse().ok().filter(|n| (1..=5).contains(n))?;
                mark_block(wp, false, n);
                None
            }) as Box<dyn Screen>),
            1 => Some(Prompt::new("List Number:", "", |wp, s| {
                let n: u8 = s?.trim().parse().ok().filter(|n| (1..=10).contains(n))?;
                mark_block(wp, true, n);
                None
            }) as Box<dyn Screen>),
            2 => {
                let e = wp.ed();
                let (s, _) = e.block_range()?;
                let text = plain_of(&e.block_els().unwrap_or_default());
                e.block_anchor = None;
                index_prompts(text, Some(s))
            }
            _ => {
                let e = wp.ed();
                let (s, _) = e.block_range()?;
                let block = e.block_els().unwrap_or_default();
                e.block_anchor = None;
                Some(Prompt::new("ToA Section Number (Press Enter for Short Form only):", "", move |wp, sec| {
                    let sec = sec?;
                    let text = plain_of(&block);
                    let short_default: String = text.chars().take(40).collect();
                    match sec.trim().parse::<u8>().ok().filter(|n| (1..=16).contains(n)) {
                        None if sec.trim().is_empty() => Some(short_form_prompt(short_default, s, 0, String::new())),
                        None => None,
                        Some(n) => {
                            // edit the full form (WP: "ToA Full Form" editing screen)
                            // (with its underlining, bold … and indents)
                            crate::subedit::open(wp, "ToA Full Form", full_els(&full_text(&block)), false, move |wp, els| {
                                let full = full_text(&els);
                                wp.push(short_form_prompt(short_default, s, n, full));
                            });
                            None
                        }
                    }
                }) as Box<dyn Screen>)
            }
        })
        .prefix("Mark for: "),
    );
}

/// Alt-F5.
pub fn menu(wp: &mut Wp) {
    if wp.ed_ref().block_anchor.is_some() {
        block_menu(wp);
        return;
    }
    if crate::dlg::on() {
        wp.push(menu62());
        return;
    }
    wp.push(MenuLine::new(
        &["Cross-~Ref", "~Subdoc", "~Index", "To~A Short Form", "~Define", "~Generate", "~Track Changes", "~Bookmark/Link"],
        mark_pick,
    ));
}

/// The Mark box of 6.x: 1 Mark Text, 2 Define, 3 Master Document,
/// 4 Generate, 5 Bookmark, 6 Hypertext, 7 Hidden Text, Compare Documents:
/// 8 Add Markings, 9 Remove Markings.  Track Changes is not in 6.x: a letter.
fn menu62() -> Box<dyn Screen> {
    MenuLine::new(
        &[
            "Mark ~Text...",
            "~Define...",
            "~Master Document...",
            "~Generate... (Tables, Indexes, Cross-References, etc.)",
            "~Bookmark...",
            "~Hypertext...",
            "H~idden Text...",
            "~Add Markings...",
            "~Remove Markings...",
            "Track ~Changes...",
        ],
        |wp, k| match k {
            // (6.2: Index, ToA Short Form, Edit ToA Full Form; Cross-Reference,
            // Cross-Reference Target, Both Reference & Target)
            0 => Some(MenuLine::new(&["~Index...", "ToA ~Short Form...", "Edit ToA ~Full Form...", "Cross-~Reference...", "Cross-Reference ~Target...", "~Both Reference & Target..."], |wp, k| match k {
                0 | 1 => mark_pick(wp, [2, 3][k]),
                2 => {
                    edit_full_form(wp);
                    None
                }
                _ => {
                    // (the choice of Mark Text: Cross-Reference made at once)
                    let mut s = cross_ref_screen();
                    match s.input(wp, &Input::Char(char::from(b'1' + (k - 3) as u8))) {
                        Outcome::Push(n) | Outcome::Replace(n) => Some(n),
                        _ => None,
                    }
                }
            }).title62("Mark Text") as Box<dyn Screen>),
            1 => mark_pick(wp, 4),
            2 => Some(MenuLine::new(&["~Expand", "~Condense", "~Subdocument..."], |wp, k| match k {
                0 => generate_pick(wp, 2),
                1 => generate_pick(wp, 3),
                _ => mark_pick(wp, 1),
            })
            .title62("Master Document") as Box<dyn Screen>),
            3 => generate_pick(wp, 4),
            4 => Some(crate::bookmarks::screen()),
            5 => Some(crate::hyper62::menu()),
            6 => {
                crate::extras::hidden_text(wp);
                None
            }
            7 => generate_pick(wp, 1),
            8 => generate_pick(wp, 0),
            _ => mark_pick(wp, 6),
        },
    )
    .title62("Mark")
    .keys62("123456789C")
}

/// Alt-F5, choice `k` of 5.1's menu line.
pub(crate) fn mark_pick(wp: &mut Wp, k: usize) -> Next {
    {
        match k {
            // as in 6.x, where Bookmark and Hypertext are on this key (also Ctrl-F5, 8)
            7 => Some(crate::docinfo::link_menu()),
            0 => Some(cross_ref_screen()),
            1 => Some(crate::fileprompt::FilePrompt::new(Prompt::new("Subdoc Filename:", "", |wp, s| {
                let s = s?;
                if !s.trim().is_empty() {
                    ins(wp, Mark::Subdoc(s.trim().to_string()));
                }
                None
            }), "subdoc").title("Include Subdocument").label62("Filename:") as Box<dyn Screen>),
            2 => index_prompts(word_at_cursor(wp), None),
            3 => {
                let d = last_short_form(wp);
                let at = wp.ed_ref().cursor;
                Some(short_form_prompt(d, at, 0, String::new()))
            }
            4 => Some(define_screen()),
            5 => Some(generate_screen()),
            _ => {
                crate::track::menu(wp);
                None
            }
        }
    }
}

// ------------------------------------------------- full-screen choices

/// A WP full-screen numbered menu ("Mark Text: Define" etc.).
pub struct ChoiceScreen {
    title: String,
    items: Vec<&'static str>,
    /// Rows between items (WP leaves a blank line).
    spacing: usize,
    on_pick: Option<Box<dyn FnOnce(&mut Wp, usize) -> Next>>,
    /// (6.x) the items, then Cancel (where it starts)
    focus: crate::dlg::Focus,
}

impl ChoiceScreen {
    pub fn new(title: &str, items: &[&'static str], f: impl FnOnce(&mut Wp, usize) -> Next + 'static) -> Box<ChoiceScreen> {
        Box::new(ChoiceScreen { title: title.into(), items: items.to_vec(), spacing: 2, on_pick: Some(Box::new(f)), focus: crate::dlg::Focus::new(items.len()) })
    }
}

fn mnemonic(item: &str) -> Option<char> {
    let k = item.find('~')?;
    item[k + 1..].chars().next().map(|c| c.to_ascii_lowercase())
}

impl Screen for ChoiceScreen {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // 6.x: Tab and the arrows move the focus, Enter or Space acts on it
        if crate::dlg::on() {
            if self.focus.key(i, self.items.len() + 1) {
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at < self.items.len() {
                let d = self.focus.at + 1;
                return self.input(wp, &Input::Char(char::from_digit(d as u32 % 10, 10).unwrap_or('0')));
            }
            if matches!(i, Input::Char(' ')) {
                return Outcome::Close;
            }
        }
        let pick = match i {
            Input::Char(c) if c.is_ascii_digit() => {
                let d = c.to_digit(10).unwrap() as usize;
                if d == 0 {
                    return Outcome::Close;
                }
                (d <= self.items.len()).then(|| d - 1)
            }
            // (5.1: Space goes back too)
            Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                self.items.iter().position(|it| mnemonic(it) == Some(lc))
            }
            Input::Func(Func::Enter | Func::Cancel | Func::Esc | Func::Exit) => return Outcome::Close,
            _ => None,
        };
        match pick {
            Some(k) => match (self.on_pick.take().unwrap())(wp, k) {
                Some(n) => Outcome::Replace(n),
                None => Outcome::Close,
            },
            // (5.1: a key that is no choice goes back as Space)
            None if crate::screens::leaves_51(i) => Outcome::Close,
            None => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            // the same choices in a box over the document
            use crate::dlg;
            let title = self.title.trim_start_matches("Mark Text: ");
            let w = (self.items.iter().map(|it| dlg::width(it)).max().unwrap_or(0) + 9).max(dlg::width(title) + 8).min(g.cols);
            let h = self.items.len() + 5;
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, title);
            for (k, it) in self.items.iter().enumerate() {
                let key = char::from_digit((k + 1) as u32 % 10, 10).unwrap_or('0');
                let c = g.text(x + 3, y + 1 + k, &format!("{key}. "), dlg::MN);
                dlg::label(g, c, y + 1 + k, it, self.focus.is(k));
                wp.hit(y + 1 + k, x + 1, x + w - 1, HitAction::Input(Input::Char(key)));
            }
            let cancel = self.focus.at >= self.items.len();
            dlg::button(wp, g, x + w - 11, y + h - 2, "Cancel", cancel, Input::Func(Func::Cancel));
            g.cursor = Some(if cancel { (x + w - 10, y + h - 2) } else { (x + 6, y + 1 + self.focus.at) });
            return;
        }
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, &self.title, wp.strong());
        for (k, it) in self.items.iter().enumerate() {
            let row = 2 + k * self.spacing;
            g.text_key(5, row, k + 1, st, wp.theme.bold);
            let end = g.text_mn(9, row, it, st, wp.theme.bold);
            wp.hit(row, 5, end, HitAction::Input(Input::Char(char::from_digit((k + 1) as u32 % 10, 10).unwrap_or('0'))));
        }
        let fr = g.rows - 1;
        let c = g.text(0, fr, "Selection: ", wp.strong());
        g.text(c, fr, "0", wp.strong());
        g.cursor = Some((c, fr));
    }
}

const STYLE_ITEMS: [&str; 5] =
    ["~No Page Numbers", "~Page Numbers Follow Entries", "~(Page Numbers) Follow Entries", "~Flush Right Page Numbers", "Flush Right Page Numbers with ~Leaders"];

/// Mark Text → Define.
fn define_screen() -> Box<dyn Screen> {
    ChoiceScreen::new(
        "Mark Text: Define",
        &["Define Table of ~Contents", "Define ~List", "Define ~Index", "Define Table of ~Authorities", "~Edit Table of Authorities Full Form"],
        |wp, k| match k {
            0 => Some(Box::new(TocDef { st: Rc::new(RefCell::new((1, false, [4; 5]))) }) as Box<dyn Screen>),
            1 => Some(Prompt::new("List Number (1-10):", "", |_wp, s| {
                let n: u8 = s?.trim().parse().ok().filter(|n| (1..=10).contains(n))?;
                Some(ChoiceScreen::new(&format!("List {n} Definition"), &STYLE_ITEMS, move |wp, k| {
                    ins(wp, Mark::DefList { n, style: k as u8 });
                    None
                }) as Box<dyn Screen>)
            }) as Box<dyn Screen>),
            2 => Some(crate::fileprompt::FilePrompt::new(Prompt::new("Concordance Filename (Enter=none):", "", |wp, s| {
                let s = s?.trim().to_string();
                if !s.is_empty() && !path_for(wp, &s).exists() {
                    wp.flash("Concordance file not found");
                }
                Some(ChoiceScreen::new("Index Definition", &STYLE_ITEMS, move |wp, k| {
                    ins(wp, Mark::DefIndex { style: k as u8, concordance: s });
                    None
                }) as Box<dyn Screen>)
            }), "concordance").title("Concordance File").label62("Filename:") as Box<dyn Screen>),
            3 => Some(Prompt::new("Section Number (1-16):", "1", |_wp, s| {
                let n: u8 = s?.trim().parse().ok().filter(|n| (1..=16).contains(n))?;
                Some(Box::new(ToADef { section: n, st: Rc::new(RefCell::new((true, false, true))) }) as Box<dyn Screen>)
            }) as Box<dyn Screen>),
            _ => {
                edit_full_form(wp);
                None
            }
        },
    )
}

/// Define → 5: edit the full form of the nearest preceding ToA mark.
pub(crate) fn edit_full_form(wp: &mut Wp) {
    let e = wp.ed_ref();
    let cur = e.cursor.min(e.doc.els.len());
    let found = e.doc.els[..cur].iter().rposition(|x| matches!(x, El::Code(Code::Mark(Mark::ToA { section, .. })) if *section > 0));
    let Some(idx) = found else {
        wp.flash("* Not found *");
        return;
    };
    let Some(El::Code(Code::Mark(Mark::ToA { full, .. }))) = e.doc.els.get(idx).cloned() else { return };
    crate::subedit::open(wp, "ToA Full Form", full_els(&full), false, move |wp, els| {
        let e = wp.ed();
        if let Some(El::Code(Code::Mark(Mark::ToA { full, .. }))) = e.doc.els.get_mut(idx) {
            *full = full_text(&els);
            e.modified = true;
            e.relayout();
        }
    });
}

/// "Table of Contents Definition".
struct TocDef {
    st: Rc<RefCell<(u8, bool, [u8; 5])>>,
}

fn level_style_menu(st: Rc<RefCell<(u8, bool, [u8; 5])>>, level: u8) -> Box<dyn Screen> {
    let (levels, wrap, _) = *st.borrow();
    let wrapped = wrap && levels > 1 && level == levels;
    let items: &[&str] = if wrapped { &["~None", "~Pg # Follows", "~(Pg #) Follows"] } else { &["~None", "~Pg # Follows", "~(Pg #) Follows", "~Flush Rt", "Flush Rt with ~Leader"] };
    MenuLine::new(items, move |_wp, k| {
        st.borrow_mut().2[level as usize - 1] = k as u8;
        if level < levels { Some(level_style_menu(st, level + 1)) } else { None }
    })
    .prefix(&format!("Level {level}: "))
}

impl Screen for TocDef {
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Char('1' | 'n' | 'N') => {
                let st = self.st.clone();
                let cur = st.borrow().0.to_string();
                Outcome::Push(Prompt::new("Number of Levels (1-5):", &cur, move |_wp, s| {
                    if let Some(n) = s.and_then(|s| s.trim().parse::<u8>().ok()).filter(|n| (1..=5).contains(n)) {
                        let mut b = st.borrow_mut();
                        b.0 = n;
                        if n == 1 {
                            b.1 = false;
                        }
                    }
                    None
                }))
            }
            Input::Char('2' | 'd' | 'D') => {
                if self.st.borrow().0 < 2 {
                    return Outcome::Keep;
                }
                let st = self.st.clone();
                let cur = st.borrow().1;
                Outcome::Push(YesNo::new("Display Last Level in Wrapped Format?", cur, move |_wp, y| {
                    let mut b = st.borrow_mut();
                    b.1 = y;
                    let l = b.0 as usize - 1;
                    if y && b.2[l] > 2 {
                        b.2[l] = 1;
                    }
                    None
                }))
            }
            Input::Char('3' | 'p' | 'P') => Outcome::Push(level_style_menu(self.st.clone(), 1)),
            // (5.1: Space as 0)
            Input::Char(' ') if !crate::dlg::on() => self.input(wp, &Input::Char('0')),
            Input::Func(Func::Exit) | Input::Func(Func::Enter) | Input::Char('0') => {
                let (levels, wrap_last, styles) = *self.st.borrow();
                ins(wp, Mark::DefToc { levels, wrap_last, styles });
                Outcome::Close
            }
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let (levels, wrap, styles) = *self.st.borrow();
        g.clear(st);
        g.text(0, 0, "Table of Contents Definition", wp.strong());
        let rows: [(usize, &str, char); 3] = [(2, "~Number of Levels", '1'), (4, "~Display Last Level in", '2'), (7, "~Page Numbering - Level 1", '3')];
        for (row, label, key) in rows {
            g.text_key(5, row, key, st, wp.theme.bold);
            let end = g.text_mn(9, row, label, st, wp.theme.bold);
            wp.hit(row, 5, end, HitAction::Input(Input::Char(key)));
        }
        g.text(11, 5, "Wrapped Format", st);
        g.text(44, 2, &levels.to_string(), wp.strong());
        g.text(44, 4, if wrap { "Yes" } else { "No" }, wp.strong());
        for l in 0..5usize {
            if l > 0 {
                g.text(26, 7 + l, &format!("Level {}", l + 1), st);
            }
            if l < levels as usize {
                g.text(44, 7 + l, STYLE_NAMES[styles[l] as usize % 5], wp.strong());
            }
        }
        let fr = g.rows - 1;
        let c = g.text(0, fr, "Selection: ", wp.strong());
        g.text(c, fr, "0", wp.strong());
        g.cursor = Some((c, fr));
    }
}

/// "Definition for Table of Authorities".
struct ToADef {
    section: u8,
    st: Rc<RefCell<(bool, bool, bool)>>,
}

impl Screen for ToADef {
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let labels = ["Dot Leaders?", "Underlining Allowed?", "Blank Line Between Authorities?"];
        match i {
            // (its number or its letter)
            Input::Char('1'..='3' | 'd' | 'u' | 'b' | 'D' | 'U' | 'B') => {
                let k = match i {
                    Input::Char('1' | 'd' | 'D') => 0,
                    Input::Char('2' | 'u' | 'U') => 1,
                    _ => 2,
                };
                let st = self.st.clone();
                let cur = { let b = st.borrow(); [b.0, b.1, b.2][k] };
                Outcome::Push(YesNo::new(labels[k], cur, move |_wp, y| {
                    let mut b = st.borrow_mut();
                    match k {
                        0 => b.0 = y,
                        1 => b.1 = y,
                        _ => b.2 = y,
                    }
                    None
                }))
            }
            // (5.1: Space as 0)
            Input::Char(' ') if !crate::dlg::on() => self.input(wp, &Input::Char('0')),
            Input::Func(Func::Exit) | Input::Func(Func::Enter) | Input::Char('0') => {
                let (dots, underline, blank) = *self.st.borrow();
                ins(wp, Mark::DefToA { section: self.section, dots, underline, blank });
                Outcome::Close
            }
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let (a, b, c) = *self.st.borrow();
        g.clear(st);
        g.text(0, 0, &format!("Definition for Table of Authorities {}", self.section), wp.strong());
        for (k, (label, v)) in [("~Dot Leaders", a), ("~Underlining Allowed", b), ("~Blank Line Between Authorities", c)].iter().enumerate() {
            let row = 2 + k * 2;
            g.text_key(5, row, k + 1, st, wp.theme.bold);
            let end = g.text_mn(9, row, label, st, wp.theme.bold);
            wp.hit(row, 5, end, HitAction::Input(Input::Char((b'1' + k as u8) as char)));
            g.text(44, row, if *v { "Yes" } else { "No" }, wp.strong());
        }
        let fr = g.rows - 1;
        let c = g.text(0, fr, "Selection: ", wp.strong());
        g.text(c, fr, "0", wp.strong());
        g.cursor = Some((c, fr));
    }
}

// ---------------------------------------------------------- cross-ref

const TIE_ITEMS: [&str; 5] = ["~Page Number", "Paragraph/~Outline Number", "~Footnote Number", "~Endnote Number", "~Graphics Box Number"];

/// Choose the reference type, then `then(kind)`.
fn tie_screen(then: impl FnOnce(&mut Wp, u8) -> Next + 'static) -> Box<dyn Screen> {
    // from 6.x: the secondary page, chapter and volume number
    let mut items = TIE_ITEMS.to_vec();
    if crate::dlg::extras() {
        items.extend(["~Secondary Page Number", "~Chapter Number", "~Volume Number"]);
    }
    ChoiceScreen::new("Tie Reference to:", &items, move |_wp, k| {
        if k < 4 {
            return then(_wp, k as u8);
        }
        if k > 4 {
            return then(_wp, 4 + k as u8);
        }
        Some(MenuLine::new(&["~Figure", "~Table Box", "Text ~Box", "~User Box", "~Equation"], move |wp, b| then(wp, 4 + b as u8)) as Box<dyn Screen>)
    })
}

fn kind_target_name(kind: u8) -> &'static str {
    ["target", "paragraph number", "footnote", "endnote", "figure", "table box", "text box", "user box", "equation", "target", "target", "target"].get(kind as usize).copied().unwrap_or("target")
}

fn cross_ref_screen() -> Box<dyn Screen> {
    ChoiceScreen::new(
        "Mark Text: Cross-Reference",
        &["Mark ~Reference", "Mark ~Target", "Mark ~Both Reference and Target"],
        |wp, k| match k {
            0 => Some(tie_screen(|_wp, kind| {
                Some(Prompt::new("Target Name:", "", move |wp, s| {
                    let s = s?.trim().to_string();
                    if !s.is_empty() {
                        ins(wp, Mark::Ref { name: s, kind, text: "?".into() });
                    }
                    None
                }) as Box<dyn Screen>)
            })),
            1 => {
                let d = last_target_name(wp);
                Some(Prompt::new("Target Name:", &d, |wp, s| {
                    let s = s?.trim().to_string();
                    if !s.is_empty() {
                        ins(wp, Mark::Target { name: s });
                    }
                    None
                }) as Box<dyn Screen>)
            }
            _ => Some(tie_screen(|wp, kind| {
                let orig = wp.ed_ref().cursor;
                Some(Box::new(MoveToTarget { orig, kind }) as Box<dyn Screen>)
            })),
        },
    )
}

fn last_target_name(wp: &Wp) -> String {
    wp.ed_ref()
        .doc
        .els
        .iter()
        .rev()
        .find_map(|x| match x {
            El::Code(Code::Mark(Mark::Ref { name, .. })) => Some(name.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Mark Both: the user moves the cursor to the target and presses Enter.
struct MoveToTarget {
    orig: usize,
    kind: u8,
}

impl Screen for MoveToTarget {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Enter) => {
                let (orig, kind) = (self.orig, self.kind);
                Outcome::Replace(Prompt::new("Target Name:", "", move |wp, s| {
                    let name = s?.trim().to_string();
                    if name.is_empty() {
                        return None;
                    }
                    let e = wp.ed();
                    let tpos = e.cursor.min(e.doc.els.len());
                    let orig = orig.min(e.doc.els.len());
                    let r = El::Code(mk(Mark::Ref { name: name.clone(), kind, text: "?".into() }));
                    let t = El::Code(mk(Mark::Target { name }));
                    if tpos >= orig {
                        e.doc.els.insert(tpos, t);
                        e.doc.els.insert(orig, r);
                        e.cursor = tpos + 2;
                    } else {
                        e.doc.els.insert(orig, r);
                        e.doc.els.insert(tpos, t);
                        e.cursor = tpos + 1;
                    }
                    e.modified = true;
                    e.relayout();
                    // show the value right away
                    generate_refs_only(wp);
                    wp.after_edit();
                    None
                }))
            }
            Input::Func(Func::Exit | Func::Cancel | Func::Esc) => {
                wp.ed().cursor = self.orig;
                wp.after_edit();
                Outcome::Close
            }
            other => {
                wp.edit_input(other.clone());
                Outcome::Keep
            }
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        g.text(0, row, &format!("Cross-Ref:  Move to {}; Press Enter.", kind_target_name(self.kind)), st);
    }
}

/// Update just the [Ref] values (no tables) — after Mark Both.
pub(crate) fn generate_refs_only(wp: &mut Wp) {
    let e = wp.ed();
    e.relayout();
    let pages = shown_pages(&e.doc, &e.layout);
    let n = e.doc.els.len();
    let c = collect(&e.doc, &pages_of(&e.doc, &e.layout), &vec![false; n], &[]);
    let mut vals = vec![];
    let src = RefSources::of(&e.doc);
    for (i, el) in e.doc.els.iter().enumerate() {
        if let El::Code(Code::Mark(Mark::Ref { name, kind, .. })) = el {
            vals.push((i, ref_value(&e.doc, &e.layout, &pages, &c, &src, name, *kind).unwrap_or_else(|| "?".into())));
        }
    }
    for (i, v) in vals {
        if let El::Code(Code::Mark(Mark::Ref { text, .. })) = &mut e.doc.els[i] {
            *text = v;
        }
    }
    e.relayout();
}

// ------------------------------------------------------------ generate

fn generate_screen() -> Box<dyn Screen> {
    ChoiceScreen::new(
        "Mark Text: Generate",
        &[
            "~Remove Redline Markings and Strikeout Text from Document",
            "~Compare Screen and Disk Documents and Add Redline and Strikeout",
            "~Expand Master Document",
            "C~ondense Master Document",
            "~Generate Tables, Indexes, Cross-References, etc.",
        ],
        generate_pick,
    )
}

/// Choice `k` of Mark Text: Generate.
pub(crate) fn generate_pick(wp: &mut Wp, k: usize) -> Next {
    {
        match k {
            0 => Some(YesNo::new("Delete redline markings and strikeout text?", false, |wp, y| {
                if y {
                    let e = wp.ed();
                    e.doc.els = remove_redline(&e.doc.els);
                    e.doc.normalize_attrs();
                    e.modified = true;
                    e.relayout();
                    wp.after_edit();
                }
                None
            }) as Box<dyn Screen>),
            1 => {
                let label = wp.doc_label();
                Some(crate::fileprompt::FilePrompt::new(Prompt::new("Other Document:", &label, |wp, s| {
                    let s = s?;
                    let p = wp.resolve_path(&s);
                    match crate::fileio::load(&p) {
                        Ok(old) => crate::track::compare_into_current(wp, &old),
                        Err(e) => wp.flash(&format!("ERROR: {e}")),
                    }
                    wp.after_edit();
                    None
                }), "document").title("Compare Documents").label62("Document on Disk:") as Box<dyn Screen>)
            }
            2 => {
                run_expand(wp)
            }
            3 => Some(YesNo::new("Save Subdocs?", true, |wp, y| {
                run_condense(wp, y);
                None
            }) as Box<dyn Screen>),
            _ => Some(YesNo::new("Existing tables, lists, and indexes will be replaced.  Continue?", true, |wp, y| {
                if y {
                    run_generate(wp);
                }
                None
            }) as Box<dyn Screen>),
        }
    }
}

fn load_sub(wp: &Wp, name: &str) -> Option<Document> {
    crate::fileio::load(&path_for(wp, name)).ok()
}

fn run_expand(wp: &mut Wp) -> Next {
    let els = wp.ed_ref().doc.els.clone();
    expand_from(wp, els, 0)
}

/// 3 Expand Master Document on `els` (the document's text, the codes up to
/// `from` looked at): the next subdocument that cannot be read is asked
/// about, as 5.1 does (measured): `Subdoc not found (Press Enter to skip):`
/// with its name; Enter leaves it out, another name takes the place of the
/// first in the document, Cancel leaves out this one and all behind it.
fn expand_from(wp: &mut Wp, mut els: Vec<El>, from: usize) -> Next {
    let missing = (from..els.len()).find_map(|k| match &els[k] {
        El::Code(Code::Mark(Mark::Subdoc(f))) if load_sub(wp, f).is_none() => Some((k, f.clone())),
        _ => None,
    });
    let Some((k, name)) = missing else {
        expand_until(wp, els, usize::MAX);
        return None;
    };
    let was = name.clone();
    Some(Prompt::for_file("Subdoc not found (Press Enter to skip):", &name, move |wp, s| {
        let Some(s) = s else {
            expand_until(wp, els, k);
            return None;
        };
        let s = s.trim();
        if s.is_empty() || s == was {
            return expand_from(wp, els, k + 1);
        }
        els[k] = El::Code(Code::Mark(Mark::Subdoc(s.to_string())));
        // (a name that is not there either is asked about again)
        expand_from(wp, els, k)
    }))
}

/// Expand the subdocuments of `els` in front of element `stop` that can be
/// read: the document's text, in one step for Undo.
fn expand_until(wp: &mut Wp, els: Vec<El>, stop: usize) {
    let mut loaded: HashMap<String, Document> = els
        .iter()
        .take(stop)
        .filter_map(|e| match e {
            El::Code(Code::Mark(Mark::Subdoc(f))) => load_sub(wp, f).map(|d| (f.clone(), d)),
            _ => None,
        })
        .collect();
    for d in loaded.values_mut() {
        adopt_sub(wp, d);
    }
    let stop = stop.min(els.len());
    let (mut out, n, errs) = expand_master(&els[..stop], &|f| loaded.get(f).cloned());
    out.extend_from_slice(&els[stop..]);
    let e = wp.ed();
    if n > 0 || out != e.doc.els {
        e.set_els(out);
        e.modified = true;
        wp.after_edit();
    }
    let left = if errs.is_empty() { String::new() } else { format!("; not found: {}", errs.join(", ")) };
    wp.flash(&format!("{n} subdocument(s) expanded{left}"));
}

/// The text `sub` of an expanded subdocument goes back into its file `p`.
pub(crate) fn save_sub(wp: &Wp, p: &std::path::Path, sub: &[El]) -> std::io::Result<()> {
    // keep the subdocument's own page setup when it exists
    let mut d = match crate::fileio::load(p) {
        Ok(d) => d,
        // (a file that is there but cannot be read, one with a password
        // say, is never written over)
        Err(e) if std::fs::symlink_metadata(p).is_ok() => return Err(std::io::Error::other(format!("the file cannot be read and is left as it is ({e})"))),
        Err(_) => {
            let mut d = Document::new();
            d.init = wp.ed_ref().doc.init.clone();
            d
        }
    };
    sub_back(&wp.ed_ref().doc, &mut d, sub.to_vec());
    crate::fileio::save(p, &d)
}

fn run_condense(wp: &mut Wp, save: bool) {
    let mut errs = vec![];
    // (one that cannot be saved stays expanded: its text is nowhere else)
    let (out, n) = condense_master(&wp.ed_ref().doc.els, &mut |f, sub| {
        let r = if save { save_sub(wp, &path_for(wp, f), sub) } else { Ok(()) };
        r.map_err(|e| errs.push(format!("{f}: {e}"))).is_ok()
    });
    let e = wp.ed();
    // (one step for Undo)
    e.set_els(out);
    e.modified = true;
    e.relayout();
    wp.after_edit();
    if errs.is_empty() {
        wp.flash(&format!("{n} subdocument(s) condensed{}", if save { " and saved" } else { "" }));
    } else {
        wp.flash(&format!("ERROR: {}", errs.join("; ")));
    }
}

/// Generate (6, 5) on the current document.
pub fn run_generate(wp: &mut Wp) {
    let base: Option<std::path::PathBuf> = wp.ed_ref().path.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let cwd = wp.cwd.clone();
    let conc = move |name: &str| -> Option<Vec<String>> {
        let p = std::path::Path::new(name);
        let p = if p.is_absolute() { p.to_path_buf() } else { base.as_ref().map(|b| b.join(p)).filter(|q| q.exists()).unwrap_or_else(|| cwd.join(p)) };
        let d = crate::fileio::load(&p).ok()?;
        Some(d.plain_text(0, d.len()).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect())
    };
    let e = wp.ed();
    let cursor = e.cursor;
    // (Generate is an undo step of its own: without this, Undo took the
    // typing before it back with it)
    e.snapshot();
    let mut doc = std::mem::take(&mut e.doc);
    let stats = {
        let m = e.metrics();
        generate_with(&mut doc, &mut |d| crate::layout::layout(d, m), &conc)
    };
    e.doc = doc;
    e.cursor = cursor.min(e.doc.els.len());
    e.dirty();
    e.relayout();
    wp.after_edit();
    if stats.unresolved.is_empty() {
        wp.flash("* Generation complete *");
    } else {
        wp.flash(&format!("Target(s) not found: {}", stats.unresolved.join(", ")));
    }
}

// ================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{MonoMetrics, layout};

    fn m(x: Mark) -> El {
        El::Code(Code::Mark(x))
    }
    fn txt(s: &str) -> Vec<El> {
        Document::from_text(s).els
    }
    fn regen(d: &mut Document) -> GenStats {
        generate_with(d, &mut |d| layout(d, &MonoMetrics), &|_| None)
    }

    /// A 3-page document: ToC definition on page 1, chapters on pages 2, 3.
    fn three_pages() -> Document {
        let mut d = Document::new();
        d.els.push(m(Mark::DefToc { levels: 2, wrap_last: false, styles: [4; 5] }));
        d.els.push(El::Code(Code::HPg));
        for (k, title) in ["Einleitung", "Hauptteil"].iter().enumerate() {
            d.els.push(m(Mark::Begin { list: false, n: 1 }));
            d.els.extend(txt(title));
            d.els.push(m(Mark::End { list: false, n: 1 }));
            d.els.extend(txt("\nText.\n"));
            d.els.push(m(Mark::Begin { list: false, n: 2 }));
            d.els.extend(txt(&format!("Abschnitt {}", k + 1)));
            d.els.push(m(Mark::End { list: false, n: 2 }));
            d.els.extend(txt("\n"));
            if k == 0 {
                d.els.push(El::Code(Code::HPg));
            }
        }
        d
    }

    #[test]
    fn toc_flush_right_dot_leaders() {
        let mut d = three_pages();
        let st = regen(&mut d);
        assert_eq!(st.regions, 1);
        let end = d.els.iter().position(is_end_def).expect("End Def inserted");
        let region = &d.els[1..end];
        let t = d.plain_text(1, end);
        // (the codes of 5.1, round 2.0.14: an empty line before a first
        // level, [→Indent←], an [→Indent] a level, [←Mar Rel]; two spaces
        // end the dots)
        assert_eq!(t, "\n\tEinleitung  2\n\t\tAbschnitt 1  2\n\n\tHauptteil  3\n\t\tAbschnitt 2  3\n", "{region:?}");
        assert_eq!(region.iter().filter(|e| matches!(e, El::Code(Code::FlushRightDot))).count(), 4);
        // generating again changes nothing
        let before = d.els.clone();
        regen(&mut d);
        assert_eq!(d.els, before);
        // the leader dots appear on screen (5.1: a dot and a blank, the dots
        // on odd columns, the last right before the number, as real 5.1)
        crate::dlg::set(false);
        let l = layout(&d, &MonoMetrics);
        let line = &l.lines[1];
        let s: String = line.cells.iter().map(|c| c.ch).collect();
        assert!(s.starts_with("Einleitung....") && s.ends_with(".  2"), "{s}");
        let dots: Vec<i32> = line.cells.iter().filter(|c| c.ch == '.').map(|c| c.col).collect();
        let g_col = line.cells[9].col;
        assert_eq!(dots[0], g_col + 2, "one blank before the leader");
        assert_eq!(*dots.last().unwrap(), line.cells.last().unwrap().col - 3, "two blanks between the last dot and the number");
        assert!(dots.windows(2).all(|w| w[1] - w[0] == 2 && w[0] % 2 == 1), "{dots:?}");
        let last = line.cells.last().unwrap();
        assert_eq!(last.col, (d.init.page_width - d.init.right) / crate::layout::COL_WPU - 1);
    }

    #[test]
    fn toc_pages_follow_new_page_number() {
        let mut d = three_pages();
        d.els.insert(2, El::Code(Code::PageNumber(1)));
        if let El::Code(Code::Mark(Mark::DefToc { styles, .. })) = &mut d.els[0] {
            *styles = [2; 5];
        }
        regen(&mut d);
        let end = d.els.iter().position(is_end_def).unwrap();
        assert_eq!(d.plain_text(1, end), "\n\tEinleitung (1)\n\t\tAbschnitt 1 (1)\n\n\tHauptteil (2)\n\t\tAbschnitt 2 (2)\n");
    }

    #[test]
    fn regenerate_replaces_old_text_and_grows_pages() {
        // a long ToC pushes the text down; the pass loop settles page numbers
        let mut d = Document::new();
        d.els.push(m(Mark::DefToc { levels: 1, wrap_last: false, styles: [1; 5] }));
        for k in 0..60 {
            d.els.push(m(Mark::Begin { list: false, n: 1 }));
            d.els.extend(txt(&format!("K{k}")));
            d.els.push(m(Mark::End { list: false, n: 1 }));
            d.els.extend(txt("\n"));
        }
        let st = regen(&mut d);
        assert!(st.passes >= 2);
        let end = d.els.iter().position(is_end_def).unwrap();
        let t = d.plain_text(1, end);
        assert_eq!(t.lines().filter(|l| !l.is_empty()).count(), 60);
        // page of the last entry is where it really is
        let lay = layout(&d, &MonoMetrics);
        let pages = printed_pages(&d, &lay);
        let last_mark = d.els.iter().rposition(|e| matches!(e, El::Code(Code::Mark(Mark::Begin { .. })))).unwrap();
        assert!(t.lines().last().unwrap().ends_with(&format!(" {}", pages[last_mark])), "{t}");
    }

    #[test]
    fn index_with_concordance_and_subheadings() {
        let mut d = Document::new();
        d.els.extend(txt("Der Vertrag und die Haftung.\n"));
        d.els.push(m(Mark::Index { heading: "Vertrag".into(), sub: "Kündigung".into() }));
        d.els.push(El::Code(Code::HPg));
        d.els.extend(txt("Noch einmal Haftung.\n"));
        d.els.push(m(Mark::DefIndex { style: 1, concordance: "conc".into() }));
        let st = generate_with(&mut d, &mut |d| layout(d, &MonoMetrics), &|n| (n == "conc").then(|| vec!["Haftung".to_string()]));
        assert_eq!(st.regions, 1);
        let def = d.els.iter().position(is_def).unwrap();
        let end = d.els.iter().position(is_end_def).unwrap();
        assert_eq!(d.plain_text(def + 1, end), "\t\tHaftung  1, 2\n\t\tVertrag\n\t\tKündigung  1\n");
    }

    #[test]
    fn lists_and_toa() {
        let mut d = Document::new();
        d.els.push(m(Mark::DefList { n: 1, style: 1 }));
        d.els.push(m(Mark::DefToA { section: 1, dots: false, underline: false, blank: false }));
        d.els.extend(txt("x\n"));
        d.els.push(m(Mark::Begin { list: true, n: 1 }));
        d.els.extend(txt("Bild A"));
        d.els.push(m(Mark::End { list: true, n: 1 }));
        d.els.push(m(Mark::ToA { section: 1, short: "BGB".into(), full: "Bürgerliches Gesetzbuch".into() }));
        d.els.push(El::Code(Code::HPg));
        d.els.push(m(Mark::ToA { section: 0, short: "BGB".into(), full: String::new() }));
        regen(&mut d);
        let t = d.plain_text(0, d.len());
        assert!(t.starts_with("\tBild A  1\nBürgerliches Gesetzbuch1, 2\n"), "{t:?}");
    }

    #[test]
    fn cross_references() {
        let mut d = Document::new();
        d.els.extend(txt("Siehe Seite "));
        d.els.push(m(Mark::Ref { name: "ziel".into(), kind: 0, text: "?".into() }));
        d.els.extend(txt(" und Fußnote "));
        d.els.push(m(Mark::Ref { name: "fn".into(), kind: 2, text: "?".into() }));
        d.els.push(m(Mark::Ref { name: "weg".into(), kind: 0, text: "?".into() }));
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: txt("eins") }));
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: vec![m(Mark::Target { name: "fn".into() })] }));
        d.els.push(El::Code(Code::HPg));
        d.els.push(El::Code(Code::HPg));
        d.els.push(m(Mark::Target { name: "ziel".into() }));
        let st = regen(&mut d);
        assert_eq!(st.refs, 3);
        assert_eq!(st.unresolved, vec!["weg".to_string()]);
        let vals: Vec<String> = d.els.iter().filter_map(|e| match e {
            El::Code(Code::Mark(Mark::Ref { text, .. })) => Some(text.clone()),
            _ => None,
        }).collect();
        assert_eq!(vals, ["3", "2", "?"]);
        // the value is part of the text on screen
        let l = layout(&d, &MonoMetrics);
        let s: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
        assert!(s.starts_with("Siehe Seite 3 und Fußnote 2?"), "{s}");
    }

    #[test]
    fn redline_and_master() {
        let mut els = txt("ab");
        els.insert(1, El::Code(Code::AttrOn(Attr::Strikeout)));
        els.insert(2, El::Ch('X'));
        els.insert(3, El::Code(Code::AttrOff(Attr::Strikeout)));
        els.insert(0, El::Code(Code::AttrOn(Attr::Redline)));
        els.push(El::Code(Code::AttrOff(Attr::Redline)));
        assert_eq!(remove_redline(&els), txt("ab"));

        let mut master = txt("A\n");
        master.push(m(Mark::Subdoc("kap1.docx".into())));
        master.extend(txt("Z"));
        let (exp, n, errs) = expand_master(&master, &|f| (f == "kap1.docx").then(|| Document::from_text("Kapitel eins\n")));
        assert_eq!((n, errs.len()), (1, 0));
        assert!(matches!(exp[2], El::Code(Code::Mark(Mark::SubdocStart(_)))));
        let mut saved = vec![];
        let (cond, n) = condense_master(&exp, &mut |f, els| {
            saved.push((f.to_string(), els.to_vec()));
            true
        });
        assert_eq!(n, 1);
        assert_eq!(cond, master);
        assert_eq!(saved[0].1, txt("Kapitel eins\n"));
    }

    #[test]
    fn stream_roundtrip_of_marks() {
        let mut d = three_pages();
        d.els.push(m(Mark::Index { heading: "a|b".into(), sub: "c\nd".into() }));
        d.els.push(m(Mark::ToA { section: 3, short: "s".into(), full: "full\nform".into() }));
        d.els.push(m(Mark::DefIndex { style: 2, concordance: "K.WP".into() }));
        d.els.push(m(Mark::DefToA { section: 2, dots: true, underline: false, blank: true }));
        d.els.push(m(Mark::DefList { n: 7, style: 3 }));
        d.els.push(m(Mark::Ref { name: "n".into(), kind: 5, text: "4".into() }));
        d.els.push(m(Mark::Target { name: "n".into() }));
        d.els.push(m(Mark::Subdoc("x.wp".into())));
        d.els.push(m(Mark::SubdocStart("x.wp".into())));
        d.els.push(m(Mark::SubdocEnd("x.wp".into())));
        d.els.push(m(Mark::EndDef));
        d.els.push(El::Code(Code::FlushRightDot));
        let d2 = crate::stream::read(&crate::stream::write(&d)).unwrap();
        assert_eq!(d.els, d2.els);
        assert_eq!(crate::reveal::code_text(&Code::Mark(Mark::Begin { list: false, n: 1 })), "[Mark:ToC,1]");
        assert_eq!(crate::reveal::code_text(&Code::Mark(Mark::Ref { name: "a".into(), kind: 0, text: "2".into() })), "[Ref(a):Pg 2]");
        assert_eq!(crate::reveal::code_text(&Code::Mark(Mark::DefToc { levels: 2, wrap_last: false, styles: [4; 5] })), "[Def Mark:ToC,2:5,5]");
    }
}

#[cfg(test)]
mod focus_tests {
    use super::*;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn the_define_box_of_6_2_has_a_focus() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.push(define_screen());
        let bg = |wp: &Wp, w: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let s = screen(wp);
            let (row, l) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
            g.cells[row * g.cols + l[..l.find(w).unwrap()].chars().count() + 1].bg
        };
        // the focus starts on Cancel; Tab and Down: Define List; Enter opens it
        assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg);
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Down));
        assert_eq!(bg(&wp, "Define List"), crate::dlg::SEL.bg);
        assert_ne!(bg(&wp, " Cancel "), crate::dlg::SEL.bg);
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("List Number"), "{}", screen(&wp));
        wp.close_menus();
        // Enter on Cancel closes; the numbers still choose at once
        wp.push(define_screen());
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        wp.push(define_screen());
        wp.input(Input::Char('2'));
        assert!(screen(&wp).contains("List Number"), "{}", screen(&wp));
        crate::dlg::set(false);
    }
}
