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

/// A label whose letter (`~`) is not the same in the two interfaces: the
/// one of the real 5.1, else the one of 6.2.
pub fn by_ui(l51: &'static str, l62: &'static str) -> &'static str {
    if on() { l62 } else { l51 }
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
    ("Setup: Display", "UBNVOHWPGA"),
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
    let Some((w, h)) = clamp(g, x, y, w, h) else { return };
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
        // (as 6.2 centres it: half the box less half the title, each
        // rounded down — measured on Graphics, Create Paragraph Border,
        // Fill Style and Color, Customize Page Border, Shadow)
        let c = x + (w / 2).saturating_sub(t.chars().count() / 2 + 1);
        g.put(c, y, ' ', BOX);
        let e = g.text(c + 1, y, t, MN);
        g.put(e, y, ' ', BOX);
    }
}

/// The size of a box at `x`, `y` cut to the grid: no more than two cells
/// beyond its edge (its lines and shadow there are not seen anyway), so a
/// size gone wrong (a subtraction below zero on a tiny screen) cannot make
/// the drawing loop for ever.  `None`: nothing of it to draw.
fn clamp(g: &Grid, x: usize, y: usize, w: usize, h: usize) -> Option<(usize, usize)> {
    if w < 2 || h < 2 || x >= g.cols || y >= g.rows {
        return None;
    }
    Some((w.min(g.cols - x + 2), h.min(g.rows - y + 2)))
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

/// One button of the bottom row of a box (`buttons`): its label (`~`
/// before its letter), whether Enter chooses it now (the focus), and what
/// a click does (`None`: not available now, dim).
pub struct Btn<'a> {
    pub label: &'a str,
    pub on: bool,
    pub hit: Option<HitAction>,
}

