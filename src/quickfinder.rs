//! The file manager extras of the 6.x interface: QuickFinder (a word
//! index over folders of documents, searched from List Files) and
//! QuickList (named shortcuts to folders and files).
//!
//! An index definition has a name, the folders and file patterns it
//! covers, and whether sub-folders count.  Its index holds, for every
//! word, the files it stands in and where.  Documents are only ever read.

use crate::filelist::{FileList, fmt_thousands, fmt_time, normalize, split_pattern, wild_match};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

/// Files larger than this are not read.
const MAX_FILE: u64 = 64 << 20;
/// A file that takes longer than this to read is left out.
const FILE_TIMEOUT: Duration = Duration::from_secs(20);
pub const DEFAULT_EXCLUDE: &str = "*.exe;*.com;*.dll;*.sys;*.bin;*.zip;*.7z;*.rar;*.iso;*.jpg;*.jpeg;*.png;*.gif;*.bmp;*.tif;*.tiff;*.ico;*.wpg;*.mp3;*.mp4;*.wav;*.avi;*.mov;*.ttf;*.otf;*.tmp;*.lnk;*.bk!";

pub use crate::qfindex::{Content, FileRec, Found, Index, Level, Made, Opts, Q, Words, parse_query, search};

// --------------------------------------------------------- definitions

/// An index definition, with what the last generation counted.
#[derive(Clone, Debug, PartialEq)]
pub struct Def {
    pub name: String,
    /// Name of the index file (without folder and extension).
    pub file: String,
    /// Folders, or folder plus pattern (`C:\Docs\Letters\*.docx`).
    pub paths: Vec<String>,
    pub subdirs: bool,
    /// File patterns left out, separated by `;`.
    pub exclude: String,
    pub files: u64,
    pub words: u64,
    /// When the index was last generated (seconds since 1970; 0 = never).
    pub built: u64,
    /// Index Options: the level, what of a document is taken, only
    /// documents, numbers too, left out by Update Index.
    pub level: Level,
    pub content: Content,
    pub docs_only: bool,
    pub numbers: bool,
    pub manual: bool,
    /// In the Shared list (else the Personal one); not written, it is
    /// where the definition was read from.
    pub shared: bool,
}

impl Default for Def {
    fn default() -> Def {
        Def { name: String::new(), file: String::new(), paths: vec![], subdirs: false, exclude: String::new(), files: 0, words: 0, built: 0, level: Level::default(), content: Content::default(), docs_only: true, numbers: true, manual: false, shared: false }
    }
}

/// Exclude Files of a new index of the 6.2 interface, as in 6.2.
pub const EXCLUDE_62: &str = "*.exe;*.com";

impl Def {
    /// A new definition of the 6.2 interface: the defaults of 6.2's
    /// QuickFinder Index Options (Level Document, Entire Document, not WP
    /// documents only, numbers, `*.exe; *.com` left out), in the list shown.
    pub fn new_62(name: String) -> Def {
        Def { name, level: Level::Document, content: Content::Entire, docs_only: false, numbers: true, exclude: EXCLUDE_62.into(), shared: list_shared(), ..Def::default() }
    }
    /// What an index of this definition is generated with.
    pub fn made(&self) -> Made {
        Made { level: self.level, content: self.content, numbers: self.numbers, docs_only: self.docs_only }
    }
    pub fn opts(&self) -> Opts {
        Opts { level: self.level, content: self.content, numbers: self.numbers, fold: true }
    }
}

#[cfg(test)]
thread_local! {
    /// Every test keeps its lists in a folder of its own.
    static TEST_ROOT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_test_root(p: PathBuf) {
    TEST_ROOT.with(|r| *r.borrow_mut() = Some(p));
}

/// Has this test a folder of its own for the lists?  (Outside tests: no.)
pub(crate) fn has_test_root() -> bool {
    #[cfg(test)]
    return TEST_ROOT.with(|r| r.borrow().is_some());
    #[cfg(not(test))]
    false
}

pub(crate) fn root() -> PathBuf {
    #[cfg(test)]
    {
        // (a test never reaches the real settings folder: without a folder
        // of its own, the tests' settings folder or the temp folder)
        if let Some(p) = TEST_ROOT.with(|r| r.borrow().clone()) {
            return p;
        }
        return crate::settings::CONFIG_OVERRIDE.get().cloned().unwrap_or_else(|| std::env::temp_dir().join("bsw51_test_config"));
    }
    #[cfg(not(test))]
    crate::settings::config_dir()
}

// ------------------------------------------- the Personal and Shared lists

/// Where the two lists of indexes are (6.2: Location of Files, QuickFinder
/// Files: Personal Path, Shared Path) and which one is shown (List
/// Indexes from).  The Personal list keeps its definitions in the settings
/// folder and its index files in its path (standard: the folder
/// `quickfinder` there); the Shared list keeps both in its path, so that
/// everyone who sets the same folder sees the same indexes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Locations {
    pub personal: Option<PathBuf>,
    pub shared: Option<PathBuf>,
    /// The Shared list is the one shown.
    pub shared_list: bool,
}

fn locations_file() -> PathBuf {
    root().join("qflocations.txt")
}

pub fn locations() -> Locations {
    let mut l = Locations::default();
    let path = |v: &str| (!v.trim().is_empty()).then(|| PathBuf::from(v.trim()));
    for line in std::fs::read_to_string(locations_file()).unwrap_or_default().lines() {
        match line.split_once('=') {
            Some(("personal", v)) => l.personal = path(v),
            Some(("shared", v)) => l.shared = path(v),
            Some(("list", v)) => l.shared_list = v.trim() == "shared",
            _ => {}
        }
    }
    l
}

pub fn save_locations(l: &Locations) -> std::io::Result<()> {
    let s = |p: &Option<PathBuf>| p.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
    std::fs::create_dir_all(root())?;
    std::fs::write(locations_file(), format!("personal={}\nshared={}\nlist={}\n", s(&l.personal), s(&l.shared), if l.shared_list { "shared" } else { "personal" }))
}

/// Is the Shared list the one shown?
pub fn list_shared() -> bool {
    locations().shared_list
}

/// Show the Personal or the Shared list.
pub fn set_list(shared: bool) {
    let mut l = locations();
    if l.shared_list != shared {
        l.shared_list = shared;
        let _ = save_locations(&l);
    }
}

/// The folder of the Personal index files (standard: `quickfinder` in the
/// settings folder).
pub fn personal_dir() -> PathBuf {
    locations().personal.unwrap_or_else(|| root().join("quickfinder"))
}

/// The folder of the Shared list (none until it is set).
pub fn shared_dir() -> Option<PathBuf> {
    locations().shared
}

/// What a new Personal path did with the index files of the Personal
/// indexes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moved {
    /// How many went along.
    pub moved: usize,
    /// Of those, the ones that found a file of their name in the new
    /// folder: (old name, new name); they went under the new name (the
    /// definition follows it), the file that was there stays as it was.
    pub renamed: Vec<(String, String)>,
    /// The ones that could not go: name, why.  Their definitions still
    /// name them; they stay in the old folder.
    pub failed: Vec<(String, String)>,
}

impl Moved {
    /// What to tell the user (empty: nothing moved, nothing to say).
    pub fn message(&self, dir: &Path) -> String {
        let mut m = String::new();
        if self.moved > 0 {
            m = format!("{} index files moved to {}", self.moved, dir.display());
            for (a, b) in &self.renamed {
                m.push_str(&format!("; {a}.qfx was there already: this list's is now {b}.qfx"));
            }
        }
        if !self.failed.is_empty() {
            let why: Vec<String> = self.failed.iter().map(|(n, e)| format!("{n}.qfx: {e}")).collect();
            let head = format!("ERROR: {} index files could not be moved ({})", self.failed.len(), why.join("; "));
            m = if m.is_empty() { head } else { format!("{head}; {m}") };
        }
        m
    }
}

/// Are `a` and `b` the same folder?
fn same_dir(a: &Path, b: &Path) -> bool {
    let (a, b) = (normalize(a), normalize(b));
    a == b || a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase() && cfg!(windows)
}

