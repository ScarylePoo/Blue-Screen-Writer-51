//! Round 2.0.12 (FD): fixes after the review of the 5.1 menus. The letters
//! of the lists as in the real 5.1 (measured, runs FDn*, FDp*, FDq*), every
//! bold letter does what its number does, names with `~` on menu lines, a
//! double-click on the scroll bar, EditCodeRight before a special character.

use crate::doc::{Code, El, Occurrence};
use crate::keys::{Func as F, Input};
use crate::r212h1_tests::{Path, VISITED, audit, bold, choices, draw, rows};
use crate::ui::{MouseKind, Wp};

/// A settings folder and a working folder of this test's own.
struct Own(std::path::PathBuf);

impl Own {
    fn new(name: &str) -> Own {
        let d = std::env::temp_dir().join(format!("bsw51_fd_{name}_{}", std::process::id()));
        let _ = std::fs::create_dir_all(d.join("work"));
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("config")));
        Own(d)
    }
    fn wp(&self) -> Wp {
        // (each time from the settings of a first start)
        let _ = std::fs::remove_dir_all(self.0.join("config"));
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        crate::extras::quick_set(None);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "51".into();
        wp.settings.colors = "wp".into();
        wp.settings.menu_letters = "bold".into();
        wp.apply_doc_theme();
        wp.cwd = self.0.join("work");
        wp
    }
    fn at(&self, path: &[Input]) -> Wp {
        let mut wp = self.wp();
        els(&mut wp, "one two three");
        wp.ed().cursor = 9;
        for i in path {
            wp.input(i.clone());
        }
        wp
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn path(f: F, keys: &str) -> Path {
    let mut p = vec![Input::Func(f)];
    p.extend(keys.chars().map(|c| if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) }));
    p
}

/// The choices of the screen, `~` before the bold letters: `3 Letter~head`.
fn marked(wp: &Wp, bottom: bool) -> Vec<String> {
    let g = draw(wp);
    let lines = rows(&g);
    let v = choices(&g).into_iter().filter(|c| (c.0 + 3 >= g.rows) == bottom);
    v.map(|(r, _, key, a, b)| {
        let label: String = lines[r].chars().enumerate().skip(a).take(b + 1 - a).flat_map(|(c, ch)| (ch != ' ' && bold(wp, &g, c, r)).then_some('~').into_iter().chain([ch])).collect();
        format!("{key} {label}")
    })
    .collect()
}

/// The lists of values as the real 5.1 marks them.
#[test]
fn the_lists_have_the_letters_of_5_1() {
    let own = Own::new("lists");
    let types = ["1 ~Standard", "2 ~Bond", "3 Letter~head", "4 ~Labels", "5 ~Envelope", "6 ~Transparency", "7 ~Cardstock", "8 [~ALL OTHERS]", "9 ~Other"];
    assert_eq!(marked(&own.at(&path(F::Format, "272")), false), types);
    let sides = ["1 ~None", "2 ~Single", "3 ~Double", "4 D~ashed", "5 D~otted", "6 ~Thick", "7 ~Extra Thick"];
    let num = ["1 O~ff", "2 ~Numbers", "3 ~Letters", "4 ~Roman Numerals"];
    let page = ["1 ~Full Page", "2 ~Top", "3 ~Center", "4 ~Bottom", "5 ~Set Position"];
    let across = ["1 ~Left", "2 ~Right", "3 ~Center", "4 ~Full"];
    let method = ["1 ~Numbers", "2 ~Letters", "3 ~Characters"];
    let list: [(F, &str, &[&str]); 27] = [
        (F::Format, "272112", &types[..8]),
        (F::Format, "13", &["1 ~Left", "2 ~Center", "3 ~Right", "4 ~Full"]),
        (F::Format, "14", &["1 ~Auto", "2 ~Fixed"]),
        (F::Format, "22", &["1 ~Odd", "2 ~Even"]),
        (F::Format, "231", &["1 ~Discontinue", "2 Every ~Page", "3 ~Odd Pages", "4 E~ven Pages", "5 ~Edit"]),
        (F::Format, "242", &["1 ~Discontinue", "2 Every ~Page", "3 ~Odd Pages", "4 E~ven Pages", "5 ~Edit"]),
        (F::Format, "34", &["1 ~Printer Dependent", "2 ~Left", "3 ~Alternating"]),
        (F::Footnote, "145", &method),
        (F::Footnote, "147", &["1 ~No Line", "2 2-inch Line", "3 ~Margin to Margin"]),
        (F::Footnote, "245", &method),
        (F::Setup, "37", &["1 ~Never", "2 ~When Required", "3 ~Always"]),
        (F::Graphics, "114", &["1 ~Paragraph", "2 P~age", "3 ~Character"]),
        (F::Graphics, "116", &across),
        (F::Graphics, "117", &["1 Set ~Width/Auto Height", "2 Set ~Height/Auto Width", "3 Set ~Both", "4 ~Auto Both"]),
        // (measured on 5.1, 2.0.14: Page asks for the pages to skip first)
        (F::Graphics, "1142\n5", &page),
        (F::Graphics, "1142\n6", &["1 ~Margins", "2 ~Columns", "3 ~Set Position"]),
        (F::Graphics, "11435", &["1 ~Top", "2 ~Center", "3 ~Bottom", "4 B~aseline"]),
        (F::Graphics, "141", &sides),
        (F::Graphics, "144", &num),
        (F::Graphics, "145", &num),
        (F::Graphics, "147", &["1 ~Below Box", "2 ~Above Box"]),
        (F::Graphics, "1471", &["1 ~Outside of Border", "2 ~Inside of Border"]),
        (F::Graphics, "511", &["1 ~Left", "2 ~Right", "3 ~Center", "4 ~Full", "5 ~Set Position"]),
        (F::Graphics, "512", &["1 ~Baseline", "2 ~Set Position"]),
        (F::Graphics, "521", &["1 ~Left", "2 ~Right", "3 ~Between Columns", "4 ~Set Position"]),
        (F::Graphics, "522", &page),
        (F::ColumnsTable, "21\n\n63", &["1 ~Left", "2 ~Right", "3 ~Center", "4 ~Full", "5 ~Set Position"]),
    ];
    let mut out = Vec::new();
    for (f, keys, want) in list {
        let mut wp = own.wp();
        // (without the choices that come from 6.x)
        crate::dlg::set_extras(false);
        for i in path(f, keys) {
            wp.input(i);
        }
        // (a long screen over the line has its last row there)
        let got = marked(&wp, true);
        if !got.iter().map(String::as_str).collect::<Vec<_>>().ends_with(want) {
            out.push(format!("{f:?} {keys:?}: {got:?}, 5.1 has {want:?}"));
        }
    }
    crate::dlg::set_extras(true);
    assert!(out.is_empty(), "{}", out.join("\n"));
    let color = marked(&own.at(&path(F::Font, "5")), false);
    assert!(color.contains(&"9 Orang~e".to_string()) && color.contains(&"O ~Other".to_string()), "{color:?}");
}

