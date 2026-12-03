//! Templates (from 6.x, File, Template): a folder of model documents.
//! Choosing one makes a new, unnamed document from it, so the template
//! itself is never changed.  A template may hold merge codes: {INPUT}
//! and {KEYBOARD} ask for the text to fill in, {DATE} puts the date.
//! Letter, Memo and Fax Cover Sheet come with the program (`persinfo`).

use crate::screens::{MenuLine, Prompt};
use crate::ui::{Screen, Wp};
use std::path::PathBuf;

/// The template folder: Setup, Location of Files, or `Templates` in the
/// settings folder.
pub fn dir(wp: &Wp) -> PathBuf {
    wp.settings.template_dir.clone().unwrap_or_else(|| crate::settings::config_dir().join("Templates"))
}

/// The documents in the template folder, by name.
pub fn list(wp: &Wp) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir(wp))
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_file() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(['.', '~']))).collect())
        .unwrap_or_default();
    v.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    v
}

/// A new document from the template `p`, in a document that is not in use.
pub fn open(wp: &mut Wp, p: &std::path::Path) {
    if wp.doc_in_use(wp.cur) {
        match (0..wp.docs.len()).find(|&k| !wp.doc_in_use(k)) {
            Some(k) => wp.switch_to(k),
            None => {
                wp.flash("ERROR: All documents are in use — exit one first (F7)");
                return;
            }
        }
    }
    if let Some(next) = crate::merge::start_merge(wp, &p.display().to_string(), "") {
        wp.push(next);
    }
}

/// What File, Template offers.
#[derive(Clone)]
enum Entry {
    File(PathBuf),
    /// (one that comes with the program: `persinfo::BUILT_IN`)
    BuiltIn(usize),
    Personal,
}

fn choose(wp: &mut Wp, e: &Entry) {
    match e {
        Entry::File(p) => open(wp, p),
        Entry::BuiltIn(k) => crate::persinfo::open_template(wp, *k),
        Entry::Personal => wp.push(Box::new(crate::persinfo::Info::new(wp, None))),
    }
}

/// File, Template: the documents of the template folder, the templates
/// that come with the program (unless a file has their name) and
/// Personal Information.
pub fn menu(wp: &mut Wp) {
    let stem = |p: &PathBuf| p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut entries: Vec<(String, Entry)> = list(wp).into_iter().map(|p| (stem(&p), Entry::File(p))).collect();
    for (k, b) in crate::persinfo::BUILT_IN.iter().enumerate() {
        if !entries.iter().any(|(n, _)| n.eq_ignore_ascii_case(b)) {
            entries.push((b.to_string(), Entry::BuiltIn(k)));
        }
    }
    entries.push(("Personal Information".into(), Entry::Personal));
    if entries.len() <= 9 {
        let refs: Vec<&str> = entries.iter().map(|e| e.0.as_str()).collect();
        let picks: Vec<Entry> = entries.iter().map(|e| e.1.clone()).collect();
        let mut m = MenuLine::new(&refs, move |wp, k| {
            choose(wp, &picks[k]);
            None
        });
        m.prefix = "Template: ".into();
        wp.push(m as Box<dyn Screen>);
    } else {
        // many: type the name (or its beginning)
        let first = entries[0].0.clone();
        wp.push(Prompt::new(&format!("Template ({} to choose from):", entries.len()), &first, move |wp, s| {
            let s = s?.trim().to_lowercase();
            match entries.iter().find(|e| e.0.to_lowercase() == s).or_else(|| entries.iter().find(|e| e.0.to_lowercase().starts_with(&s))) {
                Some(e) if !s.is_empty() => choose(wp, &e.1),
                _ => wp.flash("ERROR: No template of that name"),
            }
            None
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Input;

    #[test]
    fn a_template_becomes_a_new_unnamed_document() {
        let d = std::env::temp_dir().join(format!("bsw51-tpl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("Letter.txt"), "Dear customer,\nthank you.\n").unwrap();
        std::fs::write(d.join("Memo.txt"), "MEMO\n").unwrap();
        let mut wp = Wp::new(80, 25);
        wp.settings.template_dir = Some(d.clone());
        assert_eq!(list(&wp).len(), 2);
        for c in "busy".chars() {
            wp.input(Input::Char(c));
        }
        menu(&mut wp);
        wp.input(Input::Char('1'));
        // Doc 1 was in use: the letter is in Doc 2, without a name, and the template file is untouched
        assert_eq!(wp.cur, 1);
        assert!(wp.docs[1].doc.plain_text(0, 99).starts_with("Dear customer,"), "{:?}", wp.docs[1].doc.plain_text(0, 99));
        assert!(wp.docs[1].path.is_none());
        assert_eq!(wp.docs[0].doc.plain_text(0, 99), "busy");
        assert_eq!(std::fs::read_to_string(d.join("Letter.txt")).unwrap(), "Dear customer,\nthank you.\n");
        let _ = std::fs::remove_dir_all(&d);
    }
}
