//! Button Bars (6.2: View, Button Bar Setup: Edit, Select, Options; Screen
//! Setup, Select Button Bar and Button Bar Options).  A bar is a list of
//! buttons; a button does a feature (a key of the program), an item of the
//! pull-down menus or a macro.  The built-in bar "Standard" is the default
//! and cannot be changed or deleted (Edit makes a copy of it); bars of
//! one's own are files `bars/<name>.bar` in the settings folder, a line per
//! button: `kind<TAB>label<TAB>what` (kind: feature, menu or macro).
//! The bar stands at the top, at the bottom, or at the left or right side;
//! a bar longer than its place scrolls with arrow buttons.

use crate::dlg;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::{MenuLine, Prompt, YesNo};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

/// Key codes of the buttons (a click); the last two scroll the bar.
pub const KEYS: u16 = 0xC400;
const BACK: usize = 0x1FE;
const FWD: usize = 0x1FF;

pub const BUILTIN: &str = "Standard";

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Feature(Func),
    /// A path of the pull-down menus, `View > Ruler`.
    Menu(String),
    Macro(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub label: String,
    pub act: Act,
}

/// Add Feature: the features a button can do.
pub const FEATURES: &[(&str, Func)] = &[
    ("Block", Func::Block),
    ("Bold", Func::Bold),
    ("Cancel", Func::Cancel),
    ("Center", Func::Center),
    ("Codes", Func::RevealCodes),
    ("Columns/Tables", Func::ColumnsTable),
    ("Date/Outline", Func::DateOutline),
    ("Exit", Func::Exit),
    ("Files", Func::List),
    ("Flush Right", Func::FlushRight),
    ("Font", Func::Font),
    ("Footnote", Func::Footnote),
    ("Format", Func::Format),
    ("Go To", Func::GoTo),
    ("Graphics", Func::Graphics),
    ("Hard Page", Func::HardPage),
    ("Help", Func::Help),
    ("Indent", Func::Indent),
    ("Indent Both Sides", Func::DblIndent),
    ("Macro", Func::Macro),
    ("Macro Record", Func::MacroDefine),
    ("Mark Text", Func::MarkText),
    ("Menu Bar", Func::MenuBar),
    ("Merge Codes", Func::MergeCodes),
    ("Merge/Sort", Func::MergeSort),
    ("Move", Func::Move),
    ("Print", Func::Print),
    ("Replace", Func::Replace),
    ("Retrieve", Func::Retrieve),
    ("Save", Func::Save),
    ("Screen", Func::Screen),
    ("Search", Func::SearchFwd),
    ("Search Backward", Func::SearchBack),
    ("Setup", Func::Setup),
    ("Shell", Func::Shell),
    ("Spell", Func::Spell),
    ("Style", Func::Style),
    ("Switch", Func::Switch),
    ("Tab Align", Func::TabAlign),
    ("Table", Func::ColumnsTable),
    ("Text In/Out", Func::TextInOut),
    ("Thesaurus", Func::Thesaurus),
    ("Underline", Func::Underline),
    ("Undo", Func::CtrlLetter('Z')),
];

fn feature_name(f: Func) -> Option<&'static str> {
    FEATURES.iter().find(|x| x.1 == f).map(|x| x.0)
}

fn feature(name: &str) -> Option<Func> {
    FEATURES.iter().find(|x| x.0.eq_ignore_ascii_case(name)).map(|x| x.1)
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Pos {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}
const POS: [(Pos, &str, &str); 4] = [(Pos::Top, "top", "~Top"), (Pos::Bottom, "bottom", "~Bottom"), (Pos::Left, "left", "~Left Side"), (Pos::Right, "right", "~Right Side")];

/// The settings: the bar in use (`""` = the built-in one), where it stands,
/// and its buttons (read from its file).
#[derive(Clone, Debug)]
pub struct Setup {
    pub name: String,
    pub pos: Pos,
    pub buttons: Vec<Button>,
}

impl Default for Setup {
    fn default() -> Self {
        Setup { name: String::new(), pos: Pos::Top, buttons: builtin() }
    }
}

impl Setup {
    /// A line of settings.txt; false if it is not one of ours.
    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        match k {
            "button_bar_name" => {
                self.name = v.to_string();
                self.buttons = if v.is_empty() { builtin() } else { load(v).unwrap_or_else(builtin) };
            }
            "button_bar_position" => self.pos = POS.iter().find(|p| p.1 == v).map_or(Pos::Top, |p| p.0),
            _ => return false,
        }
        true
    }

    pub fn save_kv(&self) -> String {
        let pos = POS.iter().find(|p| p.0 == self.pos).map_or("top", |p| p.1);
        format!("button_bar_name={}\nbutton_bar_position={pos}\n", self.name)
    }
}

/// The name of the bar in use, as Setup shows it.
pub fn name_shown(wp: &Wp) -> String {
    let n = &wp.settings.bars.name;
    if n.is_empty() { BUILTIN.to_string() } else { n.clone() }
}

/// The buttons of the built-in bar.
pub fn builtin() -> Vec<Button> {
    Wp::BUTTONS.iter().map(|(l, f)| Button { label: l.to_string(), act: Act::Feature(*f) }).collect()
}

fn dir() -> PathBuf {
    crate::settings::config_dir().join("bars")
}

fn file(name: &str) -> PathBuf {
    dir().join(format!("{name}.bar"))
}

