//! Shift-F8 in a style for the number of a note (Footnote or Endnote
//! Options, 3 and 4), 5.1 interface: not the Format screens but a line of
//! choices at the bottom of the screen, level by level, as 5.1 has it
//! there (measured on the real 5.1, runs N1g1 … N1gO5: it is the code
//! menu of Search and Replace).  A choice puts the name of its code into
//! the style, without values: `[L/R Mar]`, `[Ln Spacing]` …  Such a
//! code changes nothing in a note (5.1 printed a note whose style holds
//! `[L/R Mar]` at the margins of the Initial Codes: run N1g4).

/// What a choice does: opens another line of choices, or puts a code in.
#[derive(Clone, Copy)]
pub enum Pick {
    Menu(u8),
    Code(&'static str),
}

pub struct Level {
    /// Text in front of the choices ("Page Number: ").
    pub prefix: &'static str,
    /// `~` in front of the mnemonic letter.
    pub items: &'static [(&'static str, Pick)],
    /// How many choices stand on the first of two rows (0: one row).
    pub first_row: usize,
}

use Pick::{Code as C, Menu as M};

pub const LEVELS: &[Level] = &[
    // 0
    Level { prefix: "", items: &[("~Line", M(1)), ("~Page", M(2)), ("~Other", M(3))], first_row: 0 },
    // 1 Line
    Level {
        prefix: "",
        items: &[("H~yphen", M(4)), ("H~Zone", C("[HZone]")), ("~/", C("[/]")), ("~Justification", C("[Just]")), ("~Line", M(5)), ("~Margins", C("[L/R Mar]")), ("~Tab Set", C("[Tab Set]")), ("~W/O", M(6))],
        first_row: 0,
    },
    // 2 Page
    Level {
        prefix: "",
        items: &[("~Cntr", C("[Center Pg]")), ("F~orce", C("[Force]")), ("~Hdr", M(7)), ("~Ftr", M(8)), ("T/B ~Mar", C("[T/B Mar]")), ("Pg~Num", M(9)), ("~Sz/Typ", C("[Paper Sz/Typ]")), ("S~up", C("[Suppress]"))],
        first_row: 0,
    },
    // 3 Other
    Level {
        prefix: "",
        items: &[
            ("~Advance", C("[Adv]")),
            ("~Block Protect", C("[Block Pro]")),
            ("~Conditional EOP", C("[Cndl EOP]")),
            ("~Decimal Char", C("[Decml/Algn Char]")),
            ("~Language", C("[Lang]")),
            ("~Overstrike", C("[Ovrstk]")),
            ("~Printer Functions", M(10)),
            ("~Underline Spaces/Tabs", C("[Undrln]")),
            ("Bo~rder Opt", C("[Brdr Opt]")),
        ],
        first_row: 5,
    },
    // 4 Hyphen
    Level { prefix: "", items: &[("~On", C("[Hyph On]")), ("O~ff", C("[Hyph Off]"))], first_row: 0 },
    // 5 Line
    Level { prefix: "", items: &[("Line ~Height", C("[Ln Height]")), ("Line ~Numbering", C("[Ln Num]")), ("Line ~Spacing", C("[Ln Spacing]"))], first_row: 0 },
    // 6 W/O
    Level { prefix: "", items: &[("~On", C("[W/O On]")), ("O~ff", C("[W/O Off]"))], first_row: 0 },
    // 7 Hdr
    Level { prefix: "", items: &[("Header ~A", C("[Header A]")), ("Header ~B", C("[Header B]"))], first_row: 0 },
    // 8 Ftr
    Level { prefix: "", items: &[("Footer ~A", C("[Footer A]")), ("Footer ~B", C("[Footer B]"))], first_row: 0 },
    // 9 PgNum
    Level { prefix: "Page Number: ", items: &[("~New", C("[Pg Num]")), ("~Style", C("[Pg Num Style]")), ("~Insert", C("[Insert Pg Num]")), ("~Position", C("[Pg Numbering]"))], first_row: 0 },
    // 10 Printer Functions
    Level {
        prefix: "",
        items: &[("~Kerning", C("[Kern]")), ("~Ptr Cmnd", C("[Ptr Cmnd]")), ("~Width Adj", C("[Wrd/Ltr Spacing]")), ("~Just Lim", C("[Just Lim]")), ("~BLine", C("[BLine]")), ("~Leading", C("[Leading Adj]"))],
        first_row: 0,
    },
];

