//! The QuickFinder boxes of the 6.2 interface: the File Indexer, the
//! index definition with its options, the Operators box and the search
//! setup.  The definition and the options are generic `Form`s (in the
//! 5.1 interface the options are a full-screen menu of the same items).

use crate::dlg;
use crate::filelist::{fmt_thousands, fmt_time, normalize};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::menus::{Edit, Form, Item};
use crate::qfindex::{CONTENTS, CONTENT_NAMES, LEVELS, LEVEL_NAMES, OPERATORS};
use crate::quickfinder::{self as qf, Def};
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

// ------------------------------------------------------- a form, and then

type After = Box<dyn FnOnce(&mut Wp, bool) -> Option<Box<dyn Screen>>>;

/// A `Form` that leaves to a screen of its own: `after` gets whether
/// it was cancelled (Esc in the 6.2 box) and gives the screen that
/// follows (None: the one under it).  F7 leaves the form only.
pub struct Then {
    form: Box<Form>,
    after: Option<After>,
}

pub fn then(form: Box<Form>, after: impl FnOnce(&mut Wp, bool) -> Option<Box<dyn Screen>> + 'static) -> Box<dyn Screen> {
    Box::new(Then { form, after: Some(Box::new(after)) })
}

impl Screen for Then {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let cancel = dlg::on() && self.form.cancel.is_some() && !self.form.busy() && matches!(i, Input::Func(Func::Cancel | Func::Esc));
        match self.form.input(wp, i) {
            Outcome::Close | Outcome::CloseAll => match self.after.take().and_then(|f| f(wp, cancel)) {
                Some(s) => Outcome::Replace(s),
                None => Outcome::Close,
            },
            o => o,
        }
    }
    fn kind(&self) -> ScreenKind {
        self.form.kind()
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g)
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    #[cfg(test)]
    fn is_form(&self) -> bool {
        true
    }
}

fn item(key: char, label: &'static str, value: impl Fn(&Wp) -> Vec<String> + 'static, edit: Edit) -> Item {
    Item { key, labels: vec![label], value: Rc::new(value), edit }
}

fn yes(b: bool) -> String {
    (if b { "Yes" } else { "No" }).to_string()
}

type Shared = Rc<RefCell<Def>>;

/// Change the definition and keep it at once.
fn change(d: &Shared, f: impl FnOnce(&mut Def)) {
    let mut n = d.borrow().clone();
    f(&mut n);
    *d.borrow_mut() = qf::store_def(n);
}

// ------------------------------------------------------- the options

/// QuickFinder Index Options: Level, Exclude Files, what of a document is
/// indexed, only documents, numbers, Manual Update Only.
pub fn options(d: Shared) -> Box<Form> {
    let v = |f: fn(&Def) -> String| {
        let d = d.clone();
        move |_: &Wp| vec![f(&d.borrow())]
    };
    let (d1, d2, d3, d4, d5, d6) = (d.clone(), d.clone(), d.clone(), d.clone(), d.clone(), d.clone());
    let items = vec![
        item('1', "~Level:", v(|d| d.level.name().to_string()), Edit::Choice(LEVEL_NAMES.to_vec(), Rc::new(move |_, k| change(&d1, |d| d.level = LEVELS[k.min(5)])))),
        item('2', "Exclude ~Files:", v(|d| d.exclude.replace(';', "; ")), Edit::Fields(Rc::new(move |_, s| change(&d2, |d| d.exclude = qf::split_list(&s[0]).join(";"))))),
        item('3', "Document ~Component:", v(|d| d.content.name().to_string()), Edit::Choice(CONTENT_NAMES.to_vec(), Rc::new(move |_, k| change(&d3, |d| d.content = CONTENTS[k.min(4)])))),
        item('4', "Index ~Documents Only:", v(|d| yes(d.docs_only)), Edit::YesNo(Rc::new(move |_, y| change(&d4, |d| d.docs_only = y)))),
        item('5', "Include ~Numbers:", v(|d| yes(d.numbers)), Edit::YesNo(Rc::new(move |_, y| change(&d5, |d| d.numbers = y)))),
        item('6', "~Manual Update Only:", v(|d| yes(d.manual)), Edit::YesNo(Rc::new(move |_, y| change(&d6, |d| d.manual = y)))),
    ];
    let mut f = Form::new("QuickFinder Index Options", items);
    if dlg::on() {
        // Cancel puts back what the box changed
        let (d, old) = (d.clone(), d.borrow().clone());
        f.cancel = Some(Rc::new(move |_| {
            let keep = Def { name: d.borrow().name.clone(), paths: d.borrow().paths.clone(), subdirs: d.borrow().subdirs, file: d.borrow().file.clone(), ..old.clone() };
            *d.borrow_mut() = qf::store_def(keep);
        }));
    }
    f
}

