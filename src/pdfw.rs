//! The built-in PDF writer: pages (page.rs) as a PDF file with the fonts
//! embedded, so it looks the same everywhere.  Used for Save As PDF and for
//! printing wherever the system has no PDF writer of its own (Linux), and
//! on Windows when "Microsoft Print to PDF" is missing.
//!
//! Text is drawn with the glyph numbers of the font files (Identity-H); a
//! ToUnicode map keeps it searchable.  Fonts are cut down to the glyphs
//! used: TrueType fonts lose the other outlines, OpenType fonts with
//! PostScript outlines get them emptied in place.

use crate::doc::Attr;
use crate::page::{Page, Run};
use crate::smallcaps::{Form, SHRINK};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Points per WPU (1/1200 inch).
const PT: f64 = 72.0 / 1200.0;

/// Families tried for a character the chosen font lacks (as render.rs).
const OTHERS: [&str; 9] = ["Courier New", "Arial", "Segoe UI Symbol", "Arial Unicode MS", "DejaVu Sans", "FreeSerif", "Noto Sans Hebrew", "Noto Sans Arabic", "Noto Sans Symbols"];

// ------------------------------------------------------------ font files

fn u16at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(o)?, *b.get(o + 1)?]))
}
fn i16at(b: &[u8], o: usize) -> Option<i16> {
    u16at(b, o).map(|v| v as i16)
}
fn u32at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*b.get(o)?, *b.get(o + 1)?, *b.get(o + 2)?, *b.get(o + 3)?]))
}

/// The tables of one face of a font file (a collection holds several).
pub(crate) struct Sfnt<'a> {
    pub(crate) tables: Vec<([u8; 4], &'a [u8])>,
}

impl<'a> Sfnt<'a> {
    pub(crate) fn open(data: &'a [u8], index: u32) -> Option<Sfnt<'a>> {
        let base = if data.starts_with(b"ttcf") { u32at(data, 12 + index as usize * 4)? as usize } else { 0 };
        let n = u16at(data, base + 4)? as usize;
        let mut tables = vec![];
        for i in 0..n {
            let r = base + 12 + i * 16;
            let tag: [u8; 4] = data.get(r..r + 4)?.try_into().ok()?;
            let (off, len) = (u32at(data, r + 8)? as usize, u32at(data, r + 12)? as usize);
            if let Some(t) = data.get(off..off.checked_add(len)?) {
                tables.push((tag, t));
            }
        }
        Some(Sfnt { tables })
    }
    pub(crate) fn table(&self, tag: &[u8; 4]) -> Option<&'a [u8]> {
        self.tables.iter().find(|t| &t.0 == tag).map(|t| t.1)
    }
}

fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0u32, |sum, c| {
        let mut w = [0u8; 4];
        w[..c.len()].copy_from_slice(c);
        sum.wrapping_add(u32::from_be_bytes(w))
    })
}

/// A font file of its own from these tables, with the checksums right.
pub(crate) fn build_sfnt(version: u32, mut tables: Vec<([u8; 4], Vec<u8>)>) -> Vec<u8> {
    tables.sort_by_key(|t| t.0);
    let n = tables.len() as u16;
    let pow = if n == 0 { 0 } else { 15 - n.leading_zeros() as u16 };
    let mut out = vec![];
    out.extend(version.to_be_bytes());
    for v in [n, 16 << pow, pow, n * 16 - (16 << pow)] {
        out.extend(v.to_be_bytes());
    }
    let mut off = 12 + tables.len() * 16;
    let mut head_at = None;
    for (tag, data) in &mut tables {
        if tag == b"head" && data.len() >= 12 {
            data[8..12].fill(0);
            head_at = Some(off);
        }
        out.extend(*tag);
        out.extend(checksum(data).to_be_bytes());
        out.extend((off as u32).to_be_bytes());
        out.extend((data.len() as u32).to_be_bytes());
        off += data.len().next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    if let Some(h) = head_at {
        let adjust = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        out[h + 8..h + 12].copy_from_slice(&adjust.to_be_bytes());
    }
    out
}

/// The outlines of a TrueType font.
struct Glyf<'a> {
    loca: &'a [u8],
    glyf: &'a [u8],
    long: bool,
    n: usize,
}

impl<'a> Glyf<'a> {
    fn of(f: &Sfnt<'a>) -> Option<Glyf<'a>> {
        let long = i16at(f.table(b"head")?, 50)? == 1;
        let n = u16at(f.table(b"maxp")?, 4)? as usize;
        let (loca, glyf) = (f.table(b"loca")?, f.table(b"glyf")?);
        (n > 0 && loca.len() >= (n + 1) * if long { 4 } else { 2 }).then_some(Glyf { loca, glyf, long, n })
    }
    fn offset(&self, g: usize) -> usize {
        if self.long { u32at(self.loca, g * 4).unwrap_or(0) as usize } else { u16at(self.loca, g * 2).unwrap_or(0) as usize * 2 }
    }
    /// The description of glyph `g` (empty for a blank or damaged one).
    fn glyph(&self, g: usize) -> &'a [u8] {
        if g >= self.n {
            return &[];
        }
        self.glyf.get(self.offset(g)..self.offset(g + 1)).unwrap_or(&[])
    }
    /// The glyphs a composite glyph is made of.
    fn parts(&self, g: usize) -> Vec<u16> {
        let d = self.glyph(g);
        let mut v = vec![];
        if i16at(d, 0).is_none_or(|contours| contours >= 0) {
            return v;
        }
        let mut p = 10;
        while let (Some(flags), Some(part)) = (u16at(d, p), u16at(d, p + 2)) {
            v.push(part);
            p += 4 + if flags & 1 != 0 { 4 } else { 2 };
            p += if flags & 8 != 0 { 2 } else if flags & 0x40 != 0 { 4 } else if flags & 0x80 != 0 { 8 } else { 0 };
            if flags & 0x20 == 0 {
                break;
            }
        }
        v
    }
}

/// `used` and the parts of its composite glyphs, with glyph 0.
fn closure(g: &Glyf, used: impl Iterator<Item = u16>) -> BTreeSet<u16> {
    let mut keep = BTreeSet::new();
    let mut todo: Vec<u16> = used.chain([0]).collect();
    while let Some(k) = todo.pop() {
        if (k as usize) < g.n && keep.insert(k) {
            todo.extend(g.parts(k as usize).into_iter().filter(|p| !keep.contains(p)));
        }
    }
    keep
}

/// A TrueType font with the outlines of `used` only (`None`: of all its
/// glyphs).  Glyph numbers stay as they are; glyphs after the last one
/// used are cut off.
fn subset(f: &Sfnt, used: Option<&BTreeSet<u16>>) -> Option<Vec<u8>> {
    let g = Glyf::of(f)?;
    let keep = match used {
        Some(u) => closure(&g, u.iter().copied()),
        None => (0..g.n.min(65536)).map(|k| k as u16).collect(),
    };
    let n = *keep.iter().next_back()? as usize + 1;
    let (mut glyf, mut loca) = (vec![], vec![]);
    for k in 0..n {
        loca.extend((glyf.len() as u32).to_be_bytes());
        if keep.contains(&(k as u16)) {
            glyf.extend(g.glyph(k));
            glyf.resize(glyf.len().next_multiple_of(4), 0);
        }
    }
    loca.extend((glyf.len() as u32).to_be_bytes());
    let mut head = f.table(b"head")?.to_vec();
    head[50..52].copy_from_slice(&1u16.to_be_bytes());
    let mut maxp = f.table(b"maxp")?.to_vec();
    maxp[4..6].copy_from_slice(&(n as u16).to_be_bytes());
    let mut hhea = f.table(b"hhea")?.to_vec();
    let wide = (u16at(&hhea, 34)? as usize).max(1);
    hhea.get_mut(34..36)?.copy_from_slice(&(wide.min(n) as u16).to_be_bytes());
    // widths: 4 bytes for the first `wide` glyphs, then 2 (the last width
    // goes on for those)
    let old = f.table(b"hmtx")?;
    let len = wide.min(n) * 4 + n.saturating_sub(wide) * 2;
    let mut hmtx = old[..len.min(old.len())].to_vec();
    hmtx.resize(len, 0);
    for k in (0..n).filter(|&k| !keep.contains(&(k as u16)) && k + 1 != wide) {
        let at = if k < wide { k * 4..k * 4 + 4 } else { wide * 4 + (k - wide) * 2..wide * 4 + (k - wide) * 2 + 2 };
        hmtx[at].fill(0);
    }
    let mut tables = vec![(*b"head", head), (*b"hhea", hhea), (*b"maxp", maxp), (*b"hmtx", hmtx), (*b"loca", loca), (*b"glyf", glyf)];
    for tag in [b"cvt ", b"fpgm", b"prep"] {
        if let Some(t) = f.table(tag) {
            tables.push((*tag, t.to_vec()));
        }
    }
    Some(build_sfnt(0x0001_0000, tables))
}

