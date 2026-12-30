//! Print, the choices that came with 6.x: Multiple Pages (ranges by page,
//! secondary page, chapter and volume, odd or even pages, the summary,
//! last page first), Print Job Graphically, copies page after page, the
//! system's Printer Properties, and a Control Printer that shows the
//! print queue of the system.  Nothing here reaches a printer, a queue or
//! a system dialog in a headless run or a test (`print::dry_run`).

use crate::grid::*;
use crate::keys::{Func, Input};
use crate::page::Page;
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const OS: &str = if cfg!(target_os = "macos") {
    "macOS"
} else if cfg!(windows) {
    "Windows"
} else {
    "Linux"
};

// ------------------------------------------------------- Multiple Pages

/// What Multiple Pages prints.  A range is a list like `2,5-7,10-`; an
/// empty one means all.  The four ranges are those of the page number,
/// the secondary page number, the chapter and the volume.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Multi {
    pub ranges: [String; 4],
    /// 0 both, 1 odd, 2 even (by the page number)
    pub odd_even: u8,
    pub summary: bool,
    pub descending: bool,
    /// the summary and no pages
    pub only_summary: bool,
}

thread_local! {
    /// The Print Multiple Pages box being filled in.
    static MULTI: RefCell<Multi> = RefCell::new(Multi::default());
}

/// `2,5-7,10-` as (first, last) pairs; None = everything.
fn ranges(s: &str) -> Option<Vec<(u32, u32)>> {
    let s = s.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("all") || s.eq_ignore_ascii_case("(all)") {
        return None;
    }
    let mut out = vec![];
    for part in s.split([',', ' ', ';']).filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => out.push((a.trim().parse().unwrap_or(1), if b.trim().is_empty() { u32::MAX } else { b.trim().parse().unwrap_or(u32::MAX) })),
            None => {
                if let Ok(p) = part.parse::<u32>() {
                    out.push((p, p));
                }
            }
        }
    }
    Some(out)
}

/// The pages to print, in printing order: indexes into `nums`, the four
/// numbers (page, secondary page, chapter, volume) of every page.
pub fn select(m: &Multi, nums: &[[u32; 4]]) -> Vec<usize> {
    if m.only_summary {
        return vec![];
    }
    let r: Vec<Option<Vec<(u32, u32)>>> = m.ranges.iter().map(|s| ranges(s)).collect();
    let inside = |i: usize| (0..4).all(|k| r[k].as_ref().is_none_or(|r| r.iter().any(|&(a, b)| a <= nums[i][k] && nums[i][k] <= b)));
    let parity = |i: usize| m.odd_even == 0 || nums[i][0] % 2 == (m.odd_even == 1) as u32;
    let mut v: Vec<usize> = (0..nums.len()).filter(|&i| inside(i) && parity(i)).collect();
    if m.descending {
        v.reverse();
    }
    v
}

/// The answer to the "Page(s):" question of 5.1: a page list, with `o`
/// or `e` for the odd or even pages only and `s` for the document
/// summary (`s` alone: the summary and nothing else); `d` prints the last
/// page first.
pub fn parse_51(s: &str) -> Multi {
    let mut m = Multi::default();
    let mut rest = String::new();
    if !s.trim().eq_ignore_ascii_case("all") && !s.trim().eq_ignore_ascii_case("(all)") {
        for c in s.chars() {
            match c.to_ascii_lowercase() {
                'o' => m.odd_even = 1,
                'e' => m.odd_even = 2,
                's' => m.summary = true,
                'd' => m.descending = true,
                _ => rest.push(c),
            }
        }
    }
    let rest = rest.trim().trim_matches(',').trim();
    m.only_summary = m.summary && rest.is_empty() && m.odd_even == 0 && !m.descending;
    m.ranges[0] = rest.to_string();
    m
}

/// The pages of the document on screen with the numbers each one has.
/// Sheets that hold several pages (labels, a booklet) count by sheet.
pub fn numbered_pages(wp: &mut Wp) -> (Vec<Page>, Vec<[u32; 4]>) {
    let pages = crate::print::pages_of(wp);
    let e = wp.ed();
    let infos = crate::fmt::page_infos(&e.doc, &e.layout);
    let nums = if infos.len() == pages.len() && !crate::pagex::booklet() { infos.iter().map(|i| i.nums).collect() } else { pages.iter().map(|p| [p.number, p.number, 1, 1]).collect() };
    (pages, nums)
}

/// Print the pages `m` of the file `p` (5.1: List Files, Print and Print,
/// Document on Disk).
pub fn print_file_51(wp: &mut Wp, p: &std::path::Path, m: &Multi) {
    if *m == Multi::default() {
        return crate::print::print_file(wp, p);
    }
    let d = match crate::fileio::load(p) {
        Ok(d) => d,
        Err(e) => return wp.flash(&format!("ERROR: {e}")),
    };
    let metrics = crate::fonts::TtfMetrics::new();
    let sheets = |d: crate::doc::Document| {
        let mut ed = crate::editor::Editor::with_doc(d, None);
        ed.set_metrics(Box::new(crate::fonts::TtfMetrics::new()));
        let pages = crate::pagex::sheets(&ed.doc, crate::page::build_pages(&ed.doc, &ed.layout, &metrics), &ed.layout);
        (ed, pages)
    };
    let mut out = vec![];
    if m.summary {
        let text = crate::summary62::text(&d.summary, &p.display().to_string(), "");
        out = sheets(crate::doc::Document::from_text(&text)).1;
    }
    let (mut ed, pages) = sheets(d);
    let infos = crate::fmt::page_infos(&ed.doc, &ed.layout);
    let nums: Vec<[u32; 4]> = if infos.len() == pages.len() { infos.iter().map(|i| i.nums).collect() } else { pages.iter().map(|p| [p.number, p.number, 1, 1]).collect() };
    let chosen = match keys_of(&mut ed, pages.len()) {
        Some(k) => select_51(m, &k, &nums),
        None => select(m, &nums),
    };
    let mut pages: Vec<Option<Page>> = pages.into_iter().map(Some).collect();
    out.extend(chosen.into_iter().filter_map(|k| pages[k].take()));
    if out.is_empty() {
        wp.flash("No pages in that range");
        return;
    }
    crate::print::print_job(wp, out, &p.display().to_string());
}

/// The document summary as pages.
fn summary_pages(wp: &Wp) -> Vec<Page> {
    let mut ed = crate::editor::Editor::with_doc(crate::summary62::document(wp), None);
    ed.set_metrics(Box::new(crate::fonts::TtfMetrics::new()));
    let m = crate::fonts::TtfMetrics::new();
    crate::page::build_pages(&ed.doc, &ed.layout, &m)
}

/// What a page answers to in the "Page(s):" list of 5.1: its section
/// (each New Page Number after the first page starts the next one) and
/// its number as it prints (`iv` on a page numbered in Roman numerals).
#[derive(Clone, Debug, PartialEq)]
pub struct PageKey {
    pub section: u32,
    pub text: String,
}

/// The keys of the `n` pages of the document on screen; None where a
/// sheet holds several pages (labels, a booklet).
pub fn page_keys(wp: &mut Wp, n: usize) -> Option<Vec<PageKey>> {
    keys_of(wp.ed(), n)
}

fn keys_of(e: &mut crate::editor::Editor, n: usize) -> Option<Vec<PageKey>> {
    e.ensure_layout();
    let infos = crate::fmt::page_infos(&e.doc, &e.layout);
    if infos.len() != n || crate::pagex::booklet() {
        return None;
    }
    let mut renumbered = vec![false; n];
    for l in &e.layout.lines {
        let p = (l.page.max(1) as usize - 1).min(n.saturating_sub(1));
        let new = e.doc.els[l.start.min(e.doc.els.len())..l.end.min(e.doc.els.len())].iter().any(|x| {
            matches!(x, crate::doc::El::Code(crate::doc::Code::PageNumber(_) | crate::doc::Code::Fmt(crate::fmt::Fmt::PgNumRoman(_) | crate::fmt::Fmt::PgNum { which: 0, op: crate::fmt::NumOp::Set(_) })))
        });
        renumbered[p] |= new;
    }
    let mut section = 1;
    Some(
        infos
            .iter()
            .enumerate()
            .map(|(k, i)| {
                if k > 0 && renumbered[k] {
                    section += 1;
                }
                PageKey { section, text: i.num_text() }
            })
            .collect(),
    )
}

