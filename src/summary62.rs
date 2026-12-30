//! The document summary: the 5.1 screen (Shift-F8, 3, 5) with the extras
//! of 6.x on letters of their own, the box of the 6.2 interface (File,
//! Summary), Document Summary Setup, Extract, Print and Save, and the
//! summary asked for when a document without one is saved.

use crate::doc::{Document, Summary};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::menus::{Edit, Form, Item};
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

/// The fields in the order of the 6.2 box.
pub const FIELDS: [&str; 8] = ["Descriptive Name", "Descriptive Type", "Author", "Typist", "Subject", "Account", "Keywords", "Abstract"];

pub fn field(s: &Summary, k: usize) -> &String {
    [&s.descriptive_name, &s.doc_type, &s.author, &s.typist, &s.subject, &s.account, &s.keywords, &s.comments][k.min(7)]
}

pub fn field_mut(s: &mut Summary, k: usize) -> &mut String {
    match k {
        0 => &mut s.descriptive_name,
        1 => &mut s.doc_type,
        2 => &mut s.author,
        3 => &mut s.typist,
        4 => &mut s.subject,
        5 => &mut s.account,
        6 => &mut s.keywords,
        _ => &mut s.comments,
    }
}

/// A document has a summary when one of its fields holds something.
pub fn is_empty(s: &Summary) -> bool {
    (0..8).all(|k| field(s, k).trim().is_empty())
}

// ----------------------------------------------------------------- setup

/// Document Summary Setup, and the author and typist of the summary made
/// last (Extract offers them again).
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    /// The text a subject line starts with.
    pub subject_text: String,
    pub default_type: String,
    /// Saving or leaving a document without a summary opens the summary first.
    pub on_save: bool,
    pub author: String,
    pub typist: String,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup { subject_text: "RE:".into(), default_type: String::new(), on_save: false, author: String::new(), typist: String::new() }
    }
}

impl Setup {
    /// One line of settings.txt; false: not one of these.
    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        match k {
            "summary_subject_text" => self.subject_text = v.to_string(),
            "summary_default_type" => self.default_type = v.to_string(),
            "summary_on_save" => self.on_save = v == "yes",
            "summary_author" => self.author = v.to_string(),
            "summary_typist" => self.typist = v.to_string(),
            _ => return false,
        }
        true
    }

    pub fn save_kv(&self) -> String {
        let one = |s: &str| s.replace(['\n', '\r'], " ");
        format!("summary_subject_text={}\nsummary_default_type={}\nsummary_on_save={}\nsummary_author={}\nsummary_typist={}\n", one(&self.subject_text), one(&self.default_type), if self.on_save { "yes" } else { "no" }, one(&self.author), one(&self.typist))
    }
}

/// Document Summary Setup (Shift-F1 in the summary).
pub fn setup_form() -> Box<dyn Screen> {
    let text = |key: char, label: &'static str, get: fn(&Setup) -> &String, set: fn(&mut Setup, String)| Item {
        key,
        labels: vec![label],
        value: Rc::new(move |wp: &Wp| vec![get(&wp.settings.summary).clone()]),
        edit: Edit::Fields(Rc::new(move |wp: &mut Wp, v: Vec<String>| crate::setup::change(wp, |s| set(&mut s.summary, v[0].trim().to_string())))),
    };
    let items = vec![
        text('1', "~Subject Search Text", |s| &s.subject_text, |s, v| s.subject_text = v),
        text('2', "~Default Descriptive Type", |s| &s.default_type, |s, v| s.default_type = v),
        Item {
            key: '3',
            labels: vec!["~Create Summary on Exit/Save"],
            value: Rc::new(|wp: &Wp| vec![if wp.settings.summary.on_save { "Yes".into() } else { "No".into() }]),
            edit: Edit::YesNo(Rc::new(|wp, yes| crate::setup::change(wp, |s| s.summary.on_save = yes))),
        },
    ];
    Form::new("Document Summary Setup", items)
}

// ---------------------------------------------- extract, text, print, save

