//! Font Setup (6.2: Shift-F1 in the Font box; 5.1: Ctrl-F8, 6 Other,
//! T): the initial font of all new documents, the fonts the font lists
//! show, and the size ratios of Fine … Extra Large and Super/Subscript.

use crate::doc::{Attr, AttrSet, FontSpec};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::menus::{Edit, Form, Item};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::Cell;
use std::rc::Rc;

/// Fine, Small, Large, Very Large, Extra Large, Super/Subscript (% of the font).
pub const RATIOS: [u32; 6] = [60, 80, 120, 150, 200, 60];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setup {
    pub ratios: [u32; 6],
    /// The initial font of new documents (None: the program's standard).
    pub initial: Option<FontSpec>,
    /// Fonts the font lists leave out.
    pub hidden: Vec<String>,
    /// The Color Printing Palette in use ("" = the standard one).
    pub palette: String,
    /// The palette editor shows hue, lightness and saturation.
    pub hls: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Setup { ratios: RATIOS, initial: None, hidden: vec![], palette: String::new(), hls: false }
    }
}

impl Setup {
    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        match k {
            "size_ratios" => {
                for (r, x) in self.ratios.iter_mut().zip(v.split(',')) {
                    if let Ok(n) = x.trim().parse::<u32>() {
                        *r = n.clamp(10, 500);
                    }
                }
            }
            "initial_font" => {
                self.initial = v.rsplit_once(';').and_then(|(n, s)| Some(FontSpec { name: n.trim().to_string(), size_cpt: s.trim().parse().ok().filter(|s| (100..=99_900).contains(s))? })).filter(|f| !f.name.is_empty())
            }
            "hidden_fonts" => self.hidden = v.split('|').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            "color_palette" => self.palette = v.to_string(),
            "palette_units" => self.hls = v == "hls",
            _ => return false,
        }
        true
    }

    /// Only what differs from the standard is written.
    pub fn save_kv(&self) -> String {
        let mut t = String::new();
        if self.ratios != RATIOS {
            t.push_str(&format!("size_ratios={}\n", self.ratios.map(|r| r.to_string()).join(",")));
        }
        if let Some(f) = &self.initial {
            t.push_str(&format!("initial_font={};{}\n", f.name, f.size_cpt));
        }
        if !self.hidden.is_empty() {
            t.push_str(&format!("hidden_fonts={}\n", self.hidden.join("|")));
        }
        if !self.palette.is_empty() {
            t.push_str(&format!("color_palette={}\n", self.palette));
        }
        if self.hls {
            t.push_str("palette_units=hls\n");
        }
        t
    }

    /// The initial font of a new document.
    pub fn new_doc_font(&self) -> FontSpec {
        self.initial.clone().unwrap_or_else(FontSpec::default_font)
    }

    pub fn is_hidden(&self, family: &str) -> bool {
        self.hidden.iter().any(|h| h.eq_ignore_ascii_case(family))
    }
}

