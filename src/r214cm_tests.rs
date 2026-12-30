//! Tests of round 2.0.14, helper CM (issue 66, forum post 110): document
//! comments.  The screens expected were measured on the real 5.1 and 6.2.

use crate::doc::{Code, ColKind, El};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn fresh_at(six: bool, cols: usize, rows: usize) -> Wp {
    crate::dlg::set(six);
    crate::dlg::set_extras(true);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(cols, rows);
    wp.settings.interface = if six { "62" } else { "51" }.into();
    wp.settings.screen_mode = "text".into();
    wp.settings.default_dir = None;
    wp.cwd = std::env::temp_dir();
    wp
}

fn fresh(six: bool) -> Wp {
    fresh_at(six, 80, 25)
}

fn grid(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

/// The columns the page stands to the right on this program's text screen
/// of 80 columns (5.1 has the left margin in the first column).
const PAGE: usize = 7;

/// The rows of the screen, the text of the document from its margin on.
fn screen(wp: &Wp) -> Vec<String> {
    let g = grid(wp);
    let row = |r: &[crate::grid::Cell]| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string();
    g.cells.chunks(g.cols).map(|r| if r.iter().take(PAGE).all(|c| c.ch == ' ') { row(&r[PAGE..]) } else { row(r) }).collect()
}

/// (row, column) of the cursor, in the document from the margin on.
fn cursor(wp: &Wp) -> (usize, usize) {
    let (c, r) = grid(wp).cursor.unwrap();
    (r, if wp.ed_ref().comment_box { c } else { c.saturating_sub(PAGE) })
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
}

/// Create a comment with the keys of the interface.
fn comment(wp: &mut Wp, text: &str) {
    begin(wp);
    typed(wp, text);
    f(wp, F::Exit);
}

fn begin(wp: &mut Wp) {
    if crate::dlg::on() {
        f(wp, F::Footnote);
        typed(wp, "21");
    } else {
        f(wp, F::TextInOut);
        typed(wp, "41");
    }
}

fn edge(a: char, b: char, n: usize) -> String {
    format!("{a}{}{b}", "═".repeat(n - 2))
}

fn codes(wp: &Wp) -> String {
    wp.ed_ref()
        .doc
        .els
        .iter()
        .map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::Comment(t)) => format!("[Comment:{t}]"),
            El::Code(Code::HRt) => "/".into(),
            El::Code(c) => crate::reveal::code_text(c),
        })
        .collect()
}

const LONG: &str = "this is a long comment text that goes on and on until it is wider than one line of the box and still goes on to the third line because we want to see exactly where it wraps on the screen";

#[test]
fn the_comment_screen_of_51() {
    let mut wp = fresh(false);
    typed(&mut wp, "ab");
    begin(&mut wp);
    let s = screen(&wp);
    assert_eq!((s[0].as_str(), s[1].as_str(), s[24].as_str()), ("Document Comment", "", "Press Exit when done"));
    assert_eq!((s[2].clone(), s[19].clone()), (edge('╔', '╗', 79), edge('╚', '╝', 79)));
    assert!((3..19).all(|r| s[r] == format!("║{}║", " ".repeat(77))) && (20..24).all(|r| s[r].is_empty()), "{}", s.join("\n"));
    assert_eq!(cursor(&wp), (3, 2));
    // the title and the name of the key are bold, the rest is not
    let g = grid(&wp);
    assert_eq!(*g.get(0, 0).unwrap(), crate::grid::Cell { ch: 'D', ..*g.get(6, 24).unwrap() });
    assert!(g.get(5, 24).unwrap().fg != g.get(6, 24).unwrap().fg);
    typed(&mut wp, LONG);
    typed(&mut wp, "\nsecond para");
    let s = screen(&wp);
    let inside = |r: usize| s[r].trim_matches('║').trim_end().to_string();
    assert_eq!(inside(3), " this is a long comment text that goes on and on until it is wider than one");
    assert_eq!(inside(4), " line of the box and still goes on to the third line because we want to see");
    assert_eq!((inside(5).as_str(), inside(6).as_str()), (" exactly where it wraps on the screen", " second para"));
    assert_eq!(cursor(&wp), (6, 13));
    // the functions 5.1 refuses here change nothing and open nothing
    let (n, before) = (wp.screens.len(), codes(&wp));
    for k in [F::Tab, F::Indent, F::Center, F::HardPage, F::RevealCodes, F::Block, F::Format, F::Font, F::Footnote, F::Graphics, F::Spell, F::SearchFwd, F::Switch, F::Save, F::List, F::Print, F::DateOutline, F::TextInOut, F::MenuBar, F::Setup, F::Style] {
        f(&mut wp, k);
        assert_eq!((wp.screens.len(), codes(&wp)), (n, before.clone()), "{k:?}");
    }
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), format!("ab[Comment:{LONG}\nsecond para]"));
    let s = screen(&wp);
    assert_eq!((s[0].as_str(), s[1].clone(), s[6].clone()), ("ab", edge('╔', '╗', 80), edge('╚', '╝', 80)));
    assert_eq!(s[2], format!("║ {:<77}║", "this is a long comment text that goes on and on until it is wider than one"));
    assert_eq!(cursor(&wp), (7, 2));
}

