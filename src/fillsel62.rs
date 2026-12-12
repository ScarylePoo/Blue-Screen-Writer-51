//! Two boxes of the 6.2 interface as 6.2 draws them: Fill Styles (the
//! list of the fills, from the document; 1 Select, 2 Create, 3 Edit,
//! 4 Delete, N Name Search) and Color Selection (the palette, 2 Shade
//! (% of Color), 3 Custom Color, N Name Search).  Table Lines (Fill) and
//! Graphics, Fill Styles (Alt-F9, 4) share the first; the colours of a
//! fill and of the lines of a table use the second.
//!
//! What the program does not have is shown dim and passed over by Tab:
//! the Personal and the Shared Library, Copy, Save, Retrieve, Options and
//! Graphics Mode.  The library of fills is the program's own: the shades
//! of 10 to 100 % and the patterns (marked •); the document's own fill
//! styles (Create, Edit, Delete) follow them.
//!
//! A colour is kept as red, green and blue: a shade of a palette colour
//! is that colour mixed with white (Red at 50 % is 255,128,128).

use super::*;
use crate::dlg;
use crate::linefill::{Fill, FillKind, Rgb3};
use crate::linefill_ui::Done;
use crate::ui::HitAction;
use std::cell::Cell;
use std::rc::Rc;

/// The colour of a value (`100`, the numbers of red, green, blue).
const VALUE: Style = dlg::MN;

/// A list with a scroll bar as 6.2 draws it: the frame at (x, y), `w`
/// wide inside, `rows` entries high; `top` the first entry shown of `n`.
pub(crate) fn list_frame(g: &mut Grid, x: usize, y: usize, w: usize, rows: usize, top: usize, n: usize, title: &str) {
    let right = x + w + 1;
    g.put(x, y, '┌', dlg::BOX);
    g.fill_row(y, x + 1, right, '─', dlg::BOX);
    g.put(right, y, '┬', dlg::BOX);
    g.put(right + 1, y, '─', dlg::BOX);
    g.put(right + 2, y, '┐', dlg::BOX);
    if !title.is_empty() {
        g.text_mn(x + 5, y, title, dlg::BOX, dlg::MN);
    }
    for r in 0..rows {
        let row = y + 1 + r;
        g.put(x, row, '│', dlg::BOX);
        g.put(right, row, '│', dlg::BOX);
        g.put(right + 2, row, '│', dlg::BOX);
        // (the scroll bar: the arrows at its ends, the part shown solid)
        let c = if r == 0 {
            '↑'
        } else if r + 1 == rows {
            '↓'
        } else {
            let span = rows.saturating_sub(2).max(1);
            let (a, b) = if n <= rows { (0, span) } else { (top * span / n, ((top + rows) * span).div_ceil(n)) };
            if (a..b.max(a + 1)).contains(&(r - 1)) { '█' } else { '▒' }
        };
        g.put(right + 1, row, c, dlg::BOX);
    }
    let by = y + 1 + rows;
    g.put(x, by, '└', dlg::BOX);
    g.fill_row(by, x + 1, right, '─', dlg::BOX);
    g.put(right, by, '┴', dlg::BOX);
    g.put(right + 1, by, '─', dlg::BOX);
    g.put(right + 2, by, '┘', dlg::BOX);
}

/// The first entry shown so that `cur` can be seen.
pub(crate) fn top_for(cur: usize, rows: usize, n: usize) -> usize {
    let rows = rows.max(1);
    cur.saturating_sub(rows - 1).min(n.saturating_sub(rows))
}

/// A choice on the right of a list, `1. Label` (`→` before the one Enter
/// chooses); dim (`off`), it takes no mouse.
fn choice(wp: &Wp, g: &mut Grid, x: usize, y: usize, key: char, label: &str, arrow: bool, off: bool, nums: bool) {
    if off {
        let st = dlg::dim();
        if nums {
            g.text(x, y, &format!("{key}."), st);
        }
        g.text_mn(x + 3, y, label, st, st);
        return;
    }
    if nums {
        g.text(x, y, &format!("{key}."), dlg::MN);
    }
    if arrow {
        g.put(x + 2, y, '→', dlg::MN);
    }
    let e = g.text_mn(x + 3, y, label, dlg::BOX, dlg::MN);
    wp.hit(y, x, e, HitAction::Input(Input::Char(key)));
}

