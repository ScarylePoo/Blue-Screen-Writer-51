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
    fn pastes(&self) -> bool {
        self.form.pastes()
    }
    fn takes_file(&self) -> bool {
        self.form.takes_file()
    }
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        self.form.take_file(wp, path, select)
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

/// A text typed at the bottom line, then `f` with it (None: Cancel).
fn ask(label: &str, initial: &str, f: impl FnOnce(&mut Wp, String) + 'static) -> Box<dyn Screen> {
    Prompt::new(label, initial, move |wp, s| {
        if let Some(s) = s {
            f(wp, s);
        }
        None
    })
    .keep_text()
}

/// Add or Edit QuickFinder Index Directory Pattern: a folder or pattern,
/// and whether the folders below it count (` /s` in the list).
fn pattern_box(wp: &mut Wp, d: &Shared, at: Option<usize>) -> Box<dyn Screen> {
    let (pat, sub) = match at.and_then(|k| d.borrow().paths.get(k).cloned()) {
        Some(p) => {
            let (a, s) = qf::path_sub(&p);
            (a.to_string(), s)
        }
        None => (String::new(), false),
    };
    let st = Rc::new(RefCell::new((pat, sub)));
    let (s1, s2, s3) = (st.clone(), st.clone(), st.clone());
    let items = vec![
        item('1', "Filename ~Pattern:", move |_| vec![s1.borrow().0.clone()], Edit::Fields(Rc::new(move |_, v| s2.borrow_mut().0 = v[0].trim().to_string()))),
        item('2', "Include ~Subdirectories:", {
            let s = st.clone();
            move |_| vec![yes(s.borrow().1)]
        }, Edit::YesNo(Rc::new(move |_, y| s3.borrow_mut().1 = y))),
    ];
    let mut f = Form::new(if at.is_some() { "Edit QuickFinder Index Directory Pattern" } else { "Add QuickFinder Index Directory Pattern" }, items);
    f.cancel = Some(Rc::new(|_| {}));
    // (6.2: the box opens with the pattern being typed)
    if at.is_none() {
        let _ = f.input(wp, &Input::Char('1'));
    }
    let d = d.clone();
    then(f, move |wp, cancelled| {
        let (p, sub) = st.borrow().clone();
        if cancelled || p.is_empty() {
            return None;
        }
        let full = qf::full_path(wp, &format!("{p}{}", if sub { " /s" } else { "" }));
        let mut n = d.borrow_mut();
        match at {
            Some(k) if k < n.paths.len() => n.paths[k] = full,
            _ => n.paths.push(full),
        }
        n.paths.sort_by_key(|p| p.to_lowercase());
        n.paths.dedup();
        None
    })
}

/// Create or Edit Index Definition (6.2 interface): 1 Index Description,
/// 2 Index Filename, 3 the list of the directories and files with Add,
/// Delete, Edit and Name Search, 4 Options.  Nothing is kept until OK.
pub struct DefBox {
    d: Shared,
    /// The definition as it was (None: a new one).
    old: Option<Def>,
    sel: usize,
    /// The place with the focus: Description, Filename, the list,
    /// Options, OK, Cancel.
    focus: dlg::Focus,
    msg: String,
    ns: Option<String>,
}

const DB_LIST: usize = 2;
const DB_OK: usize = 4;

/// The box for a new definition (the description and the file name are
/// asked for first, as 6.2 has them typed in the box) or an old one.
pub fn definition_box(wp: &mut Wp, old: Option<Def>) -> Outcome {
    let creating = old.is_none();
    let d: Shared = Rc::new(RefCell::new(old.clone().unwrap_or_else(|| Def::new_62(String::new()))));
    let b = Box::new(DefBox { d: d.clone(), old, sel: 0, focus: dlg::Focus::new(if creating { DB_LIST } else { DB_OK }), msg: String::new(), ns: None });
    if !creating {
        return Outcome::Push(b);
    }
    // (screens pushed here stay above the one that pushes them)
    wp.push(b);
    wp.push(description_prompt(d, true));
    Outcome::Keep
}

/// Index Description typed; a new index then gets its file name suggested.
fn description_prompt(d: Shared, creating: bool) -> Box<dyn Screen> {
    let now = d.borrow().name.clone();
    Prompt::new("Index Description:", &now, move |wp, s| {
        let name = qf::clean_name(&s?);
        if name.is_empty() {
            return None;
        }
        let (file, shared) = (d.borrow().file.clone(), d.borrow().shared);
        if qf::load_defs_of(shared).0.iter().any(|o| o.file != file && o.name.eq_ignore_ascii_case(&name)) {
            wp.flash("ERROR: An index with this description exists already");
            return None;
        }
        d.borrow_mut().name = name.clone();
        if !creating {
            return None;
        }
        let suggest = qf::suggest_file(&name, shared);
        d.borrow_mut().file = suggest.clone();
        Some(filename_prompt(d, &suggest))
    })
    .keep_text()
}

fn filename_prompt(d: Shared, now: &str) -> Box<dyn Screen> {
    ask("Index Filename:", now, move |wp, s| {
        let f = qf::clean_file(&s);
        let shared = d.borrow().shared;
        let mine = d.borrow().file.clone();
        if f.is_empty() || f == mine {
            return;
        }
        if qf::load_defs_of(shared).0.iter().any(|o| o.file.eq_ignore_ascii_case(&f) && o.name != d.borrow().name) {
            wp.flash(&format!("ERROR: The index file {f} belongs to another index"));
            return;
        }
        d.borrow_mut().file = f;
    })
}

/// A path too long for its place: its end, where the name is.
fn tail(s: &str, room: usize) -> String {
    let n = s.chars().count();
    if n <= room || room == 0 { s.to_string() } else { format!("…{}", s.chars().skip(n + 1 - room).collect::<String>()) }
}

