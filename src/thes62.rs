//! The Thesaurus of the 6.x interface: a box under the text with three
//! columns of words, the field Word and the buttons Replace, View, Look
//! Up, History and Clear Column.  The arrows choose a word, Enter looks it
//! up.  And in both interfaces the history: the headwords looked up in
//! this session, to go back to one (in 5.1 an extra, 5 History).

use super::*;
use crate::dlg;
use crate::ui::HitAction;
use std::cell::RefCell;

thread_local! {
    static HISTORY: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// A headword that was looked up goes to the end of the history (once).
pub(super) fn remember(w: &str) {
    HISTORY.with(|h| {
        let mut h = h.borrow_mut();
        h.retain(|x| !x.eq_ignore_ascii_case(w));
        h.push(w.to_string());
    });
}

pub(super) fn history() -> Vec<String> {
    HISTORY.with(|h| h.borrow().clone())
}

/// Height of the box; lines of a column.
const H: usize = 17;
const LIST: usize = H - 9;
/// Lines of the history list of the 5.1 screen above the bottom line.
fn rows51(rows: usize) -> usize {
    rows.saturating_sub(THES_DOC_ROWS + 3).min(26)
}

const BUTTONS: [(&str, char); 6] = [("Replace", 'r'), ("View", 'v'), ("Look Up", 'l'), ("History...", 'h'), ("Clear Column", 'c'), ("Close", '\u{0}')];

impl Thes {
    /// The entry lines of column `c`.
    fn entries(c: &Col) -> Vec<usize> {
        c.lines.iter().enumerate().filter(|(_, l)| matches!(l, Line::Entry(..))).map(|(k, _)| k).collect()
    }

    fn chosen(&self) -> Option<String> {
        let c = self.cols.get(self.active)?;
        match c.lines.get(c.sel)? {
            Line::Entry(_, w, _) => Some(w.clone()),
            _ => None,
        }
    }

    /// The history: choose (Up, Down; a letter in 5.1), look up (Enter), leave (F7, Esc).
    fn history_input(&mut self, wp: &Wp, i: &Input, sel: usize) {
        let h = history();
        let pick = match i {
            Input::Func(Func::Up) => {
                self.st = TSt::History(sel.saturating_sub(1));
                None
            }
            Input::Func(Func::Down) => {
                self.st = TSt::History((sel + 1).min(h.len().saturating_sub(1)));
                None
            }
            Input::Func(Func::Enter) => Some(sel),
            Input::Char('s' | 'S') if crate::dlg::on() => Some(sel),
            Input::Char(c) if !crate::dlg::on() => letter_index(*c).map(|k| (sel + 1).saturating_sub(rows51(wp.rows)) + k),
            _ if is_quit(i) => {
                self.st = TSt::Main;
                None
            }
            _ => None,
        };
        if let Some(w) = pick.and_then(|k| h.get(k)) {
            let w = w.clone();
            self.st = TSt::Main;
            self.add(&w);
        }
    }

    /// The keys before those of 5.1: the history, and the box of 6.x.
    /// `Ok`: the key of the 5.1 screen that does the same.
    pub(super) fn input_more(&mut self, wp: &mut Wp, i: &Input) -> Result<Input, Outcome> {
        if let TSt::History(sel) = self.st {
            // (6.x) the focus: Tab and Shift-Tab go from the list to Select
            // and Cancel; there the arrows move it too, Enter or Space presses
            if crate::dlg::on() {
                let at = self.hist_focus.at;
                if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || at != 0 && dlg::focus_step(i).is_some() {
                    self.hist_focus.key(i, 3);
                    return Err(Outcome::Keep);
                }
                if at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                    let k = if at == 1 { Input::Func(Func::Enter) } else { Input::Func(Func::Cancel) };
                    self.history_input(wp, &k, sel);
                    return Err(Outcome::Keep);
                }
            }
            self.history_input(wp, i, sel);
            return Err(Outcome::Keep);
        }
        let open_history = |t: &mut Thes| {
            t.st = TSt::History(history().len().saturating_sub(1));
            t.hist_focus = dlg::Focus::new(0);
        };
        if !crate::dlg::on() {
            if self.st == TSt::Main && *i == Input::Char('5') && crate::dlg::extras() {
                open_history(self);
                return Err(Outcome::Keep);
            }
            return Ok(i.clone());
        }
        if self.st != TSt::Main {
            return Ok(i.clone());
        }
        // the focus: Tab and Shift-Tab go from the columns (whose keys the
        // arrows stay) to the buttons; there the arrows move it too, and
        // Enter or Space presses the button
        let cols = self.focus62.at == 0;
        if (!cols || matches!(i, Input::Func(Func::Tab | Func::MarRel))) && self.focus62.key(i, BUTTONS.len() + 1) {
            return Err(Outcome::Keep);
        }
        let pressed;
        let i = match (i, self.focus62.at) {
            (Input::Func(Func::Enter) | Input::Char(' '), k) if k > 0 => {
                let key = BUTTONS[k - 1].1;
                pressed = if key == '\u{0}' { Input::Func(Func::Exit) } else { Input::Char(key) };
                &pressed
            }
            _ => i,
        };
        match i {
            Input::Char(c) => match c.to_ascii_lowercase() {
                'r' | '1' => {
                    if let Some(w) = self.chosen() {
                        self.replace(wp, &w);
                        return Err(Outcome::Close);
                    }
                }
                'v' | '2' => return Ok(Input::Char('2')),
                'l' | '3' => return Ok(Input::Char('3')),
                'c' | '4' => return Ok(Input::Char('4')),
                'h' | '5' => open_history(self),
                _ => {}
            },
            Input::Func(Func::Enter) => {
                if let Some(w) = self.chosen() {
                    self.add(&w);
                }
            }
            Input::Func(Func::Up | Func::Down | Func::PgUp | Func::PgDn) => {
                if let Some(c) = self.cols.get_mut(self.active) {
                    let es = Self::entries(c);
                    let at = es.iter().position(|&k| k == c.sel).unwrap_or(0);
                    let to = match i {
                        Input::Func(Func::Up) => at.saturating_sub(1),
                        Input::Func(Func::Down) => at + 1,
                        Input::Func(Func::PgUp) => at.saturating_sub(LIST),
                        _ => at + LIST,
                    };
                    if let Some(&k) = es.get(to.min(es.len().saturating_sub(1))) {
                        c.sel = k;
                    }
                    if c.sel < c.scroll {
                        c.scroll = c.sel.saturating_sub(usize::from(c.sel > 0 && matches!(c.lines[c.sel - 1], Line::Group(..))));
                    } else if c.sel >= c.scroll + LIST {
                        c.scroll = c.sel + 1 - LIST;
                    }
                }
            }
            _ => return Ok(i.clone()),
        }
        Err(Outcome::Keep)
    }

    /// A click on a word of a column (6.x) or of the history list.
    pub(super) fn click(&mut self, n: usize, double: bool) {
        if let TSt::History(_) = self.st {
            if let Some(w) = history().get(n).cloned() {
                self.st = TSt::History(n);
                if double {
                    self.st = TSt::Main;
                    self.add(&w);
                }
            }
            return;
        }
        let (ci, li) = (n / 10000, n % 10000);
        if ci < self.cols.len() {
            self.active = ci;
            self.cols[ci].sel = li;
            if double {
                if let Some(w) = self.chosen() {
                    self.add(&w);
                }
            }
        }
    }

    /// The history on the 5.1 screen; returns the bottom line.
    pub(super) fn draw_history51(&self, wp: &Wp, g: &mut Grid) -> String {
        let st = wp.theme.normal;
        let top = THES_DOC_ROWS + 1;
        for r in top..g.rows.saturating_sub(1) {
            g.fill_row(r, 0, g.cols, ' ', st);
        }
        g.text(3, top, "History", wp.theme.bold);
        let TSt::History(sel) = self.st else { return String::new() };
        let n = rows51(g.rows);
        let first = (sel + 1).saturating_sub(n);
        for (k, w) in history().iter().enumerate().skip(first).take(n) {
            let y = top + 1 + k - first;
            g.put(3, y, (b'A' + (k - first) as u8) as char, wp.theme.bold);
            let e = g.text(6, y, &truncate(w, g.cols.saturating_sub(8)), if k == sel { wp.theme.block } else { st });
            wp.hit(y, 3, e, HitAction::Select(k));
        }
        "History: letter or Enter looks the word up again; Exit returns".into()
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        if self.st == TSt::View {
            g.fill_row(g.rows - 1, 0, g.cols, ' ', wp.theme.normal);
            g.text(0, g.rows - 1, "View: Exit returns to the Thesaurus", wp.theme.normal);
            return;
        }
        let y = g.rows - H;
        let (focus, hl) = match &self.word {
            Some(w) => (w.start(), w.idx.clone()),
            None => (wp.ed_ref().cursor, vec![]),
        };
        draw_doc(wp, g, y, focus, &hl);
        dlg::frame(g, 0, y, g.cols, H, "Thesaurus");
        let cw = (g.cols - 4) / 3;
        if self.first > 0 {
            g.text(2, y + 1, "<--", dlg::MN);
        }
        if self.first + 3 < self.cols.len() {
            g.text(g.cols - 5, y + 1, "-->", dlg::MN);
        }
        let mut cursor = None;
        for k in 0..3 {
            let (x, ci) = (2 + k * cw, self.first + k);
            let col = self.cols.get(ci);
            dlg::inner(g, x, y + 2, cw, LIST + 2, "");
            let Some(c) = col else { continue };
            g.text(x + 2, y + 2, &truncate(&c.head, cw.saturating_sub(4)), if ci == self.active { dlg::SEL } else { dlg::MN });
            for (r, (li, l)) in c.lines.iter().enumerate().skip(c.scroll).take(LIST).enumerate() {
                let yy = y + 3 + r;
                match l {
                    Line::Blank => {}
                    Line::Group(n, pos) => {
                        g.text(x + 1, yy, &truncate(&format!("{n:>2} {pos}"), cw - 3), dlg::MN);
                    }
                    Line::Entry(n, w, more) => {
                        if let Some(n) = n {
                            g.text(x + 1, yy, &format!("{n:>2}"), dlg::MN);
                        }
                        let on = ci == self.active && li == c.sel;
                        let avail = cw - 7;
                        let shown = if w.chars().count() > avail { clean(w) } else { w.clone() };
                        let e = g.text(x + 4, yy, &format!("{}{}", if *more { '•' } else { ' ' }, truncate(&shown, avail)), if on { dlg::SEL } else { dlg::BOX });
                        wp.hit(yy, x + 1, e, HitAction::Select(ci * 10000 + li));
                        if on {
                            cursor = Some((x + 5, yy));
                        }
                    }
                }
            }
        }
        // the field Word: the chosen word, or what Look Up is typing
        let wy = y + LIST + 4;
        let c = g.text(3, wy, "Word: ", dlg::BOX);
        g.fill_row(wy, c, c + 30, ' ', dlg::BTN);
        match &self.st {
            TSt::Ask(t) => {
                let e = g.text(c, wy, &truncate(t, 29), dlg::BTN);
                cursor = Some((e, wy));
            }
            _ => {
                g.text(c, wy, &truncate(&self.chosen().map(|w| clean(&w)).unwrap_or_default(), 29), dlg::BTN);
            }
        }
        if let Some(m) = &self.msg {
            g.text(c + 32, wy, &truncate(m, g.cols.saturating_sub(c + 35)), dlg::BOX);
        }
        let by = y + H - 3;
        let mut bx = 3;
        for (k, (label, key)) in BUTTONS.into_iter().enumerate() {
            let input = if key == '\u{0}' { Input::Func(Func::Exit) } else { Input::Char(key) };
            let on = self.focus62.is(k + 1);
            if on {
                cursor = Some((bx + 1, by));
            }
            bx = dlg::button(wp, g, bx, by, label, on, input) + 2;
        }
        if let TSt::History(sel) = self.st {
            let h = history();
            let n = h.len().clamp(1, 10);
            let (w, hh) = (40.min(g.cols), n + 6);
            let (x, py) = (g.cols.saturating_sub(w) / 2, y.saturating_sub(2).max(1));
            dlg::frame(g, x, py, w, hh, "Thesaurus History List");
            dlg::inner(g, x + 2, py + 1, w.saturating_sub(4), n + 2, "");
            let first = (sel + 1).saturating_sub(n);
            for (k, word) in h.iter().enumerate().skip(first).take(n) {
                let ry = py + 2 + k - first;
                let e = g.text(x + 4, ry, &format!(" {:<30}", truncate(word, 30)), if k == sel { dlg::SEL } else { dlg::BOX });
                wp.hit(ry, x + 3, e, HitAction::Select(k));
                if k == sel {
                    cursor = Some((x + 5, ry));
                }
            }
            let fo = self.hist_focus;
            let b = dlg::button(wp, g, x + w - 21, py + hh - 2, "Select", !fo.is(2), Input::Char('s'));
            dlg::button(wp, g, b + 1, py + hh - 2, "Cancel", fo.is(2), Input::Func(Func::Cancel));
            match fo.at {
                1 => cursor = Some((x + w - 20, py + hh - 2)),
                2 => cursor = Some((b + 2, py + hh - 2)),
                _ => {}
            }
        }
        g.cursor = cursor;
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

    /// What the field Word shows.
    fn field(wp: &Wp) -> String {
        let s = screen(wp);
        let l = s.lines().find(|l| l.contains("Word: ")).unwrap_or_default();
        l[l.find("Word: ").unwrap() + 6..].split("  ").next().unwrap_or_default().trim().to_string()
    }

    /// "a house" typed, the cursor on "house", the Thesaurus of the
    /// interface chosen (6.x: Alt-F1, 2 Thesaurus).
    fn thes(boxes: bool) -> Option<Wp> {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        thesaurus_for("US")?;
        crate::dlg::set(boxes);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if boxes { "62" } else { "51" }.into();
        keys(&mut wp, "a house");
        wp.input(Input::Func(Func::Left));
        wp.input(Input::Func(Func::Thesaurus));
        if boxes {
            wp.input(Input::Char('2'));
        }
        Some(wp)
    }

    #[test]
    fn the_thesaurus_box_of_6_2() {
        let Some(mut wp) = thes(true) else { return };
        let s = screen(&wp);
        for w in ["═ Thesaurus ═", "─house", "Word: ", " Replace ", " View ", " Look Up ", " History... ", " Clear Column ", " Close "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(s.lines().next().unwrap().contains("a house") || s.contains("a house"), "the text stays above\n{s}");
        assert!(s.lines().all(|l| l.chars().count() <= 80));
        // the arrows choose a word, Enter looks it up in the next column
        wp.input(Input::Func(Func::Down));
        let w2 = field(&wp);
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        assert!(s.contains(&format!("─{w2}")), "{w2} in\n{s}");
        // L looks up a word typed in the field
        keys(&mut wp, "l");
        keys(&mut wp, "dog");
        assert!(screen(&wp).contains("Word: dog"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("dog"), "{}", screen(&wp));
        // C clears the column; H the history: house is in it
        keys(&mut wp, "c");
        keys(&mut wp, "h");
        let s = screen(&wp);
        assert!(s.contains("═ Thesaurus History List ═") && s.contains(" house") && s.contains(" Select "), "{s}");
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Up));
        keys(&mut wp, "s");
        assert!(!screen(&wp).contains("History List"), "{}", screen(&wp));
        // R replaces the word of the text with the chosen word
        let chosen = field(&wp);
        keys(&mut wp, "r");
        assert!(!wp.has_screens());
        let t = wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len());
        assert_eq!(t, format!("a {chosen}"));
        crate::dlg::set(false);
    }

    /// The focus (forum): Tab goes from the columns to the buttons, the
    /// arrows move along them, Enter presses one; Up and Down stay the
    /// keys of the column.
    #[test]
    fn tab_goes_from_the_columns_to_the_buttons() {
        let Some(mut wp) = thes(true) else { return };
        let bg = |wp: &Wp, s: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let t = screen(wp);
            let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
            g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
        };
        wp.input(Input::Func(Func::Down));
        let chosen = field(&wp);
        // Tab: Replace; Right Right Right: History, Enter opens it
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, " Replace "), dlg::SEL.bg, "{}", screen(&wp));
        for _ in 0..3 {
            wp.input(Input::Func(Func::Right));
        }
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("═ Thesaurus History List ═"), "{}", screen(&wp));
        // the History List has the focus too: the list, Tab Select, Right Cancel, Space leaves
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, " Select "), dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Right));
        assert_eq!(bg(&wp, " Cancel "), dlg::SEL.bg, "{}", screen(&wp));
        assert_ne!(bg(&wp, " Select "), dlg::SEL.bg);
        wp.input(Input::Char(' '));
        assert!(!screen(&wp).contains("History List"), "{}", screen(&wp));
        keys(&mut wp, "h");
        assert!(screen(&wp).contains("═ Thesaurus History List ═"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Cancel));
        // Shift-Tab four times: the columns again, Up and Down choose there
        for _ in 0..4 {
            wp.input(Input::Func(Func::MarRel));
        }
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Down));
        assert_eq!(field(&wp), chosen);
        // Shift-Tab: Close; Tab Tab: Replace, Space replaces the word
        wp.input(Input::Func(Func::MarRel));
        assert_eq!(bg(&wp, " Close "), dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Tab));
        keys(&mut wp, " ");
        assert!(!wp.has_screens());
        let t = wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len());
        assert_eq!(t, format!("a {chosen}"));
        crate::dlg::set(false);
    }

    #[test]
    fn the_5_1_thesaurus_has_the_history_as_an_extra() {
        let Some(mut wp) = thes(false) else { return };
        let s = screen(&wp);
        assert!(s.contains("1 Replace Word; 2 View Doc; 3 Look Up Word; 4 Clear Column; 5 History: 0") && !s.contains('╔'), "{s}");
        keys(&mut wp, "3");
        keys(&mut wp, "cat");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "5");
        let s = screen(&wp);
        assert!(s.contains("History") && s.contains("A  house") && s.to_lowercase().contains("b  cat"), "{s}");
        keys(&mut wp, "a");
        let s = screen(&wp);
        assert!(s.contains("1 Replace Word;"), "{s}");
        // without the extras, 5 is nothing and the line is that of 5.1
        crate::dlg::set_extras(false);
        let s = screen(&wp);
        assert!(s.contains("4 Clear Column: 0"), "{s}");
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("4 Clear Column: 0"));
        crate::dlg::set_extras(true);
    }
}
