//! More of List Files / the File Manager (from 6.x): the order of the list
//! and what it shows (Sort/Setup), descriptive names and types out of the
//! document summaries, Print List, and Look at a summary or at a picture.

use super::*;
use crate::dlg;
use crate::ui::HitAction;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::Read;

/// The orders of the list: id in the settings, label of the box, name in the list's frame.
pub const SORTS: [(&str, &str, &str); 7] = [
    ("name", "~Filename", "Filename"),
    ("ext", "~Extension", "Extension"),
    ("date", "~Date/Time", "Date/Time"),
    ("size", "~Size", "Size"),
    ("descname", "Descriptive ~Name", "Desc. Name"),
    ("desctype", "Descriptive ~Type", "Desc. Type"),
    ("none", "N~o Sort", "No Sort"),
];

/// What Sort/Setup sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Opts {
    /// Index into `SORTS`.
    pub sort: u8,
    pub descending: bool,
    /// The list shows descriptive names and types.
    pub names: bool,
    /// Only WordPerfect documents are listed.
    pub wp_only: bool,
    /// Print List in small type.
    pub compressed: bool,
    /// Short Display: names only (5.1: List Files, 5 Short/Long Display).
    pub short: bool,
}

impl Opts {
    /// From the settings file: words with commas between them.
    pub fn parse(s: &str) -> Opts {
        let mut o = Opts::default();
        for w in s.split([',', ' ']).map(|w| w.trim().to_ascii_lowercase()) {
            match w.as_str() {
                "descending" => o.descending = true,
                "names" => o.names = true,
                "wponly" => o.wp_only = true,
                "compressed" => o.compressed = true,
                "short" => o.short = true,
                w => {
                    if let Some(k) = SORTS.iter().position(|s| s.0 == w) {
                        o.sort = k as u8;
                    }
                }
            }
        }
        o
    }

    pub fn text(&self) -> String {
        let mut v = vec![SORTS[self.sort as usize % SORTS.len()].0];
        for (on, w) in [(self.descending, "descending"), (self.names, "names"), (self.wp_only, "wponly"), (self.compressed, "compressed"), (self.short, "short")] {
            if on {
                v.push(w);
            }
        }
        // (the defaults: nothing to keep)
        if v == ["name"] { String::new() } else { v.join(",") }
    }

    pub fn sort_name(&self) -> &'static str {
        SORTS[self.sort as usize % SORTS.len()].2
    }
}

thread_local! {
    /// What holds now (Sort/Setup, OK: until the program ends).
    static OPTS: Cell<Opts> = const { Cell::new(Opts { sort: 0, descending: false, names: false, wp_only: false, compressed: false, short: false }) };
    /// The defaults of the settings file as they were taken last.
    static SAVED: RefCell<String> = const { RefCell::new(String::new()) };
    /// The text handed to the printer last (the tests read it).
    static PRINTED: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn opts() -> Opts {
    OPTS.with(|o| o.get())
}

pub fn set_opts(o: Opts) {
    OPTS.with(|c| c.set(o));
}

/// The settings were read or changed: new defaults replace what holds now.
pub fn apply_saved(s: &str) {
    SAVED.with(|v| {
        if *v.borrow() != s {
            *v.borrow_mut() = s.to_string();
            set_opts(Opts::parse(s));
        }
    });
}

/// 5, Short/Long Display: it holds from now on and is the default at once
/// (in 5.1 it is a setting); nothing else of what holds now is saved.
pub(super) fn remember_short(wp: &mut Wp, short: bool) {
    OPTS.with(|c| c.set(Opts { short, ..c.get() }));
    let t = SAVED.with(|v| {
        let mut d = Opts::parse(&v.borrow());
        d.short = short;
        let t = d.text();
        // (so that the settings applied again do not undo what holds now)
        *v.borrow_mut() = t.clone();
        t
    });
    if wp.settings.file_manager != t {
        crate::setup::change(wp, move |s| s.file_manager = t);
    }
}

/// The text handed to the printer last.
#[allow(dead_code)]
pub fn last_printed() -> Option<String> {
    PRINTED.with(|p| p.borrow().clone())
}

pub(super) fn fit(s: &str, w: usize) -> String {
    let mut t: String = s.chars().take(w).collect();
    if s.chars().count() > w && w > 0 {
        t.pop();
        t.push('…');
    }
    t
}

// ---------------------------------------------------------- summaries

fn u16le(b: &[u8], o: usize) -> usize {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize).unwrap_or(0)
}
fn u32le(b: &[u8], o: usize) -> usize {
    b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize).unwrap_or(0)
}

/// Text of a 5.x prefix packet up to its NUL (extended characters are `C0 char set C0`).
fn wp5_str(b: &[u8]) -> String {
    let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
    let (mut s, mut i) = (String::new(), 0);
    while i < b.len() {
        if b[i] == 0xC0 && i + 3 < b.len() && b[i + 3] == 0xC0 {
            s.push_str(&crate::wpchars::wp_to_string(b[i + 2], b[i + 1] as u16));
            i += 4;
            continue;
        }
        if (0x20..0x7F).contains(&b[i]) {
            s.push(b[i] as char);
        }
        i += 1;
    }
    s.trim().to_string()
}

/// Descriptive name and type of a 5.x file (`b`: the file up to its text).
fn wp5_summary(b: &[u8]) -> Option<(String, String)> {
    let (mut pos, mut blocks) = (16usize, 0);
    while pos != 0 && pos + 50 <= b.len() && blocks < 1000 && u16le(b, pos) == 0xFFFB {
        blocks += 1;
        for k in 1..u16le(b, pos + 2).clamp(1, 5) {
            let o = pos + 10 * k;
            let (t, ln, off) = (u16le(b, o), u32le(b, o + 2), u32le(b, o + 6));
            if t != 1 || off >= b.len() {
                continue;
            }
            let d = &b[off..(off + ln).min(b.len())];
            let v51 = d.last() == Some(&0xFF);
            // 5.1: fields of a fixed size (date 26, name 68, type 21); 5.0: strings
            if v51 && d.len() > 115 && d[25] == 0 && d[114] == 0 {
                return Some((wp5_str(&d[26..94]), wp5_str(&d[94..115])));
            }
            let mut parts = d.split(|&c| c == 0).skip(1);
            let name = parts.next().map(wp5_str).unwrap_or_default();
            let ty = if v51 { parts.next().map(wp5_str).unwrap_or_default() } else { String::new() };
            return Some((name, ty));
        }
        pos = u32le(b, pos + 6);
    }
    None
}

/// Descriptive name and type of a 6.x file (`b`: the file up to its text).
fn wp6_summary(b: &[u8]) -> Option<(String, String)> {
    let ih = u16le(b, 14).max(16);
    let n = u16le(b, ih + 2).min(b.len() / 14 + 1);
    for k in 1..n {
        let e = ih + 14 * k;
        if b.get(e + 1) != Some(&0x12) {
            continue;
        }
        let (size, off) = (u32le(b, e + 6), u32le(b, e + 10));
        let d = b.get(off..(off.saturating_add(size)).min(b.len()))?;
        let (mut name, mut ty, mut q) = (String::new(), String::new(), 0);
        // records: size, tag, four bytes, the text as character words
        while q + 8 <= d.len() {
            let (size, tag) = (u16le(d, q), u16le(d, q + 2));
            let Some(rec) = d.get(q + 8..q + size).filter(|_| size >= 8) else { break };
            let text = || {
                let mut s = String::new();
                for w in rec.chunks_exact(2).map(|w| u16::from_le_bytes([w[0], w[1]])).take_while(|&w| w != 0) {
                    let (ch, set) = ((w & 0xFF) as u8, (w >> 8) as u8);
                    if set != 0 {
                        s.push_str(&crate::wpchars::wp_to_string(set, ch as u16));
                    } else if (0x20..0x7F).contains(&ch) {
                        s.push(ch as char);
                    }
                }
                s.trim().to_string()
            };
            match tag {
                0x11 => name = text(),
                0x12 => ty = text(),
                _ => {}
            }
            q += size;
        }
        return Some((name, ty));
    }
    None
}

/// The text of the first `<tag>` of a piece of XML.
fn xml_tag(xml: &str, tag: &str) -> String {
    let Some(a) = xml.find(&format!("<{tag}")) else { return String::new() };
    let rest = &xml[a..];
    let Some(gt) = rest.find('>') else { return String::new() };
    if rest[..gt].ends_with('/') {
        return String::new();
    }
    let body = &rest[gt + 1..];
    let body = &body[..body.find(&format!("</{tag}>")).unwrap_or(0)];
    body.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&").trim().to_string()
}