impl<'a> Btn<'a> {
    /// A button whose click gives the box `key`.
    pub fn key(label: &'a str, on: bool, key: Input) -> Btn<'a> {
        Btn { label, on, hit: Some(HitAction::Input(key)) }
    }
    /// A button whose click does `hit` (`None`: dim).
    pub fn hit(label: &'a str, on: bool, hit: Option<HitAction>) -> Btn<'a> {
        Btn { label, on, hit }
    }
}

/// The columns a button of the bottom row takes: its label with a blank on
/// either side; OK as wide as Cancel (`   OK   `), as 6.2 draws it.
pub fn button_w(label: &str) -> usize {
    if label == "OK" { 8 } else { width(label) + 2 }
}

/// The bottom row of buttons of a box, as 6.2 sets it (measured on 6.2's
/// boxes): to the right, the last one two blanks before the box's right
/// frame line (column `right`), two blanks between them, OK as wide as
/// Cancel (`   OK   ` `  ` ` Cancel `), the one Enter chooses white on
/// red; on the black-and-white screen between parentheses (`button_hit`).
/// The mouse takes each button.  Returns the column each starts at (on a
/// screen too narrow, those that do not fit start at 0 and are not drawn).
pub fn buttons(wp: &Wp, g: &mut Grid, right: usize, y: usize, row: &[Btn]) -> Vec<usize> {
    let mut at = vec![0; row.len()];
    let mut fits = vec![false; row.len()];
    let mut end = Some(right.saturating_sub(2));
    for (k, b) in row.iter().enumerate().rev() {
        let Some(x) = end.and_then(|e| e.checked_sub(button_w(b.label))) else { break };
        at[k] = x;
        fits[k] = true;
        end = x.checked_sub(2);
    }
    for (k, b) in row.iter().enumerate() {
        if fits[k] {
            let label = if b.label == "OK" { "  OK  " } else { b.label };
            button_hit(wp, g, at[k], y, label, b.on, b.hit.clone());
        }
    }
    at
}

/// OK and Cancel at the bottom of the box at column `x`, `w` wide, on
/// line `y` (`buttons`): Enter chooses OK when `ok`, Cancel when
/// `cancel`; a click on OK gives the box `ok_key`, on Cancel Cancel.
/// Returns the column OK starts at.
#[allow(clippy::too_many_arguments)]
pub fn ok_cancel(wp: &Wp, g: &mut Grid, x: usize, w: usize, y: usize, ok: bool, cancel: bool, ok_key: Input) -> usize {
    let row = [Btn::key("OK", ok, ok_key), Btn::key("Cancel", cancel, Input::Func(crate::keys::Func::Cancel))];
    buttons(wp, g, (x + w).saturating_sub(1), y, &row)[0]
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
    // (the other buttons: the parentheses close round the label, `(Cancel)`;
    // a label with blanks before it, OK of a button row, `  (OK)  `)
    if !selected {
        g.fill_row(y, x, e, ' ', BOX);
        let lead = label.len() - label.trim_start().len();
        g.put(x + lead, y, '(', BOX);
        let c = g.text_mn(x + lead + 1, y, label.trim(), BOX, MN);
        g.put(c, y, ')', BOX);
        wp.hit(y, x, e, hit);
        return e;
    }
    let (st, mn) = (SEL, SEL);
    // (OK of a button row, chosen: `( OK )` in the middle of its width)
    let lead = label.len() - label.trim_start().len();
    if lead > 0 {
        g.fill_row(y, x, e, ' ', BOX);
        g.put(x + lead - 1, y, '(', BOX);
        let c = g.text_mn(x + lead, y, &format!(" {} ", label.trim()), st, mn);
        g.put(c, y, ')', BOX);
        wp.hit(y, x, e, hit);
        return e;
    }
    g.put(l, y, '(', BOX);
    g.put(r, y, ')', BOX);
    if outside {
        g.text_mn(x, y, &format!(" {label} "), st, mn);
    } else {
        g.fill_row(y, x + 1, e - 1, ' ', BOX);
        g.text_mn(x + 1, y, if label.starts_with(' ') { label } else { label.trim_end() }, st, mn);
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
    crate::grid::width(s)
}

/// A single-line box inside a dialog (a list or a group), its title in the top line.
pub fn inner(g: &mut Grid, x: usize, y: usize, w: usize, h: usize, title: &str) {
    let Some((w, h)) = clamp(g, x, y, w, h) else { return };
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

/// A titled frame around a group of choices, as 6.2 draws them inside its
/// boxes (`┌─3. Appearance────┐`): single lines, the title at the top
/// left, a number before it (`3. `) in the colour of the numbers and the
/// letter after `~` marked.  Only the lines and the title are drawn: what
/// stands inside stays.  On the black-and-white screen the lines are plain
/// white lines like the frame of the box.
pub fn group(g: &mut Grid, x: usize, y: usize, w: usize, h: usize, title: &str) {
    if w < 2 || h < 2 || x.saturating_add(w) > g.cols || y.saturating_add(h) > g.rows {
        return;
    }
    let (x1, y1) = (x + w - 1, y + h - 1);
    for c in x + 1..x1 {
        g.put(c, y, '─', BOX);
        g.put(c, y1, '─', BOX);
    }
    for r in y + 1..y1 {
        g.put(x, r, '│', BOX);
        g.put(x1, r, '│', BOX);
    }
    g.put(x, y, '┌', BOX);
    g.put(x1, y, '┐', BOX);
    g.put(x, y1, '└', BOX);
    g.put(x1, y1, '┘', BOX);
    if title.is_empty() || w < 5 {
        return;
    }
    // (a title too long for the frame loses its end)
    let room = w - 3;
    let (num, name) = match title.split_once(". ") {
        Some((n, rest)) if !n.is_empty() && n.chars().count() <= 2 && n.chars().all(|c| c.is_ascii_alphanumeric()) => (Some(n), rest),
        _ => (None, title),
    };
    let mut c = x + 2;
    if let Some(n) = num {
        let n = format!("{n}. ");
        if n.chars().count() <= room {
            c = g.text(c, y, &n, MN);
        }
    }
    let left = (x + 2 + room).saturating_sub(c);
    let mut shown = String::new();
    let mut n = 0;
    for ch in name.chars() {
        if ch != '~' {
            if n == left {
                break;
            }
            n += 1;
        }
        shown.push(ch);
    }
    g.text_mn(c, y, &shown, BOX, MN);
}

/// The boxes of Format whose items 6.2 sets in titled frames (`group`):
/// box title; each frame as (key of its first item, key of its last item,
/// title); the keys of the items a blank line follows.  A `Form` with
/// frames draws them itself (`Spacing::framed`, `frames`).
const FRAMES: [(&str, &[(char, char, &str)], &str); 3] = [
    ("Line Format", &[('6', '7', "Hyphenation")], "123458"),
    ("Margin Format", &[('1', '4', "Document Margins"), ('5', '8', "Paragraph Margins")], "26"),
    ("Page Format", &[('2', '3', "Center Page (Top to Bottom)"), ('4', '7', "Paper Sizes")], "1"),
];

/// A part of a box that 6.2 lays out in bands (`bands`), groups side by
/// side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// The item of this key (as many lines as it has labels).
    Item(char),
    /// A blank line.
    Gap,
    /// A line across the column (the groups of 6.2's Window box).
    Rule,
    /// A titled frame around these parts.
    Frame(&'static str, &'static [Part]),
    /// A frame whose title is the item of this key itself (`2.
    /// Justification`), its choices inside as radio buttons, `(•) Full`.
    Radio(char, &'static str),
    /// A frame whose title is the item of this key (`2. Tables`), with
    /// what the item opens listed inside, as 6.2 lists it in place: its
    /// entries (`Entry`).  The item's number or letter opens the group in
    /// place (`Open`): the entries are numbered then and chosen one by one.
    Group(char, &'static str, &'static [Entry]),
    /// The item of this key with what it opens listed under it, indented,
    /// without a frame (6.2's Graphics box); its entries as in a `Group`.
    List(char, &'static [Entry]),
    /// The item of this key (a choice) as `N. Label`, its choices under it
    /// as radio buttons without a frame, so many columns in from the
    /// label (6.2's Text Columns, `1. Column Type`).
    Pick(char, usize),
    /// The choices of the item of this key as radio buttons without a
    /// frame and without a line of their own, so many columns in from the
    /// labels: under the item before them (6.2's Display Pitch).
    Under(char, usize),
}

/// An entry of a `Group` or a `List`: the key that chooses it in the box
/// the item opens (`' '`: the entry opens that box, nothing more; `'-'`:
/// what 6.2 has there and this program not, shown dim) and its
/// label (`~` before its letter).  In a `Form` whose item has an inline
/// form (`Form::inline`) the key is the key of the item there.
pub type Entry = (char, &'static str);

/// The boxes whose two columns 6.2 parts with a line (`│`).
const PARTED: [&str; 1] = ["Graphics"];

/// Does a line part the two columns of the box `title` (`bands`)?
pub fn parted(title: &str) -> bool {
    PARTED.contains(&title.replace('~', "").trim())
}

/// The radio buttons 6.2 sets in two columns (box title, item key):
/// Page Format, F. Force Page (Odd, Even | New, None).
const RADIO2: [(&str, char); 1] = [("Page Format", 'F')];

/// Are the radio buttons of item `key` of the box `title` in two columns?
pub fn radio_two(title: &str, key: char) -> bool {
    let t: String = title.chars().filter(|&c| c != '~').collect();
    RADIO2.iter().any(|r| r.0 == t.trim() && r.1 == key)
}

/// A band of such a box: the parts of its left column and of its right
/// one; a band without a right column takes the whole width.
pub type Band = (&'static [Part], &'static [Part]);

use Part::{Frame as Fr, Gap, Group as Gr, Item as It, List as Li, Radio as Ra, Rule};

/// The entries of Footnote and Endnote in 6.2's Notes box: the two styles
/// are those of the Options box (`'+'`: keys pressed one after the other,
/// `chain`); Insert Style in Note is not in this program.
const NOTE62: &[Entry] = &[
    ('1', "~Create"),
    ('2', "~Edit"),
    ('3', "~Number..."),
    ('4', "~Options..."),
    ('+', "Edit Style in ~Document"),
    ('+', "Edit ~Style in Note"),
    ('-', "~Insert Style in Note"),
];

/// Entries that press more than one key in the box their group opens
/// (key `'+'`): box title, the position of the entry, the keys.  Notes,
/// Edit Style in Document: Options, T Style for Number in Text; Edit Style
/// in Note: Options, N Style for Number in Note (letters the Options box
/// of 6.2 does not show).
const CHAIN: [(&str, usize, &str); 2] = [("Notes", 4, "4t"), ("Notes", 5, "4n")];

/// The keys entry `n` of a group of the box `title` presses (`'+'`).
pub fn chain(title: &str, n: usize) -> Option<&'static str> {
    CHAIN.iter().find(|c| c.0 == title && c.1 == n).map(|c| c.2)
}

/// The boxes whose groups 6.2 sets side by side, in bands (box title,
/// bands).  A box on a screen too small for it falls back to its single
/// column.
const BANDS: [(&str, &[Band]); 9] = [
    (
        "Line Format",
        &[
            (&[It('1')], &[]),
            (&[Gap], &[]),
            (&[Ra('2', "Justification"), It('3'), Gap, It('4'), Gap], &[Fr("Hyphenation", &[It('6'), Gap, It('7')]), Ra('8', "Line Height")]),
            (&[It('5')], &[]),
        ],
    ),
    (
        "Page Format",
        &[
            (&[It('1')], &[]),
            (&[Gap], &[]),
            (&[Fr("Center Page (Top to Bottom)", &[It('2'), It('3')])], &[Ra('F', "Force Page")]),
            (&[Fr("Paper Sizes", &[It('4'), It('5'), It('6'), It('7')])], &[]),
            (&[It('8'), It('9'), It('D'), It('B')], &[]),
        ],
    ),
    (
        "Screen Setup",
        &[
            (
                &[
                    Gr(
                        '1',
                        "Screen Options",
                        &[
                            ('1', "~Pull-Down Menus"),
                            ('2', "~Alt Key Activates Menus"),
                            ('3', "~Ribbon (Graphics)"),
                            ('4', "R~ibbon (Text)"),
                            ('5', "~Outline Bar"),
                            ('6', "~Button Bar (Graphics)"),
                            ('7', "B~utton Bar (Text)"),
                            ('8', "~Select Button Bar..."),
                            ('9', "Bu~tton Bar Options..."),
                            ('G', "Show ~Graphics"),
                        ],
                    ),
                    Gr('2', "Display Characters", &[('H', "~Hard Return Character:"), ('S', "~Space Character:")]),
                    Ra('3', "Display of Merge Codes"),
                ],
                &[
                    Gr(
                        '4',
                        "Window Options",
                        &[
                            ('1', "~Framed Window"),
                            ('2', "~Hor. Scroll Bar (Graphics)"),
                            ('3', "H~or. Scroll Bar (Text)"),
                            ('4', "~Vert. Scroll Bar (Graphics)"),
                            ('5', "V~ert. Scroll Bar (Text)"),
                            ('6', "~Ruler (Graphics)"),
                            ('7', "~Display Comments"),
                            ('8', "~Status Line"),
                            ('9', "~Quick Table Lines (Graphics)"),
                        ],
                    ),
                    Gr('5', "Reveal Codes", &[('1', "~Display Details"), ('2', "~Window Percentage:")]),
                    Ra('6', "Zoom"),
                ],
            ),
        ],
    ),
    (
        "Columns/Tables",
        &[
            (&[It('1')], &[]),
            (&[Gap], &[]),
            (
                &[Gr('2', "Tables", &[('1', "~Create..."), ('2', "~Edit..."), ('3', "~Join"), ('4', "~Split"), ('5', "Calculate ~All"), ('-', "~Reformat All Numbers")])],
                &[Gr('4', "Floating Cell", &[(' ', "~Create..."), (' ', "~Edit...")])],
            ),
            (
                &[Gr('3', "Math", &[('1', "Math ~On"), ('2', "Math O~ff"), ('3', "~Define..."), ('4', "~Calculate")])],
                &[Gr('5', "Spreadsheet", &[('1', "~Import..."), ('2', "~Create Link..."), ('3', "~Edit Link..."), ('4', "~Link Options...")])],
            ),
        ],
    ),
    (
        "Notes",
        &[
            (
                &[Gr('1', "Footnote", NOTE62)],
                &[Gr('3', "Endnote", NOTE62)],
            ),
            (&[Gr('2', "Comment", &[('1', "~Create"), ('2', "~Edit"), ('3', "Convert to ~Text")])], &[It('4')]),
        ],
    ),
    (
        "Mark",
        &[
            (
                &[Gr(
                    '1',
                    "Mark Text",
                    &[('1', "~Index..."), ('2', "ToA ~Short Form..."), ('3', "Edit ToA ~Full Form..."), ('4', "Cross-~Reference..."), ('5', "Cross-Reference ~Target..."), ('6', "~Both Reference & Target...")],
                )],
                &[],
            ),
            (
                &[Gr('2', "Define", &[('1', "Table of ~Contents..."), ('2', "~List..."), ('4', "Table of ~Authorities..."), ('3', "~Index...")])],
                &[Gr('3', "Master Document", &[('1', "~Expand..."), ('2', "~Condense..."), ('3', "~Subdocument...")])],
            ),
            (&[It('4'), Gap], &[]),
            (&[It('5'), It('6'), It('7')], &[Fr("Compare Documents", &[It('8'), It('9')])]),
            (&[It('C')], &[]),
        ],
    ),
    (
        "Graphics",
        &[(
            &[
                // (as in 6.2; Options of the boxes and the lines of one
                // direction are in the boxes the groups open: B or L again)
                Li('1', &[('1', "~Create..."), ('2', "~Edit..."), ('3', "~Numbering..."), ('4', "St~yles...")]),
                Gap,
                Li('2', &[('1', "~Create..."), ('2', "~Edit..."), ('3', "St~yles...")]),
            ],
            &[Li('3', &[('1', "~Paragraph..."), ('2', "P~age..."), ('3', "~Column..."), ('4', "~Styles...")]), Gap, It('4')],
        )],
    ),
    ("Window", &[(&[It('1'), It('2'), It('3'), Rule, It('4'), It('5'), Rule, It('6'), It('7'), It('8'), Rule, It('9'), It('S')], &[])]),
    (
        "Header/Footer/Watermark",
        &[(
            &[
                Li('1', &[('A', "Header ~A..."), ('B', "Header ~B..."), ('S', "~Space Below Header:")]),
                Gap,
                Li('2', &[('A', "Footer ~A..."), ('B', "Footer ~B..."), ('S', "~Space Above Footer:")]),
                Gap,
                Li('3', &[('A', "Watermark ~A..."), ('B', "Watermark ~B...")]),
                Gap,
            ],
            &[],
        )],
    ),
];

/// The bands of the box `title` (none for most boxes).
pub fn bands(title: &str) -> &'static [Band] {
    let t: String = title.chars().filter(|&c| c != '~').collect();
    BANDS.iter().find(|b| b.0 == t.trim()).or_else(|| BANDS209.iter().find(|b| b.0 == t.trim())).map_or(&[], |b| b.1)
}

/// More boxes in bands (round 2.0.9), measured on the real 6.2: a single
/// column, blank lines where 6.2 has them, check boxes and radio buttons.
/// Items the bands do not name are not shown (they keep their key).
const BANDS209: [(&str, &[Band]); 7] = [
    ("Run Merge", &[(&[It('1'), Gap, It('2'), Gap, It('3'), Gap, It('4'), It('5'), Gap], &[])]),
    ("QuickFormat", &[(&[It('1'), Gap, It('2'), Gap], &[])]),
    ("Footnote Options", &[(&[It('1'), Gap, It('2'), Gap, It('3'), Gap, It('4'), Gap, It('5'), Gap, It('6'), Gap], &[])]),
    ("Endnote Options", &[(&[It('1'), Gap, It('2'), Gap], &[])]),
    ("Text Columns", &[(&[Part::Pick('1', 0), Gap, It('2'), Gap, It('3'), Gap, It('4'), Gap, It('5'), Gap, Gap, Gap], &[])]),
    ("Document Format", &[(&[It('1'), It('2'), It('3'), Gap, Gap, It('4'), Gap, It('5'), It('6'), Gap, It('7'), Part::Under('P', 3), Gap, It('8'), Gap], &[])]),
    ("Other Format", &[(&[It('1'), It('2'), Gap, It('3'), It('4'), Gap, It('5'), It('6'), It('7'), It('8'), It('9')], &[])]),
];

/// Does the box `title` show its item of key `key`?  Not when it is one
/// of the boxes in bands of `BANDS209` and its bands do not name it.
pub fn shows(title: &str, key: char) -> bool {
    fn named(ps: &[Part], key: char) -> bool {
        ps.iter().any(|p| match p {
            Part::Item(c) | Part::Radio(c, _) | Part::Group(c, _, _) | Part::List(c, _) | Part::Pick(c, _) | Part::Under(c, _) => *c == key,
            Part::Frame(_, inner) => named(inner, key),
            Part::Gap | Part::Rule => false,
        })
    }
    let t: String = title.chars().filter(|&c| c != '~').collect();
    BANDS209.iter().find(|b| b.0 == t.trim()).is_none_or(|b| b.1.iter().any(|band| named(band.0, key) || named(band.1, key)))
}

/// How 6.2 sets the items of a box in bands where it differs from the
/// rest (box title): the width of the box at least, the column of
/// the item numbers from the left frame line (4 in most boxes), the
/// column of the values from the labels (none: two after each label).
const LOOK: [(&str, usize, usize, Option<usize>); 7] = [
    ("Run Merge", 70, 4, None),
    ("QuickFormat", 54, 2, Some(12)),
    ("Footnote Options", 55, 2, Some(37)),
    ("Endnote Options", 60, 2, Some(45)),
    ("Text Columns", 50, 2, Some(28)),
    ("Document Format", 53, 3, Some(21)),
    ("Other Format", 52, 2, None),
];

/// The look of the box `title` in bands (`LOOK`): width at least,
/// column of the numbers, column of the values from the labels.
pub fn look(title: &str) -> (usize, usize, Option<usize>) {
    let t: String = title.chars().filter(|&c| c != '~').collect();
    LOOK.iter().find(|l| l.0 == t.trim()).map_or((0, 4, None), |l| (l.1, l.2, l.3))
}

/// A part placed by `lay_bands`: column and line from the top left of
/// the first band (the column of the box's left frame line is 0, so
/// the parts of the left column start at 2), its width and lines.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub part: Part,
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// Lay out `bands`: `size` gives the lines and the width of the text of
/// an item (`Item`, its number included), of the choices of a `Radio`
/// (lines, widest choice) and of a `Group` or a `List` (entries, widest
/// entry); for the other parts it is not asked.  Returns the parts placed (a frame
/// before the parts inside it), the width of the box and the lines of
/// the bands.  Parts whose item the box does not have take no room.
pub fn lay_bands(bands: &[Band], size: &dyn Fn(&Part) -> (usize, usize)) -> (Vec<Placed>, usize, usize) {
    // (width and lines of a part; frame lines take two of each, the
    // text inside stands two columns in)
    fn measure(p: &Part, size: &dyn Fn(&Part) -> (usize, usize)) -> (usize, usize) {
        match p {
            Part::Item(_) => {
                let (h, w) = size(p);
                (if h == 0 { 0 } else { w + 3 }, h)
            }
            Part::Gap => (0, 1),
            Part::Rule => (3, 1),
            Part::Frame(t, inner) => {
                let (w, h) = inner.iter().map(|q| measure(q, size)).fold((0, 0), |a, b| (a.0.max(b.0), a.1 + b.1));
                ((w + 1).max(width(t) + 5), h + 2)
            }
            Part::Radio(_, t) => {
                let (h, w) = size(p);
                if h == 0 {
                    return (0, 0);
                }
                // `│     ( ) Left   │`; the title `┌─2. Justification─┐`
                ((w + 12).max(width(t) + 8), h + 2)
            }
            Part::Group(_, t, _) => {
                let (h, w) = size(p);
                if h == 0 {
                    return (0, 0);
                }
                ((w + 7).max(width(t) + 8), h + 2)
            }
            Part::List(c, _) => {
                let (h, w) = size(p);
                let (_, iw) = size(&Part::Item(*c));
                if h == 0 && iw == 0 {
                    return (0, 0);
                }
                ((w + 8).max(iw + 3), h + 1)
            }
            // (`N. ` and the label, then `( ) ` and the widest choice)
            Part::Pick(c, ind) => {
                let (h, w) = size(p);
                let (_, iw) = size(&Part::Item(*c));
                if h == 0 {
                    return (0, 0);
                }
                ((ind + w + 9).max(iw + 3), h + 1)
            }
            Part::Under(_, ind) => {
                let (h, w) = size(p);
                if h == 0 {
                    return (0, 0);
                }
                (ind + w + 9, h)
            }
        }
    }
    fn place(p: &Part, x: usize, y: usize, w: usize, size: &dyn Fn(&Part) -> (usize, usize), out: &mut Vec<Placed>) -> usize {
        let (_, h) = measure(p, size);
        out.push(Placed { part: *p, x, y, w, h });
        if let Part::Frame(_, inner) = p {
            let mut r = y + 1;
            for q in inner.iter() {
                r += place(q, x, r, w, size, out);
            }
        }
        h
    }
    let col = |ps: &[Part]| ps.iter().map(|p| measure(p, size)).fold((0, 0), |a, b| (a.0.max(b.0), a.1 + b.1));
    // the widths of the two columns: the same in every band
    let (mut w0, mut w1, mut full) = (0, 0, 0);
    for (l, r) in bands {
        if r.is_empty() {
            full = full.max(col(l).0);
        } else {
            w0 = w0.max(col(l).0);
            w1 = w1.max(col(r).0);
        }
    }
    if w0 + w1 > 0 {
        w1 = w1.max(full.saturating_sub(w0 + 1));
        full = full.max(w0 + 1 + w1);
    }
    let mut out: Vec<Placed> = Vec::new();
    let mut y = 0;
    for (l, r) in bands {
        let (lw, rw, rx) = if r.is_empty() { (full, 0, 0) } else { (w0, w1, 2 + w0 + 1) };
        // (each column: where it ends, and its last part)
        let mut ends = [(y, None), (y, None)];
        for (c, (ps, x, w)) in [(l, 2, lw), (r, rx, rw)].into_iter().enumerate() {
            for p in ps.iter() {
                ends[c].1 = Some(out.len());
                ends[c].0 += place(p, x, ends[c].0, w, size, &mut out);
            }
        }
        let bottom = ends[0].0.max(ends[1].0);
        // (6.2: a frame alone in a column shorter than the other reaches
        // as far down as the other)
        if !r.is_empty() {
            for ((end, last), ps) in ends.into_iter().zip([l, r]) {
                if let Some(i) = last.filter(|&i| ps.len() == 1 && matches!(out[i].part, Part::Frame(..) | Part::Radio(..) | Part::Group(..)) && out[i].h > 0) {
                    out[i].h += bottom - end;
                }
            }
        }
        y = bottom;
    }
    (out, full + 4, y)
}

/// The entries of the group (or list) of key `c` in the bands of the box
/// `title` (none when it has no such group).
pub fn entries(title: &str, c: char) -> &'static [Entry] {
    fn find(ps: &'static [Part], c: char) -> Option<&'static [Entry]> {
        ps.iter().find_map(|p| match p {
            Part::Group(k, _, e) | Part::List(k, e) if *k == c => Some(*e),
            Part::Frame(_, inner) => find(inner, c),
            _ => None,
        })
    }
    bands(title).iter().find_map(|b| find(b.0, c).or_else(|| find(b.1, c))).unwrap_or(&[])
}

/// A group of a box in bands open in place, as 6.2 opens one when its
/// number is pressed: its entries numbered 1, 2, 3…, the numbers of the
/// rest of the box hidden; `at` is the entry with the focus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Open {
    pub key: char,
    pub at: usize,
}

/// What a key does in an open group (`Open::input`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InGroup {
    /// Done (the focus moved, or the key does nothing here).
    Keep,
    /// Tab or Shift-Tab: the group closes, the focus goes on in the box.
    Leave(bool),
    /// This entry is chosen (its number, its letter, Enter or Space on it).
    Choose(usize),
    /// Not for the group (F7, …): the box handles it.
    Pass,
    /// Esc: only the group closes, the box stays with all its numbers
    /// (as 6.2 does; a second Esc closes the box).
    Shut,
}

impl Open {
    /// A key in the open group of these `entries`.
    pub fn input(&mut self, i: &Input, entries: &[Entry]) -> InGroup {
        use crate::keys::Func;
        let n = entries.len();
        if n == 0 {
            return InGroup::Pass;
        }
        match i {
            Input::Func(Func::Tab) => InGroup::Leave(true),
            Input::Func(Func::MarRel) => InGroup::Leave(false),
            Input::Func(Func::Cancel | Func::Esc) => InGroup::Shut,
            Input::Func(Func::Up | Func::Left) => {
                self.at = step(self.at.min(n - 1), n, false);
                InGroup::Keep
            }
            Input::Func(Func::Down | Func::Right) => {
                self.at = step(self.at.min(n - 1), n, true);
                InGroup::Keep
            }
            Input::Func(Func::Enter) | Input::Char(' ') => InGroup::Choose(self.at.min(n - 1)),
            Input::Char(c) => match c.to_digit(10) {
                Some(d) if d >= 1 && d as usize <= n => InGroup::Choose(d as usize - 1),
                Some(_) => InGroup::Keep,
                None => entries.iter().position(|e| mnemonic(e.1) == Some(c.to_ascii_lowercase())).map_or(InGroup::Keep, InGroup::Choose),
            },
            _ => InGroup::Pass,
        }
    }
}

/// The title `t` of a group with `~` before its letter: the one marked in
/// `label`, the label of the item the group stands for (`~Screen
/// Options...`), as 6.2 marks it in the frame.
pub fn marked(t: &str, label: &str) -> String {
    let Some(m) = mnemonic(label).filter(|_| !t.contains('~')) else { return t.to_string() };
    let is = |c: char| c.to_ascii_lowercase() == m;
    let there = label.chars().position(|c| c == '~').filter(|&k| t.chars().nth(k).is_some_and(is));
    let Some(k) = there.or_else(|| t.chars().position(is)) else { return t.to_string() };
    t.chars().enumerate().flat_map(|(n, c)| (n == k).then_some('~').into_iter().chain([c])).collect()
}

/// The title of a group's frame while a group is open: its number
/// hidden (`┌────Comment`), as 6.2 shows it.
pub fn unnumbered(title: &str) -> String {
    format!("───{}", title.replace('~', ""))
}

/// An entry of a group chosen: `s` is the box the group's item opens,
/// `key` the entry's key there (`' '`: only the box).  `stay`: the box of
/// the group stays open under what the entry opens (a `Form`); else `s`
/// and what it opens take its place (a `MenuLine`).
pub fn run_entry(wp: &mut Wp, mut s: Box<dyn crate::ui::Screen>, key: char, stay: bool) -> crate::ui::Outcome {
    use crate::ui::Outcome;
    let out = if key == ' ' { Outcome::Keep } else { s.input(wp, &Input::Char(key)) };
    match out {
        Outcome::Keep if stay => Outcome::Push(s),
        Outcome::Keep => Outcome::Replace(s),
        Outcome::Close if stay => Outcome::Keep,
        Outcome::Close => Outcome::Close,
        Outcome::CloseAll => Outcome::CloseAll,
        Outcome::Replace(n) if stay => Outcome::Push(n),
        Outcome::Replace(n) => Outcome::Replace(n),
        // (over the box of the group what the entry opened stands alone,
        // as in 6.2; else `s` stays under it: screens pushed by a handler
        // stand above the box that handles the key)
        Outcome::Push(n) if stay => Outcome::Push(n),
        Outcome::Push(n) => {
            wp.push(s);
            wp.push(n);
            Outcome::Close
        }
    }
}

/// The frames of the box `title` (none for most boxes).
pub fn frames(title: &str) -> &'static [(char, char, &'static str)] {
    let t: String = title.chars().filter(|&c| c != '~').collect();
    FRAMES.iter().find(|f| f.0 == t.trim()).map_or(&[], |f| f.1)
}

