//! Lotus 1-2-3 (.wks, .wk1, .wk3, .wk4, .123) and Quattro Pro (.wq1,
//! .wq2, .wb1, .wb2) worksheets.
//!
//! All of them are streams of records `type u16, length u16, data`, the
//! first being BOF (type 0) with a version word:
//!
//! * 0x0404 / 0x0405 / 0x0406 (1-2-3 1A, Symphony, 1-2-3 2.x) and 0x5120 /
//!   0x5121 (Quattro Pro for DOS): cells are `format u8, column u16, row
//!   u16, value`: INTEGER 0x0D, NUMBER 0x0E, LABEL 0x0F, FORMULA 0x10 with
//!   its last result, STRING 0x33 (the text result of the formula before
//!   it); named ranges 0x0B / 0x47.
//! * 0x1000 … 0x1005 (1-2-3 3.x and later; BOF is 26 bytes): cells are
//!   `row u16, sheet u8, column u8, value`: LABEL 0x16, NUMBER 0x17 (80-bit
//!   float), SMALLNUM 0x18, FORMULA 0x19, FORMULASTRING 0x1A, and in the
//!   later versions 0x25 … 0x28.
//! * 0x1001 / 0x1002 with a 2-byte BOF (Quattro Pro for Windows 1, 5, 6):
//!   cells are `column u8, sheet u8, row u16, format u16, value` with the
//!   record types of 1-2-3 2.x.

use crate::fmt_text::Enc;
use crate::sheetbook::{Book, NumKind, num_text, range_name};

fn u16_at(b: &[u8], o: usize) -> usize {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize).unwrap_or(0)
}
fn i16_at(b: &[u8], o: usize) -> f64 {
    u16_at(b, o) as u16 as i16 as f64
}
fn f64_at(b: &[u8], o: usize) -> f64 {
    b.get(o..o + 8).map(|s| f64::from_le_bytes(s.try_into().unwrap())).unwrap_or(0.0)
}
/// 80-bit extended float.
fn f80_at(b: &[u8], o: usize) -> f64 {
    let Some(s) = b.get(o..o + 10) else { return 0.0 };
    let mant = u64::from_le_bytes(s[..8].try_into().unwrap());
    let se = u16::from_le_bytes([s[8], s[9]]);
    let exp = (se & 0x7FFF) as i32;
    if exp == 0x7FFF {
        return f64::NAN;
    }
    let v = mant as f64 * 2f64.powi(exp - 16383 - 63);
    if se & 0x8000 != 0 { -v } else { v }
}
fn zstr(b: &[u8]) -> &[u8] {
    &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]
}

fn records(b: &[u8]) -> Vec<(u16, &[u8])> {
    let mut out = vec![];
    let mut p = 0;
    while p + 4 <= b.len() {
        let t = u16::from_le_bytes([b[p], b[p + 1]]);
        let len = u16_at(b, p + 2);
        let end = (p + 4 + len).min(b.len());
        out.push((t, &b[p + 4..end]));
        p = end;
        if t == 1 {
            break;
        }
    }
    out
}

pub fn read(b: &[u8]) -> Result<Book, String> {
    let recs = records(b);
    let Some(&(0, bof)) = recs.first() else { return Err("not a worksheet file".into()) };
    let ver = u16_at(bof, 0);
    match (bof.len(), ver) {
        (2, 0x1001..=0x1007) => Ok(read_qpw(&recs)),
        (2, _) => Ok(read_wk1(&recs, ver)),
        (_, 0x1000..=0x1005) => Ok(read_wk3(&recs)),
        _ => Err("unknown worksheet version".into()),
    }
}

// ================================================================ 1-2-3 1A/2.x, Quattro Pro for DOS

/// Dates and times of the format byte: bits 4–6 = 7 (special), low nibble
/// 2/3/4/9/10 = date formats, 7/8/11/12 = time formats.
fn wk1_kind(fmt: u8) -> NumKind {
    if fmt & 0x70 != 0x70 {
        return NumKind::Plain;
    }
    match fmt & 0x0F {
        2 | 3 | 4 | 9 | 10 => NumKind::Date,
        7 | 8 | 11 | 12 => NumKind::Time,
        _ => NumKind::Plain,
    }
}