// ============================================================ Fill Styles

/// An entry of the list of fills: its name, from the library (•), and
/// the fill (`None`: no fill).
struct FillEntry {
    name: String,
    lib: bool,
    fill: Option<Fill>,
}

/// The fills of the list: [None], the library (shades of 10 to 100 %,
/// the patterns), then the document's own fill styles.
fn fill_entries(doc: &crate::doc::Document) -> Vec<FillEntry> {
    let mut v = vec![FillEntry { name: "[None]".into(), lib: false, fill: None }];
    v.extend((1..=10).map(|k| FillEntry { name: format!("{}% Shaded Fill", k * 10), lib: true, fill: Some(Fill::gray((k * 10) as u8)) }));
    v.extend(crate::linefill::PATTERN_NAMES.iter().enumerate().map(|(k, n)| FillEntry { name: n.to_string(), lib: true, fill: Some(Fill { kind: FillKind::Pattern(k as u8), pct: 0, fg: None, bg: None, angle: 0 }) }));
    v.extend(doc.fill_defs.iter().map(|(n, f)| FillEntry { name: n.clone(), lib: false, fill: Some(*f) }));
    v
}

/// The entry of the list a fill is (its colours left aside): the
/// document's style of that name first, else the library's.
fn fill_pos(list: &[FillEntry], f: Option<Fill>) -> usize {
    let plain = |f: Fill| Fill { fg: None, bg: None, ..f };
    let Some(f) = f.filter(|f| f.kind != FillKind::None) else { return 0 };
    if let Some(k) = list.iter().position(|e| !e.lib && e.fill == Some(f)) {
        return k;
    }
    let shade = |f: Fill| if f.kind == FillKind::Shade { Fill::gray(((f.pct as usize).div_ceil(10).clamp(1, 10) * 10) as u8) } else { f };
    list.iter().position(|e| e.lib && e.fill.map(plain) == Some(shade(plain(f)))).unwrap_or(0)
}

/// The box Fill Styles.
pub(crate) struct FillStyles {
    /// the entry chosen (shared with Create and Edit, which put it on
    /// the style they keep)
    cur: Rc<Cell<usize>>,
    /// what Select does with the fill chosen (none: Graphics, Fill
    /// Styles, where the box only keeps the document's styles)
    done: Option<Done<Option<Fill>>>,
    /// 0 the list, 1 Close
    focus: dlg::Focus,
    /// Name Search: what has been typed
    search: Option<String>,
}

/// Fill Styles, the list on `cur` (the fill in use).
pub(crate) fn fill_styles_box(wp: &Wp, cur: Option<Fill>, done: Option<Done<Option<Fill>>>) -> Box<dyn Screen> {
    let list = fill_entries(&wp.ed_ref().doc);
    Box::new(FillStyles { cur: Rc::new(Cell::new(fill_pos(&list, cur))), done, focus: dlg::Focus::new(0), search: None })
}

/// Create Fill Style or Edit Fill Style: the name, then the fill (its
/// style, shading, colours) in the screen of linefill_ui; F7 there keeps
/// it under that name among the document's styles, and the list of Fill
/// Styles (under these two) shows it chosen.
fn style_editor(name: String, f: Fill, cur: Rc<Cell<usize>>) -> Box<dyn Screen> {
    let title = if name.is_empty() { "Create Fill Style" } else { "Edit Fill Style" };
    crate::screens::Prompt::new("Style name:", &name, move |wp, s| {
        let n = s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())?;
        let cur = cur.clone();
        Some(crate::linefill_ui::fill_screen(
            wp,
            title,
            f,
            Rc::new(move |wp, f| {
                let e = wp.ed();
                e.snapshot();
                crate::linefill::set_fill_def(&mut e.doc, &n, f);
                e.dirty();
                wp.after_edit();
                let list = fill_entries(&wp.ed_ref().doc);
                if let Some(k) = list.iter().position(|x| !x.lib && x.fill.is_some() && x.name.eq_ignore_ascii_case(&n)) {
                    cur.set(k);
                }
            }),
        ))
    })
}

/// The choices on the right: key, label, available (from the list of
/// the document).
const FILL_CHOICES: [(char, &str); 9] = [('1', "~Select"), ('2', "~Create..."), ('3', "~Edit..."), ('4', "~Delete"), ('5', "Co~py..."), ('6', "Sa~ve..."), ('7', "~Retrieve..."), ('8', "~Options..."), ('N', "~Name Search")];

