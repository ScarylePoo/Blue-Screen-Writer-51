//! Track changes (Word-compatible w:ins / w:del) and Document Compare.
//!
//! In the code stream a tracked insertion is `[INS:author date]text[ins]`
//! and a deletion `[DEL:author date]text[del]`.  Deleted text stays in the
//! document (shown struck out) until the change is accepted.

use crate::doc::*;
use crate::editor::Editor;
use crate::screens::*;
use crate::ui::Wp;

pub fn author() -> String {
    std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_else(|_| "Author".into())
}

/// The local calendar date (YYYY-MM-DD) of a stored change date.  Dates are
/// kept in UTC like Word ("2026-11-12T01:06:00Z"); without a time part the
/// date is shown as it is.
pub fn local_date(iso: &str) -> String {
    let n = |a: usize, b: usize| iso.get(a..b).and_then(|x| x.parse::<i64>().ok());
    let (Some(y), Some(mo), Some(d)) = (n(0, 4), n(5, 7), n(8, 10)) else { return iso.to_string() };
    let (Some(h), Some(mi)) = (n(11, 13), n(14, 16)) else { return iso.get(..10).unwrap_or(iso).to_string() };
    if !iso.ends_with('Z') {
        return iso[..10].to_string();
    }
    // days from civil (Howard Hinnant)
    let (yy, mm) = if mo <= 2 { (y - 1, mo + 9) } else { (y, mo - 3) };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * mm + 2) / 5 + d - 1;
    let days = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468;
    let secs = days * 86400 + h * 3600 + mi * 60;
    let local = secs + crate::sys::utc_offset_at(secs);
    let (y, m, d) = crate::filelist::civil_from_days(local.div_euclid(86400));
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn now_iso() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (y, m, d) = crate::filelist::civil_from_days(secs.div_euclid(86400));
    let r = secs.rem_euclid(86400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", r / 3600, (r % 3600) / 60, r % 60)
}

fn on(del: bool) -> El {
    El::Code(Code::RevOn { del, author: author(), date: now_iso() })
}
fn off(del: bool) -> El {
    El::Code(Code::RevOff { del })
}

/// Tracked change state at position `i`: None, Some(false)=inserted, Some(true)=deleted.
pub fn rev_at(els: &[El], i: usize) -> Option<bool> {
    let mut cur = None;
    for e in &els[..i.min(els.len())] {
        match e {
            El::Code(Code::RevOn { del, .. }) => cur = Some(*del),
            El::Code(Code::RevOff { .. }) => cur = None,
            _ => {}
        }
    }
    cur
}

/// Typing with track changes on: the text goes into an insertion run.
pub fn insert_tracked(e: &mut Editor, el: El) {
    match rev_at(&e.doc.els, e.cursor) {
        Some(false) => e.insert_el(el),
        Some(true) => {
            // inside deleted text: close the deletion, insert, reopen
            let at = e.cursor;
            e.doc.els.insert(at, off(true));
            e.doc.els.insert(at + 1, on(false));
            e.doc.els.insert(at + 2, el);
            e.doc.els.insert(at + 3, off(false));
            e.doc.els.insert(at + 4, on(true));
            e.cursor = at + 3;
            e.modified = true;
            e.relayout();
        }
        None => {
            // right after our own insertion run?  extend it
            if e.cursor > 0 && matches!(e.doc.els[e.cursor - 1], El::Code(Code::RevOff { del: false })) {
                e.cursor -= 1;
                e.insert_el(el);
                // keep the cursor after the run's end code? no: inside, so
                // further typing continues the run
                return;
            }
            let at = e.cursor;
            e.doc.els.insert(at, on(false));
            e.doc.els.insert(at + 1, el);
            e.doc.els.insert(at + 2, off(false));
            e.cursor = at + 2;
            e.modified = true;
            e.relayout();
        }
    }
}

