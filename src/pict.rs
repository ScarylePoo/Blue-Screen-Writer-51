//! Picture files of the DOS years for graphics boxes.  The program keeps
//! PNG, JPEG, BMP, GIF and WPG pictures as they are; every other format is
//! decoded here once, when the file is put into a box, and stored as PNG:
//!
//! * bitmaps: PCX, TIFF (`pict_tiff.rs`), TGA, MacPaint, GEM IMG;
//! * drawings, rasterised (`pictvec.rs`): CGM, WMF, HPGL, DXF;
//! * EPS: the preview picture in the file (PostScript is not interpreted).

use crate::raster::Raster;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pcx,
    Tiff,
    Tga,
    MacPaint,
    GemImg,
    Cgm,
    Wmf,
    Eps,
    Hpgl,
    Dxf,
}

fn u16le(b: &[u8], o: usize) -> usize {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize).unwrap_or(0)
}
fn u16be(b: &[u8], o: usize) -> usize {
    b.get(o..o + 2).map(|s| u16::from_be_bytes([s[0], s[1]]) as usize).unwrap_or(0)
}

/// Largest picture decoded (pixels).
pub const MAX_PIXELS: usize = 48 << 20;

/// By content; formats without a signature also need their extension.
pub fn sniff(name: &str, b: &[u8]) -> Option<Kind> {
    let ext = name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    let ext = ext.as_str();
    if b.len() < 8 {
        return None;
    }
    if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        return Some(Kind::Tiff);
    }
    if b.starts_with(&[0xC5, 0xD0, 0xD3, 0xC6]) || (b.starts_with(b"%!PS") && b[..b.len().min(64)].windows(4).any(|w| w == b"EPSF")) {
        return Some(Kind::Eps);
    }
    if b.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]) || (matches!(u16le(b, 0), 1 | 2) && u16le(b, 2) == 9 && matches!(u16le(b, 4), 0x0100 | 0x0300)) {
        return Some(Kind::Wmf);
    }
    if b[0] == 0x0A && b[1] <= 5 && b[2] <= 1 && matches!(b[3], 1 | 2 | 4 | 8) && b.len() > 128 && matches!(b.get(65), Some(1..=4)) {
        return Some(Kind::Pcx);
    }
    // BEGIN METAFILE: class 0, element 1
    if b[0] == 0x00 && b[1] & 0xE0 == 0x20 && matches!(ext, "cgm" | "") {
        return Some(Kind::Cgm);
    }
    let tga_tail = b.len() > 26 && &b[b.len() - 18..b.len() - 2] == b"TRUEVISION-XFILE";
    if (tga_tail || matches!(ext, "tga" | "vda" | "icb" | "vst")) && b.len() >= 18 && b[1] <= 1 && matches!(b[2], 1 | 2 | 3 | 9 | 10 | 11) && matches!(b[16], 8 | 15 | 16 | 24 | 32) {
        return Some(Kind::Tga);
    }
    match ext {
        "mac" | "pnt" | "pntg" if b.len() > 512 => Some(Kind::MacPaint),
        "img" | "gem" if u16be(b, 0) == 1 && (8..=64).contains(&u16be(b, 2)) && u16be(b, 4) >= 1 => Some(Kind::GemImg),
        "hpg" | "hpgl" | "plt" | "hgl" | "hp" => Some(Kind::Hpgl),
        "dxf" if !b.starts_with(b"AutoCAD Binary DXF") => Some(Kind::Dxf),
        "eps" | "epsf" | "epi" if b.starts_with(b"%!") => Some(Kind::Eps),
        _ => None,
    }
}

/// A picture format that is known and not read (its name): the enhanced
/// metafile of 32-bit Windows.  Such a file is no text either.
pub fn unread(b: &[u8]) -> Option<&'static str> {
    (b.len() >= 88 && b[..4] == [1, 0, 0, 0] && &b[40..44] == b" EMF").then_some("EMF")
}

pub fn decode(name: &str, b: &[u8]) -> Option<Raster> {
    let r = match sniff(name, b)? {
        Kind::Pcx => pcx(b),
        Kind::Tiff => crate::pict_tiff::decode(b),
        Kind::Tga => tga(b),
        Kind::MacPaint => macpaint(b),
        Kind::GemImg => gem_img(b),
        Kind::Cgm => crate::pictvec::cgm(b),
        Kind::Wmf => crate::pictvec::wmf(b),
        Kind::Eps => crate::pictvec::eps(name, b),
        Kind::Hpgl => crate::pictvec::hpgl(b),
        Kind::Dxf => crate::pictvec::dxf(b),
    }?;
    (r.w > 0 && r.h > 0 && r.px.len() == r.w * r.h).then_some(r)
}

