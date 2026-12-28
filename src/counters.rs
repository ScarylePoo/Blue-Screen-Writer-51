//! Counters (6.x: Format, Character, Counters) and Insert Filename
//! (Format, Other): the model, the numbers as they show, the screens.
//!
//! A counter is a name with one or more levels; every level has a value
//! and a numbering method.  The definitions live with the document
//! (`DocOpts::counters`); the codes in the text set, raise, lower and
//! show a level: `Fmt::Counter`.  The five system counters number the
//! graphics boxes: their codes act on the box numbering of gfx.rs.
//! Every counter starts at 1; a system counter holds the number the next
//! box of its kind gets (a box takes it, then raises it).  Lowering stops
//! at 1.
//!
//! `Fmt::FileName` shows the name of the document's file, with or without
//! its folder, as it is at the moment (`Document::file_path`, kept by the
//! editor); nothing while the document has no name.

use crate::doc::*;
use crate::dlg;
use crate::fmt::Fmt;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::menus::{Edit, Form, Item};
use crate::screens::{MenuLine, Prompt, YesNo};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const METHODS: [&str; 5] = ["Numbers", "Lower Letter", "Upper Letter", "Lower Roman", "Upper Roman"];
/// … and as the codes of Reveal Codes name them (so does the real 6.2).
pub const CODE_METHODS: [&str; 5] = ["Numbers", "Lowercase Letters", "Uppercase Letters", "Lowercase Roman", "Uppercase Roman"];
/// The system counters, in the order of `gfx::BoxKind`.
pub const SYSTEM: [&str; 5] = ["Figure Box", "Table Box", "Text Box", "User Box", "Equation Box"];
pub const MAX_LEVELS: usize = 5;

/// A counter of the document: its name and the numbering method of each
/// of its levels.
#[derive(Clone, Debug, PartialEq)]
pub struct CounterDef {
    pub name: String,
    pub methods: Vec<u8>,
}

/// What a counter code does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountOp {
    Set(u32),
    Inc,
    Dec,
    Disp,
    Method(u8),
}

/// Which system counter a name is.
pub fn system_idx(name: &str) -> Option<usize> {
    SYSTEM.iter().position(|s| s.eq_ignore_ascii_case(name))
}

/// A name as it may be kept: no separators of the stream, 1 to 30 characters.
pub fn clean_name(s: &str) -> String {
    s.trim().chars().filter(|c| !matches!(c, '|' | ';' | ':' | ',' | '[' | ']') && !c.is_control()).take(30).collect()
}

/// `v` in a numbering method: 3 → `3`, `c`, `C`, `iii`, `III`.  Letters
/// go a … z, aa, bb …
pub fn num_text(v: u32, method: u8) -> String {
    crate::fmt::NumMethod::from_index(method as usize).text(v)
}

/// The code as Reveal Codes names it.
pub fn reveal(name: &str, level: u8, op: CountOp) -> String {
    let lv = level.max(1);
    match op {
        CountOp::Set(v) => format!("[Count Set:{name};Start Lev {lv};{v}]"),
        CountOp::Inc => format!("[Count Inc:{name};Lev {lv}]"),
        CountOp::Dec => format!("[Count Dec:{name};Lev {lv}]"),
        CountOp::Disp => format!("[Count Disp:{name};Lev {lv}]"),
        CountOp::Method(m) => format!("[Count Meth:{name};Lev {lv};{}]", CODE_METHODS[(m as usize).min(4)]),
    }
}

/// A code on a system counter acting on gfx.rs's count of the boxes of
/// a kind (`last`: the number the last box got).
pub fn box_counter(last: &mut u32, op: CountOp) {
    match op {
        CountOp::Set(v) => *last = v.saturating_sub(1),
        CountOp::Inc => *last = last.saturating_add(1),
        CountOp::Dec => *last = last.saturating_sub(1),
        CountOp::Method(_) | CountOp::Disp => {}
    }
}

pub fn op_to_stream(op: CountOp) -> String {
    match op {
        CountOp::Set(v) => format!("S;{v}"),
        CountOp::Inc => "I;0".into(),
        CountOp::Dec => "D;0".into(),
        CountOp::Disp => "P;0".into(),
        CountOp::Method(m) => format!("M;{m}"),
    }
}

pub fn op_from_stream(kind: &str, v: u32) -> Option<CountOp> {
    Some(match kind {
        "S" => CountOp::Set(v),
        "I" => CountOp::Inc,
        "D" => CountOp::Dec,
        "P" => CountOp::Disp,
        "M" => CountOp::Method(v.min(4) as u8),
        _ => return None,
    })
}