fn read_wk1(recs: &[(u16, &[u8])], ver: usize) -> Book {
    // 1-2-3 writes its own character set (close to Latin-1 from 0xA0 on);
    // Quattro Pro and many other writers use the DOS code page.
    let quattro = ver & 0xFF00 == 0x5100;
    let dos = quattro || recs.iter().any(|&(t, d)| matches!(t, 0x0F | 0x33) && d.iter().skip(5).any(|&c| (0x80..0xA0).contains(&c)));
    let text = |s: &[u8]| -> String {
        if dos { crate::fmt_text::decode(s, Enc::Cp437) } else { s.iter().map(|&c| c as char).filter(|c| !c.is_control()).collect() }
    };
    let mut book = Book::default();
    book.sheet(0);
    for &(t, d) in recs {
        let (fmt, col, row) = (d.first().copied().unwrap_or(0), u16_at(d, 1), u16_at(d, 3));
        match t {
            0x0D if d.len() >= 7 => book.put(0, col, row, num_text(i16_at(d, 5), wk1_kind(fmt), false)),
            0x0E if d.len() >= 13 => book.put(0, col, row, num_text(f64_at(d, 5), wk1_kind(fmt), false)),
            0x0F if d.len() >= 6 => book.put(0, col, row, text(zstr(&d[6..]))),
            0x10 if d.len() >= 13 => book.put(0, col, row, num_text(f64_at(d, 5), wk1_kind(fmt), false)),
            0x33 if d.len() >= 5 => book.put(0, col, row, text(zstr(&d[5..]))),
            0x0B | 0x47 if d.len() >= 24 => {
                let name = text(zstr(&d[..16])).trim().to_string();
                if !name.is_empty() {
                    book.names.push((name, range_name(u16_at(d, 16), u16_at(d, 18), u16_at(d, 20), u16_at(d, 22))));
                }
            }
            _ => {}
        }
    }
    book
}

// ================================================================ 1-2-3 3.x and later

/// Multi-byte character set of 1-2-3 3.x: bytes below 0x20 choose a group
/// for the next byte(s); bytes from 0x80 on stand for code page 850.
fn lmbcs(s: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        i += 1;
        match c {
            0x14 if i + 1 < s.len() => {
                out.push(char::from_u32(u32::from(s[i]) << 8 | u32::from(s[i + 1])).unwrap_or('?'));
                i += 2;
            }
            0x01..=0x1F if i < s.len() => {
                let n = s[i];
                i += 1;
                out.push(match c {
                    1 => crate::rtf::decode_byte(n, 850),
                    5 => crate::rtf::decode_byte(n, 1251),
                    6 => crate::rtf::decode_byte(n, 1250),
                    _ if n < 0x80 => n as char,
                    _ => '?',
                });
            }
            0x01..=0x1F => {}
            _ => out.push(crate::rtf::decode_byte(c, 850)),
        }
    }
    out
}

/// SMALLNUM: an integer shifted left by one, or (low bit set) a mantissa
/// with one of eight scale factors.
fn smallnum(d: i32) -> f64 {
    if d & 1 == 0 {
        return (d >> 1) as f64;
    }
    const F: [i32; 8] = [5000, 500, -20, -200, -2000, -20000, -64, -16];
    let f = F[((d >> 1) & 7) as usize];
    let mant = (d >> 4) as f64;
    if f > 0 { mant * f as f64 } else { mant / -f as f64 }
}

/// Packed number of the later versions: mantissa in the upper 26 bits,
/// sign, divide flag and a power of ten below.
fn packed(u: u32) -> f64 {
    let mut v = (u >> 6) as f64;
    if u & 0x20 != 0 {
        v = -v;
    }
    let p = 10f64.powi((u & 15) as i32);
    if u & 0x10 != 0 { v / p } else { v * p }
}