/// A new Personal path: the index files of the Personal indexes go
/// along (None: back to the standard folder).  The Shared path is
/// refused (two lists cannot share their index files).
pub fn set_personal(p: Option<PathBuf>) -> Result<Moved, String> {
    let to = p.clone().unwrap_or_else(|| root().join("quickfinder"));
    if shared_dir().is_some_and(|s| same_dir(&to, &s)) {
        return Err(format!("{} is the Shared path; the Personal path must be another folder", to.display()));
    }
    let (old, (mut defs, last)) = (personal_dir(), load_defs_of(false));
    // (the folder first: the path is saved only once it is there)
    if !same_dir(&to, &old) {
        std::fs::create_dir_all(&to).map_err(|e| format!("{} -- {e}", to.display()))?;
    }
    let mut l = locations();
    l.personal = p;
    save_locations(&l).map_err(|e| e.to_string())?;
    let new = personal_dir();
    let mut out = Moved::default();
    if same_dir(&new, &old) {
        return Ok(out);
    }
    let mut changed = false;
    for d in defs.iter_mut() {
        let a = old.join(format!("{}.qfx", d.file));
        if !a.is_file() {
            continue;
        }
        // a file of that name in the new folder: another name for this one
        let mut name = d.file.clone();
        let mut k = 2;
        while new.join(format!("{name}.qfx")).exists() {
            name = format!("{}{k}", d.file);
            k += 1;
        }
        let b = new.join(format!("{name}.qfx"));
        let moved = std::fs::rename(&a, &b).or_else(|_| std::fs::copy(&a, &b).and_then(|_| std::fs::remove_file(&a)));
        match moved {
            Ok(()) => {
                out.moved += 1;
                if name != d.file {
                    out.renamed.push((d.file.clone(), name.clone()));
                    d.file = name;
                    changed = true;
                }
            }
            Err(e) => {
                // (a copy that got made but whose original stayed: away with the copy)
                if a.is_file() && b.is_file() {
                    let _ = std::fs::remove_file(&b);
                }
                out.failed.push((d.file.clone(), e.to_string()));
            }
        }
    }
    if changed {
        save_defs_of(false, &defs, &last).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// A new Shared path (None: no Shared list).  The Personal path is
/// refused (two lists cannot share their index files).
pub fn set_shared(p: Option<PathBuf>) -> Result<(), String> {
    if let Some(p) = &p {
        if same_dir(p, &personal_dir()) {
            return Err(format!("{} is the Personal path; the Shared path must be another folder", p.display()));
        }
    }
    let mut l = locations();
    l.shared = p;
    save_locations(&l).map_err(|e| e.to_string())
}

fn defs_file_of(shared: bool) -> Option<PathBuf> {
    if shared { shared_dir().map(|d| d.join("quickfinder.txt")) } else { Some(root().join("quickfinder.txt")) }
}

pub fn index_path(d: &Def) -> PathBuf {
    let dir = if d.shared { shared_dir().unwrap_or_else(personal_dir) } else { personal_dir() };
    dir.join(format!("{}.qfx", d.file))
}

/// The definitions of the list shown and the name of the index used last.
pub fn load_defs() -> (Vec<Def>, String) {
    load_defs_of(list_shared())
}

/// The indexes of both lists, those of the list shown first.
pub fn all_defs() -> Vec<Def> {
    let s = list_shared();
    let mut v = load_defs_of(s).0;
    v.extend(load_defs_of(!s).0);
    v
}

/// The definitions of the Personal or the Shared list.
pub fn load_defs_of(shared: bool) -> (Vec<Def>, String) {
    let (mut defs, mut last) = (Vec::<Def>::new(), String::new());
    let text = defs_file_of(shared).and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    for l in text.lines().map(str::trim) {
        if let Some(n) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            defs.push(Def { name: n.to_string(), shared, ..Def::default() });
            continue;
        }
        let Some((k, v)) = l.split_once('=') else { continue };
        match (defs.last_mut(), k) {
            (None, "last") => last = v.to_string(),
            (Some(d), "file") => d.file = v.to_string(),
            (Some(d), "path") => d.paths.push(v.to_string()),
            (Some(d), "subdirs") => d.subdirs = v == "1",
            (Some(d), "exclude") => d.exclude = v.to_string(),
            (Some(d), "files") => d.files = v.parse().unwrap_or(0),
            (Some(d), "words") => d.words = v.parse().unwrap_or(0),
            (Some(d), "built") => d.built = v.parse().unwrap_or(0),
            (Some(d), "level") => d.level = Level::parse(v).unwrap_or_default(),
            (Some(d), "content") => d.content = Content::parse(v).unwrap_or_default(),
            (Some(d), "documents_only") => d.docs_only = v == "1",
            (Some(d), "numbers") => d.numbers = v == "1",
            (Some(d), "manual") => d.manual = v == "1",
            _ => {}
        }
    }
    defs.retain(|d| !d.file.is_empty());
    (defs, last)
}

/// Keep the definitions of the list shown.
pub fn save_defs(defs: &[Def], last: &str) -> std::io::Result<()> {
    save_defs_of(list_shared(), defs, last)
}

pub fn save_defs_of(shared: bool, defs: &[Def], last: &str) -> std::io::Result<()> {
    let Some(file) = defs_file_of(shared) else {
        return Err(std::io::Error::other("there is no Shared path (Location of Files)"));
    };
    let mut s = format!("last={last}\n");
    for d in defs {
        s.push_str(&format!("[{}]\nfile={}\n", d.name, d.file));
        for p in &d.paths {
            s.push_str(&format!("path={p}\n"));
        }
        s.push_str(&format!("subdirs={}\nexclude={}\nfiles={}\nwords={}\nbuilt={}\n", u8::from(d.subdirs), d.exclude, d.files, d.words, d.built));
        s.push_str(&format!("level={}\ncontent={}\ndocuments_only={}\nnumbers={}\nmanual={}\n", d.level.key(), d.content.key(), u8::from(d.docs_only), u8::from(d.numbers), u8::from(d.manual)));
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, s)
}

/// A folder or pattern of a definition with ` /s` at its end (6.2:
/// Include Subdirectories for this one): the rest, and whether.
pub fn path_sub(p: &str) -> (&str, bool) {
    let t = p.trim_end();
    match t.len().checked_sub(3).filter(|&k| t.is_char_boundary(k) && t[k..].eq_ignore_ascii_case(" /s")) {
        Some(k) => (t[..k].trim_end(), true),
        None => (t, false),
    }
}

/// A folder or pattern as typed, made complete (` /s` kept).
pub fn full_path(wp: &Wp, p: &str) -> String {
    let (p, sub) = path_sub(p);
    format!("{}{}", normalize(&wp.resolve_path(p)).display(), if sub { " /s" } else { "" })
}

/// A name as typed, made fit for a section heading.
pub(crate) fn clean_name(s: &str) -> String {
    s.trim().chars().filter(|c| !matches!(c, '[' | ']' | '\n' | '\r')).collect()
}

/// "a; b" → the single entries.
pub(crate) fn split_list(s: &str) -> Vec<String> {
    s.split(';').map(|p| p.trim().trim_matches('"').to_string()).filter(|p| !p.is_empty()).collect()
}

/// Add or replace a definition (by name, upper and lower case alike).
/// A new one gets an index file name of its own.
pub fn store_def(mut d: Def) -> Def {
    let (mut defs, _) = load_defs_of(d.shared);
    if d.file.is_empty() {
        d.file = file_for(&d.name, &defs);
    }
    match defs.iter_mut().find(|o| o.file == d.file) {
        Some(o) => *o = d.clone(),
        None => defs.push(d.clone()),
    }
    defs.sort_by_key(|d| d.name.to_lowercase());
    let _ = save_defs_of(d.shared, &defs, &d.name);
    d
}

/// The index file name made from a description, one no other index of
/// the list has.
fn file_for(name: &str, defs: &[Def]) -> String {
    let base: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).take(24).collect();
    let base = if base.is_empty() { "index".to_string() } else { base };
    let mut file = base.clone();
    let mut n = 1;
    while defs.iter().any(|o| o.file.eq_ignore_ascii_case(&file)) {
        n += 1;
        file = format!("{base}{n}");
    }
    file
}

/// The index file a new index of this description gets in its list.
pub fn suggest_file(name: &str, shared: bool) -> String {
    file_for(name, &load_defs_of(shared).0)
}