/// The definitions as one field of the document's options line.
pub fn defs_to_field(v: &[CounterDef]) -> String {
    v.iter().map(|d| format!("{}:{}", d.name, d.methods.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(";")
}

pub fn defs_from_field(s: &str) -> Vec<CounterDef> {
    s.split(';')
        .filter_map(|d| {
            let (name, m) = d.split_once(':')?;
            let methods: Vec<u8> = m.split(',').filter_map(|x| x.parse::<u8>().ok()).map(|x| x.min(4)).take(MAX_LEVELS).collect();
            (!name.is_empty() && !methods.is_empty()).then(|| CounterDef { name: name.to_string(), methods })
        })
        .collect()
}

// ------------------------------------------------------------- the values

/// The values of all counters while walking a text.
#[derive(Clone)]
pub struct Values {
    v: HashMap<(String, u8), (u32, u8)>,
    defs: Vec<CounterDef>,
}

impl Values {
    pub fn new(doc: &Document) -> Values {
        Values { v: HashMap::new(), defs: doc.opts.counters.clone() }
    }
    fn slot(&mut self, name: &str, level: u8) -> &mut (u32, u8) {
        let key = (name.to_lowercase(), level.max(1));
        let start = 1;
        let method = self.defs.iter().find(|d| d.name.eq_ignore_ascii_case(name)).and_then(|d| d.methods.get(level.max(1) as usize - 1)).copied().unwrap_or(0);
        self.v.entry(key).or_insert((start, method))
    }
    /// A code goes by: the text a `[Count Disp]` shows.
    pub fn visit(&mut self, c: &Code) -> Option<String> {
        match c {
            Code::Fmt(Fmt::Counter { name, level, op }) => {
                let s = self.slot(name, *level);
                match op {
                    CountOp::Set(v) => s.0 = *v,
                    CountOp::Inc => s.0 = s.0.saturating_add(1),
                    CountOp::Dec if s.0 > 1 => s.0 -= 1,
                    CountOp::Dec => {}
                    CountOp::Method(m) => s.1 = *m,
                    CountOp::Disp => return Some(num_text(s.0, s.1)),
                }
            }
            Code::GBox(b) => {
                let s = self.slot(SYSTEM[b.counter_kind().idx()], 1);
                s.0 = s.0.saturating_add(1);
            }
            Code::BoxNewNum(k, n) => self.slot(SYSTEM[k.idx()], 1).0 = (*n).max(1),
            _ => {}
        }
        None
    }
    /// The value and method of a level as they are now.
    pub fn get(&mut self, name: &str, level: u8) -> (u32, u8) {
        *self.slot(name, level)
    }
    /// The methods of a counter's levels as it is defined (one level of
    /// numbers for a counter without a definition).
    pub fn methods_of(&self, name: &str) -> Vec<u8> {
        self.defs.iter().find(|d| d.name.eq_ignore_ascii_case(name)).map(|d| d.methods.clone()).filter(|m| !m.is_empty()).unwrap_or_else(|| vec![0])
    }
}

/// What every `[Count Disp]` of `els` shows, by element index.
pub fn shown(doc: &Document, els: &[El]) -> HashMap<usize, String> {
    let mut vals = Values::new(doc);
    let mut out = HashMap::new();
    for (i, e) in els.iter().enumerate() {
        if let El::Code(c) = e {
            if let Some(t) = vals.visit(c) {
                out.insert(i, t);
            }
        }
    }
    out
}

/// Does this text hold counter or file name codes?
pub fn any(els: &[El]) -> bool {
    els.iter().any(|e| matches!(e, El::Code(Code::Fmt(Fmt::Counter { .. } | Fmt::FileName { .. }))))
}

/// The value and method of a level at position `idx` of the document.
pub fn value_at(doc: &Document, idx: usize, name: &str, level: u8) -> (u32, u8) {
    let mut vals = Values::new(doc);
    for e in doc.els.iter().take(idx) {
        if let El::Code(c) = e {
            vals.visit(c);
        }
    }
    vals.get(name, level)
}

/// A nested text (header, footer, note) of the code at `at`: its counter
/// and file name codes as the text they show, with the counters as they
/// are at `at`.
pub fn flatten_at(doc: &Document, at: usize, els: &[El]) -> Vec<El> {
    if !any(els) {
        return els.to_vec();
    }
    let mut vals = Values::new(doc);
    for e in doc.els.iter().take(at) {
        if let El::Code(c) = e {
            vals.visit(c);
        }
    }
    flatten_with(doc, &mut vals, els, &mut 0)
}

/// `els` with its codes of this module as text, from the values `vals`;
/// a note or header goes on from the values where it stands.
fn flatten_with(doc: &Document, vals: &mut Values, els: &[El], n: &mut usize) -> Vec<El> {
    flatten_some(doc, vals, els, n, true)
}

/// … `names`: the file name codes too (else they stay codes).
fn flatten_some(doc: &Document, vals: &mut Values, els: &[El], n: &mut usize, names: bool) -> Vec<El> {
    let mut out = Vec::with_capacity(els.len());
    for e in els {
        match e {
            El::Code(c @ Code::Fmt(Fmt::Counter { .. })) => {
                *n += 1;
                out.extend(vals.visit(c).unwrap_or_default().chars().map(El::Ch));
            }
            El::Code(Code::Fmt(Fmt::FileName { path })) if names => {
                *n += 1;
                out.extend(file_text(doc, *path).chars().map(El::Ch));
            }
            El::Code(Code::Note { kind, els }) => out.push(El::Code(Code::Note { kind: *kind, els: flatten_some(doc, &mut vals.clone(), els, n, names) })),
            El::Code(Code::HeadFoot { which, occ, els }) => out.push(El::Code(Code::HeadFoot { which: *which, occ: *occ, els: flatten_some(doc, &mut vals.clone(), els, n, names) })),
            El::Code(c) => {
                vals.visit(c);
                out.push(e.clone());
            }
            e => out.push(e.clone()),
        }
    }
    out
}

/// What a file format without these codes loses, one entry per code (in
/// notes and headers too): for the report of a writer.
pub fn losses(els: &[El]) -> Vec<&'static str> {
    let mut v = vec![];
    for e in els {
        match e {
            El::Code(Code::Fmt(Fmt::Counter { op: CountOp::Disp, .. })) => v.push("counters (written as the numbers they show)"),
            El::Code(Code::Fmt(Fmt::Counter { .. })) => v.push("counter settings (set, raise, lower, method)"),
            El::Code(Code::Fmt(Fmt::FileName { .. })) => v.push("file name codes (written as the name)"),
            El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) => v.extend(losses(els)),
            _ => {}
        }
    }
    v
}

/// The name of the document's file as a `[Filename]` code shows it.
pub fn file_text(doc: &Document, path: bool) -> String {
    file_text_of(&doc.file_path, path)
}

/// … of a file `p`.
pub fn file_text_of(p: &str, path: bool) -> String {
    if path {
        return p.to_string();
    }
    p.rsplit(['\\', '/']).next().unwrap_or(p).to_string()
}

