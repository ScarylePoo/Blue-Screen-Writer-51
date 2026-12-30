//! Line spacing on the text editing screen, as 5.1 and 6.2 show it
//! (measured on both): a line of text takes as many screen rows as its
//! line spacing, rounded (1 to 1.49 one row, 1.5 to 2.49 two, 2.5 to 3.49
//! three …): the line itself and blank rows below it.  What counts is the
//! spacing in effect at the end of the line; a fixed line height does not
//! change the screen.  The lines of the cells of a table row, and of text
//! columns side by side, go down each at their own spacing.
//!
//! Only the display rows of an `Editor`'s layout are changed (`apply`):
//! pages, printing, View Document and Page Mode never see it.

use crate::layout::{BorderKind, DRow, Layout, LineEnd, VRow};

/// Screen rows of a line with this line spacing (percent).
pub fn rows_of(spacing: u32) -> usize {
    ((spacing as usize + 50) / 100).max(1)
}

/// Rows of one group are laid out together: (kind, block or border row,
/// group of parallel columns, page).
type Key = (u8, usize, usize, u32);

/// Put the blank rows of the line spacing into the display rows of `l`.
pub fn apply(l: &mut Layout) {
    spread(l);
    l.breaks_above_borders();
}

fn spread(l: &mut Layout) {
    if l.tall.is_empty() && !l.lines.iter().any(|x| rows_of(x.spacing) > 1) {
        return;
    }
    let tall = std::mem::take(&mut l.tall);
    // of every row: what it stands side by side with
    let mut border: Option<usize> = None;
    let keys: Vec<Key> = (0..l.vrows.len())
        .map(|v| match &l.vrows[v] {
            VRow::Border { kind, .. } => {
                border = (*kind != BorderKind::Bottom).then_some(v);
                (0, v, 0, 0)
            }
            VRow::Lines(ls) => match (border, ls.first().and_then(|&li| l.line_col.get(li).copied().flatten())) {
                (Some(b), _) => (1, b, 0, l.vrow_page[v]),
                (None, Some(c)) => (2, c.block, c.group, l.vrow_page[v]),
                (None, None) => (0, v, 0, 0),
            },
            VRow::Gap(_) => (0, v, 0, 0),
        })
        .collect();
    // of every line: its cell (they follow each other in the text)
    let mut n = 0;
    let cells: Vec<usize> = l
        .lines
        .iter()
        .enumerate()
        .map(|(li, x)| {
            let own = n;
            n += usize::from(x.term == LineEnd::Cell);
            l.line_col.get(li).copied().flatten().map_or(own, |c| c.col)
        })
        .collect();
    let old = std::mem::take(&mut l.drows);
    let mut out: Vec<DRow> = Vec::with_capacity(old.len() * 2);
    let mut parts: Vec<Vec<usize>> = vec![];
    let mut line_drow = vec![0; l.lines.len()];
    let mut i = 0;
    while i < old.len() {
        let DRow::V(v) = old[i] else {
            out.push(old[i]);
            i += 1;
            continue;
        };
        l.vrow_drow[v] = out.len();
        // (a table with cells joined downwards; not one with the boxes of
        // comments or subdocuments among its rows)
        if let VRow::Border { table, kind: BorderKind::Top, .. } = l.vrows[v] {
            let end = old[i..].iter().position(|d| matches!(d, DRow::V(w) if matches!(l.vrows[*w], VRow::Border { kind: BorderKind::Bottom, .. })));
            if let (Some(t), Some(n)) = (tall.iter().find(|t| t.table == table), end) {
                let rows = &old[i..=i + n];
                if rows.iter().all(|d| matches!(d, DRow::V(_) | DRow::Break(_))) {
                    crate::joined::screen(l, t, rows, &mut out, &mut parts, &mut line_drow);
                    i += n + 1;
                    continue;
                }
            }
        }
        let VRow::Lines(first) = &l.vrows[v] else {
            out.push(old[i]);
            i += 1;
            continue;
        };
        // the rows of the group, and the comment boxes among them
        let mut group = vec![v];
        let mut boxes = vec![];
        i += 1;
        while i < old.len() {
            match old[i] {
                DRow::V(w) if keys[v].0 != 0 && keys[w] == keys[v] => group.push(w),
                DRow::Comment { el, .. } | DRow::Subdoc { el, .. } | DRow::Rest { el, .. } => boxes.push((el, old[i])),
                _ => break,
            }
            i += 1;
        }
        if keys[v].0 == 0 {
            // text alone: its comment boxes stand between it and the blank rows
            let rows = first.iter().map(|&li| rows_of(l.lines[li].spacing)).max().unwrap_or(1);
            for &li in first {
                line_drow[li] = out.len();
            }
            out.push(DRow::V(v));
            out.extend(boxes.into_iter().map(|b| b.1));
            for _ in 1..rows {
                out.push(DRow::Part { v, k: parts.len() });
                parts.push(vec![]);
            }
            continue;
        }
        // side by side: every cell or column goes down on its own
        // (cell, its lines as (row of the group, line))
        let mut cols: Vec<(usize, Vec<(usize, usize)>)> = vec![];
        for (r, &w) in group.iter().enumerate() {
            let VRow::Lines(ls) = &l.vrows[w] else { continue };
            for &li in ls {
                match cols.iter_mut().find(|c| c.0 == cells[li]) {
                    Some(c) => c.1.push((r, li)),
                    None => cols.push((cells[li], vec![(r, li)])),
                }
            }
        }
        // (its height; lines that share a row, those a row of a fixed
        // height has no room for, share it here)
        // (the screen rows line `k` of a cell goes below the one before it)
        let step = |c: &[(usize, usize)], k: usize| if k > 0 && c[k - 1].0 != c[k].0 { rows_of(l.lines[c[k - 1].1].spacing) } else { 0 };
        let height = |c: &[(usize, usize)]| (0..c.len()).map(|k| step(c, k)).sum::<usize>() + rows_of(l.lines[c[c.len() - 1].1].spacing);
        let tall = cols.iter().map(|c| c.1[0].0 + height(&c.1)).max().unwrap_or(1).max(group.len());
        let mut lines: Vec<Vec<usize>> = vec![vec![]; tall];
        for (_, c) in &cols {
            // (vertical alignment: a cell moved down in its row)
            let (above, below) = (c[0].0, group.len() - 1 - c[c.len() - 1].0);
            let free = tall - height(c);
            let mut at = match (above, below) {
                (0, _) => 0,
                (_, 0) => free,
                _ => free / 2,
            };
            for (k, &(_, li)) in c.iter().enumerate() {
                at += step(c, k);
                lines[at].push(li);
            }
        }
        for ls in lines {
            let (from, to) = (ls.iter().map(|&li| l.lines[li].start).min(), ls.iter().map(|&li| l.lines[li].end).max());
            for &li in &ls {
                line_drow[li] = out.len();
            }
            // (the row it belongs to: the one of its first line)
            let w = ls.first().and_then(|&li| l.line_vrow.get(li)).copied().unwrap_or(v);
            out.push(DRow::Part { v: w, k: parts.len() });
            if let (Some(a), Some(b)) = (from, to) {
                let here = |el: usize| el >= a && el < b && ls.iter().any(|&li| (l.lines[li].start..l.lines[li].end).contains(&el));
                out.extend(boxes.iter().filter(|x| here(x.0)).map(|x| x.1));
            }
            parts.push(ls);
        }
        for &w in &group {
            if let VRow::Lines(ls) = &l.vrows[w] {
                l.vrow_drow[w] = ls.iter().map(|&li| line_drow[li]).min().unwrap_or(l.vrow_drow[v]);
            }
        }
    }
    l.drows = out;
    l.parts = parts;
    l.line_drow = line_drow;
    l.tall = tall;
    l.codes_rows_to_border();
}