/// The lines of the items of a box with frames (`framed`): `at` and `body`
/// as in `Spacing`, with or without the blank lines between the items.
fn framed_at(title: &str, items: &[(char, usize)], gaps: bool) -> (Vec<usize>, usize) {
    let fr = frames(title);
    let t: String = title.chars().filter(|&c| c != '~').collect();
    let breaks = FRAMES.iter().find(|f| f.0 == t.trim()).map_or("", |f| f.2);
    let mut at = Vec::with_capacity(items.len());
    let mut r = 0;
    for (k, it) in items.iter().enumerate() {
        r += usize::from(fr.iter().any(|f| f.0 == it.0));
        at.push(r);
        r += it.1;
        if fr.iter().any(|f| f.1 == it.0) {
            r += 1;
        } else if gaps && k + 1 < items.len() && breaks.contains(it.0) {
            r += 1;
        }
    }
    // (the bottom of a last frame stands where the blank line would)
    if items.last().is_some_and(|l| fr.iter().any(|f| f.1 == l.0)) {
        r -= 1;
    }
    (at, r)
}

impl Spacing {
    /// As `new`, for a box whose items stand in titled frames (`frames`):
    /// a line for the top of a frame above its first item and one for
    /// its bottom below its last; a frame that closes the box takes the
    /// place of the blank line above the buttons.  A box without frames,
    /// or one that has no room for them, is laid out by `new`.
    pub fn framed(title: &str, items: &[(char, usize)], rows: usize) -> Spacing {
        if frames(title).is_empty() {
            return Spacing::new(title, items, rows);
        }
        let room = rows.saturating_sub(2);
        for gaps in [true, false] {
            let (at, body) = framed_at(title, items, gaps);
            if body + 5 <= room {
                return Spacing { top: 1, at, body };
            }
            if body + 4 <= room {
                return Spacing { top: 0, at, body };
            }
        }
        Spacing::new(title, items, rows)
    }

