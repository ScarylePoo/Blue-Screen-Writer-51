//! Colour schemes (6.2: Setup, Display, Text Mode Screen Type/Colors,
//! Color Schemes): named colour sets with Select, Create, Edit, Delete and
//! Copy.  The built-in ones are written into the program (the three of
//! Setup: Colors and three more); "Custom" is the custom set of
//! settings.txt; schemes of one's own are files `schemes/<name>.txt` in
//! the settings folder, in the lines of settings.txt (`color_bold=14,1`,
//! `palette_1=#000080`, `box_text=0,7`).  A scheme also holds the colours
//! of the dialog boxes.

use crate::colors::{pairs_of, Custom, N, NB};
use crate::dlg;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::{Prompt, YesNo};
use crate::settings::Settings;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Theme, Wp};
use std::path::PathBuf;

/// The built-in schemes: name and the value of `colors=` in settings.txt.
pub const BUILTIN: [(&str, &str); 6] = [
    ("Standard colours", "her"),
    ("Classic blue", "wp"),
    ("Black & White", "mono"),
    ("Light", "light"),
    ("High Contrast", "contrast"),
    ("Amber", "amber"),
];
/// The built-in schemes that are not one of the three of 5.1's Setup: Colors.
const EXTRA: [&str; 3] = ["light", "contrast", "amber"];
const CUSTOM: &str = "Custom";

const LIGHT: [(u8, u8); N] = [
    (0, 15), (15, 1), (1, 15), (8, 15), (4, 15), (9, 15), (12, 15), (8, 7), (2, 15), (5, 15), (3, 15),
    (6, 15), (6, 15), (8, 15), (8, 15), (1, 7), (4, 7), (0, 7), (13, 15), (5, 7), (1, 7), (15, 1),
];
const CONTRAST: [(u8, u8); N] = [
    (15, 0), (0, 15), (11, 0), (12, 0), (14, 0), (11, 0), (12, 0), (7, 0), (10, 0), (13, 0), (15, 0),
    (10, 0), (10, 0), (7, 0), (7, 0), (14, 0), (14, 0), (14, 0), (0, 14), (0, 11), (14, 0), (0, 14),
];
const AMBER: [(u8, u8); N] = [
    (6, 0), (0, 6), (14, 0), (8, 0), (14, 0), (14, 0), (14, 0), (6, 0), (14, 0), (6, 0), (6, 0),
    (6, 0), (6, 0), (6, 0), (6, 0), (14, 0), (14, 0), (14, 0), (0, 14), (0, 6), (14, 0), (0, 14),
];

/// Does `colors=` name a scheme whose colours are in `Settings::scheme`?
pub fn is_extra(colors: &str) -> bool {
    EXTRA.contains(&colors) || colors.starts_with("scheme:")
}

/// The colours of a built-in scheme.
pub fn builtin(key: &str) -> Option<Custom> {
    let items = match key {
        "her" => pairs_of(&Theme::hers()),
        "wp" => pairs_of(&Theme::wp_blue()),
        "mono" => pairs_of(&Theme::mono()),
        "light" => LIGHT,
        "contrast" => CONTRAST,
        "amber" => AMBER,
        _ => return None,
    };
    let mut c = Custom { items: items.map(Some), ..Default::default() };
    let boxes: Option<[(u8, u8); NB]> = match key {
        "light" => Some([(0, 7), (1, 7), (15, 1), (0, 15), (8, 0)]),
        "contrast" => Some([(15, 0), (14, 0), (0, 14), (0, 15), (8, 0)]),
        "amber" => Some([(0, 6), (15, 6), (14, 0), (6, 0), (8, 0)]),
        "mono" => Some(crate::mono::BOXES),
        _ => None,
    };
    if let Some(b) = boxes {
        c.boxes = b.map(Some);
    }
    if key == "amber" {
        c.palette[6] = Some(0xFFB000);
        c.palette[14] = Some(0xFFD860);
    }
    Some(c)
}

fn dir() -> PathBuf {
    crate::settings::config_dir().join("schemes")
}

pub(crate) fn file(name: &str) -> PathBuf {
    dir().join(format!("{name}.txt"))
}

/// A scheme of one's own, from its file.
pub fn load(name: &str) -> Option<Custom> {
    let text = std::fs::read_to_string(file(name)).ok()?;
    let mut c = Custom::default();
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            c.load_kv(k.trim(), v.trim());
        }
    }
    Some(c)
}

