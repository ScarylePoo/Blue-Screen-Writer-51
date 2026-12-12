//! The boxes of Setup that 6.2 draws with drop-downs, check boxes and
//! spinners (Environment, Mouse): a row for each item as 6.2 has it, its
//! number or letter before it, the value at the column 6.2 shows it.
//! What 6.2 has and this program not is there, dim.  OK keeps what was
//! changed, Cancel puts every setting back as it was when the box opened.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};

/// What a row is.
pub enum Kind {
    /// Opens a box (`1. Backup Options...`).
    Sub(fn(&mut Wp) -> Box<dyn Screen>),
    /// A check box, `[X] Allow Undo`.
    Check(fn(&Wp) -> bool, fn(&mut Wp, bool)),
    /// A drop-down, `[50 CPS ↕]`: its choices, the one in force, choose one.
    Drop(fn(&Wp) -> Vec<String>, fn(&Wp) -> usize, fn(&mut Wp, usize)),
    /// A number typed in place or moved with its arrows, `50   ▲▼`:
    /// get, set, lowest, highest.
    Spin(fn(&Wp) -> i64, fn(&mut Wp, i64), i64, i64),
    /// Not in this program: dim.  A check box (`Some`), a drop-down with
    /// this value, a spinner, or a plain item.
    OffCheck(bool),
    OffDrop(&'static str),
    OffSpin,
    Off,
}

/// A row of the box.
pub struct Row {
    pub key: char,
    pub label: &'static str,
    pub kind: Kind,
    /// The value shown after the label (a `Sub` or `Drop` row; a `Drop`
    /// row with a value shows it plain, as a button that opens the list).
    pub value: Option<fn(&Wp) -> String>,
    /// The column of the value (from the box's left frame line).
    pub col: usize,
    /// What stands after a spinner's arrows (`(100ths of a second)`).
    pub note: &'static str,
    /// A blank line after the row.
    pub gap: bool,
}

impl Row {
    pub fn new(key: char, label: &'static str, kind: Kind) -> Row {
        Row { key, label, kind, value: None, col: 0, note: "", gap: false }
    }
    pub fn at(mut self, col: usize) -> Row {
        self.col = col;
        self
    }
    pub fn value(mut self, f: fn(&Wp) -> String) -> Row {
        self.value = Some(f);
        self
    }
    pub fn note(mut self, n: &'static str) -> Row {
        self.note = n;
        self
    }
    pub fn gap(mut self) -> Row {
        self.gap = true;
        self
    }
    fn off(&self) -> bool {
        matches!(self.kind, Kind::OffCheck(_) | Kind::OffDrop(_) | Kind::OffSpin | Kind::Off)
    }
    fn checkbox(&self) -> bool {
        matches!(self.kind, Kind::Check(..) | Kind::OffCheck(_))
    }
}

/// What the box puts back on Cancel: the settings, and the two kept in
/// files of their own (the prompt for hyphenation, the language).
struct Start {
    settings: crate::settings::Settings,
    hyph: u8,
    lang: String,
}

pub struct SetupBox {
    title: &'static str,
    w: usize,
    rows: Vec<Row>,
    /// The place with the focus: a row (that is not dim), OK, Cancel.
    focus: usize,
    /// A spinner's number being typed (row, text, first key replaces).
    typing: Option<(usize, String, bool)>,
    /// A drop-down open (row, the choice with the bar).
    drop: Option<(usize, usize)>,
    start: Start,
    /// A blank line above the buttons (6.2's Mouse box has none).
    bottom: bool,
}

/// `HitAction::Select` of the mouse: a row, a spinner's arrows, a choice
/// of an open drop-down.
const ROW_HIT: usize = 1 << 12;
const UP_HIT: usize = 2 << 12;
const DOWN_HIT: usize = 3 << 12;
const DROP_HIT: usize = 4 << 12;

impl SetupBox {
    pub fn new(wp: &Wp, title: &'static str, w: usize, rows: Vec<Row>) -> SetupBox {
        let start = Start { settings: wp.settings.clone(), hyph: crate::hyph::prompt_mode(), lang: crate::spell::default_lang(wp) };
        let mut b = SetupBox { title, w, rows, focus: 0, typing: None, drop: None, start, bottom: true };
        // (6.2 starts on OK)
        b.focus = b.places().len().saturating_sub(2);
        b
    }

