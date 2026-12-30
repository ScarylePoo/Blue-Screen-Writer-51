//! Setup: Display → Colors — the custom colour set and its editor, modelled
//! on WP 5.1's "Setup: Colors" screen.  The set lives in settings.txt as
//! readable lines (`color_bold=15,1`, `palette_1=#000080`), so it can be
//! copied to another computer.

use crate::doc::{Attr, AttrSet};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::{MenuLine, Prompt};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Theme, Wp};

#[path = "colors62.rs"]
mod colors62;

/// What a row of the Setup: Colors screen gives its colours to.
#[derive(Clone, Copy)]
enum What {
    Normal,
    Block,
    Attr(Attr),
    BoldUnderline,
    Other,
    Code,
    CodeCursor,
}

pub(crate) const N: usize = 22;
/// The parts of the dialog boxes (6.2: Colors To Edit, Menus & Dialogs):
/// name on the screen and key in settings.txt (after `box_`).
pub(crate) const NB: usize = 5;
pub(crate) const BOX_ITEMS: [(&str, &str); NB] = [("Dialog Text", "text"), ("Titles & Letters", "letters"), ("Selected Button", "selected"), ("Other Buttons", "buttons"), ("Shadow", "shadow")];

/// The rows: name on the screen, key in settings.txt (after `color_`), what.
const ITEMS: [(&str, &str, What); N] = [
    ("Normal", "normal", What::Normal),
    ("Blocked", "block", What::Block),
    ("Underline", "underline", What::Attr(Attr::Underline)),
    ("Strikeout", "strikeout", What::Attr(Attr::Strikeout)),
    ("Bold", "bold", What::Attr(Attr::Bold)),
    ("Double Underline", "double_underline", What::Attr(Attr::DblUnderline)),
    ("Redline", "redline", What::Attr(Attr::Redline)),
    ("Shadow", "shadow", What::Attr(Attr::Shadow)),
    ("Italics", "italics", What::Attr(Attr::Italic)),
    ("Small Caps", "small_caps", What::Attr(Attr::SmallCaps)),
    ("Outline", "outline", What::Attr(Attr::Outline)),
    ("Subscript", "subscript", What::Attr(Attr::Subscript)),
    ("Superscript", "superscript", What::Attr(Attr::Superscript)),
    ("Fine Print", "fine", What::Attr(Attr::Fine)),
    ("Small Print", "small", What::Attr(Attr::Small)),
    ("Large Print", "large", What::Attr(Attr::Large)),
    ("Very Large Print", "very_large", What::Attr(Attr::VeryLarge)),
    ("Extra Large Print", "extra_large", What::Attr(Attr::ExtraLarge)),
    ("Bold & Underline", "bold_underline", What::BoldUnderline),
    ("Other Combinations", "other", What::Other),
    ("Reveal Codes: Code", "code", What::Code),
    ("Reveal Codes: Cursor", "code_cursor", What::CodeCursor),
];

fn slot(t: &mut Theme, w: What) -> &mut Style {
    match w {
        What::Normal => &mut t.normal,
        What::Block => &mut t.block,
        What::Attr(a) => &mut t.attr[a as usize],
        What::BoldUnderline => &mut t.bold_underline,
        What::Other => &mut t.other_combo,
        What::Code => &mut t.code,
        What::CodeCursor => &mut t.code_cursor,
    }
}

/// The rows' (foreground, background) in a colour set, as numbers 0–15.
pub(crate) fn pairs_of(t: &Theme) -> [(u8, u8); N] {
    let mut t = *t;
    let idx = |c: Rgb| pal::ALL.iter().position(|&a| a == c).unwrap_or(0) as u8;
    std::array::from_fn(|k| {
        let s = *slot(&mut t, ITEMS[k].2);
        (idx(s.fg), idx(s.bg))
    })
}

/// `#RRGGBB` (the `#` may be left out).
fn parse_rgb(s: &str) -> Option<u32> {
    let h = s.trim().trim_start_matches('#');
    if h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()) { u32::from_str_radix(h, 16).ok() } else { None }
}