impl DefBox {
    fn n(&self) -> usize {
        self.d.borrow().paths.len()
    }

    fn ok(&mut self) -> Outcome {
        let d = self.d.borrow().clone();
        if d.name.is_empty() {
            self.msg = "ERROR: Type the index description (1)".into();
            return Outcome::Keep;
        }
        if d.paths.is_empty() {
            self.msg = "ERROR: Add the directories and files to index (3, then 1 Add)".into();
            self.focus.at = DB_LIST;
            return Outcome::Keep;
        }
        let others = qf::load_defs_of(d.shared).0;
        let old_file = self.old.as_ref().map(|o| o.file.clone());
        if others.iter().any(|o| Some(&o.file) != old_file.as_ref() && o.name.eq_ignore_ascii_case(&d.name)) {
            self.msg = "ERROR: An index with this description exists already".into();
            return Outcome::Keep;
        }
        match &self.old {
            None => {
                if others.iter().any(|o| o.file.eq_ignore_ascii_case(&d.file)) {
                    self.msg = format!("ERROR: The index file {} belongs to another index", d.file);
                    return Outcome::Keep;
                }
                qf::store_def(d);
            }
            Some(old) => {
                let mut n = d;
                if n.file != old.file {
                    match qf::rename_file(old, &n.file) {
                        Ok(r) => n.file = r.file,
                        Err(e) => {
                            self.msg = format!("ERROR: {e}");
                            return Outcome::Keep;
                        }
                    }
                }
                qf::store_def(n);
            }
        }
        Outcome::Close
    }

    /// A key while the list has the focus (Add, Delete, Edit, Name Search).
    fn list_key(&mut self, wp: &mut Wp, c: char) -> Option<Outcome> {
        let n = self.n();
        match c {
            '1' | 'a' => Some(Outcome::Push(pattern_box(wp, &self.d, None))),
            '2' | 'd' if n > 0 => {
                self.d.borrow_mut().paths.remove(self.sel.min(n - 1));
                self.sel = self.sel.min(n.saturating_sub(2));
                Some(Outcome::Keep)
            }
            '3' | 'e' if n > 0 => Some(Outcome::Push(pattern_box(wp, &self.d, Some(self.sel.min(n - 1))))),
            'n' => {
                self.ns = Some(String::new());
                Some(Outcome::Keep)
            }
            _ => None,
        }
    }
}