/// An index file name as typed (a whole path, with or without `.qfx`):
/// the name alone, fit for a file.
pub fn clean_file(file: &str) -> String {
    let file = Path::new(file.trim()).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let stem = match file.rsplit_once('.') {
        Some((a, e)) if e.eq_ignore_ascii_case("qfx") || e.eq_ignore_ascii_case("idx") => a.to_string(),
        _ => file,
    };
    stem.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

/// Give an index another file name (its index file goes along).
pub fn rename_file(d: &Def, file: &str) -> Result<Def, String> {
    let file = clean_file(file);
    if file.is_empty() || file == d.file {
        return Ok(d.clone());
    }
    if load_defs_of(d.shared).0.iter().any(|o| o.file.eq_ignore_ascii_case(&file)) {
        return Err(format!("The index file {file} belongs to another index"));
    }
    let mut n = d.clone();
    n.file = file;
    let (old, new) = (index_path(d), index_path(&n));
    if old.is_file() {
        std::fs::rename(&old, &new).map_err(|e| format!("Can't rename the index file -- {e}"))?;
    }
    let (mut defs, last) = load_defs_of(d.shared);
    defs.retain(|o| o.file != d.file);
    let _ = save_defs_of(d.shared, &defs, &last);
    Ok(store_def(n))
}

pub fn delete_def(name: &str) {
    let (mut defs, last) = load_defs();
    for d in defs.iter().filter(|d| d.name == name) {
        let _ = std::fs::remove_file(index_path(d));
    }
    defs.retain(|d| d.name != name);
    let _ = save_defs(&defs, &last);
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ------------------------------------------------- generating an index

/// The thread that reads the documents, so that one file that takes
/// forever (or breaks its reader) cannot hold up the program.
struct Worker {
    tx: Sender<(usize, PathBuf, Opts)>,
    rx: Receiver<(usize, Option<(Words, crate::qfindex::Meta)>)>,
}

/// Read one document through the normal loader (any supported format).
fn read_words(p: &Path, o: &Opts) -> Option<(Words, crate::qfindex::Meta)> {
    let d = crate::fileio::load(p).ok()?;
    Some(crate::qfindex::analyze(&d, o))
}

fn spawn_worker() -> Option<Worker> {
    let (tx, job_rx) = channel::<(usize, PathBuf, Opts)>();
    let (res_tx, rx) = channel();
    std::thread::Builder::new()
        .name("quickfinder".into())
        .stack_size(32 << 20)
        .spawn(move || {
            for (k, p, o) in job_rx {
                let r = std::panic::catch_unwind(|| read_words(&p, &o)).ok().flatten();
                if res_tx.send((k, r)).is_err() {
                    break;
                }
            }
        })
        .ok()?;
    Some(Worker { tx, rx })
}

#[derive(PartialEq)]
enum Phase {
    Scan,
    Read,
    Done,
}

/// What a generation did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    /// Files in the index now.
    pub files: usize,
    pub words: usize,
    /// Files read this time (new or changed).
    pub read: usize,
    /// Files taken out (gone, or no longer covered).
    pub removed: usize,
    /// Files that could not be read.
    pub skipped: usize,
    /// Files left out as no documents (Index Documents Only).
    pub nodoc: usize,
    /// Why every file was read again (an index of an older version, or
    /// other options).
    pub anew: Option<&'static str>,
    pub cancelled: bool,
    pub error: Option<String>,
    pub secs: f32,
}

/// Generating or updating one index, a piece at a time.
pub struct Job {
    pub def: Def,
    index: Index,
    /// Folders still to look into: (folder, pattern, depth, is a root,
    /// with the subdirectories).
    dirs: Vec<(PathBuf, String, u32, bool, bool)>,
    seen: HashSet<PathBuf>,
    found: Vec<FileRec>,
    todo: Vec<FileRec>,
    next: usize,
    sent: Option<Instant>,
    worker: Option<Worker>,
    phase: Phase,
    started: Instant,
    pub cancel: bool,
    pub stats: Stats,
    told: bool,
}

impl Job {
    /// `regenerate`: read every file again instead of only the changed ones.
    pub fn new(def: Def, regenerate: bool) -> Job {
        let mut anew = None;
        let mut index = if regenerate { Index::default() } else { Index::load(&index_path(&def)).unwrap_or_default() };
        // an index made otherwise (or by 2.0.5) can't be updated: all again
        if !index.files.is_empty() && index.made != Some(def.made()) {
            anew = Some(if index.made.is_none() { "made by an older version" } else { "its options changed" });
            index = Index::default();
        }
        index.made = Some(def.made());
        let mut dirs = Vec::new();
        for p in def.paths.iter().rev() {
            let (p, sub) = path_sub(p);
            let (dir, pat) = split_pattern(&normalize(Path::new(p)));
            dirs.push((dir, pat, 0, true, sub || def.subdirs));
        }
        Job { def, index, dirs, seen: HashSet::new(), found: vec![], todo: vec![], next: 0, sent: None, worker: None, phase: Phase::Scan, started: Instant::now(), cancel: false, stats: Stats { anew, ..Stats::default() }, told: false }
    }

    pub fn done(&self) -> bool {
        self.phase == Phase::Done
    }

    /// One line for the status line.
    pub fn status(&self) -> String {
        match self.phase {
            Phase::Scan => format!("Indexing {}: looking through the folders, {} files", self.def.name, self.found.len()),
            _ => {
                let name = self.todo.get(self.next).and_then(|f| f.path.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                format!("Indexing {}: {} of {}  {}", self.def.name, (self.next + 1).min(self.todo.len()), self.todo.len(), name)
            }
        }
    }

    fn excluded(&self, name: &str) -> bool {
        self.def.exclude.split(';').map(str::trim).any(|p| !p.is_empty() && wild_match(p, name))
    }

    fn scan_one(&mut self) {
        let Some((dir, pat, depth, is_root, deep)) = self.dirs.pop() else {
            self.reconcile();
            return;
        };
        let rd = match std::fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(e) => {
                // a folder of the definition that can't be read (a drive that
                // is not there): the index stays as it is
                if is_root {
                    self.stats.error = Some(format!("ERROR: {} -- {e}", dir.display()));
                    self.phase = Phase::Done;
                }
                return;
            }
        };
        let mut subs = Vec::new();
        for de in rd.flatten() {
            if crate::sys::is_hidden(&de) {
                continue;
            }
            let Ok(md) = de.metadata() else { continue };
            let name = de.file_name().to_string_lossy().into_owned();
            if md.is_dir() {
                if deep && depth < 40 {
                    subs.push(de.path());
                }
            } else if wild_match(&pat, &name) && !self.excluded(&name) && self.seen.insert(de.path()) {
                let mtime = md.modified().ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                self.found.push(FileRec { path: de.path(), size: md.len(), mtime, tokens: 0, ok: true, ..FileRec::default() });
            }
        }
        subs.sort();
        for s in subs.into_iter().rev() {
            self.dirs.push((s, pat.clone(), depth + 1, false, true));
        }
    }

    /// After the folders are known: files that are gone or changed leave
    /// the index, new and changed ones are to be read.
    fn reconcile(&mut self) {
        let now: HashMap<&Path, &FileRec> = self.found.iter().map(|f| (f.path.as_path(), f)).collect();
        let keep: Vec<bool> = self.index.files.iter().map(|o| now.get(o.path.as_path()).is_some_and(|n| n.size == o.size && n.mtime == o.mtime)).collect();
        self.stats.removed = self.index.files.iter().filter(|o| !now.contains_key(o.path.as_path())).count();
        self.index.retain(&keep);
        let have: HashSet<&Path> = self.index.files.iter().map(|f| f.path.as_path()).collect();
        self.todo = self.found.iter().filter(|f| !have.contains(f.path.as_path())).cloned().collect();
        self.todo.sort_by(|a, b| a.path.cmp(&b.path));
        self.found = Vec::new();
        self.seen = HashSet::new();
        self.phase = Phase::Read;
    }

    fn take(&mut self, words: Option<(Words, crate::qfindex::Meta)>) {
        let mut rec = self.todo[self.next].clone();
        match words {
            Some((w, meta)) => {
                rec.tokens = meta.parts[9];
                rec.meta = meta;
                self.index.add(rec, w);
                self.stats.read += 1;
            }
            None => {
                rec.ok = false;
                self.index.add(rec, Words::new());
                self.stats.skipped += 1;
            }
        }
        self.next += 1;
        self.sent = None;
    }

    fn read_some(&mut self, until: Instant) {
        while Instant::now() < until {
            if self.sent.is_none() {
                let Some(rec) = self.todo.get(self.next) else {
                    self.finish();
                    return;
                };
                if rec.size > MAX_FILE {
                    self.take(None);
                    continue;
                }
                // Filename Only: nothing to read
                if self.def.content == Content::Filename {
                    self.take(Some(Default::default()));
                    continue;
                }
                // Index Documents Only: a program or a picture is left out
                if self.def.docs_only && crate::qfindex::no_document(&rec.path, DEFAULT_EXCLUDE) {
                    self.take(None);
                    self.stats.skipped -= 1;
                    self.stats.nodoc += 1;
                    continue;
                }
                if self.worker.is_none() {
                    self.worker = spawn_worker();
                }
                let sent = self.worker.as_ref().is_some_and(|w| w.tx.send((self.next, rec.path.clone(), self.def.opts())).is_ok());
                if !sent {
                    self.worker = None;
                    self.take(None);
                    continue;
                }
                self.sent = Some(Instant::now());
            }
            let wait = until.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
            let got = self.worker.as_ref().map(|w| w.rx.recv_timeout(wait));
            match got {
                Some(Ok((k, r))) if k == self.next => self.take(r),
                Some(Ok(_)) => {}
                Some(Err(RecvTimeoutError::Timeout)) => {
                    if self.sent.is_some_and(|t| t.elapsed() > FILE_TIMEOUT) {
                        // leave the reader to itself and go on with a new one
                        self.worker = None;
                        self.take(None);
                    }
                }
                _ => {
                    self.worker = None;
                    self.take(None);
                }
            }
        }
    }

    fn finish(&mut self) {
        self.worker = None;
        self.phase = Phase::Done;
        self.stats.files = self.index.files.iter().filter(|f| f.ok).count();
        self.stats.words = self.index.words.len();
        if let Err(e) = self.index.save(&index_path(&self.def)) {
            self.stats.error = Some(format!("ERROR: Can't write the index -- {e}"));
            return;
        }
        self.def.files = self.stats.files as u64;
        self.def.words = self.stats.words as u64;
        self.def.built = now_secs().max(1);
        self.def = store_def(self.def.clone());
    }

    /// Work for about `budget`.  Returns false when the index is finished
    /// (or given up).
    pub fn step(&mut self, budget: Duration) -> bool {
        let until = Instant::now() + budget;
        if self.cancel && self.phase != Phase::Done {
            // what has been read so far is kept; the rest comes with the next update
            self.stats.cancelled = true;
            if self.phase == Phase::Scan {
                self.phase = Phase::Done;
            } else {
                self.finish();
            }
        }
        while self.phase == Phase::Scan && Instant::now() < until {
            self.scan_one();
        }
        if self.phase == Phase::Read {
            self.read_some(until);
        }
        if self.phase == Phase::Done {
            self.stats.secs = self.started.elapsed().as_secs_f32();
        }
        self.phase != Phase::Done
    }

    /// Run to the end.
    #[cfg(test)]
    pub fn run(mut self) -> Stats {
        while self.step(Duration::from_millis(200)) {}
        self.stats
    }
}

/// One line that says what a generation did.
fn report(name: &str, s: &Stats) -> String {
    if let Some(e) = &s.error {
        return e.clone();
    }
    let mut m = format!("Index {name}: {} files, {} different words", fmt_thousands(s.files as u64), fmt_thousands(s.words as u64));
    m.push_str(&format!("; {} read", s.read));
    if s.removed > 0 {
        m.push_str(&format!(", {} removed", s.removed));
    }
    if s.skipped > 0 {
        m.push_str(&format!(", {} not readable", s.skipped));
    }
    if s.nodoc > 0 {
        m.push_str(&format!(", {} no documents", s.nodoc));
    }
    m.push_str(&format!(" ({:.1} s)", s.secs));
    if s.cancelled {
        m.push_str(" -- stopped");
    }
    if let Some(why) = s.anew {
        m.push_str(&format!(" -- generated anew ({why})"));
    }
    m
}

thread_local! {
    /// The index being generated (one at a time, on the UI thread).
    static JOB: RefCell<Option<Job>> = const { RefCell::new(None) };
    /// The indexes that follow it (Update Index, Generate Marked Indexes).
    static QUEUE: RefCell<std::collections::VecDeque<(Def, bool)>> = const { RefCell::new(std::collections::VecDeque::new()) };
}

/// Called from the event loop: go on with the index being generated.
/// Returns true while there is one (the screen is then drawn again).
pub fn step(wp: &mut Wp) -> bool {
    // scripts and tests wait for the end; the window stays responsive
    let wait = cfg!(test) || crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed);
    let finished = JOB.with(|j| {
        let mut j = j.borrow_mut();
        let job = j.as_mut()?;
        if job.told {
            return None;
        }
        while job.step(Duration::from_millis(40)) {
            if !wait {
                return Some(false);
            }
        }
        job.told = true;
        Some(true)
    });
    match finished {
        None => false,
        Some(false) => true,
        Some(true) => {
            // wakes the progress line, which then shows the result
            wp.input(Input::Func(Func::Home));
            true
        }
    }
}

