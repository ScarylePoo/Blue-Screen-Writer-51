//! Small capitals ([SM CAP]) as they are drawn, measured and printed: the
//! font's own small capitals where it has them (the OpenType feature
//! `smcp`: Times New Roman, Cambria, Georgia, EB Garamond …), else the
//! capitals at 4/5 of the size.  Capitals, digits and signs stay as they
//! are.  Every way out (View Document and Page Mode, the PDF writer,
//! Windows and Mac printing) and the line breaks ask `form`, so the room of
//! a letter is that of what is drawn there.

use std::collections::HashMap;

/// The size of the capitals that stand for small ones.
pub const SHRINK: f64 = 0.8;

/// How a character in small capitals is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Form {
    /// As it is.
    Plain,
    /// This glyph of the font, at the full size.
    Glyph(u16),
    /// Capitals at 4/5 of the size, each with the place where it starts
    /// (parts of the room of the letter): `ß` is two of them.
    Shrunk(Vec<(char, f64)>),
}

/// Letters that are small capitals already (phonetic letters).
fn is_small_capital(ch: char) -> bool {
    matches!(ch, 'ɢ' | 'ɪ' | 'ɴ' | 'ɶ' | 'ʀ' | 'ʁ' | 'ʏ' | 'ʙ' | 'ʛ' | 'ʜ' | 'ʟ' | '\u{1D00}'..='\u{1D2B}' | '\u{1D7B}' | '\u{1D7E}' | '\u{A730}' | '\u{A731}' | '\u{A776}' | '\u{A7AF}' | '\u{A7FA}')
}

/// The form of `ch` in a font: `own` its small capital there, `adv` the
/// width of a character the font has.
pub fn form(ch: char, own: Option<u16>, adv: &dyn Fn(char) -> Option<f32>) -> Form {
    if !ch.is_lowercase() || is_small_capital(ch) {
        return Form::Plain;
    }
    if let Some(g) = own {
        return Form::Glyph(g);
    }
    let up: Vec<char> = ch.to_uppercase().collect();
    let widths: Option<Vec<f32>> = up.iter().map(|&u| adv(u)).collect();
    if up == [ch] || (widths.is_none() && adv(ch).is_some()) {
        return Form::Plain;
    }
    let widths = widths.unwrap_or_else(|| vec![1.0; up.len()]);
    let sum = widths.iter().sum::<f32>().max(1e-6) as f64;
    let mut at = 0.0;
    Form::Shrunk(up.into_iter().zip(widths).map(|(u, w)| {
        let from = at;
        at += w as f64 / sum;
        (u, from)
    }).collect())
}

fn be16(b: &[u8], o: usize) -> Option<usize> {
    Some(u16::from_be_bytes([*b.get(o)?, *b.get(o + 1)?]) as usize)
}

fn be32(b: &[u8], o: usize) -> Option<usize> {
    Some(u32::from_be_bytes([*b.get(o)?, *b.get(o + 1)?, *b.get(o + 2)?, *b.get(o + 3)?]) as usize)
}

/// The glyph of the small capital for the glyph of each small letter, from
/// a `GSUB` table: the single substitutions of the feature `smcp`, as they
/// stand for no language in particular (in Turkish the i is another one).
pub fn substitutions(gsub: &[u8]) -> HashMap<u16, u16> {
    let mut map = HashMap::new();
    let _ = read(gsub, &mut map);
    map
}

