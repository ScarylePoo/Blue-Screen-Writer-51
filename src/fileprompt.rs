//! The file-name prompts of the 6.2 interface, one piece for all of them:
//! the box with the field (its `↓` opens the names given there before),
//! `File List... F5` (Select List, then the simple File List: arrows and
//! Name Search pick a file, Enter on a directory lists it, Use as Pattern
//! puts the name back into the field) and `QuickList... F6`.  What is
//! chosen in those lists comes back to the box underneath through
//! `Screen::take_file`.  In the 5.1 interface F5 at a file prompt is List
//! Files, as in 5.1; the prompt itself stays as it was.

use crate::dlg;
use crate::grid::{Grid, Style};
use crate::keys::{Func, Input};
use crate::open62::{Field, drop_list, list_move};
use crate::screens::Prompt;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::path::{Path, PathBuf};

// ------------------------------------------------------------ the lists

/// The names given before at prompts of `kind`, most recent first.
pub fn history(wp: &Wp, kind: &str) -> Vec<String> {
    wp.settings.ext.names(kind)
}

/// Put `s` at the front of the list of `kind` (and keep it in the settings).
pub fn remember(wp: &mut Wp, kind: &str, s: &str) {
    let s = s.trim();
    let list = wp.settings.ext.names_mut(kind);
    if s.is_empty() || list.first().map(String::as_str) == Some(s) {
        return;
    }
    list.retain(|x| x != s);
    list.insert(0, s.to_string());
    list.truncate(crate::recent::MAX);
    if !cfg!(test) {
        let _ = wp.settings.save();
    }
}

// ------------------------------------------------------------ pasting

/// A path as it was copied: without the quotation marks Explorer's "Copy
/// as path" puts around it, and the blanks at its ends.
fn bare(s: &str) -> Option<String> {
    let s = s.trim();
    let s = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s).trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// What Shift-Ins and Ctrl-V paste where a file name is typed: the first
/// line of the clipboard (else of the block last moved or copied).
pub fn paste_name(wp: &Wp) -> Option<String> {
    bare(&crate::screens::paste_line(wp, false)?)
}

/// The same, of the clipboard alone (the fields of the 6.2 boxes).
pub fn clip_name() -> Option<String> {
    bare(&crate::screens::first_line(&crate::clipboard::get_text()?, false)?)
}

/// `input`, what the key `ki` means: Ctrl-V, Compose in the text of 5.1,
/// is Paste where a file name is typed (`Screen::pastes`), unless the
/// keyboard in use gives the key a meaning of its own.
pub fn ctrl_v(wp: &Wp, ki: crate::keys::KeyIn, input: Input) -> Input {
    let own = wp.keyboard.as_ref().is_some_and(|kb| kb.action(ki).is_some());
    let v = matches!(ki.k, crate::keys::K::Char('v' | 'V')) && ki.m.ctrl && !ki.m.alt;
    if v && !own && input == Input::Func(Func::Compose) && wp.screens.last().is_some_and(|s| s.pastes()) {
        return Input::Func(Func::Other(crate::clipboard::CLIP_PASTE));
    }
    input
}

// ------------------------------------------------- labels with key names

/// Is `k` the name of a key (`F5`, `Shft+F1`, `Alt+F4`)?
fn is_key(k: &str) -> bool {
    let k = ["Shft+", "Ctrl+", "Alt+"].iter().fold(k, |k, p| k.trim_start_matches(p));
    k.len() >= 2 && k.starts_with('F') && k[1..].chars().all(|c| c.is_ascii_digit())
}

/// A label whose key name at the end (`QuickList... F6`) is bright like its
/// letter, as 6.2 shows the keys that can be used.  Returns the column behind it.
pub fn text_keys(g: &mut Grid, x: usize, y: usize, label: &str, st: Style, mn: Style) -> usize {
    match label.rfind(' ').filter(|&i| is_key(&label[i + 1..])) {
        Some(i) => {
            let e = g.text_mn(x, y, &label[..=i], st, mn);
            g.text(e, y, &label[i + 1..], mn)
        }
        None => g.text_mn(x, y, label, st, mn),
    }
}

/// A button with a key name, `QuickList... F6`: in Black & White between
/// parentheses, `(QuickList... F6)`, as 6.2 shows it there; the key bright.
/// `key` None: not available now, dim (no parentheses, nothing bright).
/// It takes the label and a cell at each side; returns the column behind.
pub fn key_button(wp: &Wp, g: &mut Grid, x: usize, y: usize, label: &str, key: Option<Input>) -> usize {
    key_button_focus(wp, g, x, y, label, key, false)
}

