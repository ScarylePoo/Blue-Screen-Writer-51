//! WordPerfect 6/7/8/9/10/11/12/X3–X9 document reader (`FF WPC`, file
//! type 0x0A, major version 2).
//!
//! Layout: a 16-byte prefix (document pointer at 4, encryption key at 12,
//! index header pointer at 14), the index of *prefix packets* (14-byte
//! entries: flags, type, use count, hide count, data size, data offset),
//! then the document text.  Text bytes: 0x01–0x20 frequent international
//! characters, 0x21–0x7F ASCII, 0x80–0xCF single-byte functions (spaces,
//! hyphens, the end-of-line / page / table codes), 0xD0–0xEF variable
//! length groups (`[grp][sub][size u16][flags]([n][pid u16]*n)[nd u16]…
//! [size u16][grp]`), 0xF0–0xFE fixed-length groups (extended character,
//! undo, attribute on/off, …).  Footnotes, endnotes, headers and footers
//! refer (by 1-based prefix id) to "General WordPerfect Text" packets that
//! hold their text in the same encoding.
//!
//! Tables: `D4/2A` defines a table (prefix ids: unknown, border style,
//! default line style, name, fill style, then the line styles of border
//! sides set one by one; data: byte 1 = position 0 left, 1 right, 2 centre,
//! 3 full, 4 set with the distance in the next word; the last two bytes of
//! a customised border = sides set one by one / sides of those that have a
//! line: 1 left, 2 right, 4 top, 8 bottom), followed by one `D4/2C` per
//! column (width at 1, attribute word at 7, justification in the low three
//! bits of byte 11).  Rows and cells are end-of-line groups `D0`: 0x0A a
//! cell, 0x0B–0x10 a row, 0x11–0x13 table off.  Their data: a first part
//! (size word, then what the formatter computed) and tagged pieces
//! `tag, data, tag`: 0x80 row flags (0x04 = header row), 0x84 cell format
//! (flags 1 = own attributes, 2 = own justification; justification 0 left,
//! 1 full, 2 centre, 3 right, 4 full all lines, 5 decimal; vertical
//! alignment; attribute word), 0x85 join (columns, rows; 0x80 in the
//! columns byte = covered by a cell joined from above; cells covered by a
//! join across are not stored), 0x8B sides without a line (1 left,
//! 2 right, 4 top, 8 bottom).  Prefix ids of a cell: line style top, left,
//! bottom, right, then fill style (0 = not set).  A line style packet
//! (0x42) holds its width and one segment per line (two = double), each
//! ending in the pattern (0 solid, 4 dashed, 5 dotted); a fill style
//! packet (0x43) the foreground colour and its percentage; a border style
//! packet (0x44) starts with the ids of its four line styles.  The border
//! of the table covers what the outer cells say about their outer sides.
//!
//! Text and page format (`nd` = the data of a group behind its prefix
//! ids; lengths in 1/1200", "16.16" = a fixed-point number / 65536):
//! * `D1/00`, `D1/01` top / bottom margin, `D2/00`, `D2/01` left / right
//!   margin (word 0); `D1/11` paper size; `D3/01` line spacing (16.16);
//!   `D3/05` justification (byte 0: 0 left, 1 full, 2 centre, 3 right,
//!   4 full on all lines).
//! * `D3/04` tab settings: byte 0 bit 0 = relative to the left margin,
//!   word 1 = the margin the positions include, byte 3 = number of
//!   entries, then per entry a type (0 left, 1 centre, 2 right, 3 decimal,
//!   + 0x10 with dot leader) and a position from the left edge of the
//!   paper; a type of 0x80 + n with a distance = n more tabs like the one
//!   before, that far apart.
//! * `E0` tabs and alignment, the kind in the upper five bits of the
//!   subgroup: 0x00 margin release, 0x10 left tab, 0x30 indent, 0x38
//!   indent from both sides, 0x40 / 0x48 centre, 0x50 centre tab, 0x80
//!   flush right, 0x90 right tab, 0xD0 decimal tab; bit 0 = a tab of the
//!   tab settings (clear: a hard tab), bit 1 = with dot leader.
//! * `F2 n` / `F3 n` attribute on / off (see `attr_of`); `D4/42` /
//!   `D4/43` hidden text on / off.
//! * `D4/1A` typeface (prefix id: font descriptor packet 0x55; word 0 is
//!   the size in effect, which stays), `D4/1B` size (word 0, 1/50 pt).
//!   Flags 0x07 / 0x06 in the group's flag byte mark the start / end of a
//!   change that is taken back: the end names the font to return to.
//! * `D6/00`–`05` header A, B, footer A, B, watermark A, B: byte 0 =
//!   1 odd pages, 2 even pages, 3 every page, 0 off (then no prefix id);
//!   prefix id = the General Text packet (0x08) with the text.
//! * `D7/00` footnote, `D7/02` endnote (prefix id: text packet); the
//!   number as it shows in the text follows up to `D7/01` / `D7/03`.  The
//!   note's text starts with the style of its number (`DD/0A` … `DD/0B`).
//!   `DA/even` … `DA/odd` enclose a number as it was last shown (`DA/04`
//!   the page number, `DA/0E` footnote, `DA/10` endnote number); around a
//!   formatted page number stand `D4/40` and `D4/41`.
//! * `D1/03` page numbering: byte 7 = position (0 none, 1 top left,
//!   2 top centre, 3 top right, 4 top alternating, 5–8 the same at the
//!   bottom).  `D8/02` new page number (word 2).
//! * `D3/0F` paragraph border, `D1/10` page border: prefix ids = border
//!   style packet, fill style packet (0 = none; the packets of the table
//!   lines); byte 14 of the data = 2 on, 0 off (both ids 0).
//! * `D3/17` drop cap definition: byte 0 = number of characters (0 = the
//!   first word), byte 14–15 = height in lines (8.8), word 23 = how far
//!   it stands out into the margin (/ 65536: 0xFFFF = wholly).  The
//!   characters dropped stand between `E2/05` and `E2/04`.
//! * `D4/25` bookmark: prefix id = packet 0x09 (4 bytes, then the name as
//!   character words; no name = the QuickMark).  `D4/34` hypertext on:
//!   prefix ids = packet 0x07 with the name of the document to jump to
//!   (0 = this one), packet 0x17 with the bookmark; the codes of the
//!   hypertext style follow up to `D4/35`; `D4/36` … `D4/37` end the link.
//! * `D4/1D` comment: prefix id = packet 0x1B whose first child id is the
//!   General Text packet with the comment.
//! * `D2/02` text columns: byte 0 = type (0 newspaper, 1 balanced
//!   newspaper, 2 parallel, 3 parallel with block protect), bytes 1–4 =
//!   spacing between rows (16.16), byte 5 = number of columns (0 = columns
//!   off), then column, gutter, column …, each a flag byte (1 = a fixed
//!   width) and a word: the width, or the column's share (/ 65536) of the
//!   room the fixed widths leave.  `D0/07` hard column break, `D0/1A` the
//!   column break written in front of "columns off"; `D0/09` hard page.
//!
//!
//! Graphics (`DF`; all of it read from files made with WordPerfect 6.2):
//! * `DF/00`, `01`, `02` a graphics box attached to a character, a
//!   paragraph, a page.  Prefix ids: the box style packet (0x41), then
//!   the graphics file name packet (0x40) or the General Text packet with
//!   the text of the box, then the General Text packet with the caption.
//!   Data: 14 bytes, the size of the rest, the size of what the box
//!   changes of its style, a word that says which pieces `size, data`
//!   follow: 0x4000 position and size, 0x2000 contents, 0x1000 caption,
//!   0x0200 text flow.  Position and size start with a word: 0x4000 two
//!   bytes (a mask and what the box is attached to: 0 page, 1 paragraph,
//!   2 character), 0x2000 horizontal position (a byte, a distance, two
//!   bytes), 0x1000 vertical position (a byte, a distance), 0x0800 width,
//!   0x0400 height (a byte: 1 = automatic, and the measure).  A position
//!   byte: the low two bits 0 = a set distance, else the bits above 0 left
//!   / top, 1 right / bottom, 2 centre, 3 full (at a character: the
//!   baseline).  Contents: a word, with 0x4000 the kind (0 nothing, 1
//!   text, 2 / 3 an image, 4 an equation).  Text flow: a word, a mask,
//!   then 0 on the larger side, 1 left, 2 right, 3 on neither side, 5 on
//!   both sides, 6 through the box.
//! * A box style packet (0x41): its ids, a size, the size of a header
//!   (4: two bytes and the number of the program's style: 0 figure, -1
//!   table, -2 text, -3 user, -4 equation, -5 button, -6 watermark image,
//!   -7 inline equation), three bytes, the size (16) of the position and
//!   size as above with all five parts, then pieces `size, data`:
//!   contents (the kind in its second byte), caption, border, fill, …,
//!   text flow (second byte; the last piece but one).
//! * A graphics file name packet (0x40) names the packet with the picture
//!   (0x6F; none = a file on disk) and holds, behind a word, the file
//!   name.  The picture is a WordPerfect Graphics file of version 2 (see
//!   `wpg2_to_wpg1`).  A caption starts with the box's text style and
//!   the style of its number (`DA/02` … `DA/03` the number as last shown).
//! * `DF/03` a graphics line: 14 bytes, a size, then the direction (bit
//!   0: vertical), the horizontal position (byte as above; 2 in the low
//!   bits = between columns; distance), a byte, the vertical position
//!   (2 in the low bits = on the baseline), the thickness, the length,
//!   the space on either side, then `size, data` with the colour and its
//!   percentage.
//!
//! Tables, further: piece 0x84 flags 0x80 = locked, 0x40 = ignored when
//! calculating; its third byte the vertical alignment (1 bottom,
//! 2 centre).  Piece 0x88 = number type (see `cell_num`; the fourth byte
//! 1 = the cell's own), also at 14 of a column definition `D4/2C`; 0x89
//! the number in the cell (8 bytes), 0x81 its formula (two sizes, then
//! the codes: see `formula_text`).  Prefix id 4 of `D4/2A` = packet 0x61
//! with the table's name behind four bytes.  `D4/44` a floating cell: 14
//! bytes, the size of its formula, the formula; its result follows up to
//! `D4/45`.
//!
//! Page, line and character format, further:
//! * `D8/02` new page number (word 2), `D9/02` numbering method (level,
//!   then 0 numbers, 1 / 2 lower / upper case letters, 3 / 4 lower / upper
//!   case roman numerals); `D3/13` force page (1 odd, 2 even); `D1/04` /
//!   `D1/05` centre this page / pages; `D1/02` suppress (1 page numbering,
//!   2 number at the bottom centre, 4 header A, 8 header B, 0x10 footer A,
//!   0x20 footer B, 0x40 / 0x80 watermark A / B); `D1/06` widow / orphan;
//!   `D4/1F` conditional end of page (lines); `D1/11` paper size (height
//!   at 3, width at 5, the name as character words at 10); `D1/14`
//!   subdivide page (columns, rows); `D1/13` double-sided printing (1 long
//!   edge, 2 short edge); `D1/15` delay codes (pages at 2; prefix id = the
//!   General Text packet with the codes), which stand in the text again
//!   between `D1/16` and `D1/17` on the page where they take effect.
//! * `D3/00` line height (0 = automatic), `D3/12` line numbering (at 7
//!   flags: 1 on, 2 restart on each page, 4 count blank lines; at 8 the
//!   position, at 10 the first number, at 12 the interval), `D3/06`
//!   hyphenation, `D3/02` / `D3/03` hyphenation zone left / right (2.5 to
//!   the per cent), `D3/0C` / `D3/0D` left / right paragraph margin
//!   (added to the margin), `D3/0B` first line indent and `D3/0A`
//!   paragraph spacing (16.16) – the last two are not read.
//! * `D4/00` decimal / align character, `D4/01` thousands separator
//!   (character words), `D4/04` / `D4/05` advance across / down (a byte:
//!   0 from the cursor, 1 from the edge of the paper; the distance),
//!   `D4/1C` language (two letters), `D4/29` overstrike (character words;
//!   a word of set 0xFC is an attribute code inside it: 0x66 + the number
//!   of the attribute turns it on, 0x76 + the number off),
//!   `D4/20` … `D4/21` a date code with the date as it was last shown.
//! * Styles: `DD/00` … `01` the codes a character style switches on with,
//!   `02` … `03` those it ends with; `04` … `05`, `06` … `07`, `08` … `09`
//!   the same for a paragraph style (the last holds the hard return);
//!   `0A` … `0B` an open style.  Prefix id = the style packet (0x30):
//!   behind its ids a word, the place of the codes, the sizes of their
//!   four parts, two bytes, a hash, the place of the description; the
//!   name stands at 28 (the program's own styles have none).  The first
//!   open style of a document holds the document's initial codes.
//! * Outline: `D3/0E` names the outline definition packet (0x31: the
//!   numbering method of its eight levels and the numbers as they show);
//!   `D4/32` … `D4/33` a paragraph number (the level, from 0, at 2) with
//!   the number as it was last shown; `D8/06` a new paragraph number
//!   (levels, the first, a word each: the number before the next one).
//! * Document data: packet 0x12 the summary (records: size, tag, four
//!   bytes, text; tags 0x11 descriptive name, 0x12 type, 0x05 author,
//!   0x30 typist, 0x2E subject, 0x02 account, 0x1A keywords, 0x01
//!   abstract, 0x0E creation date); packet 0x02 starts with a byte whose
//!   bits 0x06 say the redline method (none printer dependent, 0x04 left
//!   margin, 0x02 right, both alternating) and whose bytes 2-3 are the
//!   redline character; packet 0x25 the initial font.
//!
//! Written from the WordPerfect 6 file format description and from files
//! saved by WordPerfect 6.2; libwpd was used
//! as a reference for format facts.  Every read is bounds-checked: damaged
//! files give an error or partial text, never a panic.

use crate::doc::*;
use crate::fmt::Fmt as F;
use crate::fmt_build::{Builder, TableIn};

const PT_GENERAL_TEXT: u8 = 0x08;
const PT_INITIAL_FONT: u8 = 0x25;
const PT_FONT_DESCRIPTOR: u8 = 0x55;
const PT_PRINTER_FONTS: u8 = 0x20;
const PT_LINE_STYLE: u8 = 0x42;
const PT_FILL_STYLE: u8 = 0x43;
const PT_BORDER_STYLE: u8 = 0x44;
const PT_FILE_NAME: u8 = 0x07;
const PT_BOOKMARK: u8 = 0x09;
const PT_BOOKMARK_NAME: u8 = 0x17;
const PT_COMMENT: u8 = 0x1B;
const PT_DOC_FORMAT: u8 = 0x02;
const PT_SUMMARY: u8 = 0x12;
const PT_COUNTER: u8 = 0x11;
const PT_MERGE_KIND: u8 = 0x56;
/// The names of the system counters (Figure, Table, Text, User, Equation
/// Box) in their packets.
const SYSTEM_COUNTER: [u16; 5] = [0x81, 0x82, 0x83, 0x84, 0x85];
const PT_STYLE: u8 = 0x30;
const PT_OUTLINE: u8 = 0x31;
const PT_TABLE_NAME: u8 = 0x61;
const PT_GRAPHICS_NAME: u8 = 0x40;
const PT_BOX_STYLE: u8 = 0x41;
const PT_GRAPHICS_DATA: u8 = 0x6F;
/// Index flag of a prefix packet: its data starts with a list of the
/// packets it uses (count, ids).
const PF_CHILD_IDS: u8 = 0x01;

/// Characters 0x01–0x20 of the text stream.
const EXT_INTL: [char; 32] = [
    'å', 'Å', 'æ', 'Æ', 'ä', 'Ä', 'á', 'à', 'â', 'ã', 'Ã', 'ç', 'Ç', 'ë', 'é', 'É', 'è', 'ê', 'í', 'ñ', 'Ñ', 'ø', 'Ø', 'õ', 'Õ', 'ö', 'Ö', 'ü', 'Ü', 'ú', 'ù', 'ß',
];

/// Total size of the fixed-length groups 0xF0..=0xFE.
const FIXED_SIZE: [usize; 15] = [4, 5, 3, 3, 3, 3, 4, 4, 4, 5, 5, 6, 6, 8, 8];

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(o)?, *b.get(o.checked_add(1)?)?]))
}
fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    let s = b.get(o..o.checked_add(4)?)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn i16_at(b: &[u8], o: usize) -> Option<i16> {
    u16_at(b, o).map(|v| v as i16)
}

/// What a box style says about its boxes, with what a box changes.
#[derive(Clone, Copy)]
struct BoxLook {
    /// the style of the program it is: 0 figure, -1 table, -2 text,
    /// -3 user, -4 equation, -5 button, -6 watermark image, -7 inline
    /// equation (`None`: a style of the user)
    system: Option<i16>,
    /// horizontal / vertical position: how, and the distance
    h: (u8, i16),
    v: (u8, i16),
    /// width / height: 1 = automatic, and the measure
    width: (u8, u16),
    height: (u8, u16),
    /// 0 nothing, 1 text, 2 / 3 an image, 4 an equation
    content: u8,
    /// text flows: 0 on the larger side, 1 left, 2 right, 3 on neither
    /// side, 5 on both sides, 6 through the box; 0x10: along the outline
    /// of the picture (contour)
    wrap: u8,
    /// what the box is attached to: 0 a page, 1 a paragraph, 2 a
    /// character; 0x08: a fixed place on the page
    attach: u8,
    /// the content inside the box, where the box itself says so: bits 0–1
    /// across (0 left, 1 right, 2 centre), 2–3 down (0 top, 1 bottom,
    /// 2 centre), 0x10 a picture stretched; and the bits that are said
    cpos: (u8, u8),
    /// caption options of the box itself: flags (bits 0–1 side: 0 left,
    /// 1 right, 2 top, 3 bottom; 2–3 position: 0 left / top, 1 right /
    /// bottom, 2 centre; 4–5: 0 outside, 1 inside, 2 on the border;
    /// 0x40 the offset is a percentage) and the offset
    cap: Option<(u8, u16)>,
    /// … and its width: kind (bits 0–1: 0 set, 1 percent of 65536,
    /// 2 automatic; bits 2–3 the rotation in quarter turns), measure
    capw: Option<(u8, u16)>,
}

impl Default for BoxLook {
    fn default() -> Self {
        BoxLook { system: Some(0), h: (5, 0), v: (1, 0), width: (0, 3000), height: (1, 3900), content: 0, wrap: 0, attach: 0, cpos: (0, 0), cap: None, capw: None }
    }
}

impl BoxLook {
    /// Horizontal position, vertical position, width and height as they
    /// stand in a box style or in what a box changes of it: `sf` says
    /// which of them are there (0x2000, 0x1000, 0x0800, 0x0400; 0x4000 =
    /// two bytes about what the box is attached to).
    fn position(&mut self, sf: u16, d: &[u8]) {
        if sf & 0x8000 != 0 {
            return;
        }
        let mut p = if sf & 0x4000 != 0 { 2 } else { 0 };
        // (a mask and the bits it changes)
        if let (true, Some(&mask), Some(&val)) = (sf & 0x4000 != 0, d.first(), d.get(1)) {
            self.attach = self.attach & !mask | val & mask;
        }
        if sf & 0x2000 != 0 {
            if let (Some(&k), Some(v)) = (d.get(p), i16_at(d, p + 1)) {
                self.h = (k, v);
            }
            p += 5;
        }
        for (bit, which) in [(0x1000u16, 0), (0x0800, 1), (0x0400, 2)] {
            if sf & bit == 0 {
                continue;
            }
            if let (Some(&k), Some(v)) = (d.get(p), u16_at(d, p + 1)) {
                match which {
                    0 => self.v = (k, v as i16),
                    1 => self.width = (k, v),
                    _ => self.height = (k, v),
                }
            }
            p += 3;
        }
    }
}

/// The pieces `size, data` that follow one another in `d`.
fn sized_blocks(d: &[u8]) -> Vec<&[u8]> {
    let mut out = vec![];
    let mut q = 0;
    while out.len() < 16 {
        let Some(n) = u16_at(d, q).map(|n| n as usize) else { break };
        let Some(piece) = d.get(q + 2..q + 2 + n) else { break };
        out.push(piece);
        q += 2 + n;
    }
    out
}

struct Packet<'a> {
    flags: u8,
    ptype: u8,
    data: &'a [u8],
}

struct Ctx<'a> {
    /// prefix packets, index 0 = prefix id 1
    packets: Vec<Packet<'a>>,
    /// the line styles of the file that are not the program's own, as
    /// the document's line styles (linefill.rs)
    line_defs: std::cell::RefCell<Vec<crate::linefill::LineDef>>,
    /// … and its border styles and fill styles with a name of their own
    deco_defs: std::cell::RefCell<Vec<(String, crate::linefill::Deco)>>,
    fill_defs: std::cell::RefCell<Vec<(String, crate::linefill::Fill)>>,
}

impl<'a> Ctx<'a> {
    fn packet(&self, pid: u16) -> Option<&Packet<'a>> {
        self.packets.get((pid as usize).checked_sub(1)?)
    }

    /// Text of a General WordPerfect Text packet.
    fn general_text(&self, pid: u16) -> Option<Vec<u8>> {
        let p = self.packet(pid)?;
        if p.ptype != PT_GENERAL_TEXT {
            return None;
        }
        let d = p.data;
        let n = u16_at(d, 0)? as usize;
        let mut off = 6;
        let mut sizes = vec![];
        for _ in 0..n.min(d.len() / 4) {
            sizes.push(u32_at(d, off)? as usize);
            off += 4;
        }
        let mut out = vec![];
        for s in sizes {
            let chunk = d.get(off..off.saturating_add(s).min(d.len()))?;
            out.extend_from_slice(chunk);
            off = off.saturating_add(s);
        }
        Some(out)
    }

    /// The ids of the packets a packet uses, and its data behind them.
    fn children(&self, p: &Packet<'a>) -> (Vec<u16>, &'a [u8]) {
        if p.flags & PF_CHILD_IDS == 0 {
            return (vec![], p.data);
        }
        let n = u16_at(p.data, 0).unwrap_or(0) as usize;
        let ids: Vec<u16> = (0..n.min(64)).filter_map(|k| u16_at(p.data, 2 + 2 * k)).collect();
        (ids, p.data.get(2 + 2 * n..).unwrap_or(&[]))
    }

    /// The definition of a style packet: behind the size word and a
    /// header of stated length (hash, name) comes a size word and the
    /// definition.
    fn style_def(&self, p: &Packet<'a>) -> Option<&'a [u8]> {
        let d = self.children(p).1;
        let hdr = u16_at(d, 2)? as usize;
        let at = 4 + hdr;
        let len = u16_at(d, at)? as usize;
        d.get(at + 2..(at + 2 + len).min(d.len()))
    }

    /// A line style packet as one of our line styles (`None`: not a line
    /// style packet).  Id 0 = nothing set.
    fn line_style(&self, pid: u16) -> Option<LineStyle> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_LINE_STYLE)?;
        // a line style we cannot read is still a line
        let Some(d) = self.style_def(p).filter(|d| d.len() >= 4) else { return Some(LineStyle::Single) };
        let width = u16_at(d, 1).unwrap_or(16);
        let segs = d[3] as usize;
        if segs == 0 {
            return Some(LineStyle::None);
        }
        if segs >= 2 {
            return Some(LineStyle::Double);
        }
        let seg = u16_at(d, 4).unwrap_or(0) as usize;
        let pattern = if seg > 0 { d.get(6 + seg - 1).copied().unwrap_or(0) } else { 0 };
        Some(match pattern {
            0 if width <= 30 => LineStyle::Single,
            0 if width <= 110 => LineStyle::Thick,
            0 => LineStyle::ExtraThick,
            5 => LineStyle::Dotted,
            _ => LineStyle::Dashed,
        })
    }

    /// A line style packet as a pen (linefill.rs), by its look: one
    /// stroke by its pattern and width, two strokes by which is the
    /// thicker (the program's own styles -6 thick thin and -7 thin thick
    /// by their number); a named style of one stroke becomes a line
    /// style of the document.
    /// The colour is that of the first stroke.  A stroke: a size word,
    /// then a byte, its width, the room behind it, red, green, blue, the
    /// percentage, a byte and the pattern (0 solid, 4 dashes, 5 dots).
    fn line_pen(&self, pid: u16) -> Option<crate::linefill::Pen> {
        use crate::linefill::{self as lf, Pen};
        let p = self.packet(pid).filter(|p| p.ptype == PT_LINE_STYLE)?;
        let Some(d) = self.style_def(p).filter(|d| d.len() >= 4) else { return Some(Pen::of(lf::SINGLE)) };
        let mut strokes: Vec<(i32, Option<lf::Rgb3>, u8)> = vec![];
        let mut q = 4;
        for _ in 0..d[3].min(8) {
            let Some(n) = u16_at(d, q).map(|n| n as usize) else { break };
            let Some(sg) = d.get(q + 2..q + 2 + n).filter(|sg| sg.len() >= 11) else { break };
            let rgb = (sg[5], sg[6], sg[7]);
            strokes.push((u16_at(sg, 1).unwrap_or(16) as i32, (rgb != (0, 0, 0)).then_some(rgb), sg[n - 1]));
            q += 2 + n;
        }
        let Some(first) = strokes.first().copied() else { return Some(Pen::OFF) };
        let head = self.children(p).1;
        let system = head.get(5) == Some(&1);
        let number = u16_at(head, 6).map(|n| n as i16).filter(|_| system);
        let by_look = || match strokes.len() {
            1 => match first.2 {
                0 if first.0 <= 30 => lf::SINGLE,
                0 if first.0 <= 110 => lf::THICK,
                0 => lf::EXTRA_THICK,
                5 => lf::DOTTED,
                _ => lf::DASHED,
            },
            // (the strokes come from the far side to the near one)
            _ if strokes[0].0 * 2 <= strokes[1].0 => lf::THICK_THIN,
            _ if strokes[1].0 * 2 <= strokes[0].0 => lf::THIN_THICK,
            _ => lf::DOUBLE,
        };
        let style = match number {
            // (the look decides; the number tells the two uneven doubles apart)
            Some(-6) if strokes.len() == 2 => lf::THICK_THIN,
            Some(-7) if strokes.len() == 2 => lf::THIN_THICK,
            Some(_) => by_look(),
            None => {
                // a style with a name: one of the document's own, unless
                // it is only one of ours in colour
                let name = head.get(4..).and_then(|h| h.get(4..4 + *h.get(2)? as usize)).map(wp_words).unwrap_or_default();
                let name = name.trim().to_string();
                let look = by_look();
                if strokes.len() != 1 || name.is_empty() || lf::PEN_NAMES.iter().any(|n| name.ends_with(n)) {
                    look
                } else {
                    let w = first.0.max(1);
                    let def = lf::LineDef { name, width: w, pattern: match first.2 { 0 => vec![], 5 => vec![w, 2 * w], _ => vec![10 * w, 6 * w] } };
                    let mut defs = self.line_defs.borrow_mut();
                    let k = defs.iter().position(|x| *x == def).unwrap_or_else(|| {
                        defs.push(def);
                        defs.len() - 1
                    });
                    if k < 200 { lf::USER + k as u8 } else { look }
                }
            }
        };
        Some(Pen { style, color: first.1 })
    }

    /// The line style and colour of a graphics line: the line style
    /// packet of the code; behind the measures a piece with a byte (1 =
    /// a colour of the line's own), red, green, blue and the percentage,
    /// then two bytes and the thickness the line style gives.
    fn gline_pen(&self, l: &mut crate::gfx::GLine, pids: &[u16], nd: &[u8]) {
        let Some(mut pen) = pids.first().and_then(|&i| self.line_pen(i)) else { return };
        let tail = nd.get(32..).unwrap_or(&[]);
        if let Some(c) = sized_blocks(tail).first().filter(|c| c.len() >= 4 && c[0] == 1) {
            pen.color = Some((c[1], c[2], c[3])).filter(|c| *c != (0, 0, 0));
        }
        if pen.is_none() {
            return;
        }
        if pen.style != crate::linefill::SINGLE {
            // (thickness "automatic": the line style's own)
            let own = u16_at(tail, 0).and_then(|n| u16_at(tail, 2 + n as usize + 2)).map_or(0, |w| w as i32);
            if l.width <= 16 && own > 16 {
                l.width = own.min(2400);
            }
        }
        l.pen = pen;
    }

    /// The name of a style packet (line, fill, border) that is not one
    /// of the program's own: behind the two size words a byte, a byte
    /// (1 = the program's), the size of the name, a byte, the name.
    fn own_name(&self, pid: u16, ptype: u8) -> Option<String> {
        let p = self.packet(pid).filter(|p| p.ptype == ptype)?;
        let h = self.children(p).1.get(4..)?;
        if h.get(1) != Some(&0) {
            return None;
        }
        let name = wp_words(h.get(4..4 + *h.get(2)? as usize)?).trim().to_string();
        (!name.is_empty()).then_some(name)
    }

    /// A name this program made for a border it wrote (not a style of
    /// the user's own): it ends with a blank; one of an earlier version
    /// is the text of what the border is (cut at 40 characters), at any
    /// length: a style named just so is taken for one this program made
    /// (2.0.9 wrote such names for every border; the real 6.2 names its
    /// styles otherwise, as "Thin Thick Border").
    fn made_name(&self, pid: u16, name: &str, made: &str) -> bool {
        let raw = self.packet(pid).and_then(|p| self.children(p).1.get(4..).and_then(|h| h.get(4..4 + *h.get(2)? as usize)).map(wp_words));
        let (name, made) = (name.trim_end(), made.trim_end());
        raw.is_some_and(|r| r.ends_with(' ')) || name == made || (made.starts_with(name) && made.chars().count() > 40 && name.chars().count() < made.chars().count())
    }

    /// The shadow a border style packet has: the last seven bytes of
    /// its definition are the kind (0 none, then clockwise from the upper
    /// left), the width, red, green, blue and the percentage.
    fn border_shadow(&self, pid: u16) -> crate::linefill::Shadow {
        let none = crate::linefill::Shadow::default();
        let Some(p) = self.packet(pid).filter(|p| p.ptype == PT_BORDER_STYLE) else { return none };
        let Some(t) = self.style_def(p).filter(|d| d.len() >= 7).map(|d| &d[d.len() - 7..]) else { return none };
        let rgb = (t[3], t[4], t[5]);
        // ours: 1 lower right, 2 lower left, 3 upper right, 4 upper left
        let dir = [0, 4, 3, 1, 2].get(t[0] as usize).copied().unwrap_or(0);
        if dir == 0 { none } else { crate::linefill::Shadow { dir, width: u16_at(t, 1).unwrap_or(0) as i32, color: (rgb != (0, 0, 0)).then_some(rgb) } }
    }

    /// The colour of a fill style packet that is not black.
    fn fill_color(&self, pid: u16) -> Option<crate::linefill::Rgb3> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_FILL_STYLE)?;
        let d = self.style_def(p).filter(|d| d.len() >= 5)?;
        Some((d[1], d[2], d[3])).filter(|c| *c != (0, 0, 0))
    }

    /// Darkness (% of black) of a fill style packet.
    fn fill_gray(&self, pid: u16) -> Option<u8> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_FILL_STYLE)?;
        let d = self.style_def(p).filter(|d| d.len() >= 5)?;
        let lum = (d[1] as u32 * 299 + d[2] as u32 * 587 + d[3] as u32 * 114) / 1000;
        let gray = (255 - lum) * (d[4] as u32).min(100) / 255;
        (gray > 0).then_some(gray.min(100) as u8)
    }

    /// The four lines (left, right, top, bottom) of a border style packet.
    fn border(&self, pid: u16) -> Option<[Option<LineStyle>; 4]> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_BORDER_STYLE)?;
        let ids = self.children(p).0;
        let mut out = [None; 4];
        for (k, o) in out.iter_mut().enumerate() {
            *o = Some(ids.get(k).and_then(|&id| self.line_style(id)).unwrap_or(LineStyle::None));
        }
        Some(out)
    }

    /// The text of a packet of the given type that holds a string of
    /// character words behind `skip` bytes (a bookmark, the bookmark or
    /// the document a hypertext link jumps to).
    fn words(&self, pid: u16, ptype: u8, skip: usize) -> Option<String> {
        let p = self.packet(pid).filter(|p| p.ptype == ptype)?;
        Some(wp_words(p.data.get(skip..)?))
    }

    /// A paragraph or page border: the border style and fill style
    /// packets of the code (0 = none) and its data (word 14: the size of
    /// what the code changes of the style, 0 = off).  Each side has its
    /// own line (and colour); line style packets behind the two are the
    /// sides the code changes — which ones says the byte at 6 of that
    /// part (bits: left, right, top, bottom).  The shadow is the border
    /// style's.  (Spacing, corners and a shadow changed in the code are
    /// not read.)
    fn text_border(&self, pids: &[u16], data: &[u8]) -> Option<crate::fmt::Border> {
        use crate::linefill::{Deco, Fill, FillKind, Pen};
        let id = |k: usize| pids.get(k).copied().filter(|id| *id != 0);
        if data.get(14) == Some(&0) || (id(0).is_none() && id(1).is_none()) {
            return None;
        }
        let mut sides = [Pen::OFF; 4];
        if let Some(pid) = id(0) {
            match self.packet(pid).filter(|p| p.ptype == PT_BORDER_STYLE) {
                Some(p) => {
                    let ids = self.children(p).0;
                    for (k, s) in sides.iter_mut().enumerate() {
                        *s = ids.get(k).and_then(|&i| self.line_pen(i)).unwrap_or(Pen::OFF);
                    }
                }
                None => sides = [Pen::default(); 4],
            }
            // the sides the code changes
            let more: Vec<u16> = pids.iter().skip(2).copied().collect();
            let mask = data.get(16 + 6).copied().unwrap_or(0) & 0x0F;
            if !more.is_empty() && mask.count_ones() as usize == more.len() && more.iter().all(|&i| self.packet(i).is_some_and(|p| p.ptype == PT_LINE_STYLE)) {
                let mut next = more.iter();
                for (k, s) in sides.iter_mut().enumerate() {
                    if mask & (1 << k) != 0 {
                        *s = next.next().and_then(|&i| self.line_pen(i)).unwrap_or(*s);
                    }
                }
            }
        }
        let gray = id(1).and_then(|pid| self.fill_gray(pid)).unwrap_or(0);
        let fill = match id(1).and_then(|pid| self.fill_color(pid)) {
            Some(c) => self.packet(id(1)?).and_then(|p| self.style_def(p)).map_or(Fill::default(), |d| Fill { kind: FillKind::Shade, pct: d[4].min(100), fg: Some(c), bg: None, angle: 0 }),
            None => Fill::gray(gray),
        };
        let mut d = Deco { sides, fill, shadow: id(0).map(|pid| self.border_shadow(pid)).unwrap_or_default(), ..Deco::plain(0, 0) };
        // styles with a name of the user's own become styles of the
        // document (not the names this program gives what it writes); the
        // border uses that style
        if let Some(name) = id(0).filter(|_| pids.len() <= 2).and_then(|pid| self.own_name(pid, PT_BORDER_STYLE)) {
            let made = crate::linefill::deco_text_in(&self.line_defs.borrow(), &Deco { fill: Fill::default(), ..d });
            let generated = self.made_name(id(0).unwrap_or(0), &name, &made);
            let mut defs = self.deco_defs.borrow_mut();
            if !generated {
                match defs.iter().find(|x| x.0 == name) {
                    Some(x) if x.1 != d => {}
                    Some(_) => d.style = Some(crate::linefill::style_ref(&name)),
                    None => {
                        defs.push((name.clone(), d));
                        d.style = Some(crate::linefill::style_ref(&name));
                    }
                }
            }
        }
        if let Some(name) = id(1).and_then(|pid| self.own_name(pid, PT_FILL_STYLE)) {
            let mut defs = self.fill_defs.borrow_mut();
            if !name.ends_with("% Fill") && !fill.is_none() && !defs.iter().any(|x| x.0 == name) {
                defs.push((name, fill));
            }
        }
        (!d.is_empty()).then(|| crate::fmt::Border::from_deco(d))
    }

    /// The border styles of the user's own that no code uses (6.2 keeps
    /// them as packets nothing refers to): the lines of each side and the
    /// shadow, as styles of the document.
    fn unused_border_styles(&self) {
        use crate::linefill::{Deco, Pen};
        for pid in 1..=self.packets.len() as u16 {
            let Some(p) = self.packet(pid).filter(|p| p.ptype == PT_BORDER_STYLE) else { continue };
            let Some(name) = self.own_name(pid, PT_BORDER_STYLE) else { continue };
            if self.deco_defs.borrow().iter().any(|x| x.0 == name) {
                continue;
            }
            let ids = self.children(p).0;
            let mut sides = [Pen::OFF; 4];
            for (k, s) in sides.iter_mut().enumerate() {
                *s = ids.get(k).and_then(|&i| self.line_pen(i)).unwrap_or(Pen::OFF);
            }
            let d = Deco { sides, shadow: self.border_shadow(pid), ..Deco::plain(0, 0) };
            let made = crate::linefill::deco_text_in(&self.line_defs.borrow(), &d);
            if d.sides.iter().any(|p| !p.is_none()) && !self.made_name(pid, &name, &made) {
                self.deco_defs.borrow_mut().push((name, d));
            }
        }
    }

    /// `D2/03` a column border: the border style (pid 0) has up to five
    /// lines — left, right, top, bottom and the one between the columns;
    /// the first word of its definition says which.  The fill is pid 1.
    fn col_border(&self, pids: &[u16], data: &[u8]) -> Option<crate::fmt::ColBorder> {
        use crate::fmt::{Border, ColBorder, ColSides};
        let id = |k: usize| pids.get(k).copied().filter(|id| *id != 0);
        if data.get(14) == Some(&0) || (id(0).is_none() && id(1).is_none()) {
            return None;
        }
        let (mut line, mut mask) = (LineStyle::None, 0x0Fu16);
        if let Some(p) = id(0).and_then(|pid| self.packet(pid)).filter(|p| p.ptype == PT_BORDER_STYLE) {
            mask = self.style_def(p).and_then(|d| u16_at(d, 0)).unwrap_or(0x0F) & 0x1F;
            line = self.children(p).0.iter().filter_map(|&i| self.line_style(i)).find(|l| *l != LineStyle::None).unwrap_or(LineStyle::Single);
        }
        let sides = match (mask & 0x10 != 0, mask & 0x0F != 0) {
            (true, false) => ColSides::Between,
            (true, true) => ColSides::All,
            _ => ColSides::Outside,
        };
        let fill = id(1).and_then(|pid| self.fill_gray(pid)).unwrap_or(0);
        Some(ColBorder { b: Border { line, fill, deco: None }, sides }).filter(|c| !c.b.is_empty())
    }

    /// The name and the description of a style packet (none: one of the
    /// program's own styles).  Behind the ids: a word, the place of the
    /// codes (from the start of the packet), the sizes of their four
    /// parts, two bytes, a hash, the place of the description; the name
    /// starts at 28.
    fn style_name(&self, pid: u16) -> Option<(String, String)> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_STYLE)?;
        let d = self.children(p).1;
        let skipped = p.data.len() - d.len();
        let desc = (u16_at(d, 26)? as usize).checked_sub(skipped)?;
        let codes = (u32_at(d, 2)? as usize).checked_sub(skipped)?;
        let name = wp_words(d.get(28..desc)?);
        (!name.trim().is_empty()).then(|| (name.trim().to_string(), wp_words(d.get(desc..codes).unwrap_or(&[]))))
    }

    /// An outline definition packet: behind the ids of its level styles a
    /// byte, a hash, the numbering method of the eight levels, the places
    /// (from the start of the packet) of its name and of the eight numbers
    /// as they show (`1.`, `(a)`, a bullet …: character words).
    fn outline(&self, pid: u16) -> Option<ParNumDef> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_OUTLINE)?;
        let d = self.children(p).1;
        let skipped = p.data.len() - d.len();
        let mut levels = vec![];
        for k in 0..8 {
            let at = (u16_at(d, 13 + 2 * k)? as usize).checked_sub(skipped)?;
            let shown = wp_words(d.get(at..)?);
            levels.push(crate::styles::level_from_legal(&shown, k + 1).unwrap_or_else(|| crate::styles::level_from_display(&shown, k + 1, false, None, 1)));
        }
        Some(ParNumDef { levels, enter_inserts: true, auto_adjust: true, outline_style: String::new() })
    }

    /// A box style packet: behind the header (the number of the program's
    /// style it is) a section with the position and size, then pieces
    /// `size, data`: contents, caption, border, fill, …, text flow, one
    /// more.
    fn box_style(&self, pid: u16) -> Option<BoxLook> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_BOX_STYLE)?;
        let d = self.children(p).1;
        let hdr = u16_at(d, 2)? as usize;
        let def = d.get(4 + hdr..)?;
        let mut look = BoxLook { system: if hdr == 4 { i16_at(d, 6) } else { None }, ..BoxLook::default() };
        let psz = u16_at(def, 3)? as usize;
        let pos = def.get(5..5 + psz)?;
        look.position(0x7C00, pos);
        let blocks = sized_blocks(&def[5 + psz..]);
        if let Some(&c) = blocks.first().and_then(|b| b.get(1)) {
            look.content = c;
        }
        // (the last piece but one)
        if let Some(&w) = blocks.len().checked_sub(2).and_then(|k| blocks[k].get(1)).filter(|_| blocks.len() >= 6) {
            look.wrap = w;
        }
        Some(look)
    }

    /// The name and the picture of a graphics file name packet: the
    /// packet names the packet with the picture (none: a file on disk),
    /// then, behind a word, the file name.
    fn graphic(&self, pid: u16) -> Option<(String, Option<&'a [u8]>)> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_GRAPHICS_NAME)?;
        let (ids, d) = self.children(p);
        let path = wp_words(d.get(2..).unwrap_or(&[]));
        let name = path.rsplit(['\\', '/', ':']).next().unwrap_or("").to_uppercase();
        let data = ids.iter().filter_map(|&id| self.packet(id)).find(|p| p.ptype == PT_GRAPHICS_DATA).map(|p| p.data);
        Some((name, data))
    }

    /// Font name from a font descriptor packet.
    /// A counter packet: the name (UTF-16, up to a zero; a system
    /// counter has one character of its own), at 32 the number of levels,
    /// then the numbering method of each.
    fn counter(&self, pid: u16) -> Option<(String, Vec<u8>)> {
        let p = self.packet(pid).filter(|p| p.ptype == PT_COUNTER)?;
        let units: Vec<u16> = p.data.chunks_exact(2).take(15).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|u| *u != 0).collect();
        let name = match units[..] {
            [u] if SYSTEM_COUNTER.contains(&u) => crate::counters::SYSTEM[SYSTEM_COUNTER.iter().position(|s| *s == u)?].to_string(),
            _ => crate::counters::clean_name(&String::from_utf16_lossy(&units)),
        };
        let levels = p.data.get(32).copied().unwrap_or(1).clamp(1, crate::counters::MAX_LEVELS as u8) as usize;
        let methods = (0..levels).map(|l| p.data.get(33 + l).copied().unwrap_or(0).min(4)).collect();
        (!name.is_empty()).then_some((name, methods))
    }

    fn font_name(&self, pid: u16) -> Option<String> {
        let p = self.packet(pid)?;
        if p.ptype != PT_FONT_DESCRIPTOR {
            return None;
        }
        font_descriptor_name(p.data).filter(|n| !n.is_empty()).or_else(|| self.printer_font_name(p.data))
    }

    /// The name of a font whose descriptor has none: the font the printer
    /// starts with (a document typed in 6.x without choosing a font).  It
    /// stands in the list of the printer's fonts the document uses
    /// (packet 0x20: per font a descriptor of 22 bytes, the length of the
    /// name, the name, one byte), under the same typeface numbers (the
    /// bytes at +10 and +11).  Seen in files of the real 6.2.
    fn printer_font_name(&self, desc: &[u8]) -> Option<String> {
        let want = desc.get(10..12)?;
        let pool = self.packets.iter().find(|p| p.ptype == PT_PRINTER_FONTS)?.data;
        let mut o = 0;
        while let (Some(d), Some(len)) = (pool.get(o..o + 22), u16_at(pool, o + 22)) {
            let name = pool.get(o + 24..o + 24 + len as usize)?;
            if &d[10..12] == want {
                return Some(clean_font_name(&wp_words(name))).filter(|n| !n.is_empty());
            }
            o += 24 + len as usize + 1;
        }
        None
    }
}

