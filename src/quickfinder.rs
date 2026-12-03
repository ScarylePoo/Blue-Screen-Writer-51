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
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

/// Files larger than this are not read.
const MAX_FILE: u64 = 64 << 20;
/// A file that takes longer than this to read is left out.
const FILE_TIMEOUT: Duration = Duration::from_secs(20);
/// Words of one file that are indexed, and the letters kept of one word.
const MAX_TOKENS: u32 = 2_000_000;
const MAX_WORD: usize = 40;
/// Positions of words in a file name start here (so that a file name is
/// searched like a second small text).
const NAME_BASE: u32 = 1 << 30;
const MAGIC: &[u8; 8] = b"BSW51QF\x01";
pub const DEFAULT_EXCLUDE: &str = "*.exe;*.com;*.dll;*.sys;*.bin;*.zip;*.7z;*.rar;*.iso;*.jpg;*.jpeg;*.png;*.gif;*.bmp;*.tif;*.tiff;*.ico;*.wpg;*.mp3;*.mp4;*.wav;*.avi;*.mov;*.ttf;*.otf;*.tmp;*.lnk;*.bk!";

// ------------------------------------------------------------ the words

/// One letter in lower case and without its accent ("É" → "e", "ß" → "ss").
pub fn fold(c: char, out: &mut String) {
    if c.is_ascii() {
        out.push(c.to_ascii_lowercase());
        return;
    }
    for l in c.to_lowercase() {
        let plain = match l {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'ǎ' => "a",
            'æ' => "ae",
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
            'ď' | 'đ' | 'ð' => "d",
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
            'ĥ' | 'ħ' => "h",
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
            'ĵ' => "j",
            'ķ' => "k",
            'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
            'ñ' | 'ń' | 'ņ' | 'ň' => "n",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
            'œ' => "oe",
            'ŕ' | 'ŗ' | 'ř' => "r",
            'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
            'ß' => "ss",
            'ţ' | 'ť' | 'ŧ' | 'ț' => "t",
            'þ' => "th",
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
            'ŵ' => "w",
            'ý' | 'ÿ' | 'ŷ' => "y",
            'ź' | 'ż' | 'ž' => "z",
            other => {
                out.push(other);
                continue;
            }
        };
        out.push_str(plain);
    }
}

/// Chinese, Japanese and Korean text has no spaces: every sign is a word.
fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0x20000..=0x2FFFF)
}

/// Combining accents and soft hyphens neither end a word nor belong to it.
fn is_joiner(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{ad}' | '\u{200b}'..='\u{200d}')
}

/// Call `f` with every word of a text, folded.  `keep` names characters
/// that count as letters besides the real ones (the wildcards of a search).
fn each_word_with(text: &str, keep: &str, mut f: impl FnMut(&str)) {
    let (mut w, mut n) = (String::new(), 0);
    for c in text.chars() {
        if is_joiner(c) {
            continue;
        }
        if is_cjk(c) {
            if !w.is_empty() {
                f(&w);
                w.clear();
                n = 0;
            }
            f(c.encode_utf8(&mut [0; 4]));
        } else if c.is_alphanumeric() || keep.contains(c) {
            if n < MAX_WORD {
                fold(c, &mut w);
                n += 1;
            }
        } else if !w.is_empty() {
            f(&w);
            w.clear();
            n = 0;
        }
    }
    if !w.is_empty() {
        f(&w);
    }
}

/// The words of a text in order: lower case, no accents, split at
/// everything that is not a letter or a digit.
pub fn tokenize(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    each_word_with(text, "", |w| v.push(w.to_string()));
    v
}

type Words = HashMap<String, Vec<u32>>;

/// Every word of a text with the places it stands at.
fn word_places(text: &str) -> (Words, u32) {
    let (mut m, mut n) = (Words::new(), 0u32);
    each_word_with(text, "", |w| {
        if n < MAX_TOKENS {
            match m.get_mut(w) {
                Some(v) => v.push(n),
                None => {
                    m.insert(w.to_string(), vec![n]);
                }
            }
            n += 1;
        }
    });
    (m, n)
}

/// Read one document through the normal loader (any supported format).
fn read_words(p: &Path) -> Option<(Words, u32)> {
    let d = crate::fileio::load(p).ok()?;
    Some(word_places(&whole_text(&d)))
}

