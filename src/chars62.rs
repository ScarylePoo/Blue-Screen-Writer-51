//! The box WordPerfect Characters of the 6.2 interface (Ctrl-W, Ctrl-2),
//! laid out as 6.2 has it: 1 Number, 2 Set (a drop-down list), 3
//! Characters (six rows of sixteen in a frame, with a scroll bar), Help,
//! Insert and Cancel.  Not in 6.2: right of the Number the Unicode number
//! of the character (U), to be typed there too, and the Unicode blocks
//! after the sets of the list.  The 5.1 interface has the table of
//! `chargrid.rs`, whose sets and blocks these are.

use crate::chargrid::{self, BLOCKS, SETS, block, block_of, hex_number, insertable, is_mark, starts_hex, text_at};
use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::open62::Field;
use crate::ui::{HitAction, Outcome, Screen, Wp};

/// Characters in a row, rows shown.
const ACROSS: usize = 16;
const ROWS: usize = 6;

/// The names of the sets, `~` before the letter that takes one in the list.
const NAMES: [&str; SETS.len()] = [
    "~ASCII",
    "Mu~ltinational",
    "~Phonetic",
    "~Box Drawing",
    "~Typographic Symbols",
    "~Iconic Symbols",
    "~Math/Scientific",
    "Math/Sci. ~Extended",
    "~Greek",
    "~Hebrew",
    "~Cyrillic",
    "~Japanese",
    "~User-Defined",
];

/// The lines of the list: the sets, a line between, the Unicode blocks.
const LINES: usize = SETS.len() + 1 + BLOCKS.len();

/// The set a line of the list stands for (None: the line between).
fn line_set(k: usize) -> Option<u8> {
    match k.cmp(&SETS.len()) {
        std::cmp::Ordering::Less => Some(k as u8),
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some((k - 1) as u8),
    }
}

fn set_line(set: u8) -> usize {
    set as usize + usize::from(set as usize >= SETS.len())
}

