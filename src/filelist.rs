//! F5 List Files — WP 5.1 layout, but with long file names, spaces,
//! mapped drives and UNC paths (\\server\share\folder) working natively.

use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

#[path = "filelist62.rs"]
mod filelist62;
#[path = "filelist_more.rs"]
pub(crate) mod more;
#[path = "look62.rs"]
mod look62;
pub use more::{apply_saved, print_text};
#[cfg(test)]
pub use more::last_printed;

/// Clean up `a\b\..\c` without touching the file system (canonicalize
/// would turn UNC paths into \\?\UNC\… which users should never see).
pub fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                let has_normal = out.components().next_back().is_some_and(|c| matches!(c, Component::Normal(_)));
                if has_normal {
                    out.pop();
                }
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Split "C:\docs\*.txt" into (dir, pattern).
pub fn split_pattern(p: &Path) -> (PathBuf, String) {
    let s = p.to_string_lossy();
    if s.contains('*') || s.contains('?') {
        let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
        let pat = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| "*.*".into());
        (dir, pat)
    } else {
        (p.to_path_buf(), "*.*".into())
    }
}

/// DOS-style wildcard match, case-insensitive; "*.*" matches everything.
pub fn wild_match(pat: &str, name: &str) -> bool {
    if pat == "*.*" || pat == "*" {
        return true;
    }
    fn m(p: &[char], n: &[char]) -> bool {
        match (p.first(), n.first()) {
            (None, None) => true,
            (Some('*'), _) => m(&p[1..], n) || (!n.is_empty() && m(p, &n[1..])),
            (Some('?'), Some(_)) => m(&p[1..], &n[1..]),
            (Some(a), Some(b)) => a.to_lowercase().eq(b.to_lowercase()) && m(&p[1..], &n[1..]),
            _ => false,
        }
    }
    let p: Vec<char> = pat.chars().collect();
    let n: Vec<char> = name.chars().collect();
    // "*." means "no extension"
    if pat.ends_with(".*") && !name.contains('.') {
        let p2: Vec<char> = pat[..pat.len() - 2].chars().collect();
        return m(&p2, &n);
    }
    m(&p, &n)
}

#[derive(Clone)]
struct Entry {
    name: String,
    is_dir: bool,
    size: u64,
    modified: Option<SystemTime>,
    special: bool, // "." / ".."
    /// A file a QuickFinder search found: where it is, and its hits.
    path: Option<PathBuf>,
    hits: u32,
}

/// The files a QuickFinder search found, shown in place of a directory.
#[derive(Clone)]
struct FoundList {
    title: String,
    /// Best match first.
    files: Vec<(PathBuf, u32)>,
    by_name: bool,
}

pub fn fmt_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(c);
    }
    o
}

/// (date "mm-dd-yy", time "hh:mma") in local time.
pub fn fmt_time(t: SystemTime) -> (String, String) {
    let secs = t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let secs = secs + crate::sys::utc_offset_at(secs);
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    let h = rem / 3600;
    let mi = (rem % 3600) / 60;
    let (h12, ap) = if h == 0 { (12, 'a') } else if h < 12 { (h, 'a') } else if h == 12 { (12, 'p') } else { (h - 12, 'p') };
    (format!("{:02}-{:02}-{:02}", m, d, y % 100), format!("{:02}:{:02}{}", h12, mi, ap))
}

pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// A key that does nothing in a list but scroll it to its cursor.
const SHOW_CUR: u16 = 0xC1EA;

#[derive(Clone)]
pub struct FileList {
    found: Option<FoundList>,
    dir: PathBuf,
    pattern: String,
    entries: Vec<Entry>,
    sel: usize,
    top: usize,
    marked: Vec<bool>,
    long: bool,
    name_search: Option<String>,
    error: Option<String>,
    /// Home was pressed: `*` then marks or unmarks all (the 6.x interface).
    home: bool,
    /// Home pressed in the 5.1 interface (Home,Up, Home,Home,Down, Home,*)
    homes: crate::homenav::HomeKeys,
    /// (the summaries read for descriptive names)
    more: more::State,
}

pub fn open_dir_prompt(wp: &mut Wp) {
    // F5 always suggests the home directory when one is set; otherwise the
    // current directory (as in 5.1).
    let dir = wp.home_dir().unwrap_or_else(|| wp.cwd.clone());
    wp.push(Box::new(DirPrompt { text: format!("{}", dir.join("*.*").display()).chars().collect(), first: true, change_default: false, back: None, drop: None, focus62: crate::dlg::Focus::new(0) }));
}

/// The Dir prompt with another suggestion (QuickList: Use as Pattern).
pub fn dir_prompt(text: &str) -> Box<dyn Screen> {
    Box::new(DirPrompt { text: text.chars().collect(), first: true, change_default: false, back: None, drop: None, focus62: crate::dlg::Focus::new(0) })
}

/// The Dir prompt over the list `back`: Cancel goes back to it.
pub(crate) fn dir_prompt_over(text: &str, back: &FileList) -> Box<dyn Screen> {
    Box::new(DirPrompt { text: text.chars().collect(), first: true, change_default: false, back: Some(Box::new(back.clone())), drop: None, focus62: crate::dlg::Focus::new(0) })
}

/// "Dir C:\WP51\*.*" — typing '=' first switches to "New directory =".
struct DirPrompt {
    text: Vec<char>,
    first: bool,
    change_default: bool,
    /// Asked from inside List Files (Enter on a directory, the tree, 6.x
    /// Current Dir): Cancel goes back to this list, as in 5.1.
    back: Option<Box<FileList>>,
    /// (6.x) the list of the directories listed before is open, on this one
    drop: Option<usize>,
    /// (6.x) the place with the focus: the field, QuickList, QuickFinder,
    /// Directory Tree, Redo, OK, Cancel (`filelist62::DIR_PLACES`)
    focus62: crate::dlg::Focus,
}

thread_local! {
    /// The first row shown of the list shown last (F5, F5 brings it back
    /// as it was left, as 5.1 does).
    static LAST_TOP: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The marked files of the list shown last (F5 Redo brings them back).
    static LAST_MARKS: std::cell::RefCell<(PathBuf, Vec<String>)> = std::cell::RefCell::new((PathBuf::new(), vec![]));
}

/// 5.1, a new directory that is not there: "Create <as typed>? No (Yes)".
/// Yes makes it (one level, as DOS did); the default directory stays what
/// it was.  Then back to the list the question was asked from.
fn create_question(typed: &str, p: PathBuf, back: Option<FileList>) -> Box<dyn Screen> {
    let again = |l: &FileList| Box::new(l.again()) as Box<dyn Screen>;
    let (list, back2) = (back.clone(), back.clone());
    let q = YesNo::new(&format!("Create {}?", typed.trim()), false, move |wp, yes| {
        if yes {
            if let Err(e) = std::fs::create_dir(&p) {
                let denied = e.kind() == std::io::ErrorKind::PermissionDenied;
                wp.flash(if denied { "ERROR: Access denied" } else { "ERROR: Invalid drive/path specification" });
            }
        }
        back.as_ref().map(again)
    })
    .on_cancel(move |_| back2.as_ref().map(again));
    match list {
        Some(l) => over_list(&l, q),
        None => q,
    }
}

/// The directories and patterns listed before (the `↓` of Specify File Manager List).
const DIRS_KIND: &str = "fm_list";