/// The buttons in the text of a bar file.
pub fn parse(text: &str) -> Vec<Button> {
    let mut v = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let mut p = line.splitn(3, '\t');
        let (Some(kind), Some(label), Some(what)) = (p.next(), p.next(), p.next()) else { continue };
        let act = match kind.trim() {
            "feature" => match feature(what.trim()) {
                Some(f) => Act::Feature(f),
                None => continue,
            },
            "menu" => Act::Menu(what.trim().to_string()),
            "macro" => Act::Macro(what.trim().to_string()),
            _ => continue,
        };
        v.push(Button { label: label.trim().to_string(), act });
    }
    v
}

pub fn text(buttons: &[Button]) -> String {
    let mut t = String::from("# Blue Screen Writer 51 button bar: kind, label, what (separated by tabs)\n");
    for b in buttons {
        let (kind, what) = match &b.act {
            Act::Feature(f) => ("feature", feature_name(*f).unwrap_or("").to_string()),
            Act::Menu(p) => ("menu", p.clone()),
            Act::Macro(m) => ("macro", m.clone()),
        };
        t.push_str(&format!("{kind}\t{}\t{what}\n", b.label));
    }
    t
}

pub fn load(name: &str) -> Option<Vec<Button>> {
    std::fs::read_to_string(file(name)).ok().map(|t| parse(&t))
}

pub fn save(name: &str, buttons: &[Button]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir())?;
    std::fs::write(file(name), text(buttons))
}

/// The names of the bars of one's own, sorted.
pub fn own() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir())
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let p = e.path();
                    let bar = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bar"));
                    p.file_stem().filter(|_| bar).map(|n| n.to_string_lossy().into_owned())
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|n| n.to_lowercase());
    v
}

// ------------------------------------------------------------ on the screen

thread_local! {
    /// The first button shown when the bar is longer than its place.
    static OFFSET: Cell<usize> = const { Cell::new(0) };
}

const BAR: Style = Style::new(pal::BLACK, pal::LGRAY);
/// (the buttons stand side by side in two shades)
const BTNS: [Style; 2] = [Style::new(pal::BLACK, pal::CYAN), Style::new(pal::BLACK, pal::LCYAN)];
/// (on the black-and-white screen: white and dark grey)
const MONO_BTNS: [Style; 2] = [Style::new(pal::BLACK, pal::WHITE), Style::new(pal::WHITE, pal::DGRAY)];

fn btn_style(wp: &Wp, k: usize) -> Style {
    if crate::mono::on(wp) { MONO_BTNS[k % 2] } else { BTNS[k % 2] }
}

/// Where the bar stands now; None = not shown.  At the bottom or a side
/// only on the plain text screen: in Reveal Codes, Page Mode and framed
/// windows it stands at the top.
pub fn place(wp: &Wp) -> Option<Pos> {
    if !wp.settings.button_bar || wp.split.is_some() {
        return None;
    }
    let p = wp.settings.bars.pos;
    if p != Pos::Top && (wp.ed_ref().reveal || crate::pagemode::on(wp) || crate::frames::framed_now(wp) || wp.rows < 8 || wp.cols < 40) {
        return Some(Pos::Top);
    }
    Some(p)
}

pub fn top_rows(wp: &Wp) -> usize {
    usize::from(place(wp) == Some(Pos::Top))
}

pub fn bottom_rows(wp: &Wp) -> usize {
    usize::from(place(wp) == Some(Pos::Bottom))
}

/// Columns a bar at a side takes from the document window.
pub fn side_cols(wp: &Wp) -> usize {
    match place(wp) {
        Some(Pos::Left | Pos::Right) => {
            let w = wp.settings.bars.buttons.iter().map(|b| b.label.chars().count()).max().unwrap_or(4) + 2;
            w.clamp(8, 14)
        }
        _ => 0,
    }
}

/// First screen column of the document window.
pub fn doc_x(wp: &Wp) -> usize {
    if place(wp) == Some(Pos::Left) { side_cols(wp) } else { 0 }
}

fn key(k: usize) -> HitAction {
    HitAction::Input(Input::Func(Func::Other(KEYS + k as u16)))
}

/// The bar on a row (at the top or the bottom).
pub fn draw_row(wp: &Wp, g: &mut Grid, row: usize) {
    if row >= g.rows {
        return;
    }
    g.fill_row(row, 0, g.cols, ' ', BAR);
    let b = &wp.settings.bars.buttons;
    let need = 1 + b.iter().map(|x| x.label.chars().count() + 2).sum::<usize>();
    let scroll = need > g.cols && g.cols > 4;
    let off = if scroll { OFFSET.with(|o| o.get()).min(b.len().saturating_sub(1)) } else { 0 };
    let end = if scroll { g.cols - 1 } else { g.cols };
    let mut c = 1;
    for (k, btn) in b.iter().enumerate().skip(off) {
        if c + btn.label.chars().count() + 2 > end {
            break;
        }
        let e = g.text(c, row, &format!(" {} ", btn.label), btn_style(wp, k));
        wp.hit(row, c, e, key(k));
        c = e;
    }
    if scroll {
        g.put(0, row, '◄', BAR);
        g.put(g.cols - 1, row, '►', BAR);
        wp.hit(row, 0, 1, key(BACK));
        wp.hit(row, g.cols - 1, g.cols, key(FWD));
    }
}

