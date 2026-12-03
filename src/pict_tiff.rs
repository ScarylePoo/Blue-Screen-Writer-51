//! TIFF pictures: both byte orders; strips or tiles; no compression,
//! PackBits, LZW, Deflate and the fax codings CCITT RLE, Group 3 (one- and
//! two-dimensional) and Group 4; black and white, grey, palette, RGB (with
//! alpha) and CMYK with 1 to 16 bits per sample; horizontal prediction.
//! The first picture of the file is read.  Not read: JPEG inside TIFF.

use crate::pict::{MAX_PIXELS, rgb, unpackbits};
use crate::raster::Raster;
use std::collections::HashMap;
use std::sync::OnceLock;

struct Tiff<'a> {
    b: &'a [u8],
    le: bool,
}

impl Tiff<'_> {
    fn u16(&self, o: usize) -> usize {
        self.b.get(o..o + 2).map(|s| if self.le { u16::from_le_bytes([s[0], s[1]]) } else { u16::from_be_bytes([s[0], s[1]]) } as usize).unwrap_or(0)
    }
    fn u32(&self, o: usize) -> usize {
        self.b.get(o..o + 4).map(|s| if self.le { u32::from_le_bytes([s[0], s[1], s[2], s[3]]) } else { u32::from_be_bytes([s[0], s[1], s[2], s[3]]) } as usize).unwrap_or(0)
    }
    /// The values of one directory entry (BYTE, SHORT or LONG).
    fn values(&self, e: usize) -> Vec<usize> {
        let (typ, n) = (self.u16(e + 2), self.u32(e + 4).min(1 << 24));
        let size = match typ {
            1 | 2 | 6 | 7 => 1,
            3 | 8 => 2,
            4 | 9 => 4,
            _ => return vec![],
        };
        let at = if n * size <= 4 { e + 8 } else { self.u32(e + 8) };
        (0..n)
            .map(|k| match size {
                1 => self.b.get(at + k).copied().unwrap_or(0) as usize,
                2 => self.u16(at + 2 * k),
                _ => self.u32(at + 4 * k),
            })
            .collect()
    }
}