type Then = Box<dyn FnOnce(String) -> Box<dyn Screen>>;

/// The status line while an index is generated; Cancel stops it.
struct Progress {
    /// What comes when all are done, with the message.
    then: Option<Then>,
    told: Vec<String>,
}

/// Generate one index; then the list of indexes with what was done.
pub(crate) fn start_job(def: Def, regenerate: bool, back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    start_jobs(vec![(def, regenerate)], Box::new(move |m| indexes_with(back, ctx, &m)))
}

/// Generate several indexes one after the other (`true`: all files
/// again, else only what changed); `then` gets the message at the end.
pub(crate) fn start_jobs(mut jobs: Vec<(Def, bool)>, then: Then) -> Box<dyn Screen> {
    let first = (!jobs.is_empty()).then(|| jobs.remove(0));
    QUEUE.with(|q| *q.borrow_mut() = jobs.into_iter().collect());
    JOB.with(|j| *j.borrow_mut() = first.map(|(d, r)| Job::new(d, r)));
    Box::new(Progress { then: Some(then), told: vec![] })
}

impl Screen for Progress {
    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        let done = JOB.with(|j| {
            let mut j = j.borrow_mut();
            match j.as_mut() {
                Some(job) if !job.done() => {
                    if matches!(i, Input::Func(Func::Cancel | Func::Esc | Func::Exit)) {
                        job.cancel = true;
                    }
                    None
                }
                _ => {
                    let cancelled = j.as_ref().is_some_and(|job| job.stats.cancelled);
                    let msg = j.take().map(|job| report(&job.def.name, &job.stats));
                    // the next one, unless Cancel stopped this one
                    let next = QUEUE.with(|q| if cancelled { q.borrow_mut().clear(); None } else { q.borrow_mut().pop_front() });
                    if let Some((d, r)) = next {
                        *j = Some(Job::new(d, r));
                    }
                    Some((msg, j.is_none()))
                }
            }
        });
        match done {
            Some((msg, last)) => {
                self.told.extend(msg);
                if !last {
                    return Outcome::Keep;
                }
                let msg = match self.told.len() {
                    0 => "No index to generate".to_string(),
                    1 => self.told[0].clone(),
                    n => format!("{n} indexes: {}", self.told.iter().map(|m| m.strip_prefix("Index ").unwrap_or(m)).collect::<Vec<_>>().join(" | ")),
                };
                match self.then.take() {
                    Some(f) => Outcome::Replace(f(msg)),
                    None => Outcome::Close,
                }
            }
            None => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (row, st) = (g.rows - 1, wp.theme.normal);
        g.fill_row(row, 0, g.cols, ' ', st);
        let s = JOB.with(|j| j.borrow().as_ref().map(|j| j.status()).unwrap_or_default());
        let hint = "  (Cancel to stop)";
        let s: String = s.chars().take(g.cols.saturating_sub(hint.len() + 1)).collect();
        let c = g.text(0, row, &s, st);
        g.text(c, row, hint, st);
        g.cursor = Some(((c + hint.len()).min(g.cols - 1), row));
    }
}

// ------------------------------------------------------------ QuickList

fn quicklist_file() -> PathBuf {
    root().join("quicklist.txt")
}

/// The QuickList: (description, folder / pattern / file), by description.
pub fn load_quicklist() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(quicklist_file()).unwrap_or_default();
    let mut v: Vec<(String, String)> = text.lines().filter_map(|l| l.split_once('=')).map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).filter(|(a, b)| !a.is_empty() && !b.is_empty()).collect();
    v.sort_by_key(|e| e.0.to_lowercase());
    v
}

pub fn save_quicklist(v: &[(String, String)]) -> std::io::Result<()> {
    std::fs::create_dir_all(root())?;
    std::fs::write(quicklist_file(), v.iter().map(|(a, b)| format!("{a}={b}\n")).collect::<String>())
}

/// Add an entry, or change the one with this description.
pub fn set_quick(name: &str, path: &str) {
    let name: String = clean_name(name).replace('=', "-");
    if name.is_empty() || path.trim().is_empty() {
        return;
    }
    let mut v = load_quicklist();
    v.retain(|e| !e.0.eq_ignore_ascii_case(&name));
    v.push((name, path.trim().to_string()));
    v.sort_by_key(|e| e.0.to_lowercase());
    let _ = save_quicklist(&v);
}

pub fn delete_quick(name: &str) {
    let mut v = load_quicklist();
    v.retain(|e| e.0 != name);
    let _ = save_quicklist(&v);
}

// ------------------------------------------------------- the two lists

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Finder,
    Quick,
}

/// The list of indexes (QuickFinder) or of QuickList entries, with its
/// menu.  `back` is the screen Cancel returns to; `ctx` the folder that
/// was on screen (suggested for new entries).
pub struct Pick {
    kind: Kind,
    rows: Vec<(String, String)>,
    sel: usize,
    top: usize,
    back: Option<Box<dyn Screen>>,
    ctx: PathBuf,
    ns: Option<String>,
    msg: String,
}

/// QuickFinder: in the 6.2 interface the search box (F4 there lists the
/// indexes), in the 5.1 interface the indexes (7 there is the search screen).
pub fn finder(back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    if crate::dlg::on() { crate::qfsearch::open(back, ctx) } else { indexer(back, ctx) }
}

/// The list of the indexes: search, create, update.
pub fn indexer(back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    indexes_with(back, ctx, "")
}

/// The indexes with a message (what a generation did): the File Indexer
/// box of the 6.2 interface, the list of the 5.1 one.
pub fn indexes_with(back: Option<Box<dyn Screen>>, ctx: PathBuf, msg: &str) -> Box<dyn Screen> {
    if crate::dlg::on() {
        return crate::qfbox::indexer(back, ctx, msg);
    }
    let mut p = Pick::new(Kind::Finder, back, ctx);
    p.msg = msg.to_string();
    Box::new(p)
}

/// Search one index (its level must allow the search).
pub fn search_def(def: &Def, q: &Q) -> Result<Vec<Found>, String> {
    let ix = Index::load(&index_path(def)).map_err(|e| format!("Can't read the index {} -- {e}", def.name))?;
    if let Some(m) = ix.made {
        crate::qfindex::check_level(q, m.level, &def.name)?;
    }
    Ok(search(&ix, q))
}

/// The QuickList screen.
pub fn quicklist(back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    Box::new(Pick::new(Kind::Quick, back, ctx))
}

const FINDER_MENU: &str = "1 ~Search; 2 ~Create; 3 ~Edit; 4 ~Update; 5 Re~generate; 6 ~Delete: ";
/// (5.1 interface: 7 is the search screen, which the 6.2 interface opens first)
const FINDER_MENU_51: &str = "1 ~Search; 2 ~Create; 3 ~Edit; 4 ~Update; 5 Re~generate; 6 ~Delete; 7 ~Find Files: ";
const QUICK_MENU: &str = "1 ~Select; 2 ~Create; 3 ~Edit; 4 ~Delete; 5 ~Use as Pattern; N ~Name Search: ";

impl Pick {
    fn new(kind: Kind, back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Pick {
        let mut p = Pick { kind, rows: vec![], sel: 0, top: 0, back, ctx, ns: None, msg: String::new() };
        match kind {
            Kind::Quick => p.rows = load_quicklist(),
            Kind::Finder => {
                let (defs, last) = load_defs();
                p.sel = defs.iter().position(|d| d.name == last).unwrap_or(0);
                p.rows = defs
                    .iter()
                    .map(|d| {
                        let detail = if d.built == 0 {
                            "not generated yet".to_string()
                        } else {
                            let (date, time) = fmt_time(SystemTime::UNIX_EPOCH + Duration::from_secs(d.built));
                            format!("{:>7} files {:>9} words  {date} {time}", fmt_thousands(d.files), fmt_thousands(d.words))
                        };
                        (d.name.clone(), detail)
                    })
                    .collect();
            }
        }
        p
    }

    fn named(mut self, name: &str) -> Pick {
        if let Some(k) = self.rows.iter().position(|r| r.0 == name) {
            self.sel = k;
        }
        self
    }

    fn with_msg(mut self, m: &str) -> Box<dyn Screen> {
        self.msg = m.to_string();
        Box::new(self)
    }

    fn leave(&mut self) -> Outcome {
        match self.back.take() {
            Some(s) => Outcome::Replace(s),
            None => Outcome::Close,
        }
    }

    fn cur_def(&self) -> Option<Def> {
        let name = &self.rows.get(self.sel)?.0;
        load_defs().0.into_iter().find(|d| &d.name == name)
    }

    fn menu(&self) -> &'static str {
        match self.kind {
            Kind::Quick => QUICK_MENU,
            Kind::Finder if crate::dlg::on() => FINDER_MENU,
            Kind::Finder => FINDER_MENU_51,
        }
    }

