//! Sort in the 6.x interface: the box Sort (Source and Destination)
//! (1 and 2 where from, 3 and 4 where to) and the box Sort under the text
//! (1 Record Type, 2 Sort Keys, 3 Select Records, 4 Select Without
//! Sorting, 5 Case; Perform Action, View).  O is the order, which 6.2 has in each key.

use super::*;
use crate::dlg;

/// Sort (Source and Destination): an empty name is the document on the screen.
pub(super) struct SrcDst {
    from: String,
    to: String,
    /// typing the file name of 2 or 4
    edit: Option<u8>,
    /// the focus: 0 to 3 the choices 1 to 4, 4 OK, 5 Cancel
    focus: dlg::Focus,
}

impl SrcDst {
    pub(super) fn new() -> SrcDst {
        SrcDst { from: String::new(), to: String::new(), edit: None, focus: dlg::Focus::new(4) }
    }
}

impl Screen for SrcDst {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab and the arrows (they end a file name); Enter or Space on a choice
        if self.focus.key(i, 6) {
            self.edit = None;
            return Outcome::Keep;
        }
        if self.edit.is_none() && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at != 4 {
            let k = if self.focus.at == 5 { Input::Func(Func::Cancel) } else { Input::Char((b'1' + self.focus.at as u8) as char) };
            return self.input(wp, &k);
        }
        if let Some(f) = self.edit {
            let s = if f == 2 { &mut self.from } else { &mut self.to };
            match i {
                Input::Char(c) => s.push(*c),
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                Input::Func(Func::Cancel | Func::Esc) => {
                    s.clear();
                    self.edit = None;
                }
                Input::Func(Func::Enter | Func::Exit | Func::Tab) => self.edit = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        match i {
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'd' => self.from.clear(),
                '2' | 'f' => self.edit = Some(2),
                '3' | 'o' => self.to.clear(),
                '4' | 'l' => self.edit = Some(4),
                _ => {}
            },
            Input::Func(Func::Enter | Func::Exit) => {
                return match start(wp, &self.from, &self.to) {
                    Some(s) => Outcome::Replace(s),
                    None => Outcome::Close,
                };
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (76.min(g.cols), 13.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Sort (Source and Destination)");
        let mut cursor = None;
        let at = self.focus.at;
        for (gy, title, name, k1, l1, k2, l2, f) in [(y + 2, "From (Source)", &self.from, '1', "~Document on Screen", '2', "~File:", 2u8), (y + 6, "To (Destination)", &self.to, '3', "D~ocument on Screen", '4', "Fi~le:", 4u8)] {
            dlg::inner(g, x + 2, gy, w - 4, 4, title);
            let file = !name.trim().is_empty() || self.edit == Some(f);
            let l1 = format!("{} {l1}", if file { "[ ]" } else { "[X]" });
            dlg::choice(wp, g, x + 4, gy + 1, k1, &l1, false);
            let l2 = format!("{} {l2}", if file { "[X]" } else { "[ ]" });
            let c = dlg::choice(wp, g, x + 4, gy + 2, k2, &l2, false);
            // (the choice with the focus: its label in reverse)
            let k = (f - 2) as usize;
            if at == k || at == k + 1 {
                dlg::label(g, x + 7, gy + 1 + at - k, if at == k { &l1 } else { &l2 }, true);
                cursor = Some((x + 7, gy + 1 + at - k));
            }
            // (6.2: the name in a field to the frame, `[ name    ↓]`)
            let end = (x + w).saturating_sub(4);
            let e = if end > c + 6 {
                g.text(c + 2, gy + 2, "[", dlg::BOX);
                g.text(end - 1, gy + 2, "↓]", dlg::BOX);
                let room = end - 1 - (c + 4);
                let n = name.chars().count();
                let shown: String = if n <= room { name.clone() } else { name.chars().skip(n - room).collect() };
                g.text(c + 4, gy + 2, &shown, dlg::BOX)
            } else {
                g.text(c + 2, gy + 2, &name.chars().take(w.saturating_sub(24)).collect::<String>(), dlg::BOX)
            };
            if self.edit == Some(f) {
                cursor = Some((e, gy + 2));
            }
        }
        // (6.2's File List and QuickList for the name: not in this box, dim)
        if h >= 4 {
            let e = dlg::button_hit(wp, g, x + 2, y + h - 2, "File List... F5", false, None);
            dlg::button_hit(wp, g, e + 2, y + h - 2, "QuickList... F6", false, None);
        }
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, at != 5, at == 5, Input::Func(Func::Exit)) + 8;
        g.cursor = cursor.or(Some(if at == 5 { (b + 3, y + h - 2) } else { (x + w - 19, y + h - 2) }));
    }
}

/// The places of the box Sort in the order of Tab: the keys of the
/// choices, then the buttons Perform Action, View, Close and Cancel.
const PLACES62: [char; 6] = ['1', 'o', '2', '3', '4', '5'];
/// The place of Perform Action, where the focus starts.
pub(super) const PERFORM62: usize = PLACES62.len();

/// Height of the box Sort.
const H: usize = 14;

impl SortScreen {
    /// Tab and the arrows move the focus of the box Sort (`None`: done);
    /// Enter or Space on a place: the key that does the same.
    pub(super) fn focus62_key(&mut self, i: &Input) -> Option<Input> {
        if self.focus62.key(i, PERFORM62 + 4) {
            return None;
        }
        if !matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            return Some(i.clone());
        }
        Some(match self.focus62.at {
            k if k < PERFORM62 => Input::Char(PLACES62[k]),
            PERFORM62 => Input::Char('p'),
            k if k == PERFORM62 + 1 => Input::Char('v'),
            k if k == PERFORM62 + 2 => Input::Func(Func::Exit),
            _ => Input::Func(Func::Cancel),
        })
    }

    /// A key of the box Sort; `None`: it does what it does in 5.1.
    pub(super) fn menu62(&mut self, i: &Input) -> Option<Outcome> {
        let Input::Char(c) = i else { return None };
        match c.to_ascii_lowercase() {
            '1' | 'r' | 't' => {
                if !self.fixed_kind() {
                    self.mode = Mode::Choice(7);
                }
            }
            '2' => self.mode = Mode::Keys { key: 0, col: 1, fresh: true },
            '3' => self.mode = Mode::Select { pos: self.sel_text.len() },
            '4' | 'w' | 'a' => {
                if !self.sel_text.iter().collect::<String>().trim().is_empty() {
                    self.def.select_only = !self.def.select_only;
                }
            }
            // (the order of every key; a key can have its own: 2, then d or u)
            'o' => {
                self.def.descending = !self.def.descending;
                self.def.keys.iter_mut().for_each(|k| k.against = false);
            }
            '5' | 'c' => self.mode = Mode::Choice(8),
            '6'..='9' => {}
            _ => return None,
        }
        Some(Outcome::Keep)
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let (w, x, y) = (g.cols.min(80), g.cols.saturating_sub(80) / 2, g.rows - H);
        dlg::frame(g, x, y, w, H, "Sort");
        let kind = match self.def.kind {
            RecType::Line => "Line",
            RecType::Para => "Paragraph",
            RecType::Merge => "Merge Data File",
            RecType::Table => "Table",
            RecType::Columns => "Parallel Columns",
        };
        // a table or parallel columns: the kind is fixed
        if self.fixed_kind() {
            dlg::choice_off(g, x + 2, y + 1, '1', "~Record Type");
        } else {
            dlg::choice(wp, g, x + 2, y + 1, '1', "~Record Type", false);
        }
        g.text(x + 18, y + 1, &format!("[{kind:<16}↕]"), dlg::BOX);
        dlg::choice(wp, g, x + 42, y + 1, 'O', "~Order", false);
        g.text(x + 52, y + 1, &format!("[{:<11}↕]", if self.def.descending { "Descending" } else { "Ascending" }), dlg::BOX);
        let menu = self.mode == Mode::Menu;
        let at = if menu { self.focus62.at } else { usize::MAX };
        // (the place with the focus: its label in reverse)
        let lit = |g: &mut Grid, cx: usize, cy: usize, label: &str, k: usize| {
            if at == k {
                dlg::label(g, cx + 3, cy, label, true);
            }
        };
        if !self.fixed_kind() {
            lit(g, x + 2, y + 1, "~Record Type", 0);
        }
        lit(g, x + 42, y + 1, "~Order", 1);
        // the keys
        dlg::choice(wp, g, x + 2, y + 3, '2', "Sort ~Keys (Sort Priority)", false);
        lit(g, x + 2, y + 3, "Sort ~Keys (Sort Priority)", 2);
        let (lx, lw, vis) = (x + 40, w - 42, 4);
        dlg::inner(g, lx, y + 3, lw, vis + 2, "");
        let labels = self.def.kind.labels();
        let val_x = |j: usize| lx + 17 + 6 * j;
        g.text(lx + 1, y + 3, "Key Type    Ord", dlg::BOX);
        for (j, l) in labels.iter().enumerate() {
            g.text(val_x(j), y + 3, &format!("{:>5}", l.trim()), dlg::BOX);
        }
        let cur = match self.mode {
            Mode::Keys { key, col, .. } => Some((key, col)),
            _ => None,
        };
        let top = cur.map_or(0, |(k, _)| (k + 1).saturating_sub(vis));
        let mut cursor = None;
        for (r, (k, key)) in self.def.keys.iter().enumerate().skip(top).take(vis).enumerate() {
            let row = y + 4 + r;
            g.text(lx + 2, row, &(k + 1).to_string(), dlg::BOX);
            g.text(lx + 13, row, if self.def.descending != key.against { "↓" } else { "↑" }, dlg::BOX);
            let mut cells = vec![(lx + 5, if key.numeric { "Numeric".to_string() } else { "Alpha".to_string() })];
            cells.extend(key.values(self.def.kind).iter().enumerate().map(|(j, v)| (val_x(j), format!("{v:>5}"))));
            for (c, (cx, v)) in cells.iter().enumerate() {
                let on = cur == Some((k, c + 1));
                let e = g.text(*cx, row, v, if on { dlg::SEL } else { dlg::BOX });
                if on {
                    cursor = Some((e - 1, row));
                }
            }
            wp.hit(row, lx + 1, lx + lw - 1, HitAction::Select(k));
        }
        // select
        let c = dlg::choice(wp, g, x + 2, y + 9, '3', "~Select Records:", false);
        lit(g, x + 2, y + 9, "~Select Records:", 3);
        let sel: String = self.sel_text.iter().collect();
        g.text(c + 1, y + 9, &sel.chars().take(w - 24).collect::<String>(), dlg::BOX);
        if let Mode::Select { pos } = self.mode {
            cursor = Some((c + 1 + pos.min(self.sel_text.len()), y + 9));
        }
        // nothing to select yet: 4 does nothing
        if sel.trim().is_empty() {
            dlg::choice_off(g, x + 2, y + 10, '4', "[ ] Select ~Without Sorting");
        } else {
            let l = format!("{} Select ~Without Sorting", if self.def.select_only { "[X]" } else { "[ ]" });
            dlg::choice(wp, g, x + 2, y + 10, '4', &l, false);
            lit(g, x + 2, y + 10, &l, 4);
        }
        // what the keys do now, and the buttons
        let hint = match self.mode {
            Mode::Keys { .. } => "Type: a Alpha, n Numeric; Order: d down, u up; Right at the end adds a key; Del; F7",
            Mode::Select { .. } => "+(OR), *(AND), =, <>, >, <, >=, <=;  F7 when done",
            Mode::View => "Press F7 when done",
            _ => "",
        };
        g.text(x + 2, y + 11, &hint.chars().take(w - 4).collect::<String>(), dlg::BOX);
        let by = y + H - 2;
        let c = dlg::choice(wp, g, x + 2, by, '5', "~Case", false);
        lit(g, x + 2, by, "~Case", 5);
        g.text(c + 2, by, &format!("[{:<16}↕]", CASES[self.def.case as usize % 3]), dlg::BOX);
        // (Perform Action is the default while an item has the focus)
        let p = PERFORM62;
        let c = dlg::button_hit(wp, g, x + 32, by, "~Perform Action", menu && at <= p, Some(HitAction::Input(Input::Char('p'))));
        let c2 = dlg::button_hit(wp, g, c + 2, by, "View", at == p + 1, Some(HitAction::Input(Input::Char('v'))));
        let c3 = dlg::button(wp, g, c2 + 2, by, "Close", at == p + 2, Input::Func(Func::Exit));
        dlg::button(wp, g, c3 + 2, by, "Cancel", at == p + 3, Input::Func(Func::Cancel));
        let rows = [(2, 1), (42, 1), (2, 3), (2, 9), (2, 10), (2, H - 2)];
        let focus_at = match at {
            k if k < p => Some((x + rows[k].0 + 3, y + rows[k].1)),
            k if k == p + 1 => Some((c + 3, by)),
            k if k == p + 2 => Some((c2 + 3, by)),
            k if k == p + 3 => Some((c3 + 3, by)),
            _ => Some((x + 33, by)),
        };
        if let Mode::Choice(which) = self.mode {
            let (title, items): (&str, &[&str]) = match which {
                5 => ("Action", &["~Select and Sort", "Select ~Only"]),
                6 => ("Order", &["~Ascending", "~Descending"]),
                8 => ("Case", &["~Lowercase First", "~Uppercase First", "~Ignore Case"]),
                _ => ("Record Type", &["~Merge Data File", "~Line", "~Paragraph"]),
            };
            let (pw, ph) = (30, items.len() + 4);
            let (px, py) = (x + 16, y + 2);
            dlg::frame(g, px, py, pw, ph, title);
            for (k, it) in items.iter().enumerate() {
                dlg::choice(wp, g, px + 3, py + 2 + k, (b'1' + k as u8) as char, it, false);
            }
            cursor = Some((px + 3, py + 2));
        }
        g.cursor = match self.mode {
            Mode::View => g.cursor,
            Mode::Menu => focus_at,
            _ => cursor,
        };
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

    /// The lines b 2, c 1, a 3 and Ctrl-F9, 2 in the 6.2 interface.
    fn open() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        LAST.with(|l| *l.borrow_mut() = None);
        let mut wp = Wp::new(80, 25);
        for l in ["b 2", "c 1", "a 3"] {
            keys(&mut wp, l);
            wp.input(Input::Func(Func::Enter));
        }
        wp.input(Input::Func(Func::MergeSort));
        keys(&mut wp, "2");
        wp
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn click(wp: &mut Wp, label: &str) {
        let s = screen(wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find(label).unwrap()].chars().count() + 1, row);
    }

    fn text(wp: &Wp) -> String {
        let e = wp.ed_ref();
        e.doc.plain_text(0, e.doc.len())
    }

    /// Does the choice `label` in `g` have its number and letter marked
    /// (available), or is it all dim?
    fn marked(g: &Grid, label: &str) -> bool {
        let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        let (y, line) = rows.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label}"));
        let x = line[..line.find(label).unwrap()].chars().count();
        (x..x + label.chars().count()).any(|c| g.cells[y * g.cols + c].fg == crate::dlg::MN.fg)
    }

