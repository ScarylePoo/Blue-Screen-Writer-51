//! Spreadsheet files other than .xlsx and CSV, for Ctrl-F5, 5 Spreadsheet
//! and for merge data files: a small workbook model (sheets of cell texts
//! and defined names), recognition by content, range resolution, and the
//! two text formats DIF and SYLK.  The binary readers are in
//! `sheet_lotus.rs` (Lotus 1-2-3, Quattro Pro) and `sheet_biff.rs` (Excel
//! .xls).

use crate::fmt_text::Enc;

#[derive(Default, Debug)]
pub struct Sheet {
    pub name: String,
    pub cells: Vec<Vec<String>>,
}

#[derive(Default, Debug)]
pub struct Book {
    pub sheets: Vec<Sheet>,
    /// Defined names: name → `Sheet!A1:B2` (or `A1:B2` for the first sheet).
    pub names: Vec<(String, String)>,
}

/// Largest cell position taken from a file (damaged files must not
/// allocate without limit).
pub const MAX_ROWS: usize = 1 << 20;
pub const MAX_COLS: usize = 1 << 14;

impl Book {
    /// The sheet with this index, created (as `A`, `B`, …) if missing.
    pub fn sheet(&mut self, k: usize) -> &mut Sheet {
        let k = k.min(255);
        while self.sheets.len() <= k {
            let n = self.sheets.len();
            self.sheets.push(Sheet { name: col_name(n), cells: vec![] });
        }
        &mut self.sheets[k]
    }

    pub fn put(&mut self, sheet: usize, col: usize, row: usize, s: String) {
        if row >= MAX_ROWS || col >= MAX_COLS {
            return;
        }
        let g = &mut self.sheet(sheet).cells;
        if g.len() <= row {
            g.resize(row + 1, vec![]);
        }
        if g[row].len() <= col {
            g[row].resize(col + 1, String::new());
        }
        g[row][col] = s;
    }

    /// `range`: empty (first sheet), a sheet name, `A1:C5`, `Sheet!A1:C5`,
    /// the Lotus form `B:A1..B:C5`, or a defined name.
    pub fn range(&self, range: &str) -> Result<Vec<Vec<String>>, String> {
        let mut range = range.trim().to_string();
        if let Some((_, v)) = self.names.iter().find(|(n, _)| n.eq_ignore_ascii_case(&range)) {
            range = v.clone();
        }
        let find = |n: &str| self.sheets.iter().find(|s| s.name.eq_ignore_ascii_case(n.trim().trim_matches('\'')));
        let (sheet, cells) = if let Some((s, c)) = range.rsplit_once('!') {
            (Some(find(s).ok_or_else(|| format!("no sheet {s}"))?), c.to_string())
        } else if let Some(s) = find(&range) {
            (Some(s), String::new())
        } else if let Some((s, c)) = lotus_3d(&range) {
            (Some(find(&s).ok_or_else(|| format!("no sheet {s}"))?), c)
        } else {
            (None, range.clone())
        };
        let sheet = match sheet {
            Some(s) => s,
            None => self.sheets.first().ok_or("no sheets")?,
        };
        let rng = if cells.trim().is_empty() { None } else { Some(crate::sheet::parse_range(&cells).ok_or_else(|| format!("invalid range {cells}"))?) };
        Ok(crate::sheet::apply_range(sheet.cells.clone(), rng))
    }
}

/// `B:A1..B:C5` or `B:A1` → ("B", "A1..C5").
fn lotus_3d(s: &str) -> Option<(String, String)> {
    let (a, b) = s.split_once("..").unwrap_or((s, ""));
    let (sheet, a) = a.split_once(':')?;
    if sheet.is_empty() || !sheet.chars().all(|c| c.is_ascii_alphabetic()) || !a.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let b = b.split_once(':').map(|x| x.1).unwrap_or(b);
    Some((sheet.to_string(), if b.is_empty() { a.to_string() } else { format!("{a}..{b}") }))
}

/// 0 → "A", 26 → "AA".
pub fn col_name(mut n: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        if n < 26 {
            return s;
        }
        n = n / 26 - 1;
    }
}

/// `A1` / `A1:B2` from zero-based positions.
pub fn range_name(c0: usize, r0: usize, c1: usize, r1: usize) -> String {
    if (c0, r0) == (c1, r1) { format!("{}{}", col_name(c0), r0 + 1) } else { format!("{}{}:{}{}", col_name(c0), r0 + 1, col_name(c1), r1 + 1) }
}

