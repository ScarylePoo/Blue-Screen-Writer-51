//! Windows clipboard: Shift-Ins paste, Ctrl-Ins copy, Shift-Del cut (CUA
//! keys that WP 5.1 leaves free); Block Move/Copy also put the text there.
//! Copy places plain text (CF_UNICODETEXT), RTF and HTML; paste prefers
//! our own codes (if the clipboard still holds what we copied), then RTF,
//! then plain text.

use crate::carry::Origin;
use crate::doc::*;
use crate::ui::Wp;

pub const CLIP_PASTE: u16 = 0xC101;
pub const CLIP_COPY: u16 = 0xC102;
pub const CLIP_CUT: u16 = 0xC103;

/// What was last copied from here: (plain text, exact elements, the
/// document they came from).
static LAST: std::sync::Mutex<Option<(String, Vec<El>, Origin)>> = std::sync::Mutex::new(None);

/// How often the system's clipboard was opened (never in a headless run
/// or a test: see `private`).
pub static SYSTEM_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A headless run (`--keys`) and the tests leave the system's clipboard
/// alone: they copy to and paste from a clipboard of their own.
fn private() -> bool {
    cfg!(test) || crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed)
}

/// The clipboard when something was kept aside in the program without
/// going onto it (`kept_aside`): its number (`sys::sequence`) and its text.
type Seen = Option<(u32, Option<String>)>;
static SEEN: std::sync::Mutex<Seen> = std::sync::Mutex::new(None);

fn set_seen(t: Seen) {
    if private() {
        PRIVATE_SEEN.with(|p| *p.borrow_mut() = t);
    } else {
        *SEEN.lock().unwrap() = t;
    }
}

fn seen() -> Seen {
    if private() { PRIVATE_SEEN.with(|p| p.borrow().clone()) } else { SEEN.lock().unwrap().clone() }
}

type Mem = Option<(String, Option<String>)>;
type Last = Option<(String, Vec<El>, Origin)>;
thread_local! {
    /// The private clipboard (one per thread: tests run side by side) and
    /// what was last copied to it.
    static PRIVATE: std::cell::RefCell<(Mem, Last)> = const { std::cell::RefCell::new((None, None)) };
    static PRIVATE_SEEN: std::cell::RefCell<Seen> = const { std::cell::RefCell::new(None) };
}

fn set_last(l: (String, Vec<El>, Origin)) {
    if private() {
        PRIVATE.with(|p| p.borrow_mut().1 = Some(l));
    } else {
        *LAST.lock().unwrap() = Some(l);
    }
}

fn last() -> Last {
    if private() { PRIVATE.with(|p| p.borrow().1.clone()) } else { LAST.lock().unwrap().clone() }
}

/// What was last copied from here made to read as before after line
/// style `k` of document `key` was deleted (its numbers move down): only
/// if it came from that document.
pub fn line_deleted(key: u64, k: usize) {
    let f = |l: &mut Last| {
        if let Some((_, els, o)) = l.as_mut() {
            o.line_deleted(key, k, els);
        }
    };
    if private() {
        PRIVATE.with(|p| f(&mut p.borrow_mut().1));
    } else {
        f(&mut LAST.lock().unwrap_or_else(|e| e.into_inner()));
    }
}

/// The clipboard in use: the system's, or the private one.
mod sys {
    use super::{Clip, PRIVATE, private, real};
    pub fn set(text: &str, rtf: Option<&str>, html: Option<&str>) -> Result<(), String> {
        if private() {
            PRIVATE.with(|p| p.borrow_mut().0 = Some((text.to_string(), rtf.map(|s| s.to_string()))));
            return Ok(());
        }
        real::set(text, rtf, html)
    }
    pub fn get_all() -> Result<Clip, String> {
        if private() {
            return Ok(PRIVATE.with(|p| match &p.borrow().0 {
                Some((t, r)) => Clip { text: Some(t.clone()), rtf: r.as_ref().map(|r| r.as_bytes().to_vec()) },
                None => Clip { text: None, rtf: None },
            }));
        }
        real::get_all()
    }
    /// The number Windows gives it, another one after every change (0: not
    /// known, as for the private one).
    pub fn sequence() -> u32 {
        if private() { 0 } else { real::sequence() }
    }
    /// Is there text on it (asked without opening it)?
    pub fn has_text() -> bool {
        if private() { PRIVATE.with(|p| p.borrow().0.is_some()) } else { real::has_text() }
    }
}