fn squeeze(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The summary the document itself gives: the subject is what follows the
/// subject search text on its line, the abstract the first 400 characters
/// of the text; author and typist are those of the summary made last, and
/// an empty type becomes the default type.
pub fn extract(doc: &Document, setup: &Setup) -> Summary {
    let mut s = doc.summary.clone();
    let text = doc.plain_text(0, doc.len().min(30_000));
    let fold = |c: char| c.to_lowercase().next().unwrap_or(c);
    let (tc, pat): (Vec<char>, Vec<char>) = (text.chars().collect(), setup.subject_text.trim().chars().map(fold).collect());
    if !pat.is_empty() {
        if let Some(at) = (0..tc.len().saturating_sub(pat.len() - 1)).find(|&k| tc[k..k + pat.len()].iter().zip(&pat).all(|(a, b)| fold(*a) == *b)) {
            let line: String = tc[at + pat.len()..].iter().take_while(|c| !matches!(c, '\n' | '\u{c}')).collect();
            let subject: String = squeeze(&line).chars().take(160).collect();
            if !subject.is_empty() {
                s.subject = subject;
            }
        }
    }
    let abs: String = squeeze(&text).chars().take(400).collect();
    if !abs.is_empty() {
        s.comments = abs.trim().to_string();
    }
    if !setup.author.is_empty() {
        s.author = setup.author.clone();
    }
    if !setup.typist.is_empty() {
        s.typist = setup.typist.clone();
    }
    if s.doc_type.trim().is_empty() {
        s.doc_type = setup.default_type.clone();
    }
    s
}

fn do_extract(wp: &mut Wp) {
    let s = extract(&wp.ed_ref().doc, &wp.settings.summary);
    let e = wp.ed();
    e.doc.summary = s;
    e.modified = true;
}

/// Author and typist as typed last go to the settings.
fn remember(wp: &mut Wp) {
    let s = &wp.ed_ref().doc.summary;
    let (a, t) = (s.author.trim().to_string(), s.typist.trim().to_string());
    let old = &wp.settings.summary;
    if (!a.is_empty() && a != old.author) || (!t.is_empty() && t != old.typist) {
        crate::setup::change(wp, |s| {
            if !a.is_empty() {
                s.summary.author = a;
            }
            if !t.is_empty() {
                s.summary.typist = t;
            }
        });
    }
}

/// When the file of the document was written last ("" for a new one).
fn revised(wp: &Wp) -> String {
    let t = wp.ed_ref().path.as_ref().and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok());
    t.map(|t| crate::filelist::fmt_time(t)).map(|(d, t)| format!("{d} {t}")).unwrap_or_default()
}

/// The summary as text: what Print prints and Save writes.
pub fn text(s: &Summary, file: &str, revised: &str) -> String {
    let mut out = String::from("Document Summary\n\n");
    let mut line = |label: &str, v: &str| out.push_str(&format!("{:<18}{}\n", format!("{label}:"), v));
    if !file.is_empty() {
        line("File", file);
    }
    if !revised.is_empty() {
        line("Revision Date", revised);
    }
    for k in 0..7 {
        line(FIELDS[k], field(s, k).trim());
    }
    out.push_str("\nAbstract:\n");
    // (the abstract in lines of about 60 letters)
    let mut col = 0;
    for w in s.comments.split_whitespace() {
        let n = w.chars().count();
        if col > 0 && col + 1 + n > 60 {
            out.push('\n');
            col = 0;
        }
        if col > 0 {
            out.push(' ');
            col += 1;
        }
        out.push_str(w);
        col += n;
    }
    out.push('\n');
    out
}

/// The summary of the document on screen as a document of its own.
pub fn document(wp: &Wp) -> Document {
    let e = wp.ed_ref();
    let file = e.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
    Document::from_text(&text(&e.doc.summary, &file, &revised(wp)))
}

/// Print the summary (nothing is printed in a headless run or a test:
/// the print path says what it would have sent).
pub fn print(wp: &mut Wp) {
    let mut ed = crate::editor::Editor::with_doc(document(wp), None);
    ed.set_metrics(Box::new(crate::fonts::TtfMetrics::new()));
    let m = crate::fonts::TtfMetrics::new();
    let pages = crate::pagex::sheets(&ed.doc, crate::page::build_pages(&ed.doc, &ed.layout, &m), &ed.layout);
    crate::print::send_to_printer(wp, &pages, "Document Summary");
}

/// Write the summary to a file, or add it to the end of one.
pub fn save_to(wp: &mut Wp, p: &Path, append: bool) {
    if wp.ed_ref().path.as_deref() == Some(p) {
        wp.flash("ERROR: That is the document itself");
        return;
    }
    let d = document(wp);
    let r = if append {
        let mut els = vec![crate::doc::El::Code(crate::doc::Code::HRt)];
        els.extend(d.els.iter().cloned());
        crate::fileio::append(p, &els, &d)
    } else {
        crate::fileio::save(p, &d)
    };
    match r {
        Ok(()) => wp.flash(&format!("Summary {} {}", if append { "added to" } else { "saved as" }, p.display())),
        Err(e) => wp.flash(&format!("ERROR: Can't save file -- {e}")),
    }
}

fn save_prompt() -> Box<dyn Screen> {
    Prompt::for_file("Save summary as:", "", |wp, s| {
        let s = s.filter(|s| !s.trim().is_empty())?;
        let p = crate::fileio::with_default_ext(&wp.resolve_path(&s));
        if !p.exists() {
            save_to(wp, &p, false);
            return None;
        }
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Some(MenuLine::new(&["~Replace", "~Append"], move |wp, k| {
            save_to(wp, &p, k == 1);
            None
        })
        .prefix(&format!("{name} exists: ")) as Box<dyn Screen>)
    })
}