// ---------------------------------------------------- the definition

/// Create or Edit Index Definition: the description, the index file, the
/// directories and files, subdirectories, Options.  Cancel takes a new
/// definition away again and puts an old one back as it was.
pub fn definition(def: Def, creating: bool) -> Box<dyn Screen> {
    let old = def.clone();
    let d: Shared = Rc::new(RefCell::new(def));
    let (d1, d2, d3, d4, d5) = (d.clone(), d.clone(), d.clone(), d.clone(), d.clone());
    let v = |f: fn(&Def) -> String| {
        let d = d.clone();
        move |_: &Wp| vec![f(&d.borrow())]
    };
    let items = vec![
        item(
            '1',
            "Index ~Description:",
            v(|d| d.name.clone()),
            Edit::Fields(Rc::new(move |wp, s| {
                let name = qf::clean_name(&s[0]);
                let file = d1.borrow().file.clone();
                if name.is_empty() {
                    return;
                }
                if qf::load_defs().0.iter().any(|o| o.file != file && o.name.eq_ignore_ascii_case(&name)) {
                    wp.flash("ERROR: An index with this description exists already");
                    return;
                }
                change(&d1, |d| d.name = name);
            })),
        ),
        item(
            '2',
            "Index ~Filename:",
            v(|d| format!("{}.qfx", d.file)),
            Edit::Fields(Rc::new(move |wp, s| {
                let cur = d2.borrow().clone();
                match qf::rename_file(&cur, &s[0]) {
                    Ok(n) => *d2.borrow_mut() = n,
                    Err(e) => wp.flash(&format!("ERROR: {e}")),
                }
            })),
        ),
        item(
            '3',
            "Directories and Files to ~Index:",
            v(|d| d.paths.join("; ")),
            Edit::Fields(Rc::new(move |wp, s| {
                let paths: Vec<String> = qf::split_list(&s[0]).iter().map(|p| normalize(&wp.resolve_path(p)).display().to_string()).collect();
                if !paths.is_empty() {
                    change(&d3, |d| d.paths = paths);
                }
            })),
        ),
        item('4', "Include ~Subdirectories:", v(|d| yes(d.subdirs)), Edit::YesNo(Rc::new(move |_, y| change(&d4, |d| d.subdirs = y)))),
        item('5', "~Options...", v(|d| format!("{}, {}", d.level.name(), d.content.name())), Edit::Sub(Rc::new(move |_| then(options(d5.clone()), |_, _| None)))),
    ];
    let mut f = Form::new(if creating { "Create Index Definition" } else { "Edit Index Definition" }, items);
    f.cancel = Some(Rc::new(|_| {}));
    then(f, move |_wp, cancelled| {
        if cancelled {
            let now = d.borrow().clone();
            if creating {
                qf::delete_def(&now.name);
            } else {
                let back = if now.file != old.file { qf::rename_file(&now, &old.file).unwrap_or(now) } else { now };
                qf::store_def(Def { file: back.file, ..old.clone() });
            }
        }
        None
    })
}

// ------------------------------------------------------- the indexer

/// QuickFinder File Indexer: the indexes, what to do with them, the
/// details of the highlighted one.
pub struct Indexer {
    sel: usize,
    /// Marked: (index file, true = regenerate, false = update).
    marks: Vec<(String, bool)>,
    back: Option<Box<dyn Screen>>,
    ctx: PathBuf,
    msg: String,
    /// Name Search: what was typed so far.
    ns: Option<String>,
    /// The place with the focus: the list, the choices, Generate, Close.
    focus: dlg::Focus,
}