pub struct Clip {
    pub text: Option<String>,
    pub rtf: Option<Vec<u8>>,
}

#[cfg(windows)]
mod real {
    use super::Clip;
    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 2;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(hwnd: isize) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(fmt: u32, h: isize) -> isize;
        fn GetClipboardData(fmt: u32) -> isize;
        fn IsClipboardFormatAvailable(fmt: u32) -> i32;
        fn RegisterClipboardFormatW(name: *const u16) -> u32;
        fn GetClipboardSequenceNumber() -> u32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
        fn GlobalLock(h: isize) -> *mut u8;
        fn GlobalUnlock(h: isize) -> i32;
        fn GlobalSize(h: isize) -> usize;
        fn GlobalFree(h: isize) -> isize;
        fn Sleep(ms: u32);
    }

    fn format(name: &str) -> u32 {
        let w: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: NUL-terminated UTF-16 string.
        unsafe { RegisterClipboardFormatW(w.as_ptr()) }
    }

    fn open() -> Result<(), String> {
        super::SYSTEM_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // another program may hold the clipboard for a moment
        for _ in 0..10 {
            // SAFETY: plain Win32 call.
            if unsafe { OpenClipboard(0) } != 0 {
                return Ok(());
            }
            unsafe { Sleep(20) };
        }
        Err("the clipboard is in use by another program".into())
    }

    unsafe fn put(fmt: u32, data: &[u8]) {
        unsafe {
            let h = GlobalAlloc(GMEM_MOVEABLE, data.len());
            if h == 0 {
                return;
            }
            let p = GlobalLock(h);
            if p.is_null() {
                GlobalFree(h);
                return;
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
            GlobalUnlock(h);
            if SetClipboardData(fmt, h) == 0 {
                GlobalFree(h);
            }
        }
    }

    unsafe fn get(fmt: u32) -> Option<Vec<u8>> {
        unsafe {
            if IsClipboardFormatAvailable(fmt) == 0 {
                return None;
            }
            let h = GetClipboardData(fmt);
            if h == 0 {
                return None;
            }
            let p = GlobalLock(h);
            if p.is_null() {
                return None;
            }
            let n = GlobalSize(h);
            let v = std::slice::from_raw_parts(p, n).to_vec();
            GlobalUnlock(h);
            Some(v)
        }
    }

    pub fn set(text: &str, rtf: Option<&str>, html: Option<&str>) -> Result<(), String> {
        open()?;
        // SAFETY: the clipboard is open; buffers are copied into global memory.
        unsafe {
            EmptyClipboard();
            let w: Vec<u8> = text.encode_utf16().chain(std::iter::once(0)).flat_map(|u| u.to_le_bytes()).collect();
            put(CF_UNICODETEXT, &w);
            if let Some(r) = rtf {
                let mut b = r.as_bytes().to_vec();
                b.push(0);
                put(format("Rich Text Format"), &b);
            }
            if let Some(h) = html {
                let mut b = h.as_bytes().to_vec();
                b.push(0);
                put(format("HTML Format"), &b);
            }
            CloseClipboard();
        }
        Ok(())
    }

    pub fn sequence() -> u32 {
        // SAFETY: plain Win32 call; the clipboard need not be open.
        unsafe { GetClipboardSequenceNumber() }
    }

    pub fn has_text() -> bool {
        // SAFETY: plain Win32 call; the clipboard need not be open.
        unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) != 0 }
    }

    pub fn get_all() -> Result<Clip, String> {
        open()?;
        // SAFETY: the clipboard is open; data is copied out before closing.
        let (t, r) = unsafe {
            let t = get(CF_UNICODETEXT);
            let r = get(format("Rich Text Format"));
            CloseClipboard();
            (t, r)
        };
        let text = t.map(|b| {
            let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&u| u != 0).collect();
            String::from_utf16_lossy(&u)
        });
        let rtf = r.map(|mut b| {
            if let Some(z) = b.iter().position(|&x| x == 0) {
                b.truncate(z);
            }
            b
        });
        Ok(Clip { text, rtf })
    }
}

