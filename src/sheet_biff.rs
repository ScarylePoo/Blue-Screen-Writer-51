//! Excel .xls files: BIFF2, BIFF3 and BIFF4 worksheets (Excel 2 to 4, a
//! bare record stream) and BIFF5 / BIFF8 workbooks (Excel 5, 95, 97 to
//! 2003: the `Book` / `Workbook` stream of an OLE2 compound file).
//!
//! Records are `id u16, length u16, data`.  Read: the cell records
//! (INTEGER, NUMBER, RK, MULRK, LABEL, RSTRING, LABELSST, BOOLERR and
//! FORMULA with its stored result and STRING), the shared string table
//! with its CONTINUE records, number formats (to tell dates and times from
//! plain numbers), the 1904 date system, the code page, the sheets and the
//! defined names that stand for one cell or one area.

use crate::fmt_text::Enc;
use crate::sheetbook::{Book, NumKind, num_text, range_name};
use std::collections::HashMap;

struct Rec<'a> {
    id: u16,
    off: usize,
    d: &'a [u8],
}

fn records(b: &[u8]) -> Vec<Rec<'_>> {
    let mut out = vec![];
    let mut p = 0;
    while p + 4 <= b.len() {
        let id = u16::from_le_bytes([b[p], b[p + 1]]);
        let len = u16::from_le_bytes([b[p + 2], b[p + 3]]) as usize;
        let end = (p + 4 + len).min(b.len());
        out.push(Rec { id, off: p, d: &b[p + 4..end] });
        p = end;
    }
    out
}

fn u16_at(b: &[u8], o: usize) -> usize {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize).unwrap_or(0)
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).unwrap_or(0)
}
fn f64_at(b: &[u8], o: usize) -> f64 {
    b.get(o..o + 8).map(|s| f64::from_le_bytes(s.try_into().unwrap())).unwrap_or(0.0)
}

/// RK number: bit 0 = divide by 100, bit 1 = 30-bit integer, otherwise
/// the upper 30 bits of a double.
fn rk(v: u32) -> f64 {
    let x = if v & 2 != 0 { ((v as i32) >> 2) as f64 } else { f64::from_bits(((v & 0xFFFF_FFFC) as u64) << 32) };
    if v & 1 != 0 { x / 100.0 } else { x }
}

/// Does a number format show a date, a time or a plain number?
fn format_kind(code: &str) -> NumKind {
    let code = code.split(';').next().unwrap_or("").to_lowercase();
    if code == "general" || code == "standard" {
        return NumKind::Plain;
    }
    let mut plain = String::new();
    let mut it = code.chars();
    let mut elapsed = false;
    while let Some(c) = it.next() {
        match c {
            '"' => {
                for q in it.by_ref() {
                    if q == '"' {
                        break;
                    }
                }
            }
            '[' => {
                let inner: String = it.by_ref().take_while(|&q| q != ']').collect();
                elapsed |= matches!(inner.as_str(), "h" | "hh" | "m" | "mm" | "s" | "ss");
            }
            '\\' | '_' | '*' => {
                it.next();
            }
            c => plain.push(c),
        }
    }
    let has = |s: &str| s.chars().any(|c| plain.contains(c));
    let time = elapsed || has("hs") || plain.contains("am/pm");
    if has("0#") && !time {
        return NumKind::Plain;
    }
    // t and j: the day and year letters of German versions, which wrote
    // the formats of Excel 2 to 4 in their own language
    let date = has("dytj") || (plain.contains('m') && !time);
    match (date, time) {
        (true, true) => NumKind::DateTime,
        (true, false) => NumKind::Date,
        (false, true) => NumKind::Time,
        _ => NumKind::Plain,
    }
}

/// Formats that have a fixed number and need no FORMAT record (BIFF5/8).
fn builtin_kind(idx: usize) -> NumKind {
    match idx {
        14..=17 | 27..=31 | 34 | 36 | 50..=58 => NumKind::Date,
        18..=21 | 32 | 33 | 35 | 45..=47 => NumKind::Time,
        22 => NumKind::DateTime,
        _ => NumKind::Plain,
    }
}

fn error_text(code: u8) -> &'static str {
    match code {
        0x00 => "#NULL!",
        0x07 => "#DIV/0!",
        0x0F => "#VALUE!",
        0x17 => "#REF!",
        0x1D => "#NAME?",
        0x24 => "#NUM!",
        _ => "#N/A",
    }
}

