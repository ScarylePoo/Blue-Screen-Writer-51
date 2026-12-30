//! Loading and saving documents in every format we support.

use crate::doc::*;
use crate::docx;
use std::path::{Path, PathBuf};

pub const CP850_HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐└┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯´\u{ad}±‗¾¶§÷¸°¨·¹³²■\u{a0}";
pub const CP437_HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";
#[cfg(test)]
const CP1252_80: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";

#[cfg(test)]
pub fn decode_cp(bytes: &[u8], high: &str) -> String {
    let table: Vec<char> = high.chars().collect();
    bytes.iter().map(|&b| if b < 0x80 { b as char } else { table[(b - 0x80) as usize] }).collect()
}

#[cfg(test)]
pub fn decode_1252(bytes: &[u8]) -> String {
    let t: Vec<char> = CP1252_80.chars().collect();
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9F => t[(b - 0x80) as usize],
            _ => b as char, // Latin-1 = Unicode for A0..FF
        })
        .collect()
}

/// Decode a plain-text file: UTF-8/UTF-16 (with or without BOM) or the
/// most plausible 8-bit code page (Windows-1252/1251/1250, DOS 850/866,
/// KOI8-R, Mac Roman) — see `fmt_text`.
pub fn decode_text(bytes: &[u8]) -> String {
    crate::fmt_text::decode_auto(bytes)
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Kind {
    /// Any ZIP package (.docx/.docm/.dotx/.dotm …)
    Docx,
    Wp5,
    /// WordPerfect 6–12 / X3–X9 (`FF WPC`, major version 2)
    Wp6,
    /// WordPerfect for Macintosh 2.x/3.x (`FF WPC`, file type 0x2C)
    WpMac,
    /// WordPerfect 4.2 and earlier (no header)
    Wp42,
    /// OLE compound file: Word 97–2003 / 6 / 95, or Works (.wps)
    OleDoc,
    Rtf,
    Text,
    /// Our own code-stream text format (`#WPSTREAM 1`)
    Stream,
    /// Microsoft Write (.wri) and Word for DOS
    Write,
    /// Word for Windows 1.x / 2.0
    Word2,
    /// Word 2003 XML (`w:wordDocument`) or Word flat OPC XML
    WordXml,
    Abiword,
    /// gzip-compressed file (e.g. .zabw)
    Gzip,
    AmiPro,
    WordStar,
    Html,
    Markdown,
    Pdf,
    /// Lotus 1-2-3, Quattro Pro or Excel 2–4 worksheet (opens as a table)
    Sheet,
    /// XyWrite III (text with «commands»)
    XyWrite,
}

/// Content signature only.
pub fn sniff(bytes: &[u8]) -> Kind {
    if bytes.starts_with(b"PK\x03\x04") {
        Kind::Docx
    } else if bytes.starts_with(b"\xFFWPC") {
        let (ftype, major) = (bytes.get(9).copied().unwrap_or(0), bytes.get(10).copied().unwrap_or(0));
        if ftype == 0x2C {
            Kind::WpMac
        } else if major >= 2 {
            Kind::Wp6
        } else {
            Kind::Wp5
        }
    } else if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        Kind::OleDoc
    } else if bytes.starts_with(b"{\\rtf") {
        Kind::Rtf
    } else if bytes.starts_with(&[0x1F, 0x8B]) {
        Kind::Gzip
    } else if bytes.len() >= 6 && matches!(bytes[0], 0x31 | 0x32) && bytes[1..6] == [0xBE, 0, 0, 0, 0xAB] {
        Kind::Write
    } else if bytes.len() >= 4 && matches!(u16::from_le_bytes([bytes[0], bytes[1]]), 0xA59B | 0xA59C | 0xA5DB) {
        Kind::Word2
    } else if bytes.starts_with(b"#WPSTREAM 1") {
        Kind::Stream
    } else if crate::sheetbook::probe_records(bytes) || crate::sheetbook::probe_text(bytes) {
        Kind::Sheet
    } else if bytes[..bytes.len().min(1024)].windows(5).any(|w| w == b"%PDF-") {
        Kind::Pdf
    } else {
        sniff_markup(bytes)
    }
}

