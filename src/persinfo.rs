//! Personal Information and the templates that come with the program
//! (from 6.x): name and address are asked once, kept in the settings
//! (`personal`, the fields joined by `|`) and filled into Letter, Memo and
//! Fax Cover Sheet.  A file of the same name in the template folder takes
//! the place of one of the three.

use crate::dlg;
use crate::doc::{Attr, Code, El};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};

/// The fields, in the order they are asked and stored.
pub const FIELDS: [&str; 8] = ["Name", "Title", "Organization", "Address", "City, State ZIP", "Telephone", "Fax", "E-mail"];

/// The templates that need no file.
pub const BUILT_IN: [&str; 3] = ["Letter", "Memo", "Fax Cover Sheet"];

/// The stored values, one per field.
pub fn values(stored: &str) -> Vec<String> {
    let mut v: Vec<String> = stored.split('|').map(str::to_string).collect();
    v.resize(FIELDS.len(), String::new());
    v
}

pub fn join(v: &[String]) -> String {
    let s = v.iter().map(|s| s.replace('|', "/").trim().to_string()).collect::<Vec<_>>().join("|");
    if s.chars().all(|c| c == '|') { String::new() } else { s }
}

/// The text of a built-in template: `*Text*` is a bold line, `^` in front
/// centres a line, `@` is where the cursor waits.  Lines whose field is
/// empty are left out.
fn text(k: usize, v: &[String], date: &str) -> String {
    let [name, title, org, addr, city, tel, fax, mail] = [0, 1, 2, 3, 4, 5, 6, 7].map(|i| v[i].as_str());
    let lines = |ls: &[&str]| ls.iter().filter(|l| !l.is_empty()).map(|l| l.to_string()).collect::<Vec<_>>().join("\n");
    let with = |label: &str, val: &str| if val.is_empty() { String::new() } else { format!("{label}{val}") };
    match k {
        0 => format!("{}\n\n{date}\n\n@\n\n\nDear ,\n\n\n\nSincerely,\n\n\n{}\n", lines(&[name, org, addr, city, &with("Telephone: ", tel), &with("E-mail: ", mail)]), lines(&[name, title])),
        1 => format!("^*MEMORANDUM*\n\nTo:\t@\nFrom:\t{}\nDate:\t{date}\nRE:\t\n\n", lines(&[&[name, title].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(", ")])),
        _ => format!(
            "^*FAX*\n\nTo:\t@\nFax number:\t\n\nFrom:\t{name}\n{}\nDate:\t{date}\nPages, with this one:\t\n\nMessage:\n\n",
            lines(&[&with("Organization:\t", org), &with("Telephone:\t", tel), &with("Fax:\t", fax), &with("E-mail:\t", mail)])
        ),
    }
}

/// The elements of a built-in template and where the cursor waits.
pub fn build(k: usize, stored: &str, date: &str) -> (Vec<El>, usize) {
    let (mut els, mut at) = (Vec::new(), None);
    for line in text(k, &values(stored), date).split_inclusive('\n') {
        let mut rest = line;
        if let Some(r) = rest.strip_prefix('^') {
            els.push(El::Code(Code::Center));
            rest = r;
        }
        let mut bold = false;
        for c in rest.chars() {
            match c {
                '*' => {
                    els.push(El::Code(if bold { Code::AttrOff(Attr::Bold) } else { Code::AttrOn(Attr::Bold) }));
                    bold = !bold;
                }
                '@' => at = Some(els.len()),
                '\t' => els.push(El::Code(Code::Tab)),
                '\n' => els.push(El::Code(Code::HRt)),
                c => els.push(El::Ch(c)),
            }
        }
    }
    let n = els.len();
    (els, at.unwrap_or(n))
}

