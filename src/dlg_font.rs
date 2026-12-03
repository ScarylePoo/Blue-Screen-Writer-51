//! The Font dialog box of the 6.x interface (Ctrl-F8): appearance as
//! check boxes, relative size and position as radio buttons, all applied
//! at once with OK.  It makes the same attribute codes as the 5.1 menu.

use crate::dlg::{self, BOX, MN};
use crate::doc::Attr;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

const APPEAR: [(&str, Attr); 9] = [
    ("~Bold", Attr::Bold),
    ("~Underline", Attr::Underline),
    ("~Dbl Undline", Attr::DblUnderline),
    ("~Italics", Attr::Italic),
    ("~Outline", Attr::Outline),
    ("Shado~w", Attr::Shadow),
    ("Small ~Caps", Attr::SmallCaps),
    ("~Redline", Attr::Redline),
    ("~Strikeout", Attr::Strikeout),
];
const SIZES: [(&str, Option<Attr>); 6] = [
    ("~Normal", None),
    ("~Fine", Some(Attr::Fine)),
    ("~Small", Some(Attr::Small)),
    ("~Large", Some(Attr::Large)),
    ("~Very Large", Some(Attr::VeryLarge)),
    ("~Extra Large", Some(Attr::ExtraLarge)),
];
const POS: [(&str, Option<Attr>); 3] = [("~Normal", None), ("Su~perscript", Some(Attr::Superscript)), ("Su~bscript", Some(Attr::Subscript))];

/// Clicks arrive as these characters (never typed: private use area).
const HIT: u32 = 0xE600;

pub struct FontDialog {
    appear: [bool; 9],
    size: usize,
    pos: usize,
    /// what the cursor stood in when the box opened (no Block)
    was: ([bool; 9], usize, usize),
    /// the group the letters go to: 0 Appearance, 1 Relative Size, 2 Position
    group: usize,
    at: [usize; 3],
}

impl FontDialog {
    pub fn new(wp: &Wp) -> FontDialog {
        let e = wp.ed_ref();
        let on = if e.block_anchor.is_some() { Default::default() } else { e.doc.attrs_at(e.cursor) };
        let mut appear = [false; 9];
        for (k, (_, a)) in APPEAR.iter().enumerate() {
            appear[k] = on.has(*a);
        }
        let size = SIZES.iter().position(|(_, a)| a.is_some_and(|a| on.has(a))).unwrap_or(0);
        let pos = POS.iter().position(|(_, a)| a.is_some_and(|a| on.has(a))).unwrap_or(0);
        FontDialog { appear, size, pos, was: (appear, size, pos), group: 0, at: [0; 3] }
    }

    fn len(&self) -> usize {
        [APPEAR.len(), SIZES.len(), POS.len()][self.group]
    }

    fn choose(&mut self, group: usize, k: usize) {
        self.group = group;
        self.at[group] = k;
        match group {
            0 => self.appear[k] = !self.appear[k],
            1 => self.size = k,
            _ => self.pos = k,
        }
    }

    /// OK: the attributes as codes.  With Block on, every chosen attribute
    /// goes around the block; without, attributes are switched on or off
    /// at the cursor, as their keys do.
    fn apply(&self, wp: &mut Wp) {
        let mut want: Vec<(Attr, bool)> = APPEAR.iter().enumerate().map(|(k, (_, a))| (*a, self.appear[k])).collect();
        for (k, (_, a)) in SIZES.iter().enumerate() {
            if let Some(a) = a {
                want.push((*a, self.size == k));
            }
        }
        for (k, (_, a)) in POS.iter().enumerate() {
            if let Some(a) = a {
                want.push((*a, self.pos == k));
            }
        }
        if let Some((s, _)) = wp.ed_ref().block_range() {
            for (a, on) in want {
                if on {
                    if wp.ed_ref().block_anchor.is_none() {
                        wp.ed().block_anchor = Some(s);
                    }
                    wp.attr_block(a);
                }
            }
        } else {
            let mut had: Vec<(Attr, bool)> = APPEAR.iter().enumerate().map(|(k, (_, a))| (*a, self.was.0[k])).collect();
            had.extend(SIZES.iter().enumerate().filter_map(|(k, (_, a))| a.map(|a| (a, self.was.1 == k))));
            had.extend(POS.iter().enumerate().filter_map(|(k, (_, a))| a.map(|a| (a, self.was.2 == k))));
            // off first, so that a new size does not nest inside the old one
            for on_pass in [false, true] {
                for ((a, on), (_, was)) in want.iter().zip(&had) {
                    if on != was && *on == on_pass {
                        wp.ed().toggle_attr(*a);
                    }
                }
            }
        }
        wp.after_edit();
    }
}

