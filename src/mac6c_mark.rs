//! Product commands of the 6.x macro language (see `mac6c.rs`): notes,
//! comments, bookmarks, hidden text, dates, mark text and generate,
//! master documents, outline, styles, counters, hypertext, envelope,
//! labels, sort and merge.
//!
//! What the two programs model differently: lists and sections of a table
//! of authorities have names in 6.x and numbers here (a name that is a
//! number is that number; other names get the next free number for the
//! session); an outline style is one of the four numbering formats (or an
//! outline style of the document); a style is paired or open.

use crate::doc::{Attr, Code, Document, El, EnterAction, Mark, NoteKind, StyleDef, StyleKind};
use crate::fmt::{Fmt, Labels, Paper, PaperDef};
use crate::keys::{Func, Input};
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, Stop, err, ok};
use crate::mac6c::{code, ed, format, in_dialog};
use crate::sort::{Key, RecType, SortDef};
use crate::ui::{ScreenKind, Wp};
use std::cell::RefCell;

const INVALID: &str = "Invalid parameter";

/// Is a note, a comment, a style… being edited?
fn in_sub(wp: &Wp) -> bool {
    wp.screens.last().is_some_and(|s| s.kind() == ScreenKind::SubEdit)
}

/// Leave the sub-editor (its text goes where it belongs).
fn sub_exit(wp: &mut Wp) -> R {
    if in_sub(wp) {
        wp.input(Input::Func(Func::Exit));
    }
    ok()
}

/// A command that opens the sub-editor cannot do so from inside it or a box.
fn sub_free(wp: &Wp) -> Result<(), Stop> {
    if in_sub(wp) || in_dialog(wp) { err("Not possible while something else is edited") } else { Ok(()) }
}

/// A setting of Setup (kept in the settings file, as Setup does).
fn setting(wp: &mut Wp, f: impl FnOnce(&mut crate::settings::Settings)) -> R {
    crate::setup::change(wp, f);
    ok()
}

fn modified(wp: &mut Wp) -> R {
    let e = wp.ed();
    e.modified = true;
    e.relayout();
    wp.after_edit();
    ok()
}

// ------------------------------------------------------------------- notes

fn note_create(wp: &mut Wp, kind: NoteKind) -> R {
    sub_free(wp)?;
    let label = if kind == NoteKind::Foot { "Footnote" } else { "Endnote" };
    crate::subedit::open(wp, label, vec![], false, move |wp, els| wp.ed().insert_code(Code::Note { kind, els }));
    ok()
}

/// Edit note number n; without a number the first one behind the cursor.
fn note_edit(wp: &mut Wp, a: &Args, kind: NoteKind) -> R {
    sub_free(wp)?;
    let e = wp.ed_ref();
    let notes: Vec<usize> = e.doc.els.iter().enumerate().filter(|(_, x)| matches!(x, El::Code(Code::Note { kind: k, .. }) if *k == kind)).map(|x| x.0).collect();
    let found = if a.has(0) { usize::try_from(a.int(0) - 1).ok().and_then(|n| notes.get(n)) } else { notes.iter().find(|i| **i >= e.cursor) };
    let Some(&idx) = found else { return Err(Stop::NotFound) };
    let Some(El::Code(Code::Note { els, .. })) = e.doc.els.get(idx).cloned() else { return Err(Stop::NotFound) };
    wp.ed().cursor = idx + 1;
    crate::subedit::open(wp, if kind == NoteKind::Foot { "Footnote" } else { "Endnote" }, els, false, move |wp, els| {
        let e = wp.ed();
        if let Some(El::Code(Code::Note { els: old, .. })) = e.doc.els.get_mut(idx) {
            *old = els;
            e.modified = true;
            e.relayout();
        }
    });
    ok()
}

/// The number of the last note in front of the cursor (0: none yet).
fn note_number(wp: &Wp, end: bool) -> u32 {
    let e = wp.ed_ref();
    let mut n = 0;
    for x in e.doc.initial_codes.iter().chain(e.doc.els[..e.cursor.min(e.doc.els.len())].iter()) {
        match x {
            El::Code(Code::Fmt(Fmt::NoteNum { end: k, n: v })) if *k == end => n = v.saturating_sub(1),
            El::Code(Code::Note { kind, .. }) if (*kind == NoteKind::End) == end => n += 1,
            _ => {}
        }
    }
    n
}

fn note_new_number(wp: &mut Wp, end: bool, n: i64) -> R {
    if !(1..=100_000).contains(&n) {
        return err(INVALID);
    }
    format(wp, Code::Fmt(Fmt::NoteNum { end, n: n as u32 }))
}

/// Change the note options in effect at the cursor: one options code there.
fn note_opt(wp: &mut Wp, end: bool, f: impl FnOnce(&mut crate::notes::NoteOpts) -> bool) -> R {
    let e = wp.ed_ref();
    let was = crate::notes::opts_at(&e.doc, e.cursor, end);
    let mut now = was.clone();
    if !f(&mut now) {
        return err(INVALID);
    }
    if now == was {
        return ok();
    }
    format(wp, Code::Fmt(Fmt::NoteOpt(Box::new(now))))
}

/// Numbers, letters or characters (the other methods of 6.x are not known here).
fn note_method(wp: &mut Wp, a: &Args, end: bool) -> R {
    let (m, chars) = (a.int(0), a.s(1));
    note_opt(wp, end, |o| {
        o.method = match m {
            0 => 0,
            1 => 1,
            5 => 2,
            _ => return false,
        };
        let c: String = chars.chars().filter(|c| !c.is_whitespace()).take(5).collect();
        if m == 5 && !c.is_empty() {
            o.chars = c;
        }
        true
    })
}

// --------------------------------------------------------------- bookmarks

/// The name of a bookmark of the document as it is written there.
fn bookmark_at(wp: &Wp, name: &str) -> Result<String, Stop> {
    let name = name.trim();
    crate::bookmarks::list(&wp.ed_ref().doc.els).into_iter().find(|m| m.name.eq_ignore_ascii_case(name)).map(|m| m.name).ok_or(Stop::NotFound)
}

/// What the Bookmark box would have said went wrong, as the macro's error.
fn flashed(wp: &mut Wp, done: bool) -> R {
    let m = wp.message.take();
    if done { ok() } else { err(m.as_deref().map_or(INVALID, |m| m.trim_start_matches("ERROR: "))) }
}

/// Go to the bookmark (`block`: block what it marks).
fn bookmark_find(wp: &mut Wp, name: &str, block: bool) -> R {
    let name = bookmark_at(wp, name)?;
    crate::mac6c::mark_prev(wp);
    let done = crate::bookmarks::find(wp, &name, block);
    flashed(wp, done)
}

fn bookmark_delete(wp: &mut Wp, name: &str) -> R {
    let name = bookmark_at(wp, name)?;
    crate::bookmarks::delete(wp, &name);
    ok()
}

/// The bookmark comes to the cursor (around the block when one is on).
fn bookmark_move(wp: &mut Wp, name: &str) -> R {
    let name = bookmark_at(wp, name)?;
    crate::bookmarks::move_here(wp, &name);
    ok()
}

// ------------------------------------------------------------------- dates

/// A date format of 6.x (`[Day#] [Month] [Year(4)#]`) in the digits the
/// program's date format is written in; a text without such codes is one already.
fn date_format6(s: &str) -> String {
    if !s.contains('[') {
        return s.to_string();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('[') {
        out.push_str(&rest[..a]);
        let Some(b) = rest[a..].find(']') else { break };
        let name = rest[a + 1..a + b].to_lowercase().replace(' ', "");
        let has = |t: &str| name.contains(t);
        if has("second") {
            out.push_str("%s");
            rest = &rest[a + b + 1..];
            continue;
        }
        let digit = if has("weekday") {
            '6'
        } else if has("day") {
            '1'
        } else if has("month") {
            if has("#") { '2' } else { '3' }
        } else if has("year(2)") {
            '5'
        } else if has("year") {
            '4'
        } else if has("hour(24)") {
            '7'
        } else if has("hour") {
            '8'
        } else if has("minute") {
            '9'
        } else if has("am/pm") {
            '0'
        } else {
            // not a date code: as it stands
            out.push_str(&rest[a..a + b + 1]);
            rest = &rest[a + b + 1..];
            continue;
        };
        if has("0#") && digit != '9' {
            out.push('%');
        }
        if has("abbr") {
            out.push('$');
        }
        out.push(digit);
        rest = &rest[a + b + 1..];
    }
    out.push_str(rest);
    out
}

// --------------------------------------------------------------- mark text

/// The names the macros of this session gave to lists and to sections of
/// the table of authorities, and how each is to be generated.
struct Defs {
    lists: Vec<String>,
    list_mode: [u8; 10],
    toas: Vec<String>,
    /// dot leaders, underlining allowed
    toa: [(bool, bool); 16],
}

thread_local! {
    static DEFS: RefCell<Defs> = const { RefCell::new(Defs { lists: Vec::new(), list_mode: [4; 10], toas: Vec::new(), toa: [(true, false); 16] }) };
}

/// The number of a name: `3` and `List 3` are 3, another name has the
/// place it was given (`add`: or is given the next free one now).
fn number_of(names: &mut Vec<String>, name: &str, max: usize, add: bool) -> Option<u8> {
    let name = name.trim();
    let digits = name.rsplit(' ').next().unwrap_or("");
    if let Ok(n) = digits.parse::<usize>() {
        if (1..=max).contains(&n) && (digits.len() == name.len() || name.split(' ').count() == 2) {
            return Some(n as u8);
        }
    }
    if name.is_empty() {
        return None;
    }
    if let Some(k) = names.iter().position(|n| n.eq_ignore_ascii_case(name)) {
        return Some(k as u8 + 1);
    }
    // a place whose name was deleted is free again
    let free = names.iter().position(|n| n.is_empty()).unwrap_or(names.len());
    if !add || free >= max {
        return None;
    }
    if free == names.len() {
        names.push(name.to_string());
    } else {
        names[free] = name.to_string();
    }
    Some(free as u8 + 1)
}

fn list_no(name: &str, add: bool) -> Result<u8, Stop> {
    DEFS.with(|d| number_of(&mut d.borrow_mut().lists, name, 10, add)).ok_or(Stop::Error("List not defined".into()))
}

fn toa_no(name: &str, add: bool) -> Result<u8, Stop> {
    DEFS.with(|d| number_of(&mut d.borrow_mut().toas, name, 16, add)).ok_or(Stop::Error("Section not defined".into()))
}

fn mode_of(a: &Args, i: usize) -> Result<u8, Stop> {
    match a.int_or(i, 4) {
        m @ 0..=4 => Ok(m as u8),
        _ => err(INVALID),
    }
}

/// The block that a marking command works on.
fn block(wp: &Wp) -> Result<(usize, usize), Stop> {
    wp.ed_ref().block_range().ok_or(Stop::Error("Block text first".into()))
}

fn mark(wp: &mut Wp, m: Mark) -> R {
    code(wp, Code::Mark(m))
}

/// A mark at the start of the block (the block goes off), else at the cursor.
fn mark_at_block(wp: &mut Wp, m: Mark) -> R {
    ed(wp, |e| {
        if let Some((s, _)) = e.block_range() {
            e.block_anchor = None;
            e.cursor = s;
        }
        e.insert_code(Code::Mark(m));
    })
}

fn toc_definition(wp: &mut Wp, a: &Args) -> R {
    // pairs of a style name and a page number format, one pair for each level
    let Val::Arr(items) = a.val(0) else { return err(INVALID) };
    let levels = (items.len() / 2).clamp(1, 5);
    let mut styles = [4u8; 5];
    for (k, st) in styles.iter_mut().enumerate().take(levels) {
        match items.get(k * 2 + 1).map(|v| v.num() as i64) {
            Some(m @ 0..=4) => *st = m as u8,
            Some(_) => return err(INVALID),
            None => {}
        }
    }
    let wrap_last = a.on(1, false) && levels > 1;
    if wrap_last && styles[levels - 1] > 2 {
        styles[levels - 1] = 1;
    }
    mark(wp, Mark::DefToc { levels: levels as u8, wrap_last, styles })
}

fn toa_mark(wp: &mut Wp, a: &Args) -> R {
    let (s, _) = block(wp)?;
    let section = toa_no(&a.s(1), true)?;
    let els = wp.ed_ref().block_els().unwrap_or_default();
    let full = crate::marktext::full_text(&els);
    let short = if a.has(0) { a.s(0).trim().to_string() } else { crate::marktext::full_plain(&full).chars().take(40).collect() };
    ed(wp, |e| {
        e.block_anchor = None;
        e.cursor = s;
        e.insert_code(Code::Mark(Mark::ToA { section, short, full }));
    })
}

/// The full form with this short form.
fn toa_full(wp: &Wp, short: &str) -> Result<usize, Stop> {
    let short = short.trim();
    wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Mark(Mark::ToA { section, short: s, .. })) if *section > 0 && s.eq_ignore_ascii_case(short))).ok_or(Stop::NotFound)
}