/// The pages the "Page(s):" answer of 5.1 names (checked on 5.1): pages
/// by the numbers they print with (`iv` for a Roman one), `2:5` page 5 of
/// the second section; a number alone is the first page with it, `5-9`
/// runs from that page to the first page numbered 9 after it (to the last
/// page where there is none after it, as in `3-1`), `-9` from the first
/// page, `5-` to the last; `03` is page 3, and there is no page 0.
pub fn select_51(m: &Multi, keys: &[PageKey], nums: &[[u32; 4]]) -> Vec<usize> {
    if m.only_summary || keys.is_empty() {
        return vec![];
    }
    let n = keys.len();
    let s = m.ranges[0].trim();
    // (nothing typed, `all` or `(all)`: every page)
    let mut on = vec![ranges(s).is_none(); n];
    let find = |tok: &str, from: usize| -> Option<usize> {
        let tok = tok.trim();
        let (sec, t) = match tok.split_once(':') {
            Some((a, b)) => (Some(a.trim().parse::<u32>().ok()?), b.trim()),
            None => (None, tok),
        };
        if t.is_empty() {
            return None;
        }
        // (`03` is page 3)
        let t = if t.bytes().all(|b| b.is_ascii_digit()) { &t[t.len() - t.trim_start_matches('0').len().max(1)..] } else { t };
        (from..n).find(|&i| sec.is_none_or(|s| keys[i].section == s) && keys[i].text.eq_ignore_ascii_case(t))
    };
    for part in s.split([',', ' ', ';']).filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                let Some(first) = (if a.trim().is_empty() { Some(0) } else { find(a, 0) }) else { continue };
                let last = if b.trim().is_empty() { n - 1 } else { find(b, first).unwrap_or(n - 1) };
                on[first..=last].iter_mut().for_each(|x| *x = true);
            }
            None => {
                if let Some(i) = find(part, 0) {
                    on[i] = true;
                }
            }
        }
    }
    let parity = |i: usize| m.odd_even == 0 || nums.get(i).is_some_and(|x| x[0] % 2 == (m.odd_even == 1) as u32);
    let mut v: Vec<usize> = (0..n).filter(|&i| on[i] && parity(i)).collect();
    if m.descending {
        v.reverse();
    }
    v
}

/// Print what Multiple Pages asks for.
pub fn print_multi(wp: &mut Wp, m: &Multi) {
    print_multi_in(wp, m, false)
}

/// Print what "Page(s):" of 5.1 asks for (the pages by their numbers and
/// sections, `select_51`).
pub fn print_multi_51(wp: &mut Wp, m: &Multi) {
    print_multi_in(wp, m, true)
}

fn print_multi_in(wp: &mut Wp, m: &Multi, five: bool) {
    let (pages, nums) = numbered_pages(wp);
    let keys = if five { page_keys(wp, pages.len()) } else { None };
    let mut out = if m.summary { summary_pages(wp) } else { vec![] };
    let mut pages: Vec<Option<Page>> = pages.into_iter().map(Some).collect();
    let chosen = match &keys {
        Some(k) => select_51(m, k, &nums),
        None => select(m, &nums),
    };
    for k in chosen {
        out.extend(pages[k].take());
    }
    if out.is_empty() {
        wp.flash("No pages in that range");
        return;
    }
    let name = wp.doc_label();
    crate::print::print_job(wp, out, &name);
}

/// The Print Multiple Pages box of 6.x.
pub struct MultiBox {
    /// The focus: 0 … 7 the choices, 8 OK, 9 Cancel.
    focus: crate::dlg::Focus,
}

impl MultiBox {
    pub fn open() -> Box<dyn Screen> {
        MULTI.with(|m| *m.borrow_mut() = Multi::default());
        Box::new(MultiBox { focus: crate::dlg::Focus::new(8) })
    }
}

const RANGE_LABELS: [&str; 4] = ["~Page/Label Range:", "~Secondary Page(s):", "~Chapter(s):", "~Volume(s):"];

impl Screen for MultiBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab, Shift-Tab and the arrows move the focus; Enter or Space acts on it
        if self.focus.key(i, 10) {
            return Outcome::Keep;
        }
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at != 8 {
            let k = if self.focus.at == 9 { Input::Func(Func::Cancel) } else { Input::Char((b'1' + self.focus.at as u8) as char) };
            return self.input(wp, &k);
        }
        let c = match i {
            Input::Func(Func::Enter | Func::Exit) => {
                let m = MULTI.with(|m| m.borrow().clone());
                print_multi(wp, &m);
                return Outcome::CloseAll;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Char(c) => c.to_ascii_lowercase(),
            _ => return Outcome::Keep,
        };
        let k = match c {
            '1' | 'p' => 0,
            '2' | 's' => 1,
            '3' | 'c' => 2,
            '4' | 'v' => 3,
            '5' | 'o' => {
                MULTI.with(|m| {
                    let mut m = m.borrow_mut();
                    m.odd_even = (m.odd_even + 1) % 3;
                });
                return Outcome::Keep;
            }
            '6' | 'd' => {
                MULTI.with(|m| m.borrow_mut().summary ^= true);
                return Outcome::Keep;
            }
            '7' | 'b' => {
                let _ = crate::pagex::print_key(wp, 'o');
                return Outcome::Keep;
            }
            '8' | 'l' => {
                MULTI.with(|m| m.borrow_mut().descending ^= true);
                return Outcome::Keep;
            }
            _ => return Outcome::Keep,
        };
        let cur = MULTI.with(|m| m.borrow().ranges[k].clone());
        Outcome::Push(Prompt::new(&format!("{} ", RANGE_LABELS[k].replace('~', "")), &cur, move |_, s| {
            if let Some(s) = s {
                MULTI.with(|m| m.borrow_mut().ranges[k] = if ranges(&s).is_none() { String::new() } else { s.trim().to_string() });
            }
            None
        }))
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg::{self, BOX, MN};
        let m = MULTI.with(|m| m.borrow().clone());
        let (w, h) = (48.min(g.cols), 16.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Print Multiple Pages");
        let at = self.focus.at;
        let line = |g: &mut Grid, row: usize, key: char, label: &str, val: &str| {
            let c = g.text(x + 2, row, &format!("{key}. "), MN);
            let e = dlg::label(g, c, row, label, key.to_digit(10) == Some(at as u32 + 1));
            let e = if val.is_empty() { e } else { g.text(e + 2, row, &val.chars().take((x + w).saturating_sub(e + 4)).collect::<String>(), BOX) };
            wp.hit(row, x + 2, e, HitAction::Input(Input::Char(key)));
        };
        for (k, label) in RANGE_LABELS.iter().enumerate() {
            let v = if m.ranges[k].is_empty() && k == 0 { "(all)" } else { m.ranges[k].as_str() };
            line(g, y + 2 + k, (b'1' + k as u8) as char, label, v);
        }
        let check = |on: bool, label: &str| format!("[{}] {label}", if on { 'X' } else { ' ' });
        line(g, y + 7, '5', "~Odd/Even Pages", ["[Both]", "[Odd]", "[Even]"][m.odd_even.min(2) as usize]);
        line(g, y + 9, '6', &check(m.summary, "~Document Summary"), "");
        line(g, y + 10, '7', &check(crate::pagex::booklet(), "Print as ~Booklet"), "");
        line(g, y + 11, '8', &check(m.descending, "Descending Order (~Last Page First)"), "");
        let by = y + h - 2;
        let e = dlg::ok_cancel(wp, g, x, w, by, at != 9, at == 9, Input::Func(Func::Enter)) + 8;
        g.cursor = Some(match at {
            9 => (e + 3, by),
            0..=3 => (x + 5, y + 2 + at),
            4 => (x + 5, y + 7),
            5..=7 => (x + 5, y + 4 + at),
            _ => (x + w - 19, by),
        });
    }
}