/// Title and category of a .docx or .odt (only that part of the package is read).
fn zip_summary(f: std::fs::File) -> Option<(String, String)> {
    let mut z = zip::ZipArchive::new(f).ok()?;
    for (part, ty) in [("docProps/core.xml", "cp:category"), ("meta.xml", "")] {
        let Ok(e) = z.by_name(part) else { continue };
        let mut s = String::new();
        e.take(1 << 20).read_to_string(&mut s).ok()?;
        return Some((xml_tag(&s, "dc:title"), if ty.is_empty() { String::new() } else { xml_tag(&s, ty) }));
    }
    None
}

/// Is the file a WordPerfect document (by its first bytes)?
pub fn is_wp_doc(p: &Path) -> bool {
    let mut h = [0u8; 10];
    std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut h)).is_ok() && h.starts_with(b"\xFFWPC") && h[8] == 1 && h[9] == 0x0A
}

/// The descriptive name and type of a document's summary, read from the
/// head of the file (WordPerfect 5.x and 6.x) or the properties part of
/// the package (.docx, .odt): the text of the document is not loaded.
/// `None`: no summary, or not such a file.
pub fn summary_of(p: &Path) -> Option<(String, String)> {
    let mut f = std::fs::File::open(p).ok()?;
    let mut head = [0u8; 16];
    f.read_exact(&mut head).ok()?;
    let r = if head.starts_with(b"\xFFWPC") && head[8] == 1 && head[9] == 0x0A {
        // (bytes 4 to 7: where the text begins; the summary lies before it)
        let want = u32le(&head, 4).clamp(16, 1 << 20) as u64;
        let mut b = head.to_vec();
        f.take(want - 16).read_to_end(&mut b).ok()?;
        if head[10] == 0 { wp5_summary(&b) } else { wp6_summary(&b) }
    } else if head.starts_with(b"PK\x03\x04") {
        zip_summary(f)
    } else {
        None
    };
    r.filter(|(n, t)| !n.is_empty() || !t.is_empty())
}

/// What a list knows of its files' summaries (read once per file as it is on disk).
#[derive(Clone, Default)]
pub struct State {
    desc: RefCell<HashMap<PathBuf, (Option<SystemTime>, u64, Option<(String, String)>)>>,
}

// ------------------------------------------------------------ printing

/// Prints plain text in a typewriter face (small when `compressed`) through
/// the print path of the program: nothing leaves a headless run or a test.
pub fn print_text(wp: &mut Wp, text: &str, title: &str, compressed: bool) {
    PRINTED.with(|p| *p.borrow_mut() = Some(text.to_string()));
    let mut d = crate::doc::Document::from_text(text);
    d.init.font = crate::doc::FontSpec { name: "Courier New".into(), size_cpt: if compressed { 700 } else { 1000 } };
    let mut ed = crate::editor::Editor::with_doc(d, None);
    ed.set_metrics(Box::new(crate::fonts::TtfMetrics::new()));
    let m = crate::fonts::TtfMetrics::new();
    let pages = crate::pagex::sheets(&ed.doc, crate::page::build_pages(&ed.doc, &ed.layout, &m), &ed.layout);
    crate::print::send_to_printer(wp, &pages, title);
}

/// How many characters a printed line holds.
fn print_width(compressed: bool) -> usize {
    if compressed { 110 } else { 78 }
}

// ------------------------------------------------------------ the list

impl FileList {
    /// Descriptive name and type of a file of the list.
    pub(super) fn desc(&self, e: &Entry) -> Option<(String, String)> {
        if e.is_dir || e.special {
            return None;
        }
        let p = self.path_of(e);
        if let Some((m, size, d)) = self.more.desc.borrow().get(&p) {
            if *m == e.modified && *size == e.size {
                return d.clone();
            }
        }
        let d = summary_of(&p);
        self.more.desc.borrow_mut().insert(p, (e.modified, e.size, d.clone()));
        d
    }

    /// The files in the order Sort/Setup names (and only the documents, if it says so).
    pub(super) fn sort_files(&self, files: &mut Vec<Entry>) {
        let o = opts();
        if o.wp_only {
            files.retain(|e| is_wp_doc(&self.dir.join(&e.name)));
        }
        let name = |e: &Entry| e.name.to_lowercase();
        let ext = |e: &Entry| e.name.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default();
        match o.sort {
            1 => files.sort_by_key(|e| (ext(e), name(e))),
            2 => files.sort_by_key(|e| (e.modified, name(e))),
            3 => files.sort_by_key(|e| (e.size, name(e))),
            // (a file without a summary: by its file name)
            4 => files.sort_by_cached_key(|e| (self.desc(e).map(|d| d.0.to_lowercase()).filter(|n| !n.is_empty()).unwrap_or_else(|| name(e)), name(e))),
            5 => files.sort_by_cached_key(|e| (self.desc(e).map(|d| d.1.to_lowercase()).unwrap_or_default(), name(e))),
            6 => {}
            _ => files.sort_by_key(name),
        }
        if o.descending {
            files.reverse();
        }
    }

    /// The name column of a file, `w` wide: with descriptive names shown,
    /// the name and type of its summary and then the file name.
    pub(super) fn shown_name(&self, e: &Entry, w: usize) -> String {
        let Some((n, t)) = Some(()).filter(|_| opts().names).and_then(|_| self.desc(e)) else { return e.name.clone() };
        let left = match (n.is_empty(), t.is_empty()) {
            (false, false) => format!("{n} [{t}]"),
            (false, true) => n,
            _ => format!("[{t}]"),
        };
        let fw = e.name.chars().count().min((w / 3).max(12));
        let lw = w.saturating_sub(fw + 1);
        format!("{:<lw$} {}", fit(&left, lw), fit(&e.name, fw))
    }

    /// A line more above the menu of 5.1, for what comes from 6.x.
    pub(super) fn extra_rows(&self) -> usize {
        usize::from(!dlg::on() && dlg::extras())
    }

    pub(super) fn draw_extras(&self, wp: &Wp, g: &mut Grid) {
        if self.extra_rows() == 0 || g.rows < 8 {
            return;
        }
        let (row, st) = (g.rows - 3, wp.theme.normal);
        g.fill_row(row, 0, g.cols, ' ', st);
        let mut x = 0;
        for (label, key) in [("~Tree F8", 't'), ("Sort/Set~up Shft-F1", 'u'), ("Print L~ist Shft-F7", 'i')] {
            let e = g.text_mn(x, row, label, st, wp.theme.bold);
            wp.hit(row, x, e, HitAction::Input(Input::Char(key)));
            x = g.text(e, row, "; ", st);
        }
        let o = opts();
        if self.found.is_none() && (Opts { short: false, ..o }) != Opts::default() {
            let t = format!("Sort by: {}{}", o.sort_name(), if o.descending { ", Descending" } else { "" });
            if x + t.len() + 1 < g.cols {
                g.text(g.cols - t.len() - 1, row, &t, st);
            }
        }
    }