/// As `key_button`; `focused`: the button has the focus (in reverse).
pub fn key_button_focus(wp: &Wp, g: &mut Grid, x: usize, y: usize, label: &str, key: Option<Input>, focused: bool) -> usize {
    let w = dlg::width(label);
    let Some(key) = key else {
        let d = dlg::dim();
        g.text_mn(x + 1, y, label, d, d);
        return x + w + 2;
    };
    if dlg::parens() {
        g.put(x, y, '(', dlg::BOX);
        g.put(x + w + 1, y, ')', dlg::BOX);
    }
    if focused {
        if !dlg::parens() {
            g.put(x, y, ' ', dlg::SEL);
            g.put(x + w + 1, y, ' ', dlg::SEL);
        }
        text_keys(g, x + 1, y, label, dlg::SEL, dlg::SEL);
    } else {
        text_keys(g, x + 1, y, label, dlg::BOX, dlg::MN);
    }
    wp.hit(y, x, x + w + 2, HitAction::Input(key));
    x + w + 2
}

// ------------------------------------------- handing a name back

/// Give the name chosen in a list to the screen under it (the one that asks
/// for a file); the list itself closes.  False: nothing under it asks.
pub fn give(wp: &mut Wp, path: &str, select: bool) -> bool {
    if !wp.screens.last().is_some_and(|s| s.takes_file()) {
        return false;
    }
    let mut below = wp.screens.pop().unwrap();
    match below.take_file(wp, path, select) {
        Outcome::Keep => wp.screens.push(below),
        Outcome::Close => {}
        Outcome::CloseAll => wp.close_menus(),
        Outcome::Replace(n) => wp.screens.push(n),
        Outcome::Push(n) => {
            wp.screens.push(below);
            wp.screens.push(n);
        }
    }
    true
}

/// QuickList (Select, Use as Pattern) opened from a screen that asks for a
/// file: `back` (the screen it returns to) or the screen under it takes
/// the name.  None: QuickList does what it does on its own.
pub fn hand_back(wp: &mut Wp, back: &mut Option<Box<dyn Screen>>, path: &str, select: bool) -> Option<Outcome> {
    if let Some(mut b) = back.take() {
        if !b.takes_file() {
            *back = Some(b);
            return None;
        }
        return Some(match b.take_file(wp, path, select) {
            Outcome::Keep => Outcome::Replace(b),
            other => other,
        });
    }
    give(wp, path, select).then_some(Outcome::Close)
}

/// Where File List starts for what is in a field: its directory and
/// pattern, else `dir` (or the current directory) with `pattern`.
pub fn list_spec(wp: &Wp, text: &str, dir: Option<&Path>, pattern: &str) -> String {
    let t = text.trim();
    let base = dir.map(Path::to_path_buf).unwrap_or_else(|| wp.cwd.clone());
    if t.is_empty() {
        return base.join(pattern).display().to_string();
    }
    let p = crate::filelist::normalize(&wp.resolve_path(t));
    if t.contains(['*', '?']) {
        return p.display().to_string();
    }
    if p.is_dir() {
        return p.join(pattern).display().to_string();
    }
    let parent = if t.contains(['\\', '/', ':']) { p.parent().map(Path::to_path_buf).unwrap_or(base) } else { base };
    parent.join(pattern).display().to_string()
}

// ------------------------------------------------------- the prompt

/// A prompt for a file (or macro) name: in the 6.2 interface a box with
/// the field, its list of the names given before, File List and QuickList;
/// in the 5.1 interface the prompt of 5.1, where F5 is List Files (and the
/// macro prompts keep Up and Down for the names given before).
pub struct FilePrompt {
    inner: Box<Prompt>,
    kind: String,
    title: String,
    /// the label of the field in the 6.2 box (else the prompt's)
    label62: Option<String>,
    k: Option<usize>,
    /// (6.2 interface) the list is open
    open: bool,
    /// where File List starts while the field names no folder, and with what
    dir: Option<PathBuf>,
    pattern: String,
    /// (6.2 interface) the place with the focus: the field, File List,
    /// QuickList, OK, Cancel
    focus: dlg::Focus,
}

/// The places of the file prompt box after its field.
const FP_PLACES: usize = 5;

impl FilePrompt {
    /// `kind` names the list of names given before (`macro_played` and
    /// `macro_edited` are those of the macro prompts).
    pub fn new(mut inner: Box<Prompt>, kind: &str) -> Box<FilePrompt> {
        inner.file = true;
        let title = inner.label.trim().trim_end_matches(':').to_string();
        Box::new(FilePrompt { inner, kind: kind.to_string(), title, label62: None, k: None, open: false, dir: None, pattern: "*.*".into(), focus: dlg::Focus::new(0) })
    }
    /// The label of the field in the 6.2 box (`Filename:`).
    pub fn label62(mut self: Box<Self>, l: &str) -> Box<Self> {
        self.label62 = Some(l.to_string());
        self
    }
    /// The title of the 6.2 box (`Play Macro`); else the label.
    pub fn title(mut self: Box<Self>, t: &str) -> Box<Self> {
        self.title = t.to_string();
        self
    }
    /// File List starts in `dir`, listing `pattern` (`*.WPM`).
    pub fn files(mut self: Box<Self>, dir: Option<PathBuf>, pattern: &str) -> Box<Self> {
        self.dir = dir;
        self.pattern = pattern.to_string();
        self
    }