/// Delete element `i` with track changes on.  Returns the new cursor.
pub fn delete_tracked(e: &mut Editor, i: usize, backwards: bool) {
    if i >= e.doc.els.len() {
        return;
    }
    match rev_at(&e.doc.els, i) {
        Some(false) => {
            // removing our own insertion: really delete
            e.delete_at(i);
            cleanup(e);
        }
        Some(true) => {
            // already deleted: just move over it
            e.cursor = if backwards { i } else { i + 1 };
        }
        None => {
            if !e.doc.els[i].is_char() && !matches!(e.doc.els[i], El::Code(Code::HRt | Code::Tab | Code::HardSpace)) {
                e.delete_at(i);
                return;
            }
            // extend an adjacent deletion run if there is one
            let ci;
            if i + 1 < e.doc.els.len() && matches!(e.doc.els[i + 1], El::Code(Code::RevOn { del: true, .. })) {
                let start = e.doc.els.remove(i + 1);
                e.doc.els.insert(i, start);
                ci = i + 1;
            } else if i > 0 && matches!(e.doc.els[i - 1], El::Code(Code::RevOff { del: true })) {
                let end = e.doc.els.remove(i - 1);
                e.doc.els.insert(i, end);
                ci = i - 1;
                // merge with a following deletion run: [del][DEL] → nothing
                if i + 2 < e.doc.els.len()
                    && matches!(e.doc.els[i + 1], El::Code(Code::RevOn { del: true, .. }))
                    && matches!(e.doc.els[i], El::Code(Code::RevOff { del: true }))
                {
                    e.doc.els.drain(i..i + 2);
                }
            } else {
                e.doc.els.insert(i + 1, off(true));
                e.doc.els.insert(i, on(true));
                ci = i + 1;
            }
            // bounds of the run now containing the character
            let start = (0..=ci).rev().find(|&k| matches!(e.doc.els[k], El::Code(Code::RevOn { del: true, .. }))).unwrap_or(ci);
            let end = (ci..e.doc.els.len()).find(|&k| matches!(e.doc.els[k], El::Code(Code::RevOff { del: true }))).unwrap_or(ci);
            e.cursor = if backwards { start } else { (end + 1).min(e.doc.els.len()) };
            e.modified = true;
            e.relayout();
        }
    }
}

/// Delete a block with track changes on.
pub fn delete_block_tracked(e: &mut Editor) {
    let Some((s, t)) = e.block_range() else { return };
    e.block_anchor = None;
    let mut out: Vec<El> = Vec::new();
    let els = std::mem::take(&mut e.doc.els);
    let mut state = rev_at(&els, s);
    let mut opened = false;
    for (k, el) in els.into_iter().enumerate() {
        if k == s {
            if state.is_none() {
                out.push(on(true));
                opened = true;
            }
        }
        if k >= s && k < t {
            match &el {
                El::Code(Code::RevOn { del, .. }) => state = Some(*del),
                El::Code(Code::RevOff { .. }) => state = None,
                _ => {}
            }
            // drop our own insertions entirely
            if state == Some(false) || matches!(el, El::Code(Code::RevOn { del: false, .. }) | El::Code(Code::RevOff { del: false })) {
                if matches!(el, El::Code(Code::RevOff { del: false })) && opened {
                    // continue deletion run
                }
                continue;
            }
            out.push(el);
            continue;
        }
        if k == t && opened {
            out.push(off(true));
            opened = false;
        }
        out.push(el);
    }
    if opened {
        out.push(off(true));
    }
    e.doc.els = out;
    e.cursor = s.min(e.doc.els.len());
    cleanup(e);
}

/// Remove empty runs like [INS][ins].
fn cleanup(e: &mut Editor) {
    let mut i = 0;
    while i + 1 < e.doc.els.len() {
        if let (El::Code(Code::RevOn { del: a, .. }), El::Code(Code::RevOff { del: b })) = (&e.doc.els[i], &e.doc.els[i + 1]) {
            if a == b {
                e.doc.els.drain(i..i + 2);
                if e.cursor > i {
                    e.cursor = e.cursor.saturating_sub(2).max(i);
                }
                continue;
            }
        }
        i += 1;
    }
    e.modified = true;
    e.relayout();
}

/// Accept (true) or reject (false) the changes in `from..to` (element range,
/// whole runs that overlap it).
fn resolve(e: &mut Editor, from: usize, to: usize, accept: bool) -> usize {
    // one undo step of its own: Undo brings the marks back, nothing more
    if e.doc.els.iter().any(|el| matches!(el, El::Code(Code::RevOn { .. }))) {
        e.snapshot();
    }
    let els = std::mem::take(&mut e.doc.els);
    // find runs
    let mut runs: Vec<(usize, usize, bool)> = vec![];
    let mut start: Option<(usize, bool)> = None;
    for (k, el) in els.iter().enumerate() {
        match el {
            El::Code(Code::RevOn { del, .. }) => start = Some((k, *del)),
            El::Code(Code::RevOff { .. }) => {
                if let Some((s, d)) = start.take() {
                    runs.push((s, k, d));
                }
            }
            _ => {}
        }
    }
    let chosen: Vec<(usize, usize, bool)> = runs.into_iter().filter(|&(s, t, _)| t >= from && s <= to).collect();
    let mut drop = vec![false; els.len()];
    for &(s, t, del) in &chosen {
        drop[s] = true;
        drop[t] = true;
        // accepting a deletion or rejecting an insertion removes the text
        if del == accept {
            for d in drop.iter_mut().take(t).skip(s + 1) {
                *d = true;
            }
        }
    }
    let n = chosen.len();
    let mut new_cursor = e.cursor;
    let mut out = Vec::with_capacity(els.len());
    for (k, el) in els.into_iter().enumerate() {
        if k == e.cursor {
            new_cursor = out.len();
        }
        if !drop[k] {
            out.push(el);
        }
    }
    if e.cursor >= drop.len() {
        new_cursor = out.len();
    }
    e.doc.els = out;
    e.cursor = new_cursor.min(e.doc.els.len());
    e.doc.normalize_attrs_keep(&mut e.cursor);
    e.modified = true;
    e.relayout();
    n
}