/// The text a code of this module shows at element `i` (`shown` from
/// [`shown`] for the same text).
pub fn code_text(doc: &Document, shown: &HashMap<usize, String>, i: usize, c: &Code) -> Option<String> {
    match c {
        Code::Fmt(Fmt::Counter { op: CountOp::Disp, .. }) => Some(shown.get(&i).cloned().unwrap_or_default()),
        Code::Fmt(Fmt::FileName { path }) => Some(file_text(doc, *path)),
        _ => None,
    }
}

/// For a file format without such codes: the numbers and the file name as
/// plain text, the other counter codes left out.  Returns how many codes
/// were replaced or dropped.
/// For an export: a copy of the document with the counters as the text
/// they show (`names`: the file names too); None when it has none.
pub fn as_text(doc: &Document, names: bool) -> Option<Document> {
    if losses(&doc.els).is_empty() {
        return None;
    }
    let els = flatten_some(doc, &mut Values::new(doc), &doc.els, &mut 0, names);
    Some(Document { els, ..doc.clone() })
}

pub fn flatten(doc: &Document, els: &[El]) -> (Vec<El>, usize) {
    let mut n = 0;
    let out = flatten_with(doc, &mut Values::new(doc), els, &mut n);
    (out, n)
}

// ------------------------------------------------------------ the screens

/// Format, Other, Insert Filename.
pub fn filename_menu() -> Box<dyn Screen> {
    let mut m = MenuLine::new(&["Insert ~Filename", "Insert ~Path and Filename"], |wp, k| {
        wp.ed().insert_code(Code::Fmt(Fmt::FileName { path: k == 1 }));
        wp.after_edit();
        if wp.ed_ref().path.is_none() {
            wp.flash("The name appears when the document has been saved");
        }
        None
    });
    m.title62 = "Insert Filename".into();
    m
}

/// A row of the list: counter, level, system counter.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    name: String,
    level: u8,
    sys: bool,
}

#[derive(Default)]
struct Pending {
    method: Option<u8>,
    value: Option<u32>,
    /// a counter to stand on after a definition was made or changed
    go: Option<String>,
    search: Option<String>,
}

pub struct Counters {
    sel: usize,
    system: bool,
    inc: bool,
    dec: bool,
    disp: bool,
    p: Rc<RefCell<Pending>>,
    /// the 6.2 focus: the list (0), the items of `PLACES`, the buttons
    focus: dlg::Focus,
}

/// The places of the 6.2 box after the list, in the order Tab takes
/// them: the key each one acts with.
const PLACES: [char; 10] = ['1', '2', '3', '4', '5', '6', '7', '8', 'n', 's'];
/// (Increment & Display F8, OK, Cancel follow them)
const F8_AT: usize = PLACES.len() + 1;
const N_PLACES: usize = PLACES.len() + 4;

/// Format, Character, Counters.
pub fn screen(wp: &Wp) -> Box<dyn Screen> {
    Box::new(Counters::new(wp, None))
}

/// The same, standing on the counter of a code.
pub fn screen_at(wp: &Wp, name: &str, level: u8) -> Box<dyn Screen> {
    Box::new(Counters::new(wp, Some((name, level))))
}

/// The list, by name: a counter of one level is one row; one of more
/// levels a row of its name (level 0, acting on level 1) and one per level.
fn rows(doc: &Document, system: bool) -> Vec<Row> {
    let mut v = vec![];
    if system {
        v.extend(SYSTEM.iter().map(|s| Row { name: s.to_string(), level: 1, sys: true }));
    }
    for d in &doc.opts.counters {
        let n = d.methods.len().max(1);
        for l in if n > 1 { 0 } else { 1 }..=n {
            v.push(Row { name: d.name.clone(), level: l as u8, sys: false });
        }
    }
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.level.cmp(&b.level)));
    v
}

impl Counters {
    fn new(wp: &Wp, at: Option<(&str, u8)>) -> Counters {
        let mut c = Counters { sel: 0, system: false, inc: false, dec: false, disp: false, p: Rc::new(RefCell::new(Pending::default())), focus: dlg::Focus::new(0) };
        if let Some((name, level)) = at {
            c.system = system_idx(name).is_some();
            c.sel = rows(&wp.ed_ref().doc, c.system).iter().position(|r| r.name.eq_ignore_ascii_case(name) && r.level == level.max(1)).unwrap_or(0);
        }
        c
    }

    /// The row the list stands on (a counter's name: its level 1).
    fn row(&self, wp: &Wp) -> Option<Row> {
        rows(&wp.ed_ref().doc, self.system).get(self.sel).cloned().map(|r| Row { level: r.level.max(1), ..r })
    }

    /// What a definition form or a search left behind.
    fn settle(&mut self, wp: &Wp) {
        let (go, search) = {
            let mut p = self.p.borrow_mut();
            (p.go.take(), p.search.take())
        };
        let rs = rows(&wp.ed_ref().doc, self.system);
        if let Some(name) = go {
            self.sel = rs.iter().position(|r| r.name == name).unwrap_or(self.sel);
        }
        if let Some(s) = search {
            let s = s.to_lowercase();
            if let Some(k) = rs.iter().position(|r| r.name.to_lowercase().starts_with(&s)) {
                self.sel = k;
            }
        }
        self.sel = self.sel.min(rs.len().saturating_sub(1));
    }

    /// The codes of the choices made, at the cursor.
    fn apply(&self, wp: &mut Wp, row: &Row, method: Option<u8>, value: Option<u32>, inc: bool, dec: bool, disp: bool) {
        let mut codes = vec![];
        let mk = |op| El::Code(Code::Fmt(Fmt::Counter { name: row.name.clone(), level: row.level, op }));
        if let Some(m) = method {
            codes.push(mk(CountOp::Method(m)));
        }
        if let Some(v) = value {
            codes.push(mk(CountOp::Set(v)));
        }
        if inc {
            codes.push(mk(CountOp::Inc));
        }
        if dec {
            codes.push(mk(CountOp::Dec));
        }
        if disp {
            codes.push(mk(CountOp::Disp));
        }
        if !codes.is_empty() {
            wp.ed().insert_els(&codes);
            wp.after_edit();
        }
    }

