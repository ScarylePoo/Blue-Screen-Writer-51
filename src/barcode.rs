//! POSTNET bar code (from 6.x): `[Bar Code]`, the ZIP code of an address
//! as a row of tall and short bars (Format, Other, Bar Code; Envelope).
//!
//! The code holds the digits: 5 (ZIP), 9 (ZIP+4) or 11 (delivery point).
//! Printed: a tall frame bar, five bars for every digit (two of them
//! tall), the check digit that brings the sum of all digits to a multiple
//! of ten, a tall frame bar.  The measurements are those 6.2 writes into
//! its files: a bar every 56/1200", 24/1200" wide, 152/1200" tall.

use crate::doc::*;
use crate::fmt::Fmt;
use crate::screens::Prompt;
use crate::ui::{Screen, Wp};

/// Distance from bar to bar, the width of a bar, the height of a tall and
/// of a short bar (1/1200").
pub const PITCH: i32 = 56;
pub const BAR_W: i32 = 24;
pub const TALL: i32 = 152;
pub const SHORT: i32 = 60;

/// The tall bars of the digits 0 to 9 (weights 7 4 2 1 0).
const DIGITS: [u8; 10] = [0b11000, 0b00011, 0b00101, 0b00110, 0b01001, 0b01010, 0b01100, 0b10001, 0b10010, 0b10100];

/// The digits of what was typed (`12345-6789` → `123456789`), when they
/// are 5, 9 or 11.
pub fn digits(s: &str) -> Option<String> {
    let s = s.trim();
    if !s.chars().all(|c| c.is_ascii_digit() || c == '-' || c == ' ') {
        return None;
    }
    let d: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    matches!(d.len(), 5 | 9 | 11).then_some(d)
}

/// The digit that brings the sum to a multiple of ten.
pub fn check_digit(d: &str) -> u32 {
    let sum: u32 = d.chars().filter_map(|c| c.to_digit(10)).sum();
    (10 - sum % 10) % 10
}

/// The bars from left to right: `true` is a tall one.
pub fn bars(d: &str) -> Vec<bool> {
    let mut v = vec![true];
    for n in d.chars().filter_map(|c| c.to_digit(10)).chain([check_digit(d)]) {
        v.extend((0..5).rev().map(|b| DIGITS[n as usize] >> b & 1 == 1));
    }
    v.push(true);
    v
}

/// The width of the whole code.
pub fn width(d: &str) -> i32 {
    let n = d.chars().filter(|c| c.is_ascii_digit()).count() as i32 * 5 + 7;
    (n - 1) * PITCH + BAR_W
}

/// `12345`, `12345-6789`, `12345-6789-01`: the digits as they are read.
pub fn shown(d: &str) -> String {
    let c: Vec<char> = d.chars().collect();
    match c.len() {
        9 => format!("{}-{}", c[..5].iter().collect::<String>(), c[5..].iter().collect::<String>()),
        11 => format!("{}-{}-{}", c[..5].iter().collect::<String>(), c[5..9].iter().collect::<String>(), c[9..].iter().collect::<String>()),
        _ => d.to_string(),
    }
}

/// The bars as rectangles `(x, y, w, h)` standing on the baseline `base`,
/// from `x` to the right.
pub fn rects(d: &str, x: i32, base: i32) -> Vec<(i32, i32, i32, i32)> {
    bars(d).iter().enumerate().map(|(k, tall)| {
        let h = if *tall { TALL } else { SHORT };
        (x + k as i32 * PITCH, base - h, BAR_W, h)
    }).collect()
}

/// The ZIP code of an address: the last group of five digits (with `-`
/// and four more) in its last line that has one.
pub fn find_zip(address: &str) -> String {
    for line in address.lines().rev() {
        let c: Vec<char> = line.chars().collect();
        let mut end = c.len();
        while end > 0 {
            if !c[end - 1].is_ascii_digit() {
                end -= 1;
                continue;
            }
            let mut start = end;
            while start > 0 && (c[start - 1].is_ascii_digit() || c[start - 1] == '-') {
                start -= 1;
            }
            let tok: String = c[start..end].iter().collect();
            let d: String = tok.chars().filter(|x| x.is_ascii_digit()).collect();
            let shape = tok.len() == 5 || (tok.len() == 10 && c[start + 5] == '-');
            // (a house number at the start of the line is no ZIP code)
            if shape && matches!(d.len(), 5 | 9) && start > 0 {
                return tok;
            }
            end = start;
        }
        if !line.trim().is_empty() {
            break;
        }
    }
    String::new()
}