/// The bar at a side of the document window, rows `top` to `top + rows`.
pub fn draw_side(wp: &Wp, g: &mut Grid, top: usize, rows: usize) {
    let w = side_cols(wp);
    if w == 0 || rows == 0 {
        return;
    }
    let x = if place(wp) == Some(Pos::Left) { 0 } else { g.cols - w };
    for r in top..(top + rows).min(g.rows) {
        g.fill_row(r, x, x + w, ' ', BAR);
    }
    let b = &wp.settings.bars.buttons;
    let scroll = b.len() > rows && rows >= 3;
    let off = if scroll { OFFSET.with(|o| o.get()).min(b.len().saturating_sub(1)) } else { 0 };
    let (mut r, end) = if scroll { (top + 1, top + rows - 1) } else { (top, top + rows) };
    for (k, btn) in b.iter().enumerate().skip(off) {
        if r >= end || r >= g.rows {
            break;
        }
        let label: String = btn.label.chars().take(w - 2).collect();
        g.fill_row(r, x, x + w, ' ', btn_style(wp, k));
        g.text(x + 1, r, &label, btn_style(wp, k));
        wp.hit(r, x, x + w, key(k));
        r += 1;
    }
    if scroll {
        g.put(x + w / 2, top, '▲', BAR);
        g.put(x + w / 2, top + rows - 1, '▼', BAR);
        wp.hit(top, x, x + w, key(BACK));
        wp.hit(top + rows - 1, x, x + w, key(FWD));
    }
}

/// The document window beside a bar at a side: drawn as a narrower screen
/// and set in its place.  Returns the cursor.
pub fn draw_doc_beside(wp: &Wp, g: &mut Grid, top: usize, rows: usize) -> Option<(usize, usize)> {
    let (x, w) = (doc_x(wp), wp.doc_cols());
    let mut sub = Grid::new(w, top + rows, wp.theme.normal);
    let n0 = wp.hits.borrow().len();
    let cur = wp.draw_doc(&mut sub, wp.cur, top, rows, true);
    for h in wp.hits.borrow_mut().iter_mut().skip(n0) {
        (h.c0, h.c1) = (h.c0 + x, h.c1 + x);
    }
    for r in top..(top + rows).min(g.rows) {
        for c in 0..w.min(g.cols.saturating_sub(x)) {
            if let Some(cell) = sub.get(c, r) {
                g.cells[r * g.cols + x + c] = *cell;
            }
        }
    }
    cur.map(|(c, r)| (c + x, r))
}

/// A click on a button (its key code); false if the code is not ours.
pub fn handle(wp: &mut Wp, code: u16) -> bool {
    if !(KEYS..KEYS + 0x200).contains(&code) {
        return false;
    }
    let n = wp.settings.bars.buttons.len();
    match (code - KEYS) as usize {
        BACK => OFFSET.with(|o| o.set(o.get().min(n.saturating_sub(1)).saturating_sub(1))),
        FWD => OFFSET.with(|o| o.set((o.get() + 1).min(n.saturating_sub(1)))),
        k => {
            if let Some(b) = wp.settings.bars.buttons.get(k).cloned() {
                press(wp, &b);
            }
        }
    }
    true
}

/// What a button does.
pub fn press(wp: &mut Wp, b: &Button) {
    match &b.act {
        Act::Feature(f) => wp.input(Input::Func(*f)),
        Act::Menu(p) => {
            if !crate::menubar::run_path(wp, p) {
                wp.flash(&format!("ERROR: the menu item {p} cannot be chosen now"));
            }
        }
        Act::Macro(m) => crate::macros::run_named(wp, m),
    }
}

// ------------------------------------------------------------ setup

/// A name for a new bar, or what is wrong with it.
fn check_name(name: &str, old: Option<&str>) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("ERROR: a button bar needs a name".into());
    }
    if n.chars().count() > 30 || n.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|', '\t']) || n.starts_with('.') {
        return Err("ERROR: up to 30 letters, digits and spaces, no \\ / : * ? \" < > |".into());
    }
    let taken = n.eq_ignore_ascii_case(BUILTIN) || own().iter().any(|o| o.eq_ignore_ascii_case(n) && Some(o.as_str()) != old);
    if taken {
        return Err(format!("ERROR: there is a button bar named {n} already"));
    }
    Ok(n.to_string())
}

/// A new bar of one's own with `buttons`.
fn make(wp: &mut Wp, name: &str, buttons: &[Button]) -> Option<String> {
    let r = check_name(name, None).and_then(|n| save(&n, buttons).map(|_| n).map_err(|e| format!("ERROR: cannot save the button bar — {e}")));
    r.map_err(|e| wp.flash(&e)).ok()
}

/// Use the bar `name` (`""`: the built-in one) and show it.
pub fn select(wp: &mut Wp, name: &str) {
    let buttons = if name.is_empty() { builtin() } else { load(name).unwrap_or_default() };
    OFFSET.with(|o| o.set(0));
    crate::setup::change(wp, |s| {
        s.bars.name = name.to_string();
        s.bars.buttons = buttons;
        s.button_bar = true;
    });
}

/// Edit the bar `name` (a copy is made of the built-in one first).
fn edit_screen(wp: &Wp, name: &str) -> Box<dyn Screen> {
    let _ = wp;
    if name.is_empty() {
        return Prompt::new("The built-in bar is copied first. Name of the copy:", &format!("{BUILTIN} (own)"), |wp, s| {
            let n = make(wp, &s?, &builtin())?;
            select(wp, &n);
            Some(BarEdit::open(&n))
        });
    }
    BarEdit::open(name)
}

/// View, Button Bar Setup, Edit: the bar in use.
pub fn edit_in_use(wp: &mut Wp) {
    let n = wp.settings.bars.name.clone();
    let s = edit_screen(wp, &n);
    wp.push(s);
}

pub fn select_screen() -> Box<dyn Screen> {
    Box::new(BarList { sel: None, search: None, focus: dlg::Focus::new(0) })
}

/// View, Button Bar Setup, Select.
pub fn open_select(wp: &mut Wp) {
    wp.push(select_screen());
}