    /// Can place `k` of the 6.2 box be chosen now (`cur`: the row the
    /// list stands on)?  The dim ones are passed over.
    fn place_on(k: usize, cur: Option<&Row>) -> bool {
        match k {
            2 | 3 => cur.is_some_and(|r| !r.sys),
            4..=8 | F8_AT => cur.is_some(),
            _ => true,
        }
    }

    /// What Enter or Space on place `k` does: the key of that place.
    fn place_key(k: usize) -> Option<Input> {
        match k {
            0 => None,
            k if k <= PLACES.len() => Some(Input::Char(PLACES[k - 1])),
            F8_AT => Some(Input::Func(Func::Underline)),
            k if k == F8_AT + 1 => Some(Input::Func(Func::Exit)),
            _ => Some(Input::Func(Func::Cancel)),
        }
    }

    fn no_counter(wp: &mut Wp) -> Outcome {
        wp.flash("Create a counter first (1), or list the system counters (S)");
        Outcome::Keep
    }
}

impl Screen for Counters {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.sel = n;
        self.focus = dlg::Focus::new(0);
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.settle(wp);
        let boxed = dlg::on();
        let row = self.row(wp);
        let n = rows(&wp.ed_ref().doc, self.system).len();
        if boxed {
            // the focus: Tab, Shift-Tab (and the arrows away from the
            // list) move it over the places that can be chosen; Enter or
            // Space acts on it (Enter on the list is OK)
            let list_keys = self.focus.at == 0 && matches!(i, Input::Func(Func::Up | Func::Down));
            if !list_keys && self.focus.key(i, N_PLACES) {
                let fwd = matches!(dlg::focus_step(i), Some(true));
                while !Self::place_on(self.focus.at, row.as_ref()) {
                    self.focus.at = dlg::step(self.focus.at, N_PLACES, fwd);
                }
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                if let Some(k) = Self::place_key(self.focus.at) {
                    return self.input(wp, &k);
                }
            }
        }
        let key = match i {
            Input::Char(c) => c.to_ascii_lowercase(),
            _ => '\0',
        };
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::Home | Func::PgUp) => self.sel = 0,
            Input::Func(Func::End | Func::PgDn) => self.sel = n.saturating_sub(1),
            Input::Func(Func::Enter | Func::Exit) => {
                let p = std::mem::take(&mut *self.p.borrow_mut());
                if let Some(r) = &row {
                    self.apply(wp, r, p.method, p.value, self.inc, self.dec, self.disp);
                }
                return Outcome::CloseAll;
            }
            // Increment & Display
            Input::Func(Func::Underline) => {
                let Some(r) = row else { return Self::no_counter(wp) };
                self.apply(wp, &r, None, None, true, false, true);
                return Outcome::CloseAll;
            }
            _ => {}
        }
        match key {
            '1' | 'c' => return Outcome::Push(def_form(wp, None, 1, self.p.clone())),
            '2' | 'e' => {
                let Some(r) = row else { return Self::no_counter(wp) };
                if r.sys {
                    wp.flash("A system counter has one level and keeps its name; 4 sets its method");
                    return Outcome::Keep;
                }
                let k = wp.ed_ref().doc.opts.counters.iter().position(|d| d.name == r.name);
                return Outcome::Push(def_form(wp, k, r.level, self.p.clone()));
            }
            '3' | 'd' => {
                let Some(r) = row else { return Self::no_counter(wp) };
                if r.sys {
                    wp.flash("A system counter cannot be deleted");
                    return Outcome::Keep;
                }
                return Outcome::Push(YesNo::new(&format!("Delete counter {}? ", r.name), false, move |wp, yes| {
                    if yes {
                        let e = wp.ed();
                        e.snapshot();
                        e.doc.opts.counters.retain(|d| d.name != r.name);
                        e.dirty();
                    }
                    None
                }));
            }
            '4' | 'm' => {
                if row.is_none() {
                    return Self::no_counter(wp);
                }
                let p = self.p.clone();
                let mut m = MenuLine::new(&["~Numbers", "Lower L~etter", "Upper ~Letter", "Lower R~oman", "Upper ~Roman"], move |_wp, k| {
                    p.borrow_mut().method = Some(k as u8);
                    None
                });
                m.title62 = "Set Method".into();
                return Outcome::Push(m);
            }
            '5' | 'v' => {
                let Some(r) = row else { return Self::no_counter(wp) };
                let e = wp.ed_ref();
                let cur = self.p.borrow().value.unwrap_or_else(|| value_at(&e.doc, e.cursor, &r.name, r.level).0);
                let p = self.p.clone();
                return Outcome::Push(Prompt::new("Set Value: ", &cur.to_string(), move |wp, s| {
                    match s.map(|s| s.trim().parse::<u32>()) {
                        Some(Ok(v)) => p.borrow_mut().value = Some(v),
                        Some(Err(_)) => wp.flash("The value is a whole number"),
                        None => {}
                    }
                    None
                }));
            }
            '6' | 'i' | '7' | 'r' | '8' | 'p' => {
                let Some(r) = row else { return Self::no_counter(wp) };
                let which = match key {
                    '6' | 'i' => 0,
                    '7' | 'r' => 1,
                    _ => 2,
                };
                if !boxed {
                    // the 5.1 look: the choice acts at once
                    let p = std::mem::take(&mut *self.p.borrow_mut());
                    self.apply(wp, &r, p.method, p.value, which == 0, which == 1, which == 2);
                    return Outcome::CloseAll;
                }
                match which {
                    0 => {
                        self.inc = !self.inc;
                        self.dec &= !self.inc;
                    }
                    1 => {
                        self.dec = !self.dec;
                        self.inc &= !self.dec;
                    }
                    _ => self.disp = !self.disp,
                }
            }
            's' => {
                // (on: the list starts at its first counter)
                let was = row;
                self.system = !self.system;
                let rs = rows(&wp.ed_ref().doc, self.system);
                self.sel = if self.system { 0 } else { was.and_then(|w| rs.iter().position(|r| *r == w)).unwrap_or(0) };
            }
            'n' => {
                let p = self.p.clone();
                return Outcome::Push(Prompt::new("Name Search: ", "", move |_wp, s| {
                    p.borrow_mut().search = s;
                    None
                }));
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let e = wp.ed_ref();
        let rs = rows(&e.doc, self.system);
        // (a definition form may just have closed)
        let (go, pm, pv) = {
            let p = self.p.borrow();
            (p.go.clone(), p.method, p.value)
        };
        let sel = go.and_then(|n| rs.iter().position(|r| r.name == n)).unwrap_or(self.sel).min(rs.len().saturating_sub(1));
        let cur = rs.get(sel);
        let (val, meth) = cur.map(|r| value_at(&e.doc, e.cursor, &r.name, r.level)).unwrap_or((1, 0));
        let (val, meth) = (pv.unwrap_or(val), pm.unwrap_or(meth));
        let label = |r: &Row| if r.level > 0 && rs.iter().any(|o| o.name == r.name && o.level == 0) { format!("   Level {}", r.level) } else { format!("{}{}", if r.sys { "." } else { " " }, r.name) };
        if !dlg::on() {
            let st = wp.theme.normal;
            g.clear(st);
            g.text(1, 0, "Counters", wp.theme.bold);
            g.text(40, 0, "Method", wp.strong());
            g.text(58, 0, "Value", wp.strong());
            let vis = g.rows.saturating_sub(6);
            let top = if sel >= vis { sel + 1 - vis } else { 0 };
            for (r, (k, row)) in rs.iter().enumerate().skip(top).take(vis).enumerate() {
                let y = 2 + r;
                let s = if k == sel { st.reverse() } else { st };
                g.fill_row(y, 1, 70.min(g.cols), ' ', s);
                g.text(2, y, &label(row), s);
                let (v, m) = value_at(&e.doc, e.cursor, &row.name, row.level);
                g.text(40, y, METHODS[(m as usize).min(4)], s);
                g.text(58, y, &num_text(v, m), s);
                wp.hit(y, 1, 70.min(g.cols), HitAction::Select(k));
            }
            if rs.is_empty() {
                g.text(2, 2, "No counters yet: 1 creates one, S lists the system counters", st);
            }
            let y = g.rows.saturating_sub(3);
            if pm.is_some() || pv.is_some() {
                g.text(1, y - 1, &format!("To be set with the next choice: method {}, value {}", METHODS[(meth as usize).min(4)], val), st);
            }
            let c = g.text_menu(0, y, "1 ~Create; 2 ~Edit; 3 ~Delete; 4 Set ~Method; 5 Set ~Value; 6 ~Increment; 7 Dec~rement;", st, wp.theme.bold);
            let _ = c;
            g.text_mn(0, y + 1, "~8 Dis~play in Document; ~System Counters; ~Name Search; F8 Increment & Display: ", st, wp.theme.bold);
            let e = g.text(78.min(g.cols.saturating_sub(2)), y + 1, "0", wp.theme.bold);
            g.cursor = Some((e.saturating_sub(1), y + 1));
            return;
        }
        let (w, h) = (64.min(g.cols), 20.min(g.rows.saturating_sub(2)));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Counters");
        let (lx, lw, vis) = (x + 2, 24, h.saturating_sub(9));
        dlg::inner(g, lx, y + 2, lw, vis + 2, "Counter");
        let top = if sel >= vis { sel + 1 - vis } else { 0 };
        for (r, (k, row)) in rs.iter().enumerate().skip(top).take(vis).enumerate() {
            let st = if k == sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(y + 3 + r, lx + 1, lx + lw - 1, ' ', st);
            g.text(lx + 1, y + 3 + r, &label(row).chars().take(lw - 2).collect::<String>(), st);
            wp.hit(y + 3 + r, lx + 1, lx + lw - 1, HitAction::Select(k));
        }
        let rx = lx + lw + 1;
        let rw = w.saturating_sub(lw + 5);
        dlg::inner(g, rx, y + 2, rw, 5, "Definition");
        // with no counter in the list only Create works; a system counter
        // cannot be edited or deleted
        let none = cur.is_none();
        let sys = cur.is_some_and(|r| r.sys);
        // (the item with the focus: its label in reverse)
        let f = |k: usize| self.focus.is(k);
        for (r, (key, l)) in [('1', "~Create..."), ('2', "~Edit..."), ('3', "~Delete")].into_iter().enumerate() {
            if r > 0 && (none || sys) {
                dlg::choice_off(g, rx + 2, y + 3 + r, key, l);
            } else {
                dlg::choice(wp, g, rx + 2, y + 3 + r, key, l, r == 0);
                if f(r + 1) {
                    dlg::label(g, rx + 5, y + 3 + r, l, true);
                }
            }
        }
        dlg::inner(g, rx, y + 7, rw, 7, "Value");
        let value_choice = |g: &mut Grid, row: usize, key: char, l: &str| {
            if none {
                dlg::choice_off(g, rx + 2, row, key, l)
            } else {
                let e = dlg::choice(wp, g, rx + 2, row, key, l, false);
                if f(PLACES.iter().position(|&p| p == key).map_or(0, |p| p + 1)) {
                    dlg::label(g, rx + 5, row, l, true);
                }
                e
            }
        };
        let c = value_choice(g, y + 8, '4', "Set ~Method");
        g.text(c + 2, y + 8, &format!("[{:<13}↕]", METHODS[(meth as usize).min(4)]), dlg::BOX);
        let c = value_choice(g, y + 9, '5', "Set ~Value");
        g.text(c + 4, y + 9, &val.to_string(), dlg::BOX);
        for (r, (key, l, on)) in [('6', "~Increment", self.inc), ('7', "Dec~rement", self.dec), ('8', "Dis~play in Document", self.disp)].into_iter().enumerate() {
            let row = y + 10 + r;
            let (st, mn) = if none { (dlg::dim(), dlg::dim()) } else { (dlg::BOX, dlg::MN) };
            let c = g.text(rx + 2, row, &format!("{key}."), mn);
            let c = g.text(c, row, if on { " [X] " } else { " [ ] " }, st);
            let e = if !none && f(6 + r) { dlg::label(g, c, row, l, true) } else { g.text_mn(c, row, l, st, mn) };
            if !none {
                wp.hit(row, rx + 2, e, HitAction::Input(Input::Char(key)));
            }
        }
        g.text(lx, y + 14, ". Denotes system counter", dlg::BOX);
        dlg::choice(wp, g, rx + 1, y + 14, 'N', "~Name Search", false);
        if f(9) {
            dlg::label(g, rx + 4, y + 14, "~Name Search", true);
        }
        let c = g.text(rx + 1, y + 15, "S.", dlg::MN);
        let c = g.text(c, y + 15, if self.system { " [X] " } else { " [ ] " }, dlg::BOX);
        let e2 = dlg::label(g, c, y + 15, "List ~System Counters", f(10));
        wp.hit(y + 15, rx + 1, e2, HitAction::Input(Input::Char('s')));
        let by = y + h - 2;
        dlg::button_hit(wp, g, x + 2, by, "Increment & Display F8", f(F8_AT), (!none).then_some(HitAction::Input(Input::Func(Func::Underline))));
        let b = dlg::ok_cancel(wp, g, x, w, by, f(F8_AT + 1), f(F8_AT + 2), Input::Func(Func::Exit)) + 8;
        g.cursor = Some(match self.focus.at {
            0 => (lx + 1, y + 3 + sel - top.min(sel)),
            k if k == F8_AT => (x + 3, by),
            k if k == F8_AT + 1 => (x + w - 19, by),
            k if k == F8_AT + 2 => (b + 3, by),
            k @ 1..=3 => (rx + 5, y + 2 + k),
            k @ 4..=8 => (rx + 5, y + 4 + k),
            9 => (rx + 4, y + 14),
            _ => (rx + 5, y + 15),
        });
    }
}