/// An INDEX of a CFF table at `at`: where the data of object `i` is.
fn cff_index(cff: &[u8], at: usize, i: usize) -> Option<std::ops::Range<usize>> {
    let count = u16at(cff, at)? as usize;
    if count == 0 {
        return Some(at + 2..at + 2);
    }
    let size = *cff.get(at + 2)? as usize;
    let off = |i: usize| -> Option<usize> {
        let b = cff.get(at + 3 + i * size..at + 3 + (i + 1) * size)?;
        Some(at + 2 + (count + 1) * size + b.iter().fold(0usize, |v, &x| v << 8 | x as usize))
    };
    // past the last object: the end of the INDEX
    let r = if i >= count { off(count)?..off(count)? } else { off(i)?..off(i + 1)? };
    (r.start <= r.end && r.end <= cff.len()).then_some(r)
}

/// From the Top DICT of a CFF table: is it CID-keyed, where are its
/// charset and its CharStrings INDEX.
fn cff_top(cff: &[u8]) -> Option<(bool, usize, usize)> {
    if *cff.first()? != 1 {
        return None;
    }
    let names_end = cff_index(cff, *cff.get(2)? as usize, usize::MAX)?.end;
    let top = &cff[cff_index(cff, names_end, 0)?];
    let (mut ros, mut charset, mut glyphs, mut args) = (false, 0usize, 0usize, Vec::<i64>::new());
    let mut p = 0;
    while p < top.len() {
        let b = top[p] as i64;
        p += 1;
        match b {
            12 => {
                ros |= top.get(p) == Some(&30);
                p += 1;
                args.clear();
            }
            0..=21 => {
                match b {
                    15 => charset = *args.last()? as usize,
                    17 => glyphs = *args.last()? as usize,
                    _ => {}
                }
                args.clear();
            }
            28 => {
                args.push(i16at(top, p)? as i64);
                p += 2;
            }
            29 => {
                args.push(u32at(top, p)? as i32 as i64);
                p += 4;
            }
            30 => {
                // a real number: nibbles up to an F
                while let Some(&x) = top.get(p) {
                    p += 1;
                    if x & 15 == 15 || x >> 4 == 15 {
                        break;
                    }
                }
                args.push(0);
            }
            32..=246 => args.push(b - 139),
            247..=250 => {
                args.push((b - 247) * 256 + *top.get(p)? as i64 + 108);
                p += 1;
            }
            251..=254 => {
                args.push(-(b - 251) * 256 - *top.get(p)? as i64 - 108);
                p += 1;
            }
            _ => return None,
        }
    }
    Some((ros, charset, glyphs))
}

/// Empty the outlines of the glyphs of a CFF table that are not in
/// `keep`: each becomes a lone `endchar`, the rest of its bytes zero, so
/// nothing moves and the table packs small.  False if it cannot be read.
/// (The parts of the long-deprecated accent composites of `endchar` are
/// not followed.)
fn cff_blank(cff: &mut [u8], keep: &BTreeSet<u16>) -> bool {
    let Some((_, _, at)) = cff_top(cff).filter(|t| t.2 > 0) else { return false };
    let Some(count) = u16at(cff, at) else { return false };
    // all the glyphs must be there before any is touched
    if (0..count as usize).any(|g| cff_index(cff, at, g).is_none()) {
        return false;
    }
    for g in (1..count).filter(|g| !keep.contains(g)) {
        if let Some(r) = cff_index(cff, at, g as usize).filter(|r| !r.is_empty()) {
            cff[r.clone()].fill(0);
            cff[r.start] = 14;
        }
    }
    true
}

/// The character ids of the glyphs of a CFF font: `Some(None)` when they
/// are the glyph numbers, `None` when the table cannot be read.
fn cff_cids(cff: &[u8], glyphs: usize) -> Option<Option<Vec<u16>>> {
    let (ros, charset, _) = cff_top(cff)?;
    if !ros || charset < 3 {
        return Some(None);
    }
    let mut cids = vec![0u16];
    let format = *cff.get(charset)?;
    let mut p = charset + 1;
    while cids.len() < glyphs {
        match format {
            0 => {
                cids.push(u16at(cff, p)?);
                p += 2;
            }
            1 | 2 => {
                let first = u16at(cff, p)? as usize;
                let left = if format == 1 { *cff.get(p + 2)? as usize } else { u16at(cff, p + 2)? as usize };
                p += if format == 1 { 3 } else { 4 };
                cids.extend((first..=first + left).take(glyphs - cids.len()).map(|c| c as u16));
            }
            _ => return None,
        }
    }
    Some(if cids.iter().enumerate().all(|(g, &c)| g == c as usize) { None } else { Some(cids) })
}

/// The PostScript name of a face, cleaned for use as a PDF name.
fn ps_name(f: &Sfnt) -> Option<String> {
    let t = f.table(b"name")?;
    let strings = u16at(t, 4)? as usize;
    for i in 0..u16at(t, 2)? as usize {
        let r = 6 + i * 12;
        if u16at(t, r + 6)? != 6 {
            continue;
        }
        let (len, off) = (u16at(t, r + 8)? as usize, u16at(t, r + 10)? as usize);
        let raw = t.get(strings + off..strings + off + len)?;
        let s: String = match u16at(t, r)? {
            1 => raw.iter().map(|&c| c as char).collect(),
            _ => raw.chunks_exact(2).map(|c| char::from_u32(u16::from_be_bytes([c[0], c[1]]) as u32).unwrap_or('-')).collect(),
        };
        let s: String = s.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+')).take(60).collect();
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}

/// Why a font file is not embedded.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Why {
    /// Its licence bits forbid it.
    Restricted,
    /// Not a TrueType or OpenType font this writer can embed.
    Unusable,
}

/// A font that goes into the file.
struct Face {
    data: Vec<u8>,
    index: u32,
    font: fontdue::Font,
    /// PostScript outlines (a 'CFF ' table) with the character id of every
    /// glyph if these differ from the glyph numbers.
    cff: Option<Option<Vec<u16>>>,
    name: String,
    /// advance of every glyph, in 1/1000 em
    widths: Vec<i32>,
    /// glyphs drawn, with the character each stands for
    used: BTreeMap<u16, char>,
    /// the font's own small capitals, by the glyph of the small letter
    caps: HashMap<u16, u16>,
    /// the licence asks for the whole font
    whole: bool,
    /// in 1/1000 em: bounding box, ascent, descent, underline position and
    /// thickness, height of the x
    bbox: [i32; 4],
    ascent: i32,
    descent: i32,
    under: (f64, f64),
    x_height: f64,
    slant: f64,
    fixed: bool,
    obj: usize,
}

/// (For tests.)  The highest small capital of its own the face has (0:
/// none), and whether each is a glyph the face holds.
#[cfg(test)]
pub(crate) fn caps_held(data: Vec<u8>, index: u32) -> Option<(u16, bool)> {
    let f = Face::load(data, index).ok()?;
    Some((f.caps.values().copied().max().unwrap_or(0), f.caps.values().all(|g| (*g as usize) < f.widths.len())))
}

impl Face {
    fn load(data: Vec<u8>, index: u32) -> Result<Face, Why> {
        let f = Sfnt::open(&data, index).ok_or(Why::Unusable)?;
        // OS/2 fsType: 2 = no embedding (unless preview or editable
        // embedding is allowed too), 0x200 = bitmaps only
        let fs = f.table(b"OS/2").and_then(|t| u16at(t, 8)).unwrap_or(0);
        if fs & 0xE == 2 || fs & 0x200 != 0 {
            return Err(Why::Restricted);
        }
        let cff = if Glyf::of(&f).is_some() {
            None
        } else {
            let glyphs = f.table(b"maxp").and_then(|t| u16at(t, 4)).ok_or(Why::Unusable)? as usize;
            Some(f.table(b"CFF ").and_then(|t| cff_cids(t, glyphs)).ok_or(Why::Unusable)?)
        };
        let parts = || -> Option<_> {
            let (head, hhea, hmtx) = (f.table(b"head")?, f.table(b"hhea")?, f.table(b"hmtx")?);
            let upm = u16at(head, 18)?.max(1) as f64;
            let k = |v: i16| (v as f64 * 1000.0 / upm).round() as i32;
            let bbox = [k(i16at(head, 36)?), k(i16at(head, 38)?), k(i16at(head, 40)?), k(i16at(head, 42)?)];
            let wide = (u16at(hhea, 34)? as usize).max(1);
            let glyphs = u16at(f.table(b"maxp")?, 4)? as usize;
            let widths: Vec<i32> = (0..glyphs).map(|g| (u16at(hmtx, g.min(wide - 1) * 4).unwrap_or(0) as f64 * 1000.0 / upm).round() as i32).collect();
            let post = f.table(b"post").filter(|p| p.len() >= 16);
            let under = post.map_or((-100.0, 50.0), |p| (i16at(p, 8).unwrap_or(-100) as f64 * 1000.0 / upm, i16at(p, 10).unwrap_or(50) as f64 * 1000.0 / upm));
            let slant = post.map_or(0.0, |p| u32at(p, 4).unwrap_or(0) as i32 as f64 / 65536.0);
            let fixed = post.is_some_and(|p| u32at(p, 12).unwrap_or(0) != 0);
            Some((bbox, k(i16at(hhea, 4)?), k(i16at(hhea, 6)?), widths, under, slant, fixed))
        };
        let (bbox, ascent, descent, widths, under, slant, fixed) = parts().ok_or(Why::Unusable)?;
        let name = ps_name(&f).unwrap_or_else(|| "Font".into());
        let whole = fs & 0x100 != 0;
        let mut caps = f.table(b"GSUB").map(crate::smallcaps::substitutions).unwrap_or_default();
        // (a small capital the font does not hold is none)
        caps.retain(|_, g| (*g as usize) < widths.len());
        let font = crate::fonts::load_font(data.clone(), index).ok_or(Why::Unusable)?;
        let x_height = font.metrics('x', 1000.0).height as f64;
        Ok(Face { data, index, font, cff, name, widths, used: BTreeMap::new(), caps, whole, bbox, ascent, descent, under, x_height: if x_height > 0.0 { x_height } else { 500.0 }, slant, fixed, obj: 0 })
    }

