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
    // (measured on both: layout.rs `Starts`)
    Toggle { id: "headers", key: 'H', label: "~Headers and Footers Start with", ways: ["5.1 margins and font where they stand", "6.2 the Initial Codes only"] },
];

/// The rows whose 5.1 way has no entry in a settings file written up to
/// 2.0.10 (it wrote only `like_<id>=62`).  Every row added later has an
/// entry for either way in every file written since it exists.
const ROWS_OF_2_0_10: &[&str] = &["interface", "shortcuts", "macros", "merge", "formula", "digits", "rightclick", "codes", "newdoc"];

/// A settings file just read that was written before a row existed (the
/// row has no entry in it; `seen`: the `like_` rows that have one): when
/// every row the file knows is the 6.2 way, "Everything like 6.2", the
/// rows added since are the 6.2 way too, so that the program goes on as
/// it did and Setup still says WordPerfect 6.2.  Otherwise they are the
/// 5.1 way, as a row without an entry always was.
pub fn rows_added(s: &mut Settings, seen: &[String]) {
    let added: Vec<&str> = TOGGLES.iter().map(|t| t.id).filter(|id| !ROWS_OF_2_0_10.contains(id) && !seen.iter().any(|x| x == id)).collect();
    if !added.is_empty() && TOGGLES.iter().filter(|t| !added.contains(&t.id)).all(|t| get(s, t.id)) {
        for id in added {
            set(s, id, true);
        }
    }
}

/// What stands in the settings file for the rows, while a session was
/// started "like 5.1" or "like 6.2": interface, formula order, the others.
type OnDisk = (String, String, BTreeSet<String>);

thread_local! {
    /// A session started with `--like 51|62` (or by a program named …62):
    /// the preset holds for this session only.  The settings file keeps
    /// what it had, so that two copies of the program, one for each way,
    /// can share one settings folder.
    static SESSION: RefCell<Option<(bool, OnDisk)>> = const { RefCell::new(None) };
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

/// Start this session like 5.1 (false) or like 6.2 (true), whatever the
/// settings file says; nothing of it is saved.
pub fn start_session(s: &mut Settings, like62: bool) {
    SESSION.with(|x| {
        let mut x = x.borrow_mut();
        let disk = x.take().map_or_else(|| (s.interface.clone(), s.formula_order.clone(), s.like62.clone()), |(_, d)| d);
        *x = Some((like62, disk));
    });
    set_all(s, like62);
}

/// Some(true) = this session was started like 6.2, Some(false) like 5.1.
pub fn session() -> Option<bool> {
    SESSION.with(|x| x.borrow().as_ref().map(|(on, _)| *on))
}

/// The rows as they go into the settings file.
pub fn for_file(s: &Settings) -> OnDisk {
    SESSION.with(|x| x.borrow().as_ref().map(|(_, d)| d.clone())).unwrap_or_else(|| (s.interface.clone(), s.formula_order.clone(), s.like62.clone()))
}

/// `--like 62`, `--like=51` among the start-up switches.
pub fn like_of_switch(value: &str) -> Option<bool> {
    match value.trim().trim_start_matches("--like=").trim_start_matches("--like") {
        "62" | "6.2" | "6" => Some(true),
        "51" | "5.1" | "5" => Some(false),
        _ => None,
    }
}

/// A copy of the program whose name ends in 62 ("bsw62.exe", "Blue Screen
/// Writer 62.app") starts like 6.2.  Any other name says nothing: the
/// program's own name ends in 51.
pub fn like_of_name(exe: &std::path::Path) -> Option<bool> {
    let ends62 = |p: &std::path::Path| p.file_stem().is_some_and(|n| n.to_string_lossy().trim_end().ends_with("62"));
    let app = exe.ancestors().skip(1).any(|d| d.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")) && ends62(d));
    (ends62(exe) || app).then_some(true)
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
    // started with --like: the rows hold for this session and are not saved
    match session() {
        Some(true) => Form::new("Setup: Work Like (this session was started like 6.2)", items),
        Some(false) => Form::new("Setup: Work Like (this session was started like 5.1)", items),
        None => Form::new("Setup: Work Like", items),
    }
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
    fn a_session_started_like_6_2_leaves_the_settings_file_alone() {
        let mut s = Settings::default();
        set(&mut s, "macros", true);
        let before = s.text();
        start_session(&mut s, true);
        assert_eq!((summary(&s), session()), ("WordPerfect 6.2", Some(true)));
        // saved from this session: the file keeps its own rows, other settings are saved
        s.rows = 43;
        let t = Settings::parse(&s.text());
        assert!(t.interface == "51" && t.formula_order == "51" && get(&t, "macros") && !get(&t, "merge") && t.rows == 43);
        // a row changed by hand in such a session is not saved either
        set(&mut s, "merge", false);
        assert_eq!(Settings::parse(&s.text()).like62, Settings::parse(&before).like62);
        // a second switch (the name said 6.2, the switch says 5.1) keeps the file's rows
        start_session(&mut s, false);
        assert_eq!((summary(&s), session()), ("WordPerfect 5.1", Some(false)));
        assert!(get(&Settings::parse(&s.text()), "macros"));
        SESSION.with(|x| *x.borrow_mut() = None);
    }

    #[test]
    fn the_switch_and_the_name_of_the_program() {
        use std::path::Path;
        assert_eq!((like_of_switch("62"), like_of_switch("--like=6.2"), like_of_switch("51"), like_of_switch("--like=5.1"), like_of_switch("7")), (Some(true), Some(true), Some(false), Some(false), None));
        assert_eq!(like_of_name(Path::new("C:/Programs/bsw62.exe")), Some(true));
        assert_eq!(like_of_name(Path::new("/Applications/Blue Screen Writer 62.app/Contents/MacOS/bsw51")), Some(true));
        assert_eq!(like_of_name(Path::new("/opt/Blue Screen Writer 62/bsw51")), None);
        assert_eq!(like_of_name(Path::new("C:/Programs/bsw51.exe")), None);
        assert_eq!(like_of_name(Path::new("/Applications/Blue Screen Writer 51.app/Contents/MacOS/bsw51")), None);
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
            // (what a header starts with after a margin code: layout.rs `Starts`)
            "headers" => {
                let mut d = crate::doc::Document::new();
                d.els = vec![El::Code(Code::LRMargin { left: 2400, right: 2400 }), El::Code(Code::HRt)];
                format!("{:?}", crate::layout::start_at(&d, 1, true))
            }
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
