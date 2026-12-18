//! The Screen box of the 6.2 interface (Ctrl-F3), as measured on the real
//! 6.2 (round 2.0.11, runs S1scr, S1scr2, S1scr3 and the earlier captures
//! ex1, f2rev2): 57 columns by 15 lines in the middle of the screen,
//!
//! ```text
//!   1. Window... (Move, Size, Switch, etc.)
//! ┌─Display Mode──────┐ ┌─7. Zoom─────────────────────┐
//! │ 2. (■) Text       │ │    ( ) Percentage:  0    ▲▼ │
//! │ 3. ( ) Graphics   │ │    ( ) Margin Width         │
//! │ 4. ( ) Page       │ │    ( ) Page Width           │
//! └───────────────────┘ │    ( ) Full Page            │
//!   5. Line Draw...     └─────────────────────────────┘
//!   6. Reveal Codes Window Percentage:  25  ▲▼
//!   Setup... Shft+F1    Rewrite        OK      Cancel
//! ```
//!
//! The focus starts on Rewrite; Tab goes Rewrite, OK, Cancel, Window,
//! Text, Graphics, Page, Line Draw, the percentage, Setup; Zoom is dim in
//! Text Mode.  Window... and Line Draw... take the place of the box;
//! Setup (Shift-F1) opens Screen Setup over it and comes back with the
//! focus on OK; R is Rewrite.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::search62::Field;
use crate::ui::{HitAction, Outcome, Screen, Wp};

#[derive(Clone, Copy, PartialEq, Debug)]
enum P {
    Window,
    Text,
    Graphics,
    Page,
    LineDraw,
    Reveal,
    Zoom,
    Setup,
    Rewrite,
    Ok,
    Cancel,
}

/// The order of Tab (measured), Zoom after the percentage.
const ORDER: [P; 11] = [P::Rewrite, P::Ok, P::Cancel, P::Window, P::Text, P::Graphics, P::Page, P::LineDraw, P::Reveal, P::Zoom, P::Setup];

/// The four ways of Zoom; Margin Width and Full Page this program does not have.
const ZOOMS: [(&str, bool); 4] = [("Percentage:", true), ("Margin Width", false), ("Page Width", true), ("Full Page", false)];

pub struct ScreenBox {
    focus: P,
    /// the percentage of Reveal Codes being typed
    pct: Option<Field>,
    /// the percentage of Zoom being typed
    zoom_pct: Option<Field>,
    /// in the group Zoom: the way chosen with the arrows
    zoom_at: Option<usize>,
    /// the settings at the start (Cancel puts them back)
    was: (usize, usize, u32),
}

pub fn open(wp: &mut Wp) {
    wp.ed().relayout();
    let s = &wp.settings;
    wp.push(Box::new(ScreenBox { focus: P::Rewrite, pct: None, zoom_pct: None, zoom_at: None, was: (s.reveal_pct, s.reveal_rows, s.page_zoom) }));
}

fn zoom_on(wp: &Wp) -> bool {
    crate::pagemode::on(wp)
}

/// The display mode in use: 0 Text, 1 Graphics, 2 Page.
fn mode(wp: &Wp) -> usize {
    if !crate::pagemode::on(wp) {
        0
    } else if crate::pagemode::galley(wp) {
        1
    } else {
        2
    }
}

impl ScreenBox {
    fn step(&mut self, wp: &Wp, fwd: bool) {
        let at = ORDER.iter().position(|&p| p == self.focus).unwrap_or(0);
        let mut k = at;
        for _ in 0..ORDER.len() {
            k = dlg::step(k, ORDER.len(), fwd);
            if ORDER[k] != P::Zoom || zoom_on(wp) {
                break;
            }
        }
        self.focus = ORDER[k];
    }