/// 75 columns of text to a line, on the comment screen and in the box.
#[test]
fn where_a_line_of_a_comment_ends() {
    let mut wp = fresh(false);
    let b = "b".repeat(69);
    let t = format!("{b} 34567 xyz\n{b} 345678 xyz");
    comment(&mut wp, &t);
    let s = screen(&wp);
    let inside = |s: &[String], r: usize| s[r].trim_matches('║').trim().to_string();
    let want = [format!("{b} 34567"), "xyz".into(), b.clone(), "345678 xyz".into()];
    assert_eq!((2..6).map(|r| inside(&s, r)).collect::<Vec<_>>(), want);
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "42");
    let s = screen(&wp);
    assert_eq!((3..7).map(|r| inside(&s, r)).collect::<Vec<_>>(), want, "{}", s.join("\n"));
}

/// Whatever font, margins and spacing the document has.
#[test]
fn the_comment_screen_is_the_same_everywhere() {
    let mut wp = fresh(false);
    wp.ed().doc.initial_codes = vec![
        El::Code(Code::LRMargin { left: 3600, right: 3600 }),
        El::Code(Code::LineSpacing(200)),
        El::Code(Code::Just(crate::doc::Justify::Center)),
        El::Code(Code::Font(crate::doc::FontSpec { name: "Times New Roman".into(), size_cpt: 2400 })),
    ];
    wp.ed().relayout();
    let init = wp.ed_ref().doc.init.clone();
    begin(&mut wp);
    typed(&mut wp, LONG);
    let s = screen(&wp);
    assert!(s[3].starts_with("║ this is a long") && s[3].ends_with("wider than one  ║") && s[4].starts_with("║ line of the box"), "{}", s.join("\n"));
    f(&mut wp, F::Exit);
    assert!(wp.ed_ref().doc.init == init && wp.ed_ref().doc.initial_codes.len() == 4);
}

#[test]
fn a_long_comment_scrolls_in_the_box() {
    let mut wp = fresh(false);
    begin(&mut wp);
    let l = |r: std::ops::RangeInclusive<usize>| r.map(|k| format!("l{k}")).collect::<Vec<_>>();
    let shown = |wp: &Wp| screen(wp)[3..19].iter().map(|s| s.trim_matches('║').trim().to_string()).collect::<Vec<_>>();
    typed(&mut wp, &l(1..=16).join("\n"));
    assert_eq!(shown(&wp), l(1..=16));
    typed(&mut wp, "\nl17");
    assert_eq!((shown(&wp), cursor(&wp)), (l(2..=17), (18, 5)));
    typed(&mut wp, "\nl18\nl19");
    assert_eq!(shown(&wp), l(4..=19));
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    assert_eq!((shown(&wp), cursor(&wp)), (l(1..=16), (3, 2)));
    f(&mut wp, F::Home);
    f(&mut wp, F::Down);
    assert_eq!(cursor(&wp).0, 18);
    f(&mut wp, F::Exit);
    let s = screen(&wp);
    assert_eq!((s[2].trim_matches('║').trim(), s[20].trim_matches('║').trim()), ("l1", "l19"));
    assert_eq!(cursor(&wp).0, 22);
}

#[test]
fn cancel_on_the_comment_screen_of_51() {
    let mut wp = fresh(false);
    typed(&mut wp, "ab");
    // nothing typed: left at once
    begin(&mut wp);
    f(&mut wp, F::Cancel);
    assert!(wp.screens.is_empty() && codes(&wp) == "ab");
    // an empty comment is none
    comment(&mut wp, "");
    assert_eq!(codes(&wp), "ab");
    begin(&mut wp);
    typed(&mut wp, "abc");
    f(&mut wp, F::Cancel);
    let s = screen(&wp);
    assert!(s[24].starts_with("Cancel changes? No (Yes)") && s[3].starts_with("║ abc"), "{}", s.join("\n"));
    typed(&mut wp, "n");
    typed(&mut wp, "d");
    assert!(screen(&wp)[3].starts_with("║ abcd"));
    f(&mut wp, F::Cancel);
    typed(&mut wp, "y");
    assert!(wp.screens.is_empty() && codes(&wp) == "ab", "{}", codes(&wp));
    // the same when a comment is edited: it stays as it was
    comment(&mut wp, "note");
    typed(&mut wp, "cd");
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "42");
    assert_eq!(cursor(&wp), (3, 2));
    typed(&mut wp, "x");
    assert!(screen(&wp)[3].starts_with("║ xnote"));
    f(&mut wp, F::Cancel);
    typed(&mut wp, "y");
    assert_eq!(codes(&wp), "ab[Comment:note]cd");
}

