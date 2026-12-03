//! Supplemental dictionaries and Speller Setup (the Speller of 6.2).
//!
//! A supplemental dictionary holds three kinds of words: a word to skip
//! (accepted), a word with a replacement (the Speller puts it in, or
//! offers it when Prompt on Auto-Replace is on) and a word with
//! alternatives (offered as the suggestions, with a comment).  The file
//! is text, one entry a line, so that the old word lists stay readable:
//!
//! ```text
//! word                          (skip)
//! teh -> the                    (replacement)
//! color => colour | hue // UK   (alternatives // comment)
//! # a comment line
//! ```
//!
//! Each language has a main dictionary (its Hunspell one) to which other
//! languages' dictionaries can be chained, and a chain of supplemental
//! files; the first of them is the general one (Add puts words there).
//! A document carries a dictionary of its own (`Document::sup_words`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Skip(String),
    Replace(String, String),
    Alts { word: String, alts: Vec<String>, comment: String },
}

impl Entry {
    pub fn word(&self) -> &str {
        match self {
            Entry::Skip(w) | Entry::Replace(w, _) | Entry::Alts { word: w, .. } => w,
        }
    }

    /// One line of the file.
    pub fn to_line(&self) -> String {
        match self {
            Entry::Skip(w) => w.clone(),
            Entry::Replace(w, r) => format!("{w} -> {r}"),
            Entry::Alts { word, alts, comment } if comment.is_empty() => format!("{word} => {}", alts.join(" | ")),
            Entry::Alts { word, alts, comment } => format!("{word} => {} // {comment}", alts.join(" | ")),
        }
    }

    pub fn parse(line: &str) -> Option<Entry> {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            return None;
        }
        if let Some((w, rest)) = l.split_once(" => ") {
            let (a, c) = rest.split_once(" // ").unwrap_or((rest, ""));
            let alts: Vec<String> = a.split('|').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            return Some(Entry::Alts { word: w.trim().into(), alts, comment: c.trim().into() });
        }
        if let Some((w, r)) = l.split_once(" -> ") {
            return Some(Entry::Replace(w.trim().into(), r.trim().into()));
        }
        Some(Entry::Skip(l.into()))
    }

    /// What the list of the editing box shows beside the word.
    pub fn describe(&self) -> String {
        match self {
            Entry::Skip(_) => "Skip".into(),
            Entry::Replace(_, r) => format!("Replacement: {r}"),
            Entry::Alts { alts, comment, .. } if comment.is_empty() => format!("Alternates: {}", alts.join(", ")),
            Entry::Alts { alts, comment, .. } => format!("Alternates: {} ({comment})", alts.join(", ")),
        }
    }
}

pub fn parse_text(s: &str) -> Vec<Entry> {
    s.lines().filter_map(Entry::parse).collect()
}

pub fn to_text(v: &[Entry]) -> String {
    v.iter().map(|e| e.to_line() + "\n").collect()
}

pub fn load(p: &Path) -> Vec<Entry> {
    std::fs::read(p).map(|b| parse_text(String::from_utf8_lossy(b.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(&b)).as_ref())).unwrap_or_default()
}

pub fn save(p: &Path, v: &[Entry]) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    std::fs::write(p, to_text(v))
}

/// The entry for `w`: the same spelling, else the same word in lower case.
pub fn find<'a>(v: &'a [Entry], w: &str) -> Option<&'a Entry> {
    v.iter().find(|e| e.word() == w).or_else(|| {
        let l = w.to_lowercase();
        v.iter().find(|e| e.word() == l)
    })
}

/// Put `e` in place of the entry for its word, or add it; sorted by word.
pub fn put(v: &mut Vec<Entry>, e: Entry) {
    v.retain(|x| x.word() != e.word());
    let at = v.partition_point(|x| x.word().to_lowercase() < e.word().to_lowercase());
    v.insert(at, e);
}

// ================================================================ Setup

/// Speller Setup.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub numbers: bool,
    pub double: bool,
    pub case: bool,
    /// a replacement of a supplemental dictionary is offered, not made
    pub prompt_replace: bool,
    /// the dictionary of the document is not used (nor added to)
    pub no_doc_dict: bool,
    /// language code → the codes of the dictionaries chained to its own
    pub main_chain: BTreeMap<String, Vec<String>>,
    /// language code → its supplemental files (none said: `sup_xx.txt`)
    pub sup_chain: BTreeMap<String, Vec<PathBuf>>,
}

impl Default for Setup {
    fn default() -> Self {
        Setup { numbers: true, double: true, case: true, prompt_replace: false, no_doc_dict: false, main_chain: BTreeMap::new(), sup_chain: BTreeMap::new() }
    }
}