/// A string of WP characters as (char, set) words, up to a zero word.
fn wp_words(d: &[u8]) -> String {
    let mut s = String::new();
    for k in 0..(d.len() / 2).min(1024) {
        let Some(w) = u16_at(d, 2 * k) else { break };
        if w == 0 {
            break;
        }
        let (ch, set) = ((w & 0xFF) as u8, (w >> 8) as u8);
        if set == 0 {
            if (0x20..0x7F).contains(&ch) {
                s.push(ch as char);
            }
        } else {
            s.push_str(&crate::wpchars::wp_to_string(set, ch as u16));
        }
    }
    s
}

/// One WP character word (character, set) as a character.
fn wp_char(w: u16) -> Option<char> {
    wp_words(&w.to_le_bytes()).chars().next()
}

/// Name in a font descriptor (22 bytes of metrics, name length, then
/// WP characters as (char, set) words).
fn font_descriptor_name(d: &[u8]) -> Option<String> {
    let len = u16_at(d, 22)? as usize;
    let name = d.get(24..)?;
    Some(clean_font_name(&wp_words(&name[..len.min(name.len())])))
}

/// Length of the code at `i` of a text stream: 1 for a character, a
/// single-byte function or anything that is no consistent group.
fn token_len(d: &[u8], i: usize) -> usize {
    match d[i] {
        c @ 0xD0..=0xEF => match u16_at(d, i + 2).map(|s| s as usize) {
            Some(size) if size >= 8 && i + size <= d.len() && u16_at(d, i + size - 3) == Some(size as u16) && d[i + size - 1] == c => size,
            _ => 1,
        },
        c @ 0xF0..=0xFE => {
            let size = FIXED_SIZE[(c - 0xF0) as usize];
            if i + size <= d.len() && d[i + size - 1] == c { size } else { 1 }
        }
        _ => 1,
    }
}

/// The codes that open a stretch of text the program made itself (a
/// number as it was last shown, the codes of a style), with the code
/// that closes it.
fn generated(grp: u8, sub: u8, note: bool) -> Option<(u8, u8)> {
    match (grp, sub) {
        // the number of a note in the text
        (0xD7, 0 | 2) => Some((0xD7, sub + 1)),
        // a number as it was last shown: of a counter, a box, the page,
        // a note
        (0xDA, 0x00 | 0x02 | 0x04 | 0x06 | 0x08 | 0x0A | 0x0E | 0x10) => Some((0xDA, sub + 1)),
        // the file name as it was last shown
        (0xD4, 0x2E) => Some((0xD4, 0x2F)),
        // a formatted page number (its format is read from it)
        (0xD4, 0x40) => Some((0xD4, 0x41)),
        // the codes of the hypertext style around a link; a date as it
        // was last shown; a paragraph number
        (0xD4, 0x34 | 0x36 | 0x20 | 0x32) => Some((0xD4, sub + 1)),
        // the style at the start of a note: its number
        (0xDD, 0x0A) if note => Some((0xDD, 0x0B)),
        // delayed codes where they took effect
        (0xD1, 0x16) => Some((0xD1, 0x17)),
        _ => None,
    }
}

/// The format of a formatted page number, from what stands between
/// `D4/40` and `D4/41`: text, and `DA/04` (06, 08, 0A) with the page
/// (secondary page, chapter, volume) number as it was last shown.
fn number_format(d: &[u8]) -> String {
    let mut s = String::new();
    let mut i = 0;
    let mut shown: Option<u8> = None;
    let mut undo = false;
    while i < d.len() {
        let len = token_len(d, i);
        undo = undo_mark(d, i, len).unwrap_or(undo);
        match d[i] {
            _ if undo => {}
            0xDA if len >= 8 => match d[i + 1] {
                sub @ (0x04 | 0x06 | 0x08 | 0x0A) => {
                    s.push(crate::fmt::NUM_CHAR[(sub as usize - 4) / 2]);
                    shown = Some(sub + 1);
                }
                sub if shown == Some(sub) => shown = None,
                _ => {}
            },
            _ if shown.is_some() => {}
            0x80 => s.push(' '),
            0x84 => s.push('-'),
            c @ 0x21..=0x7E => s.push(c as char),
            c @ 0x01..=0x20 => s.push(EXT_INTL[(c - 1) as usize]),
            0xF0 if len == 4 => s.extend(wp_words(&[d[i + 1], d[i + 2]]).chars()),
            _ => {}
        }
        i += len;
    }
    s
}

/// A Page Number Format (packet 0x62): character words, `F920`–`F923`
/// the page, secondary page, chapter and volume number.
fn number_format_words(d: &[u8]) -> String {
    let mut s = String::new();
    for k in 0..(d.len() / 2).min(256) {
        match u16_at(d, 2 * k) {
            Some(0) | None => break,
            Some(w @ 0xF920..=0xF923) => s.push(crate::fmt::NUM_CHAR[(w - 0xF920) as usize]),
            Some(_) => s.push_str(&wp_words(&d[2 * k..2 * k + 2])),
        }
    }
    s
}

/// `F1 00` … `F1 01`: around deleted text that is kept for Undo (`F1 02`
/// … `F1 03`: around the text that came for it, which is there).  Does one
/// of the two stand here: on or off?
fn undo_mark(d: &[u8], i: usize, len: usize) -> Option<bool> {
    (d[i] == 0xF1 && len == FIXED_SIZE[1] && d[i + 1] < 2).then(|| d[i + 1] == 0)
}

/// Where the text goes on behind the group `(grp, sub)` that closes
/// generated text, if it comes within the next codes.
fn generated_end(d: &[u8], from: usize, (grp, sub): (u8, u8)) -> Option<usize> {
    // (a file name with its path is longer than the other things a
    // program shows there: as long as a path may be, characters only;
    // cut short, its text was read as text and grew at every save)
    let name = (grp, sub) == (0xD4, 0x2F);
    let (most, bytes) = if name { (4096, 16384) } else { (64, 2048) };
    let mut i = from;
    let mut n = 0;
    // (deleted text kept for Undo may stand in between, with codes of its
    // own of the same kind: none of it counts)
    let mut undo = false;
    let mut kept = 0;
    while i < d.len() && n < most && i - from - kept < bytes {
        let len = token_len(d, i);
        if let Some(on) = undo_mark(d, i, len) {
            undo = on;
        } else if undo {
            kept += len;
            i += len;
            continue;
        }
        if len >= 8 && d[i] == grp && d[i + 1] == sub {
            return Some(i + len);
        }
        // (no closing code in reach: a paragraph or page ends, another
        // code begins; the line ends of a long name wrapped may be there)
        if name && matches!(d[i], 0x87 | 0xB4 | 0xB7..=0xB9 | 0xC7 | 0xCA..=0xCC | 0xD1..=0xEF) {
            return None;
        }
        i += len;
        n += 1;
    }
    None
}

/// `DF/03`: a graphics line.  Behind 14 bytes and a size word: the
/// direction (1 = vertical), the horizontal position (how, and a
/// distance), a byte, the vertical position (how, and a distance), the
/// thickness, the length, the space above and below; then a piece
/// `size, data` with the colour and, last, its percentage.
fn gline(nd: &[u8]) -> Option<crate::gfx::GLine> {
    let d = nd.get(16..)?;
    let vertical = *d.first()? & 1 != 0;
    let (hk, hv) = (*d.get(1)?, u16_at(d, 2)? as i32);
    let (vk, vv) = (*d.get(5)?, u16_at(d, 6)? as i32);
    let (width, length) = (u16_at(d, 8)? as i32, u16_at(d, 10)? as i32);
    let mut l = crate::gfx::GLine::new(vertical, length);
    l.width = width.clamp(1, 2400);
    // how: the low bits 0 = a set distance, 2 = between columns / on the
    // baseline, else the upper bits 0 left / top, 1 right / bottom,
    // 2 centre, 3 full
    let (ha, va) = ((hk >> 2) & 3, (vk >> 2) & 3);
    if vertical {
        (l.halign, l.x) = match (hk & 3, ha) {
            (0, _) => (3, hv),
            (2, _) => (2, 0),
            (_, 1) => (1, 0),
            // (Centered of 6.2: halfway between the margins, as this
            // program draws its Between Columns; written back as Centered)
            (_, 2) => {
                l.centered = true;
                (2, 0)
            }
            _ => (0, 0),
        };
        (l.valign, l.y) = match (vk & 3, va) {
            (0, _) => (4, vv),
            (_, 0) => (1, 0),
            (_, 1) => (3, 0),
            (_, 2) => (2, 0),
            _ => (0, 0),
        };
        if l.valign == 0 {
            l.length = 0;
        }
        // its distance from the margin: the real 6.2 writes 150 and 0 for a
        // line whose spacing was never set (read as a line without one, as
        // before), the distance twice for one whose spacing was set
        let set = u16_at(d, 14).is_some_and(|g| g != 0);
        if let Some(g) = u16_at(d, 12).filter(|&g| g != 150 || set) {
            l.space2 = Some((g as i32).min(6000));
        }
    } else {
        (l.halign, l.x) = if hk & 3 == 0 { (4, hv) } else { (ha, 0) };
        (l.valign, l.y) = if vk & 3 == 0 { (4, vv) } else { (0, 0) };
        if l.halign == 3 {
            l.length = 0;
        }
    }
    if let Some(&tint) = sized_blocks(d.get(16..).unwrap_or(&[])).first().and_then(|c| c.get(4)) {
        l.gray = tint.min(100);
    }
    Some(l)
}

/// Is there a group `(grp, sub)` among the codes of a text?
fn has_group(d: &[u8], grp: u8, sub: u8) -> bool {
    let mut i = 0;
    while i < d.len() {
        let len = token_len(d, i);
        if len >= 8 && d[i] == grp && d[i + 1] == sub {
            return true;
        }
        i += len;
    }
    false
}

/// The picture of a box as the program can show it: a WordPerfect
/// Graphics file of version 1 as it is.
fn picture(d: &[u8]) -> Option<Vec<u8>> {
    if d.len() < 16 || !d.starts_with(b"\xFFWPC") || d[9] != 0x16 {
        return None;
    }
    match d[10] {
        1 => Some(d.to_vec()),
        2 => wpg2_to_wpg1(d),
        _ => None,
    }
}

/// A number of a version 2 graphics record: one byte, or 0xFF and a
/// word, or 0xFF and two words (the first with its top bit set).
fn wpg2_int(d: &[u8], p: &mut usize) -> Option<usize> {
    let b = *d.get(*p)? as usize;
    *p += 1;
    if b != 0xFF {
        return Some(b);
    }
    let w = u16_at(d, *p)? as usize;
    *p += 2;
    if w & 0x8000 == 0 {
        return Some(w);
    }
    let lo = u16_at(d, *p)? as usize;
    *p += 2;
    Some((w & 0x7FFF) << 16 | lo)
}

/// A record of a version 1 graphics file.
fn wpg1_rec(out: &mut Vec<u8>, ty: u8, d: &[u8]) {
    out.push(ty);
    if d.len() < 0xFF {
        out.push(d.len() as u8);
    } else if d.len() < 0x8000 {
        out.push(0xFF);
        out.extend((d.len() as u16).to_le_bytes());
    } else {
        out.push(0xFF);
        out.extend((0x8000 | (d.len() >> 16) as u16).to_le_bytes());
        out.extend((d.len() as u16).to_le_bytes());
    }
    out.extend_from_slice(d);
}

/// A WordPerfect Graphics file of version 2 (what 6.x keeps of every
/// picture) as one of version 1, which the program draws: lines,
/// polygons and curves in their colours.  Records: class, type, a number
/// (of the records a compound object is made of), the size, the data.
/// 0x01 start (units per inch, precision, the corners of the picture),
/// 0x25 pen colour, 0x2B pen size, 0x31 brush colour, 0x15 line or
/// polygon, 0x17 curve, 0x1A compound polygon.  A line, polygon or curve
/// starts with a word: 0x8000 with an outline, 0x4000 closed, 0x2000
/// filled, 0x20 two more bytes, 0x02 a scaling (two 16.16 numbers), 0x08 a
/// shift (two 32.16 numbers); then the number of points and the points.
/// A point of a curve comes with the control points before and behind it.
/// Gradients become their first colour, the parts of a compound polygon
/// are filled one by one; pictures of dots (bitmaps) are not converted.
fn wpg2_to_wpg1(d: &[u8]) -> Option<Vec<u8>> {
    let mut p = u32_at(d, 4)? as usize;
    let mut body: Vec<u8> = vec![];
    let mut colours: Vec<[u8; 3]> = vec![[0, 0, 0], [255, 255, 255]];
    let mut index = |c: [u8; 3]| -> u8 {
        if let Some(k) = colours.iter().position(|x| *x == c) {
            return k as u8;
        }
        if colours.len() < 256 {
            colours.push(c);
            return (colours.len() - 1) as u8;
        }
        let dist = |x: &[u8; 3]| (0..3).map(|k| (x[k] as i32 - c[k] as i32).pow(2)).sum::<i32>();
        colours.iter().enumerate().min_by_key(|(_, x)| dist(x)).map_or(0, |(k, _)| k as u8)
    };
    // origin, units to 1/1200", size
    let (mut x0, mut y0, mut k, mut size) = (0f64, 0f64, 1f64, None);
    let (mut pen, mut brush, mut pen_w) = ([0u8, 0, 0], Some([255u8, 255, 255]), 1f64);
    // parts of a compound polygon still to come, with its outline / fill
    let (mut parts, mut compound) = (0usize, 0u16);
    let mut last = (0xFFu8, 0u8, 0xFFu8, 0u8, 0u16);
    let mut objects = 0;
    while p + 4 <= d.len() && objects < 20000 {
        let ty = d[p + 1];
        p += 2;
        let children = wpg2_int(d, &mut p)?;
        let n = wpg2_int(d, &mut p)?;
        let r = d.get(p..p.checked_add(n)?)?;
        p += n;
        match ty {
            0x01 => {
                if r.get(4) != Some(&0) {
                    return None; // 32-bit coordinates
                }
                let (x1, y1, x2, y2) = (i16_at(r, 5)? as f64, i16_at(r, 7)? as f64, i16_at(r, 9)? as f64, i16_at(r, 11)? as f64);
                k = 1200.0 / (u16_at(r, 0)?.max(1) as f64);
                (x0, y0) = (x1.min(x2), y1.min(y2));
                let (w, h) = ((x2 - x1).abs() * k, (y2 - y1).abs() * k);
                if !(1.0..=32000.0).contains(&w) || !(1.0..=32000.0).contains(&h) {
                    return None;
                }
                size = Some((w as u16, h as u16));
            }
            0x02 => break,
            0x25 => pen = [*r.first()?, *r.get(1)?, *r.get(2)?],
            0x2B => pen_w = (u16_at(r, 0)? as f64 * k).clamp(1.0, 600.0),
            0x31 => {
                // a plain colour, or a gradient: its first colour
                let at = if r.first() == Some(&0) { 1 } else { 3 };
                brush = (r.get(at + 3) != Some(&0xFF)).then_some([*r.get(at)?, *r.get(at + 1)?, *r.get(at + 2)?]);
            }
            0x1A => {
                parts = children.min(4096);
                compound = u16_at(r, 0).unwrap_or(0) & 0xE000;
            }
            0x15 | 0x17 => {
                objects += 1;
                let Some(flags) = u16_at(r, 0) else { continue };
                let inherit = if parts > 0 { compound } else { 0 };
                parts = parts.saturating_sub(1);
                if flags & 0x00D5 != 0 {
                    continue; // a transformation that is not understood
                }
                let mut q = 2 + if flags & 0x20 != 0 { 2 } else { 0 };
                let (mut sx, mut sy, mut tx, mut ty2) = (1f64, 1f64, 0f64, 0f64);
                if flags & 0x02 != 0 {
                    let (Some(a), Some(b)) = (u32_at(r, q), u32_at(r, q + 4)) else { continue };
                    (sx, sy) = (a as i32 as f64 / 65536.0, b as i32 as f64 / 65536.0);
                    q += 8;
                }
                if flags & 0x08 != 0 {
                    let num = |o: usize| Some((u16_at(r, o)? as i64 | (u32_at(r, o + 2)? as i32 as i64) << 16) as f64 / 65536.0);
                    let (Some(a), Some(b)) = (num(q), num(q + 6)) else { continue };
                    (tx, ty2) = (a, b);
                    q += 12;
                }
                let Some(count) = u16_at(r, q).map(|c| c as usize) else { continue };
                let per = if ty == 0x17 { 3 } else { 1 };
                let Some(raw) = r.get(q + 2..q + 2 + 4 * per * count) else { continue };
                let pt = |o: usize| {
                    let (x, y) = (i16::from_le_bytes([raw[4 * o], raw[4 * o + 1]]) as f64, i16::from_le_bytes([raw[4 * o + 2], raw[4 * o + 3]]) as f64);
                    (((x * sx + tx) - x0) * k, ((y * sy + ty2) - y0) * k)
                };
                let flags = flags | inherit;
                let (framed, closed, filled) = (flags & 0x8000 != 0, flags & 0x4000 != 0, flags & 0x2000 != 0 && brush.is_some());
                let mut pts: Vec<(f64, f64)> = vec![];
                if ty == 0x15 {
                    pts.extend((0..count).map(pt));
                } else if count > 0 {
                    // every point with the control point before and behind it
                    pts.push(pt(1));
                    let segs = if closed { count } else { count - 1 };
                    for v in 0..segs {
                        let w = (v + 1) % count;
                        let (a, c1, c2, e) = (pt(3 * v + 1), pt(3 * v + 2), pt(3 * w), pt(3 * w + 1));
                        for s in 1..=8 {
                            let (t, u) = (s as f64 / 8.0, 1.0 - s as f64 / 8.0);
                            let f = |a: f64, b: f64, c: f64, d: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                            pts.push((f(a.0, c1.0, c2.0, e.0), f(a.1, c1.1, c2.1, e.1)));
                        }
                    }
                }
                pts.truncate(16000);
                if pts.len() < 2 || (!framed && !filled) {
                    continue;
                }
                let state = (filled as u8, brush.map_or(0, &mut index), framed as u8, index(pen), pen_w as u16);
                if (state.0, state.1) != (last.0, last.1) {
                    wpg1_rec(&mut body, 0x01, &[state.0, state.1]);
                }
                if (state.2, state.3, state.4) != (last.2, last.3, last.4) {
                    let w = state.4.to_le_bytes();
                    wpg1_rec(&mut body, 0x02, &[state.2, state.3, w[0], w[1]]);
                }
                last = state;
                let mut rec = (pts.len() as u16).to_le_bytes().to_vec();
                for (x, y) in &pts {
                    rec.extend((x.round().clamp(-32000.0, 32000.0) as i16).to_le_bytes());
                    rec.extend((y.round().clamp(-32000.0, 32000.0) as i16).to_le_bytes());
                }
                wpg1_rec(&mut body, if closed || filled { 0x08 } else { 0x06 }, &rec);
            }
            _ => {}
        }
    }
    let (w, h) = size?;
    if body.is_empty() {
        return None;
    }
    let mut out = vec![0xFF, b'W', b'P', b'C', 16, 0, 0, 0, 1, 0x16, 1, 0, 0, 0, 0, 0];
    let mut start = vec![1, 0];
    start.extend(w.to_le_bytes());
    start.extend(h.to_le_bytes());
    wpg1_rec(&mut out, 0x0F, &start);
    let mut map = vec![0, 0];
    map.extend((colours.len() as u16).to_le_bytes());
    map.extend(colours.iter().flatten());
    wpg1_rec(&mut out, 0x0E, &map);
    out.extend(body);
    wpg1_rec(&mut out, 0x10, &[]);
    Some(out)
}

/// "Times New Roman Regular", "Arial-WP", "Times New Roman Standaard" →
/// the family name.
fn clean_font_name(s: &str) -> String {
    let mut n = s.replace("-WP", "").trim().to_string();
    loop {
        let before = n.len();
        for suf in [" Regular", " Standaard", " Standard", " Normal", " Bold", " Italic", " Oblique", " Fett", " Kursiv", " Roman"] {
            if n.ends_with(suf) && !(suf == " Roman" && n.ends_with("New Roman")) {
                n.truncate(n.len() - suf.len());
                n = n.trim_end().to_string();
            }
        }
        if n.len() == before {
            break;
        }
    }
    n.trim_end_matches('-').trim().to_string()
}

fn attr_of(n: u8) -> Option<Attr> {
    Some(match n {
        0 => Attr::ExtraLarge,
        1 => Attr::VeryLarge,
        2 => Attr::Large,
        3 => Attr::Small,
        4 => Attr::Fine,
        5 => Attr::Superscript,
        6 => Attr::Subscript,
        7 => Attr::Outline,
        8 => Attr::Italic,
        9 => Attr::Shadow,
        10 => Attr::Redline,
        11 => Attr::DblUnderline,
        12 => Attr::Bold,
        13 => Attr::Strikeout,
        14 => Attr::Underline,
        15 => Attr::SmallCaps,
        _ => return None,
    })
}

