//! WordPerfect 6.x document export (6.0, 6.1 and 6.2 for DOS, WordPerfect
//! for Windows 6 and later): the inverse of fmt_wp6.rs, written from the
//! layouts documented there, from the bytes of files saved by WordPerfect
//! 6.2 and checked by opening every kind of code in that program.
//!
//! The file: a 16-byte header (`FF WPC`, pointer to the text, product 1,
//! file type 0x0A, version 2.1), the index of the prefix packets (14-byte
//! entries, the first one the index's own header), the packets, the text.
//! Text: 0x01–0x20 frequent accented letters, ASCII, 0x80 space, 0x81 hard
//! space, 0x84 hyphen, 0xCC hard return, 0xC7 hard page, `F0 ch set F0`
//! any other character, `F2 n F2` / `F3 n F3` attribute on / off, and
//! variable-length groups `grp sub size flags [n ids] nd-size data size
//! grp` whose ids name prefix packets.
//!
//! No formatter bookkeeping is written (soft returns, the positions a tab
//! or a table row was last shown at): 6.x makes it again when it opens
//! the file.  Packets: the fonts (0x55) with the initial font (0x25), the
//! style of the document's initial codes (0x30) and of the note numbers,
//! the document format (0x02), the summary (0x12), then what the text
//! needs: General Text (0x08) for headers, footers, watermarks, notes,
//! comments, delayed codes and box texts, line / fill / border styles
//! (0x42 / 0x43 / 0x44) for tables, borders and graphics lines, bookmarks
//! (0x09), hypertext targets (0x07, 0x17), table names (0x61), box styles
//! (0x41).
//!
//! What a 6.x file cannot hold in the way this program has it is written
//! as something else or left out, and counted (see `report`):
//!   written as something else — styles and paragraph numbers (as the
//!     codes and text they stand for), tracked changes (redline and
//!     strikeout), characters outside the WP character sets (base letter
//!     or `?`), cross-references (their text), the document's initial
//!     codes (codes at the top of the text);
//!   left out, text kept — spreadsheet links, formulas with functions 6.x
//!     does not have;
//!   left out — mark text codes, merge commands 6.x does not have (the
//!     others are written), math columns, labels, box
//!     options and box renumbering, pictures (the box stays, with the file
//!     name), a password, and the format codes listed in `Writer::fmt`.

use crate::doc::*;
use crate::fmt::{Adv, Fmt};
use crate::wpchars::{str_to_wp, unicode_to_wp};
use std::collections::BTreeMap;

/// Maximum nesting of text packets (a note in a box in a header …).
const MAX_DEPTH: u32 = 4;

/// Characters 0x01–0x20 of the text stream.
const INTL: [char; 32] = ['å', 'Å', 'æ', 'Æ', 'ä', 'Ä', 'á', 'à', 'â', 'ã', 'Ã', 'ç', 'Ç', 'ë', 'é', 'É', 'è', 'ê', 'í', 'ñ', 'Ñ', 'ø', 'Ø', 'õ', 'Õ', 'ö', 'Ö', 'ü', 'Ü', 'ú', 'ù', 'ß'];

/// Prefix packet types.
const PT_DOC_FORMAT: u8 = 0x02;
const PT_FILE_NAME: u8 = 0x07;
const PT_TEXT: u8 = 0x08;
const PT_BOOKMARK: u8 = 0x09;
const PT_SUMMARY: u8 = 0x12;
const PT_MERGE_KIND: u8 = 0x56;
const PT_COUNTER: u8 = 0x11;
/// The packet a file name code names.
const PT_FILE_CODE: u8 = 0x65;
/// The names of the system counters (Figure, Table, Text, User, Equation
/// Box) in their packets.
const SYSTEM_COUNTER: [u16; 5] = [0x81, 0x82, 0x83, 0x84, 0x85];
const PT_BOOKMARK_NAME: u8 = 0x17;
const PT_COMMENT: u8 = 0x1B;
const PT_INITIAL_FONT: u8 = 0x25;
const PT_STYLE: u8 = 0x30;
const PT_GRAPHICS_NAME: u8 = 0x40;
const PT_BOX_STYLE: u8 = 0x41;
const PT_LINE_STYLE: u8 = 0x42;
const PT_FILL_STYLE: u8 = 0x43;
const PT_BORDER_STYLE: u8 = 0x44;
const PT_LINE_EXTRA: u8 = 0x45;
const PT_FONT: u8 = 0x55;
const PT_TABLE_NAME: u8 = 0x61;
const PT_TABLE_EXTRA: u8 = 0x66;

// ------------------------------------------------------------------ bytes

fn le(v: i32) -> [u8; 2] {
    (v.clamp(-32768, 65535) as u16).to_le_bytes()
}

fn hx(s: &str) -> Vec<u8> {
    s.split_whitespace().filter_map(|b| u8::from_str_radix(b, 16).ok()).collect()
}

/// A variable-length group: `grp sub size flags [n ids] nd-size nd tail
/// size grp`.  `nd` is the data 6.x keeps, `tail` what its formatter adds
/// (written only where a real file never goes without).
fn vg(o: &mut Vec<u8>, grp: u8, sub: u8, flags: u8, pids: &[u16], nd: &[u8], tail: &[u8]) {
    let ids = if pids.is_empty() { 0 } else { 1 + 2 * pids.len().min(255) };
    let Ok(size) = u16::try_from(5 + ids + 2 + nd.len() + tail.len() + 3) else { return };
    o.extend_from_slice(&[grp, sub]);
    o.extend_from_slice(&size.to_le_bytes());
    o.push(flags | if pids.is_empty() { 0 } else { 0x80 });
    if !pids.is_empty() {
        o.push(pids.len().min(255) as u8);
        for p in pids.iter().take(255) {
            o.extend_from_slice(&p.to_le_bytes());
        }
    }
    o.extend_from_slice(&(nd.len() as u16).to_le_bytes());
    o.extend_from_slice(nd);
    o.extend_from_slice(tail);
    o.extend_from_slice(&size.to_le_bytes());
    o.push(grp);
}

/// A group without prefix ids or formatter data.
fn g(o: &mut Vec<u8>, grp: u8, sub: u8, nd: &[u8]) {
    vg(o, grp, sub, 0, &[], nd, &[]);
}

/// The groups that open and close text 6.x made itself (flags 3, no data).
fn mark(o: &mut Vec<u8>, grp: u8, sub: u8) {
    vg(o, grp, sub, 3, &[], &[], &[]);
}

// ------------------------------------------------------------------ characters

/// What to write for a character the WP character sets lack.
fn fallback(c: char) -> String {
    match c {
        '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}' => " ".into(),
        '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}' => String::new(),
        '\u{2010}' | '\u{2012}' | '\u{2015}' | '\u{2212}' => "-".into(),
        '€' => "EUR".into(),
        _ => {
            let f = crate::sort::fold(&c.to_string());
            if !f.is_empty() && f.chars().all(|x| x.is_ascii_alphanumeric()) {
                if c.is_uppercase() { f.to_uppercase() } else { f }
            } else {
                "?".into()
            }
        }
    }
}

/// The WP character (index, set) of `c`, if the character sets have it.
fn wp_char(c: char) -> Option<(u8, u8)> {
    match unicode_to_wp(c) {
        Some((set, idx)) if idx < 256 && (set > 0 || (0x20..0x7F).contains(&idx)) => Some((idx as u8, set)),
        _ => None,
    }
}

/// One character as text bytes; false when the character sets lack it.
fn put_char(o: &mut Vec<u8>, c: char) -> bool {
    match c {
        ' ' => o.push(0x80),
        '-' => o.push(0x84),
        '!'..='~' => o.push(c as u8),
        _ => match (INTL.iter().position(|x| *x == c), wp_char(c)) {
            (Some(k), _) => o.push(k as u8 + 1),
            (None, Some((idx, set))) => o.extend_from_slice(&[0xF0, idx, set, 0xF0]),
            _ => return false,
        },
    }
    true
}

/// A string as character words (character, set) with the closing zero
/// word, as names and other strings stand in packets and groups.
fn words(s: &str) -> Vec<u8> {
    let mut o = Vec::new();
    for c in s.chars().filter(|c| *c >= ' ') {
        match wp_char(c) {
            Some((idx, set)) => o.extend_from_slice(&[idx, set]),
            None => o.extend(fallback(c).bytes().flat_map(|b| [b, 0])),
        }
    }
    o.extend_from_slice(&[0, 0]);
    o
}

/// Spacing accent of a combining mark: what 6.x overstrikes a letter with.
fn spacing(c: char) -> Option<char> {
    Some(match c {
        '\u{301}' => '´',
        '\u{300}' => '`',
        '\u{302}' => '^',
        '\u{303}' => '~',
        '\u{304}' => '¯',
        '\u{306}' => '˘',
        '\u{307}' => '˙',
        '\u{308}' => '¨',
        '\u{30A}' => '˚',
        '\u{30B}' => '˝',
        '\u{30C}' => 'ˇ',
        '\u{327}' => '¸',
        '\u{328}' => '˛',
        _ => return None,
    })
}

fn is_mark(e: Option<&El>) -> Option<char> {
    match e {
        Some(El::Ch(c)) if ('\u{300}'..='\u{36F}').contains(c) => Some(*c),
        _ => None,
    }
}

/// Number of an attribute in `F2 n F2` and in the attribute word of a
/// table cell (the reverse of the reader's `attr_of`).
fn attr_ix(a: Attr) -> Option<u8> {
    Some(match a {
        Attr::ExtraLarge => 0,
        Attr::VeryLarge => 1,
        Attr::Large => 2,
        Attr::Small => 3,
        Attr::Fine => 4,
        Attr::Superscript => 5,
        Attr::Subscript => 6,
        Attr::Outline => 7,
        Attr::Italic => 8,
        Attr::Shadow => 9,
        Attr::Redline => 10,
        Attr::DblUnderline => 11,
        Attr::Bold => 12,
        Attr::Strikeout => 13,
        Attr::Underline => 14,
        Attr::SmallCaps => 15,
        Attr::Hidden => return None,
    })
}

/// Justification byte of the text or a cell.
fn just_code(j: Justify) -> u8 {
    match j {
        Justify::Left => 0,
        Justify::Full => 1,
        Justify::Center => 2,
        Justify::Right => 3,
        Justify::FullAll => 4,
    }
}

// ------------------------------------------------------------------ format state

/// The format in effect while writing.
#[derive(Clone)]
struct St {
    page_w: i32,
    page_h: i32,
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    tabs: TabSet,
    /// justification in our stream, and the one last written to the text
    /// (in a table it is part of the cell codes)
    just: Justify,
    wp_just: Justify,
    font: FontSpec,
    /// tabs so far on the line
    line_tabs: usize,
    in_table: bool,
    /// the column definition last read, and whether columns are on
    coldef: Option<(ColKind, Vec<(i32, i32)>)>,
    cols_on: bool,
    /// pages are numbered in roman numerals
    roman: bool,
    /// how the page, secondary page, chapter and volume number are
    /// written (0 numbers, 1 / 2 letters, 3 / 4 roman numerals)
    num_meth: [u8; 4],
    /// the room below headers and above footers
    hf_sep: [i32; 2],
    hzone: (u8, u8),
    dec: (char, char),
    /// a drop cap was defined: its end follows this many characters
    /// (`Some(0)`: the first word)
    drop: Option<usize>,
    /// `[Drop Cap Def]` in effect
    drop_opt: Option<crate::fmt::DropOpt>,
    /// the last mark of a dropped word follows the next character
    drop_tail: bool,
    /// a floating cell is open
    float: bool,
}

impl St {
    /// What 6.x starts a document with (on the paper of `i`).
    fn wp_default(i: &InitialFormat) -> St {
        St {
            page_w: i.page_width,
            page_h: i.page_height,
            left: 1200,
            right: 1200,
            top: 1200,
            bottom: 1200,
            tabs: TabSet::default_tabs(),
            just: Justify::Left,
            wp_just: Justify::Left,
            font: i.font.clone(),
            line_tabs: 0,
            in_table: false,
            coldef: None,
            cols_on: false,
            roman: false,
            num_meth: [0; 4],
            hf_sep: [200; 2],
            hzone: (10, 4),
            dec: ('.', ','),
            drop: None,
            drop_opt: None,
            drop_tail: false,
            float: false,
        }
    }

    /// The tab stop the next tab on the line goes to: the n-th stop right
    /// of the left margin (6.x works it out again when it formats).
    fn stop(&mut self) -> (TabKind, bool) {
        let off = if self.tabs.relative { self.left } else { 0 };
        let n = self.line_tabs;
        self.line_tabs += 1;
        let mut stops: Vec<(i32, TabKind, bool)> = self.tabs.stops.iter().map(|s| (s.pos + off, s.kind, s.dot_leader)).filter(|s| s.0 > self.left).collect();
        stops.sort_by_key(|s| s.0);
        stops.get(n).map_or((TabKind::Left, false), |s| (s.1, s.2))
    }
}

/// The hard tab a footnote starts with (as it stands in the footnote style
/// of 6.2, with the place it was last shown at).
const NOTE_TAB: [u8; 12] = [0xE0, 0x10, 0x0C, 0, 0, 0, 0, 0x08, 0x07, 0x0C, 0, 0xE0];

/// `E0`: a tab or an alignment.  The kind stands in the upper five bits
/// of the subgroup; bit 0 = a tab of the tab settings, bit 1 = dot leader.
fn e0(o: &mut Vec<u8>, sub: u8) {
    g(o, 0xE0, sub, &[]);
}

fn tab_sub(kind: TabKind) -> u8 {
    match kind {
        TabKind::Left => 0x10,
        TabKind::Center => 0x50,
        TabKind::Right => 0x90,
        TabKind::Decimal => 0xD0,
    }
}

/// `D3/04`: tab settings.  A flag (1 = relative to the left margin), the
/// margin the positions include, the number of entries, then a type and a
/// position from the left edge of the paper for every stop — or 0x80 + n
/// and a distance: n more stops like the last, that far apart.
fn tab_set(t: &TabSet, left: i32) -> Vec<u8> {
    let base = if t.relative { left } else { 0 };
    let mut stops: Vec<(u8, i32)> = t.stops.iter().map(|s| (tab_sub(s.kind) >> 6 | if s.dot_leader { 0x10 } else { 0 }, s.pos + base)).filter(|s| (0..=0xFFFF).contains(&s.1)).collect();
    stops.sort_by_key(|s| s.1);
    stops.dedup_by_key(|s| s.1);
    let mut entries: Vec<[u8; 3]> = Vec::new();
    let mut k = 0;
    while k < stops.len() && entries.len() < 250 {
        let (ty, pos) = stops[k];
        entries.push([ty, le(pos)[0], le(pos)[1]]);
        // a run of stops of this type, evenly apart
        let step = stops.get(k + 1).filter(|n| n.0 == ty).map_or(0, |n| n.1 - pos);
        let mut run = 0;
        while step > 0 && run < 127 && stops.get(k + run + 1).is_some_and(|n| n.0 == ty && n.1 == pos + step * (run as i32 + 1)) {
            run += 1;
        }
        if run >= 2 {
            entries.push([0x80 + run as u8, le(step)[0], le(step)[1]]);
            k += run;
        }
        k += 1;
    }
    let mut nd = vec![t.relative as u8, le(base)[0], le(base)[1], entries.len() as u8];
    nd.extend(entries.iter().flatten());
    nd
}

// ------------------------------------------------------------------ styles of lines

/// A line style packet: the number of the program's style, the width, a
/// segment for every line (two = double), each with its width, the space
/// behind it, colour, percentage and pattern (0 solid, 4 dashed, 5 dotted).
fn line_style(l: LineStyle) -> Vec<u8> {
    let (number, width, pattern): (i16, u8, u8) = match l {
        LineStyle::Double => return hx("00 00 26 00 04 00 00 01 ff ff 1e 00 00 30 00 02 0b 00 00 10 00 10 00 00 00 00 64 00 00 0b 00 00 10 00 00 00 00 00 00 64 00 00"),
        LineStyle::Dashed => (-2, 0x10, 4),
        LineStyle::Dotted => (-3, 0x10, 5),
        LineStyle::Thick => (-4, 0x50, 0),
        LineStyle::ExtraThick => (-5, 0xA0, 0),
        _ => (0, 0x10, 0),
    };
    let n = number.to_le_bytes();
    vec![0, 0, 0x19, 0, 4, 0, 0, 1, n[0], n[1], 0x11, 0, 0, width, 0, 1, 0x0B, 0, 0, width, 0, 0, 0, 0, 0, 0, 0x64, 0, pattern]
}

/// A fill style packet: black at `pct` per cent.  The program's own
/// styles are 10 % (number 0), 20 % (-1) … 100 % (-9); any other
/// percentage is a style of the user with a name.
fn fill_style(pct: u8) -> Vec<u8> {
    fill_style_named(pct, None)
}

/// … or under a name of the user's own.
fn fill_style_named(pct: u8, name: Option<&str>) -> Vec<u8> {
    let pct = pct.clamp(1, 100);
    let def = [0x0E, 0, 0, 0, 0, 0, pct, 0xFF, 0xFF, 0xFF, 0x64, 0, 2, 0, 0, 0];
    let head = if let Some(n) = name {
        let mut name = words(&n.chars().take(40).collect::<String>());
        name.truncate(name.len() - 2);
        [vec![0, 0, name.len() as u8, 0], name].concat()
    } else if pct % 10 == 0 {
        let n = (-(pct as i16 / 10 - 1)).to_le_bytes();
        vec![0, 1, n[0], n[1]]
    } else {
        let mut name = words(&format!("{pct}% Fill"));
        name.truncate(name.len() - 2);
        [vec![0, 0, name.len() as u8, 0], name].concat()
    };
    let mut d = vec![0, 0, (4 + head.len() + def.len()) as u8, 0, head.len() as u8, 0];
    d.extend(head);
    d.extend(def);
    d
}

// ------------------------------------------------------------------ fonts

/// A font descriptor packet: 22 bytes of measures and classification
/// (those of a fixed-pitch, a sans-serif or a serif typeface as 6.2 has
/// them), then the size of the name and the name as character words.
/// 6.x matches it to a font of its own printer.
fn font_desc(name: &str) -> Vec<u8> {
    let n = name.to_lowercase();
    let has = |list: &[&str]| list.iter().any(|x| n.contains(x));
    let mut d = if has(&["courier", "mono", "consolas", "typewriter", "pitch", "cpi", "terminal", "prestige", "elite", "gothic"]) {
        hx("3c 00 14 1e 0c 17 8c 0a 00 00 01 39 01 00 70 60 00 28 05 00 00 10")
    } else if has(&["arial", "helvet", "swiss", "sans", "univers", "verdana", "tahoma", "calibri", "segoe", "futura", "grotesk"]) {
        hx("2d 00 84 1c 6e 14 8e 08 00 00 16 41 01 00 70 60 00 17 08 00 86 14")
    } else {
        hx("2a 00 34 1c 5c 12 4c 09 00 00 11 09 01 00 70 60 00 1b 01 00 86 14")
    };
    if n.contains("bold") {
        d[15] = 0x90;
    }
    // "Arial" is "Arial Regular" in the font lists of 6.x
    let styled = [" regular", " bold", " italic", " oblique", " roman", "cpi"].iter().any(|x| n.ends_with(x));
    let w = words(&if styled || name.is_empty() { name.to_string() } else { format!("{name} Regular") });
    d.extend_from_slice(&(w.len() as u16).to_le_bytes());
    d.extend(w);
    d
}

// ------------------------------------------------------------------ writer

struct Pk {
    flags: u8,
    ty: u8,
    uses: u16,
    data: Vec<u8>,
}

struct Writer {
    /// the document's own line styles (linefill.rs)
    line_defs: Vec<crate::linefill::LineDef>,
    /// … its border styles and fill styles with a name
    deco_defs: Vec<(String, crate::linefill::Deco)>,
    fill_defs: Vec<(String, crate::linefill::Fill)>,
    /// where the open merge commands stand in the text
    mrg_open: Vec<u32>,
    pk: Vec<Pk>,
    /// What could not be written: name → how often.
    lost: BTreeMap<&'static str, usize>,
    /// The box options in effect, by kind.
    box_opts: [crate::gfx::BoxOpts; 5],
    /// Footnotes and endnotes so far.
    notes: [u32; 2],
    tables: usize,
    /// The style of the document's initial codes; the styles of a
    /// footnote / endnote number in the text and in the note.
    init_style: u16,
    /// its hash, and where the piece of the text being written starts (merge codes name places)
    init_hash: [u8; 2],
    text_base: u32,
    /// a date format was written; the names of months are German
    date_set: bool,
    german: bool,
    note_styles: [(u16, [u8; 2]); 4],
    /// The format a text packet (header, note, box) starts with.
    base: St,
    /// The counters as they stand where the writer is, their packets,
    /// and the name of the document's file (for the file name codes).
    cvals: crate::counters::Values,
    counter_pids: Vec<(String, u16)>,
    file_path: String,
}

