//! Format: Line → Tab Set — the WP 5.1 tab ruler editor.

use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::layout::COL_WPU;
use crate::ui::{Outcome, Screen, Wp};

#[path = "tabset62.rs"]
mod tabset62;

pub struct TabRuler {
    tabs: TabSet,
    left_margin: i32,
    /// cursor position in WPU, relative to the left margin when relative
    pos: i32,
    typed: String,
    changed: bool,
    /// 6.x interface: the kind of tab and the dot leader chosen last, and
    /// whether the typed number is for Repeat Every
    kind: TabKind,
    dot: bool,
    repeat: bool,
    /// 6.x interface: the place Tab moves to (the ruler, the choices, the buttons)
    focus: crate::dlg::Focus,
}

impl TabRuler {
    pub fn new(wp: &Wp) -> TabRuler {
        let e = wp.ed_ref();
        let f = e.format_state_at(e.cursor);
        TabRuler { tabs: f.tabs, left_margin: f.left, pos: 0, typed: String::new(), changed: false, kind: TabKind::Left, dot: false, repeat: false, focus: crate::dlg::Focus::new(0) }
    }

    fn base(&self) -> i32 {
        if self.tabs.relative { self.left_margin } else { 0 }
    }

    fn set_at(&mut self, pos: i32, kind: TabKind, dot: bool) {
        self.tabs.stops.retain(|t| t.pos != pos);
        self.tabs.stops.push(TabStop { pos, kind, dot_leader: dot });
        self.tabs.stops.sort_by_key(|t| t.pos);
        self.changed = true;
    }
}