    /// The places of the focus: the rows that do something, then OK and
    /// Cancel (as `usize::MAX - 1` and `usize::MAX`).
    fn places(&self) -> Vec<usize> {
        let mut p: Vec<usize> = (0..self.rows.len()).filter(|&k| !self.rows[k].off()).collect();
        p.push(OK);
        p.push(CANCEL);
        p
    }

    fn at(&self) -> usize {
        let p = self.places();
        p[self.focus.min(p.len() - 1)]
    }

    fn focus_on(&mut self, place: usize) {
        if let Some(k) = self.places().iter().position(|&p| p == place) {
            self.focus = k;
        }
    }

    /// The lines the rows take (with the blank lines after some) on a
    /// screen of `rows` lines, the blank line above the first row and the
    /// one above the buttons: the line of each row below the first, the
    /// lines of all, and whether the blank lines are there.
    fn lay(&self, rows: usize) -> (Vec<usize>, usize, bool) {
        for gaps in [true, false] {
            let mut at = Vec::with_capacity(self.rows.len());
            let mut r = 0;
            for (k, row) in self.rows.iter().enumerate() {
                at.push(r);
                r += 1 + usize::from(gaps && row.gap && k + 1 < self.rows.len());
            }
            // frame, blank, rows, blank, buttons, frame (and the status line)
            let need = r + 5 + usize::from(self.bottom);
            if need <= rows || !gaps {
                let blanks = need <= rows;
                return (at, r, blanks);
            }
        }
        unreachable!()
    }

    /// Size and place of the box on `g`: x, y, w, h, the line of the first
    /// row, the line of the buttons.
    fn geometry(&self, g: &Grid) -> (usize, usize, usize, usize, usize, usize) {
        let (_, body, blanks) = self.lay(g.rows.saturating_sub(1));
        let h = body + 3 + usize::from(blanks) * (1 + usize::from(self.bottom));
        let w = self.w.min(g.cols);
        let (x, y) = dlg::place(g, w, h.min(g.rows));
        let y = y.min(g.rows.saturating_sub(h));
        (x, y, w, h, y + 1 + usize::from(blanks), (y + h).saturating_sub(2))
    }

    fn close(&mut self, wp: &mut Wp, ok: bool) -> Outcome {
        if !ok {
            let s = self.start.settings.clone();
            crate::setup::change(wp, move |now| *now = s);
            if crate::hyph::prompt_mode() != self.start.hyph {
                crate::hyph::set_prompt_setting(self.start.hyph);
            }
            if crate::spell::default_lang(wp) != self.start.lang {
                crate::spell::set_lang(&self.start.lang);
            }
        }
        Outcome::Close
    }

    /// Row `k` chosen (its key, Enter or Space on it, a click).
    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        if self.rows.get(k).is_none_or(|r| r.off()) {
            return Outcome::Keep;
        }
        self.focus_on(k);
        match self.rows[k].kind {
            Kind::Sub(f) => return Outcome::Push(f(wp)),
            Kind::Check(get, set) => {
                let now = get(wp);
                set(wp, !now);
                wp.after_edit();
            }
            Kind::Drop(_, get, _) => self.drop = Some((k, get(wp))),
            Kind::Spin(get, ..) => self.typing = Some((k, get(wp).to_string(), true)),
            _ => {}
        }
        Outcome::Keep
    }

    /// A spinner moved by `d`.
    fn spin(&mut self, wp: &mut Wp, k: usize, d: i64) {
        if let Some(Kind::Spin(get, set, lo, hi)) = self.rows.get(k).map(|r| &r.kind) {
            let (get, set, lo, hi) = (*get, *set, *lo, *hi);
            let base = match &self.typing {
                Some((t, s, _)) if *t == k => s.trim().parse().unwrap_or_else(|_| get(wp)),
                _ => get(wp),
            };
            let n = (base + d).clamp(lo, hi);
            set(wp, n);
            if let Some((t, s, fresh)) = &mut self.typing {
                if *t == k {
                    *s = n.to_string();
                    *fresh = true;
                }
            }
        }
    }