/// What a serial number stands for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum NumKind {
    Plain,
    Date,
    Time,
    DateTime,
}

/// A cell number as text; `date1904` is the Macintosh date system.
pub fn num_text(v: f64, kind: NumKind, date1904: bool) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let time = |v: f64| {
        let secs = ((v - v.floor()) * 86400.0).round() as i64 % 86400;
        if secs % 60 == 0 { format!("{:02}:{:02}", secs / 3600, secs / 60 % 60) } else { format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60) }
    };
    let day = if date1904 { v + 1462.0 } else { v };
    match kind {
        NumKind::Plain => crate::sheet::fmt_number(v),
        NumKind::Date => crate::sheet::excel_date(day),
        NumKind::Time => time(v),
        NumKind::DateTime if v.fract() == 0.0 => crate::sheet::excel_date(day),
        NumKind::DateTime => format!("{} {}", crate::sheet::excel_date(day), time(v)),
    }
}

/// Is this a spreadsheet file one of the readers here takes?
pub fn probe(b: &[u8]) -> bool {
    kind(b).is_some()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Lotus,
    Biff,
    Ole,
    Dif,
    Sylk,
}

/// The formats that begin with a BOF record.
fn kind_of_start(b: &[u8]) -> Option<Kind> {
    if b.len() < 8 {
        return None;
    }
    let (t, len) = (u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]));
    // Lotus and Quattro Pro: BOF with a version word 04xx, 10xx or 51xx
    if t == 0 && (len == 2 || len == 26) && matches!(b[5], 0x04 | 0x10 | 0x51) {
        return Some(Kind::Lotus);
    }
    if matches!(t, 0x0009 | 0x0209 | 0x0409 | 0x0809) && (4..=16).contains(&len) {
        return Some(Kind::Biff);
    }
    None
}

fn kind(b: &[u8]) -> Option<Kind> {
    if let Some(k) = kind_of_start(b) {
        return Some(k);
    }
    if b.len() < 8 {
        return None;
    }
    if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        // an Excel workbook, not a Word document
        let c = crate::msdoc::Cfb::parse(b).ok()?;
        return (c.stream("Workbook").is_some() || c.stream("Book").is_some()).then_some(Kind::Ole);
    }
    if b.starts_with(b"TABLE\r\n0,") || b.starts_with(b"TABLE\n0,") {
        return Some(Kind::Dif);
    }
    // not a CSV file whose first column is called ID
    if b.starts_with(b"ID;P") && b[..b.len().min(4096)].split(|&c| c == b'\n').skip(1).any(|l| l.starts_with(b"C;") || l.starts_with(b"F;") || l.starts_with(b"B;")) {
        return Some(Kind::Sylk);
    }
    None
}

/// A binary worksheet outside a compound file (Lotus, Quattro Pro, Excel
/// 2 to 4): cheap enough to ask of every file that is opened.
pub fn probe_records(b: &[u8]) -> bool {
    matches!(kind_of_start(b), Some(Kind::Lotus | Kind::Biff))
}

/// A DIF or SYLK file: text, known by its first line (and, for SYLK, a
/// cell record after it).
pub fn probe_text(b: &[u8]) -> bool {
    matches!(kind(b), Some(Kind::Dif | Kind::Sylk))
}

/// A spreadsheet file opened as a document: every sheet that holds
/// something becomes a table (tabbed text above 32 columns), with the
/// name of the sheet above it when there are several.
pub fn document(b: &[u8]) -> Result<crate::doc::Document, String> {
    use crate::doc::{Code, Document, El};
    let book = read(b).ok_or("not a spreadsheet file")??;
    let mut d = Document::new();
    let width = d.init.page_width - d.init.left - d.init.right;
    let sheets: Vec<(&str, Vec<Vec<String>>)> = book.sheets.iter().map(|s| (s.name.as_str(), crate::sheet::apply_range(s.cells.clone(), None))).filter(|s| !s.1.is_empty() && !s.1[0].is_empty()).collect();
    if sheets.is_empty() {
        return Err("the spreadsheet is empty".into());
    }
    for (name, rows) in &sheets {
        if sheets.len() > 1 {
            d.els.extend(name.chars().map(El::Ch));
            d.els.push(El::Code(Code::HRt));
        }
        d.els.extend(crate::sheet::rows_to_els(rows, rows[0].len() <= 32, width));
        if sheets.len() > 1 {
            d.els.push(El::Code(Code::HRt));
        }
    }
    Ok(d)
}