/// Text-based formats recognised by their first few KB.
fn sniff_markup(bytes: &[u8]) -> Kind {
    let head = &bytes[..bytes.len().min(4096)];
    // UTF-16 markup: drop the zero bytes for the purpose of sniffing
    let head: Vec<u8> = if head.iter().filter(|&&b| b == 0).count() * 4 > head.len() { head.iter().copied().filter(|&b| b != 0).collect() } else { head.to_vec() };
    let lower: String = String::from_utf8_lossy(&head).to_ascii_lowercase();
    let t = lower.trim_start_matches(['\u{feff}', '\u{fffd}', ' ', '\t', '\r', '\n']);
    if t.starts_with("[ver]") {
        return Kind::AmiPro;
    }
    if t.starts_with('<') {
        if lower.contains("<w:worddocument") || lower.contains("<pkg:package") {
            return Kind::WordXml;
        }
        if lower.contains("<abiword") || lower.contains("<!doctype abiword") {
            return Kind::Abiword;
        }
        if lower.contains("<html") || lower.contains("<!doctype html") || lower.contains("<body") {
            return Kind::Html;
        }
    }
    if crate::fmt_wordstar::probe(bytes) {
        return Kind::WordStar;
    }
    if crate::fmt_xywrite::probe(bytes) {
        return Kind::XyWrite;
    }
    Kind::Text
}

/// Content first, file name extension second.
pub fn detect(p: &Path, bytes: &[u8]) -> Kind {
    let k = sniff(bytes);
    if k != Kind::Text {
        return k;
    }
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "md" | "markdown" | "mkd" | "mdown" => return Kind::Markdown,
        "htm" | "html" | "xhtml" | "shtml" | "xht" => return Kind::Html,
        "sam" => return Kind::AmiPro,
        "ws" | "wsd" | "ws1" | "ws2" | "ws3" | "ws4" | "ws5" | "ws6" | "ws7" if crate::fmt_wordstar::probe_weak(bytes) => return Kind::WordStar,
        "abw" => return Kind::Abiword,
        _ => {}
    }
    let wp_ext = matches!(ext.as_str(), "wp" | "wp4" | "wp42" | "wpd" | "doc" | "wpt" | "");
    if crate::fmt_wp42::probe(bytes, wp_ext) {
        return Kind::Wp42;
    }
    Kind::Text
}

/// Is the file a password-protected Office or WordPerfect 5.1 document?
pub fn is_encrypted(p: &Path) -> bool {
    std::fs::read(p).is_ok_and(|b| guarded(|| Ok(crate::agile::is_encrypted_package(&b) || crate::wp5::is_protected(&b))).unwrap_or(false))
}

/// Reads with `f`; a reader that breaks down on a damaged file is an error
/// like any other, not the end of the program and of the documents open in
/// it.  (Nothing half read stays: a reader makes a document of its own, and
/// what the readers share is a count of names and what `docx` notes anew
/// for every file.)
pub(crate) fn guarded<T>(f: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "the file is damaged")))
}

/// The message for a file that `load` did not open.
pub fn open_error(p: &Path, e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::InvalidData => format!("ERROR: File cannot be read — {} ({e})", p.display()),
        _ => format!("ERROR: File not found — {} ({e})", p.display()),
    }
}

/// Open an encrypted .docx; the password is kept so it is saved encrypted again.
pub fn load_with_password(p: &Path, password: &str) -> std::io::Result<Document> {
    let bytes = std::fs::read(p)?;
    guarded(|| decrypted(p, &bytes, password))
}

