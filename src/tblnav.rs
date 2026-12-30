//! Table Edit: the keys that move from cell to cell, and Go To, as the
//! real 5.1 and 6.2 have them (measured, round 2.0.14).

use super::*;

/// The name of the cell of the cursor in the status line of 5.1: a locked
/// cell in brackets, one of a header row with an asterisk.
pub(super) fn name51(els: &[El], cursor: usize, r: usize, c: usize) -> String {
    let name = format!("{}{}", col_letter(c), r + 1);
    let Some(t) = table_at(els, cursor) else { return name };
    let star = if r < opt_at(els, t.def).header_rows as usize { "*" } else { "" };
    if crate::math::cell_opt(els, &t, r, c).lock { format!("Cell [{name}]{star}") } else { format!("Cell {name}{star}") }
}

/// The rows of the screen the table has in Table Edit.
fn window(wp: &Wp) -> usize {
    let menu = if crate::dlg::on() { table62::FRAME - 1 } else { 3 };
    wp.doc_rows().min(wp.rows.saturating_sub(wp.doc_top() + 1 + menu)).max(1)
}

/// After a move: the cell of the cursor above the lines of the menu (6.2
/// keeps a view of its own, `table62::hold_view`).
fn seen(wp: &mut Wp) {
    wp.after_edit();
    if crate::dlg::on() || crate::pagemode::active(wp) {
        return;
    }
    let rows = window(wp);
    let e = wp.ed();
    let d = e.layout.drow_of(e.cursor);
    if d >= e.top_row + rows {
        e.top_row = d + 1 - rows;
    }
}

/// Move the cursor by `f` after `home` times Home; false when it is not a
/// key that moves.
fn go(wp: &mut Wp, home: u8, f: Func) -> bool {
    let rows = window(wp);
    let done = TableEdit::with_table(wp, |e, t, r, c| {
        let slots = t.slots(&e.doc.els);
        let owner = |r: usize, c: usize| {
            let c = c.min(slots[r].len().saturating_sub(1));
            if let Slot::Covered { r, c } = slots[r][c] { (r, c) } else { (r, c) }
        };
        let (last_r, last_c) = (t.rows.len() - 1, t.cols.len().saturating_sub(1));
        let to = match (home, f) {
            (1, Func::Up) => owner(0, c),
            (1, Func::Down) => owner(last_r, c),
            (2.., Func::Up) => owner(0, 0),
            (2.., Func::Down) => owner(last_r, last_c),
            (1.., Func::Left) => owner(r, 0),
            (1.., Func::Right) | (_, Func::End) => owner(r, last_c),
            // the last (first) cell of the column on the screen, then one
            // screen further
            (_, Func::PgDn | Func::ScreenDown | Func::PgUp | Func::ScreenUp) => {
                e.ensure_layout();
                let down = matches!(f, Func::PgDn | Func::ScreenDown);
                let lay = &e.layout;
                let at = |r: usize| {
                    let (r, c) = owner(r, c);
                    lay.drow_of_line(lay.line_of(t.cell_range(&e.doc.els, r, c).0))
                };
                let edge = |to: usize| if down { (r..=last_r).rev().find(|&k| at(k) <= to) } else { (0..=r).find(|&k| at(k) >= to) };
                let seen = if down { edge(e.top_row + rows - 1) } else { edge(e.top_row) };
                let here = owner(r, c);
                let next = |k: usize| if down { (k + 1).min(last_r) } else { k.saturating_sub(1) };
                match seen.map(|k| owner(k, c)).filter(|k| *k != here && (k.0 > here.0) == down) {
                    Some(k) => k,
                    None => {
                        let k = if down { edge(at(r) + rows + 1) } else { edge(at(r).saturating_sub(rows + 1)) };
                        let k = k.map(|k| owner(k, c)).filter(|k| *k != here);
                        k.unwrap_or_else(|| owner(next(r), c))
                    }
                }
            }
            _ => return false,
        };
        goto_cell(e, &t, to.0, to.1);
        true
    });
    if done == Some(true) {
        seen(wp);
    }
    done == Some(true)
}

impl TableEdit {
    /// The keys that move (and Home in front of them, Go To).
    pub(super) fn navigate(&mut self, wp: &mut Wp, i: &Input) -> Option<Outcome> {
        let home = std::mem::take(&mut self.home);
        match i {
            Input::Func(Func::Home) => {
                self.home = (home + 1).min(3);
                Some(Outcome::Keep)
            }
            Input::Func(Func::GoTo) => Some(Outcome::Push(Box::new(GoToCell::default()))),
            Input::Func(f) => go(wp, home, *f).then_some(Outcome::Keep),
            _ => None,
        }
    }
}