    /// The frames of a box laid out by `framed`: for each, the line of its
    /// top below the first item's line (as `at`), the lines it spans, its
    /// title.  None when the box had no room for them.
    pub fn frame_lines(&self, title: &str, items: &[(char, usize)]) -> Vec<(usize, usize, &'static str)> {
        if ![true, false].iter().any(|&gaps| framed_at(title, items, gaps).0 == self.at) {
            return vec![];
        }
        let mut out = vec![];
        for &(a, b, t) in frames(title) {
            let (Some(i), Some(j)) = (items.iter().position(|it| it.0 == a), items.iter().position(|it| it.0 == b)) else { continue };
            let top = self.at[i].saturating_sub(1);
            out.push((top, self.at[j] + items[j].1 + 1 - top, t));
        }
        out
    }
}

/// A choice of a dialog, `1. Label` (`→` marks the one Enter chooses); the
/// mouse presses its key.  Returns the column behind it.
pub fn choice(wp: &Wp, g: &mut Grid, x: usize, y: usize, key: char, label: &str, dflt: bool) -> usize {
    choice_focus(wp, g, x, y, key, label, dflt, false)
}

/// As `choice`; `focused`: the choice has the focus (its label in reverse).
#[allow(clippy::too_many_arguments)]
pub fn choice_focus(wp: &Wp, g: &mut Grid, x: usize, y: usize, key: char, label: &str, dflt: bool, focused: bool) -> usize {
    let c = g.text(x, y, &format!("{key}."), MN);
    let c = g.text(c, y, if dflt { "→" } else { " " }, BOX);
    let e = self::label(g, c, y, label, focused);
    wp.hit(y, x, e, HitAction::Input(Input::Char(key.to_ascii_lowercase())));
    e
}