impl Screen for DirPrompt {
    fn pastes(&self) -> bool {
        true
    }
    fn take_text(&mut self, s: &str) -> bool {
        if std::mem::replace(&mut self.first, false) {
            self.text.clear();
        }
        self.text.extend(s.chars());
        true
    }
    fn takes_file(&self) -> bool {
        true
    }
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        // (6.x: the new default directory from the box Change Default Directory)
        if let Some(spec) = path.strip_prefix(crate::chdir62::NEW_DIR) {
            self.text = spec.chars().collect();
            self.first = true;
            self.drop = None;
            self.focus62 = crate::dlg::Focus::new(0);
            return Outcome::Keep;
        }
        // (QuickList, Select on a file: it is retrieved, as before)
        let p = normalize(&wp.resolve_path(path));
        if select && !path.contains(['*', '?']) && p.is_file() {
            wp.retrieve(&p);
            return Outcome::Close;
        }
        self.text = path.chars().collect();
        self.first = false;
        self.drop = None;
        if select { self.input(wp, &Input::Func(Func::Enter)) } else { Outcome::Keep }
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        let list = crate::fileprompt::history(wp, DIRS_KIND);
        if self.drop.is_some() && n < list.len() {
            self.text = list[n].chars().collect();
            self.first = true;
            self.drop = None;
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (6.x) the focus of the box: Tab and the arrows, Enter on a button
        if crate::dlg::on() && self.drop.is_none() {
            if let Some(o) = self.focus_key62(wp, i) {
                return o;
            }
        }
        // (6.x) Down: the directories listed before
        if crate::dlg::on() && !self.change_default {
            let list = crate::fileprompt::history(wp, DIRS_KIND);
            if let Some(sel) = &mut self.drop {
                match i {
                    Input::Func(Func::Enter | Func::Exit) => {
                        self.text = list.get(*sel).cloned().unwrap_or_default().chars().collect();
                        self.first = true;
                        self.drop = None;
                    }
                    Input::Func(Func::Cancel | Func::Esc) => self.drop = None,
                    _ => {
                        crate::open62::list_move(sel, list.len(), i);
                    }
                }
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Down)) {
                if !list.is_empty() {
                    self.drop = Some(0);
                }
                return Outcome::Keep;
            }
            // F5 Redo: the list shown last, wherever the cursor is (dim while there is none)
            if matches!(i, Input::Func(Func::List)) {
                if let Some(f) = FileList::reopen(wp) {
                    return Outcome::Replace(Box::new(f));
                }
                wp.last_list = None;
                return Outcome::Keep;
            }
        }
        // (6.x, as in 6.2: typing goes nowhere while the focus is on a button)
        if crate::dlg::on() && self.focus62.at != 0 && crate::open62::types_into_field(i) {
            return Outcome::Keep;
        }
        // (6.x: "=" in the field opens the box Change Default Directory over
        // this one: in 6.2 wherever the cursor stands in the field, so that
        // "=" cannot be typed there)
        if crate::dlg::on() && *i == Input::Char('=') && !self.change_default {
            return Outcome::Push(crate::chdir62::open(wp));
        }
        // Shift-Ins, Ctrl-V: a path copied elsewhere; Compose (Ctrl-2)
        if crate::screens::is_paste(i) {
            if let Some(s) = crate::fileprompt::paste_name(wp) {
                self.take_text(&s);
            }
            return Outcome::Keep;
        }
        if *i == Input::Func(Func::Compose) {
            return Outcome::Push(crate::menus::compose());
        }
        let first = std::mem::replace(&mut self.first, false);
        match i {
            Input::Char('=') if first => {
                self.change_default = true;
                let dir = wp.home_dir().unwrap_or_else(|| wp.cwd.clone());
                self.text = format!("{}", dir.display()).chars().collect();
                self.first = true;
            }
            Input::Char(c) => {
                if first {
                    self.text.clear();
                }
                self.text.push(*c);
            }
            Input::Func(Func::Backspace) => {
                self.text.pop();
            }
            Input::Func(Func::DelEol) => self.text.clear(),
            Input::Func(Func::Cancel) | Input::Func(Func::Esc) => {
                return match self.back.take() {
                    Some(l) => Outcome::Replace(Box::new(l.again())),
                    None => Outcome::Close,
                };
            }
            Input::Func(Func::Exit) => return Outcome::Close,
            // F8: the directory tree (from 6.x)
            Input::Func(Func::Underline) if crate::dlg::on() || crate::dlg::extras() => return self.tree(wp, first),
            // F6 QuickList, F4 QuickFinder (as at the 6.x file manager prompt)
            Input::Func(f @ (Func::Bold | Func::Indent)) if !self.change_default && crate::dlg::extras() => {
                let s: String = self.text.iter().collect();
                let (dir, _) = split_pattern(&normalize(&wp.resolve_path(&s)));
                let back: Option<Box<dyn Screen>> = Some(Box::new(DirPrompt { text: self.text.clone(), first: true, change_default: false, back: self.back.clone(), drop: None, focus62: crate::dlg::Focus::new(0) }));
                return Outcome::Replace(if *f == Func::Bold { crate::quickfinder::quicklist(back, dir) } else { crate::quickfinder::finder(back, dir) });
            }
            // F5, F5: back to the list shown last time (as in 5.1)
            Input::Func(Func::List) if first && !self.change_default && wp.last_list.is_some() => {
                if let Some(f) = FileList::reopen(wp) {
                    return Outcome::Replace(Box::new(f));
                }
                wp.last_list = None;
                self.first = true;
                return self.input(wp, i);
            }
            Input::Func(Func::Enter) | Input::Func(Func::List) => {
                let s: String = self.text.iter().collect();
                let p = normalize(&wp.resolve_path(&s));
                if self.change_default {
                    if p.is_dir() {
                        // with a home directory, '=' changes it (and keeps it)
                        if wp.home_dir().is_some() {
                            let home = p.clone();
                            crate::setup::change(wp, |s| s.default_dir = Some(home));
                        }
                        wp.cwd = p.clone();
                        // WP then shows "Dir <newdir>\*.*"
                        self.change_default = false;
                        self.text = format!("{}", p.join("*.*").display()).chars().collect();
                        self.first = true;
                        return Outcome::Keep;
                    } else {
                        return Outcome::Replace(create_question(&s, p, None));
                    }
                }
                crate::fileprompt::remember(wp, DIRS_KIND, &s);
                let (dir, pat) = split_pattern(&p);
                let f = FileList::open(dir, pat);
                f.remember(wp);
                return Outcome::Replace(Box::new(f));
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            return self.draw62(wp, g);
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        let home = wp.home_dir().is_some();
        let label = match (self.change_default, home) {
            (true, true) => "Home directory = ",
            (true, false) => "New directory = ",
            _ => "Dir ",
        };
        let c = g.text(0, row, label, wp.strong());
        let s: String = self.text.iter().collect();
        let avail = g.cols.saturating_sub(c + 1);
        let shown: String = if s.chars().count() > avail { s.chars().skip(s.chars().count() - avail).collect() } else { s.clone() };
        let end = g.text(c, row, &shown, wp.strong());
        if self.first && !self.change_default && self.back.is_none() {
            let hint = if home { "(Type = to change home Dir" } else { "(Type = to change default Dir" };
            // the longest hint that fits
            for more in ["; F4 QuickFinder; F6 QuickList; F8 Tree)", "; F4 QuickFinder; F6 QuickList)", ")"].into_iter().skip(2 * usize::from(!crate::dlg::extras())) {
                let hint = format!("{hint}{more}");
                if end + 3 + hint.len() < g.cols {
                    g.text(g.cols - hint.len() - 1, row, &hint, st);
                    break;
                }
            }
        }
        g.cursor = Some((end.min(g.cols - 1), row));
    }
}

impl FileList {
    pub fn open(dir: PathBuf, pattern: String) -> FileList {
        let mut f = FileList {
            found: None,
            dir,
            pattern,
            entries: vec![],
            sel: 0,
            top: 0,
            marked: vec![],
            // (Short/Long Display is remembered)
            long: !more::opts().short,
            name_search: None,
            error: None,
            home: false,
            homes: Default::default(),
            more: Default::default(),
        };
        f.reload();
        f
    }

    /// The list of what a QuickFinder search found (None: nothing).
    /// Everything List Files does works on it.
    pub fn found(title: &str, files: Vec<(PathBuf, u32)>) -> Option<FileList> {
        let dir = files.first()?.0.parent().map(|d| d.to_path_buf()).unwrap_or_default();
        let mut f = FileList::open(dir, "*.*".into());
        f.found = Some(FoundList { title: title.to_string(), files, by_name: false });
        f.sel = 0;
        f.reload();
        Some(f)
    }

    /// The list again after a file operation, as it is on disk now.  The
    /// marks stay on the files that are still there (5.1, measured: after
    /// a Cancel, and after Copy).
    pub(crate) fn again(&self) -> FileList {
        let marked = self.marked_paths();
        let mut f = self.clone();
        f.name_search = None;
        f.reload();
        f.marked = f.entries.iter().map(|e| !e.special && marked.contains(&f.path_of(e))).collect();
        f.sel = f.sel.min(f.entries.len().saturating_sub(1));
        // (a list that got shorter never starts below its cursor)
        f.top = f.top.min(f.sel / f.cols());
        f
    }

    fn path_of(&self, e: &Entry) -> PathBuf {
        match &e.path {
            Some(p) => p.clone(),
            None => self.dir.join(&e.name),
        }
    }

