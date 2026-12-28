//! Help of the 5.1 interface: the topic pages (Glossary, What's New,
//! Keystrokes, Error Messages, Macros, System Information), reached from
//! the opening screen with 1 to 6 (an extra of 6).

use super::*;

impl Help {
    pub(super) const EXTRAS: [&'static str; 2] = [
        "     Also (from 6): 1 What's New  2 Glossary  3 Keystrokes  4 Error Messages",
        "                    5 Macros  6 System Information",
    ];

    fn topic_rows(rows: usize) -> usize {
        rows.saturating_sub(6).max(1)
    }

    /// The keys of a topic page, and 1 to 6 on the opening screen.
    pub(super) fn key_topic(&mut self, wp: &mut Wp, i: &Input) -> Option<Outcome> {
        if let (Page::Start, Input::Char(c @ '1'..='6')) = (self.page, i) {
            if crate::dlg::extras() {
                (self.page, self.sel) = (Page::Topic(Topic::ALL[*c as usize - '1' as usize]), 0);
                return Some(Outcome::Keep);
            }
        }
        let Page::Topic(t) = self.page else { return None };
        let lines = t.lines(wp);
        let page = Help::topic_rows(wp.rows);
        let last = lines.len().saturating_sub(page);
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(last),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(page),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + page).min(last),
            // a letter: the next entry that begins with it
            Input::Char(c) if c.is_ascii_alphabetic() && t.searchable() => {
                let s = c.to_string();
                let from = (self.sel + 1).min(lines.len());
                let next = crate::help_topics::find(&lines[from..], &s).filter(|&k| !lines[from + k].starts_with(' ')).map(|k| from + k);
                if let Some(k) = next.or_else(|| crate::help_topics::find(&lines, &s)) {
                    self.sel = k;
                }
            }
            _ => return None,
        }
        Some(Outcome::Keep)
    }

    pub(super) fn draw_topic(&self, wp: &Wp, g: &mut Grid, t: Topic) {
        let (st, hi) = (wp.theme.normal, wp.theme.bold);
        g.clear(st);
        g.text(0, 0, &format!("Help: {}", t.name()), hi);
        let lines = t.lines(wp);
        let page = Help::topic_rows(g.rows);
        let top = self.sel.min(lines.len().saturating_sub(page));
        for (r, l) in lines.iter().skip(top).take(page).enumerate() {
            g.text(4, 2 + r, l, st);
        }
        let more = if lines.len() > top + page { "More: Down or PgDn" } else { "" };
        let hint = if t.searchable() { "; a letter goes to the next entry with it" } else { "" };
        if !more.is_empty() || top > 0 {
            g.text(0, g.rows - 3, &format!("{}{hint}", if more.is_empty() { "Up or PgUp goes back" } else { more }), hi);
        }
        let r = g.rows - 1;
        let c = g.text(0, r, "Selection: ", hi);
        g.text(c, r, "0", wp.strong());
        g.text(50, r, "(Press ENTER to exit Help)", st);
        g.cursor = Some((c, r));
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

    #[test]
    fn the_topics_from_the_opening_screen_of_5_1() {
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        open(&mut wp);
        assert!(screen(&wp).contains("2 Glossary"), "{}", screen(&wp));
        wp.input(Input::Char('2'));
        let s = screen(&wp);
        assert!(s.contains("Help: Glossary") && s.contains("Alternate keyboard") && s.contains("More: Down"), "{s}");
        wp.input(Input::Char('c'));
        assert!(screen(&wp).lines().nth(2).unwrap().contains("Cancel"), "{}", screen(&wp));
        wp.input(Input::Char('c'));
        assert!(screen(&wp).lines().nth(2).unwrap().contains("Cell"), "{}", screen(&wp));
        // a function key still shows its page; Help goes back to the start
        wp.input(Input::Func(Func::Bold));
        assert!(screen(&wp).contains("Bold (F6)"));
        wp.input(Input::Func(Func::Help));
        wp.input(Input::Char('3'));
        assert!(screen(&wp).contains("Help: Keystrokes") && screen(&wp).contains("Function keys"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        // hidden with the extras
        crate::dlg::set_extras(false);
        open(&mut wp);
        assert!(!screen(&wp).contains("Glossary"));
        wp.input(Input::Char('2'));
        assert!(!screen(&wp).contains("Help: Glossary"));
        crate::dlg::set_extras(true);
    }
}