fn decrypted(p: &Path, bytes: &[u8], password: &str) -> std::io::Result<Document> {
    // a WordPerfect 5.1 document with a password
    if crate::wp5::is_protected(bytes) {
        return crate::wp5::read_protected(bytes, password).map_err(|e| std::io::Error::new(std::io::ErrorKind::PermissionDenied, e));
    }
    let plain = crate::agile::decrypt(bytes, password).map_err(|e| std::io::Error::new(std::io::ErrorKind::PermissionDenied, if e.contains("wrong") { "Incorrect password".to_string() } else { e }))?;
    let mut d = load_bytes(p, &plain, 0)?;
    d.password = Some(password.to_string());
    Ok(d)
}

/// Read a document in any supported format.
pub fn load(p: &Path) -> std::io::Result<Document> {
    let bytes = std::fs::read(p)?;
    if guarded(|| Ok(crate::agile::is_encrypted_package(&bytes)))? {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "password protected"));
    }
    load_bytes(p, &bytes, 0)
}

/// Load from memory; `p` only supplies the file name extension.
///
/// Like Notepad, this opens *anything*: when a file is not in a known
/// format, or its reader fails on it, it is shown as text (for binary files:
/// the readable text found in them).
pub fn load_bytes(p: &Path, bytes: &[u8], depth: u32) -> std::io::Result<Document> {
    guarded(|| {
        #[cfg(test)]
        assert!(!bytes.starts_with(b"BSW: a reader that panics"), "asked for by the test");
        load_any(p, bytes, depth)
    })
}

fn load_any(p: &Path, bytes: &[u8], depth: u32) -> std::io::Result<Document> {
    match load_known(p, bytes, depth) {
        Ok(mut d) => {
            // (text among the codes that start a table: before the table)
            if let Some(l) = crate::editor::lift_table_strays_doc(&d) {
                d = l;
            }
            // (whatever the format: no line style number without its line
            // style, no border naming a style it does not look like)
            crate::linefill::settle_doc(&mut d);
            Ok(d)
        }
        Err(_) if depth == 0 => Ok(rescue_text(bytes)),
        Err(e) => Err(e),
    }
}

fn load_known(p: &Path, bytes: &[u8], depth: u32) -> std::io::Result<Document> {
    // OpenDocument (.odt/.ott zip by mimetype, .fodt flat XML)
    if bytes.starts_with(b"PK\x03\x04") && (crate::odt::is_odt(bytes) || crate::odt::is_ott(bytes)) {
        return crate::odt::read_odt(bytes);
    }
    if crate::odt::is_fodt(bytes) {
        return crate::odt::read_fodt(bytes);
    }
    let err = |e: String| std::io::Error::other(e);
    match detect(p, bytes) {
        Kind::Docx => docx::read_docx(bytes),
        Kind::Wp5 => crate::wp5::read(bytes).map_err(err),
        Kind::Wp6 => crate::fmt_wp6::read(bytes).map_err(err),
        Kind::WpMac => crate::fmt_wpmac::read(bytes).map_err(err),
        Kind::Wp42 => crate::fmt_wp42::read(bytes).map_err(err),
        Kind::OleDoc => {
            if crate::fmt_msg::probe(bytes) {
                crate::fmt_msg::read(bytes).map_err(err)
            } else if crate::fmt_works::probe(bytes) {
                crate::fmt_works::read(bytes).map_err(err)
            } else if crate::sheetbook::probe(bytes) {
                // an Excel workbook
                crate::sheetbook::document(bytes).map_err(err)
            } else {
                crate::msdoc::read(bytes).map_err(err)
            }
        }
        Kind::Rtf => crate::rtf::read(bytes).map_err(err),
        Kind::Stream => {
            let s = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
            crate::stream::read(&s).ok_or_else(|| err("damaged code stream file".into()))
        }
        Kind::Write => crate::fmt_write::read(bytes).map_err(err),
        Kind::Word2 => crate::fmt_word2::read(bytes).map_err(err),
        Kind::WordXml => crate::fmt_wordxml::read(bytes).map_err(err),
        Kind::Abiword => crate::fmt_abw::read(bytes).map_err(err),
        Kind::Gzip => {
            if depth > 2 {
                return Err(err("nested compressed file".into()));
            }
            let mut out = Vec::new();
            let r = flate2::read::GzDecoder::new(bytes);
            std::io::Read::read_to_end(&mut std::io::Read::take(r, 512 << 20), &mut out).map_err(|e| err(format!("damaged compressed file: {e}")))?;
            // name.zabw → treat as .abw, name.xyz.gz → .xyz
            let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let inner = if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zabw")) { PathBuf::from(format!("{stem}.abw")) } else { PathBuf::from(stem) };
            load_bytes(&inner, &out, depth + 1)
        }
        Kind::AmiPro => crate::fmt_amipro::read(bytes).map_err(err),
        Kind::WordStar => crate::fmt_wordstar::read(bytes).map_err(err),
        Kind::Html => crate::fmt_html::read(bytes).map_err(err),
        Kind::Markdown => crate::fmt_md::read(bytes).map_err(err),
        Kind::Pdf => crate::fmt_pdf::read(bytes).map_err(err),
        Kind::Sheet => crate::sheetbook::document(bytes).map_err(err),
        Kind::XyWrite => crate::fmt_xywrite::read(bytes).map_err(err),
        Kind::Text => Ok(rescue_text(bytes)),
    }
}

