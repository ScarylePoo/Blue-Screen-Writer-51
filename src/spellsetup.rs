//! Speller Setup (Ctrl-F2, Shift-F1 in the 6.2 interface; S of the Speller
//! in 5.1, an extra) with its dictionary chains, and Edit Supplemental
//! Dictionary (6 of the 6.2 Speller; E in 5.1): the list of the words of
//! a supplemental dictionary or of the document's own, to add, edit and
//! delete Skip words, words with a replacement and words with alternates.

use crate::dlg;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::menus::{Edit, Form, Item};
use crate::spell::{lang_info, langs};
use crate::suppdict::{self, Entry, Setup};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::path::PathBuf;
use std::rc::Rc;

fn set(wp: &mut Wp, f: impl FnOnce(&mut Setup)) {
    crate::setup::change(wp, |s| f(&mut s.speller));
}

fn quit(i: &Input) -> bool {
    matches!(i, Input::Func(Func::Exit | Func::Cancel | Func::Esc))
}

/// The focus of a list box of 6.2: the list (place 0; Up and Down are
/// its own), the buttons of `keys`, Close.  `None`: the key moved the
/// focus; else the key to do (Enter or Space on a button: its key).
fn ring(focus: &mut dlg::Focus, i: &Input, keys: &[char]) -> Option<Input> {
    if !dlg::on() {
        return Some(i.clone());
    }
    if !(focus.at == 0 && matches!(i, Input::Func(Func::Up | Func::Down))) && focus.key(i, keys.len() + 2) {
        return None;
    }
    if focus.at > 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
        return Some(keys.get(focus.at - 1).map_or(Input::Func(Func::Exit), |k| Input::Char(*k)));
    }
    Some(i.clone())
}

/// Speller Setup for the language `lang`.
pub fn setup_screen(lang: &str) -> Box<dyn Screen> {
    let yn = |key, label, get: fn(&Setup) -> bool, put: fn(&mut Setup, bool)| Item {
        key,
        labels: vec![label],
        value: Rc::new(move |wp: &Wp| vec![if get(&wp.settings.speller) { "Yes" } else { "No" }.into()]),
        edit: Edit::Choice(vec!["No", "Yes"], Rc::new(move |wp, k| set(wp, |s| put(s, k == 1)))),
    };
    let chain = |key, label, main: bool, lang: String| Item {
        key,
        labels: vec![label],
        value: Rc::new(|_: &Wp| vec![]),
        edit: Edit::Sub(Rc::new(move |_| Box::new(Chain { main, lang: lang.clone(), sel: 0, ask: None, focus: dlg::Focus::new(0) }) as Box<dyn Screen>)),
    };
    let items = vec![
        chain('1', "Chain ~Main Dictionaries...", true, lang.to_string()),
        chain('2', "Chain ~Supplemental Dictionaries...", false, lang.to_string()),
        yn('3', "Check for ~Numbers in Words", |s| s.numbers, |s, v| s.numbers = v),
        yn('4', "Check for ~Double Words", |s| s.double, |s, v| s.double = v),
        yn('5', "Check for ~Irregular Capitalization", |s| s.case, |s, v| s.case = v),
        yn('6', "~Prompt on Auto-Replace", |s| s.prompt_replace, |s, v| s.prompt_replace = v),
        yn('7', "Disable Document Dic~tionary", |s| s.no_doc_dict, |s, v| s.no_doc_dict = v),
    ];
    let mut f = Form::new(if dlg::on() { "Speller Setup" } else { "Setup: Speller" }, items);
    f.footer = format!("The chains are those of {}.", lang_info(lang).name);
    f
}

// ============================================================ the chains

/// The chain of main (`main`) or supplemental dictionaries of a language.
struct Chain {
    main: bool,
    lang: String,
    sel: usize,
    /// a language code or file name being typed (Add)
    ask: Option<String>,
    /// the focus of the 6.2 box: the list, Add, Delete, Move Up, Close
    focus: dlg::Focus,
}

const CHAIN_KEYS: [char; 3] = ['a', 'd', 'u'];