/// View, Button Bar Setup, Options.
pub fn open_options(wp: &mut Wp) {
    let s = options_screen(wp);
    wp.push(s);
}

pub fn options_screen(wp: &Wp) -> Box<dyn Screen> {
    if dlg::on() {
        return Box::new(Options { pos: wp.settings.bars.pos, focus: dlg::Focus::new(POS.len()) });
    }
    let items: Vec<&str> = POS.iter().map(|p| p.2).collect();
    MenuLine::new(&items, |wp, k| {
        if let Some(p) = POS.get(k) {
            crate::setup::change(wp, |s| s.bars.pos = p.0);
        }
        None
    })
    .prefix("Button Bar Position: ")
}

/// Setup, Display (5.1 interface, from 6.x): Button Bar Setup.
pub fn setup_menu51() -> Box<dyn Screen> {
    MenuLine::new(&["~Edit", "~Select", "~Options"], |wp, k| match k {
        0 => Some(edit_screen(wp, &wp.settings.bars.name.clone())),
        1 => Some(select_screen()),
        2 => Some(options_screen(wp)),
        _ => None,
    })
    .prefix("Button Bar: ")
}

/// A list with the bar on one entry and a Name Search, drawn as a 6.2 box
/// or a full 5.1 screen: the rows, the choices and what they do; the
/// choices of `off` are not available now (dim in the box).
#[allow(clippy::too_many_arguments)]
fn draw_list(wp: &Wp, g: &mut Grid, title: &str, rows: &[String], k: usize, choices: &[(char, &str)], off: &[char], search: Option<&str>, footer: &str, focus: dlg::Focus) {
    if !dlg::on() {
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, title, st);
        let vis = g.rows.saturating_sub(5).max(1);
        let top = if k >= vis { k + 1 - vis } else { 0 };
        for (r, (i, row)) in rows.iter().enumerate().skip(top).take(vis).enumerate() {
            let s = if i == k { st.reverse() } else { st };
            g.fill_row(2 + r, 1, 70.min(g.cols), ' ', s);
            g.text(2, 2 + r, row, s);
            wp.hit(2 + r, 1, 70, HitAction::Select(LIST_HIT + i));
        }
        let fr = g.rows - 1;
        let mut c = 0;
        for (n, (key, label)) in choices.iter().enumerate() {
            let c0 = c;
            c = g.text(c, fr, &format!("{key} {}", label.replace('~', "").trim_end_matches("...")), st);
            wp.hit(fr, c0, c, HitAction::Input(Input::Char(key.to_ascii_lowercase())));
            c = g.text(c, fr, if n + 1 < choices.len() { "; " } else { footer }, st);
        }
        g.cursor = Some((c.saturating_sub(1), fr));
        if let Some(s) = search {
            g.fill_row(fr, 0, g.cols, ' ', st);
            let c = g.text(0, fr, "Name Search: ", st);
            g.cursor = Some((g.text(c, fr, s, st), fr));
        }
        return;
    }
    let (w, h) = (66.min(g.cols), 18.min(g.rows));
    let (x, y) = dlg::place(g, w, h);
    dlg::frame(g, x, y, w, h, title);
    let (lx, lw, lh) = (x + 2, 40, h.saturating_sub(5));
    dlg::inner(g, lx, y + 2, lw, lh, "Button Bars");
    let vis = lh.saturating_sub(2);
    let top = if k >= vis { k + 1 - vis } else { 0 };
    for (r, (i, row)) in rows.iter().enumerate().skip(top).take(vis).enumerate() {
        let st = if i == k { dlg::SEL } else { dlg::BOX };
        g.fill_row(y + 3 + r, lx + 1, lx + lw - 1, ' ', st);
        g.text(lx + 2, y + 3 + r, &row.chars().take(lw - 4).collect::<String>(), st);
        wp.hit(y + 3 + r, lx + 1, lx + lw - 1, HitAction::Select(LIST_HIT + i));
    }
    for (n, (key, label)) in choices.iter().enumerate() {
        if off.contains(key) {
            dlg::choice_off(g, lx + lw + 2, y + 3 + n, *key, label);
        } else {
            dlg::choice(wp, g, lx + lw + 2, y + 3 + n, *key, label, n == 0);
            if focus.is(1 + n) {
                dlg::label(g, lx + lw + 5, y + 3 + n, label, true);
            }
        }
    }
    let ok = 1 + choices.len();
    let bx = dlg::button(wp, g, x + w - 20, y + h - 2, "OK", focus.is(ok), Input::Func(Func::Exit));
    dlg::button(wp, g, bx + 2, y + h - 2, "Cancel", focus.is(ok + 1), Input::Func(Func::Cancel));
    g.cursor = Some(match focus.at {
        0 => (lx + 2, y + 3 + k - top),
        n if n < ok => (lx + lw + 5, y + 2 + n),
        n if n == ok => (x + w - 19, y + h - 2),
        _ => (bx + 3, y + h - 2),
    });
    if let Some(s) = search {
        let c = g.text(x + 3, y + h - 2, "Name Search: ", dlg::BOX);
        g.cursor = Some((g.text(c, y + h - 2, s, dlg::BOX), y + h - 2));
    }
}

const LIST_HIT: usize = 100;

/// Tab, Shift-Tab and the arrows in a box of 6.2 whose place 0 is a list
/// (`n` places in all): while the list has the focus Up and Down are its
/// own.  True: the focus moved.
fn ring_key(focus: &mut dlg::Focus, i: &Input, n: usize) -> bool {
    if !dlg::on() || (focus.at == 0 && matches!(i, Input::Func(Func::Up | Func::Down))) {
        return false;
    }
    focus.key(i, n)
}