impl Screen for DefBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if n < self.n() {
            self.sel = n;
            self.focus.at = DB_LIST;
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.msg.clear();
        if let Some(ns) = &mut self.ns {
            match i {
                Input::Char(c) => {
                    ns.push(*c);
                    let pref = ns.to_lowercase();
                    if let Some(k) = self.d.borrow().paths.iter().position(|p| p.to_lowercase().starts_with(&pref) || p.to_lowercase().rsplit(['\\', '/']).next().is_some_and(|f| f.starts_with(&pref))) {
                        self.sel = k;
                    }
                    return Outcome::Keep;
                }
                Input::Func(Func::Backspace) => {
                    ns.pop();
                    return Outcome::Keep;
                }
                _ => self.ns = None,
            }
        }
        let n = self.n();
        let in_list = self.focus.is(DB_LIST);
        // the arrows move in the list while it has the focus
        if in_list {
            match i {
                Input::Func(Func::Down) => {
                    self.sel = (self.sel + 1).min(n.saturating_sub(1));
                    return Outcome::Keep;
                }
                Input::Func(Func::Up) => {
                    self.sel = self.sel.saturating_sub(1);
                    return Outcome::Keep;
                }
                Input::Func(Func::Del) => return self.list_key(wp, '2').unwrap_or(Outcome::Keep),
                // (6.2: Esc takes the focus out of the list first)
                Input::Func(Func::Cancel | Func::Esc) => {
                    self.focus.at = DB_OK;
                    return Outcome::Keep;
                }
                Input::Func(Func::Enter) => return self.list_key(wp, if n == 0 { '1' } else { '3' }).unwrap_or(Outcome::Keep),
                Input::Char(c) => {
                    if let Some(o) = self.list_key(wp, c.to_ascii_lowercase()) {
                        return o;
                    }
                }
                _ => {}
            }
        }
        if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || !in_list && dlg::focus_step(i).is_some() {
            self.focus.key(i, 6);
            return Outcome::Keep;
        }
        let key = match i {
            Input::Func(Func::Enter) | Input::Char(' ') => match self.focus.at {
                0 => '1',
                1 => '2',
                3 => '4',
                5 => return Outcome::Close,
                _ => return self.ok(),
            },
            Input::Func(Func::Exit) => return self.ok(),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Char(c) => c.to_ascii_lowercase(),
            _ => return Outcome::Keep,
        };
        match key {
            '1' | 'd' => {
                self.focus.at = 0;
                Outcome::Push(description_prompt(self.d.clone(), self.old.is_none() && self.d.borrow().name.is_empty()))
            }
            '2' | 'f' => {
                self.focus.at = 1;
                let now = self.d.borrow().file.clone();
                Outcome::Push(filename_prompt(self.d.clone(), &now))
            }
            '3' | 'i' => {
                self.focus.at = DB_LIST;
                Outcome::Keep
            }
            '4' | 'o' => {
                self.focus.at = 3;
                Outcome::Push(Box::new(OptBox { d: self.d.clone(), old: self.d.borrow().clone(), focus: dlg::Focus::new(OB_OK), popup: None }))
            }
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let d = self.d.borrow();
        let (w, h) = (g.cols.saturating_sub(6).min(74), g.rows.saturating_sub(3).min(22));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, if self.old.is_some() { "Edit Index Definition" } else { "Create Index Definition" });
        let f = self.focus;
        let in_list = f.is(DB_LIST);
        // (6.2: the numbers of the box while the list has not the focus,
        // those of the list while it has)
        let num = |g: &mut Grid, c: usize, r: usize, k: char| {
            if !in_list {
                g.text(c, r, &format!("{k}."), dlg::MN);
            }
        };
        let key = |c: char| HitAction::Input(Input::Char(c));
        num(g, x + 3, y + 2, '1');
        let c = dlg::label(g, x + 6, y + 2, "Index ~Description:", f.is(0));
        g.text(c + 2, y + 2, &d.name.chars().take((x + w).saturating_sub(c + 5)).collect::<String>(), dlg::BOX);
        wp.hit(y + 2, x + 1, x + w - 1, key('1'));
        num(g, x + 3, y + 4, '2');
        let c = dlg::label(g, x + 6, y + 4, "Index ~Filename:", f.is(1));
        let file = if d.file.is_empty() { String::new() } else { qf::index_path(&d).display().to_string() };
        g.text(c + 2, y + 4, &tail(&file, (x + w).saturating_sub(c + 5)), dlg::BOX);
        wp.hit(y + 4, x + 1, x + w - 1, key('2'));
        // the directories and files, the choices of the list beside them
        let lw = w.saturating_sub(22).min(54);
        let lh = h.saturating_sub(14).clamp(3, 7);
        let ly = y + 6;
        dlg::inner(g, x + 2, ly, lw, lh + 2, "");
        // (6.2: `┌─3. Directories…`, `┌────Directories…` while the list has the focus)
        let c = if in_list { x + 7 } else { g.text(x + 4, ly, "3. ", dlg::MN) };
        dlg::label(g, c, ly, "Directories and Files to ~Index", false);
        wp.hit(ly, x + 3, x + lw, key('3'));
        let top = self.sel.saturating_sub(lh.saturating_sub(1));
        for (r, p) in d.paths.iter().enumerate().skip(top).take(lh) {
            let row = ly + 1 + r - top;
            let st = if r == self.sel && in_list { dlg::SEL } else { dlg::BOX };
            let line = format!(" {}", tail(p, lw.saturating_sub(3)));
            g.text(x + 3, row, &format!("{line:<0$}", lw.saturating_sub(2)), st);
            wp.hit(row, x + 3, x + lw, HitAction::Select(r));
        }
        let cx = x + 4 + lw;
        for (k, (n, label)) in [('1', "~Add..."), ('2', "~Delete"), ('3', "~Edit..."), ('N', "~Name Search")].into_iter().enumerate() {
            let row = ly + 1 + k;
            if in_list {
                dlg::choice_focus(wp, g, cx, row, n, label, k == 0, false);
            } else {
                g.text_mn(cx + 3, row, label, dlg::BOX, dlg::MN);
            }
        }
        let oy = ly + lh + 3;
        num(g, x + 3, oy, '4');
        dlg::label(g, x + 6, oy, "~Options...", f.is(3));
        g.text(x + 20, oy, &format!("{}, {}", d.level.name(), d.content.name()).chars().take(w.saturating_sub(24)).collect::<String>(), dlg::BOX);
        wp.hit(oy, x + 1, x + w - 1, key('4'));
        let by = y + h - 2;
        let msg = match &self.ns {
            Some(ns) => format!("Name Search: {ns}"),
            None => self.msg.clone(),
        };
        g.text(x + 3, by, &msg.chars().take(w.saturating_sub(24)).collect::<String>(), dlg::BOX);
        dlg::ok_cancel(wp, g, x, w, by, f.is(DB_OK), f.is(5), Input::Func(Func::Exit));
        g.cursor = Some(match f.at {
            0 => (x + 6, y + 2),
            1 => (x + 6, y + 4),
            DB_LIST if d.paths.is_empty() => (cx + 3, ly + 1),
            DB_LIST => (x + 4, ly + 1 + self.sel.saturating_sub(top)),
            3 => (x + 6, oy),
            DB_OK => (x + w - 18, by),
            _ => (x + w - 10, by),
        });
    }
}

// ------------------------------------------------- the options (6.2 box)

/// QuickFinder Index Options as 6.2 lays them out: 1 Level (a pop-up
/// list), 2 Exclude Files, 3 to 7 what of a document is indexed (radio
/// buttons in a frame), 8 to M check boxes; OK keeps, Cancel puts back.
pub struct OptBox {
    d: Shared,
    old: Def,
    /// Level, Exclude Files, the five parts, the three check boxes, OK, Cancel.
    focus: dlg::Focus,
    /// The list of the levels open, with the bar on this one.
    popup: Option<usize>,
}

const OB_OK: usize = 10;
const OB_KEYS: [char; 10] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', 'M'];
const OB_CHECKS: [&str; 3] = ["Index Documents Only", "Include ~Numbers", "~Manual Update Only"];
const OB_PARTS: [&str; 5] = ["~Entire Document", "Entire ~Document: Summary Fields", "~Text Only", "~Summary Fields Only", "Filename ~Only"];

impl OptBox {
    fn press(&mut self, k: usize) -> Outcome {
        self.focus.at = k;
        match k {
            0 => self.popup = Some(self.d.borrow().level as usize),
            1 => {
                let d = self.d.clone();
                let now = self.d.borrow().exclude.replace(';', "; ");
                return Outcome::Push(ask("Exclude Files:", &now, move |_, s| d.borrow_mut().exclude = qf::split_list(&s).join(";")));
            }
            2..=6 => self.d.borrow_mut().content = CONTENTS[k - 2],
            7 => {
                let v = !self.d.borrow().docs_only;
                self.d.borrow_mut().docs_only = v;
            }
            8 => {
                let v = !self.d.borrow().numbers;
                self.d.borrow_mut().numbers = v;
            }
            9 => {
                let v = !self.d.borrow().manual;
                self.d.borrow_mut().manual = v;
            }
            OB_OK => return Outcome::Close,
            _ => {
                *self.d.borrow_mut() = self.old.clone();
                return Outcome::Close;
            }
        }
        Outcome::Keep
    }
}

