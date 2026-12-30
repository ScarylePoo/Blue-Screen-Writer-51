//! Rasterises a [`Grid`] into a 0x00RRGGBB pixel buffer using TrueType
//! fonts (fontdue).  Bold / italic use real font faces.

use crate::grid::*;
use fontdue::{Font, FontSettings};
use std::collections::HashMap;

static FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono.ttf");
static FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono-Bold.ttf");
static FONT_ITALIC: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono-Oblique.ttf");
static FONT_BOLD_ITALIC: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono-BoldOblique.ttf");

struct Glyph {
    w: usize,
    h: usize,
    xmin: i32,
    ymin: i32,
    bitmap: Vec<u8>,
}

pub struct Renderer {
    fonts: [Font; 4],
    /// The font chosen in Setup (Display, Screen Font); what it lacks comes
    /// from the built-in one.
    own: Option<crate::screenfont::Faces>,
    /// Windows fonts for characters the screen font lacks (Hebrew, …),
    /// loaded on first need.
    fallback: Option<Vec<Font>>,
    cache: HashMap<(char, u8, u32), Glyph>,
    pub cell_w: usize,
    pub cell_h: usize,
    pub off_x: usize,
    pub off_y: usize,
    /// Pixels kept free at each edge of the window (see `margin_px`).
    pub margin: usize,
    px: f32,
    /// The size of the built-in font (that of `px`, unless a font is chosen
    /// whose letters are narrower).
    px_built_in: f32,
    ascent: f32,
    /// Draw bold/italic/underline as real typography (true) or only as
    /// colours like DOS text mode (false).
    pub typographic: bool,
    /// With typography: bold also in heavy letters (Setup: Display, Bold
    /// on Screen).  Otherwise bold shows by its colour only, as on the
    /// DOS text screen, except on the black-and-white screen black letters
    /// on white (a reverse bar), which no colour can brighten.
    pub bold_heavy: bool,
    /// Own RGB values of the 16 colours (custom colour set), if any.
    pub palette: Option<[u32; 16]>,
    /// The black-and-white screen: underlines show also without
    /// typography (as on a monochrome display), and nothing is red.
    pub mono: bool,
}

impl Renderer {
    pub fn new() -> Renderer {
        let load = |b: &[u8]| Font::from_bytes(b, FontSettings::default()).expect("font");
        Renderer {
            fonts: [load(FONT_REGULAR), load(FONT_BOLD), load(FONT_ITALIC), load(FONT_BOLD_ITALIC)],
            own: None,
            fallback: None,
            cache: HashMap::new(),
            cell_w: 9,
            cell_h: 18,
            off_x: 0,
            off_y: 0,
            margin: 0,
            px: 14.0,
            px_built_in: 14.0,
            ascent: 12.0,
            typographic: true,
            bold_heavy: false,
            palette: None,
            mono: false,
        }
    }

    /// Is a character with `flags` in `fg` on `bg` (pixels) drawn in the
    /// heavy letters of the bold font?  (See `bold_heavy`.)
    pub(crate) fn heavy(&self, flags: u8, fg: u32, bg: u32) -> bool {
        let dark_on_light = crate::mono::lum(Rgb(fg)) < crate::mono::lum(Rgb(bg));
        self.typographic && flags & F_BOLD != 0 && (self.bold_heavy || (self.mono && dark_on_light))
    }

    /// The screen font: a family installed on the system or a font file
    /// (empty: the built-in font).  With an error the built-in one is used.
    pub fn set_font(&mut self, name: &str) -> Result<(), String> {
        self.cache.clear();
        self.own = None;
        if !name.trim().is_empty() {
            self.own = Some(crate::screenfont::load(name)?);
        }
        Ok(())
    }

    /// The font whose measures the cells have.
    fn main(&self) -> &Font {
        self.own.as_ref().map_or(&self.fonts[0], |o| &o.faces[0])
    }

    /// Width/height ratio of a character cell for the screen font.
    pub fn cell_aspect(&self) -> f32 {
        let font = self.main();
        let lm = font.horizontal_line_metrics(1.0).unwrap();
        let line = (lm.ascent - lm.descent) * 1.05;
        let adv = font.metrics('M', 1.0).advance_width;
        adv / line
    }