pub fn decode(b: &[u8]) -> Option<Raster> {
    let t = Tiff { b, le: b.starts_with(b"II") };
    let ifd = t.u32(4);
    let n = t.u16(ifd);
    let mut tags: HashMap<usize, Vec<usize>> = HashMap::new();
    for k in 0..n {
        let e = ifd + 2 + 12 * k;
        if e + 12 > b.len() {
            break;
        }
        tags.insert(t.u16(e), t.values(e));
    }
    let one = |tag: usize, def: usize| tags.get(&tag).and_then(|v| v.first().copied()).unwrap_or(def);
    let (w, h) = (one(256, 0), one(257, 0));
    if w == 0 || h == 0 || w.checked_mul(h)? > MAX_PIXELS {
        return None;
    }
    let bits = one(258, 1);
    let comp = one(259, 1);
    let spp = one(277, 1).clamp(1, 8);
    let photo = one(262, if spp >= 3 { 2 } else { 1 });
    let planar = one(284, 1) == 2 && spp > 1;
    let predictor = one(317, 1);
    let lsb_first = one(266, 1) == 2;
    if !matches!(bits, 1 | 2 | 4 | 8 | 16) || tags.get(&258).is_some_and(|v| v.iter().any(|&x| x != bits)) {
        return None;
    }
    // blocks: tiles or strips
    let tiled = tags.contains_key(&322);
    let (bw, bh) = if tiled { (one(322, w), one(323, h)) } else { (w, one(278, h).min(h)) };
    if bw == 0 || bh == 0 || bw.checked_mul(bh)? > MAX_PIXELS {
        return None;
    }
    let offsets = tags.get(if tiled { &324 } else { &273 })?;
    let counts = tags.get(if tiled { &325 } else { &279 }).cloned().unwrap_or_default();
    let (across, down) = (w.div_ceil(bw), h.div_ceil(bh));
    let per_plane = across * down;
    // samples of one block row: all of a pixel, or one plane
    let bspp = if planar { 1 } else { spp };
    let row_bytes = (bw * bspp * bits).div_ceil(8);
    // sample values of the whole picture, 8 bits each
    let mut samples = vec![0u8; w * h * spp];
    for (k, &off) in offsets.iter().enumerate().take(per_plane * if planar { spp } else { 1 }) {
        let (plane, idx) = (k / per_plane, k % per_plane);
        let (x0, y0) = (idx % across * bw, idx / across * bh);
        let rows = if tiled { bh } else { bh.min(h - y0) };
        let len = counts.get(k).copied().filter(|&c| c > 0).unwrap_or(b.len().saturating_sub(off));
        let Some(src) = b.get(off..(off + len).min(b.len())) else { continue };
        let want = row_bytes * rows;
        let rev: Vec<u8>;
        let src = if lsb_first && matches!(comp, 2 | 3 | 4) {
            rev = src.iter().map(|v| v.reverse_bits()).collect();
            &rev[..]
        } else {
            src
        };
        let mut data = match comp {
            1 => src[..want.min(src.len())].to_vec(),
            32773 => unpackbits(src, want),
            5 => lzw(src, want),
            8 | 32946 => {
                let mut out = Vec::new();
                let _ = std::io::Read::read_to_end(&mut std::io::Read::take(flate2::read::ZlibDecoder::new(src), want as u64), &mut out);
                out
            }
            2 | 3 | 4 if bits == 1 && bspp == 1 => fax(src, bw, rows, comp, one(292, 0)),
            _ => return None,
        };
        data.resize(want, 0);
        if predictor == 2 && bits >= 8 {
            let step = bspp * bits / 8;
            for row in data.chunks_mut(row_bytes) {
                if bits == 16 {
                    // 16-bit sums, in the byte order of the file
                    for i in (step..row.len() - 1).step_by(2) {
                        let get = |r: &[u8], i: usize| if t.le { u16::from_le_bytes([r[i], r[i + 1]]) } else { u16::from_be_bytes([r[i], r[i + 1]]) };
                        let v = get(row, i).wrapping_add(get(row, i - step));
                        let o = if t.le { v.to_le_bytes() } else { v.to_be_bytes() };
                        row[i..i + 2].copy_from_slice(&o);
                    }
                } else {
                    for i in step..row.len() {
                        row[i] = row[i].wrapping_add(row[i - step]);
                    }
                }
            }
        }
        let max = (1usize << bits.min(8)) - 1;
        for r in 0..rows {
            let y = y0 + r;
            if y >= h {
                break;
            }
            let row = &data[r * row_bytes..(r + 1) * row_bytes];
            for x in 0..bw.min(w - x0) {
                for s in 0..bspp {
                    let i = x * bspp + s;
                    let v = match bits {
                        8 => row[i],
                        16 => row[2 * i + t.le as usize],
                        _ => {
                            let per = 8 / bits;
                            let raw = row[i / per] >> (8 - bits * (i % per + 1)) & max as u8;
                            // palette indexes stay as they are
                            if photo == 3 { raw } else { (raw as usize * 255 / max) as u8 }
                        }
                    };
                    samples[((y * w) + x0 + x) * spp + if planar { plane } else { s }] = v;
                }
            }
        }
    }
    // colours
    let cmap = tags.get(&320).cloned().unwrap_or_default();
    let n_col = cmap.len() / 3;
    let alpha = spp >= 4 && photo == 2 && tags.get(&338).is_some_and(|v| matches!(v.first(), Some(1 | 2)));
    let mut px = Vec::with_capacity(w * h);
    for p in samples.chunks_exact(spp) {
        px.push(match photo {
            0 => rgb(255 - p[0], 255 - p[0], 255 - p[0]),
            1 => rgb(p[0], p[0], p[0]),
            2 if spp >= 3 => {
                let c = rgb(p[0], p[1], p[2]);
                if alpha { c & 0x00FF_FFFF | (p[3] as u32) << 24 } else { c }
            }
            3 if n_col > 0 => {
                let i = (p[0] as usize).min(n_col - 1);
                rgb((cmap[i] >> 8) as u8, (cmap[n_col + i] >> 8) as u8, (cmap[2 * n_col + i] >> 8) as u8)
            }
            5 if spp >= 4 => {
                let f = |c: u8| ((255 - c as u32) * (255 - p[3] as u32) / 255) as u8;
                rgb(f(p[0]), f(p[1]), f(p[2]))
            }
            _ => return None,
        });
    }
    Some(Raster { w, h, px })
}