struct St {
    /// 2, 3, 4, 5 or 8
    ver: u8,
    enc: Enc,
    date1904: bool,
    /// format number → code (BIFF2 to 4: the position of the record)
    formats: HashMap<usize, String>,
    n_formats: usize,
    /// XF number → format number
    xf: Vec<usize>,
    sst: Vec<String>,
    /// (stream offset, kind, name) of every sheet
    bound: Vec<(usize, u8, String)>,
    /// EXTERNSHEET of BIFF8: first sheet of each entry
    ext: Vec<usize>,
    names: Vec<(String, Option<usize>, String)>,
}

impl St {
    fn bytes(&self, s: &[u8]) -> String {
        crate::fmt_text::decode(s, self.enc)
    }

    /// A string with a length of `lw` bytes at `o`: 8-bit text up to BIFF5,
    /// a Unicode string (flag byte: 16-bit, rich, phonetic) in BIFF8.
    fn string(&self, d: &[u8], o: usize, lw: usize) -> String {
        let n = if lw == 1 { d.get(o).copied().unwrap_or(0) as usize } else { u16_at(d, o) };
        let p = o + lw;
        if self.ver < 8 {
            return self.bytes(d.get(p..(p + n).min(d.len())).unwrap_or(&[]));
        }
        let flags = d.get(p).copied().unwrap_or(0);
        let mut q = p + 1;
        if flags & 8 != 0 {
            q += 2;
        }
        if flags & 4 != 0 {
            q += 4;
        }
        uni(d, q, n, flags & 1 != 0)
    }

    fn kind_of_format(&self, f: usize) -> NumKind {
        match self.formats.get(&f) {
            Some(code) => format_kind(code),
            None if self.ver >= 5 => builtin_kind(f),
            None => NumKind::Plain,
        }
    }

    /// The number kind of a cell from its attribute bytes at `d[4..]`.
    fn kind(&self, d: &[u8]) -> NumKind {
        let f = if self.ver == 2 {
            (d.get(5).copied().unwrap_or(0) & 0x3F) as usize
        } else {
            match self.xf.get(u16_at(d, 4)) {
                Some(&f) => f,
                None => return NumKind::Plain,
            }
        };
        self.kind_of_format(f)
    }

    fn num(&self, v: f64, d: &[u8]) -> String {
        num_text(v, self.kind(d), self.date1904)
    }
}

fn uni(d: &[u8], o: usize, n: usize, wide: bool) -> String {
    if wide {
        let u: Vec<u16> = (0..n).map_while(|k| d.get(o + 2 * k..o + 2 * k + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))).collect();
        String::from_utf16_lossy(&u)
    } else {
        d.get(o..(o + n).min(d.len())).unwrap_or(&[]).iter().map(|&c| c as char).collect()
    }
}

/// The shared string table.  A string may run over into CONTINUE records;
/// where its characters are split, the next record starts with a new flag
/// byte (8 or 16 bit).
fn read_sst(chunks: &[&[u8]]) -> Vec<String> {
    let mut out = vec![];
    let (mut c, mut p) = (0usize, 8usize);
    let total = chunks.first().map(|d| u32_at(d, 4) as usize).unwrap_or(0);
    // move to the next record when the current one is used up
    fn settle(chunks: &[&[u8]], c: &mut usize, p: &mut usize) -> bool {
        while *c < chunks.len() && *p >= chunks[*c].len() {
            *p -= chunks[*c].len();
            *c += 1;
        }
        *c < chunks.len()
    }
    while out.len() < total && settle(chunks, &mut c, &mut p) {
        let d = chunks[c];
        let n = u16_at(d, p);
        let flags = d.get(p + 2).copied().unwrap_or(0);
        p += 3;
        let runs = if flags & 8 != 0 {
            p += 2;
            u16_at(d, p - 2)
        } else {
            0
        };
        let ext = if flags & 4 != 0 {
            p += 4;
            u32_at(d, p - 4) as usize
        } else {
            0
        };
        let mut wide = flags & 1 != 0;
        let mut u: Vec<u16> = Vec::with_capacity(n);
        while u.len() < n {
            if p >= chunks[c].len() {
                // the characters go on in the next record, after a flag byte
                c += 1;
                if c >= chunks.len() {
                    break;
                }
                wide = chunks[c].first().copied().unwrap_or(0) & 1 != 0;
                p = 1;
                continue;
            }
            let d = chunks[c];
            if wide {
                if p + 2 > d.len() {
                    p = d.len();
                    continue;
                }
                u.push(u16::from_le_bytes([d[p], d[p + 1]]));
                p += 2;
            } else {
                u.push(d[p] as u16);
                p += 1;
            }
        }
        out.push(String::from_utf16_lossy(&u));
        p += runs * 4 + ext;
        if c >= chunks.len() {
            break;
        }
    }
    out
}