#[test]
fn the_box_parts_the_line_where_the_comment_stands() {
    let mut wp = fresh(false);
    typed(&mut wp, "AAA\nBBBB");
    comment(&mut wp, "mid");
    typed(&mut wp, "CCCC");
    let s = screen(&wp);
    let mid = format!("║ {:<77}║", "mid");
    assert_eq!(s[..6], ["AAA".into(), "BBBB".into(), edge('╔', '╗', 80), mid, edge('╚', '╝', 80), "    CCCC".into()]);
    assert_eq!(cursor(&wp), (5, 8));
    for want in [(5, 7), (5, 6), (5, 5), (5, 4), (1, 4), (1, 3)] {
        f(&mut wp, F::Left);
        assert_eq!(cursor(&wp), want);
    }
    f(&mut wp, F::Up);
    assert_eq!(cursor(&wp), (0, 3));
    f(&mut wp, F::Down);
    assert_eq!(cursor(&wp), (1, 3));
    f(&mut wp, F::End);
    assert_eq!(cursor(&wp), (5, 8));
    // at the top of the document: before the first line (issue 66)
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    comment(&mut wp, "top");
    let s = screen(&wp);
    assert!(s[0].is_empty() && s[2].starts_with("║ top ") && s[4] == "AAA" && s[5] == "BBBB" && s[9] == "    CCCC", "{}", s.join("\n"));
    assert_eq!(cursor(&wp), (4, 0));
    f(&mut wp, F::Left);
    assert_eq!(cursor(&wp), (0, 0));
    // the start of the document is behind the comment, Home,Home,Home,Up in front
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    assert_eq!(cursor(&wp), (4, 0));
    // two in a row: a blank row between their boxes
    comment(&mut wp, "two");
    let s = screen(&wp);
    assert!(s[2].starts_with("║ top ") && s[4].is_empty() && s[6].starts_with("║ two ") && s[8] == "AAA", "{}", s.join("\n"));
    // at the end of a line
    f(&mut wp, F::End);
    comment(&mut wp, "end");
    let s = screen(&wp);
    assert!(s[8] == "AAA" && s[10].starts_with("║ end ") && s[12].is_empty() && s[13] == "BBBB", "{}", s.join("\n"));
    assert_eq!(cursor(&wp), (12, 3));
}

/// Line spacing: the blank row comes behind the text below the box.
#[test]
fn with_line_spacing_and_reveal_codes() {
    let mut wp = fresh(false);
    wp.ed().insert_code(Code::LineSpacing(200));
    typed(&mut wp, "aa bb");
    comment(&mut wp, "note");
    typed(&mut wp, "cc dd\nee");
    let s = screen(&wp);
    assert!(s[0] == "aa bb" && s[2].starts_with("║ note") && s[4] == "     cc dd" && s[5].is_empty() && s[6] == "ee", "{}", s.join("\n"));
    f(&mut wp, F::RevealCodes);
    let s = screen(&wp);
    assert!(s[2].starts_with("║ note") && s[4] == "     cc dd", "{}", s.join("\n"));
    assert!(s.iter().any(|l| l.contains("aa bb[Comment]cc dd[HRt]")), "{}", s.join("\n"));
}

#[test]
fn convert_and_block_in_51() {
    let mut wp = fresh(false);
    typed(&mut wp, "ab");
    comment(&mut wp, "plain");
    typed(&mut wp, "cd");
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "43");
    assert_eq!((codes(&wp).as_str(), wp.ed_ref().cursor), ("abplaincd", 2));
    f(&mut wp, F::Block);
    f(&mut wp, F::End);
    f(&mut wp, F::TextInOut);
    assert!(screen(&wp)[24].starts_with("Create a comment? No (Yes)"));
    typed(&mut wp, "y");
    assert_eq!(codes(&wp), "ab[Comment:plaincd]");
    assert_eq!(cursor(&wp), (4, 2));
    // the text of a comment is not found by Search
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    f(&mut wp, F::SearchFwd);
    typed(&mut wp, "plain");
    f(&mut wp, F::SearchFwd);
    assert!(screen(&wp)[24].contains("Not found"), "{}", screen(&wp)[24]);
    // Undo brings back what Convert and Edit changed
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "43");
    wp.ed().undo();
    assert_eq!(codes(&wp), "ab[Comment:plaincd]");
}

