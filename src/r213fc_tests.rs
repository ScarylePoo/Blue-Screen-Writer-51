//! Round 2.0.13, fixes after the review of the 6.2 boxes, the outline
//! choices, Exit and the macros recorded before.

use crate::doc::{Code, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input, K62_OUTLINE, K62_SAVE};
use crate::ui::{MouseKind, Wp};
use std::path::{Path, PathBuf};

/// A folder and settings of the test's own.
struct Own(PathBuf);

impl Own {
    fn new(name: &str) -> Own {
        let d = std::env::temp_dir().join(format!("bsw51_r213fc_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("work")).unwrap();
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("config")));
        Own(d)
    }
    fn wp(&self, six: bool) -> Wp {
        crate::dlg::set(six);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if six { "62" } else { "51" }.into();
        wp.cwd = self.0.join("work");
        wp
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join("work").join(name)
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = None);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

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
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
}

fn text(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

fn disk(p: &Path) -> String {
    let d = crate::fileio::load(p).unwrap();
    d.plain_text(0, d.len())
}

/// A click on the text `t` of the screen.
fn click(wp: &mut Wp, t: &str) {
    let l = lines(wp);
    let (y, x) = l.iter().enumerate().find_map(|(y, l)| l.find(t).map(|b| (y, l[..b].chars().count()))).unwrap_or_else(|| panic!("no {t}:\n{}", l.join("\n")));
    wp.mouse(MouseKind::Down, x + 1, y);
    wp.mouse(MouseKind::Up, x + 1, y);
}

// ------------------------------------------------- outlines and tables

/// `One` as an outline item, a table with `cell`, `after`, a second table
/// with nothing between; the cursor behind the first letter of `word`.
fn with_tables(o: &Own, word: &str) -> Wp {
    let mut wp = o.wp(true);
    keys(&mut wp, "One");
    f(&mut wp, F::Other(K62_OUTLINE));
    keys(&mut wp, "21");
    let table = || {
        let mut t = crate::tables::new_table(2, 2, 7200);
        let c = t.iter().position(|e| *e == El::Code(Code::Cell)).unwrap() + 1;
        t.splice(c..c, "cell".chars().map(El::Ch));
        t
    };
    let mut els = wp.ed_ref().doc.els.clone();
    els.push(El::Code(Code::HRt));
    els.extend(table());
    els.extend("after".chars().map(El::Ch));
    els.extend(table());
    let w: Vec<El> = word.chars().map(El::Ch).collect();
    let at = els.windows(w.len()).position(|x| x == w).unwrap() + 1;
    let e = wp.ed();
    e.set_els(els);
    e.cursor = at;
    wp.after_edit();
    wp
}

/// The elements of the first and the second table.
fn tables(wp: &Wp) -> Vec<Vec<El>> {
    let els = &wp.ed_ref().doc.els;
    let is = |k: usize, def: bool| if def { matches!(els[k], El::Code(Code::TblDef { .. })) } else { els[k] == El::Code(Code::TblOff) };
    let ends: Vec<usize> = (0..els.len()).filter(|&k| is(k, false)).collect();
    (0..els.len()).filter(|&k| is(k, true)).zip(ends).map(|(a, b)| els[a..=b].to_vec()).collect()
}

/// Review, 1: an outline choice in the paragraph behind a table works on
/// that paragraph; the tables around it stay as they are.
#[test]
fn an_outline_choice_behind_a_table_leaves_the_table_alone() {
    let o = Own::new("behind");
    for k in ["22", "4\n", "61", "62", "64", "1\n", "5", "T", "#", "block"] {
        let mut wp = with_tables(&o, "after");
        let (was, whole) = (tables(&wp), wp.ed_ref().doc.els.clone());
        assert_eq!(was.len(), 2);
        match k {
            "T" => crate::outline::toggle_item(&mut wp),
            "#" => {
                crate::dlg::set(false);
                crate::outline::to_item(&mut wp);
            }
            "block" => {
                f(&mut wp, F::Block);
                f(&mut wp, F::Right);
                assert!(crate::outline62::adjust(&mut wp, crate::outline62::To::Level(2)), "{:?}", wp.message);
            }
            _ => {
                f(&mut wp, F::Other(K62_OUTLINE));
                keys(&mut wp, k);
            }
        }
        assert_eq!(tables(&wp), was, "{k}: {:?}", wp.message);
        let els = &wp.ed_ref().doc.els;
        assert_ne!(*els, whole, "{k} did nothing: {:?}", wp.message);
        // (what is new stands between the tables)
        let off = els.iter().position(|e| *e == El::Code(Code::TblOff)).unwrap();
        let def = els.iter().rposition(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        assert!(off < def && def - off > "after".len() + 1, "{k}");
        assert_eq!(els[..off], whole[..off], "{k}");
    }
    // a block that takes a table with it is refused
    let mut wp = with_tables(&o, "after");
    let n = wp.ed_ref().doc.len();
    wp.ed().block_anchor = Some(wp.ed_ref().cursor);
    wp.ed().cursor = n;
    let whole = wp.ed_ref().doc.els.clone();
    assert!(!crate::outline62::adjust(&mut wp, crate::outline62::To::Level(2)));
    assert_eq!(wp.ed_ref().doc.els, whole);
}

/// Review, 7: in a table each choice says so, and the box stays.
#[test]
fn an_outline_choice_in_a_table_says_why_not() {
    let o = Own::new("intable");
    for k in ["1", "5", "22", "4\n", "61", "62", "64"] {
        let mut wp = with_tables(&o, "cell");
        let whole = wp.ed_ref().doc.els.clone();
        f(&mut wp, F::Other(K62_OUTLINE));
        keys(&mut wp, k);
        assert_eq!(wp.message.as_deref(), Some("ERROR: Not available in a table"), "{k}");
        assert!(wp.has_screens() && wp.ed_ref().doc.els == whole, "{k}");
    }
}

/// Review, 10: Set Paragraph Number and Define by mouse, from Tools,
/// Outline, Outline Options.
#[test]
fn paragraph_numbers_by_mouse() {
    let o = Own::new("mouse");
    let mut wp = o.wp(true);
    keys(&mut wp, "One");
    f(&mut wp, F::Other(K62_OUTLINE));
    click(&mut wp, "Set Paragraph Number:");
    keys(&mut wp, "5");
    click(&mut wp, "OK");
    assert!(!wp.has_screens(), "{}", screen(&wp));
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::ParNumDef(d)) if d.start_text().starts_with('5'))));
    f(&mut wp, F::Other(K62_OUTLINE));
    click(&mut wp, "Insert Outline Level");
    keys(&mut wp, "1");
    assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(Code::ParNum(_)))));
    // Define: the numbers of a style, by Edit of the list
    f(&mut wp, F::Other(K62_OUTLINE));
    click(&mut wp, "Outline Style...");
    click(&mut wp, "Edit...");
    let s = screen(&wp);
    assert!(s.contains("Starting Paragraph Number") && s.contains("User-defined"), "{s}");
}

