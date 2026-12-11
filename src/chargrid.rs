//! The character sets as a table to pick from (6.x: Ctrl-W): 1 Set, 2
//! Number, 3 Characters; Enter inserts the character under the cursor.
//! In the 6.2 interface Compose (Ctrl-2, Ctrl-V, Ctrl-W) opens it with the
//! cursor in Number, where two characters or `set,number` still compose;
//! in the 5.1 interface the Compose key pressed again at `Key =` opens it.
//! After the WordPerfect sets the list goes on with Unicode blocks (not in
//! 6.2), and Number takes `U+1E62`, `u1e62` or `x1E62` as well.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::Cell;

pub const SETS: [&str; 13] = ["ASCII", "Multinational 1", "Multinational 2", "Box Drawing", "Typographic Symbols", "Iconic Symbols", "Math/Scientific", "Math/Scientific Ext.", "Greek", "Hebrew", "Cyrillic", "Japanese", "User-Defined"];

/// A Unicode block: name, first and last code point, and the ranges
/// assigned in it (empty: all of it).
pub struct Block {
    pub name: &'static str,
    pub first: u32,
    pub last: u32,
    assigned: &'static [(u32, u32)],
}

const fn b(name: &'static str, first: u32, last: u32, assigned: &'static [(u32, u32)]) -> Block {
    Block { name, first, last, assigned }
}

/// The blocks of the list: those a writer of European, Middle Eastern
/// and Japanese text and of symbols needs (Unicode 15).
pub const BLOCKS: [Block; 31] = [
    b("Basic Latin", 0x0000, 0x007F, &[(0x20, 0x7E)]),
    b("Latin-1 Supplement", 0x0080, 0x00FF, &[(0xA0, 0xFF)]),
    b("Latin Extended-A", 0x0100, 0x017F, &[]),
    b("Latin Extended-B", 0x0180, 0x024F, &[]),
    b("IPA Extensions", 0x0250, 0x02AF, &[]),
    b("Spacing Modifier Letters", 0x02B0, 0x02FF, &[]),
    b("Combining Diacritical Marks", 0x0300, 0x036F, &[]),
    b("Greek and Coptic", 0x0370, 0x03FF, &[(0x370, 0x377), (0x37A, 0x37F), (0x384, 0x38A), (0x38C, 0x38C), (0x38E, 0x3A1), (0x3A3, 0x3FF)]),
    b("Cyrillic", 0x0400, 0x04FF, &[]),
    b("Armenian", 0x0530, 0x058F, &[(0x531, 0x556), (0x559, 0x58A), (0x58D, 0x58F)]),
    b("Hebrew", 0x0590, 0x05FF, &[(0x591, 0x5C7), (0x5D0, 0x5EA), (0x5EF, 0x5F4)]),
    b("Arabic", 0x0600, 0x06FF, &[]),
    b("Latin Extended Additional", 0x1E00, 0x1EFF, &[]),
    b(
        "Greek Extended",
        0x1F00,
        0x1FFF,
        &[(0x1F00, 0x1F15), (0x1F18, 0x1F1D), (0x1F20, 0x1F45), (0x1F48, 0x1F4D), (0x1F50, 0x1F57), (0x1F59, 0x1F59), (0x1F5B, 0x1F5B), (0x1F5D, 0x1F5D), (0x1F5F, 0x1F7D), (0x1F80, 0x1FB4), (0x1FB6, 0x1FC4), (0x1FC6, 0x1FD3), (0x1FD6, 0x1FDB), (0x1FDD, 0x1FEF), (0x1FF2, 0x1FF4), (0x1FF6, 0x1FFE)],
    ),
    b("General Punctuation", 0x2000, 0x206F, &[(0x2000, 0x2064), (0x2066, 0x206F)]),
    b("Superscripts and Subscripts", 0x2070, 0x209F, &[(0x2070, 0x2071), (0x2074, 0x208E), (0x2090, 0x209C)]),
    b("Currency Symbols", 0x20A0, 0x20CF, &[(0x20A0, 0x20C0)]),
    b("Letterlike Symbols", 0x2100, 0x214F, &[]),
    b("Number Forms", 0x2150, 0x218F, &[(0x2150, 0x218B)]),
    b("Arrows", 0x2190, 0x21FF, &[]),
    b("Mathematical Operators", 0x2200, 0x22FF, &[]),
    b("Miscellaneous Technical", 0x2300, 0x23FF, &[]),
    b("Box Drawing", 0x2500, 0x257F, &[]),
    b("Block Elements", 0x2580, 0x259F, &[]),
    b("Geometric Shapes", 0x25A0, 0x25FF, &[]),
    b("Miscellaneous Symbols", 0x2600, 0x26FF, &[]),
    b("Dingbats", 0x2700, 0x27BF, &[]),
    b("CJK Symbols and Punctuation", 0x3000, 0x303F, &[]),
    b("Hiragana", 0x3040, 0x309F, &[(0x3041, 0x3096), (0x3099, 0x309F)]),
    b("Katakana", 0x30A0, 0x30FF, &[]),
    b("Alphabetic Presentation Forms", 0xFB00, 0xFB4F, &[(0xFB00, 0xFB06), (0xFB13, 0xFB17), (0xFB1D, 0xFB36), (0xFB38, 0xFB3C), (0xFB3E, 0xFB3E), (0xFB40, 0xFB41), (0xFB43, 0xFB44), (0xFB46, 0xFB4F)]),
];

