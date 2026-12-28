//! Round 2.0.13 (M): what else is bold in the 5.1 menus (issue 55, measured
//! on the real 5.1): the title and the headings of a menu, the values of its
//! choices, the name in front of a line of choices and the answer at its end,
//! a question with the letters that answer it, a prompt with what is typed;
//! Menu Letter Display counts for every letter and for no number.  The
//! letters of Screen Size, and its Keep proportions on macOS (issue 54).

use crate::grid::{F_UNDER, Grid};
use crate::keys::{Func as F, Input};
use crate::r212h1_tests::{Path, bold, choices, draw, rows};
use crate::screens::{MenuLine, Prompt, YesNo};
use crate::ui::Wp;
use crate::winsize::{Geo, Shape, width_leads};

/// A settings folder and a working folder of this test's own.
struct Own(std::path::PathBuf);

impl Own {
    fn new(name: &str) -> Own {
        let d = std::env::temp_dir().join(format!("bsw51_m13_{name}_{}", std::process::id()));
        let _ = std::fs::create_dir_all(d.join("work"));
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("config")));
        Own(d)
    }
    fn wp(&self, colors: &str, six: bool) -> Wp {
        let _ = std::fs::remove_dir_all(self.0.join("config"));
        crate::dlg::set(six);
        crate::dlg::set_extras(true);
        crate::extras::quick_set(None);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if six { "62" } else { "51" }.into();
        wp.settings.colors = colors.into();
        wp.settings.menu_letters = "bold".into();
        wp.apply_doc_theme();
        wp.cwd = self.0.join("work");
        wp
    }
    fn at(&self, colors: &str, path: &[Input]) -> Wp {
        let mut wp = self.wp(colors, false);
        for i in path {
            wp.input(i.clone());
        }
        wp
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = None);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn path(f: F, keys: &str) -> Path {
    let mut p = vec![Input::Func(f)];
    p.extend(keys.chars().map(|c| if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) }));
    p
}

/// Row `r`, its bold parts between `{` and `}`.
fn marked(wp: &Wp, g: &Grid, r: usize) -> String {
    let mut s = String::new();
    let mut on = false;
    for (c, ch) in rows(g)[r].chars().enumerate() {
        if ch != ' ' && bold(wp, g, c, r) != on {
            on = !on;
            s.push(if on { '{' } else { '}' });
        }
        s.push(ch);
    }
    let end = if on { "}" } else { "" };
    format!("{}{end}", s.trim_end()).replace(" }", "} ")
}

fn row_with(wp: &Wp, what: &str) -> String {
    let g = draw(wp);
    let all = rows(&g);
    let r = all.iter().position(|l| l.contains(what)).unwrap_or_else(|| panic!("no {what}:\n{}", all.join("\n")));
    marked(wp, &g, r)
}

fn last(wp: &Wp) -> String {
    marked(wp, &draw(wp), 24)
}

