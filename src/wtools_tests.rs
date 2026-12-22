//! Writing Tools of the 6.2 interface (issue 21): Disable Speller/Grammar
//! and QuickCorrect.

use crate::doc::El;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;
use crate::wtools::*;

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

fn six() -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp
}

fn text(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

#[test]
fn writing_tools_has_the_six_choices_of_6_2() {
    let mut wp = six();
    wp.input(Input::Func(F::Thesaurus));
    let s = screen(&wp);
    for w in ["Writing Tools", "1. Speller...", "2. Thesaurus...", "3. Grammar...", "4. Document Information...", "5. [ ] Disable Speller/Grammar", "(in this part of the document)", "6. QuickCorrect...", "Cancel"] {
        assert!(s.contains(w), "no {w}\n{s}");
    }
    // the arrows move the focus, Enter takes the choice: 6 QuickCorrect
    wp.input(Input::Func(F::Up));
    wp.input(Input::Func(F::Enter));
    assert!(screen(&wp).contains("QuickCorrect") && screen(&wp).contains("Replace Words as You Type"), "{}", screen(&wp));
    wp.input(Input::Func(F::Cancel));
    assert!(!wp.has_screens());
    crate::dlg::set(false);
}

#[test]
fn disable_speller_puts_a_code_and_the_same_choice_switches_back() {
    let mut wp = six();
    keys(&mut wp, "one ");
    wp.input(Input::Func(F::Thesaurus));
    keys(&mut wp, "5");
    assert!(!wp.has_screens());
    keys(&mut wp, "two ");
    let els = &wp.ed_ref().doc.els;
    assert!(els.iter().any(|e| *e == El::Code(proof(true))), "{els:?}");
    assert!(proof_off_at(els, els.len()));
    // the box shows the state at the cursor
    wp.input(Input::Func(F::Thesaurus));
    assert!(screen(&wp).contains("5. [X] Disable Speller/Grammar"), "{}", screen(&wp));
    keys(&mut wp, "i");
    keys(&mut wp, "three");
    let els = &wp.ed_ref().doc.els;
    assert!(!proof_off_at(els, els.len()) && proof_off_at(els, 6));
    // Reveal Codes shows the 6.2 name
    assert_eq!(crate::reveal::code_text(&proof(true)), "[Speller/Grammatik:Off]");
    assert_eq!(crate::reveal::code_text(&proof(false)), "[Speller/Grammatik:On]");
    crate::dlg::set(false);
}

#[test]
fn the_scan_follows_the_codes() {
    let mut els: Vec<El> = "ab".chars().map(El::Ch).collect();
    els.push(El::Code(proof(true)));
    els.extend("cd".chars().map(El::Ch));
    els.push(El::Code(proof(false)));
    els.extend("ef".chars().map(El::Ch));
    let mut s = ProofScan::at(&els, 0);
    let got: Vec<bool> = (0..els.len()).map(|i| s.off_at(&els, i)).collect();
    let want: Vec<bool> = (0..els.len()).map(|i| proof_off_at(&els, i)).collect();
    assert_eq!(got, want);
    assert_eq!(want, [false, false, false, true, true, true, false, false]);
    // a scan that starts in the middle, and one that goes back
    assert!(ProofScan::at(&els, 4).off_at(&els, 4));
    assert!(!ProofScan::at(&els, 1).off_at(&els, 1));
}

#[test]
fn the_speller_skips_text_that_is_not_checked() {
    crate::links::HEADLESS.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut d = crate::doc::Document::from_text("Teh good wrod. ");
    d.els.push(El::Code(proof(true)));
    d.els.extend("Xqzv blorft. ".chars().map(El::Ch));
    d.els.push(El::Code(proof(false)));
    d.els.extend("Zzqx end.".chars().map(El::Ch));
    let mut wp = Wp::new(80, 25);
    wp.ed().doc = d;
    wp.ed().relayout();
    // the words the Speller looks at
    let els = &wp.ed_ref().doc.els;
    let mut scan = ProofScan::at(els, 0);
    let checked: Vec<String> = crate::spell::words(els, 0, els.len()).into_iter().filter(|w| !scan.off_at(els, w.start())).map(|w| w.text).collect();
    assert!(checked.contains(&"wrod".to_string()) && checked.contains(&"Zzqx".to_string()), "{checked:?}");
    assert!(!checked.contains(&"Xqzv".to_string()) && !checked.contains(&"blorft".to_string()), "{checked:?}");
    // the grammar check gets the paragraph without that text
    let c = crate::grammar::next_chunk(els, 0, els.len()).unwrap();
    let m = proof_mask(els, c);
    assert_eq!(m.text, "Teh good wrod. Zzqx end.");
    assert!(m.map.iter().all(|&i| matches!(els[i], El::Ch(_))));
}

#[test]
fn the_codes_survive_our_format_and_word() {
    let mut d = crate::doc::Document::from_text("check ");
    d.els.push(El::Code(proof(true)));
    d.els.extend("skip".chars().map(El::Ch));
    d.els.push(El::Code(proof(false)));
    d.els.extend(" again".chars().map(El::Ch));
    // our own format keeps the stream
    let s = crate::stream::write(&d);
    let back = crate::stream::read(&s).unwrap();
    assert_eq!(back.els, d.els);
    // Word: w:noProof on the run, and back to the codes from Word's own XML
    let mut parts = crate::docx::Parts::default();
    let xml = crate::docx::document_xml(&d, &mut parts);
    assert!(xml.contains("<w:noProof/>"), "{xml}");
    let n = xml.matches("<w:noProof/>").count();
    assert_eq!(n, 1, "{xml}");
    let w = crate::docx::parse_document_xml(&xml, None);
    let t: String = w.els.iter().map(|e| match e {
        El::Ch(c) => c.to_string(),
        El::Code(c) => crate::reveal::code_text(c),
    }).collect();
    assert!(t.contains("check [Speller/Grammatik:Off]skip[Speller/Grammatik:On] again"), "{t}");
}

#[test]
fn quickcorrect_options_while_typing() {
    let mut wp = six();
    wp.settings.ext.qc.capitalize = true;
    wp.settings.ext.qc.double_space = true;
    wp.settings.ext.smart_quotes = false;
    keys(&mut wp, "hello  teh world. it is  so. ");
    assert_eq!(text(&wp), "Hello the world. It is so. ");
    // one space after a sentence becomes two
    let mut wp = six();
    wp.settings.ext.qc.sentence = 1;
    keys(&mut wp, "One. Two.");
    assert_eq!(text(&wp), "One.  Two.");
    // and two become one
    let mut wp = six();
    wp.settings.ext.qc.sentence = 2;
    keys(&mut wp, "One.  Two  three.");
    assert_eq!(text(&wp), "One. Two  three.");
    // regular quotes after a number
    let mut wp = six();
    wp.settings.ext.qc.regular_numbers = true;
    wp.settings.ext.quote_lang = "US".into();
    keys(&mut wp, "5' \"a\"");
    assert_eq!(text(&wp), "5' “a”");
    // TWo INitial CApitals can be off while the list replaces
    let mut wp = six();
    wp.settings.ext.qc.two = Some(false);
    keys(&mut wp, "THe teh ");
    assert_eq!(text(&wp), "THe the ");
    // Undo takes the correction back
    let mut wp = six();
    keys(&mut wp, "teh ");
    assert_eq!(text(&wp), "the ");
    // (the space typed after it first, then the correction)
    wp.input(Input::Func(F::CtrlLetter('Z')));
    assert_eq!(text(&wp), "the");
    wp.input(Input::Func(F::CtrlLetter('Z')));
    assert_eq!(text(&wp), "teh");
    crate::dlg::set(false);
}

#[test]
fn quickcorrect_leaves_what_a_macro_types() {
    let mut wp = six();
    playing(|| keys(&mut wp, "teh "));
    assert_eq!(text(&wp), "teh ");
    crate::dlg::set(false);
}

#[test]
fn the_quickcorrect_box_keeps_its_choices_with_ok_only() {
    let mut wp = six();
    wp.input(Input::Func(F::Thesaurus));
    keys(&mut wp, "6");
    let s = screen(&wp);
    for w in ["QuickCorrect", "1. [ ] Capitalize First Letter", "2. [X] Correct TWo IRregular CApitals", "4. (■) None", "7. [X] Turn on Single Quotes", "8. [X] Turn on Double Quotes", "R. [X] Replace Words as You Type", "Replacement Word List... F5", "OK", "Cancel"] {
        assert!(s.contains(w), "no {w}\n{s}");
    }
    keys(&mut wp, "1");
    assert!(screen(&wp).contains("1. [X] Capitalize First Letter"));
    wp.input(Input::Func(F::Cancel));
    assert!(!wp.settings.ext.qc.capitalize);
    wp.input(Input::Func(F::Thesaurus));
    keys(&mut wp, "6c5");
    wp.input(Input::Func(F::Exit));
    assert!(wp.settings.ext.qc.capitalize && wp.settings.ext.qc.sentence == 1 && wp.settings.ext.qc.two.is_none());
    let back = crate::settings::Settings::parse(&wp.settings.text());
    assert_eq!(back.ext.qc, wp.settings.ext.qc);
    crate::dlg::set(false);
}

#[test]
fn the_replacement_list_adds_edits_and_deletes() {
    let _ = six();
    let p = crate::aids::user_list_path();
    let _ = std::fs::remove_file(&p);
    crate::aids::reload_user_list();
    let all = entries("US");
    assert!(all.iter().any(|e| e.word == "hte" && e.repl == "the" && e.builtin), "{all:?}");
    set_entry(None, None, "bsw", "Blue Screen Writer").unwrap();
    assert!(entries("US").iter().any(|e| e.word == "bsw" && !e.builtin));
    assert_eq!(crate::aids::correction("US", "bsw", &crate::aids::user_entries()).as_deref(), Some("Blue Screen Writer"));
    // a built-in entry changed, then taken off (not "teh": other tests type it)
    set_entry(None, Some("hte"), "hte", "THE").unwrap();
    assert!(entries("US").iter().any(|e| e.word == "hte" && e.repl == "THE" && !e.builtin));
    let e = entries("US").into_iter().find(|e| e.word == "hte").unwrap();
    delete_entry(&e).unwrap();
    assert!(!entries("US").iter().any(|e| e.word == "hte"));
    assert_eq!(crate::aids::correction("US", "hte", &crate::aids::user_entries()), None);
    // the box: Add with two prompts
    let mut wp = six();
    wp.input(Input::Func(F::Thesaurus));
    keys(&mut wp, "6l");
    assert!(screen(&wp).contains("QuickCorrect Replacement Word List"), "{}", screen(&wp));
    keys(&mut wp, "a");
    keys(&mut wp, "mfg");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "manufacturing");
    wp.input(Input::Func(F::Enter));
    let s = screen(&wp);
    assert!(s.contains("mfg") && s.contains("manufacturing"), "{s}");
    let _ = std::fs::remove_file(&p);
    crate::aids::reload_user_list();
    crate::dlg::set(false);
}