    fn text(&self) -> String {
        self.inner.text.iter().collect()
    }

    fn set_text(&mut self, s: &str) {
        self.inner.text = s.chars().collect();
        self.inner.pos = self.inner.text.len();
        self.inner.first_key = true;
        self.inner.replace_on_type = true;
    }

    fn show(&mut self, list: &[String]) {
        let s = self.k.and_then(|k| list.get(k).cloned()).unwrap_or_default();
        self.set_text(&s);
    }

    fn spec(&self, wp: &Wp) -> String {
        list_spec(wp, &self.text(), self.dir.as_deref(), &self.pattern)
    }

    /// Enter: the name is kept for the list, then the prompt does its work.
    fn finish(&mut self, wp: &mut Wp) -> Outcome {
        let s = self.text();
        // (the macro prompts keep their names their own way)
        if !self.kind.starts_with("macro_") {
            remember(wp, &self.kind, &s);
        }
        self.inner.input(wp, &Input::Func(Func::Enter))
    }

    /// (the box: where it stands and where its field is)
    fn geometry(g: &Grid, label: &str) -> (usize, usize, usize, usize, usize, usize) {
        let w = 76.min(g.cols.saturating_sub(2)).max(40);
        let h = 7;
        let (x, y) = dlg::place(g, w, h);
        let fx = x + 5 + dlg::width(label) + 1;
        let fw = (x + w).saturating_sub(fx + 2).max(6);
        (x, y, w, h, fx, fw)
    }
}