/// Formatting state of the main text that may still go into the
/// document's initial format (before any text).
struct Fmt {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
    page: Option<(i32, i32)>,
    line_spacing: Option<u32>,
    init_lr: Option<(i32, i32)>,
    init_tb: Option<(i32, i32)>,
}

/// Justification byte of a cell, a column or the text.
/// A word of attribute bits of a cell or column as bits of `Attr`.
fn attr_bits(w: u16) -> u32 {
    (0..16u8).filter(|bit| w & (1 << bit) != 0).filter_map(attr_of).fold(0, |m, a| m | a.bit())
}

fn justify_of(j: u8) -> Justify {
    match j {
        1 => Justify::Full,
        4 => Justify::FullAll,
        2 => Justify::Center,
        3 | 5 => Justify::Right,
        _ => Justify::Left,
    }
}

/// What the tagged pieces of a cell's / row's end-of-line group say.
#[derive(Default, Clone)]
struct CellTags {
    /// row flags (0x04 = header row)
    row: u8,
    /// cell format: flags, justification, attributes, vertical alignment
    fmt: Option<(u8, u8, u16, u8)>,
    /// the codes of the cell's formula
    formula: Option<Vec<u8>>,
    /// number type: digits and options, kind and options, currency, own
    num: Option<[u8; 4]>,
    /// the number in the cell
    value: Option<f64>,
    /// columns (0x80 = covered from above), rows
    span: Option<(u8, u8)>,
    /// sides without a line: 1 left, 2 right, 4 top, 8 bottom
    no_line: u8,
    /// row: its height (with flag 2 of `row`: fixed), margin above and below the text
    row_h: u16,
    row_mar: [Option<u16>; 2],
    /// the row piece is there
    has_row: bool,
}

fn cell_tags(nd: &[u8]) -> CellTags {
    let mut t = CellTags::default();
    let Some(sd) = u16_at(nd, 0) else { return t };
    let mut q = 2 + sd as usize;
    let mut guard = 0;
    while q < nd.len() && guard < 64 {
        guard += 1;
        let f = nd[q];
        let size = match f {
            0x80 => 5,
            0x81 | 0x8E | 0x8F => u16_at(nd, q + 1).map(|v| v as usize).unwrap_or(0),
            0x82 | 0x83 | 0x85 => 4,
            0x84 => 9,
            0x86 => 10,
            0x87 | 0x88 => 6,
            0x89 => 11,
            0x8B | 0x8C => 3,
            0x8D => 1,
            _ => 0,
        };
        // every piece ends with its tag: anything else is not understood
        if size == 0 || q + size > nd.len() || nd[q + size - 1] != f {
            break;
        }
        let d = &nd[q + 1..q + size.max(2) - 1];
        match f {
            0x80 => (t.row, t.row_h, t.has_row) = (d[0], u16::from_le_bytes([d[1], d[2]]), true),
            0x82 => t.row_mar[0] = Some(u16::from_le_bytes([d[0], d[1]])),
            0x83 => t.row_mar[1] = Some(u16::from_le_bytes([d[0], d[1]])),
            0x84 => t.fmt = Some((d[0], d[1], u16::from_le_bytes([d[3], d[4]]), d[2])),
            0x81 if t.formula.is_none() => t.formula = d.get(4..d.len().saturating_sub(2)).map(|x| x.to_vec()),
            0x88 => t.num = Some([d[0], d[1], d[2], d[3]]),
            0x89 => t.value = Some(f64::from_le_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]])).filter(|x| x.is_finite()),
            0x85 => t.span = Some((d[0], d[1])),
            0x8B => t.no_line = d[0],
            _ => {}
        }
        q += size;
    }
    t
}

/// A number type as it stands in a cell (piece 0x88) or a column
/// definition: the digits behind the decimal point with 0x10 commas,
/// 0x20 round for calculation, 0x40 negative numbers in parentheses,
/// 0x80 with CR/DR; the kind (0 general, 1 integer, 2 fixed, 3 percent,
/// 4 currency, 5 accounting, 6 commas, 7 scientific, 8 date, 9 text) with
/// 0x20 currency symbol; 0x80 = the symbol at the left edge of the cell.
fn cell_num(b0: u8, b1: u8, b2: u8) -> Option<CellNum> {
    let kind = *NumKind::ALL.get((b1 & 0x0F) as usize)?;
    let mut n = CellNum::of(kind);
    if matches!(kind, NumKind::General | NumKind::Date | NumKind::Text) {
        return Some(n);
    }
    n.digits = b0 & 0x0F;
    n.commas = b0 & 0x10 != 0;
    n.round = b0 & 0x20 != 0;
    n.neg = [NegStyle::Minus, NegStyle::Paren, NegStyle::CrDr, NegStyle::CrDr][(b0 >> 6) as usize];
    n.cur_on = b1 & 0x20 != 0;
    n.cur_align = b2 & 0x80 != 0;
    Some(n)
}

/// The codes of a formula (piece 0x81 of a cell, a floating cell) as the
/// text of the formula, and whether it is only a number that was typed.
/// The codes stand in the order they were typed: 0x40 a cell (row and
/// column, counted from the formula's own cell), 0x30 a block (two cells),
/// 0x0A a name (size, 16-bit characters), 0x1E a number (8 bytes, then its
/// text as typed: size, characters), 0x09 a text, 0x01 `+`, 0x02 `-`,
/// 0x03 `*`, 0x04 `/`, 0x05 minus sign, 0x06 `%`, 0x0B `^`, 0x10 `!`,
/// 0x11 `&`, 0x12 `|`, 0x15 a comparison (see `COMPARE`), 0x16 `,`,
/// 0x17 `(`, 0x18 `)`, 0x0E three bytes for the `=` or `+` a formula was
/// typed with; every other code is a function with its `(` (see
/// `FUNCTIONS`).  Parentheses are
/// written wherever the order of 6.x (powers, then `* /`, then `+ -`)
/// is not plain left to right, so the formula says the same in both.
fn formula_text(tok: &[u8], r: i32, c: i32) -> Option<(String, bool)> {
    let mut f = Formula { d: tok, p: 0, r, c, depth: 0 };
    if f.d.first() == Some(&0x0E) {
        f.p = 4;
    }
    let plain = matches!(f.d.get(f.p), Some(0x1E)) && {
        let len = u16_at(f.d, f.p + 9).unwrap_or(0) as usize;
        let rest = f.d.get(f.p + 11 + len..).unwrap_or(&[1]);
        rest.is_empty() || rest == [0x06]
    };
    let (text, _) = f.expr(1)?;
    (f.p == f.d.len() && !text.is_empty() && text.len() < 2000).then_some((text, plain))
}

const COMPARE: [&str; 7] = ["", "=", "<>", ">", ">=", "<", "<="];

struct Formula<'a> {
    d: &'a [u8],
    p: usize,
    r: i32,
    c: i32,
    depth: u32,
}

impl Formula<'_> {
    /// `A1`: the cell `dr` rows and `dc` columns from the formula's.
    fn cell(&self, at: usize) -> Option<String> {
        let (row, col) = (self.r + i16_at(self.d, at)? as i32, self.c + i16_at(self.d, at + 2)? as i32);
        ((0..32000).contains(&row) && (0..702).contains(&col)).then(|| format!("{}{}", crate::tables::col_letter(col as usize), row + 1))
    }

    /// The binary operator at the cursor: its text, how strongly it
    /// binds, its size.
    fn operator(&self) -> Option<(&'static str, u8, usize)> {
        Some(match *self.d.get(self.p)? {
            0x01 => ("+", 3, 1),
            0x02 => ("-", 3, 1),
            0x03 => ("*", 4, 1),
            0x04 => ("/", 4, 1),
            0x0B => ("^", 5, 1),
            0x11 => ("&", 1, 1),
            0x12 => ("|", 1, 1),
            0x15 => (COMPARE.get(*self.d.get(self.p + 1)? as usize).filter(|c| !c.is_empty())?, 2, 2),
            _ => return None,
        })
    }

    /// An expression of operators that bind at least as strongly as
    /// `min`: its text, and how strongly its last operator binds (9: none).
    fn expr(&mut self, min: u8) -> Option<(String, u8)> {
        self.depth += 1;
        if self.depth > 40 {
            return None;
        }
        let mut left = self.operand()?;
        while let Some((op, prec, size)) = self.operator().filter(|o| o.1 >= min) {
            self.p += size;
            let right = self.expr(prec + 1)?;
            let l = if left.1 < prec { format!("({})", left.0) } else { left.0 };
            let r = if right.1 < 9 { format!("({})", right.0) } else { right.0 };
            left = (format!("{l}{op}{r}"), prec);
        }
        self.depth -= 1;
        Some(left)
    }

    fn operand(&mut self) -> Option<(String, u8)> {
        let t = *self.d.get(self.p)?;
        self.p += 1;
        let mut out = match t {
            0x05 | 0x10 => {
                let x = self.operand()?;
                let sign = if t == 0x05 { '-' } else { '!' };
                if x.1 < 9 { format!("{sign}({})", x.0) } else { format!("{sign}{}", x.0) }
            }
            0x17 => {
                let x = self.expr(1)?;
                if self.d.get(self.p) != Some(&0x18) {
                    return None;
                }
                self.p += 1;
                if x.1 < 9 { format!("({})", x.0) } else { x.0 }
            }
            0x40 => {
                let s = self.cell(self.p)?;
                self.p += 4;
                s
            }
            0x30 => {
                let s = format!("{}:{}", self.cell(self.p)?, self.cell(self.p + 4)?);
                self.p += 8;
                s
            }
            0x0A => {
                let n = u16_at(self.d, self.p)? as usize;
                let name = wp_words(self.d.get(self.p + 2..self.p + 2 + n)?);
                self.p += 2 + n;
                if name.is_empty() || !name.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '.' | ':')) {
                    return None;
                }
                name.to_uppercase()
            }
            0x1E => {
                let x = f64::from_le_bytes(self.d.get(self.p..self.p + 8)?.try_into().ok()?);
                let n = u16_at(self.d, self.p + 8)? as usize;
                let typed = self.d.get(self.p + 10..self.p + 10 + n)?;
                self.p += 10 + n;
                let typed: String = typed.iter().map(|&ch| ch as char).collect();
                if !typed.is_empty() && typed.chars().all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | 'e' | 'E' | '+' | '-')) { typed } else { crate::formula::exact(x) }
            }
            0x09 => {
                let n = u16_at(self.d, self.p)? as usize;
                let text = self.d.get(self.p + 2..self.p + 2 + n)?;
                self.p += 2 + n;
                format!("\"{}\"", text.iter().filter(|ch| (0x20..0x7F).contains(*ch) && **ch != b'"').map(|&ch| ch as char).collect::<String>())
            }
            _ => {
                let name = if matches!(t, 0x0C | 0x0D) {
                    self.p += 1;
                    function_name((t as u16) << 8 | *self.d.get(self.p - 1)? as u16)?
                } else {
                    function_name(t as u16)?
                };
                // the arguments, up to the closing parenthesis
                let mut args = vec![];
                loop {
                    match self.d.get(self.p)? {
                        0x18 => {
                            self.p += 1;
                            break;
                        }
                        0x16 => self.p += 1,
                        _ => args.push(self.expr(1)?.0),
                    }
                    if args.len() > 255 {
                        return None;
                    }
                }
                format!("{name}({})", args.join(","))
            }
        };
        // a per cent sign behind it
        while self.d.get(self.p) == Some(&0x06) {
            self.p += 1;
            out.push('%');
        }
        Some((out, 9))
    }
}

/// The functions of 6.x formulas by their code: one byte, or 0x0C / 0x0D
/// and a byte.  Those of 6.2 that take no more than a cell or two; the
/// others are not known, and a formula with one of them stays the text
/// the cell shows.
fn function_name(id: u16) -> Option<&'static str> {
    FUNCTIONS.iter().find(|f| f.0 == id).map(|f| f.1)
}

pub(crate) const FUNCTIONS: &[(u16, &str)] = &[
    (0x07, "SUM"), (0x14, "IF"),
    (0x0C01, "MINUS"), (0x0C02, "ABS"), (0x0C03, "INT"), (0x0C04, "SIGN"), (0x0C05, "NOT"), (0x0C06, "TRUE"), (0x0C07, "FALSE"), (0x0C08, "AND"),
    (0x0C09, "OR"), (0x0C0A, "AVE"), (0x0C0B, "COUNT"), (0x0C0C, "MIN"), (0x0C0D, "MAX"), (0x0C0E, "NA"), (0x0C0F, "ISNA"), (0x0C10, "TIME"),
    (0x0C11, "DATE"), (0x0C12, "FACT"), (0x0C13, "ROW"), (0x0C14, "COL"), (0x0D04, "SQRT"), (0x0D05, "PI"), (0x0D06, "EXP"), (0x0D07, "SIN"),
    (0x0D08, "COS"), (0x0D09, "TAN"), (0x0D0B, "ASIN"), (0x0D0C, "ACOS"), (0x0D0D, "ATAN"), (0x0D0F, "PV"), (0x0D11, "FV"), (0x0D12, "NPV"),
    (0x0D15, "ROUND"), (0x0D16, "STDEV"), (0x0D17, "CONCAT"), (0x0D19, "LENGTH"), (0x0D1B, "TEXT"), (0x0D1D, "MONTH"), (0x0D1E, "DAY"),
    (0x0D1F, "YEAR"), (0x0D20, "DATETEXT"), (0x0D22, "VAR"), (0x0D23, "RANDOM"), (0x0D24, "CURRENCY"), (0x0D26, "ISVALUE"), (0x0D27, "ISTEXT"),
    (0x0D28, "REPLACE"), (0x0D29, "RADIANS"), (0x0D2B, "SUBTRACT"), (0x0D2D, "FIND"), (0x0D2E, "LEFT"), (0x0D2F, "RIGHT"), (0x0D30, "UPPER"),
    (0x0D31, "LOWER"), (0x0D32, "PROPER"), (0x0D34, "CODE"), (0x0D35, "TRIM"), (0x0D36, "REPEAT"), (0x0D39, "DDB"), (0x0D3F, "DEGREES"),
    (0x0D40, "HOUR"), (0x0D41, "MINUTE"), (0x0D42, "SECOND"), (0x0D43, "HMS"), (0x0D44, "TIMETEXT"), (0x0D45, "TIMEVALUE"), (0x0D46, "PRODUCT"), (0x0D47, "QUOTIENT"),
    (0x0D48, "VARP"), (0x0D49, "STDEVP"), (0x0D4F, "ISERR"), (0x0D50, "ISERR2"), (0x0D51, "CHOOSE"),
];

/// One cell of the table being read, for its lines and fill.
struct CellRec {
    r: usize,
    c: usize,
    cols: usize,
    rows: usize,
    lines: [Option<LineStyle>; 4],
    fill: Option<u8>,
}

/// A table definition and what has been read of the table so far.
#[derive(Default)]
struct Tbl {
    /// default line and border where they are more than one of the seven
    /// line styles says (colours, thin thick …): tbllook.rs
    wide: crate::tables::tblx::TableX,
    widths: Vec<i32>,
    /// justification and attribute word of each column
    cols: Vec<(Justify, u16)>,
    /// border: left, right, top, bottom (`None` = the table has no border
    /// there: the cells' lines show)
    border: [Option<LineStyle>; 4],
    /// the default line of the cells (`None` = not known)
    line: Option<LineStyle>,
    fill: Option<u8>,
    pos: Option<TblPos>,
    cells: Vec<CellRec>,
    /// per row: is it a header row?
    header: Vec<bool>,
    /// grid column of the next cell
    col: usize,
    /// rows and cells have started
    open: bool,
    /// justification of the text before the table
    pre_just: Option<Justify>,
    /// attribute word of the current cell (set in the builder)
    attrs: u16,
    /// number type of each column
    col_num: Vec<Option<CellNum>>,
    /// attributes, decimal alignment and fixed width of each column
    colx: Vec<crate::tables::tblx::ColX>,
    /// the name given to the table
    name: Option<String>,
}

struct Parser<'c, 'a> {
    ctx: &'c Ctx<'a>,
    depth: u32,
    undo: bool,
    /// the table definition last read / the table being read
    tbl: Option<Tbl>,
    fmt: Fmt,
    /// is this the main text (initial format may be set)?
    main: bool,
    span_extra: usize,
    /// the text of a note (its style at the start is its number)
    note: bool,
    /// the drop cap last defined: lines, in the margin
    drop_cap: Option<(u8, bool)>,
    /// the options of the drop cap definition, and those last put into
    /// the document as a `[Drop Cap Def]`
    drop_opt: crate::fmt::DropOpt,
    drop_opt_out: crate::fmt::DropOpt,
    /// a hypertext link is open
    link: bool,
    /// the date format in force (D4/22)
    date_format: String,
    /// a paragraph / page border is on
    borders: [bool; 3],
    /// headers, footers and watermarks that were set
    hf_set: [bool; HF_KINDS],
    /// text columns are on
    cols_on: bool,
    /// page numbering is on
    page_numbers: bool,
    /// the tab settings before any text
    init_tabs: Option<TabSet>,
    /// the names of the styles met as paragraph styles (`DD/04`)
    para_styles: Vec<String>,
    /// first line indent, left and right paragraph margin in effect
    para: [i32; 3],
    para_spacing: u32,
    /// hyphenation zone, %
    hzone: (u8, u8),
    /// the outline definition in force (for a new paragraph number)
    outline: Option<ParNumDef>,
    /// decimal / align character, thousands separator
    dec: (char, char),
    /// the page is subdivided
    subdivided: bool,
    /// widow / orphan protection, a fixed line height, hyphenation is on
    /// ("off" says something only behind "on")
    on: [bool; 4],
    /// these are the codes of a `[Delay]`
    delayed: bool,
    /// `[Delay]` codes read whose codes have not come up in the text yet
    delays: u32,
    /// a floating cell is open
    float: bool,
    /// double-sided printing is on
    duplex: bool,
    /// line numbering is on
    line_numbers: bool,
    /// where the `[Value]` code of the current cell stands
    value_at: Option<usize>,
    /// pages are numbered in roman numerals
    roman: bool,
    /// … or how else: 0 numbers, 1 / 2 letters, 3 / 4 roman numerals
    num_meth: u8,
    /// where the last new page number stands in the text, and the number
    set_at: Option<(usize, u32)>,
}

impl<'c, 'a> Parser<'c, 'a> {
    fn new(ctx: &'c Ctx<'a>, depth: u32, main: bool) -> Self {
        let m = if main { 1200 } else { 0 };
        Parser {
            ctx,
            depth,
            undo: false,
            tbl: None,
            fmt: Fmt { left: m, right: m, top: m, bottom: m, page: None, line_spacing: None, init_lr: None, init_tb: None },
            main,
            span_extra: 0,
            note: false,
            drop_cap: None,
            drop_opt: crate::fmt::DropOpt::default(),
            drop_opt_out: crate::fmt::DropOpt::default(),
            link: false,
            date_format: "3 1, 4".into(),
            borders: [false; 3],
            hf_set: [false; HF_KINDS],
            cols_on: false,
            page_numbers: false,
            init_tabs: None,
            para_styles: vec![],
            para: [0; 3],
            para_spacing: 100,
            hzone: (10, 4),
            outline: None,
            dec: ('.', ','),
            subdivided: false,
            on: [false; 4],
            delayed: false,
            delays: 0,
            float: false,
            duplex: false,
            line_numbers: false,
            value_at: None,
            roman: false,
            num_meth: 0,
            set_at: None,
        }
    }
}

/// Has any text (or table) been written yet?
fn started(b: &Builder) -> bool {
    b.els.iter().any(|e| matches!(e, El::Ch(_) | El::Code(Code::TblDef { .. } | Code::Tab | Code::HRt | Code::HPg)))
}

impl Parser<'_, '_> {
    /// The text of a General Text packet (a header, a note, a comment);
    /// `note`: the text of a note, without its number.
    fn sub_text(&self, pid: u16, font: &FontSpec, note: bool) -> Vec<El> {
        let Some(t) = self.ctx.general_text(pid) else { return vec![] };
        if self.depth >= 4 {
            return vec![];
        }
        let mut b = Builder::new(font.clone());
        b.cell_hrts = true;
        b.font = font.clone();
        let mut p = Parser::new(self.ctx, self.depth + 1, false);
        p.note = note;
        p.run(&t, &mut b);
        p.finish(&mut b);
        b.finish()
    }

    /// May a format code go into the text (not into the document's
    /// initial format)?  Behind the first text, and in delayed codes.
    fn begun(&self, b: &Builder) -> bool {
        self.delayed || started(b)
    }

    /// The end of the text: what is still open is closed.
    fn finish(&mut self, b: &mut Builder) {
        if b.in_table() {
            self.end_table(b);
        }
        if std::mem::take(&mut self.link) {
            b.els.push(El::Code(Code::LinkEnd));
        }
        if std::mem::take(&mut self.float) {
            b.els.push(El::Code(Code::FltCellEnd));
        }
    }

    /// `D3/04`: tab settings.  A flag byte (1 = relative to the left
    /// margin), the margin the positions were counted from, the number of
    /// entries, then per entry a type (0 left, 1 centre, 2 right,
    /// 3 decimal, + 0x10 dot leader) and a position from the left edge of
    /// the paper — or 0x80 + n and a distance: n more tabs like the last.
    fn tab_set(nd: &[u8]) -> Option<TabSet> {
        let relative = nd.first()? & 1 != 0;
        let base = if relative { u16_at(nd, 1)? as i32 } else { 0 };
        let n = *nd.get(3)? as usize;
        let mut stops: Vec<TabStop> = vec![];
        for k in 0..n {
            let (Some(&ty), Some(v)) = (nd.get(4 + 3 * k), u16_at(nd, 5 + 3 * k)) else { break };
            if ty & 0x80 != 0 {
                let Some(last) = stops.last().copied() else { continue };
                for r in 1..=(ty & 0x7F) as i32 {
                    if stops.len() < 80 {
                        stops.push(TabStop { pos: last.pos + r * v as i32, ..last });
                    }
                }
            } else if stops.len() < 80 {
                let kind = match ty & 3 {
                    0 => TabKind::Left,
                    1 => TabKind::Center,
                    2 => TabKind::Right,
                    _ => TabKind::Decimal,
                };
                stops.push(TabStop { pos: v as i32 - base, kind, dot_leader: ty & 0x10 != 0 });
            }
        }
        Some(TabSet { stops, relative })
    }

    /// `D2/02`: text columns.  Type (0 newspaper, 1 balanced newspaper,
    /// 2 parallel, 3 parallel with block protect), the spacing between
    /// rows (16.16), the number of columns (fewer than 2 = columns off),
    /// then column, gutter, column …: a flag (1 = a fixed width) and the
    /// width, or the share of the room the fixed widths leave (/ 65536).
    fn columns(&mut self, nd: &[u8], b: &mut Builder) {
        let n = nd.get(5).copied().unwrap_or(0) as usize;
        if !(2..=24).contains(&n) {
            if std::mem::take(&mut self.cols_on) {
                b.code_before_text(Code::ColOff);
            }
            return;
        }
        let parts: Vec<(bool, i32)> = (0..2 * n - 1).filter_map(|k| Some((*nd.get(6 + 3 * k)? & 1 != 0, u16_at(nd, 7 + 3 * k)? as i32))).collect();
        if parts.len() != 2 * n - 1 {
            return;
        }
        let page = self.fmt.page.map_or(10200, |p| p.0);
        let fixed: i32 = parts.iter().filter(|p| p.0).map(|p| p.1).sum();
        let room = (page - self.fmt.left - self.fmt.right - fixed).max(n as i32 * 120) as i64;
        let mut x = self.fmt.left;
        let mut cols = vec![];
        for (k, (is_fixed, v)) in parts.iter().enumerate() {
            let w = if *is_fixed { *v } else { (room * *v as i64 / 65536) as i32 };
            if k % 2 == 0 {
                cols.push((x, x + w));
            }
            x += w;
        }
        let kind = match nd.first().copied().unwrap_or(0) {
            1 => ColKind::Balanced,
            2 => ColKind::Parallel,
            3 => ColKind::ParallelProtect,
            _ => ColKind::Newspaper,
        };
        if std::mem::take(&mut self.cols_on) {
            b.code_before_text(Code::ColOff);
        }
        b.code_before_text(Code::ColDef { kind, cols });
        b.code_before_text(Code::ColOn);
        self.cols_on = true;
    }

    fn start_row(&mut self, pids: &[u16], nd: &[u8], b: &mut Builder) {
        self.flush_span(b);
        let t = self.tbl.get_or_insert_with(Tbl::default);
        if !b.in_table() || !t.open {
            if b.in_table() {
                b.table_end();
            }
            t.open = true;
            t.pre_just = Some(b.just);
            b.table_start(t.widths.clone());
        }
        b.row();
        t.header.push(cell_tags(nd).row & 0x04 != 0);
        t.col = 0;
        self.new_cell(pids, nd, b);
    }

    fn next_cell(&mut self, pids: &[u16], nd: &[u8], b: &mut Builder) {
        if b.in_table() && self.tbl.as_ref().is_some_and(|t| t.open) {
            self.flush_span(b);
            self.new_cell(pids, nd, b);
        } else {
            self.start_row(pids, nd, b);
        }
    }

    /// A cell starts: its join, its lines and fill, the justification and
    /// attributes of its text.
    fn new_cell(&mut self, pids: &[u16], nd: &[u8], b: &mut Builder) {
        b.cell();
        let tags = cell_tags(nd);
        let ctx = self.ctx;
        let Some(t) = self.tbl.as_mut() else { return };
        let (r, c) = (t.header.len().saturating_sub(1), t.col);
        let (cs, rs) = tags.span.unwrap_or((1, 1));
        let covered = cs & 0x80 != 0;
        let cols = ((cs & 0x7F).max(1) as usize).min(64usize.saturating_sub(c).max(1));
        let rows = if covered { 1 } else { rs.max(1) as usize };
        if !covered {
            b.join(cols, rows);
            // name, number types, lock …, the number typed, the formula
            let mut codes = vec![];
            if (r, c) == (0, 0) {
                codes.extend(t.name.clone().map(|name| Code::TblName { name, cols: 0, rows: 0 }));
            }
            let all = t.col_num.first().copied().flatten().filter(|_| t.col_num.iter().all(|n| *n == t.col_num[0]));
            let column = t.col_num.get(c).copied().flatten();
            let own = tags.num.filter(|n| n[3] & 1 != 0).and_then(|n| cell_num(n[0], n[1], n[2])).filter(|n| n.kind != NumKind::General || column.is_some());
            codes.extend(own.map(|fmt| Code::NumType { scope: NumScope::Cell, fmt }));
            if r == 0 && all.is_none() {
                codes.extend(column.map(|fmt| Code::NumType { scope: NumScope::Column, fmt }));
            }
            if (r, c) == (0, 0) {
                codes.extend(all.map(|fmt| Code::NumType { scope: NumScope::Table, fmt }));
            }
            // attributes and decimal alignment of the cell (flag 1: its own
            // attributes, 2: its own justification), of its column (in
            // the first row), and the format of the row (in its first cell)
            {
                use crate::tables::tblx::{CellX, ColX, RowX, TblX};
                let colx = t.colx.get(c).copied().unwrap_or_default();
                let mut x = CellX::default();
                if let Some((flags, j, a, _)) = tags.fmt {
                    if flags & 0x01 != 0 {
                        x.attrs = Some(attr_bits(a));
                    }
                    if flags & 0x02 != 0 && (j & 7 == 5) != colx.dec {
                        x.dec = Some(j & 7 == 5);
                    }
                }
                if x != CellX::default() {
                    codes.push(Code::TblX(TblX::Cell(x)));
                }
                if r == 0 && colx != ColX::default() {
                    codes.push(Code::TblX(TblX::Col(colx)));
                }
                if c == 0 && tags.has_row {
                    // (a row with the table's margins above and below its
                    // text, 6.2's 0.1" and 0" as 5.1's: none of its own)
                    let def = crate::doc::TblOpt::default().pad;
                    let mar = [tags.row_mar[0].map_or(def[2], i32::from), tags.row_mar[1].map_or(def[3], i32::from)];
                    let rx = RowX { height: (tags.row & 0x02 != 0 && tags.row_h > 0).then_some(tags.row_h as i32), single: tags.row & 0x01 != 0, mar: (mar != [def[2], def[3]]).then_some(mar) };
                    if rx != RowX::default() {
                        codes.push(Code::TblX(TblX::Row(rx)));
                    }
                }
            }
            let (flags, valign) = tags.fmt.map_or((0, 0), |f| (f.0, f.3));
            let opt = CellOpt { lock: flags & 0x80 != 0, ignore: flags & 0x40 != 0, valign: [VAlign::Top, VAlign::Bottom, VAlign::Center][valign as usize % 3] };
            if opt != CellOpt::default() {
                codes.push(Code::CellOpt(opt));
            }
            let formula = tags.formula.as_deref().and_then(|f| formula_text(f, r as i32, c as i32));
            match (formula, tags.value) {
                // a number that was typed: kept where the cell has a number type
                (Some((_, true)), Some(x)) | (None, Some(x)) if own.or(column).is_some_and(|n| n.kind != NumKind::Text) => {
                    self.value_at = Some(b.els.len() + codes.len());
                    // (15 digits: what was typed, not what the binary number adds)
                    let x = format!("{x:.14e}").parse().unwrap_or(x);
                    codes.push(Code::NumVal { val: crate::formula::exact(x), shown: String::new() });
                }
                (Some((text, false)), _) => codes.push(Code::Formula(text)),
                _ => {}
            }
            b.els.extend(codes.into_iter().map(El::Code));
        }
        // the cells a join across covers are not in the file: they are
        // added behind this cell's text
        self.span_extra = cols - 1;
        t.col = c + cols;
        // (the attributes of cells and columns are stored as such, see above)
        let (col_just, _) = t.cols.get(c).copied().unwrap_or((Justify::Left, 0));
        let mut just = col_just;
        if let Some((flags, j, _, _)) = tags.fmt {
            if flags & 0x02 != 0 {
                just = if j & 7 == 5 { Justify::Left } else { justify_of(j) };
            }
        }
        // (a decimal aligned cell: its text is justified as the text before the table)
        let dec_here = match tags.fmt {
            Some((flags, j, _, _)) if flags & 0x02 != 0 => j & 7 == 5,
            _ => t.colx.get(c).is_some_and(|x| x.dec),
        };
        if dec_here {
            just = t.pre_just.unwrap_or(just);
        }
        let attrs = 0;
        if !covered {
            // prefix ids: line style top, left, bottom, right, fill style
            let mut rec = CellRec { r, c, cols, rows, lines: [None; 4], fill: None };
            for (slot, side) in [(1usize, 0usize), (3, 1), (0, 2), (2, 3)] {
                if tags.no_line & (1 << side) != 0 {
                    rec.lines[side] = Some(LineStyle::None);
                } else if let Some(&id) = pids.get(slot).filter(|id| **id != 0) {
                    rec.lines[side] = ctx.line_style(id);
                }
            }
            rec.fill = pids.get(4).filter(|id| **id != 0).and_then(|&id| ctx.fill_gray(id));
            if t.cells.len() < 65536 {
                t.cells.push(rec);
            }
        }
        b.just = just;
        Self::cell_attrs(t, attrs, b);
    }

    /// Switch the attributes of the cell's format on (and those of the
    /// cell before off).
    fn cell_attrs(t: &mut Tbl, attrs: u16, b: &mut Builder) {
        for bit in 0..16u8 {
            if (t.attrs ^ attrs) & (1 << bit) != 0 {
                if let Some(a) = attr_of(bit) {
                    b.set(a, attrs & (1 << bit) != 0);
                }
            }
        }
        t.attrs = attrs;
    }

