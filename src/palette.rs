//! Color Printing Palettes (6.2: Setup, 6; Font Setup, C; 5.1: Ctrl-F8,
//! 6 Other, T Font Setup, 4): named lists of print colours kept in the
//! settings folder.  The built-in Standard palette holds the colours of
//! 5.1's Print Color screen; the Print Color list offers the colours of
//! the palette in use.  Colours are typed as red, green and blue or as
//! hue, lightness and saturation.

use crate::doc::Code;
use crate::fmt::Fmt;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::{Prompt, YesNo};
use crate::ui::{Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

pub const STANDARD: &str = "Standard";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Color {
    pub name: String,
    /// Red, green, blue in percent (as the `[Color]` code holds them).
    pub rgb: (u8, u8, u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pal {
    pub name: String,
    pub colors: Vec<Color>,
}

pub fn dir() -> PathBuf {
    crate::settings::config_dir().join("Palettes")
}

pub(crate) fn file(name: &str) -> PathBuf {
    dir().join(format!("{name}.pal"))
}

pub fn standard() -> Pal {
    Pal { name: STANDARD.into(), colors: crate::pcolor::COLORS.iter().map(|c| Color { name: c.0.into(), rgb: (c.1, c.2, c.3) }).collect() }
}

/// Standard first, then the palettes of the settings folder by name.
pub fn names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir())
        .map(|d| {
            d.flatten()
                .filter_map(|e| {
                    let p = e.path();
                    (p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pal"))).then(|| p.file_stem().map(|s| s.to_string_lossy().into_owned())).flatten()
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|n| n.to_lowercase());
    v.insert(0, STANDARD.into());
    v
}

/// The text of a palette file: `name=red,green,blue` (percent) per line.
pub fn text(p: &Pal) -> String {
    let mut t = String::from("# Blue Screen Writer 51 color printing palette\n");
    for c in &p.colors {
        t.push_str(&format!("{}={},{},{}\n", c.name, c.rgb.0, c.rgb.1, c.rgb.2));
    }
    t
}

pub fn parse(name: &str, text: &str) -> Pal {
    let colors = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let (n, v) = l.rsplit_once('=')?;
            let x: Vec<u8> = v.split(',').filter_map(|x| x.trim().parse::<u32>().ok()).map(|x| x.min(100) as u8).collect();
            (x.len() == 3 && !n.trim().is_empty()).then(|| Color { name: n.trim().into(), rgb: (x[0], x[1], x[2]) })
        })
        .collect();
    Pal { name: name.into(), colors }
}

pub fn load(name: &str) -> Option<Pal> {
    if name.is_empty() || name.eq_ignore_ascii_case(STANDARD) {
        return Some(standard());
    }
    std::fs::read_to_string(file(name)).ok().map(|t| parse(name, &t))
}

pub fn save(p: &Pal) -> std::io::Result<()> {
    std::fs::create_dir_all(dir())?;
    std::fs::write(file(&p.name), text(p))
}

/// The palette in use (Standard when its file is gone).
pub fn in_use(wp: &Wp) -> Pal {
    load(&wp.settings.font.palette).unwrap_or_else(standard)
}

pub fn name_shown(sel: &str) -> String {
    if sel.is_empty() { STANDARD.into() } else { sel.into() }
}

/// A name for a new palette, or why it cannot be one.
pub(crate) fn new_name(s: &str) -> Result<String, &'static str> {
    let n = s.trim();
    if n.is_empty() || n.chars().any(|c| "\\/:*?\"<>|=".contains(c) || c.is_control()) || n.starts_with('.') {
        return Err("ERROR: Invalid palette name");
    }
    if names().iter().any(|x| x.eq_ignore_ascii_case(n)) {
        return Err("ERROR: A palette of that name exists");
    }
    Ok(n.into())
}

// ======================================================= hue, lightness

fn pct(x: f64) -> u8 {
    (x * 100.0).round().clamp(0.0, 100.0) as u8
}

/// Red, green, blue (%) → hue (0–359°), lightness, saturation (%).
pub fn rgb_to_hls(r: u8, g: u8, b: u8) -> (u16, u8, u8) {
    let (r, g, b) = (r.min(100) as f64 / 100.0, g.min(100) as f64 / 100.0, b.min(100) as f64 / 100.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.0;
    if mx == mn {
        return (0, pct(l), 0);
    }
    let d = mx - mn;
    let s = if l > 0.5 { d / (2.0 - mx - mn) } else { d / (mx + mn) };
    let h = if mx == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    ((h * 60.0).round() as u16 % 360, pct(l), pct(s))
}

/// Hue (°), lightness, saturation (%) → red, green, blue (%).
pub fn hls_to_rgb(h: u16, l: u8, s: u8) -> (u8, u8, u8) {
    let (h, l, s) = ((h % 360) as f64 / 360.0, l.min(100) as f64 / 100.0, s.min(100) as f64 / 100.0);
    if s == 0.0 {
        return (pct(l), pct(l), pct(l));
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |t: f64| {
        let t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (pct(f(h + 1.0 / 3.0)), pct(f(h)), pct(f(h - 1.0 / 3.0)))
}

/// Three numbers typed as RGB (each 0–100) or HLS (hue 0–360) → RGB.
pub fn parse_values(s: &str, hls: bool) -> Option<(u8, u8, u8)> {
    let v: Vec<u32> = s.split(|c: char| c.is_whitespace() || c == ',' || c == ';').map(|x| x.trim_end_matches(['%', '°'])).filter(|x| !x.is_empty()).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if v.len() != 3 {
        return None;
    }
    if hls {
        (v[0] <= 360 && v[1] <= 100 && v[2] <= 100).then(|| hls_to_rgb(v[0] as u16, v[1] as u8, v[2] as u8))
    } else {
        v.iter().all(|x| *x <= 100).then(|| (v[0] as u8, v[1] as u8, v[2] as u8))
    }
}

fn values(c: &Color, hls: bool) -> String {
    let (r, g, b) = c.rgb;
    if hls {
        let (h, l, s) = rgb_to_hls(r, g, b);
        format!("H{h:>4}  L{l:>4}  S{s:>4}")
    } else {
        format!("R{r:>4}  G{g:>4}  B{b:>4}")
    }
}

fn values_typed(c: (u8, u8, u8), hls: bool) -> String {
    if hls {
        let (h, l, s) = rgb_to_hls(c.0, c.1, c.2);
        format!("{h} {l} {s}")
    } else {
        format!("{} {} {}", c.0, c.1, c.2)
    }
}

fn units(hls: bool) -> &'static str {
    if hls { "HLS (Hue Lightness Saturation)" } else { "RGB (Red Green Blue)" }
}

fn color_row(c: &Color, hls: bool) -> String {
    let n: String = c.name.chars().take(20).collect();
    format!("{n:<21}{}", values(c, hls))
}

// ============================================================== screens

/// Color Printing Palette: the list of palettes.
pub fn list() -> Box<dyn Screen> {
    Box::new(PaletteList { sel: 0, top: 0, search: None, focus: crate::dlg::Focus::new(0) })
}

struct PaletteList {
    sel: usize,
    top: usize,
    search: Option<String>,
    /// (6.2 box) the list, a choice or Close (`fontsetup::focus_key`)
    focus: crate::dlg::Focus,
}

const LIST_KEYS: [(char, &str); 8] = [('1', "~Select"), ('2', "~Create..."), ('3', "~Edit..."), ('4', "~Delete"), ('5', "~Rename..."), ('6', "Cop~y..."), ('N', "~Name Search"), ('U', "Display ~Units")];

fn set_palette(wp: &mut Wp, name: &str) {
    let n = if name.eq_ignore_ascii_case(STANDARD) { String::new() } else { name.to_string() };
    crate::setup::change(wp, |s| s.font.palette = n);
}

fn edit(wp: &Wp, name: &str) -> Outcome {
    match load(name) {
        Some(p) if name != STANDARD => Outcome::Push(Box::new(PaletteEdit { pal: Rc::new(RefCell::new(p)), sel: 0, top: 0, search: None, hls: wp.settings.font.hls, focus: crate::dlg::Focus::new(0) })),
        _ => Outcome::Keep,
    }
}

impl Screen for PaletteList {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        if double { self.input(wp, &Input::Char('1')) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(keys) = crate::fontsetup::focus_key(&mut self.focus, i, &LIST_KEYS, self.search.is_some()) {
            return crate::fontsetup::feed(self, wp, keys);
        }
        let names = names();
        self.sel = self.sel.min(names.len() - 1);
        let cur = names[self.sel].clone();
        let is_std = self.sel == 0;
        if self.search.is_none() {
            match i {
                Input::Char('1' | 's' | 'S') | Input::Func(Func::Enter) => {
                    set_palette(wp, &cur);
                    wp.flash(&format!("Color printing palette: {cur}"));
                    return Outcome::Keep;
                }
                Input::Char('2' | 'c' | 'C') => {
                    return Outcome::Push(Prompt::new("Palette name:", "", |wp, s| match new_name(&s?) {
                        Ok(n) => {
                            let p = Pal { name: n, colors: standard().colors };
                            if let Err(e) = save(&p) {
                                wp.flash(&format!("ERROR: {e}"));
                                return None;
                            }
                            let hls = wp.settings.font.hls;
                            Some(Box::new(PaletteEdit { pal: Rc::new(RefCell::new(p)), sel: 0, top: 0, search: None, hls, focus: crate::dlg::Focus::new(0) }) as Box<dyn Screen>)
                        }
                        Err(m) => {
                            wp.flash(m);
                            None
                        }
                    }));
                }
                Input::Char('3' | 'e' | 'E') if is_std => wp.flash("ERROR: The Standard palette cannot be changed; copy it (6) and edit the copy"),
                Input::Char('3' | 'e' | 'E') => return edit(wp, &cur),
                Input::Char('4' | 'd' | 'D' | '5' | 'r' | 'R') if is_std => wp.flash("ERROR: The Standard palette is built in"),
                Input::Char('4' | 'd' | 'D') | Input::Func(Func::Del) => {
                    return Outcome::Push(YesNo::new(&format!("Delete palette {cur}?"), false, move |wp, y| {
                        if y {
                            let _ = std::fs::remove_file(file(&cur));
                            if wp.settings.font.palette.eq_ignore_ascii_case(&cur) {
                                set_palette(wp, "");
                            }
                        }
                        None
                    }));
                }
                Input::Char('5' | 'r' | 'R') => {
                    return Outcome::Push(Prompt::new("New name:", &cur.clone(), move |wp, s| {
                        match new_name(&s?) {
                            Ok(n) => match std::fs::rename(file(&cur), file(&n)) {
                                Ok(()) => {
                                    if wp.settings.font.palette.eq_ignore_ascii_case(&cur) {
                                        set_palette(wp, &n);
                                    }
                                }
                                Err(e) => wp.flash(&format!("ERROR: {e}")),
                            },
                            Err(m) => wp.flash(m),
                        }
                        None
                    }));
                }
                Input::Char('6' | 'y' | 'Y') => {
                    return Outcome::Push(Prompt::new("Name of the copy:", "", move |wp, s| {
                        match (new_name(&s?), load(&cur)) {
                            (Ok(n), Some(p)) => {
                                if let Err(e) = save(&Pal { name: n, colors: p.colors }) {
                                    wp.flash(&format!("ERROR: {e}"));
                                }
                            }
                            (Err(m), _) => wp.flash(m),
                            _ => {}
                        }
                        None
                    }));
                }
                Input::Char('u' | 'U') => {
                    let h = !wp.settings.font.hls;
                    crate::setup::change(wp, |s| s.font.hls = h);
                    return Outcome::Keep;
                }
                // (5.1: Space goes back too)
                Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
                Input::Func(Func::Exit | Func::Cancel | Func::Esc) | Input::Char('0') => return Outcome::Close,
                _ => {}
            }
        }
        crate::fontsetup::list_keys(i, names.len(), crate::fontsetup::list_rows(wp.rows), &mut self.sel, &mut self.top, &mut self.search, &names);
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let names = names();
        let used = name_shown(&wp.settings.font.palette);
        let rows: Vec<String> = names.iter().map(|n| format!("{} {n}", if n.eq_ignore_ascii_case(&used) { '*' } else { ' ' })).collect();
        let info = format!("* = in use.  Color Display Units: {}", units(wp.settings.font.hls));
        let title = if crate::dlg::on() { "Color Printing Palette" } else { "Font: Color Printing Palettes" };
        crate::fontsetup::draw_list_focus(wp, g, title, "Color Printing Palettes", &rows, self.sel.min(names.len() - 1), self.top, &LIST_KEYS, &info, self.search.as_deref(), self.focus);
    }
}

/// Edit Color Printing Palette: its colours.
struct PaletteEdit {
    pal: Rc<RefCell<Pal>>,
    sel: usize,
    top: usize,
    search: Option<String>,
    hls: bool,
    focus: crate::dlg::Focus,
}

const EDIT_KEYS: [(char, &str); 5] = [('1', "~Add..."), ('2', "~Edit..."), ('3', "~Delete"), ('N', "~Name Search"), ('U', "Display ~Units")];

fn store(wp: &mut Wp, pal: &Pal) {
    if let Err(e) = save(pal) {
        wp.flash(&format!("ERROR: {e}"));
    }
}

/// Asks for the name, then the values; `at`: the colour changed (None: a new one).
fn ask(pal: Rc<RefCell<Pal>>, at: Option<usize>, hls: bool) -> Box<dyn Screen> {
    let old = at.and_then(|k| pal.borrow().colors.get(k).cloned());
    let name0 = old.as_ref().map(|c| c.name.clone()).unwrap_or_default();
    Prompt::new("Color name:", &name0, move |wp, s| {
        let n = s?.trim().replace('=', "-");
        if n.is_empty() {
            return None;
        }
        if pal.borrow().colors.iter().enumerate().any(|(k, c)| Some(k) != at && c.name.eq_ignore_ascii_case(&n)) {
            wp.flash("ERROR: The palette has a color of that name");
            return None;
        }
        let label = if hls { "Hue (0-360) Lightness Saturation (%):" } else { "Red Green Blue (%):" };
        let v0 = values_typed(old.map_or((0, 0, 0), |c| c.rgb), hls);
        Some(Prompt::new(label, &v0, move |wp, s| {
            let Some(rgb) = parse_values(&s?, hls) else {
                wp.flash(if hls { "ERROR: Hue 0 to 360, lightness and saturation 0 to 100" } else { "ERROR: Three numbers from 0 to 100" });
                return None;
            };
            let c = Color { name: n, rgb };
            {
                let mut p = pal.borrow_mut();
                match at {
                    Some(k) if k < p.colors.len() => p.colors[k] = c,
                    _ => p.colors.push(c),
                }
            }
            store(wp, &pal.borrow());
            None
        }) as Box<dyn Screen>)
    })
}

impl Screen for PaletteEdit {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        if double { self.input(wp, &Input::Char('2')) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(keys) = crate::fontsetup::focus_key(&mut self.focus, i, &EDIT_KEYS, self.search.is_some()) {
            return crate::fontsetup::feed(self, wp, keys);
        }
        let n = self.pal.borrow().colors.len();
        self.sel = self.sel.min(n.saturating_sub(1));
        if self.search.is_none() {
            match i {
                Input::Char('1' | 'a' | 'A') | Input::Func(Func::Typeover) => {
                    self.sel = n;
                    return Outcome::Push(ask(self.pal.clone(), None, self.hls));
                }
                Input::Char('2' | 'e' | 'E') | Input::Func(Func::Enter) if n > 0 => return Outcome::Push(ask(self.pal.clone(), Some(self.sel), self.hls)),
                Input::Char('3' | 'd' | 'D') | Input::Func(Func::Del) if n > 0 => {
                    self.pal.borrow_mut().colors.remove(self.sel);
                    store(wp, &self.pal.borrow());
                    return Outcome::Keep;
                }
                Input::Char('u' | 'U') => {
                    self.hls = !self.hls;
                    let h = self.hls;
                    crate::setup::change(wp, |s| s.font.hls = h);
                    return Outcome::Keep;
                }
                // (5.1: Space goes back too)
                Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
                Input::Func(Func::Exit | Func::Cancel | Func::Esc) | Input::Char('0') => return Outcome::Close,
                _ => {}
            }
        }
        let names: Vec<String> = self.pal.borrow().colors.iter().map(|c| c.name.clone()).collect();
        crate::fontsetup::list_keys(i, n, crate::fontsetup::list_rows(wp.rows), &mut self.sel, &mut self.top, &mut self.search, &names);
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let p = self.pal.borrow();
        let rows: Vec<String> = p.colors.iter().map(|c| color_row(c, self.hls)).collect();
        let info = format!("Palette: {}.  Units: {}", p.name, units(self.hls));
        let title = if crate::dlg::on() { "Edit Color Printing Palette" } else { "Font: Edit Color Printing Palette" };
        crate::fontsetup::draw_list_focus(wp, g, title, "Colors", &rows, self.sel.min(rows.len().saturating_sub(1)), self.top, &EDIT_KEYS, &info, self.search.as_deref(), self.focus);
    }
}

/// Print Color with a palette of one's own: its colours to choose from
/// (None: the Standard palette, whose screen is that of 5.1).
pub fn pick(wp: &Wp) -> Option<Box<dyn Screen>> {
    let p = in_use(wp);
    (p.name != STANDARD).then(|| Box::new(ColorPick { pal: p, sel: 0, top: 0, search: None, focus: crate::dlg::Focus::new(0) }) as Box<dyn Screen>)
}

struct ColorPick {
    pal: Pal,
    sel: usize,
    top: usize,
    search: Option<String>,
    focus: crate::dlg::Focus,
}

const PICK_KEYS: [(char, &str); 3] = [('1', "~Select"), ('O', "~Other..."), ('N', "~Name Search")];

impl Screen for ColorPick {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        if double { self.input(wp, &Input::Char('1')) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(keys) = crate::fontsetup::focus_key(&mut self.focus, i, &PICK_KEYS, self.search.is_some()) {
            return crate::fontsetup::feed(self, wp, keys);
        }
        let n = self.pal.colors.len();
        if self.search.is_none() {
            match i {
                Input::Char('1' | 's' | 'S') | Input::Func(Func::Enter) => {
                    if let Some(c) = self.pal.colors.get(self.sel) {
                        let (r, g, b) = c.rgb;
                        wp.ed().insert_format(Code::Fmt(Fmt::Color(r, g, b)));
                        wp.after_edit();
                    }
                    return Outcome::Close;
                }
                Input::Char('o' | 'O') => return Outcome::Replace(crate::pcolor::form()),
                // (5.1: Space goes back too)
                Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
                Input::Func(Func::Exit | Func::Cancel | Func::Esc) | Input::Char('0') => return Outcome::Close,
                _ => {}
            }
        }
        let names: Vec<String> = self.pal.colors.iter().map(|c| c.name.clone()).collect();
        crate::fontsetup::list_keys(i, n, crate::fontsetup::list_rows(wp.rows), &mut self.sel, &mut self.top, &mut self.search, &names);
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let rows: Vec<String> = self.pal.colors.iter().map(|c| color_row(c, wp.settings.font.hls)).collect();
        let info = format!("Palette: {}", self.pal.name);
        crate::fontsetup::draw_list_focus(wp, g, "Print Color", "Palette Colors", &rows, self.sel, self.top, &PICK_KEYS, &info, self.search.as_deref(), self.focus);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::El;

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

    fn enter(wp: &mut Wp) {
        wp.input(Input::Func(Func::Enter));
    }

    #[test]
    fn hls_both_ways() {
        assert_eq!(rgb_to_hls(100, 0, 0), (0, 50, 100));
        assert_eq!(rgb_to_hls(0, 100, 0), (120, 50, 100));
        assert_eq!(rgb_to_hls(0, 0, 100), (240, 50, 100));
        assert_eq!(rgb_to_hls(50, 50, 50), (0, 50, 0));
        assert_eq!(rgb_to_hls(100, 100, 100), (0, 100, 0));
        assert_eq!(rgb_to_hls(0, 0, 0), (0, 0, 0));
        assert_eq!(rgb_to_hls(100, 0, 100), (300, 50, 100));
        assert_eq!(hls_to_rgb(60, 50, 100), (100, 100, 0));
        assert_eq!(hls_to_rgb(300, 25, 100), (50, 0, 50));
        assert_eq!(hls_to_rgb(180, 50, 100), (0, 100, 100));
        assert_eq!(hls_to_rgb(0, 75, 0), (75, 75, 75));
        assert_eq!(hls_to_rgb(360, 50, 100), (100, 0, 0));
        // there and back: within two percent (whole numbers on both sides)
        for r in (0..=100).step_by(7) {
            for g in (0..=100).step_by(9) {
                for b in (0..=100).step_by(11) {
                    let (h, l, s) = rgb_to_hls(r, g, b);
                    let (r2, g2, b2) = hls_to_rgb(h, l, s);
                    assert!(r.abs_diff(r2) <= 2 && g.abs_diff(g2) <= 2 && b.abs_diff(b2) <= 2, "{r} {g} {b} → {h} {l} {s} → {r2} {g2} {b2}");
                }
            }
        }
        assert_eq!(parse_values("67, 0 0", false), Some((67, 0, 0)));
        assert_eq!(parse_values("120 50% 100%", true), Some((0, 100, 0)));
        assert_eq!(parse_values("101 0 0", false), None);
        assert_eq!(parse_values("400 0 0", true), None);
        assert_eq!(parse_values("1 2", false), None);
    }

    #[test]
    fn palette_files() {
        let p = Pal { name: "x".into(), colors: vec![Color { name: "Sky = blue".into(), rgb: (40, 70, 100) }, Color { name: "Ink".into(), rgb: (0, 0, 20) }] };
        assert_eq!(parse("x", &super::text(&p)), p);
        assert_eq!(parse("y", "# c\nbad\nA=1,2\nB=1,2,300\n").colors, [Color { name: "B".into(), rgb: (1, 2, 100) }]);
        assert_eq!(load("").unwrap().colors.len(), crate::pcolor::COLORS.len());
        assert_eq!(load(STANDARD).unwrap().colors[2], Color { name: "Red".into(), rgb: (67, 0, 0) });
        assert!(new_name("a/b").is_err() && new_name(" ").is_err() && new_name("standard").is_err());
    }

    #[test]
    fn create_edit_rename_copy_delete_and_print_color() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for six in [false, true] {
            let (a, b, c) = if six { ("PalTestA6", "PalTestB6", "PalTestC6") } else { ("PalTestA5", "PalTestB5", "PalTestC5") };
            for n in [a, b, c] {
                let _ = std::fs::remove_file(file(n));
            }
            crate::dlg::set(six);
            let mut wp = Wp::new(80, 25);
            if six {
                wp.settings.interface = "62".into();
            }
            keys(&mut wp, "ab");
            wp.push(list());
            let t = text(&wp);
            assert!(t.contains(if six { "Color Printing Palette" } else { "Font: Color Printing Palettes" }) && t.contains("* Standard"), "{t}");
            assert_eq!(t.contains('╔'), six, "{t}");
            // 2 Create: a copy of the standard colours, then its editor
            keys(&mut wp, "2");
            keys(&mut wp, a);
            enter(&mut wp);
            let t = text(&wp);
            assert!(t.contains("Edit Color Printing Palette") && t.contains("R  67  G   0  B   0"), "{t}");
            // 1 Add: Sky 40 70 100; U shows it as HLS; 2 Edit in HLS: Leaf 120 30 100
            keys(&mut wp, "1Sky");
            enter(&mut wp);
            keys(&mut wp, "40 70 100");
            enter(&mut wp);
            assert_eq!(load(a).unwrap().colors.last().unwrap().rgb, (40, 70, 100));
            keys(&mut wp, "u");
            assert!(wp.settings.font.hls && text(&wp).contains("H 210  L  70  S 100"), "{}", text(&wp));
            keys(&mut wp, "2Leaf");
            enter(&mut wp);
            keys(&mut wp, "120 30 100");
            enter(&mut wp);
            let p = load(a).unwrap();
            assert_eq!(p.colors.last().unwrap(), &Color { name: "Leaf".into(), rgb: (0, 60, 0) });
            // Name Search for Black, 3 Delete
            keys(&mut wp, "nbl");
            enter(&mut wp);
            keys(&mut wp, "3");
            let p = load(a).unwrap();
            assert_eq!(p.colors.len(), crate::pcolor::COLORS.len());
            assert!(!p.colors.iter().any(|c| c.name == "Black" || c.name == "Sky") && p.colors.iter().any(|c| c.name == "Leaf"));
            keys(&mut wp, "u");
            wp.input(Input::Func(Func::Exit));
            // the list: Name Search, 1 Select, 5 Rename, 6 Copy
            keys(&mut wp, "n");
            keys(&mut wp, a);
            enter(&mut wp);
            keys(&mut wp, "1");
            assert_eq!(wp.settings.font.palette, a);
            keys(&mut wp, "5");
            for _ in 0..20 {
                wp.input(Input::Func(Func::Backspace));
            }
            keys(&mut wp, b);
            enter(&mut wp);
            assert_eq!(wp.settings.font.palette, b);
            assert!(load(a).is_none() && load(b).is_some());
            keys(&mut wp, "6");
            keys(&mut wp, c);
            enter(&mut wp);
            assert_eq!(load(c).unwrap().colors, load(b).unwrap().colors);
            // the standard palette stays as it is
            for _ in 0..30 {
                wp.input(Input::Func(Func::Up));
            }
            keys(&mut wp, "4");
            assert!(load(STANDARD).is_some() && wp.has_screens());
            wp.input(Input::Func(Func::Exit));
            assert!(!wp.has_screens());
            // Print Color offers the palette's colours; O Other the RGB screen
            wp.input(Input::Func(Func::Font));
            keys(&mut wp, if six { "c" } else { "5" });
            let t = text(&wp);
            assert!(t.contains("Palette Colors") && t.contains("Leaf") && !t.contains("Black"), "{t}");
            keys(&mut wp, "nle");
            enter(&mut wp);
            keys(&mut wp, "1");
            // (6.2: Select comes back to the Font box, the code already in)
            if six {
                assert!(text(&wp).contains("═ Font ═"), "{}", text(&wp));
                wp.input(Input::Func(Func::Cancel));
            }
            assert!(!wp.has_screens());
            assert_eq!(wp.ed_ref().doc.els[2], El::Code(Code::Fmt(Fmt::Color(0, 60, 0))));
            wp.input(Input::Func(Func::Font));
            keys(&mut wp, if six { "c3" } else { "5o" });
            assert!(text(&wp).contains(if six { "Mixture" } else { "Other" }), "{}", text(&wp));
            wp.input(Input::Func(Func::Cancel));
            // 4 Delete the palette in use: back to the standard one
            while wp.has_screens() {
                wp.input(Input::Func(Func::Cancel));
            }
            wp.push(list());
            keys(&mut wp, "n");
            keys(&mut wp, b);
            enter(&mut wp);
            keys(&mut wp, "4y");
            assert!(load(b).is_none() && wp.settings.font.palette.is_empty());
            let _ = std::fs::remove_file(file(c));
            crate::setup::change(&mut wp, |s| s.font = Default::default());
        }
        crate::dlg::set(false);
    }
}
