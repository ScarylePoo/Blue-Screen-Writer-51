//! Tab Set in the 6.x interface: the box with the ruler and the text under
//! it, Absolute / Relative, the four kinds of tab, Dot Leader, Set Tab,
//! Repeat Every, Clear One and Clear All.  6.2 has letters here, no numbers.

use super::*;
use crate::dlg;
use crate::ui::HitAction;

/// The places of the box after the ruler (0), in the order Tab takes
/// them: the key each acts with (Enter or Space on it); then OK, Cancel.
const PLACES: [char; 11] = ['b', 'e', 't', 'l', 'r', 'c', 'd', 's', 'p', 'o', 'a'];
const OK_AT: usize = PLACES.len() + 1;
const N_PLACES: usize = PLACES.len() + 3;

impl TabRuler {
    /// The focus of the box (6.2): Tab and Shift-Tab leave the ruler, where
    /// the arrows stay the ruler's own; away from it the arrows move the
    /// focus too, and Enter or Space acts on it.  None: not a key of the
    /// focus; Some(None): done; Some(Some(k)): do `k` instead.
    pub(super) fn focus62(&mut self, i: &Input) -> Option<Option<Input>> {
        let ruler = self.focus.at == 0;
        let step = dlg::focus_step(i).is_some() && !(ruler && matches!(i, Input::Func(Func::Up | Func::Down | Func::Left | Func::Right)));
        if step {
            // (a number being typed is set first)
            if !self.typed.is_empty() {
                self.key62(&Input::Func(Func::Enter));
            }
            self.repeat = false;
            self.focus.key(i, N_PLACES);
            return Some(None);
        }
        if !self.typed.is_empty() || self.repeat {
            return None;
        }
        match (i, self.focus.at) {
            (Input::Func(Func::Enter) | Input::Char(' '), k @ 1..=11) => Some(Some(Input::Char(PLACES[k - 1]))),
            (Input::Func(Func::Enter) | Input::Char(' '), OK_AT) => Some(Some(Input::Func(Func::Exit))),
            (Input::Func(Func::Enter) | Input::Char(' '), _) if self.focus.at > OK_AT => Some(Some(Input::Func(Func::Cancel))),
            _ => None,
        }
    }

    /// A key in the 6.x interface; `false`: it does what it does in 5.1.
    pub(super) fn key62(&mut self, i: &Input) -> bool {
        let c = match i {
            // Enter with nothing typed is OK, the button it chooses
            Input::Func(Func::Enter) if self.typed.is_empty() => return false,
            Input::Func(Func::Enter) if self.repeat => {
                let s = std::mem::take(&mut self.typed);
                self.repeat = false;
                if let Some(step) = parse_measure(&s).filter(|s| *s > 0) {
                    let (start, kind, dot) = (self.pos, self.kind, self.dot);
                    self.tabs.stops.retain(|t| t.pos < start);
                    let mut p = start;
                    while p < 8 * 1200 * 2 {
                        self.tabs.stops.push(TabStop { pos: p, kind, dot_leader: dot });
                        p += step;
                    }
                    self.changed = true;
                }
                return true;
            }
            Input::Func(Func::Enter) => {
                let s = std::mem::take(&mut self.typed);
                if let Some(p) = parse_measure(&s) {
                    self.set_at(p, self.kind, self.dot);
                    self.pos = p;
                }
                return true;
            }
            Input::Func(Func::Cancel | Func::Esc) if !self.typed.is_empty() || self.repeat => {
                self.typed.clear();
                self.repeat = false;
                return true;
            }
            Input::Func(Func::Backspace) if !self.typed.is_empty() => {
                self.typed.pop();
                return true;
            }
            Input::Char(c) => c.to_ascii_lowercase(),
            _ => return false,
        };
        let pos = self.pos;
        match c {
            'l' | 'r' | 'c' | 'd' => {
                self.kind = [TabKind::Left, TabKind::Right, TabKind::Center, TabKind::Decimal]["lrcd".find(c).unwrap_or(0)];
                self.set_at(pos, self.kind, self.dot);
            }
            'b' if self.tabs.relative => return self.key62_type(),
            'e' if !self.tabs.relative => return self.key62_type(),
            'b' | 'e' => {}
            't' => {
                self.dot = !self.dot;
                let dot = self.dot;
                if let Some(t) = self.tabs.stops.iter_mut().find(|t| t.pos == pos) {
                    t.dot_leader = dot;
                    self.changed = true;
                }
            }
            's' => {
                self.repeat = false;
                self.typed.clear();
            }
            'p' => {
                self.repeat = true;
                self.typed.clear();
            }
            'o' => {
                self.tabs.stops.retain(|t| t.pos != pos);
                self.changed = true;
            }
            'a' => {
                self.tabs.stops.clear();
                self.changed = true;
            }
            _ => return false,
        }
        true
    }