    fn finder_key(&mut self, key: char) -> Outcome {
        let ctx = self.ctx.clone();
        let def = self.cur_def();
        match (key, def) {
            ('7', _) if !crate::dlg::on() => Outcome::Replace(crate::qfsearch::open(self.back.take(), ctx)),
            // (the list last chosen in the 6.2 interface is the Shared one, without a path)
            ('2', _) | ('1', None) if list_shared() && shared_dir().is_none() => {
                self.msg = "There is no Shared path yet (Location of Files, 6.2 interface)".into();
                Outcome::Keep
            }
            ('2', _) | ('1', None) => {
                let back = self.back.take();
                Outcome::Replace(Prompt::new("Name of the new index:", "", move |_wp, s| {
                    let name = clean_name(&s.unwrap_or_default());
                    if name.is_empty() {
                        return Some(indexer(back, ctx));
                    }
                    if load_defs().0.iter().any(|d| d.name.eq_ignore_ascii_case(&name)) {
                        return Some(Pick::new(Kind::Finder, back, ctx).named(&name).with_msg("ERROR: An index with this name exists already"));
                    }
                    let suggest = format!("{}", ctx.join("*.*").display());
                    Some(Prompt::new("Directories and files to index:", &suggest, move |_wp, s| {
                        let paths = split_list(&s.unwrap_or_default());
                        if paths.is_empty() {
                            return Some(indexer(back, ctx));
                        }
                        Some(
                            YesNo::new("Include subdirectories?", true, move |wp, yes| {
                                let paths = paths.iter().map(|p| normalize(&wp.resolve_path(p)).display().to_string()).collect();
                                // (in the list shown, where the check for the name looked)
                                let def = store_def(Def { name, paths, subdirs: yes, exclude: DEFAULT_EXCLUDE.into(), shared: list_shared(), ..Def::default() });
                                Some(start_job(def, true, back, ctx))
                            }),
                        )
                    }))
                }))
            }
            (_, None) => {
                self.msg = "There is no index yet: 2 Create".into();
                Outcome::Keep
            }
            ('1', Some(def)) => {
                if def.built == 0 {
                    self.msg = "This index has not been generated yet: 4 Update".into();
                    return Outcome::Keep;
                }
                let back = self.back.take();
                Outcome::Replace(Prompt::new("Search for (& and, | or, ! not, \"a phrase\", * ?):", "", move |_wp, s| {
                    let again = |back, m: &str| Some(Pick::new(Kind::Finder, back, ctx.clone()).named(&def.name).with_msg(m));
                    let Some(text) = s.filter(|s| !s.trim().is_empty()) else { return again(back, "") };
                    let q = match parse_query(&text) {
                        Ok(q) => q,
                        Err(e) => return again(back, &format!("ERROR: {e}")),
                    };
                    let found = match search_def(&def, &q) {
                        Ok(f) => f,
                        Err(e) => return again(back, &format!("ERROR: {e}")),
                    };
                    let (defs, _) = load_defs();
                    let _ = save_defs(&defs, &def.name);
                    match FileList::found(&format!("QuickFinder {}: {}", def.name, text.trim()), found.into_iter().map(|f| (f.path, f.hits)).collect()) {
                        Some(list) => Some(Box::new(list) as Box<dyn Screen>),
                        None => again(back, "* Not found *"),
                    }
                }))
            }
            ('3', Some(def)) => Outcome::Replace(edit_menu(def, self.back.take(), ctx)),
            ('4' | '5', Some(def)) => Outcome::Replace(start_job(def, key == '5', self.back.take(), ctx)),
            ('6', Some(def)) => {
                let back = self.back.take();
                Outcome::Replace(YesNo::new(&format!("Delete the index {}?", def.name), false, move |_wp, yes| {
                    if yes {
                        delete_def(&def.name);
                    }
                    Some(indexer(back, ctx))
                }))
            }
            _ => Outcome::Keep,
        }
    }

    fn quick_key(&mut self, wp: &mut Wp, key: char) -> Outcome {
        let ctx = self.ctx.clone();
        let cur = self.rows.get(self.sel).cloned();
        // opened from a prompt for a file name: Select and Use as Pattern answer it
        if let (Some((_, path)), '1' | '5') = (&cur, key) {
            if let Some(out) = crate::fileprompt::hand_back(wp, &mut self.back, path, key == '1') {
                return out;
            }
        }
        match (key, cur) {
            ('2', _) | ('1', None) => Outcome::Replace(quick_edit(None, self.back.take(), ctx)),
            ('3', Some(e)) => Outcome::Replace(quick_edit(Some(e), self.back.take(), ctx)),
            ('1', Some((_, path))) => {
                let p = normalize(&wp.resolve_path(&path));
                if !path.contains(['*', '?']) && p.is_file() {
                    wp.retrieve(&p);
                    return Outcome::Close;
                }
                let (dir, pat) = split_pattern(&p);
                if !dir.is_dir() {
                    self.msg = "ERROR: Invalid drive/path specification".into();
                    return Outcome::Keep;
                }
                Outcome::Replace(Box::new(FileList::open(dir, pat)))
            }
            ('5', Some((_, path))) => Outcome::Replace(crate::filelist::dir_prompt(&path)),
            ('4', Some((name, _))) => {
                let back = self.back.take();
                Outcome::Replace(YesNo::new(&format!("Delete {name} from the QuickList?"), false, move |_wp, yes| {
                    if yes {
                        delete_quick(&name);
                    }
                    Some(quicklist(back, ctx))
                }))
            }
            _ => Outcome::Keep,
        }
    }

    fn visible(&self, rows: usize) -> usize {
        if crate::dlg::on() { rows.saturating_sub(10).clamp(3, 14) } else { rows.saturating_sub(6).max(1) }
    }
}

/// Description, then folder or file: a new QuickList entry, or one changed.
fn quick_edit(old: Option<(String, String)>, back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    let (name0, path0) = old.clone().unwrap_or_else(|| (String::new(), format!("{}", ctx.join("*.*").display())));
    let editing = old.is_some();
    Prompt::new("QuickList description:", &name0, move |_wp, s| {
        let name = clean_name(&s.unwrap_or_default());
        if name.is_empty() {
            return Some(quicklist(back, ctx));
        }
        // a new entry: typing replaces the suggested folder; an old one is edited
        let mut p = Prompt::for_file("Directory or file name:", &path0, move |_wp, s| {
                if let Some(path) = s.filter(|s| !s.trim().is_empty()) {
                    if let Some((old_name, _)) = &old {
                        delete_quick(old_name);
                    }
                    set_quick(&name, &path);
                }
                Some(Box::new(Pick::new(Kind::Quick, back, ctx).named(&name)) as Box<dyn Screen>)
        });
        p.replace_on_type = !editing;
        Some(p)
    })
    .keep_text()
}

/// Edit an index definition: one item at a time, then back to this menu.
fn edit_menu(def: Def, back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    let sub = format!("~Subdirectories: {}", if def.subdirs { "Yes" } else { "No" });
    let (d2, ctx2) = (def.clone(), ctx.clone());
    // the two closures share the screen to go back to
    let back = std::rc::Rc::new(RefCell::new(back));
    let back2 = back.clone();
    let mut m = MenuLine::new(&["~Name", "~Directories and Files", sub.as_str(), "~Leave Out", "~Options"], move |_wp, k| {
        let back = back.borrow_mut().take();
        let mut def = def;
        match k {
            0 => Some(Prompt::new("Index name:", &def.name.clone(), move |_wp, s| {
                let name = clean_name(&s.unwrap_or_default());
                if !name.is_empty() && !load_defs().0.iter().any(|d| d.file != def.file && d.name.eq_ignore_ascii_case(&name)) {
                    def.name = name;
                    def = store_def(def);
                }
                Some(edit_menu(def, back, ctx))
            })
            .keep_text() as Box<dyn Screen>),
            1 => Some(Prompt::new("Directories and files to index:", &def.paths.join("; "), move |wp, s| {
                let paths: Vec<String> = split_list(&s.unwrap_or_default()).iter().map(|p| full_path(wp, p)).collect();
                if !paths.is_empty() {
                    def.paths = paths;
                    def = store_def(def);
                }
                Some(edit_menu(def, back, ctx))
            })
            .keep_text()),
            2 => {
                def.subdirs = !def.subdirs;
                Some(edit_menu(store_def(def), back, ctx))
            }
            // Index Options: the same items as the box of the 6.2 interface
            4 => {
                let shared = std::rc::Rc::new(RefCell::new(def));
                let s2 = shared.clone();
                Some(crate::qfbox::then(crate::qfbox::options(shared), move |_, _| Some(edit_menu(s2.borrow().clone(), back, ctx))))
            }
            _ => Some(Prompt::new("Files to leave out:", &def.exclude.clone(), move |_wp, s| {
                if let Some(s) = s {
                    def.exclude = split_list(&s).join(";");
                    def = store_def(def);
                }
                Some(edit_menu(def, back, ctx))
            })
            .keep_text()),
        }
    })
    .prefix(&format!("Index {}: ", d2.name));
    m.on_cancel = Some(Box::new(move |_wp: &mut Wp| {
        let back = back2.borrow_mut().take();
        Some(Pick::new(Kind::Finder, back, ctx2).named(&d2.name).with_msg("After a change: 4 Update"))
    }));
    m
}

