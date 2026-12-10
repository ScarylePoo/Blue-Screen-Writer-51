//! Generic WP-style interaction pieces: the status-line prompt, the
//! `Yes (No)` question and the one-line numbered menu.

use crate::grid::*;
use crate::keys::{Func, Input};
use crate::ui::{Outcome, Screen, ScreenKind, Wp};

pub type Next = Option<Box<dyn Screen>>;

// ----------------------------------------------------------------- prompt

/// What names the extra keys at a search prompt of the 5.1 interface.
pub const SEARCH_HINT: &str = "(Shift-F1 Options; F5 Codes; Shift-F5 Specific)";

pub struct Prompt {
    pub label: String,
    pub text: Vec<char>,
    pub pos: usize,
    pub first_key: bool,
    pub on_done: Option<Box<dyn FnOnce(&mut Wp, Option<String>) -> Next>>,
    /// If true the first typed character replaces the suggested text
    /// (WP behaviour for prompts like "Document to be saved:").
    pub replace_on_type: bool,
    /// Search/replace prompts: function keys insert codes (`[HRt]`,
    /// `[Tab]`, `[BOLD]` …) and Esc / F2 start the search.
    pub codes: bool,
    /// "Define macro:" — an Alt-letter answers `ALTx` at once.
    pub alt_letters: bool,
    /// The 6.x box: where the focus is, 0 the text, 1 OK, 2 Cancel
    /// (Tab and Shift-Tab move it).
    pub focus: u8,
}

impl Prompt {
    pub fn new(label: &str, initial: &str, f: impl FnOnce(&mut Wp, Option<String>) -> Next + 'static) -> Box<Prompt> {
        let text: Vec<char> = initial.chars().collect();
        Box::new(Prompt {
            label: label.to_string(),
            pos: text.len(),
            text,
            first_key: true,
            on_done: Some(Box::new(f)),
            replace_on_type: true,
            codes: false,
            alt_letters: false,
            focus: 0,
        })
    }
    pub fn with_codes(mut self: Box<Self>) -> Box<Self> {
        self.codes = true;
        self
    }
    pub fn with_alt_letters(mut self: Box<Self>) -> Box<Self> {
        self.alt_letters = true;
        self
    }

    /// The code text a function key types into a search prompt.
    fn code_for(&self, f: Func) -> Option<String> {
        let text: String = self.text.iter().collect();
        let toggle = |on: &str, off: &str| {
            if text.matches(on).count() > text.matches(off).count() { off.to_string() } else { on.to_string() }
        };
        Some(match f {
            Func::Enter => "[HRt]".into(),
            Func::Tab => "[Tab]".into(),
            Func::HardPage => "[HPg]".into(),
            Func::Indent => "[\u{2192}Indent]".into(),
            Func::DblIndent => "[\u{2192}Indent\u{2190}]".into(),
            Func::MarRel => "[\u{2190}Mar Rel]".into(),
            Func::Center => "[Center]".into(),
            Func::FlushRight => "[Flsh Rgt]".into(),
            Func::HardSpace => "[ ]".into(),
            Func::Bold => toggle("[BOLD]", "[bold]"),
            Func::Underline => toggle("[UND]", "[und]"),
            _ => return None,
        })
    }

    fn finish(&mut self, wp: &mut Wp, ok: bool) -> Outcome {
        let s: String = self.text.iter().collect();
        let cb = self.on_done.take().unwrap();
        match cb(wp, if ok { Some(s) } else { None }) {
            Some(n) => Outcome::Replace(n),
            None => Outcome::Close,
        }
    }
    pub fn keep_text(mut self: Box<Self>) -> Box<Self> {
        self.replace_on_type = false;
        self
    }
}