/// LZW as in TIFF: codes with the high bit first, 9 to 12 bits, 256 =
/// clear, 257 = end; the width grows one code early.
fn lzw(src: &[u8], limit: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(limit);
    // table entries: (start in out, length)
    let mut table: Vec<(usize, usize)> = Vec::with_capacity(4096);
    let (mut acc, mut nbits, mut width) = (0u32, 0u32, 9u32);
    let mut prev: Option<(usize, usize)> = None;
    let mut i = 0;
    while out.len() < limit {
        while nbits < width {
            let Some(&v) = src.get(i) else { return out };
            acc = acc << 8 | v as u32;
            nbits += 8;
            i += 1;
        }
        let code = (acc >> (nbits - width)) as usize & ((1 << width) - 1);
        nbits -= width;
        if code == 257 {
            break;
        }
        if code == 256 {
            table.clear();
            width = 9;
            prev = None;
            continue;
        }
        let start = out.len();
        if code < 256 {
            out.push(code as u8);
        } else if let Some(&(s, l)) = table.get(code - 258) {
            out.extend_from_within(s..s + l);
        } else if let Some((s, l)) = prev {
            // the code that is being defined: previous string + its first byte
            out.extend_from_within(s..s + l);
            out.push(out[s]);
        } else {
            break;
        }
        if let Some((s, l)) = prev {
            // previous string + first byte of this one lies in `out` already
            if table.len() < 4096 - 258 {
                table.push((s, l + 1));
            }
        }
        prev = Some((start, out.len() - start));
        let next = table.len() + 258;
        width = match next {
            0..=510 => 9,
            511..=1022 => 10,
            1023..=2046 => 11,
            _ => 12,
        };
    }
    out.truncate(limit);
    out
}

// ================================================================ fax codings

const WHITE_TERM: &str = "00110101 000111 0111 1000 1011 1100 1110 1111 10011 10100 00111 01000 001000 000011 110100 110101 101010 101011 0100111 0001100 0001000 0010111 0000011 0000100 0101000 0101011 0010011 0100100 0011000 00000010 00000011 00011010 00011011 00010010 00010011 00010100 00010101 00010110 00010111 00101000 00101001 00101010 00101011 00101100 00101101 00000100 00000101 00001010 00001011 01010010 01010011 01010100 01010101 00100100 00100101 01011000 01011001 01011010 01011011 01001010 01001011 00110010 00110011 00110100";
const WHITE_MAKEUP: &str = "11011 10010 010111 0110111 00110110 00110111 01100100 01100101 01101000 01100111 011001100 011001101 011010010 011010011 011010100 011010101 011010110 011010111 011011000 011011001 011011010 011011011 010011000 010011001 010011010 011000 010011011";
const BLACK_TERM: &str = "0000110111 010 11 10 011 0011 0010 00011 000101 000100 0000100 0000101 0000111 00000100 00000111 000011000 0000010111 0000011000 0000001000 00001100111 00001101000 00001101100 00000110111 00000101000 00000010111 00000011000 000011001010 000011001011 000011001100 000011001101 000001101000 000001101001 000001101010 000001101011 000011010010 000011010011 000011010100 000011010101 000011010110 000011010111 000001101100 000001101101 000011011010 000011011011 000001010100 000001010101 000001010110 000001010111 000001100100 000001100101 000001010010 000001010011 000000100100 000000110111 000000111000 000000100111 000000101000 000001011000 000001011001 000000101011 000000101100 000001011010 000001100110 000001100111";
const BLACK_MAKEUP: &str = "0000001111 000011001000 000011001001 000001011011 000000110011 000000110100 000000110101 0000001101100 0000001101101 0000001001010 0000001001011 0000001001100 0000001001101 0000001110010 0000001110011 0000001110100 0000001110101 0000001110110 0000001110111 0000001010010 0000001010011 0000001010100 0000001010101 0000001011010 0000001011011 0000001100100 0000001100101";
/// Make-up codes 1792 … 2560 for both colours.
const MORE_MAKEUP: &str = "00000001000 00000001100 00000001101 000000010010 000000010011 000000010100 000000010101 000000010110 000000010111 000000011100 000000011101 000000011110 000000011111";