/// Tab and Shift-Tab (the arrows too away from the list) move `focus`
/// among `n` places, the list first; Enter or Space on a place after the
/// list: Some(that place).  Moved: Some(None).
fn list_focus(focus: &mut dlg::Focus, i: &Input, n: usize) -> Option<Option<usize>> {
    if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || focus.at != 0 && dlg::focus_step(i).is_some() {
        focus.key(i, n);
        return Some(None);
    }
    if focus.at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
        return Some(Some(focus.at));
    }
    None
}

pub fn indexer(back: Option<Box<dyn Screen>>, ctx: PathBuf, msg: &str) -> Box<dyn Screen> {
    let (defs, last) = qf::load_defs();
    let sel = defs.iter().position(|d| d.name == last).unwrap_or(0);
    Box::new(Indexer { sel, marks: vec![], back, ctx, msg: msg.to_string(), ns: None, focus: dlg::Focus::new(0) })
}

const CHOICES: [(char, &str); 9] = [
    ('1', "~Create Index Definition..."),
    ('2', "~Edit..."),
    ('3', "~Generate Marked Indexes..."),
    ('4', "~Delete"),
    ('5', "~Rename..."),
    ('6', "~Location of Files..."),
    ('N', "~Name Search"),
    ('*', "(Un)mark to Regenerate"),
    ('+', "(Un)mark to Update"),
];

/// The lines that tell about an index (Index Details).
pub fn details(d: &Def) -> Vec<String> {
    let time = if d.built == 0 {
        "not generated yet".to_string()
    } else {
        let (date, time) = fmt_time(SystemTime::UNIX_EPOCH + Duration::from_secs(d.built));
        format!("{date} {time}  ({} files, {} different words)", fmt_thousands(d.files), fmt_thousands(d.words))
    };
    let p = qf::index_path(d);
    let size = std::fs::metadata(&p).map(|m| format!("  {} KB", fmt_thousands(m.len().div_ceil(1024)))).unwrap_or_default();
    // what the index file itself says (an older one has no levels)
    let made = crate::qfindex::Index::load(&p).ok().map(|ix| ix.made);
    let mut level = format!("Level: {}", d.level.name());
    match made {
        Some(None) => level.push_str(" (the index file is from an older version: whole documents until Generate)"),
        Some(Some(m)) if m != d.made() => level.push_str(" (options changed: the next Generate reads all files)"),
        _ if matches!(d.level, crate::qfindex::Level::Sentence | crate::qfindex::Level::Paragraph) => level.push_str(" (pages: hard page breaks only)"),
        _ => {}
    }
    let opts = format!(
        "{}{}; {}{}",
        d.content.name(),
        if d.manual { "; manual update only" } else { "" },
        if d.docs_only { "documents only" } else { "all files" },
        if d.numbers { "; numbers" } else { "; no numbers" }
    );
    vec![
        format!("File: {}{size}", p.display()),
        format!("Time: {time}"),
        level,
        opts,
        format!("{}{}", d.paths.join("; "), if d.subdirs { "  (with subdirectories)" } else { "" }),
        format!("Exclude: {}", d.exclude.replace(';', " ")),
    ]
}

impl Indexer {
    fn defs(&self) -> Vec<Def> {
        qf::load_defs().0
    }

    fn cur(&self) -> Option<Def> {
        self.defs().into_iter().nth(self.sel)
    }

    fn leave(&mut self) -> Outcome {
        match self.back.take() {
            Some(s) => Outcome::Replace(s),
            None => Outcome::Close,
        }
    }

    fn mark(&mut self, regen: bool) {
        let Some(d) = self.cur() else { return };
        match self.marks.iter().position(|m| m.0 == d.file) {
            Some(k) if self.marks[k].1 == regen => {
                self.marks.remove(k);
            }
            Some(k) => self.marks[k].1 = regen,
            None => self.marks.push((d.file, regen)),
        }
        self.sel = (self.sel + 1).min(self.defs().len().saturating_sub(1));
    }

