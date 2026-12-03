//! Search and Replace with the options of 6.x: in the prompts of 5.1 (the
//! extras F5, Shift-F5, Shift-F1) and in the boxes of the 6.2 interface.

use crate::doc::{Code, El, Justify};
use crate::keys::{Func as F, Input};
use crate::search62 as s62;
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

/// A document with `text`, the cursor at its top.
fn doc(boxes: bool, text: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(boxes);
    crate::dlg::set_extras(true);
    s62::set_opts(s62::Opts::default());
    keys(&mut wp, text);
    wp.ed().cursor = 0;
    wp
}

fn text(wp: &Wp) -> String {
    wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
}

/// F2, the text, F2: where the cursor stands then.
fn search(wp: &mut Wp, what: &str) -> usize {
    f(wp, F::SearchFwd);
    keys(wp, what);
    f(wp, F::SearchFwd);
    wp.ed_ref().cursor
}

#[test]
fn small_letters_find_capitals_and_capitals_only_themselves() {
    for boxes in [false, true] {
        let mut wp = doc(boxes, "a Cat and a cat");
        assert_eq!(search(&mut wp, "cat"), 5, "boxes {boxes}");
        wp.ed().cursor = 0;
        assert_eq!(search(&mut wp, "Cat"), 5);
        assert_eq!(search(&mut wp, "Cat"), 5, "no second Cat");
        assert!(wp.message.as_deref().unwrap_or("").contains("Not found"));
    }
    crate::dlg::set(false);
}

#[test]
fn case_sensitive_and_whole_words_from_the_5_1_prompt() {
    let mut wp = doc(false, "a Cat, a category and a cat");
    // Shift-F1 over the prompt: 1 Case Sensitive
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::Setup);
    let s = screen(&wp);
    assert!(s.contains("Case Sensitive: No") && s.contains("Whole Words Only: No") && s.contains("Limit Number of Matches: None"), "{s}");
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("Case Sensitive: Yes"));
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("-> Srch:"), "the prompt is back");
    keys(&mut wp, "cat");
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 12, "the Cat with a capital is passed over");
    // 2 Whole Words Only: "category" is no match
    wp.ed().cursor = 8;
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::Setup);
    keys(&mut wp, "2");
    f(&mut wp, F::Enter);
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 27);
    s62::set_opts(s62::Opts::default());
}

#[test]
fn with_the_extras_hidden_the_prompt_is_that_of_5_1() {
    let mut wp = doc(false, "a Cat and a cat");
    let mut o = s62::Opts::default();
    o.case = true;
    s62::set_opts(o);
    crate::dlg::set_extras(false);
    f(&mut wp, F::SearchFwd);
    let before = screen(&wp);
    for k in [F::List, F::DateOutline, F::Setup] {
        f(&mut wp, k);
        assert_eq!(screen(&wp), before, "{k:?} does nothing");
    }
    keys(&mut wp, "cat");
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 5, "no option is in force");
    assert!(s62::parse("[Just:Center]").iter().all(|e| s62::pat_of(e).is_none()));
    crate::dlg::set_extras(true);
    s62::set_opts(s62::Opts::default());
}

#[test]
fn the_list_of_codes_puts_a_code_into_the_prompt() {
    let mut wp = doc(false, "one");
    wp.ed().cursor = 3;
    wp.ed().insert_code(Code::Just(Justify::Center));
    keys(&mut wp, "two");
    wp.ed().cursor = 0;
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::List);
    let s = screen(&wp);
    assert!(s.contains("Search Codes") && s.contains("[AdvDn]"), "{s}");
    keys(&mut wp, "j");
    assert!(s62::code_items().contains(&"[Just]".to_string()));
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("-> Srch: [Just]"), "{}", screen(&wp));
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 4, "behind the code");
}