    /// Absolute <-> Relative: the tabs stay where they are on the page.
    fn key62_type(&mut self) -> bool {
        let old = self.base();
        self.tabs.relative = !self.tabs.relative;
        let new = self.base();
        for t in &mut self.tabs.stops {
            t.pos += old - new;
        }
        self.pos += old - new;
        self.changed = true;
        true
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (g.cols.saturating_sub(4).max(60).min(g.cols), g.rows.saturating_sub(2).min(23));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Tab Set");
        let (ix, iw) = (x + 1, w - 2);
        let base = self.base();
        let col_of = |pos: i32| -> Option<usize> { Some((pos + base) / COL_WPU).filter(|c| *c >= 0 && (*c as usize) < iw).map(|c| ix + c as usize) };
        // the left margin, the ruler, the tabs
        let lcol = (self.left_margin / COL_WPU).clamp(0, iw as i32 - 1) as usize;
        g.fill_row(y + 1, ix, ix + lcol, '░', dlg::BOX);
        g.put(ix + lcol, y + 1, '>', dlg::BOX);
        for c in 0..iw {
            let wpu = c as i32 * COL_WPU - base;
            g.put(ix + c, y + 2, if wpu % 600 == 0 { '|' } else { '.' }, dlg::BOX);
            wp.hit(y + 2, ix + c, ix + c + 1, HitAction::Select(c));
            wp.hit(y + 3, ix + c, ix + c + 1, HitAction::Select(c));
        }
        for c in 0..iw {
            let wpu = c as i32 * COL_WPU - base;
            if wpu % 1200 == 0 {
                let n = wpu / 1200;
                let label = if !self.tabs.relative { format!("{n}\"") } else if n < 0 { format!("{n}\"") } else { format!("+{n}\"") };
                let lead = label.chars().count() - 2;
                let from = (ix + c).saturating_sub(lead).max(ix);
                if from + label.chars().count() <= ix + iw {
                    g.text(from, y + 2, &label, dlg::BOX);
                }
            }
        }
        for t in &self.tabs.stops {
            if let Some(c) = col_of(t.pos) {
                let ch = match t.kind {
                    TabKind::Left => 'L',
                    TabKind::Center => 'C',
                    TabKind::Right => 'R',
                    TabKind::Decimal => 'D',
                };
                g.put(c, y + 3, ch, if t.dot_leader { dlg::BOX.reverse() } else { dlg::BOX });
            }
        }
        // the text from the line of the cursor on
        let e = wp.ed_ref();
        let first = e.layout.line_of(e.cursor);
        let room = h.saturating_sub(10);
        for (r, line) in e.layout.lines.iter().skip(first).take(room).enumerate() {
            for cell in &line.cells {
                if cell.col >= 0 && (cell.col as usize) < iw {
                    g.put(ix + cell.col as usize, y + 4 + r, cell.ch, dlg::BOX);
                }
            }
        }
        // the choices
        let by = y + h - 5;
        let at = self.tabs.stops.iter().find(|t| t.pos == self.pos);
        let kind = at.map(|t| t.kind).unwrap_or(self.kind);
        let dot = at.map(|t| t.dot_leader).unwrap_or(self.dot);
        let f = |key: char| self.focus.at > 0 && PLACES.get(self.focus.at - 1) == Some(&key);
        let radio = |g: &mut Grid, cx: usize, row: usize, on: bool, label: &str| {
            let c = g.text(cx, row, if on { "(■) " } else { "( ) " }, dlg::BOX);
            let e = dlg::label(g, c, row, label, dlg::mnemonic(label).is_some_and(f));
            if let Some(m) = dlg::mnemonic(label) {
                wp.hit(row, cx, e, HitAction::Input(Input::Char(m)));
            }
        };
        radio(g, x + 2, by, !self.tabs.relative, "A~bsolute");
        radio(g, x + 2, by + 1, self.tabs.relative, "R~elative");
        radio(g, x + 17, by, kind == TabKind::Left, "~Left");
        radio(g, x + 17, by + 1, kind == TabKind::Right, "~Right");
        radio(g, x + 17, by + 2, kind == TabKind::Center, "~Center");
        radio(g, x + 17, by + 3, kind == TabKind::Decimal, "~Decimal");
        let c = g.text(x + 2, by + 3, if dot { "[X] " } else { "[ ] " }, dlg::BOX);
        let e = dlg::label(g, c, by + 3, "Do~t Leader", f('t'));
        wp.hit(by + 3, x + 2, e, HitAction::Input(Input::Char('t')));
        let (sx, rx, fw) = (x + 28, x + 50, 22);
        dlg::inner(g, sx, by, fw, 3, if self.tabs.relative { "Relative to Margin" } else { "Absolute" });
        dlg::inner(g, rx, by, fw, 3, "");
        let c = dlg::label(g, sx + 1, by + 1, "~Set Tab:", f('s')) + 2;
        let set = if self.repeat || self.typed.is_empty() { fmt_inches(self.pos) } else { self.typed.clone() };
        let se = g.text(c, by + 1, &set, dlg::BOX);
        wp.hit(by + 1, sx, sx + fw, HitAction::Input(Input::Char('s')));
        let c = dlg::label(g, rx + 1, by + 1, "Re~peat Every:", f('p')) + 2;
        let re = g.text(c, by + 1, &if self.repeat { self.typed.clone() } else { fmt_inches(0) }, dlg::BOX);
        wp.hit(by + 1, rx, rx + fw, HitAction::Input(Input::Char('p')));
        let c = dlg::label(g, x + 30, by + 3, "Clear ~One", f('o'));
        wp.hit(by + 3, x + 30, c, HitAction::Input(Input::Char('o')));
        let c = dlg::label(g, x + 43, by + 3, "Clear ~All", f('a'));
        wp.hit(by + 3, x + 43, c, HitAction::Input(Input::Char('a')));
        let b = dlg::button(wp, g, x + w - 19, by + 3, "OK", self.focus.is(OK_AT), Input::Func(Func::Exit));
        dlg::button(wp, g, b + 2, by + 3, "Cancel", self.focus.is(OK_AT + 1), Input::Func(Func::Cancel));
        // (the cursor on the item with the focus, as 6.2 puts it)
        let place = match self.focus.at {
            0 => None,
            1 | 3 => Some((x + 6, by + (self.focus.at - 1) * 3 / 2)),
            2 => Some((x + 6, by + 1)),
            k @ 4..=7 => Some((x + 21, by + k - 4)),
            8 => Some((sx + 1, by + 1)),
            9 => Some((rx + 1, by + 1)),
            10 => Some((x + 30, by + 3)),
            11 => Some((x + 43, by + 3)),
            OK_AT => Some((x + w - 18, by + 3)),
            _ => Some((b + 3, by + 3)),
        };
        g.cursor = if self.repeat {
            Some((re, by + 1))
        } else if !self.typed.is_empty() {
            Some((se, by + 1))
        } else if place.is_some() {
            place
        } else {
            Some((col_of(self.pos).unwrap_or(ix), y + 3))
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

    /// Tab Set of the 6.2 interface over a document with some text.
    fn open() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        keys(&mut wp, "some text");
        let r = TabRuler::new(&wp);
        wp.push(Box::new(r));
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

    /// The tabs the box left in the document: (position, kind, dot leader).
    fn tabs(wp: &Wp) -> (bool, Vec<(i32, TabKind, bool)>) {
        let t = wp.ed_ref().doc.els.iter().find_map(|e| match e {
            El::Code(Code::TabSet(t)) => Some(t.clone()),
            _ => None,
        });
        let t = t.expect("a [Tab Set] code");
        (t.relative, t.stops.iter().map(|s| (s.pos, s.kind, s.dot_leader)).collect())
    }

    #[test]
    fn the_tab_set_box_of_6_2() {
        let mut wp = open();
        let s = screen(&wp);
        for w in ["═ Tab Set ═", "░░░░░░░░░░>", "+0\"", "+1\"", "some text", "Absolute", "(■) Relative", "(■) Left", "( ) Right", "( ) Center", "( ) Decimal", "[ ] Dot Leader", "─Relative to Margin─", "Set Tab:", "Repeat Every:", "Clear One", "Clear All", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // Clear All, Set Tab with a kind and the dot leader, Repeat Every
        keys(&mut wp, "atcs2.5");
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        assert!(s.contains("(■) Center") && s.contains("[X] Dot Leader"), "{s}");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        // (the kind was set at the cursor too: 0", then the typed 2.5")
        assert_eq!(tabs(&wp), (true, vec![(0, TabKind::Center, true), (3000, TabKind::Center, true)]));
        let mut wp = open();
        keys(&mut wp, "ap1");
        assert!(screen(&wp).contains("Repeat Every:  1"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Enter));
        let (rel, t) = tabs(&wp);
        assert!(rel && t.len() > 5 && t[0] == (0, TabKind::Left, false) && t[1].0 == 1200 && t[2].0 == 2400, "{t:?}");
        // Absolute: the tabs stay where they were on the page; Clear One; Right at the cursor
        let mut wp = open();
        keys(&mut wp, "a");
        wp.input(Input::Func(Func::Right));
        keys(&mut wp, "rb");
        let s = screen(&wp);
        assert!(s.contains("(■) Absolute") && s.contains("( ) Relative") && s.contains("─Absolute─") && s.contains("(■) Right"), "{s}");
        wp.input(Input::Func(Func::Right));
        keys(&mut wp, "d");
        wp.input(Input::Func(Func::Left));
        keys(&mut wp, "o");
        wp.input(Input::Func(Func::Exit));
        assert_eq!(tabs(&wp), (false, vec![(1200 + 2 * COL_WPU, TabKind::Decimal, false)]));
        // the mouse: a place on the ruler, a kind, Cancel
        let mut wp = open();
        keys(&mut wp, "a");
        click(&mut wp, "+2\"");
        click(&mut wp, "Center");
        click(&mut wp, "Relative");
        click(&mut wp, " OK ");
        assert_eq!(tabs(&wp), (true, vec![(2400, TabKind::Center, false)]));
        let mut wp = open();
        keys(&mut wp, "a");
        click(&mut wp, " Cancel ");
        assert!(!wp.has_screens() && !wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::TabSet(_)))));
        // the focus: Tab leaves the ruler for Absolute, the arrows move it
        // away from the ruler, Space and Enter choose
        let mut wp = open();
        wp.input(Input::Func(Func::Tab));
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("(■) Absolute"), "{}", screen(&wp));
        for _ in 0..3 {
            wp.input(Input::Func(Func::Tab));
        }
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("(■) Right"), "{}", screen(&wp));
        for _ in 0..5 {
            wp.input(Input::Func(Func::MarRel));
        }
        // back on the ruler the arrows are the ruler's own
        wp.input(Input::Func(Func::Right));
        keys(&mut wp, "c");
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::Up));
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let s = screen(&wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(" OK ")).unwrap();
        let col = line[..line.find(" OK ").unwrap()].chars().count();
        assert_eq!(g.cells[row * g.cols + col + 1].bg, dlg::SEL.bg, "OK has the focus");
        wp.input(Input::Func(Func::Enter));
        let (rel, t) = tabs(&wp);
        assert!(!rel && t.contains(&(1200, TabKind::Right, false)) && t.contains(&(1200 + COL_WPU, TabKind::Center, false)), "{t:?}");
        // Enter on Cancel
        let mut wp = open();
        keys(&mut wp, "a");
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens() && !wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::TabSet(_)))));
        // 5.1 is what it was
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let r = TabRuler::new(&wp);
        wp.push(Box::new(r));
        let s = screen(&wp);
        assert!(s.contains("Left; Center; Right; Decimal; .= Dot Leader; Press Exit when done.") && s.contains("Type: Relative to Margin"), "{s}");
        keys(&mut wp, "t");
        assert!(screen(&wp).contains("Type: Absolute"));
    }
}