thread_local! {
    static RATIO: Cell<[u32; 6]> = const { Cell::new(RATIOS) };
    static HIDDEN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// `Settings::apply`; true when the size ratios changed (the documents
/// are then laid out anew).
pub fn apply(s: &Setup) -> bool {
    HIDDEN.with(|h| *h.borrow_mut() = s.hidden.clone());
    RATIO.with(|r| r.replace(s.ratios)) != s.ratios
}

/// The size of text with `attrs` in a font of `base` (centipoints): the
/// size ratios of Font Setup.  The screen, print and PDF use it.
pub fn scaled(attrs: AttrSet, base: u32) -> u32 {
    let r = RATIO.with(|r| r.get());
    let pct = [Attr::Fine, Attr::Small, Attr::Large, Attr::VeryLarge, Attr::ExtraLarge]
        .iter()
        .zip(r)
        .rev()
        .find(|(a, _)| attrs.has(**a))
        .map_or(100, |(_, p)| p);
    let pct = if attrs.has(Attr::Superscript) || attrs.has(Attr::Subscript) { pct * r[5] / 100 } else { pct };
    base * pct / 100
}

/// The families of `all` the font lists show: those not hidden, and the
/// one in use.
pub fn visible(all: Vec<String>, current: &str) -> Vec<String> {
    HIDDEN.with(|h| {
        let h = h.borrow();
        all.into_iter().filter(|f| f.eq_ignore_ascii_case(current) || !h.iter().any(|x| x.eq_ignore_ascii_case(f))).collect()
    })
}

// ============================================================= screens

fn item(key: char, labels: Vec<&'static str>, value: impl Fn(&Wp) -> Vec<String> + 'static, edit: Edit) -> Item {
    Item { key, labels, value: Rc::new(value), edit }
}

fn font_text(f: &FontSpec) -> String {
    format!("{} {}pt", f.name, f.size_cpt as f64 / 100.0)
}

/// The list of fonts that sets the initial font of all new documents.
pub fn all_new_list(wp: &Wp) -> Box<dyn Screen> {
    let mut l = crate::fonts::FontList::new(wp.settings.font.new_doc_font());
    l.all_new = true;
    Box::new(l)
}

fn doc_list(wp: &Wp) -> Box<dyn Screen> {
    let mut l = crate::fonts::FontList::new(wp.ed_ref().doc.init.font.clone());
    l.set_initial = true;
    Box::new(l)
}

/// Select Initial Font: for the current document or for all new ones.
pub fn initial_font(_wp: &Wp) -> Box<dyn Screen> {
    let items = vec![
        item('1', vec!["~Current Document Only"], |wp| vec![font_text(&wp.ed_ref().doc.init.font)], Edit::Sub(Rc::new(|wp| doc_list(wp)))),
        item('2', vec!["All ~New Documents"], |wp| vec![font_text(&wp.settings.font.new_doc_font())], Edit::Sub(Rc::new(|wp| all_new_list(wp)))),
        item(
            '3',
            vec!["~Standard Font for New Documents"],
            |wp| vec![if wp.settings.font.initial.is_none() { "Yes".into() } else { "No".into() }],
            Edit::YesNo(Rc::new(|wp, y| {
                if y {
                    crate::setup::change(wp, |s| s.font.initial = None);
                }
            })),
        ),
    ];
    let mut f = Form::new(if crate::dlg::on() { "Initial Font" } else { "Font: Initial Font" }, items);
    f.footer = "A document's own initial font comes first; files you open keep theirs.".into();
    f
}

/// Font Setup.  6.2: 1 Select Initial Font, 2 Select Graphics Fonts,
/// R Size Ratios, C Color Printing Palette; 5.1: 1 to 4.
pub fn screen() -> Box<dyn Screen> {
    let six = crate::dlg::on();
    let ratios = item(
        if six { 'R' } else { '3' },
        vec!["Size ~Ratios  Fine", "              Small", "              Large", "              Very Large", "              Extra Large", "              Super/Subscript"],
        |wp| wp.settings.font.ratios.iter().map(|r| r.to_string()).collect(),
        Edit::Fields(Rc::new(|wp, v| {
            let mut r = wp.settings.font.ratios;
            for (k, x) in v.iter().enumerate().take(6) {
                match x.trim().trim_end_matches('%').trim().parse::<u32>() {
                    Ok(n) if (10..=500).contains(&n) => r[k] = n,
                    _ => wp.flash("ERROR: a percentage from 10 to 500"),
                }
            }
            crate::setup::change(wp, |s| s.font.ratios = r);
        })),
    );
    let items = vec![
        item(
            '1',
            vec![if six { "Select Initial ~Font..." } else { "~Initial Font (all new documents)" }],
            |wp| vec![font_text(&wp.settings.font.new_doc_font())],
            Edit::Sub(Rc::new(|wp| if crate::dlg::on() { initial_font(wp) } else { all_new_list(wp) })),
        ),
        item(
            '2',
            vec![if six { "Select ~Graphics Fonts..." } else { "~Fonts in the Lists" }],
            |wp| {
                let n = wp.settings.font.hidden.len();
                vec![if n == 0 { "All shown".into() } else { format!("{n} hidden") }]
            },
            Edit::Sub(Rc::new(|wp| Box::new(FontFilter::new(wp, crate::fonts::families())))),
        ),
        ratios,
        item(
            if six { 'C' } else { '4' },
            vec![if six { "~Color Printing Palette..." } else { "~Color Printing Palette" }],
            |wp| vec![crate::palette::name_shown(&wp.settings.font.palette)],
            Edit::Sub(Rc::new(|_| crate::palette::list())),
        ),
    ];
    let mut f = Form::new(if six { "Font Setup" } else { "Font: Setup" }, items);
    f.footer = "Ratios: % of the point size. The system picks bold and italic faces.".into();
    f
}

// ======================================================= lists of names

/// Rows of a list in a box (6.2) or on the full screen (5.1).
pub fn list_rows(g_rows: usize) -> usize {
    if crate::dlg::on() { g_rows.saturating_sub(10).clamp(3, 14) } else { g_rows.saturating_sub(5).max(3) }
}

/// The focus of a list box of `draw_list_focus` (6.2 interface): the list (0),
/// the choices (1 …), Close.  Tab and Shift-Tab go round; away from the
/// list the arrows move it too.  None: not a key of the focus; an empty
/// list: the focus moved; else the keys that Enter or Space on a choice
/// (or Close) stand for.
pub fn focus_key(focus: &mut crate::dlg::Focus, i: &Input, choices: &[(char, &str)], searching: bool) -> Option<Vec<Input>> {
    use crate::dlg;
    if !dlg::on() || searching {
        return None;
    }
    let n = choices.len() + 2;
    let at = focus.at;
    if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || at != 0 && dlg::focus_step(i).is_some() {
        focus.key(i, n);
        return Some(vec![]);
    }
    if at == 0 || !matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
        return None;
    }
    Some(match choices.get(at - 1) {
        // (Home,* : Home, then *)
        Some(('H', l)) if l.starts_with("Home,") => vec![Input::Func(Func::Home), Input::Char('*')],
        Some((k, _)) => vec![Input::Char(k.to_ascii_lowercase())],
        None => vec![Input::Func(Func::Exit)],
    })
}