/// The text of a document and, behind it, the fields of its summary.
pub(crate) fn whole_text(d: &crate::doc::Document) -> String {
    let mut t = d.plain_text(0, d.len());
    for k in 0..8 {
        let f = crate::summary62::field(&d.summary, k).trim();
        if !f.is_empty() {
            t.push('\n');
            t.push_str(f);
        }
    }
    t
}

/// One text as an index of its own (a search without an index goes file by file).
pub(crate) fn index_of(mut rec: FileRec, text: &str) -> Index {
    let (words, n) = word_places(text);
    rec.tokens = n;
    rec.ok = true;
    let mut ix = Index::default();
    ix.add(rec, words);
    ix
}

// ------------------------------------------------------------ the index

fn put(v: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        v.push(n as u8 | 0x80);
        n >>= 7;
    }
    v.push(n as u8);
}

fn get(b: &[u8], at: &mut usize) -> Option<u64> {
    let (mut n, mut sh) = (0u64, 0);
    loop {
        let c = *b.get(*at)?;
        *at += 1;
        n |= u64::from(c & 0x7f) << sh;
        if c < 0x80 {
            return Some(n);
        }
        sh += 7;
        if sh > 63 {
            return None;
        }
    }
}

fn put_str(v: &mut Vec<u8>, s: &str) {
    put(v, s.len() as u64);
    v.extend_from_slice(s.as_bytes());
}

fn get_str(b: &[u8], at: &mut usize) -> Option<String> {
    let n = get(b, at)? as usize;
    let s = b.get(*at..at.checked_add(n)?)?;
    *at += n;
    String::from_utf8(s.to_vec()).ok()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileRec {
    pub path: PathBuf,
    pub size: u64,
    /// Seconds since 1970.
    pub mtime: u64,
    /// Words in the file.
    pub tokens: u32,
    /// False: the file could not be read (remembered, so that an update
    /// does not try it again until it changes).
    pub ok: bool,
}

/// The files of an index and, for every word, a packed list of
/// (file number, how often, the places as differences).
#[derive(Default)]
pub struct Index {
    pub files: Vec<FileRec>,
    pub words: BTreeMap<String, Vec<u8>>,
}

fn unpack(b: &[u8]) -> Vec<(u32, Vec<u32>)> {
    let (mut out, mut at) = (Vec::new(), 0);
    while at < b.len() {
        let (Some(f), Some(n)) = (get(b, &mut at), get(b, &mut at)) else { break };
        let (mut pos, mut p) = (Vec::with_capacity(n.min(1 << 16) as usize), 0u32);
        for _ in 0..n {
            let Some(d) = get(b, &mut at) else { break };
            p = p.wrapping_add(d as u32);
            pos.push(p);
        }
        out.push((f as u32, pos));
    }
    out
}

fn pack(v: &mut Vec<u8>, file: u32, pos: &[u32]) {
    put(v, u64::from(file));
    put(v, pos.len() as u64);
    let mut last = 0;
    for &p in pos {
        put(v, u64::from(p - last));
        last = p;
    }
}

impl Index {
    fn add(&mut self, rec: FileRec, words: Words) {
        let id = self.files.len() as u32;
        self.files.push(rec);
        for (w, pos) in words {
            pack(self.words.entry(w).or_default(), id, &pos);
        }
    }

    /// Drop the files not marked in `keep`; the others are renumbered.
    fn retain(&mut self, keep: &[bool]) {
        if keep.iter().all(|k| *k) {
            return;
        }
        let mut new_id = vec![u32::MAX; self.files.len()];
        let mut n = 0;
        for (k, id) in new_id.iter_mut().enumerate() {
            if keep[k] {
                *id = n;
                n += 1;
            }
        }
        let mut k = 0;
        self.files.retain(|_| {
            k += 1;
            keep[k - 1]
        });
        for list in self.words.values_mut() {
            let mut v = Vec::new();
            for (f, pos) in unpack(list) {
                if let Some(&id) = new_id.get(f as usize).filter(|id| **id != u32::MAX) {
                    pack(&mut v, id, &pos);
                }
            }
            *list = v;
        }
        self.words.retain(|_, l| !l.is_empty());
    }

    pub fn save(&self, p: &Path) -> std::io::Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = p.with_extension("qfx.tmp");
        {
            let mut w = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
            let mut b = MAGIC.to_vec();
            put(&mut b, self.files.len() as u64);
            for f in &self.files {
                put_str(&mut b, &f.path.to_string_lossy());
                put(&mut b, f.size);
                put(&mut b, f.mtime);
                put(&mut b, u64::from(f.tokens));
                b.push(u8::from(f.ok));
            }
            put(&mut b, self.words.len() as u64);
            w.write_all(&b)?;
            for (word, list) in &self.words {
                b.clear();
                put_str(&mut b, word);
                put(&mut b, list.len() as u64);
                w.write_all(&b)?;
                w.write_all(list)?;
            }
            w.flush()?;
        }
        let _ = std::fs::remove_file(p);
        std::fs::rename(&tmp, p)
    }

    pub fn load(p: &Path) -> std::io::Result<Index> {
        let b = std::fs::read(p)?;
        Self::parse(&b).ok_or_else(|| std::io::Error::other("damaged index file"))
    }

    fn parse(b: &[u8]) -> Option<Index> {
        if !b.starts_with(MAGIC) {
            return None;
        }
        let mut at = MAGIC.len();
        let mut ix = Index::default();
        for _ in 0..get(b, &mut at)? {
            let path = PathBuf::from(get_str(b, &mut at)?);
            let (size, mtime, tokens) = (get(b, &mut at)?, get(b, &mut at)?, get(b, &mut at)? as u32);
            let ok = *b.get(at)? != 0;
            at += 1;
            ix.files.push(FileRec { path, size, mtime, tokens, ok });
        }
        for _ in 0..get(b, &mut at)? {
            let w = get_str(b, &mut at)?;
            let n = get(b, &mut at)? as usize;
            let list = b.get(at..at.checked_add(n)?)?.to_vec();
            at += n;
            ix.words.insert(w, list);
        }
        Some(ix)
    }
}