    /// A key of the extras: T or F8 Directory Tree, U or Shift-F1
    /// Sort/Setup, I or Shift-F7 Print List.
    pub(super) fn extra_key(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Char('t' | 'T') | Input::Func(Func::Underline) => self.tree(),
            Input::Char('u' | 'U') | Input::Func(Func::Setup) => self.sort_setup(),
            _ => {
                self.print_list(wp);
                Outcome::Keep
            }
        }
    }

    /// Sort/Setup (a list of found files keeps its own two orders).
    pub(crate) fn sort_setup(&self) -> Outcome {
        Outcome::Replace(Box::new(FmSetup { back: self.clone(), o: opts(), long: self.long, group: 0, focus: dlg::Focus::new(SETUP_OK) }))
    }

    /// The directory tree, to list another directory.
    pub(super) fn tree(&self) -> Outcome {
        let back = self.clone();
        Outcome::Replace(crate::dirtree::open(
            &self.dir,
            Box::new(move |wp, pick| match pick {
                crate::dirtree::Pick::Select(d) => {
                    let f = FileList::open(d, back.pattern.clone());
                    f.remember(wp);
                    Outcome::Replace(Box::new(f))
                }
                crate::dirtree::Pick::Pattern(d) => Outcome::Replace(over_list(&back, Box::new(DirPrompt { text: d.join(&back.pattern).display().to_string().chars().collect(), first: false, change_default: false, back: Some(Box::new(back.clone())), drop: None, focus62: crate::dlg::Focus::new(0) }))),
                crate::dirtree::Pick::Cancel => Outcome::Replace(Box::new(back.again())),
            }),
        ))
    }

    /// The list as text: a head (directory, date, room on the disk), then a line for each entry.
    pub fn list_text(&self, w: usize) -> String {
        let now = fmt_time(SystemTime::now());
        let head = match &self.found {
            Some(fl) => fl.title.clone(),
            None => format!("Directory {}", crate::ui::short_path(&self.dir.join(&self.pattern).display().to_string(), 68)),
        };
        let (free, _) = crate::sys::disk_space(&self.dir).unwrap_or((0, 0));
        let files: Vec<&Entry> = self.entries.iter().filter(|e| !e.is_dir).collect();
        let used: u64 = files.iter().map(|e| e.size).sum();
        let mut t = format!("{}\n{} {}\nFree: {}  Used: {}  Files: {}\n", fit(&head, w), now.0, now.1, fmt_thousands(free), fmt_thousands(used), files.len());
        if self.found.is_none() {
            let o = opts();
            t.push_str(&format!("Sort by: {}{}\n", o.sort_name(), if o.descending { ", Descending" } else { "" }));
        }
        t.push('\n');
        let namew = w.saturating_sub(36);
        for (k, e) in self.entries.iter().enumerate() {
            let mark = if self.marked[k] { '*' } else { ' ' };
            let size = if e.is_dir { "<Dir>".to_string() } else { fmt_thousands(e.size) };
            let (d, tm) = e.modified.map(fmt_time).unwrap_or_default();
            let label = match (e.special, e.name.as_str(), &e.path) {
                (true, ".", _) => ".  Current".to_string(),
                (true, _, _) => ".. Parent".to_string(),
                (_, n, Some(p)) => format!("{n}  ({})", p.parent().map(|d| d.display().to_string()).unwrap_or_default()),
                _ => self.shown_name(e, namew),
            };
            t.push_str(format!("{mark}{:<namew$} {size:>13}  {d} {tm}", fit(&label, namew)).trim_end());
            t.push('\n');
        }
        t
    }

    /// Print List.
    pub(super) fn print_list(&self, wp: &mut Wp) {
        let c = opts().compressed;
        let title = format!("List of {}", self.dir.display());
        print_text(wp, &self.list_text(print_width(c)), &title, c);
    }
}

impl DirPrompt {
    /// F8: the directory tree; what is chosen there comes back into the prompt.
    pub(super) fn tree(&self, wp: &Wp, first: bool) -> Outcome {
        let text: String = self.text.iter().collect();
        let (dir, pat) = split_pattern(&normalize(&wp.resolve_path(&text)));
        let cd = self.change_default;
        let list = self.back.clone();
        Outcome::Replace(crate::dirtree::open(
            &dir,
            Box::new(move |wp, pick| {
                let with = |d: &Path| if cd { d.display().to_string() } else { d.join(&pat).display().to_string() };
                let mk = |t: &str, first: bool| DirPrompt { text: t.chars().collect(), first, change_default: cd, back: list.clone(), drop: None, focus62: crate::dlg::Focus::new(0) };
                match pick {
                    crate::dirtree::Pick::Cancel => Outcome::Replace(Box::new(mk(&text, first))),
                    crate::dirtree::Pick::Pattern(d) => Outcome::Replace(Box::new(mk(&with(&d), false))),
                    crate::dirtree::Pick::Select(d) => {
                        let mut q = mk(&with(&d), false);
                        match q.input(wp, &Input::Func(Func::Enter)) {
                            Outcome::Keep => Outcome::Replace(Box::new(q)),
                            out => out,
                        }
                    }
                }
            }),
        ))
    }
}

// ------------------------------------------------------- Sort/Setup

/// The box File Manager Sort/Setup (5.1 interface: a menu of the screen).
struct FmSetup {
    back: FileList,
    o: Opts,
    long: bool,
    /// 1: choosing in Sort List by, 2: in Display List Mode.
    group: u8,
    /// (6.x box) the place with the focus: Sort List by, Display List
    /// Mode, the four check boxes, Save Defaults, OK, Cancel
    focus: dlg::Focus,
}

/// The place of OK among the places of the focus of Sort/Setup (6.x).
const SETUP_OK: usize = 7;

const MODES: [&str; 2] = ["~File Names", "Descriptive ~Names and Types"];

impl FmSetup {
    /// The list again, with what was chosen.
    fn done(&mut self, wp: &mut Wp, save: bool) -> Outcome {
        // (Short Display of the box is the 5 of the list: one choice)
        if self.back.found.is_none() {
            self.o.short = !self.long;
        }
        set_opts(self.o);
        if save {
            let t = self.o.text();
            crate::setup::change(wp, move |s| s.file_manager = t);
            set_opts(self.o);
        }
        let name = self.back.entries.get(self.back.sel).map(|e| e.name.clone());
        let mut f = self.back.clone();
        f.long = self.long;
        let mut f = f.again();
        if let Some(k) = f.entries.iter().position(|e| Some(&e.name) == name.as_ref()) {
            f.sel = k;
        }
        Outcome::Replace(Box::new(f))
    }
}

impl Screen for FmSetup {
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (6.x box) the focus: Tab, Shift-Tab and the arrows go round; in
        // the two groups Up and Down choose; Enter or Space on a check box
        // or a button presses it (Enter elsewhere is OK)
        if dlg::on() && self.group == 0 {
            let at = self.focus.at;
            if at <= 1 && matches!(i, Input::Func(Func::Up | Func::Down)) {
                self.group = at as u8 + 1;
                let o = self.input(wp, i);
                self.group = 0;
                return o;
            }
            if self.focus.key(i, SETUP_OK + 2) {
                return Outcome::Keep;
            }
            if matches!(i, Input::Char(' ') | Input::Func(Func::Enter)) {
                let k = match at {
                    2..=5 => Input::Char(char::from(b'1' + at as u8)),
                    6 => Input::Char('d'),
                    8 => Input::Func(Func::Cancel),
                    _ if *i == Input::Char(' ') && at != SETUP_OK => return Outcome::Keep,
                    // (Enter in a group and on OK, Space on OK: OK)
                    _ => Input::Func(Func::Enter),
                };
                if k != *i {
                    return self.input(wp, &k);
                }
            }
        }
        if self.group != 0 {
            let (n, cur) = if self.group == 1 { (SORTS.len(), self.o.sort as usize) } else { (2, self.o.names as usize) };
            let labels: Vec<&str> = if self.group == 1 { SORTS.iter().map(|s| s.1).collect() } else { MODES.to_vec() };
            let pick = match i {
                Input::Func(Func::Down) => Some((cur + 1) % n),
                Input::Func(Func::Up) => Some((cur + n - 1) % n),
                Input::Char(c) if c.is_ascii_digit() => (*c as usize).checked_sub('1' as usize).filter(|k| *k < n),
                Input::Char(c) => labels.iter().position(|l| dlg::mnemonic(l) == Some(c.to_ascii_lowercase())),
                _ => None,
            };
            if let Some(k) = pick {
                if self.group == 1 {
                    self.o.sort = k as u8;
                } else {
                    self.o.names = k == 1;
                }
            }
            // (the arrows stay in the group; everything else leaves it)
            if !matches!(i, Input::Func(Func::Down | Func::Up)) {
                self.group = 0;
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Replace(Box::new(self.back.clone())),
            Input::Func(Func::Enter | Func::Exit) | Input::Char('0') => return self.done(wp, false),
            // (5.1: Space leaves as 0 does, back to the list)
            Input::Char(' ') if !dlg::on() => return self.done(wp, false),
            Input::Char(c) => match (c.to_ascii_lowercase(), dlg::on()) {
                ('1' | 's', _) => {
                    self.group = 1;
                    self.focus.at = 0;
                }
                ('2' | 'm', _) => {
                    self.group = 2;
                    self.focus.at = 1;
                }
                ('3' | 'e', _) => self.o.descending = !self.o.descending,
                ('4' | 'w', _) => self.o.wp_only = !self.o.wp_only,
                ('5' | 'p', _) => self.o.compressed = !self.o.compressed,
                ('6' | 'h', true) => self.long = !self.long,
                ('d', _) | ('6', false) => return self.done(wp, true),
                _ => {}
            },
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if !dlg::on() {
            return self.draw51(wp, g);
        }
        self.back.draw(wp, g);
        wp.hits.borrow_mut().clear();
        let (w, h) = (69.min(g.cols), 14);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "File Manager Sort/Setup");
        dlg::inner(g, x + 2, y + 2, 27, 9, "");
        let e = g.text(x + 4, y + 2, "1.", dlg::MN);
        let e = g.text(e, y + 2, " ", dlg::BOX);
        g.text_mn(e, y + 2, "~Sort List by", dlg::BOX, dlg::MN);
        wp.hit(y + 2, x + 4, x + 20, HitAction::Input(Input::Char('1')));
        let fo = self.focus;
        let in_group = |n: u8| self.group == n || self.group == 0 && fo.is(n as usize - 1);
        for (k, s) in SORTS.iter().enumerate() {
            let on = self.o.sort as usize == k;
            g.text(x + 7, y + 3 + k, if on { "(■)" } else { "( )" }, dlg::BOX);
            dlg::label(g, x + 11, y + 3 + k, s.1, in_group(1) && on);
            if in_group(1) && on {
                g.cursor = Some((x + 8, y + 3 + k));
            }
        }
        dlg::inner(g, x + 30, y + 2, 37, 4, "");
        let e = g.text(x + 32, y + 2, "2.", dlg::MN);
        let e = g.text(e, y + 2, " ", dlg::BOX);
        g.text_mn(e, y + 2, "Display List ~Mode", dlg::BOX, dlg::MN);
        wp.hit(y + 2, x + 32, x + 54, HitAction::Input(Input::Char('2')));
        for (k, label) in MODES.iter().enumerate() {
            let on = self.o.names as usize == k;
            g.text(x + 34, y + 3 + k, if on { "(■)" } else { "( )" }, dlg::BOX);
            dlg::label(g, x + 38, y + 3 + k, label, in_group(2) && on);
            if in_group(2) && on {
                g.cursor = Some((x + 35, y + 3 + k));
            }
        }
        let checks = [('3', "D~escending Sort", self.o.descending), ('4', "~WordPerfect Documents Only", self.o.wp_only), ('5', "Compressed ~Print for List", self.o.compressed), ('6', "S~hort Display (Names Only)", !self.long)];
        for (k, (key, label, on)) in checks.iter().enumerate() {
            let c = g.text(x + 32, y + 6 + k, &format!("{key}."), dlg::MN);
            let c = g.text(c + 1, y + 6 + k, if *on { "[X] " } else { "[ ] " }, dlg::BOX);
            let focused = self.group == 0 && fo.is(k + 2);
            let e = dlg::label(g, c, y + 6 + k, label, focused);
            wp.hit(y + 6 + k, x + 32, e, HitAction::Input(Input::Char(*key)));
            if focused {
                g.cursor = Some((c - 3, y + 6 + k));
            }
        }
        let by = y + h - 2;
        let e = dlg::label(g, x + 4, by, "Save ~Defaults to Setup File", self.group == 0 && fo.is(6));
        wp.hit(by, x + 4, e, HitAction::Input(Input::Char('d')));
        let ok = self.group == 0 && !fo.is(6) && !fo.is(SETUP_OK + 1);
        let e = dlg::ok_cancel(wp, g, x, w, by, ok, self.group == 0 && fo.is(SETUP_OK + 1), Input::Func(Func::Enter)) + 8;
        if self.group == 0 {
            match fo.at {
                6 => g.cursor = Some((x + 4, by)),
                SETUP_OK => g.cursor = Some((x + w - 19, by)),
                8 => g.cursor = Some((e + 5, by)),
                _ => {}
            }
        }
    }
}