    /// Generate: the marked indexes, else the highlighted one (all files
    /// when it was never generated).
    fn generate(&mut self, marked: bool) -> Outcome {
        let defs = self.defs();
        let jobs: Vec<(Def, bool)> = if marked && !self.marks.is_empty() {
            defs.iter().filter_map(|d| self.marks.iter().find(|m| m.0 == d.file).map(|m| (d.clone(), m.1 || d.built == 0))).collect()
        } else {
            match self.cur() {
                Some(d) => vec![(d.clone(), d.built == 0)],
                None => vec![],
            }
        };
        if jobs.is_empty() {
            self.msg = "There is no index yet: 1 Create Index Definition".into();
            return Outcome::Keep;
        }
        self.marks.clear();
        let (back, ctx) = (self.back.take(), self.ctx.clone());
        Outcome::Replace(qf::start_jobs(jobs, Box::new(move |m| indexer(back, ctx, &m))))
    }

    fn act(&mut self, wp: &mut Wp, key: char) -> Outcome {
        let cur = self.cur();
        match (key, cur) {
            ('1', _) => {
                let ctx = self.ctx.clone();
                Outcome::Push(Prompt::new("Index description:", "", move |wp, s| {
                    let name = qf::clean_name(&s.unwrap_or_default());
                    if name.is_empty() {
                        return None;
                    }
                    if qf::load_defs().0.iter().any(|d| d.name.eq_ignore_ascii_case(&name)) {
                        wp.flash("ERROR: An index with this description exists already");
                        return None;
                    }
                    let def = qf::store_def(Def { name, paths: vec![ctx.join("*.*").display().to_string()], subdirs: true, exclude: qf::DEFAULT_EXCLUDE.into(), ..Def::default() });
                    Some(definition(def, true))
                }))
            }
            ('6', _) => {
                self.msg = format!("Indexes are kept in {}", qf::root().join("quickfinder").display());
                Outcome::Keep
            }
            ('n', _) => {
                self.ns = Some(String::new());
                Outcome::Keep
            }
            (_, None) => {
                self.msg = "There is no index yet: 1 Create Index Definition".into();
                Outcome::Keep
            }
            ('2', Some(d)) => Outcome::Push(definition(d, false)),
            ('3', Some(_)) => self.generate(true),
            ('4', Some(d)) => Outcome::Push(YesNo::new(&format!("Delete the index {}?", d.name), false, move |_wp, y| {
                if y {
                    qf::delete_def(&d.name);
                }
                None
            })),
            ('5', Some(d)) => Outcome::Push(
                Prompt::new("Index description:", &d.name.clone(), move |wp, s| {
                    let name = qf::clean_name(&s.unwrap_or_default());
                    if name.is_empty() || name == d.name {
                        return None;
                    }
                    if qf::load_defs().0.iter().any(|o| o.file != d.file && o.name.eq_ignore_ascii_case(&name)) {
                        wp.flash("ERROR: An index with this description exists already");
                        return None;
                    }
                    qf::store_def(Def { name, ..d });
                    None
                })
                .keep_text(),
            ),
            ('*', Some(_)) => {
                self.mark(true);
                Outcome::Keep
            }
            ('+', Some(_)) => {
                self.mark(false);
                Outcome::Keep
            }
            // Enter: search this index (the search box takes it)
            ('\n', Some(d)) => {
                crate::qfsearch::use_index(&d.name);
                let _ = qf::save_defs(&self.defs(), &d.name);
                let _ = wp;
                self.leave()
            }
            _ => Outcome::Keep,
        }
    }
}

