//! Installed TrueType/OpenType fonts: discovery, the Base Font list, and
//! real character widths for line breaking.

use crate::doc::{Attr, AttrSet, FontSpec};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::layout::Metrics;
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct FontFace {
    pub family: String,
    pub style: String,
    pub path: PathBuf,
    pub index: u32,
}

fn be16(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(o)?, *b.get(o + 1)?]))
}
fn be32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*b.get(o)?, *b.get(o + 1)?, *b.get(o + 2)?, *b.get(o + 3)?]))
}

/// Read (family, subfamily) from an sfnt at offset `base`.
fn sfnt_names(b: &[u8], base: usize) -> Option<(String, String)> {
    let num = be16(b, base + 4)? as usize;
    let mut name_off = None;
    for i in 0..num {
        let r = base + 12 + i * 16;
        if b.get(r..r + 4)? == b"name" {
            name_off = Some(be32(b, r + 8)? as usize);
        }
    }
    let t = name_off?;
    let count = be16(b, t + 2)? as usize;
    let str_off = t + be16(b, t + 4)? as usize;
    let mut best: HashMap<u16, (i32, String)> = HashMap::new();
    for i in 0..count {
        let r = t + 6 + i * 12;
        let plat = be16(b, r)?;
        let enc = be16(b, r + 2)?;
        let lang = be16(b, r + 4)?;
        let id = be16(b, r + 6)?;
        let len = be16(b, r + 8)? as usize;
        let off = be16(b, r + 10)? as usize;
        if !matches!(id, 1 | 2 | 16 | 17) {
            continue;
        }
        let raw = b.get(str_off + off..str_off + off + len)?;
        let (score, s) = match (plat, enc) {
            (3, 1) | (3, 10) | (0, _) => {
                let u: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                (if lang == 0x409 { 3 } else { 2 }, String::from_utf16_lossy(&u))
            }
            (1, 0) => (1, raw.iter().map(|&c| c as char).collect()),
            _ => continue,
        };
        if best.get(&id).is_none_or(|(s0, _)| score > *s0) {
            best.insert(id, (score, s));
        }
    }
    let fam = best.get(&16).or(best.get(&1))?.1.clone();
    let sub = best.get(&17).or(best.get(&2)).map(|x| x.1.clone()).unwrap_or_else(|| "Regular".into());
    Some((fam, sub))
}

/// Read only the bytes needed for the names: the table directory and the
/// 'name' table (fonts can be many MB; reading them whole is slow).
fn read_faces(path: &Path) -> Vec<FontFace> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else { return vec![] };
    let mut read_at = |off: u64, len: usize| -> Option<Vec<u8>> {
        f.seek(SeekFrom::Start(off)).ok()?;
        let mut b = vec![0u8; len];
        let n = f.read(&mut b).ok()?;
        b.truncate(n);
        Some(b)
    };
    // Build a sparse image of the file containing just the parts we need.
    let mut faces_at: Vec<(u64, u32)> = vec![];
    let Some(head) = read_at(0, 12 + 64 * 4) else { return vec![] };
    if head.starts_with(b"ttcf") {
        let n = be32(&head, 8).unwrap_or(0) as usize;
        for i in 0..n.min(64) {
            if let Some(off) = be32(&head, 12 + i * 4) {
                faces_at.push((off as u64, i as u32));
            }
        }
    } else {
        faces_at.push((0, 0));
    }
    let mut out = vec![];
    for (base, index) in faces_at {
        let Some(dir) = read_at(base, 12 + 64 * 16) else { continue };
        let num = be16(&dir, 4).unwrap_or(0) as usize;
        let mut name_tab = None;
        for i in 0..num.min(64) {
            let r = 12 + i * 16;
            if dir.get(r..r + 4) == Some(b"name") {
                name_tab = Some((be32(&dir, r + 8).unwrap_or(0) as u64, be32(&dir, r + 12).unwrap_or(0) as usize));
            }
        }
        let Some((off, len)) = name_tab else { continue };
        let Some(tab) = read_at(off, len.min(1 << 20)) else { continue };
        // fake sfnt: directory with one 'name' entry pointing at offset 28
        let mut fake = vec![0u8; 28];
        fake[4..6].copy_from_slice(&1u16.to_be_bytes());
        fake[12..16].copy_from_slice(b"name");
        fake[20..24].copy_from_slice(&28u32.to_be_bytes());
        fake.extend_from_slice(&tab);
        if let Some((fam, sty)) = sfnt_names(&fake, 0) {
            out.push(FontFace { family: fam, style: sty, path: path.to_path_buf(), index });
        }
    }
    out
}