impl Writer {
    /// The packet of a counter (0x11, 198 bytes): the name in UTF-16, at
    /// 32 the number of levels and a method for each of five, from 38
    /// five names of levels (32 bytes each).  A system counter has a
    /// character of its own for a name.  None: one this file cannot name.
    fn counter_pid(&mut self, name: &str) -> Option<u16> {
        if let Some(p) = self.counter_pids.iter().find(|p| p.0.eq_ignore_ascii_case(name)) {
            let pid = p.1;
            self.pk[pid as usize - 1].uses = self.pk[pid as usize - 1].uses.saturating_add(1);
            return Some(pid);
        }
        let mut d = vec![0u8; 198];
        let units: Vec<u16> = match crate::counters::system_idx(name) {
            Some(k) => vec![SYSTEM_COUNTER[k]],
            None => name.encode_utf16().take(14).collect(),
        };
        for (k, u) in units.iter().enumerate() {
            d[2 * k..2 * k + 2].copy_from_slice(&u.to_le_bytes());
        }
        let methods = self.cvals.methods_of(name);
        d[30] = 2;
        d[32] = methods.len().clamp(1, 5) as u8;
        for l in 0..5 {
            d[33 + l] = methods.get(l).or(methods.last()).copied().unwrap_or(0).min(4);
            for (k, u) in format!("  Level {}", l + 1).encode_utf16().enumerate() {
                d[38 + 32 * l + 2 * k..38 + 32 * l + 2 * k + 2].copy_from_slice(&u.to_le_bytes());
            }
        }
        let pid = self.add(0x08, PT_COUNTER, d);
        if pid == 0 {
            return None;
        }
        self.pk[pid as usize - 1].uses = 2;
        self.counter_pids.push((name.to_string(), pid));
        Some(pid)
    }

    fn lose(&mut self, what: &'static str) {
        *self.lost.entry(what).or_insert(0) += 1;
    }

    /// A new packet; its prefix id (0: no room left).
    fn add(&mut self, flags: u8, ty: u8, data: Vec<u8>) -> u16 {
        if self.pk.len() >= 0xFFF0 || data.len() > 0x00FF_FFFF {
            self.lose("text of headers, notes and boxes beyond what a 6.x file holds");
            return 0;
        }
        self.pk.push(Pk { flags, ty, uses: 1, data });
        self.pk.len() as u16
    }

    /// A packet that is the same wherever it is used (a font, a line
    /// style): one copy, used again.
    fn share(&mut self, flags: u8, ty: u8, data: Vec<u8>) -> u16 {
        if let Some(k) = self.pk.iter().position(|p| p.ty == ty && p.flags == flags && p.data == data) {
            self.pk[k].uses = self.pk[k].uses.saturating_add(1);
            return k as u16 + 1;
        }
        self.add(flags, ty, data)
    }

    fn font_pid(&mut self, name: &str) -> u16 {
        self.share(0, PT_FONT, font_desc(name))
    }

    fn line_pid(&mut self, l: LineStyle) -> u16 {
        if l == LineStyle::None { 0 } else { self.share(0x09, PT_LINE_STYLE, line_style(l)) }
    }

    /// The line style packet of a pen (linefill.rs): the lines of 5.1 as
    /// ever; thick thin and thin thick as the program's styles -6 and
    /// -7; a line style of the document, and any line in colour, as a
    /// style with a name (one stroke: width, colour, pattern).
    fn pen_pid(&mut self, pen: crate::linefill::Pen) -> u16 {
        use crate::linefill as lf;
        if pen.is_none() {
            return 0;
        }
        if pen.color.is_none() && pen.style < 7 {
            return self.line_pid(LineStyle::ALL[pen.style as usize]);
        }
        let (r, g, b) = pen.color.unwrap_or((0, 0, 0));
        let stroke = |w: u16, gap: u16, pattern: u8| {
            let (w, gap) = (w.to_le_bytes(), gap.to_le_bytes());
            vec![0x0B, 0, 0, w[0], w[1], gap[0], gap[1], r, g, b, 0x64, 0, pattern]
        };
        // the definition: a byte, the whole width, the strokes
        let (number, width, strokes): (Option<i16>, u16, Vec<Vec<u8>>) = match pen.style {
            lf::SINGLE => (None, 0x10, vec![stroke(0x10, 0, 0)]),
            lf::DOUBLE => (None, 0x30, vec![stroke(0x10, 0x10, 0), stroke(0x10, 0, 0)]),
            lf::DASHED => (None, 0x10, vec![stroke(0x10, 0, 4)]),
            lf::DOTTED => (None, 0x10, vec![stroke(0x10, 0, 5)]),
            lf::THICK => (None, 0x50, vec![stroke(0x50, 0, 0)]),
            lf::EXTRA_THICK => (None, 0xA0, vec![stroke(0xA0, 0, 0)]),
            lf::THICK_THIN => (Some(-6), 0x70, vec![stroke(0x10, 0x10, 0), stroke(0x50, 0, 0)]),
            lf::THIN_THICK => (Some(-7), 0x70, vec![stroke(0x50, 0x10, 0), stroke(0x10, 0, 0)]),
            s => match self.line_defs.get((s.max(lf::USER) - lf::USER) as usize) {
                Some(d) => {
                    let w = d.width.clamp(1, 2400) as u16;
                    let pattern = if d.pattern.is_empty() { 0 } else if d.pattern[0] <= 2 * d.width.max(1) { 5 } else { 4 };
                    (None, w, vec![stroke(w, 0, pattern)])
                }
                None => (None, 0x10, vec![stroke(0x10, 0, 0)]),
            },
        };
        let head = match number.filter(|_| pen.color.is_none()) {
            Some(n) => {
                let n = n.to_le_bytes();
                vec![0, 1, n[0], n[1]]
            }
            None => {
                let name = match (pen.color, self.line_defs.get((pen.style.max(lf::USER) - lf::USER) as usize)) {
                    (None, Some(d)) if pen.style >= lf::USER => d.name.clone(),
                    _ => format!("{} {}", lf::color_name(pen.color), lf::style_name(&self.line_defs, pen.style)),
                };
                if pen.style >= lf::USER && pen.color.is_none() && name.chars().count() > 40 {
                    self.lose("names of line styles beyond 40 characters (cut)");
                }
                let mut name = words(&name.chars().take(40).collect::<String>());
                name.truncate(name.len() - 2);
                [vec![0, 0, name.len() as u8, 0], name].concat()
            }
        };
        let mut def = vec![0, width.to_le_bytes()[0], width.to_le_bytes()[1], strokes.len() as u8];
        def.extend(strokes.concat());
        let mut d = vec![0, 0, (4 + head.len() + def.len()) as u8, 0, head.len() as u8, 0];
        d.extend(head);
        d.extend_from_slice(&(def.len() as u16).to_le_bytes());
        d.extend(def);
        self.share(0x09, PT_LINE_STYLE, d)
    }

    /// The border style packet of a border (linefill.rs) that one line
    /// style and a gray fill do not say: a style with a name, the line
    /// of each side (left, right, top, bottom) and the shadow.  (Room
    /// inside and outside and round corners are not written.)
    fn deco_pid(&mut self, d: &crate::linefill::Deco) -> u16 {
        match self.deco_data(d) {
            Some(o) => self.share(0x09, PT_BORDER_STYLE, o),
            None => 0,
        }
    }

    /// The data of the border style packet of `deco_pid` (None: no lines).
    fn deco_data(&mut self, d: &crate::linefill::Deco) -> Option<Vec<u8>> {
        if d.sides.iter().all(|p| p.is_none()) {
            return None;
        }
        let mut o = vec![4, 0];
        for p in d.sides {
            let id = self.pen_pid(p);
            o.extend_from_slice(&id.to_le_bytes());
        }
        // the name: the border style of the document it uses, else what it
        // is made of (a border that only looks like a style is not it)
        // (a name made here ends with a blank, which no name of the user's
        // own has: the reader knows it from a style named the same way)
        let own = d.style.and_then(|n| self.deco_defs.iter().find(|x| x.0.eq_ignore_ascii_case(n))).map(|x| x.0.clone());
        if own.as_ref().is_some_and(|n| n.chars().count() > 40) {
            self.lose("names of border styles beyond 40 characters (cut)");
        }
        let name = own.unwrap_or_else(|| crate::linefill::deco_text_in(&self.line_defs, &crate::linefill::Deco { fill: Default::default(), style: None, ..*d }).chars().take(39).collect::<String>() + " ");
        let mut name = words(&name.chars().take(40).collect::<String>());
        name.truncate(name.len() - 2);
        let head = [vec![0, 0, name.len() as u8, 0], name].concat();
        let mut def = hx("0f 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 64 00 78 00 00 00 00 64");
        debug_assert_eq!(def.len(), 31);
        if d.shadow.dir != 0 && d.shadow.width > 0 {
            // kinds: clockwise from the upper left
            let n = def.len();
            let (r, g, b) = d.shadow.color.unwrap_or((0, 0, 0));
            let w = (d.shadow.width.clamp(1, 2400) as u16).to_le_bytes();
            def[n - 7..].copy_from_slice(&[[0, 3, 4, 2, 1][(d.shadow.dir as usize).min(4)], w[0], w[1], r, g, b, 0x64]);
        }
        o.extend_from_slice(&((4 + head.len() + def.len()) as u16).to_le_bytes());
        o.extend_from_slice(&(head.len() as u16).to_le_bytes());
        o.extend(head);
        o.extend_from_slice(&(def.len() as u16).to_le_bytes());
        o.extend(def);
        Some(o)
    }

    /// The border styles of the document that no border uses: 6.2 keeps
    /// them among the packets as well (a style packet nothing refers
    /// to).  Of a style it keeps the lines of each side and the shadow;
    /// what else a style holds, or a style without lines, is named among
    /// what is not kept.
    /// They are put in first, in the document's order (a file read back
    /// lists them in that order), as packets no border uses yet
    /// (`uses` 0); `unused_border_styles` settles the ones no border came
    /// to use.  The pids put in.
    fn border_styles_first(&mut self) -> Vec<(u16, crate::linefill::Deco)> {
        let mut out = vec![];
        for (n, d) in self.deco_defs.clone() {
            let named = crate::linefill::Deco { style: Some(crate::linefill::style_ref(&n)), ..d };
            let lost = self.lost.clone();
            let Some(data) = self.deco_data(&named) else { continue };
            // (said when a border uses it, or below when none does)
            self.lost = lost;
            if self.pk.iter().any(|p| p.ty == PT_BORDER_STYLE && p.data == data) {
                continue;
            }
            let pid = self.add(0x09, PT_BORDER_STYLE, data);
            if pid > 0 {
                self.pk[pid as usize - 1].uses = 0;
                out.push((pid, d));
            }
        }
        out
    }

    fn unused_border_styles(&mut self, first: &[(u16, crate::linefill::Deco)]) {
        for (n, d) in self.deco_defs.clone() {
            if d.sides.iter().all(|p| p.is_none()) {
                self.lose("border styles of the document without lines");
            } else if n.chars().count() > 40 && first.iter().any(|(pid, x)| *x == d && self.pk[*pid as usize - 1].uses == 0) {
                self.lose("names of border styles beyond 40 characters (cut)");
            }
        }
        for (pid, d) in first {
            let k = *pid as usize - 1;
            if self.pk[k].uses > 0 {
                continue;
            }
            self.pk[k].uses = 1;
            if d.radius > 0 || d.inside != [0; 4] || d.outside != [0; 4] || !d.fill.is_none() {
                self.lose("fills, round corners and spacing of border styles no border uses");
            }
        }
    }

    fn fill_pid(&mut self, pct: u8) -> u16 {
        if pct == 0 { 0 } else { self.share(0x09, PT_FILL_STYLE, fill_style(pct)) }
    }

    /// A border style packet: the line style of its four sides, then the
    /// number of the program's style it is (one below the line's).
    fn border_pid(&mut self, l: LineStyle) -> u16 {
        let line = self.line_pid(l);
        if line == 0 {
            return 0;
        }
        let number: i16 = match l {
            LineStyle::Double => -2,
            LineStyle::Dashed => -3,
            LineStyle::Dotted => -4,
            LineStyle::Thick => -5,
            LineStyle::ExtraThick => -6,
            _ => -1,
        };
        let mut d = vec![4, 0];
        for _ in 0..4 {
            d.extend_from_slice(&line.to_le_bytes());
        }
        d.extend(hx("27 00 04 00 00 01"));
        d.extend_from_slice(&number.to_le_bytes());
        d.extend(hx("1f 00 0f 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 64 00 78 00 00 00 00 64"));
        self.share(0x09, PT_BORDER_STYLE, d)
    }

    /// A General Text packet: one piece of text.
    fn text_pid(&mut self, text: &[u8]) -> u16 {
        let mut d = vec![1, 0, 10, 0, 0, 0];
        d.extend_from_slice(&(text.len() as u32).to_le_bytes());
        d.extend_from_slice(text);
        self.add(0x06, PT_TEXT, d)
    }

    /// A style packet of the program's own styles: the number it has
    /// there, two bytes of flags, the sizes of the two parts of its codes,
    /// the codes; returns its id and its hash.  (Behind the ids: a word,
    /// the place of the codes, the sizes of four parts, the flags, the
    /// hash, the place of the description; the name and the description
    /// are the number.)  The hash: every byte of the codes added to the
    /// sum rotated left by one bit, the sum rotated by four more, plus a
    /// number that goes with the layout of the style (`base`, taken from
    /// the styles of 6.2: this much of the hash is not understood; 6.2
    /// works it out again when it saves the document).
    fn system_style(&mut self, number: u8, flags: [u8; 2], base: u16, parts: [usize; 2], codes: &[u8]) -> (u16, [u8; 2]) {
        let hash = codes.iter().fold(0u16, |h, b| h.rotate_left(1).wrapping_add(*b as u16)).rotate_left(4).wrapping_add(base).to_le_bytes();
        let mut d = hx("01 00 00 00 04 00 28 00 00 00");
        d.extend_from_slice(&(parts[0] as u32).to_le_bytes());
        d.extend_from_slice(&(parts[1] as u32).to_le_bytes());
        d.extend_from_slice(&[0; 8]);
        d.extend_from_slice(&[flags[0], flags[1], hash[0], hash[1], 0x24, 0, number, 0, 0, 0, number, 0, 0, 0]);
        d.extend_from_slice(codes);
        (self.share(0x0B, PT_STYLE, d), hash)
    }

    /// The open style a text starts with: `DD/0A` … `DD/0B`, here without
    /// codes between them.
    fn open_style(&mut self, o: &mut Vec<u8>, pid: u16, hash: [u8; 2], kind: u8, end: u8) {
        vg(o, 0xDD, 0x0A, 3, &[pid], &[hash[0], hash[1], kind], &[]);
        vg(o, 0xDD, 0x0B, 3, &[], &[], &[end]);
    }

    /// The styles of note numbers, as 6.2 has them: the number in the
    /// text (superscript), and the start of the note (footnote: a tab and
    /// the superscript number; endnote: the number and a full stop).
    /// `k`: 0 footnote in the text, 1 footnote, 2 endnote in the text,
    /// 3 endnote.  Returns the id and the hash.
    fn note_style(&mut self, k: usize) -> (u16, [u8; 2]) {
        if self.note_styles[k].0 == 0 {
            let number = |sub: u8, digit: u8| {
                let mut c = Vec::new();
                vg(&mut c, 0xDA, sub, 3, &[], &[0], &[]);
                c.push(digit);
                mark(&mut c, 0xDA, sub + 1);
                c
            };
            // the note's own style starts with the document's initial codes
            let mut head = Vec::new();
            vg(&mut head, 0xDD, 0x0A, 3, &[self.init_style], &[self.init_hash[0], self.init_hash[1], 0x21], &[]);
            let sup = |inner: Vec<u8>| [vec![0xF2, 5, 0xF2], inner, vec![0xF3, 5, 0xF3]].concat();
            self.note_styles[k] = match k {
                0 => self.system_style(0x90, [1, 0x13], 0x10, [3, 25], &sup(number(0x0E, b'0'))),
                2 => self.system_style(0x91, [1, 0x13], 0x10, [3, 25], &sup(number(0x10, b'0'))),
                1 => {
                    vg(&mut head, 0xDD, 0x0B, 3, &[], &[0], &[0x57]);
                    let body = [NOTE_TAB.to_vec(), sup(number(0x0E, b'0'))].concat();
                    self.system_style(0xA4, [1, 0x33], 0x2202, [head.len(), body.len()], &[head, body].concat())
                }
                _ => {
                    vg(&mut head, 0xDD, 0x0B, 3, &[], &[0], &[2]);
                    let body = [number(0x10, b'1'), vec![b'.']].concat();
                    self.system_style(0xA5, [1, 0x33], 0x0CC2, [head.len(), body.len()], &[head, body].concat())
                }
            };
        }
        self.note_styles[k]
    }

    /// A text packet: it starts with the format of the document and
    /// inherits nothing from the text around it.  `lead`: codes in front
    /// of the text.
    fn nested(&mut self, lead: &[u8], els: &[El], depth: u32) -> u16 {
        if depth >= MAX_DEPTH {
            self.lose("text nested deeper than a 6.x file holds");
            return self.text_pid(lead);
        }
        let mut st = self.base.clone();
        let body = self.stream(els, &mut st, depth + 1);
        self.text_pid(&[lead, &body[..]].concat())
    }

    /// Text bytes of a stream (the document, or a text packet).
    fn stream(&mut self, els: &[El], st: &mut St, depth: u32) -> Vec<u8> {
        let mut o = Vec::new();
        let mut i = 0;
        while i < els.len() {
            match &els[i] {
                El::Ch(c) => {
                    i += self.chars(*c, els, i, st, &mut o);
                    if std::mem::take(&mut st.drop_tail) {
                        g(&mut o, 0xE2, 8, &[1]);
                    }
                    if let Some(left) = st.drop {
                        // the dropped characters end: after their number,
                        // or (the first word) before the next space
                        let word_ends = !matches!(els.get(i), Some(El::Ch(c)) if !c.is_whitespace());
                        st.drop = match left {
                            0 if !word_ends => Some(0),
                            n if n > 1 => Some(n - 1),
                            _ => None,
                        };
                        if st.drop.is_none() {
                            g(&mut o, 0xE2, 4, &[0, 0, 0, 0]);
                            // (a dropped word: 6.x has the space behind it
                            // before the last mark, which then holds a 1)
                            if left == 0 && matches!(els.get(i), Some(El::Ch(' '))) {
                                st.drop_tail = true;
                            } else {
                                g(&mut o, 0xE2, 8, &[0]);
                            }
                        }
                    }
                }
                El::Code(Code::TblDef { .. }) if !st.in_table => i = self.table(els, i, st, depth, &mut o),
                El::Code(c) => {
                    self.code(c, st, depth, &mut o);
                    i += 1;
                }
            }
        }
        o
    }

    /// The character at `i`; returns how many elements it took (a letter
    /// takes its combining marks along).
    fn chars(&mut self, c: char, els: &[El], i: usize, st: &mut St, o: &mut Vec<u8>) -> usize {
        let mut marks = String::new();
        while let Some(m) = is_mark(els.get(i + 1 + marks.chars().count())) {
            marks.push(m);
        }
        if !marks.is_empty() && c > ' ' {
            let n = 1 + marks.chars().count();
            // one WP character, or the letter overstruck with its accents
            if let Some((set, idx)) = str_to_wp(&format!("{c}{marks}")).filter(|x| x.1 < 256 && x.0 > 0) {
                o.extend_from_slice(&[0xF0, idx as u8, set, 0xF0]);
                return n;
            }
            let over: String = std::iter::once(c).chain(marks.chars().filter_map(spacing)).collect();
            if wp_char(c).is_some() && over.chars().count() > 1 {
                g(o, 0xD4, 0x29, &words(&over));
                return n;
            }
        }
        match c {
            '\n' => self.code(&Code::HRt, st, 0, o),
            '\u{c}' => self.code(&Code::HPg, st, 0, o),
            '\t' => self.code(&Code::Tab, st, 0, o),
            '\u{2}' => self.code(&Code::Fmt(Fmt::InsertPgNum(String::new())), st, 0, o),
            '\u{a0}' => o.push(0x81),
            '\u{ad}' => o.push(0x82),
            '\u{2011}' => o.push(b'-'),
            c if (c as u32) < 0x20 || ('\u{7f}'..='\u{9f}').contains(&c) || ('\u{300}'..='\u{36F}').contains(&c) => {}
            c => {
                if !put_char(o, c) {
                    let f = fallback(c);
                    if f == "?" {
                        self.lose("characters (written as ?)");
                    }
                    for b in f.chars() {
                        put_char(o, b);
                    }
                }
            }
        }
        1
    }

    /// The number of a note, the page … as it was last shown: `DA/sub`,
    /// the text, `DA/sub+1`.
    fn shown(o: &mut Vec<u8>, sub: u8, nd: &[u8], tail: &[u8], text: &str) {
        vg(o, 0xDA, sub, 3, &[], nd, tail);
        for c in text.chars() {
            put_char(o, c);
        }
        mark(o, 0xDA, sub + 1);
    }

