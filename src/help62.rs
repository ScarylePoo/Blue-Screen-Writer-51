//! Help in the 6.x interface: the box Help with Contents, the Index as one
//! list, the Keyboard Template and the pages of the keys, and the buttons
//! Name Search, Contents, Look and Previous under them.

use super::*;
use crate::dlg;
use crate::keys::{K, KeyIn, Mods};
use crate::ui::HitAction;

/// Rows of text in the box.
const ROWS: usize = 15;

/// The buttons, in the order Tab takes them (the arrows are the list's,
/// as in 6.2); the focus starts on Look, what Enter does.
const BUTTONS: [&str; 5] = ["~Name Search", "~Contents", "~Look", "~Previous", "Cancel"];
pub(super) const LOOK: usize = 2;

/// What a topic of Contents opens.
#[derive(Clone, Copy)]
enum Go {
    Index,
    HowDoI,
    Template,
    Topic(Topic),
}

/// The topics of Contents.
const TOPICS: [Go; 9] = [Go::Index, Go::Topic(Topic::WhatsNew), Go::HowDoI, Go::Topic(Topic::Glossary), Go::Template, Go::Topic(Topic::Keystrokes), Go::Topic(Topic::Errors), Go::Topic(Topic::Macros), Go::Topic(Topic::SysInfo)];

/// A topic's name and what it holds.
fn topic_label(g: Go) -> (&'static str, &'static str) {
    match g {
        Go::Index => ("Index", "The features in alphabetical order"),
        Go::HowDoI => ("How Do I", "Tasks, and the keys that do them"),
        Go::Template => ("Keyboard Template", "The function keys at a glance"),
        Go::Topic(t) => (t.name(), t.what()),
    }
}

/// The text of the page of a key; first the keys of the 6.2 interface.
fn key_lines(f: Func) -> Vec<String> {
    let mut v = crate::help_keys62::lines62(f);
    if !v.is_empty() {
        v.push(String::new());
        v.push("What the key does (the numbers of the 5.1 menus):".into());
    }
    v.extend(key_help(f).1.iter().map(|s| s.to_string()));
    v
}

/// The function keys of 6.2 (Help, the template of 6.2): key, Ctrl,
/// Shift, Alt, plain.  Plain F1 and F3 are those of 6.2's own keyboard
/// (the Alternate keyboard of Setup); `template62` puts the original
/// keyboard's in when it is in use.
const TEMPLATE62: [(&str, &str, &str, &str, &str); 12] = [
    ("F1", "Shell", "Setup", "Writing Tools", "Help"),
    ("F2", "Speller", "<-Search", "Replace", "->Search"),
    ("F3", "Screen", "Switch", "Reveal Codes", "Switch To"),
    ("F4", "Move", "->Indent<-", "Block", "->Indent"),
    ("F5", "Outline", "Date", "Mark", "File Manager"),
    ("F6", "Decimal Tab", "Center", "Flush Right", "Bold"),
    ("F7", "Notes", "Print", "Columns/Tables", "Exit"),
    ("F8", "Font", "Format", "Styles", "Underline"),
    ("F9", "Merge/Sort", "Merge Codes", "Graphics", "End Field"),
    ("F10", "Record Macro", "Open/Retrieve", "Play Macro", "Save As"),
    ("F11", "Tab Set", "WP Characters", "Table Edit", "Reveal Codes"),
    ("F12", "Save", "Bookmark", "Envelope", "Block"),
];

/// Are F1, F3 and Esc those of 6.2's own keyboard (F1 Help, F3 Switch
/// To, Esc Cancel)?  Setup's Alternate keyboard, also under a keyboard
/// file of 6.x; the original keyboard and a keyboard file of 5.1 have
/// 5.1's (F1 Cancel, F3 Help, Esc Repeat).
fn keys_of_62(wp: &Wp) -> bool {
    wp.alternate_keys && wp.keyboard.as_ref().is_none_or(|k| k.v6)
}