impl Screen for OptBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if self.popup.is_some() && n < LEVELS.len() {
            self.d.borrow_mut().level = LEVELS[n];
            self.popup = None;
        }
        Outcome::Keep
    }

    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(p) = self.popup {
            match i {
                Input::Func(Func::Down) => self.popup = Some((p + 1) % LEVELS.len()),
                Input::Func(Func::Up) => self.popup = Some((p + LEVELS.len() - 1) % LEVELS.len()),
                Input::Func(Func::Enter | Func::Exit) | Input::Char(' ') => {
                    self.d.borrow_mut().level = LEVELS[p];
                    self.popup = None;
                }
                Input::Func(Func::Cancel | Func::Esc) => self.popup = None,
                Input::Char(c) => {
                    let c = c.to_ascii_lowercase();
                    let k = c.to_digit(10).map(|n| n as usize).filter(|n| (1..=LEVELS.len()).contains(n)).map(|n| n - 1).or_else(|| LEVEL_NAMES.iter().position(|l| l.to_ascii_lowercase().starts_with(c)));
                    if let Some(k) = k {
                        self.d.borrow_mut().level = LEVELS[k];
                        self.popup = None;
                    }
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        if self.focus.key(i, OB_OK + 2) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => self.press(self.focus.at),
            Input::Func(Func::Exit) => Outcome::Close,
            Input::Func(Func::Cancel | Func::Esc) => self.press(OB_OK + 1),
            Input::Char(c) => {
                let c = c.to_ascii_uppercase();
                if let Some(k) = OB_KEYS.iter().position(|&k| k == c) {
                    return self.press(k);
                }
                let l = c.to_ascii_lowercase();
                let labels: Vec<&str> = ["~Level", "Exclude ~Files:"].into_iter().chain(OB_PARTS).chain(OB_CHECKS).collect();
                match labels.iter().position(|s| dlg::mnemonic(s) == Some(l)) {
                    Some(k) => self.press(k),
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let d = self.d.borrow();
        let (w, h) = (63.min(g.cols), 21.min(g.rows.saturating_sub(1)));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "QuickFinder Index Options");
        let f = self.focus;
        let key = |c: char| HitAction::Input(Input::Char(c));
        let mut at = None;
        let mut row = |g: &mut Grid, k: usize, c: usize, r: usize| {
            g.text(c, r, &format!("{}. ", OB_KEYS[k]), dlg::MN);
            wp.hit(r, c, x + w - 2, key(OB_KEYS[k]));
            if f.is(k) {
                at = Some((c + 3, r));
            }
            c + 3
        };
        let c = row(g, 0, x + 4, y + 2);
        let e = dlg::label(g, c, y + 2, "~Level", f.is(0));
        g.text(e.max(c + 16), y + 2, &format!("[{:<10}↕]", d.level.name()), dlg::BOX);
        let c = row(g, 1, x + 4, y + 4);
        let e = dlg::label(g, c, y + 4, "Exclude ~Files:", f.is(1));
        g.text(e + 2, y + 4, &d.exclude.replace(';', "; ").chars().take((x + w).saturating_sub(e + 5)).collect::<String>(), dlg::BOX);
        dlg::group(g, x + 2, y + 6, 42, 7, "");
        for (k, l) in OB_PARTS.iter().enumerate() {
            let r = y + 7 + k;
            let c = row(g, k + 2, x + 4, r);
            let c = g.text(c, r, if d.content == CONTENTS[k] { "(■) " } else { "( ) " }, dlg::BOX);
            dlg::label(g, c, r, l, f.is(k + 2));
        }
        for (k, (l, on)) in OB_CHECKS.iter().zip([d.docs_only, d.numbers, d.manual]).enumerate() {
            let r = y + 14 + k;
            let c = row(g, k + 7, x + 4, r);
            let c = g.text(c, r, if on { "[X] " } else { "[ ] " }, dlg::BOX);
            dlg::label(g, c, r, l, f.is(k + 7));
        }
        let by = y + h - 2;
        dlg::ok_cancel(wp, g, x, w, by, f.is(OB_OK), f.is(OB_OK + 1), Input::Func(Func::Exit));
        g.cursor = at.or(Some(if f.is(OB_OK) { (x + w - 18, by) } else { (x + w - 10, by) }));
        if let Some(p) = self.popup {
            let under = g.cells.clone();
            dlg::make_inactive(g, &under);
            let (px, py) = (x + 20, y + 1);
            dlg::inner(g, px, py, 13, LEVELS.len() + 2, "");
            for (k, l) in LEVEL_NAMES.iter().enumerate() {
                let mark = if d.level == LEVELS[k] { '*' } else { ' ' };
                g.text(px + 1, py + 1 + k, &format!("{mark}{l:<10}"), if k == p { dlg::SEL } else { dlg::BOX });
                wp.hit(py + 1 + k, px + 1, px + 12, HitAction::Select(k));
            }
            g.cursor = Some((px + 2, py + 1 + p));
        }
    }
}

// ------------------------------------------------- the location of files

/// A path of a list set (empty: the standard Personal folder, no Shared
/// list); a folder that is not there is made after asking, as in 6.2.
fn set_path(wp: &mut Wp, shared: bool, text: &str) {
    fn apply(wp: &mut Wp, shared: bool, p: Option<PathBuf>) {
        if shared {
            if let Err(e) = qf::set_shared(p) {
                wp.flash(&format!("ERROR: {e}"));
            }
            return;
        }
        match qf::set_personal(p) {
            Ok(m) => {
                let msg = m.message(&qf::personal_dir());
                if !msg.is_empty() {
                    wp.flash(&msg);
                }
            }
            Err(e) => wp.flash(&format!("ERROR: {e}")),
        }
    }
    let t = text.trim().trim_matches('"');
    if t.is_empty() {
        apply(wp, shared, None);
        return;
    }
    let p = normalize(&wp.resolve_path(t));
    if p.is_dir() {
        apply(wp, shared, Some(p));
        return;
    }
    wp.push(YesNo::new(&format!("Create Directory {}?", p.display()), false, move |wp, y| {
        if y {
            match std::fs::create_dir_all(&p) {
                Ok(()) => apply(wp, shared, Some(p)),
                Err(e) => wp.flash(&format!("ERROR: Directory already exists or access denied -- {e}")),
            }
        }
        None
    }));
}

/// Cancel in the box of the QuickFinder paths: both back as they were.
/// The Shared path goes out of the way first (it may be the old Personal
/// path now, or the Personal path the old Shared one), then the Personal
/// path goes back (its index files with it), then the Shared path.
fn restore_locations(old: &qf::Locations) -> Result<(), String> {
    let now = qf::locations();
    if now.personal == old.personal && now.shared == old.shared {
        return Ok(());
    }
    let mut err = None;
    if now.personal != old.personal {
        if now.shared.is_some() {
            qf::set_shared(None)?;
        }
        match qf::set_personal(old.personal.clone()) {
            Ok(m) => {
                let msg = m.message(&qf::personal_dir());
                if let Some(e) = msg.strip_prefix("ERROR: ") {
                    err = Some(e.to_string());
                }
            }
            Err(e) => {
                // (the Shared path as it was a moment ago)
                let _ = qf::set_shared(now.shared.clone());
                return Err(e);
            }
        }
    }
    if qf::locations().shared != old.shared {
        qf::set_shared(old.shared.clone())?;
    }
    err.map_or(Ok(()), Err)
}

/// QuickFinder Index Files (6.2: 6 Location of Files in the File Indexer;
/// QuickFinder Files in Setup, Location of Files): 1 Personal Path,
/// 2 Shared Path.  Cancel puts both back.
pub fn locations_box(title: &str) -> Box<dyn Screen> {
    let items = vec![
        item('1', "~Personal Path:", |_| vec![qf::personal_dir().display().to_string()], Edit::Fields(Rc::new(|wp, s| set_path(wp, false, &s[0])))),
        item('2', "~Shared Path:", |_| vec![qf::shared_dir().map(|p| p.display().to_string()).unwrap_or_default()], Edit::Fields(Rc::new(|wp, s| set_path(wp, true, &s[0])))),
    ];
    let mut f = Form::new(title, items);
    f.dirs = vec![('1', 0), ('2', 0)];
    f.value_col62 = Some(28);
    let old = qf::locations();
    f.cancel = Some(Rc::new(move |wp| {
        if let Err(e) = restore_locations(&old) {
            wp.flash(&format!("ERROR: {e}"));
        }
    }));
    then(f, |_, _| None)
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
    /// The place with the focus: the list, the choices, Generate, Close,
    /// List Indexes from.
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

/// The focus on List Indexes from (after Close).
const IX_LISTS: usize = CHOICES.len() + 3;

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
        let defs = self.defs();
        let k = self.sel.min(defs.len().saturating_sub(1));
        defs.into_iter().nth(k)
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

    /// List Indexes from: Personal or Shared.
    fn show_list(&mut self, shared: bool) {
        qf::set_list(shared);
        let (defs, last) = qf::load_defs();
        self.sel = defs.iter().position(|d| d.name == last).unwrap_or(0);
        self.marks.clear();
        if shared && qf::shared_dir().is_none() {
            self.msg = "There is no Shared path yet: 6 Location of Files".into();
        }
    }

    fn act(&mut self, wp: &mut Wp, key: char) -> Outcome {
        let cur = self.cur();
        match (key, cur) {
            ('p', _) => {
                self.show_list(false);
                Outcome::Keep
            }
            ('s', _) => {
                self.show_list(true);
                Outcome::Keep
            }
            ('1', _) if qf::list_shared() && qf::shared_dir().is_none() => {
                self.msg = "There is no Shared path yet: 6 Location of Files".into();
                Outcome::Keep
            }
            ('1', _) => definition_box(wp, None),
            ('6', _) => Outcome::Push(locations_box("QuickFinder Index Files")),
            ('n', _) => {
                self.ns = Some(String::new());
                Outcome::Keep
            }
            (_, None) => {
                self.msg = "There is no index yet: 1 Create Index Definition".into();
                Outcome::Keep
            }
            ('2', Some(d)) => definition_box(wp, Some(d)),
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
        // (an index deleted, the other list chosen: the line lit is one there is)
        self.sel = self.sel.min(n.saturating_sub(1));
        if self.ns.is_none() {
            match list_focus(&mut self.focus, i, IX_LISTS + 1) {
                Some(None) => return Outcome::Keep,
                Some(Some(k)) => {
                    let key = match CHOICES.get(k - 1) {
                        Some((c, _)) => Input::Char(c.to_ascii_lowercase()),
                        None if k == CHOICES.len() + 1 => Input::Char('g'),
                        None if k == IX_LISTS => Input::Char(if qf::list_shared() { 'p' } else { 's' }),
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
        let (w, h) = (g.cols.saturating_sub(4).min(76), g.rows.saturating_sub(2).min(23));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "QuickFinder File Indexer");
        let f = self.focus;
        // List Indexes from: Personal, Shared
        let shared = qf::list_shared();
        let c = g.text(x + 4, y + 2, "List Indexes from:  ", dlg::BOX);
        let pc = g.text(c, y + 2, if shared { "( ) " } else { "(■) " }, dlg::BOX);
        let e = dlg::label(g, pc, y + 2, "~Personal", f.is(IX_LISTS) && !shared);
        wp.hit(y + 2, c, e, HitAction::Input(Input::Char('p')));
        let sc = g.text(e + 2, y + 2, if shared { "(■) " } else { "( ) " }, dlg::BOX);
        let e = dlg::label(g, sc, y + 2, "~Shared", f.is(IX_LISTS) && shared);
        wp.hit(y + 2, sc - 4, e, HitAction::Input(Input::Char('s')));
        // the list of indexes, the choices beside it
        let ly = y + 4;
        let list_h = (CHOICES.len() - 1).min(h.saturating_sub(15)).max(3);
        let lw = 41.min(w.saturating_sub(34));
        dlg::inner(g, x + 2, ly, lw, list_h + 2, "Index Description");
        let vis = list_h;
        // (the last index deleted: the line lit is the one now last)
        let sel = self.sel.min(defs.len().saturating_sub(1));
        let top = sel.saturating_sub(vis - 1);
        if defs.is_empty() {
            let none = if shared && qf::shared_dir().is_none() { "(no Shared path: 6 Location of Files)" } else { "(none yet: 1 Create)" };
            g.text(x + 4, ly + 1, &none.chars().take(lw.saturating_sub(3)).collect::<String>(), dlg::BOX);
        }
        for r in 0..vis {
            let k = top + r;
            let Some(d) = defs.get(k) else { break };
            let mark = match self.marks.iter().find(|m| m.0 == d.file) {
                Some((_, true)) => '*',
                Some(_) => '+',
                None => ' ',
            };
            let line: String = format!("{mark}{}", d.name).chars().take(lw.saturating_sub(3)).collect();
            g.text(x + 3, ly + 1 + r, &format!("{line:<0$}", lw.saturating_sub(2)), if k == sel { dlg::SEL } else { dlg::BOX });
            wp.hit(ly + 1 + r, x + 3, x + lw, HitAction::Select(k));
        }
        let cx = x + 4 + lw;
        for (k, (key, label)) in CHOICES.iter().enumerate() {
            if key.is_alphanumeric() {
                dlg::choice_focus(wp, g, cx, ly + 1 + k, *key, label, k == 1, f.is(k + 1));
            } else {
                // (6.2: `* (Un)mark to Regenerate`, no dot after the sign)
                let c = g.text(cx, ly + 1 + k, &format!("{key} "), dlg::MN);
                let e = dlg::label(g, c, ly + 1 + k, label, f.is(k + 1));
                wp.hit(ly + 1 + k, cx, e, HitAction::Input(Input::Char(*key)));
            }
        }
        // Index Details
        let dy = (ly + list_h + 2).max(ly + CHOICES.len() + 1);
        let dh = h.saturating_sub(dy - y + 2).max(3);
        dlg::inner(g, x + 2, dy, w.saturating_sub(4), dh, "Index Details");
        if let Some(d) = defs.get(sel) {
            for (k, l) in details(d).iter().enumerate().take(dh.saturating_sub(2)) {
                g.text(x + 4, dy + 1 + k, &l.chars().take(w.saturating_sub(8)).collect::<String>(), dlg::BOX);
            }
        }
        let by = y + h - 2;
        if let Some(ns) = &self.ns {
            let c = g.text(x + 3, by, &format!("Name Search: {ns}"), dlg::BOX);
            g.cursor = Some((c, by));
        } else {
            g.text(x + 3, by, &self.msg.chars().take(w.saturating_sub(26)).collect::<String>(), dlg::BOX);
            g.cursor = Some((x + 3, ly + 1 + sel.saturating_sub(top)));
        }
        let genb = CHOICES.len() + 1;
        dlg::button(wp, g, x + w - 21, by, "Generate", f.is(genb), Input::Char('g'));
        dlg::button(wp, g, x + w - 10, by, "Close", f.is(genb + 1), Input::Func(Func::Exit));
        if (1..genb).contains(&f.at) {
            g.cursor = Some((cx + 3, ly + f.at));
        } else if f.at == genb {
            g.cursor = Some((x + w - 20, by));
        } else if f.at == genb + 1 {
            g.cursor = Some((x + w - 9, by));
        } else if f.at == IX_LISTS {
            g.cursor = Some((if shared { sc } else { pc }, y + 2));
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

/// QuickFinder Search Setup, as 6.2 has it: 1 Previous Results Levels
/// (how many lists of found files Redo keeps), 2 Documents Only, 3
/// Document Summary (the search box gets the summary fields), 4 Default
/// Document Summary (those fields in the order of the summary), 5 Add
/// Matching Files to Search Results.
pub fn setup() -> Box<dyn Screen> {
    use crate::qfsearch::{change_spec, keep_levels, spec};
    let items = vec![
        item(
            '1',
            "~Previous Results Levels:",
            |_| vec![spec().levels.to_string()],
            Edit::Fields(Rc::new(|wp, s| match s[0].trim().parse::<u8>() {
                Ok(n) if (1..=9).contains(&n) => {
                    change_spec(|s| s.levels = n);
                    keep_levels();
                }
                _ => wp.flash("ERROR: Invalid results levels value (must be 1-9)"),
            })),
        ),
        item('2', "~Documents Only:", |_| vec![yes(spec().docs_only)], Edit::YesNo(Rc::new(|_, y| change_spec(|s| s.docs_only = y)))),
        item('3', "Document ~Summary:", |_| vec![yes(spec().summary)], Edit::YesNo(Rc::new(|_, y| change_spec(|s| s.summary = y)))),
        item('4', "D~efault Document Summary:", |_| vec![yes(spec().default_summary)], Edit::YesNo(Rc::new(|_, y| change_spec(|s| s.default_summary = y)))),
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
        for want in ["QuickFinder File Indexer", "List Indexes from:  (■) Personal  ( ) Shared", "Index Description", "1. Create Index Definition...", "Edit...", "3. Generate Marked Indexes...", "4. Delete", "5. Rename...", "6. Location of Files...", "N. Name Search", "* (Un)mark to Regenerate", "+ (Un)mark to Update", "Index Details", "Generate", "Close"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // 1 Create: the description, the file name suggested, then the list has the focus
        keys(&mut wp, "1Trips\n");
        assert!(screen(&wp).contains("Index Filename:") && screen(&wp).contains("trips"), "{}", screen(&wp));
        keys(&mut wp, "\n");
        let s = screen(&wp);
        for want in ["Create Index Definition", "Index Description:  Trips", "Index Filename:", "trips.qfx", "Directories and Files to Index", "1.→Add...", "2. Delete", "3. Edit...", "N. Name Search", "Options...", "Document, Entire Document", " OK ", "Cancel"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        assert!(!s.contains("1. Index Description"), "the numbers of the list, not of the box: {s}");
        // 1 Add: the pattern, Include Subdirectories (` /s` in the list)
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("Add QuickFinder Index Directory Pattern"), "{}", screen(&wp));
        keys(&mut wp, &format!("{}\n2y", docs.display()));
        func(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("docs /s"), "{s}");
        // Esc takes the focus out of the list: the numbers of the box
        func(&mut wp, Func::Cancel);
        let s = screen(&wp);
        assert!(s.contains("1. Index Description") && s.contains("4. Options..."), "{s}");
        // 4 Options: as 6.2 has them, with its defaults
        keys(&mut wp, "4");
        let s = screen(&wp);
        for want in ["QuickFinder Index Options", "1. Level", "[Document", "2. Exclude Files:  *.exe; *.com", "3. (■) Entire Document", "4. ( ) Entire Document: Summary Fields", "7. ( ) Filename Only", "8. [ ] Index Documents Only", "9. [X] Include Numbers", "M. [ ] Manual Update Only"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "13m");
        let s = screen(&wp);
        assert!(s.contains("[Paragraph") && s.contains("M. [X] Manual Update Only"), "{s}");
        func(&mut wp, Func::Exit);
        assert!(qf::load_defs().0.is_empty(), "nothing is kept before OK");
        func(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("QuickFinder File Indexer") && s.contains("Trips") && s.contains("Level: Paragraph") && s.contains("manual update only") && s.contains("not generated yet"), "{s}");
        let t = def("Trips");
        assert_eq!((t.content, t.docs_only, t.exclude.as_str(), t.subdirs), (Content::Entire, false, "*.exe;*.com", false));
        assert!(t.paths[0].ends_with(" /s"), "{:?}", t.paths);
        // 3 Generate Marked Indexes (none marked: the highlighted one); /s takes the folder below
        keys(&mut wp, "3");
        let s = screen(&wp);
        assert!(s.contains("Index Trips: 2 files") && s.contains("2 read"), "{s}");
        assert!(def("Trips").built > 0);
        // a new definition cancelled leaves nothing
        keys(&mut wp, "1Gone\n\n");
        func(&mut wp, Func::Cancel);
        func(&mut wp, Func::Cancel);
        assert!(!qf::load_defs().0.iter().any(|d| d.name == "Gone"), "{}", screen(&wp));
        assert!(screen(&wp).contains("QuickFinder File Indexer"), "{}", screen(&wp));
        // Edit, Options, Cancel: the definition stays as it was
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("Edit Index Definition"), "{}", screen(&wp));
        keys(&mut wp, "45");
        func(&mut wp, Func::Exit);
        func(&mut wp, Func::Cancel);
        assert_eq!(def("Trips").content, Content::Entire, "{}", screen(&wp));
        // the options changed since the last generation: the details say so
        keys(&mut wp, "245");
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
        // 6 Location of Files: the Personal path (standard: in the settings folder)
        keys(&mut wp, "6");
        let s = screen(&wp);
        assert!(s.contains("QuickFinder Index Files") && s.contains("1. Personal Path:") && s.contains("2. Shared Path:") && s.contains("quickfinder"), "{s}");
        // a new Personal path: made after asking, the index files go along
        let newp = dir.join("personal");
        keys(&mut wp, &format!("1{}\n", newp.display()));
        assert!(screen(&wp).contains("Create Directory"), "{}", screen(&wp));
        keys(&mut wp, "y");
        func(&mut wp, Func::Exit);
        assert!(newp.join("trips.qfx").is_file() && qf::personal_dir() == normalize(&newp), "{}", screen(&wp));
        assert_eq!(qf::index_path(&def("Mountains")), normalize(&newp).join("trips.qfx"));
        // S: the Shared list, without a path at first
        keys(&mut wp, "s");
        let s = screen(&wp);
        assert!(s.contains("( ) Personal  (■) Shared") && s.contains("no Shared path") && !s.contains("Mountains"), "{s}");
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("There is no Shared path yet"), "{}", screen(&wp));
        let shared = dir.join("shared");
        std::fs::create_dir_all(&shared).unwrap();
        keys(&mut wp, &format!("62{}\n", shared.display()));
        func(&mut wp, Func::Exit);
        assert_eq!(qf::shared_dir(), Some(normalize(&shared)));
        keys(&mut wp, "1Common\n\n1");
        keys(&mut wp, &format!("{}\n", docs.join("*.txt").display()));
        func(&mut wp, Func::Exit);
        func(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("Common"), "{}", screen(&wp));
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("Index Common: 1 files"), "{}", screen(&wp));
        assert!(shared.join("quickfinder.txt").is_file() && shared.join("common.qfx").is_file());
        // the search finds an index of either list
        let q = crate::qfsearch::Spec { text: "alps".into(), scope: crate::qfsearch::In::Index, place: "Common; Mountains".into(), ..Default::default() };
        assert_eq!(crate::qfsearch::run(&q, &docs, &Default::default()).unwrap().found.len(), 1);
        // P: back to the Personal list
        keys(&mut wp, "p");
        let s = screen(&wp);
        assert!(s.contains("Mountains") && !s.contains("Common"), "{s}");
        // Enter chooses the index for the search
        func(&mut wp, Func::Enter);
        assert!(!wp.has_screens());
        assert_eq!((crate::qfsearch::spec().scope, crate::qfsearch::spec().place), (crate::qfsearch::In::Index, "Mountains".to_string()));
        // 4 Delete
        wp.push(qf::indexer(None, docs.clone()));
        keys(&mut wp, "4y");
        assert!(qf::load_defs().0.is_empty());
        assert_eq!(qf::load_defs_of(true).0.len(), 1);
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

    #[test]
    fn quickfinder_files_in_setup_location_of_files() {
        let dir = scratch("setuploc");
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.push(crate::setup::locations());
        let s = screen(&wp);
        assert!(s.contains("7. Documents") && s.contains("9. QuickFinder Files...") && s.contains("T. Template Files"), "{s}");
        keys(&mut wp, "9");
        let s = screen(&wp);
        assert!(s.contains("QuickFinder Files") && s.contains("1. Personal Path:") && s.contains("2. Shared Path:"), "{s}");
        let shared = dir.join("docs");
        keys(&mut wp, &format!("2{}\n", shared.display()));
        func(&mut wp, Func::Exit);
        assert_eq!(qf::shared_dir(), Some(normalize(&shared)));
        // Cancel puts it back
        keys(&mut wp, "92 \n");
        assert_eq!(qf::shared_dir(), None);
        func(&mut wp, Func::Cancel);
        assert_eq!(qf::shared_dir(), Some(normalize(&shared)), "{}", screen(&wp));
        crate::dlg::set(false);
        // the 5.1 interface has no such line
        let mut wp = Wp::new(80, 25);
        wp.push(crate::setup::locations());
        assert!(!screen(&wp).contains("QuickFinder"), "{}", screen(&wp));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The last index deleted: the one above it is lit, and 2 Edit works
    /// at once (no "There is no index yet" until Up).
    #[test]
    fn deleting_the_last_index_lights_the_one_above() {
        let dir = scratch("dellast");
        crate::dlg::set(true);
        qf::set_list(false);
        for n in ["Alpha", "Beta"] {
            qf::store_def(Def { name: n.into(), paths: vec![dir.join("docs").display().to_string()], ..Def::default() });
        }
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.push(qf::indexer(None, dir.join("docs")));
        func(&mut wp, Func::End);
        keys(&mut wp, "4y");
        assert_eq!(qf::load_defs().0.len(), 1);
        let g = {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g
        };
        let s = screen(&wp);
        let (r, line) = s.lines().enumerate().find(|(_, l)| l.contains(" Alpha")).unwrap_or_else(|| panic!("{s}"));
        let c = line[..line.find(" Alpha").unwrap()].chars().count() + 1;
        assert_eq!(g.cells[r * g.cols + c].bg, crate::dlg::SEL.bg, "{s}");
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("Edit Index Definition"), "{}", screen(&wp));
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The File Indexer and the definition box on screens too narrow for
    /// them: drawn without a panic.
    #[test]
    fn indexer_on_tiny_screens() {
        let dir = scratch("tiny");
        crate::dlg::set(true);
        qf::set_list(false);
        qf::store_def(Def { name: "A rather long description of an index".into(), paths: vec![dir.join("docs").display().to_string()], ..Def::default() });
        for (c, r) in [(40, 12), (30, 8), (20, 6), (12, 4), (6, 3), (1, 1)] {
            let mut wp = Wp::new(80, 25);
            wp.settings.interface = "62".into();
            wp.push(qf::indexer(None, dir.join("docs")));
            keys(&mut wp, "2");
            wp.resize(c, r);
            let mut g = Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
            while wp.has_screens() {
                wp.screens.pop();
                wp.draw(&mut g);
            }
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Cancel in the box of the QuickFinder paths puts both back, also
    /// when the Shared path now is the old Personal one, or the two were
    /// swapped; a Personal path whose folder cannot be made is refused
    /// and not saved.
    #[test]
    fn cancel_puts_both_quickfinder_paths_back() {
        let dir = scratch("paths");
        let (a, b, x) = (dir.join("a"), dir.join("b"), dir.join("x"));
        for d in [&a, &b, &x] {
            std::fs::create_dir_all(d).unwrap();
        }
        qf::set_shared(None).unwrap();
        qf::set_personal(Some(a.clone())).unwrap();
        qf::set_shared(Some(b.clone())).unwrap();
        let old = qf::locations();
        // Personal X, Shared the old Personal folder
        qf::set_personal(Some(x.clone())).unwrap();
        qf::set_shared(Some(a.clone())).unwrap();
        restore_locations(&old).unwrap();
        assert_eq!((qf::locations().personal, qf::locations().shared), (Some(a.clone()), Some(b.clone())));
        // swapped
        qf::set_shared(None).unwrap();
        qf::set_personal(Some(b.clone())).unwrap();
        qf::set_shared(Some(a.clone())).unwrap();
        restore_locations(&old).unwrap();
        assert_eq!((qf::locations().personal, qf::locations().shared), (Some(a.clone()), Some(b.clone())));
        // through the box: Esc
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(true);
        wp.settings.interface = "62".into();
        wp.push(locations_box("QuickFinder Index Files"));
        qf::set_personal(Some(x.clone())).unwrap();
        qf::set_shared(Some(a.clone())).unwrap();
        func(&mut wp, Func::Esc);
        assert_eq!((qf::locations().personal, qf::locations().shared), (Some(a.clone()), Some(b.clone())), "{}", screen(&wp));
        // a folder that cannot be made: an error, the path not saved
        std::fs::write(dir.join("file"), "x").unwrap();
        assert!(qf::set_personal(Some(dir.join("file").join("sub"))).is_err());
        assert_eq!(qf::locations().personal, Some(a.clone()));
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
