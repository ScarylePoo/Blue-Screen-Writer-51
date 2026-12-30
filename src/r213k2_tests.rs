//! Round 2.0.13, helper K2: Other Directory (issue 65), the boxes of the
//! subdocuments (issue 65), recovery copies after a clean exit and the
//! table of authorities of real 5.1 files (forum posts 96 and 98).

use crate::doc::*;
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::marktext::{full_els, full_plain, full_text, generate_with};
use crate::ui::Wp;
use std::path::PathBuf;

fn cfg() -> PathBuf {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::settings::config_dir()
}

/// A program with the interface `v`, in a folder of its own.
fn wp(v: &str, tag: &str) -> (Wp, PathBuf) {
    cfg();
    crate::dlg::set(v == "62");
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = v.into();
    let d = std::env::temp_dir().join(format!("bsw51-k2-{tag}-{v}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    wp.cwd = d.clone();
    wp.settings.default_dir = None;
    (wp, d)
}

fn screen(wp: &Wp) -> Vec<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn cursor(wp: &Wp) -> (usize, usize) {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cursor.unwrap()
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn c(x: Code) -> El {
    El::Code(x)
}

fn m(x: Mark) -> El {
    c(Code::Mark(x))
}

fn t(s: &str) -> Vec<El> {
    Document::from_text(s).els
}

// ------------------------------------------------------------ other directory

/// The name at the end of the title line of List Files.
fn listed(wp: &Wp) -> String {
    // without the free space of the disk, which other programs change meanwhile
    screen(wp)[..3].join("\n").split("  Free:").enumerate().map(|(i, p)| if i == 0 { p.to_string() } else { p.trim_start_matches(|c: char| c == ' ' || c == ',' || c.is_ascii_digit()).to_string() }).collect::<Vec<_>>().join("  Free:")
}

#[test]
fn other_directory_lists_an_existing_one() {
    let (mut wp, d) = wp("51", "exist");
    std::fs::create_dir_all(d.join("Letters")).unwrap();
    std::fs::write(d.join("Letters").join("inside.txt"), "x").unwrap();
    // by its name, and by its whole path
    for typed in ["Letters".to_string(), d.join("Letters").display().to_string()] {
        wp.cwd = d.clone();
        f(&mut wp, F::List);
        f(&mut wp, F::Enter);
        keys(&mut wp, "7");
        assert!(screen(&wp)[24].starts_with("New directory = "), "{:#?}", screen(&wp));
        keys(&mut wp, &typed);
        f(&mut wp, F::Enter);
        // the default directory at once, and the pattern for a second Enter
        assert_eq!(wp.cwd, d.join("Letters"));
        let s = screen(&wp);
        assert!(s[24].starts_with("Dir ") && s[24].contains("*.*") && !s[24].contains("Type ="), "{s:#?}");
        f(&mut wp, F::Enter);
        let s = screen(&wp).join("\n");
        assert!(s.contains("inside") && s.contains("7 Other Directory"), "{s}");
        f(&mut wp, F::Cancel);
        assert!(!wp.has_screens());
    }
    // Cancel at the second prompt: the list as it was, the default directory stays changed
    wp.cwd = d.clone();
    f(&mut wp, F::List);
    f(&mut wp, F::Enter);
    let before = listed(&wp);
    keys(&mut wp, "7Letters");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Cancel);
    assert_eq!(listed(&wp), before);
    assert_eq!(wp.cwd, d.join("Letters"));
    // Cancel at the first one: the list, nothing changed
    keys(&mut wp, "7");
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).join("\n").contains("7 Other Directory"));
    assert_eq!(wp.cwd, d.join("Letters"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn other_directory_offers_to_create_a_new_one() {
    let (mut wp, d) = wp("51", "new");
    f(&mut wp, F::List);
    f(&mut wp, F::Enter);
    let ask = |wp: &mut Wp, name: &str| {
        keys(wp, "7");
        keys(wp, name);
        f(wp, F::Enter);
        assert_eq!(screen(wp)[24], format!("Create {name}? No (Yes)"));
    };
    // No, Enter and Cancel: back in the list, nothing made
    ask(&mut wp, "Newdir");
    keys(&mut wp, "n");
    ask(&mut wp, "Newdir");
    f(&mut wp, F::Enter);
    ask(&mut wp, "Newdir");
    f(&mut wp, F::Cancel);
    assert!(!d.join("Newdir").exists());
    // Yes: made and in the list at once; the default directory stays
    ask(&mut wp, "Newdir");
    keys(&mut wp, "y");
    assert!(d.join("Newdir").is_dir());
    assert_eq!(wp.cwd, d);
    assert!(screen(&wp).iter().any(|l| l.to_lowercase().contains("newdir")), "{:#?}", screen(&wp));
    // a path of two new levels: 5.1 makes none
    let deep = PathBuf::from("no").join("deep").display().to_string();
    ask(&mut wp, &deep);
    keys(&mut wp, "y");
    assert!(!d.join("no").exists());
    assert!(screen(&wp)[24].contains("ERROR: Invalid drive/path specification"), "{:#?}", screen(&wp));
    f(&mut wp, F::Cancel);
    // "=" at the prompt of F5 asks the same, then the document is back
    f(&mut wp, F::List);
    keys(&mut wp, "=Second");
    f(&mut wp, F::Enter);
    assert_eq!(screen(&wp)[24], "Create Second? No (Yes)");
    keys(&mut wp, "y");
    assert!(d.join("Second").is_dir() && !wp.has_screens());
    assert_eq!(wp.cwd, d);
    let _ = std::fs::remove_dir_all(&d);
}

/// Real 6.2: OK opens Specify File Manager List with the new directory over
/// the File Manager; a new one is made with Yes (No is the suggestion),
/// read into the list, and does not become the default one.
#[test]
fn change_default_dir_of_the_file_manager() {
    let (mut wp, d) = wp("62", "chdir");
    std::fs::create_dir_all(d.join("Letters")).unwrap();
    std::fs::write(d.join("Letters").join("inside.txt"), "x").unwrap();
    f(&mut wp, F::List);
    f(&mut wp, F::Enter);
    keys(&mut wp, "hLetters");
    f(&mut wp, F::Enter);
    let s = screen(&wp).join("\n");
    assert!(s.contains("Specify File Manager List") && s.contains("Letters"), "{s}");
    assert_eq!(wp.cwd, d.join("Letters"));
    f(&mut wp, F::Enter);
    let s = screen(&wp).join("\n");
    assert!(s.contains("File Manager") && s.contains("inside"), "{s}");
    // (no other list waits under this one)
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens(), "{:#?}", screen(&wp));
    // Create Directory: Enter is No
    wp.cwd = d.clone();
    f(&mut wp, F::List);
    f(&mut wp, F::Enter);
    keys(&mut wp, "hFresh");
    f(&mut wp, F::Enter);
    assert!(screen(&wp).join("\n").contains("Create Directory"));
    f(&mut wp, F::Enter);
    assert!(!d.join("Fresh").exists() && screen(&wp).join("\n").contains("File Manager"));
    keys(&mut wp, "hFresh");
    f(&mut wp, F::Enter);
    keys(&mut wp, "y");
    assert!(d.join("Fresh").is_dir());
    assert_eq!(wp.cwd, d);
    assert!(screen(&wp).join("\n").to_lowercase().contains("fresh"), "{:#?}", screen(&wp));
    // two new levels: refused, and said so over the File Manager
    keys(&mut wp, "h");
    keys(&mut wp, &PathBuf::from("no").join("deep").display().to_string());
    f(&mut wp, F::Enter);
    keys(&mut wp, "y");
    assert!(!d.join("no").exists() && screen(&wp).join("\n").contains("ERROR: Path not found"), "{:#?}", screen(&wp));
    f(&mut wp, F::Home);
    assert!(!screen(&wp).join("\n").contains("ERROR"));
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens());
    // "=" in the field: what was made stands there
    f(&mut wp, F::List);
    keys(&mut wp, "=Third");
    f(&mut wp, F::Enter);
    keys(&mut wp, "y");
    let s = screen(&wp).join("\n");
    assert!(d.join("Third").is_dir() && s.contains("Specify File Manager List") && s.contains("Third"), "{s}");
    assert_eq!(wp.cwd, d);
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------------------------------------ subdocuments

#[test]
fn subdocument_boxes_on_the_screen() {
    let (mut wp, d) = wp("51", "sub");
    std::fs::write(d.join("CHAPA.txt"), "one two\nsecond").unwrap();
    keys(&mut wp, "Master before");
    f(&mut wp, F::MarkText);
    keys(&mut wp, "2CHAPA.txt");
    f(&mut wp, F::Enter);
    keys(&mut wp, "tail");
    let s = screen(&wp);
    // (the margin of the paper that is on the screen)
    let x = s[0].len() - "Master before".len();
    assert_eq!(s[0].trim(), "Master before");
    assert_eq!(s[1], format!("┌{}┐", "─".repeat(78)));
    assert_eq!(s[2], format!("│ Subdoc: CHAPA.txt{}│", " ".repeat(60)));
    assert_eq!(s[3], format!("└{}┘", "─".repeat(78)));
    // what follows the code goes on below the box, in its column
    assert_eq!(s[4], format!("{}tail", " ".repeat(x + 13)));
    assert_eq!(cursor(&wp), (x + 17, 4));
    // the cursor passes the code as one: in front of it above the box
    for _ in 0..4 {
        f(&mut wp, F::Left);
    }
    assert_eq!(cursor(&wp), (x + 13, 4));
    f(&mut wp, F::Left);
    assert_eq!(cursor(&wp), (x + 13, 0));
    f(&mut wp, F::Left);
    assert_eq!(cursor(&wp), (x + 12, 0));
    // a click below the box goes there
    let i = wp.doc_index_at(x + 15, 4).unwrap();
    assert_eq!(wp.ed_ref().doc.els[i], El::Ch('i'));
    assert!(wp.doc_index_at(5, 2).is_none());
    // Backspace below the box and Del above it ask for the code
    f(&mut wp, F::Right);
    assert_eq!(cursor(&wp), (x + 13, 0));
    f(&mut wp, F::Del);
    assert!(screen(&wp)[24].starts_with("Delete [Subdoc:CHAPA.txt]? No (Yes)"), "{:#?}", screen(&wp));
    keys(&mut wp, "n");
    assert_eq!(cursor(&wp), (x + 13, 4));
    f(&mut wp, F::Backspace);
    assert!(screen(&wp)[24].starts_with("Delete [Subdoc:CHAPA.txt]? No (Yes)"), "{:#?}", screen(&wp));
    keys(&mut wp, "n");
    assert_eq!(cursor(&wp), (x + 13, 0));
    // expanded, and condensed again
    f(&mut wp, F::MarkText);
    keys(&mut wp, "63");
    let s = screen(&wp);
    assert!(s[2].starts_with("│ Subdoc Start: CHAPA.txt") && s[4].trim() == "one two" && s[5].trim() == "second", "{s:#?}");
    assert!(s[7].starts_with("│ Subdoc End: CHAPA.txt") && s[9].trim() == "tail", "{s:#?}");
    f(&mut wp, F::MarkText);
    keys(&mut wp, "64n");
    let s = screen(&wp);
    assert!(s[2].starts_with("│ Subdoc: CHAPA.txt") && s[4].trim() == "tail", "{s:#?}");
    // on paper it takes no room
    let e = wp.ed_ref();
    let l = &e.layout;
    assert!(l.lines.iter().all(|x| x.y == l.lines[0].y));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn subdocument_box_of_the_62_interface() {
    let (mut wp, d) = wp("62", "sub");
    wp.ed().doc.els = t("before");
    wp.ed().doc.els.push(m(Mark::Subdoc("SUBX".into())));
    wp.ed().doc.els.extend(t("tail\nnext"));
    wp.ed().relayout();
    wp.after_edit();
    let s = screen(&wp);
    let k = s.iter().position(|l| l.trim() == "before").unwrap();
    // as wide as the text, from the left margin
    let x = s[k].len() - "before".len();
    let at = |t: String| format!("{}{t}", " ".repeat(x));
    assert_eq!(s[k + 1], at(format!("┌{}┐", "─".repeat(63))));
    assert_eq!(s[k + 2], at(format!("│Subdoc: SUBX{}│", " ".repeat(51))));
    assert_eq!((&s[k + 4], &s[k + 5]), (&at("      tail".into()), &at("next".into())));
    wp.ed().doc.els[6] = m(Mark::SubdocStart("SUBX".into()));
    wp.ed().relayout();
    wp.after_edit();
    assert!(screen(&wp)[k + 2].trim().starts_with("│Subdoc Begin: SUBX"));
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(&d);
}

/// With line spacing the blank rows stand below the box and the rest of the
/// line; a document with text columns keeps its boxes.
#[test]
fn subdocument_box_with_line_spacing_and_columns() {
    let (mut wp, d) = wp("51", "subls");
    let mut els = vec![c(Code::LineSpacing(200))];
    els.extend(t("before"));
    els.push(m(Mark::Subdoc("S".into())));
    els.extend(t("tail\nnext"));
    wp.ed().doc.els = els;
    wp.ed().relayout();
    wp.after_edit();
    let s = screen(&wp);
    assert!(s[0].trim() == "before" && s[2].starts_with("│ Subdoc: S") && s[4].trim() == "tail" && s[5].is_empty() && s[6].trim() == "next", "{s:#?}");
    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------------------------------------ recovery

fn snapshots() -> Vec<PathBuf> {
    // (the folder of this run: the first test that needs it makes it, maybe
    // in a settings folder of its own)
    std::fs::read_dir(crate::history::own_dir()).into_iter().flatten().flatten().map(|x| x.path()).filter(|p| p.extension().is_some_and(|x| x == "bsw")).collect()
}

fn due(wp: &mut Wp) {
    wp.timers.last_recovery = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(3600)).unwrap();
    wp.maybe_backup();
}

/// Has a recovery copy of one of the documents of `wp` been written?
fn copies(wp: &Wp) -> usize {
    let all = snapshots();
    wp.docs.iter().filter(|e| all.iter().any(|p| p.file_name().unwrap().to_string_lossy().contains(&e.doc.id))).count()
}

/// Forum post 96: a setting that changes the format of new documents (the
/// font, the justification) counted as a change of all nine empty
/// documents; each got a recovery copy, and leaving removed only one.
#[test]
fn a_changed_setting_leaves_no_recovery_copy() {
    let (mut wp, d) = wp("51", "rec");
    due(&mut wp);
    let mut s = wp.settings.clone();
    s.font.initial = Some(FontSpec { name: "Helvetica".into(), size_cpt: 1000 });
    s.apply(&mut wp);
    due(&mut wp);
    assert_eq!(copies(&wp), 0);
    assert!(wp.docs.iter().all(|e| !e.modified));
    // a letter typed: a copy; deleted again: none
    keys(&mut wp, "x");
    due(&mut wp);
    assert_eq!(copies(&wp), 1);
    f(&mut wp, F::Backspace);
    due(&mut wp);
    assert_eq!(copies(&wp), 0);
    let _ = std::fs::remove_dir_all(&d);
}

/// The nine copies a version up to 2.0.12 left behind are not asked about;
/// a real one is, and one key answers.
#[test]
fn blank_recovery_copies_are_not_asked_about() {
    let (mut wp, d) = wp("51", "blank");
    let dir = crate::history::recovery_dir().join(format!("k2-{}", new_doc_id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("owner.lock"), "").unwrap();
    let mut blank = vec![];
    for k in 0..4 {
        let mut doc = Document::new();
        doc.id = new_doc_id();
        blank.push(dir.join(format!("doc{k}-{}.bsw", doc.id)));
        std::fs::write(&blank[k], format!("#PATH \n{}", crate::stream::write(&doc))).unwrap();
    }
    let mut doc = Document::from_text("kept text");
    doc.id = new_doc_id();
    let real = dir.join(format!("doc5-{}.bsw", doc.id));
    std::fs::write(&real, format!("#PATH \n{}", crate::stream::write(&doc))).unwrap();
    wp.offer_recoveries();
    assert!(blank.iter().all(|p| !p.exists()));
    // (copies of other tests may be asked about too: No to all of them)
    let mut n = 0;
    while wp.has_screens() {
        assert!(screen(&wp)[24].starts_with("Recover "), "{:#?}", screen(&wp));
        keys(&mut wp, "n");
        n += 1;
        assert!(n < 50);
    }
    assert!(n >= 1 && !real.exists());
    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------------------------------------ table of authorities

/// A WordPerfect 5.1 file of these body bytes.
fn wp5(body: &[u8]) -> Document {
    let mut b = vec![0xFF, b'W', b'P', b'C', 16, 0, 0, 0, 1, 10, 0, 1, 0, 0, 0, 0];
    b.extend_from_slice(body);
    crate::wp5::read(&b).unwrap()
}

/// A mark `D7 04`: section, short form, full form (bytes as 5.1 stores them).
fn toa(section: u8, short: &str, full: &[u8]) -> Vec<u8> {
    let mut p = vec![section, 0];
    p.extend(short.bytes());
    p.push(0);
    p.extend_from_slice(full);
    let n = (p.len() as u16 + 4).to_le_bytes();
    let mut v = vec![0xD7, 4, n[0], n[1]];
    v.extend(p);
    v.extend([n[0], n[1], 4, 0xD7]);
    v
}

/// A definition `D7 02` as 5.1 writes it.
fn def(section: u8, options: u8) -> Vec<u8> {
    vec![0xD7, 2, 10, 0, 0x30 | section, options, 0, 0, 0, 0, 10, 0, 2, 0xD7]
}

fn generated(mut d: Document) -> Vec<String> {
    generate_with(&mut d, &mut |d| crate::layout::layout(d, &crate::layout::MonoMetrics), &|_| None);
    let at = d.els.iter().position(|e| matches!(e, El::Code(Code::Mark(Mark::DefToA { .. })))).unwrap();
    vec![crate::ui::els_to_prompt(&d.els[at..])]
}

/// Forum post 98.  A full form starts with codes that hold NUL bytes (an
/// indent, what 5.1 keeps about its lines): all of it was lost.  The bytes
/// of the codes are those the real 5.1 wrote.
#[test]
fn full_forms_of_a_real_file() {
    let indent = [0xC2, 0x01, 0x58, 0x02, 0x08, 0x07, 0x08, 0x07, 0x0F, 0x00, 0xC2];
    let state = [0xD4, 0x01, 0x0C, 0x00, 0x00, 0x06, 0x96, 0x00, 0x32, 0x00, 0x00, 0x00, 0x0C, 0x00, 0x01, 0xD4];
    let und = |s: &str| [&[0xC3, 0x0E, 0xC3][..], s.as_bytes(), &[0xC4, 0x0E, 0xC4]].concat();
    let mut b = b"text ".to_vec();
    b.extend(toa(0, "Ash", &[&state[..], &und("Ash v. Birch"), b", 12 Rep. 34\x0A(1990)"].concat()));
    b.extend(b"Ash v. Birch\x0A");
    b.extend(toa(0, "Cedar", &[&indent[..], b"Cedar v. Elm", &[0xC6, 0xD0, 0x20, 0x08, 0x07, 0xC6], b"\x0A"].concat()));
    b.extend([0x0C]);
    b.extend(toa(0x20, "ASH", b""));
    b.extend(toa(0x20, "Fir", b""));
    b.extend([0x0C]);
    let with = |o: u8| wp5(&[b.clone(), def(0, o)].concat());
    let d = with(0x10);
    let fulls: Vec<String> = d.els.iter().filter_map(|e| if let El::Code(Code::Mark(Mark::ToA { section: 1, full, .. })) = e { Some(full_plain(full)) } else { None }).collect();
    assert_eq!(fulls, ["Ash v. Birch, 12 Rep. 34\n(1990)", " Cedar v. Elm\n"]);
    // no dot leaders, no underlining, a blank line between (the options of the file)
    let has = |d: &Document, dots: bool, underline: bool, blank: bool| d.els.contains(&m(Mark::DefToA { section: 1, dots, underline, blank }));
    assert!(has(&d, false, false, true));
    let g = generated(d).join("\n");
    assert!(g.contains("(1990)[Flsh Rgt]1, 2[HRt]") && !g.contains("[UND]"), "{g}");
    assert!(g.contains("*Fir[Flsh Rgt]2[HRt]"), "{g}");
    // every option by itself
    assert!(has(&with(3), true, true, false) && has(&with(0x12), true, false, true) && has(&with(1), false, true, false) && has(&with(0), false, false, false));
    let g = generated(with(3)).join("\n");
    assert!(g.contains("[UND]Ash v. Birch[und]"), "{g}");
    // written and read again: the same
    let d = with(3);
    let again = crate::wp5::read(&crate::wp5w::write(&d)).unwrap();
    let marks = |d: &Document| d.els.iter().filter(|e| matches!(e, El::Code(Code::Mark(_)))).cloned().collect::<Vec<_>>();
    assert_eq!(marks(&again), marks(&d));
    // a definition written by 2.0.12 and before
    let old = |s: u8| wp5(&[0xD7, 2, 10, 0, 0x30, s, s, s, s, s, 10, 0, 2, 0xD7]);
    assert!(has(&old(4), true, false, true) && has(&old(3), false, false, true));
}

#[test]
fn marks_in_notes_and_pages_in_a_row() {
    let mut els = t("a");
    els.push(m(Mark::ToA { section: 1, short: "Oak".into(), full: "Oak v. Pine".into() }));
    let short = || m(Mark::ToA { section: 0, short: "oak".into(), full: String::new() });
    let idx = || m(Mark::Index { heading: "trees".into(), sub: String::new() });
    els.push(idx());
    els.push(c(Code::HPg));
    els.push(c(Code::Note { kind: NoteKind::Foot, els: [t("see"), vec![short(), idx()]].concat() }));
    els.push(c(Code::HPg));
    els.extend([short(), idx(), c(Code::HPg), c(Code::HPg), short(), idx(), c(Code::HPg)]);
    els.push(m(Mark::DefToA { section: 1, dots: false, underline: false, blank: false }));
    els.push(m(Mark::EndDef));
    els.push(m(Mark::DefIndex { style: 3, concordance: String::new() }));
    let mut d = Document::new();
    d.els = els;
    let g = generated(d).join("\n");
    assert!(g.contains("Oak v. Pine[Flsh Rgt]1-3, 5[HRt]"), "{g}");
    assert!(g.contains("trees[Flsh Rgt]1-3, 5[HRt]"), "{g}");
}

/// The full form keeps its codes, through the edit screen and our own file.
#[test]
fn full_form_text_with_codes() {
    let els = [vec![c(Code::Indent), c(Code::AttrOn(Attr::Underline))], t("A\tb"), vec![c(Code::AttrOff(Attr::Underline)), c(Code::HRt)], t("c")].concat();
    let s = full_text(&els);
    assert_eq!(full_els(&s), els);
    assert_eq!(full_plain(&s), " A\tb\nc");
    // an end without a start is left out, a start without an end is closed
    assert_eq!(full_text(&[t("a"), vec![c(Code::AttrOff(Attr::Bold))]].concat()), "a");
    assert_eq!(full_els(&full_text(&[vec![c(Code::AttrOn(Attr::Bold))], t("a")].concat())).last(), Some(&c(Code::AttrOff(Attr::Bold))));
    let mut d = Document::new();
    d.els = vec![m(Mark::ToA { section: 2, short: "x".into(), full: s.clone() })];
    assert_eq!(crate::stream::read(&crate::stream::write(&d)).unwrap().els, d.els);
}
