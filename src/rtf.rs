//! RTF (Rich Text Format) reader.
//!
//! Converts an RTF file into the WP code stream, following the same
//! conventions as the .docx reader: run properties become paired attribute
//! codes, paragraph alignment becomes `[Just:…]`, `\page` becomes `[HPg]`,
//! tables are flattened (Tab between cells, HRt after each row), footnotes
//! become `Code::Note` and the primary header/footer `Code::HeadFoot`.
//!
//! Written from the RTF 1.9.1 specification.

use crate::doc::*;
use crate::fmt::{Border, Fmt};
use crate::notes::NoteOpts;
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Windows code pages (also used by the .doc reader)

const CP1252_80: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";
const CP1251_80: &str = "ЂЃ‚ѓ„…†‡€‰Љ‹ЊЌЋЏђ‘’“”•–—\u{98}™љ›њќћџ\u{a0}ЎўЈ¤Ґ¦§Ё©Є«¬\u{ad}®Ї°±Ііґµ¶·ё№є»јЅѕї";
const CP1250_80: &str = "€\u{81}‚\u{83}„…†‡\u{88}‰Š‹ŚŤŽŹ\u{90}‘’“”•–—\u{98}™š›śťžź\u{a0}ˇ˘Ł¤Ą¦§¨©Ş«¬\u{ad}®Ż°±˛ł´µ¶·¸ąş»Ľ˝ľżŔÁÂĂÄĹĆÇČÉĘËĚÍÎĎĐŃŇÓÔŐÖ×ŘŮÚŰÜÝŢßŕáâăäĺćçčéęëěíîďđńňóôőö÷řůúűüýţ˙";

fn nth_char(s: &str, i: usize) -> char {
    s.chars().nth(i).unwrap_or('\u{fffd}')
}

/// Decode one byte of a single-byte Windows/DOS code page.
/// Supported: 1250 (Central European), 1251 (Cyrillic), 1252 (Western,
/// also the fallback for anything unknown), 437 and 850 (DOS).
pub fn decode_byte(b: u8, cp: u32) -> char {
    if b < 0x80 {
        return b as char;
    }
    let i = (b - 0x80) as usize;
    match cp {
        1251 => {
            if b >= 0xC0 {
                char::from_u32(0x410 + (b as u32 - 0xC0)).unwrap_or('?')
            } else {
                nth_char(CP1251_80, i)
            }
        }
        1250 => nth_char(CP1250_80, i),
        437 => nth_char(crate::fileio::CP437_HIGH, i),
        850 => nth_char(crate::fileio::CP850_HIGH, i),
        _ => {
            if b < 0xA0 {
                nth_char(CP1252_80, i)
            } else {
                b as char
            }
        }
    }
}

/// Map a character of a symbol font (Symbol, Wingdings) to Unicode.
/// `c` is the code in the font (0x20..0xFF, or the 0xF020..0xF0FF private
/// use form).  Returns None for fonts that are not symbol fonts and for
/// ordinary characters.
pub fn symbol_char(font: &str, c: u32) -> Option<char> {
    let private = (0xF020..=0xF0FF).contains(&c);
    let code = if private { c - 0xF000 } else { c };
    if code > 0xFF {
        return None;
    }
    let f = font.to_ascii_lowercase();
    let mapped = if f.starts_with("symbol") {
        // the complete Symbol font encoding
        const LOW: &str = " !∀#∃%&∋()∗+,−./0123456789:;<=>?≅ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟΠΘΡΣΤΥςΩΞΨΖ[∴]⊥_‾αβχδεφγηιϕκλμνοπθρστυϖωξψζ{|}∼";
        const HIGH: &str = "€ϒ′≤⁄∞ƒ♣♦♥♠↔←↑→↓°±″≥×∝∂•÷≠≡≈…⏐⎯↵ℵℑℜ℘⊗⊕∅∩∪⊃⊇⊄⊂⊆∈∉∠∇®©™∏√⋅¬∧∨⇔⇐⇑⇒⇓◊〈®©™∑⎛⎜⎝⎡⎢⎣⎧⎨⎩⎪〉∫⌠⎮⌡⎞⎟⎠⎤⎥⎦⎫⎬⎭";
        match code {
            0x20..=0x7E => LOW.chars().nth((code - 0x20) as usize),
            0xA0..=0xFE => HIGH.chars().nth((code - 0xA0) as usize).filter(|&c| c != '\u{f8ff}'),
            _ => None,
        }
    } else if code <= 0x20 || code == 0xA0 {
        // spaces stay spaces in every font
        None
    } else if f.starts_with("wingdings") || f.starts_with("webdings") || f.starts_with("zapf") {
        Some(match code {
            0x6C | 0x9F | 0xA1 | 0xA4 => '●',
            0x6E | 0x71 | 0x72 | 0x6F | 0x70 => '■',
            0xA7 => '▪',
            0xA8 => '□',
            0x75 | 0x76 | 0x77 => '◆',
            0xD8 | 0xE0 | 0xE8 | 0xF0 | 0xD7 | 0xDF => '►',
            0xFC | 0xFE => '√',
            0xFB | 0xFD => '×',
            _ => '•',
        })
    } else {
        None
    };
    match mapped {
        Some(m) => Some(m),
        None if private => char::from_u32(code),
        None => None,
    }
}

pub fn is_symbol_font(name: &str) -> bool {
    let f = name.to_ascii_lowercase();
    ["symbol", "wingdings", "webdings", "zapf"].iter().any(|p| f.starts_with(p))
}

/// RTF/Windows font charset → code page.
pub fn charset_cp(charset: i32) -> Option<u32> {
    Some(match charset {
        0 => 1252,
        204 => 1251,
        238 => 1250,
        255 => 850,
        // others (Greek, Turkish, Baltic, Asian) fall back to the document
        // code page
        _ => return None,
    })
}

// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Dest {
    Text,
    Skip,
    FontTbl,
    RevTbl,
}

#[derive(Clone)]
struct GState {
    b: bool,
    i: bool,
    ul: u8, // 0 none, 1 single, 2 double
    strike: bool,
    scaps: bool,
    caps: bool,
    sup: bool,
    sub: bool,
    outl: bool,
    shad: bool,
    hidden: bool,
    rev_ins: bool,
    rev_del: bool,
    auth: i32,
    auth_del: i32,
    dttm: i32,
    dttm_del: i32,
    f: Option<i32>,
    fs: u32,
    uc: u32,
    just: Justify,
    /// `\fi`, `\sa` and `\sl` of the paragraph (twips)
    fi: i32,
    sa: i32,
    sl: i32,
    /// `\slmult1`: `sl` is in 240ths of a line
    slmult: bool,
    intbl: bool,
    dest: Dest,
    /// `\cf`: entry of the colour table
    cf: i32,
    /// inside a field result (the colour of a link is not a print colour)
    in_field: bool,
    /// paragraph: border lines top, left, bottom, right; `\shading`
    /// (1/100 %) and `\cbpat`; `\dropcapli` and `\dropcapt`
    pb: [Option<LineStyle>; 4],
    pshading: i32,
    pcbpat: i32,
    dropli: i32,
    dropt: i32,
    /// `\dfrmtxtx` (twips): the room between a drop cap and its text
    dropx: i32,
    /// … of each side what a `LineStyle` does not say (linefill.rs)
    pbx: [BrdrX; 4],
}

/// More of a border line: the entry of the colour table (`\brdrcf`, 0 =
/// none), thin thick or thick thin (the pen style, 0 = neither), a shadow.
#[derive(Clone, Copy, Default, PartialEq)]
struct BrdrX {
    cf: i32,
    style: u8,
    shadow: bool,
}

impl BrdrX {
    fn word(&mut self, word: &str, p: Option<i32>) {
        match word {
            "brdrcf" => self.cf = p.unwrap_or(0),
            "brdrsh" => self.shadow = true,
            w if w.starts_with("brdrtnth") => self.style = crate::linefill::THIN_THICK,
            w if w.starts_with("brdrthtn") => self.style = crate::linefill::THICK_THIN,
            "brdrw" => {}
            _ => self.style = 0,
        }
    }
}

/// The border the lines of four sides (top, left, bottom, right) make,
/// with the colours of `colors` and a fill.
fn border_of(lines: [Option<LineStyle>; 4], x: [BrdrX; 4], colors: &[Option<(u8, u8, u8)>], fill: crate::linefill::Fill) -> Option<Border> {
    let pen = |i: usize| {
        lines[i].filter(|l| *l != LineStyle::None).map(|l| crate::linefill::Pen {
            style: if x[i].style != 0 { x[i].style } else { l as u8 },
            color: colors.get(x[i].cf.max(0) as usize).copied().flatten().filter(|c| x[i].cf > 0 && *c != (0, 0, 0)),
        })
    };
    crate::borders::from_word_pens([pen(0), pen(1), pen(2), pen(3)], fill, (0..4).any(|i| x[i].shadow && lines[i].is_some_and(|l| l != LineStyle::None)))
}

impl GState {
    fn new() -> GState {
        GState {
            b: false,
            i: false,
            ul: 0,
            strike: false,
            scaps: false,
            caps: false,
            sup: false,
            sub: false,
            outl: false,
            shad: false,
            hidden: false,
            rev_ins: false,
            rev_del: false,
            auth: 0,
            auth_del: 0,
            dttm: 0,
            dttm_del: 0,
            f: None,
            fs: 24,
            uc: 1,
            just: Justify::Left,
            fi: 0,
            sa: 0,
            sl: 0,
            slmult: false,
            intbl: false,
            dest: Dest::Text,
            cf: 0,
            in_field: false,
            pb: [None; 4],
            pshading: 0,
            pcbpat: 0,
            dropli: 0,
            dropt: 0,
            dropx: 0,
            pbx: [BrdrX::default(); 4],
        }
    }
    fn plain(&mut self) {
        let keep = (self.uc, self.just, self.intbl, self.dest, self.in_field, self.pb, self.pshading, self.pcbpat, self.dropli, self.dropt);
        let (pbx, dropx) = (self.pbx, self.dropx);
        *self = GState::new();
        (self.uc, self.just, self.intbl, self.dest, self.in_field, self.pb, self.pshading, self.pcbpat, self.dropli, self.dropt) = keep;
        (self.pbx, self.dropx) = (pbx, dropx);
    }
    /// `\pard`: the paragraph properties start again.
    fn pard(&mut self) {
        self.just = Justify::Left;
        (self.fi, self.sa, self.sl, self.slmult) = (0, 0, 0, false);
        self.intbl = false;
        (self.pb, self.pshading, self.pcbpat, self.dropli, self.dropt, self.dropx) = ([None; 4], 0, 0, 0, 0, 0);
        self.pbx = [BrdrX::default(); 4];
    }
    /// The paragraph holds the letter of a drop cap.
    fn drop_cap(&self) -> bool {
        self.dropli >= 2 && self.dropt > 0
    }
}

/// What the `\brdr…` words that follow describe.
#[derive(Clone, Copy, PartialEq)]
enum BrdrOf {
    /// a table cell (`brdr_side`) or something we do not keep
    Other,
    /// side of the paragraph (4 = `\box`, all four)
    Para(usize),
    /// side of the page
    Page(usize),
}