impl FillStyles {
    fn list(&self, wp: &Wp) -> Vec<FillEntry> {
        fill_entries(&wp.ed_ref().doc)
    }

    /// The entry chosen (within the list as it is now).
    fn at(&self, wp: &Wp) -> usize {
        self.cur.get().min(self.list(wp).len().saturating_sub(1))
    }

    /// Is choice `k` of `FILL_CHOICES` available for the entry chosen?
    /// (Edit and Delete: a style of the document's own.)
    fn avail(&self, wp: &Wp, k: usize) -> bool {
        let own = self.list(wp).get(self.at(wp)).is_some_and(|e| !e.lib && e.fill.is_some());
        match k {
            0 | 1 | 8 => true,
            2 | 3 => own,
            _ => false,
        }
    }

    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        if !self.avail(wp, k) {
            return Outcome::Keep;
        }
        let list = self.list(wp);
        let at = self.at(wp);
        match k {
            0 => {
                if let (Some(d), Some(e)) = (&self.done, list.get(at)) {
                    d(wp, e.fill);
                }
                Outcome::Close
            }
            1 => Outcome::Push(style_editor(String::new(), Fill::gray(10), self.cur.clone())),
            2 => Outcome::Push(style_editor(list[at].name.clone(), list[at].fill.unwrap_or_default(), self.cur.clone())),
            3 => {
                let first = list.iter().take_while(|e| e.lib || e.fill.is_none()).count();
                let e = wp.ed();
                if let Some(k) = at.checked_sub(first).filter(|k| *k < e.doc.fill_defs.len()) {
                    e.snapshot();
                    e.doc.fill_defs.remove(k);
                    e.dirty();
                    wp.after_edit();
                }
                self.cur.set(at.saturating_sub(1));
                Outcome::Keep
            }
            _ => {
                self.search = Some(String::new());
                Outcome::Keep
            }
        }
    }
}

