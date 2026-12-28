//! Printing on macOS: the pages are drawn into a PDF with Core Graphics and
//! Core Text, and the PDF is handed to a CUPS printer.  "macOS: PDF to
//! Desktop" keeps the PDF instead.  Like the Windows code, this calls the
//! system libraries directly.

use crate::doc::Attr;
use crate::page::{Page, Run};
use crate::smallcaps::{Form, SHRINK};
use std::collections::HashMap;
use std::ffi::{CStr, CString, OsString, c_char, c_int, c_void};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// The Select Printer entry that saves a PDF instead of printing.
pub const PDF_DESKTOP: &str = "macOS: PDF to Desktop";

/// Points per WPU (1/1200 inch).
const PT: f64 = 72.0 / 1200.0;

// ---------------------------------------------------------------- printers

#[repr(C)]
struct CupsOption {
    name: *mut c_char,
    value: *mut c_char,
}

#[repr(C)]
struct CupsDest {
    name: *mut c_char,
    instance: *mut c_char,
    is_default: c_int,
    num_options: c_int,
    options: *mut CupsOption,
}

#[link(name = "cups")]
unsafe extern "C" {
    fn cupsGetDests(dests: *mut *mut CupsDest) -> c_int;
    fn cupsFreeDests(num: c_int, dests: *mut CupsDest);
    fn cupsGetOption(name: *const c_char, num: c_int, options: *mut CupsOption) -> *const c_char;
    fn cupsAddOption(name: *const c_char, value: *const c_char, num: c_int, options: *mut *mut CupsOption) -> c_int;
    fn cupsFreeOptions(num: c_int, options: *mut CupsOption);
    fn cupsPrintFile(printer: *const c_char, filename: *const c_char, title: *const c_char, num: c_int, options: *mut CupsOption) -> c_int;
    fn cupsLastErrorString() -> *const c_char;
}

struct Printer {
    /// The name shown in macOS (the printer's description).
    label: String,
    /// The CUPS queue name.
    queue: String,
    is_default: bool,
}