impl Screen for Indexer {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n >= self.defs().len() {
            return Outcome::Keep;
        }
        self.sel = n;
        self.focus.at = 0;
        if double { self.act(wp, '\n') } else { Outcome::Keep }
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.defs().len();
        if self.ns.is_none() {
            match list_focus(&mut self.focus, i, CHOICES.len() + 3) {
                Some(None) => return Outcome::Keep,
                Some(Some(k)) => {
                    let key = match CHOICES.get(k - 1) {
                        Some((c, _)) => Input::Char(c.to_ascii_lowercase()),
                        None if k == CHOICES.len() + 1 => Input::Char('g'),
                        None => Input::Func(Func::Exit),
                    };
                    return self.input(wp, &key);
                }
                None => {}
            }
        }
        if let Some(ns) = &mut self.ns {
            match i {
                Input::Char(c) => {
                    ns.push(*c);
                    let pref = ns.to_lowercase();
                    if let Some(k) = self.defs().iter().position(|d| d.name.to_lowercase().starts_with(&pref)) {
                        self.sel = k;
                    }
                    return Outcome::Keep;
                }
                Input::Func(Func::Backspace) => {
                    ns.pop();
                    return Outcome::Keep;
                }
                _ => {
                    self.ns = None;
                    if matches!(i, Input::Func(Func::Enter | Func::Cancel | Func::Exit | Func::Esc)) {
                        return Outcome::Keep;
                    }
                }
            }
        }
        if !matches!(i, Input::Func(Func::Home)) {
            self.msg.clear();
        }
        match i {
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + 8).min(n.saturating_sub(1)),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(8),
            Input::Func(Func::End) => self.sel = n.saturating_sub(1),
            Input::Func(Func::GoTo) => self.sel = 0,
            Input::Func(Func::Cancel | Func::Exit | Func::Esc) | Input::Char('0') => return self.leave(),
            Input::Func(Func::Enter) => return self.act(wp, '\n'),
            Input::Func(Func::SearchFwd) => return self.act(wp, 'n'),
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                // a letter of a choice chooses like its number
                let key = CHOICES.iter().find(|(_, l)| dlg::mnemonic(l) == Some(c)).map(|(k, _)| k.to_ascii_lowercase()).unwrap_or(c);
                return self.act(wp, key);
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let defs = self.defs();
        let (w, h) = (g.cols.saturating_sub(4).min(76), g.rows.saturating_sub(3).min(22));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "QuickFinder File Indexer");
        // the list of indexes, the choices beside it
        let list_h = CHOICES.len().min(h.saturating_sub(11)).max(3);
        let lw = 41.min(w.saturating_sub(34));
        dlg::inner(g, x + 2, y + 2, lw, list_h + 2, "Index Description");
        let vis = list_h;
        let top = self.sel.saturating_sub(vis - 1);
        if defs.is_empty() {
            g.text(x + 4, y + 3, "(none yet: 1 Create)", dlg::BOX);
        }
        for r in 0..vis {
            let k = top + r;
            let Some(d) = defs.get(k) else { break };
            let mark = match self.marks.iter().find(|m| m.0 == d.file) {
                Some((_, true)) => '*',
                Some(_) => '+',
                None => ' ',
            };
            let line: String = format!("{mark}{}", d.name).chars().take(lw - 3).collect();
            g.text(x + 3, y + 3 + r, &format!("{line:<0$}", lw - 2), if k == self.sel { dlg::SEL } else { dlg::BOX });
            wp.hit(y + 3 + r, x + 3, x + lw, HitAction::Select(k));
        }
        let cx = x + 4 + lw;
        let f = self.focus;
        for (k, (key, label)) in CHOICES.iter().enumerate() {
            if key.is_alphanumeric() {
                dlg::choice_focus(wp, g, cx, y + 3 + k, *key, label, k == 1, f.is(k + 1));
            } else {
                // (6.2: `* (Un)mark to Regenerate`, no dot after the sign)
                let c = g.text(cx, y + 3 + k, &format!("{key} "), dlg::MN);
                let e = dlg::label(g, c, y + 3 + k, label, f.is(k + 1));
                wp.hit(y + 3 + k, cx, e, HitAction::Input(Input::Char(*key)));
            }
        }
        // Index Details
        let dy = y + 4 + list_h;
        let dh = h.saturating_sub(dy - y + 2).max(3);
        dlg::inner(g, x + 2, dy, w - 4, dh, "Index Details");
        if let Some(d) = defs.get(self.sel) {
            for (k, l) in details(d).iter().enumerate().take(dh - 2) {
                g.text(x + 4, dy + 1 + k, &l.chars().take(w - 8).collect::<String>(), dlg::BOX);
            }
        }
        let by = y + h - 2;
        if let Some(ns) = &self.ns {
            let c = g.text(x + 3, by, &format!("Name Search: {ns}"), dlg::BOX);
            g.cursor = Some((c, by));
        } else {
            g.text(x + 3, by, &self.msg.chars().take(w.saturating_sub(26)).collect::<String>(), dlg::BOX);
            g.cursor = Some((x + 3, y + 3 + self.sel.saturating_sub(top)));
        }
        let genb = CHOICES.len() + 1;
        dlg::button(wp, g, x + w - 21, by, "Generate", f.is(genb), Input::Char('g'));
        dlg::button(wp, g, x + w - 10, by, "Close", f.is(genb + 1), Input::Func(Func::Exit));
        if (1..genb).contains(&f.at) {
            g.cursor = Some((cx + 3, y + 2 + f.at));
        } else if f.at == genb {
            g.cursor = Some((x + w - 20, by));
        } else if f.at > genb {
            g.cursor = Some((x + w - 9, by));
        }
    }
}

