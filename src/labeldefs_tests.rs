//! The built-in label sheets, the Labels list of the 6.x interface, Location
//! and Prompt to Load in both interfaces, and the question before printing.

use super::*;
use crate::doc::Document;
use crate::fmt::{default_papers, save_papers};
use crate::keys::{Func as F, Input};
use std::sync::Mutex;

/// The tests that change the paper files take turns.
static FILES: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    FILES.lock().unwrap_or_else(|e| e.into_inner())
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        match c {
            '\n' => wp.input(Input::Func(F::Enter)),
            c => wp.input(Input::Char(c)),
        };
    }
}

fn open(boxes: bool) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    Wp::new(80, 25)
}

fn paper(wp: &Wp) -> Option<Paper> {
    wp.ed_ref().doc.els.iter().find_map(|e| match e {
        El::Code(Code::Fmt(Fmt::Paper(p))) => Some(p.clone()),
        _ => None,
    })
}

fn sheet(name: &str) -> PaperDef {
    predefined().into_iter().find(|d| d.name.starts_with(name)).unwrap_or_else(|| panic!("no {name}"))
}

/// A paper definition of the user's for one test (removed by `drop_def`).
fn add_def(name: &str, labels: bool) -> PaperDef {
    let mut v = load_papers();
    v.retain(|d| d.name != name);
    let mut d = PaperDef { name: name.into(), paper: Paper { w: 9001, h: 12001, ty: "Bond".into(), labels: None } };
    if labels {
        d.paper.ty = "Labels".into();
        d.paper.labels = Some(Labels::default());
    }
    v.push(d.clone());
    save_papers(&v);
    d
}

fn drop_def(name: &str) {
    let mut v = load_papers();
    v.retain(|d| d.name != name);
    save_papers(&v);
    set_handling(name, Handling::default());
}

/// Down until the cursor is on `name` (the lists of the 6.x interface).
fn go_to(wp: &mut Wp, name: &str) {
    for _ in 0..80 {
        if chosen(wp).as_deref() == Some(name) {
            return;
        }
        wp.input(Input::Func(F::Down));
    }
    panic!("{name} not reached:\n{}", screen(wp));
}

/// The name under the cursor of the screen.
fn chosen(wp: &Wp) -> Option<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let (x, y) = g.cursor?;
    let row: String = g.cells[y * g.cols..(y + 1) * g.cols].iter().map(|c| c.ch).collect();
    let rest: String = row.chars().skip(x).collect();
    Some(rest.split("  ").next().unwrap_or("").trim().to_string())
}

#[test]
fn the_sheets_are_consistent() {
    let v = predefined();
    assert!(v.len() >= 30, "{}", v.len());
    let tol = 24; // 0.02"
    let mut names = std::collections::HashSet::new();
    for d in &v {
        let l = d.paper.labels.as_ref().unwrap();
        let (c, r) = (l.cols as i32, l.rows as i32);
        assert!(l.left >= 0 && l.top >= 0 && l.gap_col >= 0 && l.gap_row >= 0, "{}", d.name);
        assert!(l.left + c * l.w + (c - 1) * l.gap_col <= d.paper.w + tol, "{}: too wide", d.name);
        assert!(l.top + r * l.h + (r - 1) * l.gap_row <= d.paper.h + tol, "{}: too long", d.name);
        assert!(l.ml + l.mr < l.w && l.mt + l.mb < l.h && l.ml >= 0 && l.mr >= 0 && l.mt >= 0 && l.mb >= 0, "{}: margins", d.name);
        assert_eq!(d.paper.ty, "Labels");
        assert!(names.insert(d.name.clone()), "{} twice", d.name);
        assert!(!default_papers().iter().any(|p| p.name == d.name), "{}", d.name);
        assert!(d.name.chars().count() <= 33, "{}: too long for the list", d.name);
    }
    // 5160: 3 x 10 of 2.625" x 1", 0.5" from the top, 0.1875" from the left, 0.125" apart
    let l = sheet("5160").paper.labels.unwrap();
    assert_eq!((l.cols, l.rows, l.w, l.h, l.top, l.left, l.gap_col, l.gap_row), (3, 10, 3150, 1200, 600, 225, 150, 0));
}