    fn reload(&mut self) {
        if let Some(fl) = &self.found {
            // the found files that are still there
            let mut entries: Vec<Entry> = fl
                .files
                .iter()
                .filter_map(|(p, hits)| {
                    let md = std::fs::metadata(p).ok()?;
                    Some(Entry { name: p.file_name()?.to_string_lossy().into_owned(), is_dir: false, size: md.len(), modified: md.modified().ok(), special: false, path: Some(p.clone()), hits: *hits })
                })
                .collect();
            if fl.by_name {
                entries.sort_by_key(|e| (e.name.to_lowercase(), e.path.clone()));
            }
            if !entries.is_empty() {
                self.marked = vec![false; entries.len()];
                self.entries = entries;
                self.sel = self.sel.min(self.entries.len() - 1);
                self.long = true;
                return;
            }
            // none left: the directory of the first one instead
            self.found = None;
        }
        let mut entries = vec![
            Entry { name: ".".into(), is_dir: true, size: 0, modified: None, special: true, path: None, hits: 0 },
            Entry { name: "..".into(), is_dir: true, size: 0, modified: None, special: true, path: None, hits: 0 },
        ];
        let mut dirs = vec![];
        let mut files = vec![];
        match std::fs::read_dir(&self.dir) {
            Ok(rd) => {
                for de in rd.flatten() {
                    let name = de.file_name().to_string_lossy().into_owned();
                    let md = de.metadata().ok();
                    let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
                    if crate::sys::is_hidden(&de) {
                        continue;
                    }
                    let e = Entry {
                        size: md.as_ref().map(|m| m.len()).unwrap_or(0),
                        modified: md.as_ref().and_then(|m| m.modified().ok()),
                        is_dir,
                        name,
                        special: false,
                        path: None,
                        hits: 0,
                    };
                    if is_dir {
                        dirs.push(e);
                    } else if wild_match(&self.pattern, &e.name) {
                        files.push(e);
                    }
                }
                self.error = None;
            }
            Err(e) => self.error = Some(format!("ERROR: {e}")),
        }
        dirs.sort_by_key(|e| e.name.to_lowercase());
        // (the files: in the order Sort/Setup names)
        self.sort_files(&mut files);
        entries.extend(dirs);
        entries.extend(files);
        self.marked = vec![false; entries.len()];
        self.entries = entries;
        if self.sel >= self.entries.len() {
            self.sel = self.entries.len().saturating_sub(1);
        }
    }

    fn cur(&self) -> &Entry {
        &self.entries[self.sel]
    }

    fn cur_path(&self) -> PathBuf {
        let e = self.cur();
        match e.name.as_str() {
            "." if e.special => self.dir.clone(),
            ".." if e.special => normalize(&self.dir.join("..")),
            _ => self.path_of(e),
        }
    }

    /// 2 Delete (and the Delete key in 5.1): the marked files or the file
    /// at the cursor, after a question.
    fn delete_files(&mut self, wp: &mut Wp) -> Outcome {
        self.marked_or_not(
            wp,
            "Delete",
            |_, list, files| {
                // (asked a second time, as 5.1 does, measured)
                let back = list.clone();
                let stay = list.clone();
                let q = YesNo::new("Marked files will be deleted.  Continue?", false, move |wp, yes| {
                    if yes {
                        files.iter().for_each(|t| delete_file(wp, t));
                    }
                    Some(Box::new(back.again()))
                })
                .on_cancel(move |_| Some(Box::new(stay.again())));
                Some(over_list(&list, q))
            },
            |_, list| {
                if list.cur().special {
                    return None;
                }
                let target = list.cur_path();
                let (back, stay) = (list.clone(), list.clone());
                let q = YesNo::new(&format!("Delete {}?", target.display()), false, move |wp, yes| {
                    if yes {
                        delete_file(wp, &target);
                    }
                    // (Cancel too goes back to the list)
                    Some(Box::new(back.again()))
                })
                .on_cancel(move |_| Some(Box::new(stay.again())))
                .underlined("Delete ", "?");
                Some(over_list(&list, q))
            },
        )
    }

    /// Delete, Copy, Move and Print: with marked files first the question
    /// whether these are meant (`Copy marked files? No (Yes)`, 5.1 and
    /// 6.2, measured); No, or without marks: the file at the cursor.
    /// `one` gives nothing where that file cannot be used.
    fn marked_or_not(
        &self,
        wp: &mut Wp,
        what: &str,
        all: impl FnOnce(&mut Wp, FileList, Vec<PathBuf>) -> Next + 'static,
        one: impl FnOnce(&mut Wp, FileList) -> Next + 'static,
    ) -> Outcome {
        let marked = self.marked_paths();
        let list = self.clone();
        if marked.is_empty() {
            return one(wp, list).map_or(Outcome::Keep, Outcome::Replace);
        }
        let stay = self.clone();
        let q = YesNo::new(&format!("{what} marked files?"), false, move |wp, yes| {
            if yes {
                return all(wp, list, marked);
            }
            let back = list.clone();
            one(wp, list).or_else(|| Some(Box::new(back) as Box<dyn Screen>))
        })
            .on_cancel(move |_| Some(Box::new(stay)));
        Outcome::Replace(over_list(self, q))
    }

    /// The path typed at a question of the list: a name without a
    /// directory is in the directory listed (5.1, measured).
    fn typed_path(&self, wp: &Wp, s: &str) -> PathBuf {
        wp.resolve_path(&self.dir.join(s.trim().trim_matches('"')).display().to_string())
    }

    /// Copy or Move of the marked files `srcs`: where to.
    fn ask_dir(self, label: &str, srcs: Vec<PathBuf>, run: fn(&mut Wp, FileList, Vec<PathBuf>, PathBuf) -> Next) -> Box<dyn Screen> {
        let back = self.clone();
        over_list(&self, Prompt::for_file(label, "", move |wp, s| {
            let Some(s) = s.filter(|s| !s.trim().is_empty()) else { return Some(Box::new(back.again())) };
            let dst = back.typed_path(wp, &s);
            if !dst.is_dir() {
                wp.flash(TO_DIR);
                return Some(Box::new(back.again()));
            }
            run(wp, back, srcs, dst)
        }))
    }

    /// 3 Move/Rename of the file at the cursor.
    fn ask_name(self) -> Next {
        if self.cur().special {
            return None;
        }
        let src = self.cur_path();
        let back = self.clone();
        Some(over_list(
            &self,
            Prompt::for_file("New name:", &format!("{}", src.display()), move |wp, s| {
                let Some(s) = s.filter(|s| !s.trim().is_empty()) else { return Some(Box::new(back.again())) };
                // (a name without a directory: in the directory of
                // the file, not the default one; 5.1 and 6.2, measured)
                let dir = src.parent().unwrap_or(&back.dir);
                let dst = wp.resolve_path(&dir.join(s.trim().trim_matches('"')).display().to_string());
                let dst = if dst.is_dir() { dst.join(src.file_name().unwrap()) } else { dst };
                // (its own name again: nothing, as in 5.1)
                let own = dst.file_name() == src.file_name() && dst.parent().is_some_and(|d| crate::history::same_path(d, dir));
                if own {
                    return Some(Box::new(back.again()));
                }
                // (a file of that name: 5.1 and 6.2 ask, measured)
                if other_file(&src, &dst) {
                    let (list, stay) = (back.clone(), back.clone());
                    let q = YesNo::new(&format!("Replace {}?", dst.display()), false, move |wp, yes| {
                        if yes {
                            move_file(wp, &src, &dst);
                        }
                        Some(Box::new(back.again()))
                    })
                    .names_file()
            .on_cancel(move |_| Some(Box::new(stay.again())));
                    return Some(over_list(&list, q));
                }
                move_file(wp, &src, &dst);
                Some(Box::new(back.again()))
            }),
        ))
    }

    /// 4 Print: 5.1 asks for the pages (measured), the marked files or the
    /// one at the cursor.
    fn print_files(&self, wp: &mut Wp) -> Outcome {
        fn pages(wp: &mut Wp, list: FileList, files: Vec<PathBuf>) -> Next {
            if crate::dlg::on() {
                files.iter().for_each(|p| crate::menus::print_file(wp, p));
                return Some(Box::new(list));
            }
            let back = list.clone();
            Some(over_list(&list, crate::print::file_pages(move |wp, m| {
                if let Some(m) = m {
                    files.iter().for_each(|p| crate::printx::print_file_51(wp, p, &m));
                }
                Some(Box::new(back))
            })))
        }
        self.marked_or_not(wp, "Print", pages, |wp, list| {
            if list.cur().is_dir {
                return None;
            }
            let p = list.cur_path();
            if list.marked_paths().is_empty() {
                return pages(wp, list, vec![p]);
            }
            // (No to the marked files: this one is asked for by its name)
            let (back, stay) = (list.clone(), list.clone());
            let q = YesNo::new(&format!("Print {}?", p.display()), false, move |wp, yes| if yes { pages(wp, back, vec![p]) } else { Some(Box::new(back)) })
                .on_cancel(move |_| Some(Box::new(stay)))
                .underlined("Print ", "?");
            Some(over_list(&list, q))
        })
    }