impl FmSetup {
    fn draw51(&self, wp: &Wp, g: &mut Grid) {
        let (st, hi) = (wp.theme.normal, wp.theme.bold);
        g.clear(st);
        g.text(0, 0, "List Files: Sort and Setup", wp.strong());
        let yn = |b: bool| if b { "Yes" } else { "No" }.to_string();
        let plain = |s: &str| s.replace('~', "");
        let rows = [
            ("1 - ~Sort List by", plain(SORTS[self.o.sort as usize % SORTS.len()].1)),
            ("2 - Display List ~Mode", plain(MODES[self.o.names as usize])),
            ("3 - D~escending Sort", yn(self.o.descending)),
            ("4 - ~WordPerfect Documents Only", yn(self.o.wp_only)),
            ("5 - Compressed ~Print for List", yn(self.o.compressed)),
            ("6 - Save as ~Defaults", String::new()),
        ];
        for (k, (label, value)) in rows.iter().enumerate() {
            g.text_menu(5, 2 + 2 * k, label, st, hi);
            g.text(42, 2 + 2 * k, value, wp.strong());
            wp.hit(2 + 2 * k, 5, g.cols, HitAction::Input(Input::Char((b'1' + k as u8) as char)));
        }
        let row = g.rows - 1;
        let labels: Vec<&str> = match self.group {
            // (short names: the line has eighty columns)
            1 => vec!["~File", "~Ext", "~Date/Time", "~Size", "Desc. ~Name", "Desc. ~Type", "N~o Sort"],
            2 => MODES.to_vec(),
            _ => {
                let c = g.text(0, row, "Selection: 0", wp.strong());
                g.cursor = Some((c - 1, row));
                return;
            }
        };
        let mut c = g.text(0, row, if self.group == 1 { "" } else { "Display: " }, wp.strong());
        for (k, l) in labels.iter().enumerate() {
            let a = c;
            c = g.text_menu(c, row, &format!("{} {l}", k + 1), st, hi);
            wp.hit(row, a, c, HitAction::Input(Input::Char((b'1' + k as u8) as char)));
            c = g.text(c, row, if k + 1 < labels.len() { "; " } else { ": " }, st);
        }
        g.text(c, row, "0", wp.strong());
        g.cursor = Some((c.min(g.cols - 1), row));
    }
}

// ------------------------------------------------------------- Look

/// A picture to look at.
struct Pic {
    kind: String,
    bytes: u64,
    /// Width and height, and what they count ("pixels", or 1200ths of an inch).
    dims: Option<(u32, u32, &'static str)>,
    raster: Option<std::sync::Arc<crate::raster::Raster>>,
}

/// What Look knows beside the text: the document summary (shown first), or the picture.
#[derive(Default)]
pub struct LookMore {
    pub(crate) path: PathBuf,
    /// The lines of the summary (none: the file has no summary).
    pub(crate) summary: Vec<String>,
    pub(crate) showing: bool,
    pic: Option<Pic>,
}

impl LookMore {
    /// A picture is shown (not text).
    pub(crate) fn is_picture(&self) -> bool {
        self.pic.is_some()
    }
}

/// The picture in a file, if it is one.
fn picture(p: &Path) -> Option<Pic> {
    let len = std::fs::metadata(p).ok()?.len();
    if len > 64 << 20 {
        return None;
    }
    let name = p.file_name()?.to_string_lossy().into_owned();
    let mut f = std::fs::File::open(p).ok()?;
    let mut head = [0u8; 16];
    let n = f.read(&mut head).ok()?;
    let head = &head[..n];
    // (a WordPerfect document begins like a WordPerfect picture: byte 9 tells them apart)
    let own = match crate::raster::sniff(head) {
        Some(crate::raster::Format::Wpg) if head.get(9) != Some(&0x16) => return None,
        f => f,
    };
    if own.is_none() && crate::pict::sniff(&name, &std::fs::read(p).ok()?).is_none() {
        return None;
    }
    let b = std::fs::read(p).ok()?;
    if let Some(fmt) = own {
        let raster = crate::raster::decode(&b);
        let dims = if fmt == crate::raster::Format::Wpg { crate::wpg::size(&b).map(|(w, h)| (w as u32, h as u32, "units of 1/1200 inch")) } else { raster.as_ref().map(|r| (r.w as u32, r.h as u32, "pixels")) };
        // (bytes that only begin like a picture are text to look at)
        dims?;
        return Some(Pic { kind: fmt.ext().to_uppercase(), bytes: len, dims, raster });
    }
    let kind = format!("{:?}", crate::pict::sniff(&name, &b)?).to_uppercase();
    let r = crate::pict::decode(&name, &b)?;
    Some(Pic { kind, bytes: len, dims: Some((r.w as u32, r.h as u32, "pixels")), raster: Some(std::sync::Arc::new(r)) })
}

/// The lines of a summary (none if it is empty).
fn summary_lines(s: &crate::doc::Summary, ty: &str) -> Vec<String> {
    let fields = [("Descriptive Name", s.descriptive_name.as_str()), ("Descriptive Type", ty), ("Subject/Account", s.subject.as_str()), ("Author", s.author.as_str()), ("Typist", s.typist.as_str())];
    if fields.iter().all(|f| f.1.trim().is_empty()) && s.comments.trim().is_empty() {
        return vec![];
    }
    let mut v: Vec<String> = fields.iter().filter(|f| !f.1.trim().is_empty() || f.0 != "Descriptive Type").map(|(l, t)| format!("{:<18}{}", format!("{l}:"), t.trim())).collect();
    if !s.comments.trim().is_empty() {
        v.push(String::new());
        v.push("Comments:".into());
        for para in s.comments.trim().split('\n') {
            let chars: Vec<char> = para.chars().collect();
            for ch in chars.chunks(74) {
                v.push(format!("  {}", ch.iter().collect::<String>()));
            }
        }
    }
    v
}

/// What Look shows of a file: its text, and the summary or the picture.
pub(super) fn look_load(p: &Path) -> (String, LookMore) {
    let mut more = LookMore { path: p.to_path_buf(), ..Default::default() };
    if let Some(pic) = picture(p) {
        more.pic = Some(pic);
        return (String::new(), more);
    }
    let text = match crate::fileio::load(p) {
        Ok(d) => {
            more.summary = summary_lines(&d.summary, &summary_of(p).map(|s| s.1).unwrap_or_default());
            more.showing = !more.summary.is_empty();
            d.plain_text(0, d.len())
        }
        Err(e) => format!("ERROR: {e}"),
    };
    (text, more)
}

impl Look {
    fn summary_text(&self) -> String {
        format!("Document Summary\n{}\n\n{}\n", self.title, self.more.summary.join("\n"))
    }

