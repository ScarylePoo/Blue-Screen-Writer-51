//! The colours editor in the 6.x interface: the box Edit Text Screen
//! Colors (1 Text Attributes or 2 Menus & Dialogs, 3 the list, 4 Color,
//! N Name Search; R and T for the RGB value and the reset 5.1 has on 1
//! and 2) with its samples, and the box Colors with every foreground on
//! every background.

use super::*;
use crate::dlg;

const NAMES: [&str; 16] = ["Black", "Blue", "Green", "Cyan", "Red", "Magenta", "Brown", "Light Gray", "Dark Gray", "Light Blue", "Light Green", "Light Cyan", "Light Red", "Light Magenta", "Yellow", "White"];
/// Rows of the list of attributes on a screen of `rows` lines.
fn vis(rows: usize) -> usize {
    if rows >= 25 { 10 } else { 8 }
}

impl ColorSetup {
    /// The name of row `k` of the list.
    fn name(&self, k: usize) -> &'static str {
        if self.boxes { BOX_ITEMS[k].0 } else { ITEMS[k].0 }
    }

    /// The colours of row `k`.
    fn pair(&self, wp: &Wp, k: usize) -> (u8, u8) {
        let c = current(&wp.settings);
        if self.boxes { c.box_pairs()[k] } else { c.pairs()[k] }
    }
}

/// The style a row of the list gives its colours to, in the theme in use.
fn sample(th: &Theme, what: What) -> Style {
    let one = |a: Attr| AttrSet(a.bit());
    match what {
        What::Normal => th.normal,
        What::Block => th.block,
        What::Attr(a) => th.for_attrs(one(a)),
        What::BoldUnderline => th.for_attrs(AttrSet(Attr::Bold.bit() | Attr::Underline.bit())),
        What::Other => th.for_attrs(AttrSet(Attr::Bold.bit() | Attr::Italic.bit())),
        What::Code => th.code,
        What::CodeCursor => th.code_cursor,
    }
}