/// Sets in the list: the WordPerfect sets, then the Unicode blocks.
const ALL: usize = SETS.len() + BLOCKS.len();
/// The line between the two groups of the list.
const DIVIDER: &str = "— Unicode —";

impl Block {
    fn has(&self, u: u32) -> bool {
        (self.first..=self.last).contains(&u) && (self.assigned.is_empty() || self.assigned.iter().any(|r| (r.0..=r.1).contains(&u)))
    }

    /// The first code point of the table: rows before the first assigned one are left out.
    fn origin(&self) -> u32 {
        let first = self.assigned.first().map_or(self.first, |r| r.0);
        self.first + (first - self.first) / ACROSS as u32 * ACROSS as u32
    }
}

/// The block of the list (as a set number) that holds `u`.
fn block_of(u: u32) -> Option<u8> {
    BLOCKS.iter().position(|b| (b.first..=b.last).contains(&u)).map(|k| (SETS.len() + k) as u8)
}

/// Characters in a row of the table.
const ACROSS: usize = 32;

/// Is `set,idx` a character the sets define?
pub fn defined(set: u8, idx: u16) -> bool {
    if set == 0 {
        return (0x21..0x7F).contains(&idx);
    }
    crate::wpchars::wp_to_string(set, idx).chars().next().is_some_and(|c| !('\u{E000}'..'\u{F900}').contains(&c))
}

/// How many places the table of a set has (up to its last character).
pub fn set_len(set: u8) -> usize {
    (0..256u16).rev().find(|&i| defined(set, i)).map_or(0, |i| i as usize + 1)
}

/// `U+1E62`, `U,1E62` (with a comma, as `set,number`), `u1e62` or
/// `x1E62` (two to six hexadecimal digits): the number.
pub fn hex_number(s: &str) -> Option<u32> {
    let s = s.trim();
    let h = ["U+", "u+", "U,", "u,"].iter().find_map(|p| s.strip_prefix(p)).or_else(|| s.strip_prefix(['u', 'U', 'x', 'X']))?;
    if !(2..=6).contains(&h.len()) || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(h, 16).ok()
}

/// The character of code point `u`, unless it is none to put in a text:
/// a surrogate, a non-character, a control character or a line or
/// paragraph separator.
pub fn insertable(u: u32) -> Option<char> {
    let c = char::from_u32(u)?;
    let nonchar = (0xFDD0..=0xFDEF).contains(&u) || u & 0xFFFE == 0xFFFE;
    (!nonchar && !c.is_control() && !matches!(u, 0x2028 | 0x2029)).then_some(c)
}

/// Can `a` and then `b` begin a code typed at Compose (`U+`, `U,`, `u1`,
/// `x4` …)?  A digraph of the two comes first.
pub fn starts_hex(a: char, b: char) -> bool {
    crate::menus::compose_pair(a, b).is_none() && matches!(a, 'u' | 'U' | 'x' | 'X') && (b.is_ascii_hexdigit() || (matches!(b, '+' | ',') && matches!(a, 'u' | 'U')))
}

/// A combining mark (shown on a dotted circle).
pub fn is_mark(u: u32) -> bool {
    matches!(u, 0x300..=0x36F | 0x483..=0x489 | 0x591..=0x5BD | 0x5BF | 0x5C1..=0x5C2 | 0x5C4..=0x5C5 | 0x5C7 | 0x610..=0x61A | 0x64B..=0x65F | 0x670 | 0x6D6..=0x6DC | 0x6DF..=0x6E4 | 0x6E7..=0x6E8 | 0x6EA..=0x6ED | 0x20D0..=0x20FF | 0x302A..=0x302F | 0x3099..=0x309A | 0xFB1E)
}

fn set_name(set: u8) -> &'static str {
    match (set as usize).checked_sub(SETS.len()) {
        None => SETS[set as usize],
        Some(k) => BLOCKS[k].name,
    }
}

fn block(set: u8) -> Option<&'static Block> {
    (set as usize).checked_sub(SETS.len()).and_then(|k| BLOCKS.get(k))
}

/// What place `idx` of the table of `set` inserts (None: nothing).
fn text_at(set: u8, idx: usize) -> Option<String> {
    match block(set) {
        None => defined(set, idx as u16).then(|| crate::wpchars::wp_to_string(set, idx as u16)),
        Some(b) => {
            let u = b.origin() + idx as u32;
            if b.has(u) { insertable(u).map(String::from) } else { None }
        }
    }
}

thread_local! {
    /// Where the table was left last (set, place): it opens there again.
    static LAST: Cell<(u8, usize)> = const { Cell::new((1, 23)) };
}

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Set,
    Number,
    Chars,
}