// ------------------------------------------------------------ read-only

fn set_read_only(p: &Path, on: bool) {
    let mut m = std::fs::metadata(p).unwrap().permissions();
    m.set_readonly(on);
    std::fs::set_permissions(p, m).unwrap();
}

/// Review, 2: a read-only file is not written over and stays read-only,
/// in both interfaces (as the real ones, measured).
#[test]
fn a_read_only_file_is_not_written_over() {
    let o = Own::new("ro");
    // F7 Yes, Ctrl-F12 (6.2); F7 Yes Enter, F10 Enter, Ctrl-F12 (5.1)
    for (six, way) in [(true, 0), (true, 1), (false, 0), (false, 2), (false, 1)] {
        let p = o.file(&format!("ro{six}{way}.docx"));
        let mut wp = o.wp(six);
        keys(&mut wp, "hello");
        wp.do_save(&p);
        keys(&mut wp, "!");
        set_read_only(&p, true);
        match way {
            0 => {
                f(&mut wp, F::Exit);
                keys(&mut wp, if six { "y" } else { "y\n" });
            }
            1 => f(&mut wp, F::Other(K62_SAVE)),
            _ => {
                f(&mut wp, F::Save);
                keys(&mut wp, "\n");
            }
        }
        let what = format!("6.2 {six}, way {way}: {:?}\n{}", wp.message, screen(&wp));
        assert!(std::fs::metadata(&p).unwrap().permissions().readonly(), "{what}");
        assert!(!disk(&p).contains('!'), "{what}");
        assert!(wp.ed_ref().modified && !wp.quit && text(&wp).starts_with("hello!"), "{what}");
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR: File creation error")), "{what}");
        assert!(screen(&wp).contains("read-only"), "{what}");
        // the name is asked for again at once: another one saves (5.1: the
        // error stands in the place of the prompt until the next key)
        assert!(wp.has_screens(), "{what}");
        if !six {
            f(&mut wp, F::End);
        }
        assert!(screen(&wp).contains(if six { "Save Document" } else { "Document to be saved:" }), "{what}");
        let q = p.with_file_name(format!("rw{six}{way}.docx"));
        if !six {
            for _ in 0..300 {
                f(&mut wp, F::Backspace);
            }
        }
        for c in q.display().to_string().chars() {
            wp.input(Input::Char(c));
        }
        f(&mut wp, F::Enter);
        if q.exists() {
            assert!(disk(&q).starts_with("hello!"), "{what}");
        } else {
            panic!("not saved under the other name: {what}\n{}", screen(&wp));
        }
        set_read_only(&p, false);
    }
    // a save by a macro: the error, the file as it was
    let p = o.file("mac.docx");
    let mut wp = o.wp(true);
    keys(&mut wp, "hello");
    wp.do_save(&p);
    keys(&mut wp, "!");
    set_read_only(&p, true);
    wp.do_save(&p);
    assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR")) && wp.ed_ref().modified);
    assert!(std::fs::metadata(&p).unwrap().permissions().readonly() && !disk(&p).contains('!'));
    set_read_only(&p, false);
}

