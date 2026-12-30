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

// ------------------------------------------- date codes in other files

/// A piece of a date format: the number of its character with `0` for a
/// leading zero (or an abbreviated word), `_` for a leading space, ` ` for
/// neither; `s` the seconds; or text.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Date(char, char),
    Text(char),
}

/// Is the `%` at `k` that of `%s`, the seconds of 6.2?  (In front of
/// another letter it is text: `100%sure`.)
fn seconds_at(f: &[char], k: usize) -> bool {
    f[k] == '%' && f.get(k + 1) == Some(&'s') && !f.get(k + 2).is_some_and(|c| c.is_alphabetic())
}

/// `f` with `to` for the seconds.
pub fn with_seconds(f: &str, to: &str) -> String {
    let c: Vec<char> = f.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        if seconds_at(&c, k) {
            out.push_str(to);
            k += 2;
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    out
}

/// The pieces of a date format (as `menus::format_date` reads it).
pub fn parts(f: &str) -> Vec<Part> {
    let c: Vec<char> = f.chars().collect();
    let mut v = vec![];
    let mut k = 0;
    while k < c.len() {
        if seconds_at(&c, k) {
            v.push(Part::Date('s', '0'));
            k += 2;
        } else if matches!(c[k], '%' | '$') && c.get(k + 1).is_some_and(|n| ('1'..='9').contains(n)) {
            // (a word is abbreviated by either)
            let pad = if c[k] == '%' || matches!(c[k + 1], '3' | '6') { '0' } else { '_' };
            v.push(Part::Date(c[k + 1], pad));
            k += 2;
        } else {
            v.push(if c[k].is_ascii_digit() { Part::Date(c[k], ' ') } else { Part::Text(c[k]) });
            k += 1;
        }
    }
    v
}

/// The format made of `parts`; None: a text in it would be read as a date
/// character.
pub fn from_parts(parts: &[Part]) -> Option<String> {
    let mut f = String::new();
    for p in parts {
        match p {
            Part::Date('s', _) => f.push_str("%s"),
            Part::Date(c, pad) => {
                match pad {
                    '0' if !matches!(c, '4' | '5' | '9' | '0') => f.push('%'),
                    '_' if !matches!(c, '4' | '5' | '9' | '0') => f.push('$'),
                    _ => {}
                }
                f.push(*c);
            }
            Part::Text(c) => f.push(*c),
        }
    }
    let same = |a: &Part, b: &Part| match (a, b) {
        (Part::Date(x, _), Part::Date(y, _)) => x == y,
        _ => a == b,
    };
    let back = self::parts(&f);
    (back.len() == parts.len() && !f.is_empty() && back.iter().zip(parts).all(|(a, b)| same(a, b))).then_some(f)
}

/// Is `doc` in German, for the names of months and days?
pub fn german(doc: &crate::doc::Document) -> bool {
    use crate::doc::{Code, El};
    let lang = doc.initial_codes.iter().chain(&doc.els).find_map(|e| match e {
        El::Code(Code::Fmt(crate::fmt::Fmt::Lang(l))) => Some(l == "DE" || l == "SD"),
        _ => None,
    });
    lang == Some(true) || crate::layout::GERMAN_DATES.load(std::sync::atomic::Ordering::Relaxed)
}

/// The instruction of Word's DATE field for the format `f`.
pub fn word_instr(f: &str) -> String {
    let mut pic = String::new();
    let mut quoted = false;
    for p in parts(f) {
        let (s, text) = match p {
            Part::Date(c, pad) => (
                match (c, pad == '0') {
                    ('1', z) => if z { "dd" } else { "d" },
                    ('2', z) => if z { "MM" } else { "M" },
                    ('3', z) => if z { "MMM" } else { "MMMM" },
                    ('4', _) => "yyyy",
                    ('5', _) => "yy",
                    ('6', z) => if z { "ddd" } else { "dddd" },
                    ('7', z) => if z { "HH" } else { "H" },
                    ('8', z) => if z { "hh" } else { "h" },
                    ('9', _) => "mm",
                    ('0', _) => "am/pm",
                    _ => "ss",
                }
                .to_string(),
                false,
            ),
            // (quotes would end the text or the picture)
            Part::Text('\'') => ("\u{2019}".into(), true),
            Part::Text('"') => ("\u{201d}".into(), true),
            Part::Text(c) => (c.to_string(), c.is_alphabetic() || c == '\\'),
        };
        // (a blank between two words of text stays in the quotes)
        if text != quoted && !(quoted && s == " ") {
            pic.push('\'');
            quoted = text;
        }
        pic.push_str(&s);
    }
    if quoted {
        pic.push('\'');
    }
    // (hours and minutes alone are a time)
    let v = parts(f);
    let day = v.iter().any(|p| matches!(p, Part::Date('1'..='6', _)));
    let head = if !day && v.iter().any(|p| matches!(p, Part::Date(..))) { "TIME" } else { "DATE" };
    format!("{head} \\@ \"{pic}\"")
}

/// The date format of a DATE or TIME field of Word; None: another field,
/// or a picture this program has no format for.
#[cfg(test)]
pub fn from_word(instr: &str) -> Option<String> {
    from_word_in(instr, false)
}

/// The same; `german`: the language of the file, for a field without a
/// picture.
pub fn from_word_in(instr: &str, german: bool) -> Option<String> {
    let t = instr.trim();
    let head = t.split(|c: char| c.is_whitespace() || c == '\\').next()?;
    let time = head.eq_ignore_ascii_case("TIME");
    if !time && !head.eq_ignore_ascii_case("DATE") {
        return None;
    }
    let Some((_, pic)) = t.split_once("\\@") else {
        // (without a picture: the short date or the time of the country;
        // other calendars stay as their text)
        let other = ["\\h", "\\s", "\\u"].iter().any(|s| t.to_ascii_lowercase().contains(s));
        return (!other).then(|| match (time, german) {
            (true, false) => "8:9 0",
            (true, true) => "%7:9",
            (false, false) => "2/1/4",
            (false, true) => "%1.%2.4",
        }
        .to_string());
    };
    let pic = pic.trim_start();
    let pic = match pic.chars().next()? {
        '"' => pic[1..].split('"').next()?,
        '\u{201c}' | '\u{201d}' => pic.trim_start_matches(['\u{201c}', '\u{201d}']).split(['\u{201d}', '"']).next()?,
        _ => pic.split_whitespace().next()?,
    };
    let c: Vec<char> = pic.trim().chars().collect();
    // (`word_instr` cannot write straight quotes)
    let straight = |c: char| Part::Text(match c {
        '\u{2019}' => '\'',
        '\u{201d}' => '"',
        c => c,
    });
    let mut v = vec![];
    let mut k = 0;
    while k < c.len() {
        let low: String = c[k..].iter().take(5).collect::<String>().to_ascii_lowercase();
        if c[k] == '\'' {
            k += 1;
            while k < c.len() && c[k] != '\'' {
                v.push(straight(c[k]));
                k += 1;
            }
            k += 1;
            continue;
        }
        if low == "am/pm" {
            v.push(Part::Date('0', ' '));
            k += 5;
            continue;
        }
        let n = c[k..].iter().take_while(|x| **x == c[k]).count();
        let z = if n == 2 { '0' } else { ' ' };
        let w = if n == 3 { '0' } else { ' ' };
        v.push(match (c[k], n) {
            ('d' | 'D', 1 | 2) => Part::Date('1', z),
            ('d' | 'D', _) => Part::Date('6', w),
            ('M', 1 | 2) => Part::Date('2', z),
            ('M', _) => Part::Date('3', w),
            ('y' | 'Y', 1 | 2) => Part::Date('5', ' '),
            ('y' | 'Y', _) => Part::Date('4', ' '),
            ('H', _) => Part::Date('7', z),
            ('h', _) => Part::Date('8', z),
            ('m', _) => Part::Date('9', ' '),
            ('s' | 'S', _) => Part::Date('s', '0'),
            (x, _) => {
                v.push(straight(x));
                k += 1;
                continue;
            }
        });
        k += n;
    }
    from_parts(&v)
}

/// The data style `name` of an OpenDocument file for the format `f`, and
/// whether it is one of a time (nothing of the date in it).
pub fn odf_style(name: &str, f: &str, german: bool) -> (String, bool) {
    let v = parts(f);
    let time = !v.iter().any(|p| matches!(p, Part::Date('1'..='6', _))) && v.iter().any(|p| matches!(p, Part::Date(..)));
    let tag = if time { "number:time-style" } else { "number:date-style" };
    let mut x = format!("<{tag} style:name=\"{name}\"{}>", if german { " number:language=\"de\" number:country=\"DE\"" } else { " number:language=\"en\" number:country=\"US\"" });
    let mut text = String::new();
    let put = |x: &mut String, text: &mut String| {
        if !text.is_empty() {
            x.push_str(&format!("<number:text>{}</number:text>", crate::docx::xml_esc(text)));
            text.clear();
        }
    };
    for p in v {
        let (c, z) = match p {
            Part::Text(c) => {
                text.push(c);
                continue;
            }
            Part::Date(c, pad) => (c, pad == '0'),
        };
        put(&mut x, &mut text);
        let long = |on: bool| if on { " number:style=\"long\"" } else { "" };
        x.push_str(&match c {
            '1' => format!("<number:day{}/>", long(z)),
            '2' => format!("<number:month{}/>", long(z)),
            '3' => format!("<number:month number:textual=\"true\"{}/>", long(!z)),
            '4' => format!("<number:year{}/>", long(true)),
            '5' => "<number:year/>".into(),
            '6' => format!("<number:day-of-week{}/>", long(!z)),
            '7' | '8' => format!("<number:hours{}/>", long(z)),
            '9' => format!("<number:minutes{}/>", long(true)),
            '0' => "<number:am-pm/>".into(),
            _ => format!("<number:seconds{}/>", long(true)),
        });
    }
    put(&mut x, &mut text);
    x.push_str(&format!("</{tag}>"));
    (x, time)
}

/// The format of a data style: the names of its parts (without
/// `number:`), whether each is textual and long, and its text.
pub fn from_odf(kids: &[(String, bool, bool, String)]) -> Option<String> {
    let twelve = kids.iter().any(|k| k.0 == "am-pm");
    let mut v = vec![];
    for (name, textual, long, text) in kids {
        let z = if *long { '0' } else { ' ' };
        let w = if *long { ' ' } else { '0' };
        v.push(match name.as_str() {
            "day" => Part::Date('1', z),
            "month" if *textual => Part::Date('3', w),
            "month" => Part::Date('2', z),
            "year" => Part::Date(if *long { '4' } else { '5' }, ' '),
            "day-of-week" => Part::Date('6', w),
            "hours" => Part::Date(if twelve { '8' } else { '7' }, z),
            "minutes" => Part::Date('9', ' '),
            "seconds" => Part::Date('s', '0'),
            "am-pm" => Part::Date('0', ' '),
            "text" => {
                v.extend(text.chars().map(Part::Text));
                continue;
            }
            _ => return None,
        });
    }
    from_parts(&v)
}

/// The words of 6.x for a date character (group D4/22, measured on 6.2):
/// `0xFA00` and this; plain, with a zero (or the short word), with a space.
const WORDS6: [(char, [u8; 3]); 11] = [
    ('1', [0x04, 0x05, 0x06]),
    ('2', [0x0C, 0x0D, 0x0E]),
    ('3', [0x08, 0x09, 0x09]),
    ('4', [0x10, 0x10, 0x10]),
    ('5', [0x13, 0x13, 0x13]),
    ('6', [0x00, 0x01, 0x01]),
    ('7', [0x1A, 0x1B, 0x1C]),
    ('8', [0x17, 0x18, 0x19]),
    ('9', [0x21, 0x21, 0x21]),
    ('0', [0x26, 0x26, 0x26]),
    ('s', [0x24, 0x24, 0x24]),
];

/// The code a 6.x file has for a part of a date.
pub fn code6(c: char, pad: char) -> u8 {
    let k = match pad {
        '0' => 1,
        '_' => 2,
        _ => 0,
    };
    WORDS6.iter().find(|w| w.0 == c).map_or(0x10, |w| w.1[k])
}

/// The part of a date the code `b` of a 6.x file stands for (capitals and
/// roman numbers: the nearest there is).
pub fn from_code6(b: u8) -> Option<Part> {
    let pad = |k: u8| [' ', '0', '_', ' '][(k & 3) as usize];
    let word = |k: u8| if matches!(k, 1 | 2) { '0' } else { ' ' };
    Some(match b {
        0x00..=0x03 => Part::Date('6', word(b)),
        0x04..=0x07 => Part::Date('1', pad(b - 4)),
        0x08..=0x0B => Part::Date('3', word(b - 8)),
        0x0C..=0x0F => Part::Date('2', pad(b - 0x0C)),
        0x10 | 0x11 => Part::Date('4', ' '),
        0x12..=0x15 => Part::Date('5', ' '),
        0x17..=0x19 => Part::Date('8', pad(b - 0x17)),
        0x1A..=0x1C => Part::Date('7', pad(b - 0x1A)),
        0x20..=0x22 => Part::Date('9', ' '),
        0x23..=0x25 => Part::Date('s', '0'),
        0x26..=0x29 => Part::Date('0', ' '),
        _ => return None,
    })
}