impl Screen for Prompt {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn take_text(&mut self, s: &str) -> bool {
        if std::mem::replace(&mut self.first_key, false) && self.replace_on_type {
            self.text.clear();
            self.pos = 0;
        }
        for c in s.chars() {
            self.text.insert(self.pos, c);
            self.pos += 1;
        }
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x box: Tab goes from the text to OK and Cancel (in a search
        // text Tab is a code: Shift-Tab and the arrows leave it there)
        if crate::dlg::on() {
            let leave = match i {
                Input::Func(Func::Tab) => !self.codes,
                Input::Func(Func::MarRel) => !self.codes,
                _ => false,
            };
            if self.focus == 0 && leave {
                self.focus = if *i == Input::Func(Func::Tab) { 1 } else { 2 };
                return Outcome::Keep;
            }
            if self.focus > 0 {
                if let Some(fwd) = crate::dlg::focus_step(i) {
                    self.focus = crate::dlg::step(self.focus as usize, 3, fwd) as u8;
                    return Outcome::Keep;
                }
                match i {
                    Input::Func(Func::Enter) => {
                        let ok = self.focus == 1;
                        return self.finish(wp, ok);
                    }
                    // (typing goes on in the text)
                    Input::Char(_) => self.focus = 0,
                    _ => {}
                }
            }
        }
        let first = std::mem::replace(&mut self.first_key, false);
        match i {
            Input::Char(c) => {
                if first && self.replace_on_type {
                    self.text.clear();
                    self.pos = 0;
                }
                self.text.insert(self.pos, *c);
                self.pos += 1;
            }
            // (Compose: what it makes comes back through `take_text`)
            Input::Func(Func::Compose) => {
                self.first_key = first;
                return Outcome::Push(crate::menus::compose());
            }
            Input::Func(Func::AltLetter(c)) if self.alt_letters => {
                self.text = format!("ALT{}", c.to_ascii_uppercase()).chars().collect();
                return self.finish(wp, true);
            }
            Input::Func(Func::SearchFwd | Func::SearchBack | Func::Esc) if self.codes => return self.finish(wp, true),
            // (from 6.x: F5 the list of codes, Shift-F5 codes with a value, Shift-F1 the options)
            Input::Func(f) if self.codes && crate::search62::prompt_key(*f) => return crate::search62::from_prompt(self, *f, first),
            Input::Func(f) if self.codes && self.code_for(*f).is_some() => {
                if first && self.replace_on_type {
                    self.text.clear();
                    self.pos = 0;
                }
                for c in self.code_for(*f).unwrap().chars() {
                    self.text.insert(self.pos, c);
                    self.pos += 1;
                }
            }
            Input::Func(f) => match f {
                Func::Enter | Func::SearchFwd => {
                    let s: String = self.text.iter().collect();
                    let cb = self.on_done.take().unwrap();
                    return match cb(wp, Some(s)) {
                        Some(n) => Outcome::Replace(n),
                        None => Outcome::Close,
                    };
                }
                Func::Cancel | Func::Esc => {
                    let cb = self.on_done.take().unwrap();
                    return match cb(wp, None) {
                        Some(n) => Outcome::Replace(n),
                        None => Outcome::Close,
                    };
                }
                Func::Left => self.pos = self.pos.saturating_sub(1),
                Func::Right => self.pos = (self.pos + 1).min(self.text.len()),
                Func::Home => self.pos = 0,
                Func::End => self.pos = self.text.len(),
                Func::Backspace => {
                    if self.pos > 0 {
                        self.pos -= 1;
                        self.text.remove(self.pos);
                    }
                }
                Func::Del => {
                    if self.pos < self.text.len() {
                        self.text.remove(self.pos);
                    }
                }
                Func::DelEol => self.text.truncate(self.pos),
                Func::WordLeft => {
                    while self.pos > 0 && self.text[self.pos - 1] == ' ' {
                        self.pos -= 1
                    }
                    while self.pos > 0 && self.text[self.pos - 1] != ' ' {
                        self.pos -= 1
                    }
                }
                Func::WordRight => {
                    while self.pos < self.text.len() && self.text[self.pos] != ' ' {
                        self.pos += 1
                    }
                    while self.pos < self.text.len() && self.text[self.pos] == ' ' {
                        self.pos += 1
                    }
                }
                _ => {}
            },
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            // a box with the label as its title and one text field
            let field = (g.cols.saturating_sub(8)).min(60).max(20);
            let w = field + 6;
            // (the text where it stood before the box had buttons)
            let (x, y) = crate::dlg::place(g, w, 5);
            crate::dlg::frame(g, x, y, w, 6, &self.label);
            let by = y + 4;
            let e = crate::dlg::button(wp, g, x + w - 18, by, "OK", self.focus == 1, Input::Func(Func::SearchFwd));
            crate::dlg::button(wp, g, e + 2, by, "Cancel", self.focus == 2, Input::Func(Func::Cancel));
            let st = crate::dlg::BTN;
            g.fill_row(y + 2, x + 3, x + 3 + field, ' ', st);
            let avail = field - 1;
            let start = if self.pos > avail { self.pos - avail } else { 0 };
            let s: String = self.text[start..].iter().take(avail).collect();
            g.text(x + 3, y + 2, &s, st);
            g.cursor = Some(match self.focus {
                0 => (x + 3 + self.pos - start, y + 2),
                1 => (x + w - 17, by),
                _ => (x + w - 11, by),
            });
            return;
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        let c = g.text(0, row, &self.label, st);
        let c = if self.label.ends_with(' ') || self.label.is_empty() { c } else { g.text(c, row, " ", st) };
        // horizontal scroll if long
        let avail = g.cols.saturating_sub(c + 1);
        let start = if self.pos > avail { self.pos - avail } else { 0 };
        let s: String = self.text[start..].iter().take(avail).collect();
        g.text(c, row, &s, st);
        // the extra keys of a search prompt are named while there is room (not part of 5.1)
        if self.codes && crate::dlg::extras() && c + s.chars().count() + 2 + SEARCH_HINT.len() <= g.cols {
            g.text(g.cols - SEARCH_HINT.len(), row, SEARCH_HINT, st);
        }
        g.cursor = Some((c + self.pos - start, row));
    }
}

// ---------------------------------------------------------------- yes/no

pub struct YesNo {
    pub question: String,
    pub default_yes: bool,
    pub on_done: Option<Box<dyn FnOnce(&mut Wp, bool) -> Next>>,
    pub on_cancel: Option<Box<dyn FnOnce(&mut Wp) -> Next>>,
    /// A remark beside the question (5.1: at the right end of the line,
    /// "(Text was not modified)"; 6.x: a line of its own in the box).
    pub note: String,
    /// The 6.x box: the button with the focus (true: Yes); it starts on
    /// the default, Tab and the arrows move it, Enter takes it.
    pub focus_yes: bool,
}

impl YesNo {
    pub fn new(question: &str, default_yes: bool, f: impl FnOnce(&mut Wp, bool) -> Next + 'static) -> Box<YesNo> {
        Box::new(YesNo { question: question.into(), default_yes, on_done: Some(Box::new(f)), on_cancel: None, note: String::new(), focus_yes: default_yes })
    }
    pub fn note(mut self: Box<Self>, note: &str) -> Box<Self> {
        self.note = note.into();
        self
    }
    #[allow(dead_code)] // builder kept for screens that need a separate Cancel action
    pub fn on_cancel(mut self: Box<Self>, f: impl FnOnce(&mut Wp) -> Next + 'static) -> Box<Self> {
        self.on_cancel = Some(Box::new(f));
        self
    }
}

impl Screen for YesNo {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Question
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x box: Tab and the arrows go from Yes to No and back
        // (they choose nothing), Enter takes the button with the focus
        if crate::dlg::on() && crate::dlg::focus_step(i).is_some() {
            self.focus_yes = !self.focus_yes;
            return Outcome::Keep;
        }
        let ans = match i {
            Input::Func(Func::Enter) | Input::Char(' ') if crate::dlg::on() => Some(self.focus_yes),
            Input::Char(c) => match c.to_ascii_lowercase() {
                'y' | 'j' => Some(true),
                'n' => Some(false),
                _ => None,
            },
            Input::Func(Func::Enter) => Some(self.default_yes),
            Input::Func(Func::Cancel) | Input::Func(Func::Esc) => {
                if let Some(cb) = self.on_cancel.take() {
                    return match cb(wp) {
                        Some(n) => Outcome::Replace(n),
                        None => Outcome::Close,
                    };
                }
                return Outcome::Close;
            }
            // Any other key = the default ("No" for "No (Yes)" questions)
            Input::Func(Func::Exit) => None,
            // (6.x: a key the box has no use for does nothing)
            _ if crate::dlg::on() => None,
            _ => Some(self.default_yes),
        };
        match ans {
            Some(a) => {
                let cb = self.on_done.take().unwrap();
                match cb(wp, a) {
                    Some(n) => Outcome::Replace(n),
                    None => Outcome::Close,
                }
            }
            None => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            // the question in a box, with a Yes and a No button; the one Enter chooses is marked
            let q: Vec<char> = self.question.chars().collect();
            let inner = q.len().clamp(21, g.cols.saturating_sub(8).max(21));
            let n = self.note.chars().count();
            let inner = inner.max(n.min(g.cols.saturating_sub(8)));
            let lines: Vec<String> = q.chunks(inner).map(|c| c.iter().collect()).collect();
            let extra = if n > 0 { 2 } else { 0 };
            let (w, h) = (inner + 6, lines.len() + 5 + extra);
            let (x, y) = crate::dlg::place(g, w, h);
            crate::dlg::frame(g, x, y, w, h, "");
            for (k, l) in lines.iter().enumerate() {
                g.text(x + 3 + (inner - l.chars().count()) / 2, y + 2 + k, l, crate::dlg::BOX);
            }
            if n > 0 {
                let l: String = self.note.chars().take(inner).collect();
                g.text(x + 3 + (inner - l.chars().count()) / 2, y + 3 + lines.len(), &l, crate::dlg::BOX);
            }
            let by = y + h - 2;
            let bx = x + (w - 16) / 2;
            let e = crate::dlg::button(wp, g, bx, by, "Yes", self.focus_yes, Input::Char('y'));
            crate::dlg::button(wp, g, e + 5, by, "No", !self.focus_yes, Input::Char('n'));
            g.cursor = Some((if self.focus_yes { bx + 1 } else { e + 6 }, by));
            return;
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        let c = g.text(0, row, &self.question, st);
        let c = g.text(c, row, " ", st);
        let (a, b) = if self.default_yes { ("Yes", "No") } else { ("No", "Yes") };
        let c2 = g.text(c, row, a, wp.theme.bold);
        let c3 = g.text(c2, row, &format!(" ({b})"), st);
        // the remark at the right end of the line
        let n = self.note.chars().count();
        if n > 0 && c3 + 2 + n <= g.cols {
            g.text(g.cols - n - 1, row, &self.note, st);
        }
        let key = |s: &str| crate::ui::HitAction::Input(Input::Char(if s == "Yes" { 'y' } else { 'n' }));
        wp.hit(row, c, c2, key(a));
        wp.hit(row, c2 + 1, c3, key(b));
        g.cursor = Some((c, row));
    }
}

// ------------------------------------------------------------ menu line

/// A one-line WP menu such as
/// `1 Size; 2 Appearance; 3 Normal; 4 Base Font; 5 Print Color: 0`.
/// Items are given as strings with `~` before the mnemonic letter.
pub struct MenuLine {
    pub prefix: String,
    pub items: Vec<String>,
    pub default: String,
    pub on_pick: Option<Box<dyn FnOnce(&mut Wp, usize) -> Next>>,
    pub on_cancel: Option<Box<dyn FnOnce(&mut Wp) -> Next>>,
    /// Pressing this function key chooses item n (Ctrl-F3 twice = Rewrite).
    pub func_pick: Option<(Func, usize)>,
    /// The 6.x interface only: the title of the box, and the key of each
    /// item there (a digit as in 6.x, or a letter for what 6.x has
    /// elsewhere); empty = 1, 2, 3… as on the menu line.
    pub title62: String,
    pub keys62: Vec<char>,
    /// The 6.x box: the item with the focus (`usize::MAX`: the Cancel
    /// button, where 6.2 starts); Tab and the arrows move it.
    pub focus: usize,
}

impl MenuLine {
    pub fn func_pick(mut self: Box<Self>, f: Func, n: usize) -> Box<Self> {
        self.func_pick = Some((f, n));
        self
    }