    /// Choose item `p` (its number, its letter, Enter on it).
    fn act(&mut self, wp: &mut Wp, p: P) -> Outcome {
        self.focus = p;
        match p {
            P::Window => Outcome::Replace(crate::frames::window_box()),
            P::LineDraw => Outcome::Replace(Box::new(crate::linedraw::LineDraw::new())),
            P::Text | P::Graphics | P::Page => {
                crate::pagemode::set_view(wp, match p {
                    P::Text => "text",
                    P::Graphics => "graphics",
                    _ => "page",
                });
                Outcome::Close
            }
            P::Reveal => {
                self.pct = Some(Field::new(&crate::setup::reveal_pct(&wp.settings).to_string(), true));
                Outcome::Keep
            }
            P::Zoom => {
                if zoom_on(wp) {
                    self.zoom_at = Some(if wp.settings.page_zoom == 0 { 2 } else { 0 });
                }
                Outcome::Keep
            }
            P::Setup => {
                self.focus = P::Ok;
                Outcome::Push(crate::setup::screen_setup62())
            }
            P::Rewrite => {
                wp.ed().relayout();
                wp.after_edit();
                Outcome::Close
            }
            P::Ok => Outcome::Close,
            P::Cancel => self.cancel(wp),
        }
    }

    fn cancel(&mut self, wp: &mut Wp) -> Outcome {
        let (p, r, z) = self.was;
        if (wp.settings.reveal_pct, wp.settings.reveal_rows, wp.settings.page_zoom) != (p, r, z) {
            crate::setup::change(wp, |s| {
                s.reveal_pct = p;
                s.reveal_rows = r;
                s.page_zoom = z;
            });
        }
        Outcome::Close
    }

    fn letter(&mut self, wp: &mut Wp, c: char) -> Outcome {
        let p = match c.to_ascii_lowercase() {
            '1' | 'w' => P::Window,
            '2' | 't' => P::Text,
            '3' | 'g' => P::Graphics,
            '4' | 'p' => P::Page,
            '5' | 'l' => P::LineDraw,
            '6' | 'c' => P::Reveal,
            '7' | 'z' => P::Zoom,
            'r' => P::Rewrite,
            _ => return Outcome::Keep,
        };
        self.act(wp, p)
    }

    fn pct_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some(f) = self.pct.as_mut() else { return Outcome::Keep };
        match i {
            // Esc: the field as it was, the focus on OK (run S1scr2)
            Input::Func(Func::Cancel | Func::Esc) => {
                self.pct = None;
                self.focus = P::Ok;
            }
            Input::Func(Func::Enter | Func::Tab | Func::MarRel | Func::Exit) => {
                let t = f.string();
                self.pct = None;
                crate::setup::set_reveal_pct(wp, &t);
                match i {
                    Input::Func(Func::Tab) => self.step(wp, true),
                    Input::Func(Func::MarRel) => self.step(wp, false),
                    Input::Func(Func::Exit) => return Outcome::Close,
                    _ => self.focus = P::Ok,
                }
            }
            // ▲▼: one more, one less
            Input::Func(k @ (Func::Up | Func::Down)) => {
                let n: i64 = f.string().trim().parse().unwrap_or(crate::setup::reveal_pct(&wp.settings) as i64);
                let n = if *k == Func::Up { n + 1 } else { n - 1 };
                f.set(&n.clamp(5, 95).to_string());
            }
            Input::Char(c) if !c.is_ascii_digit() && *c != '-' => {}
            _ => {
                f.key(i);
            }
        }
        Outcome::Keep
    }

    fn zoom_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(f) = self.zoom_pct.as_mut() {
            match i {
                Input::Func(Func::Cancel | Func::Esc) => self.zoom_pct = None,
                Input::Func(Func::Enter | Func::Tab | Func::Exit) => {
                    if let Some(n) = f.string().trim().trim_end_matches('%').parse::<u32>().ok().filter(|&n| n > 0) {
                        crate::pagemode::set_zoom(wp, n);
                    }
                    self.zoom_pct = None;
                    self.zoom_at = None;
                    self.focus = P::Ok;
                }
                Input::Char(c) if !c.is_ascii_digit() => {}
                _ => {
                    f.key(i);
                }
            }
            return Outcome::Keep;
        }
        let Some(at) = self.zoom_at else { return Outcome::Keep };
        let usable = |k: usize| ZOOMS[k].1;
        match i {
            Input::Func(Func::Cancel | Func::Esc) => self.zoom_at = None,
            Input::Func(f @ (Func::Up | Func::Down)) => {
                let mut k = at;
                for _ in 0..4 {
                    k = dlg::step(k, 4, *f == Func::Down);
                    if usable(k) {
                        break;
                    }
                }
                self.zoom_at = Some(k);
            }
            Input::Func(Func::Enter) | Input::Char(' ') => {
                if at == 0 {
                    let cur = if wp.settings.page_zoom == 0 { 100 } else { wp.settings.page_zoom };
                    self.zoom_pct = Some(Field::new(&cur.to_string(), true));
                } else {
                    crate::pagemode::set_zoom(wp, 0);
                    self.zoom_at = None;
                    self.focus = P::Ok;
                }
            }
            Input::Func(Func::Tab | Func::MarRel) => {
                self.zoom_at = None;
                self.step(wp, *i == Input::Func(Func::Tab));
            }
            _ => {}
        }
        Outcome::Keep
    }
}

