//! Help, Tutorial: a short course made of the coaches, in an order that
//! builds up.  A lesson finished is marked; the marks are kept in
//! `tutorial.txt` in the settings folder.  When a lesson the Tutorial
//! started is finished, the list comes back with the next lesson chosen.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::Cell;
use std::path::PathBuf;

/// The lessons: names of coaches.
pub const LESSONS: [&str; 9] = [
    "The keys of 5.1 in ten steps",
    "Block text, then move or copy it",
    "Bold, underline, italics and fonts",
    "Indent and centre",
    "Margins",
    "Tabs",
    "Search and replace",
    "Check the spelling",
    "Save, other formats, print",
];

thread_local! {
    /// The lesson the Tutorial started.
    static ACTIVE: Cell<Option<usize>> = const { Cell::new(None) };
}

fn file() -> PathBuf {
    crate::settings::config_dir().join("tutorial.txt")
}

/// The lessons that are done.
pub fn done() -> [bool; LESSONS.len()] {
    let text = std::fs::read_to_string(file()).unwrap_or_default();
    LESSONS.map(|l| text.lines().any(|t| t.trim() == l))
}

fn save(d: &[bool; LESSONS.len()]) {
    let text: String = LESSONS.iter().zip(d).filter(|(_, d)| **d).map(|(l, _)| format!("{l}\n")).collect();
    let _ = std::fs::create_dir_all(crate::settings::config_dir());
    let _ = std::fs::write(file(), text);
}

pub struct Tutorial {
    at: usize,
    done: [bool; LESSONS.len()],
}

/// Help, Tutorial: the list, with the first lesson not done chosen.
pub fn open(wp: &mut Wp) {
    let done = done();
    let at = done.iter().position(|d| !d).unwrap_or(0);
    wp.push(Box::new(Tutorial { at, done }));
}

/// A coach was finished (coach.rs).
pub fn finished(wp: &mut Wp, name: &str) {
    let Some(k) = LESSONS.iter().position(|l| *l == name) else { return };
    let mut d = done();
    d[k] = true;
    save(&d);
    if ACTIVE.with(|a| a.take()) == Some(k) {
        match (k + 1..LESSONS.len()).chain(0..k).find(|&n| !d[n]) {
            Some(n) => {
                wp.push(Box::new(Tutorial { at: n, done: d }));
                wp.message = Some(format!("Lesson {} is done. Enter starts lesson {}.", k + 1, n + 1));
            }
            None => wp.message = Some("Every lesson of the Tutorial is done".into()),
        }
    }
}

impl Tutorial {
    fn start(&self, wp: &mut Wp) -> Outcome {
        let Some((c, _)) = crate::coach::find(LESSONS[self.at]) else { return Outcome::Keep };
        ACTIVE.with(|a| a.set(Some(self.at)));
        crate::coach::start(wp, c);
        wp.message = Some(format!("Lesson {} of {}: Ctrl-N goes on, Ctrl-S shows, Ctrl-E ends", self.at + 1, LESSONS.len()));
        Outcome::Close
    }
}

impl Screen for Tutorial {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n < LESSONS.len() {
            self.at = n;
            if double {
                return self.start(wp);
            }
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(F::Up) => self.at = self.at.saturating_sub(1),
            Input::Func(F::Down) => self.at = (self.at + 1).min(LESSONS.len() - 1),
            Input::Func(F::Home | F::PgUp) => self.at = 0,
            Input::Func(F::End | F::PgDn) => self.at = LESSONS.len() - 1,
            Input::Func(F::Enter) => return self.start(wp),
            Input::Char(c @ '1'..='9') if (*c as usize - '1' as usize) < LESSONS.len() => {
                self.at = *c as usize - '1' as usize;
                return self.start(wp);
            }
            // the marks are cleared: the course from the beginning
            Input::Char('r' | 'R') => {
                self.done = [false; LESSONS.len()];
                save(&self.done);
                self.at = 0;
                wp.flash("The marks are cleared");
            }
            Input::Func(F::Cancel | F::Esc | F::Exit) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = dlg::on();
        let (st, sel) = if boxed { (dlg::BOX, dlg::SEL) } else { (wp.theme.normal, wp.theme.normal.reverse()) };
        let w = 64.min(g.cols);
        let h = LESSONS.len() + 8;
        let (x, y) = if boxed {
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, "Tutorial");
            (x + 2, y + 1)
        } else {
            g.clear(st);
            g.text(0, 0, "Help: Tutorial", wp.strong());
            (2, 2)
        };
        let intro = ["A short course in nine lessons.  Each lesson is a coach", "that takes you through one task in your own document;", "an empty document (Shift-F3) is best.  √: lesson done."];
        for (k, l) in intro.iter().enumerate() {
            g.text(x + 1, y + k, l, st);
        }
        let y = y + intro.len() + 1;
        for (k, name) in LESSONS.iter().enumerate() {
            let s = if k == self.at { sel } else { st };
            g.fill_row(y + k, x, x + w - 4, ' ', s);
            g.text(x + 1, y + k, if self.done[k] { "√" } else { " " }, s);
            g.text(x + 3, y + k, &format!("{}. {name}", k + 1), s);
            let steps = crate::coach::find(name).map_or(String::new(), |(_, n)| format!("{n} steps"));
            g.text(x + w - 5 - steps.len(), y + k, &steps, s);
            wp.hit(y + k, x, x + w - 4, HitAction::Select(k));
        }
        g.text(x + 1, y + LESSONS.len() + 1, "Enter or the number starts it; R clears the marks", st);
        g.cursor = Some((x + 1, y + self.at));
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
    fn the_tutorial_runs_its_lessons_and_marks_them() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for l in LESSONS {
            assert!(crate::coach::find(l).is_some(), "no coach {l}");
        }
        for boxes in [false, true] {
            dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            open(&mut wp);
            wp.input(Input::Char('r'));
            let s = screen(&wp);
            assert!(s.contains("1. The keys of 5.1 in ten steps") && s.contains("9. Save, other formats, print") && !s.contains("√ 1."), "{s}");
            // lesson 6 (Tabs) to its end: the mark is set and the list is back at lesson 7
            wp.input(Input::Char('6'));
            assert_eq!(crate::coach::running(&wp), Some("Tabs"));
            for _ in 0..40 {
                if wp.coach.is_none() {
                    break;
                }
                wp.input(Input::Func(F::CtrlLetter('S')));
                wp.input(Input::Func(F::CtrlLetter('N')));
            }
            assert!(wp.coach.is_none());
            assert!(done()[5] && !done()[0]);
            let s = screen(&wp);
            assert!(s.contains("√ 6. Tabs") && wp.message.as_deref().is_some_and(|m| m.contains("lesson 7")), "{s}");
            wp.input(Input::Func(F::Cancel));
            wp.close_menus();
            // the next time the list opens at the first lesson not done
            open(&mut wp);
            wp.input(Input::Func(F::Enter));
            assert_eq!(crate::coach::running(&wp), Some(LESSONS[0]));
            wp.input(Input::Func(F::CtrlLetter('E')));
            // a coach from the Coaches list counts too, but does not bring the list back
            finished(&mut wp, "Margins");
            assert!(done()[4] && !wp.has_screens());
            open(&mut wp);
            wp.input(Input::Char('r'));
            assert!(!done().iter().any(|d| *d));
            wp.input(Input::Func(F::Cancel));
        }
        dlg::set(false);
    }
}
