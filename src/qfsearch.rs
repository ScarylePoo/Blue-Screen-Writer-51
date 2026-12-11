//! QuickFinder Search: a search straight over a directory, a subtree, a
//! QuickList entry or a file pattern (no index needed), over one index or
//! several at once (index groups), with a file date range and the part of
//! the documents to look in.

use crate::filelist::{civil_from_days, normalize, split_pattern, wild_match, FileList};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::qfindex::{Level, Opts, Q, Scope};
use crate::quickfinder::{self as qf, Def, FileRec, Found, Index};
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

// ------------------------------------------------------------ what to search

/// Search In.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum In {
    Dir,
    Tree,
    Quick,
    Index,
    /// The whole drive of the directory named.
    Drive,
    /// The files the last search found.
    Results,
}

const IN_NAMES: [&str; 6] = ["Directory", "Subtree", "QuickList Entry", "Index", "Drive", "Search Results"];
/// (the order of 6.2, the QuickList entry of this program before Index)
const IN_MENU: [&str; 6] = ["~Directory", "~Subtree", "D~rive", "~QuickList Entry", "~Index", "S~earch Results"];
const IN_OF_MENU: [In; 6] = [In::Dir, In::Tree, In::Drive, In::Quick, In::Index, In::Results];

/// The part of a document the words are looked for in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Whole,
    Text,
    Summary,
    FirstPage,
    Filename,
}

const PART_NAMES: [&str; 5] = ["Entire Document", "Text Only", "Summary Fields Only", "First Page Only", "Filename Only"];
const PART_MENU: [&str; 5] = ["~Entire Document", "~Text Only", "~Summary Fields Only", "~First Page Only", "File~name Only"];

/// File Date Range, in days since 1970 (local time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dates {
    All,
    On(i64),
    Before(i64),
    After(i64),
    Between(i64, i64),
}

const DATE_MENU: [&str; 5] = ["All ~Dates", "~On", "~Before", "~After", "Be~tween"];

fn day_number(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// `12-31-2026`, `12/31/26` or `2026-12-31`; None: not a date.
pub fn parse_date(s: &str) -> Option<i64> {
    let n: Vec<i64> = s.trim().split(['-', '/', '.']).map(|p| p.trim().parse::<i64>().ok()).collect::<Option<_>>()?;
    let [a, b, c] = n[..] else { return None };
    let (y, m, d) = if a > 31 { (a, b, c) } else { (c, a, b) };
    let y = if y < 80 { y + 2000 } else if y < 100 { y + 1900 } else { y };
    let day = day_number(y, m, d);
    ((1..=12).contains(&m) && d >= 1 && civil_from_days(day) == (y, m as u32, d as u32)).then_some(day)
}

pub fn fmt_date(day: i64) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{m:02}-{d:02}-{y}")
}

impl Dates {
    /// Does a file written at this time (seconds since 1970) fit?
    pub fn fits(&self, mtime: u64) -> bool {
        let secs = mtime as i64;
        let day = (secs + crate::sys::utc_offset_at(secs)).div_euclid(86400);
        match *self {
            Dates::All => true,
            Dates::On(d) => day == d,
            Dates::Before(d) => day < d,
            Dates::After(d) => day > d,
            Dates::Between(a, b) => day >= a.min(b) && day <= a.max(b),
        }
    }

    pub fn text(&self) -> String {
        match *self {
            Dates::All => "All Dates".into(),
            Dates::On(d) => format!("On {}", fmt_date(d)),
            Dates::Before(d) => format!("Before {}", fmt_date(d)),
            Dates::After(d) => format!("After {}", fmt_date(d)),
            Dates::Between(a, b) => format!("Between {} and {}", fmt_date(a.min(b)), fmt_date(a.max(b))),
        }
    }
}

/// One search as the screen holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    /// The words (the operators of an index search); empty: every file that fits.
    pub text: String,
    pub scope: In,
    /// A directory (with or without a pattern), the name of a QuickList
    /// entry, or names of indexes and index groups separated by `;`.
    pub place: String,
    /// File patterns separated by `;`.
    pub pattern: String,
    pub dates: Dates,
    pub part: Part,
    /// Search Setup: a search without words lists documents only.
    pub docs_only: bool,
    /// Search Setup: the files found are added to those of the last search.
    pub add: bool,
    /// Search Setup: how many lists of found files Redo keeps (1 to 9).
    pub levels: u8,
    /// Search Setup: the box has the Document Summary Fields.
    pub summary: bool,
    /// Search Setup: those fields in the order of the document summary
    /// (else alphabetical).
    pub default_summary: bool,
    /// Document Summary Fields: (operator, words) the documents must have.
    pub fields: Vec<(String, String)>,
}

impl Default for Spec {
    fn default() -> Spec {
        Spec { text: String::new(), scope: In::Dir, place: String::new(), pattern: "*.*".into(), dates: Dates::All, part: Part::Whole, docs_only: false, add: false, levels: 3, summary: false, default_summary: false, fields: vec![] }
    }
}

/// The fields of a document summary a search can ask for: name and
/// operator, in the order of the summary.
pub const SUMMARY_FIELDS: [(&str, &str); 8] = [
    ("Descriptive Name:", "/Descriptive_Name"),
    ("Descriptive Type:", "/Descriptive_Type"),
    ("Author:", "/Author"),
    ("Typist:", "/Typist"),
    ("Subject:", "/Subject"),
    ("Account:", "/Account"),
    ("Keywords:", "/Keywords"),
    ("Abstract:", "/Abstract"),
];

/// The summary fields in the order the box shows them (Search Setup,
/// Default Document Summary: that of the summary; else alphabetical, as
/// 6.2 lists all its fields).
pub fn summary_fields(default: bool) -> Vec<(&'static str, &'static str)> {
    let mut v = SUMMARY_FIELDS.to_vec();
    if !default {
        v.sort_by_key(|f| f.0);
    }
    v
}

impl Spec {
    /// The words with the conditions of the summary fields (each in
    /// parentheses: the field operator holds for its words only).
    pub fn query(&self) -> String {
        let text = self.text.trim();
        let conds: Vec<String> = if self.summary { self.fields.iter().filter(|f| !f.1.trim().is_empty()).map(|(op, w)| format!("({op} {})", w.trim())).collect() } else { vec![] };
        if conds.is_empty() {
            return text.to_string();
        }
        let mut v = if text.is_empty() { vec![] } else { vec![format!("({text})")] };
        v.extend(conds);
        v.join(" ")
    }
}

/// How much a search without an index may read.
#[derive(Clone, Debug)]
pub struct Limits {
    /// Directory entries looked at.
    pub scan: usize,
    /// Files read.
    pub files: usize,
    /// A file larger than this is left out.
    pub file: u64,
    /// All files read together.
    pub bytes: u64,
    pub time: Duration,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { scan: 100_000, files: 5000, file: 16 << 20, bytes: 256 << 20, time: Duration::from_secs(20) }
    }
}

/// What a search gave.
#[derive(Debug, Default)]
pub struct Res {
    pub found: Vec<Found>,
    /// Files read for it (none when the indexes answered).
    pub read: usize,
    /// Files left out: no document, too large, or not readable.
    pub skipped: usize,
    /// A limit was reached: the rest was not looked at.
    pub stopped: bool,
}

// ------------------------------------------------------------ index groups

fn groups_file() -> PathBuf {
    qf::root().join("qfgroups.txt")
}

