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
    /// The 5.1 interface: keys that act as Enter here (as in 5.1: Space
    /// at the Para Num prompt, Shift-F9 at the Field prompt of Merge Codes).
    pub enter_keys: Vec<Input>,
    /// Asks for the name of a file or directory: what is pasted loses the
    /// quotation marks around it, and Ctrl-V pastes too.
    pub file: bool,
    /// The 5.1 interface: what Up (true) and Down do, and the text the
    /// prompt has then (Number of lines in this window: they move the bar).
    pub up_down: Option<fn(&mut Wp, bool) -> String>,
}

impl Prompt {
    /// Ctrl-F3, 1 Window as it is in 5.1.
    pub fn for_window(wp: &Wp) -> Box<Prompt> {
        let mut p = Prompt::new("Number of lines in this window:", &wp.doc_rows().to_string(), |wp, s| {
            if let Some(n) = s.and_then(|s| s.trim().parse::<usize>().ok()) {
                wp.set_window(n);
            }
            None
        });
        // (measured: the cursor is on the first digit)
        if !crate::dlg::on() {
            p.pos = 0;
        }
        p.up_down = Some(|wp, up| {
            wp.move_window_bar(up);
            wp.doc_rows().to_string()
        });
        p
    }
    /// A prompt for the name of a file or directory (see `file`).
    pub fn for_file(label: &str, initial: &str, f: impl FnOnce(&mut Wp, Option<String>) -> Next + 'static) -> Box<Prompt> {
        let mut p = Prompt::new(label, initial, f);
        p.file = true;
        p
    }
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
            enter_keys: Vec::new(),
            file: false,
            up_down: None,
        })
    }
    /// The 5.1 interface: this key acts as Enter (see `enter_keys`).
    pub fn enter_on(mut self: Box<Self>, i: Input) -> Box<Self> {
        self.enter_keys.push(i);
        self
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
            // (5.1: End Field)
            Func::EndField => "[Mrg:END FIELD]".into(),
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

/// Shift-Ins, and Ctrl-V where it is Paste (the 6.2 shortcuts; in 5.1 it
/// is Compose).
pub(crate) fn is_paste(i: &Input) -> bool {
    match i {
        Input::Func(Func::Other(c)) => *c == crate::clipboard::CLIP_PASTE,
        Input::Func(Func::CtrlLetter('V')) => crate::compat::is62("shortcuts"),
        _ => false,
    }
}

/// What Shift-Ins pastes into a prompt: the first line with text of the
/// Windows clipboard, else of the block last moved or copied.
pub(crate) fn paste_line(wp: &Wp, codes: bool) -> Option<String> {
    let text = crate::clipboard::get_text().or_else(|| {
        let mut d = crate::doc::Document::new();
        d.els = wp.block_buffer.clone()?;
        Some(d.plain_text(0, d.len()))
    })?;
    first_line(&text, codes)
}

/// The first line of `text` that is not empty, without control characters.
pub(crate) fn first_line(text: &str, codes: bool) -> Option<String> {
    let line = text.split(['\r', '\n', '\u{c}']).find(|l| !l.trim().is_empty())?;
    let line = if codes { line.chars().map(crate::search62::typed).collect() } else { line.to_string() };
    let line = line.replace('\t', if codes { "[Tab]" } else { " " });
    Some(line.chars().filter(|c| !c.is_control()).collect())
}

impl Screen for Prompt {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn pastes(&self) -> bool {
        self.file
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
        if !crate::dlg::on() && self.enter_keys.contains(i) {
            return self.input(wp, &Input::Func(Func::Enter));
        }
        if let (Some(f), Input::Func(k @ (Func::Up | Func::Down)), false) = (self.up_down, i, crate::dlg::on()) {
            self.text = f(wp, *k == Func::Up).chars().collect();
            self.pos = 0;
            self.first_key = true;
            return Outcome::Keep;
        }
        let first = std::mem::replace(&mut self.first_key, false);
        match i {
            Input::Char(c) => {
                if first && self.replace_on_type {
                    self.text.clear();
                    self.pos = 0;
                }
                self.text.insert(self.pos, if self.codes { crate::search62::typed(*c) } else { *c });
                self.pos += 1;
            }
            // (Compose: what it makes comes back through `take_text`)
            Input::Func(Func::Compose) => {
                self.first_key = first;
                return Outcome::Push(crate::menus::compose());
            }
            // Shift-Ins pastes a line of text, as if it was typed
            i if is_paste(i) => {
                self.first_key = first;
                let s = if self.file { crate::fileprompt::paste_name(wp) } else { paste_line(wp, self.codes) };
                if let Some(s) = s {
                    self.take_text(&s);
                }
            }
            Input::Func(Func::AltLetter(c)) if self.alt_letters => {
                self.text = format!("ALT{}", c.to_ascii_uppercase()).chars().collect();
                return self.finish(wp, true);
            }
            // (5.1, measured at "-> Srch:": an Alt-letter plays its macro
            // here, and what it types goes into the prompt)
            Input::Func(Func::AltLetter(c)) if !crate::dlg::on() => {
                self.first_key = first;
                ALT_IN_MENU.with(|a| a.set(Some(*c)));
            }
            // (5.1: F2 or Shift-F2 again at an empty search prompt leaves it,
            // measured at the keyboard; a playing macro keeps what it had: the
            // search finds nothing and the macro ends, which old looping macros
            // rely on (the real 5.1 goes on there); not "Replace with:", where
            // F2 at nothing replaces with nothing)
            Input::Func(Func::SearchFwd | Func::SearchBack) if self.codes && self.text.is_empty() && self.label.to_ascii_lowercase().ends_with("srch:") && !crate::dlg::on() && !crate::wtools::macro_playing(wp) => return Outcome::Close,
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
            crate::dlg::ok_cancel(wp, g, x, w, by, self.focus == 1, self.focus == 2, Input::Func(Func::SearchFwd));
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
        let hi = wp.theme.bold;
        let c = g.text(0, row, &self.label, hi);
        let c = if self.label.ends_with(' ') || self.label.is_empty() { c } else { g.text(c, row, " ", st) };
        // horizontal scroll if long
        let avail = g.cols.saturating_sub(c + 1);
        let start = if self.pos > avail { self.pos - avail } else { 0 };
        let s: String = self.text[start..].iter().take(avail).collect();
        // (5.1: what is typed is bold as the label is; of a text to search
        // for only the codes)
        if self.codes {
            g.text_codes(c, row, &s, st, hi);
        } else {
            g.text(c, row, &s, hi);
        }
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
    /// The 5.1 interface: Space answers as the default (measured at
    /// Ctrl-F7, 3 Endnote Placement).
    pub space_answers: bool,
    /// Only a typed Y or N answers; Enter (or another key) on the default
    /// leaves the question with nothing done.
    pub typed_only: bool,
    /// The 5.1 interface: the characters of the question before and behind
    /// the name in it that 5.1 underlines (measured: Replace and Delete).
    pub under: Option<(usize, usize)>,
}

impl YesNo {
    /// 5.1: all of the question but `before` and `behind` is the name of a
    /// file, shown underlined.
    pub fn underlined(mut self: Box<Self>, before: &str, behind: &str) -> Box<Self> {
        self.under = Some((before.chars().count(), behind.chars().count()));
        self
    }
    pub fn new(question: &str, default_yes: bool, f: impl FnOnce(&mut Wp, bool) -> Next + 'static) -> Box<YesNo> {
        Box::new(YesNo { question: question.into(), default_yes, on_done: Some(Box::new(f)), on_cancel: None, note: String::new(), focus_yes: default_yes, space_answers: false, typed_only: false, under: None })
    }
    /// `Replace NAME?` where NAME is a file: 5.1 underlines it (behind the
    /// question mark a reason may stand).
    pub fn names_file(self: Box<Self>) -> Box<Self> {
        let q = self.question.clone();
        let Some(r) = q.strip_prefix("Replace ") else { return self };
        match r.rfind("? (").or_else(|| r.rfind('?')) {
            Some(at) => self.underlined("Replace ", &r[at..]),
            None => self,
        }
    }
    /// The 5.1 interface: Space answers as the default here.
    pub fn space_answers(mut self: Box<Self>) -> Box<Self> {
        self.space_answers = true;
        self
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
                ' ' if self.space_answers => Some(self.default_yes),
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
        let typed = matches!(i, Input::Char(c) if matches!(c.to_ascii_lowercase(), 'y' | 'j' | 'n'));
        match ans {
            Some(a) if self.typed_only && !typed && a == self.default_yes => Outcome::Close,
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
        let (a, b) = if self.default_yes { ("Yes", "No") } else { ("No", "Yes") };
        // (a question too long for the line, as one with a long folder
        // name, loses its middle: its end and the answer stay in view)
        let room = g.cols.saturating_sub(a.len() + b.len() + 5);
        let hi = wp.theme.bold;
        let q = crate::ui::short_path(&self.question, room);
        let mut c = 0;
        if let Some((a, b)) = self.under {
            let mut both = crate::doc::AttrSet::default();
            both.set(crate::doc::Attr::Bold, true);
            both.set(crate::doc::Attr::Underline, true);
            let name = wp.theme.for_attrs(both);
            // (a shortened question may have lost its first word)
            let a = if q.starts_with('…') { 0 } else { a };
            let n = q.chars().count();
            for (k, ch) in q.chars().enumerate() {
                c = g.text(c, row, &ch.to_string(), if (a..n.saturating_sub(b)).contains(&k) { name } else { hi });
            }
        } else {
            c = g.text(0, row, &q, hi);
        }
        let c = g.text(c, row, " ", st);
        // (the letters that answer, as those of a menu)
        let c2 = g.text_mn(c, row, &format!("~{a}"), st, hi);
        let c3 = g.text_mn(c2, row, &format!(" (~{b})"), st, hi);
        // the remark at the right end of the line
        let n = self.note.chars().count();
        if n > 0 && c3 + 2 + n <= g.cols {
            g.text_hint(g.cols - n - 1, row, &self.note, st, wp.theme.bold);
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
    /// The 6.x box in bands: the group open in place (`dlg::Open`).
    open: Option<crate::dlg::Open>,
    /// The 6.x box in bands: the group of this key opens with the focus
    /// on this entry (6.2's Columns/Tables in a table: Tables on Edit).
    start_in: Option<(char, usize)>,
    /// The 5.1 line: a word before an item (5.1's Shell menu: `Clipboard:`
    /// before 2 Save).
    word: Option<(usize, &'static str)>,
    /// The 5.1 line: a key that takes an item though it is not shown (5.1
    /// without the Shell: 5 is DOS Command as well as 2).
    also: Option<(char, usize)>,
    /// The 5.1 line: what stands on the line above the menu.
    above: Option<String>,
    /// `prefix` holds a choice with its letter marked (`~`), not plain text.
    prefix_menu: bool,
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
            (6, "~*", "F~unctions"),                     // Table Edit, Math: 7 Functions, 8 Names, 9 Fill
            (5, "~Lock", "~Number Type"),               // Table Edit, Format, Cell: 6 Number Type
            (4, "# ~Digits", "~Number Type"),           // the same for a column: 5 Number Type, 6 Fixed Width, 7 Decimal Distance
            (6, "~More", "Field N~ames"),               // Shift-F9: 7 Field Names, 8 Data Table, 9 Display of Codes
            (2, "~Columns", "~Join with Next Table"),   // Table Edit, Size: 3 Join, 4 Split (whole tables)
            (7, "~Extra Thick", "~More..."),            // Table Edit, Lines: 8 More (every style, colours)
            (2, "O~ff", "Fill ~Style..."),              // Table Edit, Lines, Shade: 3 Fill Style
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
            open: None,
            start_in: None,
            word: None,
            also: None,
            above: None,
            prefix_menu: false,
        })
    }
    /// The box of the 6.x interface: its title.
    pub fn title62(mut self: Box<Self>, t: &str) -> Box<Self> {
        self.title62 = t.into();
        self
    }
    /// The 5.1 line: `w` stands before item `k`.
    pub fn word_before(mut self: Box<Self>, k: usize, w: &'static str) -> Box<Self> {
        self.word = Some((k, w));
        self
    }
    /// The 5.1 line: `line` stands above the menu.
    pub fn above(mut self: Box<Self>, line: Option<String>) -> Box<Self> {
        self.above = line;
        self
    }
    /// The 5.1 line: `key` takes item `k` too.
    pub fn also_key(mut self: Box<Self>, key: char, k: usize) -> Box<Self> {
        self.also = Some((key, k));
        self
    }
    /// The box of the 6.x interface in bands: the group of `key` opens
    /// with the focus on its entry `at` (else on the first).
    pub fn start_in(mut self: Box<Self>, key: char, at: usize) -> Box<Self> {
        self.start_in = Some((key, at));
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
    /// A prefix that is a choice itself: its key and its letter are bold.
    pub fn prefix_menu(mut self: Box<Self>, p: &str) -> Box<Self> {
        self.prefix_menu = true;
        self.prefix(p)
    }
    #[allow(dead_code)] // builder kept for menus with a non-zero default
    pub fn default_choice(mut self: Box<Self>, d: &str) -> Box<Self> {
        self.default = d.into();
        self
    }

    /// The layout of the 6.x box in bands (`draw_bands`): the parts placed,
    /// the width of the box, the lines of the bands, whether nothing is
    /// framed.  None when the box has no bands or a screen of `cols` x
    /// `rows` no room for them.
    fn lay(&self, cols: usize, rows: usize) -> Option<(Vec<crate::dlg::Placed>, usize, usize, bool)> {
        use crate::dlg::{self, Part};
        let title = self.title62.as_str();
        let bands = dlg::bands(title);
        if bands.is_empty() {
            return None;
        }
        let find = |c: char| (0..self.items.len()).find(|&k| self.key_of(k) == c);
        // (a box with the title of one in bands but not its groups, as
        // Notes in a note with Footnote and Endnote only: one column)
        fn groups(ps: &[Part], out: &mut Vec<char>) {
            for p in ps {
                match p {
                    Part::Group(c, ..) | Part::List(c, _) => out.push(*c),
                    Part::Frame(_, inner) => groups(inner, out),
                    _ => {}
                }
            }
        }
        let mut keys = Vec::new();
        for b in bands {
            groups(b.0, &mut keys);
            groups(b.1, &mut keys);
        }
        if keys.iter().any(|&c| find(c).is_none()) {
            return None;
        }
        let size = |p: &Part| -> (usize, usize) {
            match *p {
                Part::Item(c) => find(c).map_or((0, 0), |k| (1, 3 + dlg::width(&self.items[k]))),
                Part::Group(c, _, subs) | Part::List(c, subs) => find(c).map_or((0, 0), |_| match split62(title, c).filter(|&s| s < subs.len()) {
                    // (two columns of entries)
                    Some(s) => {
                        let w = |e: &[crate::dlg::Entry]| e.iter().map(|e| dlg::width(e.1)).max().unwrap_or(0);
                        (s.max(subs.len() - s), w(&subs[..s]) + 5 + w(&subs[s..]))
                    }
                    None => (subs.len(), subs.iter().map(|s| dlg::width(s.1)).max().unwrap_or(0).max(width62(title, c))),
                }),
                _ => (0, 0),
            }
        };
        let (placed, w, body) = dlg::lay_bands(bands, &size);
        // (a box without frames: its items two columns further left, as
        // 6.2 has them where nothing is framed)
        let flat = !placed.iter().any(|p| matches!(p.part, Part::Frame(..) | Part::Group(..) | Part::Radio(..)));
        let w = if flat { w - 2 } else { w };
        let w = w.max(dlg::width(title) + 8).max(20);
        if w + 2 > cols || body + 3 > rows.saturating_sub(2) {
            return None;
        }
        Some((placed, w, body, flat))
    }

    /// Is the 6.x box drawn in bands on the screen of `wp`?
    fn draws_bands(&self, wp: &Wp) -> bool {
        self.lay(wp.cols, wp.rows).is_some()
    }

    /// The 6.x box laid out in bands as 6.2 has it (`dlg::bands`): an item
    /// that opens more choices as a titled frame listing them, groups side
    /// by side, lines between groups.  False when the box has no bands or
    /// the screen no room for them.
    fn draw_bands(&self, wp: &Wp, g: &mut Grid) -> bool {
        use crate::dlg::{self, Part};
        let title = self.title62.as_str();
        let Some((placed, w, body, flat)) = self.lay(g.cols, g.rows) else { return false };
        let room = g.rows.saturating_sub(2);
        let find = |c: char| (0..self.items.len()).find(|&k| self.key_of(k) == c);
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
        let open = self.open;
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
                    let cx = px + 5;
                    if open.is_none() {
                        g.text(px + 2, py, &format!("{c}. "), dlg::MN);
                        dlg::label(g, cx, py, &self.items[k], k == self.focus);
                    } else {
                        g.text_mn(cx, py, &self.items[k], dlg::BOX, dlg::BOX);
                    }
                    if k == self.focus && open.is_none() {
                        focus_at = Some((cx, py));
                    }
                    wp.hit(py, px + 1, px + p.w - 1, crate::ui::HitAction::Select(ITEM_HIT + k));
                    if let Some(at) = self.entries_at(wp, g, c, subs, px + 7, py + 1, px + p.w - 1) {
                        focus_at = Some(at);
                    }
                }
                Part::Frame(t, _) => dlg::group(g, px, py, p.w, p.h, t),
                Part::Group(c, t, subs) => {
                    let Some(k) = find(c) else { continue };
                    dlg::group(g, px, py, p.w, p.h, &if open.is_none() { format!("{c}. {}", dlg::marked(t, &self.items[k])) } else { dlg::unnumbered(t) });
                    // (the focus: on the title of the frame)
                    if k == self.focus && open.is_none() {
                        dlg::label(g, px + 5, py, t, true);
                        focus_at = Some((px + 5, py));
                    }
                    wp.hit(py, px + 1, px + p.w - 1, crate::ui::HitAction::Select(ITEM_HIT + k));
                    if let Some(at) = self.entries_at(wp, g, c, subs, px + 5, py + 1, px + p.w - 1) {
                        focus_at = Some(at);
                    }
                }
                Part::Item(c) => {
                    let Some(k) = find(c) else { continue };
                    let cx = px + 5;
                    if open.is_none() {
                        g.text(px + 2, py, &format!("{c}. "), dlg::MN);
                        dlg::label(g, cx, py, &self.items[k], k == self.focus);
                    } else {
                        g.text_mn(cx, py, &self.items[k], dlg::BOX, dlg::BOX);
                    }
                    if k == self.focus && open.is_none() {
                        focus_at = Some((cx, py));
                    }
                    wp.hit(py, px + 1, px + p.w - 1, crate::ui::HitAction::Select(ITEM_HIT + k));
                }
                _ => {}
            }
        }
        let by = y + h - 2;
        // (the buttons of the real box: OK and Cancel, Close, or Cancel)
        let on_button = self.focus >= self.items.len() && open.is_none();
        let mut at = (bx + w - 10, by);
        match buttons62(title) {
            Buttons::OkCancel => {
                crate::dlg::ok_cancel(wp, g, bx, w, by, on_button && self.focus != CANCEL_FOCUS, on_button && self.focus == CANCEL_FOCUS, Input::Func(crate::keys::Func::Exit));
                if self.focus != CANCEL_FOCUS {
                    at = (bx + w - 18, by);
                }
            }
            Buttons::Close => {
                crate::dlg::button(wp, g, bx + w - 10, by, "Close", on_button, Input::Func(crate::keys::Func::Exit));
                at = (bx + w - 9, by);
            }
            Buttons::Cancel => {
                crate::dlg::button(wp, g, bx + w - 11, by, "Cancel", on_button, Input::Func(crate::keys::Func::Cancel));
            }
        }
        // (6.2's Graphics box: Retrieve Image, Shift-F10, at the left)
        if title == "Graphics" {
            crate::dlg::key_button(wp, g, bx + 2, by, "Retrieve ~Image...", "Shft+F10", false, Some(crate::ui::HitAction::Input(Input::Func(Func::Retrieve))));
        }
        g.cursor = focus_at.or(Some(at));
        true
    }

    /// The entries of the group or list of key `c`, from column `x`, line
    /// `y` on (`end`: the column of its right frame line).  Open, each with
    /// its number and letter, the one with the focus in reverse (its place
    /// returned); else plain.  A click on an entry chooses it.
    #[allow(clippy::too_many_arguments)]
    fn entries_at(&self, wp: &Wp, g: &mut Grid, c: char, subs: &[crate::dlg::Entry], x: usize, y: usize, end: usize) -> Option<(usize, usize)> {
        use crate::dlg;
        let open = self.open.filter(|o| o.key == c);
        let mut at = None;
        // (entries in two columns: the second from `split` on)
        let split = split62(&self.title62, c).filter(|&s| s < subs.len());
        let cw = split.map_or(0, |s| subs[..s].iter().map(|e| dlg::width(e.1)).max().unwrap_or(0) + 5);
        for (n, e) in subs.iter().enumerate() {
            let (x, r, end) = match split {
                Some(s) if n >= s => (x + cw, y + n - s, end),
                Some(_) => (x, y + n, (x + cw).saturating_sub(4)),
                None => (x, y + n, end),
            };
            // (what this program does not have: dim, without the mouse)
            if e.0 == '-' {
                let st = dlg::dim();
                if open.is_some() {
                    g.text(x - 3, r, &format!("{}. ", n + 1), st);
                }
                g.text_mn(x, r, e.1, st, st);
                continue;
            }
            if let Some(o) = open {
                g.text(x - 3, r, &format!("{}. ", n + 1), dlg::MN);
                dlg::label(g, x, r, e.1, o.at == n);
                if o.at == n {
                    at = Some((x, r));
                }
            } else {
                g.text_mn(x, r, e.1, dlg::BOX, dlg::BOX);
            }
            wp.hit(r, x.saturating_sub(4), end, crate::ui::HitAction::Select(ENTRY_HIT + Self::group_index(c) * 64 + n));
        }
        at
    }

    /// A number for the group of key `c` in `HitAction::Select` (its key
    /// as a digit or letter, 0..36).
    fn group_index(c: char) -> usize {
        c.to_digit(36).unwrap_or(0) as usize
    }

    /// The 6.x box: entry `n` of the group of key `c` chosen (`dlg::Open`):
    /// the box of the group's item, with the entry's key pressed in it.
    fn choose_entry(&mut self, wp: &mut Wp, c: char, n: usize) -> Outcome {
        let Some(e) = crate::dlg::entries(&self.title62, c).get(n).copied() else { return Outcome::Keep };
        if e.0 == '-' {
            return Outcome::Keep;
        }
        // (an entry that presses several keys in the box of its group)
        if let Some(keys) = crate::dlg::chain(&self.title62, n).filter(|_| e.0 == '+') {
            let Some(k) = (0..self.items.len()).find(|&k| self.key_of(k) == c) else { return Outcome::Keep };
            let Some(cb) = self.on_pick.take() else { return Outcome::Close };
            let Some(mut s) = cb(wp, k) else { return Outcome::Close };
            let mut keys: Vec<char> = keys.chars().collect();
            let last = keys.pop().unwrap_or(' ');
            for ch in keys {
                match s.input(wp, &Input::Char(ch)) {
                    Outcome::Replace(n) => s = n,
                    Outcome::Push(n) => {
                        wp.push(s);
                        s = n;
                    }
                    Outcome::Keep => {}
                    o => return o,
                }
            }
            return match s.input(wp, &Input::Char(last)) {
                Outcome::Keep => {
                    wp.push(s);
                    Outcome::Close
                }
                Outcome::Push(n) => {
                    wp.push(s);
                    wp.push(n);
                    Outcome::Close
                }
                Outcome::Replace(n) => {
                    wp.push(n);
                    Outcome::Close
                }
                o => o,
            };
        }
        self.open_box(wp, c, e.0)
    }

    /// The box the item of key `c` opens, with `key` pressed in it (`' '`:
    /// none), in place of this one (`dlg::run_entry`).
    fn open_box(&mut self, wp: &mut Wp, c: char, key: char) -> Outcome {
        let Some(k) = (0..self.items.len()).find(|&k| self.key_of(k) == c) else { return Outcome::Keep };
        let Some(cb) = self.on_pick.take() else { return Outcome::Close };
        match cb(wp, k) {
            Some(s) => crate::dlg::run_entry(wp, s, key, false),
            None => Outcome::Close,
        }
    }

    fn mnemonic(item: &str) -> Option<char> {
        crate::grid::marked(item)
    }
}

/// `HitAction::Select` of an entry of a group of a `MenuLine` in bands
/// (group × 64 + entry), and of an item there (+ item).
const ENTRY_HIT: usize = 1 << 21;
const ITEM_HIT: usize = 1 << 22;

/// The groups of a 6.2 box whose entries stand in two columns (box
/// title, group key, the first entry of the second column): Mark, 1 Mark
/// Text (Index, ToA | Cross-Reference).
const SPLIT62: [(&str, char, usize); 1] = [("Mark", '1', 3)];

/// The groups of a 6.2 box that 6.2 sets wider than their entries (box
/// title, group key, width of the entries' column), as measured on the
/// real 6.2: Graphics, 55 columns wide, its line between the columns
/// where 6.2 has it.
const WIDTH62: [(&str, char, usize); 3] = [("Graphics", '1', 17), ("Graphics", '2', 17), ("Graphics", '3', 19)];

fn width62(title: &str, c: char) -> usize {
    WIDTH62.iter().find(|w| w.0 == title && w.1 == c).map_or(0, |w| w.2)
}

fn split62(title: &str, c: char) -> Option<usize> {
    SPLIT62.iter().find(|s| s.0 == title && s.1 == c).map(|s| s.2)
}

/// `MenuLine::focus` on the Cancel button of a box with OK and Cancel.
const CANCEL_FOCUS: usize = usize::MAX - 1;

/// The buttons of a box in bands, as the real 6.2 box has them.
#[derive(Clone, Copy, PartialEq)]
enum Buttons {
    OkCancel,
    Close,
    Cancel,
}

/// The buttons of the 6.2 box `title`: Columns/Tables, Notes and Mark have
/// OK and Cancel, Graphics Close, the rest (Window) Cancel.  Nothing is
/// changed in these boxes themselves (what they open does the work), so
/// OK and Cancel both close them.
fn buttons62(title: &str) -> Buttons {
    match title {
        "Columns/Tables" | "Notes" | "Mark" => Buttons::OkCancel,
        "Graphics" => Buttons::Close,
        _ => Buttons::Cancel,
    }
}

thread_local! {
    /// The keys being given come from the mouse wheel (`Wp::mouse`).
    pub static WHEEL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// An Alt-letter a 5.1 menu did not take (see `leaves_51`): the
    /// program plays its macro once the key is through (`Wp::input_screen`).
    pub static ALT_IN_MENU: std::cell::Cell<Option<char>> = const { std::cell::Cell::new(None) };
}

/// Runs `f` with the keys it gives counted as the mouse wheel's (see
/// `leaves_51`).
pub fn from_wheel<R>(f: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            WHEEL.with(|w| w.set(self.0));
        }
    }
    let _back = Back(WHEEL.with(|w| w.replace(true)));
    f()
}