// ------------------------------------------------------- the operators

/// QuickFinder Operators: four lists, the syntax of the operator
/// highlighted, Insert puts it into Search For.
type Insert = Rc<dyn Fn(&str) -> Option<Box<dyn Screen>>>;

pub struct Operators {
    list: usize,
    sel: usize,
    /// Puts the syntax in, and gives the screen that follows.
    insert: Insert,
    /// The place with the focus: the list, the four kinds, Insert, Cancel.
    focus: dlg::Focus,
}

pub fn operators(insert: impl Fn(&str) -> Option<Box<dyn Screen>> + 'static) -> Box<dyn Screen> {
    Box::new(Operators { list: 0, sel: 0, insert: Rc::new(insert), focus: dlg::Focus::new(0) })
}

impl Screen for Operators {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n < OPERATORS[self.list].1.len() {
            self.sel = n;
            self.focus.at = 0;
            if double {
                return self.input(wp, &Input::Char('i'));
            }
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match list_focus(&mut self.focus, i, OPERATORS.len() + 3) {
            Some(None) => return Outcome::Keep,
            Some(Some(k)) => {
                let key = match k {
                    k if k <= OPERATORS.len() => Input::Char(char::from(b'0' + k as u8)),
                    k if k == OPERATORS.len() + 1 => Input::Char('i'),
                    _ => Input::Func(Func::Cancel),
                };
                return self.input(wp, &key);
            }
            None => {}
        }
        let n = OPERATORS[self.list].1.len();
        match i {
            Input::Func(Func::Down) => self.sel = (self.sel + 1) % n,
            Input::Func(Func::Up) => self.sel = (self.sel + n - 1) % n,
            Input::Func(Func::GoTo) => self.sel = 0,
            Input::Func(Func::End) => self.sel = n - 1,
            Input::Char(c @ '1'..='4') => {
                self.list = (*c as usize) - ('1' as usize);
                self.sel = 0;
            }
            Input::Func(Func::Enter | Func::Exit) | Input::Char('i' | 'I') => {
                return match (self.insert)(OPERATORS[self.list].1[self.sel].1) {
                    Some(s) => Outcome::Replace(s),
                    None => Outcome::Close,
                };
            }
            Input::Func(Func::Cancel | Func::Esc) | Input::Char('c' | 'C') => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (name, ops) = OPERATORS[self.list];
        let rows = OPERATORS.iter().map(|o| o.1.len()).max().unwrap_or(0).min(g.rows.saturating_sub(10));
        let (w, h) = (58.min(g.cols), rows + 9);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "QuickFinder Operators");
        dlg::inner(g, x + 2, y + 2, 29, rows + 2, name);
        let top = self.sel.saturating_sub(rows.saturating_sub(1));
        for (r, (label, _)) in ops.iter().enumerate().skip(top).take(rows) {
            let row = y + 3 + r - top;
            g.text(x + 3, row, &format!(" {label:<26}"), if r == self.sel { dlg::SEL } else { dlg::BOX });
            wp.hit(row, x + 3, x + 30, HitAction::Select(r));
        }
        let f = self.focus;
        for (k, (cat, _)) in OPERATORS.iter().enumerate() {
            dlg::choice_focus(wp, g, x + 33, y + 3 + 2 * k, char::from(b'1' + k as u8), cat, false, f.is(k + 1));
        }
        let sy = y + rows + 4;
        dlg::inner(g, x + 2, sy, 29, 3, "Syntax");
        g.text(x + 4, sy + 1, ops[self.sel].1, dlg::BOX);
        // (Insert is what Enter does in the list)
        let ins = OPERATORS.len() + 1;
        dlg::button(wp, g, x + 34, sy + 1, "~Insert", f.is(0) || f.is(ins), Input::Char('i'));
        dlg::button(wp, g, x + 45, sy + 1, "~Cancel", f.is(ins + 1), Input::Func(Func::Cancel));
        g.cursor = Some(match f.at {
            0 => (x + 4, y + 3 + self.sel - top),
            k if k < ins => (x + 36, y + 1 + 2 * k),
            k if k == ins => (x + 35, sy + 1),
            _ => (x + 46, sy + 1),
        });
    }
}