/// Every code the menus put in, in a fixed order: the n-th is held in a
/// style prompt as the private character `FIRST + n`.
pub const NAMES: [&str; 39] = [
    "[Hyph On]", "[Hyph Off]", "[HZone]", "[/]", "[Just]", "[Ln Height]", "[Ln Num]", "[Ln Spacing]", "[L/R Mar]", "[Tab Set]", "[W/O On]", "[W/O Off]",
    "[Center Pg]", "[Force]", "[Header A]", "[Header B]", "[Footer A]", "[Footer B]", "[T/B Mar]", "[Pg Num]", "[Pg Num Style]", "[Insert Pg Num]", "[Pg Numbering]", "[Paper Sz/Typ]", "[Suppress]",
    "[Adv]", "[Block Pro]", "[Cndl EOP]", "[Decml/Algn Char]", "[Lang]", "[Ovrstk]", "[Undrln]", "[Brdr Opt]",
    "[Kern]", "[Ptr Cmnd]", "[Wrd/Ltr Spacing]", "[Just Lim]", "[BLine]", "[Leading Adj]",
];

pub const FIRST: u32 = 0xF51B0;

/// The private character a style prompt holds for code `name`.
pub fn ch(name: &str) -> Option<char> {
    NAMES.iter().position(|n| *n == name).and_then(|k| char::from_u32(FIRST + k as u32))
}

/// … and the name of such a character.
pub fn name(c: char) -> Option<&'static str> {
    (c as u32).checked_sub(FIRST).and_then(|k| NAMES.get(k as usize)).copied()
}

/// A style with the private characters as their names.
pub fn reveal(s: &str) -> String {
    s.chars().map(|c| name(c).map_or_else(|| c.to_string(), str::to_string)).collect()
}

/// … and the names as their characters.
pub fn parse(s: &str) -> String {
    let mut t = s.to_string();
    for n in NAMES {
        if let Some(c) = ch(n) {
            t = t.replace(n, &c.to_string());
        }
    }
    t
}

/// A style without these codes: what counts of it in a note and in the
/// text (they hold no values and change nothing, as in 5.1).
pub fn strip(style: &str) -> std::borrow::Cow<'_, str> {
    if !NAMES.iter().any(|n| style.contains(n)) {
        return std::borrow::Cow::Borrowed(style);
    }
    let mut t = style.to_string();
    for n in NAMES {
        t = t.replace(n, "");
    }
    std::borrow::Cow::Owned(t)
}

/// What key `c` chooses on level `level`: its number, or its letter.
pub fn pick(level: u8, c: char) -> Option<Pick> {
    let l = LEVELS.get(level as usize)?;
    let c = c.to_ascii_lowercase();
    c.to_digit(10).and_then(|d| l.items.get((d as usize).wrapping_sub(1))).or_else(|| l.items.iter().find(|it| crate::dlg::mnemonic(it.0) == Some(c))).map(|it| it.1)
}

/// The line (or two) of choices of `level` at the bottom of the screen.
pub fn draw(wp: &crate::ui::Wp, g: &mut crate::grid::Grid, level: u8) {
    use crate::keys::Input;
    use crate::ui::HitAction;
    let Some(l) = LEVELS.get(level as usize) else { return };
    let st = wp.theme.normal;
    let hi = wp.mnemonic_style();
    let two = l.first_row > 0 && g.rows >= 2;
    let mut row = g.rows.saturating_sub(if two { 2 } else { 1 });
    g.fill_row(row, 0, g.cols, ' ', st);
    let mut c = g.text(0, row, l.prefix, wp.strong());
    for (k, it) in l.items.iter().enumerate() {
        if two && k == l.first_row {
            row += 1;
            g.fill_row(row, 0, g.cols, ' ', st);
            c = 0;
        }
        let c0 = c;
        c = g.text(c, row, &format!("{} ", k + 1), wp.theme.bold);
        c = g.text_mn(c, row, it.0, st, hi);
        wp.hit(row, c0, c, HitAction::Input(Input::Char(char::from_digit(k as u32 + 1, 10).unwrap_or('0'))));
        if k + 1 < l.items.len() {
            c = g.text(c, row, if two && k + 1 == l.first_row { ";" } else { "; " }, st);
        }
    }
    c = g.text(c, row, ": ", st);
    g.text(c, row, "0", wp.strong());
    g.cursor = Some((c.min(g.cols.saturating_sub(1)), row));
}