// ------------------------------------------------- macros made before

/// Review, 3: Shift-F5 o digit is the line On, Off, Move ... it was.
#[test]
fn shift_f5_o_and_a_digit_as_before() {
    let o = Own::new("oldo");
    let run = |k: &str| {
        let mut wp = o.wp(true);
        keys(&mut wp, "x");
        f(&mut wp, F::DateOutline);
        keys(&mut wp, k);
        wp
    };
    for d in ["1", "2"] {
        let (a, b) = (run(&format!("o{d}")), run(&format!("4{d}")));
        assert_eq!(a.ed_ref().doc.els, b.ed_ref().doc.els);
        assert!(a.ed_ref().doc.els.contains(&El::Code(Code::Outline(d == "1"))), "{d}");
    }
}

/// Review, 3: Screen Size, P is Keep proportions as K is, though not shown.
#[test]
fn p_still_takes_keep_proportions() {
    let o = Own::new("oldp");
    for six in [true, false] {
        let at = |c: char| {
            let mut wp = o.wp(six);
            f(&mut wp, F::Setup);
            keys(&mut wp, "2");
            let k = lines(&wp).iter().find(|l| l.contains("Screen Size")).map(|l| l.trim_start_matches([' ', '║', '│']).chars().next().unwrap()).unwrap_or_else(|| panic!("{}", screen(&wp)));
            keys(&mut wp, &k.to_string());
            let shown = screen(&wp);
            keys(&mut wp, &c.to_string());
            (shown, screen(&wp))
        };
        let (shown, p) = at('p');
        assert!(shown.contains("Keep proportions"), "{shown}");
        assert!(p.contains("Keep the proportions of the window"), "{p}");
        assert_eq!(at('K').1, p);
    }
}

// --------------------------------------------------------- merge boxes

/// Review, 4 (measured on 6.2): Esc in the first Merge Codes box leaves
/// the document untouched; F7 is OK: a Form file from then on, changed.
#[test]
fn looking_at_the_merge_codes_changes_nothing() {
    let o = Own::new("look");
    let mut wp = o.wp(true);
    keys(&mut wp, "x");
    wp.ed().modified = false;
    f(&mut wp, F::MergeCodes);
    for k in [F::Tab, F::Tab, F::Tab, F::Down, F::Esc] {
        f(&mut wp, k);
    }
    assert!(!wp.has_screens() && !wp.ed_ref().modified && wp.ed_ref().doc.opts.merge_kind == 0, "{}", screen(&wp));
    f(&mut wp, F::MergeCodes);
    f(&mut wp, F::Exit);
    assert!(screen(&wp).contains("Merge Codes (Form File)") && wp.ed_ref().modified && wp.ed_ref().doc.opts.merge_kind == 1);
}

/// Review, 5: Print of a text data file keeps a page break of its own.
#[test]
fn print_of_a_data_file_keeps_other_page_breaks() {
    let o = Own::new("print");
    let mut wp = o.wp(true);
    let end = || [El::Code(Code::Merge("END RECORD".into())), El::Code(Code::HPg)];
    let mut els = vec![El::Ch('a')];
    els.extend(end());
    els.push(El::Ch('b'));
    els.extend(end());
    els.extend([El::Ch('c'), El::Code(Code::HPg), El::Ch('d')]);
    wp.ed().set_els(els.clone());
    wp.ed().doc.opts.merge_kind = 2;
    f(&mut wp, F::MergeCodes);
    keys(&mut wp, "p");
    let m = wp.message.clone().unwrap_or_default();
    assert!(m.contains("the data file, 2 page(s)"), "{m}");
    assert_eq!(wp.ed_ref().doc.els, els);
}

/// Review, 6: a file that cannot hold the merge kind is saved with a word
/// about it, and only then.
#[test]
fn the_merge_kind_a_file_cannot_hold_is_named() {
    let o = Own::new("kind");
    for (ext, kept) in [("odt", false), ("rtf", false), ("docx", true)] {
        for kind in [0, 2] {
            let p = o.file(&format!("k{kind}.{ext}"));
            let mut wp = o.wp(true);
            keys(&mut wp, "x");
            wp.ed().doc.opts.merge_kind = kind;
            wp.do_save(&p);
            let said = wp.message.as_deref().is_some_and(|m| m.contains("not kept: the merge file kind"));
            assert_eq!(said, kind != 0 && !kept, "{ext} {kind}: {:?}", wp.message);
            assert_eq!(crate::fileio::load(&p).unwrap().opts.merge_kind, if kept { kind } else { 0 }, "{ext}");
        }
    }
}

