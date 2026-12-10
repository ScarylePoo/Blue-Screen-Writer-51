//! The heart of QuickFinder: how a document becomes words with their
//! places (and the places where its lines, sentences, paragraphs, pages,
//! merge fields and records begin), how an index is kept on disk, and how
//! a search with the operators of 6.2 is answered from it.
//!
//! The places of a document are counted in words.  The text comes first,
//! then headers, footers and notes, then the eight fields of the document
//! summary; the words of the file name stand apart from `NAME_BASE` on
//! (they are taken from the path when a search runs).

use crate::doc::{Code, Document, El};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Words of one file that are indexed, and the letters kept of one word.
pub const MAX_TOKENS: u32 = 2_000_000;
const MAX_WORD: usize = 40;
/// Positions of words in a file name start here.
pub const NAME_BASE: u32 = 1 << 30;
/// The index files of 2.0.5 (no levels, no parts) and of now.
const MAGIC1: &[u8; 8] = b"BSW51QF\x01";
const MAGIC: &[u8; 8] = b"BSW51QF\x02";
/// A first page without a page break in it: about this many letters.
const FIRST_PAGE: usize = 3000;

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

/// A word in lower case and without accents.
pub fn folded(w: &str) -> String {
    let mut s = String::with_capacity(w.len());
    for c in w.chars() {
        fold(c, &mut s);
    }
    s
}

/// Chinese, Japanese and Korean text has no spaces: every sign is a word.
fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0x20000..=0x2FFFF)
}

/// Combining accents and soft hyphens neither end a word nor belong to it.
fn is_joiner(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{ad}' | '\u{200b}'..='\u{200d}')
}

/// Call `f` with every word of a text, folded (or as written).  `keep`
/// names characters that count as letters besides the real ones (the
/// wildcards of a search).
fn each_word_with(text: &str, keep: &str, fold_it: bool, mut f: impl FnMut(&str)) {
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
                if fold_it {
                    fold(c, &mut w);
                } else {
                    w.push(c);
                }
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
    each_word_with(text, "", true, |w| v.push(w.to_string()));
    v
}

fn tokenize_raw(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    each_word_with(text, "", false, |w| v.push(w.to_string()));
    v
}

pub type Words = HashMap<String, Vec<u32>>;

// ------------------------------------------------- levels and parts

/// Index Level: the smallest unit an index can narrow a search to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Level {
    Line,
    #[default]
    Sentence,
    Paragraph,
    Page,
    HardPage,
    Document,
}

pub const LEVELS: [Level; 6] = [Level::Line, Level::Sentence, Level::Paragraph, Level::Page, Level::HardPage, Level::Document];
pub const LEVEL_NAMES: [&str; 6] = ["Line", "Sentence", "Paragraph", "Page", "Hard Page", "Document"];

impl Level {
    pub fn name(self) -> &'static str {
        LEVEL_NAMES[self as usize]
    }
    /// The name in the list of definitions (`hardpage`).
    pub fn key(self) -> String {
        self.name().replace(' ', "").to_lowercase()
    }
    pub fn parse(s: &str) -> Option<Level> {
        LEVELS.into_iter().find(|l| l.key() == s.trim().replace(' ', "").to_lowercase())
    }
    /// Line and Page need the document laid out as it prints.
    pub fn lays_out(self) -> bool {
        matches!(self, Level::Line | Level::Page)
    }
}

/// What an index takes of every document (Index Options).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Content {
    Entire,
    #[default]
    EntireSummary,
    Text,
    Summary,
    Filename,
}

pub const CONTENTS: [Content; 5] = [Content::Entire, Content::EntireSummary, Content::Text, Content::Summary, Content::Filename];
pub const CONTENT_NAMES: [&str; 5] = ["Entire Document", "Entire Document: Summary Fields", "Text Only", "Summary Fields Only", "Filename Only"];
const CONTENT_KEYS: [&str; 5] = ["entire", "entire+summary", "text", "summary", "filename"];

impl Content {
    pub fn name(self) -> &'static str {
        CONTENT_NAMES[self as usize]
    }
    pub fn key(self) -> &'static str {
        CONTENT_KEYS[self as usize]
    }
    pub fn parse(s: &str) -> Option<Content> {
        CONTENT_KEYS.iter().position(|k| *k == s.trim()).map(|k| CONTENTS[k])
    }
    fn text(self) -> bool {
        matches!(self, Content::Entire | Content::EntireSummary | Content::Text)
    }
    fn extras(self) -> bool {
        matches!(self, Content::Entire | Content::EntireSummary)
    }
    fn summary(self) -> bool {
        matches!(self, Content::EntireSummary | Content::Summary)
    }
}

/// The kinds of units whose beginnings are recorded.
const K_LINE: usize = 0;
const K_SENT: usize = 1;
const K_PARA: usize = 2;
const K_PAGE: usize = 3;
const K_HPG: usize = 4;
const K_FIELD: usize = 5;
const K_REC: usize = 6;
const KINDS: usize = 7;
const ALL_KINDS: [usize; KINDS] = [K_LINE, K_SENT, K_PARA, K_PAGE, K_HPG, K_FIELD, K_REC];

/// Closeness of Words: the unit within which the words must stand together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Line,
    Sentence,
    Paragraph,
    Page,
    HardPage,
    Field,
    Record,
    Document,
}

impl Unit {
    fn kind(self) -> Option<usize> {
        match self {
            Unit::Line => Some(K_LINE),
            Unit::Sentence => Some(K_SENT),
            Unit::Paragraph => Some(K_PARA),
            Unit::Page => Some(K_PAGE),
            Unit::HardPage => Some(K_HPG),
            Unit::Field => Some(K_FIELD),
            Unit::Record => Some(K_REC),
            Unit::Document => None,
        }
    }
    /// The index level the unit needs (None: any index has it).
    pub fn level(self) -> Option<Level> {
        match self {
            Unit::Line => Some(Level::Line),
            Unit::Sentence => Some(Level::Sentence),
            Unit::Paragraph => Some(Level::Paragraph),
            Unit::Page => Some(Level::Page),
            Unit::HardPage => Some(Level::HardPage),
            _ => None,
        }
    }
    pub fn syntax(self) -> &'static str {
        ["/Line", "/Sentence", "/Paragraph", "/Page", "/HardPage", "/Field", "/Record", "/Document"][self as usize]
    }
}

/// Document Component of a search: the part the words are looked for in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Entire,
    Text,
    FirstPage,
    Summary,
    /// One field of the summary (`summary62::FIELDS`).
    Field(u8),
    Filename,
}

/// What a document has besides its words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meta {
    /// Where the parts end: the text, then headers, footers and notes,
    /// then each of the eight summary fields.
    pub parts: [u32; 10],
    /// Where the first page ends (in the text).
    pub first_page: u32,
    /// For each kind of unit that was recorded, the places where a new one begins.
    pub units: [Option<Vec<u32>>; KINDS],
}

