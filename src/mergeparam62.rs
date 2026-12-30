//! Parameter Entry of the 6.2 interface: the parameters of a merge command
//! in one box, as the real 6.2 asks them (measured, round 2.0.14):
//!
//! * the command with the names of its parameters, below it one field for
//!   each; the box starts in the first one;
//! * Tab and Down go to the next field, Shift-Tab and Up to the one
//!   before, Enter and F7 to OK; Esc gives up what was typed in the field
//!   and goes to OK, a second Esc leaves the box;
//! * while no field is open they have numbers;
//! * FIELD: F5 asks a data file and lists its field names; the one chosen
//!   goes in at once;
//! * a list (`CASEOF`, `FOREACH`, `FIELDNAMES`) is one field, its entries
//!   parted by `;`.

use super::*;
use crate::search62::Field;
use crate::ui::ScreenKind;

/// The names of the fields where they are not those of the 5.1 prompts
/// (a parameter that may stay empty: in brackets).
const LABELS: [(&str, &[&str]); 11] = [
    ("CASEOF", &["Expression[;...;expression]"]),
    ("CASE", &["~Expression:", "~Case;label;...:"]),
    ("CASE CALL", &["~Expression:", "~Case;label;...:"]),
    ("CHAR", &["~Variable:", "[~Prompt]:", "[~Title]:"]),
    ("FIELD NAMES", &["~Name1;...;nameN:"]),
    ("FOR", &["~Variable:", "~Start:", "S~top:", "[St~ep]:"]),
    ("FOR EACH", &["~Variable:", "~Expr1;...;exprN:"]),
    ("INPUT", &["[~Prompt]:"]),
    ("STRPOS", &["~Expression:", "~Subexpression:"]),
    ("TEXT", &["~Variable:", "[~Prompt]:", "[~Title]:"]),
    ("WAIT", &["10ths of a Second to ~Wait:"]),
];

/// The names of a command's fields, `~` before the letter of each.
fn labels(name: &str) -> Vec<String> {
    match LABELS.iter().find(|l| l.0 == name) {
        Some(l) => l.1.iter().map(|s| s.to_string()).collect(),
        None => find_cmd(name).map(|c| c.3.iter().map(|p| format!("~{p}")).collect()).unwrap_or_default(),
    }
}

/// The parameters of `name` from its fields.
pub(super) fn params(name: &str, texts: &[String]) -> Vec<String> {
    let (fixed, list) = spec(name);
    let fixed = fixed as usize;
    let mut v: Vec<String> = texts.iter().take(fixed).cloned().collect();
    if list {
        // (an empty entry would end the list)
        v.extend(texts.iter().skip(fixed).flat_map(|t| t.split(';')).filter(|t| !t.is_empty()).map(String::from));
    } else if let Some(last) = v.last_mut() {
        // (a title: it stands behind the prompt, as `parse62` reads it)
        for t in texts.iter().skip(fixed).filter(|t| !t.is_empty()) {
            last.push(';');
            last.push_str(t);
        }
    }
    v
}

pub(crate) struct ParamBox {
    name: &'static str,
    /// The command as the list shows it.
    shown: String,
    labels: Vec<String>,
    fields: Vec<Field>,
    /// The place with the focus: the fields, OK, Cancel.
    at: usize,
    /// The field with the focus is open; what it held before.
    before: Option<String>,
}

impl ParamBox {
    pub(crate) fn new(name: &'static str) -> Box<dyn Screen> {
        let n62 = name62(name);
        let six = LIST62.iter().find(|l| crate::compat::is62("merge") && l.0.split('(').next() == Some(n62.as_str()));
        let shown = match six {
            Some(l) => l.0.to_string(),
            None => find_cmd(name).map(template).unwrap_or_else(|| name.to_string()),
        };
        let labels = labels(name);
        let fields = vec![Field::default(); labels.len()];
        Box::new(ParamBox { name, shown, labels, fields, at: 0, before: Some(String::new()) })
    }

    /// The focus to place `at`; `open`: a field is opened, its text marked.
    fn go(&mut self, at: usize, open: bool) {
        self.at = at;
        self.before = None;
        if let Some(f) = self.fields.get_mut(at).filter(|_| open) {
            let s = f.string();
            *f = Field::new(&s, true);
            self.before = Some(s);
        }
    }

    fn step(&mut self, fwd: bool, open: bool) {
        self.go(dlg::step(self.at, self.fields.len() + 2, fwd), open);
    }

    fn done(&self, wp: &mut Wp) -> Outcome {
        let texts: Vec<String> = self.fields.iter().map(Field::string).collect();
        insert(wp, command_els(self.name, &params(self.name, &texts), spec(self.name).1));
        Outcome::Close
    }
}

