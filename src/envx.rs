//! Small choices of Setup that 6.2 keeps in Environment, Mouse and Screen
//! Setup: display characters for hard returns and spaces, Cursor Speed,
//! the double-click interval, Delimited Text Options and the language.

use crate::doc::{Code, El};
use crate::keys::{K, KeyIn};
use crate::menus::{Edit, Form, Item};
use crate::ui::{Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// Delimited Text Options, as typed: `[TAB]`, `[CR]`, `[LF]`, `[FF]` name
/// control characters.  An empty field delimiter is found from the first
/// line (tab, `;` or `,`); an empty record delimiter is any line end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delim {
    pub field: String,
    pub record: String,
    pub quote: String,
    pub strip: String,
}

impl Default for Delim {
    fn default() -> Self {
        Delim { field: String::new(), record: String::new(), quote: "\"".into(), strip: String::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Env {
    /// Shown on the edit screen in place of a hard return and of a space ("" = nothing).
    pub hard_return_char: String,
    pub space_char: String,
    /// Steps taken for every repeat of a held cursor key (1 = as the system sends them).
    pub cursor_speed: u8,
    /// Two clicks within this many 100ths of a second are a double click.
    pub double_click: u32,
    pub delim: Delim,
}

impl Default for Env {
    fn default() -> Self {
        Env { hard_return_char: String::new(), space_char: String::new(), cursor_speed: 1, double_click: 45, delim: Delim::default() }
    }
}

fn one(v: &str) -> String {
    v.chars().next().filter(|c| !c.is_control() && *c != ' ').map(String::from).unwrap_or_default()
}

impl Env {
    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        match k {
            "hard_return_char" => self.hard_return_char = one(v),
            "space_char" => self.space_char = one(v),
            "cursor_speed" => self.cursor_speed = v.parse().unwrap_or(1).clamp(1, 4),
            "double_click" => self.double_click = v.parse().unwrap_or(45).clamp(10, 200),
            "delim_field" => self.delim.field = v.to_string(),
            "delim_record" => self.delim.record = v.to_string(),
            "delim_quote" => self.delim.quote = v.to_string(),
            "delim_strip" => self.delim.strip = v.to_string(),
            _ => return false,
        }
        true
    }

    /// Only what differs from the standard is written.
    pub fn save_kv(&self) -> String {
        let d = Env::default();
        let mut t = String::new();
        let mut put = |k: &str, v: &str, std: &str| {
            if v != std {
                t.push_str(&format!("{k}={v}\n"));
            }
        };
        put("hard_return_char", &self.hard_return_char, "");
        put("space_char", &self.space_char, "");
        put("cursor_speed", &self.cursor_speed.to_string(), "1");
        put("double_click", &self.double_click.to_string(), "45");
        put("delim_field", &self.delim.field, &d.delim.field);
        put("delim_record", &self.delim.record, &d.delim.record);
        put("delim_quote", &self.delim.quote, &d.delim.quote);
        put("delim_strip", &self.delim.strip, &d.delim.strip);
        t
    }
}

thread_local! {
    static DELIM: RefCell<Delim> = RefCell::new(Delim::default());
}

/// `Settings::apply`: the options the readers of delimited text use.
pub fn apply(e: &Env) {
    DELIM.with(|d| *d.borrow_mut() = e.delim.clone());
}

// ============================================================ display

/// The display characters over a drawn line: (for spaces, for the hard return).
pub fn display_chars(wp: &Wp) -> (Option<char>, Option<char>) {
    let e = &wp.settings.env;
    (e.space_char.chars().next(), e.hard_return_char.chars().next())
}

// ======================================================== cursor speed

pub const SPEEDS: [&str; 4] = ["Normal (as your system repeats keys)", "2 steps for each repeat", "3 steps for each repeat", "4 steps for each repeat"];

/// How often a key press is carried out: a repeat of a held cursor or
/// delete key in the document counts `cursor_speed` times.
pub fn steps(wp: &Wp, ki: &KeyIn, repeat: bool) -> usize {
    let moves = matches!(ki.k, K::Left | K::Right | K::Up | K::Down | K::PgUp | K::PgDn | K::Del | K::Backspace | K::PadPlus | K::PadMinus);
    if repeat && moves && !ki.m.alt && wp.screens.is_empty() { wp.settings.env.cursor_speed.clamp(1, 4) as usize } else { 1 }
}

// ================================================ auto code placement

/// Which codes Auto Code Placement moves: 1 to the start of the
/// paragraph, 2 to the top of the page.
fn placed(c: &Code) -> Option<u8> {
    use crate::fmt::{Fmt, NumOp};
    match c {
        // (headers, footers and watermarks too: the real 6.2 puts them at the start of the paragraph)
        Code::LRMargin { .. } | Code::LineSpacing(_) | Code::Just(_) | Code::TabSet(_) | Code::Hyphenation(_) | Code::HeadFoot { .. }
        | Code::Fmt(Fmt::ParaBorder(_) | Fmt::HZone { .. } | Fmt::LeadingAdj { .. } | Fmt::LnHeight(_) | Fmt::LnNum(_) | Fmt::ParaLeft(_) | Fmt::ParaRight(_) | Fmt::FirstIndent(_) | Fmt::ParaSpacing(_)) => Some(1),
        // (Widow/Orphan and Force Page as well: macros played in the real 6.2)
        Code::TBMargin { .. } | Code::CenterPage | Code::PageNumberPos(_) | Code::Suppress(_) | Code::PageNumber(_) | Code::WidowOrphan(_)
        | Code::Fmt(Fmt::PageBorder(_) | Fmt::CenterPages(_) | Fmt::Delay(..) | Fmt::Paper(_) | Fmt::PgNumRoman(_) | Fmt::PgNumStyle(_) | Fmt::Force { .. } | Fmt::PgNum { op: NumOp::Set(_) | NumOp::Method(_), .. }) => Some(2),
        _ => None,
    }
}

/// Auto Code Placement of 6.2 (Work Like, `codes`): where a paragraph or
/// page format code goes instead of the cursor, and whether a code of the
/// same kind standing there is replaced.  Among the codes placed there
/// before, a new one goes last (as the real 6.2 orders them: the order
/// they were given in), the top and bottom margins first.
pub fn auto_place(e: &crate::editor::Editor, c: &Code) -> Option<(usize, bool)> {
    if !crate::compat::is62("codes") || e.block_anchor.is_some() {
        return None;
    }
    let els = &e.doc.els;
    let cur = e.cursor.min(els.len());
    let at = match placed(c)? {
        1 => {
            let mut i = cur;
            while i > 0 && !matches!(els[i - 1], El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblDef { .. } | Code::TblOff | Code::ColOn | Code::ColOff)) {
                i -= 1;
            }
            i
        }
        _ => {
            let lines = &e.layout.lines;
            let page = lines.get(e.layout.line_of(cur))?.page;
            lines.iter().find(|l| l.page == page).map_or(0, |l| l.start).min(cur)
        }
    };
    // a code of the same kind among the codes that stand there already
    let same = |x: &El| match (x, c) {
        (El::Code(Code::HeadFoot { which: a, .. }), Code::HeadFoot { which: b, .. }) => a == b,
        (El::Code(Code::Fmt(a)), Code::Fmt(b)) => a.same_kind(b),
        (El::Code(x), c) => std::mem::discriminant(x) == std::mem::discriminant(c),
        _ => false,
    };
    let old = (at..els.len()).take_while(|&i| matches!(els[i], El::Code(_)) && !matches!(els[i], El::Code(Code::HRt | Code::HPg))).find(|&i| same(&els[i]));
    if let Some(i) = old {
        return Some((i, true));
    }
    // behind the codes placed there before (the margins of the page in front of the others)
    let first = matches!(c, Code::TBMargin { .. });
    let end = (at..els.len()).take_while(|&i| matches!(&els[i], El::Code(x) if placed(x).is_some() && !(first && !matches!(x, Code::TBMargin { .. })))).last().map_or(at, |i| i + 1);
    Some((end, false))
}

// ====================================================== delimited text

/// `[TAB]` and the like as characters.
pub fn decode(s: &str) -> String {
    let mut out = s.to_string();
    for (name, ch) in [("[TAB]", "\t"), ("[CR]", "\r"), ("[LF]", "\n"), ("[FF]", "\u{c}"), ("[SPACE]", " ")] {
        while let Some(p) = out.to_ascii_uppercase().find(name) {
            out.replace_range(p..p + name.len(), ch);
        }
    }
    out
}

/// Delimited text → rows, by `d`.
pub fn parse(text: &str, d: &Delim) -> Vec<Vec<String>> {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().next().unwrap_or("");
    let field = match decode(&d.field) {
        f if !f.is_empty() => f,
        _ if first.contains('\t') => "\t".into(),
        _ if first.matches(';').count() > first.matches(',').count() => ";".into(),
        _ => ",".into(),
    };
    let record = decode(&d.record);
    let quote = decode(&d.quote).chars().next();
    let strip = decode(&d.strip);
    let (mut rows, mut row, mut cell) = (vec![], vec![], String::new());
    let mut q = false;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if q {
            rest = &rest[c.len_utf8()..];
            if Some(c) == quote {
                if rest.chars().next() == quote {
                    cell.push(c);
                    rest = &rest[c.len_utf8()..];
                } else {
                    q = false;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        if rest.starts_with(&field) {
            row.push(std::mem::take(&mut cell));
            rest = &rest[field.len()..];
        } else if !record.is_empty() && rest.starts_with(&record) {
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
            rest = &rest[record.len()..];
        } else {
            rest = &rest[c.len_utf8()..];
            match c {
                c if Some(c) == quote && cell.is_empty() => q = true,
                '\r' | '\n' if record.is_empty() => {
                    if c == '\n' {
                        row.push(std::mem::take(&mut cell));
                        rows.push(std::mem::take(&mut row));
                    }
                }
                // a line end inside a record with its own delimiter is no data
                '\r' | '\n' => {}
                c if strip.contains(c) => {}
                c => cell.push(c),
            }
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// The rows by the Delimited Text Options of Setup; `None` while they are
/// the standard ones (the reader then finds the delimiter itself).
pub fn rows(text: &str) -> Option<Vec<Vec<String>>> {
    DELIM.with(|d| {
        let d = d.borrow();
        (*d != Delim::default()).then(|| parse(text, &d))
    })
}

// ============================================================= screens

fn item(key: char, label: &'static str, value: impl Fn(&Wp) -> Vec<String> + 'static, edit: Edit) -> Item {
    Item { key, labels: vec![label], value: Rc::new(value), edit }
}

fn set(wp: &mut Wp, f: impl FnOnce(&mut Env)) {
    crate::setup::change(wp, |s| f(&mut s.env));
}

/// Setup, Environment: Cursor Speed.
pub fn speed_item(key: char) -> Item {
    item(
        key,
        "~Cursor Speed",
        |wp| vec![SPEEDS[(wp.settings.env.cursor_speed.clamp(1, 4) - 1) as usize].split(" (").next().unwrap_or("").into()],
        Edit::Choice(SPEEDS.to_vec(), Rc::new(|wp, k| set(wp, |e| e.cursor_speed = k as u8 + 1))),
    )
}

/// Setup, Environment: the language of new documents (that of the Speller,
/// the Thesaurus and hyphenation where no Language code stands).
pub fn language_item(key: char, label: &'static str) -> Item {
    item(
        key,
        label,
        |wp| vec![crate::spell::lang_info(&crate::spell::default_lang(wp)).name.into()],
        Edit::Choice(crate::spell::langs().iter().map(|l| l.name).collect(), Rc::new(|wp, k| {
            if let Some(l) = crate::spell::langs().get(k) {
                crate::spell::set_lang(l.code);
                wp.flash(&format!("Language: {}", l.name));
            }
        })),
    )
}

fn shown(s: &str, empty: &str) -> String {
    if s.is_empty() { empty.into() } else { s.into() }
}

pub fn delimited() -> Box<dyn Screen> {
    let f = |key, label, get: fn(&Delim) -> &String, put: fn(&mut Delim, String), empty: &'static str| {
        item(
            key,
            label,
            move |wp| vec![shown(get(&wp.settings.env.delim), empty)],
            Edit::Fields(Rc::new(move |wp, v| {
                let t = v[0].trim().to_string();
                let t = if t == empty || t.starts_with('(') { String::new() } else { t };
                set(wp, |e| put(&mut e.delim, t));
            })),
        )
    };
    let mut items = vec![
        f('1', "~Field Delimiter", |d| &d.field, |d, v| d.field = v, "(found in the file: Tab ; or ,)"),
        f('2', "~Record Delimiter", |d| &d.record, |d, v| d.record = v, "(line end)"),
        f('3', "Field ~Encapsulate Character", |d| &d.quote, |d, v| d.quote = v.chars().take(1).collect(), "(none)"),
        f('4', "~Strip Characters", |d| &d.strip, |d, v| d.strip = v, "(none)"),
    ];
    items.push(item('5', "Standard ~Values", |_| vec![], Edit::YesNo(Rc::new(|wp, y| {
        if y {
            set(wp, |e| e.delim = Delim::default());
        }
    }))));
    let mut form = Form::new(if crate::dlg::on() { "Setup Delimited Text Options" } else { "Setup: Delimited Text Options" }, items);
    form.footer = "[TAB] [CR] [LF] [FF] stand for those characters".into();
    form
}

fn char_item(key: char, label: &'static str, get: fn(&Env) -> &String, put: fn(&mut Env, String)) -> Item {
    item(
        key,
        label,
        move |wp| vec![get(&wp.settings.env).clone()],
        Edit::Fields(Rc::new(move |wp, v| {
            let c = one(v[0].trim());
            set(wp, |e| put(e, c));
        })),
    )
}

pub fn hard_return_item(key: char, label: &'static str) -> Item {
    char_item(key, label, |e| &e.hard_return_char, |e, v| e.hard_return_char = v)
}

pub fn space_item(key: char, label: &'static str) -> Item {
    char_item(key, label, |e| &e.space_char, |e, v| e.space_char = v)
}

/// Screen Setup, 2 (6.2).
pub fn display_characters() -> Box<dyn Screen> {
    display_characters_form()
}

/// The box of `display_characters` (6.2's Screen Setup shows its items in place).
pub(crate) fn display_characters_form() -> Box<Form> {
    let mut form = Form::new("Display Characters", vec![hard_return_item('H', "~Hard Return Character"), space_item('S', "~Space Character")]);
    form.footer = "Type one character (Ctrl-V composes one); empty shows nothing.".into();
    form
}

/// Setup, Mouse.  6.x: the numbers of 6.2 (1 Type, 2 Port, 3 Double-click
/// Interval, 4 Acceleration Factor, 5 Left-handed Mouse; the letters work
/// too), what the system decides dim, and OK and Cancel.
pub fn mouse_box(wp: &Wp) -> Box<dyn Screen> {
    let mut f = mouse();
    if crate::dlg::on() {
        let was = wp.settings.env.double_click;
        f.cancel = Some(Rc::new(move |wp: &mut Wp| {
            if wp.settings.env.double_click != was {
                set(wp, |e| e.double_click = was);
            }
        }));
    }
    f
}

/// Setup, Mouse (the box without its Cancel).
pub fn mouse() -> Box<crate::menus::Form> {
    let six = crate::dlg::on();
    let theirs = |key, label| item(key, label, |_| vec!["(set in your system)".into()], Edit::None);
    let dbl = item(
        '3',
        if six { "~Double-click Interval" } else { "~Double Click Interval" },
        |wp| vec![format!("{} (100ths of a second)", wp.settings.env.double_click)],
        Edit::Fields(Rc::new(|wp, v| match v[0].split_whitespace().next().unwrap_or("").parse::<u32>() {
            Ok(n) if (10..=200).contains(&n) => set(wp, |e| e.double_click = n),
            _ => wp.flash("ERROR: a number from 10 to 200"),
        })),
    );
    let items = if six {
        vec![theirs('1', "~Type..."), theirs('2', "~Port"), dbl, theirs('4', "~Acceleration Factor"), theirs('5', "~Left-handed Mouse")]
    } else {
        vec![theirs('1', "~Type and Port"), dbl, theirs('5', "~Acceleration Factor"), theirs('6', "~Left-Handed Mouse")]
    };
    Form::new(if six { "Mouse" } else { "Setup: Mouse" }, items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Mods;
    use crate::settings::Settings;

    fn rows_of(text: &str, d: &Delim) -> Vec<Vec<String>> {
        parse(text, d)
    }

    #[test]
    fn standard_options_read_as_before() {
        let d = Delim::default();
        assert_eq!(rows_of("a;b\n\"x;y\";2\r\n", &d), [["a", "b"], ["x;y", "2"]]);
        assert_eq!(rows_of("a,b\tc\td\n", &d), [["a,b", "c", "d"]]);
        assert_eq!(rows_of("\"he said \"\"no\"\"\",1", &d), [["he said \"no\"", "1"]]);
        assert_eq!(rows("a,b\n"), None);
    }

    #[test]
    fn own_delimiters_encapsulation_and_strip_characters() {
        let d = Delim { field: "|".into(), record: "[FF]".into(), quote: "'".into(), strip: "$*".into() };
        assert_eq!(rows_of("ann|'a|b'|$5*\u{c}bob|x,y|7\r\n\u{c}", &d), [["ann", "a|b", "5"], ["bob", "x,y", "7"]]);
        // a field delimiter of several characters, [TAB] by name, no encapsulation
        let d = Delim { field: "[tab][TAB]".into(), record: "[CR][LF]".into(), quote: String::new(), strip: String::new() };
        assert_eq!(rows_of("\"a\"\t\tb\r\nc\t\td", &d), [["\"a\"", "b"], ["c", "d"]]);
    }

    #[test]
    fn the_csv_reader_follows_the_setup_options() {
        let mut s = Settings::default();
        s.env.delim.field = "|".into();
        apply(&s.env);
        assert_eq!(crate::merge::parse_csv("a|b,c\n1|2\n"), [["a", "b,c"], ["1", "2"]]);
        apply(&Env::default());
        assert_eq!(crate::merge::parse_csv("a|b,c\n"), [["a|b", "c"]]);
    }

    #[test]
    fn the_choices_survive_the_settings_file() {
        let mut s = Settings::default();
        assert!(!s.text().contains("cursor_speed") && !s.text().contains("delim_"));
        s.env = Env { hard_return_char: "¶".into(), space_char: "·".into(), cursor_speed: 3, double_click: 60, delim: Delim { field: ";".into(), record: "[LF]".into(), quote: String::new(), strip: "#".into() } };
        let t = Settings::parse(&s.text());
        assert_eq!(t.env, s.env);
        let mut e = Env::default();
        assert!(e.load_kv("cursor_speed", "99") && e.cursor_speed == 4 && e.load_kv("double_click", "x") && e.double_click == 45 && !e.load_kv("colors", "x"));
        assert!(e.load_kv("space_char", " ") && e.space_char.is_empty());
    }

    #[test]
    fn only_repeats_of_cursor_keys_in_the_document_are_multiplied() {
        let mut wp = Wp::new(80, 25);
        let key = |k| KeyIn { k, m: Mods::default() };
        assert_eq!(steps(&wp, &key(K::Down), true), 1);
        wp.settings.env.cursor_speed = 3;
        assert_eq!(steps(&wp, &key(K::Down), true), 3);
        assert_eq!(steps(&wp, &key(K::Down), false), 1);
        assert_eq!(steps(&wp, &key(K::Char('x')), true), 1);
        assert_eq!(steps(&wp, &key(K::Enter), true), 1);
        wp.push(mouse());
        assert_eq!(steps(&wp, &key(K::Down), true), 1);
    }

    #[test]
    fn display_characters_show_on_the_edit_screen() {
        let mut wp = Wp::new(80, 25);
        for c in "a b".chars() {
            wp.ed().insert_char(c);
        }
        wp.ed().insert_code(crate::doc::Code::HRt);
        wp.ed().relayout();
        let line = |wp: &Wp| {
            let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            (0..40).map(|x| g.get(x, 0).map_or(' ', |c| c.ch)).collect::<String>().trim().to_string()
        };
        assert_eq!(line(&wp), "a b");
        wp.settings.env.space_char = "·".into();
        wp.settings.env.hard_return_char = "¶".into();
        assert_eq!(line(&wp), "a·b¶");
    }

    #[test]
    fn auto_code_placement_moves_paragraph_and_page_codes_to_the_start() {
        use crate::doc::Justify;
        let mut wp = Wp::new(80, 25);
        let e = wp.ed();
        for c in "one".chars() {
            e.insert_char(c);
        }
        e.insert_code(Code::HRt);
        for c in "two".chars() {
            e.insert_char(c);
        }
        // the 5.1 way: at the cursor
        e.insert_code(Code::Just(Justify::Center));
        assert!(matches!(e.doc.els[7], El::Code(Code::Just(_))) && e.cursor == 8);
        e.doc.els.remove(7);
        e.cursor = 7;
        let mut s = Settings::default();
        crate::compat::set(&mut s, "codes", true);
        crate::compat::load(&s);
        e.insert_code(Code::Just(Justify::Center));
        assert!(matches!(e.doc.els[4], El::Code(Code::Just(Justify::Center))) && e.cursor == 8 && e.doc.els.len() == 8);
        // a second one replaces the first
        e.insert_code(Code::Just(Justify::Right));
        assert!(matches!(e.doc.els[4], El::Code(Code::Just(Justify::Right))) && e.cursor == 8 && e.doc.els.len() == 8);
        // a page code goes to the top of the page, other codes stay at the cursor
        e.insert_code(Code::CenterPage);
        assert!(matches!(e.doc.els[0], El::Code(Code::CenterPage)) && e.cursor == 9);
        e.insert_code(Code::HardSpace);
        assert!(matches!(e.doc.els[9], El::Code(Code::HardSpace)) && e.cursor == 10);
        // a header goes to the start of the paragraph, as in the real 6.2 ("one[HRt][Header A]two three")
        let mut e = crate::editor::Editor::with_doc(crate::doc::Document::from_text("one\ntwo three"), None);
        e.cursor = 7;
        e.insert_code(Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Every, els: vec![El::Ch('h')] });
        assert!(matches!(e.doc.els[4], El::Code(Code::HeadFoot { .. })) && e.cursor == 8, "{:?}", e.doc.els);
        crate::compat::load(&Settings::default());
    }

    #[test]
    fn the_boxes_set_the_values() {
        use crate::keys::{Func, Input};
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        let mut m = mouse();
        m.input(&mut wp, &Input::Char('3'));
        for c in "70".chars() {
            m.input(&mut wp, &Input::Char(c));
        }
        m.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(wp.settings.env.double_click, 70);
        let mut d = delimited();
        d.input(&mut wp, &Input::Char('1'));
        d.input(&mut wp, &Input::Char('|'));
        d.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(wp.settings.env.delim.field, "|");
        assert_eq!(rows("a|b\n"), Some(vec![vec!["a".to_string(), "b".to_string()]]));
        crate::setup::change(&mut wp, |s| s.env = Env::default());
        assert_eq!(rows("a|b\n"), None);
    }
}