    /// Recompute cell metrics to fit `cols×rows` into `w×h` pixels less
    /// the margin at the four edges.
    pub fn fit(&mut self, w: usize, h: usize, cols: usize, rows: usize) {
        let m = self.margin.min(w / 8).min(h / 8);
        let (w, h) = (w - 2 * m, h - 2 * m);
        let ch = (h / rows).max(8);
        let lm = self.main().horizontal_line_metrics(1.0).unwrap();
        let line = lm.ascent - lm.descent;
        let adv = self.main().metrics('M', 1.0).advance_width;
        // A fixed text screen in a window much wider than it (maximized,
        // or over the whole screen): the cells keep their shape and the
        // screen stands in the middle, instead of letters spaced far apart.
        let natural = ch as f32 * adv / (line * 1.05);
        let cw = (w / cols).min((natural * 1.1).ceil() as usize).max(4);
        let px_h = ch as f32 / (line * 1.05);
        let px_w = cw as f32 / adv;
        let px = px_h.min(px_w).max(6.0);
        if (px - self.px).abs() > 0.01 || cw != self.cell_w || ch != self.cell_h {
            self.cache.clear();
        }
        self.px = px;
        // (wider letters than the chosen font's would run into the next cell)
        self.px_built_in = if self.own.is_some() { px.min(cw as f32 / self.fonts[0].metrics('M', 1.0).advance_width) } else { px };
        self.cell_w = cw;
        self.cell_h = ch;
        let lm = self.main().horizontal_line_metrics(px).unwrap();
        let used = lm.ascent - lm.descent;
        self.ascent = lm.ascent + ((ch as f32 - used) / 2.0).max(0.0);
        self.off_x = m + w.saturating_sub(cw * cols) / 2;
        self.off_y = m + h.saturating_sub(ch * rows) / 2;
    }

    /// The row beside pixel `x`, `y` when it is in the window margin to the
    /// left of the text screen (None: anywhere else).
    pub fn left_margin_row(&self, x: f64, y: f64, rows: usize) -> Option<usize> {
        let cy = (y - self.off_y as f64) / self.cell_h as f64;
        (x >= 0.0 && x < self.off_x as f64 && cy >= 0.0 && (cy as usize) < rows).then_some(cy as usize)
    }

    /// The text cell at pixel `x`, `y` of the window (None: in the margin
    /// or past the grid).
    pub fn cell_at(&self, x: f64, y: f64, cols: usize, rows: usize) -> Option<(usize, usize)> {
        let cx = (x - self.off_x as f64) / self.cell_w as f64;
        let cy = (y - self.off_y as f64) / self.cell_h as f64;
        if cx < 0.0 || cy < 0.0 {
            return None;
        }
        let (c, row) = (cx as usize, cy as usize);
        if c < cols && row < rows { Some((c, row)) } else { None }
    }

    fn glyph(&mut self, ch: char, face: u8) -> &Glyph {
        // face bit 4: Japanese paragraph (only matters for CJK fonts)
        let jp = face & 4 != 0;
        let face = face & 3;
        let key = (ch, face | if jp { 4 } else { 0 }, self.px.to_bits());
        if let Some(own) = self.own.as_ref().filter(|o| !self.cache.contains_key(&key) && o.faces[0].lookup_glyph_index(ch) != 0 && (ch != '\\' || o.backslash)) {
            let (w, h, xmin, ymin, bitmap) = own.draw(ch, face, self.px);
            self.cache.insert(key, Glyph { w, h, xmin, ymin, bitmap });
        }
        if !self.cache.contains_key(&key) {
            let mut font = &self.fonts[face as usize];
            if font.lookup_glyph_index(ch) == 0 && face != 0 {
                font = &self.fonts[0];
            }
            let mut px = self.px_built_in;
            if font.lookup_glyph_index(ch) == 0 && crate::cjk::is_cjk(ch) {
                if let Some(f) = cjk_font(ch, jp) {
                    font = f;
                    // fill two cells (one for halfwidth forms), not taller than a cell
                    let cols = if crate::cjk::is_wide(ch) { 2.0 } else { 1.0 };
                    let lm = f.horizontal_line_metrics(1.0).map(|l| l.ascent - l.descent).unwrap_or(1.2);
                    px = (self.cell_w as f32 * cols * 0.92).min(self.cell_h as f32 / lm);
                }
            } else if font.lookup_glyph_index(ch) == 0 && !ch.is_ascii() {
                if self.fallback.is_none() {
                    self.fallback = Some(load_fallback_fonts());
                }
                if let Some(f) = self.fallback.as_ref().unwrap().iter().find(|f| f.lookup_glyph_index(ch) != 0) {
                    font = f;
                }
            }
            let (m, bitmap) = font.rasterize(ch, px);
            self.cache.insert(key, Glyph { w: m.width, h: m.height, xmin: m.xmin, ymin: m.ymin, bitmap });
        }
        &self.cache[&key]
    }

