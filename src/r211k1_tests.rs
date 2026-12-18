//! Round 2.0.11 (K1): Space and the feature's own function key leave the
//! menus of the 5.1 interface as in 5.1 (issue 44), and the Date Format
//! screen of Shift-F5.

use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn last_line(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or_default().to_string()
}

fn fresh() -> Wp {
    crate::dlg::set(false);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp.cwd = std::env::temp_dir();
    wp
}

fn func_of(t: &str) -> Option<F> {
    Some(match t {
        "S-F5" => F::DateOutline,
        "S-F7" => F::Print,
        "S-F8" => F::Format,
        "S-F9" => F::MergeCodes,
        "A-F1" => F::Thesaurus,
        "A-F5" => F::MarkText,
        "A-F7" => F::ColumnsTable,
        "A-F8" => F::Style,
        "A-F9" => F::Graphics,
        "C-F1" => F::Shell,
        "C-F2" => F::Spell,
        "C-F3" => F::Screen,
        "C-F4" => F::Move,
        "C-F5" => F::TextInOut,
        "C-F7" => F::Footnote,
        "C-F8" => F::Font,
        "C-F9" => F::MergeSort,
        "F7" => F::Exit,
        "F1" => F::Cancel,
        "Enter" => F::Enter,
        "Left" => F::Left,
        "Up" => F::Up,
        "Home" => F::Home,
        _ => return None,
    })
}

/// Feed a key script in the language of the 5.1 rig: `S-F5`, `'text'`
/// (typed; `' '` is Space), digits as text.
fn run(wp: &mut Wp, script: &str) {
    let mut rest = script;
    while let Some(t) = rest.trim_start().chars().next() {
        rest = rest.trim_start();
        if t == '\'' {
            let end = rest[1..].find('\'').unwrap() + 1;
            for c in rest[1..end].chars() {
                wp.input(Input::Char(c));
            }
            rest = &rest[end + 1..];
            continue;
        }
        let end = rest.find(' ').unwrap_or(rest.len());
        let tok = &rest[..end];
        match func_of(tok) {
            Some(f) => wp.input(Input::Func(f)),
            None => panic!("bad token {tok}"),
        }
        rest = &rest[end..];
    }
}

/// The document text (characters only) and the codes, as one string.
fn text(wp: &mut Wp) -> String {
    wp.ed_ref()
        .doc
        .els
        .iter()
        .map(|e| match e {
            crate::doc::El::Ch(c) => c.to_string(),
            crate::doc::El::Code(c) => format!("[{}]", crate::reveal::code_text(c)),
        })
        .collect()
}

fn base() -> Wp {
    let mut wp = fresh();
    run(&mut wp, "'Hello world. Second one.' Enter 'Line two.' Up");
    wp
}

fn has_screens(wp: &Wp) -> bool {
    wp.has_screens()
}

/// In the document again, with nothing changed.
fn back_in_doc(wp: &mut Wp, what: &str) {
    assert!(!has_screens(wp), "{what}: still {}", last_line(wp));
    assert_eq!(text(wp), "Hello world. Second one.[[HRt]]Line two.", "{what}");
}

#[test]
fn a_key_that_is_no_choice_leaves_a_menu_line() {
    // (measured in 5.1: Space, the menu's own key, a letter, an arrow)
    for (menu, own) in [("C-F4", "C-F4"), ("S-F5", "S-F5"), ("A-F5", "A-F5"), ("C-F5", "C-F5"), ("A-F7", "A-F7"), ("C-F7", "C-F7"), ("C-F8", "C-F8"), ("S-F9", ""), ("A-F9", "A-F9"), ("C-F9", "C-F9"), ("C-F1", "C-F1"), ("C-F3", "")] {
        for key in ["' '", own, "'q'", "Left"] {
            if key.is_empty() {
                continue;
            }
            let mut wp = base();
            let at = wp.ed_ref().cursor;
            run(&mut wp, menu);
            assert!(has_screens(&wp), "{menu}");
            run(&mut wp, key);
            back_in_doc(&mut wp, &format!("{menu} {key}"));
            assert_eq!(wp.ed_ref().cursor, at, "{menu} {key}: the key did nothing else");
        }
    }
    // the menus under them too
    for menu in ["C-F4 '4'", "A-F7 '1'", "A-F7 '2'", "A-F7 '3'", "C-F7 '1'", "C-F7 '2'", "C-F8 '1'", "C-F8 '2'", "C-F5 '1'", "C-F5 '2'", "C-F5 '3'", "C-F5 '4'", "C-F5 '5'", "A-F9 '1'", "A-F9 '4'", "A-F9 '5'", "A-F9 '6'"] {
        let own = menu.split(' ').next().unwrap();
        for key in ["' '", own] {
            let mut wp = base();
            run(&mut wp, menu);
            assert!(has_screens(&wp), "{menu}");
            run(&mut wp, key);
            back_in_doc(&mut wp, &format!("{menu} {key}"));
        }
    }
}

