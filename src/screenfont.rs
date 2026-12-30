//! Setup, Display, Screen Font: a monospaced font of the system (or a font
//! file) for the text screen in place of the built-in DejaVu Sans Mono.
//! The cells take the measures of the font chosen; lines and boxes are
//! drawn by the program (`render.rs`), and a character the font lacks comes
//! from the built-in one.

use crate::fonts::{FontFace, installed, load_font};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::Prompt;
use crate::ui::{Outcome, Screen, ScreenKind, Wp};
use fontdue::Font;
use std::path::Path;
use std::sync::OnceLock;

pub const BUILT_IN: &str = "DejaVu Sans Mono (built in)";

/// The faces of a screen font: the regular one first.
pub struct Faces {
    pub faces: Vec<Font>,
    /// Bold, italic, bold italic: their places in `faces` (None: made from
    /// the regular one).
    styles: [Option<usize>; 3],
    /// Its backslash is one (`draws_backslash`).
    pub backslash: bool,
}

impl Faces {
    /// The picture of `ch` (width, height, xmin, ymin, coverage), `face`
    /// with 1 for bold and 2 for italic.  A style the font has no face for
    /// is made: bold by a second stroke beside the first, italic by a slant.
    pub fn draw(&self, ch: char, face: u8, px: f32) -> (usize, usize, i32, i32, Vec<u8>) {
        let (bold, italic) = (face & 1 != 0, face & 2 != 0);
        let has = |n: usize| self.styles[n - 1].filter(|&k| self.faces[k].lookup_glyph_index(ch) != 0);
        let (k, embolden, slant) = match (bold, italic) {
            (false, false) => (0, false, false),
            (true, false) => has(1).map_or((0, true, false), |k| (k, false, false)),
            (false, true) => has(2).map_or((0, false, true), |k| (k, false, false)),
            (true, true) => match (has(3), has(1), has(2)) {
                (Some(k), ..) => (k, false, false),
                (_, Some(k), _) => (k, false, true),
                (_, _, Some(k)) => (k, true, false),
                _ => (0, true, true),
            },
        };
        let (m, bitmap) = self.faces[k].rasterize(ch, px);
        let mut p = (m.width, m.height, m.xmin, m.ymin, bitmap);
        if embolden {
            p = emboldened(p, ((px / 14.0).round() as usize).max(1));
        }
        if slant {
            p = slanted(p);
        }
        p
    }
}

type Picture = (usize, usize, i32, i32, Vec<u8>);

fn emboldened((w, h, xmin, ymin, b): Picture, by: usize) -> Picture {
    if w == 0 {
        return (w, h, xmin, ymin, b);
    }
    let nw = w + by;
    let mut out = vec![0u8; nw * h];
    for y in 0..h {
        for x in 0..w {
            for d in 0..=by {
                let o = &mut out[y * nw + x + d];
                *o = (*o).max(b[y * w + x]);
            }
        }
    }
    (nw, h, xmin, ymin, out)
}

/// Slanted by one pixel to the right for every five up from the base line.
fn slanted((w, h, xmin, ymin, b): Picture) -> Picture {
    if w == 0 || h == 0 {
        return (w, h, xmin, ymin, b);
    }
    // the shift of the row `y` (0 the top one)
    let shift = |y: usize| (ymin + (h - 1 - y) as i32).div_euclid(5);
    let (low, high) = (shift(h - 1), shift(0));
    let nw = w + (high - low) as usize;
    let mut out = vec![0u8; nw * h];
    for y in 0..h {
        let at = y * nw + (shift(y) - low) as usize;
        out[at..at + w].copy_from_slice(&b[y * w..(y + 1) * w]);
    }
    (nw, h, xmin + low, ymin, out)
}