/// A quote typed after a digit stays curly unless the user asks for regular
/// quotes with numbers (both interfaces); a macro's `Type` puts a straight
/// mark behind a digit whatever the setting (as the real 6.2).
#[test]
fn quotes_after_a_number_are_curly_by_default() {
    assert!(!QcOpts::default().regular_numbers);
    for six_two in [false, true] {
        let mut wp = if six_two { six() } else { Wp::new(80, 25) };
        wp.settings.ext.smart_quotes = true;
        wp.settings.ext.quote_lang = "US".into();
        keys(&mut wp, "'born in 1995'");
        assert_eq!(text(&wp), "‘born in 1995’", "6.2: {six_two}");
        crate::dlg::set(false);
    }
    // a macro: straight behind a digit, with the option off and on
    for on in [false, true] {
        let mut wp = Wp::new(80, 25);
        wp.settings.ext.smart_quotes = true;
        wp.settings.ext.quote_lang = "US".into();
        wp.settings.ext.qc.regular_numbers = on;
        crate::mac6_tests::start(&mut wp, "Type(\"5\"+NTOC(34)+\" \"+NTOC(34)+\"a\"+NTOC(34))");
        crate::mac6_tests::pump(&mut wp);
        assert_eq!(text(&wp), "5\" “a”", "option {on}");
    }
}