// ------------------------------------------- the job: graphically, copies

thread_local! {
    /// The job being sent: its pages go as pictures of so many dots per
    /// inch (0 = as text); copies made by the printer come out copy after copy.
    static JOB: Cell<(u32, bool)> = const { Cell::new((0, true)) };
}

pub fn set_job(dpi: u32, collate: bool) {
    JOB.with(|j| j.set((dpi, collate)));
}

pub fn job_collate() -> bool {
    JOB.with(|j| j.get().1)
}

/// The dots per inch of Print Job Graphically for a print quality
/// (1 Draft, 2 Medium, 3 High).
pub fn graphic_dpi(quality: u8) -> u32 {
    [300, 150, 200, 300][quality.min(3) as usize]
}

/// A page as the job sends it: itself, or (Print Job Graphically) one
/// picture of the whole page.  The printing code asks page by page, so
/// that only one picture is held at a time.
pub fn job_page(p: &Page) -> std::borrow::Cow<'_, Page> {
    match JOB.with(|j| j.get().0) {
        0 => std::borrow::Cow::Borrowed(p),
        dpi => std::borrow::Cow::Owned(graphic_page(p, dpi)),
    }
}

/// The page painted by the page renderer (that of Print Preview) at
/// `dpi` dots per inch, as a page that holds this one picture.
pub fn graphic_page(p: &Page, dpi: u32) -> Page {
    let s = dpi.clamp(20, 600) as f64 / 1200.0;
    let (w, h) = (((p.width as f64 * s).round() as usize).max(1), ((p.height as f64 * s).round() as usize).max(1));
    let mut px = vec![0xFFFFFFu32; w * h];
    crate::pagerender::render_page(p, &mut px, w, h, 0, 0, s);
    for v in &mut px {
        *v |= 0xFF00_0000;
    }
    let mut pic = crate::raster::Placed::solid(0, 0, p.width, p.height, 0);
    pic.img = Some(std::sync::Arc::new(crate::raster::Raster { w, h, px }));
    Page { number: p.number, width: p.width, height: p.height, images: vec![pic], ..Default::default() }
}

/// `n` copies made by the program that come out page after page: every
/// page (every sheet of two pages when both sides are printed) `n` times.
pub fn uncollated(pages: Vec<Page>, n: u32, duplex: bool) -> Vec<Page> {
    let mut out = Vec::with_capacity(pages.len() * n as usize);
    for sheet in pages.chunks(if duplex { 2 } else { 1 }) {
        for _ in 0..n.max(1) {
            out.extend(sheet.iter().cloned());
            // (a last sheet with one page: the copies must not share a sheet)
            if duplex && sheet.len() == 1 && n > 1 {
                out.push(Page { number: sheet[0].number, width: sheet[0].width, height: sheet[0].height, ..Default::default() });
            }
        }
    }
    out
}

// ------------------------------------------------- Printer Properties

/// How often the system's printer dialog was really opened (never in a
/// headless run or a test).
pub static DIALOG_CALLS: AtomicUsize = AtomicUsize::new(0);

fn dialog_gate() -> Result<(), String> {
    if crate::print::dry_run() {
        return Err("no system dialog is opened in a headless run".to_string());
    }
    DIALOG_CALLS.fetch_add(1, Relaxed);
    Ok(())
}

/// The command that opens the system's own settings of `printer` (paper
/// trays, output bins, stapling, the offset jogger: whatever its driver has).
fn properties_command(printer: &str) -> (&'static str, Vec<String>) {
    if cfg!(windows) {
        ("rundll32.exe", vec!["printui.dll,PrintUIEntry".into(), "/e".into(), "/n".into(), printer.to_string()])
    } else if cfg!(target_os = "macos") {
        ("open", vec!["x-apple.systempreferences:com.apple.preference.printfax".into()])
    } else {
        // the page of the queue in the CUPS web interface
        ("xdg-open", vec![format!("http://localhost:631/printers/{printer}")])
    }
}

/// Open the system's dialog with the settings of the selected printer.
pub fn printer_properties(wp: &mut Wp) {
    let printer = queue_name(wp);
    if let Err(e) = dialog_gate() {
        wp.flash(&format!("* Printer Properties not opened ({e}) *"));
        return;
    }
    let (cmd, args) = properties_command(&printer);
    match std::process::Command::new(cmd).args(&args).stdin(std::process::Stdio::null()).spawn() {
        Ok(_) => wp.flash(&format!("Printer Properties of {} opened by {OS}", wp.printer_name())),
        Err(e) => wp.flash(&format!("ERROR: cannot open Printer Properties -- {e}")),
    }
}

/// The selected printer as the system's queue commands name it.
pub(crate) fn queue_name(wp: &Wp) -> String {
    #[cfg(target_os = "macos")]
    return crate::macprint::saved_name(&wp.printer_name());
    #[cfg(not(target_os = "macos"))]
    wp.printer_name()
}

/// The Output Options box of 6.x.
pub struct OutputBox {
    /// the place with the focus: the five items, Close (where it starts)
    focus: crate::dlg::Focus,
}

impl OutputBox {
    pub fn new() -> OutputBox {
        OutputBox { focus: crate::dlg::Focus::new(5) }
    }
}

impl Screen for OutputBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the focus: Tab, Shift-Tab and the arrows; Enter or Space on an item chooses it
        if self.focus.key(i, 6) {
            return Outcome::Keep;
        }
        if self.focus.at < 5 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            let k = char::from(b'1' + self.focus.at as u8);
            return self.input(wp, &Input::Char(k));
        }
        match i {
            Input::Char('s' | 'S' | '1') => crate::setup::change(wp, |s| s.print_collate = true),
            Input::Char('g' | 'G' | '2') => crate::setup::change(wp, |s| s.print_collate = false),
            Input::Char('o' | 'O' | 'j' | 'J' | 'p' | 'P' | '3' | '4' | '5') => printer_properties(wp),
            Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg::{self, BOX, MN};
        let (w, h) = (60.min(g.cols), 13.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Output Options");
        let fo = self.focus;
        let line = |g: &mut Grid, row: usize, key: char, label: &str, val: &str| {
            let c = g.text(x + 3, row, &format!("{key}. "), MN);
            // (a radio button keeps its mark; the label after it has the focus)
            let (mark, label) = if label.starts_with('(') { label.split_at(4) } else { ("", label) };
            let c = g.text(c, row, mark, BOX);
            let e = dlg::label(g, c, row, label, fo.is(key as usize - '1' as usize));
            let e = g.text(e + 2, row, val, BOX);
            wp.hit(row, x + 3, e, HitAction::Input(Input::Char(key)));
        };
        let on = wp.settings.print_collate;
        let radio = |on: bool| if on { "(*)" } else { "( )" };
        g.text(x + 3, y + 1, "Multiple copies", MN);
        line(g, y + 2, '1', &format!("{} ~Sort", radio(on)), "copy after copy: 1 2 3, 1 2 3");
        line(g, y + 3, '2', &format!("{} ~Group", radio(!on)), "page after page: 1 1, 2 2, 3 3");
        g.text(x + 3, y + 5, &format!("Set by the printer's driver, in the dialog of {OS}"), MN);
        line(g, y + 6, '3', "~Output Bins", "");
        line(g, y + 7, '4', "Offset ~Jogger", "");
        line(g, y + 8, '5', "~Printer Properties...", "");
        if let Some(m) = &wp.message {
            g.text(x + 3, y + h - 3, &m.chars().take(w.saturating_sub(6)).collect::<String>(), BOX);
        }
        let by = y + h - 2;
        dlg::button(wp, g, x + w - 10, by, "Close", fo.is(5), Input::Func(Func::Exit));
        let rows = [y + 2, y + 3, y + 6, y + 7, y + 8];
        g.cursor = Some(if fo.at < 5 { (x + 6 + if fo.at < 2 { 4 } else { 0 }, rows[fo.at]) } else { (x + w - 9, by) });
    }
}

