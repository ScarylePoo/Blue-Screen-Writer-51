//! The Speller of the 6.x interface: the box Speller (1 Word, 2 Page,
//! 3 Document, 4 From Cursor, 5 Look Up Word, 6 Supplemental Dictionary)
//! and the box Word Not Found under the text (1 Skip Once, 2 Skip in this
//! Document, 3 Add to Dictionary, 4 Edit Word, 5 Look Up, 6 Ignore
//! Numbers, 7 Replace Word, 8 Select Dictionary).

use super::*;
use crate::dlg;
use crate::ui::HitAction;

/// Rows of the list of suggestions, and its columns: A–X as in 5.1.
const LIST_ROWS: usize = 8;
const LIST_COLS: usize = PER_PAGE / LIST_ROWS;
/// Height of the box under the text.
const LOWER: usize = LIST_ROWS + 7;

const MENU: [(char, &str); 9] = [
    ('1', "~Word"),
    ('2', "~Page"),
    ('3', "~Document"),
    ('4', "~From Cursor"),
    ('5', "~Look Up Word..."),
    ('6', "~Edit Supplemental Dictionary..."),
    ('C', "~Count Words"),
    ('N', "La~nguage..."),
    ('G', "~Grammar..."),
];
/// The number of choices of the Speller box (its Close button comes next).
pub(super) const MENU62: usize = MENU.len();
const NOT_FOUND: [&str; 8] = ["Skip Once", "Skip in this Document", "Add to Dictionary", "Edit Word", "Look Up...", "Ignore Numbers", "Replace Word", "Select Dictionary..."];
const DOUBLE: [(char, &str); 4] = [('1', "Skip"), ('3', "Delete 2nd Word"), ('4', "Edit Word"), ('5', "Disable Double Word Checking")];
const CASE: [(char, &str); 4] = [('1', "Skip"), ('3', "Replace Word"), ('4', "Edit Word"), ('5', "Disable Case Checking")];

/// The choices of the Speller box that can do nothing now, as 6.2 shows
/// them dim: with no word in the document 1 to 4 and C Count Words, with
/// none at or after the cursor 1 Word and 4 From Cursor.
fn menu_off(wp: &Wp) -> Vec<char> {
    let e = wp.ed_ref();
    let (els, len) = (&e.doc.els, e.doc.els.len());
    if next_word(els, 0, len).is_none() {
        vec!['1', '2', '3', '4', 'C']
    } else if next_word(els, word_start(els, e.cursor), len).is_none() {
        vec!['1', '4']
    } else {
        Vec::new()
    }
}

/// Which lower box a state of the Speller shows (for its focus): 1 Word
/// Not Found, 2 Double Word, 3 Irregular Case, 4 Look Up Word (also the
/// field at the foot of Word Not Found), 5 Select Dictionary; 0 none.
pub(super) fn low_code(st: &St) -> u8 {
    match st {
        St::NotFound => 1,
        St::Double => 2,
        St::Case(_) => 3,
        St::Ask(Ask::LookUp, _) => 4,
        St::Lang => 5,
        _ => 0,
    }
}

/// The places of the focus of a lower box, and where it starts: Word Not
/// Found the suggestions, the eight choices, Cancel; Double Word and
/// Irregular Case the four choices, Cancel; Look Up Word the field and
/// Close (Cancel); Select Dictionary the dictionaries and Cancel (there).
fn low_places(code: u8) -> (usize, usize) {
    match code {
        1 => (NOT_FOUND.len() + 2, 0),
        2 | 3 => (DOUBLE.len() + 1, 0),
        4 => (2, 0),
        _ => (langs().len() + 1, langs().len()),
    }
}

impl Spell {
    /// The focus of the lower box shown now.
    fn low_focus(&self) -> crate::dlg::Focus {
        let code = low_code(&self.st);
        if self.low_for == code { self.low } else { crate::dlg::Focus::new(low_places(code).1) }
    }