impl Screen for ScreenBox {
    fn ok_parent(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.pct.is_some() {
            return self.pct_input(wp, i);
        }
        if self.zoom_at.is_some() {
            return self.zoom_input(wp, i);
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return self.cancel(wp),
            Input::Func(Func::Exit) => return Outcome::Close,
            Input::Func(Func::Setup) => return self.act(wp, P::Setup),
            // (Ctrl-F3 twice: Rewrite, as the program had it)
            Input::Func(Func::Screen) => return self.act(wp, P::Rewrite),
            Input::Func(Func::AltLetter(c)) | Input::Char(c) if *c != ' ' => return self.letter(wp, *c),
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let p = self.focus;
                return self.act(wp, p);
            }
            _ => {}
        }
        if let Some(fwd) = dlg::focus_step(i) {
            self.step(wp, fwd);
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        match ORDER.get(n) {
            Some(&p) => self.act(wp, p),
            None if (100..104).contains(&n) && zoom_on(wp) && ZOOMS[n - 100].1 => {
                self.zoom_at = Some(n - 100);
                self.zoom_input(wp, &Input::Func(Func::Enter))
            }
            None => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (57.min(g.cols), 15.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Screen");
        let typing = self.pct.is_some() || self.zoom_pct.is_some();
        let nums = !typing;
        let hit = |p: P| HitAction::Select(ORDER.iter().position(|&q| q == p).unwrap_or(0));
        let mut cursor = None;
        let num = |g: &mut Grid, cx: usize, cy: usize, n: char| {
            if nums {
                g.text(cx, cy, &format!("{n}."), dlg::MN);
            }
        };
        // 1. Window...
        num(g, x + 4, y + 2, '1');
        let e = dlg::label(g, x + 7, y + 2, "~Window...", self.focus == P::Window);
        g.text(e, y + 2, " (Move, Size, Switch, etc.)", dlg::BOX);
        wp.hit(y + 2, x + 4, e, hit(P::Window));
        // Display Mode
        dlg::group(g, x + 2, y + 4, 21, 5, "Display Mode");
        let m = mode(wp);
        for (k, (p, label, n)) in [(P::Text, "~Text", '2'), (P::Graphics, "~Graphics", '3'), (P::Page, "~Page", '4')].into_iter().enumerate() {
            let ry = y + 5 + k;
            num(g, x + 4, ry, n);
            g.text(x + 7, ry, "(", dlg::BOX);
            g.text(x + 8, ry, if m == k { "■" } else { " " }, dlg::MN);
            g.text(x + 9, ry, ")", dlg::BOX);
            let e = dlg::label(g, x + 11, ry, label, self.focus == p);
            wp.hit(ry, x + 4, e, hit(p));
        }
        // 7. Zoom (dim in Text Mode)
        let zoom = zoom_on(wp);
        let zst = if zoom { dlg::BOX } else { dlg::dim() };
        if nums {
            dlg::group(g, x + 24, y + 4, 31, 6, "7. ~Zoom");
        } else {
            dlg::group(g, x + 24, y + 4, 31, 6, "");
            g.text(x + 29, y + 4, "Zoom", dlg::BOX);
        }
        if !zoom {
            for c in x + 25..x + 54 {
                if let Some(cell) = g.get_mut(c, y + 4).filter(|c| c.ch != '─') {
                    cell.fg = zst.fg;
                }
            }
        } else if self.focus == P::Zoom && self.zoom_at.is_none() {
            dlg::label(g, x + 29, y + 4, "~Zoom", true);
        }
        let chosen = if wp.settings.page_zoom == 0 { 2 } else { 0 };
        for (k, (label, usable)) in ZOOMS.iter().enumerate() {
            let ry = y + 5 + k;
            let st = if zoom && *usable { dlg::BOX } else { dlg::dim() };
            g.text(x + 29, ry, &format!("({})", if zoom && chosen == k { '■' } else { ' ' }), st);
            let lst = if self.zoom_at == Some(k) && self.zoom_pct.is_none() { dlg::SEL } else { st };
            let e = g.text(x + 33, ry, label, lst);
            if zoom && *usable {
                wp.hit(ry, x + 29, e, HitAction::Select(100 + k));
            }
            if self.zoom_at == Some(k) && self.zoom_pct.is_none() {
                cursor = Some((x + 33, ry));
            }
        }
        match &self.zoom_pct {
            Some(f) => cursor = Some((f.draw(g, x + 46, y + 5, 4, dlg::SEL), y + 5)),
            None => {
                g.text(x + 46, y + 5, &(if zoom { wp.settings.page_zoom } else { 0 }).to_string(), zst);
            }
        }
        g.text(x + 51, y + 5, "▲▼", zst);
        // 5. Line Draw...
        num(g, x + 4, y + 9, '5');
        let e = dlg::label(g, x + 7, y + 9, "~Line Draw...", self.focus == P::LineDraw);
        wp.hit(y + 9, x + 4, e, hit(P::LineDraw));
        // 6. Reveal Codes Window Percentage
        num(g, x + 4, y + 11, '6');
        let e = dlg::label(g, x + 7, y + 11, "Reveal ~Codes Window Percentage:", self.focus == P::Reveal && self.pct.is_none());
        wp.hit(y + 11, x + 4, e, hit(P::Reveal));
        match &self.pct {
            Some(f) => {
                dlg::inner(g, x + 39, y + 10, 5, 3, "");
                cursor = Some((f.draw(g, x + 40, y + 11, 3, if f.fresh { dlg::SEL } else { dlg::BOX }), y + 11));
            }
            None => {
                g.text(x + 40, y + 11, &crate::setup::reveal_pct(&wp.settings).to_string(), dlg::BOX);
            }
        }
        g.text(x + 44, y + 11, "▲▼", dlg::BOX);
        // the buttons
        let by = y + h.saturating_sub(2);
        dlg::key_button(wp, g, x + 3, by, "Setup...", "Shft+F1", self.focus == P::Setup, Some(hit(P::Setup)));
        dlg::button_hit(wp, g, x + 23, by, "~Rewrite", self.focus == P::Rewrite, Some(hit(P::Rewrite)));
        let row = [dlg::Btn::hit("OK", self.focus == P::Ok, Some(hit(P::Ok))), dlg::Btn::hit("Cancel", self.focus == P::Cancel, Some(hit(P::Cancel)))];
        let at = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        let focus_at = match self.focus {
            P::Window => (x + 7, y + 2),
            P::Text => (x + 11, y + 5),
            P::Graphics => (x + 11, y + 6),
            P::Page => (x + 11, y + 7),
            P::LineDraw => (x + 7, y + 9),
            P::Reveal => (x + 40, y + 11),
            P::Zoom => (x + 29, y + 4),
            P::Setup => (x + 4, by),
            P::Rewrite => (x + 24, by),
            P::Ok => (at[0] + 1, by),
            P::Cancel => (at[1] + 1, by),
        };
        g.cursor = Some(cursor.unwrap_or(focus_at));
        #[cfg(test)]
        {
            let items = vec![
                dlg::answer('1', "~Window..."),
                dlg::answer('2', "~Text"),
                dlg::answer('3', "~Graphics"),
                dlg::answer('4', "~Page"),
                dlg::answer('5', "~Line Draw..."),
                dlg::answer('6', "Reveal ~Codes Window Percentage:"),
                dlg::answer('7', "~Zoom"),
                dlg::answer('r', "~Rewrite"),
            ];
            dlg::note_answers("Screen", items, vec!['1']);
        }
    }
}