/// What the screen, the document and the settings are.
fn state(wp: &Wp) -> String {
    let e = wp.ed_ref();
    // (List Files: the free space of the disk may change at any time)
    let lines: Vec<String> = rows(&draw(wp)).into_iter().filter(|l| !l.starts_with("Document size:")).collect();
    format!("{}\n{:?} {} {:?} {}\n{}", lines.join("\n"), wp.message, e.cursor, e.block_anchor, wp.screens.len(), wp.settings.text()) + &format!("{:?}", e.doc.els)
}

/// Choices this test does not press: what starts another program or reaches
/// a printer, and settings all tests of a run share.
fn not_pressed(p: &Path, key: char) -> bool {
    let t: String = p.iter().map(|i| if let Input::Char(c) = i { *c } else { ' ' }).collect();
    match p[0] {
        Input::Func(F::Shell) => true,
        // (the tests print nothing, `print::dry_run`)
        Input::Func(F::Print) => p.len() == 1 && key == '7',
        Input::Func(F::List) => key == '4',
        Input::Func(F::Spell) => p.len() > 1,
        // (register with Windows; the languages, Prompt for Hyphenation)
        Input::Func(F::Setup) => t.starts_with(" 7") || t.starts_with(" 37") || t.to_ascii_lowercase().starts_with(" 3g"),
        _ => false,
    }
}

#[test]
fn every_bold_letter_does_what_its_number_does() {
    let own = Own::new("press");
    VISITED.with(|v| v.borrow_mut().clear());
    audit("wp");
    let mut menus = VISITED.with(|v| std::mem::take(&mut *v.borrow_mut()));
    let mut seen = std::collections::HashSet::new();
    menus.retain(|p| seen.insert(format!("{p:?}")));
    let (mut n, mut out) = (0, Vec::new());
    for p in &menus {
        let wp = own.at(p);
        let g = draw(&wp);
        // (a menu reached on several ways once)
        if !seen.insert(rows(&g).join("\n")) {
            continue;
        }
        // (a line of choices or a question over a full screen: the keys are its own)
        let all = choices(&g);
        let line_of = |c: &(usize, usize, char, usize, usize)| c.0 + 2 >= g.rows && !rows(&g)[c.0].contains(" - ");
        let bottom = all.iter().any(line_of);
        if !bottom && !(rows(&g)[g.rows - 1].contains("Selection: ") && g.cursor.is_some_and(|c| c.1 == g.rows - 1)) {
            continue;
        }
        for (r, _, key, a, b) in all.into_iter().filter(|c| !bottom || line_of(c)) {
            let line: Vec<char> = rows(&g)[r].chars().collect();
            let letters: Vec<char> = (a..=b).filter(|&c| line[c].is_alphabetic() && bold(&wp, &g, c, r)).map(|c| line[c]).collect();
            if letters.len() != 1 || not_pressed(p, key) {
                continue;
            }
            n += 1;
            let press = |c: char| {
                let mut wp = own.at(p);
                wp.input(Input::Char(c.to_ascii_lowercase()));
                state(&wp)
            };
            let (x, y) = (press(key), press(letters[0]));
            // (once more the other way round: a choice that switches something of the whole run)
            if x != y && press(letters[0]) != x && press(key) != y {
                let d = x.lines().zip(y.lines()).find(|(a, b)| a != b);
                out.push(format!("{p:?}: {key} {} / {}: {d:?}", line[a..=b].iter().collect::<String>(), letters[0]));
            }
        }
    }
    out.sort();
    out.dedup();
    assert!(out.is_empty(), "{n} letters, {} differ:\n{}", out.len(), out.join("\n"));
    assert!(n > 500, "only {n} letters pressed");
}