impl Screen for ParamBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    /// A click on a field.
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if n < self.fields.len() {
            self.go(n, true);
        }
        Outcome::Keep
    }
    fn take_text(&mut self, s: &str) -> bool {
        match self.fields.get_mut(self.at).filter(|_| self.before.is_some()) {
            Some(f) => {
                f.insert(s);
                true
            }
            None => false,
        }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.fields.len();
        if self.name == "FIELD" && *i == Input::Func(Func::List) {
            return Outcome::Replace(ask_data_file());
        }
        if let Some(before) = &self.before {
            match i {
                Input::Func(Func::Tab | Func::Down) => self.step(true, true),
                Input::Func(Func::MarRel | Func::Up) => self.step(false, true),
                Input::Func(Func::Enter | Func::Exit) => self.go(n, false),
                Input::Func(Func::Cancel | Func::Esc) => {
                    self.fields[self.at].set(&before.clone());
                    self.go(n, false);
                }
                _ => {
                    self.fields[self.at].key(i);
                }
            }
            return Outcome::Keep;
        }
        if let Some(fwd) = dlg::focus_step(i) {
            self.step(fwd, dlg::is_tab(i));
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Exit) => return self.done(wp),
            Input::Func(Func::Enter) | Input::Char(' ') => {
                if self.at == n + 1 {
                    return Outcome::Close;
                }
                if self.at == n {
                    return self.done(wp);
                }
                self.go(self.at, true);
            }
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                let num = c.to_digit(10).and_then(|d| (d as usize).checked_sub(1)).filter(|&k| k < n);
                if let Some(k) = num.or_else(|| self.labels.iter().position(|l| dlg::mnemonic(l) == Some(c))) {
                    self.go(k, true);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    /// Measured: 68 wide from column 5, line 5 of 25.
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let n = self.fields.len();
        #[cfg(test)]
        dlg::note_answers("Parameter Entry", self.labels.iter().enumerate().map(|(k, l)| dlg::answer((b'1' + k as u8) as char, l)).collect(), vec![]);
        let (w, h) = (68.min(g.cols), (6 + 2 * n).min(g.rows.saturating_sub(1)).max(3));
        let (x, y) = (5.min(g.cols - w), 5.min(g.rows.saturating_sub(h + 1)));
        dlg::frame(g, x, y, w, h, "Parameter Entry");
        let (by, right) = ((y + h).saturating_sub(2), (x + w).saturating_sub(3));
        let clip = |s: &str, at: usize| s.chars().take(right.saturating_sub(at)).collect::<String>();
        if y + 2 < by {
            g.text(x + 4, y + 2, &clip(&self.shown, x + 4), dlg::BOX);
        }
        let open = self.before.is_some();
        let mut cursor = None;
        // (the open field last: its frame lies over the lines beside it)
        let order = (0..n).filter(|&k| k != self.at).chain((0..n).filter(|&k| k == self.at));
        for k in order {
            let row = y + 4 + 2 * k;
            if row >= by {
                continue;
            }
            let (label, f) = (&self.labels[k], &self.fields[k]);
            let lx = x + 7;
            let fx = lx + dlg::width(label) + 1;
            let room = right.saturating_sub(fx + 1);
            if open && k == self.at {
                g.text(lx, row, &clip(&label.replace('~', ""), lx), dlg::MN);
                if room > 2 {
                    dlg::inner(g, fx, row - 1, room + 1, 3, "");
                    let st = if f.fresh && !f.text.is_empty() { dlg::SEL } else { dlg::BOX };
                    if st == dlg::SEL {
                        let s: String = f.text[f.text.len().saturating_sub(room - 2)..].iter().collect();
                        g.text(fx + 1, row, &s, st);
                        cursor = Some((fx + 1, row));
                    } else {
                        cursor = Some((f.draw(g, fx + 1, row, room - 1, st), row));
                    }
                } else {
                    cursor = Some((lx, row));
                }
            } else {
                let on = !open && k == self.at;
                if open {
                    g.text(lx, row, &clip(&label.replace('~', ""), lx), dlg::BOX);
                } else {
                    g.text(x + 4, row, &format!("{}.", k + 1), dlg::MN);
                    dlg::label(g, lx, row, label, on);
                    if on {
                        cursor = Some((lx, row));
                    }
                }
                let s: String = f.text.iter().take(room.saturating_sub(1)).collect();
                g.text(fx + 1, row, &s, if open { dlg::BOX } else { dlg::MN });
            }
            wp.hit(row, x + 4, right, HitAction::Select(k));
        }
        if self.name == "FIELD" && w >= 60 {
            crate::fileprompt::key_button(wp, g, x + 2, by, "List Field Names... F5", Some(Input::Func(Func::List)));
        }
        let ok = dlg::ok_cancel(wp, g, x, w, by, !open && self.at == n, !open && self.at == n + 1, Input::Func(Func::Exit));
        g.cursor = cursor.or(Some((if self.at == n + 1 { ok + 11 } else { ok + 1 }, by)));
    }
}

// ----------------------------------------------------- List Field Names