/// Create or Edit Counter Definition: 1 Name, 2 Levels, 3 Numbering
/// Method (of the level the list stood on).  Kept when the form is left
/// with anything but Cancel.
struct DefForm {
    form: Box<Form>,
    draft: Rc<RefCell<CounterDef>>,
    idx: Option<usize>,
    p: Rc<RefCell<Pending>>,
}

fn def_form(wp: &Wp, idx: Option<usize>, level: u8, p: Rc<RefCell<Pending>>) -> Box<dyn Screen> {
    let cur = idx.and_then(|k| wp.ed_ref().doc.opts.counters.get(k).cloned()).unwrap_or(CounterDef { name: String::new(), methods: vec![0] });
    let draft = Rc::new(RefCell::new(cur));
    let lv = (level.max(1) as usize - 1).min(MAX_LEVELS - 1);
    let (d1, d2, d3, d4, d5, d6) = (draft.clone(), draft.clone(), draft.clone(), draft.clone(), draft.clone(), draft.clone());
    let items = vec![
        Item {
            key: '1',
            labels: vec!["~Name"],
            value: Rc::new(move |_| vec![d1.borrow().name.clone()]),
            edit: Edit::Fields(Rc::new(move |wp, v| {
                let n = clean_name(&v[0]);
                if n.is_empty() || system_idx(&n).is_some() {
                    wp.flash("A counter needs a name of its own");
                } else {
                    d2.borrow_mut().name = n;
                }
            })),
        },
        Item {
            key: '2',
            labels: vec!["~Levels"],
            value: Rc::new(move |_| vec![d3.borrow().methods.len().to_string()]),
            edit: Edit::Fields(Rc::new(move |wp, v| match v[0].trim().parse::<usize>() {
                Ok(n) if (1..=MAX_LEVELS).contains(&n) => {
                    let mut d = d4.borrow_mut();
                    let last = d.methods.last().copied().unwrap_or(0);
                    d.methods.resize(n, last);
                }
                _ => wp.flash("A counter has 1 to 5 levels"),
            })),
        },
        Item {
            key: '3',
            labels: vec!["Numbering ~Method"],
            value: Rc::new(move |_| vec![METHODS[(d5.borrow().methods.get(lv).copied().unwrap_or(0) as usize).min(4)].to_string()]),
            edit: Edit::Choice(
                METHODS.to_vec(),
                Rc::new(move |_wp, k| {
                    let mut d = d6.borrow_mut();
                    let at = lv.min(d.methods.len().saturating_sub(1));
                    d.methods[at] = k as u8;
                }),
            ),
        },
    ];
    let mut form = Form::new(if idx.is_some() { "Edit Counter Definition" } else { "Create Counter Definition" }, items);
    // (5.1 has no such screen: a key that is no choice changes nothing)
    form.strays_kept = true;
    Box::new(DefForm { form, draft, idx, p })
}