    /// How `ch` is drawn in small capitals.
    fn caps_form(&self, ch: char) -> Form {
        let own = self.caps.get(&self.font.lookup_glyph_index(ch)).copied();
        crate::smallcaps::form(ch, own, &|c| (self.font.lookup_glyph_index(c) != 0).then(|| self.font.metrics(c, 1.0).advance_width))
    }

    /// The code that draws glyph `g` in a content stream.
    fn code(&self, g: u16) -> u16 {
        match &self.cff {
            Some(Some(cids)) => cids.get(g as usize).copied().unwrap_or(0),
            _ => g,
        }
    }

    fn width(&self, g: u16) -> i32 {
        self.widths.get(g as usize).copied().unwrap_or(0)
    }

    /// The font program to embed and whether it is a cut-down one.
    fn program(&self) -> Option<(Vec<u8>, bool)> {
        let f = Sfnt::open(&self.data, self.index)?;
        if self.cff.is_none() {
            let used: BTreeSet<u16> = self.used.keys().copied().collect();
            return Some((subset(&f, (!self.whole).then_some(&used))?, !self.whole));
        }
        let keep = [b"CFF ", b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2", b"post"];
        let mut tables: Vec<_> = f.tables.iter().filter(|t| keep.contains(&&t.0)).map(|t| (t.0, t.1.to_vec())).collect();
        let used: BTreeSet<u16> = self.used.keys().copied().collect();
        let cut = !self.whole && tables.iter_mut().find(|t| &t.0 == b"CFF ").is_some_and(|t| cff_blank(&mut t.1, &used));
        Some((build_sfnt(0x4F54_544F, tables), cut))
    }
}

/// A face and what has to be done to it: thickened (no bold face in the
/// family), slanted (no italic one).
#[derive(Clone, Copy, PartialEq)]
struct Pick {
    face: usize,
    bold: bool,
    slant: bool,
}

// --------------------------------------------------------------- objects

#[derive(Default)]
struct Objs(Vec<Vec<u8>>);

impl Objs {
    /// A new object's number; `set` fills it in later.
    fn alloc(&mut self) -> usize {
        self.0.push(vec![]);
        self.0.len()
    }
    fn set(&mut self, id: usize, body: impl Into<Vec<u8>>) {
        self.0[id - 1] = body.into();
    }
    fn add(&mut self, body: impl Into<Vec<u8>>) -> usize {
        let id = self.alloc();
        self.set(id, body);
        id
    }
}

fn deflate(data: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = z.write_all(data);
    z.finish().unwrap_or_default()
}

/// A compressed stream object; `dict` holds its other entries.
fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let z = deflate(data);
    let mut o = format!("<< {dict} /Filter /FlateDecode /Length {} >>\nstream\n", z.len()).into_bytes();
    o.extend(z);
    o.extend(b"\nendstream");
    o
}

/// A number with at most `places` decimals, without trailing zeros.
fn num(v: f64, places: usize) -> String {
    let s = format!("{v:.places$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    if s == "-0" { "0".into() } else { s.into() }
}

/// A text string: plain if it can be, UTF-16 otherwise.
fn text_string(s: &str) -> String {
    if s.chars().all(|c| (' '..='~').contains(&c)) {
        let mut o = String::from("(");
        for c in s.chars() {
            if matches!(c, '(' | ')' | '\\') {
                o.push('\\');
            }
            o.push(c);
        }
        o + ")"
    } else {
        let mut o = String::from("<FEFF");
        for u in s.encode_utf16() {
            let _ = write!(o, "{u:04X}");
        }
        o + ">"
    }
}

/// PNG row filters ahead of the compression (pictures shrink far better):
/// each row gets the filter that leaves the smallest values.
fn png_rows(data: &[u8], row: usize, bpp: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + data.len() / row.max(1));
    let zero = vec![0u8; row];
    let mut tries: [Vec<u8>; 5] = std::array::from_fn(|_| vec![0u8; row]);
    for (r, cur) in data.chunks_exact(row).enumerate() {
        let up = if r == 0 { &zero[..] } else { &data[(r - 1) * row..r * row] };
        for i in 0..row {
            let (a, c) = if i >= bpp { (cur[i - bpp] as i32, up[i - bpp] as i32) } else { (0, 0) };
            let b = up[i] as i32;
            let (pa, pb, pc) = ((b - c).abs(), (a - c).abs(), (a + b - 2 * c).abs());
            let paeth = if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c };
            let x = cur[i];
            tries[0][i] = x;
            tries[1][i] = x.wrapping_sub(a as u8);
            tries[2][i] = x.wrapping_sub(b as u8);
            tries[3][i] = x.wrapping_sub(((a + b) / 2) as u8);
            tries[4][i] = x.wrapping_sub(paeth as u8);
        }
        let cost = |t: &Vec<u8>| t.iter().map(|&v| (v as i8).unsigned_abs() as u32).sum::<u32>();
        let best = (0..5).min_by_key(|&k| cost(&tries[k])).unwrap_or(0);
        out.push(best as u8);
        out.extend(&tries[best]);
    }
    out
}

// ---------------------------------------------------------------- writer

/// What one page uses.
#[derive(Default)]
struct Res {
    fonts: BTreeSet<usize>,
    images: BTreeSet<usize>,
    alphas: BTreeSet<u32>,
    ink: String,
}

#[derive(Default)]
struct Writer {
    objs: Objs,
    faces: Vec<Face>,
    files: HashMap<(PathBuf, u32), Result<usize, Why>>,
    picks: HashMap<(String, bool, bool), Pick>,
    /// the font for a character its own font lacks
    others: HashMap<char, Option<usize>>,
    /// pictures by size and content: the same one is stored once
    images: HashMap<(usize, usize, u64), Option<usize>>,
    alphas: BTreeMap<u32, usize>,
    notes: Vec<String>,
}

impl Writer {
    fn file_face(&mut self, path: &Path, index: u32) -> Result<usize, Why> {
        let key = (path.to_path_buf(), index);
        if let Some(r) = self.files.get(&key) {
            return *r;
        }
        let r = std::fs::read(path).map_err(|_| Why::Unusable).and_then(|d| Face::load(d, index)).map(|f| {
            self.faces.push(f);
            self.faces.len() - 1
        });
        self.files.insert(key, r);
        r
    }

    /// The font that comes with the program: the last resort.
    fn bundled(&mut self) -> usize {
        let key = (PathBuf::new(), 0);
        if let Some(Ok(i)) = self.files.get(&key) {
            return *i;
        }
        let face = Face::load(crate::pagerender::FALLBACK.to_vec(), 0).expect("the program's own font");
        self.faces.push(face);
        self.files.insert(key, Ok(self.faces.len() - 1));
        self.faces.len() - 1
    }

    fn pick(&mut self, family: &str, bold: bool, italic: bool) -> Pick {
        let key = (family.to_lowercase(), bold, italic);
        if let Some(p) = self.picks.get(&key) {
            return *p;
        }
        let of = |ff: &crate::fonts::FontFace, face: usize| {
            let s = ff.style.to_lowercase();
            Pick { face, bold: bold && !s.contains("bold"), slant: italic && !(s.contains("italic") || s.contains("oblique")) }
        };
        let mut pick = None;
        if let Some(ff) = crate::fonts::find_face(family, bold, italic) {
            match self.file_face(&ff.path, ff.index) {
                Ok(face) => pick = Some(of(ff, face)),
                Err(why) => {
                    // another font in its place: a typewriter face for a
                    // typewriter face
                    let m = crate::fonts::TtfMetrics::new();
                    let spec = crate::doc::FontSpec { name: family.to_string(), size_cpt: 1200 };
                    use crate::layout::Metrics;
                    let fixed = m.width(&spec, 1200, 'i') == m.width(&spec, 1200, 'W');
                    let subs: &[&str] = if fixed { &["Courier New", "Liberation Mono", "DejaVu Sans Mono"] } else { &["Arial", "Liberation Sans", "DejaVu Sans", "Times New Roman", "Liberation Serif"] };
                    for sub in subs {
                        let Some(sf) = crate::fonts::find_face(sub, bold, italic).filter(|sf| sf.family.eq_ignore_ascii_case(sub)) else { continue };
                        if let Ok(face) = self.file_face(&sf.path, sf.index) {
                            pick = Some(of(sf, face));
                            break;
                        }
                    }
                    let with = pick.map_or("the program's own font".to_string(), |p: Pick| self.faces[p.face].name.clone());
                    let note = match why {
                        Why::Restricted => format!("{} may not be embedded: {with} used", ff.family),
                        Why::Unusable => format!("{} cannot be embedded: {with} used", ff.family),
                    };
                    if !self.notes.contains(&note) {
                        self.notes.push(note);
                    }
                }
            }
        }
        let pick = pick.unwrap_or_else(|| Pick { face: self.bundled(), bold, slant: italic });
        self.picks.insert(key, pick);
        pick
    }