    /// The number typed in a spinner taken (a number outside its range:
    /// the nearest it takes; not a number: nothing changes).
    fn end_typing(&mut self, wp: &mut Wp) {
        if let Some((k, s, _)) = self.typing.take() {
            if let Some(Kind::Spin(_, set, lo, hi)) = self.rows.get(k).map(|r| &r.kind) {
                if let Ok(n) = s.trim().parse::<i64>() {
                    set(wp, n.clamp(*lo, *hi));
                }
            }
        }
    }

    fn drop_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some((k, at)) = self.drop else { return Outcome::Keep };
        let Some(Kind::Drop(opts, _, set)) = self.rows.get(k).map(|r| &r.kind) else {
            self.drop = None;
            return Outcome::Keep;
        };
        let (opts, set) = (opts(wp), *set);
        let n = opts.len();
        match i {
            Input::Func(Func::Up | Func::Left) if n > 0 => self.drop = Some((k, (at + n - 1) % n)),
            Input::Func(Func::Down | Func::Right) if n > 0 => self.drop = Some((k, (at + 1) % n)),
            Input::Func(Func::Home | Func::PgUp) => self.drop = Some((k, 0)),
            Input::Func(Func::End | Func::PgDn) => self.drop = Some((k, n.saturating_sub(1))),
            Input::Func(Func::Enter | Func::Exit) | Input::Char(' ') => {
                self.drop = None;
                if at < n {
                    set(wp, at);
                    wp.after_edit();
                }
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Tab | Func::MarRel) => self.drop = None,
            // (a letter: the next choice that starts with it)
            Input::Char(c) if c.is_alphanumeric() => {
                let lc = c.to_ascii_lowercase();
                let starts = |j: usize| opts[j].chars().next().is_some_and(|f| f.to_ascii_lowercase() == lc);
                if let Some(j) = (1..=n).map(|d| (at + d) % n).find(|&j| starts(j)) {
                    self.drop = Some((k, j));
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn typing_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some((k, s, fresh)) = &mut self.typing else { return Outcome::Keep };
        let k = *k;
        match i {
            Input::Char(c) if c.is_ascii_digit() || *c == '-' => {
                if *fresh {
                    s.clear();
                    *fresh = false;
                }
                if s.chars().count() < 6 {
                    s.push(*c);
                }
            }
            Input::Func(Func::Backspace) => {
                *fresh = false;
                s.pop();
            }
            Input::Func(Func::Up) => self.spin(wp, k, 1),
            Input::Func(Func::Down) => self.spin(wp, k, -1),
            Input::Func(Func::Cancel | Func::Esc) => self.typing = None,
            Input::Func(Func::Enter) => self.end_typing(wp),
            Input::Func(Func::Tab | Func::MarRel) => {
                self.end_typing(wp);
                return self.input(wp, i);
            }
            Input::Func(Func::Exit) => {
                self.end_typing(wp);
                return self.close(wp, true);
            }
            _ => {}
        }
        Outcome::Keep
    }
}

const OK: usize = usize::MAX - 1;
const CANCEL: usize = usize::MAX;

impl Screen for SetupBox {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }
    fn ok_parent(&self) -> bool {
        true
    }
    /// (closed with the boxes over it: as its OK, the number typed kept)
    fn closing(&mut self, wp: &mut Wp) {
        self.end_typing(wp);
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.drop.is_some() {
            return self.drop_input(wp, i);
        }
        if self.typing.is_some() {
            return self.typing_input(wp, i);
        }
        let n = self.places().len();
        match i {
            Input::Func(Func::Tab | Func::Down | Func::Right) => self.focus = dlg::step(self.focus.min(n - 1), n, true),
            Input::Func(Func::MarRel | Func::Up | Func::Left) => self.focus = dlg::step(self.focus.min(n - 1), n, false),
            Input::Func(Func::Exit) => return self.close(wp, true),
            Input::Func(Func::Cancel | Func::Esc) => return self.close(wp, false),
            Input::Func(Func::Enter) | Input::Char(' ') => {
                return match self.at() {
                    OK => self.close(wp, true),
                    CANCEL => self.close(wp, false),
                    k => self.act(wp, k),
                };
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                // (its number or letter, else the letter marked in its label)
                let k = self.rows.iter().position(|r| r.key.to_ascii_lowercase() == lc).or_else(|| if lc.is_ascii_digit() { None } else { self.rows.iter().position(|r| !r.off() && dlg::mnemonic(r.label) == Some(lc)) });
                if let Some(k) = k {
                    return self.act(wp, k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        let (what, k) = (n >> 12 << 12, n & 0xFFF);
        match what {
            ROW_HIT => {
                self.end_typing(wp);
                self.drop = None;
                self.act(wp, k)
            }
            UP_HIT | DOWN_HIT => {
                self.focus_on(k);
                self.spin(wp, k, if what == UP_HIT { 1 } else { -1 });
                Outcome::Keep
            }
            DROP_HIT => {
                if let Some((r, _)) = self.drop {
                    self.drop = Some((r, k));
                    return self.drop_input(wp, &Input::Func(Func::Enter));
                }
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        dlg::note_answers(self.title, self.rows.iter().map(|r| if r.off() { dlg::answer(r.key, &r.label.replace('~', "")) } else { dlg::answer(r.key, r.label) }).collect(), self.rows.iter().filter(|r| matches!(r.kind, Kind::Sub(_))).map(|r| r.key).collect());
        let (x, y, w, h, r0, by) = self.geometry(g);
        dlg::frame(g, x, y, w, h, self.title);
        let (at, _, _) = self.lay(g.rows.saturating_sub(1));
        let focus = self.at();
        // (6.2 hides the numbers while a value is typed or a list is open)
        let numbers = self.typing.is_none() && self.drop.is_none();
        let end = (x + w).saturating_sub(2);
        let mut cursor = None;
        let mut drop_at = None;
        for (k, row) in self.rows.iter().enumerate() {
            let r = r0 + at[k];
            // (what the screen has no room for is left out)
            if r >= by {
                break;
            }
            let off = row.off();
            let (st, mn) = if off { (dlg::dim(), dlg::dim()) } else { (dlg::BOX, dlg::MN) };
            if numbers {
                g.text(x + 2, r, &format!("{}. ", row.key), mn);
            }
            let mut lx = x + 5;
            if row.checkbox() {
                let on = match row.kind {
                    Kind::Check(get, _) => get(wp),
                    Kind::OffCheck(on) => on,
                    _ => false,
                };
                g.text(lx, r, "[ ] ", st);
                if on {
                    g.put(lx + 1, r, 'X', mn);
                }
                lx += 4;
            }
            let le = if focus == k && numbers {
                cursor = Some((lx, r));
                dlg::label(g, lx, r, row.label, true)
            } else if numbers {
                g.text_mn(lx, r, row.label, st, mn)
            } else {
                g.text_mn(lx, r, row.label, st, st)
            };
            if !off {
                wp.hit(r, x + 1, (x + w).saturating_sub(1), HitAction::Select(ROW_HIT + k));
            }
            let vx = (x + row.col).max(le + 1);
            let room = end.saturating_sub(vx);
            let fit = |s: &str| -> String { s.chars().take(room).collect() };
            match &row.kind {
                Kind::Sub(_) | Kind::Off => {
                    if let Some(v) = row.value {
                        g.text(vx, r, &fit(&v(wp)), st);
                    }
                }
                Kind::Drop(opts, get, _) => {
                    let opts = opts(wp);
                    let cur = opts.get(get(wp)).cloned().unwrap_or_default();
                    if let Some(v) = row.value {
                        g.text(vx, r, &fit(&v(wp)), st);
                    } else {
                        let pad = opts.iter().map(|o| o.chars().count()).max().unwrap_or(0);
                        g.text(vx, r, &fit(&format!("[{cur:<pad$} ↕]")), mn);
                    }
                    if self.drop.is_some_and(|d| d.0 == k) {
                        drop_at = Some((vx, r, opts));
                    }
                }
                Kind::OffDrop(v) => {
                    g.text(vx, r, &fit(&format!("[{v} ↕]")), st);
                }
                Kind::Spin(get, ..) => {
                    let typed = self.typing.as_ref().filter(|t| t.0 == k);
                    let v = typed.map_or_else(|| get(wp).to_string(), |t| t.1.clone());
                    g.text(vx, r, &fit(&format!("{v:<4}")), mn);
                    if typed.is_some() {
                        cursor = Some((vx + v.chars().count(), r));
                    }
                    if vx + 7 <= end {
                        g.text(vx + 5, r, "▲▼", mn);
                        wp.hit(r, vx + 5, vx + 6, HitAction::Select(UP_HIT + k));
                        wp.hit(r, vx + 6, vx + 7, HitAction::Select(DOWN_HIT + k));
                        g.text(vx + 8, r, &row.note.chars().take(end.saturating_sub(vx + 8)).collect::<String>(), st);
                    }
                }
                Kind::OffSpin => {
                    if vx + 7 <= end {
                        g.text(vx + 5, r, "▲▼", st);
                        g.text(vx + 8, r, &row.note.chars().take(end.saturating_sub(vx + 8)).collect::<String>(), st);
                    }
                }
                Kind::Check(..) | Kind::OffCheck(_) => {}
            }
        }
        let ok = dlg::ok_cancel(wp, g, x, w, by, focus == OK, focus == CANCEL, Input::Func(Func::Exit));
        if focus == OK && numbers {
            cursor = Some((ok + 3, by));
        } else if focus == CANCEL {
            cursor = Some((ok + 11, by));
        }
        // the open drop-down, over its field: its choices, the one in force marked
        if let Some((vx, r, opts)) = drop_at {
            let n = opts.len();
            let sel = self.drop.map_or(0, |d| d.1).min(n.saturating_sub(1));
            let vis = n.min(g.rows.saturating_sub(2)).max(1);
            let off = (sel + 1).saturating_sub(vis);
            let iw = opts.iter().map(|o| o.chars().count()).max().unwrap_or(0) + 2;
            let pw = (iw + 2).min(g.cols);
            let px = vx.min(g.cols.saturating_sub(pw));
            let py = r.saturating_sub(1 + sel - off).min(g.rows.saturating_sub(vis + 2));
            dlg::inner(g, px, py, pw, vis + 2, "");
            for (j, o) in opts.iter().enumerate().skip(off).take(vis) {
                let rr = py + 1 + j - off;
                let st = if j == sel { dlg::SEL } else { dlg::BOX };
                g.fill_row(rr, px + 1, (px + pw).saturating_sub(1), ' ', st);
                g.text(px + 2, rr, &o.chars().take(pw.saturating_sub(3)).collect::<String>(), st);
                wp.hit(rr, px + 1, (px + pw).saturating_sub(1), HitAction::Select(DROP_HIT + j));
            }
            cursor = Some((px + 2, py + 1 + sel - off));
        }
        g.cursor = cursor;
    }
}

/// A drop-down of an entry of a group open in place (Screen Setup,
/// Window Options, 8 Status Line): its list opens over the field
/// `[Filename ↕]` on the line of `anchor`, as in 6.2; Enter or a click
/// chooses, Esc closes it, and the box under it stays as it was.
pub struct DropList {
    anchor: String,
    opts: Vec<String>,
    at: usize,
    set: std::rc::Rc<dyn Fn(&mut Wp, usize)>,
}

impl DropList {
    pub fn new(anchor: &str, opts: Vec<String>, at: usize, set: std::rc::Rc<dyn Fn(&mut Wp, usize)>) -> Box<DropList> {
        let at = at.min(opts.len().saturating_sub(1));
        Box::new(DropList { anchor: anchor.into(), opts, at, set })
    }

    fn choose(&mut self, wp: &mut Wp) -> Outcome {
        if self.at < self.opts.len() {
            (self.set)(wp, self.at);
            wp.after_edit();
        }
        Outcome::Close
    }

    /// The field on the screen under it: the column of its `[`, its line.
    fn field(&self, g: &Grid) -> Option<(usize, usize)> {
        (0..g.rows).find_map(|r| {
            let line: Vec<char> = (0..g.cols).map(|c| g.get(c, r).map_or(' ', |c| c.ch)).collect();
            let s: String = line.iter().collect();
            let a = s.find(&self.anchor)?;
            let after = s[a..].find('[')? + a;
            s[after..].contains('↕').then(|| (s[..after].chars().count(), r))
        })
    }
}

impl Screen for DropList {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }

    fn part_of_box(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.opts.len();
        match i {
            Input::Func(Func::Up | Func::Left) if n > 0 => self.at = (self.at + n - 1) % n,
            Input::Func(Func::Down | Func::Right) if n > 0 => self.at = (self.at + 1) % n,
            Input::Func(Func::Home | Func::PgUp) => self.at = 0,
            Input::Func(Func::End | Func::PgDn) => self.at = n.saturating_sub(1),
            Input::Func(Func::Enter | Func::Exit) | Input::Char(' ') => return self.choose(wp),
            Input::Func(Func::Cancel | Func::Esc | Func::Tab | Func::MarRel) => return Outcome::Close,
            // (a letter or a number: that choice)
            Input::Char(c) if c.is_ascii_digit() => {
                let k = c.to_digit(10).unwrap_or(0) as usize;
                if (1..=n).contains(&k) {
                    self.at = k - 1;
                    return self.choose(wp);
                }
            }
            Input::Char(c) if c.is_alphanumeric() => {
                let lc = c.to_ascii_lowercase();
                let starts = |j: usize| self.opts[j].chars().next().is_some_and(|f| f.to_ascii_lowercase() == lc);
                if let Some(j) = (1..=n).map(|d| (self.at + d) % n).find(|&j| starts(j)) {
                    self.at = j;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.at = n;
        self.choose(wp)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let n = self.opts.len();
        let (vx, r) = self.field(g).unwrap_or((g.cols / 2, g.rows / 2));
        let sel = self.at.min(n.saturating_sub(1));
        let vis = n.min(g.rows.saturating_sub(2)).max(1);
        let off = (sel + 1).saturating_sub(vis);
        let iw = self.opts.iter().map(|o| o.chars().count()).max().unwrap_or(0) + 2;
        let pw = (iw + 2).min(g.cols);
        let px = vx.min(g.cols.saturating_sub(pw));
        let py = r.saturating_sub(1 + sel - off).min(g.rows.saturating_sub(vis + 2));
        dlg::inner(g, px, py, pw, vis + 2, "");
        for (j, o) in self.opts.iter().enumerate().skip(off).take(vis) {
            let rr = py + 1 + j - off;
            let st = if j == sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(rr, px + 1, (px + pw).saturating_sub(1), ' ', st);
            g.text(px + 2, rr, &o.chars().take(pw.saturating_sub(3)).collect::<String>(), st);
            wp.hit(rr, px + 1, (px + pw).saturating_sub(1), HitAction::Select(j));
        }
        g.cursor = Some((px + 2, py + 1 + sel - off));
    }
}

// ------------------------------------------------------------ the boxes

fn set(wp: &mut Wp, f: impl FnOnce(&mut crate::settings::Settings)) {
    crate::setup::change(wp, f);
}

/// The names of Cursor Speed (6.2: Normal, 15 to 50 CPS; here a held key
/// moves one, two, three or four steps each time it repeats).
const SPEEDS62: [&str; 4] = ["Normal", "2 Steps", "3 Steps", "4 Steps"];

/// Setup, Environment as 6.2 has it: 1 to 5 open boxes, 6 and 7
/// drop-downs, then the check boxes.  Allow Undo, Format Document for
/// Default Printer on Open, WP 5.1 Cursor Movement and Allow Duplicate
/// Codes are not settings of this program (dim, as it behaves).  What
/// this program adds is in Environment Extras (X).
pub fn environment(wp: &Wp) -> Box<dyn Screen> {
    let rows = vec![
        Row::new('1', "~Backup Options...", Kind::Sub(|_| crate::setup::backup())),
        Row::new('2', "B~eep Options...", Kind::Sub(|_| crate::setup::beep_options())),
        Row::new('3', "~Units of Measure...", Kind::Sub(|_| crate::setup::units())),
        Row::new('4', "~Language...", Kind::Drop(|_| crate::spell::langs().iter().map(|l| l.name.to_string()).collect(), lang_now, |_, k| {
            if let Some(l) = crate::spell::langs().get(k) {
                crate::spell::set_lang(l.code);
            }
        }))
        .value(|wp| crate::spell::lang_info(&crate::spell::default_lang(wp)).name.into())
        .at(34),
        Row::new('5', "~Delimited Text Options...", Kind::Sub(|_| crate::envx::delimited())).gap(),
        Row::new('6', "~Cursor Speed", Kind::Drop(|_| SPEEDS62.iter().map(|s| s.to_string()).collect(), |wp| (wp.settings.env.cursor_speed.clamp(1, 4) - 1) as usize, |wp, k| set(wp, |s| s.env.cursor_speed = k as u8 + 1))).at(35),
        Row::new('7', "~Prompt for Hyphenation", Kind::Drop(|_| crate::hyph::PROMPT_NAMES.iter().map(|s| s.to_string()).collect(), |_| crate::hyph::prompt_mode() as usize, |_, k| crate::hyph::set_prompt_setting(k as u8))).at(35).gap(),
        Row::new('A', "~Allow Undo", Kind::OffCheck(true)),
        Row::new('F', "~Format Document for Default Printer on Open", Kind::OffCheck(false)),
        Row::new('K', "WP 5.1 ~Keyboard (F1 = Cancel)", Kind::Check(|wp| !wp.settings.alternate_keys, |wp, on| set(wp, |s| s.alternate_keys = !on))),
        Row::new('W', "~WP 5.1 Cursor Movement", Kind::OffCheck(true)),
        Row::new('T', "Au~to Code Placement", Kind::Check(|wp| crate::compat::get(&wp.settings, "codes"), |wp, on| set(wp, |s| crate::compat::set(s, "codes", on)))),
        Row::new('O', "All~ow Duplicate Codes", Kind::OffCheck(false)),
        Row::new('V', "Lea~ve Block On After Block Operation", Kind::Check(|wp| wp.settings.block_stays, |wp, on| set(wp, |s| s.block_stays = on))),
        Row::new('Y', "T~yping Replaces Blocked Text", Kind::Check(|wp| wp.settings.typing_replaces_block, |wp, on| set(wp, |s| s.typing_replaces_block = on))),
        Row::new('X', "E~xtras of This Program...", Kind::Sub(|_| crate::setup::environment_extras())),
    ];
    Box::new(SetupBox::new(wp, "Environment", 72, rows))
}

fn lang_now(wp: &Wp) -> usize {
    let code = crate::spell::lang_info(&crate::spell::default_lang(wp)).code;
    crate::spell::langs().iter().position(|l| l.code == code).unwrap_or(0)
}

/// Setup, Mouse as 6.2 has it.  The mouse is the system's: its type, port,
/// speed and buttons are set there (dim); the double-click interval is
/// this program's.
pub fn mouse(wp: &Wp) -> Box<dyn Screen> {
    let rows = vec![
        Row::new('1', "~Type...", Kind::Off).value(|_| "System Mouse".into()).at(16).gap(),
        Row::new('2', "~Port", Kind::OffDrop("N/A ")).at(30).gap(),
        Row::new('3', "~Double-click Interval", Kind::Spin(|wp| wp.settings.env.double_click as i64, |wp, n| set(wp, |s| s.env.double_click = n as u32), 10, 200)).at(30).note("(100ths of a second)").gap(),
        Row::new('4', "~Acceleration Factor", Kind::OffSpin).at(30).note("(0=None,  100=Fast)").gap(),
        Row::new('5', "~Left-handed Mouse", Kind::OffCheck(false)),
    ];
    let mut b = SetupBox::new(wp, "Mouse", 60, rows);
    b.bottom = false;
    Box::new(b)
}