/// Bold and underline in a comment (the screens, the codes and the bytes
/// of the file as the real 5.1 has them).
#[test]
fn bold_and_underline_in_a_comment_of_51() {
    let mut wp = fresh(false);
    let colour = |wp: &Wp, r: usize, c: usize| grid(wp).get(c, r).map(|x| (x.fg, x.bg, x.flags)).unwrap();
    // (the document's own normal, bold and underlined text)
    typed(&mut wp, "n");
    f(&mut wp, F::Bold);
    typed(&mut wp, "b");
    f(&mut wp, F::Bold);
    f(&mut wp, F::Underline);
    typed(&mut wp, "u");
    let own = [0, 1, 2].map(|c| colour(&wp, 0, PAGE + c));
    let look = |wp: &Wp, r: usize, c: usize| own.iter().position(|t| *t == colour(wp, r, c));
    let mut wp = fresh(false);
    typed(&mut wp, "aa");
    begin(&mut wp);
    f(&mut wp, F::Bold);
    typed(&mut wp, "bold");
    f(&mut wp, F::Bold);
    typed(&mut wp, " plain ");
    f(&mut wp, F::Underline);
    typed(&mut wp, "under");
    f(&mut wp, F::Underline);
    let at = [2, 5, 7, 13, 17];
    assert_eq!(at.map(|c| look(&wp, 3, c)), [1, 1, 0, 2, 2].map(Some), "{}", screen(&wp).join("\n"));
    f(&mut wp, F::Exit);
    typed(&mut wp, "zz");
    assert_eq!(screen(&wp)[2].trim_end_matches(['║', ' ']), "║ bold plain under");
    assert_eq!(at.map(|c| look(&wp, 2, c)), [1, 1, 0, 2, 2].map(Some));
    // the file: the codes in the text of the comment
    let bytes = crate::wp5w::write(&wp.ed_ref().doc);
    let want = b"\x01\xc3\x0c\xc3bold\xc4\x0c\xc4 plain \xc3\x0e\xc3under\xc4\x0e\xc4\x23\x00\x02\xd9zz";
    assert!(bytes.windows(want.len()).any(|w| w == want), "{:x?}", &bytes[bytes.len().saturating_sub(80)..]);
    // Edit keeps them, Convert brings the codes
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "42");
    f(&mut wp, F::End);
    typed(&mut wp, "!");
    f(&mut wp, F::Exit);
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "43");
    let c = codes(&wp);
    assert!(matches!(c.as_str(), "aa[BOLD]bold[bold] plain [UND]under![und]zz" | "aa[BOLD]bold[bold] plain [UND]under[und]!zz"), "{c}");
    // the block with its codes becomes the comment; nothing typed: none
    f(&mut wp, F::Block);
    (0..3).for_each(|_| f(&mut wp, F::Home));
    f(&mut wp, F::Down);
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "y");
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "43");
    assert_eq!(codes(&wp), c);
    let mut wp = fresh(false);
    begin(&mut wp);
    f(&mut wp, F::Bold);
    f(&mut wp, F::Bold);
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "");
    // Backspace over a code deletes it without a question
    begin(&mut wp);
    f(&mut wp, F::Bold);
    typed(&mut wp, "bb");
    f(&mut wp, F::Bold);
    f(&mut wp, F::Backspace);
    typed(&mut wp, "n");
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "[Comment:bbn]");
}

/// The keys that open something elsewhere do nothing on the comment screen
/// of 5.1; Repeat is Cancel, Ctrl-PgDn deletes the rest at once, a macro runs
/// (each tried on the real 5.1).
#[test]
fn other_keys_on_the_comment_screen_of_51() {
    let mut wp = fresh(false);
    typed(&mut wp, "doc");
    begin(&mut wp);
    typed(&mut wp, "note");
    let s = screen(&wp);
    for k in [F::Keyboard, F::MacroCommands, F::MacroDefine, F::GoTo, F::Compose, F::Macro, F::Setup] {
        f(&mut wp, k);
        assert!(screen(&wp) == s && wp.screens.len() == 1 && wp.recording.is_none(), "{k:?}\n{}", screen(&wp).join("\n"));
    }
    f(&mut wp, F::Esc);
    assert!(screen(&wp)[24].starts_with("Cancel changes? No (Yes)"));
    typed(&mut wp, "n");
    f(&mut wp, F::Help);
    assert_eq!(wp.screens.len(), 2);
    f(&mut wp, F::Enter);
    let keys = [Input::Char('q'), Input::Char('q'), Input::Func(F::Setup), Input::Char('r')];
    crate::wpm::run_body(&mut wp, "ALTT", keys.iter().filter_map(crate::wpm::input_word).collect());
    while crate::wpm::is_running(&wp) {
        crate::pump(&mut wp);
    }
    assert!(screen(&wp)[3].starts_with("║ noteqqr "), "{}", screen(&wp).join("\n"));
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "doc[Comment:noteqqr]");
    begin(&mut wp);
    typed(&mut wp, "aa\nbb");
    f(&mut wp, F::Home);
    f(&mut wp, F::Home);
    f(&mut wp, F::Up);
    f(&mut wp, F::DelEop);
    typed(&mut wp, "n");
    f(&mut wp, F::Exit);
    assert_eq!(codes(&wp), "doc[Comment:noteqqr][Comment:n]");
}