    /// The face and glyph for `ch`: of the run's font, or of another
    /// installed font that has the character.
    fn glyph(&mut self, main: Pick, ch: char, bold: bool, italic: bool) -> Option<(Pick, u16)> {
        let g = self.faces[main.face].font.lookup_glyph_index(ch);
        if g != 0 {
            return Some((main, g));
        }
        if ch == ' ' {
            return None;
        }
        let other = match self.others.get(&ch) {
            Some(o) => *o,
            None => {
                let o = self.other_face(ch);
                self.others.insert(ch, o);
                o
            }
        }?;
        let g = self.faces[other].font.lookup_glyph_index(ch);
        (g != 0).then_some((Pick { face: other, bold, slant: italic }, g))
    }

    fn other_face(&mut self, ch: char) -> Option<usize> {
        let cjk: &[&str] = if crate::cjk::is_cjk(ch) { crate::cjk::fallback_families(ch, false) } else { &[] };
        for fam in cjk.iter().chain(&OTHERS) {
            let Some(ff) = crate::fonts::find_face(fam, false, false).filter(|ff| ff.family.eq_ignore_ascii_case(fam)) else { continue };
            if !crate::fonts::has_glyph(fam, ch) {
                continue;
            }
            if let Ok(i) = self.file_face(&ff.path, ff.index) {
                if self.faces[i].font.lookup_glyph_index(ch) != 0 {
                    return Some(i);
                }
            }
        }
        let i = self.bundled();
        (self.faces[i].font.lookup_glyph_index(ch) != 0).then_some(i)
    }

    fn ink(c: &mut String, res: &mut Res, ink: &str) {
        if res.ink != ink {
            res.ink = ink.to_string();
            let _ = writeln!(c, "{ink}");
        }
    }

    /// One run: every character where the layout put it.  Arabic arrives
    /// shaped and in visual order, so the glyphs are drawn as they come.
    fn run(&mut self, c: &mut String, page_h: i32, run: &Run, res: &mut Res) {
        let (bold, italic) = (run.attrs.has(Attr::Bold), run.attrs.has(Attr::Italic));
        let size = run.size_cpt as f64 / 100.0;
        if size <= 0.0 {
            return;
        }
        let base = (page_h - run.y) as f64 * PT;
        let small_caps = run.attrs.has(Attr::SmallCaps);
        let main = self.pick(&run.font, bold, italic);
        let ink = if run.gray > 0 {
            // watermark text: light gray
            let g = num(run.gray as f64 / 255.0, 3);
            format!("{g} g {g} G")
        } else if run.attrs.has(Attr::Redline) {
            "0.753 0 0 rg 0.753 0 0 RG".to_string()
        } else if run.color != 0 {
            // [Color]: the print colour
            let c = |s: u32| num((run.color >> s & 255) as f64 / 255.0, 3);
            format!("{0} {1} {2} rg {0} {1} {2} RG", c(16), c(8), c(0))
        } else {
            "0 g 0 G".to_string()
        };
        // (face, size, thickened, slanted) of the text being written, and
        // where the pen is after it
        let mut seg = None;
        let mut pen = 0.0;
        let mut stroked = false;
        let mut text = String::new();
        let mut x = run.x;
        for (&ch, &adv) in run.text.iter().zip(&run.adv) {
            let at = x as f64 * PT;
            x += adv;
            if ch.is_control() || (ch.is_whitespace() && ch != ' ') {
                continue;
            }
            // (the character, its size and place, its glyph if known)
            let parts = match if small_caps { self.faces[main.face].caps_form(ch) } else { Form::Plain } {
                Form::Plain => vec![(ch, size, at, None)],
                Form::Glyph(g) => vec![(ch, size, at, Some((main, g)))],
                Form::Shrunk(v) => v.into_iter().map(|(u, o)| (u, size * SHRINK, at + o * adv as f64 * PT, None)).collect(),
            };
            for (shown, points, at, known) in parts {
                let Some((p, g)) = known.or_else(|| self.glyph(main, shown, bold, italic)) else { continue };
                let key = (p, (points * 100.0).round() as u32);
                if seg != Some(key) {
                    if seg.is_some() {
                        text.push_str(">] TJ\n");
                    }
                    let _ = writeln!(text, "/F{} {} Tf {} {} {} Tm", p.face, num(points, 2), if p.slant { "1 0 0.2 1" } else { "1 0 0 1" }, num(at, 2), num(base, 2));
                    if p.bold {
                        let _ = writeln!(text, "2 Tr {} w", num(points * 0.03, 3));
                    } else if stroked {
                        text.push_str("0 Tr\n");
                    }
                    stroked = p.bold;
                    text.push_str("[<");
                    seg = Some(key);
                    pen = at;
                    res.fonts.insert(p.face);
                } else {
                    // move the pen when it is off by 2/1000 of the size
                    let units = ((at - pen) * 1000.0 / points).round();
                    if units.abs() >= 2.0 {
                        let _ = write!(text, "> {} <", -units as i64);
                        pen += units * points / 1000.0;
                    }
                }
                let face = &mut self.faces[p.face];
                face.used.entry(g).or_insert(shown);
                let _ = write!(text, "{:04X}", face.code(g));
                pen += face.width(g) as f64 * points / 1000.0;
            }
        }
        if seg.is_some() {
            Self::ink(c, res, &ink);
            let _ = write!(c, "BT\n{text}>] TJ\n{}ET\n", if stroked { "0 Tr\n" } else { "" });
        }
        // underline and strikeout across the whole run
        let face = &self.faces[main.face];
        let width = (x - run.x) as f64 * PT;
        let thick = (face.under.1 * size / 1000.0).max(size / 20.0);
        let mut bar = |y: f64| {
            Self::ink(c, res, &ink);
            let _ = writeln!(c, "{} {} {} {} re f", num(run.x as f64 * PT, 2), num(y - thick / 2.0, 2), num(width, 2), num(thick, 2));
        };
        if run.attrs.has(Attr::Underline) || run.attrs.has(Attr::DblUnderline) {
            let y = base + (face.under.0 * size / 1000.0).min(-thick);
            bar(y);
            if run.attrs.has(Attr::DblUnderline) {
                bar(y - 2.0 * thick);
            }
        }
        if run.attrs.has(Attr::Strikeout) {
            bar(base + face.x_height * size / 2000.0);
        }
    }

    /// A picture as an image object (stored once however often it is
    /// placed); `None` when nothing of it shows.
    fn image(&mut self, im: &crate::raster::Placed) -> Option<usize> {
        use std::hash::{Hash, Hasher};
        let (_, _, w, h) = im.clip;
        // 300 dots per inch, as the other printing code
        let (pw, ph) = (((w / 4) as usize).clamp(1, 4000), ((h / 4) as usize).clamp(1, 4000));
        let px = im.compose(pw, ph);
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        px.hash(&mut hash);
        let key = (pw, ph, hash.finish());
        if let Some(o) = self.images.get(&key) {
            return *o;
        }
        let obj = if px.iter().all(|p| p >> 24 == 0) {
            None
        } else {
            let gray = px.iter().all(|p| (p >> 16) & 255 == (p >> 8) & 255 && (p >> 8) & 255 == p & 255);
            let color: Vec<u8> = if gray { px.iter().map(|p| *p as u8).collect() } else { px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect() };
            let n = if gray { 1 } else { 3 };
            let size = format!("/Type /XObject /Subtype /Image /Width {pw} /Height {ph} /BitsPerComponent 8");
            let parms = |n: usize| format!("/DecodeParms << /Predictor 15 /Colors {n} /Columns {pw} >>");
            let mask = if px.iter().any(|p| p >> 24 != 255) {
                let alpha: Vec<u8> = px.iter().map(|p| (p >> 24) as u8).collect();
                let id = self.objs.add(stream(&format!("{size} /ColorSpace /DeviceGray {}", parms(1)), &png_rows(&alpha, pw, 1)));
                format!(" /SMask {id} 0 R")
            } else {
                String::new()
            };
            let space = if gray { "/DeviceGray" } else { "/DeviceRGB" };
            Some(self.objs.add(stream(&format!("{size} /ColorSpace {space} {}{mask}", parms(n)), &png_rows(&color, pw * n, n))))
        };
        self.images.insert(key, obj);
        obj
    }