/// Position of the next change start after `from` (wrapping).
fn next_change(e: &Editor, from: usize) -> Option<usize> {
    let starts: Vec<usize> = e.doc.els.iter().enumerate().filter(|(_, x)| matches!(x, El::Code(Code::RevOn { .. }))).map(|(k, _)| k).collect();
    starts.iter().copied().find(|&k| k >= from).or(starts.first().copied())
}

pub fn count_changes(doc: &Document) -> usize {
    doc.els.iter().filter(|x| matches!(x, El::Code(Code::RevOn { .. }))).count()
}

/// The Track Changes menu (Alt-F5, 7).
pub fn menu(wp: &mut Wp) {
    let state = if wp.ed_ref().doc.track { "ON" } else { "off" };
    let n = count_changes(&wp.ed_ref().doc);
    let m = MenuLine::new(
        &["~Track On/Off", "~Next Change", "~Accept", "~Reject", "Accept A~ll", "Reject All (~Undo)", "~Compare with Disk Document"],
        |wp, k| {
            match k {
                // (the marks are made in the document's own text only: not
                // switched in a footnote, header, style's codes …)
                0 if wp.refuse_in_sub_editor() => {}
                0 => {
                    let e = wp.ed();
                    e.doc.track = !e.doc.track;
                    e.modified = true;
                    let s = if e.doc.track { "Track changes ON — insertions and deletions are marked" } else { "Track changes off" };
                    wp.flash(s);
                }
                1 => {
                    let e = wp.ed();
                    match next_change(e, e.cursor + 1) {
                        Some(k) => {
                            e.cursor = k + 1;
                        }
                        None => wp.flash("* No changes *"),
                    }
                }
                2 | 3 => {
                    let e = wp.ed();
                    let (a, b) = e.block_range().unwrap_or((e.cursor.saturating_sub(1), e.cursor));
                    e.block_anchor = None;
                    let n = resolve(e, a, b, k == 2);
                    if n == 0 {
                        wp.flash("* No change at the cursor *");
                    } else if let Some(nx) = next_change(wp.ed_ref(), wp.ed_ref().cursor) {
                        wp.ed().cursor = nx + 1;
                    }
                }
                4 | 5 => {
                    let accept = k == 4;
                    return Some(YesNo::new(if accept { "Accept all changes?" } else { "Reject all changes?" }, false, move |wp, yes| {
                        if yes {
                            let e = wp.ed();
                            let n = resolve(e, 0, usize::MAX, accept);
                            wp.flash(&format!("{n} change(s) {}", if accept { "accepted" } else { "rejected" }));
                        }
                        None
                    }) as Box<dyn crate::ui::Screen>);
                }
                _ => {
                    return Some(crate::fileprompt::FilePrompt::new(Prompt::new("Other Document:", "", |wp, s| {
                        let s = s?;
                        let p = wp.resolve_path(&s);
                        match crate::fileio::load(&p) {
                            Ok(old) => compare_into_current(wp, &old),
                            Err(e) => wp.flash(&format!("ERROR: {e}")),
                        }
                        None
                    }), "document").title("Compare Documents").label62("Document on Disk:") as Box<dyn crate::ui::Screen>);
                }
            }
            wp.after_edit();
            None
        },
    )
    .prefix(&format!("Track ({state}, {n} changes): "));
    wp.push(m);
}

// ----------------------------------------------------------- compare

/// Tokens: words, single whitespace/punctuation chars, or single codes.
fn tokens(els: &[El]) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut i = 0;
    while i < els.len() {
        let start = i;
        match &els[i] {
            El::Ch(c) if c.is_alphanumeric() => {
                while i < els.len() && matches!(&els[i], El::Ch(c) if c.is_alphanumeric()) {
                    i += 1;
                }
            }
            _ => i += 1,
        }
        out.push((start, i));
    }
    out
}

/// The differences between two token sequences as an edit script of (op,
/// index): op 0 = equal (a token of `a`), 1 = delete (of `a`), 2 = insert
/// (of `b`).  Myers' algorithm; two documents of several hundred pages
/// that differ in places are compared word by word like two letters
/// (issue 66: the table it kept grew with the length of the documents
/// and they were refused).  Documents that differ in more than `BUDGET`
/// allows are compared paragraph by paragraph first, then word by word
/// within what changed.
fn diff(a: &[&[El]], b: &[&[El]]) -> Vec<(u8, usize)> {
    let (ia, ib) = intern(a, b);
    if let Some(ops) = myers(&ia, &ib, BUDGET) {
        return ops;
    }
    by_paragraphs(a, b, &ia, &ib)
}