/// The boxes whose items 6.2 sets in groups, single-spaced, with a blank
/// line between the groups: box title and the keys of the items a blank
/// line follows ("" = no blank lines between the items at all).  The
/// items of every other box stand on every second line, as in Setup.
const GROUPS: [(&str, &str); 13] = [
    ("Format", "47"),
    ("Line Format", "123458"),
    ("Page Format", "137"),
    ("Margin Format", "246"),
    ("Document Format", "3467"),
    // (V, this program's own, takes the blank line of 6.2 below 6: the box
    // as tall as 6.2's, at its row)
    ("Character Format", "12347"),
    ("Other Format", "249"),
    ("Environment", "57"),
    ("Mark", "13479"),
    ("Window", "358"),
    ("Writing Tools", ""),
    ("Move", ""),
    ("Location of Files", "59F"),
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
    crate::grid::marked(label)
}

// ------------------------------------------------------------ the focus

/// A key that moves the focus of a box from item to item, as in 6.2:
/// `Some(true)` the next one (Tab, Down, Right), `Some(false)` the one
/// before (Shift-Tab, Up, Left).
pub fn focus_step(i: &Input) -> Option<bool> {
    use crate::keys::Func;
    match i {
        Input::Func(Func::Tab | Func::Down | Func::Right) => Some(true),
        Input::Func(Func::MarRel | Func::Up | Func::Left) => Some(false),
        _ => None,
    }
}