fn letter(i: usize) -> char {
    (b'A' + i as u8) as char
}

/// The custom colour set (`colors=custom` in settings.txt).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Custom {
    /// Foreground and background of each row of the Colors screen, as
    /// numbers 0–15 of the 16 colours; None = as in the standard set.
    pub items: [Option<(u8, u8)>; N],
    /// Own RGB values of the 16 colours; None = the DOS colour.
    pub palette: [Option<u32>; 16],
    /// The colours of the dialog boxes; None = the standard ones.
    pub boxes: [Option<(u8, u8)>; NB],
}

impl Custom {
    /// A line of settings.txt; false if it is not one of ours.
    pub fn load_kv(&mut self, k: &str, v: &str) -> bool {
        let num = |s: &str| s.trim().parse::<u8>().ok().filter(|&n| n < 16);
        if let Some(i) = k.strip_prefix("color_").and_then(|name| ITEMS.iter().position(|it| it.1 == name)) {
            self.items[i] = v.split_once(',').and_then(|(f, b)| Some((num(f)?, num(b)?)));
            true
        } else if let Some(i) = k.strip_prefix("palette_").and_then(|n| n.parse::<usize>().ok()).filter(|&i| i < 16) {
            self.palette[i] = parse_rgb(v);
            true
        } else if let Some(i) = k.strip_prefix("box_").and_then(|name| BOX_ITEMS.iter().position(|it| it.1 == name)) {
            self.boxes[i] = v.split_once(',').and_then(|(f, b)| Some((num(f)?, num(b)?)));
            true
        } else {
            false
        }
    }

    pub fn save_kv(&self) -> String {
        let mut t = String::new();
        if self.items.iter().any(|i| i.is_some()) {
            t.push_str("# custom colours: foreground,background as numbers 0-15 (0 black, 1 blue, 2 green, 3 cyan,\n");
            t.push_str("# 4 red, 5 magenta, 6 brown, 7 light gray; 8-15 the same, bright)\n");
        }
        for (k, it) in ITEMS.iter().enumerate() {
            if let Some((f, b)) = self.items[k] {
                t.push_str(&format!("color_{}={f},{b}\n", it.1));
            }
        }
        for (i, p) in self.palette.iter().enumerate() {
            if let Some(p) = p {
                t.push_str(&format!("palette_{i}=#{p:06X}\n"));
            }
        }
        for (k, it) in BOX_ITEMS.iter().enumerate() {
            if let Some((f, b)) = self.boxes[k] {
                t.push_str(&format!("box_{}={f},{b}\n", it.1));
            }
        }
        t
    }

    /// The colours of the dialog boxes, the missing ones standard.
    pub fn box_pairs(&self) -> [(u8, u8); NB] {
        std::array::from_fn(|k| self.boxes[k].unwrap_or(crate::dlg::STANDARD[k]))
    }

    /// Every colour written out (a scheme file).
    pub fn full(&self) -> Custom {
        Custom { items: self.pairs().map(Some), palette: self.palette, boxes: self.box_pairs().map(Some) }
    }

    /// All rows, the missing ones as in the standard set.
    pub(crate) fn pairs(&self) -> [(u8, u8); N] {
        let std = pairs_of(&Theme::hers());
        std::array::from_fn(|k| self.items[k].unwrap_or(std[k]))
    }

    pub fn theme(&self) -> Theme {
        let mut t = Theme::hers();
        for (k, (f, b)) in self.pairs().into_iter().enumerate() {
            *slot(&mut t, ITEMS[k].2) = Style::new(pal::ALL[f as usize & 15], pal::ALL[b as usize & 15]);
        }
        t.bold = t.attr[Attr::Bold as usize];
        t.page_break = t.normal;
        t.ruler = t.normal;
        t.screen_bg = t.normal.bg.0;
        t
    }

    /// The RGB values of the 16 colours.
    pub fn rgb(&self) -> [u32; 16] {
        std::array::from_fn(|i| self.palette[i].unwrap_or(pal::ALL[i].0))
    }
}