impl Screen for DefForm {
    fn kind(&self) -> ScreenKind {
        self.form.kind()
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let busy = self.form.busy();
        let out = self.form.input(wp, i);
        if matches!(out, Outcome::Close | Outcome::CloseAll) && !busy {
            if !matches!(i, Input::Func(Func::Cancel | Func::Esc)) {
                let d = self.draft.borrow().clone();
                let e = wp.ed();
                let taken = e.doc.opts.counters.iter().enumerate().any(|(k, o)| Some(k) != self.idx && o.name.eq_ignore_ascii_case(&d.name));
                if d.name.is_empty() {
                    // nothing was named: nothing is made
                } else if taken {
                    wp.flash("There is a counter of this name already");
                } else {
                    e.snapshot();
                    match self.idx {
                        Some(k) if k < e.doc.opts.counters.len() => {
                            // the codes of a renamed counter follow it
                            let old = e.doc.opts.counters[k].name.clone();
                            if old != d.name {
                                for el in e.doc.els.iter_mut() {
                                    if let El::Code(Code::Fmt(Fmt::Counter { name, .. })) = el {
                                        if *name == old {
                                            *name = d.name.clone();
                                        }
                                    }
                                }
                            }
                            e.doc.opts.counters[k] = d.clone();
                        }
                        _ => e.doc.opts.counters.push(d.clone()),
                    }
                    e.dirty();
                    self.p.borrow_mut().go = Some(d.name);
                }
            }
            // (back to the list of counters, also from F7)
            return Outcome::Close;
        }
        out
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Func as F;

    fn c(name: &str, level: u8, op: CountOp) -> El {
        El::Code(Code::Fmt(Fmt::Counter { name: name.into(), level, op }))
    }

    fn text_screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for ch in s.chars() {
            wp.input(Input::Char(ch));
        }
    }