/// Read a whole workbook.  `None`: not one of these formats (the caller
/// then takes the file as CSV text).
pub fn read(b: &[u8]) -> Option<Result<Book, String>> {
    Some(match kind(b)? {
        Kind::Lotus => crate::sheet_lotus::read(b),
        Kind::Biff => crate::sheet_biff::read(b),
        Kind::Ole => crate::sheet_biff::read_ole(b),
        Kind::Dif => Ok(read_dif(b)),
        Kind::Sylk => Ok(read_sylk(b)),
    })
}

// ================================================================ DIF

fn text_of(b: &[u8]) -> String {
    match crate::fmt_text::detect(b).0 {
        Enc::Utf8 | Enc::Utf16Le | Enc::Utf16Be => crate::fmt_text::decode_auto(b),
        e => crate::fmt_text::decode(b, e),
    }
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    match s.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        Some(t) => t.replace("\"\"", "\""),
        None => s.to_string(),
    }
}

/// Data Interchange Format: a header of `TOPIC / n,n / "text"` items up
/// to `DATA`, then pairs of lines: `0,number / V`, `1,0 / "text"`,
/// `-1,0 / BOT` (new row) and `-1,0 / EOD`.
fn read_dif(b: &[u8]) -> Book {
    let text = text_of(b);
    let mut lines = text.lines();
    let mut book = Book::default();
    let mut title = String::new();
    // header
    while let Some(topic) = lines.next() {
        let _nums = lines.next();
        let s = lines.next().unwrap_or("");
        match topic.trim() {
            "TABLE" => title = unquote(s),
            "DATA" => break,
            _ => {}
        }
    }
    book.sheet(0).name = if title.is_empty() { "A".into() } else { title };
    let (mut row, mut col) = (0usize, 0usize);
    let mut started = false;
    while let Some(a) = lines.next() {
        let s = lines.next().unwrap_or("");
        let (t, v) = a.trim().split_once(',').unwrap_or((a.trim(), ""));
        match t.trim() {
            "-1" => {
                if s.trim() == "EOD" {
                    break;
                }
                if started {
                    row += 1;
                }
                started = true;
                col = 0;
            }
            "0" => {
                let cell = match s.trim() {
                    "V" => v.trim().parse::<f64>().map(crate::sheet::fmt_number).unwrap_or_else(|_| v.trim().to_string()),
                    "TRUE" | "FALSE" => s.trim().to_string(),
                    _ => String::new(), // NA, ERROR, NULL
                };
                book.put(0, col, row, cell);
                col += 1;
            }
            "1" => {
                book.put(0, col, row, unquote(s));
                col += 1;
            }
            _ => {}
        }
    }
    book
}

// ================================================================ SYLK