impl Meta {
    /// An index of 2.0.5: all words are text, no units.
    fn whole(n: u32) -> Meta {
        Meta { parts: [n; 10], first_page: n, units: Default::default() }
    }
}

/// How a document is taken apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opts {
    pub level: Level,
    pub content: Content,
    /// Words of digits only are indexed too.
    pub numbers: bool,
    /// Lower case, accents taken off (an index); false: as written (a
    /// search that reads the file itself and may need the exact letters).
    pub fold: bool,
}

impl Default for Opts {
    fn default() -> Opts {
        Opts { level: Level::default(), content: Content::default(), numbers: true, fold: true }
    }
}

/// Goes through a document letter by letter.
struct Walker {
    fold: bool,
    numbers: bool,
    words: Words,
    n: u32,
    w: String,
    wl: usize,
    /// A sentence may end at the next blank (after . ! ?).
    pend: bool,
    units: [Vec<u32>; KINDS],
    merge: bool,
    chars: usize,
    count_chars: bool,
    first_page: Option<u32>,
}

impl Walker {
    fn new(o: &Opts) -> Walker {
        Walker { fold: o.fold, numbers: o.numbers, words: Words::new(), n: 0, w: String::new(), wl: 0, pend: false, units: Default::default(), merge: false, chars: 0, count_chars: false, first_page: None }
    }

    fn word(&mut self, w: &str) {
        if self.n >= MAX_TOKENS {
            return;
        }
        if self.numbers || !w.chars().all(char::is_numeric) {
            match self.words.get_mut(w) {
                Some(v) => v.push(self.n),
                None => {
                    self.words.insert(w.to_string(), vec![self.n]);
                }
            }
        }
        self.n += 1;
    }

    fn flush(&mut self) {
        if !self.w.is_empty() {
            let w = std::mem::take(&mut self.w);
            self.word(&w);
            self.w = w;
            self.w.clear();
            self.wl = 0;
        }
    }

    /// New units of these kinds begin here (a word being read still
    /// belongs to the one before).
    fn mark(&mut self, kinds: &[usize]) {
        let at = self.n + u32::from(!self.w.is_empty());
        for &k in kinds {
            let v = &mut self.units[k];
            if at > 0 && v.last().is_none_or(|&l| l < at) {
                v.push(at);
            }
        }
    }

    fn ch(&mut self, c: char) {
        if is_joiner(c) {
            return;
        }
        if is_cjk(c) {
            self.flush();
            self.pend = false;
            self.word(c.encode_utf8(&mut [0; 4]));
        } else if c.is_alphanumeric() {
            self.pend = false;
            if self.wl < MAX_WORD {
                if self.fold {
                    fold(c, &mut self.w);
                } else {
                    self.w.push(c);
                }
                self.wl += 1;
            }
        } else {
            self.flush();
            match c {
                '.' | '!' | '?' | '…' => self.pend = true,
                '。' | '！' | '？' => {
                    self.pend = false;
                    self.mark(&[K_SENT]);
                }
                '"' | '\'' | ')' | ']' | '»' | '«' | '\u{201d}' | '\u{2019}' | '\u{201c}' => {}
                c if c.is_whitespace() => {
                    if self.pend {
                        self.pend = false;
                        self.mark(&[K_SENT]);
                    }
                }
                _ => self.pend = false,
            }
        }
        self.chars += 1;
        if self.count_chars && self.first_page.is_none() && self.chars >= FIRST_PAGE {
            self.first_page = Some(self.n);
        }
    }

    /// A new part of the document: no unit goes on across it.
    fn section(&mut self) {
        self.flush();
        self.pend = false;
        self.mark(&ALL_KINDS);
    }

    /// A paragraph ends (a hard return; without the layout also a line).
    fn paragraph(&mut self, lines: bool) {
        self.flush();
        self.pend = false;
        self.mark(&[K_PARA, K_SENT]);
        if !lines {
            self.mark(&[K_LINE]);
        }
    }

    fn walk<'a>(&mut self, els: &'a [El], lines: Option<&[(usize, u32)]>, extras: &mut Vec<&'a [El]>) {
        let (mut li, mut page) = (0, lines.and_then(|l| l.first()).map(|l| l.1));
        for (i, e) in els.iter().enumerate() {
            if let Some(ls) = lines {
                while li < ls.len() && ls[li].0 <= i {
                    if li > 0 {
                        self.mark(&[K_LINE]);
                        if Some(ls[li].1) != page {
                            self.mark(&[K_PAGE]);
                            if self.first_page.is_none() {
                                self.first_page = Some(self.n + u32::from(!self.w.is_empty()));
                            }
                        }
                    }
                    page = Some(ls[li].1);
                    li += 1;
                }
            }
            match e {
                El::Ch(c) => self.ch(*c),
                El::Code(c) => match c {
                    Code::HRt => self.paragraph(lines.is_some()),
                    Code::HPg => {
                        self.paragraph(lines.is_some());
                        self.mark(&[K_HPG]);
                        if lines.is_none() {
                            self.mark(&[K_PAGE]);
                            if self.first_page.is_none() {
                                self.first_page = Some(self.n);
                            }
                        }
                    }
                    Code::Cell | Code::Row | Code::TblOff | Code::TblDef { .. } => self.paragraph(lines.is_some()),
                    Code::Tab | Code::Indent | Code::DblIndent | Code::HardSpace => self.ch(' '),
                    Code::HardHyphen => self.ch('-'),
                    Code::Merge(m) => {
                        let m: String = m.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_uppercase();
                        if m == "ENDFIELD" {
                            self.flush();
                            self.mark(&[K_FIELD]);
                            self.merge = true;
                        } else if m == "ENDRECORD" {
                            self.flush();
                            self.mark(&[K_FIELD, K_REC]);
                            self.merge = true;
                        }
                    }
                    Code::Note { els, .. } | Code::HeadFoot { els, .. } => extras.push(els),
                    _ => {}
                },
            }
        }
        self.flush();
        self.pend = false;
    }
}

/// The lines of a document as it prints: (first element, page).
fn print_lines(d: &Document) -> Vec<(usize, u32)> {
    // one set of font widths per thread: reading the fonts for every
    // document would cost more than the layout itself
    thread_local! {
        static METRICS: crate::fonts::TtfMetrics = crate::fonts::TtfMetrics::new();
    }
    let l = METRICS.with(|m| crate::layout::layout(d, m));
    l.lines.iter().map(|l| (l.start, l.page)).collect()
}

