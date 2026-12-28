//! Round 2.0.12, boxes of the 6.2 interface: WordPerfect Characters
//! (issue 50), Date and Location of Files (46), Edit > Select (49), the
//! quotes of QuickCorrect (36).  Places as measured on the real 6.2
//! (runs H3chr, H3date, H3loc, H3sel, H3qc).

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::{Outcome, Wp};
use std::path::{Path, PathBuf};

fn grid(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

fn lines(wp: &Wp) -> Vec<String> {
    let g = grid(wp);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn screen(wp: &Wp) -> String {
    lines(wp).join("\n")
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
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
    wp.settings.ext.quote_lang = "US".into();
    wp.settings.ext.smart_quotes = true;
    wp.settings.ext.qc = Default::default();
    wp
}

/// At its end a test whose boxes save settings leaves the usual ones in
/// the file the tests share.
struct Usual;
impl Drop for Usual {
    fn drop(&mut self) {
        let _ = crate::settings::Settings::default().save();
        crate::dlg::set(false);
    }
}

fn text(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

/// The box at column `x`, from line `y`, is `want`.
fn has_box(wp: &Wp, x: usize, y: usize, want: &[&str]) {
    let l = lines(wp);
    for (k, w) in want.iter().enumerate() {
        let got: String = l[y + k].chars().skip(x).take(w.chars().count()).collect();
        assert_eq!(&got, w, "line {}\n{}", y + k, l.join("\n"));
    }
}

fn cursor(wp: &Wp) -> (usize, usize) {
    grid(wp).cursor.unwrap()
}

/// The word `w` on the screen is in reverse.
fn lit(wp: &Wp, w: &str) -> bool {
    let g = grid(wp);
    let l = lines(wp);
    assert!(l.iter().any(|s| s.contains(w)), "no {w}\n{}", l.join("\n"));
    l.iter().enumerate().filter_map(|(row, s)| s.find(w).map(|at| row * g.cols + s[..at].chars().count())).any(|at| g.cells[at].bg == crate::dlg::SEL.bg)
}

// ------------------------------------------------------------- issue 50

fn characters(set: u8, idx: usize) -> Wp {
    let mut wp = six();
    crate::chargrid::set_last(set, idx);
    f(&mut wp, F::Compose);
    wp
}

#[test]
fn the_characters_box_is_laid_out_as_in_6_2() {
    let mut wp = characters(3, 0);
    has_box(&wp, 19, 4, &[
        "╔═══════ WordPerfect Characters ════════╗",
        "║              ┌────────┐               ║",
        "║      Number: │3,0     │  U,2591       ║",
        "║              └────────┘               ║",
        "║      Set:  [Box Drawing         (3) ↕]║",
        "║                                       ║",
        "║ ┌────Characters──────────────────┬─┐  ║",
        "║ │░ ▒ ▓ █ ▌ ▀ ▐ ▄ ─ │ ┌ ┐ ┘ └ ├ ┬ │↑│  ║",
    ]);
    has_box(&wp, 19, 17, &["║ └────────────────────────────────┴─┘  ║", "║  Help              Insert    Cancel   ║"]);
    // Tab: the Unicode number, Set (the numbers are shown), Characters, Insert, Cancel, Help
    f(&mut wp, F::Tab);
    has_box(&wp, 19, 5, &["║                         ┌─────────┐   ║", "║      Number:  3,0       │U,2591   │   ║", "║                         └─────────┘   ║"]);
    f(&mut wp, F::Tab);
    has_box(&wp, 19, 6, &["║   1. Number:  3,0        U,2591       ║", "║                                       ║", "║   2. Set:  [Box Drawing         (3) ↕]║", "║                                       ║", "║ ┌─3. Characters──────────────────┬─┐  ║"]);
    assert!(lit(&wp, "Set:"));
    f(&mut wp, F::Tab);
    assert_eq!(cursor(&wp), (22, 11));
    f(&mut wp, F::Tab);
    assert!(lit(&wp, "Insert"));
    f(&mut wp, F::Tab);
    assert!(lit(&wp, "Cancel"));
    f(&mut wp, F::Tab);
    assert!(lit(&wp, "Help"));
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("Compose"), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Tab);
    assert_eq!(cursor(&wp), (35, 6));
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens() && text(&wp).is_empty());
    crate::dlg::set(false);
}

#[test]
fn the_list_of_sets_drops_down_as_in_6_2() {
    let mut wp = characters(0, 48);
    f(&mut wp, F::Tab);
    f(&mut wp, F::Tab);
    f(&mut wp, F::Enter);
    has_box(&wp, 31, 7, &["┌───────────────────────────────┐", "│*ASCII                     (0) │", "│ Multinational             (1) │", "│ Phonetic                  (2) │", "│ Box Drawing               (3) │", "│ Typographic Symbols       (4) │"]);
    assert!(screen(&wp).contains("─ Unicode ─"), "{}", screen(&wp));
    // Esc shuts the list only; the arrows move in it, the table stays
    f(&mut wp, F::Cancel);
    assert!(wp.has_screens() && !screen(&wp).contains("*ASCII") && screen(&wp).contains("2. Set:"));
    keys(&mut wp, "2");
    f(&mut wp, F::Down);
    assert!(lit(&wp, "Multinational") && screen(&wp).contains("0,48"));
    // Tab takes the set and goes on to its characters
    f(&mut wp, F::Tab);
    assert!(screen(&wp).contains("[Multinational       (1) ↕]") && screen(&wp).contains("Number:  1,0 "), "{}", screen(&wp));
    assert_eq!(cursor(&wp), (22, 11));
    // a letter takes its set at once; Enter the one with the bar
    keys(&mut wp, "sg");
    assert!(screen(&wp).contains("[Greek               (8) ↕]") && cursor(&wp) == (22, 11), "{}", screen(&wp));
    keys(&mut wp, "s");
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("[Hebrew              (9) ↕]"));
    // the Unicode blocks: over the line, by their letters
    keys(&mut wp, "s");
    for _ in 0..4 {
        f(&mut wp, F::Down);
    }
    assert!(lit(&wp, "Basic Latin"), "{}", screen(&wp));
    keys(&mut wp, "llll");
    f(&mut wp, F::Enter);
    let s = screen(&wp);
    assert!(s.contains("[Latin Extended Additio… ↕]") && s.contains("U,1E00"), "{s}");
    // sixteen in a row: 1E62 is six rows down, two to the right
    for _ in 0..6 {
        f(&mut wp, F::Down);
    }
    f(&mut wp, F::Right);
    f(&mut wp, F::Right);
    assert!(screen(&wp).contains("U,1E62") && screen(&wp).contains('Ṣ'), "{}", screen(&wp));
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens());
    assert_eq!(text(&wp), "Ṣ");
    crate::dlg::set(false);
}

