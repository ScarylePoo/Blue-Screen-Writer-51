//! The Equation Editor of an Equation box: the drawn equation on top, the
//! equation text below, the palette of keywords and symbols at the right.
//! 5.1 keys: F5 to the palette, PgUp/PgDn change the set, Enter puts the
//! keyword in, Ctrl-Enter the symbol, Shift-F3 to the drawing, Ctrl-F3
//! draws it anew, F7 keeps the text, F1 leaves it as it was.  In the 6.2
//! interface the same screen in dialog colours, with a Set list (F5 twice)
//! and Keyword / Symbol buttons.

use crate::dlg;
use crate::eqpal::{self, Class, Item, PALETTE};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::Next;
use crate::ui::{HitAction, Outcome, Screen, Wp};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Focus {
    Edit,
    Palette,
    Display,
}

/// Mouse codes (`HitAction::Select`) besides the palette items.
const EDIT_HIT: usize = 1_000_000;
const SET_HIT: usize = 900_000;
const SETLIST_HIT: usize = 910_000;
const KW_HIT: usize = 920_000;
const SYM_HIT: usize = 920_001;

/// The places Tab goes to in 6.2: the text (0), then these of the palette.
const PLACE_SET: usize = 1;
const PLACE_LIST: usize = 2;
const PLACE_KW: usize = 3;
const PLACE_SYM: usize = 4;

/// Length at which a line of the text breaks.
const WRAP: usize = 56;

type Done = Box<dyn FnOnce(&mut Wp, Option<String>) -> Next>;

pub struct EqEdit {
    lines: Vec<Vec<char>>,
    cy: usize,
    cx: usize,
    orig: String,
    /// the text the drawing shows (the last Ctrl-F3)
    shown: String,
    focus: Focus,
    set: usize,
    sel: usize,
    /// 6.2: the Set list is open, this entry highlighted
    set_list: Option<usize>,
    /// 6.2, in the palette: what has the focus (`PLACE_LIST`, `PLACE_SET`,
    /// `PLACE_KW`, `PLACE_SYM`), which Tab and Shift-Tab move
    place: usize,
    zoom: i32,
    pan: (i32, i32),
    asking: bool,
    msg: String,
    done: Option<Done>,
}

/// The Equation Editor for `src`; `done` gets the new text (F7) or `None`
/// (Cancel) and returns the screen to go on with.
pub fn editor(src: &str, done: impl FnOnce(&mut Wp, Option<String>) -> Next + 'static) -> Box<dyn Screen> {
    let mut lines: Vec<Vec<char>> = vec![];
    // long equations on several lines (a line end counts as a space)
    for w in src.split(' ') {
        match lines.last_mut() {
            Some(l) if l.len() + 1 + w.chars().count() <= WRAP => {
                l.push(' ');
                l.extend(w.chars());
            }
            _ => lines.push(w.chars().collect()),
        }
    }
    if lines.is_empty() {
        lines.push(vec![]);
    }
    let cy = lines.len() - 1;
    let cx = lines[cy].len();
    Box::new(EqEdit { lines, cy, cx, orig: src.to_string(), shown: src.to_string(), focus: Focus::Edit, set: 0, sel: 0, set_list: None, place: PLACE_LIST, zoom: 100, pan: (0, 0), asking: false, msg: String::new(), done: Some(Box::new(done)) })
}

/// Places on the screen (cells): the inside of the drawing, of the text
/// window and of the palette list.
struct Geo {
    disp: (usize, usize, usize, usize),
    edit: (usize, usize, usize, usize),
    pal: (usize, usize, usize, usize),
    /// the palette's frame
    pal_frame: (usize, usize, usize, usize),
    desc: usize,
    keys: usize,
}