    fn code(&mut self, c: &Code, st: &mut St, depth: u32, o: &mut Vec<u8>) {
        // (the boxes move the counters of their kinds)
        if matches!(c, Code::GBox(_) | Code::BoxNewNum(..)) {
            self.cvals.visit(c);
        }
        match c {
            Code::HRt => {
                o.push(0xCC);
                st.line_tabs = 0;
            }
            // a hard page in text columns ends the column
            Code::HPg => {
                if st.in_table {
                    self.lose("page breaks inside a table");
                } else if st.cols_on {
                    g(o, 0xD0, 7, &[0, 0]);
                } else {
                    o.push(0xC7);
                }
                st.line_tabs = 0;
            }
            Code::Tab => {
                let (kind, dot) = st.stop();
                e0(o, tab_sub(kind) | 1 | if dot { 2 } else { 0 });
            }
            Code::Indent => e0(o, 0x30),
            Code::DblIndent => e0(o, 0x38),
            Code::MarRel => e0(o, 0x00),
            Code::Center => e0(o, 0x40),
            Code::CenterDot => e0(o, 0x42),
            Code::FlushRight => e0(o, 0x80),
            Code::FlushRightDot => e0(o, 0x82),
            Code::HardSpace => o.push(0x81),
            Code::HardHyphen => o.push(b'-'),
            Code::SoftHyphen => o.push(0x82),
            Code::AttrOn(Attr::Hidden) => vg(o, 0xD4, 0x42, 1, &[], &[], &[]),
            Code::AttrOff(Attr::Hidden) => vg(o, 0xD4, 0x43, 1, &[], &[], &[]),
            Code::AttrOn(a) => o.extend_from_slice(&[0xF2, attr_ix(*a).unwrap_or(12), 0xF2]),
            Code::AttrOff(a) => o.extend_from_slice(&[0xF3, attr_ix(*a).unwrap_or(12), 0xF3]),
            // tracked changes: 6.x marks them with redline and strikeout
            Code::RevOn { del, .. } => {
                self.lose("tracked changes (written as redline and strikeout)");
                o.extend_from_slice(&[0xF2, if *del { 13 } else { 10 }, 0xF2]);
            }
            Code::RevOff { del } => o.extend_from_slice(&[0xF3, if *del { 13 } else { 10 }, 0xF3]),
            // typeface (`D4/1A`: the font's packet; the size in effect)
            // and size (`D4/1B`, 1/50 pt)
            Code::Font(f) => {
                let pid = self.font_pid(&f.name);
                let size = le((f.size_cpt / 2).clamp(1, 29999) as i32);
                let old = le((st.font.size_cpt / 2).clamp(1, 29999) as i32);
                vg(o, 0xD4, 0x1A, 0, &[pid], &[old[0], old[1], 0, 0, 0, 0, old[0], old[1]], &[]);
                vg(o, 0xD4, 0x1B, 0, &[pid], &[size[0], size[1], 0, 0, 0, 0, old[0], old[1]], &[]);
                st.font = f.clone();
            }
            Code::LRMargin { left, right } => {
                g(o, 0xD2, 0, &le(*left));
                g(o, 0xD2, 1, &le(*right));
                (st.left, st.right) = (*left, *right);
            }
            Code::TBMargin { top, bottom } => {
                g(o, 0xD1, 0, &le(*top));
                g(o, 0xD1, 1, &le(*bottom));
                (st.top, st.bottom) = (*top, *bottom);
            }
            // 16.16
            Code::LineSpacing(h) => g(o, 0xD3, 1, &(((*h).min(3000) as u64 * 65536 / 100) as u32).to_le_bytes()),
            Code::Just(j) => {
                st.just = *j;
                if !st.in_table {
                    g(o, 0xD3, 5, &[just_code(*j)]);
                    st.wp_just = *j;
                }
            }
            Code::TabSet(t) => {
                g(o, 0xD3, 4, &tab_set(t, st.left));
                st.tabs = t.clone();
            }
            Code::CenterPage => g(o, 0xD1, 4, &[1]),
            Code::Comment(s) => {
                // an empty comment is only a placeholder of ours
                if !s.is_empty() {
                    let els: Vec<El> = crate::comments::rich_els(s);
                    let text = self.nested(&[], &els, depth);
                    let mut d = vec![1, 0];
                    d.extend_from_slice(&text.to_le_bytes());
                    d.push(0);
                    let pid = self.add(0x05, PT_COMMENT, d);
                    vg(o, 0xD4, 0x1D, 0, &[pid], &[], &[]);
                }
            }
            // the date as it shows today stands between the two codes
            Code::DateCode(f) => {
                // its format in front of it, where it is not the one 6.x
                // starts with (and behind one that is not): the new
                // format, then the one before it
                if f != "3 1, 4" || self.date_set {
                    self.date_set = true;
                    let words = |f: &str| {
                        let mut v = if self.german { b"DE".to_vec() } else { b"US".to_vec() };
                        for p in crate::datefmt51::parts(f) {
                            match p {
                                crate::datefmt51::Part::Date(c, pad) => v.extend([crate::datefmt51::code6(c, pad), 0xFA]),
                                crate::datefmt51::Part::Text(c) => {
                                    let w = words(&c.to_string());
                                    v.extend(&w[..w.len() - 2]);
                                }
                            }
                        }
                        v.extend([0, 0]);
                        v
                    };
                    vg(o, 0xD4, 0x22, 0, &[], &words(f), &words("3 1, 4"));
                }
                vg(o, 0xD4, 0x20, 3, &[0], &[], &[]);
                for ch in crate::menus::format_date(f, self.german).chars() {
                    put_char(o, ch);
                }
                mark(o, 0xD4, 0x21);
            }
            Code::Hyphenation(on) => g(o, 0xD3, 6, &[*on as u8]),
            Code::WidowOrphan(on) => g(o, 0xD1, 6, &[*on as u8]),
            // a new page number, and the numbering method where it changes
            Code::PageNumber(n) => self.page_number(*n, false, st, o),
            Code::Fmt(Fmt::PgNumRoman(n)) => self.page_number(*n, true, st, o),
            // position: 0 none, 1–4 top left / centre / right / alternating, 5–8 the same at the bottom
            Code::PageNumberPos(p) => {
                let mut nd = hx("00 00 00 00 00 58 02 00 00 00 58 02 00 00 00 00 00 00 00 64 c8 00");
                nd[7] = (*p).min(8);
                vg(o, 0xD1, 3, 0, &[0], &nd, &[]);
            }
            Code::Suppress(b) => g(o, 0xD1, 2, &[*b]),
            Code::Note { kind, els } => {
                let k = (*kind == NoteKind::End) as usize;
                self.notes[k] += 1;
                let number = self.notes[k].to_string();
                // the text packet starts with the note's style: its number
                let ((in_text, text_hash), (in_note, note_hash)) = (self.note_style(2 * k), self.note_style(2 * k + 1));
                let mut lead = Vec::new();
                let on = [0xDA, if k == 0 { 0x0E } else { 0x10 }];
                if k == 0 {
                    vg(&mut lead, 0xDD, 0x0A, 3, &[in_note], &[note_hash[0], note_hash[1], 0x24], &[]);
                    lead.extend_from_slice(&NOTE_TAB);
                    lead.extend_from_slice(&[0xF2, 5, 0xF2]);
                    Self::shown(&mut lead, on[1], &[0], &[], &number);
                    lead.extend_from_slice(&[0xF3, 5, 0xF3]);
                    vg(&mut lead, 0xDD, 0x0B, 3, &[], &[], &[0xCA]);
                } else {
                    vg(&mut lead, 0xDD, 0x0A, 3, &[in_note], &[note_hash[0], note_hash[1], 0x25], &[]);
                    Self::shown(&mut lead, on[1], &[0], &[], &number);
                    lead.push(b'.');
                    vg(&mut lead, 0xDD, 0x0B, 3, &[], &[], &[2]);
                }
                let text = self.nested(&lead, els, depth);
                // the note, then its number as the text shows it
                vg(o, 0xD7, 2 * k as u8, 3, &[text], &[], &[0; 5]);
                vg(o, 0xDD, 0x0A, 3, &[in_text], &[text_hash[0], text_hash[1], 0x10 + k as u8], &[]);
                o.extend_from_slice(&[0xF2, 5, 0xF2]);
                Self::shown(o, on[1], &[0], &[], &number);
                o.extend_from_slice(&[0xF3, 5, 0xF3]);
                vg(o, 0xDD, 0x0B, 3, &[], &[], &[0]);
                mark(o, 0xD7, 2 * k as u8 + 1);
            }
            // header A, B, footer A, B, watermark A, B: 1 odd pages,
            // 2 even pages, 3 every page; off: no text
            Code::HeadFoot { which, occ, els } => {
                let sub = (*which).min(HF_KINDS as u8 - 1);
                match occ {
                    Occurrence::Discontinue => vg(o, 0xD6, sub, 0, &[0], &[0], &[]),
                    _ => {
                        let text = self.nested(&[], els, depth);
                        vg(o, 0xD6, sub, 0, &[text], &[if *occ == Occurrence::Odd { 1 } else if *occ == Occurrence::Even { 2 } else { 3 }], &hx("00 00 00 00 00 ff ff 00 6a 00 43 5b 3a 3b"));
                    }
                }
            }
            Code::ColDef { kind, cols } => st.coldef = Some((*kind, cols.clone())),
            Code::ColOn => self.columns(st, o),
            // the column break 6.x puts in front of "columns off"
            Code::ColOff => {
                if std::mem::take(&mut st.cols_on) {
                    g(o, 0xD0, 0x1A, &[0, 0]);
                    g(o, 0xD2, 2, &[0; 6]);
                }
            }
            Code::Bookmark(name) => {
                let mut d = if name == "QuickMark" { vec![0xFF, 0xFF, 0x48, 0] } else { vec![0xFF, 0xFF, 0x08, 0] };
                d.extend(words(if name == "QuickMark" { "" } else { name }));
                let pid = self.add(0, PT_BOOKMARK, d);
                vg(o, 0xD4, 0x25, 0, &[pid], &[], &[]);
            }
            // hypertext: the document and the bookmark to jump to; its
            // look (bold, underlined) stands between the codes, as the
            // hypertext style of 6.x puts it there
            Code::Link(target) => {
                let (file, name) = target.rsplit_once('#').unwrap_or((target, ""));
                let file = if file.is_empty() { 0 } else { self.add(0, PT_FILE_NAME, words(file)) };
                let name = if name.is_empty() { 0 } else { self.add(0, PT_BOOKMARK_NAME, words(name)) };
                vg(o, 0xD4, 0x34, 2, &[file, name], &[1], &[]);
                o.extend_from_slice(&[0xF2, 12, 0xF2, 0xF2, 14, 0xF2]);
                mark(o, 0xD4, 0x35);
            }
            Code::LinkEnd => {
                vg(o, 0xD4, 0x36, 2, &[], &[], &[]);
                o.extend_from_slice(&[0xF3, 14, 0xF3, 0xF3, 12, 0xF3]);
                mark(o, 0xD4, 0x37);
            }
            Code::GLine(l) => self.gline(l, st, o),
            Code::GBox(b) => self.gbox(b, depth, o),
            Code::BoxNum => Self::shown(o, 0x02, &[0], &[], "1"),
            Code::Fmt(f) => self.fmt(f, st, depth, o),
            // a cross-reference: the text it shows
            Code::Mark(Mark::Ref { text, .. }) => {
                self.lose("cross-references (written as their text)");
                for ch in text.chars() {
                    put_char(o, ch);
                }
            }
            Code::Mark(_) => self.lose("mark text codes (tables of contents, lists, index)"),
            // merge codes: a command without parameters is one code, the
            // others a pair around their parameters (`merge::to_pairs`);
            // the end names where its command stands in the text
            Code::Merge(n) if n == "\u{2}" => self.lose("merge commands without the end of their parameters"),
            Code::Merge(n) => match n.strip_prefix('\u{1}') {
                Some(name) => match crate::merge::wp6_sub(name) {
                    Some((sub, true)) => {
                        let at = self.mrg_open.pop().unwrap_or(0);
                        vg(o, 0xDE, sub + 1, 1, &[], &[], &at.to_le_bytes());
                    }
                    _ => {}
                },
                None => match crate::merge::wp6_sub(n) {
                    Some((sub, true)) if crate::merge::has_params(n) => {
                        self.mrg_open.push(self.text_base + o.len() as u32);
                        vg(o, 0xDE, sub, 1, &[], &[], &[]);
                    }
                    Some((sub, true)) => {
                        // the 5.1 {KEYBOARD}: KEYBOARD() in 6.x
                        let at = self.text_base + o.len() as u32;
                        vg(o, 0xDE, sub, 1, &[], &[], &[]);
                        vg(o, 0xDE, sub + 1, 1, &[], &[], &at.to_le_bytes());
                    }
                    Some((sub, false)) => vg(o, 0xDE, sub, 0, &[], &[], &[]),
                    None => self.lose("merge commands 6.x does not have"),
                },
            },
            Code::Math(_) | Code::MathOp(_) | Code::MathDef(_) => self.lose("math columns"),
            Code::Outline(_) => self.lose("outline mode"),
            Code::BoxOpt(_) | Code::BoxNewNum(..) => {
                if let Code::BoxOpt(b) = c {
                    self.box_opts[b.kind.idx()] = (**b).clone();
                }
                self.lose("box options and new box numbers")
            }
            Code::Unknown { name, data } => {
                if let (Some(l), true) = (name.strip_prefix("Lang:"), data.is_empty()) {
                    self.fmt(&Fmt::Lang(l.into()), st, depth, o);
                } else if name == crate::notes::NUM_NAME {
                    // (the number of a note: its style puts it at the start)
                } else if crate::wtools::proof_code(name).is_some() {
                    // (Writing Tools, Disable Speller/Grammar: only this program checks by it)
                } else if !name.starts_with('\u{0}') {
                    self.lose("codes of other file formats");
                }
            }
            // styles and paragraph numbers were replaced by what they stand
            // for (`styles::flat_document`); these are leftovers in text fields
            Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_) => self.lose("styles (written as their codes)"),
            Code::ParNum(_) => self.lose("paragraph numbers (written as text)"),
            Code::ParNumDef(_) => self.lose("paragraph number definitions"),
            Code::Formula(_) => self.lose(LOST_FORMULA),
            // a floating cell: 14 bytes, the size of its formula, the
            // formula; its result follows up to `D4/45`
            Code::FltCell(f) => match formula_codes(f, 0, 0) {
                Some(codes) => {
                    let mut nd = vec![0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0];
                    nd.extend_from_slice(&(codes.len() as u16).to_le_bytes());
                    nd.extend(codes);
                    vg(o, 0xD4, 0x44, 0, &[0, 0], &nd, &[]);
                    st.float = true;
                }
                None => self.lose(LOST_FORMULA),
            },
            Code::FltCellEnd => {
                if std::mem::take(&mut st.float) {
                    g(o, 0xD4, 0x45, &[]);
                }
            }
            Code::SsLink { .. } => self.lose("spreadsheet links (the text is kept)"),
            Code::SsLinkEnd => {}
            // table codes outside a table
            Code::TblDef { .. } | Code::Row | Code::Cell | Code::Join { .. } | Code::TblOpt(_) | Code::CellFmt(_) | Code::TblOff | Code::TblName { .. } | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. } => {}
        }
    }

    /// `D8/02` a new page number, `D9/02` the numbering method (0
    /// numbers, 3 lower case roman numerals) where it changes.
    fn page_number(&mut self, n: u32, roman: bool, st: &mut St, o: &mut Vec<u8>) {
        let n = le(n.clamp(1, 32767) as i32);
        g(o, 0xD8, 2, &[1, 0, n[0], n[1]]);
        let m = if roman { 3 } else { 0 };
        if m != st.num_meth[0] {
            g(o, 0xD9, 2, &[0, m]);
            st.roman = roman;
            st.num_meth[0] = m;
        }
    }

    /// `D2/02`: text columns on, with their definition.  Type, the space
    /// between rows (16.16), the number of columns, then column, gutter,
    /// column …: 1 and a width, or 0 and the column's share (/ 65536) of
    /// the room the fixed widths leave.  Columns that fill the room
    /// between the margins are written as shares, as 6.x does it.
    fn columns(&mut self, st: &mut St, o: &mut Vec<u8>) {
        let Some((kind, cols)) = st.coldef.clone().filter(|d| (2..=24).contains(&d.1.len())) else {
            self.lose("text columns without a definition");
            return;
        };
        let n = cols.len();
        // (odd documents hold any numbers: nothing here may overflow)
        let gutters: i32 = (1..n).fold(0i32, |a, k| a.wrapping_add(cols[k].0.wrapping_sub(cols[k - 1].1).max(0)));
        let room = st.page_w.wrapping_sub(st.left).wrapping_sub(st.right).wrapping_sub(gutters);
        let widths: i32 = cols.iter().fold(0i32, |a, c| a.wrapping_add(c.1.wrapping_sub(c.0).max(0)));
        let shares = cols[0].0 == st.left && widths == room && room > 0 && room < 65536;
        let mut nd = vec![
            match kind {
                ColKind::Newspaper => 0,
                ColKind::Balanced => 1,
                ColKind::Parallel => 2,
                ColKind::ParallelProtect => 3,
            },
            0,
            0,
            1,
            0,
            n as u8,
        ];
        for (k, c) in cols.iter().enumerate() {
            if k > 0 {
                nd.push(1);
                nd.extend_from_slice(&le((c.0 - cols[k - 1].1).max(0)));
            }
            let w = (c.1 - c.0).max(0);
            if shares {
                // (rounded up: the reader's division gives the width back)
                nd.push(0);
                nd.extend_from_slice(&le(((w as i64 * 65536 + room as i64 - 1) / room as i64).min(65535) as i32));
            } else {
                nd.push(1);
                nd.extend_from_slice(&le(w));
            }
        }
        if cols[0].0 != st.left {
            self.lose("text columns that do not start at the left margin (moved there)");
        }
        g(o, 0xD2, 2, &nd);
        st.cols_on = true;
    }

    /// `DF/03`: a graphics line.  14 bytes, the size of what follows,
    /// the direction (1 = vertical), how and where it stands across, a
    /// byte, how and where down, thickness, length, space; then the
    /// colour and its percentage.  How: low bits 0 = at a set distance,
    /// 1 = by the bits above (0 left / top, 1 right / bottom, 2 centre,
    /// 3 full), 2 = between columns / on the baseline.
    fn gline(&mut self, l: &crate::gfx::GLine, st: &St, o: &mut Vec<u8>) {
        let (hk, vk): (u8, u8) = if l.vertical {
            (
                match l.halign {
                    0 => 1,
                    1 => 5,
                    // (6.x's Centered as it came, else Between Columns)
                    2 if l.centered => 9,
                    2 => 2,
                    _ => 0x0C,
                },
                match l.valign {
                    0 => 0x0D,
                    1 => 1,
                    2 => 9,
                    3 => 5,
                    _ => 0,
                },
            )
        } else {
            (if l.halign >= 4 { 0x0C } else { l.halign << 2 | 1 }, if l.valign >= 4 { 0 } else { 2 })
        };
        let auto = if l.vertical { st.page_h - st.top - st.bottom } else { st.page_w - st.left - st.right };
        let length = if l.length > 0 { l.length } else { auto };
        let mut nd = vec![0; 14];
        nd.extend_from_slice(&[0x10, 0, l.vertical as u8, hk]);
        nd.extend_from_slice(&le(if hk & 3 == 0 { l.x } else { st.left }));
        nd.extend_from_slice(&[1, vk]);
        nd.extend_from_slice(&le(if vk & 3 == 0 { l.y } else { st.top }));
        nd.extend_from_slice(&le(l.width.clamp(1, 2400)));
        nd.extend_from_slice(&le(length));
        // (the spacing: of a vertical line its distance from the margin; as
        // the real 6.2 writes it, 150 and 0 for a line whose spacing was
        // never set, the distance twice for one that was)
        let (vgap, vgap2) = match (l.vertical, l.space2) {
            (true, Some(g)) => (g.clamp(0, 0xFFFF) as u16, g.clamp(0, 0xFFFF) as u16),
            (true, None) => (150, 0),
            _ => (0, 0),
        };
        nd.extend_from_slice(&[vgap as u8, (vgap >> 8) as u8, vgap2 as u8, (vgap2 >> 8) as u8]);
        // the colour: a byte (1 = the line's own), red, green, blue, percent
        let (own, (r, g, b)) = l.pen.color.map_or((0, (0, 0, 0)), |c| (1, c));
        nd.extend_from_slice(&[5, 0, own, r, g, b, l.gray.min(100)]);
        let line = if l.pen == crate::linefill::Pen::default() { self.line_pid(LineStyle::Single) } else { self.pen_pid(crate::linefill::Pen { color: None, ..l.pen }) };
        if l.space > 0 || (!l.vertical && l.space2.is_some_and(|b| b != l.space)) {
            self.lose("the spacing of graphics lines");
        }
        let extra = self.share(0, PT_LINE_EXTRA, vec![0, 0]);
        vg(o, 0xDF, 3, 0, &[line, extra], &nd, &[]);
    }

    /// One of the program's styles that are an open style with nothing
    /// but the document's initial codes in front: 0xA2 the text of a box,
    /// 0xA3 a caption.  Returns the id and the hash.
    fn text_style(&mut self, number: u8) -> (u16, [u8; 2]) {
        let mut codes = Vec::new();
        vg(&mut codes, 0xDD, 0x0A, 3, &[self.init_style], &[self.init_hash[0], self.init_hash[1], 0x21], &[]);
        vg(&mut codes, 0xDD, 0x0B, 3, &[], &[0], &[0x57]);
        self.system_style(number, [1, 0x33], 0x10, [codes.len(), 0], &codes)
    }

    /// The style of a box number in a caption (`Figure 1`, `Table 1`, `1`,
    /// `1`, `(1)`, bold): its id, its hash, its codes.
    fn number_style(&mut self, kind: usize) -> (u16, [u8; 2], Vec<u8>) {
        let (word, base): (&[u8], u16) = match kind {
            0 => (b"Figure\x80", 0x942),
            1 => (b"Table\x80", 0x442),
            4 => (b"(", 0x3E),
            _ => (b"", 0x10),
        };
        let mut codes = word.to_vec();
        Self::shown(&mut codes, 0x02, &[0], &[], "1");
        if kind == 4 {
            codes.push(b')');
        }
        codes.extend_from_slice(&[0xF3, 12, 0xF3]);
        let all = [vec![0xF2, 12, 0xF2], codes].concat();
        let (pid, hash) = self.system_style(0x92 + kind as u8, [1, 0x13], base, [3, all.len() - 3], &all);
        (pid, hash, all)
    }

    /// The box style packet of a kind of box, as 6.2 has its own styles:
    /// the ids (a counter, here none; for a text box the style of its
    /// text; the caption style, the style of the number, the border, for
    /// a text box the fill), a size, the number of the program's style
    /// (0 figure, -1 table, -2 text, -3 user, -4 equation), position and
    /// size, then contents, caption, border, fill and text flow.
    fn box_style(&mut self, kind: usize) -> u16 {
        let caption = self.text_style(0xA3).0;
        let number = self.number_style(kind).0;
        // the border: a single line; thick lines above and below; none
        let border = match kind {
            0 => self.border_pid(LineStyle::Single),
            1 | 2 => {
                let thick = self.line_pid(LineStyle::Thick).to_le_bytes();
                let d = [vec![2, 0, thick[0], thick[1], thick[0], thick[1]], hx("27 00 04 00 00 01 f7 ff 1f 00 0c 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 64 00 78 00 00 00 00 64")].concat();
                self.share(0x09, PT_BORDER_STYLE, d)
            }
            _ => self.share(0x09, PT_BORDER_STYLE, hx("00 00 27 00 04 00 00 01 00 00 1f 00 00 00 00 00 00 00 00 00 00 00 00 00 c8 00 c8 00 c8 00 c8 00 00 00 00 64 00 78 00 00 00 00 64")),
        };
        let (ids, def) = match kind {
            0 => (vec![0, caption, number, border], "41 00 04 00 00 00 00 00 01 00 01 10 00 00 28 05 00 00 01 02 01 00 00 00 b8 0b 01 3c 0f 05 00 00 00 0a 00 00 07 00 06 43 02 ff ff 00 00 05 00 01 02 00 00 00 05 00 00 02 00 00 00 02 00 00 00 02 00 00 00"),
            1 => (vec![0, caption, number, border], "41 00 04 00 00 00 ff ff 01 00 01 10 00 00 28 05 00 00 01 02 01 00 00 00 b8 0b 01 3c 0f 05 00 00 00 0a 00 00 07 00 06 42 02 ff ff 00 00 05 00 01 02 00 00 00 05 00 00 02 00 00 00 02 00 00 00 02 00 00 00"),
            2 => {
                let (text, fill) = (self.text_style(0xA2).0, self.fill_pid(10));
                (vec![0, text, caption, number, border, fill], "43 00 04 00 00 00 fe ff 01 00 01 10 00 00 28 05 00 00 01 02 01 00 00 00 b8 0b 01 3c 0f 07 00 00 01 0a 02 00 02 00 07 00 06 43 02 ff ff 00 00 05 00 01 02 00 00 00 05 00 01 02 00 00 00 02 00 00 00 02 00 00 00")
            }
            3 => (vec![0, caption, number, border], "41 00 04 00 00 01 fd ff 01 00 01 10 00 00 01 05 00 00 01 02 01 00 00 00 3c 0f 01 3c 0f 05 00 00 00 0a 00 00 07 00 06 43 02 ff ff 00 00 05 00 01 02 00 00 00 05 00 00 02 00 00 00 02 00 00 00 02 00 00 00"),
            _ => (vec![0, caption, number, border], "4d 00 04 00 00 01 fc ff 01 00 01 10 00 00 01 0d 00 00 01 02 01 00 00 00 3c 0f 01 3c 0f 11 00 00 04 0a 0c 00 00 00 00 00 00 00 00 64 00 00 00 00 07 00 06 65 02 55 55 00 00 05 00 01 02 00 00 00 05 00 00 02 00 00 00 02 00 00 00 02 00 00 00"),
        };
        let mut d = vec![ids.len() as u8, 0];
        d.extend(ids.iter().flat_map(|id| id.to_le_bytes()));
        d.extend(hx(def));
        self.share(0x09, PT_BOX_STYLE, d)
    }

    /// The Button Box, Watermark Image Box and Inline Equation Box styles
    /// of the program (-5, -6, -7), as 6.2 writes them: the button with its light and dark lines
    /// (-8, -9), its border (-10) and its grey fill (-10).
    fn box_style_6x(&mut self, name: &str) -> Option<u16> {
        let caption = self.text_style(0xA3).0;
        let (ids, def) = if name == crate::gbox::BUTTON {
            let line = |w: &mut Writer, n: &str, c: &str| w.share(0x09, PT_LINE_STYLE, hx(&format!("00 00 33 00 04 00 00 01 {n} ff 2b 00 00 30 00 03 0b 00 00 10 00 00 00 {c} 64 00 00 0b 00 00 10 00 00 00 {c} 64 00 00 0b 00 00 10 00 00 00 00 00 00 64 00 00")));
            let (light, dark) = (line(self, "f8", "ff ff ff"), line(self, "f7", "7f 7f 7f"));
            let mut b = vec![4, 0];
            b.extend([light, dark, light, dark].iter().flat_map(|id| id.to_le_bytes()));
            b.extend(hx("27 00 04 00 00 01 f6 ff 1f 00 0f 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 64 00 78 00 00 00 00 64"));
            let border = self.share(0x09, PT_BORDER_STYLE, b);
            let fill = self.share(0x09, PT_FILL_STYLE, hx("00 00 16 00 04 00 00 01 f6 ff 0e 00 00 bf bf bf 64 ff ff ff 64 00 02 00 00 00"));
            (vec![caption, border, fill], "41 00 04 00 00 01 fb ff 01 00 00 10 00 00 02 05 00 00 01 02 0d 00 00 00 b0 04 01 58 02 05 00 00 00 0a 00 00 07 00 02 43 02 ff ff 00 00 05 00 01 02 00 00 00 05 00 01 02 00 00 00 02 00 00 00 02 00 00 00")
        } else if name == crate::gbox::INLINE_EQ {
            (vec![caption], "4d 00 04 00 00 01 f9 ff 01 00 00 10 00 00 02 09 00 00 01 02 2d 00 00 01 b0 04 01 2c 01 11 00 00 04 0a 0c 00 00 00 00 00 00 00 00 64 00 00 00 00 07 00 02 63 02 ff ff 00 00 05 00 00 02 00 00 00 05 00 00 02 00 00 00 02 00 00 00 02 00 00 00")
        } else if name == crate::gbox::WATERMARK {
            (vec![caption], "79 00 04 00 00 01 fa ff 01 00 00 10 00 00 00 0d 00 00 01 02 0d 00 00 00 3c 0f 01 3c 0f 3d 00 00 03 0a 38 00 00 00 00 00 00 00 00 00 01 00 00 00 01 00 00 00 00 00 00 00 00 00 00 00 00 00 7f 00 c0 00 00 00 00 00 00 00 00 00 ff ff 00 00 ff ff 00 00 ff ff 00 00 ff ff 00 00 ff ff 07 00 02 43 02 ff ff 00 00 05 00 00 02 00 00 00 05 00 00 02 00 00 00 02 00 00 06 02 00 00 00")
        } else {
            return None;
        };
        let mut d = vec![ids.len() as u8, 0];
        d.extend(ids.iter().flat_map(|id| id.to_le_bytes()));
        d.extend(hx(def));
        Some(self.share(0x09, PT_BOX_STYLE, d))
    }

    /// `DF/00`–`02`: a graphics box at a character, a paragraph, a page.
    /// Ids: the box style, the text of the box (or the name of its
    /// picture), the caption.  Data: 14 bytes, the size of the rest, the
    /// size of what the box changes of its style, a word that says which
    /// pieces `size, data` follow: 0x4000 position and size (all of it:
    /// what it is attached to, across, down, width, height), 0x2000
    /// contents (0 nothing, 1 text, 3 a picture, 4 an equation), 0x1000
    /// caption, 0x0200 text flow (6 = through the box).
    fn gbox(&mut self, b: &crate::gfx::GBox, depth: u32, o: &mut Vec<u8>) {
        use crate::gfx::*;
        let kind = b.kind.idx();
        // (the styles of 6.x as 6.2 has them; the document's own are
        // not written)
        let mut ids = vec![match self.box_style_6x(&b.x.style) {
            Some(id) => id,
            None => {
                if !b.x.style.is_empty() {
                    self.lose("box styles of the document (the box is kept, as a box of its kind)");
                }
                self.box_style(kind)
            }
        }];
        if b.x.deco.is_some() {
            self.lose("borders and fills of single boxes");
        }
        if b.x.counter != 0 || b.x.hoff != 0 || b.x.voff != 0 {
            self.lose("the counter and the position offsets of boxes");
        }
        if b.x.skip != 0 || b.x.cols != (0, 0) {
            self.lose("pages to skip and numbers of columns of page boxes");
        }
        if b.img.bright != 0 || b.img.contrast != 0 || b.img.fill != 0 {
            self.lose("brightness, contrast and fill of pictures");
        }
        let open = |w: &mut Writer, style: u16, hash: [u8; 2], k: u8| {
            let mut lead = Vec::new();
            w.open_style(&mut lead, style, hash, k, 2);
            lead
        };
        let content = match b.contents {
            Contents::Text => {
                let (style, hash) = self.text_style(0xA2);
                let lead = open(self, style, hash, 0x22);
                ids.push(self.nested(&lead, &b.text, depth));
                1
            }
            Contents::Equation => {
                let (style, hash) = self.text_style(0xA2);
                let lead = open(self, style, hash, 0x22);
                let els: Vec<El> = b.equation.chars().map(El::Ch).collect();
                ids.push(self.nested(&lead, &els, depth));
                4
            }
            // the picture itself is not written: the box names its file
            Contents::Image => {
                self.lose("pictures (the box is kept, with the file name)");
                if b.file.trim().is_empty() {
                    0
                } else {
                    ids.push(self.add(0x01, PT_GRAPHICS_NAME, [vec![0, 0, 1, 0], words(b.file.trim())].concat()));
                    3
                }
            }
            Contents::Empty => 0,
        };
        if !b.caption.is_empty() {
            let (style, hash) = self.text_style(0xA3);
            let mut lead = open(self, style, hash, 0x23);
            // the number of the box, in its style
            if b.caption.contains(&El::Code(Code::BoxNum)) {
                let (number, hash, codes) = self.number_style(kind);
                vg(&mut lead, 0xDD, 0x0A, 3, &[number], &[hash[0], hash[1], 0x12], &[]);
                lead.extend(codes);
                vg(&mut lead, 0xDD, 0x0B, 3, &[], &[], &[0]);
            }
            let els: Vec<El> = b.caption.iter().filter(|e| **e != El::Code(Code::BoxNum)).cloned().collect();
            ids.push(self.nested(&lead, &els, depth));
        }
        // how: low bits 0 = at a set distance, else the bits above:
        // 0 left / top, 1 right / bottom, 2 centre, 3 full (baseline)
        let (hk, hv) = match b.hpos {
            HPos::Left => (1, 0),
            HPos::Right => (5, 0),
            HPos::Center => (9, 0),
            HPos::Full => (0x0D, 0),
            HPos::Set(x) => (4, x),
        };
        let (vk, vv) = match (b.anchor, b.vpos) {
            // (6.2 counts to the border)
            (Anchor::Para, VPos::Set(y)) => (1, y + b.room_above(&self.box_opts[b.kind.idx()])),
            (Anchor::Para, _) => (1, 0),
            (Anchor::Page, VPos::Set(y)) => (0, y),
            (_, VPos::Bottom) => (5, 0),
            (_, VPos::Center) => (9, 0),
            (_, VPos::Full | VPos::Baseline) => (0x0D, 0),
            _ => (1, 0),
        };
        let (anchor, sub) = match b.anchor {
            Anchor::Char => (2, 0),
            Anchor::Para => (1, 1),
            Anchor::Page => (0, 2),
        };
        // (0x08: a fixed place on the page, measured from its edges)
        let fixed = b.x.fixed && b.anchor == Anchor::Page;
        let (hk, hv, vk, vv) = match (fixed, b.hpos, b.vpos) {
            (true, HPos::Set(x), VPos::Set(y)) => (4, x, 0, y),
            _ => (hk, hv, vk, vv),
        };
        let mut over = vec![0, 0, 0x12, 0, 0, 0x7C, if fixed { 0x0F } else { 7 }, if fixed { anchor | 8 } else { anchor }, hk];
        over.extend_from_slice(&le(hv));
        over.extend_from_slice(&[1, 2, vk]);
        over.extend_from_slice(&le(vv));
        over.push(b.auto >> 1 & 1);
        over.extend_from_slice(&le(b.width.clamp(60, 60000)));
        over.push(b.auto & 1);
        over.extend_from_slice(&le(b.height.clamp(60, 60000)));
        // content options: the bits that are said and their values
        // (bits 0–1 across: 0 left, 1 right, 2 centre; 2–3 down: 0 top,
        // 1 bottom, 2 centre; 0x10 a picture stretched)
        let (mut cmask, mut cval) = (0u8, 0u8);
        if b.x.ch != 0 {
            (cmask, cval) = (cmask | 3, cval | [0, 0, 2, 1][b.x.ch.min(3) as usize]);
        }
        if b.x.cv != 0 {
            (cmask, cval) = (cmask | 0x0C, cval | [0, 0, 2, 1][b.x.cv.min(3) as usize] << 2);
        }
        if b.x.stretch {
            (cmask, cval) = (cmask | 0x10, cval | 0x10);
        }
        if cmask != 0 {
            over.extend_from_slice(&[5, 0, 0, 0x50, content, cmask, cval]);
        } else {
            over.extend_from_slice(&[3, 0, 0, 0x40, content]);
        }
        let mut flags = 0x6000u16;
        // caption options: flags and offset, kind of width and width
        // (see the reader)
        let cap_more = b.x.cap.map(|c| {
            use crate::gbox::CapW;
            let f = [3u8, 2, 0, 1][c.side.min(3) as usize] | [0u8, 2, 1][c.align.min(2) as usize] << 2 | c.place.min(2) << 4 | if c.offset < 0 { 0x80 } else { 0 };
            let (wk, wv) = match c.width {
                CapW::Auto => (2u8, 0xFFFFu16),
                CapW::Set(v) => (0, v.clamp(0, 60000) as u16),
                CapW::Pct(p) => (1, (p.min(100) as u32 * 65535 / 100) as u16),
            };
            let off = (c.offset.unsigned_abs().min(60000) as u16).to_le_bytes();
            let wv = wv.to_le_bytes();
            [f, off[0], off[1], wk | ((c.rot / 90 % 4) as u8) << 2, wv[0], wv[1]]
        });
        match (b.caption.is_empty(), cap_more) {
            (false, Some(m)) => {
                over.extend_from_slice(&[10, 0, 0, 0xE0, 1, 1]);
                over.extend_from_slice(&m);
                flags |= 0x1000;
            }
            (false, None) => {
                over.extend_from_slice(&[4, 0, 0, 0x80, 1, 1]);
                flags |= 0x1000;
            }
            (true, Some(m)) => {
                over.extend_from_slice(&[8, 0, 0, 0x60]);
                over.extend_from_slice(&m);
                flags |= 0x1000;
            }
            (true, None) => {}
        }
        // text flow: a mask and the bits it changes; the low four the
        // side (1 left, 2 right, 3 neither, 5 both, 6 through), 0x10
        // along the outline of the picture
        use crate::gbox::Flow;
        let side = match b.flow() {
            Flow::Larger => 0,
            Flow::Left => 1,
            Flow::Right => 2,
            Flow::Neither => 3,
            Flow::Both => 5,
            Flow::Through => 6,
        };
        let contour = b.x.contour && b.wrap;
        if side != 0 || contour {
            over.extend_from_slice(&[4, 0, 0, 0x40, if contour { 0xFF } else { 0x0F }, side | if contour { 0x10 } else { 0 }]);
            flags |= 0x0200;
        }
        over[0..2].copy_from_slice(&flags.to_le_bytes());
        let mut nd = vec![0; 14];
        nd.extend_from_slice(&le(over.len() as i32 + 4));
        nd.extend_from_slice(&le(over.len() as i32));
        nd.extend(over);
        nd.extend_from_slice(&[0, 0]);
        vg(o, 0xDF, sub, 0, &ids, &nd, &[]);
    }

    /// `D3/0F` a paragraph border, `D1/10` a page border: the border
    /// style and the fill style; byte 14 of the data = 2 on, 0 off.
    fn border(&mut self, grp: u8, sub: u8, b: &Option<crate::fmt::Border>, o: &mut Vec<u8>) {
        let mut nd = vec![0; 18];
        let ids = match b {
            Some(b) => {
                nd[14] = 2;
                // (a gray fill that is a fill style of the document keeps its name)
                let named = self.fill_defs.iter().find(|x| x.1 == b.deco().fill && x.1 == crate::linefill::Fill::gray(b.fill)).map(|x| x.0.clone());
                match b.deco {
                    None => [self.border_pid(b.line), match &named {
                        Some(n) => self.share(0x09, PT_FILL_STYLE, fill_style_named(b.fill, Some(n))),
                        None => self.fill_pid(b.fill),
                    }],
                    // (linefill.rs: sides of their own, colours, a shadow)
                    Some(d) => {
                        if d.radius > 0 || d.inside != [0; 4] || d.outside != [0; 4] {
                            self.lose("round corners and spacing of borders");
                        }
                        if !d.fill.is_none() && (d.fill.kind != crate::linefill::FillKind::Shade || d.fill.fg.is_some() || d.fill.bg.is_some()) {
                            self.lose("fill patterns, gradients and colours of borders (written as gray)");
                        }
                        [self.deco_pid(d), match &named {
                            Some(n) => self.share(0x09, PT_FILL_STYLE, fill_style_named(b.fill, Some(n))),
                            None => self.fill_pid(b.fill),
                        }]
                    }
                }
            }
            None => [0, 0],
        };
        vg(o, grp, sub, 0, &ids, &nd, &[]);
    }

    /// `D2/03` a column border: as a paragraph border, with a border
    /// style that has a fifth line, the one between the columns.
    fn col_border(&mut self, b: &Option<crate::fmt::ColBorder>, o: &mut Vec<u8>) {
        let mut nd = vec![0; 18];
        let ids = match b {
            Some(c) => {
                nd[14] = 2;
                if c.b.deco.is_some() {
                    self.lose("sides, colours and shadows of column borders (written as one line style)");
                }
                [self.col_border_pid(c), self.fill_pid(c.b.fill)]
            }
            None => [0, 0],
        };
        vg(o, 0xD2, 0x03, 0, &ids, &nd, &[]);
    }

    /// The border style packet of a column border: the lines it has
    /// (left, right, top, bottom, between: the mask behind `1f 00`), as
    /// the program's styles -11 (between only) and -12 (outside and
    /// between); outside only is an ordinary border style.
    fn col_border_pid(&mut self, c: &crate::fmt::ColBorder) -> u16 {
        use crate::fmt::ColSides;
        if c.sides == ColSides::Outside {
            return self.border_pid(c.b.line);
        }
        let line = self.line_pid(c.b.line);
        if line == 0 {
            return 0;
        }
        let (n, number, mask): (u8, i16, u8) = if c.sides == ColSides::Between { (1, -11, 0x10) } else { (5, -12, 0x1F) };
        let mut d = vec![n, 0];
        for _ in 0..n {
            d.extend_from_slice(&line.to_le_bytes());
        }
        d.extend(hx("27 00 04 00 00 01"));
        d.extend_from_slice(&number.to_le_bytes());
        d.extend([0x1F, 0, mask]);
        d.extend(hx("00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 64 00 78 00 00 00 00 64"));
        self.share(0x09, PT_BORDER_STYLE, d)
    }

    /// The numbers of 6.x page numbering, Center Pages and the distance
    /// of headers and footers.
    /// `D8` a new number, `D9` how it is written, `DB` one more, `DC`
    /// one less, `DA` the number in the text: sub 2 the page number, 3
    /// the secondary page number, 4 chapter, 5 volume (`DA`: 4, 6, 8,
    /// 0x0A).  `D1/05` centre the pages from here; `D1/1A`, `D1/1B` the
    /// room below headers, above footers (then what it was before).
    fn numbering62(&mut self, f: &Fmt, st: &mut St, o: &mut Vec<u8>) {
        use crate::fmt::NumOp;
        match f {
            Fmt::PgNum { which, op } => {
                let w = (*which).min(3);
                match op {
                    NumOp::Set(n) => {
                        let n = le((*n).min(32767) as i32);
                        g(o, 0xD8, 2 + w, &[1, 0, n[0], n[1]]);
                    }
                    NumOp::Method(m) => {
                        g(o, 0xD9, 2 + w, &[0, *m as u8]);
                        st.num_meth[w as usize] = *m as u8;
                        if w == 0 {
                            st.roman = *m as u8 == 3;
                        }
                    }
                    NumOp::Inc => g(o, 0xDB, 2 + w, &[0, 1]),
                    NumOp::Dec => g(o, 0xDC, 2 + w, &[0, 1]),
                    NumOp::Disp => Self::shown(o, 0x04 + 2 * w, &[0], &[0, 0], "1"),
                }
            }
            Fmt::CenterPages(on) => g(o, 0xD1, 5, &[*on as u8]),
            Fmt::HfSep { footer, dist } => {
                let k = *footer as usize;
                let (a, b) = (le(*dist), le(st.hf_sep[k]));
                g(o, 0xD1, 0x1A + k as u8, &[a[0], a[1], b[0], b[1]]);
                st.hf_sep[k] = *dist;
            }
            _ => {}
        }
    }

    /// The Shift-F8 Format codes of fmt.rs.
    fn fmt(&mut self, f: &Fmt, st: &mut St, depth: u32, o: &mut Vec<u8>) {
        let chw = |c: char| wp_char(c).map_or([b'.', 0], |(idx, set)| [idx, set]);
        match f {
            // 2.5 to the per cent; left and right are codes of their own
            Fmt::HZone { left, right } => {
                let z = |p: u8| [(p as u32 * 5 / 2).min(255) as u8];
                if *left != st.hzone.0 || *right == st.hzone.1 {
                    g(o, 0xD3, 2, &z(*left));
                }
                if *right != st.hzone.1 {
                    g(o, 0xD3, 3, &z(*right));
                }
                st.hzone = (*left, *right);
            }
            Fmt::LnHeight(h) => g(o, 0xD3, 0, &le(h.unwrap_or(0))),
            // flags: 1 on, 2 restart on each page, 4 count blank lines;
            // the position of the number, the first number, the interval
            Fmt::LnNum(n) => {
                let l = n.clone().unwrap_or_default();
                let mut nd = hx("00 00 00 00 00 58 02 10 00 00 01 00 01 00 00 58 00 00 00 00 00 00 00 64 00");
                nd[7] = 0x10 | n.is_some() as u8 | if l.restart { 2 } else { 0 } | if l.count_blank { 4 } else { 0 };
                nd[8..10].copy_from_slice(&le(l.pos));
                nd[10..12].copy_from_slice(&le(l.start.clamp(1, 32767) as i32));
                nd[12..14].copy_from_slice(&le(l.every.clamp(1, 999) as i32));
                vg(o, 0xD3, 0x12, 0, &[0], &nd, &[]);
            }
            Fmt::Force { odd } => g(o, 0xD3, 0x13, &[if *odd { 1 } else { 2 }]),
            Fmt::PgNumRoman(n) => self.page_number(*n, true, st, o),
            // the page number, as it was last shown
            // the text of the format, each number as `DA/04` (06, 08, 0A)
            Fmt::InsertPgNum(style) => {
                mark(o, 0xD4, 0x40);
                let style = if style.is_empty() { "\u{2}" } else { style.as_str() };
                for c in style.chars() {
                    match crate::fmt::NUM_CHAR.iter().position(|x| *x == c) {
                        Some(k) => Self::shown(o, 0x04 + 2 * k as u8, &[0], &[0, 0], "1"),
                        None => {
                            put_char(o, c);
                        }
                    }
                }
                mark(o, 0xD4, 0x41);
            }
            // height at 3, width at 5, the name of the form at 10
            Fmt::Paper(p) => {
                if p.labels.is_some() {
                    self.lose("labels (the paper size is kept)");
                }
                paper(p.w, p.h, &p.ty, o);
                (st.page_w, st.page_h) = (p.w, p.h);
            }
            Fmt::CndlEop(n) => g(o, 0xD4, 0x1F, &[(*n).clamp(1, 255) as u8]),
            // a byte: 0 from the cursor (negative: left / up), 1 from the
            // edge of the paper; the distance
            Fmt::Adv(a, v) => {
                let (sub, how, v) = match a {
                    Adv::Up => (5, 0, -*v),
                    Adv::Down => (5, 0, *v),
                    Adv::ToLine => (5, 1, *v),
                    Adv::Left => (4, 0, -*v),
                    Adv::Right => (4, 0, *v),
                    Adv::ToPos => (4, 1, *v),
                };
                let d = (v.clamp(-32768, 32767) as i16).to_le_bytes();
                g(o, 0xD4, sub, &[how, d[0], d[1]]);
            }
            // decimal / align character and thousands separator are
            // codes of their own
            Fmt::DecAlign { dec, thou } => {
                if *dec != st.dec.0 || *thou == st.dec.1 {
                    g(o, 0xD4, 0, &chw(*dec));
                }
                if *thou != st.dec.1 {
                    g(o, 0xD4, 1, &chw(*thou));
                }
                st.dec = (*dec, *thou);
            }
            Fmt::Lang(l) => {
                let b: Vec<u8> = l.bytes().filter(u8::is_ascii_alphabetic).map(|b| b.to_ascii_uppercase()).take(2).collect();
                if b.len() == 2 {
                    g(o, 0xD4, 0x1C, &b);
                }
            }
            Fmt::Ovrstk(s) => {
                // character words; an attribute code is a word of set
                // 0xFC: 0x66 + its number turns it on, 0x76 + it off
                let mut w = vec![];
                for i in crate::ovrstk::items(s) {
                    match i {
                        crate::ovrstk::Item::Ch(c) => {
                            let t = words(&spacing(c).unwrap_or(c).to_string());
                            w.extend_from_slice(&t[..t.len() - 2]);
                        }
                        crate::ovrstk::Item::On(a) => w.extend(attr_ix(a).map(|n| [0x66 + n, 0xFC]).into_iter().flatten()),
                        crate::ovrstk::Item::Off(a) => w.extend(attr_ix(a).map(|n| [0x76 + n, 0xFC]).into_iter().flatten()),
                    }
                }
                w.extend_from_slice(&[0, 0]);
                g(o, 0xD4, 0x29, &w)
            }
            Fmt::ParaBorder(b) => self.border(0xD3, 0x0F, b, o),
            Fmt::PageBorder(b) => self.border(0xD1, 0x10, b, o),
            Fmt::ColBorder(b) => self.col_border(b, o),
            Fmt::HardTab(k) => {
                st.line_tabs += 1;
                e0(o, tab_sub(*k));
            }
            Fmt::DecTab => {
                st.line_tabs += 1;
                e0(o, 0xD0);
            }
            // the definition (the number of characters in a byte, 0 = the
            // first word; the height in lines as 8.8; how far it stands out into
            // the margin as a fraction of 65536; bit 8 at 25: the text is
            // not kept clear of it), then the start of the dropped
            // characters; their end follows them
            Fmt::DropCap { lines, margin } => {
                let opt = st.drop_opt.clone().unwrap_or_default();
                let mut nd = hx("01 00 00 00 00 00 00 00 00 00 00 00 64 00 00 03 00 00 00 00 00 00 00 00 00 00 02 00 00 00");
                nd[0] = opt.chars;
                nd[15] = (*lines).clamp(2, 9);
                let out: u16 = if *margin || opt.pct >= 100 { 0xFFFF } else { (opt.pct as u32 * 65536 / 100) as u16 };
                nd[23..25].copy_from_slice(&out.to_le_bytes());
                if !opt.wrap {
                    nd[25] |= 8;
                }
                // (at 1 the attributes of the cap that are set, at 3 their
                // values: a bit for each attribute number of 6.x)
                let bits = opt.attrs.iter().filter_map(attr_ix).filter(|n| *n < 16).fold(0u16, |m, n| m | 1 << n);
                nd[1..3].copy_from_slice(&bits.to_le_bytes());
                nd[3..5].copy_from_slice(&bits.to_le_bytes());
                if !opt.font.is_empty() {
                    self.lose("the font of a drop cap");
                }
                if opt.shift != 0 {
                    self.lose("the shift of the text beside a drop cap");
                }
                vg(o, 0xD3, 0x17, 0, &[0, 0, 0], &nd, &[]);
                g(o, 0xE2, 5, &[0, 0, 0, 0]);
                st.drop = Some(opt.chars as usize);
            }
            // (written with the [Drop Cap] it belongs to)
            Fmt::DropCapOpt(o) => st.drop_opt = Some((**o).clone()),
            Fmt::Subdivide(s) => {
                let (c, r) = s.unwrap_or((1, 1));
                g(o, 0xD1, 0x14, &[c.clamp(1, 32) as u8, r.clamp(1, 32) as u8]);
            }
            // the codes are the text of a packet
            Fmt::Delay(n, els) => {
                let mut inner = self.base.clone();
                let body = self.stream(els, &mut inner, depth + 1);
                let text = self.text_pid(&body);
                let n = le((*n).clamp(1, 999) as i32);
                vg(o, 0xD1, 0x15, 0, &[text], &[0xFF, 0xFF, n[0], n[1]], &[]);
            }
            Fmt::Duplex(k) => g(o, 0xD1, 0x13, &[(*k).min(2)]),
            Fmt::CancelHyph | Fmt::ISRt | Fmt::Nop => {}
            // paragraph margins (`D3/0C`, `0D`), first line indent (`0B`)
            // and paragraph spacing (`0A`, lines as 16.16)
            Fmt::ParaLeft(v) => g(o, 0xD3, 0x0C, &(*v).clamp(-32000, 32000).to_le_bytes()[..2]),
            Fmt::ParaRight(v) => g(o, 0xD3, 0x0D, &(*v).clamp(-32000, 32000).to_le_bytes()[..2]),
            Fmt::FirstIndent(v) => g(o, 0xD3, 0x0B, &(*v).clamp(-32000, 32000).to_le_bytes()[..2]),
            Fmt::ParaSpacing(s) => g(o, 0xD3, 0x0A, &(((*s).min(3000) as u64 * 65536 / 100) as u32).to_le_bytes()),
            // the end of centering/alignment the user put in
            Fmt::EndCenter => o.push(0x89),
            // the dot leader: its character and the spaces between two
            Fmt::DotLeader { ch, spaces } => {
                let c = chw(*ch);
                g(o, 0xD4, 0x1E, &[c[0], c[1], *spaces]);
            }
            Fmt::NumForm { .. } => self.lose("number forms (lining, old style, proportional and tabular figures)"),
            Fmt::JustLim { .. } | Fmt::WrdLtr { .. } | Fmt::Kern(_) | Fmt::LeadingAdj { .. } => self.lose("word and letter spacing, kerning, leading and justification limits"),
            // `D1/18`: the format is a packet of character words, the
            // numbers `F920`–`F923`
            Fmt::PgNumStyle(s) => {
                let mut d = vec![];
                for c in s.chars() {
                    match (crate::fmt::NUM_CHAR.iter().position(|x| *x == c), wp_char(c)) {
                        (Some(k), _) => d.extend_from_slice(&[0x20 + k as u8, 0xF9]),
                        (None, Some((idx, set))) => d.extend_from_slice(&[idx, set]),
                        _ => {}
                    }
                }
                d.extend_from_slice(&[0, 0]);
                let pid = self.share(0, 0x62, d);
                vg(o, 0xD1, 0x18, 0, &[pid], &[], &[0, 0]);
            }
            Fmt::PgNum { .. } | Fmt::CenterPages(_) | Fmt::HfSep { .. } => self.numbering62(f, st, o),
            Fmt::BlockPro(_) => self.lose("block protect"),
            Fmt::PtrCmnd(_) => self.lose("printer commands"),
            Fmt::Bline(_) => self.lose("baseline placement"),
            Fmt::Undrln { .. } => self.lose("underline spaces and tabs"),
            Fmt::BrdrOpt(_) => self.lose("border options"),
            Fmt::Binding(_) => self.lose("binding width"),
            Fmt::Color(..) => self.lose("print colour"),
            Fmt::NoteNum { .. } | Fmt::NoteOpt(_) | Fmt::EndPlace => self.lose("note numbering, options and endnote placement"),
            // POSTNET bar code: the kind (0), the number of digits + 5, its
            // width (280 a digit + 360) and the height of a tall bar (152),
            // the digits and a 0; behind them where it stood in the line
            Fmt::BarCode(d) => {
                let digits: Vec<u8> = d.bytes().filter(u8::is_ascii_digit).take(11).collect();
                let n = digits.len() as u16;
                let mut nd = vec![0u8];
                nd.extend_from_slice(&(n + 5).to_le_bytes());
                nd.extend_from_slice(&(280 * n + 360).to_le_bytes());
                nd.extend_from_slice(&[0x98, 0]);
                nd.extend_from_slice(&digits);
                nd.push(0);
                vg(o, 0xD4, 0x30, 0, &[], &nd, &[0xB0, 0x04]);
            }
            // counters: the packet of the counter, then D8 set (one level,
            // which one from 0, the value), D9 method (level, method), DB
            // raise, DC lower (level), each with the five values (methods)
            // before it behind the data; DA/00 … DA/01 around the number
            // as it shows
            Fmt::Counter { name, level, op } => {
                use crate::counters::CountOp;
                let Some(pid) = self.counter_pid(name) else {
                    if let Some(t) = self.cvals.visit(&Code::Fmt(f.clone())) {
                        t.chars().for_each(|c| {
                            put_char(o, c);
                        });
                    }
                    return self.lose("counters of the boxes (written as the numbers they show)");
                };
                let lv = level.clamp(&1, &(crate::counters::MAX_LEVELS as u8)) - 1;
                let before: Vec<(u32, u8)> = (1..=5).map(|l| self.cvals.get(name, l)).collect();
                let shown = self.cvals.visit(&Code::Fmt(f.clone()));
                let mut values = vec![5u8];
                before.iter().for_each(|b| values.extend_from_slice(&(b.0.min(0xFFFF) as u16).to_le_bytes()));
                match op {
                    CountOp::Set(v) => {
                        let v = ((*v).min(0xFFFF) as u16).to_le_bytes();
                        vg(o, 0xD8, 0, 0, &[pid], &[1, lv, v[0], v[1]], &values)
                    }
                    CountOp::Inc => vg(o, 0xDB, 0, 0, &[pid], &[lv], &values),
                    CountOp::Dec => vg(o, 0xDC, 0, 0, &[pid], &[lv], &values),
                    CountOp::Method(m) => {
                        let mut methods = vec![5u8];
                        methods.extend(before.iter().map(|b| b.1));
                        vg(o, 0xD9, 0, 0, &[pid], &[lv, (*m).min(4)], &methods)
                    }
                    CountOp::Disp => {
                        vg(o, 0xDA, 0, 3, &[pid], &[lv], &[]);
                        shown.unwrap_or_default().chars().for_each(|c| {
                            put_char(o, c);
                        });
                        mark(o, 0xDA, 1);
                    }
                }
            }
            // the file name (1: with its path): D4/2E … D4/2F around the
            // name as it shows; the packet it names holds a 2
            Fmt::FileName { path } => {
                let pid = self.share(0, PT_FILE_CODE, vec![2]);
                vg(o, 0xD4, 0x2E, 3, &[pid], &[*path as u8], &[]);
                crate::counters::file_text_of(&self.file_path, *path).chars().for_each(|c| {
                    put_char(o, c);
                });
                mark(o, 0xD4, 0x2F);
            }
        }
    }

    /// A whole table, `[Tbl Def]` to `[Tbl Off]`; returns the index behind
    /// it.  `D4/2A` the definition (ids: a packet of two bytes, the border
    /// style, the line style of the cells, the name), a `D4/2C` for every
    /// column, `D4/2B`; then a `D0/0B` for every row and a `D0/0A` (or
    /// the byte 0xC6) for every further cell, with the tagged pieces
    /// 0x80 row, 0x84 format, 0x85 join, 0x88 number type, 0x89 number,
    /// 0x8B sides without a line, and the ids of the line styles top,
    /// left, bottom, right and of the fill; 0xBF ends the table.
    ///
    /// Lines: the table of 6.x has a double border and single lines, as
    /// ours.  A line that differs is stated by both cells it runs between;
    /// if one of them lies on the edge of the table, the table is written
    /// without a border and every outer cell states its outer side.
    fn table(&mut self, els: &[El], def: usize, st: &mut St, depth: u32, o: &mut Vec<u8>) -> usize {
        use crate::tables::Slot;
        let Some(t) = crate::tables::parse(els, def) else { return def + 1 };
        let next = if matches!(els.get(t.off), Some(El::Code(Code::TblOff))) { t.off + 1 } else { t.off };
        let n = t.cols.len().min(64);
        if n == 0 || t.rows.is_empty() {
            return next;
        }
        if t.rows.iter().any(|r| r.len() > n) {
            self.lose("table columns beyond the 64th");
        }
        let opt = crate::tables::opt_at(els, def);
        let slots = t.slots(els);
        let look = crate::fmt_build::table_look(els, &t);
        let nrows = t.rows.len();
        // attributes and decimal alignment of cells and columns, fixed
        // widths, the format of the rows
        use crate::tables::tblx;
        let fx = tblx::Info::of(els, &t);
        let attr_word = |bits: u32| Attr::ALL.into_iter().filter(|a| bits & a.bit() != 0).filter_map(attr_ix).fold(0u16, |m, k| m | 1 << k);
        if fx.looks.iter().flatten().any(|l| *l != tblx::LookX::default()) {
            self.lose("colours of table lines and fills, line and fill styles of the document's own (the nearest line and a grey shading are written)");
        }
        // the codes at the start of a cell
        let lead = |r: usize, c: usize| {
            let (a, b) = t.cell_range(els, r, c);
            let n = els[a..b].iter().take_while(|e| matches!(e, El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::TblOpt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. } | Code::TblName { .. } | Code::Formula(_) | Code::Just(_)))).count();
            (a, a + n, b)
        };
        let first = (0..t.rows[0].len().min(n)).map(|c| lead(0, c)).collect::<Vec<_>>();
        let codes_of = |c: usize| first.get(c).map_or(&els[0..0], |x| &els[x.0..x.1]);
        let num_of = |c: usize, scope: NumScope| codes_of(c).iter().find_map(|e| if let El::Code(Code::NumType { scope: s, fmt }) = e { (*s == scope).then_some(*fmt) } else { None });
        let table_num = num_of(0, NumScope::Table);
        let name = codes_of(0).iter().find_map(|e| if let El::Code(Code::TblName { name, cols: 0, rows: 0 }) = e { Some(name.clone()) } else { None });
        if els[def..next].iter().any(|e| matches!(e, El::Code(Code::TblName { cols, rows, .. }) if (*cols, *rows) != (0, 0))) {
            self.lose("names of table cells");
        }

        // does every outer side show the double line of the border?
        let outer_plain = (0..nrows).all(|r| look.cells[r].first().is_none_or(|x| x.lines[0] == LineStyle::Double) && look.cells[r].last().is_none_or(|x| x.lines[1] == LineStyle::Double))
            && look.cells[0].iter().all(|x| x.lines[2] == LineStyle::Double)
            && look.cells[nrows - 1].iter().all(|x| x.lines[3] == LineStyle::Double);
        let ncols = look.cells.iter().map(|r| r.len()).max().unwrap_or(n);

        // [Tbl Def]
        self.tables += 1;
        let letter = |k: usize| if k <= 26 { ((b'A' + k as u8 - 1) as char).to_string() } else { format!("{}{}", (b'A' + ((k - 1) / 26 - 1).min(25) as u8) as char, (b'A' + ((k - 1) % 26) as u8) as char) };
        let mut name_pk = vec![0, 0, 0, 0];
        name_pk.extend(words(&name.unwrap_or_else(|| format!("Table_{}", letter(self.tables)))));
        let size = (name_pk.len() as u16).to_le_bytes();
        name_pk[0..2].copy_from_slice(&size);
        let extra = self.add(0, PT_TABLE_EXTRA, vec![0, 0]);
        // default line, border and fill of the whole table (tbllook.rs):
        // the border style and line style of the definition, a gray
        // fill behind them
        let tx = fx.table;
        let border = match tx.border {
            Some(d) if outer_plain => self.deco_pid(d),
            _ if outer_plain => self.border_pid(LineStyle::Double),
            _ => 0,
        };
        let single = match tx.line {
            Some(p) => self.pen_pid(p),
            None => self.line_pid(LineStyle::Single),
        };
        let tfill = match tx.fill() {
            Some(f) if f.kind == crate::linefill::FillKind::Shade && f.fg.is_none() && f.bg.is_none() => self.fill_pid(f.pct),
            Some(_) => {
                self.lose("fill patterns, gradients and colours of a whole table");
                0
            }
            None => 0,
        };
        if tx.border.is_some_and(|d| d.radius > 0 || (d.shadow.dir != 0 && d.shadow.width > 0)) {
            self.lose("round corners and shadow of a table border");
        }
        let name_pid = self.add(0, PT_TABLE_NAME, name_pk);
        let (pos, dist) = match opt.pos {
            TblPos::Left => (0, 0),
            TblPos::Right => (1, 0),
            TblPos::Center => (2, 0),
            TblPos::Full => (3, 0),
            TblPos::Set(x) => (4, x),
        };
        let d = le(dist);
        let def_ids: Vec<u16> = if tfill != 0 { vec![extra, border, single, name_pid, tfill] } else { vec![extra, border, single, name_pid] };
        vg(o, 0xD4, 0x2A, 3, &def_ids, &[0, pos, d[0], d[1], 0, 0, 0, 0x64, 2, 0, 0, 0], &[]);
        // a number type: digits and options, kind and options, where the
        // currency symbol stands
        let num = |f: Option<CellNum>| match f {
            Some(f) if f.kind != NumKind::General => {
                let plain = matches!(f.kind, NumKind::Date | NumKind::Text);
                let neg = match f.neg {
                    NegStyle::Minus => 0,
                    NegStyle::Paren => 0x40,
                    NegStyle::CrDr => 0x80,
                };
                let b0 = if plain { 0 } else { f.digits.min(15) | if f.commas { 0x10 } else { 0 } | if f.round { 0x20 } else { 0 } | neg };
                [b0, 0x80 | f.kind as u8 | if f.cur_on && !plain { 0x20 } else { 0 }, if f.cur_align && !plain { 0x80 } else { 0 }]
            }
            _ => [0, 0, 0],
        };
        for c in 0..n {
            // flag 1: fixed width; width, margins, attributes; the
            // justification (5 decimal align) with the digits behind the
            // decimal point, or 8 and the distance from the right edge
            let cx = fx.col(c);
            let mut nd = vec![cx.fixed as u8];
            nd.extend_from_slice(&le(t.cols[c].max(1)));
            nd.extend_from_slice(&le(opt.pad[0]));
            nd.extend_from_slice(&le(opt.pad[1]));
            nd.extend_from_slice(&attr_word(cx.attrs).to_le_bytes());
            let j = if cx.dec { 5 } else { 0 };
            match cx.pos {
                tblx::DecPos::Digits(n) => nd.extend_from_slice(&[0, 0, n.clamp(1, 15) << 4 | j, 0, 0]),
                tblx::DecPos::Dist(d) => {
                    let d = le(d.clamp(0, 30000));
                    nd.extend_from_slice(&[0, 0, 0x28 | j, d[0], d[1]]);
                }
            }
            nd.extend_from_slice(&num(num_of(c, NumScope::Column).or(table_num)));
            g(o, 0xD4, 0x2C, &nd);
        }
        mark(o, 0xD4, 0x2B);

        // the line a side shows where 6.x would draw another one: both
        // cells along it say so
        let stated = |r: usize, c: usize, cols: usize, rows: usize| {
            let a = look.area(r, c, cols, rows);
            let edge = [c == 0, c + cols >= ncols, r == 0, r + rows >= nrows];
            let mut out = [None; 4];
            // (a joined cell has one line along a side: where the cells
            // beside it differ, they say what theirs is)
            let at = |r: usize, c: usize, k: usize| look.cells.get(r).and_then(|row| row.get(c)).map_or(a.lines[k], |x| x.lines[k]);
            let even = [(r..r + rows).all(|rr| at(rr, c, 0) == a.lines[0]), (r..r + rows).all(|rr| at(rr, c + cols - 1, 1) == a.lines[1]), (c..c + cols).all(|cc| at(r, cc, 2) == a.lines[2]), (c..c + cols).all(|cc| at(r + rows - 1, cc, 3) == a.lines[3])];
            for k in 0..4 {
                let usual = if edge[k] && outer_plain { LineStyle::Double } else { LineStyle::Single };
                if a.lines[k] != usual && even[k] {
                    out[k] = Some(a.lines[k]);
                }
            }
            (out, a.shade)
        };
        let pre_just = st.just;
        st.in_table = true;
        for r in 0..nrows {
            for c in 0..n.min(t.rows[r].len()) {
                let (cs, rs, hidden) = match slots[r][c] {
                    Slot::Anchor { cols, rows } => (cols, rows, None),
                    Slot::Covered { r: ar, c: ac } => (if let Slot::Anchor { cols, .. } = slots[ar][ac] { cols } else { 1 }, 1, Some(ac)),
                    Slot::Normal => (1, 1, None),
                };
                let (a, body, b) = lead(r, c);
                let mut opts = CellOpt::default();
                let (mut own_num, mut value, mut formula) = (None, None, None);
                for e in &els[a..body] {
                    match e {
                        El::Code(Code::Just(j)) => st.just = *j,
                        El::Code(Code::CellOpt(x)) => opts = *x,
                        El::Code(Code::NumType { scope: NumScope::Cell, fmt }) => own_num = Some(*fmt),
                        El::Code(Code::NumVal { val, .. }) => value = val.trim().parse::<f64>().ok().filter(|x| x.is_finite()),
                        El::Code(Code::Formula(f)) => {
                            formula = formula_codes(f, r as i32, c as i32);
                            if formula.is_none() {
                                self.lose(LOST_FORMULA);
                            }
                        }
                        _ => {}
                    }
                }
                // under a joined cell: the cells beside its first column
                // are not in the file
                if hidden.is_some_and(|ac| ac != c) {
                    continue;
                }
                let mut tags = vec![0, 0];
                if c == 0 {
                    // the row: 1 one line of text, 2 fixed height, 4 header
                    // row, the height; the margins above and below the text
                    let rx = fx.row(r);
                    let h = le(rx.height.unwrap_or(0).clamp(0, 30000));
                    let m = rx.mar.unwrap_or([opt.pad[2], opt.pad[3]]);
                    let (mt, mb) = (le(m[0].clamp(0, 30000)), le(m[1].clamp(0, 30000)));
                    tags.extend_from_slice(&[0x80, rx.single as u8 | if rx.height.is_some() { 2 } else { 0 } | if r < opt.header_rows as usize { 4 } else { 0 }, h[0], h[1], 0x80, 0x82, mt[0], mt[1], 0x82, 0x83, mb[0], mb[1], 0x83]);
                }
                let mut ids = vec![];
                if hidden.is_some() {
                    tags.extend_from_slice(&[0x85, 0x80 | cs.min(63) as u8, 1, 0x85]);
                } else {
                    // format: 2 = own justification, 0x80 locked, 0x40 ignored; vertical alignment
                    // (1 = attributes of its own; a decimal aligned cell: justification 5)
                    let (cx, colx) = (fx.cell(r, c), fx.col(c));
                    let dec = fx.dec(r, c).is_some();
                    let own_just = if dec { !colx.dec } else { st.just != Justify::Left || colx.dec };
                    let flags = if own_just { 2 } else { 0 } | if cx.attrs.is_some() { 1 } else { 0 } | if opts.lock { 0x80 } else { 0 } | if opts.ignore { 0x40 } else { 0 };
                    let aw = attr_word(cx.attrs.unwrap_or(0)).to_le_bytes();
                    let valign = match opts.valign {
                        VAlign::Top => 0,
                        VAlign::Bottom => 1,
                        VAlign::Center => 2,
                    };
                    if flags != 0 || valign != 0 {
                        tags.extend_from_slice(&[0x84, flags, if dec { 5 } else { just_code(st.just) }, valign, aw[0], aw[1], 0, 0, 0x84]);
                    }
                    if cs * rs > 1 {
                        tags.extend_from_slice(&[0x85, cs.min(63) as u8, rs.min(255) as u8, 0x85]);
                    }
                    if let Some(f) = own_num {
                        let x = num(Some(f));
                        tags.extend_from_slice(&[0x88, x[0], x[1], x[2], 1, 0x88]);
                    }
                    // the formula (two sizes, the codes, a size), and the
                    // number the cell shows
                    if let Some(f) = formula.filter(|f| f.len() < 4000) {
                        let size = ((f.len() + 8) as u16).to_le_bytes();
                        tags.extend_from_slice(&[0x81, size[0], size[1]]);
                        tags.extend_from_slice(&(f.len() as u16).to_le_bytes());
                        tags.extend(f);
                        tags.extend_from_slice(&[size[0], size[1], 0x81]);
                        let shown: String = els[body..b].iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).filter(|ch| ch.is_ascii_digit() || matches!(ch, '.' | '-')).collect();
                        value = value.or(shown.parse::<f64>().ok().filter(|x| x.is_finite()));
                    }
                    if let Some(x) = value {
                        tags.push(0x89);
                        tags.extend_from_slice(&x.to_le_bytes());
                        tags.extend_from_slice(&[0, 0x89]);
                    }
                    let (lines, shade) = stated(r, c, cs, rs);
                    let none = (0..4).filter(|k| lines[*k] == Some(LineStyle::None)).fold(0u8, |m, k| m | 1 << k);
                    if none != 0 {
                        tags.extend_from_slice(&[0x8B, none, 0x8B]);
                    }
                    // ids: top, left, bottom, right, fill
                    for k in [2, 0, 3, 1] {
                        ids.push(lines[k].map_or(0, |l| self.line_pid(l)));
                    }
                    ids.push(if shade { self.fill_pid(opt.gray.max(1)) } else { 0 });
                    while ids.last() == Some(&0) {
                        ids.pop();
                    }
                }
                if c == 0 {
                    vg(o, 0xD0, 0x0B, 0, &ids, &tags, &[]);
                } else if tags.len() > 2 || !ids.is_empty() {
                    vg(o, 0xD0, 0x0A, 0, &ids, &tags, &[]);
                } else {
                    o.push(0xC6);
                }
                st.line_tabs = 0;
                o.extend(self.stream(&els[body..b], st, depth));
            }
        }
        o.push(0xBF);
        st.in_table = false;
        st.line_tabs = 0;
        // the text goes on as it was justified before the table; a
        // justification set in the cells stays on behind it in ours
        st.wp_just = pre_just;
        if st.just != pre_just && !matches!(els.get(next), Some(El::Code(Code::Just(_)))) {
            g(o, 0xD3, 5, &[just_code(st.just)]);
            st.wp_just = st.just;
        }
        next
    }
}