/// A line after one more `\brdr…` word.
fn brdr_word(cur: LineStyle, word: &str, p: Option<i32>) -> LineStyle {
    match word {
        "brdrs" | "brdrhair" => LineStyle::Single,
        "brdrth" => LineStyle::Thick,
        "brdrdot" => LineStyle::Dotted,
        "brdrnone" | "brdrnil" | "brdrtbl" => LineStyle::None,
        // the width (twips) tells the solid lines apart
        "brdrw" => match cur {
            LineStyle::Single | LineStyle::Thick | LineStyle::ExtraThick if p.unwrap_or(0) > 0 => crate::fmt_build::solid_by_width(p.unwrap_or(0) as f64 / 20.0),
            other => other,
        },
        w if w.starts_with("brdrdash") => LineStyle::Dashed,
        _ => LineStyle::Double,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum TKind {
    Main,
    Note(NoteKind),
    HeadFoot(u8, Occurrence),
}

struct Target {
    els: Vec<El>,
    attrs: AttrSet,
    font: FontSpec,
    just: Justify,
    /// `[First Ln Ind]` and `[Para Spacing]` in effect
    par: (i32, u32),
    /// `[Ln Spacing]` in effect
    lines: u32,
    para_started: bool,
    pending_tab: bool,
    depth: usize,
    kind: TKind,
    tbl: TableState,
    rev: Option<(bool, String, String)>,
    /// print colour of the text so far (`[Color]`)
    color: u32,
    /// the `[Drop Cap]` code of a drop cap paragraph whose `\par` was
    /// left out: the paragraph after it continues the line, and its
    /// paragraph codes go in front of that code
    drop_at: Option<usize>,
    /// how many characters the drop caps hold as the last `[Drop Cap Def]` says
    drop_len: u8,
    /// … and how far the text beside them is shifted right (WPU)
    drop_shift: i32,
    /// where the codes of the current paragraph stand
    para_at: usize,
}

fn sync_rev(t: &mut Target, want: Option<(bool, String, String)>) {
    if t.rev == want {
        return;
    }
    if let Some((del, _, _)) = t.rev.take() {
        t.els.push(El::Code(Code::RevOff { del }));
    }
    if let Some((del, author, date)) = want {
        t.els.push(El::Code(Code::RevOn { del, author: author.clone(), date: date.clone() }));
        t.rev = Some((del, author, date));
    }
}

/// Table building state shared by the RTF and .doc readers: produces
/// `[Tbl Def][Row][Cell]…[Cell]…[Row]…[Tbl Off]` like the .docx reader.
#[derive(Default)]
pub(crate) struct TableState {
    pub in_tbl: bool,
    pub def_at: usize,
    pub need_row: bool,
    pub pending_cell: bool,
    /// rows finished so far in the open table
    pub rows_done: usize,
    /// per row, per cell: `MRG_*` flags of joined cells (RTF only)
    pub merge: Vec<Vec<u8>>,
    /// lines, shading and options found for the open table (RTF only),
    /// stored when it closes — see `fmt_build::apply_table_in`
    pub info: crate::fmt_build::TableIn,
}

/// `\clmgf`, `\clmrg`, `\clvmgf`, `\clvmrg`: first / further cell of a
/// range joined across, first / further cell of a range joined down.
pub(crate) const MRG_HF: u8 = 1;
pub(crate) const MRG_H: u8 = 2;
pub(crate) const MRG_VF: u8 = 4;
pub(crate) const MRG_V: u8 = 8;

impl TableState {
    /// Make sure a table is open (when `intbl`) or closed (when not), and
    /// that the current cell's codes have been written.
    pub fn sync(&mut self, els: &mut Vec<El>, intbl: bool, cols: &[i32], text_width: i32) {
        if intbl && !self.in_tbl {
            if !matches!(els.last(), None | Some(El::Code(Code::HRt)) | Some(El::Code(Code::HPg))) {
                els.push(El::Code(Code::HRt));
            }
            self.def_at = els.len();
            els.push(El::Code(Code::TblDef { cols: cols.to_vec() }));
            self.in_tbl = true;
            self.need_row = true;
            self.pending_cell = false;
            self.rows_done = 0;
            self.merge.clear();
            self.info = crate::fmt_build::TableIn { unstated_none: true, ..Default::default() };
        } else if !intbl && self.in_tbl {
            self.close(els, text_width);
        }
        if self.in_tbl {
            if self.need_row {
                els.push(El::Code(Code::Row));
                els.push(El::Code(Code::Cell));
                self.need_row = false;
                self.pending_cell = false;
            } else if self.pending_cell {
                els.push(El::Code(Code::Cell));
                self.pending_cell = false;
            }
        }
    }

    /// End of a cell: the next content starts a new cell.
    pub fn cell_end(&mut self) {
        if self.in_tbl {
            self.pending_cell = true;
        }
    }

    /// End of a row; `cols` are the row's column widths (used when the
    /// table definition has none yet).
    pub fn row_end(&mut self, els: &mut [El], cols: &[i32]) {
        if !self.in_tbl {
            return;
        }
        self.pending_cell = false;
        self.need_row = true;
        self.rows_done += 1;
        if let Some(El::Code(Code::TblDef { cols: c })) = els.get_mut(self.def_at) {
            if c.len() < cols.len() {
                *c = cols.to_vec();
            }
        }
    }

    pub fn close(&mut self, els: &mut Vec<El>, text_width: i32) {
        if !self.in_tbl {
            return;
        }
        self.in_tbl = false;
        self.need_row = false;
        self.pending_cell = false;
        els.push(El::Code(Code::TblOff));
        let ncols = crate::tables::parse(els, self.def_at).map(|t| t.rows.iter().map(|r| r.len()).max().unwrap_or(1)).unwrap_or(1).max(1);
        if let Some(El::Code(Code::TblDef { cols })) = els.get_mut(self.def_at) {
            cols.retain(|w| *w > 0);
            if cols.len() < ncols {
                let w = (text_width / ncols as i32).max(300);
                cols.resize(ncols, w);
            }
        }
        self.joins(els);
        crate::fmt_build::apply_table_in(els, self.def_at, &std::mem::take(&mut self.info));
    }

    /// What the definition of the row that is about to end says (before
    /// `row_end`): its cells, whether it is a header row, and — taken
    /// from the first row — position and cell spacing of the table.
    pub fn row_fmt(&mut self, cells: &[crate::fmt_build::CellIn], header: bool, pos: Option<TblPos>, pad: [Option<i32>; 4]) {
        if !self.in_tbl {
            return;
        }
        let r = self.rows_done;
        for (c, x) in cells.iter().enumerate() {
            if *x != Default::default() {
                *self.info.cell(r, c) = *x;
            }
        }
        if header && self.info.header_rows == r {
            self.info.header_rows = r + 1;
        }
        if r == 0 {
            self.info.pos = pos;
            self.info.pad = pad;
        }
    }

    /// The row that is about to end has a fixed height (WPU; before `row_end`).
    pub fn row_height(&mut self, h: i32) {
        if self.in_tbl {
            self.info.rows.entry(self.rows_done).or_default().height = Some(h.max(60));
        }
    }

    /// The merge flags of the row that is about to end (before `row_end`).
    pub fn row_merge(&mut self, flags: &[u8]) {
        if self.in_tbl && flags.iter().any(|f| *f != 0) {
            self.merge.resize(self.rows_done + 1, vec![]);
            self.merge[self.rows_done] = flags.to_vec();
        }
    }

    /// Turn the collected merge flags into `[Join]` codes (the covered
    /// cells are already there as empty cells).
    fn joins(&mut self, els: &mut Vec<El>) {
        let merge = std::mem::take(&mut self.merge);
        if merge.is_empty() {
            return;
        }
        let Some(t) = crate::tables::parse(els, self.def_at) else { return };
        let flag = |r: usize, c: usize| if c < t.rows.get(r).map_or(0, |x| x.len()) { merge.get(r).and_then(|m| m.get(c)).copied().unwrap_or(0) } else { 0 };
        let mut used: Vec<Vec<bool>> = t.rows.iter().map(|r| vec![false; r.len()]).collect();
        let mut ins: Vec<(usize, u8, u8)> = vec![];
        for r in 0..t.rows.len() {
            for c in 0..t.rows[r].len() {
                let f = flag(r, c);
                if used[r][c] || f & (MRG_HF | MRG_VF) == 0 || f & MRG_H != 0 || (f & MRG_V != 0 && f & MRG_VF == 0) {
                    continue;
                }
                let mut cols = 1;
                while f & MRG_HF != 0 && cols < 255 && flag(r, c + cols) & MRG_H != 0 && !used[r][c + cols] {
                    cols += 1;
                }
                let mut rows = 1;
                while f & MRG_VF != 0 && rows < 255 && flag(r + rows, c) & MRG_V != 0 && !used[r + rows][c] {
                    rows += 1;
                }
                if cols * rows <= 1 {
                    continue;
                }
                for row in used.iter_mut().skip(r).take(rows) {
                    for u in row.iter_mut().skip(c).take(cols) {
                        *u = true;
                    }
                }
                ins.push((t.rows[r][c] + 1, cols as u8, rows as u8));
            }
        }
        for (at, cols, rows) in ins.into_iter().rev() {
            els.insert(at, El::Code(Code::Join { cols, rows }));
        }
    }
}

/// The colour table of an RTF file: `{\colortbl;\red…\green…\blue…;…}`
/// (an empty entry = "auto").
fn color_table(data: &[u8]) -> Vec<Option<(u8, u8, u8)>> {
    let key = b"{\\colortbl";
    let Some(at) = data.windows(key.len()).position(|w| w == key) else { return vec![] };
    let body = &data[at + key.len()..];
    let end = body.iter().position(|b| *b == b'}').unwrap_or(body.len());
    let text = String::from_utf8_lossy(&body[..end]);
    let mut out = vec![];
    let mut parts: Vec<&str> = text.split(';').collect();
    parts.pop(); // what follows the last ';'
    for entry in parts.into_iter().take(1024) {
        let val = |k: &str| entry.split(k).nth(1).map(|v| v.chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).and_then(|v| v.parse::<u32>().ok()).map(|v| v.min(255) as u8);
        out.push(match (val("\\red"), val("\\green"), val("\\blue")) {
            (Some(r), Some(g), Some(b)) => Some((r, g, b)),
            _ => None,
        });
    }
    out
}

/// Column widths (WPU) from cell right boundaries in twips.
pub(crate) fn widths_from_bounds(bounds: &[i32], left: i32) -> Vec<i32> {
    let mut prev = left;
    let mut out = vec![];
    for &b in bounds {
        let w = ((b as i64 - prev as i64) * 1200 / 1440).clamp(120, 1200 * 40) as i32;
        out.push(w);
        prev = b;
    }
    out
}

impl Target {
    fn new(kind: TKind, depth: usize, font: FontSpec) -> Target {
        Target { els: vec![], attrs: AttrSet::default(), font, just: Justify::Left, par: (0, 100), lines: 100, para_started: false, pending_tab: false, depth, kind, tbl: TableState::default(), rev: None, color: 0, drop_at: None, drop_len: 1, drop_shift: 0, para_at: 0 }
    }
}

struct Parser<'a> {
    b: &'a [u8],
    pos: usize,
    stack: Vec<GState>,
    st: GState,
    targets: Vec<Target>,
    fonts: HashMap<i32, (String, Option<u32>)>,
    ansicpg: u32,
    deff: i32,
    base_font: FontSpec,
    init: InitialFormat,
    skip_chars: u32,
    font_def: Option<i32>,
    /// fmodern, fprq: a typewriter font; fswiss, froman: sans serif or not
    font_kind: (Option<bool>, Option<bool>),
    font_charset: i32,
    font_name: String,
    hf: Vec<El>,
    pending_high: Option<u16>,
    last_sect_hpg: Option<usize>,
    star: bool,
    cellx: Vec<i32>,
    /// merge flags (`MRG_*`) of the cells in `cellx`, and of the next one
    cellmrg: Vec<u8>,
    mrg: u8,
    trleft: i32,
    /// the colour table (for the fill of table cells)
    colors: Vec<Option<(u8, u8, u8)>>,
    /// the cells defined so far in the current row definition, and what
    /// is known about the next one (lines, `\clshdng`, `\clcbpat`)
    cellin: Vec<crate::fmt_build::CellIn>,
    cell_cur: crate::fmt_build::CellIn,
    cell_shdng: i32,
    cell_cbpat: i32,
    /// the side of the cell the next `\brdr…` words describe
    brdr_side: Option<usize>,
    /// row definition: `\trhdr`, `\trqc` / `\trqr`, 100 % wide,
    /// `\trgaph`, `\trpaddl` … `\trpaddb`
    tr_hdr: bool,
    /// `\trrh`: negative = exactly so high
    tr_rh: i32,
    tr_just: Option<TblPos>,
    tr_full: (i32, i32),
    tr_gaph: Option<i32>,
    tr_padd: [Option<i32>; 4],
    rev_authors: Vec<String>,
    rev_name: String,
    /// written by this program: colour 1 is the red of redlined text
    own: bool,
    /// the code for the DATE or PAGE field whose instruction was read last,
    /// and how deep in groups the field stands
    field_code: Option<Code>,
    field_at: usize,
    /// `\facingp`: odd and even pages have headers of their own
    facing: bool,
    /// `\deflang`: a German one
    german: bool,
    brdr_of: BrdrOf,
    /// `[Para Border]` in effect in the main text
    border: Option<Border>,
    /// page border: lines top, left, bottom, right and `\pgbrdropt`
    pgb: [Option<LineStyle>; 4],
    pgbx: [BrdrX; 4],
    pgb_opt: i32,
    /// footnote / endnote numbering: method, restart on each page, first
    /// number; footnotes below the text (`\ftntj`)
    note_method: [u8; 2],
    note_per_page: bool,
    note_start: [u32; 2],
    note_below: bool,
    /// a `\sect` was read: what follows is not the first section
    sect_seen: bool,
}

const SKIP_DESTS: &[&str] = &[
    "colortbl", "stylesheet", "info", "pict", "object", "themedata", "colorschememapping", "latentstyles", "datastore", "listtable",
    "listoverridetable", "rsidtbl", "generator", "xmlnstbl", "mmathPr", "fldinst", "nonshppict", "shp", "shpinst", "pgdsctbl",
    "filetbl", "userprops", "docvar", "wgrffmtfilter", "ftnsep", "ftnsepc", "ftncn", "aftnsep", "aftnsepc", "aftncn", "panose", "falt",
    "bkmkstart", "bkmkend", "template", "comment", "title", "subject", "author", "operator", "keywords", "doccomm", "company", "txe", "xe",
    "tc", "atnid", "atnauthor", "annotation", "protusertbl", "headerf", "footerf", "fchars", "lchars", "pn",
    "listpicture", "blipuid", "macpict", "wmetafile", "dibitmap", "wbitmap", "do", "pnseclvl", "hl", "oldcprops", "oldpprops",
    "oldsprops", "oldtprops", "factoidname", "fontemb", "fontfile", "objdata", "objclass", "objname", "private", "rxe", "tcn",
    "xform", "atrfstart", "atrfend", "atndate", "atnicn", "atnparent", "atnref", "atntime", "category", "manager", "hlinkbase",
    "buptim", "creatim", "printim", "revtim", "ud", "upr", "background", "sp", "sn", "sv", "nesttableprops", "listtext_skip",
];

impl<'a> Parser<'a> {
    fn cur_cp(&self) -> u32 {
        self.st.f.and_then(|f| self.fonts.get(&f)).and_then(|x| x.1).unwrap_or(self.ansicpg)
    }

    fn cur_font_name(&self) -> String {
        self.st.f.or(Some(self.deff)).and_then(|f| self.fonts.get(&f)).map(|x| x.0.clone()).unwrap_or_default()
    }

    fn target(&mut self) -> &mut Target {
        // targets is never empty (Main is pushed first and never popped)
        let n = self.targets.len();
        &mut self.targets[n - 1]
    }

    fn want_font(&self) -> FontSpec {
        let name = self
            .st
            .f
            .or(Some(self.deff))
            .and_then(|f| self.fonts.get(&f))
            .map(|x| x.0.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| self.base_font.name.clone());
        FontSpec { name, size_cpt: self.st.fs.clamp(2, 3200) * 50 }
    }

    fn want_attrs(&self) -> AttrSet {
        let s = &self.st;
        let mut w = AttrSet::default();
        w.set(Attr::Bold, s.b);
        w.set(Attr::Italic, s.i);
        w.set(Attr::Underline, s.ul == 1);
        w.set(Attr::DblUnderline, s.ul == 2);
        w.set(Attr::Strikeout, s.strike);
        w.set(Attr::SmallCaps, s.scaps);
        w.set(Attr::Superscript, s.sup);
        w.set(Attr::Subscript, s.sub);
        w.set(Attr::Outline, s.outl);
        w.set(Attr::Shadow, s.shad);
        // \v: kept as hidden text (the document then starts with it not shown)
        w.set(Attr::Hidden, s.hidden);
        w
    }

    /// Prepare the target for content: pending table tab, paragraph
    /// justification, attribute and font codes.
    fn prepare(&mut self, sync: bool) {
        let want = self.want_attrs();
        let mut font = self.want_font();
        self.table_sync();
        let rev = self.want_rev();
        let t = self.target();
        sync_rev(t, rev);
        if t.pending_tab {
            t.pending_tab = false;
            t.els.push(El::Code(Code::Tab));
        }
        self.para_begin(true);
        if !sync {
            return;
        }
        let color = self.want_color();
        let drop = self.st.drop_cap();
        let t = self.target();
        // (the size of a drop cap comes from its [Drop Cap] code)
        if drop {
            font.size_cpt = t.font.size_cpt;
        }
        // print colour: a [Color] code wherever the colour of the text changes
        if color != t.color {
            let (r, g, b) = crate::pcolor::from_rgb(color);
            t.els.push(El::Code(Code::Fmt(Fmt::Color(r, g, b))));
            t.color = color;
        }
        sync_attrs(&mut t.els, &mut t.attrs, &mut t.font, want, font);
    }

    /// The colour `\cf` asks for (0 = black / automatic).
    fn want_color(&self) -> u32 {
        if self.st.in_field || (self.own && self.st.cf == 1) {
            return 0;
        }
        self.colors.get(self.st.cf.max(0) as usize).copied().flatten().map_or(0, |(r, g, b)| (r as u32) << 16 | (g as u32) << 8 | b as u32)
    }

    /// The paragraph border the paragraph properties describe.
    fn want_border(&self) -> Option<Border> {
        let s = &self.st;
        // (each side its own line and colour, a shadow, a fill in colour: linefill.rs)
        let fill = crate::linefill::rtf_parse_fill(s.pshading, None, None, self.colors.get(s.pcbpat.max(0) as usize).copied().flatten().filter(|_| s.pcbpat > 0));
        border_of(s.pb, s.pbx, &self.colors, fill)
    }

    /// The codes at the start of a paragraph: justification (`just`: not
    /// for a paragraph without text) and the drop cap.
    fn para_begin(&mut self, just: bool) {
        if self.target().para_started {
            return;
        }
        let main = self.targets.len() == 1;
        let (j, drop, intbl) = (self.st.just, self.st.drop_cap(), self.st.intbl);
        // first line indent (a hanging one is a list's), and the room after
        // the paragraph as paragraph spacing, of its line height
        let first = if main && !intbl && self.st.fi > 0 { self.st.fi * 1200 / 1440 } else { 0 };
        // (line spacing of the main text; heights in points are not read)
        let lines = if self.st.slmult && self.st.sl > 0 { ((self.st.sl * 100 + 120) / 240).clamp(10, 2000) as u32 } else { 100 };
        let space = if main && !intbl && self.st.sa > 0 { crate::layout::spacing_of_room(crate::layout::para_line(&self.want_font(), lines, None), self.st.sa) } else { 100 };
        let t = self.targets.last_mut().unwrap();
        t.para_started = true;
        // the text behind a drop cap: its codes stand before the cap
        let at = t.drop_at.take().filter(|at| *at <= t.els.len()).unwrap_or(t.els.len());
        t.para_at = at;
        // (also inside tables: the next cell's paragraph switches back)
        if just && !drop && j != t.just {
            t.els.insert(at, El::Code(Code::Just(j)));
            t.just = j;
        }
        if just && main && !drop && lines != t.lines {
            t.els.push(El::Code(Code::LineSpacing(lines)));
            t.lines = lines;
        }
        if just && main && !intbl {
            if first != t.par.0 {
                t.els.push(El::Code(Code::Fmt(Fmt::FirstIndent(first))));
                t.par.0 = first;
            }
            if space != t.par.1 {
                t.els.push(El::Code(Code::Fmt(Fmt::ParaSpacing(space))));
                t.par.1 = space;
            }
        }
        if drop && main && !intbl {
            t.drop_at = Some(t.els.len());
            t.els.push(El::Code(Code::Fmt(Fmt::DropCap { lines: self.st.dropli.clamp(2, 9) as u8, margin: self.st.dropt == 2 })));
        }
    }

    /// The end of a paragraph of the main text outside tables: what its
    /// properties say now is its border (`[Para Border]` at its start
    /// where the border changes).
    fn para_border(&mut self) {
        if self.targets.len() != 1 || self.st.intbl || self.targets[0].tbl.in_tbl {
            return;
        }
        let border = self.want_border();
        if border != self.border {
            self.border = border;
            let t = &mut self.targets[0];
            let mut at = t.para_at.min(t.els.len());
            if matches!(t.els.get(at), Some(El::Code(Code::Just(_)))) {
                at += 1;
            }
            t.els.insert(at, El::Code(Code::Fmt(Fmt::ParaBorder(border))));
        }
    }

    fn emit_char(&mut self, c: char) {
        if self.st.dest != Dest::Text {
            return;
        }
        if (c as u32) < 0x20 && c != '\t' || c == '\u{200b}' || c == '\u{feff}' {
            return;
        }
        self.prepare(true);
        let caps = self.st.caps;
        let t = self.target();
        match c {
            '\t' => t.els.push(El::Code(Code::Tab)),
            '\u{a0}' => t.els.push(El::Code(Code::HardSpace)),
            '\u{ad}' => t.els.push(El::Code(Code::SoftHyphen)),
            '\u{2011}' => t.els.push(El::Code(Code::HardHyphen)),
            c if caps => t.els.extend(c.to_uppercase().map(El::Ch)),
            c => t.els.push(El::Ch(c)),
        }
    }

    /// The text of the field instruction that starts here, without its
    /// formatting (the place in the file stays where it is).
    fn instruction(&self) -> String {
        let b = self.b;
        let (mut k, mut depth, mut s) = (self.pos, 0, String::new());
        while let Some(&c) = b.get(k).filter(|_| s.len() < 500 && k < self.pos + 8000) {
            k += 1;
            match c {
                b'{' => depth += 1,
                b'}' if depth == 0 => break,
                b'}' => depth -= 1,
                b'\r' | b'\n' => {}
                b'\\' => match b.get(k) {
                    Some(&x) if x.is_ascii_alphabetic() => {
                        let w = k;
                        while b.get(k).is_some_and(|x| x.is_ascii_alphabetic()) {
                            k += 1;
                        }
                        let word = &b[w..k];
                        let n = k;
                        while b.get(k).is_some_and(|x| x.is_ascii_digit() || *x == b'-') {
                            k += 1;
                        }
                        if word == b"u" {
                            let v = std::str::from_utf8(&b[n..k]).ok().and_then(|t| t.parse::<i32>().ok()).unwrap_or(0);
                            s.extend(char::from_u32(v as u16 as u32));
                            // (the character for older readers)
                            k += 1;
                        } else if b.get(k) == Some(&b' ') {
                            k += 1;
                        }
                    }
                    Some(b'\'') => k += 3,
                    Some(&x) => {
                        s.push(if x == b'~' { ' ' } else { x as char });
                        k += 1;
                    }
                    None => break,
                },
                c => s.push(c as char),
            }
        }
        s
    }

    fn emit_code(&mut self, code: Code, sync: bool) {
        if self.st.dest != Dest::Text {
            return;
        }
        self.prepare(sync);
        self.target().els.push(El::Code(code));
    }

    fn want_rev(&self) -> Option<(bool, String, String)> {
        let s = &self.st;
        let (del, auth, dttm) = if s.rev_del {
            (true, s.auth_del, s.dttm_del)
        } else if s.rev_ins {
            (false, s.auth, s.dttm)
        } else {
            return None;
        };
        let author = usize::try_from(auth).ok().and_then(|a| self.rev_authors.get(a)).cloned().unwrap_or_default();
        let d = dttm as u32;
        let date = if d == 0 {
            String::new()
        } else {
            format!("{:04}-{:02}-{:02}T{:02}:{:02}:00Z", 1900 + ((d >> 20) & 0x1FF), (d >> 16) & 0xF, (d >> 11) & 0x1F, (d >> 6) & 0x1F, d & 0x3F)
        };
        Some((del, author, date))
    }

    fn text_width(&self) -> i32 {
        self.init.page_width - self.init.left - self.init.right
    }

    fn table_sync(&mut self) {
        let intbl = self.st.intbl;
        let cols = widths_from_bounds(&self.cellx, self.trleft);
        let tw = self.text_width();
        let t = self.target();
        t.tbl.sync(&mut t.els, intbl, &cols, tw);
    }

    fn para_end(&mut self, code: Code) {
        if self.st.dest != Dest::Text {
            return;
        }
        self.table_sync();
        let rev = self.want_rev();
        // (`\dfrmtxtx` of a drop cap: Shift Text Right, twips to WPU)
        let shift = ((self.st.dropx.clamp(0, 1_000_000) as i64 * 1200 + 720) / 1440).min(crate::fmt::DropOpt::MAX_SHIFT as i64) as i32;
        let t = self.target();
        if t.pending_tab {
            t.pending_tab = false;
            t.els.push(El::Code(Code::Tab));
        }
        // the end of a drop cap paragraph: the text goes on in the same line
        if t.drop_at.is_some() && code == Code::HRt && t.para_started {
            // (several characters in it: a [Drop Cap Def] in front)
            if let Some(at) = t.drop_at.filter(|at| *at < t.els.len()) {
                let n = t.els[at + 1..].iter().filter(|e| matches!(e, El::Ch(_))).count().clamp(1, crate::fmt::DropOpt::MAX_CHARS as usize) as u8;
                if (n, shift) != (t.drop_len, t.drop_shift) {
                    (t.drop_len, t.drop_shift) = (n, shift);
                    t.els.insert(at, El::Code(Code::Fmt(Fmt::DropCapOpt(Box::new(crate::fmt::DropOpt { chars: n, shift, ..Default::default() })))));
                    t.drop_at = Some(at + 1);
                }
            }
            t.para_started = false;
            return;
        }
        self.para_begin(false);
        self.para_border();
        let t = self.target();
        t.drop_at = None;
        sync_rev(t, rev);
        t.els.push(El::Code(code));
        t.para_started = false;
    }

    fn text_byte(&mut self, byte: u8) {
        if self.skip_chars > 0 {
            self.skip_chars -= 1;
            return;
        }
        match self.st.dest {
            Dest::Skip => {}
            Dest::RevTbl => {
                if byte == b';' {
                    let n = std::mem::take(&mut self.rev_name);
                    self.rev_authors.push(n.trim().to_string());
                } else {
                    self.rev_name.push(decode_byte(byte, self.ansicpg));
                }
            }
            Dest::FontTbl => {
                if byte == b';' {
                    self.finish_font();
                } else {
                    let c = decode_byte(byte, self.ansicpg);
                    self.font_name.push(c);
                }
            }
            Dest::Text => {
                if byte == b'\r' || byte == b'\n' || byte == 0 {
                    return;
                }
                let c = decode_byte(byte, self.cur_cp());
                let c = if byte >= 0x20 { symbol_char(&self.cur_font_name(), byte as u32).unwrap_or(c) } else { c };
                self.pending_high = None;
                self.emit_char(c);
            }
        }
    }

    fn finish_font(&mut self) {
        if let Some(f) = self.font_def.take() {
            let name = self.font_name.trim().to_string();
            // (what the file says of the font chooses the substitute for
            // one that is not installed)
            let (fixed, sans) = std::mem::take(&mut self.font_kind);
            if let (Some(fixed), false) = (fixed, name.is_empty()) {
                crate::fonts::note_pitch(&name, fixed);
            }
            if let (Some(sans), false) = (sans, name.is_empty()) {
                crate::fonts::note_sans(&name, sans);
            }
            self.fonts.insert(f, (name, charset_cp(self.font_charset)));
        }
        self.font_kind = (None, None);
        self.font_name.clear();
        self.font_charset = 0;
    }

    fn open_group(&mut self) {
        self.skip_chars = 0;
        if self.stack.len() > 4000 {
            // absurd nesting: treat the rest as skipped
            self.st.dest = Dest::Skip;
        }
        self.stack.push(self.st.clone());
        self.star = false;
    }

    fn close_group(&mut self) {
        self.skip_chars = 0;
        self.star = false;
        if self.st.dest == Dest::FontTbl {
            if self.font_def.is_some() {
                self.finish_font();
            }
        }
        let was_fonttbl = self.st.dest == Dest::FontTbl;
        if let Some(s) = self.stack.pop() {
            self.st = s;
        }
        // (a field without a result)
        if self.stack.len() < self.field_at {
            if let Some(c) = self.field_code.take() {
                self.emit_code(c, true);
            }
        }
        if was_fonttbl && self.st.dest != Dest::FontTbl {
            // font table complete: establish the base font
            if let Some((n, _)) = self.fonts.get(&self.deff) {
                if !n.is_empty() {
                    self.base_font.name = n.clone();
                    if let Some(t) = self.targets.first_mut() {
                        if t.els.is_empty() {
                            t.font = self.base_font.clone();
                        }
                    }
                }
            }
        }
        // finished a note / header / footer?
        while self.targets.len() > 1 && self.stack.len() < self.targets[self.targets.len() - 1].depth {
            let mut t = self.targets.pop().unwrap();
            sync_rev(&mut t, None);
            let tw = self.text_width();
            t.tbl.close(&mut t.els, tw);
            let els = finish_els(t.els, t.attrs);
            match t.kind {
                TKind::Note(kind) => {
                    let mut els = els;
                    // drop the space after the reference mark
                    if let Some(p) = els.iter().position(|e| e.is_char()) {
                        if els[p] == El::Ch(' ') {
                            els.remove(p);
                        }
                    }
                    while matches!(els.last(), Some(El::Code(Code::HRt))) {
                        els.pop();
                    }
                    self.emit_code(Code::Note { kind, els }, false);
                }
                TKind::HeadFoot(which, occ) => {
                    let mut els = els;
                    while matches!(els.last(), Some(El::Code(Code::HRt))) {
                        els.pop();
                    }
                    if !els.is_empty() && !self.hf.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: w, .. }) if *w == which)) {
                        self.hf.push(El::Code(Code::HeadFoot { which, occ, els }));
                    }
                }
                TKind::Main => {}
            }
        }
    }

    fn push_target(&mut self, kind: TKind) {
        let depth = self.stack.len();
        let font = self.base_font.clone();
        self.targets.push(Target::new(kind, depth, font));
    }

    fn control(&mut self, word: &str, param: Option<i32>) {
        let star = std::mem::take(&mut self.star);
        if self.skip_chars > 0 {
            self.skip_chars -= 1;
            return;
        }
        // (measures no page can have say nothing)
        let p = match word {
            "fi" | "sa" | "sl" | "trrh" | "trgaph" | "trpaddl" | "trpaddr" | "trpaddt" | "trpaddb" | "trleft" | "cellx" => param.filter(|v| v.unsigned_abs() <= 60 * 1440),
            _ => param,
        };
        let on = p.map(|v| v != 0).unwrap_or(true);
        if word == "bin" {
            let n = p.unwrap_or(0).max(0) as usize;
            self.pos = self.pos.saturating_add(n).min(self.b.len());
            return;
        }
        if self.st.dest == Dest::Skip {
            return;
        }
        if self.st.dest == Dest::RevTbl {
            if star {
                self.st.dest = Dest::Skip;
            }
            return;
        }
        if self.st.dest == Dest::FontTbl {
            match word {
                "f" => {
                    if self.font_def.is_some() {
                        self.finish_font();
                    }
                    self.font_def = p;
                    self.font_name.clear();
                }
                "fcharset" => self.font_charset = p.unwrap_or(0),
                "fmodern" => self.font_kind.0 = self.font_kind.0.or(Some(true)),
                "froman" => self.font_kind.1 = Some(false),
                "fswiss" => self.font_kind.1 = Some(true),
                "fprq" if p == Some(1) => self.font_kind.0 = Some(true),
                "fprq" if p == Some(2) => self.font_kind.0 = Some(false),
                "u" => {
                    if let Some(c) = char::from_u32(p.unwrap_or(0) as u16 as u32) {
                        self.font_name.push(c);
                    }
                    self.skip_chars = self.st.uc;
                }
                _ if star || SKIP_DESTS.contains(&word) => self.st.dest = Dest::Skip,
                _ => {}
            }
            return;
        }
        match word {
            // ---- document
            "ansicpg" => self.ansicpg = p.unwrap_or(1252).max(0) as u32,
            "ansi" => self.ansicpg = 1252,
            "pc" => self.ansicpg = 437,
            "pca" => self.ansicpg = 850,
            "mac" => self.ansicpg = 1252,
            "deflang" => self.german = p.is_some_and(|l| l & 0x3FF == 7),
            "deff" => self.deff = p.unwrap_or(0),
            "uc" => self.st.uc = p.unwrap_or(1).clamp(0, 10) as u32,
            "revtbl" => {
                self.st.dest = Dest::RevTbl;
                self.rev_authors.clear();
                self.rev_name.clear();
            }
            "revised" => self.st.rev_ins = on,
            "deleted" => self.st.rev_del = on,
            "revauth" => self.st.auth = p.unwrap_or(0),
            "revauthdel" => self.st.auth_del = p.unwrap_or(0),
            "revdttm" => self.st.dttm = p.unwrap_or(0),
            "revdttmdel" => self.st.dttm_del = p.unwrap_or(0),
            "fonttbl" => {
                self.st.dest = Dest::FontTbl;
                self.font_def = None;
                self.font_name.clear();
            }
            "paperw" => set_pos(&mut self.init.page_width, p),
            "paperh" => set_pos(&mut self.init.page_height, p),
            "margl" => set_pos(&mut self.init.left, p),
            "margr" => set_pos(&mut self.init.right, p),
            "margt" => set_pos(&mut self.init.top, p),
            "margb" => set_pos(&mut self.init.bottom, p),
            // the margins of the first section are those of the text
            // (LibreOffice: the page margins less header, footer, border)
            "marglsxn" | "margrsxn" | "margtsxn" | "margbsxn" if self.targets.len() == 1 && self.last_sect_hpg.is_none() && !self.sect_seen => {
                let i = &mut self.init;
                let k = b"lrtb".iter().position(|c| *c == word.as_bytes()[4]).unwrap_or(0);
                set_pos([&mut i.left, &mut i.right, &mut i.top, &mut i.bottom].into_iter().nth(k).unwrap(), p)
            }
            // ---- destinations
            "footnote" => {
                self.push_target(TKind::Note(NoteKind::Foot));
                self.st.plain();
                self.st.pard();
                self.st.in_field = false;
            }
            "ftnalt" => {
                if let Some(t) = self.targets.last_mut() {
                    if t.kind == TKind::Note(NoteKind::Foot) {
                        t.kind = TKind::Note(NoteKind::End);
                    }
                }
            }
            "facingp" => self.facing = on,
            // (of the even pages: only where the two sides differ)
            "header" | "headerr" | "footer" | "footerr" | "headerl" | "footerl" => {
                let even = word.ends_with('l');
                let which = if word.starts_with("header") { 0 } else { 2 } + even as u8;
                if self.targets.len() > 1 || even && !self.facing || self.hf.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: w, .. }) if *w == which)) {
                    self.st.dest = Dest::Skip;
                } else {
                    self.push_target(TKind::HeadFoot(which, if self.facing && word != "header" && word != "footer" { Occurrence::Odd } else { Occurrence::Every }));
                    self.st.pard();
                }
            }
            // (a DATE or PAGE field: a code, its result is not read as text)
            "fldinst" => {
                let ins = self.instruction();
                let page = ins.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case("PAGE"));
                self.field_code = if page { Some(Code::Fmt(Fmt::InsertPgNum("\u{2}".into()))) } else { crate::datefmt51::from_word_in(&ins, self.german).map(Code::DateCode) };
                self.field_at = self.stack.len().saturating_sub(1);
                self.st.dest = Dest::Skip;
            }
            "fldrslt" if self.field_code.is_some() => {
                if let Some(c) = self.field_code.take() {
                    self.emit_code(c, true);
                }
                self.st.dest = Dest::Skip;
            }
            "fldrslt" => self.st.in_field = true,
            "field" | "listtext" | "pntext" | "shptxt" => {}
            _ if star => self.st.dest = Dest::Skip,
            w if SKIP_DESTS.contains(&w) => self.st.dest = Dest::Skip,
            // ---- character formatting
            "plain" => self.st.plain(),
            "b" => self.st.b = on,
            "i" => self.st.i = on,
            "ul" | "ulw" | "uld" | "uldash" | "uldashd" | "uldashdd" | "ulth" | "ulwave" | "ulhwave" | "ulldash" | "ulthd" | "ulthdash"
            | "ulthdashd" | "ulthdashdd" | "ulthldash" | "ululdbwave" => self.st.ul = if on { 1 } else { 0 },
            "uldb" => self.st.ul = if on { 2 } else { 0 },
            "ulnone" => self.st.ul = 0,
            "strike" | "striked" => self.st.strike = on,
            "scaps" => self.st.scaps = on,
            "caps" => self.st.caps = on,
            "outl" => self.st.outl = on,
            "shad" => self.st.shad = on,
            "v" => self.st.hidden = on,
            "super" => {
                self.st.sup = on;
                if on {
                    self.st.sub = false
                }
            }
            "sub" => {
                self.st.sub = on;
                if on {
                    self.st.sup = false
                }
            }
            "nosupersub" => {
                self.st.sup = false;
                self.st.sub = false;
            }
            "f" => self.st.f = p,
            "fs" => self.st.fs = p.unwrap_or(24).clamp(2, 3200) as u32,
            "cf" => self.st.cf = p.unwrap_or(0),
            // ---- footnote and endnote numbering of the document
            "ftnnar" | "ftnnrlc" | "ftnnruc" => self.note_method[0] = 0,
            "ftnnalc" | "ftnnauc" => self.note_method[0] = 1,
            "ftnnchi" => self.note_method[0] = 2,
            "aftnnar" | "aftnnrlc" | "aftnnruc" => self.note_method[1] = 0,
            "aftnnalc" | "aftnnauc" => self.note_method[1] = 1,
            "aftnnchi" => self.note_method[1] = 2,
            "ftnrstpg" => self.note_per_page = true,
            "ftnrstcont" | "ftnrestart" => self.note_per_page = false,
            "ftnstart" => self.note_start[0] = p.unwrap_or(1).clamp(1, 9999) as u32,
            "aftnstart" => self.note_start[1] = p.unwrap_or(1).clamp(1, 9999) as u32,
            "ftntj" => self.note_below = true,
            "ftnbj" => self.note_below = false,
            // ---- paragraph formatting
            "pard" => self.st.pard(),
            "shading" => self.st.pshading = p.unwrap_or(0),
            "cbpat" => self.st.pcbpat = p.unwrap_or(0),
            "dropcapli" => self.st.dropli = p.unwrap_or(0),
            "dropcapt" => self.st.dropt = p.unwrap_or(0),
            "dfrmtxtx" => self.st.dropx = p.unwrap_or(0),
            "ql" => self.st.just = Justify::Left,
            "qc" => self.st.just = Justify::Center,
            "qr" => self.st.just = Justify::Right,
            "qj" => self.st.just = Justify::Full,
            "qd" => self.st.just = Justify::FullAll,
            "fi" => self.st.fi = p.unwrap_or(0),
            "sa" => self.st.sa = p.unwrap_or(0),
            "sl" => self.st.sl = p.unwrap_or(0),
            "slmult" => self.st.slmult = p == Some(1),
            "intbl" => self.st.intbl = true,
            // ---- special characters
            "par" => self.para_end(Code::HRt),
            "line" => self.para_end(Code::HRt),
            "page" => self.para_end(Code::HPg),
            "sect" => {
                self.sect_seen = true;
                self.para_end(Code::HPg);
                if self.targets.len() == 1 {
                    self.last_sect_hpg = Some(self.targets[0].els.len().saturating_sub(1));
                }
            }
            "sbknone" => {
                if let Some(ix) = self.last_sect_hpg.take() {
                    if self.targets.len() == 1 && ix + 1 == self.targets[0].els.len() && self.targets[0].els[ix] == El::Code(Code::HPg) {
                        self.targets[0].els[ix] = El::Code(Code::HRt);
                    }
                }
            }
            "tab" => self.emit_code(Code::Tab, true),
            "trowd" => {
                self.cellx.clear();
                self.cellmrg.clear();
                self.mrg = 0;
                self.trleft = 0;
                self.cellin.clear();
                self.cell_cur = Default::default();
                (self.cell_shdng, self.cell_cbpat, self.brdr_side) = (0, 0, None);
                (self.tr_hdr, self.tr_just, self.tr_full, self.tr_gaph, self.tr_padd) = (false, None, (0, 0), None, [None; 4]);
                self.tr_rh = 0;
            }
            // ---- table lines, shading and options
            "trhdr" => self.tr_hdr = on,
            "trrh" => self.tr_rh = p.unwrap_or(0),
            "trql" => self.tr_just = None,
            "trqc" => self.tr_just = Some(TblPos::Center),
            "trqr" => self.tr_just = Some(TblPos::Right),
            "trftsWidth" => self.tr_full.0 = p.unwrap_or(0),
            "trwWidth" => self.tr_full.1 = p.unwrap_or(0),
            "trgaph" => self.tr_gaph = p,
            "trpaddl" => self.tr_padd[0] = p,
            "trpaddr" => self.tr_padd[1] = p,
            "trpaddt" => self.tr_padd[2] = p,
            "trpaddb" => self.tr_padd[3] = p,
            "clbrdrl" | "clbrdrr" | "clbrdrt" | "clbrdrb" => {
                let k = ["clbrdrl", "clbrdrr", "clbrdrt", "clbrdrb"].iter().position(|w| *w == word).unwrap_or(0);
                self.brdr_side = Some(k);
                self.brdr_of = BrdrOf::Other;
                self.cell_cur.lines[k] = Some(LineStyle::None);
            }
            // the sides of a paragraph (`\box`: all four) and of the page
            "brdrt" | "brdrl" | "brdrb" | "brdrr" | "box" => {
                let k = ["brdrt", "brdrl", "brdrb", "brdrr", "box"].iter().position(|w| *w == word).unwrap_or(0);
                (self.brdr_side, self.brdr_of) = (None, BrdrOf::Para(k));
                for i in 0..4 {
                    if k == i || k == 4 {
                        self.st.pb[i] = Some(LineStyle::None);
                        self.st.pbx[i] = BrdrX::default();
                    }
                }
            }
            "pgbrdrt" | "pgbrdrl" | "pgbrdrb" | "pgbrdrr" => {
                let k = ["pgbrdrt", "pgbrdrl", "pgbrdrb", "pgbrdrr"].iter().position(|w| *w == word).unwrap_or(0);
                (self.brdr_side, self.brdr_of) = (None, BrdrOf::Page(k));
                self.pgb[k] = Some(LineStyle::None);
                self.pgbx[k] = BrdrX::default();
            }
            "pgbrdropt" => self.pgb_opt = p.unwrap_or(0),
            // borders of something else (row, characters …)
            "brdrbtw" | "brdrbar" | "chbrdr" | "trbrdrt" | "trbrdrb" | "trbrdrl" | "trbrdrr" | "trbrdrh" | "trbrdrv" | "cldglu" | "cldgll" | "pgbrdrhead"
            | "pgbrdrfoot" => (self.brdr_side, self.brdr_of) = (None, BrdrOf::Other),
            "brdrs" | "brdrth" | "brdrdb" | "brdrdot" | "brdrdash" | "brdrdashsm" | "brdrdashd" | "brdrdashdd" | "brdrhair" | "brdrnone" | "brdrnil"
            | "brdrtbl" | "brdrtriple" | "brdrtnthsg" | "brdrthtnsg" | "brdrtnthtnsg" | "brdrw" | "brdrcf" | "brdrsh" => {
                // colour, shadow and the two uneven doubles of a paragraph or page side
                match (self.brdr_side, self.brdr_of) {
                    (None, BrdrOf::Para(k)) => (0..4).filter(|i| k == *i || k == 4).for_each(|i| self.st.pbx[i].word(word, p)),
                    (None, BrdrOf::Page(k)) => self.pgbx[k].word(word, p),
                    _ => {}
                }
                if matches!(word, "brdrcf" | "brdrsh") {
                    // (nothing of the line itself)
                } else if let Some(k) = self.brdr_side {
                    let cur = self.cell_cur.lines[k].unwrap_or(LineStyle::None);
                    self.cell_cur.lines[k] = Some(brdr_word(cur, word, p));
                } else {
                    match self.brdr_of {
                        BrdrOf::Para(k) => {
                            for i in 0..4 {
                                if k == i || k == 4 {
                                    self.st.pb[i] = Some(brdr_word(self.st.pb[i].unwrap_or(LineStyle::None), word, p));
                                }
                            }
                        }
                        BrdrOf::Page(k) => self.pgb[k] = Some(brdr_word(self.pgb[k].unwrap_or(LineStyle::None), word, p)),
                        BrdrOf::Other => {}
                    }
                }
            }
            "clshdng" => self.cell_shdng = p.unwrap_or(0),
            "clcbpat" => self.cell_cbpat = p.unwrap_or(0),
            "clmgf" => self.mrg |= MRG_HF,
            "clmrg" => self.mrg |= MRG_H,
            "clvmgf" => self.mrg |= MRG_VF,
            "clvmrg" => self.mrg |= MRG_V,
            "trleft" => self.trleft = p.unwrap_or(0),
            "cellx" => {
                if self.cellx.len() < 64 {
                    self.cellx.push(p.unwrap_or(0));
                    self.cellmrg.push(self.mrg);
                    // fill: a pattern of black on white in 1/100 %, or a
                    // background colour of the colour table
                    let mut cell = std::mem::take(&mut self.cell_cur);
                    cell.fill = if self.cell_shdng > 0 {
                        Some((self.cell_shdng / 100).clamp(1, 100) as u8)
                    } else {
                        self.colors.get(self.cell_cbpat.max(0) as usize).copied().flatten().and_then(|(r, g, b)| crate::fmt_build::gray_of_rgb(r, g, b))
                    };
                    self.cellin.push(cell);
                }
                self.cell_cur = Default::default();
                (self.cell_shdng, self.cell_cbpat, self.brdr_side) = (0, 0, None);
                self.mrg = 0;
            }
            "cell" => {
                if self.st.dest == Dest::Text {
                    if !self.st.intbl {
                        // a cell without \intbl: still a table
                        self.st.intbl = true;
                    }
                    self.prepare(false);
                    let t = self.target();
                    t.tbl.cell_end();
                    t.para_started = false;
                }
            }
            "row" => {
                if self.st.dest == Dest::Text {
                    let cols = widths_from_bounds(&self.cellx, self.trleft);
                    let mrg = self.cellmrg.clone();
                    let cells = self.cellin.clone();
                    let twip = |v: i32| (v as i64 * 1200 / 1440) as i32;
                    // position: centred / right, as wide as the text, or
                    // moved in from the left margin (a small \trleft only
                    // lines the cell text up with the margin)
                    let pos = if self.tr_just.is_some() {
                        self.tr_just
                    } else if self.tr_full == (2, 5000) {
                        Some(TblPos::Full)
                    } else if self.trleft.abs() > 180 {
                        Some(TblPos::Set((self.init.left + twip(self.trleft)).max(0)))
                    } else {
                        None
                    };
                    let mut pad = self.tr_padd.map(|v| v.map(twip));
                    if pad.iter().all(|v| v.is_none()) {
                        if let Some(g) = self.tr_gaph {
                            (pad[0], pad[1]) = (Some(twip(g)), Some(twip(g)));
                        }
                    }
                    let hdr = self.tr_hdr;
                    let rh = self.tr_rh;
                    let t = self.target();
                    t.tbl.row_fmt(&cells, hdr, pos, pad);
                    if rh < 0 {
                        t.tbl.row_height(twip(-rh));
                    }
                    t.tbl.row_merge(&mrg);
                    t.tbl.row_end(&mut t.els, &cols);
                    t.para_started = false;
                }
            }
            "nestcell" => self.emit_code(Code::Tab, false),
            "nestrow" => self.para_end(Code::HRt),
            "emdash" => self.emit_char('—'),
            "endash" => self.emit_char('–'),
            "bullet" => self.emit_char('•'),
            "lquote" => self.emit_char('‘'),
            "rquote" => self.emit_char('’'),
            "ldblquote" => self.emit_char('“'),
            "rdblquote" => self.emit_char('”'),
            "emspace" | "enspace" | "qmspace" => self.emit_char(' '),
            "u" => {
                let v = p.unwrap_or(0);
                let v = if v < 0 { (v + 65536) as u32 } else { v as u32 };
                let u = v as u16;
                if (0xD800..0xDC00).contains(&u) {
                    self.pending_high = Some(u);
                } else if (0xDC00..0xE000).contains(&u) {
                    if let Some(h) = self.pending_high.take() {
                        let c = 0x10000 + (((h as u32) - 0xD800) << 10) + (u as u32 - 0xDC00);
                        if let Some(c) = char::from_u32(c) {
                            self.emit_char(c);
                        }
                    }
                } else {
                    self.pending_high = None;
                    let c = symbol_char(&self.cur_font_name(), v).map(|c| c as u32).unwrap_or(v);
                    if let Some(c) = char::from_u32(c) {
                        self.emit_char(c);
                    }
                }
                self.skip_chars = self.st.uc;
            }
            _ => {}
        }
    }

    fn symbol(&mut self, c: u8) {
        match c {
            b'*' => {
                self.star = true;
                return;
            }
            b'\'' => {
                let h = |x: u8| (x as char).to_digit(16);
                let a = self.b.get(self.pos).copied().and_then(h);
                let b = self.b.get(self.pos + 1).copied().and_then(h);
                if let (Some(a), Some(b)) = (a, b) {
                    self.pos += 2;
                    self.text_byte((a * 16 + b) as u8);
                }
                return;
            }
            _ => {}
        }
        if self.skip_chars > 0 {
            self.skip_chars -= 1;
            return;
        }
        match c {
            b'\\' | b'{' | b'}' => self.text_byte(c),
            b'~' => self.emit_code(Code::HardSpace, true),
            b'-' => self.emit_code(Code::SoftHyphen, true),
            b'_' => self.emit_code(Code::HardHyphen, true),
            b'\r' | b'\n' => self.para_end(Code::HRt),
            b'\t' => self.emit_code(Code::Tab, true),
            _ => {}
        }
    }

    fn run(&mut self) {
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            self.pos += 1;
            match c {
                b'{' => self.open_group(),
                b'}' => self.close_group(),
                b'\\' => {
                    let Some(&n) = self.b.get(self.pos) else { break };
                    if n.is_ascii_alphabetic() {
                        let s = self.pos;
                        while self.pos < self.b.len() && self.b[self.pos].is_ascii_alphabetic() && self.pos - s < 32 {
                            self.pos += 1;
                        }
                        let word = String::from_utf8_lossy(&self.b[s..self.pos]).into_owned();
                        let mut param: Option<i32> = None;
                        let neg = self.b.get(self.pos) == Some(&b'-') && self.b.get(self.pos + 1).is_some_and(|d| d.is_ascii_digit());
                        if neg {
                            self.pos += 1;
                        }
                        let ds = self.pos;
                        while self.pos < self.b.len() && self.b[self.pos].is_ascii_digit() && self.pos - ds < 10 {
                            self.pos += 1;
                        }
                        if self.pos > ds {
                            let v: i64 = std::str::from_utf8(&self.b[ds..self.pos]).ok().and_then(|x| x.parse().ok()).unwrap_or(0);
                            let v = if neg { -v } else { v };
                            param = Some(v.clamp(i32::MIN as i64, i32::MAX as i64) as i32);
                        }
                        if self.b.get(self.pos) == Some(&b' ') {
                            self.pos += 1;
                        }
                        self.control(&word, param);
                    } else {
                        self.pos += 1;
                        self.symbol(n);
                    }
                }
                _ => self.text_byte(c),
            }
        }
        // unbalanced file: close everything that is still open
        while !self.stack.is_empty() {
            self.close_group();
        }
    }
}