/// A long comment wraps the same with attributes, which go on in the next
/// line.
#[test]
fn an_attribute_goes_on_over_the_lines() {
    use crate::comments::{box_lines, plain, rich_text, runs};
    let mut els = vec![El::Code(Code::AttrOn(crate::doc::Attr::Bold))];
    els.extend(LONG.chars().map(El::Ch));
    let t = rich_text(&els);
    assert_eq!(plain(&t), LONG);
    assert_eq!(box_lines(&t, 70).iter().map(|l| plain(l)).collect::<Vec<_>>(), box_lines(LONG, 70));
    assert_eq!(runs(&t).len(), 1);
    let mut wp = fresh(false);
    wp.ed().insert_code(Code::Comment(t));
    let g = grid(&wp);
    assert!((2..5).all(|r| g.get(3, r).unwrap().fg == wp.theme.attr[0].fg), "{}", screen(&wp).join("\n"));
}

/// Attributes of a comment come back from every format that has them, and
/// what 2.0.13 reads of our own format is the plain text.
#[test]
fn comments_keep_their_attributes_in_files() {
    use crate::doc::{Attr, Document};
    let mut d = Document::from_text("ab");
    let mut els: Vec<El> = vec![];
    for (a, s) in [(Some(Attr::Bold), "bo"), (None, " x\ny "), (Some(Attr::Italic), "it"), (Some(Attr::Underline), "un\nder")] {
        els.extend(a.map(|a| El::Code(Code::AttrOn(a))));
        els.extend(Document::from_text(s).els);
        els.extend(a.map(|a| El::Code(Code::AttrOff(a))));
    }
    let c = Code::Comment(crate::comments::rich_text(&els));
    d.els.insert(1, El::Code(c.clone()));
    let has = |d: &Document, what: &str| assert!(d.els.contains(&El::Code(c.clone())), "{what}: {:?}", d.els);
    has(&crate::wp5::read(&crate::wp5w::write(&d)).unwrap(), "wp5");
    has(&crate::fmt_wp6::read(&crate::fmt_wp6w::write(&d)).unwrap(), "wp6");
    has(&crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap(), "odt");
    // Word files: as Word sees them, without our own part
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(crate::docx::write_docx(&d).unwrap())).unwrap();
    let mut part = |n: &str| {
        let mut x = String::new();
        std::io::Read::read_to_string(&mut z.by_name(n).ok()?, &mut x).ok().map(|_| x)
    };
    has(&crate::docx::read_parts(&mut |n: &str| if n.starts_with("word/") { part(n) } else { None }).unwrap(), "docx");
    assert_eq!(crate::stream::str_to_code(&crate::stream::code_to_str(&c)), Some(c.clone()));
    let s = crate::stream::code_to_str(&c);
    assert!(s.starts_with("Cmt|bo x\\ny itun\\nder|"), "{s}");
}

/// Neither in a table nor in text columns 5.1 shows a comment.
#[test]
fn no_box_in_tables_and_columns_of_51() {
    let mut wp = fresh(false);
    f(&mut wp, F::ColumnsTable);
    typed(&mut wp, "212\n1\n");
    f(&mut wp, F::Exit);
    typed(&mut wp, "cell");
    comment(&mut wp, "intable");
    typed(&mut wp, "more");
    let s = screen(&wp);
    assert!(s[1].contains("cellmore") && !s.iter().any(|l| l.contains("intable")), "{}", s.join("\n"));
    let c = |c| El::Code(c);
    for kind in [ColKind::Newspaper, ColKind::Parallel] {
        let mut wp = fresh(false);
        let mut els = vec![c(Code::ColDef { kind, cols: vec![(1200, 4800), (5400, 9000)] }), c(Code::ColOn)];
        els.extend("abc".chars().map(El::Ch));
        els.extend([c(Code::Comment("incol".into())), El::Ch('d')]);
        wp.ed().insert_els(&els);
        wp.after_edit();
        let s = screen(&wp);
        assert!(s[0] == "abcd" && !s.iter().any(|l| l.contains("incol")), "{}", s.join("\n"));
    }
}