/// How much the letters of `f` look like letters, from about 0 to 1: a
/// font of signs (boxes, Greek, a symbol font) has other pictures in their
/// places, and a screen in it could not be read, nor the way back found.
/// Each letter is laid over that of the built-in font, both in 8x8 fields.
fn looks_latin(f: &Font) -> f32 {
    static MODEL: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono.ttf");
    let Some(model) = load_font(MODEL.to_vec(), 0) else { return 1.0 };
    let fields = |f: &Font, c: char| {
        let (m, b) = f.rasterize(c, 48.0);
        let mut v = [0f32; 64];
        for (y, row) in b.chunks(m.width.max(1)).enumerate() {
            for (x, &a) in row.iter().enumerate() {
                v[y * 8 / m.height * 8 + x * 8 / m.width] += a as f32;
            }
        }
        let mean = v.iter().sum::<f32>() / 64.0;
        v.map(|x| x - mean)
    };
    let letters = "HLTEXSRC";
    let sum: f32 = letters
        .chars()
        .map(|c| {
            let (a, b) = (fields(f, c), fields(&model, c));
            let dot = |a: &[f32; 64], b: &[f32; 64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
            dot(&a, &b) / (dot(&a, &a) * dot(&b, &b)).sqrt().max(1.0)
        })
        .sum();
    sum / letters.len() as f32
}

/// Does `f` draw `ch` as a backslash?  Japanese and Korean fonts (MS
/// Gothic, GulimChe) have the sign of the yen or the won in the place of
/// `\`, so that a path read `C:¥DOCS¥*.*`: the screen takes the backslash
/// of the built-in font then.  (A backslash has nothing at its upper right
/// and nothing at its lower left; the arms and strokes of ¥ and ₩ are there.)
pub(crate) fn draws_backslash(f: &Font, ch: char) -> bool {
    let (m, b) = f.rasterize(ch, 60.0);
    if m.width < 3 || m.height < 3 {
        return false;
    }
    let ink = |x0: usize, x1: usize, y0: usize, y1: usize| (y0..y1).any(|y| (x0..x1).any(|x| b[y * m.width + x] > 100));
    let (w, h) = (m.width, m.height);
    ink(0, w / 2, 0, h / 3) && ink(w / 2, w, h - h / 3, h) && !ink(w - w / 3, w, 0, h / 4) && !ink(0, w / 3, h - h / 4, h)
}

/// Why `f` cannot be the screen font (None: it can).
fn unfit(f: &Font) -> Option<&'static str> {
    if ('!'..='~').any(|c| f.lookup_glyph_index(c) == 0) {
        return Some("does not have all letters and signs");
    }
    let adv = f.metrics('M', 100.0).advance_width;
    if adv <= 0.0 || ('!'..='~').any(|c| (f.metrics(c, 100.0).advance_width - adv).abs() > 0.5) {
        return Some("is not monospaced");
    }
    let Some(lm) = f.horizontal_line_metrics(100.0) else { return Some("has no line height") };
    let aspect = adv / (lm.ascent - lm.descent).max(1.0);
    if !(0.3..=1.0).contains(&aspect) {
        return Some("has letters of an unusual shape");
    }
    (looks_latin(f) < 0.45).then_some("has signs in the place of the letters")
}

/// How well the style of a face goes with `bold` and `italic` (None: not).
fn suits(style: &str, bold: bool, italic: bool) -> Option<u8> {
    let s = style.to_lowercase();
    let is_italic = s.contains("italic") || s.contains("oblique");
    let weight = s.replace("italic", "").replace("oblique", "");
    let weight = weight.trim();
    if is_italic != italic {
        return None;
    }
    match (bold, weight) {
        (true, "bold") => Some(3),
        (false, "" | "regular" | "normal" | "roman" | "book") => Some(3),
        (false, "medium" | "text") => Some(2),
        (false, w) if !w.contains("bold") && !w.contains("black") && !w.contains("heavy") => Some(1),
        _ => None,
    }
}

fn face_of(family: &str, bold: bool, italic: bool) -> Option<&'static FontFace> {
    // (the first of the best)
    let mut best: Option<(u8, &FontFace)> = None;
    for f in installed().iter().filter(|f| f.family.eq_ignore_ascii_case(family)) {
        if let Some(n) = suits(&f.style, bold, italic).filter(|&n| best.is_none_or(|b| n > b.0)) {
            best = Some((n, f));
        }
    }
    best.map(|b| b.1)
}

fn is_file(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    name.contains(['/', '\\']) || [".ttf", ".otf", ".ttc"].iter().any(|x| l.ends_with(x))
}

thread_local! {
    /// The font just chosen in Setup, for the window that takes it next.
    static CHOSEN: std::cell::Cell<Option<(String, Faces)>> = const { std::cell::Cell::new(None) };
}