fn geo(cols: usize, rows: usize) -> Geo {
    let boxed = dlg::on();
    let pw = 18.min(cols / 3);
    let lw = cols.saturating_sub(pw);
    let body = rows.saturating_sub(3).max(8);
    let eh = (body / 3).max(3);
    let split = body.saturating_sub(eh + 2);
    // 6.2: the Set list above the items, the buttons below them
    let (pt, pb) = if boxed { (3, 3) } else { (1, 1) };
    Geo {
        // (6.2: two boxes, one below the other; 5.1: they share a line)
        disp: (1, 1, lw.saturating_sub(2), split.saturating_sub(1 + usize::from(boxed))),
        edit: (1, split + 1, lw.saturating_sub(2), eh),
        pal: (lw + 1, pt, pw.saturating_sub(2), body.saturating_sub(pt + pb)),
        pal_frame: (lw, 0, pw, body),
        desc: body,
        keys: rows.saturating_sub(1),
    }
}

fn set_of(k: usize) -> &'static eqpal::Set {
    &PALETTE[k % PALETTE.len()]
}

/// One character to a cell: an accent (a combining character) follows its
/// letter as a character of its own; lines over and under are left out.
fn cells(s: &str) -> Vec<char> {
    s.chars()
        .filter_map(|c| match c {
            '\u{305}' | '\u{332}' => None,
            c => eqpal::spacing(c).or(Some(c)).filter(|c| !(('\u{300}'..='\u{36f}').contains(c) || ('\u{20d0}'..='\u{20ff}').contains(c))),
        })
        .collect()
}

/// Keywords one to a line (Commands, Functions), else symbols in a grid.
fn per_row(set: usize, w: usize) -> usize {
    if set_of(set).items.iter().all(|i| i.sym.is_empty() || i.class == Class::Cmd) { 1 } else { (w / 3).max(1) }
}