/// A picture file for a graphics box: formats the program keeps come back
/// unchanged, the formats of this module as PNG.  `None`: not a picture.
pub fn import(name: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    if crate::raster::sniff(bytes).is_some() && crate::raster::decode(bytes).is_some() {
        return Some(bytes.to_vec());
    }
    crate::raster::to_png(&decode(name, bytes)?)
}

pub fn rgb(r: u8, g: u8, b: u8) -> u32 {
    0xFF00_0000 | (r as u32) << 16 | (g as u32) << 8 | b as u32
}

/// PackBits (TIFF, MacPaint): `n` 0…127 = n+1 literal bytes, 129…255 =
/// the next byte 257−n times, 128 = nothing.
pub fn unpackbits(d: &[u8], limit: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(limit.min(1 << 24));
    let mut i = 0;
    while i < d.len() && out.len() < limit {
        let n = d[i];
        i += 1;
        if n < 128 {
            let e = (i + n as usize + 1).min(d.len());
            out.extend_from_slice(&d[i..e]);
            i = e;
        } else if n > 128 {
            let Some(&v) = d.get(i) else { break };
            i += 1;
            out.resize(out.len() + 257 - n as usize, v);
        }
    }
    out.truncate(limit);
    out
}

// ================================================================ PCX

const EGA16: [u32; 16] = [0x000000, 0x0000AA, 0x00AA00, 0x00AAAA, 0xAA0000, 0xAA00AA, 0xAA5500, 0xAAAAAA, 0x555555, 0x5555FF, 0x55FF55, 0x55FFFF, 0xFF5555, 0xFF55FF, 0xFFFF55, 0xFFFFFF];

/// PC Paintbrush: a 128-byte header, run-length coded scan lines of
/// `planes × bytes per line`, and for 256 colours a palette at the end.
fn pcx(b: &[u8]) -> Option<Raster> {
    let (ver, rle, bpp) = (b[1], b[2] == 1, b[3] as usize);
    let w = (u16le(b, 8) + 1).checked_sub(u16le(b, 4))?;
    let h = (u16le(b, 10) + 1).checked_sub(u16le(b, 6))?;
    let (planes, bpl) = (b[65] as usize, u16le(b, 66));
    if w == 0 || h == 0 || bpl == 0 || w * h > MAX_PIXELS || bpl * 8 < w * bpp {
        return None;
    }
    let line = planes * bpl;
    let total = line * h;
    if total > MAX_PIXELS * 4 {
        return None;
    }
    let mut data = Vec::with_capacity(total);
    let src = &b[128..];
    if rle {
        let mut i = 0;
        while i < src.len() && data.len() < total {
            let c = src[i];
            i += 1;
            if c & 0xC0 == 0xC0 {
                let Some(&v) = src.get(i) else { break };
                i += 1;
                data.resize(data.len() + (c & 0x3F) as usize, v);
            } else {
                data.push(c);
            }
        }
    } else {
        data.extend_from_slice(&src[..total.min(src.len())]);
    }
    data.resize(total, 0);
    // palettes: the 16 colours of the header, or 256 at the end of the file
    let head: Vec<u32> = (0..16).map(|k| rgb(b[16 + 3 * k], b[17 + 3 * k], b[18 + 3 * k])).collect();
    let head_ok = ver != 3 && head.iter().any(|&c| c != head[0]);
    let pal16: Vec<u32> = if head_ok { head } else { EGA16.iter().map(|c| 0xFF00_0000 | c).collect() };
    let pal256: Option<Vec<u32>> = (b.len() >= 128 + 769 && b[b.len() - 769] == 0x0C).then(|| {
        let p = &b[b.len() - 768..];
        (0..256).map(|k| rgb(p[3 * k], p[3 * k + 1], p[3 * k + 2])).collect()
    });
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        let row = &data[y * line..(y + 1) * line];
        for x in 0..w {
            px.push(match (bpp, planes) {
                (8, 3) | (8, 4) => rgb(row[x], row[bpl + x], row[2 * bpl + x]),
                (8, _) => match &pal256 {
                    Some(p) => p[row[x] as usize],
                    None => rgb(row[x], row[x], row[x]),
                },
                (1, 1) => {
                    let bit = row[x / 8] >> (7 - x % 8) & 1;
                    if head_ok && pal16[0] != pal16[1] { pal16[bit as usize] } else if bit == 1 { 0xFFFF_FFFF } else { 0xFF00_0000 }
                }
                (1, _) => {
                    let mut v = 0;
                    for p in 0..planes {
                        v |= (row[p * bpl + x / 8] >> (7 - x % 8) & 1) << p;
                    }
                    pal16[v as usize]
                }
                (2, _) => pal16[(row[x / 4] >> (6 - 2 * (x % 4)) & 3) as usize],
                _ => pal16[(row[x / 2] >> (4 - 4 * (x % 2)) & 15) as usize],
            });
        }
    }
    Some(Raster { w, h, px })
}