/// A document taken apart: its words with their places, and where its
/// parts end and its units begin.
pub fn analyze(d: &Document, o: &Opts) -> (Words, Meta) {
    let mut w = Walker::new(o);
    let mut meta = Meta::default();
    let mut extras: Vec<&[El]> = Vec::new();
    if o.content.text() {
        let lines = if o.level.lays_out() { Some(print_lines(d)) } else { None };
        w.count_chars = lines.is_none();
        w.walk(&d.els, lines.as_deref(), &mut extras);
    }
    meta.parts[0] = w.n;
    meta.first_page = w.first_page.unwrap_or(w.n).min(w.n);
    w.count_chars = false;
    if o.content.extras() {
        let mut inner = Vec::new();
        for els in extras {
            w.section();
            w.walk(els, None, &mut inner);
        }
        // (a note inside a header: once more, no deeper)
        let mut none = Vec::new();
        for els in inner {
            w.section();
            w.walk(els, None, &mut none);
        }
    }
    meta.parts[1] = w.n;
    for k in 0..8 {
        let f = crate::summary62::field(&d.summary, k);
        if o.content.summary() && !f.trim().is_empty() {
            w.section();
            for c in f.chars() {
                if c == '\n' {
                    w.paragraph(false);
                } else {
                    w.ch(c);
                }
            }
            w.flush();
        }
        meta.parts[2 + k] = w.n;
    }
    // what the level asks for (and the merge fields when there are any)
    for (k, v) in std::mem::take(&mut w.units).into_iter().enumerate() {
        let keep = match k {
            K_FIELD | K_REC => w.merge,
            _ => [Level::Line, Level::Sentence, Level::Paragraph, Level::Page, Level::HardPage][k] >= o.level && o.level != Level::Document,
        };
        if keep {
            meta.units[k] = Some(v);
        }
    }
    (w.words, meta)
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

fn put_list(v: &mut Vec<u8>, l: &[u32]) {
    put(v, l.len() as u64);
    let mut last = 0;
    for &p in l {
        put(v, u64::from(p.wrapping_sub(last)));
        last = p;
    }
}

fn get_list(b: &[u8], at: &mut usize) -> Option<Vec<u32>> {
    let n = get(b, at)? as usize;
    let mut v = Vec::with_capacity(n.min(1 << 20));
    let mut p = 0u32;
    for _ in 0..n {
        p = p.wrapping_add(get(b, at)? as u32);
        v.push(p);
    }
    Some(v)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileRec {
    pub path: PathBuf,
    pub size: u64,
    /// Seconds since 1970.
    pub mtime: u64,
    /// Words in the file.
    pub tokens: u32,
    /// False: the file could not be read, or is no document (remembered,
    /// so that an update does not try it again until it changes).
    pub ok: bool,
    pub meta: Meta,
}

/// What an index was generated with: a change means it is generated anew.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Made {
    pub level: Level,
    pub content: Content,
    pub numbers: bool,
    pub docs_only: bool,
}

/// The files of an index and, for every word, a packed list of
/// (file number, how often, the places as differences).
#[derive(Default)]
pub struct Index {
    pub files: Vec<FileRec>,
    pub words: BTreeMap<String, Vec<u8>>,
    /// None: an index of an older version (no units, no parts).
    pub made: Option<Made>,
    /// The words stand as written (one file read for a search), not folded.
    pub raw: bool,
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
    pub fn add(&mut self, rec: FileRec, words: Words) {
        let id = self.files.len() as u32;
        self.files.push(rec);
        for (w, pos) in words {
            pack(self.words.entry(w).or_default(), id, &pos);
        }
    }

    /// One document as an index of its own (a search without an index
    /// reads file by file); the words as written.
    pub fn of_one(mut rec: FileRec, d: &Document, o: &Opts) -> Index {
        let (words, meta) = analyze(d, o);
        rec.tokens = meta.parts[9];
        rec.meta = meta;
        rec.ok = true;
        let mut ix = Index { raw: !o.fold, made: Some(Made { level: o.level, content: o.content, numbers: o.numbers, docs_only: false }), ..Index::default() };
        ix.add(rec, words);
        ix
    }

    /// Drop the files not marked in `keep`; the others are renumbered.
    pub fn retain(&mut self, keep: &[bool]) {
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
            let m = self.made.unwrap_or(Made { level: Level::Document, content: Content::EntireSummary, numbers: true, docs_only: false });
            b.extend_from_slice(&[m.level as u8, m.content as u8, u8::from(m.numbers) | u8::from(m.docs_only) << 1]);
            put(&mut b, self.files.len() as u64);
            for f in &self.files {
                put_str(&mut b, &f.path.to_string_lossy());
                put(&mut b, f.size);
                put(&mut b, f.mtime);
                put(&mut b, u64::from(f.tokens));
                b.push(u8::from(f.ok));
                put(&mut b, u64::from(f.meta.first_page));
                for p in f.meta.parts {
                    put(&mut b, u64::from(p));
                }
                let has = f.meta.units.iter().enumerate().fold(0u8, |h, (k, u)| h | (u8::from(u.is_some()) << k));
                b.push(has);
                for u in f.meta.units.iter().flatten() {
                    put_list(&mut b, u);
                }
                if b.len() > 1 << 16 {
                    w.write_all(&b)?;
                    b.clear();
                }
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
        let old = b.starts_with(MAGIC1);
        if !old && !b.starts_with(MAGIC) {
            return None;
        }
        let mut at = MAGIC.len();
        let mut ix = Index::default();
        if !old {
            let h = b.get(at..at + 3)?;
            at += 3;
            ix.made = Some(Made { level: *LEVELS.get(h[0] as usize)?, content: *CONTENTS.get(h[1] as usize)?, numbers: h[2] & 1 != 0, docs_only: h[2] & 2 != 0 });
        }
        for _ in 0..get(b, &mut at)? {
            let path = PathBuf::from(get_str(b, &mut at)?);
            let (size, mtime, tokens) = (get(b, &mut at)?, get(b, &mut at)?, get(b, &mut at)? as u32);
            let ok = *b.get(at)? != 0;
            at += 1;
            let meta = if old {
                Meta::whole(tokens)
            } else {
                let mut m = Meta { first_page: get(b, &mut at)? as u32, ..Meta::default() };
                for p in m.parts.iter_mut() {
                    *p = get(b, &mut at)? as u32;
                }
                let has = *b.get(at)?;
                at += 1;
                for k in 0..KINDS {
                    if has & (1 << k) != 0 {
                        m.units[k] = Some(get_list(b, &mut at)?);
                    }
                }
                m
            };
            ix.files.push(FileRec { path, size, mtime, tokens, ok, meta });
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

/// No document: a program, a picture, an archive (by its name), or a file
/// of bytes no loader knows.
pub fn no_document(p: &Path, exclude: &str) -> bool {
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if exclude.split(';').map(str::trim).any(|x| !x.is_empty() && crate::filelist::wild_match(x, &name)) {
        return true;
    }
    use std::io::Read;
    let mut head = [0u8; 512];
    let n = match std::fs::File::open(p).and_then(|mut f| f.read(&mut head)) {
        Ok(n) => n,
        Err(_) => return true,
    };
    let h = &head[..n];
    let known = [&b"\xFFWPC"[..], b"PK\x03\x04", b"{\\rtf", b"\xD0\xCF\x11\xE0", b"\xFF\xFE", b"\xFE\xFF"].iter().any(|m| h.starts_with(m));
    !known && h.contains(&0)
}

// ------------------------------------------------------------ the search

/// A search: words and phrases joined by the operators.
#[derive(Clone, Debug, PartialEq)]
pub enum Q {
    /// One word, or several that must follow each other; `*` and `?`
    /// stand for any letters / one letter.  Folded.
    Phrase(Vec<String>),
    /// The same with upper and lower case and accents as typed (/Case).
    Exact(Vec<String>),
    And(Vec<Q>),
    Or(Vec<Q>),
    Not(Box<Q>),
    /// The first somewhere before the second.
    Then(Box<Q>, Box<Q>),
    /// Within one line, sentence, paragraph, ... (Closeness of Words).
    Unit(Unit, Box<Q>),
    /// Within so many words.
    Within(u32, Box<Q>),
    /// In one part of the document (Document Component).
    Part(Scope, Box<Q>),
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Phrase(Vec<String>, bool),
    And,
    Or,
    Not,
    Then,
    Open,
    Close,
    Wrap(Wrap),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wrap {
    Unit(Unit),
    Within(u32),
    Part(Scope),
}

/// The operators that begin with `/`, as the Operators box inserts them.
fn operator(name: &str) -> Result<Option<Wrap>, String> {
    let n = name.to_lowercase();
    if let Ok(k) = n.parse::<u32>() {
        return Ok(Some(Wrap::Within(k.max(1))));
    }
    let w = match n.as_str() {
        "entire" => Wrap::Part(Scope::Entire),
        "text_only" | "text" => Wrap::Part(Scope::Text),
        "firstpage" | "first_page" => Wrap::Part(Scope::FirstPage),
        "summary" => Wrap::Part(Scope::Summary),
        "filename" => Wrap::Part(Scope::Filename),
        "document" => Wrap::Unit(Unit::Document),
        "hardpage" => Wrap::Unit(Unit::HardPage),
        "page" => Wrap::Unit(Unit::Page),
        "paragraph" => Wrap::Unit(Unit::Paragraph),
        "sentence" => Wrap::Unit(Unit::Sentence),
        "line" => Wrap::Unit(Unit::Line),
        "field" => Wrap::Unit(Unit::Field),
        "record" => Wrap::Unit(Unit::Record),
        "case" | "nocase" => return Ok(None),
        _ => match crate::summary62::FIELDS.iter().position(|f| f.replace(' ', "_").to_lowercase() == n) {
            Some(k) => Wrap::Part(Scope::Field(k as u8)),
            None => return Err(format!("There is no operator /{name}")),
        },
    };
    Ok(Some(w))
}

fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let c: Vec<char> = s.chars().collect();
    let (mut out, mut k, mut exact) = (Vec::new(), 0, false);
    let words = |t: &str, exact: bool| {
        let mut v = Vec::new();
        each_word_with(t, "*?", !exact, |w| v.push(w.to_string()));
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
            '/' if at_start && c.get(k + 1).is_some_and(|c| c.is_alphanumeric()) => {
                let mut end = k + 1;
                while end < c.len() && (c[end].is_alphanumeric() || c[end] == '_') {
                    end += 1;
                }
                let name: String = c[k + 1..end].iter().collect();
                match operator(&name)? {
                    Some(w) => out.push(Tok::Wrap(w)),
                    None => exact = name.eq_ignore_ascii_case("case"),
                }
                k = end;
            }
            '.' if c.get(k + 1) == Some(&'.') => {
                out.push(Tok::Then);
                k += 2;
            }
            '"' | '\u{201c}' | '\u{201d}' => {
                let end = (k + 1..c.len()).find(|&e| matches!(c[e], '"' | '\u{201c}' | '\u{201d}')).ok_or("A quotation mark is missing")?;
                let w = words(&c[k + 1..end].iter().collect::<String>(), exact);
                if !w.is_empty() {
                    out.push(Tok::Phrase(w, exact));
                }
                k = end + 1;
            }
            _ => {
                let mut end = k;
                while end < c.len() && !c[end].is_whitespace() && !matches!(c[end], '&' | '|' | '!' | '(' | ')' | '"') && !(c[end] == '.' && c.get(end + 1) == Some(&'.')) {
                    end += 1;
                }
                // "well-known" typed without quotes: the words next to each other
                let w = words(&c[k..end].iter().collect::<String>(), exact);
                if !w.is_empty() {
                    out.push(Tok::Phrase(w, exact));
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
    /// Inside a Document Component operator: the next one ends it.
    in_part: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.k)
    }
    /// The operator `op` follows, then another Document Component: it ends this one.
    fn part_ends(&self, op: &Tok) -> bool {
        self.in_part > 0 && matches!(self.t.get(self.k + usize::from(self.peek() == Some(op))), Some(Tok::Wrap(Wrap::Part(_))))
    }
    fn or(&mut self) -> Result<Q, String> {
        let mut v = vec![self.and()?];
        while self.peek() == Some(&Tok::Or) && !self.part_ends(&Tok::Or) {
            self.k += 1;
            v.push(self.and()?);
        }
        Ok(if v.len() == 1 { v.pop().unwrap() } else { Q::Or(v) })
    }
    fn and(&mut self) -> Result<Q, String> {
        let mut v = vec![self.not()?];
        loop {
            if self.part_ends(&Tok::And) {
                break;
            }
            match self.peek() {
                Some(Tok::And) => self.k += 1,
                Some(Tok::Phrase(..) | Tok::Not | Tok::Open | Tok::Wrap(_)) => {}
                _ => break,
            }
            v.push(self.not()?);
        }
        Ok(if v.len() == 1 { v.pop().unwrap() } else { Q::And(v) })
    }
    fn not(&mut self) -> Result<Q, String> {
        match self.peek() {
            Some(Tok::Not) => {
                self.k += 1;
                return Ok(Q::Not(Box::new(self.not()?)));
            }
            // an operator before the words: for everything up to the end of the group
            Some(&Tok::Wrap(w)) => {
                self.k += 1;
                let part = matches!(w, Wrap::Part(_));
                self.in_part += usize::from(part);
                let q = self.or();
                self.in_part -= usize::from(part);
                let q = Box::new(q?);
                return Ok(match w {
                    Wrap::Unit(u) => Q::Unit(u, q),
                    Wrap::Within(n) => Q::Within(n, q),
                    Wrap::Part(s) => Q::Part(s, q),
                });
            }
            _ => {}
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
            Some(Tok::Phrase(w, false)) => Ok(Q::Phrase(w.clone())),
            Some(Tok::Phrase(w, true)) => Ok(Q::Exact(w.clone())),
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
/// `"mountain bike"`, `mount*`, `t?n`, `first .. second`, `( )`, and the
/// operators with `/` before the words they are for: `/Sentence`,
/// `/Paragraph`, `/5` (within five words), `/Text_Only`, `/Summary`,
/// `/Author`, `/Case`, ...  A space between two words means `&`.
pub fn parse_query(s: &str) -> Result<Q, String> {
    let t = lex(s)?;
    if !t.iter().any(|t| matches!(t, Tok::Phrase(..))) {
        return Err("Nothing to search for".into());
    }
    let mut p = Parser { t, k: 0, in_part: 0 };
    let q = p.or()?;
    match p.peek() {
        None => Ok(q),
        Some(Tok::Close) => Err("An opening parenthesis is missing".into()),
        Some(_) => Err("A word is missing next to an operator".into()),
    }
}

impl Q {
    /// True for a file without any of the words (`!bike`).
    fn matches_empty(&self) -> bool {
        match self {
            Q::Phrase(_) | Q::Exact(_) | Q::Then(..) => false,
            Q::And(v) => v.iter().all(Q::matches_empty),
            Q::Or(v) => v.iter().any(Q::matches_empty),
            Q::Not(q) => !q.matches_empty(),
            Q::Unit(_, q) | Q::Within(_, q) | Q::Part(_, q) => q.matches_empty(),
        }
    }

    fn leaves<'a>(&'a self, out: &mut Vec<(&'a [String], bool)>) {
        match self {
            Q::Phrase(w) => out.push((w, false)),
            Q::Exact(w) => out.push((w, true)),
            Q::And(v) | Q::Or(v) => v.iter().for_each(|q| q.leaves(out)),
            Q::Not(q) | Q::Unit(_, q) | Q::Within(_, q) | Q::Part(_, q) => q.leaves(out),
            Q::Then(a, b) => {
                a.leaves(out);
                b.leaves(out);
            }
        }
    }

    /// Upper and lower case count somewhere (/Case).
    pub fn has_exact(&self) -> bool {
        let mut v = Vec::new();
        self.leaves(&mut v);
        v.iter().any(|l| l.1)
    }

    /// The finest unit the search asks for.
    pub fn finest(&self) -> Option<Unit> {
        let mut best: Option<Unit> = None;
        self.each_unit(&mut |u| {
            if let Some(l) = u.level() {
                if best.and_then(Unit::level).is_none_or(|b| l < b) {
                    best = Some(u);
                }
            }
        });
        best
    }

    fn each_unit(&self, f: &mut impl FnMut(Unit)) {
        match self {
            Q::Unit(u, q) => {
                f(*u);
                q.each_unit(f);
            }
            Q::And(v) | Q::Or(v) => v.iter().for_each(|q| q.each_unit(f)),
            Q::Not(q) | Q::Within(_, q) | Q::Part(_, q) => q.each_unit(f),
            Q::Then(a, b) => {
                a.each_unit(f);
                b.each_unit(f);
            }
            Q::Phrase(_) | Q::Exact(_) => {}
        }
    }

    /// The search needs the document laid out (lines, printed pages).
    pub fn lays_out(&self) -> bool {
        self.finest().is_some_and(|u| u.level().is_some_and(Level::lays_out))
    }
}

/// Can an index of this level answer the search?  An error says why not.
pub fn check_level(q: &Q, level: Level, name: &str) -> Result<(), String> {
    match q.finest() {
        Some(u) if u.level().is_some_and(|l| l < level) => Err(format!("The index {name} has the level {}: {} needs a finer one (Index Options, Level)", level.name(), u.syntax())),
        _ => Ok(()),
    }
}

/// Does a word match a pattern with `*` and `?`?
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

const NOTHING: Hit = Hit { n: 0, first: u32::MAX, last: 0 };

fn join(a: Option<Hit>, b: Hit) -> Hit {
    match a {
        None => b,
        Some(a) => Hit { n: a.n + b.n, first: a.first.min(b.first), last: a.last.max(b.last) },
    }
}

/// The places of a phrase in every file: (first word, last word).
type Spans = HashMap<u32, Vec<(u32, u32)>>;

struct Searcher<'a> {
    ix: &'a Index,
    /// The words of every file name.
    names: Vec<Vec<String>>,
    spans: HashMap<(Vec<String>, bool), Spans>,
}

impl<'a> Searcher<'a> {
    fn new(ix: &'a Index, q: &Q) -> Searcher<'a> {
        let names = ix.files.iter().map(|f| f.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).map(|n| if ix.raw { tokenize_raw(&n) } else { tokenize(&n) }).collect();
        let mut s = Searcher { ix, names, spans: HashMap::new() };
        let mut leaves = Vec::new();
        q.leaves(&mut leaves);
        for (w, exact) in leaves {
            let key = (w.to_vec(), exact);
            if !s.spans.contains_key(&key) {
                let sp = s.phrase(w, exact);
                s.spans.insert(key, sp);
            }
        }
        s
    }

    /// Does a word of the index (or of a file name) fit a word of the search?
    fn fits(&self, pat: &str, pat_chars: &[char], wild: bool, exact: bool, w: &str) -> bool {
        let folded_w;
        let w = if self.ix.raw && !exact {
            folded_w = folded(w);
            folded_w.as_str()
        } else {
            w
        };
        if wild { word_match(pat_chars, &w.chars().collect::<Vec<_>>()) } else { w == pat }
    }

    /// The places of one word (or pattern) in every file.
    fn word(&self, pat: &str, exact: bool) -> HashMap<u32, Vec<u32>> {
        // (a folded index has no case: the exact letters are checked in the files)
        let pat = if exact && self.ix.raw { pat.to_string() } else { folded(pat) };
        let p: Vec<char> = pat.chars().collect();
        let wild = pat.contains(['*', '?']);
        let mut out: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut take = |list: &[u8]| {
            for (f, pos) in unpack(list) {
                out.entry(f).or_default().extend(pos);
            }
        };
        if self.ix.raw {
            for (w, list) in &self.ix.words {
                if self.fits(&pat, &p, wild, exact, w) {
                    take(list);
                }
            }
        } else if wild {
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
        } else if let Some(list) = self.ix.words.get(&pat) {
            take(list);
        }
        for (f, toks) in self.names.iter().enumerate() {
            for (k, t) in toks.iter().enumerate() {
                if self.fits(&pat, &p, wild, exact, t) {
                    out.entry(f as u32).or_default().push(NAME_BASE + k as u32);
                }
            }
        }
        for v in out.values_mut() {
            v.sort_unstable();
            v.dedup();
        }
        out
    }

    fn phrase(&self, words: &[String], exact: bool) -> Spans {
        let mut lists: Vec<HashMap<u32, Vec<u32>>> = words.iter().map(|w| self.word(w, exact)).collect();
        let first = lists.remove(0);
        let mut out = Spans::new();
        let len = words.len() as u32 - 1;
        for (f, starts) in first {
            let at: Vec<(u32, u32)> = starts.into_iter().filter(|&p| lists.iter().enumerate().all(|(k, l)| l.get(&f).is_some_and(|v| v.binary_search(&(p + k as u32 + 1)).is_ok()))).map(|p| (p, p + len)).collect();
            if !at.is_empty() {
                out.insert(f, at);
            }
        }
        out
    }

    fn spans(&self, q: &Q) -> Option<&Spans> {
        match q {
            Q::Phrase(w) => self.spans.get(&(w.clone(), false)),
            Q::Exact(w) => self.spans.get(&(w.clone(), true)),
            _ => None,
        }
    }

    /// The beginnings of all words of the search in a part of a file.
    fn anchors(&self, q: &Q, f: u32, lo: u32, hi: u32) -> Vec<u32> {
        let mut leaves = Vec::new();
        q.leaves(&mut leaves);
        let mut v: Vec<u32> = Vec::new();
        for (w, exact) in leaves {
            if let Some(sp) = self.spans.get(&(w.to_vec(), exact)).and_then(|s| s.get(&f)) {
                v.extend(sp.iter().map(|s| s.0).filter(|&p| p >= lo && p < hi));
            }
        }
        v.sort_unstable();
        v.dedup();
        v
    }

    /// The part `[lo, hi)` of file `f`: does the search fit it, and how often?
    fn eval(&self, q: &Q, f: u32, lo: u32, hi: u32) -> Option<Hit> {
        if lo >= hi {
            return if q.matches_empty() { Some(NOTHING) } else { None };
        }
        match q {
            Q::Phrase(_) | Q::Exact(_) => {
                let sp = self.spans(q)?.get(&f)?;
                let from = sp.partition_point(|s| s.0 < lo);
                let mut h: Option<Hit> = None;
                for s in sp[from..].iter().take_while(|s| s.0 < hi).filter(|s| s.1 < hi) {
                    h = Some(join(h, Hit { n: 1, first: s.0, last: s.0 }));
                }
                h
            }
            Q::And(v) => {
                let mut h = None;
                for q in v {
                    h = Some(join(h, self.eval(q, f, lo, hi)?));
                }
                h
            }
            Q::Or(v) => {
                let mut h = None;
                for q in v {
                    if let Some(b) = self.eval(q, f, lo, hi) {
                        h = Some(join(h, b));
                    }
                }
                h
            }
            Q::Not(q) => match self.eval(q, f, lo, hi) {
                Some(_) => None,
                None => Some(NOTHING),
            },
            Q::Then(a, b) => {
                let (x, y) = (self.eval(a, f, lo, hi)?, self.eval(b, f, lo, hi)?);
                (x.first < y.last).then_some(Hit { n: x.n + y.n, first: x.first, last: y.last })
            }
            Q::Part(s, q) => {
                let m = &self.ix.files[f as usize].meta;
                let (a, b) = match *s {
                    Scope::Entire => (0, u32::MAX),
                    Scope::Text => (0, m.parts[0]),
                    Scope::FirstPage => (0, m.first_page.min(m.parts[0])),
                    Scope::Summary => (m.parts[1], m.parts[9]),
                    Scope::Field(k) => (m.parts[1 + k as usize], m.parts[2 + k as usize]),
                    Scope::Filename => (NAME_BASE, u32::MAX),
                };
                self.eval(q, f, lo.max(a), hi.min(b))
            }
            Q::Unit(u, q) => {
                let list = u.kind().and_then(|k| self.ix.files[f as usize].meta.units[k].as_deref());
                let Some(b) = list else {
                    // no such units: the whole document is one
                    return self.eval(q, f, lo, hi);
                };
                let range = |p: u32| -> (u32, u32) {
                    if p >= NAME_BASE {
                        return (NAME_BASE, u32::MAX);
                    }
                    let i = b.partition_point(|&x| x <= p);
                    (if i == 0 { 0 } else { b[i - 1] }, b.get(i).copied().unwrap_or(NAME_BASE).min(NAME_BASE))
                };
                let starts: Vec<u32> = if q.matches_empty() {
                    std::iter::once(0).chain(b.iter().copied()).chain([NAME_BASE]).filter(|&p| p < hi).map(|p| p.max(lo)).collect()
                } else {
                    self.anchors(q, f, lo, hi)
                };
                let mut h = None;
                let mut last = None;
                for p in starts {
                    let r = range(p);
                    if last == Some(r) {
                        continue;
                    }
                    last = Some(r);
                    if let Some(x) = self.eval(q, f, lo.max(r.0), hi.min(r.1)) {
                        h = Some(join(h, x));
                    }
                }
                h
            }
            Q::Within(n, q) => {
                if q.matches_empty() {
                    return self.eval(q, f, lo, hi);
                }
                let mut best: Option<Hit> = None;
                for p in self.anchors(q, f, lo, hi) {
                    if let Some(x) = self.eval(q, f, p, hi.min(p.saturating_add(*n + 1))) {
                        best = Some(match best {
                            None => x,
                            Some(b) => Hit { n: b.n.max(x.n), first: b.first.min(x.first), last: b.last.max(x.last) },
                        });
                    }
                }
                best
            }
        }
    }

    fn run(&self, q: &Q) -> HashMap<u32, Hit> {
        let files: Vec<u32> = if q.matches_empty() {
            (0..self.ix.files.len() as u32).collect()
        } else {
            let mut s: HashSet<u32> = HashSet::new();
            for sp in self.spans.values() {
                s.extend(sp.keys());
            }
            s.into_iter().collect()
        };
        files.into_iter().filter_map(|f| self.eval(q, f, 0, u32::MAX).map(|h| (f, h))).collect()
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
/// count more than the same number in a long one.  A search with /Case
/// over an index (which has no case) checks the files it found again.
pub fn search(ix: &Index, q: &Q) -> Vec<Found> {
    let hits = Searcher::new(ix, q).run(q);
    let check = q.has_exact() && !ix.raw;
    let opts = Opts { fold: false, ..ix.made.map(|m| Opts { level: m.level, content: m.content, numbers: m.numbers, fold: false }).unwrap_or_default() };
    let mut v: Vec<(f32, Found)> = hits
        .into_iter()
        .filter(|(f, _)| ix.files[*f as usize].ok)
        .filter_map(|(f, h)| {
            let rec = &ix.files[f as usize];
            let n = if check {
                // the exact letters: read the file once more
                let d = crate::fileio::load(&rec.path).ok()?;
                let one = Index::of_one(FileRec { path: rec.path.clone(), ..FileRec::default() }, &d, &opts);
                Searcher::new(&one, q).run(q).remove(&0)?.n
            } else {
                h.n
            };
            Some((n as f32 / (rec.tokens as f32 + 50.0).sqrt(), Found { path: rec.path.clone(), hits: n }))
        })
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    v.into_iter().map(|(_, f)| f).collect()
}

// ------------------------------------------------- the Operators box

/// The four lists of the Operators box: (name, syntax).
pub const OPERATORS: [(&str, &[(&str, &str)]); 4] = [
    ("Operators", &[("And", "&"), ("Or", "|"), ("Not", "!"), ("Followed By", ".."), ("Group", "()"), ("Match Single Character", "?"), ("Match Multiple Characters", "*")]),
    (
        "Document Component",
        &[
            ("Entire", "/Entire"),
            ("Text Only", "/Text_Only"),
            ("First Page", "/FirstPage"),
            ("Summary Only", "/Summary"),
            ("Filename Only", "/Filename"),
            ("Descriptive Name", "/Descriptive_Name"),
            ("Descriptive Type", "/Descriptive_Type"),
            ("Author", "/Author"),
            ("Typist", "/Typist"),
            ("Subject", "/Subject"),
            ("Account", "/Account"),
            ("Keywords", "/Keywords"),
            ("Abstract", "/Abstract"),
        ],
    ),
    ("Case Sensitivity", &[("Case Sensitivity", "/Case"), ("No Case Sensitivity", "/NoCase")]),
    (
        "Closeness of Words",
        &[
            ("Document", "/Document"),
            ("HardPage", "/HardPage"),
            ("Page", "/Page"),
            ("Paragraph", "/Paragraph"),
            ("Sentence", "/Sentence"),
            ("Line", "/Line"),
            ("Field", "/Field"),
            ("Record", "/Record"),
            ("Within # Words", "/5"),
            ("Phrase", "\"\""),
        ],
    ),
];

// ================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Document {
        Document::from_text(text)
    }

    fn find(ix: &Index, q: &str) -> Vec<u32> {
        let q = parse_query(q).unwrap();
        let mut v: Vec<u32> = Searcher::new(ix, &q).run(&q).into_keys().collect();
        v.sort();
        v
    }

    fn index(docs: &[Document], o: &Opts) -> Index {
        let mut ix = Index { made: Some(Made { level: o.level, content: o.content, numbers: o.numbers, docs_only: true }), raw: !o.fold, ..Index::default() };
        for (k, d) in docs.iter().enumerate() {
            let (w, meta) = analyze(d, o);
            ix.add(FileRec { path: PathBuf::from(format!("f{k}.txt")), tokens: meta.parts[9], ok: true, meta, ..FileRec::default() }, w);
        }
        ix
    }

    #[test]
    fn sentences_paragraphs_and_pages_are_recorded() {
        let d = doc("The cat sat. The dog ran! Who knows?\nA new paragraph, 3.14 and e.g. more\u{c}Page two.");
        let (w, m) = analyze(&d, &Opts::default());
        assert_eq!(w["cat"], [1]);
        // words: the cat sat | the dog ran | who knows | a new paragraph 3 14 and e g | more | page two
        assert_eq!(m.units[K_SENT].as_deref(), Some(&[3, 6, 8, 16, 17][..]));
        assert_eq!(m.units[K_PARA].as_deref(), Some(&[8, 17][..]));
        assert_eq!(m.units[K_HPG].as_deref(), Some(&[17][..]));
        assert_eq!(m.units[K_LINE], None, "a sentence index has no lines");
        assert_eq!((m.first_page, m.parts[0]), (17, 19));
        // Document level: no units at all; Paragraph: no sentences
        let (_, m) = analyze(&d, &Opts { level: Level::Document, ..Opts::default() });
        assert!(m.units.iter().all(Option::is_none));
        let (_, m) = analyze(&d, &Opts { level: Level::Paragraph, ..Opts::default() });
        assert!(m.units[K_SENT].is_none() && m.units[K_PARA].is_some() && m.units[K_PAGE].is_some());
        // numbers left out keep their places
        let (w, _) = analyze(&d, &Opts { numbers: false, ..Opts::default() });
        assert!(!w.contains_key("3") && w["and"] == [13]);
    }

    #[test]
    fn closeness_of_words() {
        let docs = [
            doc("The mountain is high. The bike is red."),
            doc("A mountain bike, and a mountain hut.\nThe bike stays here."),
            doc("Mountain\u{c}and then a long way later the bike"),
        ];
        let ix = index(&docs, &Opts::default());
        assert_eq!(find(&ix, "mountain bike"), [0, 1, 2]);
        assert_eq!(find(&ix, "/Document mountain bike"), [0, 1, 2]);
        assert_eq!(find(&ix, "/Sentence mountain bike"), [1]);
        assert_eq!(find(&ix, "/Paragraph mountain bike"), [0, 1]);
        assert_eq!(find(&ix, "/HardPage mountain bike"), [0, 1]);
        assert_eq!(find(&ix, "/Page mountain bike"), [0, 1], "without the layout a page is a hard page");
        assert_eq!(find(&ix, "/1 mountain bike"), [1]);
        assert_eq!(find(&ix, "/5 mountain bike"), [0, 1]);
        assert_eq!(find(&ix, "/Sentence mountain !bike"), [0, 2], "a sentence with mountain and without bike");
        assert_eq!(find(&ix, "/Sentence (bike | hut) high"), Vec::<u32>::new());
        assert_eq!(find(&ix, "(/Sentence mountain bike) | high"), [0, 1]);
        assert_eq!(find(&ix, "/Sentence hut .. mountain"), Vec::<u32>::new());
        assert_eq!(find(&ix, "/Sentence mountain .. hut"), [1]);
        // a level finer than the index has is refused
        let q = parse_query("/Line mountain").unwrap();
        assert!(check_level(&q, Level::Sentence, "Trips").unwrap_err().contains("/Line"));
        assert!(check_level(&parse_query("/Paragraph a").unwrap(), Level::Sentence, "x").is_ok());
        assert!(check_level(&parse_query("/Sentence a").unwrap(), Level::Paragraph, "x").is_err());
    }

    #[test]
    fn lines_and_printed_pages_from_the_layout() {
        let mut d = doc(&"word ".repeat(400));
        d.els.extend(doc("\nlast line here").els);
        let (_, m) = analyze(&d, &Opts { level: Level::Line, ..Opts::default() });
        let lines = m.units[K_LINE].clone().unwrap();
        assert!(lines.len() >= 5, "a long paragraph has several lines: {lines:?}");
        assert_eq!(*lines.last().unwrap(), 400, "the hard return begins a line");
        assert!(m.units[K_SENT].is_some() && m.units[K_PAGE].is_some());
        let ix = index(&[d], &Opts { level: Level::Line, ..Opts::default() });
        assert_eq!(find(&ix, "/Line last here"), [0]);
        assert_eq!(find(&ix, "/Line word last"), Vec::<u32>::new());
        // many short paragraphs fill more than one printed page
        let d = doc(&(0..120).map(|k| format!("line{k}\n")).collect::<String>());
        let (w, m) = analyze(&d, &Opts { level: Level::Page, ..Opts::default() });
        let pages = m.units[K_PAGE].clone().unwrap();
        assert!(!pages.is_empty() && m.first_page == pages[0] && m.first_page < 120, "{pages:?}");
        assert!(m.units[K_LINE].is_none() && m.units[K_SENT].is_none());
        let ix = index(&[d], &Opts { level: Level::Page, ..Opts::default() });
        assert_eq!(find(&ix, "/FirstPage line0"), [0]);
        assert_eq!(find(&ix, "/FirstPage line119"), Vec::<u32>::new());
        assert!(w.contains_key("line119"));
    }

    #[test]
    fn parts_of_the_document() {
        let mut d = doc("Body text about boats.");
        d.summary.author = "Maria".into();
        d.summary.keywords = "harbour, boats".into();
        d.els.push(El::Code(Code::Note { kind: crate::doc::NoteKind::Foot, els: doc("A note on tides.").els }));
        let ix = index(&[d.clone()], &Opts::default());
        assert_eq!(find(&ix, "tides"), [0]);
        assert_eq!(find(&ix, "/Text_Only tides"), Vec::<u32>::new());
        assert_eq!(find(&ix, "/Text_Only boats"), [0]);
        assert_eq!(find(&ix, "/Summary harbour"), [0]);
        assert_eq!(find(&ix, "/Summary body"), Vec::<u32>::new());
        assert_eq!(find(&ix, "/Author maria"), [0]);
        assert_eq!(find(&ix, "/Keywords maria"), Vec::<u32>::new());
        assert_eq!(find(&ix, "/Filename f0"), [0]);
        assert_eq!(find(&ix, "/Filename boats"), Vec::<u32>::new());
        // a second component ends the first: each has its own words
        assert_eq!(find(&ix, "/Text_Only boats & /Author maria"), [0]);
        assert_eq!(find(&ix, "/Text_Only boats /Author maria"), [0]);
        assert_eq!(find(&ix, "/Text_Only maria | /Author maria"), [0]);
        assert_eq!(find(&ix, "/Text_Only boats maria"), Vec::<u32>::new());
        // a sentence never runs from the text into the summary
        assert_eq!(find(&ix, "/Sentence boats harbour"), [0], "harbour, boats in one field");
        assert_eq!(find(&ix, "/Sentence body harbour"), Vec::<u32>::new());
        // the index takes what its options say
        let ix = index(&[d.clone()], &Opts { content: Content::Text, ..Opts::default() });
        assert_eq!((find(&ix, "tides"), find(&ix, "maria"), find(&ix, "body")), (vec![], vec![], vec![0]));
        let ix = index(&[d.clone()], &Opts { content: Content::Summary, ..Opts::default() });
        assert_eq!((find(&ix, "body"), find(&ix, "maria")), (vec![], vec![0]));
        let ix = index(&[d], &Opts { content: Content::Filename, ..Opts::default() });
        assert_eq!((find(&ix, "body"), find(&ix, "f0")), (vec![], vec![0]));
    }

    #[test]
    fn merge_fields_and_records() {
        let mut d = Document::default();
        for (name, city) in [("Maria", "Bonn"), ("Paul", "Rome")] {
            d.els.extend(doc(name).els);
            d.els.push(El::Code(Code::Merge("END FIELD".into())));
            d.els.extend(doc(city).els);
            d.els.push(El::Code(Code::Merge("ENDFIELD".into())));
            d.els.push(El::Code(Code::Merge("END RECORD".into())));
        }
        let ix = index(&[d], &Opts { level: Level::Document, ..Opts::default() });
        assert_eq!(find(&ix, "/Record maria bonn"), [0]);
        assert_eq!(find(&ix, "/Record maria rome"), Vec::<u32>::new());
        assert_eq!(find(&ix, "/Field maria bonn"), Vec::<u32>::new());
        assert_eq!(find(&ix, "/Document maria rome"), [0]);
    }

    #[test]
    fn case_and_the_operators_with_a_slash() {
        assert_eq!(parse_query("/Case Bonn bike").unwrap(), Q::And(vec![Q::Exact(vec!["Bonn".into()]), Q::Exact(vec!["bike".into()])]));
        assert_eq!(parse_query("/Case Bonn /NoCase Bike").unwrap(), Q::And(vec![Q::Exact(vec!["Bonn".into()]), Q::Phrase(vec!["bike".into()])]));
        assert_eq!(parse_query("/sentence a | b").unwrap(), Q::Unit(Unit::Sentence, Box::new(Q::Or(vec![Q::Phrase(vec!["a".into()]), Q::Phrase(vec!["b".into()])]))));
        assert_eq!(parse_query("/12 a b").unwrap(), Q::Within(12, Box::new(Q::And(vec![Q::Phrase(vec!["a".into()]), Q::Phrase(vec!["b".into()])]))));
        assert_eq!(parse_query("/Descriptive_Name John").unwrap(), Q::Part(Scope::Field(0), Box::new(Q::Phrase(vec!["john".into()]))));
        assert_eq!(parse_query("and/or").unwrap(), Q::Phrase(vec!["and".into(), "or".into()]));
        assert!(parse_query("/Nonsense a").unwrap_err().contains("/Nonsense"));
        assert!(parse_query("/Case").is_err());
        // a raw index: the exact letters, or none of the case
        let docs = [doc("Bonn is a city. Café au lait."), doc("bonn in lower case, cafe without accent")];
        let ix = index(&docs, &Opts { fold: false, ..Opts::default() });
        assert_eq!(find(&ix, "bonn"), [0, 1]);
        assert_eq!(find(&ix, "/Case Bonn"), [0]);
        assert_eq!(find(&ix, "/Case bonn"), [1]);
        assert_eq!(find(&ix, "/Case Café"), [0]);
        assert_eq!(find(&ix, "/Case cafe"), [1]);
        assert_eq!(find(&ix, "/Case B*"), [0]);
        assert_eq!(find(&ix, "café"), [0, 1]);
    }

    #[test]
    fn an_index_of_2_0_5_still_opens() {
        // the format of 2.0.5: no levels, no parts
        let mut b = MAGIC1.to_vec();
        put(&mut b, 1);
        put_str(&mut b, "old.txt");
        put(&mut b, 10);
        put(&mut b, 5);
        put(&mut b, 3);
        b.push(1);
        put(&mut b, 2);
        for (w, pos) in [("mountain", [0u32].as_slice()), ("bike", &[1])] {
            put_str(&mut b, w);
            let mut l = Vec::new();
            pack(&mut l, 0, pos);
            put(&mut b, l.len() as u64);
            b.extend(l);
        }
        let ix = Index::parse(&b).unwrap();
        assert!(ix.made.is_none() && ix.files[0].meta.parts[0] == 3);
        assert_eq!(find(&ix, "mountain bike"), [0]);
        assert_eq!(find(&ix, "/Sentence mountain bike"), [0], "an older index: the whole document");
        assert_eq!(find(&ix, "\"mountain bike\""), [0]);
        // saved again: the new format, read back the same
        let p = std::env::temp_dir().join(format!("bsw51-qfx-old-{}.qfx", std::process::id()));
        ix.save(&p).unwrap();
        let back = Index::load(&p).unwrap();
        assert_eq!((back.files.clone(), back.words.len()), (ix.files.clone(), 2));
        let _ = std::fs::remove_file(&p);
    }
}