// ------------------------------------------------------ the print queue

/// A job in the print queue of the system.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Job {
    pub id: u32,
    pub doc: String,
    pub owner: String,
    pub status: String,
    pub pages: u32,
    pub printed: u32,
    pub size: u64,
    pub active: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ctl {
    Cancel,
    /// hold the job
    Stop,
    /// let a held job go on
    Go,
}

/// How often the queue of the system was really asked or changed (never
/// in a headless run or a test).
pub static QUEUE_CALLS: AtomicUsize = AtomicUsize::new(0);

fn queue_gate() -> Result<(), String> {
    if crate::print::dry_run() {
        return Err("the print queue is not touched in a headless run".to_string());
    }
    QUEUE_CALLS.fetch_add(1, Relaxed);
    Ok(())
}

/// The jobs waiting for `printer`.  A headless run and a test see an
/// empty queue and ask nobody.
pub fn queue(printer: &str) -> Result<Vec<Job>, String> {
    if queue_gate().is_err() {
        return Ok(vec![]);
    }
    sysqueue::list(printer)
}

/// Cancel, hold or release a job.
pub fn control(printer: &str, id: u32, c: Ctl) -> Result<(), String> {
    queue_gate()?;
    sysqueue::control(printer, id, c)
}

/// What Windows says of a job (JOB_STATUS bits), in words.
#[cfg_attr(not(windows), allow(dead_code))]
fn status_words(bits: u32, text: &str) -> String {
    if !text.trim().is_empty() {
        return text.trim().to_string();
    }
    const NAMES: [(u32, &str); 11] = [
        (0x2, "Error"),
        (0x40, "Out of paper"),
        (0x20, "Printer offline"),
        (0x400, "Printer needs attention"),
        (0x200, "Blocked"),
        (0x4, "Being cancelled"),
        (0x1, "Stopped"),
        (0x10, "Printing"),
        (0x8, "Being sent"),
        (0x80, "Printed"),
        (0x100, "Cancelled"),
    ];
    let v: Vec<&str> = NAMES.iter().filter(|(b, _)| bits & b != 0).map(|x| x.1).collect();
    if v.is_empty() { "Waiting".to_string() } else { v.join(", ") }
}

/// The jobs in the output of `lpstat -o queue` (C locale): a line per job,
/// `queue-12  owner  1024  date`.
#[cfg_attr(windows, allow(dead_code))]
fn lpstat_jobs(out: &str) -> Vec<Job> {
    let mut v = vec![];
    for l in out.lines() {
        let mut t = l.split_whitespace();
        let (Some(name), Some(owner)) = (t.next(), t.next()) else { continue };
        let Some(id) = name.rsplit_once('-').and_then(|(_, n)| n.parse::<u32>().ok()) else { continue };
        let size = t.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let date: Vec<&str> = t.collect();
        v.push(Job { id, doc: date.join(" "), owner: owner.to_string(), status: if v.is_empty() { "First in the queue" } else { "Waiting" }.to_string(), size, active: v.is_empty(), ..Default::default() });
    }
    v
}

/// The arguments of the CUPS command that does `c` to job `id` of `queue`.
#[cfg_attr(windows, allow(dead_code))]
fn cups_control(queue: &str, id: u32, c: Ctl) -> (&'static str, Vec<String>) {
    let job = format!("{queue}-{id}");
    match c {
        Ctl::Cancel => ("cancel", vec![job]),
        Ctl::Stop => ("lp", vec!["-i".into(), job, "-H".into(), "hold".into()]),
        Ctl::Go => ("lp", vec!["-i".into(), job, "-H".into(), "resume".into()]),
    }
}

#[cfg(not(windows))]
mod sysqueue {
    use super::*;

    fn run(cmd: &str, args: &[String]) -> Result<String, String> {
        let out = std::process::Command::new(cmd).args(args).env("LC_ALL", "C").env("LANGUAGE", "C").stdin(std::process::Stdio::null()).output();
        let out = out.map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("CUPS is not installed (no {cmd} command)") } else { format!("{cmd}: {e}") })?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        let err = String::from_utf8_lossy(&out.stderr);
        let line = err.lines().next().unwrap_or("").trim();
        Err(if line.is_empty() { format!("{cmd} failed") } else { line.to_string() })
    }

    pub fn list(printer: &str) -> Result<Vec<Job>, String> {
        run("lpstat", &["-o".to_string(), printer.to_string()]).map(|o| lpstat_jobs(&o))
    }

    pub fn control(printer: &str, id: u32, c: Ctl) -> Result<(), String> {
        let (cmd, args) = cups_control(printer, id, c);
        run(cmd, &args).map(|_| ())
    }
}

#[cfg(windows)]
mod sysqueue {
    use super::*;

    #[repr(C)]
    struct JobInfo1 {
        job_id: u32,
        printer: *const u16,
        machine: *const u16,
        user: *const u16,
        document: *const u16,
        datatype: *const u16,
        status_text: *const u16,
        status: u32,
        priority: u32,
        position: u32,
        total_pages: u32,
        pages_printed: u32,
        submitted: [u16; 8],
    }
    #[link(name = "winspool")]
    unsafe extern "system" {
        fn OpenPrinterW(name: *const u16, h: *mut isize, def: *const core::ffi::c_void) -> i32;
        fn ClosePrinter(h: isize) -> i32;
        fn EnumJobsW(h: isize, first: u32, n: u32, level: u32, buf: *mut u8, cb: u32, needed: *mut u32, returned: *mut u32) -> i32;
        fn SetJobW(h: isize, id: u32, level: u32, job: *mut u8, command: u32) -> i32;
    }