    /// A key of the focus of a lower box: Tab and Shift-Tab go round; away
    /// from the suggestions and the field Up and Down move it too (Left and
    /// Right stay Edit Word, as in 5.1; in Select Dictionary and Look Up
    /// Word they move it as well); Enter or Space presses what has it.
    /// Some: the key it stands for (or `None` inside: moved).
    fn low_key(&mut self, i: &Input) -> Option<Option<Input>> {
        let code = low_code(&self.st);
        if code == 0 {
            return None;
        }
        let (n, start) = low_places(code);
        if self.low_for != code {
            self.low_for = code;
            self.low = crate::dlg::Focus::new(start);
        }
        let at = self.low.at;
        let typing = matches!(code, 1 | 4) && at == 0;
        let steps = match code {
            1..=3 => matches!(i, Input::Func(Func::Up | Func::Down)),
            _ => dlg::focus_step(i).is_some(),
        };
        if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || !typing && steps {
            let off = if code == 1 { self.not_found_off() } else { Vec::new() };
            for _ in 0..n {
                self.low.key(i, n);
                let a = self.low.at;
                if !(1..=NOT_FOUND.len()).contains(&a) || !off.contains(&char::from(b'0' + a as u8)) {
                    break;
                }
            }
            return Some(None);
        }
        if typing || !matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            return None;
        }
        let cancel = Input::Func(Func::Cancel);
        Some(Some(match code {
            1 if at <= NOT_FOUND.len() => Input::Char(char::from(b'0' + at as u8)),
            2 if at < DOUBLE.len() => Input::Char(DOUBLE[at].0),
            3 if at < CASE.len() => Input::Char(CASE[at].0),
            5 if at < langs().len() => Input::Char(lang_key(at)),
            _ => cancel,
        }))
    }

    /// A key in the 6.x interface: the key of 5.1 that does the same, or
    /// `None` when it was done here.
    pub(super) fn key62(&mut self, wp: &mut Wp, i: &Input) -> Option<Input> {
        match self.low_key(i) {
            Some(None) => return None,
            Some(Some(k)) => return self.key62(wp, &k),
            None => {}
        }
        let same = || Some(i.clone());
        let shown = self.list.len().saturating_sub(self.page * PER_PAGE).min(PER_PAGE);
        // the Speller box: Tab and the arrows move the focus, Enter acts on it
        if self.st == St::Menu {
            if self.focus62.key(i, MENU62 + 1) {
                return None;
            }
            if *i == Input::Func(Func::Enter) && self.focus62.at < MENU62 {
                return self.key62(wp, &Input::Char(MENU[self.focus62.at].0));
            }
        }
        match (&self.st, i) {
            // (a choice shown dim does nothing)
            (St::Menu, Input::Char(c)) if menu_off(wp).contains(&c.to_ascii_uppercase()) => None,
            (St::NotFound, Input::Char(c)) if self.not_found_off().contains(c) => None,
            (St::Menu, Input::Char(c)) => match c.to_ascii_lowercase() {
                '4' | 'f' => {
                    self.begin(wp, Kind::FromCursor);
                    None
                }
                'c' => Some(Input::Char('6')),
                'n' => Some(Input::Char('7')),
                '7' => None,
                _ => same(),
            },
            // the arrows choose a suggestion for 7 Replace Word
            (St::NotFound, Input::Func(Func::Down)) => {
                self.sel = (self.sel + 1).min(shown.saturating_sub(1));
                None
            }
            (St::NotFound, Input::Func(Func::Up)) => {
                self.sel = self.sel.saturating_sub(1);
                None
            }
            (St::NotFound, Input::Func(Func::Enter)) => {
                self.sel = 0;
                same()
            }
            (St::NotFound, Input::Char(c)) => match c {
                '3' => {
                    if let Some(w) = &self.word {
                        let t = w.text.clone();
                        self.chk.add(&t);
                    }
                    self.advance(wp);
                    None
                }
                '5' => {
                    self.back = Box::new(St::NotFound);
                    self.st = St::Ask(Ask::LookUp, self.word.as_ref().map(|w| w.text.clone()).unwrap_or_default());
                    None
                }
                '6' => {
                    self.chk.ignore_numbers = true;
                    if self.word.as_ref().is_some_and(|w| has_digit(&w.text)) {
                        self.advance(wp);
                    }
                    None
                }
                '7' => {
                    match self.list.get(self.page * PER_PAGE + self.sel).cloned() {
                        Some(w) => self.replace(wp, &w),
                        None => self.msg = Some("No suggestion to replace the word with — 4 Edit Word".into()),
                    }
                    None
                }
                '8' => {
                    self.back = Box::new(St::NotFound);
                    self.st = St::Lang;
                    None
                }
                '9' | '0' => None,
                _ => same(),
            },
            _ => same(),
        }
    }

    /// The text in the upper part of the screen, the word marked; returns
    /// the first row of the box under it.
    fn upper(&self, wp: &Wp, g: &mut Grid) -> usize {
        let y = g.rows - LOWER;
        let (focus, hl) = match &self.word {
            Some(w) => (w.start(), w.idx.clone()),
            None => (wp.ed_ref().cursor, vec![]),
        };
        g.cursor = draw_doc(wp, g, y, focus, &hl);
        y
    }

    /// The words of the list, A to X, in a box at (x, y), `w` wide.
    fn words62(&self, wp: &Wp, g: &mut Grid, x: usize, y: usize, w: usize, pick: bool) {
        for r in y..y + LIST_ROWS + 2 {
            let (l, m, e) = if r == y { ('┌', '─', '┐') } else if r == y + LIST_ROWS + 1 { ('└', '─', '┘') } else { ('│', ' ', '│') };
            g.fill_row(r, x, x + w, m, dlg::BOX);
            g.put(x, r, l, dlg::BOX);
            g.put(x + w - 1, r, e, dlg::BOX);
        }
        let colw = (w - 2) / LIST_COLS;
        for (k, word) in self.list.iter().skip(self.page * PER_PAGE).take(PER_PAGE).enumerate() {
            let (cx, cy) = (x + 2 + (k / LIST_ROWS) * colw, y + 1 + k % LIST_ROWS);
            let letter = (b'A' + k as u8) as char;
            let chosen = pick && k == self.sel;
            let c = g.text(cx, cy, &format!("{letter}."), if chosen { dlg::SEL } else { dlg::MN });
            let e = g.text(c, cy, &format!(" {}", truncate(word, colw.saturating_sub(4))), if chosen { dlg::SEL } else { dlg::BOX });
            if pick {
                wp.hit(cy, cx, e, HitAction::Input(Input::Char(letter)));
            }
        }
        if self.list.len() > PER_PAGE {
            g.text(x + 2, y + LIST_ROWS + 1, " Enter: more words ", dlg::BOX);
        }
    }

    /// The choices of Word Not Found that can do nothing now: 7 Replace
    /// Word without a suggestion, 6 Ignore Numbers when they are ignored.
    fn not_found_off(&self) -> Vec<char> {
        let mut off = Vec::new();
        if self.chk.ignore_numbers {
            off.push('6');
        }
        if self.list.len() <= self.page * PER_PAGE {
            off.push('7');
        }
        off
    }

    /// Numbered choices one below the other; each can be chosen with the
    /// mouse, but those in `off`, which can do nothing now: dim.
    /// The choice `focus` has the focus.
    fn choices(wp: &Wp, g: &mut Grid, x: usize, y: usize, items: &[(char, &str)], off: &[char], focus: Option<usize>) {
        for (k, (key, label)) in items.iter().enumerate() {
            if off.contains(key) {
                dlg::choice_off(g, x, y + k, *key, label);
                continue;
            }
            let c = g.text(x, y + k, &format!("{key}. "), dlg::MN);
            let e = dlg::label(g, c, y + k, label, focus == Some(k));
            wp.hit(y + k, x, e, HitAction::Input(Input::Char(key.to_ascii_lowercase())));
        }
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let lang = lang_info(&self.chk.lang);
        let asking_word = matches!(&self.st, St::Ask(Ask::LookUp, _)) && *self.back == St::NotFound;
        match &self.st {
            // under the text: the word, its suggestions, the choices
            St::NotFound | St::Double | St::Case(_) | St::Ask(Ask::LookUp, _) if !matches!(self.st, St::Ask(..)) || asking_word => {
                let y = self.upper(wp, g);
                let title = match &self.st {
                    St::Double => "Double Word",
                    St::Case(_) => "Irregular Case",
                    _ => "Word Not Found",
                };
                dlg::frame(g, 0, y, g.cols, LOWER, title);
                let word = self.word.as_ref().map(|w| w.text.clone()).unwrap_or_default();
                let c = g.text(2, y + 1, "Word: ", dlg::BOX);
                g.text(c, y + 1, &truncate(&word, g.cols / 2), dlg::MN);
                let l = format!("Dictionary: {}", lang.shown());
                g.text(g.cols.saturating_sub(l.chars().count() + 3), y + 1, &l, dlg::BOX);
                let side = 30;
                let lw = g.cols.saturating_sub(side + 4);
                let cx = lw + 5;
                let fo = self.low_focus();
                let mut cursor = None;
                match &self.st {
                    St::Double => {
                        Self::choices(wp, g, 3, y + 3, &DOUBLE, &[], Some(fo.at));
                        cursor = (fo.at < DOUBLE.len()).then_some((6, y + 3 + fo.at));
                    }
                    St::Case(fix) => {
                        let c = g.text(3, y + 2, "Replace with: ", dlg::BOX);
                        g.text(c, y + 2, fix, dlg::MN);
                        Self::choices(wp, g, 3, y + 4, &CASE, &[], Some(fo.at));
                        cursor = (fo.at < CASE.len()).then_some((6, y + 4 + fo.at));
                    }
                    _ => {
                        g.text(2, y + 2, "Suggestions:", dlg::BOX);
                        self.words62(wp, g, 2, y + 3, lw, true);
                        let items: Vec<(char, &str)> = NOT_FOUND.iter().enumerate().map(|(k, l)| ((b'1' + k as u8) as char, *l)).collect();
                        let at = if self.st == St::NotFound { fo.at } else { 0 };
                        Self::choices(wp, g, cx, y + 3, &items, &self.not_found_off(), at.checked_sub(1));
                        if (1..=NOT_FOUND.len()).contains(&at) {
                            cursor = Some((cx + 3, y + 2 + at));
                        }
                    }
                }
                let by = y + LOWER - 2;
                if let St::Ask(_, t) = &self.st {
                    let c = g.text(3, by, "Word or Word Pattern: ", dlg::BOX);
                    let e = g.text(c, by, t, dlg::BTN);
                    g.put(e, by, ' ', dlg::BTN);
                    g.cursor = Some((e, by));
                } else if let Some(m) = &self.msg {
                    g.text(3, by, &truncate(m, g.cols.saturating_sub(16)), dlg::BOX);
                }
                // (Cancel: the last place of the focus)
                let cancel = fo.at + 1 == low_places(low_code(&self.st)).0;
                dlg::button(wp, g, g.cols.saturating_sub(12), by, "Cancel", cancel, Input::Func(Func::Cancel));
                if cancel {
                    cursor = Some((g.cols.saturating_sub(11), by));
                }
                if let Some(c) = cursor {
                    g.cursor = Some(c);
                }
            }
            // 5 Look Up Word from the Speller box: the pattern and what it found
            St::Ask(Ask::LookUp, t) => {
                let y = self.upper(wp, g);
                dlg::frame(g, 0, y, g.cols, LOWER, "Look Up Word");
                let c = g.text(3, y + 1, "Word or Word Pattern: ", dlg::BOX);
                let e = g.text(c, y + 1, t, dlg::BTN);
                g.put(e, y + 1, ' ', dlg::BTN);
                g.text(3, y + 2, self.msg.as_deref().unwrap_or("* stands for any letters, ? for one letter"), dlg::BOX);
                self.words62(wp, g, 2, y + 3, g.cols - 4, false);
                let close = self.low_focus().is(1);
                dlg::button(wp, g, g.cols.saturating_sub(11), y + LOWER - 2, "Close", close, Input::Func(Func::Cancel));
                g.cursor = Some(if close { (g.cols.saturating_sub(10), y + LOWER - 2) } else { (e, y + 1) });
            }
            St::Ask(Ask::SupName, t) => {
                let w = 70.min(g.cols);
                let (x, y) = dlg::place(g, w, 5);
                dlg::frame(g, x, y, w, 5, "Supplemental Dictionary");
                let c = g.text(x + 3, y + 2, "Filename: ", dlg::BOX);
                g.fill_row(y + 2, c, x + w - 3, ' ', dlg::BTN);
                let n = t.chars().count();
                let room = (x + w - 4).saturating_sub(c);
                let e = g.text(c, y + 2, &t.chars().skip(n.saturating_sub(room)).collect::<String>(), dlg::BTN);
                g.cursor = Some((e, y + 2));
            }
            St::Lang => {
                let per = langs().len().div_ceil(2).max(1);
                let (w, h) = (60.min(g.cols), per + 5);
                let (x, y) = dlg::place(g, w, h);
                dlg::frame(g, x, y, w, h, "Select Dictionary");
                let fo = self.low_focus();
                g.cursor = Some((x + w - 10, y + h - 2));
                for (k, l) in langs().iter().enumerate() {
                    let (cx, cy) = (x + 3 + (k / per) * ((w - 6) / 2), y + 1 + k % per);
                    let c = g.text(cx, cy, &format!("{}. ", lang_key(k)), dlg::MN);
                    let e = dlg::label(g, c, cy, &truncate(&l.shown(), (w - 6) / 2 - 4).replace('~', ""), fo.is(k));
                    wp.hit(cy, cx, e, HitAction::Input(Input::Char(lang_key(k))));
                    if fo.is(k) {
                        g.cursor = Some((c, cy));
                    }
                }
                dlg::button(wp, g, x + w - 11, y + h - 2, "Cancel", fo.is(langs().len()), Input::Func(Func::Cancel));
            }
            St::Done(n) => {
                let (w, h) = (40.min(g.cols), 6);
                let (x, y) = dlg::place(g, w, h);
                dlg::frame(g, x, y, w, h, "Speller");
                g.text(x + 3, y + 2, &format!("Word count: {n}"), dlg::BOX);
                dlg::buttons(wp, g, x + w - 1, y + h - 2, &[dlg::Btn::key("OK", true, Input::Func(Func::Enter))]);
                g.cursor = Some((x + w - 9, y + h - 2));
            }
            // the Speller box
            _ => {
                let (w, h) = (42.min(g.cols), MENU.len() + 6);
                let (x, y) = dlg::place(g, w, h);
                dlg::frame(g, x, y, w, h, "Speller");
                Self::choices(wp, g, x + 4, y + 2, &MENU, &menu_off(wp), Some(self.focus62.at));
                // (the language the dictionary is for)
                g.text(x + 20, y + 2 + 7, &truncate(&lang.shown(), w.saturating_sub(23)), dlg::BOX);
                let by = y + h - 2;
                if let Some(m) = &self.msg {
                    g.text(x + 2, by - 1, &truncate(m, w.saturating_sub(4)), dlg::BOX);
                }
                dlg::key_button(wp, g, x + 3, by, "Setup...", "Shft+F1", false, Some(HitAction::Input(Input::Func(Func::Setup))));
                dlg::button(wp, g, x + w - 10, by, "Close", self.focus62.is(MENU62), Input::Func(Func::Exit));
                g.cursor = Some(if self.focus62.at < MENU62 { (x + 7, y + 2 + self.focus62.at) } else { (x + w - 9, by) });
            }
        }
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

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn f(wp: &mut Wp, func: Func) {
        wp.input(Input::Func(func));
    }

    fn text(wp: &Wp) -> String {
        let d = &wp.ed_ref().doc;
        d.plain_text(0, d.len())
    }

    /// The 6.2 interface with `doc` typed, the cursor at its start, and Ctrl-F2.
    /// `None` when the English dictionary is not installed.
    fn speller(doc: &str) -> Option<Wp> {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        dictionary("US").ok()?;
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        keys(&mut wp, doc);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Spell);
        Some(wp)
    }

    #[test]
    fn the_boxes_of_6_2() {
        let Some(mut wp) = speller("This is tesst text with a numbrr 4you.") else { return };
        let s = screen(&wp);
        for w in ["═ Speller ═", "1. Word", "2. Page", "3. Document", "4. From Cursor", "5. Look Up Word...", "6. Edit Supplemental Dictionary...", "Setup... Shft+F1", "C. Count Words", "N. Language...", "G. Grammar...", " Close "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(s.contains("This is tesst text"), "the text stays on the screen\n{s}");
        // the language once: "English US", not "US English US"
        assert!(s.contains("N. Language...  English US") && !s.contains("US English"), "{s}");
        keys(&mut wp, "3");
        let s = screen(&wp);
        for w in ["═ Word Not Found ═", "Word: tesst", "Suggestions:", "1. Skip Once", "2. Skip in this Document", "3. Add to Dictionary", "4. Edit Word", "5. Look Up...", "6. Ignore Numbers", "7. Replace Word", "8. Select Dictionary...", " Cancel ", "A. "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(s.lines().next().unwrap().contains("This is tesst text"), "{s}");
        // 5.1 is what it was
        crate::dlg::set(false);
        let s = screen(&wp);
        assert!(s.contains("Not Found: 1 Skip Once; 2 Skip; 3 Add; 4 Edit; 5 Look Up; 6 Ignore Numbers: 0") && !s.contains("Word Not Found"), "{s}");
    }

    #[test]
    fn the_numbers_of_6_2_do_what_they_name() {
        // 3 Document; 7 replaces with the suggestion the arrows chose, a letter with that one
        let Some(mut wp) = speller("This is tesst text with a numbrr 4you.") else { return };
        keys(&mut wp, "3");
        let pick = |wp: &Wp, letter: char| {
            let s = screen(wp);
            let at = s.find(&format!("{letter}. ")).unwrap();
            s[at + 3..].split_whitespace().next().unwrap().to_string()
        };
        let (a, b) = (pick(&wp, 'A'), pick(&wp, 'B'));
        f(&mut wp, Func::Down);
        keys(&mut wp, "7");
        assert!(text(&wp).starts_with(&format!("This is {b} text")), "{}", text(&wp));
        assert_ne!(a, b);
        // the next word: 1 skips it once
        assert!(screen(&wp).contains("Word: numbrr"), "{}", screen(&wp));
        keys(&mut wp, "1");
        // a word with a number: 6 Ignore Numbers goes on, to the end
        assert!(screen(&wp).contains("Word: 4you"), "{}", screen(&wp));
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("Word count: 8"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(!wp.has_screens() && text(&wp).contains("numbrr 4you"));
        // 2 skips the word for the rest of the document; A replaces
        let Some(mut wp) = speller("A numbrr and a numbrr and tesst end.") else { return };
        keys(&mut wp, "32");
        assert!(screen(&wp).contains("Word: tesst"), "{}", screen(&wp));
        let a = pick(&wp, 'A');
        keys(&mut wp, "a");
        assert!(text(&wp).contains(&format!("and {a} end")), "{}", text(&wp));
        f(&mut wp, Func::Enter);
        // 4 Edit Word, F7 goes on
        let Some(mut wp) = speller("One numbrr here.") else { return };
        keys(&mut wp, "34");
        assert!(screen(&wp).contains("Spell Edit"), "{}", screen(&wp));
        f(&mut wp, Func::Del);
        keys(&mut wp, "x");
        f(&mut wp, Func::Exit);
        assert!(text(&wp).contains("xumbrr") && screen(&wp).contains("Word: xumbrr"), "{}", screen(&wp));
        // 5 Look Up: the words of a pattern become the suggestions
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("Word or Word Pattern: xumbrr"), "{}", screen(&wp));
        for _ in 0..6 {
            f(&mut wp, Func::Backspace);
        }
        keys(&mut wp, "numbe?");
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("B. number"), "{}", screen(&wp));
        f(&mut wp, Func::Down);
        keys(&mut wp, "7");
        assert!(text(&wp).contains("One number here"), "{}", text(&wp));
        f(&mut wp, Func::Enter);
        // 8 Select Dictionary: the box, and back to the word
        let Some(mut wp) = speller("One numbrr here.") else { return };
        keys(&mut wp, "38");
        assert!(screen(&wp).contains("═ Select Dictionary ═") && screen(&wp).contains("English US") && !screen(&wp).contains("US English"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("Word: numbrr"), "{}", screen(&wp));
        // Esc ends the check with the count
        f(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("Word count:"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        // the Speller box: 4 From Cursor starts at the cursor
        let Some(mut wp) = speller("Frstt and secnnd.") else { return };
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::WordRight);
        f(&mut wp, Func::Spell);
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("Word: secnnd"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::Enter);
        // 1 Word, 2 Page, 5 Look Up Word, 6 Supplemental Dictionary, C Count, N Language
        f(&mut wp, Func::Spell);
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("Word: secnnd"), "{}", screen(&wp));
        keys(&mut wp, "1");
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Spell);
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("Word: Frstt"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Spell);
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("═ Look Up Word ═"), "{}", screen(&wp));
        keys(&mut wp, "secon?");
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("A. second"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("═ Edit Supplemental Dictionary ═") && screen(&wp).contains("Document Dictionary"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        keys(&mut wp, "n");
        assert!(screen(&wp).contains("═ Select Dictionary ═"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("═ Speller ═"));
        keys(&mut wp, "7");
        assert!(screen(&wp).contains("═ Speller ═"), "7 is no choice of 6.2");
        keys(&mut wp, "c");
        assert!(screen(&wp).contains("Word count: 3"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn double_words_and_irregular_case_have_boxes_too() {
        let Some(mut wp) = speller("It is is here, and tHere it ends.") else { return };
        keys(&mut wp, "3");
        let s = screen(&wp);
        for w in ["═ Double Word ═", "Word: is", "1. Skip", "3. Delete 2nd Word", "4. Edit Word", "5. Disable Double Word Checking"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "3");
        assert!(text(&wp).starts_with("It is here"), "{}", text(&wp));
        let s = screen(&wp);
        for w in ["═ Irregular Case ═", "Word: tHere", "Replace with: There", "1. Skip", "3. Replace Word", "4. Edit Word", "5. Disable Case Checking"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "3");
        assert!(text(&wp).contains("and There it ends"), "{}", text(&wp));
        crate::dlg::set(false);
    }

    /// The lower boxes have the focus: Tab goes from the suggestions to
    /// the choices and Cancel, Up and Down along them there, Enter or
    /// Space presses; Look Up Word and Select Dictionary too.
    #[test]
    fn the_lower_boxes_have_the_focus() {
        let Some(mut wp) = speller("This is tesst text with tesst again.") else { return };
        let on = |wp: &Wp, s: &str| cell(wp, s).bg == dlg::SEL.bg;
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("═ Word Not Found ═"));
        // Tab: 1 Skip Once; Down: 2 Skip in this Document, Enter skips them all
        f(&mut wp, Func::Tab);
        assert!(on(&wp, "Skip Once"), "{}", screen(&wp));
        f(&mut wp, Func::Down);
        assert!(on(&wp, "Skip in this Document") && !on(&wp, "Skip Once"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(!screen(&wp).contains("Word: tesst"), "{}", screen(&wp));
        // Look Up Word of the Speller box: Tab to Close, Enter goes back
        let Some(mut wp) = speller("This is tesst text.") else { return };
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("═ Look Up Word ═"));
        f(&mut wp, Func::Tab);
        assert!(on(&wp, " Close "), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("═ Speller ═") && !screen(&wp).contains("Look Up Word ═"), "{}", screen(&wp));
        // Select Dictionary: on Cancel; Down goes round to the first, Up back
        keys(&mut wp, "n");
        assert!(on(&wp, " Cancel "), "{}", screen(&wp));
        f(&mut wp, Func::Down);
        assert!(!on(&wp, " Cancel "), "{}", screen(&wp));
        f(&mut wp, Func::Up);
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("═ Speller ═"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    /// The cell where `s` begins on the screen.
    fn cell(wp: &Wp, s: &str) -> crate::grid::Cell {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let t = screen(wp);
        let (r, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
        g.cells[r * g.cols + line[..line.find(s).unwrap()].chars().count()]
    }

    /// Issue #12: the choices that can do nothing now are dim, and their
    /// keys do nothing.
    #[test]
    fn choices_that_can_do_nothing_are_dim() {
        // no word in the document: 1 to 4 and C dim, 5 and 6 not
        let Some(mut wp) = speller("  ") else { return };
        for k in ["1. Word", "2. Page", "3. Document", "4. From Cursor", "C. Count Words"] {
            assert_eq!(cell(&wp, k).fg, dlg::dim().fg, "{k}\n{}", screen(&wp));
        }
        assert_eq!(cell(&wp, "5. Look Up").fg, dlg::MN.fg);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("═ Speller ═") && !screen(&wp).contains("Word count"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        // the cursor behind the last word: 1 Word and 4 From Cursor
        let Some(mut wp) = speller("Some words.  ") else { return };
        f(&mut wp, Func::Cancel);
        wp.ed().cursor = wp.ed_ref().doc.els.len();
        f(&mut wp, Func::Spell);
        assert_eq!(cell(&wp, "1. Word").fg, dlg::dim().fg, "{}", screen(&wp));
        assert_eq!(cell(&wp, "4. From Cursor").fg, dlg::dim().fg);
        assert_eq!(cell(&wp, "3. Document").fg, dlg::MN.fg);
        f(&mut wp, Func::Exit);
        // Word Not Found: 6 Ignore Numbers once they are ignored, 7 without a suggestion
        let Some(mut wp) = speller("One numbrr and xqzvxqj.") else { return };
        keys(&mut wp, "3");
        assert_eq!(cell(&wp, "7. Replace Word").fg, dlg::MN.fg, "{}", screen(&wp));
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("Word: xqzvxqj"), "{}", screen(&wp));
        let none = !screen(&wp).contains("A. ");
        assert_eq!(cell(&wp, "7. Replace Word").fg == dlg::dim().fg, none, "{}", screen(&wp));
        wp.input(Input::Func(Func::Cancel));
        // the focus: from Close, Down three times is 3 Document, Enter starts it
        let Some(mut wp) = speller("One numbrr here.") else { return };
        assert_eq!(cell(&wp, " Close ").bg, dlg::SEL.bg);
        for _ in 0..3 {
            f(&mut wp, Func::Down);
        }
        assert_eq!(cell(&wp, "Document").bg, dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("Word: numbrr"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Cancel));
        crate::dlg::set(false);
    }

    #[test]
    fn the_mouse_chooses_in_the_boxes_of_6_2() {
        let click = |wp: &mut Wp, label: &str| {
            let s = screen(wp);
            let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
            let col = line[..line.find(label).unwrap()].chars().count() + 1;
            wp.mouse(crate::ui::MouseKind::Down, col, row);
        };
        let Some(mut wp) = speller("One numbrr here.") else { return };
        click(&mut wp, "3. Document");
        assert!(screen(&wp).contains("Word: numbrr"), "{}", screen(&wp));
        click(&mut wp, "A. ");
        assert!(!text(&wp).contains("numbrr"), "{}", text(&wp));
        f(&mut wp, Func::Enter);
        let Some(mut wp) = speller("One numbrr here.") else { return };
        click(&mut wp, "3. Document");
        click(&mut wp, "1. Skip Once");
        assert!(screen(&wp).contains("Word count: 3"), "{}", screen(&wp));
        crate::dlg::set(false);
    }
}