/// The single cell or area a name formula stands for: (sheet, range).
fn name_area(st: &St, f: &[u8]) -> Option<(Option<usize>, String)> {
    let tok = *f.first()?;
    let m = |v: usize| v & 0x3FFF;
    let b8 = st.ver >= 8;
    match tok & 0x1F | 0x20 {
        // tRef, tArea
        0x24 if b8 && f.len() >= 5 => Some((None, range_name(u16_at(f, 3) & 0xFF, u16_at(f, 1), u16_at(f, 3) & 0xFF, u16_at(f, 1)))),
        0x24 if !b8 && f.len() >= 4 => Some((None, range_name(f[3] as usize, m(u16_at(f, 1)), f[3] as usize, m(u16_at(f, 1))))),
        0x25 if b8 && f.len() >= 9 => Some((None, range_name(u16_at(f, 5) & 0xFF, u16_at(f, 1), u16_at(f, 7) & 0xFF, u16_at(f, 3)))),
        0x25 if !b8 && f.len() >= 7 => Some((None, range_name(f[5] as usize, m(u16_at(f, 1)), f[6] as usize, m(u16_at(f, 3))))),
        // tRef3d, tArea3d
        0x3A if b8 && f.len() >= 7 => Some((st.ext.get(u16_at(f, 1)).copied(), range_name(u16_at(f, 5) & 0xFF, u16_at(f, 3), u16_at(f, 5) & 0xFF, u16_at(f, 3)))),
        0x3B if b8 && f.len() >= 11 => Some((st.ext.get(u16_at(f, 1)).copied(), range_name(u16_at(f, 7) & 0xFF, u16_at(f, 3), u16_at(f, 9) & 0xFF, u16_at(f, 5)))),
        0x3A if !b8 && f.len() >= 18 => Some((Some(u16_at(f, 11)), range_name(f[17] as usize, m(u16_at(f, 15)), f[17] as usize, m(u16_at(f, 15))))),
        0x3B if !b8 && f.len() >= 21 => Some((Some(u16_at(f, 11)), range_name(f[19] as usize, m(u16_at(f, 15)), f[20] as usize, m(u16_at(f, 17))))),
        _ => None,
    }
}

fn put(book: &mut Book, sheet: usize, d: &[u8], s: String) {
    book.put(sheet, u16_at(d, 2), u16_at(d, 0), s);
}