/// The focus `at` of `n` places moved one on (`fwd`) or back, round.
pub fn step(at: usize, n: usize, fwd: bool) -> usize {
    if n == 0 {
        return 0;
    }
    if fwd { (at + 1) % n } else { (at + n - 1) % n }
}

/// The focus of a box that draws itself: which of its places (its items
/// in their order, then its buttons) has it.  In `input`: `if
/// self.focus.key(i, n) { return Outcome::Keep }` moves it with Tab,
/// Shift-Tab and the arrows; Enter then acts on `self.focus.at`.  In
/// `draw`: `dlg::label(.., self.focus.is(k))` for an item,
/// `dlg::button(.., self.focus.is(k), ..)` for a button.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Focus {
    pub at: usize,
}

impl Focus {
    /// Starting on place `at` (6.2 starts on the default button).
    pub fn new(at: usize) -> Focus {
        Focus { at }
    }
    /// A key that moves the focus among `n` places: moved, true.
    pub fn key(&mut self, i: &Input, n: usize) -> bool {
        match focus_step(i) {
            Some(fwd) if n > 0 => {
                self.at = step(self.at.min(n - 1), n, fwd);
                true
            }
            _ => false,
        }
    }
    pub fn is(&self, k: usize) -> bool {
        self.at == k
    }
    /// As `key`, but the places `off` says are not available now (dim)
    /// are passed over, as 6.2 passes over a dim choice (when all are
    /// off, the focus stays where it is).
    pub fn key_skip(&mut self, i: &Input, n: usize, off: impl Fn(usize) -> bool) -> bool {
        let Some(fwd) = focus_step(i).filter(|_| n > 0) else { return false };
        let mut at = self.at.min(n - 1);
        for _ in 0..n {
            at = step(at, n, fwd);
            if !off(at) {
                self.at = at;
                break;
            }
        }
        true
    }
}

/// Tab or Shift-Tab (not an arrow): in 6.2 these go into a text field to
/// type in it, the arrows only put the focus on it.
pub fn is_tab(i: &Input) -> bool {
    use crate::keys::Func;
    matches!(i, Input::Func(Func::Tab | Func::MarRel))
}

/// The label of an item, `~` before its letter; the item with the focus
/// in reverse (as 6.2 marks it: the label only, not its number).
/// Returns the column behind it.
pub fn label(g: &mut Grid, x: usize, y: usize, label: &str, focused: bool) -> usize {
    if focused {
        g.text_mn(x, y, label, SEL, SEL)
    } else {
        g.text_mn(x, y, label, BOX, MN)
    }
}

/// A button that names its key, `Search F2` (`~` before its letter): the
/// key name bright while the button is available, as 6.2 shows it.  On
/// the black-and-white screen between parentheses, `(Search F2)`, the
/// one with the focus in reverse between them; a button that is not
/// available (`hit` None) dim, without parentheses.  It takes as many
/// columns as `button` (the label and key, a blank or parenthesis on
/// either side); returns the column behind it.
pub fn key_button(wp: &Wp, g: &mut Grid, x: usize, y: usize, label: &str, key: &str, selected: bool, hit: Option<HitAction>) -> usize {
    let n = width(label) + 1 + key.chars().count();
    let e = x + n + 2;
    let Some(hit) = hit else {
        let st = if parens() { BOX } else { dim_on(BTN) };
        g.fill_row(y, x, e, ' ', st);
        let c = g.text_mn(x + 1, y, label, st, st);
        g.text(c + 1, y, key, st);
        return e;
    };
    // (bright: the colour of the letters on the black-and-white screen,
    // white on the ground of the button in colour)
    let (st, bright) = if parens() {
        g.put(x, y, '(', BOX);
        g.put(e - 1, y, ')', BOX);
        if selected { (SEL, SEL) } else { (BOX, MN) }
    } else {
        g.put(x, y, ' ', if selected { SEL } else { BTN });
        g.put(e - 1, y, ' ', if selected { SEL } else { BTN });
        if selected { (SEL, SEL) } else { (BTN, Style { fg: pal::WHITE, bg: BTN.bg, flags: 0 }) }
    };
    let c = g.text_mn(x + 1, y, label, st, bright);
    g.put(c, y, ' ', st);
    g.text(c + 1, y, key, bright);
    wp.hit(y, x, e, hit);
    e
}

// ------------------------------------------- a box under another one

/// Draw the screens of the stack, the last on top.  In the 6.2 interface
/// a box that has another one over it is drawn inactive, as 6.2 draws
/// it (`inactive`); the top one is the last screen that drew anything.
/// The boxes under it are drawn first and made inactive, then the top one
/// is drawn over them: it is always drawn whole and active, also where it
/// draws a cell exactly as a box under it had it (the same frame line
/// over the frame line of the box under it).  The boxes under it do not
/// take the mouse.
pub fn draw_stack(wp: &Wp, screens: &[Box<dyn crate::ui::Screen>], g: &mut Grid) {
    if !on() || screens.len() < 2 {
        for s in screens {
            s.draw(wp, g);
        }
        return;
    }
    // (an open drop-down list: drawn over its box, which stays active)
    if let Some((last, rest)) = screens.split_last().filter(|(l, _)| l.part_of_box()) {
        let hits = wp.hits.borrow().len();
        draw_stack(wp, rest, g);
        // (only the list takes the mouse)
        wp.hits.borrow_mut().truncate(hits);
        last.draw(wp, g);
        return;
    }
    let base = g.cells.clone();
    let hits = wp.hits.borrow().len();
    // each screen over those under it, to find the top one and what lies under it
    let mut top = None;
    for (k, s) in screens.iter().enumerate() {
        let before = g.cells.clone();
        let hits_before = wp.hits.borrow().len();
        s.draw(wp, g);
        if g.cells != before {
            top = Some((k, before, hits_before));
        }
    }
    let Some((t, mut under, hits_under)) = top else { return };
    if under == base {
        // (nothing under the top one but the document)
        return;
    }
    // the boxes under the top one: inactive, and deaf to the mouse
    for (c, b) in under.iter_mut().zip(&base) {
        if c != b {
            inactive(c);
        }
    }
    g.cells.copy_from_slice(&under);
    {
        let mut h = wp.hits.borrow_mut();
        let keep = hits.min(hits_under);
        h.truncate(keep);
    }
    for s in &screens[t..] {
        s.draw(wp, g);
    }
}

/// The cells that changed since `before` (a box with a smaller box of its
/// own drawn over it next): drawn inactive.
pub fn make_inactive(g: &mut Grid, before: &[crate::grid::Cell]) {
    if !on() {
        return;
    }
    for (c, b) in g.cells.iter_mut().zip(before) {
        if c != b {
            inactive(c);
        }
    }
}

