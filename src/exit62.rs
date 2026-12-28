//! Exit (F7) in the 6.2 interface: the box `Document 1` with the question
//! whether to save, which names the file (Save As..., Yes, No, Cancel),
//! and the box Exit behind it (Yes, No, Cancel).  As the real 6.2 has
//! them (measured): Enter saves a changed document and does not save an
//! unchanged one; Yes saves a document that has a name under it at once;
//! F7 in either box leaves it and goes back to the text; after No for a
//! changed document Exit says that the changes are not saved, and Enter
//! is then Cancel.  The 5.1 interface keeps its two questions.

use crate::dlg;
use crate::grid::{Grid, Style, F_UNDER, pal};
use crate::keys::{Func, Input};
use crate::screens::Next;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

#[derive(Clone, Copy, PartialEq)]
enum Btn {
    SaveAs,
    Yes,
    No,
    Cancel,
}

impl Btn {
    fn label(self) -> &'static str {
        match self {
            Btn::SaveAs => "~Save As...",
            Btn::Yes => " ~Yes ",
            Btn::No => " ~No ",
            Btn::Cancel => "Cancel",
        }
    }
    fn key(self) -> Input {
        match self {
            Btn::SaveAs => Input::Char('s'),
            Btn::Yes => Input::Char('y'),
            Btn::No => Input::Char('n'),
            Btn::Cancel => Input::Func(Func::Cancel),
        }
    }
}

struct ExitBox {
    title: String,
    /// The question; the file's name in it stands between the two halves.
    ask: (String, String, String),
    notes: Vec<&'static str>,
    buttons: &'static [Btn],
    focus: dlg::Focus,
    /// The size of the box, frame included (wider for a long file name).
    size: (usize, usize),
    /// The box Exit (else the question whether to save).
    leaving: bool,
}

/// F7: save the document?
pub fn save_question(wp: &Wp) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let name = e.path.as_ref().map_or_else(|| "(Untitled)".to_string(), |p| p.display().to_string());
    let notes = if e.modified { vec!["Document has been modified."] } else { vec![] };
    Box::new(ExitBox {
        title: format!("Document {}", wp.cur + 1),
        ask: ("Save ".into(), name, "?".into()),
        size: (45, if e.modified { 8 } else { 6 }),
        notes,
        buttons: &[Btn::SaveAs, Btn::Yes, Btn::No, Btn::Cancel],
        focus: dlg::Focus::new(if e.modified { 1 } else { 2 }),
        leaving: false,
    })
}

/// … and then: leave the program, or (another document is in use) only
/// this document?
pub fn leave_question(wp: &Wp, others: bool) -> Box<dyn Screen> {
    let q = if others { format!("Exit Document {}?", wp.cur + 1) } else { "Exit Blue Screen Writer 51?".to_string() };
    let lost = wp.ed_ref().modified;
    Box::new(ExitBox {
        title: "Exit".into(),
        ask: (q, String::new(), String::new()),
        size: if lost { (41, 9) } else { (31, 6) },
        notes: if lost { vec!["Changes have not been saved.", "Press Cancel to return to document."] } else { vec![] },
        buttons: &[Btn::Yes, Btn::No, Btn::Cancel],
        focus: dlg::Focus::new(if lost { 2 } else { 1 }),
        leaving: true,
    })
}

/// Yes: a document with a name is saved under it at once (as Save,
/// Ctrl-F12), one without asks for the name; then the box Exit.
fn save(wp: &mut Wp) -> Next {
    let Some(p) = wp.ed_ref().path.clone() else {
        wp.save_flow(true);
        return None;
    };
    if crate::summary62::before_save(wp, true) {
        return None;
    }
    // (changed elsewhere, or a format that cannot hold it all: asked first)
    if wp.save_would_lose(&p) {
        return wp.save_to(p, true);
    }
    // (not saved: the message says why, and the document stays)
    if wp.do_save(&p) { wp.exit_question() } else { None }
}