pub fn font_dirs() -> Vec<PathBuf> {
    let mut v = vec![];
    #[cfg(windows)]
    {
        let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        v.push(windir.join("Fonts"));
        if let Some(l) = std::env::var_os("LOCALAPPDATA") {
            v.push(PathBuf::from(l).join(r"Microsoft\Windows\Fonts"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        v.push("/Library/Fonts".into());
        v.push("/System/Library/Fonts".into());
        if let Some(h) = std::env::var_os("HOME") {
            v.push(PathBuf::from(h).join("Library/Fonts"));
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        v.push("/usr/share/fonts".into());
        v.push("/usr/local/share/fonts".into());
        if let Some(h) = std::env::var_os("HOME") {
            v.push(PathBuf::from(&h).join(".local/share/fonts"));
            v.push(PathBuf::from(h).join(".fonts"));
        }
    }
    v
}

fn scan_dir(d: &Path, out: &mut Vec<FontFace>, depth: u32) {
    let Ok(rd) = std::fs::read_dir(d) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() && depth < 4 {
            scan_dir(&p, out, depth + 1);
            continue;
        }
        let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if matches!(ext.as_str(), "ttf" | "otf" | "ttc") {
            out.extend(read_faces(&p));
        }
    }
}

/// All installed faces (scanned once, on first use).
pub fn installed() -> &'static Vec<FontFace> {
    static FACES: OnceLock<Vec<FontFace>> = OnceLock::new();
    FACES.get_or_init(|| {
        let mut v = vec![];
        for d in font_dirs() {
            scan_dir(&d, &mut v, 0);
        }
        v.sort_by(|a, b| a.family.to_lowercase().cmp(&b.family.to_lowercase()).then(a.style.cmp(&b.style)));
        v
    })
}

pub fn families() -> Vec<String> {
    let mut f: Vec<String> = installed().iter().map(|x| x.family.clone()).collect();
    f.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    f
}

/// What files said about fonts by name (lower case): whether it is a
/// typewriter font (or a proportional one), and whether it is sans serif
/// (or has serifs).  WordPerfect 5.1 keeps the first with every font of a
/// document, RTF and Word files both; it chooses the substitute for a
/// font that is not installed here (`resolve_family`).
type Noted = HashMap<String, (Option<bool>, Option<bool>)>;
static NOTED: std::sync::Mutex<Option<Noted>> = std::sync::Mutex::new(None);

/// The names (lower case) of fonts not installed here that
/// `resolve_family` has given a substitute in this session: widths and
/// faces are kept by the name, so what a file says of such a font later
/// changes nothing (a font is not drawn in one family at the widths of
/// another).
static RESOLVED: std::sync::Mutex<Option<std::collections::HashSet<String>>> = std::sync::Mutex::new(None);

fn resolved(lower: &str) -> bool {
    RESOLVED.lock().is_ok_and(|g| g.as_ref().is_some_and(|s| s.contains(lower)))
}

/// A file says that the font `name` is a typewriter font (`fixed`) or a
/// proportional one.  The first file to say it is believed, and none
/// once the font has its substitute.
pub fn note_pitch(name: &str, fixed: bool) {
    let l = name.to_lowercase();
    if resolved(&l) {
        return;
    }
    if let Ok(mut g) = NOTED.lock() {
        g.get_or_insert_with(HashMap::new).entry(l).or_default().0.get_or_insert(fixed);
        NOTES.set(NOTES.get() + 1);
    }
}

/// A file says that the font `name` is sans serif (`sans`) or has serifs
/// (believed as `note_pitch`).
pub fn note_sans(name: &str, sans: bool) {
    let l = name.to_lowercase();
    if resolved(&l) {
        return;
    }
    if let Ok(mut g) = NOTED.lock() {
        g.get_or_insert_with(HashMap::new).entry(l).or_default().1.get_or_insert(sans);
        NOTES.set(NOTES.get() + 1);
    }
}

/// How often a file has said something of a font that has no substitute
/// yet (`note_pitch`, `note_sans`).  (Under test for each thread: the
/// tests run at the same time in one process.)
static NOTES: crate::doc::Setting = crate::doc::Setting::new(0);

/// A number that changes whenever what the files said of the fonts may
/// have changed: a layout made before is not continued after it
/// (`layout::relayout_edit`).
pub fn notes_gen() -> usize {
    NOTES.get()
}

fn noted(lower: &str) -> (Option<bool>, Option<bool>) {
    NOTED.lock().ok().and_then(|g| g.as_ref()?.get(lower).copied()).unwrap_or_default()
}

/// The font table of a Word document (`word/fontTable.xml`): the family
/// (roman, swiss, modern) and the pitch of each font are noted.
pub fn note_font_table(xml: &str) {
    for f in xml.split("<w:font ").skip(1) {
        let val = |tag: &str| f.split(tag).nth(1).and_then(|r| r.split("w:val=\"").nth(1)).and_then(|r| r.split('"').next());
        let Some(name) = f.split("w:name=\"").nth(1).and_then(|r| r.split('"').next()) else { continue };
        let name = name.replace("&amp;", "&");
        match val("<w:pitch ") {
            Some("fixed") => note_pitch(&name, true),
            Some("variable") => note_pitch(&name, false),
            _ => {}
        }
        match val("<w:family ") {
            Some("swiss") => note_sans(&name, true),
            Some("roman") => note_sans(&name, false),
            Some("modern") if val("<w:pitch ") != Some("variable") => note_pitch(&name, true),
            _ => {}
        }
    }
}

/// A printer font known by its name as a typewriter font: "Prestige
/// Elite", "Courier 10cpi", "Letter Gothic", "Line Printer 16.67cpi" …
/// (the "PS" faces of a dot matrix printer are proportional).
pub fn typewriter_name(name: &str) -> bool {
    let l = name.to_lowercase();
    if l.ends_with(" ps") || l.contains(" ps ") || l.contains("proportional") {
        return false;
    }
    // (short names as whole words: not "Tropical", "Epica", "Socrates")
    ["courier", "line printer", "lineprinter", "line draw", "letter gothic", "prestige", "cpi", "orator", "typewriter", "monospac", "terminal", "consolas", "console", "fixedsys", "menlo", "monaco"].iter().any(|x| l.contains(x))
        || l.split(' ').any(|w| w == "mono")
        || l.split(|c: char| !c.is_alphabetic()).any(|w| ["pica", "elite", "pitch", "ocr", "draft"].contains(&w))
}

/// A typewriter font, by what a file said of it or else by its name.
pub fn typewriter(name: &str) -> bool {
    noted(&name.to_lowercase()).0.unwrap_or_else(|| typewriter_name(name))
}

/// Map a font name to an installed family.  Old WordPerfect documents use
/// printer font names like "Courier 10pt 10 Pitch", "Times Roman 12pt",
/// "Helv 10pt", "Dutch Roman" — map those to the Windows equivalents: a
/// typewriter font to Courier New, a sans serif one to Arial, any other
/// to Times New Roman.  What the file said of the font (`note_pitch`)
/// comes before what its name suggests.
pub fn resolve_family(name: &str) -> String {
    let fams = families();
    if fams.iter().any(|f| f.eq_ignore_ascii_case(name)) {
        return name.to_string();
    }
    let l = name.to_lowercase();
    // (from here on no file changes what this font is)
    if let Ok(mut g) = RESOLVED.lock() {
        let set = g.get_or_insert_with(Default::default);
        if !set.contains(&l) {
            set.insert(l.clone());
        }
    }
    let pick = |cands: &[&str]| cands.iter().find(|c| fams.iter().any(|f| f.eq_ignore_ascii_case(c))).map(|c| c.to_string());
    let fixed = typewriter(&l);
    let mapped = if fixed {
        pick(&["Courier New", "Courier", "Liberation Mono", "DejaVu Sans Mono"])
    } else if let Some(sans) = noted(&l).1 {
        if sans { pick(&["Arial", "Liberation Sans"]) } else { pick(&["Times New Roman", "Liberation Serif"]) }
    } else if l.contains("helv") || l.contains("swiss") || l.contains("univers") || l.contains("arial") || l.contains("sans") || l.contains("optima") || l.contains("gothic") || l.contains("avant garde") || l.contains("futura") || l.contains("geneva") || l.contains("eurostile") {
        pick(&["Arial", "Liberation Sans"])
    } else if l.contains("times") || l.contains("roman") || l.contains("dutch") || l.contains("tms") || l.contains("century") || l.contains("serif") {
        pick(&["Times New Roman", "Liberation Serif"])
    } else if l.contains("symbol") {
        pick(&["Symbol"])
    } else if l.contains("garamond") {
        pick(&["Garamond", "Times New Roman"])
    } else {
        None
    };
    if let Some(m) = mapped {
        return m;
    }
    // longest installed family that the name starts with ("Arial 12pt")
    // (a proportional font is not "Courier" for its name: "Courier PS"
    // where a font Courier is installed, as on macOS)
    if let Some(f) = fams.iter().filter(|f| l.starts_with(&f.to_lowercase()) && (fixed || !typewriter_name(f))).max_by_key(|f| f.len()) {
        return f.clone();
    }
    // a font without a name of its own is the typewriter font, as it was;
    // any other the serif one
    if l.is_empty() || l.starts_with("font #") {
        return pick(&["Courier New"]).unwrap_or_else(|| name.to_string());
    }
    pick(&["Times New Roman", "Liberation Serif", "Courier New"]).unwrap_or_else(|| name.to_string())
}

/// Best face for a family name (+ bold/italic).
pub fn find_face(family: &str, bold: bool, italic: bool) -> Option<&'static FontFace> {
    let family = &resolve_family(family);
    let cands: Vec<&FontFace> = installed().iter().filter(|f| f.family.eq_ignore_ascii_case(family)).collect();
    if cands.is_empty() {
        return None;
    }
    let want = |f: &FontFace| {
        let s = f.style.to_lowercase();
        let b = s.contains("bold");
        let i = s.contains("italic") || s.contains("oblique");
        (b == bold) as i32 * 2 + (i == italic) as i32 * 2 + (s == "regular" || s == "normal" || s == "book") as i32
    };
    cands.into_iter().max_by_key(|f| want(f))
}

// ------------------------------------------------------------ font loading

/// Take the Macintosh character maps out of face `index` of a font file,
/// if it also has a Unicode one; true if any were removed.  fontdue merges
/// all the maps, later ones winning, and reads their codes as Unicode:
/// Apple's fonts (Helvetica, Courier, Menlo …) list Mac Roman last, so 'é'
/// would find another glyph.  (Windows fonts list their Unicode map last.)
fn drop_mac_cmaps(data: &mut [u8], index: u32) -> bool {
    let base = if data.starts_with(b"ttcf") {
        match be32(data, 12 + index as usize * 4) {
            Some(o) => o as usize,
            None => return false,
        }
    } else {
        0
    };
    let num = be16(data, base + 4).unwrap_or(0) as usize;
    let Some(table) = (0..num).map(|i| base + 12 + i * 16).find(|&r| data.get(r..r + 4) == Some(b"cmap")) else { return false };
    let Some(t) = be32(data, table + 8).map(|o| o as usize) else { return false };
    let count = be16(data, t + 2).unwrap_or(0) as usize;
    if data.get(t + 4..t + 4 + count * 8).is_none() {
        return false;
    }
    // (platform, encoding) of each record; (0, 5) only holds variation sequences
    let ids: Vec<(u16, u16)> = (0..count).map(|i| (be16(data, t + 4 + i * 8).unwrap_or(0), be16(data, t + 6 + i * 8).unwrap_or(0))).collect();
    if !ids.iter().any(|&(p, e)| (p == 0 && e != 5) || (p == 3 && (e == 1 || e == 10))) {
        return false;
    }
    let mut kept = 0;
    for (i, &(platform, _)) in ids.iter().enumerate() {
        if platform != 1 {
            data.copy_within(t + 4 + i * 8..t + 12 + i * 8, t + 4 + kept * 8);
            kept += 1;
        }
    }
    data[t + 2..t + 4].copy_from_slice(&(kept as u16).to_be_bytes());
    kept < count
}

/// Parse face `index` of an installed font file.  Use this, not
/// `fontdue::Font::from_bytes`, so characters map to the right glyphs.
pub fn load_font(mut data: Vec<u8>, index: u32) -> Option<fontdue::Font> {
    let parse = |data: &[u8]| fontdue::Font::from_bytes(data, fontdue::FontSettings { collection_index: index, ..Default::default() }).ok();
    let original = data.clone();
    if !drop_mac_cmaps(&mut data, index) {
        return parse(&data);
    }
    let font = parse(&data)?;
    // Symbol, Zapf Dingbats …: only the Mac map puts their signs on the
    // keyboard's letters, so these keep it
    if font.lookup_glyph_index('A') == 0 && font.lookup_glyph_index('a') == 0 {
        return parse(&original);
    }
    Some(font)
}

// ------------------------------------------------- CJK font substitution

thread_local! {
    static GLYPH_FONTS: RefCell<HashMap<String, Option<fontdue::Font>>> = RefCell::new(HashMap::new());
}

/// Does the installed font `family` have a glyph for `ch`?
pub fn has_glyph(family: &str, ch: char) -> bool {
    GLYPH_FONTS.with(|m| {
        let mut m = m.borrow_mut();
        let f = m.entry(family.to_lowercase()).or_insert_with(|| {
            let face = find_face(family, false, false)?;
            let data = std::fs::read(&face.path).ok()?;
            load_font(data, face.index)
        });
        f.as_ref().is_some_and(|f| f.lookup_glyph_index(ch) != 0)
    })
}

/// The font a character is printed with: the document font, or for
/// Chinese/Japanese/Korean characters it lacks, a Windows CJK font
/// (Microsoft YaHei, Yu Gothic, Malgun Gothic …), as Word does.
/// Symbols and letters past Latin it lacks (☜, ☞, …) come from the first
/// font of `SYMBOL_FONTS` that has them, so every printer draws them: a
/// Windows printer does not look for them in other fonts by itself.
pub fn font_for_char(family: &str, ch: char, jp: bool) -> String {
    if crate::cjk::is_cjk(ch) && !has_glyph(family, ch) {
        if let Some(f) = crate::cjk::fallback_family(ch, jp) {
            return f.to_string();
        }
    } else if needs_fallback_check(ch) && !has_glyph(&resolve_family(family), ch) {
        if let Some(f) = SYMBOL_FONTS.iter().find(|f| has_glyph(f, ch)) {
            return f.to_string();
        }
    }
    family.to_string()
}

/// Fonts tried for a character the document's font lacks (as the screen
/// and the PDF writer try them).
pub const SYMBOL_FONTS: [&str; 9] = ["Courier New", "Arial", "Segoe UI Symbol", "Arial Unicode MS", "DejaVu Sans", "FreeSerif", "Noto Sans Hebrew", "Noto Sans Arabic", "Noto Sans Symbols"];

/// Characters worth a look for another font: anything past the Latin
/// letters every text font has.
pub fn needs_fallback_check(ch: char) -> bool {
    (ch as u32) > 0x24F && !crate::cjk::is_cjk(ch)
}

// ----------------------------------------------------------------- metrics

/// Widths from the real TrueType font, so line breaks match the printout.
pub struct TtfMetrics {
    fonts: RefCell<HashMap<String, Option<fontdue::Font>>>,
}

/// family → (fast table for chars < 0x500, other chars)
type Advances = HashMap<String, (Vec<f32>, HashMap<char, f32>)>;

thread_local! {
    static ADV: RefCell<Advances> = RefCell::new(HashMap::new());
    /// small capitals and other figures by family, the attributes that
    /// count and character (None: as `ADV`)
    static SMALL: RefCell<HashMap<(String, u32, char), Option<f32>>> = RefCell::new(HashMap::new());
}

impl TtfMetrics {
    pub fn new() -> TtfMetrics {
        TtfMetrics { fonts: RefCell::new(HashMap::new()) }
    }

    fn compute(&self, family: &str, ch: char) -> Option<f32> {
        let mut fonts = self.fonts.borrow_mut();
        let f = fonts.entry(family.to_lowercase()).or_insert_with(|| {
            let face = find_face(family, false, false)?;
            let data = std::fs::read(&face.path).ok()?;
            load_font(data, face.index)
        });
        let font = f.as_ref()?;
        Some(if font.lookup_glyph_index(ch) == 0 && ch != ' ' {
            // printed with a CJK fallback font: full width
            if crate::cjk::is_wide(ch) {
                return Some(1.0);
            }
            let own = font.metrics('n', 1000.0).advance_width / 1000.0;
            let fixed = font.metrics('i', 1000.0).advance_width == font.metrics('W', 1000.0).advance_width;
            drop(fonts);
            // printed from another font (`font_for_char`): as wide as it is
            // there, in a typewriter font at least the pitch
            let other = if needs_fallback_check(ch) { font_for_char(family, ch, false) } else { family.to_string() };
            if other == family {
                return Some(own);
            }
            let w = self.compute(&other, ch).unwrap_or(own);
            if fixed { w.max(own) } else { w }
        } else {
            font.metrics(ch, 1000.0).advance_width / 1000.0
        })
    }

    fn advance_em(&self, family: &str, ch: char) -> Option<f32> {
        // no allocation on the hot path: look up by &str, then by char
        // (the widths found are kept for every window of the program, not
        // by each: they are the font's; a new window, and each of the nine
        // at the start, looked every one up again, some 40 ms each)
        let known = ADV.with(|adv| {
            let adv = adv.borrow();
            let (table, other) = adv.get(family)?;
            let c = ch as usize;
            if c < table.len() {
                let v = table[c];
                if v >= 0.0 {
                    return Some(Some(v));
                }
                if v == -2.0 {
                    return Some(None);
                }
                None
            } else {
                other.get(&ch).map(|v| Some(*v))
            }
        });
        if let Some(v) = known {
            return v;
        }
        let a = self.compute(family, ch);
        ADV.with(|adv| {
            let mut adv = adv.borrow_mut();
            let entry = adv.entry(family.to_string()).or_insert_with(|| (vec![-1.0; 0x500], HashMap::new()));
            let c = ch as usize;
            if c < entry.0.len() {
                entry.0[c] = a.unwrap_or(-2.0);
            } else if let Some(v) = a {
                entry.1.insert(ch, v);
            }
        });
        a
    }
}

impl Metrics for TtfMetrics {
    fn width(&self, font: &FontSpec, size_cpt: u32, ch: char) -> i32 {
        let em_wpu = size_cpt as f32 * 12.0 / 72.0; // cpt*1200/7200
        match self.advance_em(&font.name, ch) {
            Some(a) => (a * em_wpu).round() as i32,
            None => (em_wpu * 0.6).round() as i32,
        }
    }

    fn small_cap(&self, font: &FontSpec, size_cpt: u32, attrs: AttrSet, ch: char) -> i32 {
        if !crate::smallcaps::reshapes(attrs, ch) {
            return self.width(font, size_cpt, ch);
        }
        let look = AttrSet(attrs.0 & (AttrSet::FORMS | Attr::SmallCaps.bit() | Attr::Bold.bit() | Attr::Italic.bit()));
        let key = (font.name.clone(), look.0, ch);
        let small = match SMALL.with(|s| s.borrow().get(&key).copied()) {
            Some(v) => v,
            None => {
                let family = if needs_fallback_check(ch) { font_for_char(&font.name, ch, false) } else { font.name.clone() };
                let v = crate::pagerender::shape_width(&family, look, ch);
                SMALL.with(|s| s.borrow_mut().insert(key, v));
                v
            }
        };
        match small {
            Some(a) => (a * size_cpt as f32 * 12.0 / 72.0).round() as i32,
            None => self.width(font, size_cpt, ch),
        }
    }
}

// --------------------------------------------------------- Base Font list

pub struct FontList {
    names: Vec<String>,
    sel: usize,
    top: usize,
    current: FontSpec,
    search: Option<String>,
    pub set_initial: bool,
    /// The initial font of all new documents (Font Setup).
    pub all_new: bool,
    /// 5.1: Home pressed (Home,Up, Home,Home,Down)
    homes: crate::homenav::HomeKeys,
}

impl FontList {
    pub fn new(current: FontSpec) -> FontList {
        let mut names = crate::fontsetup::visible(families(), &current.name);
        // a font the document names that is not installed (a printer font
        // of WordPerfect) is in the list under its own name, and current
        if !current.name.trim().is_empty() && !current.name.starts_with("Font #") && !names.iter().any(|n| n.eq_ignore_ascii_case(&current.name)) {
            let at = names.iter().position(|n| n.to_lowercase() > current.name.to_lowercase()).unwrap_or(names.len());
            names.insert(at, current.name.clone());
        }
        let sel = names.iter().position(|n| n.eq_ignore_ascii_case(&current.name)).unwrap_or(0);
        FontList { names, sel, top: usize::MAX, current, search: None, set_initial: false, all_new: false, homes: Default::default() }
    }

    /// The first name shown (`usize::MAX` in `top`: not yet placed).  5.1
    /// opens with the current font on the last row of the list.
    fn top_for(&self, vis: usize) -> usize {
        match self.top {
            usize::MAX if crate::dlg::on() => self.sel.saturating_sub(5),
            usize::MAX => (self.sel + 1).saturating_sub(vis.max(1)),
            t => t,
        }
    }

    fn choose(&self, wp: &mut Wp) -> Outcome {
        let Some(name) = self.names.get(self.sel).cloned() else { return Outcome::Close };
        let cur = self.current.size_cpt as f64 / 100.0;
        let initial = self.set_initial;
        let all_new = self.all_new;
        // 5.1 asks for the size under the list, which stays on the screen
        // until a size is given; Cancel goes back to the list (6.2: the
        // box of the size alone)
        let stay = !crate::dlg::on();
        let base = wp.screens.len();
        let mut prompt = Prompt::new("Point size:", &format!("{cur}"), move |wp, s| {
            let s = s?;
            let pts: f64 = s.trim().trim_end_matches("pt").replace(',', ".").parse().ok()?;
            // (real 5.1 wraps a size above 1310 pt around; here such a size is refused)
            if !(1.0..=999.0).contains(&pts) {
                return None;
            }
            let f = FontSpec { name: name.clone(), size_cpt: (pts * 100.0).round() as u32 };
            if all_new {
                crate::setup::change(wp, |s| s.font.initial = Some(f));
            } else if initial {
                let e = wp.ed();
                e.doc.init.font = f;
                e.modified = true;
                e.relayout();
            } else {
                wp.ed().insert_format(crate::doc::Code::Font(f));
            }
            // (the list under the prompt goes with it)
            if stay && wp.screens.len() == base + 1 {
                wp.screens.remove(base);
            }
            wp.after_edit();
            None
        });
        if stay {
            // (5.1: the cursor on the first digit; F7 takes the size as Enter does)
            prompt.pos = 0;
            Outcome::Push(Box::new(SizePrompt(prompt)))
        } else {
            Outcome::Replace(prompt)
        }
        .into_with(wp)
    }
}

/// 5.1's "Point size:" under the font list: F7 answers it as Enter does.
struct SizePrompt(Box<Prompt>);

impl Screen for SizePrompt {
    fn kind(&self) -> crate::ui::ScreenKind {
        self.0.kind()
    }
    fn take_text(&mut self, s: &str) -> bool {
        self.0.take_text(s)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (as in real 5.1: the first character typed replaces the size;
        // after Backspace, Del or an arrow it is put in at the cursor:
        // Backspace then 4 makes 412 of 12)
        let i = if *i == Input::Func(Func::Exit) { Input::Func(Func::Enter) } else { i.clone() };
        self.0.input(wp, &i)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.0.draw(wp, g)
    }
}

trait IntoWith {
    fn into_with(self, wp: &mut Wp) -> Outcome;
}
impl IntoWith for Outcome {
    fn into_with(self, _wp: &mut Wp) -> Outcome {
        self
    }
}

impl Screen for FontList {
    fn full_screen(&self) -> bool {
        true
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        // (the list stays where it is under the mouse: placed before the
        // first click moves the bar, so that a double click takes the name
        // clicked)
        self.top = self.top_for(wp.rows.saturating_sub(4));
        self.sel = n.min(self.names.len().saturating_sub(1));
        if double { self.choose(wp) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.names.len().max(1);
        let vis = wp.rows.saturating_sub(4);
        self.top = self.top_for(vis);
        // (5.1) Home,Up / Home,Down: the first / last font on the screen or
        // a screen further; Home,Home,Up / Down: the first / last font
        if self.search.is_none() && !crate::dlg::on() {
            match self.homes.key(i) {
                crate::homenav::Step::Wait => return Outcome::Keep,
                crate::homenav::Step::Go(nav) => {
                    (self.sel, self.top) = crate::homenav::apply1(nav, self.sel, self.top, self.names.len(), vis);
                    return Outcome::Keep;
                }
                crate::homenav::Step::Pass => {}
            }
        }
        if let Some(s) = &mut self.search {
            match i {
                Input::Char(c) => {
                    s.push(*c);
                    let p = s.to_lowercase();
                    if let Some(k) = self.names.iter().position(|x| x.to_lowercase().starts_with(&p)) {
                        self.sel = k;
                    }
                }
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                // (5.1: Enter only ends the search; 1 Select then takes the font)
                Input::Func(Func::Enter) if !crate::dlg::on() => self.search = None,
                Input::Func(Func::Enter) => {
                    self.search = None;
                    return self.choose(wp);
                }
                _ => self.search = None,
            }
        } else {
            match i {
                Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n - 1),
                Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
                Input::Func(Func::PgDn) | Input::Func(Func::ScreenDown) => self.sel = (self.sel + vis).min(n - 1),
                Input::Func(Func::PgUp) | Input::Func(Func::ScreenUp) => self.sel = self.sel.saturating_sub(vis),
                Input::Char('1') | Input::Func(Func::Enter) => return self.choose(wp),
                // (5.1, measured: S Select too)
                Input::Char('s' | 'S') if !crate::dlg::on() => return self.choose(wp),
                Input::Func(Func::SearchFwd) => self.search = Some(String::new()),
                // (5.1: N Name search, then the name; no further letter does
                // anything there, as in real 5.1)
                Input::Char('n' | 'N') if !crate::dlg::on() => self.search = Some(String::new()),
                Input::Func(Func::Exit) | Input::Func(Func::Cancel) | Input::Char('0') => return Outcome::Close,
                // (5.1: Space leaves the list too, measured; Ctrl-F8 does nothing)
                Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
                Input::Char(c) if !c.is_ascii_digit() && crate::dlg::on() => {
                    // typing a name searches incrementally (Name Search)
                    let s = c.to_string();
                    let p = s.to_lowercase();
                    if let Some(k) = self.names.iter().position(|x| x.to_lowercase().starts_with(&p)) {
                        self.sel = k;
                    }
                    self.search = Some(s);
                }
                _ => {}
            }
        }
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + vis {
            self.top = self.sel + 1 - vis;
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        // (5.1 as real 5.1 shows it: "Document: Initial Font"; the names at
        // column 2 behind a `*` at column 0 for the current font, a bar of
        // 62 columns on the chosen one, and the cursor at its start)
        let five = !crate::dlg::on();
        g.text(0, 0, if self.all_new { "Initial Font (all new documents)" } else if self.set_initial { if five { "Document: Initial Font" } else { "Document Initial Font" } } else { "Base Font" }, wp.strong());
        let vis = g.rows.saturating_sub(4);
        let top = self.top_for(vis);
        let mut on_sel = None;
        for (r, name) in self.names.iter().enumerate().skip(top).take(vis) {
            let y = 2 + r - top;
            let mark = if name.eq_ignore_ascii_case(&self.current.name) { '*' } else { ' ' };
            let s = format!("{mark} {name}");
            let look = if r == self.sel { wp.theme.block } else { st };
            if five {
                if r == self.sel {
                    g.fill_row(y, 0, 62.min(g.cols), ' ', look);
                    on_sel = Some(y);
                }
                g.text(0, y, &s, look);
            } else {
                g.text(1, y, &s, look);
            }
            wp.hit(y, 0, g.cols, crate::ui::HitAction::Select(r));
        }
        if self.names.is_empty() {
            g.text(2, 3, "No TrueType/OpenType fonts were found.", st);
        }
        let fr = g.rows - 1;
        if let Some(s) = &self.search {
            if five {
                // (what is typed at the left, the hint from column 38)
                let c = g.text(0, fr, s, st);
                g.text(38.max(c + 1), fr, "(Name Search; Enter or arrows to Exit)", st);
            } else {
                g.text(0, fr, &format!("(Name Search; Enter or arrows to Exit) {s}"), st);
            }
        } else {
            let c = g.text_menu(0, fr, "1 ~Select; N ~Name search: ", st, wp.theme.bold);
            g.text(c, fr, "1", wp.strong());
            g.cursor = Some((c, fr));
        }
        if let Some(y) = on_sel {
            g.cursor = Some((0, y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bare font file whose only table is a 'cmap' with these records.
    fn font_with_cmaps(records: &[(u16, u16)]) -> Vec<u8> {
        let mut b = vec![0u8; 28];
        b[4..6].copy_from_slice(&1u16.to_be_bytes());
        b[12..16].copy_from_slice(b"cmap");
        b[20..24].copy_from_slice(&28u32.to_be_bytes());
        b.extend([0, 0]);
        b.extend((records.len() as u16).to_be_bytes());
        for (i, &(p, e)) in records.iter().enumerate() {
            b.extend(p.to_be_bytes());
            b.extend(e.to_be_bytes());
            b.extend((100 + i as u32).to_be_bytes());
        }
        b
    }

    /// The (platform, encoding, offset) records left in such a file.
    fn cmaps(b: &[u8]) -> Vec<(u16, u16, u32)> {
        (0..be16(b, 30).unwrap() as usize).map(|i| (be16(b, 32 + i * 8).unwrap(), be16(b, 34 + i * 8).unwrap(), be32(b, 36 + i * 8).unwrap())).collect()
    }

    #[test]
    fn mac_cmaps_go_only_when_there_is_a_unicode_one() {
        let kept = |records: &[(u16, u16)]| {
            let mut b = font_with_cmaps(records);
            drop_mac_cmaps(&mut b, 0);
            cmaps(&b)
        };
        // Apple's order, and Windows'
        assert_eq!(kept(&[(0, 3), (1, 0), (1, 29)]), [(0, 3, 100)]);
        assert_eq!(kept(&[(0, 3), (1, 0), (3, 1)]), [(0, 3, 100), (3, 1, 102)]);
        assert_eq!(kept(&[(1, 0), (3, 10)]), [(3, 10, 101)]);
        // no Unicode map (symbol fonts; variation sequences alone): unchanged
        assert_eq!(kept(&[(1, 0), (3, 0)]), [(1, 0, 100), (3, 0, 101)]);
        assert_eq!(kept(&[(0, 5), (1, 0)]), [(0, 5, 100), (1, 0, 101)]);
        // damaged files must not panic
        let whole = font_with_cmaps(&[(0, 3), (1, 0)]);
        for n in 0..whole.len() {
            drop_mac_cmaps(&mut whole[..n].to_vec(), 0);
        }
        drop_mac_cmaps(&mut b"ttcf".to_vec(), 7);
    }

    /// Symbol's Unicode map has no Latin letters; typing 'a' must still
    /// give its alpha.
    #[cfg(target_os = "macos")]
    #[test]
    fn symbol_fonts_keep_their_letters() {
        for family in ["Symbol", "Zapf Dingbats"] {
            if find_face(family, false, false).is_some() {
                assert!(has_glyph(family, 'a') && has_glyph(family, 'A'), "{family}");
            }
        }
    }

    /// Apple's fonts list Mac Roman after Unicode; accented letters must
    /// still be the Unicode map's.
    #[cfg(target_os = "macos")]
    #[test]
    fn accented_letters_in_apple_fonts() {
        let metrics = TtfMetrics::new();
        for family in ["Helvetica", "Courier", "Menlo", "Times"] {
            let Some(face) = find_face(family, false, false) else { continue };
            let font = load_font(std::fs::read(&face.path).unwrap(), face.index).unwrap();
            let spec = FontSpec { name: family.to_string(), size_cpt: 1200 };
            for (accented, base) in [('é', 'e'), ('É', 'E'), ('à', 'a'), ('ñ', 'n'), ('ü', 'u'), ('Ç', 'C')] {
                assert!(has_glyph(family, accented), "{family} {accented}");
                assert_eq!(metrics.width(&spec, 1200, accented), metrics.width(&spec, 1200, base), "{family} {accented}");
                let (a, b) = (font.metrics(accented, 200.0), font.metrics(base, 200.0));
                assert_eq!(a.advance_width, b.advance_width, "{family} {accented}");
                // the same letter plus a mark above or below it
                assert!(a.width.abs_diff(b.width) <= 20 && a.height > b.height + 10, "{family} {accented}: {a:?} {b:?}");
            }
        }
    }

    fn shown(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn font_codes(wp: &Wp) -> Vec<FontSpec> {
        wp.ed_ref().doc.els.iter().filter_map(|e| if let crate::doc::El::Code(crate::doc::Code::Font(f)) = e { Some(f.clone()) } else { None }).collect()
    }

    /// The 5.1 Base Font list as real 5.1 shows it (round 2.0.10): names at
    /// column 2, `*` at column 0, the current font on the last row when the
    /// list opens, the cursor at the start of the chosen row; Name Search
    /// with what is typed at the left and the hint at column 38, Enter only
    /// ends it; "Point size:" with the cursor on the first digit, and F7
    /// takes the size as Enter does.
    #[test]
    fn base_font_list_as_in_51() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let names: Vec<String> = (0..40).map(|k| format!("Font {k:02}")).collect();
        let mut l = FontList::new(FontSpec { name: "Font 30".into(), size_cpt: 1200 });
        l.names = names.clone();
        l.sel = 30;
        wp.push(Box::new(l));
        let grid = |wp: &Wp| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g
        };
        let s = shown(&wp);
        let rows: Vec<&str> = s.lines().collect();
        assert_eq!(rows[0], "Base Font");
        assert_eq!(rows[2], "  Font 10");
        assert_eq!(rows[22], "* Font 30", "{s}");
        assert_eq!(rows[24], "1 Select; N Name search: 1");
        let g = grid(&wp);
        assert_eq!(g.cursor, Some((0, 22)));
        assert!((0..62).all(|c| g.get(c, 22).unwrap().bg == wp.theme.block.bg) && g.get(62, 22).unwrap().bg != wp.theme.block.bg);
        // Name Search: what is typed, the hint at column 38; Enter ends it only
        wp.input(Input::Char('N'));
        for c in "Font 0".chars() {
            wp.input(Input::Char(c));
        }
        let s = shown(&wp);
        assert_eq!(s.lines().nth(24).unwrap(), format!("Font 0{}(Name Search; Enter or arrows to Exit)", " ".repeat(32)));
        assert_eq!(grid(&wp).cursor.map(|c| c.0), Some(0));
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.screens.len(), 1);
        assert_eq!(shown(&wp).lines().nth(24).unwrap(), "1 Select; N Name search: 1");
        // 1 Select: the size asked with the cursor on its first digit; F7 takes it
        wp.input(Input::Char('1'));
        let g = grid(&wp);
        assert!(shown(&wp).lines().nth(24).unwrap().starts_with("Point size: 12"));
        assert_eq!(g.cursor, Some((12, 24)));
        for c in "14".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens(), "{}", shown(&wp));
        assert_eq!(font_codes(&wp), [FontSpec { name: "Font 00".into(), size_cpt: 1400 }]);
    }

    /// Issue 27: in 5.1 the font list stays on the screen while "Point
    /// size:" is asked at its bottom; the size given, the screen it came
    /// from is back; Cancel goes back to the list with nothing changed.
    #[test]
    fn point_size_is_asked_over_the_font_list() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let list = |wp: &Wp, initial: bool| {
            let mut l = FontList::new(wp.ed_ref().doc.init.font.clone());
            l.names = vec!["Alpha Sans".into(), "Beta Serif".into()];
            l.sel = 1;
            l.top = 0;
            l.set_initial = initial;
            Box::new(l)
        };
        // Ctrl-F8 4 from the document
        wp.push(list(&wp, false));
        wp.input(Input::Func(Func::Enter));
        let s = shown(&wp);
        assert!(s.starts_with("Base Font") && s.contains("Beta Serif") && s.lines().last().unwrap().starts_with("Point size:"), "{s}");
        // Cancel: the list again, nothing inserted
        wp.input(Input::Func(Func::Cancel));
        assert_eq!(wp.screens.len(), 1);
        let s = shown(&wp);
        assert!(s.starts_with("Base Font") && s.lines().last().unwrap().starts_with("1 Select"), "{s}");
        assert!(font_codes(&wp).is_empty());
        // a size not possible: the list again
        wp.input(Input::Func(Func::Enter));
        for c in "abc".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.screens.len(), 1);
        assert!(font_codes(&wp).is_empty());
        // 14: the font code, back in the document
        wp.input(Input::Func(Func::Enter));
        for c in "14".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens(), "{}", shown(&wp));
        assert_eq!(font_codes(&wp), [FontSpec { name: "Beta Serif".into(), size_cpt: 1400 }]);
        // from Format: Document (Initial Base Font): back there
        wp.input(Input::Func(Func::Format));
        wp.input(Input::Char('3'));
        let under = shown(&wp);
        assert!(under.contains("Format: Document"), "{under}");
        wp.push(list(&wp, true));
        wp.input(Input::Func(Func::Enter));
        assert!(shown(&wp).starts_with("Document: Initial Font"), "{}", shown(&wp));
        for c in "9".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        assert!(shown(&wp).contains("Format: Document"), "{}", shown(&wp));
        assert_eq!(wp.ed_ref().doc.init.font, FontSpec { name: "Beta Serif".into(), size_cpt: 900 });
        wp.close_menus();
        // the 6.2 interface: the size box over the document, as before
        crate::dlg::set(true);
        wp.push(list(&wp, false));
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.screens.len(), 1);
        crate::dlg::set(false);
    }

    /// A 5.1 Base Font list of 40 names, the current font the 31st.
    fn list51() -> (Wp, Vec<String>) {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let mut names: Vec<String> = (0..38).map(|k| format!("Font {k:02}")).collect();
        names.insert(20, "Noto Sans".into());
        names.insert(30, "Times New Roman".into());
        let mut l = FontList::new(FontSpec { name: "Times New Roman".into(), size_cpt: 1200 });
        l.names = names.clone();
        l.sel = 30;
        wp.push(Box::new(l));
        (wp, names)
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(match c {
                '\n' => Input::Func(Func::Enter),
                '\u{8}' => Input::Func(Func::Backspace),
                '\u{7f}' => Input::Func(Func::Del),
                c => Input::Char(c),
            });
        }
    }

    /// Second review of 2.0.10, findings 4 and 5, measured on real 5.1
    /// (Ctrl-F8 4, the font list with Times New Roman current at 12pt):
    /// a letter other than N and S (1 Select, measured in 2.0.12: "times"
    /// asks for the size at its s) does nothing; N, the name, Enter ends Name
    /// Search, then "14" is 1 Select and 4 for the size: 4pt; at "Point
    /// size: 12" the first character typed replaces the size ("14": 14pt),
    /// Backspace then 4 puts the 4 in front (412pt), Del takes the 1 (2pt),
    /// "abc" and a size above 999 go back to the list with nothing done.
    #[test]
    fn base_font_keys_as_real_51() {
        let size = |seq: &str| -> (Vec<FontSpec>, bool) {
            let (mut wp, _) = list51();
            keys(&mut wp, seq);
            (font_codes(&wp), wp.has_screens())
        };
        let times = |cpt| FontSpec { name: "Times New Roman".into(), size_cpt: cpt };
        // letters do nothing; Enter selects the font of the bar
        assert_eq!(size("time\n14\n"), (vec![times(1400)], false));
        assert_eq!(size("times\n"), (vec![times(1200)], false));
        assert_eq!(size("xyz\n\n"), (vec![times(1200)], false));
        // N, the name, Enter, then 14 Enter
        assert_eq!(size("ntimes\n14\n"), (vec![times(400)], false));
        assert_eq!(size("nnoto\n\n\n"), (vec![FontSpec { name: "Noto Sans".into(), size_cpt: 1200 }], false));
        assert_eq!(size("1\u{8}4\n"), (vec![times(41200)], false));
        assert_eq!(size("1\u{7f}\n"), (vec![times(200)], false));
        assert_eq!(size("1abc\n"), (vec![], true));
        assert_eq!(size("15000\n"), (vec![], true));
        // the letter left the list where it was, the bar on the font
        let (mut wp, _) = list51();
        keys(&mut wp, "t");
        let s = shown(&wp);
        assert_eq!(s.lines().nth(24).unwrap(), "1 Select; N Name search: 1", "{s}");
        assert_eq!(s.lines().nth(22).unwrap(), "* Times New Roman", "{s}");
    }

    /// Finding 3: the first click in the list does not make it jump, so
    /// that a double click takes the name clicked (5.1 and 6.2).
    #[test]
    fn a_click_in_the_font_list_keeps_it_still() {
        for on62 in [false, true] {
            let (mut wp, names) = list51();
            crate::dlg::set(on62);
            let rows = |wp: &Wp| shown(wp).lines().map(str::to_string).collect::<Vec<_>>();
            let before = rows(&wp);
            let y = 5;
            let name = before[y].trim_start_matches(['*', ' ']).to_string();
            assert!(names.contains(&name), "{on62}: {}", before.join("\n"));
            let col = if on62 { 4 } else { 3 };
            wp.mouse(crate::ui::MouseKind::Down, col, y);
            assert_eq!(rows(&wp)[2..20], before[2..20], "{on62}: the list moved");
            wp.mouse(crate::ui::MouseKind::Double, col, y);
            if !on62 {
                keys(&mut wp, "\n");
            } else {
                wp.input(Input::Func(Func::Enter));
            }
            assert_eq!(font_codes(&wp).first().map(|f| f.name.clone()), Some(name), "{on62}: {}", shown(&wp));
            crate::dlg::set(false);
        }
    }
}