pub struct CharGrid {
    set: u8,
    idx: usize,
    focus: Focus,
    /// what is typed in Number (None: it shows where the cursor is)
    typed: Option<String>,
    /// (6.2) the button with the focus: 0 Insert, 1 Close
    btn: Option<u8>,
}

pub fn screen() -> Box<dyn Screen> {
    // (the 6.2 box starts in Number, so that the keys of Compose work)
    let (set, idx) = LAST.with(|l| l.get());
    Box::new(CharGrid { set, idx, focus: if dlg::on() { Focus::Number } else { Focus::Chars }, typed: None, btn: None })
}

/// The hint of the 5.1 prompt `Key =` (none with the extras hidden).
pub fn hint() -> &'static str {
    if dlg::extras() { "(Ctrl-V again: table of characters)" } else { "" }
}

/// Put `s` in the document.
fn put(wp: &mut Wp, s: &str) {
    crate::menus::put_composed(wp, s);
}

impl CharGrid {
    fn len(&self) -> usize {
        match block(self.set) {
            None => set_len(self.set).max(1),
            Some(b) => (b.last - b.origin() + 1) as usize,
        }
    }

    fn to_set(&mut self, set: i32) {
        self.set = set.rem_euclid(ALL as i32) as u8;
        self.idx = (0..self.len()).find(|&i| text_at(self.set, i).is_some()).unwrap_or(0);
    }

    /// Enter in Number: `set,number` or a code goes there and is
    /// inserted; two characters compose.
    fn number(&mut self, wp: &mut Wp) -> Outcome {
        let Some(t) = self.typed.take() else { return self.done(wp) };
        // (a code first: `U,1E24` has a comma too)
        let code = hex_number(&t).and_then(insertable);
        if let Some(c) = code {
            if let Some(set) = block_of(c as u32) {
                self.set = set;
                self.idx = (c as u32 - block(set).unwrap().origin()) as usize;
            }
            put(wp, &c.to_string());
            return self.close();
        }
        if let Some((s, n)) = t.split_once(',') {
            if let (Ok(s), Ok(n)) = (s.trim().parse::<u8>(), n.trim().parse::<u16>()) {
                if (s as usize) < SETS.len() && defined(s, n) {
                    self.set = s;
                    self.idx = n as usize;
                    return self.done(wp);
                }
            }
        }
        wp.flash("No such character");
        Outcome::Keep
    }

    fn done(&mut self, wp: &mut Wp) -> Outcome {
        match text_at(self.set, self.idx) {
            Some(s) => {
                put(wp, &s);
                self.close()
            }
            None => Outcome::Keep,
        }
    }

    fn close(&self) -> Outcome {
        LAST.with(|l| l.set((self.set, self.idx)));
        Outcome::Close
    }

    /// The code of the place under the cursor (`U,1E62`).
    fn code(&self) -> String {
        text_at(self.set, self.idx).map(|s| s.chars().map(|c| format!("U,{:04X}", c as u32)).collect::<Vec<_>>().join(" ")).unwrap_or_default()
    }

    /// The Set list as lines: the WordPerfect sets, the divider, the blocks
    /// (None: the divider).
    fn list_line(k: usize) -> Option<u8> {
        match k.cmp(&SETS.len()) {
            std::cmp::Ordering::Less => Some(k as u8),
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some((k - 1) as u8),
        }
    }
}

/// Clicks on the list of sets: `LIST + set`.
const LIST: usize = 100_000;
/// A click on Insert (6.2): Enter where the focus is, never Close.
const INSERT_HIT: usize = LIST - 1;