impl Chain {
    fn items(&self, wp: &Wp) -> Vec<String> {
        let s = &wp.settings.speller;
        if self.main {
            let own = lang_info(&self.lang);
            std::iter::once(format!("{} {} (its own)", own.code, own.name)).chain(s.mains(&self.lang).iter().map(|c| format!("{c} {}", lang_info(c).name))).collect()
        } else {
            s.sups(&self.lang).iter().enumerate().map(|(k, p)| format!("{}{}", crate::ui::short_path(&p.display().to_string(), 40), if k == 0 { "  (general: Add puts words here)" } else { "" })).collect()
        }
    }

    fn title(&self) -> String {
        format!("{} Dictionaries: {}", if self.main { "Main" } else { "Supplemental" }, lang_info(&self.lang).name)
    }
}

impl Screen for Chain {
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.sel = n;
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.items(wp).len();
        let lang = self.lang.clone();
        if let Some(t) = &mut self.ask {
            match i {
                Input::Char(c) => t.push(*c),
                Input::Func(Func::Backspace) => {
                    t.pop();
                }
                Input::Func(Func::Enter) => {
                    let t = t.trim().to_string();
                    self.ask = None;
                    if t.is_empty() {
                        return Outcome::Keep;
                    }
                    if self.main {
                        let c = t.to_ascii_uppercase();
                        if !langs().iter().any(|l| l.code == c) || c == lang {
                            wp.flash("ERROR: No dictionary of that language");
                        } else if crate::spell::dictionary(&c).is_err() {
                            wp.flash("ERROR: That dictionary is not installed");
                        } else {
                            set(wp, |s| s.main_chain.entry(lang.clone()).or_default().push(c));
                        }
                    } else {
                        let p = wp.resolve_path(&t);
                        set(wp, |s| {
                            let mut v = s.sups(&lang);
                            if !v.contains(&p) {
                                v.push(p);
                            }
                            s.sup_chain.insert(lang.clone(), v);
                        });
                    }
                    self.sel = self.items(wp).len() - 1;
                }
                _ if quit(i) => self.ask = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        let Some(i) = &ring(&mut self.focus, i, &CHAIN_KEYS) else { return Outcome::Keep };
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Char(c) => match c.to_ascii_lowercase() {
                'a' | '1' => self.ask = Some(String::new()),
                'd' | '2' => {
                    let k = self.sel;
                    if self.main && k > 0 {
                        set(wp, |s| {
                            if let Some(v) = s.main_chain.get_mut(&lang) {
                                v.remove(k - 1);
                                if v.is_empty() {
                                    s.main_chain.remove(&lang);
                                }
                            }
                        });
                    } else if !self.main && n > 1 {
                        set(wp, |s| {
                            let mut v = s.sups(&lang);
                            v.remove(k);
                            s.sup_chain.insert(lang.clone(), v);
                        });
                    } else {
                        wp.flash(if self.main { "The language's own dictionary stays first" } else { "A chain keeps one dictionary" });
                    }
                    self.sel = self.sel.min(self.items(wp).len().saturating_sub(1));
                }
                'u' | '3' if self.sel > 0 && (!self.main || self.sel > 1) => {
                    let k = self.sel;
                    set(wp, |s| {
                        if self.main {
                            if let Some(v) = s.main_chain.get_mut(&lang) {
                                v.swap(k - 2, k - 1);
                            }
                        } else {
                            let mut v = s.sups(&lang);
                            v.swap(k - 1, k);
                            s.sup_chain.insert(lang.clone(), v);
                        }
                    });
                    self.sel -= 1;
                }
                _ => {}
            },
            Input::Func(Func::Del) => return self.input(wp, &Input::Char('d')),
            Input::Func(Func::Enter) => return Outcome::Close,
            _ if quit(i) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let items = self.items(wp);
        let ask = self.ask.as_ref().map(|t| (if self.main { "Language code (DE, US, FR …): " } else { "Supplemental file: " }, t.as_str()));
        draw_list(wp, g, &self.title(), "", &items, self.sel, &[("Add", 'a'), ("Delete", 'd'), ("Move Up", 'u')], ask, self.focus);
    }
}

// ================================================ the list of dictionaries

/// Edit Supplemental Dictionary: which one (the document's or one of the chain).
pub struct Pick {
    lang: String,
    sel: usize,
    ask: Option<String>,
    /// the focus of the 6.2 box: the list, Edit, Create New Sup, Close
    focus: dlg::Focus,
}

const PICK_KEYS: [char; 2] = ['e', 'c'];

pub fn pick_screen(lang: &str) -> Box<dyn Screen> {
    Box::new(Pick { lang: lang.to_string(), sel: 0, ask: None, focus: dlg::Focus::new(0) })
}

impl Pick {
    fn items(&self, wp: &Wp) -> Vec<String> {
        let n = wp.ed_ref().doc.sup_words.len();
        std::iter::once(format!("Document Dictionary ({n} words)")).chain(wp.settings.speller.sups(&self.lang).iter().map(|p| p.display().to_string())).collect()
    }
}

impl Screen for Pick {
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        if double { self.input(wp, &Input::Func(Func::Enter)) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.items(wp).len();
        if let Some(t) = &mut self.ask {
            match i {
                Input::Char(c) => t.push(*c),
                Input::Func(Func::Backspace) => {
                    t.pop();
                }
                Input::Func(Func::Enter) => {
                    let t = t.trim().to_string();
                    self.ask = None;
                    if !t.is_empty() {
                        let p = wp.resolve_path(&t);
                        let lang = self.lang.clone();
                        set(wp, |s| {
                            let mut v = s.sups(&lang);
                            if !v.contains(&p) {
                                v.push(p.clone());
                            }
                            s.sup_chain.insert(lang.clone(), v);
                        });
                        return Outcome::Push(Box::new(SupEdit::new(wp, Some(p))));
                    }
                }
                _ if quit(i) => self.ask = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        let Some(i) = &ring(&mut self.focus, i, &PICK_KEYS) else { return Outcome::Keep };
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n - 1),
            Input::Func(Func::Enter) | Input::Char('e' | 'E' | '1') => {
                let p = if self.sel == 0 { None } else { wp.settings.speller.sups(&self.lang).get(self.sel - 1).cloned() };
                return Outcome::Push(Box::new(SupEdit::new(wp, p)));
            }
            Input::Char('c' | 'C' | '2') => self.ask = Some(String::new()),
            _ if quit(i) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let items = self.items(wp);
        let ask = self.ask.as_ref().map(|t| ("New supplemental file: ", t.as_str()));
        draw_list(wp, g, "Edit Supplemental Dictionary", &format!("Dictionaries of {}", lang_info(&self.lang).name), &items, self.sel, &[("Edit", 'e'), ("Create New Sup", 'c')], ask, self.focus);
    }
}

// ====================================================== the words of one

#[derive(Clone, PartialEq)]
enum Ed {
    List,
    /// Add: which kind of word
    Kind,
    /// typing the fields of an entry: kind (0 skip, 1 replacement, 2
    /// alternates), the field, the values, the word edited
    Field { kind: u8, k: usize, vals: Vec<String>, old: Option<String> },
    Search(String),
}

const KINDS: [&str; 3] = ["Word/Phrase to ~Skip", "Word/Phrase with ~Replacement", "Word/Phrase with ~Alternates"];
const FIELDS: [&[&str]; 3] = [&["Word"], &["Word", "Replacement"], &["Word", "Alternates (a, b, c)", "Comment"]];

/// The words of a supplemental file (`None`: those of the document).
pub struct SupEdit {
    file: Option<PathBuf>,
    entries: Vec<Entry>,
    changed: bool,
    sel: usize,
    st: Ed,
    /// the focus of the 6.2 box: the list, Add, Edit, Delete, Name Search, Close
    focus: dlg::Focus,
}

const SUP_KEYS: [char; 4] = ['a', 'e', 'd', 'n'];

impl SupEdit {
    pub fn new(wp: &Wp, file: Option<PathBuf>) -> SupEdit {
        let mut entries = match &file {
            Some(p) => suppdict::load(p),
            None => wp.ed_ref().doc.sup_words.clone(),
        };
        entries.sort_by_key(|e| e.word().to_lowercase());
        SupEdit { file, entries, changed: false, sel: 0, st: Ed::List, focus: dlg::Focus::new(0) }
    }