    /// Does the choice `label` on the screen have its number and letter
    /// marked (available), or is it all dim?
    fn marked(wp: &Wp, label: &str) -> bool {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        let (y, line) = rows.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label}"));
        let x = line[..line.find(label).unwrap()].chars().count();
        (x..x + label.chars().count()).any(|c| g.cells[y * g.cols + c].fg == crate::dlg::MN.fg)
    }

    fn new_wp(boxed: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxed);
        Wp::new(80, 25)
    }

    #[test]
    fn counter_numbers_in_every_method() {
        assert_eq!((0..5).map(|m| num_text(4, m)).collect::<Vec<_>>(), ["4", "d", "D", "iv", "IV"]);
        assert_eq!((num_text(27, 1), num_text(28, 2), num_text(0, 3)), ("aa".into(), "BB".into(), "0".into()));
    }

    #[test]
    fn counter_codes_set_raise_lower_and_show() {
        let mut d = Document::default();
        d.opts.counters.push(CounterDef { name: "Rule".into(), methods: vec![0, 1] });
        d.els = vec![
            c("Rule", 1, CountOp::Disp),
            c("Rule", 1, CountOp::Inc),
            c("Rule", 1, CountOp::Disp),
            c("Rule", 2, CountOp::Set(3)),
            c("Rule", 2, CountOp::Disp),
            c("Rule", 2, CountOp::Dec),
            c("Rule", 2, CountOp::Method(4)),
            c("Rule", 2, CountOp::Disp),
            c("rule", 1, CountOp::Disp),
        ];
        let s = shown(&d, &d.els);
        let got: Vec<&str> = [0, 2, 4, 7, 8].iter().map(|k| s[k].as_str()).collect();
        assert_eq!(got, ["1", "2", "c", "II", "2"]);
        assert_eq!(value_at(&d, 4, "Rule", 2), (3, 1));
        // names and the stream
        assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::Counter { name: "Rule".into(), level: 2, op: CountOp::Set(3) })), "[Count Set:Rule;Start Lev 2;3]");
        assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::Counter { name: "Rule".into(), level: 1, op: CountOp::Method(3) })), "[Count Meth:Rule;Lev 1;Lowercase Roman]");
        for e in &d.els {
            let El::Code(Code::Fmt(f)) = e else { panic!() };
            assert_eq!(Fmt::from_stream(&f.to_stream()).as_ref(), Some(f));
        }
        let o = crate::fmt::DocOpts::from_line(d.opts.to_line().strip_prefix("#opts|").unwrap());
        assert_eq!(o.counters, d.opts.counters);
    }

    #[test]
    fn counter_of_the_boxes_follows_the_boxes() {
        let mut d = Document::default();
        let fig = || El::Code(Code::GBox(Box::new(crate::gfx::GBox::new(crate::gfx::BoxKind::Figure))));
        d.els = vec![fig(), fig(), c("Figure Box", 1, CountOp::Disp), c("Figure Box", 1, CountOp::Set(7)), fig(), c("figure box", 1, CountOp::Disp), c("Table Box", 1, CountOp::Disp)];
        // (as 6.2 does it: the number the next box gets)
        let s = shown(&d, &d.els);
        assert_eq!((s[&2].as_str(), s[&5].as_str(), s[&6].as_str()), ("3", "8", "1"));
        // the box after [Count Set] has that number
        let l = crate::layout::layout(&d, &crate::layout::MonoMetrics);
        assert_eq!(l.boxes.iter().map(|b| b.num.clone()).collect::<Vec<_>>(), ["1", "2", "7"]);
    }

    #[test]
    fn counter_and_filename_show_in_the_text() {
        let mut d = Document::default();
        d.file_path = "C:\\WORK\\LETTER.WPD".into();
        d.els = vec![El::Ch('a'), c("n", 1, CountOp::Set(12)), c("n", 1, CountOp::Disp), El::Ch('b'), El::Code(Code::Fmt(Fmt::FileName { path: false })), El::Code(Code::Fmt(Fmt::FileName { path: true }))];
        let l = crate::layout::layout(&d, &crate::layout::MonoMetrics);
        let line: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
        assert_eq!(line, "a12bLETTER.WPDC:\\WORK\\LETTER.WPD");
        let (flat, n) = flatten(&d, &d.els);
        assert_eq!((Document { els: flat, ..Default::default() }.plain_text(0, usize::MAX), n), ("a12bLETTER.WPDC:\\WORK\\LETTER.WPD".to_string(), 4));
    }

    #[test]
    fn counters_box_of_6_2() {
        let mut wp = new_wp(true);
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "64");
        let s = text_screen(&wp);
        for w in ["═ Counters ═", "─Counter─", "─Definition─", "1.→Create...", "2. Edit...", "3. Delete", "─Value─", "4. Set Method  [Numbers      ↕]", "5. Set Value    1", "6. [ ] Increment", "7. [ ] Decrement", "8. [ ] Display in Document", ". Denotes system counter", "N. Name Search", "S. [ ] List System Counters", " Increment & Display F8 ", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // with no counter only Create (and the search and list) is available
        for (w, on) in [("1.→Create...", true), ("2. Edit...", false), ("3. Delete", false), ("4. Set Method", false), ("5. Set Value", false), ("6. [ ] Increment", false), ("7. [ ] Decrement", false), ("8. [ ] Display in Document", false), ("N. Name Search", true), ("S. [ ] List System Counters", true)] {
            assert_eq!(marked(&wp, w), on, "{w}");
        }
        // 1 Create: name, two levels, lower roman
        keys(&mut wp, "1");
        let s = text_screen(&wp);
        for w in ["═ Create Counter Definition ═", "1. Name", "2. Levels", "3. Numbering Method"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "1Part");
        wp.input(Input::Func(F::Enter));
        keys(&mut wp, "22");
        wp.input(Input::Func(F::Enter));
        wp.input(Input::Func(F::Exit));
        assert_eq!(wp.ed_ref().doc.opts.counters, vec![CounterDef { name: "Part".into(), methods: vec![0, 0] }]);
        let s = text_screen(&wp);
        assert!(s.contains(" Part") && s.contains("Level 2"), "{s}");
        assert!(["2. Edit...", "3. Delete", "4. Set Method", "5. Set Value", "6. [ ] Increment", "8. [ ] Display in Document"].iter().all(|w| marked(&wp, w)));
        // set the value, raise and show: three codes at OK
        keys(&mut wp, "5");
        keys(&mut wp, "4");
        wp.input(Input::Func(F::Enter));
        keys(&mut wp, "68");
        let s = text_screen(&wp);
        assert!(s.contains("5. Set Value    4") && s.contains("6. [X] Increment") && s.contains("8. [X] Display in Document"), "{s}");
        wp.input(Input::Func(F::Exit));
        // (6.2: F7 goes back to the box under it, Character Format, then Format)
        for _ in 0..2 {
            wp.input(Input::Func(F::Exit));
        }
        assert!(!wp.has_screens(), "{}", text_screen(&wp));
        assert_eq!(wp.ed_ref().doc.els, vec![c("Part", 1, CountOp::Set(4)), c("Part", 1, CountOp::Inc), c("Part", 1, CountOp::Disp)]);
        assert!(text_screen(&wp).lines().nth(1).unwrap_or("").trim_start().starts_with('5'), "{}", text_screen(&wp));
        // F8: Increment & Display of the system counter Figure Box
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "64s");
        assert!(text_screen(&wp).contains(".Equation Box") && text_screen(&wp).contains("S. [X] List System Counters"));
        // (by name, as 6.2 lists them)
        wp.input(Input::Func(F::Down));
        assert!(text_screen(&wp).contains(".Figure Box"));
        // a system counter: no Edit, no Delete
        assert!(!marked(&wp, "2. Edit...") && !marked(&wp, "3. Delete") && marked(&wp, "4. Set Method"));
        wp.input(Input::Func(F::Underline));
        let els = &wp.ed_ref().doc.els;
        assert_eq!(els[els.len() - 2..], [c("Figure Box", 1, CountOp::Inc), c("Figure Box", 1, CountOp::Disp)]);
        crate::dlg::set(false);
    }

    /// The ground of the first cell of `w` on the screen.
    fn bg_of(wp: &Wp, w: &str) -> crate::grid::Rgb {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        let (y, line) = rows.iter().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w}"));
        let x = line[..line.find(w).unwrap()].chars().count();
        g.cells[y * g.cols + x].bg
    }

    #[test]
    fn counters_box_has_a_focus_tab_moves() {
        let mut wp = new_wp(true);
        wp.ed().doc.opts.counters.push(CounterDef { name: "Part".into(), methods: vec![0] });
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "64");
        // the focus starts on the list; Tab to 6 Increment, Space ticks it
        for _ in 0..6 {
            wp.input(Input::Func(F::Tab));
        }
        assert_eq!(bg_of(&wp, "Increment"), crate::dlg::SEL.bg);
        keys(&mut wp, " ");
        assert!(text_screen(&wp).contains("6. [X] Increment"));
        // the letters still act wherever the focus is
        keys(&mut wp, "8");
        assert!(text_screen(&wp).contains("8. [X] Display in Document"));
        // Shift-Tab from the list goes round to Cancel, then OK
        for _ in 0..6 {
            wp.input(Input::Func(F::MarRel));
        }
        wp.input(Input::Func(F::MarRel));
        assert_eq!(bg_of(&wp, " Cancel "), crate::dlg::SEL.bg);
        wp.input(Input::Func(F::Up));
        assert_eq!(bg_of(&wp, " OK "), crate::dlg::SEL.bg);
        assert_ne!(bg_of(&wp, " Cancel "), crate::dlg::SEL.bg);
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.ed_ref().doc.els, vec![c("Part", 1, CountOp::Inc), c("Part", 1, CountOp::Disp)]);
        // Enter on Cancel: nothing
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "64");
        wp.input(Input::Func(F::MarRel));
        keys(&mut wp, "6");
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.ed_ref().doc.els.len(), 2);
        crate::dlg::set(false);
    }

    #[test]
    fn counters_and_filename_in_the_5_1_menus() {
        let mut wp = new_wp(false);
        wp.ed().doc.opts.counters.push(CounterDef { name: "Step".into(), methods: vec![2] });
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "4");
        let s = text_screen(&wp);
        assert!(s.contains("Counters") && s.contains("Insert Filename"), "{s}");
        keys(&mut wp, "n");
        let s = text_screen(&wp);
        assert!(s.contains("Counters") && s.contains("Step") && s.contains("Upper Letter"), "{s}");
        // 8 shows the counter at once
        keys(&mut wp, "8");
        assert_eq!(wp.ed_ref().doc.els, vec![c("Step", 1, CountOp::Disp)]);
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "4f2");
        assert_eq!(wp.ed_ref().doc.els.last(), Some(&El::Code(Code::Fmt(Fmt::FileName { path: true }))));
    }
}
