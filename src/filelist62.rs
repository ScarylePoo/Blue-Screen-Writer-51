//! The File Manager of the 6.x interface: the box Specify File Manager
//! List, and the list in a box with the commands in a column at its right
//! (1 Open into New Document, 2 Retrieve into Current Doc, 3 Look, 4 Copy,
//! 5 Move/Rename, 6 Delete, 7 Print, 8 Print List, 9 Create Dir, H, U, F,
//! E, N, *), Sort/Setup on the last line.  What they do is what List Files
//! of 5.1 does.

use super::*;
use crate::dlg;
use crate::fileprompt::{key_button_focus, text_keys};
use crate::ui::HitAction;

/// Width of the column of commands.
const SIDE: usize = 31;

/// The commands: key, label, what choosing it feeds (`None`: a free line).
/// As in 6.2 (a blank line below 8 Print List and below N Name Search);
/// Q QuickList is ours, after the real ones, where 6.2 has its second
/// blank line.
const COMMANDS: [(&str, &str, Option<Input>); 19] = [
    ("1.", "~Open into New Document", Some(Input::Char('1'))),
    ("2.", "~Retrieve into Current Doc", Some(Input::Char('2'))),
    ("3.", "~Look...", Some(Input::Char('3'))),
    ("4.", "~Copy...", Some(Input::Char('4'))),
    ("5.", "~Move/Rename...", Some(Input::Char('5'))),
    ("6.", "~Delete", Some(Input::Char('6'))),
    ("7.", "~Print...", Some(Input::Char('7'))),
    ("8.", "Prin~t List", Some(Input::Char('8'))),
    ("", "", None),
    ("9.", "Create D~ir...", Some(Input::Char('9'))),
    ("H.", "C~hange Default Dir...", Some(Input::Char('h'))),
    ("U.", "C~urrent Dir... F5", Some(Input::Char('u'))),
    ("F.", "Quick~Finder...", Some(Input::Char('f'))),
    ("E.", "S~earch... F2", Some(Input::Char('e'))),
    ("N.", "~Name Search", Some(Input::Char('n'))),
    ("Q.", "~QuickList... F6", Some(Input::Char('q'))),
    ("S.", "", Some(Input::Char('s'))),
    ("*", " (Un)mark", Some(Input::Char('*'))),
    ("Home,*", " (Un)mark All", Some(Input::Func(Func::MarkText))),
];

/// Open into New Document: into this one if it is empty, else into the
/// first free one.
pub(super) fn open_new(wp: &mut Wp, p: &Path) {
    // (not while a footnote, header … is open: the message says so)
    if !crate::open62::free_doc(wp) {
        return;
    }
    wp.retrieve(p);
}

/// A size in at most seven characters.
fn short_size(n: u64) -> String {
    let s = fmt_thousands(n);
    if s.len() <= 7 {
        return s;
    }
    for (unit, div) in [("K", 1u64 << 10), ("M", 1 << 20), ("G", 1 << 30), ("T", 1 << 40)] {
        let v = n as f64 / div as f64;
        if v < 999.5 {
            return if v < 9.95 { format!("{v:.1}{unit}") } else { format!("{v:.0}{unit}") };
        }
    }
    s
}

pub(super) fn fit(s: &str, w: usize) -> String {
    let mut t: String = s.chars().take(w).collect();
    if s.chars().count() > w && w > 0 {
        t.pop();
        t.push('…');
    }
    t
}

/// The places of the box Specify File Manager List after its field:
/// QuickList, QuickFinder, Directory Tree, Redo, OK, Cancel; what Enter
/// (or Space) on each does.
const DIR_KEYS: [Func; 6] = [Func::Bold, Func::Indent, Func::Underline, Func::List, Func::Enter, Func::Cancel];
const DIR_PLACES: usize = DIR_KEYS.len() + 1;
/// A click on OK (never typed: private use area): OK wherever the focus is.
const DIR_OK: char = '\u{E6F1}';

impl DirPrompt {
    /// Can the focus stand on place `k` now?
    fn place62(&self, wp: &Wp, k: usize) -> bool {
        match k {
            1 | 2 => !self.change_default,
            4 => !self.change_default && wp.last_list.as_ref().is_some_and(|l| l.0.is_dir()),
            _ => true,
        }
    }