#[test]
fn numbers_and_codes_typed_in_the_characters_box() {
    // a number, then Tab: the table goes there (run H3chr, D020)
    let mut wp = characters(1, 95);
    keys(&mut wp, "4,23");
    f(&mut wp, F::Tab);
    f(&mut wp, F::Tab);
    let s = screen(&wp);
    assert!(s.contains("1. Number:  4,23") && s.contains("[Typographic Symbols (4) ↕]"), "{s}");
    f(&mut wp, F::Cancel);
    // the Unicode number, with or without U, inserts with Enter
    let mut wp = characters(1, 31);
    f(&mut wp, F::Tab);
    keys(&mut wp, "1e62");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Compose);
    f(&mut wp, F::Tab);
    keys(&mut wp, "U+1E24");
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp), "ṢḤ");
    // what is no character: said, the box stays
    f(&mut wp, F::Compose);
    f(&mut wp, F::Tab);
    keys(&mut wp, "D800");
    f(&mut wp, F::Enter);
    assert!(wp.has_screens() && wp.message.as_deref() == Some("No such character"));
    f(&mut wp, F::Cancel);
    // Enter in Number as it came: the character shown
    let mut wp = characters(1, 31);
    f(&mut wp, F::Enter);
    assert_eq!(text(&wp), "ä");
    // PgDn: the last place shown, then a page on; PgUp back to the first
    let mut wp = characters(1, 1);
    for _ in 0..3 {
        f(&mut wp, F::Tab);
    }
    for want in ["1,95", "1,191"] {
        f(&mut wp, F::PgDn);
        assert!(screen(&wp).contains(&format!("Number:  {want} ")), "{want}\n{}", screen(&wp));
    }
    f(&mut wp, F::PgUp);
    assert!(screen(&wp).contains("Number:  1,96 "), "{}", screen(&wp));
    // a click on Insert, a double click on a character
    let mut top = wp.screens.pop().unwrap();
    assert!(matches!(top.mouse_select(&mut wp, 31, true), Outcome::Close));
    assert_eq!(text(&wp), "ä");
    crate::dlg::set(false);
}