unsafe fn text(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

fn printers() -> Vec<Printer> {
    let mut list = vec![];
    unsafe {
        let mut dests: *mut CupsDest = std::ptr::null_mut();
        let n = cupsGetDests(&mut dests);
        for i in 0..n.max(0) as usize {
            let d = &*dests.add(i);
            if !d.instance.is_null() {
                continue; // saved option sets, not printers of their own
            }
            let queue = text(d.name);
            let info = text(cupsGetOption(c"printer-info".as_ptr(), d.num_options, d.options));
            let label = if info.trim().is_empty() { queue.clone() } else { info };
            list.push(Printer { label, queue, is_default: d.is_default != 0 });
        }
        cupsFreeDests(n, dests);
    }
    make_unique(&mut list);
    list.sort_by_key(|p| p.label.to_lowercase());
    list
}

/// Two queues may share a description: add the queue name to those.
fn make_unique(list: &mut [Printer]) {
    let mut count: HashMap<String, u32> = HashMap::new();
    for p in list.iter() {
        *count.entry(p.label.clone()).or_default() += 1;
    }
    for p in list.iter_mut() {
        if count[&p.label] > 1 || p.label == PDF_DESKTOP {
            p.label = format!("{} ({})", p.label, p.queue);
        }
    }
}

// A label can change when another printer is added or removed (see
// make_unique), so the settings keep the queue name.

/// What to save in the settings for the printer shown as `label`.
pub fn saved_name(label: &str) -> String {
    queue_for(&printers(), label)
}

/// The label of the printer saved in the settings as `saved`.
pub fn shown_name(saved: &str) -> String {
    label_for(&printers(), saved)
}

fn queue_for(list: &[Printer], label: &str) -> String {
    list.iter().find(|p| p.label == label).map_or_else(|| label.to_string(), |p| p.queue.clone())
}

fn label_for(list: &[Printer], saved: &str) -> String {
    if saved == PDF_DESKTOP {
        return saved.to_string();
    }
    match list.iter().find(|p| p.queue == saved) {
        Some(p) => p.label.clone(),
        // marked, so that it can't pass for another printer's label
        None => format!("{saved} (not installed)"),
    }
}

pub fn default_printer() -> Option<String> {
    printers().into_iter().find(|p| p.is_default).map(|p| p.label)
}

/// The installed printers, followed by "PDF to Desktop".
pub fn list_printers() -> Vec<String> {
    let mut v: Vec<String> = printers().into_iter().map(|p| p.label).collect();
    v.push(PDF_DESKTOP.to_string());
    v
}

pub fn print_pages(printer: &str, title: &str, pages: &[Page]) -> Result<(), String> {
    crate::print::spooler_gate()?;
    let queue = printers().into_iter().find(|p| p.label == printer).map(|p| p.queue);
    let Some(queue) = queue else {
        // short: the status line shows only 42 characters
        return Err("reselect printer".to_string());
    };
    let queue = cstring(&queue);
    let name = job_title(title);
    let title = cstring(&name);
    // A CUPS job has one paper size, so a change of [Paper Sz/Typ] starts a
    // new job.  Orientation alone does not: CUPS turns each page to fit.
    for batch in pages.chunk_by(|a, b| media_name(a.width, a.height) == media_name(b.width, b.height)) {
        let pdf = TempPdf::new(&name, batch)?;
        let file = CString::new(pdf.0.as_os_str().as_encoded_bytes()).map_err(|_| "bad temporary file name".to_string())?;
        let media = cstring(&media_name(batch[0].width, batch[0].height));
        unsafe {
            let mut options: *mut CupsOption = std::ptr::null_mut();
            let mut n = cupsAddOption(c"media".as_ptr(), media.as_ptr(), 0, &mut options);
            // the PDF is the paper size already: print it at 100%
            n = cupsAddOption(c"print-scaling".as_ptr(), c"none".as_ptr(), n, &mut options);
            // [Dbl-Sided Print]
            match crate::pagex::job_duplex() {
                1 => n = cupsAddOption(c"sides".as_ptr(), c"two-sided-long-edge".as_ptr(), n, &mut options),
                2 => n = cupsAddOption(c"sides".as_ptr(), c"two-sided-short-edge".as_ptr(), n, &mut options),
                _ => {}
            }
            // CUPS copies the file into its queue before returning
            let job = cupsPrintFile(queue.as_ptr(), file.as_ptr(), title.as_ptr(), n, options);
            cupsFreeOptions(n, options);
            if job == 0 {
                return Err(text(cupsLastErrorString()));
            }
        }
    }
    Ok(())
}

fn cstring(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

/// The CUPS paper name for a page of `w` x `h` WPU (either orientation).
fn media_name(w: i32, h: i32) -> String {
    // portrait dimensions in tenths of a millimetre, as in the Windows code
    let (s, l) = ((w.min(h) as i64 * 254 / 1200) as i32, (w.max(h) as i64 * 254 / 1200) as i32);
    let std_sizes: [(i32, i32, &str); 7] = [(2159, 2794, "Letter"), (2159, 3556, "Legal"), (2100, 2970, "A4"), (1480, 2100, "A5"), (1048, 2413, "Env10"), (1100, 2200, "EnvDL"), (1620, 2290, "EnvC5")];
    match std_sizes.iter().find(|(a, b, _)| (a - s).abs() <= 20 && (b - l).abs() <= 20) {
        Some((_, _, name)) => name.to_string(),
        None => format!("Custom.{}x{}", (w.min(h) as f64 * PT).round(), (w.max(h) as f64 * PT).round()),
    }
}

/// A document name for the print queue: the file name without its folder.
fn job_title(title: &str) -> String {
    let name = Path::new(title).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if name.is_empty() { "Untitled".to_string() } else { name }
}

// ------------------------------------------------------------- PDF files

/// A PDF in the temporary folder, removed when dropped.
struct TempPdf(PathBuf);

impl TempPdf {
    fn new(title: &str, pages: &[Page]) -> Result<TempPdf, String> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!("bsw51-print-{}-{}.pdf", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let file = TempPdf(std::env::temp_dir().join(name));
        write_pdf(&file.0, title, pages)?;
        Ok(file)
    }
}

impl Drop for TempPdf {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Save the pages as a PDF at `path`, replacing any file there.
pub fn save_pdf_file(path: &Path, title: &str, pages: &[Page]) -> Result<(), String> {
    let pdf = TempPdf::new(&job_title(title), pages)?;
    std::fs::copy(&pdf.0, path).map(|_| ()).map_err(|e| e.to_string())
}

/// "PDF to Desktop": returns the file written.
pub fn pdf_to_desktop(title: &str, pages: &[Page]) -> Result<PathBuf, String> {
    crate::print::spooler_gate()?;
    let home = std::env::var_os("HOME").ok_or("no home folder")?;
    pdf_into(&PathBuf::from(home).join("Desktop"), title, pages)
}

/// Write a PDF into `dir`, named after the document.  Existing files are
/// never replaced: "Letter.pdf", "Letter 2.pdf", "Letter 3.pdf" …
fn pdf_into(dir: &Path, title: &str, pages: &[Page]) -> Result<PathBuf, String> {
    let title = job_title(title);
    let pdf = TempPdf::new(&title, pages)?;
    let stem = Path::new(&title).file_stem().map(OsString::from).unwrap_or_else(|| "Untitled".into());
    for k in 1..10_000 {
        let mut name = stem.clone();
        if k > 1 {
            name.push(format!(" {k}"));
        }
        name.push(".pdf");
        let path = dir.join(name);
        let mut out = match std::fs::File::create_new(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("cannot write to the Desktop: {e}")),
        };
        let copied = std::fs::File::open(&pdf.0).and_then(|mut src| io::copy(&mut src, &mut out));
        return match copied {
            Ok(_) => Ok(path),
            Err(e) => {
                let _ = std::fs::remove_file(&path);
                Err(format!("cannot write to the Desktop: {e}"))
            }
        };
    }
    Err("too many files with this name on the Desktop".to_string())
}

// --------------------------------------------- Core Foundation / Graphics

type Ref = *const c_void;
type Ctx = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[repr(C)]
struct Transform {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Range {
    location: isize,
    length: isize,
}

const UTF8: u32 = 0x0800_0100;
const FILL: c_int = 0;
const FILL_STROKE: c_int = 2;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    static kCFLocaleCountryCode: Ref;
    fn CFLocaleCopyCurrent() -> Ref;
    fn CFLocaleGetValue(locale: Ref, key: Ref) -> Ref;
    fn CFRelease(r: Ref);
    fn CFRetain(r: Ref) -> Ref;
    fn CFStringCreateWithBytes(alloc: Ref, bytes: *const u8, n: isize, encoding: u32, external: u8) -> Ref;
    fn CFStringGetLength(s: Ref) -> isize;
    fn CFStringGetCString(s: Ref, buf: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFURLCreateFromFileSystemRepresentation(alloc: Ref, path: *const u8, n: isize, is_dir: u8) -> Ref;
    fn CFDictionaryCreate(alloc: Ref, keys: *const Ref, values: *const Ref, n: isize, kcb: *const c_void, vcb: *const c_void) -> Ref;
    fn CFDataCreate(alloc: Ref, bytes: *const u8, n: isize) -> Ref;
    fn CFArrayGetCount(a: Ref) -> isize;
    fn CFArrayGetValueAtIndex(a: Ref, i: isize) -> Ref;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    static kCGPDFContextTitle: Ref;
    static kCGPDFContextCreator: Ref;
    fn CGPDFContextCreateWithURL(url: Ref, media_box: *const Rect, info: Ref) -> Ctx;
    fn CGContextBeginPage(c: Ctx, media_box: *const Rect);
    fn CGContextEndPage(c: Ctx);
    fn CGPDFContextClose(c: Ctx);
    fn CGContextRelease(c: Ctx);
    fn CGContextSaveGState(c: Ctx);
    fn CGContextRestoreGState(c: Ctx);
    fn CGContextClipToRect(c: Ctx, r: Rect);
    fn CGContextFillRect(c: Ctx, r: Rect);
    fn CGContextSetRGBFillColor(c: Ctx, r: f64, g: f64, b: f64, a: f64);
    fn CGContextSetRGBStrokeColor(c: Ctx, r: f64, g: f64, b: f64, a: f64);
    fn CGContextSetGrayFillColor(c: Ctx, gray: f64, a: f64);
    fn CGContextSetGrayStrokeColor(c: Ctx, gray: f64, a: f64);
    fn CGContextSetLineWidth(c: Ctx, w: f64);
    fn CGContextSetTextDrawingMode(c: Ctx, mode: c_int);
    fn CGContextDrawImage(c: Ctx, r: Rect, image: Ref);
    fn CGColorSpaceCreateDeviceRGB() -> Ref;
    fn CGDataProviderCreateWithCFData(data: Ref) -> Ref;
    #[allow(clippy::too_many_arguments)]
    fn CGImageCreate(w: usize, h: usize, bits: usize, bits_per_pixel: usize, row: usize, space: Ref, info: u32, provider: Ref, decode: *const f64, interpolate: bool, intent: c_int) -> Ref;
}

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    static kCTFontFamilyNameAttribute: Ref;
    static kCTFontStyleNameAttribute: Ref;
    fn CTFontManagerCreateFontDescriptorsFromURL(url: Ref) -> Ref;
    fn CTFontDescriptorCopyAttribute(d: Ref, attribute: Ref) -> Ref;
    fn CTFontCreateWithFontDescriptor(d: Ref, size: f64, matrix: *const Transform) -> Ref;
    fn CTFontCreateWithName(name: Ref, size: f64, matrix: *const Transform) -> Ref;
    fn CTFontCreateForString(font: Ref, s: Ref, range: Range) -> Ref;
    fn CTFontGetGlyphsForCharacters(font: Ref, chars: *const u16, glyphs: *mut u16, n: isize) -> bool;
    fn CTFontDrawGlyphs(font: Ref, glyphs: *const u16, positions: *const Point, n: usize, c: Ctx);
    fn CTFontGetUnderlinePosition(font: Ref) -> f64;
    fn CTFontGetUnderlineThickness(font: Ref) -> f64;
    fn CTFontGetXHeight(font: Ref) -> f64;
}

/// An owned Core Foundation object, released when dropped.
struct Cf(Ref);

impl Cf {
    fn new(r: Ref) -> Option<Cf> {
        if r.is_null() { None } else { Some(Cf(r)) }
    }
}

impl Drop for Cf {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

fn cf_string(s: &str) -> Option<Cf> {
    Cf::new(unsafe { CFStringCreateWithBytes(std::ptr::null(), s.as_ptr(), s.len() as isize, UTF8, 0) })
}

/// The text of a CFString.
fn cf_text(s: Ref) -> String {
    let mut buf = vec![0u8; unsafe { CFStringGetLength(s) } as usize * 4 + 1];
    if unsafe { CFStringGetCString(s, buf.as_mut_ptr().cast(), buf.len() as isize, UTF8) } == 0 {
        return String::new();
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(0);
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

/// The region set in System Settings, such as "US".
pub fn system_region() -> Option<String> {
    let locale = Cf::new(unsafe { CFLocaleCopyCurrent() })?;
    // a "get" function: the locale owns the value
    let code = unsafe { CFLocaleGetValue(locale.0, kCFLocaleCountryCode) };
    (!code.is_null()).then(|| cf_text(code))
}

fn cf_url(path: &Path) -> Option<Cf> {
    let b = path.as_os_str().as_encoded_bytes();
    Cf::new(unsafe { CFURLCreateFromFileSystemRepresentation(std::ptr::null(), b.as_ptr(), b.len() as isize, 0) })
}

// ----------------------------------------------------------------- fonts

/// The Core Text descriptor of one face of a font file.  A collection
/// (.ttc) holds several: pick by family and style name.
fn descriptor(face: &crate::fonts::FontFace) -> Option<Cf> {
    let url = cf_url(&face.path)?;
    let all = Cf::new(unsafe { CTFontManagerCreateFontDescriptorsFromURL(url.0) })?;
    let n = unsafe { CFArrayGetCount(all.0) };
    let attribute = |d: Ref, key: Ref| -> String {
        Cf::new(unsafe { CTFontDescriptorCopyAttribute(d, key) }).map(|v| cf_text(v.0)).unwrap_or_default()
    };
    let named = (0..n).map(|i| unsafe { CFArrayGetValueAtIndex(all.0, i) }).find(|&d| {
        attribute(d, unsafe { kCTFontFamilyNameAttribute }).eq_ignore_ascii_case(&face.family)
            && attribute(d, unsafe { kCTFontStyleNameAttribute }).eq_ignore_ascii_case(&face.style)
    });
    let d = named.or_else(|| {
        if n == 0 {
            return None;
        }
        let i = (face.index as isize).min(n - 1);
        Some(unsafe { CFArrayGetValueAtIndex(all.0, i) })
    })?;
    Cf::new(unsafe { CFRetain(d) })
}

struct Font {
    ct: Cf,
    /// The family has no bold face: thicken the outlines.
    synth_bold: bool,
    /// Made from the file of the face `find_face` names (not the Courier
    /// that stands in when that fails).
    own_file: bool,
}

/// A family at a size in points, with bold and italic.
fn load_font(family: &str, bold: bool, italic: bool, size: f64) -> Option<Font> {
    let slant = Transform { a: 1.0, b: 0.0, c: 0.2, d: 1.0, tx: 0.0, ty: 0.0 };
    if let Some(face) = crate::fonts::find_face(family, bold, italic) {
        let style = face.style.to_lowercase();
        let synth_italic = italic && !(style.contains("italic") || style.contains("oblique"));
        if let Some(d) = descriptor(face) {
            let matrix = if synth_italic { &slant as *const Transform } else { std::ptr::null() };
            if let Some(ct) = Cf::new(unsafe { CTFontCreateWithFontDescriptor(d.0, size, matrix) }) {
                return Some(Font { ct, synth_bold: bold && !style.contains("bold"), own_file: true });
            }
        }
    }
    let name = cf_string("Courier")?;
    let matrix = if italic { &slant as *const Transform } else { std::ptr::null() };
    let ct = Cf::new(unsafe { CTFontCreateWithName(name.0, size, matrix) })?;
    Some(Font { ct, synth_bold: bold, own_file: false })
}

type Fonts = HashMap<(String, bool, bool, u32), Option<Font>>;

/// The glyph of `ch` in `font`, if it has one.
fn glyph(font: Ref, ch: char) -> Option<u16> {
    let mut units = [0u16; 2];
    let units = ch.encode_utf16(&mut units);
    let mut glyphs = [0u16; 2];
    let found = unsafe { CTFontGetGlyphsForCharacters(font, units.as_ptr(), glyphs.as_mut_ptr(), units.len() as isize) };
    (found && glyphs[0] != 0).then_some(glyphs[0])
}

/// Another installed font with a glyph for `ch` (as Windows does when the
/// chosen font lacks a character).
fn fallback(font: Ref, ch: char) -> Option<(Cf, u16)> {
    let s = cf_string(ch.encode_utf8(&mut [0; 4]))?;
    let range = Range { location: 0, length: ch.len_utf16() as isize };
    let other = Cf::new(unsafe { CTFontCreateForString(font, s.0, range) })?;
    let g = glyph(other.0, ch)?;
    Some((other, g))
}

// --------------------------------------------------------------- drawing

/// A rectangle given in WPU from the top left corner of the paper, in PDF
/// points from the bottom left corner.
fn rect(page_h: i32, x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x: x as f64 * PT, y: (page_h - y - h) as f64 * PT, w: w as f64 * PT, h: h as f64 * PT }
}

/// Pictures (composed at 300 dpi) and the gray fills of graphics boxes.
fn draw_images(c: Ctx, page: &Page) {
    for im in &page.images {
        let (x, y, w, h) = im.clip;
        let r = rect(page.height, x, y, w, h);
        if im.img.is_none() {
            let part = |shift: u32| ((im.color >> shift) & 255) as f64 / 255.0;
            unsafe {
                CGContextSetRGBFillColor(c, part(16), part(8), part(0), part(24));
                CGContextFillRect(c, r);
            }
            continue;
        }
        let (pw, ph) = (((w / 4) as usize).clamp(1, 4000), ((h / 4) as usize).clamp(1, 4000));
        // ARGB words, little endian
        let bytes: Vec<u8> = im.compose(pw, ph).into_iter().flat_map(u32::to_le_bytes).collect();
        let Some(data) = Cf::new(unsafe { CFDataCreate(std::ptr::null(), bytes.as_ptr(), bytes.len() as isize) }) else { continue };
        let Some(provider) = Cf::new(unsafe { CGDataProviderCreateWithCFData(data.0) }) else { continue };
        let Some(space) = Cf::new(unsafe { CGColorSpaceCreateDeviceRGB() }) else { continue };
        const ALPHA_FIRST: u32 = 4;
        const LITTLE_32: u32 = 2 << 12;
        let image = unsafe { CGImageCreate(pw, ph, 8, 32, pw * 4, space.0, ALPHA_FIRST | LITTLE_32, provider.0, std::ptr::null(), true, 0) };
        let Some(image) = Cf::new(image) else { continue };
        unsafe {
            CGContextSaveGState(c);
            CGContextClipToRect(c, r);
            CGContextDrawImage(c, r, image.0);
            CGContextRestoreGState(c);
        }
    }
}

fn draw_run(c: Ctx, page_h: i32, run: &Run, fonts: &mut Fonts) {
    let bold = run.attrs.has(Attr::Bold);
    let italic = run.attrs.has(Attr::Italic);
    let size = run.size_cpt as f64 / 100.0;
    let baseline = (page_h - run.y) as f64 * PT;
    let red = run.attrs.has(Attr::Redline);
    let gray = run.gray as f64 / 255.0;
    let ink = || unsafe {
        if gray > 0.0 {
            // watermark text: light gray, drawn before the body text
            CGContextSetGrayFillColor(c, gray, 1.0);
            CGContextSetGrayStrokeColor(c, gray, 1.0);
        } else if red {
            CGContextSetRGBFillColor(c, 0.75, 0.0, 0.0, 1.0);
            CGContextSetRGBStrokeColor(c, 0.75, 0.0, 0.0, 1.0);
        } else if run.color != 0 {
            // [Color]: the print colour
            let ch = |s: u32| (run.color >> s & 255) as f64 / 255.0;
            CGContextSetRGBFillColor(c, ch(16), ch(8), ch(0), 1.0);
            CGContextSetRGBStrokeColor(c, ch(16), ch(8), ch(0), 1.0);
        } else {
            // gray, so that black text stays pure black on paper
            CGContextSetGrayFillColor(c, 0.0, 1.0);
            CGContextSetGrayStrokeColor(c, 0.0, 1.0);
        }
    };
    // Each character goes where the layout put it.  Arabic arrives already
    // shaped and in visual order, so the glyphs are drawn as they come.
    let small_caps = run.attrs.has(Attr::SmallCaps);
    let mut x = run.x;
    let mut line_font: Option<Ref> = None;
    for (&ch, &adv) in run.text.iter().zip(&run.adv) {
        let at = Point { x: x as f64 * PT, y: baseline };
        x += adv;
        let mut form = if small_caps { crate::pagerender::small_form(&run.font, bold, italic, ch) } else { Form::Plain };
        // (the number of a small capital of the font holds only in the
        // font it was read from)
        if let Form::Glyph(_) = form {
            let key = (run.font.clone(), bold, italic, (size * 100.0).round() as u32);
            let font = fonts.entry(key).or_insert_with(|| load_font(&run.font, bold, italic, size));
            let same = font.as_ref().filter(|f| f.own_file).and_then(|f| glyph(f.ct.0, ch)) == Some(crate::pagerender::glyph_number(&run.font, bold, italic, ch));
            if !same {
                form = crate::smallcaps::form(ch, None, &|_| Some(1.0));
            }
        }
        // (the character, its size and place, its glyph if known)
        let parts = match form {
            Form::Plain => vec![(ch, size, at, None)],
            Form::Glyph(g) => vec![(ch, size, at, Some(g))],
            Form::Shrunk(v) => v.into_iter().map(|(u, o)| (u, size * SHRINK, Point { x: at.x + o * adv as f64 * PT, y: at.y }, None)).collect(),
        };
        for (shown, points, at, known) in parts {
            let key = (run.font.clone(), bold, italic, (points * 100.0).round() as u32);
            let Some(font) = fonts.entry(key).or_insert_with(|| load_font(&run.font, bold, italic, points)) else { continue };
            line_font.get_or_insert(font.ct.0);
            if ch.is_whitespace() || ch.is_control() {
                continue;
            }
            let other;
            let (ct, g) = match known.or_else(|| glyph(font.ct.0, shown)) {
                Some(g) => (font.ct.0, g),
                None => match fallback(font.ct.0, shown) {
                    Some((f, g)) => {
                        other = f;
                        (other.0, g)
                    }
                    None => continue,
                },
            };
            ink();
            unsafe {
                CGContextSetTextDrawingMode(c, if font.synth_bold { FILL_STROKE } else { FILL });
                CGContextSetLineWidth(c, points * 0.03);
                CTFontDrawGlyphs(ct, &g, &at, 1, c);
            }
        }
    }
    // underline and strikeout across the whole run
    let Some(font) = line_font else { return };
    let width = (x - run.x) as f64 * PT;
    let thick = unsafe { CTFontGetUnderlineThickness(font) }.max(size / 20.0);
    let bar = |y: f64| {
        ink();
        unsafe { CGContextFillRect(c, Rect { x: run.x as f64 * PT, y: y - thick / 2.0, w: width, h: thick }) }
    };
    if run.attrs.has(Attr::Underline) || run.attrs.has(Attr::DblUnderline) {
        let y = baseline + unsafe { CTFontGetUnderlinePosition(font) }.min(-thick);
        bar(y);
        if run.attrs.has(Attr::DblUnderline) {
            bar(y - 2.0 * thick);
        }
    }
    if run.attrs.has(Attr::Strikeout) {
        bar(baseline + unsafe { CTFontGetXHeight(font) } / 2.0);
    }
}

/// Draw the pages into a new PDF file.  Core Graphics embeds the fonts.
fn write_pdf(path: &Path, title: &str, pages: &[Page]) -> Result<(), String> {
    let fail = || "cannot create the PDF file".to_string();
    let url = cf_url(path).ok_or_else(fail)?;
    let title = cf_string(title).ok_or_else(fail)?;
    let creator = cf_string("Blue Screen Writer 51").ok_or_else(fail)?;
    let keys = unsafe { [kCGPDFContextTitle, kCGPDFContextCreator] };
    let values = [title.0, creator.0];
    let info = Cf::new(unsafe { CFDictionaryCreate(std::ptr::null(), keys.as_ptr(), values.as_ptr(), 2, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks) }).ok_or_else(fail)?;
    let first = pages.first().ok_or("there are no pages to print")?;
    let paper = |p: &Page| Rect { x: 0.0, y: 0.0, w: p.width as f64 * PT, h: p.height as f64 * PT };
    let c = unsafe { CGPDFContextCreateWithURL(url.0, &paper(first), info.0) };
    if c.is_null() {
        return Err(fail());
    }
    let mut fonts = Fonts::new();
    for page in pages {
        // (Print Job Graphically: the page is one picture)
        let page = &*crate::printx::job_page(page);
        unsafe { CGContextBeginPage(c, &paper(page)) };
        draw_images(c, page);
        for &(x, y, w, h) in &page.rules {
            // at least 2 WPU, one dot at 600 dpi
            unsafe {
                CGContextSetGrayFillColor(c, 0.0, 1.0);
                CGContextFillRect(c, rect(page.height, x, y, w.max(2), h.max(2)));
            }
        }
        for run in &page.runs {
            draw_run(c, page.height, run, &mut fonts);
        }
        unsafe { CGContextEndPage(c) };
    }
    unsafe {
        CGPDFContextClose(c);
        CGContextRelease(c);
    }
    match std::fs::metadata(path) {
        Ok(m) if m.len() > 0 => Ok(()),
        _ => Err(fail()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(text: &str, w: i32, h: i32) -> Page {
        let run = Run {
            x: 1200,
            y: 1400,
            text: text.chars().collect(),
            adv: vec![120; text.chars().count()],
            font: "Courier New".into(),
            size_cpt: 1200,
            attrs: Default::default(),
            gray: 0,
            color: 0,
            els: vec![],
        };
        Page { number: 1, width: w, height: h, runs: vec![run], ..Default::default() }
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bsw51-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn paper_names() {
        assert_eq!(media_name(10200, 13200), "Letter");
        assert_eq!(media_name(13200, 10200), "Letter"); // landscape
        assert_eq!(media_name(10200, 16800), "Legal");
        assert_eq!(media_name(9921, 14031), "A4");
        assert_eq!(media_name(11400, 4950), "Env10");
        assert_eq!(media_name(6000, 7200), "Custom.360x432");
    }

    #[test]
    fn the_system_has_a_region() {
        assert!(system_region().is_some_and(|r| !r.is_empty()));
    }

    #[test]
    fn job_titles() {
        assert_eq!(job_title("/Users/me/Documents/Letter.docx"), "Letter.docx");
        assert_eq!(job_title(""), "Untitled");
        assert_eq!(job_title("Block"), "Block");
    }

    #[test]
    fn shared_descriptions_get_queue_names() {
        let p = |label: &str, queue: &str| Printer { label: label.into(), queue: queue.into(), is_default: false };
        let mut v = vec![p("Laser", "Laser"), p("Laser", "Laser_2"), p("Inkjet", "Inkjet")];
        make_unique(&mut v);
        let labels: Vec<&str> = v.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(labels, ["Laser (Laser)", "Laser (Laser_2)", "Inkjet"]);
    }

    /// A choice stays on the same queue when a printer with the same
    /// description is added or removed.
    #[test]
    fn saved_printers_survive_changes_to_other_printers() {
        let list = |queues: &[(&str, &str)]| {
            let mut v: Vec<Printer> = queues.iter().map(|&(label, queue)| Printer { label: label.into(), queue: queue.into(), is_default: false }).collect();
            make_unique(&mut v);
            v
        };
        let one = list(&[("Laser", "Laser")]);
        let two = list(&[("Laser", "Laser"), ("Laser", "Laser_2")]);
        // chosen among two, then the other one is removed
        let saved = queue_for(&two, "Laser (Laser)");
        assert_eq!(saved, "Laser");
        assert_eq!(label_for(&one, &saved), "Laser");
        // chosen alone, then a duplicate is added
        let saved = queue_for(&one, "Laser");
        assert_eq!(label_for(&two, &saved), "Laser (Laser)");
        // the chosen one is removed: never switch to its namesake
        let only_second = list(&[("Laser", "Laser_2")]);
        let shown = label_for(&only_second, "Laser");
        assert_eq!(shown, "Laser (not installed)");
        assert!(only_second.iter().all(|p| p.label != shown));
        // PDF to Desktop is not a queue
        assert_eq!(queue_for(&two, PDF_DESKTOP), PDF_DESKTOP);
        assert_eq!(label_for(&two, PDF_DESKTOP), PDF_DESKTOP);
    }

    #[test]
    fn pdf_to_desktop_is_listed_last() {
        assert_eq!(list_printers().last().map(String::as_str), Some(PDF_DESKTOP));
    }

    #[test]
    fn pdf_files_are_never_replaced() {
        let d = scratch("names");
        let pages = [sample("Hello", 10200, 13200)];
        let first = pdf_into(&d, "/somewhere/Letter.docx", &pages).unwrap();
        std::fs::write(&first, b"keep me").unwrap();
        let second = pdf_into(&d, "/somewhere/Letter.docx", &pages).unwrap();
        assert_eq!(first, d.join("Letter.pdf"));
        assert_eq!(second, d.join("Letter 2.pdf"));
        assert_eq!(std::fs::read(&first).unwrap(), b"keep me");
        assert!(std::fs::read(&second).unwrap().starts_with(b"%PDF-"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn missing_folder_is_an_error() {
        let d = scratch("missing").join("nowhere");
        assert!(pdf_into(&d, "Letter", &[sample("x", 10200, 13200)]).is_err());
    }

    /// The PDF's text can be read back, one page per page.
    #[test]
    fn pdf_holds_the_text() {
        let d = scratch("text");
        let path = d.join("out.pdf");
        let pages = [sample("Firstpage", 10200, 13200), sample("Secondpage", 13200, 10200)];
        save_pdf_file(&path, "Test", &pages).unwrap();
        let doc = crate::fmt_pdf::read(&std::fs::read(&path).unwrap()).unwrap();
        let all: String = doc.els.iter().filter_map(|e| if let crate::doc::El::Ch(c) = e { Some(*c) } else { None }).collect();
        assert!(all.contains("Firstpage") && all.contains("Secondpage"), "{all}");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Core Text must pick the same face of a font file as View Document and
    /// the line breaking do: their glyph numbers have to agree.
    #[test]
    fn core_text_picks_the_same_face() {
        for family in ["Courier New", "Times New Roman", "Arial", "Courier", "Helvetica", "Menlo"] {
            for (bold, italic) in [(false, false), (true, false), (false, true), (true, true)] {
                let Some(face) = crate::fonts::find_face(family, bold, italic) else { continue };
                let data = std::fs::read(&face.path).unwrap();
                let settings = fontdue::FontSettings { collection_index: face.index, ..Default::default() };
                let Ok(other) = fontdue::Font::from_bytes(data, settings) else { continue };
                let font = load_font(family, bold, italic, 12.0).unwrap();
                // ASCII only: in Apple's older fonts fontdue maps accented
                // letters differently from Core Text
                for ch in ['A', 'g', '7', '&'] {
                    let want = other.lookup_glyph_index(ch);
                    assert_eq!(glyph(font.ct.0, ch).unwrap_or(0), want, "{family} {bold} {italic} {ch}");
                }
            }
        }
    }
}