    /// The focus of the box (6.x): Tab and Shift-Tab (the arrows too away
    /// from the field) go round the field and the buttons, past those not
    /// available; Enter or Space on a button presses it.  None: not a key
    /// of the focus.
    pub(super) fn focus_key62(&mut self, wp: &mut Wp, i: &Input) -> Option<Outcome> {
        if *i == Input::Char(DIR_OK) {
            self.focus62.at = 0;
            return Some(self.input(wp, &Input::Func(Func::Enter)));
        }
        let at = self.focus62.at;
        if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || at != 0 && dlg::focus_step(i).is_some() {
            self.focus62.key(i, DIR_PLACES);
            while !self.place62(wp, self.focus62.at) {
                self.focus62.key(i, DIR_PLACES);
            }
            return Some(Outcome::Keep);
        }
        if at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            self.focus62.at = 0;
            let k = DIR_KEYS[(at - 1).min(DIR_KEYS.len() - 1)];
            return Some(self.input(wp, &Input::Func(k)));
        }
        None
    }

    /// The prompt as the box Specify File Manager List.
    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        // (asked from the File Manager: that stays under the box)
        if let Some(b) = &self.back {
            let before = g.cells.clone();
            b.draw62(wp, g);
            dlg::make_inactive(g, &before);
            wp.hits.borrow_mut().clear();
        }
        let home = wp.home_dir().is_some();
        let (title, label) = match (self.change_default, home) {
            (true, true) => ("Change Home Directory", "New Directory:"),
            (true, false) => ("Change Default Directory", "New Directory:"),
            _ => ("Specify File Manager List", "Directory:"),
        };
        let (w, h) = (68.min(g.cols), 8);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        // the field in its box; its arrow opens the directories listed before
        let fx = x + 4 + label.len();
        let fw = (x + w).saturating_sub(fx + 2);
        dlg::inner(g, fx, y + 1, fw, 3, "");
        g.text_mn(x + 3, y + 2, &format!("~{label}"), dlg::BOX, dlg::MN);
        let avail = fw.saturating_sub(5).max(1);
        let n = self.text.len();
        let shown: String = self.text[n.saturating_sub(avail)..].iter().collect();
        let e = g.text(fx + 2, y + 2, &shown, dlg::BOX);
        let dirs = crate::fileprompt::history(wp, DIRS_KIND);
        if !self.change_default {
            g.put(fx + fw - 2, y + 2, '↓', if dirs.is_empty() { dlg::dim() } else { dlg::BOX });
            wp.hit(y + 2, fx + fw - 3, fx + fw - 1, HitAction::Input(Input::Func(Func::Down)));
            let f = self.focus62;
            let e = key_button_focus(wp, g, x + 2, y + 4, "QuickList... F6", Some(Input::Func(Func::Bold)), f.is(1));
            key_button_focus(wp, g, e + 1, y + 4, "QuickFinder... F4", Some(Input::Func(Func::Indent)), f.is(2));
        }
        let by = y + h - 2;
        let f = self.focus62;
        let te = key_button_focus(wp, g, x + 2, by, "Directory Tree... F8", Some(Input::Func(Func::Underline)), f.is(3));
        if !self.change_default {
            // Redo: always there, dim while there is no list to bring back
            let redo = wp.last_list.as_ref().is_some_and(|l| l.0.is_dir());
            key_button_focus(wp, g, te + 4, by, "Redo F5", redo.then_some(Input::Func(Func::List)), f.is(4));
        }
        // (OK is what Enter does in the field)
        let e2 = dlg::ok_cancel(wp, g, x, w, by, f.is(0) || f.is(5), f.is(6), Input::Char(DIR_OK)) + 8;
        g.cursor = Some(match f.at {
            1 => (x + 3, y + 4),
            3 => (x + 3, by),
            4 => (te + 5, by),
            5 => (x + w - 20, by),
            6 => (e2 + 5, by),
            _ => (e.min(fx + fw - 3), y + 2),
        });
        if let Some(sel) = self.drop {
            crate::open62::drop_list(wp, g, fx, y + 3, fw, &dirs, sel, 0);
        }
    }
}

impl FileList {
    /// Enter (or 1 Open) on a directory: its list at once, as in 6.2; going
    /// up, the bar stands on the directory just left.
    pub(super) fn enter_dir(&self, wp: &mut Wp) -> Outcome {
        let e = self.cur();
        let to = self.cur_path();
        let mut f = FileList::open(to, self.pattern.clone());
        if e.special && e.name == ".." {
            if let Some(left) = self.dir.file_name().map(|n| n.to_string_lossy().into_owned()) {
                if let Some(k) = f.entries.iter().position(|x| !x.special && x.is_dir && x.name == left) {
                    f.sel = k;
                }
            }
        } else if e.special {
            // (. Current: the same list, read again)
            f.sel = self.sel.min(f.entries.len().saturating_sub(1));
        }
        f.top = (f.sel + 1).saturating_sub(f.list_rows(wp.rows).max(1));
        f.remember(wp);
        Outcome::Replace(Box::new(f))
    }

    fn open_cur(&mut self, wp: &mut Wp) -> Outcome {
        if self.cur().is_dir {
            return self.enter_dir(wp);
        }
        let p = self.cur_path();
        open_new(wp, &p);
        Outcome::Close
    }