    /// Table off: the text goes on as before the table, and the lines,
    /// fill and options that were read are stored.
    fn end_table(&mut self, b: &mut Builder) {
        self.flush_span(b);
        let Some(mut t) = self.tbl.take().filter(|t| t.open) else {
            b.table_end();
            return;
        };
        Self::cell_attrs(&mut t, 0, b);
        b.just = t.pre_just.unwrap_or(b.just);
        let nrows = t.header.len();
        let ncols = t.cells.iter().map(|x| x.c + x.cols).max().unwrap_or(0).max(t.widths.len());
        let mut info = TableIn::default();
        for (k, f) in info.frame.iter_mut().enumerate() {
            *f = if k < 4 { t.border[k].or(t.line) } else { t.line };
        }
        // Where two cells meet and both say what the line between them
        // is, the left / top side of the cell behind it counts (a side
        // set to "no line" gives way to a line of the other cell).
        let at: std::collections::HashMap<(usize, usize), usize> = t.cells.iter().enumerate().flat_map(|(k, x)| (0..x.rows.min(256)).flat_map(move |dr| (0..x.cols).map(move |dc| ((x.r + dr, x.c + dc), k)))).collect();
        for k in 0..t.cells.len() {
            let x = &t.cells[k];
            let stated = |side: usize, cells: Vec<(usize, usize)>| !cells.is_empty() && cells.iter().all(|rc| at.get(rc).is_some_and(|&o| o != k && t.cells[o].lines[side].is_some_and(|l| l != LineStyle::None)));
            let right = x.lines[1].is_some() && stated(0, (x.r..x.r + x.rows.min(256)).map(|r| (r, x.c + x.cols)).collect());
            let below = x.lines[3].is_some() && stated(2, (x.c..x.c + x.cols).map(|c| (x.r + x.rows, c)).collect());
            let x = &mut t.cells[k];
            if right {
                x.lines[1] = None;
            }
            if below {
                x.lines[3] = None;
            }
        }
        for x in &t.cells {
            let mut lines = x.lines;
            // the border of the table lies over the outer lines
            let outer = [x.c == 0, x.c + x.cols >= ncols, x.r == 0, x.r + x.rows >= nrows];
            for k in 0..4 {
                if outer[k] && t.border[k].is_some() {
                    lines[k] = None;
                }
            }
            let fill = x.fill.or(t.fill);
            if fill.is_some() || lines.iter().any(|l| l.is_some()) {
                let cell = info.cell(x.r, x.c);
                cell.lines = lines;
                cell.fill = fill;
            }
        }
        info.header_rows = t.header.iter().take_while(|h| **h).count();
        info.pos = t.pos;
        b.table_end_with(&info);
        if t.wide != Default::default() {
            if let Some(def) = b.els.iter().rposition(|e| matches!(e, El::Code(Code::TblDef { .. }))) {
                crate::tables::tblx::write_table(&mut b.els, def, t.wide);
            }
        }
    }

    /// `D4/2A`: a table definition.
    fn table_def(&mut self, pids: &[u16], nd: &[u8], b: &mut Builder) {
        if b.in_table() {
            self.end_table(b);
        }
        let mut t = Tbl::default();
        let id = |k: usize| pids.get(k).copied().filter(|id| *id != 0);
        // only a definition with its prefix ids says what the lines are
        if pids.len() >= 3 {
            t.border = id(1).and_then(|p| self.ctx.border(p)).unwrap_or([None; 4]);
            t.line = Some(id(2).and_then(|p| self.ctx.line_style(p)).unwrap_or(LineStyle::None));
            // (colours and the line styles of 6.x: kept beside the nearest of the seven)
            let special = |p: &crate::linefill::Pen| p.color.is_some() || p.style > crate::linefill::EXTRA_THICK;
            t.wide.line = id(2).and_then(|p| self.ctx.line_pen(p)).filter(special);
            if let Some(bp) = id(1).and_then(|p| self.ctx.packet(p)).filter(|p| p.ptype == PT_BORDER_STYLE) {
                let ids = self.ctx.children(bp).0;
                let mut sides = [crate::linefill::Pen::OFF; 4];
                for (k, s) in sides.iter_mut().enumerate() {
                    *s = ids.get(k).and_then(|&i| self.ctx.line_pen(i)).unwrap_or(crate::linefill::Pen::OFF);
                }
                if sides.iter().any(special) && pids.len() <= 5 {
                    t.wide.border = Some(crate::linefill::intern(crate::linefill::Deco { sides, ..crate::linefill::Deco::plain(0, 0) }));
                }
            }
            t.fill = id(4).and_then(|p| self.ctx.fill_gray(p));
            // border sides set one by one: the last two bytes say which
            // sides, and which of them have a line (their ids follow)
            if pids.len() > 5 && nd.len() >= 14 {
                let (set, have) = (nd[nd.len() - 2], nd[nd.len() - 1]);
                if set <= 0x0F && have & !set == 0 && have.count_ones() as usize == pids.len() - 5 {
                    let mut next = 5;
                    for side in 0..4 {
                        if set & (1 << side) == 0 {
                            continue;
                        }
                        t.border[side] = Some(LineStyle::None);
                        if have & (1 << side) != 0 {
                            t.border[side] = Some(self.ctx.line_style(pids[next]).unwrap_or(LineStyle::Single));
                            next += 1;
                        }
                    }
                }
            }
        }
        // a name of its own (not Table_A, Table_B … in their order)
        t.name = pids.iter().find_map(|&id| self.ctx.words(id, PT_TABLE_NAME, 4)).map(|n| n.trim().to_string()).filter(|n| {
            let l = n.to_ascii_lowercase();
            !n.is_empty() && !l.strip_prefix("table_").is_some_and(|x| !x.is_empty() && x.len() <= 2 && x.chars().all(|c| c.is_ascii_alphabetic()))
        });
        t.pos = match nd.get(1).copied().unwrap_or(0) {
            1 => Some(TblPos::Right),
            2 => Some(TblPos::Center),
            3 => Some(TblPos::Full),
            4 => u16_at(nd, 2).map(|d| TblPos::Set((d as i32).min(30000))),
            _ => None,
        };
        self.tbl = Some(t);
    }

    fn run(&mut self, d: &[u8], b: &mut Builder) {
        let mut i = 0;
        while i < d.len() {
            let c = d[i];
            match c {
                0x00 => i += 1,
                0x01..=0x20 => {
                    if !self.undo {
                        b.ch(EXT_INTL[(c - 1) as usize]);
                    }
                    i += 1;
                }
                0x21..=0x7F => {
                    if !self.undo {
                        b.ch(c as char);
                    }
                    i += 1;
                }
                0x80..=0xCF => {
                    if !self.undo {
                        self.single(c, b);
                    }
                    i += 1;
                }
                0xD0..=0xEF => {
                    let Some(size) = u16_at(d, i + 2).map(|s| s as usize) else { break };
                    let ok = size >= 8 && i + size <= d.len() && u16_at(d, i + size - 3) == Some(size as u16) && d[i + size - 1] == c;
                    if !ok {
                        i += 1;
                        continue;
                    }
                    let g = &d[i..i + size];
                    if !self.undo {
                        self.variable(g, b);
                    }
                    i += size;
                    // a formatted page number: the text and the numbers
                    // it is made of, up to D4/41
                    // (in a header, footer or note the plain page number
                    // stays the ^B character: read from its `DA/04`)
                    let mut plain = false;
                    if (g[0], g[1]) == (0xD4, 0x40) && !self.undo {
                        if let Some(end) = generated_end(d, i, (0xD4, 0x41)) {
                            let f = number_format(&d[i..end]);
                            plain = !self.main && f == "\u{2}";
                            if !plain {
                                b.code_fmt(Code::Fmt(crate::fmt::Fmt::InsertPgNum(f)));
                            }
                        }
                    }
                    // (inside deleted text every code is stepped over by its
                    // own length: a stretch of made text may go on behind it)
                    if self.undo {
                        continue;
                    }
                    // text the program made itself is left out
                    let note = self.note && !b.els.iter().any(|e| matches!(e, El::Ch(_)));
                    let mut close = generated(g[0], g[1], note);
                    if plain {
                        close = None;
                    }
                    // delayed codes where they took effect: left out if
                    // their `[Delay]` was read
                    if (g[0], g[1]) == (0xD1, 0x16) {
                        if self.delays > 0 {
                            self.delays -= 1;
                        } else {
                            close = None;
                        }
                    }
                    if let Some(end) = close.and_then(|close| generated_end(d, i, close)) {
                        i = end;
                    }
                }
                0xF0..=0xFE => {
                    let size = FIXED_SIZE[(c - 0xF0) as usize];
                    if i + size > d.len() || d[i + size - 1] != c {
                        i += 1;
                        continue;
                    }
                    let g = &d[i..i + size];
                    match c {
                        0xF0 if !self.undo => {
                            let (ch, set) = (g[1], g[2]);
                            if set == 0 {
                                if (0x20..0x7F).contains(&ch) {
                                    b.ch(ch as char);
                                }
                            } else {
                                b.text(&crate::wpchars::wp_to_string(set, ch as u16));
                            }
                        }
                        0xF1 => match g[1] {
                            0 => self.undo = true,
                            1 => self.undo = false,
                            _ => {}
                        },
                        0xF2 | 0xF3 if !self.undo => {
                            if let Some(a) = attr_of(g[1]) {
                                b.set(a, c == 0xF2);
                            }
                        }
                        _ => {}
                    }
                    i += size;
                }
                0xFF => i += 1,
            }
        }
    }

    fn single(&mut self, c: u8, b: &mut Builder) {
        match c {
            0x80 | 0xCD | 0xCE | 0xCF => b.ch(' '),
            0x81 => b.ch('\u{a0}'),
            0x82 | 0x83 => b.ch('\u{ad}'),
            0x84 => b.ch('-'),
            0x87 | 0xB7 | 0xB8 | 0xB9 | 0xCA | 0xCB | 0xCC => b.para(),
            // End Centering/Alignment (0x88 is the one 6.x puts in itself)
            0x89 => b.code_fmt(Code::Fmt(F::EndCenter)),
            0xB5 | 0xB6 | 0xC8 | 0xC9 => b.para(),
            0xB4 | 0xC7 => b.page(),
            0xBD | 0xBE | 0xBF => self.end_table(b),
            0xC0..=0xC5 => self.start_row(&[], &[], b),
            0xC6 => self.next_cell(&[], &[], b),
            _ => {}
        }
    }

    /// One variable-length group (`g` = the whole group, consistency
    /// already checked).
    fn variable(&mut self, g: &[u8], b: &mut Builder) {
        let (grp, sub, flags) = (g[0], g[1], g[4]);
        let end = g.len() - 3; // start of the closing size word
        let mut p = 5;
        let mut pids: Vec<u16> = vec![];
        if flags & 0x80 != 0 {
            let n = g.get(p).copied().unwrap_or(0) as usize;
            p += 1;
            for _ in 0..n {
                let Some(v) = u16_at(g, p) else { return };
                pids.push(v);
                p += 2;
            }
        }
        let Some(nd) = u16_at(g, p).map(|v| v as usize) else { return };
        p += 2;
        if p > end {
            return;
        }
        let body = &g[p..end];
        let w = |o: usize| u16_at(body, o);
        match grp {
            0xD0 => self.eol(sub, &pids, &body[..nd.min(body.len())], b),
            0xD1 => match sub {
                0 | 1 => {
                    if let Some(m) = w(0) {
                        let m = m as i32;
                        if sub == 0 { self.fmt.top = m } else { self.fmt.bottom = m }
                        if self.main && self.begun(b) {
                            // one code for the top and the bottom one
                            if matches!(b.els.last(), Some(El::Code(Code::TBMargin { .. }))) && !b.breaks_pending() {
                                b.els.pop();
                            }
                            b.code_before_text(Code::TBMargin { top: self.fmt.top, bottom: self.fmt.bottom });
                        } else if self.main {
                            self.fmt.init_tb = Some((self.fmt.top, self.fmt.bottom));
                        }
                    }
                }
                // paper size: at 3 the height, the width, two bytes, a
                // byte, then the name of the form as character words
                0x11 => {
                    if let (Some(h), Some(wd)) = (w(3), w(5)) {
                        if h > 1200 && wd > 1200 && self.main && !self.begun(b) {
                            self.fmt.page = Some((wd as i32, h as i32));
                        } else if h > 1200 && wd > 1200 && self.main {
                            let ty = wp_words(body.get(10..).unwrap_or(&[]));
                            let paper = crate::fmt::Paper { w: wd as i32, h: h as i32, ty: if ty.trim().is_empty() { "Standard".into() } else { ty.trim().to_string() }, labels: None };
                            b.code_before_text(Code::Fmt(F::Paper(paper)));
                        }
                    }
                }
                // page number position: 0 none, 1–3 top left / centre /
                // right, 4 top alternating, 5–8 the same at the bottom
                0x03 if self.main => {
                    if let Some(&pos) = body.get(7).filter(|p| **p <= 8) {
                        // "none" says something only behind a position
                        if pos > 0 || self.page_numbers {
                            b.code_before_text(Code::PageNumberPos(pos));
                        }
                        self.page_numbers = pos > 0;
                    }
                }
                0x10 if self.main => self.text_border(1, &pids, body, b),
                // centre the current page / the pages from here
                0x04 if self.main && body.first() == Some(&1) => b.code_before_text(Code::CenterPage),
                0x05 if self.main => {
                    let on = body.first() == Some(&1);
                    if on || self.on[3] {
                        b.code_before_text(Code::Fmt(F::CenterPages(on)));
                    }
                    self.on[3] = on;
                }
                // the room below headers (above footers): the distance,
                // then what it was before
                0x1A | 0x1B if self.main => {
                    if let Some(dist) = w(0).filter(|d| *d <= 12000) {
                        b.code_before_text(Code::Fmt(F::HfSep { footer: sub == 0x1B, dist: dist as i32 }));
                    }
                }
                // page number format: the packet holds it
                0x18 if self.main => {
                    if let Some(p) = pids.first().and_then(|&id| self.ctx.packet(id)).filter(|p| p.ptype == 0x62) {
                        let s = number_format_words(p.data);
                        if !s.is_empty() {
                            b.code_before_text(Code::Fmt(F::PgNumStyle(s)));
                        }
                    }
                }
                0x06 if self.main => {
                    let on = body.first() != Some(&0);
                    if on || self.on[0] {
                        b.code_before_text(Code::WidowOrphan(on));
                    }
                    self.on[0] = on;
                }
                // suppress on this page: 1 page numbering, 2 the page
                // number at the bottom centre instead, 4 header A, 8 header
                // B, 0x10 footer A, 0x20 footer B (0x40, 0x80 watermarks)
                0x02 if self.main => {
                    if let Some(&bits) = body.first().filter(|x| **x != 0) {
                        b.code_before_text(Code::Suppress(bits));
                    }
                }
                // delay codes: the number of pages at 2; the codes are the
                // text of a packet.  Where they took effect they stand in
                // the text again, between `D1/16` and `D1/17`.
                0x15 if self.main && self.depth < 3 => {
                    if let (Some(n), Some(t)) = (w(2).filter(|n| (1..1000).contains(n)), pids.first().and_then(|&id| self.ctx.general_text(id))) {
                        let mut inner = Builder::new(b.font.clone());
                        inner.cell_hrts = true;
                        let mut p = Parser::new(self.ctx, self.depth + 1, true);
                        p.delayed = true;
                        p.run(&t, &mut inner);
                        p.finish(&mut inner);
                        // (a box that waits for the next page is no code
                        // the program can delay: it is read where it lands)
                        let els = inner.finish();
                        if !els.is_empty() && els.iter().all(crate::pagex::delayable) {
                            b.code_before_text(Code::Fmt(F::Delay(n as u32, els)));
                            self.delays += 1;
                        }
                    }
                }
                // double-sided printing: 1 long edge, 2 short edge
                0x13 if self.main => {
                    if let Some(&k) = body.first().filter(|k| **k <= 2) {
                        if k > 0 || self.duplex {
                            b.code_before_text(Code::Fmt(F::Duplex(k)));
                        }
                        self.duplex = k > 0;
                    }
                }
                // subdivide page: columns, rows
                0x14 if self.main => {
                    if let (Some(&c), Some(&r)) = (body.first(), body.get(1)) {
                        let on = c as u32 * r as u32 > 1 && c <= 32 && r <= 32;
                        if on || self.subdivided {
                            b.code_before_text(Code::Fmt(F::Subdivide(on.then_some((c as u32, r as u32)))));
                        }
                        self.subdivided = on;
                    }
                }
                _ => {}
            },
            // a column border ("off" says something only behind one)
            0xD2 if sub == 3 => {
                let cb = self.ctx.col_border(&pids, body);
                if self.main && (cb.is_some() || self.borders[2]) {
                    self.borders[2] = cb.is_some();
                    b.code_before_text(Code::Fmt(F::ColBorder(cb)));
                }
            }
            0xD2 if sub == 2 => {
                if self.main && !b.in_table() {
                    self.columns(&body[..nd.min(body.len())], b);
                }
            }
            0xD2 => {
                if sub <= 1 {
                    if let Some(m) = w(0) {
                        let m = m as i32;
                        if sub == 0 { self.fmt.left = m } else { self.fmt.right = m }
                        self.lr_margins(b);
                    }
                }
            }
            0xD3 => match sub {
                0x01 => {
                    if let Some(v) = u32_at(body, 0) {
                        let ls = ((v as f64) / 65536.0 * 100.0).round() as u32;
                        if (50..=1000).contains(&ls) {
                            if self.main && !self.begun(b) {
                                self.fmt.line_spacing = Some(ls);
                            } else {
                                b.code_before_text(Code::LineSpacing(ls));
                            }
                        }
                    }
                }
                0x05 => {
                    if let Some(&j) = body.first() {
                        b.just = justify_of(j);
                    }
                }
                0x04 => {
                    if let Some(t) = Self::tab_set(&body[..nd.min(body.len())]) {
                        if self.main && !self.begun(b) {
                            self.init_tabs = Some(t);
                        } else {
                            b.code_before_text(Code::TabSet(t));
                        }
                    }
                }
                0x0F => self.text_border(0, &pids, body, b),
                // line height: 0 = automatic
                0x00 => {
                    if let Some(h) = w(0) {
                        if h > 0 || self.on[1] {
                            b.code_before_text(Code::Fmt(F::LnHeight((h > 0).then_some(h as i32))));
                        }
                        self.on[1] = h > 0;
                    }
                }
                // hyphenation zone, left / right: 2.5 to the per cent
                0x02 | 0x03 => {
                    if let Some(&v) = body.first() {
                        let pct = (v as u32 * 2 / 5).min(100) as u8;
                        if sub == 2 { self.hzone.0 = pct } else { self.hzone.1 = pct }
                        // one code for the left and the right one
                        if matches!(b.els.last(), Some(El::Code(Code::Fmt(F::HZone { .. })))) && !b.breaks_pending() {
                            b.els.pop();
                        }
                        b.code_before_text(Code::Fmt(F::HZone { left: self.hzone.0, right: self.hzone.1 }));
                    }
                }
                0x06 => {
                    let on = body.first() != Some(&0);
                    if on || self.on[2] {
                        b.code_before_text(Code::Hyphenation(on));
                    }
                    self.on[2] = on;
                }
                // outline: the definition packet with the numbers of
                // its eight levels
                0x0E => {
                    if let Some(def) = pids.first().and_then(|&id| self.ctx.outline(id)) {
                        self.outline = Some(def.clone());
                        b.code_before_text(Code::ParNumDef(def));
                    }
                }
                // force page: 1 odd, 2 even
                0x13 if self.main => match body.first() {
                    Some(1) => b.code_before_text(Code::Fmt(F::Force { odd: true })),
                    Some(2) => b.code_before_text(Code::Fmt(F::Force { odd: false })),
                    _ => {}
                },
                // line numbering: at 7 flags (1 on, 2 restart on each
                // page, 4 count blank lines), the position of the number,
                // the number to start with, the interval
                0x12 if self.main => {
                    let d = &body[..nd.min(body.len())];
                    if let (Some(&fl), Some(pos)) = (d.get(7), u16_at(d, 8)) {
                        let on = fl & 1 != 0;
                        if on || self.line_numbers {
                            let n = crate::fmt::LineNum { count_blank: fl & 4 != 0, every: u16_at(d, 12).unwrap_or(1).clamp(1, 999) as u32, pos: pos as i32, start: u16_at(d, 10).unwrap_or(1).max(1) as u32, restart: fl & 2 != 0 };
                            b.code_before_text(Code::Fmt(F::LnNum(on.then_some(n))));
                        }
                        self.line_numbers = on;
                    }
                }
                // paragraph margins: added to the left / right margin;
                // 0x0B the indent of the first line of a paragraph (a code
                // that says what was there already, as 6.x writes at the
                // top of a text, is left out)
                0x0B..=0x0D => {
                    if let Some(v) = i16_at(body, 0).map(|v| v as i32) {
                        let k = (sub - 0x0B) as usize;
                        if v != self.para[k] {
                            self.para[k] = v;
                            b.code_before_text(Code::Fmt(match sub {
                                0x0B => F::FirstIndent(v),
                                0x0C => F::ParaLeft(v),
                                _ => F::ParaRight(v),
                            }));
                        }
                    }
                }
                // paragraph spacing: lines as 16.16
                0x0A => {
                    if let Some(v) = u32_at(body, 0) {
                        let s = ((v as f64) / 65536.0 * 100.0).round() as u32;
                        if (1..=3000).contains(&s) && s != self.para_spacing {
                            self.para_spacing = s;
                            b.code_before_text(Code::Fmt(F::ParaSpacing(s)));
                        }
                    }
                }
                // drop cap: the number of characters (0 = the first
                // word), at 14 its height in lines (8.8), at 23 how far
                // it stands out into the margin (/ 65536)
                0x17 => {
                    let lines = (u16_at(body, 14).unwrap_or(0x300) as u32 + 0x80) >> 8;
                    let out = u16_at(body, 23).unwrap_or(0) as u32;
                    // (all of it in the margin is the [Drop Cap:n,Margin] of this program)
                    let pct = ((out * 100 + 0x8000) >> 16).min(100) as u8;
                    self.drop_cap = Some((lines.clamp(2, 9) as u8, pct >= 100));
                    self.drop_opt.chars = body.first().copied().unwrap_or(1).min(crate::fmt::DropOpt::MAX_CHARS);
                    self.drop_opt.pct = if pct >= 100 { 0 } else { pct };
                    self.drop_opt.wrap = body.get(25).is_none_or(|f| f & 8 == 0);
                    // the attributes of the cap: which are set (at 1) and on (at 3)
                    let bits = u16_at(body, 1).unwrap_or(0) & u16_at(body, 3).unwrap_or(0);
                    self.drop_opt.attrs = AttrSet((0..16).filter(|n| bits & (1 << n) != 0).filter_map(attr_of).fold(0, |m, a| m | a.bit()));
                }
                _ => {}
            },
            0xD4 => match sub {
                // the file name (1: with its path); the name as it was
                // last shown follows, up to D4/2F
                0x2E => b.code_fmt(Code::Fmt(F::FileName { path: body.first() == Some(&1) })),
                // POSTNET bar code: its digits from 7 on, up to a 0
                0x30 => {
                    let digits: String = body.iter().skip(7).take_while(|c| **c != 0).filter(|c| c.is_ascii_digit()).map(|c| *c as char).collect();
                    if !digits.is_empty() {
                        b.code_fmt(Code::Fmt(F::BarCode(digits)));
                    }
                }
                // dot leader: the character (character, set), the spaces
                // between two
                0x1E => {
                    if let Some(ch) = u16_at(body, 0).and_then(wp_char) {
                        b.code_before_text(Code::Fmt(F::DotLeader { ch, spaces: body.get(2).copied().unwrap_or(1).min(20) }));
                    }
                }
                // font: the typeface of the descriptor packet (the first
                // word is the size in effect, which stays; flags 0x07 /
                // 0x06 = the start / end of a font change that is taken
                // back: the end names the font to go back to)
                0x1A => {
                    let name = pids.first().and_then(|&pid| self.ctx.font_name(pid)).filter(|n| !n.is_empty());
                    if let Some(n) = name {
                        b.font.name = n;
                    }
                }
                0x1B => {
                    if let Some(s) = w(0).filter(|s| *s > 0 && *s < 30000) {
                        b.font.size_cpt = s as u32 * 2;
                    }
                }
                // comment: a packet that names the packet with its text
                0x1D => {
                    let text = pids.first().and_then(|&pid| self.ctx.packet(pid)).filter(|p| p.ptype == PT_COMMENT).and_then(|p| self.ctx.children(p).0.first().copied());
                    if let Some(pid) = text {
                        let els = self.sub_text(pid, &b.font.clone(), false);
                        b.code_before_text(Code::Comment(crate::comments::rich_text(&els).replace('\u{2}', "")));
                    }
                }
                // bookmark (one without a name is the QuickMark)
                0x25 => {
                    if let Some(name) = pids.first().and_then(|&pid| self.ctx.words(pid, PT_BOOKMARK, 4)) {
                        b.code_before_text(Code::Bookmark(if name.is_empty() { "QuickMark".into() } else { name }));
                    }
                }
                // hypertext: the document and the bookmark to jump to
                0x34 => {
                    let part = |k: usize, ptype: u8| pids.get(k).and_then(|&pid| self.ctx.words(pid, ptype, 0)).unwrap_or_default();
                    let (file, mark) = (part(0, PT_FILE_NAME), part(1, PT_BOOKMARK_NAME));
                    if !file.is_empty() || !mark.is_empty() {
                        if self.link {
                            b.els.push(El::Code(Code::LinkEnd));
                        }
                        b.code_before_text(Code::Link(if mark.is_empty() { file } else { format!("{file}#{mark}") }));
                        self.link = true;
                    }
                }
                0x36 => {
                    if std::mem::take(&mut self.link) {
                        b.els.push(El::Code(Code::LinkEnd));
                    }
                }
                0x42 | 0x43 => b.set(Attr::Hidden, sub == 0x42),
                // floating cell: 14 bytes, the size of the formula, its
                // codes; the result follows up to `D4/45`
                0x44 => {
                    let n = w(14).unwrap_or(0) as usize;
                    let text = body.get(16..16 + n).and_then(|f| formula_text(f, 0, 0)).map_or(String::new(), |f| f.0);
                    b.code_fmt(Code::FltCell(text));
                    self.float = true;
                }
                0x45 => {
                    if std::mem::take(&mut self.float) {
                        b.code_fmt(Code::FltCellEnd);
                    }
                }
                // decimal / align character, thousands separator
                0x00 | 0x01 => {
                    if let Some(c) = w(0).and_then(wp_char) {
                        if sub == 0 { self.dec.0 = c } else { self.dec.1 = c }
                        // one code for the two characters
                        if matches!(b.els.last(), Some(El::Code(Code::Fmt(F::DecAlign { .. })))) && !b.breaks_pending() {
                            b.els.pop();
                        }
                        b.code_before_text(Code::Fmt(F::DecAlign { dec: self.dec.0, thou: self.dec.1 }));
                    }
                }
                // advance, across (`04`) / down (`05`): 0 = from the
                // cursor (negative: left / up), 1 = from the edge of the page
                0x04 | 0x05 => {
                    if let (Some(&how), Some(v)) = (body.first(), i16_at(body, 1)) {
                        use crate::fmt::Adv;
                        let v = v as i32;
                        let adv = match (sub, how, v < 0) {
                            (4, 0, false) => Adv::Right,
                            (4, 0, true) => Adv::Left,
                            (4, ..) => Adv::ToPos,
                            (_, 0, false) => Adv::Down,
                            (_, 0, true) => Adv::Up,
                            _ => Adv::ToLine,
                        };
                        b.code_fmt(Code::Fmt(F::Adv(adv, v.abs())));
                    }
                }
                // overstrike: the characters, as character words
                0x29 => {
                    // (a word of set 0xFC is an attribute code: 0x66 + its
                    // number turns it on, 0x76 + its number off)
                    use crate::ovrstk::Item;
                    let mut items = vec![];
                    for k in 0..(body.len() / 2).min(1024) {
                        let Some(w) = u16_at(body, 2 * k).filter(|w| *w != 0) else { break };
                        match ((w >> 8) as u8, (w & 0xFF) as u8) {
                            (0xFC, n @ 0x66..=0x75) => items.extend(attr_of(n - 0x66).map(Item::On)),
                            (0xFC, n @ 0x76..=0x85) => items.extend(attr_of(n - 0x76).map(Item::Off)),
                            (0xFC, _) => {}
                            _ => items.extend(wp_words(&w.to_le_bytes()).chars().map(Item::Ch)),
                        }
                    }
                    if items.iter().any(|i| matches!(i, Item::Ch(_))) {
                        b.code_fmt(Code::Fmt(F::Ovrstk(crate::ovrstk::build(&items))));
                    }
                }
                // date code (the date as it was last shown follows up to
                // `D4/21`); its format is that of the last D4/22, or the one
                // of the program as it comes
                0x20 => b.code_fmt(Code::DateCode(self.date_format.clone())),
                // date format: the language, then words: `FAnn` a part of
                // the date, others characters (measured on 6.2)
                0x22 => {
                    use crate::datefmt51::{Part, from_code6, from_parts};
                    let mut v = vec![];
                    for k in 1..(body.len() / 2).min(256) {
                        match u16_at(body, 2 * k) {
                            Some(0) | None => break,
                            Some(w) if w >> 8 == 0xFA => v.extend(from_code6(w as u8)),
                            // (a digit as text has no place in our formats)
                            Some(w) => v.extend(wp_words(&w.to_le_bytes()).chars().filter(|c| !c.is_ascii_digit()).map(Part::Text)),
                        }
                    }
                    self.date_format = from_parts(&v).unwrap_or_else(|| "3 1, 4".into());
                }
                // paragraph number of an outline: a hash, then the level
                // (from 0)
                0x32 => {
                    let level = body.get(2).map(|l| l.saturating_add(1)).filter(|l| *l <= 8);
                    b.code_fmt(Code::ParNum(level));
                }
                // language: two letters
                0x1C => {
                    if let Some(l) = body.get(..2).filter(|l| l.iter().all(|c| c.is_ascii_alphabetic())) {
                        b.code_before_text(Code::Fmt(F::Lang(String::from_utf8_lossy(l).to_uppercase())));
                    }
                }
                // conditional end of page: lines to keep together
                0x1F => {
                    if let Some(&n) = body.first().filter(|n| **n > 0) {
                        b.code_before_text(Code::Fmt(F::CndlEop(n as u32)));
                    }
                }
                0x2A => self.table_def(&pids, &body[..nd.min(body.len())], b),
                0x2C => {
                    if let (Some(t), Some(wd)) = (self.tbl.as_mut().filter(|t| !t.open), w(1)) {
                        if t.widths.len() < 64 {
                            t.widths.push(wd as i32);
                            t.cols.push((justify_of(body.get(11).copied().unwrap_or(0) & 7), w(7).unwrap_or(0)));
                            // (decimal align is the column's own setting, not a justification of its text)
                            if body.get(11).is_some_and(|j| j & 7 == 5) {
                                if let Some(x) = t.cols.last_mut() {
                                    x.0 = Justify::Left;
                                }
                            }
                            // flag 1: fixed width; the byte of the justification: 5 decimal
                            // align, 8 its position is a distance (the word behind it),
                            // else the digits in the upper half
                            use crate::tables::tblx::{ColX, DecPos};
                            let al = body.get(11).copied().unwrap_or(0x20);
                            let pos = if al & 8 != 0 { DecPos::Dist(w(12).unwrap_or(0) as i32) } else { DecPos::Digits(if al >> 4 == 0 { 2 } else { al >> 4 }) };
                            t.colx.push(ColX { attrs: attr_bits(w(7).unwrap_or(0)), dec: al & 7 == 5, pos, fixed: body.first().is_some_and(|f| f & 1 != 0), just: None });
                            t.col_num.push(body.get(14..17).and_then(|n| cell_num(n[0], n[1], n[2])).filter(|n| n.kind != NumKind::General));
                        }
                    }
                }
                _ => {}
            },
            // header A, B, footer A, B, watermark A, B
            0xD6 if (sub as usize) < HF_KINDS && self.main => {
                let occ = match body.first().copied().unwrap_or(0) & 3 {
                    0 => Occurrence::Discontinue,
                    1 => Occurrence::Odd,
                    2 => Occurrence::Even,
                    _ => Occurrence::Every,
                };
                if occ == Occurrence::Discontinue {
                    // "off" says something only behind one that is on
                    if std::mem::take(&mut self.hf_set[sub as usize]) {
                        b.head_foot(sub, occ, vec![]);
                    }
                } else if let Some(&pid) = pids.first() {
                    let els = self.sub_text(pid, &b.font.clone(), false);
                    b.head_foot(sub, occ, els);
                    self.hf_set[sub as usize] = true;
                }
            }
            // counters (sub 0; the packet named is the counter): D8 set
            // (how many levels, the first of them from 0, a value each),
            // D9 method (level, method), DA shown (level), DB raise and
            // DC lower (level)
            0xD8..=0xDC if sub == 0 => {
                if let Some((name, _)) = pids.first().and_then(|&pid| self.ctx.counter(pid)) {
                    use crate::counters::CountOp;
                    let max = crate::counters::MAX_LEVELS as u8;
                    let lv = |k: usize| body.get(k).copied().unwrap_or(0).min(max - 1) + 1;
                    let put = |b: &mut Builder, level: u8, op: CountOp| {
                        let c = Code::Fmt(F::Counter { name: name.clone(), level, op });
                        if op == CountOp::Disp { b.code_fmt(c) } else { b.code_before_text(c) }
                    };
                    match grp {
                        0xD8 => {
                            let (n, first) = (body.first().copied().unwrap_or(0), body.get(1).copied().unwrap_or(0));
                            for k in 0..n.min(max) {
                                if let (Some(v), true) = (u16_at(body, 2 + 2 * k as usize), first + k < max) {
                                    put(b, first + k + 1, CountOp::Set(v as u32));
                                }
                            }
                        }
                        0xD9 => put(b, lv(0), CountOp::Method(body.get(1).copied().unwrap_or(0).min(4))),
                        0xDA => put(b, lv(0), CountOp::Disp),
                        0xDB => put(b, lv(0), CountOp::Inc),
                        _ => put(b, lv(0), CountOp::Dec),
                    }
                }
            }
            0xD7 if sub == 0 || sub == 2 => {
                if let Some(&pid) = pids.first() {
                    let els = self.sub_text(pid, &b.font.clone(), true);
                    b.note(if sub == 0 { NoteKind::Foot } else { NoteKind::End }, els);
                }
            }
            // new paragraph number (`D8/06`: how many levels, the first of
            // them, for each the number before the one that comes next):
            // the definition in force, starting there
            0xD8 if sub == 6 => {
                let (n, first) = (body.first().copied().unwrap_or(0) as usize, body.get(1).copied().unwrap_or(0) as usize);
                let mut def = self.outline.clone().unwrap_or_else(crate::styles::default_def);
                for k in 0..n.min(8) {
                    if let (Some(v), Some(l)) = (u16_at(body, 2 + 2 * k), def.levels.get_mut(first + k)) {
                        l.start = if v == 0xFFFF { crate::styles::GO_ON } else { v as u32 + 1 };
                    }
                }
                // (right behind its definition: one code)
                if matches!(b.els.last(), Some(El::Code(Code::ParNumDef(_)))) && !b.breaks_pending() {
                    b.els.pop();
                }
                self.outline = Some(def.clone());
                b.code_before_text(Code::ParNumDef(def));
            }
            // new page number
            0xD8 if sub == 2 && self.main => {
                if let Some(n) = w(2).filter(|n| *n > 0) {
                    self.page_number(Some(n as u32), b);
                    // (a new number keeps letters and capital roman numerals)
                    if matches!(self.num_meth, 1 | 2 | 4) {
                        b.code_before_text(Code::Fmt(F::PgNum { which: 0, op: crate::fmt::NumOp::Method(crate::fmt::NumMethod::from_index(self.num_meth as usize)) }));
                    }
                }
            }
            // secondary page, chapter and volume number: a new number
            0xD8 if (3..=5).contains(&sub) && self.main => {
                if let Some(n) = w(2) {
                    b.code_before_text(Code::Fmt(F::PgNum { which: sub - 2, op: crate::fmt::NumOp::Set(n as u32) }));
                }
            }
            // … how it is written (0 numbers, 1 / 2 letters, 3 / 4 roman
            // numerals), one more (DB), one less (DC)
            0xD9 if (3..=5).contains(&sub) && self.main => {
                if let Some(&m) = body.get(1).filter(|m| **m <= 4) {
                    b.code_before_text(Code::Fmt(F::PgNum { which: sub - 2, op: crate::fmt::NumOp::Method(crate::fmt::NumMethod::from_index(m as usize)) }));
                }
            }
            0xDB | 0xDC if (2..=5).contains(&sub) && self.main => {
                b.code_before_text(Code::Fmt(F::PgNum { which: sub - 2, op: if grp == 0xDB { crate::fmt::NumOp::Inc } else { crate::fmt::NumOp::Dec } }));
            }
            // the page number in letters or capital roman numerals
            0xD9 if sub == 2 && self.main && body.first() == Some(&0) && (matches!(body.get(1), Some(1 | 2 | 4)) || matches!(self.num_meth, 1 | 2 | 4)) => {
                let m = body.get(1).copied().unwrap_or(0).min(4);
                if m != self.num_meth {
                    self.num_meth = m;
                    self.roman = m == 3;
                    b.code_before_text(Code::Fmt(F::PgNum { which: 0, op: crate::fmt::NumOp::Method(crate::fmt::NumMethod::from_index(m as usize)) }));
                }
            }
            // page numbering method: the level (0 = the page number), then
            // 0 numbers, 1 / 2 letters, 3 / 4 roman numerals
            0xD9 if sub == 2 && self.main && body.first() == Some(&0) => {
                let roman = matches!(body.get(1), Some(3 | 4));
                self.num_meth = body.get(1).copied().unwrap_or(0).min(4);
                if roman != self.roman {
                    self.roman = roman;
                    self.page_number(None, b);
                }
            }
            // the page number in the text (the number as it was last
            // shown follows, up to DA/05)
            // the secondary page, chapter or volume number in the text
            0xDA if matches!(sub, 6 | 8 | 0x0A) => b.code_fmt(Code::Fmt(crate::fmt::Fmt::PgNum { which: (sub - 4) / 2, op: crate::fmt::NumOp::Disp })),
            0xDA if sub == 4 => {
                if self.main {
                    b.code_fmt(Code::Fmt(crate::fmt::Fmt::PgNum { which: 0, op: crate::fmt::NumOp::Disp }));
                } else {
                    // in a header or footer: the ^B character, written
                    // where a code with the text's formatting would go
                    b.code_fmt(Code::HardSpace);
                    if let Some(e) = b.els.last_mut() {
                        *e = El::Ch('\u{2}');
                    }
                }
            }
            // the first character(s) of a paragraph with a drop cap
            0xE2 if sub == 5 => {
                let (lines, margin) = self.drop_cap.unwrap_or((3, false));
                if !b.in_table() {
                    if self.drop_opt != self.drop_opt_out {
                        self.drop_opt_out = self.drop_opt.clone();
                        b.code_fmt(Code::Fmt(crate::fmt::Fmt::DropCapOpt(Box::new(self.drop_opt.clone()))));
                    }
                    b.code_fmt(Code::Fmt(crate::fmt::Fmt::DropCap { lines, margin }));
                }
            }
            // styles: `DD/00` … `01` the codes a character style switches on
            // with, `02` … `03` those it ends with; `04` … `05`, `06` … `07`
            // and `08` … `09` the same for a paragraph style (its end holds
            // the hard return); `0A` … `0B` an open style.  The codes stand
            // in the text, so the style is only named here.
            0xDD if matches!(sub, 0 | 2 | 4 | 8 | 0x0A) => {
                if let Some((name, _)) = pids.first().and_then(|&id| self.ctx.style_name(id)) {
                    if sub == 4 && !self.para_styles.contains(&name) {
                        self.para_styles.push(name.clone());
                    }
                    match sub {
                        0 | 4 => b.code_before_text(Code::StyleOn(name)),
                        2 | 8 => b.code(Code::StyleOff(name)),
                        _ => b.code_before_text(Code::OpenStyle(name)),
                    }
                }
            }
            // merge codes: `DE/00`–`1D` the commands without parameters,
            // from `DE/30` pairs (even: the command, odd: its end) with the
            // parameters as text between them, `;` between two parameters
            0xDE => {
                if let Some((name, end)) = crate::merge::wp6_code(sub) {
                    if !end {
                        b.code(Code::Merge(name.into()));
                    } else if crate::merge::has_params(name) {
                        b.code(Code::Merge("\u{1}".into()));
                    }
                }
            }
            0xDF if sub <= 2 => self.gbox(sub, &pids, &body[..nd.min(body.len())], b),
            0xDF if sub == 3 => {
                if let Some(mut l) = gline(&body[..nd.min(body.len())]) {
                    self.ctx.gline_pen(&mut l, &pids, body);
                    b.code_before_text(Code::GLine(l));
                }
            }
            0xE0 => {
                // tab group: the type is in the upper five bits
                if flags & 0x40 != 0 {
                    return; // "ignore function"
                }
                // the lower bits: 1 = a tab of the tab settings (else a
                // hard tab), 2 = with dot leader
                let hard = |kind: TabKind| if sub & 1 != 0 { Code::Tab } else { Code::Fmt(crate::fmt::Fmt::HardTab(kind)) };
                match sub >> 3 {
                    0x00 => b.code(Code::MarRel),
                    0x06 => b.code(Code::Indent),
                    0x07 => b.code(Code::DblIndent),
                    0x08 | 0x09 if sub & 2 != 0 => b.code(Code::CenterDot),
                    0x08 | 0x09 => b.code(Code::Center),
                    0x10 if sub & 2 != 0 => b.code(Code::FlushRightDot),
                    0x10 => b.code(Code::FlushRight),
                    0x0A => b.code_fmt(hard(TabKind::Center)),
                    0x12 => b.code_fmt(hard(TabKind::Right)),
                    0x1A => b.code_fmt(hard(TabKind::Decimal)),
                    0x02 if sub & 1 == 0 => b.code_fmt(hard(TabKind::Left)),
                    _ => b.code_fmt(Code::Tab),
                }
            }
            _ => {}
        }
    }