/// Setup, Display, Colors, Custom: select the custom set (the first time a
/// copy of the set that was in use) and open its editor.
pub fn open(wp: &mut Wp) {
    let active = wp.theme_for(0);
    crate::setup::change(wp, |s| {
        if s.custom.items.iter().all(|i| i.is_none()) {
            s.custom.items = pairs_of(&active).map(Some);
        }
        s.colors = "custom".into();
    });
    wp.push(editor());
}

/// The editor of the colours in use (the custom set or a scheme of one's own).
pub(crate) fn editor() -> Box<dyn Screen> {
    Box::new(ColorSetup { row: 0, col: 0, pick: None, search: None, boxes: false, focus: crate::dlg::Focus::new(2), pick_focus: crate::dlg::Focus::new(0) })
}

/// The colour set the editor changes: a scheme of one's own when one is
/// in use, else the custom set.
fn target(s: &mut crate::settings::Settings) -> &mut Custom {
    if s.colors.starts_with("scheme:") { &mut s.scheme } else { &mut s.custom }
}

pub(crate) fn current(s: &crate::settings::Settings) -> &Custom {
    if s.colors.starts_with("scheme:") { &s.scheme } else { &s.custom }
}

/// Change the colour set in use; a scheme file is written at once.
pub(crate) fn edit(wp: &mut Wp, f: impl FnOnce(&mut Custom)) {
    crate::setup::change(wp, |s| f(target(s)));
    if let Some(n) = wp.settings.colors.strip_prefix("scheme:") {
        if let Err(e) = crate::schemes::save(n, &wp.settings.scheme) {
            wp.flash(&format!("ERROR: cannot save the colour scheme — {e}"));
        }
    }
}

const STRIP: usize = 24;
const C_NAME: usize = 2;
const C_FG: usize = 26;
const C_BG: usize = 40;
const C_SAMPLE: usize = 56;

pub struct ColorSetup {
    row: usize,
    /// 0 = foreground, 1 = background
    col: usize,
    /// 6.x interface: the cursor in the box Colors (foreground, background)
    pick: Option<(usize, usize)>,
    /// 6.x interface: the letters of a Name Search
    search: Option<String>,
    /// 6.x interface: the colours of the boxes are edited (Menus & Dialogs)
    boxes: bool,
    /// 6.x interface: the focus of the box (1, 2, the list, 4, R, T, N,
    /// OK, Cancel) and of the box Colors (the colours, OK, Cancel)
    focus: crate::dlg::Focus,
    pick_focus: crate::dlg::Focus,
}

impl ColorSetup {
    /// Rows of the list.
    fn count(&self) -> usize {
        if self.boxes { NB } else { N }
    }

    /// The colour (0–15) under the cursor.
    fn current(&self, wp: &Wp) -> usize {
        let (f, b) = current(&wp.settings).pairs()[self.row];
        (if self.col == 0 { f } else { b }) as usize
    }
}

/// `Color X (#RRGGBB):` — an empty answer gives the DOS colour back.
fn rgb_prompt(wp: &Wp, i: usize) -> Box<dyn Screen> {
    let cur = format!("#{:06X}", current(&wp.settings).rgb()[i]);
    Prompt::new(&format!("Color {} (#RRGGBB):", letter(i)), &cur, move |wp, s| {
        let s = s?;
        match (s.trim().is_empty(), parse_rgb(&s)) {
            (false, None) => wp.flash("ERROR: type a colour as #RRGGBB, for example #000080"),
            (_, v) => edit(wp, |c| c.palette[i] = v),
        }
        None
    })
}

