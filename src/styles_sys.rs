//! Styles of 6.x beyond the style list of 5.1: Based On chains, the
//! system styles, the personal and the shared style library, and the
//! predefined outline styles.
//!
//! Based On: a style names another style; that style's codes take effect
//! before its own (and its off codes after its own).  Chains are followed
//! to the end; a style that would come round to itself is refused.
//!
//! System styles: styles the program has without a file.  They are listed
//! on request (Style List, Options) and copied into the document when
//! they are chosen or edited; the copy in the document is what counts.
//! Those named for a place (`HeaderA`, `Footnote`, `Caption` ...) act
//! there once the document has them: their codes are put in front of the
//! text of every such header, note or caption.
//!
//! Libraries: two files named in Location of Files.  A library file is a
//! style list as `styles::save_library` writes it.

use crate::doc::*;
use crate::settings::Settings;
use std::path::PathBuf;

// ------------------------------------------------------------ based on

/// The style and the styles it is based on, nearest first.  A name met a
/// second time ends the chain.
pub fn chain<'a>(styles: &'a [StyleDef], s: &'a StyleDef) -> Vec<&'a StyleDef> {
    let mut v = vec![s];
    let mut cur = s;
    while !cur.based.is_empty() {
        let Some(b) = styles.iter().find(|x| x.name == cur.based) else { break };
        if v.iter().any(|x| x.name == b.name) {
            break;
        }
        v.push(b);
        cur = b;
    }
    v
}

/// The codes at `[Style On]`: those of the styles it is based on, the
/// farthest first, then its own.
pub fn on_els(styles: &[StyleDef], s: &StyleDef) -> Vec<El> {
    if s.based.is_empty() {
        return s.on.clone();
    }
    chain(styles, s).iter().rev().flat_map(|x| x.on.iter().cloned()).collect()
}

/// The codes at `[Style Off]`: its own, then those of the styles it is
/// based on.
pub fn off_els(styles: &[StyleDef], s: &StyleDef) -> Vec<El> {
    if s.based.is_empty() {
        return s.off.clone();
    }
    chain(styles, s).iter().flat_map(|x| x.off.iter().cloned()).collect()
}

/// Would basing the style `name` on `base` come round to `name`?
pub fn cycle(styles: &[StyleDef], name: &str, base: &str) -> bool {
    let mut cur = base;
    let mut seen = 0;
    loop {
        if cur == name {
            return true;
        }
        let Some(b) = styles.iter().find(|x| x.name == cur) else { return false };
        if b.based.is_empty() || seen > styles.len() {
            return false;
        }
        seen += 1;
        cur = &b.based;
    }
}

// ------------------------------------------------------- system styles

/// The name of the system style that stands for the document's initial
/// codes (it is never copied into the style list).
pub const INITIAL: &str = "InitialCodes";

const HEAD: [&[Attr]; 8] = [
    &[Attr::VeryLarge, Attr::Bold],
    &[Attr::Large, Attr::Bold],
    &[Attr::Bold],
    &[Attr::Bold, Attr::Italic],
    &[Attr::Italic],
    &[Attr::Underline],
    &[Attr::SmallCaps],
    &[Attr::Small, Attr::Italic],
];

/// (name, description) of the system styles that act on a place.
const PLACES: [(&str, &str); 9] = [
    ("Caption", "Captions of graphics boxes"),
    ("Endnote", "Text of endnotes"),
    ("FooterA", "Footer A"),
    ("FooterB", "Footer B"),
    ("Footnote", "Text of footnotes"),
    ("HeaderA", "Header A"),
    ("HeaderB", "Header B"),
    ("WatermarkA", "Watermark A"),
    ("WatermarkB", "Watermark B"),
];

/// All system styles, sorted by name.
pub fn system_styles() -> Vec<StyleDef> {
    let mut v: Vec<StyleDef> = vec![StyleDef { name: INITIAL.into(), kind: StyleKind::Open, description: "Initial codes of the document".into(), ..Default::default() }];
    for (k, attrs) in HEAD.iter().enumerate() {
        v.push(StyleDef {
            name: format!("Heading {}", k + 1),
            kind: StyleKind::Paragraph,
            description: format!("Heading, level {}", k + 1),
            on: attrs.iter().map(|a| El::Code(Code::AttrOn(*a))).collect(),
            off: attrs.iter().rev().map(|a| El::Code(Code::AttrOff(*a))).collect(),
            enter: EnterAction::Off,
            ..Default::default()
        });
    }
    for (name, d) in PLACES {
        v.push(StyleDef { name: name.into(), kind: StyleKind::Open, description: d.into(), ..Default::default() });
    }
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    v
}