// --------------------------------------------------------- definitions

/// An index definition, with what the last generation counted.
#[derive(Clone, Debug, Default, PartialEq)]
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

pub(crate) fn root() -> PathBuf {
    #[cfg(test)]
    if let Some(p) = TEST_ROOT.with(|r| r.borrow().clone()) {
        return p;
    }
    crate::settings::config_dir()
}

fn defs_file() -> PathBuf {
    root().join("quickfinder.txt")
}

pub fn index_path(d: &Def) -> PathBuf {
    root().join("quickfinder").join(format!("{}.qfx", d.file))
}

/// The definitions and the name of the index used last.
pub fn load_defs() -> (Vec<Def>, String) {
    let (mut defs, mut last) = (Vec::<Def>::new(), String::new());
    let text = std::fs::read_to_string(defs_file()).unwrap_or_default();
    for l in text.lines().map(str::trim) {
        if let Some(n) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            defs.push(Def { name: n.to_string(), ..Def::default() });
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
            _ => {}
        }
    }
    defs.retain(|d| !d.file.is_empty());
    (defs, last)
}

pub fn save_defs(defs: &[Def], last: &str) -> std::io::Result<()> {
    let mut s = format!("last={last}\n");
    for d in defs {
        s.push_str(&format!("[{}]\nfile={}\n", d.name, d.file));
        for p in &d.paths {
            s.push_str(&format!("path={p}\n"));
        }
        s.push_str(&format!("subdirs={}\nexclude={}\nfiles={}\nwords={}\nbuilt={}\n", u8::from(d.subdirs), d.exclude, d.files, d.words, d.built));
    }
    std::fs::create_dir_all(root())?;
    std::fs::write(defs_file(), s)
}

/// A name as typed, made fit for a section heading.
fn clean_name(s: &str) -> String {
    s.trim().chars().filter(|c| !matches!(c, '[' | ']' | '\n' | '\r')).collect()
}

/// "a; b" → the single entries.
fn split_list(s: &str) -> Vec<String> {
    s.split(';').map(|p| p.trim().trim_matches('"').to_string()).filter(|p| !p.is_empty()).collect()
}