/// As wide as the window, narrower or wider, also after it was resized.
#[test]
fn as_wide_as_the_window() {
    let mut wp = fresh_at(false, 80, 25);
    comment(&mut wp, LONG);
    for (cols, rows) in [(132, 43), (60, 25), (40, 25), (20, 6), (80, 25)] {
        wp.resize(cols, rows);
        let g = grid(&wp);
        let text: Vec<String> = g.cells.chunks(cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        let boxed: Vec<&String> = text.iter().filter(|r| r.starts_with('║')).collect();
        assert!(!boxed.is_empty() && boxed.iter().all(|r| r.ends_with('║')), "{cols}: {text:?}");
        if rows > 20 {
            let words: Vec<&str> = boxed.iter().flat_map(|r| r.trim_matches('║').split_whitespace()).collect();
            assert_eq!(words.join(" "), LONG, "{cols}");
            assert!(text.contains(&edge('╔', '╗', cols)));
        }
        f(&mut wp, F::TextInOut);
        typed(&mut wp, "42");
        let g = grid(&wp);
        let row = |r: usize| g.cells[r * cols..(r + 1) * cols].iter().map(|c| c.ch).collect::<String>().trim_end().to_string();
        if rows > 20 {
            assert_eq!((row(2), row(rows - 6)), (edge('╔', '╗', cols - 1), edge('╚', '╝', cols - 1)));
            let words: Vec<String> = (3..rows - 6).flat_map(|r| row(r).trim_matches('║').split_whitespace().map(String::from).collect::<Vec<_>>()).collect();
            assert_eq!(words.join(" "), LONG, "{cols}");
        }
        f(&mut wp, F::Exit);
        assert!(wp.screens.is_empty());
    }
    // (resized while the comment is open: the text wraps anew, the document too)
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "42");
    wp.resize(60, 25);
    assert!(screen(&wp)[3].ends_with('║') && screen(&wp)[2] == edge('╔', '╗', 59), "{}", screen(&wp).join("\n"));
    f(&mut wp, F::Exit);
    assert_eq!(screen(&wp)[1], edge('╔', '╗', 60));
}

#[test]
fn comments_of_62() {
    let mut wp = fresh(true);
    let top = wp.doc_top();
    typed(&mut wp, "aaa\nbb");
    begin(&mut wp);
    let s = screen(&wp);
    assert!(s[24].starts_with("Comment:  Press F7 when done.") && s[24].contains("Doc 1 Pg 1"), "{}", s[24]);
    assert!(!s.iter().any(|l| l.contains('╔')));
    let g = grid(&wp);
    assert!(g.get(0, 24).unwrap().fg != g.get(10, 24).unwrap().fg);
    typed(&mut wp, "mid");
    f(&mut wp, F::Exit);
    typed(&mut wp, "cc");
    let s = screen(&wp);
    let mid = format!("║{:<63}║", "mid");
    assert_eq!(s[top + 1..top + 6], ["bb".into(), edge('╔', '╗', 65), mid, edge('╚', '╝', 65), "  cc".into()], "{}", s.join("\n"));
    // 63 columns of text to a line
    let b = "b".repeat(55);
    typed(&mut wp, "\n");
    comment(&mut wp, &format!("{b} 1234567 xyz\n{b} 12345678 xyz"));
    let s = screen(&wp);
    assert!(s.contains(&format!("║{b} 1234567║")) && s.contains(&format!("║{b}        ║")), "{}", s.join("\n"));
    // between the margins in force
    typed(&mut wp, "\n");
    wp.ed().insert_code(Code::LRMargin { left: 2400, right: 1200 });
    comment(&mut wp, "moved");
    let s = screen(&wp);
    let k = s.iter().position(|l| l.contains("moved")).unwrap();
    assert_eq!((s[k - 1].clone(), s[k].clone()), (format!("{}{}", " ".repeat(10), edge('╔', '╗', 55)), format!("{}║{:<53}║", " ".repeat(10), "moved")));
}

#[test]
fn keys_of_a_comment_in_62() {
    let mut wp = fresh(true);
    typed(&mut wp, "one ");
    comment(&mut wp, "two");
    f(&mut wp, F::Footnote);
    typed(&mut wp, "23");
    assert_eq!((codes(&wp).as_str(), wp.ed_ref().cursor), ("one two", 7));
    // Block on: the block becomes the comment at once
    f(&mut wp, F::Block);
    f(&mut wp, F::WordLeft);
    begin(&mut wp);
    assert!(wp.screens.is_empty());
    assert_eq!(codes(&wp), "one [Comment:two]");
    // Undelete, 3 Discard Changes and Exit
    f(&mut wp, F::Footnote);
    typed(&mut wp, "22xy");
    f(&mut wp, F::Backspace);
    f(&mut wp, F::Cancel);
    assert!(screen(&wp).iter().any(|l| l.contains("Discard Changes and Exit")), "{}", screen(&wp).join("\n"));
    typed(&mut wp, "3");
    assert!(wp.screens.is_empty());
    assert_eq!(codes(&wp), "one [Comment:two]");
    // (not offered in the text of the document)
    f(&mut wp, F::Cancel);
    assert!(!screen(&wp).iter().any(|l| l.contains("Discard")));
}