fn read_wk3(recs: &[(u16, &[u8])]) -> Book {
    let mut book = Book::default();
    book.sheet(0);
    for &(t, d) in recs {
        if d.len() < 4 {
            continue;
        }
        let (row, sheet, col) = (u16_at(d, 0), d[2] as usize, d[3] as usize);
        let v = &d[4..];
        let num = |x: f64| num_text(x, NumKind::Plain, false);
        match t {
            // the first character of a label is its alignment prefix
            0x16 | 0x26 => book.put(sheet, col, row, lmbcs(zstr(v.get(1..).unwrap_or(&[])))),
            0x1A => book.put(sheet, col, row, lmbcs(zstr(v))),
            0x17 | 0x19 if v.len() >= 10 => {
                let x = f80_at(v, 0);
                // a formula with a text result has no number; the text follows
                if x.is_finite() {
                    book.put(sheet, col, row, num(x));
                }
            }
            0x18 if v.len() >= 2 => book.put(sheet, col, row, num(smallnum(i16_at(v, 0) as i32))),
            0x25 if v.len() >= 4 => book.put(sheet, col, row, num(packed(u32::from_le_bytes(v[..4].try_into().unwrap())))),
            0x27 | 0x28 if v.len() >= 8 => {
                let x = f64_at(v, 0);
                if x.is_finite() {
                    book.put(sheet, col, row, num(x));
                }
            }
            _ => {}
        }
    }
    book
}

// ================================================================ Quattro Pro for Windows