/// Without Windows: a clipboard inside the program.
#[cfg(not(windows))]
mod real {
    use super::Clip;
    static MEM: std::sync::Mutex<Option<(String, Option<String>)>> = std::sync::Mutex::new(None);
    pub fn set(text: &str, rtf: Option<&str>, _html: Option<&str>) -> Result<(), String> {
        *MEM.lock().unwrap() = Some((text.to_string(), rtf.map(|s| s.to_string())));
        Ok(())
    }
    pub fn sequence() -> u32 {
        0
    }
    pub fn has_text() -> bool {
        MEM.lock().unwrap().is_some()
    }
    pub fn get_all() -> Result<Clip, String> {
        let m = MEM.lock().unwrap();
        Ok(match &*m {
            Some((t, r)) => Clip { text: Some(t.clone()), rtf: r.as_ref().map(|r| r.as_bytes().to_vec()) },
            None => Clip { text: None, rtf: None },
        })
    }
}

/// Plain text only (e.g. figures from Document Information).
pub fn set_text(s: &str) -> Result<(), String> {
    sys::set(&s.replace("\r\n", "\n").replace('\n', "\r\n"), None, None)
}

/// The text on the clipboard, if it has any.
pub fn get_text() -> Option<String> {
    sys::get_all().ok()?.text.filter(|t| !t.trim().is_empty())
}

/// Is there text on the clipboard (Edit, Paste of 6.2 can be chosen)?
pub fn has_text() -> bool {
    sys::has_text()
}

/// Something was kept aside in the program without going onto the
/// clipboard (a tabular column, a rectangle): what the clipboard holds
/// now is older than that.
pub fn kept_aside() {
    let n = sys::sequence();
    set_seen(Some((n, sys::get_all().ok().and_then(|c| c.text))));
}

/// Does the clipboard hold what was copied last: text of another program,
/// or what was last copied here?  Not when something was kept aside in
/// the program since (`kept_aside`), or when there is no text on it.
pub fn is_newest() -> bool {
    let Some(t) = sys::get_all().ok().and_then(|c| c.text) else { return false };
    if seen().is_some_and(|s| unchanged(&s, sys::sequence(), &t)) {
        return false;
    }
    // (codes without text, copied here, are text of no letters)
    !t.is_empty() || last().is_some_and(|l| l.0.is_empty())
}

/// Is the clipboard, now with number `n` and text `t`, still the one that
/// was there at `was`?  By its number; where there is none, by its text.
fn unchanged(was: &(u32, Option<String>), n: u32, t: &str) -> bool {
    if was.0 != 0 && n != 0 { was.0 == n } else { was.1.as_deref() == Some(t) }
}

/// (tests) An empty clipboard and nothing copied here, as at the start
/// of the program.
#[cfg(test)]
pub fn forget() {
    PRIVATE.with(|p| *p.borrow_mut() = (None, None));
    PRIVATE_SEEN.with(|p| *p.borrow_mut() = None);
}

/// (tests) What another program puts on the clipboard.
#[cfg(test)]
pub fn from_another_program(text: &str) {
    sys::set(text, None, None).unwrap();
}

/// CF_HTML wrapper around an HTML fragment.
pub fn cf_html(fragment: &str) -> String {
    let pre = "<html><body>\r\n<!--StartFragment-->";
    let post = "<!--EndFragment-->\r\n</body></html>";
    let header_len = "Version:0.9\r\nStartHTML:0000000000\r\nEndHTML:0000000000\r\nStartFragment:0000000000\r\nEndFragment:0000000000\r\n".len();
    let start_html = header_len;
    let start_frag = start_html + pre.len();
    let end_frag = start_frag + fragment.len();
    let end_html = end_frag + post.len();
    format!("Version:0.9\r\nStartHTML:{start_html:010}\r\nEndHTML:{end_html:010}\r\nStartFragment:{start_frag:010}\r\nEndFragment:{end_frag:010}\r\n{pre}{fragment}{post}")
}

/// Put elements on the clipboard as text + RTF + HTML.
pub fn put_els(els: &[El], like: &Document) -> Result<(), String> {
    let mut d = Document { els: els.to_vec(), ..Default::default() };
    d.init = like.init.clone();
    d.initial_codes = like.initial_codes.clone();
    // attributes in effect at the block start are part of the copy
    d.normalize_attrs();
    let text = d.plain_text(0, d.len()).replace('\n', "\r\n");
    let rtf = crate::export::to_rtf(&d);
    let html = crate::export::to_html(&d);
    let frag = html.split_once("<body>\n").map(|(_, b)| b).and_then(|b| b.rsplit_once("</body>")).map(|(b, _)| b).unwrap_or(&html);
    set_last((text.clone(), els.to_vec(), Origin::of(like)));
    set_seen(None);
    sys::set(&text, Some(&rtf), Some(&cf_html(frag)))
}