/// Is this mostly binary data (not text in any encoding)?
fn looks_binary(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(64 << 10)];
    if head.is_empty() {
        return false;
    }
    // UTF-16 text has many zero bytes but is text
    if matches!(crate::fmt_text::detect(head).0, crate::fmt_text::Enc::Utf16Le | crate::fmt_text::Enc::Utf16Be) {
        return false;
    }
    let ctrl = head.iter().filter(|&&b| b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r' | 0x0C | 0x1A)).count();
    ctrl * 10 > head.len()
}

/// A file shown as text, Notepad-style.  Binary files: the runs of readable
/// text in them (8-bit/UTF-8 and UTF-16), one per line.
pub fn rescue_text(bytes: &[u8]) -> Document {
    if !looks_binary(bytes) {
        let s = decode_text(bytes).replace("\r\n", "\n").replace('\r', "\n");
        let s: String = s.chars().filter(|&c| c == '\n' || c == '\t' || c == '\u{c}' || !c.is_control()).collect();
        return Document::from_text(&s);
    }
    const MIN: usize = 4;
    const LIMIT: usize = 4 << 20;
    let mut out = String::new();
    let push = |run: &str, out: &mut String| {
        if run.trim().chars().count() >= MIN && out.len() < LIMIT {
            out.push_str(run.trim());
            out.push('\n');
        }
    };
    // 8-bit / UTF-8 runs
    let mut run = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let len = match b {
            0x20..=0x7E | b'\t' => 1,
            0xC2..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF4 => 4,
            _ => 0,
        };
        if len > 0 {
            if let Some(Ok(s)) = bytes.get(i..i + len).map(std::str::from_utf8) {
                run.push_str(s);
                i += len;
                continue;
            }
        }
        push(&run, &mut out);
        run.clear();
        i += 1;
    }
    push(&run, &mut out);
    // UTF-16LE runs (Windows programs store most text this way)
    let mut run16 = String::new();
    for p in bytes.chunks_exact(2) {
        let u = u16::from_le_bytes([p[0], p[1]]);
        match char::from_u32(u as u32) {
            Some(c) if u >= 0x20 && !(0xD800..0xE000).contains(&u) && (c.is_alphanumeric() || c.is_ascii_punctuation() || c == ' ') && u != 0xFFFD => run16.push(c),
            _ => {
                if run16.chars().count() >= 6 {
                    push(&run16, &mut out);
                }
                run16.clear();
            }
        }
    }
    if run16.chars().count() >= 6 {
        push(&run16, &mut out);
    }
    Document::from_text(&out)
}

/// Write atomically: to a temporary file next to the target, then rename.
/// Works the same on local disks, mapped drives and UNC paths.
/// Setup: Original Document Backup (.BK!).
pub static ORIGINAL_BACKUP: crate::doc::Switch = crate::doc::Switch::new(true);