/// Read one substream (from its BOF to its EOF) starting at record `i`.
/// Workbook globals go into `st`, cells into sheet `sheet` of `book`.
fn substream(recs: &[Rec], mut i: usize, st: &mut St, book: &mut Book, sheet: usize) -> Result<(), String> {
    let mut depth = 0;
    // the formula cell that waits for its STRING record
    let mut pending: Option<(usize, usize)> = None;
    // offset of the cell value behind row, column and attributes
    let vo = if st.ver == 2 { 7 } else { 6 };
    while i < recs.len() {
        let Rec { id, d, .. } = recs[i];
        i += 1;
        match id {
            0x0009 | 0x0209 | 0x0409 | 0x0809 => {
                depth += 1;
                continue;
            }
            0x000A => {
                depth -= 1;
                if depth <= 0 {
                    break;
                }
                continue;
            }
            _ => {}
        }
        if depth > 1 {
            continue; // an embedded chart
        }
        match id {
            0x002F => return Err("the workbook is protected with a password".into()),
            0x0042 if st.ver < 8 => {
                st.enc = match u16_at(d, 0) {
                    0x8000 => Enc::MacRoman,
                    0x8001 => Enc::Cp1252,
                    cp => crate::fmt_text::enc_for_codepage(cp as u32).unwrap_or(Enc::Cp1252),
                }
            }
            0x0022 => st.date1904 = u16_at(d, 0) == 1,
            0x001E => {
                st.formats.insert(st.n_formats, st.bytes(d.get(1..(1 + d.first().copied().unwrap_or(0) as usize).min(d.len())).unwrap_or(&[])));
                st.n_formats += 1;
            }
            0x041E if st.ver == 4 => {
                st.formats.insert(st.n_formats, st.string(d, 2, 1));
                st.n_formats += 1;
            }
            0x041E => {
                let s = if st.ver >= 8 { st.string(d, 2, 2) } else { st.string(d, 2, 1) };
                st.formats.insert(u16_at(d, 0), s);
            }
            0x0043 => st.xf.push((d.get(2).copied().unwrap_or(0) & 0x3F) as usize),
            0x0243 | 0x0443 => st.xf.push(d.get(1).copied().unwrap_or(0) as usize),
            0x00E0 => st.xf.push(u16_at(d, 2)),
            0x0085 if d.len() >= 7 => {
                let name = if st.ver >= 8 { uni(d, 8, d[6] as usize, d.get(7).copied().unwrap_or(0) & 1 != 0) } else { st.string(d, 6, 1) };
                st.bound.push((u32_at(d, 0) as usize, d[5], name));
            }
            0x00FC => {
                let mut chunks = vec![d];
                while i < recs.len() && recs[i].id == 0x003C {
                    chunks.push(recs[i].d);
                    i += 1;
                }
                st.sst = read_sst(&chunks);
            }
            0x0017 if st.ver >= 8 => {
                st.ext = (0..u16_at(d, 0)).map(|k| u16_at(d, 2 + 6 * k + 2)).collect();
            }
            0x0018 | 0x0218 => {
                // (flags, name length, formula length, start of the name)
                let (flags, cch, cce, at) = match st.ver {
                    2 => (d.first().copied().unwrap_or(0) as usize, d.get(3).copied().unwrap_or(0) as usize, d.get(4).copied().unwrap_or(0) as usize, 5),
                    3 | 4 => (u16_at(d, 0), d.get(3).copied().unwrap_or(0) as usize, u16_at(d, 4), 6),
                    _ => (u16_at(d, 0), d.get(3).copied().unwrap_or(0) as usize, u16_at(d, 4), 14),
                };
                let builtin = if st.ver == 2 { false } else { flags & 0x20 != 0 };
                let (name, fo) = if st.ver >= 8 {
                    let wide = d.get(at).copied().unwrap_or(0) & 1 != 0;
                    (uni(d, at + 1, cch, wide), at + 1 + cch * if wide { 2 } else { 1 })
                } else {
                    (st.bytes(d.get(at..(at + cch).min(d.len())).unwrap_or(&[])), at + cch)
                };
                if let (false, Some(f)) = (builtin, d.get(fo..(fo + cce).min(d.len()))) {
                    if let Some((sh, r)) = name_area(st, f) {
                        st.names.push((name, sh, r));
                    }
                }
            }
            // ---- cells
            0x0002 if d.len() >= 9 => put(book, sheet, d, st.num(u16_at(d, 7) as f64, d)),
            0x0003 | 0x0203 if d.len() >= vo + 8 => put(book, sheet, d, st.num(f64_at(d, vo), d)),
            0x027E if d.len() >= 10 => put(book, sheet, d, st.num(rk(u32_at(d, 6)), d)),
            0x00BD if d.len() >= 6 => {
                let (row, c0) = (u16_at(d, 0), u16_at(d, 2));
                for k in 0..(d.len() - 6) / 6 {
                    let o = 4 + 6 * k;
                    let kind = st.xf.get(u16_at(d, o)).map(|&f| st.kind_of_format(f)).unwrap_or(NumKind::Plain);
                    book.put(sheet, c0 + k, row, num_text(rk(u32_at(d, o + 2)), kind, st.date1904));
                }
            }
            0x0004 => put(book, sheet, d, st.string(d, 7, 1)),
            0x0204 | 0x00D6 => put(book, sheet, d, st.string(d, 6, 2)),
            0x00FD if d.len() >= 10 => put(book, sheet, d, st.sst.get(u32_at(d, 6) as usize).cloned().unwrap_or_default()),
            0x0005 | 0x0205 if d.len() >= vo + 2 => {
                let s = if d[vo + 1] != 0 { error_text(d[vo]).to_string() } else if d[vo] != 0 { "TRUE".into() } else { "FALSE".into() };
                put(book, sheet, d, s);
            }
            0x0006 | 0x0206 | 0x0406 if d.len() >= vo + 8 => {
                let r = &d[vo..vo + 8];
                let s = if r[6] == 0xFF && r[7] == 0xFF {
                    match r[0] {
                        0 => {
                            pending = Some((u16_at(d, 2), u16_at(d, 0)));
                            String::new()
                        }
                        1 => if r[2] != 0 { "TRUE".into() } else { "FALSE".into() },
                        2 => error_text(r[2]).to_string(),
                        _ => String::new(),
                    }
                } else {
                    st.num(f64_at(d, vo), d)
                };
                put(book, sheet, d, s);
            }
            0x0007 | 0x0207 => {
                if let Some((c, r)) = pending.take() {
                    let s = if id == 0x0007 { st.string(d, 0, 1) } else { st.string(d, 0, 2) };
                    book.put(sheet, c, r, s);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// A BIFF record stream: a worksheet of Excel 2 to 4, or the workbook
/// stream of Excel 5 and later.
pub fn read(b: &[u8]) -> Result<Book, String> {
    let recs = records(b);
    let bof = recs.first().ok_or("not an Excel file")?;
    let ver = match bof.id {
        0x0009 => 2,
        0x0209 => 3,
        0x0409 => 4,
        0x0809 if u16_at(bof.d, 0) >= 0x0600 => 8,
        0x0809 => 5,
        _ => return Err("not an Excel file".into()),
    };
    let mut st = St { ver, enc: Enc::Cp1252, date1904: false, formats: HashMap::new(), n_formats: 0, xf: vec![], sst: vec![], bound: vec![], ext: vec![], names: vec![] };
    let mut book = Book::default();
    if ver >= 5 && u16_at(bof.d, 2) == 0x0005 {
        // workbook globals, then one substream for every sheet
        let mut none = Book::default();
        substream(&recs, 0, &mut st, &mut none, 0)?;
        let bound = st.bound.clone();
        let mut index = vec![None; bound.len()];
        for (k, (off, kind, name)) in bound.iter().enumerate() {
            if *kind != 0 {
                continue; // a chart or macro sheet
            }
            let n = book.sheets.len();
            book.sheet(n).name = name.clone();
            index[k] = Some(n);
            if let Ok(i) = recs.binary_search_by_key(off, |r| r.off) {
                substream(&recs, i, &mut st, &mut book, n)?;
            }
        }
        for (name, sh, r) in &st.names {
            match sh.map(|s| index.get(s).copied().flatten()) {
                Some(Some(n)) => book.names.push((name.clone(), format!("{}!{r}", book.sheets[n].name))),
                Some(None) => {}
                None => book.names.push((name.clone(), r.clone())),
            }
        }
    } else {
        book.sheet(0).name = "Sheet1".into();
        substream(&recs, 0, &mut st, &mut book, 0)?;
        book.names = st.names.iter().map(|(n, _, r)| (n.clone(), r.clone())).collect();
    }
    Ok(book)
}

/// An OLE2 compound file with a `Workbook` (Excel 97) or `Book` (Excel 5
/// and 95) stream.
pub fn read_ole(b: &[u8]) -> Result<Book, String> {
    let cfb = crate::msdoc::Cfb::parse(b)?;
    let s = cfb.stream("Workbook").or_else(|| cfb.stream("Book")).ok_or("not an Excel workbook")?;
    read(&s)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn rec(id: u16, d: &[u8]) -> Vec<u8> {
        let mut v = id.to_le_bytes().to_vec();
        v.extend_from_slice(&(d.len() as u16).to_le_bytes());
        v.extend_from_slice(d);
        v
    }
    fn cat(parts: &[&[u8]]) -> Vec<u8> {
        parts.concat()
    }
    fn w(v: u16) -> [u8; 2] {
        v.to_le_bytes()
    }

    #[test]
    fn rk_numbers_and_formats() {
        assert_eq!(rk(0x0000_0006), 1.0); // integer 1
        assert_eq!(rk((12345 << 2) | 3), 123.45);
        assert_eq!(rk(0x3FF0_0000), 1.0);
        assert_eq!(rk(0x4059_0001), 1.0); // 100 / 100
        assert_eq!(rk(((-5i32) << 2) as u32 | 2), -5.0);
        for (code, k) in [
            ("General", NumKind::Plain),
            ("0.00", NumKind::Plain),
            ("#,##0.00 \"DM\"", NumKind::Plain),
            ("#,##0 DM", NumKind::Plain),
            ("_-* #,##0.00\\ [$kr-41D]_-", NumKind::Plain),
            ("DD.MM.YYYY", NumKind::Date),
            ("TT.MM.JJJJ", NumKind::Date),
            ("m/d/yy", NumKind::Date),
            ("mmm-yy", NumKind::Date),
            ("h:mm AM/PM", NumKind::Time),
            ("mm:ss.0", NumKind::Time),
            ("[h]:mm:ss", NumKind::Time),
            ("m/d/yy h:mm", NumKind::DateTime),
            ("0.00E+00", NumKind::Plain),
            ("@", NumKind::Plain),
        ] {
            assert_eq!(format_kind(code), k, "{code}");
        }
    }

    /// An Excel 2 worksheet built by hand.
    pub fn sample_biff2() -> Vec<u8> {
        let cell = |row: u16, col: u16, fmt: u8, v: &[u8]| cat(&[&w(row), &w(col), &[0, fmt, 0], v]);
        let mut f = rec(0x0009, &[2, 0, 0x10, 0]);
        f.extend(rec(0x0042, &w(437)));
        f.extend(rec(0x001E, b"\x07General"));
        f.extend(rec(0x001E, b"\x0ATT.MM.JJJJ"));
        f.extend(rec(0x0004, &cell(0, 0, 0, b"\x05\x8Epfel")));
        f.extend(rec(0x0002, &cell(0, 1, 0, &w(12))));
        f.extend(rec(0x0003, &cell(0, 2, 0, &1.25f64.to_le_bytes())));
        f.extend(rec(0x0003, &cell(0, 3, 1, &34408f64.to_le_bytes())));
        f.extend(rec(0x0005, &cell(1, 0, 0, &[1, 0])));
        f.extend(rec(0x0005, &cell(1, 1, 0, &[7, 1])));
        f.extend(rec(0x0006, &cell(1, 2, 0, &cat(&[&15f64.to_le_bytes(), &[0, 0]]))));
        f.extend(rec(0x0006, &cell(1, 3, 0, &cat(&[&[0, 0, 0, 0, 0, 0, 0xFF, 0xFF], &[0, 0]]))));
        f.extend(rec(0x0007, b"\x04Text"));
        // name ZAHLEN = B1:C2
        f.extend(rec(0x0018, &cat(&[&[0, 0, 0, 6, 7], b"ZAHLEN", &[0x25], &w(0), &w(1), &[1, 2], &[7]])));
        f.extend(rec(0x000A, &[]));
        f
    }

    #[test]
    fn biff2_sheet() {
        let f = sample_biff2();
        assert!(crate::sheetbook::probe(&f));
        let b = read(&f).unwrap();
        let all = b.range("").unwrap();
        assert_eq!(all[0], ["Äpfel", "12", "1.25", "15.03.1994"]);
        assert_eq!(all[1], ["TRUE", "#DIV/0!", "15", "Text"]);
        assert_eq!(b.range("zahlen").unwrap(), vec![vec!["12".to_string(), "1.25".into()], vec!["#DIV/0!".into(), "15".into()]]);
        assert_eq!(b.range("Sheet1!A1").unwrap(), vec![vec!["Äpfel".to_string()]]);
    }

    /// Excel 3 and 4 worksheets: XF records point to the formats.
    #[test]
    fn biff3_and_biff4_sheets() {
        for ver in [3u8, 4] {
            let cell = |row: u16, col: u16, xf: u16, v: &[u8]| cat(&[&w(row), &w(col), &w(xf), v]);
            let mut f = rec(if ver == 3 { 0x0209 } else { 0x0409 }, &[0, 0, 0x10, 0, 0, 0]);
            if ver == 3 {
                f.extend(rec(0x001E, b"\x07General"));
                f.extend(rec(0x001E, b"\x06m/d/yy"));
                f.extend(rec(0x0243, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
                f.extend(rec(0x0243, &[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
            } else {
                f.extend(rec(0x041E, b"\0\0\x07General"));
                f.extend(rec(0x041E, b"\0\0\x05h:mm "));
                f.extend(rec(0x0443, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
                f.extend(rec(0x0443, &[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
            }
            f.extend(rec(0x0204, &cell(0, 0, 0, &cat(&[&w(6), b"Stra\xDFe"]))));
            f.extend(rec(0x0203, &cell(0, 1, 1, &34408.75f64.to_le_bytes())));
            f.extend(rec(0x027E, &cell(0, 2, 0, &((12345u32 << 2) | 3).to_le_bytes())));
            let fid = if ver == 3 { 0x0206 } else { 0x0406 };
            f.extend(rec(fid, &cell(1, 0, 0, &cat(&[&[0, 0, 0, 0, 0, 0, 0xFF, 0xFF], &[0; 6]]))));
            f.extend(rec(0x0207, &cat(&[&w(2), b"ja"])));
            f.extend(rec(fid, &cell(1, 1, 0, &cat(&[&[1, 0, 1, 0, 0, 0, 0xFF, 0xFF], &[0; 6]]))));
            f.extend(rec(0x0205, &cell(1, 2, 0, &[0x2A, 1])));
            f.extend(rec(0x0218, &cat(&[&w(0), &[0, 5], &w(4), b"Punkt", &[0x44], &w(0x8001), &[2]])));
            f.extend(rec(0x000A, &[]));
            let b = read(&f).unwrap();
            let all = b.range("").unwrap();
            assert_eq!(all[0], ["Straße", if ver == 3 { "15.03.1994" } else { "18:00" }, "123.45"], "BIFF{ver}");
            assert_eq!(all[1], ["ja", "TRUE", "#N/A"]);
            assert_eq!(b.range("Punkt").unwrap(), vec![vec!["#N/A".to_string()]]);
        }
    }

    /// An Excel 5 workbook stream with two sheets and a name on the second.
    #[test]
    fn biff5_workbook() {
        let cell = |row: u16, col: u16, xf: u16, v: &[u8]| cat(&[&w(row), &w(col), &w(xf), v]);
        let bof = |dt: u16| rec(0x0809, &cat(&[&w(0x0500), &w(dt), &[0; 4]]));
        let sheet1 = cat(&[
            &bof(0x10),
            &rec(0x0204, &cell(0, 0, 0, &cat(&[&w(5), b"\xC4pfel"]))),
            &rec(0x00BD, &cat(&[&w(0), &w(1), &w(0), &(7u32 << 2 | 2).to_le_bytes(), &w(1), &(34408u32 << 2 | 2).to_le_bytes(), &w(2)])),
            &rec(0x0006, &cell(1, 0, 0, &cat(&[&2.5f64.to_le_bytes(), &[0; 8]]))),
            &rec(0x000A, &[]),
        ]);
        let sheet2 = cat(&[&bof(0x10), &rec(0x00D6, &cell(2, 1, 0, &cat(&[&w(4), b"zwei", &[0]]))), &rec(0x000A, &[])]);
        // NAME with tArea3d: sheet 1, B3:B3
        let mut fm = vec![0x3B, 0xFF, 0xFF];
        fm.extend_from_slice(&[0; 8]);
        fm.extend_from_slice(&cat(&[&w(1), &w(1), &w(2), &w(2), &[1, 1]]));
        let name = cat(&[&w(0), &[0, 4], &w(fm.len() as u16), &w(0), &w(0), &[0; 4], b"Wort", &fm]);
        let globals_len = |n1: usize| {
            let g = cat(&[
                &bof(5),
                &rec(0x0042, &w(1252)),
                &rec(0x041E, &cat(&[&w(164), b"\x0ADD.MM.YYYY"])),
                &rec(0x00E0, &cat(&[&w(0), &w(0), &[0; 12]])),
                &rec(0x00E0, &cat(&[&w(0), &w(164), &[0; 12]])),
                &rec(0x0085, &cat(&[&(n1 as u32).to_le_bytes(), &[0, 0, 4], b"Eins"])),
                &rec(0x0085, &cat(&[&((n1 + sheet1.len()) as u32).to_le_bytes(), &[0, 0, 4], b"Zwei"])),
                &rec(0x0018, &name),
                &rec(0x000A, &[]),
            ]);
            g
        };
        let n = globals_len(0).len();
        let f = cat(&[&globals_len(n), &sheet1, &sheet2]);
        assert!(crate::sheetbook::probe(&f));
        let b = read(&f).unwrap();
        assert_eq!(b.sheets.len(), 2);
        assert_eq!(b.range("").unwrap(), vec![vec!["Äpfel".to_string(), "7".into(), "15.03.1994".into()], vec!["2.5".into(), String::new(), String::new()]]);
        assert_eq!(b.range("Zwei!B3").unwrap(), vec![vec!["zwei".to_string()]]);
        assert_eq!(b.range("wort").unwrap(), vec![vec!["zwei".to_string()]]);
        // in an OLE2 file
        let ole = crate::agile::cfb_write(vec![crate::agile::Node::Stream("Book".into(), f)]);
        assert!(crate::sheetbook::probe(&ole));
        let b = crate::sheetbook::read(&ole).unwrap().unwrap();
        assert_eq!(b.range("Wort").unwrap(), vec![vec!["zwei".to_string()]]);
    }

    /// The shared string table of Excel 97 with a string that is split
    /// between the SST record and a CONTINUE record, changing from 8-bit
    /// to 16-bit characters at the break.
    #[test]
    fn sst_with_continue() {
        let a = cat(&[&8u32.to_le_bytes(), &4u32.to_le_bytes(), &w(2), &[0], b"ab", &w(3), &[1], &w(0xC4), &w(0x20AC), &w(b'x' as u16), &w(6), &[0], b"lan"]);
        // rich string (2 runs) and one with phonetic data (3 bytes)
        let c = cat(&[&[1], &w(b'g' as u16), &w(0x3A9), &w(b'!' as u16), &w(2), &[8], &w(2), b"RT", &[0; 8], &w(1), &[4], &3u32.to_le_bytes(), b"P", &[9, 9, 9]]);
        let s = read_sst(&[&a, &c]);
        assert_eq!(s, ["ab", "Ä€x", "langΩ!", "RT"]);
        let a2 = cat(&[&a[..4], &5u32.to_le_bytes(), &a[8..]]);
        let s = read_sst(&[&a2, &c]);
        assert_eq!(s, ["ab", "Ä€x", "langΩ!", "RT", "P"]);
    }

    /// Excel 97 records by hand: a LABEL and a formula with a text result,
    /// both as Unicode strings (8-bit and 16-bit form), and a 1904 date.
    #[test]
    fn biff8_strings_and_1904() {
        let cell = |row: u16, col: u16, xf: u16, v: &[u8]| cat(&[&w(row), &w(col), &w(xf), v]);
        let f = cat(&[
            &rec(0x0809, &cat(&[&w(0x0600), &w(0x10), &[0; 12]])),
            &rec(0x0022, &w(1)),
            &rec(0x00E0, &cat(&[&w(0), &w(0), &[0; 16]])),
            &rec(0x00E0, &cat(&[&w(0), &w(14), &[0; 16]])),
            &rec(0x0204, &cell(0, 0, 0, &cat(&[&w(2), &[1], &w(0x3A9), &w(b'k' as u16)]))),
            &rec(0x0006, &cell(0, 1, 0, &cat(&[&[0, 0, 0, 0, 0, 0, 0xFF, 0xFF], &[0; 8]]))),
            &rec(0x04BC, &[0; 8]), // a shared formula between FORMULA and STRING
            &rec(0x0207, &cat(&[&w(3), &[0], b"abc"])),
            &rec(0x0203, &cell(0, 2, 1, &32946f64.to_le_bytes())),
            &rec(0x000A, &[]),
        ]);
        let b = read(&f).unwrap();
        assert_eq!(b.range("").unwrap(), vec![vec!["Ωk".to_string(), "abc".into(), "15.03.1994".into()]]);
    }

    /// A workbook written by LibreOffice as Excel 97, if the scratch
    /// folder with it is there: two sheets, dates, formulas, names.
    #[test]
    fn file_of_libreoffice() {
        let Ok(b) = std::fs::read("test-out/fmt6/out_xls_MS_Excel_97/src.xls") else { return };
        let book = crate::sheetbook::read(&b).unwrap().unwrap();
        assert_eq!(book.sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Umsatz", "Zwei"]);
        let all = book.range("").unwrap();
        assert_eq!(all[0], ["Artikel", "Menge", "Preis", "Summe", "Datum"]);
        assert_eq!(all[1], ["Äpfel", "12", "1.25", "15", "15.03.1994"]);
        assert_eq!(all[2], ["Birnen", "7", "0.333", "2.331", "31.12.2001"]);
        // (LibreOffice stores no result for the text formula in E4)
        assert_eq!(all[3][..4], ["Total", "19", "-40000", "17.331"]);
        assert_eq!(book.range("Zwei").unwrap(), vec![vec!["x".to_string(), "y".into()], vec!["1".into(), "100000.5".into()], vec!["1".into(), "zwei Wörter".into()]]);
        assert_eq!(book.range("Zahlen").unwrap(), vec![vec!["12".to_string(), "1.25".into()], vec!["7".into(), "0.333".into()]]);
        assert_eq!(book.range("punkt").unwrap(), vec![vec!["100000.5".to_string()]]);
        assert_eq!(book.range("Zwei!B3").unwrap(), vec![vec!["zwei Wörter".to_string()]]);
        // the same through the door of Ctrl-F5, 5
        let rows = crate::sheet::read_range(std::path::Path::new("test-out/fmt6/out_xls_MS_Excel_97/src.xls"), "Umsatz!A2:B3").unwrap();
        assert_eq!(rows, vec![vec!["Äpfel".to_string(), "12".into()], vec!["Birnen".into(), "7".into()]]);
    }
}