/// A cell of a box as 6.2 draws a box that has opened another one: the
/// frame single, the text dim, no coloured letters, no chosen button; on
/// the black-and-white screen plain text, no bright letters and no
/// reverse bar.
pub fn inactive(c: &mut crate::grid::Cell) {
    c.ch = match c.ch {
        '═' => '─',
        '║' => '│',
        '╔' => '┌',
        '╗' => '┐',
        '╚' => '└',
        '╝' => '┘',
        '╟' => '├',
        '╢' => '┤',
        '╤' => '┬',
        '╧' => '┴',
        ch => ch,
    };
    let st = Style { fg: c.fg, bg: c.bg, flags: c.flags };
    let new = if st.bg == SEL.bg && st.fg == SEL.fg {
        // the chosen button or the item with the focus
        if parens() { BOX } else { BTN }
    } else if (st.bg == BOX.bg || st.bg == MN.bg) && (st.fg == BOX.fg || st.fg == MN.fg) {
        if parens() { BOX } else { dim() }
    } else if st.bg == BTN.bg && st.fg == pal::WHITE {
        // (a bright key name or letter on a button)
        BTN
    } else {
        return;
    };
    c.fg = new.fg;
    c.bg = new.bg;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Func as F;
    use std::cell::Cell as C;
    use std::rc::Rc;

    fn wp62() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        set(true);
        wp.settings.interface = "62".into();
        for c in "some text".chars() {
            wp.input(Input::Char(c));
        }
        wp
    }

    fn draw(wp: &Wp) -> Grid {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g
    }

    fn text(g: &Grid) -> String {
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>().join("\n")
    }

    /// The cell where `s` begins on the screen.
    fn at(g: &Grid, s: &str) -> crate::grid::Cell {
        let t = text(g);
        let (r, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
        let c = line[..line.find(s).unwrap()].chars().count();
        g.cells[r * g.cols + c]
    }

    fn key(wp: &mut Wp, f: F) {
        wp.input(Input::Func(f));
    }

    /// Forum #58: Tab and the arrows move a focus in the boxes, Enter acts
    /// on it; the focus starts on Close as in 6.2 (Shift-F8: Down, Down, Enter).
    #[test]
    fn the_focus_moves_in_a_box_and_enter_acts_on_it() {
        let mut wp = wp62();
        key(&mut wp, F::Format);
        let g = draw(&wp);
        assert_eq!(at(&g, "Close").bg, SEL.bg, "{}", text(&g));
        assert_eq!(at(&g, "ine...").bg, BOX.bg);
        key(&mut wp, F::Down);
        let g = draw(&wp);
        assert_eq!(at(&g, "Line...").bg, SEL.bg, "{}", text(&g));
        assert_eq!(at(&g, "Close").bg, BTN.bg);
        // Shift-Tab back to Close, Tab to Line, Tab to Margins, Enter opens it
        key(&mut wp, F::MarRel);
        assert_eq!(at(&draw(&wp), "Close").bg, SEL.bg);
        key(&mut wp, F::Tab);
        key(&mut wp, F::Down);
        key(&mut wp, F::Enter);
        assert!(text(&draw(&wp)).contains("Margin Format"), "{}", text(&draw(&wp)));
        // Enter on Close closes, as before
        let mut wp = wp62();
        key(&mut wp, F::Format);
        key(&mut wp, F::Enter);
        assert!(!wp.has_screens());
        // the box of one-line menus: Shift-F5, Date: Down, Enter = 1 Insert Date Text
        let mut wp = wp62();
        let n = wp.ed_ref().doc.els.len();
        key(&mut wp, F::DateOutline);
        assert_eq!(at(&draw(&wp), " OK ").bg, SEL.bg);
        key(&mut wp, F::Down);
        key(&mut wp, F::Down);
        assert_eq!(at(&draw(&wp), "Insert Date Text").bg, SEL.bg, "{}", text(&draw(&wp)));
        key(&mut wp, F::Enter);
        assert!(!wp.has_screens() && wp.ed_ref().doc.els.len() > n);
        set(false);
    }

    #[test]
    fn yes_and_no_take_the_focus_and_an_arrow_chooses_nothing() {
        for boxes in [true, false] {
            let mut wp = wp62();
            set(boxes);
            let got = Rc::new(C::new(None));
            let g2 = got.clone();
            wp.push(crate::screens::YesNo::new("Save the text?", true, move |_, y| {
                g2.set(Some(y));
                None
            }));
            key(&mut wp, F::Right);
            if !boxes {
                // (5.1: any other key is the default, as before)
                assert_eq!(got.get(), Some(true));
                continue;
            }
            assert_eq!(got.get(), None);
            let g = draw(&wp);
            assert!(at(&g, " No ").bg == SEL.bg && at(&g, " Yes ").bg == BTN.bg, "{}", text(&g));
            key(&mut wp, F::Tab);
            key(&mut wp, F::Tab);
            assert_eq!(got.get(), None);
            key(&mut wp, F::Enter);
            assert_eq!(got.get(), Some(false));
        }
        set(false);
    }

    #[test]
    fn a_prompt_box_has_ok_and_cancel() {
        let mut wp = wp62();
        let before = wp.date_format();
        key(&mut wp, F::DateOutline);
        wp.input(Input::Char('3'));
        wp.input(Input::Char('e'));
        let g = draw(&wp);
        assert!(text(&g).contains(" OK ") && text(&g).contains(" Cancel "), "{}", text(&g));
        wp.input(Input::Char('9'));
        key(&mut wp, F::Tab);
        assert_eq!(at(&draw(&wp), " OK ").bg, SEL.bg);
        key(&mut wp, F::Tab);
        assert_eq!(at(&draw(&wp), " Cancel ").bg, SEL.bg);
        key(&mut wp, F::Enter);
        // (back in the box Date Formats, then Date, as in 6.2)
        assert!(wp.has_screens());
        key(&mut wp, F::Enter);
        assert!(wp.has_screens());
        key(&mut wp, F::Enter);
        assert!(!wp.has_screens());
        assert_eq!(wp.date_format(), before, "Cancel keeps the format");
        // OK takes it
        key(&mut wp, F::DateOutline);
        wp.input(Input::Char('3'));
        wp.input(Input::Char('e'));
        wp.input(Input::Char('4'));
        key(&mut wp, F::Tab);
        key(&mut wp, F::Enter);
        assert_eq!(wp.date_format(), format!("{before}4"));
        set(false);
    }

    /// Issue #21: a box that has opened another one is drawn inactive:
    /// single frame, dim text, no coloured letters (black and white: no
    /// bright letters).
    #[test]
    fn a_box_under_another_is_inactive() {
        for mono in [false, true] {
            let mut wp = wp62();
            if mono {
                wp.settings.colors = "mono".into();
                wp.apply_doc_theme();
            }
            key(&mut wp, F::Setup);
            let g = draw(&wp);
            let (one, label) = (at(&g, "1. Mouse"), at(&g, "ouse..."));
            assert!(text(&g).contains('╔') && !text(&g).contains('┌'), "{}", text(&g));
            if mono {
                assert_eq!(one.fg, pal::WHITE, "the number bright while the box is on top");
            } else {
                assert_eq!(one.fg, MN.fg);
            }
            // 1 Mouse: a box over it
            wp.input(Input::Char('1'));
            let g = draw(&wp);
            let t = text(&g);
            let (one, label2) = (at(&g, "1. Mouse"), at(&g, "ouse..."));
            if mono {
                assert!(one.fg == pal::LGRAY && one.flags & crate::grid::F_BOLD == 0 && label2 == label, "{one:?}\n{t}");
            } else {
                assert!(one.fg == dim().fg && label2.fg == dim().fg, "{one:?}\n{t}");
            }
            // its frame single, the frame of the box on top double, and
            // no double line left of the box under it
            let top = t.lines().find(|l| l.contains(" Setup ")).unwrap_or_else(|| panic!("{t}"));
            assert!(top.contains('┌') && !top.contains('╔') && !top.contains('═'), "{t}");
            assert!(t.lines().any(|l| l.contains(" Mouse ") && l.contains('╔')), "{t}");
            let bottom = t.lines().rev().find(|l| l.contains('└')).unwrap_or_else(|| panic!("{t}"));
            assert!(!bottom.contains('═') && !bottom.contains('╝'), "{t}");
            // back on top: active again
            key(&mut wp, F::Cancel);
            let g = draw(&wp);
            assert!(text(&g).contains('╔') && !text(&g).contains('┌'), "{}", text(&g));
            assert_eq!(at(&g, "1. Mouse").fg, if mono { pal::WHITE } else { MN.fg });
        }
        set(false);
    }

    /// A box with a button at a place of its own.
    struct At(usize, usize, usize, usize, &'static str);
    impl crate::ui::Screen for At {
        fn input(&mut self, _wp: &mut Wp, _i: &Input) -> crate::ui::Outcome {
            crate::ui::Outcome::Keep
        }
        fn draw(&self, wp: &Wp, g: &mut Grid) {
            frame(g, self.0, self.1, self.2, self.3, self.4);
            button(wp, g, self.0 + 2, self.1 + self.3 - 2, "Close", true, Input::Func(F::Exit));
        }
    }

    /// Round 2.0.6: a box over another one is drawn whole and active, also
    /// where it draws a cell just as the box under it has it (its top line
    /// over the top line of the box under it); the box under it is inactive
    /// and does not take the mouse.
    #[test]
    fn the_top_box_is_drawn_whole_whatever_is_under_it() {
        for mono in [false, true] {
            let mut wp = wp62();
            if mono {
                wp.settings.colors = "mono".into();
                wp.apply_doc_theme();
            }
            // the same top line: a wider box over a narrower one, and a narrower over a wider
            for (lower, upper) in [(At(20, 3, 30, 10, "Format"), At(10, 3, 50, 14, "Margin Format")), (At(10, 3, 50, 14, "Format"), At(20, 3, 30, 10, "Margin Format"))] {
                wp.close_menus();
                wp.push(Box::new(lower));
                wp.push(Box::new(upper));
                top_as_alone(&wp).unwrap_or_else(|e| panic!("{e}\n{}", text(&draw(&wp))));
                let t = text(&draw(&wp));
                let line = t.lines().nth(3).unwrap();
                let (a, b) = (line.find('╔').unwrap_or_else(|| panic!("{t}")), line.find('╗').unwrap_or_else(|| panic!("{t}")));
                assert!(!line[a..b].contains('─'), "{t}");
            }
            // the boxes of the program: Format and its boxes, Setup and its boxes
            for (c, r) in [(80, 25), (80, 50), (132, 60)] {
                for (f, k) in [(F::Format, '1'), (F::Format, '2'), (F::Format, '3'), (F::Format, '4'), (F::Setup, '1'), (F::Setup, '2'), (F::Setup, '3')] {
                    let mut wp = wp62();
                    if mono {
                        wp.settings.colors = "mono".into();
                        wp.apply_doc_theme();
                    }
                    wp.resize(c, r);
                    key(&mut wp, f);
                    wp.input(Input::Char(k));
                    assert!(wp.screens.len() >= 2, "{f:?} {k}");
                    top_as_alone(&wp).unwrap_or_else(|e| panic!("{c}x{r} {f:?} {k}: {e}"));
                }
            }
            // a click on the box under the top one does nothing
            let mut wp = wp62();
            wp.push(Box::new(At(2, 3, 30, 12, "Under")));
            wp.push(Box::new(At(40, 3, 30, 12, "Over")));
            let g = draw(&wp);
            let row = text(&g).lines().position(|l| l.contains("Close")).unwrap();
            assert!(wp.hits.borrow().iter().all(|h| !(h.row == row && h.c0 < 30)), "the box under it takes no clicks");
            assert!(wp.hits.borrow().iter().any(|h| h.row == row && h.c0 >= 40));
        }
        set(false);
    }

    /// The cells the top screen draws are the same in the whole screen as
    /// when it is drawn alone (whatever stands under it).
    fn top_as_alone(wp: &Wp) -> Result<(), String> {
        let full = draw(wp);
        let n = wp.screens.len();
        if n == 0 {
            return Ok(());
        }
        let alone = |ch: char| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            for c in g.cells.iter_mut() {
                c.ch = ch;
            }
            draw_stack(wp, &wp.screens[n - 1..], &mut g);
            if crate::mono::on(wp) {
                crate::mono::apply(&mut g);
            }
            g
        };
        let (a, b) = (alone(' '), alone('\u{1}'));
        let mut bad = vec![];
        for i in 0..full.cells.len() {
            if a.cells[i] == b.cells[i] && full.cells[i] != a.cells[i] {
                bad.push(i);
            }
        }
        if bad.is_empty() {
            return Ok(());
        }
        let r = bad[0] / full.cols;
        let line: String = full.cells[r * full.cols..(r + 1) * full.cols].iter().map(|c| c.ch).collect();
        Err(format!("{} cells differ, first at row {r} col {}: {line}", bad.len(), bad[0] % full.cols))
    }
}