/// Elements to paste from the clipboard.
#[cfg(test)]
pub fn get_els() -> Result<Option<Vec<El>>, String> {
    Ok(get_els_from()?.map(|x| x.0))
}

/// Elements to paste from the clipboard, made to fit the document in
/// front (its line styles: `carry::bring`).
pub fn get_els_here(wp: &Wp) -> Result<Option<Vec<El>>, String> {
    Ok(get_els_from()?.map(|(mut els, o)| {
        crate::carry::bring(&o, &wp.ed_ref().doc, &mut els);
        els
    }))
}

/// … with the document they came from (not known: key 0).
fn get_els_from() -> Result<Option<(Vec<El>, Origin)>, String> {
    let c = sys::get_all()?;
    if let (Some(t), Some((lt, els, o))) = (&c.text, &last()) {
        if t.replace("\r\n", "\n") == lt.replace("\r\n", "\n") {
            return Ok(Some((els.clone(), o.clone())));
        }
    }
    if let Some(r) = &c.rtf {
        if let Ok(d) = crate::rtf::read(r) {
            let lines = d.line_defs;
            let mut els = d.els;
            // keep only text-level codes: page setup from another program
            // should not change this document
            els.retain(|e| !matches!(e, El::Code(Code::HeadFoot { .. } | Code::LineSpacing(_))));
            if !els.is_empty() {
                return Ok(Some((els, Origin { key: 0, lines })));
            }
        }
    }
    Ok(c.text.map(|t| (Document::from_text(&t.replace("\r\n", "\n")).els, Origin::default())))
}

/// Block Move/Copy: also place the block on the Windows clipboard.
pub fn export_block(wp: &mut Wp, els: &[El]) {
    let like = wp.ed_ref().doc.clone();
    if let Err(e) = put_els(els, &like) {
        wp.flash(&format!("ERROR: {e}"));
    }
}