    fn list_rows(&self, g_rows: usize) -> usize {
        // (the box of the 6.x interface has one line less, and one column)
        g_rows.saturating_sub(if crate::dlg::on() { 6 } else { 5 + self.extra_rows() })
    }

    fn cols(&self) -> usize {
        if self.long || crate::dlg::on() { 1 } else { 2 }
    }

    fn marked_paths(&self) -> Vec<PathBuf> {
        self.entries
            .iter()
            .zip(&self.marked)
            .filter(|(e, m)| **m && !e.special)
            .map(|(e, _)| self.path_of(e))
            .collect()
    }
}

impl Screen for FileList {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        true
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n >= self.entries.len() {
            return Outcome::Keep;
        }
        self.sel = n;
        if !double {
            return Outcome::Keep;
        }
        // double-click: open a folder, retrieve a file
        let e = self.cur().clone();
        let p = self.cur_path();
        if e.is_dir && crate::dlg::on() {
            return self.enter_dir(wp);
        }
        if e.is_dir {
            let pat = self.pattern.clone();
            return Outcome::Replace(Box::new(FileList::open(p, pat)));
        }
        if crate::dlg::on() {
            filelist62::open_new(wp, &p);
            return Outcome::Close;
        }
        wp.retrieve(&p);
        Outcome::Close
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let had = wp.last_list.clone();
        let out = self.input_inner(wp, i);
        // remembered for F5, F5 (the last list, cursor on the same file);
        // a list that took this one's place has remembered itself
        if !(matches!(out, Outcome::Replace(_)) && wp.last_list != had) {
            self.remember(wp);
        }
        out
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            self.draw62(wp, g);
        } else {
            self.draw_list(wp, g);
        }
        self.draw_error(wp, g);
    }
}

/// A prompt or question asked from List Files (5.1 interface): the head
/// and the list stay on the screen, and the prompt takes the place of the
/// menu at the bottom, as in 5.1.
struct OverList {
    list: FileList,
    inner: Box<dyn Screen>,
}

/// Is there a file `dst` that a rename or copy of `src` would replace?  (Not `src`
/// itself in small or capital letters where these are one name.)
fn other_file(src: &Path, dst: &Path) -> bool {
    if !std::fs::symlink_metadata(dst).is_ok_and(|m| !m.is_dir()) {
        return false;
    }
    let (Some(a), Some(b), Some(da), Some(db)) = (src.file_name(), dst.file_name(), src.parent(), dst.parent()) else { return true };
    let listed = || std::fs::read_dir(db).map_or(true, |r| r.flatten().any(|e| e.file_name() == b));
    a.to_string_lossy().to_lowercase() != b.to_string_lossy().to_lowercase() || !crate::history::same_path(da, db) || listed()
}

/// 3 Move/Rename: `src` becomes `dst` (on another drive by a copy).
fn move_file(wp: &mut Wp, src: &Path, dst: &Path) {
    if let Err(e) = std::fs::rename(src, dst).or_else(|e| {
        // (the file itself, or one that cannot be renamed there: never copied over itself)
        if crate::history::same_path(src, dst) {
            return Err(e);
        }
        std::fs::copy(src, dst).and_then(|_| std::fs::remove_file(src))
    }) {
        wp.flash(&format!("ERROR: {e}"));
    }
}

/// 8 Copy: the files `srcs` to `dst` (a directory or a name), then the
/// list `back` again.  As 5.1 (measured): a question for each file that is
/// there, No leaves that one out, Cancel ends the copying.
fn copy_files(wp: &mut Wp, back: FileList, mut srcs: Vec<PathBuf>, dst: PathBuf) -> Next {
    while !srcs.is_empty() {
        let src = srcs.remove(0);
        let d = if dst.is_dir() { dst.join(src.file_name().unwrap()) } else { dst.clone() };
        if crate::history::same_path(&src, &d) {
            wp.flash("ERROR: File can't be copied onto itself");
        } else if other_file(&src, &d) {
            let (list, stay) = (back.clone(), back.clone());
            let q = YesNo::new(&format!("Replace {}?", d.display()), false, move |wp, yes| {
                if yes {
                    copy_file(wp, &src, &d);
                }
                copy_files(wp, back, srcs, dst)
            })
            .names_file()
            .on_cancel(move |_| Some(Box::new(stay.again())));
            return Some(over_list(&list, q));
        } else {
            copy_file(wp, &src, &d);
        }
    }
    Some(Box::new(back.again()))
}

fn delete_file(wp: &mut Wp, p: &Path) {
    let r = if p.is_dir() { std::fs::remove_dir(p) } else { std::fs::remove_file(p) };
    if let Err(e) = r {
        wp.flash(&format!("ERROR: {e}"));
    }
}

/// Marked files go to a directory only (measured): to one name they would
/// replace each other.
const TO_DIR: &str = "ERROR: Marked files must be copied to a directory or drive";

/// 3 Move/Rename: the files `srcs` into the directory `dst`, then the list
/// `back` again; a question for each file that is there, as Copy.
fn move_files(wp: &mut Wp, back: FileList, mut srcs: Vec<PathBuf>, dst: PathBuf) -> Next {
    while !srcs.is_empty() {
        let src = srcs.remove(0);
        let Some(name) = src.file_name() else { continue };
        let d = dst.join(name);
        // (where it is already: nothing)
        if src.parent().is_some_and(|p| crate::history::same_path(p, &dst)) {
            continue;
        }
        if other_file(&src, &d) {
            let (list, stay) = (back.clone(), back.clone());
            let q = YesNo::new(&format!("Replace {}?", d.display()), false, move |wp, yes| {
                if yes {
                    move_file(wp, &src, &d);
                }
                move_files(wp, back, srcs, dst)
            })
            .names_file()
            .on_cancel(move |_| Some(Box::new(stay.again())));
            return Some(over_list(&list, q));
        }
        move_file(wp, &src, &d);
    }
    Some(Box::new(back.again()))
}

fn copy_file(wp: &mut Wp, src: &Path, dst: &Path) {
    if let Err(e) = std::fs::copy(src, dst) {
        wp.flash(&format!("ERROR: {e}"));
    }
}

/// `inner` over (a copy of) the list; in the 6.2 interface as it is (a box).
pub(super) fn over_list(list: &FileList, inner: Box<dyn Screen>) -> Box<dyn Screen> {
    if crate::dlg::on() {
        return inner;
    }
    Box::new(OverList { list: list.clone(), inner })
}

impl Screen for OverList {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.inner.input(wp, i)
    }
    fn kind(&self) -> crate::ui::ScreenKind {
        self.inner.kind()
    }
    fn full_screen(&self) -> bool {
        true
    }
    fn keeps_help_key(&self) -> bool {
        self.inner.keeps_help_key()
    }
    fn take_text(&mut self, s: &str) -> bool {
        self.inner.take_text(s)
    }
    fn pastes(&self) -> bool {
        self.inner.pastes()
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.list.draw_list(wp, g);
        // the menu lines (and the line of the extras) give way to the prompt
        let from = g.rows.saturating_sub(2 + self.list.extra_rows());
        for r in from..g.rows {
            g.fill_row(r, 0, g.cols, ' ', wp.theme.normal);
        }
        wp.hits.borrow_mut().retain(|h| h.row < from);
        g.cursor = None;
        self.inner.draw(wp, g);
    }
}

impl FileList {
    /// An error (a directory that can't be made, a file that can't be
    /// renamed) until the next key: in the place of the menu lines as in
    /// 5.1, in a box in the 6.2 interface.
    fn draw_error(&self, wp: &Wp, g: &mut Grid) {
        let Some(m) = wp.message.as_deref().filter(|m| m.starts_with("ERROR")) else { return };
        if crate::dlg::on() {
            let (w, h) = ((crate::grid::width(m) + 6).min(g.cols), 5.min(g.rows));
            let (x, y) = crate::dlg::place(g, w, h);
            crate::dlg::frame(g, x, y, w, h, "");
            let shown: String = m.chars().take(w.saturating_sub(4)).collect();
            g.text(x + 3.min(w / 2), y + h / 2, &shown, crate::dlg::BOX);
            g.cursor = None;
            return;
        }
        let from = g.rows.saturating_sub(2 + self.extra_rows());
        for r in from..g.rows {
            g.fill_row(r, 0, g.cols, ' ', wp.theme.normal);
        }
        wp.hits.borrow_mut().retain(|h| h.row < from);
        g.text(0, g.rows - 1, m, wp.strong());
        g.cursor = None;
    }

