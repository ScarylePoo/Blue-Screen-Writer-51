//! The box Date of the 6.2 interface (Shift-F5), as 6.2 has it: 1 Insert
//! Date Text, 2 Insert Date Code, 3 Date Format with today's date in the
//! format in force under it, OK and Cancel (both only close it).  What
//! Shift-F5 has besides in 5.1 is not shown, but its letters and
//! numbers work: O or 4 the outline line of 5.1, P or 5 Paragraph Number, D or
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
                // (4 1, 4 2 ..., O 1, O 2 ... of macros made before 2.0.13: On, Off ... as in 5.1)
                '4' | 'o' => Outcome::Replace(crate::styles_ui::outline_menu_line()),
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

// ------------------------------------------------------- Date Formats

/// The formats of the box Date Formats, in the characters this program
/// writes a date format in.  C, the time with seconds, has none for the
/// seconds: it is shown, but cannot be chosen.
const FORMATS: [(char, &str); 12] = [
    ('1', "3 1, 4"),
    ('2', "2/1/5"),
    ('3', "%3 1, 4"),
    ('4', "1 3 4"),
    ('5', "6, 3 1, 4"),
    ('6', "8:9 0"),
    ('7', "%1%35"),
    ('8', "3 1, 4 (8:90)"),
    ('9', "4-%2-%1"),
    ('A', "2/1"),
    ('B', "%3 1"),
    ('C', ""),
];
const EDIT: usize = FORMATS.len();
const F_OK: usize = EDIT + 1;
const F_CANCEL: usize = EDIT + 2;

/// The box Date Formats (Shift-F5, 3; Tools, Date, Format), as measured on
/// the real 6.2 (runs S2t7, S2t8): twelve formats shown with the date and
/// time of now, the one in use marked; its number or letter chooses one
/// and the box stays, OK keeps it, Cancel puts back what was there; E
/// (Edit) types a format of one's own.
struct Formats {
    focus: dlg::Focus,
    was: String,
}

pub fn formats(wp: &Wp) -> Box<dyn Screen> {
    Box::new(Formats { focus: dlg::Focus::new(F_OK), was: wp.date_format() })
}

/// Do two formats write every date alike (`$3` and `%3`)?  Tried on a day
/// whose parts all differ, in one figure and in two.
fn alike(a: &str, b: &str) -> bool {
    [(2024, 3, 5, 9, 7, 2), (2031, 11, 23, 14, 48, 0)].into_iter().all(|t| crate::menus::format_date_of(a, false, t) == crate::menus::format_date_of(b, false, t))
}

/// How the format of line `k` writes now.
fn sample(wp: &Wp, k: usize) -> String {
    match FORMATS[k].1 {
        "" => {
            let (.., h, m, _) = crate::sys::now_local();
            format!("{h:02}:{m:02}:00")
        }
        f => format_date(f, crate::fmtmenu::german_dates(wp)),
    }
}

impl Formats {
    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        match k {
            EDIT => {
                self.focus = dlg::Focus::new(F_OK);
                return Outcome::Push(crate::menus::date_format_prompt(wp));
            }
            F_OK => return Outcome::Close,
            F_CANCEL => {
                if wp.date_format() != self.was {
                    wp.set_date_format(&self.was);
                }
                return Outcome::Close;
            }
            _ => {}
        }
        match FORMATS[k].1 {
            "" => wp.flash("ERROR: A time with seconds is not available"),
            f => {
                wp.set_date_format(f);
                self.focus = dlg::Focus::new(F_OK);
            }
        }
        Outcome::Keep
    }
}

impl Screen for Formats {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn ok_parent(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.focus.key_skip(i, F_CANCEL + 1, |k| k < EDIT && FORMATS[k].1.is_empty()) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => self.act(wp, self.focus.at),
            Input::Func(Func::Exit) => Outcome::Close,
            Input::Func(Func::Cancel | Func::Esc) => self.act(wp, F_CANCEL),
            Input::Char('e' | 'E') => self.act(wp, EDIT),
            Input::Char(c) => match FORMATS.iter().position(|f| f.0 == c.to_ascii_uppercase()) {
                Some(k) => self.act(wp, k),
                None => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.act(wp, n.min(F_CANCEL))
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        dlg::note_answers("Date Formats", FORMATS.iter().map(|f| dlg::answer(f.0, "")).chain([dlg::answer('e', "~Edit...")]).collect(), vec!['e']);
        // (a screen of 20 lines: the status line stays in view)
        let (w, h) = (63.min(g.cols), 19.min(if g.rows >= 20 { g.rows - 2 } else { g.rows }));
        let (x, _) = dlg::place(g, w, h);
        // (one line higher than the middle, as in 6.2)
        let y = (g.rows.saturating_sub(h + 1) / 2).max(usize::from(g.rows > h));
        dlg::frame(g, x, y, w, h, "Date Formats");
        let by = (y + h).saturating_sub(2);
        let room = w.saturating_sub(12);
        let cut = |s: String| if s.chars().count() > room { s.chars().take(room.saturating_sub(1)).chain(['…']).collect() } else { s };
        let german = crate::fmtmenu::german_dates(wp);
        let now = wp.date_format();
        let used = FORMATS.iter().position(|f| f.1 == now).or_else(|| FORMATS.iter().position(|f| !f.1.is_empty() && alike(f.1, &now)));
        if y + 2 < by {
            let c = g.text(x + 2, y + 2, "Current Format:  ", dlg::BOX);
            g.text(c, y + 2, &format_date(&now, german).chars().take(w.saturating_sub(21)).collect::<String>(), dlg::BOX);
        }
        let mut cursor = None;
        for (k, (key, f)) in FORMATS.iter().enumerate() {
            let row = y + 4 + k;
            if row >= by {
                break;
            }
            let st = if f.is_empty() { dlg::dim() } else { dlg::BOX };
            g.text(x + 2, row, &format!("{key}."), if f.is_empty() { st } else { dlg::MN });
            g.text(x + 5, row, "( )", st);
            if used == Some(k) {
                g.text(x + 6, row, "■", dlg::MN);
            }
            let e = g.text(x + 9, row, &cut(sample(wp, k)), if self.focus.is(k) { dlg::SEL } else { st });
            if self.focus.is(k) {
                cursor = Some((x + 9, row));
            }
            if !f.is_empty() {
                wp.hit(row, x + 2, e, HitAction::Select(k));
            }
        }
        dlg::button_hit(wp, g, x + 3, by, "~Edit...", self.focus.is(EDIT), Some(HitAction::Select(EDIT)));
        let row = [dlg::Btn::hit("OK", self.focus.is(F_OK), Some(HitAction::Select(F_OK))), dlg::Btn::hit("Cancel", self.focus.is(F_CANCEL), Some(HitAction::Select(F_CANCEL)))];
        let at = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        let button = match self.focus.at {
            EDIT => x + 4,
            F_CANCEL => at[1] + 1,
            _ => at[0] + 1,
        };
        g.cursor = Some(cursor.unwrap_or((button, by)));
    }
}
