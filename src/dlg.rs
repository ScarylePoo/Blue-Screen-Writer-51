//! The dialog-box look of the 6.x interface (Setup, Display, Interface):
//! menus float over the document as boxes instead of taking the whole
//! screen or the bottom line.  Only the drawing differs; keys, numbers
//! and what the menus do stay the same.

use crate::grid::{Grid, Rgb, Style, pal};
use crate::keys::Input;
use crate::ui::{HitAction, Wp};
use std::cell::Cell;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
}

/// Is the dialog-box interface on?  (Per thread: the program's one UI
/// thread; every test has its own.)
pub fn on() -> bool {
    ON.with(|c| c.get())
}

pub fn set(on: bool) {
    ON.with(|c| c.set(on));
}

thread_local! {
    static SHOW_EXTRAS: Cell<bool> = const { Cell::new(true) };
}

/// Are the choices that come from 6.x shown in the 5.1 menus?  (Setup,
/// Display; always in the 6.x interface.)  Hiding them leaves the 5.1
/// menus exactly as 5.1 has them; the features stay reachable through
/// the 6.x interface and the keys of their own.
pub fn extras() -> bool {
    on() || SHOW_EXTRAS.with(|c| c.get())
}

pub fn set_extras(show: bool) {
    SHOW_EXTRAS.with(|c| c.set(show));
}

/// The 6.x choices of the full-screen 5.1 menus: menu title and keys.
const EXTRA_ITEMS: [(&str, &str); 14] = [
    ("Character Format", "V"),
    ("Styles", "LP"),
    ("Styles: Edit", "B"),
    ("Setup: Initial Settings", "F"),
    ("Format: Page Numbering", "MECV"),
    ("Format: Suppress (this page only)", "WM"),
    ("Table Options", "56LB"),
    ("Format", "MQ"),
    ("Format: Line", "BP"),
    ("Format: Page", "WEBVLDGT"),
    ("Setup: Environment", "LROGD"),
    ("Setup: Display", "UBNVOHWTM"),
    ("Setup: Location of Files", "TG"),
    ("Format: Other", "ETRNF"),
];

/// Is the choice `key` of the 5.1 menu `title` one to hide now?
pub fn hidden(title: &str, key: char) -> bool {
    !extras() && EXTRA_ITEMS.iter().any(|(t, keys)| *t == title && keys.contains(key))
}

// The colours of the boxes come from the colour scheme: the styles below
// hold place-holder colours that become the scheme's colours when the
// screen is turned into pixels (`resolve`).
const MARK: u32 = 0x0100_0000;
const fn slot(k: u32) -> Rgb {
    Rgb(MARK | k)
}
/// The box and its text (standard: black on light gray).
pub const BOX: Style = Style::new(slot(0), slot(1));
/// Titles, numbers and mnemonic letters (red on light gray).
pub const MN: Style = Style::new(slot(2), slot(3));
/// The button (or list entry) Enter chooses (white on red).
pub const SEL: Style = Style::new(slot(4), slot(5));
/// The other buttons (light gray on blue).
pub const BTN: Style = Style::new(slot(6), slot(7));
const SHADOW: Style = Style::new(slot(8), slot(9));

/// The standard colours of the five (foreground, background as 0-15).
pub const STANDARD: [(u8, u8); 5] = [(0, 7), (4, 7), (15, 4), (7, 1), (8, 0)];

thread_local! {
    static BOXES: Cell<[(u8, u8); 5]> = const { Cell::new(STANDARD) };
}

/// The colours of the boxes of the colour scheme in use.
pub fn set_boxes(b: [(u8, u8); 5]) {
    BOXES.with(|c| c.set(b));
}

/// A place-holder colour of the box styles as the colour of the scheme;
/// any other colour as it is.
pub fn resolve(c: Rgb) -> Rgb {
    if c.0 & 0xFF00_0000 != MARK {
        return c;
    }
    let k = (c.0 & 0xFF) as usize;
    let (f, b) = BOXES.with(|x| x.get())[(k / 2).min(4)];
    pal::ALL[(if k % 2 == 0 { f } else { b }) as usize & 15]
}

pub fn resolve_style(s: Style) -> Style {
    Style { fg: resolve(s.fg), bg: resolve(s.bg), flags: s.flags }
}