// ------------------------------------------------------- the setup

/// QuickFinder Search Setup: what 6.2 has; the choices this program has
/// no use for are dim.
pub fn setup() -> Box<dyn Screen> {
    use crate::qfsearch::{change_spec, spec};
    let items = vec![
        item('1', "~Previous Results Levels:", |_| vec!["1".into()], Edit::None),
        item('2', "~Documents Only:", |_| vec![yes(spec().docs_only)], Edit::YesNo(Rc::new(|_, y| change_spec(|s| s.docs_only = y)))),
        item('3', "Document ~Summary:", |_| vec!["No".into()], Edit::None),
        item('4', "D~efault Document Summary:", |_| vec!["No".into()], Edit::None),
        item('5', "~Add Matching Files to Search Results:", |_| vec![yes(spec().add)], Edit::YesNo(Rc::new(|_, y| change_spec(|s| s.add = y)))),
    ];
    then(Form::new("QuickFinder Search Setup", items), |_, _| None)
}

// ================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Document;
    use crate::qfindex::{Content, Level};
    use std::path::Path;

    fn scratch(name: &str) -> PathBuf {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let dir = std::env::temp_dir().join(format!("bsw51-qfbox-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("docs/sub")).unwrap();
        qf::set_test_root(dir.join("cfg"));
        dir
    }

    fn write(p: &Path, text: &str) {
        crate::fileio::save(p, &Document::from_text(text)).unwrap();
    }

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(if c == '\n' { Input::Func(Func::Enter) } else { Input::Char(c) });
            crate::pump(wp);
        }
    }

    fn func(wp: &mut Wp, f: Func) {
        wp.input(Input::Func(f));
        crate::pump(wp);
    }

    fn def(name: &str) -> Def {
        qf::load_defs().0.into_iter().find(|d| d.name == name).unwrap()
    }

    #[test]
    fn the_file_indexer_creates_edits_and_generates() {
        let dir = scratch("indexer");
        let docs = dir.join("docs");
        write(&docs.join("alps.txt"), "The mountain bike tour. It crosses the Alps.");
        write(&docs.join("sub/city.txt"), "A bike in the city: the mountain is far.");
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.cwd = docs.clone();
        wp.push(qf::indexer(None, docs.clone()));
        let s = screen(&wp);
        for want in ["QuickFinder File Indexer", "Index Description", "1. Create Index Definition...", "Edit...", "3. Generate Marked Indexes...", "4. Delete", "5. Rename...", "6. Location of Files...", "N. Name Search", "* (Un)mark to Regenerate", "+ (Un)mark to Update", "Index Details", "Generate", "Close"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // 1 Create: the description, then the definition box
        keys(&mut wp, "1Trips\n");
        let s = screen(&wp);
        for want in ["Create Index Definition", "Index Description:", "Trips", "Index Filename:", "trips.qfx", "Directories and Files to Index:", "*.*", "Include Subdirectories:", "Yes", "Options...", "Sentence, Entire Document: Summary Fi"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // Options: the level, Manual Update Only
        keys(&mut wp, "5");
        let s = screen(&wp);
        for want in ["QuickFinder Index Options", "Level:", "Sentence", "Exclude Files:", "*.exe", "Document Component:", "Index Documents Only:", "Include Numbers:", "Manual Update Only:"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "13");
        assert!(screen(&wp).contains("Paragraph"), "{}", screen(&wp));
        keys(&mut wp, "6y");
        assert_eq!((def("Trips").level, def("Trips").manual), (Level::Paragraph, true));
        // F7 leaves the options only, then the definition
        func(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("Create Index Definition"), "{}", screen(&wp));
        func(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("QuickFinder File Indexer") && s.contains("Trips") && s.contains("Level: Paragraph") && s.contains("manual update only") && s.contains("not generated yet"), "{s}");
        // 3 Generate Marked Indexes (none marked: the highlighted one)
        keys(&mut wp, "3");
        let s = screen(&wp);
        assert!(s.contains("Index Trips: 2 files") && s.contains("2 read"), "{s}");
        assert!(def("Trips").built > 0);
        // a new definition cancelled is gone again
        keys(&mut wp, "1Gone\n");
        assert!(qf::load_defs().0.iter().any(|d| d.name == "Gone"));
        func(&mut wp, Func::Cancel);
        assert!(!qf::load_defs().0.iter().any(|d| d.name == "Gone"), "{}", screen(&wp));
        // Edit, Cancel: the old definition comes back
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("Edit Index Definition"), "{}", screen(&wp));
        keys(&mut wp, "4n");
        assert!(!def("Trips").subdirs);
        func(&mut wp, Func::Cancel);
        assert!(def("Trips").subdirs, "{}", screen(&wp));
        // the options changed since the last generation: the details say so
        keys(&mut wp, "25");
        keys(&mut wp, "33");
        func(&mut wp, Func::Exit);
        func(&mut wp, Func::Exit);
        assert_eq!(def("Trips").content, Content::Text);
        assert!(screen(&wp).contains("options changed"), "{}", screen(&wp));
        // + marks for Update, * for Regenerate; Generate does the marked one
        keys(&mut wp, "+");
        assert!(screen(&wp).contains("+Trips"), "{}", screen(&wp));
        keys(&mut wp, "*");
        assert!(screen(&wp).contains("*Trips"), "{}", screen(&wp));
        keys(&mut wp, "g");
        assert!(screen(&wp).contains("Index Trips: 2 files") && screen(&wp).contains("2 read"), "{}", screen(&wp));
        // 5 Rename keeps the index file
        keys(&mut wp, "5");
        for _ in 0..5 {
            func(&mut wp, Func::Backspace);
        }
        keys(&mut wp, "Mountains\n");
        assert_eq!(def("Mountains").file, "trips");
        // 6 says where the indexes are; Enter chooses the index for the search
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("Indexes are kept in"), "{}", screen(&wp));
        func(&mut wp, Func::Enter);
        assert!(!wp.has_screens());
        assert_eq!((crate::qfsearch::spec().scope, crate::qfsearch::spec().place), (crate::qfsearch::In::Index, "Mountains".to_string()));
        // 4 Delete
        wp.push(qf::indexer(None, docs.clone()));
        keys(&mut wp, "4y");
        assert!(qf::load_defs().0.is_empty());
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_index_options_in_the_5_1_interface() {
        let dir = scratch("opts51");
        let docs = dir.join("docs");
        write(&docs.join("a.txt"), "One sentence here. Another one there.");
        qf::store_def(Def { name: "Notes".into(), paths: vec![docs.display().to_string()], exclude: qf::DEFAULT_EXCLUDE.into(), ..Def::default() });
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        wp.cwd = docs.clone();
        wp.push(qf::indexer(None, docs.clone()));
        // 3 Edit: the menu line has Options; the same items as the box
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("Options"), "{}", screen(&wp));
        keys(&mut wp, "o");
        let s = screen(&wp);
        assert!(s.contains("QuickFinder Index Options") && s.contains("Level") && s.contains("Manual Update Only"), "{s}");
        keys(&mut wp, "1l");
        assert_eq!(def("Notes").level, Level::Line);
        // F7: back to the menu line of the index
        func(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("Index Notes:"), "{}", screen(&wp));
        func(&mut wp, Func::Cancel);
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("Index Notes: 1 files"), "{}", screen(&wp));
        // a line search works now; a search of an index of Document level can't
        let q = qf::parse_query("/Sentence sentence another").unwrap();
        assert!(qf::search_def(&def("Notes"), &q).unwrap().is_empty());
        let q = qf::parse_query("/Line another there").unwrap();
        assert_eq!(qf::search_def(&def("Notes"), &q).unwrap().len(), 1);
        qf::store_def(Def { level: Level::Document, ..def("Notes") });
        keys(&mut wp, "4");
        assert!(qf::search_def(&def("Notes"), &q).unwrap_err().contains("/Line"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