impl Screen for Pick {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n >= self.rows.len() {
            return Outcome::Keep;
        }
        self.sel = n;
        if double { self.input(wp, &Input::Char('1')) } else { Outcome::Keep }
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.rows.len();
        let page = self.visible(wp.rows);
        if let Some(ns) = &mut self.ns {
            match i {
                Input::Char(c) => {
                    ns.push(*c);
                    let pref = ns.to_lowercase();
                    if let Some(k) = self.rows.iter().position(|r| r.0.to_lowercase().starts_with(&pref)) {
                        self.sel = k;
                    }
                    return self.scroll(page);
                }
                Input::Func(Func::Backspace) => {
                    ns.pop();
                    return Outcome::Keep;
                }
                _ => {
                    self.ns = None;
                    if matches!(i, Input::Func(Func::Enter | Func::Cancel | Func::Exit)) {
                        return Outcome::Keep;
                    }
                }
            }
        }
        if !matches!(i, Input::Func(Func::Home)) {
            self.msg.clear();
        }
        let key = match i {
            Input::Func(Func::Down) => {
                self.sel = (self.sel + 1).min(n.saturating_sub(1));
                return self.scroll(page);
            }
            Input::Func(Func::Up) => {
                self.sel = self.sel.saturating_sub(1);
                return self.scroll(page);
            }
            Input::Func(Func::PgDn | Func::ScreenDown) => {
                self.sel = (self.sel + page).min(n.saturating_sub(1));
                return self.scroll(page);
            }
            Input::Func(Func::PgUp | Func::ScreenUp) => {
                self.sel = self.sel.saturating_sub(page);
                return self.scroll(page);
            }
            Input::Func(Func::End) => {
                self.sel = n.saturating_sub(1);
                return self.scroll(page);
            }
            Input::Func(Func::GoTo) => {
                self.sel = 0;
                return self.scroll(page);
            }
            Input::Func(Func::Cancel | Func::Exit | Func::Esc) | Input::Char('0' | ' ') => return self.leave(),
            Input::Func(Func::SearchFwd) => 'n',
            Input::Func(Func::Enter) => '1',
            Input::Char(c) => c.to_ascii_lowercase(),
            _ => return Outcome::Keep,
        };
        if key == 'n' {
            self.ns = Some(String::new());
            return Outcome::Keep;
        }
        // a letter of the menu chooses like its number
        let menu = self.menu();
        let key = menu.split("; ").find(|part| part.to_lowercase().contains(&format!("~{key}"))).and_then(|p| p.chars().next()).filter(|c| c.is_ascii_digit()).unwrap_or(key);
        match self.kind {
            Kind::Finder => self.finder_key(key),
            Kind::Quick => self.quick_key(wp, key),
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let box_look = crate::dlg::on();
        let vis = self.visible(g.rows);
        let title = if self.kind == Kind::Finder { "QuickFinder: Indexes" } else { "QuickList" };
        let menu = self.menu();
        let (st, hi, sel_st) = if box_look { (crate::dlg::BOX, crate::dlg::MN, crate::dlg::SEL) } else { (wp.theme.normal, wp.menu_style(), wp.theme.block) };
        // where the list, the message and the menu stand
        let (x, y, w, menu_row) = if box_look {
            let (w, h) = (g.cols.saturating_sub(2).min(78), vis + 6);
            let (x, y) = crate::dlg::place(g, w, h);
            crate::dlg::frame(g, x, y, w, h, title);
            (x + 2, y + 1, w - 4, y + h - 2)
        } else {
            g.clear(st);
            g.text(1, 0, title, wp.strong());
            g.fill_row(1, 0, g.cols, '─', st);
            (1, 2, g.cols - 2, g.rows - 1)
        };
        let namew = (w / 3).clamp(12, 30);
        if self.rows.is_empty() {
            g.text(x, y, if self.kind == Kind::Finder { "(no index yet -- 2 Create makes one)" } else { "(empty -- 2 Create adds a directory or file)" }, st);
        }
        for r in 0..vis {
            let k = self.top + r;
            let Some((name, detail)) = self.rows.get(k) else { break };
            let name: String = name.chars().take(namew).collect();
            let line: String = format!("{name:<namew$}  {detail}").chars().take(w).collect();
            g.text(x, y + r, &format!("{line:<w$}"), if k == self.sel { sel_st } else { st });
            wp.hit(y + r, x, x + w, crate::ui::HitAction::Select(k));
        }
        // what the highlighted index covers
        if self.kind == Kind::Finder && self.msg.is_empty() {
            if let Some(d) = self.cur_def() {
                let s = format!("{}{}", d.paths.join("; "), if d.subdirs { "  (with subdirectories)" } else { "" });
                g.text(x, menu_row - 1, &s.chars().take(w).collect::<String>(), st);
            }
        }
        g.text(x, menu_row - 1, &self.msg.chars().take(w).collect::<String>(), st);
        if let Some(ns) = &self.ns {
            let c = g.text(x, menu_row, &format!("(Name Search; Enter or arrows to Exit) {ns}"), st);
            g.cursor = Some((c, menu_row));
            return;
        }
        let c = g.text_menu(x, menu_row, menu, st, hi);
        let mut hx = x;
        for part in menu.trim_end_matches(": ").split("; ") {
            let pw = crate::dlg::width(part);
            let key = part.chars().next().filter(|c| c.is_ascii_digit()).unwrap_or('n');
            wp.hit(menu_row, hx, hx + pw, crate::ui::HitAction::Input(Input::Char(key)));
            hx += pw + 2;
        }
        g.text(c, menu_row, "1", if box_look { st } else { wp.strong() });
        g.cursor = Some((c, menu_row));
    }
}

impl Pick {
    fn scroll(&mut self, vis: usize) -> Outcome {
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + vis {
            self.top = self.sel + 1 - vis;
        }
        Outcome::Keep
    }
}