/// How many places of the search `myers` may keep (four bytes each, so up
/// to 120 MB; not linear in the length of the texts, but bounded) before
/// it gives up: enough for about 5,476 token edits (a replaced word
/// counts two, a deletion and an insertion).
const BUDGET: usize = 30_000_000;

/// A number for every token, the same for equal tokens of both sequences.
fn intern<'a>(a: &[&'a [El]], b: &[&'a [El]]) -> (Vec<u32>, Vec<u32>) {
    use std::hash::{Hash, Hasher};
    let key = |t: &[El]| -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        t.len().hash(&mut h);
        for e in t {
            match e {
                El::Ch(c) => c.hash(&mut h),
                // (a code: by all it holds)
                El::Code(c) => format!("{c:?}").hash(&mut h),
            }
        }
        h.finish()
    };
    let mut seen: std::collections::HashMap<u64, Vec<(u32, &'a [El])>> = Default::default();
    let mut next = 0u32;
    let mut run = |ts: &[&'a [El]]| -> Vec<u32> {
        ts.iter()
            .map(|&t| {
                let v = seen.entry(key(t)).or_default();
                match v.iter().find(|x| x.1 == t) {
                    Some(x) => x.0,
                    None => {
                        next += 1;
                        v.push((next, t));
                        next
                    }
                }
            })
            .collect()
    };
    (run(a), run(b))
}

/// Myers' greedy search (the furthest point reached on every diagonal
/// with d differences, d = 0, 1, …) and the way back through what it
/// kept.  Of each round only the diagonals it can have reached are kept.
/// None: more than `budget` places would be kept.
fn myers(a: &[u32], b: &[u32], budget: usize) -> Option<Vec<(u8, usize)>> {
    match search(a, b, budget) {
        (trace, Some((x, y))) => Some(way_back(&trace, x, y)),
        _ => None,
    }
}

/// The rounds of the search: for round d the furthest points on the
/// diagonals -d-1 ..= d+1 as they were before it.  The end, when it was
/// reached within the budget.
fn search(a: &[u32], b: &[u32], budget: usize) -> (Vec<Vec<i32>>, Option<(isize, isize)>) {
    let n = a.len() as isize;
    let m = b.len() as isize;
    let max = (n + m) as usize;
    let off = max as isize + 1;
    let mut v = vec![0i32; 2 * max + 4];
    let mut trace: Vec<Vec<i32>> = vec![];
    let mut kept = 0usize;
    for d in 0..=max as isize {
        kept += 2 * d as usize + 3;
        if kept > budget {
            return (trace, None);
        }
        trace.push(v[(off - d - 1) as usize..=(off + d + 1) as usize].to_vec());
        let mut k = -d;
        while k <= d {
            let mut x = if k == -d || (k != d && v[(k - 1 + off) as usize] < v[(k + 1 + off) as usize]) { v[(k + 1 + off) as usize] as isize } else { v[(k - 1 + off) as usize] as isize + 1 };
            let mut y = x - k;
            while x < n && y < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[(k + off) as usize] = x as i32;
            if x >= n && y >= m {
                return (trace, Some((n, m)));
            }
            k += 2;
        }
    }
    (trace, Some((n, m)))
}

/// The edit script that leads to the point (x, y) reached in the last
/// round of `trace`.
fn way_back(trace: &[Vec<i32>], x: isize, y: isize) -> Vec<(u8, usize)> {
    let mut ops = vec![];
    let (mut x, mut y) = (x, y);
    for (d, vv) in trace.iter().enumerate().rev() {
        let d = d as isize;
        // (`vv` holds the diagonals -d-1 ..= d+1)
        let at = |k: isize| vv[(k + d + 1) as usize] as isize;
        let k = x - y;
        let prev_k = if k == -d || (k != d && at(k - 1) < at(k + 1)) { k + 1 } else { k - 1 };
        let prev_x = at(prev_k);
        let prev_y = prev_x - prev_k;
        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            ops.push((0, x as usize));
        }
        if d > 0 {
            if x == prev_x {
                y -= 1;
                ops.push((2, y as usize));
            } else {
                x -= 1;
                ops.push((1, x as usize));
            }
        }
        x = prev_x;
        y = prev_y;
        if x <= 0 && y <= 0 {
            break;
        }
    }
    while x > 0 && y > 0 {
        x -= 1;
        y -= 1;
        ops.push((0, x as usize));
    }
    ops.reverse();
    ops
}