/// A list of `rows` with `sel` chosen: in 6.2 a box with the list on the
/// left and the `choices` on the right; in 5.1 the whole screen with the
/// `choices` on the last line.  `info` stands under the list.  `focus`:
/// the place with the focus in the box of 6.2 (`focus_key`).
#[allow(clippy::too_many_arguments)]
pub fn draw_list_focus(wp: &Wp, g: &mut Grid, title: &str, head: &str, rows: &[String], sel: usize, top: usize, choices: &[(char, &str)], info: &str, search: Option<&str>, focus: crate::dlg::Focus) {
    let vis = list_rows(g.rows);
    if crate::dlg::on() {
        use crate::dlg::{self, BOX, MN, SEL};
        let w = 76.min(g.cols);
        let h = vis + 7;
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        let lw = w.saturating_sub(28);
        dlg::inner(g, x + 2, y + 1, lw, vis + 2, head);
        for (r, row) in rows.iter().enumerate().skip(top).take(vis) {
            let ry = y + 2 + r - top;
            let t: String = format!(" {row}").chars().take(lw.saturating_sub(2)).collect();
            g.fill_row(ry, x + 3, x + lw + 1, ' ', if r == sel { SEL } else { BOX });
            g.text(x + 3, ry, &t, if r == sel { SEL } else { BOX });
            wp.hit(ry, x + 3, x + lw + 1, HitAction::Select(r));
        }
        for (k, (key, l)) in choices.iter().enumerate() {
            dlg::choice_focus(wp, g, x + lw + 4, y + 2 + k, *key, l, k == 0, focus.is(k + 1));
        }
        let iy = y + vis + 3;
        match search {
            Some(s) => {
                let c = g.text(x + 3, iy, "Name Search: ", BOX);
                let e = g.text(c, iy, s, MN);
                g.cursor = Some((e, iy));
            }
            None => {
                g.text(x + 3, iy, &info.chars().take(w.saturating_sub(6)).collect::<String>(), BOX);
                g.cursor = Some((x + 3, y + 2 + sel.saturating_sub(top).min(vis - 1)));
            }
        }
        let close = choices.len() + 1;
        dlg::button(wp, g, x + w - 11, y + h - 2, "Close", focus.is(close), Input::Func(Func::Exit));
        if search.is_none() && focus.at > 0 {
            g.cursor = Some(if focus.at == close { (x + w - 10, y + h - 2) } else { (x + lw + 7, y + 1 + focus.at) });
        }
    } else {
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, title, wp.theme.bold);
        g.text(2, 1, head.replace('~', "").as_str(), st);
        for (r, row) in rows.iter().enumerate().skip(top).take(vis) {
            let ry = 2 + r - top;
            g.text(1, ry, row, if r == sel { wp.theme.block } else { st });
            wp.hit(ry, 0, g.cols, HitAction::Select(r));
        }
        let fr = g.rows - 1;
        let line = choices.iter().map(|(k, l)| format!("{k} {}", l.trim_end_matches("..."))).collect::<Vec<_>>().join("; ");
        // a menu line too long for the screen goes on two lines
        let (first, last) = match line.char_indices().filter(|(k, _)| line[*k..].starts_with("; ") && *k + 4 < g.cols).map(|(k, _)| k).last() {
            Some(k) if dlg_len(&line) + 3 > g.cols => (Some(line[..k + 1].to_string()), line[k + 2..].to_string()),
            _ => (None, line.clone()),
        };
        g.text(0, fr - 1 - usize::from(first.is_some()), info, st);
        match search {
            Some(s) => {
                let e = g.text(0, fr, &format!("(Name Search; Enter or arrows to Exit) {s}"), st);
                g.cursor = Some((e, fr));
            }
            None => {
                if let Some(f) = &first {
                    g.text_menu(0, fr - 1, f, st, wp.theme.bold);
                }
                let c = g.text_menu(0, fr, &format!("{last}: "), st, wp.theme.bold);
                let c = g.text(c, fr, "0", wp.strong());
                g.cursor = Some((c - 1, fr));
            }
        }
    }
}