pub fn system_style(name: &str) -> Option<StyleDef> {
    system_styles().into_iter().find(|s| s.name == name)
}

/// The name of the system style for a header, footer, watermark, note or
/// box caption.
fn place_of(c: &Code) -> Option<&'static str> {
    Some(match c {
        Code::HeadFoot { which, .. } => ["HeaderA", "HeaderB", "FooterA", "FooterB", "WatermarkA", "WatermarkB"].get(*which as usize)?,
        Code::Note { kind: NoteKind::Foot, .. } => "Footnote",
        Code::Note { kind: NoteKind::End, .. } => "Endnote",
        Code::GBox(b) if !b.caption.is_empty() => "Caption",
        _ => return None,
    })
}

/// Has the document a system style that acts on a place?
pub fn has_places(doc: &Document) -> bool {
    doc.styles.iter().any(|s| !s.on.is_empty() && PLACES.iter().any(|p| p.0 == s.name))
}

/// The code with the codes of its place's system style in front of its
/// text (None: nothing to add).
pub fn with_place(doc: &Document, c: &Code) -> Option<Code> {
    let st = doc.styles.iter().find(|s| Some(s.name.as_str()) == place_of(c))?;
    let pre: Vec<El> = on_els(&doc.styles, st).into_iter().filter(|e| !matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_) | Code::Note { .. } | Code::HeadFoot { .. }))).collect();
    if pre.is_empty() {
        return None;
    }
    let join = |els: &Vec<El>| pre.iter().cloned().chain(els.iter().cloned()).collect::<Vec<El>>();
    Some(match c {
        Code::HeadFoot { which, occ, els } => Code::HeadFoot { which: *which, occ: *occ, els: join(els) },
        Code::Note { kind, els } => Code::Note { kind: *kind, els: join(els) },
        Code::GBox(b) => {
            let mut b = b.clone();
            b.caption = join(&b.caption);
            Code::GBox(b)
        }
        _ => return None,
    })
}

// ----------------------------------------------------------- libraries

/// Where the Style List takes its styles from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Src {
    #[default]
    Document,
    Personal,
    Shared,
}

impl Src {
    pub const ALL: [Src; 3] = [Src::Document, Src::Personal, Src::Shared];
    pub fn name(self) -> &'static str {
        match self {
            Src::Document => "Document",
            Src::Personal => "Personal Library",
            Src::Shared => "Shared Library",
        }
    }
}

/// The file of a library (None: not set in Location of Files).  A name
/// without a directory is looked for in the style directory.  With no
/// personal library set, it is the library that comes with the program
/// (as `styles_ui::default_library`), when that file is there.
pub fn library_path(s: &Settings, src: Src) -> Option<PathBuf> {
    let l = match src {
        Src::Document => return None,
        Src::Personal => match s.style_library.as_ref() {
            Some(l) => l,
            None => {
                let p = std::env::current_exe().ok()?.parent()?.join("STYLE").join("LIBRARY.STY");
                return p.is_file().then_some(p);
            }
        },
        Src::Shared => s.style_library_shared.as_ref()?,
    };
    if l.is_absolute() {
        return Some(l.clone());
    }
    Some(match &s.style_dir {
        Some(d) => d.join(l),
        None => l.clone(),
    })
}

/// The styles of a library file; a file that is not there yet is an
/// empty library.
pub fn read_library(s: &Settings, src: Src) -> Result<Vec<StyleDef>, String> {
    let p = library_path(s, src).ok_or_else(|| format!("No {} set (Setup, Location of Files)", src.name().to_lowercase()))?;
    if !p.exists() {
        return Ok(vec![]);
    }
    let mut v = crate::styles::load_library(&p)?;
    sort(&mut v);
    Ok(v)
}

pub fn write_library(s: &Settings, src: Src, styles: &[StyleDef]) -> Result<(), String> {
    let p = library_path(s, src).ok_or_else(|| format!("No {} set (Setup, Location of Files)", src.name().to_lowercase()))?;
    crate::styles::save_library(&p, styles).map_err(|e| e.to_string())
}