    /// `DF/00`–`02`: a graphics box attached to a character, a paragraph,
    /// a page.  Prefix ids: the box style, then the graphics file name
    /// packet or the text of the box, then the text of the caption.  Data:
    /// 14 bytes, the size of the rest, the size of what the box changes of
    /// its style, a word that says which pieces `size, data` follow:
    /// 0x4000 position and size, 0x2000 contents, 0x1000 caption, 0x0200
    /// text flow.
    fn gbox(&mut self, sub: u8, pids: &[u16], nd: &[u8], b: &mut Builder) {
        use crate::gfx::*;
        if self.depth >= 4 {
            return;
        }
        let ctx = self.ctx;
        let mut look = pids.iter().find_map(|&id| ctx.box_style(id)).unwrap_or_default();
        let flags = u16_at(nd, 18).unwrap_or(0);
        let pieces = sized_blocks(nd.get(20..).unwrap_or(&[]));
        let mut next = pieces.iter();
        for bit in (0..16).rev() {
            if flags & (1 << bit) == 0 {
                continue;
            }
            let Some(d) = next.next() else { break };
            let sf = u16_at(d, 0).unwrap_or(0);
            match bit {
                14 => look.position(sf, d.get(2..).unwrap_or(&[])),
                13 => {
                    let mut p = 2;
                    if sf & 0x4000 != 0 {
                        look.content = d.get(2).copied().unwrap_or(look.content);
                        p += 1;
                    }
                    // content options: the bits that are said, their values
                    if let (true, Some(&mask), Some(&val)) = (sf & 0x3000 == 0x1000, d.get(p), d.get(p + 1)) {
                        look.cpos = (val & mask, mask);
                    }
                }
                // caption options: flags and offset, kind of width and width
                12 => {
                    let mut p = 2 + if sf & 0x8000 != 0 { 2 } else { 0 };
                    if sf & 0x4000 != 0 {
                        look.cap = d.get(p).copied().zip(u16_at(d, p + 1));
                        p += 3;
                    }
                    if sf & 0x2000 != 0 {
                        look.capw = d.get(p).copied().zip(u16_at(d, p + 1));
                    }
                }
                // (a mask and the bits it changes: the low four the side,
                // 0x10 contour)
                9 if sf & 0x4000 != 0 => {
                    if let (Some(&mask), Some(&val)) = (d.get(2), d.get(3)) {
                        look.wrap = look.wrap & !mask | val & mask;
                    }
                }
                _ => {}
            }
        }
        let graphic = pids.iter().find_map(|&id| ctx.graphic(id));
        let mut texts = pids.iter().copied().filter(|&id| ctx.packet(id).is_some_and(|p| p.ptype == PT_GENERAL_TEXT));
        if graphic.is_some() && look.content == 0 {
            look.content = 3;
        }
        let kind = match (look.system, look.content) {
            (Some(0 | -6), _) => BoxKind::Figure,
            (Some(-1), _) => BoxKind::Table,
            (Some(-2), _) => BoxKind::Text,
            (Some(-3 | -5), _) => BoxKind::User,
            (Some(-4 | -7), _) | (_, 4) => BoxKind::Equation,
            (_, 1) => BoxKind::Text,
            _ => BoxKind::Figure,
        };
        let mut g = GBox::new(kind);
        g.contents = Contents::Empty;
        g.anchor = [Anchor::Char, Anchor::Para, Anchor::Page][sub as usize % 3];
        let font = b.font.clone();
        match look.content {
            1 | 4 => {
                let els = texts.next().map(|id| self.sub_text(id, &font, true)).unwrap_or_default();
                if look.content == 4 {
                    g.contents = Contents::Equation;
                    g.equation = crate::fmt_build::plain(&els).replace(['\n', '\r'], " ");
                } else {
                    g.contents = Contents::Text;
                    g.text = els;
                }
            }
            2 | 3 => {
                g.contents = Contents::Image;
                if let Some((name, data)) = graphic {
                    g.file = name;
                    g.data = data.and_then(picture).map(std::sync::Arc::new);
                }
            }
            _ => {}
        }
        if let Some(id) = texts.next() {
            g.caption = self.sub_text(id, &font, true);
            // the number of the box, where its style stands in the caption
            if ctx.general_text(id).is_some_and(|t| has_group(&t, 0xDA, 0x02)) {
                g.caption.insert(0, El::Code(Code::BoxNum));
            }
        }
        // how: the low bits 0 = a set distance, else the upper bits
        // 0 left / top, 1 right / bottom, 2 centre, 3 full (baseline)
        let (hk, hv) = look.h;
        g.hpos = if hk & 3 == 0 { HPos::Set((hv as i32).max(0)) } else { [HPos::Left, HPos::Right, HPos::Center, HPos::Full][(hk >> 2) as usize & 3] };
        let (vk, vv) = look.v;
        g.vpos = match g.anchor {
            Anchor::Para => VPos::Set((vv as i32).max(0)),
            Anchor::Page if vk & 3 == 0 => VPos::Set((vv as i32).max(0)),
            Anchor::Page => [VPos::Top, VPos::Bottom, VPos::Center, VPos::Full][(vk >> 2) as usize & 3],
            Anchor::Char => [VPos::Top, VPos::Bottom, VPos::Center, VPos::Baseline][(vk >> 2) as usize & 3],
        };
        g.auto = (look.height.0 & 1) | (look.width.0 & 1) << 1;
        if look.width.1 >= 60 {
            g.width = look.width.1 as i32;
        }
        if look.height.1 >= 60 && g.auto & 1 == 0 {
            g.height = look.height.1 as i32;
        }
        if g.auto != 0 {
            g.auto_height();
        }
        g.wrap = look.wrap & 0x0F != 6;
        // from 6.x: the side the text flows on, contour, a fixed place on
        // the page, the Button and Inline Equation styles
        g.x.flow = match look.wrap & 0x0F {
            1 => crate::gbox::Flow::Left,
            2 => crate::gbox::Flow::Right,
            3 => crate::gbox::Flow::Neither,
            5 => crate::gbox::Flow::Both,
            _ => crate::gbox::Flow::Larger,
        };
        g.x.contour = look.wrap & 0x10 != 0 && g.wrap;
        // (a fixed place has set distances both ways)
        if g.anchor == Anchor::Page && look.attach & 0x08 != 0 && hk & 3 == 0 && vk & 3 == 0 {
            g.x.fixed = true;
        }
        let (cv, cm) = look.cpos;
        if cm & 0x03 != 0 {
            g.x.ch = [1, 3, 2, 0][(cv & 3) as usize];
        }
        if cm & 0x0C != 0 {
            g.x.cv = [1, 3, 2, 0][(cv >> 2 & 3) as usize];
        }
        g.x.stretch = cm & 0x10 != 0 && cv & 0x10 != 0;
        if look.cap.is_some() || look.capw.is_some() {
            use crate::gbox::{CapOpts, CapW};
            let o = BoxOpts::default_for(kind);
            let mut c = CapOpts { side: o.cap_pos.min(1), ..Default::default() };
            if let Some((f, off)) = look.cap {
                c.side = [2, 3, 1, 0][(f & 3) as usize];
                c.align = [0, 2, 1, 0][(f >> 2 & 3) as usize];
                c.place = (f >> 4 & 3).min(2);
                // (an offset in percent has no measure here)
                c.offset = if f & 0x40 == 0 { off as i32 * if f & 0x80 != 0 { -1 } else { 1 } } else { 0 };
            }
            if let Some((k, v)) = look.capw {
                c.width = match k & 3 {
                    0 => CapW::Set((v as i32).max(240)),
                    1 => CapW::Pct(((v as u32 * 100 + 32768) / 65536).clamp(1, 100) as u8),
                    _ => CapW::Auto,
                };
                c.rot = (k >> 2 & 3) as u16 * 90;
            }
            g.x.cap = Some(c);
        }
        match look.system {
            Some(-5) => g.x.style = crate::gbox::BUTTON.into(),
            Some(-6) => g.x.style = crate::gbox::WATERMARK.into(),
            Some(-7) => g.x.style = crate::gbox::INLINE_EQ.into(),
            _ => {}
        }
        let code = Code::GBox(Box::new(g));
        if sub == 0 {
            b.code_fmt(code);
        } else {
            b.code_before_text(code);
        }
    }

    /// A new page number (`D8/02`), or (`None`) the numbering method
    /// changed (`D9/02`): a new page number in arabic or roman numerals.
    /// A method that changes alone says something at the start of the
    /// text (page 1) or for the page number set just before it.
    fn page_number(&mut self, n: Option<u32>, b: &mut Builder) {
        let n = match (n, self.set_at) {
            (Some(n), _) => n,
            (None, Some((at, n))) if at + 1 == b.els.len() => {
                b.els.pop();
                n
            }
            (None, _) if !self.begun(b) => 1,
            _ => return,
        };
        b.code_before_text(if self.roman { Code::Fmt(F::PgNumRoman(n)) } else { Code::PageNumber(n) });
        self.set_at = Some((b.els.len() - 1, n));
    }

    /// The left and right margin changed (`D2/00`, `D2/01`).
    fn lr_margins(&mut self, b: &mut Builder) {
        let (left, right) = (self.fmt.left.max(0), self.fmt.right.max(0));
        if self.main && self.begun(b) {
            // one code for the left and the right one
            if matches!(b.els.last(), Some(El::Code(Code::LRMargin { .. }))) && !b.breaks_pending() {
                b.els.pop();
            }
            b.code_before_text(Code::LRMargin { left, right });
        } else if self.main {
            self.fmt.init_lr = Some((left, right));
        }
    }

    /// `D3/0F` a paragraph border (`which` 0), `D1/10` a page border (1).
    fn text_border(&mut self, which: usize, pids: &[u16], data: &[u8], b: &mut Builder) {
        let border = self.ctx.text_border(pids, data);
        // "off" says something only behind a border
        if border.is_none() && !self.borders[which] {
            return;
        }
        self.borders[which] = border.is_some();
        let f = if which == 0 { crate::fmt::Fmt::ParaBorder(border) } else { crate::fmt::Fmt::PageBorder(border) };
        b.code_before_text(Code::Fmt(f));
    }

    /// End-of-line group (returns, page breaks, table structure).
    fn eol(&mut self, sub: u8, pids: &[u16], nd: &[u8], b: &mut Builder) {
        match sub {
            0x01..=0x03 => b.ch(' '),
            // a hard column break: the next column, as a hard page in
            // text columns
            0x07 if self.cols_on => b.page(),
            // the column break the program puts in front of "columns off"
            0x1A if self.cols_on => {}
            0x04..=0x08 | 0x17..=0x1C => b.para(),
            0x09 => b.page(),
            0x0A => self.next_cell(pids, nd, b),
            0x0B..=0x10 => self.start_row(pids, nd, b),
            0x11..=0x13 => self.end_table(b),
            _ => {}
        }
    }

    /// The cells a join across covers come behind the text of the joined
    /// cell (before the next cell / row / table end).
    fn flush_span(&mut self, b: &mut Builder) {
        // the number that was typed into the cell: how the cell shows it
        if let Some(at) = self.value_at.take() {
            let text: String = b.els.get(at + 1..).unwrap_or(&[]).iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect();
            if let Some(El::Code(Code::NumVal { shown, .. })) = b.els.get_mut(at) {
                *shown = text.trim().to_string();
            }
        }
        for _ in 0..std::mem::take(&mut self.span_extra) {
            if b.in_table() {
                b.cell();
            }
        }
    }
}

/// Parse the prefix packet index.
fn packets(bytes: &[u8]) -> Vec<Packet<'_>> {
    let mut out = vec![];
    let ih = (u16_at(bytes, 14).unwrap_or(16) as usize).max(16);
    let Some(n) = u16_at(bytes, ih + 2) else { return out };
    let n = (n as usize).min(bytes.len() / 14 + 1);
    for k in 1..n {
        let e = ih + 14 * k;
        let (Some(&flags), Some(&ptype), Some(size), Some(off)) = (bytes.get(e), bytes.get(e + 1), u32_at(bytes, e + 6), u32_at(bytes, e + 10)) else { break };
        let (s, o) = (size as usize, off as usize);
        let data = if o < bytes.len() { &bytes[o..o.saturating_add(s).min(bytes.len())] } else { &[][..] };
        out.push(Packet { flags, ptype, data });
    }
    out
}

/// The styles a text names (also in its headers, notes and boxes).
fn styles_used(els: &[El], out: &mut Vec<(String, StyleKind)>) {
    for e in els {
        match e {
            El::Code(Code::StyleOn(n)) if !out.iter().any(|s| s.0 == *n) => out.push((n.clone(), StyleKind::Paired)),
            El::Code(Code::OpenStyle(n)) if !out.iter().any(|s| s.0 == *n) => out.push((n.clone(), StyleKind::Open)),
            El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) => styles_used(els, out),
            El::Code(Code::GBox(g)) => {
                styles_used(&g.text, out);
                styles_used(&g.caption, out);
            }
            _ => {}
        }
    }
}