fn delete_question() -> Box<dyn Screen> {
    YesNo::new("Delete Document Summary?", false, |wp, yes| {
        if yes {
            let e = wp.ed();
            e.doc.summary = Summary::default();
            e.modified = true;
        }
        None
    })
}

// ---------------------------------------------------------- the 5.1 screen

/// A field typed in the 5.1 screen; the first one of a new summary also
/// sets the default type.
fn set_field(wp: &mut Wp, k: usize, v: String) {
    let dt = wp.settings.summary.default_type.clone();
    let e = wp.ed();
    if is_empty(&e.doc.summary) && k != 1 && !v.trim().is_empty() {
        e.doc.summary.doc_type = dt;
    }
    *field_mut(&mut e.doc.summary, k) = v;
    e.modified = true;
    remember(wp);
}

/// What 5.1 shows, and below it (unless Setup hides them) the extras.
struct Sum51 {
    form: Box<Form>,
}

fn form51() -> Box<Form> {
    let fld = |key: char, label: &'static str, k: usize| Item {
        key,
        labels: vec![label],
        value: Rc::new(move |wp: &Wp| vec![field(&wp.ed_ref().doc.summary, k).clone()]),
        edit: Edit::Fields(Rc::new(move |wp: &mut Wp, v: Vec<String>| set_field(wp, k, v[0].clone()))),
    };
    let act = |key: char, label: &'static str| Item { key, labels: vec![label], value: Rc::new(|_: &Wp| vec![]), edit: Edit::None };
    let mut items = vec![fld('1', "Descriptive ~Name", 0), fld('2', "~Subject/Account", 4), fld('3', "Au~thor", 2), fld('4', "Typ~ist", 3), fld('5', "Co~mments", 7)];
    if crate::dlg::extras() {
        items.extend([fld('Y', "Descriptive T~ype", 1), fld('C', "A~ccount", 5), fld('K', "~Keywords", 6), act('X', "E~xtract from the Document"), act('P', "~Print the Summary"), act('F', "Save the Summary to a ~File")]);
        items.push(Item { key: 'U', labels: vec!["Summary Set~up"], value: Rc::new(|_: &Wp| vec![]), edit: Edit::Sub(Rc::new(|_| setup_form())) });
    }
    let mut f = Form::new("Document Summary", items);
    f.footer = "Selection: 0        (Retrieve to capture; Del to remove summary)".into();
    f
}

impl Screen for Sum51 {
    fn kind(&self) -> ScreenKind {
        self.form.kind()
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.form.mouse_select(wp, n, double)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g);
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if !self.form.busy() {
            let ex = crate::dlg::extras();
            match i {
                // (5.1: Retrieve fills the summary from the document, Del removes it)
                Input::Func(Func::Retrieve) => {
                    do_extract(wp);
                    return Outcome::Keep;
                }
                Input::Func(Func::Del) => return Outcome::Push(delete_question()),
                Input::Char('x' | 'X') if ex => {
                    do_extract(wp);
                    return Outcome::Keep;
                }
                Input::Char('p' | 'P') | Input::Func(Func::Print) if ex => {
                    print(wp);
                    return Outcome::Keep;
                }
                Input::Char('f' | 'F') | Input::Func(Func::Save) if ex => return Outcome::Push(save_prompt()),
                Input::Func(Func::Setup) if ex => return Outcome::Push(setup_form()),
                _ => {}
            }
        }
        // (5.1, measured: Space, Enter, F7, Shift-F8 or another key that is
        // no choice goes to the document, Cancel back to Format: Document)
        match self.form.input(wp, i) {
            Outcome::Close if !matches!(i, Input::Func(Func::Cancel | Func::Esc)) => Outcome::CloseAll,
            o => o,
        }
    }
}

// ---------------------------------------------------------- the 6.2 box

/// Document Summary of the 6.2 interface: the fields in a list (the bar
/// chooses, typing changes), and the buttons Setup, Extract, Print, Save,
/// Delete, OK and Cancel on the keys 6.2 has them on.
struct Box62 {
    sel: usize,
    edit: Option<String>,
    /// what Cancel puts back
    orig: (Summary, bool),
    /// the focus: 0 to 7 the fields (`sel`), then the buttons of `BUTTONS`
    focus: crate::dlg::Focus,
}