#[test]
fn full_screen_menus_are_left_by_their_own_key_and_by_other_keys() {
    // Footnote Options, Print Color, Graphics Options and Line, the Mark Text screens
    for (menu, key) in [("C-F7 '1' '4'", "C-F7"), ("C-F7 '1' '4'", "'q'"), ("C-F8 '5'", "C-F8"), ("C-F8 '5'", "'q'"), ("A-F5 '5'", "A-F5"), ("A-F5 '6'", "'q'"), ("A-F5 '1'", "A-F5")] {
        let mut wp = base();
        run(&mut wp, menu);
        assert!(has_screens(&wp), "{menu}");
        run(&mut wp, key);
        back_in_doc(&mut wp, &format!("{menu} {key}"));
    }
    // Graphics Options and Line put their code in, as with Space
    for (menu, code) in [("A-F9 '1' '4'", "[Fig Opt]"), ("A-F9 '4' '4'", "[Usr Opt]"), ("A-F9 '5' '1'", "[HLine")] {
        for key in ["A-F9", "'q'", "' '"] {
            let mut wp = base();
            run(&mut wp, menu);
            run(&mut wp, key);
            assert!(!has_screens(&wp), "{menu} {key}");
            assert!(text(&mut wp).contains(code), "{menu} {key}: {}", text(&mut wp));
        }
    }
    // Format: Line goes back to Format, as Space
    let mut wp = base();
    run(&mut wp, "S-F8 '1' 'q'");
    assert!(screen(&wp).starts_with("Format\n"), "{}", screen(&wp));
    run(&mut wp, "S-F8");
    back_in_doc(&mut wp, "S-F8 S-F8");
}

#[test]
fn shift_f5_outline_define_para_num() {
    let menu = "1 Date Text; 2 Date Code; 3 Date Format; 4 Outline; 5 Para Num; 6 Define: 0";
    // Outline and Define go back to the Shift-F5 menu
    for (sub, key) in [("'4'", "' '"), ("'4'", "S-F5"), ("'4'", "'q'"), ("'6'", "' '"), ("'6'", "S-F5"), ("'6'", "'q'"), ("'6'", "F7")] {
        let mut wp = base();
        run(&mut wp, &format!("S-F5 {sub} {key}"));
        assert!(last_line(&wp).starts_with(menu), "{sub} {key}: {}", last_line(&wp));
        run(&mut wp, "' '");
        back_in_doc(&mut wp, &format!("S-F5 {sub} {key} ' '"));
    }
    // Para Num: Space as Enter, Shift-F5 does nothing
    let mut wp = base();
    run(&mut wp, "S-F5 '5' S-F5");
    assert!(last_line(&wp).starts_with("Paragraph Level"), "{}", last_line(&wp));
    run(&mut wp, "' '");
    assert!(!has_screens(&wp));
    assert!(text(&mut wp).contains("[Par Num:Auto]"), "{}", text(&mut wp));
}

#[test]
fn shift_f5_date_format_screen() {
    let mut wp = base();
    wp.set_date_format("3 1, 4");
    run(&mut wp, "S-F5 '3'");
    let s = screen(&wp);
    let lines: Vec<&str> = s.lines().collect();
    assert_eq!(lines[0], "Date Format");
    assert_eq!(lines[2], "     Character   Meaning");
    assert_eq!(lines[3], "        1        Day of the Month");
    assert_eq!(lines[12], "        0        am / pm");
    assert!(lines[13].starts_with("        %,$      "), "{s}");
    for (k, e) in ["3 1, 4       = March 5, 2024", "%6 %3 1, 4   = Tue Mar 5, 2024", "%2/%1/5 (6)  = 03/05/24 (Tuesday)", "$2/$1/5 (%6) =  3/ 5/24 (Tue)", "8:90         = 9:07am"].iter().enumerate() {
        assert_eq!(&lines[17 + k][16..], *e, "{s}");
    }
    assert!(lines[17].starts_with("     Examples:"), "{s}");
    assert_eq!(lines[24], "Date format: 3 1, 4");
    // Shift-F5 does nothing; the first key typed replaces the format; Enter
    // goes back to the Shift-F5 menu
    run(&mut wp, "S-F5");
    assert_eq!(last_line(&wp), "Date format: 3 1, 4");
    run(&mut wp, "'%1.%2.4' Enter");
    assert_eq!(wp.date_format(), "%1.%2.4");
    assert!(last_line(&wp).starts_with("1 Date Text;"), "{}", last_line(&wp));
    // F7 too
    run(&mut wp, "'3' '3 1, 4' F7");
    assert_eq!(wp.date_format(), "3 1, 4");
    assert!(last_line(&wp).starts_with("1 Date Text;"), "{}", last_line(&wp));
    run(&mut wp, "' '");
    back_in_doc(&mut wp, "date format");
}