impl Screen for TabRuler {
    fn full_screen(&self) -> bool {
        false
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        // (6.x interface) a click on the ruler
        self.pos = n as i32 * COL_WPU - self.base();
        self.focus = crate::dlg::Focus::new(0);
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if crate::dlg::on() {
            match self.focus62(i) {
                Some(None) => return Outcome::Keep,
                Some(Some(k)) => return self.input(wp, &k),
                None => {}
            }
        }
        if crate::dlg::on() && self.key62(i) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) if crate::dlg::on() && self.typed.is_empty() => return self.input(wp, &Input::Func(Func::Exit)),
            Input::Func(Func::Left) => self.pos -= COL_WPU,
            Input::Func(Func::Right) => self.pos += COL_WPU,
            Input::Func(Func::Up) => {
                if let Some(t) = self.tabs.stops.iter().rev().find(|t| t.pos < self.pos) {
                    self.pos = t.pos;
                }
            }
            Input::Func(Func::Down) => {
                if let Some(t) = self.tabs.stops.iter().find(|t| t.pos > self.pos) {
                    self.pos = t.pos;
                }
            }
            Input::Func(Func::Home) => {}
            Input::Func(Func::Del) | Input::Func(Func::Backspace) => {
                let p = self.pos;
                self.tabs.stops.retain(|t| t.pos != p);
                self.changed = true;
            }
            Input::Func(Func::DelEol) => {
                let p = self.pos;
                self.tabs.stops.retain(|t| t.pos < p);
                self.changed = true;
            }
            // (5.1: a period on a tab makes it a dot-leader tab; a period
            // inside a number being typed is the decimal point)
            Input::Char(c) if (c.is_ascii_digit() || *c == '.' || *c == ',' || *c == '-' || *c == '"') && !(*c == '.' && self.typed.is_empty() && !crate::dlg::on()) => self.typed.push(*c),
            Input::Char(c) => {
                let pos = self.pos;
                match c.to_ascii_lowercase() {
                    'l' => self.set_at(pos, TabKind::Left, false),
                    'c' => self.set_at(pos, TabKind::Center, false),
                    'r' => self.set_at(pos, TabKind::Right, false),
                    'd' => self.set_at(pos, TabKind::Decimal, false),
                    't' => {
                        // Type: toggle Absolute / Relative to margin
                        let base_old = self.base();
                        self.tabs.relative = !self.tabs.relative;
                        let base_new = self.base();
                        for t in &mut self.tabs.stops {
                            t.pos += base_old - base_new;
                        }
                        self.changed = true;
                    }
                    '.' => {
                        if let Some(t) = self.tabs.stops.iter_mut().find(|t| t.pos == pos) {
                            t.dot_leader = !t.dot_leader;
                            self.changed = true;
                        }
                    }
                    _ => {}
                }
            }
            Input::Func(Func::Enter) => {
                // "n" sets a tab; "start,step" sets evenly spaced tabs
                let s = std::mem::take(&mut self.typed);
                if let Some((a, b)) = s.split_once(',') {
                    if let (Some(start), Some(step)) = (parse_measure(a), parse_measure(b)) {
                        if step > 0 {
                            self.tabs.stops.retain(|t| t.pos < start);
                            let mut p = start;
                            while p < 8 * 1200 * 2 {
                                self.tabs.stops.push(TabStop { pos: p, kind: TabKind::Left, dot_leader: false });
                                p += step;
                            }
                            self.changed = true;
                        }
                    }
                } else if let Some(p) = parse_measure(&s) {
                    self.set_at(p, TabKind::Left, false);
                    self.pos = p;
                }
            }
            Input::Func(Func::Exit) => {
                if self.changed {
                    let t = self.tabs.clone();
                    wp.ed().insert_format(Code::TabSet(t));
                    wp.after_edit();
                }
                return Outcome::Close;
            }
            Input::Func(Func::Cancel) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 16 {
            return self.draw62(wp, g);
        }
        let st = wp.theme.normal;
        let rows = g.rows;
        // clear the lower part, show ruler and help
        for r in rows - 6..rows {
            g.fill_row(r, 0, g.cols, ' ', st);
        }
        let ruler_row = rows - 5;
        let base = self.base();
        // measures every inch
        for c in 0..g.cols {
            let wpu = c as i32 * COL_WPU - base;
            if wpu % 1200 == 0 {
                g.text(c, ruler_row - 1, &format!("|{}\"", wpu / 1200), st);
            }
        }
        g.fill_row(ruler_row, 0, g.cols, '▀', st);
        let lcol = (self.left_margin / COL_WPU) as usize;
        g.put(lcol, ruler_row, '[', st);
        for t in &self.tabs.stops {
            let c = (t.pos + base) / COL_WPU;
            if c >= 0 && (c as usize) < g.cols {
                let ch = match t.kind {
                    TabKind::Left => 'L',
                    TabKind::Center => 'C',
                    TabKind::Right => 'R',
                    TabKind::Decimal => 'D',
                };
                g.put(c as usize, ruler_row, ch, if t.dot_leader { st.reverse() } else { wp.theme.bold });
            }
        }
        let cc = ((self.pos + base) / COL_WPU).clamp(0, g.cols as i32 - 1) as usize;
        g.cursor = Some((cc, ruler_row));
        g.text(0, rows - 3, "Delete EOL (clear tabs); Enter Number (set tab); Del (clear tab);", st);
        g.text(0, rows - 2, "Left; Center; Right; Decimal; .= Dot Leader; Press Exit when done.", st);
        let ty = if self.tabs.relative { "Relative to Margin" } else { "Absolute" };
        g.text(0, rows - 1, &format!("Type: {ty}   {}", self.typed), st);
        let _ = fmt_inches(self.pos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 5.1: a period on a tab toggles its dot leader; in a number it is the
    /// decimal point.
    #[test]
    fn period_sets_a_dot_leader() {
        let mut wp = Wp::new(80, 25);
        let mut t = TabRuler::new(&wp);
        let key = |t: &mut TabRuler, wp: &mut Wp, i: Input| {
            t.input(wp, &i);
        };
        for c in "2.5".chars() {
            key(&mut t, &mut wp, Input::Char(c));
        }
        key(&mut t, &mut wp, Input::Func(Func::Enter));
        let at = |t: &TabRuler| t.tabs.stops.iter().find(|s| s.pos == t.pos).cloned();
        let stop = at(&t).expect("a tab at 2.5\"");
        assert_eq!(stop.pos, 3000);
        assert!(!stop.dot_leader && stop.kind == TabKind::Left);
        key(&mut t, &mut wp, Input::Char('.'));
        assert!(at(&t).unwrap().dot_leader && t.typed.is_empty());
        key(&mut t, &mut wp, Input::Char('.'));
        assert!(!at(&t).unwrap().dot_leader);
        // a decimal tab with a dot leader, kept in the code
        key(&mut t, &mut wp, Input::Char('d'));
        key(&mut t, &mut wp, Input::Char('.'));
        key(&mut t, &mut wp, Input::Func(Func::Exit));
        let found = wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::TabSet(ts)) if ts.stops.iter().any(|s| s.kind == TabKind::Decimal && s.dot_leader)));
        assert!(found, "{:?}", wp.ed_ref().doc.els);
    }
}