    /// The content stream of a page: fills and pictures, rules, text.
    fn page(&mut self, page: &Page, res: &mut Res) -> String {
        let mut c = String::new();
        let rect = |x: i32, y: i32, w: i32, h: i32| format!("{} {} {} {}", num(x as f64 * PT, 2), num((page.height - y - h) as f64 * PT, 2), num(w as f64 * PT, 2), num(h as f64 * PT, 2));
        for im in &page.images {
            let (x, y, w, h) = im.clip;
            if w <= 0 || h <= 0 {
                continue;
            }
            if im.img.is_none() {
                let part = |shift: u32| num(((im.color >> shift) & 255) as f64 / 255.0, 3);
                let alpha = im.color >> 24;
                if alpha == 0 {
                    continue;
                }
                let fill = format!("{} {} {} rg {} re f", part(16), part(8), part(0), rect(x, y, w, h));
                if alpha < 255 {
                    res.alphas.insert(alpha);
                    let _ = writeln!(c, "q /A{alpha} gs {fill} Q");
                } else {
                    let _ = writeln!(c, "q {fill} Q");
                }
            } else if let Some(id) = self.image(im) {
                res.images.insert(id);
                let _ = writeln!(c, "q {} 0 0 {} {} {} cm /I{id} Do Q", num(w as f64 * PT, 2), num(h as f64 * PT, 2), num(x as f64 * PT, 2), num((page.height - y - h) as f64 * PT, 2));
            }
        }
        for &(x, y, w, h) in &page.rules {
            // at least 2 WPU, one dot at 600 dpi
            Self::ink(&mut c, res, "0 g 0 G");
            let _ = writeln!(c, "{} re f", rect(x, y, w.max(2), h.max(2)));
        }
        for run in &page.runs {
            self.run(&mut c, page.height, run, res);
        }
        c
    }

    /// The font objects of face `i`, once everything drawn with it is known.
    fn font(&mut self, i: usize) -> Option<bool> {
        let f = &self.faces[i];
        let (program, cut) = f.program()?;
        // a cut-down font's name starts with six letters of its own
        let tag: String = if cut {
            let mut v = f.used.keys().fold(i as u64 + 1, |h, &g| h.wrapping_mul(0x100_0000_01B3) ^ g as u64);
            let mut t: String = (0..6).map(|_| {
                let c = (b'A' + (v % 26) as u8) as char;
                v /= 26;
                c
            }).collect();
            t.push('+');
            t
        } else {
            String::new()
        };
        let name = format!("{tag}{}", f.name);
        let by_code: BTreeMap<u16, (i32, char)> = f.used.iter().map(|(&g, &ch)| (f.code(g), (f.width(g), ch))).collect();
        // widths: runs of consecutive codes
        let mut w = String::new();
        let mut last = None;
        for (&code, &(width, _)) in &by_code {
            if last.is_none_or(|l: u16| l.checked_add(1) != Some(code)) {
                if last.is_some() {
                    w.push_str("] ");
                }
                let _ = write!(w, "{code} [");
            } else {
                w.push(' ');
            }
            let _ = write!(w, "{width}");
            last = Some(code);
        }
        if last.is_some() {
            w.push(']');
        }
        let mut map = String::from("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n");
        let pairs: Vec<(&u16, &(i32, char))> = by_code.iter().collect();
        for part in pairs.chunks(100) {
            let _ = writeln!(map, "{} beginbfchar", part.len());
            for (code, (_, ch)) in part {
                let _ = write!(map, "<{code:04X}> <");
                for u in ch.encode_utf16(&mut [0; 2]) {
                    let _ = write!(map, "{u:04X}");
                }
                map.push_str(">\n");
            }
            map.push_str("endbfchar\n");
        }
        map.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
        let flags = 4 + f.fixed as u32 + if f.slant != 0.0 { 64 } else { 0 };
        let b = f.bbox;
        let (ascent, descent, slant, obj, cff) = (f.ascent, f.descent, f.slant, f.obj, f.cff.is_some());
        let file = if cff { self.objs.add(stream("/Subtype /OpenType", &program)) } else { self.objs.add(stream(&format!("/Length1 {}", program.len()), &program)) };
        let desc = self.objs.add(format!(
            "<< /Type /FontDescriptor /FontName /{name} /Flags {flags} /FontBBox [{} {} {} {}] /ItalicAngle {} /Ascent {ascent} /Descent {descent} /CapHeight {ascent} /StemV 80 /{} {file} 0 R >>",
            b[0], b[1], b[2], b[3], num(slant, 2), if cff { "FontFile3" } else { "FontFile2" }
        ));
        let kind = if cff { "/CIDFontType0" } else { "/CIDFontType2 /CIDToGIDMap /Identity" };
        let cid = self.objs.add(format!("<< /Type /Font /Subtype {kind} /BaseFont /{name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {desc} 0 R /DW 1000 /W [{w}] >>"));
        let to_unicode = self.objs.add(stream("", map.as_bytes()));
        self.objs.set(obj, format!("<< /Type /Font /Subtype /Type0 /BaseFont /{name} /Encoding /Identity-H /DescendantFonts [{cid} 0 R] /ToUnicode {to_unicode} 0 R >>"));
        Some(cff)
    }

    fn finish(self, version: &str, root: usize, info: usize) -> Vec<u8> {
        let mut out = format!("%PDF-{version}\n%").into_bytes();
        out.extend([0xE2, 0xE3, 0xCF, 0xD3, b'\n']);
        let mut at = vec![];
        for (i, body) in self.objs.0.iter().enumerate() {
            at.push(out.len());
            out.extend(format!("{} 0 obj\n", i + 1).bytes());
            out.extend(body);
            out.extend(b"\nendobj\n");
        }
        let xref = out.len();
        // the file's id: a digest of its contents
        use sha2::Digest;
        let id: String = sha2::Sha256::digest(&out)[..16].iter().map(|b| format!("{b:02X}")).collect();
        out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", at.len() + 1).bytes());
        for a in &at {
            out.extend(format!("{a:010} 00000 n \n").bytes());
        }
        out.extend(format!("trailer\n<< /Size {} /Root {root} 0 R /Info {info} 0 R /ID [<{id}> <{id}>] >>\nstartxref\n{xref}\n%%EOF\n", at.len() + 1).bytes());
        out
    }
}

/// The pages as a PDF file.
#[cfg_attr(windows, allow(dead_code))]
pub fn write(pages: &[Page], title: &str) -> Vec<u8> {
    write_noting(pages, title).0
}

/// The pages as a PDF file, and what has to be said about it (fonts that
/// had to be replaced because they may not be embedded).
pub fn write_noting(pages: &[Page], title: &str) -> (Vec<u8>, Vec<String>) {
    let mut w = Writer::default();
    let root = w.objs.alloc();
    let tree = w.objs.alloc();
    let mut kids = String::new();
    for page in pages {
        // (Print Job Graphically: the page is one picture)
        let page = &*crate::printx::job_page(page);
        let mut res = Res::default();
        let content = w.page(page, &mut res);
        let content = w.objs.add(stream("", content.as_bytes()));
        let mut r = String::from("/ProcSet [/PDF /Text /ImageB /ImageC]");
        if !res.fonts.is_empty() {
            r.push_str(" /Font <<");
            for &f in &res.fonts {
                if w.faces[f].obj == 0 {
                    w.faces[f].obj = w.objs.alloc();
                }
                let _ = write!(r, " /F{f} {} 0 R", w.faces[f].obj);
            }
            r.push_str(" >>");
        }
        if !res.images.is_empty() {
            r.push_str(" /XObject <<");
            for i in &res.images {
                let _ = write!(r, " /I{i} {i} 0 R");
            }
            r.push_str(" >>");
        }
        if !res.alphas.is_empty() {
            r.push_str(" /ExtGState <<");
            for &a in &res.alphas {
                let id = match w.alphas.get(&a) {
                    Some(id) => *id,
                    None => {
                        let id = w.objs.add(format!("<< /Type /ExtGState /ca {} >>", num(a as f64 / 255.0, 3)));
                        w.alphas.insert(a, id);
                        id
                    }
                };
                let _ = write!(r, " /A{a} {id} 0 R");
            }
            r.push_str(" >>");
        }
        let id = w.objs.add(format!("<< /Type /Page /Parent {tree} 0 R /MediaBox [0 0 {} {}] /Resources << {r} >> /Contents {content} 0 R >>", num(page.width as f64 * PT, 2), num(page.height as f64 * PT, 2)));
        let _ = write!(kids, "{id} 0 R ");
    }
    // FontFile3 /OpenType needs PDF 1.6
    let mut opentype = false;
    for i in 0..w.faces.len() {
        if w.faces[i].obj != 0 {
            match w.font(i) {
                Some(cff) => opentype |= cff,
                // cannot happen for a face that loaded; keep the file valid
                None => {
                    let obj = w.faces[i].obj;
                    w.objs.set(obj, "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>");
                }
            }
        }
    }
    w.objs.set(tree, format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.trim_end(), pages.len()));
    w.objs.set(root, format!("<< /Type /Catalog /Pages {tree} 0 R >>"));
    let maker = text_string("Blue Screen Writer 51");
    let info = w.objs.add(format!("<< /Title {} /Creator {maker} /Producer {maker} >>", text_string(title)));
    let notes = std::mem::take(&mut w.notes);
    (w.finish(if opentype { "1.6" } else { "1.4" }, root, info), notes)
}