/// The screen font `name` (a family or a font file), or why it cannot be one.
pub fn load(name: &str) -> Result<Faces, String> {
    let name = name.trim();
    if let Some((_, f)) = CHOSEN.take().filter(|(n, _)| n == name) {
        return Ok(f);
    }
    let gone = || format!("The font {name} is not there");
    let read = |path: &Path, index: u32| std::fs::read(path).ok().map(|d| load_font(d, index));
    let regular = if is_file(name) {
        read(Path::new(name), 0).ok_or_else(gone)?
    } else {
        let f = face_of(name, false, false).ok_or_else(gone)?;
        read(&f.path, f.index).ok_or_else(gone)?
    };
    let regular = regular.ok_or_else(|| format!("{name} is not a font this program can read"))?;
    if let Some(why) = unfit(&regular) {
        return Err(format!("{name} {why}"));
    }
    let mut out = Faces { backslash: draws_backslash(&regular, '\\'), faces: vec![regular], styles: [None; 3] };
    if !is_file(name) {
        let adv = |f: &Font| f.metrics('M', 100.0).advance_width;
        for (n, (bold, italic)) in [(true, false), (false, true), (true, true)].into_iter().enumerate() {
            let font = face_of(name, bold, italic).and_then(|f| read(&f.path, f.index)).flatten();
            // (a face as wide as the regular one)
            if let Some(f) = font.filter(|f| (adv(f) - adv(&out.faces[0])).abs() <= 0.5) {
                out.styles[n] = Some(out.faces.len());
                out.faces.push(f);
            }
        }
    }
    Ok(out)
}

/// Does the font file call this face monospaced (the `post` table, or the
/// PANOSE numbers of `OS/2`)?  Only these tables are read.
fn says_fixed(f: &FontFace) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let read = || -> Option<bool> {
        let mut file = std::fs::File::open(&f.path).ok()?;
        let mut at = |off: u64, len: usize| -> Option<Vec<u8>> {
            file.seek(SeekFrom::Start(off)).ok()?;
            let mut b = vec![0u8; len];
            file.read_exact(&mut b).ok()?;
            Some(b)
        };
        let be32 = |b: &[u8], o: usize| u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let base = if at(0, 4)? == b"ttcf" { be32(&at(12 + 4 * f.index as u64, 4)?, 0) as u64 } else { 0 };
        let n = at(base + 4, 2)?;
        for k in 0..u16::from_be_bytes([n[0], n[1]]).min(64) as u64 {
            let r = at(base + 12 + 16 * k, 16)?;
            let off = be32(&r, 8) as u64;
            if &r[..4] == b"post" && be32(&at(off + 12, 4)?, 0) != 0 {
                return Some(true);
            }
            if &r[..4] == b"OS/2" {
                let p = at(off + 32, 4)?;
                if p[0] == 2 && p[3] == 9 {
                    return Some(true);
                }
            }
        }
        Some(false)
    };
    read().unwrap_or(false)
}

/// The monospaced families of the system (looked for once).
fn families() -> &'static Vec<String> {
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    LIST.get_or_init(|| {
        let mut v: Vec<String> = Vec::new();
        for f in installed() {
            // (`.SF NS Mono`: a font macOS keeps to itself; `@…`: vertical writing)
            if !f.family.starts_with(['.', '@']) && !v.last().is_some_and(|l| l.eq_ignore_ascii_case(&f.family)) && face_of(&f.family, false, false).is_some_and(says_fixed) {
                v.push(f.family.clone());
            }
        }
        v
    })
}

pub fn name_shown(setting: &str) -> String {
    if setting.is_empty() { BUILT_IN.into() } else { setting.into() }
}

/// Take `name` (empty: the built-in font) as the screen font, if it can be.
pub fn choose(wp: &mut Wp, name: &str) {
    let mut name = name.trim().trim_matches('"').trim().to_string();
    // a file: with its whole path, for the next start is from elsewhere
    if is_file(&name) {
        let p = wp.resolve_path(&name);
        let p = if p.is_absolute() { p } else { std::path::absolute(&p).unwrap_or(p) };
        name = p.to_string_lossy().into_owned();
    }
    if !name.is_empty() {
        match load(&name) {
            Err(e) => {
                wp.flash(&format!("ERROR: {e}"));
                return;
            }
            Ok(f) if wp.settings.screen_font != name => CHOSEN.set(Some((name.clone(), f))),
            Ok(_) => {}
        }
    }
    crate::setup::change(wp, |s| s.screen_font = name.clone());
    wp.flash(&format!("NOTE: Screen font: {}", name_shown(&name)));
}

struct FontPick {
    /// The built-in font (""), the one in use when it is not in the list
    /// of the system, and those of the system.
    names: Vec<String>,
    sel: usize,
    top: usize,
    search: Option<String>,
    focus: crate::dlg::Focus,
}