#[test]
fn the_characters_box_on_small_screens() {
    for (c, r) in [(20, 6), (41, 12), (80, 16), (132, 50)] {
        let mut wp = Wp::new(c, r);
        crate::dlg::set(true);
        crate::chargrid::set_last(12, 200);
        for k in [F::Compose, F::Tab, F::Tab, F::Enter, F::End, F::Enter, F::PgDn, F::PgUp, F::End, F::Tab, F::Tab] {
            f(&mut wp, k);
            grid(&wp);
        }
        f(&mut wp, F::Cancel);
        f(&mut wp, F::Thesaurus);
        keys(&mut wp, "677");
        for k in [F::List, F::End, F::Cancel, F::Tab, F::Tab, F::Cancel, F::DateOutline] {
            grid(&wp);
            f(&mut wp, k);
        }
        grid(&wp);
    }
    crate::dlg::set(false);
}

// ------------------------------------------------------------- issue 46

#[test]
fn the_date_box_shows_the_format_as_in_6_2() {
    let _usual = Usual;
    let mut wp = six();
    wp.settings.german_dates = false;
    wp.settings.date_format = "3 1, 4".into();
    f(&mut wp, F::DateOutline);
    let now = crate::menus::format_date("3 1, 4", crate::fmtmenu::german_dates(&wp));
    has_box(&wp, 21, 8, &[
        "╔═══════════════ Date ═══════════════╗",
        "║                                    ║",
        "║ 1. Insert Date Text                ║",
        "║ 2. Insert Date Code                ║",
        "║ 3. Date Format...                  ║",
        &format!("║    {now:<32}║"),
        "║                                    ║",
        "║                   OK      Cancel   ║",
        "╚════════════════════════════════════╝",
    ]);
    // 3: the box Date Formats, E a format typed, then the box again with the new one
    keys(&mut wp, "3e");
    keys(&mut wp, "4");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Enter);
    let year = crate::menus::format_date("3 1, 44", false);
    assert_eq!(wp.date_format(), "3 1, 44");
    assert!(screen(&wp).contains("═ Date ═") && screen(&wp).contains(&year[year.len() - 8..]), "{}", screen(&wp));
    // OK closes and inserts nothing
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens() && wp.ed_ref().doc.is_empty());
    // Tools, Date, Format: the format alone, no Date box behind it
    crate::menubar::open(&mut wp, None);
    keys(&mut wp, "tdf");
    assert!(wp.screens.len() == 1 && screen(&wp).contains("═ Date Formats ═"), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens());
    // what the box does not show keeps its letter, and has its place in the menu Outline
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "p");
    assert!(screen(&wp).contains("Paragraph Level"), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    f(&mut wp, F::DateOutline);
    keys(&mut wp, "2");
    assert!(!wp.has_screens() && wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::DateCode(_)))));
    crate::dlg::set(false);
}

