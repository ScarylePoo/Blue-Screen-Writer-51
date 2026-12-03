//! "Work Like": where WordPerfect 5.1 and 6.2 do the same thing in two
//! ways, one preference per difference, and two presets that set them all.
//!
//! A feature that has such a difference adds a row to `TOGGLES` and asks
//! `compat::is62("id")`.  Setup, W shows the rows; "Everything like 5.1"
//! and "Everything like 6.2" set every row at once.

use crate::menus::{Edit, Form, Item};
use crate::ui::Screen;
use crate::settings::Settings;
use crate::ui::Wp;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

pub struct Toggle {
    pub id: &'static str,
    pub key: char,
    pub label: &'static str,
    /// what the 5.1 way and the 6.2 way are, as shown beside the row
    pub ways: [&'static str; 2],
}

pub const TOGGLES: &[Toggle] = &[
    Toggle { id: "interface", key: 'I', label: "~Interface", ways: ["5.1 menus", "6.2 dialog boxes"] },
    Toggle { id: "shortcuts", key: 'C', label: "~Ctrl-Letter Keys", ways: ["5.1 (few)", "6.2 (Ctrl-B, Ctrl-I...)"] },
    Toggle { id: "macros", key: 'M', label: "~Macros Recorded as", ways: ["5.1 keystrokes", "6.2 commands"] },
    Toggle { id: "merge", key: 'G', label: "Mer~ge Codes Written as", ways: ["5.1 {FIELD}1~", "6.2 FIELD(1)"] },
    Toggle { id: "formula", key: 'F', label: "~Formula Order", ways: ["5.1 left to right", "6.2 * / before + -"] },
    Toggle { id: "digits", key: 'D', label: "Formula Results ~Displayed as", ways: ["5.1 two decimals (5.00)", "6.2 as they are (5)"] },
    Toggle { id: "rightclick", key: 'R', label: "~Right Mouse Button", ways: ["5.1 menu bar", "6.2 QuickMenu"] },
    Toggle { id: "codes", key: 'A', label: "~Auto Code Placement", ways: ["5.1 codes at the cursor", "6.2 paragraph or page start"] },
    Toggle { id: "newdoc", key: 'N', label: "~New Documents Start with", ways: ["5.1 Full justification", "6.2 Left"] },
];

thread_local! {
    static ON: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

/// Is this difference set to the 6.2 way?  (An unknown id is the 5.1 way.)
pub fn is62(id: &str) -> bool {
    ON.with(|o| o.borrow().contains(id))
}

/// For tests and for `Settings::apply`.
pub fn load(s: &Settings) {
    ON.with(|o| *o.borrow_mut() = TOGGLES.iter().filter(|t| get(s, t.id)).map(|t| t.id.to_string()).collect());
}

pub fn get(s: &Settings, id: &str) -> bool {
    match id {
        "interface" => s.interface == "62",
        "formula" => s.formula_order == "62",
        _ => s.like62.contains(id),
    }
}

pub fn set(s: &mut Settings, id: &str, on: bool) {
    let v = if on { "62" } else { "51" };
    match id {
        "interface" => s.interface = v.into(),
        "formula" => s.formula_order = v.into(),
        _ if on => {
            s.like62.insert(id.to_string());
        }
        _ => {
            s.like62.remove(id);
        }
    }
}

pub fn set_all(s: &mut Settings, on: bool) {
    for t in TOGGLES {
        set(s, t.id, on);
    }
}

/// "5.1", "6.2" or "Custom".
pub fn summary(s: &Settings) -> &'static str {
    let n = TOGGLES.iter().filter(|t| get(s, t.id)).count();
    if n == 0 {
        "WordPerfect 5.1"
    } else if n == TOGGLES.len() {
        "WordPerfect 6.2"
    } else {
        "Custom"
    }
}

/// The justification a new document starts with: Full as 5.1, Left as 6.2.
pub fn new_doc_justify(s: &Settings) -> crate::doc::Justify {
    if get(s, "newdoc") { crate::doc::Justify::Left } else { crate::doc::Justify::Full }
}

pub fn screen() -> Box<dyn Screen> {
    let preset = |key, label, on: bool| Item {
        key,
        labels: vec![label],
        value: Rc::new(move |wp: &Wp| vec![if summary(&wp.settings) == ["WordPerfect 5.1", "WordPerfect 6.2"][on as usize] { "(as now)".into() } else { String::new() }]),
        edit: Edit::YesNo(Rc::new(move |wp, yes| {
            if yes {
                crate::setup::change(wp, |s| set_all(s, on));
            }
        })),
    };
    let mut items = vec![preset('1', "Everything like WordPerfect ~5.1", false), preset('2', "Everything like WordPerfect ~6.2", true)];
    for t in TOGGLES {
        items.push(Item {
            key: t.key,
            labels: vec![t.label],
            value: Rc::new(move |wp: &Wp| vec![t.ways[get(&wp.settings, t.id) as usize].into()]),
            edit: Edit::Choice(t.ways.to_vec(), Rc::new(move |wp, k| crate::setup::change(wp, |s| set(s, t.id, k == 1)))),
        });
    }
    Form::new("Setup: Work Like", items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_presets_set_every_difference_and_one_change_makes_it_custom() {
        let mut s = Settings::default();
        assert_eq!(summary(&s), "WordPerfect 5.1");
        set_all(&mut s, true);
        assert_eq!(summary(&s), "WordPerfect 6.2");
        assert!(s.interface == "62" && s.formula_order == "62" && TOGGLES.iter().all(|t| get(&s, t.id)));
        set(&mut s, "macros", false);
        assert_eq!(summary(&s), "Custom");
        load(&s);
        assert!(is62("merge") && !is62("macros") && !is62("no such thing"));
        set_all(&mut s, false);
        assert_eq!(summary(&s), "WordPerfect 5.1");
        load(&s);
        assert!(!is62("merge"));
    }

    #[test]
    fn the_rows_have_keys_of_their_own() {
        let mut keys: Vec<char> = TOGGLES.iter().map(|t| t.key).chain(['1', '2']).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), TOGGLES.len() + 2);
    }