type Codes = HashMap<(u8, u16), u16>;

/// (white, black): (length, code) → run length.
fn codes() -> &'static (Codes, Codes) {
    static C: OnceLock<(Codes, Codes)> = OnceLock::new();
    C.get_or_init(|| {
        let build = |term: &str, makeup: &str| {
            let mut m = Codes::new();
            let mut add = |s: &str, run: usize| {
                m.insert((s.len() as u8, u16::from_str_radix(s, 2).unwrap()), run as u16);
            };
            for (k, s) in term.split(' ').enumerate() {
                add(s, k);
            }
            for (k, s) in makeup.split(' ').enumerate() {
                add(s, 64 * (k + 1));
            }
            for (k, s) in MORE_MAKEUP.split(' ').enumerate() {
                add(s, 1792 + 64 * k);
            }
            m
        };
        (build(WHITE_TERM, WHITE_MAKEUP), build(BLACK_TERM, BLACK_MAKEUP))
    })
}

struct Bits<'a> {
    d: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    fn bit(&mut self) -> Option<u8> {
        let v = self.d.get(self.pos / 8)? >> (7 - self.pos % 8) & 1;
        self.pos += 1;
        Some(v)
    }
    fn peek(&self, n: usize) -> u32 {
        (0..n).fold(0, |a, k| a << 1 | self.d.get((self.pos + k) / 8).map(|v| (v >> (7 - (self.pos + k) % 8) & 1) as u32).unwrap_or(0))
    }
    /// One run: make-up codes and a terminating code.
    fn run(&mut self, black: bool) -> Option<usize> {
        let t = codes();
        let map = if black { &t.1 } else { &t.0 };
        let mut total = 0;
        loop {
            let (mut code, mut len) = (0u16, 0u8);
            let r = loop {
                code = code << 1 | self.bit()? as u16;
                len += 1;
                if let Some(&r) = map.get(&(len, code)) {
                    break r as usize;
                }
                if len >= 13 {
                    return None;
                }
            };
            total += r;
            if r < 64 {
                return Some(total);
            }
        }
    }
}

/// One line coded in one dimension: the positions where the colour
/// changes, beginning with white.
fn row_1d(bits: &mut Bits, w: usize) -> Option<Vec<usize>> {
    let mut ch = vec![];
    let (mut x, mut black) = (0, false);
    while x < w {
        x = (x + bits.run(black)?).min(w);
        ch.push(x);
        black = !black;
    }
    Some(ch)
}