/// Home,Up and Home,Down in a text whose line spacing shows: to the first
/// or last line on the screen of `rows` rows, from there one screen on (by
/// screen rows, as 5.1 moves, measured).  false: no line spacing shows.
pub fn screen_move(e: &mut crate::editor::Editor, rows: usize, down: bool) -> bool {
    e.ensure_layout();
    if !e.layout.lines.iter().any(|x| rows_of(x.spacing) > 1) || rows == 0 {
        return false;
    }
    let row = |e: &crate::editor::Editor| e.layout.drow_of_line(e.layout.line_of(e.cursor));
    let text_row = |e: &crate::editor::Editor| {
        let li = e.layout.line_of(e.cursor);
        e.layout.line_vrow.get(li).copied().unwrap_or(li)
    };
    // as far as display row `last` (every step goes to another row of text
    // in that direction: one that does not would never end)
    let go = |e: &mut crate::editor::Editor, last: usize| {
        for _ in 0..e.layout.lines.len() {
            let (before, at) = (e.cursor, text_row(e));
            if down { e.down() } else { e.up() }
            let (r, now) = (row(e), text_row(e));
            if if down { now <= at || r > last } else { now >= at || r < last } {
                e.cursor = before;
                break;
            }
        }
    };
    let (at, top) = (row(e), e.top_row);
    go(e, if down { top + rows - 1 } else { top });
    if row(e) != at {
        return true;
    }
    if down {
        go(e, top + 2 * rows - 1);
        // (a whole screen on, also when the text ends before its foot)
        if row(e) >= top + rows {
            e.top_row = top + rows;
        }
    } else {
        go(e, top.saturating_sub(rows));
        e.top_row = top.saturating_sub(rows).min(row(e));
    }
    true
}

impl Layout {
    /// The row of text or table display row `d` belongs to.
    pub fn vrow_at(&self, d: usize) -> Option<usize> {
        match *self.drows.get(d)? {
            DRow::V(v) | DRow::Part { v, .. } | DRow::Rest { v, .. } => Some(v),
            _ => None,
        }
    }

    /// The lines shown on display row `d` (none on a blank row, a border,
    /// a page break).
    pub fn lines_at(&self, d: usize) -> &[usize] {
        match self.drows.get(d) {
            Some(DRow::V(v) | DRow::Rest { v, .. }) => match self.vrows.get(*v) {
                Some(VRow::Lines(ls)) => ls,
                _ => &[],
            },
            Some(DRow::Part { k, .. }) => self.parts.get(*k).map_or(&[], |p| p),
            _ => &[],
        }
    }

    /// The lines a click on display row `d` can mean: those on it and
    /// those whose blank rows reach down to it.
    pub fn lines_over(&self, d: usize) -> Vec<usize> {
        let mut out = self.lines_at(d).to_vec();
        if !matches!(self.drows.get(d), Some(DRow::Part { .. })) {
            return out;
        }
        for up in (0..d).rev() {
            let ls = self.lines_at(up);
            out.extend(ls.iter().copied().filter(|&li| up + rows_of(self.lines[li].spacing) > d));
            // (above it the text of another row)
            if !matches!(self.drows[up], DRow::Part { .. } | DRow::Comment { .. } | DRow::Subdoc { .. }) {
                if out.is_empty() {
                    out.extend_from_slice(ls);
                }
                break;
            }
        }
        out
    }
}