    unsafe fn text(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        let mut n = 0;
        unsafe {
            while *p.add(n) != 0 {
                n += 1;
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
        }
    }

    fn open(printer: &str) -> Result<isize, String> {
        let name: Vec<u16> = printer.encode_utf16().chain(std::iter::once(0)).collect();
        let mut h: isize = 0;
        if unsafe { OpenPrinterW(name.as_ptr(), &mut h, std::ptr::null()) } == 0 {
            return Err(format!("cannot open printer \"{printer}\""));
        }
        Ok(h)
    }

    pub fn list(printer: &str) -> Result<Vec<Job>, String> {
        let h = open(printer)?;
        let (mut needed, mut n) = (0u32, 0u32);
        let mut out = vec![];
        unsafe {
            EnumJobsW(h, 0, 255, 1, std::ptr::null_mut(), 0, &mut needed, &mut n);
            if needed > 0 {
                // (u64 storage: the records hold pointers)
                let mut buf = vec![0u64; needed as usize / 8 + 2];
                if EnumJobsW(h, 0, 255, 1, buf.as_mut_ptr() as *mut u8, needed, &mut needed, &mut n) == 0 {
                    ClosePrinter(h);
                    return Err("the print queue cannot be read".to_string());
                }
                for k in 0..n as usize {
                    let j = &*(buf.as_ptr() as *const JobInfo1).add(k);
                    out.push(Job {
                        id: j.job_id,
                        doc: text(j.document),
                        owner: text(j.user),
                        status: status_words(j.status, &text(j.status_text)),
                        pages: j.total_pages,
                        printed: j.pages_printed,
                        size: 0,
                        active: j.status & 0x10 != 0,
                    });
                }
            }
            ClosePrinter(h);
        }
        Ok(out)
    }

    pub fn control(printer: &str, id: u32, c: Ctl) -> Result<(), String> {
        let h = open(printer)?;
        // JOB_CONTROL_PAUSE 1, RESUME 2, DELETE 5
        let cmd = match c {
            Ctl::Stop => 1,
            Ctl::Go => 2,
            Ctl::Cancel => 5,
        };
        let ok = unsafe { SetJobW(h, id, 0, std::ptr::null_mut(), cmd) } != 0;
        unsafe { ClosePrinter(h) };
        if ok { Ok(()) } else { Err(format!("{OS} refused: the job may belong to someone else")) }
    }
}

// ------------------------------------------------------ Control Printer

thread_local! {
    /// Counts what was done to the queue, so that the screen reads it again.
    static CHANGES: Cell<u32> = const { Cell::new(1) };
}

fn changed() {
    CHANGES.with(|c| c.set(c.get().wrapping_add(1)));
}

/// Do `c` to the jobs `ids` and say on the status line how it went.
fn control_jobs(wp: &mut Wp, printer: &str, ids: &[u32], c: Ctl) {
    let (mut done, mut err) = (0, None);
    for &id in ids {
        match control(printer, id, c) {
            Ok(()) => done += 1,
            Err(e) => err = Some(e),
        }
    }
    let what = match c {
        Ctl::Cancel => "cancelled",
        Ctl::Stop => "stopped",
        Ctl::Go => "released",
    };
    match err {
        Some(e) => wp.flash(&format!("ERROR: {e}")),
        None => wp.flash(&format!("{done} job(s) {what}")),
    }
    changed();
}

/// Control Printer: the queue of the selected printer, as the system has it.
pub struct ControlPrinter {
    printer: String,
    shown: String,
    jobs: RefCell<Vec<Job>>,
    error: RefCell<Option<String>>,
    seen: Cell<u32>,
    sel: usize,
    marked: std::collections::BTreeSet<u32>,
    /// (6.x box) the place with the focus: the job list, the seven
    /// commands (`CP_KEYS`), Close
    focus: crate::dlg::Focus,
}

/// The commands of the box Control Printer (6.x).
const CP_KEYS: [(char, &str); 7] = [('C', "~Cancel Job"), ('R', "~Rush Job"), ('*', "(Un)mark"), ('A', "(Un)mark ~All"), ('S', "~Stop"), ('G', "~Go"), ('U', "~Update")];

impl ControlPrinter {
    pub fn new(wp: &Wp) -> ControlPrinter {
        ControlPrinter { printer: queue_name(wp), shown: wp.printer_name(), jobs: RefCell::new(vec![]), error: RefCell::new(None), seen: Cell::new(0), sel: 0, marked: Default::default(), focus: crate::dlg::Focus::new(0) }
    }

    /// Read the queue again when something was done to it.
    fn sync(&self) {
        let now = CHANGES.with(|c| c.get());
        if self.seen.replace(now) != now {
            match queue(&self.printer) {
                Ok(j) => {
                    *self.jobs.borrow_mut() = j;
                    *self.error.borrow_mut() = None;
                }
                Err(e) => {
                    self.jobs.borrow_mut().clear();
                    *self.error.borrow_mut() = Some(e);
                }
            }
        }
    }

    /// The marked jobs, else the highlighted one.
    fn targets(&self) -> Vec<u32> {
        let jobs = self.jobs.borrow();
        let marked: Vec<u32> = jobs.iter().filter(|j| self.marked.contains(&j.id)).map(|j| j.id).collect();
        if marked.is_empty() { jobs.get(self.sel).map(|j| vec![j.id]).unwrap_or_default() } else { marked }
    }

    /// The lines of Current Job: label and value.
    fn current(&self) -> Vec<(&'static str, String)> {
        let jobs = self.jobs.borrow();
        let cur = jobs.iter().find(|j| j.active).or(jobs.first());
        let none = || "None".to_string();
        let message = self.error.borrow().clone().unwrap_or_else(|| if crate::print::dry_run() { "Headless run: the queue is not read".into() } else { none() });
        vec![
            ("Job Number:", cur.map_or_else(none, |j| j.id.to_string())),
            ("Status:", cur.map_or("No print jobs".to_string(), |j| j.status.clone())),
            ("Message:", message),
            ("Page Number:", cur.filter(|j| j.pages > 0).map_or_else(none, |j| format!("{} of {}", j.printed, j.pages))),
            ("Location:", format!("{} ({OS} print queue)", self.shown)),
            ("Action:", if cur.is_some() { "Cancel Job removes a job; Stop holds it, Go lets it print".to_string() } else { none() }),
        ]
    }