// ================================================================ TGA

/// Truevision Targa: colour-mapped, true colour or grey, plain or
/// run-length coded, 8 to 32 bits, any origin.
fn tga(b: &[u8]) -> Option<Raster> {
    let (idlen, cmap_type, typ) = (b[0] as usize, b[1], b[2]);
    let (cm_first, cm_len, cm_bits) = (u16le(b, 3), u16le(b, 5), b[7] as usize);
    let (w, h, bpp, desc) = (u16le(b, 12), u16le(b, 14), b[16] as usize, b[17]);
    if w == 0 || h == 0 || w * h > MAX_PIXELS {
        return None;
    }
    let alpha_bits = desc & 0x0F;
    let pixel = |p: &[u8], bits: usize| -> u32 {
        match bits {
            15 | 16 => {
                let v = u16::from_le_bytes([p[0], p[1]]) as u32;
                let s = |x: u32| ((x & 31) * 255 / 31) as u8;
                rgb(s(v >> 10), s(v >> 5), s(v))
            }
            24 => rgb(p[2], p[1], p[0]),
            32 if alpha_bits > 0 => (p[3] as u32) << 24 | (p[2] as u32) << 16 | (p[1] as u32) << 8 | p[0] as u32,
            32 => rgb(p[2], p[1], p[0]),
            _ => rgb(p[0], p[0], p[0]),
        }
    };
    let mut p = 18 + idlen;
    let mut cmap = vec![];
    if cmap_type == 1 && !matches!(cm_bits, 15 | 16 | 24 | 32) {
        return None;
    }
    if cmap_type == 1 {
        let es = cm_bits.div_ceil(8);
        for k in 0..cm_len {
            cmap.push(pixel(b.get(p + k * es..p + (k + 1) * es)?, cm_bits));
        }
        p += cm_len * es;
    }
    let bytes = bpp.div_ceil(8);
    let n = w * h;
    let mut raw = Vec::with_capacity(n * bytes);
    if typ >= 9 {
        while raw.len() < n * bytes && p < b.len() {
            let c = b[p] as usize;
            p += 1;
            let cnt = (c & 0x7F) + 1;
            if c & 0x80 != 0 {
                let Some(v) = b.get(p..p + bytes) else { break };
                p += bytes;
                for _ in 0..cnt {
                    raw.extend_from_slice(v);
                }
            } else {
                let e = (p + cnt * bytes).min(b.len());
                raw.extend_from_slice(&b[p..e]);
                p = e;
            }
        }
    } else {
        raw.extend_from_slice(b.get(p..(p + n * bytes).min(b.len()))?);
    }
    raw.resize(n * bytes, 0);
    let mut px = vec![0u32; n];
    for y in 0..h {
        let ty = if desc & 0x20 != 0 { y } else { h - 1 - y };
        for x in 0..w {
            let tx = if desc & 0x10 != 0 { w - 1 - x } else { x };
            let s = &raw[(y * w + x) * bytes..];
            px[ty * w + tx] = match typ & 7 {
                1 => cmap.get((if bytes == 2 { u16le(s, 0) } else { s[0] as usize }).wrapping_sub(cm_first)).copied().unwrap_or(0xFF00_0000),
                3 if bytes == 2 => (s[1] as u32) << 24 | (s[0] as u32) * 0x010101,
                3 => rgb(s[0], s[0], s[0]),
                _ => pixel(s, bpp),
            };
        }
    }
    Some(Raster { w, h, px })
}