    /// Box-drawing and block characters are drawn geometrically so they
    /// join seamlessly across cells, like on a real text-mode screen.
    fn draw_box_char(buf: &mut [u32], stride: usize, x0: usize, y0: usize, cw: usize, ch_: usize, c: char, fg: u32) -> bool {
        let t = (ch_ / 16).max(1);
        let cx = x0 + cw / 2;
        let cy = y0 + ch_ / 2;
        // a filled rectangle, clipped to the cell
        let mut rect = |xa: usize, ya: usize, xb: usize, yb: usize| {
            for y in ya.max(y0)..yb.min(y0 + ch_) {
                for x in xa.max(x0)..xb.min(x0 + cw) {
                    buf[y * stride + x] = fg;
                }
            }
        };
        // arms to the left, right, up, down: 0 none, 1 single, 2 double
        let (l, r, u, d): (u8, u8, u8, u8) = match c {
            '─' => (1, 1, 0, 0),
            '│' => (0, 0, 1, 1),
            '═' => (2, 2, 0, 0),
            '║' => (0, 0, 2, 2),
            '█' | '▀' | '▄' | '▌' | '▐' => {
                match c {
                    '█' => rect(x0, y0, x0 + cw, y0 + ch_),
                    '▀' => rect(x0, y0, x0 + cw, y0 + ch_ / 2),
                    '▄' => rect(x0, y0 + ch_ / 2, x0 + cw, y0 + ch_),
                    '▌' => rect(x0, y0, x0 + cw / 2, y0 + ch_),
                    _ => rect(x0 + cw / 2, y0, x0 + cw, y0 + ch_),
                }
                return true;
            }
            // table lines: thick and extra thick
            '━' | '▬' => {
                let th = if c == '━' { 3 * t } else { (6 * t).min(ch_ / 2).max(3 * t + 1) };
                let top = cy + t / 2 - th / 2;
                rect(x0, top, x0 + cw, top + th);
                return true;
            }
            '┃' | '▮' => {
                let th = if c == '┃' { 3 * t } else { (6 * t).min(cw * 2 / 3).max(3 * t + 1) };
                let left = (cx + t / 2).saturating_sub(th / 2);
                rect(left, y0, left + th, y0 + ch_);
                return true;
            }
            // … dashed (two dashes a cell) and dotted (four dots)
            '╌' | '┈' => {
                let (period, on) = if c == '╌' { ((cw / 2).max(2), (cw / 3).max(1)) } else { ((cw / 4).max(2), (cw / 8).max(1)) };
                for x in 0..cw {
                    if x % period < on {
                        rect(x0 + x, cy, x0 + x + 1, cy + t);
                    }
                }
                return true;
            }
            '╎' | '┊' => {
                let (period, on) = if c == '╎' { ((ch_ / 2).max(2), (ch_ / 3).max(1)) } else { ((ch_ / 4).max(2), (ch_ / 8).max(1)) };
                for y in 0..ch_ {
                    if y % period < on {
                        rect(cx, y0 + y, cx + t, y0 + y + 1);
                    }
                }
                return true;
            }
            '\u{2500}'..='\u{257f}' => {
                let Some((arms, k)) = BOX_SETS.iter().find_map(|(arms, set)| set.iter().position(|x| *x == c).map(|k| (arms, k))) else { return false };
                let (h, v) = (1 + (k & 1) as u8, 1 + (k >> 1) as u8);
                (arms[0] as u8 * h, arms[1] as u8 * h, arms[2] as u8 * v, arms[3] as u8 * v)
            }
            _ => return false,
        };
        // the two strokes of a double line are `gap` away from the middle
        let gap = (t * 2) as isize;
        let strokes = |style: u8| -> &'static [isize] { if style == 2 { &[-1, 1] } else { &[0] } };
        // where a stroke ends at the middle of the cell (see `rule_end`)
        let end = |arm: u8, side: isize, opp: u8, before: u8, after: u8| -> isize {
            let (a, b) = if side < 0 { (before, after) } else { (after, before) };
            rule_end(arm == 2, opp != 0, a == 2, b == 2) as isize * gap
        };
        let (cxi, cyi) = (cx as isize, cy as isize);
        for (arm, opp, left) in [(l, r, true), (r, l, false)] {
            if arm == 0 {
                continue;
            }
            for &side in strokes(arm) {
                let y = (cyi + side * gap) as usize;
                let e = end(arm, side, opp, u, d);
                if left {
                    rect(x0, y, (cxi - e) as usize + t, y + t);
                } else {
                    rect((cxi + e) as usize, y, x0 + cw, y + t);
                }
            }
        }
        for (arm, opp, up) in [(u, d, true), (d, u, false)] {
            if arm == 0 {
                continue;
            }
            for &side in strokes(arm) {
                let x = (cxi + side * gap) as usize;
                let e = end(arm, side, opp, l, r);
                if up {
                    rect(x, y0, x + t, (cyi - e) as usize + t);
                } else {
                    rect(x, (cyi + e) as usize, x + t, y0 + ch_);
                }
            }
        }
        true
    }

