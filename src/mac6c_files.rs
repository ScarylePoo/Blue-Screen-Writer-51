//! Product commands of the 6.x macro language (see `mac6c.rs`): documents
//! and files, the windows, search and replace, cut and paste, printing,
//! the writing tools, the settings of Setup.
//!
//! Every command does what the menu choice does (the same functions), so
//! it works the same in either interface.  What is real outside the
//! program (the printer, started programs) is left alone in a headless run.

use crate::colmove::Shape;
use crate::doc::{Code, Document, El, FontSpec};
use crate::keys::{Func, Input};
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, Stop, err, ok};
use crate::mac6c::{headless, key, mark_prev};
use crate::page::Page;
use crate::settings::Settings;
use crate::ui::Wp;
use std::cell::RefCell;
use std::path::PathBuf;

// ------------------------------------------------------------------- state

/// What stays between two commands of a macro (the check boxes of the
/// Search and Replace boxes, the shape of the block, Move mode…).
#[derive(Default)]
struct St {
    case: bool,
    whole: bool,
    /// The search string came from Specific Codes: a code matches only its equal.
    exact: bool,
    confirm: bool,
    limit: Option<usize>,
    /// Specific…StringBegin: (0 search, 1 replace, 2 delete; the scratch document; cur; prev).
    spec: Option<(u8, usize, usize, usize)>,
    /// BlockRectangle / BlockTabularColumn: how the next Cut or Copy takes the block.
    shape: Option<Shape>,
    /// What Cut or Copy took last: a column or rectangle (else the block buffer).
    taken: Option<Shape>,
    /// Cut/CopyAndPaste: MoveModeEnd puts the text back.
    moving: bool,
    /// The number of screens with Print Preview on top (0 = not shown by a macro).
    preview: usize,
    /// PersonalInfoBegin…End: the items being edited.
    personal: Option<Vec<String>>,
}

thread_local! {
    static ST: RefCell<St> = RefCell::new(St::default());
}

fn st<T>(f: impl FnOnce(&mut St) -> T) -> T {
    ST.with(|s| f(&mut s.borrow_mut()))
}

// ----------------------------------------------------------------- helpers

/// A file name of the macro as a path (relative names: the default
/// directory; in tests the test's own folder: `mac6c::file_path`).
fn path_of(wp: &Wp, name: &str) -> Result<PathBuf, Stop> {
    crate::mac6c::file_path(wp, name)
}

/// … of a document: a name without extension gets the default format's.
fn doc_path(wp: &Wp, name: &str) -> Result<PathBuf, Stop> {
    Ok(crate::fileio::with_default_ext(&path_of(wp, name)?))
}

fn io<T>(r: std::io::Result<T>) -> Result<T, Stop> {
    r.map_err(|e| Stop::Error(e.to_string()))
}

/// Another document cannot be opened, made, closed or switched to while a
/// footnote, header or other sub-editor is open (its document is kept aside).
fn no_sub_editor(wp: &Wp) -> R {
    // (also not while a note or header of another document waits)
    if wp.in_sub_editor() || wp.waiting_sub_editor().is_some() {
        return err(crate::ui::SUB_EDITOR_OPEN);
    }
    ok()
}

/// … nor while a box, a list or Table Edit is on top of the text: what the
/// box keeps for its OK and Cancel (the text as it found it, Undo) belongs
/// to the document it was opened on.  (The commands of `mac6c::DOC_COMMANDS`
/// do nothing then; this stops any other way there.)
fn no_other_doc(wp: &Wp) -> R {
    no_sub_editor(wp)?;
    if crate::mac6c::in_dialog(wp) {
        return err("Not while a box is open");
    }
    ok()
}

/// Switch to document `k`; an error when it cannot be done.
fn switch(wp: &mut Wp, k: usize) -> R {
    no_other_doc(wp)?;
    if !wp.switch_to(k) {
        return err("Invalid parameter");
    }
    ok()
}

fn free_doc(wp: &Wp) -> Result<usize, Stop> {
    match (0..wp.docs.len()).find(|&k| !wp.doc_in_use(k)) {
        Some(k) => Ok(k),
        None => err("All documents are in use"),
    }
}

/// Change a setting as Setup does (saved and applied; a headless run keeps the settings file as it is).
fn setting(wp: &mut Wp, f: impl FnOnce(&mut Settings)) -> R {
    if headless() {
        let mut s = wp.settings.clone();
        f(&mut s);
        s.apply(wp);
    } else {
        crate::setup::change(wp, f);
    }
    wp.after_edit();
    ok()
}

/// A setting this program has in one way only: accepted when the macro
/// asks for that way (`want`, also when the parameter is left out); any
/// other value stops the macro.
fn only(a: &Args, k: usize, want: i64, what: &str) -> R {
    if a.int_or(k, want) == want {
        ok()
    } else {
        err(&format!("Macro command {what} is not available"))
    }
}

fn flag(wp: &mut Wp, a: &Args, f: fn(&mut Settings, bool)) -> R {
    let on = a.on(0, true);
    setting(wp, |s| f(s, on))
}

/// A Location of Files entry: an empty path takes the entry away.
fn location(wp: &mut Wp, a: &Args, f: fn(&mut Settings, Option<PathBuf>)) -> R {
    let t = a.s(0).trim().to_string();
    let p = if t.is_empty() { None } else { Some(PathBuf::from(t)) };
    if p.as_ref().is_some_and(|d| !d.is_dir()) {
        return err("Directory not found");
    }
    setting(wp, |s| f(s, p))
}

// --------------------------------------------------------------- documents

/// The document goes without being saved, as Exit answered with No does
/// it: its unsaved text is kept in the history.
fn discard(wp: &mut Wp, k: usize) {
    // (not in a test or a headless run: the user's history stays as it is)
    if !headless() && wp.docs[k].modified && !wp.docs[k].is_empty() {
        let p = wp.docs[k].path.clone();
        crate::history::record(&wp.docs[k].doc, p.as_deref(), "discarded");
    }
    crate::history::clear_recovery(&wp.docs[k], k);
    let reveal = wp.docs[k].reveal;
    wp.docs[k] = wp.fresh_editor();
    wp.docs[k].reveal = reveal;
}

fn close(wp: &mut Wp) -> R {
    no_other_doc(wp)?;
    let old = wp.cur;
    discard(wp, old);
    // on to the document Switch would go to, or the next one in use
    let next = Some(wp.prev).filter(|&k| k != old && wp.doc_in_use(k)).or_else(|| (0..wp.docs.len()).find(|&k| k != old && wp.doc_in_use(k)));
    if let Some(k) = next {
        switch(wp, k)?;
        wp.prev = (0..wp.docs.len()).find(|&j| j != k && wp.doc_in_use(j)).unwrap_or(old);
    }
    wp.after_edit();
    ok()
}

fn open_file(wp: &mut Wp, name: &str, copy: bool) -> R {
    let p = doc_path(wp, name)?;
    if !p.is_file() {
        return err(&format!("File not found — {}", p.display()));
    }
    no_other_doc(wp)?;
    if wp.doc_in_use(wp.cur) {
        let k = free_doc(wp)?;
        switch(wp, k)?;
    }
    // (the format parameter is not needed: the program sees what a file is)
    wp.retrieve(&p);
    if copy {
        let e = wp.ed();
        if e.path.is_some() {
            e.path = None;
            e.modified = true;
        }
    }
    wp.after_edit();
    ok()
}

fn file_retrieve(wp: &mut Wp, a: &Args) -> R {
    // (inside a graphics box being made the file fills the box)
    if let Some(r) = crate::mac6c_gfx::retrieve_into_box(wp, &a.s(0)) {
        return r;
    }
    let p = doc_path(wp, &a.s(0))?;
    if !p.is_file() {
        return err(&format!("File not found — {}", p.display()));
    }
    if wp.ed_ref().is_empty() && wp.ed_ref().path.is_none() {
        wp.retrieve(&p);
    } else {
        // into the document at the cursor (a macro is not asked first)
        if crate::fileio::is_encrypted(&p) {
            return err("The file is protected by a password");
        }
        let doc = io(crate::fileio::load(&p))?;
        let mut els = doc.els.clone();
        crate::carry::adopt_from(wp, &doc, &mut els);
        wp.ed().insert_els(&els);
    }
    wp.after_edit();
    ok()
}

/// The bytes of the document in a format of the language's list that this program writes.
fn in_format(doc: &Document, format: i64) -> Option<Vec<u8>> {
    Some(match format {
        2 => crate::wp5w::write(doc),
        4..=6 => crate::fmt_wp6w::write(doc),
        150 => crate::export::to_rtf(doc).into_bytes(),
        // ASCII text: the DOS code page
        160 | 165 | 166 => crate::export::to_text(doc, crate::export::TextEnc::Dos850).0,
        _ => return None,
    })
}

fn file_save(wp: &mut Wp, a: &Args) -> R {
    // (in a footnote, a header, a comment or any other text opened apart
    // nothing is saved, as with Save: its text is not the document)
    if wp.in_sub_editor() {
        return ok();
    }
    let p = if a.s(0).trim().is_empty() {
        match wp.ed_ref().path.clone() {
            Some(p) => crate::mac6c::file_ok(p)?,
            None => return err("The document has no name"),
        }
    } else {
        doc_path(wp, &a.s(0))?
    };
    if !a.has(1) {
        // the format follows the name (and the file that is there), as a plain save does
        wp.do_save(&p);
        return ok();
    }
    let Some(bytes) = in_format(&wp.ed_ref().doc, a.int(1)) else { return err("This file format is not written by Blue Screen Writer 51") };
    io(crate::fileio::save_bytes(&p, &bytes))?;
    if crate::mac6c::settings_files() {
        crate::recent::remember(wp, &p);
    }
    let e = wp.ed();
    e.disk_stamp = crate::history::file_stamp(&p);
    e.clean_fp = Some(crate::history::fingerprint(&e.doc));
    e.path = Some(p);
    e.modified = false;
    ok()
}

/// The block, or the whole document when Block is off.
fn block_or_doc(wp: &Wp) -> Vec<El> {
    let e = wp.ed_ref();
    e.block_els().unwrap_or_else(|| e.doc.els.clone())
}

fn append_to(wp: &mut Wp, a: &Args, delete: bool) -> R {
    let p = doc_path(wp, &a.s(0))?;
    let els = block_or_doc(wp);
    io(crate::fileio::append(&p, &els, &wp.ed_ref().doc))?;
    crate::mac6c::ed(wp, |e| {
        if !delete {
            e.block_anchor = None;
        } else if e.block_anchor.is_some() {
            e.delete_block();
        } else {
            let n = e.doc.els.len();
            e.cursor = 0;
            e.delete_range(0, n, true);
        }
    })
}

fn exit_program(wp: &mut Wp) -> R {
    // (a silent run, /silent: the macro ends here, asking nothing; the run
    // saves the document as it is with /saveto…)
    if crate::batch::playing() {
        wp.quit = true;
        return ok();
    }
    // (never in a test or a headless run: the run goes on)
    if headless() {
        return ok();
    }
    no_other_doc(wp)?;
    // nothing unsaved: leave; else the program asks for the first unsaved document, as Exit All does
    match (0..wp.docs.len()).find(|&k| wp.docs[k].modified && wp.doc_in_use(k)) {
        None => wp.quit = true,
        Some(k) => {
            if k != wp.cur {
                switch(wp, k)?;
            }
            wp.exit_flow();
        }
    }
    ok()
}

/// The next (or the one before) of the documents in use.
fn window_step(wp: &mut Wp, back: bool) -> R {
    let n = wp.docs.len();
    let k = (1..n).map(|d| if back { (wp.cur + n - d) % n } else { (wp.cur + d) % n }).find(|&k| wp.doc_in_use(k));
    if let Some(k) = k {
        switch(wp, k)?;
    }
    ok()
}

fn tile(wp: &mut Wp, mode: u8) -> R {
    wp.tile_mode = mode;
    wp.after_edit();
    ok()
}

/// The fields of the summary this program keeps.
fn summary_field(wp: &mut Wp, a: &Args) -> R {
    let text = a.s(1);
    let e = wp.ed();
    let s = &mut e.doc.summary;
    match a.int(0) {
        17 => s.descriptive_name = text,
        18 => s.doc_type = text,
        46 => s.subject = text,
        2 => s.account = text,
        26 => s.keywords = text,
        5 => s.author = text,
        48 => s.typist = text,
        // (the abstract is the one long text the summary keeps)
        1 | 13 => s.comments = text,
        _ => return err("This summary field is not kept by Blue Screen Writer 51"),
    }
    e.modified = true;
    ok()
}