#[test]
fn the_labels_list_shows_both_and_selects() {
    let _g = lock();
    let mut wp = open(true);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "35");
    let s = screen(&wp);
    let mine = s.lines().position(|l| l.contains("Labels 3 x 10 (Letter)"));
    let ready = s.lines().position(|l| l.contains("5160 / 8160 Address 3 x 10") && l.contains("built-in"));
    assert!(mine.is_some() && ready.is_some() && mine < ready, "the user's first, then the built-in ones:\n{s}");
    assert!(s.contains("Location: Continuous") && s.contains("Prompt to Load: No"), "{s}");
    // Name Search finds a built-in sheet and inserts its code
    keys(&mut wp, "n5160\n");
    let p = paper(&wp).expect("a paper code");
    assert_eq!(p, sheet("5160").paper);
    assert_eq!(p.labels.as_ref().map(|l| (l.cols, l.rows)), Some((3, 10)));
    // 1 Select on a built-in sheet chosen with the arrows
    let mut wp = open(true);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "35");
    go_to(&mut wp, "L7160 Address 3 x 7");
    assert!(screen(&wp).contains("Paper Type: Labels (built-in)"), "{}", screen(&wp));
    keys(&mut wp, "1");
    assert_eq!(paper(&wp), Some(sheet("L7160").paper));
    crate::dlg::set(false);
}

#[test]
fn edit_copies_a_built_in_sheet_and_delete_refuses() {
    let _g = lock();
    let name = "5163 / 8163 Shipping 2 x 5";
    drop_def(name);
    drop_def("My Shipping");
    let before = load_papers().len();
    // Delete: refused, nothing asked, nothing changed
    let mut wp = open(true);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "35");
    go_to(&mut wp, name);
    keys(&mut wp, "4");
    assert!(!screen(&wp).contains("Delete paper definition?"), "{}", screen(&wp));
    assert_eq!(load_papers().len(), before);
    // Edit: the user's copy, with all of the label definition in the box
    keys(&mut wp, "3");
    let s = screen(&wp);
    for w in ["1. Label Description", "2. Label Paper Size", "3. Label Size", "4. Number of Labels", "5. Top Left Corner", "6. Distance Between Labels", "7. Label Margins", "I. Printer Info"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    let v = load_papers();
    assert_eq!(v.len(), before + 1);
    assert_eq!(v.last().unwrap().name, name);
    // a new description and paper size, then F7
    keys(&mut wp, "1My Shipping\n");
    keys(&mut wp, "28.5\" x 14\"\n");
    wp.input(Input::Func(F::Exit));
    let v = load_papers();
    let d = v.iter().find(|d| d.name == "My Shipping").unwrap_or_else(|| panic!("{v:?}"));
    assert_eq!((d.paper.w, d.paper.h), (10200, 16800));
    assert_eq!(d.paper.labels, sheet("5163").paper.labels);
    // the table itself is as it was
    assert_eq!(sheet("5163").paper.h, 13200);
    drop_def("My Shipping");
    crate::dlg::set(false);
}

#[test]
fn the_paper_list_of_5_1_is_unchanged() {
    let _g = lock();
    let mut wp = open(false);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "27");
    let s = screen(&wp);
    assert!(s.starts_with("Format: Paper Size/Type"), "{s}");
    let rows = s.lines().skip(3).take(wp.rows - 5).filter(|l| !l.trim().is_empty()).count();
    assert_eq!(rows, load_papers().len().min(wp.rows - 5), "{s}");
    for d in predefined() {
        assert!(!s.contains(&d.name), "{} in the 5.1 list:\n{s}", d.name);
    }
    // the defaults alone (no file of the user's): the same 19 rows as always
    assert_eq!(default_papers().len(), 19);
}

