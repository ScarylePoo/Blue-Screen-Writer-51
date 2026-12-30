//! Round 2.0.12 (FE): the letters of the 5.1 menus are those of the real
//! 5.1, by menu and number of the choice (measured on the screens of the
//! real program, runs FEa* to FEt*).

use crate::keys::{Func as F, Input};
use crate::r212h1_tests::{bold, choices, draw, rows};
use crate::ui::Wp;

/// The keys of a menu (`<S-F8>` a function key, the rest typed; the text
/// before the first function key goes into the document) and its choices:
/// each number with its letter (`.` none).
const LETTERS: &[(&str, &str)] = &[
    ("<S-F8>", "1l2p3d4o"),
    ("<S-F8>1", "1y2z3j4h5n6s7m8t9w"),
    ("<S-F8>13", "1l2c3r4f"),
    ("<S-F8>14", "1a2f"),
    ("<S-F8>15y", "1c2n3p4s5r"),
    ("<S-F8>2", "1c2o3h4f5m6n7s8u"),
    ("<S-F8>22", "1o2e"),
    ("<S-F8>23", "1a2b"),
    ("<S-F8>231", "1d2p3o4v5e"),
    ("<S-F8>232", "1d2p3o4v5e"),
    ("<S-F8>24", "1a2b"),
    ("<S-F8>241", "1d2p3o4v5e"),
    ("<S-F8>26", "1n2s3i4p"),
    ("<S-F8>264", "9n"),
    ("<S-F8>27", "1s2a3c4d5eNn"),
    ("<S-F8>28", "1a2s3b4p5h6e7f8o"),
    ("<S-F8>3", "1d2c3f4r5s"),
    ("<S-F8>34", "1p2l3a"),
    ("<S-F8>35", "1n2s3t"),
    ("<S-F8>4", "1a2c3d4l5o6p7u8b"),
    ("<S-F8>41", "1u2d3i4l5r6p"),
    ("<S-F8>45", "1c2e"),
    ("<S-F8>46", "1k2p3w4j5b6l"),
    ("<S-F8>48", "1s2d3a4o5t6e"),
    ("<S-F8>2755", "1c2b3m"),
    ("<S-F8>2721", "1s2t3l4g5e6h7u8a9nOo"),
    ("<S-F8>2758y", "1s2n3c4d5m"),
    ("<S-F8>275", "1s2t4r5l8a"),
    ("<C-F8>", "1s2a3n4f5c"),
    ("<C-F8>1", "1p2b3f4s5l6v7e"),
    ("<C-F8>2", "1b2u3d4i5o6a7c8r9s"),
    ("<C-F8>4", "1sNn"),
    ("<C-F8>5", "1k2w3r4g5b6y7m8c9eAaNnOo"),
    ("<C-F7>", "1f2e3p"),
    ("<C-F7>1", "1c2e3n4o"),
    ("<C-F7>14", "1s2a3t4n5m6p7l8c9b"),
    ("<C-F7>145", "1n2l3c"),
    ("<C-F7>147", "1n2.3m"),
    ("<C-F7>2", "1c2e3n4o"),
    ("<C-F7>24", "1s2a3t4n5m"),
    ("<C-F7>245", "1n2l3c"),
    ("<S-F5>", "1t2c3f4o5p6d"),
    ("<S-F5>6", "1s2p3o4l5b6u7e8a9n"),
    ("<A-F5>", "1r2s3i4a5d6g"),
    ("<A-F5>1", "1r2t3b"),
    ("<A-F5>11", "1p2o3f4e5g"),
    ("<A-F5>13", "1p2o3f4e5g"),
    ("<A-F5>5", "1c2l3i4a5e"),
    ("<A-F5>51", "1n2d3p"),
    ("<A-F5>513", "1n2p3(4f5l"),
    ("<A-F5>521\n", "1n2p3(4f5l"),
    ("<A-F5>53\n", "1n2p3(4f5l"),
    ("<A-F5>541\n", "1d2u3b"),
    ("<A-F5>6", "1r2c3e4o5g"),
    ("<A-F7>", "1c2t3m"),
    ("<A-F7>1", "1o2f3d"),
    ("<A-F7>13", "1t2n3d4m"),
    ("<A-F7>131", "1n2p3b"),
    ("<A-F7>2", "1c2e"),
    ("<A-F7>3", "1o2f3d4c"),
    ("<A-F8>", "1o2f3c4e5d6s7r8u"),
    ("<A-F8>3", "1n2t3d4c5e"),
    ("<A-F8>32", "1p2o3t"),
    ("<A-F8>35", "1h2f3o"),
    ("<C-F5>", "1t2p3a4c5s"),
    ("<C-F5>1", "1s2r3e"),
    ("<C-F5>2", "1a2r"),
    ("<C-F5>4", "1c2e3t"),
    ("<C-F5>5", "1i2c3e4l"),
    ("<C-F5>51", "1f2r3t4p"),
    ("<C-F5>51\n3", "1a2e"),
    ("<C-F5>52", "1f2r3t4p"),
    ("<C-F4>", "1s2p3a4r"),
    ("<C-F4>1", "1m2c3d4a"),
    ("<C-F4>2", "1m2c3d4a"),
    ("<C-F4>3", "1m2c3d4a"),
    ("<C-F4>4", "1b2c3r"),
    ("<A-F9>", "1f2t3b4u5l6e"),
    ("<A-F9>1", "1c2e3n4o"),
    ("<A-F9>11", "1f2o3c4t5v6h7s8w9e"),
    ("<A-F9>114", "1p2a3c"),
    ("<A-F9>116", "1l2r3c4f"),
    ("<A-F9>117", "1w2h3b4a"),
    ("<A-F9>14", "1b2o3i4f5s6c7p8m9g"),
    ("<A-F9>141", "1n2s3d4a5o6t7e"),
    ("<A-F9>144", "1f2n3l4r"),
    ("<A-F9>145", "1f2n3l4r"),
    ("<A-F9>147", "1b2a"),
    ("<A-F9>1471", "1o2i"),
    ("<A-F9>2", "1c2e3n4o"),
    ("<A-F9>21", "1f2o3c4t5v6h7s8w9e"),
    ("<A-F9>24", "1b2o3i4f5s6c7p8m9g"),
    ("<A-F9>3", "1c2e3n4o"),
    ("<A-F9>31", "1f2o3c4t5v6h7s8w9e"),
    ("<A-F9>34", "1b2o3i4f5s6c7p8m9g"),
    ("<A-F9>4", "1c2e3n4o"),
    ("<A-F9>41", "1f2o3c4t5v6h7s8w9e"),
    ("<A-F9>44", "1b2o3i4f5s6c7p8m9g"),
    ("<A-F9>5", "1h2v3o4e"),
    ("<A-F9>51", "1h2v3l4w5g"),
    ("<A-F9>511", "1l2r3c4f5s"),
    ("<A-F9>512", "1b2s"),
    ("<A-F9>52", "1h2v3l4w5g"),
    ("<A-F9>521", "1l2r3b4s"),
    ("<A-F9>522", "1f2t3c4b5s"),
    ("<A-F9>6", "1c2e3n4o"),
    ("<A-F9>61", "1f2o3c4t5v6h7s8w9e"),
    ("<A-F9>64", "1b2o3i4f5s6c7p8m9g"),
    ("<A-F9>11435", "1t2c3b4a"),
    ("<A-F9>612", "3t4e"),
    ("<A-F9>212", "3t4e"),
    ("<C-F9>", "1m2s3c"),
    ("<S-F9>", "1f2e3i4p5n6m"),
    ("<S-F7>", "1f2p3d4c5m6v7iSsBbNnUuGgTt"),
    ("<S-F7>4", "1c2r3d4g5s"),
    ("<S-F7>g", "1n2d3m4h"),
    ("<S-F7>t", "1n2d3m4h"),
    ("<S-F7>u", "1w2p"),
    ("<S-F1>", "1m2d3e4i5k6l"),
    ("<S-F1>1", "1t3d5a6l"),
    ("<S-F1>12", "1.2.3.4."),
    ("<S-F1>2", "1c3t4m6e"),
    ("<S-F1>24", "1m4a7s8v"),
    ("<S-F1>3", "1b2e3c7p8u9a"),
    ("<S-F1>31", "1t2o"),
    ("<S-F1>32", "1e2y3s"),
    ("<S-F1>37", "1n2w3a"),
    ("<S-F1>38", "1d2s"),
    ("<S-F1>4", "2d5c6r"),
    ("<S-F1>5", "1s2d3r4c5y6o7e8mNn"),
    ("<A-F4><Left><Left><Left><C-F4>", "1b2c3r"),
    ("<A-F4><Left><Left><Left><C-F4>1", "1m2c3d4a"),
    ("<A-F4><Left><Left><Left><C-F4>2", "1m2c3d4a"),
    ("<A-F4><Left><Left><Left><C-F4>3", "1m2c3d4a"),
    ("<A-F4><Left><Left><Left><A-F5>", "1c2l3i4a"),
    ("<A-F4><Left><Left><Left><S-F3>", "1u2l"),
    ("<A-F4><Left><Left><Left><C-F8>", "1s2a"),
    ("<A-F4><Left><Left><Left><C-F8>1", "1p2b3f4s5l6v7e"),
    ("<A-F4><Left><Left><Left><A-F7>", "1c2t3m"),
    ("<A-F4><Left><Left><Left><A-F7>2", "1c2e"),
    ("<A-F4><Left><Left><Left><A-F7>21", "1t2p"),
    ("<A-F4><Left><Left><Left><A-F8>", "1o2f3c4e5d6s7r8u"),
    ("one\n<A-F7>21\n\n1", "1r2c"),
    // (Format measured again on 5.1, one capture per path, December 2026: its keys are
    // those of 5.1 here since 2.0.14, so the paths are too)
    ("one\n<A-F7>21\n\n2", "1c2l3r"),
    ("one\n<A-F7>21\n\n21", "1t2a3j4v5l"),
    ("one\n<A-F7>21\n\n211", "1n2t"),
    ("one\n<A-F7>21\n\n212", "1s2a3n4r"),
    ("one\n<A-F7>21\n\n2121", "1p2b3f4s5l6v7e"),
    ("one\n<A-F7>21\n\n2122", "1b2u3d4i5o6a7c8r9s"),
    ("one\n<A-F7>21\n\n213", "1l2c3r4f5d6s"),
    ("one\n<A-F7>21\n\n214", "1t2b3c"),
    ("one\n<A-F7>21\n\n215", "1o2f"),
    ("one\n<A-F7>21\n\n22", "1w2a3j4d"),
    ("one\n<A-F7>21\n\n222", "1s2a3n"),
    ("one\n<A-F7>21\n\n2221", "1p2b3f4s5l6v7e"),
    ("one\n<A-F7>21\n\n2222", "1b2u3d4i5o6a7c8r9s"),
    ("one\n<A-F7>21\n\n223", "1l2c3r4f5d"),
    ("one\n<A-F7>21\n\n23", "1f2t3x4a"),
    ("one\n<A-F7>21\n\n3", "1l2r3t4b5i6o7a8s"),
    ("one\n<A-F7>21\n\n31", "1n2s3d4a5o6t7e"),
    ("one\n<A-F7>21\n\n38", "1o2f"),
    ("one\n<A-F7>21\n\n381", "1s2f3l4h5m6o7j8p"),
    ("one\n<A-F7>21\n\n5", "1c2f3p4+5=6*"),
    ("one\n<A-F7>21\n\n6", "1s2d3p4g"),
    ("one\n<A-F7>21\n\n63", "1l2r3c4f5s"),
    ("one\n<A-F7>21\n\n<Ins>", "1r2c"),
    ("one\n<A-F7>21\n\n<Del>", "1r2c"),
    ("one\n<A-F7>21\n\n<C-F4>", "1b2r3c4e"),
    ("one\n<A-F7>21\n\n<C-F4>1", "1m2c3d"),
    ("<S-F1>6", "1b2k5s7d"),
    ("<C-F3>", "1w2l3r"),
    ("<C-F3>2", "1.2.3.4c5e6m"),
    ("<C-F2>", "1w2p3d4n5l6c"),
    ("<C-F1>", "1g"),
    ("<F5>\n", "1r2d3m4p5s6l7o8c9fNn"),
    ("<F5>\n3", "1r2d3m4p5s6l7o8c9fNn"),
    ("<S-F5>4", "1o2f3m4c5d"),
    ("<S-F5>46", "1l2c3e4d"),
    // (measured on 5.1, 2.0.14: Page asks for the pages to skip first)
    ("<A-F9>1142\n5", "1f2t3c4b5s"),
    ("<A-F9>1142\n6", "1m2c3s"),
    ("<A-F9>1142\n61", "1l2r3c4f"),
    ("<Left><C-End><Esc>", "1r2p"),
    ("house<A-F1>", "1.2.3.4."),
    ("<C-F7>143<S-F8>", "1l2p3o"),
    ("<C-F7>143<S-F8>1", "1y2z3/4j5l6m7t8w"),
    ("<C-F7>143<S-F8>2", "1c2o3h4f5m6n7s8u"),
    ("<C-F7>143<S-F8>3", "1a2b3c4d5l6o7p8u9r"),
    ("<C-F7>143<C-F8>", "1s2a3n"),
    ("one\n<A-F7>21\n\n<Right><F5>", "1s2f3l4h5m6o7j8p"),
];