/// One line coded against the line above (`rf`: its colour changes).
fn row_2d(bits: &mut Bits, rf: &[usize], w: usize) -> Option<Vec<usize>> {
    let mut ch: Vec<usize> = vec![];
    let mut a0: isize = -1;
    let mut black = false;
    while a0 < w as isize {
        // b1: the first change above, right of a0, to the other colour
        let mut i = black as usize;
        while i < rf.len() && rf[i] as isize <= a0 {
            i += 2;
        }
        let b1 = rf.get(i).copied().unwrap_or(w);
        let b2 = rf.get(i + 1).copied().unwrap_or(w);
        // mode
        let vertical = |bits: &mut Bits, n: usize, d: isize| {
            bits.pos += n;
            Some(d)
        };
        let d = if bits.peek(1) == 1 {
            vertical(bits, 1, 0)
        } else if bits.peek(3) == 0b011 {
            vertical(bits, 3, 1)
        } else if bits.peek(3) == 0b010 {
            vertical(bits, 3, -1)
        } else if bits.peek(3) == 0b001 {
            // horizontal: two runs
            bits.pos += 3;
            let s = a0.max(0) as usize;
            let r1 = (s + bits.run(black)?).min(w);
            let r2 = (r1 + bits.run(!black)?).min(w);
            ch.push(r1);
            ch.push(r2);
            a0 = r2 as isize;
            None
        } else if bits.peek(4) == 0b0001 {
            // pass
            bits.pos += 4;
            a0 = b2 as isize;
            None
        } else if bits.peek(6) == 0b000011 {
            vertical(bits, 6, 2)
        } else if bits.peek(6) == 0b000010 {
            vertical(bits, 6, -2)
        } else if bits.peek(7) == 0b0000011 {
            vertical(bits, 7, 3)
        } else if bits.peek(7) == 0b0000010 {
            vertical(bits, 7, -3)
        } else {
            return None; // end of the data, or an extension
        };
        if let Some(d) = d {
            let a1 = (b1 as isize + d).clamp(0, w as isize) as usize;
            ch.push(a1);
            a0 = a1 as isize;
            black = !black;
        }
        if bits.pos > bits.d.len() * 8 {
            return None;
        }
    }
    Some(ch)
}