    /// A key of the 6.x arrangement: the key of 5.1 that does the same
    /// (`Ok`), or what it did itself (`Err`).
    pub(super) fn key62(&mut self, wp: &mut Wp, i: &Input) -> Result<Input, Outcome> {
        let home = std::mem::replace(&mut self.home, false);
        let ch = |c: char| Ok(Input::Char(c));
        match i {
            Input::Func(Func::Home) => {
                self.home = true;
                Err(Outcome::Keep)
            }
            Input::Char('*') if home => Ok(Input::Func(Func::MarkText)),
            // Sort/Setup (found files: by name or by relevance)
            Input::Func(Func::Setup) | Input::Char('s' | 'S') if self.found.is_none() => Err(self.sort_setup()),
            Input::Func(Func::Setup) => ch('5'),
            Input::Func(Func::Print) => {
                self.print_list(wp);
                Err(Outcome::Keep)
            }
            Input::Func(Func::Underline) => Err(self.tree()),
            Input::Func(Func::List) => Err(self.current_dir()),
            // E Search (F2, Shift-F2): the box Search for Filename
            Input::Func(Func::SearchFwd | Func::SearchBack) => Err(self.find_name(*i == Input::Func(Func::SearchBack))),
            // Enter does what the arrow marks: 1 (on a directory: its list)
            Input::Func(Func::Enter) => Err(self.open_cur(wp)),
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'o' => Err(self.open_cur(wp)),
                '2' | 'r' => ch('1'),
                '3' | 'l' => ch('6'),
                '4' | 'c' => ch('8'),
                '5' | 'm' => ch('3'),
                '6' | 'd' => ch('2'),
                '7' | 'p' => ch('4'),
                '8' | 't' => {
                    self.print_list(wp);
                    Err(Outcome::Keep)
                }
                '9' | 'i' => Err(self.create_dir()),
                // (the box Change Default Directory over the list)
                'h' => Err(Outcome::Push(crate::chdir62::open_over_list(wp, self))),
                'u' => Err(self.current_dir()),
                'f' => ch('k'),
                'e' => Err(self.find_name(false)),
                's' => ch('5'),
                'n' | 'q' | '*' | ' ' | '0' => Ok(i.clone()),
                _ => Err(Outcome::Keep),
            },
            _ => Ok(i.clone()),
        }
    }

    /// Can the choice `key` ("4." …) do something on what the bar stands on
    /// (as 6.2 shows: on `.` and `..` Copy, Move/Rename, Delete and Print are
    /// dim; marked files are copied, moved, deleted wherever the bar is)?
    pub(super) fn avail62(&self, key: &str) -> bool {
        let Some(e) = self.entries.get(self.sel) else {
            return !matches!(key, "1." | "2." | "3." | "4." | "5." | "6." | "7.");
        };
        let marked = !self.marked_paths().is_empty();
        match key {
            "4." => marked || !e.is_dir,
            "5." | "6." => marked || !e.special,
            "7." => !e.is_dir,
            _ => true,
        }
    }

    /// U Current Dir: the box Specify File Manager List, for another list.
    fn current_dir(&self) -> Outcome {
        Outcome::Replace(Box::new(DirPrompt { text: format!("{}", self.dir.join(&self.pattern).display()).chars().collect(), first: true, change_default: false, back: Some(Box::new(self.clone())), drop: None, focus62: crate::dlg::Focus::new(0) }))
    }

    /// 9 Create Dir.
    fn create_dir(&self) -> Outcome {
        let back = self.clone();
        Outcome::Replace(
            Prompt::for_file("New Directory:", &format!("{}", self.dir.display()), move |wp, s| {
                if let Some(s) = s.filter(|s| !s.trim().is_empty()) {
                    let p = normalize(&wp.resolve_path(&s));
                    if let Err(e) = std::fs::create_dir_all(&p) {
                        wp.flash(&format!("ERROR: {e}"));
                    }
                }
                Some(Box::new(back.again()) as Box<dyn Screen>)
            })
            .keep_text(),
        )
    }

    /// One line of the list, `w` characters wide.
    fn row62(&self, k: usize, w: usize) -> String {
        let e = &self.entries[k];
        let mark = if self.marked[k] { '*' } else { ' ' };
        let size = if e.is_dir { "<Dir>".to_string() } else { short_size(e.size) };
        let date = e.modified.map(|t| fmt_time(t).0).unwrap_or_default();
        let label = match e.name.as_str() {
            "." if e.special => ".    Current".to_string(),
            ".." if e.special => "..   Parent".to_string(),
            n => n.to_string(),
        };
        if let Some(p) = &e.path {
            // a found file: its hits, the name, then where it is
            let dir = p.parent().map(|d| d.display().to_string()).unwrap_or_default();
            return fit(&format!("{mark}{:>4} {label}  ({dir})", e.hits), w);
        }
        if !self.long {
            let label = if e.special { label } else { self.shown_name(e, w.saturating_sub(2)) };
            return fit(&format!("{mark}{label}"), w);
        }
        let namew = w.saturating_sub(19);
        let label = if e.special { label } else { self.shown_name(e, namew) };
        format!("{mark}{:<namew$} {size:>7} {date:>8} ", fit(&label, namew))
    }

    /// The File Manager box.
    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        g.clear(wp.theme.normal);
        if g.cols < SIDE + 20 || g.rows < 8 {
            return self.draw_list(wp, g);
        }
        dlg::frame(g, 0, 0, g.cols, g.rows, "File Manager");
        let now = fmt_time(SystemTime::now());
        let when = format!("{}  {}", now.0, now.1);
        let wx = g.cols.saturating_sub(when.len() + 2);
        let head = match &self.found {
            Some(fl) => fl.title.clone(),
            None => format!("Directory:  {}", self.dir.join(&self.pattern).display()),
        };
        g.text(2, 1, &fit(&head, wx.saturating_sub(4)), dlg::BOX);
        g.text(wx, 1, &when, dlg::BOX);
        // the list: a box with a scroll bar
        let iw = g.cols - SIDE - 7;
        let (x0, x1) = (2, 3 + iw);
        let vis = self.list_rows(g.rows);
        let (y0, y1) = (2, 3 + vis);
        for y in y0..=y1 {
            let (l, m, r) = if y == y0 { ('┌', '┬', '┐') } else if y == y1 { ('└', '┴', '┘') } else { ('│', '│', '│') };
            if y == y0 || y == y1 {
                g.fill_row(y, x0, x1 + 3, '─', dlg::BOX);
            }
            g.put(x0, y, l, dlg::BOX);
            g.put(x1, y, m, dlg::BOX);
            g.put(x1 + 2, y, r, dlg::BOX);
        }
        let o = more::opts();
        let order = match &self.found {
            Some(fl) if fl.by_name => "Filename".to_string(),
            Some(_) => "Relevance".to_string(),
            None => format!("{}{}", o.sort_name(), if o.descending { ", Descending" } else { "" }),
        };
        g.text(x0 + 2, y0, &format!("Sort by: {order}"), dlg::BOX);
        let files = self.entries.iter().filter(|e| !e.is_dir).count();
        let marked = self.marked.iter().filter(|m| **m).count();
        g.text(x0 + 3, y1, &format!("Files: {files:>6}"), dlg::BOX);
        g.text(x0 + 3 + iw / 2, y1, &format!("Marked: {marked:>6}"), dlg::BOX);
        let n = self.entries.len();
        let thumb = if n > vis && vis > 2 { 1 + self.top * (vis - 2) / (n - vis).max(1) } else { 0 };
        for r in 0..vis {
            let y = y0 + 1 + r;
            let bar = if r == 0 { '↑' } else if r + 1 == vis { '↓' } else if n <= vis || r == thumb.min(vis - 2) { '█' } else { '▒' };
            g.put(x1 + 1, y, bar, dlg::BOX);
            let k = self.top + r;
            if k >= n {
                continue;
            }
            let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(y, x0 + 1, x1, ' ', st);
            g.text(x0 + 1, y, &self.row62(k, iw), st);
            wp.hit(y, x0 + 1, x1, HitAction::Select(k));
            if k == self.sel {
                g.cursor = Some((x0 + 2, y));
            }
        }
        if let Some(err) = &self.error {
            g.text(x0 + 2, y0 + 1 + n.min(vis - 1), &fit(err, iw.saturating_sub(1)), dlg::BOX);
        }
        // the commands
        let cx = x1 + 5;
        for (r, (key, label, input)) in COMMANDS.iter().enumerate().take(vis) {
            let y = y0 + 1 + r;
            let Some(input) = input else { continue };
            let label = match (*key, &self.found) {
                ("S.", Some(fl)) if fl.by_name => "~Sort by Relevance",
                ("S.", Some(_)) => "~Sort by Name",
                // (a list of a directory: Sort/Setup, on the last line)
                ("S.", None) => continue,
                _ => label,
            };
            // a choice that can do nothing on what the bar stands on: dim
            let on = self.avail62(key);
            let (st, mn) = if on { (dlg::BOX, dlg::MN) } else { (dlg::dim(), dlg::dim()) };
            let c = g.text(cx, y, key, mn);
            // (the arrow: what Enter does)
            let c = if r == 0 { g.text(c, y, "→", st) } else if key.ends_with('.') { c + 1 } else { c };
            let end = text_keys(g, c, y, label, st, mn);
            if on {
                wp.hit(y, cx, end, HitAction::Input(input.clone()));
            }
        }
        // the last line: name search, or the room on the disk
        let by = g.rows - 2;
        if let Some(ns) = &self.name_search {
            let c = g.text(x0 + 3, by, &format!("Name Search (Enter or arrows to end): {ns}"), dlg::BOX);
            g.cursor = Some((c, by));
        } else {
            let (free, _) = crate::sys::disk_space(&self.dir).unwrap_or((0, 0));
            let used: u64 = self.entries.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();
            let e = g.text(x0 + 3, by, &fit(&format!("Free: {:>14}  Used: {:>12}", fmt_thousands(free), fmt_thousands(used)), g.cols.saturating_sub(18)), dlg::BOX);
            let c = (e + 2).max(g.cols.saturating_sub(36));
            if self.found.is_none() && c + 22 <= g.cols - 10 {
                let e = text_keys(g, c, by, "~Sort/Setup... Shft+F1", dlg::BOX, dlg::MN);
                wp.hit(by, c, e, HitAction::Input(Input::Func(Func::Setup)));
            }
        }
        dlg::button(wp, g, g.cols - 10, by, "Close", false, Input::Func(Func::Exit));
    }

    /// E Search (F2): the box Search for Filename over the list.
    fn find_name(&self, backward: bool) -> Outcome {
        Outcome::Replace(Box::new(NameFind { back: self.clone(), text: String::new(), backward, focus: 0 }))
    }
}