fn keys(p: &str) -> Vec<Input> {
    let mut out = Vec::new();
    let mut it = p.chars();
    while let Some(c) = it.next() {
        out.push(match c {
            '\n' => Input::Func(F::Enter),
            '<' => Input::Func(match it.by_ref().take_while(|c| *c != '>').collect::<String>().as_str() {
                "S-F1" => F::Setup,
                "S-F2" => F::SearchBack,
                "S-F3" => F::Switch,
                "S-F5" => F::DateOutline,
                "S-F7" => F::Print,
                "S-F8" => F::Format,
                "S-F9" => F::MergeCodes,
                "C-F1" => F::Shell,
                "C-F2" => F::Spell,
                "C-F3" => F::Screen,
                "C-F4" => F::Move,
                "C-F5" => F::TextInOut,
                "C-F7" => F::Footnote,
                "C-F8" => F::Font,
                "C-F9" => F::MergeSort,
                "A-F1" => F::Thesaurus,
                "A-F2" => F::Replace,
                "A-F4" => F::Block,
                "A-F5" => F::MarkText,
                "A-F7" => F::ColumnsTable,
                "A-F8" => F::Style,
                "A-F9" => F::Graphics,
                "F2" => F::SearchFwd,
                "F5" => F::List,
                "C-End" => F::DelEol,
                "Esc" => F::Cancel,
                "Left" => F::Left,
                "Right" => F::Right,
                "Down" => F::Down,
                "Ins" => F::Typeover,
                "Del" => F::Del,
                k => panic!("{k}"),
            }),
            c => Input::Char(c),
        });
    }
    out
}