#[test]
fn a_code_with_a_value_is_found_and_gets_another_value() {
    let mut wp = doc(false, "one");
    wp.ed().cursor = 3;
    wp.ed().insert_code(Code::LRMargin { left: 1200, right: 1200 });
    keys(&mut wp, "two");
    wp.ed().insert_code(Code::LRMargin { left: 1800, right: 1200 });
    keys(&mut wp, "three");
    wp.ed().cursor = 0;
    // Shift-F5 over the prompt: the codes with a value
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::DateOutline);
    assert!(screen(&wp).contains("Specific Codes"));
    keys(&mut wp, "l");
    f(&mut wp, F::Enter);
    keys(&mut wp, "1.5");
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("[Lft Mar:1.5\"]"), "{}", screen(&wp));
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 8, "the first margin code is another one");
    // replace: the value changes, the right margin stays
    wp.ed().cursor = 0;
    f(&mut wp, F::Replace);
    keys(&mut wp, "n[Lft Mar:1.5\"]");
    f(&mut wp, F::SearchFwd);
    keys(&mut wp, "[Lft Mar:2\"]");
    f(&mut wp, F::SearchFwd);
    let m: Vec<(i32, i32)> = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::LRMargin { left, right }) = e { Some((*left, *right)) } else { None }).collect();
    assert_eq!(m, vec![(1200, 1200), (2400, 1200)]);
    // a justification by its value
    wp.ed().insert_code(Code::Just(Justify::Center));
    wp.ed().cursor = 0;
    wp.last_search = s62::parse("[Just:Full]");
    assert!(!wp.do_search(true));
    wp.last_search = s62::parse("[Just:Center]");
    assert!(wp.do_search(true));
    // a code of the list without a value cannot be put into the text
    assert!(!s62::rep_ok(&s62::parse("[Just]")) && s62::rep_ok(&s62::parse("[Just:Left]")));
}

#[test]
fn a_limit_stops_the_replace() {
    let mut wp = doc(false, "x x x x x");
    let mut o = s62::Opts::default();
    o.limit = 2;
    s62::set_opts(o);
    f(&mut wp, F::Replace);
    keys(&mut wp, "nx");
    f(&mut wp, F::SearchFwd);
    keys(&mut wp, "yy");
    f(&mut wp, F::SearchFwd);
    assert_eq!(text(&wp), "yy yy x x x");
    // with Confirm the matches not replaced count too
    wp.ed().cursor = 0;
    f(&mut wp, F::Replace);
    keys(&mut wp, "yx");
    f(&mut wp, F::SearchFwd);
    keys(&mut wp, "z");
    f(&mut wp, F::SearchFwd);
    keys(&mut wp, "ny");
    assert!(!wp.has_screens(), "two matches were shown");
    assert_eq!(text(&wp), "yy yy x z x");
    s62::set_opts(s62::Opts::default());
}

#[test]
fn the_box_search_of_6_2() {
    let mut wp = doc(true, "a Cat, a category and a cat");
    f(&mut wp, F::SearchFwd);
    let s = screen(&wp);
    for want in ["Search", "Search For:", "Backward Search", "Case Sensitive Search", "Find Whole Words Only", "Extended Search", "Codes... F5", "Specific Codes... Shft+F5", "Search F2"] {
        assert!(s.contains(want), "no {want} in\n{s}");
    }
    assert!(!s.contains("Replace With"));
    // the text, Enter leaves the field, the letters check, F2 searches
    keys(&mut wp, "cat");
    f(&mut wp, F::Enter);
    keys(&mut wp, "cw");
    let s = screen(&wp);
    assert!(s.contains("[X] Case Sensitive Search") && s.contains("[X] Find Whole Words Only"), "{s}");
    f(&mut wp, F::SearchFwd);
    assert!(!wp.has_screens());
    assert_eq!(wp.ed_ref().cursor, 27);
    // Shift-F2: Backward Search is checked; the choices are remembered
    wp.ed().cursor = 8;
    f(&mut wp, F::SearchBack);
    let s = screen(&wp);
    assert!(s.contains("[X] Backward Search") && s.contains("[X] Case Sensitive Search"), "{s}");
    f(&mut wp, F::Enter);
    keys(&mut wp, "cw");
    f(&mut wp, F::SearchFwd);
    assert_eq!(wp.ed_ref().cursor, 2, "backward, any case, part of a word: Cat");
    // F5 in the box: the list of codes
    f(&mut wp, F::SearchFwd);
    f(&mut wp, F::List);
    assert!(screen(&wp).contains("Search Codes"));
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens());
    s62::set_opts(s62::Opts::default());
    crate::dlg::set(false);
}