/// The lines of the template of 6.2 for the keyboard in use.
fn template62(wp: &Wp) -> Vec<String> {
    let own = keys_of_62(wp);
    TEMPLATE62
        .iter()
        .map(|(k, c, s, a, p)| {
            let p = match (own, *k) {
                (false, "F1") => "Cancel",
                (false, "F3") => "Help",
                _ => p,
            };
            format!("{k:<6}{c:<16}{s:<16}{a:<16}{p}")
        })
        .collect()
}

/// The line under the template: what F1, F3 and Esc are, and a
/// keyboard file that changes keys.
fn template62_note(wp: &Wp) -> String {
    let keys = if keys_of_62(wp) { "F1 = Help, Esc = Cancel, F3 = Switch To, Ctrl-R = Repeat" } else { "F1 = Cancel, F3 = Help, Esc = Repeat" };
    match &wp.keyboard {
        Some(k) => format!("Keyboard {} (its keys may differ): {keys}.", k.name),
        None if wp.alternate_keys => format!("Keyboard of 6.2: {keys}."),
        None => format!("Original keyboard: {keys}."),
    }
}

/// The key that makes `f` on the keyboard in use (the title of its page).
fn key_label62(wp: &Wp, f: Func) -> String {
    let mods = [(false, false, false), (true, false, false), (false, true, false), (false, false, true)];
    let mut keys: Vec<KeyIn> = (1..=12).flat_map(|n| mods.map(|(shift, ctrl, alt)| KeyIn { k: K::F(n), m: Mods { shift, ctrl, alt } })).collect();
    keys.push(KeyIn { k: K::Esc, m: Mods::default() });
    let input = |k: KeyIn| match &wp.keyboard {
        Some(kb) => match kb.input(wp.alternate_keys, k) {
            Some(Ok(i)) => Some(i),
            _ => None,
        },
        None if wp.alternate_keys => crate::keys::alternate_map(k),
        None => crate::keys::default_map(k),
    };
    match keys.into_iter().find(|k| input(*k) == Some(Input::Func(f))) {
        Some(k) => crate::wpk::key_label(&k),
        None => key_label(wp, f),
    }
}

/// The function key with the name the index gives (Format, Font…).
pub(super) fn func_named(name: &str) -> Option<Func> {
    let plain = |s: &str| s.trim_matches(|c| c == '{' || c == '}').replace('/', "").to_ascii_lowercase();
    let mods = [(false, false, false), (true, false, false), (false, true, false), (false, false, true)];
    (1..=12).flat_map(|n| mods.map(|(shift, ctrl, alt)| KeyIn { k: K::F(n), m: Mods { shift, ctrl, alt } })).find_map(|k| match crate::keys::default_map(k) {
        Some(Input::Func(f)) if plain(&f.macro_name()) == plain(name) => Some(f),
        _ => None,
    })
}

impl Help {
    /// How many rows the page has to move over.
    fn len62(&self, wp: &Wp) -> usize {
        match self.page {
            Page::Start => TOPICS.len(),
            Page::Index(..) => INDEX.len(),
            Page::Key(f) => key_lines(f).len(),
            Page::Template => 1,
            Page::Topic(t) => t.lines(wp).len().saturating_sub(ROWS - 1).max(1),
        }
    }

    fn go(&mut self, page: Page) {
        self.prev.push((self.page, self.sel));
        (self.page, self.sel) = (page, 0);
    }

    /// The first feature of the index (or entry of the topic) that begins with `s`.
    fn find(&mut self, wp: &Wp, s: &str) {
        if let Page::Topic(t) = self.page {
            let lines = t.lines(wp);
            if let Some(k) = crate::help_topics::find(&lines, s) {
                self.sel = k.min(lines.len().saturating_sub(ROWS));
            }
            return;
        }
        let low = s.to_lowercase();
        if let Some(k) = INDEX.iter().position(|e| e.0.to_lowercase().starts_with(&low)) {
            self.sel = k;
        }
    }