    #[test]
    fn the_choices_survive_the_settings_file() {
        let mut s = Settings::default();
        set(&mut s, "macros", true);
        let t = Settings::parse(&s.text());
        assert!(get(&t, "macros") && !get(&t, "merge"));
    }

    /// What the program does with the row at 5.1 and at 6.2, as a text.
    fn probe(id: &str, on: bool) -> String {
        use crate::doc::{Code, El, Justify};
        use crate::keys::{Func, Input};
        use crate::mac6_tests::{keys, press};
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut w = Wp::new(80, 25);
        let mut s = Settings::default();
        set(&mut s, id, on);
        s.apply(&mut w);
        load(&s);
        let out = match id {
            "interface" => crate::dlg::on().to_string(),
            "shortcuts" => {
                press(&mut w, Input::Func(Func::CtrlLetter('B')));
                keys(&mut w, "x");
                format!("{:?}", w.ed_ref().doc.els)
            }
            "macros" => {
                w.macro_dirs = vec![std::env::temp_dir().join(format!("bsw51-compat-{}", std::process::id()))];
                std::fs::create_dir_all(&w.macro_dirs[0]).unwrap();
                press(&mut w, Input::Func(Func::MacroDefine));
                keys(&mut w, "zqcompat\nd\n");
                let r = crate::mac6_ui::recording(&w).to_string();
                press(&mut w, Input::Func(Func::MacroDefine));
                let _ = std::fs::remove_dir_all(&w.macro_dirs[0]);
                r
            }
            "merge" => crate::merge::screen_text(&Code::Merge("FIELD".into())),
            "formula" => format!("{:?}", crate::formula::parse("1+2*2")),
            "digits" => {
                let mut els = vec![El::Code(Code::TblDef { cols: vec![3000] }), El::Code(Code::Row), El::Code(Code::Cell), El::Code(Code::Formula("2+3".into())), El::Code(Code::TblOff)];
                crate::math::calc_all(&mut els);
                els.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect()
            }
            "rightclick" => {
                let row = w.doc_top() + 1;
                crate::quickmenu::right_click(&mut w, 5, row).to_string()
            }
            "codes" => {
                keys(&mut w, "abc def");
                w.ed().insert_code(Code::Just(Justify::Center));
                w.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Just(_)))).unwrap().to_string()
            }
            "newdoc" => format!("{:?} {:?}", w.ed_ref().doc.init.justify, w.fresh_editor().doc.init.justify),
            other => panic!("the row {other} has no probe: add one that shows what it changes"),
        };
        Settings::default().apply(&mut w);
        out
    }

    /// Every row of Work Like changes what the program does.
    #[test]
    fn every_row_has_an_effect() {
        for t in TOGGLES {
            let (a, b) = (probe(t.id, false), probe(t.id, true));
            assert_ne!(a, b, "{}", t.id);
            // … and going back to 5.1 gives the 5.1 way again
            assert_eq!(probe(t.id, false), a, "{}", t.id);
        }
    }

    #[test]
    fn new_documents_start_full_as_5_1_or_left_as_6_2() {
        use crate::doc::Justify;
        assert_eq!(probe("newdoc", false), "Full Full");
        assert_eq!(probe("newdoc", true), "Left Left");
        // a document with text keeps what it has when the row is changed
        let mut w = Wp::new(80, 25);
        w.input(crate::keys::Input::Char('x'));
        let mut s = Settings::default();
        set(&mut s, "newdoc", true);
        s.apply(&mut w);
        assert_eq!((w.ed_ref().doc.init.justify, w.fresh_editor().doc.init.justify), (Justify::Full, Justify::Left));
        Settings::default().apply(&mut w);
    }


    /// 2+3 in a table cell: 5.00 as 5.1 shows it, 5 as the real 6.2 does.
    #[test]
    fn formula_results_have_two_decimals_as_5_1_or_none_as_6_2() {
        assert_eq!((probe("digits", false).as_str(), probe("digits", true).as_str()), ("5.00", "5"));
    }

}