fn temp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51-h3-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("one").join("two")).unwrap();
    // (the long form of the path, as the tree gives it)
    let long = std::fs::canonicalize(&d).unwrap().display().to_string();
    PathBuf::from(long.trim_start_matches(r"\\?\"))
}

fn macros(wp: &Wp, k: usize) -> Option<&Path> {
    wp.settings.macro_dirs.get(k).map(|p| p.as_path())
}

#[test]
fn directories_can_be_picked_in_the_boxes_of_location_of_files() {
    let _usual = Usual;
    let d = temp("loc");
    let mut wp = six();
    wp.settings.macro_dirs = vec![d.clone()];
    wp.push(crate::setup::locations());
    assert!(screen(&wp).contains("Directory Tree... F8    QuickList... F6"), "{}", screen(&wp));
    keys(&mut wp, "2");
    let s = screen(&wp);
    assert!(s.contains("═ Macros/Keyboards/Button Bar ═") && s.contains("║  Directory Tree... F8    QuickList... F6  "), "{s}");
    // F8 while the path is typed: the tree at that directory; Select takes the one chosen
    keys(&mut wp, "1");
    f(&mut wp, F::Underline);
    assert!(screen(&wp).contains("Directory Tree ═"), "{}", screen(&wp));
    f(&mut wp, F::Right);
    f(&mut wp, F::Down);
    assert!(lit(&wp, "one"), "{}", screen(&wp));
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("═ Macros/Keyboards/Button Bar ═"), "{}", screen(&wp));
    assert_eq!(macros(&wp, 0), Some(d.join("one").as_path()));
    assert!(lit(&wp, " OK "), "{}", screen(&wp));
    // the shared path, with the button; Esc in the tree: the field as it was
    keys(&mut wp, "2");
    f(&mut wp, F::Underline);
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("═ Macros/Keyboards/Button Bar ═") && macros(&wp, 1).is_none());
    f(&mut wp, F::Cancel);
    // F6: QuickList; a directory given back by it is taken
    keys(&mut wp, "2");
    f(&mut wp, F::Bold);
    assert!(screen(&wp).contains("QuickList ═"), "{}", screen(&wp));
    let list = wp.screens.pop().unwrap();
    assert!(crate::fileprompt::give(&mut wp, &d.join("one").join("two").display().to_string(), true));
    drop(list);
    assert_eq!(macros(&wp, 1), Some(d.join("one").join("two").as_path()));
    // Use as Pattern: in the field, not yet taken
    keys(&mut wp, "2");
    crate::fileprompt::give(&mut wp, &d.display().to_string(), false);
    assert_eq!(macros(&wp, 1), Some(d.join("one").join("two").as_path()));
    f(&mut wp, F::Enter);
    assert_eq!(macros(&wp, 1), Some(d.as_path()));
    // Cancel of the box puts both paths back
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("═ Location of Files ═"), "{}", screen(&wp));
    assert_eq!((macros(&wp, 0), macros(&wp, 1)), (Some(d.as_path()), None));
    // every box one level down has the buttons
    for (k, t) in [('3', "Writing Tools"), ('5', "Style Files"), ('9', "QuickFinder Files")] {
        wp.input(Input::Char(k));
        let s = screen(&wp);
        assert!(s.contains(&format!("═ {t} ═")) && s.matches("Directory Tree... F8    QuickList... F6").count() >= 1, "{s}");
        let box_line = s.lines().find(|l| l.contains("Directory Tree... F8") && l.contains('║'));
        assert!(box_line.is_some_and(|l| l.contains("Cancel")), "{t}\n{s}");
        f(&mut wp, F::Cancel);
    }
    // F8 with nothing typed yet: the first path
    f(&mut wp, F::Underline);
    assert!(screen(&wp).contains("Directory Tree ═"), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Cancel);
    let _ = std::fs::remove_dir_all(&d);
    crate::dlg::set(false);
}

// ------------------------------------------------------------- issue 49

fn select(wp: &mut Wp, k: char) {
    crate::menubar::open(wp, None);
    keys(wp, "es");
    wp.input(Input::Char(k));
}

#[test]
fn edit_select_only_blocks_the_text() {
    let mut wp = six();
    keys(&mut wp, "One a. Two b. Three c.");
    f(&mut wp, F::Enter);
    keys(&mut wp, "Next.");
    wp.ed().cursor = 9;
    for (k, want) in [('s', (7, 14)), ('p', (0, 23)), ('a', (0, 28))] {
        select(&mut wp, k);
        assert!(!wp.has_screens(), "{k}\n{}", screen(&wp));
        assert!(screen(&wp).contains("Block on"), "{}", screen(&wp));
        let e = wp.ed();
        assert_eq!((e.block_anchor, e.cursor), (Some(want.0), want.1), "{k}");
        e.block_anchor = None;
        e.cursor = 9;
    }
    // Ctrl-X and Ctrl-C go on from there: the Block is an ordinary one
    select(&mut wp, 's');
    crate::move62::cut(&mut wp);
    assert_eq!(text(&wp).lines().next(), Some("One a. Three c."));
    // Ctrl-F4 without a block: the Move box, as before
    f(&mut wp, F::Move);
    assert!(screen(&wp).contains("═ Move ═"), "{}", screen(&wp));
    keys(&mut wp, "1");
    assert!(wp.has_screens() && wp.ed_ref().block_anchor.is_some());
    f(&mut wp, F::Cancel);
    crate::dlg::set(false);
}