    pub fn new(items: &[&str], f: impl FnOnce(&mut Wp, usize) -> Next + 'static) -> Box<MenuLine> {
        // Setup, Display, "Extras Hidden": a 5.1 menu ends with its last
        // 5.1 choice.
        // The rules: how many choices 5.1 has, the last one, and the first
        // one behind it (so that only that very menu is cut).
        const LAST_OF_51: [(usize, &str, &str); 13] = [
            (4, "~Calculate", "Floating Ce~ll"),        // Alt-F7, Math: 5 Floating Cell
            (5, "Print ~Color", "~Other"),              // Ctrl-F8: 6 Other
            (2, "~Appearance", "~Hidden Text"),         // Ctrl-F8 with Block: 3 Hidden Text
            (7, "~Track Changes", "~Bookmark/Link"),    // Alt-F5: 8 Bookmark/Link
            (6, "~Equation", "B~orders"),               // Alt-F9: 7 Borders
            (3, "~Rewrite", "~Page Mode"),              // Ctrl-F3: 4 Page Mode (the way back, Text Mode, stays)
            (6, "*", "F~unctions"),                     // Table Edit, Math: 7 Functions, 8 Names, 9 Fill
            (4, "~Full", "~Number Type"),               // Table Edit, Format: 5 Number Type and the cell options
            (6, "~More", "Field N~ames"),               // Shift-F9: 7 Field Names, 8 Data Table, 9 Display of Codes
            (2, "~Columns", "~Join with Next Table"),   // Table Edit, Size: 3 Join, 4 Split (whole tables)
            (7, "~Extra Thick", "~More..."),            // Table Edit, Lines: 8 More (every style, colours)
            (2, "O~ff", "~Fill Style..."),              // Table Edit, Lines, Shade: 3 Fill Style
            (4, "~Reset", "~Decimal Align"),            // Table Edit, Format, Cell, Attributes: 5 Decimal Align
        ];
        let mut items = items;
        if !crate::dlg::extras() {
            for (n, last, next) in LAST_OF_51 {
                if items.len() > n && items[n - 1] == last && items[n] == next {
                    items = &items[..n];
                }
            }
        }
        Box::new(MenuLine {
            prefix: String::new(),
            items: items.iter().map(|s| s.to_string()).collect(),
            default: "0".into(),
            on_pick: Some(Box::new(f)),
            on_cancel: None,
            func_pick: None,
            title62: String::new(),
            keys62: Vec::new(),
            focus: usize::MAX,
        })
    }
    /// The box of the 6.x interface: its title.
    pub fn title62(mut self: Box<Self>, t: &str) -> Box<Self> {
        self.title62 = t.into();
        self
    }
    /// The box of the 6.x interface: one key per item, in the order of
    /// the items (`"1 3"`: a blank = the item's mnemonic letter).
    pub fn keys62(mut self: Box<Self>, keys: &str) -> Box<Self> {
        self.keys62 = keys.chars().collect();
        self
    }