// ================================================================ MacPaint

/// 576 × 720 black and white, PackBits rows of 72 bytes behind a 512-byte
/// header (and a MacBinary header of 128 bytes, if the file has one).
fn macpaint(b: &[u8]) -> Option<Raster> {
    let start = if b.len() > 640 && b[0] == 0 && b.get(65..69) == Some(b"PNTG") { 640 } else { 512 };
    let mut data = unpackbits(b.get(start..)?, 72 * 720);
    if data.is_empty() {
        return None;
    }
    data.resize(72 * 720, 0);
    let (w, h) = (576, 720);
    let mut px = vec![0xFFFF_FFFFu32; w * h];
    for (i, &v) in data.iter().enumerate() {
        for k in 0..8 {
            if v >> (7 - k) & 1 == 1 {
                px[i * 8 + k] = 0xFF00_0000;
            }
        }
    }
    Some(Raster { w, h, px })
}

// ================================================================ GEM IMG

/// GEM bit image: header words (big-endian) version, header length,
/// planes, pattern length, pixel size, width, height; then scan lines of
/// items: `00 00 FF n` repeat the next line n times, `00 n pattern`,
/// `80 n bytes`, and solid runs (bit 7 = colour, bits 0–6 = bytes).
fn gem_img(b: &[u8]) -> Option<Raster> {
    let (hdr, planes, pat) = (u16be(b, 2) * 2, u16be(b, 4), u16be(b, 6).max(1));
    let (w, h) = (u16be(b, 12), u16be(b, 14));
    if w == 0 || h == 0 || w * h > MAX_PIXELS || planes > 8 {
        return None;
    }
    let bpl = w.div_ceil(8);
    let mut p = hdr;
    let mut px = vec![0xFFFF_FFFFu32; w * h];
    let mut y = 0;
    while y < h && p < b.len() {
        let mut rep = 1;
        if b.get(p..p + 3) == Some(&[0, 0, 0xFF]) {
            rep = (*b.get(p + 3)? as usize).max(1);
            p += 4;
        }
        let mut lines = vec![vec![0u8; bpl]; planes];
        for line in lines.iter_mut() {
            let mut x = 0;
            while x < bpl && p < b.len() {
                let c = b[p];
                p += 1;
                match c {
                    0 => {
                        let n = *b.get(p)? as usize;
                        let pt = b.get(p + 1..p + 1 + pat)?;
                        p += 1 + pat;
                        for k in 0..n * pat {
                            if x < bpl {
                                line[x] = pt[k % pat];
                                x += 1;
                            }
                        }
                    }
                    0x80 => {
                        let n = *b.get(p)? as usize;
                        let s = b.get(p + 1..p + 1 + n)?;
                        p += 1 + n;
                        for &v in s {
                            if x < bpl {
                                line[x] = v;
                                x += 1;
                            }
                        }
                    }
                    _ => {
                        for _ in 0..c & 0x7F {
                            if x < bpl {
                                line[x] = if c & 0x80 != 0 { 0xFF } else { 0 };
                                x += 1;
                            }
                        }
                    }
                }
            }
        }
        for _ in 0..rep {
            if y >= h {
                break;
            }
            for x in 0..w {
                let mut v = 0usize;
                for (k, line) in lines.iter().enumerate() {
                    v |= ((line[x / 8] >> (7 - x % 8) & 1) as usize) << k;
                }
                // one plane: 1 = black; more: a grey scale, 0 = white
                let max = (1usize << planes) - 1;
                let g = (255 - v * 255 / max) as u8;
                px[y * w + x] = rgb(g, g, g);
            }
            y += 1;
        }
    }
    Some(Raster { w, h, px })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An EMF file put into a graphics box is refused with a message (it
    /// used to come in as garbled text); the box stays as it was.
    #[test]
    fn an_emf_file_is_refused() {
        let mut emf = vec![0u8; 108];
        emf[0] = 1;
        emf[4] = 108;
        emf[40..44].copy_from_slice(b" EMF");
        assert_eq!(unread(&emf), Some("EMF"));
        assert_eq!(unread(b"plain text, long enough to be looked at: 0123456789 0123456789 0123456789 0123456789 0123456789"), None);
        let dir = std::env::temp_dir().join("bsw51_emf_test");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("draw.emf");
        std::fs::write(&p, &emf).unwrap();
        let mut wp = crate::ui::Wp::new(80, 25);
        let mut b = crate::gfx::GBox::new(crate::gfx::BoxKind::Figure);
        let was = b.clone();
        crate::gfxui::read_file_into(&mut wp, &mut b, &p.display().to_string());
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR: EMF pictures are not read")), "{:?}", wp.message);
        assert!(b == was);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn pcx_header(bpp: u8, planes: u8, w: u16, h: u16, bpl: u16) -> Vec<u8> {
        let mut f = vec![0x0A, 5, 1, bpp, 0, 0, 0, 0];
        f.extend_from_slice(&(w - 1).to_le_bytes());
        f.extend_from_slice(&(h - 1).to_le_bytes());
        f.resize(128, 0);
        f[65] = planes;
        f[66..68].copy_from_slice(&bpl.to_le_bytes());
        f
    }

    #[test]
    fn pcx_by_hand() {
        // 8 bit, 256 colours: a run of 3, a literal, an escaped high value
        let mut f = pcx_header(8, 1, 5, 2, 6);
        f.extend_from_slice(&[0xC3, 1, 2, 0xC1, 0xC8, 0, 0xC6, 0]);
        f.push(0x0C);
        let mut pal = vec![0u8; 768];
        pal[3..6].copy_from_slice(&[255, 0, 0]);
        pal[6..9].copy_from_slice(&[0, 255, 0]);
        pal[600..603].copy_from_slice(&[1, 2, 3]);
        f.extend_from_slice(&pal);
        assert_eq!(sniff("x.pcx", &f), Some(Kind::Pcx));
        let r = decode("x", &f).unwrap();
        assert_eq!((r.w, r.h), (5, 2));
        assert_eq!(&r.px[..5], [0xFFFF0000, 0xFFFF0000, 0xFFFF0000, 0xFF00FF00, 0xFF010203]);
        assert_eq!(r.px[5], 0xFF000000);
        // 1 bit, 4 planes (EGA): pixel 0 = planes 1+2 → colour 3, pixel 1 = plane 4 → 8
        let mut f = pcx_header(1, 4, 8, 1, 1);
        f[1] = 3;
        f.extend_from_slice(&[0x80, 0x80, 0x00, 0x40]);
        f.resize(f.len() + 200, 0);
        let r = decode("x.pcx", &f).unwrap();
        assert_eq!(&r.px[..3], [0xFF00AAAA, 0xFF555555, 0xFF000000]);
        // 24 bit in three planes
        let mut f = pcx_header(8, 3, 2, 1, 2);
        f.extend_from_slice(&[10, 20, 30, 40, 50, 60]);
        f.resize(f.len() + 200, 0);
        let r = decode("x.pcx", &f).unwrap();
        assert_eq!(r.px, [rgb(10, 30, 50), rgb(20, 40, 60)]);
    }

    #[test]
    fn tga_by_hand() {
        // true colour, run-length coded, bottom-up: a run of 2 and 2 literals
        let mut f = vec![0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 24, 0];
        f.extend_from_slice(&[0x81, 1, 2, 3, 0x01, 4, 5, 6, 7, 8, 9]);
        assert_eq!(sniff("a.tga", &f), Some(Kind::Tga));
        assert_eq!(sniff("a.bin", &f), None);
        let r = decode("a.TGA", &f).unwrap();
        assert_eq!(r.px, [rgb(6, 5, 4), rgb(9, 8, 7), rgb(3, 2, 1), rgb(3, 2, 1)]);
        // colour-mapped, top-down, with the footer instead of the extension
        let mut f = vec![0, 1, 1, 0, 0, 2, 0, 24, 0, 0, 0, 0, 2, 0, 1, 0, 8, 0x20];
        f.extend_from_slice(&[0, 0, 255, 0, 255, 0, 1, 0]);
        f.extend_from_slice(&[0; 8]);
        f.extend_from_slice(b"TRUEVISION-XFILE.\0");
        let r = decode("a", &f).unwrap();
        assert_eq!(r.px, [rgb(0, 255, 0), rgb(255, 0, 0)]);
        // 32 bit with alpha
        let mut f = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 32, 0x28];
        f.extend_from_slice(&[1, 2, 3, 128]);
        assert_eq!(decode("a.tga", &f).unwrap().px, [0x80030201]);
    }

    #[test]
    fn macpaint_and_gem_by_hand() {
        let mut f = vec![0u8; 512];
        f.extend_from_slice(&[0xFE, 0xFF, 0x00, 0x0F]); // 3 × FF, then one literal 0F
        let r = decode("bild.mac", &f).unwrap();
        assert_eq!((r.w, r.h), (576, 720));
        assert!(r.px[..24].iter().all(|&p| p == 0xFF00_0000));
        assert_eq!(&r.px[24..32], [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFF00_0000, 0xFF00_0000, 0xFF00_0000, 0xFF00_0000]);
        assert_eq!(unpackbits(&[0x80, 0x01, 7, 8, 0xFF, 9], 10), [7, 8, 9, 9]);

        // GEM: 16 × 4, one plane; line 1 twice (solid black), a pattern line, a bit string
        let mut g = vec![];
        for v in [1u16, 8, 1, 2, 85, 85, 16, 4] {
            g.extend_from_slice(&v.to_be_bytes());
        }
        g.extend_from_slice(&[0, 0, 0xFF, 2, 0x82]);
        g.extend_from_slice(&[0, 1, 0xF0, 0x0F]);
        g.extend_from_slice(&[0x80, 2, 0xAA, 0x01]);
        let r = decode("bild.img", &g).unwrap();
        assert_eq!((r.w, r.h), (16, 4));
        assert!(r.px[..32].iter().all(|&p| p == 0xFF00_0000));
        assert_eq!(&r.px[32..37], [0xFF00_0000, 0xFF00_0000, 0xFF00_0000, 0xFF00_0000, 0xFFFF_FFFF]);
        assert_eq!(&r.px[48..50], [0xFF00_0000, 0xFFFF_FFFF]);
        assert_eq!(r.px[63], 0xFF00_0000);
    }

    #[test]
    fn import_keeps_or_converts() {
        let png = crate::raster::to_png(&Raster::new(2, 2, 0xFF112233)).unwrap();
        assert_eq!(import("a.png", &png), Some(png));
        let mut f = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 24, 0];
        f.extend_from_slice(&[3, 2, 1]);
        let out = import("a.tga", &f).unwrap();
        assert_eq!(crate::raster::sniff(&out), Some(crate::raster::Format::Png));
        assert_eq!(crate::raster::decode(&out).unwrap().px, [0xFF010203]);
        assert_eq!(import("a.txt", b"hello world, this is text"), None);
    }

    /// Files written by other programs (Pillow with libtiff), if the
    /// scratch folder with them is there: every lossless variant must give
    /// exactly the pixels of the PNG it was made from.
    #[test]
    fn files_of_other_programs() {
        let dir = std::path::Path::new("test-out/fmt6/img");
        if !dir.join("ref_rgb.png").is_file() {
            return;
        }
        let get = |n: &str| -> Raster {
            let b = std::fs::read(dir.join(n)).unwrap_or_else(|_| panic!("{n} is missing"));
            if n.ends_with(".png") { (*crate::raster::decode(&b).unwrap()).clone() } else { decode(n, &b).unwrap_or_else(|| panic!("{n} is not decoded")) }
        };
        let same = |a: &str, b: &str| {
            let (x, y) = (get(a), get(b));
            assert_eq!((x.w, x.h), (y.w, y.h), "{a} / {b}");
            let diff = x.px.iter().zip(&y.px).filter(|(p, q)| p != q).count();
            assert_eq!(diff, 0, "{a} differs from {b} in {diff} pixels");
        };
        for f in ["rgb.pcx", "rgb.tga", "rgb_rle.tga", "rgb_raw.tif", "rgb_packbits.tif", "rgb_tiff_lzw.tif", "rgb_tiff_adobe_deflate.tif", "rgb_lzw_pred.tif", "rgb_strips.tif", "rgb_lzw_pred_MM.tif", "rgb_tiled_MM.tif", "rgb_planar16.tif"] {
            same(f, "ref_rgb.png");
        }
        for f in ["bw.pcx", "bw_raw.tif", "bw_packbits.tif", "bw_tiff_lzw.tif", "bw_tiff_adobe_deflate.tif", "bw_group3.tif", "bw_group3_2d.tif", "bw_group4.tif", "bw_group4_lsb.tif", "bw_ccittrle.tif"] {
            same(f, "ref_bw.png");
        }
        same("wide_group3.tif", "ref_wide.png");
        same("wide_group4.tif", "ref_wide.png");
        same("big_lzw.tif", "ref_big.png");
        for f in ["grey.tga", "grey_packbits.tif", "grey_tiff_lzw.tif", "grey_tiff_adobe_deflate.tif", "grey.pcx"] {
            same(f, "grey_raw.tif");
        }
        for f in ["pal.tga", "pal_packbits.tif", "pal_tiff_lzw.tif", "pal_tiff_adobe_deflate.tif", "pal.pcx"] {
            same(f, "pal_raw.tif");
        }
        same("rgba.tga", "rgba.tif");
        assert_eq!(get("rgba.tif").px[0] >> 24, 128);
        let c = get("cmyk.tif");
        assert_eq!((c.w, c.h), (200, 120));
        assert_eq!(c.px[0], 0xFFFFFFFF);
        // a palette picture is close to the true-colour one
        let (a, b) = (get("pal_raw.tif"), get("ref_rgb.png"));
        let far = a.px.iter().zip(&b.px).filter(|(p, q)| (0..3).any(|k| ((*p >> (8 * k) & 255) as i32 - (*q >> (8 * k) & 255) as i32).abs() > 48)).count();
        assert!(far < a.px.len() / 20, "{far}");
    }

    /// Cut-off and garbled files must be refused, not crash the program.
    #[test]
    fn damaged_files_do_not_panic() {
        let mut tga = vec![0, 1, 9, 0, 0, 2, 0, 24, 0, 0, 0, 0, 4, 0, 2, 0, 8, 0x20];
        tga.extend_from_slice(&[0, 0, 255, 0, 255, 0, 0x83, 1, 0x03, 0, 1, 0, 1]);
        let mut pcx = pcx_header(8, 3, 4, 2, 4);
        pcx.extend_from_slice(&[0xC8, 7, 0xC8, 9, 0xC8, 200]);
        let mut gem = vec![];
        for v in [1u16, 8, 2, 2, 85, 85, 16, 4] {
            gem.extend_from_slice(&v.to_be_bytes());
        }
        gem.extend_from_slice(&[0, 0, 0xFF, 2, 0x82, 0x02, 0, 1, 0xF0, 0x0F, 0x80, 2, 0xAA, 0x01]);
        let fax = [0x26, 0xA0, 0xB5, 0x00, 0x10, 0x01, 0x4D, 0x41, 0x6A];
        let samples: Vec<(&str, Vec<u8>)> = vec![
            ("a.tga", tga),
            ("a.pcx", pcx),
            ("a.img", gem),
            ("a.tif", crate::pict_tiff::tests::tiff(true, 4, 2, 8, 3, 2, 5, &[0x80, 0x00, 0x60, 0x50, 0x38, 0x24, 0x16, 0x0D, 0x07, 0x80, 0x80], &[(317, 3, vec![2])])),
            ("a.tif", crate::pict_tiff::tests::tiff(false, 16, 4, 1, 1, 0, 4, &fax, &[])),
            ("a.tif", crate::pict_tiff::tests::tiff(true, 16, 4, 1, 1, 0, 3, &fax, &[(292, 4, vec![1])])),
            ("a.tif", crate::pict_tiff::tests::tiff(true, 3, 2, 4, 1, 3, 32773, &[0x03, 0x12, 0x30, 0x45, 0x60], &[(320, 3, vec![0; 48])])),
            ("a.cgm", crate::pictvec::tests::sample_cgm()),
            ("a.wmf", crate::pictvec::tests::sample_wmf()),
        ];
        let mut seed = 12345u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize
        };
        for (name, f) in &samples {
            let vector = name.ends_with("cgm") || name.ends_with("wmf");
            let try_it = |b: &[u8]| {
                if !vector {
                    let _ = decode(name, b);
                } else if sniff(name, b) == Some(Kind::Cgm) {
                    let _ = crate::pictvec::cgm_drawing(b);
                } else if sniff(name, b) == Some(Kind::Wmf) {
                    let _ = crate::pictvec::wmf_drawing(b);
                }
            };
            for n in 0..f.len() {
                try_it(&f[..n]);
            }
            for _ in 0..100 {
                let mut g = f.clone();
                for _ in 0..1 + rnd() % 3 {
                    let k = rnd() % g.len();
                    g[k] = rnd() as u8;
                }
                try_it(&g);
            }
        }
    }
}