impl EqEdit {
    pub fn text(&self) -> String {
        self.lines.iter().map(|l| l.iter().collect::<String>()).collect::<Vec<_>>().join(" ").trim().to_string()
    }
    fn item(&self) -> &'static Item {
        let items = set_of(self.set).items;
        &items[self.sel.min(items.len() - 1)]
    }
    fn finish(&mut self, wp: &mut Wp, keep: bool) -> Outcome {
        let s = keep.then(|| self.text());
        match self.done.take().and_then(|f| f(wp, s)) {
            Some(n) => Outcome::Replace(n),
            None => Outcome::Close,
        }
    }
    fn insert(&mut self, s: &str) {
        let l = &mut self.lines[self.cy];
        for (k, c) in s.chars().enumerate() {
            l.insert(self.cx + k, c);
        }
        self.cx += s.chars().count();
        // a long line breaks at a blank (a line end counts as a blank)
        let l = &self.lines[self.cy];
        if l.len() > WRAP {
            if let Some(b) = l[..=WRAP].iter().rposition(|c| *c == ' ').filter(|&b| b > 0) {
                let mut rest = self.lines[self.cy].split_off(b);
                rest.remove(0);
                self.lines.insert(self.cy + 1, rest);
                if self.cx > b {
                    self.cy += 1;
                    self.cx -= b + 1;
                }
            }
        }
    }
    /// The highlighted item into the text: its keyword (`sym` false) or its
    /// character.  Returns false if it has no character.
    fn put(&mut self, sym: bool) -> bool {
        let it = self.item();
        if sym {
            if it.sym.is_empty() {
                return false;
            }
            // characters the language reads as commands go in literally
            let s = if it.sym.chars().count() == 1 && "{}~`&#\\^_".contains(it.sym) { format!("\\{}", it.sym) } else { it.sym.to_string() };
            self.insert(&s);
        } else {
            let l = &self.lines[self.cy];
            let before = self.cx > 0 && !l[self.cx - 1].is_whitespace();
            let after = self.cx < l.len() && l[self.cx].is_whitespace();
            self.insert(&format!("{}{}{}", if before { " " } else { "" }, it.kw, if after { "" } else { " " }));
        }
        self.focus = Focus::Edit;
        true
    }
    fn change_set(&mut self, d: isize) {
        let n = PALETTE.len() as isize;
        self.set = ((self.set as isize + d).rem_euclid(n)) as usize;
        self.sel = 0;
    }
    fn redisplay(&mut self) {
        self.shown = self.text();
    }

    fn edit_key(&mut self, i: &Input) {
        let len = self.lines[self.cy].len();
        match i {
            Input::Char(c) => self.insert(&c.to_string()),
            Input::Func(Func::Enter) => {
                let rest = self.lines[self.cy].split_off(self.cx);
                self.lines.insert(self.cy + 1, rest);
                self.cy += 1;
                self.cx = 0;
            }
            Input::Func(Func::Backspace) => {
                if self.cx > 0 {
                    self.cx -= 1;
                    self.lines[self.cy].remove(self.cx);
                } else if self.cy > 0 {
                    let l = self.lines.remove(self.cy);
                    self.cy -= 1;
                    self.cx = self.lines[self.cy].len();
                    self.lines[self.cy].extend(l);
                }
            }
            Input::Func(Func::Del) => {
                if self.cx < len {
                    self.lines[self.cy].remove(self.cx);
                } else if self.cy + 1 < self.lines.len() {
                    let l = self.lines.remove(self.cy + 1);
                    self.lines[self.cy].extend(l);
                }
            }
            Input::Func(Func::Left) => {
                if self.cx > 0 {
                    self.cx -= 1;
                } else if self.cy > 0 {
                    self.cy -= 1;
                    self.cx = self.lines[self.cy].len();
                }
            }
            Input::Func(Func::Right) => {
                if self.cx < len {
                    self.cx += 1;
                } else if self.cy + 1 < self.lines.len() {
                    self.cy += 1;
                    self.cx = 0;
                }
            }
            Input::Func(Func::Up) if self.cy > 0 => {
                self.cy -= 1;
                self.cx = self.cx.min(self.lines[self.cy].len());
            }
            Input::Func(Func::Down) if self.cy + 1 < self.lines.len() => {
                self.cy += 1;
                self.cx = self.cx.min(self.lines[self.cy].len());
            }
            Input::Func(Func::Home) => self.cx = 0,
            Input::Func(Func::End) => self.cx = len,
            Input::Func(Func::WordLeft) => {
                let l = &self.lines[self.cy];
                let mut x = self.cx;
                while x > 0 && l[x - 1].is_whitespace() {
                    x -= 1;
                }
                while x > 0 && !l[x - 1].is_whitespace() {
                    x -= 1;
                }
                self.cx = x;
            }
            Input::Func(Func::WordRight) => {
                let l = &self.lines[self.cy];
                let mut x = self.cx;
                while x < l.len() && !l[x].is_whitespace() {
                    x += 1;
                }
                while x < l.len() && l[x].is_whitespace() {
                    x += 1;
                }
                self.cx = x;
            }
            _ => {}
        }
    }

    fn palette_key(&mut self, wp: &Wp, i: &Input) {
        let g = geo(wp.cols, wp.rows);
        let n = set_of(self.set).items.len();
        let pr = per_row(self.set, g.pal.2);
        match i {
            Input::Func(Func::Left) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Right) => self.sel = (self.sel + 1).min(n - 1),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(pr),
            Input::Func(Func::Down) => self.sel = (self.sel + pr).min(n - 1),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = n - 1,
            Input::Func(Func::PgDn | Func::ScreenDown) => self.change_set(1),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.change_set(-1),
            Input::Char(c) if c.is_alphanumeric() => {
                // the next item whose keyword starts with the letter
                let items = set_of(self.set).items;
                let c = c.to_ascii_lowercase();
                if let Some(k) = (1..=n).map(|d| (self.sel + d) % n).find(|&k| items[k].kw.to_ascii_lowercase().starts_with(c)) {
                    self.sel = k;
                }
            }
            _ => {}
        }
    }

    fn display_key(&mut self, i: &Input) {
        match i {
            Input::Func(Func::Left) => self.pan.0 -= 40,
            Input::Func(Func::Right) => self.pan.0 += 40,
            Input::Func(Func::Up) => self.pan.1 -= 30,
            Input::Func(Func::Down) => self.pan.1 += 30,
            Input::Func(Func::PgUp | Func::ScreenUp) => self.zoom = (self.zoom * 5 / 4).min(800),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.zoom = (self.zoom * 4 / 5).max(25),
            Input::Func(Func::Home) => {
                self.zoom = 100;
                self.pan = (0, 0);
            }
            _ => {}
        }
    }

    fn cancel(&mut self, wp: &mut Wp) -> Outcome {
        if self.text() != self.orig.trim() {
            self.asking = true;
            return Outcome::Keep;
        }
        self.finish(wp, false)
    }
}