struct Own(std::path::PathBuf);

impl Own {
    fn new() -> Own {
        let d = std::env::temp_dir().join(format!("bsw51_fe_{}", std::process::id()));
        let _ = std::fs::create_dir_all(d.join("work"));
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("config")));
        Own(d)
    }
    fn at(&self, path: &str, six: bool) -> Wp {
        let _ = std::fs::remove_dir_all(self.0.join("config"));
        crate::dlg::set(six);
        crate::dlg::set_extras(true);
        crate::extras::quick_set(None);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if six { "62" } else { "51" }.into();
        wp.settings.colors = "wp".into();
        wp.settings.menu_letters = "bold".into();
        wp.apply_doc_theme();
        wp.cwd = self.0.join("work");
        for i in keys(if path.starts_with('<') { "one two three" } else { "" }).into_iter().chain(keys(path)) {
            wp.input(i);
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

/// The choices on the bottom lines: the bold key and the first bold letter
/// up to the next `;` (a second line may hold the last choice alone).
fn bottom(wp: &Wp, g: &crate::grid::Grid) -> Vec<(char, char)> {
    let lines = rows(g);
    let mut out = Vec::new();
    for r in g.rows - 3..g.rows {
        let v: Vec<char> = lines[r].chars().collect();
        if lines[r].contains(" - ") {
            continue;
        }
        for k in 0..v.len().saturating_sub(2) {
            // (`Selection: 0  (Retrieve to ...`: no choice)
            if v[k] == '0' && k > 1 && v[k - 2] == ':' {
                continue;
            }
            if (v[k].is_ascii_digit() || v[k].is_ascii_uppercase()) && (k == 0 || v[k - 1] == ' ') && v[k + 1] == ' ' && bold(wp, g, k, r) && v[k + 1..].iter().any(|c| *c != ' ') {
                let end = (k..v.len()).find(|&e| v[e] == ';').unwrap_or(v.len());
                let letter = (k + 1..end).find(|&c| v[c] != ' ' && bold(wp, g, c, r));
                out.push((v[k], letter.map_or('.', |c| v[c].to_ascii_lowercase())));
            }
        }
    }
    out
}

/// The choices of the menu on the screen: the bottom lines, else the screen.
fn letters(wp: &Wp) -> Vec<(char, char)> {
    let g = draw(wp);
    let line = bottom(wp, &g);
    if !line.is_empty() {
        return line;
    }
    let lines = rows(&g);
    let full = choices(&g).into_iter().map(|(r, _, key, a, b)| {
        let label: Vec<char> = lines[r].chars().collect();
        (key, (a..=b).find(|&c| label[c] != ' ' && bold(wp, &g, c, r)).map_or('.', |c| label[c].to_ascii_lowercase()))
    });
    full.collect()
}

#[test]
fn the_letters_of_the_menus_are_those_of_5_1() {
    let own = Own::new();
    let mut out = Vec::new();
    for (path, want) in LETTERS {
        let ours = letters(&own.at(path, false));
        for w in want.chars().collect::<Vec<_>>().chunks(2) {
            let here: Vec<char> = ours.iter().filter(|o| o.0 == w[0]).map(|o| o.1).collect();
            // (`.`: none in 5.1; a letter here is no fault)
            if here.is_empty() || (w[1] != '.' && here != [w[1]]) {
                out.push(format!("{path:?} {}: 5.1 has {}, here {here:?}", w[0], w[1]));
            }
        }
        // (no letter twice on one menu)
        for (k, o) in ours.iter().enumerate() {
            if o.1.is_alphabetic() && ours[..k].iter().any(|p| p.1 == o.1) {
                out.push(format!("{path:?}: {} twice", o.1));
            }
        }
    }
    assert!(out.is_empty(), "{} differ:\n{}", out.len(), out.join("\n"));
}

/// The choices of this program that gave their letter to one of 5.1 have
/// another one, and it works; the boxes of 6.2 keep their own letters.
#[test]
fn the_letters_that_gave_way_work_and_6_2_keeps_its_own() {
    let own = Own::new();
    let shown = |p: &str| rows(&draw(&own.at(p, false))).join("\n");
    // (the letter 5.1 has, the number; Typist, Comments, Account)
    for (menu, number, letter) in [
        ("<S-F8>35", '4', 'i'),
        ("<S-F8>35", '5', 'm'),
        ("<S-F8>35", '3', 't'),
        ("<S-F8>2", '6', 'n'),
        ("<S-F8>2", '4', 'f'),
        ("<S-F8>2", '8', 'u'),
        ("<S-F8>275", '5', 'l'),
        ("<S-F8>275", '8', 'a'),
        ("<C-F5>51\n", '3', 't'),
        ("<C-F8>", '4', 'f'),
        ("<S-F5>46", '1', 'l'),
        ("<S-F1>4", '5', 'c'),
        ("one\n<A-F7>21\n\n38", '3', 's'),
    ] {
        // (the screen, and the codes put into the document)
        let by = |c: char| {
            let wp = own.at(&format!("{menu}{c}"), false);
            format!("{}{:?}", rows(&draw(&wp)).join("\n"), wp.ed_ref().doc.els)
        };
        assert_eq!(by(number), by(letter), "{menu} {letter}");
        assert_ne!(by(number), by('0'), "{menu} {number}");
    }
    // (Table and Text of Type)
    assert!(shown("<C-F5>51\n3e").contains("- Type                           Text"));
    assert!(shown("<C-F5>51\n3e3a").contains("- Type                           Table"));
    let six = |p: &str| rows(&draw(&own.at(p, true))).join("\n");
    assert!(six("<A-F7>51\ny").contains("Type: 1 Table; 2 Text"));
    assert!(!six("<A-F7>51\nt").contains("Type: 1 Table; 2 Text"));
    assert!(six("<A-F7>51\nyx").contains("- Type                           Text"));
}

/// Extras hidden: the menus still end with the last choice of 5.1 (the
/// rules of `MenuLine::new` go by the labels).
#[test]
fn the_menus_still_end_as_5_1_with_the_extras_hidden() {
    let own = Own::new();
    for (table, last, gone) in [("21", "5 Lock: 0", "6 Number"), ("22", "4 # Digits: 0", "5 Number"), ("5", "6 *", "7 Functions"), ("38", "2 Off", "3 Fill")] {
        let mut wp = own.at("one\n<A-F7>21\n\n", false);
        assert!(rows(&draw(&wp)).join("\n").contains("1 Size"));
        crate::dlg::set_extras(false);
        for c in table.chars() {
            wp.input(Input::Char(c));
        }
        let s = rows(&draw(&wp)).join("\n");
        crate::dlg::set_extras(true);
        assert!(s.contains(last) && !s.contains(gone), "{s}");
    }
}