fn read_qpw(recs: &[(u16, &[u8])]) -> Book {
    let text = |s: &[u8]| crate::fmt_text::decode(s, Enc::Cp1252);
    let mut book = Book::default();
    book.sheet(0);
    let mut page = 0usize;
    for &(t, d) in recs {
        match t {
            // begin of a page, and its name
            0xCA if !d.is_empty() => page = d[0] as usize,
            0xCC if !d.is_empty() => {
                let n = text(zstr(d)).trim().to_string();
                if !n.is_empty() {
                    book.sheet(page).name = n;
                }
            }
            0x0D | 0x0E | 0x0F | 0x10 | 0x33 if d.len() >= 6 => {
                let (col, sheet, row) = (d[0] as usize, d[1] as usize, u16_at(d, 2));
                let v = &d[6..];
                let s = match t {
                    0x0D if v.len() >= 2 => num_text(i16_at(v, 0), NumKind::Plain, false),
                    0x0E | 0x10 if v.len() >= 8 => {
                        let x = f64_at(v, 0);
                        if !x.is_finite() {
                            continue;
                        }
                        num_text(x, NumKind::Plain, false)
                    }
                    0x0F if !v.is_empty() => text(zstr(&v[1..])),
                    0x33 => text(zstr(v)),
                    _ => continue,
                };
                book.put(sheet, col, row, s);
            }
            _ => {}
        }
    }
    book
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn rec(t: u16, d: &[u8]) -> Vec<u8> {
        let mut v = t.to_le_bytes().to_vec();
        v.extend_from_slice(&(d.len() as u16).to_le_bytes());
        v.extend_from_slice(d);
        v
    }
    fn cell(fmt: u8, col: u16, row: u16, v: &[u8]) -> Vec<u8> {
        let mut d = vec![fmt];
        d.extend_from_slice(&col.to_le_bytes());
        d.extend_from_slice(&row.to_le_bytes());
        d.extend_from_slice(v);
        d
    }

    /// A 1-2-3 2.x worksheet: labels, an integer, a number, a date, two
    /// formulas (number and text result) and a named range.
    pub fn sample_wk1(version: u16, umlaut: u8) -> Vec<u8> {
        let mut f = rec(0, &version.to_le_bytes());
        f.extend(rec(0x06, &[0, 0, 0, 0, 2, 0, 3, 0])); // RANGE
        f.extend(rec(0x0F, &cell(0xFF, 0, 0, b"'Artikel\0")));
        f.extend(rec(0x0F, &cell(0xFF, 1, 0, b"\"Menge\0")));
        f.extend(rec(0x0F, &cell(0xFF, 2, 0, b"^Datum\0")));
        f.extend(rec(0x0F, &cell(0xFF, 0, 1, &[b'\'', umlaut, b'p', b'f', b'e', b'l', 0])));
        f.extend(rec(0x0D, &cell(0xFF, 1, 1, &12i16.to_le_bytes())));
        f.extend(rec(0x0E, &cell(0xF2, 2, 1, &34408f64.to_le_bytes()))); // D1 date
        f.extend(rec(0x0F, &cell(0xFF, 0, 2, b"'Birnen\0")));
        f.extend(rec(0x0E, &cell(0x82, 1, 2, &(-7.25f64).to_le_bytes())));
        f.extend(rec(0x0E, &cell(0xF8, 2, 2, &0.75f64.to_le_bytes()))); // time
        let mut fm = 4.75f64.to_le_bytes().to_vec();
        fm.extend_from_slice(&[1, 0, 3]); // formula bytes (not read)
        f.extend(rec(0x10, &cell(0xFF, 1, 3, &fm)));
        let mut fs = f64::NAN.to_le_bytes().to_vec();
        fs.extend_from_slice(&[1, 0, 3]);
        f.extend(rec(0x10, &cell(0xFF, 0, 3, &fs)));
        f.extend(rec(0x33, &cell(0xFF, 0, 3, b"Summe\0")));
        let mut name = b"ZAHLEN\0\0\0\0\0\0\0\0\0\0".to_vec();
        for v in [1u16, 1, 1, 3] {
            name.extend_from_slice(&v.to_le_bytes());
        }
        f.extend(rec(0x0B, &name));
        f.extend(rec(1, &[]));
        f
    }

    #[test]
    fn wk1_cells_names_dates() {
        for (ver, uml) in [(0x0406u16, 0xC4u8), (0x0404, 0xC4), (0x5120, 0x8E), (0x0406, 0x8E)] {
            let f = sample_wk1(ver, uml);
            assert!(crate::sheetbook::probe(&f));
            let b = read(&f).unwrap();
            let all = b.range("").unwrap();
            assert_eq!(all[0], ["Artikel", "Menge", "Datum"], "{ver:x}");
            assert_eq!(all[1], ["Äpfel", "12", "15.03.1994"], "{ver:x}");
            assert_eq!(all[2], ["Birnen", "-7.25", "18:00"]);
            assert_eq!(all[3], ["Summe", "4.75", ""]);
            assert_eq!(b.range("zahlen").unwrap(), vec![vec!["12".to_string()], vec!["-7.25".into()], vec!["4.75".into()]]);
            assert_eq!(b.range("A2..B2").unwrap(), vec![vec!["Äpfel".to_string(), "12".into()]]);
        }
    }

    fn f80(v: f64) -> [u8; 10] {
        // exact for the values used here
        if v == 0.0 {
            return [0; 10];
        }
        let bits = v.abs().to_bits();
        let exp = ((bits >> 52) & 0x7FF) as i32 - 1023;
        let mant = (bits & ((1 << 52) - 1)) << 11 | 1 << 63;
        let mut o = [0u8; 10];
        o[..8].copy_from_slice(&mant.to_le_bytes());
        let se = (exp + 16383) as u16 | if v < 0.0 { 0x8000 } else { 0 };
        o[8..].copy_from_slice(&se.to_le_bytes());
        o
    }
    fn cell3(row: u16, sheet: u8, col: u8, v: &[u8]) -> Vec<u8> {
        let mut d = row.to_le_bytes().to_vec();
        d.extend_from_slice(&[sheet, col]);
        d.extend_from_slice(v);
        d
    }

    #[test]
    fn wk3_sheets_and_numbers() {
        let mut bof = vec![0x00, 0x10, 0x04, 0x00];
        bof.resize(26, 0);
        let mut f = rec(0, &bof);
        f.extend(rec(0x16, &cell3(0, 0, 0, b"'Name\0")));
        f.extend(rec(0x16, &cell3(0, 0, 1, &[b'\'', 0x8E, b'p', b'f', b'e', b'l', 0x14, 0x20, 0xAC, 0]))); // cp850 Ä, then U+20AC
        f.extend(rec(0x17, &cell3(1, 0, 0, &f80(-1234.5))));
        f.extend(rec(0x18, &cell3(1, 0, 1, &(42i16 << 1).to_le_bytes())));
        f.extend(rec(0x18, &cell3(1, 0, 2, &((125i16 << 4) | (3 << 1) | 1).to_le_bytes()))); // 125 / 200
        let mut fm = f80(19.0).to_vec();
        fm.extend_from_slice(&[0, 0, 0]);
        f.extend(rec(0x19, &cell3(2, 0, 0, &fm)));
        f.extend(rec(0x19, &cell3(2, 0, 1, &[0xFF; 10])));
        f.extend(rec(0x1A, &cell3(2, 0, 1, b"Text\0")));
        f.extend(rec(0x17, &cell3(4, 1, 2, &f80(0.5))));
        f.extend(rec(0x25, &cell3(5, 1, 2, &((1234u32 << 6) | 0x10 | 2).to_le_bytes()))); // 12.34
        f.extend(rec(0x27, &cell3(6, 1, 2, &2.5f64.to_le_bytes())));
        f.extend(rec(1, &[]));
        assert!(crate::sheetbook::probe(&f));
        let b = read(&f).unwrap();
        assert_eq!(b.sheets.len(), 2);
        let a = b.range("").unwrap();
        assert_eq!(a[0], ["Name", "Äpfel€", ""]);
        assert_eq!(a[1], ["-1234.5", "42", "0.625"]);
        assert_eq!(a[2], ["19", "Text", ""]);
        assert_eq!(b.range("B:C5..B:C7").unwrap(), vec![vec!["0.5".to_string()], vec!["12.34".into()], vec!["2.5".into()]]);
        assert_eq!(b.range("B").unwrap().len(), 7);
        assert_eq!(smallnum(7 << 1), 7.0);
        assert_eq!(smallnum((3 << 4) | 1), 15000.0);
        assert_eq!(smallnum((-3 << 4) | (7 << 1) | 1), -3.0 / 16.0);
    }

    #[test]
    fn quattro_pro_windows() {
        let c = |col: u8, sheet: u8, row: u16, v: &[u8]| {
            let mut d = vec![col, sheet];
            d.extend_from_slice(&row.to_le_bytes());
            d.extend_from_slice(&[0, 0]);
            d.extend_from_slice(v);
            d
        };
        let mut f = rec(0, &0x1002u16.to_le_bytes());
        f.extend(rec(0xCA, &[0]));
        f.extend(rec(0xCC, b"Umsatz\0"));
        f.extend(rec(0x0F, &c(0, 0, 0, b"'Stra\xDFe\0")));
        f.extend(rec(0x0D, &c(1, 0, 0, &(-3i16).to_le_bytes())));
        f.extend(rec(0x0E, &c(2, 0, 0, &1.5f64.to_le_bytes())));
        let mut fm = 4.5f64.to_le_bytes().to_vec();
        fm.extend_from_slice(&[0; 6]);
        f.extend(rec(0x10, &c(0, 0, 1, &fm)));
        f.extend(rec(0xCB, &[]));
        f.extend(rec(0xCA, &[1]));
        f.extend(rec(0x0F, &c(3, 1, 2, b"'zwei\0")));
        f.extend(rec(0xCB, &[]));
        f.extend(rec(1, &[]));
        let b = read(&f).unwrap();
        assert_eq!(b.range("").unwrap(), vec![vec!["Straße".to_string(), "-3".into(), "1.5".into()], vec!["4.5".into(), String::new(), String::new()]]);
        assert_eq!(b.range("Umsatz!B1").unwrap(), vec![vec!["-3".to_string()]]);
        assert_eq!(b.range("B!D3").unwrap(), vec![vec!["zwei".to_string()]]);
    }
}