/// Where a box of `w` x `h` cells stands: centred, below the menu bar.
pub fn place(g: &Grid, w: usize, h: usize) -> (usize, usize) {
    let (w, h) = (w.min(g.cols), h.min(g.rows));
    ((g.cols - w) / 2, ((g.rows.saturating_sub(h)) / 2).max(usize::from(g.rows > h)))
}

/// A box with a double frame, its title in the top line and a shadow.
pub fn frame(g: &mut Grid, x: usize, y: usize, w: usize, h: usize, title: &str) {
    if w < 2 || h < 2 {
        return;
    }
    for r in y..(y + h).min(g.rows) {
        g.fill_row(r, x, (x + w).min(g.cols), ' ', BOX);
        // the shadow: two cells to the right, one line below
        if r > y {
            for c in (x + w)..(x + w + 2).min(g.cols) {
                shade(g, c, r);
            }
        }
    }
    if y + h < g.rows {
        for c in (x + 2)..(x + w + 2).min(g.cols) {
            shade(g, c, y + h);
        }
    }
    let (x1, y1) = (x + w - 1, y + h - 1);
    for c in x + 1..x1 {
        g.put(c, y, '═', BOX);
        g.put(c, y1, '═', BOX);
    }
    for r in y + 1..y1 {
        g.put(x, r, '║', BOX);
        g.put(x1, r, '║', BOX);
    }
    g.put(x, y, '╔', BOX);
    g.put(x1, y, '╗', BOX);
    g.put(x, y1, '╚', BOX);
    g.put(x1, y1, '╝', BOX);
    let t: String = title.chars().filter(|&c| c != '~').collect();
    let t = t.trim().trim_end_matches(':').trim();
    if !t.is_empty() && t.chars().count() + 4 <= w {
        let c = x + (w - t.chars().count() - 2) / 2;
        g.put(c, y, ' ', BOX);
        let e = g.text(c + 1, y, t, MN);
        g.put(e, y, ' ', BOX);
    }
}

/// A cell of the shadow keeps its character, darkened.
fn shade(g: &mut Grid, c: usize, r: usize) {
    let ch = if c < g.cols && r < g.rows { g.cells[r * g.cols + c].ch } else { ' ' };
    g.put(c, r, ch, SHADOW);
}

/// A button; returns the column behind it.
pub fn button(wp: &Wp, g: &mut Grid, x: usize, y: usize, label: &str, selected: bool, key: Input) -> usize {
    let st = if selected { SEL } else { BTN };
    let e = g.text(x, y, &format!(" {label} "), st);
    wp.hit(y, x, e, HitAction::Input(key));
    e
}

/// The width of a label without its mnemonic mark.
pub fn width(s: &str) -> usize {
    s.chars().filter(|&c| c != '~').count()
}

/// A single-line box inside a dialog (a list or a group), its title in the top line.
pub fn inner(g: &mut Grid, x: usize, y: usize, w: usize, h: usize, title: &str) {
    if w < 2 || h < 2 {
        return;
    }
    for r in 0..h {
        let (a, m, b) = if r == 0 { ('┌', '─', '┐') } else if r == h - 1 { ('└', '─', '┘') } else { ('│', ' ', '│') };
        g.fill_row(y + r, x, x + w, m, BOX);
        g.put(x, y + r, a, BOX);
        g.put(x + w - 1, y + r, b, BOX);
    }
    if !title.is_empty() {
        g.text_mn(x + 2, y, title, BOX, MN);
    }
}

/// A choice of a dialog, `1. Label` (`→` marks the one Enter chooses); the
/// mouse presses its key.  Returns the column behind it.
pub fn choice(wp: &Wp, g: &mut Grid, x: usize, y: usize, key: char, label: &str, dflt: bool) -> usize {
    let c = g.text(x, y, &format!("{key}."), MN);
    let c = g.text(c, y, if dflt { "→" } else { " " }, BOX);
    let e = g.text_mn(c, y, label, BOX, MN);
    wp.hit(y, x, e, HitAction::Input(Input::Char(key.to_ascii_lowercase())));
    e
}

/// The letter after `~` in a label, in lower case.
pub fn mnemonic(label: &str) -> Option<char> {
    label.split_once('~').and_then(|(_, r)| r.chars().next()).map(|m| m.to_ascii_lowercase())
}