/// `myers` for sequences of any difference, in pieces: where the budget
/// ends, the script up to the point that got furthest stands, and the
/// search starts again from there.  (Each piece is a shortest script; the
/// whole need not be.)
fn myers_pieces(a: &[u32], b: &[u32], budget: usize) -> Vec<(u8, usize)> {
    let mut out = vec![];
    let (mut a0, mut b0) = (0usize, 0usize);
    loop {
        let (trace, end) = search(&a[a0..], &b[b0..], budget);
        let (x, y) = match end {
            Some(e) => e,
            None => {
                // the furthest point of the last round kept (round d - 1:
                // what the next round saw on the diagonals of its parity)
                let d = trace.len() as isize - 1;
                let (n, m) = ((a.len() - a0) as isize, (b.len() - b0) as isize);
                let mut best = (0isize, 0isize);
                let mut k = -(d - 1);
                while d >= 1 && k < d {
                    let x = trace[d as usize][(k + d + 1) as usize] as isize;
                    let y = x - k;
                    if x <= n && y >= 0 && y <= m && x + y > best.0 + best.1 {
                        best = (x, y);
                    }
                    k += 2;
                }
                best
            }
        };
        let done = end.is_some();
        // (a point of round d - 1 is led to by the rounds before it)
        let rounds = if done { &trace[..] } else { &trace[..trace.len().saturating_sub(1)] };
        let part = if x + y == 0 { vec![] } else { way_back(rounds, x, y) };
        out.extend(part.into_iter().map(|(op, i)| (op, i + if op == 2 { b0 } else { a0 })));
        if done {
            return out;
        }
        if x + y == 0 {
            // (cannot be: a round reaches further than the one before;
            // never loop)
            out.extend((a0..a.len()).map(|i| (1, i)));
            out.extend((b0..b.len()).map(|i| (2, i)));
            return out;
        }
        a0 += x as usize;
        b0 += y as usize;
    }
}

/// Two documents that differ too much to be compared word by word at
/// once: paragraph by paragraph, then the words of each stretch of
/// paragraphs that changed (a stretch that differs too much itself: all
/// of the old one deleted, all of the new one inserted).
fn by_paragraphs(a: &[&[El]], b: &[&[El]], ia: &[u32], ib: &[u32]) -> Vec<(u8, usize)> {
    let ends = |t: &[&[El]]| -> Vec<usize> {
        let mut v: Vec<usize> = t.iter().enumerate().filter(|(_, x)| matches!(x, [El::Code(Code::HRt | Code::HPg)])).map(|(i, _)| i + 1).collect();
        if v.last() != Some(&t.len()) {
            v.push(t.len());
        }
        v
    };
    let (ea, eb) = (ends(a), ends(b));
    let start = |e: &[usize], p: usize| if p == 0 { 0 } else { e[p - 1] };
    // a number for every paragraph: the same for equal ones
    let mut seen: std::collections::HashMap<&[u32], u32> = Default::default();
    let (mut pa, mut pb) = (vec![], vec![]);
    for p in 0..ea.len() {
        let n = seen.len() as u32;
        pa.push(*seen.entry(&ia[start(&ea, p)..ea[p]]).or_insert(n));
    }
    for p in 0..eb.len() {
        let n = seen.len() as u32;
        pb.push(*seen.entry(&ib[start(&eb, p)..eb[p]]).or_insert(n));
    }
    let pops = myers_pieces(&pa, &pb, BUDGET);
    let mut out = vec![];
    let mut k = 0;
    while k < pops.len() {
        if pops[k].0 == 0 {
            let p = pops[k].1;
            out.extend((start(&ea, p)..ea[p]).map(|i| (0, i)));
            k += 1;
            continue;
        }
        // a stretch of deleted and inserted paragraphs
        let mut j = k;
        while j < pops.len() && pops[j].0 != 0 {
            j += 1;
        }
        let dels: Vec<usize> = pops[k..j].iter().filter(|o| o.0 == 1).map(|o| o.1).collect();
        let inss: Vec<usize> = pops[k..j].iter().filter(|o| o.0 == 2).map(|o| o.1).collect();
        let ra = dels.first().map_or(0..0, |&f| start(&ea, f)..ea[*dels.last().unwrap()]);
        let rb = inss.first().map_or(0..0, |&f| start(&eb, f)..eb[*inss.last().unwrap()]);
        match myers(&ia[ra.clone()], &ib[rb.clone()], BUDGET / 8) {
            Some(ops) if !ra.is_empty() && !rb.is_empty() => out.extend(ops.into_iter().map(|(op, i)| (op, i + if op == 2 { rb.start } else { ra.start }))),
            _ => {
                out.extend(ra.map(|i| (1, i)));
                out.extend(rb.map(|i| (2, i)));
            }
        }
        k = j;
    }
    out
}