/// A new document from the built-in template `k`, in a document that is
/// not in use.  The first time, Personal Information is asked for.
pub fn open_template(wp: &mut Wp, k: usize) {
    if wp.settings.personal.is_empty() {
        wp.push(Box::new(Info::new(wp, Some(k))));
        return;
    }
    if wp.doc_in_use(wp.cur) {
        match (0..wp.docs.len()).find(|&j| !wp.doc_in_use(j)) {
            Some(j) => wp.switch_to(j),
            None => {
                wp.flash("ERROR: All documents are in use — exit one first (F7)");
                return;
            }
        }
    }
    let date = crate::menus::format_date(&wp.date_format(), wp.german_dates());
    let (els, at) = build(k, &wp.settings.personal, &date);
    let e = wp.ed();
    e.insert_els(&els);
    e.cursor = at.min(e.doc.els.len());
    wp.after_edit();
}

/// The screen Personal Information: Up and Down choose a field, typing
/// changes it; F7 keeps, F1 leaves all as it was.
pub struct Info {
    v: Vec<Vec<char>>,
    sel: usize,
    pos: usize,
    /// the template to go on with
    then: Option<usize>,
    /// (6.x) the button with the focus: 0 OK, 1 Cancel; None: a field has it
    btn: Option<usize>,
}

impl Info {
    pub fn new(wp: &Wp, then: Option<usize>) -> Info {
        let v: Vec<Vec<char>> = values(&wp.settings.personal).iter().map(|s| s.chars().collect()).collect();
        Info { pos: v[0].len(), v, sel: 0, then, btn: None }
    }

    fn to(&mut self, k: usize) {
        self.sel = k.min(FIELDS.len() - 1);
        self.pos = self.v[self.sel].len();
    }

    fn keep(&mut self, wp: &mut Wp) -> Outcome {
        let mut s = join(&self.v.iter().map(|f| f.iter().collect::<String>()).collect::<Vec<_>>());
        if s.is_empty() && self.then.is_some() {
            // (asked once: nothing given is an answer too)
            s = "|".into();
        }
        crate::setup::change(wp, move |st| st.personal = s);
        if let Some(k) = self.then {
            open_template(wp, k);
        }
        Outcome::Close
    }
}