fn dlg_len(s: &str) -> usize {
    crate::dlg::width(s)
}

/// Give `keys` to `s` one after the other (what a choice with the focus
/// stands for); stops at the first that does more than keep the screen.
pub fn feed(s: &mut dyn Screen, wp: &mut Wp, keys: Vec<Input>) -> Outcome {
    for k in keys {
        match s.input(wp, &k) {
            Outcome::Keep => {}
            o => return o,
        }
    }
    Outcome::Keep
}

/// The moves common to the lists: arrows, pages, Home/End; Name Search
/// while `search` is open.  True when the key was used.
pub fn list_keys(i: &Input, n: usize, vis: usize, sel: &mut usize, top: &mut usize, search: &mut Option<String>, names: &[String]) -> bool {
    let n = n.max(1);
    let mut used = true;
    if let Some(s) = search {
        match i {
            Input::Char(c) => {
                s.push(*c);
                let p = s.to_lowercase();
                if let Some(k) = names.iter().position(|x| x.to_lowercase().starts_with(&p)) {
                    *sel = k;
                }
            }
            Input::Func(Func::Backspace) => {
                s.pop();
            }
            _ => *search = None,
        }
    } else {
        match i {
            Input::Func(Func::Down) => *sel = (*sel + 1).min(n - 1),
            Input::Func(Func::Up) => *sel = sel.saturating_sub(1),
            Input::Func(Func::PgDn | Func::ScreenDown) => *sel = (*sel + vis).min(n - 1),
            Input::Func(Func::PgUp | Func::ScreenUp) => *sel = sel.saturating_sub(vis),
            Input::Func(Func::End) => *sel = n - 1,
            Input::Func(Func::SearchFwd) | Input::Char('n' | 'N') => *search = Some(String::new()),
            _ => used = false,
        }
    }
    if *sel < *top {
        *top = *sel;
    } else if *sel >= *top + vis {
        *top = *sel + 1 - vis;
    }
    used
}

// ================================================ Select Graphics Fonts

/// The fonts of the system, marked (*) when the font lists show them.
pub struct FontFilter {
    names: Vec<String>,
    shown: Vec<bool>,
    sel: usize,
    top: usize,
    search: Option<String>,
    home: bool,
    focus: crate::dlg::Focus,
}

const FILTER_KEYS: [(char, &str); 3] = [('*', "(Un)mark Font"), ('N', "~Name Search"), ('H', "Home,* (Un)mark All")];

impl FontFilter {
    pub fn new(wp: &Wp, names: Vec<String>) -> FontFilter {
        let shown = names.iter().map(|n| !wp.settings.font.is_hidden(n)).collect();
        FontFilter { names, shown, sel: 0, top: 0, search: None, home: false, focus: crate::dlg::Focus::new(0) }
    }