    fn name(&self) -> String {
        self.file.as_ref().map_or("Document Dictionary".into(), |p| p.display().to_string())
    }

    fn lines(&self) -> Vec<String> {
        self.entries.iter().map(|e| format!("{:<24} {}", e.word(), e.describe())).collect()
    }

    fn finish(&mut self, wp: &mut Wp) {
        if !self.changed {
            return;
        }
        match &self.file {
            Some(p) => {
                if let Err(e) = suppdict::save(p, &self.entries) {
                    wp.flash(&format!("ERROR: {e}"));
                }
            }
            None => {
                let e = wp.ed();
                e.doc.sup_words = self.entries.clone();
                e.modified = true;
            }
        }
    }

    fn field_input(&mut self, i: &Input, kind: u8, k: usize, mut vals: Vec<String>, old: Option<String>) {
        let last = FIELDS[kind as usize].len() - 1;
        match i {
            Input::Char(c) => vals[k].push(*c),
            Input::Func(Func::Backspace) => {
                vals[k].pop();
            }
            Input::Func(Func::Up) if k > 0 => return self.st = Ed::Field { kind, k: k - 1, vals, old },
            Input::Func(Func::Enter | Func::Tab | Func::Down) if k < last => return self.st = Ed::Field { kind, k: k + 1, vals, old },
            Input::Func(Func::Enter | Func::Exit | Func::Tab) => {
                let w = vals[0].trim().to_string();
                let e = match kind {
                    0 => Entry::Skip(w.clone()),
                    1 => Entry::Replace(w.clone(), vals[1].trim().to_string()),
                    _ => Entry::Alts { word: w.clone(), alts: vals[1].split([',', '|']).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(), comment: vals[2].trim().to_string() },
                };
                let empty = w.is_empty() || matches!(&e, Entry::Replace(_, r) if r.is_empty()) || matches!(&e, Entry::Alts { alts, .. } if alts.is_empty());
                if !empty {
                    if let Some(o) = old.filter(|o| *o != w) {
                        self.entries.retain(|x| x.word() != o);
                    }
                    suppdict::put(&mut self.entries, e);
                    self.sel = self.entries.iter().position(|x| x.word() == w).unwrap_or(0);
                    self.changed = true;
                }
                return self.st = Ed::List;
            }
            Input::Func(Func::Cancel | Func::Esc) => return self.st = Ed::List,
            _ => {}
        }
        self.st = Ed::Field { kind, k, vals, old };
    }
}

impl Screen for SupEdit {
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if self.st == Ed::List {
            self.sel = n;
            if double {
                return self.input(wp, &Input::Char('e'));
            }
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.entries.len();
        match self.st.clone() {
            Ed::Kind => {
                let k = match i {
                    Input::Char(c) => match c.to_ascii_lowercase() {
                        '1' | 's' => Some(0u8),
                        '2' | 'r' => Some(1),
                        '3' | 'a' => Some(2),
                        _ => None,
                    },
                    _ => None,
                };
                self.st = match k {
                    Some(kind) => Ed::Field { kind, k: 0, vals: vec![String::new(); 3], old: None },
                    None if quit(i) => Ed::List,
                    None => Ed::Kind,
                };
            }
            Ed::Field { kind, k, vals, old } => self.field_input(i, kind, k, vals, old),
            Ed::Search(mut t) => match i {
                Input::Char(c) => {
                    t.push(*c);
                    let l = t.to_lowercase();
                    if let Some(k) = self.entries.iter().position(|e| e.word().to_lowercase().starts_with(&l)) {
                        self.sel = k;
                    }
                    self.st = Ed::Search(t);
                }
                Input::Func(Func::Backspace) => {
                    t.pop();
                    self.st = Ed::Search(t);
                }
                _ => self.st = Ed::List,
            },
            Ed::List => match &ring(&mut self.focus, i, &SUP_KEYS) {
                None => {}
                Some(k) if k != i => return self.input(wp, k),
                Some(_) => match i {
                Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
                Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
                Input::Func(Func::PgUp) => self.sel = self.sel.saturating_sub(10),
                Input::Func(Func::PgDn) => self.sel = (self.sel + 10).min(n.saturating_sub(1)),
                Input::Func(Func::Home) => self.sel = 0,
                Input::Func(Func::End) => self.sel = n.saturating_sub(1),
                Input::Func(Func::Typeover) => self.st = Ed::Kind,
                Input::Func(Func::Del) => return self.input(wp, &Input::Char('d')),
                Input::Func(Func::Enter) => return self.input(wp, &Input::Char('e')),
                Input::Char(c) => match c.to_ascii_lowercase() {
                    'a' | '1' => self.st = Ed::Kind,
                    'e' | '2' => {
                        if let Some(e) = self.entries.get(self.sel) {
                            let (kind, vals) = match e {
                                Entry::Skip(w) => (0, vec![w.clone(), String::new(), String::new()]),
                                Entry::Replace(w, r) => (1, vec![w.clone(), r.clone(), String::new()]),
                                Entry::Alts { word, alts, comment } => (2, vec![word.clone(), alts.join(", "), comment.clone()]),
                            };
                            self.st = Ed::Field { kind, k: 0, vals, old: Some(e.word().to_string()) };
                        }
                    }
                    'd' | '3' => {
                        if self.sel < n {
                            self.entries.remove(self.sel);
                            self.sel = self.sel.min(self.entries.len().saturating_sub(1));
                            self.changed = true;
                        }
                    }
                    'n' | '4' => self.st = Ed::Search(String::new()),
                    _ => {}
                },
                _ if quit(i) => {
                    self.finish(wp);
                    return Outcome::Close;
                }
                _ => {}
                },
            },
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let lines = self.lines();
        let ask = match &self.st {
            Ed::Search(t) => Some(("Name Search: ", t.as_str())),
            _ => None,
        };
        draw_list(wp, g, "Edit Supplemental Dictionary", &format!("Editing: {}", self.name()), &lines, self.sel, &[("Add", 'a'), ("Edit", 'e'), ("Delete", 'd'), ("Name Search", 'n')], ask, self.focus);
        match &self.st {
            Ed::Kind => {
                if dlg::on() {
                    let (w, h) = (44.min(g.cols), 7);
                    let (x, y) = dlg::place(g, w, h);
                    dlg::frame(g, x, y, w, h, "Add to Supplemental");
                    for (k, l) in KINDS.iter().enumerate() {
                        dlg::choice(wp, g, x + 3, y + 2 + k, (b'1' + k as u8) as char, l, false);
                    }
                    g.cursor = Some((x + 3, y + 2));
                } else {
                    let row = g.rows - 1;
                    g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
                    let c = g.text_mn(0, row, "Add: 1 ~Skip; 2 ~Replacement; 3 ~Alternates: 0", wp.theme.normal, wp.theme.bold);
                    g.cursor = Some((c - 1, row));
                }
            }
            Ed::Field { kind, k, vals, .. } => {
                let names = FIELDS[*kind as usize];
                if dlg::on() {
                    let (w, h) = (64.min(g.cols), names.len() + 5);
                    let (x, y) = dlg::place(g, w, h);
                    let title = ["Add Word/Phrase To Skip", "Add Word/Phrase With Replacement", "Add Word/Phrase With Alternates"][*kind as usize];
                    dlg::frame(g, x, y, w, h, title);
                    for (n, name) in names.iter().enumerate() {
                        g.text(x + 3, y + 2 + n, &format!("{name}: "), dlg::BOX);
                        let fx = x + 26;
                        g.fill_row(y + 2 + n, fx, x + w - 3, ' ', dlg::BTN);
                        let e = g.text(fx, y + 2 + n, &vals[n].chars().take(w - 30).collect::<String>(), dlg::BTN);
                        if n == *k {
                            g.cursor = Some((e, y + 2 + n));
                        }
                    }
                    dlg::button(wp, g, x + w - 21, y + h - 2, "OK", true, Input::Func(Func::Exit));
                    dlg::button(wp, g, x + w - 12, y + h - 2, "Cancel", false, Input::Func(Func::Cancel));
                } else {
                    let row = g.rows - 1;
                    g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
                    let e = g.text(0, row, &format!("{}: {}", names[*k], vals[*k]), wp.theme.normal);
                    g.cursor = Some((e.min(g.cols - 1), row));
                }
            }
            _ => {}
        }
    }
}

// ============================================================== drawing

/// A list with a title, a line above it, buttons (6.2: a box; 5.1: the
/// whole screen with the choices on the bottom line) and maybe a question.
#[allow(clippy::too_many_arguments)]
fn draw_list(wp: &Wp, g: &mut Grid, title: &str, head: &str, items: &[String], sel: usize, buttons: &[(&str, char)], ask: Option<(&str, &str)>, focus: dlg::Focus) {
    let close = if dlg::on() { "Close" } else { "Exit" };
    if dlg::on() {
        let (w, h) = (74.min(g.cols), g.rows.saturating_sub(4).min(20));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        g.text(x + 3, y + 1, &head.chars().take(w.saturating_sub(6)).collect::<String>(), dlg::BOX);
        let lh = h.saturating_sub(6);
        dlg::inner(g, x + 2, y + 2, w.saturating_sub(4), lh + 2, "");
        let top = (sel + 1).saturating_sub(lh);
        for (k, it) in items.iter().enumerate().skip(top).take(lh) {
            let r = y + 3 + k - top;
            let e = g.text(x + 3, r, &format!(" {:<width$}", it.chars().take(w.saturating_sub(8)).collect::<String>(), width = w.saturating_sub(8)), if k == sel { dlg::SEL } else { dlg::BOX });
            wp.hit(r, x + 3, e, HitAction::Select(k));
        }
        let by = y + h - 2;
        let mut bx = x + 3;
        g.cursor = Some((x + 4, y + 3 + sel.saturating_sub(top)));
        for (k, (label, key)) in buttons.iter().enumerate() {
            if focus.is(k + 1) {
                g.cursor = Some((bx + 1, by));
            }
            bx = dlg::button(wp, g, bx, by, label, focus.is(k + 1), Input::Char(*key)) + 2;
        }
        dlg::button(wp, g, x + w - 10, by, close, focus.is(buttons.len() + 1), Input::Func(Func::Exit));
        if focus.is(buttons.len() + 1) {
            g.cursor = Some((x + w - 9, by));
        }
        if let Some((q, t)) = ask {
            let c = g.text(x + 3, by - 1, q, dlg::BOX);
            g.fill_row(by - 1, c, x + w - 3, ' ', dlg::BTN);
            let e = g.text(c, by - 1, &t.chars().take((x + w).saturating_sub(4 + c)).collect::<String>(), dlg::BTN);
            g.cursor = Some((e, by - 1));
        }
        return;
    }
    let st = wp.theme.normal;
    for r in 0..g.rows {
        g.fill_row(r, 0, g.cols, ' ', st);
    }
    g.text(0, 0, &format!("{title}: {head}").chars().take(g.cols).collect::<String>(), st);
    let lh = g.rows.saturating_sub(4);
    let top = (sel + 1).saturating_sub(lh);
    for (k, it) in items.iter().enumerate().skip(top).take(lh) {
        let r = 2 + k - top;
        let e = g.text(2, r, &it.chars().take(g.cols.saturating_sub(3)).collect::<String>(), if k == sel { wp.theme.block } else { st });
        wp.hit(r, 2, e.max(3), HitAction::Select(k));
    }
    let row = g.rows - 1;
    match ask {
        Some((q, t)) => {
            let e = g.text(0, row, &format!("{q}{t}"), st);
            g.cursor = Some((e.min(g.cols - 1), row));
        }
        None => {
            let menu: Vec<String> = buttons.iter().enumerate().map(|(k, (l, key))| {
                let l = match l.find(key.to_ascii_uppercase()) {
                    Some(p) => format!("{}~{}", &l[..p], &l[p..]),
                    None => l.to_string(),
                };
                format!("{} {l}", k + 1)
            }).collect();
            let c = g.text_mn(0, row, &format!("{}: 0", menu.join("; ")), st, wp.theme.bold);
            g.cursor = Some((c - 1, row));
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

    fn f(wp: &mut Wp, x: Func) {
        wp.input(Input::Func(x));
    }

    #[test]
    fn the_words_of_the_document_dictionary_are_edited_in_a_list() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for boxes in [true, false] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            wp.push(Box::new(SupEdit::new(&wp, None)));
            // Add: a Skip word, a word with a replacement, one with alternates
            keys(&mut wp, "a1zorg");
            f(&mut wp, Func::Enter);
            keys(&mut wp, "a2teh");
            f(&mut wp, Func::Enter);
            keys(&mut wp, "the");
            f(&mut wp, Func::Enter);
            keys(&mut wp, "a3colr");
            f(&mut wp, Func::Tab);
            keys(&mut wp, "color, colour");
            f(&mut wp, Func::Tab);
            keys(&mut wp, "two ways");
            f(&mut wp, Func::Enter);
            let s = screen(&wp);
            for w in ["Editing: Document Dictionary", "colr", "Alternates: color, colour (two ways)", "teh", "Replacement: the", "zorg", "Skip"] {
                assert!(s.contains(w), "{boxes}: no \"{w}\" in\n{s}");
            }
            if boxes {
                assert!(s.contains("═ Edit Supplemental Dictionary ═") && s.contains(" Add ") && s.contains(" Name Search ") && s.contains(" Close "), "{s}");
            } else {
                assert!(s.contains("1 Add; 2 Edit; 3 Delete; 4 Name Search: 0") && !s.contains('╔'), "{s}");
            }
            // Name Search, Edit, Delete
            keys(&mut wp, "nz");
            f(&mut wp, Func::Enter);
            keys(&mut wp, "e");
            assert!(screen(&wp).contains("zorg"), "{}", screen(&wp));
            for _ in 0..4 {
                f(&mut wp, Func::Backspace);
            }
            keys(&mut wp, "zork");
            f(&mut wp, Func::Enter);
            assert!(screen(&wp).contains("zork") && !screen(&wp).contains("zorg"), "{}", screen(&wp));
            keys(&mut wp, "nt");
            f(&mut wp, Func::Enter);
            keys(&mut wp, "d");
            assert!(!screen(&wp).contains("Replacement: the"), "{}", screen(&wp));
            f(&mut wp, Func::Exit);
            assert!(!wp.has_screens());
            let v = &wp.ed_ref().doc.sup_words;
            assert_eq!(v.len(), 2, "{v:?}");
            assert_eq!(v[1], Entry::Skip("zork".into()));
            // the document keeps them when saved and read again
            let p = std::env::temp_dir().join(format!("bsw51_docdict_{boxes}.docx"));
            crate::fileio::save(&p, &wp.ed_ref().doc).unwrap();
            assert_eq!(crate::fileio::load(&p).unwrap().sup_words, *v);
            let _ = std::fs::remove_file(&p);
        }
        crate::dlg::set(false);
    }

    /// The focus (forum): in the list boxes Tab goes from the list to the
    /// buttons and Close, Enter presses them; Up and Down stay the list's.
    #[test]
    fn tab_moves_the_focus_to_the_buttons_of_the_lists() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        let bg = |wp: &Wp, s: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let t = screen(wp);
            let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
            g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
        };
        wp.push(Box::new(SupEdit::new(&wp, None)));
        keys(&mut wp, "a1zorg");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "a1abc");
        f(&mut wp, Func::Enter);
        // Down in the list: zorg; Tab Tab Tab: Delete, Enter deletes it
        f(&mut wp, Func::Down);
        for _ in 0..3 {
            f(&mut wp, Func::Tab);
        }
        assert_eq!(bg(&wp, " Delete "), crate::dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(!screen(&wp).contains("zorg") && screen(&wp).contains("abc"), "{}", screen(&wp));
        // Shift-Tab: Edit, Space edits the word
        f(&mut wp, Func::MarRel);
        keys(&mut wp, " ");
        keys(&mut wp, "d");
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("abcd"), "{}", screen(&wp));
        // the letters still work; Tab Tab Tab: Close, Enter keeps the words
        keys(&mut wp, "a1xyz");
        f(&mut wp, Func::Enter);
        for _ in 0..3 {
            f(&mut wp, Func::Tab);
        }
        assert_eq!(bg(&wp, " Close "), crate::dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(!wp.has_screens());
        assert_eq!(wp.ed_ref().doc.sup_words, [Entry::Skip("abcd".into()), Entry::Skip("xyz".into())]);
        crate::dlg::set(false);
    }