pub fn sort(v: &mut [StyleDef]) {
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
}

/// Put a style into a list, with the styles it is based on and links to
/// (taken from `from`) when the list has none of that name.  An existing
/// style of the same name is replaced.
pub fn put(list: &mut Vec<StyleDef>, s: StyleDef, from: &[StyleDef]) {
    let mut want = vec![s.based.clone(), s.link.clone()];
    match list.iter_mut().find(|x| x.name == s.name) {
        Some(x) => *x = s,
        None => list.push(s),
    }
    while let Some(n) = want.pop() {
        if n.is_empty() || list.iter().any(|x| x.name == n) {
            continue;
        }
        if let Some(b) = from.iter().find(|x| x.name == n).cloned().or_else(|| system_style(&n)) {
            want.push(b.based.clone());
            want.push(b.link.clone());
            list.push(b);
        }
    }
    sort(list);
}

/// One row of the Style List.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub style: StyleDef,
    /// Where the definition shown comes from.  A style of the document
    /// that a library or the system also has, unchanged, counts as the
    /// library's (the mark of 6.x for a library style).
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Document,
    Personal,
    Shared,
    System,
}

impl Origin {
    /// The mark in front of the type: nothing for a style of the document.
    pub fn mark(self) -> char {
        match self {
            Origin::Document => ' ',
            Origin::Personal => '\u{2022}',
            Origin::Shared => '\u{25e6}',
            Origin::System => '\u{2022}',
        }
    }
}

/// The list for the document: its own styles, then (with `libraries`)
/// those of the personal and the shared library it has not, then (with
/// `system`) the system styles it has not; sorted by name.  With `user`
/// off, the styles made by the user are left out and only library and
/// system styles are listed.
pub fn merged(doc: &[StyleDef], personal: &[StyleDef], shared: &[StyleDef], user: bool, libraries: bool, system: bool) -> Vec<Listed> {
    let sys = system_styles();
    let origin_of = |s: &StyleDef| {
        if personal.iter().any(|x| x == s) {
            Origin::Personal
        } else if shared.iter().any(|x| x == s) {
            Origin::Shared
        } else if sys.iter().any(|x| x == s) {
            Origin::System
        } else {
            Origin::Document
        }
    };
    let mut v: Vec<Listed> = doc.iter().map(|s| Listed { style: s.clone(), origin: origin_of(s) }).filter(|l| user || l.origin != Origin::Document).collect();
    let add = |list: &[StyleDef], origin: Origin, v: &mut Vec<Listed>| {
        for s in list {
            if !doc.iter().any(|x| x.name == s.name) && !v.iter().any(|x| x.style.name == s.name) {
                v.push(Listed { style: s.clone(), origin });
            }
        }
    };
    if libraries {
        add(personal, Origin::Personal, &mut v);
        add(shared, Origin::Shared, &mut v);
    }
    if system {
        add(&sys, Origin::System, &mut v);
    }
    v.sort_by(|a, b| a.style.name.to_lowercase().cmp(&b.style.name.to_lowercase()));
    v
}

/// Copy: the style `name` of `from` into `to` under `new_name` (empty:
/// the same name), with the styles it is based on and links to.  Refused
/// when `to` has a style of that name and `replace` is off.
pub fn copy_style(from: &[StyleDef], to: &mut Vec<StyleDef>, name: &str, new_name: &str, replace: bool) -> Result<(), String> {
    let src = from.iter().find(|s| s.name == name).cloned().or_else(|| system_style(name)).ok_or_else(|| format!("Style not found: {name}"))?;
    let new_name = if new_name.trim().is_empty() { name } else { new_name.trim() };
    if !replace && to.iter().any(|s| s.name == new_name) {
        return Err("Duplicate style name".into());
    }
    if cycle(from, new_name, &src.based) && new_name != name {
        return Err("A style cannot be based on itself".into());
    }
    put(to, StyleDef { name: new_name.to_string(), ..src }, from);
    Ok(())
}