impl Screen for FilePrompt {
    fn kind(&self) -> ScreenKind {
        self.inner.kind()
    }
    fn take_text(&mut self, s: &str) -> bool {
        self.open = false;
        self.inner.take_text(s)
    }
    fn pastes(&self) -> bool {
        true
    }
    fn takes_file(&self) -> bool {
        true
    }
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        self.open = false;
        self.set_text(path);
        if !select {
            self.inner.first_key = false;
            return Outcome::Keep;
        }
        // Select on a directory (or a pattern): its files
        let p = wp.resolve_path(path);
        if path.contains(['*', '?']) || p.is_dir() {
            let spec = list_spec(wp, path, None, &self.pattern);
            return Outcome::Push(FileListBox::open(wp, &spec));
        }
        self.finish(wp)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        let list = history(wp, &self.kind);
        if self.open && n < list.len() {
            self.k = Some(n);
            self.show(&list);
            self.open = false;
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let list = history(wp, &self.kind);
        let n = list.len();
        if !crate::dlg::on() {
            // 5.1: F5 is List Files (the prompt gives way to it)
            if matches!(i, Input::Func(Func::List)) {
                return Outcome::Replace(crate::filelist::dir_prompt(&self.spec(wp)));
            }
            // Space before anything is typed (measured in 5.1): at an empty
            // name it leaves (as Cancel); on "(Screen)" of Sort it takes it
            // (as Enter); and Ctrl-F9 there takes "(Screen)" away
            let screen = self.inner.first_key && self.inner.text.iter().collect::<String>() == "(Screen)";
            match i {
                Input::Char(' ') if self.inner.text.is_empty() => return self.inner.input(wp, &Input::Func(Func::Cancel)),
                Input::Char(' ') if screen => return self.inner.input(wp, &Input::Func(Func::Enter)),
                Input::Func(Func::MergeSort) if screen => {
                    self.inner.text.clear();
                    self.inner.pos = 0;
                    return Outcome::Keep;
                }
                _ => {}
            }
            // the macro prompts: Up and Down put the names given before into the prompt
            if n > 0 && self.kind.starts_with("macro_") {
                match i {
                    Input::Func(Func::Up) => self.k = Some(self.k.map_or(0, |k| (k + 1) % n)),
                    Input::Func(Func::Down) => self.k = self.k.and_then(|k| k.checked_sub(1)),
                    _ => return self.inner.input(wp, i),
                }
                self.show(&list);
                return Outcome::Keep;
            }
            return self.inner.input(wp, i);
        }
        if self.open {
            match i {
                Input::Func(Func::Down) => {
                    self.k = Some(self.k.map_or(0, |k| (k + 1).min(n.saturating_sub(1))));
                    self.show(&list);
                }
                Input::Func(Func::Up) => {
                    self.k = self.k.map(|k| k.saturating_sub(1));
                    self.show(&list);
                }
                // the name chosen goes to the field; Enter once more uses it
                Input::Func(Func::Enter | Func::Cancel | Func::Esc | Func::Exit) => self.open = false,
                _ => {
                    self.open = false;
                    return self.input(wp, i);
                }
            }
            return Outcome::Keep;
        }
        // the focus: Tab and Shift-Tab (the arrows too away from the
        // field); Enter or Space on a button presses it
        if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || self.focus.at != 0 && dlg::focus_step(i).is_some() {
            self.focus.key(i, FP_PLACES);
            return Outcome::Keep;
        }
        if self.focus.at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            let k = match self.focus.at {
                1 => Func::List,
                2 => Func::Bold,
                3 => Func::Enter,
                _ => Func::Cancel,
            };
            self.focus.at = 0;
            return self.input(wp, &Input::Func(k));
        }
        match i {
            Input::Func(Func::Down) => {
                if n == 0 {
                    return Outcome::Keep;
                }
                if self.k.is_none() {
                    self.k = Some(0);
                }
                self.open = true;
                self.show(&list);
                Outcome::Keep
            }
            Input::Func(Func::Up) => Outcome::Keep,
            Input::Func(Func::List) => Outcome::Push(SelectList::open(wp, &self.spec(wp))),
            Input::Func(Func::Bold) => {
                let (dir, _) = crate::filelist::split_pattern(Path::new(&self.spec(wp)));
                Outcome::Push(crate::quickfinder::quicklist(None, dir))
            }
            Input::Func(Func::Enter | Func::Exit) => self.finish(wp),
            // (as in 6.2: typing goes nowhere while the focus is on a button)
            _ if self.focus.at != 0 && crate::open62::types_into_field(i) => Outcome::Keep,
            _ => self.inner.input(wp, i),
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if !crate::dlg::on() {
            self.inner.draw(wp, g);
            if self.kind.starts_with("macro_") && self.k.is_none() && self.inner.text.is_empty() && !history(wp, &self.kind).is_empty() && crate::dlg::extras() {
                let hint = "(\u{2191} = macros used before)";
                g.text(g.cols.saturating_sub(hint.chars().count() + 1), g.rows - 1, hint, wp.theme.normal);
            }
            // (a save that failed: the error in the place of the prompt until
            // the next key or for its time, as in 5.1)
            if let Some((m, _)) = wp.passing_message().filter(|(m, _)| self.kind == "save" && m.starts_with("ERROR")) {
                let row = g.rows - 1;
                g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
                wp.hits.borrow_mut().retain(|h| h.row != row);
                g.text(0, row, m, wp.strong());
                g.cursor = None;
            }
            return;
        }
        let list = history(wp, &self.kind);
        let label = self.label62.as_ref().unwrap_or(&self.inner.label);
        let (x, y, w, h, fx, fw) = Self::geometry(g, label);
        dlg::frame(g, x, y, w, h, &self.title);
        // the field, in its box, with the arrow of its list
        dlg::inner(g, fx, y + 1, fw, 3, "");
        let lab = if label.contains('~') { label.clone() } else { format!("~{label}") };
        g.text_mn(x + 4, y + 2, &lab, dlg::BOX, dlg::MN);
        let avail = fw.saturating_sub(5).max(1);
        let start = self.inner.pos.saturating_sub(avail);
        let s: String = self.inner.text[start..].iter().take(avail).collect();
        g.text(fx + 2, y + 2, &s, dlg::BOX);
        g.put(fx + fw - 2, y + 2, '↓', if list.is_empty() { dlg::dim() } else { dlg::BOX });
        wp.hit(y + 2, fx + fw - 3, fx + fw - 1, HitAction::Input(Input::Func(Func::Down)));
        // the buttons
        let by = y + h - 2;
        let f = self.focus;
        let e = key_button_focus(wp, g, x + 2, by, "File List... F5", Some(Input::Func(Func::List)), f.is(1));
        key_button_focus(wp, g, e + 3, by, "QuickList... F6", Some(Input::Func(Func::Bold)), f.is(2));
        // (OK is what Enter does in the field; a click on it is OK wherever the focus is)
        let b = dlg::ok_cancel(wp, g, x, w, by, f.is(0) || f.is(3), f.is(4), Input::Func(Func::Exit)) + 8;
        g.cursor = Some(match f.at {
            1 => (x + 3, by),
            2 => (e + 4, by),
            3 => (x + w - 19, by),
            4 => (b + 3, by),
            _ => (fx + 2 + self.inner.pos - start, y + 2),
        });
        if self.open {
            drop_list(wp, g, fx, y + 3, fw, &list, self.k.unwrap_or(0), 0);
        }
    }
}

// ------------------------------------------------------- Select List

/// `File List... F5` of a box that asks for a file: the box Select List
/// (directory and pattern, `spec` suggested), then File List.  Push it over
/// the box; the box takes the name chosen with `Screen::take_file`.
pub fn select_list(wp: &Wp, spec: &str) -> Box<dyn Screen> {
    SelectList::open(wp, spec)
}

/// F5 at a file prompt: the directory and pattern to list.
struct SelectList {
    field: Field,
    list: Vec<String>,
    open: Option<usize>,
    /// the place with the focus: the field, OK, Cancel
    focus: dlg::Focus,
}

impl SelectList {
    fn open(wp: &Wp, spec: &str) -> Box<dyn Screen> {
        Box::new(SelectList { field: Field::new(spec), list: history(wp, "select_list"), open: None, focus: dlg::Focus::new(0) })
    }
}