/// Symbolic Link: `C;X2;Y3;K"text"` lines; X and Y stay from the line
/// before when left out.
fn read_sylk(b: &[u8]) -> Book {
    let text = text_of(b);
    let mut book = Book::default();
    book.sheet(0);
    let (mut x, mut y) = (1usize, 1usize);
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("C;").or_else(|| line.strip_prefix("F;")) else { continue };
        let is_cell = line.starts_with("C;");
        // fields are separated by `;`; `;;` is a literal semicolon
        let mut fields: Vec<String> = vec![String::new()];
        let mut it = rest.chars().peekable();
        while let Some(c) = it.next() {
            if c == ';' {
                if it.peek() == Some(&';') {
                    it.next();
                    fields.last_mut().unwrap().push(';');
                } else {
                    fields.push(String::new());
                }
            } else {
                fields.last_mut().unwrap().push(c);
            }
        }
        let mut val = None;
        for f in &fields {
            let Some(tag) = f.chars().next() else { continue };
            let arg = &f[tag.len_utf8()..];
            match tag {
                'X' => x = arg.trim().parse().unwrap_or(x),
                'Y' => y = arg.trim().parse().unwrap_or(y),
                'K' if is_cell && val.is_none() => val = Some(arg.to_string()),
                _ => {}
            }
        }
        if let Some(v) = val {
            let s = if v.trim().starts_with('"') { unquote(&v) } else { v.trim().parse::<f64>().map(crate::sheet::fmt_number).unwrap_or_else(|_| v.trim().to_string()) };
            book.put(0, x.max(1) - 1, y.max(1) - 1, s);
        }
    }
    book
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dif_and_sylk() {
        let dif = b"TABLE\r\n0,1\r\n\"Umsatz\"\r\nVECTORS\r\n0,2\r\n\"\"\r\nTUPLES\r\n0,2\r\n\"\"\r\nDATA\r\n0,0\r\n\"\"\r\n-1,0\r\nBOT\r\n1,0\r\n\"Artikel\"\r\n1,0\r\n\"Me\"\"nge\"\r\n-1,0\r\nBOT\r\n1,0\r\n\"\xC4pfel\"\r\n0,12.5\r\nV\r\n-1,0\r\nEOD\r\n";
        assert!(probe(dif));
        let b = read(dif).unwrap().unwrap();
        assert_eq!(b.sheets[0].name, "Umsatz");
        assert_eq!(b.range("").unwrap(), vec![vec!["Artikel".to_string(), "Me\"nge".into()], vec!["Äpfel".into(), "12.5".into()]]);
        assert_eq!(b.range("B2").unwrap(), vec![vec!["12.5".to_string()]]);
        assert_eq!(b.range("Umsatz!A2").unwrap(), vec![vec!["Äpfel".to_string()]]);

        let slk = b"ID;PCALCOOO32\r\nC;X1;Y1;K\"Artikel\"\r\nC;X2;K\"a;;b\"\r\nC;X1;Y2;K12;EB2*C2\r\nC;X2;Y2;K-0.5\r\nE\r\n";
        let b = read(slk).unwrap().unwrap();
        assert_eq!(b.range("").unwrap(), vec![vec!["Artikel".to_string(), "a;b".into()], vec!["12".into(), "-0.5".into()]]);
        // both open as a table with Retrieve, like the other spreadsheet formats
        for f in [&dif[..], &slk[..]] {
            assert!(crate::fileio::sniff(f) == crate::fileio::Kind::Sheet);
            let d = document(f).unwrap();
            assert!(d.els.iter().any(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::TblDef { .. }))));
        }
        // a CSV file whose first column is ID, and text that starts with TABLE, stay text
        assert!(crate::fileio::sniff(b"ID;Preis\r\n1;2\r\n") == crate::fileio::Kind::Text);
        assert!(crate::fileio::sniff(b"TABLE\r\nof contents\r\n") == crate::fileio::Kind::Text);
    }

    #[test]
    fn names_and_ranges() {
        let mut b = Book::default();
        b.put(0, 0, 0, "a".into());
        b.put(1, 2, 3, "x".into());
        b.names.push(("Punkt".into(), "B!C4".into()));
        assert_eq!(b.sheets[1].name, "B");
        assert_eq!(b.range("punkt").unwrap(), vec![vec!["x".to_string()]]);
        assert_eq!(b.range("B:C4..B:C4").unwrap(), vec![vec!["x".to_string()]]);
        assert_eq!(b.range("B:C4").unwrap(), vec![vec!["x".to_string()]]);
        assert_eq!(b.range("A1:A1").unwrap(), vec![vec!["a".to_string()]]);
        assert!(b.range("Nope!A1").is_err());
        assert_eq!(col_name(0), "A");
        assert_eq!(col_name(25), "Z");
        assert_eq!(col_name(26), "AA");
        assert_eq!(col_name(255), "IV");
        assert_eq!(range_name(1, 1, 2, 2), "B2:C3");
        assert_eq!(num_text(0.75, NumKind::Time, false), "18:00");
        assert_eq!(num_text(34408.0, NumKind::Date, false), "15.03.1994");
        assert_eq!(num_text(34408.5, NumKind::DateTime, false), "15.03.1994 12:00");
        assert_eq!(num_text(32946.0, NumKind::Date, true), "15.03.1994");
    }

    /// Cut-off and garbled files must be refused, not crash the program.
    #[test]
    fn damaged_files_do_not_panic() {
        let mut samples = vec![crate::sheet_lotus::tests::sample_wk1(0x0406, 0xC4), crate::sheet_biff::tests::sample_biff2()];
        samples.extend(std::fs::read("test-out/fmt6/out_xls_MS_Excel_97/src.xls").ok());
        let mut seed = 99u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize
        };
        for f in &samples {
            for n in (0..f.len()).step_by(1 + f.len() / 700) {
                let _ = read(&f[..n]).map(|b| b.map(|b| b.range("").map(|_| ()).unwrap_or(())));
                let _ = document(&f[..n]);
            }
            for _ in 0..700 {
                let mut g = f.clone();
                for _ in 0..1 + rnd() % 4 {
                    let k = rnd() % g.len();
                    g[k] = rnd() as u8;
                }
                if let Some(Ok(b)) = read(&g) {
                    let _ = b.range("");
                    let _ = b.range("zahlen");
                }
            }
        }
    }
}