fn list(s: &str) -> Vec<String> {
    s.split(';').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

/// The index groups: a name, and the indexes searched together under it.
pub fn load_groups() -> Vec<(String, Vec<String>)> {
    let text = std::fs::read_to_string(groups_file()).unwrap_or_default();
    text.lines().filter_map(|l| l.split_once('=')).map(|(a, b)| (a.trim().to_string(), list(b))).filter(|(a, b)| !a.is_empty() && !b.is_empty()).collect()
}

/// Make a group, change it, or (no members) delete it.
pub fn set_group(name: &str, members: &[String]) {
    let name = name.replace(['=', ';', '\n', '\r'], " ").trim().to_string();
    if name.is_empty() {
        return;
    }
    let mut v = load_groups();
    v.retain(|g| !g.0.eq_ignore_ascii_case(&name));
    if !members.is_empty() {
        v.push((name, members.to_vec()));
    }
    v.sort_by_key(|g| g.0.to_lowercase());
    let _ = std::fs::create_dir_all(qf::root());
    let _ = std::fs::write(groups_file(), v.iter().map(|(a, b)| format!("{a}={}\n", b.join("; "))).collect::<String>());
}

/// The indexes a list of index and group names stands for.
pub fn indexes_of(place: &str) -> Result<Vec<Def>, String> {
    // (the indexes of both lists, Personal and Shared)
    let (defs, groups) = (qf::all_defs(), load_groups());
    let mut out: Vec<Def> = Vec::new();
    for name in list(place) {
        let members = match groups.iter().find(|g| g.0.eq_ignore_ascii_case(&name)) {
            Some(g) => g.1.clone(),
            None => vec![name],
        };
        for m in members {
            let d = defs.iter().find(|d| d.name.eq_ignore_ascii_case(&m)).ok_or_else(|| format!("There is no index or group named {m}"))?;
            if d.built == 0 {
                return Err(format!("The index {} has not been generated yet", d.name));
            }
            if !out.iter().any(|o| o.file == d.file) {
                out.push(d.clone());
            }
        }
    }
    if out.is_empty() { Err("Name an index or an index group".into()) } else { Ok(out) }
}

// ------------------------------------------------------------ the search

fn patterns(s: &str) -> Vec<String> {
    let v = list(s);
    if v.is_empty() { vec!["*.*".into()] } else { v }
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn rec_of(p: PathBuf, md: &std::fs::Metadata) -> FileRec {
    let mtime = md.modified().ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    FileRec { path: p, size: md.len(), mtime, tokens: 0, ok: true, ..FileRec::default() }
}

/// The files of a directory (and of those below it) that fit the pattern.
fn walk(dir: &Path, pat: &str, deep: bool, lim: &Limits, res: &mut Res) -> Result<Vec<FileRec>, String> {
    if !dir.is_dir() {
        return Err(format!("{} is not a directory", dir.display()));
    }
    let (mut out, mut dirs, mut seen) = (Vec::new(), vec![(dir.to_path_buf(), 0)], 0usize);
    while let Some((d, depth)) = dirs.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut subs = Vec::new();
        for de in rd.flatten() {
            seen += 1;
            if seen > lim.scan {
                res.stopped = true;
                break;
            }
            if crate::sys::is_hidden(&de) {
                continue;
            }
            let Ok(md) = de.metadata() else { continue };
            if md.is_dir() {
                if deep && depth < 40 {
                    subs.push(de.path());
                }
            } else if wild_match(pat, &de.file_name().to_string_lossy()) {
                out.push(rec_of(de.path(), &md));
            }
        }
        if res.stopped {
            break;
        }
        subs.sort();
        dirs.extend(subs.into_iter().rev().map(|s| (s, depth + 1)));
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

fn resolve(cwd: &Path, s: &str) -> PathBuf {
    let s = s.trim().trim_matches('"');
    normalize(&if Path::new(s).is_absolute() || s.starts_with("\\\\") { PathBuf::from(s) } else { cwd.join(s) })
}

/// The files a search without an index looks at.
fn files_of(spec: &Spec, cwd: &Path, lim: &Limits, res: &mut Res) -> Result<Vec<FileRec>, String> {
    let place = match spec.scope {
        In::Quick => {
            let name = spec.place.trim();
            let ql = qf::load_quicklist();
            ql.into_iter().find(|e| e.0.eq_ignore_ascii_case(name)).map(|e| e.1).ok_or_else(|| format!("There is no QuickList entry named {name}"))?
        }
        In::Results => {
            let last = LAST.with(|l| l.borrow().last().map(|l| l.1.clone())).ok_or("There are no search results yet")?;
            return Ok(last.into_iter().filter_map(|(p, _)| std::fs::metadata(&p).ok().map(|md| rec_of(p, &md))).collect());
        }
        _ => spec.place.clone(),
    };
    let p = resolve(cwd, &place);
    if spec.scope == In::Drive {
        // the whole drive of the place named
        let root = p.ancestors().last().map(Path::to_path_buf).unwrap_or(p);
        return walk(&root, "*.*", true, lim, res);
    }
    if !place.contains(['*', '?']) && p.is_file() {
        let md = std::fs::metadata(&p).map_err(|e| e.to_string())?;
        return Ok(vec![rec_of(p, &md)]);
    }
    let (dir, pat) = if p.is_dir() { (p, "*.*".to_string()) } else { split_pattern(&p) };
    walk(&dir, &pat, spec.scope == In::Tree, lim, res)
}

fn no_document(p: &Path) -> bool {
    crate::qfindex::no_document(p, qf::DEFAULT_EXCLUDE)
}

/// The search limited to the part of the documents chosen in the box.
fn in_part(q: Q, part: Part) -> Q {
    let s = match part {
        Part::Whole => return q,
        Part::Text => Scope::Text,
        Part::Summary => Scope::Summary,
        Part::FirstPage => Scope::FirstPage,
        Part::Filename => Scope::Filename,
    };
    Q::Part(s, Box::new(q))
}

/// Run a search.  The indexes answer it from what they hold; everything
/// else is read file by file, within the limits.
pub fn run(spec: &Spec, cwd: &Path, lim: &Limits) -> Result<Res, String> {
    let text = spec.query();
    let q = if text.is_empty() { None } else { Some(in_part(qf::parse_query(&text)?, spec.part)) };
    let mut res = Res::default();
    let pats = patterns(&spec.pattern);
    let fits = |r: &FileRec| spec.dates.fits(r.mtime) && pats.iter().any(|p| wild_match(p, &file_name(&r.path)));
    let files: Vec<FileRec> = if spec.scope == In::Index {
        let mut ixs = Vec::new();
        for d in indexes_of(&spec.place)? {
            let ix = Index::load(&qf::index_path(&d)).map_err(|e| format!("Can't read the index {} -- {e}", d.name))?;
            if let (Some(q), Some(m)) = (&q, ix.made) {
                crate::qfindex::check_level(q, m.level, &d.name)?;
            }
            ixs.push(ix);
        }
        if let Some(q) = &q {
            // (a file of two indexes counts once, with the better number)
            let mut best: HashMap<PathBuf, u32> = HashMap::new();
            for ix in &ixs {
                let recs: HashMap<&PathBuf, &FileRec> = ix.files.iter().map(|r| (&r.path, r)).collect();
                for f in qf::search(ix, q) {
                    if recs.get(&f.path).is_some_and(|r| fits(r)) {
                        let e = best.entry(f.path).or_insert(0);
                        *e = (*e).max(f.hits);
                    }
                }
            }
            res.found = best.into_iter().map(|(path, hits)| Found { path, hits }).collect();
            res.found.sort_by(|a, b| b.hits.cmp(&a.hits).then_with(|| a.path.cmp(&b.path)));
            return Ok(res);
        }
        let mut seen = HashSet::new();
        let mut v: Vec<FileRec> = ixs.into_iter().flat_map(|ix| ix.files).filter(|r| r.ok && seen.insert(r.path.clone())).collect();
        v.sort_by(|a, b| a.path.cmp(&b.path));
        v
    } else {
        files_of(spec, cwd, lim, &mut res)?
    };
    let files: Vec<FileRec> = files.into_iter().filter(|r| fits(r)).collect();
    let Some(q) = q else {
        // (no words: the files that fit the pattern and the dates)
        res.found = files.into_iter().filter(|r| !spec.docs_only || !no_document(&r.path)).map(|r| Found { path: r.path, hits: 0 }).collect();
        return Ok(res);
    };
    // the file read as it is: upper and lower case as written, the
    // lines and pages laid out only when the search asks for them
    let opts = Opts { level: if q.lays_out() { Level::Line } else { Level::Sentence }, fold: false, ..Opts::default() };
    let (start, mut bytes, mut scored) = (Instant::now(), 0u64, Vec::new());
    for rec in files {
        if res.read >= lim.files || bytes >= lim.bytes || start.elapsed() > lim.time {
            res.stopped = true;
            break;
        }
        if rec.size > lim.file || no_document(&rec.path) {
            res.skipped += 1;
            continue;
        }
        let Ok(d) = crate::fileio::load(&rec.path) else {
            res.skipped += 1;
            continue;
        };
        res.read += 1;
        bytes += rec.size;
        let ix = Index::of_one(rec, &d, &opts);
        if let Some(f) = qf::search(&ix, &q).pop() {
            scored.push((f.hits as f32 / (ix.files[0].tokens as f32 + 50.0).sqrt(), f));
        }
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    res.found = scored.into_iter().map(|(_, f)| f).collect();
    Ok(res)
}

// ------------------------------------------------------------ the screen

thread_local! {
    /// The search as it was left (the screen opens with it again).
    static SPEC: RefCell<Spec> = RefCell::new(Spec::default());
    static MSG: RefCell<String> = const { RefCell::new(String::new()) };
    /// The last search results, the newest last, as many as Previous
    /// Results Levels: title and files (Redo, Search In Search Results,
    /// Add Matching Files to Search Results).
    static LAST: RefCell<Vec<(String, Vec<(PathBuf, u32)>)>> = const { RefCell::new(Vec::new()) };
}

/// Keep a list of found files (the oldest beyond Previous Results Levels go).
fn remember(title: String, files: Vec<(PathBuf, u32)>) {
    let keep = usize::from(spec().levels.clamp(1, 9));
    LAST.with(|l| {
        let mut l = l.borrow_mut();
        l.push((title, files));
        let n = l.len().saturating_sub(keep);
        l.drain(..n);
    });
}

/// Previous Results Levels changed: the lists beyond it go.
pub fn keep_levels() {
    let keep = usize::from(spec().levels.clamp(1, 9));
    LAST.with(|l| {
        let mut l = l.borrow_mut();
        let n = l.len().saturating_sub(keep);
        l.drain(..n);
    });
}

pub fn spec() -> Spec {
    SPEC.with(|s| s.borrow().clone())
}

pub fn change_spec(f: impl FnOnce(&mut Spec)) {
    SPEC.with(|s| f(&mut s.borrow_mut()));
}

fn change(f: impl FnOnce(&mut Spec)) {
    change_spec(f)
}

/// Search this index (Enter in the File Indexer).
pub fn use_index(name: &str) {
    change(|s| {
        s.scope = In::Index;
        s.place = name.to_string();
    });
}

/// Search For as a prompt; the cursor `back` letters before the end
/// (between the quotation marks an operator put there).
fn search_for(back: usize) -> Box<dyn Screen> {
    let text = spec().text;
    let keep = !text.is_empty() && (back > 0 || text.ends_with(' '));
    let mut p = Prompt::new("Search for (& and, | or, ! not, \"a phrase\", * ?, F2 Operators):", &text, |_wp, s| {
        if let Some(s) = s {
            change(|sp| sp.text = s.trim().to_string());
        }
        None
    });
    p.pos = p.text.len().saturating_sub(back);
    if keep { p.keep_text() } else { p }
}

/// Put an operator of the Operators box into Search For.
fn insert_operator(op: &str) -> Option<Box<dyn Screen>> {
    change(|s| {
        let t = s.text.trim_end().to_string();
        s.text = if t.is_empty() { op.to_string() } else { format!("{t} {op}") };
        if !matches!(op, "\"\"" | "()") {
            s.text.push(' ');
        }
    });
    Some(search_for(usize::from(matches!(op, "\"\"" | "()"))))
}

fn say(m: &str) {
    MSG.with(|x| *x.borrow_mut() = m.to_string());
}

/// QuickFinder Search: a box in the 6.2 interface, a menu in the 5.1 one.
pub struct Find {
    back: Option<Box<dyn Screen>>,
    ctx: PathBuf,
    /// (6.2 interface) the place with the focus (`FIND_KEYS`); it starts on OK
    focus: crate::dlg::Focus,
}

/// The places of the 6.2 box in the order Tab takes them, and the key
/// Enter (or Space) presses on each: the six lines, then the buttons Setup,
/// Indexer, Clear, Redo, Operators, Update Index, QuickList, OK, Cancel.
const FIND_KEYS: [Input; 16] = [
    Input::Char('1'),
    Input::Char('2'),
    Input::Char('3'),
    Input::Char('4'),
    Input::Char('5'),
    Input::Char('6'),
    Input::Func(Func::Setup),
    Input::Func(Func::Indent),
    Input::Char('l'),
    Input::Char('r'),
    Input::Func(Func::SearchFwd),
    Input::Char('u'),
    Input::Func(Func::Bold),
    Input::Func(Func::Exit),
    Input::Func(Func::Cancel),
    // (with Search Setup, Document Summary: the fields)
    Input::Char('7'),
];
const FIND_OK: usize = 13;

/// The places of the box: the summary fields only when Setup shows them.
fn find_places() -> usize {
    if spec().summary { FIND_KEYS.len() } else { FIND_KEYS.len() - 1 }
}

/// Open it for the directory on screen.
pub fn open(back: Option<Box<dyn Screen>>, ctx: PathBuf) -> Box<dyn Screen> {
    change(|s| {
        if matches!(s.scope, In::Dir | In::Tree) {
            s.place = ctx.display().to_string();
        }
    });
    say("");
    Box::new(Find { back, ctx, focus: crate::dlg::Focus::new(FIND_OK) })
}

fn group_text() -> String {
    let g = load_groups();
    if g.is_empty() { "(none)".into() } else { g.iter().map(|g| format!("{} ({})", g.0, g.1.join(", "))).collect::<Vec<_>>().join("; ") }
}

/// The lines of the screen: number, label, value.
fn rows() -> [(char, &'static str, String); 6] {
    let s = spec();
    [
        ('1', "Search ~For", s.text.clone()),
        ('2', "Search ~In", format!("{}  {}", IN_NAMES[s.scope as usize], s.place)),
        ('3', "File ~Pattern", s.pattern.clone()),
        ('4', "File ~Date Range", s.dates.text()),
        ('5', "Document ~Component", PART_NAMES[s.part as usize].to_string()),
        ('6', "Index ~Groups", group_text()),
    ]
}

fn place_prompt(scope: In, ctx: PathBuf) -> Box<dyn Screen> {
    let old = spec();
    let (label, initial) = match scope {
        In::Dir | In::Tree => ("Directory:".to_string(), if matches!(old.scope, In::Dir | In::Tree) && !old.place.is_empty() { old.place } else { ctx.display().to_string() }),
        In::Quick => {
            let names: Vec<String> = qf::load_quicklist().into_iter().map(|e| e.0).take(4).collect();
            (if names.is_empty() { "QuickList entry:".to_string() } else { format!("QuickList entry ({}):", names.join(", ")) }, if old.scope == In::Quick { old.place } else { String::new() })
        }
        In::Index => {
            let last = qf::load_defs().1;
            ("Indexes or groups (one; another):".to_string(), if old.scope == In::Index { old.place } else { last })
        }
        In::Drive => ("Drive:".to_string(), ctx.ancestors().last().unwrap_or(&ctx).display().to_string()),
        In::Results => (String::new(), String::new()),
    };
    Prompt::new(&label, &initial, move |_wp, s| {
        if let Some(s) = s.filter(|s| !s.trim().is_empty()) {
            change(|sp| {
                sp.scope = scope;
                sp.place = s.trim().to_string();
            });
        }
        None
    })
}

fn date_prompt(k: usize) -> Box<dyn Screen> {
    let bad = || say("ERROR: Not a date (month-day-year)");
    Prompt::new(if k == 4 { "From (month-day-year):" } else { "Date (month-day-year):" }, "", move |_wp, s| {
        let Some(a) = s.as_deref().and_then(parse_date) else {
            if s.is_some_and(|s| !s.trim().is_empty()) {
                bad();
            }
            return None;
        };
        match k {
            1 => change(|sp| sp.dates = Dates::On(a)),
            2 => change(|sp| sp.dates = Dates::Before(a)),
            3 => change(|sp| sp.dates = Dates::After(a)),
            _ => {
                return Some(Prompt::new("To (month-day-year):", "", move |_wp, s| {
                    match s.as_deref().and_then(parse_date) {
                        Some(b) => change(|sp| sp.dates = Dates::Between(a, b)),
                        None => bad(),
                    }
                    None
                }) as Box<dyn Screen>)
            }
        }
        None
    })
}

fn group_prompt() -> Box<dyn Screen> {
    Prompt::new("Name of the index group:", "", |_wp, s| {
        let name = s.filter(|s| !s.trim().is_empty())?.trim().to_string();
        let old = load_groups().into_iter().find(|g| g.0.eq_ignore_ascii_case(&name)).map(|g| g.1.join("; ")).unwrap_or_default();
        Some(Prompt::new("Indexes of the group (one; another; none deletes it):", &old, move |_wp, s| {
            let Some(s) = s else { return None };
            let members = list(&s);
            let defs = qf::all_defs();
            match members.iter().find(|m| !defs.iter().any(|d| d.name.eq_ignore_ascii_case(m))) {
                Some(m) => say(&format!("ERROR: There is no index named {m}")),
                None => set_group(&name, &members),
            }
            None
        }) as Box<dyn Screen>)
    })
}

impl Find {
    fn again(&mut self) -> Box<dyn Screen> {
        Box::new(Find { back: self.back.take(), ctx: self.ctx.clone(), focus: self.focus })
    }

    /// (5.1 interface: the screen came from the list of indexes and goes back to it)
    fn leave(&mut self) -> Outcome {
        if !crate::dlg::on() {
            return Outcome::Replace(qf::indexer(self.back.take(), self.ctx.clone()));
        }
        match self.back.take() {
            Some(s) => Outcome::Replace(s),
            None => Outcome::Close,
        }
    }

    fn search(&mut self) -> Outcome {
        let s = spec();
        let res = match run(&s, &self.ctx, &Limits::default()) {
            Ok(r) => r,
            Err(e) => {
                say(&format!("ERROR: {e}"));
                return Outcome::Keep;
            }
        };
        let stopped = if res.stopped { format!(" (stopped at the limit, {} files read)", res.read) } else { String::new() };
        let what = if s.query().is_empty() { s.dates.text() } else { s.query() };
        let title = format!("QuickFinder {}: {what}{stopped}", if matches!(s.scope, In::Dir | In::Tree | In::Drive | In::Results) { IN_NAMES[s.scope as usize] } else { s.place.trim() });
        let mut files: Vec<(PathBuf, u32)> = res.found.into_iter().map(|f| (f.path, f.hits)).collect();
        if s.add {
            // Add Matching Files to Search Results: the last ones stay
            for (p, n) in LAST.with(|l| l.borrow().last().map(|l| l.1.clone())).unwrap_or_default() {
                if !files.iter().any(|f| f.0 == p) {
                    files.push((p, n));
                }
            }
        }
        if !files.is_empty() {
            remember(title.clone(), files.clone());
        }
        match FileList::found(&title, files) {
            Some(l) => Outcome::Replace(Box::new(l)),
            None => {
                say(&format!("* Not found *{stopped}"));
                Outcome::Keep
            }
        }
    }
}

impl Screen for Find {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // 6.2: Tab and the arrows move the focus, Enter or Space presses what has it
        if crate::dlg::on() {
            if self.focus.key(i, find_places()) {
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at != FIND_OK {
                let k = FIND_KEYS[self.focus.at.min(FIND_KEYS.len() - 1)].clone();
                return self.input(wp, &k);
            }
        }
        say("");
        let key = match i {
            Input::Func(Func::Cancel | Func::Esc) | Input::Char('0') => return self.leave(),
            Input::Func(Func::Enter | Func::Exit) => return self.search(),
            Input::Func(Func::Indent) => 'x',
            Input::Func(Func::Bold) => 'q',
            // F2 Operators (in Search For as in 6.2, and on the box)
            Input::Func(Func::SearchFwd) => return Outcome::Push(crate::qfbox::operators(insert_operator)),
            Input::Func(Func::Setup) if crate::dlg::on() => return Outcome::Push(crate::qfbox::setup()),
            Input::Char(c) => c.to_ascii_lowercase(),
            _ => return Outcome::Keep,
        };
        let ctx = self.ctx.clone();
        match key {
            '1' | 'f' => Outcome::Push(search_for(0)),
            '2' | 'i' => Outcome::Push(
                MenuLine::new(&IN_MENU, move |_wp, k| {
                    let scope = IN_OF_MENU[k.min(5)];
                    if scope == In::Results {
                        change(|sp| {
                            sp.scope = In::Results;
                            sp.place.clear();
                        });
                        return None;
                    }
                    Some(place_prompt(scope, ctx))
                })
                .prefix("Search In: "),
            ),
            '3' | 'p' => Outcome::Push(Prompt::new("File pattern (*.wpd; *.txt):", &spec().pattern, |_wp, s| {
                if let Some(s) = s {
                    change(|sp| sp.pattern = patterns(&s).join("; "));
                }
                None
            })),
            '4' | 'd' => Outcome::Push(
                MenuLine::new(&DATE_MENU, |_wp, k| {
                    if k == 0 {
                        change(|sp| sp.dates = Dates::All);
                        return None;
                    }
                    Some(date_prompt(k))
                })
                .prefix("File Date Range: "),
            ),
            '5' | 'c' => Outcome::Push(
                MenuLine::new(&PART_MENU, |_wp, k| {
                    change(|sp| sp.part = [Part::Whole, Part::Text, Part::Summary, Part::FirstPage, Part::Filename][k.min(4)]);
                    None
                })
                .prefix("Look in: "),
            ),
            '6' | 'g' => Outcome::Push(group_prompt()),
            'l' => {
                let place = ctx.display().to_string();
                // (what Search Setup chose stays)
                change(|sp| *sp = Spec { place, docs_only: sp.docs_only, add: sp.add, levels: sp.levels, summary: sp.summary, default_summary: sp.default_summary, ..Spec::default() });
                Outcome::Keep
            }
            // F4: the indexes; F6: the QuickList (Cancel there comes back here)
            'x' if !crate::dlg::on() => self.leave(),
            'x' => {
                let me = self.again();
                Outcome::Replace(qf::indexer(Some(me), ctx))
            }
            'q' => {
                let me = self.again();
                Outcome::Replace(qf::quicklist(Some(me), ctx))
            }
            // Redo: the last results again (several kept: which of them)
            'r' if crate::dlg::on() => {
                let all = LAST.with(|l| l.borrow().clone());
                if all.len() > 1 {
                    return Outcome::Push(Box::new(Results { sel: 0, focus: crate::dlg::Focus::new(0) }));
                }
                match all.into_iter().next().and_then(|(t, f)| FileList::found(&t, f)) {
                    Some(l) => Outcome::Replace(Box::new(l)),
                    None => {
                        say("There are no search results yet");
                        Outcome::Keep
                    }
                }
            }
            // Document Summary Fields (Search Setup, Document Summary)
            '7' | 's' if crate::dlg::on() && spec().summary => Outcome::Push(fields_box()),
            // Update Index: every index but those for Manual Update Only
            'u' if crate::dlg::on() => {
                let jobs: Vec<(Def, bool)> = qf::all_defs().into_iter().filter(|d| !d.manual).map(|d| (d.clone(), d.built == 0)).collect();
                if jobs.is_empty() {
                    say("There is no index to update (Indexer... F4 creates one)");
                    return Outcome::Keep;
                }
                let back = self.back.take();
                Outcome::Replace(qf::start_jobs(
                    jobs,
                    Box::new(move |m| {
                        say(&m);
                        Box::new(Find { back, ctx, focus: crate::dlg::Focus::new(FIND_OK) }) as Box<dyn Screen>
                    }),
                ))
            }
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let msg = MSG.with(|m| m.borrow().clone());
        let key = |c: char| HitAction::Input(Input::Char(c));
        if !crate::dlg::on() {
            let (st, hi) = (wp.theme.normal, wp.mnemonic_style());
            g.clear(st);
            g.text(1, 0, "QuickFinder: Find Files", st);
            g.fill_row(1, 0, g.cols, '─', st);
            for (k, (n, label, value)) in rows().iter().enumerate() {
                let row = 3 + 2 * k;
                g.text_mn(5, row, &format!("~{n} - {label}"), st, hi);
                g.text(32, row, &value.chars().take(g.cols.saturating_sub(33)).collect::<String>(), st);
                wp.hit(row, 5, g.cols, key(*n));
            }
            g.text(5, 16, "Without an index the files are read one by one; an index is faster.", st);
            g.text(1, g.rows - 3, &msg.chars().take(g.cols.saturating_sub(2)).collect::<String>(), st);
            g.text(1, g.rows - 2, "Enter or F7 Search; F2 Operators; F4 Indexes; F6 QuickList; L Clear; Cancel leaves", st);
            let c = g.text(1, g.rows - 1, "Selection: ", st);
            g.text(c, g.rows - 1, "0", st);
            g.cursor = Some((c, g.rows - 1));
            return;
        }
        use crate::dlg;
        let sum = usize::from(spec().summary) * 2;
        let (w, h) = (g.cols.saturating_sub(2).min(78), 21 + sum);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "QuickFinder Search");
        let r = rows();
        let room = |from: usize| (x + w).saturating_sub(from + 3);
        // Search For in a frame of its own, as in 6.2
        let f = self.focus;
        dlg::label(g, x + 5, y + 2, &format!("{}:", r[0].1), f.is(0));
        dlg::inner(g, x + 19, y + 1, w.saturating_sub(22), 3, "");
        g.text(x + 21, y + 2, &r[0].2.chars().take(w.saturating_sub(26)).collect::<String>(), dlg::BOX);
        wp.hit(y + 2, x + 2, x + w - 2, key('1'));
        let s = spec();
        // the two pop-up choices with their values, then the plain lines
        let c = dlg::label(g, x + 5, y + 4, "Search ~In:", f.is(1));
        let c = g.text(c + 2, y + 4, &format!("[{:<15} ↕]", IN_NAMES[s.scope as usize]), dlg::BOX);
        g.text(c + 2, y + 4, &s.place.chars().take(room(c + 2)).collect::<String>(), dlg::BOX);
        let c = dlg::label(g, x + 5, y + 6, "File ~Pattern:", f.is(2));
        g.text(c + 2, y + 6, &s.pattern.chars().take(room(c + 2)).collect::<String>(), dlg::BOX);
        let c = dlg::label(g, x + 5, y + 8, "File ~Date Range:", f.is(3));
        g.text(c + 2, y + 8, &format!("[{} ↕]", s.dates.text()), dlg::BOX);
        let c = dlg::label(g, x + 5, y + 10, "Document ~Component:", f.is(4));
        g.text(c + 2, y + 10, &format!("[{} ↕]", PART_NAMES[s.part as usize]), dlg::BOX);
        let c = dlg::label(g, x + 5, y + 12, "Index ~Groups:", f.is(5));
        g.text(c + 2, y + 12, &r[5].2.chars().take(room(c + 2)).collect::<String>(), dlg::BOX);
        for (k, n) in ['2', '3', '4', '5', '6'].into_iter().enumerate() {
            wp.hit(y + 4 + 2 * k, x + 2, x + w - 2, key(n));
        }
        // Search Setup, Document Summary: the fields asked for
        if sum > 0 {
            let c = dlg::label(g, x + 5, y + 14, "Document ~Summary Fields:", f.is(15));
            g.text(c + 2, y + 14, &fields_text().chars().take(room(c + 2)).collect::<String>(), dlg::BOX);
            wp.hit(y + 14, x + 2, x + w - 2, key('7'));
        }
        let y = y + sum;
        g.text(x + 3, y + 14, &msg.chars().take(w.saturating_sub(6)).collect::<String>(), dlg::BOX);
        // the buttons of 6.2 (File List is in the File Manager)
        let hit = |i: Input| Some(HitAction::Input(i));
        let mut c = x + 3;
        let mut at = if f.at < 6 { Some((x + 5, y - sum + 2 + 2 * f.at)) } else if f.at == 15 { Some((x + 5, y + 12)) } else { None };
        let mut put = |k: usize, c: usize, yy: usize| {
            if f.is(k) {
                at = Some((c + 1, yy));
            }
        };
        for (k, (label, key, i)) in [("Setup...", "Shft+F1", hit(Input::Func(Func::Setup))), ("Indexer...", "F4", hit(Input::Func(Func::Indent))), ("File List...", "F5", None)].into_iter().enumerate() {
            put(6 + k, c, y + 16);
            c = dlg::key_button(wp, g, c, y + 16, label, key, f.is(6 + k) && i.is_some(), i) + 2;
        }
        put(8, c, y + 16);
        let c = dlg::button(wp, g, c, y + 16, "C~lear", f.is(8), Input::Char('l')) + 2;
        put(9, c, y + 16);
        dlg::button(wp, g, c, y + 16, "~Redo", f.is(9), Input::Char('r'));
        put(10, x + 3, y + 18);
        let c = dlg::key_button(wp, g, x + 3, y + 18, "Operators...", "F2", f.is(10), hit(Input::Func(Func::SearchFwd))) + 2;
        put(11, c, y + 18);
        let c = dlg::button(wp, g, c, y + 18, "~Update Index", f.is(11), Input::Char('u')) + 2;
        put(12, c, y + 18);
        dlg::key_button(wp, g, c, y + 18, "QuickList...", "F6", f.is(12), hit(Input::Func(Func::Bold)));
        put(13, x + w - 20, y + 18);
        dlg::button(wp, g, x + w - 20, y + 18, "OK", f.is(FIND_OK), Input::Func(Func::Exit));
        put(14, x + w - 12, y + 18);
        dlg::button(wp, g, x + w - 12, y + 18, "Cancel", f.is(14), Input::Func(Func::Cancel));
        g.cursor = at;
    }
}


// ------------------------------------------------- summary fields, results

/// Document Summary Fields: words for each field of the summary that the
/// documents found must have there.
fn fields_box() -> Box<dyn Screen> {
    use crate::menus::{Edit, Form, Item};
    use std::rc::Rc;
    let keys = "12345678";
    let items: Vec<Item> = summary_fields(spec().default_summary)
        .into_iter()
        .zip(keys.chars())
        .map(|((name, op), key)| {
            Item {
                key,
                labels: vec![name],
                value: Rc::new(move |_| vec![spec().fields.iter().find(|f| f.0 == op).map(|f| f.1.clone()).unwrap_or_default()]),
                edit: Edit::Fields(Rc::new(move |_, v| {
                    change(|s| {
                        s.fields.retain(|f| f.0 != op);
                        if !v[0].trim().is_empty() {
                            s.fields.push((op.to_string(), v[0].trim().to_string()));
                        }
                    })
                })),
            }
        })
        .collect();
    // (F7 leaves this box only)
    crate::qfbox::then(Form::new("Document Summary Fields", items), |_, _| None)
}

/// What the summary fields ask for, on one line.
fn fields_text() -> String {
    let s = spec();
    let v: Vec<String> = summary_fields(s.default_summary).into_iter().filter_map(|(name, op)| s.fields.iter().find(|f| f.0 == op).map(|f| format!("{name} {}", f.1))).collect();
    if v.is_empty() { "(none)".into() } else { v.join("; ") }
}

/// Redo with several lists of found files kept (Previous Results
/// Levels): which one, the newest first.
struct Results {
    sel: usize,
    focus: crate::dlg::Focus,
}

impl Screen for Results {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        if double { self.input(wp, &Input::Func(Func::Enter)) } else { Outcome::Keep }
    }

    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        let all = LAST.with(|l| l.borrow().clone());
        let n = all.len();
        match i {
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Tab | Func::MarRel) => {
                self.focus.key(i, 3);
            }
            Input::Char(c @ '1'..='9') if (*c as usize - '1' as usize) < n => {
                self.sel = *c as usize - '1' as usize;
                return self.input(_wp, &Input::Func(Func::Enter));
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Enter | Func::Exit) if self.focus.at != 2 => {
                let Some((t, f)) = all.into_iter().rev().nth(self.sel) else { return Outcome::Close };
                return match FileList::found(&t, f) {
                    Some(l) => Outcome::Replace(Box::new(l)),
                    None => Outcome::Close,
                };
            }
            Input::Func(Func::Enter) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg;
        let all = LAST.with(|l| l.borrow().clone());
        let (w, h) = (g.cols.saturating_sub(10).min(66), all.len() + 6);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Redo");
        dlg::inner(g, x + 2, y + 1, w.saturating_sub(4), all.len() + 2, "Search Results");
        for (k, (t, f)) in all.iter().rev().enumerate() {
            let line = format!("{}. {t}  ({} files)", k + 1, f.len());
            let line: String = line.chars().take(w.saturating_sub(7)).collect();
            g.text(x + 3, y + 2 + k, &format!(" {line:<0$}", w.saturating_sub(7)), if k == self.sel && self.focus.at == 0 { dlg::SEL } else { dlg::BOX });
            wp.hit(y + 2 + k, x + 3, x + w - 3, HitAction::Select(k));
        }
        let by = y + h - 2;
        dlg::button(wp, g, x + w - 19, by, "OK", self.focus.at == 1, Input::Func(Func::Exit));
        dlg::button(wp, g, x + w - 11, by, "Cancel", self.focus.at == 2, Input::Func(Func::Cancel));
        g.cursor = Some((x + 4, y + 2 + self.sel));
    }
}

// ================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Document, Summary};

    /// A scratch folder for one test: documents in `docs`, lists in `cfg`.
    fn scratch(name: &str) -> PathBuf {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let dir = std::env::temp_dir().join(format!("bsw51-qfs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("docs/sub")).unwrap();
        qf::set_test_root(dir.join("cfg"));
        dir
    }

    fn write(p: &Path, text: &str) {
        crate::fileio::save(p, &Document::from_text(text)).unwrap();
    }

    fn sample(dir: &Path) -> PathBuf {
        let d = dir.join("docs");
        write(&d.join("alps.txt"), "The mountain bike tour crosses the Alps.");
        write(&d.join("city.docx"), "A bike in the city: no mountain anywhere, only the tram.");
        write(&d.join("hills.rtf"), "Walking in the hills. The mountain hut is closed.");
        write(&d.join("sub/notes.md"), "Mountainous country. Bike later, mountain first.");
        std::fs::write(d.join("picture.png"), b"\x89PNG mountain bike").unwrap();
        std::fs::write(d.join("data.dat"), b"mountain\x00\x01\x02bike\x00").unwrap();
        d
    }

    fn names(r: &Res) -> Vec<String> {
        let mut v: Vec<String> = r.found.iter().map(|f| file_name(&f.path)).collect();
        v.sort();
        v
    }

    fn find(spec: &Spec, cwd: &Path) -> Vec<String> {
        names(&run(spec, cwd, &Limits::default()).unwrap())
    }

    fn set_day(p: &Path, date: &str) {
        // (noon of that day, local time)
        let secs = parse_date(date).unwrap() * 86400 + 12 * 3600;
        let secs = secs - crate::sys::utc_offset_at(secs);
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(secs as u64)).unwrap();
    }

    #[test]
    fn a_directory_a_subtree_and_a_pattern_without_an_index() {
        let dir = scratch("dir");
        let d = sample(&dir);
        let at = |scope, place: &str, pattern: &str, text: &str| Spec { text: text.into(), scope, place: place.into(), pattern: pattern.into(), ..Spec::default() };
        let here = d.display().to_string();
        // the directory alone; pictures and files of bytes are no documents
        let r = run(&at(In::Dir, &here, "*.*", "mountain & bike"), &dir, &Limits::default()).unwrap();
        assert_eq!(names(&r), ["alps.txt", "city.docx"]);
        assert_eq!((r.read, r.skipped, r.stopped), (3, 2, false));
        // the subtree; the operators of the index search
        assert_eq!(find(&at(In::Tree, &here, "*.*", "mountain & bike"), &dir), ["alps.txt", "city.docx", "notes.md"]);
        assert_eq!(find(&at(In::Tree, &here, "*.*", "mountain & !bike"), &dir), ["hills.rtf"]);
        assert_eq!(find(&at(In::Tree, &here, "*.*", "\"mountain bike\""), &dir), ["alps.txt"]);
        // a pattern in the place or in File Pattern (several with ;), a relative directory, one file
        assert_eq!(find(&at(In::Tree, &d.join("*.txt").display().to_string(), "*.*", "mountain"), &dir), ["alps.txt"]);
        assert_eq!(find(&at(In::Tree, "docs", "*.md; *.rtf", "mountain"), &dir), ["hills.rtf", "notes.md"]);
        assert_eq!(find(&at(In::Dir, &d.join("city.docx").display().to_string(), "", "tram"), &dir), ["city.docx"]);
        // no words: the files that fit
        assert_eq!(find(&at(In::Dir, &here, "*.d*", ""), &dir), ["city.docx", "data.dat"]);
        // a QuickList entry: a directory with a pattern
        qf::set_quick("Trips", &d.join("sub").join("*.md").display().to_string());
        assert_eq!(find(&at(In::Quick, "trips", "*.*", "bike"), &dir), ["notes.md"]);
        // what can't be searched says so
        assert!(run(&at(In::Quick, "nothing", "*.*", "bike"), &dir, &Limits::default()).unwrap_err().contains("QuickList"));
        assert!(run(&at(In::Dir, "nowhere", "*.*", "bike"), &dir, &Limits::default()).unwrap_err().contains("not a directory"));
        assert!(run(&at(In::Dir, &here, "*.*", "(bike"), &dir, &Limits::default()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_limits_stop_a_search_and_leave_large_files_out() {
        let dir = scratch("limits");
        let d = sample(&dir);
        let spec = Spec { text: "mountain".into(), scope: In::Tree, place: d.display().to_string(), ..Spec::default() };
        let r = run(&spec, &dir, &Limits { files: 2, ..Limits::default() }).unwrap();
        assert!(r.stopped && r.read == 2 && r.found.len() <= 2, "{r:?}");
        let r = run(&spec, &dir, &Limits { file: 45, ..Limits::default() }).unwrap();
        assert_eq!(names(&r), ["alps.txt"], "only the file of 40 bytes is read: {r:?}");
        assert!(r.skipped >= 3 && !r.stopped);
        let r = run(&spec, &dir, &Limits { scan: 3, ..Limits::default() }).unwrap();
        assert!(r.stopped);
        let r = run(&spec, &dir, &Limits { bytes: 1, ..Limits::default() }).unwrap();
        assert!(r.stopped && r.read == 1, "{r:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_file_date_range() {
        assert_eq!(parse_date("1-1-1970"), Some(0));
        assert_eq!(parse_date("12/31/26"), parse_date("2026-12-31"));
        assert_eq!(parse_date("03.01.2024").map(fmt_date).as_deref(), Some("03-01-2024"));
        assert_eq!((parse_date("2-30-2024"), parse_date("13-1-2024"), parse_date("soon"), parse_date("1-2")), (None, None, None, None));
        assert_eq!(parse_date("2-29-2024").unwrap() + 1, parse_date("3-1-2024").unwrap());
        let dir = scratch("dates");
        let d = sample(&dir);
        for (f, day) in [("alps.txt", "3-10-2024"), ("city.docx", "3-15-2024"), ("hills.rtf", "3-20-2024")] {
            set_day(&d.join(f), day);
        }
        let day = |s: &str| parse_date(s).unwrap();
        let with = |dates, text: &str| find(&Spec { text: text.into(), place: d.display().to_string(), pattern: "*.txt;*.docx;*.rtf".into(), dates, ..Spec::default() }, &dir);
        assert_eq!(with(Dates::On(day("3-15-2024")), ""), ["city.docx"]);
        assert_eq!(with(Dates::Before(day("3-15-2024")), ""), ["alps.txt"]);
        assert_eq!(with(Dates::After(day("3-15-2024")), "mountain"), ["hills.rtf"]);
        assert_eq!(with(Dates::Between(day("3-20-2024"), day("3-15-2024")), "mountain"), ["city.docx", "hills.rtf"]);
        assert_eq!(with(Dates::All, "mountain").len(), 3);
        assert_eq!(Dates::Between(day("3-20-2024"), day("3-15-2024")).text(), "Between 03-15-2024 and 03-20-2024");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_part_of_the_document() {
        let dir = scratch("parts");
        let d = dir.join("docs");
        let mut a = Document::from_text("The first page tells of a river.\u{c}The second page tells of a harbour.");
        a.summary = Summary { subject: "Shipping".into(), keywords: "boats, tide".into(), ..Summary::default() };
        crate::fileio::save(&d.join("a.wpd"), &a).unwrap();
        let mut b = Document::from_text("Boats lie in the harbour.");
        b.summary = Summary { author: "River".into(), ..Summary::default() };
        crate::fileio::save(&d.join("b.bsw"), &b).unwrap();
        let back = crate::fileio::load(&d.join("a.wpd")).unwrap();
        assert!(back.plain_text(0, back.len()).contains('\u{c}') && back.summary.subject == "Shipping", "the page break and the summary are kept");
        let with = |part, text: &str| find(&Spec { text: text.into(), place: d.display().to_string(), part, ..Spec::default() }, &dir);
        assert_eq!(with(Part::Whole, "boats"), ["a.wpd", "b.bsw"]);
        assert_eq!(with(Part::Text, "boats"), ["b.bsw"]);
        assert_eq!(with(Part::Summary, "boats"), ["a.wpd"]);
        assert_eq!(with(Part::Summary, "river"), ["b.bsw"]);
        assert_eq!(with(Part::Text, "harbour"), ["a.wpd", "b.bsw"]);
        assert_eq!(with(Part::FirstPage, "harbour"), ["b.bsw"]);
        assert_eq!(with(Part::FirstPage, "river"), ["a.wpd"]);
        assert_eq!(with(Part::Whole, "shipping | river"), ["a.wpd", "b.bsw"]);
        // a first page without a page break: about 3000 letters
        crate::fileio::save(&d.join("long.txt"), &Document::from_text(&format!("{} harbour", "word ".repeat(1000)))).unwrap();
        assert_eq!(with(Part::FirstPage, "harbour"), ["b.bsw"]);
        assert_eq!(with(Part::Text, "harbour"), ["a.wpd", "b.bsw", "long.txt"]);
        assert_eq!(with(Part::Filename, "long"), ["long.txt"]);
        std::fs::remove_file(d.join("long.txt")).unwrap();
        // an index knows the parts: no file is read again
        let def = qf::store_def(Def { name: "Sea".into(), paths: vec![d.display().to_string()], exclude: qf::DEFAULT_EXCLUDE.into(), ..Def::default() });
        qf::Job::new(def, true).run();
        let ix = |part, text: &str| run(&Spec { text: text.into(), scope: In::Index, place: "sea".into(), part, ..Spec::default() }, &dir, &Limits::default()).unwrap();
        let r = ix(Part::Whole, "boats");
        assert_eq!((names(&r), r.read), (vec!["a.wpd".to_string(), "b.bsw".to_string()], 0));
        let r = ix(Part::Summary, "boats");
        assert_eq!((names(&r), r.read), (vec!["a.wpd".to_string()], 0));
        assert_eq!(names(&ix(Part::FirstPage, "harbour")), ["b.bsw"]);
        assert_eq!(names(&ix(Part::Text, "river")), ["a.wpd"]);
        assert_eq!(names(&ix(Part::Whole, "/Author river")), ["b.bsw"]);
        assert_eq!(names(&ix(Part::Filename, "a")), ["a.wpd"]);
        // the same operators without an index
        assert_eq!(with(Part::Whole, "/Subject shipping"), ["a.wpd"]);
        assert_eq!(with(Part::Whole, "/Sentence page river"), ["a.wpd"]);
        assert_eq!(with(Part::Whole, "/Sentence page harbour"), ["a.wpd"]);
        assert_eq!(with(Part::Whole, "/Sentence lie harbour"), ["b.bsw"]);
        assert_eq!(with(Part::Whole, "/Case Boats"), ["b.bsw"]);
        assert_eq!(names(&ix(Part::Whole, "/Case Boats")), ["b.bsw"], "the index finds both; the files are read for the letters");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn several_indexes_at_once_and_index_groups() {
        let dir = scratch("groups");
        let d = sample(&dir);
        // (an index takes every file its definition does not leave out)
        std::fs::remove_file(d.join("data.dat")).unwrap();
        let other = dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        write(&other.join("coast.txt"), "A bike along the coast, mountain far away, bike all day, bike.");
        let make = |name: &str, p: &Path, subdirs| {
            let def = qf::store_def(Def { name: name.into(), paths: vec![p.display().to_string()], subdirs, exclude: qf::DEFAULT_EXCLUDE.into(), ..Def::default() });
            qf::Job::new(def, true).run();
        };
        make("Trips", &d, false);
        make("Coast", &other, false);
        make("All trips", &d, true);
        qf::store_def(Def { name: "Empty".into(), paths: vec![d.display().to_string()], ..Def::default() });
        let at = |place: &str, text: &str| Spec { text: text.into(), scope: In::Index, place: place.into(), ..Spec::default() };
        assert_eq!(find(&at("Trips", "bike"), &dir), ["alps.txt", "city.docx"]);
        // two indexes at once: the best first, a file of both counted once
        let r = run(&at("trips; coast; All trips", "bike"), &dir, &Limits::default()).unwrap();
        assert_eq!(file_name(&r.found[0].path), "coast.txt");
        assert_eq!(names(&r), ["alps.txt", "city.docx", "coast.txt", "notes.md"]);
        // a group; a group and an index; pattern and dates hold for indexes too
        set_group("Everything", &["Trips".to_string(), "Coast".to_string()]);
        set_group("Gone", &["Coast".to_string()]);
        set_group("gone", &[]);
        assert_eq!(load_groups(), [("Everything".to_string(), vec!["Trips".to_string(), "Coast".to_string()])]);
        assert_eq!(find(&at("everything", "bike"), &dir), ["alps.txt", "city.docx", "coast.txt"]);
        assert_eq!(find(&at("Everything; All trips", "mountain & bike"), &dir), ["alps.txt", "city.docx", "coast.txt", "notes.md"]);
        assert_eq!(find(&Spec { pattern: "*.txt".into(), ..at("Everything", "bike") }, &dir), ["alps.txt", "coast.txt"]);
        assert_eq!(find(&Spec { dates: Dates::Before(parse_date("1-1-1990").unwrap()), ..at("Everything", "bike") }, &dir), Vec::<String>::new());
        assert_eq!(find(&at("Everything", ""), &dir).len(), 4, "no words: the files of the indexes");
        // names that are not there, an index never generated
        let err = |place: &str| run(&at(place, "bike"), &dir, &Limits::default()).unwrap_err();
        assert!(err("Trips; Nothing").contains("Nothing") && err("").contains("Name an index") && err("Empty").contains("not been generated"), "{}", err("Empty"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(if c == '\n' { Input::Func(Func::Enter) } else { Input::Char(c) });
        }
    }

    fn func(wp: &mut Wp, f: Func) {
        wp.input(Input::Func(f));
    }

    /// Type over what a prompt suggests (the first letter replaces it).
    fn retype(wp: &mut Wp, s: &str) {
        keys(wp, s);
        func(wp, Func::Enter);
    }

    #[test]
    fn the_search_screen_of_the_5_1_interface() {
        let dir = scratch("ui51");
        let d = sample(&dir);
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        wp.cwd = d.clone();
        // F5, F4: the indexes; 7 the search screen, for the directory on screen
        func(&mut wp, Func::List);
        func(&mut wp, Func::Indent);
        assert!(screen(&wp).contains("7 Find Files"), "{}", screen(&wp));
        keys(&mut wp, "7");
        let s = screen(&wp);
        for want in ["QuickFinder: Find Files", "1 - Search For", "2 - Search In", "Directory", "3 - File Pattern", "*.*", "4 - File Date Range", "All Dates", "5 - Document Component", "Entire Document", "6 - Index Groups", "(none)", "Selection: 0"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        assert_eq!(spec().place, d.display().to_string());
        // the words, the subtree, a pattern, the part
        keys(&mut wp, "1mountain & bike\n");
        keys(&mut wp, "2s\n");
        keys(&mut wp, "3");
        retype(&mut wp, "*.md;*.txt");
        keys(&mut wp, "5t");
        let sp = spec();
        assert_eq!((sp.text.as_str(), sp.scope, sp.pattern.as_str(), sp.part), ("mountain & bike", In::Tree, "*.md; *.txt", Part::Text));
        let s = screen(&wp);
        assert!(s.contains("Subtree") && s.contains("Text Only") && s.contains("*.md; *.txt"), "{s}");
        // Enter searches: the found files in a list of files
        func(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.contains("QuickFinder Subtree: mountain & bike") && s.contains("alps.txt") && s.contains("notes.md") && !s.contains("city.docx"), "{s}");
        func(&mut wp, Func::Cancel);
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        // the dates: a wrong one says so, Between asks twice
        func(&mut wp, Func::List);
        func(&mut wp, Func::Indent);
        keys(&mut wp, "f");
        assert!(screen(&wp).contains("mountain & bike"), "the search as it was left: {}", screen(&wp));
        keys(&mut wp, "4osoon\n");
        assert!(screen(&wp).contains("ERROR: Not a date"), "{}", screen(&wp));
        keys(&mut wp, "4t1-1-1990\n12-31-1990\n");
        assert_eq!(spec().dates, Dates::Between(parse_date("1-1-1990").unwrap(), parse_date("12-31-1990").unwrap()));
        assert!(screen(&wp).contains("Between 01-01-1990 and 12-31-1990"), "{}", screen(&wp));
        func(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("* Not found *"), "{}", screen(&wp));
        keys(&mut wp, "4d");
        assert_eq!(spec().dates, Dates::All);
        // L clears; Cancel goes back to the indexes
        keys(&mut wp, "l");
        assert_eq!(spec(), Spec { place: d.display().to_string(), ..Spec::default() });
        func(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("QuickFinder: Indexes"), "{}", screen(&wp));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_search_box_of_the_6_2_interface_with_indexes_and_groups() {
        let dir = scratch("ui62");
        let d = sample(&dir);
        for (name, p) in [("Trips", d.clone()), ("Sub", d.join("sub"))] {
            let def = qf::store_def(Def { name: name.into(), paths: vec![p.display().to_string()], exclude: qf::DEFAULT_EXCLUDE.into(), ..Def::default() });
            qf::Job::new(def, true).run();
        }
        qf::set_quick("Notes", &d.join("sub").display().to_string());
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.cwd = d.clone();
        let mut g = Grid::new(80, 25, wp.theme.normal);
        // straight to the box (as the macro command and F5, F4 open it)
        wp.push(qf::finder(None, d.clone()));
        let s = screen(&wp);
        for want in ["╔", "QuickFinder Search", "Search For:", "Search In:", "[Directory", "File Pattern:", "File Date Range:", "[All Dates ↕]", "Document Component:", "[Entire Document ↕]", "Index Groups:", "Indexer... F4", "QuickList... F6", " OK ", " Cancel "] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // F4: the indexes, without the 7 of the 5.1 interface; Cancel comes back
        func(&mut wp, Func::Indent);
        let s = screen(&wp);
        assert!(s.contains("QuickFinder File Indexer") && s.contains("Trips") && !s.contains("Find Files"), "{s}");
        func(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("QuickFinder Search"), "{}", screen(&wp));
        // F6: the QuickList, and back
        func(&mut wp, Func::Bold);
        assert!(screen(&wp).contains("Notes"), "{}", screen(&wp));
        func(&mut wp, Func::Cancel);
        // a group of the two indexes; a name that is no index is refused
        keys(&mut wp, "gBoth\nTrips; Nothing\n");
        assert!(screen(&wp).contains("ERROR: There is no index named Nothing") && load_groups().is_empty(), "{}", screen(&wp));
        keys(&mut wp, "gBoth\nTrips; Sub\n");
        assert!(screen(&wp).contains("Both (Trips, Sub)"), "{}", screen(&wp));
        // Search In, Index: the group; the words; OK
        keys(&mut wp, "ii");
        retype(&mut wp, "both");
        keys(&mut wp, "fbike\n");
        let s = screen(&wp);
        assert!(s.contains("[Index") && s.contains("both") && s.contains("bike"), "{s}");
        func(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("alps.txt") && s.contains("city.docx") && s.contains("notes.md") && !s.contains("hills.rtf"), "{s}");
        func(&mut wp, Func::Cancel);
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        // a QuickList entry, summary fields only: nothing; an index that is not there says so
        wp.push(qf::finder(None, d.clone()));
        keys(&mut wp, "iq");
        retype(&mut wp, "Notes");
        keys(&mut wp, "cs");
        assert_eq!((spec().scope, spec().part), (In::Quick, Part::Summary));
        func(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("* Not found *"), "{}", screen(&wp));
        keys(&mut wp, "ii");
        retype(&mut wp, "Nowhere");
        func(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("ERROR: There is no index or group named Nowhere"), "{}", screen(&wp));
        // the mouse: a line of the box is its key
        wp.draw(&mut g);
        func(&mut wp, Func::Cancel);
        assert!(!wp.has_screens());
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn operators_setup_redo_results_and_update_index_in_the_6_2_box() {
        let dir = scratch("ops62");
        let d = sample(&dir);
        let def = qf::store_def(Def { name: "Trips".into(), paths: vec![d.display().to_string()], subdirs: true, exclude: qf::DEFAULT_EXCLUDE.into(), ..Def::default() });
        qf::store_def(Def { name: "By hand".into(), paths: vec![d.join("sub").display().to_string()], manual: true, ..Def::default() });
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.cwd = d.clone();
        wp.push(qf::finder(None, d.clone()));
        change(|s| *s = Spec { place: d.display().to_string(), ..Spec::default() });
        let s = screen(&wp);
        for want in ["Setup... Shft+F1", "Indexer... F4", "File List... F5", "Clear", "Redo", "Operators... F2", "Update Index", "QuickList... F6"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // F2: the Operators box; 4 Closeness of Words, Sentence, Insert
        func(&mut wp, Func::SearchFwd);
        let s = screen(&wp);
        for want in ["QuickFinder Operators", "1. Operators", "2. Document Component", "3. Case Sensitivity", "4. Closeness of Words", "Followed By", "Match Multiple Characters", "Syntax", "&", "Insert", "Cancel"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "4");
        for _ in 0..4 {
            func(&mut wp, Func::Down);
        }
        assert!(screen(&wp).contains("/Sentence"), "{}", screen(&wp));
        func(&mut wp, Func::Enter);
        // back in Search For, the words typed behind the operator
        keys(&mut wp, "mountain bike\n");
        assert_eq!(spec().text, "/Sentence mountain bike");
        // Phrase: the cursor between the quotation marks
        func(&mut wp, Func::SearchFwd);
        keys(&mut wp, "4");
        func(&mut wp, Func::End);
        assert!(screen(&wp).contains("Phrase"), "{}", screen(&wp));
        keys(&mut wp, "i");
        keys(&mut wp, "mountain first\n");
        assert_eq!(spec().text, "/Sentence mountain bike \"mountain first\"");
        // Cancel in the box puts nothing in
        func(&mut wp, Func::SearchFwd);
        func(&mut wp, Func::Cancel);
        assert_eq!(spec().text, "/Sentence mountain bike \"mountain first\"");
        // the subtree, read file by file: the sentence and the phrase
        keys(&mut wp, "is\n");
        func(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("notes.md") && !s.contains("alps.txt"), "{s}");
        func(&mut wp, Func::Cancel);
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        // Redo shows the last results again
        wp.push(qf::finder(None, d.clone()));
        keys(&mut wp, "r");
        assert!(screen(&wp).contains("notes.md"), "{}", screen(&wp));
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        // Search In Search Results: only the files found last
        wp.push(qf::finder(None, d.clone()));
        change(|s| s.text = "mountain".into());
        keys(&mut wp, "ie");
        assert!(screen(&wp).contains("[Search Results"), "{}", screen(&wp));
        assert_eq!(names(&run(&spec(), &d, &Limits::default()).unwrap()), ["notes.md"]);
        // Setup: Documents Only, Add Matching Files to Search Results
        func(&mut wp, Func::Setup);
        let s = screen(&wp);
        for want in ["QuickFinder Search Setup", "Previous Results Levels:", "Documents Only:", "Document Summary:", "Add Matching Files to Search Results:"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "5y");
        keys(&mut wp, "2y");
        assert!(spec().add && spec().docs_only);
        func(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("QuickFinder Search"), "{}", screen(&wp));
        // with Add Matching Files the found ones join the last ones
        change(|s| {
            s.scope = In::Dir;
            s.place = d.display().to_string();
            s.text = "tram".into();
        });
        func(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("city.docx") && s.contains("notes.md"), "{s}");
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        // no words, Documents Only off: the picture is listed too
        let r = run(&Spec { scope: In::Dir, place: d.display().to_string(), docs_only: false, ..Spec::default() }, &d, &Limits::default()).unwrap();
        assert!(names(&r).contains(&"picture.png".to_string()));
        let r = run(&Spec { scope: In::Dir, place: d.display().to_string(), docs_only: true, ..Spec::default() }, &d, &Limits::default()).unwrap();
        assert_eq!(names(&r), ["alps.txt", "city.docx", "hills.rtf"]);
        // Update Index: every index but the manual one
        wp.push(qf::finder(None, d.clone()));
        keys(&mut wp, "u");
        crate::pump(&mut wp);
        let s = screen(&wp);
        assert!(s.contains("QuickFinder Search") && s.contains("Index Trips: 4 files"), "{s}");
        assert!(qf::load_defs().0.iter().find(|x| x.name == "By hand").unwrap().built == 0);
        assert!(qf::load_defs().0.iter().find(|x| x.name == def.name).unwrap().built > 0);
        // the index answers the sentence too
        let at = Spec { text: "/Sentence mountain bike".into(), scope: In::Index, place: "Trips".into(), ..Spec::default() };
        assert_eq!(names(&run(&at, &d, &Limits::default()).unwrap()), ["alps.txt", "city.docx", "notes.md"]);
        let at = Spec { text: "/Sentence bike later".into(), ..at };
        assert_eq!(names(&run(&at, &d, &Limits::default()).unwrap()), ["notes.md"]);
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn search_setup_results_levels_and_summary_fields() {
        let dir = scratch("setup62");
        let d = dir.join("docs");
        let mut a = Document::from_text("The boats lie in the harbour.");
        a.summary = Summary { author: "Maria".into(), subject: "Boats".into(), ..Summary::default() };
        crate::fileio::save(&d.join("a.wpd"), &a).unwrap();
        let mut b = Document::from_text("A harbour without boats.");
        b.summary = Summary { author: "Accounts".into(), ..Summary::default() };
        crate::fileio::save(&d.join("b.wpd"), &b).unwrap();
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.cwd = d.clone();
        wp.push(qf::finder(None, d.clone()));
        // Setup: 1 to 5 as in 6.2, Previous Results Levels 3 to start with
        func(&mut wp, Func::Setup);
        let s = screen(&wp);
        for want in ["QuickFinder Search Setup", "1. Previous Results Levels:", "2. Documents Only:", "3. Document Summary:", "4. Default Document Summary:", "5. Add Matching Files to Search Results:"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        assert_eq!(spec().levels, 3);
        keys(&mut wp, "112\n");
        assert!(screen(&wp).contains("Invalid results levels value (must be 1-9)") && spec().levels == 3, "{}", screen(&wp));
        keys(&mut wp, "12\n3y");
        assert!(spec().levels == 2 && spec().summary);
        func(&mut wp, Func::Exit);
        // the box has the summary fields now; 7 opens them, in alphabetical order
        let s = screen(&wp);
        assert!(s.contains("Document Summary Fields:  (none)"), "{s}");
        keys(&mut wp, "7");
        let s = screen(&wp);
        assert!(s.contains("Document Summary Fields") && s.contains("1. Abstract:") && s.contains("3. Author:"), "{s}");
        keys(&mut wp, "3Maria\n");
        func(&mut wp, Func::Exit);
        assert_eq!(spec().fields, [("/Author".to_string(), "Maria".to_string())]);
        assert!(screen(&wp).contains("Author: Maria"), "{}", screen(&wp));
        // the words and the field: only the document of Maria
        change(|s| s.text = "harbour".into());
        func(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("a.wpd") && !s.contains("b.wpd"), "{s}");
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        // Clear empties the fields, not the setup
        wp.push(qf::finder(None, d.clone()));
        keys(&mut wp, "l");
        assert!(spec().fields.is_empty() && spec().summary && spec().levels == 2);
        // two more searches: two lists kept (Previous Results Levels 2)
        for w in ["harbour", "boats & lie"] {
            change(|s| s.text = w.into());
            func(&mut wp, Func::Exit);
            func(&mut wp, Func::Cancel);
            wp.push(qf::finder(None, d.clone()));
        }
        assert_eq!(LAST.with(|l| l.borrow().len()), 2);
        // Redo: which of them, the newest first
        keys(&mut wp, "r");
        let s = screen(&wp);
        assert!(s.contains("Redo") && s.contains("1. QuickFinder Directory: boats & lie") && s.contains("2. QuickFinder Directory: harbour"), "{s}");
        func(&mut wp, Func::Down);
        func(&mut wp, Func::Enter);
        let s = screen(&wp);
        assert!(s.contains("a.wpd") && s.contains("b.wpd"), "{s}");
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        // Default Document Summary: the fields in the order of the summary
        wp.push(qf::finder(None, d.clone()));
        func(&mut wp, Func::Setup);
        keys(&mut wp, "4y");
        func(&mut wp, Func::Exit);
        keys(&mut wp, "7");
        assert!(screen(&wp).contains("1. Descriptive Name:") && screen(&wp).contains("3. Author:"), "{}", screen(&wp));
        while wp.has_screens() {
            func(&mut wp, Func::Cancel);
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The search box and Redo (the searches made before) on screens too
    /// narrow for them: drawn without a panic (a width under 7 columns
    /// used to wrap round to a huge number).
    #[test]
    fn search_box_and_redo_on_tiny_screens() {
        let dir = scratch("tiny");
        crate::dlg::set(true);
        LAST.with(|l| *l.borrow_mut() = vec![("alps".into(), vec![(dir.join("a.txt"), 1)]), ("bike".into(), vec![])]);
        for (c, r) in [(30, 8), (16, 6), (12, 4), (8, 3), (1, 1)] {
            let mut wp = Wp::new(80, 25);
            wp.settings.interface = "62".into();
            wp.push(open(None, dir.clone()));
            wp.push(Box::new(Results { sel: 1, focus: crate::dlg::Focus::new(0) }));
            wp.resize(c, r);
            let mut g = Grid::new(c, r, wp.theme.normal);
            wp.draw(&mut g);
            wp.screens.pop();
            wp.draw(&mut g);
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