fn initial_font(wp: &mut Wp, a: &Args) -> R {
    let mut f = wp.ed_ref().doc.init.font.clone();
    if !a.s(0).trim().is_empty() {
        f.name = a.s(0);
    }
    if a.has(1) {
        // a plain number is points; a measurement is that height
        let pts = match a.val(1) {
            Val::Unit(w) => w * 72.0 / 1200.0,
            v => v.num(),
        };
        if !(1.0..=999.0).contains(&pts) {
            return err("Invalid parameter");
        }
        f.size_cpt = (pts * 100.0).round() as u32;
    }
    crate::mac6c::ed(wp, |e| {
        e.doc.init.font = FontSpec { name: f.name, size_cpt: f.size_cpt };
        e.modified = true;
        e.relayout();
    })
}

// ------------------------------------------------------ search and replace

fn hit(els: &[El], i: usize, needle: &[El], s: (bool, bool, bool)) -> bool {
    let (case, whole, exact) = s;
    if i + needle.len() > els.len() {
        return false;
    }
    let same = needle.iter().zip(&els[i..]).all(|(n, e)| match (n, e) {
        (El::Ch(a), El::Ch(b)) => a == b || (!case && a.to_lowercase().eq(b.to_lowercase())),
        (El::Code(a), El::Code(b)) => if exact { a == b } else { crate::editor::code_matches(a, b) },
        _ => false,
    });
    if !same || !whole {
        return same;
    }
    let wc = |e: Option<&El>| matches!(e, Some(El::Ch(c)) if c.is_alphanumeric());
    !wc(i.checked_sub(1).and_then(|j| els.get(j))) && !wc(els.get(i + needle.len()))
}

/// The matches that lie in `lo..hi`, without overlap: from the front, or from the back.
fn matches(els: &[El], needle: &[El], lo: usize, hi: usize, forward: bool, s: (bool, bool, bool), max: usize) -> Vec<usize> {
    let n = needle.len();
    let mut out = vec![];
    if n == 0 || hi < lo + n {
        return out;
    }
    let (mut i, last) = (if forward { lo } else { hi - n }, hi - n);
    while out.len() < max && i >= lo && i <= last {
        let found = hit(els, i, needle, s);
        if found {
            out.push(i);
        }
        let step = if found { n } else { 1 };
        if forward {
            i += step;
        } else if i >= lo + step {
            i -= step;
        } else {
            break;
        }
    }
    out
}

/// The string of SearchString / ReplaceString.  A line break inside the macro's text is no hard
/// return (as the real 6.2: such a search finds nothing; a replacement goes without it).
fn text_els(s: &str, search: bool) -> Vec<El> {
    s.chars()
        .filter_map(|c| match c {
            '\r' => None,
            '\n' => search.then_some(El::Ch('\n')),
            '\t' => Some(El::Code(Code::Tab)),
            c => Some(El::Ch(c)),
        })
        .collect()
}

fn search(wp: &mut Wp, forward: bool, a: &Args) -> R {
    if a.int_or(0, 0) == 1 {
        // Extended: also the texts inside codes (the program's extended search)
        return if crate::extsearch::search(wp, forward) {
            wp.after_edit();
            ok()
        } else {
            wp.message = None;
            Err(Stop::NotFound)
        };
    }
    let needle = wp.last_search.clone();
    let s = st(|s| (s.case, s.whole, s.exact));
    let e = wp.ed_ref();
    // (backward: a match that ends right at the cursor is the one found last, so it is passed over)
    let (lo, hi) = if forward { (e.cursor, e.doc.els.len()) } else { (0, e.cursor.saturating_sub(1)) };
    // (nothing found: the cursor stays where it is)
    let Some(&i) = matches(&e.doc.els, &needle, lo, hi, forward, s, 1).first() else { return Err(Stop::NotFound) };
    mark_prev(wp);
    // behind the match, in either direction (as the real 6.2)
    crate::mac6c::ed(wp, |e| e.cursor = i + needle.len())
}

fn replace(wp: &mut Wp, forward: bool) -> R {
    let (needle, rep) = (wp.last_search.clone(), wp.last_replace.clone());
    let (s, confirm, limit) = st(|s| ((s.case, s.whole, s.exact), s.confirm, s.limit));
    if confirm {
        // every match is asked about: the program's own Confirm? question (it searches forward)
        if !forward {
            return err("Replace backward with confirmation is not available");
        }
        // (with Block on in the block only, as the replace of the keys)
        crate::search62::begin(true);
        if needle.is_empty() || !crate::search62::start_confirm(wp, true) {
            wp.message = None;
            return Err(Stop::NotFound);
        }
        wp.after_edit();
        wp.push(Box::new(crate::ui::ReplaceConfirm));
        return ok();
    }
    let e = wp.ed_ref();
    // in the block when Block is on, else from the cursor to the end (or back to the top)
    let block = e.block_range();
    let (lo, hi) = block.unwrap_or(if forward { (e.cursor, e.doc.els.len()) } else { (0, e.cursor) });
    let mut at = matches(&e.doc.els, &needle, lo, hi, forward, s, limit.unwrap_or(usize::MAX));
    if at.is_empty() {
        return Err(Stop::NotFound);
    }
    at.sort_unstable();
    let old = &e.doc.els;
    let mut out: Vec<El> = Vec::with_capacity(old.len());
    let (mut i, mut k, mut first, mut last) = (0, 0, 0, 0);
    while i < old.len() {
        if k < at.len() && at[k] == i {
            if k == 0 {
                first = out.len();
            }
            out.extend(rep.iter().cloned());
            last = out.len();
            i += needle.len();
            k += 1;
        } else {
            out.push(old[i].clone());
            i += 1;
        }
    }
    mark_prev(wp);
    crate::mac6c::ed(wp, |e| {
        e.block_anchor = None;
        e.set_els(out);
        // as the real 6.2: forward in front of the last one replaced, backward behind it
        e.cursor = (if forward { last - rep.len() } else { first + rep.len() }).min(e.doc.els.len());
        e.doc.normalize_attrs_keep(&mut e.cursor);
        // (codes may have gone with that: the layout is of the text as it is)
        e.relayout();
    })
}

/// Specific Codes: the commands up to SpecificStringEnd put their codes
/// into a document that is not in use, from where they become the string.
fn specific_begin(wp: &mut Wp, kind: u8) -> R {
    no_sub_editor(wp)?;
    if st(|s| s.spec.is_some()) {
        return err("SpecificStringEnd is missing");
    }
    let k = free_doc(wp)?;
    st(|s| s.spec = Some((kind, k, wp.cur, wp.prev)));
    wp.cur = k;
    ok()
}

fn specific_end(wp: &mut Wp) -> R {
    let Some((kind, k, cur, prev)) = st(|s| s.spec.take()) else { return err("Specific…StringBegin is missing") };
    let els = std::mem::take(&mut wp.docs[k].doc.els);
    wp.docs[k] = wp.fresh_editor();
    wp.cur = cur;
    wp.prev = prev;
    match kind {
        1 => wp.last_replace = els,
        _ => {
            wp.last_search = els;
            st(|s| s.exact = true);
            if kind == 2 {
                wp.last_replace.clear();
            }
        }
    }
    wp.after_edit();
    ok()
}

/// The macros have ended (also by an error, Cancel or QUIT) with a
/// Specific…StringBegin and no SpecificStringEnd: back to the document
/// they were in, the scratch document empty again (else the user would go
/// on typing in a document that is not in use).
pub(crate) fn macros_ended(wp: &mut Wp) {
    if let Some((_, k, cur, prev)) = st(|s| s.spec.take()) {
        if k < wp.docs.len() {
            wp.docs[k] = wp.fresh_editor();
        }
        if cur < wp.docs.len() {
            wp.cur = cur;
            wp.prev = prev;
        }
        wp.after_edit();
    }
}

// ----------------------------------------------------------- cut and paste

/// Cut or Copy: the block into the buffer (and onto the clipboard), or
/// the column / rectangle of the block into its own buffer.
fn take_block(wp: &mut Wp, cut: bool) -> R {
    let shape = st(|s| s.shape.take());
    if wp.ed_ref().block_anchor.is_none() {
        return ok();
    }
    match shape {
        Some(sh) => {
            let p = crate::colmove::pieces(wp.ed(), sh);
            if p.is_empty() {
                return err("Block not on");
            }
            // (not through a table: its codes would be cut apart)
            if crate::colmove::refused(wp, sh, &p) {
                return err(wp.message.clone().unwrap_or_default().trim_start_matches("ERROR: "));
            }
            let rows = crate::colmove::rows_of(wp.ed_ref(), &p);
            if cut {
                crate::colmove::cut(wp.ed(), &p);
            } else {
                wp.ed().block_anchor = None;
            }
            crate::colmove::BUFFER.with(|b| b.borrow_mut()[sh as usize] = Some(rows));
            crate::carry::keep_shape(wp, sh as usize);
        }
        None => {
            let els = wp.ed_ref().block_els().unwrap_or_default();
            if cut {
                wp.ed().delete_block();
            } else {
                wp.ed().block_anchor = None;
            }
            crate::clipboard::export_block(wp, &els);
            crate::carry::keep_block(wp, els);
        }
    }
    st(|s| s.taken = shape);
    wp.after_edit();
    ok()
}

/// Paste: the clipboard of the system when it is newer than what was cut
/// or copied here (as `move62::paste`), else what was cut or copied.
fn paste(wp: &mut Wp) -> R {
    let els = if crate::clipboard::is_newest() { crate::clipboard::get_els_here(wp).ok().flatten() } else { None };
    put_back(wp, els)
}

/// `els`, or what was cut or copied last, at the cursor.
fn put_back(wp: &mut Wp, els: Option<Vec<El>>) -> R {
    match st(|s| s.taken) {
        Some(sh) if els.is_none() => crate::colmove::retrieve(wp, sh),
        _ => {
            if let Some(c) = els.or_else(|| crate::carry::block_for(wp)) {
                if wp.settings.typing_replaces_block && wp.ed_ref().block_anchor.is_some() {
                    wp.ed().delete_block();
                }
                // (as the real 6.2: the cursor stays in front of what is pasted)
                let at = wp.ed_ref().cursor;
                wp.ed().insert_els(&c);
                wp.ed().cursor = at;
            }
        }
    }
    wp.after_edit();
    ok()
}

fn block_shape(wp: &mut Wp, sh: Shape) -> R {
    if wp.ed_ref().block_anchor.is_none() {
        return err("Block not on");
    }
    st(|s| s.shape = Some(sh));
    ok()
}

/// The system's clipboard (in a headless run the program's private one).
fn clipboard_save(wp: &mut Wp, append: bool) -> R {
    let mut els = if append { crate::clipboard::get_els_here(wp).ok().flatten().unwrap_or_default() } else { vec![] };
    els.extend(block_or_doc(wp));
    wp.ed().block_anchor = None;
    crate::clipboard::export_block(wp, &els);
    wp.after_edit();
    ok()
}

// ---------------------------------------------------------------- printing

/// Send pages of the document to the printer (never in a headless run).
fn print(wp: &mut Wp, pick: impl FnOnce(&mut Wp, Vec<Page>) -> Vec<Page>) -> R {
    // (Print in a note, a comment and the like: nothing, as with the key)
    if headless() || wp.in_sub_editor() {
        return ok();
    }
    let all = crate::print::pages_of(wp);
    let pages = pick(wp, all);
    let name = wp.doc_label();
    crate::print::print_job(wp, pages, &name);
    ok()
}

fn print_block(wp: &mut Wp) -> R {
    let Some(els) = wp.ed_ref().block_els() else { return err("Block not on") };
    wp.ed().block_anchor = None;
    if headless() {
        return ok();
    }
    // (as Print with Block on does it)
    let mut d = wp.ed_ref().doc.clone();
    d.els = els;
    let mut ed = crate::editor::Editor::with_doc(d, None);
    ed.set_metrics(Box::new(crate::fonts::TtfMetrics::new()));
    let m = crate::fonts::TtfMetrics::new();
    let pages = crate::page::build_pages(&ed.doc, &ed.layout, &m);
    crate::print::send_to_printer(wp, &pages, "Block");
    ok()
}

fn print_multiple(wp: &mut Wp, a: &Args) -> R {
    let (range, odd_even, backward) = (a.s(0), a.int_or(4, 0), a.int_or(7, 0) == 1);
    print(wp, |_, all| {
        let want = crate::print::parse_pages(&range, all.len() as u32);
        let mut pages: Vec<Page> = all.into_iter().filter(|p| want.contains(&p.number) && (odd_even == 0 || (p.number % 2 == 1) == (odd_even == 2))).collect();
        if backward {
            pages.reverse();
        }
        pages
    })
}