pub fn save(name: &str, c: &Custom) -> std::io::Result<()> {
    std::fs::create_dir_all(dir())?;
    std::fs::write(file(name), format!("# Blue Screen Writer 51 colour scheme\n{}", c.full().save_kv()))
}

/// The names of the schemes of one's own, sorted.
pub fn own() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir())
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let p = e.path();
                    let txt = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("txt"));
                    p.file_stem().filter(|_| txt).map(|n| n.to_string_lossy().into_owned())
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|n| n.to_lowercase());
    v
}

/// After settings.txt is read (or a scheme chosen): the colours of a
/// built-in extra or of a scheme of one's own.
pub fn load_active(s: &mut Settings) {
    s.scheme = content(&s.colors).unwrap_or_default();
}

/// The colours a `colors=` value stands for (not the custom set).
pub(crate) fn content(key: &str) -> Option<Custom> {
    match key.strip_prefix("scheme:") {
        Some(n) => load(n),
        None => builtin(key),
    }
}

/// The colours of the dialog boxes of the scheme in use.
pub fn boxes(s: &Settings) -> [(u8, u8); NB] {
    match s.colors.as_str() {
        "custom" => s.custom.box_pairs(),
        c if is_extra(c) => s.scheme.box_pairs(),
        "mono" => crate::mono::BOXES,
        _ => dlg::STANDARD,
    }
}

/// The list: name shown and `colors=` value.
pub(crate) fn entries() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = BUILTIN.iter().map(|(n, k)| (n.to_string(), k.to_string())).collect();
    v.push((CUSTOM.into(), "custom".into()));
    v.extend(own().into_iter().map(|n| (n.clone(), format!("scheme:{n}"))));
    v
}

/// The name of the scheme in use.
pub fn name_in_use(s: &Settings) -> String {
    entries().into_iter().find(|e| e.1 == s.colors).map(|e| e.0).unwrap_or_else(|| s.colors.strip_prefix("scheme:").unwrap_or("Standard colours").to_string())
}

/// The colours of the scheme in use.
fn in_use(s: &Settings) -> Custom {
    match s.colors.as_str() {
        "custom" => s.custom.clone(),
        c if c.starts_with("scheme:") => s.scheme.clone(),
        c => builtin(c).unwrap_or_else(|| builtin("her").unwrap_or_default()),
    }
}

/// Use the scheme `key` (a `colors=` value).
pub fn select(wp: &mut Wp, key: &str) {
    let c = content(key);
    crate::setup::change(wp, |s| {
        s.colors = key.to_string();
        if is_extra(key) {
            s.scheme = c.unwrap_or_default();
        }
    });
}

/// A name for a new scheme, or what is wrong with it.
fn check_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("ERROR: a colour scheme needs a name".into());
    }
    if n.chars().count() > 30 || n.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) || n.starts_with('.') {
        return Err("ERROR: up to 30 letters, digits and spaces, no \\ / : * ? \" < > |".into());
    }
    if entries().iter().any(|e| e.0.eq_ignore_ascii_case(n)) {
        return Err(format!("ERROR: there is a colour scheme named {n} already"));
    }
    Ok(n.to_string())
}

/// A new scheme of one's own with the colours `c`; true if it was made.
pub(crate) fn make(wp: &mut Wp, name: &str, c: &Custom) -> Option<String> {
    let n = match check_name(name) {
        Ok(n) => n,
        Err(e) => {
            wp.flash(&e);
            return None;
        }
    };
    match save(&n, c) {
        Ok(()) => Some(n),
        Err(e) => {
            wp.flash(&format!("ERROR: cannot save the colour scheme — {e}"));
            None
        }
    }
}

/// The list of colour schemes.
pub fn open_list() -> Box<dyn Screen> {
    Box::new(SchemeList { sel: None, search: None, focus: dlg::Focus::new(0) })
}

pub struct SchemeList {
    /// The bar (None: on the scheme in use).
    sel: Option<usize>,
    search: Option<String>,
    /// (6.x) the list (0), the choices, Close
    focus: dlg::Focus,
}

const LIST_HIT: usize = 100;
const CHOICES: [(char, &str); 6] = [('1', "~Select"), ('2', "~Create..."), ('3', "~Edit..."), ('4', "~Delete"), ('5', "C~opy..."), ('N', "~Name Search")];
const CLOSE_AT: usize = CHOICES.len() + 1;