/// Is there a file `p` with the read-only attribute?
pub fn read_only(p: &Path) -> bool {
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().readonly())
}

fn write_atomic(p: &Path, data: &[u8]) -> std::io::Result<()> {
    let dir = p.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "document".into());
    // (a read-only file is not written over, and stays read-only, as in 5.1
    // and 6.2: the rename below would replace it all the same)
    if read_only(p) {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the file is read-only"));
    }
    let tmp = dir.join(format!("~{name}.wptmp"));
    std::fs::write(&tmp, data)?;
    // Keep one backup of the previous version (WP 5.1 "Original Document
    // Backup" — always on here, it's cheap insurance).
    if p.exists() && ORIGINAL_BACKUP.load(std::sync::atomic::Ordering::Relaxed) {
        let bk = dir.join(format!("{name}.bk!"));
        let _ = std::fs::remove_file(&bk);
        let _ = std::fs::copy(p, &bk);
    }
    match std::fs::rename(&tmp, p) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Some network shares refuse rename-over; fall back.
            let _ = std::fs::remove_file(p);
            let r = std::fs::rename(&tmp, p);
            if r.is_err() {
                let r2 = std::fs::write(p, data);
                let _ = std::fs::remove_file(&tmp);
                return r2;
            }
            r
        }
    }
}

/// Write a finished file (atomically, with the backup of the old one).
pub fn save_bytes(p: &Path, data: &[u8]) -> std::io::Result<()> {
    write_atomic(p, data)
}

pub fn save(p: &Path, doc: &Document) -> std::io::Result<()> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let fmt = match ext.as_str() {
        "wp5" | "wpd" | "wp6" if wp_version(p) == Some(5) => "wp5",
        "wp5" | "wpd" | "wp6" => "wpd",
        e => e,
    };
    save_format(p, doc, fmt)
}

/// Write `doc` to `p` in format `fmt` (an extension: `txt`, `bsw`, `rtf`,
/// `odt`, `ott`, `fodt`, `html`, `md`, `wp5` (5.1), `wpd` (6), anything
/// else Word), whatever `p` is called (`/saveto…`: the switch decides).
pub fn save_format(p: &Path, doc: &Document, fmt: &str) -> std::io::Result<()> {
    let ext = fmt.to_ascii_lowercase();
    // (formats without overstrike: a letter with its marks as the
    // character it makes, any other overstrike as its last character)
    let flat = matches!(ext.as_str(), "txt" | "asc" | "rtf" | "odt" | "ott" | "fodt" | "htm" | "html" | "md" | "markdown").then(|| crate::ovrstk::flat_doc(doc)).flatten();
    let doc = flat.as_ref().unwrap_or(doc);
    // (text among the codes that start a table, where some formats have no
    // place for it: every format gets it before the table)
    let lifted = crate::editor::lift_table_strays_doc(doc);
    let doc = lifted.as_ref().unwrap_or(doc);
    match ext.as_str() {
        "txt" | "asc" => {
            let s = doc.plain_text(0, doc.len()).replace('\n', "\r\n");
            write_atomic(p, s.as_bytes())
        }
        "bsw" => write_atomic(p, crate::stream::write(doc).as_bytes()),
        "rtf" => write_atomic(p, crate::export::to_rtf(doc).as_bytes()),
        "odt" => write_atomic(p, &crate::odt::write_odt(doc)?),
        "ott" => write_atomic(p, &crate::odt::write_ott(doc)?),
        "fodt" => write_atomic(p, crate::odt::write_fodt(doc).as_bytes()),
        "htm" | "html" => write_atomic(p, crate::export::to_html(doc).as_bytes()),
        "md" | "markdown" => write_atomic(p, crate::fmt_md::write(doc).as_bytes()),
        "wp5" => write_atomic(p, &crate::wp5w::write(doc)),
        "wpd" | "wp6" => write_atomic(p, &crate::fmt_wp6w::write(doc)),
        _ => match &doc.password {
            Some(pw) if !pw.is_empty() => write_atomic(p, &crate::agile::encrypt(&docx::write_docx(doc)?, pw)),
            _ => write_atomic(p, &docx::write_docx(doc)?),
        },
    }
}