// ------------------------------------------------------------- issue 36

fn quick(wp: &mut Wp) {
    f(wp, F::Thesaurus);
    keys(wp, "6");
}

#[test]
fn the_quickcorrect_box_is_laid_out_as_in_6_2() {
    let mut wp = six();
    quick(&mut wp);
    has_box(&wp, 4, 1, &[
        "╔═══════════════════════════ QuickCorrect ════════════════════════════╗",
        "║                                                                     ║",
        "║ ┌─Sentence Corrections──────────────────┐                           ║",
        "║ │ 1. [ ] Capitalize First Letter        │                           ║",
        "║ │ 2. [X] Correct TWo IRregular CApitals │                           ║",
        "║ │ 3. [ ] Double Space to Single Space   │                           ║",
        "║ └───────────────────────────────────────┘                           ║",
        "║ ┌─End of Sentence Corrections───────────┐                           ║",
        "║ │ 4. (■) None                           │                           ║",
        "║ │ 5. ( ) Single Space to Two Spaces     │                           ║",
        "║ │ 6. ( ) Two Spaces to Single Space     │                           ║",
        "║ └───────────────────────────────────────┘                           ║",
        "║                                        Open          Close          ║",
        "║   7. [X] Turn on Single Quotes          ‘  4,29        ’  4,28      ║",
        "║                                                                     ║",
        "║   8. [X] Turn on Double Quotes          “  4,32        ”  4,31      ║",
        "║                                                                     ║",
        "║   9. [ ] Use Regular Quotes with Numbers                            ║",
        "║                                                                     ║",
        "║   R. [X] Replace Words as You Type                                  ║",
        "║                                                                     ║",
        "║    Replacement Word List... F5                     OK      Cancel   ║",
    ]);
    // 7 off, 7 on: the cursor in Open, no numbers, F5 is List Quotes
    keys(&mut wp, "77");
    has_box(&wp, 4, 14, &["║      [X] Turn on Single Quotes          ‘  4,29        ’  4,28      ║"]);
    assert!(screen(&wp).contains("List Quotes... F5"));
    f(&mut wp, F::List);
    let s = screen(&wp);
    for w in ["═ List Open Single Quotes ═", "‘ 4,29", "By the Language of the Text", "Typographic", "‛ 4,27", "Inverted Typographic", "Heavy Dingbat", "' 0,39", "Neutral", "Select", "Cancel"] {
        assert!(s.contains(w), "no {w}\n{s}");
    }
    f(&mut wp, F::Cancel);
    assert!(wp.has_screens());
    f(&mut wp, F::Cancel);
    // F5 elsewhere: the word list
    quick(&mut wp);
    f(&mut wp, F::List);
    assert!(screen(&wp).contains("QuickCorrect Replacement Word List"));
    f(&mut wp, F::Cancel);
    f(&mut wp, F::Cancel);
    crate::dlg::set(false);
}