const LOST_FORMULA: &str = "formulas 6.x does not have (the result is kept)";

/// A formula as the codes of 6.x, for the cell in row `r`, column `c`
/// (see the reader's `formula_text`): the codes stand in the order the
/// formula is written in, cells are counted from the formula's own cell.
/// 6.x calculates powers first, then `* /`, then `+ -`: parentheses are
/// written wherever the formula groups its operators otherwise.  `None`:
/// 6.x has no such formula (a function it lacks, the remainder operator,
/// the `+ = *` of 5.1 for subtotal, total and grand total).
fn formula_codes(text: &str, r: i32, c: i32) -> Option<Vec<u8>> {
    use crate::formula::Ex;
    // row and column of `A1`
    fn cell(name: &str) -> Option<(i32, i32)> {
        let letters = name.chars().take_while(|ch| ch.is_ascii_alphabetic()).count();
        if letters == 0 || letters > 2 || letters == name.len() || !name[letters..].chars().all(|ch| ch.is_ascii_digit()) {
            return None;
        }
        let col = name[..letters].chars().fold(0, |n, ch| n * 26 + (ch.to_ascii_uppercase() as i32 - 'A' as i32 + 1)) - 1;
        let row = name[letters..].parse::<i32>().ok().filter(|n| (1..=32000).contains(n))? - 1;
        Some((row, col))
    }
    fn rank(e: &Ex) -> u8 {
        match e {
            Ex::Bin("&" | "|", ..) => 1,
            Ex::Bin("+" | "-", ..) => 3,
            Ex::Bin("*" | "/", ..) => 4,
            Ex::Bin("^", ..) => 5,
            Ex::Bin(..) => 2,
            _ => 9,
        }
    }
    struct Ctx(i32, i32, u32);
    impl Ctx {
        fn at(&self, name: &str, o: &mut Vec<u8>) -> Option<()> {
            let (row, col) = cell(name)?;
            o.extend_from_slice(&((row - self.0) as i16).to_le_bytes());
            o.extend_from_slice(&((col - self.1) as i16).to_le_bytes());
            Some(())
        }
        fn put(&mut self, e: &Ex, paren: bool, o: &mut Vec<u8>) -> Option<()> {
            self.2 += 1;
            if self.2 > 2000 {
                return None;
            }
            if paren {
                o.push(0x17);
            }
            match e {
                Ex::Num(x) => {
                    let typed = crate::formula::exact(*x);
                    o.push(0x1E);
                    o.extend_from_slice(&x.to_le_bytes());
                    o.extend_from_slice(&(typed.len() as u16).to_le_bytes());
                    o.extend(typed.bytes());
                }
                Ex::Str(s) => {
                    if !s.chars().all(|ch| (' '..='~').contains(&ch) && ch != '"') || s.len() > 250 {
                        return None;
                    }
                    o.push(0x09);
                    o.extend_from_slice(&(s.len() as u16).to_le_bytes());
                    o.extend(s.bytes());
                }
                Ex::Ref(name) => {
                    if cell(name).is_some() {
                        o.push(0x40);
                        self.at(name, o)?;
                    } else {
                        if name.is_empty() || name.len() > 60 || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.')) {
                            return None;
                        }
                        o.push(0x0A);
                        o.extend_from_slice(&(2 * name.len() as u16).to_le_bytes());
                        o.extend(name.bytes().flat_map(|b| [b.to_ascii_lowercase(), 0]));
                    }
                }
                Ex::Range(a, b) => {
                    o.push(0x30);
                    self.at(a, o)?;
                    self.at(b, o)?;
                }
                Ex::Un('%', x) => {
                    self.put(x, rank(x) < 9 || matches!(**x, Ex::Un('-' | '!', _)), o)?;
                    o.push(0x06);
                }
                Ex::Un(sign, x) => {
                    o.push(if *sign == '-' { 0x05 } else { 0x10 });
                    self.put(x, rank(x) < 9, o)?;
                }
                Ex::Bin(op, a, b) => {
                    let code: &[u8] = match *op {
                        "+" => &[1],
                        "-" => &[2],
                        "*" => &[3],
                        "/" => &[4],
                        "^" => &[0x0B],
                        "&" => &[0x11],
                        "|" => &[0x12],
                        "=" => &[0x15, 1],
                        "<>" => &[0x15, 2],
                        ">" => &[0x15, 3],
                        ">=" => &[0x15, 4],
                        "<" => &[0x15, 5],
                        "<=" => &[0x15, 6],
                        _ => return None,
                    };
                    self.put(a, rank(a) < rank(e), o)?;
                    o.extend_from_slice(code);
                    self.put(b, rank(b) <= rank(e), o)?;
                }
                Ex::Call(name, args) => {
                    let id = crate::fmt_wp6::FUNCTIONS.iter().find(|f| f.1 == name.as_str())?.0;
                    if id > 0xFF {
                        o.push((id >> 8) as u8);
                    }
                    o.push(id as u8);
                    for (k, a) in args.iter().enumerate() {
                        if k > 0 {
                            o.push(0x16);
                        }
                        self.put(a, false, o)?;
                    }
                    o.push(0x18);
                }
            }
            if paren {
                o.push(0x18);
            }
            Some(())
        }
    }
    let e = crate::formula::parse(text)?;
    let mut o = Vec::new();
    Ctx(r, c, 0).put(&e, false, &mut o)?;
    Some(o)
}