/// Plain text in a chosen encoding (CR/LF).  Returns how many characters
/// the code page could not represent (written as '?').
pub fn save_text(p: &Path, doc: &Document, enc: crate::export::TextEnc) -> std::io::Result<usize> {
    let (bytes, lost) = crate::export::to_text(doc, enc);
    write_atomic(p, &bytes)?;
    Ok(lost)
}

/// Block → Append to a file (adds to the end of a document).  `from`:
/// the document the text comes from: the line and border styles its codes
/// use go into the file's (`carry::adopt_into`).
pub fn append(p: &Path, els: &[El], from: &Document) -> std::io::Result<()> {
    let mut d = if p.exists() { load(p)? } else { Document::new() };
    let mut els = els.to_vec();
    crate::carry::adopt_into(&mut d, &from.line_defs, &from.deco_defs, &mut els);
    d.els.extend(els);
    save(p, &d)
}

/// Which WordPerfect format a save to `p` writes: 5 (5.1) or 6; None for
/// other names.  An existing WordPerfect file keeps the version it has,
/// whatever its extension says: many 5.1 files are called .WPD, and one
/// must not turn into a 6.x file (which 5.1 cannot open) by a plain save.
/// A new file goes by its extension: .wp5 is 5.1, .wpd and .wp6 are 6.
/// (Ctrl-F5, 3 Save As writes the format chosen there, under any name.)
pub fn wp_version(p: &Path) -> Option<u8> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if !matches!(ext.as_str(), "wp5" | "wpd" | "wp6") {
        return None;
    }
    let mut head = [0u8; 16];
    let existing = std::fs::File::open(p).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut head)).is_ok();
    if existing && head.starts_with(&[0xFF, b'W', b'P', b'C']) && head[8] == 1 && head[9] == 10 {
        return Some(if head[10] == 0 { 5 } else { 6 });
    }
    Some(if ext == "wp5" { 5 } else { 6 })
}

/// The formats Setup offers as the default save format: name, extension.
pub const SAVE_FORMATS: [(&str, &str); 7] = [("Word (.docx)", "docx"), ("WordPerfect 5.1 (.wp5)", "wp5"), ("WordPerfect 6 (.wpd)", "wpd"), ("OpenDocument (.odt)", "odt"), ("RTF (.rtf)", "rtf"), ("Text (.txt)", "txt"), ("Markdown (.md)", "md")];

static DEFAULT_FORMAT: crate::doc::Setting = crate::doc::Setting::new(0);

/// Setup, Environment, Default Save Format (anything unknown = docx).
pub fn set_default_ext(ext: &str) {
    let k = SAVE_FORMATS.iter().position(|f| f.1 == ext).unwrap_or(0);
    DEFAULT_FORMAT.set(k);
}

/// The extension of the default save format.
pub fn default_ext() -> &'static str {
    // tests always see the native format (the setting is global)
    if cfg!(test) {
        return "docx";
    }
    SAVE_FORMATS[DEFAULT_FORMAT.get().min(SAVE_FORMATS.len() - 1)].1
}