    /// The keys of a summary; `None`: the key is one of Look itself.
    pub(super) fn more_input(&mut self, wp: &mut Wp, i: &Input) -> Option<Outcome> {
        let Input::Char(c) = i else { return None };
        let c = c.to_ascii_lowercase();
        if self.more.showing {
            match c {
                '3' | 'l' => self.more.showing = false,
                '4' | 'i' => {
                    let t = self.summary_text();
                    print_text(wp, &t, &format!("Summary of {}", self.more.path.display()), false);
                }
                '5' | 's' => {
                    let t = self.summary_text();
                    return Some(Outcome::Push(crate::fileprompt::FilePrompt::new(Prompt::new("Save summary to file:", "", move |wp, s| {
                        if let Some(s) = s.filter(|s| !s.trim().is_empty()) {
                            let p = wp.resolve_path(&s);
                            match std::fs::write(&p, t.replace('\n', "\r\n")) {
                                Ok(()) => wp.flash(&format!("Saved {}", p.display())),
                                Err(e) => wp.flash(&format!("ERROR: {e}")),
                            }
                        }
                        None
                    }), "save")));
                }
                _ => return None,
            }
            return Some(Outcome::Keep);
        }
        if matches!(c, '3' | 's') && !self.more.summary.is_empty() && dlg::extras() {
            self.more.showing = true;
            return Some(Outcome::Keep);
        }
        None
    }

    /// Draws the summary or the picture's facts; false: the text is to be drawn.
    pub(super) fn more_draw(&self, wp: &Wp, g: &mut Grid) -> bool {
        let st = wp.theme.normal;
        let lines: Vec<String> = if self.more.showing {
            let mut v = vec!["Document Summary".to_string(), String::new()];
            v.extend(self.more.summary.iter().cloned());
            v
        } else if let Some(p) = &self.more.pic {
            let mut v = vec![format!("{:<18}{}", "Picture:", p.kind), format!("{:<18}{} bytes", "File size:", fmt_thousands(p.bytes))];
            match p.dims {
                Some((w, h, unit)) => v.push(format!("{:<18}{w} x {h} {unit}", "Dimensions:")),
                None => v.push("(The picture cannot be drawn.)".into()),
            }
            if p.raster.is_some() {
                v.push(String::new());
                v.push("(Graphics Mode and Page Mode show the picture itself.)".into());
            }
            v
        } else {
            return false;
        };
        g.clear(st);
        g.text(0, 0, &fit(&self.title, g.cols), wp.strong());
        g.fill_row(1, 0, g.cols, '─', st);
        for (r, l) in lines.iter().take(g.rows.saturating_sub(4)).enumerate() {
            g.text(2, 3 + r, &fit(l, g.cols.saturating_sub(3)), st);
        }
        let row = g.rows - 1;
        if self.more.showing {
            let c = g.text_menu(0, row, "Look Doc Summ: 1 ~Next; 2 ~Prev; 3 ~Look at Text; 4 Pr~int Summ; 5 ~Save to File: ", st, wp.theme.bold);
            g.text(c, row, "0", wp.strong());
        } else {
            let p = self.more.pic.as_ref().unwrap();
            let dims = p.dims.map(|(w, h, _)| format!(" {w} x {h}")).unwrap_or_default();
            let c = g.text_menu(0, row, "Look: 1 ~Next Doc; 2 ~Prev Doc: 0", st, wp.theme.bold);
            let t = format!("{}{dims}", p.kind);
            if c + t.len() + 2 < g.cols {
                g.text(g.cols - t.len() - 1, row, &t, st);
            }
        }
        true
    }

    /// The last line of the text of a document that has a summary: the way back to it.
    pub(super) fn more_foot(&self, wp: &Wp, g: &mut Grid) {
        if self.more.summary.is_empty() || !dlg::extras() {
            return;
        }
        let (row, st) = (g.rows - 1, wp.theme.normal);
        g.fill_row(row, 0, g.cols, ' ', st);
        let c = g.text_menu(0, row, "Look: 1 ~Next Doc; 2 ~Prev Doc; 3 Look at ~Summary: ", st, wp.theme.bold);
        g.text(c, row, "0", wp.strong());
    }

    /// The picture, over everything but the last line (not on the text screen).
    pub(super) fn more_pixels(&self, wp: &Wp, buf: &mut [u32], w: usize, h: usize, cell_h: usize) -> bool {
        let Some(r) = self.more.pic.as_ref().and_then(|p| p.raster.as_ref()) else { return false };
        if wp.settings.screen_view == "text" || r.w == 0 || r.h == 0 || buf.len() < w * h {
            return false;
        }
        let avail = h.saturating_sub(cell_h + 4);
        for p in buf[..w * avail].iter_mut() {
            *p = 0x202020;
        }
        if w < 60 || avail < 60 {
            return true;
        }
        // as large as fits, never more than four times its size
        let k = ((w - 40) as f64 / r.w as f64).min((avail - 40) as f64 / r.h as f64).min(4.0);
        let (pw, ph) = (((r.w as f64 * k) as usize).max(1), ((r.h as f64 * k) as usize).max(1));
        let (x0, y0) = ((w - pw.min(w)) / 2, (avail - ph.min(avail)) / 2);
        for y in 0..ph.min(avail) {
            let sy = (y * r.h / ph).min(r.h - 1);
            for x in 0..pw.min(w) {
                let sx = (x * r.w / pw).min(r.w - 1);
                // (white paper behind what is transparent)
                let at = (y0 + y) * w + x0 + x;
                buf[at] = crate::raster::over(0xFFFFFF, r.px[sy * r.w + sx]);
            }
        }
        true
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

    fn doc(text: &str, name: &str, author: &str) -> crate::doc::Document {
        let mut d = crate::doc::Document::from_text(text);
        d.summary.descriptive_name = name.into();
        d.summary.author = author.into();
        d
    }

    /// A folder: three text files of different sizes and ages, documents with summaries, a sub-folder.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bsw51-fmore-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        for (k, (n, text)) in [("beta.txt", "22"), ("alpha.zzz", "333"), ("gamma.doc", "1")].iter().enumerate() {
            std::fs::write(dir.join(n), text).unwrap();
            // beta is the oldest, gamma the newest
            let t = SystemTime::now() - std::time::Duration::from_secs(86400 * (10 - k as u64));
            std::fs::File::options().write(true).open(dir.join(n)).unwrap().set_modified(t).unwrap();
        }
        dir
    }

    fn with_summaries(dir: &Path) {
        crate::fileio::save(&dir.join("m.docx"), &doc("text of m", "Zebra report", "Somebody")).unwrap();
        crate::fileio::save(&dir.join("n.wpd"), &doc("text of n", "Apple letter", "")).unwrap();
        std::fs::write(dir.join("o.wp5"), crate::wp5w::write(&doc("text of o", "Middle memo", ""))).unwrap();
    }

    /// List Files (or the File Manager) on `dir`.
    fn list(dir: &Path, six: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(six);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if six { "62" } else { "51" }.into();
        wp.settings.default_dir = None;
        wp.cwd = dir.to_path_buf();
        f(&mut wp, Func::List);
        f(&mut wp, Func::Enter);
        wp
    }

    /// The file names in the order of the screen.
    fn order(wp: &Wp, names: &[&str]) -> Vec<String> {
        let s = screen(wp);
        let mut v: Vec<(usize, String)> = names.iter().filter_map(|n| s.find(n).map(|at| (at, n.to_string()))).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }

    const THREE: [&str; 3] = ["alpha.zzz", "beta.txt", "gamma.doc"];