fn set_pos(v: &mut i32, p: Option<i32>) {
    if let Some(t) = p {
        if t > 0 && t < 1440 * 60 {
            *v = (t as i64 * 1200 / 1440) as i32;
        }
    } else {
    }
}

/// Bring attributes and font in `els` from `cur` to `want` (closing in
/// reverse order, font, opening), exactly like the .docx reader.
pub(crate) fn sync_attrs(els: &mut Vec<El>, cur: &mut AttrSet, cur_font: &mut FontSpec, want: AttrSet, font: FontSpec) {
    // Symbol-font characters are already mapped to Unicode: keep the
    // surrounding text font instead of switching to Symbol/Wingdings.
    let font = if is_symbol_font(&font.name) { FontSpec { name: cur_font.name.clone(), size_cpt: font.size_cpt } } else { font };
    for a in Attr::ALL.iter().rev() {
        if cur.has(*a) && !want.has(*a) {
            els.push(El::Code(Code::AttrOff(*a)));
            cur.set(*a, false);
        }
    }
    if font != *cur_font {
        els.push(El::Code(Code::Font(font.clone())));
        *cur_font = font;
    }
    for a in Attr::ALL {
        if !cur.has(a) && want.has(a) {
            els.push(El::Code(Code::AttrOn(a)));
            cur.set(a, true);
        }
    }
}