    /// The key of item `k`: 1, 2, 3…, or what `keys62` says in the 6.x interface.
    fn key_of(&self, k: usize) -> char {
        if crate::dlg::on() && !self.keys62.is_empty() {
            return match self.keys62.get(k) {
                Some(&c) if c != ' ' => c,
                _ => Self::mnemonic(&self.items[k]).map_or('?', |c| c.to_ascii_uppercase()),
            };
        }
        char::from_digit((k + 1) as u32 % 10, 10).unwrap_or('0')
    }

    /// The items in the order of the box: the numbers first, then the letters.
    fn order62(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.items.len()).collect();
        if !self.keys62.is_empty() {
            v.sort_by_key(|&k| (!self.key_of(k).is_ascii_digit(), if self.key_of(k).is_ascii_digit() { self.key_of(k) } else { ' ' }));
        }
        v
    }
    pub fn prefix(mut self: Box<Self>, p: &str) -> Box<Self> {
        self.prefix = p.into();
        self
    }
    #[allow(dead_code)] // builder kept for menus with a non-zero default
    pub fn default_choice(mut self: Box<Self>, d: &str) -> Box<Self> {
        self.default = d.into();
        self
    }

    /// The 6.x box laid out in bands as 6.2 has it (`dlg::bands`): an item
    /// that opens more choices as a titled frame listing them, groups side
    /// by side, lines between groups.  False when the box has no bands or
    /// the screen no room for them.
    fn draw_bands(&self, wp: &Wp, g: &mut Grid) -> bool {
        use crate::dlg::{self, Part};
        let title = self.title62.as_str();
        let bands = dlg::bands(title);
        if bands.is_empty() {
            return false;
        }
        let find = |c: char| (0..self.items.len()).find(|&k| self.key_of(k) == c);
        let size = |p: &Part| -> (usize, usize) {
            match *p {
                Part::Item(c) => find(c).map_or((0, 0), |k| (1, 3 + dlg::width(&self.items[k]))),
                Part::Group(c, _, subs) | Part::List(c, subs) => find(c).map_or((0, 0), |_| (subs.len(), subs.iter().map(|s| dlg::width(s)).max().unwrap_or(0))),
                _ => (0, 0),
            }
        };
        let (placed, w, body) = dlg::lay_bands(bands, &size);
        // (a box without frames: its items two columns further left, as
        // 6.2 has them where nothing is framed)
        let flat = !placed.iter().any(|p| matches!(p.part, Part::Frame(..) | Part::Group(..) | Part::Radio(..)));
        let w = if flat { w - 2 } else { w };
        let w = w.max(dlg::width(title) + 8).max(20);
        let room = g.rows.saturating_sub(2);
        if w + 2 > g.cols || body + 3 > room {
            return false;
        }
        // (a blank line above the items and above the button, when there is room)
        let last_frame = placed.iter().filter(|p| p.h > 0).max_by_key(|p| p.y + p.h).is_some_and(|p| matches!(p.part, Part::Frame(..) | Part::Group(..)));
        let bottom = usize::from(!last_frame && body + 4 <= room);
        let top = usize::from(body + bottom + 4 <= room);
        let h = top + body + bottom + 3;
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        let y0 = y + 1 + top;
        let (bx, x) = (x, if flat { x - 2 } else { x });
        let mut focus_at = None;
        // (the line between the columns: in the column left free between them)
        if dlg::parted(title) {
            let right = placed.iter().filter(|p| p.x > 2 && p.h > 0);
            if let (Some(rx), Some(top)) = (right.clone().map(|p| p.x).min(), right.map(|p| p.y).min()) {
                let end = placed.iter().filter(|p| p.h > 0 && p.y >= top).map(|p| p.y + p.h).max().unwrap_or(top);
                for r in top..end {
                    g.put(x + rx - usize::from(!flat), y0 + r, '│', dlg::BOX);
                }
            }
        }
        for p in placed.iter().filter(|p| p.h > 0) {
            let (px, py) = (x + p.x, y0 + p.y);
            match p.part {
                Part::Rule if flat => g.fill_row(py, px + 2, px + p.w.saturating_sub(1), '─', dlg::BOX),
                Part::Rule => g.fill_row(py, px, px + p.w.saturating_sub(1), '─', dlg::BOX),
                Part::List(c, subs) => {
                    let Some(k) = find(c) else { continue };
                    let cx = g.text(px + 2, py, &format!("{c}. "), dlg::MN);
                    dlg::label(g, cx, py, &self.items[k], k == self.focus);
                    if k == self.focus {
                        focus_at = Some((cx, py));
                    }
                    for (n, s) in subs.iter().enumerate() {
                        g.text(px + 7, py + 1 + n, s, dlg::BOX);
                    }
                    for r in py..py + p.h {
                        wp.hit(r, px + 1, px + p.w - 1, crate::ui::HitAction::Input(Input::Char(c)));
                    }
                }
                Part::Frame(t, _) => dlg::group(g, px, py, p.w, p.h, t),
                Part::Group(c, t, subs) => {
                    let Some(k) = find(c) else { continue };
                    dlg::group(g, px, py, p.w, p.h, &format!("{c}. {t}"));
                    // (the focus: on the title of the frame)
                    if k == self.focus {
                        dlg::label(g, px + 5, py, t, true);
                        focus_at = Some((px + 5, py));
                    }
                    wp.hit(py, px + 1, px + p.w - 1, crate::ui::HitAction::Input(Input::Char(c)));
                    for (n, s) in subs.iter().enumerate() {
                        g.text(px + 5, py + 1 + n, s, dlg::BOX);
                        wp.hit(py + 1 + n, px + 1, px + p.w - 1, crate::ui::HitAction::Input(Input::Char(c)));
                    }
                }
                Part::Item(c) => {
                    let Some(k) = find(c) else { continue };
                    let cx = g.text(px + 2, py, &format!("{c}. "), dlg::MN);
                    dlg::label(g, cx, py, &self.items[k], k == self.focus);
                    if k == self.focus {
                        focus_at = Some((cx, py));
                    }
                    wp.hit(py, px + 1, px + p.w - 1, crate::ui::HitAction::Input(Input::Char(c)));
                }
                _ => {}
            }
        }
        let by = y + h - 2;
        crate::dlg::button(wp, g, bx + w - 11, by, "Cancel", self.focus >= self.items.len(), Input::Func(crate::keys::Func::Cancel));
        g.cursor = focus_at.or(Some((bx + w - 10, by)));
        true
    }