#[test]
fn date_characters_as_in_51() {
    let f = |s: &str| crate::menus::format_date_of(s, false, (2026, 1, 7, 23, 4, 3));
    assert_eq!(f("3 1, 4"), "January 7, 2026");
    assert_eq!(f("%2/%1/5"), "01/07/26");
    assert_eq!(f("$2/$1/5"), " 1/ 7/26");
    assert_eq!(f("%3 $3 %6 $6 6"), "Jan Jan Wed Wed Wednesday");
    assert_eq!(f("%7:9 $8 8:90"), "23:04 11 11:04pm");
    // (as measured: % in front of 0 or another character is text)
    assert_eq!(f("%0 x%%y $$ 100%"), "%pm x%%y $$ 7pmpm%");
}

#[test]
fn merge_codes_shift_f9() {
    // Shift-F9 on the line: the list of all merge codes, as 6 More
    let mut wp = base();
    run(&mut wp, "S-F9 S-F9");
    assert!(last_line(&wp).contains("Select a merge command"), "{}", last_line(&wp));
    // Shift-F9 at the Field and Input prompts: the code goes in; Space is a space
    let mut wp = base();
    run(&mut wp, "S-F9 '1' S-F9");
    assert!(!has_screens(&wp));
    assert!(text(&mut wp).contains("[Mrg:FIELD]]~"), "{}", text(&mut wp));
    let mut wp = base();
    run(&mut wp, "S-F9 '3' 'a b' S-F9");
    assert!(text(&mut wp).contains("[Mrg:INPUT]]a b~"), "{}", text(&mut wp));
}

#[test]
fn merge_sort_ctrl_f9() {
    // Ctrl-F9 again leaves (R still opens Run Merge)
    let mut wp = base();
    run(&mut wp, "C-F9 C-F9");
    back_in_doc(&mut wp, "C-F9 C-F9");
    // Space at the empty Primary file prompt leaves
    let mut wp = base();
    run(&mut wp, "C-F9 '1' ' '");
    back_in_doc(&mut wp, "C-F9 1 Space");
    // Space at "Input file to sort: (Screen)" takes it; Ctrl-F9 there takes (Screen) away
    let mut wp = base();
    run(&mut wp, "C-F9 '2' ' '");
    assert_eq!(last_line(&wp), "Output file for sort: (Screen)");
    let mut wp = base();
    run(&mut wp, "C-F9 '2' C-F9");
    assert_eq!(last_line(&wp), "Input file to sort:");
    run(&mut wp, "F1");
    back_in_doc(&mut wp, "sort prompt");
}

#[test]
fn graphics_definition_alt_f9_kind_of_box() {
    let mut wp = base();
    run(&mut wp, "A-F9 '1' '1' A-F9");
    assert_eq!(last_line(&wp), "1 Figure; 2 Table Box; 3 Text Box; 4 User Box; 5 Equation: 0");
    run(&mut wp, "'q'");
    assert!(screen(&wp).starts_with("Definition: Figure"), "{}", screen(&wp));
    run(&mut wp, "A-F9 '3'");
    assert!(screen(&wp).starts_with("Definition: Text Box"), "{}", screen(&wp));
    // letters and other keys do nothing here, as in 5.1; Space puts the box in
    run(&mut wp, "'q' C-F4");
    assert!(screen(&wp).starts_with("Definition: Text Box"), "{}", screen(&wp));
    run(&mut wp, "' '");
    assert!(!has_screens(&wp));
    assert!(text(&mut wp).contains("[Text Box:"), "{}", text(&mut wp));
}