/// Write the pages to `path` as PDF; returns the notes of `write_noting`.
pub fn save(path: &Path, pages: &[Page], title: &str) -> Result<Vec<String>, String> {
    if pages.is_empty() {
        return Err("there are no pages".into());
    }
    let name = Path::new(title).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let (pdf, notes) = write_noting(pages, if name.is_empty() { "Untitled" } else { &name });
    std::fs::write(path, pdf).map(|()| notes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Metrics;

    /// `text` in `family` with its real widths, the baseline at `y`.
    fn run(text: &str, family: &str, y: i32) -> Run {
        let m = crate::fonts::TtfMetrics::new();
        let spec = crate::doc::FontSpec { name: family.to_string(), size_cpt: 1200 };
        let text: Vec<char> = text.chars().collect();
        let adv = text.iter().map(|&c| m.width(&spec, 1200, c)).collect();
        Run { x: 1200, y, text, adv, font: family.into(), size_cpt: 1200, attrs: Default::default(), gray: 0, color: 0, els: vec![] }
    }

    fn page(runs: Vec<Run>) -> Page {
        Page { number: 1, width: 10200, height: 13200, runs, ..Default::default() }
    }

    fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
        hay.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|p| p + from)
    }

    fn count(hay: &[u8], needle: &str) -> usize {
        hay.windows(needle.len()).filter(|w| *w == needle.as_bytes()).count()
    }

    /// Check the file's structure: the cross-reference table points at
    /// every object, every reference names an object that exists, every
    /// stream has its length.  Returns the objects' dictionaries and their
    /// streams, unpacked.
    fn check(pdf: &[u8]) -> Vec<(String, Vec<u8>)> {
        use std::io::Read;
        assert!(pdf.starts_with(b"%PDF-1.") && pdf.ends_with(b"%%EOF\n"));
        let sx = (0..pdf.len()).rev().find(|&i| pdf[i..].starts_with(b"startxref\n")).expect("startxref");
        let xref: usize = std::str::from_utf8(&pdf[sx + 10..]).unwrap().lines().next().unwrap().parse().unwrap();
        let table = std::str::from_utf8(&pdf[xref..sx]).unwrap();
        let mut lines = table.lines();
        assert_eq!(lines.next(), Some("xref"));
        let n: usize = lines.next().unwrap().strip_prefix("0 ").unwrap().parse().unwrap();
        assert_eq!(&pdf[xref + table.find("\n0000000000").unwrap() + 1..][..20], b"0000000000 65535 f \n");
        assert_eq!(lines.next(), Some("0000000000 65535 f "));
        let mut objs = vec![];
        for i in 1..n {
            let l = lines.next().expect("an entry for every object");
            assert!(l.len() == 19 && l.ends_with(" 00000 n "), "{l:?}");
            let at: usize = l[..10].parse().unwrap();
            let head = format!("{i} 0 obj\n");
            assert!(pdf[at..].starts_with(head.as_bytes()), "object {i} is not at {at}");
            let body = &pdf[at + head.len()..];
            let end = find(body, b"endobj", 0).unwrap();
            let (dict, data) = match find(body, b"stream\n", 0).filter(|&s| s < end || body[..end].ends_with(b"\nendstream\n")) {
                Some(s) if s < end || find(body, b">>\nstream\n", 0).is_some_and(|d| d < end) => {
                    let dict = String::from_utf8(body[..s].to_vec()).unwrap();
                    let len: usize = dict.split("/Length ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
                    let raw = &body[s + 7..s + 7 + len];
                    assert!(body[s + 7 + len..].starts_with(b"\nendstream\nendobj\n"), "stream length of object {i}");
                    let mut data = vec![];
                    flate2::read::ZlibDecoder::new(raw).read_to_end(&mut data).unwrap();
                    (dict, data)
                }
                _ => (String::from_utf8(body[..end].to_vec()).unwrap(), vec![]),
            };
            assert!(!dict.trim().is_empty(), "object {i} is empty");
            objs.push((dict, data));
        }
        let trailer = lines.collect::<Vec<_>>().join(" ");
        assert!(trailer.contains(&format!("/Size {n}")) && trailer.contains("/Root 1 0 R") && trailer.contains("/Info "), "{trailer}");
        for (dict, _) in objs.iter().chain([&(trailer, vec![])]) {
            let words: Vec<&str> = dict.split(|c: char| c.is_whitespace() || matches!(c, '[' | ']' | '<' | '>')).filter(|w| !w.is_empty()).collect();
            for w in words.windows(3).filter(|w| w[1] == "0" && w[2] == "R") {
                let id: usize = w[0].parse().unwrap();
                assert!((1..n).contains(&id), "reference to a missing object {id}");
            }
        }
        objs
    }

    /// The text read back from the file.
    fn text_of(pdf: &[u8]) -> String {
        let doc = crate::fmt_pdf::read(pdf).unwrap();
        doc.els.iter().filter_map(|e| if let crate::doc::El::Ch(c) = e { Some(*c) } else { None }).collect()
    }

    fn contents(objs: &[(String, Vec<u8>)]) -> String {
        objs.iter().filter(|o| o.1.windows(3).any(|w| w == b" TJ" || w == b"re " || w == b" Do")).map(|o| String::from_utf8_lossy(&o.1).into_owned()).collect()
    }

    #[test]
    fn structure_is_valid() {
        let mut a = page(vec![run("First page", "Courier New", 1400)]);
        a.rules.push((1200, 1500, 6000, 12));
        a.images.push(crate::raster::Placed::solid(1200, 2000, 2400, 1200, 0x40000000));
        let mut b = page(vec![run("Second page", "Times New Roman", 1400)]);
        (b.width, b.height) = (13200, 10200);
        let c = Page { number: 3, width: 9921, height: 14031, ..Default::default() };
        let pdf = write(&[a, b, c], "A (test) \u{e9}");
        let objs = check(&pdf);
        let all: String = objs.iter().map(|o| o.0.as_str()).collect();
        assert!(all.contains("/MediaBox [0 0 612 792]") && all.contains("/MediaBox [0 0 792 612]") && all.contains("/MediaBox [0 0 595.26 841.86]"), "{all}");
        assert!(all.contains("/Count 3") && all.contains("/Title <FEFF0041002000280074006500730074002900200000E9>".replace("0000E9", "00E9").as_str()));
        assert!(all.contains("/Creator (Blue Screen Writer 51)") && all.contains("/ca 0.251"));
        let c = contents(&objs);
        assert!(c.contains("72 701.28 360 0.72 re f") && c.contains("/A64 gs 0 0 0 rg 72 600 144 72 re f"), "{c}");
        // no pages: still a file
        check(&write(&[], ""));
        assert_eq!(text_string("a(b)\\"), "(a\\(b\\)\\\\)");
    }

    #[test]
    fn text_can_be_read_back() {
        let mut lines = vec!["Hello, World! 0123456789", "Gr\u{f6}\u{df}e caf\u{e9} na\u{ef}ve \u{c5}ngstr\u{f6}m", "\u{41f}\u{440}\u{438}\u{432}\u{435}\u{442} \u{43c}\u{438}\u{440}"].into_iter().map(String::from).collect::<Vec<_>>();
        let cjk = crate::cjk::fallback_family('\u{6f22}', false);
        if cjk.is_some() {
            lines.push("\u{6f22}\u{5b57}".into());
        }
        for family in ["Courier New", "Times New Roman", "Arial"] {
            let runs = lines.iter().enumerate().map(|(i, l)| run(l, family, 1400 + i as i32 * 200)).collect();
            let pdf = write(&[page(runs)], "Text");
            check(&pdf);
            let text = text_of(&pdf);
            for l in &lines {
                assert!(text.contains(l.as_str()), "{family}: {l} not in {text}");
            }
        }
    }

    /// A page of text with its fonts stays small: only the glyphs used
    /// are in the file.
    #[test]
    fn fonts_are_cut_down() {
        let line = "The quick brown fox jumps over the lazy dog, 1234567890 times.";
        let runs = (0..54).map(|i| run(line, if i % 2 == 0 { "Courier New" } else { "Times New Roman" }, 1400 + i * 200)).collect();
        let pdf = write(&[page(runs)], "Size");
        let objs = check(&pdf);
        assert!(pdf.len() < 150_000, "{} bytes", pdf.len());
        let all: String = objs.iter().map(|o| o.0.as_str()).collect();
        assert!(all.contains("/FontFile2") && all.contains("/CIDFontType2") && all.contains("/ToUnicode") && all.contains("/Identity-H"), "{all}");
        // a subset's name: six letters and a plus sign
        let name = all.split("/FontName /").nth(1).unwrap();
        assert!(name.as_bytes()[6] == b'+' && name[..6].bytes().all(|b| b.is_ascii_uppercase()), "{name}");
        // the embedded program is a font file that parses, with what was drawn
        let program = &objs.iter().find(|o| o.0.contains("/Length1")).unwrap().1;
        assert_eq!(checksum(program), 0xB1B0_AFBA);
        assert!(Glyf::of(&Sfnt::open(program, 0).unwrap()).is_some());
    }

    /// Cutting a font down keeps the parts of composite glyphs, the glyph
    /// numbers and the shapes.
    #[test]
    fn subsets_keep_the_parts_of_composites() {
        let data = crate::pagerender::FALLBACK;
        let whole = fontdue::Font::from_bytes(data, fontdue::FontSettings::default()).unwrap();
        let f = Sfnt::open(data, 0).unwrap();
        let g = Glyf::of(&f).unwrap();
        let e = whole.lookup_glyph_index('\u{e9}');
        let parts = g.parts(e as usize);
        assert!(parts.len() >= 2, "\u{e9} is a composite in this font");
        let used = BTreeSet::from([e, whole.lookup_glyph_index('A')]);
        let cut = subset(&f, Some(&used)).unwrap();
        assert!(cut.len() < data.len() / 20, "{} of {}", cut.len(), data.len());
        assert_eq!(checksum(&cut), 0xB1B0_AFBA);
        let cf = Sfnt::open(&cut, 0).unwrap();
        for t in &cf.tables {
            let at = t.1.as_ptr() as usize - cut.as_ptr() as usize;
            let dir = (0..cf.tables.len()).map(|i| 12 + i * 16).find(|&r| cut[r..r + 4] == t.0).unwrap();
            assert_eq!(u32at(&cut, dir + 8), Some(at as u32));
            if &t.0 != b"head" {
                assert_eq!(u32at(&cut, dir + 4), Some(checksum(t.1)), "{:?}", t.0);
            }
        }
        let cg = Glyf::of(&cf).unwrap();
        assert_eq!(cg.n, e.max(whole.lookup_glyph_index('A')) as usize + 1);
        for k in parts.iter().copied().chain([e, 0]) {
            assert!(!cg.glyph(k as usize).is_empty() && cg.glyph(k as usize) == g.glyph(k as usize), "glyph {k}");
        }
        let unused = (1..cg.n as u16).find(|k| !used.contains(k) && !parts.contains(k) && !g.glyph(*k as usize).is_empty()).unwrap();
        assert!(cg.glyph(unused as usize).is_empty());
        // the same picture of the letter from both
        // (fontdue only loads glyphs that characters map to)
        let mut tables: Vec<_> = cf.tables.iter().map(|t| (t.0, t.1.to_vec())).collect();
        tables.push((*b"cmap", f.table(b"cmap").unwrap().to_vec()));
        if let Ok(small) = fontdue::Font::from_bytes(build_sfnt(0x0001_0000, tables), fontdue::FontSettings::default()) {
            assert!(!small.rasterize_indexed(e, 40.0).1.is_empty());
            assert_eq!(small.rasterize_indexed(e, 40.0).1, whole.rasterize_indexed(e, 40.0).1);
            assert_eq!(small.metrics_indexed(e, 40.0).advance_width, whole.metrics_indexed(e, 40.0).advance_width);
        }
        // all glyphs kept: every outline is there
        let all = subset(&f, None).unwrap();
        let ag = Glyf::of(&Sfnt::open(&all, 0).unwrap()).unwrap();
        assert!(ag.n == g.n && (0..g.n).all(|k| ag.glyph(k) == g.glyph(k)));
        // damaged files must not panic
        for n in (0..data.len().min(4000)).step_by(7) {
            if let Some(f) = Sfnt::open(&data[..n], 0) {
                let _ = subset(&f, Some(&used));
            }
            let _ = Face::load(data[..n].to_vec(), 0);
        }
    }

    /// A font a test can write this text with: one of the system's ordinary
    /// fonts (not a hidden one, whose name starts with a period) that has
    /// every character.
    fn has_all(family: &str, text: &str) -> bool {
        !family.starts_with('.') && text.chars().all(|c| c == ' ' || crate::fonts::has_glyph(family, c))
    }

    /// Faces of font collections (.ttc) are embedded as fonts of their own.
    #[test]
    fn collection_fonts() {
        let faces: Vec<_> = crate::fonts::installed().iter().filter(|f| f.index > 0 && f.path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ttc")) && has_all(&f.family, "Collection 123")).take(3).collect();
        for face in faces {
            let pdf = write(&[page(vec![run("Collection 123", &face.family, 1400)])], "ttc");
            let objs = check(&pdf);
            assert!(text_of(&pdf).contains("Collection 123"), "{}", face.family);
            assert!(pdf.len() < 400_000, "{}: {} bytes", face.family, pdf.len());
            if let Some(o) = objs.iter().find(|o| o.0.contains("/Length1")) {
                assert!(!o.1.starts_with(b"ttcf") && Sfnt::open(&o.1, 0).is_some());
            }
        }
    }

    /// OpenType fonts with PostScript outlines: the outlines not used are
    /// emptied.
    #[test]
    fn postscript_outline_fonts() {
        let Some(face) = crate::fonts::installed().iter().find(|f| {
            f.path.extension().is_some_and(|e| e.eq_ignore_ascii_case("otf")) && has_all(&f.family, "OpenType caf\u{e9}") && std::fs::read(&f.path).ok().and_then(|d| Face::load(d, f.index).ok()).is_some_and(|f| f.cff.is_some())
        }) else {
            return;
        };
        let (pdf, notes) = write_noting(&[page(vec![run("OpenType caf\u{e9}", &face.family, 1400)])], "otf");
        let objs = check(&pdf);
        assert!(notes.is_empty(), "{notes:?}");
        assert!(pdf.starts_with(b"%PDF-1.6") && objs.iter().any(|o| o.0.contains("/Subtype /OpenType") && o.1.starts_with(b"OTTO")));
        assert!(objs.iter().any(|o| o.0.contains("/CIDFontType0 ")) && text_of(&pdf).contains("OpenType caf\u{e9}"));
        // the glyphs drawn are as they were, the others end at once
        let face = crate::fonts::find_face(&face.family, false, false).unwrap();
        let whole = std::fs::read(&face.path).unwrap();
        let (a, b) = (Sfnt::open(&whole, face.index).unwrap().table(b"CFF ").unwrap(), Sfnt::open(&objs.iter().find(|o| o.1.starts_with(b"OTTO")).unwrap().1, 0).unwrap().table(b"CFF ").unwrap());
        let font = crate::fonts::load_font(whole.clone(), face.index).unwrap();
        let at = cff_top(a).unwrap().2;
        assert_eq!((a.len(), cff_top(b).unwrap().2), (b.len(), at));
        let (o, z) = (font.lookup_glyph_index('O'), font.lookup_glyph_index('Z'));
        assert_eq!(a[cff_index(a, at, o as usize).unwrap()], b[cff_index(b, at, o as usize).unwrap()]);
        assert_eq!(a[cff_index(a, at, 0).unwrap()], b[cff_index(b, at, 0).unwrap()]);
        let blank = &b[cff_index(b, at, z as usize).unwrap()];
        assert!(blank[0] == 14 && blank[1..].iter().all(|&x| x == 0) && a[cff_index(a, at, z as usize).unwrap()] != *blank);
        // (how small depends on the font: emptied outlines pack well, the rest stays)
        assert!(pdf.len() < 80_000 || pdf.len() < whole.len() * 3 / 4, "{} bytes of {}", pdf.len(), whole.len());
    }

    #[test]
    fn character_ids_of_cff_fonts() {
        // header, empty Name INDEX, Top DICT INDEX with one dictionary
        let cff = |top: &[u8], rest: &[u8]| {
            let mut b = vec![1, 0, 4, 1, 0, 0, 0, 1, 1, 1, top.len() as u8 + 1];
            b.extend(top);
            b.extend(rest);
            b
        };
        // name-keyed: the glyph numbers
        assert_eq!(cff_cids(&cff(&[28, 0, 20, 15], &[]), 4), Some(None));
        // CID-keyed (ROS), charset format 2 at offset 20: 5..=7
        let top = [139, 140, 139, 12, 30, 28, 0, 20, 15];
        assert_eq!(cff_cids(&cff(&top, &[2, 0, 5, 0, 2]), 4), Some(Some(vec![0, 5, 6, 7])));
        // format 0, and the identity
        assert_eq!(cff_cids(&cff(&top, &[0, 0, 9, 0, 3, 0, 4]), 4), Some(Some(vec![0, 9, 3, 4])));
        assert_eq!(cff_cids(&cff(&top, &[1, 0, 1, 2]), 4), Some(None));
        // cut short, or not version 1
        assert_eq!(cff_cids(&cff(&top, &[2, 0]), 4), None);
        assert_eq!(cff_cids(&[2, 0, 4, 1], 4), None);
    }

    /// Fonts whose licence forbids embedding are not embedded.
    #[test]
    fn restricted_fonts_are_refused() {
        let mut data = crate::pagerender::FALLBACK.to_vec();
        assert!(Face::load(data.clone(), 0).is_ok());
        let at = {
            let f = Sfnt::open(&data, 0).unwrap();
            f.table(b"OS/2").unwrap().as_ptr() as usize - data.as_ptr() as usize
        };
        for (fs, want) in [(2u16, Some(Why::Restricted)), (0x200, Some(Why::Restricted)), (4, None), (8, None), (6, None), (0x100, None)] {
            data[at + 8..at + 10].copy_from_slice(&fs.to_be_bytes());
            let got = Face::load(data.clone(), 0);
            assert_eq!(got.as_ref().err().copied(), want, "fsType {fs}");
            assert!(got.is_ok_and(|f| f.whole == (fs == 0x100)) || want.is_some());
        }
        assert_eq!(Face::load(b"not a font".to_vec(), 0).err(), Some(Why::Unusable));
    }

    #[test]
    fn attributes_are_drawn() {
        let mut r = run("Under strike", "Courier New", 1400);
        r.attrs.set(Attr::DblUnderline, true);
        r.attrs.set(Attr::Strikeout, true);
        r.attrs.set(Attr::Redline, true);
        let mut caps = run("Small Caps", "Courier New", 1800);
        caps.attrs.set(Attr::SmallCaps, true);
        let mut gray = run("Watermark", "Courier New", 2200);
        gray.gray = crate::page::WATERMARK_GRAY;
        let pdf = write(&[page(vec![r, caps, gray])], "Attributes");
        let objs = check(&pdf);
        let c = contents(&objs);
        // red ink, three bars the width of the run (12 characters of 7.2 points)
        assert!(c.contains("0.753 0 0 rg") && c.contains("0.749 g"), "{c}");
        assert_eq!(c.matches(" 86.4 0.6 re f").count() + c.matches(" 86.4 0.59 re f").count() + c.matches(" 86.4 0.88 re f").count(), 3, "{c}");
        // small capitals: capitals, the lower-case ones at 80 %
        assert!(c.contains(" 12 Tf") && c.contains(" 9.6 Tf"), "{c}");
        assert!(text_of(&pdf).contains("SMALL CAPS"));
    }

    /// A family without a bold or italic face gets thickened and slanted
    /// outlines.
    #[test]
    fn synthetic_bold_and_italic() {
        let faces = crate::fonts::installed();
        let single = faces.iter().find(|f| f.style.eq_ignore_ascii_case("Regular") && faces.iter().filter(|o| o.family.eq_ignore_ascii_case(&f.family)).count() == 1 && std::fs::read(&f.path).ok().and_then(|d| Face::load(d, f.index).ok()).is_some_and(|l| l.font.lookup_glyph_index('A') != 0));
        if single.is_none() && !faces.is_empty() {
            return;
        }
        // (no fonts installed at all: the program's own, which is regular)
        let family = single.map_or("Courier New", |f| f.family.as_str());
        let mut r = run("ABC", family, 1400);
        r.attrs.set(Attr::Bold, true);
        r.attrs.set(Attr::Italic, true);
        let plain = run("ABC", family, 1800);
        let pdf = write(&[page(vec![r, plain])], "Synthetic");
        let c = contents(&check(&pdf));
        assert!(c.contains("1 0 0.2 1 72 708 Tm\n2 Tr 0.36 w\n") && c.contains("0 Tr\nET") && c.contains("1 0 0 1 72 684 Tm\n[<"), "{family}: {c}");
        // a family with real faces is not touched
        if crate::fonts::find_face("Courier New", true, true).is_some_and(|f| f.style.to_lowercase().contains("bold")) {
            let mut r = run("ABC", "Courier New", 1400);
            r.attrs.set(Attr::Bold, true);
            let c = contents(&check(&write(&[page(vec![r])], "Real")));
            assert!(!c.contains("2 Tr") && c.contains("1 0 0 1 72 708 Tm"), "{c}");
        }
    }

    /// Characters the font lacks come from another font; justified text
    /// keeps the layout's positions.
    #[test]
    fn missing_glyphs_and_positions() {
        let mut r = run("a\u{2603}b", "Courier New", 1400);
        r.adv = vec![300, 300, 300];
        let pdf = write(&[page(vec![r])], "Other");
        let objs = check(&pdf);
        let c = contents(&objs);
        if crate::fonts::find_face("Courier New", false, false).is_some_and(|f| f.family == "Courier New") && !crate::fonts::has_glyph("Courier New", '\u{2603}') {
            // the snowman from another font, at its place; then back
            assert!(c.contains(" 90 708 Tm") && c.contains(" 108 708 Tm"), "{c}");
            assert!(objs.iter().filter(|o| o.0.contains("/Type0")).count() == 2);
        }
        // wider than the font's own widths: the pen is moved between glyphs
        // (the figures are those of Courier New)
        if !crate::fonts::find_face("Courier New", false, false).is_some_and(|f| f.family == "Courier New") {
            return;
        }
        let mut r = run("abc", "Courier New", 1400);
        r.adv = vec![150, 150, 150];
        let c = contents(&check(&write(&[page(vec![r])], "Spaced")));
        assert!(c.contains("> -150 <") && c.matches("> -150 <").count() == 2, "{c}");
    }

    fn unfilter(data: &[u8], row: usize, bpp: usize) -> Vec<u8> {
        let mut out: Vec<u8> = vec![];
        for (r, line) in data.chunks_exact(row + 1).enumerate() {
            for i in 0..row {
                let a = if i >= bpp { out[r * row + i - bpp] as i32 } else { 0 };
                let b = if r > 0 { out[(r - 1) * row + i] as i32 } else { 0 };
                let c = if r > 0 && i >= bpp { out[(r - 1) * row + i - bpp] as i32 } else { 0 };
                let (pa, pb, pc) = ((b - c).abs(), (a - c).abs(), (a + b - 2 * c).abs());
                let p = match line[0] {
                    0 => 0,
                    1 => a,
                    2 => b,
                    3 => (a + b) / 2,
                    _ => if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c },
                };
                out.push(line[i + 1].wrapping_add(p as u8));
            }
        }
        out
    }

    #[test]
    fn pictures() {
        // a picture with a transparent corner, on two pages
        let mut img = crate::raster::Raster::new(40, 30, 0xFF2040C0);
        for (i, p) in img.px.iter_mut().enumerate() {
            *p = if i % 40 < 10 && i / 40 < 10 { 0 } else { 0xFF000000 | ((i % 40) as u32 * 6) << 16 | ((i / 40) as u32 * 8) << 8 | 0x80 };
        }
        let placed = crate::raster::Placed { clip: (1200, 1200, 2400, 1800), img: Some(std::sync::Arc::new(img)), color: 0, dst: (1200, 1200, 2400, 1800), rot: 0, mirror: false, invert: false, bw: false };
        let mut a = page(vec![]);
        a.images.push(placed.clone());
        let mut b = page(vec![]);
        b.images.push(placed.clone());
        b.images.push(crate::raster::Placed { img: Some(std::sync::Arc::new(crate::raster::Raster::new(8, 8, 0xFF808080))), ..placed.clone() });
        let pdf = write(&[a, b], "Pictures");
        let objs = check(&pdf);
        let images: Vec<_> = objs.iter().filter(|o| o.0.contains("/Subtype /Image")).collect();
        // colour picture + its mask, stored once; the gray one
        assert_eq!(images.len(), 3, "{:?}", images.iter().map(|o| &o.0).collect::<Vec<_>>());
        let rgb = images.iter().find(|o| o.0.contains("/DeviceRGB")).unwrap();
        assert!(rgb.0.contains("/Width 600 /Height 450") && rgb.0.contains("/SMask") && rgb.0.contains("/Predictor 15 /Colors 3 /Columns 600"));
        let px = unfilter(&rgb.1, 1800, 3);
        let want = placed.compose(600, 450);
        assert!(px.chunks(3).zip(&want).all(|(p, w)| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 == w & 0xFFFFFF));
        let mask = images.iter().find(|o| o.0.contains("/DeviceGray") && o.1.len() == 450 * 601 && !o.0.contains("/SMask")).unwrap();
        assert!(unfilter(&mask.1, 600, 1).iter().zip(&want).all(|(a, w)| *a as u32 == w >> 24));
        let c = contents(&objs);
        assert_eq!(c.matches("q 144 0 0 108 72 612 cm /I").count(), 3, "{c}");
        assert_eq!(count(&pdf, "/XObject <<"), 2);
        // the filters give the bytes back
        let data: Vec<u8> = (0..600u32).map(|i| (i * i / 7 + i % 13) as u8).collect();
        for (row, bpp) in [(60, 3), (100, 1), (600, 3)] {
            assert_eq!(unfilter(&png_rows(&data, row, bpp), row, bpp), data);
        }
    }
}