/// The box Search for Filename of the File Manager (E, F2), as in 6.2:
/// Text, Backward Search, Search F2 and Cancel.  Search moves the bar to
/// the next name (or the one before) that contains the text.
struct NameFind {
    back: FileList,
    text: String,
    backward: bool,
    /// 0 Text, 1 Backward Search, 2 Search, 3 Cancel
    focus: usize,
}

impl NameFind {
    /// Search: the list with the bar on the name found (or where it was,
    /// with a message).
    fn go(&mut self, wp: &mut Wp) -> Outcome {
        let mut f = self.back.clone();
        let t = self.text.trim().to_lowercase();
        if !t.is_empty() {
            let n = f.entries.len();
            let hit = |k: usize| !f.entries[k].special && f.entries[k].name.to_lowercase().contains(&t);
            // (round past the end, or the top going backward)
            let found = if self.backward { (0..f.sel).rev().chain((f.sel..n).rev()).find(|&k| hit(k)) } else { (f.sel + 1..n).chain(0..=f.sel.min(n.saturating_sub(1))).find(|&k| hit(k)) };
            match found {
                Some(k) => {
                    f.sel = k;
                    let vis = f.list_rows(wp.rows).max(1);
                    let row = f.sel / f.cols().max(1);
                    if row < f.top {
                        f.top = row;
                    } else if row >= f.top + vis {
                        f.top = row + 1 - vis;
                    }
                }
                None => wp.flash("* Not found *"),
            }
        }
        Outcome::Replace(Box::new(f))
    }
}