/// Compare `old` with the current text and mark the differences as tracked
/// changes in the current document (WP's Document Compare, Word-style).
pub fn compare_into_current(wp: &mut Wp, old: &Document) {
    // (a note's text is not the document: it would get the whole other text)
    if wp.refuse_in_sub_editor() {
        return;
    }
    // (one copy of each text without its marks, none more)
    let strip = |els: &[El]| -> Vec<El> { els.iter().filter(|e| !matches!(e, El::Code(Code::RevOn { .. } | Code::RevOff { .. }))).cloned().collect() };
    let a_els = strip(&old.els);
    let b_els = strip(&wp.ed_ref().doc.els);
    let ta = tokens(&a_els);
    let tb = tokens(&b_els);
    let a: Vec<&[El]> = ta.iter().map(|&(s, t)| &a_els[s..t]).collect();
    let b: Vec<&[El]> = tb.iter().map(|&(s, t)| &b_els[s..t]).collect();
    let ops = diff(&a, &b);
    let mut out: Vec<El> = vec![];
    let mut state: u8 = 0; // 0 none, 1 del, 2 ins
    let mut changes = 0;
    let set = |out: &mut Vec<El>, state: &mut u8, want: u8, changes: &mut usize| {
        if *state == want {
            return;
        }
        match *state {
            1 => out.push(off(true)),
            2 => out.push(off(false)),
            _ => {}
        }
        match want {
            1 => {
                out.push(on(true));
                *changes += 1;
            }
            2 => {
                out.push(on(false));
                *changes += 1;
            }
            _ => {}
        }
        *state = want;
    };
    for (op, idx) in ops {
        match op {
            0 => {
                set(&mut out, &mut state, 0, &mut changes);
                out.extend_from_slice(a[idx]);
            }
            1 => {
                set(&mut out, &mut state, 1, &mut changes);
                out.extend_from_slice(a[idx]);
            }
            _ => {
                set(&mut out, &mut state, 2, &mut changes);
                out.extend_from_slice(b[idx]);
            }
        }
    }
    set(&mut out, &mut state, 0, &mut changes);
    let e = wp.ed();
    e.doc.els = out;
    e.cursor = 0;
    e.modified = true;
    e.relayout();
    e.settle();
    wp.flash(&format!("Compare: {changes} change(s) marked — Alt-F5, 7 to accept or reject"));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ed(s: &str) -> Editor {
        Editor::with_doc(Document::from_text(s), None)
    }
    #[test]
    fn typing_and_deleting_tracked() {
        let mut e = ed("abc");
        e.cursor = 3;
        insert_tracked(&mut e, El::Ch('d'));
        insert_tracked(&mut e, El::Ch('e'));
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "abcde");
        assert_eq!(count_changes(&e.doc), 1);
        // delete 'b' tracked
        delete_tracked(&mut e, 1, true);
        assert_eq!(count_changes(&e.doc), 2);
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "abcde"); // still there, struck out
        // accept all: b disappears, de stays
        let n = resolve(&mut e, 0, usize::MAX, true);
        assert_eq!(n, 2);
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "acde");
        assert_eq!(count_changes(&e.doc), 0);
    }
    use crate::keys::{Func, Input};
    use crate::ui::Wp;

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn screen(wp: &Wp) -> String {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    /// Undo after Accept or Reject brings back the marks and nothing else:
    /// not the word typed before, and typing after it is a step of its own.
    #[test]
    fn accept_and_reject_are_one_undo_step() {
        for (all, accept) in [(true, false), (true, true), (false, true)] {
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, "old words ");
            wp.input(Input::Func(Func::MarkText));
            keys(&mut wp, "71");
            assert!(wp.ed_ref().doc.track);
            keys(&mut wp, "new text here");
            let before = wp.ed_ref().doc.els.clone();
            assert_eq!(count_changes(&wp.ed_ref().doc), 1);
            wp.input(Input::Func(Func::MarkText));
            // 5 Accept All, 6 Reject All (Yes), 3 Accept at the cursor
            keys(&mut wp, match (all, accept) {
                (true, false) => "76y",
                (true, true) => "75y",
                _ => "73",
            });
            assert_eq!(count_changes(&wp.ed_ref().doc), 0, "{all} {accept}");
            assert_eq!(wp.ed_ref().doc.plain_text(0, 99), if accept { "old words new text here" } else { "old words " });
            let after = wp.ed_ref().doc.els.clone();
            wp.input(Input::Func(Func::CtrlLetter('Z')));
            assert_eq!(wp.ed_ref().doc.els, before, "{all} {accept}");
            // again, then text typed after it: Undo takes the typing only
            wp.input(Input::Func(Func::MarkText));
            keys(&mut wp, if accept { "75y" } else { "76y" });
            wp.ed().doc.track = false;
            assert_eq!(wp.ed_ref().doc.els, after);
            keys(&mut wp, "x");
            wp.input(Input::Func(Func::CtrlLetter('Z')));
            assert_eq!(wp.ed_ref().doc.els, after, "{all} {accept}");
            wp.input(Input::Func(Func::CtrlLetter('Z')));
            assert_eq!(wp.ed_ref().doc.els, before, "{all} {accept}");
        }
    }

    /// With Block on, Alt-F5 and Ctrl-F5 still reach what this program
    /// does with a Block there; with the extras hidden they are as in 5.1.
    #[test]
    fn block_reaches_track_changes_document_info_and_links() {
        fn tracked() -> Wp {
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, "one ");
            wp.ed().doc.track = true;
            keys(&mut wp, "two");
            wp.ed().doc.track = false;
            wp.input(Input::Func(Func::Right));
            keys(&mut wp, " three ");
            wp.ed().doc.track = true;
            keys(&mut wp, "four");
            assert_eq!(count_changes(&wp.ed_ref().doc), 2);
            // Block: the first change
            wp.ed().cursor = 0;
            wp.ed().block_anchor = Some(0);
            wp.ed().cursor = 6;
            wp
        }
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            // Alt-F5, 5 Track Changes, 4 Reject: the change in the Block only
            let mut wp = tracked();
            wp.input(Input::Func(Func::MarkText));
            let s = screen(&wp);
            assert!(s.contains("ToA") && s.contains("Track Changes") && s.contains("Bookmark/Link"), "{boxes}: {s}");
            keys(&mut wp, "54");
            assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "one  three four", "{boxes}");
            assert_eq!(count_changes(&wp.ed_ref().doc), 1);
            assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_none());
            // Alt-F5, 6 Bookmark/Link, 1 Hyperlink: the Block is the link's text
            let mut wp = tracked();
            wp.input(Input::Func(Func::MarkText));
            keys(&mut wp, "61example.org");
            wp.input(Input::Func(Func::Enter));
            assert!(matches!(wp.ed_ref().doc.els.first(), Some(El::Code(Code::Link(u))) if u.contains("example.org")), "{boxes}: {:?}", wp.ed_ref().doc.els);
            assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "one two three four");
            // Ctrl-F5: Document Info with its Block column
            let mut wp = tracked();
            wp.input(Input::Func(Func::TextInOut));
            let s = screen(&wp);
            assert_eq!(s.contains("Create a comment?"), !boxes, "{s}");
            if !boxes {
                keys(&mut wp, "n");
            }
            assert!(screen(&wp).contains("Document Info") && wp.ed_ref().block_anchor.is_some(), "{boxes}: {}", screen(&wp));
            keys(&mut wp, "7");
            assert!(screen(&wp).contains("Block"), "{boxes}: {}", screen(&wp));
            // Ctrl-F5, the comment of 5.1 (6.x: under 4 Comment)
            let mut wp = tracked();
            wp.input(Input::Func(Func::TextInOut));
            keys(&mut wp, if boxes { "4y" } else { "y" });
            assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Comment(_)))), "{boxes}");
            assert!(!wp.has_screens());
        }
        crate::dlg::set(false);
        // extras hidden: 5.1's four marks, and No leaves
        crate::dlg::set_extras(false);
        let mut wp = tracked();
        wp.input(Input::Func(Func::MarkText));
        let s = screen(&wp);
        assert!(s.contains("ToA") && !s.contains("Track Changes") && !s.contains("Bookmark/Link"), "{s}");
        keys(&mut wp, "5");
        assert_eq!(count_changes(&wp.ed_ref().doc), 2);
        while wp.has_screens() {
            wp.input(Input::Func(Func::Cancel));
        }
        wp.input(Input::Func(Func::TextInOut));
        keys(&mut wp, "n");
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_some());
        crate::dlg::set_extras(true);
    }

    #[test]
    fn backspace_builds_one_run() {
        let mut e = ed("abcdef");
        e.cursor = 6;
        for _ in 0..3 {
            let t = e.backspace_target().unwrap();
            delete_tracked(&mut e, t, true);
        }
        assert_eq!(count_changes(&e.doc), 1, "{:?}", e.doc.els);
        let n = resolve(&mut e, 0, usize::MAX, true);
        assert_eq!(n, 1);
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "abc");
    }

    #[test]
    fn reject_restores() {
        let mut e = ed("abc");
        e.cursor = 1;
        insert_tracked(&mut e, El::Ch('X'));
        let last = e.doc.els.len() - 1;
        delete_tracked(&mut e, last, true);
        resolve(&mut e, 0, usize::MAX, false);
        assert_eq!(e.doc.plain_text(0, e.doc.len()), "abc");
    }
    /// The search as it was up to 2.0.13 (a copy of the whole table for
    /// every round): the reference for `myers`.
    fn diff_2_0_13(a: &[u32], b: &[u32]) -> Vec<(u8, usize)> {
        let n = a.len() as isize;
        let m = b.len() as isize;
        let max = (n + m) as usize;
        let off = max as isize;
        let mut v = vec![0isize; 2 * max + 2];
        let mut trace: Vec<Vec<isize>> = vec![];
        'outer: for d in 0..=max as isize {
            trace.push(v.clone());
            let mut k = -d;
            while k <= d {
                let mut x = if k == -d || (k != d && v[(k - 1 + off) as usize] < v[(k + 1 + off) as usize]) { v[(k + 1 + off) as usize] } else { v[(k - 1 + off) as usize] + 1 };
                let mut y = x - k;
                while x < n && y < m && a[x as usize] == b[y as usize] {
                    x += 1;
                    y += 1;
                }
                v[(k + off) as usize] = x;
                if x >= n && y >= m {
                    break 'outer;
                }
                k += 2;
            }
        }
        let mut ops = vec![];
        let (mut x, mut y) = (n, m);
        for (d, vv) in trace.iter().enumerate().rev() {
            let d = d as isize;
            let k = x - y;
            let prev_k = if k == -d || (k != d && vv[(k - 1 + off) as usize] < vv[(k + 1 + off) as usize]) { k + 1 } else { k - 1 };
            let prev_x = vv[(prev_k + off) as usize];
            let prev_y = prev_x - prev_k;
            while x > prev_x && y > prev_y {
                x -= 1;
                y -= 1;
                ops.push((0, x as usize));
            }
            if d > 0 {
                if x == prev_x {
                    y -= 1;
                    ops.push((2, y as usize));
                } else {
                    x -= 1;
                    ops.push((1, x as usize));
                }
            }
            x = prev_x;
            y = prev_y;
            if x <= 0 && y <= 0 {
                break;
            }
        }
        while x > 0 && y > 0 {
            x -= 1;
            y -= 1;
            ops.push((0, x as usize));
        }
        ops.reverse();
        ops
    }

    /// Does the script turn `a` into `b`, token for token?
    fn script_ok(ops: &[(u8, usize)], a: &[u32], b: &[u32]) -> bool {
        let (mut x, mut y) = (0, 0);
        for &(op, i) in ops {
            match op {
                0 if i == x && a.get(x) == b.get(y) && x < a.len() => {
                    x += 1;
                    y += 1;
                }
                1 if i == x && x < a.len() => x += 1,
                2 if i == y && y < b.len() => y += 1,
                _ => return false,
            }
        }
        x == a.len() && y == b.len()
    }

    /// Small documents are compared as before: the same script as the
    /// search of 2.0.13, for random pairs of sequences (issue 66).
    #[test]
    fn compare_is_as_before_on_small_documents() {
        let mut seed = 12345u64;
        let mut rnd = |n: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % n.max(1)
        };
        for round in 0..3000 {
            let alphabet = 2 + rnd(12);
            let a: Vec<u32> = (0..rnd(60)).map(|_| rnd(alphabet) as u32).collect();
            // `b`: `a` with some changes, or another sequence altogether
            let b: Vec<u32> = if round % 3 == 0 {
                (0..rnd(60)).map(|_| rnd(alphabet) as u32).collect()
            } else {
                let mut b = a.clone();
                for _ in 0..rnd(8) {
                    let at = rnd(b.len() as u64 + 1) as usize;
                    match rnd(3) {
                        0 => b.insert(at, rnd(alphabet) as u32),
                        1 if at < b.len() => {
                            b.remove(at);
                        }
                        _ if at < b.len() => b[at] = rnd(alphabet) as u32,
                        _ => {}
                    }
                }
                b
            };
            let want = diff_2_0_13(&a, &b);
            assert_eq!(myers(&a, &b, BUDGET).as_ref(), Some(&want), "{a:?} {b:?}");
            assert!(script_ok(&want, &a, &b));
            // in pieces, with next to no room: still a script from a to b
            for budget in [3, 9, 40, 400] {
                let p = myers_pieces(&a, &b, budget);
                assert!(script_ok(&p, &a, &b), "budget {budget}: {a:?} {b:?} {p:?}");
            }
        }
    }

    #[test]
    fn compare_marks() {
        let old = Document::from_text("Der Vertrag ist gültig.");
        let new = Document::from_text("Der neue Vertrag ist ungültig.");
        let a_els = old.els.clone();
        let b_els = new.els.clone();
        let ta = tokens(&a_els);
        let tb = tokens(&b_els);
        let a: Vec<&[El]> = ta.iter().map(|&(s, t)| &a_els[s..t]).collect();
        let b: Vec<&[El]> = tb.iter().map(|&(s, t)| &b_els[s..t]).collect();
        let ops = diff(&a, &b);
        let ins = ops.iter().filter(|o| o.0 == 2).count();
        let del = ops.iter().filter(|o| o.0 == 1).count();
        assert!(ins >= 2 && del >= 1, "{ops:?}");
    }
}

#[cfg(test)]
mod local_date_tests {
    #[test]
    fn plain_dates_pass_through() {
        assert_eq!(super::local_date("2026-11-12"), "2026-11-12");
        assert_eq!(super::local_date("2026-11-12T00:00:00"), "2026-11-12");
        assert_eq!(super::local_date("junk"), "junk");
        // UTC noon is the same calendar day in every inhabited time zone
        assert_eq!(super::local_date("2026-07-01T12:00:00Z"), "2026-07-01");
    }
}