impl Screen for SelectList {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn pastes(&self) -> bool {
        true
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if self.open.is_some() && n < self.list.len() {
            self.field.set(&self.list[n]);
            self.open = None;
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(sel) = &mut self.open {
            match i {
                Input::Func(Func::Enter | Func::Exit) => {
                    let s = self.list[*sel].clone();
                    self.field.set(&s);
                    self.open = None;
                }
                Input::Func(Func::Cancel | Func::Esc) => self.open = None,
                _ => {
                    list_move(sel, self.list.len(), i);
                }
            }
            return Outcome::Keep;
        }
        // the focus: Tab and Shift-Tab (the arrows too away from the field)
        if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || self.focus.at != 0 && dlg::focus_step(i).is_some() {
            self.focus.key(i, 3);
            return Outcome::Keep;
        }
        if self.focus.at == 2 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            return Outcome::Close;
        }
        let i = if self.focus.at == 1 && *i == Input::Char(' ') { &Input::Func(Func::Enter) } else { i };
        match i {
            Input::Func(Func::Down) if !self.list.is_empty() => self.open = Some(0),
            Input::Func(Func::Enter | Func::Exit) => {
                let s = self.field.string();
                if s.trim().is_empty() {
                    return Outcome::Close;
                }
                remember(wp, "select_list", &s);
                let spec = list_spec(wp, &s, None, "*.*");
                let (dir, _) = crate::filelist::split_pattern(Path::new(&spec));
                if !dir.is_dir() {
                    wp.flash("ERROR: Invalid drive/path specification");
                    return Outcome::Keep;
                }
                return Outcome::Replace(FileListBox::open(wp, &spec));
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {
                self.field.key(i);
            }
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (56.min(g.cols), 6);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Select List");
        let (fx, fw) = (x + 13, w - 15);
        dlg::inner(g, fx, y + 1, fw, 3, "");
        g.text_mn(x + 2, y + 2, "~Directory:", dlg::BOX, dlg::MN);
        let cursor = self.field.draw(g, fx + 1, y + 2, fw - 4);
        g.put(fx + fw - 2, y + 2, '↓', if self.list.is_empty() { dlg::dim() } else { dlg::BOX });
        wp.hit(y + 2, fx + fw - 3, fx + fw - 1, HitAction::Input(Input::Func(Func::Down)));
        let f = self.focus;
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, !f.is(2), f.is(2), Input::Func(Func::Exit)) + 8;
        g.cursor = Some(match f.at {
            1 => (x + w - 19, y + h - 2),
            2 => (b + 3, y + h - 2),
            _ => cursor,
        });
        if let Some(sel) = self.open {
            drop_list(wp, g, fx, y + 3, fw, &self.list, sel, 0);
        }
    }
}

// ------------------------------------------------------- File List

#[derive(Clone)]
struct Item {
    name: String,
    is_dir: bool,
    parent: bool,
}

/// The simple File List of 6.2: the files of a directory, to pick one.
pub struct FileListBox {
    dir: PathBuf,
    pattern: String,
    items: Vec<Item>,
    sel: usize,
    top: usize,
    ns: Option<String>,
    /// the place with the focus: the list, the five choices, Close
    focus: dlg::Focus,
}

const FL_CHOICES: [(char, &str); 5] = [('1', "~Select"), ('2', "~Directory"), ('3', "~File Manager... F5"), ('4', "~Use as Pattern"), ('N', "~Name Search")];

impl FileListBox {
    pub fn open(_wp: &Wp, spec: &str) -> Box<dyn Screen> {
        let (dir, pattern) = crate::filelist::split_pattern(Path::new(spec));
        let mut f = FileListBox { dir, pattern, items: vec![], sel: 0, top: 0, ns: None, focus: dlg::Focus::new(0) };
        f.read();
        Box::new(f)
    }

    fn read(&mut self) {
        let mut dirs = vec![];
        let mut files = vec![];
        if let Ok(rd) = std::fs::read_dir(&self.dir) {
            for de in rd.flatten() {
                if crate::sys::is_hidden(&de) {
                    continue;
                }
                let name = de.file_name().to_string_lossy().into_owned();
                let md = de.metadata().ok();
                let is_dir = md.as_ref().is_some_and(|m| m.is_dir());
                let it = Item { name, is_dir, parent: false };
                if is_dir {
                    dirs.push(it);
                } else if crate::filelist::wild_match(&self.pattern, &it.name) {
                    files.push(it);
                }
            }
        }
        dirs.sort_by_key(|e| e.name.to_lowercase());
        files.sort_by_key(|e| e.name.to_lowercase());
        let mut items = vec![];
        if self.dir.parent().is_some() {
            items.push(Item { name: "..".into(), is_dir: true, parent: true });
        }
        items.extend(dirs);
        items.extend(files);
        self.items = items;
        self.sel = self.sel.min(self.items.len().saturating_sub(1));
    }