    fn remember(&self, wp: &mut Wp) {
        if self.found.is_some() {
            return;
        }
        let name = self.entries.get(self.sel).map(|e| e.name.clone()).unwrap_or_default();
        wp.last_list = Some((self.dir.clone(), self.pattern.clone(), name));
        let marks: Vec<String> = self.entries.iter().zip(&self.marked).filter(|(_, m)| **m).map(|(e, _)| e.name.clone()).collect();
        LAST_TOP.set(self.top);
        LAST_MARKS.with(|m| *m.borrow_mut() = (self.dir.clone(), marks));
    }

    /// The list shown last time, with the cursor on the same file.
    fn reopen(wp: &Wp) -> Option<FileList> {
        let (dir, pat, name) = wp.last_list.clone()?;
        if !dir.is_dir() {
            return None;
        }
        let mut f = FileList::open(dir, pat);
        if let Some(k) = f.entries.iter().position(|e| e.name == name) {
            f.sel = k;
        }
        // (6.x Redo: and its marks)
        LAST_MARKS.with(|m| {
            let m = m.borrow();
            if m.0 == f.dir && crate::dlg::on() {
                for (k, e) in f.entries.iter().enumerate() {
                    f.marked[k] = !e.special && m.1.contains(&e.name);
                }
            }
        });
        // (in rows of the list: Short Display has two files on each; the
        // cursor in view also after a change of the window or the display)
        let row = f.sel / f.cols();
        f.top = LAST_TOP.get().clamp((row + 1).saturating_sub(f.list_rows(wp.rows).max(1)), row);
        Some(f)
    }