    pub fn render(&mut self, g: &Grid, buf: &mut [u32], w: usize, h: usize, blink_on: bool, bg: u32) {
        // the last step from a colour to a pixel: the custom palette
        let own = self.palette;
        let rgb = |c: Rgb| match (&own, crate::dlg::resolve(c)) {
            (Some(p), c) => pal::remap(c.0, p),
            (None, c) => c.0,
        };
        let bg = rgb(Rgb(bg));
        for p in buf.iter_mut() {
            *p = bg;
        }
        let cw = self.cell_w;
        let chh = self.cell_h;
        for row in 0..g.rows {
            // backgrounds first: a double-width (CJK) glyph covers two cells
            for col in 0..g.cols {
                let cell = g.cells[row * g.cols + col];
                let x0 = self.off_x + col * cw;
                let y0 = self.off_y + row * chh;
                if x0 + cw > w || y0 + chh > h {
                    continue;
                }
                for y in y0..y0 + chh {
                    buf[y * w + x0..y * w + x0 + cw].fill(rgb(cell.bg));
                }
            }
            for col in 0..g.cols {
                let cell = g.cells[row * g.cols + col];
                let x0 = self.off_x + col * cw;
                let y0 = self.off_y + row * chh;
                if x0 + cw > w || y0 + chh > h {
                    continue;
                }
                let visible = !(cell.flags & F_BLINK != 0 && !blink_on);
                // '\0' = right half of a double-width character
                if cell.ch != ' ' && cell.ch != '\0' && visible {
                    let fg = rgb(cell.fg);
                    if !Self::draw_box_char(buf, w, x0, y0, cw, chh, cell.ch, fg) {
                        let face = if self.typographic {
                            self.heavy(cell.flags, fg, rgb(cell.bg)) as u8 | (((cell.flags & F_ITALIC != 0) as u8) << 1)
                        } else {
                            0
                        };
                        let ascent = self.ascent;
                        let wide = crate::cjk::is_wide(cell.ch);
                        let g = self.glyph(cell.ch, face | if cell.flags & F_JA != 0 { 4 } else { 0 });
                        let gx = if wide {
                            x0 as i32 + (2 * cw as i32 - g.w as i32) / 2
                        } else {
                            x0 as i32 + g.xmin + ((cw as i32 - (g.w as i32 + g.xmin.max(0))) / 2).max(0).min(1)
                        };
                        let gy = y0 as i32 + ascent.round() as i32 - g.h as i32 - g.ymin;
                        for yy in 0..g.h {
                            let py = gy + yy as i32;
                            if py < y0 as i32 || py >= (y0 + chh) as i32 {
                                continue;
                            }
                            for xx in 0..g.w {
                                let px = gx + xx as i32;
                                if px < 0 || px >= w as i32 {
                                    continue;
                                }
                                let a = g.bitmap[yy * g.w + xx] as u32;
                                if a == 0 {
                                    continue;
                                }
                                let idx = py as usize * w + px as usize;
                                buf[idx] = blend(buf[idx], fg, a);
                            }
                        }
                    }
                }
                if visible && (self.typographic || self.mono) {
                    let fg = rgb(cell.fg);
                    let t = (chh / 16).max(1);
                    if cell.flags & (F_UNDER | F_DUNDER) != 0 {
                        let y = y0 + chh - 2 * t;
                        for k in 0..t {
                            buf[(y + k) * w + x0..(y + k) * w + x0 + cw].fill(fg);
                        }
                        if cell.flags & F_DUNDER != 0 {
                            let y = y0 + chh - 4 * t;
                            for k in 0..t {
                                buf[(y + k) * w + x0..(y + k) * w + x0 + cw].fill(fg);
                            }
                        }
                    }
                    if cell.flags & F_STRIKE != 0 {
                        let y = y0 + chh / 2;
                        for k in 0..t {
                            buf[(y + k) * w + x0..(y + k) * w + x0 + cw].fill(fg);
                        }
                    }
                }
            }
        }
        // spell check as you type: red wavy underline
        for row in 0..g.rows {
            for col in 0..g.cols {
                let cell = g.cells[row * g.cols + col];
                if cell.flags & F_SPELL == 0 {
                    continue;
                }
                let x0 = self.off_x + col * cw;
                let y0 = self.off_y + row * chh;
                if x0 + cw > w || y0 + chh > h {
                    continue;
                }
                let amp = (chh / 12).max(1);
                let base = y0 + chh - 1 - amp;
                for x in x0..x0 + cw {
                    let ph = (x / (2 * amp)) % 2;
                    let y = if ph == 0 { base } else { base + amp };
                    for yy in [y, y + 1] {
                        if yy < h {
                            buf[yy * w + x] = if self.mono { 0xFFFFFF } else { 0xFF4040 };
                        }
                    }
                }
            }
        }
        // DOS-style blinking underline cursor
        if let Some((cc, cr)) = g.cursor {
            if blink_on && cc < g.cols && cr < g.rows {
                let cell = g.cells[cr * g.cols + cc];
                let x0 = self.off_x + cc * cw;
                let y0 = self.off_y + cr * chh;
                let t = (chh / 8).max(2);
                let color = rgb(cell.fg);
                for y in y0 + chh - t - 1..y0 + chh - 1 {
                    if y < h && x0 + cw <= w {
                        buf[y * w + x0..y * w + x0 + cw].fill(color);
                    }
                }
            }
        }
    }
}