// ------------------------------------------------ the keys of a box (tests)

/// The keys the items of a box answer to: for each item its label and
/// its keys (its number or letter, and the letter marked in its label).
/// A key that two items of one box answer to is a fault: only one of the
/// two can be reached with it (`clashes`).
#[cfg(test)]
pub type Answers = Vec<(String, Vec<char>)>;

#[cfg(test)]
thread_local! {
    /// The boxes drawn since the last `take_answers`: title, answers, and
    /// the keys of the items that open another box.
    static ANSWERS: std::cell::RefCell<Vec<(String, Answers, Vec<char>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// (tests) A box of the 6.2 interface was drawn: what its items answer
/// to, and the keys of those that open another box (`subs`).
#[cfg(test)]
pub fn note_answers(title: &str, items: Answers, subs: Vec<char>) {
    ANSWERS.with(|a| a.borrow_mut().push((title.to_string(), items, subs)));
}

/// (tests) The boxes noted since the last call, the last drawn last.
#[cfg(test)]
pub fn take_answers() -> Vec<(String, Answers, Vec<char>)> {
    ANSWERS.with(|a| std::mem::take(&mut *a.borrow_mut()))
}

/// (tests) The keys of an item: `key`, and the letter after `~` in
/// `label` when the label has one, both in lower case.
#[cfg(test)]
pub fn answer(key: char, label: &str) -> (String, Vec<char>) {
    let mut keys = vec![key.to_ascii_lowercase()];
    if let Some(m) = mnemonic(label).filter(|&m| m != keys[0]) {
        keys.push(m);
    }
    (label.chars().filter(|&c| c != '~').collect(), keys)
}

/// (tests) The keys two items of a box answer to, as messages.
#[cfg(test)]
pub fn clashes(title: &str, items: &Answers) -> Vec<String> {
    let mut out = vec![];
    for (i, (a, ka)) in items.iter().enumerate() {
        for (b, kb) in &items[i + 1..] {
            for k in ka.iter().filter(|k| kb.contains(k)) {
                out.push(format!("{title}: \"{a}\" and \"{b}\" both answer to {}", k.to_ascii_uppercase()));
            }
        }
    }
    out
}