#[test]
fn the_feed_is_kept_renamed_and_deleted_with_the_definition() {
    let _g = lock();
    let _ = open(false);
    add_def("Feed Test A", false);
    let h = Handling { location: 1, bin: 3, prompt: true };
    set_handling("Feed Test A", h);
    assert_eq!(handling("Feed Test A"), h);
    assert_eq!(handling("Feed Test B"), Handling::default());
    // renamed
    let mut v = load_papers();
    v.iter_mut().filter(|d| d.name == "Feed Test A").for_each(|d| d.name = "Feed Test B".into());
    save_papers(&v);
    keep_handling("Feed Test A", "Feed Test B", h);
    assert_eq!(handling("Feed Test A"), Handling::default());
    assert_eq!(handling("Feed Test B"), h);
    // deleted in the 5.1 list
    let mut wp = open(false);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "27");
    for _ in 0..load_papers().iter().position(|d| d.name == "Feed Test B").unwrap() {
        wp.input(Input::Func(F::Down));
    }
    keys(&mut wp, "4y");
    assert!(!load_papers().iter().any(|d| d.name == "Feed Test B"));
    assert_eq!(handling("Feed Test B"), Handling::default());
}

#[test]
fn load_prompts_names_the_papers_to_load() {
    let pc = |p: &Paper| El::Code(Code::Fmt(Fmt::Paper(p.clone())));
    let def = |n: &str, w: i32| PaperDef { name: n.into(), paper: Paper { w, h: 13200, ty: "Standard".into(), labels: None } };
    let mut defs = vec![def("Plain", 10200), def("Asks", 10000), def("By Hand", 9000), def("Bin Two", 8000)];
    defs.extend(predefined());
    let feed = |n: &str| match n {
        "Asks" => Handling { prompt: true, ..Default::default() },
        "By Hand" => Handling { location: 2, ..Default::default() },
        "Bin Two" => Handling { location: 1, bin: 2, prompt: false },
        n if n.starts_with("5160") => Handling { prompt: true, ..Default::default() },
        _ => Handling::default(),
    };
    let mut doc = Document::new();
    doc.initial_codes = vec![pc(&defs[1].paper)];
    let odd = Paper { w: 7777, h: 7777, ty: "Standard".into(), labels: None };
    doc.els = vec![pc(&defs[0].paper), El::Ch('a'), pc(&defs[2].paper), pc(&defs[3].paper), pc(&odd), pc(&defs[1].paper), pc(&sheet("5160").paper), pc(&defs[2].paper)];
    assert_eq!(prompts_in(&doc, &defs, feed), vec!["Asks".to_string(), "By Hand".into(), "5160 / 8160 Address 3 x 10".into()]);
    assert!(prompts_in(&Document::new(), &defs, feed).is_empty());
    // a bin alone does not ask
    assert!(Handling { location: 1, bin: 4, prompt: false }.location_text() == "Bin 4" && !Handling { location: 1, bin: 4, prompt: false }.asks());
}