thread_local! {
    /// CJK screen fonts, loaded once per family when first needed (they are
    /// large).  Leaked so glyph lookups can borrow them for the program's life.
    static CJK_FONTS: std::cell::RefCell<HashMap<&'static str, Option<&'static Font>>> = std::cell::RefCell::new(HashMap::new());
}

/// The Windows CJK font for `ch` (Microsoft YaHei, Yu Gothic, Malgun Gothic …).
fn cjk_font(ch: char, jp: bool) -> Option<&'static Font> {
    for fam in crate::cjk::fallback_families(ch, jp) {
        let f = CJK_FONTS.with(|m| {
            *m.borrow_mut().entry(fam).or_insert_with(|| {
                // on screen the heavier Medium weight reads better (Yu Gothic
                // Regular is very thin)
                let face = crate::fonts::installed()
                    .iter()
                    .find(|f| f.family.eq_ignore_ascii_case(fam) && f.style.eq_ignore_ascii_case("Medium"))
                    .or_else(|| crate::fonts::find_face(fam, false, false))?;
                let data = std::fs::read(&face.path).ok()?;
                let font = crate::fonts::load_font(data, face.index)?;
                Some(&*Box::leak(Box::new(font)))
            })
        });
        if let Some(f) = f.filter(|f| f.lookup_glyph_index(ch) != 0) {
            return Some(f);
        }
    }
    None
}