impl Screen for FontDialog {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Enter | Func::Exit) => {
                self.apply(wp);
                Outcome::Close
            }
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Tab) => {
                self.group = (self.group + 1) % 3;
                Outcome::Keep
            }
            Input::Func(Func::Down | Func::Right) => {
                self.at[self.group] = (self.at[self.group] + 1) % self.len();
                Outcome::Keep
            }
            Input::Func(Func::Up | Func::Left) => {
                self.at[self.group] = (self.at[self.group] + self.len() - 1) % self.len();
                Outcome::Keep
            }
            Input::Char(c) if (*c as u32) >= HIT && (*c as u32) < HIT + 300 => {
                let n = (*c as u32 - HIT) as usize;
                self.choose(n / 100, n % 100);
                Outcome::Keep
            }
            Input::Char(' ') => {
                self.choose(self.group, self.at[self.group]);
                Outcome::Keep
            }
            Input::Char('1') => Outcome::Push(crate::menus::base_font_screen(wp)),
            Input::Func(Func::Setup) => Outcome::Push(crate::fontsetup::screen()),
            // boxes of their own, as on 6.x's Font menu
            Input::Char('6') => Outcome::Replace(crate::extras::hidden_screen(wp)),
            Input::Char('7') if wp.ed_ref().block_anchor.is_none() => Outcome::Replace(crate::extras::drop_cap_screen(wp)),
            // (5.1: Ctrl-F8, 5)
            Input::Char('8') if wp.ed_ref().block_anchor.is_none() => Outcome::Replace(crate::pcolor::screen(wp)),
            Input::Char('3') => {
                self.group = 0;
                Outcome::Keep
            }
            Input::Char('4') => {
                self.group = 1;
                Outcome::Keep
            }
            Input::Char('5') => {
                self.group = 2;
                Outcome::Keep
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                let labels: Vec<&str> = match self.group {
                    0 => APPEAR.iter().map(|x| x.0).collect(),
                    1 => SIZES.iter().map(|x| x.0).collect(),
                    _ => POS.iter().map(|x| x.0).collect(),
                };
                let mn = |l: &str| l.split_once('~').and_then(|(_, r)| r.chars().next()).map(|c| c.to_ascii_lowercase());
                if let Some(k) = labels.iter().position(|l| mn(l) == Some(lc)) {
                    self.choose(self.group, k);
                }
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (74.min(g.cols), 17);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Font");
        let font = wp.ed_ref().format_state_at(wp.ed_ref().cursor).font;
        let c = g.text(x + 3, y + 1, "1. ", MN);
        let c = g.text_mn(c, y + 1, "~Font", BOX, MN);
        g.text(c + 2, y + 1, &format!("{}  {}pt", font.name, font.size_cpt as f32 / 100.0), BOX);
        wp.hit(y + 1, x + 1, x + w - 1, HitAction::Input(Input::Char('1')));
        // a group: a single-line frame with its number and name in the top line
        let mut cursor = (x + 3, y + 1);
        let mut group = |g: &mut Grid, n: usize, gx: usize, gy: usize, gw: usize, gh: usize, num: char, name: &str, labels: &[&str], per_row: usize, colw: usize| {
            for c in gx + 1..gx + gw - 1 {
                g.put(c, gy, '─', BOX);
                g.put(c, gy + gh - 1, '─', BOX);
            }
            for r in gy + 1..gy + gh - 1 {
                g.put(gx, r, '│', BOX);
                g.put(gx + gw - 1, r, '│', BOX);
            }
            g.put(gx, gy, '┌', BOX);
            g.put(gx + gw - 1, gy, '┐', BOX);
            g.put(gx, gy + gh - 1, '└', BOX);
            g.put(gx + gw - 1, gy + gh - 1, '┘', BOX);
            let c = g.text(gx + 2, gy, &format!("{num}. "), MN);
            g.text(c, gy, name, if self.group == n { MN } else { BOX });
            for (k, l) in labels.iter().enumerate() {
                let (cx, cy) = (gx + 2 + (k % per_row) * colw, gy + 1 + k / per_row);
                let on = match n {
                    0 => self.appear[k],
                    1 => self.size == k,
                    _ => self.pos == k,
                };
                let mark = if n == 0 { if on { "[X] " } else { "[ ] " } } else if on { "(■) " } else { "( ) " };
                let c = g.text(cx, cy, mark, BOX);
                // the letters show only in the group they go to
                let e = if self.group == n { g.text_mn(c, cy, l, BOX, MN) } else { g.text(c, cy, &l.replace('~', ""), BOX) };
                wp.hit(cy, cx, e, HitAction::Input(Input::Char(char::from_u32(HIT + (n * 100 + k) as u32).unwrap_or(' '))));
                if self.group == n && self.at[n] == k {
                    cursor = (cx + 1, cy);
                }
            }
        };
        let app: Vec<&str> = APPEAR.iter().map(|x| x.0).collect();
        let siz: Vec<&str> = SIZES.iter().map(|x| x.0).collect();
        let pos: Vec<&str> = POS.iter().map(|x| x.0).collect();
        let left = w.saturating_sub(4 + 22);
        group(g, 0, x + 2, y + 3, left, 5, '3', "Appearance", &app, 3, (left - 3) / 3);
        group(g, 2, x + 2 + left, y + 3, 22, 5, '5', "Position", &pos, 1, 18);
        group(g, 1, x + 2, y + 8, left, 4, '4', "Relative Size", &siz, 3, (left - 3) / 3);
        let c = g.text(x + 3, y + 12, "6. ", MN);
        let c6 = g.text(c, y + 12, "Hidden Text...", BOX);
        wp.hit(y + 12, x + 3, c6, HitAction::Input(Input::Char('6')));
        let c = g.text(c6 + 4, y + 12, "7. ", MN);
        let c7 = g.text(c, y + 12, "Drop Cap...", BOX);
        wp.hit(y + 12, c6 + 4, c7, HitAction::Input(Input::Char('7')));
        let c = g.text(c7 + 4, y + 12, "8. ", MN);
        let c8 = g.text(c, y + 12, "Print Color...", BOX);
        wp.hit(y + 12, c7 + 4, c8, HitAction::Input(Input::Char('8')));
        g.text(x + 3, y + 13, "Space or the highlighted letter marks; Tab changes the group", BOX);
        let by = y + h - 2;
        dlg::button(wp, g, x + 3, by, "Setup... Shft+F1", false, Input::Func(Func::Setup));
        let e = dlg::button(wp, g, x + w - 20, by, "OK", true, Input::Func(Func::Exit));
        dlg::button(wp, g, e + 2, by, "Cancel", false, Input::Func(Func::Cancel));
        g.cursor = Some(cursor);
    }
}