#[test]
fn styles_screens_go_back_to_the_list() {
    let list = "1 On; 2 Off; 3 Create; 4 Edit; 5 Delete; 6 Save; 7 Retrieve";
    // a style of the document's own
    let mut wp = base();
    run(&mut wp, "A-F8 '3' '1' 'Mine' Enter ' '");
    assert!(last_line(&wp).starts_with(list), "{}", last_line(&wp));
    for key in ["' '", "A-F8", "'q'"] {
        run(&mut wp, &format!("'4' {key}"));
        assert!(last_line(&wp).starts_with(list), "Edit {key}: {}", last_line(&wp));
    }
    // Alt-F8 and a letter do nothing on the list
    run(&mut wp, "A-F8 'q'");
    assert!(last_line(&wp).starts_with(list), "{}", last_line(&wp));
    // Delete: back to the list, the style kept
    let at = wp.ed_ref().doc.styles.len();
    for key in ["' '", "A-F8"] {
        run(&mut wp, "'5'");
        assert!(last_line(&wp).starts_with("Delete Styles:") || last_line(&wp).contains('?'), "{}", last_line(&wp));
        run(&mut wp, key);
        assert!(last_line(&wp).starts_with(list), "Delete {key}: {}", last_line(&wp));
    }
    assert_eq!(wp.ed_ref().doc.styles.len(), at);
    // Save and Retrieve: Space at the empty name goes back to the list
    run(&mut wp, "'7' ' '");
    assert!(last_line(&wp).starts_with(list), "{}", last_line(&wp));
    // Space leaves the list
    run(&mut wp, "' '");
    assert!(!has_screens(&wp));
}

#[test]
fn ctrl_f7_in_a_note_puts_the_number_in() {
    let mut wp = base();
    run(&mut wp, "C-F7 '1' '1' 'abc' C-F7");
    // (still in the note: the number is a code there)
    assert!(has_screens(&wp));
    let nums = wp.ed_ref().doc.els.iter().filter(|e| crate::notes::is_num(e)).count();
    assert_eq!(nums, 2, "{}", text(&mut wp));
    run(&mut wp, "F7");
    assert!(!has_screens(&wp));
}

#[test]
fn space_and_other_screens() {
    // Endnote Placement: Space answers the question as its default (No)
    let mut wp = base();
    run(&mut wp, "C-F7 '3' ' '");
    assert!(!has_screens(&wp));
    assert!(text(&mut wp).contains("[Endnote Placement]"), "{}", text(&mut wp));
    // the Base Font list: Space leaves, Ctrl-F8 does nothing
    let mut wp = base();
    run(&mut wp, "C-F8 '4' C-F8");
    assert!(screen(&wp).starts_with("Base Font"), "{}", screen(&wp));
    run(&mut wp, "' '");
    back_in_doc(&mut wp, "Base Font");
    // the speller's menu: Space and Ctrl-F2 leave
    for key in ["' '", "C-F2"] {
        let mut wp = base();
        run(&mut wp, &format!("C-F2 {key}"));
        back_in_doc(&mut wp, &format!("C-F2 {key}"));
    }
    // Thesaurus: Space leaves
    let mut wp = base();
    run(&mut wp, "Home Home A-F1");
    if has_screens(&wp) {
        run(&mut wp, "' '");
        back_in_doc(&mut wp, "Alt-F1 Space");
    }
    // Move, Sentence, then Space: the block goes, the text stays
    let mut wp = base();
    run(&mut wp, "C-F4 '1'");
    assert!(wp.ed_ref().block_anchor.is_some());
    run(&mut wp, "' '");
    assert!(!has_screens(&wp) && wp.ed_ref().block_anchor.is_none());
    assert_eq!(text(&mut wp), "Hello world. Second one.[[HRt]]Line two.");
}

#[test]
fn the_62_interface_keeps_its_rules() {
    crate::dlg::set(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "62".into();
    wp.cwd = std::env::temp_dir();
    run(&mut wp, "'Hello' C-F4");
    assert!(has_screens(&wp));
    // a letter that is no choice does not close a 6.2 box
    run(&mut wp, "'q'");
    assert!(has_screens(&wp), "{}", screen(&wp));
    run(&mut wp, "F1");
    crate::dlg::set(false);
}

#[test]
fn search_key_again_at_an_empty_search_prompt_leaves() {
    for f in [F::SearchBack, F::SearchFwd] {
        let mut wp = base();
        wp.input(Input::Func(f));
        assert!(has_screens(&wp));
        wp.input(Input::Func(f));
        assert!(!has_screens(&wp) && wp.message.is_none(), "{f:?}: {:?}", wp.message);
    }
}