/// Copy between the document and the library files: reads the source
/// list, changes the target list and writes it when it is a file.
pub fn copy_between(settings: &Settings, doc: &mut Document, from: Src, to: Src, name: &str, new_name: &str, replace: bool) -> Result<(), String> {
    let source = match from {
        Src::Document => doc.styles.clone(),
        l => read_library(settings, l)?,
    };
    match to {
        Src::Document => copy_style(&source, &mut doc.styles, name, new_name, replace),
        l => {
            let mut target = if from == to { source.clone() } else { read_library(settings, l)? };
            copy_style(&source, &mut target, name, new_name, replace)?;
            write_library(settings, l, &target)
        }
    }
}

/// Set Based On of the style `name` (empty `base`: none).  The base must
/// be in the list (a system style is taken into it) and must not lead
/// back to the style.
pub fn set_based(styles: &mut Vec<StyleDef>, name: &str, base: &str) -> Result<(), String> {
    let base = base.trim();
    if !base.is_empty() {
        if !styles.iter().any(|s| s.name == base) {
            let b = system_style(base).ok_or_else(|| format!("Style not found: {base}"))?;
            styles.push(b);
            sort(styles);
        }
        if cycle(styles, name, base) {
            return Err("A style cannot be based on itself".into());
        }
    }
    let s = styles.iter_mut().find(|s| s.name == name).ok_or_else(|| format!("Style not found: {name}"))?;
    s.based = base.to_string();
    Ok(())
}

// ------------------------------------------------------ outline styles

/// The predefined outline styles, in the order of their list.
pub const OUTLINES: [(&str, &str); 7] = [
    ("Bullets", "Bullets at every level"),
    ("Headings", "Headings without numbers"),
    ("Legal", "1  1.1  1.1.1 ..."),
    ("Legal 2", "1  1.01  1.01.01 ..."),
    ("Numbers", "Numbers only, text not indented"),
    ("Outline", "I.  A.  1.  a. ..."),
    ("Paragraph", "1.  a.  i.  (1) ..."),
];

/// The definition a predefined outline style stands for.
pub fn outline_def(name: &str) -> Option<ParNumDef> {
    use crate::styles::preset;
    Some(match name {
        "Paragraph" => preset(0),
        "Outline" => preset(1),
        "Legal" => preset(2),
        "Legal 2" => crate::styles::legal_2(),
        "Bullets" => preset(3),
        "Numbers" => ParNumDef { outline_style: "Numbers".into(), ..preset(0) },
        "Headings" => {
            let mut d = preset(0);
            for l in d.levels.iter_mut() {
                *l = NumLevel { fmt: NumFmt::Bullet, text: String::new(), start: 1 };
            }
            d.outline_style = "Heading".into();
            d
        }
        _ => return None,
    })
}

/// The name under which the definition stands in the outline style list.
pub fn outline_name(d: &ParNumDef) -> String {
    match d.outline_style.as_str() {
        "Heading" => "Headings".into(),
        "" if d.levels.iter().zip(&crate::styles::legal_2().levels).all(|(a, b)| a.fmt == b.fmt && a.text == b.text) => "Legal 2".into(),
        "" => ["Paragraph", "Outline", "Legal", "Bullets"].get(d.preset_index().unwrap_or(9)).unwrap_or(&"User-defined").to_string(),
        n => n.into(),
    }
}

/// A user-defined outline style is kept in the style list: a style of
/// type Outline with its name, whose codes are the `[Par Num Def]`, and
/// one style per level, `Name 1` ... `Name 8`, for the codes of a level.
pub fn user_outline(styles: &[StyleDef], name: &str) -> Option<ParNumDef> {
    let s = styles.iter().find(|s| s.kind == StyleKind::Outline && s.name == name)?;
    s.on.iter().find_map(|e| match e {
        El::Code(Code::ParNumDef(d)) => Some(ParNumDef { outline_style: name.to_string(), ..d.clone() }),
        _ => None,
    })
}

/// The names of the user-defined outline styles of a list.
pub fn user_outlines(styles: &[StyleDef]) -> Vec<&StyleDef> {
    styles.iter().filter(|s| s.kind == StyleKind::Outline && s.on.iter().any(|e| matches!(e, El::Code(Code::ParNumDef(_))))).collect()
}

