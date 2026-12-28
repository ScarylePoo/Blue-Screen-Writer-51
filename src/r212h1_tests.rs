//! Round 2.0.12 (H1): the number and the letter of every choice of the 5.1
//! menus are bold (issues 48, 54, 55), measured on the real 5.1: the
//! number always, the letter where the choice has one; the letters in the
//! frames of the 6.2 boxes (issue 45).

use crate::grid::{pal, Grid, F_BOLD};
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn fresh(colors: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    crate::dlg::set(false);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp.settings.colors = colors.into();
    wp.settings.menu_letters = "bold".into();
    wp.apply_doc_theme();
    wp.cwd = std::env::temp_dir();
    wp
}

pub(super) fn draw(wp: &Wp) -> Grid {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g
}

pub(super) fn rows(g: &Grid) -> Vec<String> {
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| if c.ch == '\0' { ' ' } else { c.ch }).collect()).collect()
}

/// Is the character bold: in the bold colour, not the one of the text?
pub(super) fn bold(wp: &Wp, g: &Grid, c: usize, r: usize) -> bool {
    let cell = g.get(c, r).unwrap();
    assert_ne!(wp.theme.bold.fg, wp.theme.normal.fg);
    cell.fg == wp.theme.bold.fg
}

/// The choices a screen shows: row, column of the key, the key, first and
/// last column of the label.
pub(super) fn choices(g: &Grid) -> Vec<(usize, usize, char, usize, usize)> {
    let mut out = Vec::new();
    let n = g.rows;
    for (r, line) in rows(g).iter().enumerate() {
        let v: Vec<char> = line.chars().collect();
        let key = |k: usize| v[k].is_ascii_digit() || v[k].is_ascii_uppercase();
        // `1 - Label` of a full-screen menu
        for k in 0..v.len().saturating_sub(5) {
            if key(k) && (k == 0 || v[k - 1] == ' ') && (k < 2 || v[k - 2] == ' ') && v[k + 1..k + 4] == [' ', '-', ' '] && v[k + 4] != ' ' {
                // (the label ends before two blanks, or before one and a
                // value: bold to the end, as the key is)
                let (hi, st) = (g.get(k, r).unwrap().fg, g.get(k + 2, r).unwrap().fg);
                let value = |e: usize| hi != st && (e + 1..v.len()).take_while(|&c| v[c] != ' ' || v.get(c + 1).is_some_and(|n| *n != ' ')).all(|c| v[c] == ' ' || g.get(c, r).unwrap().fg == hi);
                let end = (k + 5..v.len()).find(|&e| v[e] == ' ' && (v.get(e + 1).is_none_or(|c| *c == ' ') || value(e))).unwrap_or(v.len());
                out.push((r, k, v[k], k + 4, end - 1));
            }
        }
        // `1 Label; 2 Label: 0` at the bottom
        // (not the status line with a message beside it, a remark in
        // brackets, the languages: codes of two letters)
        if r + 3 < n || !line.contains(';') || line.contains(" - ") || line.contains(" Doc 1 Pg ") || line.contains(" changes): ") || line.starts_with("Language: 1 ") {
            continue;
        }
        let mut from = 0;
        while from < v.len() {
            let end = (from..v.len()).find(|&e| v[e] == ';').unwrap_or(v.len());
            let part = &v[from..end];
            // (the key: the last single letter or digit with a word behind it)
            let at = (0..part.len()).find(|&k| (part[k].is_ascii_digit() || part[k].is_ascii_uppercase()) && (k == 0 || part[k - 1] == ' ') && part.get(k + 1) == Some(&' ') && part.get(k + 2).is_some_and(|c| *c != ' '));
            if let Some(k) = at.filter(|&k| !part[k + 2..].starts_with(&['E', 'd', 'i', 't', ' ', 'L', 'i', 'n', 'e', ':'])) {
                let to = (k + 2..part.len()).find(|&e| part[e] == ':' || (part[e] == ' ' && part.get(e + 1).is_none_or(|c| *c == ' '))).unwrap_or(part.len());
                out.push((r, from + k, part[k], from + k + 2, from + to - 1));
            }
            from = end + 1;
        }
    }
    out
}

/// The choices of 5.1 that have no letter there either (measured, or a
/// text of 5.1): the thesaurus, the signs of Line Draw.
const NO_LETTER: [&str; 8] = ["Replace Word", "View Doc", "Look Up Word", "Clear Column", "History", "│", "║", "*"];