/// Courier New (closest to the screen font), then Arial: together they cover
/// Hebrew, Arabic, Greek, Cyrillic and most symbols.
fn load_fallback_fonts() -> Vec<Font> {
    let mut v = vec![];
    // Windows, macOS and Linux names
    for fam in ["Courier New", "Arial", "Segoe UI Symbol", "Arial Unicode MS", "DejaVu Sans", "FreeSerif", "Noto Sans Hebrew", "Noto Sans Arabic", "Noto Sans Symbols"] {
        let Some(face) = crate::fonts::find_face(fam, false, false) else { continue };
        if let Ok(b) = std::fs::read(&face.path) {
            if let Some(f) = crate::fonts::load_font(b, face.index) {
                v.push(f);
            }
        }
    }
    v
}

/// The window margin in pixels for letters `cell_h` pixels high: the
/// setting is in pixels for letters 18 pixels high.
pub fn margin_px(setting: u32, cell_h: f32) -> usize {
    (setting.min(crate::settings::MAX_MARGIN) as f32 * cell_h.max(1.0) / 18.0).round() as usize
}

fn blend(dst: u32, src: u32, a: u32) -> u32 {
    let inv = 255 - a;
    let r = (((src >> 16) & 0xff) * a + ((dst >> 16) & 0xff) * inv) / 255;
    let g = (((src >> 8) & 0xff) * a + ((dst >> 8) & 0xff) * inv) / 255;
    let b = ((src & 0xff) * a + (dst & 0xff) * inv) / 255;
    (r << 16) | (g << 8) | b
}