impl Screen for FillStyles {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.list(wp).len();
        if let Some(s) = &mut self.search {
            // Name Search: the letters typed find the first name they start
            match i {
                Input::Char(c) if !c.is_control() => s.push(*c),
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => {
                    self.search = None;
                    return Outcome::Keep;
                }
                _ => {
                    self.search = None;
                    return self.input(wp, i);
                }
            }
            let t = s.to_lowercase();
            if let Some(k) = self.list(wp).iter().position(|e| e.name.trim_start_matches('[').to_lowercase().starts_with(&t)) {
                self.cur.set(k);
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Exit) => return if self.focus.is(0) { self.act(wp, 0) } else { Outcome::Close },
            _ => {}
        }
        // (on the list the arrows move in it; Tab goes between it and Close)
        let list_key = self.focus.is(0) && matches!(i, Input::Func(Func::Up | Func::Down | Func::Left | Func::Right));
        if !list_key && self.focus.key(i, 2) {
            return Outcome::Keep;
        }
        let at = self.at(wp);
        let last = n.saturating_sub(1);
        match i {
            Input::Func(Func::Up) => self.cur.set(at.saturating_sub(1)),
            Input::Func(Func::Down) => self.cur.set((at + 1).min(last)),
            Input::Func(Func::PgUp) => self.cur.set(at.saturating_sub(8)),
            Input::Func(Func::PgDn) => self.cur.set((at + 8).min(last)),
            Input::Func(Func::Home) => self.cur.set(0),
            Input::Func(Func::End) => self.cur.set(last),
            Input::Func(Func::Enter) | Input::Char(' ') => return if self.focus.is(0) { self.act(wp, 0) } else { Outcome::Close },
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                if let Some(k) = FILL_CHOICES.iter().position(|(key, l)| key.to_ascii_lowercase() == lc || dlg::mnemonic(l) == Some(lc)) {
                    return self.act(wp, k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n == usize::MAX {
            return Outcome::Close;
        }
        self.cur.set(n);
        self.focus.at = 0;
        if double { self.act(wp, 0) } else { Outcome::Keep }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let list = self.list(wp);
        let w = 78.min(g.cols.saturating_sub(2)).max(20);
        // (the list as high as the screen lets it be, nine entries at most)
        let rows = g.rows.saturating_sub(10).clamp(1, 9);
        let h = rows + 8;
        let (x, y) = dlg::place(g, w, h);
        let x = x.min(g.cols.saturating_sub(w + 2));
        dlg::frame(g, x, y, w, h, "Fill Styles");
        let nums = self.search.is_none();
        // List Styles From: the document; the libraries are not in this program
        g.text(x + 2, y + 1, "List Styles From:", dlg::BOX);
        g.text(x + 21, y + 1, "(■) ", dlg::BOX);
        g.text_mn(x + 25, y + 1, "Documen~t", dlg::BOX, dlg::BOX);
        for (cx, label) in [(35, "( ) Personal ~Library"), (57, "( ) S~hared Library")] {
            g.text_mn(x + cx, y + 1, label, dlg::dim(), dlg::dim());
        }
        let lw = w.saturating_sub(28).clamp(8, 50);
        let at = self.at(wp);
        let top = top_for(at, rows, list.len());
        list_frame(g, x + 2, y + 2, lw, rows, top, list.len(), "");
        let mut cur = None;
        for r in 0..rows {
            let Some(e) = list.get(top + r) else { break };
            let row = y + 3 + r;
            let on = top + r == at;
            let st = if on && self.focus.is(0) { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, x + 3, x + 3 + lw, ' ', st);
            if e.lib {
                g.put(x + 4, row, '•', st);
            }
            let name: String = e.name.chars().take(lw.saturating_sub(3)).collect();
            g.text(x + 5, row, &name, st);
            wp.hit(row, x + 3, x + 3 + lw, HitAction::Select(top + r));
            if on {
                cur = Some((x + 3, row));
            }
        }
        // the choices on the right
        let cx = x + lw + 7;
        for (k, (key, label)) in FILL_CHOICES.iter().enumerate() {
            let row = y + 3 + k;
            if row >= y + 3 + rows {
                break;
            }
            choice(wp, g, cx, row, *key, label, k == 0, !self.avail(wp, k), nums);
        }
        g.put(x + 4, y + rows + 4, '•', dlg::BOX);
        g.text(x + 6, y + rows + 4, "Denotes library style", dlg::BOX);
        if let Some(s) = &self.search {
            let e = g.text(x + 4, y + rows + 5, "Name Search: ", dlg::BOX);
            let e = g.text(e, y + rows + 5, s, VALUE);
            cur = Some((e, y + rows + 5));
        }
        let by = y + h - 2;
        dlg::button_hit(wp, g, x + w - 16, by, "Close", self.focus.is(1), Some(HitAction::Select(usize::MAX)));
        if self.focus.is(1) && self.search.is_none() {
            cur = Some((x + w - 15, by));
        }
        g.cursor = cur;
    }
}

// ======================================================== Color Selection

/// The palette of 6.2: name and red, green, blue.
pub(crate) const PALETTE: [(&str, Rgb3); 8] = [
    ("Black", (0, 0, 0)),
    ("Red", (255, 0, 0)),
    ("Green", (0, 255, 0)),
    ("Blue", (0, 0, 255)),
    ("Cyan", (0, 255, 255)),
    ("Magenta", (255, 0, 255)),
    ("Yellow", (255, 255, 0)),
    ("White", (255, 255, 255)),
];

/// A colour at `pct` % of its strength: mixed with white.
pub(crate) fn shade(c: Rgb3, pct: u8) -> Rgb3 {
    let p = pct.min(100) as u32;
    let m = |v: u8| (255 - (255 - v as u32) * p / 100) as u8;
    (m(c.0), m(c.1), m(c.2))
}

/// The palette colour and shade a colour is, if it is one.
pub(crate) fn palette_of(c: Rgb3) -> Option<(usize, u8)> {
    (0..PALETTE.len()).find_map(|k| (1..=100u8).rev().find(|p| shade(PALETTE[k].1, *p) == c).map(|p| (k, p)))
}

/// The name of a colour as the boxes show it: `Red`, `Red 50%`, else the
/// name of the colours of Print Color or the mixture.
pub(crate) fn color_label(c: Option<Rgb3>, dflt: &str) -> String {
    match c {
        None => dflt.to_string(),
        Some(c) => match palette_of(c) {
            Some((k, 100)) => PALETTE[k].0.to_string(),
            // (White at any shade is white)
            Some((k, p)) if k + 1 < PALETTE.len() => format!("{} {p}%", PALETTE[k].0),
            _ => crate::linefill::color_name(Some(c)),
        },
    }
}

/// The box Color Selection.
pub(crate) struct ColorSel {
    /// the palette: name, red, green, blue (6.2's for the tables, the
    /// Color Printing Palette in use for the Font box)
    pal: Vec<(String, Rgb3)>,
    cur: usize,
    pct: u8,
    /// a colour of no palette entry, as it came (until another is chosen)
    custom: Option<Rgb3>,
    /// what `None` is: the colour that goes without saying
    dflt: Rgb3,
    done: Done<Option<Rgb3>>,
    /// the shade being typed, and whether it is as it came (selected:
    /// the first key takes its place; left so, nothing changes)
    field: Option<(String, bool)>,
    /// 0 the list, 1 Shade, 2 Graphics Mode (dim), 3 Close, 4 Cancel
    focus: dlg::Focus,
    search: Option<String>,
    title: String,
}

const CS_CLOSE: usize = 3;
/// What a click on the arrows of the shade, Close and Cancel give
/// `mouse_select` (above any entry of a palette).
const CS_UP: usize = usize::MAX - 3;
const CS_DOWN: usize = usize::MAX - 2;
const CS_SELECT: usize = usize::MAX - 1;
const CS_CANCEL: usize = usize::MAX;

/// The palette entry and shade a colour is, in palette `pal`: the same
/// colour, or one off by no more than the rounding of a colour kept in
/// percent (`[Color:84%,50%,50%]`, Red of the palette at 50%); the nearest
/// wins, the first of equals.
fn pal_of(pal: &[(String, Rgb3)], c: Rgb3) -> Option<(usize, u8)> {
    let off = |a: Rgb3| a.0.abs_diff(c.0).max(a.1.abs_diff(c.1)).max(a.2.abs_diff(c.2));
    let mut best: Option<(u8, usize, u8)> = None;
    for (k, e) in pal.iter().enumerate() {
        for p in (1..=100u8).rev() {
            let d = off(shade(e.1, p));
            if d <= 2 && best.is_none_or(|b| d < b.0) {
                best = Some((d, k, p));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// Color Selection for colour `cur` (`None`: `dflt`, black for a line or
/// the foreground, white for a background); `done` gets the colour
/// chosen (`None` when it is `dflt`).
pub(crate) fn color_box(title: &str, cur: Option<Rgb3>, dflt: Rgb3, done: Done<Option<Rgb3>>) -> Box<dyn Screen> {
    color_box_from(title, PALETTE.iter().map(|(n, c)| (n.to_string(), *c)).collect(), cur, dflt, done)
}

/// Color Selection with a palette of its own (`pal`: name and red, green,
/// blue; never empty: black alone if it is).
pub(crate) fn color_box_from(title: &str, mut pal: Vec<(String, Rgb3)>, cur: Option<Rgb3>, dflt: Rgb3, done: Done<Option<Rgb3>>) -> Box<dyn Screen> {
    if pal.is_empty() {
        pal.push(("Black".into(), (0, 0, 0)));
    }
    let c = cur.unwrap_or(dflt);
    let (k, pct, custom) = match pal_of(&pal, c) {
        Some((k, p)) => (k, p, None),
        None => (0, 100, Some(c)),
    };
    Box::new(ColorSel { pal, cur: k, pct, custom, dflt, done, field: None, focus: dlg::Focus::new(0), search: None, title: title.to_string() })
}

impl ColorSel {
    fn color(&self) -> Rgb3 {
        self.custom.unwrap_or_else(|| shade(self.pal[self.cur.min(self.pal.len() - 1)].1, self.pct))
    }
    fn stop(&mut self) {
        if let Some((t, false)) = self.field.take() {
            if let Ok(n) = t.trim().parse::<u32>() {
                self.pct = n.clamp(1, 100) as u8;
                self.custom = None;
            }
        }
    }
    fn select(&mut self, wp: &mut Wp) -> Outcome {
        self.stop();
        let c = self.color();
        (self.done)(wp, if c == self.dflt { None } else { Some(c) });
        Outcome::Close
    }
    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        match k {
            0 => return self.select(wp),
            1 => {
                self.focus.at = 1;
                self.field = Some((self.pct.to_string(), true));
            }
            2 => {
                // Custom Color: red, green and blue in the screen of linefill_ui
                let dflt = if self.dflt == (255, 255, 255) { "White" } else { "Black" };
                let cur = Some(self.color());
                return Outcome::Replace(crate::linefill_ui::color_screen(&self.title, dflt, cur, self.done.clone()));
            }
            _ => self.search = Some(String::new()),
        }
        Outcome::Keep
    }
    fn spin(&mut self, up: bool) {
        self.stop();
        self.pct = if up { self.pct.saturating_add(1).min(100) } else { self.pct.saturating_sub(1).max(1) };
        self.custom = None;
    }
}

const COLOR_CHOICES: [(char, &str); 4] = [('1', "~Select"), ('2', "S~hade (% of Color):"), ('3', "~Custom Color..."), ('N', "~Name Search")];

impl Screen for ColorSel {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(s) = &mut self.search {
            match i {
                Input::Char(c) if !c.is_control() => s.push(*c),
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => {
                    self.search = None;
                    return Outcome::Keep;
                }
                _ => {
                    self.search = None;
                    return self.input(wp, i);
                }
            }
            let t = s.to_lowercase();
            if let Some(k) = self.pal.iter().position(|p| p.0.to_lowercase().starts_with(&t)) {
                (self.cur, self.custom) = (k, None);
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) if self.field.is_some() => {
                self.field = None;
                return Outcome::Keep;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Exit) => return self.select(wp),
            _ => {}
        }
        if let Some((t, fresh)) = &mut self.field {
            match i {
                Input::Char(c) if c.is_ascii_digit() => {
                    if std::mem::take(fresh) {
                        t.clear();
                    }
                    if t.len() < 3 {
                        t.push(*c);
                    }
                    return Outcome::Keep;
                }
                Input::Func(Func::Backspace) => {
                    if std::mem::take(fresh) {
                        t.clear();
                    }
                    t.pop();
                    return Outcome::Keep;
                }
                // (measured on 6.2: the focus back on the list, whose
                // 1 or Enter then selects)
                Input::Func(Func::Enter) => {
                    self.stop();
                    self.focus.at = 0;
                    return Outcome::Keep;
                }
                Input::Func(Func::Up | Func::Down) => {
                    self.spin(*i == Input::Func(Func::Up));
                    self.field = Some((self.pct.to_string(), true));
                    return Outcome::Keep;
                }
                _ if dlg::is_tab(i) => self.stop(),
                _ => return Outcome::Keep,
            }
        }
        let list_key = self.focus.is(0) && matches!(i, Input::Func(Func::Up | Func::Down | Func::Left | Func::Right | Func::Home | Func::End | Func::PgUp | Func::PgDn));
        // (Tab goes as in 6.2 from the list to the buttons, past Shade,
        // which 2 reaches; Graphics Mode is not in this program: passed over)
        if !list_key && self.focus.key_skip(i, 5, |k| k == 1 || k == 2) {
            if self.focus.is(1) && dlg::is_tab(i) {
                self.field = Some((self.pct.to_string(), true));
            }
            return Outcome::Keep;
        }
        let n = self.pal.len();
        match i {
            Input::Func(Func::Up) => (self.cur, self.custom) = (self.cur.saturating_sub(1), None),
            Input::Func(Func::Down) => (self.cur, self.custom) = ((self.cur + 1).min(n - 1), None),
            Input::Func(Func::Home | Func::PgUp) => (self.cur, self.custom) = (0, None),
            Input::Func(Func::End | Func::PgDn) => (self.cur, self.custom) = (n - 1, None),
            Input::Func(Func::Enter) | Input::Char(' ') => {
                return match self.focus.at {
                    1 => self.act(wp, 1),
                    4 => Outcome::Close,
                    _ => self.select(wp),
                };
            }
            // (on a button 6.2 shows the 1 at the list, not at Select)
            Input::Char('1') if !self.focus.is(0) => self.focus.at = 0,
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                if let Some(k) = COLOR_CHOICES.iter().position(|(key, l)| key.to_ascii_lowercase() == lc || dlg::mnemonic(l) == Some(lc)) {
                    return self.act(wp, k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        match n {
            CS_UP | CS_DOWN => self.spin(n == CS_UP),
            CS_SELECT => return self.select(wp),
            CS_CANCEL => return Outcome::Close,
            _ if n < self.pal.len() => {
                (self.cur, self.custom, self.focus.at) = (n, None, 0);
                if double {
                    return self.select(wp);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (64.min(g.cols.saturating_sub(2)).max(20), 18.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        // (measured on 6.2: one column left of the middle, columns 7 to 70)
        let x = x.saturating_sub(1);
        dlg::frame(g, x, y, w, h, "Color Selection");
        // (6.2: the numbers of the choices while the list has the focus;
        // on a button the 1 stands at the list instead)
        let nums = self.field.is_none() && self.search.is_none() && self.focus.is(0);
        let rows = h.saturating_sub(7).clamp(1, 11);
        let top = top_for(self.cur, rows, self.pal.len());
        list_frame(g, x + 2, y + 2, 22, rows, top, self.pal.len(), "");
        if self.focus.at >= 2 && self.search.is_none() {
            g.text(x + 4, y + 2, "1. ", dlg::MN);
        }
        g.text_mn(x + 7, y + 2, "~Palette Colors", dlg::BOX, dlg::MN);
        let mut cur = None;
        for r in 0..rows {
            let Some(p) = self.pal.get(top + r) else { break };
            let row = y + 3 + r;
            let on = top + r == self.cur && self.custom.is_none();
            let st = if on && self.focus.is(0) { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, x + 3, x + 25, ' ', st);
            g.text(x + 3, row, &p.0.chars().take(22).collect::<String>(), st);
            wp.hit(row, x + 3, x + 25, HitAction::Select(top + r));
            if on && self.focus.is(0) {
                cur = Some((x + 3, row));
            }
        }
        let cx = x + 30;
        for (k, (key, label)) in COLOR_CHOICES.iter().enumerate() {
            let row = y + 3 + k;
            let typing = k == 1 && self.field.is_some();
            if typing {
                g.text_mn(cx + 3, row, label, VALUE, VALUE);
            } else if k == 1 && self.focus.is(1) && nums {
                if nums {
                    g.text(cx, row, "2.", dlg::MN);
                }
                dlg::label(g, cx + 3, row, label, true);
                cur = Some((cx + 3, row));
            } else {
                choice(wp, g, cx, row, *key, label, k == 0 && nums, false, nums);
            }
        }
        // the shade, its arrows
        let vx = cx + 24;
        match &self.field {
            Some((t, fresh)) => {
                let fresh = *fresh;
                g.fill_row(y + 4, vx, vx + 4, ' ', VALUE);
                let e = g.text(vx, y + 4, t, if fresh { dlg::SEL } else { VALUE });
                cur = Some((if fresh { vx } else { e }, y + 4));
            }
            None => {
                g.text(vx, y + 4, &self.pct.to_string(), VALUE);
            }
        }
        g.text(vx + 5, y + 4, "▲▼", VALUE);
        wp.hit(y + 4, vx + 5, vx + 6, HitAction::Select(CS_UP));
        wp.hit(y + 4, vx + 6, vx + 7, HitAction::Select(CS_DOWN));
        // red, green and blue of the colour
        let c = self.color();
        for (k, (name, v)) in [("Red", c.0), ("Green", c.1), ("Blue", c.2)].into_iter().enumerate() {
            let row = y + 10 + k;
            if row + 2 >= y + h {
                break;
            }
            g.text(cx + 2, row, name, dlg::BOX);
            // (6.2: the number from the 14th column on, not right-aligned)
            g.text(cx + 13, row, &v.to_string(), VALUE);
        }
        if let Some(s) = &self.search {
            let e = g.text(cx, y + 8, "Name Search: ", dlg::BOX);
            let e = g.text(e, y + 8, s, VALUE);
            cur = Some((e, y + 8));
        }
        let by = y + h - 2;
        // (Graphics Mode shows the colours as a picture: not in this program)
        dlg::button_hit(wp, g, x + 3, by, "~Graphics Mode", false, None);
        dlg::button_hit(wp, g, x + w - 21, by, "Close", self.focus.is(CS_CLOSE), Some(HitAction::Select(CS_SELECT)));
        dlg::button_hit(wp, g, x + w - 11, by, "Cancel", self.focus.is(4), Some(HitAction::Select(CS_CANCEL)));
        if cur.is_none() {
            cur = Some(match self.focus.at {
                4 => (x + w - 10, by),
                CS_CLOSE => (x + w - 20, by),
                _ => (x + 3, y + 3),
            });
        }
        g.cursor = cur;
    }
}