impl Screen for NameFind {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Replace(Box::new(self.back.clone())),
            Input::Func(Func::SearchFwd | Func::SearchBack) => return self.go(wp),
            Input::Func(Func::AltLetter(c)) if c.eq_ignore_ascii_case(&'b') => self.backward = !self.backward,
            Input::Func(Func::AltLetter(c)) if c.eq_ignore_ascii_case(&'t') => self.focus = 0,
            _ => {
                if let Some(fwd) = dlg::focus_step(i).filter(|_| self.focus != 0 || matches!(i, Input::Func(Func::Tab | Func::MarRel))) {
                    self.focus = dlg::step(self.focus, 4, fwd);
                    return Outcome::Keep;
                }
                match (self.focus, i) {
                    (0, Input::Char(c)) => self.text.push(*c),
                    (0, Input::Func(Func::Backspace)) => {
                        self.text.pop();
                    }
                    (1, Input::Char(' ')) => self.backward = !self.backward,
                    (_, Input::Char('b' | 'B')) => self.backward = !self.backward,
                    (_, Input::Char('t' | 'T')) => self.focus = 0,
                    (3, Input::Func(Func::Enter) | Input::Char(' ')) => return Outcome::Replace(Box::new(self.back.clone())),
                    (_, Input::Func(Func::Enter)) | (2, Input::Char(' ')) => return self.go(wp),
                    _ => {}
                }
            }
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let before = g.cells.clone();
        self.back.draw62(wp, g);
        dlg::make_inactive(g, &before);
        let (w, h) = (37.min(g.cols), 8);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Search for Filename");
        let fx = x + 8;
        let fw = (x + w).saturating_sub(fx + 1);
        dlg::inner(g, fx, y + 1, fw, 3, "");
        let e = g.text_mn(x + 2, y + 2, "~Text:", dlg::BOX, dlg::MN);
        wp.hit(y + 2, x + 2, e, HitAction::Input(Input::Func(Func::AltLetter('t'))));
        let room = fw.saturating_sub(3);
        let n = self.text.chars().count();
        let shown: String = self.text.chars().skip(n.saturating_sub(room)).collect();
        let ce = g.text(fx + 2, y + 2, &shown, dlg::BOX);
        let cy = y + 4;
        let c = g.text(x + 2, cy, if self.backward { "[X] " } else { "[ ] " }, if self.focus == 1 { dlg::SEL } else { dlg::BOX });
        let e = dlg::label(g, c, cy, "~Backward Search", self.focus == 1);
        wp.hit(cy, x + 2, e, HitAction::Input(Input::Func(Func::AltLetter('b'))));
        let by = y + h - 2;
        dlg::key_button(wp, g, x + 2, by, "Search", "F2", self.focus == 2, Some(HitAction::Input(Input::Func(Func::SearchFwd))));
        dlg::button_hit(wp, g, x + w - 11, by, "Cancel", self.focus == 3, Some(HitAction::Input(Input::Func(Func::Cancel))));
        g.cursor = Some(match self.focus {
            0 => (ce.min(fx + fw - 2), y + 2),
            1 => (x + 3, cy),
            2 => (x + 3, by),
            _ => (x + w - 10, by),
        });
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

    fn f(wp: &mut Wp, func: Func) {
        wp.input(Input::Func(func));
    }