    fn input_inner(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (from Look at Document: a file was deleted, or (un)marked)
        match i {
            Input::Func(Func::Other(look62::LIST_RELOAD)) => {
                let marks: Vec<String> = self.entries.iter().zip(&self.marked).filter(|(_, m)| **m).map(|(e, _)| e.name.clone()).collect();
                *self = self.again();
                for (k, e) in self.entries.iter().enumerate() {
                    self.marked[k] = marks.contains(&e.name);
                }
                return Outcome::Keep;
            }
            Input::Func(Func::Other(look62::LIST_MARK)) => {
                if !self.cur().special && !self.cur().is_dir {
                    self.marked[self.sel] = !self.marked[self.sel];
                }
                return Outcome::Keep;
            }
            _ => {}
        }
        let rows = wp.rows;
        let page = self.list_rows(rows) * self.cols();
        let n = self.entries.len();
        if let Some(ns) = &mut self.name_search {
            match i {
                Input::Char(c) => {
                    ns.push(*c);
                    let pref = ns.to_lowercase();
                    if let Some(k) = self.entries.iter().position(|e| !e.special && e.name.to_lowercase().starts_with(&pref)) {
                        self.sel = k;
                    }
                    return Outcome::Keep;
                }
                Input::Func(Func::Backspace) => {
                    ns.pop();
                    return Outcome::Keep;
                }
                _ => {
                    self.name_search = None;
                    if matches!(i, Input::Func(Func::Enter) | Input::Func(Func::Cancel) | Input::Func(Func::Exit)) {
                        return Outcome::Keep;
                    }
                }
            }
        }
        // (5.1) Home,Up / Home,Down: the first / last entry on the screen or
        // a screen further; Home,Home,Up / Down: the first / last entry;
        // Home,*: (un)mark all
        if !crate::dlg::on() {
            let home = self.homes.pending();
            match self.homes.key(i) {
                crate::homenav::Step::Wait => return Outcome::Keep,
                crate::homenav::Step::Go(nav) => {
                    (self.sel, self.top) = crate::homenav::apply(nav, self.sel, self.top, n, self.cols(), self.list_rows(rows));
                    return Outcome::Keep;
                }
                crate::homenav::Step::Pass if home && *i == Input::Char('*') => return self.input_inner(wp, &Input::Func(Func::MarkText)),
                crate::homenav::Step::Pass => {}
            }
        }
        // the 6.x interface has its own numbers and letters: they become
        // the keys of 5.1 here, or are done there
        let key62;
        let i = if crate::dlg::on() {
            match self.key62(wp, i) {
                Ok(k) => {
                    key62 = k;
                    &key62
                }
                Err(out) => return out,
            }
        } else {
            i
        };
        match i {
            Input::Func(Func::Down) => self.sel = (self.sel + self.cols()).min(n - 1),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(self.cols()),
            Input::Func(Func::Right) => self.sel = (self.sel + 1).min(n - 1),
            Input::Func(Func::Left) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::PgDn) | Input::Func(Func::ScreenDown) => self.sel = (self.sel + page).min(n - 1),
            Input::Func(Func::PgUp) | Input::Func(Func::ScreenUp) => self.sel = self.sel.saturating_sub(page),
            Input::Func(Func::Home) => {}
            Input::Func(Func::End) => self.sel = n - 1,
            Input::Func(Func::GoTo) => self.sel = 0,
            Input::Func(Func::Cancel) | Input::Func(Func::Exit) | Input::Char(' ') | Input::Char('0') => return Outcome::Close,
            Input::Func(Func::SearchFwd) | Input::Char('n') | Input::Char('N') => {
                self.name_search = Some(String::new());
            }
            Input::Char('*') => {
                if !self.cur().special {
                    self.marked[self.sel] = !self.marked[self.sel];
                }
                self.sel = (self.sel + 1).min(n - 1);
            }
            Input::Func(Func::DelEol) => {
                // Alt-F5 / Home,* in WP: (un)mark all — we use Ctrl-End? keep simple
            }
            Input::Func(Func::MarkText) => {
                let any = self.marked.iter().any(|m| *m);
                for (k, e) in self.entries.iter().enumerate() {
                    self.marked[k] = !any && !e.special && !e.is_dir;
                }
            }
            // found files: by relevance or by name
            Input::Char('5') | Input::Char('s') | Input::Char('S') if self.found.is_some() => {
                if let Some(fl) = &mut self.found {
                    fl.by_name = !fl.by_name;
                }
                self.sel = 0;
                self.reload();
            }
            Input::Char('5') | Input::Char('s') | Input::Char('S') => {
                self.long = !self.long;
                more::remember_short(wp, !self.long);
            }
            // the extras of the 5.1 screen: T Tree, U Sort/Setup, I Print List
            Input::Char('t' | 'T' | 'u' | 'U' | 'i' | 'I') | Input::Func(Func::Underline | Func::Setup | Func::Print) if !crate::dlg::on() && crate::dlg::extras() => return self.extra_key(wp, i),
            // (QuickList and QuickFinder come from 6.x: not when Setup hides the extras)
            Input::Char('q') | Input::Char('Q') | Input::Func(Func::Bold) if crate::dlg::extras() => {
                return Outcome::Replace(crate::quickfinder::quicklist(Some(Box::new(self.clone())), self.dir.clone()));
            }
            Input::Char('k') | Input::Char('K') | Input::Func(Func::Indent) if crate::dlg::extras() => {
                return Outcome::Replace(crate::quickfinder::finder(Some(Box::new(self.clone())), self.dir.clone()));
            }
            Input::Char('1') | Input::Char('r') | Input::Char('R') => {
                let e = self.cur().clone();
                if e.is_dir {
                    return Outcome::Keep;
                }
                let p = self.cur_path();
                wp.retrieve(&p);
                return Outcome::Close;
            }
            Input::Func(Func::Enter) | Input::Char('6') | Input::Char('l') | Input::Char('L') => {
                let e = self.cur().clone();
                let p = self.cur_path();
                if e.is_dir {
                    let pat = self.pattern.clone();
                    let q = DirPrompt { text: format!("{}", p.join(&pat).display()).chars().collect(), first: true, change_default: false, back: Some(Box::new(self.clone())), drop: None, focus62: crate::dlg::Focus::new(0) };
                    return Outcome::Replace(over_list(self, Box::new(q)));
                }
                // 1 Next Doc / 2 Prev Doc walk through the files of the list
                let files: Vec<(usize, PathBuf)> = self.entries.iter().enumerate().filter(|(_, e)| !e.is_dir).map(|(k, e)| (k, self.path_of(e))).collect();
                let at = files.iter().position(|f| f.0 == self.sel).unwrap_or(0);
                let mut look = Look::open(&p).in_list(files.clone(), at);
                look.l62.marks = files.iter().map(|f| self.marked[f.0]).collect();
                return Outcome::Push(Box::new(look));
            }
            Input::Char('7') | Input::Char('o') | Input::Char('O') => {
                let start = self.cur_path();
                let start = if self.cur().is_dir { start } else { self.dir.clone() };
                let back = self.clone();
                let q = Prompt::for_file("New directory =", &format!("{}", start.display()), move |wp, s| {
                    let Some(s) = s.filter(|s| !s.trim().is_empty()) else { return Some(Box::new(back.again())) };
                    let p = normalize(&wp.resolve_path(&s));
                    if !p.is_dir() {
                        return Some(create_question(&s, p, Some(back)));
                    }
                    // the default directory from now on, and "Dir <it>\*.*":
                    // Enter lists it, Cancel goes back to this list (5.1)
                    wp.cwd = p.clone();
                    Some(over_list(&back, dir_prompt_over(&p.join("*.*").display().to_string(), &back)))
                });
                return Outcome::Replace(over_list(self, q));
            }
            // (5.1: the Delete key is choice 2, measured on the real 5.1)
            Input::Char('2') | Input::Char('d') | Input::Char('D') => return self.delete_files(wp),
            Input::Func(Func::Del) if !crate::dlg::on() => return self.delete_files(wp),
            Input::Char('3') | Input::Char('m') | Input::Char('M') => {
                return self.marked_or_not(wp, "Move", |_, list, srcs| Some(list.ask_dir("Move marked files to:", srcs, move_files)), |_, list| list.ask_name());
            }
            Input::Char('8') | Input::Char('c') | Input::Char('C') => {
                return self.marked_or_not(
                    wp,
                    "Copy",
                    |_, list, srcs| Some(list.ask_dir("Copy all marked files to:", srcs, copy_files)),
                    |_, list| {
                        if list.cur().special || list.cur().is_dir {
                            return None;
                        }
                        let (src, back) = (list.cur_path(), list.clone());
                        Some(over_list(&list, Prompt::for_file("Copy this file to:", "", move |wp, s| {
                            let Some(s) = s.filter(|s| !s.trim().is_empty()) else { return Some(Box::new(back.again())) };
                            let dst = back.typed_path(wp, &s);
                            copy_files(wp, back, vec![src], dst)
                        })))
                    },
                );
            }
            Input::Char('9') | Input::Char('f') | Input::Char('F') => {
                let back = self.clone();
                return Outcome::Replace(over_list(self, Prompt::new("Word pattern:", "", move |_wp, s| {
                    let mut f = back.again();
                    if let Some(word) = s.filter(|s| !s.trim().is_empty()) {
                        let w = word.to_lowercase();
                        let keep: Vec<Entry> = f
                            .entries
                            .iter()
                            .filter(|e| {
                                e.special || e.is_dir || {
                                    let p = f.path_of(e);
                                    crate::fileio::load(&p)
                                        .map(|d| d.plain_text(0, d.len()).to_lowercase().contains(&w))
                                        .unwrap_or(false)
                                }
                            })
                            .cloned()
                            .collect();
                        // (a list of found files has no "." to stay on)
                        if !keep.is_empty() {
                            f.marked = vec![false; keep.len()];
                            f.entries = keep;
                            f.sel = 0;
                        }
                    }
                    Some(Box::new(f))
                })));
            }
            Input::Char('4') | Input::Char('p') | Input::Char('P') => return self.print_files(wp),
            _ => {}
        }
        // keep selection visible
        let vis = self.list_rows(rows);
        let row = self.sel / self.cols();
        if row < self.top {
            self.top = row;
        } else if row >= self.top + vis {
            self.top = row + 1 - vis;
        }
        Outcome::Keep
    }

    fn draw_list(&self, wp: &Wp, g: &mut Grid) {
        let th = &wp.theme;
        let st = th.normal;
        g.clear(st);
        // the two lines of the head in the colours of the bars (the cursor
        // bar of the list, Reveal Codes): red in the colours of 5.1; under
        // them a line of the screen's own colour, as in 5.1
        let hst = th.block;
        g.fill_row(0, 0, g.cols, ' ', hst);
        g.fill_row(1, 0, g.cols, ' ', hst);
        let now = fmt_time(SystemTime::now());
        let head = format!("{}", self.dir.join(&self.pattern).display());
        g.text(1, 0, &format!("{} {}", now.0, now.1), hst);
        let dtitle = match &self.found {
            Some(fl) => fl.title.clone(),
            None => format!("Directory {head}"),
        };
        let x = if dtitle.chars().count() + 20 < g.cols { 20 } else { 0 };
        let dshow: String = dtitle.chars().take(g.cols.saturating_sub(x)).collect();
        g.text(x, 0, &dshow, hst);
        let docsize = wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len()).len();
        let (free, _total) = crate::sys::disk_space(&self.dir).unwrap_or((0, 0));
        let used: u64 = self.entries.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();
        let files = self.entries.iter().filter(|e| !e.is_dir).count();
        g.text(
            0,
            1,
            &format!(
                "Document size:{:>8}  Free:{:>16}  Used:{:>12}  Files:{:>5}",
                fmt_thousands(docsize as u64),
                fmt_thousands(free),
                fmt_thousands(used),
                files
            ),
            hst,
        );
        let vis = self.list_rows(g.rows);
        if let Some(err) = &self.error {
            g.text(1, 3, err, st);
        }
        let colw = g.cols / self.cols();
        for r in 0..vis {
            for c in 0..self.cols() {
                let k = (self.top + r) * self.cols() + c;
                let Some(e) = self.entries.get(k) else { continue };
                let x = c * colw;
                let y = 3 + r;
                let mark = if self.marked[k] { '*' } else { ' ' };
                let text = if self.long {
                    let size = if e.is_dir { "<Dir>".to_string() } else { fmt_thousands(e.size) };
                    let (d, t) = e.modified.map(fmt_time).unwrap_or_default();
                    let label = match e.name.as_str() {
                        "." if e.special => ".  Current".to_string(),
                        ".." if e.special => ".. Parent".to_string(),
                        n => n.to_string(),
                    };
                    let namew = g.cols.saturating_sub(36);
                    if let Some(p) = &e.path {
                        // a found file: its hits, the name, then where it is
                        let dir = p.parent().map(|d| d.display().to_string()).unwrap_or_default();
                        let namew = namew.saturating_sub(6);
                        // of a long folder name the end is shown
                        let room = namew.saturating_sub(label.chars().count() + 4).max(8);
                        let n = dir.chars().count();
                        let dir = if n > room { format!("…{}", dir.chars().skip(n + 1 - room).collect::<String>()) } else { dir };
                        let label = format!("{label}  ({dir})");
                        let mut name: String = label.chars().take(namew).collect();
                        if label.chars().count() > namew {
                            name.pop();
                            name.push('…');
                        }
                        format!("{mark}{:>5} {name:<namew$} {size:>13}  {d} {t}", e.hits)
                    } else {
                        // (with descriptive names shown: the name of the summary first)
                        let label = if e.special { label } else { self.shown_name(e, namew) };
                        let mut name: String = label.chars().take(namew).collect();
                        if label.chars().count() > namew {
                            name.pop();
                            name.push('…');
                        }
                        format!("{mark}{name:<namew$} {size:>13}  {d} {t}")
                    }
                } else {
                    let size = if e.is_dir { "<Dir>".to_string() } else { fmt_thousands(e.size) };
                    let (d, t) = e.modified.map(fmt_time).unwrap_or_default();
                    let label = match e.name.as_str() {
                        "." => ".  Current".to_string(),
                        ".." => ".. Parent".to_string(),
                        n => n.to_string(),
                    };
                    let mut name: String = label.chars().take(12).collect();
                    if label.chars().count() > 12 {
                        name.pop();
                        name.push('…');
                    }
                    format!("{mark}{name:<12}{size:>10} {d} {}", &t[..t.len().min(6)])
                };
                let sty = if k == self.sel { th.block } else { st };
                let shown: String = text.chars().take(colw.saturating_sub(1)).collect();
                g.text(x, y, &shown, sty);
                wp.hit(y, x, x + colw.saturating_sub(1), crate::ui::HitAction::Select(k));
                if self.cols() == 2 && c == 0 {
                    g.put(colw - 1, y, '│', st);
                }
            }
        }
        // (Name Search takes the place of the menu and of the extras)
        if self.name_search.is_none() {
            self.draw_extras(wp, g);
        }
        // bottom menu
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', st);
        if let Some(ns) = &self.name_search {
            g.text(0, row, &format!("(Name Search; Enter or arrows to Exit) {ns}"), st);
        } else {
            let items = match &self.found {
                Some(fl) if fl.by_name => "1 ~Retrieve; 2 ~Delete; 3 ~Move/Rename; 4 ~Print; 5 ~Sort by Relevance; 6 ~Look;",
                Some(_) => "1 ~Retrieve; 2 ~Delete; 3 ~Move/Rename; 4 ~Print; 5 ~Sort by Name; 6 ~Look;",
                None => "1 ~Retrieve; 2 ~Delete; 3 ~Move/Rename; 4 ~Print; 5 ~Short/Long Display; 6 ~Look;",
            };
            // (QuickList and QuickFinder come from 6.x: not listed when Setup hides the extras)
            let items2 = if crate::dlg::extras() { "7 ~Other Directory; 8 ~Copy; 9 ~Find; N ~Name Search; ~QuickList; Quic~kFinder: " } else { "7 ~Other Directory; 8 ~Copy; 9 ~Find; N ~Name Search: " };
            g.text_menu(0, row - 1, items, st, th.bold);
            let c = g.text_menu(0, row, items2, st, th.bold);
            // clickable menu items: the number, or the marked letter
            for (r, line) in [(row - 1, items), (row, items2)] {
                let mut x = 0;
                for part in line.trim_end_matches([';', ':', ' ']).split("; ") {
                    let first = part.chars().next().unwrap_or(' ');
                    let key = if first.is_ascii_digit() { first } else { part.split('~').nth(1).and_then(|s| s.chars().next()).unwrap_or(' ') };
                    let w = part.chars().filter(|&c| c != '~').count();
                    wp.hit(r, x, x + w, crate::ui::HitAction::Input(Input::Char(key)));
                    x += w + 2;
                }
            }
            g.text(c, row, "6", wp.strong());
            g.cursor = Some((c, row));
        }
    }
}