    #[test]
    fn the_speller_uses_the_three_kinds_and_the_document_dictionary() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        if crate::spell::dictionary("US").is_err() {
            return;
        }
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        keys(&mut wp, "One teh and colr and zorg and qwzx end.");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        wp.ed().doc.sup_words = suppdict::parse_text("teh -> the\ncolr => color | colour // two ways\nzorg\n");
        f(&mut wp, Func::Spell);
        keys(&mut wp, "3");
        // teh was replaced by itself; colr stops with its alternates and the comment
        let s = screen(&wp);
        assert!(s.contains("One the and colr"), "{s}");
        assert!(s.contains("Word: colr") && s.contains("A. color") && s.contains("B. colour") && s.contains("two ways"), "{s}");
        keys(&mut wp, "a");
        // zorg is skipped; qwzx: 2 Skip in this Document keeps it in the document
        assert!(screen(&wp).contains("Word: qwzx"), "{}", screen(&wp));
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("Word count:"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        let t = wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len());
        assert_eq!(t, "One the and color and zorg and qwzx end.");
        assert!(wp.ed_ref().doc.sup_words.contains(&Entry::Skip("qwzx".into())));
        // Prompt on Auto-Replace: the replacement is offered
        wp.settings.speller.prompt_replace = true;
        crate::suppdict::apply(&wp.settings.speller);
        wp.ed().doc.sup_words.push(Entry::Replace("zzq".into(), "zap".into()));
        keys(&mut wp, " zzq ");
        f(&mut wp, Func::Spell);
        keys(&mut wp, "3");
        let s = screen(&wp);
        assert!(s.contains("Word: zzq") && s.contains("A. zap") && s.contains("Replacement from the supplemental dictionary"), "{s}");
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::Enter);
        // Check for Double Words off
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(true);
        wp.settings.interface = "62".into();
        wp.settings.speller.double = false;
        crate::suppdict::apply(&wp.settings.speller);
        keys(&mut wp, "It is is so.");
        f(&mut wp, Func::Spell);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("Word count: 4"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        wp.settings.speller = Setup::default();
        crate::suppdict::apply(&Setup::default());
        // 6 and Shift-F1 of the Speller box
        f(&mut wp, Func::Spell);
        keys(&mut wp, "6");
        assert!(screen(&wp).contains("Document Dictionary (0 words)"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::Setup);
        assert!(screen(&wp).contains("═ Speller Setup ═"), "{}", screen(&wp));
        // (F7 leaves all the boxes, as on any Setup screen)
        f(&mut wp, Func::Exit);
        assert!(!wp.has_screens(), "{}", screen(&wp));
        // 5.1: S and E are extras
        crate::dlg::set(false);
        f(&mut wp, Func::Spell);
        assert!(screen(&wp).contains("S Setup; E Edit Sup."), "{}", screen(&wp));
        keys(&mut wp, "s");
        assert!(screen(&wp).contains("Setup: Speller"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Spell);
        keys(&mut wp, "e");
        assert!(screen(&wp).contains("Edit Supplemental Dictionary: Dictionaries of"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Exit);
    }

    #[test]
    fn speller_setup_and_the_chains() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.push(setup_screen("US"));
        let s = screen(&wp);
        for w in ["═ Speller Setup ═", "1. Chain Main Dictionaries...", "2. Chain Supplemental Dictionaries...", "3. Check for Numbers in Words", "4. Check for Double Words", "5. Check for Irregular Capitalization", "6. Prompt on Auto-Replace", "7. Disable Document Dictionary"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "31");
        assert!(!wp.settings.speller.numbers && !crate::suppdict::setup().numbers);
        keys(&mut wp, "32");
        assert!(wp.settings.speller.numbers);
        // the supplemental chain: add a file, move it up: it is the general one
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("Supplemental Dictionaries: English US") && screen(&wp).contains("(general"), "{}", screen(&wp));
        keys(&mut wp, "a");
        let extra = std::env::temp_dir().join("bsw51_chain_test.txt");
        keys(&mut wp, &extra.display().to_string());
        f(&mut wp, Func::Enter);
        assert_eq!(wp.settings.speller.sups("US").len(), 2);
        keys(&mut wp, "u");
        assert_eq!(wp.settings.speller.sups("US")[0], extra);
        keys(&mut wp, "d");
        assert_eq!(wp.settings.speller.sups("US").len(), 1);
        keys(&mut wp, "d");
        assert_eq!(wp.settings.speller.sups("US").len(), 1, "one stays");
        f(&mut wp, Func::Exit);
        // the main chain: German behind English, if it is installed
        keys(&mut wp, "1");
        if crate::spell::dictionary("DE").is_ok() {
            keys(&mut wp, "ade");
            f(&mut wp, Func::Enter);
            assert_eq!(wp.settings.speller.mains("US"), ["DE"]);
            assert!(crate::spell::Checker::new("US").check("Krankenhaus"));
            keys(&mut wp, "d");
            f(&mut wp, Func::Down);
            keys(&mut wp, "d");
            assert!(wp.settings.speller.mains("US").is_empty());
        }
        crate::setup::change(&mut wp, |s| s.speller = Setup::default());
        crate::dlg::set(false);
    }
}