fn quality(wp: &mut Wp, a: &Args, graphics: bool) -> R {
    let q = a.int(0);
    if !(0..=3).contains(&q) {
        return err("Invalid parameter");
    }
    setting(wp, |s| if graphics { s.graphics_quality = q as u8 } else { s.text_quality = q as u8 })
}

fn copies(wp: &mut Wp, a: &Args) -> R {
    wp.print_copies = a.int_or(0, 1).clamp(1, 999) as u32;
    ok()
}

fn copies_by(wp: &mut Wp, a: &Args) -> R {
    let printer = a.int(0) != 0;
    setting(wp, |s| s.copies_by_printer = printer)
}

/// A key for Print Preview (View Document), when a macro has it on the screen.
pub(crate) fn preview(wp: &mut Wp, i: Input) -> R {
    let d = st(|s| s.preview);
    if d == 0 || wp.screens.len() != d {
        return err("Print Preview is not on the screen");
    }
    wp.input(i);
    ok()
}

fn pv(wp: &mut Wp, f: Func) -> R {
    preview(wp, Input::Func(f))
}

// ------------------------------------------------------------------- tools

fn speller(wp: &mut Wp, kind: crate::spell::Kind) -> R {
    let mut s = crate::spell::Spell::new(wp);
    s.begin(wp, kind);
    wp.push(Box::new(s));
    ok()
}

/// The QuickFinder index with this description.
fn qf_def(name: &str) -> Result<crate::quickfinder::Def, Stop> {
    match crate::quickfinder::load_defs().0.into_iter().find(|d| d.name.eq_ignore_ascii_case(name.trim())) {
        Some(d) => Ok(d),
        None => err("QuickFinder index not found"),
    }
}

/// The path of the Personal or Shared list of QuickFinder indexes (empty: the standard one).
fn qf_location(a: &Args, shared: bool) -> R {
    let t = a.s(0).trim().to_string();
    let p = if t.is_empty() { None } else { Some(PathBuf::from(t)) };
    if p.as_ref().is_some_and(|d| !d.is_dir()) {
        return err("Directory not found");
    }
    // (a headless run writes no settings; a test only into a folder of its own)
    if headless() && !crate::quickfinder::has_test_root() {
        return ok();
    }
    let mut l = crate::quickfinder::locations();
    if shared {
        l.shared = p;
    } else {
        l.personal = p;
    }
    io(crate::quickfinder::save_locations(&l))?;
    ok()
}

/// A QuickFinder definition kept (in the settings folder: not in a headless run, see `mac6c::settings_files`).
fn qf_store(d: crate::quickfinder::Def) {
    if crate::mac6c::settings_files() {
        crate::quickfinder::store_def(d);
    }
}

fn qf_generate(wp: &mut Wp, name: &str, regenerate: bool) -> R {
    let d = qf_def(name)?;
    // (the index files are written in the settings folder or the index's own place)
    if !crate::mac6c::settings_files() {
        return ok();
    }
    let cwd = wp.cwd.clone();
    wp.push(crate::quickfinder::start_job(d, regenerate, None, cwd));
    ok()
}

/// A layout's file: where it lies in the macro directories, else its name where new ones are written.
fn kbd_file(wp: &Wp, name: &str) -> Result<PathBuf, Stop> {
    let name = name.trim();
    if name.is_empty() {
        return err("Invalid parameter");
    }
    // (a test without macro folders of its own: its own folder, never the settings folder)
    let dir = if cfg!(test) && wp.macro_dirs.is_empty() { crate::mac6c::file_path(wp, ".")? } else { crate::macros::save_dir(wp) };
    // a layout that is there under its own spelling (file systems that ignore case too), else a new name in capitals
    let want = if std::path::Path::new(name).extension().is_some() { name.to_string() } else { format!("{name}.wpk") };
    let in_dir = |d: &PathBuf| std::fs::read_dir(d).ok().and_then(|rd| rd.flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&want))));
    let there = in_dir(&dir).or_else(|| wp.macro_dirs.iter().find_map(in_dir));
    crate::mac6c::file_ok(there.unwrap_or_else(|| dir.join(if want.ends_with(".wpk") && !name.contains('.') { want.to_uppercase() } else { want.clone() })))
}

fn kbd_select(wp: &mut Wp, a: &Args) -> R {
    if a.int_or(1, 0) == 4 {
        return err("The Equation Editor has no keyboard of its own");
    }
    let p = kbd_file(wp, &a.s(0))?;
    if let Err(e) = crate::wpk::load(&p) {
        return err(&format!("Keyboard {}: {e}", p.display()));
    }
    setting(wp, |s| s.keyboard = Some(p))
}

/// A template by its name (with or without extension) in the template folder, or in `dir`.
fn template_file(wp: &Wp, name: &str, dir: &str) -> Result<PathBuf, Stop> {
    let name = name.trim();
    let files: Vec<PathBuf> = if dir.trim().is_empty() {
        crate::templates::list(wp)
    } else {
        std::fs::read_dir(wp.resolve_path(dir)).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect()).unwrap_or_default()
    };
    let is = |p: &PathBuf, part: Option<&std::ffi::OsStr>| part.is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name)) && p.is_file();
    match files.iter().find(|p| is(p, p.file_name())).or_else(|| files.iter().find(|p| is(p, p.file_stem()))) {
        Some(p) => crate::mac6c::file_ok(p.clone()),
        None => err("Template not found"),
    }
}

fn quickcorrect_delete(a: &Args) -> R {
    let word = a.s(0).trim().to_string();
    if !crate::mac6c::settings_files() {
        return ok();
    }
    let p = crate::mac6c::file_ok(crate::aids::user_list_path())?;
    let Ok(text) = std::fs::read_to_string(&p) else { return ok() };
    // lines `wrong=right` or `XX:wrong=right`
    let keep = |l: &&str| {
        let Some((w, _)) = l.split_once('=') else { return true };
        let w = w.trim();
        l.trim_start().starts_with('#') || !(w == word || w.split_once(':').is_some_and(|(_, w)| w == word))
    };
    let out: String = text.lines().filter(keep).map(|l| format!("{l}\n")).collect();
    io(std::fs::write(p, out))?;
    ok()
}

fn start_program(wp: &mut Wp, a: &Args) -> R {
    if headless() {
        return ok();
    }
    let mut c = std::process::Command::new(a.s(0).trim());
    c.args(a.s(1).split_whitespace());
    if !a.s(2).trim().is_empty() {
        c.current_dir(wp.resolve_path(&a.s(2)));
    }
    match c.spawn() {
        Ok(_) => ok(),
        Err(e) => err(&format!("Can't start {} — {e}", a.s(0))),
    }
}

// ------------------------------------------------------------------- setup

fn units(wp: &mut Wp, a: &Args, status: bool) -> R {
    // inches, inches (i), centimeters, millimeters, points, 1200ths, 4.2 units
    let c = match a.int(0) {
        0 | 1 => '"',
        2 => 'c',
        4 => 'p',
        5 => 'w',
        6 => 'u',
        _ => return err("This unit of measure is not available"),
    };
    setting(wp, |s| if status { s.unit_status = c } else { s.unit_entry = c })
}

fn reveal_size(wp: &mut Wp, a: &Args) -> R {
    // a percentage of the screen; the program counts lines of a 25-line screen
    if !a.has(0) {
        return ok();
    }
    // (kept as given, 5 to 95 as 6.2 takes it, and in lines for 5.1's setting)
    let p = a.n(0).round().clamp(5.0, 95.0) as usize;
    setting(wp, |s| {
        s.reveal_pct = p;
        s.reveal_rows = ((p * 25 + 50) / 100).clamp(1, 20);
    })
}

fn display_mode(wp: &mut Wp, a: &Args) -> R {
    let v = match a.int(0) {
        1 => "text",
        2 => "graphics",
        3 => "page",
        _ => return err("Invalid parameter"),
    };
    setting(wp, |s| s.screen_view = v.into())
}

fn default_format(wp: &mut Wp, a: &Args) -> R {
    let ext = match a.int(0) {
        2 => "wp5",
        4..=6 => "wpd",
        150 => "rtf",
        160 | 165 => "txt",
        _ => return err("This file format is not written by Blue Screen Writer 51"),
    };
    setting(wp, |s| s.default_format = ext.into())
}


/// A 6.x key of Print Preview (those are there when Setup shows the 6.x extras).
fn pvx(wp: &mut Wp, keys: &[Input]) -> R {
    if !crate::dlg::extras() {
        return err("This Print Preview command needs the 6.x extras (Setup)");
    }
    for k in keys {
        preview(wp, k.clone())?;
    }
    ok()
}

fn thumbs(wp: &mut Wp, c: char) -> R {
    pvx(wp, &[Input::Char('5'), Input::Char(c)])
}

/// Control Printer: cancel, hold or release the current job (or all jobs) in the system's queue.
fn printer_control(wp: &mut Wp, c: crate::printx::Ctl, all: bool) -> R {
    if headless() {
        return ok();
    }
    let printer = crate::printx::queue_name(wp);
    let jobs = crate::printx::queue(&printer).map_err(Stop::Error)?;
    let ids: Vec<u32> = if all { jobs.iter().map(|j| j.id).collect() } else { jobs.iter().find(|j| j.active).or(jobs.first()).map(|j| vec![j.id]).unwrap_or_default() };
    for id in ids {
        crate::printx::control(&printer, id, c).map_err(Stop::Error)?;
    }
    ok()
}

// --------------------------------------------- file manager, summary, personal

/// The File Manager's Setup (what holds until the program ends; FileManagerSaveSetup keeps it).
fn file_manager(f: impl FnOnce(&mut crate::filelist::more::Opts)) -> R {
    let mut o = crate::filelist::more::opts();
    f(&mut o);
    crate::filelist::more::set_opts(o);
    ok()
}

fn summary_save(wp: &mut Wp, a: &Args) -> R {
    if !a.s(2).trim().is_empty() {
        return err("Only the summary of the document on the screen is saved");
    }
    let p = doc_path(wp, &a.s(0))?;
    if wp.ed_ref().path.as_deref() == Some(p.as_path()) {
        return err("That is the document itself");
    }
    let d = crate::summary62::document(wp);
    // Append! (0) adds it to the end of the file, Replace! (1) writes the file anew
    let r = if a.int_or(1, 1) == 0 && p.is_file() {
        let mut els = vec![El::Code(Code::HRt)];
        els.extend(d.els.iter().cloned());
        crate::fileio::append(&p, &els, &d)
    } else {
        crate::fileio::save(&p, &d)
    };
    io(r)?;
    ok()
}

fn summary_print(wp: &mut Wp, a: &Args) -> R {
    // (the summary of a file on disk, or of the document on the screen)
    let file = if a.s(0).trim().is_empty() { None } else { Some(doc_path(wp, &a.s(0))?) };
    let doc = match &file {
        Some(p) => {
            let d = io(crate::fileio::load(p))?;
            Document::from_text(&crate::summary62::text(&d.summary, &p.display().to_string(), ""))
        }
        None => crate::summary62::document(wp),
    };
    if headless() {
        return ok();
    }
    let mut ed = crate::editor::Editor::with_doc(doc, None);
    ed.set_metrics(Box::new(crate::fonts::TtfMetrics::new()));
    let m = crate::fonts::TtfMetrics::new();
    let pages = crate::pagex::sheets(&ed.doc, crate::page::build_pages(&ed.doc, &ed.layout, &m), &ed.layout);
    crate::print::send_to_printer(wp, &pages, "Document Summary");
    ok()
}

/// PersonalInfo: an item of the set being edited (the program keeps one set: its name is not kept).
fn personal_item(a: &Args) -> R {
    // Name, Title, Organization, Address, City/State/ZIP, Telephone, Fax of the language
    let k = match a.int(0) {
        0 => return if st(|s| s.personal.is_some()) { ok() } else { err("PersonalInfoBegin is missing") },
        n @ 1..=5 => n as usize - 1,
        7 => 5,
        8 => 6,
        _ => return err("This item of the personal information is not kept by Blue Screen Writer 51"),
    };
    let text = a.s(1);
    st(|s| match s.personal.as_mut() {
        Some(v) => {
            v[k] = text;
            ok()
        }
        None => err("PersonalInfoBegin is missing"),
    })
}