/// Enter or Space on place `at` of a box whose places are the list, the
/// `keys` of its choices, OK and Cancel: the key that does the same
/// (`None`: the key as it is).
fn ring_act(i: &Input, at: usize, keys: &[char]) -> Option<Input> {
    if !dlg::on() || !matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
        return None;
    }
    let a = match at {
        0 => Input::Func(Func::Enter),
        k if k <= keys.len() => Input::Char(keys[k - 1]),
        k if k == keys.len() + 1 => Input::Func(Func::Exit),
        _ => Input::Func(Func::Cancel),
    };
    (a != *i).then_some(a)
}

/// Name Search typing in a list; Some = the key was for it.
fn search_key(search: &mut Option<String>, sel: &mut Option<usize>, names: &[String], i: &Input) -> Option<Outcome> {
    let s = search.as_mut()?;
    match i {
        Input::Char(c) => {
            s.push(*c);
            let low = s.to_lowercase();
            if let Some(p) = names.iter().position(|n| n.to_lowercase().starts_with(&low)).or_else(|| names.iter().position(|n| n.to_lowercase().contains(&low))) {
                *sel = Some(p);
            }
        }
        Input::Func(Func::Backspace) => {
            s.pop();
        }
        Input::Func(Func::Enter | Func::Cancel | Func::Esc) => *search = None,
        _ => {
            *search = None;
            return None;
        }
    }
    Some(Outcome::Keep)
}

/// Select Button Bar: the list of bars with Select, Create, Edit, Delete
/// and Rename.
pub struct BarList {
    sel: Option<usize>,
    search: Option<String>,
    /// the focus of the 6.2 box: the list, the six choices, OK, Cancel
    focus: dlg::Focus,
}

const LIST_KEYS: [char; 6] = ['1', '2', '3', '4', '5', 'n'];

impl BarList {
    /// The bars: name in settings (`""` built-in) and name shown.
    fn entries() -> Vec<(String, String)> {
        let mut v = vec![(String::new(), format!("[{BUILTIN}]"))];
        v.extend(own().into_iter().map(|n| (n.clone(), n)));
        v
    }

    fn sel(&self, wp: &Wp, list: &[(String, String)]) -> usize {
        self.sel.unwrap_or_else(|| list.iter().position(|e| e.0 == wp.settings.bars.name).unwrap_or(0)).min(list.len() - 1)
    }