/// Ctrl-Home in Table Edit: the name of a cell and Enter; an arrow (after
/// Home as well) goes where it goes without Go To.
#[derive(Default)]
struct GoToCell {
    text: String,
    home: u8,
}

/// The cell a name like `b3` stands for: row and column from 0.
fn cell_named(s: &str) -> Option<(usize, usize)> {
    let s = s.trim().to_ascii_uppercase();
    let n = s.find(|c: char| !c.is_ascii_uppercase())?;
    let row: usize = s[n..].parse().ok().filter(|r| *r > 0)?;
    let col = s[..n].bytes().fold(0usize, |a, b| a.saturating_mul(26).saturating_add((b - b'A') as usize + 1));
    Some((row - 1, col.checked_sub(1)?))
}

impl Screen for GoToCell {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let home = std::mem::take(&mut self.home);
        match i {
            Input::Char(c) if c.is_ascii_alphanumeric() => {
                if self.text.len() < 12 {
                    self.text.push(*c);
                }
            }
            Input::Func(Func::Backspace) => {
                self.text.pop();
            }
            Input::Func(Func::Home) => self.home = (home + 1).min(3),
            Input::Func(Func::Enter) => {
                if let Some((r, c)) = cell_named(&self.text) {
                    TableEdit::with_table(wp, |e, t, _, _| {
                        // (no such cell: the last one of the table)
                        let inside = r < t.rows.len() && c < t.cols.len();
                        let (r, c) = if inside { (r, c) } else { (t.rows.len() - 1, t.cols.len().saturating_sub(1)) };
                        let slots = t.slots(&e.doc.els);
                        let c = c.min(slots[r].len().saturating_sub(1));
                        let (r, c) = if let Slot::Covered { r, c } = slots[r][c] { (r, c) } else { (r, c) };
                        goto_cell(e, &t, r, c);
                    });
                    seen(wp);
                }
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Exit | Func::GoTo) => return Outcome::Close,
            Input::Func(f) => {
                if go(wp, home, *f) {
                    return Outcome::Close;
                }
                let (dr, dc) = match f {
                    Func::Up => (-1, 0),
                    Func::Down => (1, 0),
                    Func::Left => (0, -1),
                    Func::Right => (0, 1),
                    _ => return Outcome::Keep,
                };
                move_cell(wp, dr, dc);
                return Outcome::Close;
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            // (measured on 6.2)
            let (w, h) = (33, 6);
            let (x, y) = crate::dlg::place(g, w, h);
            crate::dlg::frame(g, x, y, w, h, "");
            g.text(x + 2, y + 2, "Go to:", crate::dlg::BOX);
            g.frame(x + 9, y + 1, x + 30, y + 3, crate::dlg::BOX, false);
            let c = g.text(x + 10, y + 2, &self.text, crate::dlg::BOX);
            crate::dlg::buttons(wp, g, x + w - 1, y + 4, &[crate::dlg::Btn::key("Cancel", false, Input::Func(Func::Cancel))]);
            g.cursor = Some((c.min(g.cols.saturating_sub(1)), (y + 2).min(g.rows.saturating_sub(1))));
            return;
        }
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
        let c = g.text(0, row, "Go to ", wp.strong());
        let c = g.text(c, row, &self.text, wp.theme.normal);
        g.cursor = Some((c.min(g.cols.saturating_sub(1)), row));
    }
}

/// One cell up, down, left or right, over the cells of a joined one.
pub(super) fn move_cell(wp: &mut Wp, dr: isize, dc: isize) {
    TableEdit::with_table(wp, |e, t, r, c| {
        // step over the cells that belong to the same joined cell
        let slots = t.slots(&e.doc.els);
        let owner = |r: usize, c: usize| match slots[r][c.min(slots[r].len() - 1)] {
            Slot::Covered { r, c } => (r, c),
            _ => (r, c.min(slots[r].len() - 1)),
        };
        let here = owner(r, c);
        let (mut nr, mut nc) = (r as isize, c as isize);
        loop {
            let (tr, tc) = (nr + dr, nc + dc);
            if tr < 0 || tc < 0 || tr >= t.rows.len() as isize || tc >= t.cols.len() as isize {
                break;
            }
            (nr, nc) = (tr, tc);
            if owner(nr as usize, nc as usize) != here {
                break;
            }
        }
        let (nr, nc) = owner(nr as usize, nc as usize);
        goto_cell(e, &t, nr, nc);
    });
    seen(wp);
}