/// F5 in the box of FIELD: the data file the names are taken from.
fn ask_data_file() -> Box<dyn Screen> {
    crate::screens::Prompt::for_file("Data File Name:", "", |wp, s| {
        let Some(s) = s.filter(|s| !s.trim().is_empty()) else { return Some(ParamBox::new("FIELD")) };
        let path = wp.resolve_path(s.trim());
        match super::super::load_data(&path) {
            Ok(d) if !d.field_list().is_empty() => Some(Box::new(FieldNames::new(path, d.field_list())) as Box<dyn Screen>),
            Ok(_) => {
                wp.flash("ERROR: There are no field names in this file");
                Some(ParamBox::new("FIELD"))
            }
            Err(e) => {
                wp.flash(&if path.is_file() { format!("ERROR: {e}") } else { format!("ERROR: File not found -- {}", path.display()) });
                Some(ParamBox::new("FIELD"))
            }
        }
    })
}

/// The box List Field Names: the names shown in capitals and in order (put
/// in as the data file spells them), above them
/// the letters typed (the bar goes to the first name that starts so).
/// Enter puts FIELD with the name in; Esc goes back to Parameter Entry.
pub(crate) struct FieldNames {
    file: std::path::PathBuf,
    names: Vec<String>,
    sel: usize,
    typed: String,
}

impl FieldNames {
    fn new(file: std::path::PathBuf, names: Vec<String>) -> FieldNames {
        let mut names: Vec<String> = names.iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
        if names.iter().any(|n| n.parse::<u32>().is_err()) {
            names.sort_by_key(|n| n.to_uppercase());
        }
        FieldNames { file, names, sel: 0, typed: String::new() }
    }
    fn select(&self, wp: &mut Wp) -> Outcome {
        let Some(n) = self.names.get(self.sel) else { return Outcome::Keep };
        insert(wp, command_els("FIELD", &[n.clone()], spec("FIELD").1));
        Outcome::Close
    }
    fn go(&mut self, to: usize) {
        self.sel = to.min(self.names.len().saturating_sub(1));
        self.typed.clear();
    }
}

impl Screen for FieldNames {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.go(n);
        if double { self.select(wp) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Replace(ParamBox::new("FIELD")),
            Input::Func(Func::Enter | Func::Exit) => return self.select(wp),
            Input::Func(Func::Block) => return Outcome::Replace(ask_data_file()),
            Input::Func(Func::Up) => self.go(self.sel.saturating_sub(1)),
            Input::Func(Func::Down) => self.go(self.sel + 1),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.go(self.sel.saturating_sub(11)),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.go(self.sel + 11),
            Input::Func(Func::Home) => self.go(0),
            Input::Func(Func::End) => self.go(usize::MAX),
            Input::Func(Func::Backspace) => {
                self.typed.pop();
            }
            Input::Char(c) => {
                self.typed.extend(c.to_uppercase());
                if let Some(k) = self.names.iter().position(|n| n.to_uppercase().starts_with(&self.typed)) {
                    self.sel = k;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
    /// Measured: 49 by 20 from column 2, line 1.
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (49.min(g.cols), 20.min(g.rows.saturating_sub(1)).max(3));
        let (x, y) = (2.min(g.cols - w), 1.min(g.rows.saturating_sub(h + 1)));
        dlg::frame(g, x, y, w, h, "List Field Names");
        let right = (x + w).saturating_sub(3);
        let clip = |s: &str, at: usize| s.chars().take(right.saturating_sub(at)).collect::<String>();
        let by = (y + h).saturating_sub(2);
        if y + 2 < by {
            g.text(x + 3, y + 2, &clip(&format!("Data File:  {}", self.file.display()), x + 3), dlg::BOX);
        }
        let vis = h.saturating_sub(9);
        if vis > 0 && w > 10 {
            dlg::inner(g, x + 2, y + 3, w - 4, h - 5, "");
            g.text(x + 4, y + 4, &clip(&self.typed, x + 4), dlg::BOX);
            g.text(x + 3, y + 5, &"─".repeat(w - 6), dlg::BOX);
            let top = (self.sel + 1).saturating_sub(vis);
            for (r, (k, n)) in self.names.iter().enumerate().skip(top).take(vis).enumerate() {
                g.text(x + 4, y + 6 + r, &clip(&n.to_uppercase(), x + 4), if k == self.sel { dlg::SEL } else { dlg::BOX });
                wp.hit(y + 6 + r, x + 3, right, HitAction::Select(k));
            }
        }
        if w >= 49 {
            crate::fileprompt::key_button(wp, g, x + 2, by, "Change Data File... F4", Some(Input::Func(Func::Block)));
        }
        let row = [dlg::Btn::key("Select", true, Input::Func(Func::Enter)), dlg::Btn::key("Cancel", false, Input::Func(Func::Cancel))];
        dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        g.cursor = Some((x + (4 + self.typed.chars().count()).min(w - 1), (y + 4).min(g.rows - 1)));
    }
}