/// The 5.1 interface: a key that leaves a menu when it is none of its
/// choices, as in 5.1 (measured: Space, a letter, an arrow, the menu's own
/// function key and any other function key leave a menu line or a
/// full-screen menu, and nothing else happens with the key).  Not the keys
/// that are no keys of 5.1 (the menu bar, the program's own commands).
pub fn leaves_51(i: &Input) -> bool {
    // (the arrows the mouse wheel sends are no keys pressed: a menu with
    // nothing to scroll stays as it was, as in 2.0.10)
    if crate::dlg::on() || WHEEL.with(|w| w.get()) {
        return false;
    }
    match i {
        Input::Char(_) => true,
        // (5.1, measured: an Alt-letter in a menu plays its macro, whose keys
        // go to the menu; without the macro an error, and the menu stays)
        Input::Func(Func::AltLetter(c)) => {
            ALT_IN_MENU.with(|a| a.set(Some(*c)));
            false
        }
        Input::Func(Func::Other(_) | Func::MenuBar | Func::Keyboard | Func::MacroCommands | Func::Help | Func::Compose | Func::CloseWindow) => false,
        Input::Func(_) => true,
    }
}

impl Screen for MenuLine {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    /// The 6.x box in bands: a click on an item (as its key, the open
    /// group closed) or on an entry of a group (chosen).
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if let Some(k) = n.checked_sub(ITEM_HIT) {
            if k < self.items.len() {
                self.open = None;
                let key = self.key_of(k);
                return self.input(wp, &Input::Char(key));
            }
            return Outcome::Keep;
        }
        let Some(n) = n.checked_sub(ENTRY_HIT) else { return Outcome::Keep };
        match (0..self.items.len()).map(|k| self.key_of(k)).find(|&c| Self::group_index(c) == n / 64) {
            Some(c) => self.choose_entry(wp, c, n % 64),
            None => Outcome::Keep,
        }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x box in bands: a group open in place takes the keys of its entries
        if let Some(mut o) = self.open.filter(|_| crate::dlg::on()) {
            let entries = crate::dlg::entries(&self.title62, o.key);
            // (the letter of the group again, where no entry has it: the
            // box of the group, as the menu bar opens it)
            if let Input::Char(ch) = i {
                let lc = ch.to_ascii_lowercase();
                let item = (0..self.items.len()).find(|&k| self.key_of(k) == o.key);
                if lc.is_alphabetic() && item.is_some_and(|k| Self::mnemonic(&self.items[k]) == Some(lc)) && !entries.iter().any(|e| crate::dlg::mnemonic(e.1) == Some(lc)) {
                    return self.open_box(wp, o.key, ' ');
                }
            }
            match o.input(i, entries) {
                crate::dlg::InGroup::Keep => {
                    self.open = Some(o);
                    return Outcome::Keep;
                }
                crate::dlg::InGroup::Choose(n) => return self.choose_entry(wp, o.key, n),
                crate::dlg::InGroup::Leave(_) => self.open = None,
                crate::dlg::InGroup::Shut => {
                    self.open = None;
                    return Outcome::Keep;
                }
                crate::dlg::InGroup::Pass => {}
            }
        }
        // the 6.x box: Tab and the arrows move the focus, Enter acts on it
        if crate::dlg::on() {
            // (6.2's Graphics box: Shift-F10 Retrieve Image)
            if *i == Input::Func(Func::Retrieve) && self.title62 == "Graphics" && self.draws_bands(wp) {
                crate::gboxdlg::retrieve_image(wp);
                return Outcome::Close;
            }
            if let Some(fwd) = crate::dlg::focus_step(i) {
                let mut places = self.order62();
                places.push(usize::MAX);
                if buttons62(&self.title62) == Buttons::OkCancel && self.draws_bands(wp) {
                    places.push(CANCEL_FOCUS);
                }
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
            Input::Char(c) if !crate::dlg::on() && self.also.is_some_and(|a| a.0 == *c) => self.also.map(|a| a.1),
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
        // 5.1: a key that is no choice leaves the menu line and is spent
        // there (Space, the feature's own function key, a letter, an arrow)
        let pick = match pick {
            None if leaves_51(i) => Some(usize::MAX),
            p => p,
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
            // (6.x, a group of a box in bands: it opens in place)
            Some(k) if crate::dlg::on() && self.open.is_none() && !crate::dlg::entries(&self.title62, self.key_of(k)).is_empty() && self.draws_bands(wp) => {
                let key = self.key_of(k);
                let at = self.start_in.filter(|s| s.0 == key).map_or(0, |s| s.1);
                self.open = Some(crate::dlg::Open { key, at });
                self.focus = k;
                Outcome::Keep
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
        // (tests: the keys of the choices, in both interfaces)
        #[cfg(test)]
        {
            let title = if self.title62.is_empty() || !crate::dlg::on() { self.prefix.trim().trim_end_matches(':') } else { self.title62.as_str() };
            crate::dlg::note_answers(title, (0..self.items.len()).map(|k| crate::dlg::answer(self.key_of(k), &self.items[k])).collect(), (0..self.items.len()).map(|k| self.key_of(k)).collect());
        }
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
        let len = |it: &String| crate::grid::width(it) + 4;
        let total = self.prefix.chars().count() + self.items.iter().map(len).sum::<usize>() + self.word.map_or(0, |w| w.1.len() + 1) + 3;
        let mut row = if total > g.cols { g.rows - 2 } else { g.rows - 1 };
        let st = wp.theme.normal;
        let hi = wp.mnemonic_style();
        g.fill_row(row, 0, g.cols, ' ', st);
        if let (Some(l), true) = (&self.above, row > 1) {
            g.fill_row(row - 1, 0, g.cols, ' ', st);
            g.text(0, row - 1, l, st);
        }
        // (a prefix may hold a name, as LETTER~1.DOC: as it is; the one with a
        // choice in it, `R ~Run Merge; `, with its letters)
        let mut c = if self.prefix_menu { g.text_menu(0, row, &self.prefix, st, wp.theme.bold) } else { g.text(0, row, &self.prefix, wp.theme.bold) };
        for (k, it) in self.items.iter().enumerate() {
            if c + len(it) + 4 > g.cols && row + 1 < g.rows {
                row += 1;
                g.fill_row(row, 0, g.cols, ' ', st);
                c = 0;
            }
            if let Some((_, w)) = self.word.filter(|w| w.0 == k) {
                c = g.text(c, row, &format!("{w} "), wp.theme.bold);
            }
            let c0 = c;
            c = g.text(c, row, &format!("{} ", k + 1), wp.theme.bold);
            c = g.text_mn(c, row, it, st, hi);
            let key = char::from_digit((k + 1) as u32 % 10, 10).unwrap_or('0');
            wp.hit(row, c0, c, crate::ui::HitAction::Input(Input::Char(key)));
            if k + 1 < self.items.len() {
                c = g.text(c, row, "; ", st);
            }
        }
        c = g.text(c, row, ": ", st);
        g.text(c, row, &self.default, wp.theme.bold);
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
    // (View Document under Print zooms with Ctrl-+ and the wheel: issue 23)
    fn zoom(&mut self, wp: &mut Wp, delta: i32) -> bool {
        self.0.zoom(wp, delta)
    }
    fn wheel(&mut self, wp: &mut Wp, n: i32) -> bool {
        self.0.wheel(wp, n)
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
