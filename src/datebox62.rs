//! The box Date of the 6.2 interface (Shift-F5), as 6.2 has it: 1 Insert
//! Date Text, 2 Insert Date Code, 3 Date Format with today's date in the
//! format in force under it, OK and Cancel (both only close it).  What
//! Shift-F5 has besides in 5.1 is not shown, but its letters and
//! numbers work: O or 4 Outline (Ctrl-F5), P or 5 Paragraph Number, D or
//! 6 Define.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::menus::{date_choice, format_date};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

const ITEMS: [(char, &str); 3] = [('1', "Insert Date ~Text"), ('2', "Insert Date ~Code"), ('3', "Date ~Format...")];
const OK: usize = ITEMS.len();
const CANCEL: usize = OK + 1;

struct DateBox {
    /// The place with the focus: an item, OK, Cancel.
    focus: dlg::Focus,
}

pub fn open() -> Box<dyn Screen> {
    Box::new(DateBox { focus: dlg::Focus::new(OK) })
}

impl DateBox {
    /// Choice `k` of the menu of Shift-F5 (its order in 5.1).
    fn choose(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        match date_choice(wp, k) {
            // (6.2: from Date Formats back to this box)
            Some(s) if k == 2 => {
                self.focus = dlg::Focus::new(OK);
                Outcome::Push(s)
            }
            Some(s) => Outcome::Replace(s),
            None => Outcome::Close,
        }
    }
}

impl Screen for DateBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn ok_parent(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if dlg::focus_step(i).is_some() {
            self.focus.key(i, CANCEL + 1);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus.at < OK => self.choose(wp, self.focus.at),
            Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) | Input::Char(' ' | '0') => Outcome::Close,
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 't' => self.choose(wp, 0),
                '2' | 'c' => self.choose(wp, 1),
                '3' | 'f' => self.choose(wp, 2),
                '4' | 'o' => self.choose(wp, 3),
                '5' | 'p' => self.choose(wp, 4),
                '6' | 'd' => self.choose(wp, 5),
                _ => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        dlg::note_answers("Date", ITEMS.iter().map(|it| dlg::answer(it.0, it.1)).collect(), vec!['3']);
        let (w, h) = (38.min(g.cols), 9.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Date");
        let by = (y + h).saturating_sub(2);
        let mut cursor = None;
        for (k, (key, l)) in ITEMS.iter().enumerate() {
            let row = y + 2 + k;
            if row >= by {
                break;
            }
            g.text(x + 2, row, &format!("{key}."), dlg::MN);
            dlg::label(g, x + 5, row, l, self.focus.is(k));
            if self.focus.is(k) {
                cursor = Some((x + 5, row));
            }
            wp.hit(row, x + 1, (x + w).saturating_sub(1), HitAction::Input(Input::Char(*key)));
        }
        if y + 5 < by {
            let now = format_date(&wp.date_format(), crate::fmtmenu::german_dates(wp));
            let room = w.saturating_sub(7);
            let now = if now.chars().count() > room { now.chars().take(room.saturating_sub(1)).chain(['…']).collect() } else { now };
            g.text(x + 5, y + 5, &now, dlg::BOX);
        }
        let ok = dlg::ok_cancel(wp, g, x, w, by, self.focus.is(OK), self.focus.is(CANCEL), Input::Func(Func::Exit));
        g.cursor = cursor.or(Some((if self.focus.is(CANCEL) { ok + 11 } else { ok + 1 }, by)));
    }
}