/// Typed text with the box used as a person does, then what is kept.
#[test]
fn the_quotes_chosen_in_the_box_are_typed() {
    let _usual = Usual;
    let typed = |wp: &mut Wp| {
        wp.ed().doc.els.clear();
        wp.ed().cursor = 0;
        keys(wp, "\"a 'b' don't\" ");
        text(wp)
    };
    let mut wp = six();
    assert_eq!(typed(&mut wp), "“a ‘b’ don’t” ");
    // single quotes off, double ones on
    quick(&mut wp);
    keys(&mut wp, "7");
    f(&mut wp, F::Exit);
    assert_eq!(typed(&mut wp), "“a 'b' don't” ");
    assert_eq!((wp.settings.ext.smart_quotes, wp.settings.ext.qc.single), (true, Some(false)));
    // the other way round
    quick(&mut wp);
    keys(&mut wp, "87");
    f(&mut wp, F::Exit);
    assert_eq!(typed(&mut wp), "\"a ‘b’ don’t\" ");
    let back = crate::settings::Settings::parse(&wp.settings.text());
    assert_eq!((back.ext.smart_quotes, back.ext.qc.clone()), (false, wp.settings.ext.qc.clone()));
    // both on; open double: the third of the list, close double: Neutral
    quick(&mut wp);
    keys(&mut wp, "8");
    f(&mut wp, F::List);
    f(&mut wp, F::Down);
    f(&mut wp, F::Down);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("‟  4,30"), "{}", screen(&wp));
    f(&mut wp, F::List);
    f(&mut wp, F::End);
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains("\"  0,34"), "{}", screen(&wp));
    f(&mut wp, F::Exit);
    assert_eq!(typed(&mut wp), "‟a ‘b’ don’t\" ");
    assert_eq!(wp.settings.ext.qc.single, None);
    let back = crate::settings::Settings::parse(&wp.settings.text());
    assert_eq!(back.ext.qc.marks, [None, None, Some('‟'), Some('"')]);
    // Cancel keeps nothing; a character made with Compose at a mark is taken
    quick(&mut wp);
    keys(&mut wp, "88");
    f(&mut wp, F::Compose);
    keys(&mut wp, "4,30");
    f(&mut wp, F::Enter);
    f(&mut wp, F::Tab);
    f(&mut wp, F::Compose);
    keys(&mut wp, "U+00BB");
    f(&mut wp, F::Enter);
    assert!(screen(&wp).contains('»') && wp.ed_ref().doc.els.iter().all(|e| *e != El::Ch('»')), "{}", screen(&wp));
    f(&mut wp, F::Cancel);
    assert_eq!(wp.settings.ext.qc.marks[3], Some('"'));
    // back to the language of the text
    quick(&mut wp);
    keys(&mut wp, "88");
    f(&mut wp, F::List);
    f(&mut wp, F::Home);
    f(&mut wp, F::Enter);
    f(&mut wp, F::List);
    f(&mut wp, F::Home);
    f(&mut wp, F::Enter);
    f(&mut wp, F::Exit);
    assert_eq!(wp.settings.ext.qc.marks, [None; 4]);
    wp.settings.ext.quote_lang = "DE".into();
    assert_eq!(typed(&mut wp), "„a ‚b’ don’t“ ");
    // the one switch of Typing Aids (5.1) is for both kinds
    crate::dlg::set(false);
    wp.settings.ext.quote_lang = "US".into();
    wp.push(crate::aids::setup_screen());
    for (key, want) in [('n', "\"a 'b' don't\" "), ('y', "“a ‘b’ don’t” ")] {
        wp.settings.ext.qc.single = Some(key == 'n');
        wp.input(Input::Char('1'));
        wp.input(Input::Char(key));
        assert_eq!((wp.settings.ext.smart_quotes, wp.settings.ext.qc.single), (key == 'y', None));
        let menu = wp.screens.pop().unwrap();
        assert_eq!(typed(&mut wp), want);
        wp.push(menu);
    }
}

#[test]
fn the_macro_commands_for_single_and_double_quotes_are_two() {
    let _usual = Usual;
    let mut wp = six();
    crate::mac6_tests::start(&mut wp, "SingleSmartQuote(Off!) Type(\"'a' \"+NTOC(34)+\"b\"+NTOC(34)+?SingleSmartQuote+?DoubleSmartQuote)");
    crate::mac6_tests::pump(&mut wp);
    assert_eq!(text(&wp), "'a' “b”01");
    let mut wp = six();
    crate::mac6_tests::start(&mut wp, "DoubleSmartQuote(Off!) Type(\"'a' \"+NTOC(34)+\"b\"+NTOC(34)+?SingleSmartQuote+?DoubleSmartQuote)");
    crate::mac6_tests::pump(&mut wp);
    assert_eq!(text(&wp), "‘a’ \"b\"10");
    crate::dlg::set(false);
}