pub fn read(bytes: &[u8]) -> Result<Document, String> {
    if bytes.len() < 16 || !bytes.starts_with(b"\xFFWPC") {
        return Err("Not a WordPerfect document".into());
    }
    if bytes[9] != 0x0A || bytes[10] < 2 {
        return Err("Not a WordPerfect 6 or later document".into());
    }
    if u16_at(bytes, 12).unwrap_or(0) != 0 {
        return Err("Document is password protected".into());
    }
    let doc_ptr = u32_at(bytes, 4).unwrap_or(0) as usize;
    if doc_ptr < 16 || doc_ptr > bytes.len() {
        return Err("damaged WordPerfect document (no text)".into());
    }
    let ctx = Ctx { packets: packets(bytes), line_defs: Default::default(), deco_defs: Default::default(), fill_defs: Default::default() };

    // initial font
    let mut base = FontSpec { name: "Times New Roman".into(), size_cpt: 1200 };
    if let Some(p) = ctx.packets.iter().find(|p| p.ptype == PT_INITIAL_FONT) {
        if let Some(name) = u16_at(p.data, 2).and_then(|pid| ctx.font_name(pid)).filter(|n| !n.is_empty()) {
            base.name = name;
        }
        if let Some(s) = u16_at(p.data, 4).filter(|s| *s > 100 && *s < 30000) {
            base.size_cpt = s as u32 * 2;
        }
    }

    let mut b = Builder::new(base.clone());
    // (a cell with `q[HRt]` in it is 71 CC in a file of the real 6.2)
    b.cell_hrts = true;
    let mut p = Parser::new(&ctx, 0, true);
    p.run(&bytes[doc_ptr..], &mut b);
    p.finish(&mut b);
    let mut d = b.into_document(base);
    d.els = crate::merge::from_pairs(std::mem::take(&mut d.els));
    if let Some(t) = p.init_tabs.take() {
        d.init.tabs = t;
    }
    // document summary: records of a size, a tag, four bytes and the
    // text as character words
    if let Some(p) = ctx.packets.iter().find(|p| p.ptype == PT_SUMMARY) {
        let mut q = 0;
        while let (Some(size), Some(tag)) = (u16_at(p.data, q).map(|n| n as usize), u16_at(p.data, q + 2)) {
            let Some(rec) = p.data.get(q + 8..q + size).filter(|_| size >= 8) else { break };
            let text = || wp_words(rec).trim().to_string();
            match tag {
                0x11 => d.summary.descriptive_name = text(),
                0x2E => d.summary.subject = text(),
                0x05 => d.summary.author = text(),
                0x30 => d.summary.typist = text(),
                0x01 => d.summary.comments = text(),
                0x12 => d.summary.doc_type = text(),
                0x02 => d.summary.account = text(),
                0x1A => d.summary.keywords = text(),
                _ => {}
            }
            q += size;
        }
    }
    // the counters of the document (the system counters are the program's)
    for pid in 1..=ctx.packets.len() as u16 {
        if let Some((name, methods)) = ctx.counter(pid) {
            if crate::counters::system_idx(&name).is_none() && !d.opts.counters.iter().any(|c| c.name.eq_ignore_ascii_case(&name)) {
                d.opts.counters.push(crate::counters::CounterDef { name, methods });
            }
        }
    }
    // redline method: bits 0x06 of the first byte of packet 2 (0x04 the
    // left margin, 0x02 the right, both alternating, none as the printer
    // does it); bytes 2-3 the redline character (number, character set)
    if let Some(p) = ctx.packets.iter().find(|p| p.ptype == PT_DOC_FORMAT) {
        if let Some(x) = p.data.first() {
            d.opts.redline = [0, 3, 1, 2][(x >> 1 & 3) as usize];
        }
        if let (Some(&n), Some(&set)) = (p.data.get(2), p.data.get(3)) {
            if let Some(c) = crate::wpchars::wp_to_unicode(set, n as u16).filter(|c| *c > ' ' && !c.is_control()) {
                d.opts.redline_char = c;
            }
        }
    }
    // what the file is for a merge: packet 0x56, a word (1 a form file,
    // 2 a data file as a table, 4 a data file as text)
    if let Some(k) = ctx.packets.iter().find(|p| p.ptype == PT_MERGE_KIND).and_then(|p| p.data.first()) {
        d.opts.merge_kind = match k & 7 {
            1 => 1,
            4 => 2,
            2 => 3,
            _ => 0,
        };
    }
    // the styles named in the text: their codes stand in the text
    let mut used: Vec<(String, StyleKind)> = vec![];
    styles_used(&d.els, &mut used);
    for (name, kind) in used {
        // a paired style: a paragraph style or a character style of 6.x,
        // by the code it was met as
        let kind = match kind {
            StyleKind::Paired if p.para_styles.contains(&name) => StyleKind::Paragraph,
            StyleKind::Paired => StyleKind::Character,
            k => k,
        };
        let description = (1..=ctx.packets.len() as u16).filter_map(|id| ctx.style_name(id)).find(|s| s.0 == name).map_or(String::new(), |s| s.1);
        d.styles.push(StyleDef { name, kind, description, ..StyleDef::default() });
    }
    ctx.unused_border_styles();
    d.line_defs = ctx.line_defs.borrow().clone();
    d.deco_defs = ctx.deco_defs.borrow().clone();
    // (in the order of their packets: the document's order, as this
    // program writes them, not the order the borders use them in)
    let place = |n: &str| (1..=ctx.packets.len() as u16).find(|&pid| ctx.own_name(pid, PT_BORDER_STYLE).as_deref() == Some(n)).unwrap_or(u16::MAX);
    d.deco_defs.sort_by_key(|x| place(&x.0));
    d.fill_defs = ctx.fill_defs.borrow().clone();
    let f = &p.fmt;
    let ok = |v: i32| (0..12000).contains(&v);
    if let Some((l, r)) = f.init_lr.filter(|(l, r)| ok(*l) && ok(*r)) {
        d.init.left = l;
        d.init.right = r;
    }
    if let Some((t, bm)) = f.init_tb.filter(|(t, b)| ok(*t) && ok(*b)) {
        d.init.top = t;
        d.init.bottom = bm;
    }
    if let Some((w, h)) = f.page {
        d.init.page_width = w;
        d.init.page_height = h;
    }
    if let Some(ls) = f.line_spacing {
        d.init.line_spacing = ls;
    }
    Ok(d)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::fmt_build::debug_text;

    /// A variable-length group.
    fn vg(grp: u8, sub: u8, pids: &[u16], nd: &[u8]) -> Vec<u8> {
        let mut body = vec![];
        let flags = if pids.is_empty() { 0 } else { 0x80 };
        body.push(flags);
        if !pids.is_empty() {
            body.push(pids.len() as u8);
            for p in pids {
                body.extend_from_slice(&p.to_le_bytes());
            }
        }
        body.extend_from_slice(&(nd.len() as u16).to_le_bytes());
        body.extend_from_slice(nd);
        let size = (1 + 1 + 2 + body.len() + 2 + 1) as u16;
        let mut g = vec![grp, sub];
        g.extend_from_slice(&size.to_le_bytes());
        g.extend(body);
        g.extend_from_slice(&size.to_le_bytes());
        g.push(grp);
        g
    }
    fn eol(sub: u8) -> Vec<u8> {
        vg(0xD0, sub, &[], &[0, 0])
    }
    fn ext(set: u8, ch: u8) -> Vec<u8> {
        vec![0xF0, ch, set, 0xF0]
    }
    fn general_text(t: &[u8]) -> Vec<u8> {
        let mut d = vec![1, 0, 10, 0, 0, 0];
        d.extend_from_slice(&(t.len() as u32).to_le_bytes());
        d.extend_from_slice(t);
        d
    }
    fn font_desc(name: &str) -> Vec<u8> {
        let mut d = vec![0u8; 22];
        d.extend_from_slice(&((name.len() * 2 + 2) as u16).to_le_bytes());
        for c in name.bytes() {
            d.extend_from_slice(&(c as u16).to_le_bytes());
        }
        d.extend_from_slice(&[0, 0]);
        d
    }
    fn text(s: &str) -> Vec<u8> {
        s.bytes().map(|c| if c == b' ' { 0x80 } else { c }).collect()
    }

    /// Build a WP6 file from (type, data) packets and the text stream.
    pub(crate) fn build(packets: &[(u8, Vec<u8>)], body: &[u8]) -> Vec<u8> {
        build_fl(0, packets, body)
    }

    /// The same with the index flags of the packets.
    fn build_fl(flags: u8, packets: &[(u8, Vec<u8>)], body: &[u8]) -> Vec<u8> {
        let packets: Vec<(u8, u8, Vec<u8>)> = packets.iter().map(|(t, d)| (flags, *t, d.clone())).collect();
        build_pk(&packets, body)
    }

    /// The same with index flags packet by packet: (flags, type, data).
    fn build_pk(packets: &[(u8, u8, Vec<u8>)], body: &[u8]) -> Vec<u8> {
        let ih = 16usize;
        let idx_len = 14 * (packets.len() + 1);
        let mut data_off = ih + idx_len;
        let mut f = b"\xFFWPC".to_vec();
        let doc_ptr = data_off + packets.iter().map(|p| p.2.len()).sum::<usize>();
        f.extend_from_slice(&(doc_ptr as u32).to_le_bytes());
        f.extend_from_slice(&[1, 0x0A, 2, 1, 0, 0]);
        f.extend_from_slice(&(ih as u16).to_le_bytes());
        // index header
        f.extend_from_slice(&[2, 0]);
        f.extend_from_slice(&((packets.len() + 1) as u16).to_le_bytes());
        f.extend_from_slice(&[0; 10]);
        for (flags, t, d) in packets {
            f.extend_from_slice(&[*flags, *t, 1, 0, 0, 0]);
            f.extend_from_slice(&(d.len() as u32).to_le_bytes());
            f.extend_from_slice(&(data_off as u32).to_le_bytes());
            data_off += d.len();
        }
        for (_, _, d) in packets {
            f.extend_from_slice(d);
        }
        assert_eq!(f.len(), doc_ptr);
        f.extend_from_slice(body);
        f
    }

    /// A note that was replaced, as the real 6.2 leaves it in the file: the
    /// old one between `F1 00` and `F1 01`, the new one between `F1 02` and
    /// `F1 03`, and only then the number and the end of the note.  The
    /// stretch from the old one's code to that end is not skipped.
    #[test]
    fn a_note_in_deleted_text_does_not_take_the_text_behind_it() {
        let mark = |k: u8| vec![0xF1, k, 2, 0, 0xF1];
        let packets = [(PT_GENERAL_TEXT, general_text(&text("note"))), (PT_GENERAL_TEXT, general_text(&text("gone")))];
        let note = |pid: u16| vg(0xD7, 0, &[pid], &[]);
        let number = [vg(0xDA, 0x0E, &[], &[0; 3]), text("1"), vg(0xDA, 0x0F, &[], &[0; 2])].concat();
        let end = vg(0xD7, 1, &[], &[]);
        let all = |b: &[Vec<u8>]| crate::ui::els_to_prompt(&read(&build(&packets, &b.concat())).unwrap().els);
        let plain = all(&[text("one"), note(1), number.clone(), end.clone(), text("two")]);
        assert!(plain.starts_with("one[") && plain.ends_with("]two") && plain.contains("note"), "{plain}");
        // replaced (the order of the codes in a file of 6.2)
        let got = all(&[text("one"), mark(0), note(2), mark(1), mark(2), note(1), mark(3), number.clone(), end.clone(), text("two")]);
        assert_eq!(got, plain);
        // deleted whole; its end with it
        let got = all(&[text("one"), mark(0), note(2), number.clone(), end.clone(), text("x"), mark(1), text("two")]);
        assert_eq!(got, "onetwo");
        // deleted text between a note and its end, with an end of its own
        let got = all(&[text("one"), note(1), mark(0), text("7"), end.clone(), mark(1), number, end, text("two")]);
        assert_eq!(got, plain);
    }

    pub(crate) fn sample() -> Vec<u8> {
        let foot: Vec<u8> = [&b"Fu"[..], &ext(1, 23), &text("note")].concat();
        let packets = vec![
            (PT_FONT_DESCRIPTOR, font_desc("Arial Regular")),
            (PT_GENERAL_TEXT, general_text(&foot)),
            (PT_GENERAL_TEXT, general_text(&text("Kopfzeile"))),
            (PT_INITIAL_FONT, vec![1, 0, 1, 0, 0x58, 0x02]),
        ];
        let mut t = vec![];
        t.extend(vg(0xD2, 0, &[], &1800u16.to_le_bytes()));
        t.extend(vg(0xD6, 0, &[3], &[3]));
        t.extend(b"Gr");
        t.push(0x1C); // ü
        t.extend(ext(1, 23)); // ß
        t.push(b'e');
        t.push(0x80);
        t.extend([0xF2, 12, 0xF2]);
        t.extend(b"fett");
        t.extend([0xF3, 12, 0xF3]);
        t.push(0x80);
        t.extend([0xF2, 8, 0xF2]);
        t.extend(b"kursiv");
        t.extend([0xF3, 8, 0xF3]);
        t.extend(vg(0xD7, 0, &[2], &[]));
        // deleted text (undo) must not appear
        t.extend([0xF1, 0, 1, 0, 0xF1]);
        t.extend(b"WEG");
        t.extend([0xF1, 1, 1, 0, 0xF1]);
        t.extend(eol(4));
        for ch in [32u8, 35, 19, 5, 11, 39] {
            t.extend(ext(10, ch)); // Привет
        }
        t.extend(eol(4));
        // table: definition, two columns, rows
        t.extend(vg(0xD4, 0x2A, &[], &[0, 0, 0, 0]));
        for _ in 0..2 {
            t.extend(vg(0xD4, 0x2C, &[], &[0, 0xB8, 0x0B, 0, 0, 0, 0]));
        }
        t.extend(vg(0xD4, 0x2B, &[], &[]));
        t.extend(eol(0x0B));
        t.extend(b"A1");
        t.extend(eol(0x0A));
        t.extend(b"B1");
        t.extend(eol(0x0B));
        t.extend(b"A2");
        t.push(0xC6); // single-byte cell
        t.extend(b"B2");
        t.extend(eol(0x11));
        t.extend(vg(0xD3, 0x05, &[], &[2]));
        t.extend(text("Ende"));
        t.extend(eol(9));
        t.extend(b"Seite2");
        build(&packets, &t)
    }

    #[test]
    fn synthetic_document() {
        let bytes = sample();
        let d = read(&bytes).unwrap();
        assert_eq!(
            debug_text(&d.els),
            "[Header:Kopfzeile]Grüße fett kursiv[Footnote:Fußnote]\nПривет\n[Tbl]\n[Row]|A1|B1\n[Row]|A2|B2[TblOff]Ende\n[HPg]\nSeite2"
        );
        assert_eq!(d.init.font, FontSpec { name: "Arial".into(), size_cpt: 1200 });
        assert_eq!(d.init.left, 1800);
        assert!(d.els.contains(&El::Code(Code::AttrOn(Attr::Bold))));
        assert!(d.els.contains(&El::Code(Code::AttrOn(Attr::Italic))));
        assert!(d.els.contains(&El::Code(Code::Just(Justify::Center))));
        let at = d.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        assert!(matches!(&d.els[at], El::Code(Code::TblDef { cols }) if cols == &vec![3000, 3000]));
    }

    #[test]
    fn sample_file() {
        let bytes = std::fs::read("tests/data/formats/WP6.wpd").unwrap();
        let d = read(&bytes).unwrap();
        let t = debug_text(&d.els);
        assert!(t.contains("Foo") && t.contains("foo"), "{t}");
        assert!(t.contains("[Header:"), "{t}");
    }

    #[test]
    fn saved_sample_matches() {
        // tests/data/formats/sample_wp6.wpd is the synthetic document
        let path = "tests/data/formats/sample_wp6.wpd";
        if std::env::var("WRITE_SAMPLES").is_ok() {
            std::fs::write(path, sample()).unwrap();
        }
        let saved = std::fs::read(path).unwrap();
        assert_eq!(saved, sample());
        assert_eq!(crate::fileio::sniff(&saved), crate::fileio::Kind::Wp6);
    }

    fn hx(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }

    /// The text of formula codes (for the tests of the writer).
    pub(crate) fn formula_back(codes: &[u8], r: i32, c: i32) -> String {
        formula_text(codes, r, c).map_or(String::new(), |f| f.0)
    }

    /// Style packets as WordPerfect 6.2 writes them: 1 single line,
    /// 2 double line, 3 double border, 4 dashed, 5 dotted, 6 thick,
    /// 7 extra thick line, 8 fill 20%, 9 fill 50%, 10 a border of lines
    /// 1, 2, 4, none.
    fn style_packets() -> Vec<(u8, Vec<u8>)> {
        let line = |width: u8, pattern: u8| hx(&format!("00 00 19 00 04 00 00 01 fe ff 11 00 00 {width:02x} 00 01 0b 00 00 {width:02x} 00 00 00 00 00 00 64 00 {pattern:02x}"));
        let fill = |pct: u8| hx(&format!("00 00 16 00 04 00 00 01 fe ff 0e 00 00 00 00 00 {pct:02x} ff ff ff 64 00 02 00 00 00"));
        let border = |ids: [u8; 4]| {
            let mut d = vec![4, 0];
            for id in ids {
                d.extend([id, 0]);
            }
            d.extend(hx("27 00 04 00 00 01 fe ff 1f 00 0f 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 64 00 78 00 00 00 00 64"));
            d
        };
        vec![
            (PT_LINE_STYLE, line(0x10, 0)),
            (PT_LINE_STYLE, hx("00 00 26 00 04 00 00 01 ff ff 1e 00 00 30 00 02 0b 00 00 10 00 10 00 00 00 00 64 00 00 0b 00 00 10 00 00 00 00 00 00 64 00 00")),
            (PT_BORDER_STYLE, border([2, 2, 2, 2])),
            (PT_LINE_STYLE, line(0x10, 4)),
            (PT_LINE_STYLE, line(0x10, 5)),
            (PT_LINE_STYLE, line(0x50, 0)),
            (PT_LINE_STYLE, line(0xA0, 0)),
            (PT_FILL_STYLE, fill(20)),
            (PT_FILL_STYLE, fill(50)),
            (PT_BORDER_STYLE, border([1, 2, 4, 0])),
        ]
    }

    /// A table: definition (prefix ids, data), columns (justification,
    /// attribute word), then the cells: (row start?, prefix ids, tagged
    /// pieces, text).
    fn table(def: (&[u16], &[u8]), cols: &[(u16, u8, u16)], cells: &[(bool, &[u16], &str, &str)]) -> Vec<u8> {
        let mut t = b"x".to_vec();
        t.extend(eol(4));
        t.extend(vg(0xD4, 0x2A, def.0, def.1));
        for (width, just, attrs) in cols {
            let mut nd = vec![0];
            nd.extend(width.to_le_bytes());
            nd.extend([0x64, 0, 0x64, 0]);
            nd.extend(attrs.to_le_bytes());
            nd.extend([0, 0, 0x20 | just, 0, 0, 0, 0, 0]);
            t.extend(vg(0xD4, 0x2C, &[], &nd));
        }
        t.extend(vg(0xD4, 0x2B, &[], &[]));
        for (row, ids, tags, text) in cells {
            // the first part as the program writes it for a plain cell
            let mut nd = hx("09 00 01 dc 05 2c 01 02 00 01 20");
            nd.extend(hx(tags));
            t.extend(vg(0xD0, if *row { 0x0B } else { 0x0A }, ids, &nd));
            t.extend(text.bytes());
        }
        t.extend(vg(0xD0, 0x11, &[], &hx("0d 00 01 4c 0b 9c 06 0a 00 01 0d 04 00 0d 20")));
        t.extend(b"y");
        build_fl(PF_CHILD_IDS, &style_packets(), &t)
    }

    /// The codes of a document in short: `/` row, `|` cell, joins, cell
    /// lines, justification, attributes, table options.
    fn shape(d: &Document) -> String {
        let mut s = String::new();
        for e in &d.els {
            match e {
                El::Ch(c) => s.push(*c),
                El::Code(Code::Row) => s.push('/'),
                El::Code(Code::Cell) => s.push('|'),
                El::Code(Code::Join { cols, rows }) => s.push_str(&format!("[J{cols}x{rows}]")),
                El::Code(Code::Just(j)) => s.push_str(&format!("[{j:?}]")),
                El::Code(Code::TblX(x)) => s.push_str(&crate::tables::tblx::reveal(x)),
                El::Code(Code::AttrOn(a)) => s.push_str(&format!("[{a:?}]")),
                El::Code(Code::AttrOff(a)) => s.push_str(&format!("[/{a:?}]")),
                El::Code(Code::CellFmt(f)) => {
                    s.push('{');
                    for (k, l) in f.lines.iter().enumerate() {
                        if let Some(l) = l {
                            s.push_str(&format!("{}={l:?} ", ["L", "R", "T", "B"][k]));
                        }
                    }
                    s.push_str(if f.shade { "shade}" } else { "}" });
                }
                El::Code(Code::TblOpt(o)) => s.push_str(&format!("[Opt hdr {} gray {} {:?}]", o.header_rows, o.gray, o.pos)),
                El::Code(Code::TblDef { cols }) => s.push_str(&format!("[Tbl {}]", cols.len())),
                El::Code(Code::TblOff) => s.push_str("[Off]"),
                _ => {}
            }
        }
        s
    }

    const DEF: (&[u16], &[u8]) = (&[9, 3, 1, 9], &[0, 0, 0, 0, 0, 0, 0, 0x64, 2, 0, 0, 0]);
    const COLS4: &[(u16, u8, u16)] = &[(1950, 0, 0); 4];

    /// The table of a file saved by WordPerfect 6.2: A1:B1 joined, A2:A3
    /// joined, C1 centred, D3 with lines and fill.
    #[test]
    fn table_joins() {
        let f = table(
            DEF,
            COLS4,
            &[
                (true, &[], "85 02 01 85", ""),
                (false, &[], "84 02 02 00 00 00 00 00 84", "across"),
                (false, &[], "", "c"),
                (true, &[], "85 01 02 85", "down"),
                (false, &[], "", "a"),
                (false, &[], "", "b"),
                (false, &[], "", ""),
                (true, &[], "85 81 01 85", ""),
                (false, &[], "", "p"),
                (false, &[], "", "f"),
                (false, &[4, 0, 2, 0, 8], "", "lime"),
            ],
        );
        let d = read(&f).unwrap();
        assert_eq!(shape(&d), "x[Tbl 4][Opt hdr 0 gray 20 Left]/|[J2x1]||[Center]across|[Left]c/|[J1x2]down|a|b|/||p|f|{T=Dashed shade}lime[Off]y");
        // a join of 2 x 2 at the end of a row, its covered cells in place
        let f = table(DEF, COLS4, &[(true, &[], "", "a"), (false, &[], "", "b"), (false, &[], "85 02 02 85", "j"), (true, &[], "", "c"), (false, &[], "", "d"), (false, &[], "85 82 01 85", "")]);
        assert_eq!(shape(&read(&f).unwrap()), "x[Tbl 4]/|a|b|[J2x2]j|/|c|d||[Off]y");
    }

    #[test]
    fn table_cell_formats() {
        // column B: centred and bold, column C: right
        let cols = [(1950, 0, 0), (3000, 2, 0x1000), (1425, 3, 0), (1425, 0, 0)];
        let f = table(
            DEF,
            &cols,
            &[
                (true, &[], "80 04 00 00 80", "a"),
                (false, &[], "", "b"),
                (false, &[], "", "c"),
                (false, &[], "", "d"),
                // own justification, the column's attributes
                (true, &[], "", "e"),
                (false, &[], "84 02 00 00 00 10 00 00 84", "f"),
                // own attributes (italic, underline; large), full justification
                (false, &[], "84 03 01 00 04 41 00 00 84", "g"),
                // a locked cell: nothing of its own
                (false, &[], "84 80 00 00 00 00 00 00 84", "h"),
            ],
        );
        let d = read(&f).unwrap();
        assert_eq!(
            shape(&d),
            "x[Tbl 4][Opt hdr 1 gray 10 Left]/|a|[Col Fmt:Bold][Center]b|[Right]c|[Left]d/|e|f|[Cell Attr:Underline, Italic, Large][Full]g|[Left]h[Off]y"
        );
        assert!(matches!(&d.els[2], El::Code(Code::TblDef { cols }) if cols == &vec![1950, 3000, 1425, 1425]));
        // the text behind the table is justified as the text in front of it
        let mut t = vg(0xD3, 0x05, &[], &[1]);
        t.extend(b"x");
        t.extend(eol(4));
        t.extend(vg(0xD4, 0x2A, &[], &[0, 2]));
        t.extend(vg(0xD4, 0x2C, &[], &hx("00 9e 07 64 00 64 00 00 00 00 00 20 00 00 00 00 00")));
        t.extend(eol(0x0B));
        t.extend(b"a");
        t.extend(eol(0x11));
        t.extend(b"y");
        assert_eq!(shape(&read(&build(&[], &t)).unwrap()), "x[Tbl 1][Opt hdr 0 gray 10 Center]/|[Left]a[Off][Full]y");
    }

    #[test]
    fn table_lines_and_fill() {
        // B2: left double, right dashed, top dotted, bottom thick; C3:
        // no line on the left, fill; A3: top extra thick; D1: right
        // dashed and A1: no line on the left, both under the border
        let plain = |row: bool| (row, &[][..], "", "");
        let f = table(
            DEF,
            COLS4,
            &[
                (true, &[], "8b 01 8b", ""),
                plain(false),
                plain(false),
                (false, &[0, 0, 0, 4], "", ""),
                plain(true),
                (false, &[5, 2, 6, 4], "", ""),
                plain(false),
                plain(false),
                (true, &[7], "", ""),
                plain(false),
                (false, &[0, 0, 0, 0, 9], "8b 01 8b", ""),
                plain(false),
            ],
        );
        assert_eq!(shape(&read(&f).unwrap()), "x[Tbl 4][Opt hdr 0 gray 50 Left]/||||/||{L=Double T=Dotted }|{L=Dashed }|/|{T=ExtraThick }|{T=Thick }|{L=None shade}|[Off]y");
        // two cells that both say what the line between them is: the top
        // (left) of the second one counts, unless it says "no line"
        let f = table(
            DEF,
            COLS4,
            &[
                (true, &[0, 0, 4], "", ""),
                (false, &[0, 0, 2], "", ""),
                (false, &[0, 0, 0, 5], "", ""),
                (false, &[0, 2], "", ""),
                (true, &[2], "", ""),
                (false, &[4], "", ""),
                (false, &[0, 0, 0, 2], "", ""),
                (false, &[], "8b 01 8b", ""),
            ],
        );
        assert_eq!(shape(&read(&f).unwrap()), "x[Tbl 4]/||||{L=Double }/|{T=Double }|{T=Dashed }||{L=Double }[Off]y");
    }

    #[test]
    fn table_border_and_options() {
        let cells: &[(bool, &[u16], &str, &str)] = &[(true, &[], "", "a"), (false, &[], "", "b"), (true, &[], "", "c"), (false, &[], "", "d")];
        let cols = &COLS4[..2];
        let pos = |p: u8| [0, p, 0xB8, 0x0B, 0, 0, 0, 0x64, 2, 0, 0, 0];
        // the table of the program as it comes: double border, single lines
        assert_eq!(shape(&read(&table((&[9, 3, 1, 9], &pos(0)), cols, cells)).unwrap()), "x[Tbl 2]/|a|b/|c|d[Off]y");
        for (p, want) in [(1, TblPos::Right), (2, TblPos::Center), (3, TblPos::Full), (4, TblPos::Set(3000))] {
            let d = read(&table((&[9, 3, 1, 9], &pos(p)), cols, cells)).unwrap();
            assert!(d.els.iter().any(|e| matches!(e, El::Code(Code::TblOpt(o)) if o.pos == want)), "{p}");
        }
        // dotted default line, no border, fill for the whole table
        assert_eq!(
            shape(&read(&table((&[9, 0, 5, 9, 8], &pos(0)), cols, cells)).unwrap()),
            "x[Tbl 2][Opt hdr 0 gray 20 Left]/|{L=Dotted T=Dotted shade}a|{L=Dotted R=Dotted T=Dotted shade}b/|{L=Dotted T=Dotted B=Dotted shade}c|{L=Dotted R=Dotted T=Dotted B=Dotted shade}d[Off]y"
        );
        // no lines at all
        assert_eq!(shape(&read(&table((&[9, 0, 0, 9], &pos(0)), cols, cells)).unwrap()), "x[Tbl 2]/|{L=None T=None }a|{L=None R=None T=None }b/|{L=None T=None B=None }c|{L=None R=None T=None B=None }d[Off]y");
        // a border with sides set one by one: left single, right double,
        // top dashed, no line at the bottom
        let custom = hx("00 00 00 00 00 00 00 64 08 00 00 80 04 00 00 80 0f 07");
        let want = "x[Tbl 2]/|{L=Single T=Dashed }a|{T=Dashed }b/|{L=Single B=None }c|{B=None }d[Off]y";
        assert_eq!(shape(&read(&table((&[9, 3, 1, 9, 0, 1, 2, 4], &custom), cols, cells)).unwrap()), want);
        // the same from a border style packet
        assert_eq!(shape(&read(&table((&[9, 10, 1, 9], &pos(0)), cols, cells)).unwrap()), want);
    }

    #[test]
    fn table_survives_unknown_data() {
        let want = "x[Tbl 4]/|a|b|c|d/|e|f|g|h[Off]y";
        let text = ["a", "b", "c", "d", "e", "f", "g", "h"];
        // unknown tags, cut pieces, ids of packets that are no styles or
        // do not exist, a join over nothing
        for (ids, tags) in [(&[][..], "99 01 02 99"), (&[], "84 02 02"), (&[], "85 00 00 85"), (&[], "8b"), (&[3, 8, 200, 9, 1][..], "8c 00 8c"), (&[], "81 ff ff 81"), (&[], "80 00 00 00 81")] {
            let cells: Vec<(bool, &[u16], &str, &str)> = text.iter().enumerate().map(|(k, t)| (k % 4 == 0, ids, tags, *t)).collect();
            assert_eq!(shape(&read(&table(DEF, COLS4, &cells)).unwrap()), want, "{tags}");
        }
        // a join wider than the table keeps the rows apart
        let f = table(DEF, COLS4, &[(true, &[], "85 7f ff 85", "a"), (true, &[], "", "b")]);
        let s = shape(&read(&f).unwrap());
        assert!(s.contains("a|") && s.contains("/|b") && s.ends_with("[Off]y"), "{s}");
    }


    // ------------------------------------------------------------------
    // Codes as WordPerfect 6.2 wrote them (whole groups and packets from
    // its files; only the prefix ids are renumbered).

    /// A text stream from parts: `'text` (a `/` at its end is a hard
    /// return) or the bytes of codes in hex.
    fn st(parts: &[&str]) -> Vec<u8> {
        let txt = |t: &str| match t.strip_suffix('/') {
            Some(t) => [text(t), vec![0xCC]].concat(),
            None => text(t),
        };
        parts.iter().flat_map(|p| p.strip_prefix('\'').map_or_else(|| hx(p), txt)).collect()
    }

    /// The codes of a document as Reveal Codes shows them, the text of
    /// headers and notes in full.
    fn rc(els: &[El]) -> String {
        let mut s = String::new();
        for e in els {
            match e {
                El::Ch('\u{2}') => s.push_str("^B"),
                El::Ch(c) => s.push(*c),
                El::Code(Code::HRt) => s.push('/'),
                El::Code(Code::HeadFoot { which, occ, els }) => s.push_str(&format!("[{}:{};{}]", hf_name(*which), occ.name(), rc(els))),
                El::Code(Code::Note { kind, els }) => s.push_str(&format!("[{}:{}]", if *kind == NoteKind::Foot { "Footnote" } else { "Endnote" }, rc(els))),
                El::Code(Code::Comment(t)) => s.push_str(&format!("[Comment:{t}]")),
                El::Code(c) => s.push_str(&crate::reveal::code_text(c)),
            }
        }
        s
    }

    /// A General Text packet of 6.2: the header of the packet, the
    /// (empty) style it starts with, then the text.
    fn gtext(body: &str) -> (u8, u8, Vec<u8>) {
        let t = st(&["dd 0a 10 00 83 01 06 00 03 00 af 18 27 10 00 dd dd 0b 0b 00 03 00 00 02 0b 00 dd", body]);
        (0x06, PT_GENERAL_TEXT, general_text(&t))
    }

    const STYLE_ON: &str = "dd 0a 10 00 83 01 05 00 03 00 02 00 21 10 00 dd dd 0b 0b 00 03 00 00 57 0b 00 dd";

    #[test]
    fn hidden_text_and_attributes() {
        let t = st(&[STYLE_ON, "'x", "d4 42 0a 00 01 00 00 0a 00 d4", "'hid", "d4 43 0e 00 01 00 00 6e 00 00 00 0e 00 d4", "'q/", "f2 0a f2", "'r", "f3 0a f3 f2 0d f2", "'s", "f3 0d f3"]);
        let d = read(&build(&[], &t)).unwrap();
        assert_eq!(rc(&d.els), "x[HIDDEN]hid[hidden]q/[REDLN]r[redln][STKOUT]s[stkout]");
    }

    #[test]
    fn headers_footers_watermarks() {
        let hf = |sub: u8, id: u8, occ: u8| format!("d6 {sub:02x} 1c 00 80 01 {id:02x} 00 01 00 {occ:02x} 00 00 00 00 00 ff ff 00 6a 00 43 5b 3a 3b 1c 00 d6");
        let off = |sub: u8| format!("d6 {sub:02x} 18 00 80 01 00 00 04 00 00 00 00 00 0b 00 03 c8 00 00 00 18 00 d6");
        let packets = vec![
            gtext("'heada"),
            gtext("'headb"),
            // a footer with the page number: "page ^B of"
            gtext("70 61 67 65 80 d4 40 0a 00 03 00 00 0a 00 d4 da 04 0d 00 03 01 00 00 00 00 0d 00 da 35 da 05 0a 00 03 00 00 0a 00 da d4 41 0a 00 03 00 00 0a 00 d4 80 6f 66"),
            gtext("'footb"),
            // a watermark starts with its shading code
            gtext("d4 19 0c 00 00 01 00 19 64 0c 00 d4 77 6d 61"),
            gtext("'wmb"),
        ];
        let t = st(&[STYLE_ON, &hf(0, 1, 3), &hf(1, 2, 2), &hf(2, 3, 1), &hf(3, 4, 3), &hf(4, 5, 3), &hf(5, 6, 2), "'body", "d0 09 15 00 00 0b 00 09 00 01 78 05 84 03 05 00 01 20 15 00 d0", &off(2), &off(4), &off(1), "'two"]);
        let d = read(&build_pk(&packets, &t)).unwrap();
        assert_eq!(
            rc(&d.els),
            "[Header A:Every page;heada][Header B:Even pages;headb][Footer A:Odd pages;page ^B of][Footer B:Every page;footb][Watermark A:Every page;wma][Watermark B:Even pages;wmb]body[HPg]\
             [Footer A:Discontinue;][Watermark A:Discontinue;][Header B:Discontinue;]two"
        );
        // "off" for something that was never on says nothing
        let d = read(&build_pk(&packets, &st(&[&off(0), "'x"]))).unwrap();
        assert_eq!(rc(&d.els), "x");
    }

    #[test]
    fn paragraph_and_page_borders() {
        // prefix ids of style_packets(): 3 double border, 8 fill 20%, 9 fill 50%, 10 a border that starts with a single line
        let border = |grp: &str, b: u8, f: u8, on: u8| format!("{grp} 44 00 80 02 {b:02x} 00 {f:02x} 00 12 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 {on:02x} 00 00 00 00 00 78 05 c8 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 31 00 31 00 31 00 31 00 00 00 00 00 00 00 44 00 {}", &grp[..2]);
        let t = st(&[
            STYLE_ON,
            &border("d1 10", 3, 8, 2),
            "'plain/",
            &border("d3 0f", 10, 0, 2),
            "'single/",
            &border("d3 0f", 3, 8, 2),
            "'dbl/",
            &border("d3 0f", 0, 9, 2),
            "'fill/",
            &border("d3 0f", 0, 0, 0),
            "'off",
            "d0 09 15 00 00 0b 00 09 00 01 78 05 84 03 05 00 01 20 15 00 d0",
            &border("d1 10", 0, 0, 0),
            "'nopb",
        ]);
        let d = read(&build_fl(PF_CHILD_IDS, &style_packets(), &t)).unwrap();
        assert_eq!(
            rc(&d.els),
            "[Page Border:Double;Fill 20%]plain/[Para Border:L Single,R Double,T Dashed,B None]single/[Para Border:Double;Fill 20%]dbl/[Para Border:None;Fill 50%]fill/[Para Border:Off]off[HPg][Page Border:Off]nopb"
        );
        // "off" without a border before it, and ids of packets that are
        // no styles: no code, the text stays
        let t = st(&[&border("d3 0f", 0, 0, 0), "'a/", &border("d1 10", 0, 0, 0), &border("d3 0f", 200, 1, 2), "'b"]);
        assert_eq!(rc(&read(&build_fl(PF_CHILD_IDS, &style_packets(), &t)).unwrap().els), "a/[Para Border:Single]b");
    }

    #[test]
    fn drop_caps() {
        let def = |chars: u8, lines: &str, out: &str| format!("d3 17 2f 00 80 03 00 00 00 00 00 00 1e 00 {chars:02x} 00 00 00 00 00 00 00 00 00 00 00 64 00 {lines} 00 00 00 00 00 00 00 {out} 00 02 00 00 00 2f 00 d3");
        let (on, off) = ("e2 05 0e 00 00 04 00 00 00 00 00 0e 00 e2", "e2 04 0e 00 00 04 00 00 00 00 00 0e 00 e2 e2 08 0b 00 00 01 00 00 0b 00 e2");
        let t = st(&[STYLE_ON, &def(1, "00 05", "00 00"), on, "'w", off, "'orda/", &def(2, "00 03", "00 80"), on, "'wo", off, "'rdb/", &def(0, "80 02", "00 00"), on, "'wordc", off, "cc", &def(1, "00 03", "ff ff"), on, "'w", off, "'ordd/", "'plain"]);
        let d = read(&build(&[], &t)).unwrap();
        assert_eq!(rc(&d.els), "[Drop Cap:5]worda/[Drop Cap Def:2 Chars;50% in Margin][Drop Cap:3]wordb/[Drop Cap Def:First Word][Drop Cap:3]wordc/[Drop Cap Def:Default][Drop Cap:3,Margin]wordd/plain");
    }

    #[test]
    fn bookmarks_and_hypertext() {
        let packets = vec![
            (0, PT_BOOKMARK, hx("ff ff 08 5f 6d 00 61 00 72 00 6b 00 6f 00 6e 00 65 00 00 00")),
            (0, PT_BOOKMARK_NAME, hx("6d 00 61 00 72 00 6b 00 6f 00 6e 00 65 00 00 00")),
            // the QuickMark: a bookmark without a name
            (0, PT_BOOKMARK, hx("ff ff 48 36 00 00")),
            (0, PT_FILE_NAME, hx("43 00 3a 00 5c 00 4f 00 55 00 54 00 5c 00 42 00 37 00 2e 00 57 00 50 00 44 00 00 00")),
        ];
        let mark = |id: u8| format!("d4 25 0d 00 80 01 {id:02x} 00 00 00 0d 00 d4");
        // hypertext on: the codes of its style (bold, underline) follow
        let on = |file: u8, name: u8| format!("d4 34 10 00 82 02 {file:02x} 00 {name:02x} 00 01 00 01 10 00 d4 dd 00 10 00 82 01 08 00 03 00 a7 53 17 10 00 dd f2 0c f2 f2 0e f2 dd 01 0b 00 03 00 00 00 0b 00 dd d4 35 0a 00 03 00 00 0a 00 d4");
        let off = "d4 36 0e 00 02 00 00 20 00 00 00 0e 00 d4 dd 02 18 00 82 01 08 00 03 00 a7 53 17 30 00 00 00 01 00 05 00 18 00 dd f3 0e f3 f3 0c f3 dd 03 0b 00 03 00 00 00 0b 00 dd d4 37 0a 00 03 00 00 0a 00 d4";
        let t = st(&[STYLE_ON, "'word", &mark(3), &mark(1), "'after/", "'go ", &on(0, 2), "'jump", off, "' on/", "'see ", &on(4, 2), "'other", off, "cc", "'only ", &on(4, 0), "'doc", off, "cc", &on(0, 0), "'macro", off, "cc", &on(0, 2), "'open"]);
        let d = read(&build_pk(&packets, &t)).unwrap();
        assert_eq!(
            rc(&d.els),
            "word[Bookmark:QuickMark][Bookmark:markone]after/go [Link:#markone]jump[Link End] on/see [Link:C:\\OUT\\B7.WPD#markone]other[Link End]/only [Link:C:\\OUT\\B7.WPD]doc[Link End]/macro/[Link:#markone]open[Link End]"
        );
    }

    #[test]
    fn notes_without_their_number_and_comments() {
        let packets = vec![
            // footnote: its style (tab, superscript number), then the text
            (0x06, PT_GENERAL_TEXT, general_text(&hx("dd 0a 10 00 83 01 07 00 03 00 63 de 24 10 00 dd e0 10 0c 00 00 00 00 08 07 0c 00 e0 f2 05 f2 da 0e 0b 00 03 01 00 00 0b 00 da 31 da 0f 0a 00 03 00 00 0a 00 da f3 05 f3 dd 0b 0b 00 03 00 00 ca 0b 00 dd 66 6f 6f 74 6e 6f 74 65 80 77 6f 72 64 73"))),
            // endnote: "1." and the text
            (0x06, PT_GENERAL_TEXT, general_text(&hx("dd 0a 10 00 83 01 0d 00 03 00 a9 e0 25 10 00 dd da 10 0b 00 03 01 00 00 0b 00 da 31 da 11 0a 00 03 00 00 0a 00 da 2e dd 0b 0b 00 03 00 00 02 0b 00 dd 65 6e 64 6e 6f 74 65 80 77 6f 72 64 73"))),
            // comment: a packet that names the packet with its text
            (0x05, PT_COMMENT, hx("01 00 04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00")),
            gtext("'comment words"),
        ];
        let number = |on: u8| format!("f2 05 f2 da {on:02x} 0b 00 03 01 00 00 0b 00 da 31 da {:02x} 0a 00 03 00 00 0a 00 da f3 05 f3 dd 0b 0b 00 03 00 00 00 0b 00 dd", on + 1);
        let t = st(&[
            STYLE_ON,
            "'text",
            // footnote, then its number as it shows in the text
            "d7 00 12 00 83 01 01 00 00 00 00 00 00 00 00 12 00 d7 dd 0a 10 00 83 01 09 00 03 00 23 c3 10 10 00 dd",
            &number(0x0e),
            "d7 01 0a 00 03 00 00 0a 00 d7",
            "' more",
            "d7 02 0e 00 83 01 02 00 01 00 00 0e 00 d7 dd 0a 10 00 83 01 0e 00 03 00 24 d3 11 10 00 dd",
            &number(0x10),
            "d7 03 0a 00 03 00 00 0a 00 d7",
            "cc",
            "d4 1d 15 00 80 01 03 00 00 00 04 00 bc 02 c8 00 27 00 15 00 d4",
            "'after",
        ]);
        let d = read(&build_pk(&packets, &t)).unwrap();
        assert_eq!(rc(&d.els), "text[Footnote:footnote words] more[Endnote:endnote words]/[Comment:comment words]after");
    }

    #[test]
    fn tabs_and_tab_settings() {
        // relative tabs at +1" left, +2.5" centre, +4" right, +5" decimal with dot leader
        let set = "d3 04 24 00 00 10 00 01 b0 04 04 00 60 09 01 68 10 02 70 17 13 20 1c 01 b0 04 02 00 00 00 9b 58 02 24 00 d3";
        let t = st(&[
            STYLE_ON,
            set,
            "'a",
            "e0 11 0c 00 00 00 00 60 09 0c 00 e0",
            "'b",
            "e0 51 10 00 00 00 00 2c 10 25 00 68 10 10 00 e0",
            "'c",
            "e0 91 10 00 00 00 00 f8 16 35 00 70 17 10 00 e0",
            "'d",
            "e0 d3 17 00 00 00 00 a8 1b 3f 00 20 1c 2e 00 01 70 17 36 00 17 00 e0",
            "'e/",
            // hard tabs: left, centre, right, decimal, left with dot leader
            "e0 10 0c 00 00 00 00 60 09 0c 00 e0",
            "'f",
            "e0 50 10 00 00 00 00 f0 0f 24 00 68 10 10 00 e0",
            "'g",
            "e0 90 10 00 00 00 00 80 16 34 00 70 17 10 00 e0",
            "'h",
            "e0 d0 10 00 00 00 00 a0 05 0c 00 08 07 10 00 e0",
            "'i",
            "e0 12 17 00 00 00 00 60 09 80 13 01 00 2e 00 01 b0 04 0a 00 17 00 e0",
            "'j/",
            // right tabs at -1", +1" and seven more every 0.75"
            "d3 04 21 00 00 0d 00 01 b0 04 03 02 00 00 02 60 09 87 84 03 01 b0 04 02 00 60 09 01 10 0e 21 00 d3",
            // indent, double indent, centre, flush right, margin release
            "e0 30 0c 00 00 00 00 08 07 0c 00 e0",
            "'k/",
            "e0 38 0c 00 00 00 00 08 07 0c 00 e0",
            "'l/",
            "'m",
            "e0 40 10 00 00 00 00 38 13 29 00 ec 13 10 00 e0",
            "'n",
            "e0 80 10 00 00 00 00 c0 21 48 00 28 23 10 00 e0",
            "'o/",
            "e0 00 0c 00 00 00 00 b0 04 0c 00 e0",
            "'p",
        ]);
        let d = read(&build(&[], &t)).unwrap();
        let stop = |pos: i32, kind: TabKind, dot_leader: bool| TabStop { pos, kind, dot_leader };
        assert_eq!(d.init.tabs, TabSet { stops: vec![stop(1200, TabKind::Left, false), stop(3000, TabKind::Center, false), stop(4800, TabKind::Right, false), stop(6000, TabKind::Decimal, true)], relative: true });
        let mut els = d.els.clone();
        let at = els.iter().position(|e| matches!(e, El::Code(Code::TabSet(_)))).unwrap();
        let El::Code(Code::TabSet(ts)) = els.remove(at) else { unreachable!() };
        assert!(ts.relative && ts.stops.iter().all(|s| s.kind == TabKind::Right));
        assert_eq!(ts.stops.iter().map(|s| s.pos).collect::<Vec<_>>(), vec![-1200, 1200, 2100, 3000, 3900, 4800, 5700, 6600, 7500]);
        assert_eq!(rc(&els), "a[Tab]b[Tab]c[Tab]d[Tab]e/[TAB]f[CNTR TAB]g[RGT TAB]h[DEC TAB]i[TAB]j/[→Indent]k/[→Indent←]l/m[Center]n[Flsh Rgt]o/[←Mar Rel]p");
        // absolute tabs, and settings that are cut short
        assert_eq!(Parser::tab_set(&hx("00 00 00 02 00 60 09 12 68 10")).unwrap(), TabSet { stops: vec![stop(2400, TabKind::Left, false), stop(4200, TabKind::Right, true)], relative: false });
        assert_eq!(Parser::tab_set(&hx("01 b0 04 09 00 60 09 87")).unwrap().stops.len(), 1);
        assert!(Parser::tab_set(&[1]).is_none());
    }

    #[test]
    fn page_numbering_and_format() {
        let pos = |p: u8| format!("d1 03 37 00 80 01 00 00 16 00 00 00 00 00 00 58 02 {p:02x} 00 00 58 02 00 00 00 00 00 00 00 64 c8 00 00 00 00 58 02 00 00 00 58 02 00 00 00 00 00 00 00 64 c8 00 37 00 d1");
        let page = "d0 09 15 00 00 0b 00 09 00 01 78 05 84 03 05 00 01 20 15 00 d0";
        let t = st(&[
            STYLE_ON,
            // new page number 5, margins left 2", right 1.5", top 0.5", bottom 0.75"
            "d8 02 11 00 00 04 00 01 00 05 00 01 01 00 11 00 d8",
            "d2 00 0e 00 00 02 00 60 09 b0 04 0e 00 d2 d2 01 0e 00 00 02 00 08 07 b0 04 0e 00 d2",
            "d1 01 0e 00 00 02 00 84 03 b0 04 0e 00 d1 d1 00 0e 00 00 02 00 58 02 b0 04 0e 00 d1",
            &pos(0),
            "'one ",
            // the page number in the text, as it was last shown: 1
            "d4 40 0a 00 03 00 00 0a 00 d4 da 04 0d 00 03 01 00 00 00 00 0d 00 da 31 da 05 0a 00 03 00 00 0a 00 da d4 41 0a 00 03 00 00 0a 00 d4",
            page,
            &pos(6),
            // justification full, line spacing 1.5
            "d3 05 0c 00 00 01 00 01 00 0c 00 d3 d3 01 12 00 00 04 00 00 80 01 00 00 00 01 00 12 00 d3",
            "'two",
            page,
            &pos(4),
            "d3 05 0c 00 00 01 00 04 03 0c 00 d3",
            "'three",
            page,
            &pos(0),
            "d3 05 0c 00 00 01 00 03 02 0c 00 d3",
            "'four",
        ]);
        let d = read(&build(&[], &t)).unwrap();
        assert_eq!((d.init.left, d.init.right, d.init.top, d.init.bottom), (2400, 1800, 600, 900));
        assert_eq!(
            rc(&d.els),
            "[Pg Num:5]one [Insert Pg Num:^B][HPg][Pg Numbering:Bottom Center][Ln Spacing:1.5][Just:Full]two[HPg][Pg Numbering:Alternating Top][Just:Full, All Lines]three[HPg][Pg Numbering:None][Just:Right]four"
        );
    }

    #[test]
    fn text_columns() {
        let hcol = "d0 07 15 00 00 0b 00 09 00 01 78 05 c8 00 01 00 01 20 15 00 d0";
        let t = st(&[
            STYLE_ON,
            "'intro/",
            // three newspaper columns, 0.5" apart
            "d2 02 28 00 00 15 00 00 00 00 01 00 03 00 55 55 01 58 02 00 55 55 01 58 02 00 55 55 00 00 00 01 00 00 00 00 00 28 00 d2",
            "'cola",
            hcol,
            "'colb",
            hcol,
            "'colc",
            // the column break in front of "columns off", then off
            "d0 1a 16 00 00 0c 00 0a 00 01 78 05 c8 00 01 00 01 0f 20 16 00 d0",
            "d2 02 28 00 00 06 00 00 00 00 00 00 00 00 00 00 01 00 03 00 55 55 01 58 02 00 55 55 01 58 02 00 55 55 00 01 00 28 00 d2",
            "'after/",
            // two parallel columns with block protect, 1" apart
            "d2 02 22 00 00 0f 00 03 00 00 01 00 02 00 00 80 01 b0 04 00 00 80 00 00 00 01 00 00 00 00 00 22 00 d2",
            "'left",
            hcol,
            "'right",
        ]);
        let d = read(&build(&[], &t)).unwrap();
        assert_eq!(
            rc(&d.els),
            "intro/[Col Def:Newspaper;3;1\",2.83\";3.33\",5.17\";5.67\",7.5\"][Col On]cola[HPg]colb[HPg]colc[Col Off]after/[Col Def:Parallel/Block Pro;2;1\",3.75\";4.75\",7.5\"][Col On]left[HPg]right"
        );
        // a definition that is cut short changes nothing
        let t = st(&["'a/", "d2 02 0e 00 00 04 00 00 00 00 01 0e 00 d2", "'b", hcol, "'c"]);
        assert_eq!(rc(&read(&build(&[], &t)).unwrap().els), "a/b/c");
    }

    #[test]
    fn font_and_size_changes() {
        // a typeface change does not change the size (its first word is
        // the size in effect); a size change gives the new size
        let face = |id: u8, fl: u8, size: &str| format!("d4 1a 15 00 {fl:02x} 01 {id:02x} 00 08 00 {size} 00 00 00 00 58 02 15 00 d4");
        let size = |id: u8, fl: u8, size: &str| format!("d4 1b 15 00 {fl:02x} 01 {id:02x} 00 08 00 {size} 00 00 00 00 58 02 15 00 d4");
        let packets = vec![(PT_FONT_DESCRIPTOR, font_desc("Dutch 801 Roman")), (PT_FONT_DESCRIPTOR, font_desc("Swiss 721 Roman")), (PT_INITIAL_FONT, vec![1, 0, 1, 0, 0x58, 0x02])];
        let t = st(&[
            &face(1, 0x80, "58 02"),
            &size(1, 0x80, "f4 01"),
            "'ten/",
            // a font and a size that are taken back behind the text
            &face(2, 0x87, "f4 01"),
            &size(2, 0x87, "c2 01"),
            "'nine/",
            &size(2, 0x86, "f4 01"),
            &face(1, 0x86, "f4 01"),
            "'back/",
            &face(2, 0x87, "f4 01"),
            "'swiss/",
            &size(2, 0x80, "b0 04"),
            "'big",
        ]);
        let d = read(&build(&packets, &t)).unwrap();
        assert_eq!(rc(&d.els), "[Font:Dutch 801 10pt]ten/[Font:Swiss 721 9pt]nine/[Font:Dutch 801 10pt]back/[Font:Swiss 721 10pt]swiss/[Font:Swiss 721 24pt]big");
    }

    // ------------------------------------------------------------------
    // Round three: graphics boxes and lines, table extras, page and line
    // format, styles, document data (the data of groups and packets as
    // WordPerfect 6.2 wrote them; ids of other packets renumbered).

    /// A picture drawn for these tests (a square, the left half filled)
    /// as 6.2 keeps it: a WordPerfect Graphics file of version 2.
    const SQUARE_WPG2: &str = "ff 57 50 43 1a 00 00 00 01 16 02 00 00 00 00 00 03 00 00 00 00 00 00 00 00 00 04 01 04 17 b0 04 b0 04 00 00 00 00 00 b0 04 b0 04 00 00 00 00 b0 04 b0 04 00 00 \
                               03 39 00 05 01 02 00 00 01 03 35 00 02 00 00 03 31 00 05 00 ff ff ff 00 03 33 00 04 00 00 00 00 04 33 00 04 ff ff ff 00 \
                               04 15 00 14 00 60 04 00 00 00 00 00 58 02 00 00 58 02 b0 04 00 00 b0 04 04 02 00 00";

    /// Packets of a document with boxes: 1 figure box style, 2 text box
    /// style, 3 equation box style, 4 watermark image box style, 5 the
    /// file name of a picture (it names 6), 6 the picture, 7 a caption
    /// ("Figure 1" in its style, then "capone"), 8 the text of a box.
    fn box_packets() -> Vec<(u8, u8, Vec<u8>)> {
        let style = |ids: usize, def: &str| {
            let mut d = vec![ids as u8, 0];
            d.extend(vec![0; 2 * ids]);
            d.extend(hx(def));
            (PF_CHILD_IDS, PT_BOX_STYLE, d)
        };
        vec![
            style(4, "41 00 04 00 00 00 00 00 01 00 01 10 00 00 28 05 00 00 01 02 01 00 00 00 b8 0b 01 3c 0f 05 00 00 00 0a 00 00 07 00 06 43 02 ff ff 00 00 05 00 01 02 00 00 00 05 00 00 02 00 00 00 02 00 00 00 02 00 00 00"),
            style(6, "43 00 04 00 00 00 fe ff 01 00 01 10 00 00 28 05 00 00 01 02 01 00 00 00 b8 0b 01 3c 0f 07 00 00 01 0a 02 00 02 00 07 00 06 43 02 ff ff 00 00 05 00 01 02 00 00 00 05 00 01 02 00 00 00 02 00 00 00 02 00 00 00 02 00 00 00"),
            style(4, "4d 00 04 00 00 01 fc ff 01 00 01 10 00 00 01 0d 00 00 01 02 01 00 00 00 3c 0f 01 3c 0f 11 00 00 04 0a 0c 00 00 00 00 00 00 00 00 64 00 00 00 00 07 00 06 65 02 55 55 00 00 05 00 01 02 00 00 00 05 00 00 02 00 00 00 02 00 00 00 02 00 00 00"),
            style(
                1,
                "79 00 04 00 00 01 fa ff 01 00 00 10 00 00 00 0d 00 00 01 02 0d 00 00 00 3c 0f 01 3c 0f 3d 00 00 03 0a 38 00 00 00 00 00 00 00 00 00 01 00 00 00 01 00 00 00 00 00 00 00 00 00 00 00 00 00 7f 00 c0 00 00 00 00 00 00 00 00 00 \
                 ff ff 00 00 ff ff 00 00 ff ff 00 00 ff ff 00 00 ff ff 07 00 02 43 02 ff ff 00 00 05 00 00 02 00 00 00 05 00 00 02 00 00 00 02 00 00 06 02 00 00 00",
            ),
            (PF_CHILD_IDS, PT_GRAPHICS_NAME, hx("01 00 06 00 01 00 43 00 3a 00 5c 00 4f 00 55 00 54 00 5c 00 57 00 4f 00 4e 00 45 00 2e 00 57 00 50 00 47 00 00 00")),
            (0, PT_GRAPHICS_DATA, hx(SQUARE_WPG2)),
            (
                0x06,
                PT_GENERAL_TEXT,
                hx("01 00 0a 00 00 00 5f 00 00 00 dd 0a 10 00 83 01 07 00 03 00 2f 43 23 10 00 dd dd 0b 0b 00 03 00 00 02 0b 00 dd dd 0a 10 00 83 01 09 00 03 00 b2 7e 12 10 00 dd f2 0c f2 46 69 67 75 72 65 80 \
                    da 02 0b 00 03 01 00 00 0b 00 da 31 da 03 0a 00 03 00 00 0a 00 da f3 0c f3 dd 0b 0b 00 03 00 00 00 0b 00 dd 63 61 70 6f 6e 65"),
            ),
            (0x06, PT_GENERAL_TEXT, hx("01 00 0a 00 00 00 22 00 00 00 dd 0a 10 00 83 01 10 00 03 00 2f 43 22 10 00 dd dd 0b 0b 00 03 00 00 02 0b 00 dd 62 6f 78 74 65 78 74")),
        ]
    }

    fn boxes(d: &Document) -> Vec<&crate::gfx::GBox> {
        d.els.iter().filter_map(|e| if let El::Code(Code::GBox(g)) = e { Some(&**g) } else { None }).collect()
    }

    #[test]
    fn graphics_boxes() {
        use crate::gfx::*;
        let head = "00 00 00 00 00 00 00 00 00 00 00 00 00 00";
        let bx = |sub: u8, ids: &[u16], nd: &str| vg(0xDF, sub, ids, &hx(&format!("{head} {nd}")));
        let mut t = text("aaa");
        // a figure at the paragraph: picture, caption, 2" wide, 1.5" high
        t.extend(bx(1, &[1, 5, 7], "2a 00 26 00 00 70 0d 00 00 5c 07 01 01 00 00 00 60 09 00 08 07 0d 00 00 60 03 08 00 00 c0 01 01 25 22 e6 2d 04 00 00 80 01 01 00 00"));
        t.push(0xCC);
        // a text box on the page with its text
        t.extend(bx(2, &[2, 8], "1d 00 19 00 00 60 0a 00 00 30 05 80 f3 01 02 01 c8 00 09 00 00 60 01 04 00 00 80 01 01 00 00"));
        t.extend(text("bbb"));
        // at a character, on the baseline
        t.extend(bx(0, &[1], "14 00 10 00 00 40 0c 00 00 70 07 02 05 00 00 01 02 0d 00 00 00 00"));
        t.push(0xCC);
        // on the page: left and bottom; set to 2" and 3"
        t.extend(bx(2, &[1], "14 00 10 00 00 40 0c 00 00 70 08 08 01 00 00 01 02 05 00 00 00 00"));
        t.extend(bx(2, &[1], "14 00 10 00 00 40 0c 00 00 70 08 08 04 60 09 01 02 00 10 0e 00 00"));
        t.extend(text("ccc"));
        t.push(0xCC);
        // at the paragraph: set to 2.25"; 3" down with text on the left side; text through the box
        t.extend(bx(1, &[1], "14 00 10 00 00 40 0c 00 00 70 07 01 04 8c 0a 01 02 01 00 00 00 00"));
        t.extend(bx(1, &[1], "1a 00 16 00 00 42 0c 00 00 70 07 01 05 00 00 01 02 01 10 0e 04 00 00 40 0f 01 00 00"));
        t.extend(bx(1, &[1], "1a 00 16 00 00 42 0c 00 00 70 07 01 05 00 00 01 02 01 00 00 04 00 00 40 0f 06 00 00"));
        t.extend(text("ddd"));
        // an equation box, a watermark image box (nothing of their own)
        t.extend(bx(1, &[3], "12 00 0e 00 00 40 0a 00 00 30 05 00 00 01 02 01 e8 03 00 00"));
        t.extend(bx(2, &[4], "06 00 02 00 00 00 00 00"));
        let d = read(&build_pk(&box_packets(), &t)).unwrap();
        assert_eq!(rc(&d.els).replace("[Box Num]", ""), "aaa[Fig Box:#;WONE.WPG;capone]/[Text Box:#;;]bbb[Fig Box:#;;]/[Fig Box:#;;][Fig Box:#;;;Fixed]ccc/[Fig Box:#;;][Fig Box:#;;;Flow:Left][Fig Box:#;;]ddd[Equ Box:#;;][Fig Box:#;;;Style:Watermark Image]");
        let g = boxes(&d);
        // the figure with its picture: drawn, the left half filled
        assert_eq!((g[0].kind, g[0].anchor, g[0].contents, g[0].hpos, g[0].vpos), (BoxKind::Figure, Anchor::Para, Contents::Image, HPos::Right, VPos::Set(0)));
        assert_eq!((g[0].width, g[0].height, g[0].auto, g[0].wrap), (2400, 1800, 0, true));
        assert_eq!(g[0].caption[0], El::Code(Code::BoxNum));
        let pic = g[0].data.as_ref().unwrap();
        assert_eq!(crate::wpg::size(pic), Some((1200, 1200)));
        let r = crate::wpg::render(pic, 100).unwrap();
        assert!(r.px[50 * 100 + 10] >> 24 == 255 && r.px[50 * 100 + 90] >> 24 == 0);
        // the text box: text, height as its text needs
        assert_eq!((g[1].kind, g[1].anchor, g[1].contents, g[1].hpos, g[1].vpos), (BoxKind::Text, Anchor::Page, Contents::Text, HPos::Right, VPos::Top));
        assert_eq!((crate::fmt_build::plain(&g[1].text), g[1].width, g[1].auto), ("boxtext".to_string(), 3000, 1));
        assert_eq!((g[2].anchor, g[2].vpos), (Anchor::Char, VPos::Baseline));
        assert_eq!((g[3].anchor, g[3].hpos, g[3].vpos), (Anchor::Page, HPos::Left, VPos::Bottom));
        assert_eq!((g[4].hpos, g[4].vpos), (HPos::Set(2400), VPos::Set(3600)));
        assert_eq!((g[5].anchor, g[5].hpos, g[5].vpos), (Anchor::Para, HPos::Set(2700), VPos::Set(0)));
        assert_eq!((g[6].hpos, g[6].vpos, g[6].wrap, g[7].wrap), (HPos::Right, VPos::Set(3600), true, false));
        assert_eq!((g[8].kind, g[8].contents, g[8].hpos), (BoxKind::Equation, Contents::Equation, HPos::Right));
        assert_eq!((g[9].kind, g[9].anchor, g[9].hpos, g[9].vpos, g[9].wrap), (BoxKind::Figure, Anchor::Page, HPos::Full, VPos::Full, false));
        // a box without its style, a picture that is cut short, a box
        // whose own data is cut: a box all the same, the text stays
        let mut t = text("a");
        t.extend(bx(1, &[9, 5, 200], "2a 00 26 00 00 70 0d 00 00 5c 07 01 01 00"));
        t.extend(text("b"));
        let mut packets = box_packets();
        packets[5].2.truncate(70);
        let d = read(&build_pk(&packets, &t)).unwrap();
        assert_eq!(rc(&d.els), "a[Fig Box:#;WONE.WPG;]b");
        assert!(boxes(&d)[0].data.is_none());
    }

    #[test]
    fn graphics_pictures_of_version_2() {
        // lines and a filled polygon with a shift and a scaling, a curve
        let mut f = hx("ff 57 50 43 10 00 00 00 01 16 02 00 00 00 00 00 04 01 00 17 b0 04 b0 04 00 00 00 00 00 b0 04 60 09 00 00 00 00 b0 04 60 09 00 00");
        f.extend(hx("03 25 00 04 ff 00 00 00 03 2b 00 04 18 00 18 00 03 31 00 05 00 00 ff 00 00"));
        // an open line; a closed, filled triangle twice as large and moved by (100, 200)
        f.extend(hx("04 15 00 0c 00 80 02 00 00 00 00 00 b0 04 60 09"));
        f.extend(hx("04 15 00 26 2a e0 07 00 00 00 02 00 00 00 02 00 00 00 64 00 00 00 00 00 c8 00 00 00 03 00 00 00 00 00 64 00 00 00 00 00 64 00"));
        // a curve of two points with their control points
        f.extend(hx("04 17 00 1c 00 80 02 00 00 00 00 00 00 00 00 00 64 00 00 00 c8 00 64 00 2c 01 00 00 2c 01 00 00"));
        f.extend(hx("04 02 00 00"));
        let v1 = picture(&f).unwrap();
        assert_eq!(crate::wpg::size(&v1), Some((1200, 2400)));
        // colour map (black, white, blue, red), then the records: no
        // fill, a red line 24 wide, the line
        let body = &v1[16 + 8 + 2 + 4 + 12..];
        assert_eq!(body[..14], hx("01 02 00 02 02 04 01 03 18 00 06 0a 02 00")[..]);
        let tri = body.windows(4).position(|w| w == [0x08, 0x0e, 0x03, 0x00]).unwrap();
        assert_eq!(body[tri + 4..tri + 16], hx("64 00 c8 00 2c 01 c8 00 64 00 90 01")[..]);
        assert!(crate::wpg::render(&v1, 60).is_some());
        // a version 1 picture is kept as it is; anything else is no picture
        let one = hx("ff 57 50 43 10 00 00 00 01 16 01 00 00 00 00 00 0f 06 01 00 b0 04 b0 04 10 00");
        assert_eq!(picture(&one), Some(one));
        assert_eq!(picture(b"\xFFWPC\x10\0\0\0\x01\x0A\x02\0\0\0\0\0"), None);
        assert_eq!(picture(&f[..40]), None);
    }

    #[test]
    fn graphics_lines() {
        let line = |nd: &str| vg(0xDF, 3, &[1, 2], &hx(&format!("00 00 00 00 00 00 00 00 00 00 00 00 00 00 10 00 {nd} 00 00 05 00 00 00 00 00 64")));
        let lines = [
            // horizontal: full; left, 3" long, 0.05" thick; at 2" and 4" down; centred; right
            "00 0d b0 04 01 02 b0 04 10 00 78 1e 00 00",
            "02 01 b0 04 01 02 b0 04 3c 00 10 0e 00 00",
            "00 0c 60 09 01 00 c0 12 10 00 c8 19 00 00",
            "00 09 b0 04 01 02 b0 04 10 00 78 1e 00 00",
            "00 05 b0 04 01 02 b0 04 10 00 78 1e 00 00",
            // vertical: at the left margin, full; at 3" from the top, 2" long; right, bottom; centred
            "01 01 b0 04 01 0d b0 04 10 00 30 2a 96 00",
            "01 0c 10 0e 01 01 b0 04 10 00 60 09 96 00",
            "01 05 b0 04 01 05 b0 04 10 00 30 2a 96 00",
            "01 09 b0 04 01 09 b0 04 10 00 30 2a 96 00",
        ];
        let t: Vec<u8> = lines.iter().flat_map(|l| [line(l), text("x/")].concat()).collect();
        let d = read(&build(&[], &t)).unwrap();
        assert_eq!(
            rc(&d.els),
            "[HLine:Full,Baseline,Auto,0.013\",100%]x/[HLine:Left,Baseline,3\",0.05\",100%]x/[HLine:2\",4\",5.5\",0.013\",100%]x/[HLine:Center,Baseline,6.5\",0.013\",100%]x/[HLine:Right,Baseline,6.5\",0.013\",100%]x/\
             [VLine:Left Margin,Full Page,Auto,0.013\",100%]x/[VLine:3\",Top,2\",0.013\",100%]x/[VLine:Right Margin,Bottom,9\",0.013\",100%]x/[VLine:Between Columns,Center,9\",0.013\",100%]x/"
        );
        // a line that is cut short is no line
        assert_eq!(rc(&read(&build(&[], &[vg(0xDF, 3, &[], &[0; 20]), text("x")].concat())).unwrap().els), "x");
    }

    #[test]
    fn table_number_types_formulas_and_cell_options() {
        // A1 integer, B1 fixed with 4 digits, commas, CR/DR, rounded, C1 currency with the number 12 typed, D1 accounting;
        // A2 locked, B2 ignored when calculating, C2 text at the bottom, D2 centred;
        // row 3: formulas
        let typed = "81 15 00 0d 00 1e 00 00 00 00 00 00 28 40 02 00 31 32 15 00 81 88 52 a4 00 01 88 89 00 00 00 00 00 00 28 40 00 89";
        let f = table(
            DEF,
            COLS4,
            &[
                (true, &[], "88 00 81 00 01 88", ""),
                (false, &[], "88 b4 82 00 01 88", ""),
                (false, &[], typed, "$12.00"),
                (false, &[], "88 52 a5 80 01 88", ""),
                (true, &[], "84 80 00 00 00 00 00 00 84", "a"),
                (false, &[], "84 40 00 00 00 00 00 00 84", "b"),
                (false, &[], "84 00 00 01 00 00 00 00 84", "c"),
                (false, &[], "84 00 00 02 00 00 00 00 84", "d"),
                // A2+B2*2 as typed in A1, here two rows further down
                (true, &[], "81 20 00 18 00 40 01 00 00 00 01 40 01 00 01 00 03 1e 00 00 00 00 00 00 00 40 01 00 32 20 00 81 89 00 00 00 00 00 00 00 00 00 89", "0"),
                // SUM of the two cells below the one to the left
                (false, &[], "81 13 00 0b 00 07 30 01 00 ff ff 02 00 ff ff 18 13 00 81", "0"),
                // (X+Y)*(2-Z) with cells two rows further down
                (false, &[], "81 2a 00 22 00 17 40 02 00 02 00 01 40 02 00 01 00 18 03 17 1e 00 00 00 00 00 00 00 40 01 00 32 02 40 02 00 00 00 18 2a 00 81", "0"),
                // a function of the further ones, a comparison, a name, a text, per cent, a minus sign
                (false, &[], "81 1f 00 17 00 0d 15 40 00 00 fd ff 16 40 00 00 fe ff 18 15 06 0a 04 00 78 00 79 00 1f 00 81", "1"),
                (true, &[], "81 13 00 0b 00 05 40 00 00 01 00 06 11 09 00 00 13 00 81", ""),
                // a function that is not known, codes that are cut short, a cell outside the table: no formula, the text stays
                (false, &[], "81 10 00 08 00 0d fe 40 00 00 00 00 18 10 00 81", "p"),
                (false, &[], "81 0b 00 03 00 40 01 00 0b 00 81", "q"),
                (false, &[], "81 0d 00 05 00 40 00 80 00 00 0d 00 81", "r"),
            ],
        );
        let d = read(&f).unwrap();
        assert_eq!(
            rc(&d.els).replace("[Tbl Def:I;4,1.63\",1.63\",1.63\",1.63\"]", "").replace("[Row]", "/").replace("[Cell]", "|"),
            "x//|[Num Type:Integer]|[Num Type:Fixed 4;Commas;Neg CR/DR;Round]|[Num Type:Currency][Value:12]$12.00|[Num Type:Accounting]\
             /|[Cell Opt:Lock]a|[Cell Opt:Ignore]b|[Cell Opt:Bottom]c|[Cell Opt:Center]d\
             /|[Formula:A4+(B4*2)]0|[Formula:SUM(A4:A5)]0|[Formula:(E5+D5)*(2-C5)]0|[Formula:ROUND(A3,B3)<=XY]1\
             /|[Formula:-B4%&\"\"]|p|q|r[Tbl Off]y"
        );
        assert!(d.els.contains(&El::Code(Code::NumVal { val: "12".into(), shown: "$12.00".into() })));
        // the number type of a column (per cent, in all four: of the table), a name of the table's own, a floating cell
        let mut t = st(&["'x/"]);
        t.extend(vg(0xD4, 0x2A, &[9, 3, 1, 11], DEF.1));
        for _ in 0..2 {
            t.extend(vg(0xD4, 0x2C, &[], &hx("00 9e 07 64 00 64 00 00 00 00 00 20 00 00 02 83 00")));
        }
        t.extend(vg(0xD0, 0x0B, &[], &hx("09 00 01 dc 05 2c 01 02 00 01 20 88 02 82 00 01 88")));
        t.extend(text("a"));
        t.extend(vg(0xD0, 0x0A, &[], &hx("09 00 01 dc 05 2c 01 02 00 01 20")));
        t.extend(text("b"));
        t.extend(vg(0xD0, 0x11, &[], &hx("0d 00 01 4c 0b 9c 06 0a 00 01 0d 04 00 0d 20")));
        t.extend(text("float "));
        t.extend(vg(0xD4, 0x44, &[0, 0], &hx("00 00 00 00 00 03 00 00 00 00 00 00 00 00 24 00 0a 14 00 74 00 61 00 62 00 6c 00 65 00 5f 00 61 00 2e 00 61 00 31 00 03 1e 00 00 00 00 00 00 00 40 01 00 32")));
        t.extend(text("0"));
        t.extend(vg(0xD4, 0x45, &[], &[]));
        t.extend(text(" after"));
        let name = |n: &str| (0, PT_TABLE_NAME, [hx("14 00 00 00"), n.bytes().flat_map(|c| [c, 0]).collect(), vec![0, 0]].concat());
        let with = |n: &str| {
            let mut packets: Vec<(u8, u8, Vec<u8>)> = style_packets().into_iter().map(|(t, d)| (PF_CHILD_IDS, t, d)).collect();
            packets.push(name(n));
            rc(&read(&build_pk(&packets, &t)).unwrap().els)
        };
        assert_eq!(
            with("Budget"),
            "x/[Tbl Def:I;2,1.63\",1.63\"][Row][Cell][Name:Budget;Table][Num Type:Fixed][Tbl Num Type:Percent]a[Cell]b[Tbl Off]float [Flt Cell Begin:TABLE_A.A1*2]0[Flt Cell End] after"
        );
        // the name the program gives a table itself says nothing
        assert!(!with("Table_A").contains("[Name:"));
    }

    #[test]
    fn page_line_and_character_format() {
        let page = "d0 09 15 00 00 0b 00 09 00 01 78 05 84 03 05 00 01 20 15 00 d0";
        let t = st(&[
            STYLE_ON,
            // page number 7 in lower case roman numerals, double-sided, centre pages, 2 x 2 pages on a sheet, suppress header B
            "d8 02 11 00 00 04 00 01 00 07 00 01 01 00 11 00 d8 d9 02 0e 00 00 02 00 00 03 01 00 0e 00 d9",
            "d1 13 0c 00 00 01 00 01 00 0c 00 d1 d1 05 0c 00 00 01 00 01 00 0c 00 d1 d1 14 10 00 00 02 00 02 02 01 01 00 00 10 00 d1",
            "d1 02 0d 00 00 01 00 08 00 5a 0d 00 d1",
            "'a/",
            // force odd, line height 0.25", first line indent 0.3", paragraph margins +0.5" and +0.75", paragraph spacing 1.5
            "d3 13 0b 00 00 01 00 01 0b 00 d3 d3 00 0e 00 00 02 00 2c 01 00 00 0e 00 d3 d3 0b 0e 00 00 02 00 68 01 00 00 0e 00 d3",
            "d3 0c 0e 00 00 02 00 58 02 00 00 0e 00 d3 d3 0d 0e 00 00 02 00 84 03 00 00 0e 00 d3 d3 0a 12 00 00 04 00 00 80 01 00 00 00 01 00 12 00 d3",
            "'b/",
            // decimal character ",", line numbering on, advance down 0.5", language NL
            "d4 00 0e 00 00 02 00 2c 00 2e 00 0e 00 d4",
            "d3 12 3d 00 80 01 00 00 19 00 00 00 00 00 00 58 02 17 d0 02 01 00 01 00 00 58 00 00 00 00 00 00 00 64 00 00 00 00 58 02 16 d0 02 01 00 01 00 00 58 02 00 00 00 00 00 00 00 64 3d 00 d3",
            "d4 05 22 00 00 03 00 00 58 02 0a 0f 5a 0a b2 0c 02 08 00 b2 0c 00 00 d8 27 58 02 02 08 58 02 22 00 d4",
            "d4 1c 0e 00 00 02 00 4e 4c 55 53 0e 00 d4",
            "'c/",
            // centre this page, widow / orphan, conditional end of page 5, hyphenation on, zone 12% and 6%
            "d1 04 0c 00 00 01 00 01 00 0c 00 d1 d1 06 0c 00 00 01 00 01 00 0c 00 d1 d4 1f 0b 00 00 01 00 05 0b 00 d4",
            "d3 06 0c 00 00 01 00 01 00 0c 00 d3 d3 02 0c 00 00 01 00 1e 19 0c 00 d3 d3 03 0c 00 00 01 00 0f 0a 0c 00 d3",
            "'d/",
            // overstrike, a date code with the date as it was last shown
            "d4 29 14 00 00 06 00 61 00 62 00 00 00 78 00 01 00 14 00 d4",
            "d4 20 0f 00 83 01 00 00 00 00 ea e8 0f 00 d4",
            "'December 1, 2026",
            "d4 21 0a 00 03 00 00 0a 00 d4",
            "'e",
            page,
            // new page number 1 with the method back to numbers; subdivide off; double-sided off
            "d8 02 11 00 00 04 00 01 00 01 00 07 01 00 11 00 d8 d9 02 0e 00 00 02 00 00 00 00 03 0e 00 d9",
            "d1 14 10 00 00 02 00 01 01 02 02 00 00 10 00 d1 d1 13 0c 00 00 01 00 00 01 0c 00 d1",
            "'f",
        ]);
        let d = read(&build(&[], &t)).unwrap();
        assert_eq!(
            rc(&d.els),
            "[Pg Num:vii][Dbl-Sided Print:Long Edge][Cntr Pgs:On][Subdivide Page:2,2][Suppress:HB]a/\
             [Force:Odd][Ln Height:0.25\"][First Ln Ind:0.3\"][Lft Mar Adj:0.5\"][Rgt Mar Adj:0.75\"][Para Spacing:1.5]b/\
             [Decml/Algn Char:,,,][Ln Num:On][AdvDn:0.5\"][Lang:NL]c/\
             [Center Pg][W/O On][Cndl EOP:5][Hyph On][HZone:12%,6%]d/\
             [Ovrstk:ab][Date:3 1, 4]e[HPg][Pg Num:1][Subdivide Page:Off][Dbl-Sided Print:None]f"
        );
        let n = d.els.iter().find_map(|e| if let El::Code(Code::Fmt(F::LnNum(Some(n)))) = e { Some(n.clone()) } else { None }).unwrap();
        assert_eq!(n, crate::fmt::LineNum { count_blank: true, every: 1, pos: 720, start: 1, restart: true });
        // "off" codes for what was never on, and codes that are cut short, say nothing
        let t = st(&["d1 14 10 00 00 02 00 01 01 02 02 00 00 10 00 d1 d1 13 0c 00 00 01 00 00 01 0c 00 d1 d3 12 0a 00 00 00 00 0a 00 d3 d4 05 0a 00 00 00 00 0a 00 d4 d1 02 0a 00 00 00 00 0a 00 d1", "'x"]);
        assert_eq!(rc(&read(&build(&[], &t)).unwrap().els), "x");
    }

    /// A style packet of 6.2 with a name: the ids, the header, the name,
    /// the description, then the codes the style starts with.
    fn style_packet(name: &str, description: &str) -> (u8, u8, Vec<u8>) {
        let words = |s: &str| [s.bytes().flat_map(|c| [c, 0]).collect::<Vec<u8>>(), vec![0, 0]].concat();
        let (n, desc) = (words(name), words(description));
        let mut d = hx("01 00 00 00 04 00");
        d.extend(((32 + n.len() + desc.len()) as u32).to_le_bytes());
        d.extend(hx("03 00 00 00 00 00 00 00 00 00 00 00 03 00 00 00 03 04 3e 3f"));
        d.extend(((32 + n.len()) as u16).to_le_bytes());
        d.extend(n);
        d.extend(desc);
        d.extend(hx("f2 0c f2 f3 0c f3"));
        (0x0B, PT_STYLE, d)
    }

    /// A document saved by 6.2: "x para" in the paragraph style `pp`,
    /// then a paragraph in `pp` with "chr" in the character style `cc`.
    #[test]
    fn paragraph_and_character_styles_of_a_6_2_file() {
        let bytes = hx("ff 57 50 43 e8 03 00 00 01 0a 02 01 00 00 00 00 02 00 10 00 00 00 00 00 00 00 00 00 00 00 08 01 01 00 00 00 0c 00 00 00 08 03 00 00 09 25 01 00 00 00 06 00 00 00 f0 00 00 00 08 23 01 00 00 00 0f 01 00 00 f6 00 00 00 00 55 01 00 00 00 18 00 00 00 05 02 00 00 0b 30 02 00 00 00 28 00 00 00 1d 02 00 00 09 31 01 00 00 00 6d 00 00 00 45 02 00 00 0b 30 06 00 00 00 28 00 00 00 b2 02 00 00 0b 30 03 00 00 00 28 00 00 00 da 02 00 00 00 09 01 00 00 00 06 00 00 00 02 03 00 00 08 02 01 00 00 00 10 00 00 00 14 03 00 00 08 32 01 00 00 00 18 00 00 00 24 03 00 00 08 34 01 00 00 00 14 00 00 00 3c 03 00 00 09 29 01 00 00 00 04 00 00 00 50 03 00 00 08 20 01 00 00 00 19 00 00 00 54 03 00 00 08 22 01 00 00 00 7b 00 00 00 6d 03 00 00 01 00 04 00 58 02 00 01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 11 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 3c 00 14 1e 0c 17 8c 0a 00 00 01 39 01 00 70 60 00 28 05 00 00 10 00 00 01 00 00 00 04 00 28 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 13 02 00 24 00 a1 00 00 00 a1 00 00 00 08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 23 20 65 00 01 03 00 01 03 00 01 33 00 37 00 3d 00 43 00 49 00 51 00 59 00 61 00 67 00 ad 00 00 00 ad 00 00 00 31 00 2e 00 00 00 61 00 2e 00 00 00 69 00 2e 00 00 00 28 00 31 00 29 00 00 00 28 00 61 00 29 00 00 00 28 00 69 00 29 00 00 00 31 00 29 00 00 00 61 00 29 00 00 00 01 00 00 00 04 00 28 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 03 1c 06 00 26 00 70 00 70 00 00 00 00 00 01 00 00 00 04 00 28 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 10 04 00 26 00 63 00 63 00 00 00 00 00 ff ff 48 36 00 00 03 00 00 00 26 02 00 00 26 34 00 00 08 23 7c 00 78 00 01 02 01 00 07 00 00 00 00 00 4c 00 49 00 42 00 52 00 41 00 52 00 59 00 2e 00 53 00 54 00 59 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 00 00 3c 00 14 1e 0c 17 8c 0a 00 00 01 39 01 00 70 60 00 28 05 00 00 10 00 00 00 00 00 ff ff 7a 00 4e 00 78 00 78 00 78 00 2c 01 01 00 2c 01 01 00 00 00 00 58 02 78 00 55 5e ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff dd 0a 10 00 83 01 05 00 03 00 02 00 21 10 00 dd dd 0b 0b 00 03 00 00 57 0b 00 dd dd 04 10 00 82 01 07 00 03 00 06 00 ff 10 00 dd dd 05 0b 00 03 00 00 00 0b 00 dd dd 06 13 00 82 01 07 00 02 00 06 00 1b 00 00 00 13 00 dd dd 07 0b 00 03 00 00 00 0b 00 dd 78 f1 02 03 00 f1 70 61 72 61 dd 08 17 00 83 01 07 00 02 00 06 00 1b 00 00 00 36 00 00 00 17 00 dd 8c d0 04 15 00 00 0b 00 09 00 01 b0 04 00 00 00 00 01 20 15 00 d0 8c dd 09 0b 00 03 00 00 00 0b 00 dd dd 04 10 00 82 01 07 00 03 00 06 00 ff 10 00 dd dd 05 0b 00 03 00 00 00 0b 00 dd dd 06 13 00 82 01 07 00 02 00 06 00 97 00 00 00 13 00 dd dd 07 0b 00 03 00 00 00 0b 00 dd dd 00 10 00 82 01 08 00 03 00 04 00 ff 10 00 dd dd 01 0b 00 03 00 00 00 0b 00 dd 63 68 72 dd 02 18 00 82 01 08 00 03 00 04 00 ff d0 00 00 00 01 00 05 00 18 00 dd dd 03 0b 00 03 00 00 00 0b 00 dd f1 02 06 00 f1 61 66 74 65 72 f1 02 07 00 f1 d4 25 0d 00 80 01 09 00 00 00 0d 00 d4 f1 03 07 00 f1 f1 03 06 00 f1");
        let d = read(&bytes).unwrap();
        let kind = |n: &str| d.styles.iter().find(|s| s.name == n).map(|s| s.kind);
        assert_eq!((kind("pp"), kind("cc")), (Some(StyleKind::Paragraph), Some(StyleKind::Character)), "{:?}", d.styles);
        let shown: String = d.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::StyleOn(n)) => format!("<{n}>"),
            El::Code(Code::StyleOff(n)) => format!("</{n}>"),
            El::Code(Code::HRt) => "|".into(),
            _ => String::new(),
        }).collect();
        assert_eq!(shown, "<pp>xpara</pp>|<pp><cc>chr</cc>after");
    }

    /// `D8/06` behind an outline: the numbers start where it says.
    #[test]
    fn a_new_paragraph_number_sets_where_the_outline_starts() {
        let packets = vec![(
            PF_CHILD_IDS,
            PT_OUTLINE,
            hx("08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 23 6e 41 00 01 03 00 01 03 00 01 33 00 37 00 3d 00 43 00 49 00 51 00 59 00 61 00 67 00 ad 00 00 00 ad 00 00 00 \
                31 00 2e 00 00 00 61 00 2e 00 00 00 69 00 2e 00 00 00 28 00 31 00 29 00 00 00 28 00 61 00 29 00 00 00 28 00 69 00 29 00 00 00 31 00 29 00 00 00 61 00 29 00 00 00"),
        )];
        let t = st(&[
            "d3 0e 12 00 80 01 01 00 05 00 20 65 00 01 03 12 00 d3",
            // eight levels from the first: 769 before the next number of level 1
            "d8 06 2d 00 00 12 00 08 00 01 03 00 00 00 00 00 00 00 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 2d 00 d8",
            "d4 32 0e 00 03 04 00 20 65 00 01 0e 00 d4 31 2e d4 33 0a 00 03 00 00 0a 00 d4",
            "'one",
        ]);
        let d = read(&build_pk(&packets, &t)).unwrap();
        assert_eq!(rc(&d.els), "[Par Num Def][Par Num:1]one");
        let def = d.els.iter().find_map(|e| if let El::Code(Code::ParNumDef(def)) = e { Some(def.clone()) } else { None }).unwrap();
        assert_eq!(def.levels.iter().map(|l| l.start).collect::<Vec<_>>(), [770, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(def.display()[0], "1.");
    }

    #[test]
    fn styles_outline_and_delay() {
        let packets = vec![
            style_packet("_Title", "Heading of the page"),
            // the codes of a delay: left margin 2"
            (0x06, PT_GENERAL_TEXT, hx("01 00 0a 00 00 00 1c 00 00 00 d2 00 0e 00 00 02 00 60 09 b0 04 0e 00 d2 d2 01 0e 00 00 02 00 b0 04 b0 04 0e 00 d2")),
            // an outline: 1. a. i. (1) (a) (i) 1) a)
            (
                PF_CHILD_IDS,
                PT_OUTLINE,
                hx("08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 23 6e 41 00 01 03 00 01 03 00 01 33 00 37 00 3d 00 43 00 49 00 51 00 59 00 61 00 67 00 ad 00 00 00 ad 00 00 00 \
                    31 00 2e 00 00 00 61 00 2e 00 00 00 69 00 2e 00 00 00 28 00 31 00 29 00 00 00 28 00 61 00 29 00 00 00 28 00 69 00 29 00 00 00 31 00 29 00 00 00 61 00 29 00 00 00"),
            ),
        ];
        let t = st(&[
            STYLE_ON,
            // delay 2 pages
            "d1 15 11 00 80 01 02 00 04 00 ff ff 02 00 11 00 d1",
            // a paragraph in the style: its codes (bold) stand in the text, its end holds the hard return
            "dd 04 10 00 82 01 01 00 03 00 3e 3f ff 10 00 dd f2 0c f2 dd 05 0a 00 03 00 00 0a 00 dd dd 06 0f 00 82 01 01 00 02 00 3e 3f 0f 00 dd dd 07 0a 00 03 00 00 0a 00 dd",
            "'head",
            "dd 08 0f 00 83 01 01 00 02 00 3e 3f 0f 00 dd 8c cc 8c f3 0c f3 dd 09 0a 00 03 00 00 0a 00 dd",
            // the outline, two numbered paragraphs (level 1, level 2) with the numbers as they were last shown
            "d3 0e 12 00 80 01 03 00 05 00 20 65 00 01 03 12 00 d3",
            "d4 32 0e 00 03 04 00 20 65 00 01 0e 00 d4 31 2e d4 33 0a 00 03 00 00 0a 00 d4 e0 30 0c 00 00 00 00 08 07 0c 00 e0",
            "'one/",
            "d4 32 0e 00 03 04 00 20 65 01 01 0e 00 d4 61 2e d4 33 0a 00 03 00 00 0a 00 d4 e0 30 0c 00 00 00 00 08 07 0c 00 e0",
            "'two",
            "d0 09 15 00 00 0b 00 09 00 01 78 05 84 03 05 00 01 20 15 00 d0",
            // where the delayed codes took effect they stand in the text once more
            "d1 16 11 00 03 07 00 01 1e 00 60 ce 02 00 11 00 d1 d2 00 0e 00 00 02 00 60 09 b0 04 0e 00 d2 d1 17 0a 00 03 00 00 0a 00 d1",
            "'three",
        ]);
        let d = read(&build_pk(&packets, &t)).unwrap();
        assert_eq!(rc(&d.els), "[Delay:2][Style On:_Title][BOLD]head[Style Off:_Title]/[Par Num Def][bold][Par Num:1][→Indent]one/[Par Num:2][→Indent]two[HPg]three");
        assert_eq!(d.styles.len(), 1);
        assert_eq!((d.styles[0].name.as_str(), d.styles[0].description.as_str(), d.styles[0].kind), ("_Title", "Heading of the page", StyleKind::Paragraph));
        let delay = d.els.iter().find_map(|e| if let El::Code(Code::Fmt(F::Delay(2, els))) = e { Some(els.clone()) } else { None }).unwrap();
        assert_eq!(rc(&delay), "[L/R Mar:2\",1\"]");
        let def = d.els.iter().find_map(|e| if let El::Code(Code::ParNumDef(def)) = e { Some(def.clone()) } else { None }).unwrap();
        assert_eq!(def.display(), ["1.", "a.", "i.", "(1)", "(a)", "(i)", "1)", "a)"]);
    }

    #[test]
    fn document_summary_and_redline_method() {
        let rec = |tag: u8, text: &str| {
            let mut r = vec![0, 0, tag, 0, 1, 0, 0, 0];
            r.extend(text.bytes().flat_map(|c| [c, 0]));
            r.extend([0, 0]);
            r[0] = r.len() as u8;
            r
        };
        // creation date, descriptive name, type, author, typist, subject, account, keywords, abstract
        let summary = [hx("12 00 0e 00 04 00 00 00 ea 07 0c 01 17 2e 00 00 00 00"), rec(0x11, "descname"), rec(0x12, "desctype"), rec(0x05, "authorname"), rec(0x30, "typistname"), rec(0x2E, "subjecttext"), rec(0x02, "accountname"), rec(0x1A, "keywordtext"), rec(0x01, "abstracttext")].concat();
        let packets = vec![(0x08, PT_SUMMARY, summary.clone()), (0x08, PT_DOC_FORMAT, hx("0c 23 7c 00 78 00 01 02 01 00 0b 00 00 00 00 00"))];
        let d = read(&build_pk(&packets, &text("x"))).unwrap();
        let s = &d.summary;
        assert_eq!((s.descriptive_name.as_str(), s.subject.as_str(), s.author.as_str(), s.typist.as_str(), s.comments.as_str()), ("descname", "subjecttext", "authorname", "typistname", "abstracttext"));
        assert_eq!(d.opts.redline, 1);
        // redline as the printer does it; a summary that is cut short
        let packets = vec![(0x08, PT_SUMMARY, summary[..40].to_vec()), (0x08, PT_DOC_FORMAT, hx("08 23 7c 00 78 00 01 02 01 00 06 00 00 00 00 00"))];
        let d = read(&build_pk(&packets, &text("x"))).unwrap();
        assert_eq!((d.opts.redline, d.summary.descriptive_name.as_str(), d.summary.author.as_str()), (0, "", ""));
    }

    /// A document with one of every code read above, for the tests with
    /// damaged files.
    fn everything() -> Vec<u8> {
        let mut packets: Vec<(u8, u8, Vec<u8>)> = style_packets().into_iter().map(|(t, d)| (PF_CHILD_IDS, t, d)).collect();
        packets.extend([
            gtext("70 61 67 65 80 d4 40 0a 00 03 00 00 0a 00 d4 da 04 0d 00 03 01 00 00 00 00 0d 00 da 35 da 05 0a 00 03 00 00 0a 00 da d4 41 0a 00 03 00 00 0a 00 d4"),
            (0, PT_BOOKMARK, hx("ff ff 08 5f 6d 00 61 00 72 00 6b 00 6f 00 6e 00 65 00 00 00")),
            (0, PT_BOOKMARK_NAME, hx("6d 00 61 00 72 00 6b 00 6f 00 6e 00 65 00 00 00")),
            (0, PT_FILE_NAME, hx("43 00 3a 00 5c 00 42 00 37 00 00 00")),
            (0x05, PT_COMMENT, hx("01 00 0b 00 00 00 00 00")),
        ]);
        let t = st(&[
            STYLE_ON,
            "d6 04 1c 00 80 01 0b 00 01 00 03 00 00 00 00 00 ff ff 00 6a 00 43 5b 3a 3b 1c 00 d6",
            "d1 03 37 00 80 01 00 00 16 00 00 00 00 00 00 58 02 06 00 00 58 02 00 00 00 00 00 00 00 64 c8 00 00 00 00 58 02 00 00 00 58 02 00 00 00 00 00 00 00 64 c8 00 37 00 d1",
            "d1 10 44 00 80 02 03 00 08 00 12 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 b0 04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 10 00 10 00 10 00 10 00 00 00 00 00 00 00 44 00 d1",
            "d3 04 21 00 00 0d 00 01 b0 04 03 02 00 00 02 60 09 87 84 03 01 b0 04 02 00 60 09 01 10 0e 21 00 d3",
            "d3 17 2f 00 80 03 00 00 00 00 00 00 1e 00 01 00 00 00 00 00 00 00 00 00 00 00 64 00 00 05 00 00 00 00 00 00 00 00 00 00 02 00 00 00 2f 00 d3",
            "e2 05 0e 00 00 04 00 00 00 00 00 0e 00 e2",
            "'w",
            "e2 04 0e 00 00 04 00 00 00 00 00 0e 00 e2",
            "'ord",
            "d4 25 0d 00 80 01 0c 00 00 00 0d 00 d4",
            "d7 00 12 00 83 01 0b 00 00 00 00 00 00 00 00 12 00 d7 f2 05 f2 da 0e 0b 00 03 01 00 00 0b 00 da 31 da 0f 0a 00 03 00 00 0a 00 da f3 05 f3 d7 01 0a 00 03 00 00 0a 00 d7",
            "cc",
            "d3 0f 44 00 80 02 0a 00 09 00 12 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 78 05 c8 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 31 00 31 00 31 00 31 00 00 00 00 00 00 00 44 00 d3",
            "d4 34 10 00 82 02 0e 00 0d 00 01 00 01 10 00 d4 f2 0c f2 d4 35 0a 00 03 00 00 0a 00 d4",
            "'jump",
            "d4 36 0e 00 02 00 00 20 00 00 00 0e 00 d4 f3 0c f3 d4 37 0a 00 03 00 00 0a 00 d4",
            "d4 42 0a 00 01 00 00 0a 00 d4",
            "'hid",
            "d4 43 0e 00 01 00 00 6e 00 00 00 0e 00 d4",
            "d4 1d 15 00 80 01 0f 00 00 00 04 00 bc 02 c8 00 27 00 15 00 d4",
            "cc",
            "d2 02 22 00 00 0f 00 03 00 00 01 00 02 00 00 80 01 b0 04 00 00 80 00 00 00 01 00 00 00 00 00 22 00 d2",
            "'left",
            "d0 07 15 00 00 0b 00 09 00 01 78 05 c8 00 01 00 01 20 15 00 d0",
            "e0 d0 10 00 00 00 00 a0 05 0c 00 08 07 10 00 e0",
            "'right",
        ]);
        build_pk(&packets, &t)
    }

    #[test]
    fn everything_together() {
        let d = read(&everything()).unwrap();
        assert_eq!(
            rc(&d.els),
            "[Watermark A:Every page;page ^B][Pg Numbering:Bottom Center][Page Border:Double;Fill 20%][Drop Cap:5]word[Bookmark:markone][Footnote:page ^B]/\
             [Para Border:L Single,R Double,T Dashed,B None;Fill 50%][Link:C:\\B7#markone]jump[Link End][HIDDEN]hid[Comment:page ]/[Col Def:Parallel/Block Pro;2;1\",3.75\";4.75\",7.5\"][Col On][hidden]left[HPg][DEC TAB]right"
        );
        assert_eq!(d.init.tabs.stops.len(), 9);
    }

    #[test]
    fn encrypted() {
        let mut b = sample();
        b[12] = 0x34;
        assert!(read(&b).unwrap_err().contains("password"));
    }

    /// A document with boxes, lines, a floating cell and the page and
    /// line format codes of round three, for the tests with damaged files.
    fn everything_more() -> Vec<u8> {
        let head = "00 00 00 00 00 00 00 00 00 00 00 00 00 00";
        let mut packets = box_packets();
        packets.extend([
            style_packet("_Title", "Heading"),
            // 10: delayed codes, 11: an outline, 12: summary, 13: redline method
            (0x06, PT_GENERAL_TEXT, hx("01 00 0a 00 00 00 0e 00 00 00 d2 00 0e 00 00 02 00 60 09 b0 04 0e 00 d2")),
            (PF_CHILD_IDS, PT_OUTLINE, hx("00 00 23 6e 41 00 01 03 00 01 03 00 01 21 00 25 00 2b 00 2b 00 2b 00 2b 00 2b 00 2b 00 2b 00 ad 00 00 00 31 00 2e 00 00 00 61 00 2e 00 00 00")),
            (0x08, PT_SUMMARY, hx("0e 00 11 00 01 00 00 00 61 00 62 00 00 00 0c 00 05 00 01 00 00 00 63 00 00 00")),
            (0x08, PT_DOC_FORMAT, hx("0c 23 7c 00 78 00 01 02 01 00 0b 00 00 00 00 00")),
        ]);
        let mut t = st(&[
            "d8 02 11 00 00 04 00 01 00 07 00 01 01 00 11 00 d8 d9 02 0e 00 00 02 00 00 03 01 00 0e 00 d9",
            "d1 13 0c 00 00 01 00 01 00 0c 00 d1 d1 05 0c 00 00 01 00 01 00 0c 00 d1 d1 14 10 00 00 02 00 02 02 01 01 00 00 10 00 d1 d1 02 0d 00 00 01 00 08 00 5a 0d 00 d1",
            "d1 15 11 00 80 01 0a 00 04 00 ff ff 02 00 11 00 d1",
            "dd 04 10 00 82 01 09 00 03 00 3e 3f ff 10 00 dd f2 0c f2 dd 05 0a 00 03 00 00 0a 00 dd",
            "'head",
            "dd 08 0f 00 83 01 09 00 02 00 3e 3f 0f 00 dd 8c cc 8c f3 0c f3 dd 09 0a 00 03 00 00 0a 00 dd",
            "d3 13 0b 00 00 01 00 01 0b 00 d3 d3 00 0e 00 00 02 00 2c 01 00 00 0e 00 d3 d3 0c 0e 00 00 02 00 58 02 00 00 0e 00 d3 d3 0d 0e 00 00 02 00 84 03 00 00 0e 00 d3",
            "d4 00 0e 00 00 02 00 2c 00 2e 00 0e 00 d4 d4 05 0d 00 00 03 00 00 58 02 0d 00 d4 d4 1c 0e 00 00 02 00 4e 4c 55 53 0e 00 d4",
            "d3 12 3d 00 80 01 00 00 19 00 00 00 00 00 00 58 02 17 d0 02 01 00 01 00 00 58 00 00 00 00 00 00 00 64 00 00 00 00 58 02 16 d0 02 01 00 01 00 00 58 02 00 00 00 00 00 00 00 64 3d 00 d3",
            "d1 06 0c 00 00 01 00 01 00 0c 00 d1 d4 1f 0b 00 00 01 00 05 0b 00 d4 d3 06 0c 00 00 01 00 01 00 0c 00 d3 d3 02 0c 00 00 01 00 1e 19 0c 00 d3",
            "d4 29 14 00 00 06 00 61 00 62 00 00 00 78 00 01 00 14 00 d4 d4 20 0f 00 83 01 00 00 00 00 ea e8 0f 00 d4 31 d4 21 0a 00 03 00 00 0a 00 d4",
            "d3 0e 12 00 80 01 0b 00 05 00 20 65 00 01 03 12 00 d3 d4 32 0e 00 03 04 00 20 65 01 01 0e 00 d4 61 2e d4 33 0a 00 03 00 00 0a 00 d4",
            "'x/",
        ]);
        t.extend(vg(0xDF, 1, &[1, 5, 7], &hx(&format!("{head} 2a 00 26 00 00 70 0d 00 00 5c 07 01 01 00 00 00 60 09 00 08 07 0d 00 00 60 03 08 00 00 c0 01 01 25 22 e6 2d 04 00 00 80 01 01 00 00"))));
        t.extend(vg(0xDF, 2, &[2, 8], &hx(&format!("{head} 1d 00 19 00 00 60 0a 00 00 30 05 80 f3 01 02 01 c8 00 09 00 00 60 01 04 00 00 80 01 01 00 00"))));
        t.extend(vg(0xDF, 1, &[1], &hx(&format!("{head} 1a 00 16 00 00 42 0c 00 00 70 07 01 05 00 00 01 02 01 10 0e 04 00 00 40 0f 01 00 00"))));
        t.extend(vg(0xDF, 3, &[], &hx(&format!("{head} 10 00 02 01 b0 04 01 02 b0 04 3c 00 10 0e 00 00 00 00 05 00 00 00 00 00 64"))));
        t.extend(vg(0xD4, 0x44, &[0, 0], &hx("00 00 00 00 00 03 00 00 00 00 00 00 00 00 24 00 0a 14 00 74 00 61 00 62 00 6c 00 65 00 5f 00 61 00 2e 00 61 00 31 00 03 1e 00 00 00 00 00 00 00 40 01 00 32")));
        t.extend(text("0"));
        t.extend(vg(0xD4, 0x45, &[], &[]));
        build_pk(&packets, &t)
    }

    #[test]
    fn everything_more_together() {
        let d = read(&everything_more()).unwrap();
        assert_eq!(
            rc(&d.els).replace("[Box Num]", ""),
            "[Pg Num:vii][Dbl-Sided Print:Long Edge][Cntr Pgs:On][Subdivide Page:2,2][Suppress:HB][Delay:2][Style On:_Title][BOLD]head[Style Off:_Title]/\
             [Force:Odd][Ln Height:0.25\"][Lft Mar Adj:0.5\"][Rgt Mar Adj:0.75\"][Decml/Algn Char:,,,][bold][AdvDn:0.5\"][Lang:NL][Ln Num:On][W/O On][Cndl EOP:5][Hyph On][HZone:12%,4%][Ovrstk:ab][Date:3 1, 4][Par Num Def][Par Num:2]x/\
             [Fig Box:#;WONE.WPG;capone][Text Box:#;;][Fig Box:#;;;Flow:Left][HLine:Left,Baseline,3\",0.05\",100%][Flt Cell Begin:TABLE_A.A1*2]0[Flt Cell End]"
        );
        assert_eq!((d.summary.descriptive_name.as_str(), d.summary.author.as_str(), d.opts.redline, d.styles.len()), ("ab", "c", 1, 1));
    }

    #[test]
    fn never_panics_on_damaged_files() {
        let tbl = table(DEF, COLS4, &[(true, &[], "85 02 02 85", "a"), (false, &[5, 2, 6, 4, 8], "84 03 02 00 00 10 00 00 84 8b 01 8b", "b"), (true, &[], "85 82 01 85 80 04 00 00 80", "")]);
        // number types, a typed number, formulas, lock
        let extras = table(
            DEF,
            COLS4,
            &[
                (true, &[], "81 15 00 0d 00 1e 00 00 00 00 00 00 28 40 02 00 31 32 15 00 81 88 52 a4 00 01 88 89 00 00 00 00 00 00 28 40 00 89", "$12.00"),
                (false, &[], "88 b4 82 00 01 88 84 c0 00 02 00 00 00 00 84", "a"),
                (false, &[], "81 2a 00 22 00 17 40 02 00 02 00 01 40 02 00 01 00 18 03 17 1e 00 00 00 00 00 00 00 40 01 00 32 02 40 02 00 00 00 18 2a 00 81", "0"),
                (false, &[], "81 1f 00 17 00 0d 15 40 00 00 fd ff 16 40 00 00 fe ff 18 15 06 0a 04 00 78 00 79 00 1f 00 81", "1"),
                (true, &[], "81 13 00 0b 00 05 40 00 00 01 00 06 11 09 00 00 13 00 81", ""),
                (false, &[], "81 13 00 0b 00 07 30 01 00 ff ff 02 00 ff ff 18 13 00 81", "0"),
            ],
        );
        // a picture of version 2 and the codes of a formula, damaged
        let pic = hx(SQUARE_WPG2);
        let curve = [&pic[..pic.len() - 28], &hx("04 17 00 32 2a e0 07 00 00 00 02 00 00 00 02 00 00 00 64 00 00 00 00 00 c8 00 00 00 02 00 00 00 00 00 00 00 00 00 64 00 00 00 c8 00 64 00 2c 01 00 00 2c 01 00 00 04 02 00 00")[..]].concat();
        let formula = hx("0e 01 02 01 17 40 02 00 02 00 01 0d 15 40 00 00 fd ff 16 1e 00 00 00 00 00 00 00 40 01 00 32 18 18 03 0a 04 00 78 00 79 00 15 06 09 02 00 61 62 06");
        assert!(picture(&curve).is_some() && formula_text(&formula, 1, 5).is_some());
        let mut seed = 99u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            seed >> 8
        };
        for _ in 0..20000 {
            let mut p = if next() % 2 == 0 { pic.clone() } else { curve.clone() };
            let mut f = formula.clone();
            for _ in 0..3 {
                let (k, v) = (next() as usize % p.len(), next() as u8);
                p[k] = v;
                let (k, v) = (next() as usize % f.len(), next() as u8);
                f[k] = v;
            }
            let _ = picture(&p);
            let _ = picture(&p[..next() as usize % p.len()]);
            let _ = formula_text(&f, 0, 0);
            let _ = formula_text(&f[..next() as usize % f.len()], 3, 2);
        }
        for bytes in [sample(), tbl, extras, everything(), everything_more(), std::fs::read("tests/data/formats/WP6.wpd").unwrap()] {
            for n in 0..bytes.len() {
                let _ = read(&bytes[..n]);
            }
            let mut seed = 12345u32;
            for _ in 0..3000 {
                let mut b = bytes.clone();
                for _ in 0..4 {
                    seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                    let k = (seed >> 8) as usize % b.len();
                    b[k] = (seed >> 3) as u8;
                }
                let _ = read(&b);
            }
        }
    }
}