/// The style of one level of an outline style: the document's `Name n`,
/// else the system style of that name.  (on codes, off codes)
pub fn level_style(doc: &Document, outline: &str, level: u8) -> Option<(Vec<El>, Vec<El>)> {
    if outline.is_empty() {
        return None;
    }
    let want = format!("{outline} {level}");
    if let Some(s) = doc.styles.iter().find(|s| s.name == want) {
        return Some((on_els(&doc.styles, s), off_els(&doc.styles, s)));
    }
    // (of the predefined outline styles only Headings has level styles)
    if outline != "Heading" {
        return None;
    }
    system_style(&want).map(|s| (s.on, s.off))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(name: &str, based: &str, a: Attr) -> StyleDef {
        StyleDef { name: name.into(), based: based.into(), on: vec![El::Code(Code::AttrOn(a))], off: vec![El::Code(Code::AttrOff(a))], ..Default::default() }
    }

    #[test]
    fn based_on_chains_and_cycles() {
        let v = vec![st("a", "b", Attr::Bold), st("b", "c", Attr::Italic), st("c", "", Attr::Underline)];
        let on = on_els(&v, &v[0]);
        assert_eq!(on, vec![El::Code(Code::AttrOn(Attr::Underline)), El::Code(Code::AttrOn(Attr::Italic)), El::Code(Code::AttrOn(Attr::Bold))]);
        let off = off_els(&v, &v[0]);
        assert_eq!(off, vec![El::Code(Code::AttrOff(Attr::Bold)), El::Code(Code::AttrOff(Attr::Italic)), El::Code(Code::AttrOff(Attr::Underline))]);
        assert!(cycle(&v, "c", "a"));
        assert!(cycle(&v, "a", "a"));
        assert!(!cycle(&v, "a", "c"));
        assert!(!cycle(&v, "a", "nowhere"));
        // a cycle that is in a file all the same does not hang
        let w = vec![st("x", "y", Attr::Bold), st("y", "x", Attr::Italic)];
        assert_eq!(on_els(&w, &w[0]).len(), 2);
        assert!(cycle(&w, "z", "x") == false);
    }

    #[test]
    fn system_styles_and_places() {
        let sys = system_styles();
        assert!(sys.iter().any(|s| s.name == "Heading 3" && s.kind == StyleKind::Paragraph));
        assert!(sys.windows(2).all(|w| w[0].name.to_lowercase() <= w[1].name.to_lowercase()));
        let mut d = Document::new();
        let head = Code::HeadFoot { which: 0, occ: Occurrence::Every, els: vec![El::Ch('h')] };
        assert!(with_place(&d, &head).is_none());
        d.styles.push(StyleDef { name: "HeaderA".into(), kind: StyleKind::Open, on: vec![El::Code(Code::AttrOn(Attr::Bold))], ..Default::default() });
        assert!(has_places(&d));
        match with_place(&d, &head) {
            Some(Code::HeadFoot { els, .. }) => assert_eq!(els, vec![El::Code(Code::AttrOn(Attr::Bold)), El::Ch('h')]),
            x => panic!("{x:?}"),
        }
        assert!(with_place(&d, &Code::HeadFoot { which: 2, occ: Occurrence::Every, els: vec![] }).is_none());
    }

    #[test]
    fn types_based_on_and_link_are_kept_in_files() {
        for kind in [StyleKind::Paired, StyleKind::Open, StyleKind::Outline, StyleKind::Paragraph, StyleKind::Character] {
            let s = StyleDef { kind, enter: EnterAction::Off, link: "next|one".into(), description: "d".into(), ..st("a b", "base", Attr::Bold) };
            assert_eq!(crate::stream::str_to_style(&crate::stream::style_to_str(&s)), Some(s));
        }
        // a line of an older version (no Based On, no link) reads as before
        let old = StyleDef { description: "d".into(), ..st("a", "", Attr::Bold) };
        let line = crate::stream::style_to_str(&old);
        assert_eq!(line.split('|').count(), 6);
        assert_eq!(crate::stream::str_to_style(&line), Some(old));
    }

    #[test]
    fn put_brings_the_base_along() {
        let from = vec![st("a", "b", Attr::Bold), st("b", "", Attr::Italic)];
        let mut to = vec![];
        put(&mut to, from[0].clone(), &from);
        assert_eq!(to.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }

    #[test]
    fn libraries_list_and_copy() {
        let dir = std::env::temp_dir().join(format!("bsw51_stylelib_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut set = Settings::default();
        set.style_dir = Some(dir.clone());
        set.style_library = Some("PERSONAL.STY".into());
        assert!(read_library(&set, Src::Shared).is_err(), "no shared library named");
        set.style_library_shared = Some(dir.join("SHARED.STY"));
        assert_eq!(library_path(&set, Src::Personal), Some(dir.join("PERSONAL.STY")));
        assert_eq!(read_library(&set, Src::Personal), Ok(vec![]), "a file that is not there yet");
        let mut d = Document::new();
        d.styles = vec![st("body", "", Attr::Italic), st("head", "body", Attr::Bold)];
        // document -> personal: the base comes along; personal -> shared under another name
        copy_between(&set, &mut d, Src::Document, Src::Personal, "head", "", false).unwrap();
        let p = read_library(&set, Src::Personal).unwrap();
        assert_eq!(p, d.styles);
        copy_between(&set, &mut d, Src::Personal, Src::Shared, "body", "text", false).unwrap();
        copy_between(&set, &mut d, Src::Personal, Src::Personal, "body", "body2", false).unwrap();
        assert_eq!(read_library(&set, Src::Personal).unwrap().len(), 3);
        let sh = read_library(&set, Src::Shared).unwrap();
        assert_eq!(sh.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["text"]);
        // shared -> document; a second time it is a duplicate unless replaced
        copy_between(&set, &mut d, Src::Shared, Src::Document, "text", "", false).unwrap();
        assert_eq!(copy_between(&set, &mut d, Src::Shared, Src::Document, "text", "", false), Err("Duplicate style name".into()));
        copy_between(&set, &mut d, Src::Shared, Src::Document, "text", "", true).unwrap();
        // the list: the document's styles with where they come from, then what only a library or the system has
        d.styles.push(st("own", "", Attr::Shadow));
        let p = read_library(&set, Src::Personal).unwrap();
        let l = merged(&d.styles, &p, &sh, true, true, false);
        let row = |n: &str| l.iter().find(|x| x.style.name == n).map(|x| x.origin);
        assert_eq!((row("head"), row("text"), row("own"), row("body2")), (Some(Origin::Personal), Some(Origin::Shared), Some(Origin::Document), Some(Origin::Personal)));
        // a library style changed in the document is the document's from then on
        d.styles.iter_mut().find(|s| s.name == "head").unwrap().description = "changed".into();
        assert_eq!(merged(&d.styles, &p, &sh, true, false, false).iter().find(|x| x.style.name == "head").unwrap().origin, Origin::Document);
        assert!(merged(&d.styles, &p, &sh, true, false, false).iter().all(|x| x.style.name != "body2"));
        assert!(merged(&d.styles, &p, &sh, false, false, true).iter().any(|x| x.style.name == "Heading 1" && x.origin == Origin::System));
        assert!(merged(&d.styles, &p, &sh, false, false, true).iter().all(|x| x.style.name != "own"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn based_on_is_set_and_refused() {
        let mut v = vec![st("a", "", Attr::Bold), st("b", "a", Attr::Italic)];
        assert!(set_based(&mut v, "a", "b").is_err());
        assert!(set_based(&mut v, "a", "a").is_err());
        assert!(set_based(&mut v, "a", "nothing").is_err());
        set_based(&mut v, "a", "Heading 2").unwrap();
        assert!(v.iter().any(|s| s.name == "Heading 2"));
        assert_eq!(v.iter().find(|s| s.name == "a").unwrap().based, "Heading 2");
        set_based(&mut v, "a", "").unwrap();
        assert_eq!(v.iter().find(|s| s.name == "a").unwrap().based, "");
    }

    #[test]
    fn outline_styles() {
        for (n, _) in OUTLINES {
            let d = outline_def(n).unwrap();
            assert_eq!(outline_name(&d), n);
        }
        let mut d = Document::new();
        let def = ParNumDef { outline_style: "Mine".into(), ..crate::styles::preset(2) };
        d.styles.push(StyleDef { name: "Mine".into(), kind: StyleKind::Outline, on: vec![El::Code(Code::ParNumDef(def.clone()))], ..Default::default() });
        assert_eq!(user_outline(&d.styles, "Mine"), Some(def));
        assert_eq!(user_outlines(&d.styles).len(), 1);
        assert!(level_style(&d, "Heading", 2).is_some());
        assert!(level_style(&d, "Mine", 2).is_none());
    }
}