/// E on the line of a header edits it (it made one for even pages), V makes
/// one for even pages.
#[test]
fn the_letters_of_the_header_line() {
    let own = Own::new("head");
    let heads = |wp: &Wp| -> Vec<Occurrence> { wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::HeadFoot { occ, .. }) = e { Some(*occ) } else { None }).collect() };
    let mut wp = own.at(&path(F::Format, "23avab"));
    wp.input(Input::Func(F::Exit));
    wp.input(Input::Func(F::Exit));
    assert_eq!(heads(&wp), [Occurrence::Even]);
    for i in path(F::Format, "23aec") {
        wp.input(i);
    }
    wp.input(Input::Func(F::Exit));
    wp.input(Input::Func(F::Exit));
    assert_eq!(heads(&wp), [Occurrence::Even]);
    let text = wp.ed_ref().doc.els.iter().find_map(|e| if let El::Code(Code::HeadFoot { els, .. }) = e { Some(els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect::<String>()) } else { None });
    assert_eq!(text.as_deref(), Some("abc"));
}

/// S is 1 Select in the list of fonts (5.1, measured), N the name search.
#[test]
fn s_selects_in_the_list_of_fonts() {
    let own = Own::new("fonts");
    let (one, s) = (state(&own.at(&path(F::Font, "41"))), state(&own.at(&path(F::Font, "4s"))));
    assert_eq!(one, s);
    assert_ne!(one, state(&own.at(&path(F::Font, "4"))));
}

fn els(wp: &mut Wp, s: &str) {
    wp.ed().doc.els = s.chars().map(El::Ch).collect();
    wp.ed().cursor = 0;
    wp.ed().relayout();
}

/// The table of characters opens from Reveal Codes only.
#[test]
fn a_double_click_on_the_scroll_bar_opens_no_table() {
    let own = Own::new("bar");
    for reveal in [false, true] {
        let mut wp = own.wp();
        wp.settings.scroll_bar = true;
        els(&mut wp, &"\u{e4}".repeat(400));
        wp.ed().reveal = reveal;
        let g = draw(&wp);
        let track: Vec<usize> = (0..g.rows).filter(|&r| g.get(79, r).is_some_and(|c| matches!(c.ch, '░' | '█'))).collect();
        assert!(!track.is_empty(), "{}", rows(&g).join("\n"));
        for r in track {
            for k in [MouseKind::Down, MouseKind::Up, MouseKind::Double, MouseKind::Up] {
                wp.mouse(k, 79, r);
                wp.hits.borrow_mut().clear();
                draw(&wp);
            }
            assert!(!wp.has_screens(), "{reveal} row {r}");
        }
    }
}

/// EditCodeRight of a 6.x macro does nothing before a character, as in 2.0.11.
#[test]
fn edit_code_right_before_a_special_character_does_nothing() {
    let own = Own::new("ecr");
    let mut wp = own.wp();
    els(&mut wp, "\u{e4}b");
    wp.edit_code_at(0);
    assert!(!wp.has_screens() && wp.ed_ref().cursor == 0);
}

/// `~` in a name stays, and no digit behind it is bold.
#[test]
fn a_tilde_in_a_name_stays_on_a_menu_line() {
    let own = Own::new("tilde");
    let mut wp = own.wp();
    let last = |wp: &Wp| rows(&draw(wp)).last().unwrap().trim_end().to_string();
    let menu = |p: &str| crate::screens::MenuLine::new(&["~Replace", "LETTER~~1"], |_, _| None).prefix(p);
    wp.push(menu("LETTER~1 2 ~X.DOC exists: "));
    assert_eq!(last(&wp), "LETTER~1 2 ~X.DOC exists: 1 Replace; 2 LETTER~1: 0");
    let g = draw(&wp);
    let on: String = (0..80).filter(|&c| bold(&wp, &g, c, 24)).map(|c| g.get(c, 24).unwrap().ch).filter(|c| *c != ' ').collect();
    assert_eq!(on, "LETTER~12~X.DOCexists:1R20");
    // the one prefix that is a choice keeps its letter
    let mut wp = own.wp();
    wp.push(crate::screens::MenuLine::new(&["~Merge"], |_, _| None).prefix_menu("R ~Run Merge; "));
    assert_eq!(marked(&wp, true), ["R ~Run Merge", "1 ~Merge"]);
}