/// The buttons of the box in the order of Tab, and their keys.
const BUTTONS: [(&str, Func); 7] = [
    ("Setup... Shft+F1", Func::Setup),
    ("Extract Shft+F10", Func::Retrieve),
    ("Print Shft+F7", Func::Print),
    ("Save... F10", Func::Save),
    ("Delete F9", Func::EndField),
    ("OK", Func::Exit),
    ("Cancel", Func::Cancel),
];
/// The fields, before the buttons.
const NFIELDS: usize = 8;

impl Box62 {
    fn new(wp: &Wp) -> Box62 {
        let e = wp.ed_ref();
        Box62 { sel: 0, edit: None, orig: (e.doc.summary.clone(), e.modified), focus: crate::dlg::Focus::new(0) }
    }

    fn commit(&mut self, wp: &mut Wp) {
        if let Some(v) = self.edit.take() {
            if *field(&wp.ed_ref().doc.summary, self.sel) != v {
                let dt = wp.settings.summary.default_type.clone();
                let e = wp.ed();
                if is_empty(&e.doc.summary) && self.sel != 1 && !v.trim().is_empty() {
                    e.doc.summary.doc_type = dt;
                }
                *field_mut(&mut e.doc.summary, self.sel) = v;
                e.modified = true;
            }
        }
    }
}