/// Close open attributes, collapse `[HPg][HRt]`, normalize.
pub(crate) fn finish_els(mut els: Vec<El>, attrs: AttrSet) -> Vec<El> {
    for a in Attr::ALL.iter().rev() {
        if attrs.has(*a) {
            els.push(El::Code(Code::AttrOff(*a)));
        }
    }
    let mut out: Vec<El> = Vec::with_capacity(els.len());
    for e in els {
        if e == El::Code(Code::HRt) && out.last() == Some(&El::Code(Code::HPg)) {
            continue;
        }
        out.push(e);
    }
    let mut d = Document { els: out, ..Default::default() };
    d.normalize_attrs();
    d.els
}

pub fn read(bytes: &[u8]) -> Result<Document, String> {
    if !bytes.starts_with(b"{\\rtf") {
        return Err("not an RTF file".into());
    }
    let mut init = InitialFormat::default();
    init.justify = Justify::Left;
    let base_font = FontSpec { name: "Times New Roman".into(), size_cpt: 1200 };
    let mut p = Parser {
        b: bytes,
        pos: 0,
        stack: vec![],
        st: GState::new(),
        targets: vec![Target::new(TKind::Main, 0, base_font.clone())],
        fonts: HashMap::new(),
        ansicpg: 1252,
        deff: 0,
        base_font,
        init,
        skip_chars: 0,
        font_def: None,
        font_kind: (None, None),
        font_charset: 0,
        font_name: String::new(),
        hf: vec![],
        pending_high: None,
        last_sect_hpg: None,
        star: false,
        cellx: vec![],
        cellmrg: vec![],
        mrg: 0,
        trleft: 0,
        colors: color_table(bytes),
        cellin: vec![],
        cell_cur: Default::default(),
        cell_shdng: 0,
        cell_cbpat: 0,
        brdr_side: None,
        tr_hdr: false,
        tr_rh: 0,
        tr_just: None,
        tr_full: (0, 0),
        tr_gaph: None,
        tr_padd: [None; 4],
        rev_authors: vec![],
        rev_name: String::new(),
        own: bytes.windows(OWN.len()).take(1 << 16).any(|w| w == OWN),
        brdr_of: BrdrOf::Other,
        border: None,
        pgb: [None; 4],
        pgbx: [BrdrX::default(); 4],
        pgb_opt: 0,
        note_method: [0; 2],
        note_per_page: false,
        note_start: [1; 2],
        note_below: false,
        sect_seen: false,
        field_code: None,
        field_at: 0,
        facing: false,
        german: false,
    };
    p.run();
    // (a last paragraph without \par)
    if p.targets[0].para_started {
        p.para_border();
    }
    let mut main = p.targets.swap_remove(0);
    sync_rev(&mut main, None);
    let tw = p.text_width();
    main.tbl.close(&mut main.els, tw);
    let mut els = finish_els(main.els, main.attrs);
    if matches!(els.last(), Some(El::Code(Code::HRt))) {
        els.pop();
    }
    let mut d = Document::new();
    d.init = p.init;
    d.init.font = p.base_font;
    d.init.justify = Justify::Left;
    if let Some(El::Code(Code::Just(j))) = els.first().cloned() {
        d.init.justify = j;
        els.remove(0);
    }
    // the page border: for all pages, for the first one only or (behind
    // the first hard page break) for all but the first
    if let Some(b) = border_of(p.pgb, p.pgbx, &p.colors, Default::default()) {
        let code = |b| El::Code(Code::Fmt(Fmt::PageBorder(b)));
        let hpg = els.iter().position(|e| matches!(e, El::Code(Code::HPg)));
        match (p.pgb_opt & 7, hpg) {
            (2, Some(k)) => els.insert(k + 1, code(Some(b))),
            (1, k) => {
                if let Some(k) = k {
                    els.insert(k + 1, code(None));
                }
                els.insert(0, code(Some(b)));
            }
            _ => els.insert(0, code(Some(b))),
        }
    }
    // footnote and endnote numbering that differs from ours, at the top
    for end in [false, true] {
        let k = end as usize;
        let mut o = NoteOpts { method: p.note_method[k], ..NoteOpts::new(end) };
        if !end {
            o.per_page = p.note_per_page;
            o.bottom = !p.note_below;
        }
        if o != NoteOpts::new(end) {
            d.els.push(El::Code(Code::Fmt(Fmt::NoteOpt(Box::new(o)))));
        }
        if p.note_start[k] > 1 {
            d.els.push(El::Code(Code::Fmt(Fmt::NoteNum { end, n: p.note_start[k] })));
        }
    }
    // a header for the even pages: the other is one for the odd pages, or
    // both are the same and one for every page
    for which in [0u8, 2] {
        let find = |hf: &[El], w: u8| hf.iter().position(|e| matches!(e, El::Code(Code::HeadFoot { which, .. }) if *which == w));
        let Some(l) = find(&p.hf, which + 1) else { continue };
        let r = find(&p.hf, which);
        let text = |k: usize| if let El::Code(Code::HeadFoot { els, .. }) = &p.hf[k] { els.clone() } else { vec![] };
        let same = r.is_some_and(|r| text(r) == text(l));
        for (k, side) in [(Some(l), Occurrence::Even), (r, if same { Occurrence::Every } else { Occurrence::Odd })] {
            if let Some(El::Code(Code::HeadFoot { occ, .. })) = k.map(|k| &mut p.hf[k]) {
                *occ = side;
            }
        }
        if same {
            p.hf.remove(l);
        }
    }
    d.els.extend(p.hf);
    d.els.extend(els);
    d.hide_foreign_hidden();
    Ok(d)
}