    /// A folder with three documents and a sub-folder.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bsw51-fm62-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        for (n, text) in [("alpha.txt", "first words"), ("beta.txt", "second pear"), ("gamma.txt", "third words")] {
            std::fs::write(dir.join(n), text).unwrap();
        }
        dir
    }

    /// The 6.2 interface, F5 and Enter on `dir`: the File Manager, the cursor on `name`.
    fn manager(dir: &Path, name: &str) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.settings.default_dir = None;
        wp.cwd = dir.to_path_buf();
        f(&mut wp, Func::List);
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, name);
        f(&mut wp, Func::Enter);
        wp
    }

    fn text(wp: &Wp) -> String {
        let d = &wp.ed_ref().doc;
        d.plain_text(0, d.len())
    }

    #[test]
    fn the_boxes_of_6_2() {
        let dir = folder("boxes");
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.default_dir = None;
        wp.cwd = dir.clone();
        f(&mut wp, Func::List);
        let s = screen(&wp);
        for w in ["═ Specify File Manager List ═", "Directory: ", "QuickList... F6", "QuickFinder... F4", "Directory Tree... F8", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // (as in 6.2 no hint that = changes the directory: it opens Change Default Directory)
        assert!(!s.contains("Change Default Dir"), "{s}");
        f(&mut wp, Func::Enter);
        let s = screen(&wp);
        let lines: Vec<&str> = s.lines().collect();
        assert!(lines[0].contains("═ File Manager ═") && lines[1].contains("Directory:  ") && lines[2].contains("┌─Sort by: Filename─"), "{s}");
        let side = [
            "1.→Open into New Document",
            "2. Retrieve into Current Doc",
            "3. Look...",
            "4. Copy...",
            "5. Move/Rename...",
            "6. Delete",
            "7. Print...",
            "8. Print List",
            "",
            "9. Create Dir...",
            "H. Change Default Dir...",
            "U. Current Dir... F5",
            "F. QuickFinder...",
            "E. Search... F2",
            "N. Name Search",
            "Q. QuickList... F6",
            "",
            "* (Un)mark",
            "Home,* (Un)mark All",
        ];
        for (k, want) in side.iter().enumerate() {
            let got: String = lines[3 + k].chars().skip(50).collect();
            assert_eq!(got.trim_end_matches('║').trim(), *want, "{s}");
        }
        assert!(lines[3].contains("│ .    Current") && lines[4].contains("..   Parent") && lines[5].contains("sub") && lines[5].contains("<Dir>"), "{s}");
        assert!(lines[6].contains("alpha.txt") && lines[6].contains(" 11 "), "{s}");
        assert!(lines[22].contains("Files:      3") && lines[22].contains("Marked:      0") && lines[23].contains("Free:") && lines[23].contains("Sort/Setup... Shft+F1") && lines[23].contains("Close"), "{s}");
        // 5.1 is what it was
        crate::dlg::set(false);
        let s = screen(&wp);
        assert!(s.contains("1 Retrieve; 2 Delete; 3 Move/Rename; 4 Print; 5 Short/Long Display; 6 Look;") && !s.contains("File Manager"), "{s}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_numbers_of_6_2_do_what_they_name() {
        let dir = folder("numbers");
        // 1 opens into a new document: the text on the screen stays in its own
        let mut wp = manager(&dir, "beta");
        f(&mut wp, Func::Cancel);
        keys(&mut wp, "here");
        let first = wp.cur;
        f(&mut wp, Func::List);
        f(&mut wp, Func::List);
        keys(&mut wp, "1");
        assert!(!wp.has_screens() && wp.cur != first && text(&wp) == "second pear", "{}", text(&wp));
        assert_eq!(wp.docs[first].doc.plain_text(0, 4), "here");
        // …Enter and O too; an empty document is used itself
        for key in [Input::Func(Func::Enter), Input::Char('o')] {
            let mut wp = manager(&dir, "gamma");
            wp.input(key);
            assert!(!wp.has_screens() && wp.cur == 0 && text(&wp) == "third words");
        }
        // 2 retrieves into the current document
        let mut wp = manager(&dir, "alpha");
        f(&mut wp, Func::Cancel);
        keys(&mut wp, "here ");
        f(&mut wp, Func::List);
        f(&mut wp, Func::List);
        keys(&mut wp, "2");
        if wp.has_screens() {
            keys(&mut wp, "y"); // (Retrieve into current document?)
        }
        assert!(wp.cur == 0 && text(&wp).contains("here ") && text(&wp).contains("first words"), "{}", text(&wp));
        // 3 Look
        let mut wp = manager(&dir, "alpha");
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("first words") && !screen(&wp).contains("═ File Manager ═"), "{}", screen(&wp));
        // 4 Copy, 5 Move/Rename, 6 Delete
        let mut wp = manager(&dir, "alpha");
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("Copy this file to"), "{}", screen(&wp));
        keys(&mut wp, &dir.join("copy.txt").display().to_string());
        f(&mut wp, Func::Enter);
        assert!(dir.join("copy.txt").is_file() && screen(&wp).contains("copy.txt"), "{}", screen(&wp));
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "copy");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("New name"), "{}", screen(&wp));
        f(&mut wp, Func::Home);
        f(&mut wp, Func::DelEol);
        keys(&mut wp, &dir.join("moved.txt").display().to_string());
        f(&mut wp, Func::Enter);
        assert!(!dir.join("copy.txt").exists() && dir.join("moved.txt").is_file());
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "moved");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "6y");
        assert!(!dir.join("moved.txt").exists() && screen(&wp).contains("═ File Manager ═"));
        // 9 Create Dir
        keys(&mut wp, "9");
        assert!(screen(&wp).contains("New Directory"), "{}", screen(&wp));
        f(&mut wp, Func::Home);
        f(&mut wp, Func::DelEol);
        keys(&mut wp, &dir.join("made").display().to_string());
        f(&mut wp, Func::Enter);
        assert!(dir.join("made").is_dir() && screen(&wp).contains("made"));
        // H Change Default Dir
        keys(&mut wp, "h");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::DelEol);
        keys(&mut wp, &dir.join("sub").display().to_string());
        f(&mut wp, Func::Enter);
        assert_eq!(wp.cwd, dir.join("sub"));
        // U and F5: the box for another list
        for key in [Input::Char('u'), Input::Func(Func::List)] {
            let mut wp = manager(&dir, "alpha");
            wp.input(key);
            assert!(screen(&wp).contains("═ Specify File Manager List ═") && screen(&wp).contains("*.*"), "{}", screen(&wp));
        }
        // E (and F2): the box Search for Filename; the bar goes to the next
        // name with the text, round past the end; Backward Search goes up
        let mut wp = manager(&dir, "alpha");
        keys(&mut wp, "e");
        let s = screen(&wp);
        for w in ["═ Search for Filename ═", "Text:", "[ ] Backward Search", "Search F2", "Cancel"] {
            assert!(s.contains(w), "no {w} in\n{s}");
        }
        keys(&mut wp, "MMA");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("third words"), "{}", screen(&wp));
        let mut wp = manager(&dir, "gamma");
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "a.txt");
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("first words"), "round to alpha: {}", screen(&wp));
        let mut wp = manager(&dir, "gamma");
        keys(&mut wp, "e.txt");
        f(&mut wp, Func::Tab);
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("[X] Backward Search"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("second pear"), "backward to beta: {}", screen(&wp));
        // Cancel: the list as it was; nothing found: the bar stays
        let mut wp = manager(&dir, "beta");
        keys(&mut wp, "ezzz");
        f(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("═ File Manager ═") && !screen(&wp).contains("Search for Filename"), "{}", screen(&wp));
        keys(&mut wp, "ezzz");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("second pear"), "{}", screen(&wp));
        // N: the name search of 5.1 (typing the start of a name)
        let mut wp = manager(&dir, "alpha");
        keys(&mut wp, "ng");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("third words"), "{}", screen(&wp));
        // F QuickFinder, Q QuickList
        for (k, want) in [("f", "QuickFinder"), ("q", "QuickList")] {
            let mut wp = manager(&dir, "alpha");
            keys(&mut wp, k);
            assert!(screen(&wp).contains(want) && !screen(&wp).contains("═ File Manager ═"), "{k}: {}", screen(&wp));
        }
        // S Sort/Setup, 6: names only, and back (Shift-F1 is S)
        let mut wp = manager(&dir, "alpha");
        keys(&mut wp, "s6");
        f(&mut wp, Func::Enter);
        assert!(!screen(&wp).contains("<Dir>") && screen(&wp).contains("alpha.txt"));
        f(&mut wp, Func::Setup);
        assert!(screen(&wp).contains("═ File Manager Sort/Setup ═"), "{}", screen(&wp));
        keys(&mut wp, "h");
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("<Dir>"));
        // * marks, Home,* all; 4 then copies the marked ones
        keys(&mut wp, "*");
        assert!(screen(&wp).contains("*alpha.txt") && screen(&wp).contains("Marked:      1"), "{}", screen(&wp));
        f(&mut wp, Func::Home);
        keys(&mut wp, "*");
        assert!(screen(&wp).contains("Marked:      0"));
        f(&mut wp, Func::Home);
        keys(&mut wp, "*");
        assert!(screen(&wp).contains("Marked:      3") && screen(&wp).contains("*gamma.txt"), "{}", screen(&wp));
        keys(&mut wp, "c");
        assert!(screen(&wp).contains("Copy marked files?"), "{}", screen(&wp));
        keys(&mut wp, "y");
        assert!(screen(&wp).contains("Copy all marked files to"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        // Cancel (Esc) at the box of another list, from F5 or from a
        // directory, goes back to the File Manager (as in 6.2)
        for open in [Input::Func(Func::List), Input::Char('u')] {
            let mut wp = manager(&dir, "sub");
            wp.input(open);
            assert!(screen(&wp).contains("Specify File Manager List"), "{}", screen(&wp));
            f(&mut wp, Func::Esc);
            assert!(screen(&wp).contains("═ File Manager ═") && !screen(&wp).contains("Specify"), "{}", screen(&wp));
        }
        let mut wp = manager(&dir, "sub");
        keys(&mut wp, "3");
        if screen(&wp).contains("Specify File Manager List") {
            f(&mut wp, Func::Cancel);
            assert!(screen(&wp).contains("═ File Manager ═"), "{}", screen(&wp));
        }
        // the keys of 5.1 that mean something else in 6.2 do not do the old thing
        let mut wp = manager(&dir, "alpha");
        keys(&mut wp, "8k");
        assert!(screen(&wp).contains("═ File Manager ═"));
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_mouse_chooses_commands_and_files() {
        let dir = folder("mouse");
        let click = |wp: &mut Wp, label: &str, double: bool| {
            let s = screen(wp);
            let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
            let col = line[..line.find(label).unwrap()].chars().count() + 1;
            wp.mouse(if double { crate::ui::MouseKind::Double } else { crate::ui::MouseKind::Down }, col, row);
        };
        let mut wp = manager(&dir, "alpha");
        click(&mut wp, "Look...", false);
        assert!(screen(&wp).contains("first words"), "{}", screen(&wp));
        let mut wp = manager(&dir, "alpha");
        click(&mut wp, "Current Dir...", false);
        assert!(screen(&wp).contains("═ Specify File Manager List ═"));
        // Cancel goes back to the File Manager, as in 6.2
        click(&mut wp, " Cancel ", false);
        assert!(screen(&wp).contains("═ File Manager ═"), "{}", screen(&wp));
        click(&mut wp, " Close ", false);
        assert!(!wp.has_screens());
        let mut wp = manager(&dir, "alpha");
        click(&mut wp, "(Un)mark All", false);
        assert!(screen(&wp).contains("Marked:      3"));
        click(&mut wp, " Close ", false);
        assert!(!wp.has_screens());
        // a click chooses a file, a double click opens it
        let mut wp = manager(&dir, "alpha");
        click(&mut wp, "gamma.txt", false);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("third words"));
        let mut wp = manager(&dir, "alpha");
        click(&mut wp, "beta.txt", false);
        click(&mut wp, "beta.txt", true);
        assert!(!wp.has_screens() && text(&wp) == "second pear");
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Forum #58: Enter on `..` goes up at once (the bar on the directory
    /// left), Enter on a directory lists it; no Specify File Manager List.
    #[test]
    fn enter_on_a_directory_lists_it_at_once() {
        let dir = folder("enter");
        std::fs::write(dir.join("sub").join("inner.txt"), "in").unwrap();
        let mut wp = manager(&dir, "sub");
        f(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.contains("inner.txt") && !s.contains("Specify") && !s.contains("alpha.txt"), "{s}");
        // up: .. is the second entry
        f(&mut wp, Func::GoTo);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.contains("alpha.txt") && !s.contains("Specify"), "{s}");
        assert_eq!(wp.last_list.as_ref().map(|l| l.2.as_str()), Some("sub"));
        // 1 Open on a directory does the same
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("inner.txt"), "{}", screen(&wp));
        // 5.1 keeps its Dir prompt
        crate::dlg::set(false);
        f(&mut wp, Func::GoTo);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.lines().last().unwrap_or("").starts_with("Dir "), "{s}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Issue #12: the choices that can do nothing on what the bar stands on are dim.
    #[test]
    fn choices_that_cannot_be_used_are_dim() {
        let dir = folder("dim");
        let bright = |wp: &Wp, label: &str| -> bool {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
            let (y, line) = rows.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label}"));
            let x = line[..line.find(label).unwrap()].chars().count();
            g.cells[y * g.cols + x].fg == crate::dlg::MN.fg
        };
        let mut wp = manager(&dir, "alpha");
        for k in ["1.", "3. Look", "4. Copy", "5. Move", "6. Delete", "7. Print", "8. Print List"] {
            assert!(bright(&wp, k), "{k} on a file");
        }
        f(&mut wp, Func::GoTo);
        for (k, on) in [("1.", true), ("2. Retrieve", true), ("3. Look", true), ("4. Copy", false), ("5. Move", false), ("6. Delete", false), ("7. Print", false), ("8. Print List", true), ("9. Create", true), ("H. Change", true)] {
            assert_eq!(bright(&wp, k), on, "{k} on .");
        }
        // a directory can be renamed and deleted, not copied or printed
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "sub");
        f(&mut wp, Func::Enter);
        for (k, on) in [("4. Copy", false), ("5. Move", true), ("6. Delete", true), ("7. Print", false)] {
            assert_eq!(bright(&wp, k), on, "{k} on sub");
        }
        // with marked files Copy and Delete work wherever the bar is
        f(&mut wp, Func::Home);
        keys(&mut wp, "*");
        f(&mut wp, Func::GoTo);
        assert!(bright(&wp, "4. Copy") && bright(&wp, "6. Delete"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Issue #21: Specify File Manager List in Black & White: buttons in
    /// parentheses, Redo F5 always there (plain while there is nothing to
    /// redo), and the arrow with the directories listed before.
    #[test]
    fn specify_file_manager_list_as_6_2_has_it() {
        let dir = folder("specify");
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        crate::dlg::set_boxes(crate::mono::BOXES);
        let mut wp = Wp::new(80, 25);
        wp.settings.default_dir = None;
        wp.cwd = dir.clone();
        f(&mut wp, Func::List);
        let s = screen(&wp);
        for w in ["(QuickList... F6)", "(QuickFinder... F4)", "(Directory Tree... F8)", " Redo F5 ", "Directory:", "↓"] {
            assert!(s.contains(w), "no {w} in\n{s}");
        }
        assert!(!s.contains("(Redo F5)"), "{s}");
        // a list, marked, closed: Redo brings it back with its marks
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "beta");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "*");
        f(&mut wp, Func::Exit);
        assert!(!wp.has_screens());
        f(&mut wp, Func::List);
        let s = screen(&wp);
        assert!(s.contains("(Redo F5)"), "{s}");
        // the arrow: the directory listed before
        f(&mut wp, Func::Down);
        let s = screen(&wp);
        assert!(s.matches("*.*").count() >= 2, "{s}");
        f(&mut wp, Func::Esc);
        f(&mut wp, Func::List);
        let s = screen(&wp);
        assert!(s.contains("═ File Manager ═") && s.contains("*beta.txt") && s.contains("Marked:      1"), "{s}");
        crate::dlg::set_boxes(crate::dlg::STANDARD);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