impl ExitBox {
    fn press(&mut self, wp: &mut Wp, b: Btn) -> Outcome {
        let next = match (b, self.leaving) {
            (Btn::Cancel, _) => None,
            (Btn::SaveAs, _) => {
                wp.save_flow(true);
                None
            }
            (Btn::Yes, false) => save(wp),
            (Btn::No, false) => wp.exit_question(),
            (b, true) => {
                wp.leave_document(b == Btn::Yes);
                None
            }
        };
        next.map_or(Outcome::Close, Outcome::Replace)
    }
}

impl Screen for ExitBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Question
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.focus.key(i, self.buttons.len()) {
            return Outcome::Keep;
        }
        let b = match i {
            Input::Func(Func::Enter) | Input::Char(' ') => self.buttons[self.focus.at],
            Input::Func(Func::Exit | Func::Cancel | Func::Esc) => Btn::Cancel,
            Input::Char(c) => match c.to_ascii_lowercase() {
                'y' | 'j' => Btn::Yes,
                'n' => Btn::No,
                's' if !self.leaving => Btn::SaveAs,
                _ => return Outcome::Keep,
            },
            _ => return Outcome::Keep,
        };
        self.press(wp, b)
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (a, name, z) = &self.ask;
        let n = |s: &str| s.chars().count();
        // (a name too long for the screen loses its middle)
        let name = crate::ui::short_path(name, g.cols.saturating_sub(n(a) + n(z) + 8).max(8));
        let len = n(a) + n(&name) + n(z);
        let (w, h) = (self.size.0.max(len + 8).min(g.cols), self.size.1.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, &self.title);
        let mid = |l: usize| x + w.saturating_sub(l) / 2;
        let c = g.text(mid(len), y + 2, a, dlg::BOX);
        // (the name of the file: blue, underlined on the black-and-white screen)
        let st = if dlg::parens() {
            Style { flags: dlg::BOX.flags | F_UNDER, ..dlg::BOX }
        } else if dlg::resolve(dlg::BOX.bg) == pal::LGRAY {
            Style { fg: pal::BLUE, ..dlg::BOX }
        } else {
            dlg::BOX
        };
        let c = g.text(c, y + 2, &name, st);
        g.text(c, y + 2, z, dlg::BOX);
        let by = (y + h).saturating_sub(2);
        for (k, l) in self.notes.iter().enumerate().filter(|n| y + 4 + n.0 < by) {
            g.text(mid(n(l)), y + 4 + k, l, dlg::BOX);
        }
        // the buttons, the last one two blanks before the frame
        // (one where they have no room; one that is still too much is not drawn)
        let wide: usize = self.buttons.iter().map(|b| dlg::button_w(b.label()) + 2).sum();
        let gap = if wide + 2 <= w { 2 } else { 1 };
        let mut end = (x + w).saturating_sub(1 + gap);
        for (k, b) in self.buttons.iter().enumerate().rev() {
            let (on, e) = (self.focus.is(k), end);
            let Some(c) = e.checked_sub(dlg::button_w(b.label())).filter(|&c| c > x) else { break };
            if dlg::parens() {
                // (6.2: the parentheses at the ends of the button)
                g.fill_row(by, c, e, ' ', dlg::BOX);
                g.put(c, by, '(', dlg::BOX);
                let (st, mn) = if on { (dlg::SEL, dlg::SEL) } else { (dlg::BOX, dlg::MN) };
                g.text_mn(c + 1, by, b.label(), st, mn);
                g.put(e - 1, by, ')', dlg::BOX);
                wp.hit(by, c, e, HitAction::Input(b.key()));
            } else {
                dlg::button(wp, g, c, by, b.label(), on, b.key());
            }
            if on {
                g.cursor = Some((c + 1 + usize::from(b.label().starts_with(' ')), by));
            }
            end = c.saturating_sub(gap);
        }
    }
}