/// How this program signs its RTF files.
const OWN: &[u8] = b"{\\*\\generator Blue Screen Writer 51";

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn text(d: &Document) -> String {
        d.plain_text(0, d.len())
    }

    /// 3×3: A1 joined across B1; A2 joined down to A3; B2:C3 a 2×2 block.
    pub(crate) fn joined_doc() -> Document {
        let mut d = Document::new();
        let mut els = vec![El::Code(Code::TblDef { cols: vec![2000, 2000, 2000] })];
        for r in 0..3 {
            els.push(El::Code(Code::Row));
            for c in 0..3 {
                els.push(El::Code(Code::Cell));
                match (r, c) {
                    (0, 0) => els.push(El::Code(Code::Join { cols: 2, rows: 1 })),
                    (1, 0) => els.push(El::Code(Code::Join { cols: 1, rows: 2 })),
                    (1, 1) => els.push(El::Code(Code::Join { cols: 2, rows: 2 })),
                    _ => {}
                }
                if !matches!((r, c), (0, 1) | (2, 0) | (1, 2) | (2, 1) | (2, 2)) {
                    els.extend(format!("z{r}{c}").chars().map(El::Ch));
                }
            }
        }
        els.push(El::Code(Code::TblOff));
        d.els = els;
        d
    }

    /// `b` (read back) has the same joined cells and text as `a`.
    pub(crate) fn same_joins(a: &Document, b: &Document) {
        let def = |d: &Document| d.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap();
        let (ta, tb) = (crate::tables::parse(&a.els, def(a)).unwrap(), crate::tables::parse(&b.els, def(b)).unwrap());
        assert_eq!(tb.slots(&b.els), ta.slots(&a.els), "{:?}", b.els);
        assert!(ta.slots(&a.els).iter().flatten().any(|s| matches!(s, crate::tables::Slot::Anchor { .. })));
        assert_eq!(b.els.iter().filter(|e| matches!(e, El::Code(Code::Join { .. }))).count(), a.els.iter().filter(|e| matches!(e, El::Code(Code::Join { .. }))).count());
        assert_eq!(table_text(&b.els), table_text(&a.els));
        assert_eq!(b.plain_text(0, b.len()).trim_end(), a.plain_text(0, a.len()).trim_end());
    }

    #[test]
    fn table_lines_and_options_roundtrip() {
        use crate::fmt_build::testkit::*;
        for pos in POSITIONS {
            let d = lines_doc(some_opt(pos));
            let r = crate::export::to_rtf(&d);
            // rows are defined twice (before and after their cells)
            assert_eq!(r.matches("\\trhdr").count(), 2 * 2, "{r}");
            assert_eq!(r.matches("\\clcbpat2").count(), 2 * 2, "{r}");
            assert!(r.contains("{\\colortbl;\\red192\\green0\\blue0;\\red191\\green191\\blue191;}"), "{r}");
            assert!(r.contains("\\clbrdrt\\brdrs\\brdrw30\\clbrdrl\\brdrs\\brdrw10") && r.contains("\\clbrdrr\\brdrs\\brdrw60") && r.contains("\\clbrdrl\\brdrnone"), "{r}");
            assert!(r.contains("\\trgaph144\\trpaddl72\\trpaddr216\\trpaddt36\\trpaddb48\\trpaddfl3"), "{r}");
            assert_same_look(&d, &read(r.as_bytes()).unwrap());
        }
        let d = lines_doc(TblOpt::default());
        let d2 = read(crate::export::to_rtf(&d).as_bytes()).unwrap();
        assert_same_look(&d, &d2);
        assert!(!d2.els.iter().any(|e| matches!(e, El::Code(Code::TblOpt(_)))));
        // a plain table is written as before and comes back without codes
        let mut d = Document::new();
        d.els = crate::tables::new_table(2, 2, 4800);
        let r = crate::export::to_rtf(&d);
        assert!(r.contains("\\trowd\\trgaph108\\clbrdrt\\brdrs\\clbrdrl\\brdrs\\clbrdrb\\brdrs\\clbrdrr\\brdrs\\cellx2880"), "{r}");
        assert!(r.contains("{\\colortbl;\\red192\\green0\\blue0;}") && !r.contains("trhdr") && !r.contains("brdrw"), "{r}");
        crate::fmt_build::testkit::assert_no_table_codes(&read(r.as_bytes()).unwrap());
    }

    #[test]
    fn foreign_table_lines_and_shading() {
        // as Word writes it: a single grid, the first row a shaded header
        // row with a thick line below, the table centred
        let b = "\\clbrdrt\\brdrs\\brdrw10 \\clbrdrl\\brdrs\\brdrw10 \\clbrdrb\\brdrs\\brdrw10 \\clbrdrr\\brdrs\\brdrw10 ";
        let h = "\\clbrdrt\\brdrs\\brdrw10 \\clbrdrl\\brdrs\\brdrw10 \\clbrdrb\\brdrs\\brdrw45 \\clbrdrr\\brdrs\\brdrw10 \\clcbpat3";
        let grid = format!("{{\\rtf1{{\\colortbl;\\red255\\green0\\blue0;\\red255\\green255\\blue255;\\red128\\green128\\blue128;}}\\trowd\\trgaph108\\trleft-108{b}\\clcbpat2\\cellx1440{b}\\cellx2880\\pard\\intbl A\\cell B\\cell\\row\\pard E\\par}}");
        let d = read(grid.as_bytes()).unwrap();
        crate::fmt_build::testkit::assert_no_table_codes(&d);
        let w = format!("{{\\rtf1{{\\colortbl;\\red255\\green0\\blue0;\\red255\\green255\\blue255;\\red128\\green128\\blue128;}}\\trowd\\trhdr\\trqc\\trgaph108{h}\\cellx1440{h}\\cellx2880\\pard\\intbl A\\cell B\\cell\\row\\trowd\\trqc\\trgaph108{b}\\cellx1440{b}\\cellx2880\\pard\\intbl c\\cell d\\cell\\row\\pard E\\par}}");
        let d = read(w.as_bytes()).unwrap();
        let def = crate::fmt_build::testkit::def_of(&d);
        assert_eq!(crate::tables::opt_at(&d.els, def), TblOpt { header_rows: 1, pos: TblPos::Center, gray: 50, ..Default::default() });
        let look = crate::fmt_build::table_look(&d.els, &crate::tables::parse(&d.els, def).unwrap());
        use LineStyle::{ExtraThick, Single};
        assert_eq!(look.cells[0][0], crate::fmt_build::CellLook { lines: [Single, Single, Single, ExtraThick], shade: true });
        assert_eq!(look.cells[1][1], crate::fmt_build::CellLook { lines: [Single, Single, ExtraThick, Single], shade: false });
    }

    #[test]
    fn joined_cells_roundtrip() {
        let d = joined_doc();
        let r = crate::export::to_rtf(&d);
        assert_eq!(r.matches("\\clmgf").count(), 2 * 3, "{r}");
        assert_eq!(r.matches("\\clvmgf").count(), 2 * 3, "{r}");
        assert_eq!(r.matches("\\clvmrg").count(), 2 * 3, "{r}");
        let d2 = read(r.as_bytes()).unwrap();
        same_joins(&d, &d2);
        // as Word writes it, and a table without any merge flags
        let w = br"{\rtf1\trowd\clmgf\cellx1000\clmrg\cellx2000\clvmgf\cellx3000\pard\intbl a\cell\cell b\cell\row\trowd\cellx1000\cellx2000\clvmrg\cellx3000\pard\intbl c\cell d\cell\cell\row\pard x}";
        let d3 = read(w).unwrap();
        use crate::tables::Slot;
        let t = crate::tables::parse(&d3.els, 0).unwrap();
        assert_eq!(t.slots(&d3.els), vec![vec![Slot::Anchor { cols: 2, rows: 1 }, Slot::Covered { r: 0, c: 0 }, Slot::Anchor { cols: 1, rows: 2 }], vec![Slot::Normal, Slot::Normal, Slot::Covered { r: 0, c: 2 }]]);
        assert_eq!(table_text(&d3.els), "a||b/c|d|");
        let mut p = Document::new();
        p.els = crate::tables::new_table(2, 2, 4800);
        let plain = crate::export::to_rtf(&p);
        assert!(!plain.contains("\\clm") && !plain.contains("\\clvm"), "{plain}");
    }

    /// "a|b/c|d" for the first table in `els`.
    pub(crate) fn table_text(els: &[El]) -> String {
        let Some(s) = els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))) else { return String::new() };
        let mut out = String::new();
        let mut first_row = true;
        let mut first_cell = true;
        for e in &els[s + 1..] {
            match e {
                El::Code(Code::Row) => {
                    if !first_row {
                        out.push('/');
                    }
                    first_row = false;
                    first_cell = true;
                }
                El::Code(Code::Cell) => {
                    if !first_cell {
                        out.push('|');
                    }
                    first_cell = false;
                }
                El::Code(Code::TblOff) => break,
                El::Code(Code::HRt) => out.push('~'),
                El::Ch(c) => out.push(*c),
                _ => {}
            }
        }
        out
    }

    #[test]
    fn codepage_tables() {
        assert_eq!(CP1252_80.chars().count(), 32);
        assert_eq!(CP1251_80.chars().count(), 64);
        assert_eq!(CP1250_80.chars().count(), 128);
        assert_eq!(decode_byte(0xCF, 1251), 'П');
        assert_eq!(decode_byte(0xFF, 1251), 'я');
        assert_eq!(decode_byte(0xA8, 1251), 'Ё');
        assert_eq!(decode_byte(0xFC, 1252), 'ü');
        assert_eq!(decode_byte(0x80, 1252), '€');
        assert_eq!(decode_byte(0xB9, 1250), 'ą');
    }

    #[test]
    fn basic_formatting() {
        let r = br"{\rtf1\ansi\deff0{\fonttbl{\f0 Arial;}}\pard\qc {\b Fett}\par\pard Gr\'fc\'dfe {\i kursiv}\tab x\par}";
        let d = read(r).unwrap();
        assert_eq!(text(&d), "Fett\nGrüße kursiv\tx");
        assert_eq!(d.init.justify, Justify::Center);
        assert_eq!(d.init.font.name, "Arial");
        assert_eq!(d.els[0], El::Code(Code::AttrOn(Attr::Bold)));
        assert!(d.els.contains(&El::Code(Code::Just(Justify::Left))));
        assert!(d.els.contains(&El::Code(Code::AttrOn(Attr::Italic))));
    }

    #[test]
    fn cyrillic_codepages() {
        let r = br"{\rtf1\ansi\ansicpg1251 \'cf\'f0\'e8\'e2\'e5\'f2}";
        assert_eq!(text(&read(r).unwrap()), "Привет");
        let r = br"{\rtf1\ansi{\fonttbl{\f0 Times;}{\f1\fcharset204 Arial Cyr;}}A {\f1 \'cc\'e8\'f0} \u1044\'3f\uc0\u1045 }";
        assert_eq!(text(&read(r).unwrap()), "A Мир ДЕ");
    }

    #[test]
    fn footnote_header_table() {
        let r = br"{\rtf1{\header \pard\qc Kopf\par}Text{\super\chftn}{\footnote\pard\plain{\super\chftn} Note.}\par\trowd\cellx1440\cellx2880\pard\intbl A\cell B\cell\row\pard Ende\page Zwei}";
        let d = read(r).unwrap();
        assert!(matches!(&d.els[0], El::Code(Code::HeadFoot { which: 0, els, .. }) if els.iter().filter(|e| e.is_char()).count() == 4));
        let note = d.els.iter().find_map(|e| match e {
            El::Code(Code::Note { kind: NoteKind::Foot, els }) => Some(els.clone()),
            _ => None,
        });
        let note = note.expect("footnote");
        assert_eq!(Document { els: note, ..Default::default() }.plain_text(0, 99), "Note.");
        let t = d.els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. }))).expect("table");
        let tb = crate::tables::parse(&d.els, t).unwrap();
        assert_eq!(tb.rows.len(), 1);
        assert_eq!(tb.cols.len(), 2);
        assert!(matches!(&d.els[t], El::Code(Code::TblDef { cols }) if cols == &vec![1200, 1200]), "{:?}", &d.els[t]);
        let tail: Vec<El> = d.els[t + 1..].to_vec();
        let want: Vec<El> = vec![El::Code(Code::Row), El::Code(Code::Cell), El::Ch('A'), El::Code(Code::Cell), El::Ch('B'), El::Code(Code::TblOff), El::Ch('E')];
        assert_eq!(&tail[..7], &want[..]);
        assert!(text(&d).ends_with("Ende\u{c}Zwei"), "{:?}", text(&d));
    }

    #[test]
    fn skips_destinations_and_binary() {
        let r = b"{\\rtf1{\\info{\\title Secret}}{\\*\\generator X;}{\\pict\\bin3 }}}abc}Hi{\\field{\\*\\fldinst PAGE}{\\fldrslt 7}}}";
        // (round 2.0.14: a PAGE field is the page number, as in .docx; the 7
        // is what it was when the file was saved)
        let d = read(r).unwrap();
        assert_eq!(d.els.last(), Some(&El::Code(Code::Fmt(Fmt::InsertPgNum("\u{2}".into())))));
        assert_eq!(text(&d).chars().take(2).collect::<String>(), "Hi");
    }

    #[test]
    fn tracked_changes() {
        let r = br"{\rtf1{\*\revtbl {Unknown;}{Maria;}}A{\revised\revauth1\revdttm116087424 neu}{\deleted\revauthdel1 alt}B}";
        let d = read(r).unwrap();
        assert_eq!(text(&d), "AneualtB");
        assert!(d.els.contains(&El::Code(Code::RevOn { del: false, author: "Maria".into(), date: "2010-11-11T10:00:00Z".into() })), "{:?}", d.els);
        assert!(d.els.contains(&El::Code(Code::RevOn { del: true, author: "Maria".into(), date: String::new() })));
        assert_eq!(d.els.iter().filter(|e| matches!(e, El::Code(Code::RevOff { .. }))).count(), 2);
    }

    #[test]
    fn symbol_fonts() {
        assert_eq!(symbol_char("Wingdings", 0xF0A7), Some('▪'));
        assert_eq!(symbol_char("Wingdings", 0xF020), Some(' '));
        assert_eq!(symbol_char("Wingdings", 0x20), None);
        assert_eq!(symbol_char("Symbol", 0x61), Some('α'));
        assert_eq!(symbol_char("Arial", 0x61), None);
        assert_eq!(symbol_char("Arial", 0xF041), Some('A'));
        let r = br"{\rtf1{\fonttbl{\f0 Arial;}{\f1 Symbol;}}a{\f1 a\'b7}}";
        assert_eq!(text(&read(r).unwrap()), "aα•");
    }

    #[test]
    fn sample_files() {
        for f in ["tests/data/sample.rtf", "tests/data/sample_lo.rtf"] {
            let Ok(b) = std::fs::read(f) else { continue };
            let d = read(&b).unwrap();
            let t = text(&d);
            assert!(t.contains("Grüße aus München: ÄÖÜäöüß."), "{f}: {t:?}");
            assert!(t.contains("Russisch: Привет мир"), "{f}: {t}");
            assert_eq!(table_text(&d.els), "Zelle A1|Zelle B1/Zelle A2|Zelle B2", "{f}");
            assert!(d.els.iter().any(|e| matches!(e, El::Code(Code::Note { .. }))), "{f}");
            assert!(d.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: 0, .. }))), "{f}");
            assert!(d.els.iter().any(|e| matches!(e, El::Code(Code::HeadFoot { which: 2, .. }))), "{f}");
            assert!(d.els.contains(&El::Code(Code::AttrOn(Attr::DblUnderline))), "{f}");
            assert!(d.els.contains(&El::Code(Code::AttrOn(Attr::Strikeout))), "{f}");
            assert_eq!(d.init.justify, Justify::Center, "{f}");
            assert_eq!(d.init.page_width, 11906 * 1200 / 1440, "{f}");
            assert_eq!(d.init.left, 1417 * 1200 / 1440, "{f}");
        }
    }

    // ---- print colour, note numbering, borders, drop caps

    fn chars(s: &str) -> Vec<El> {
        s.chars().map(El::Ch).collect()
    }

    fn fmt(f: Fmt) -> El {
        El::Code(Code::Fmt(f))
    }

    /// The `Fmt` codes of `els`, as Reveal Codes shows them.
    fn fmts(els: &[El]) -> String {
        els.iter().filter_map(|e| if let El::Code(Code::Fmt(f)) = e { Some(f.reveal()) } else { None }).collect()
    }

    fn rt(d: &Document) -> Document {
        read(crate::export::to_rtf(d).as_bytes()).unwrap()
    }

    #[test]
    fn print_colour_roundtrip() {
        let mut d = Document::new();
        d.els = chars("a");
        d.els.push(fmt(Fmt::Color(67, 0, 0)));
        d.els.extend(chars("red"));
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: chars("note") }));
        d.els.push(El::Code(Code::HRt));
        d.els.push(El::Code(Code::AttrOn(Attr::Bold)));
        d.els.extend(chars("still"));
        d.els.push(fmt(Fmt::Color(10, 20, 30)));
        d.els.push(El::Code(Code::AttrOff(Attr::Bold)));
        d.els.extend(chars("mix"));
        d.els.push(fmt(Fmt::Color(0, 0, 0)));
        d.els.extend(chars("black"));
        let r = crate::export::to_rtf(&d);
        assert!(r.contains("{\\colortbl;\\red192\\green0\\blue0;\\red171\\green0\\blue0;\\red26\\green51\\blue77;}\n{\\*\\generator Blue Screen Writer 51;}"), "{r}");
        // the note starts black, the text behind it is red again
        assert!(r.contains("a\\cf2 red{\\super\\chftn}{\\footnote\\pard\\plain {\\super\\chftn} ") && r.contains("note}\\plain\\f0\\fs24\\cf2 \\par"), "{r}");
        assert!(r.contains("still\\cf3 \\b0 mix\\cf0 black"), "{r}");
        assert_eq!(rt(&d).els, d.els);
        // a colour in the document's initial codes
        let mut i = Document::from_text("all blue");
        i.initial_codes.push(fmt(Fmt::Color(0, 0, 67)));
        assert_eq!(fmts(&rt(&i).els), "[Color:Blue]");
        // redlined text is written in its red (entry 1) and is no print
        // colour; behind it the print colour is back
        let mut x = Document::new();
        x.els = vec![fmt(Fmt::Color(0, 0, 67)), El::Ch('a'), El::Code(Code::AttrOn(Attr::Redline))];
        x.els.extend(chars("new"));
        x.els.push(El::Code(Code::AttrOff(Attr::Redline)));
        x.els.push(El::Ch('b'));
        let r = crate::export::to_rtf(&x);
        assert!(r.contains("\\cf2 a\\cf1 new\\cf2 b"), "{r}");
        let back = read(r.as_bytes()).unwrap();
        assert_eq!(fmts(&back.els), "[Color:Blue][Color:Black][Color:Blue]");
        assert_eq!(text(&back), "anewb");
    }

    #[test]
    fn foreign_colours() {
        // automatic and black are no colour; the colour of a link is not
        // kept; \plain ends a colour
        let r = br#"{\rtf1{\colortbl;\red255\green0\blue0;\red0\green0\blue0;\red192\green0\blue0;}a{\cf1 red}{\cf2 black}{\field{\*\fldinst HYPERLINK "x"}{\fldrslt{\cf1\ul link}}}\cf3 z\plain q}"#;
        let d = read(r).unwrap();
        let mut want = chars("a");
        want.push(fmt(Fmt::Color(100, 0, 0)));
        want.extend(chars("red"));
        want.push(fmt(Fmt::Color(0, 0, 0)));
        want.extend(chars("black"));
        want.push(El::Code(Code::AttrOn(Attr::Underline)));
        want.extend(chars("link"));
        want.push(fmt(Fmt::Color(75, 0, 0)));
        want.push(El::Code(Code::AttrOff(Attr::Underline)));
        want.push(El::Ch('z'));
        want.push(fmt(Fmt::Color(0, 0, 0)));
        want.push(El::Ch('q'));
        assert_eq!(d.els, want);
    }

    #[test]
    fn note_numbering_roundtrip() {
        let mut d = Document::new();
        let fo = NoteOpts { method: 1, per_page: true, bottom: false, ..NoteOpts::new(false) };
        let eo = NoteOpts { method: 2, ..NoteOpts::new(true) };
        d.els = vec![fmt(Fmt::NoteOpt(Box::new(fo))), fmt(Fmt::NoteNum { end: false, n: 3 }), fmt(Fmt::NoteOpt(Box::new(eo))), fmt(Fmt::NoteNum { end: true, n: 2 })];
        d.els.extend(chars("a"));
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: chars("foot") }));
        d.els.push(El::Code(Code::Note { kind: NoteKind::End, els: chars("end") }));
        let r = crate::export::to_rtf(&d);
        // (without \facingp: no header of odd or even pages; round 2.0.14)
        assert!(!r.contains("\\facingp") && r.contains("\\margb1440\\ftntj\\aenddoc\\ftnnalc\\aftnnchi\\ftnrstpg\\ftnstart3\\aftnstart2\n"), "{r}");
        assert_eq!(rt(&d).els, d.els);
        // nothing special: as before, and no codes when read
        let mut p = Document::from_text("a");
        p.els.push(El::Code(Code::Note { kind: NoteKind::End, els: chars("end") }));
        let r = crate::export::to_rtf(&p);
        assert!(r.contains("\\margb1440\\ftnbj\\aenddoc\\ftnnar\\aftnnar\n"), "{r}");
        assert_eq!(fmts(&rt(&p).els), "");
        // another program's file: capital letters, roman endnotes (numbers
        // for us), numbers from 5; words inside a note do not count
        let w = br"{\rtf1\ftnbj\ftnnauc\ftnrstcont\aftnnrlc\ftnstart5\aftnstart1 x{\footnote\pard\plain n}}";
        let d = read(w).unwrap();
        assert_eq!(d.els[..2], [fmt(Fmt::NoteOpt(Box::new(NoteOpts { method: 1, ..NoteOpts::new(false) }))), fmt(Fmt::NoteNum { end: false, n: 5 })]);
        assert_eq!(fmts(&d.els), "[Ftn Opt][New Ftn Num:5]");
    }

    #[test]
    fn paragraph_and_page_border_roundtrip() {
        let bd = |line, fill| Some(Border { line, fill, deco: None });
        let mut d = Document::from_text("one\ntwo\nthree\nfour");
        d.els.insert(14, fmt(Fmt::ParaBorder(bd(LineStyle::None, 20))));
        d.els.insert(8, fmt(Fmt::ParaBorder(None)));
        d.els.insert(4, fmt(Fmt::ParaBorder(bd(LineStyle::Double, 10))));
        d.els.insert(0, fmt(Fmt::PageBorder(bd(LineStyle::Thick, 0))));
        let r = crate::export::to_rtf(&d);
        assert!(r.contains("\\pgbrdrt\\brdrs\\brdrw30\\brsp240\\pgbrdrl\\brdrs\\brdrw30\\brsp240\\pgbrdrb\\brdrs\\brdrw30\\brsp240\\pgbrdrr\\brdrs\\brdrw30\\brsp240\\pgbrdropt0\n"), "{r}");
        assert!(r.contains("\\brdrr\\brdrdb\\brdrw10\\brsp80\\cbpat2\\tx720") && r.contains("\\slmult1\\cbpat3\\tx720"), "{r}");
        assert!(r.contains("{\\colortbl;\\red192\\green0\\blue0;\\red229\\green229\\blue229;\\red204\\green204\\blue204;}"), "{r}");
        assert_eq!(rt(&d).els, d.els);
        // behind a hard page break: not on the first page
        let mut p = Document::from_text("one\u{c}two");
        p.els.insert(4, fmt(Fmt::PageBorder(bd(LineStyle::Dashed, 0))));
        let r = crate::export::to_rtf(&p);
        assert!(r.contains("\\pgbrdrr\\brdrdash\\brdrw10\\brsp240\\pgbrdropt2\n"), "{r}");
        let back = rt(&p);
        let hpg = back.els.iter().position(|e| *e == El::Code(Code::HPg)).unwrap();
        assert_eq!(back.els[hpg + 1..], p.els[4..]);
        assert_eq!(fmts(&back.els), "[Page Border:Dashed]");
        // no border: no code, nothing written
        let n = Document::from_text("x\ny");
        assert!(!crate::export::to_rtf(&n).contains("brdr"));
        assert_eq!(fmts(&rt(&n).els), "");
    }

    #[test]
    fn foreign_borders() {
        // \box and a pattern; a paragraph that keeps the properties (no
        // \pard); a line below alone is a border with that one side; an empty paragraph between
        // two bordered ones; a paragraph in a table; the page border on
        // the first page only
        let side = "\\brdrs\\brdrw15\\brsp20 ";
        let r = format!(
            "{{\\rtf1{{\\colortbl;\\red0\\green0\\blue0;\\red217\\green217\\blue217;}}\\pgbrdrt\\brdrth\\brdrw45\\pgbrdrl\\brdrth\\brdrw45\\pgbrdrb\\brdrth\\brdrw45\\pgbrdrr\\brdrth\\brdrw45\\pgbrdropt33 \
             \\pard\\box\\brdrdb\\brdrw15\\shading1000 a\\par b\\par\\pard\\brdrb{side}c\\par\\pard\\brdrt{side}\\brdrl{side}\\brdrb{side}\\brdrr{side}\\cbpat2 d\\par\\par e\\par\
             \\trowd\\cellx1440\\pard\\intbl\\box\\brdrs t\\cell\\row\\pard f\\page g}}"
        );
        let d = read(r.as_bytes()).unwrap();
        assert_eq!(text(&d), "a\nb\nc\nd\n\ne\nt\nf\u{c}g");
        assert_eq!(fmts(&d.els), "[Page Border:Extra Thick][Para Border:Double;Fill 10%][Para Border:L None,R None,T None,B Single][Para Border:Single;Fill 15%][Para Border:Off][Page Border:Off]");
        let at = |f: Fmt| d.els.iter().position(|e| *e == fmt(f.clone())).unwrap();
        assert_eq!(at(Fmt::PageBorder(Some(Border { line: LineStyle::ExtraThick, fill: 0, deco: None }))), 0);
        assert_eq!(d.els[at(Fmt::ParaBorder(Some(Border { line: LineStyle::Double, fill: 10, deco: None }))) + 1], El::Ch('a'));
        assert_eq!(d.els[at(Fmt::ParaBorder(Some(Border { line: LineStyle::Single, fill: 15, deco: None }))) + 1], El::Ch('d'));
        // the last [Para Border:Off] stands before the table
        let off = d.els.iter().rposition(|e| *e == fmt(Fmt::ParaBorder(None))).unwrap();
        assert!(matches!(d.els[off + 1], El::Code(Code::TblDef { .. })) || d.els[off + 1] == El::Ch('f'), "{:?}", &d.els[off..]);
        assert_eq!(d.els[at(Fmt::PageBorder(None)) + 1], El::Ch('g'));
        // The border of a paragraph is what holds at its \par.  LibreOffice
        // writes the border of the page as a \box inside the first group
        // of the text: no paragraph border.  Its section margins are the
        // margins of the text (those of a later section are not).
        let lo = br"{\rtf1\paperw12240\margl1170\margr1170\margt720\margb1170\sectd\marglsxn1440\margrsxn1440\margtsxn1440\margbsxn1440\pard\plain\ql{\loch\box\brdrdb\brdrw10\brsp240\loch Plain }{\loch text}\par\pard\brdrb\brdrs x\par\sect\sectd\marglsxn720 y\par}";
        let d = read(lo).unwrap();
        // (the line below "x" is a border with that one side)
        assert_eq!(fmts(&d.els), "[Para Border:L None,R None,T None,B Single]");
        assert_eq!((d.init.left, d.init.right, d.init.top, d.init.bottom), (1200, 1200, 1200, 1200));
    }

    #[test]
    fn drop_cap_roundtrip() {
        let mut d = Document::from_text("Once upon a time\nnext");
        d.els.insert(0, fmt(Fmt::DropCap { lines: 4, margin: false }));
        let r = crate::export::to_rtf(&d);
        assert!(r.contains("\\pard\\plain\\keepn\\dropcapli4\\dropcapt1\\pvpara\\phmrg\\posxl\\wraparound\\nowidctlpar\\sl-960\\slmult0\\f0\\fs126\\dn20 O\\par\n\\pard"), "{r}");
        assert!(r.contains("\\plain\\f0\\fs24 nce upon a time\\par") && !r.contains("Once"), "{r}");
        assert_eq!(rt(&d).els, d.els);
        // in the margin, bold, in a paragraph with a border
        let mut m = Document::from_text("x\nOnce");
        m.els.insert(2, fmt(Fmt::DropCap { lines: 2, margin: true }));
        m.els.insert(2, El::Code(Code::AttrOn(Attr::Bold)));
        m.els.insert(2, fmt(Fmt::ParaBorder(Some(Border::default()))));
        m.els.push(El::Code(Code::AttrOff(Attr::Bold)));
        let r = crate::export::to_rtf(&m);
        assert!(r.contains("\\dropcapli2\\dropcapt2\\pvpara\\phpg\\posxl"), "{r}");
        let back = rt(&m);
        assert_eq!(fmts(&back.els), "[Para Border:Single][Drop Cap:2,Margin]");
        assert_eq!(text(&back).trim_end(), "x\nOnce");
        // as Word writes it (the letter in a larger font, its paragraph in
        // a group); no [HRt] between the cap and its text, no font change
        let w = br"{\rtf1{\fonttbl{\f0 Arial;}}\pard\plain\f0\fs24 A\par{\pard\plain\keepn\dropcapli3\dropcapt1\pvpara\phmrg\posxl\wraparound\sl-828\slmult0\f0\fs110\dn9 D\par}\pard\plain\qj\f0\fs24 rop\par\pard z}";
        let d = read(w).unwrap();
        let mut want = chars("A");
        want.push(El::Code(Code::HRt));
        want.push(El::Code(Code::Just(Justify::Full)));
        want.push(fmt(Fmt::DropCap { lines: 3, margin: false }));
        want.extend(chars("Drop"));
        want.push(El::Code(Code::HRt));
        want.push(El::Code(Code::Just(Justify::Left)));
        want.push(El::Ch('z'));
        assert_eq!(d.els, want);
    }

    #[test]
    fn never_panics_on_garbage() {
        let base = std::fs::read("tests/data/sample_lo.rtf").unwrap_or_else(|_| br"{\rtf1 {\b x}\'4 \u-1\bin99999999 {{{".to_vec());
        for cut in (0..base.len()).step_by(7) {
            let _ = read(&base[..cut]);
        }
        let mut seed: u32 = 12345;
        for _ in 0..200 {
            let mut v = base.clone();
            for _ in 0..20 {
                seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                let i = (seed as usize >> 4) % v.len().max(1);
                if !v.is_empty() {
                    v[i] = (seed >> 24) as u8;
                }
            }
            let _ = read(&v);
        }
    }
}

#[cfg(test)]
mod symbol_tests {
    #[test]
    fn symbol_font_trademarks() {
        assert_eq!(super::symbol_char("Symbol", 0xE2), Some('®'));
        assert_eq!(super::symbol_char("Symbol", 0xF0E4), Some('™'));
        assert_eq!(super::symbol_char("Symbol", 0x61), Some('α'));
        assert_eq!(super::symbol_char("Symbol", 0xB7), Some('•'));
    }
}