impl SchemeList {
    fn sel(&self, wp: &Wp, list: &[(String, String)]) -> usize {
        self.sel.unwrap_or_else(|| list.iter().position(|e| e.1 == wp.settings.colors).unwrap_or(0)).min(list.len() - 1)
    }

    fn act(&mut self, wp: &mut Wp, key: char) -> Outcome {
        let list = entries();
        let k = self.sel(wp, &list);
        let (name, value) = list[k].clone();
        let own = value.starts_with("scheme:");
        match key {
            // Select
            '1' | 's' => {
                select(wp, &value);
                Outcome::Close
            }
            // Create: a copy of the scheme in use, edited at once
            '2' | 'c' => {
                self.sel = None;
                Outcome::Push(Prompt::new("Color Scheme:", "", |wp, s| {
                    let c = in_use(&wp.settings);
                    let n = make(wp, &s?, &c)?;
                    select(wp, &format!("scheme:{n}"));
                    Some(crate::colors::editor())
                }))
            }
            // Edit: a built-in scheme is copied first
            '3' | 'e' => {
                if own {
                    select(wp, &value);
                    Outcome::Push(crate::colors::editor())
                } else if value == "custom" {
                    crate::colors::open(wp);
                    Outcome::Keep
                } else {
                    self.sel = None;
                    Outcome::Push(Prompt::new("A built-in scheme is copied first. Name of the copy:", &format!("{name} (own)"), move |wp, s| {
                        let c = builtin(&value).unwrap_or_default();
                        let n = make(wp, &s?, &c)?;
                        select(wp, &format!("scheme:{n}"));
                        Some(crate::colors::editor())
                    }))
                }
            }
            // Delete: only a scheme of one's own
            '4' | 'd' => {
                if !own {
                    wp.flash("ERROR: only colour schemes of your own can be deleted");
                    return Outcome::Keep;
                }
                Outcome::Push(YesNo::new(&format!("Delete the colour scheme {name}?"), false, move |wp, yes| {
                    if yes {
                        let _ = std::fs::remove_file(file(&name));
                        if wp.settings.colors == value {
                            select(wp, "her");
                        }
                    }
                    None
                }))
            }
            // Copy: under a new name
            '5' | 'o' => {
                let c = match value.as_str() {
                    "custom" => wp.settings.custom.clone(),
                    v => content(v).unwrap_or_default(),
                };
                Outcome::Push(Prompt::new("Copy to:", &format!("{name} 2"), move |wp, s| {
                    make(wp, &s?, &c);
                    None
                }))
            }
            'n' => {
                self.search = Some(String::new());
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }
}

impl Screen for SchemeList {
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = Some(n - LIST_HIT);
        self.focus = dlg::Focus::new(0);
        if double { self.act(wp, '1') } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let list = entries();
        let k = self.sel(wp, &list);
        if let Some(s) = self.search.as_mut() {
            match i {
                Input::Char(c) => {
                    s.push(*c);
                    let low = s.to_lowercase();
                    if let Some(p) = list.iter().position(|e| e.0.to_lowercase().starts_with(&low)) {
                        self.sel = Some(p);
                    }
                    return Outcome::Keep;
                }
                Input::Func(Func::Backspace) => {
                    s.pop();
                    return Outcome::Keep;
                }
                _ => self.search = None,
            }
            if matches!(i, Input::Func(Func::Enter | Func::Cancel | Func::Esc)) {
                return Outcome::Keep;
            }
        }
        // 6.x: Tab leaves the list (Up and Down stay its own) for the
        // choices and Close; Enter or Space acts on the focus
        if dlg::on() {
            let on_list = self.focus.is(0) && matches!(i, Input::Func(Func::Up | Func::Down));
            if !on_list && self.focus.key(i, CLOSE_AT + 1) {
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                match self.focus.at {
                    0 => {}
                    CLOSE_AT => return Outcome::Close,
                    k => return self.act(wp, CHOICES[k - 1].0.to_ascii_lowercase()),
                }
            }
        }
        let last = list.len() - 1;
        match i {
            Input::Func(Func::Up) => self.sel = Some(k.saturating_sub(1)),
            Input::Func(Func::Down) => self.sel = Some((k + 1).min(last)),
            Input::Func(Func::Home | Func::PgUp) => self.sel = Some(0),
            Input::Func(Func::End | Func::PgDn) => self.sel = Some(last),
            Input::Func(Func::Enter) => return self.act(wp, '1'),
            Input::Func(Func::Exit) => return Outcome::CloseAll,
            Input::Func(Func::Cancel | Func::Esc) | Input::Char('0') => return Outcome::Close,
            // (5.1: Space goes back too)
            Input::Char(' ') if !dlg::on() => return Outcome::Close,
            Input::Char(c) => return self.act(wp, c.to_ascii_lowercase()),
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let list = entries();
        let k = self.sel(wp, &list);
        if !dlg::on() {
            let st = wp.theme.normal;
            g.clear(st);
            g.text(0, 0, "Setup: Color Schemes", wp.strong());
            g.text(2, 2, "Scheme", wp.strong());
            g.text(40, 2, "Kind", wp.strong());
            let vis = g.rows.saturating_sub(6).max(1);
            let top = if k >= vis { k + 1 - vis } else { 0 };
            for (r, (i, (name, value))) in list.iter().enumerate().skip(top).take(vis).enumerate() {
                let row = 3 + r;
                let s = if i == k { st.reverse() } else { st };
                g.fill_row(row, 1, 60.min(g.cols), ' ', s);
                g.text(2, row, name, s);
                let kind = if value.starts_with("scheme:") { "your own" } else if value == "custom" { "Setup: Colors" } else { "built-in" };
                g.text(40, row, kind, s);
                if *value == wp.settings.colors {
                    g.put(1, row, '*', s);
                }
                wp.hit(row, 1, 60, HitAction::Select(LIST_HIT + i));
            }
            let fr = g.rows - 1;
            let mut c = 0;
            for (n, (key, label)) in CHOICES.iter().enumerate() {
                let c0 = c;
                c = g.text_menu(c, fr, &format!("{key} {}", label.trim_end_matches("...")), st, wp.theme.bold);
                wp.hit(fr, c0, c, HitAction::Input(Input::Char(key.to_ascii_lowercase())));
                c = if n + 1 < CHOICES.len() { g.text(c, fr, "; ", st) } else { g.text_answer(c, fr, "1", st, wp.strong()) };
            }
            g.cursor = Some((c - 1, fr));
            if let Some(s) = &self.search {
                g.fill_row(fr, 0, g.cols, ' ', st);
                let c = g.text(0, fr, "Name Search: ", st);
                g.cursor = Some((g.text(c, fr, s, st), fr));
            }
            return;
        }
        let (w, h) = (69.min(g.cols), 18.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Color Schemes");
        let (lx, lw, lh) = (x + 2, 47, h.saturating_sub(5));
        dlg::inner(g, lx, y + 2, lw, lh, "Color Schemes");
        g.text(lx + 33, y + 2, "In Use", dlg::BOX);
        let vis = lh.saturating_sub(2);
        let top = if k >= vis { k + 1 - vis } else { 0 };
        for (r, (i, (name, value))) in list.iter().enumerate().skip(top).take(vis).enumerate() {
            let row = y + 3 + r;
            let st = if i == k { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, lx + 1, lx + lw - 1, ' ', st);
            let shown = if value.starts_with("scheme:") { name.clone() } else { format!("[{name}]") };
            g.text(lx + 2, row, &shown, st);
            if *value == wp.settings.colors {
                g.text(lx + 33, row, "*", st);
            }
            wp.hit(row, lx + 1, lx + lw - 1, HitAction::Select(LIST_HIT + i));
        }
        for (n, (key, label)) in CHOICES.iter().enumerate() {
            dlg::choice(wp, g, lx + lw + 2, y + 3 + n, *key, label, n == 0);
            if self.focus.is(n + 1) {
                dlg::label(g, lx + lw + 5, y + 3 + n, label, true);
            }
        }
        dlg::button(wp, g, x + w - 11, y + h - 2, "Close", self.focus.is(CLOSE_AT), Input::Func(Func::Cancel));
        g.cursor = Some(match self.focus.at {
            0 => (lx + 2, y + 3 + k - top),
            CLOSE_AT => (x + w - 10, y + h - 2),
            n => (lx + lw + 5, y + 2 + n),
        });
        if let Some(s) = &self.search {
            let c = g.text(x + 3, y + h - 2, "Name Search: ", dlg::BOX);
            g.cursor = Some((g.text(c, y + h - 2, s, dlg::BOX), y + h - 2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn enter(wp: &mut Wp) {
        wp.input(Input::Func(Func::Enter));
    }

    #[test]
    fn builtin_schemes_and_the_box_colours() {
        for (_, k) in BUILTIN {
            let c = builtin(k).unwrap();
            assert!(c.items.iter().all(|i| i.is_some()), "{k}");
        }
        assert_eq!(builtin("her").unwrap().theme().normal, Theme::hers().normal);
        assert_eq!(builtin("wp").unwrap().theme().attr, Theme::wp_blue().attr);
        assert_eq!(builtin("light").unwrap().theme().normal, Style::new(pal::BLACK, pal::WHITE));
        // the standard boxes for the three of 5.1, and a scheme's own
        let mut s = Settings::default();
        assert_eq!(boxes(&s), dlg::STANDARD);
        s.colors = "contrast".into();
        load_active(&mut s);
        assert_eq!(boxes(&s)[0], (15, 0));
        // the place-holder colours of the box styles become the scheme's
        dlg::set_boxes(dlg::STANDARD);
        assert_eq!(dlg::resolve_style(dlg::BOX), Style::new(pal::BLACK, pal::LGRAY));
        assert_eq!(dlg::resolve_style(dlg::SEL), Style::new(pal::WHITE, pal::RED));
        assert_eq!(dlg::resolve_style(dlg::BTN), Style::new(pal::LGRAY, pal::BLUE));
        assert_eq!(dlg::resolve(pal::CYAN), pal::CYAN);
        dlg::set_boxes(boxes(&s));
        assert_eq!(dlg::resolve_style(dlg::BOX), Style::new(pal::WHITE, pal::BLACK));
        dlg::set_boxes(dlg::STANDARD);
        // box colours in settings.txt
        let mut c = Custom::default();
        assert!(c.load_kv("box_selected", "14,1") && !c.load_kv("box_nonsense", "1,2"));
        assert_eq!(c.box_pairs()[2], (14, 1));
        assert!(c.save_kv().contains("\nbox_selected=14,1\n") || c.save_kv().starts_with("box_selected=14,1\n"), "{}", c.save_kv());
        let s = Settings::parse("colors=custom\nbox_text=15,1\n");
        assert_eq!(boxes(&s)[0], (15, 1));
    }

    #[test]
    fn the_list_of_6_2_has_a_focus() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        crate::dlg::set(true);
        wp.settings.colors = "her".into();
        wp.apply_doc_theme();
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "222");
        let bg = |wp: &Wp, w: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let s = screen(wp);
            let (row, l) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
            g.cells[row * g.cols + l[..l.find(w).unwrap()].chars().count() + 1].bg
        };
        // Tab, Tab: 2 Create; Enter asks for the name
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, "Create..."), dlg::SEL.bg);
        enter(&mut wp);
        assert!(screen(&wp).contains("═ Color Scheme ═"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Cancel));
        // Shift-Tab to the list (its arrows its own), Down, Shift-Tab: Close
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::MarRel));
        assert_eq!(bg(&wp, " Close "), dlg::SEL.bg);
        enter(&mut wp);
        assert!(!screen(&wp).contains("═ Color Schemes ═") && wp.settings.colors == "her", "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn the_list_of_6_2_select_create_edit_copy_delete() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for n in ["Sea Test", "Sea Test 2", "Light (own)"] {
            let _ = std::fs::remove_file(file(n));
        }
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        crate::dlg::set(true);
        wp.settings.colors = "her".into();
        wp.apply_doc_theme();
        // Setup, 2 Display, 2 Text Mode Screen Type/Colors, 2 Color Schemes
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "222");
        let s = screen(&wp);
        for w in ["═ Color Schemes ═", "[Standard colours]", "[Classic blue]", "[High Contrast]", "[Custom]", "1.→Select", "2. Create...", "3. Edit...", "4. Delete", "5. Copy...", "N. Name Search", " Close "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // Name Search, then Select: High Contrast, and its box colours
        keys(&mut wp, "nhi");
        enter(&mut wp);
        keys(&mut wp, "1");
        assert_eq!(wp.settings.colors, "contrast");
        assert_eq!(wp.theme.normal, Style::new(pal::WHITE, pal::BLACK));
        assert_eq!(dlg::resolve_style(dlg::BOX), Style::new(pal::WHITE, pal::BLACK));
        // the setting is kept: a new start has the same scheme
        let l = Settings::parse(&wp.settings.text());
        assert_eq!((l.colors.as_str(), l.scheme.box_pairs()[0]), ("contrast", (15, 0)));
        // Create: a copy of the scheme in use, then its editor
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("═ Color Schemes ═"));
        keys(&mut wp, "2Sea Test");
        enter(&mut wp);
        assert_eq!(wp.settings.colors, "scheme:Sea Test");
        let s = screen(&wp);
        assert!(s.contains("═ Edit Text Screen Colors ═") && s.contains("[Sea Test]"), "{s}");
        // Menus & Dialogs: the text of the boxes yellow on blue
        keys(&mut wp, "24");
        wp.input(Input::Func(Func::Left));
        wp.input(Input::Func(Func::Down));
        enter(&mut wp);
        assert_eq!(wp.settings.scheme.box_pairs()[0], (14, 1));
        assert_eq!(load("Sea Test").unwrap().box_pairs()[0], (14, 1));
        assert_eq!(dlg::resolve_style(dlg::BOX), Style::new(pal::YELLOW, pal::BLUE));
        assert_eq!(wp.theme.normal, Style::new(pal::WHITE, pal::BLACK));
        wp.input(Input::Func(Func::Exit));
        // a new name that is there already, or wrong, is refused
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "222");
        keys(&mut wp, "2sea test");
        enter(&mut wp);
        assert_eq!(wp.settings.colors, "scheme:Sea Test");
        assert!(!screen(&wp).contains("Edit Text Screen Colors"));
        // Copy, then Delete the copy
        keys(&mut wp, "5");
        enter(&mut wp);
        assert!(own().contains(&"Sea Test 2".to_string()), "{:?}", own());
        keys(&mut wp, "nsea test 2");
        enter(&mut wp);
        keys(&mut wp, "4y");
        assert!(!own().contains(&"Sea Test 2".to_string()));
        // a built-in scheme cannot be deleted; Edit makes a copy of it
        wp.input(Input::Func(Func::Home));
        keys(&mut wp, "4");
        assert!(file("Sea Test").exists());
        keys(&mut wp, "nlight");
        enter(&mut wp);
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("Light (own)"), "{}", screen(&wp));
        enter(&mut wp);
        assert_eq!(wp.settings.colors, "scheme:Light (own)");
        assert_eq!(wp.theme.normal, Style::new(pal::BLACK, pal::WHITE));
        wp.input(Input::Func(Func::Exit));
        // deleting the scheme in use goes back to the standard colours
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "222");
        keys(&mut wp, "4y");
        assert_eq!(wp.settings.colors, "her");
        assert_eq!(dlg::resolve_style(dlg::BOX), Style::new(pal::BLACK, pal::LGRAY));
        wp.input(Input::Func(Func::Exit));
        let _ = std::fs::remove_file(file("Sea Test"));
        crate::setup::change(&mut wp, |s| s.interface = "51".into());
        crate::dlg::set(false);
    }

    #[test]
    fn the_list_in_the_5_1_interface_is_an_extra_of_colors() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        wp.settings.colors = "her".into();
        wp.apply_doc_theme();
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "21");
        assert!(screen(&wp).contains("Color Schemes"), "{}", screen(&wp));
        keys(&mut wp, "5");
        let s = screen(&wp);
        assert!(s.starts_with("Setup: Color Schemes") && s.contains("*Standard colours") && s.contains("Amber") && s.contains("1 Select; 2 Create; 3 Edit; 4 Delete; 5 Copy; N Name Search: 1"), "{s}");
        wp.input(Input::Func(Func::Down));
        enter(&mut wp);
        assert_eq!(wp.settings.colors, "wp");
        wp.input(Input::Func(Func::Exit));
        // hidden with the extras
        crate::dlg::set_extras(false);
        wp.input(Input::Func(Func::Setup));
        keys(&mut wp, "21");
        assert!(!screen(&wp).contains("Color Schemes"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Exit));
        crate::dlg::set_extras(true);
        crate::setup::change(&mut wp, |s| s.colors = "her".into());
    }
}