impl Screen for ColorSetup {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn real_colors(&self) -> bool {
        true
    }
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if n >= 1000 {
            self.pick62(wp, n - 1000);
            return Outcome::Keep;
        }
        self.row = (n / 2).min(self.count() - 1);
        self.col = n % 2;
        self.focus = crate::dlg::Focus::new(2);
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x interface has letters of its own
        if crate::dlg::on() {
            if let Some(out) = self.key62(wp, i) {
                return out;
            }
        }
        match i {
            Input::Func(Func::Up) => self.row = self.row.saturating_sub(1),
            Input::Func(Func::Down) => self.row = (self.row + 1).min(self.count() - 1),
            Input::Func(Func::Left) => self.col = 0,
            Input::Func(Func::Right) => self.col = 1,
            Input::Func(Func::Tab) => self.col = 1 - self.col,
            Input::Func(Func::Home) => self.row = 0,
            Input::Func(Func::End) => self.row = self.count() - 1,
            Input::Func(Func::Exit) => return Outcome::CloseAll,
            Input::Func(Func::Cancel | Func::Esc | Func::Enter) | Input::Char('0') => return Outcome::Close,
            // (5.1: Space goes back too)
            Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
            // a letter A–P: that colour for the place under the cursor
            Input::Char(c) if matches!(c.to_ascii_uppercase(), 'A'..='P') => {
                let v = c.to_ascii_uppercase() as u8 - b'A';
                let (row, col) = (self.row, self.col);
                edit(wp, |c| {
                    let mut p = c.pairs();
                    if col == 0 { p[row].0 = v } else { p[row].1 = v }
                    c.items = p.map(Some);
                });
            }
            // 1: the RGB value of one of the 16 colours
            Input::Char('1' | 'r' | 'R') => {
                let cur = letter(self.current(wp)).to_string();
                return Outcome::Push(Prompt::new("Color to change (A-P):", &cur, |wp, s| {
                    let c = s?.trim().chars().next()?.to_ascii_uppercase();
                    matches!(c, 'A'..='P').then(|| rgb_prompt(wp, (c as u8 - b'A') as usize))
                }));
            }
            // 2: start again from one of the built-in sets
            Input::Char('2' | 's' | 'S') => {
                return Outcome::Push(
                    MenuLine::new(&["~Standard colours", "~Classic blue", "~Black & White"], |wp, k| {
                        let t = [Theme::hers(), Theme::wp_blue(), Theme::mono()][k];
                        edit(wp, |c| *c = Custom { items: pairs_of(&t).map(Some), ..Default::default() });
                        None
                    })
                    .prefix("Reset all colors to: "),
                );
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 23 {
            return self.draw62(wp, g);
        }
        let th = &wp.theme;
        let st = th.normal;
        g.clear(st);
        g.text(0, 0, "Setup: Colors", wp.strong());
        // the 16 colours, lettered
        for (i, c) in pal::ALL.iter().enumerate() {
            let light = (c.0 >> 16 & 255) * 3 + (c.0 >> 8 & 255) * 6 + (c.0 & 255) > 1280;
            let c0 = STRIP + 3 * i;
            g.text(c0, 0, &format!(" {} ", letter(i)), Style::new(if light { pal::BLACK } else { pal::WHITE }, *c));
            wp.hit(0, c0, c0 + 3, HitAction::Input(Input::Char(letter(i))));
        }
        let top = if g.rows > 26 { 3 } else { 2 };
        for (c, s) in [(C_NAME, "Attribute"), (C_FG, "Foreground"), (C_BG, "Background"), (C_SAMPLE, "Sample")] {
            g.text(c, top - 1, s, wp.strong());
        }
        let pairs = current(&wp.settings).pairs();
        let one = |a: Attr| AttrSet(a.bit());
        for (k, (name, _, what)) in ITEMS.iter().enumerate() {
            let row = top + k;
            g.text(C_NAME, row, name, st);
            for (col, v, c0) in [(0, pairs[k].0, C_FG), (1, pairs[k].1, C_BG)] {
                let sel = k == self.row && col == self.col;
                g.put(c0, row, letter(v as usize), if sel { st.reverse() } else { st });
                g.text(c0 + 2, row, "    ", Style::new(st.fg, pal::ALL[v as usize & 15]));
                wp.hit(row, c0, c0 + 12, HitAction::Select(k * 2 + col));
                if sel {
                    g.cursor = Some((c0, row));
                }
            }
            let (text, s) = match *what {
                What::Normal => (" Sample ", th.normal),
                What::Block => (" Sample ", th.block),
                What::Attr(a) => (" Sample ", th.for_attrs(one(a))),
                What::BoldUnderline => (" Sample ", th.for_attrs(AttrSet(Attr::Bold.bit() | Attr::Underline.bit()))),
                What::Other => (" Sample ", th.for_attrs(AttrSet(Attr::Bold.bit() | Attr::Italic.bit()))),
                What::Code => ("[Tab][HRt]", th.code),
                What::CodeCursor => ("[BOLD]", th.code_cursor),
            };
            g.text(C_SAMPLE, row, text, s);
        }
        let fr = g.rows - 1;
        let mut c = g.text(0, fr, "Type a letter A-P for a color;  ", st);
        for (key, label) in [('1', "1 ~RGB of a Color"), ('2', "2 Re~set")] {
            let c0 = c;
            c = g.text_menu(c, fr, label, st, th.bold);
            wp.hit(fr, c0, c, HitAction::Input(Input::Char(key)));
            c = if key == '1' { g.text(c, fr, "; ", st) } else { g.text_answer(c, fr, "0", st, wp.strong()) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn typed(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn screen(wp: &Wp) -> Vec<String> {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect()).collect()
    }

    #[test]
    fn remap_replaces_only_the_16_colours() {
        let mut p: [u32; 16] = std::array::from_fn(|i| pal::ALL[i].0);
        assert_eq!(pal::remap(pal::BLUE.0, &p), 0x0000AA);
        p[1] = 0x000060;
        p[7] = 0xC0C0C0;
        assert_eq!(pal::remap(pal::BLUE.0, &p), 0x000060);
        assert_eq!(pal::remap(pal::LGRAY.0, &p), 0xC0C0C0);
        assert_eq!(pal::remap(pal::WHITE.0, &p), 0xFFFFFF);
        // a colour that is not one of the 16 (a shade, a picture) stays
        assert_eq!(pal::remap(0x123456, &p), 0x123456);
    }

    #[test]
    fn settings_round_trip() {
        let mut s = Settings::default();
        s.colors = "custom".into();
        s.custom.items = pairs_of(&Theme::wp_blue()).map(Some);
        s.custom.items[4] = Some((14, 9));
        s.custom.palette[1] = Some(0x000080);
        s.custom.palette[15] = Some(0xF0F0E0);
        let text = s.text();
        assert!(text.contains("\ncolors=custom\n") && text.contains("\ncolor_bold=14,9\n") && text.contains("\ncolor_normal=7,1\n"), "{text}");
        assert!(text.contains("\npalette_1=#000080\n") && !text.contains("palette_2="), "{text}");
        let l = Settings::parse(&text);
        assert_eq!(l.colors, "custom");
        assert_eq!(l.custom, s.custom);
        let t = l.custom.theme();
        assert_eq!(t.attr[Attr::Bold as usize], Style::new(pal::YELLOW, pal::LBLUE));
        assert_eq!(t.bold, t.attr[Attr::Bold as usize]);
        assert_eq!((t.normal, t.screen_bg), (Style::new(pal::LGRAY, pal::BLUE), pal::BLUE.0));
        assert_eq!(l.custom.rgb()[1], 0x000080);
        assert_eq!(l.custom.rgb()[2], pal::GREEN.0);
    }

    #[test]
    fn missing_and_wrong_keys_fall_back_to_the_standard_set() {
        let l = Settings::parse("colors=custom\ncolor_normal=0,7\ncolor_bold=99,1\ncolor_nonsense=1,2\npalette_3=red\npalette_16=#000000\n");
        let (t, h) = (l.custom.theme(), Theme::hers());
        assert_eq!(t.normal, Style::new(pal::BLACK, pal::LGRAY));
        assert_eq!(t.screen_bg, pal::LGRAY.0);
        assert_eq!(t.attr[Attr::Bold as usize], h.attr[Attr::Bold as usize]);
        assert_eq!((t.block, t.code, t.other_combo), (h.block, h.code, h.other_combo));
        assert_eq!(l.custom.palette, [None; 16]);
        // a custom set that was never made is the standard set
        let t = Settings::parse("colors=custom\n").custom.theme();
        assert_eq!((t.normal, t.attr, t.bold_underline, t.code_cursor), (h.normal, h.attr, h.bold_underline, h.code_cursor));
    }

    #[test]
    fn the_editor_with_keys() {
        // never touch the real settings
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        wp.settings.colors = "wp".into();
        wp.apply_doc_theme();
        // Setup, 2 Display, 1 Colors, 4 Custom: a copy of the set in use
        wp.input(Input::Func(Func::Setup));
        typed(&mut wp, "214");
        assert_eq!(wp.settings.colors, "custom");
        assert_eq!(wp.theme.normal, Theme::wp_blue().normal);
        assert_eq!(wp.theme.attr, Theme::wp_blue().attr);
        assert_eq!(wp.palette(), None);
        let s = screen(&wp);
        assert!(s[0].starts_with("Setup: Colors") && s[0].contains(" A  B  C ") && s[0].contains(" P "), "{}", s[0]);
        assert!(s[2].contains("Normal") && s[23].contains("Reveal Codes: Cursor") && s[24].contains("2 Reset"), "{s:#?}");
        // Blocked, Background: C (green)
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Right));
        typed(&mut wp, "c");
        assert_eq!(wp.theme.block, Style::new(Theme::wp_blue().block.fg, pal::GREEN));
        // Normal, Foreground: P (white); the same in Doc 2
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Left));
        typed(&mut wp, "P");
        assert_eq!(wp.theme.normal, Style::new(pal::WHITE, pal::BLUE));
        assert_eq!(wp.theme_for(1).normal, wp.theme.normal);
        // 1: colour B (typed) gets a darker blue
        typed(&mut wp, "1b");
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp)[24].starts_with("Color B (#RRGGBB): #0000AA"), "{}", screen(&wp)[24]);
        typed(&mut wp, "#000060");
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.settings.custom.palette[1], Some(0x000060));
        assert_eq!(wp.palette().unwrap()[1], 0x000060);
        assert!(screen(&wp)[0].starts_with("Setup: Colors"));
        // an empty answer gives the DOS colour back (the letter offered is
        // the colour under the cursor: P)
        typed(&mut wp, "1");
        assert!(screen(&wp)[24].starts_with("Color to change (A-P): P"));
        typed(&mut wp, "B");
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::DelEol));
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.palette(), None);
        // a click on the Background of Bold, then on K in the strip
        screen(&wp);
        wp.mouse(crate::ui::MouseKind::Down, C_BG + 3, 2 + 4);
        screen(&wp);
        wp.mouse(crate::ui::MouseKind::Down, STRIP + 3 * 10 + 1, 0);
        assert_eq!(wp.theme.attr[Attr::Bold as usize].bg, pal::LGREEN);
        // 2 Reset, 3 Black & White
        typed(&mut wp, "1a");
        wp.input(Input::Func(Func::Enter));
        typed(&mut wp, "101010");
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.palette().unwrap()[0], 0x101010);
        typed(&mut wp, "23");
        assert_eq!(wp.theme.normal, Theme::mono().normal);
        assert_eq!(wp.theme.block, Theme::mono().block);
        assert_eq!(wp.palette(), None);
        assert_eq!(wp.settings.colors, "custom");
        // F7 leaves the menus; another set keeps the custom one for later
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        let custom = wp.settings.custom.clone();
        wp.input(Input::Func(Func::Setup));
        typed(&mut wp, "211");
        assert_eq!((wp.settings.colors.as_str(), wp.theme.normal), ("her", Theme::hers().normal));
        typed(&mut wp, "14");
        assert_eq!(wp.settings.custom, custom);
        assert_eq!(wp.theme.normal, Theme::mono().normal);
    }
}