impl Screen for EqEdit {
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.msg.clear();
        if self.asking {
            self.asking = false;
            return if matches!(i, Input::Char('y' | 'Y')) { self.finish(wp, false) } else { Outcome::Keep };
        }
        let boxed = dlg::on();
        // 6.2: the Set list
        if let Some(k) = self.set_list {
            match i {
                Input::Func(Func::Up) => self.set_list = Some(k.saturating_sub(1)),
                Input::Func(Func::Down) => self.set_list = Some((k + 1).min(PALETTE.len() - 1)),
                Input::Func(Func::Home) => self.set_list = Some(0),
                Input::Func(Func::End) => self.set_list = Some(PALETTE.len() - 1),
                Input::Func(Func::Enter | Func::List | Func::Exit) => {
                    self.set = k;
                    self.sel = 0;
                    self.set_list = None;
                }
                Input::Char(c) => {
                    if let Some(j) = PALETTE.iter().position(|s| s.name.to_ascii_lowercase().starts_with(c.to_ascii_lowercase())) {
                        self.set = j;
                        self.sel = 0;
                        self.set_list = None;
                    }
                }
                _ => self.set_list = None,
            }
            return Outcome::Keep;
        }
        if boxed {
            // Tab and Shift-Tab: the text, Set, the list, Keyword, Symbol
            // (not while it is dim); on Set and the buttons the arrows
            // move on too, Enter or Space presses them
            let at = if self.focus == Focus::Palette { self.place } else { 0 };
            let ring = matches!(i, Input::Func(Func::Tab | Func::MarRel)) || (at != 0 && at != PLACE_LIST && dlg::focus_step(i).is_some());
            if ring {
                let fwd = dlg::focus_step(i) == Some(true);
                let mut a = dlg::step(at, 5, fwd);
                if a == PLACE_SYM && self.item().sym.is_empty() {
                    a = dlg::step(a, 5, fwd);
                }
                if a == 0 {
                    self.focus = Focus::Edit;
                } else {
                    self.focus = Focus::Palette;
                }
                self.place = if a == 0 { PLACE_LIST } else { a };
                return Outcome::Keep;
            }
            if self.focus == Focus::Palette && at != PLACE_LIST && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                match at {
                    PLACE_SET => self.set_list = Some(self.set),
                    PLACE_KW => {
                        self.put(false);
                    }
                    _ => {
                        self.put(true);
                    }
                }
                return Outcome::Keep;
            }
        }
        match i {
            Input::Func(Func::Exit) => return self.finish(wp, true),
            Input::Func(Func::Screen) => self.redisplay(),
            Input::Func(Func::Switch) => {
                self.focus = if self.focus == Focus::Display { Focus::Edit } else { Focus::Display };
                self.redisplay();
            }
            Input::Func(Func::List) => match self.focus {
                Focus::Palette if boxed => self.set_list = Some(self.set),
                Focus::Palette => self.focus = Focus::Edit,
                _ => {
                    self.focus = Focus::Palette;
                    self.place = PLACE_LIST;
                }
            },
            Input::Func(Func::Cancel | Func::Esc) => match self.focus {
                Focus::Edit => return self.cancel(wp),
                _ => self.focus = Focus::Edit,
            },
            _ => match self.focus {
                Focus::Edit => self.edit_key(i),
                Focus::Display => self.display_key(i),
                Focus::Palette => match i {
                    Input::Func(Func::Enter) => {
                        self.put(false);
                    }
                    Input::Func(Func::HardPage) => {
                        // without a character: 6.2 has the button dimmed, 5.1 puts the keyword
                        if !self.put(true) && !boxed {
                            self.put(false);
                        }
                    }
                    _ => self.palette_key(wp, i),
                },
            },
        }
        Outcome::Keep
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.asking = false;
        self.place = PLACE_LIST;
        if n >= EDIT_HIT {
            let (y, x) = ((n - EDIT_HIT) / 1000, (n - EDIT_HIT) % 1000);
            self.cy = y.min(self.lines.len() - 1);
            self.cx = x.min(self.lines[self.cy].len());
            self.focus = Focus::Edit;
            self.set_list = None;
        } else if n >= SETLIST_HIT && n < KW_HIT {
            self.set = (n - SETLIST_HIT).min(PALETTE.len() - 1);
            self.sel = 0;
            self.set_list = None;
            self.focus = Focus::Palette;
        } else if n == SET_HIT {
            self.focus = Focus::Palette;
            self.set_list = Some(self.set);
        } else if n == KW_HIT || n == SYM_HIT {
            self.put(n == SYM_HIT);
        } else if n < SET_HIT {
            self.sel = n.min(set_of(self.set).items.len() - 1);
            self.focus = Focus::Palette;
            self.set_list = None;
            if double {
                self.put(false);
            }
        }
        let _ = wp;
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = dlg::on();
        let gm = geo(g.cols, g.rows);
        let (st, hi, title) = if boxed { (dlg::BOX, dlg::SEL, dlg::MN) } else { (wp.theme.normal, wp.theme.block, wp.theme.bold) };
        g.clear(st);
        let frame = |g: &mut Grid, x: usize, y: usize, w: usize, h: usize, name: &str, on: bool| {
            if boxed {
                dlg::inner(g, x, y, w, h, name);
            } else {
                // (the window you are in has its name highlighted)
                g.frame(x, y, x + w - 1, y + h - 1, st, false);
                g.text(x + 2, y, name, if on { hi } else { title });
            }
        };
        let (dx, dy, dw, dh) = gm.disp;
        let (ex, ey, ew, eh) = gm.edit;
        let (px, py, pw, ph) = gm.pal;
        let (fx, fy, fw, fh) = gm.pal_frame;
        let set = set_of(self.set);
        frame(g, dx - 1, dy - 1, dw + 2, dh + 2, if boxed { "View Equation" } else { " Display " }, self.focus == Focus::Display);
        frame(g, ex - 1, ey - 1, ew + 2, eh + 2, if boxed { "Type Equation Text" } else { " Editing " }, self.focus == Focus::Edit);
        let pal_title = if boxed { String::new() } else { format!(" {} ", set.name) };
        frame(g, fx, fy, fw, fh, &pal_title, self.focus == Focus::Palette);
        if !boxed {
            // the two left windows share a line
            g.put(dx - 1, ey - 1, '├', st);
            g.put(dx + dw, ey - 1, '┤', st);
        }

        // ---- the drawing as one line of text (graphical screens draw over it)
        let lin = crate::equation::linear(&self.shown);
        let chars = cells(&lin);
        let parts: Vec<String> = chars.chunks(dw.max(1)).map(|c| c.iter().collect()).collect();
        let top = dy + dh.saturating_sub(parts.len()) / 2;
        for (k, p) in parts.iter().take(dh).enumerate() {
            g.text(dx + (dw - p.chars().count()) / 2, top + k, p, st);
        }

        // ---- the text
        let first = self.cy.saturating_sub(eh.saturating_sub(1));
        let left = self.cx.saturating_sub(ew.saturating_sub(1));
        for (k, l) in self.lines.iter().enumerate().skip(first).take(eh) {
            let s: String = l.iter().skip(left).take(ew).collect();
            g.text(ex, ey + k - first, &s, st);
            for c in 0..ew {
                wp.hit(ey + k - first, ex + c, ex + c + 1, HitAction::Select(EDIT_HIT + k * 1000 + (left + c).min(999)));
            }
        }

        // ---- the palette
        let items = set.items;
        let pr = per_row(self.set, pw);
        let cw = if pr == 1 { pw } else { 3 };
        let vis = ph.max(1);
        let page = (self.sel / pr) / vis * vis;
        for (k, it) in items.iter().enumerate().skip(page * pr).take(vis * pr) {
            let (r, c) = ((k / pr) - page, k % pr);
            let (x, y) = (px + c * cw, py + r);
            let on = k == self.sel;
            let s = if on && self.focus == Focus::Palette { hi } else if on { wp.theme.bold } else { st };
            let label: String = if pr == 1 { format!(" {}", it.kw) } else { format!(" {}", eqpal::shown(it)) };
            let label: String = label.chars().take(cw).collect();
            g.fill_row(y, x, x + cw, ' ', s);
            g.text(x, y, &label, s);
            wp.hit(y, x, x + cw, HitAction::Select(k));
        }
        if boxed {
            // the Set list and the two buttons
            let on = self.focus == Focus::Palette;
            let lab = if on && self.place == PLACE_SET { dlg::label(g, px, py - 2, "~Set", true) + 1 } else { g.text_mn(px, py - 2, "~Set ", st, title) };
            let field = format!("[{:<9}↕]", set.name);
            g.text(lab, py - 2, &field, if self.focus == Focus::Palette && self.set_list.is_none() { st } else { st });
            wp.hit(py - 2, px, lab + field.chars().count(), HitAction::Select(SET_HIT));
            // (one above the other: the palette is narrow)
            let (by, bx) = (py + vis, px + pw.saturating_sub(9) / 2);
            // (Keyword is what Enter in the list does)
            let kw_on = on && matches!(self.place, PLACE_LIST | PLACE_KW);
            dlg::button_hit(wp, g, bx, by, "Keyword", kw_on, Some(HitAction::Select(KW_HIT)));
            // (dim while the item has no character of its own)
            let has_sym = !self.item().sym.is_empty();
            dlg::button_hit(wp, g, bx, by + 1, "Symbol ", on && self.place == PLACE_SYM, has_sym.then_some(HitAction::Select(SYM_HIT)));
        }

        // ---- the highlighted item, the keys
        let it = self.item();
        let mut names = vec![it.kw];
        names.extend(it.alias.iter());
        let sym = if it.sym.is_empty() { String::new() } else { format!("  {}", eqpal::shown(it)) };
        let line = format!("{}{}  {}", names.join(" or "), sym, it.desc);
        g.text(1, gm.desc, &line.chars().take(g.cols.saturating_sub(2)).collect::<String>(), st);
        let keys = if self.asking {
            "Leave the equation as it was? Yes (No)".to_string()
        } else if !self.msg.is_empty() {
            self.msg.clone()
        } else {
            match (boxed, self.focus) {
                // (Cancel: F1, or Esc on the Alternate keyboard)
                (false, Focus::Edit) => format!("F7 Exit; {} Cancel; F5 Palette; Shift-F3 Switch; Ctrl-F3 Redisplay", crate::menubar::shown_key(wp, "F1")),
                (false, Focus::Palette) => format!("Enter Keyword; Ctrl-Enter Symbol; PgUp/PgDn Set; F5 or {} Back", crate::menubar::shown_key(wp, "F1")),
                (false, Focus::Display) => "Arrows Move; PgUp/PgDn Zoom; Home Reset; Shift-F3 Back".into(),
                (true, Focus::Edit) => "F5 Palette  Ctrl+F3 Redisplay  Shift+F3 View  F7 Close  Esc Cancel".into(),
                (true, Focus::Palette) => "Enter Keyword  Ctrl+Enter Symbol  F5 Set  PgUp/PgDn Set  Esc Back".into(),
                (true, Focus::Display) => "Arrows Move  PgUp/PgDn Zoom  Home Reset  Shift+F3 Back".into(),
            }
        };
        g.fill_row(gm.keys, 0, g.cols, ' ', if boxed { dlg::BTN } else { st });
        g.text(1, gm.keys, &keys.chars().take(g.cols.saturating_sub(2)).collect::<String>(), if boxed { dlg::BTN } else { st });

        // ---- the open Set list (6.2)
        if let Some(k) = self.set_list {
            let (lx, ly) = (px.saturating_sub(1), py.saturating_sub(1));
            dlg::inner(g, lx, ly, 13, PALETTE.len() + 2, "");
            for (j, s) in PALETTE.iter().enumerate() {
                let sty = if j == k { dlg::SEL } else { dlg::BOX };
                g.fill_row(ly + 1 + j, lx + 1, lx + 12, ' ', sty);
                g.text(lx + 2, ly + 1 + j, s.name, sty);
                wp.hit(ly + 1 + j, lx + 1, lx + 12, HitAction::Select(SETLIST_HIT + j));
            }
            g.cursor = Some((lx + 2, ly + 1 + k));
            return;
        }
        let (by, bx) = (py + vis, px + pw.saturating_sub(9) / 2);
        g.cursor = Some(match self.focus {
            Focus::Palette if boxed && self.place == PLACE_SET => (px, py - 2),
            Focus::Palette if boxed && self.place == PLACE_KW => (bx + 1, by),
            Focus::Palette if boxed && self.place == PLACE_SYM => (bx + 1, by + 1),
            Focus::Edit => (ex + self.cx - left, ey + self.cy - first),
            Focus::Palette => (px + (self.sel % pr) * cw, py + self.sel / pr - page),
            Focus::Display => (dx, dy),
        });
    }

    fn draw_pixels(&self, wp: &Wp, buf: &mut [u32], w: usize, h: usize, cell_h: usize) -> bool {
        let (cols, rows) = (wp.cols.max(1), wp.rows.max(1));
        let (cw, ch) = ((w / cols).max(1), cell_h.max(1));
        let (ox, oy) = (w.saturating_sub(cw * cols) / 2, h.saturating_sub(ch * rows) / 2);
        let (dx, dy, dw, dh) = geo(cols, rows).disp;
        let (x0, y0, aw, ah) = (ox + dx * cw, oy + dy * ch, dw * cw, dh * ch);
        if aw < 8 || ah < 8 || buf.len() < w * h || x0 + aw > w || y0 + ah > h {
            return false;
        }
        let m = wp.ed_ref().metrics();
        let e = crate::equation::layout(&self.shown, 1200, m);
        // twice the size on a 96-dpi screen at 100 %, smaller if it does not fit
        let mut s = 0.16 * self.zoom as f64 / 100.0;
        if e.w > 0 && self.zoom <= 100 {
            s = s.min(aw as f64 * 0.92 / e.w as f64).min(ah as f64 * 0.85 / (e.asc + e.desc).max(1) as f64);
        }
        let (pw, ph) = ((aw as f64 / s) as i32, (ah as f64 / s) as i32);
        let bx = (pw - e.w) / 2 + (self.pan.0 as f64 / s) as i32;
        let base = (ph - e.asc - e.desc) / 2 + e.asc + (self.pan.1 as f64 / s) as i32;
        let mut page = crate::page::Page { number: 1, width: pw, height: ph, runs: vec![], rules: vec![], images: vec![] };
        for mut r in e.runs {
            r.x += bx;
            r.y += base;
            page.runs.push(r);
        }
        for (rx, ry, rw, rh) in e.rules {
            page.rules.push((rx + bx, ry + base, rw, rh));
        }
        let mut px = vec![0xFFFFFFu32; aw * ah];
        crate::pagerender::render_page(&page, &mut px, aw, ah, 0, 0, s);
        for y in 0..ah {
            buf[(y0 + y) * w + x0..(y0 + y) * w + x0 + aw].copy_from_slice(&px[y * aw..(y + 1) * aw]);
        }
        true
    }
}

#[cfg(test)]
#[path = "eqedit_tests.rs"]
mod eqedit_tests;