/// Review, 11: Field Names left with OK or F7 ends the Merge Codes box,
/// too, changed or not (measured on 6.2); Cancel goes back to it.
#[test]
fn field_names_accepted_closes_both_boxes() {
    let o = Own::new("names");
    let open = || {
        let mut wp = o.wp(true);
        crate::merge::merge62::put_field_names(&mut wp, &["aa".to_string()]);
        f(&mut wp, F::MergeCodes);
        keys(&mut wp, "n");
        assert!(screen(&wp).contains("Field Name List"));
        wp
    };
    let mut wp = open();
    let was = wp.ed_ref().doc.els.clone();
    f(&mut wp, F::Exit);
    assert!(!wp.has_screens() && wp.ed_ref().doc.els == was, "{}", screen(&wp));
    let mut wp = open();
    f(&mut wp, F::Tab);
    f(&mut wp, F::Enter);
    assert!(!wp.has_screens(), "{}", screen(&wp));
    let mut wp = open();
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).contains("Merge Codes (Text Data File)"));
}

// --------------------------------------------------------------- others

/// Review, 11: Exit All twice asks once.
#[test]
fn exit_all_twice_asks_once() {
    let o = Own::new("all");
    let mut wp = o.wp(true);
    keys(&mut wp, "one");
    crate::menubar::exit_all(&mut wp);
    crate::menubar::exit_all(&mut wp);
    assert_eq!(wp.screens.len(), 1);
    f(&mut wp, F::Cancel);
    assert!(!wp.has_screens() && !wp.quit && text(&wp).starts_with("one"));
}

/// Review, 11 (measured on 5.1): with Menu Letter Display Normal nothing
/// of the answers of a question is bold; the cursor stands on the default.
#[test]
fn a_question_with_plain_menu_letters() {
    let o = Own::new("plain");
    let mut wp = o.wp(false);
    wp.settings.menu_letters = "none".into();
    wp.apply_doc_theme();
    keys(&mut wp, "x");
    f(&mut wp, F::Exit);
    let g = grid(&wp);
    let row = &g.cells[24 * 80..];
    let is = |k: usize, s: crate::grid::Style| (row[k].fg, row[k].bg, row[k].flags) == (s.fg, s.bg, s.flags);
    assert!((0..13).all(|k| is(k, wp.theme.bold)), "{}", screen(&wp));
    assert!((15..23).all(|k| is(k, wp.theme.normal)), "{}", screen(&wp));
    assert_eq!(g.cursor, Some((15, 24)));
}

/// Review, 8: the letters of the columns in Math Definition: bold in the
/// 6.2 interface, plain in 5.1.
#[test]
fn the_column_letters_of_math_definition() {
    let o = Own::new("math");
    for six in [true, false] {
        let mut wp = o.wp(six);
        wp.apply_doc_theme();
        wp.push(crate::math::math_columns_menu());
        keys(&mut wp, "d");
        let g = grid(&wp);
        assert!(screen(&wp).contains("Math Definition"), "{}", screen(&wp));
        let c = &g.cells[2 * 80 + 26];
        let st = if six { wp.theme.bold } else { wp.theme.normal };
        assert_eq!((c.ch, c.fg, c.bg, c.flags), ('A', st.fg, st.bg, st.flags), "6.2 {six}");
        assert_ne!(wp.theme.bold, wp.theme.normal);
    }
}

/// Review, 9: Date Formats and the list of Show Levels on a small screen
/// leave the status line alone.
#[test]
fn boxes_on_twenty_lines_leave_the_status_line() {
    let o = Own::new("small");
    for cols in [80, 40] {
        let mut wp = o.wp(true);
        (wp.cols, wp.rows) = (cols, 20);
        keys(&mut wp, "x");
        let status = lines(&wp)[19].clone();
        f(&mut wp, F::DateOutline);
        keys(&mut wp, "3");
        let l = lines(&wp);
        assert!(l[19] == status && l.iter().any(|l| l.contains("C. ( )")), "{}", l.join("\n"));
        f(&mut wp, F::Cancel);
        f(&mut wp, F::Cancel);
        f(&mut wp, F::Other(K62_OUTLINE));
        keys(&mut wp, "93");
        let l = lines(&wp);
        assert!(l[19] == status && l.iter().any(|l| l.contains("Show")), "{}", l.join("\n"));
    }
}