const KEYS: [(char, &str); 3] = [('1', "~Select"), ('2', "~Font File..."), ('N', "~Name Search")];

pub fn list(wp: &Wp) -> Box<dyn Screen> {
    let used = &wp.settings.screen_font;
    let mut names = vec![String::new()];
    if !used.is_empty() && !families().iter().any(|f| f.eq_ignore_ascii_case(used)) {
        names.push(used.clone());
    }
    names.extend(families().iter().cloned());
    let sel = names.iter().position(|n| n.eq_ignore_ascii_case(used)).unwrap_or(0);
    let top = (sel + 1).saturating_sub(crate::fontsetup::list_rows(wp.rows));
    Box::new(FontPick { names, sel, top, search: None, focus: crate::dlg::Focus::new(0) })
}

impl Screen for FontPick {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.names.len() - 1);
        if double { self.input(wp, &Input::Char('1')) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(keys) = crate::fontsetup::focus_key(&mut self.focus, i, &KEYS, self.search.is_some()) {
            return crate::fontsetup::feed(self, wp, keys);
        }
        if self.search.is_none() {
            match i {
                Input::Char('1' | 's' | 'S') | Input::Func(Func::Enter) => {
                    choose(wp, &self.names[self.sel].clone());
                    return Outcome::Keep;
                }
                Input::Char('2' | 'f' | 'F') => {
                    let old = if is_file(&wp.settings.screen_font) { wp.settings.screen_font.clone() } else { String::new() };
                    return Outcome::Push(Prompt::for_file("Font file (.ttf, .otf, .ttc):", &old, |wp, s| {
                        let s = s?;
                        if !s.trim().is_empty() {
                            choose(wp, &s);
                        }
                        None
                    }));
                }
                // (5.1: Space goes back too)
                Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
                Input::Func(Func::Exit | Func::Cancel | Func::Esc) | Input::Char('0') => return Outcome::Close,
                _ => {}
            }
        }
        let shown: Vec<String> = self.names.iter().map(|n| name_shown(n)).collect();
        crate::fontsetup::list_keys(i, shown.len(), crate::fontsetup::list_rows(wp.rows), &mut self.sel, &mut self.top, &mut self.search, &shown);
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let used = &wp.settings.screen_font;
        let rows: Vec<String> = self.names.iter().map(|n| format!("{} {}", if n.eq_ignore_ascii_case(used) { '*' } else { ' ' }, name_shown(n))).collect();
        // (a message has no status line of its own on the full screen of 5.1)
        let info = match &wp.message {
            Some(m) if !crate::dlg::on() => m.trim_start_matches("NOTE: ").to_string(),
            _ if self.names.iter().any(|n| n.eq_ignore_ascii_case(used)) => "* = in use.  The monospaced fonts of the system.".into(),
            _ => format!("In use: {used}"),
        };
        let title = if crate::dlg::on() { "Screen Font" } else { "Setup: Screen Font" };
        crate::fontsetup::draw_list_focus(wp, g, title, "Fonts", &rows, self.sel, self.top, &KEYS, &info, self.search.as_deref(), self.focus);
    }
}

#[cfg(test)]
pub(crate) fn score(data: &[u8]) -> f32 {
    looks_latin(&load_font(data.to_vec(), 0).unwrap())
}

#[cfg(test)]
pub(crate) fn check_styles() {
    assert_eq!(suits("Regular", false, false), Some(3));
    assert_eq!(suits("Bold", true, false), Some(3));
    assert_eq!(suits("Bold Italic", true, true), Some(3));
    assert_eq!(suits("Italic", false, true), Some(3));
    assert_eq!(suits("SemiLight", false, false), Some(1));
    assert_eq!((suits("Bold", false, false), suits("SemiBold", true, false), suits("Italic", false, false)), (None, None, None));
    // a bar one pixel wide and ten high, on the base line
    let bar = (1usize, 10usize, 2i32, 0i32, vec![255u8; 10]);
    let (w, h, xmin, _, b) = emboldened(bar.clone(), 1);
    assert_eq!((w, h, xmin, b.len()), (2, 10, 2, 20));
    let (w, h, xmin, _, b) = slanted(bar);
    // the foot stays, the top is one pixel further right
    assert_eq!((w, h, xmin, b[0], b[1], b[18], b[19]), (2, 10, 2, 0, 255, 255, 0));
}