    fn mnemonic(item: &str) -> Option<char> {
        let mut it = item.chars();
        while let Some(c) = it.next() {
            if c == '~' {
                return it.next().map(|c| c.to_ascii_lowercase());
            }
        }
        None
    }
}

impl Screen for MenuLine {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x box: Tab and the arrows move the focus, Enter acts on it
        if crate::dlg::on() {
            if let Some(fwd) = crate::dlg::focus_step(i) {
                let mut places = self.order62();
                places.push(usize::MAX);
                let at = places.iter().position(|&p| p == self.focus).unwrap_or(places.len() - 1);
                self.focus = places[crate::dlg::step(at, places.len(), fwd)];
                return Outcome::Keep;
            }
        }
        let pick = match i {
            Input::Func(Func::Enter) | Input::Char(' ') if crate::dlg::on() && self.focus < self.items.len() => Some(self.focus),
            Input::Char(c) if crate::dlg::on() && !self.keys62.is_empty() => {
                let lc = c.to_ascii_lowercase();
                if lc == '0' {
                    Some(usize::MAX)
                } else {
                    (0..self.items.len())
                        .find(|&k| self.key_of(k).to_ascii_lowercase() == lc)
                        .or_else(|| if lc.is_ascii_digit() { None } else { self.items.iter().position(|it| Self::mnemonic(it) == Some(lc)) })
                }
            }
            Input::Char(c) => {
                if let Some(d) = c.to_digit(10) {
                    if d >= 1 && (d as usize) <= self.items.len() {
                        Some(d as usize - 1)
                    } else if d == 0 {
                        None.or(Some(usize::MAX))
                    } else {
                        None
                    }
                } else {
                    let lc = c.to_ascii_lowercase();
                    self.items.iter().position(|it| Self::mnemonic(it) == Some(lc))
                }
            }
            Input::Func(f) if self.func_pick.is_some_and(|(pf, _)| pf == *f) => self.func_pick.map(|p| p.1),
            Input::Func(Func::Enter) | Input::Func(Func::Cancel) | Input::Func(Func::Esc) | Input::Func(Func::Exit) => {
                Some(usize::MAX)
            }
            _ => None,
        };
        match pick {
            Some(usize::MAX) => {
                if let Some(cb) = self.on_cancel.take() {
                    return match cb(wp) {
                        Some(n) => Outcome::Replace(n),
                        None => Outcome::Close,
                    };
                }
                Outcome::Close
            }
            Some(k) => {
                let cb = self.on_pick.take().unwrap();
                match cb(wp, k) {
                    Some(n) => Outcome::Replace(n),
                    None => Outcome::Close,
                }
            }
            None => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && self.draw_bands(wp, g) {
            return;
        }
        if crate::dlg::on() {
            // the choices one below the other in a box, numbered as on the menu line
            let title = if self.title62.is_empty() { self.prefix.trim().trim_end_matches(':') } else { self.title62.as_str() };
            let inner = self.items.iter().map(|it| crate::dlg::width(it) + 3).max().unwrap_or(0).max(crate::dlg::width(title) + 2).max(16);
            // (6.2: a blank line above and below the items, and between
            // them when the box has room for it)
            let order = self.order62();
            let keys: Vec<(char, usize)> = order.iter().map(|&k| (self.key_of(k), 1)).collect();
            let sp = crate::dlg::Spacing::new(title, &keys, g.rows);
            let (w, h) = (inner + 5, sp.height().min(g.rows.saturating_sub(1)).max(4));
            let (x, y) = crate::dlg::place(g, w, h);
            crate::dlg::frame(g, x, y, w, h, title);
            let mut focus_at = None;
            for (n, k) in order.into_iter().enumerate() {
                let (key, it) = (self.key_of(k), &self.items[k]);
                let row = y + 1 + sp.top + sp.at[n];
                // (what the screen has no room for is left out)
                if row + 3 >= y + h {
                    continue;
                }
                let c = g.text(x + 2, row, &format!("{key}. "), crate::dlg::MN);
                crate::dlg::label(g, c, row, it, k == self.focus);
                if k == self.focus {
                    focus_at = Some((c, row));
                }
                wp.hit(row, x + 1, x + w - 1, crate::ui::HitAction::Input(Input::Char(key)));
            }
            let by = y + h - 2;
            crate::dlg::button(wp, g, x + w - 11, by, "Cancel", self.focus >= self.items.len(), Input::Func(crate::keys::Func::Cancel));
            g.cursor = focus_at.or(Some((x + w - 10, by)));
            return;
        }
        // a menu longer than the screen is wide continues on a second line
        let len = |it: &String| it.chars().filter(|&c| c != '~').count() + 4;
        let total = self.prefix.chars().count() + self.items.iter().map(len).sum::<usize>() + 3;
        let mut row = if total > g.cols { g.rows - 2 } else { g.rows - 1 };
        let st = wp.theme.normal;
        let hi = wp.mnemonic_style();
        g.fill_row(row, 0, g.cols, ' ', st);
        let mut c = g.text(0, row, &self.prefix, st);
        for (k, it) in self.items.iter().enumerate() {
            if c + len(it) + 4 > g.cols && row + 1 < g.rows {
                row += 1;
                g.fill_row(row, 0, g.cols, ' ', st);
                c = 0;
            }
            let c0 = c;
            c = g.text(c, row, &format!("{} ", k + 1), st);
            c = g.text_mn(c, row, it, st, hi);
            let key = char::from_digit((k + 1) as u32 % 10, 10).unwrap_or('0');
            wp.hit(row, c0, c, crate::ui::HitAction::Input(Input::Char(key)));
            if k + 1 < self.items.len() {
                c = g.text(c, row, "; ", st);
            }
        }
        c = g.text(c, row, ": ", st);
        g.text(c, row, &self.default, st);
        g.cursor = Some((c, row));
    }
}


// ------------------------------------------------- the way back from menus

/// A prompt or menu line over a full-screen menu of the 5.1 interface
/// (Print and the screens under it): F7 goes back all the way to the
/// document, as everywhere in 5.1 — at a prompt it first takes what was
/// typed, as Enter does — and Space on a menu line goes back one level.
/// The 6.x boxes are not touched.  What the screen opens next is wrapped
/// the same way.
pub struct ExitAll(pub Box<dyn Screen>);

pub fn exit_all(s: Box<dyn Screen>) -> Box<dyn Screen> {
    Box::new(ExitAll(s))
}

impl ExitAll {
    fn wrap(out: Outcome) -> Outcome {
        match out {
            Outcome::Replace(n) => Outcome::Replace(exit_all(n)),
            Outcome::Push(n) => Outcome::Push(exit_all(n)),
            o => o,
        }
    }
}

impl Screen for ExitAll {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if crate::dlg::on() {
            return Self::wrap(self.0.input(wp, i));
        }
        let kind = self.0.kind();
        match i {
            Input::Func(Func::Exit) if kind == ScreenKind::Prompt => match self.0.input(wp, &Input::Func(Func::Enter)) {
                Outcome::Close => Outcome::CloseAll,
                o => Self::wrap(o),
            },
            Input::Func(Func::Exit) if matches!(kind, ScreenKind::Menu(_) | ScreenKind::Question) => Outcome::CloseAll,
            Input::Char(' ') if matches!(kind, ScreenKind::Menu(_)) => Self::wrap(self.0.input(wp, &Input::Func(Func::Cancel))),
            _ => Self::wrap(self.0.input(wp, i)),
        }
    }
    fn kind(&self) -> ScreenKind {
        self.0.kind()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        Self::wrap(self.0.mouse_select(wp, n, double))
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.0.draw(wp, g)
    }
    fn full_screen(&self) -> bool {
        self.0.full_screen()
    }
    fn draw_pixels(&self, wp: &Wp, buf: &mut [u32], w: usize, h: usize, cell_h: usize) -> bool {
        self.0.draw_pixels(wp, buf, w, h, cell_h)
    }
    #[cfg(test)]
    fn is_form(&self) -> bool {
        self.0.is_form()
    }
    fn keeps_help_key(&self) -> bool {
        self.0.keeps_help_key()
    }
    fn take_text(&mut self, s: &str) -> bool {
        self.0.take_text(s)
    }
    fn real_colors(&self) -> bool {
        self.0.real_colors()
    }
}