/// Comments take no room on paper.
#[test]
fn a_comment_takes_no_room_on_paper() {
    let mut wp = fresh(false);
    typed(&mut wp, "ab");
    comment(&mut wp, "note");
    typed(&mut wp, "cd\nef");
    let y = |wp: &Wp| wp.ed_ref().layout.lines.iter().map(|l| (l.y, l.height)).collect::<Vec<_>>();
    let with = y(&wp);
    wp.ed().doc.els.retain(|e| !matches!(e, El::Code(Code::Comment(_))));
    wp.ed().relayout();
    assert_eq!(with, y(&wp));
}

/// Comments Display, No: the line is whole and the cursor passes the code
/// (as on the real 5.1).
#[test]
fn hidden_comments_part_no_line() {
    let mut wp = fresh(false);
    crate::layout::COMMENTS_HIDDEN.with(|c| c.set(true));
    typed(&mut wp, "ab");
    comment(&mut wp, "note");
    typed(&mut wp, "cd");
    let s = screen(&wp);
    assert!(s[0] == "abcd" && s[1].is_empty(), "{}", s.join("\n"));
    for want in [3, 2, 1] {
        f(&mut wp, F::Left);
        assert_eq!(cursor(&wp), (0, want));
    }
    f(&mut wp, F::TextInOut);
    typed(&mut wp, "42");
    assert!(screen(&wp)[3].starts_with("║ note"));
    crate::layout::COMMENTS_HIDDEN.with(|c| c.set(false));
}

/// The characters that stand for attributes in a comment come from nowhere
/// but its codes: one that a file or the clipboard brings is left out, and
/// a comment gives its codes in pairs.
#[test]
fn foreign_attribute_characters_are_no_attributes() {
    use crate::comments::{rich_els, rich_text, tidy};
    use crate::doc::{Attr, Document};
    let comment = |d: &Document| d.els.iter().find_map(|e| if let El::Code(Code::Comment(t)) = e { Some(t.clone()) } else { None });
    let paired = |els: &[El]| {
        let mut now = crate::doc::AttrSet::default();
        for (a, on) in els.iter().filter_map(|e| if let El::Code(c) = e { c.attr() } else { None }) {
            assert_ne!(now.has(a), on, "{els:?}");
            now.set(a, on);
        }
        assert_eq!(now, Default::default(), "{els:?}");
    };
    // half a pair, the halves the wrong way round, pairs that cross
    let odd = ["\u{FDD0}x", "x\u{FDE0}", "a\u{FDE1}b\u{FDD3}c", "\u{FDE0}a\u{FDD0}", "\u{FDD0}a\u{FDD1}b\u{FDE0}c", "\u{FDD0}\u{FDD0}a\u{FDE0}b\u{FDE0}", "\u{FDDF}\u{FDEF}"];
    let xml = |t: &str| format!("<office:document xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:mimetype=\"application/vnd.oasis.opendocument.text\"><office:body><office:text><text:p>q<office:annotation><text:p>z{t}</text:p></office:annotation></text:p></office:text></office:body></office:document>");
    let word = |n: &str, t: &str| {
        let w = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
        match n {
            "word/document.xml" => Some(format!("<w:document {w}><w:body><w:p><w:r><w:t>q</w:t></w:r><w:r><w:commentReference w:id=\"0\"/></w:r></w:p></w:body></w:document>")),
            "word/comments.xml" => Some(format!("<w:comments {w}><w:comment w:id=\"0\"><w:p><w:r><w:t>z{t}</w:t></w:r></w:p></w:comment></w:comments>")),
            _ => None,
        }
    };
    for t in odd {
        let text: String = t.chars().filter(char::is_ascii).collect();
        paired(&rich_els(t));
        assert_eq!(rich_els(t), rich_els(&tidy(t)));
        let typed: Vec<El> = t.chars().map(El::Ch).collect();
        assert_eq!(rich_text(&typed), text);
        assert_eq!(crate::stream::str_to_code(&format!("Cmt|{t}")), Some(Code::Comment(text.clone())));
        assert_eq!(crate::stream::str_to_code(&format!("Cmt|{text}|{t}")), Some(Code::Comment(if text.is_empty() { String::new() } else { tidy(t) })));
        for (what, d) in [
            ("md", crate::fmt_md::read(format!("q <!-- z{t} -->\n\nmore").as_bytes()).unwrap()),
            ("odt", crate::odt::read_fodt(xml(t).as_bytes()).unwrap()),
            ("docx", crate::docx::read_parts(&mut |n: &str| word(n, t)).unwrap()),
        ] {
            assert_eq!(comment(&d), Some(format!("z{text}")), "{what} {t:?}");
        }
        // pasted or typed into a comment
        let mut wp = fresh(false);
        begin(&mut wp);
        t.chars().for_each(|c| {
            wp.input(Input::Char(c));
        });
        f(&mut wp, F::Exit);
        assert_eq!(comment(&wp.ed_ref().doc).unwrap_or_default(), text);
        // one that got in all the same leaves no code open in the text
        let mut wp = fresh(false);
        wp.ed().insert_code(Code::Comment(format!("{t}z")));
        crate::comments::convert_to_text(&mut wp);
        paired(&wp.ed_ref().doc.els);
    }
    assert_eq!(rich_text(&[El::Code(Code::AttrOn(Attr::Bold)), El::Ch('a')]), "\u{FDD0}a\u{FDE0}");
}