/// Name and number of a set, `n` cells wide: `Greek               (8)`.
fn title(set: u8, n: usize) -> String {
    match block(set) {
        None => {
            let num = format!("({set})");
            format!("{:<w$}{num}", NAMES[set as usize].replace('~', ""), w = n.saturating_sub(num.len()))
        }
        Some(b) if b.name.chars().count() > n => b.name.chars().take(n.saturating_sub(1)).chain(['…']).collect(),
        Some(b) => format!("{:<n$}", b.name),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Number,
    Unicode,
    Set,
    Chars,
    Insert,
    Cancel,
    Help,
}

/// The way of Tab, as in 6.2 (the Unicode number after the Number).
const ORDER: [Place; 7] = [Place::Number, Place::Unicode, Place::Set, Place::Chars, Place::Insert, Place::Cancel, Place::Help];

/// Clicks: a place of the box, a line of the list (else a character).
const PLACE_HIT: usize = 200_000;
const LIST_HIT: usize = 100_000;

pub struct Chars62 {
    set: u8,
    idx: usize,
    /// The first row shown, and how many are (fewer on a small screen).
    top: usize,
    vis: usize,
    at: Place,
    /// What is typed in Number or Unicode (the focus there).
    field: Field,
    /// The list of sets open: the line with the bar.
    list: Option<usize>,
}

/// The box where it was left last, in Number: the keys of Compose work there.
pub fn screen() -> Box<dyn Screen> {
    at(Place::Number)
}

/// The box with the cursor on the character it was left at.
pub fn screen_in_table() -> Box<dyn Screen> {
    at(Place::Chars)
}

fn at(place: Place) -> Box<dyn Screen> {
    let (set, idx) = chargrid::last();
    let mut s = Chars62 { set, idx, top: 0, vis: ROWS, at: place, field: Field::new(""), list: None };
    // (left in the table of 5.1 where there is no character: the first one)
    if text_at(set, idx).is_none() {
        s.to_set(set);
    }
    s.go(place);
    s.show();
    Box::new(s)
}

/// The rows of the table a screen of `rows` lines has room for.
fn shown(rows: usize) -> usize {
    ROWS.min(rows.saturating_sub(10)).max(1)
}

impl Chars62 {
    /// The first place of the table (ASCII begins with its third line).
    fn base(&self) -> usize {
        if self.set == 0 { 32 } else { 0 }
    }

    fn len(&self) -> usize {
        chargrid::places(self.set)
    }

    /// Keep the row of the cursor among those shown.
    fn show(&mut self) {
        let row = self.idx.saturating_sub(self.base()) / ACROSS;
        self.top = self.top.clamp((row + 1).saturating_sub(self.vis), row);
    }

    fn to_set(&mut self, set: u8) {
        self.set = set;
        self.idx = (0..self.len()).find(|&i| text_at(set, i).is_some()).unwrap_or(0);
        self.top = 0;
        self.show();
    }

    /// `set,number` of the character under the cursor (nothing: the sets
    /// have no such character).
    fn number(&self) -> String {
        match block(self.set) {
            None => format!("{},{}", self.set, self.idx),
            Some(_) => {
                let c = text_at(self.set, self.idx).and_then(|s| s.chars().next());
                c.and_then(crate::wpchars::unicode_to_wp).map(|(s, n)| format!("{s},{n}")).unwrap_or_default()
            }
        }
    }

    fn unicode(&self) -> String {
        text_at(self.set, self.idx).and_then(|s| s.chars().next()).map(|c| format!("U,{:04X}", c as u32)).unwrap_or_default()
    }

    /// The focus to `place`; a field starts with what it shows, selected.
    fn go(&mut self, place: Place) {
        self.at = place;
        self.list = None;
        match place {
            Place::Number => self.field = Field::new(&self.number()),
            Place::Unicode => self.field = Field::new(&self.unicode()),
            _ => {}
        }
    }

    fn typing(&self) -> bool {
        matches!(self.at, Place::Number | Place::Unicode)
    }

    /// Something else than what the field showed was typed in it.
    fn typed(&self) -> Option<String> {
        (self.typing() && !self.field.fresh()).then(|| self.field.string())
    }

    /// The character typed as a number: the table goes to it.  None: no such one.
    fn find(&mut self, t: &str) -> Option<String> {
        let hex = if self.at == Place::Unicode { hex_number(t).or_else(|| hex_number(&format!("U+{}", t.trim()))) } else { hex_number(t) };
        // (a code first: `U,1E24` has a comma too)
        if let Some(c) = hex.and_then(insertable) {
            if let Some(set) = block_of(c as u32) {
                if let Some(i) = (c as u32).checked_sub(block(set)?.origin()) {
                    (self.set, self.idx) = (set, i as usize);
                    self.show();
                }
            }
            return Some(c.to_string());
        }
        let (s, n) = t.split_once(',')?;
        let (s, n) = (s.trim().parse::<u8>().ok()?, n.trim().parse::<u16>().ok()?);
        if s as usize >= SETS.len() || !chargrid::defined(s, n) {
            return None;
        }
        (self.set, self.idx) = (s, n as usize);
        self.show();
        text_at(s, n as usize)
    }

    fn close(&self) -> Outcome {
        chargrid::set_last(self.set, self.idx);
        Outcome::Close
    }

    /// Insert: what is typed in the field, else the character under the cursor.
    fn insert(&mut self, wp: &mut Wp) -> Outcome {
        let s = match self.typed() {
            Some(t) => self.find(&t),
            None => text_at(self.set, self.idx),
        };
        match s {
            Some(s) => {
                crate::menus::put_composed(wp, &s);
                self.close()
            }
            None => {
                wp.flash("No such character");
                self.go(self.at);
                Outcome::Keep
            }
        }
    }

    /// Tab (`fwd`) or Shift-Tab: a number typed in the field moves the table there.
    fn step(&mut self, fwd: bool) {
        if let Some(t) = self.typed() {
            self.find(&t);
        }
        let k = ORDER.iter().position(|&p| p == self.at).unwrap_or(0);
        self.go(ORDER[dlg::step(k, ORDER.len(), fwd)]);
    }

    /// The list of sets open: its keys, as in 6.2 (a letter takes its set
    /// at once; the Unicode blocks go by their first letters).
    fn list_key(&mut self, i: &Input, sel: usize) {
        let last = LINES - 1;
        let fwd = |k: usize| if line_set(k).is_none() { k + 1 } else { k };
        let back = |k: usize| if line_set(k).is_none() { k - 1 } else { k };
        let to = match i {
            Input::Func(Func::Up | Func::Left) => back(sel.saturating_sub(1)),
            Input::Func(Func::Down | Func::Right) => fwd((sel + 1).min(last)),
            Input::Func(Func::PgUp | Func::ScreenUp) => back(sel.saturating_sub(10)),
            Input::Func(Func::PgDn | Func::ScreenDown) => fwd((sel + 10).min(last)),
            Input::Func(Func::Home) => 0,
            Input::Func(Func::End) => last,
            // (the characters next, where Tab goes in 6.2)
            Input::Func(Func::Enter | Func::Tab) | Input::Char(' ') => return self.pick(sel),
            Input::Func(Func::MarRel | Func::Cancel | Func::Esc) => {
                self.list = None;
                return;
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                let blocks = SETS.len() + 1;
                if sel < blocks {
                    if let Some(k) = NAMES.iter().position(|n| dlg::mnemonic(n) == Some(lc)) {
                        return self.pick(k);
                    }
                }
                let n = BLOCKS.len();
                let from = sel.checked_sub(blocks).map_or(0, |k| k + 1);
                match (0..n).map(|d| (from + d) % n).find(|&k| BLOCKS[k].name.to_ascii_lowercase().starts_with(lc)) {
                    Some(k) => blocks + k,
                    None => sel,
                }
            }
            _ => sel,
        };
        self.list = Some(to);
    }

    fn pick(&mut self, line: usize) {
        if let Some(s) = line_set(line) {
            if s != self.set {
                self.to_set(s);
            }
            self.go(Place::Chars);
        }
    }

    fn chars_key(&mut self, i: &Input) {
        let (first, last) = (self.base(), self.len().saturating_sub(1).max(self.base()));
        let page = self.vis * ACROSS;
        let to = match i {
            Input::Func(Func::Left) => self.idx.saturating_sub(1),
            Input::Func(Func::Right) => self.idx + 1,
            Input::Func(Func::Up) if self.idx >= first + ACROSS => self.idx - ACROSS,
            Input::Func(Func::Down) if self.idx + ACROSS <= last => self.idx + ACROSS,
            Input::Func(Func::Home) => first,
            Input::Func(Func::End) => last,
            // (6.2: to the last place shown, then a page on; back to the first)
            Input::Func(Func::PgDn | Func::ScreenDown) => {
                let end = first + self.top * ACROSS + page - 1;
                if self.idx < end { end } else { end + page }
            }
            Input::Func(Func::PgUp | Func::ScreenUp) => {
                let start = first + self.top * ACROSS;
                if self.idx > start { start } else { start.saturating_sub(page) }
            }
            _ => self.idx,
        };
        self.idx = to.clamp(first, last);
        self.show();
    }
}

impl Screen for Chars62 {
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if let Some(k) = n.checked_sub(PLACE_HIT) {
            let Some(&p) = ORDER.get(k) else { return Outcome::Keep };
            return match p {
                Place::Insert => self.insert(wp),
                Place::Cancel => self.close(),
                _ => {
                    self.go(p);
                    match p {
                        Place::Set => self.list = Some(set_line(self.set)),
                        Place::Help => crate::help::open_ctx(wp, Func::Compose, "WordPerfect Characters".into()),
                        _ => {}
                    }
                    Outcome::Keep
                }
            };
        }
        if let Some(k) = n.checked_sub(LIST_HIT) {
            if k < LINES {
                self.pick(k);
            }
            return Outcome::Keep;
        }
        if n < self.len() {
            self.idx = n;
            self.go(Place::Chars);
            self.show();
            if double {
                return self.insert(wp);
            }
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.vis = shown(wp.rows);
        self.show();
        if let Some(sel) = self.list {
            if *i != Input::Func(Func::Exit) {
                self.list_key(i, sel);
                return Outcome::Keep;
            }
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return self.close(),
            Input::Func(Func::Tab) => {
                self.step(true);
                return Outcome::Keep;
            }
            Input::Func(Func::MarRel) => {
                self.step(false);
                return Outcome::Keep;
            }
            _ => {}
        }
        if self.typing() {
            match i {
                Input::Func(Func::Enter) => return self.insert(wp),
                Input::Func(Func::Down) => self.step(true),
                Input::Func(Func::Up) => self.step(false),
                Input::Char(c) => {
                    // (not a number: the two characters of Compose, or the start of a code)
                    let first = self.typed().filter(|t| self.at == Place::Number && t.chars().count() == 1).and_then(|t| t.chars().next());
                    if let Some(a) = first.filter(|a| !a.is_ascii_digit() && !starts_hex(*a, *c)) {
                        if let Some(ch) = crate::menus::compose_pair(a, *c) {
                            crate::menus::put_composed(wp, &ch.to_string());
                        }
                        return self.close();
                    }
                    self.field.key(i);
                }
                _ => {
                    self.field.key(i);
                }
            }
            return Outcome::Keep;
        }
        // the numbers and letters of the places
        if let Input::Char(c) = i {
            match c.to_ascii_lowercase() {
                '1' | 'n' => self.go(Place::Number),
                'u' => self.go(Place::Unicode),
                '2' | 's' => {
                    self.go(Place::Set);
                    self.list = Some(set_line(self.set));
                }
                '3' | 'c' => self.go(Place::Chars),
                'i' => return self.insert(wp),
                ' ' if self.at != Place::Chars => return self.input(wp, &Input::Func(Func::Enter)),
                _ => {}
            }
            return Outcome::Keep;
        }
        if *i == Input::Func(Func::Enter) {
            match self.at {
                Place::Set => self.list = Some(set_line(self.set)),
                Place::Cancel => return self.close(),
                Place::Help => crate::help::open_ctx(wp, Func::Compose, "WordPerfect Characters".into()),
                _ => return self.insert(wp),
            }
            return Outcome::Keep;
        }
        if self.at == Place::Chars {
            self.chars_key(i);
        } else if let Some(fwd) = dlg::focus_step(i) {
            self.step(fwd);
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let vis = shown(g.rows);
        let (w, h) = (41.min(g.cols), (vis + 10).min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "WordPerfect Characters");
        let hit = |p: Place| HitAction::Select(PLACE_HIT + ORDER.iter().position(|&o| o == p).unwrap_or(0));
        // (6.2 shows the numbers while the focus is on Set or a button)
        let numbers = self.list.is_none() && !self.typing() && self.at != Place::Chars;
        let (mn, val) = if numbers { (dlg::MN, dlg::MN) } else { (dlg::BOX, dlg::BOX) };
        let mut cursor = (x + 1, y + 1);
        // 1 Number, and beside it the Unicode number
        if numbers {
            g.text(x + 4, y + 2, "1.", dlg::MN);
        }
        g.text_mn(x + 7, y + 2, "~Number:", dlg::BOX, mn);
        for (p, fx, fw, v) in [(Place::Number, x + 15, 10, self.number()), (Place::Unicode, x + 26, 11, self.unicode())] {
            wp.hit(y + 2, if p == Place::Number { x + 1 } else { fx }, fx + fw, hit(p));
            if self.at != p {
                g.text(fx + 1, y + 2, &v, val);
                if numbers && p == Place::Unicode && v.is_empty() {
                    g.put(fx + 1, y + 2, 'U', dlg::MN);
                }
                continue;
            }
            dlg::inner(g, fx, y + 1, fw, 3, "");
            cursor = self.field.draw(g, fx + 1, y + 2, fw - 2);
            if self.field.fresh() {
                // (selected: what is typed replaces it)
                g.text(fx + 1, y + 2, &v.chars().take(fw - 3).collect::<String>(), dlg::SEL);
                cursor = (fx + 1, y + 2);
            }
        }
        // 2 Set
        if numbers {
            g.text(x + 4, y + 4, "2.", dlg::MN);
        }
        if self.at == Place::Set && self.list.is_none() {
            dlg::label(g, x + 7, y + 4, "~Set:", true);
            cursor = (x + 7, y + 4);
        } else {
            g.text_mn(x + 7, y + 4, "~Set:", dlg::BOX, mn);
        }
        g.text(x + 13, y + 4, &format!("[{} ↕]", title(self.set, 23)), val);
        wp.hit(y + 4, x + 1, (x + w).saturating_sub(1), hit(Place::Set));
        // 3 Characters: the table, its scroll bar
        let (gx, gy) = (x + 2, y + 6);
        dlg::group(g, gx, gy, 36, vis + 2, "");
        if numbers {
            g.text(gx + 2, gy, "3. ", dlg::MN);
        }
        g.text_mn(gx + 5, gy, "~Characters", dlg::BOX, mn);
        g.put(gx + 33, gy, '┬', dlg::BOX);
        g.put(gx + 33, gy + vis + 1, '┴', dlg::BOX);
        let (base, len) = (self.base(), self.len());
        let row = self.idx.saturating_sub(base) / ACROSS;
        let top = self.top.clamp((row + 1).saturating_sub(vis), row);
        let total = len.saturating_sub(base).div_ceil(ACROSS).max(1);
        for r in 0..vis {
            let cy = gy + 1 + r;
            g.put(gx + 33, cy, '│', dlg::BOX);
            // (the part of the bar the rows shown take, as 6.2 marks it)
            let (from, to) = (top * vis / total, ((top + vis) * vis).div_ceil(total));
            g.put(gx + 34, cy, if r == 0 { '↑' } else if r + 1 == vis { '↓' } else if (from..to).contains(&r) { '█' } else { '▒' }, dlg::BOX);
            for k in 0..ACROSS {
                let i = base + (top + r) * ACROSS + k;
                if i >= len {
                    break;
                }
                let (cx, on) = (gx + 1 + 2 * k, i == self.idx);
                let st = if on { dlg::SEL } else { dlg::BOX };
                let ch = text_at(self.set, i).and_then(|s| s.chars().next()).unwrap_or(' ');
                if block(self.set).is_some() && is_mark(ch as u32) {
                    // a combining mark on a dotted circle (the mark draws over the cell before it)
                    g.put(cx, cy, '◌', st);
                    g.put(cx + 1, cy, ch, dlg::BOX);
                } else {
                    g.put(cx, cy, ch, st);
                }
                wp.hit(cy, cx, cx + 2, HitAction::Select(i));
                if on && self.at == Place::Chars {
                    cursor = (cx, cy);
                }
            }
        }
        let by = (y + h).saturating_sub(2);
        for (p, bx, l) in [(Place::Help, x + 2, "Help"), (Place::Insert, x + 20, "~Insert"), (Place::Cancel, x + 30, "Cancel")] {
            dlg::button_hit(wp, g, bx, by, l, self.at == p, Some(hit(p)));
            if self.at == p {
                cursor = (bx + 1, by);
            }
        }
        // the list of sets, over the box from the line above Set down
        if let Some(sel) = self.list {
            let (lx, ly, lw) = (x + 12, y + 3, 33.min(g.cols.saturating_sub(x + 12)));
            let n = g.rows.saturating_sub(ly + 3).clamp(1, LINES);
            let first = (sel + 1).saturating_sub(n);
            dlg::inner(g, lx, ly, lw, n + 2, "");
            for r in 0..n {
                let (k, row) = (first + r, ly + 1 + r);
                match line_set(k) {
                    None => {
                        g.text(lx + 1, row, &format!("{:─^1$}", " Unicode ", lw.saturating_sub(2)), dlg::BOX);
                    }
                    Some(s) => {
                        let st = if k == sel { dlg::SEL } else { dlg::BOX };
                        let mark = if s == self.set { '*' } else { ' ' };
                        g.text(lx + 1, row, &format!("{mark}{} ", title(s, lw.saturating_sub(4))), st);
                        // (the letter that takes a set)
                        if let Some(p) = NAMES.get(s as usize).and_then(|n| n.find('~')).filter(|_| k != sel) {
                            let c = NAMES[s as usize].as_bytes()[p + 1] as char;
                            g.put(lx + 2 + p, row, c, dlg::MN);
                        }
                        wp.hit(row, lx + 1, lx + lw - 1, HitAction::Select(LIST_HIT + k));
                    }
                }
            }
            if lw > 0 {
                if first > 0 {
                    g.put(lx + lw - 1, ly + 1, '↑', dlg::BOX);
                }
                if first + n < LINES {
                    g.put(lx + lw - 1, ly + n, '↓', dlg::BOX);
                }
            }
            cursor = (lx + 2, ly + 1 + sel - first);
        }
        g.cursor = Some(cursor);
    }
}