    fn path(&self) -> Option<PathBuf> {
        let it = self.items.get(self.sel)?;
        Some(if it.parent { crate::filelist::normalize(&self.dir.join("..")) } else { self.dir.join(&it.name) })
    }

    fn spec(&self) -> String {
        self.dir.join(&self.pattern).display().to_string()
    }

    fn rows(g_rows: usize) -> usize {
        g_rows.saturating_sub(10).clamp(3, 14)
    }

    /// 1 Select: a directory is listed, a file is the answer.
    fn select(&mut self, wp: &mut Wp) -> Outcome {
        let Some(p) = self.path() else { return Outcome::Keep };
        if self.items[self.sel].is_dir {
            let left = self.dir.file_name().map(|n| n.to_string_lossy().into_owned());
            let up = self.items[self.sel].parent;
            self.dir = p;
            self.sel = 0;
            self.top = 0;
            self.read();
            if let Some(left) = left.filter(|_| up) {
                if let Some(k) = self.items.iter().position(|e| e.is_dir && !e.parent && e.name == left) {
                    self.sel = k;
                }
            }
            return Outcome::Keep;
        }
        if give(wp, &p.display().to_string(), true) { Outcome::Close } else { Outcome::Keep }
    }

    fn key(&mut self, wp: &mut Wp, c: char) -> Outcome {
        match c.to_ascii_lowercase() {
            '1' | 's' => self.select(wp),
            '2' | 'd' => Outcome::Replace(SelectList::open(wp, &self.spec())),
            '3' | 'f' => {
                let f = crate::filelist::FileList::open(self.dir.clone(), self.pattern.clone());
                Outcome::Replace(Box::new(f))
            }
            '4' | 'u' => {
                let Some(p) = self.path() else { return Outcome::Keep };
                let s = if self.items[self.sel].is_dir { p.join(&self.pattern) } else { p };
                if give(wp, &s.display().to_string(), false) { Outcome::Close } else { Outcome::Keep }
            }
            'n' => {
                self.ns = Some(String::new());
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }
}

impl Screen for FileListBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n < self.items.len() {
            self.focus.at = 0;
            self.sel = n;
            if double {
                return self.select(wp);
            }
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.items.len();
        if let Some(ns) = &mut self.ns {
            match i {
                Input::Char(c) => {
                    ns.push(*c);
                    let pref = ns.to_lowercase();
                    if let Some(k) = self.items.iter().position(|e| !e.parent && e.name.to_lowercase().starts_with(&pref)) {
                        self.sel = k;
                    }
                }
                Input::Func(Func::Backspace) => {
                    ns.pop();
                }
                _ => {
                    self.ns = None;
                    if !matches!(i, Input::Func(Func::Enter | Func::Cancel | Func::Esc | Func::Exit)) {
                        return self.input(wp, i);
                    }
                }
            }
        } else {
            // the focus: Tab and Shift-Tab (the arrows too away from the
            // list); Enter or Space on a choice or Close does it
            let places = FL_CHOICES.len() + 2;
            if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || self.focus.at != 0 && dlg::focus_step(i).is_some() {
                self.focus.key(i, places);
                return Outcome::Keep;
            }
            if self.focus.at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                return match FL_CHOICES.get(self.focus.at - 1) {
                    Some((k, _)) => self.key(wp, *k),
                    None => Outcome::Close,
                };
            }
            match i {
                Input::Char(c) => return self.key(wp, *c),
                Input::Func(Func::SearchFwd) => self.ns = Some(String::new()),
                Input::Func(Func::Enter) => return self.select(wp),
                Input::Func(Func::List) => return self.key(wp, '3'),
                Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return Outcome::Close,
                _ => {
                    let page = Self::rows(wp.rows);
                    match i {
                        Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + page).min(n.saturating_sub(1)),
                        Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(page),
                        _ => {
                            list_move(&mut self.sel, n, i);
                        }
                    }
                }
            }
        }
        let vis = Self::rows(wp.rows);
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + vis {
            self.top = self.sel + 1 - vis;
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let vis = Self::rows(g.rows);
        let (w, h) = (60.min(g.cols), vis + 6);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "File List");
        let spec = self.spec();
        let room = w.saturating_sub(10);
        let n_ch = spec.chars().count();
        let shown: String = if n_ch > room { std::iter::once('…').chain(spec.chars().skip(n_ch + 1 - room)).collect() } else { spec };
        g.text(x + 2, y + 1, &format!("Dir:  {shown}"), dlg::BOX);
        // the list, with its scroll bar (directories marked ►)
        let lw = w - 26;
        let (lx, ly) = (x + 2, y + 2);
        dlg::inner(g, lx, ly, lw, vis + 2, "");
        g.put(lx + lw - 3, ly, '┬', dlg::BOX);
        g.put(lx + lw - 3, ly + vis + 1, '┴', dlg::BOX);
        let n = self.items.len();
        let thumb = if n > vis && vis > 2 { 1 + self.top * (vis - 2) / (n - vis).max(1) } else { 0 };
        for r in 0..vis {
            let k = self.top + r;
            let yy = ly + 1 + r;
            let bar = if r == 0 { '↑' } else if r + 1 == vis { '↓' } else if n <= vis || r == thumb.min(vis - 2) { '█' } else { '▒' };
            g.put(lx + lw - 2, yy, bar, dlg::BOX);
            g.put(lx + lw - 3, yy, '│', dlg::BOX);
            let Some(it) = self.items.get(k) else { continue };
            let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
            let namew = lw.saturating_sub(6);
            let mut nm: String = it.name.chars().take(namew).collect();
            if it.name.chars().count() > namew {
                nm.pop();
                nm.push('…');
            }
            g.fill_row(yy, lx + 1, lx + lw - 3, ' ', st);
            g.put(lx + 1, yy, if it.is_dir { '►' } else { ' ' }, st);
            g.text(lx + 2, yy, &nm, st);
            wp.hit(yy, lx + 1, lx + lw - 3, HitAction::Select(k));
            if k == self.sel {
                g.cursor = Some((lx + 2, yy));
            }
        }
        // the choices
        let cx = lx + lw + 1;
        for (r, (key, label)) in FL_CHOICES.iter().enumerate() {
            let yy = ly + 3 + r;
            let c = g.text(cx, yy, &format!("{key}."), dlg::MN);
            let c = g.text(c, yy, if r == 0 { "→" } else { " " }, dlg::BOX);
            let focused = self.focus.is(1 + r);
            let e = if focused { text_keys(g, c, yy, label, dlg::SEL, dlg::SEL) } else { text_keys(g, c, yy, label, dlg::BOX, dlg::MN) };
            wp.hit(yy, cx, e, HitAction::Input(Input::Char(key.to_ascii_lowercase())));
            if focused {
                g.cursor = Some((c, yy));
            }
        }
        let close = FL_CHOICES.len() + 1;
        dlg::button(wp, g, x + w - 11, y + h - 2, "Close", self.focus.is(close), Input::Func(Func::Exit));
        if self.focus.is(close) {
            g.cursor = Some((x + w - 10, y + h - 2));
        }
        if let Some(ns) = &self.ns {
            // Name Search: a little box over the foot of the list
            let (nx, ny) = (lx, ly + vis);
            dlg::frame(g, nx, ny, lw - 2, 3, "");
            g.text_mn(nx + 2, ny, "Name Search", dlg::BOX, dlg::BOX);
            let c = g.text(nx + 2, ny + 1, &ns.to_uppercase(), dlg::BOX);
            g.cursor = Some((c, ny + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Func as F;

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

    fn f(wp: &mut Wp, x: F) {
        wp.input(Input::Func(x));
    }

    /// A folder with three files and a sub-folder; the 6.2 interface (or 5.1).
    fn setup(tag: &str, six: bool) -> (Wp, PathBuf) {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let d = std::env::temp_dir().join(format!("bsw51-fprompt-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        for (n, t) in [("alpha.txt", "first words"), ("beta.txt", "second pear"), ("gamma.doc", "third")] {
            std::fs::write(d.join(n), t).unwrap();
        }
        crate::dlg::set(six);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if six { "62" } else { "51" }.into();
        wp.cwd = d.clone();
        (wp, d)
    }

    #[test]
    fn the_box_of_a_file_prompt_has_file_list_and_quicklist() {
        let (mut wp, d) = setup("box", true);
        crate::macros::run_prompt(&mut wp);
        let s = screen(&wp);
        for w in ["═ Play Macro ═", "Macro:", "↓", "File List... F5", "QuickList... F6", " OK ", " Cancel "] {
            assert!(s.contains(w), "no {w} in\n{s}");
        }
        // F5: Select List, then the File List of what it names
        f(&mut wp, F::Cancel);
        wp.push(crate::colmove::append_prompt(vec![crate::doc::El::Ch('x')]));
        let s = screen(&wp);
        assert!(s.contains("═ Append To ═") && s.contains("Filename:"), "{s}");
        keys(&mut wp, &d.join("*.txt").display().to_string());
        f(&mut wp, F::List);
        let s = screen(&wp);
        assert!(s.contains("═ Select List ═") && s.contains("*.txt"), "{s}");
        f(&mut wp, F::Enter);
        let s = screen(&wp);
        for w in ["═ File List ═", "Dir:", "1.→Select", "2. Directory", "3. File Manager... F5", "4. Use as Pattern", "N. Name Search", "alpha.txt", "beta.txt", "►sub", " Close "] {
            assert!(s.contains(w), "no {w} in\n{s}");
        }
        assert!(!s.contains("gamma.doc"), "{s}");
        // Name Search, then Use as Pattern: the name goes into the field to be edited
        keys(&mut wp, "nbe");
        f(&mut wp, F::Enter);
        keys(&mut wp, "4");
        let s = screen(&wp);
        assert!(s.contains("═ Append To ═") && s.contains("beta.txt") && !s.contains("File List ═"), "{s}");
        // Select appends at once
        f(&mut wp, F::List);
        f(&mut wp, F::Enter);
        keys(&mut wp, "nalpha");
        f(&mut wp, F::Enter);
        f(&mut wp, F::Enter);
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert!(std::fs::read_to_string(d.join("alpha.txt")).unwrap().contains('x'));
        // the name comes back in the list of the field
        wp.push(crate::colmove::append_prompt(vec![]));
        f(&mut wp, F::Down);
        let s = screen(&wp);
        assert!(s.lines().filter(|l| l.contains("alpha.txt")).count() >= 2, "{s}");
        f(&mut wp, F::Cancel);
        f(&mut wp, F::Cancel);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn file_list_walks_the_directories() {
        let (mut wp, d) = setup("walk", true);
        std::fs::write(d.join("sub").join("inner.txt"), "in").unwrap();
        wp.push(crate::colmove::append_prompt(vec![]));
        f(&mut wp, F::List);
        f(&mut wp, F::Enter);
        // into sub, and up again: the bar on sub
        keys(&mut wp, "nsub");
        f(&mut wp, F::Enter);
        f(&mut wp, F::Enter);
        let s = screen(&wp);
        assert!(s.contains("inner.txt") && !s.contains("alpha.txt"), "{s}");
        f(&mut wp, F::GoTo);
        f(&mut wp, F::Home);
        f(&mut wp, F::Enter);
        let s = screen(&wp);
        assert!(s.contains("alpha.txt"), "{s}");
        // (Use as Pattern on the directory: its pattern)
        keys(&mut wp, "4");
        let s = screen(&wp);
        assert!(s.contains(&format!("sub{}*.*", std::path::MAIN_SEPARATOR)), "{s}");
        f(&mut wp, F::Cancel);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn open_and_save_take_what_file_list_chooses() {
        let (mut wp, d) = setup("open", true);
        // Open Document: a pattern lists its files; Enter on one opens it
        f(&mut wp, F::Retrieve);
        keys(&mut wp, "*.txt");
        f(&mut wp, F::Enter);
        let s = screen(&wp);
        assert!(s.contains("═ File List ═") && s.contains("beta.txt") && !s.contains("gamma.doc"), "{s}");
        keys(&mut wp, "nbeta");
        f(&mut wp, F::Enter);
        f(&mut wp, F::Enter);
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert!(wp.ed_ref().doc.plain_text(0, 99).starts_with("second pear"));
        // Save Document: F5, a file, Select: the save asks to replace it
        f(&mut wp, F::Save);
        f(&mut wp, F::List);
        f(&mut wp, F::Enter);
        keys(&mut wp, "ngam");
        f(&mut wp, F::Enter);
        keys(&mut wp, "4");
        let s = screen(&wp);
        assert!(s.contains("Save Document") && s.contains("gamma.doc"), "{s}");
        f(&mut wp, F::Cancel);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn f5_at_a_file_prompt_of_5_1_is_list_files() {
        let (mut wp, d) = setup("five", false);
        for open in [Input::Func(F::Retrieve), Input::Func(F::Save), Input::Func(F::Macro)] {
            wp.input(open.clone());
            let before = screen(&wp);
            f(&mut wp, F::List);
            let s = screen(&wp);
            let last = s.lines().last().unwrap_or("").to_string();
            assert!(last.starts_with("Dir "), "{open:?}: {before}\n---\n{s}");
            f(&mut wp, F::Enter);
            assert!(screen(&wp).contains("1 Retrieve; 2 Delete"), "{open:?}: {}", screen(&wp));
            wp.close_menus();
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn keys_in_labels_are_bright_and_buttons_get_parentheses_in_black_and_white() {
        let mut g = Grid::new(40, 3, crate::ui::Theme::wp_blue().normal);
        let e = text_keys(&mut g, 0, 0, "QuickList... F6", dlg::BOX, dlg::MN);
        assert_eq!(e, 15);
        assert_eq!(g.get(13, 0).unwrap().fg, dlg::MN.fg);
        assert_eq!(g.get(0, 0).unwrap().fg, dlg::BOX.fg);
        let wp = Wp::new(80, 25);
        crate::dlg::set_boxes(crate::mono::BOXES);
        let mut g = Grid::new(40, 3, wp.theme.normal);
        key_button(&wp, &mut g, 0, 1, "Redo F5", Some(Input::Func(F::List)));
        key_button(&wp, &mut g, 12, 1, "Redo F5", None);
        let row: String = (0..40).map(|c| g.get(c, 1).unwrap().ch).collect();
        assert!(row.starts_with("(Redo F5)") && row[12..].starts_with(" Redo F5 "), "{row}");
        crate::dlg::set_boxes(dlg::STANDARD);
    }
}