impl ColorSetup {
    /// A key in the 6.x interface; `None`: it does what it does in 5.1.
    pub(super) fn key62(&mut self, wp: &mut Wp, i: &Input) -> Option<Outcome> {
        // the box Colors: the arrows choose, Enter takes both colours; Tab
        // goes to OK and Cancel (where the arrows move on, Enter presses)
        if let Some((f, b)) = self.pick {
            let grid = self.pick_focus.is(0) && !matches!(i, Input::Func(Func::Tab | Func::MarRel));
            if !grid && self.pick_focus.key(i, 3) {
                return Some(Outcome::Keep);
            }
            if !self.pick_focus.is(0) && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                if self.pick_focus.is(1) {
                    self.set(wp, f, b);
                }
                self.pick = None;
                return Some(Outcome::Keep);
            }
            match i {
                Input::Func(Func::Left) => self.pick = Some((f.saturating_sub(1), b)),
                Input::Func(Func::Right) => self.pick = Some(((f + 1).min(15), b)),
                Input::Func(Func::Up) => self.pick = Some((f, b.saturating_sub(1))),
                Input::Func(Func::Down) => self.pick = Some((f, (b + 1).min(15))),
                Input::Func(Func::Enter | Func::Exit) => {
                    self.set(wp, f, b);
                    self.pick = None;
                }
                Input::Func(Func::Cancel | Func::Esc) => self.pick = None,
                _ => {}
            }
            return Some(Outcome::Keep);
        }
        if let Some(s) = self.search.as_mut() {
            match i {
                Input::Char(c) => {
                    s.push(*c);
                    let low = s.to_lowercase();
                    if let Some(k) = (0..self.count()).position(|k| self.name(k).to_lowercase().starts_with(&low)) {
                        self.row = k;
                    }
                }
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                _ => self.search = None,
            }
            return Some(Outcome::Keep);
        }
        // the focus: Tab and Shift-Tab (and the arrows away from the list)
        // go over 1, 2, the list, 4, R, T, N, OK, Cancel; Enter or Space
        // acts on it
        let list = self.focus.is(2) && matches!(i, Input::Func(Func::Up | Func::Down));
        if !list && self.focus.key(i, 9) {
            return Some(Outcome::Keep);
        }
        if !self.focus.is(2) && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            let k = match self.focus.at {
                0 => Input::Char('1'),
                1 => Input::Char('2'),
                3 => Input::Char('4'),
                4 => Input::Char('r'),
                5 => Input::Char('t'),
                6 => Input::Char('n'),
                7 => Input::Func(Func::Exit),
                _ => Input::Func(Func::Cancel),
            };
            return Some(self.input(wp, &k));
        }
        let Input::Char(c) = i else { return None };
        Some(match c.to_ascii_lowercase() {
            '4' | 'c' => {
                let (f, b) = self.pair(wp, self.row);
                self.pick = Some((f as usize, b as usize));
                self.pick_focus = dlg::Focus::new(0);
                Outcome::Keep
            }
            '1' | '2' => {
                let boxes = *c == '2';
                if boxes != self.boxes {
                    (self.boxes, self.row) = (boxes, 0);
                }
                Outcome::Keep
            }
            'n' => {
                self.search = Some(String::new());
                Outcome::Keep
            }
            'r' => return self.input51(wp, &Input::Char('1')),
            't' => return self.input51(wp, &Input::Char('2')),
            '0' => return None,
            _ => Outcome::Keep,
        })
    }

    fn input51(&mut self, wp: &mut Wp, i: &Input) -> Option<Outcome> {
        crate::dlg::set(false);
        let out = self.input(wp, i);
        crate::dlg::set(true);
        Some(out)
    }

    /// Both colours of the attribute (or part of the boxes) of the bar.
    fn set(&self, wp: &mut Wp, f: usize, b: usize) {
        let (row, boxes) = (self.row, self.boxes);
        edit(wp, |c| {
            if boxes {
                let mut p = c.box_pairs();
                p[row] = (f as u8, b as u8);
                c.boxes = p.map(Some);
            } else {
                let mut p = c.pairs();
                p[row] = (f as u8, b as u8);
                c.items = p.map(Some);
            }
        });
    }

    /// A click in the box Colors.
    pub(super) fn pick62(&mut self, wp: &mut Wp, n: usize) {
        self.set(wp, n % 16, n / 16 % 16);
        self.pick = None;
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let th = &wp.theme;
        let (w, h) = (80.min(g.cols), if g.rows >= 25 { 25 } else { 23 });
        let vis = vis(g.rows);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Edit Text Screen Colors");
        // what is edited: the text or the boxes
        dlg::inner(g, x + 2, y + 2, 26, 4, "Colors To Edit");
        for (k, label) in ["Text Attributes", "Menus & Dialogs"].into_iter().enumerate() {
            let c = g.text(x + 3, y + 3 + k, &format!("{}.", k + 1), dlg::MN);
            let on = self.boxes == (k == 1);
            let c = g.text(c, y + 3 + k, &format!(" ({}) ", if on { '■' } else { ' ' }), dlg::BOX);
            let e = dlg::label(g, c, y + 3 + k, label, self.focus.is(k));
            wp.hit(y + 3 + k, x + 3, e, HitAction::Input(Input::Char((b'1' + k as u8) as char)));
        }
        let c = g.text(x + 34, y + 2, "Name:  ", dlg::BOX);
        g.text(c, y + 2, &format!("[{}]", crate::schemes::name_in_use(&wp.settings)), dlg::BOX);
        // the list
        let (lx, lw, ly) = (x + 2, 26, y + 7);
        dlg::inner(g, lx, ly, lw, vis + 2, if self.boxes { "~3. Menus & Dialogs" } else { "~3. ~Attributes" });
        let top = if self.row >= vis { self.row + 1 - vis } else { 0 };
        for r in 0..vis.min(self.count() - top) {
            let k = top + r;
            let st = if k == self.row { dlg::SEL } else { dlg::BOX };
            g.fill_row(ly + 1 + r, lx + 1, lx + lw - 1, ' ', st);
            g.text(lx + 2, ly + 1 + r, self.name(k), st);
            wp.hit(ly + 1 + r, lx + 1, lx + lw - 1, HitAction::Select(k * 2));
        }
        // the samples: every attribute in its colours, or a box
        let (sx, sw, sy, sh) = (lx + lw + 2, w - lw - 6, y + 4, vis + 5);
        dlg::inner(g, sx, sy, sw, sh, "Sample Colors");
        if self.boxes {
            for r in 1..sh - 1 {
                g.fill_row(sy + r, sx + 1, sx + sw - 1, ' ', th.normal);
            }
            let (bx, by, bw) = (sx + 4, sy + 2, sw - 10);
            dlg::frame(g, bx, by, bw, 7, "Sample Box");
            let c = dlg::choice(wp, g, bx + 2, by + 2, '1', "First ~Choice", true);
            g.text(c + 1, by + 2, "[X]", dlg::BOX);
            dlg::choice(wp, g, bx + 2, by + 3, '2', "Second Choice", false);
            let e = dlg::button(wp, g, bx + bw - 20, by + 5, "OK", true, Input::Func(Func::Exit));
            dlg::button(wp, g, e + 2, by + 5, "Cancel", false, Input::Func(Func::Cancel));
            // (the hits of the sample do nothing)
            wp.hits.borrow_mut().retain(|h| !(h.row >= by && h.row < by + 7 && h.c0 >= bx && h.c0 < bx + bw));
        } else {
            for r in 1..sh - 1 {
                g.fill_row(sy + r, sx + 1, sx + sw - 1, ' ', th.normal);
            }
            let (mut cx, mut cy) = (sx + 2, sy + 1);
            for it in ITEMS.iter() {
                let text = match it.2 {
                    What::Code => "[Tab][HRt]",
                    What::CodeCursor => "[BOLD]",
                    _ => it.0,
                };
                if cx + text.chars().count() + 1 > sx + sw - 1 {
                    (cx, cy) = (sx + 2, cy + 1);
                }
                if cy < sy + sh - 1 {
                    cx = g.text(cx, cy, text, sample(th, it.2)) + 2;
                }
            }
        }
        // the colours of the row of the bar, and the choices
        let (f, b) = self.pair(wp, self.row);
        let (r1, r2) = (y + h - 6, y + h - 5);
        let c = dlg::choice(wp, g, x + 3, r1, '4', "~Color...", false);
        // (the choice with the focus: its label in reverse)
        let f_at = |g: &mut Grid, k: usize, cx: usize, row: usize, label: &str| {
            if self.focus.is(k) {
                dlg::label(g, cx + 3, row, label, true);
            }
        };
        f_at(g, 3, x + 3, r1, "~Color...");
        let c = g.text(c + 3, r1, &format!("{} on {}", NAMES[f as usize & 15], NAMES[b as usize & 15]), dlg::BOX);
        let st = if self.boxes { Style::new(pal::ALL[f as usize & 15], pal::ALL[b as usize & 15]) } else { sample(th, ITEMS[self.row].2) };
        g.text(c + 3, r1, " Sample ", st);
        let c = dlg::choice(wp, g, x + 3, r2, 'R', "~RGB of a Color...", false);
        f_at(g, 4, x + 3, r2, "~RGB of a Color...");
        let c0 = c + 3;
        let c = dlg::choice(wp, g, c0, r2, 'T', "Rese~t...", false);
        f_at(g, 5, c0, r2, "Rese~t...");
        let cn = c + 3;
        dlg::choice(wp, g, cn, r2, 'N', "~Name Search", false);
        f_at(g, 6, cn, r2, "~Name Search");
        let bx = dlg::button(wp, g, x + w - 20, y + h - 2, "OK", self.focus.is(7), Input::Func(Func::Exit));
        dlg::button(wp, g, bx + 2, y + h - 2, "Cancel", self.focus.is(8), Input::Func(Func::Cancel));
        g.cursor = Some(match self.focus.at {
            k @ 0..=1 => (x + 3, y + 3 + k),
            3 => (x + 6, r1),
            4 => (x + 6, r2),
            5 => (c0 + 3, r2),
            6 => (cn + 3, r2),
            7 => (x + w - 19, y + h - 2),
            8 => (bx + 3, y + h - 2),
            _ => (lx + 2, ly + 1 + self.row - top),
        });
        if let Some(s) = &self.search {
            let c = g.text(x + 3, y + h - 2, "Name Search: ", dlg::BOX);
            g.cursor = Some((g.text(c, y + h - 2, s, dlg::BOX), y + h - 2));
        }
        if let Some((pf, pb)) = self.pick {
            self.draw_pick(wp, g, pf, pb);
        }
    }

    /// The box Colors: the foregrounds across, the backgrounds down.
    fn draw_pick(&self, wp: &Wp, g: &mut Grid, pf: usize, pb: usize) {
        let (w, h) = (56.min(g.cols), 21.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Colors");
        g.text(x + 3, y + 1, &format!("{} on {}", NAMES[pf], NAMES[pb]), dlg::BOX);
        for b in 0..16 {
            for f in 0..16 {
                let (cx, cy) = (x + 4 + 3 * f, y + 2 + b);
                let st = Style::new(pal::ALL[f], pal::ALL[b]);
                let on = (f, b) == (pf, pb);
                g.text(cx, cy, if on { "[x]" } else { " x " }, st);
                wp.hit(cy, cx, cx + 3, HitAction::Select(1000 + b * 16 + f));
                if on {
                    g.cursor = Some((cx + 1, cy));
                }
            }
        }
        // (OK clicked takes the colours wherever the focus is: Exit)
        let bx = dlg::button(wp, g, x + w - 20, y + h - 2, "OK", self.pick_focus.is(1), Input::Func(Func::Exit));
        dlg::button(wp, g, bx + 2, y + h - 2, "Cancel", self.pick_focus.is(2), Input::Func(Func::Cancel));
        match self.pick_focus.at {
            1 => g.cursor = Some((x + w - 19, y + h - 2)),
            2 => g.cursor = Some((bx + 3, y + h - 2)),
            _ => {}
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

    fn click(wp: &mut Wp, label: &str) {
        let s = screen(wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find(label).unwrap()].chars().count() + 1, row);
    }

    #[test]
    fn the_colors_box_of_6_2() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.settings.colors = "wp".into();
        crate::dlg::set(true);
        wp.apply_doc_theme();
        // Setup, 2 Display, 2 Screen Type/Colors, 2 Color Schemes, Custom, 3 Edit
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "222ncu");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "3");
        let s = screen(&wp);
        for w in ["═ Edit Text Screen Colors ═", "1. (■) Text Attributes", "2. ( ) Menus & Dialogs", "Name:  [Custom]", "─3. Attributes─", "Normal", "Fine Print", "─Sample Colors─", "Double Underline", "4. Color...", "Light Gray on Blue", "R. RGB of a Color...", "T. Reset...", "N. Name Search", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // the letters A to P are no colours here; 5 is no choice
        keys(&mut wp, "ab5");
        assert_eq!(wp.theme.normal, Theme::wp_blue().normal);
        // 2: the colours of the boxes, with a sample box
        keys(&mut wp, "2");
        let s = screen(&wp);
        for w in ["2. (■) Menus & Dialogs", "─3. Menus & Dialogs─", "Dialog Text", "Selected Button", "═ Sample Box ═", "Black on Light Gray"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "1");
        // Name Search, then 4 Color: the box with all the colours
        keys(&mut wp, "nbo");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "4");
        let s = screen(&wp);
        assert!(s.contains("═ Colors ═") && s.contains("[x]"), "{s}");
        wp.input(Input::Func(Func::Left));
        wp.input(Input::Func(Func::Down));
        let (f, b) = pairs_of(&Theme::wp_blue())[4];
        assert!(screen(&wp).contains(&format!("{} on {}", NAMES[f as usize - 1], NAMES[b as usize + 1])), "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.theme.attr[Attr::Bold as usize], Style::new(pal::ALL[f as usize - 1], pal::ALL[b as usize + 1]));
        assert!(!screen(&wp).contains("═ Colors ═") && screen(&wp).contains("═ Edit Text Screen Colors ═"));
        // R and T are 1 and 2 of 5.1
        keys(&mut wp, "r");
        assert!(screen(&wp).contains("Color to change (A-P)"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Cancel));
        keys(&mut wp, "t3");
        assert_eq!(wp.theme.normal, Theme::mono().normal);
        // the mouse: an attribute, Color, a colour of the box
        click(&mut wp, "│ Underline");
        click(&mut wp, "4. Color...");
        let s = screen(&wp);
        // (the third colour of the second line: green on blue)
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains("[x]")).unwrap();
        let col = line[..line.find("[x]").unwrap()].chars().count();
        let (f, b) = wp.settings.custom.pairs()[2];
        wp.mouse(crate::ui::MouseKind::Down, col + 1 + 3 * 2 - 3 * f as usize, row + 1 - b as usize);
        assert_eq!(wp.settings.custom.pairs()[2], (2, 1));
        click(&mut wp, " OK ");
        assert!(!wp.has_screens());
        crate::dlg::set(false);
    }

    #[test]
    fn the_colors_box_of_6_2_has_a_focus() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.settings.colors = "wp".into();
        crate::dlg::set(true);
        wp.apply_doc_theme();
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "222ncu");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "3");
        // (`w` on the first line that has it; " Cancel " on the last, the
        // sample box has one too)
        let bg = |wp: &Wp, w: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let s = screen(wp);
            let mut found = s.lines().enumerate().filter(|(_, l)| l.contains(w));
            let (row, l) = if w == " Cancel " { found.last() } else { found.next() }.unwrap_or_else(|| panic!("no {w} in\n{s}"));
            // (the second cell of the label: behind a number "4. ")
            let at = l.find(w).unwrap() + if w.as_bytes()[1] == b'.' { 3 } else { 0 };
            g.cells[row * g.cols + l[..at].chars().count() + 1].bg
        };
        // the list keeps Up and Down; Tab: 4 Color, Enter opens the box Colors
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, "4. Color..."), dlg::SEL.bg);
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("═ Colors ═"));
        // in it the arrows choose, Tab goes to OK, Enter there takes the colour
        let (f, b) = wp.settings.custom.pairs()[1];
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, " OK "), dlg::SEL.bg);
        wp.input(Input::Func(Func::Enter));
        assert!(!screen(&wp).contains("═ Colors ═"));
        assert_eq!(wp.settings.custom.pairs()[1], ((f + 1).min(15), b));
        // Shift-Tab back over the list to 2, Space takes Menus & Dialogs
        for _ in 0..2 {
            wp.input(Input::Func(Func::MarRel));
        }
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("2. (■) Menus & Dialogs"), "{}", screen(&wp));
        // round to Cancel, Enter
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Up));
        assert_eq!(bg(&wp, " Cancel "), dlg::SEL.bg);
        wp.input(Input::Func(Func::Enter));
        assert!(!screen(&wp).contains("Edit Text Screen Colors"));
        crate::dlg::set(false);
    }
}