fn toa_edit_full(wp: &mut Wp, a: &Args) -> R {
    sub_free(wp)?;
    let idx = toa_full(wp, &a.s(0))?;
    let Some(El::Code(Code::Mark(Mark::ToA { full, .. }))) = wp.ed_ref().doc.els.get(idx).cloned() else { return Err(Stop::NotFound) };
    crate::subedit::open(wp, "ToA Full Form", crate::marktext::full_els(&full), false, move |wp, els| {
        let e = wp.ed();
        if let Some(El::Code(Code::Mark(Mark::ToA { full, .. }))) = e.doc.els.get_mut(idx) {
            *full = crate::marktext::full_text(&els);
            e.modified = true;
            e.relayout();
        }
    });
    ok()
}

/// The reference kinds of 6.x as the kinds of a `[Ref]` code.
fn ref_kind(kind: i64, counter: i64) -> Result<u8, Stop> {
    Ok(match (kind, counter) {
        (0, _) => 0,
        (4, _) => 1,
        (5, _) => 2,
        (6, _) => 3,
        (7 | 8, c @ 1..=5) => 3 + c as u8,
        (7, 0) => 4,
        _ => return err(INVALID),
    })
}

thread_local! {
    /// Mark Both: where the reference goes, the target's name, the kind.
    static BOTH: RefCell<Option<(usize, String, u8)>> = const { RefCell::new(None) };
}

fn cross_ref_both_target(wp: &mut Wp) -> R {
    let Some((orig, name, kind)) = BOTH.with(|b| b.borrow_mut().take()) else { return err("CrossRefBothReference comes first") };
    let e = wp.ed();
    e.snapshot();
    let tpos = e.cursor.min(e.doc.els.len());
    let orig = orig.min(e.doc.els.len());
    let r = El::Code(Code::Mark(Mark::Ref { name: name.clone(), kind, text: "?".into() }));
    let t = El::Code(Code::Mark(Mark::Target { name }));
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
    crate::marktext::generate_refs_only(wp);
    wp.after_edit();
    ok()
}

// --------------------------------------------------------- master document

fn same_file(a: &str, b: &str) -> bool {
    let name = |s: &str| s.trim().rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
    a.trim().eq_ignore_ascii_case(b.trim()) || name(a) == name(b)
}

/// Expand the subdocuments (`only`: the one of this name).
fn master_expand(wp: &mut Wp, only: Option<String>) -> R {
    let els = wp.ed_ref().doc.els.clone();
    let wanted = |f: &str| only.as_ref().is_none_or(|o| same_file(o, f));
    // (loaded first: the line and border styles of each come with it)
    let mut loaded: Vec<(String, Document)> = vec![];
    for e in &els {
        if let El::Code(Code::Mark(crate::doc::Mark::Subdoc(f))) = e {
            if wanted(f) && !loaded.iter().any(|x| x.0 == *f) {
                if let Ok(mut d) = crate::fileio::load(&crate::marktext::path_for(wp, f)) {
                    crate::marktext::adopt_sub(wp, &mut d);
                    loaded.push((f.clone(), d));
                }
            }
        }
    }
    let (out, n, errs) = crate::marktext::expand_master(&els, &|f| loaded.iter().find(|x| x.0 == f).map(|x| x.1.clone()));
    let errs: Vec<String> = errs.into_iter().filter(|f| wanted(f)).collect();
    if n == 0 && errs.is_empty() && only.is_some() {
        return Err(Stop::NotFound);
    }
    let e = wp.ed();
    e.set_els(out);
    e.modified = true;
    e.relayout();
    wp.after_edit();
    if errs.is_empty() { ok() } else { err(&format!("Subdocument not found: {}", errs.join(", "))) }
}