/// `D1/11`: paper size.  Three bytes, the height, the width, a byte, the
/// orientation, the size of the name, the name of the form (82 bytes).
fn paper(w: i32, h: i32, ty: &str, o: &mut Vec<u8>) {
    let name = if ty.trim().is_empty() || ty == "Standard" {
        let size = match (w.min(h), w.max(h)) {
            (10200, 13200) => "Letter",
            (10200, 16800) => "Legal",
            (9921, 14031) => "A4",
            _ => "Paper",
        };
        format!("{size} ({})", if w > h { "Landscape" } else { "Portrait" })
    } else {
        ty.trim().to_string()
    };
    let mut wd = words(&name.chars().take(35).collect::<String>());
    let mut nd = vec![0, 0, 0];
    nd.extend_from_slice(&le(h));
    nd.extend_from_slice(&le(w));
    nd.extend_from_slice(&[1, (w > h) as u8, (wd.len() / 2) as u8]);
    wd.resize(72, 0);
    nd.extend(wd);
    g(o, 0xD1, 0x11, &nd);
}

/// The summary packet: records of a size, a tag, four bytes and the text
/// as character words; the first one the date the document was made.
fn summary(s: &Summary) -> Vec<u8> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let (y, m, d) = crate::filelist::civil_from_days(now.div_euclid(86400));
    let secs = now.rem_euclid(86400);
    let mut p = vec![0x12, 0, 0x0E, 0, 4, 0, 0, 0];
    p.extend_from_slice(&(y as u16).to_le_bytes());
    p.extend_from_slice(&[m as u8, d as u8, (secs / 3600) as u8, (secs % 3600 / 60) as u8, 0, 0, 0, 0]);
    for (tag, text) in [(0x11u8, &s.descriptive_name), (0x12, &s.doc_type), (0x05, &s.author), (0x30, &s.typist), (0x2E, &s.subject), (0x02, &s.account), (0x1A, &s.keywords), (0x01, &s.comments)] {
        if text.trim().is_empty() {
            continue;
        }
        let w = words(&text.chars().take(2000).collect::<String>());
        p.extend_from_slice(&((8 + w.len()) as u16).to_le_bytes());
        p.extend_from_slice(&[tag, 0, 1, 0, 0, 0]);
        p.extend(w);
    }
    p
}