/// Setup: Display, Bold on Screen, for the renderer: heavy letters when
/// chosen, and also when the colours in use give bold text the colour of
/// normal text (a colour set of one's own), so that bold still shows.
pub fn bold_heavy(wp: &crate::ui::Wp) -> bool {
    let t = &wp.theme;
    wp.settings.bold_heavy || t.attr[crate::doc::Attr::Bold as usize].fg == t.normal.fg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_shows_by_its_colour_only() {
        let mut r = Renderer::new();
        let (grey, white, black) = (pal::LGRAY.0, pal::WHITE.0, pal::BLACK.0);
        // colour only (the default): the normal letters, also in the boxes
        assert!(!r.heavy(F_BOLD, white, black));
        assert!(!r.heavy(F_BOLD, pal::RED.0, white));
        // black and white: black letters on white (a reverse bar) stay heavy
        r.mono = true;
        assert!(!r.heavy(F_BOLD, white, black));
        assert!(r.heavy(F_BOLD, black, white));
        assert!(!r.heavy(0, black, white));
        // colour and heavy letters
        r.mono = false;
        r.bold_heavy = true;
        assert!(r.heavy(F_BOLD, grey, black) && !r.heavy(F_ITALIC, grey, black));
        // colours only (DOS): never
        r.typographic = false;
        assert!(!r.heavy(F_BOLD, black, white));
        // the built-in colour sets show bold in a colour of its own; one's
        // own colours with bold like normal text get the heavy letters
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = crate::ui::Wp::new(80, 25);
        for c in ["her", "wp", "mono", "light", "contrast", "amber"] {
            wp.settings.colors = c.into();
            crate::schemes::load_active(&mut wp.settings);
            wp.apply_doc_theme();
            assert!(!bold_heavy(&wp), "{c}");
            assert!(wp.theme.attr[crate::doc::Attr::Bold as usize].fg != wp.theme.normal.fg, "{c}");
        }
        wp.theme.attr[crate::doc::Attr::Bold as usize] = wp.theme.normal;
        assert!(bold_heavy(&wp));
        wp.apply_doc_theme();
        wp.settings.bold_heavy = true;
        assert!(bold_heavy(&wp));
        // the setting is kept
        let back = crate::settings::Settings::parse(&wp.settings.text());
        assert!(back.bold_heavy);
    }

    #[test]
    fn a_fixed_screen_keeps_the_shape_of_its_cells_in_a_wide_window() {
        // 80x35 over a whole 1920x1080 screen: not 24 pixels a column for
        // letters 30 high, but cells of their natural width, in the middle
        let mut r = Renderer::new();
        r.fit(1920, 1080, 80, 35);
        assert_eq!(r.cell_h, 30);
        let natural = 30.0 * r.cell_aspect();
        assert!(r.cell_w as f32 <= natural * 1.1 + 1.0 && r.cell_w as f32 >= natural, "{} {natural}", r.cell_w);
        assert_eq!(r.off_x, (1920 - 80 * r.cell_w) / 2);
        assert_eq!(r.cell_at(r.off_x as f64 - 1.0, r.off_y as f64, 80, 35), None);
        assert_eq!(r.cell_at(r.off_x as f64, r.off_y as f64, 80, 35), Some((0, 0)));
    }

    #[test]
    fn the_window_margin_moves_the_grid_and_the_clicks() {
        let mut r = Renderer::new();
        r.fit(1040, 650, 80, 25);
        assert_eq!((r.off_x, r.off_y, r.cell_w, r.cell_h), (0, 0, 13, 26));
        assert_eq!(r.cell_at(0.0, 0.0, 80, 25), Some((0, 0)));
        // the standard margin: 4 pixels for letters 18 high, 6 for 26
        r.margin = margin_px(4, 26.0);
        assert_eq!(r.margin, 6);
        r.fit(1040, 650, 80, 25);
        // still 80x25, the cells a little smaller, the leftover shared
        assert_eq!((r.off_x, r.off_y, r.cell_w, r.cell_h), (40, 12, 12, 25));
        assert_eq!(r.cell_at(5.0, 5.0, 80, 25), None);
        assert_eq!(r.cell_at(39.0, 30.0, 80, 25), None);
        assert_eq!(r.cell_at(40.0, 12.0, 80, 25), Some((0, 0)));
        assert_eq!(r.cell_at(40.0 + 12.0 * 5.0 + 11.0, 12.0 + 25.0 * 3.0 + 1.0, 80, 25), Some((5, 3)));
        assert_eq!(r.cell_at(40.0 + 12.0 * 80.0, 100.0, 80, 25), None);
        assert_eq!(r.cell_at(100.0, 12.0 + 25.0 * 25.0, 80, 25), None);
        // the margin left of the text: its row (for clicks there), nowhere else
        assert_eq!(r.left_margin_row(5.0, 12.0 + 25.0 * 3.0 + 1.0, 25), Some(3));
        assert_eq!(r.left_margin_row(39.0, 12.0, 25), Some(0));
        assert_eq!(r.left_margin_row(40.0, 30.0, 25), None);
        assert_eq!(r.left_margin_row(5.0, 5.0, 25), None);
        assert_eq!(r.left_margin_row(5.0, 12.0 + 25.0 * 25.0, 25), None);
        // a grid that grows with the window: at most one column and row fewer
        for (w, h, ch) in [(1600usize, 900usize, 30usize), (1280, 1000, 20), (3840, 2100, 44)] {
            let cw = ch / 2;
            let m = margin_px(4, ch as f32);
            assert!(w / cw - (w - 2 * m) / cw <= 1 && h / ch - (h - 2 * m) / ch <= 1, "{w}x{h}");
        }
        // none: the old look; a margin never takes more than an eighth
        assert_eq!(margin_px(0, 40.0), 0);
        r.margin = 500;
        r.fit(800, 400, 80, 25);
        assert_eq!((r.off_x, r.off_y), (50 + (700 - 80 * r.cell_w) / 2, 50 + (300 - 25 * 12) / 2));
    }
}
