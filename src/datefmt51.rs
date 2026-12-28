//! Shift-F5, 3 Date Format in the 5.1 interface: the full screen of the
//! date format characters, with the prompt `Date format:` on the bottom
//! line, laid out as in 5.1.  Enter or F7 takes what is typed and goes
//! back to the Shift-F5 menu, as in 5.1 (measured); Cancel goes back to it
//! too and changes nothing.  The characters listed are the ones
//! `menus::format_date` understands; the examples are worked out by it.

use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::Prompt;
use crate::ui::{Outcome, Screen, ScreenKind, Wp};

pub struct DateFormat {
    p: Box<Prompt>,
}

pub fn screen(wp: &Wp) -> Box<dyn Screen> {
    let cur = wp.date_format();
    let mut p = Prompt::new("Date format:", &cur, |wp, s| {
        if let Some(s) = s {
            wp.set_date_format(&s);
        }
        Some(crate::menus::date_menu_line() as Box<dyn Screen>)
    });
    // (5.1: the cursor on the first character; the first key typed
    // replaces the format)
    p.pos = 0;
    Box::new(DateFormat { p })
}

/// The characters and what each stands for.
const CHARS: [(&str, &str); 11] = [
    ("1", "Day of the Month"),
    ("2", "Month (number)"),
    ("3", "Month (word)"),
    ("4", "Year (all four digits)"),
    ("5", "Year (last two digits)"),
    ("6", "Day of the Week (word)"),
    ("7", "Hour (24-hour clock)"),
    ("8", "Hour (12-hour clock)"),
    ("9", "Minute"),
    ("0", "am / pm"),
    ("%,$", "Put in front of a character:"),
];

/// The examples: format, and the date they are worked out for (Tuesday,
/// 5 March 2024, 9:07 in the morning).
const EXAMPLES: [&str; 5] = ["3 1, 4", "%6 %3 1, 4", "%2/%1/5 (6)", "$2/$1/5 (%6)", "8:90"];
const WHEN: (i64, u32, u32, u32, u32, u32) = (2024, 3, 5, 9, 7, 2);

impl Screen for DateFormat {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn full_screen(&self) -> bool {
        true
    }
    fn take_text(&mut self, s: &str) -> bool {
        self.p.take_text(s)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            // F7 as Enter (measured)
            Input::Func(Func::Exit) => self.p.input(wp, &Input::Func(Func::Enter)),
            // (Shift-F5 does nothing here; the next key typed still
            // replaces the format, measured)
            Input::Func(Func::DateOutline) => Outcome::Keep,
            _ => match self.p.input(wp, i) {
                // (Cancel: back to the menu, the format as it was)
                Outcome::Close => Outcome::Replace(crate::menus::date_menu_line()),
                o => o,
            },
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let hi = wp.theme.block;
        g.clear(st);
        g.text(0, 0, "Date Format", wp.strong());
        g.text(5, 2, "Character", hi);
        g.text(17, 2, "Meaning", hi);
        let mut row = 3;
        for (c, m) in CHARS {
            g.text(8, row, c, st);
            g.text(17, row, m, st);
            row += 1;
        }
        g.text(19, row, "% pads a number below 10 with a zero, $ with a space", st);
        g.text(19, row + 1, "Either one shortens a month or a day of the week", st);
        row += 3;
        let german = crate::fmtmenu::german_dates(wp);
        let w = EXAMPLES.iter().map(|e| e.chars().count()).max().unwrap_or(0);
        for (k, e) in EXAMPLES.iter().enumerate() {
            if k == 0 {
                g.text(5, row, "Examples:", st);
            }
            let out = crate::menus::format_date_of(e, german, WHEN);
            g.text(16, row, &format!("{e:<w$} = {out}"), st);
            row += 1;
        }
        // the prompt on the bottom line, with the cursor in it
        self.p.draw(wp, g);
    }
}