/// Names typed without extension get the default format's (".docx", the
/// native format, unless Setup says otherwise).
pub fn with_default_ext(p: &Path) -> PathBuf {
    if p.extension().is_none() && !p.exists() {
        let mut s = p.as_os_str().to_owned();
        s.push(".");
        s.push(default_ext());
        PathBuf::from(s)
    } else {
        p.to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_complete() {
        assert_eq!(CP850_HIGH.chars().count(), 128);
        assert_eq!(CP437_HIGH.chars().count(), 128);
        assert_eq!(CP1252_80.chars().count(), 32);
    }
    #[test]
    fn detection() {
        let p = Path::new("x.txt");
        assert_eq!(detect(p, b"\xFFWPC\x10\0\0\0\x01\x0a\x02\x01"), Kind::Wp6);
        assert_eq!(detect(p, b"\xFFWPC\x10\0\0\0\x01\x0a\x00\x01"), Kind::Wp5);
        assert_eq!(detect(p, b"\xFFWPC\x10\0\0\0\x01\x2c\x02\x02"), Kind::WpMac);
        assert_eq!(detect(p, b"\x31\xBE\0\0\0\xAB\0\0"), Kind::Write);
        assert_eq!(detect(p, b"%PDF-1.4\n"), Kind::Pdf);
        assert_eq!(detect(p, b"#WPSTREAM 1\nthallo\n"), Kind::Stream);
        assert_eq!(detect(p, b"<?xml version=\"1.0\"?><?mso-application progid=\"Word.Document\"?><w:wordDocument xmlns:w=\"x\">"), Kind::WordXml);
        assert_eq!(detect(p, b"<!DOCTYPE html><html><body>x"), Kind::Html);
        assert_eq!(detect(p, b"[ver]\r\n\t4\r\n"), Kind::AmiPro);
        assert_eq!(detect(Path::new("a.md"), b"# Titel\n\ntext"), Kind::Markdown);
        assert_eq!(detect(Path::new("a.htm"), b"Hallo <b>Welt</b>"), Kind::Html);
        // ordinary text in various encodings stays text
        for t in [&b"Gr\xfc\xdfe aus K\xf6ln\r\n"[..], b"\xcf\xf0\xe8\xe2\xe5\xf2 \xec\xe8\xf0", b"F\x81r \x84rger", "Привет".as_bytes()] {
            assert_eq!(detect(Path::new("a.txt"), t), Kind::Text);
            assert_eq!(detect(Path::new("a.doc"), t), Kind::Text);
            assert_eq!(detect(Path::new("a"), t), Kind::Text);
        }
    }

    #[test]
    fn stream_file_loads_as_document() {
        let mut d = Document::from_text("Hallo");
        d.els.insert(0, El::Code(Code::AttrOn(Attr::Bold)));
        d.els.push(El::Code(Code::AttrOff(Attr::Bold)));
        let s = crate::stream::write(&d);
        let d2 = load_bytes(Path::new("x.bsw"), s.as_bytes(), 0).unwrap();
        assert_eq!(d2.els, d.els);
    }

    #[test]
    fn dos_german() {
        let b = [b'F', 0x81, b'r', b' ', 0xE1];
        assert_eq!(decode_text(&b), "Für ß");
    }
    #[test]
    fn a_wordperfect_file_keeps_its_version_when_saved_again() {
        let dir = std::env::temp_dir().join(format!("bsw51-wpver-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut d = Document::default();
        d.els = "text".chars().map(crate::doc::El::Ch).collect();
        let major = |p: &Path| std::fs::read(p).unwrap()[10];
        // new files go by the extension
        let (five, six) = (dir.join("a.wp5"), dir.join("b.wpd"));
        assert_eq!((wp_version(&five), wp_version(&six), wp_version(&dir.join("c.docx"))), (Some(5), Some(6), None));
        save(&five, &d).unwrap();
        save(&six, &d).unwrap();
        assert_eq!((major(&five), major(&six)), (0, 2));
        // a 5.1 file that is called .WPD stays a 5.1 file, a 6 file called .wp5 a 6 file
        let old = dir.join("LETTER.WPD");
        std::fs::copy(&five, &old).unwrap();
        assert_eq!(wp_version(&old), Some(5));
        save(&old, &d).unwrap();
        assert_eq!(major(&old), 0);
        let odd = dir.join("odd.wp5");
        std::fs::copy(&six, &odd).unwrap();
        save(&odd, &d).unwrap();
        assert_eq!(major(&odd), 2);
        // both still open
        assert_eq!(load(&old).unwrap().plain_text(0, 9), "text");
        assert_eq!(load(&odd).unwrap().plain_text(0, 9), "text");
        let _ = std::fs::remove_dir_all(&dir);
    }

}