    fn save(&self, wp: &mut Wp) {
        let hidden: Vec<String> = self.names.iter().zip(&self.shown).filter(|(_, s)| !**s).map(|(n, _)| n.clone()).collect();
        if hidden != wp.settings.font.hidden {
            crate::setup::change(wp, |s| s.font.hidden = hidden);
        }
    }
}

impl Screen for FontFilter {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.names.len().saturating_sub(1));
        if double { self.input(wp, &Input::Char('*')) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(keys) = focus_key(&mut self.focus, i, &FILTER_KEYS, self.search.is_some()) {
            return feed(self, wp, keys);
        }
        let home = std::mem::take(&mut self.home);
        if self.search.is_none() {
            match i {
                Input::Char('*' | ' ') if home => {
                    let all = !self.shown.iter().all(|s| *s);
                    self.shown.iter_mut().for_each(|s| *s = all);
                    return Outcome::Keep;
                }
                Input::Char('*' | ' ') => {
                    if let Some(s) = self.shown.get_mut(self.sel) {
                        *s = !*s;
                    }
                    self.sel = (self.sel + 1).min(self.names.len().saturating_sub(1));
                }
                Input::Func(Func::Home) => {
                    self.home = true;
                    return Outcome::Keep;
                }
                Input::Char('h' | 'H') => {
                    self.home = true;
                    return Outcome::Keep;
                }
                Input::Func(Func::Enter | Func::Exit) => {
                    self.save(wp);
                    return Outcome::Close;
                }
                Input::Func(Func::Cancel | Func::Esc) | Input::Char('0') => return Outcome::Close,
                _ => {}
            }
        }
        let vis = list_rows(wp.rows);
        list_keys(i, self.names.len(), vis, &mut self.sel, &mut self.top, &mut self.search, &self.names);
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let rows: Vec<String> = self.names.iter().zip(&self.shown).map(|(n, s)| format!("{} {n}", if *s { '*' } else { ' ' })).collect();
        let n = self.shown.iter().filter(|s| !**s).count();
        let info = if self.names.is_empty() { "No TrueType/OpenType fonts were found.".to_string() } else { format!("* = in the font lists ({n} hidden; documents keep using hidden fonts)") };
        let title = if crate::dlg::on() { "Select Graphics Fonts" } else { "Font: Fonts in the Lists" };
        let choices: &[(char, &str)] = if crate::dlg::on() { &FILTER_KEYS } else { &[('*', "(Un)mark"), ('N', "~Name Search"), ('H', "~Home,* (Un)mark All")] };
        draw_list_focus(wp, g, title, "System Fonts", &rows, self.sel, self.top, choices, &info, self.search.as_deref(), self.focus);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Code, Document, El};
    use crate::keys::Input;
    use crate::layout::{MonoMetrics, layout};
    use crate::settings::Settings;

    fn set(a: &[Attr]) -> AttrSet {
        let mut s = AttrSet::default();
        for x in a {
            s.set(*x, true);
        }
        s
    }

    fn text(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    #[test]
    fn standard_ratios_are_the_old_factors() {
        apply(&Setup::default());
        assert_eq!(scaled(set(&[]), 1200), 1200);
        assert_eq!(scaled(set(&[Attr::Fine]), 1000), 600);
        assert_eq!(scaled(set(&[Attr::Small]), 1000), 800);
        assert_eq!(scaled(set(&[Attr::Large]), 1000), 1200);
        assert_eq!(scaled(set(&[Attr::VeryLarge]), 1000), 1500);
        assert_eq!(scaled(set(&[Attr::ExtraLarge]), 1000), 2000);
        assert_eq!(scaled(set(&[Attr::Superscript]), 1000), 600);
        assert_eq!(scaled(set(&[Attr::Large, Attr::Subscript]), 1000), 720);
        // the largest size wins, as before
        assert_eq!(scaled(set(&[Attr::Fine, Attr::ExtraLarge]), 1000), 2000);
    }

    #[test]
    fn own_ratios_change_screen_and_print() {
        let mut d = Document::from_text("ab");
        d.els.insert(0, El::Code(Code::AttrOn(Attr::ExtraLarge)));
        d.els.push(El::Code(Code::AttrOff(Attr::ExtraLarge)));
        let m = MonoMetrics;
        let size = |d: &Document| {
            let l = layout(d, &m);
            let p = crate::page::build_pages(d, &l, &m);
            (p[0].runs[0].size_cpt, l.lines[0].height)
        };
        apply(&Setup::default());
        let (std_size, std_h) = size(&d);
        assert_eq!(std_size, 2400);
        let s = Setup { ratios: [50, 70, 110, 130, 300, 50], ..Setup::default() };
        assert!(apply(&s));
        assert!(!apply(&s));
        let (own, h) = size(&d);
        assert_eq!(own, 3600);
        assert!(h > std_h, "{h} {std_h}");
        apply(&Setup::default());
    }

    #[test]
    fn the_settings_survive_the_file() {
        let mut s = Settings::default();
        assert!(s.font.save_kv().is_empty());
        s.font = Setup { ratios: [55, 80, 125, 150, 200, 65], initial: Some(FontSpec { name: "Arial".into(), size_cpt: 1100 }), hidden: vec!["Wingdings".into(), "Symbol".into()], palette: "Mine".into(), hls: true };
        let t = Settings::parse(&s.text());
        assert_eq!(t.font, s.font);
        let mut f = Setup::default();
        assert!(f.load_kv("size_ratios", "5,x,900") && f.ratios == [10, 80, 500, 150, 200, 60]);
        assert!(f.load_kv("initial_font", "Arial;0") && f.initial.is_none());
        assert!(!f.load_kv("colors", "x"));
    }

    #[test]
    fn hidden_fonts_leave_the_lists_but_not_the_document() {
        let s = Setup { hidden: vec!["wingdings".into(), "Arial".into()], ..Setup::default() };
        apply(&s);
        let all = vec!["Arial".to_string(), "Courier New".into(), "Wingdings".into()];
        assert_eq!(visible(all.clone(), "Courier New"), ["Courier New"]);
        assert_eq!(visible(all, "Arial"), ["Arial", "Courier New"]);
        apply(&Setup::default());
    }

    #[test]
    fn the_filter_marks_and_saves() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for six in [false, true] {
            crate::dlg::set(six);
            let mut wp = Wp::new(80, 25);
            if six {
                wp.settings.interface = "62".into();
            }
            let names = vec!["Arial".to_string(), "Courier New".into(), "Times New Roman".into(), "Wingdings".into()];
            wp.push(Box::new(FontFilter::new(&wp, names.clone())));
            let t = text(&wp);
            assert!(t.contains("* Wingdings") && t.contains(if six { "Select Graphics Fonts" } else { "Font: Fonts in the Lists" }), "{t}");
            assert_eq!(t.contains('╔'), six, "{t}");
            // Name Search to W, unmark it; Home,* unmarks all, again marks all
            keys(&mut wp, "nw");
            wp.input(Input::Func(Func::Enter));
            keys(&mut wp, "*");
            assert!(text(&wp).contains("  Wingdings"), "{}", text(&wp));
            // Home,*: all marked when one was not, else none
            wp.input(Input::Func(Func::Home));
            keys(&mut wp, "*");
            assert!(text(&wp).contains("* Wingdings"));
            wp.input(Input::Func(Func::Home));
            keys(&mut wp, "*");
            assert!(!text(&wp).contains("* Arial"));
            wp.input(Input::Func(Func::Home));
            keys(&mut wp, "*");
            wp.input(Input::Func(Func::Up));
            wp.input(Input::Func(Func::Up));
            keys(&mut wp, "*");
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens());
            assert_eq!(wp.settings.font.hidden, ["Courier New"]);
            assert_eq!(visible(names, "Arial"), ["Arial", "Times New Roman", "Wingdings"]);
            // Esc keeps what was
            wp.push(Box::new(FontFilter::new(&wp, vec!["Courier New".into()])));
            keys(&mut wp, "*");
            wp.input(Input::Func(Func::Cancel));
            assert_eq!(wp.settings.font.hidden, ["Courier New"]);
            crate::setup::change(&mut wp, |s| s.font = Setup::default());
        }
        crate::dlg::set(false);
    }

    #[test]
    fn new_documents_start_in_the_initial_font() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let arial = FontSpec { name: "Arial".into(), size_cpt: 1100 };
        crate::setup::change(&mut wp, |s| s.font.initial = Some(arial.clone()));
        // the empty document takes it at once, a new one too
        assert_eq!(wp.ed_ref().doc.init.font, arial);
        assert_eq!(wp.fresh_editor().doc.init.font, arial);
        // a document with its own text keeps its font
        keys(&mut wp, "x");
        crate::setup::change(&mut wp, |s| s.font.initial = Some(FontSpec { name: "Times New Roman".into(), size_cpt: 1300 }));
        assert_eq!(wp.ed_ref().doc.init.font, arial);
        assert_eq!(wp.fresh_editor().doc.init.font.size_cpt, 1300);
        // a file read keeps its own
        let d = crate::docx::read_docx(&crate::docx::write_docx(&Document::from_text("y")).unwrap()).unwrap();
        assert_eq!(d.init.font, FontSpec::default_font());
        crate::setup::change(&mut wp, |s| s.font = Setup::default());
        assert_eq!(wp.fresh_editor().doc.init.font, FontSpec::default_font());
    }

    #[test]
    fn font_setup_in_both_interfaces() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for six in [false, true] {
            crate::dlg::set(six);
            let mut wp = Wp::new(80, 25);
            if six {
                wp.settings.interface = "62".into();
            }
            wp.push(screen());
            let t = text(&wp);
            let want: &[&str] = if six {
                &["Font Setup", "1. Select Initial Font...", "2. Select Graphics Fonts...", "R. Size Ratios", "C. Color Printing Palette..."]
            } else {
                &["Font: Setup", "1 - Initial Font", "2 - Fonts in the Lists", "3 - Size Ratios", "4 - Color Printing Palette"]
            };
            for w in want {
                assert!(t.contains(w), "{w} in\n{t}");
            }
            assert!(t.contains("Extra Large") && t.contains("200"), "{t}");
            // the ratios: Fine 50, Small kept, …
            keys(&mut wp, if six { "r50" } else { "350" });
            for _ in 0..6 {
                wp.input(Input::Func(Func::Enter));
            }
            assert_eq!(wp.settings.font.ratios, [50, 80, 120, 150, 200, 60]);
            assert_eq!(scaled(set(&[Attr::Fine]), 1000), 500);
            crate::setup::change(&mut wp, |s| s.font = Setup::default());
            assert_eq!(scaled(set(&[Attr::Fine]), 1000), 600);
        }
        crate::dlg::set(false);
    }

    #[test]
    fn select_initial_font_for_all_new_documents() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let Some(fam) = crate::fonts::families().into_iter().next() else { return };
        // (the list also names the current font when it is not installed here, in its
        // place by the alphabet: where Courier New is missing it can be the first)
        let cur = FontSpec::default_font().name;
        let there = crate::fonts::families().iter().any(|n| n.eq_ignore_ascii_case(&cur));
        let fam = if !there && cur.to_lowercase() < fam.to_lowercase() { cur } else { fam };
        for six in [false, true] {
            crate::dlg::set(six);
            let mut wp = Wp::new(80, 25);
            if six {
                wp.settings.interface = "62".into();
            }
            keys(&mut wp, "text");
            wp.push(screen());
            // 6.2: 1 Select Initial Font, 2 All New Documents; 5.1: 1 at once
            keys(&mut wp, if six { "12" } else { "1" });
            assert!(text(&wp).contains("Initial Font (all new documents)"), "{}", text(&wp));
            wp.input(Input::Func(Func::Home));
            for _ in 0..400 {
                wp.input(Input::Func(Func::Up));
            }
            keys(&mut wp, "1");
            // (5.1 puts the cursor on the first digit: End, then Backspace)
            wp.input(Input::Func(Func::End));
            wp.input(Input::Func(Func::Backspace));
            wp.input(Input::Func(Func::Backspace));
            keys(&mut wp, "9");
            wp.input(Input::Func(Func::Enter));
            assert_eq!(wp.settings.font.initial, Some(FontSpec { name: fam.clone(), size_cpt: 900 }));
            assert_eq!(wp.ed_ref().doc.init.font, FontSpec::default_font());
            assert_eq!(wp.fresh_editor().doc.init.font.name, fam);
            crate::setup::change(&mut wp, |s| s.font = Setup::default());
        }
        crate::dlg::set(false);
    }
}