// ================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Document;
    use crate::qfindex::tokenize;

    /// A scratch folder for one test: its documents in `docs`, its lists
    /// in `cfg` (never the real settings folder).
    fn scratch(name: &str) -> PathBuf {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let dir = std::env::temp_dir().join(format!("bsw51-qf-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("docs/sub")).unwrap();
        TEST_ROOT.with(|r| *r.borrow_mut() = Some(dir.join("cfg")));
        dir
    }

    pub(crate) fn write(p: &Path, text: &str) {
        crate::fileio::save(p, &Document::from_text(text)).unwrap();
    }

    fn names(v: &[Found]) -> Vec<String> {
        let mut n: Vec<String> = v.iter().map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
        n.sort();
        n
    }

    fn find(ix: &Index, q: &str) -> Vec<String> {
        names(&search(ix, &parse_query(q).unwrap()))
    }

    fn sample(dir: &Path) -> Def {
        let d = dir.join("docs");
        write(&d.join("alps.txt"), "The mountain bike tour crosses the Alps.\nA long climb, then a café at the top.");
        write(&d.join("city.docx"), "A bike in the city: no mountain anywhere, only the tram and the river.");
        write(&d.join("hills.rtf"), "Walking in the hills. The mountain hut is closed; tin, ten and ton are words.");
        write(&d.join("sub/Élève.txt"), "L'élève écrit une lettre à Zoë. Straße und Fluß.");
        write(&d.join("sub/notes.md"), "Mountainous country. Bike later, mountain first.");
        std::fs::write(d.join("picture.png"), b"\x89PNG mountain bike").unwrap();
        Def { name: "Trips".into(), paths: vec![d.display().to_string()], subdirs: true, exclude: DEFAULT_EXCLUDE.into(), ..Def::default() }
    }

    #[test]
    fn words_are_folded() {
        assert_eq!(tokenize("Élève, ÇA va? Straße/Fluß — naïve Zoë's 2nd"), ["eleve", "ca", "va", "strasse", "fluss", "naive", "zoe", "s", "2nd"]);
        // a combining accent and a soft hyphen do not split a word
        assert_eq!(tokenize("cafe\u{301} co\u{ad}operate"), ["cafe", "cooperate"]);
        assert_eq!(tokenize("日本 tea"), ["日", "本", "tea"]);
        assert_eq!(tokenize("  ...  "), Vec::<String>::new());
    }

    #[test]
    fn queries_parse() {
        let w = |s: &str| Q::Phrase(vec![s.to_string()]);
        assert_eq!(parse_query("Mountain bike").unwrap(), Q::And(vec![w("mountain"), w("bike")]));
        assert_eq!(parse_query("mountain & bike | hill").unwrap(), Q::Or(vec![Q::And(vec![w("mountain"), w("bike")]), w("hill")]));
        assert_eq!(parse_query("mountain ! bike").unwrap(), Q::And(vec![w("mountain"), Q::Not(Box::new(w("bike")))]));
        assert_eq!(parse_query("mountain -bike").unwrap(), parse_query("mountain !bike").unwrap());
        assert_eq!(parse_query("\"Mountain Bike\"").unwrap(), Q::Phrase(vec!["mountain".into(), "bike".into()]));
        assert_eq!(parse_query("well-known").unwrap(), Q::Phrase(vec!["well".into(), "known".into()]));
        assert_eq!(parse_query("(a | b) c").unwrap(), Q::And(vec![Q::Or(vec![w("a"), w("b")]), w("c")]));
        assert_eq!(parse_query("a .. b").unwrap(), Q::Then(Box::new(w("a")), Box::new(w("b"))));
        assert_eq!(parse_query("Élan*").unwrap(), w("elan*"));
        assert!(parse_query("").is_err());
        assert!(parse_query("a &").is_err());
        assert!(parse_query("(a").is_err());
        assert!(parse_query("\"a").is_err());
    }

    #[test]
    fn index_over_several_formats_and_every_operator() {
        let dir = scratch("build");
        let def = store_def(sample(&dir));
        let st = Job::new(def.clone(), true).run();
        assert_eq!((st.files, st.read, st.skipped, st.error.clone()), (5, 5, 0, None), "{st:?}");
        let ix = Index::load(&index_path(&def)).unwrap();
        // the picture is left out by the definition
        assert!(!ix.files.iter().any(|f| f.path.ends_with("picture.png")));
        // AND: a space or &
        assert_eq!(find(&ix, "mountain bike"), ["alps.txt", "city.docx", "notes.md"]);
        assert_eq!(find(&ix, "mountain & bike"), ["alps.txt", "city.docx", "notes.md"]);
        // OR
        assert_eq!(find(&ix, "tram | hut"), ["city.docx", "hills.rtf"]);
        // NOT, both ways of writing it
        assert_eq!(find(&ix, "mountain ! bike"), ["hills.rtf"]);
        assert_eq!(find(&ix, "mountain -bike"), ["hills.rtf"]);
        // a phrase
        assert_eq!(find(&ix, "\"mountain bike\""), ["alps.txt"]);
        assert_eq!(find(&ix, "\"bike mountain\""), Vec::<String>::new());
        // followed by
        assert_eq!(find(&ix, "bike .. mountain"), ["city.docx", "notes.md"]);
        // groups
        assert_eq!(find(&ix, "(tram | hut) mountain"), ["city.docx", "hills.rtf"]);
        assert_eq!(find(&ix, "(tram | hut) !city"), ["hills.rtf"]);
        // wildcards
        assert_eq!(find(&ix, "mountain*"), ["alps.txt", "city.docx", "hills.rtf", "notes.md"]);
        assert_eq!(find(&ix, "mountain?*"), ["notes.md"]);
        assert_eq!(find(&ix, "t?n"), ["hills.rtf"]);
        assert_eq!(find(&ix, "*ous"), ["notes.md"]);
        // upper and lower case, accents
        assert_eq!(find(&ix, "MOUNTAIN ALPS"), ["alps.txt"]);
        assert_eq!(find(&ix, "cafe"), ["alps.txt"]);
        assert_eq!(find(&ix, "café"), ["alps.txt"]);
        assert_eq!(find(&ix, "eleve strasse"), ["Élève.txt"]);
        assert_eq!(find(&ix, "ZOË"), ["Élève.txt"]);
        // the file name counts as well
        assert_eq!(find(&ix, "hills"), ["hills.rtf"]);
        assert_eq!(find(&ix, "docx"), ["city.docx"]);
        assert_eq!(find(&ix, "nothinglikethis"), Vec::<String>::new());
        // the best match first, with its hits
        let r = search(&ix, &parse_query("mountain").unwrap());
        assert_eq!(r[0].path.file_name().unwrap(), "notes.md");
        assert!(r.iter().all(|f| f.hits == 1));
        // the definition remembers what was counted
        let d = load_defs().0.into_iter().find(|d| d.name == "Trips").unwrap();
        assert_eq!(d.files, 5);
        assert!(d.words > 20 && d.built > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_reads_only_what_changed() {
        let dir = scratch("update");
        let def = store_def(sample(&dir));
        Job::new(def.clone(), true).run();
        let def = load_defs().0.remove(0);
        // nothing changed: nothing is read
        let st = Job::new(def.clone(), false).run();
        assert_eq!((st.files, st.read, st.removed), (5, 0, 0), "{st:?}");
        // one file changed (another size), one deleted, one new
        let d = dir.join("docs");
        write(&d.join("city.docx"), &"The harbour and the lighthouse, seen from the ferry in the evening. ".repeat(40));
        std::fs::remove_file(d.join("hills.rtf")).unwrap();
        write(&d.join("sub/new.txt"), "A new page about the lighthouse.");
        let before = std::fs::read(d.join("alps.txt")).unwrap();
        let st = Job::new(def.clone(), false).run();
        assert_eq!((st.files, st.read, st.removed, st.skipped), (5, 2, 1, 0), "{st:?}");
        let ix = Index::load(&index_path(&def)).unwrap();
        assert_eq!(find(&ix, "lighthouse"), ["city.docx", "new.txt"]);
        assert_eq!(find(&ix, "tram"), Vec::<String>::new());
        assert_eq!(find(&ix, "hut | hills"), Vec::<String>::new());
        assert_eq!(find(&ix, "\"mountain bike\""), ["alps.txt"]);
        assert_eq!(find(&ix, "eleve"), ["Élève.txt"]);
        // the documents themselves are never written
        assert_eq!(std::fs::read(d.join("alps.txt")).unwrap(), before);
        // without subdirectories the files below leave the index
        let def = store_def(Def { subdirs: false, ..load_defs().0.remove(0) });
        let st = Job::new(def.clone(), false).run();
        assert_eq!((st.files, st.read, st.removed), (2, 0, 3), "{st:?}");
        // a folder that is not there: an error, and the index stays
        let gone = store_def(Def { paths: vec![dir.join("nowhere").display().to_string()], ..def.clone() });
        let st = Job::new(gone.clone(), false).run();
        assert!(st.error.is_some());
        assert_eq!(Index::load(&index_path(&gone)).unwrap().files.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_index_and_a_stopped_generation() {
        let dir = scratch("damaged");
        let def = store_def(sample(&dir));
        let p = index_path(&def);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"BSW51QF\x01\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff").unwrap();
        assert!(Index::load(&p).is_err());
        // an update over a damaged index starts again from nothing
        let st = Job::new(def.clone(), false).run();
        assert_eq!((st.files, st.read), (5, 5));
        // Cancel keeps what was read; the next update does the rest
        let mut job = Job::new(def.clone(), true);
        while job.phase == Phase::Scan {
            job.scan_one();
        }
        job.cancel = true;
        let st = job.run();
        assert!(st.cancelled && st.files < 5, "{st:?}");
        let st2 = Job::new(def.clone(), false).run();
        assert_eq!((st2.files, st2.read), (5, 5 - st.files));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn definitions_and_quicklist_are_kept() {
        let dir = scratch("lists");
        assert!(load_quicklist().is_empty());
        set_quick("Letters", r"C:\Docs\Letters\*.docx");
        set_quick("archive", r"\\server\share\old");
        set_quick("Budget", r"C:\Docs\budget 2026.docx");
        assert_eq!(load_quicklist().iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["archive", "Budget", "Letters"]);
        // the same description again changes the entry
        set_quick("letters", r"D:\Letters");
        assert_eq!(load_quicklist()[2], ("letters".to_string(), r"D:\Letters".to_string()));
        delete_quick("archive");
        assert_eq!(load_quicklist().len(), 2);
        assert!(dir.join("cfg/quicklist.txt").is_file());

        let a = store_def(Def { name: "My Letters".into(), paths: vec![r"C:\Docs\*.docx".into(), r"D:\Old".into()], subdirs: true, exclude: "*.tmp".into(), ..Def::default() });
        let b = store_def(Def { name: "My/Letters".into(), paths: vec!["x".into()], ..Def::default() });
        assert_eq!((a.file.as_str(), b.file.as_str()), ("my_letters", "my_letters2"));
        let (defs, last) = load_defs();
        assert_eq!(defs, [a.clone(), b.clone()]);
        assert_eq!(last, "My/Letters");
        // renaming keeps the index file
        let a2 = store_def(Def { name: "Post".into(), ..a.clone() });
        assert_eq!(a2.file, "my_letters");
        assert_eq!(load_defs().0.len(), 2);
        delete_def("Post");
        assert_eq!(load_defs().0, [b]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
            crate::pump(wp);
        }
    }

    fn func(wp: &mut Wp, f: Func) {
        wp.input(Input::Func(f));
        crate::pump(wp);
    }

    #[test]
    fn from_list_files_to_the_found_files() {
        let dir = scratch("ui");
        let def = sample(&dir);
        let docs = dir.join("docs");
        let mut wp = Wp::new(80, 25);
        wp.cwd = docs.clone();
        // F5, then F4 at the Dir prompt: QuickFinder; no index yet
        func(&mut wp, Func::List);
        func(&mut wp, Func::Indent);
        assert!(screen(&wp).contains("QuickFinder: Indexes"), "{}", screen(&wp));
        // 2 Create: name, folders (suggested), subdirectories; it is generated at once
        keys(&mut wp, "2Trips");
        func(&mut wp, Func::Enter);
        func(&mut wp, Func::Enter);
        keys(&mut wp, "y");
        let s = screen(&wp);
        assert!(s.contains("Index Trips: 5 files") && s.contains("5 read"), "{s}");
        assert_eq!(load_defs().0[0].paths, [format!("{}", Path::new(&def.paths[0]).join("*.*").display())]);
        // 1 Search
        keys(&mut wp, "1mountain bike");
        func(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.contains("QuickFinder Trips: mountain bike") && s.contains("Files:    3"), "{s}");
        assert!(s.contains("alps.txt") && s.contains("city.docx") && s.contains("notes.md") && !s.contains("hills.rtf"), "{s}");
        assert!(s.contains("5 Sort by Name"), "{s}");
        // 5 sorts by name; Look works on a found file
        keys(&mut wp, "5");
        let s = screen(&wp);
        assert!(s.find("alps.txt") < s.find("city.docx") && s.find("city.docx") < s.find("notes.md"), "{s}");
        func(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("The mountain bike tour"), "{}", screen(&wp));
        func(&mut wp, Func::Cancel);
        // Retrieve brings the found file to the screen
        keys(&mut wp, "1");
        assert!(!wp.has_screens());
        assert!(wp.ed_ref().doc.plain_text(0, 30).starts_with("The mountain bike tour"));
        // from the list: K is QuickFinder; nothing found stays on the index list
        func(&mut wp, Func::List);
        func(&mut wp, Func::Enter);
        keys(&mut wp, "k1zebra");
        func(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("* Not found *"), "{}", screen(&wp));
        // Cancel goes back to the list of files
        func(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("Name Search; QuickList; QuickFinder"), "{}", screen(&wp));
        // Q: QuickList; 2 Create with the folder on screen suggested
        keys(&mut wp, "q2Trip notes");
        func(&mut wp, Func::Enter);
        func(&mut wp, Func::Enter);
        assert_eq!(load_quicklist(), [("Trip notes".to_string(), format!("{}", docs.join("*.*").display()))]);
        set_quick("Sub", &format!("{}", docs.join("sub").join("*.md").display()));
        func(&mut wp, Func::Cancel);
        func(&mut wp, Func::Cancel);
        assert!(!wp.has_screens());
        // F5, F6: the QuickList; Enter lists the entry
        func(&mut wp, Func::List);
        func(&mut wp, Func::Bold);
        let s = screen(&wp);
        assert!(s.contains("QuickList") && s.contains("Trip notes") && s.contains("Sub"), "{s}");
        func(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.contains("notes.md") && s.contains("Files:    1"), "{s}");
        func(&mut wp, Func::Cancel);
        // the same screens as boxes
        crate::dlg::set(true);
        func(&mut wp, Func::List);
        func(&mut wp, Func::Indent);
        assert!(screen(&wp).contains("QuickFinder Search"), "{}", screen(&wp));
        func(&mut wp, Func::Indent);
        let s = screen(&wp);
        assert!(s.contains("╔") && s.contains("QuickFinder File Indexer") && s.contains("Trips") && s.contains("1. Create Index Definition...") && !s.contains("Find Files"), "{s}");
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Measures (cargo test --release speed_of -- --ignored --nocapture):
    /// 3000 documents of 400 words each.
    #[test]
    #[ignore]
    fn speed_of_a_large_index() {
        let dir = scratch("speed");
        let d = dir.join("docs");
        let mut x: u64 = 88172645463325252;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let vocab: Vec<String> = (0..5000).map(|k| (0..4 + k % 7).map(|_| (b'a' + (next() % 26) as u8) as char).collect()).collect();
        let t = Instant::now();
        for f in 0..3000 {
            let mut text = String::new();
            for w in 0..400 {
                // a few words often, most seldom
                let r = next();
                let k = ((r % 5000) * ((r >> 32) % 1000) / 1000) as usize;
                text.push_str(&vocab[k]);
                text.push_str(if w % 12 == 11 { ". " } else { " " });
                if w % 60 == 59 {
                    text.push('\n');
                }
            }
            std::fs::write(d.join(format!("doc{f:04}.txt")), text).unwrap();
        }
        eprintln!("wrote 3000 files in {:.2?}", t.elapsed());
        let def = store_def(Def { name: "Speed".into(), paths: vec![d.display().to_string()], exclude: DEFAULT_EXCLUDE.into(), ..Def::default() });
        let t = Instant::now();
        let st = Job::new(def.clone(), true).run();
        eprintln!("generated (Sentence level): {} files, {} words, {:.2?}, index {} KB", st.files, st.words, t.elapsed(), std::fs::metadata(index_path(&def)).unwrap().len() / 1024);
        let t = Instant::now();
        let ix = Index::load(&index_path(&def)).unwrap();
        eprintln!("index loaded in {:.2?}", t.elapsed());
        let (a, b, c) = (&vocab[3], &vocab[40], &vocab[700]);
        for q in [a.clone(), c.clone(), format!("{a} {b}"), format!("\"{a} {b}\""), format!("{}*", &b[..2]), format!("/Sentence {a} {b}"), format!("/Paragraph {a} {c}"), format!("{a} ! {b}"), format!("/5 {a} {b}"), format!("({a} | {c}) .. {b}")] {
            let t = Instant::now();
            let r = search(&ix, &parse_query(&q).unwrap());
            eprintln!("search {q:<30} {:>5} files in {:.2?}", r.len(), t.elapsed());
        }
        let t = Instant::now();
        let r = search_def(&load_defs().0[0], &parse_query(&format!("/Sentence {a} {b}")).unwrap()).unwrap();
        eprintln!("load + search as the box does it: {} files in {:.2?}", r.len(), t.elapsed());
        let t = Instant::now();
        let st = Job::new(load_defs().0.remove(0), false).run();
        eprintln!("update, nothing changed: {} read in {:.2?}", st.read, t.elapsed());
        for f in 0..10 {
            std::fs::write(d.join(format!("doc{f:04}.txt")), format!("changed text {f}")).unwrap();
        }
        let t = Instant::now();
        let st = Job::new(load_defs().0.remove(0), false).run();
        eprintln!("update, 10 changed: {} read in {:.2?}", st.read, t.elapsed());
        assert_eq!(st.read, 10);
        // Line level: every document laid out
        let def = store_def(Def { level: Level::Line, ..load_defs().0.remove(0) });
        let t = Instant::now();
        let st = Job::new(def.clone(), false).run();
        eprintln!("generated (Line level, laid out): {} files in {:.2?} ({:?})", st.files, t.elapsed(), st.anew);
        let ix = Index::load(&index_path(&def)).unwrap();
        let t = Instant::now();
        let r = search(&ix, &parse_query(&format!("/Line {a} {b}")).unwrap());
        eprintln!("search /Line {a} {b}: {} files in {:.2?}", r.len(), t.elapsed());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A new Personal path: an index file whose name is taken there goes
    /// under another name (the definition follows it), the file that was
    /// there stays; the Personal and the Shared path cannot be one folder.
    #[test]
    fn a_new_personal_path_keeps_foreign_files_and_differs_from_shared() {
        let dir = scratch("personal");
        let defs = vec![Def { name: "Trips".into(), file: "trips".into(), ..Def::default() }, Def { name: "Work".into(), file: "work".into(), ..Def::default() }];
        save_defs_of(false, &defs, "").unwrap();
        std::fs::create_dir_all(personal_dir()).unwrap();
        std::fs::write(personal_dir().join("trips.qfx"), "mine").unwrap();
        std::fs::write(personal_dir().join("work.qfx"), "work").unwrap();
        let newp = dir.join("newp");
        std::fs::create_dir_all(&newp).unwrap();
        std::fs::write(newp.join("trips.qfx"), "foreign").unwrap();
        let m = set_personal(Some(newp.clone())).unwrap();
        assert_eq!((m.moved, m.renamed.clone(), m.failed.len()), (2, vec![("trips".to_string(), "trips2".to_string())], 0));
        assert_eq!(std::fs::read_to_string(newp.join("trips.qfx")).unwrap(), "foreign");
        let trips = load_defs_of(false).0.into_iter().find(|d| d.name == "Trips").unwrap();
        assert_eq!(std::fs::read_to_string(index_path(&trips)).unwrap(), "mine");
        let msg = m.message(&newp);
        assert!(msg.starts_with("2 index files moved to") && msg.contains("trips.qfx was there already") && msg.contains("trips2.qfx"), "{msg}");
        // what could not be moved is said, with why
        let bad = Moved { moved: 1, renamed: vec![], failed: vec![("work".into(), "access denied".into())] };
        let msg = bad.message(&newp);
        assert!(msg.starts_with("ERROR: 1 index files could not be moved (work.qfx: access denied)") && msg.contains("1 index files moved"), "{msg}");
        // the Shared path may not be the Personal one, nor the other way round
        assert!(set_shared(Some(newp.clone())).is_err());
        assert_eq!(shared_dir(), None);
        let shared = dir.join("shared");
        std::fs::create_dir_all(&shared).unwrap();
        set_shared(Some(shared.clone())).unwrap();
        let e = set_personal(Some(shared.clone())).unwrap_err();
        assert!(e.contains("Shared path"), "{e}");
        assert_eq!(personal_dir(), newp);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 5.1 interface, 2 Create after the Shared list was chosen in the 6.2
    /// one: the new index goes into the list shown (Shared), and shows.
    #[test]
    fn create_in_51_goes_into_the_list_shown() {
        let dir = scratch("create51");
        let mut wp = Wp::new(80, 25);
        wp.cwd = dir.join("docs");
        set_list(true);
        // no Shared path: said, nothing made
        wp.push(indexer(None, dir.join("docs")));
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("There is no Shared path yet"), "{}", screen(&wp));
        assert!(load_defs_of(false).0.is_empty());
        func(&mut wp, Func::Cancel);
        let shared = dir.join("shared");
        std::fs::create_dir_all(&shared).unwrap();
        set_shared(Some(shared.clone())).unwrap();
        wp.push(indexer(None, dir.join("docs")));
        keys(&mut wp, "2Common");
        func(&mut wp, Func::Enter);
        func(&mut wp, Func::Enter);
        keys(&mut wp, "y");
        assert!(load_defs_of(false).0.is_empty());
        assert_eq!(load_defs_of(true).0.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Common"]);
        assert!(shared.join("common.qfx").is_file());
        assert!(screen(&wp).contains("Common"), "{}", screen(&wp));
        // the same name again: refused, as in the list shown
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        wp.push(indexer(None, dir.join("docs")));
        keys(&mut wp, "2Common");
        func(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("exists already"), "{}", screen(&wp));
        set_list(false);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