/// Lines as the real 5.1 shows them.
#[test]
fn titles_values_and_answers_are_bold_as_in_5_1() {
    let own = Own::new("lines");
    let wanted: &[(F, &str, &[&str])] = &[
        (F::Format, "", &["{Format}", "{1} - {L}ine", "{Selection: 0}"]),
        (F::Format, "1", &["{Format: Line}", "{1} - H{y}phenation                   {No}", "{Selection: 0}"]),
        (F::Format, "13", &["{1 L}eft; {2 C}enter; {3 R}ight; {4 F}ull; {5} Full, {A}ll Lines: {0}"]),
        (F::Print, "", &["{Print}", "{Options}", "{N} - {N}umber of Copies               {1}", "{Selection: 0}"]),
        (F::Setup, "241", &["{Setup: Menu Options}", "{1} - {M}enu Letter Display"]),
        (F::Font, "", &["{1 S}ize; {2 A}ppearance; {3 N}ormal; {4} Base {F}ont; {5} Print {C}olor"]),
        (F::Footnote, "", &["{1 F}ootnote; {2 E}ndnote; {3} Endnote {P}lacement: {0}"]),
        (F::Footnote, "1", &["{1 C}reate; {2 E}dit; {3 N}ew Number; {4 O}ptions: {0}"]),
        (F::Footnote, "14", &["{Footnote Options}"]),
        (F::MarkText, "5", &["{Mark Text: Define}", "{Selection: 0}"]),
        (F::MarkText, "51", &["{Table of Contents Definition}", "{1} - {N}umber of Levels               {1}", "{Selection: 0}"]),
        (F::ColumnsTable, "13", &["{Text Column Definition}", "{Selection: 0}"]),
        (F::Graphics, "14", &["{Options: Figure}", "{Selection: 0}"]),
        (F::Graphics, "51", &["{Graphics: Horizontal Line}", "{Selection: 0}"]),
        (F::Style, "", &["{Styles", "{Name         Type     Description}"]),
        (F::Print, "4", &["{Print: Control Printer}", "{Current Job}", "{Job List}"]),
        (F::Spell, "", &["{Check: 1 W}ord; {2 P}age; {3 D}ocument; {4 N}ew Sup. Dictionary; {5 L}ook Up; {6 C}ount: {0}"]),
        (F::Retrieve, "", &["{Document to be retrieved:"]),
        (F::Cancel, "", &[]),
    ];
    let mut out = Vec::new();
    for (f, keys, want) in wanted {
        for colors in ["wp", "mono"] {
            let wp = own.at(colors, &path(*f, keys));
            let g = draw(&wp);
            let all: Vec<String> = (0..25).map(|r| marked(&wp, &g, r)).collect();
            for w in *want {
                // (the column of the values is this program's own)
                let tight = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
                if !all.iter().any(|l| tight(l).contains(&tight(w))) {
                    out.push(format!("{colors} {f:?} {keys:?}: no {w}\n{}", all.join("\n")));
                }
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n\n"));
}

/// Questions and prompts: the letters that answer bold, not the words.
#[test]
fn questions_and_prompts_as_in_5_1() {
    let own = Own::new("ask");
    for colors in ["wp", "mono"] {
        let mut wp = own.wp(colors, false);
        wp.push(YesNo::new("Save document?", true, |_, _| None).note("(Text was not modified)"));
        assert_eq!(last(&wp).split_whitespace().collect::<Vec<_>>().join(" "), "{Save document? Y}es ({N}o) (Text was not modified)");
        let mut wp = own.wp(colors, false);
        wp.push(YesNo::new("Delete Block?", false, |_, _| None));
        assert_eq!(last(&wp), "{Delete Block? N}o ({Y}es)");
        let mut wp = own.wp(colors, false);
        wp.push(Prompt::new("Document to be saved:", "A.WP", |_, _| None));
        assert_eq!(last(&wp), "{Document to be saved: A.WP}");
        // a text to search for: only its codes
        crate::dlg::set_extras(false);
        let mut wp = own.wp(colors, false);
        crate::dlg::set_extras(false);
        wp.push(Prompt::new("-> Srch:", "ab[HRt]c", |_, _| None).with_codes());
        assert_eq!(last(&wp), "{-> Srch:} ab{[HRt]}c");
        crate::dlg::set_extras(true);
        let mut wp = own.wp(colors, false);
        wp.push(MenuLine::new(&["~Rows", "~Columns"], |_, _| None).prefix("Insert: ").default_choice("1"));
        assert_eq!(last(&wp), "{Insert: 1 R}ows; {2 C}olumns: {1}");
    }
}

thread_local! {
    /// Titles, answers and values looked at by the audit.
    pub(crate) static SEEN: std::cell::Cell<[usize; 3]> = const { std::cell::Cell::new([0; 3]) };
}

/// What is wrong with the titles, values and answers on the screen (for
/// the audit of `r212h1_tests` over all the 5.1 menus).
pub(crate) fn faults(wp: &Wp, g: &Grid, what: &str, out: &mut Vec<String>) {
    let mut seen = SEEN.get();
    let all = rows(g);
    let full = !all[0].trim().is_empty() && all[1].trim().is_empty() && !all[0].contains("Directory ");
    let plain = |r: usize, from: usize, to: usize| (from..to).filter(|&c| all[r].chars().nth(c) != Some(' ')).any(|c| !bold(wp, g, c, r));
    if full {
        seen[0] += 1;
        let v: Vec<char> = all[0].chars().collect();
        let end = (0..v.len()).find(|&c| v[c..].iter().take(3).all(|x| *x == ' ') && c > 2).unwrap_or(v.len());
        if plain(0, 0, end) {
            out.push(format!("{what}: the title {}", marked(wp, g, 0)));
        }
    }
    // the bottom line: `: 0`, and what stands in front of the first choice
    let b: Vec<char> = all[24].trim_end().chars().collect();
    if let [.., ':', ' ', c] = b[..] {
        if c.is_ascii_digit() {
            seen[1] += 1;
            if plain(24, b.len() - 1, b.len()) {
                out.push(format!("{what}: the answer of {}", marked(wp, g, 24)));
            }
        }
    }
    let list = choices(g);
    if let Some(first) = list.iter().find(|c| c.0 == 24) {
        // (`Footnote: 1 Create`; a remark like `* Predefined;` is none)
        if all[24].chars().take(first.1).collect::<String>().ends_with(": ") && plain(24, 0, first.1) {
            out.push(format!("{what}: the name of {}", marked(wp, g, 24)));
        }
    }
    // the values: a list of sizes or colours has none, the styles of
    // numbers show codes and text
    let none = ["Format: Paper Size", "Print Color", "Paragraph Number Definition", "Outline Style", "Setup: Color"].iter().any(|t| all[0].starts_with(t));
    for (k, c) in list.iter().enumerate().filter(|c| full && !none && c.1.0 < 23) {
        let end = list.get(k + 1).filter(|n| n.0 == c.0).map_or(80, |n| n.1);
        if all[c.0].chars().skip(c.4 + 1).take(end - c.4 - 1).all(|x| x == ' ') || all[c.0].contains("Style") || !all[c.0].contains(" - ") {
            continue;
        }
        seen[2] += 1;
        // (the last word: `Left`, `Width` in front of a measure are plain)
        let v: Vec<char> = all[c.0].chars().take(end).collect();
        let to = v.iter().rposition(|x| *x != ' ').map_or(0, |k| k + 1);
        let from = v[..to].iter().rposition(|x| *x == ' ').map_or(0, |k| k + 1);
        if plain(c.0, from, to) {
            out.push(format!("{what}: the value of {}", marked(wp, g, c.0)));
        }
    }
    SEEN.set(seen);
}

/// Menu Letter Display: the letters of every menu take it, the numbers stay
/// bold (measured with another attribute chosen in the real 5.1).
#[test]
fn menu_letter_display_counts_in_every_menu() {
    let own = Own::new("letter");
    let places = [(F::Format, ""), (F::Format, "1"), (F::Format, "13"), (F::Print, ""), (F::Font, ""), (F::MarkText, "5"), (F::Graphics, "14"), (F::Spell, ""), (F::Setup, "2"), (F::List, "\n"), (F::Style, "")];
    for colors in ["wp", "mono"] {
        for kind in ["underline", "reverse", "none", "bold"] {
            for (f, keys) in places.iter() {
                let p = path(*f, keys);
                let list = choices(&draw(&own.at(colors, &p)));
                let mut wp = own.wp(colors, false);
                wp.settings.menu_letters = kind.into();
                for i in &p {
                    wp.input(i.clone());
                }
                // (a mark is where the letter is bold with the usual setting)
                let usual = { let w = own.at(colors, &p); (draw(&w), w) };
                let g = draw(&wp);
                assert!(!list.is_empty());
                for (r, k, name, a, b) in list {
                    assert!(bold(&wp, &g, k, r), "{colors} {kind} {f:?} {keys:?}: the key {name}");
                    let Some(c) = (a..=b).find(|&c| bold(&usual.1, &usual.0, c, r) && g.get(c, r).unwrap().ch != ' ') else { continue };
                    let cell = g.get(c, r).unwrap();
                    // (the key beside it: the ground of the screen)
                    let key = g.get(k, r).unwrap();
                    let good = match kind {
                        "underline" => cell.flags & F_UNDER != 0 && !bold(&wp, &g, c, r),
                        "reverse" => cell.fg == key.bg && cell.bg != key.bg,
                        "none" => cell.bg == key.bg && cell.flags & F_UNDER == 0 && !bold(&wp, &g, c, r),
                        _ => bold(&wp, &g, c, r),
                    };
                    assert!(good, "{colors} {kind} {f:?} {keys:?}: the letter of {name}: {cell:?}");
                }
            }
        }
    }
    // a question: Y and N as the letters of a menu
    let mut wp = own.wp("wp", false);
    wp.settings.menu_letters = "none".into();
    wp.push(YesNo::new("Delete Block?", false, |_, _| None));
    assert_eq!(last(&wp), "{Delete Block?} No (Yes)");
}

/// Screen Size: every choice has a letter of its own, and it works, in
/// both interfaces.
#[test]
fn every_choice_of_screen_size_has_its_letter() {
    let own = Own::new("size");
    assert!(row_with(&own.at("wp", &path(F::Setup, "25")), "Keep proportions").contains("{7 K}eep"));
    for six in [false, true] {
        for (n, l) in ["1a", "2w", "3c", "4l", "5s", "6t", "7k"].iter().map(|s| (s.chars().next().unwrap(), s.chars().nth(1).unwrap())) {
            let press = |k: char| {
                let mut wp = own.wp("wp", six);
                for i in path(F::Setup, if six { "24" } else { "25" }) {
                    wp.input(i);
                }
                let before = rows(&draw(&wp)).join("\n");
                assert!(before.contains("Keep proportions"), "{before}");
                wp.input(Input::Char(k));
                crate::winsize::take_ask();
                (rows(&draw(&wp)).join("\n"), wp.settings.text(), wp.message.clone(), before)
            };
            let (x, y) = (press(n), press(l));
            assert_eq!(x, y, "{six} {n} {l}");
            assert!(x.0 != x.3, "{six} {n}");
        }
    }
}

// ------------------------------------------------ Keep proportions, macOS

/// The side the mouse moves leads, whether the other one comes as it was
/// at the start or as the window is now.
#[test]
fn the_side_the_mouse_moves_leads() {
    let (start, now) = ((1000.0, 600.0), (1200.0, 720.0));
    for other in [600.0, 720.0] {
        assert!(width_leads(start, now, (1210.0, other)));
        assert!(width_leads(start, now, (1150.0, other)));
    }
    for other in [1000.0, 1200.0] {
        assert!(!width_leads(start, now, (other, 730.0)));
        assert!(!width_leads(start, now, (other, 650.0)));
    }
    // a corner: the larger change
    assert!(width_leads(start, now, (1300.0, 650.0)));
    assert!(!width_leads(start, now, (1050.0, 900.0)));
}

/// A drag step by step: the window has the shape at every step, within the
/// smallest and the largest size.
#[test]
fn a_dragged_window_keeps_its_shape() {
    let geo = Geo { aspect: 0.5, margin: 0, fixed: None, zoom: 0, page_rows: None, wide: 0 };
    let shape = Shape { geo, cols: 80, rows: 25 };
    let ratio = 80.0 * 0.5 / 25.0;
    let start = (1600u32, 1000u32);
    let (min, max) = ((800, 500), (2400, 1400));
    let f = |v: (u32, u32)| (v.0 as f64, v.1 as f64);
    // AppKit may give the other side from the start or from now
    for from_now in [false, true] {
        for by_width in [true, false] {
            let mut now = start;
            for d in (-1200i32..=1200).step_by(40).chain((-1200..=1200).rev().step_by(40)) {
                let other = if from_now { now } else { start };
                let to = if by_width { ((start.0 as i32 + d) as u32, other.1) } else { (other.0, (start.1 as i32 + d).max(1) as u32) };
                now = shape.dragged(width_leads(f(start), f(now), f(to)), to, min, max);
                assert!((now.0 as f64 / now.1 as f64 - ratio).abs() < 0.02, "{to:?} {now:?}");
                assert!(now.0 + 8 >= min.0 && now.1 + 8 >= min.1 && now.0 <= max.0 && now.1 <= max.1, "{now:?}");
                let lead = if by_width { (to.0, now.0, min.0, 2240) } else { (to.1, now.1, min.1, max.1) };
                if lead.0 > lead.2 && lead.0 < lead.3 {
                    assert!(lead.0.abs_diff(lead.1) <= 8, "{from_now} {by_width}: the mouse {to:?}, the window {now:?}");
                }
            }
        }
    }
}