/// Nothing shows the characters: print and PDF, plain text, Look, the
/// recovery copy, Compare.
#[test]
fn attribute_characters_of_a_comment_show_nowhere() {
    let own = |s: &str| s.chars().any(|c| crate::comments::attr_mark(c).is_some());
    let c = Code::Comment("\u{FDD0}bold\u{FDE0} note".into());
    let mut wp = fresh(false);
    typed(&mut wp, "ab");
    wp.ed().insert_code(c.clone());
    typed(&mut wp, "cd");
    let pages = crate::print::pages_of(&mut wp);
    let printed: String = pages.iter().flat_map(|p| p.runs.iter()).flat_map(|r| r.text.iter()).collect();
    assert_eq!(printed.replace(' ', ""), "abcd");
    let dir = std::env::temp_dir().join(format!("bsw51_r214cm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["c.docx", "c.wp5", "c.wpd", "c.odt", "c.rtf", "c.txt", "c.md", "c.html"] {
        let p = dir.join(name);
        crate::fileio::save(&p, &wp.ed_ref().doc).unwrap();
        let (text, _) = crate::filelist::more::look_load(&p);
        assert!(!own(&text) && text.contains("ab"), "{name}: {text:?}");
    }
    let bytes = std::fs::read(dir.join("c.md")).unwrap();
    assert!(!own(&String::from_utf8_lossy(&bytes)));
    // the recovery copy holds the attributes in the field of their own
    let s = crate::stream::write(&wp.ed_ref().doc);
    assert!(s.contains("Cmt|bold note|"), "{s}");
    assert!(crate::stream::read(&s).unwrap().els.contains(&El::Code(c.clone())));
    // Compare with the comment in plain letters
    let mut old = crate::doc::Document::from_text("abcd");
    old.els.insert(2, El::Code(Code::Comment("bold note".into())));
    crate::track::compare_into_current(&mut wp, &old);
    let d = &wp.ed_ref().doc;
    assert!(!own(&d.plain_text(0, d.len())) && d.els.contains(&El::Code(c)), "{:?}", d.els);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What saves or prints the document does nothing in a comment and in a
/// box's text (the keys on the real 5.1 in a box and on 6.2 in a comment,
/// FileSave on the real 6.2 in a comment).
#[test]
fn a_comment_is_not_saved_as_the_document() {
    let dir = std::env::temp_dir().join(format!("bsw51_r214cm_save_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    crate::mac6c::sandbox::set(&dir);
    let file = dir.join("d.wpd");
    let play = |wp: &mut Wp, src: &str| {
        crate::mac6_vm::run_source(wp, "T", src).unwrap();
        while crate::mac6_vm::step(wp) {}
    };
    for six in [false, true] {
        for what in ["comment", "Box", "Footnote"] {
            for act in ["FileSave(\"d.wpd\")", "FileSave(\"d.wpd\";4)", "Save", "FileSaveDlg", "PrintFullDoc", "key", "key62", "macro"] {
                let mut wp = fresh(six);
                wp.cwd = dir.clone();
                typed(&mut wp, "document");
                assert!(wp.do_save(&file));
                let before = std::fs::read(&file).unwrap();
                if what == "comment" { begin(&mut wp) } else { crate::subedit::open(&mut wp, what, vec![], false, |_, _| {}) }
                typed(&mut wp, "note");
                match act {
                    "key" => f(&mut wp, F::Save),
                    "key62" => f(&mut wp, F::Other(crate::keys::K62_SAVE)),
                    "macro" => {
                        let keys = [Input::Func(F::Save), Input::Char('!')];
                        crate::wpm::run_body(&mut wp, "T", keys.iter().filter_map(crate::wpm::input_word).collect());
                        while crate::wpm::is_running(&wp) {
                            crate::pump(&mut wp);
                        }
                    }
                    src => play(&mut wp, src),
                }
                assert_eq!(wp.screens.len(), 1, "{six} {what} {act}\n{}", screen(&wp).join("\n"));
                assert!(std::fs::read(&file).unwrap() == before, "{six} {what} {act}");
                f(&mut wp, F::Exit);
                assert!(crate::doc::Document::plain_text(&wp.ed_ref().doc, 0, usize::MAX).starts_with("document"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}