/// "6 Look" — read-only view of a file.
pub struct Look {
    title: String,
    lines: Vec<String>,
    top: usize,
    /// The files of the list this one was opened from (entry number and
    /// path), and which of them is shown: 1 Next Doc, 2 Prev Doc.
    files: Vec<(usize, PathBuf)>,
    at: usize,
    /// (the summary shown first, or the picture)
    more: more::LookMore,
    /// (6.x: Look at Document, with a cursor, a block, a search)
    l62: look62::State,
    /// 5.1: Home pressed (Home,Home,Up / Down: the start / end)
    homes: crate::homenav::HomeKeys,
}

impl Look {
    pub fn open(p: &Path) -> Look {
        let (text, more) = more::look_load(p);
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let chars: Vec<char> = para.chars().collect();
            if chars.is_empty() {
                lines.push(String::new());
            }
            // (6.x: the scroll bar takes the last columns)
            for ch in chars.chunks(if crate::dlg::on() { 76 } else { 78 }) {
                lines.push(ch.iter().collect());
            }
        }
        Look { title: format!("File: {}", crate::ui::short_path(&p.display().to_string(), 72)), lines, top: 0, files: vec![], at: 0, more, l62: Default::default(), homes: Default::default() }
    }

    fn in_list(mut self, files: Vec<(usize, PathBuf)>, at: usize) -> Look {
        self.files = files;
        self.at = at;
        self
    }

    /// 1 Next Doc / 2 Prev Doc: show the next (previous) file of the list
    /// and move the cursor of the list to it.
    fn step(&mut self, wp: &mut Wp, fwd: bool) {
        let to = if fwd { self.at + 1 } else { self.at.wrapping_sub(1) };
        let Some((entry, p)) = self.files.get(to).cloned() else {
            return;
        };
        let files = std::mem::take(&mut self.files);
        let marks = std::mem::take(&mut self.l62.marks);
        *self = Look::open(&p).in_list(files, to);
        self.l62.marks = marks;
        if let Some(mut list) = wp.screens.pop() {
            if list.kind() == crate::ui::ScreenKind::List {
                list.mouse_select(wp, entry, false);
                // (a key that does nothing: the list scrolls to its cursor)
                list.input(wp, &Input::Func(Func::Other(SHOW_CUR)));
            }
            wp.screens.push(list);
        }
    }
}

impl Screen for Look {
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // 6.x: Look at Document (its summary and pictures as before)
        if crate::dlg::on() && !self.more.showing && !self.more.is_picture() {
            if matches!(i, Input::Char('l' | 'L')) && !self.more.summary.is_empty() {
                self.more.showing = true;
                return Outcome::Keep;
            }
            return self.input62(wp, i);
        }
        if let Some(out) = self.more_input(wp, i) {
            return out;
        }
        let h = wp.rows.saturating_sub(3);
        // Home,Home,Up / Down: the start / end of the document; Home,Up /
        // Home,Down: a screen up / down (5.1 moves a cursor there first)
        let end = self.lines.len().saturating_sub(h.max(1));
        match self.homes.key(i) {
            crate::homenav::Step::Wait => return Outcome::Keep,
            crate::homenav::Step::Go(nav) => {
                self.top = match nav {
                    crate::homenav::Nav::First => 0,
                    crate::homenav::Nav::Last => end,
                    crate::homenav::Nav::ScreenUp => self.top.saturating_sub(h),
                    crate::homenav::Nav::ScreenDown => (self.top + h).min(end.max(self.top)),
                };
                return Outcome::Keep;
            }
            crate::homenav::Step::Pass => {}
        }
        match i {
            Input::Func(Func::Down) => self.top = (self.top + 1).min(self.lines.len().saturating_sub(1)),
            Input::Func(Func::Up) => self.top = self.top.saturating_sub(1),
            Input::Func(Func::PgDn) | Input::Func(Func::ScreenDown) => {
                self.top = (self.top + h).min(self.lines.len().saturating_sub(1))
            }
            Input::Func(Func::PgUp) | Input::Func(Func::ScreenUp) => self.top = self.top.saturating_sub(h),
            Input::Func(Func::Home) => {}
            Input::Char('1' | 'n' | 'N') if !self.files.is_empty() => self.step(wp, true),
            Input::Char('2' | 'p' | 'P') if !self.files.is_empty() => self.step(wp, false),
            _ => return Outcome::Close,
        }
        Outcome::Keep
    }
    fn draw_pixels(&self, wp: &Wp, buf: &mut [u32], w: usize, h: usize, cell_h: usize) -> bool {
        self.more_pixels(wp, buf, w, h, cell_h)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if self.more_draw(wp, g) {
            return;
        }
        if crate::dlg::on() {
            return self.draw62(wp, g);
        }
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, &self.title, wp.strong());
        g.fill_row(1, 0, g.cols, '─', st);
        for (r, l) in self.lines.iter().skip(self.top).take(g.rows.saturating_sub(3)).enumerate() {
            g.text(1, 2 + r, l, st);
        }
        g.text_menu(0, g.rows - 1, "Look: 1 ~Next Doc; 2 ~Prev Doc: 0", st, wp.theme.bold);
        self.more_foot(wp, g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wild() {
        assert!(wild_match("*.*", "Mein Brief.docx"));
        assert!(wild_match("*.docx", "Mein Brief.DOCX"));
        assert!(!wild_match("*.txt", "a.docx"));
        assert!(wild_match("br?ef*", "Brief 2.txt"));
    }
    #[test]
    #[cfg(windows)] // \\server\share paths exist only on Windows
    fn norm_unc() {
        let p = normalize(Path::new(r"\\server\share\a\..\b"));
        assert_eq!(p.to_string_lossy().replace('/', "\\"), r"\\server\share\b");
    }
    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(fmt_thousands(1234567), "1,234,567");
    }
}

#[cfg(test)]
mod home_dir_tests {
    use crate::grid::Grid;
    use crate::keys::{Func, Input};
    use crate::ui::Wp;

    fn bottom(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..80).map(|c| g.get(c, 24).unwrap().ch).collect()
    }

    #[test]
    fn f5_f5_returns_to_the_last_list() {
        let dir = std::env::temp_dir().join(format!("bsw51-f5f5-{}", std::process::id()));
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        for n in ["a.txt", "b.txt", "c.txt"] {
            std::fs::write(sub.join(n), "x").unwrap();
        }
        let mut wp = Wp::new(80, 25);
        wp.cwd = dir.clone();
        // list the sub-folder and put the cursor on b.txt
        wp.input(Input::Func(Func::List));
        for c in sub.display().to_string().chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        for _ in 0..3 {
            wp.input(Input::Func(Func::Down));
        }
        assert_eq!(wp.last_list.as_ref().map(|l| l.2.as_str()), Some("b.txt"));
        wp.input(Input::Func(Func::Cancel));
        assert!(!wp.has_screens());
        // F5, F5: the same folder again, cursor on b.txt
        wp.input(Input::Func(Func::List));
        wp.input(Input::Func(Func::List));
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let top: String = (0..80).map(|c| g.get(c, 1).unwrap().ch).collect();
        assert!(top.contains("Files:    3"), "{top}");
        assert!(wp.last_list.as_ref().is_some_and(|l| l.0.ends_with("sub")));
        assert_eq!(wp.last_list.as_ref().map(|l| l.2.as_str()), Some("b.txt"));
        // typing a name at the prompt still lists that folder instead
        wp.input(Input::Func(Func::Cancel));
        wp.input(Input::Func(Func::List));
        for c in dir.display().to_string().chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::List));
        assert!(wp.last_list.as_ref().is_some_and(|l| !l.0.ends_with("sub")));
    }

    #[test]
    fn f5_always_suggests_the_home_directory() {
        let home = std::env::temp_dir().join("bsw51-home-test");
        let other = home.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let mut wp = Wp::new(80, 25);
        wp.settings.default_dir = Some(home.clone());
        wp.cwd = other.clone(); // e.g. after F5 → 7 Other Directory
        wp.input(Input::Func(Func::List));
        let line = bottom(&wp);
        assert!(line.contains(&format!("Dir {}", home.join("*.*").display())), "{line}");
        wp.input(Input::Func(Func::Cancel));
        // without a home directory: the current directory, as in 5.1
        wp.settings.default_dir = None;
        wp.input(Input::Func(Func::List));
        assert!(bottom(&wp).contains(&format!("Dir {}", other.join("*.*").display())));
    }
}