    #[test]
    fn options_as_text() {
        assert_eq!(Opts::default().text(), "");
        let o = Opts { sort: 2, descending: true, names: true, wp_only: false, compressed: true, short: false };
        assert_eq!(o.text(), "date,descending,names,compressed");
        assert_eq!(Opts::parse("short"), Opts { short: true, ..Default::default() });
        assert_eq!(Opts { short: true, ..Default::default() }.text(), "name,short");
        assert_eq!(Opts::parse(&o.text()), o);
        assert_eq!(Opts::parse("size"), Opts { sort: 3, ..Default::default() });
        assert_eq!(Opts::parse("rubbish, wponly"), Opts { wp_only: true, ..Default::default() });
    }

    #[test]
    fn short_or_long_display_is_remembered() {
        let dir = folder("short51");
        // (5.1: two columns of names; 6.2: the names only)
        let short = |wp: &Wp| {
            let s = screen(wp);
            s.contains("alpha.zzz") && if crate::dlg::on() { !s.contains("<Dir>") } else { s.lines().any(|l| l.contains("alpha.zzz") && l.contains('│')) }
        };
        // 5.1: 5 Short/Long Display holds for the next list and is saved at once
        let mut wp = list(&dir, false);
        assert!(!short(&wp));
        keys(&mut wp, "5");
        assert!(short(&wp), "{}", screen(&wp));
        assert_eq!(wp.settings.file_manager, "name,short");
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::List);
        f(&mut wp, Func::Enter);
        assert!(short(&wp), "{}", screen(&wp));
        // the 5.1 Sort and Setup keeps it, its Save as Defaults too
        keys(&mut wp, "u36");
        assert!(short(&wp) && wp.settings.file_manager == "name,descending,short", "{}", wp.settings.file_manager);
        // a new start: the settings file read again
        let text = wp.settings.text();
        f(&mut wp, Func::Exit);
        apply_saved("");
        assert!(!opts().short);
        crate::settings::Settings::parse(&text).apply(&mut wp);
        f(&mut wp, Func::List);
        f(&mut wp, Func::Enter);
        assert!(short(&wp) && opts().descending, "{}", screen(&wp));
        // with the extras hidden too: it is 5.1's own
        crate::dlg::set_extras(false);
        keys(&mut wp, "s");
        assert!(!short(&wp) && wp.settings.file_manager == "name,descending");
        crate::dlg::set_extras(true);
        // the 6.2 box shows it; a change there holds for the session, D saves it
        crate::dlg::set(true);
        f(&mut wp, Func::Setup);
        assert!(screen(&wp).contains("6. [ ] Short Display"), "{}", screen(&wp));
        keys(&mut wp, "6");
        f(&mut wp, Func::Enter);
        assert!(short(&wp) && opts().short && wp.settings.file_manager == "name,descending");
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::List);
        f(&mut wp, Func::Enter);
        assert!(short(&wp) && screen(&wp).contains("alpha.zzz"));
        f(&mut wp, Func::Setup);
        assert!(screen(&wp).contains("6. [X] Short Display"), "{}", screen(&wp));
        keys(&mut wp, "6d");
        assert!(!short(&wp) && wp.settings.file_manager == "name,descending", "{}", wp.settings.file_manager);
        crate::dlg::set(false);
        set_opts(Opts::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sort_setup_in_the_6_2_box() {
        let dir = folder("sort62");
        let mut wp = list(&dir, true);
        assert_eq!(order(&wp, &THREE), ["alpha.zzz", "beta.txt", "gamma.doc"]);
        // Shift-F1: the box as 6.2 has it
        f(&mut wp, Func::Setup);
        let s = screen(&wp);
        for w in ["═ File Manager Sort/Setup ═", "─1. Sort List by─", "(■) Filename", "( ) Extension", "( ) Date/Time", "( ) Size", "( ) Descriptive Name", "( ) Descriptive Type", "( ) No Sort", "─2. Display List Mode─", "(■) File Names", "( ) Descriptive Names and Types", "3. [ ] Descending Sort", "4. [ ] WordPerfect Documents Only", "5. [ ] Compressed Print for List", "Save Defaults to Setup File", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // 1, then the letter: by extension
        keys(&mut wp, "1e");
        assert!(screen(&wp).contains("(■) Extension"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("┌─Sort by: Extension─"), "{}", screen(&wp));
        assert_eq!(order(&wp, &THREE), ["gamma.doc", "beta.txt", "alpha.zzz"]);
        // S: by size, descending
        keys(&mut wp, "s1s3");
        assert!(screen(&wp).contains("3. [X] Descending Sort") && screen(&wp).contains("(■) Size"), "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert_eq!(order(&wp, &THREE), ["alpha.zzz", "beta.txt", "gamma.doc"]);
        assert!(screen(&wp).contains("Sort by: Size, Descending"), "{}", screen(&wp));
        // by date with the arrows (Size, up: Date/Time), ascending again
        keys(&mut wp, "s1");
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Enter);
        keys(&mut wp, "e");
        f(&mut wp, Func::Enter);
        assert_eq!(order(&wp, &THREE), ["beta.txt", "alpha.zzz", "gamma.doc"]);
        // Cancel changes nothing
        keys(&mut wp, "s1f");
        f(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("┌─Sort by: Date/Time─"), "{}", screen(&wp));
        // only OK so far: nothing in the settings; D saves the defaults
        assert_eq!(wp.settings.file_manager, "");
        keys(&mut wp, "sd");
        assert_eq!(wp.settings.file_manager, "date");
        assert!(screen(&wp).contains("═ File Manager ═") && screen(&wp).contains("Sort by: Date/Time"));
        assert_eq!(crate::settings::Settings::parse(&format!("file_manager={}\n", wp.settings.file_manager)).file_manager, "date");
        // 6: names only
        keys(&mut wp, "s6");
        f(&mut wp, Func::Enter);
        assert!(!screen(&wp).contains("<Dir>") && screen(&wp).contains("alpha.zzz"), "{}", screen(&wp));
        // the mouse
        keys(&mut wp, "s");
        let s = screen(&wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains("[ ] Descending")).unwrap();
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find("Descending").unwrap()].chars().count(), row);
        assert!(screen(&wp).contains("[X] Descending"), "{}", screen(&wp));
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sort_setup_in_the_5_1_interface() {
        let dir = folder("sort51");
        let mut wp = list(&dir, false);
        let s = screen(&wp);
        // the menu of 5.1 is what it was; the extras have a line of their own
        assert!(s.contains("1 Retrieve; 2 Delete; 3 Move/Rename; 4 Print; 5 Short/Long Display; 6 Look;") && s.contains("Tree F8; Sort/Setup Shft-F1; Print List Shft-F7"), "{s}");
        keys(&mut wp, "u");
        let s = screen(&wp);
        for w in ["List Files: Sort and Setup", "1 - Sort List by", "Filename", "2 - Display List Mode", "3 - Descending Sort", "4 - WordPerfect Documents Only", "5 - Compressed Print for List", "6 - Save as Defaults", "Selection: 0"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("1 File; 2 Ext; 3 Date/Time; 4 Size; 5 Desc. Name; 6 Desc. Type; 7 No Sort: 0"), "{}", screen(&wp));
        keys(&mut wp, "43");
        f(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("Sort by: Size, Descending") && s.contains("Directory "), "{s}");
        assert_eq!(order(&wp, &THREE), ["alpha.zzz", "beta.txt", "gamma.doc"]);
        // Shift-F1 too; 6 saves
        f(&mut wp, Func::Setup);
        keys(&mut wp, "36");
        assert_eq!(wp.settings.file_manager, "size");
        assert_eq!(order(&wp, &THREE), ["gamma.doc", "beta.txt", "alpha.zzz"]);
        // no sort: every file is there
        keys(&mut wp, "u17");
        f(&mut wp, Func::Enter);
        assert_eq!(order(&wp, &THREE).len(), 3);
        // without the extras: no line, no keys
        crate::dlg::set_extras(false);
        let s = screen(&wp);
        assert!(!s.contains("Tree F8") && s.contains("7 Other Directory; 8 Copy; 9 Find; N Name Search:"), "{s}");
        keys(&mut wp, "u");
        f(&mut wp, Func::Setup);
        assert!(!screen(&wp).contains("Sort and Setup"));
        crate::dlg::set_extras(true);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn summaries_are_read_from_the_head_of_the_file() {
        let dir = folder("summ");
        with_summaries(&dir);
        assert_eq!(summary_of(&dir.join("m.docx")), Some(("Zebra report".into(), String::new())));
        assert_eq!(summary_of(&dir.join("n.wpd")).map(|s| s.0), Some("Apple letter".into()));
        assert_eq!(summary_of(&dir.join("o.wp5")).map(|s| s.0), Some("Middle memo".into()));
        assert_eq!(summary_of(&dir.join("beta.txt")), None);
        assert!(is_wp_doc(&dir.join("n.wpd")) && is_wp_doc(&dir.join("o.wp5")) && !is_wp_doc(&dir.join("m.docx")) && !is_wp_doc(&dir.join("beta.txt")));
        // a document without a summary has none
        crate::fileio::save(&dir.join("p.wpd"), &crate::doc::Document::from_text("nothing")).unwrap();
        assert_eq!(summary_of(&dir.join("p.wpd")), None);
        // a 5.1 summary packet: date, name (68) and type (21) of a fixed size
        let mut pk = vec![0u8; 115];
        pk[..25].fill(b' ');
        pk[26..94].fill(b' ');
        pk[26..30].copy_from_slice(b"Name");
        pk[94..114].fill(b' ');
        pk[94..98].copy_from_slice(b"Memo");
        pk.extend(b"subj\0auth\0typ\0\0\xFF");
        let mut b = b"\xFFWPC".to_vec();
        b.extend([0; 12]);
        b.extend([0xFB, 0xFF, 5, 0, 50, 0, 0, 0, 0, 0]);
        b.extend([1, 0]);
        b.extend((pk.len() as u32).to_le_bytes());
        b.extend(66u32.to_le_bytes());
        b.extend([0; 30]);
        assert_eq!(b.len(), 66);
        b.extend(&pk);
        assert_eq!(wp5_summary(&b), Some(("Name".into(), "Memo".into())));
        // a 6.x summary packet: records of a size, a tag, four bytes, character words
        let rec = |tag: u16, t: &str| {
            let mut r = ((8 + 2 * t.len() + 2) as u16).to_le_bytes().to_vec();
            r.extend(tag.to_le_bytes());
            r.extend([0; 4]);
            r.extend(t.bytes().flat_map(|c| [c, 0]));
            r.extend([0, 0]);
            r
        };
        let data = [rec(0x11, "Six name"), rec(0x12, "Letter"), rec(0x05, "Author")].concat();
        let mut b = b"\xFFWPC".to_vec();
        b.extend([0; 12]);
        b.extend([0, 0, 2, 0]);
        b.extend([0; 10]);
        b.extend([0x08, 0x12, 0, 0, 0, 0]);
        b.extend((data.len() as u32).to_le_bytes());
        b.extend(44u32.to_le_bytes());
        assert_eq!(b.len(), 44);
        b.extend(&data);
        assert_eq!(wp6_summary(&b), Some(("Six name".into(), "Letter".into())));
        assert_eq!(xml_tag("<a><dc:title>A &amp; B</dc:title><cp:category/></a>", "dc:title"), "A & B");
        assert_eq!(xml_tag("<a><cp:category/></a>", "cp:category"), "");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn descriptive_names_in_the_list() {
        let dir = folder("names");
        with_summaries(&dir);
        const DOCS: [&str; 3] = ["m.docx", "n.wpd", "o.wp5"];
        for six in [true, false] {
            set_opts(Opts::default());
            let mut wp = list(&dir, six);
            assert!(!screen(&wp).contains("Zebra report"));
            // Display List Mode: descriptive names; sorted by them
            keys(&mut wp, if six { "s2n1n" } else { "u2215" });
            f(&mut wp, Func::Enter);
            let s = screen(&wp);
            for w in ["Zebra report", "Apple letter", "Middle memo", "m.docx", "n.wpd", "o.wp5", "beta.txt"] {
                assert!(s.contains(w), "{six}: no \"{w}\" in\n{s}");
            }
            let line = s.lines().find(|l| l.contains("Zebra report")).unwrap();
            assert!(line.find("Zebra report") < line.find("m.docx"), "{line}");
            // Apple (n.wpd), then the files by their names up to Middle (o.wp5), then Zebra (m.docx)
            assert_eq!(order(&wp, &DOCS), ["n.wpd", "o.wp5", "m.docx"], "{s}");
            assert!(s.find("alpha.zzz") < s.find("Middle memo") && s.find("gamma.doc") < s.find("Middle memo"), "{s}");
            assert!(s.contains("Sort by: Desc. Name"), "{s}");
            // only the WordPerfect documents
            keys(&mut wp, if six { "s4" } else { "u4" });
            f(&mut wp, Func::Enter);
            let s = screen(&wp);
            assert!(s.contains("n.wpd") && s.contains("o.wp5") && !s.contains("m.docx") && !s.contains("beta.txt") && s.contains("sub"), "{s}");
        }
        set_opts(Opts::default());
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn print_list_prints_the_list_as_shown() {
        let dir = folder("print");
        with_summaries(&dir);
        for six in [false, true] {
            set_opts(Opts { sort: 3, names: true, ..Default::default() });
            let mut wp = list(&dir, six);
            let before = crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed);
            if six {
                keys(&mut wp, "8");
            } else {
                f(&mut wp, Func::Print);
            }
            let t = last_printed().expect("printed");
            let lines: Vec<&str> = t.lines().collect();
            assert!(lines[0].starts_with("Directory ") && lines[0].contains("bsw51-fmore-print") && lines[0].ends_with("*.*"), "{t}");
            assert!(lines[2].starts_with("Free: ") && lines[2].contains("Used: ") && lines[2].contains("Files: 6"), "{t}");
            assert_eq!(lines[3], "Sort by: Size");
            assert!(lines[5].starts_with(" .  Current") && lines[6].starts_with(" .. Parent") && lines[7].starts_with(" sub") && lines[7].contains("<Dir>"), "{t}");
            // by size: gamma (1), beta (2), alpha (3), then the documents
            assert!(lines[8].starts_with(" gamma.doc") && lines[9].starts_with(" beta.txt") && lines[10].starts_with(" alpha.zzz"), "{t}");
            assert!(t.contains("Zebra report") && t.contains("m.docx") && lines.iter().all(|l| l.chars().count() <= 78), "{t}");
            // nothing went to a printer; the status line says so
            assert_eq!(crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed), before);
            assert!(wp.message.as_deref().is_some_and(|m| m.contains("Not printed") && m.contains("List of")), "{:?}", wp.message);
            assert!(screen(&wp).contains(if six { "═ File Manager ═" } else { "Short/Long Display" }));
            // a marked file has its star; compressed print has wider lines
            onto(&mut wp, "beta");
            keys(&mut wp, "*");
            set_opts(Opts { compressed: true, ..Default::default() });
            keys(&mut wp, if six { "t" } else { "i" });
            let t = last_printed().unwrap();
            assert!(t.lines().any(|l| l.starts_with('*')) && t.lines().any(|l| l.chars().count() > 78), "{t}");
        }
        set_opts(Opts::default());
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Onto `name` in the list (name search).
    fn onto(wp: &mut Wp, name: &str) {
        f(wp, Func::SearchFwd);
        keys(wp, name);
        f(wp, Func::Enter);
    }

    #[test]
    fn look_shows_the_summary_first() {
        let dir = folder("looksum");
        with_summaries(&dir);
        for six in [false, true] {
            let mut wp = list(&dir, six);
            onto(&mut wp, "m.docx");
            keys(&mut wp, if six { "3" } else { "6" });
            let s = screen(&wp);
            assert!(s.contains("Document Summary") && s.contains("Descriptive Name: Zebra report") && s.contains("Author:           Somebody") && !s.contains("text of m"), "{s}");
            assert!(s.contains("Look Doc Summ: 1 Next; 2 Prev; 3 Look at Text; 4 Print Summ; 5 Save to File: 0"), "{s}");
            // 4 prints it (not really), 5 saves it
            keys(&mut wp, "4");
            assert!(last_printed().is_some_and(|t| t.contains("Zebra report")) && wp.message.as_deref().is_some_and(|m| m.contains("Not printed")));
            keys(&mut wp, "5");
            let out = dir.join(format!("summary{}.txt", six as u8));
            keys(&mut wp, &out.display().to_string());
            f(&mut wp, Func::Enter);
            assert!(std::fs::read_to_string(&out).unwrap().contains("Author:           Somebody"));
            // 3: the text; 3 again: the summary
            keys(&mut wp, "3");
            let s = screen(&wp);
            // (6.2: Look at Document, where 3 is Open and L Look at Summary)
            let back = if six { "Look at Summary" } else { "Look: 1 Next Doc; 2 Prev Doc; 3 Look at Summary: 0" };
            assert!(s.contains("text of m") && !s.contains("Descriptive Name:") && s.contains(back), "{s}");
            keys(&mut wp, if six { "l" } else { "3" });
            assert!(screen(&wp).contains("Descriptive Name: Zebra report"));
            // 1 Next: the next file's summary
            keys(&mut wp, "1");
            assert!(screen(&wp).contains("Apple letter"), "{}", screen(&wp));
            f(&mut wp, Func::Exit);
            // a file without a summary: its text at once, the line of 5.1
            onto(&mut wp, "beta");
            keys(&mut wp, if six { "3" } else { "6" });
            let s = screen(&wp);
            let foot = if six { "Look at Document" } else { "Look: 1 Next Doc; 2 Prev Doc: 0" };
            assert!(s.contains("22") && s.contains(foot) && !s.contains("Summary"), "{s}");
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// (the tree hands back long names where the temporary directory has a short one)
    fn real(p: PathBuf) -> PathBuf {
        std::fs::canonicalize(&p).unwrap_or(p)
    }

    fn listed(wp: &Wp) -> Option<PathBuf> {
        wp.last_list.as_ref().map(|l| l.0.clone())
    }

    #[test]
    fn the_directory_tree_from_the_list() {
        let dir = folder("tree");
        for six in [false, true] {
            // T (5.1) or F8: the tree, the cursor on the directory of the list
            for key in [Input::Char('t'), Input::Func(Func::Underline)].into_iter().skip(six as usize) {
                let mut wp = list(&dir, six);
                wp.input(key);
                let s = screen(&wp);
                assert!(s.contains(if six { "═ Directory Tree ═" } else { "Directory Tree  " }) && s.contains("bsw51-fmore-tree") && s.contains("1") && s.contains("Use as Pattern"), "{six}: {s}");
                // Right opens it, Down goes to its sub-directory, 1 lists that
                f(&mut wp, Func::Right);
                assert!(screen(&wp).contains("└──sub"), "{}", screen(&wp));
                f(&mut wp, Func::Down);
                keys(&mut wp, "1");
                assert_eq!(listed(&wp).map(real), Some(real(dir.join("sub"))));
                assert!(screen(&wp).contains(if six { "═ File Manager ═" } else { "Short/Long Display" }), "{}", screen(&wp));
            }
            // Cancel: the list as it was
            let mut wp = list(&dir, six);
            f(&mut wp, Func::Underline);
            f(&mut wp, Func::Cancel);
            assert!(screen(&wp).contains("alpha.zzz") && listed(&wp) == Some(dir.clone()), "{}", screen(&wp));
            // 4 Use as Pattern: the directory in the prompt, to be changed
            f(&mut wp, Func::Underline);
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Down);
            keys(&mut wp, "4");
            let s = screen(&wp);
            // (the list stays on the screen: over the prompt in 5.1, under the box in 6.2)
            assert!(s.contains(if six { "═ Specify File Manager List ═" } else { "Dir " }) && s.contains("*.*") && s.contains(if six { "Sort by" } else { "alpha.zzz" }), "{s}");
            for _ in 0..3 {
                f(&mut wp, Func::Backspace);
            }
            keys(&mut wp, "*.txt");
            f(&mut wp, Func::Enter);
            assert_eq!(wp.last_list.clone().map(|l| (real(l.0), l.1)), Some((real(dir.join("sub")), "*.txt".to_string())));
        }
        // without the extras the 5.1 list has no tree
        crate::dlg::set(false);
        let mut wp = list(&dir, false);
        crate::dlg::set_extras(false);
        keys(&mut wp, "t");
        f(&mut wp, Func::Underline);
        assert!(!screen(&wp).contains("Directory Tree") && screen(&wp).contains("Short/Long Display"));
        crate::dlg::set_extras(true);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_directory_tree_from_the_prompt() {
        let dir = folder("treep");
        for six in [false, true] {
            let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
            crate::dlg::set(six);
            let mut wp = Wp::new(80, 25);
            wp.settings.interface = if six { "62" } else { "51" }.into();
            wp.settings.default_dir = None;
            wp.cwd = dir.clone();
            f(&mut wp, Func::List);
            assert!(screen(&wp).contains(if six { "Directory Tree... F8" } else { "Dir " }), "{}", screen(&wp));
            // F8, Cancel: the prompt again; F8, a sub-directory, Enter: its list
            f(&mut wp, Func::Underline);
            assert!(screen(&wp).contains("Use as Pattern"), "{}", screen(&wp));
            f(&mut wp, Func::Cancel);
            assert!(wp.has_screens() && !screen(&wp).contains("Use as Pattern") && screen(&wp).contains("*.*"), "{}", screen(&wp));
            f(&mut wp, Func::Underline);
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Down);
            f(&mut wp, Func::Enter);
            assert_eq!(listed(&wp).map(real), Some(real(dir.join("sub"))));
            assert!(screen(&wp).contains(if six { "═ File Manager ═" } else { "Short/Long Display" }));
            // =, F8: the tree chooses the new default directory
            f(&mut wp, Func::Cancel);
            wp.cwd = dir.clone();
            f(&mut wp, Func::List);
            keys(&mut wp, "=");
            f(&mut wp, Func::Underline);
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Down);
            keys(&mut wp, "1");
            assert_eq!(real(wp.cwd.clone()), real(dir.join("sub")));
            assert!(wp.has_screens() && screen(&wp).contains("*.*"), "{}", screen(&wp));
            f(&mut wp, Func::Cancel);
            // 4 Use as Pattern: into the prompt, the pattern kept
            wp.cwd = dir.clone();
            f(&mut wp, Func::List);
            f(&mut wp, Func::Underline);
            f(&mut wp, Func::Right);
            f(&mut wp, Func::Down);
            keys(&mut wp, "u");
            keys(&mut wp, "x");
            f(&mut wp, Func::Backspace);
            f(&mut wp, Func::Enter);
            assert_eq!(listed(&wp).map(real), Some(real(dir.join("sub"))));
        }
        // the hint of the 5.1 prompt names the tree where there is room, and not without the extras
        crate::dlg::set(false);
        let mut wp = Wp::new(132, 25);
        wp.settings.default_dir = None;
        wp.cwd = PathBuf::from(if cfg!(windows) { "C:\\" } else { "/" });
        f(&mut wp, Func::List);
        assert!(screen(&wp).contains("F6 QuickList; F8 Tree)"), "{}", screen(&wp));
        crate::dlg::set_extras(false);
        assert!(!screen(&wp).contains("F8 Tree") && !screen(&wp).contains("QuickList"));
        f(&mut wp, Func::Underline);
        assert!(!screen(&wp).contains("Directory Tree"));
        crate::dlg::set_extras(true);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn look_at_a_picture() {
        let dir = folder("lookpic");
        // a red picture of 40 x 20
        std::fs::write(dir.join("pic.png"), crate::png::encode(&vec![0xFFFF0000u32; 40 * 20], 40, 20)).unwrap();
        let mut wp = list(&dir, false);
        onto(&mut wp, "pic");
        keys(&mut wp, "6");
        let s = screen(&wp);
        assert!(s.contains("pic.png") && s.contains("Picture:          PNG") && s.contains("File size:") && s.contains("Dimensions:       40 x 20 pixels") && s.contains("Look: 1 Next Doc; 2 Prev Doc: 0"), "{s}");
        // the text screen draws no pixels; the graphics modes show the picture
        let (w, h) = (640usize, 400usize);
        let mut buf = vec![0u32; w * h];
        wp.settings.screen_view = "text".into();
        assert!(!wp.draw_pixels(&mut buf, w, h, 16));
        for view in ["graphics", "page"] {
            wp.settings.screen_view = view.into();
            let mut buf = vec![0u32; w * h];
            assert!(wp.draw_pixels(&mut buf, w, h, 16));
            assert_eq!(buf[(h - 20) / 2 * w + w / 2] & 0xFFFFFF, 0xFF0000);
            assert_eq!(buf[5 * w + 5], 0x202020);
            // the last line of the text screen stays
            assert_eq!(buf[(h - 4) * w + 5], 0);
        }
        // a document is no picture; neither is text that is called .png
        std::fs::write(dir.join("fake.png"), "just words").unwrap();
        assert!(picture(&dir.join("fake.png")).is_none() && picture(&dir.join("beta.txt")).is_none());
        crate::fileio::save(&dir.join("d.wpd"), &crate::doc::Document::from_text("a document")).unwrap();
        assert!(picture(&dir.join("d.wpd")).is_none());
        // a WordPerfect picture
        std::fs::write(dir.join("w.wpg"), crate::wpg::tests_sample()).unwrap();
        let p = picture(&dir.join("w.wpg")).expect("a picture");
        assert!(p.kind == "WPG" && p.dims.is_some(), "{} {:?}", p.kind, p.dims);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