/// What is wrong with the choices on the screen of `wp`.
fn faults(wp: &Wp, what: &str, seen: &mut usize, out: &mut Vec<String>) {
    let g = draw(wp);
    let lines = rows(&g);
    for (r, k, key, a, b) in choices(&g) {
        *seen += 1;
        let label: String = lines[r].chars().skip(a).take(b + 1 - a).collect();
        if !bold(wp, &g, k, r) {
            out.push(format!("{what}: the number of `{key} {label}` is not bold"));
        }
        let letters = (a..=b).filter(|&c| bold(wp, &g, c, r)).count();
        // (a size or an angle, `80x25`, `90°`, needs none)
        let size = letters == 0 && label.chars().any(|c| c.is_ascii_digit());
        if letters != 1 && !size && !NO_LETTER.contains(&label.as_str()) {
            out.push(format!("{what}: `{key} {label}` has {letters} bold letters"));
        }
    }
    // (the title, the values, the name in front and the answer at the end)
    crate::r213m_tests::faults(wp, &g, what, out);
}

pub(super) type Path = Vec<Input>;

thread_local! {
    /// The menus the audit went to (`r212fd_tests` presses their letters).
    pub(super) static VISITED: std::cell::RefCell<Vec<Path>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn at(colors: &str, path: &Path) -> Wp {
    VISITED.with(|v| v.borrow_mut().push(path.clone()));
    let mut wp = fresh(colors);
    for i in path {
        wp.input(i.clone());
    }
    wp
}

/// The menus behind `path`: a menu line opened by its key (and one opened
/// from it) with every choice, a full-screen menu with the choices that
/// open a menu.
fn walk(colors: &str, path: &Path, lines_only: bool, seen: &mut usize, out: &mut Vec<String>) {
    let wp = at(colors, path);
    crate::dlg::take_answers();
    faults(&wp, &format!("{path:?}"), seen, out);
    let Some((_, items, subs)) = crate::dlg::take_answers().pop() else { return };
    let line = items.len() == subs.len() && rows(&draw(&wp))[0].trim().is_empty();
    crate::dlg::take_answers();
    if path.len() > 4 || (line && !lines_only) {
        return;
    }
    // (a full-screen menu: the lists of values its other choices show on
    // the bottom line; not those of Setup itself, which may ask Windows)
    if !line && *path != [Input::Func(F::Setup)] {
        for (_, keys) in items.iter().filter(|it| !subs.iter().any(|s| s.to_ascii_lowercase() == it.1[0])) {
            let mut p = path.clone();
            p.push(Input::Char(keys[0]));
            faults(&at(colors, &p), &format!("{p:?}"), seen, out);
        }
        crate::dlg::take_answers();
    }
    for k in subs {
        let mut p = path.clone();
        p.push(Input::Char(k));
        walk(colors, &p, line, seen, out);
    }
}

pub(super) fn audit(colors: &str) {
    let (mut seen, mut out) = (0, Vec::new());
    crate::r213m_tests::SEEN.set([0; 3]);
    for f in [F::Setup, F::Format, F::DateOutline, F::MergeCodes, F::MarkText, F::ColumnsTable, F::Style, F::Graphics, F::Shell, F::Move, F::TextInOut, F::Footnote, F::Font, F::MergeSort] {
        walk(colors, &vec![Input::Func(f)], true, &mut seen, &mut out);
    }
    // menus behind a prompt, and the screens that draw themselves
    let list = [
        (F::MarkText, "51"), (F::MarkText, "513"), (F::MarkText, "52\n"), (F::MarkText, "54\n"), (F::MarkText, "53\n"),
        (F::ColumnsTable, "13"), (F::ColumnsTable, "131"), (F::ColumnsTable, "21\n\n"),
        (F::Graphics, "11"), (F::Graphics, "111"), (F::Graphics, "112"), (F::Graphics, "114"), (F::Graphics, "115"), (F::Graphics, "116"), (F::Graphics, "117"), (F::Graphics, "118"), (F::Graphics, "14"), (F::Graphics, "141"), (F::Graphics, "144"), (F::Graphics, "147"), (F::Graphics, "51"), (F::Graphics, "511"), (F::Graphics, "52"),
        (F::TextInOut, "51"), (F::TextInOut, "513"), (F::DateOutline, "6"), (F::Style, "3"), (F::Style, "32"),
        (F::MergeSort, "2\n\n"), (F::MergeSort, "2\n\n5"), (F::MergeSort, "2\n\n6"), (F::MergeSort, "2\n\n7"),
        (F::Print, ""), (F::Print, "4"), (F::Print, "s"), (F::Print, "g"), (F::Print, "t"), (F::Print, "u"),
        (F::Font, "4"), (F::Font, "5"), (F::Spell, ""), (F::Spell, "7"), (F::Thesaurus, "house\n"), (F::Screen, ""), (F::Screen, "2"), (F::List, "\n"),
        (F::Format, "13"), (F::Format, "14"), (F::Format, "15y"), (F::Format, "22"), (F::Format, "26"), (F::Format, "264"), (F::Format, "27"), (F::Format, "272"), (F::Format, "2721"), (F::Format, "M"),
        (F::Setup, "21"), (F::Setup, "5"), (F::Setup, "57"), (F::Cancel, ""),
    ];
    for (f, keys) in list {
        let mut p = vec![Input::Func(f)];
        p.extend(keys.chars().map(|c| if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) }));
        let wp = at(colors, &p);
        faults(&wp, &format!("{f:?} {keys:?}"), &mut seen, &mut out);
    }
    out.sort();
    out.dedup();
    assert!(out.is_empty(), "{colors}, {seen} choices, {} faults:\n{}", out.len(), out.join("\n"));
    let more = crate::r213m_tests::SEEN.get();
    assert!(more.iter().all(|n| *n > 100), "titles, answers, values: {more:?}");
    assert!(seen > 500, "only {seen} choices seen");
}