impl Screen for CharGrid {
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.btn = None;
        if n == INSERT_HIT {
            // (as Enter was before the buttons had the focus)
            return self.input(wp, &Input::Func(Func::Enter));
        }
        if n >= LIST {
            if n - LIST < ALL {
                self.to_set((n - LIST) as i32);
                self.focus = if double { Focus::Chars } else { Focus::Set };
            }
            return Outcome::Keep;
        }
        if n < self.len() {
            self.idx = n;
            self.focus = Focus::Chars;
            self.typed = None;
            if double {
                return self.done(wp);
            }
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Input::Func(Func::Cancel | Func::Esc | Func::Exit) = i {
            return self.close();
        }
        // 6.2: Tab goes Set, Number, Characters, Insert, Close and round;
        // on the buttons the arrows move too, Enter or Space presses one
        if dlg::on() {
            if let Some(b) = self.btn {
                if let Some(fwd) = dlg::focus_step(i) {
                    match (b, fwd) {
                        (0, true) => self.btn = Some(1),
                        (1, false) => self.btn = Some(0),
                        (_, true) => {
                            self.btn = None;
                            self.focus = Focus::Set;
                        }
                        _ => self.btn = None,
                    }
                    return Outcome::Keep;
                }
                if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                    return if b == 0 { self.done(wp) } else { self.close() };
                }
                // (any other key: the characters again)
                self.btn = None;
            } else {
                match (self.focus, i) {
                    (Focus::Chars, Input::Func(Func::Tab)) | (Focus::Set, Input::Func(Func::MarRel)) => {
                        self.btn = Some(if self.focus == Focus::Chars { 0 } else { 1 });
                        self.focus = Focus::Chars;
                        return Outcome::Keep;
                    }
                    (Focus::Set, Input::Func(Func::Tab)) => {
                        self.focus = Focus::Number;
                        return Outcome::Keep;
                    }
                    _ => {}
                }
            }
        }
        match self.focus {
            Focus::Number => match i {
                Input::Char(c) => {
                    let t = self.typed.get_or_insert_with(String::new);
                    // (not a number: the two characters of Compose, or the start of a code)
                    if let Some(a) = t.chars().next().filter(|a| !a.is_ascii_digit() && t.chars().count() == 1 && !starts_hex(*a, *c)) {
                        if let Some(ch) = crate::menus::compose_pair(a, *c) {
                            put(wp, &ch.to_string());
                        }
                        return self.close();
                    }
                    t.push(*c);
                }
                Input::Func(Func::Backspace) => {
                    if let Some(t) = &mut self.typed {
                        t.pop();
                    }
                }
                Input::Func(Func::Enter) => return self.number(wp),
                Input::Func(Func::Tab | Func::Down) => {
                    self.typed = None;
                    self.focus = Focus::Chars;
                }
                Input::Func(Func::Up | Func::MarRel) => {
                    self.typed = None;
                    self.focus = Focus::Set;
                }
                _ => {}
            },
            Focus::Set => match i {
                Input::Func(Func::Up) => self.to_set(self.set as i32 - 1),
                Input::Func(Func::Down) => self.to_set(self.set as i32 + 1),
                Input::Func(Func::PgUp | Func::ScreenUp) => self.to_set((self.set as i32 - 10).max(0)),
                Input::Func(Func::PgDn | Func::ScreenDown) => self.to_set((self.set as i32 + 10).min(ALL as i32 - 1)),
                Input::Func(Func::Home) => self.to_set(0),
                Input::Func(Func::End) => self.to_set(ALL as i32 - 1),
                Input::Func(Func::Enter | Func::Tab) => self.focus = Focus::Chars,
                Input::Func(Func::MarRel) => self.focus = Focus::Number,
                Input::Char(c) => {
                    // (a letter: the next set that begins with it)
                    if let Some(k) = (1..=ALL).map(|d| (self.set as usize + d) % ALL).find(|&k| set_name(k as u8).to_lowercase().starts_with(c.to_ascii_lowercase())) {
                        self.to_set(k as i32);
                    }
                }
                _ => {}
            },
            Focus::Chars => {
                let (n, at) = (self.len(), self.idx);
                match i {
                    Input::Func(Func::Left) => self.idx = at.saturating_sub(1),
                    Input::Func(Func::Right) => self.idx = (at + 1).min(n - 1),
                    Input::Func(Func::Up) if at >= ACROSS => self.idx = at - ACROSS,
                    Input::Func(Func::Down) if at + ACROSS < n => self.idx = at + ACROSS,
                    Input::Func(Func::Home) => self.idx = 0,
                    Input::Func(Func::End) => self.idx = n - 1,
                    Input::Func(Func::PgUp | Func::ScreenUp) => self.to_set(self.set as i32 - 1),
                    Input::Func(Func::PgDn | Func::ScreenDown) => self.to_set(self.set as i32 + 1),
                    Input::Func(Func::Enter) | Input::Char('i' | 'I') => return self.done(wp),
                    Input::Func(Func::Tab) => self.focus = Focus::Set,
                    Input::Func(Func::MarRel) => self.focus = Focus::Number,
                    Input::Char('1' | 's' | 'S') => self.focus = Focus::Set,
                    Input::Char('2' | 'n' | 'N') => self.focus = Focus::Number,
                    Input::Char('3' | 'c' | 'C') => {}
                    _ => {}
                }
            }
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = dlg::on();
        let rows = self.len().div_ceil(ACROSS);
        let (w, h) = ((2 * ACROSS + 6).min(g.cols), (rows + 8).max(12).min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        let (st, hi, sel) = if boxed { (dlg::BOX, dlg::MN, dlg::SEL) } else { (wp.theme.normal, wp.theme.bold, wp.theme.normal.reverse()) };
        if boxed {
            dlg::frame(g, x, y, w, h, "WordPerfect Characters");
        } else {
            for r in y..y + h {
                g.fill_row(r, x, x + w, ' ', st);
            }
            g.frame(x, y, x + w - 1, y + h - 1, st, true);
            g.text(x + 3, y, " Characters ", hi);
        }
        let label = |g: &mut Grid, cx: usize, key: char, l: &str| {
            let c = g.text(cx, y + 2, &format!("{key}"), hi);
            let e = g.text_mn(c + 1, y + 2, l, st, hi);
            wp.hit(y + 2, cx, e, HitAction::Input(Input::Char(key)));
            e + 1
        };
        let sc = label(g, x + 3, '1', "~Set");
        let name = match block(self.set) {
            None => format!(" {:>2} {:<29}", self.set, SETS[self.set as usize]),
            Some(b) => format!("    {:<29}", b.name),
        };
        let e = g.text(sc, y + 2, &name, if self.focus == Focus::Set { sel } else { st });
        g.text(e, y + 2, "↕", st);
        let c = label(g, x + 45, '2', "~Number");
        let num = self.typed.clone().unwrap_or_else(|| match block(self.set) {
            None => format!("{},{}", self.set, self.idx),
            Some(b) => format!("U,{:04X}", b.origin() + self.idx as u32),
        });
        let ne = g.text(c, y + 2, &format!("{num:<9}"), if boxed { dlg::BTN } else { sel });
        g.text_mn(x + 3, y + 3, "3 ~Characters", st, hi);
        g.text(x + 3, y + 3, "3", hi);
        let mut cursor = (ne, y + 2);
        // (more rows than the box has: the cursor's row stays in view)
        let vis = h.saturating_sub(6).max(1);
        let top = (self.idx / ACROSS).saturating_sub(vis - 1);
        let origin = block(self.set).map(|b| b.origin());
        for i in top * ACROSS..self.len() {
            let (cx, cy) = (x + 3 + 2 * (i % ACROSS), y + 4 + i / ACROSS - top);
            if cy >= y + h - 2 {
                break;
            }
            let ch = text_at(self.set, i).and_then(|s| s.chars().next()).unwrap_or(' ');
            let on = i == self.idx;
            if origin.is_some() && is_mark(ch as u32) {
                // a combining mark on a dotted circle (the mark draws over the cell before it)
                g.put(cx, cy, '◌', if on { sel } else { st });
                g.put(cx + 1, cy, ch, st);
            } else {
                g.put(cx, cy, ch, if on { sel } else { st });
            }
            wp.hit(cy, cx, cx + 2, HitAction::Select(i));
            if on && self.focus == Focus::Chars {
                cursor = (cx, cy);
            }
        }
        let by = y + h - 2;
        let code = self.code();
        if boxed {
            g.text(x + 3, by, &code, st);
            let b = dlg::button_hit(wp, g, x + w - 22, by, "Insert", self.btn == Some(0), Some(HitAction::Select(INSERT_HIT)));
            dlg::button(wp, g, b + 2, by, "Close", self.btn == Some(1), Input::Func(Func::Cancel));
            if let Some(k) = self.btn {
                cursor = (if k == 0 { x + w - 21 } else { b + 3 }, by);
            }
        } else {
            g.text(x + 3, by, "Enter Insert; PgUp/PgDn Set; Cancel leaves", st);
            g.text(x + w - 3 - code.chars().count(), by, &code, st);
        }
        // the list of sets drops down while it has the cursor
        if self.focus == Focus::Set {
            let (lx, ly, lw) = (sc, y + 3, 36);
            let lh = (y + h).saturating_sub(ly + 1).min(ALL + 1);
            let at = self.set as usize + usize::from(self.set as usize >= SETS.len());
            let first = at.saturating_sub(lh / 2).min(ALL + 1 - lh);
            for r in 0..lh {
                let k = first + r;
                let row = ly + r;
                g.fill_row(row, lx, lx + lw, ' ', st);
                match Self::list_line(k) {
                    None => {
                        let d = (lw - DIVIDER.chars().count()) / 2;
                        g.fill_row(row, lx + 1, lx + lw - 1, '─', st);
                        g.text(lx + d, row, &format!(" {DIVIDER} "), hi);
                    }
                    Some(s) => {
                        let t = if (s as usize) < SETS.len() { format!(" {s:>2} {}", SETS[s as usize]) } else { format!("    {}", set_name(s)) };
                        g.text(lx, row, &format!("{t:<lw$}"), if s == self.set { sel } else { st });
                        wp.hit(row, lx, lx + lw, HitAction::Select(LIST + s as usize));
                    }
                }
            }
        }
        g.cursor = Some(match self.focus {
            Focus::Set => (sc + 1, y + 2),
            Focus::Number => (c + num.chars().count().min(9), y + 2),
            Focus::Chars => cursor,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn start(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let wp = Wp::new(80, 25);
        dlg::set(boxes);
        dlg::set_extras(true);
        LAST.with(|l| l.set((1, 23)));
        wp
    }

    fn text(wp: &Wp) -> String {
        wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len())
    }

    fn f(wp: &mut Wp, k: Func) {
        wp.input(Input::Func(k));
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    #[test]
    fn the_sets_have_their_characters() {
        assert!(defined(1, 31) && defined(8, 0) && !defined(1, 255) && !defined(0, 5));
        assert!(set_len(1) > 200 && set_len(10) > 100 && set_len(0) == 127);
    }

    #[test]
    fn the_blocks_are_in_order_and_hold_what_unicode_assigns() {
        for w in BLOCKS.windows(2) {
            assert!(w[0].last < w[1].first, "{}", w[1].name);
        }
        for b in &BLOCKS {
            assert!(b.first % 16 == 0 && b.last % 16 == 15 && b.assigned.iter().all(|r| r.0 <= r.1 && b.first <= r.0 && r.1 <= b.last), "{}", b.name);
            assert!(b.name.chars().count() <= 29);
        }
        let s = |u: u32| text_at(block_of(u).unwrap(), u.wrapping_sub(block(block_of(u).unwrap()).unwrap().origin()) as usize);
        assert_eq!(s(0x1E62).as_deref(), Some("Ṣ"));
        assert_eq!(s(0x1E6E).as_deref(), Some("Ṯ"));
        // unassigned, controls, the separators: nothing
        for u in [0x378, 0x38B, 0x3A2, 0x5C8, 0x1F16, 0x2065, 0x2072, 0x20C1, 0x3040, 0xFB07, 0x85, 0x2028] {
            assert_eq!(s(u), None, "{u:X}");
        }
        // Basic Latin starts at the space row, Latin-1 at the no-break space
        assert_eq!((BLOCKS[0].origin(), BLOCKS[1].origin()), (0x20, 0xA0));
    }

    #[test]
    fn codes_typed_in_hexadecimal() {
        for (t, u) in [("U+1E62", 0x1E62), ("u1e62", 0x1E62), ("x1E62", 0x1E62), ("u+e9", 0xE9), ("U+1F600", 0x1F600), ("x10FFFF", 0x10FFFF), ("U,1E24", 0x1E24), ("u,1e24", 0x1E24), (" U,00E9 ", 0xE9)] {
            assert_eq!(hex_number(t), Some(u), "{t}");
        }
        for t in ["U+", "U,", "u1", "x1234567", "1E62", "u+12g4", "y1E62", "U+-12", "x,1E24", "U,+1E24", "1,23"] {
            assert_eq!(hex_number(t), None, "{t}");
        }
        assert_eq!(insertable(0x1E62), Some('Ṣ'));
        for u in [0xD800, 0xDFFF, 0xFDD0, 0xFFFE, 0x1FFFF, 0x10FFFF, 0x7, 0x9F, 0x2029, 0x110000] {
            assert_eq!(insertable(u), None, "{u:X}");
        }
        // no digraph begins a code
        assert!(starts_hex('u', '1') && starts_hex('U', '+') && starts_hex('x', 'E') && !starts_hex('x', '*') && !starts_hex('a', '1') && !starts_hex('x', '+'));
        assert!(starts_hex('U', ',') && starts_hex('u', ',') && !starts_hex('x', ',') && !starts_hex('c', ','));
    }

    #[test]
    fn compose_takes_a_code_and_every_digraph_still_composes() {
        let mut wp = start(false);
        // every pair of the table, in either order, as before
        let printable: Vec<char> = (' '..='~').collect();
        let mut want = String::new();
        for &a in &printable {
            if a.is_ascii_digit() {
                continue;
            }
            for &b in &printable {
                let Some(ch) = crate::menus::compose_pair(a, b) else { continue };
                f(&mut wp, Func::Compose);
                keys(&mut wp, &format!("{a}{b}"));
                assert!(!wp.has_screens(), "{a}{b}");
                want.push(ch);
                assert_eq!(text(&wp), want, "{a}{b}");
            }
        }
        assert!(want.chars().count() > 150);
        // the codes
        for (t, ch) in [("U+1E62", 'Ṣ'), ("u1e6e", 'Ṯ'), ("x1E62", 'Ṣ'), ("X00e9", 'é'), ("U+1F600", '😀'), ("U,1E24", 'Ḥ'), ("u,1e25", 'ḥ')] {
            f(&mut wp, Func::Compose);
            keys(&mut wp, t);
            assert!(screen(&wp).contains(&format!("Key = {t}")), "{}", screen(&wp));
            f(&mut wp, Func::Enter);
            want.push(ch);
            assert_eq!(text(&wp), want, "{t}");
        }
        // what is no character: an error, nothing inserted
        for t in ["U+D800", "uFFFE", "x0007", "U+12G", "u+"] {
            f(&mut wp, Func::Compose);
            keys(&mut wp, t);
            f(&mut wp, Func::Enter);
            assert_eq!((text(&wp), wp.message.as_deref()), (want.clone(), Some("ERROR: Invalid entry")), "{t}");
        }
        // set,number as before
        f(&mut wp, Func::Compose);
        keys(&mut wp, "1,31");
        f(&mut wp, Func::Enter);
        want.push('ä');
        assert_eq!(text(&wp), want);
    }

    #[test]
    fn compose_works_in_search_and_replace() {
        // (issue #7: a character made with Compose goes into the prompt, not the document)
        let mut wp = start(false);
        keys(&mut wp, "aé b");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        // Search: Compose e' in the prompt
        f(&mut wp, Func::SearchFwd);
        f(&mut wp, Func::Compose);
        keys(&mut wp, "e'");
        assert!(screen(&wp).contains("-> Srch: é"), "{}", screen(&wp));
        f(&mut wp, Func::SearchFwd);
        assert_eq!((text(&wp), wp.ed_ref().cursor), ("aé b".to_string(), 2));
        // Replace: é with Ṣ typed as a code, and the table of characters
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Replace);
        keys(&mut wp, "n");
        f(&mut wp, Func::Compose);
        keys(&mut wp, "1,41");
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("-> Srch: é"), "{}", screen(&wp));
        f(&mut wp, Func::SearchFwd);
        f(&mut wp, Func::Compose);
        keys(&mut wp, "U+1E62");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "x");
        f(&mut wp, Func::Compose);
        f(&mut wp, Func::Compose);
        for _ in 0..8 {
            f(&mut wp, Func::Right);
        }
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::SearchFwd);
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "aṢxä b");
    }

    #[test]
    fn compose_works_in_the_search_box_of_6_2() {
        let mut wp = start(true);
        keys(&mut wp, "aṢb");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Replace);
        f(&mut wp, Func::Compose);
        keys(&mut wp, "U+1E62");
        f(&mut wp, Func::Enter);
        assert!(wp.has_screens(), "the box stays open");
        f(&mut wp, Func::SearchFwd);
        f(&mut wp, Func::Compose);
        keys(&mut wp, "o\"");
        f(&mut wp, Func::SearchFwd);
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "aöb");
    }

    /// A code with a comma (`U,1E24`) as well as with a plus, in the box
    /// of 6.2 as at the Compose prompt of 5.1.
    #[test]
    fn a_code_with_a_comma_in_the_box_of_6_2() {
        let mut wp = start(true);
        for t in ["U,1E24", "u,1e25", "U+1E24"] {
            f(&mut wp, Func::Compose);
            keys(&mut wp, t);
            f(&mut wp, Func::Enter);
        }
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "ḤḥḤ");
    }

    #[test]
    fn compose_twice_opens_the_table_in_the_5_1_interface() {
        let mut wp = start(false);
        f(&mut wp, Func::Compose);
        assert!(screen(&wp).contains("Key = ") && screen(&wp).contains("table of characters"));
        f(&mut wp, Func::Compose);
        let s = screen(&wp);
        assert!(s.contains("Characters") && s.contains("Multinational 1") && s.contains("1,23"), "{s}");
        // Right eight times: 1,31 is the a with two dots
        for _ in 0..8 {
            f(&mut wp, Func::Right);
        }
        assert!(screen(&wp).contains("1,31") && screen(&wp).contains("U,00E4"));
        f(&mut wp, Func::Enter);
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "ä");
        // PgDn: the next set; Down a row
        f(&mut wp, Func::Compose);
        f(&mut wp, Func::Compose);
        assert!(screen(&wp).contains("1,31"), "where it was left");
        for _ in 0..7 {
            f(&mut wp, Func::PgDn);
        }
        assert!(screen(&wp).contains("Greek"));
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp), format!("ä{}", crate::wpchars::wp_to_unicode(8, 0).unwrap()));
    }

    #[test]
    fn the_unicode_blocks_follow_the_sets() {
        let mut wp = start(false);
        f(&mut wp, Func::Compose);
        f(&mut wp, Func::Compose);
        // 1: the list drops down, the divider between the groups
        keys(&mut wp, "1");
        for _ in 0..11 {
            f(&mut wp, Func::Down);
        }
        let s = screen(&wp);
        assert!(s.contains("12 User-Defined") && s.contains("— Unicode —") && s.contains("Basic Latin"), "{s}");
        // L: Latin-1 Supplement, Latin Extended-A, -B, Latin Extended Additional
        keys(&mut wp, "llll");
        assert!(screen(&wp).contains("Latin Extended Additional"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        // 1E00 is the first: three rows down and two places right is 1E62
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Down);
        for _ in 0..2 {
            f(&mut wp, Func::Right);
        }
        let s = screen(&wp);
        assert!(s.contains("U,1E62") && s.contains('Ṣ'), "{s}");
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp), "Ṣ");
        // the block is remembered; Number takes a code and goes to its block
        f(&mut wp, Func::Compose);
        f(&mut wp, Func::Compose);
        assert!(screen(&wp).contains("Latin Extended Additional"));
        keys(&mut wp, "2");
        keys(&mut wp, "U+03A9");
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp), "ṢΩ");
        f(&mut wp, Func::Compose);
        f(&mut wp, Func::Compose);
        assert!(screen(&wp).contains("Greek and Coptic") && screen(&wp).contains("U,03A9"), "{}", screen(&wp));
        // an unassigned place (U+0378) inserts nothing; a combining mark is on a circle
        f(&mut wp, Func::Home);
        for _ in 0..8 {
            f(&mut wp, Func::Right);
        }
        f(&mut wp, Func::Enter);
        assert!(wp.has_screens() && text(&wp) == "ṢΩ");
        keys(&mut wp, "1");
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("Combining Diacritical Marks") && screen(&wp).contains("◌\u{300}"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        dlg::set(false);
    }

    #[test]
    fn with_the_extras_hidden_compose_is_that_of_5_1() {
        let mut wp = start(false);
        dlg::set_extras(false);
        f(&mut wp, Func::Compose);
        assert!(!screen(&wp).contains("table"));
        f(&mut wp, Func::Compose);
        assert!(!wp.has_screens(), "any other key ends Compose");
        f(&mut wp, Func::Compose);
        wp.input(Input::Char('a'));
        wp.input(Input::Char('"'));
        assert_eq!(text(&wp), "ä");
        dlg::set_extras(true);
    }

    #[test]
    fn the_box_of_6_2_composes_takes_a_number_and_lets_pick() {
        let mut wp = start(true);
        f(&mut wp, Func::Compose);
        let s = screen(&wp);
        for want in ["WordPerfect Characters", "1 Set", "2 Number", "3 Characters", "Insert", "Close"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // two characters, as at Key =
        wp.input(Input::Char('s'));
        wp.input(Input::Char('s'));
        assert_eq!(text(&wp), "ß");
        // set,number
        f(&mut wp, Func::Compose);
        for c in "4,23".chars() {
            wp.input(Input::Char(c));
        }
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp), format!("ß{}", crate::wpchars::wp_to_unicode(4, 23).unwrap()));
        // a code: u, then a digit
        f(&mut wp, Func::Compose);
        keys(&mut wp, "u1e6e");
        f(&mut wp, Func::Enter);
        assert!(text(&wp).ends_with('Ṯ'));
        // Tab to the characters, 1 the list of sets, a letter chooses, a click picks, a double click inserts
        f(&mut wp, Func::Compose);
        f(&mut wp, Func::Tab);
        wp.input(Input::Char('1'));
        f(&mut wp, Func::Home);
        wp.input(Input::Char('g'));
        assert!(screen(&wp).contains("Greek"));
        f(&mut wp, Func::Enter);
        let mut top = wp.screens.pop().unwrap();
        top.mouse_select(&mut wp, 2, false);
        wp.screens.push(top);
        assert!(screen(&wp).contains("8,2"));
        let mut top = wp.screens.pop().unwrap();
        assert!(matches!(top.mouse_select(&mut wp, 2, true), Outcome::Close));
        assert!(text(&wp).ends_with(crate::wpchars::wp_to_unicode(8, 2).unwrap()));
        // a number that is no character
        wp.push(screen_box());
        for c in "1,250".chars() {
            wp.input(Input::Char(c));
        }
        f(&mut wp, Func::Enter);
        assert!(wp.has_screens() && wp.message.as_deref() == Some("No such character"));
        f(&mut wp, Func::Cancel);
        wp.push(screen_box());
        keys(&mut wp, "U+D800");
        f(&mut wp, Func::Enter);
        assert!(wp.has_screens() && wp.message.as_deref() == Some("No such character"));
        dlg::set(false);
    }

    /// A letter WordPerfect has no code for is reported where it cannot be kept.
    #[test]
    fn a_letter_outside_the_wordperfect_sets_is_reported() {
        let d = crate::doc::Document::from_text("Ṣa Ṯ");
        let (b, lost) = crate::wp5w::report(&d);
        assert!(lost.iter().any(|l| l.contains("characters")), "{lost:?}");
        let back = crate::wp5::read(&b).unwrap();
        assert!(back.plain_text(0, back.len()).contains('a'));
        let (b, lost) = crate::fmt_wp6w::report(&d);
        assert!(lost.iter().any(|l| l.contains("characters")), "{lost:?}");
        let back = crate::fmt_wp6::read(&b).unwrap();
        assert!(back.plain_text(0, back.len()).contains('a'));
        // .docx keeps them
        let x = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(x.plain_text(0, x.len()).trim_end(), "Ṣa Ṯ");
    }

    #[test]
    fn the_box_of_6_2_has_a_focus_on_its_buttons() {
        let mut wp = start(true);
        f(&mut wp, Func::Compose);
        // Number, Tab: the characters (the arrows their own), Tab: Insert
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::Right);
        let want = text_at(1, 24).unwrap();
        f(&mut wp, Func::Tab);
        let at = |wp: &Wp, w: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let s = screen(wp);
            let (row, l) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap();
            g.cells[row * g.cols + l[..l.find(w).unwrap()].chars().count() + 1].bg
        };
        assert_eq!(at(&wp, " Insert "), dlg::SEL.bg);
        // Right: Close; Left: Insert again; Enter inserts
        f(&mut wp, Func::Right);
        assert!(at(&wp, " Close ") == dlg::SEL.bg && at(&wp, " Insert ") != dlg::SEL.bg);
        f(&mut wp, Func::Left);
        f(&mut wp, Func::Enter);
        assert!(!wp.has_screens() && text(&wp) == want, "{:?}", text(&wp));
        // Shift-Tab from Number: Set, then Close; Enter closes
        f(&mut wp, Func::Compose);
        f(&mut wp, Func::MarRel);
        f(&mut wp, Func::MarRel);
        assert_eq!(at(&wp, " Close "), dlg::SEL.bg);
        f(&mut wp, Func::Enter);
        assert!(!wp.has_screens() && text(&wp) == want);
        dlg::set(false);
    }

    fn screen_box() -> Box<dyn Screen> {
        super::screen()
    }
}