    fn act(&mut self, wp: &mut Wp, key: char) -> Outcome {
        let list = Self::entries();
        let name = list[self.sel(wp, &list)].0.clone();
        let own = !name.is_empty();
        match key {
            '1' | 's' => {
                select(wp, &name);
                Outcome::Close
            }
            '2' | 'c' => {
                self.sel = None;
                Outcome::Push(Prompt::new("Button Bar name:", "", |wp, s| {
                    let n = make(wp, &s?, &[])?;
                    select(wp, &n);
                    Some(BarEdit::open(&n))
                }))
            }
            '3' | 'e' => {
                self.sel = None;
                if own {
                    select(wp, &name);
                }
                Outcome::Push(edit_screen(wp, &name))
            }
            '4' | 'd' if own => Outcome::Push(YesNo::new(&format!("Delete the button bar {name}?"), false, move |wp, yes| {
                if yes {
                    let _ = std::fs::remove_file(file(&name));
                    if wp.settings.bars.name == name {
                        select(wp, "");
                    }
                }
                None
            })),
            '5' | 'r' if own => Outcome::Push(Prompt::new("New name:", &name.clone(), move |wp, s| {
                let n = match check_name(&s?, Some(&name)) {
                    Ok(n) => n,
                    Err(e) => {
                        wp.flash(&e);
                        return None;
                    }
                };
                if let Err(e) = std::fs::rename(file(&name), file(&n)) {
                    wp.flash(&format!("ERROR: cannot rename the button bar — {e}"));
                } else if wp.settings.bars.name == name {
                    crate::setup::change(wp, |s| s.bars.name = n);
                }
                None
            })),
            '4' | 'd' | '5' | 'r' => {
                wp.flash("ERROR: the built-in button bar cannot be deleted or renamed");
                Outcome::Keep
            }
            'n' => {
                self.search = Some(String::new());
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }
}

impl Screen for BarList {
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = Some(n - LIST_HIT);
        if double { self.act(wp, '1') } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let list = Self::entries();
        let names: Vec<String> = list.iter().map(|e| e.1.trim_start_matches('[').to_string()).collect();
        if let Some(o) = search_key(&mut self.search, &mut self.sel, &names, i) {
            return o;
        }
        if ring_key(&mut self.focus, i, LIST_KEYS.len() + 3) {
            return Outcome::Keep;
        }
        let i = &ring_act(i, self.focus.at, &LIST_KEYS).unwrap_or_else(|| i.clone());
        let k = self.sel(wp, &list);
        match i {
            Input::Func(Func::Up) => self.sel = Some(k.saturating_sub(1)),
            Input::Func(Func::Down) => self.sel = Some((k + 1).min(list.len() - 1)),
            Input::Func(Func::Home | Func::PgUp) => self.sel = Some(0),
            Input::Func(Func::End | Func::PgDn) => self.sel = Some(list.len() - 1),
            // (Enter and OK select, as 6.2's default choice; F7 of 5.1 leaves the menus)
            Input::Func(Func::Enter) => return self.act(wp, '1'),
            Input::Func(Func::Exit) => {
                let o = self.act(wp, '1');
                return if dlg::on() { o } else { Outcome::CloseAll };
            }
            Input::Func(Func::Cancel | Func::Esc) | Input::Char('0') => return Outcome::Close,
            Input::Char(c) => return self.act(wp, c.to_ascii_lowercase()),
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let list = Self::entries();
        let k = self.sel(wp, &list);
        let rows: Vec<String> = list.iter().map(|e| if e.0 == wp.settings.bars.name { format!("{}  *", e.1) } else { e.1.clone() }).collect();
        let choices = [('1', "~Select"), ('2', "~Create..."), ('3', "~Edit..."), ('4', "~Delete"), ('5', "~Rename..."), ('N', "~Name Search")];
        let title = if dlg::on() { "Select Button Bar" } else { "Button Bar Setup: Select" };
        // the built-in bar cannot be deleted or renamed
        let off: &[char] = if list[k].0.is_empty() { &['4', '5'] } else { &[] };
        draw_list(wp, g, title, &rows, k, &choices, off, self.search.as_deref(), ": 1", self.focus);
    }
}

/// Edit Button Bar: the buttons of a bar, with Add Menu Item, Add Feature,
/// Add Macro, Delete Button and Move Button.  OK (F7) saves it, Cancel
/// leaves it as it was.
pub struct BarEdit {
    name: String,
    work: Rc<RefCell<Vec<Button>>>,
    sel: Rc<Cell<usize>>,
    moving: bool,
    /// the focus of the 6.2 box: the list, the five choices, OK, Cancel
    focus: dlg::Focus,
}

const EDIT_KEYS: [char; 5] = ['1', '2', '3', '4', '5'];

impl BarEdit {
    pub fn open(name: &str) -> Box<dyn Screen> {
        let work = load(name).unwrap_or_default();
        Box::new(BarEdit { name: name.to_string(), work: Rc::new(RefCell::new(work)), sel: Rc::new(Cell::new(0)), moving: false, focus: dlg::Focus::new(0) })
    }

    fn save(&self, wp: &mut Wp) {
        let w = self.work.borrow().clone();
        if let Err(e) = save(&self.name, &w) {
            wp.flash(&format!("ERROR: cannot save the button bar — {e}"));
        } else if wp.settings.bars.name == self.name {
            crate::setup::change(wp, |s| s.bars.buttons = w);
        }
    }
}

impl Screen for BarEdit {
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.sel.set(n - LIST_HIT);
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if !self.moving {
            if ring_key(&mut self.focus, i, EDIT_KEYS.len() + 3) {
                return Outcome::Keep;
            }
            if let Some(a) = ring_act(i, self.focus.at, &EDIT_KEYS) {
                return self.input(wp, &a);
            }
        }
        let n = self.work.borrow().len();
        let k = self.sel.get().min(n.saturating_sub(1));
        let to = match i {
            Input::Func(Func::Up) => Some(k.saturating_sub(1)),
            Input::Func(Func::Down) => Some((k + 1).min(n.saturating_sub(1))),
            Input::Func(Func::Home) => Some(0),
            Input::Func(Func::End) => Some(n.saturating_sub(1)),
            _ => None,
        };
        if let Some(to) = to {
            if self.moving && n > 0 {
                let b = self.work.borrow_mut().remove(k);
                self.work.borrow_mut().insert(to, b);
            }
            self.sel.set(to);
            return Outcome::Keep;
        }
        if self.moving {
            if matches!(i, Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc)) || *i == Input::Char('5') || *i == Input::Char('m') {
                self.moving = false;
            }
            return Outcome::Keep;
        }
        let Input::Char(c) = i else {
            return match i {
                Input::Func(Func::Enter | Func::Exit) => {
                    self.save(wp);
                    if *i == Input::Func(Func::Exit) && !dlg::on() { Outcome::CloseAll } else { Outcome::Close }
                }
                Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
                _ => Outcome::Keep,
            };
        };
        match c.to_ascii_lowercase() {
            '1' | 'e' => {
                let paths = crate::menubar::item_paths();
                let (work, sel) = (self.work.clone(), self.sel.clone());
                Outcome::Push(Pick::open("Add Menu Item", paths.clone(), move |_wp, k| {
                    let p = paths[k].clone();
                    let label = p.rsplit(" > ").next().unwrap_or(&p).to_string();
                    insert(&work, &sel, Button { label, act: Act::Menu(p) });
                }))
            }
            '2' | 'f' => {
                let (work, sel) = (self.work.clone(), self.sel.clone());
                Outcome::Push(Pick::open("Add Feature", FEATURES.iter().map(|f| f.0.to_string()).collect(), move |_wp, k| {
                    let (label, f) = FEATURES[k];
                    insert(&work, &sel, Button { label: label.into(), act: Act::Feature(f) });
                }))
            }
            '3' | 'c' => {
                let (work, sel) = (self.work.clone(), self.sel.clone());
                Outcome::Push(crate::fileprompt::FilePrompt::new(Prompt::new("Macro:", "", move |_wp, s| {
                    let s = s?;
                    let m = s.trim();
                    if !m.is_empty() {
                        let label = m.rsplit(['\\', '/']).next().unwrap_or(m);
                        let label = label.strip_suffix(".wpm").or_else(|| label.strip_suffix(".WPM")).unwrap_or(label);
                        insert(&work, &sel, Button { label: label.into(), act: Act::Macro(m.into()) });
                    }
                    None
                }), "bbar_macro"))
            }
            '4' | 'd' => {
                if n > 0 {
                    self.work.borrow_mut().remove(k);
                    self.sel.set(k.min(n.saturating_sub(2)));
                }
                Outcome::Keep
            }
            '5' | 'm' => {
                self.moving = n > 1;
                Outcome::Keep
            }
            '0' if !dlg::on() => {
                self.save(wp);
                Outcome::Close
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let w = self.work.borrow();
        let k = self.sel.get().min(w.len().saturating_sub(1));
        let rows: Vec<String> = w
            .iter()
            .map(|b| {
                let what = match &b.act {
                    Act::Feature(f) => format!("Feature {}", feature_name(*f).unwrap_or("")),
                    Act::Menu(p) => format!("Menu {p}"),
                    Act::Macro(m) => format!("Macro {m}"),
                };
                format!("{:<14}{what}", b.label.chars().take(13).collect::<String>())
            })
            .collect();
        let choices = [('1', "Add M~enu Item..."), ('2', "Add ~Feature..."), ('3', "Add Ma~cro..."), ('4', "~Delete Button"), ('5', "~Move Button")];
        let title = if dlg::on() { format!("Edit Button Bar - {}", self.name) } else { format!("Button Bar Setup: Edit  {}", self.name) };
        if dlg::on() {
            let (bw, bh) = (78.min(g.cols), 18.min(g.rows));
            let (x, y) = dlg::place(g, bw, bh);
            dlg::frame(g, x, y, bw, bh, &title);
            let (lx, lw, lh) = (x + 2, 52, bh.saturating_sub(5));
            dlg::inner(g, lx, y + 2, lw, lh, "Buttons");
            let vis = lh.saturating_sub(2);
            let top = if k >= vis { k + 1 - vis } else { 0 };
            for (r, (i, row)) in rows.iter().enumerate().skip(top).take(vis).enumerate() {
                let st = if i == k { dlg::SEL } else { dlg::BOX };
                g.fill_row(y + 3 + r, lx + 1, lx + lw - 1, ' ', st);
                g.text(lx + 2, y + 3 + r, &row.chars().take(lw - 4).collect::<String>(), st);
                wp.hit(y + 3 + r, lx + 1, lx + lw - 1, HitAction::Select(LIST_HIT + i));
            }
            if rows.is_empty() {
                g.text(lx + 2, y + 3, "(no buttons yet)", dlg::BOX);
            }
            let at = self.focus.at;
            for (n, (key, label)) in choices.iter().enumerate() {
                // Delete needs a button, Move two
                if (*key == '4' && rows.is_empty()) || (*key == '5' && rows.len() < 2) {
                    dlg::choice_off(g, lx + lw + 2, y + 3 + n, *key, label);
                } else {
                    dlg::choice(wp, g, lx + lw + 2, y + 3 + n, *key, label, false);
                    if at == 1 + n {
                        dlg::label(g, lx + lw + 5, y + 3 + n, label, true);
                    }
                }
            }
            if self.moving {
                g.text(x + 3, y + bh - 2, "Move with the arrows, Enter when done", dlg::MN);
            }
            let ok = 1 + choices.len();
            let bx = dlg::button(wp, g, x + bw - 20, y + bh - 2, "OK", at == 0 || at == ok, Input::Func(Func::Exit));
            dlg::button(wp, g, bx + 2, y + bh - 2, "Cancel", at == ok + 1, Input::Func(Func::Cancel));
            g.cursor = Some(match at {
                0 => (lx + 2, y + 3 + k - top),
                n if n < ok => (lx + lw + 5, y + 2 + n),
                n if n == ok => (x + bw - 19, y + bh - 2),
                _ => (bx + 3, y + bh - 2),
            });
            return;
        }
        draw_list(wp, g, &title, &rows, k, &choices, &[], None, ": 0", self.focus);
        if rows.is_empty() {
            g.text(2, 2, "(no buttons yet)", wp.theme.normal);
        }
        if self.moving {
            let fr = g.rows - 1;
            g.fill_row(fr, 0, g.cols, ' ', wp.theme.normal);
            g.text(0, fr, "Move with the arrows, Enter when done", wp.theme.normal);
        } else {
            let fr = g.rows - 2;
            g.text(0, fr, "F7 saves the bar; Cancel leaves it as it was", wp.theme.normal);
        }
    }
}

fn insert(work: &Rc<RefCell<Vec<Button>>>, sel: &Rc<Cell<usize>>, b: Button) {
    let mut w = work.borrow_mut();
    let at = if w.is_empty() { 0 } else { (sel.get() + 1).min(w.len()) };
    w.insert(at, b);
    sel.set(at);
}

/// A list to choose one entry of (the menu items, the features): the
/// letters typed find an entry.
pub struct Pick {
    title: &'static str,
    items: Vec<String>,
    sel: usize,
    find: String,
    done: Option<Box<dyn FnOnce(&mut Wp, usize)>>,
    /// the focus of the 6.2 box: the list, OK, Cancel
    focus: dlg::Focus,
}

impl Pick {
    fn open(title: &'static str, items: Vec<String>, done: impl FnOnce(&mut Wp, usize) + 'static) -> Box<dyn Screen> {
        Box::new(Pick { title, items, sel: 0, find: String::new(), done: Some(Box::new(done)), focus: dlg::Focus::new(0) })
    }

    fn take(&mut self, wp: &mut Wp) -> Outcome {
        if let (Some(f), true) = (self.done.take(), self.sel < self.items.len()) {
            f(wp, self.sel);
        }
        Outcome::Close
    }
}

impl Screen for Pick {
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n - LIST_HIT;
        if double { self.take(wp) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if ring_key(&mut self.focus, i, 3) {
            return Outcome::Keep;
        }
        if dlg::on() && self.focus.at > 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            return if self.focus.at == 1 { self.take(wp) } else { Outcome::Close };
        }
        let last = self.items.len().saturating_sub(1);
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(last),
            Input::Func(Func::PgUp) => self.sel = self.sel.saturating_sub(10),
            Input::Func(Func::PgDn) => self.sel = (self.sel + 10).min(last),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = last,
            Input::Func(Func::Enter | Func::Exit) => return self.take(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Backspace) => {
                self.find.pop();
            }
            Input::Char(c) => {
                self.find.push(*c);
                let low = self.find.to_lowercase();
                let hit = self.items.iter().position(|n| n.to_lowercase().starts_with(&low)).or_else(|| self.items.iter().position(|n| n.to_lowercase().contains(&low)));
                if let Some(p) = hit {
                    self.sel = p;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (st, sel_st) = if dlg::on() { (dlg::BOX, dlg::SEL) } else { (wp.theme.normal, wp.theme.normal.reverse()) };
        let (x, y, w, h) = if dlg::on() {
            let (w, h) = (64.min(g.cols), 21.min(g.rows));
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, self.title);
            dlg::inner(g, x + 2, y + 2, w.saturating_sub(4), h.saturating_sub(6), "");
            (x + 3, y + 3, w - 6, h - 8)
        } else {
            g.clear(st);
            g.text(0, 0, &format!("Button Bar Setup: {}", self.title), st);
            (1, 2, g.cols - 2, g.rows - 4)
        };
        let top = if self.sel >= h { self.sel + 1 - h } else { 0 };
        for (r, (i, it)) in self.items.iter().enumerate().skip(top).take(h).enumerate() {
            let s = if i == self.sel { sel_st } else { st };
            g.fill_row(y + r, x, x + w, ' ', s);
            g.text(x + 1, y + r, &it.chars().take(w - 2).collect::<String>(), s);
            wp.hit(y + r, x, x + w, HitAction::Select(LIST_HIT + i));
        }
        let fr = if dlg::on() { y + h + 1 } else { g.rows - 1 };
        let c = g.text(if dlg::on() { x } else { 0 }, fr, "Type to find: ", st);
        let e = g.text(c, fr, &self.find, st);
        g.cursor = Some((e, fr));
        if dlg::on() {
            let bx = dlg::button(wp, g, x + w - 18, fr + 1, "OK", !self.focus.is(2), Input::Func(Func::Enter));
            dlg::button(wp, g, bx + 2, fr + 1, "Cancel", self.focus.is(2), Input::Func(Func::Cancel));
            match self.focus.at {
                1 => g.cursor = Some((x + w - 17, fr + 1)),
                2 => g.cursor = Some((bx + 3, fr + 1)),
                _ => {}
            }
        } else {
            g.text(40, fr, "Enter chooses; Cancel goes back", st);
        }
    }
}

/// Button Bar Options (6.2 box): where the bar stands.  The buttons show
/// their text: pictures have no meaning on a text screen.
pub struct Options {
    pos: Pos,
    /// the focus: the four positions, OK, Cancel
    focus: dlg::Focus,
}

impl Screen for Options {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.focus.key(i, POS.len() + 2) {
            return Outcome::Keep;
        }
        // Enter or Space: the position with the focus, OK or Cancel
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            match self.focus.at {
                k if k < POS.len() => {
                    self.pos = POS[k].0;
                    return Outcome::Keep;
                }
                k if k > POS.len() => return Outcome::Close,
                _ => return self.input(wp, &Input::Func(Func::Exit)),
            }
        }
        match i {
            Input::Char(c @ '1'..='4') => self.pos = POS[(*c as u8 - b'1') as usize].0,
            Input::Char(c) => {
                if let Some(p) = POS.iter().find(|p| dlg::mnemonic(p.2) == Some(c.to_ascii_lowercase())) {
                    self.pos = p.0;
                }
            }
            Input::Func(Func::Enter | Func::Exit) => {
                let p = self.pos;
                OFFSET.with(|o| o.set(0));
                crate::setup::change(wp, |s| s.bars.pos = p);
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (55.min(g.cols), 11.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Button Bar Options");
        dlg::inner(g, x + 2, y + 2, 22, 6, "Position");
        for (k, (p, _, label)) in POS.iter().enumerate() {
            let c = g.text(x + 3, y + 3 + k, &format!("{}. ", k + 1), dlg::MN);
            let e = g.text(c, y + 3 + k, &format!("({}) ", if *p == self.pos { '■' } else { ' ' }), dlg::BOX);
            let e = dlg::label(g, e, y + 3 + k, label, self.focus.is(k));
            wp.hit(y + 3 + k, x + 3, e, HitAction::Input(Input::Char((b'1' + k as u8) as char)));
        }
        dlg::inner(g, x + 25, y + 2, 28, 6, "Style");
        g.text(x + 27, y + 3, "Text Only", dlg::BOX);
        g.text(x + 27, y + 5, "(the buttons show their", dlg::BOX);
        g.text(x + 27, y + 6, "names)", dlg::BOX);
        let n = POS.len();
        let bx = dlg::button(wp, g, x + w - 20, y + h - 2, "OK", self.focus.at <= n, Input::Func(Func::Exit));
        dlg::button(wp, g, bx + 2, y + h - 2, "Cancel", self.focus.is(n + 1), Input::Func(Func::Cancel));
        g.cursor = Some(match self.focus.at {
            k if k < n => (x + 10, y + 3 + k),
            k if k == n => (x + w - 19, y + h - 2),
            _ => (bx + 3, y + h - 2),
        });
    }
}

#[cfg(test)]
#[path = "bbar_tests.rs"]
mod tests;