/// Space goes back one level and F7 to the document on the full-screen
/// menus of the 5.1 interface (issue #15; the Print screen has its own test).
#[cfg(test)]
mod way_back_tests {
    use crate::keys::{Func, Input};
    use crate::ui::Wp;

    fn screen(wp: &Wp) -> String {
        let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, f: Func, s: &str) {
        wp.input(Input::Func(f));
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    #[test]
    fn space_and_exit_on_the_menus_of_5_1() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        // (what opens the screen, what it shows, what Space goes back to: None = the document)
        let cases: [(Func, &str, &str, Option<&str>); 4] = [
            (Func::Setup, "214", "Setup: Colors", Some("Setup")),
            (Func::Setup, "5", "Setup: Keyboard Layout", Some("Setup")),
            (Func::Format, "27", "Format: Paper Size/Type", Some("Format: Page")),
            (Func::MarkText, "5", "Mark Text: Define", None),
        ];
        for (f, open, title, back) in cases {
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, f, open);
            assert!(screen(&wp).contains(title), "{title}: {}", screen(&wp));
            wp.input(Input::Char(' '));
            let s = screen(&wp);
            match back {
                Some(b) => assert!(wp.has_screens() && !s.contains(title) && s.contains(b), "{title}: Space\n{s}"),
                None => assert!(!wp.has_screens(), "{title}: Space\n{s}"),
            }
            // F7: all the way back
            let mut wp = Wp::new(80, 25);
            keys(&mut wp, f, open);
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens(), "{title}: F7\n{}", screen(&wp));
        }
    }
}