pub const CMDS: &[(&str, H)] = &[
    // ---- documents
    ("FileNew", |wp, _| {
        no_other_doc(wp)?;
        let k = free_doc(wp)?;
        switch(wp, k)
    }),
    ("FileOpen", |wp, a| open_file(wp, &a.s(0), false)),
    ("FileOpenAsCopy", |wp, a| open_file(wp, &a.s(0), true)),
    ("FileRetrieve", file_retrieve),
    ("FileSave", file_save),
    // (a document without a name: the program's Save prompt)
    ("Save", |wp, _| {
        // (nor the text of a note, a comment, a style as the document)
        if wp.in_sub_editor() && wp.ed_ref().block_anchor.is_none() {
            return ok();
        }
        match wp.ed_ref().path.clone() {
            Some(p) => {
                let p = crate::mac6c::file_ok(p)?;
                wp.do_save(&p);
            }
            None => wp.save_flow(false),
        }
        ok()
    }),
    ("Close", |wp, _| close(wp)),
    ("ClearDoc", |wp, _| {
        no_other_doc(wp)?;
        discard(wp, wp.cur);
        wp.after_edit();
        ok()
    }),
    ("CloseAllDocuments", |wp, _| {
        no_other_doc(wp)?;
        for k in 0..wp.docs.len() {
            if wp.doc_in_use(k) {
                discard(wp, k);
            }
        }
        switch(wp, 0)?;
        wp.prev = 1;
        wp.after_edit();
        ok()
    }),
    ("ExitWordPerfect", |wp, _| exit_program(wp)),
    ("SwitchDoc", |wp, a| {
        let k = if a.has(0) { a.int(0) - 1 } else { wp.prev as i64 };
        if !(0..wp.docs.len() as i64).contains(&k) {
            return err("Invalid parameter");
        }
        switch(wp, k as usize)
    }),
    ("WindowNext", |wp, _| window_step(wp, false)),
    ("WindowPrevious", |wp, _| window_step(wp, true)),
    ("WindowTile", |wp, _| tile(wp, 1)),
    ("WindowCascade", |wp, _| tile(wp, 2)),
    ("WindowMaximize", |wp, _| tile(wp, 0)),
    ("AppendToFile", |wp, a| append_to(wp, a, false)),
    ("DeleteAppend", |wp, a| append_to(wp, a, true)),
    ("BlockSave", |wp, a| {
        let p = doc_path(wp, &a.s(0))?;
        let Some(els) = wp.ed_ref().block_els() else { return err("Block not on") };
        let d = crate::carry::doc_of(&wp.ed_ref().doc, els);
        io(crate::fileio::save(&p, &d))?;
        // (the block stays on, as in the real 6.2)
        ok()
    }),
    ("FileCopy", |wp, a| {
        let (from, to) = (path_of(wp, &a.s(0))?, path_of(wp, &a.s(1))?);
        let to = if to.is_dir() { to.join(from.file_name().unwrap_or_default()) } else { to };
        // (a file that is there is replaced without a question, as the
        // real 6.2 does; measured.  Never a file by itself.)
        if from.canonicalize().is_ok_and(|a| to.canonicalize().is_ok_and(|b| a == b)) {
            return err("A file cannot be copied to itself");
        }
        io(std::fs::copy(from, to))?;
        ok()
    }),
    ("FileDelete", |wp, a| {
        io(std::fs::remove_file(path_of(wp, &a.s(0))?))?;
        ok()
    }),
    ("FileMoveRename", |wp, a| {
        let (from, to) = (path_of(wp, &a.s(0))?, path_of(wp, &a.s(1))?);
        let to = if to.is_dir() { to.join(from.file_name().unwrap_or_default()) } else { to };
        io(std::fs::rename(from, to))?;
        ok()
    }),
    ("DirectoryCreate", |wp, a| {
        io(std::fs::create_dir(path_of(wp, &a.s(0))?))?;
        ok()
    }),
    ("DirectoryRemove", |wp, a| {
        io(std::fs::remove_dir(path_of(wp, &a.s(0))?))?;
        ok()
    }),
    ("DirectoryDefault", |wp, a| {
        let p = path_of(wp, &a.s(0))?;
        if !p.is_dir() {
            return err("Directory not found");
        }
        wp.cwd = p;
        ok()
    }),
    ("PasswordAddChange", |wp, a| {
        let pw = a.s(0);
        if pw.is_empty() {
            return err("Invalid parameter");
        }
        let e = wp.ed();
        e.doc.password = Some(pw);
        e.modified = true;
        ok()
    }),
    ("PasswordRemove", |wp, _| {
        let e = wp.ed();
        if e.doc.password.take().is_some() {
            e.modified = true;
        }
        ok()
    }),
    ("DocInformation", |wp, _| {
        crate::docinfo::open(wp);
        ok()
    }),
    ("DocInitialFont", initial_font),
    ("DocSummaryField", summary_field),
    ("DocSummaryDelete", |wp, _| {
        let e = wp.ed();
        e.doc.summary = Default::default();
        e.modified = true;
        ok()
    }),
    // (what the document's text gives: subject line, abstract, author and typist of the last summary)
    ("DocSummaryExtract", |wp, _| {
        let s = crate::summary62::extract(&wp.ed_ref().doc, &wp.settings.summary);
        let e = wp.ed();
        e.doc.summary = s;
        e.modified = true;
        ok()
    }),
    ("DocSummarySave", summary_save),
    ("DocSummaryPrint", summary_print),
    ("SubjectSearchText", |wp, a| {
        let t = a.s(0).trim().to_string();
        setting(wp, |s| s.summary.subject_text = t)
    }),
    ("DocSummaryDescriptiveTypeSetup", |wp, a| {
        let t = a.s(0).trim().to_string();
        setting(wp, |s| s.summary.default_type = t)
    }),
    ("CreateSummaryOnSaveExit", |wp, a| flag(wp, a, |s, on| s.summary.on_save = on)),
    ("PersonalInfoBegin", |wp, _| {
        let v = crate::persinfo::values(&wp.settings.personal);
        st(|s| s.personal = Some(v));
        ok()
    }),
    ("PersonalInfo", |_, a| personal_item(a)),
    ("PersonalInfoEnd", |wp, a| {
        let Some(v) = st(|s| s.personal.take()) else { return err("PersonalInfoBegin is missing") };
        if a.int_or(0, 1) == 0 {
            return ok();
        }
        let t = crate::persinfo::join(&v);
        setting(wp, |s| s.personal = t)
    }),
    ("PrinterCommand", |wp, a| {
        let t = a.s(1);
        if t.trim().is_empty() {
            return err("Invalid parameter");
        }
        // File! (0) names a file the printer gets, Command! (1) is the command itself
        let v = if a.int(0) == 0 { format!("File={t}") } else { t };
        crate::mac6c::code(wp, Code::Fmt(crate::fmt::Fmt::PtrCmnd(v)))
    }),
    ("DisplayPitch", |wp, a| {
        let (auto, width) = (a.int(0) == 0, a.wpu_or(1, 0));
        let e = wp.ed();
        e.doc.opts.pitch_auto = auto;
        if width > 0 {
            e.doc.opts.pitch = width as _;
        }
        e.modified = true;
        ok()
    }),
    ("EditCodeRight", |wp, _| {
        let i = wp.ed_ref().cursor;
        wp.edit_code_at(i);
        ok()
    }),
    ("AltEqual", |wp, _| key(wp, Func::MenuBar)),
    // ---- search and replace
    ("SearchString", |wp, a| {
        wp.last_search = text_els(&a.s(0), true);
        st(|s| s.exact = false);
        ok()
    }),
    ("ReplaceString", |wp, a| {
        wp.last_replace = text_els(&a.s(0), false);
        ok()
    }),
    ("SearchNext", |wp, a| search(wp, true, a)),
    ("SearchPrevious", |wp, a| search(wp, false, a)),
    ("SearchCaseSensitive", |_, a| {
        st(|s| s.case = a.on(0, true));
        ok()
    }),
    ("SearchFindWholeWordsOnly", |_, a| {
        st(|s| s.whole = a.on(0, true));
        ok()
    }),
    ("ReplaceForward", |wp, _| replace(wp, true)),
    ("ReplaceBackward", |wp, _| replace(wp, false)),
    ("ReplaceConfirm", |_, a| {
        st(|s| s.confirm = a.on(0, true));
        ok()
    }),
    ("ReplaceLimitNumberOfMatches", |_, a| {
        let n = if a.on(0, true) { Some(a.int_or(1, 1).max(1) as usize) } else { None };
        st(|s| s.limit = n);
        ok()
    }),
    ("SpecificSearchStringBegin", |wp, _| specific_begin(wp, 0)),
    ("SpecificReplaceStringBegin", |wp, _| specific_begin(wp, 1)),
    ("SpecificDeleteStringBegin", |wp, _| specific_begin(wp, 2)),
    ("SpecificStringEnd", |wp, _| specific_end(wp)),
    // ---- cut and paste
    ("Copy", |wp, _| take_block(wp, false)),
    ("Cut", |wp, _| take_block(wp, true)),
    ("Paste", |wp, _| paste(wp)),
    ("CtrlInsKey", |wp, _| take_block(wp, false)),
    ("CtrlDelKey", |wp, _| take_block(wp, true)),
    ("CopyAndPaste", |wp, _| {
        let on = wp.ed_ref().block_anchor.is_some();
        st(|s| s.moving = on);
        take_block(wp, false)
    }),
    ("CutAndPaste", |wp, _| {
        let on = wp.ed_ref().block_anchor.is_some();
        st(|s| s.moving = on);
        take_block(wp, true)
    }),
    ("MoveModeEnd", |wp, _| if st(|s| std::mem::take(&mut s.moving)) { put_back(wp, None) } else { ok() }),
    ("MoveModeCancel", |_, _| {
        st(|s| s.moving = false);
        ok()
    }),
    ("BlockRectangle", |wp, _| block_shape(wp, Shape::Rect)),
    ("BlockTabularColumn", |wp, _| block_shape(wp, Shape::Column)),
    ("PosSelectTop", |wp, _| crate::mac6c::ed(wp, |e| {
        if let Some((s, t)) = e.block_range() {
            e.block_anchor = Some(t);
            e.cursor = s;
        }
    })),
    ("PosSelectBottom", |wp, _| crate::mac6c::ed(wp, |e| {
        if let Some((s, t)) = e.block_range() {
            e.block_anchor = Some(s);
            e.cursor = t;
        }
    })),
    ("ClipboardSaveTo", |wp, _| clipboard_save(wp, false)),
    ("ClipboardAppendTo", |wp, _| clipboard_save(wp, true)),
    ("ClipboardRetrieve", |wp, _| {
        crate::clipboard::handle(wp, crate::clipboard::CLIP_PASTE);
        wp.after_edit();
        ok()
    }),
    // (one clipboard, the Shell's clipboard 0: another number stops the macro, since what
    // the macro saves there and retrieves would be the one clipboard)
    ("ClipboardSetNumber", |_, a| only(a, 0, 0, "ClipboardSetNumber")),
    // ---- ways of working this program has in one way only: accepted for that way, any other
    // stops the macro (what follows would not work as it expects)
    // (the cursor always moves as in 5.1; Off is the default of 6.2 and recorded macros set
    // it, so either value is accepted, as before 2.0.8)
    ("WP51CursorMovement", |_, _| ok()),
    // (Undo is always there, also for Generate and Sort: a macro goes on the same either way)
    ("UndoAllow", |_, _| ok()),
    ("GenerateUndo", |_, _| ok()),
    ("SortUndo", |_, _| ok()),
    // (a format code put right behind the same code replaces it)
    ("DuplicateCodesAllow", |_, a| only(a, 0, 0, "DuplicateCodesAllow(Yes!)")),
    // (Enter on a link always follows it)
    ("Hypertext", |_, a| only(a, 0, 1, "Hypertext(Inactive!)")),
    // (Setup, Work Like, Auto Code Placement)
    ("AutoCodePlacement", |wp, a| {
        let on = a.on(0, true);
        setting(wp, |s| crate::compat::set(s, "codes", on))
    }),
    // ---- printing
    ("PrintFullDoc", |wp, _| print(wp, |_, all| all)),
    ("PrintPage", |wp, _| {
        print(wp, |wp, all| {
            let n = crate::print::current_page(wp);
            all.into_iter().filter(|p| p.number == n).collect()
        })
    }),
    ("PrintMultiplePages", print_multiple),
    ("PrintBlock", |wp, _| print_block(wp)),
    ("PrintSelection", |wp, _| print_block(wp)),
    ("PrintDocOnDisk", |wp, a| {
        let p = doc_path(wp, &a.s(0))?;
        if !p.is_file() {
            return err(&format!("File not found — {}", p.display()));
        }
        if !headless() {
            crate::print::print_file(wp, &p);
        }
        ok()
    }),
    ("PrintCopies", copies),
    ("PrintCopiesSetup", copies),
    ("PrintCopiesBy", copies_by),
    ("PrintCopiesBySetup", copies_by),
    ("PrintGraphicsQuality", |wp, a| quality(wp, a, true)),
    ("PrintGraphicsQualitySetup", |wp, a| quality(wp, a, true)),
    ("PrintTextQuality", |wp, a| quality(wp, a, false)),
    ("PrintTextQualitySetup", |wp, a| quality(wp, a, false)),
    ("PrinterSelect", |wp, a| {
        let name = a.s(0).trim().to_string();
        // (a headless run does not ask the system for its printers)
        if !headless() && !crate::print::sysprint::list_printers().iter().any(|n| n.eq_ignore_ascii_case(&name)) {
            return err(&format!("Printer not found — {name}"));
        }
        setting(wp, |s| s.printer = name)
    }),
    ("PrintPreview", |wp, _| {
        let pg = crate::print::current_page(wp);
        let v = crate::print::ViewDoc::new(wp, pg);
        wp.push(Box::new(v));
        let d = wp.screens.len();
        st(|s| s.preview = d);
        ok()
    }),
    ("PrintPreviewZoom100", |wp, _| preview(wp, Input::Char('1'))),
    ("PrintPreviewZoom200", |wp, _| preview(wp, Input::Char('2'))),
    ("PrintPreviewFullPage", |wp, _| preview(wp, Input::Char('3'))),
    ("PrintPreviewZoomReset", |wp, _| preview(wp, Input::Char('3'))),
    ("PrintPreviewFacingPages", |wp, _| preview(wp, Input::Char('4'))),
    ("PrintPreviewNextPage", |wp, _| pv(wp, Func::PgDn)),
    ("PrintPreviewPageDown", |wp, _| pv(wp, Func::PgDn)),
    ("PrintPreviewPreviousPage", |wp, _| pv(wp, Func::PgUp)),
    ("PrintPreviewPageUp", |wp, _| pv(wp, Func::PgUp)),
    ("PrintPreviewDownArrow", |wp, _| pv(wp, Func::Down)),
    ("PrintPreviewUpArrow", |wp, _| pv(wp, Func::Up)),
    ("PrintPreviewLeftArrow", |wp, _| pv(wp, Func::Left)),
    ("PrintPreviewRightArrow", |wp, _| pv(wp, Func::Right)),
    ("PrintPreviewScreenDown", |wp, _| pv(wp, Func::ScreenDown)),
    ("PrintPreviewScreenUp", |wp, _| pv(wp, Func::ScreenUp)),
    ("PrintPreviewHome", |wp, _| pv(wp, Func::Home)),
    ("PrintPreviewExit", |wp, _| pv(wp, Func::Exit)),
    ("PrintPreviewEnd", |wp, _| pv(wp, Func::Exit)),
    ("PrintPreviewCancel", |wp, _| pv(wp, Func::Cancel)),
    ("PrintPreviewGoToPage", |wp, _| pv(wp, Func::GoTo)),
    ("PrintPreviewZoomIn", |wp, _| pvx(wp, &[Input::Char('+')])),
    ("PrintPreviewZoomOut", |wp, _| pvx(wp, &[Input::Char('-')])),
    ("PrintPreviewReferencePage", |wp, _| pvx(wp, &[Input::Char('l')])),
    ("PrintPreviewZoomArea", |wp, _| pvx(wp, &[Input::Char('a')])),
    ("PrintPreviewThumbnails1", |wp, _| thumbs(wp, '1')),
    ("PrintPreviewThumbnails2", |wp, _| thumbs(wp, '2')),
    ("PrintPreviewThumbnails4", |wp, _| thumbs(wp, '4')),
    ("PrintPreviewThumbnails8", |wp, _| thumbs(wp, '8')),
    ("PrintPreviewThumbnails32", |wp, _| thumbs(wp, '3')),
    ("PrintPreviewThumbnailsOther", |wp, _| thumbs(wp, 'o')),
    ("PrintPreviewButtonBar", |wp, _| {
        if st(|s| s.preview) == 0 || wp.screens.len() != st(|s| s.preview) {
            return err("Print Preview is not on the screen");
        }
        let on = !wp.settings.preview_bar;
        setting(wp, |s| s.preview_bar = on)
    }),
    ("PrintGraphicsJob", |wp, a| flag(wp, a, |s, on| s.print_graphically = on)),
    ("PrinterControlCancel", |wp, a| printer_control(wp, crate::printx::Ctl::Cancel, a.int_or(0, 0) == 1)),
    ("PrinterControlCancelImmediate", |wp, _| printer_control(wp, crate::printx::Ctl::Cancel, false)),
    ("PrinterControlStop", |wp, _| printer_control(wp, crate::printx::Ctl::Stop, false)),
    ("PrinterControlGo", |wp, _| printer_control(wp, crate::printx::Ctl::Go, true)),
    // ---- tools
    ("SpellerDoc", |wp, _| speller(wp, crate::spell::Kind::Doc)),
    ("SpellerPage", |wp, _| speller(wp, crate::spell::Kind::Page)),
    ("SpellerWord", |wp, _| speller(wp, crate::spell::Kind::Word)),
    ("Thesaurus", |wp, _| {
        crate::spell::thesaurus(wp);
        ok()
    }),
    ("Grammatik", |wp, _| {
        crate::grammar::start(wp);
        ok()
    }),
    ("QuickCorrect", |wp, a| flag(wp, a, |s, on| s.ext.autocorrect = on)),
    ("QuickCorrectAddItem", |_, a| {
        if a.s(0).trim().is_empty() {
            return err("Invalid parameter");
        }
        if crate::mac6c::settings_files() {
            io(crate::aids::add_user_entry(&a.s(0), &a.s(1)))?;
        }
        ok()
    }),
    ("QuickCorrectDeleteItem", |_, a| quickcorrect_delete(a)),
    // (the QuickFinder indexes are one list here: Personal and Shared name the same)
    ("QuickFinderDefine", |_, a| {
        let name = a.s(1).trim().to_string();
        if name.is_empty() {
            return err("Invalid parameter");
        }
        if qf_def(&name).is_err() {
            qf_store(crate::quickfinder::Def { name, subdirs: true, ..Default::default() });
        }
        ok()
    }),
    ("QuickFinderDelete", |_, a| {
        let d = qf_def(&a.s(1))?;
        if crate::mac6c::settings_files() {
            crate::quickfinder::delete_def(&d.name);
        }
        ok()
    }),
    ("QuickFinderRename", |_, a| {
        let mut d = qf_def(&a.s(1))?;
        d.name = a.s(2).trim().to_string();
        if d.name.is_empty() {
            return err("Invalid parameter");
        }
        qf_store(d);
        ok()
    }),
    ("QuickFinderDirectoryPattern", |_, a| {
        let mut d = qf_def(&a.s(1))?;
        let pat = a.s(2).trim().to_string();
        if !pat.is_empty() && !d.paths.iter().any(|p| p.eq_ignore_ascii_case(&pat)) {
            d.paths.push(pat);
        }
        qf_store(d);
        ok()
    }),
    ("QuickFinderDirPatternDelete", |_, a| {
        let mut d = qf_def(&a.s(1))?;
        let pat = a.s(2).trim().to_string();
        d.paths.retain(|p| !p.eq_ignore_ascii_case(&pat));
        qf_store(d);
        ok()
    }),
    ("QuickFinderSelect", |_, a| {
        let d = qf_def(&a.s(0))?;
        let defs = crate::quickfinder::load_defs().0;
        if crate::mac6c::settings_files() {
            io(crate::quickfinder::save_defs(&defs, &d.name))?;
        }
        ok()
    }),
    // (the index chosen last; the program shows its progress line until it is done)
    ("QuickFinderGenerate", |wp, _| {
        let last = crate::quickfinder::load_defs().1;
        qf_generate(wp, &last, true)
    }),
    // Index Options of a definition: numbers, documents only, manual update, what is taken, the level, files left out
    ("QuickFinderOptions", |_, a| {
        use crate::quickfinder::{Content, Level};
        let mut d = qf_def(&a.s(1))?;
        let yes = |i: usize, d: bool| match a.int_or(i, i64::from(d)) {
            0 => Ok(false),
            1 => Ok(true),
            _ => err("Invalid parameter"),
        };
        d.numbers = yes(2, d.numbers)?;
        d.docs_only = yes(3, d.docs_only)?;
        d.manual = yes(4, d.manual)?;
        if a.has(5) {
            d.content = match a.int(5) {
                1 => Content::Entire,
                2 => Content::EntireSummary,
                3 => Content::Text,
                4 => Content::Summary,
                5 => Content::Filename,
                _ => return err("Invalid parameter"),
            };
        }
        if a.has(6) {
            // (Field and Record are levels of merge data files: not here)
            d.level = match a.int(6) {
                1 => Level::Line,
                2 => Level::Sentence,
                3 => Level::Paragraph,
                4 => Level::Page,
                5 => Level::HardPage,
                8 => Level::Document,
                _ => return err("Invalid parameter"),
            };
        }
        if a.has(7) {
            d.exclude = a.s(7).trim().to_string();
        }
        qf_store(d);
        ok()
    }),
    // Search Setup of the QuickFinder box, and where it searches
    ("QuickFinderWPDocsOnly", |_, a| {
        let y = a.on(0, true);
        crate::qfsearch::change_spec(|s| s.docs_only = y);
        ok()
    }),
    ("QuickFinderDocSummary", |_, a| {
        let y = a.on(0, true);
        crate::qfsearch::change_spec(|s| s.summary = y);
        ok()
    }),
    ("QuickFinderDefaultDocSummary", |_, a| {
        let y = a.on(0, true);
        crate::qfsearch::change_spec(|s| s.default_summary = y);
        ok()
    }),
    ("QuickFinderResultsLevels", |_, a| match a.int(0) {
        n @ 1..=9 => {
            crate::qfsearch::change_spec(|s| s.levels = n as u8);
            crate::qfsearch::keep_levels();
            ok()
        }
        _ => err("Invalid parameter"),
    }),
    ("QuickFinderSearchIn", |_, a| {
        use crate::qfsearch::In;
        let scope = match a.int(0) {
            0 => In::Dir,
            1 => In::Tree,
            2 => In::Drive,
            3 => In::Index,
            _ => return err("Invalid parameter"),
        };
        crate::qfsearch::change_spec(|s| s.scope = scope);
        ok()
    }),
    ("QuickFinderMark", |wp, a| match a.int_or(2, 0) {
        0 => qf_def(&a.s(1)).map(|_| Val::Nil),
        m => qf_generate(wp, &a.s(1), m == 1),
    }),
    // every index of the Personal (1) or Shared (2) list: generated (1), updated (2), or only
    // those not kept for updating by hand updated (3); 0 marks them and does nothing
    ("QuickFinderMarkAll", |wp, a| {
        let shared = match a.int(0) {
            1 => false,
            2 => true,
            _ => return err("Invalid parameter"),
        };
        let m = a.int_or(1, 0);
        if !(0..=3).contains(&m) {
            return err("Invalid parameter");
        }
        if m == 0 {
            return ok();
        }
        let cwd = wp.cwd.clone();
        let jobs = crate::quickfinder::load_defs_of(shared).0.into_iter().filter(|d| m != 3 || !d.manual).map(|d| (d, m == 1)).collect();
        // (one after the other, then the list of indexes with what was done, as for one index)
        wp.push(crate::quickfinder::start_jobs(jobs, Box::new(move |msg| crate::quickfinder::indexes_with(None, cwd, &msg))));
        ok()
    }),
    // Location of Files, QuickFinder Files: Personal Path, Shared Path
    ("LocationOfQuickFinderFiles", |_, a| qf_location(a, false)),
    ("LocationOfSharedQFinderFiles", |_, a| qf_location(a, true)),
    // QuickFormat: the format at the cursor (or at the start of the block) is taken; …StyleOn gives it
    // to the block or to the paragraph of the cursor; …End switches it off
    ("QuickFormat", |wp, _| {
        let at = wp.ed_ref().block_range().map(|r| r.0).unwrap_or(wp.ed_ref().cursor);
        crate::extras::quick_set(Some(crate::extras::quick_capture(wp.ed_ref(), at, true)));
        ok()
    }),
    ("QuickFormatStyleOn", |wp, _| {
        let Some(q) = crate::extras::quick_armed() else { return err("QuickFormat is off") };
        let e = wp.ed_ref();
        let (s, t) = e.block_range().unwrap_or_else(|| crate::extras::para_bounds(&e.doc.els, e.cursor));
        let block = e.block_range();
        crate::extras::quick_apply(wp.ed(), s, t, &q);
        wp.ed().block_anchor = None;
        wp.keep_block(block);
        wp.ed().settle_kept();
        wp.after_edit();
        ok()
    }),
    ("QuickFormatEnd", |_, _| {
        crate::extras::quick_set(None);
        ok()
    }),
    ("KeyboardSelect", kbd_select),
    ("KeyboardOriginal", |wp, _| setting(wp, |s| s.keyboard = None)),
    ("KeyboardCreate", |wp, a| {
        let p = kbd_file(wp, &a.s(0))?;
        if p.exists() {
            return err("The keyboard exists already");
        }
        io(std::fs::write(p, crate::wpk::encode(&[])))?;
        ok()
    }),
    ("KeyboardCopy", |wp, a| {
        io(std::fs::copy(kbd_file(wp, &a.s(0))?, kbd_file(wp, &a.s(1))?))?;
        ok()
    }),
    ("KeyboardRename", |wp, a| {
        let (from, to) = (kbd_file(wp, &a.s(0))?, kbd_file(wp, &a.s(1))?);
        io(std::fs::rename(&from, &to))?;
        if wp.settings.keyboard.as_ref() == Some(&from) {
            return setting(wp, |s| s.keyboard = Some(to));
        }
        ok()
    }),
    ("KeyboardDelete", |wp, a| {
        let p = kbd_file(wp, &a.s(0))?;
        io(std::fs::remove_file(&p))?;
        if wp.settings.keyboard.as_ref() == Some(&p) {
            return setting(wp, |s| s.keyboard = None);
        }
        ok()
    }),
    // (a new, unnamed document from the template: its merge codes ask for what is to be filled in)
    ("TemplateSelect", |wp, a| {
        let p = template_file(wp, &a.s(0), &a.s(1))?;
        crate::templates::open(wp, &p);
        wp.after_edit();
        ok()
    }),
    ("TemplateSelectionDialog", |wp, _| {
        crate::templates::menu(wp);
        ok()
    }),
    ("TemplateEdit", |wp, a| {
        let p = template_file(wp, &a.s(0), "")?;
        open_file(wp, &p.display().to_string(), false)
    }),
    ("TemplateDelete", |wp, a| {
        io(std::fs::remove_file(template_file(wp, &a.s(0), "")?))?;
        ok()
    }),
    ("StartProgram", start_program),
    ("DOSCommand", |wp, a| {
        if !headless() {
            let _ = crate::shell::run_command(wp, &a.s(0));
        }
        ok()
    }),
    ("GoToShell", |wp, _| {
        if !headless() {
            crate::shell::go_to_shell(wp);
        }
        ok()
    }),
    ("GoToDos", |wp, _| {
        if !headless() {
            crate::shell::go_to_shell(wp);
        }
        ok()
    }),
    // ---- setup: what Setup has a choice for
    ("Backup", |wp, a| flag(wp, a, |s, on| s.backup_minutes = if !on { 0 } else if s.backup_minutes > 0 { s.backup_minutes } else { 10 })),
    ("BackupMinutes", |wp, a| {
        let m = a.int(0).clamp(1, 999) as u32;
        setting(wp, |s| s.backup_minutes = m)
    }),
    ("BackupOriginalDoc", |wp, a| flag(wp, a, |s, on| s.original_backup = on)),
    ("LeaveBlockOn", |wp, a| flag(wp, a, |s, on| s.block_stays = on)),
    ("BeepOnError", |wp, a| flag(wp, a, |s, on| s.beep[0] = on)),
    ("BeepOnHyphenation", |wp, a| flag(wp, a, |s, on| s.beep[1] = on)),
    ("BeepOnSearchFailure", |wp, a| flag(wp, a, |s, on| s.beep[2] = on)),
    // (its name says Replace, its job is "Typing Replaces Blocked Text")
    ("ReplaceBlock", |wp, a| flag(wp, a, |s, on| s.typing_replaces_block = on)),
    // (the 5.1 keyboard has F1 as Cancel and F3 as Help: the alternate keys off)
    ("WP51Keyboard", |wp, a| flag(wp, a, |s, on| s.alternate_keys = !on)),
    ("RepeatSet", |wp, a| {
        let n = a.int_or(0, 8).clamp(1, 100_000) as u32;
        setting(wp, |s| s.repeat_value = n)
    }),
    ("ButtonBar", |wp, a| flag(wp, a, |s, on| s.button_bar = on)),
    ("ButtonBarSetupText", |wp, a| flag(wp, a, |s, on| s.button_bar = on)),
    ("ButtonBarSetupGraphics", |wp, a| flag(wp, a, |s, on| s.button_bar = on)),
    ("RibbonSetup", |wp, a| flag(wp, a, |s, on| s.ribbon = on)),
    ("RibbonSetupText", |wp, a| flag(wp, a, |s, on| s.ribbon = on)),
    ("RibbonSetupGraphics", |wp, a| flag(wp, a, |s, on| s.ribbon = on)),
    ("RulerSetup", |wp, a| flag(wp, a, |s, on| s.ruler = on)),
    ("VerticalBarSetup", |wp, a| flag(wp, a, |s, on| s.scroll_bar = on)),
    ("VerticalBarSetupText", |wp, a| flag(wp, a, |s, on| s.scroll_bar = on)),
    ("VerticalBarSetupGraphics", |wp, a| flag(wp, a, |s, on| s.scroll_bar = on)),
    ("MenuBarRemainsVisible", |wp, a| flag(wp, a, |s, on| s.menu_bar_visible = on)),
    ("AltKeySelectsMenuBar", |wp, a| flag(wp, a, |s, on| s.alt_menu = on)),
    ("HorizontalBarSetup", |wp, a| flag(wp, a, |s, on| s.hscroll_bar = on)),
    ("HorizontalBarSetupText", |wp, a| flag(wp, a, |s, on| s.hscroll_bar = on)),
    ("HorizontalBarSetupGraphics", |wp, a| flag(wp, a, |s, on| s.hscroll_bar = on)),
    // (Page Mode's zoom 0 is the page width; margin width and full page are not zooms of this program)
    ("DisplayZoom", |wp, a| if a.int(0) == 1 { setting(wp, |s| s.page_zoom = 0) } else { err("Only the page width zoom is available") }),
    ("DisplayZoomSetup", |wp, a| if a.int(0) == 1 { setting(wp, |s| s.page_zoom = 0) } else { err("Only the page width zoom is available") }),
    // ---- the File Manager's Setup
    ("FileManagerSortBySetup", |_, a| {
        let k = a.int(0);
        if !(1..=7).contains(&k) {
            return err("Invalid parameter");
        }
        file_manager(|o| o.sort = (k - 1) as u8)
    }),
    ("FileManagerSortDescending", |_, a| file_manager(|o| o.descending = a.on(0, true))),
    ("DisplayListMode", |_, a| file_manager(|o| o.names = a.int(0) == 2)),
    ("WPDocsOnly", |_, a| file_manager(|o| o.wp_only = a.on(0, true))),
    ("CompressedPrintForList", |_, a| file_manager(|o| o.compressed = a.on(0, true))),
    ("FileManagerSaveSetup", |wp, _| {
        let t = crate::filelist::more::opts().text();
        setting(wp, |s| s.file_manager = t)
    }),
    ("DisplayMode", display_mode),
    ("DisplayOnStatusLine", |wp, a| match a.int(0) {
        0 => setting(wp, |s| s.filename_on_status = false),
        1 => setting(wp, |s| s.filename_on_status = true),
        _ => err("The status line shows the file name or nothing"),
    }),
    ("DisplayUnits", |wp, a| units(wp, a, false)),
    ("StatusLineUnits", |wp, a| units(wp, a, true)),
    ("RevealCodesWindowSize", reveal_size),
    ("RevealCodesWindowSizeSetup", reveal_size),
    ("FileSaveDefaultFormat", default_format),
    ("LocationOfBackupFiles", |wp, a| location(wp, a, |s, p| s.backup_dir = p)),
    ("LocationOfDocFiles", |wp, a| location(wp, a, |s, p| s.default_dir = p)),
    ("LocationOfMacroKeyboardFiles", |wp, a| location(wp, a, |s, p| s.macro_dirs = p.into_iter().collect())),
    ("LocationOfStyleFiles", |wp, a| location(wp, a, |s, p| s.style_dir = p)),
    ("LocationOfTemplateFiles", |wp, a| location(wp, a, |s, p| s.template_dir = p)),
    // (a change of Setup is saved when it is made)
    ("SetupSave", |wp, _| {
        if !headless() {
            io(wp.settings.save())?;
        }
        ok()
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mac6_tests::{keys, press, run, start, text, wp};
    use crate::mac6_vm::{is_running, last_error};

    /// A folder of its own for a test's files; the settings folder of the tests.
    fn dir(name: &str) -> PathBuf {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let d = std::env::temp_dir().join(format!("bsw51-m6f-{name}-{}-{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        // (the macro commands of the test work in this folder only)
        crate::mac6c::sandbox::set(&d);
        d
    }

    /// A path inside a macro's string.
    fn q(p: &std::path::Path) -> String {
        p.display().to_string().replace('"', "\"\"")
    }

    fn played(src: &str) -> Wp {
        let mut w = wp();
        start(&mut w, src);
        assert!(!is_running(&w), "the macro still runs: {:?}", w.message);
        assert_eq!(last_error(&w), None);
        w
    }

    #[test]
    fn mac6c_files_documents() {
        let d = dir("docs");
        let (a, b) = (q(&d.join("a.bsw")), q(&d.join("b.rtf")));
        // a saved document is not modified (the 0 typed makes it so again)
        let w = played(&format!("Type(\"one\") FileSave(\"{a}\") Type(?DocModified)"));
        assert_eq!((text(&w).as_str(), w.ed_ref().modified), ("one0", true));
        // save, clear, open into the empty document, open another one, switch, close
        let w = played(&format!(
            "Type(\"one\") FileSave(\"{a}\") ClearDoc Type(\"x\") ClearDoc FileOpen(\"{a}\") PosDocBottom Type(\"+\"+?Name)\n\
             FileSave(\"{b}\") FileNew Type(\"two\"+?DocNumber) FileOpen(\"{a}\") Type(?DocNumber) SwitchDoc(2) Type(\"!\") SwitchDoc(3) Close"
        ));
        assert_eq!(text(&w), "two2!");
        assert_eq!(w.cur, 1);
        assert!(!w.doc_in_use(2));
        assert_eq!(text_of(&w, 0), "one+a.bsw");
        assert!(std::fs::read_to_string(d.join("b.rtf")).unwrap().starts_with("{\\rtf"));
        // a format of the language's list: WordPerfect 5.1 and 6, whatever the name says
        let (c5, c6) = (d.join("c5.doc"), d.join("c6.doc"));
        played(&format!("Type(\"abc\") FileSave(\"{}\"; WordPerfect_50!) FileSave(\"{}\"; WordPerfect_60!) Type(?Name)", q(&c5), q(&c6)));
        let (h5, h6) = (std::fs::read(&c5).unwrap(), std::fs::read(&c6).unwrap());
        assert!(h5.starts_with(&[0xFF, b'W', b'P', b'C']) && h5[10] == 0);
        assert!(h6.starts_with(&[0xFF, b'W', b'P', b'C']) && h6[10] == 2);
        let mut w = wp();
        start(&mut w, &format!("FileSave(\"{}\"; AmiPro_30!)", q(&d.join("x.sam"))));
        assert!(last_error(&w).is_some_and(|e| e.contains("not written")));
        // retrieve into the text, open as copy, close all
        let w = played(&format!("Type(\"<>\") PosCharPrevious FileRetrieve(\"{a}\") FileOpenAsCopy(\"{a}\") Type(?Name+?DocNumber)"));
        assert_eq!(text(&w), "2one");
        assert_eq!(text_of(&w, 0), "<one>");
        let w = played(&format!("Type(\"a\") FileOpen(\"{a}\") WindowTile WindowPrevious Type(?DocNumber) WindowNext WindowCascade CloseAllDocuments"));
        assert!((0..9).all(|k| !w.doc_in_use(k)) && w.cur == 0 && w.tile_mode == 2);
        let mut w = wp();
        start(&mut w, &format!("FileOpen(\"{}\")", q(&d.join("nothere.bsw"))));
        assert!(last_error(&w).is_some_and(|e| e.contains("File not found")));
        // the program is not left in a test
        assert!(!played("Type(\"x\") ExitWordPerfect").quit);
        let _ = std::fs::remove_dir_all(&d);
    }

    fn text_of(w: &Wp, k: usize) -> String {
        w.docs[k].doc.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::HRt) => "\n".into(),
            El::Code(c) => crate::reveal::code_text(c),
        }).collect()
    }

    #[test]
    fn mac6c_files_files_and_directories() {
        let d = dir("files");
        let p = |n: &str| q(&d.join(n));
        let w = played(&format!(
            "DirectoryCreate(\"{}\") DirectoryDefault(\"{}\") Type(\"abc def\") PosLineBeg BlockOn(CharMode!) PosWordNext BlockSave(\"blk.bsw\") Type(?BlockActive) BlockOff\n\
             AppendToFile(\"all.bsw\") PosDocBottom BlockOn(CharMode!) PosWordPrevious DeleteAppend(\"all.bsw\")\n\
             FileCopy(\"blk.bsw\"; \"{}\") FileMoveRename(\"blk.bsw\"; \"moved.bsw\") FileDelete(\"{}\")",
            p("sub"),
            p("sub"),
            p("copy.bsw"),
            p("copy.bsw")
        ));
        // (Block stays on after BlockSave, as the real 6.2: test-out/mac6 case F19 "abc 1def")
        assert_eq!(text(&w), "abc ");
        let sub = d.join("sub");
        assert_eq!(w.cwd, sub);
        assert!(sub.join("moved.bsw").is_file() && !sub.join("blk.bsw").exists() && !d.join("copy.bsw").exists());
        assert_eq!(crate::fileio::load(&sub.join("moved.bsw")).unwrap().els.len(), 4);
        let all = crate::fileio::load(&sub.join("all.bsw")).unwrap();
        assert_eq!(crate::mac6c::plain(&all.els), "abc 1def1def");
        // removing a directory that is not empty fails, an empty one goes
        let mut w = wp();
        start(&mut w, &format!("DirectoryRemove(\"{}\")", p("sub")));
        assert!(last_error(&w).is_some());
        played(&format!("DirectoryCreate(\"{}\") DirectoryRemove(\"{}\")", p("e"), p("e")));
        assert!(!d.join("e").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mac6c_files_document_settings() {
        let w = played("PasswordAddChange(\"geheim\") DocSummaryField(Author!; \"A. B.\") DocSummaryField(DescriptiveName!; \"Letter\") DocInitialFont(\"Arial\"; 14) DisplayPitch(Manual!; 0.2\")");
        let d = &w.ed_ref().doc;
        assert_eq!(d.password.as_deref(), Some("geheim"));
        assert_eq!((d.summary.author.as_str(), d.summary.descriptive_name.as_str()), ("A. B.", "Letter"));
        assert_eq!((d.init.font.name.as_str(), d.init.font.size_cpt), ("Arial", 1400));
        assert!(!d.opts.pitch_auto && d.opts.pitch == 240);
        let w = played("PasswordAddChange(\"x\") PasswordRemove DocSummaryField(Subject!; \"s\") DocSummaryDelete");
        assert!(w.ed_ref().doc.password.is_none() && w.ed_ref().doc.summary.subject.is_empty());
        // Document Information is a screen of the program: the macro goes on when it is closed
        let mut w = wp();
        start(&mut w, "Type(\"one two\") DocInformation Type(\"!\")");
        assert!(is_running(&w) && w.has_screens());
        press(&mut w, Input::Func(Func::Exit));
        assert_eq!(text(&w), "one two!");
    }

    #[test]
    fn mac6c_files_search() {
        // as the real 6.2 (test-out/mac6/c_f.txt)
        for (src, want) in REAL_SEARCH {
            assert_eq!(run(src), *want, "{src}");
        }
        // nothing found: the cursor stays, the macro's ONNOTFOUND takes over
        assert_eq!(run("ONNOTFOUND(N) Type(\"abc def\") PosWordPrevious SearchString(\"zzz\") SearchNext Type(\"found\")\nLABEL(N) Type(\"N\")"), "abc Ndef");
        // the search goes on through a block
        assert_eq!(run("Type(\"one two three\") PosDocTop BlockOn(CharMode!) SearchString(\"two\") SearchNext ConvertCaseUppercase"), "ONE TWO three");
    }

    /// What the real 6.2 made of these (the text its document held).
    const REAL_SEARCH: &[(&str, &str)] = &[
        ("Type(\"one two one two\") PosDocTop SearchString(\"two\") SearchNext Type(\"X\") SearchNext Type(\"Y\")", "one twoX one twoY"),
        ("Type(\"one two one two\") SearchString(\"one\") SearchPrevious Type(\"X\") SearchPrevious Type(\"Y\")", "one two oneYX two"),
        // backward: a match that ends at the cursor is passed over
        ("Type(\"one one one\") SearchString(\"one\") SearchPrevious Type(\"X\")", "one oneX one"),
        ("Type(\"one one one\") SearchString(\"one\") SearchPrevious SearchPrevious Type(\"X\")", "oneX one one"),
        ("Type(\"Abc abc ABC\") PosDocTop SearchString(\"abc\") SearchCaseSensitive(Yes!) SearchNext Type(\"1\") PosDocTop SearchCaseSensitive(No!) SearchString(\"ABC\") SearchNext Type(\"2\")", "Abc2 abc1 ABC"),
        ("Type(\"cat concat cat\") PosDocTop SearchString(\"cat\") SearchFindWholeWordsOnly(Yes!) SearchNext SearchNext Type(\"X\") SearchFindWholeWordsOnly(No!)", "cat concat catX"),
        ("ONNOTFOUND(nfa) Type(\"abc def\") PosWordPrevious SearchString(\"zzz\") SearchNext Type(\"found\")\nLABEL(nfa) Type(\"N\")", "abc Ndef"),
        // a line break in the macro's text is no hard return
        ("ONNOTFOUND(nfc) Type(\"a\") HardReturn Type(\"b\") PosDocTop SearchString(\"a\"+NTOC(10)+\"b\") SearchNext Type(\"!\")\nLABEL(nfc) Type(\"N\")", "Na\nb"),
        ("ONNOTFOUND(nfe) Type(\"a\") HardReturn Type(\"b\") PosDocTop SearchString(\"a\nb\") SearchNext Type(\"!\")\nLABEL(nfe) Type(\"N\")", "Na\nb"),
    ];

    #[test]
    fn mac6c_files_replace() {
        for (src, want) in REAL_REPLACE {
            assert_eq!(run(src), *want, "{src}");
        }
        // in the block only
        assert_eq!(run("Type(\"a a a a\") PosDocTop PosWordNext BlockOn(CharMode!) PosWordNext PosWordNext SearchString(\"a\") ReplaceString(\"b\") ReplaceConfirm(No!) ReplaceForward"), "a b b a");
        // with confirmation: the program's question for every match
        let mut w = wp();
        start(&mut w, "Type(\"x x x\") PosDocTop SearchString(\"x\") ReplaceString(\"yy\") ReplaceConfirm(Yes!) ReplaceForward Type(\"!\") ReplaceConfirm(No!)");
        assert!(is_running(&w));
        keys(&mut w, "yny");
        assert_eq!(text(&w), "yy x yy!");
    }

    /// As the real 6.2 (test-out/mac6/c_f.txt).
    const REAL_REPLACE: &[(&str, &str)] = &[
        ("Type(\"a b a b a\") PosDocTop SearchString(\"a\") ReplaceString(\"xx\") ReplaceConfirm(No!) ReplaceForward Type(\"!\")", "xx b xx b !xx"),
        ("Type(\"a b a b a\") PosWordPrevious PosWordPrevious SearchString(\"a\") ReplaceString(\"Q\") ReplaceConfirm(No!) ReplaceBackward Type(\"!\")", "Q! b Q b a"),
        ("Type(\"a a a a\") PosDocTop SearchString(\"a\") ReplaceString(\"b\") ReplaceConfirm(No!) ReplaceLimitNumberOfMatches(Yes!;2) ReplaceForward Type(\"!\") ReplaceLimitNumberOfMatches(No!)", "b !b a a"),
        ("Type(\"a\") Tab Type(\"b\") Tab Type(\"c\") PosDocTop SearchString(\"b\") ReplaceString(\"\") ReplaceConfirm(No!) ReplaceForward Type(\"!\")", "a[Tab]![Tab]c"),
        ("ONNOTFOUND(nfb) Type(\"x y x\") SearchString(\"q\") ReplaceString(\"z\") ReplaceForward Type(\"after\")\nLABEL(nfb) Type(\"N\")", "x y xN"),
        ("Type(\"a\") HardReturn MarginLeft(2\") Type(\"b\") PosDocTop SpecificDeleteStringBegin MarginLeft(2\") SpecificStringEnd ReplaceForward Type(\"X\")", "a\nXb"),
    ];

    #[test]
    fn mac6c_files_specific_codes() {
        // the code itself is looked for, with its values
        assert_eq!(run("MarginLeft(2\") Type(\"a\") HardReturn MarginLeft(3\") Type(\"b\") PosDocTop SpecificSearchStringBegin MarginLeft(3\") SpecificStringEnd SearchNext Type(\"X\")"), "[L/R Mar:2\",1\"]a\n[L/R Mar:3\",1\"]Xb");
        assert_eq!(run("Type(\"a\") HardReturn MarginLeft(2\") Type(\"b\") PosDocTop SpecificDeleteStringBegin MarginLeft(2\") SpecificStringEnd ReplaceForward Type(\"X\")"), "a\nXb");
        // (the cursor in front of the code put in; the strings are made in a document of their own)
        assert_eq!(
            run("Type(\"a\") HardReturn MarginLeft(2\") Type(\"b\") PosDocTop SpecificSearchStringBegin MarginLeft(2\") SpecificStringEnd SpecificReplaceStringBegin MarginLeft(3\") SpecificStringEnd ReplaceForward Type(?DocNumber)"),
            "a\n1[L/R Mar:3\",1\"]b"
        );
        // a code in front of the cursor at the top is not found (the real 6.2 says Not found too: case F21)
        assert_eq!(run("ONNOTFOUND(n) MarginLeft(2\") Type(\"a\") PosDocTop SpecificDeleteStringBegin MarginLeft(2\") SpecificStringEnd ReplaceForward\nLABEL(n) Type(\"N\")"), "[L/R Mar:2\",1\"]Na");
        let w = played("Type(\"t\") SpecificSearchStringBegin HardReturn SpecificStringEnd");
        assert!(w.cur == 0 && !w.doc_in_use(1) && w.last_search == vec![El::Code(Code::HRt)]);
    }

    #[test]
    fn mac6c_files_cut_and_paste() {
        for (src, want) in REAL_PASTE {
            assert_eq!(run(src), *want, "{src}");
        }
        // (the cursor goes to the top and the bottom of the block; what is cut comes back in front of the cursor)
        assert_eq!(run("Type(\"abc def\") PosLineBeg BlockOn(CharMode!) PosWordNext PosSelectTop ASSIGN(t; ?LeftChar+?RightChar) PosSelectBottom ASSIGN(b; ?LeftChar) CtrlDelKey PosLineEnd Paste Type(t+b) Type(?BlockActive)"), "defa 0abc ");
        // a tabular column goes with its tab, and comes back in front of the column of the cursor
        let src = "Type(\"a\") Tab Type(\"b\") Tab Type(\"c\") HardReturn Type(\"d\") Tab Type(\"e\") Tab Type(\"f\") PosDocTop PosWordNext BlockOn(CharMode!) PosLineDown BlockTabularColumn Cut PosDocTop Paste";
        assert_eq!(run(src), "b[Tab]a[Tab]c\ne[Tab]d[Tab]f");
        // the clipboard (the tests have one of their own)
        assert_eq!(run("Type(\"abc\") ClipboardSaveTo Type(\"-\") ClipboardRetrieve BlockOn(CharMode!) PosCharPrevious ClipboardAppendTo PosDocBottom Type(\"=\") ClipboardRetrieve ClipboardSetNumber(0)"), "abc-abc=abcc");
        // what another program copied since is newer than what was cut or copied here, and the other way round
        crate::clipboard::from_another_program("new");
        assert_eq!(run("Type(\"a\") Paste Type(\"|\")"), "a|new");
        assert_eq!(run("Type(\"abc def\") PosLineBeg BlockOn(CharMode!) PosWordNext Copy PosDocBottom Paste Type(\"|\")"), "abc def|abc ");
        // (a tabular column is newer than the clipboard until something is copied there; MoveModeEnd is always the own text)
        crate::clipboard::from_another_program("old");
        assert_eq!(run(src), "b[Tab]a[Tab]c\ne[Tab]d[Tab]f");
    }

    /// As the real 6.2 (test-out/mac6/c_f.txt): the cursor stays in front of what is pasted.
    const REAL_PASTE: &[(&str, &str)] = &[
        ("Type(\"abc def\") PosLineBeg BlockOn(CharMode!) PosWordNext Copy Type(?BlockActive) PosDocBottom Paste Type(\"|\") Paste", "abc 0def|abc abc "),
        ("Type(\"abc def\") PosLineBeg BlockOn(CharMode!) PosWordNext Cut Type(?BlockActive) PosDocBottom Paste Type(\"|\")", "0def|abc "),
        ("Type(\"abc def\") PosLineBeg BlockOn(CharMode!) PosWordNext CopyAndPaste PosDocBottom MoveModeEnd Type(\"|\")", "abc def|abc "),
        ("Type(\"abc def\") PosLineBeg BlockOn(CharMode!) PosWordNext CutAndPaste PosDocBottom MoveModeEnd Type(\"|\")", "def|abc "),
    ];

    #[test]
    fn mac6c_files_printing() {
        let before = crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed);
        let d = dir("print");
        let w = played("Type(\"abc\") PrintCopies(3) PrintCopiesBy(Printer!) PrintGraphicsQuality(Draft!) PrintTextQuality(Medium!) PrintFullDoc PrintPage PrintMultiplePages(\"1-2\"; ; ; ; PrintOdd!) BlockOn(CharMode!) PosLineBeg PrintBlock PrinterSelect(\"Laser\") PrinterInitialize");
        assert_eq!((w.print_copies, w.settings.copies_by_printer, w.settings.graphics_quality, w.settings.text_quality), (3, true, 1, 2));
        assert_eq!(w.settings.printer, "Laser");
        assert!(w.ed_ref().block_anchor.is_none());
        // nothing went to a printer
        assert_eq!(crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed), before);
        // Print Preview is the View Document screen: the macro waits until it is left
        let mut w = wp();
        start(&mut w, "Type(\"abc\") PrintPreview Type(\"!\")");
        assert!(is_running(&w) && w.has_screens());
        press(&mut w, Input::Char('1'));
        press(&mut w, Input::Func(Func::Exit));
        assert_eq!(text(&w), "abc!");
        let mut w = wp();
        start(&mut w, "PrintPreviewZoom200");
        assert!(last_error(&w).is_some_and(|e| e.contains("Print Preview")));
        // the commands of the screen while the macro feeds it (DLGINPUT): the 6.x keys of Print Preview
        let bar = wp().settings.preview_bar;
        let w = played("Type(\"abc\") DLGINPUT(On!) PrintPreview PrintPreviewZoomIn PrintPreviewZoomOut PrintPreviewThumbnails4 PrintPreviewThumbnails1 PrintPreviewZoomArea CancelKey PrintPreviewButtonBar PrintPreviewExit DLGINPUT(Off!) Type(\"!\")");
        assert!(!w.has_screens() && w.settings.preview_bar != bar);
        assert_eq!(text(&w), "abc!");
        // a printer command is a code of the document
        assert_eq!(run("PrinterCommand(Command!; \"<27>E\") PrinterCommand(File!; \"init.prn\") Type(\"x\")"), "[Ptr Cmnd:<27>E][Ptr Cmnd:File=init.prn]x");
        // the queue of the system is not asked in a test
        let calls = crate::printx::QUEUE_CALLS.load(std::sync::atomic::Ordering::Relaxed);
        let w = played("PrintGraphicsJob(On!) PrinterControlCancel(AllJobs!) PrinterControlStop PrinterControlGo PrinterControlCancelImmediate");
        assert!(w.settings.print_graphically);
        assert_eq!(crate::printx::QUEUE_CALLS.load(std::sync::atomic::Ordering::Relaxed), calls);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mac6c_files_summary_and_personal() {
        let d = dir("summary");
        let src = "SubjectSearchText(\"Re:\") DocSummaryDescriptiveTypeSetup(\"Memo\") CreateSummaryOnSaveExit(Yes!) Type(\"Re: the plan\") HardReturn Type(\"Body text.\")\n\
                   DocSummaryExtract DocSummaryField(Keywords!; \"k\") DocSummaryField(Account!; \"acc\") DocSummaryField(Subject!; \"plan\") DocSummaryField(Author!; \"Ann\")";
        let w = played(src);
        let s = &w.ed_ref().doc.summary;
        assert_eq!((s.subject.as_str(), s.doc_type.as_str(), s.keywords.as_str(), s.account.as_str(), s.author.as_str()), ("plan", "Memo", "k", "acc", "Ann"));
        assert_eq!(s.comments, "Re: the plan Body text.");
        assert!(w.settings.summary.on_save && w.settings.summary.subject_text == "Re:");
        let w = played("DocSummaryExtract");
        assert!(w.ed_ref().doc.summary.subject.is_empty());
        // saved to a file of its own, then added to it once more; printed (not in a test)
        let f = d.join("sum.bsw");
        let before = crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed);
        played(&format!("DocSummaryField(Author!; \"Ann\") DocSummarySave(\"{0}\"; Replace!) DocSummarySave(\"{0}\"; Append!) DocSummaryPrint DocSummaryPrint(\"{0}\")", q(&f)));
        assert_eq!(crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed), before);
        let t = crate::mac6c::plain(&crate::fileio::load(&f).unwrap().els);
        assert_eq!(t.matches("Ann").count(), 2, "{t}");
        // the personal information (one set: its name is not kept)
        let w = played("PersonalInfoBegin(\"Mine\") PersonalInfo(PDSetName!; \"Mine\") PersonalInfo(PDName!; \"Ann Lee\") PersonalInfo(PDFaxnumber!; \"555\") PersonalInfoEnd(Save!)");
        let v = crate::persinfo::values(&w.settings.personal);
        assert_eq!((v[0].as_str(), v[6].as_str()), ("Ann Lee", "555"));
        let w = played("PersonalInfoBegin(\"Mine\") PersonalInfo(PDName!; \"X\") PersonalInfoEnd(Cancel!)");
        assert!(!w.settings.personal.contains('X'));
        for bad in ["PersonalInfo(PDName!; \"X\")", "PersonalInfoBegin(\"M\") PersonalInfo(PDCountry!; \"X\")"] {
            let mut w = wp();
            start(&mut w, bad);
            assert!(last_error(&w).is_some(), "{bad}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// QuickFinder: the options of an index, Search Setup and where to search.
    #[test]
    fn mac6c_files_quickfinder_options() {
        use crate::quickfinder::{Content, Level};
        let d = dir("qfo");
        crate::quickfinder::set_test_root(d.clone());
        played("QuickFinderDefine(Personal!;\"Letters\";\"letters\") QuickFinderOptions(Personal!;\"Letters\";DontIncludeNumbers!;IndexAllFiles!;ManualUpdateOnly!;IncludeTextOnly!;LevelPara!;\"*.bak\")");
        let x = crate::quickfinder::load_defs().0.into_iter().find(|x| x.name == "Letters").unwrap();
        assert_eq!((x.numbers, x.docs_only, x.manual, x.content, x.level, x.exclude.as_str()), (false, false, true, Content::Text, Level::Paragraph, "*.bak"));
        let mut w = wp();
        start(&mut w, "QuickFinderOptions(Personal!;\"Letters\";1;1;0;1;LevelRecord!)");
        assert_eq!(last_error(&w).as_deref(), Some("Invalid parameter"));
        played("QuickFinderWPDocsOnly(Yes!) QuickFinderDocSummary(Yes!) QuickFinderDefaultDocSummary(Yes!) QuickFinderResultsLevels(5) QuickFinderSearchIn(1)");
        let sp = crate::qfsearch::spec();
        assert_eq!((sp.docs_only, sp.summary, sp.default_summary, sp.levels, sp.scope), (true, true, true, 5, crate::qfsearch::In::Tree));
        let mut w = wp();
        start(&mut w, "QuickFinderResultsLevels(10)");
        assert!(last_error(&w).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mac6c_files_file_manager_setup() {
        let d = dir("fm");
        let w = played("FileManagerSortBySetup(Size!) FileManagerSortDescending(Yes!) DisplayListMode(DescriptiveNames!) WPDocsOnly(Yes!) CompressedPrintForList(Yes!) FileManagerSaveSetup FileManagerUseSpeedupFile(No!)");
        let o = crate::filelist::more::opts();
        assert_eq!((o.sort, o.descending, o.names, o.wp_only, o.compressed), (3, true, true, true, true));
        assert_eq!(w.settings.file_manager, "size,descending,names,wponly,compressed");
        let mut w = wp();
        start(&mut w, "FileManagerSortBySetup(9)");
        assert!(last_error(&w).is_some());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mac6c_files_tools() {
        let d = dir("tools");
        // QuickFormat: the format of the first word given to the paragraph of the cursor
        let t = run("AttributeAppearanceOn(Bold!) Type(\"head\") AttributeAppearanceOff(Bold!) HardReturn Type(\"text\") PosDocTop QuickFormat PosDocBottom QuickFormatStyleOn QuickFormatEnd");
        assert_eq!(t, "[BOLD]head[bold]\n[BOLD]text[bold]");
        let mut w = wp();
        start(&mut w, "QuickFormatStyleOn");
        assert!(last_error(&w).is_some());
        // templates: a new document from the file, which keeps its name to itself
        std::fs::write(d.join("Memo.bsw"), crate::stream::write(&Document::from_text("MEMO"))).unwrap();
        let w = played(&format!("Type(\"x\") TemplateSelect(\"memo\"; \"{}\") PosDocBottom Type(?Name+?DocNumber)", q(&d)));
        assert_eq!(text(&w), "MEMO2");
        // a keyboard layout: made, copied, chosen, the original one again
        let w = played(&format!("LocationOfMacroKeyboardFiles(\"{}\") KeyboardCreate(\"mine\") KeyboardCopy(\"mine\"; \"other\") KeyboardSelect(\"other\") KeyboardDelete(\"mine\")", q(&d)));
        assert_eq!(w.settings.keyboard, Some(d.join("OTHER.WPK")));
        assert!(w.keyboard.is_some() && !d.join("MINE.WPK").exists());
        let w = played(&format!("LocationOfMacroKeyboardFiles(\"{}\") KeyboardSelect(\"other\") KeyboardRename(\"other\"; \"third\") KeyboardOriginal", q(&d)));
        assert!(w.settings.keyboard.is_none() && d.join("THIRD.WPK").is_file());
        // programs are not started in a test
        played("StartProgram(\"no-such-program\"; \"/x\"; ; ; No!) DOSCommand(\"dir\") GoToShell GoToDos");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mac6c_files_setup() {
        let d = dir("setup");
        let w = played(&format!(
            "Backup(On!) BackupMinutes(7) LeaveBlockOn(Yes!) ReplaceBlock(Yes!) RepeatSet(5) ButtonBar(On!) RibbonSetup(On!) RulerSetup(On!) VerticalBarSetup(On!) MenuBarRemainsVisible(Yes!)\n\
             DisplayMode(FullPage!) DisplayOnStatusLine(Nothing!) RevealCodesWindowSize(40) WP51Keyboard(Yes!) QuickCorrect(Off!) FileSaveDefaultFormat(WordPerfect_60!)\n\
             LocationOfBackupFiles(\"{0}\") LocationOfTemplateFiles(\"{0}\") LocationOfStyleFiles(\"{0}\") SetupSave\n\
             MousePort(1) CursorSpeed(Cps30!) BeepOnError(No!) UndoAllow(Yes!) AutoCodePlacement(On!) WP51CursorMovement(On!) Type(\"ab\")",
            q(&d)
        ));
        let s = &w.settings;
        assert_eq!((s.backup_minutes, s.block_stays, s.typing_replaces_block, s.repeat_value, w.repeat_value), (7, true, true, 5, 5));
        assert!(s.button_bar && s.ribbon && s.ruler && s.scroll_bar && s.menu_bar_visible && !s.filename_on_status && !s.alternate_keys && !s.ext.autocorrect);
        assert_eq!((s.screen_view.as_str(), s.reveal_rows, s.reveal_pct, s.default_format.as_str()), ("page", 10, 40, "wpd"));
        assert_eq!((s.backup_dir.clone(), s.template_dir.clone(), s.style_dir.clone()), (Some(d.clone()), Some(d.clone()), Some(d.clone())));
        assert_eq!(text(&w), "ab");
        let w = played("ButtonBar(On!) ButtonBar(Off!) Backup(Off!) DisplayMode(Text!)");
        assert!(!w.settings.button_bar && w.settings.backup_minutes == 0 && w.settings.screen_view == "text");
        let w = played("AltKeySelectsMenuBar(Yes!) HorizontalBarSetup(On!) DisplayZoom(ZoomPageWidth!)");
        assert!(w.settings.alt_menu && w.settings.hscroll_bar && w.settings.page_zoom == 0);
        let w = played("AltKeySelectsMenuBar(No!) HorizontalBarSetupText(Off!)");
        assert!(!w.settings.alt_menu && !w.settings.hscroll_bar);
        let mut w = wp();
        start(&mut w, "DisplayZoom(ZoomFullPage!)");
        assert!(last_error(&w).is_some());
        let mut w = wp();
        start(&mut w, "LocationOfBackupFiles(\"/no/such/dir/anywhere\")");
        assert!(last_error(&w).is_some_and(|e| e.contains("Directory not found")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