/// Condense the expanded subdocuments (`only`: the one of this name);
/// `save`: their text goes back into their files first (one that cannot be
/// saved stays expanded).
fn master_condense(wp: &mut Wp, only: Option<String>, save: bool) -> R {
    let els = wp.ed_ref().doc.els.clone();
    let (mut out, mut errs, mut found, mut i) = (Vec::with_capacity(els.len()), vec![], false, 0);
    while i < els.len() {
        if let El::Code(Code::Mark(Mark::SubdocStart(f))) = &els[i] {
            let end = (i + 1..els.len()).find(|&j| matches!(&els[j], El::Code(Code::Mark(Mark::SubdocEnd(g))) if g == f));
            if let Some(j) = end.filter(|_| only.as_ref().is_none_or(|o| same_file(o, f))) {
                found = true;
                let saved = if !save {
                    Ok(())
                } else if let Ok(p) = crate::mac6c::file_ok(crate::marktext::path_for(wp, f)) {
                    crate::marktext::save_sub(wp, &p, &els[i + 1..j]).map_err(|e| e.to_string())
                } else {
                    Err("not saved".into())
                };
                if let Err(e) = saved {
                    errs.push(format!("{f}: {e}"));
                } else {
                    out.push(El::Code(Code::Mark(Mark::Subdoc(f.clone()))));
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(els[i].clone());
        i += 1;
    }
    if !found && only.is_some() {
        return Err(Stop::NotFound);
    }
    let e = wp.ed();
    e.set_els(out);
    e.modified = true;
    e.relayout();
    wp.after_edit();
    if errs.is_empty() { ok() } else { err(&errs.join("; ")) }
}

// ----------------------------------------------------------------- outline

/// The numbering format an outline style of 6.x stands for here.
fn outline_def(wp: &Wp, v: &Val) -> Result<Option<crate::doc::ParNumDef>, Stop> {
    const LEGAL_2: usize = 9;
    let preset = match v {
        Val::Nil => return Ok(None),
        Val::Str(s) => {
            let n = s.trim().to_lowercase();
            if n.is_empty() {
                return Ok(None);
            }
            let e = wp.ed_ref();
            if let Some(st) = e.doc.styles.iter().find(|x| x.kind == StyleKind::Outline && x.name.to_lowercase() == n) {
                let mut d = crate::styles::def_at(&e.doc, e.cursor);
                d.outline_style = st.name.clone();
                return Ok(Some(d));
            }
            match n.as_str() {
                "paragraph" | "numbers" => 0,
                "outline" | "headings" => 1,
                "legal" => 2,
                "legal 2" => LEGAL_2,
                "bullets" => 3,
                _ => return err("Outline style not found"),
            }
        }
        // the numbers of the system styles of 6.x
        v => match v.num() as i64 {
            45 | 51 => 0,
            46 | 49 => 1,
            47 => 2,
            50 => LEGAL_2,
            48 => 3,
            _ => return err(INVALID),
        },
    };
    let e = wp.ed_ref();
    let old = crate::styles::def_at(&e.doc, e.cursor);
    let p = if preset == LEGAL_2 { crate::styles::legal_2() } else { crate::styles::preset(preset) };
    let levels = p.levels.iter().zip(&old.levels).map(|(n, o)| crate::doc::NumLevel { start: o.start, ..n.clone() }).collect();
    Ok(Some(crate::doc::ParNumDef { levels, outline_style: String::new(), ..old }))
}

/// Put the numbering definition at the cursor when it is not the one in effect.
fn put_def(wp: &mut Wp, d: Option<crate::doc::ParNumDef>) {
    let e = wp.ed();
    if let Some(d) = d.filter(|d| *d != crate::styles::def_at(&e.doc, e.cursor)) {
        e.insert_format(Code::ParNumDef(d));
    }
}

fn is_end(e: &El) -> bool {
    matches!(e, El::Code(Code::HRt | Code::HPg))
}

/// The paragraph of the cursor.
fn para(wp: &Wp) -> (usize, usize) {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let s = els[..e.cursor.min(els.len())].iter().rposition(is_end).map_or(0, |i| i + 1);
    let t = els[s..].iter().position(is_end).map_or(els.len(), |i| s + i + 1);
    (s, t)
}

fn family(wp: &Wp) -> Result<(usize, usize), Stop> {
    let e = wp.ed_ref();
    crate::styles::family_range(&e.doc, e.cursor).ok_or(Stop::Error("No paragraph number found".into()))
}

/// The paragraph number of the cursor's paragraph one level down or up:
/// what Tab and Shift-Tab do behind the number.
fn para_level(wp: &mut Wp, down: bool) -> R {
    let (s, t) = para(wp);
    let e = wp.ed();
    let Some(k) = (s..t).find(|&k| matches!(e.doc.els[k], El::Code(Code::ParNum(_)))) else { return err("No paragraph number found") };
    if let El::Code(Code::ParNum(Some(l))) = e.doc.els[k] {
        // a number with a level of its own
        let new = l as i8 + if down { 1 } else { -1 };
        if (1..=8).contains(&new) {
            e.snapshot();
            e.doc.els[k] = El::Code(Code::ParNum(Some(new as u8)));
            e.dirty();
        }
        wp.after_edit();
        return ok();
    }
    let (cur, len) = (e.cursor, e.doc.els.len());
    e.cursor = k + 1;
    if !crate::styles_ui::tab(wp, down) {
        wp.ed().cursor = cur;
        return err("Not in an outline");
    }
    let e = wp.ed();
    let now = e.doc.els.len();
    e.cursor = if cur > k { (cur + now).saturating_sub(len) } else { cur };
    wp.after_edit();
    ok()
}

/// Block a range and do with it what a command of the Edit menu does
/// (Cut, CutAndPaste… of the macro language: the same block buffer).
fn with_block(wp: &mut Wp, (s, t): (usize, usize), cmd: &str, a: &Args) -> R {
    ed(wp, |e| {
        e.block_anchor = Some(s);
        e.cursor = t;
    })?;
    match crate::mac6c::lookup(cmd) {
        Some(h) => h(wp, a),
        None => err(INVALID),
    }
}

/// The paragraph of the cursor (or the blocked text) changes places with
/// the paragraph before it or after it.
fn para_drag(wp: &mut Wp, down: bool) -> R {
    let (s, t) = wp.ed_ref().block_range().unwrap_or_else(|| para(wp));
    let e = wp.ed();
    let len = e.doc.els.len();
    let (from, mid, to) = if down {
        if t >= len {
            return ok();
        }
        (s, t, e.doc.els[t..].iter().position(is_end).map_or(len, |i| t + i + 1))
    } else {
        if s == 0 {
            return ok();
        }
        (e.doc.els[..s - 1].iter().rposition(is_end).map_or(0, |i| i + 1), s, t)
    };
    let (mut first, mut second) = (e.doc.els[from..mid].to_vec(), e.doc.els[mid..to].to_vec());
    // (the last paragraph has no return of its own: it takes the other's)
    if !second.last().is_some_and(is_end) && first.last().is_some_and(is_end) {
        second.push(first.pop().unwrap());
    }
    let moved_at = if down { from + second.len() } else { from };
    let off = e.cursor.clamp(s, t) - s;
    e.snapshot();
    e.block_anchor = None;
    let swapped: Vec<El> = second.into_iter().chain(first).collect();
    e.doc.els.splice(from..to, swapped);
    e.cursor = (moved_at + off).min(e.doc.els.len());
    e.dirty();
    wp.after_edit();
    ok()
}

fn outline_body(wp: &mut Wp, hide: bool) {
    if wp.ed_ref().outline.hide_body != hide {
        crate::outline::toggle_body(wp);
    }
}

/// The cursor behind the first (or the last top) paragraph number.
fn outline_edge(wp: &mut Wp, top: bool) -> R {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let nums: Vec<usize> = (0..els.len()).filter(|&k| matches!(els[k], El::Code(Code::ParNum(_)))).collect();
    let k = if top {
        nums.first().copied()
    } else {
        // the last family: the last number of the highest level there is
        let min = nums.iter().map(|&k| crate::styles::par_num_level(els, k)).min().unwrap_or(1);
        nums.iter().rev().find(|&&k| crate::styles::par_num_level(els, k) == min).copied()
    };
    let Some(k) = k else { return err("No paragraph number found") };
    crate::mac6c::mark_prev(wp);
    ed(wp, |e| {
        e.cursor = k + 1;
        e.settle();
    })
}

// ------------------------------------------------------------------ styles

thread_local! {
    /// The style between StyleEditBegin (or StyleCreate) and StyleEditEnd:
    /// its name and what it was before.
    static STYLE: RefCell<Option<(String, Option<StyleDef>)>> = const { RefCell::new(None) };
}

fn style_kind(n: i64) -> Result<StyleKind, Stop> {
    match n {
        1 => Ok(StyleKind::Open),
        2 | 5 => Ok(StyleKind::Character),
        3 | 4 => Ok(StyleKind::Paragraph),
        _ => err(INVALID),
    }
}

/// Only the styles of the document can be worked on (no libraries of 6.x).
fn in_doc(a: &Args, i: usize) -> Result<(), Stop> {
    if a.int_or(i, 0) == 0 { Ok(()) } else { err("Only the styles of the document can be changed") }
}

fn sort_styles(wp: &mut Wp) {
    wp.ed().doc.styles.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
}

/// Change the style that is being edited.
pub(crate) fn style_edit(wp: &mut Wp, f: impl FnOnce(&mut StyleDef)) -> R {
    let Some(name) = STYLE.with(|s| s.borrow().as_ref().map(|x| x.0.clone())) else { return err("StyleEditBegin comes first") };
    let e = wp.ed();
    let Some(st) = e.doc.styles.iter_mut().find(|s| s.name == name) else { return err("Style not found") };
    f(st);
    modified(wp)
}

fn style_create(wp: &mut Wp, a: &Args) -> R {
    let name = a.s(0).trim().to_string();
    in_doc(a, 3)?;
    // (a style made from the paragraph of the cursor, or a bullet or number style: not here)
    if name.is_empty() || a.has(2) {
        return err(INVALID);
    }
    let kind = style_kind(a.int_or(1, 3))?;
    if crate::styles::find_style(&wp.ed_ref().doc, &name).is_some() {
        return err("A style of this name exists");
    }
    // (a paragraph style made by a macro ends with its paragraph, as in the real 6.2)
    let enter = if kind == StyleKind::Paragraph { crate::doc::EnterAction::Off } else { Default::default() };
    wp.ed().doc.styles.push(StyleDef { name: name.clone(), kind, enter, ..Default::default() });
    sort_styles(wp);
    STYLE.with(|s| *s.borrow_mut() = Some((name, None)));
    modified(wp)
}

fn style_codes(wp: &mut Wp, a: &Args) -> R {
    sub_free(wp)?;
    let Some(name) = STYLE.with(|s| s.borrow().as_ref().map(|x| x.0.clone())) else { return err("StyleEditBegin comes first") };
    let Some(st) = crate::styles::find_style(&wp.ed_ref().doc, &name).cloned() else { return err("Style not found") };
    // with the codes for the end of the style: the mark for the text
    // stands between the two; the cursor waits in front of it
    let with_off = a.on(0, false) && st.kind != StyleKind::Open;
    let els = if with_off { crate::styles::style_edit_els(&st) } else { st.on.clone() };
    let at = st.on.len();
    crate::subedit::open(wp, "Style", els, true, move |wp, els| {
        let e = wp.ed();
        if let Some(s) = e.doc.styles.iter_mut().find(|s| s.name == name) {
            if with_off {
                crate::styles::set_style_els(s, els);
            } else {
                s.on = els.into_iter().filter(|x| *x != crate::styles::text_marker()).collect();
            }
        }
        e.modified = true;
        e.relayout();
    });
    wp.ed().cursor = at;
    wp.after_edit();
    ok()
}

fn style_on(wp: &mut Wp, a: &Args) -> R {
    let name = a.s(0).trim().to_string();
    if !wp.ed_ref().doc.styles.iter().any(|s| s.name.eq_ignore_ascii_case(&name)) {
        // as the Styles screen does: the styles of the library are there too
        let lib = crate::styles_ui::default_library(wp).and_then(|p| crate::styles::load_library_with(&p).ok()).unwrap_or_default();
        let Some(st) = lib.styles.iter().find(|s| s.name.eq_ignore_ascii_case(&name)).cloned() else { return err("Style not found") };
        crate::styles::merge_library(wp, crate::styles::Library { styles: vec![st], ..lib }, false);
    }
    let name = wp.ed_ref().doc.styles.iter().find(|s| s.name.eq_ignore_ascii_case(&name)).map(|s| s.name.clone()).unwrap_or(name);
    crate::styles_ui::style_on(wp, &name);
    ok()
}

// ---------------------------------------------------------------- counters

fn box_kind(n: i64) -> Result<crate::gfx::BoxKind, Stop> {
    match n {
        1..=5 => Ok(crate::gfx::BoxKind::ALL[n as usize - 1]),
        _ => err(INVALID),
    }
}

/// The number the next box of this kind gets at the cursor.
fn next_box_number(wp: &Wp, kind: crate::gfx::BoxKind) -> u32 {
    let e = wp.ed_ref();
    let mut n = 1;
    for x in e.doc.initial_codes.iter().chain(e.doc.els[..e.cursor.min(e.doc.els.len())].iter()) {
        match x {
            El::Code(Code::BoxNewNum(k, v)) if *k == kind => n = *v,
            El::Code(Code::GBox(b)) if b.kind == kind => n += 1,
            _ => {}
        }
    }
    n
}

fn counter_step(wp: &mut Wp, a: &Args, by: i64) -> R {
    // (a counter here has one level)
    if !matches!(a.val(0), Val::Num(_)) || a.int_or(1, 1) != 1 {
        return err(INVALID);
    }
    let kind = box_kind(a.int(0))?;
    let n = (next_box_number(wp, kind) as i64 + by).max(1) as u32;
    format(wp, Code::BoxNewNum(kind, n))
}

// --------------------------------------------------------------- hypertext

/// The `[Link]` code the cursor stands in (or right in front of).
fn link_code(wp: &Wp) -> Result<(usize, usize), Stop> {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let c = e.cursor.min(els.len());
    let on = if matches!(els.get(c), Some(El::Code(Code::Link(_)))) {
        Some(c)
    } else {
        els[..c].iter().rposition(|x| matches!(x, El::Code(Code::Link(_) | Code::LinkEnd))).filter(|&k| matches!(els[k], El::Code(Code::Link(_))))
    };
    let on = on.ok_or(Stop::NotFound)?;
    let off = (on..els.len()).find(|&k| matches!(els[k], El::Code(Code::LinkEnd))).ok_or(Stop::NotFound)?;
    Ok((on, off))
}

/// What a link of 6.x points to, as the address of a `[Link]` code.
fn link_target(a: &Args) -> Result<String, Stop> {
    // (a link that runs a macro: not here)
    if a.int_or(0, 0) != 0 {
        return err(INVALID);
    }
    let (file, mark) = (a.s(1).trim().to_string(), a.s(2).trim().to_string());
    match (file.is_empty(), mark.is_empty()) {
        (true, true) => err(INVALID),
        (_, true) => Ok(file),
        _ => Ok(format!("{file}#{mark}")),
    }
}

fn hypertext_step(wp: &mut Wp, forward: bool) -> R {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let is_link = |k: &usize| matches!(els[*k], El::Code(Code::Link(_)));
    let c = e.cursor.min(els.len());
    let found = if forward {
        (c..els.len()).find(is_link)
    } else {
        // not the link the cursor stands in
        let here = link_code(wp).map(|l| l.0).unwrap_or(c);
        (0..here.min(c)).rev().find(is_link)
    };
    let Some(k) = found else { return Err(Stop::NotFound) };
    crate::mac6c::mark_prev(wp);
    ed(wp, |e| {
        e.block_anchor = None;
        e.cursor = k + 1;
    })
}

// ---------------------------------------------------------------- envelope

/// The envelope between EnvelopeBegin and EnvelopeEnd (or the one of a
/// merge, between MergeEnvelopeDefinitionBegin and …End).
#[derive(Default)]
struct Env {
    on: bool,
    size: usize,
    ret: String,
    mail: Vec<El>,
    omit_return: bool,
    save_return: bool,
    /// EnvelopeBarcode: the digits of the POSTNET bar code.
    bar: Option<String>,
    /// EnvelopeAddressPosition: (return, mailing) across and down, 1/1200".
    pos: Option<((i32, i32), (i32, i32))>,
}

thread_local! {
    static ENV: RefCell<Env> = RefCell::new(Env::default());
}

fn env_on() -> Result<(), Stop> {
    if ENV.with(|e| e.borrow().on) { Ok(()) } else { err("EnvelopeBegin comes first") }
}

fn envelope_begin(wp: &mut Wp, merge: bool) -> R {
    // the blocked text, or the address found in the letter
    let e = wp.ed_ref();
    let mail = if merge {
        String::new()
    } else {
        match e.block_els() {
            Some(els) => crate::comments::els_to_text(&els).trim().to_string(),
            None => crate::envelope::guess_address(&e.doc.plain_text(0, e.doc.len())),
        }
    };
    wp.ed().block_anchor = None;
    let ret = crate::settings::unpack_lines(&wp.settings.envelope_return);
    ENV.with(|e| *e.borrow_mut() = Env { on: true, ret, mail: crate::comments::text_to_els(&mail), ..Default::default() });
    wp.after_edit();
    ok()
}

/// The address is typed in the sub-editor until EnvelopeAddressEnd.
fn envelope_address(wp: &mut Wp, mailing: bool) -> R {
    env_on()?;
    sub_free(wp)?;
    crate::subedit::open(wp, if mailing { "Envelope: Mailing Address" } else { "Envelope: Return Address" }, vec![], false, move |_, els| {
        ENV.with(|e| {
            let mut e = e.borrow_mut();
            if mailing {
                e.mail = els;
            } else {
                e.ret = crate::comments::els_to_text(&els).trim_end().to_string();
            }
        })
    });
    ok()
}

fn envelope_size(a: &Args) -> R {
    env_on()?;
    // "Envelope #10", "DL", "C5"…: the size whose name starts with that word
    let want = a.s(0).to_lowercase();
    let k = crate::envelope::SIZES.iter().position(|s| {
        let key = s.0.split(" (").next().unwrap_or("").to_lowercase();
        want.split_whitespace().any(|w| w == key) || want.contains(&key) && key.len() > 2
    });
    let Some(k) = k else { return err("Envelope size not found") };
    ENV.with(|e| e.borrow_mut().size = k);
    ok()
}

fn envelope_end(wp: &mut Wp, how: i64) -> R {
    env_on()?;
    if in_sub(wp) {
        sub_exit(wp)?;
    }
    let env = ENV.with(|e| std::mem::take(&mut *e.borrow_mut()));
    if !(0..=3).contains(&how) {
        return err(INVALID);
    }
    if how < 2 {
        return ok();
    }
    let mail = crate::comments::els_to_text(&env.mail).trim().to_string();
    if mail.is_empty() {
        return err("No mailing address");
    }
    // the envelope is the last page of the document (Print: it is put
    // there too, to be printed as that page)
    let (_, w, h) = crate::envelope::SIZES[env.size.min(crate::envelope::SIZES.len() - 1)];
    let mut shape = crate::envelope::Env::new(w, h);
    if let Some((r, m)) = env.pos {
        (shape.ret, shape.mail) = (r, m);
    }
    shape.bar = env.bar.clone();
    let page = crate::envelope::page_els(&shape, if env.omit_return { "" } else { &env.ret }, &mail);
    let e = wp.ed();
    e.cursor = e.doc.els.len();
    e.insert_els(&page);
    wp.after_edit();
    if env.save_return {
        let keep = crate::settings::pack_lines(&env.ret);
        return setting(wp, move |s| s.envelope_return = keep);
    }
    ok()
}

// ------------------------------------------------------------------ labels

fn labels_def(a: &Args) -> Result<PaperDef, Stop> {
    let name = a.s(1).trim().to_string();
    let n = |i: usize| a.wpu(i);
    let (cols, rows) = (a.int(5), a.int(6));
    if name.is_empty() || !(1..=100).contains(&cols) || !(1..=100).contains(&rows) || n(3) <= 0 || n(4) <= 0 || n(7) <= 0 || n(8) <= 0 {
        return err(INVALID);
    }
    let labels = Labels { w: n(7), h: n(8), cols: cols as u32, rows: rows as u32, left: n(9), top: n(10), gap_row: n(11), gap_col: n(12), ml: n(13), mr: n(14), mt: n(15), mb: n(16) };
    Ok(PaperDef { name, paper: Paper { w: n(3), h: n(4), ty: "Labels".into(), labels: Some(labels) } })
}

fn labels_named(name: &str) -> Option<usize> {
    crate::fmt::load_papers().iter().position(|d| d.paper.labels.is_some() && d.name.eq_ignore_ascii_case(name.trim()))
}

// -------------------------------------------------------------------- sort

thread_local! {
    /// What the Sort* commands have said so far (None: the record type follows the text).
    pub(crate) static SORT: RefCell<(SortDef, bool)> = RefCell::new((SortDef::new(RecType::Line), false));
}

fn sort_keys(a: &Args) -> R {
    // five values for each key
    if a.len() == 0 || a.len() % 5 != 0 || a.len() > 45 {
        return err(INVALID);
    }
    let mut keys = vec![];
    let first_desc = a.int(4) != 0;
    for k in (0..a.len()).step_by(5) {
        let v = |i: usize| a.int_or(k + i, 1);
        if v(0) == 0 || v(1) == 0 || v(2) == 0 {
            return err(INVALID);
        }
        keys.push(Key { field: v(0) as i32, line: v(1) as i32, word: v(2) as i32, numeric: a.int(k + 3) != 0, against: (a.int(k + 4) != 0) != first_desc });
    }
    SORT.with(|s| {
        let mut s = s.borrow_mut();
        s.0.keys = keys;
        s.0.descending = first_desc;
    });
    ok()
}

fn sort(wp: &mut Wp, a: &Args) -> R {
    let screen = |x: &str| x.trim().is_empty() || x.trim().eq_ignore_ascii_case("(screen)");
    let (src, dst) = (a.s(0), a.s(1));
    let (mut def, kind_said) = SORT.with(|s| s.borrow().clone());
    // the text: a file, the block, the table of the cursor, the document
    let (els, range, table) = if screen(&src) {
        let block = wp.ed_ref().block_range();
        let rows = crate::sort::table_rows(wp);
        wp.ed().block_anchor = None;
        let all = &wp.ed_ref().doc.els;
        let (r, table) = match rows {
            Some(r) => (r, true),
            None => (block.unwrap_or((0, all.len())), false),
        };
        (all[r.0..r.1].to_vec(), Some(r), table)
    } else {
        match crate::fileio::load(&crate::mac6c::file_path(wp, &src)?) {
            Ok(d) => (d.els, None, false),
            Err(e) => return err(&format!("File not found — {src} ({e})")),
        }
    };
    if table {
        def.kind = RecType::Table;
    } else if !kind_said || def.kind == RecType::Table {
        def.kind = if els.iter().any(|e| matches!(e, El::Code(Code::Merge(n)) if n == "END RECORD")) { RecType::Merge } else { RecType::Line };
    }
    let sorted = match crate::sort::sort_from(&els, &def, range.map_or(Default::default(), |r| crate::editor::attrs_open(&wp.ed_ref().doc, r.0)), range.is_some() && screen(&dst)) {
        Ok(s) => s,
        Err(e) => return err(&format!("Select statement — {e}")),
    };
    match (screen(&dst), range) {
        (false, _) => {
            let mut d = Document::new();
            d.els = sorted;
            if let Err(e) = crate::fileio::save(&crate::mac6c::file_path(wp, &dst)?, &d) {
                return err(&e.to_string());
            }
        }
        (true, Some((from, to))) => {
            let e = wp.ed();
            let mut all = e.doc.els.clone();
            all.splice(from..to, sorted);
            e.set_els(all);
            e.cursor = from.min(e.doc.els.len());
            e.settle();
        }
        (true, None) => wp.ed().insert_els(&sorted),
    }
    wp.after_edit();
    ok()
}

// ------------------------------------------------------------------- merge

/// A merge code with its parameters (`a;b` for a command with several).
fn merge_code(wp: &mut Wp, a: &Args) -> R {
    let Some((name, _)) = u8::try_from(a.int(0)).ok().and_then(crate::merge::wp6_code) else { return err(INVALID) };
    let (fixed, list) = crate::merge::COMMANDS.iter().chain(crate::merge::COMMANDS6).find(|c| c.0 == name).map_or((0, false), |c| (c.1 as usize, c.2));
    let given = a.s(1);
    let mut params: Vec<String> = if fixed == 0 && !list {
        vec![]
    } else if fixed <= 1 && !list {
        vec![given]
    } else {
        given.split(';').map(str::to_string).collect()
    };
    while params.len() < fixed {
        params.push(String::new());
    }
    if in_sub(wp) || !in_dialog(wp) {
        wp.ed().insert_els(&crate::merge::command_els(name, &params, list));
        wp.after_edit();
    }
    ok()
}

fn merge_run(wp: &mut Wp, a: &Args) -> R {
    // (the clipboard as a form or as data: not here)
    let form = match a.int_or(0, 0) {
        0 => String::new(),
        2 => a.s(1).trim().to_string(),
        _ => return err(INVALID),
    };
    let data = match a.int_or(2, 0) {
        0 => String::new(),
        2 => a.s(3).trim().to_string(),
        _ => return err(INVALID),
    };
    let output = match a.int_or(4, 1) {
        0 => 0,
        1 => 1,
        2 => 3,
        3 => 2,
        _ => return err(INVALID),
    };
    let file = a.s(5).trim().to_string();
    if a.int_or(0, 0) == 2 && form.is_empty() || a.int_or(2, 0) == 2 && data.is_empty() || output == 3 && file.is_empty() {
        return err(INVALID);
    }
    crate::merge::merge62::set_opts(|o| {
        o.form = form;
        o.data = data;
        o.output = output;
        o.file = file;
    });
    let o = crate::merge::merge62::opts();
    // (a form that stops for the keyboard shows its own screen and waits)
    if let Some(s) = crate::merge::merge62::run(wp, &o) {
        wp.push(s);
    }
    ok()
}

fn merge_display(n: i64) -> Result<u8, Stop> {
    // Hide!, Show!, Icon! → hidden, full, as markers
    match n {
        0 => Ok(2),
        1 => Ok(0),
        2 => Ok(1),
        _ => err(INVALID),
    }
}

fn merge_show(wp: &mut Wp, mode: u8) -> R {
    crate::merge::set_display(mode);
    for e in wp.docs.iter_mut() {
        e.relayout();
    }
    wp.after_edit();
    ok()
}

// ---------------------------------------------------------------- commands

fn note_number_display(wp: &mut Wp, _: &Args) -> R {
    // (the text of a footnote or endnote is being edited, nothing over it: the sub-editor
    // on top is a note's, whoever opened it; a header or a box's text is no note)
    let in_note = in_sub(wp) && crate::subedit::current(wp).is_some_and(|s| s.sub_kind() == crate::subedit::SubKind::Note);
    if !in_note {
        return err("Not in the text of a footnote or endnote");
    }
    ed(wp, |e| e.insert_els(&[crate::notes::num_code()]))
}

pub const CMDS: &[(&str, H)] = &[
    // ---- footnotes and endnotes
    ("FootnoteCreate", |wp, _| note_create(wp, NoteKind::Foot)),
    ("EndnoteCreate", |wp, _| note_create(wp, NoteKind::End)),
    ("FootnoteEdit", |wp, a| note_edit(wp, a, NoteKind::Foot)),
    ("EndnoteEdit", |wp, a| note_edit(wp, a, NoteKind::End)),
    ("FootnoteNewNumber", |wp, a| note_new_number(wp, false, a.int(0))),
    ("EndnoteNewNumber", |wp, a| note_new_number(wp, true, a.int(0))),
    // (the number of the next note one up or one down: a new number here)
    ("FootnoteNumberIncrement", |wp, _| {
        let n = note_number(wp, false) as i64 + 2;
        note_new_number(wp, false, n)
    }),
    ("FootnoteNumberDecrement", |wp, _| {
        let n = note_number(wp, false) as i64;
        note_new_number(wp, false, n.max(1))
    }),
    ("EndnoteNumberIncrement", |wp, _| {
        let n = note_number(wp, true) as i64 + 2;
        note_new_number(wp, true, n)
    }),
    ("EndnoteNumberDecrement", |wp, _| {
        let n = note_number(wp, true) as i64;
        note_new_number(wp, true, n.max(1))
    }),
    // (in the text of a note: its number there, the `[Note Num]` code)
    ("FootnoteNumberDisplay", note_number_display),
    ("EndnoteNumberDisplay", note_number_display),
    ("FootnoteNumberMethod", |wp, a| note_method(wp, a, false)),
    ("EndnoteNumberMethod", |wp, a| note_method(wp, a, true)),
    ("FootnotePosition", |wp, a| {
        let bottom = a.int(0) == 0;
        note_opt(wp, false, |o| {
            o.bottom = bottom;
            true
        })
    }),
    ("FootnoteContinuedMessage", |wp, a| {
        let on = a.on(0, true);
        note_opt(wp, false, |o| {
            o.continued = on;
            true
        })
    }),
    ("FootnoteRestartEachPage", |wp, a| {
        let on = a.on(0, true);
        note_opt(wp, false, |o| {
            o.per_page = on;
            true
        })
    }),
    ("FootnotesSpaceBetween", |wp, a| {
        let v = a.wpu(0);
        note_opt(wp, false, |o| {
            o.between = v;
            (0..=4800).contains(&v)
        })
    }),
    ("EndnotesSpaceBetween", |wp, a| {
        let v = a.wpu(0);
        note_opt(wp, true, |o| {
            o.between = v;
            (0..=4800).contains(&v)
        })
    }),
    ("FootnoteMinimum", |wp, a| {
        let v = a.wpu(0);
        note_opt(wp, false, |o| {
            o.keep = v;
            v >= 0
        })
    }),
    ("EndnoteMinimum", |wp, a| {
        let v = a.wpu(0);
        note_opt(wp, true, |o| {
            o.keep = v;
            v >= 0
        })
    }),
    // (the line here is none, two inches or from margin to margin)
    ("FootnoteSeparatorLine", |wp, a| {
        let line = match (a.int(0), a.int_or(2, 0)) {
            (127, _) => 0,
            (0..=9 | 126, 1) => 2,
            (0..=9 | 126, _) => 1,
            _ => return err(INVALID),
        };
        note_opt(wp, false, |o| {
            o.line = line;
            true
        })
    }),
    // the endnotes so far come here; Yes!: their numbers start again
    ("EndnotePlacement", |wp, a| {
        let restart = a.on(0, true);
        ed(wp, |e| {
            e.insert_code(Code::Fmt(Fmt::EndPlace));
            if restart {
                e.insert_code(Code::Fmt(Fmt::NoteNum { end: true, n: 1 }));
            }
            e.insert_code(Code::HPg);
        })
    }),
    // ---- comments
    ("CommentCreate", |wp, _| {
        sub_free(wp)?;
        crate::comments::create(wp);
        ok()
    }),
    ("CommentEdit", |wp, _| {
        sub_free(wp)?;
        crate::comments::edit(wp);
        ok()
    }),
    ("CommentConvert", |wp, _| {
        crate::comments::convert_to_text(wp);
        wp.after_edit();
        ok()
    }),
    ("CommentsDisplaySetup", |wp, a| {
        let on = a.on(0, true);
        setting(wp, move |s| s.comments_display = on)
    }),
    // ---- bookmarks (as the Bookmark box: at the cursor, or around the block)
    ("BookmarkCreate", |wp, a| {
        let name = a.s(0);
        if name.trim().is_empty() {
            return err(INVALID);
        }
        let done = crate::bookmarks::create(wp, &name);
        flashed(wp, done)
    }),
    ("BookmarkFind", |wp, a| bookmark_find(wp, &a.s(0), false)),
    ("BookmarkBlock", |wp, a| bookmark_find(wp, &a.s(0), true)),
    ("BookmarkDelete", |wp, a| bookmark_delete(wp, &a.s(0))),
    ("BookmarkMove", |wp, a| bookmark_move(wp, &a.s(0))),
    ("BookmarkRename", |wp, a| {
        let (old, new) = (bookmark_at(wp, &a.s(0))?, a.s(1).trim().to_string());
        if new.is_empty() {
            return err(INVALID);
        }
        let done = crate::bookmarks::rename(wp, &old, &new);
        flashed(wp, done)
    }),
    ("QuickmarkSetOnSave", |wp, a| {
        let on = a.on(0, true);
        setting(wp, move |s| s.quickmark_on_save = on)
    }),
    ("QuickmarkSet", |wp, _| {
        crate::links::set_quickmark(wp);
        wp.message = None;
        ok()
    }),
    ("QuickmarkMove", |wp, _| {
        bookmark_at(wp, crate::links::QUICKMARK)?;
        crate::links::set_quickmark(wp);
        wp.message = None;
        ok()
    }),
    ("QuickmarkFind", |wp, _| bookmark_find(wp, crate::links::QUICKMARK, false)),
    ("QuickmarkDelete", |wp, _| bookmark_delete(wp, crate::links::QUICKMARK)),
    // ---- hidden text, redline, compare
    ("HiddenText", |wp, a| {
        let on = a.on(0, true);
        if wp.ed_ref().block_anchor.is_some() {
            if on {
                wp.attr_block(Attr::Hidden);
            }
        } else {
            let e = wp.ed();
            if e.doc.attrs_at(e.cursor).has(Attr::Hidden) != on {
                e.toggle_attr(Attr::Hidden);
            }
        }
        wp.after_edit();
        ok()
    }),
    ("HiddenTextShowAll", |wp, a| {
        crate::extras::show_hidden(wp, a.on(0, true));
        wp.message = None;
        ok()
    }),
    // (printer dependent, left margin, alternating, right margin)
    ("RedlineMethod", |wp, a| {
        let m = a.int(0);
        if !(0..=3).contains(&m) {
            return err(INVALID);
        }
        let e = wp.ed();
        if e.doc.opts.redline != m as u8 {
            e.doc.opts.redline = m as u8;
            e.modified = true;
        }
        ok()
    }),
    ("RedlineCharacter", |wp, a| {
        let c = a.s(0).chars().next().unwrap_or('|');
        let e = wp.ed();
        if e.doc.opts.redline_char != c {
            e.doc.opts.redline_char = c;
            e.modified = true;
        }
        ok()
    }),
    ("DocCompare", |wp, a| {
        // (the comparison is by words whatever the unit asked for)
        let p = crate::mac6c::file_path(wp, &a.s(0))?;
        match crate::fileio::load(&p) {
            Ok(old) => crate::track::compare_into_current(wp, &old),
            Err(e) => return err(&format!("File not found — {} ({e})", a.s(0))),
        }
        wp.after_edit();
        ok()
    }),
    ("DocCompareRemoveRedline", |wp, a| {
        let leave = a.int(0) == 1;
        ed(wp, |e| {
            e.snapshot();
            let mut els = crate::marktext::remove_redline(&e.doc.els);
            if leave {
                // only what was struck out goes: the redline marks stay
                let (mut out, mut strike) = (Vec::with_capacity(e.doc.els.len()), false);
                for x in &e.doc.els {
                    match x {
                        El::Code(Code::AttrOn(Attr::Strikeout)) => strike = true,
                        El::Code(Code::AttrOff(Attr::Strikeout)) => strike = false,
                        _ if strike => {}
                        _ => out.push(x.clone()),
                    }
                }
                els = out;
            }
            e.doc.els = els;
            e.doc.normalize_attrs();
            e.cursor = e.cursor.min(e.doc.els.len());
            e.dirty();
        })
    }),
    // ---- date, language
    ("DateText", |wp, _| {
        let s = crate::menus::format_date(&wp.date_format(), crate::fmtmenu::german_dates(wp));
        crate::mac6c::type_text(wp, &s);
        ok()
    }),
    ("DateCode", |wp, _| {
        let f = wp.date_format();
        code(wp, Code::DateCode(f))
    }),
    ("DateFormat", |wp, a| {
        let f = date_format6(&a.s(0));
        if f.trim().is_empty() {
            return err(INVALID);
        }
        wp.set_date_format(&f);
        ok()
    }),
    ("Language", |wp, a| {
        let l = a.s(0).trim().to_ascii_uppercase();
        if l.len() != 2 || !l.chars().all(|c| c.is_ascii_alphabetic()) {
            return err(INVALID);
        }
        if crate::fmt::state_at(&wp.ed_ref().doc, wp.ed_ref().cursor).lang == l {
            return ok();
        }
        format(wp, Code::Fmt(Fmt::Lang(l)))
    }),
    // ---- table of contents, lists, index, table of authorities
    ("ToCMark", |wp, a| {
        block(wp)?;
        let n = a.int(0);
        if !(1..=5).contains(&n) {
            return err(INVALID);
        }
        crate::marktext::mark_block(wp, false, n as u8);
        ok()
    }),
    ("ToCDefinition", toc_definition),
    ("ListMark", |wp, a| {
        block(wp)?;
        let n = list_no(&a.s(0), true)?;
        crate::marktext::mark_block(wp, true, n);
        ok()
    }),
    ("ListDefinitionCreate", |_, a| {
        let mode = mode_of(a, 2)?;
        let n = list_no(&a.s(0), true)?;
        DEFS.with(|d| d.borrow_mut().list_mode[n as usize - 1] = mode);
        ok()
    }),
    ("ListDefinitionMode", |_, a| {
        let mode = mode_of(a, 1)?;
        let n = list_no(&a.s(0), false)?;
        DEFS.with(|d| d.borrow_mut().list_mode[n as usize - 1] = mode);
        ok()
    }),
    ("ListDefinitionRename", |_, a| {
        let n = list_no(&a.s(0), false)?;
        let new = a.s(1).trim().to_string();
        DEFS.with(|d| match d.borrow_mut().lists.iter_mut().find(|x| x.eq_ignore_ascii_case(a.s(0).trim())) {
            Some(x) if !new.is_empty() => {
                *x = new;
                let _ = n;
                ok()
            }
            _ => err(INVALID),
        })
    }),
    ("ListDefinitionDelete", |_, a| {
        list_no(&a.s(0), false)?;
        DEFS.with(|d| {
            if let Some(x) = d.borrow_mut().lists.iter_mut().find(|x| x.eq_ignore_ascii_case(a.s(0).trim())) {
                x.clear();
            }
        });
        ok()
    }),
    // the list is generated where this stands
    ("ListDefinition", |wp, a| {
        let n = list_no(&a.s(0), false)?;
        let style = DEFS.with(|d| d.borrow().list_mode[n as usize - 1]);
        mark(wp, Mark::DefList { n, style })
    }),
    ("IndexMark", |wp, a| {
        let heading = if a.has(0) {
            a.s(0)
        } else {
            match wp.ed_ref().block_els() {
                Some(els) => crate::mac6c::plain(&els),
                None => crate::marktext::word_at_cursor(wp),
            }
        };
        if heading.trim().is_empty() {
            return err(INVALID);
        }
        mark_at_block(wp, Mark::Index { heading: heading.trim().to_string(), sub: a.s(1).trim().to_string() })
    }),
    ("IndexDefinition", |wp, a| {
        let style = mode_of(a, 2)?;
        mark(wp, Mark::DefIndex { style, concordance: a.s(4).trim().to_string() })
    }),
    ("ToAMark", toa_mark),
    ("ToAMarkShortForm", |wp, a| {
        let short = a.s(0).trim().to_string();
        if short.is_empty() {
            return err(INVALID);
        }
        mark_at_block(wp, Mark::ToA { section: 0, short, full: String::new() })
    }),
    ("ToAEditFullForm", toa_edit_full),
    ("ToAEditShortForm", |wp, a| {
        let (old, new) = (a.s(0).trim().to_string(), a.s(1).trim().to_string());
        toa_full(wp, &old)?;
        if new.is_empty() {
            return err(INVALID);
        }
        ed(wp, |e| {
            e.snapshot();
            for x in e.doc.els.iter_mut() {
                if let El::Code(Code::Mark(Mark::ToA { short, .. })) = x {
                    if short.eq_ignore_ascii_case(&old) {
                        *short = new.clone();
                    }
                }
            }
            e.dirty();
        })
    }),
    ("ToAEditSection", |wp, a| {
        let idx = toa_full(wp, &a.s(0))?;
        let n = toa_no(&a.s(1), true)?;
        ed(wp, |e| {
            e.snapshot();
            if let Some(El::Code(Code::Mark(Mark::ToA { section, .. }))) = e.doc.els.get_mut(idx) {
                *section = n;
            }
            e.dirty();
        })
    }),
    ("ToADefinitionCreate", |_, a| {
        let dots = mode_of(a, 2)? == 4;
        let n = toa_no(&a.s(0), true)?;
        DEFS.with(|d| d.borrow_mut().toa[n as usize - 1] = (dots, a.on(3, false)));
        ok()
    }),
    ("ToADefinitionMode", |_, a| {
        let dots = mode_of(a, 1)? == 4;
        let n = toa_no(&a.s(0), false)?;
        DEFS.with(|d| d.borrow_mut().toa[n as usize - 1].0 = dots);
        ok()
    }),
    ("ToADefinitionUnderline", |_, a| {
        let n = toa_no(&a.s(0), false)?;
        DEFS.with(|d| d.borrow_mut().toa[n as usize - 1].1 = a.on(1, true));
        ok()
    }),
    ("ToADefinitionRename", |_, a| {
        toa_no(&a.s(0), false)?;
        let new = a.s(1).trim().to_string();
        DEFS.with(|d| match d.borrow_mut().toas.iter_mut().find(|x| x.eq_ignore_ascii_case(a.s(0).trim())) {
            Some(x) if !new.is_empty() => {
                *x = new;
                ok()
            }
            _ => err(INVALID),
        })
    }),
    ("ToADefinitionDelete", |_, a| {
        toa_no(&a.s(0), false)?;
        DEFS.with(|d| {
            if let Some(x) = d.borrow_mut().toas.iter_mut().find(|x| x.eq_ignore_ascii_case(a.s(0).trim())) {
                x.clear();
            }
        });
        ok()
    }),
    // the section is generated where this stands
    ("ToADefinition", |wp, a| {
        let section = toa_no(&a.s(0), false)?;
        let (dots, underline) = DEFS.with(|d| d.borrow().toa[section as usize - 1]);
        mark(wp, Mark::DefToA { section, dots, underline, blank: true })
    }),
    // ---- cross-references
    ("CrossRefMarkReference", |wp, a| {
        let (name, kind) = (a.s(0).trim().to_string(), ref_kind(a.int(1), a.int_or(2, 0))?);
        if name.is_empty() {
            return err(INVALID);
        }
        mark(wp, Mark::Ref { name, kind, text: "?".into() })
    }),
    ("CrossRefMarkTarget", |wp, a| {
        let name = a.s(0).trim().to_string();
        if name.is_empty() {
            return err(INVALID);
        }
        mark(wp, Mark::Target { name })
    }),
    // Both: the reference is remembered here, the macro moves the cursor
    // to the target, CrossRefBothTarget puts the two codes
    ("CrossRefBothReference", |wp, a| {
        let (name, kind) = (a.s(0).trim().to_string(), ref_kind(a.int(1), a.int_or(2, 0))?);
        if name.is_empty() {
            return err(INVALID);
        }
        let at = wp.ed_ref().cursor;
        BOTH.with(|b| *b.borrow_mut() = Some((at, name, kind)));
        ok()
    }),
    // (the cursor is moved in the document itself: nothing to enter here)
    ("CrossRefEnterSubstructure", |_, _| if BOTH.with(|b| b.borrow().is_some()) { ok() } else { err("CrossRefBothReference comes first") }),
    ("CrossRefBothTarget", |wp, _| cross_ref_both_target(wp)),
    // ---- generate, master documents
    ("GenerateDoc", |wp, _| {
        crate::marktext::run_generate(wp);
        // (the message of success is not one of the macro)
        if wp.message.as_deref().is_some_and(|m| m.starts_with('*')) {
            wp.message = None;
        }
        ok()
    }),
    ("SubdocInclude", |wp, a| {
        let f = a.s(0).trim().to_string();
        if f.is_empty() {
            return err(INVALID);
        }
        mark(wp, Mark::Subdoc(f))
    }),
    ("MasterDocExpand", |wp, a| master_expand(wp, a.has(0).then(|| a.s(0)))),
    ("MasterDocCondense", |wp, a| master_condense(wp, a.has(0).then(|| a.s(0)), a.int_or(1, 2) != 0)),
    // the subdocument codes of that name get the new one (an expanded
    // subdocument is saved under it when it is condensed)
    ("SubdocRename", |wp, a| {
        let (old, new) = (a.s(0), a.s(1).trim().to_string());
        if new.is_empty() {
            return err(INVALID);
        }
        let hit = |f: &String| same_file(&old, f);
        let e = wp.ed_ref();
        if !e.doc.els.iter().any(|x| matches!(x, El::Code(Code::Mark(Mark::Subdoc(f) | Mark::SubdocStart(f) | Mark::SubdocEnd(f))) if hit(f))) {
            return Err(Stop::NotFound);
        }
        ed(wp, |e| {
            e.snapshot();
            for x in e.doc.els.iter_mut() {
                if let El::Code(Code::Mark(Mark::Subdoc(f) | Mark::SubdocStart(f) | Mark::SubdocEnd(f))) = x {
                    if hit(f) {
                        *f = new.clone();
                    }
                }
            }
            e.dirty();
        })
    }),
    // ---- outline
    ("OutlineBeginNew", |wp, a| {
        let d = outline_def(wp, &a.val(0))?;
        put_def(wp, d);
        ed(wp, |e| {
            e.insert_code(Code::Outline(true));
            e.insert_code(Code::ParNum(None));
        })
    }),
    ("OutlineEnd", |wp, _| code(wp, Code::Outline(false))),
    ("OutlineStyleSelect", |wp, a| {
        let d = outline_def(wp, &a.val(0))?;
        put_def(wp, d);
        wp.after_edit();
        ok()
    }),
    ("OutlineParagraphNumber", |wp, a| {
        let level = match a.int_or(0, 0) {
            0 if !a.has(0) => None,
            l @ 1..=8 => Some(l as u8),
            _ => return err(INVALID),
        };
        code(wp, Code::ParNum(level))
    }),
    ("OutlineSetParagraphNumber", |wp, a| {
        let t = a.s(0);
        if t.trim().is_empty() {
            return err(INVALID);
        }
        let e = wp.ed_ref();
        let mut d = crate::styles::def_at(&e.doc, e.cursor);
        d.set_start_text(t.trim());
        format(wp, Code::ParNumDef(d))
    }),
    ("OutlineChangeToBodyText", |wp, _| {
        crate::outline::to_text(wp);
        ok()
    }),
    ("OutlineNumberToggleKey", |wp, _| {
        crate::outline::toggle_item(wp);
        ok()
    }),
    ("OutlineFamilyPromote", |wp, _| {
        crate::outline::change_level(wp, -1);
        ok()
    }),
    ("OutlineFamilyDemote", |wp, _| {
        crate::outline::change_level(wp, 1);
        ok()
    }),
    ("OutlineParagraphPromote", |wp, _| para_level(wp, false)),
    ("OutlineParagraphDemote", |wp, _| para_level(wp, true)),
    ("OutlineFamilyDragUp", |wp, _| {
        crate::outline::move_family(wp, false);
        ok()
    }),
    ("OutlineFamilyDragDown", |wp, _| {
        crate::outline::move_family(wp, true);
        ok()
    }),
    // the cursor from item to item (Family: the items of this level or above)
    ("OutlineFamilyUp", |wp, _| {
        crate::outline::step_item(wp, false, true);
        ok()
    }),
    ("OutlineFamilyDown", |wp, _| {
        crate::outline::step_item(wp, true, true);
        ok()
    }),
    ("OutlineFamilyLeft", |wp, _| {
        crate::outline::step_item(wp, false, false);
        ok()
    }),
    ("OutlineFamilyRight", |wp, _| {
        crate::outline::step_item(wp, true, false);
        ok()
    }),
    ("OutlineUp", |wp, _| {
        crate::outline::step_item(wp, false, false);
        ok()
    }),
    ("OutlineDown", |wp, _| {
        crate::outline::step_item(wp, true, false);
        ok()
    }),
    ("OutlineTop", |wp, _| outline_edge(wp, true)),
    ("OutlineBottom", |wp, _| outline_edge(wp, false)),
    ("OutlineFamilySelect", |wp, _| {
        let (s, t) = family(wp)?;
        ed(wp, |e| {
            e.block_anchor = Some(s);
            e.cursor = t;
        })
    }),
    ("OutlineParagraphSelect", |wp, _| {
        let (s, t) = para(wp);
        ed(wp, |e| {
            e.block_anchor = Some(s);
            e.cursor = t;
        })
    }),
    // Cut, Move and Copy of a family or a paragraph: as Cut, CutAndPaste
    // and CopyAndPaste with it blocked (MoveModeEnd puts it at the cursor)
    ("OutlineFamilyCut", |wp, a| {
        let r = family(wp)?;
        with_block(wp, r, "cut", a)
    }),
    ("OutlineFamilyMove", |wp, a| {
        let r = family(wp)?;
        with_block(wp, r, "cutandpaste", a)
    }),
    ("OutlineFamilyCopy", |wp, a| {
        let r = family(wp)?;
        with_block(wp, r, "copyandpaste", a)
    }),
    ("OutlineParagraphDelete", |wp, a| {
        let r = wp.ed_ref().block_range().unwrap_or_else(|| para(wp));
        with_block(wp, r, "cut", a)
    }),
    ("OutlineParagraphMove", |wp, a| {
        let r = wp.ed_ref().block_range().unwrap_or_else(|| para(wp));
        with_block(wp, r, "cutandpaste", a)
    }),
    ("OutlineParagraphCopy", |wp, a| {
        let r = wp.ed_ref().block_range().unwrap_or_else(|| para(wp));
        with_block(wp, r, "copyandpaste", a)
    }),
    ("OutlineParagraphDragUp", |wp, _| para_drag(wp, false)),
    ("OutlineParagraphDragDown", |wp, _| para_drag(wp, true)),
    // the number and its paragraph one line down
    ("OutlineParagraphNumberDrag", |wp, _| {
        let (s, _) = para(wp);
        ed(wp, |e| {
            let c = e.cursor;
            e.cursor = s;
            e.insert_code(Code::HRt);
            e.cursor = c + 1;
        })
    }),
    ("OutlineBodyText", |wp, a| {
        let hide = if a.has(0) { a.int(0) != 0 } else { !wp.ed_ref().outline.hide_body };
        outline_body(wp, hide);
        ok()
    }),
    ("OutlineShow", |wp, a| {
        let n = a.int_or(0, 0);
        if !(0..=8).contains(&n) {
            return err(INVALID);
        }
        crate::outline::show_levels(wp, n as u8);
        if a.has(1) && !wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR")) {
            outline_body(wp, a.int(1) != 0);
        }
        ok()
    }),
    ("OutlineBarSetup", |wp, a| {
        let on = a.on(0, true);
        setting(wp, move |s| s.outline_bar = on)
    }),
    // ---- styles (of the document; paired or open)
    ("StyleCreate", style_create),
    ("StyleEditBegin", |wp, a| {
        in_doc(a, 1)?;
        let Some(st) = wp.ed_ref().doc.styles.iter().find(|s| s.name.eq_ignore_ascii_case(a.s(0).trim())).cloned() else { return err("Style not found") };
        STYLE.with(|s| *s.borrow_mut() = Some((st.name.clone(), Some(st))));
        ok()
    }),
    ("StyleEditEnd", |wp, a| {
        if in_sub(wp) {
            sub_exit(wp)?;
        }
        let Some((name, was)) = STYLE.with(|s| s.borrow_mut().take()) else { return err("StyleEditBegin comes first") };
        if let (false, Some(was)) = (a.on(0, true), was) {
            // Cancel!: the style as it was
            let e = wp.ed();
            crate::styles_ui::rename_style(&mut e.doc, &name, &was.name);
            if let Some(s) = e.doc.styles.iter_mut().find(|s| s.name == name) {
                *s = was;
            }
        }
        sort_styles(wp);
        modified(wp)
    }),
    ("StyleDescription", |wp, a| style_edit(wp, |s| s.description = a.s(0))),
    ("StyleType", |wp, a| {
        let kind = style_kind(a.int(0))?;
        style_edit(wp, |s| {
            s.kind = kind;
            if kind == StyleKind::Open {
                s.on.append(&mut s.off);
            }
        })
    }),
    ("StyleEnterKeySetting", |wp, a| {
        let enter = match a.int(0) {
            0 => EnterAction::HRt,
            4 => EnterAction::Off,
            12 => EnterAction::OffOn,
            _ => return err(INVALID),
        };
        style_edit(wp, |s| s.enter = enter)
    }),
    ("StyleRename", |wp, a| {
        let new = a.s(0).trim().to_string();
        let Some(old) = STYLE.with(|s| s.borrow().as_ref().map(|x| x.0.clone())) else { return err("StyleEditBegin comes first") };
        if new.is_empty() || new != old && crate::styles::find_style(&wp.ed_ref().doc, &new).is_some() {
            return err(INVALID);
        }
        style_edit(wp, |s| s.name = new.clone())?;
        crate::styles_ui::rename_style(&mut wp.ed().doc, &old, &new);
        STYLE.with(|s| {
            if let Some(x) = s.borrow_mut().as_mut() {
                x.0 = new;
            }
        });
        modified(wp)
    }),
    ("StyleCodes", style_codes),
    ("StyleOn", style_on),
    ("StyleOff", |wp, _| {
        crate::styles_ui::style_off(wp);
        ok()
    }),
    ("StyleDelete", |wp, a| {
        in_doc(a, 2)?;
        let Some(name) = wp.ed_ref().doc.styles.iter().find(|s| s.name.eq_ignore_ascii_case(a.s(0).trim())).map(|s| s.name.clone()) else { return err("Style not found") };
        let how = match a.int_or(1, 5) {
            4 => 1,
            5 => 0,
            _ => return err(INVALID),
        };
        crate::styles_ui::delete_style(wp, &name, how);
        wp.after_edit();
        ok()
    }),
    ("StyleCopy", |wp, a| {
        in_doc(a, 1)?;
        in_doc(a, 2)?;
        let new = a.s(3).trim().to_string();
        let Some(mut st) = wp.ed_ref().doc.styles.iter().find(|s| s.name.eq_ignore_ascii_case(a.s(0).trim())).cloned() else { return err("Style not found") };
        if new.is_empty() || crate::styles::find_style(&wp.ed_ref().doc, &new).is_some() {
            return err(INVALID);
        }
        st.name = new;
        wp.ed().doc.styles.push(st);
        sort_styles(wp);
        modified(wp)
    }),
    // the styles of a file come into the document (those of the same name are replaced)
    ("StyleRetrieve", |wp, a| {
        let p = crate::mac6c::file_path(wp, &a.s(0))?;
        match crate::styles::load_library_with(&p) {
            Ok(lib) => {
                crate::styles::merge_library(wp, lib, true);
                modified(wp)
            }
            Err(e) => err(&format!("File not found — {} ({e})", a.s(0))),
        }
    }),
    ("StyleSave", |wp, a| {
        let name = a.s(0).trim().to_string();
        if name.is_empty() {
            return err(INVALID);
        }
        let p = crate::mac6c::file_path(wp, &name)?;
        match crate::styles::save_library_with(&p, &wp.ed_ref().doc.styles, &wp.ed_ref().doc) {
            Ok(()) => ok(),
            Err(e) => err(&e.to_string()),
        }
    }),
    // the style library of Setup, Location of Files
    ("StyleDefaultPersonalLibrary", |wp, a| {
        let name = a.s(0).trim().to_string();
        setting(wp, move |s| s.style_library = (!name.is_empty()).then(|| std::path::PathBuf::from(name)))
    }),
    // ---- counters (the numbers of the five kinds of graphics boxes)
    ("CounterSetValue", |wp, a| {
        if !matches!(a.val(0), Val::Num(_)) {
            return err(INVALID);
        }
        let kind = box_kind(a.int(0))?;
        let n = match a.val(1) {
            Val::Arr(v) if v.len() == 1 => v[0].num() as i64,
            Val::Arr(_) => return err(INVALID),
            v => v.num() as i64,
        };
        if !(1..=100_000).contains(&n) {
            return err(INVALID);
        }
        format(wp, Code::BoxNewNum(kind, n as u32))
    }),
    ("CounterIncrement", |wp, a| counter_step(wp, a, 1)),
    ("CounterDecrement", |wp, a| counter_step(wp, a, -1)),
    // ---- hypertext (links)
    ("HypertextCreate", |wp, a| {
        let url = link_target(a)?;
        crate::links::insert_link(wp, &url);
        ok()
    }),
    ("HypertextEdit", |wp, a| {
        let url = link_target(a)?;
        let (on, _) = link_code(wp)?;
        ed(wp, |e| {
            e.snapshot();
            e.doc.els[on] = El::Code(Code::Link(url));
            e.dirty();
        })
    }),
    ("HypertextDelete", |wp, _| {
        let (on, off) = link_code(wp)?;
        ed(wp, |e| {
            e.snapshot();
            e.doc.els.remove(off);
            e.doc.els.remove(on);
            e.cursor -= usize::from(e.cursor > off) + usize::from(e.cursor > on);
            e.dirty();
        })
    }),
    ("HypertextNext", |wp, _| hypertext_step(wp, true)),
    ("HypertextPrevious", |wp, _| hypertext_step(wp, false)),
    ("HypertextJumpRun", |wp, _| {
        let e = wp.ed_ref();
        let Some(u) = crate::links::link_at(&e.doc.els, e.cursor) else { return Err(Stop::NotFound) };
        crate::mac6c::mark_prev(wp);
        crate::links::follow(wp, &u);
        if wp.message.as_deref().is_some_and(|m| m.starts_with("Opening")) {
            wp.message = None;
        }
        ok()
    }),
    // ---- envelope
    ("EnvelopeBegin", |wp, _| envelope_begin(wp, false)),
    ("EnvelopeSize", |_, a| envelope_size(a)),
    ("EnvelopeReturnAddressBegin", |wp, _| envelope_address(wp, false)),
    ("EnvelopeMailingAddressBegin", |wp, _| envelope_address(wp, true)),
    ("EnvelopeAddressEnd", |wp, _| sub_exit(wp)),
    ("EnvelopeOmitReturnAddress", |_, a| {
        env_on()?;
        ENV.with(|e| e.borrow_mut().omit_return = a.on(0, true));
        ok()
    }),
    ("EnvelopeSaveAddressAsDefault", |_, a| {
        env_on()?;
        ENV.with(|e| e.borrow_mut().save_return = a.on(0, true));
        ok()
    }),
    ("EnvelopeEnd", |wp, a| envelope_end(wp, a.int_or(0, 2))),
    // (Setup's envelope of 6.2 is the size of this envelope here: the box starts with the size used last)
    ("EnvelopeSizeSetup", |_, a| envelope_size(a)),
    // the POSTNET bar code above the mailing address (5, 9 or 11 digits; one of a merge field is not made here)
    ("EnvelopeBarcode", |_, a| {
        env_on()?;
        if a.int_or(1, 0) != 0 {
            return err("A bar code from a merge field is not available");
        }
        let Some(d) = crate::barcode::digits(&a.s(0)) else { return err(INVALID) };
        ENV.with(|e| e.borrow_mut().bar = Some(d));
        ok()
    }),
    // where the return and the mailing address start, across and down from the top left corner
    // (the envelope named is the one being made)
    ("EnvelopeAddressPosition", |_, a| {
        env_on()?;
        let v: Vec<i32> = (0..4).map(|i| a.wpu(i)).collect();
        if v.iter().any(|x| !(0..=24_000).contains(x)) {
            return err(INVALID);
        }
        ENV.with(|e| e.borrow_mut().pos = Some(((v[0], v[1]), (v[2], v[3]))));
        ok()
    }),
    // ---- labels (the label definitions of Paper Size/Type; no label files)
    ("LabelsSelect", |wp, a| {
        let Some(k) = labels_named(&a.s(1)) else { return err("Labels not found") };
        let p = crate::fmt::load_papers()[k].paper.clone();
        crate::fmtmenu::select_paper(wp, &p);
        wp.after_edit();
        ok()
    }),
    ("LabelsOff", |wp, _| {
        let e = wp.ed_ref();
        if let Some(p) = crate::fmt::state_at(&e.doc, e.cursor).paper.filter(|p| p.labels.is_some()) {
            crate::fmtmenu::select_paper(wp, &Paper { w: p.w, h: p.h, ty: "Standard".into(), labels: None });
            wp.after_edit();
        }
        ok()
    }),
    ("LabelsDefine", |_, a| {
        let d = labels_def(a)?;
        let mut v = crate::fmt::load_papers();
        match labels_named(&d.name) {
            Some(k) => v[k] = d,
            None => v.push(d),
        }
        if crate::mac6c::settings_files() {
            crate::fmt::save_papers(&v);
        }
        ok()
    }),
    ("LabelsDelete", |_, a| {
        let Some(k) = labels_named(&a.s(1)) else { return err("Labels not found") };
        let mut v = crate::fmt::load_papers();
        v.remove(k);
        if crate::mac6c::settings_files() {
            crate::fmt::save_papers(&v);
        }
        ok()
    }),
    // ---- sort
    ("SortType", |_, a| {
        // (parallel columns are not sorted here)
        let kind = match a.int(0) {
            0 => RecType::Para,
            1 => RecType::Line,
            3 => RecType::Table,
            4 => RecType::Merge,
            _ => return err(INVALID),
        };
        SORT.with(|s| {
            let mut s = s.borrow_mut();
            s.0.kind = kind;
            s.1 = true;
        });
        ok()
    }),
    ("SortKeys", |_, a| sort_keys(a)),
    ("SortSelectString", |_, a| {
        SORT.with(|s| s.borrow_mut().0.select = a.s(0));
        ok()
    }),
    ("SortAction", |_, a| {
        SORT.with(|s| s.borrow_mut().0.select_only = a.int(0) == 1);
        ok()
    }),
    ("Sort", sort),
    // ---- merge
    ("MergeCode", merge_code),
    ("MergeFileType", |wp, a| {
        let k = match a.int(0) {
            0 => 0,
            1 => 1,
            2 => 3,
            4 => 2,
            _ => return err(INVALID),
        };
        let e = wp.ed();
        if e.doc.opts.merge_kind != k {
            e.doc.opts.merge_kind = k;
            e.modified = true;
        }
        ok()
    }),
    ("MergeRun", merge_run),
    ("MergeFileAssociate", |_, a| {
        crate::merge::merge62::set_opts(|o| {
            o.form = a.s(0).trim().to_string();
            o.data = a.s(1).trim().to_string();
        });
        ok()
    }),
    ("MergeRepeat", |_, a| {
        let n = a.int_or(0, 1);
        if !(1..=10_000).contains(&n) {
            return err(INVALID);
        }
        crate::merge::merge62::set_opts(|o| o.repeat = n as usize);
        ok()
    }),
    ("MergeBlankField", |_, a| {
        crate::merge::merge62::set_opts(|o| o.remove_blank = a.int(0) == 1);
        ok()
    }),
    ("MergePageBreak", |_, a| {
        crate::merge::merge62::set_opts(|o| o.page_break = a.on(0, true));
        ok()
    }),
    ("MergeSelect", |_, a| {
        use crate::merge::Select;
        let (lo, hi) = (a.int_or(1, 0).max(0) as usize, a.int_or(2, 0).max(0) as usize);
        match a.int(0) {
            0 => crate::merge::merge62::set_opts(|o| o.select = Select::All),
            // (the records MergeMark has named)
            1 => crate::merge::merge62::set_opts(|o| {
                if !matches!(o.select, Select::Marked(_)) {
                    o.select = Select::Marked(vec![]);
                }
            }),
            2 => crate::merge::merge62::set_opts(|o| o.select = Select::Range(lo, hi)),
            _ => return err(INVALID),
        }
        ok()
    }),
    ("MergeMark", |_, a| {
        use crate::merge::Select;
        let n = a.int(0);
        if !(1..=1_000_000).contains(&n) {
            return err(INVALID);
        }
        crate::merge::merge62::set_opts(|o| {
            if !matches!(o.select, Select::Marked(_)) {
                o.select = Select::Marked(vec![]);
            }
            if let Select::Marked(m) = &mut o.select {
                if m.len() < n as usize {
                    m.resize(n as usize, false);
                }
                m[n as usize - 1] = true;
            }
        });
        ok()
    }),
    // up to three field names, then the conditions row by row
    ("MergeCondition", |_, a| {
        if a.len() > 15 {
            return err(INVALID);
        }
        let mut c = crate::merge::Conds::default();
        for k in 0..a.len() {
            let t = a.s(k);
            if k < 3 {
                c.fields[k] = t;
            } else {
                c.rows[(k - 3) / 3][(k - 3) % 3] = t;
            }
        }
        crate::merge::merge62::set_opts(|o| o.conds = c);
        ok()
    }),
    ("MergeCodesDisplayEdit", |wp, a| merge_show(wp, merge_display(a.int(0))?)),
    ("MergeCodesDisplayRun", |wp, a| merge_show(wp, merge_display(a.int(0))?)),
    ("MergeCodesDisplaySetup", |wp, a| {
        let mode = merge_display(a.int(0))?;
        crate::setup::change(wp, move |s| s.merge_display = mode);
        merge_show(wp, mode)
    }),
    // an envelope for each record: the Envelope* commands between the two
    ("MergeEnvelopeDefinitionBegin", |wp, _| envelope_begin(wp, true)),
    ("MergeEnvelopeDefinitionEnd", |wp, _| {
        env_on()?;
        if in_sub(wp) {
            sub_exit(wp)?;
        }
        let env = ENV.with(|e| std::mem::take(&mut *e.borrow_mut()));
        crate::merge::merge62::set_opts(|o| o.envelope = Some(crate::merge::merge62::Envelope { size: env.size, ret: if env.omit_return { String::new() } else { env.ret }, mail: env.mail }));
        ok()
    }),
    ("MergeEnvelope", |wp, a| {
        let ret = crate::settings::unpack_lines(&wp.settings.envelope_return);
        crate::merge::merge62::set_opts(|o| {
            if !a.on(0, true) {
                o.envelope = None;
            } else if o.envelope.is_none() {
                o.envelope = Some(crate::merge::merge62::Envelope { size: 0, ret, mail: vec![] });
            }
        });
        ok()
    }),
];

#[cfg(test)]
mod tests {
    use crate::doc::{Code, El, NoteKind, StyleKind};
    use crate::mac6_tests::{run, start, text, wp};

    /// Settings that a command changes go to a folder of the tests, not the user's.
    fn sandbox() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    }

    fn run_wp(src: &str) -> crate::ui::Wp {
        sandbox();
        let mut w = wp();
        start(&mut w, src);
        assert!(crate::mac6_vm::last_error(&w).is_none(), "{src}: {:?}", crate::mac6_vm::last_error(&w));
        w
    }

    fn note_text(w: &crate::ui::Wp, k: usize) -> String {
        let notes: Vec<&Vec<El>> = w.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some(els) } else { None }).collect();
        crate::mac6_tests::els_text(notes[k])
    }

    /// What the reader of this program makes of the documents the real 6.2 saved for these macros.
    #[test]
    fn marks_as_the_real_6_2() {
        let cases: [(&str, &str); 7] = [
            // as the real 6.2
            ("FootnoteCreate Type(\"note\") SubstructureExit Type(\"after\")", "[Footnote:#;[Note Num]note]after"),
            ("Type(\"a\") EndnoteCreate Type(\"e\") SubstructureExit Type(\"b\")", "a[Endnote:#;[Note Num]e]b"),
            ("Type(\"ab\") BookmarkCreate(\"m\") Type(\"c\")", "ab[Bookmark:m]c"),
            ("Type(\"abc\") PosDocTop BlockOn(CharMode!) PosCharNext PosCharNext BookmarkCreate(\"b\")", "[Bookmark:b]ab[Bookmark:b]c"),
            ("Type(\"a\") HiddenText(On!) Type(\"h\") HiddenText(Off!) Type(\"v\")", "a[HIDDEN]h[hidden]v"),
            ("Language(\"FR\") Type(\"x\")", "[Lang:FR]x"),
            ("CommentCreate Type(\"c\") SubstructureExit Type(\"x\")", "[Comment]x"),
        ];
        for (src, want) in cases {
            assert_eq!(run(src), want, "{src}");
        }
    }

    #[test]
    fn notes() {
        // the macro goes on inside the note until SubstructureExit
        let w = run_wp("FootnoteCreate Type(\"note\") SubstructureExit Type(\"after\")");
        assert_eq!(note_text(&w, 0), "note");
        assert_eq!(text(&w), "[Footnote:#;[Note Num]note]after");
        assert!(matches!(w.ed_ref().doc.els[0], El::Code(Code::Note { kind: NoteKind::Foot, .. })));
        let w = run_wp("EndnoteCreate Type(\"e\") SubstructureExit FootnoteCreate Type(\"f\") SubstructureExit EndnoteEdit(1) Type(\"2\") SubstructureExit Type(\"z\")");
        assert_eq!((note_text(&w, 0), note_text(&w, 1)), ("e2".into(), "f".into()));
        // (the cursor stays behind the note that was edited)
        assert_eq!(text(&w), "[Endnote:#;[Note Num]e2]z[Footnote:#;[Note Num]f]");
        assert_eq!(run("FootnoteNewNumber(5) Type(\"x\")"), "[New Ftn Num:5]x");
        assert_eq!(run("FootnoteCreate SubstructureExit FootnoteNumberIncrement"), "[Footnote:#;[Note Num]][New Ftn Num:3]");
        // (back to what was in effect: the options code stays, with those values)
        assert_eq!(run("FootnotePosition(AfterText!) FootnotePosition(BottomOfPage!)"), "[Ftn Opt]");
        let w = run_wp("FootnotePosition(AfterText!) FootnoteNumberMethod(Characters!;\"*+\")");
        assert_eq!(text(&w), "[Ftn Opt]");
        let o = crate::notes::opts_at(&w.ed_ref().doc, 1, false);
        assert_eq!((o.bottom, o.method, o.chars.as_str()), (false, 2, "*+"));
        assert_eq!(run("Type(\"a\") EndnotePlacement(Yes!)"), "a[Endnote Placement][New End Num:1][HPg]");
        assert_eq!(run("ONNOTFOUND(e) FootnoteEdit(3) QUIT LABEL(e) Type(\"none\")"), "none");
    }

    #[test]
    fn comments_hidden_redline() {
        assert_eq!(run("CommentCreate Type(\"c\") SubstructureExit Type(\"x\")"), "[Comment]x");
        assert_eq!(run("CommentCreate Type(\"c\") SubstructureExit PosDocTop CommentConvert"), "c");
        // (what was cut inside stays to be pasted, as the note converter that
        // comes with 6.2 needs it)
        let src = "Type(\"a\") FootnoteCreate Type(\"one\") SubstructureExit FootnoteEdit(1) PosLineBeg BlockOn(DocMode!) CutAndPaste SubstructureCancel DeleteCharPrevious EndnoteCreate MoveModeEnd SubstructureExit";
        assert_eq!(run(src), "a[Endnote:#;[Note Num]one]");
        // BlockOn with the page or the whole document (the real 6.2)
        let four = "Type(\"ab\") HardReturn Type(\"cd\") HardPageBreak Type(\"ef\") HardPageBreak Type(\"gh\") PosDocTop ";
        for (src, want) in [
            ("PosCharNext BlockOn(DocMode!) AttributeAppearanceOn(Bold!)", "[BOLD]ab\ncd[HPg]ef[HPg]gh[bold]"),
            ("PosCharNext BlockOn(PageMode!) AttributeAppearanceOn(Bold!)", "[BOLD]ab\ncd[HPg][bold]ef[HPg]gh"),
            ("PosLineDown PosLineDown PosCharNext BlockOn(PageMode!) CutAndPaste PosDocBottom MoveModeEnd", "ab\ncd[HPg]ghef[HPg]"),
            ("PosCharNext BlockOn(DocMode!) BlockOff Type(\"X\")", "ab\ncd[HPg]ef[HPg]ghX"),
        ] {
            assert_eq!(run(&format!("{four}{src}")), want, "{src}");
        }
        // SubstructureCancel makes nothing and changes nothing, attributes
        // of a comment are kept
        // (each played in the real 6.2, round 2.0.14)
        for (src, want) in [
            ("CommentCreate Type(\"c\") SubstructureCancel Type(\"x\")", "x"),
            ("FootnoteCreate Type(\"n\") SubstructureCancel Type(\"x\")", "x"),
            ("EndnoteCreate Type(\"n\") SubstructureCancel Type(\"x\")", "x"),
            ("HeaderA(Create!;AllPages!) Type(\"h\") SubstructureCancel Type(\"x\")", "x"),
            ("CommentCreate Type(\"c\") SubstructureExit CommentEdit Type(\"z\") SubstructureCancel CommentConvert", "c"),
            ("CommentCreate AttributeAppearanceOn(Bold!) Type(\"b\") AttributeAppearanceOff(Bold!) Type(\"p\") AttributeAppearanceOn(Underline!) Type(\"u\") SubstructureExit Type(\"x\") CommentConvert", "[BOLD]b[bold]p[UND]u[und]x"),
        ] {
            assert_eq!(run(src), want, "{src}");
        }
        assert_eq!(run("Type(\"a\") HiddenText(On!) Type(\"h\") HiddenText(Off!) Type(\"v\")"), "a[HIDDEN]h[hidden]v");
        assert_eq!(run("Type(\"ab\") PosDocTop BlockOn(CharMode!) PosCharNext HiddenText(On!)"), "[HIDDEN]a[hidden]b");
        let src = "Type(\"a\") AttributeAppearanceOn(Redline!) Type(\"r\") AttributeAppearanceOff(Redline!) AttributeAppearanceOn(StrikeOut!) Type(\"s\") AttributeAppearanceOff(StrikeOut!) Type(\"z\") ";
        assert_eq!(run(&format!("{src} DocCompareRemoveRedline(RemoveAll!)")), "arz");
        assert_eq!(run(&format!("{src} DocCompareRemoveRedline(LeaveRedline!)")), "a[REDLN]r[redln]z");
        assert_eq!(run_wp("RedlineMethod(Alternating!)").ed_ref().doc.opts.redline, 2);
    }

    #[test]
    fn bookmarks() {
        assert_eq!(run("Type(\"ab\") BookmarkCreate(\"m\") PosDocTop BookmarkFind(\"m\") Type(\"x\")"), "ab[Bookmark:m]x");
        // a bookmark of a block: one code in front and one behind
        assert_eq!(run("Type(\"abc\") PosDocTop BlockOn(CharMode!) PosCharNext PosCharNext BookmarkCreate(\"b\") PosDocBottom BookmarkBlock(\"B\") BlockDelete"), "[Bookmark:b][Bookmark:b]c");
        assert_eq!(run("Type(\"ab\") BookmarkCreate(\"m\") PosDocTop BookmarkMove(\"m\") BookmarkRename(\"m\";\"n\")"), "[Bookmark:n]ab");
        assert_eq!(run("BookmarkCreate(\"m\") Type(\"a\") BookmarkDelete(\"m\")"), "a");
        assert_eq!(run("Type(\"a\") QuickmarkSet Type(\"b\") PosDocTop QuickmarkFind Type(\"x\") QuickmarkMove QuickmarkDelete"), "axb");
        assert_eq!(run("ONNOTFOUND(e) BookmarkFind(\"none\") QUIT LABEL(e) Type(\"e\")"), "e");
        // a second bookmark of the same name: an error
        assert_eq!(run("ONERROR(e) BookmarkCreate(\"m\") BookmarkCreate(\"M\") QUIT LABEL(e) Type(\"e\")"), "[Bookmark:m]e");
        let w = run_wp("QuickmarkSetOnSave(Yes!)");
        assert!(w.settings.quickmark_on_save);
        run_wp("QuickmarkSetOnSave(No!)");
    }

    #[test]
    fn styles() {
        let w = run_wp("StyleCreate(\"B\";CharacterStyle!) StyleDescription(\"bold\") StyleCodes(WithOffCodes!) Type(\"<\") PosDocBottom Type(\">\") SubstructureExit StyleEditEnd(Save!) StyleOn(\"b\") Type(\"x\") StyleOff Type(\"y\")");
        assert_eq!(text(&w), "[Style On:B]x[Style Off:B]y");
        // (with the off codes: in front of the place of the text and behind it)
        let st = &w.ed_ref().doc.styles[0];
        assert_eq!((st.kind, st.description.as_str(), crate::mac6_tests::els_text(&st.on).as_str(), crate::mac6_tests::els_text(&st.off).as_str()), (StyleKind::Character, "bold", "<", ">"));
        let w = run_wp("StyleCreate(\"O\";OpenStyle!) StyleCodes Type(\"hi\") SubstructureExit StyleEditEnd StyleOn(\"O\")");
        assert_eq!(text(&w), "[Open Style:O]");
        assert_eq!(crate::mac6_tests::els_text(&w.ed_ref().doc.styles[0].on), "hi");
        // rename, copy, delete; editing cancelled
        let w = run_wp("StyleCreate(\"P\";ParagraphStyle!) StyleEditEnd StyleCopy(\"P\";0;0;\"Q\") StyleEditBegin(\"Q\") StyleRename(\"R\") StyleEditEnd(Save!) StyleEditBegin(\"R\") StyleType(OpenStyle!) StyleEditEnd(Cancel!) StyleDelete(\"P\")");
        let names: Vec<(String, StyleKind)> = w.ed_ref().doc.styles.iter().map(|s| (s.name.clone(), s.kind)).collect();
        assert_eq!(names, vec![("R".to_string(), StyleKind::Paragraph)]);
        assert_eq!(run("StyleCreate(\"S\";ParagraphStyle!) StyleEditEnd StyleOn(\"S\") Type(\"a\") StyleDelete(\"S\";LeavingCodes!)"), "a");
        assert_eq!(run("ONERROR(e) StyleOn(\"none\") QUIT LABEL(e) Type(\"e\")"), "e");
    }

    #[test]
    fn outline() {
        assert_eq!(run("OutlineBeginNew(\"Outline\") Type(\"a\") OutlineEnd"), "[Outline On][Par Num:Auto]a[Outline Off]");
        assert_eq!(run("OutlineBeginNew(\"Paragraph\") Type(\"a\")"), "[Par Num Def][Outline On][Par Num:Auto]a");
        assert_eq!(run("OutlineParagraphNumber(2) Type(\"a\")"), "[Par Num:2]a");
        assert_eq!(run("OutlineParagraphNumber(2) OutlineParagraphPromote"), "[Par Num:1]");
        // paragraphs change places
        assert_eq!(run("Type(\"a\") HardReturn Type(\"b\") OutlineParagraphDragUp Type(\"x\")"), "bx\na");
        assert_eq!(run("Type(\"a\") HardReturn Type(\"b\") PosDocTop OutlineParagraphDragDown Type(\"x\")"), "b\nxa");
        assert_eq!(run("Type(\"a\") HardReturn Type(\"b\") HardReturn Type(\"c\") PosDocTop PosLineDown OutlineParagraphDragUp OutlineParagraphDragDown OutlineParagraphDragDown"), "a\nc\nb");
        // move, copy and cut a paragraph (MoveModeEnd puts it at the cursor)
        assert_eq!(run("Type(\"a\") HardReturn Type(\"b\") HardReturn PosDocTop OutlineParagraphMove PosDocBottom MoveModeEnd"), "b\na\n");
        assert_eq!(run("Type(\"a\") HardReturn Type(\"b\") HardReturn PosDocTop OutlineParagraphCopy PosDocBottom MoveModeEnd"), "a\nb\na\n");
        assert_eq!(run("Type(\"a\") HardReturn Type(\"b\") HardReturn PosDocTop OutlineParagraphDelete PosDocBottom Paste"), "b\na\n");
        // the families of an outline
        let src = "OutlineBeginNew(\"Outline\") Type(\"one\") HardReturn OutlineParagraphNumber(1) Type(\"two\") HardReturn OutlineParagraphNumber(2) Type(\"sub\") HardReturn OutlineParagraphNumber(1) Type(\"three\")";
        let all = run(src);
        assert_eq!(run(&format!("{src} OutlineTop Type(\"<\")")), all.replacen("one", "<one", 1));
        assert_eq!(run(&format!("{src} PosDocTop OutlineFamilyDown OutlineFamilyDown Type(\">\")")), all.replacen("[Par Num:1]three", "[Par Num:1]>three", 1));
        let cut = run(&format!("{src} PosDocTop OutlineFamilyDown OutlineFamilyCut"));
        assert!(!cut.contains("two") && !cut.contains("sub") && cut.contains("three"), "{cut}");
        // (OutlineEditKey stops the macro: Outline Edit would change what the keys after it
        // do; see mac6_tests::harmless_option_commands_go_on)
    }

    #[test]
    fn mark_text_and_generate() {
        assert_eq!(run("Type(\"Title\") PosDocTop BlockOn(CharMode!) PosLineEnd ToCMark(1)"), "[Mark:ToC,1]Title[End Mark:ToC,1]");
        assert_eq!(run("ToCDefinition({\"\";DefLeader!;\"\";DefFollows!};NoLevelWrap!)"), "[Def Mark:ToC,2:5,2]");
        assert_eq!(run("Type(\"cat\") PosDocTop IndexMark(\"Cats\";\"house\") IndexMark"), "[Index:Cats;house][Index:cat]cat");
        assert_eq!(run("Type(\"Fig\") PosDocTop BlockOn(CharMode!) PosLineEnd ListMark(\"Figures\") ListDefinitionCreate(\"Figures\";\"\";DefNone!) PosDocBottom ListDefinition(\"Figures\")"), "[Mark:List,1]Fig[End Mark:List,1][Def Mark:List,1:1]");
        assert_eq!(run("CrossRefMarkReference(\"t\";0) Type(\" \") CrossRefMarkTarget(\"t\")"), "[Ref(t):Pg ?] [Target(t)]");
        assert_eq!(run("SubdocInclude(\"ch1.wpd\") SubdocRename(\"CH1.WPD\";\"ch2.wpd\")"), "[Subdoc:ch2.wpd]");
        // a table of contents generated from its marks
        let t = run("ToCDefinition({\"\";DefNone!};NoLevelWrap!) HardReturn Type(\"Title\") PosLineBeg BlockOn(CharMode!) PosLineEnd ToCMark(1) GenerateDoc");
        // (the entry with the codes 5.1 generates in front of it)
        assert!(t.starts_with("[Def Mark:ToC,1:1]") && t.contains("[←Mar Rel]Title") && t.contains("[End Def]"), "{t}");
        assert_eq!(run("ONERROR(e) ToCMark(1) QUIT LABEL(e) Type(\"no block\")"), "no block");
    }

    #[test]
    fn dates_and_language() {
        sandbox();
        let w = run_wp("DateFormat(\"[Day#].[Month#].[Year(4)#]\") DateCode");
        assert_eq!(text(&w), "[Date:1.2.4]");
        assert_eq!(super::date_format6("[Weekday], [Month] [Day#], [Year(4)#]"), "6, 3 1, 4");
        assert_eq!(super::date_format6("[Hour(24)]:[0Minute#]"), "7:9");
        let t = run("DateText");
        assert!(t.chars().any(|c| c.is_ascii_digit()) && !t.contains('['), "{t}");
        assert_eq!(run("Language(\"FR\") Type(\"x\") Language(\"fr\")"), "[Lang:FR]x");
        assert_eq!(run("ONERROR(e) Language(\"German\") QUIT LABEL(e) Type(\"e\")"), "e");
    }

    #[test]
    fn merge() {
        assert_eq!(run("MergeCode(76;\"name\") MergeCode(13)"), "[Mrg:FIELD]name~[Mrg:END RECORD][HPg]");
        assert_eq!(run_wp("MergeFileType(Form!)").ed_ref().doc.opts.merge_kind, 1);
        let o = crate::merge::merge62::opts();
        let _ = o;
        // the choices of the run are kept for MergeRun
        run_wp("MergeRepeat(3) MergePageBreak(No!) MergeSelect(Marked!) MergeMark(2) MergeFileAssociate(\"f.frm\";\"d.dat\")");
        let o = crate::merge::merge62::opts();
        assert_eq!((o.repeat, o.page_break, o.form.as_str(), o.data.as_str()), (3, false, "f.frm", "d.dat"));
        assert!(matches!(o.select, crate::merge::Select::Marked(ref m) if *m == vec![false, true]));
    }

    #[test]
    fn sort() {
        assert_eq!(run("Type(\"b\") HardReturn Type(\"a\") HardReturn Type(\"c\") HardReturn Sort(\"\";\"\")"), "a\nb\nc\n");
        assert_eq!(run("Type(\"b\") HardReturn Type(\"a\") HardReturn Type(\"c\") HardReturn SortKeys(1;1;1;Alphanumeric!;Descending!) Sort(\"\";\"\")"), "c\nb\na\n");
        assert_eq!(run("Type(\"x 10\") HardReturn Type(\"y 9\") HardReturn SortType(LineSort!) SortKeys(1;1;2;Numeric!;Ascending!) Sort(\"\";\"\")"), "y 9\nx 10\n");
        // only the records the select statement takes
        assert_eq!(run("Type(\"b\") HardReturn Type(\"a\") HardReturn SortKeys(1;1;1;Alphanumeric!;Ascending!) SortSelectString(\"key1=a\") Sort(\"\";\"\")"), "a\n");
    }

    #[test]
    fn counters() {
        assert_eq!(run("CounterSetValue(FigureCounter!;{5})"), "[New Fig Num:5]");
        assert_eq!(run("CounterIncrement(TableBoxCounter!;1)"), "[New Tbl Num:2]");
        assert_eq!(run("CounterSetValue(FigureCounter!;3) CounterDecrement(FigureCounter!;1)"), "[New Fig Num:2]");
        assert_eq!(run("ONERROR(e) CounterIncrement(\"mine\";1) QUIT LABEL(e) Type(\"e\")"), "e");
    }

    #[test]
    fn envelope_and_labels() {
        let t = run("Type(\"Jane Doe\") HardReturn Type(\"1 Main St\") PosDocTop BlockOn(CharMode!) PosDocBottom EnvelopeBegin EnvelopeOmitReturnAddress(Yes!) EnvelopeEnd(EnvelopeInsert!)");
        assert!(t.starts_with("Jane Doe\n1 Main St") && t.matches("1 Main St").count() == 2, "{t}");
        let t = run("Type(\"x\") EnvelopeBegin EnvelopeMailingAddressBegin Type(\"Ann\") EnvelopeAddressEnd EnvelopeOmitReturnAddress(Yes!) EnvelopeEnd(EnvelopeInsert!)");
        assert!(t.starts_with('x') && t.contains("Ann"), "{t}");
        assert_eq!(run("Type(\"x\") EnvelopeBegin EnvelopeEnd(EnvelopeCancel!)"), "x");
        assert_eq!(run("ONERROR(e) EnvelopeSize(\"none such\") QUIT LABEL(e) Type(\"e\")"), "e");
        assert_eq!(run("ONERROR(e) LabelsSelect(\"\";\"no such labels\") QUIT LABEL(e) Type(\"e\")"), "e");
    }
}