impl Setup {
    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        let yes = v == "yes";
        match k {
            "spell_numbers" => self.numbers = yes,
            "spell_double" => self.double = yes,
            "spell_case" => self.case = yes,
            "spell_prompt_replace" => self.prompt_replace = yes,
            "spell_no_doc_dict" => self.no_doc_dict = yes,
            _ => {
                if let Some(l) = k.strip_prefix("spell_main_") {
                    self.main_chain.insert(l.to_ascii_uppercase(), v.split(',').map(|x| x.trim().to_ascii_uppercase()).filter(|x| !x.is_empty()).collect());
                } else if let Some(l) = k.strip_prefix("spell_sup_") {
                    self.sup_chain.insert(l.to_ascii_uppercase(), v.split(';').map(str::trim).filter(|x| !x.is_empty()).map(PathBuf::from).collect());
                } else {
                    return false;
                }
            }
        }
        true
    }

    /// Only what differs from the standard is written.
    pub fn save_kv(&self) -> String {
        let mut t = String::new();
        let yn = |b: bool| if b { "yes" } else { "no" };
        for (k, v, std) in [("spell_numbers", self.numbers, true), ("spell_double", self.double, true), ("spell_case", self.case, true), ("spell_prompt_replace", self.prompt_replace, false), ("spell_no_doc_dict", self.no_doc_dict, false)] {
            if v != std {
                t.push_str(&format!("{k}={}\n", yn(v)));
            }
        }
        for (l, v) in &self.main_chain {
            t.push_str(&format!("spell_main_{}={}\n", l.to_ascii_lowercase(), v.join(",")));
        }
        for (l, v) in &self.sup_chain {
            t.push_str(&format!("spell_sup_{}={}\n", l.to_ascii_lowercase(), v.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(";")));
        }
        t
    }

    /// The supplemental files of a language; the first is the general one.
    pub fn sups(&self, lang: &str) -> Vec<PathBuf> {
        match self.sup_chain.get(lang) {
            Some(v) if !v.is_empty() => v.clone(),
            _ => vec![crate::spell::sup_path(lang)],
        }
    }

    /// The languages whose dictionaries are chained to that of `lang`.
    pub fn mains(&self, lang: &str) -> Vec<String> {
        self.main_chain.get(lang).cloned().unwrap_or_default()
    }
}

thread_local! {
    static SETUP: RefCell<Setup> = RefCell::new(Setup::default());
}

/// `Settings::apply`.
pub fn apply(s: &Setup) {
    SETUP.with(|x| *x.borrow_mut() = s.clone());
}

pub fn setup() -> Setup {
    SETUP.with(|x| x.borrow().clone())
}

/// Stream lines (`#sdw|…`) of a document's dictionary.
pub fn stream_lines(v: &[Entry]) -> String {
    v.iter().map(|e| format!("#sdw|{}\n", e.to_line().replace('\n', " "))).collect()
}

pub fn stream_line(rest: &str) -> Option<Entry> {
    Entry::parse(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_keeps_the_old_word_lists_readable() {
        let t = "Krankenhaus\n# a comment\nteh -> the\ncolor => colour | hue // the UK way\nrecieve => receive\n\n";
        let v = parse_text(t);
        assert_eq!(v[0], Entry::Skip("Krankenhaus".into()));
        assert_eq!(v[1], Entry::Replace("teh".into(), "the".into()));
        assert_eq!(v[2], Entry::Alts { word: "color".into(), alts: vec!["colour".into(), "hue".into()], comment: "the UK way".into() });
        assert_eq!(v[3], Entry::Alts { word: "recieve".into(), alts: vec!["receive".into()], comment: String::new() });
        assert_eq!(parse_text(&to_text(&v)), v);
        assert_eq!(find(&v, "Teh").map(|e| e.word()), Some("teh"), "a capital at the start finds the word");
        assert_eq!(find(&v, "Krankenhaus").map(|e| e.word()), Some("Krankenhaus"));
        assert_eq!(find(&v, "krankenhaus"), None);
        assert_eq!(find(&v, "teh").map(|e| e.word()), Some("teh"));
        let mut w = v.clone();
        put(&mut w, Entry::Skip("apple".into()));
        put(&mut w, Entry::Replace("Krankenhaus".into(), "Spital".into()));
        assert_eq!(w[0].word(), "apple");
        assert_eq!(w.iter().filter(|e| e.word() == "Krankenhaus").count(), 1);
        assert_eq!(v[2].describe(), "Alternates: colour, hue (the UK way)");
    }

    #[test]
    fn setup_survives_the_settings_text() {
        let mut s = Setup { numbers: false, prompt_replace: true, ..Setup::default() };
        s.main_chain.insert("US".into(), vec!["DE".into()]);
        s.sup_chain.insert("US".into(), vec![PathBuf::from("a.txt"), PathBuf::from("b b.txt")]);
        let mut t = Setup::default();
        for l in s.save_kv().lines() {
            let (k, v) = l.split_once('=').unwrap();
            assert!(t.load_kv(k, v), "{l}");
        }
        assert_eq!(t, s);
        assert_eq!(Setup::default().save_kv(), "");
        assert_eq!(t.sups("US")[1], PathBuf::from("b b.txt"));
        assert_eq!(t.mains("FR"), Vec::<String>::new());
    }
}