#[test]
fn the_question_before_printing() {
    let _g = lock();
    let mut wp = open(false);
    let d = add_def("Feed Test Print", false);
    set_handling(&d.name, Handling { location: 2, bin: 0, prompt: false });
    wp.ed().doc.els = vec![El::Code(Code::Fmt(Fmt::Paper(d.paper.clone()))), El::Ch('x')];
    assert_eq!(load_prompts(&wp.ed_ref().doc), vec!["Feed Test Print".to_string()]);
    // (a test never prints; Esc stops before anything is sent)
    let mut ask = ask_before_print(&wp, |_| panic!("printed"));
    let mut g = Grid::new(80, 25, wp.theme.normal);
    ask.draw(&wp, &mut g);
    let s: String = g.cells.iter().map(|c| c.ch).collect();
    assert!(s.contains("Load the paper \"Feed Test Print\" into the printer; G Go, Esc Stop"), "{s}");
    assert!(matches!(ask.input(&mut wp, &Input::Func(F::Esc)), Outcome::Close));
    crate::dlg::set(true);
    let mut g = Grid::new(80, 25, wp.theme.normal);
    ask.draw(&wp, &mut g);
    let s = g.cells.chunks(80).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>().join("\n");
    assert!(s.contains("Load Paper") && s.contains(" Go ") && s.contains(" Stop "), "{s}");
    // the focus on Go; Tab takes it to Stop, Enter there stops
    let bg = |g: &Grid, w: &str| {
        let s = g.cells.chunks(80).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>();
        let (row, l) = s.iter().enumerate().find(|(_, l)| l.contains(w)).unwrap();
        g.cells[row * 80 + l[..l.find(w).unwrap()].chars().count() + 1].bg
    };
    assert_eq!(bg(&g, " Go "), crate::dlg::SEL.bg);
    assert!(matches!(ask.input(&mut wp, &Input::Func(F::Tab)), Outcome::Keep));
    let mut g = Grid::new(80, 25, wp.theme.normal);
    ask.draw(&wp, &mut g);
    assert!(bg(&g, " Stop ") == crate::dlg::SEL.bg && bg(&g, " Go ") != crate::dlg::SEL.bg);
    assert!(matches!(ask.input(&mut wp, &Input::Func(F::Enter)), Outcome::Close));
    crate::dlg::set(false);
    drop_def("Feed Test Print");
    assert!(load_prompts(&wp.ed_ref().doc).is_empty());
}

#[test]
fn location_and_prompt_in_the_edit_screens() {
    let _g = lock();
    // 5.1: Format: Edit Paper Definition, 4 Prompt to Load, 5 Location (2 Bin Number, then the bin)
    let mut wp = open(false);
    add_def("Feed Test Edit", false);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "27");
    for _ in 0..load_papers().iter().position(|d| d.name == "Feed Test Edit").unwrap() {
        wp.input(Input::Func(F::Down));
    }
    keys(&mut wp, "5");
    let s = screen(&wp);
    for w in ["Format: Edit Paper Definition", "1 - Paper Size", "2 - Paper Type", "4 - Prompt to Load", "5 - Location", "8 - Labels", "Continuous"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    keys(&mut wp, "4y5");
    let s = screen(&wp);
    assert!(s.contains("Format: Location") && s.contains("2 - Bin Number") && s.contains("3 - Manual"), "{s}");
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("Bin number:"), "{}", screen(&wp));
    keys(&mut wp, "3\n");
    assert!(screen(&wp).contains("Bin 3"), "{}", screen(&wp));
    wp.input(Input::Func(F::Exit));
    assert_eq!(handling("Feed Test Edit"), Handling { location: 1, bin: 3, prompt: true });
    // 6.x: Edit Paper Size/Type, 4 Paper Location, 5 Prompt to Load
    let mut wp = open(true);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "34");
    go_to(&mut wp, "Feed Test Edit");
    keys(&mut wp, "3");
    let s = screen(&wp);
    for w in ["1. Paper Name", "2. Paper Type", "3. Paper Size", "4. Paper Location", "5. Prompt to Load", "Bin 3", "Yes"] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    keys(&mut wp, "5n43");
    wp.input(Input::Func(F::Exit));
    assert_eq!(handling("Feed Test Edit"), Handling { location: 2, bin: 3, prompt: false });
    drop_def("Feed Test Edit");
    // 6.x Labels: Edit, I Printer Info, 1 Location, 2 Prompt to Load
    add_def("Feed Test Label", true);
    let mut wp = open(true);
    wp.input(Input::Func(F::Format));
    keys(&mut wp, "35");
    go_to(&mut wp, "Feed Test Label");
    keys(&mut wp, "3i");
    let s = screen(&wp);
    assert!(s.contains("Labels Printer Info") && s.contains("1. Location") && s.contains("2. Prompt to Load"), "{s}");
    keys(&mut wp, "13");
    keys(&mut wp, "2y");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert_eq!(handling("Feed Test Label"), Handling { location: 2, bin: 0, prompt: true });
    drop_def("Feed Test Label");
    crate::dlg::set(false);
}