fn read(t: &[u8], map: &mut HashMap<u16, u16>) -> Option<()> {
    let (scripts, features, lookups) = (be16(t, 4)?, be16(t, 6)?, be16(t, 8)?);
    for want in [b"latn", b"DFLT", b"cyrl", b"grek"] {
        let Some(rec) = (0..be16(t, scripts)?).map(|i| scripts + 2 + i * 6).find(|&r| t.get(r..r + 4) == Some(want)) else { continue };
        let script = scripts + be16(t, rec + 4)?;
        let lang = match be16(t, script)? {
            0 => continue,
            o => script + o,
        };
        let mut used = vec![];
        for i in 0..be16(t, lang + 4)? {
            let f = features + 2 + be16(t, lang + 6 + i * 2)? * 6;
            if t.get(f..f + 4) == Some(b"smcp") {
                let f = features + be16(t, f + 4)?;
                used.extend((0..be16(t, f + 2)?).filter_map(|k| be16(t, f + 4 + k * 2)));
            }
        }
        used.sort();
        used.dedup();
        for l in used {
            let Some(l) = be16(t, lookups + 2 + l * 2).map(|o| lookups + o) else { continue };
            let kind = be16(t, l)?;
            for i in 0..be16(t, l + 4)? {
                let mut s = l + be16(t, l + 6 + i * 2)?;
                let mut kind = kind;
                // (7: the table is elsewhere, with a wide offset)
                if kind == 7 {
                    kind = be16(t, s + 2)?;
                    s += be32(t, s + 4)?;
                }
                if kind == 1 {
                    let _ = single(t, s, map);
                }
            }
        }
    }
    Some(())
}

/// A table of single substitutions at `s`; a glyph an earlier one replaces
/// keeps that.
fn single(t: &[u8], s: usize, map: &mut HashMap<u16, u16>) -> Option<()> {
    let format = be16(t, s)?;
    let cover = s + be16(t, s + 2)?;
    let covered: Vec<u16> = match be16(t, cover)? {
        1 => (0..be16(t, cover + 2)?).filter_map(|i| be16(t, cover + 4 + i * 2)).map(|g| g as u16).collect(),
        2 => (0..be16(t, cover + 2)?).filter_map(|i| Some(be16(t, cover + 4 + i * 6)? as u16..=be16(t, cover + 6 + i * 6)? as u16)).flatten().take(65536).collect(),
        _ => return None,
    };
    for (k, g) in covered.into_iter().enumerate() {
        let to = match format {
            1 => g.wrapping_add(be16(t, s + 4)? as u16),
            2 if k < be16(t, s + 4)? => be16(t, s + 6 + k * 2)? as u16,
            _ => break,
        };
        if to != 0 {
            map.entry(g).or_insert(to);
        }
    }
    Some(())
}

/// The small capitals of one face: which glyphs they are, and a font of
/// their outlines alone (fontdue loads only glyphs it finds from a
/// character, or part of those of `GSUB`: here each has one of its own).
#[derive(Default)]
pub struct Caps {
    pub glyphs: HashMap<u16, u16>,
    pub font: Option<fontdue::Font>,
}

impl Caps {
    pub fn load(data: &[u8], index: u32) -> Caps {
        let Some(f) = crate::pdfw::Sfnt::open(data, index) else { return Caps::default() };
        let mut glyphs = f.table(b"GSUB").map(substitutions).unwrap_or_default();
        let count = f.table(b"maxp").and_then(|t| be16(t, 4)).unwrap_or(0);
        glyphs.retain(|_, g| (*g as usize) < count);
        if glyphs.is_empty() {
            return Caps::default();
        }
        let mut ids: Vec<u16> = glyphs.values().copied().collect();
        ids.sort();
        ids.dedup();
        // the character map: U+F0000 and the number of the glyph
        let mut cmap = vec![0, 0, 0, 1, 0, 3, 0, 10, 0, 0, 0, 12, 0, 12, 0, 0];
        for v in [16 + ids.len() as u32 * 12, 0, ids.len() as u32] {
            cmap.extend(v.to_be_bytes());
        }
        for &g in &ids {
            for v in [0xF0000 + g as u32, 0xF0000 + g as u32, g as u32] {
                cmap.extend(v.to_be_bytes());
            }
        }
        let keep = [b"head", b"hhea", b"hmtx", b"maxp", b"glyf", b"loca", b"CFF "];
        let mut tables: Vec<_> = f.tables.iter().filter(|t| keep.contains(&&t.0)).map(|t| (t.0, t.1.to_vec())).collect();
        tables.push((*b"cmap", cmap));
        let version = if f.table(b"CFF ").is_some() { 0x4F54_544F } else { 0x0001_0000 };
        let font = fontdue::Font::from_bytes(crate::pdfw::build_sfnt(version, tables), fontdue::FontSettings::default()).ok();
        match font {
            Some(_) => Caps { glyphs, font },
            None => Caps::default(),
        }
    }
}