/// Add or replace a definition (by name, upper and lower case alike).
/// A new one gets an index file name of its own.
pub fn store_def(mut d: Def) -> Def {
    let (mut defs, _) = load_defs();
    if d.file.is_empty() {
        let base: String = d.name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).take(24).collect();
        let base = if base.is_empty() { "index".to_string() } else { base };
        d.file = base.clone();
        let mut n = 1;
        while defs.iter().any(|o| o.file == d.file) {
            n += 1;
            d.file = format!("{base}{n}");
        }
    }
    match defs.iter_mut().find(|o| o.file == d.file) {
        Some(o) => *o = d.clone(),
        None => defs.push(d.clone()),
    }
    defs.sort_by_key(|d| d.name.to_lowercase());
    let _ = save_defs(&defs, &d.name);
    d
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
    tx: Sender<(usize, PathBuf)>,
    rx: Receiver<(usize, Option<(Words, u32)>)>,
}

fn spawn_worker() -> Option<Worker> {
    let (tx, job_rx) = channel::<(usize, PathBuf)>();
    let (res_tx, rx) = channel();
    std::thread::Builder::new()
        .name("quickfinder".into())
        .stack_size(32 << 20)
        .spawn(move || {
            for (k, p) in job_rx {
                let r = std::panic::catch_unwind(|| read_words(&p)).ok().flatten();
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
    pub cancelled: bool,
    pub error: Option<String>,
    pub secs: f32,
}

/// Generating or updating one index, a piece at a time.
pub struct Job {
    pub def: Def,
    index: Index,
    /// Folders still to look into: (folder, pattern, depth, is a root).
    dirs: Vec<(PathBuf, String, u32, bool)>,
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
        let index = if regenerate { Index::default() } else { Index::load(&index_path(&def)).unwrap_or_default() };
        let mut dirs = Vec::new();
        for p in def.paths.iter().rev() {
            let (dir, pat) = split_pattern(&normalize(Path::new(p)));
            dirs.push((dir, pat, 0, true));
        }
        Job { def, index, dirs, seen: HashSet::new(), found: vec![], todo: vec![], next: 0, sent: None, worker: None, phase: Phase::Scan, started: Instant::now(), cancel: false, stats: Stats::default(), told: false }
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
        let Some((dir, pat, depth, is_root)) = self.dirs.pop() else {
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
                if self.def.subdirs && depth < 40 {
                    subs.push(de.path());
                }
            } else if wild_match(&pat, &name) && !self.excluded(&name) && self.seen.insert(de.path()) {
                let mtime = md.modified().ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                self.found.push(FileRec { path: de.path(), size: md.len(), mtime, tokens: 0, ok: true });
            }
        }
        subs.sort();
        for s in subs.into_iter().rev() {
            self.dirs.push((s, pat.clone(), depth + 1, false));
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

    fn take(&mut self, words: Option<(Words, u32)>) {
        let mut rec = self.todo[self.next].clone();
        match words {
            Some((w, n)) => {
                rec.tokens = n;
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
                if self.worker.is_none() {
                    self.worker = spawn_worker();
                }
                let sent = self.worker.as_ref().is_some_and(|w| w.tx.send((self.next, rec.path.clone())).is_ok());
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
    m.push_str(&format!(" ({:.1} s)", s.secs));
    if s.cancelled {
        m.push_str(" -- stopped");
    }
    m
}

thread_local! {
    /// The index being generated (one at a time, on the UI thread).
    static JOB: RefCell<Option<Job>> = const { RefCell::new(None) };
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

/// The status line while an index is generated; Cancel stops it.
struct Progress {
    back: Option<Box<dyn Screen>>,
    ctx: PathBuf,
}

pub(crate) fn start_job(def: Def, regenerate: bool, back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    JOB.with(|j| *j.borrow_mut() = Some(Job::new(def, regenerate)));
    Box::new(Progress { back, ctx })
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
                _ => Some(j.take().map(|job| report(&job.def.name, &job.stats)).unwrap_or_default()),
            }
        });
        match done {
            Some(msg) => {
                let mut p = Pick::new(Kind::Finder, self.back.take(), self.ctx.clone());
                p.msg = msg;
                Outcome::Replace(Box::new(p))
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

// ------------------------------------------------------------ searching

/// A search: words and phrases joined by the operators.
#[derive(Clone, Debug, PartialEq)]
pub enum Q {
    /// One word, or several that must follow each other; `*` and `?`
    /// stand for any letters / one letter.
    Phrase(Vec<String>),
    And(Vec<Q>),
    Or(Vec<Q>),
    Not(Box<Q>),
    /// The first somewhere before the second.
    Then(Box<Q>, Box<Q>),
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Phrase(Vec<String>),
    And,
    Or,
    Not,
    Then,
    Open,
    Close,
}

fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let c: Vec<char> = s.chars().collect();
    let (mut out, mut k) = (Vec::new(), 0);
    let words = |t: &str| {
        let mut v = Vec::new();
        each_word_with(t, "*?", |w| v.push(w.to_string()));
        v
    };
    while k < c.len() {
        let at_start = k == 0 || c[k - 1].is_whitespace() || c[k - 1] == '(';
        match c[k] {
            ch if ch.is_whitespace() => k += 1,
            '&' => {
                out.push(Tok::And);
                k += 1;
            }
            '|' => {
                out.push(Tok::Or);
                k += 1;
            }
            '!' => {
                out.push(Tok::Not);
                k += 1;
            }
            '-' if at_start => {
                out.push(Tok::Not);
                k += 1;
            }
            '(' => {
                out.push(Tok::Open);
                k += 1;
            }
            ')' => {
                out.push(Tok::Close);
                k += 1;
            }
            '.' if c.get(k + 1) == Some(&'.') => {
                out.push(Tok::Then);
                k += 2;
            }
            '"' | '\u{201c}' | '\u{201d}' => {
                let end = (k + 1..c.len()).find(|&e| matches!(c[e], '"' | '\u{201c}' | '\u{201d}')).ok_or("A quotation mark is missing")?;
                let w = words(&c[k + 1..end].iter().collect::<String>());
                if !w.is_empty() {
                    out.push(Tok::Phrase(w));
                }
                k = end + 1;
            }
            _ => {
                let mut end = k;
                while end < c.len() && !c[end].is_whitespace() && !matches!(c[end], '&' | '|' | '!' | '(' | ')' | '"') && !(c[end] == '.' && c.get(end + 1) == Some(&'.')) {
                    end += 1;
                }
                // "well-known" typed without quotes: the words next to each other
                let w = words(&c[k..end].iter().collect::<String>());
                if !w.is_empty() {
                    out.push(Tok::Phrase(w));
                }
                k = end.max(k + 1);
            }
        }
    }
    Ok(out)
}

struct Parser {
    t: Vec<Tok>,
    k: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.k)
    }
    fn or(&mut self) -> Result<Q, String> {
        let mut v = vec![self.and()?];
        while self.peek() == Some(&Tok::Or) {
            self.k += 1;
            v.push(self.and()?);
        }
        Ok(if v.len() == 1 { v.pop().unwrap() } else { Q::Or(v) })
    }
    fn and(&mut self) -> Result<Q, String> {
        let mut v = vec![self.not()?];
        loop {
            match self.peek() {
                Some(Tok::And) => self.k += 1,
                Some(Tok::Phrase(_) | Tok::Not | Tok::Open) => {}
                _ => break,
            }
            v.push(self.not()?);
        }
        Ok(if v.len() == 1 { v.pop().unwrap() } else { Q::And(v) })
    }
    fn not(&mut self) -> Result<Q, String> {
        if self.peek() == Some(&Tok::Not) {
            self.k += 1;
            return Ok(Q::Not(Box::new(self.not()?)));
        }
        let mut q = self.prim()?;
        while self.peek() == Some(&Tok::Then) {
            self.k += 1;
            q = Q::Then(Box::new(q), Box::new(self.prim()?));
        }
        Ok(q)
    }
    fn prim(&mut self) -> Result<Q, String> {
        self.k += 1;
        match self.t.get(self.k - 1) {
            Some(Tok::Phrase(w)) => Ok(Q::Phrase(w.clone())),
            Some(Tok::Open) => {
                let q = self.or()?;
                if self.peek() != Some(&Tok::Close) {
                    return Err("A closing parenthesis is missing".into());
                }
                self.k += 1;
                Ok(q)
            }
            Some(_) => Err("A word is missing next to an operator".into()),
            None => Err("A word is missing at the end".into()),
        }
    }
}

/// `mountain & bike`, `mountain | hill`, `mountain ! bike` (also `-bike`),
/// `"mountain bike"`, `mount*`, `t?n`, `first .. second`, `( )`.
/// A space between two words means the same as `&`.
pub fn parse_query(s: &str) -> Result<Q, String> {
    let t = lex(s)?;
    if t.is_empty() {
        return Err("Nothing to search for".into());
    }
    let mut p = Parser { t, k: 0 };
    let q = p.or()?;
    match p.peek() {
        None => Ok(q),
        Some(Tok::Close) => Err("An opening parenthesis is missing".into()),
        Some(_) => Err("A word is missing next to an operator".into()),
    }
}

/// Does a word match a pattern with `*` and `?`?  (Both folded already.)
fn word_match(pat: &[char], w: &[char]) -> bool {
    match (pat.first(), w.first()) {
        (None, None) => true,
        (Some('*'), _) => word_match(&pat[1..], w) || (!w.is_empty() && word_match(pat, &w[1..])),
        (Some('?'), Some(_)) => word_match(&pat[1..], &w[1..]),
        (Some(a), Some(b)) => a == b && word_match(&pat[1..], &w[1..]),
        _ => false,
    }
}

/// What a file scored for (part of) a search.
#[derive(Clone, Copy, Debug)]
struct Hit {
    n: u32,
    first: u32,
    last: u32,
}

type Hits = HashMap<u32, Hit>;

struct Searcher<'a> {
    ix: &'a Index,
    /// The words of every file name.
    names: Vec<Vec<String>>,
}

impl Searcher<'_> {
    /// The places of one word (or pattern) in every file.
    fn word(&self, pat: &str) -> HashMap<u32, Vec<u32>> {
        let mut out: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut take = |list: &[u8]| {
            for (f, pos) in unpack(list) {
                out.entry(f).or_default().extend(pos);
            }
        };
        if pat.contains(['*', '?']) {
            let p: Vec<char> = pat.chars().collect();
            // the letters before the first wildcard narrow the words to look at
            let lead: String = p.iter().take_while(|c| !matches!(c, '*' | '?')).collect();
            for (w, list) in self.ix.words.range(lead.clone()..) {
                if !w.starts_with(&lead) {
                    break;
                }
                if word_match(&p, &w.chars().collect::<Vec<_>>()) {
                    take(list);
                }
            }
            for (f, toks) in self.names.iter().enumerate() {
                for (k, t) in toks.iter().enumerate() {
                    if word_match(&p, &t.chars().collect::<Vec<_>>()) {
                        out.entry(f as u32).or_default().push(NAME_BASE + k as u32);
                    }
                }
            }
        } else {
            if let Some(list) = self.ix.words.get(pat) {
                take(list);
            }
            for (f, toks) in self.names.iter().enumerate() {
                for (k, t) in toks.iter().enumerate() {
                    if t == pat {
                        out.entry(f as u32).or_default().push(NAME_BASE + k as u32);
                    }
                }
            }
        }
        for v in out.values_mut() {
            v.sort_unstable();
            v.dedup();
        }
        out
    }

    fn eval(&self, q: &Q) -> Hits {
        match q {
            Q::Phrase(words) => {
                let mut lists: Vec<HashMap<u32, Vec<u32>>> = words.iter().map(|w| self.word(w)).collect();
                let first = lists.remove(0);
                let mut out = Hits::new();
                for (f, starts) in first {
                    let at: Vec<u32> = starts.into_iter().filter(|&p| lists.iter().enumerate().all(|(k, l)| l.get(&f).is_some_and(|v| v.binary_search(&(p + k as u32 + 1)).is_ok()))).collect();
                    if let (Some(&a), Some(&b)) = (at.first(), at.last()) {
                        out.insert(f, Hit { n: at.len() as u32, first: a, last: b });
                    }
                }
                out
            }
            Q::And(v) => {
                let mut it = v.iter().map(|q| self.eval(q));
                let mut out = it.next().unwrap_or_default();
                for o in it {
                    out.retain(|f, _| o.contains_key(f));
                    for (f, h) in out.iter_mut() {
                        let b = o[f];
                        *h = Hit { n: h.n + b.n, first: h.first.min(b.first), last: h.last.max(b.last) };
                    }
                }
                out
            }
            Q::Or(v) => {
                let mut out = Hits::new();
                for q in v {
                    for (f, b) in self.eval(q) {
                        out.entry(f).and_modify(|h| *h = Hit { n: h.n + b.n, first: h.first.min(b.first), last: h.last.max(b.last) }).or_insert(b);
                    }
                }
                out
            }
            Q::Not(q) => {
                let no = self.eval(q);
                (0..self.ix.files.len() as u32).filter(|f| !no.contains_key(f)).map(|f| (f, Hit { n: 0, first: u32::MAX, last: 0 })).collect()
            }
            Q::Then(a, b) => {
                let (a, b) = (self.eval(a), self.eval(b));
                a.into_iter().filter_map(|(f, x)| b.get(&f).filter(|y| x.first < y.last).map(|y| (f, Hit { n: x.n + y.n, first: x.first, last: y.last }))).collect()
            }
        }
    }
}

/// A file a search found.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub path: PathBuf,
    /// How often the words of the search stand in it.
    pub hits: u32,
}

/// The files that fit, the best first: many hits in a short document
/// count more than the same number in a long one.
pub fn search(ix: &Index, q: &Q) -> Vec<Found> {
    let names = ix.files.iter().map(|f| tokenize(&f.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())).collect();
    let hits = Searcher { ix, names }.eval(q);
    let mut v: Vec<(f32, Found)> = hits
        .into_iter()
        .filter(|(f, _)| ix.files[*f as usize].ok)
        .map(|(f, h)| {
            let rec = &ix.files[f as usize];
            (h.n as f32 / (rec.tokens as f32 + 50.0).sqrt(), Found { path: rec.path.clone(), hits: h.n })
        })
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    v.into_iter().map(|(_, f)| f).collect()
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
    Box::new(Pick::new(Kind::Finder, back, ctx))
}

/// The QuickList screen.
pub fn quicklist(back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    Box::new(Pick::new(Kind::Quick, back, ctx))
}

const FINDER_MENU: &str = "1 ~Search; 2 ~Create; 3 ~Edit; 4 ~Update; 5 Re~generate; 6 ~Delete: ";
/// (5.1 interface: 7 is the search screen, which the 6.2 interface opens first)
const FINDER_MENU_51: &str = "1 ~Search; 2 ~Create; 3 ~Edit; 4 ~Update; 5 Re~generate; 6 ~Delete; 7 ~Find Files: ";
const QUICK_MENU: &str = "1 ~Select; 2 ~Create; 3 ~Edit; 4 ~Delete; 5 ~Use as Pattern; ~N Name Search: ";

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
                                let def = store_def(Def { name, paths, subdirs: yes, exclude: DEFAULT_EXCLUDE.into(), ..Def::default() });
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
                    let ix = match Index::load(&index_path(&def)) {
                        Ok(ix) => ix,
                        Err(e) => return again(back, &format!("ERROR: Can't read the index -- {e}")),
                    };
                    let (defs, _) = load_defs();
                    let _ = save_defs(&defs, &def.name);
                    let found = search(&ix, &q);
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
        let mut p = Prompt::new("Directory or file name:", &path0, move |_wp, s| {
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
    let mut m = MenuLine::new(&["~Name", "~Directories and Files", sub.as_str(), "~Leave Out"], move |_wp, k| {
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
                let paths: Vec<String> = split_list(&s.unwrap_or_default()).iter().map(|p| normalize(&wp.resolve_path(p)).display().to_string()).collect();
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
    .prefix(&format!("Index {}: ", d2.name.replace('~', "-")));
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
        let (st, hi, sel_st) = if box_look { (crate::dlg::BOX, crate::dlg::MN, crate::dlg::SEL) } else { (wp.theme.normal, wp.mnemonic_style(), wp.theme.block) };
        // where the list, the message and the menu stand
        let (x, y, w, menu_row) = if box_look {
            let (w, h) = (g.cols.saturating_sub(2).min(78), vis + 6);
            let (x, y) = crate::dlg::place(g, w, h);
            crate::dlg::frame(g, x, y, w, h, title);
            (x + 2, y + 1, w - 4, y + h - 2)
        } else {
            g.clear(st);
            g.text(1, 0, title, st);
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
        let c = g.text_mn(x, menu_row, menu, st, hi);
        let mut hx = x;
        for part in menu.trim_end_matches(": ").split("; ") {
            let pw = crate::dlg::width(part);
            let key = part.chars().next().filter(|c| c.is_ascii_digit()).unwrap_or('n');
            wp.hit(menu_row, hx, hx + pw, crate::ui::HitAction::Input(Input::Char(key)));
            hx += pw + 2;
        }
        g.text(c, menu_row, "1", st);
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
        assert!(s.contains("╔") && s.contains("QuickFinder: Indexes") && s.contains("Trips") && !s.contains("Find Files"), "{s}");
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