impl Screen for Info {
    fn full_screen(&self) -> bool {
        !dlg::on()
    }

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.to(n);
        self.btn = None;
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x box: Tab (or Down) out of the last field goes to OK,
        // Cancel, and round to the first field; Enter or Space on a button
        // presses it
        if dlg::on() {
            let n = FIELDS.len();
            if let Some(b) = self.btn {
                if let Some(fwd) = dlg::focus_step(i) {
                    let at = dlg::step(n + b, n + 2, fwd);
                    if at < n {
                        self.btn = None;
                        self.to(at);
                    } else {
                        self.btn = Some(at - n);
                    }
                    return Outcome::Keep;
                }
                match i {
                    Input::Func(Func::Enter) | Input::Char(' ') if b == 1 => return Outcome::Close,
                    Input::Func(Func::Enter) | Input::Char(' ') => return self.keep(wp),
                    Input::Char(_) | Input::Func(Func::Backspace | Func::Del | Func::DelEol) => return Outcome::Keep,
                    _ => {}
                }
            } else {
                match i {
                    Input::Func(Func::Down | Func::Tab) if self.sel + 1 == n => {
                        self.btn = Some(0);
                        return Outcome::Keep;
                    }
                    Input::Func(Func::Up | Func::MarRel) if self.sel == 0 => {
                        self.btn = Some(1);
                        return Outcome::Keep;
                    }
                    _ => {}
                }
            }
        }
        let f = &mut self.v[self.sel];
        match i {
            Input::Char(c) => {
                f.insert(self.pos, *c);
                self.pos += 1;
            }
            Input::Func(Func::Backspace) if self.pos > 0 => {
                self.pos -= 1;
                f.remove(self.pos);
            }
            Input::Func(Func::Del) if self.pos < f.len() => {
                f.remove(self.pos);
            }
            Input::Func(Func::DelEol) => f.truncate(self.pos),
            Input::Func(Func::Left) => self.pos = self.pos.saturating_sub(1),
            Input::Func(Func::Right) => self.pos = (self.pos + 1).min(f.len()),
            Input::Func(Func::Up | Func::MarRel) => self.to(self.sel.saturating_sub(1)),
            Input::Func(Func::Down | Func::Tab) => self.to(self.sel + 1),
            Input::Func(Func::Enter) if self.sel + 1 < FIELDS.len() => self.to(self.sel + 1),
            Input::Func(Func::Enter | Func::Exit) => return self.keep(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = dlg::on();
        let (w, h) = if boxed { (66.min(g.cols), FIELDS.len() + 7) } else { (g.cols, g.rows) };
        let (x, y) = if boxed { dlg::place(g, w, h) } else { (0, 0) };
        let (st, field) = if boxed { (dlg::BOX, dlg::BTN) } else { (wp.theme.normal, wp.theme.normal.reverse()) };
        if boxed {
            dlg::frame(g, x, y, w, h, "Personal Information");
        } else {
            g.clear(st);
            g.text(1, 0, "Personal Information", st);
        }
        g.text(x + 3, y + 2, "For the templates Letter, Memo and Fax Cover Sheet.", st);
        let fw = w.saturating_sub(26).min(44);
        for (k, label) in FIELDS.iter().enumerate() {
            let row = y + 4 + k;
            g.text(x + 3, row, &format!("{label}:"), st);
            let s = &self.v[k];
            let start = if k == self.sel { self.pos.saturating_sub(fw - 1) } else { 0 };
            g.fill_row(row, x + 21, x + 21 + fw, ' ', field);
            g.text(x + 21, row, &s[start..].iter().take(fw - 1).collect::<String>(), field);
            wp.hit(row, x + 3, x + 21 + fw, HitAction::Select(k));
            if k == self.sel && self.btn.is_none() {
                g.cursor = Some((x + 21 + self.pos - start, row));
            }
        }
        let by = y + h - 2;
        if boxed {
            let b = dlg::button(wp, g, x + w - 22, by, "OK", self.btn == Some(0), Input::Func(Func::Exit));
            dlg::button(wp, g, b + 2, by, "Cancel", self.btn == Some(1), Input::Func(Func::Cancel));
            match self.btn {
                Some(0) => g.cursor = Some((x + w - 21, by)),
                Some(_) => g.cursor = Some((b + 3, by)),
                None => {}
            }
        } else {
            g.text(0, g.rows - 1, "Up/Down or Enter: next field; F7 Exit keeps; Cancel does not", st);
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

    fn start(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        dlg::set(boxes);
        wp.settings.personal = String::new();
        wp.settings.template_dir = Some(std::env::temp_dir().join("bsw51-no-templates-here"));
        wp
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn text(wp: &Wp) -> String {
        wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len())
    }

    #[test]
    fn the_fields_are_stored_in_one_setting() {
        let v = values("Pat Example|Clerk");
        assert_eq!(v.len(), FIELDS.len());
        assert_eq!(join(&v), "Pat Example|Clerk||||||");
        assert_eq!(join(&values("")), "");
        let s = crate::settings::Settings::parse("personal=Pat Example|Clerk||||||\n");
        assert_eq!(values(&s.personal)[1], "Clerk");
    }

    #[test]
    fn the_first_template_asks_for_personal_information_and_fills_it_in() {
        for boxes in [false, true] {
            let mut wp = start(boxes);
            crate::templates::menu(&mut wp);
            let s = screen(&wp);
            assert!(s.contains("Letter") && s.contains("Memo") && s.contains("Fax Cover Sheet") && s.contains("Personal Information"), "{s}");
            keys(&mut wp, "1");
            let s = screen(&wp);
            assert!(s.contains("Personal Information") && s.contains("Name:") && s.contains("City, State ZIP:") && s.contains("E-mail:"), "{s}");
            keys(&mut wp, "Pat Example");
            wp.input(Input::Func(Func::Enter));
            keys(&mut wp, "Clerk");
            wp.input(Input::Func(Func::Down));
            wp.input(Input::Func(Func::Down));
            keys(&mut wp, "1 Main Street");
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens());
            assert_eq!(values(&wp.settings.personal)[3], "1 Main Street");
            let t = text(&wp);
            assert!(t.starts_with("Pat Example\n1 Main Street\n\n") && t.contains("Dear ,") && t.ends_with("Sincerely,\n\n\nPat Example\nClerk\n"), "{t:?}");
            assert!(wp.ed_ref().path.is_none());
            // the second time nothing is asked; the memo goes into the next document
            crate::templates::menu(&mut wp);
            keys(&mut wp, "2");
            assert_eq!(wp.cur, 1);
            let t = text(&wp);
            assert!(t.starts_with("MEMORANDUM\n\nTo:\t\nFrom:\tPat Example, Clerk\nDate:\t"), "{t:?}");
            assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::Center))));
            // the cursor waits behind To:
            assert_eq!(wp.ed_ref().doc.plain_text(0, wp.ed_ref().cursor), "MEMORANDUM\n\nTo:\t");
        }
        dlg::set(false);
    }

    #[test]
    fn personal_information_can_be_changed_and_cancelled() {
        let mut wp = start(false);
        wp.settings.personal = "Pat Example|||||555 0100||".into();
        crate::templates::menu(&mut wp);
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("Pat Example") && screen(&wp).contains("555 0100"));
        keys(&mut wp, "X");
        wp.input(Input::Func(Func::Cancel));
        assert_eq!(wp.settings.personal, "Pat Example|||||555 0100||");
        crate::templates::menu(&mut wp);
        keys(&mut wp, "4");
        wp.input(Input::Func(Func::Backspace));
        wp.input(Input::Func(Func::Exit));
        assert_eq!(values(&wp.settings.personal)[0], "Pat Exampl");
        // the fax cover sheet: lines without a value are left out
        crate::templates::menu(&mut wp);
        keys(&mut wp, "3");
        let t = text(&wp);
        assert!(t.starts_with("FAX\n\nTo:\t\nFax number:\t\n\nFrom:\tPat Exampl\nTelephone:\t555 0100\nDate:\t"), "{t:?}");
        assert!(!t.contains("Organization"));
    }

    #[test]
    fn personal_information_box_has_a_focus() {
        let mut wp = start(true);
        wp.settings.personal = "Pat Example|||||555 0100||".into();
        crate::templates::menu(&mut wp);
        keys(&mut wp, "4");
        // the fields as before: typing, Tab to the next one
        keys(&mut wp, "!");
        wp.input(Input::Func(Func::Tab));
        keys(&mut wp, "Clerk");
        // Shift-Tab out of the first field: Cancel; Enter on it keeps nothing
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::MarRel));
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let s = screen(&wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(" Cancel ")).unwrap();
        let col = line[..line.find(" Cancel ").unwrap()].chars().count();
        assert_eq!(g.cells[row * g.cols + col + 1].bg, dlg::SEL.bg, "{s}");
        // typing on a button does nothing; Shift-Tab to OK, Enter keeps
        keys(&mut wp, "x");
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        assert_eq!(wp.settings.personal, "Pat Example!|Clerk||||555 0100||");
        // Tab out of the last field: OK, then Cancel, Enter
        crate::templates::menu(&mut wp);
        keys(&mut wp, "4");
        for _ in 0..FIELDS.len() + 1 {
            wp.input(Input::Func(Func::Tab));
        }
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        dlg::set(false);
    }

    #[test]
    fn a_file_of_the_same_name_takes_the_place_of_a_built_in_template() {
        let mut wp = start(false);
        let d = std::env::temp_dir().join(format!("bsw51-pers-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("Memo.txt"), "My own memo\n").unwrap();
        wp.settings.template_dir = Some(d.clone());
        crate::templates::menu(&mut wp);
        let s = screen(&wp);
        assert_eq!(s.matches("Memo").count(), 1, "{s}");
        keys(&mut wp, "1");
        assert!(text(&wp).starts_with("My own memo"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