// ------------------------------------------------------------------ entry

/// The document as a WordPerfect 6.x file.
pub fn write(doc: &Document) -> Vec<u8> {
    made(doc, false).0
}

/// The file, and what could not be written into it (`merge codes ×3` …).
pub fn report(doc: &Document) -> (Vec<u8>, Vec<String>) {
    made(doc, true)
}

/// `report`; without `trial` the boxes of 5.1 are not looked at.
fn made(doc: &Document, trial: bool) -> (Vec<u8>, Vec<String>) {
    // (6.x has no [Ftn Opt] at a place of the text that its notes take
    // their formatting from: it goes into the notes, as for Word)
    let noted = crate::notes::for_export(doc);
    let doc = noted.as_ref().unwrap_or(doc);
    // styles and paragraph numbers as the codes and text they stand for
    let flat = crate::styles::flat_document(doc);
    let els = flat.as_ref().map_or(&doc.els, |d| &d.els);
    // merge commands as 6.x holds them: a pair around the parameters
    let paired = crate::merge::to_pairs(els);
    let els = paired.as_ref().unwrap_or(els);
    let i = &doc.init;
    let mut w = Writer { pk: vec![], lost: BTreeMap::new(), box_opts: std::array::from_fn(|k| crate::gfx::BoxOpts::default_for(crate::gfx::BoxKind::from_idx(k))), notes: [0; 2], tables: 0, init_style: 0, init_hash: [2, 0], text_base: 0, date_set: false, german: crate::datefmt51::german(doc), note_styles: [(0, [0; 2]); 4], base: St::wp_default(i), mrg_open: vec![], line_defs: doc.line_defs.clone(), deco_defs: doc.deco_defs.clone(), fill_defs: doc.fill_defs.clone(), cvals: crate::counters::Values::new(doc), counter_pids: vec![], file_path: doc.file_path.clone() };
    if flat.is_some() {
        w.lose("styles and paragraph numbers (written as their codes and text)");
    }
    if doc.password.as_deref().is_some_and(|p| !p.is_empty()) {
        w.lose("the password (the file is not protected)");
    }
    if trial && crate::gbox::five_moves(doc, els) {
        w.lose("the place of boxes of 5.1 or of the text beside them (in a .wpd file they follow the rules of its boxes)");
    }
    // the initial font, the style of the initial codes, the document format
    let font = w.font_pid(&i.font.name);
    let size = le((i.font.size_cpt / 2).clamp(1, 29999) as i32);
    w.add(0x09, PT_INITIAL_FONT, vec![1, 0, font as u8, (font >> 8) as u8, size[0], size[1]]);
    // The text starts with the style of the initial codes.  What the
    // initial format differs in from 6.x's own stands in that style, as
    // 6.x keeps a document's initial codes: the paper size first (in the
    // text it would start a new page, also for every record of a merge),
    // then margins, justification, line spacing and tabs.  The document's
    // own initial codes follow at the top of the text.
    let mut st = St::wp_default(i);
    let mut body = Vec::new();
    let is_paper = |e: &El| matches!(e, El::Code(Code::Fmt(Fmt::Paper(_))));
    let mut top: Vec<El> = Vec::new();
    let mut init = Vec::new();
    if (i.page_width, i.page_height) != (10200, 13200) && !doc.initial_codes.iter().chain(els.iter().take_while(|e| !e.is_char())).any(is_paper) {
        paper(i.page_width, i.page_height, "", &mut init);
    }
    if (i.left, i.right) != (st.left, st.right) {
        top.push(El::Code(Code::LRMargin { left: i.left, right: i.right }));
    }
    if (i.top, i.bottom) != (st.top, st.bottom) {
        top.push(El::Code(Code::TBMargin { top: i.top, bottom: i.bottom }));
    }
    if i.justify != st.just {
        top.push(El::Code(Code::Just(i.justify)));
    }
    if i.line_spacing != 100 {
        top.push(El::Code(Code::LineSpacing(i.line_spacing)));
    }
    if i.tabs != st.tabs {
        top.push(El::Code(Code::TabSet(i.tabs.clone())));
    }
    if !doc.initial_codes.is_empty() {
        w.lose("document initial codes (written as codes at the top of the text)");
    }
    init.extend(w.stream(&top, &mut st, 0));
    (w.init_style, w.init_hash) = if init.is_empty() { w.system_style(0xA1, [1, 0x13], 2, [0, 0], &[]) } else { w.system_style(0xA1, [1, 0x12], 2, [init.len(), 0], &init) };
    // the redline method (0x04 left, 0x02 right, both alternating) and character
    let (rn, rset) = unicode_to_wp(doc.opts.redline_char).map(|(set, n)| (n as u8, set)).unwrap_or((0x7C, 0));
    w.add(0x08, PT_DOC_FORMAT, vec![0x08 | [0, 4, 6, 2][doc.opts.redline.min(3) as usize], 0x23, rn, rset, 0x78, 0, 1, 2, 1, 0, 0, 0, 0, 0, 0, 0]);
    // what the file is for a merge (the real program asks when the packet is missing)
    if let Some(k) = [1u8, 4, 2].get(doc.opts.merge_kind.wrapping_sub(1) as usize) {
        w.add(0x08, PT_MERGE_KIND, vec![*k, 0]);
    }
    let s = &doc.summary;
    if [&s.descriptive_name, &s.subject, &s.author, &s.typist, &s.comments, &s.doc_type, &s.account, &s.keywords].iter().any(|t| !t.trim().is_empty()) {
        w.add(0x08, PT_SUMMARY, summary(s));
    }

    let (init_style, init_hash) = (w.init_style, w.init_hash);
    vg(&mut body, 0xDD, 0x0A, 3, &[init_style], &[init_hash[0], init_hash[1], 0x21], &[]);
    body.extend(init);
    vg(&mut body, 0xDD, 0x0B, 3, &[], &[], &[0x57]);
    w.base = st.clone();
    w.text_base = body.len() as u32;
    let first = w.border_styles_first();
    body.extend(w.stream(&doc.initial_codes, &mut st, 0));
    w.text_base = body.len() as u32;
    body.extend(w.stream(els, &mut st, 0));
    w.unused_border_styles(&first);

    // header, index (its first entry is its own header), packets, text
    let count = w.pk.len() + 1;
    let mut at = 16 + 14 * count;
    let mut file = vec![0xFF, b'W', b'P', b'C', 0, 0, 0, 0, 1, 0x0A, 2, 1, 0, 0, 0, 0];
    file.extend_from_slice(&[2, 0]);
    file.extend_from_slice(&(count as u16).to_le_bytes());
    file.extend_from_slice(&[0; 10]);
    for p in &w.pk {
        file.extend_from_slice(&[p.flags, p.ty]);
        file.extend_from_slice(&p.uses.to_le_bytes());
        file.extend_from_slice(&[0, 0]);
        file.extend_from_slice(&(p.data.len() as u32).to_le_bytes());
        file.extend_from_slice(&(at as u32).to_le_bytes());
        at += p.data.len();
    }
    for p in &w.pk {
        file.extend_from_slice(&p.data);
    }
    let start = file.len() as u32;
    file[4..8].copy_from_slice(&start.to_le_bytes());
    file.extend(body);
    (file, w.lost.iter().map(|(k, n)| if *n > 1 { format!("{k} \u{d7}{n}") } else { k.to_string() }).collect())
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fmt_wp6::read;

    fn c(x: Code) -> El {
        El::Code(x)
    }

    fn text(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }

    /// A document on Letter paper, left justified (as 6.x starts one).
    fn doc(els: Vec<El>) -> Document {
        let mut d = Document::new();
        (d.init.page_width, d.init.page_height, d.init.justify) = (10200, 13200, Justify::Left);
        d.els = els;
        d
    }

    fn back(d: &Document) -> Document {
        read(&write(d)).expect("our own file reads")
    }

    fn same(d: &Document) {
        let b = back(d);
        for (k, (x, y)) in b.els.iter().zip(&d.els).enumerate() {
            assert_eq!(x, y, "element {k}\n{:?}\n{:?}", &b.els[k.saturating_sub(4)..(k + 3).min(b.els.len())], &d.els[k.saturating_sub(4)..(k + 3).min(d.els.len())]);
        }
        assert_eq!(b.els.len(), d.els.len());
    }

    #[test]
    fn header_and_prefix() {
        let f = write(&doc(text("Hi")));
        assert_eq!(f[..4], [0xFF, b'W', b'P', b'C']);
        assert_eq!(f[8..16], [1, 0x0A, 2, 1, 0, 0, 0, 0]);
        let body = u32::from_le_bytes([f[4], f[5], f[6], f[7]]) as usize;
        assert!(f.ends_with(b"Hi") && body < f.len() - 2);
        // the index: its header, then one entry for every packet
        assert_eq!(f[16..18], [2, 0]);
        let count = u16::from_le_bytes([f[18], f[19]]) as usize;
        let mut types = vec![];
        let mut end = 16 + 14 * count;
        for k in 1..count {
            let e = &f[16 + 14 * k..30 + 14 * k];
            let (size, off) = (u32::from_le_bytes([e[6], e[7], e[8], e[9]]) as usize, u32::from_le_bytes([e[10], e[11], e[12], e[13]]) as usize);
            assert_eq!(off, end, "packet {k} follows the one before");
            end = off + size;
            types.push((e[1], e[0]));
        }
        assert_eq!(end, body);
        assert_eq!(types, [(PT_FONT, 0), (PT_INITIAL_FONT, 9), (PT_STYLE, 0x0B), (PT_DOC_FORMAT, 8)]);
        // the text: the style of the initial codes, the paper size, the text
        assert_eq!(f[body..body + 2], [0xDD, 0x0A]);
        assert_eq!(crate::fileio::sniff(&f), crate::fileio::Kind::Wp6);
        let d = read(&f).unwrap();
        assert_eq!(d.init.font, FontSpec::default_font());
        assert_eq!((d.init.page_width, d.init.page_height), (10200, 13200));
        assert_eq!(d.els, text("Hi"));
    }

    fn para(s: &str) -> Vec<El> {
        [text(s), vec![c(Code::HRt)]].concat()
    }

    /// Text with accents, attributes, tabs and line format.
    fn rich() -> Document {
        let tabs = TabSet { stops: vec![TabStop { pos: 600, kind: TabKind::Left, dot_leader: false }, TabStop { pos: 2400, kind: TabKind::Decimal, dot_leader: true }, TabStop { pos: 4800, kind: TabKind::Right, dot_leader: false }], relative: true };
        let mut els = para("Grüße à Çé ñ Ω Привет “x” a-b, a long paragraph that has to wrap around at the right margin when the real program formats it again, because no soft returns are written into the file at all.");
        els.extend([c(Code::AttrOn(Attr::Bold))]);
        els.extend(text("bold"));
        els.extend([c(Code::AttrOff(Attr::Bold)), El::Ch(' '), c(Code::AttrOn(Attr::Italic))]);
        els.extend(text("italic"));
        els.extend([c(Code::AttrOff(Attr::Italic)), El::Ch(' '), c(Code::AttrOn(Attr::Underline))]);
        els.extend(text("und"));
        els.extend([c(Code::AttrOff(Attr::Underline)), El::Ch(' '), c(Code::AttrOn(Attr::Hidden))]);
        els.extend(text("hidden"));
        els.extend([c(Code::AttrOff(Attr::Hidden)), c(Code::HardSpace), c(Code::SoftHyphen), c(Code::HRt)]);
        els.extend([c(Code::Tab)]);
        els.extend(text("tab"));
        els.extend([c(Code::HRt), c(Code::Indent)]);
        els.extend(text("indent"));
        els.extend([c(Code::HRt), c(Code::DblIndent)]);
        els.extend(text("double indent"));
        els.extend([c(Code::HRt), c(Code::Center)]);
        els.extend(text("centre"));
        els.extend([c(Code::FlushRight)]);
        els.extend(text("right"));
        els.extend([c(Code::HRt), c(Code::MarRel)]);
        els.extend(text("release"));
        els.extend([c(Code::HRt), c(Code::Fmt(Fmt::HardTab(TabKind::Center)))]);
        els.extend(text("hard centre tab"));
        els.extend([c(Code::HRt), c(Code::LRMargin { left: 1800, right: 900 }), c(Code::TBMargin { top: 900, bottom: 600 }), c(Code::LineSpacing(150)), c(Code::TabSet(tabs)), c(Code::Just(Justify::Full))]);
        els.extend(text("margins, spacing 1.5, full"));
        els.extend([c(Code::Tab)]);
        els.extend(text("2.50"));
        els.extend([c(Code::Tab)]);
        els.extend(text("right"));
        els.extend([c(Code::HRt), c(Code::Just(Justify::Center)), c(Code::Font(FontSpec { name: "Arial".into(), size_cpt: 1400 }))]);
        els.extend(text("Arial 14 centred"));
        els.extend([c(Code::HRt), c(Code::Just(Justify::Right))]);
        els.extend(text("right"));
        doc(els)
    }

    /// Page format, headers, notes, comments, bookmarks, hypertext.
    fn pages() -> Document {
        let mut els = vec![
            c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: [vec![c(Code::Center)], text("Head page \u{2}")].concat() }),
            c(Code::HeadFoot { which: 3, occ: Occurrence::Even, els: text("Foot B") }),
            c(Code::HeadFoot { which: 4, occ: Occurrence::Every, els: text("WATERMARK") }),
            c(Code::PageNumberPos(6)),
        ];
        els.extend(text("Text"));
        els.push(c(Code::Note { kind: NoteKind::Foot, els: [text("Foot note "), vec![c(Code::AttrOn(Attr::Underline))], text("one"), vec![c(Code::AttrOff(Attr::Underline))]].concat() }));
        els.extend(text(" and more"));
        els.push(c(Code::Note { kind: NoteKind::End, els: text("End note") }));
        els.extend([c(Code::HRt), c(Code::Comment("A comment\nin two lines".into())), c(Code::Bookmark("markone".into()))]);
        els.extend(text("marked, "));
        els.push(c(Code::Link("#markone".into())));
        els.extend(text("jump"));
        els.push(c(Code::LinkEnd));
        els.extend(text(", date "));
        els.push(c(Code::DateCode("3 1, 4".into())));
        els.extend(text(", page "));
        els.push(c(Code::Fmt(Fmt::InsertPgNum("\u{2}".into()))));
        els.extend([c(Code::HPg), c(Code::PageNumber(7)), c(Code::Suppress(4)), c(Code::CenterPage), c(Code::WidowOrphan(true)), c(Code::Hyphenation(true))]);
        els.extend(para("Page seven"));
        els.extend([c(Code::Fmt(Fmt::Adv(Adv::Down, 600))), c(Code::Fmt(Fmt::Lang("DE".into()))), c(Code::Fmt(Fmt::CndlEop(4))), c(Code::Fmt(Fmt::LnHeight(Some(300)))), c(Code::Fmt(Fmt::Ovrstk("o/".into())))]);
        els.extend(para(" advance, language, cond. eop, line height, overstrike"));
        els.extend([c(Code::Fmt(Fmt::LnHeight(None))), c(Code::Fmt(Fmt::LnNum(Some(crate::fmt::LineNum::default())))), c(Code::Fmt(Fmt::Force { odd: true })), c(Code::Fmt(Fmt::PgNumRoman(3)))]);
        els.extend(para("line numbering, forced odd page iii"));
        els.extend([c(Code::Fmt(Fmt::DropCap { lines: 3, margin: false }))]);
        els.extend(para("Drop cap paragraph that goes on for a while so the big letter has lines to stand beside, two or three of them."));
        els.extend([c(Code::Fmt(Fmt::ParaBorder(Some(crate::fmt::Border { line: LineStyle::Double, fill: 20, deco: None }))))]);
        els.extend(para("Paragraph border double, fill 20%"));
        els.extend([c(Code::Fmt(Fmt::ParaBorder(None))), c(Code::Fmt(Fmt::PageBorder(Some(crate::fmt::Border { line: LineStyle::Single, fill: 0, deco: None })))), c(Code::GLine(crate::gfx::GLine::new(false, 0)))]);
        els.extend(para("page border, horizontal line"));
        els.extend([c(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] }), c(Code::ColOn)]);
        els.extend(text("column one"));
        els.push(c(Code::HPg));
        els.extend(text("column two"));
        els.extend([c(Code::ColOff)]);
        els.extend(text("after columns"));
        let mut d = doc(els);
        (d.init.top, d.init.bottom) = (600, 1500);
        d.summary = Summary { descriptive_name: "A name".into(), subject: "Subject".into(), author: "Author".into(), typist: "T".into(), comments: "Abstract".into(), ..Summary::default() };
        d
    }

    /// A table with joined cells, cell justification, lines and shading.
    fn table() -> Document {
        use LineStyle as L;
        let mut els = para("before");
        els.extend([c(Code::TblDef { cols: vec![1800, 2400, 3000] }), c(Code::TblOpt(TblOpt { pos: TblPos::Center, header_rows: 1, gray: 20, ..Default::default() }))]);
        els.extend([c(Code::Row), c(Code::Cell), c(Code::Join { cols: 2, rows: 1 }), c(Code::Just(Justify::Center)), c(Code::AttrOn(Attr::Bold))]);
        els.extend(text("Head"));
        els.extend([c(Code::AttrOff(Attr::Bold)), c(Code::Cell), c(Code::Cell), c(Code::CellFmt(CellFmt { lines: [None, None, Some(L::Dashed), None], shade: true })), c(Code::Just(Justify::Left))]);
        els.extend(text("C1"));
        els.extend([c(Code::Row), c(Code::Cell), c(Code::Join { cols: 1, rows: 2 })]);
        els.extend(text("A2"));
        els.extend([c(Code::HRt)]);
        els.extend(text("two"));
        els.extend([c(Code::Cell), c(Code::CellFmt(CellFmt { lines: [Some(L::Thick), None, None, Some(L::Double)], shade: false })), c(Code::Just(Justify::Right))]);
        els.extend(text("3.50"));
        els.extend([c(Code::Cell), c(Code::Just(Justify::Left))]);
        els.extend(text("C2"));
        els.extend([c(Code::Row), c(Code::Cell), c(Code::Cell)]);
        els.extend(text("B3"));
        els.extend([c(Code::Cell), c(Code::CellFmt(CellFmt { lines: [Some(L::None), None, Some(L::Dotted), None], shade: false }))]);
        els.extend(text("C3"));
        els.extend([c(Code::TblOff)]);
        els.extend(text("after"));
        doc(els)
    }

    /// Graphics boxes and lines.
    fn boxes() -> Document {
        use crate::gfx::*;
        let mut els = para("Boxes");
        let mut t = GBox::new(BoxKind::Text);
        t.text = [text("Text in a box"), vec![c(Code::HRt)], text("second line")].concat();
        t.caption = [vec![c(Code::BoxNum)], text(" a caption")].concat();
        (t.width, t.hpos) = (3000, HPos::Right);
        els.push(c(Code::GBox(Box::new(t))));
        els.extend(para("A paragraph beside the text box, long enough to wrap around the box a few times so the flow of the text shows in the real program."));
        let mut f = GBox::new(BoxKind::Figure);
        (f.anchor, f.hpos, f.vpos, f.width, f.height, f.auto) = (Anchor::Page, HPos::Set(2400), VPos::Set(7200), 2400, 1800, 0);
        (f.contents, f.file) = (Contents::Image, "MOUSE.WPG".into());
        els.push(c(Code::GBox(Box::new(f))));
        els.extend(para("figure on the page"));
        let mut u = GBox::new(BoxKind::User);
        (u.anchor, u.vpos, u.width, u.height, u.auto, u.wrap) = (Anchor::Char, VPos::Baseline, 600, 600, 0, false);
        els.push(c(Code::GBox(Box::new(u))));
        els.extend(para(" user box at a character"));
        let mut e = GBox::new(BoxKind::Equation);
        e.equation = "x = {a+b} over 2".into();
        els.push(c(Code::GBox(Box::new(e))));
        els.extend(para("equation"));
        let mut v = GLine::new(true, 2400);
        (v.halign, v.x, v.valign, v.y, v.width, v.gray) = (3, 3600, 4, 9600, 60, 50);
        els.push(c(Code::GLine(v)));
        els.extend(text("vertical line"));
        doc(els)
    }

    /// The page and line format codes not in the other samples.
    fn more() -> Document {
        let mut els = para("More codes");
        els.extend([c(Code::Fmt(Fmt::Delay(2, vec![c(Code::LRMargin { left: 2400, right: 1200 })]))), c(Code::Fmt(Fmt::Duplex(1))), c(Code::Fmt(Fmt::Subdivide(Some((2, 1)))))]);
        els.extend(para("delay 2 pages, double-sided, subdivided 2 x 1"));
        els.extend([c(Code::Fmt(Fmt::DecAlign { dec: ',', thou: '.' })), c(Code::Fmt(Fmt::HZone { left: 12, right: 6 })), c(Code::Bookmark("QuickMark".into()))]);
        els.extend(text("decimal comma, zone, quickmark "));
        els.push(c(Code::Link("C:\\DOCS\\OTHER.WPD#there".into())));
        els.extend(text("other file"));
        els.extend([c(Code::LinkEnd), c(Code::HRt), c(Code::Fmt(Fmt::HardTab(TabKind::Left))), El::Ch('a'), c(Code::Fmt(Fmt::HardTab(TabKind::Right))), El::Ch('b'), c(Code::Fmt(Fmt::HardTab(TabKind::Decimal)))]);
        els.extend(para("1,5"));
        els.extend([c(Code::Fmt(Fmt::Subdivide(None))), c(Code::Font(FontSpec { name: "Times New Roman".into(), size_cpt: 900 })), c(Code::AttrOn(Attr::SmallCaps))]);
        els.extend(text("Times 9 small caps"));
        els.extend([c(Code::AttrOff(Attr::SmallCaps)), El::Ch('.'), c(Code::HRt), c(Code::ColDef { kind: ColKind::ParallelProtect, cols: vec![(1200, 3600), (4200, 9000)] }), c(Code::ColOn)]);
        els.extend(text("parallel left"));
        els.push(c(Code::HPg));
        els.extend(text("parallel right"));
        els.extend([c(Code::ColOff), c(Code::HRt), c(Code::TblDef { cols: vec![1500, 1500] }), c(Code::TblOpt(TblOpt { pos: TblPos::Set(3000), header_rows: 1, ..Default::default() })), c(Code::Row), c(Code::Cell)]);
        els.extend(text("set at 2.5 inches"));
        els.extend([c(Code::Cell), c(Code::CellFmt(CellFmt { lines: [None, Some(LineStyle::ExtraThick), None, None], shade: false }))]);
        els.extend(text("b"));
        els.extend([c(Code::TblOff), c(Code::Fmt(Fmt::Paper(crate::fmt::Paper { w: 13200, h: 10200, ty: "Standard".into(), labels: None })))]);
        els.extend(text("landscape"));
        doc(els)
    }

    #[test]
    fn more_format_codes_come_back() {
        let d = more();
        assert!(report(&d).1.is_empty());
        let b = back(&d);
        let paper = |e: &El| matches!(e, El::Code(Code::Fmt(Fmt::Paper(p))) if (p.w, p.h) == (13200, 10200));
        assert!(b.els.iter().any(paper));
        let strip = |d: &Document| d.els.iter().filter(|e| !paper(e) && !matches!(e, El::Code(Code::CellFmt(_)))).cloned().collect::<Vec<El>>();
        assert_eq!(strip(&b), strip(&d));
        assert_eq!(tables_of(&b)[0].1, tables_of(&d)[0].1);
    }

    #[test]
    fn text_and_line_format_come_back() {
        same(&rich());
    }

    #[test]
    fn page_format_notes_and_marks_come_back() {
        let d = pages();
        same(&d);
        let b = back(&d);
        assert_eq!((b.init.top, b.init.bottom, b.init.left, b.init.right), (600, 1500, 1200, 1200));
        let s = &b.summary;
        assert_eq!((s.descriptive_name.as_str(), s.subject.as_str(), s.author.as_str(), s.typist.as_str(), s.comments.as_str()), ("A name", "Subject", "Author", "T", "Abstract"));
    }

    /// The table of a document: its text with the structure codes, and
    /// the lines and shading every cell shows.
    fn tables_of(d: &Document) -> Vec<(String, Vec<Vec<crate::fmt_build::CellLook>>, TblOpt)> {
        let mut out = vec![];
        for (k, e) in d.els.iter().enumerate() {
            if matches!(e, El::Code(Code::TblDef { .. })) {
                let t = crate::tables::parse(&d.els, k).unwrap();
                let els: Vec<El> = d.els[k..=t.off].iter().filter(|e| !matches!(e, El::Code(Code::CellFmt(_)))).cloned().collect();
                out.push((format!("{els:?}"), crate::fmt_build::table_look(&d.els, &t).cells, crate::tables::opt_at(&d.els, k)));
            }
        }
        out
    }

    #[test]
    fn table_comes_back() {
        let d = table();
        let b = back(&d);
        let (x, y) = (tables_of(&b), tables_of(&d));
        assert_eq!(x[0].0, y[0].0);
        assert_eq!(x[0].1, y[0].1);
        assert_eq!(x[0].2, y[0].2);
        assert_eq!(b.plain_text(0, 9999), d.plain_text(0, 9999));
    }

    #[test]
    fn boxes_and_lines_come_back() {
        use crate::gfx::*;
        let d = boxes();
        let (bytes, lost) = report(&d);
        assert_eq!(lost, ["pictures (the box is kept, with the file name)"]);
        let b = read(&bytes).unwrap();
        let of = |d: &Document| d.els.iter().filter_map(|e| if let El::Code(Code::GBox(g)) = e { Some((**g).clone()) } else { None }).collect::<Vec<GBox>>();
        let (x, y) = (of(&b), of(&d));
        assert_eq!(x.len(), 4);
        for (g, w) in x.iter().zip(&y) {
            assert_eq!((g.kind, g.contents, g.anchor, g.hpos, g.vpos, g.width, g.auto, g.wrap), (w.kind, w.contents, w.anchor, w.hpos, w.vpos, w.width, w.auto, w.wrap));
            assert_eq!((&g.text, &g.caption, &g.equation, &g.file), (&w.text, &w.caption, &w.equation, &w.file));
            if w.auto & 1 == 0 {
                assert_eq!(g.height, w.height);
            }
        }
        let lines = |d: &Document| d.els.iter().filter(|e| matches!(e, El::Code(Code::GLine(_)))).cloned().collect::<Vec<El>>();
        assert_eq!(lines(&b), lines(&d));
        assert_eq!(b.plain_text(0, 9999), d.plain_text(0, 9999));
    }

    /// Number types, a typed number, cell options, formulas, the name of
    /// the table, a floating cell.
    fn sheet() -> Document {
        let num = |scope, kind| c(Code::NumType { scope, fmt: CellNum::of(kind) });
        let mut els = para("x");
        els.extend([c(Code::TblDef { cols: vec![2000, 2000, 2000] }), c(Code::Row), c(Code::Cell), c(Code::TblName { name: "Budget".into(), cols: 0, rows: 0 }), num(NumScope::Cell, NumKind::Integer)]);
        els.extend(text("7"));
        els.extend([c(Code::Cell), num(NumScope::Column, NumKind::Fixed)]);
        els.extend(text("b"));
        els.extend([c(Code::Cell), num(NumScope::Cell, NumKind::Currency), c(Code::NumVal { val: "12".into(), shown: "$12.00".into() })]);
        els.extend(text("$12.00"));
        els.extend([c(Code::Row), c(Code::Cell), c(Code::CellOpt(CellOpt { lock: true, ignore: false, valign: VAlign::Center }))]);
        els.extend(text("c"));
        els.extend([c(Code::Cell), c(Code::Formula("A1+(B1*2)".into()))]);
        els.extend(text("7.00"));
        els.extend([c(Code::Cell), c(Code::Formula("SUM(A1:A2)<=-C1%".into()))]);
        els.extend(text("0"));
        els.extend([c(Code::TblOff)]);
        els.extend(text("float "));
        els.push(c(Code::FltCell("BUDGET.A1*2".into())));
        els.extend(text("14"));
        els.push(c(Code::FltCellEnd));
        els.extend(text(" after"));
        doc(els)
    }

    #[test]
    fn number_types_formulas_and_cell_options_come_back() {
        let d = sheet();
        assert!(report(&d).1.is_empty());
        same(&d);
        // the order of 6.x: parentheses where ours groups otherwise
        crate::formula::set_normal_order(false);
        let f = |text: &str| crate::fmt_wp6::tests::formula_back(&formula_codes(text, 1, 1).unwrap(), 1, 1);
        assert_eq!(f("A1+B1*2"), "(A1+B1)*2");
        assert_eq!(f("A1*B1+2^3"), "(A1*B1+2)^3");
        assert_eq!(f("-(A1+2)%"), "-(A1+2)%");
        assert_eq!(f("IF(A1>2,\"yes\",ROUND(B2,1))"), "IF(A1>2,\"yes\",ROUND(B2,1))");
        // what 6.x does not have stays the text of the cell
        for lost in ["+", "=", "A1%3", "VLOOKUP(A1,A1:B2,2)", "\"ä\""] {
            assert_eq!(formula_codes(lost, 0, 0), None, "{lost}");
        }
        let mut d = doc([vec![c(Code::TblDef { cols: vec![3000] }), c(Code::Row), c(Code::Cell), c(Code::Formula("+".into()))], text("5"), vec![c(Code::TblOff)]].concat());
        assert_eq!(report(&d).1, [LOST_FORMULA]);
        d.els.remove(3);
        assert_eq!(back(&d).els, d.els);
    }

    #[test]
    fn initial_format_comes_back() {
        let mut d = doc(text("x"));
        let i = &mut d.init;
        (i.page_width, i.page_height, i.left, i.right, i.top, i.bottom, i.justify, i.line_spacing) = (9921, 14031, 600, 900, 1500, 750, Justify::Full, 200);
        i.font = FontSpec { name: "Times New Roman".into(), size_cpt: 1000 };
        i.tabs = TabSet { stops: vec![TabStop { pos: 0, kind: TabKind::Left, dot_leader: false }, TabStop { pos: 3000, kind: TabKind::Center, dot_leader: true }], relative: false };
        d.opts.redline = 1;
        let b = back(&d);
        assert_eq!(b.init, d.init);
        assert_eq!(b.els, d.els);
        assert_eq!(b.opts.redline, 1);
        // the default tabs: relative, every half inch
        let f = write(&doc(text("x")));
        assert!(!f.windows(2).any(|w| w == [0xD3, 4]));
        let mut d = doc(vec![El::Ch('x'), c(Code::HRt), c(Code::TabSet(TabSet::default_tabs())), El::Ch('y')]);
        d.init.left = 1200;
        same(&d);
    }

    /// The initial format stands in the style of the initial codes (packet
    /// and text between the codes that open and end it), as 6.2 keeps it:
    /// a paper size code in the text of a form starts a page for every
    /// record of a merge in the real program, PAGEOFF or not (seen in 6.2).
    #[test]
    fn the_initial_format_stands_in_the_style_of_the_initial_codes() {
        let mut d = doc(crate::merge::parse62(&text("FIELD(name)PAGEOFF"), true));
        (d.init.page_width, d.init.page_height, d.init.justify, d.init.left) = (9921, 14031, Justify::Full, 1800);
        let f = write(&d);
        let at = |pat: &[u8]| f.windows(pat.len()).position(|w| w == pat);
        let start = u32::from_le_bytes(f[4..8].try_into().unwrap()) as usize;
        // in the text: open style, paper size, margins, justification, end of the style, then the form
        let (open, paper, mar, just, end, field) = (at(&[0xDD, 0x0A]).unwrap(), f[start..].windows(2).position(|w| w == [0xD1, 0x11]).unwrap() + start, f[start..].windows(2).position(|w| w == [0xD2, 0x00]).unwrap() + start, f[start..].windows(2).position(|w| w == [0xD3, 0x05]).unwrap() + start, f[start..].windows(2).position(|w| w == [0xDD, 0x0B]).unwrap() + start, at(&[0xDE, 0x4C]).unwrap());
        assert!(open == start && open < paper && paper < mar && mar < just && just < end && end < field, "{open} {paper} {mar} {just} {end} {field}");
        // … and the same codes in the packet of the style, which says how long they are
        let style = f[..start].windows(end - (open + 16)).position(|w| w == &f[open + 16..end]).expect("the codes in the style packet");
        assert_eq!(u32::from_le_bytes(f[style - 30..style - 26].try_into().unwrap()) as usize, end - (open + 16));
        // the end of FIELD(name) names the place of its start, counted from the start of the text
        let close = at(&[0xDE, 0x4D]).unwrap();
        assert_eq!(u32::from_le_bytes(f[close + 7..close + 11].try_into().unwrap()) as usize, field - start);
        let b = back(&d);
        assert_eq!((b.init.clone(), &b.els), (d.init.clone(), &d.els));
        // Letter paper and nothing else: the style is empty, as in a new document of 6.2
        let f = write(&doc(text("x")));
        let start = u32::from_le_bytes(f[4..8].try_into().unwrap()) as usize;
        assert_eq!(&f[start + 16..start + 18], &[0xDD, 0x0B]);
        assert!(!f.windows(2).any(|w| w == [0xD1, 0x11]));
    }

    /// What the file is for a merge: packet 0x56 (1 form, 2 data table,
    /// 4 data text), as the real 6.2 writes it; without it 6.2 asks.
    #[test]
    fn the_merge_kind_is_written_and_read() {
        for (kind, word) in [(1u8, 1u8), (2, 4), (3, 2)] {
            let mut d = doc(text("x"));
            d.opts.merge_kind = kind;
            let f = write(&d);
            let n = u16::from_le_bytes([f[18], f[19]]) as usize;
            let pk = (1..n).map(|k| &f[16 + 14 * k..30 + 14 * k]).find(|e| e[1] == PT_MERGE_KIND).expect("packet 0x56");
            let off = u32::from_le_bytes(pk[10..14].try_into().unwrap()) as usize;
            assert_eq!((pk[0], &pk[6..10], &f[off..off + 2]), (8, &[2u8, 0, 0, 0][..], &[word, 0][..]), "{kind}");
            assert_eq!(back(&d).opts.merge_kind, kind);
        }
        // not said: no packet
        let f = write(&doc(text("x")));
        let n = u16::from_le_bytes([f[18], f[19]]) as usize;
        assert!((1..n).all(|k| f[16 + 14 * k + 1] != PT_MERGE_KIND));
        assert_eq!(back(&doc(text("x"))).opts.merge_kind, 0);
        // a form and a data file made by the real 6.2
        for (name, kind) in [("FORM1.WPD", 1), ("DATA1.WPD", 2), ("MDT.WPD", 3)] {
            if let Ok(f) = std::fs::read(std::path::Path::new("test-out/mrg6").join(name)) {
                assert_eq!(read(&f).unwrap().opts.merge_kind, kind, "{name}");
            }
        }
        // … and it survives a .docx
        let mut d = doc(text("x"));
        d.opts.merge_kind = 3;
        assert_eq!(crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap().opts.merge_kind, 3);
    }

    #[test]
    fn what_a_6x_file_does_not_hold() {
        // styles and paragraph numbers: their codes and text
        let mut d = doc([vec![c(Code::StyleOn("Head".into()))], text("Title"), vec![c(Code::StyleOff("Head".into())), c(Code::HRt)], text("body")].concat());
        d.styles.push(StyleDef { name: "Head".into(), on: vec![c(Code::AttrOn(Attr::Bold))], off: vec![c(Code::AttrOff(Attr::Bold))], ..Default::default() });
        let (f, lost) = report(&d);
        assert_eq!(lost, ["styles and paragraph numbers (written as their codes and text)"]);
        let b = read(&f).unwrap();
        assert_eq!(b.els, [vec![c(Code::AttrOn(Attr::Bold))], text("Title"), vec![c(Code::HRt), c(Code::AttrOff(Attr::Bold))], text("body")].concat());
        // written as something else
        let d = doc([text("a"), vec![c(Code::HardHyphen), c(Code::FlushRightDot)], text("b"), vec![c(Code::Fmt(Fmt::DecTab)), c(Code::Mark(Mark::Ref { name: "n".into(), kind: 0, text: "12".into() })), c(Code::DateCode("2/1/5".into()))]].concat());
        let (f, lost) = report(&d);
        assert_eq!(lost, ["cross-references (written as their text)"]);
        let b = read(&f).unwrap();
        // (the dot leader of a flush right comes back since 2.0.10)
        assert_eq!(b.els, [text("a-"), vec![c(Code::FlushRightDot)], text("b"), vec![c(Code::Fmt(Fmt::HardTab(TabKind::Decimal)))], text("12"), vec![c(Code::DateCode("2/1/5".into()))]].concat());
        // left out, and said so
        let mut d = doc(vec![
            El::Ch('x'),
            c(Code::Merge("FIELD".into())),
            c(Code::Mark(Mark::Target { name: "t".into() })),
            c(Code::Math(true)),
            c(Code::Outline(true)),
            c(Code::Unknown { name: "Ftn Opt".into(), data: vec![0xD2, 3, 4, 0] }),
            c(Code::Fmt(Fmt::Kern(true))),
            c(Code::Fmt(Fmt::Binding(600))),
            c(Code::SsLink { file: "A.WK1".into(), range: "A1".into(), table: false }),
            c(Code::SsLinkEnd),
            c(Code::RevOn { del: true, author: "a".into(), date: String::new() }),
            El::Ch('\u{4e2d}'),
            c(Code::RevOff { del: true }),
            El::Ch('y'),
        ]);
        d.password = Some("secret".into());
        d.initial_codes = vec![c(Code::Hyphenation(true))];
        let (f, lost) = report(&d);
        assert_eq!(lost.len(), 12, "{lost:?}");
        assert!(lost.contains(&"the password (the file is not protected)".to_string()) && lost.contains(&"characters (written as ?)".to_string()));
        let b = read(&f).unwrap();
        assert_eq!(b.els, vec![c(Code::Hyphenation(true)), El::Ch('x'), c(Code::AttrOn(Attr::Strikeout)), El::Ch('?'), c(Code::AttrOff(Attr::Strikeout)), El::Ch('y')]);
        assert!(report(&doc(text("ä – “q”"))).1.is_empty());
    }

    #[test]
    fn characters() {
        // a letter with a combining accent: one WP character, or the
        // letter overstruck; characters the sets lack: their base letter
        let b = back(&doc(text("q\u{303}x\u{2009}z ő\u{4e2d}")));
        assert_eq!(b.els, [vec![c(Code::Fmt(Fmt::Ovrstk("q~".into())))], text("x z ő?")].concat());
        // every character of the WP sets comes back as it was
        let all: String = (1u8..=12).flat_map(|set| (0u16..256).map(move |k| (set, k))).filter_map(|(set, k)| crate::wpchars::wp_to_unicode(set, k)).filter(|ch| !('\u{e000}'..'\u{f900}').contains(ch) && !('\u{300}'..'\u{370}').contains(ch) && *ch > ' ' && !matches!(ch, '\u{a0}' | '\u{ad}' | '\u{2011}' | '\u{feff}' | '\u{200b}')).collect();
        assert!(all.chars().count() > 1000);
        let b = back(&doc(text(&all)));
        let got: String = b.els.iter().filter_map(|e| if let El::Ch(ch) = e { Some(*ch) } else { None }).collect();
        let lost: Vec<(char, char)> = all.chars().zip(got.chars()).filter(|(x, y)| x != y && unicode_to_wp(*x).and_then(|(set, k)| crate::wpchars::wp_to_unicode(set, k)) == Some(*x)).take(8).collect();
        assert!(lost.is_empty(), "{lost:?}");
    }

    /// Documents saved by WordPerfect 6.2, read, written and read again,
    /// give the same codes (styles and paragraph numbers as what they
    /// stand for, pictures without their data).  The test documents are
    /// not part of the repository: without them the test says nothing.
    #[test]
    fn real_files_round_trip() {
        fn norm(els: &[El]) -> Vec<El> {
            // the reader names the styles of 6.x and keeps their codes in
            // the text: the names, the definition of the outline and the
            // empty comments it leaves are not written
            els.iter()
                .filter(|e| !matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_) | Code::ParNumDef(_))) && **e != El::Code(Code::Comment(String::new())))
                .map(|e| match e {
                    El::Code(Code::GBox(g)) => {
                        let mut g = (**g).clone();
                        (g.data, g.text, g.caption) = (None, norm(&g.text), norm(&g.caption));
                        // a picture without a file name is an empty box
                        if g.contents == crate::gfx::Contents::Image && g.file.is_empty() {
                            g.contents = crate::gfx::Contents::Empty;
                        }
                        if g.auto & 1 != 0 {
                            g.height = 0;
                        }
                        El::Code(Code::GBox(Box::new(g)))
                    }
                    El::Code(Code::Note { kind, els }) => El::Code(Code::Note { kind: *kind, els: norm(els) }),
                    El::Code(Code::HeadFoot { which, occ, els }) => El::Code(Code::HeadFoot { which: *which, occ: *occ, els: norm(els) }),
                    e => e.clone(),
                })
                .collect()
        }
        let mut names: Vec<std::path::PathBuf> = vec![];
        for dir in ["test-out/wp6t", "test-out/wp62/t5", "test-out/wp62/t6", "test-out/wp62/t7"] {
            let Ok(rd) = std::fs::read_dir(dir) else { continue };
            names.extend(rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "WPD")));
        }
        names.sort();
        let mut bad = vec![];
        for p in &names {
            let Ok(bytes) = std::fs::read(p) else { continue };
            let Ok(a) = read(&bytes) else { continue };
            let b = read(&write(&a)).unwrap();
            let flat = crate::styles::flat_document(&a);
            let (x, y) = (norm(flat.as_ref().map_or(&a.els, |d| &d.els)), norm(&b.els));
            let at = x.iter().zip(&y).position(|(p, q)| p != q).or((x.len() != y.len()).then_some(x.len().min(y.len())));
            if let Some(k) = at {
                bad.push(format!("{}: element {k}\n  {:?}\n  {:?}", p.display(), &x[k.saturating_sub(3)..(k + 3).min(x.len())], &y[k.saturating_sub(3)..(k + 3).min(y.len())]));
            } else if a.init != b.init {
                bad.push(format!("{}: initial format\n  {:?}\n  {:?}", p.display(), a.init, b.init));
            }
        }
        println!("{} files, {} differ", names.len(), bad.len());
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Odd documents never make the writer panic, and what it writes
    /// reads again.
    #[test]
    fn odd_documents() {
        use crate::gfx::*;
        let mut seed = 0x2545_F491u32;
        let mut rnd = move |n: u32| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed % n.max(1)
        };
        let pool = |k: u32, n: i32| -> El {
            match k {
                0 => c(Code::TblDef { cols: vec![n; (n.unsigned_abs() % 5) as usize] }),
                1 => c(Code::Row),
                2 => c(Code::Cell),
                3 => c(Code::TblOff),
                4 => c(Code::Join { cols: n as u8, rows: (n >> 3) as u8 }),
                5 => c(Code::CellFmt(CellFmt { lines: [LineStyle::from_index(n as usize % 9), None, Some(LineStyle::None), None], shade: n % 2 == 0 })),
                6 => c(Code::ColDef { kind: ColKind::Parallel, cols: (0..n % 30).map(|k| (k * n, k * 7 - n)).collect() }),
                7 => c(Code::ColOn),
                8 => c(Code::ColOff),
                9 => c(Code::Note { kind: NoteKind::Foot, els: vec![c(Code::Note { kind: NoteKind::End, els: vec![c(Code::TblDef { cols: vec![] }), El::Ch('n')] })] }),
                10 => c(Code::HeadFoot { which: n as u8, occ: Occurrence::Odd, els: vec![c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: text("h") })] }),
                11 => c(Code::TabSet(TabSet { stops: (0..n % 90).map(|k| TabStop { pos: k * n * 37 - 5000, kind: TabKind::Right, dot_leader: k % 2 == 0 }).collect(), relative: n % 2 == 0 })),
                12 => c(Code::LRMargin { left: n * 1000, right: -n }),
                13 => c(Code::Font(FontSpec { name: "\u{4e2d}".repeat(n.unsigned_abs() as usize % 300), size_cpt: n as u32 })),
                14 => c(Code::GBox(Box::new(GBox { width: n * 100_000, height: -n, caption: vec![c(Code::BoxNum), c(Code::GBox(Box::new(GBox::new(BoxKind::Table))))], ..GBox::new(BoxKind::from_idx(n as usize % 5)) }))),
                15 => c(Code::GLine(GLine { halign: n as u8, valign: n as u8, x: -n, y: n * 99999, length: -n, width: n * 1000, ..GLine::new(n % 2 == 0, n) })),
                16 => c(Code::Fmt(Fmt::Delay(n as u32, vec![c(Code::Fmt(Fmt::Delay(1, vec![c(Code::HPg)]))), c(Code::TblDef { cols: vec![1] })]))),
                17 => c(Code::Fmt(Fmt::DropCap { lines: n as u8, margin: true })),
                18 => c(Code::Formula("((((".repeat(n.unsigned_abs() as usize % 50) + "ZZ99999+1")),
                19 => c(Code::NumType { scope: NumScope::Column, fmt: CellNum { digits: n as u8, ..CellNum::of(NumKind::Scientific) } }),
                20 => c(Code::Link("#".repeat(n.unsigned_abs() as usize % 5))),
                21 => c(Code::LinkEnd),
                22 => c(Code::FltCellEnd),
                23 => c(Code::Fmt(Fmt::Paper(crate::fmt::Paper { w: n, h: -n, ty: "x".repeat(200), labels: None }))),
                24 => c(Code::PageNumber(n as u32)),
                25 => c(Code::Comment("\n\u{0}\u{c}".into())),
                26 => El::Ch(char::from_u32(n as u32 % 0x3000).unwrap_or('\u{301}')),
                27 => El::Ch('\u{301}'),
                28 => c(Code::NumVal { val: "1e999".into(), shown: String::new() }),
                29 => c(Code::TblOpt(TblOpt { header_rows: n as u16, pos: TblPos::Set(-n * 5000), gray: n as u8, ..Default::default() })),
                _ => El::Ch('a'),
            }
        };
        for round in 0..300 {
            let els: Vec<El> = (0..rnd(60)).map(|_| pool(rnd(34), rnd(2000) as i32 - 300)).collect();
            let mut d = doc(els);
            if round % 3 == 0 {
                (d.init.page_width, d.init.left, d.init.font.size_cpt) = (-5, i32::MAX, u32::MAX);
            }
            let f = write(&d);
            assert!(read(&f).is_ok(), "round {round}");
        }
        assert!(read(&write(&Document::default())).unwrap().els.is_empty());
    }

    #[test]
    fn saved_under_a_wpd_name() {
        let dir = std::env::temp_dir().join(format!("bsw51-wp6w-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["a.wpd", "B.WP6"] {
            let p = dir.join(name);
            crate::fileio::save(&p, &rich()).unwrap();
            let bytes = std::fs::read(&p).unwrap();
            assert_eq!(bytes, write(&rich()), "{name}");
            assert_eq!(crate::fileio::load(&p).unwrap().els, rich().els, "{name}");
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(crate::fileio::SAVE_FORMATS.iter().any(|f| f.1 == "wpd"));
    }

    /// Writes sample files for a look with WordPerfect 6.2 and other
    /// programs: `cargo test --release wp6w_samples -- --ignored`.
    #[test]
    #[ignore]
    fn wp6w_samples() {
        let out = std::path::Path::new("test-out/wp6w");
        std::fs::create_dir_all(out).unwrap();
        for (name, d) in [("S1.WPD", rich()), ("S2.WPD", pages()), ("S3.WPD", table()), ("S4.WPD", boxes()), ("S5.WPD", sheet()), ("S6.WPD", more())] {
            let (bytes, lost) = report(&d);
            std::fs::write(out.join(name), bytes).unwrap();
            println!("{name}: not kept {lost:?}");
        }
    }
}