    fn grid(wp: &Wp) -> Grid {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g
    }

    /// 4 Select Without Sorting is dim until there is something to
    /// select; 1 Record Type is dim when the kind is fixed (a table).
    #[test]
    fn choices_that_do_nothing_are_dim() {
        let mut wp = open();
        wp.input(Input::Func(Func::Enter));
        assert!(!marked(&grid(&wp), "4. [ ] Select Without Sorting") && marked(&grid(&wp), "1. Record Type"));
        keys(&mut wp, "3key1>1");
        wp.input(Input::Func(Func::Exit));
        assert!(marked(&grid(&wp), "4. [ ] Select Without Sorting"));
        let s = make(&wp, Src::Screen, None, None, true);
        let mut g = Grid::new(80, 25, wp.theme.normal);
        s.draw62(&wp, &mut g);
        assert!(!marked(&g, "1. Record Type") && marked(&g, "2. Sort Keys"));
        crate::dlg::set(false);
    }

    /// Black & White: all the buttons of the Sort box between parentheses.
    #[test]
    fn the_sort_buttons_in_black_and_white() {
        let mut wp = open();
        wp.settings.colors = "mono".into();
        wp.apply_doc_theme();
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        // (the chosen one reversed between them, the others close round their label)
        for w in ["( Perform Action )", "(View)", "(Close)", "(Cancel)"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // the mouse still presses them
        click(&mut wp, "View)");
        assert!(screen(&wp).contains("Press F7 when done"), "{}", screen(&wp));
        wp.settings.colors = "wp".into();
        wp.apply_doc_theme();
        crate::dlg::set(false);
    }

    /// The background colour of the cell where `s` begins on the screen.
    fn bg(wp: &Wp, s: &str) -> crate::grid::Rgb {
        let g = grid(wp);
        let t = screen(wp);
        let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
        g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
    }

    /// The focus (forum): in both Sort boxes Tab and the arrows reach the
    /// choices and the buttons, Enter does what the key does.
    #[test]
    fn tab_moves_the_focus_in_the_sort_boxes() {
        let mut wp = open();
        // Source and Destination: from OK, Shift-Tab is 4 File, Enter types its name
        assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "x.txt");
        // Tab ends the name and goes to OK; Up Up is 3, Space: the screen again
        wp.input(Input::Func(Func::Tab));
        assert!(screen(&wp).contains("4. [X] File:  [ x.txt"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Up));
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("3. [X] Document on Screen"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Enter));
        // Sort: the focus on Perform Action; Tab to View, Enter views
        assert_eq!(bg(&wp, " Perform Action "), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, " View    Close"), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("Press F7 when done"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Exit));
        // Close, Cancel, 1 Record Type, O Order: Enter turns the order round
        for _ in 0..4 {
            wp.input(Input::Func(Func::Tab));
        }
        assert_eq!(bg(&wp, "Order"), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("[Descending"), "{}", screen(&wp));
        // the letter still works; Shift-Tab and Left back to Perform Action, Enter sorts
        keys(&mut wp, "o");
        for _ in 0..2 {
            wp.input(Input::Func(Func::MarRel));
        }
        wp.input(Input::Func(Func::Left));
        wp.input(Input::Func(Func::Left));
        wp.input(Input::Func(Func::Left));
        assert_eq!(bg(&wp, " Perform Action "), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "a 3\nb 2\nc 1\n");
        crate::dlg::set(false);
    }

    #[test]
    fn the_sort_boxes_of_6_2() {
        let mut wp = open();
        let s = screen(&wp);
        for w in ["═ Sort (Source and Destination) ═", "─From (Source)─", "1. [X] Document on Screen", "2. [ ] File:", "─To (Destination)─", "3. [X] Document on Screen", "4. [ ] File:", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // 4 takes a file name, 3 is the screen again
        keys(&mut wp, "4out.txt");
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("4. [X] File:  [ out.txt") && screen(&wp).contains("3. [ ] Document on Screen"), "{}", screen(&wp));
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("3. [X] Document on Screen"));
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        for w in ["═ Sort ═", "1. Record Type", "[Line", "O. Order", "[Ascending", "2. Sort Keys (Sort Priority)", "Key Type    Ord", "Field", "Word", "1  Alpha   ↑", "3. Select Records:", "4. [ ] Select Without Sorting", " Perform Action ", " View ", " Close ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(s.lines().all(|l| l.chars().count() <= 80));
        assert!(s.contains("b 2"), "the text stays above the box:\n{s}");
        // 1 Record Type, O Order, 2 Sort Keys, 3 Select Records, 4 Select Without Sorting
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("═ Record Type ═") && screen(&wp).contains("3. Paragraph"), "{}", screen(&wp));
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("[Paragraph") && screen(&wp).contains("Line─Field"), "{}", screen(&wp));
        keys(&mut wp, "12o");
        assert!(screen(&wp).contains("[Line") && screen(&wp).contains("[Descending") && screen(&wp).contains("1  Alpha   ↓"), "{}", screen(&wp));
        keys(&mut wp, "o2n");
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Right));
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("1  Numeric ↑       1     2") && screen(&wp).contains("a Alpha, n Numeric; Order: d down, u up"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Exit));
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("4. [ ] Select Without Sorting"), "nothing to select yet");
        keys(&mut wp, "3key1>1");
        wp.input(Input::Func(Func::Exit));
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("3. Select Records: key1>1") && screen(&wp).contains("4. [X] Select Without Sorting"), "{}", screen(&wp));
        // 5 Case: a box of three; 6 to 9 are no choices; Perform Action
        assert!(screen(&wp).contains("5. Case  [Lowercase First ↕]"), "{}", screen(&wp));
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("═ Case ═") && screen(&wp).contains("2. Uppercase First") && screen(&wp).contains("3. Ignore Case"), "{}", screen(&wp));
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("5. Case  [Uppercase First ↕]"), "{}", screen(&wp));
        keys(&mut wp, "c1");
        keys(&mut wp, "6789");
        assert!(screen(&wp).contains("═ Sort ═"));
        keys(&mut wp, "p");
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "b 2\na 3\n");
        // the mouse: a key of the list, a choice, Perform Action
        let mut wp = open();
        wp.input(Input::Func(Func::Enter));
        click(&mut wp, "1  Alpha");
        keys(&mut wp, "n");
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Right));
        keys(&mut wp, "2");
        wp.input(Input::Func(Func::Exit));
        click(&mut wp, "O. Order");
        click(&mut wp, " Perform Action ");
        assert_eq!(text(&wp), "a 3\nb 2\nc 1\n");
        // an order per key: the first field down, the number in the second up
        crate::dlg::set(true);
        LAST.with(|l| *l.borrow_mut() = None);
        let mut wp = Wp::new(80, 25);
        for l in ["a 2", "b 1", "a 1", "b 2"] {
            keys(&mut wp, l);
            wp.input(Input::Func(Func::Enter));
        }
        wp.input(Input::Func(Func::MergeSort));
        keys(&mut wp, "2");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "2d");
        for _ in 0..3 {
            wp.input(Input::Func(Func::Right));
        }
        keys(&mut wp, "nu");
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Right));
        keys(&mut wp, "2");
        let s = screen(&wp);
        assert!(s.contains("1  Alpha   ↓") && s.contains("2  Numeric ↑       1     2"), "{s}");
        wp.input(Input::Func(Func::Exit));
        keys(&mut wp, "p");
        assert_eq!(text(&wp), "b 1\nb 2\na 1\na 2\n");
        // 5.1 is what it was
        crate::dlg::set(false);
        LAST.with(|l| *l.borrow_mut() = None);
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(Func::MergeSort));
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("Input file to sort: (Screen)"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("1 Perform Action; 2 View; 3 Keys; 4 Select; 5 Action; 6 Order; 7 Type: 0") && screen(&wp).contains("Sort by Line"), "{}", screen(&wp));
        // the case is an extra of 6 Order
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("Order: 1 Ascending; 2 Descending; 3 Case: 0"), "{}", screen(&wp));
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("Case: 1 Lowercase First; 2 Uppercase First; 3 Ignore Case: 0"), "{}", screen(&wp));
        keys(&mut wp, "u");
        assert!(screen(&wp).contains("Uppercase First") && screen(&wp).contains("1 Perform Action;"), "{}", screen(&wp));
    }
}