#[test]
fn numbers_and_letters_of_the_5_1_menus_are_bold() {
    audit("wp");
}

#[test]
fn numbers_and_letters_are_bold_in_black_and_white() {
    audit("mono");
}

/// The letters a choice on the bottom line gets in 5.1.
#[test]
fn choices_get_letters() {
    use crate::menus::{choice_51, choice_letters};
    assert_eq!(choice_letters(&["Left", "Right", "Center", "Full"]), ["~Left", "~Right", "~Center", "~Full"]);
    assert_eq!(choice_letters(&["80x25", "80x43"]), ["80x25", "80x43"]);
    assert_eq!(choice_letters(&["5.1 menus", "6.2 dialog boxes"]), ["5.1 ~menus", "6.2 ~dialog boxes"]);
    assert_eq!(choice_letters(&["Smaller", "Small", "~Smallest"]), ["~Smaller", "S~mall", "Sm~allest"]);
    assert_eq!(choice_51(&["Smaller", "Small", "Smallest"], 'M'), Some(1));
    assert_eq!(choice_51(&["Full", "Left"], 'x'), None);
}

/// Table of Contents Definition: N, D and P as 1, 2 and 3 (issue 55).
#[test]
fn the_letters_of_the_contents_definition_work() {
    for (n, l) in [('1', 'n'), ('3', 'p')] {
        let shown = |k: char| {
            let wp = at("wp", &vec![Input::Func(F::MarkText), Input::Char('5'), Input::Char('1'), Input::Char(k)]);
            rows(&draw(&wp)).join("\n")
        };
        assert_eq!(shown(n), shown(l));
        assert_ne!(shown(n), shown('0'));
    }
}

/// Screen Setup, Columns/Tables, Notes, Mark (6.2): the letter in the title
/// of each group is marked as its number is; the letters of closed radio
/// buttons are not (measured).
#[test]
fn the_group_titles_of_6_2_have_their_letter() {
    let boxes: [(&[Input], &[(&str, usize)]); 4] = [
        (&[Input::Func(F::Screen), Input::Func(F::Setup)], &[("1. Screen Options", 0), ("2. Display Characters", 0), ("3. Display of Merge Codes", 11), ("4. Window Options", 0), ("5. Reveal Codes", 0), ("6. Zoom", 0)]),
        (&[Input::Func(F::ColumnsTable)], &[("2. Tables", 0), ("3. Math", 0), ("4. Floating Cell", 0), ("5. Spreadsheet", 0)]),
        (&[Input::Func(F::Footnote)], &[("1. Footnote", 0), ("2. Comment", 0), ("3. Endnote", 0)]),
        (&[Input::Func(F::MarkText)], &[("1. Mark Text", 5), ("2. Define", 0), ("3. Master Document", 0)]),
    ];
    for colors in ["wp", "mono"] {
        for (keys, titles) in boxes {
            let mut wp = fresh(colors);
            wp.settings.interface = "62".into();
            crate::dlg::set(true);
            for i in keys {
                wp.input(i.clone());
            }
            let g = draw(&wp);
            let mn = |c: usize, r: usize| {
                let x = g.get(c, r).unwrap();
                if colors == "mono" { x.fg == pal::WHITE && x.flags & F_BOLD != 0 } else { x.fg == crate::dlg::MN.fg }
            };
            let lines = rows(&g);
            for (t, n) in titles {
                let r = lines.iter().position(|l| l.contains(t)).unwrap_or_else(|| panic!("{t}:\n{}", lines.join("\n")));
                let c = lines[r].chars().collect::<Vec<_>>().windows(t.chars().count()).position(|w| w.iter().collect::<String>() == *t).unwrap();
                assert!(mn(c, r), "{colors} {t}: the number");
                for k in 3..t.chars().count() {
                    assert_eq!(mn(c + k, r), k == n + 3, "{colors} {t}: letter {k}");
                }
            }
            if let Some(r) = lines.iter().position(|l| l.contains("Show Codes as Icons")) {
                assert!((0..80).all(|c| !mn(c, r) || lines[r].chars().nth(c) == Some(' ')), "{colors}: {}", lines[r]);
            }
        }
    }
    crate::dlg::set(false);
}