const BAD: &str = "A POSTNET bar code has 5, 9 or 11 digits";

/// Format, Other, Bar Code: the digits; `at` is the code that is changed.
pub fn prompt(wp: &Wp, at: Option<usize>) -> Box<dyn Screen> {
    let init = match at.and_then(|i| wp.ed_ref().doc.els.get(i)) {
        Some(El::Code(Code::Fmt(Fmt::BarCode(d)))) => shown(d),
        _ => String::new(),
    };
    Prompt::new("POSTNET Bar Code (5, 9 or 11 digits): ", &init, move |wp, s| {
        let s = s?;
        if s.trim().is_empty() {
            return None;
        }
        let Some(d) = digits(&s) else {
            wp.flash(BAD);
            return None;
        };
        let e = wp.ed();
        match at {
            Some(i) if matches!(e.doc.els.get(i), Some(El::Code(Code::Fmt(Fmt::BarCode(_))))) => {
                e.snapshot();
                e.doc.els[i] = El::Code(Code::Fmt(Fmt::BarCode(d)));
                e.dirty();
            }
            _ => e.insert_code(Code::Fmt(Fmt::BarCode(d))),
        }
        wp.after_edit();
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(d: &str) -> String {
        bars(d).iter().map(|t| if *t { '|' } else { '.' }).collect()
    }

    #[test]
    fn the_bars_of_a_zip_code() {
        // 5 digits: 32 bars; the check digit of 12345 is 5
        assert_eq!(check_digit("12345"), 5);
        assert_eq!(pattern("12345"), "|...||..|.|..||..|..|.|.|..|.|.|");
        assert_eq!(check_digit("00000"), 0);
        assert_eq!(pattern("00000"), format!("|{}|", "||...".repeat(6)));
        // ZIP+4 and delivery point: 52 and 62 bars, two tall in every digit
        for (d, n) in [("12345", 32), ("123456789", 52), ("12345678901", 62)] {
            let b = bars(d);
            assert_eq!(b.len(), n);
            assert!(b[1..n - 1].chunks(5).all(|c| c.iter().filter(|t| **t).count() == 2), "{d}");
            let sum: u32 = d.chars().filter_map(|c| c.to_digit(10)).sum::<u32>() + check_digit(d);
            assert_eq!(sum % 10, 0);
        }
        // the widths 6.2 writes for them
        assert_eq!([width("12345"), width("123456789"), width("12345678901")], [1760, 2880, 3440]);
        let r = rects("12345", 1200, 2000);
        assert_eq!(r[0], (1200, 2000 - TALL, BAR_W, TALL));
        assert_eq!(r[1], (1256, 2000 - SHORT, BAR_W, SHORT));
    }

    #[test]
    fn what_is_typed_and_what_is_found() {
        assert_eq!(digits("12345").as_deref(), Some("12345"));
        assert_eq!(digits(" 12345-6789 ").as_deref(), Some("123456789"));
        assert_eq!(digits("12345-6789-01").as_deref(), Some("12345678901"));
        assert_eq!(digits("1234"), None);
        assert_eq!(digits("12345a"), None);
        assert_eq!(shown("123456789"), "12345-6789");
        assert_eq!(shown("12345678901"), "12345-6789-01");
        assert_eq!(find_zip("Ms Ada Example\n4 Mill Lane\nOldtown, NY 12345-6789"), "12345-6789");
        assert_eq!(find_zip("Ada Example\n12345 Long Road\nOldtown NY 54321\n"), "54321");
        assert_eq!(find_zip("Ada Example\n4 Mill Lane\nOldtown AB1 2CD"), "");
        assert_eq!(find_zip("12345 Long Road"), "");
    }
}