/// CCITT RLE (2), Group 3 (3) and Group 4 (4) → packed rows, 1 = black.
fn fax(src: &[u8], w: usize, rows: usize, comp: usize, t4: usize) -> Vec<u8> {
    let row_bytes = w.div_ceil(8);
    let mut out = vec![0u8; row_bytes * rows];
    let mut bits = Bits { d: src, pos: 0 };
    let mut rf: Vec<usize> = vec![];
    for y in 0..rows {
        let ch = match comp {
            2 => {
                bits.pos = bits.pos.div_ceil(8) * 8;
                row_1d(&mut bits, w)
            }
            3 => {
                // an end-of-line code (with fill bits) stands before every
                // line in most files; no other code begins with eleven zeros
                let total = bits.d.len() * 8;
                let mut q = bits.pos;
                while q < total && bits.d[q / 8] >> (7 - q % 8) & 1 == 0 {
                    q += 1;
                }
                if q - bits.pos >= 11 && q < total {
                    bits.pos = q + 1;
                }
                if t4 & 1 != 0 {
                    // two-dimensional files: a tag bit says how this line is coded
                    match bits.bit() {
                        Some(1) => row_1d(&mut bits, w),
                        Some(_) => row_2d(&mut bits, &rf, w),
                        None => None,
                    }
                } else {
                    row_1d(&mut bits, w)
                }
            }
            _ => row_2d(&mut bits, &rf, w),
        };
        let Some(ch) = ch else { break };
        let row = &mut out[y * row_bytes..(y + 1) * row_bytes];
        for pair in ch.chunks(2) {
            let (a, b) = (pair[0], pair.get(1).copied().unwrap_or(w));
            for x in a..b.min(w) {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        rf = ch;
    }
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A small TIFF writer for the tests: uncompressed or pre-packed data
    /// in one strip.
    pub fn tiff(le: bool, w: u32, h: u32, bits: u16, spp: u16, photo: u16, comp: u16, data: &[u8], extra: &[(u16, u16, Vec<u32>)]) -> Vec<u8> {
        let w16 = |v: u16| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let w32 = |v: u32| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let mut f = if le { b"II*\0".to_vec() } else { b"MM\0*".to_vec() };
        let data_at = 8u32;
        let mut tail = data.to_vec();
        if tail.len() % 2 == 1 {
            tail.push(0);
        }
        let mut entries: Vec<(u16, u16, Vec<u32>)> = vec![
            (256, 4, vec![w]),
            (257, 4, vec![h]),
            (258, 3, vec![bits as u32; spp as usize]),
            (259, 3, vec![comp as u32]),
            (262, 3, vec![photo as u32]),
            (273, 4, vec![data_at]),
            (277, 3, vec![spp as u32]),
            (278, 4, vec![h]),
            (279, 4, vec![data.len() as u32]),
        ];
        entries.extend(extra.iter().cloned());
        entries.sort_by_key(|e| e.0);
        let ifd_at = data_at + tail.len() as u32;
        f.extend_from_slice(&w32(ifd_at));
        f.extend_from_slice(&tail);
        let mut ifd = w16(entries.len() as u16).to_vec();
        let mut over: Vec<u8> = vec![];
        let over_at = ifd_at + 2 + 12 * entries.len() as u32 + 4;
        for (tag, typ, vals) in &entries {
            ifd.extend_from_slice(&w16(*tag));
            ifd.extend_from_slice(&w16(*typ));
            ifd.extend_from_slice(&w32(vals.len() as u32));
            let size = if *typ == 3 { 2 } else { 4 };
            let mut v: Vec<u8> = vec![];
            for x in vals {
                if size == 2 {
                    v.extend_from_slice(&w16(*x as u16));
                } else {
                    v.extend_from_slice(&w32(*x));
                }
            }
            if v.len() <= 4 {
                v.resize(4, 0);
                ifd.extend_from_slice(&v);
            } else {
                ifd.extend_from_slice(&w32(over_at + over.len() as u32));
                over.extend_from_slice(&v);
            }
        }
        ifd.extend_from_slice(&[0; 4]);
        f.extend_from_slice(&ifd);
        f.extend_from_slice(&over);
        f
    }

    #[test]
    fn fax_code_tables_are_prefix_free() {
        let (white, black) = codes();
        assert_eq!(white.len(), 64 + 27 + 13);
        assert_eq!(black.len(), 64 + 27 + 13);
        for m in [white, black] {
            for (&(la, ca), _) in m {
                for (&(lb, cb), _) in m {
                    if la < lb {
                        assert_ne!(cb >> (lb - la), ca, "{ca:b} is a prefix of {cb:b}");
                    }
                }
                // no code may look like the end-of-line code
                assert!(!(la >= 11 && ca == 0));
            }
        }
    }

    #[test]
    fn uncompressed_kinds_and_byte_orders() {
        for le in [true, false] {
            // RGB
            let f = tiff(le, 2, 1, 8, 3, 2, 1, &[1, 2, 3, 4, 5, 6], &[]);
            assert_eq!(crate::pict::sniff("x", &f), Some(crate::pict::Kind::Tiff));
            assert_eq!(decode(&f).unwrap().px, [rgb(1, 2, 3), rgb(4, 5, 6)]);
            // RGBA
            let f = tiff(le, 1, 1, 8, 4, 2, 1, &[1, 2, 3, 128], &[(338, 3, vec![2])]);
            assert_eq!(decode(&f).unwrap().px, [0x80010203]);
            // bilevel, both photometric senses
            let f = tiff(le, 10, 2, 1, 1, 0, 1, &[0b1010_0000, 0b0100_0000, 0xFF, 0xFF], &[]);
            let r = decode(&f).unwrap();
            assert_eq!(&r.px[..3], [0xFF000000, 0xFFFFFFFF, 0xFF000000]);
            assert_eq!(r.px[9], 0xFF000000);
            assert_eq!(r.px[8], 0xFFFFFFFF);
            let f = tiff(le, 8, 1, 1, 1, 1, 1, &[0b1000_0001], &[]);
            assert_eq!(decode(&f).unwrap().px[..2], [0xFFFFFFFF, 0xFF000000]);
            // 4-bit grey and 4-bit palette
            let f = tiff(le, 2, 1, 4, 1, 1, 1, &[0xF8], &[]);
            assert_eq!(decode(&f).unwrap().px, [rgb(255, 255, 255), rgb(136, 136, 136)]);
            let mut cmap = vec![0u32; 48];
            cmap[1] = 0xFFFF;
            cmap[16 + 2] = 0x8000;
            cmap[32 + 2] = 0x4000;
            let f = tiff(le, 2, 1, 4, 1, 3, 1, &[0x12], &[(320, 3, cmap)]);
            assert_eq!(decode(&f).unwrap().px, [rgb(255, 0, 0), rgb(0, 128, 64)]);
            // 16-bit grey
            let d = if le { [0x34, 0x12, 0x00, 0xFF] } else { [0x12, 0x34, 0xFF, 0x00] };
            let f = tiff(le, 2, 1, 16, 1, 1, 1, &d, &[]);
            assert_eq!(decode(&f).unwrap().px, [rgb(0x12, 0x12, 0x12), rgb(255, 255, 255)]);
            // CMYK
            let f = tiff(le, 1, 1, 8, 4, 5, 1, &[255, 0, 0, 0], &[]);
            assert_eq!(decode(&f).unwrap().px, [rgb(0, 255, 255)]);
            // PackBits and horizontal prediction
            let f = tiff(le, 4, 1, 8, 1, 1, 32773, &[0xFD, 10], &[(317, 3, vec![2])]);
            assert_eq!(decode(&f).unwrap().px, [rgb(10, 10, 10), rgb(20, 20, 20), rgb(30, 30, 30), rgb(40, 40, 40)]);
        }
    }

    #[test]
    fn lzw_by_hand() {
        // codes: 256 (clear), 7, 7, 258 (= 7 7), 257 (end), 9 bits each
        let codes = [256u32, 7, 7, 258, 257];
        let mut acc: u64 = 0;
        for c in codes {
            acc = acc << 9 | c as u64;
        }
        acc <<= 64 - 45;
        let d = acc.to_be_bytes();
        assert_eq!(lzw(&d, 100), [7, 7, 7, 7]);
        // the code that is defined by itself: 7, 258 → 7 7 7
        let mut acc: u64 = 0;
        for c in [256u32, 7, 258, 257] {
            acc = acc << 9 | c as u64;
        }
        acc <<= 64 - 36;
        assert_eq!(lzw(&acc.to_be_bytes(), 100), [7, 7, 7]);
    }

    fn pack(s: &str) -> Vec<u8> {
        let s: String = s.chars().filter(|c| *c == '0' || *c == '1').collect();
        s.as_bytes().chunks(8).map(|c| c.iter().enumerate().fold(0u8, |a, (k, &b)| a | (b - b'0') << (7 - k))).collect()
    }

    #[test]
    fn fax_by_hand() {
        // 16 wide: 4 white, 3 black, 9 white — one-dimensional
        let line = "1011 10 10100";
        let d = pack(line);
        assert_eq!(fax(&d, 16, 1, 2, 0), [0b0000_1110, 0]);
        // Group 4: the same line (horizontal 4w 3b, then vertical 0 to the
        // end), then the same line again (three times vertical 0)
        let d = pack(&format!("001 1011 10 1  1 1 1  000000000001 000000000001"));
        assert_eq!(fax(&d, 16, 2, 4, 0), [0b0000_1110, 0, 0b0000_1110, 0]);
        // Group 3 with end-of-line codes
        let d = pack(&format!("000000000001 {line} 000000000001 {line}"));
        assert_eq!(fax(&d, 16, 2, 3, 0), [0b0000_1110, 0, 0b0000_1110, 0]);
        let f = tiff(true, 16, 1, 1, 1, 0, 2, &pack(line), &[]);
        let r = decode(&f).unwrap();
        assert_eq!(&r.px[3..8], [0xFFFFFFFF, 0xFF000000, 0xFF000000, 0xFF000000, 0xFFFFFFFF]);
    }
}