#[test]
fn the_box_search_and_replace_of_6_2() {
    let mut wp = doc(true, "x x x x");
    f(&mut wp, F::Replace);
    let s = screen(&wp);
    for want in ["Search and Replace", "Search For:", "Replace With:", "Confirm Replacement", "Limit Number of Matches:", "Replace F2"] {
        assert!(s.contains(want), "no {want} in\n{s}");
    }
    // the keys of the prompts: text, F2, new text, F2
    keys(&mut wp, "x");
    f(&mut wp, F::SearchFwd);
    keys(&mut wp, "yy");
    f(&mut wp, F::Enter);
    keys(&mut wp, "l3");
    f(&mut wp, F::Enter);
    f(&mut wp, F::SearchFwd);
    assert!(!wp.has_screens());
    assert_eq!(text(&wp), "yy yy yy x");
    assert!(wp.message.as_deref().unwrap_or("").contains("Replacements made: 3"), "{:?}", wp.message);
    // Confirm Replacement: the question of 5.1 at every match
    s62::set_opts(s62::Opts::default());
    wp.ed().cursor = 0;
    f(&mut wp, F::Replace);
    keys(&mut wp, "yy");
    f(&mut wp, F::SearchFwd);
    keys(&mut wp, "z");
    f(&mut wp, F::Enter);
    keys(&mut wp, "f");
    f(&mut wp, F::SearchFwd);
    assert!(screen(&wp).contains("Confirm?"), "{}", screen(&wp));
    keys(&mut wp, "yny");
    assert_eq!(text(&wp), "z yy z x");
    s62::set_opts(s62::Opts::default());
    crate::dlg::set(false);
}

#[test]
fn extended_search_obeys_the_options() {
    let mut wp = doc(false, "start");
    wp.ed().cursor = 5;
    wp.ed().insert_code(Code::Note { kind: crate::doc::NoteKind::Foot, els: "a category".chars().map(El::Ch).collect() });
    keys(&mut wp, " and a cat");
    wp.ed().cursor = 0;
    let mut o = s62::Opts::default();
    o.whole = true;
    s62::set_opts(o);
    wp.last_search = s62::parse("cat");
    assert!(crate::extsearch::search(&mut wp, true));
    assert!(!wp.has_screens(), "the footnote with \"category\" is not opened");
    assert_eq!(wp.ed_ref().cursor, 16);
    s62::set_opts(s62::Opts::default());
}

#[test]
fn the_5_1_prompt_names_its_extra_keys_only_while_extras_are_shown() {
    let mut wp = doc(false, "some text");
    f(&mut wp, F::SearchFwd);
    let last = |wp: &Wp| screen(wp).lines().last().unwrap().to_string();
    assert!(last(&wp).starts_with("-> Srch:") && last(&wp).ends_with(crate::screens::SEARCH_HINT), "{}", last(&wp));
    // a long text takes the room: the hint gives way
    keys(&mut wp, &"x".repeat(40));
    assert!(!last(&wp).contains("Shift-F1"), "{}", last(&wp));
    f(&mut wp, F::Cancel);
    // extras hidden: the bottom line is that of 5.1
    crate::dlg::set_extras(false);
    f(&mut wp, F::SearchFwd);
    assert_eq!(last(&wp), "-> Srch:");
    f(&mut wp, F::Cancel);
    crate::dlg::set_extras(true);
    // an ordinary prompt never shows it
    f(&mut wp, F::Save);
    assert!(!screen(&wp).contains("Shift-F1"));
}