impl Screen for Box62 {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.commit(wp);
        self.sel = n.min(7);
        self.focus.at = self.sel;
        if double {
            self.edit = Some(field(&wp.ed_ref().doc.summary, self.sel).clone());
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.edit.is_some() {
            match i {
                Input::Char(c) => self.edit.as_mut().unwrap().push(*c),
                Input::Func(Func::Backspace) => {
                    self.edit.as_mut().unwrap().pop();
                }
                Input::Func(Func::DelEol) => self.edit.as_mut().unwrap().clear(),
                Input::Func(Func::Cancel | Func::Esc) => self.edit = None,
                Input::Func(Func::Enter) => {
                    self.commit(wp);
                    self.sel = (self.sel + 1).min(7);
                    self.focus.at = self.sel;
                }
                // (Tab and the arrows take what was typed and move the focus)
                Input::Func(Func::Tab | Func::Down | Func::Up) => {
                    self.commit(wp);
                    return self.input(wp, i);
                }
                Input::Func(_) => {
                    // (a button key takes what was typed, then does its work)
                    self.commit(wp);
                    return self.input(wp, i);
                }
            }
            return Outcome::Keep;
        }
        // Tab and the arrows: the fields, then the buttons; Enter or Space
        // on a button presses it
        if self.focus.key(i, NFIELDS + BUTTONS.len()) {
            if self.focus.at < NFIELDS {
                self.sel = self.focus.at;
            }
            return Outcome::Keep;
        }
        if self.focus.at >= NFIELDS {
            match i {
                Input::Func(Func::Enter) | Input::Char(' ') => return self.input(wp, &Input::Func(BUTTONS[self.focus.at - NFIELDS].1)),
                // (typing belongs to the fields)
                Input::Char(_) | Input::Func(Func::Backspace | Func::DelEol) => return Outcome::Keep,
                _ => {}
            }
        }
        match i {
            Input::Func(Func::Home | Func::PgUp) => (self.sel, self.focus.at) = (0, 0),
            Input::Func(Func::End | Func::PgDn) => (self.sel, self.focus.at) = (7, 7),
            Input::Func(Func::Enter) => self.edit = Some(field(&wp.ed_ref().doc.summary, self.sel).clone()),
            Input::Char(c) => self.edit = Some(format!("{}{c}", field(&wp.ed_ref().doc.summary, self.sel))),
            Input::Func(Func::Backspace) => {
                let mut v = field(&wp.ed_ref().doc.summary, self.sel).clone();
                v.pop();
                self.edit = Some(v);
            }
            Input::Func(Func::DelEol) => self.edit = Some(String::new()),
            Input::Func(Func::Setup) => return Outcome::Push(setup_form()),
            Input::Func(Func::Retrieve) => do_extract(wp),
            Input::Func(Func::Print) => print(wp),
            Input::Func(Func::Save) => return Outcome::Push(save_prompt()),
            Input::Func(Func::EndField | Func::Del) => return Outcome::Push(delete_question()),
            Input::Func(Func::Exit) => {
                remember(wp);
                return Outcome::CloseAll;
            }
            Input::Func(Func::Cancel | Func::Esc) => {
                let e = wp.ed();
                e.doc.summary = self.orig.0.clone();
                e.modified = self.orig.1;
                return Outcome::Close;
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg;
        let (w, h) = (77.min(g.cols), 18);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Document Summary");
        dlg::inner(g, x + 2, y + 1, w - 4, 13, "Document Summary Fields");
        let (lx, vx) = (x + 4, x + 23);
        let vw = (x + w).saturating_sub(vx + 4).max(8);
        g.text(lx, y + 2, "Revision Date:", dlg::BOX);
        g.text(vx, y + 2, &revised(wp), dlg::BOX);
        let s = &wp.ed_ref().doc.summary;
        let at = self.focus.at;
        for k in 0..8 {
            let (row, lines) = (y + 3 + k, if k == 7 { 3 } else { 1 });
            let on = k == self.sel && at < NFIELDS;
            g.text(lx, row, &format!("{}:", FIELDS[k]), if on { dlg::MN } else { dlg::BOX });
            let editing = on && self.edit.is_some();
            let v: Vec<char> = if editing { self.edit.clone().unwrap_or_default() } else { field(s, k).clone() }.chars().collect();
            // (a value longer than its room: its start and "…"; while typed, its end)
            let room = vw * lines;
            let shown: Vec<char> = if v.len() <= room {
                v.clone()
            } else if editing {
                v[v.len() - room + 1..].to_vec()
            } else {
                v[..room - 1].iter().copied().chain(['…']).collect()
            };
            for l in 0..lines {
                let st = if on { dlg::SEL } else { dlg::BOX };
                g.fill_row(row + l, vx, vx + vw, ' ', st);
                let part: String = shown.iter().skip(l * vw).take(vw).collect();
                g.text(vx, row + l, &part, st);
                wp.hit(row + l, lx, vx + vw, HitAction::Select(k));
            }
            if editing {
                let n = shown.len().min(room - 1);
                g.cursor = Some((vx + n % vw, row + n / vw));
            } else if on {
                g.cursor = Some((vx, row));
            }
        }
        let f = |f: Func| Input::Func(f);
        let mut c = x + 3;
        for (k, (label, key)) in BUTTONS.iter().enumerate() {
            let (bx, by) = match k {
                5 => (x + w - 20, y + 16),
                6 => (x + w - 12, y + 16),
                2 => (x + 3, y + 16),
                _ => (c, if k < 2 { y + 14 } else { y + 16 }),
            };
            // (OK is the default while a field has the focus)
            let sel = at == NFIELDS + k || (k == 5 && at < NFIELDS);
            c = dlg::button(wp, g, bx, by, label, sel, f(*key)) + 2;
            if at == NFIELDS + k {
                g.cursor = Some((bx + 1, by));
            }
        }
    }
}

/// The document summary, in the look of the interface in use.
pub fn open(wp: &mut Wp) -> Box<dyn Screen> {
    if crate::dlg::on() { Box::new(Box62::new(wp)) } else { Box::new(Sum51 { form: form51() }) }
}

// ----------------------------------------------- the summary before a save

thread_local! {
    /// The summary was just shown for this save: it is not asked for twice.
    static ASKED: Cell<bool> = const { Cell::new(false) };
}

/// The summary first, the save (or the exit) when it closes.
struct ThenSave {
    inner: Box<dyn Screen>,
    then_exit: bool,
}

impl Screen for ThenSave {
    fn kind(&self) -> ScreenKind {
        self.inner.kind()
    }
    fn full_screen(&self) -> bool {
        self.inner.full_screen()
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.inner.draw(wp, g);
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.inner.mouse_select(wp, n, double)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match self.inner.input(wp, i) {
            Outcome::Keep => Outcome::Keep,
            Outcome::Push(n) => Outcome::Push(n),
            Outcome::Replace(n) => {
                self.inner = n;
                Outcome::Keep
            }
            Outcome::Close | Outcome::CloseAll => {
                ASKED.with(|a| a.set(true));
                wp.save_flow(self.then_exit);
                ASKED.with(|a| a.set(false));
                Outcome::Close
            }
        }
    }
}

/// Called first thing by `Wp::save_flow`.  With "Create Summary on
/// Exit/Save" a document that has no summary shows the summary first;
/// true: the save waits for it.
pub fn before_save(wp: &mut Wp, then_exit: bool) -> bool {
    if ASKED.with(|a| a.replace(false)) || !wp.settings.summary.on_save {
        return false;
    }
    let e = wp.ed_ref();
    if e.block_anchor.is_some() || e.is_empty() || !is_empty(&e.doc.summary) {
        return false;
    }
    let inner = open(wp);
    wp.push(Box::new(ThenSave { inner, then_exit }));
    true
}

// ================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(if c == '\n' { Input::Func(Func::Enter) } else { Input::Char(c) });
        }
    }

    fn func(wp: &mut Wp, f: Func) {
        wp.input(Input::Func(f));
    }

    /// Leave whatever the save put on the screen.
    fn close(wp: &mut Wp) {
        for _ in 0..6 {
            if wp.has_screens() {
                func(wp, Func::Cancel);
            }
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("bsw51_sum_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A letter with a subject line, the interface chosen.
    fn letter(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(boxes);
        if boxes {
            wp.settings.interface = "62".into();
        }
        wp.settings.summary = Setup::default();
        keys(&mut wp, "Dear Sir,\nRe: The broken   mill wheel\nIt has to be repaired before the autumn.");
        wp
    }

    /// The summary of the interface: Shift-F8, 3 Document, 5 Summary (6.2: 4, 4).
    fn summary(boxes: bool) -> Wp {
        let mut wp = letter(boxes);
        func(&mut wp, Func::Format);
        keys(&mut wp, if boxes { "44" } else { "35" });
        assert!(screen(&wp).contains("Document Summary"), "{}", screen(&wp));
        wp
    }

    #[test]
    fn setup_is_kept_in_the_settings() {
        let mut s = Settings::default();
        assert_eq!(s.summary, Setup::default());
        assert_eq!(s.summary.subject_text, "RE:");
        s.summary = Setup { subject_text: "Betreff:".into(), default_type: "Letter".into(), on_save: true, author: "A. Author".into(), typist: "ty".into() };
        assert_eq!(Settings::parse(&s.text()).summary, s.summary);
        // Shift-F1 in the summary of either interface: the three choices of 6.2
        for boxes in [false, true] {
            let mut wp = summary(boxes);
            func(&mut wp, Func::Setup);
            let sc = screen(&wp);
            for want in ["Document Summary Setup", "Subject Search Text", "Default Descriptive Type", "Create Summary on Exit/Save", "RE:"] {
                assert!(sc.contains(want), "{boxes}: no {want} in\n{sc}");
            }
            keys(&mut wp, "1Subject:\n2Memo\n3y");
            let st = &wp.settings.summary;
            assert_eq!((st.subject_text.as_str(), st.default_type.as_str(), st.on_save), ("Subject:", "Memo", true), "{boxes}");
        }
    }

    #[test]
    fn extract_takes_subject_abstract_author_and_type() {
        let mut d = Document::from_text(&format!("Dear Sir,\nRE:  The mill\twheel\nSecond line. {}", "word ".repeat(200)));
        let st = Setup { default_type: "Letter".into(), author: "The Author".into(), typist: "tt".into(), ..Setup::default() };
        let s = extract(&d, &st);
        assert_eq!((s.subject.as_str(), s.author.as_str(), s.typist.as_str(), s.doc_type.as_str()), ("The mill wheel", "The Author", "tt", "Letter"));
        assert!(s.comments.starts_with("Dear Sir, RE: The mill wheel Second line. word") && s.comments.chars().count() <= 400, "{}", s.comments);
        // no subject line: the subject stays; a type that is there stays; another search text
        d.summary.subject = "kept".into();
        d.summary.doc_type = "Report".into();
        let s = extract(&d, &Setup { subject_text: "Subject:".into(), ..Setup::default() });
        assert_eq!((s.subject.as_str(), s.doc_type.as_str(), s.author.as_str()), ("kept", "Report", ""));
        assert_eq!(extract(&d, &Setup { subject_text: "second".into(), ..Setup::default() }).subject, format!("line. {}", "word ".repeat(31).trim()));
        // Shift-F10 in both interfaces (5.1: Retrieve captures)
        for boxes in [false, true] {
            let mut wp = summary(boxes);
            wp.settings.summary.author = "Somebody".into();
            func(&mut wp, Func::Retrieve);
            let s = wp.ed_ref().doc.summary.clone();
            assert_eq!((s.subject.as_str(), s.author.as_str()), ("The broken mill wheel", "Somebody"), "{boxes}");
            assert!(s.comments.starts_with("Dear Sir, Re: The broken mill wheel It has"), "{}", s.comments);
            assert!(screen(&wp).contains("The broken mill wheel"), "{}", screen(&wp));
        }
    }

    #[test]
    fn the_5_1_screen_keeps_its_five_and_the_extras_can_be_hidden() {
        let mut wp = summary(false);
        let s = screen(&wp);
        for want in ["1 - Descriptive Name", "2 - Subject/Account", "3 - Author", "4 - Typist", "5 - Comments", "Y - Descriptive Type", "C - Account", "K - Keywords", "X - Extract", "P - Print", "F - Save", "U - Summary Setup", "Retrieve to capture; Del to remove summary"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // the fields; author and typist are remembered for the next summary
        keys(&mut wp, "1Mill\n3Me\n4you\nkwheel, water\nyLetter\n");
        let sm = wp.ed_ref().doc.summary.clone();
        assert_eq!((sm.descriptive_name.as_str(), sm.author.as_str(), sm.typist.as_str(), sm.keywords.as_str(), sm.doc_type.as_str()), ("Mill", "Me", "you", "wheel, water", "Letter"));
        assert_eq!((wp.settings.summary.author.as_str(), wp.settings.summary.typist.as_str()), ("Me", "you"));
        // Del removes the summary after a question
        func(&mut wp, Func::Del);
        assert!(screen(&wp).contains("Delete Document Summary?"), "{}", screen(&wp));
        keys(&mut wp, "y");
        assert!(is_empty(&wp.ed_ref().doc.summary));
        func(&mut wp, Func::Exit);
        // without the extras: what 5.1 shows, and its two keys
        crate::dlg::set_extras(false);
        let mut wp = summary(false);
        let s = screen(&wp);
        assert!(s.contains("5 - Comments") && !s.contains("Keywords") && !s.contains("Extract") && !s.contains("Setup"), "{s}");
        keys(&mut wp, "x");
        assert!(is_empty(&wp.ed_ref().doc.summary));
        // (X is no choice then: as in 5.1, measured, such a key leaves for the document)
        assert!(!wp.has_screens(), "{}", screen(&wp));
        let mut wp = summary(false);
        func(&mut wp, Func::Retrieve);
        assert_eq!(wp.ed_ref().doc.summary.subject, "The broken mill wheel");
        crate::dlg::set_extras(true);
    }

    /// The focus (forum): Tab goes through the fields and on to the
    /// buttons, Shift-Tab back; Enter presses the button with the focus.
    #[test]
    fn tab_goes_through_the_fields_to_the_buttons() {
        let mut wp = summary(true);
        let bg = |wp: &Wp, s: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let t = screen(wp);
            let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
            g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
        };
        // typing, Tab: the next field takes the next typing
        keys(&mut wp, "Mill");
        func(&mut wp, Func::Tab);
        keys(&mut wp, "Letter");
        func(&mut wp, Func::MarRel);
        let sm = wp.ed_ref().doc.summary.clone();
        assert_eq!((field(&sm, 0).as_str(), field(&sm, 1).as_str()), ("Mill", "Letter"));
        // Shift-Tab from the first field: Cancel; again: OK
        func(&mut wp, Func::MarRel);
        assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg, "{}", screen(&wp));
        func(&mut wp, Func::MarRel);
        assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
        // Left: Delete F9
        func(&mut wp, Func::Left);
        assert_eq!(bg(&wp, " Delete F9 "), crate::dlg::SEL.bg, "{}", screen(&wp));
        // typing does nothing on a button; Enter asks to delete
        keys(&mut wp, "x");
        func(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("Delete Document Summary?"), "{}", screen(&wp));
        keys(&mut wp, "n");
        // Tab Tab: Cancel, Enter puts the summary back as it was
        func(&mut wp, Func::Tab);
        func(&mut wp, Func::Tab);
        func(&mut wp, Func::Enter);
        assert!(!screen(&wp).contains("Document Summary Fields"), "{}", screen(&wp));
        assert!(is_empty(&wp.ed_ref().doc.summary));
        crate::dlg::set(false);
    }

    #[test]
    fn the_6_2_box_has_the_fields_and_buttons_and_cancel_puts_back() {
        let mut wp = summary(true);
        wp.settings.summary.default_type = "Letter".into();
        let s = screen(&wp);
        for want in ["Document Summary Fields", "Revision Date:", "Descriptive Name:", "Descriptive Type:", "Author:", "Typist:", "Subject:", "Account:", "Keywords:", "Abstract:", "Setup... Shft+F1", "Extract Shft+F10", "Print Shft+F7", "Save... F10", "Delete F9", " OK ", " Cancel "] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // typing changes the field of the bar; Enter goes on to the next
        keys(&mut wp, "Mill\n");
        func(&mut wp, Func::Down);
        keys(&mut wp, "Me\n");
        let sm = wp.ed_ref().doc.summary.clone();
        assert_eq!((sm.descriptive_name.as_str(), sm.doc_type.as_str(), sm.author.as_str()), ("Mill", "Letter", "Me"));
        // F9 deletes; Cancel puts back what was there when the box opened
        func(&mut wp, Func::EndField);
        keys(&mut wp, "y");
        assert!(is_empty(&wp.ed_ref().doc.summary));
        keys(&mut wp, "Again");
        func(&mut wp, Func::Exit);
        assert_eq!(wp.ed_ref().doc.summary.typist, "Again");
        func(&mut wp, Func::Format);
        keys(&mut wp, "44");
        keys(&mut wp, "x\n");
        func(&mut wp, Func::Cancel);
        assert_eq!(wp.ed_ref().doc.summary.typist, "Again");
        assert_eq!(wp.ed_ref().doc.summary.descriptive_name, "");
    }

    #[test]
    fn the_summary_is_printed_and_saved_as_text() {
        let s = Summary { descriptive_name: "Mill".into(), subject: "The wheel".into(), author: "Me".into(), keywords: "water".into(), comments: "word ".repeat(30), ..Summary::default() };
        let t = text(&s, "C:\\docs\\mill.wpd", "12-01-26 10:00a");
        for want in ["Document Summary\n", "File:             C:\\docs\\mill.wpd\n", "Revision Date:    12-01-26 10:00a\n", "Descriptive Name: Mill\n", "Descriptive Type: \n", "Author:           Me\n", "Subject:          The wheel\n", "Keywords:         water\n", "\nAbstract:\nword word"] {
            assert!(t.contains(want), "no {want:?} in\n{t}");
        }
        assert!(t.lines().all(|l| l.chars().count() <= 60), "{t}");
        let dir = scratch("save");
        for boxes in [false, true] {
            let mut wp = summary(boxes);
            func(&mut wp, Func::Retrieve);
            // Shift-F7: through the print path, which prints nothing in a test
            let before = crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed);
            func(&mut wp, Func::Print);
            assert!(wp.message.as_deref().is_some_and(|m| m.contains("Not printed") && m.contains("Document Summary")), "{:?}", wp.message);
            assert_eq!(crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed), before);
            // F10: to a file; a second time it can be added to the file
            let p = dir.join(format!("sum{}.txt", boxes as u8));
            for (n, more) in [(1, ""), (2, "a")] {
                func(&mut wp, Func::Save);
                assert!(screen(&wp).contains("Save summary as"), "{}", screen(&wp));
                keys(&mut wp, &format!("{}\n{more}", p.display()));
                let d = crate::fileio::load(&p).unwrap();
                let t = d.plain_text(0, d.len());
                assert_eq!(t.matches("Subject:          The broken mill wheel").count(), n, "{boxes}: {t}");
            }
            assert!(screen(&wp).contains("Document Summary"), "the summary stays open: {}", screen(&wp));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_document_without_summary_shows_it_before_the_save() {
        for boxes in [false, true] {
            // off: straight to the save
            let mut wp = letter(boxes);
            func(&mut wp, Func::Save);
            assert!(!screen(&wp).contains("Document Summary"), "{}", screen(&wp));
            close(&mut wp);
            // on: the summary first, then the save goes on
            wp.settings.summary.on_save = true;
            func(&mut wp, Func::Save);
            let s = screen(&wp);
            assert!(s.contains("Document Summary") && s.contains("Descriptive Name"), "{boxes}: {s}");
            keys(&mut wp, if boxes { "Mill\n" } else { "1Mill\n" });
            func(&mut wp, Func::Exit);
            let s = screen(&wp);
            assert!(!s.contains("Descriptive Name") && wp.has_screens(), "{boxes}: the save follows\n{s}");
            assert_eq!(wp.ed_ref().doc.summary.descriptive_name, "Mill");
            close(&mut wp);
            // it has a summary now: not asked again
            func(&mut wp, Func::Save);
            assert!(!screen(&wp).contains("Descriptive Name"), "{}", screen(&wp));
            close(&mut wp);
            // leaving the summary empty: the save still follows, and asks once
            wp.ed().doc.summary = Summary::default();
            func(&mut wp, Func::Save);
            assert!(screen(&wp).contains("Descriptive Name"));
            func(&mut wp, Func::Exit);
            assert!(!screen(&wp).contains("Descriptive Name") && wp.has_screens(), "{}", screen(&wp));
        }
    }

    #[test]
    fn type_account_and_keywords_are_kept_in_the_files() {
        let mut d = Document::from_text("x");
        d.summary = Summary { descriptive_name: "N".into(), doc_type: "Letter".into(), account: "A-17".into(), keywords: "mill, wheel".into(), ..Summary::default() };
        let get = |d: &Document| (d.summary.descriptive_name.clone(), d.summary.doc_type.clone(), d.summary.account.clone(), d.summary.keywords.clone());
        let all = ("N".to_string(), "Letter".to_string(), "A-17".to_string(), "mill, wheel".to_string());
        assert_eq!(get(&crate::stream::read(&crate::stream::write(&d)).unwrap()), all);
        assert_eq!(get(&crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap()), all);
        // (a 5.1 file: the type)
        let s5 = crate::wp5::read(&crate::wp5w::write(&d)).unwrap().summary;
        assert_eq!((s5.descriptive_name.as_str(), s5.doc_type.as_str()), ("N", "Letter"));
        // a summary of the type alone is a summary; an old line without the three reads as before
        d.summary = Summary { doc_type: "Memo".into(), ..Summary::default() };
        assert_eq!(crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap().summary.doc_type, "Memo");
        d.summary = Summary { subject: "S".into(), ..Summary::default() };
        assert!(crate::stream::write(&d).contains("#sum||S|||\n"));
    }
}