    /// A key in the 6.x interface; `None`: it does what it does in 5.1.
    pub(super) fn key62(&mut self, wp: &mut Wp, i: &Input) -> Option<Outcome> {
        if let Some(mut s) = self.search.take() {
            match i {
                Input::Char(c) => s.push(*c),
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                _ => return Some(Outcome::Keep),
            }
            self.find(wp, &s);
            self.search = Some(s);
            return Some(Outcome::Keep);
        }
        // Tab and Shift-Tab: the buttons (Previous only when there is a
        // page to go back to); Enter or Space presses the one with the focus
        if let Some(fwd) = match i {
            Input::Func(Func::Tab) => Some(true),
            Input::Func(Func::MarRel) => Some(false),
            _ => None,
        } {
            self.btn.at = dlg::step(self.btn.at, BUTTONS.len(), fwd);
            if self.btn.at == 3 && self.prev.is_empty() {
                self.btn.at = dlg::step(self.btn.at, BUTTONS.len(), fwd);
            }
            return Some(Outcome::Keep);
        }
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && !self.btn.is(LOOK) {
            if self.btn.is(4) {
                return Some(Outcome::Close);
            }
            let k = dlg::mnemonic(BUTTONS[self.btn.at]).unwrap_or('l');
            if k == 'p' && self.prev.is_empty() {
                self.btn.at = LOOK;
            }
            return self.key62(wp, &Input::Char(k));
        }
        let n = self.len62(wp);
        let topic = matches!(self.page, Page::Topic(t) if t.searchable());
        let page = if matches!(self.page, Page::Key(_)) { 1 } else { ROWS - 2 };
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(page.max(ROWS - 2)),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + page.max(ROWS - 2)).min(n.saturating_sub(1)),
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return Some(Outcome::Close),
            Input::Char(c) => match c.to_ascii_lowercase() {
                'n' => {
                    if !matches!(self.page, Page::Index(..)) && !topic {
                        self.go(Page::Index('A', 0));
                    }
                    self.search = Some(String::new());
                }
                'c' => self.go(Page::Start),
                'p' => {
                    if let Some((p, s)) = self.prev.pop() {
                        (self.page, self.sel) = (p, s);
                    }
                }
                // (Space presses the button with the focus: Look)
                'l' | ' ' => return self.look(wp),
                l if l.is_ascii_alphabetic() => {
                    if !matches!(self.page, Page::Index(..)) && !topic {
                        self.go(Page::Index('A', 0));
                    }
                    self.find(wp, &l.to_string());
                }
                _ => return None,
            },
            Input::Func(Func::Enter) => return self.look(wp),
            Input::Func(Func::Help) => {
                let to = if self.page == Page::Template { Page::Start } else { Page::Template };
                self.go(to);
            }
            // any other key: the page that tells what it does
            Input::Func(f) => self.go(Page::Key(*f)),
        }
        Some(Outcome::Keep)
    }

    /// Look (or Enter): the topic or the feature of the bar.
    fn look(&mut self, wp: &mut Wp) -> Option<Outcome> {
        match (self.page, self.sel) {
            (Page::Start, k) => match TOPICS[k.min(TOPICS.len() - 1)] {
                Go::Index => self.go(Page::Index('A', 0)),
                Go::HowDoI => {
                    // (How Do I takes the place of Help)
                    crate::howdoi::open(wp);
                    return Some(wp.screens.pop().map_or(Outcome::Close, Outcome::Replace));
                }
                Go::Template => self.go(Page::Template),
                Go::Topic(t) => self.go(Page::Topic(t)),
            },
            (Page::Index(..), k) => match INDEX.get(k).and_then(|e| func_named(e.1)) {
                Some(f) => self.go(Page::Key(f)),
                None => wp.flash("This feature has no page of its own: the keys beside it open it"),
            },
            _ => {}
        }
        Some(Outcome::Keep)
    }

    pub(super) fn select62(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.len62(wp).saturating_sub(1));
        if double { self.look(wp).unwrap_or(Outcome::Keep) } else { Outcome::Keep }
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (78.min(g.cols), ROWS + 7);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Help");
        let (tx, ty) = (x + 2, y + 4);
        let heading = match self.page {
            Page::Start => "Contents".to_string(),
            Page::Index(..) => "Index".into(),
            Page::Template => "Keyboard Template".into(),
            Page::Topic(t) => t.name().into(),
            Page::Key(f) => {
                let (title, key) = (key_help(f).0, key_label62(wp, f));
                if key.is_empty() { title.to_string() } else { format!("{title} ({key})") }
            }
        };
        g.text(tx, y + 2, &heading, dlg::MN);
        if let Some(c) = &self.ctx {
            g.text(tx, y + 1, &format!("Help for {c}; Cancel goes back to it").chars().take(w - 4).collect::<String>(), dlg::BOX);
        }
        g.fill_row(y + 3, tx, x + w - 2, '─', dlg::BOX);
        g.cursor = Some((tx, ty));
        let top = self.sel / ROWS * ROWS;
        match self.page {
            Page::Start => {
                for (k, (name, what)) in TOPICS.iter().map(|g| topic_label(*g)).enumerate() {
                    let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
                    g.fill_row(ty + k, tx, x + w - 2, ' ', st);
                    g.text(tx, ty + k, &format!("{name:<21}{what}"), st);
                    wp.hit(ty + k, tx, x + w - 2, HitAction::Select(k));
                }
                for (k, l) in ["Press a function key to read what it does, a letter for", "the features that begin with it; Name Search takes more", "than one letter.  Enter or Look opens the topic of the bar."].iter().enumerate() {
                    g.text(tx, ty + TOPICS.len() + 1 + k, l, dlg::BOX);
                }
                g.cursor = Some((tx, ty + self.sel));
            }
            Page::Index(..) => {
                g.text(tx + 40, y + 2, "Key", dlg::BOX);
                g.text(tx + 57, y + 2, "Keystrokes", dlg::BOX);
                for (r, (k, (feat, key, ks))) in INDEX.iter().enumerate().skip(top).take(ROWS).enumerate() {
                    let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
                    g.fill_row(ty + r, tx, x + w - 2, ' ', st);
                    g.text(tx, ty + r, feat, st);
                    g.text(tx + 40, ty + r, key, st);
                    g.text(tx + 57, ty + r, &crate::help_keys62::keys(feat, ks).chars().take(w - 61).collect::<String>(), st);
                    wp.hit(ty + r, tx, x + w - 2, HitAction::Select(k));
                }
                g.cursor = Some((tx, ty + self.sel - top));
            }
            Page::Template => {
                g.text(tx, ty, "Key   Ctrl            Shift           Alt             Plain", dlg::BOX.flags(F_UNDER));
                for (r, l) in template62(wp).iter().enumerate() {
                    g.text(tx, ty + 1 + r, l, dlg::BOX);
                }
                g.text(tx, ty + 14, &template62_note(wp).chars().take(w - 4).collect::<String>(), dlg::BOX);
            }
            Page::Topic(t) => {
                let lines = t.lines(wp);
                let top = self.sel.min(lines.len().saturating_sub(ROWS));
                for (r, l) in lines.iter().skip(top).take(ROWS).enumerate() {
                    g.text(tx, ty + r, &l.chars().take(w - 4).collect::<String>(), dlg::BOX);
                }
                if lines.len() > top + ROWS {
                    g.text(x + w - 4, ty + ROWS - 1, "↓", dlg::MN);
                }
                if top > 0 {
                    g.text(x + w - 4, ty, "↑", dlg::MN);
                }
            }
            Page::Key(f) => {
                let lines = key_lines(f);
                let top = self.sel.min(lines.len().saturating_sub(ROWS));
                for (r, l) in lines.iter().skip(top).take(ROWS).enumerate() {
                    g.text(tx, ty + r, &l.chars().take(w - 4).collect::<String>(), dlg::BOX);
                }
                if lines.len() > top + ROWS {
                    g.text(x + w - 4, ty + ROWS - 1, "↓", dlg::MN);
                }
            }
        }
        // the buttons
        g.fill_row(y + h - 3, x + 1, x + w - 1, '─', dlg::BOX);
        let by = y + h - 2;
        if let Some(s) = &self.search {
            let c = g.text(tx, by, "Name Search: ", dlg::BOX);
            g.cursor = Some((g.text(c, by, s, dlg::BOX), by));
        } else {
            let mut c = tx;
            for (k, label) in BUTTONS[..4].iter().enumerate() {
                let e = dlg::label(g, c, by, label, self.btn.is(k));
                if let Some(m) = dlg::mnemonic(label) {
                    wp.hit(by, c, e, HitAction::Input(Input::Char(m)));
                }
                c = e + 3;
            }
        }
        dlg::button(wp, g, x + w - 11, by, "Cancel", self.btn.is(4), Input::Func(Func::Cancel));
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

    fn help() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        open(&mut wp);
        wp
    }

    fn click(wp: &mut Wp, label: &str) {
        let s = screen(wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find(label).unwrap()].chars().count() + 1, row);
    }

    #[test]
    fn the_help_box_of_6_2_has_a_focus_on_its_buttons() {
        let mut wp = help();
        let bg = |wp: &Wp, w: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let s = screen(wp);
            let (row, l) = s.lines().enumerate().filter(|(_, l)| l.contains(w)).last().unwrap_or_else(|| panic!("no {w} in\n{s}"));
            g.cells[row * g.cols + l[..l.find(w).unwrap()].chars().count() + 1].bg
        };
        // the focus starts on Look; the arrows stay the list's
        assert_eq!(bg(&wp, "Look"), dlg::SEL.bg);
        wp.input(Input::Func(Func::Down));
        assert_eq!(bg(&wp, "Look"), dlg::SEL.bg);
        // Tab: Cancel (Previous has nothing to go back to), then Name Search
        wp.input(Input::Func(Func::Tab));
        assert!(bg(&wp, " Cancel ") == dlg::SEL.bg && bg(&wp, "Look") != dlg::SEL.bg);
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, "Name Search"), dlg::SEL.bg);
        // Shift-Tab back to Cancel, Enter leaves Help
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        // Enter on Look: the topic of the bar (the second, What's New)
        let mut wp = help();
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Enter));
        assert!(!screen(&wp).contains("Press a function key"), "{}", screen(&wp));
        // Tab: now Previous, Enter goes back
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, "Previous"), dlg::SEL.bg);
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("Press a function key"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn the_help_box_of_6_2() {
        let mut wp = help();
        let s = screen(&wp);
        for w in ["═ Help ═", "Contents", "Index", "How Do I", "Keyboard Template", "Name Search   Contents   Look   Previous", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(s.lines().next().unwrap().contains("File  Edit  View"), "{s}");
        // Enter looks into the topic of the bar: the Index, one list
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        assert!(s.contains("Advance (to Line or Position)") && s.contains("Alternate Keyboard") && s.contains("Format"), "{s}");
        // Name Search, Look: the page of the key; Previous goes back, Contents to the start
        for c in "nbol".chars() {
            wp.input(Input::Char(c));
        }
        assert!(screen(&wp).contains("Name Search: bol"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Char('l'));
        assert!(screen(&wp).contains("Bold (F6)"), "{}", screen(&wp));
        wp.input(Input::Char('p'));
        assert!(screen(&wp).contains("Advance") || screen(&wp).contains("Bold"), "{}", screen(&wp));
        assert!(!screen(&wp).contains("Bold (F6)"));
        wp.input(Input::Char('c'));
        assert!(screen(&wp).contains("Press a function key"));
        // a letter goes to the index, a function key to its page, Help to the template
        wp.input(Input::Char('m'));
        assert!(screen(&wp).contains("Macro, Define (Record)"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Shell));
        assert!(screen(&wp).contains("Go to Shell"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Help));
        assert!(screen(&wp).contains("Keyboard Template") && screen(&wp).contains("Merge/Sort"), "{}", screen(&wp));
        // the mouse: Contents, a topic (How Do I opens its own box), Cancel
        click(&mut wp, "Contents");
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Down));
        click(&mut wp, "Look   Previous");
        assert!(screen(&wp).contains("═ How Do I ═") && !screen(&wp).contains("═ Help ═"), "{}", screen(&wp));
        let mut wp = help();
        click(&mut wp, "Keyboard Template");
        click(&mut wp, "Look   Previous");
        assert!(screen(&wp).contains("Ctrl            Shift"), "{}", screen(&wp));
        // (the template has a Cancel of its own: the button is in the line of Previous)
        let t = screen(&wp);
        let (row, line) = t.lines().enumerate().find(|(_, l)| l.contains("Previous")).unwrap();
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find(" Cancel ").unwrap()].chars().count() + 1, row);
        assert!(!wp.has_screens());
        crate::dlg::set(false);
    }

    #[test]
    fn the_topics_of_contents() {
        let mut wp = help();
        let s = screen(&wp);
        for w in ["What's New", "Glossary", "Keystrokes", "Error Messages", "Macros", "System Information"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // Glossary: Name Search finds a term, Previous goes back to Contents
        for _ in 0..3 {
            wp.input(Input::Func(Func::Down));
        }
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("Alternate keyboard"), "{}", screen(&wp));
        for c in "nquickm".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        assert!(s.contains("QuickMark") && !s.contains("Alternate keyboard"), "{s}");
        wp.input(Input::Char('p'));
        assert!(screen(&wp).contains("Press a function key"), "{}", screen(&wp));
        // Error Messages scroll; System Information names the program
        for _ in 0..3 {
            wp.input(Input::Func(Func::Down));
        }
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        assert!(s.contains("Error Messages") && s.contains("A table cannot be split") && s.contains("↓"), "{s}");
        wp.input(Input::Func(Func::PgDn));
        assert!(!screen(&wp).contains("A table cannot be split") && screen(&wp).contains("↑"));
        wp.input(Input::Char('c'));
        for _ in 0..8 {
            wp.input(Input::Func(Func::Down));
        }
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("Blue Screen Writer 51, version"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    /// The Keyboard Template of 6.2: one row a key, Ctrl / Shift / Alt /
    /// plain, the names of 6.2 and all of F11 and F12; F1 and F3 and the
    /// line under it as the keyboard in use has them.
    #[test]
    fn the_keyboard_template_of_6_2() {
        let mut wp = help();
        wp.input(Input::Func(Func::Help));
        let s = screen(&wp);
        let row = |s: &str, k: &str| s.lines().find(|l| l.trim_start().trim_start_matches('║').trim_start().starts_with(&format!("{k:<6}"))).unwrap_or("").to_string();
        for (k, want) in [
            ("F1", "Shell           Setup           Writing Tools   Help"),
            ("F2", "Speller         <-Search        Replace         ->Search"),
            ("F3", "Screen          Switch          Reveal Codes    Switch To"),
            ("F5", "Outline         Date            Mark            File Manager"),
            ("F6", "Decimal Tab     Center          Flush Right     Bold"),
            ("F7", "Notes           Print           Columns/Tables  Exit"),
            ("F8", "Font            Format          Styles          Underline"),
            ("F10", "Record Macro    Open/Retrieve   Play Macro      Save As"),
            ("F11", "Tab Set         WP Characters   Table Edit      Reveal Codes"),
            ("F12", "Save            Bookmark        Envelope        Block"),
        ] {
            assert!(row(&s, k).contains(want), "{k}: {}\n{s}", row(&s, k));
        }
        assert!(s.contains("Keyboard of 6.2: F1 = Help, Esc = Cancel, F3 = Switch To, Ctrl-R = Repeat."), "{s}");
        // the original keyboard: F1 Cancel, F3 Help
        wp.alternate_keys = false;
        let s = screen(&wp);
        assert!(row(&s, "F1").contains("Writing Tools   Cancel") && row(&s, "F3").contains("Reveal Codes    Help"), "{s}");
        assert!(s.contains("Original keyboard: F1 = Cancel, F3 = Help, Esc = Repeat."), "{s}");
        // a keyboard file in use is named
        wp.keyboard = Some(crate::wpk::Keyboard { name: "MINE.WPK".into(), v6: true, ..Default::default() });
        wp.alternate_keys = true;
        let s = screen(&wp);
        assert!(s.contains("Keyboard MINE.WPK (its keys may differ): F1 = Help") && row(&s, "F3").contains("Switch To"), "{s}");
        crate::dlg::set(false);
        // the 5.1 template is what it was
        let mut wp = Wp::new(80, 25);
        wp.alternate_keys = true;
        assert!(template_lines(&wp)[9].ends_with("Macro Define    Retrieve        Macro           Save"), "{:?}", template_lines(&wp));
        assert!(template_lines(&wp)[10].trim_end().ends_with("Reveal Codes") && template_lines(&wp)[10].starts_with("F11                                                   "), "{:?}", template_lines(&wp)[10]);
    }
}
