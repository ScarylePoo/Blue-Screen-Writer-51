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
    ("Setup: Display", "UBNVOHWTMA"),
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

/// The colours of the boxes of the colour scheme in use.  The colours of
/// the black-and-white screen (`mono::BOXES`) also write the buttons
/// between parentheses, as 6.2 does on a monochrome screen.
pub fn set_boxes(b: [(u8, u8); 5]) {
    BOXES.with(|c| c.set(b));
    PARENS.with(|c| c.set(b == crate::mono::BOXES));
}

thread_local! {
    static PARENS: Cell<bool> = const { Cell::new(false) };
}

/// Are the buttons written between parentheses (black and white)?
pub fn parens() -> bool {
    PARENS.with(|c| c.get())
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
    button_hit(wp, g, x, y, label, selected, Some(HitAction::Input(key)))
}

/// A button whose click does `hit` (`None`: a button that is not
/// available now, shown dim); `~` in the label marks its letter.
/// Returns the column behind it.
pub fn button_hit(wp: &Wp, g: &mut Grid, x: usize, y: usize, label: &str, selected: bool, hit: Option<HitAction>) -> usize {
    if parens() {
        return paren_button(wp, g, x, y, label, selected, hit);
    }
    let st = if hit.is_none() { dim_on(BTN) } else if selected { SEL } else { BTN };
    let e = g.text_mn(x, y, &format!(" {label} "), st, st);
    if let Some(hit) = hit {
        wp.hit(y, x, e, hit);
    }
    e
}

/// A button on the black-and-white screen, as 6.2 shows it there: the
/// label between parentheses in the colour of the box, the one Enter
/// chooses in reverse, `(` ` Print ` `)`.  The parentheses stand on the
/// blanks around the button when they are free, else on its own blanks.
/// A button that is not available has no parentheses and no bright letter.
fn paren_button(wp: &Wp, g: &mut Grid, x: usize, y: usize, label: &str, selected: bool, hit: Option<HitAction>) -> usize {
    let n = width(label);
    let e = x + n + 2;
    let free = |g: &Grid, c: usize| g.get(c, y).is_some_and(|c| c.ch == ' ' && c.bg == BOX.bg);
    let outside = x > 0 && free(g, x - 1) && free(g, e);
    let (l, r) = if outside { (x - 1, e) } else { (x, e - 1) };
    let Some(hit) = hit else {
        let plain: String = label.chars().filter(|&c| c != '~').collect();
        g.fill_row(y, x, e, ' ', BOX);
        g.text(x + 1, y, plain.trim_end(), BOX);
        return e;
    };
    g.put(l, y, '(', BOX);
    g.put(r, y, ')', BOX);
    let (st, mn) = if selected { (SEL, SEL) } else { (BOX, MN) };
    if outside {
        g.text_mn(x, y, &format!(" {label} "), st, mn);
    } else {
        g.fill_row(y, x + 1, e - 1, ' ', BOX);
        g.text_mn(x + 1, y, label.trim_end(), st, mn);
    }
    wp.hit(y, l, r + 1, hit);
    e
}

/// The colour of a choice that is not available now: dim on the ground
/// of `st` (dark grey, or light grey where the ground is dark itself).
/// On the black-and-white screen there is no grey: the choice is plain
/// text, and what tells it from the others is the letter that is not
/// bright (as 6.2 shows it on a monochrome screen).
pub fn dim_on(st: Style) -> Style {
    if parens() {
        return Style { fg: BOX.fg, bg: st.bg, flags: st.flags };
    }
    let dark = crate::mono::lum(resolve(st.bg)) < 110;
    Style { fg: if dark { pal::LGRAY } else { pal::DGRAY }, bg: st.bg, flags: st.flags }
}

/// The colour of a choice of a box that is not available now.
pub fn dim() -> Style {
    dim_on(BOX)
}

/// A choice of a box that is not available now, `1. Label`: dim, its
/// letter not marked, no mouse.  Returns the column behind it.
pub fn choice_off(g: &mut Grid, x: usize, y: usize, key: char, label: &str) -> usize {
    let st = dim();
    let c = g.text(x, y, &format!("{key}. "), st);
    g.text_mn(c, y, label, st, st)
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

/// The boxes whose items 6.2 sets in groups, single-spaced, with a blank
/// line between the groups: box title and the keys of the items a blank
/// line follows ("" = no blank lines between the items at all).  The
/// items of every other box stand on every second line, as in Setup.
const GROUPS: [(&str, &str); 12] = [
    ("Format", "47"),
    ("Line Format", "123458"),
    ("Page Format", "137"),
    ("Margin Format", "246"),
    ("Document Format", "3467"),
    ("Character Format", "1234V"),
    ("Other Format", "249"),
    ("Environment", "57"),
    ("Mark", "13479"),
    ("Window", "358"),
    ("Writing Tools", ""),
    ("Move", ""),
];

/// Where the items of a box stand, as in 6.2: a blank line above the
/// first and below the last (before the buttons), the items on every
/// second line or in their groups (`GROUPS`) when the box has room for
/// it in `rows` screen rows, else one below the other.
pub struct Spacing {
    /// Lines between the top frame line and the first item (0 or 1).
    pub top: usize,
    /// Line of each item below the first item's line.
    pub at: Vec<usize>,
    /// Lines from the first item's line to the line after the last.
    pub body: usize,
}

impl Spacing {
    /// `items`: key and number of lines of each item, in the order of the box.
    pub fn new(title: &str, items: &[(char, usize)], rows: usize) -> Spacing {
        let t: String = title.chars().filter(|&c| c != '~').collect();
        let breaks = GROUPS.iter().find(|g| g.0 == t.trim()).map(|g| g.1);
        let gap = |k: usize| k + 1 < items.len() && breaks.is_none_or(|b| b.contains(items[k].0));
        let lay = |gaps: bool| {
            let mut at = Vec::with_capacity(items.len());
            let mut r = 0;
            for (k, it) in items.iter().enumerate() {
                at.push(r);
                r += it.1 + usize::from(gaps && gap(k));
            }
            (at, r)
        };
        // frame, the blank line above and below the items, the buttons
        let room = rows.saturating_sub(2);
        let (at, body) = lay(true);
        if body + 5 <= room {
            return Spacing { top: 1, at, body };
        }
        let (at, body) = lay(false);
        Spacing { top: usize::from(body + 5 <= room), at, body }
    }

    /// The height of the box: frame, blank lines, items and the button line.
    pub fn height(&self) -> usize {
        self.top + self.body + 4
    }
}

/// The letter after `~` in a label, in lower case.
pub fn mnemonic(label: &str) -> Option<char> {
    label.split_once('~').and_then(|(_, r)| r.chars().next()).map(|m| m.to_ascii_lowercase())
}