    /// A line of the job list; the box of 6.x has narrower columns.
    fn job_line(&self, j: &Job, narrow: bool) -> String {
        let (dw, ow) = if narrow { (20, 9) } else { (28, 12) };
        let doc: String = if j.doc.is_empty() { "-".into() } else { j.doc.chars().take(dw).collect() };
        let pages = if j.pages > 0 { j.pages.to_string() } else if j.size > 0 { format!("{}K", j.size.div_ceil(1024)) } else { "-".into() };
        let owner: String = j.owner.chars().take(ow).collect();
        let (mark, id, status, a, b, c) = (if self.marked.contains(&j.id) { '*' } else { ' ' }, j.id, &j.status, dw + 1, ow + 1, if narrow { 6 } else { 7 });
        format!("{mark}{id:<5}{doc:<a$}{owner:<b$}{pages:<c$}{status}")
    }
}

const JOB_HEAD: &str = " Job  Document                     Owner        Pages  Status";
const JOB_HEAD_62: &str = " Job  Document             Owner     Pages Status";

impl Screen for ControlPrinter {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.sel = n.min(self.jobs.borrow().len().saturating_sub(1));
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.sync();
        // (6.x box) the focus: Tab and Shift-Tab go from the list to the
        // commands and Close; away from the list the arrows move it too;
        // Enter or Space on a command does it
        if crate::dlg::on() {
            let at = self.focus.at;
            if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || at != 0 && crate::dlg::focus_step(i).is_some() {
                self.focus.key(i, CP_KEYS.len() + 2);
                return Outcome::Keep;
            }
            if at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                return match CP_KEYS.get(at - 1) {
                    Some((k, _)) => self.input(wp, &Input::Char(k.to_ascii_lowercase())),
                    None => Outcome::Close,
                };
            }
        }
        let n = self.jobs.borrow().len();
        let c = match i {
            Input::Func(Func::Down) => {
                self.sel = (self.sel + 1).min(n.saturating_sub(1));
                return Outcome::Keep;
            }
            Input::Func(Func::Up) => {
                self.sel = self.sel.saturating_sub(1);
                return Outcome::Keep;
            }
            // 5.1: F7 back to the document, Space back to the Print screen
            Input::Func(Func::Exit) if !crate::dlg::on() => return Outcome::CloseAll,
            Input::Char(' ') if !crate::dlg::on() => return Outcome::Close,
            Input::Func(Func::Exit | Func::Cancel | Func::Esc | Func::Enter) | Input::Char('0') => return Outcome::Close,
            Input::Char(c) => c.to_ascii_lowercase(),
            // (5.1, measured: Shift-F7 or another key that is no choice as Space)
            _ if crate::screens::leaves_51(i) => return Outcome::Close,
            _ => return Outcome::Keep,
        };
        let ids = self.targets();
        let printer = self.printer.clone();
        match c {
            '1' | 'c' => {
                if ids.is_empty() {
                    wp.flash("No print jobs");
                } else if crate::dlg::on() {
                    let list = ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ");
                    return Outcome::Push(YesNo::new(&format!("Cancel job {list}?"), false, move |wp, yes| {
                        if yes {
                            control_jobs(wp, &printer, &ids, Ctl::Cancel);
                        }
                        None
                    }));
                } else {
                    let all: Vec<u32> = self.jobs.borrow().iter().map(|j| j.id).collect();
                    return Outcome::Push(Prompt::new("Cancel which job? (*=All Jobs) ", &ids[0].to_string(), move |wp, s| {
                        let s = s?;
                        let ids: Vec<u32> = if s.trim() == "*" { all } else { s.split([',', ' ']).filter_map(|p| p.parse().ok()).filter(|i| all.contains(i)).collect() };
                        if ids.is_empty() {
                            wp.flash("No such job");
                        } else {
                            control_jobs(wp, &printer, &ids, Ctl::Cancel);
                        }
                        None
                    }));
                }
            }
            // 6.x and 5.1 move a job to the head of their own queue; the
            // queue of the system is not this program's to reorder
            '2' | 'r' => wp.flash(&format!("Rush Job is not possible: {OS} decides the order of its print queue")),
            '3' | 'd' | 'u' => changed(),
            '4' | 'g' if !ids.is_empty() => control_jobs(wp, &printer, &ids, Ctl::Go),
            '5' | 's' if !ids.is_empty() => control_jobs(wp, &printer, &ids, Ctl::Stop),
            '4' | 'g' | '5' | 's' => wp.flash("No print jobs"),
            '*' => {
                if let Some(id) = self.jobs.borrow().get(self.sel).map(|j| j.id) {
                    if !self.marked.remove(&id) {
                        self.marked.insert(id);
                    }
                }
            }
            'a' => {
                let all: Vec<u32> = self.jobs.borrow().iter().map(|j| j.id).collect();
                if all.iter().all(|i| self.marked.contains(i)) { self.marked.clear() } else { self.marked = all.into_iter().collect() }
            }
            _ if crate::screens::leaves_51(i) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.sync();
        let jobs = self.jobs.borrow();
        let cur = self.current();
        if crate::dlg::on() {
            use crate::dlg::{self, BOX, MN, SEL};
            let (w, h) = (78.min(g.cols), 22.min(g.rows));
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, "Control Printer");
            dlg::inner(g, x + 2, y + 1, w.saturating_sub(4), 8, "Current Job");
            for (k, (l, v)) in cur.iter().enumerate() {
                g.text(x + 4, y + 2 + k, l, BOX);
                g.text(x + 17, y + 2 + k, &v.chars().take(w.saturating_sub(21)).collect::<String>(), BOX);
            }
            let lw = w.saturating_sub(24);
            dlg::inner(g, x + 2, y + 9, lw, 8, "");
            g.text(x + 3, y + 9, &JOB_HEAD_62.chars().take(lw.saturating_sub(2)).collect::<String>(), BOX);
            let first = self.sel.saturating_sub(5);
            for (k, j) in jobs.iter().enumerate().skip(first).take(6) {
                let row = y + 10 + k - first;
                g.text(x + 3, row, &format!("{:<1$}", self.job_line(j, true).chars().take(lw.saturating_sub(2)).collect::<String>(), lw.saturating_sub(2)), if k == self.sel { SEL } else { BOX });
                wp.hit(row, x + 3, x + lw, HitAction::Select(k));
            }
            if jobs.is_empty() {
                g.text(x + 4, y + 10, "No print jobs", BOX);
            }
            let bx = x + lw + 4;
            let fo = self.focus;
            let mut cursor = (x + 3, y + 10 + self.sel.saturating_sub(first).min(5));
            for (k, (key, label)) in CP_KEYS.iter().enumerate() {
                let c = g.text(bx, y + 10 + k, &format!("{key} "), MN);
                let e = dlg::label(g, c, y + 10 + k, label, fo.is(k + 1));
                wp.hit(y + 10 + k, bx, e, HitAction::Input(Input::Char(key.to_ascii_lowercase())));
                if fo.is(k + 1) {
                    cursor = (c, y + 10 + k);
                }
            }
            g.text(x + 3, y + 17, &format!("Rush Job is not possible: {OS} orders its own queue."), BOX);
            if let Some(m) = &wp.message {
                g.text(x + 3, y + 18, &m.chars().take(w.saturating_sub(6)).collect::<String>(), BOX);
            }
            let by = y + h - 2;
            let close = CP_KEYS.len() + 1;
            dlg::button(wp, g, x + w - 10, by, "Close", fo.is(0) || fo.is(close), Input::Func(Func::Exit));
            g.cursor = Some(if fo.is(close) { (x + w - 9, by) } else { cursor });
            return;
        }
        let (st, hi) = (wp.theme.normal, wp.theme.bold);
        g.clear(st);
        g.text(0, 0, "Print: Control Printer", wp.strong());
        g.text(0, 2, "Current Job", hi);
        for (k, (l, v)) in cur.iter().enumerate() {
            g.text(0, 4 + k, l, st);
            g.text(13, 4 + k, &v.chars().take(g.cols.saturating_sub(14)).collect::<String>(), st);
        }
        g.text(0, 11, "Job List", hi);
        g.text(0, 12, JOB_HEAD, st);
        // (5.1 lists three jobs)
        let room = 3;
        let first = self.sel.saturating_sub(room - 1);
        for (k, j) in jobs.iter().enumerate().skip(first).take(room) {
            let row = 13 + k - first;
            g.text(0, row, &self.job_line(j, false).chars().take(g.cols).collect::<String>(), if k == self.sel { wp.theme.block } else { st });
            wp.hit(row, 0, g.cols, HitAction::Select(k));
        }
        g.text(0, 17, &format!("Additional Jobs Not Shown: {}", jobs.len().saturating_sub(room)), st);
        if let Some(m) = &wp.message {
            g.text(0, g.rows - 3, m, st);
        }
        let c = g.text_menu(0, g.rows - 1, "1 ~Cancel Job(s); 2 ~Rush Job; 3 ~Display Jobs; 4 ~Go (start printer); 5 ~Stop: ", st, hi);
        g.text(c, g.rows - 1, "0", wp.strong());
        g.cursor = Some((c, g.rows - 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>().join("\n")
    }

    fn typed(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    #[test]
    fn ranges_odd_even_and_descending() {
        // ten pages: the second five are numbered 1-5 again in chapter 2
        let nums: Vec<[u32; 4]> = (0..10).map(|k| [k % 5 + 1, k + 1, k / 5 + 1, 1]).collect();
        let sel = |f: &dyn Fn(&mut Multi)| {
            let mut m = Multi::default();
            f(&mut m);
            select(&m, &nums)
        };
        assert_eq!(sel(&|_| {}), (0..10).collect::<Vec<_>>());
        assert_eq!(sel(&|m| m.ranges[0] = "2,4-".into()), [1, 3, 4, 6, 8, 9]);
        assert_eq!(sel(&|m| m.ranges[0] = "-2".into()), [0, 1, 5, 6]);
        assert_eq!(sel(&|m| m.ranges[1] = "3-7".into()), [2, 3, 4, 5, 6]);
        assert_eq!(sel(&|m| m.ranges[2] = "2".into()), [5, 6, 7, 8, 9]);
        assert_eq!(sel(&|m| (m.ranges[2], m.ranges[0]) = ("2".into(), "1-2".into())), [5, 6]);
        assert_eq!(sel(&|m| m.ranges[3] = "2".into()), Vec::<usize>::new());
        assert_eq!(sel(&|m| m.odd_even = 1), [0, 2, 4, 5, 7, 9]);
        assert_eq!(sel(&|m| m.odd_even = 2), [1, 3, 6, 8]);
        assert_eq!(sel(&|m| (m.descending, m.ranges[1]) = (true, "1-3".into())), [2, 1, 0]);
        assert_eq!(sel(&|m| m.ranges[0] = "(all)".into()).len(), 10);
        // the answers to "Page(s):" of 5.1
        let m = parse_51("o2-9");
        assert_eq!((m.odd_even, m.ranges[0].as_str(), m.summary, m.only_summary), (1, "2-9", false, false));
        let m = parse_51("E");
        assert_eq!((m.odd_even, m.ranges[0].as_str()), (2, ""));
        let m = parse_51("s");
        assert!(m.summary && m.only_summary);
        let m = parse_51("s,3-4");
        assert!(m.summary && !m.only_summary && m.ranges[0] == "3-4");
        let m = parse_51("d");
        assert!(m.descending && !m.summary);
        assert_eq!(parse_51("all"), Multi::default());
        assert_eq!(parse_51("2,5-7").ranges[0], "2,5-7");
    }

    fn three_pages() -> Wp {
        let mut wp = Wp::new(80, 25);
        for k in 0..3 {
            for c in format!("Page {}", k + 1).chars() {
                wp.ed().insert_char(c);
            }
            if k < 2 {
                wp.input(Input::Func(Func::HardPage));
            }
        }
        wp
    }

    #[test]
    fn multiple_pages_of_the_document() {
        crate::dlg::set(false);
        let mut wp = three_pages();
        let (pages, nums) = numbered_pages(&mut wp);
        assert_eq!(pages.len(), 3);
        assert_eq!(nums.iter().map(|n| n[0]).collect::<Vec<_>>(), [1, 2, 3]);
        let text = |p: &Page| p.runs.iter().flat_map(|r| r.text.iter()).collect::<String>();
        // 5.1: "Page(s):" with o for the odd pages
        wp.input(Input::Func(Func::Print));
        typed(&mut wp, "5o");
        wp.input(Input::Func(Func::Enter));
        let m = wp.message.clone().unwrap_or_default();
        assert!(m.contains("Not printed") && m.contains("2 page(s)"), "{m}");
        // descending: the order of the pages that are sent
        let m = Multi { descending: true, ranges: ["2-".into(), String::new(), String::new(), String::new()], ..Default::default() };
        let order: Vec<String> = select(&m, &nums).iter().map(|&k| text(&pages[k])).collect();
        assert_eq!(order, ["Page 3", "Page 2"]);
        // the summary alone, and in front of the pages
        while wp.has_screens() {
            wp.input(Input::Func(Func::Cancel));
        }
        print_multi(&mut wp, &parse_51("s"));
        assert!(wp.message.clone().unwrap_or_default().contains("1 page(s)"), "{:?}", wp.message);
        print_multi(&mut wp, &parse_51("s1-2"));
        assert!(wp.message.clone().unwrap_or_default().contains("3 page(s)"), "{:?}", wp.message);
        print_multi(&mut wp, &parse_51("9"));
        assert_eq!(wp.message.as_deref(), Some("No pages in that range"));
    }

    #[test]
    fn multiple_pages_box_of_62() {
        crate::dlg::set(true);
        let mut wp = three_pages();
        wp.input(Input::Func(Func::Print));
        typed(&mut wp, "4");
        let s = screen(&wp);
        for it in ["Print Multiple Pages", "1. Page/Label Range:  (all)", "2. Secondary Page(s):", "3. Chapter(s):", "4. Volume(s):", "5. Odd/Even Pages  [Both]", "6. [ ] Document Summary", "7. [ ] Print as Booklet", "8. [ ] Descending Order (Last Page First)"] {
            assert!(s.contains(it), "{it}\n{s}");
        }
        typed(&mut wp, "12-");
        wp.input(Input::Func(Func::Enter));
        typed(&mut wp, "5568");
        let s = screen(&wp);
        assert!(s.contains("Range:  2-") && s.contains("[Even]") && s.contains("[X] Document Summary") && s.contains("[X] Descending"), "{s}");
        assert_eq!(MULTI.with(|m| m.borrow().clone()), Multi { ranges: ["2-".into(), String::new(), String::new(), String::new()], odd_even: 2, summary: true, descending: true, only_summary: false });
        // the focus (round 2.0.6 leftovers): on OK; Shift-Tab to 8, Space
        // unticks it, Tab Tab to Cancel and back to OK
        let bg = |wp: &Wp, w: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let s = screen(wp);
            let (r, line) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap();
            g.cells[r * g.cols + line[..line.find(w).unwrap()].chars().count()].bg
        };
        let sel = crate::dlg::SEL.bg;
        assert_eq!(bg(&wp, " OK "), sel);
        wp.input(Input::Func(Func::MarRel));
        assert_eq!(bg(&wp, "[X] Descending"), sel, "{}", screen(&wp));
        typed(&mut wp, " ");
        assert!(screen(&wp).contains("[ ] Descending"));
        typed(&mut wp, "8");
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Tab));
        assert!(bg(&wp, " Cancel ") == sel && bg(&wp, " OK ") != sel);
        wp.input(Input::Func(Func::Left));
        // OK: page 2 and the summary
        wp.input(Input::Func(Func::Enter));
        let m = wp.message.clone().unwrap_or_default();
        assert!(m.contains("Not printed") && m.contains("2 page(s)"), "{m}");
        assert!(!wp.has_screens());
        // Esc prints nothing
        wp.flash("");
        wp.input(Input::Func(Func::Print));
        typed(&mut wp, "4");
        wp.input(Input::Func(Func::Cancel));
        assert!(!wp.message.clone().unwrap_or_default().contains("page(s)"), "{:?}", wp.message);
        crate::dlg::set(false);
    }

    #[test]
    fn a_page_as_a_picture() {
        let mut wp = Wp::new(80, 25);
        for c in "Printed graphically.".chars() {
            wp.ed().insert_char(c);
        }
        let pages = crate::print::pages_of(&mut wp);
        assert!(!pages[0].runs.is_empty());
        let g = graphic_page(&pages[0], 60);
        assert!(g.runs.is_empty() && g.rules.is_empty() && g.images.len() == 1);
        assert_eq!((g.width, g.height, g.number), (pages[0].width, pages[0].height, 1));
        let im = g.images[0].img.as_ref().unwrap();
        assert_eq!((im.w, im.h), ((pages[0].width as f64 * 0.05).round() as usize, (pages[0].height as f64 * 0.05).round() as usize));
        // white paper with ink on it, nothing transparent, no shadow at the edges
        assert!(im.px.iter().all(|p| p >> 24 == 0xFF));
        assert!(im.px.iter().any(|p| p & 0xFFFFFF != 0xFFFFFF), "no text was painted");
        assert_eq!(im.px[im.w * im.h - 1] & 0xFFFFFF, 0xFFFFFF);
        // the job asks page by page
        assert!(matches!(job_page(&pages[0]), std::borrow::Cow::Borrowed(_)));
        set_job(60, true);
        assert_eq!(job_page(&pages[0]).images.len(), 1);
        set_job(0, true);
        assert_eq!((graphic_dpi(1), graphic_dpi(2), graphic_dpi(3)), (150, 200, 300));
        // the PDF writer (the printing of Linux) takes the picture
        let pdf = crate::pdfw::write(&[g], "t");
        assert!(pdf.starts_with(b"%PDF-") && pdf.windows(6).any(|w| w == b"/Image"));
    }

    #[test]
    fn copies_page_after_page() {
        let pages: Vec<Page> = (1..=3).map(|k| Page { number: k, width: 10200, height: 13200, ..Default::default() }).collect();
        let n = |v: Vec<Page>| v.iter().map(|p| p.number).collect::<Vec<_>>();
        assert_eq!(n(uncollated(pages.clone(), 2, false)), [1, 1, 2, 2, 3, 3]);
        // both sides: sheet after sheet, the odd last page with an empty back
        assert_eq!(n(uncollated(pages.clone(), 2, true)), [1, 2, 1, 2, 3, 3, 3, 3]);
        assert_eq!(n(uncollated(pages, 1, true)), [1, 2, 3]);
    }

    #[test]
    fn queue_texts() {
        let jobs = lpstat_jobs("Laser-12   someone   2048   Mon 01 Jan 2024 10:00:00\nMy-Laser-13 other 512 Tue\n\nbad line\n");
        assert_eq!(jobs.len(), 2);
        assert_eq!((jobs[0].id, jobs[0].owner.as_str(), jobs[0].size, jobs[0].active), (12, "someone", 2048, true));
        assert_eq!((jobs[1].id, jobs[1].status.as_str()), (13, "Waiting"));
        assert_eq!(cups_control("Laser", 12, Ctl::Cancel), ("cancel", vec!["Laser-12".to_string()]));
        assert_eq!(cups_control("Laser", 12, Ctl::Stop).1, ["-i", "Laser-12", "-H", "hold"]);
        assert_eq!(cups_control("Laser", 12, Ctl::Go).1, ["-i", "Laser-12", "-H", "resume"]);
        assert_eq!(status_words(0, ""), "Waiting");
        assert_eq!(status_words(0x11, ""), "Stopped, Printing");
        assert_eq!(status_words(0x10, " Toner low "), "Toner low");
        let (cmd, args) = properties_command("Laser 1");
        if cfg!(windows) {
            assert_eq!((cmd, args), ("rundll32.exe", vec!["printui.dll,PrintUIEntry".to_string(), "/e".into(), "/n".into(), "Laser 1".into()]));
        } else {
            assert!(!args.is_empty());
        }
    }

    /// Control Printer in a test: an empty queue, read from nobody; Rush
    /// Job says why it cannot be.
    #[test]
    fn control_printer_screens() {
        let before = QUEUE_CALLS.load(Relaxed);
        for six in [false, true] {
            crate::dlg::set(six);
            let mut wp = Wp::new(80, 25);
            wp.input(Input::Func(Func::Print));
            typed(&mut wp, if six { "6" } else { "4" });
            let s = screen(&wp);
            assert!(s.contains("Control Printer") && s.contains("Current Job") && s.contains("No print jobs"), "{s}");
            assert!(s.contains("Job Number:  None") && s.contains("print queue)"), "{s}");
            if six {
                assert!(s.contains("C Cancel Job") && s.contains("R Rush Job") && s.contains("S Stop") && s.contains("G Go"), "{s}");
            } else {
                assert!(s.contains("1 Cancel Job(s); 2 Rush Job; 3 Display Jobs; 4 Go (start printer); 5 Stop: 0"), "{s}");
                assert!(s.contains("Additional Jobs Not Shown: 0"), "{s}");
            }
            typed(&mut wp, "r");
            assert!(wp.message.clone().unwrap_or_default().starts_with("Rush Job is not possible"), "{:?}", wp.message);
            for k in ["c", "g", "s"] {
                typed(&mut wp, k);
                assert_eq!(wp.message.as_deref(), Some("No print jobs"), "{k}");
            }
            typed(&mut wp, "d*a");
            assert!(wp.has_screens());
            wp.input(Input::Func(Func::Exit));
        }
        crate::dlg::set(false);
        assert_eq!(QUEUE_CALLS.load(Relaxed), before, "the queue of the system was asked");
    }

    /// The job list with jobs in it (as the system would report them).
    #[test]
    fn control_printer_job_list() {
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let mut cp = ControlPrinter::new(&wp);
        cp.seen.set(CHANGES.with(|c| c.get()));
        *cp.jobs.borrow_mut() = (1..=5).map(|k| Job { id: 10 + k, doc: format!("letter{k}.docx"), owner: "me".into(), status: if k == 2 { "Printing".into() } else { "Waiting".into() }, pages: 4, printed: 1, active: k == 2, ..Default::default() }).collect();
        let mut g = Grid::new(80, 25, wp.theme.normal);
        cp.draw(&wp, &mut g);
        let s: String = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>().join("\n");
        assert!(s.contains("Job Number:  12") && s.contains("Status:      Printing") && s.contains("Page Number: 1 of 4"), "{s}");
        assert!(s.contains(" 11   letter1.docx") && s.contains("Additional Jobs Not Shown: 2"), "{s}");
        // marks: Cancel takes the marked jobs, else the highlighted one
        assert_eq!(cp.targets(), [11]);
        cp.input(&mut wp, &Input::Func(Func::Down));
        cp.input(&mut wp, &Input::Char('*'));
        cp.input(&mut wp, &Input::Func(Func::Down));
        cp.input(&mut wp, &Input::Char('*'));
        assert_eq!(cp.targets(), [12, 13]);
        cp.input(&mut wp, &Input::Char('a'));
        assert_eq!(cp.targets().len(), 5);
        cp.input(&mut wp, &Input::Char('a'));
        assert_eq!(cp.targets(), [13]);
        // Cancel asks first; the answer goes to the gate, which refuses in a test
        let before = QUEUE_CALLS.load(Relaxed);
        assert!(matches!(cp.input(&mut wp, &Input::Char('1')), Outcome::Push(_)));
        control_jobs(&mut wp, "No Such Printer", &[13], Ctl::Cancel);
        assert!(wp.message.clone().unwrap_or_default().starts_with("ERROR: the print queue is not touched"), "{:?}", wp.message);
        assert_eq!(QUEUE_CALLS.load(Relaxed), before);
    }

    #[test]
    fn output_options_and_properties() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let before = DIALOG_CALLS.load(Relaxed);
        // 6.x: U Output Options: Sort, Group, the system's dialog
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.input(Input::Func(Func::Print));
        let s = screen(&wp);
        assert!(s.contains("[ ] Print Job Graphically") && s.contains("Output Options..."), "{s}");
        typed(&mut wp, "j");
        assert!(wp.settings.print_graphically && screen(&wp).contains("[X] Print Job Graphically"));
        typed(&mut wp, "u");
        let s = screen(&wp);
        assert!(s.contains("Output Options") && s.contains("1. (*) Sort") && s.contains("2. ( ) Group") && s.contains("3. Output Bins") && s.contains("4. Offset Jogger") && s.contains("5. Printer Properties..."), "{s}");
        typed(&mut wp, "g");
        assert!(!wp.settings.print_collate && screen(&wp).contains("2. (*) Group"));
        for k in ["o", "j", "p"] {
            wp.flash("");
            typed(&mut wp, k);
            assert!(wp.message.clone().unwrap_or_default().starts_with("* Printer Properties not opened"), "{k}: {:?}", wp.message);
        }
        let t = wp.settings.text();
        assert!(t.contains("print_graphically=yes\n") && t.contains("print_collate=no\n"), "{t}");
        let r = crate::settings::Settings::parse(&t);
        assert!(r.print_graphically && !r.print_collate);
        wp.input(Input::Func(Func::Exit));
        // three copies page after page: one job of three pages
        wp.print_copies = 3;
        wp.settings.copies_by_printer = false;
        wp.settings.print_graphically = false;
        for c in "x".chars() {
            wp.ed().insert_char(c);
        }
        // (1 marks Full Document, Enter is the Print button)
        typed(&mut wp, "1");
        wp.input(Input::Func(Func::Enter));
        let m = wp.message.clone().unwrap_or_default();
        assert!(m.contains("Not printed") && m.contains("3 page(s)"), "{m}");
        // 5.1: J, L and R among the options, hidden with the extras
        while wp.has_screens() {
            wp.input(Input::Func(Func::Cancel));
        }
        wp.settings.interface = "51".into();
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        wp.input(Input::Func(Func::Print));
        let s = screen(&wp);
        assert!(s.contains("J - Print Job Graphically") && s.contains("L - Collate Copies") && s.contains("R - Printer Properties"), "{s}");
        typed(&mut wp, "l");
        assert!(wp.settings.print_collate);
        wp.flash("");
        typed(&mut wp, "r");
        assert!(wp.message.clone().unwrap_or_default().starts_with("* Printer Properties not opened"), "{:?}", wp.message);
        wp.settings.show_extras = false;
        crate::dlg::set_extras(false);
        wp.flash("");
        let s = screen(&wp);
        assert!(!s.contains("Graphically") && !s.contains("Collate") && !s.contains("Printer Properties"), "{s}");
        wp.flash("");
        typed(&mut wp, "r");
        assert!(!wp.message.clone().unwrap_or_default().contains("Properties"), "{:?}", wp.message);
        crate::dlg::set_extras(true);
        assert_eq!(DIALOG_CALLS.load(Relaxed), before, "a system dialog was opened");
    }
}