/// Clipboard keys on the edit screen.  Returns false for other codes.
pub fn handle(wp: &mut Wp, code: u16) -> bool {
    match code {
        CLIP_PASTE => {
            match get_els_here(wp) {
                Ok(Some(els)) => {
                    if wp.ed_ref().block_anchor.is_some() {
                        wp.ed().delete_block();
                    }
                    if wp.ed_ref().doc.track {
                        let els = crate::editor::attrs_fitted(&wp.ed_ref().doc, &els, wp.ed_ref().cursor);
                        for e in els {
                            crate::track::insert_tracked(wp.ed(), e);
                        }
                    } else {
                        wp.ed().insert_els(&els);
                    }
                }
                Ok(None) => wp.flash("The clipboard is empty"),
                Err(e) => wp.flash(&format!("ERROR: {e}")),
            }
            true
        }
        CLIP_COPY | CLIP_CUT => {
            let Some(els) = wp.ed_ref().block_els() else {
                wp.flash("Block on? (Alt-F4 or F12 first)");
                return true;
            };
            export_block(wp, &els);
            if code == CLIP_CUT {
                if wp.ed_ref().doc.track {
                    crate::track::delete_block_tracked(wp.ed());
                } else {
                    wp.ed().delete_block();
                }
            } else {
                wp.ed().block_anchor = None;
            }
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Func, Input};

    #[test]
    fn cf_html_offsets() {
        let s = cf_html("<b>x</b>");
        let num = |k: &str| -> usize {
            let i = s.find(k).unwrap() + k.len();
            s[i..i + 10].parse().unwrap()
        };
        assert_eq!(&s[num("StartFragment:")..num("EndFragment:")], "<b>x</b>");
        assert!(s[num("StartHTML:")..].starts_with("<html>"));
        assert_eq!(num("EndHTML:"), s.len());
    }

    #[test]
    fn copy_cut_paste() {
        let mut wp = Wp::new(80, 25);
        for c in "Hallo Welt".chars() {
            wp.ed().insert_char(c);
        }
        wp.ed().cursor = 0;
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 5;
        wp.input(Input::Func(Func::Other(CLIP_CUT)));
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), " Welt");
        wp.input(Input::Func(Func::End));
        wp.input(Input::Func(Func::Other(CLIP_PASTE)));
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), " WeltHallo");
        // from another program: RTF with formatting
        sys::set("fett", Some("{\\rtf1\\ansi {\\b fett}}"), None).unwrap();
        wp.input(Input::Func(Func::Other(CLIP_PASTE)));
        assert!(wp.ed_ref().doc.els.contains(&El::Code(Code::AttrOn(Attr::Bold))));
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), " WeltHallofett");
        // plain text only
        sys::set("Zeile1\r\nZeile2", None, None).unwrap();
        wp.input(Input::Func(Func::Other(CLIP_PASTE)));
        assert!(wp.ed_ref().doc.plain_text(0, 99).ends_with("fettZeile1\nZeile2"));
    }

    /// A test (and a headless run) never opens the system's clipboard, and
    /// one thread's private clipboard is not another's.
    #[test]
    fn tests_leave_the_system_clipboard_alone() {
        use std::sync::atomic::Ordering::Relaxed;
        assert!(private());
        let before = SYSTEM_CALLS.load(Relaxed);
        let mut wp = Wp::new(80, 25);
        for c in "eins zwei".chars() {
            wp.ed().insert_char(c);
        }
        wp.ed().block_anchor = Some(0);
        wp.input(Input::Func(Func::Other(CLIP_COPY)));
        wp.input(Input::Func(Func::Other(CLIP_PASTE)));
        set_text("Zahlen").unwrap();
        assert_eq!(sys::get_all().unwrap().text.as_deref(), Some("Zahlen"));
        // Block Move and Copy (Ctrl-F4) go the same way
        wp.ed().block_anchor = Some(0);
        export_block(&mut wp, &[El::Ch('x')]);
        assert_eq!(sys::get_all().unwrap().text.as_deref(), Some("x"));
        std::thread::spawn(|| assert!(sys::get_all().unwrap().text.is_none())).join().unwrap();
        assert_eq!(SYSTEM_CALLS.load(Relaxed), before, "the system clipboard was opened");
    }

    /// The block moved or copied with Ctrl-F4 can be retrieved in another
    /// document (Ctrl-F4, 4 Retrieve, 1 Block), as in 5.1.
    #[test]
    fn block_retrieve_crosses_documents() {
        for copy in [true, false] {
            let mut wp = Wp::new(80, 25);
            for c in "alpha beta".chars() {
                wp.ed().insert_char(c);
            }
            wp.ed().cursor = 0;
            wp.ed().block_anchor = Some(0);
            wp.ed().cursor = 6;
            wp.input(Input::Func(Func::Move));
            wp.input(Input::Char('1'));
            wp.input(Input::Char(if copy { '2' } else { '1' }));
            wp.input(Input::Func(Func::Cancel));
            assert!(!wp.has_screens());
            assert_eq!(wp.ed_ref().doc.plain_text(0, 99), if copy { "alpha beta" } else { "beta" });
            wp.input(Input::Func(Func::Switch));
            assert_eq!(wp.cur, 1);
            wp.input(Input::Func(Func::Move));
            wp.input(Input::Char('4'));
            wp.input(Input::Char('1'));
            assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "alpha ", "copy {copy}");
            // and back in the first document, again
            wp.input(Input::Func(Func::Switch));
            wp.input(Input::Func(Func::Move));
            wp.input(Input::Char('4'));
            wp.input(Input::Char('1'));
            assert!(wp.ed_ref().doc.plain_text(0, 99).contains("alpha "), "copy {copy}");
        }
    }

    /// The same text copied again elsewhere is newer than what was kept
    /// aside: Windows counts the changes; without a number the text decides.
    #[test]
    fn what_is_newer_goes_by_the_number_of_the_clipboard() {
        let was = (7, Some("same".to_string()));
        assert!(unchanged(&was, 7, "same"));
        assert!(!unchanged(&was, 8, "same"));
        assert!(unchanged(&was, 0, "same") && !unchanged(&was, 0, "other"));
        assert!(unchanged(&(0, was.1.clone()), 8, "same") && !unchanged(&(0, None), 0, "same"));
        assert_eq!(sys::sequence(), 0, "a test asks its own clipboard only");
    }

    #[test]
    fn cua_keys_map() {
        use crate::keys::{K, KeyIn, Mods, default_map};
        let k = |k, shift, ctrl| default_map(KeyIn { k, m: Mods { shift, ctrl, alt: false } });
        assert_eq!(k(K::Ins, true, false), Some(Input::Func(Func::Other(CLIP_PASTE))));
        assert_eq!(k(K::Ins, false, true), Some(Input::Func(Func::Other(CLIP_COPY))));
        assert_eq!(k(K::Del, true, false), Some(Input::Func(Func::Other(CLIP_CUT))));
        assert_eq!(k(K::Ins, false, false), Some(Input::Func(Func::Typeover)));
    }
}