#[cfg(test)]
mod look_tests {
    use crate::grid::Grid;
    use crate::keys::{Func, Input};
    use crate::ui::Wp;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn look_moves_to_the_next_and_previous_file() {
        let dir = std::env::temp_dir().join(format!("bsw51-look-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("zdir")).unwrap();
        for (n, t) in [("a.txt", "first file"), ("b.txt", "second file"), ("c.txt", "third file")] {
            std::fs::write(dir.join(n), t).unwrap();
        }
        let mut wp = Wp::new(80, 25);
        wp.cwd = dir.clone();
        wp.input(Input::Func(Func::List));
        for c in dir.display().to_string().chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        // onto a.txt, then 6 Look
        while wp.last_list.as_ref().map(|l| l.2.as_str()) != Some("a.txt") {
            wp.input(Input::Func(Func::Right));
        }
        wp.input(Input::Char('6'));
        let s = screen(&wp);
        assert!(s.contains("first file") && s.contains("Look: 1 Next Doc; 2 Prev Doc: 0"), "{s}");
        // 1 Next Doc twice, then there is no further file: stays
        wp.input(Input::Char('1'));
        assert!(screen(&wp).contains("second file"));
        assert_eq!(wp.last_list.as_ref().map(|l| l.2.as_str()), Some("b.txt"));
        wp.input(Input::Char('1'));
        wp.input(Input::Char('1'));
        let s = screen(&wp);
        assert!(s.contains("third file") && s.contains("c.txt"), "{s}");
        // 2 Prev Doc
        wp.input(Input::Char('2'));
        assert!(screen(&wp).contains("second file"));
        // leaving Look: the cursor of the list is on the file shown last
        wp.input(Input::Func(Func::Exit));
        assert_eq!(wp.last_list.as_ref().map(|l| l.2.as_str()), Some("b.txt"));
        wp.input(Input::Char('6'));
        assert!(screen(&wp).contains("second file"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod over_list_tests {
    //! The head of List Files in the colours of the bars, and the prompts
    //! asked from the list shown under the list, as in 5.1.
    use crate::grid::Grid;
    use crate::keys::{Func, Input};
    use crate::ui::{Theme, Wp};

    fn draw(wp: &Wp) -> Grid {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        g
    }

    fn text(g: &Grid) -> Vec<String> {
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect()).collect()
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let dir = std::env::temp_dir().join(format!("bsw51-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("zsub")).unwrap();
        for n in ["a.txt", "b.txt"] {
            std::fs::write(dir.join(n), "x").unwrap();
        }
        dir
    }

    fn list(wp: &mut Wp, dir: &std::path::Path) {
        wp.input(Input::Func(Func::List));
        for c in dir.display().to_string().chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
    }

    fn onto(wp: &mut Wp, name: &str) {
        wp.input(Input::Func(Func::GoTo));
        for _ in 0..20 {
            if wp.last_list.as_ref().map(|l| l.2.as_str()) == Some(name) {
                return;
            }
            wp.input(Input::Func(Func::Right));
        }
        panic!("{name} not in the list");
    }

    #[test]
    fn the_head_has_the_colours_of_the_bars() {
        let dir = folder("head");
        for theme in [Theme::hers(), Theme::wp_blue(), Theme::mono()] {
            let mut wp = Wp::new(80, 25);
            wp.theme = theme;
            list(&mut wp, &dir);
            let g = draw(&wp);
            let t = text(&g);
            assert!(t[0].contains("Directory") && t[1].contains("Document size"), "{t:#?}");
            for (c, r) in [(0, 0), (40, 0), (79, 0), (0, 1), (79, 1)] {
                let cell = g.get(c, r).unwrap();
                assert_eq!((cell.fg, cell.bg), (wp.theme.block.fg, wp.theme.block.bg), "{c},{r}");
            }
            // the line under the head and the list: the screen's colours
            for (c, r) in [(0, 2), (79, 2), (79, 5)] {
                let cell = g.get(c, r).unwrap();
                assert_eq!((cell.ch, cell.bg), (' ', wp.theme.normal.bg), "{c},{r}");
            }
        }
        // in her colours (those of 5.1 as she has them): light grey on red
        assert_eq!((Theme::hers().block.fg, Theme::hers().block.bg), (crate::grid::pal::LGRAY, crate::grid::pal::RED));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prompts_keep_the_list_on_the_screen() {
        let dir = folder("over");
        let mut wp = Wp::new(80, 25);
        wp.cwd = dir.clone();
        // (key, the file the cursor is on, what the bottom line asks, how to leave)
        let cases: [(Input, &str, String, Input); 9] = [
            (Input::Func(Func::Enter), "zsub", format!("Dir {}", dir.join("zsub").join("*.*").display()), Input::Func(Func::Cancel)),
            (Input::Char('6'), "zsub", format!("Dir {}", dir.join("zsub").join("*.*").display()), Input::Func(Func::Cancel)),
            (Input::Func(Func::Enter), "..", "Dir ".to_string(), Input::Func(Func::Cancel)),
            // (the path itself may be scrolled: temp folders have long names on some systems)
            (Input::Char('7'), "a.txt", "New directory = ".to_string(), Input::Func(Func::Cancel)),
            (Input::Char('3'), "a.txt", "New name:".to_string(), Input::Func(Func::Cancel)),
            (Input::Char('8'), "a.txt", "Copy this file to:".to_string(), Input::Func(Func::Cancel)),
            (Input::Char('9'), "a.txt", "Word pattern:".to_string(), Input::Func(Func::Cancel)),
            (Input::Char('2'), "a.txt", "Delete ".to_string(), Input::Char('n')),
            (Input::Char('n'), "a.txt", "(Name Search".to_string(), Input::Func(Func::Enter)),
        ];
        for (key, on, asks, leave) in cases {
            if !wp.has_screens() {
                list(&mut wp, &dir);
            }
            onto(&mut wp, on);
            wp.input(key.clone());
            let t = text(&draw(&wp));
            assert!(t[24].starts_with(&asks), "{key:?}: {t:#?}");
            assert!(t[0].contains("Directory") && t[1].contains("Document size"), "{key:?}: {t:#?}");
            assert!(t.iter().any(|l| l.contains("a.txt")) && t.iter().any(|l| l.contains("b.txt")), "{key:?}: {t:#?}");
            // the menu gave way to the prompt
            assert!(!t.iter().any(|l| l.contains("Retrieve") || l.contains("Other Directory") || l.contains("Tree F8")), "{key:?}: {t:#?}");
            wp.input(leave.clone());
            // Cancel (or No) goes back to the list, not to the document (issue #11)
            let t = text(&draw(&wp));
            assert!(wp.has_screens() && t[0].contains("Directory") && t.iter().any(|l| l.contains("Other Directory")), "{key:?}, {leave:?}: {t:#?}");
        }
        // Esc, where it is Cancel, at the Dir prompt of a directory too
        onto(&mut wp, "zsub");
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Esc));
        assert!(wp.has_screens() && text(&draw(&wp))[0].contains("Directory"));
        // at the Dir prompt of F5 from the document, Cancel goes back to the document
        while wp.has_screens() {
            wp.input(Input::Func(Func::Exit));
        }
        wp.input(Input::Func(Func::List));
        wp.input(Input::Func(Func::Cancel));
        assert!(!wp.has_screens());
        // nothing was deleted, moved or copied
        assert!(dir.join("a.txt").exists() && dir.join("b.txt").exists() && dir.join("zsub").is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
