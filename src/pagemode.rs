//! Page Mode (6.x): the edit screen shows the document as its pages — the
//! real fonts, the paper white on a gray desk — and every key works as on
//! the text screen.
//!
//! How the screen is composed: the text grid is drawn as always (menu bar,
//! status line, menus, prompts, dialog boxes, Reveal Codes), but the rows
//! of the document window are filled with marker cells instead of text.
//! After the grid has been turned into pixels, `paint` draws the pages
//! over exactly those cells that still carry the marker, so whatever a
//! menu or a dialog box drew on top of the document stays on top.
//!
//! The cursor stays an element index.  Where it is on the page comes from
//! the layout (line, page, position in the line) and from the page's runs
//! (`Run::els`: the element behind every printed character), so the caret
//! follows the index and never the other way round.

use crate::doc::*;
use crate::editor::Editor;
use crate::grid::{Grid, Rgb, Style};
use crate::layout::{Line, LineEnd};
use crate::page::{NO_EL, Page};
use crate::ui::Wp;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};

static GEN: AtomicU64 = AtomicU64::new(1);

/// A number for a fresh layout (see `Editor::layout_gen`).
pub fn next_gen() -> u64 {
    GEN.fetch_add(1, Ordering::Relaxed)
}

thread_local! {
    /// The pages (first, last; 1-based) the next `build_pages` is to fill.
    static RANGE: std::cell::Cell<Option<(u32, u32)>> = const { std::cell::Cell::new(None) };
}

/// `page::build_pages`: the pages wanted, once (text nested in the pages —
/// headers, notes — is built by the same function and is wanted whole).
pub fn take_range() -> Option<(u32, u32)> {
    RANGE.with(|r| r.take())
}

/// Pages built from the document with its styles written out: make
/// `Run::els` point into the document again.
pub fn remap_flat(doc: &Document, pages: &mut [Page]) {
    if pages.iter().all(|p| p.runs.iter().all(|r| r.els.is_empty())) {
        return;
    }
    let Some(v) = crate::styles::virtual_stream(doc) else { return };
    // flat index → virtual index (the flat document has no style codes)
    let keep: Vec<usize> =
        v.doc.els.iter().enumerate().filter(|(_, e)| !matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_)))).map(|x| x.0).collect();
    for p in pages {
        for r in &mut p.runs {
            for e in &mut r.els {
                if *e != NO_EL {
                    *e = keep.get(*e as usize).filter(|&&vi| v.real.get(vi) == Some(&true)).and_then(|&vi| v.src.get(vi)).map_or(NO_EL, |&d| d as u32);
                }
            }
        }
    }
}

// ------------------------------------------------------------ the switch

/// Is Page Mode or Graphics Mode chosen (Ctrl-F3; View menu)?
pub fn on(wp: &Wp) -> bool {
    matches!(wp.settings.screen_view.as_str(), "page" | "graphics")
}

/// Graphics Mode (6.x): the same real fonts, but the text only — no
/// paper edges, margins, headers, footers or footnotes; the text areas
/// of the pages stand below each other with a line where a page ends.
pub fn galley(wp: &Wp) -> bool {
    wp.settings.screen_view == "graphics"
}

/// Is the document window drawn as pages right now?  A split screen and
/// tiled windows show text.
pub fn active(wp: &Wp) -> bool {
    on(wp) && wp.split.is_none() && wp.tiles().is_none()
}

/// Choose the edit screen: "text", "page" or "graphics".
pub fn set_view(wp: &mut Wp, view: &str) {
    let v = if matches!(view, "page" | "graphics") { view } else { "text" }.to_string();
    crate::setup::change(wp, |s| s.screen_view = v);
    wp.after_edit();
}

pub fn view_text(wp: &mut Wp) {
    set_view(wp, "text");
}

pub fn view_page(wp: &mut Wp) {
    set_view(wp, "page");
}

pub fn view_graphics(wp: &mut Wp) {
    set_view(wp, "graphics");
}

/// The View menu marks the mode in use (and the bars that are shown).
pub fn menu_mark(wp: &Wp, label: &str) -> bool {
    match label {
        "~Text Mode" => !on(wp),
        "Page ~Mode" => on(wp) && !galley(wp),
        "~Graphics Mode" => galley(wp),
        "~Outline Bar" => wp.settings.outline_bar,
        _ => false,
    }
}

/// The choices the modes of 6.x add to Ctrl-F3 (after the three of 5.1):
/// the other two modes, and Zoom while the pages are drawn.  The way
/// back to Text Mode comes first, so it is never cut off.
pub fn screen_items(wp: &Wp) -> Vec<&'static str> {
    match (on(wp), galley(wp)) {
        (false, _) => vec!["~Page Mode", "~Graphics Mode"],
        (true, false) => vec!["~Text Mode", "~Zoom", "~Graphics Mode"],
        (true, true) => vec!["~Text Mode", "~Zoom", "~Page Mode"],
    }
}

/// Ctrl-F3, choice `k` of `screen_items`.
pub fn screen_pick(wp: &mut Wp, k: usize) -> Option<Box<dyn crate::ui::Screen>> {
    match screen_items(wp).get(k).copied() {
        Some("~Zoom") => {}
        Some(it) => {
            set_view(wp, if it == "~Text Mode" { "text" } else if it == "~Page Mode" { "page" } else { "graphics" });
            return None;
        }
        None => return None,
    }
    let cur = wp.settings.page_zoom.to_string();
    Some(crate::screens::Prompt::new("Zoom in percent (0 = page width):", &cur, |wp, s| {
        if let Some(n) = s.and_then(|s| s.trim().trim_end_matches('%').parse::<u32>().ok()) {
            set_zoom(wp, n);
        }
        None
    }) as Box<dyn crate::ui::Screen>)
}

const STEPS: [u32; 8] = [50, 75, 100, 125, 150, 200, 300, 400];

pub fn set_zoom(wp: &mut Wp, pct: u32) {
    let z = if pct == 0 { 0 } else { pct.clamp(25, 400) };
    crate::setup::change(wp, |s| s.page_zoom = z);
    wp.flash(&if z == 0 { "Zoom: page width".to_string() } else { format!("Zoom: {z}%") });
}

/// Ctrl+wheel, Ctrl+=, Ctrl+-: the next zoom step; 0 = page width.
pub fn zoom(wp: &mut Wp, delta: i32) {
    let cur = VIEW.with(|v| (v.borrow().geo.scale * 1200.0 / 96.0 * 100.0).round() as u32);
    let cur = if wp.settings.page_zoom > 0 { wp.settings.page_zoom } else { cur.max(1) };
    let z = match delta {
        0 => 0,
        d if d > 0 => STEPS.iter().copied().find(|&s| s > cur).unwrap_or(400),
        _ => STEPS.iter().rev().copied().find(|&s| s < cur).unwrap_or(50),
    };
    set_zoom(wp, z);
}

// ------------------------------------------------------- the marker cells

const DESK: u32 = 0x70_7070;
const PAPER_EDGE: i32 = 12;
const GAP: i32 = 14;
const BLOCK: u32 = 0xA6_C8FF;
/// Graphics Mode: white to the left and right of the text (pixels), the
/// room a page break takes (pixels), what is shown above and below the
/// lines of a page (WPU), and the largest automatic zoom.
const GALLEY_PAD: i32 = 10;
const BREAK_H: i32 = 11;
const BAND_PAD: i32 = 40;
const GALLEY_MAX: f64 = 2.0 * 96.0 / 1200.0;
const BREAK_LINE: u32 = 0x60_6060;
/// Width of the highlight that stands for a blocked hard return (WPU).
const RETURN_W: i32 = 70;

/// Background of a grid cell the pages are painted over.
pub const MARK: Rgb = Rgb(0x0100_0000 | DESK);

/// Fill the document window's rows with marker cells (instead of text).
/// Returns the grid cursor: none, the caret is drawn by `paint`.
pub fn mark(g: &mut Grid, top: usize, rows: usize) -> Option<(usize, usize)> {
    let st = Style::new(MARK, MARK);
    for r in top..(top + rows).min(g.rows) {
        g.fill_row(r, 0, g.cols, ' ', st);
    }
    None
}

// ------------------------------------------------------------ the index map

/// Where the cursor is on paper: page (0-based), x, top and height in WPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Pos {
    pub page: usize,
    pub x: i32,
    pub y: i32,
    pub h: i32,
}

/// A printed character of the document text.
#[derive(Clone, Copy)]
struct Glyph {
    el: u32,
    x: i32,
    w: i32,
    /// base line
    base: i32,
    /// font size as a height in WPU
    em: i32,
    /// in the line's own size, on its base line
    plain: bool,
}

/// One page's characters by element, and how far its lines were moved
/// down from where the layout has them (Center Page, Advance).
struct PageIx {
    glyphs: Vec<Glyph>,
    first_line: usize,
    shift: Vec<i32>,
}

impl PageIx {
    fn shift_of(&self, li: usize) -> i32 {
        li.checked_sub(self.first_line).and_then(|k| self.shift.get(k)).copied().unwrap_or(0)
    }
}

fn line_glyphs<'a>(gl: &'a [Glyph], l: &Line) -> &'a [Glyph] {
    let a = gl.partition_point(|g| (g.el as usize) < l.start);
    let b = gl.partition_point(|g| (g.el as usize) < l.end);
    &gl[a..b.max(a)]
}

/// x of the cursor before element `idx` of line `l`: the character's own
/// place if it has one, else the layout's place moved as far as the next
/// (or the previous) character was moved by justification.
fn line_x(gl: &[Glyph], l: &Line, idx: usize) -> i32 {
    let lx = l.caret_of(idx).1;
    let k = gl.partition_point(|g| (g.el as usize) < idx);
    if let Some(g) = gl.get(k) {
        return if g.el as usize == idx { g.x } else { lx + g.x - l.caret_of(g.el as usize).1 };
    }
    match k.checked_sub(1).and_then(|k| gl.get(k)) {
        Some(p) => lx + p.x + p.w - l.caret_of(p.el as usize + 1).1,
        None => lx,
    }
}

/// The last cursor position that belongs to the line.
fn last_idx(l: &Line) -> usize {
    if matches!(l.term, LineEnd::Eof | LineEnd::Cell) {
        l.end
    } else {
        l.end.saturating_sub(1).max(l.start)
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Geo {
    /// the document window in window pixels
    y0: i32,
    w: i32,
    h: i32,
    /// pixels per WPU (0 = nothing painted yet)
    scale: f64,
    /// the text cells (for a pointer given as a cell only)
    cell: (usize, usize, usize, usize),
}

#[derive(Default)]
struct View {
    /// `Editor::layout_gen` the pages were built from (0 = none)
    built: u64,
    /// All the pages, but only pages `have.0..=have.1` (1-based) with
    /// their text: a long document is not built whole after every key.
    pages: Vec<Page>,
    have: (u32, u32),
    /// per page: lines `a..b` of the layout
    page_lines: Vec<(usize, usize)>,
    ix: Vec<Option<PageIx>>,
    /// top of the view on the desk, pixels; the same to the right
    scroll: i32,
    sx: i32,
    /// what the view last followed the caret for
    followed: (u64, usize, i32, i32, u64),
    /// desk position of every page (pixels, before scrolling)
    tops: Vec<i32>,
    lefts: Vec<i32>,
    geo: Geo,
    layer: Vec<u32>,
    layer_key: (u64, (u32, u32), i32, i32, u64, i32, i32, Option<(usize, usize)>, Option<(usize, usize, i32, i32)>),
    /// Table Edit: the cells shown as selected (`tblcells::shown_on_paper`)
    cells: Option<(usize, usize, i32, i32)>,
    pointer: Option<(f64, f64)>,
    /// the caret as last painted
    caret: Pos,
    /// how often pages were built / the window was rasterised (tests)
    builds: u64,
    renders: u64,
    /// Graphics Mode: only the text area of every page is shown.
    galley: bool,
    /// … per page: the part of the desk it takes (pixels, top and bottom)
    bands: Vec<(i32, i32)>,
    /// The document with its endnotes behind it and its layout, as the
    /// pages at the end were last built from them, and the
    /// `Editor::layout_gen` they belong to (`build`).
    printed: Option<(u64, Document, crate::layout::Layout)>,
}

#[cfg(test)]
thread_local! {
    /// Under test: is `printed_from` compared with the whole layout; how often it was the way.
    pub static PRINTED_CHECK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    pub static PRINTED_QUICK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The layout of `now`, the document with its endnotes behind it, made
/// from the layout `l` of `was`, the same of the document before one edit
/// of simple elements in its text (the caller knows that nothing else
/// changed): where the two texts differ in one piece of simple elements.
/// None: not this way.
fn printed_from(was: &Document, l: crate::layout::Layout, now: &Document, m: &dyn crate::layout::Metrics) -> Option<crate::layout::Layout> {
    use crate::layout::{simple_el, Splice};
    let (a, b) = (&was.els, &now.els);
    let at = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let same_end = a[at..].iter().rev().zip(b[at..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (removed, inserted) = (a.len() - at - same_end, b.len() - at - same_end);
    if !a[at..at + removed].iter().chain(&b[at..at + inserted]).all(simple_el) {
        return None;
    }
    let removed_codes = a[at..at + removed].iter().filter(|e| !e.is_char()).count();
    let quick = crate::layout::relayout_edit(now, m, l, Splice { at, removed, removed_codes, inserted })?;
    // (under test: the layout of the whole document)
    #[cfg(test)]
    {
        PRINTED_QUICK.with(|c| c.set(c.get() + 1));
        if PRINTED_CHECK.with(|c| c.get()) {
            if let Some(d) = crate::layout::differ(&quick, &crate::layout::layout(now, m)) {
                panic!("Page Mode: the layout of the document with its endnotes, made from the one before, differs from the whole layout: {d}");
            }
        }
    }
    Some(quick)
}

thread_local! {
    static VIEW: RefCell<View> = RefCell::new(View::default());
}

const SIZED: [Attr; 7] = [Attr::ExtraLarge, Attr::VeryLarge, Attr::Large, Attr::Small, Attr::Fine, Attr::Superscript, Attr::Subscript];

impl View {
    /// Build the pages if the document was laid out anew since: the page
    /// of the cursor and its neighbours.
    fn ensure(&mut self, e: &Editor) {
        if self.built == e.layout_gen && !self.pages.is_empty() {
            return;
        }
        let lay = &e.layout;
        let cp = lay.lines.get(lay.line_of(e.cursor)).map_or(1, |l| l.page);
        self.build(e, cp.saturating_sub(1), cp + 1);
        self.built = e.layout_gen;
        let n = self.pages.len().max(lay.pages as usize);
        self.page_lines = vec![(usize::MAX, 0); n];
        for (li, l) in e.layout.lines.iter().enumerate() {
            let p = (l.page as usize).saturating_sub(1);
            if let Some(r) = self.page_lines.get_mut(p) {
                r.0 = r.0.min(li);
                r.1 = r.1.max(li + 1);
            }
        }
        for r in &mut self.page_lines {
            if r.0 == usize::MAX {
                *r = (0, 0);
            }
        }
    }

    /// Fill pages `lo..=hi` (1-based) with their text.
    fn build(&mut self, e: &Editor, lo: u32, hi: u32) {
        let (m, lay) = (e.metrics(), &e.layout);
        let (lo, hi) = (lo.max(1), hi.max(lo.max(1)));
        // (a collapsed outline is collapsed on the pages of the screen too)
        let _folded = e.outline.scope(&e.doc, e.cursor);
        // endnotes print behind the last page (after every element of the
        // document): laid out only when the end is wanted
        let pd = if hi >= lay.pages { crate::page::print_document_at_end(&e.doc, lay) } else { None };
        self.pages = match pd {
            Some(pd) => {
                // (of this layout already, or of the one before it and
                // one edit of simple elements since: from that layout)
                let before = self.printed.take().filter(|x| x.0 == e.layout_gen || e.layout_from == Some(x.0));
                let l = match before.and_then(|(_, was, l)| printed_from(&was, l, &pd, m)) {
                    Some(l) => l,
                    None => crate::layout::layout(&pd, m),
                };
                self.have = (lo, u32::MAX);
                RANGE.with(|r| r.set(Some(self.have)));
                let pages = crate::page::build_pages(&pd, &l, m);
                self.printed = Some((e.layout_gen, pd, l));
                pages
            }
            None => {
                self.printed = None;
                self.have = (lo, hi);
                RANGE.with(|r| r.set(Some(self.have)));
                crate::page::build_pages(&e.doc, lay, m)
            }
        };
        // nobody took the range: everything was built
        if RANGE.with(|r| r.take()).is_some() {
            self.have = (1, u32::MAX);
        }
        self.builds += 1;
        self.ix = (0..self.pages.len()).map(|_| None).collect();
    }

    /// Pages `a..=b` (0-based) are needed with their text.
    fn want(&mut self, e: &Editor, a: usize, b: usize) {
        let (a, b) = (a as u32 + 1, b as u32 + 1);
        if a < self.have.0 || b > self.have.1 {
            self.build(e, a.saturating_sub(1), b + 1);
        }
    }

    fn index(&mut self, e: &Editor, pg: usize) -> &PageIx {
        self.want(e, pg, pg);
        if pg >= self.ix.len() {
            self.ix.resize_with(pg + 1, || None);
        }
        if self.ix[pg].is_none() {
            let n = e.doc.els.len();
            let mut gl: Vec<Glyph> = vec![];
            for r in &self.pages[pg].runs {
                if r.els.is_empty() {
                    continue;
                }
                let plain = !SIZED.iter().any(|a| r.attrs.has(*a));
                let em = (r.size_cpt / 6) as i32;
                let mut x = r.x;
                for (j, &el) in r.els.iter().enumerate() {
                    let w = r.adv.get(j).copied().unwrap_or(0);
                    if el != NO_EL && (el as usize) < n {
                        gl.push(Glyph { el, x, w, base: r.y, em, plain });
                    }
                    x += w;
                }
            }
            gl.sort_by_key(|g| (g.el, g.x));
            // a code printed as several characters (a note number): one place
            gl.dedup_by(|b, a| {
                if a.el == b.el {
                    a.w = (b.x + b.w - a.x).max(a.w);
                }
                a.el == b.el
            });
            let (a, b) = self.page_lines.get(pg).copied().unwrap_or((0, 0));
            let lines = &e.layout.lines;
            let mut shift: Vec<Option<i32>> = (a..b)
                .map(|li| {
                    let l = &lines[li];
                    if l.page as usize != pg + 1 || l.end > n || crate::gfx::line_has_char_box(&e.doc, l) {
                        return None;
                    }
                    line_glyphs(&gl, l).iter().find(|g| g.plain).map(|g| g.base - (l.y + g.em * 4 / 5))
                })
                .collect();
            // lines without text: as the line before (else the next one)
            let mut last = shift.iter().flatten().next().copied().unwrap_or(0);
            for s in shift.iter_mut() {
                last = s.unwrap_or(last);
                *s = Some(last);
            }
            self.ix[pg] = Some(PageIx { glyphs: gl, first_line: a, shift: shift.into_iter().flatten().collect() });
        }
        self.ix[pg].as_ref().unwrap()
    }

    fn pos(&mut self, e: &Editor, idx: usize) -> Pos {
        let lay = &e.layout;
        if lay.lines.is_empty() || self.pages.is_empty() {
            return Pos { h: 200, ..Pos::default() };
        }
        let li = lay.line_of(idx);
        let l = &lay.lines[li];
        let pg = (l.page as usize).saturating_sub(1).min(self.pages.len() - 1);
        // Pages not built from this very layout (styles written out, a
        // binding width, delayed codes) may break a page elsewhere: the
        // caret goes where the character at the cursor was printed.
        if matches!(e.doc.els.get(idx), Some(El::Ch(c)) if *c != ' ') && !line_glyphs(&self.index(e, pg).glyphs, l).iter().any(|g| g.el as usize == idx) {
            for q in [pg + 1, pg.wrapping_sub(1)] {
                if q < self.pages.len() && q as u32 + 1 >= self.have.0 && q as u32 + 1 <= self.have.1 {
                    let gl = &self.index(e, q).glyphs;
                    if let Ok(k) = gl.binary_search_by_key(&(idx as u32), |g| g.el) {
                        return Pos { page: q, x: gl[k].x, y: gl[k].base - gl[k].em * 4 / 5, h: gl[k].em.max(20) };
                    }
                }
            }
        }
        let ix = self.index(e, pg);
        let gl = line_glyphs(&ix.glyphs, l);
        let x = line_x(gl, l, idx);
        // as tall as the character at the cursor, else the one before it
        let k = gl.partition_point(|g| (g.el as usize) < idx);
        let at = gl.get(k).filter(|g| g.el as usize == idx);
        let g = at.or_else(|| k.checked_sub(1).and_then(|k| gl.get(k))).or_else(|| gl.get(k));
        let (y, h) = match g {
            Some(g) => (g.base - g.em * 4 / 5, g.em),
            None => (l.y + ix.shift_of(li), l.height),
        };
        Pos { page: pg, x, y, h: h.max(20) }
    }

    /// The cursor position nearest to a point of page `pg` (WPU).
    fn index_at(&mut self, e: &Editor, pg: usize, x: i32, y: i32) -> Option<usize> {
        if pg >= self.pages.len() {
            return None;
        }
        let (a, b) = self.page_lines.get(pg).copied().unwrap_or((0, 0));
        let lines = &e.layout.lines;
        let ix = self.index(e, pg);
        let mut best: Option<((i32, i32), usize)> = None;
        for li in a..b.min(lines.len()) {
            let l = &lines[li];
            if l.page as usize != pg + 1 {
                continue;
            }
            let top = l.y + ix.shift_of(li);
            let dy = if y < top { top - y } else if y >= top + l.height { y - (top + l.height) + 1 } else { 0 };
            let gl = line_glyphs(&ix.glyphs, l);
            let (p, q) = (line_x(gl, l, l.start), line_x(gl, l, last_idx(l)));
            let (x0, x1) = (p.min(q), p.max(q));
            let dx = if x < x0 { x0 - x } else if x > x1 { x - x1 } else { 0 };
            if best.map_or(true, |b| (dy, dx) < b.0) {
                best = Some(((dy, dx), li));
            }
        }
        let l = &lines[best?.1];
        let gl = line_glyphs(&ix.glyphs, l);
        let (mut bi, mut bd) = (l.start, i32::MAX);
        for idx in l.start..=last_idx(l) {
            let d = (line_x(gl, l, idx) - x).abs();
            // of several places at the same spot (codes) the last one
            if d <= bd {
                bd = d;
                bi = idx;
            }
        }
        Some(bi.min(e.doc.els.len()))
    }

    /// The highlight of block `s..t` on page `pg`: rectangles (x, y, w, h).
    fn block_on_page(&mut self, e: &Editor, pg: usize, s: usize, t: usize) -> Vec<(i32, i32, i32, i32)> {
        let mut v = vec![];
        if pg >= self.pages.len() {
            return v;
        }
        let (a, b) = self.page_lines.get(pg).copied().unwrap_or((0, 0));
        let lines = &e.layout.lines;
        let ix = self.index(e, pg);
        for li in a..b.min(lines.len()) {
            let l = &lines[li];
            if l.page as usize != pg + 1 || l.end <= s || l.start >= t {
                continue;
            }
            let gl = line_glyphs(&ix.glyphs, l);
            let xs = line_x(gl, l, s.max(l.start));
            let xe = if t < l.end {
                line_x(gl, l, t)
            } else if matches!(l.term, LineEnd::Soft | LineEnd::Eof | LineEnd::Cell) {
                line_x(gl, l, l.end)
            } else {
                // the return at the end of the line is part of the block
                line_x(gl, l, l.end - 1) + RETURN_W
            };
            let (x0, x1) = (xs.min(xe), xs.max(xe));
            if x1 > x0 {
                v.push((x0, l.y + ix.shift_of(li), x1 - x0, l.height));
            }
        }
        v
    }

    /// What is marked on page `pg`: the cells of Table Edit, else the block.
    fn marked_on_page(&mut self, e: &Editor, pg: usize, block: Option<(usize, usize)>) -> Vec<(i32, i32, i32, i32)> {
        let Some((s, t, x0, x1)) = self.cells else {
            return block.map_or(vec![], |(s, t)| self.block_on_page(e, pg, s, t));
        };
        if pg >= self.pages.len() {
            return vec![];
        }
        let (a, b) = self.page_lines.get(pg).copied().unwrap_or((0, 0));
        let ix = self.index(e, pg);
        let lines = &e.layout.lines;
        let span = (a..b.min(lines.len()))
            .filter(|&li| lines[li].page as usize == pg + 1 && lines[li].start >= s && lines[li].start < t)
            .map(|li| (lines[li].y + ix.shift_of(li), lines[li].height))
            .fold(None, |m: Option<(i32, i32)>, (y, h)| Some(m.map_or((y, y + h), |m| (m.0.min(y), m.1.max(y + h)))));
        span.map_or(vec![], |(y0, y1)| vec![(x0, y0, x1 - x0, y1 - y0)])
    }

    /// Scale and page positions for a window of `rw`×`rh` pixels, and the
    /// view moved so that the caret is in it.  Returns the caret.
    /// Graphics Mode: the text area of page `pg` on paper — top and bottom
    /// in WPU (its lines, table borders and boxes).  A page whose text is
    /// not built yet: as the layout has its lines.
    fn body(&mut self, e: &Editor, pg: usize) -> (i32, i32) {
        let lay = &e.layout;
        let (a, b) = self.page_lines.get(pg).copied().unwrap_or((0, 0));
        let built = pg < self.pages.len() && pg as u32 + 1 >= self.have.0 && pg as u32 + 1 <= self.have.1;
        let (mut y0, mut y1) = (i32::MAX, i32::MIN);
        let mut shift = 0;
        for li in a..b.min(lay.lines.len()) {
            let l = &lay.lines[li];
            if l.page as usize != pg + 1 {
                continue;
            }
            if built {
                shift = self.index(e, pg).shift_of(li);
            }
            y0 = y0.min(l.y + shift);
            y1 = y1.max(l.y + shift + l.height);
        }
        if y0 > y1 {
            return (e.doc.init.top, e.doc.init.top + 200);
        }
        for (v, row) in lay.vrows.iter().enumerate() {
            if matches!(row, crate::layout::VRow::Border { .. }) && lay.vrow_page.get(v) == Some(&(pg as u32 + 1)) {
                if let Some(&y) = lay.vrow_y.get(v) {
                    y0 = y0.min(y + shift);
                    y1 = y1.max(y + shift);
                }
            }
        }
        for bx in lay.boxes.iter().filter(|bx| bx.page as usize == pg + 1) {
            y0 = y0.min(bx.y + shift);
            y1 = y1.max(bx.y + bx.h + bx.cap_h + shift);
        }
        ((y0 - BAND_PAD).max(0), y1 + BAND_PAD)
    }

    /// Graphics Mode: where every page's text area stands on the desk.
    /// Returns the height of it all.
    fn stack(&mut self, e: &Editor, scale: f64, x0: i32) -> i32 {
        self.tops.clear();
        self.lefts.clear();
        self.bands.clear();
        let mut y = 0;
        for pg in 0..self.pages.len() {
            let (a, b) = self.body(e, pg);
            let h = (((b - a) as f64 * scale).ceil() as i32).max(1);
            self.bands.push((y, y + h));
            self.tops.push(y - (a as f64 * scale).round() as i32);
            self.lefts.push(GALLEY_PAD - (x0 as f64 * scale).round() as i32);
            y += h + BREAK_H;
        }
        (y - BREAK_H).max(1)
    }

    /// Graphics Mode: scale, the places of the text areas, and the view
    /// moved so that the caret is in it.
    fn place_galley(&mut self, wp: &Wp, rw: i32, rh: i32) -> Pos {
        let e = wp.ed_ref();
        // the text from its leftmost to its rightmost place
        let lay = &e.layout;
        let (mut x0, mut x1) = (i32::MAX, i32::MIN);
        for l in &lay.lines {
            x0 = x0.min(l.caret.first().map_or(i32::MAX, |c| c.1));
            x1 = x1.max(l.right);
        }
        for t in &lay.tables {
            x0 = x0.min(t.x.first().copied().unwrap_or(i32::MAX));
            x1 = x1.max(t.x.last().copied().unwrap_or(i32::MIN));
        }
        if x0 >= x1 {
            (x0, x1) = (e.doc.init.left, (e.doc.init.page_width - e.doc.init.right).max(e.doc.init.left + 1200));
        }
        let x0 = x0.max(0);
        let zoom = wp.settings.page_zoom;
        let scale = if zoom == 0 { ((rw - 2 * GALLEY_PAD).max(60) as f64 / (x1 - x0).max(1) as f64).min(GALLEY_MAX) } else { zoom as f64 / 100.0 * 96.0 / 1200.0 };
        let wide = ((x1 - x0) as f64 * scale) as i32 + 2 * GALLEY_PAD;
        let mut total = self.stack(e, scale, x0);
        let pos = self.pos(e, e.cursor);
        let key = (e.layout_gen, e.cursor, rw, rh, scale.to_bits());
        if key != self.followed {
            self.followed = key;
            let cy = self.tops.get(pos.page).copied().unwrap_or(0) + (pos.y as f64 * scale) as i32;
            let ch = ((pos.h as f64 * scale) as i32).max(4);
            let pad = (ch * 3 / 2).min(rh / 4);
            if cy - pad < self.scroll {
                self.scroll = cy - pad;
            } else if cy + ch + pad > self.scroll + rh {
                self.scroll = cy + ch + pad - rh;
            }
            let cx = GALLEY_PAD + ((pos.x - x0) as f64 * scale) as i32;
            let side = (rw / 8).max(1);
            if cx - side < self.sx {
                self.sx = cx - side;
            } else if cx + side > self.sx + rw {
                self.sx = cx + side - rw;
            }
        }
        self.scroll = self.scroll.clamp(0, (total - rh).max(0));
        self.sx = self.sx.clamp(0, (wide - rw).max(0));
        // the pages in the window with their text: where their lines were
        // really printed (Center Page, Advance) is known only then
        let seen = |v: &View, pg: &usize| v.bands[*pg].0 - v.scroll < rh && v.bands[*pg].1 >= v.scroll;
        let n = self.bands.len();
        if let (Some(a), Some(b)) = ((0..n).find(|pg| seen(self, pg)), (0..n).rev().find(|pg| seen(self, pg))) {
            let builds = self.builds;
            self.want(e, a, b);
            if self.builds != builds {
                total = self.stack(e, scale, x0);
                self.scroll = self.scroll.clamp(0, (total - rh).max(0));
            }
        }
        self.geo.scale = scale;
        self.geo.w = rw;
        self.geo.h = rh;
        pos
    }

    /// Graphics Mode: rasterise the text areas in the window.
    fn render_galley(&mut self, e: &Editor) {
        let Geo { w: rw, h: rh, scale, .. } = self.geo;
        let block = e.block_range();
        let key = (self.built, self.have, self.scroll, self.sx, scale.to_bits(), rw, rh, block, self.cells);
        if key == self.layer_key && self.layer.len() == (rw * rh) as usize {
            return;
        }
        self.layer_key = key;
        self.renders += 1;
        let mut layer = std::mem::take(&mut self.layer);
        layer.clear();
        layer.resize((rw * rh) as usize, 0xFF_FFFF);
        let n = self.pages.len().min(self.bands.len());
        for pg in 0..n {
            let (b0, b1) = (self.bands[pg].0 - self.scroll, self.bands[pg].1 - self.scroll);
            // the line where the page ends: double after a hard page break
            if pg + 1 < n {
                let (la, lb) = self.page_lines.get(pg).copied().unwrap_or((0, 0));
                let hard = e.layout.lines.iter().take(lb).skip(la).any(|l| l.page as usize == pg + 1 && l.break_after == Some(crate::layout::PageBreak::Hard));
                let mid = b1 + BREAK_H / 2;
                for (yy, on) in [(mid - 1, hard), (mid, !hard), (mid + 1, hard)] {
                    if on && yy >= 0 && yy < rh {
                        for (x, px) in layer[(yy * rw) as usize..((yy + 1) * rw) as usize].iter_mut().enumerate() {
                            if hard || x % 6 < 4 {
                                *px = BREAK_LINE;
                            }
                        }
                    }
                }
            }
            let (r0, r1) = (b0.max(0), b1.min(rh));
            if r0 >= r1 {
                continue;
            }
            // the page behind a window of its own: only the rows of its text area
            let (top, left) = (self.tops[pg] - self.scroll, self.lefts[pg] - self.sx);
            let p = &self.pages[pg];
            let band = &mut layer[(r0 * rw) as usize..(r1 * rw) as usize];
            crate::pagerender::render_page(p, band, rw as usize, (r1 - r0) as usize, left, top - r0, scale);
            // no paper edge: white beyond it too
            let edge = (left + (p.width as f64 * scale) as i32).clamp(0, rw);
            for row in band.chunks_mut(rw as usize) {
                row[edge as usize..].fill(0xFF_FFFF);
            }
            for (x, y, w, h) in self.marked_on_page(e, pg, block) {
                let x0 = (left + (x as f64 * scale).round() as i32).max(0);
                let x1 = (left + ((x + w) as f64 * scale).round() as i32).min(rw);
                let y0 = (top + (y as f64 * scale).round() as i32).max(r0);
                let y1 = (top + ((y + h) as f64 * scale).round() as i32).min(r1);
                for yy in y0..y1 {
                    for px in &mut layer[(yy * rw + x0.min(rw)) as usize..(yy * rw + x1.max(x0).min(rw)) as usize] {
                        *px = tint(*px);
                    }
                }
            }
        }
        self.layer = layer;
    }

    fn place(&mut self, wp: &Wp, rw: i32, rh: i32) -> Pos {
        // (another mode: nothing of the old picture is kept)
        if self.galley != galley(wp) {
            self.galley = galley(wp);
            self.followed.0 = 0;
            self.layer_key.0 = 0;
            self.layer.clear();
        }
        if self.galley {
            return self.place_galley(wp, rw, rh);
        }
        let e = wp.ed_ref();
        let maxw = self.pages.iter().map(|p| p.width).max().unwrap_or(10200).max(1);
        let zoom = wp.settings.page_zoom;
        let scale = if zoom == 0 { (rw - 2 * PAPER_EDGE).max(60) as f64 / maxw as f64 } else { zoom as f64 / 100.0 * 96.0 / 1200.0 };
        let wide = (maxw as f64 * scale) as i32 + 2 * PAPER_EDGE;
        self.tops.clear();
        self.lefts.clear();
        let mut y = GAP;
        for p in &self.pages {
            self.tops.push(y);
            let pw = (p.width as f64 * scale) as i32;
            self.lefts.push(if wide <= rw { (rw - pw) / 2 } else { PAPER_EDGE });
            y += (p.height as f64 * scale) as i32 + GAP;
        }
        let total = y;
        let pos = self.pos(e, e.cursor);
        let key = (e.layout_gen, e.cursor, rw, rh, scale.to_bits());
        if key != self.followed {
            self.followed = key;
            let top = self.tops.get(pos.page).copied().unwrap_or(0);
            let ph = self.pages.get(pos.page).map_or(0, |p| (p.height as f64 * scale) as i32);
            let cy = top + (pos.y as f64 * scale) as i32;
            let ch = ((pos.h as f64 * scale) as i32).max(4);
            let pad = (ch * 3 / 2).min(rh / 4);
            if cy - pad < self.scroll {
                self.scroll = cy - pad;
                // near the top of the page: show its edge too
                if self.scroll - (top - GAP) < rh / 4 {
                    self.scroll = top - GAP;
                }
            } else if cy + ch + pad > self.scroll + rh {
                self.scroll = cy + ch + pad - rh;
                let bottom = top + ph + GAP;
                if (0..rh / 4).contains(&(bottom - (self.scroll + rh))) {
                    self.scroll = bottom - rh;
                }
            }
            // a page wider than the window: follow the caret sideways
            let cx = PAPER_EDGE + (pos.x as f64 * scale) as i32;
            let side = (rw / 8).max(1);
            if cx - side < self.sx {
                self.sx = cx - side;
            } else if cx + side > self.sx + rw {
                self.sx = cx + side - rw;
            }
        }
        self.scroll = self.scroll.clamp(0, (total - rh).max(0));
        self.sx = self.sx.clamp(0, (wide - rw).max(0));
        self.geo.scale = scale;
        self.geo.w = rw;
        self.geo.h = rh;
        pos
    }

    /// Rasterise the visible part of the desk into `layer`.
    fn render(&mut self, e: &Editor) {
        if self.galley {
            return self.render_galley(e);
        }
        let Geo { w: rw, h: rh, scale, .. } = self.geo;
        let block = e.block_range();
        // the pages in the window, with their text
        let seen = |pg: &usize| self.tops[*pg] - self.scroll < rh && self.tops[*pg] + (self.pages[*pg].height as f64 * scale) as i32 + 4 >= self.scroll;
        let n = self.pages.len().min(self.tops.len());
        if let (Some(a), Some(b)) = ((0..n).find(seen), (0..n).rev().find(seen)) {
            self.want(e, a, b);
        }
        let key = (self.built, self.have, self.scroll, self.sx, scale.to_bits(), rw, rh, block, self.cells);
        if key == self.layer_key && self.layer.len() == (rw * rh) as usize {
            return;
        }
        self.layer_key = key;
        self.renders += 1;
        let mut layer = std::mem::take(&mut self.layer);
        layer.clear();
        layer.resize((rw * rh) as usize, DESK);
        for pg in 0..self.pages.len().min(self.tops.len()) {
            let p = &self.pages[pg];
            let (top, left) = (self.tops[pg] - self.scroll, self.lefts[pg] - self.sx);
            let ph = (p.height as f64 * scale) as i32;
            if top + ph + 4 < 0 || top >= rh {
                continue;
            }
            crate::pagerender::render_page(p, &mut layer, rw as usize, rh as usize, left, top, scale);
            for (x, y, w, h) in self.marked_on_page(e, pg, block) {
                let x0 = (left + (x as f64 * scale).round() as i32).max(0);
                let x1 = (left + ((x + w) as f64 * scale).round() as i32).min(rw);
                let y0 = (top + (y as f64 * scale).round() as i32).max(0);
                let y1 = (top + ((y + h) as f64 * scale).round() as i32).min(rh);
                for yy in y0..y1 {
                    for px in &mut layer[(yy * rw + x0.min(rw)) as usize..(yy * rw + x1.max(x0).min(rw)) as usize] {
                        *px = tint(*px);
                    }
                }
            }
        }
        self.layer = layer;
    }

    /// Window pixel → (page, x, y in WPU): the page nearest to the point.
    fn paper_at(&self, px: f64, py: f64) -> Option<(usize, i32, i32)> {
        let g = &self.geo;
        if g.scale <= 0.0 || self.pages.is_empty() || self.tops.len() != self.pages.len() {
            return None;
        }
        let ly = py as i32 - g.y0 + self.scroll;
        let dist = |p: usize| {
            let (t, b) = match self.bands.get(p).filter(|_| self.galley) {
                Some(&band) => band,
                None => (self.tops[p], self.tops[p] + (self.pages[p].height as f64 * g.scale) as i32),
            };
            if ly < t { t - ly } else if ly > b { ly - b } else { 0 }
        };
        let pg = (0..self.pages.len()).min_by_key(|&p| dist(p))?;
        let x = (px - (self.lefts[pg] - self.sx) as f64) / g.scale;
        let y = (ly - self.tops[pg]) as f64 / g.scale;
        Some((pg, x.round() as i32, y.round() as i32))
    }
}

/// The highlight behind blocked text: paper takes the colour, ink stays.
fn tint(p: u32) -> u32 {
    let ch = |sh: u32| ((p >> sh) & 0xff) * ((BLOCK >> sh) & 0xff) / 255;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

// -------------------------------------------------------------- the screen

/// Draw the pages over the marker cells of `g`, which has already been
/// rendered into `buf` (`w`×`h` pixels).  `cell`: the renderer's left and
/// top offset and its cell width and height.  `caret_on`: the blink phase.
/// Returns false if there was nothing to do.
pub fn paint(wp: &Wp, g: &Grid, buf: &mut [u32], w: usize, h: usize, cell: (usize, usize, usize, usize), caret_on: bool) -> bool {
    if !active(wp) {
        // (Page Mode left: the copy of the document with its endnotes goes)
        VIEW.with(|v| {
            if let Ok(mut v) = v.try_borrow_mut() {
                v.printed = None;
            }
        });
        return false;
    }
    if w == 0 || buf.len() < w * h {
        return false;
    }
    let (off_x, off_y, cw, ch) = cell;
    let top = wp.doc_top();
    let rows = wp.doc_rows().min(g.rows.saturating_sub(top));
    let marked = |c: usize, r: usize| g.get(c, r).is_some_and(|x| x.bg == MARK);
    if cw == 0 || ch == 0 || !(top..top + rows).any(|r| (0..g.cols).any(|c| marked(c, r))) {
        return false;
    }
    let y0 = off_y + top * ch;
    let rh = (rows * ch).min(h.saturating_sub(y0));
    if rh == 0 {
        return false;
    }
    VIEW.with(|v| {
        let v = &mut *v.borrow_mut();
        let e = wp.ed_ref();
        v.ensure(e);
        v.geo.y0 = y0 as i32;
        v.geo.cell = cell;
        let pos = v.place(wp, w as i32, rh as i32);
        v.caret = pos;
        v.cells = crate::tables::tblcells::shown_on_paper(wp);
        v.render(e);
        // the layer shows through the marker cells; the first and the last
        // column reach to the window's edges
        for r in top..top + rows {
            let mut c = 0;
            while c < g.cols {
                if !marked(c, r) {
                    c += 1;
                    continue;
                }
                let c0 = c;
                while c < g.cols && marked(c, r) {
                    c += 1;
                }
                let x0 = if c0 == 0 { 0 } else { off_x + c0 * cw };
                let x1 = if c == g.cols { w } else { (off_x + c * cw).min(w) };
                if x0 >= x1 {
                    continue;
                }
                for yy in (r - top) * ch..((r - top + 1) * ch).min(rh) {
                    let (src, dst) = (yy * w, (y0 + yy) * w);
                    buf[dst + x0..dst + x1].copy_from_slice(&v.layer[src + x0..src + x1]);
                }
            }
        }
        // a graphics box picked with the mouse: its handles, the outline
        // of a drag (gfxmouse.rs)
        if crate::gfxmouse::live() {
            let (s, ht) = (v.geo.scale, rh as i32);
            let at = |pg: usize, x: i32, y: i32| Some((*v.lefts.get(pg)? - v.sx + (x as f64 * s).round() as i32, *v.tops.get(pg)? - v.scroll + (y as f64 * s).round() as i32));
            crate::gfxmouse::paint(wp, &at, &mut |xx: i32, yy: i32, rgb: u32| {
                if xx >= 0 && yy >= 0 && xx < w as i32 && yy < ht {
                    let (col, row) = ((xx as usize).saturating_sub(off_x) / cw, top + yy as usize / ch);
                    if marked(col.min(g.cols.saturating_sub(1)), row) {
                        buf[(y0 + yy as usize) * w + xx as usize] = rgb;
                    }
                }
            });
        }
        // the caret: a thin bar as tall as the text — unless a prompt or a
        // menu has the cursor
        if caret_on && !(wp.has_screens() && g.cursor.is_some()) {
            let s = v.geo.scale;
            let (pt, pl) = (v.tops.get(pos.page).copied().unwrap_or(0) - v.scroll, v.lefts.get(pos.page).copied().unwrap_or(0) - v.sx);
            let x = pl + (pos.x as f64 * s).round() as i32;
            let (ya, yb) = (pt + (pos.y as f64 * s).round() as i32, pt + ((pos.y + pos.h) as f64 * s).round() as i32);
            let bar = if s * 1200.0 / 96.0 >= 1.5 { 3 } else { 2 };
            for yy in ya.max(0)..yb.max(ya + 4).min(rh as i32) {
                for xx in x.max(0)..(x + bar).min(w as i32) {
                    let (col, row) = ((xx as usize).saturating_sub(off_x) / cw, top + yy as usize / ch);
                    if marked(col.min(g.cols.saturating_sub(1)), row) {
                        buf[(y0 + yy as usize) * w + xx as usize] = 0x00_0000;
                    }
                }
            }
        }
        true
    })
}

/// Without a window (test scripts): place the pages as a window of `w`×`h`
/// pixels would show them, so that a click on a text cell finds its place.
pub fn prime(wp: &Wp, g: &Grid, w: usize, h: usize) {
    if active(wp) && g.cols > 0 && g.rows > 0 {
        let (cw, ch) = ((w / g.cols).max(4), (h / g.rows).max(8));
        let mut buf = vec![0u32; w * h];
        paint(wp, g, &mut buf, w, h, ((w - cw * g.cols) / 2, (h - ch * g.rows) / 2, cw, ch), false);
    }
}

/// The mouse pointer in window pixels, for the mouse event that follows.
pub fn pointer(x: f64, y: f64) {
    VIEW.with(|v| v.borrow_mut().pointer = Some((x, y)));
}

/// The cursor position under the pointer (or, without one, under the
/// middle of text cell `col`, `row`).
pub fn index_at_cell(wp: &Wp, col: usize, row: usize) -> Option<usize> {
    let top = wp.doc_top();
    if row < top || row >= top + wp.doc_rows() {
        return None;
    }
    VIEW.with(|v| {
        let v = &mut *v.borrow_mut();
        let (ox, oy, cw, ch) = v.geo.cell;
        let (px, py) = v.pointer.take().unwrap_or(((ox + col * cw + cw / 2) as f64, (oy + row * ch + ch / 2) as f64));
        let e = wp.ed_ref();
        v.ensure(e);
        let (pg, x, y) = v.paper_at(px, py)?;
        v.index_at(e, pg, x, y)
    })
}

/// A point of the paper, for the mouse on graphics boxes (gfxmouse.rs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paper {
    /// 0-based
    pub page: usize,
    pub x: i32,
    pub y: i32,
    /// pixels per WPU
    pub scale: f64,
    /// size of the page
    pub w: i32,
    pub h: i32,
}

/// The point of the paper under the pointer (or, without one, under the
/// middle of text cell `col`, `row`), also beyond the edges of the page.
/// The pointer stays for `index_at_cell`.
pub fn paper_at_cell(wp: &Wp, col: usize, row: usize) -> Option<Paper> {
    VIEW.with(|v| {
        let v = &mut *v.borrow_mut();
        let (ox, oy, cw, ch) = v.geo.cell;
        let (px, py) = v.pointer.unwrap_or(((ox + col * cw + cw / 2) as f64, (oy + row * ch + ch / 2) as f64));
        v.ensure(wp.ed_ref());
        let (page, x, y) = v.paper_at(px, py)?;
        Some(Paper { page, x, y, scale: v.geo.scale, w: v.pages[page].width, h: v.pages[page].height })
    })
}

/// The window pixel and the text cell of a point of the paper.
#[cfg(test)]
pub fn pixel_of_paper(page: usize, x: i32, y: i32) -> (f64, f64, usize, usize) {
    VIEW.with(|v| {
        let v = v.borrow();
        let g = &v.geo;
        let px = (v.lefts[page] - v.sx) as f64 + x as f64 * g.scale;
        let py = (g.y0 + v.tops[page] - v.scroll) as f64 + y as f64 * g.scale;
        (px, py, (px as usize).saturating_sub(g.cell.0) / g.cell.2.max(1), (py as usize).saturating_sub(g.cell.1) / g.cell.3.max(1))
    })
}

/// Where the cursor would be drawn for element index `idx`.
#[cfg(test)]
pub fn pos_of(wp: &Wp, idx: usize) -> Pos {
    VIEW.with(|v| {
        let v = &mut *v.borrow_mut();
        v.ensure(wp.ed_ref());
        v.pos(wp.ed_ref(), idx)
    })
}

/// The cursor position nearest to point (x, y) of page `page` (0-based), WPU.
pub fn index_at(wp: &Wp, page: usize, x: i32, y: i32) -> Option<usize> {
    VIEW.with(|v| {
        let v = &mut *v.borrow_mut();
        v.ensure(wp.ed_ref());
        v.index_at(wp.ed_ref(), page, x, y)
    })
}

/// The block highlight as rectangles on paper: (page, x, y, w, h) in WPU.
#[cfg(test)]
pub fn block_rects(wp: &Wp) -> Vec<(usize, i32, i32, i32, i32)> {
    let Some((s, t)) = wp.ed_ref().block_range() else { return vec![] };
    VIEW.with(|v| {
        let v = &mut *v.borrow_mut();
        let e = wp.ed_ref();
        v.ensure(e);
        (0..v.pages.len()).flat_map(|pg| v.block_on_page(e, pg, s, t).into_iter().map(move |(x, y, w, h)| (pg, x, y, w, h)).collect::<Vec<_>>()).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Func, Input};

    const W: usize = 1040;
    const H: usize = 650;

    fn page_wp() -> Wp {
        let mut wp = Wp::new(80, 25);
        wp.settings.screen_view = "page".into();
        wp
    }

    fn f(wp: &mut Wp, x: Func) {
        wp.input(Input::Func(x));
    }

    /// Type text: \n = Enter, \t = Tab.
    fn typed(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            match c {
                '\n' => f(wp, Func::Enter),
                '\t' => f(wp, Func::Tab),
                c => wp.input(Input::Char(c)),
            }
        }
    }

    /// The screen as the window shows it: the grid, and the pixels the
    /// pages were painted into (everything else stays 0x123456).
    fn frame(wp: &Wp) -> (Grid, Vec<u32>, bool) {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let mut buf = vec![0x12_3456; W * H];
        let done = paint(wp, &g, &mut buf, W, H, (0, 0, W / wp.cols, H / wp.rows), true);
        (g, buf, done)
    }

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    /// Every place the cursor can rest (walking right from the start):
    /// position on paper and back gives the same place.
    fn round_trip(wp: &mut Wp) -> Vec<(usize, Pos)> {
        f(wp, Func::Home);
        f(wp, Func::Home);
        f(wp, Func::Up);
        let mut seen = vec![];
        loop {
            let i = wp.ed_ref().cursor;
            let p = pos_of(wp, i);
            let j = index_at(wp, p.page, p.x, p.y + p.h / 2).expect("a place");
            assert_eq!(pos_of(wp, j), p, "index {i} came back as {j}: {}", codes(wp));
            let els = &wp.ed_ref().doc.els;
            assert!(els[i.min(j)..i.max(j)].iter().all(|e| matches!(e, El::Code(_))), "index {i} came back as {j}: {}", codes(wp));
            seen.push((i, p));
            f(wp, Func::Right);
            if wp.ed_ref().cursor == i {
                break;
            }
        }
        assert!(seen.len() > 1);
        seen
    }

    #[test]
    fn map_round_trip_text() {
        let mut wp = page_wp();
        typed(&mut wp, "First line of plain text.\n\n\nAfter two empty lines.\n\tindented by a tab\tand again.\n");
        typed(&mut wp, "A paragraph long enough to wrap: the quick brown fox jumps over the lazy dog, the quick brown fox jumps over the lazy dog, and once more over the lazy dog.\n");
        f(&mut wp, Func::Center);
        typed(&mut wp, "centred\n");
        f(&mut wp, Func::FlushRight);
        typed(&mut wp, "flush right\n");
        f(&mut wp, Func::Bold);
        typed(&mut wp, "bold");
        f(&mut wp, Func::Bold);
        typed(&mut wp, " and normal");
        let seen = round_trip(&mut wp);
        let e = wp.ed_ref();
        let (left, lh) = (e.doc.init.left, e.layout.lines[0].height);
        // the start of the text: left margin, top margin
        assert_eq!((seen[0].1.page, seen[0].1.x, seen[0].1.y), (0, left, e.doc.init.top));
        // the empty lines: at the left margin, one line lower each, a line tall
        let empty: Vec<&(usize, Pos)> = seen.iter().filter(|(i, _)| e.layout.lines[e.layout.line_of(*i)].cells.is_empty()).collect();
        assert!(empty.len() >= 2, "{empty:?}");
        assert_eq!((empty[0].1.x, empty[0].1.y, empty[0].1.h), (left, e.doc.init.top + lh, lh));
        assert_eq!((empty[1].1.x, empty[1].1.y), (left, e.doc.init.top + 2 * lh));
        // within a line the caret moves right, never back; lines go down
        for w in seen.windows(2) {
            let ((i, a), (j, b)) = (w[0], w[1]);
            if e.layout.line_of(i) == e.layout.line_of(j) {
                assert!(b.x >= a.x && b.y == a.y, "{i} {a:?} → {j} {b:?}");
            } else {
                assert!(b.y > a.y, "{i} {a:?} → {j} {b:?}");
            }
        }
        // the end of a line: right after its last character
        let end = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::HRt))).unwrap();
        let (last, at_end) = (pos_of(&wp, end - 1), pos_of(&wp, end));
        assert_eq!(at_end.x, last.x + e.metrics().width(&e.doc.init.font, e.doc.init.font.size_cpt, '.'));
        // a tab: the caret after it stands on the tab stop the layout gave
        let tab = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::Tab))).unwrap();
        let l = &e.layout.lines[e.layout.line_of(tab)];
        assert_eq!(pos_of(&wp, tab + 1).x, l.caret_of(tab + 1).1);
        assert!(pos_of(&wp, tab + 1).x > pos_of(&wp, tab).x);
    }

    #[test]
    fn map_round_trip_table_and_page_break() {
        let mut wp = page_wp();
        typed(&mut wp, "Before the table.\n");
        f(&mut wp, Func::ColumnsTable);
        typed(&mut wp, "213");
        f(&mut wp, Func::Enter);
        typed(&mut wp, "2");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        for (k, cell) in ["a1", "b1 is longer", "c1", "a2", "", "c2"].iter().enumerate() {
            if k > 0 {
                f(&mut wp, Func::Tab);
            }
            typed(&mut wp, cell);
        }
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Down);
        typed(&mut wp, "After the table.");
        f(&mut wp, Func::HardPage);
        typed(&mut wp, "Second page.\n\nIts third line.");
        assert!(codes(&wp).contains("[HPg]") && wp.ed_ref().layout.tables.len() == 1, "{}", codes(&wp));
        let seen = round_trip(&mut wp);
        let e = wp.ed_ref();
        // the cells of a row stand side by side, in the table's columns
        let xs = &e.layout.tables[0].x;
        let at = |s: &str| {
            let t: Vec<El> = s.chars().map(El::Ch).collect();
            e.find(&t, 0, true, false).unwrap()
        };
        let (a1, b1, c1, a2) = (pos_of(&wp, at("a1")), pos_of(&wp, at("b1 is")), pos_of(&wp, at("c1")), pos_of(&wp, at("a2")));
        assert!(a1.y == b1.y && b1.y == c1.y && a2.y > a1.y, "{a1:?} {b1:?} {c1:?} {a2:?}");
        assert!(a1.x >= xs[0] && a1.x < xs[1] && b1.x >= xs[1] && b1.x < xs[2] && c1.x >= xs[2], "{a1:?} {b1:?} {c1:?} {xs:?}");
        // a click in the empty cell b2 lands in it
        let b2 = index_at(&wp, 0, (xs[1] + xs[2]) / 2, a2.y + a2.h / 2).unwrap();
        assert!(b2 > at("a2") && b2 < at("c2"), "{b2}");
        assert!((xs[1]..xs[2]).contains(&pos_of(&wp, b2).x));
        // after the page break: page 2, at its top
        let second = at("Second page.");
        assert_eq!(pos_of(&wp, second), Pos { page: 1, x: e.doc.init.left, y: e.doc.init.top, h: pos_of(&wp, second).h });
        assert!(seen.iter().any(|(_, p)| p.page == 0) && seen.iter().any(|(_, p)| p.page == 1));
        // a click below the last line of page 1 finds its last line; one
        // on page 2 the text there
        let last1 = index_at(&wp, 0, e.doc.init.left, e.doc.init.page_height - 100).unwrap();
        assert_eq!(e.layout.lines[e.layout.line_of(last1)].page, 1);
        assert_eq!(index_at(&wp, 1, 0, e.doc.init.top + 10), Some(second));
    }

    #[test]
    fn justified_text_follows_the_printed_characters() {
        let mut wp = page_wp();
        typed(&mut wp, "Justified text is spread out to the right margin, so the printed characters stand to the right of where the unjustified layout has them, and the caret must stand with them.");
        let e = wp.ed_ref();
        assert!(e.layout.lines.len() >= 2 && e.doc.init.justify == Justify::Full, "needs a full, wrapped line");
        let l = &e.layout.lines[0];
        // before the last word of the first line: moved right by the spacing
        let k = (l.start..l.end - 1).rev().find(|&k| e.doc.els[k] == El::Ch(' ')).unwrap() + 1;
        assert!(pos_of(&wp, k).x > l.caret_of(k).1, "{} {}", pos_of(&wp, k).x, l.caret_of(k).1);
        round_trip(&mut wp);
    }

    #[test]
    fn styles_and_paragraph_numbers_keep_the_map() {
        // paragraph numbers print as text the document does not hold: the
        // pages come from a copy, and the characters still know their
        // elements in the document itself
        let mut wp = page_wp();
        typed(&mut wp, "x");
        wp.ed().doc.els = [El::Code(Code::ParNum(None))].into_iter().chain("first\n".chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) })).chain([El::Code(Code::ParNum(None))]).chain("second".chars().map(El::Ch)).collect();
        wp.ed().relayout();
        wp.ed().cursor = 0;
        wp.after_edit();
        assert!(crate::styles::virtual_stream(&wp.ed_ref().doc).is_some());
        let e = wp.ed_ref();
        let at = |s: &str| e.find(&s.chars().map(El::Ch).collect::<Vec<_>>(), 0, true, false).unwrap();
        let (f, s) = (pos_of(&wp, at("first")), pos_of(&wp, at("second")));
        // behind the printed number (I. and II.), the second a line below the first
        assert!(f.x > e.doc.init.left && s.x > f.x && s.y == f.y + e.layout.lines[0].height, "{f:?} {s:?}");
        assert_eq!(index_at(&wp, 0, s.x + 5, s.y + 5), Some(at("second")));
        assert_eq!(pos_of(&wp, at("second") + 3).x, s.x + 3 * e.metrics().width(&e.doc.init.font, e.doc.init.font.size_cpt, 's'));
        round_trip(&mut wp);
    }

    #[test]
    fn switching_keeps_the_cursor() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "One line.\nAnother line.\nA third.");
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Left);
        let (cur, before) = (wp.ed_ref().cursor, codes(&wp));
        assert!(!on(&wp) && !frame(&wp).2, "text mode: nothing painted");
        // Ctrl-F3: the three choices of 5.1 keep their numbers
        f(&mut wp, Func::Screen);
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let line: String = (0..80).map(|c| g.get(c, 24).unwrap().ch).collect();
        assert!(line.contains("1 Window; 2 Line Draw; 3 Rewrite; 4 Page Mode"), "{line}");
        typed(&mut wp, "4");
        assert!(on(&wp) && active(&wp) && !wp.has_screens());
        assert_eq!((wp.ed_ref().cursor, codes(&wp)), (cur, before.clone()));
        assert!(frame(&wp).2, "page mode: the pages are painted");
        // Up and Down mean the same lines
        f(&mut wp, Func::Down);
        let down = wp.ed_ref().cursor;
        assert_eq!(wp.ed_ref().layout.line_of(down), 2);
        f(&mut wp, Func::Up);
        assert_eq!(wp.ed_ref().cursor, cur);
        // … and back: "Text Mode" has taken the place of "Page Mode"
        f(&mut wp, Func::Screen);
        typed(&mut wp, "t");
        assert!(!on(&wp) && !wp.has_screens());
        assert_eq!((wp.ed_ref().cursor, codes(&wp)), (cur, before));
        // a split screen shows text
        wp.settings.screen_view = "page".into();
        wp.set_window(10);
        assert!(on(&wp) && !active(&wp) && !frame(&wp).2);
    }

    #[test]
    fn typing_is_the_same_in_both_modes() {
        let run = |page: bool| {
            let mut wp = Wp::new(80, 25);
            if page {
                wp.settings.screen_view = "page".into();
            }
            let step = |wp: &mut Wp| {
                if page {
                    assert!(frame(wp).2);
                }
            };
            typed(&mut wp, "The first paragraph, long enough to wrap around at the right margin of the page so that Up and Down have lines to move over.\n\nSecond.\n\tTabbed");
            step(&mut wp);
            for x in [Func::Up, Func::Up, Func::Up, Func::Right, Func::Right, Func::Bold] {
                f(&mut wp, x);
                step(&mut wp);
            }
            typed(&mut wp, "bold");
            f(&mut wp, Func::Bold);
            for x in [Func::Down, Func::End, Func::Backspace, Func::WordLeft, Func::Block, Func::Right, Func::Right, Func::Down] {
                f(&mut wp, x);
                step(&mut wp);
            }
            f(&mut wp, Func::Del);
            typed(&mut wp, "y");
            step(&mut wp);
            for x in [Func::Home, Func::Home, Func::Down, Func::Enter, Func::Center] {
                f(&mut wp, x);
            }
            typed(&mut wp, "centred");
            f(&mut wp, Func::HardPage);
            typed(&mut wp, "page two");
            for x in [Func::PgUp, Func::Down, Func::Down, Func::DelEol, Func::PgDn, Func::Underline] {
                f(&mut wp, x);
                step(&mut wp);
            }
            typed(&mut wp, "u");
            step(&mut wp);
            (codes(&wp), wp.ed_ref().cursor)
        };
        let (text, page) = (run(false), run(true));
        assert!(text.0.contains("[HPg]") && text.0.contains("[BOLD]bold[bold]"), "{}", text.0);
        assert_eq!(text, page);
    }

    #[test]
    fn block_highlight() {
        let mut wp = page_wp();
        typed(&mut wp, "Hello world\nsecond line");
        assert!(block_rects(&wp).is_empty());
        let (lh, top) = (wp.ed_ref().layout.lines[0].height, wp.ed_ref().doc.init.top);
        // "world": one rectangle from before the w to behind the d, a line tall
        let e = wp.ed();
        e.block_anchor = Some(6);
        e.cursor = 11;
        let (a, b) = (pos_of(&wp, 6), pos_of(&wp, 11));
        assert_eq!(block_rects(&wp), vec![(0, a.x, top, b.x - a.x, lh)]);
        // into the second line: the rest of the first with its return, and
        // the start of the second
        wp.ed().cursor = 15;
        let (c, d) = (pos_of(&wp, 12), pos_of(&wp, 15));
        assert_eq!(block_rects(&wp), vec![(0, a.x, top, b.x + RETURN_W - a.x, lh), (0, c.x, top + lh, d.x - c.x, lh)]);
        // on the screen: paper behind the blocked letters is tinted, the
        // paper elsewhere stays white
        let (_, buf, done) = frame(&wp);
        assert!(done);
        let (tinted, white) = (buf.iter().filter(|&&p| p == tint(0xFF_FFFF)).count(), buf.iter().filter(|&&p| p == 0xFF_FFFF).count());
        assert!(tinted > 200 && white > 100 * tinted, "{tinted} {white}");
        wp.ed().block_anchor = None;
        assert_eq!(frame(&wp).1.iter().filter(|&&p| p == tint(0xFF_FFFF)).count(), 0);
    }

    #[test]
    fn pixels_only_in_the_document_window() {
        let mut wp = page_wp();
        typed(&mut wp, "Some text");
        let (g, buf, done) = frame(&wp);
        assert!(done);
        let (cw, ch) = (W / 80, H / 25);
        // the status line stays the grid's; the document rows are painted
        assert!(g.get(0, 24).unwrap().bg != MARK && g.get(0, 0).unwrap().bg == MARK && g.cursor.is_none());
        assert!(buf[24 * ch * W..].iter().all(|&p| p == 0x12_3456));
        assert!(buf[..24 * ch * W].iter().all(|&p| p != 0x12_3456));
        // the caret: a black bar at the end of the text, a line tall
        let (builds, renders) = VIEW.with(|v| (v.borrow().builds, v.borrow().renders));
        let (pos, scale, left, top) = VIEW.with(|v| {
            let v = v.borrow();
            (v.caret, v.geo.scale, v.lefts[0], v.tops[0] - v.scroll)
        });
        assert_eq!(pos, pos_of(&wp, 9));
        let (x, y) = (left + (pos.x as f64 * scale).round() as i32, top + ((pos.y + pos.h / 2) as f64 * scale) as i32);
        assert_eq!(buf[y as usize * W + x as usize], 0);
        assert_eq!(buf[y as usize * W + x as usize - 3], 0xFF_FFFF, "paper left of the caret (after the last letter)");
        // caret off (blink): the same frame without it, and nothing is
        // built or rasterised again
        let mut off = vec![0x12_3456; W * H];
        assert!(paint(&wp, &g, &mut off, W, H, (0, 0, cw, ch), false));
        assert_eq!(off[y as usize * W + x as usize], 0xFF_FFFF);
        // moving the cursor builds no pages; typing does
        f(&mut wp, Func::Left);
        frame(&wp);
        assert_eq!(VIEW.with(|v| (v.borrow().builds, v.borrow().renders)), (builds, renders));
        typed(&mut wp, "x");
        frame(&wp);
        assert_eq!(VIEW.with(|v| v.borrow().builds), builds + 1);
        // a menu on the bottom line and Reveal Codes: their cells stay text
        f(&mut wp, Func::RevealCodes);
        let (g, buf, done) = frame(&wp);
        assert!(done);
        let rows = wp.doc_rows();
        assert!(rows < 20 && g.get(0, rows - 1).unwrap().bg == MARK && g.get(0, rows).unwrap().bg != MARK);
        assert!(buf[rows * ch * W..].iter().all(|&p| p == 0x12_3456) && buf[..rows * ch * W].iter().all(|&p| p != 0x12_3456));
        // a click: the pointer on the paper places the cursor
        f(&mut wp, Func::RevealCodes);
        frame(&wp);
        let target = pos_of(&wp, 2);
        pointer((left as f64) + target.x as f64 * scale + 1.0, top as f64 + (target.y + target.h / 2) as f64 * scale);
        wp.mouse(crate::ui::MouseKind::Down, 0, 5);
        assert_eq!(wp.ed_ref().cursor, 2);
        // … and a drag from there blocks
        frame(&wp);
        let target = pos_of(&wp, 6);
        pointer((left as f64) + target.x as f64 * scale + 1.0, top as f64 + (target.y + target.h / 2) as f64 * scale);
        wp.mouse(crate::ui::MouseKind::Drag, 0, 5);
        assert_eq!(wp.ed_ref().block_range(), Some((2, 6)));
    }

    #[test]
    fn the_view_follows_the_cursor_across_pages() {
        let mut wp = page_wp();
        for n in 0..3 {
            typed(&mut wp, &format!("Page {} starts here.\n", n + 1));
            for k in 0..20 {
                typed(&mut wp, &format!("line {k}\n"));
            }
            if n < 2 {
                f(&mut wp, Func::HardPage);
            }
        }
        assert_eq!(wp.ed_ref().layout.pages, 3);
        let visible = |wp: &Wp| {
            frame(wp);
            let p = pos_of(wp, wp.ed_ref().cursor);
            VIEW.with(|v| {
                let v = v.borrow();
                let y = v.tops[p.page] - v.scroll + (p.y as f64 * v.geo.scale) as i32;
                assert!(y >= 0 && y + ((p.h as f64 * v.geo.scale) as i32) <= v.geo.h, "caret at {y} of {}", v.geo.h);
                (p.page, v.scroll)
            })
        };
        let (pg, end) = visible(&wp);
        assert_eq!(pg, 2);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        assert_eq!(visible(&wp), (0, 0));
        f(&mut wp, Func::PgDn);
        let (pg, mid) = visible(&wp);
        assert!(pg == 1 && mid > 0 && mid < end, "{mid} {end}");
        // a zoom step: the paper at 100 % is 8.5" × 96 dots wide
        wp.settings.page_zoom = 100;
        visible(&wp);
        VIEW.with(|v| assert_eq!((v.borrow().pages[0].width as f64 * v.borrow().geo.scale).round() as i32, 816));
        // wider than the window: the view follows the caret sideways
        wp.settings.page_zoom = 400;
        f(&mut wp, Func::End);
        visible(&wp);
        VIEW.with(|v| assert!(v.borrow().sx > 0));
    }

    // ------------------------------------------------------ Graphics Mode

    fn galley_wp() -> Wp {
        let mut wp = Wp::new(80, 25);
        wp.settings.screen_view = "graphics".into();
        wp
    }

    /// Where index `i` is in the window (pixels: x, middle of the caret).
    fn pixel_of(wp: &Wp, i: usize) -> (f64, f64) {
        let p = pos_of(wp, i);
        VIEW.with(|v| {
            let v = v.borrow();
            let (s, y0) = (v.geo.scale, v.geo.y0 as f64);
            ((v.lefts[p.page] - v.sx) as f64 + p.x as f64 * s, y0 + (v.tops[p.page] - v.scroll) as f64 + (p.y + p.h / 2) as f64 * s)
        })
    }

    /// A document of two pages: text, a table, a hard page break, text.
    fn two_pages(wp: &mut Wp) {
        typed(wp, "Before the table.\n");
        f(wp, Func::ColumnsTable);
        typed(wp, "213");
        f(wp, Func::Enter);
        typed(wp, "2");
        f(wp, Func::Enter);
        f(wp, Func::Exit);
        for (k, cell) in ["a1", "b1 is longer", "c1", "a2", "", "c2"].iter().enumerate() {
            if k > 0 {
                f(wp, Func::Tab);
            }
            typed(wp, cell);
        }
        f(wp, Func::Home);
        f(wp, Func::Home);
        f(wp, Func::Down);
        typed(wp, "After the table.");
        f(wp, Func::HardPage);
        typed(wp, "Second page.\n\nIts third line.");
    }

    #[test]
    fn graphics_mode_map_round_trip() {
        let mut wp = galley_wp();
        two_pages(&mut wp);
        assert!(galley(&wp) && on(&wp) && active(&wp));
        // paper and back, as in Page Mode
        let seen = round_trip(&mut wp);
        assert!(seen.iter().any(|(_, p)| p.page == 0) && seen.iter().any(|(_, p)| p.page == 1));
        // … and through the window: a click where the caret of a place is
        // drawn gives that place again (both pages are in the window)
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        assert!(frame(&wp).2);
        let n = wp.ed_ref().doc.els.len();
        let mut tried = 0;
        for i in 0..=n {
            let p = pos_of(&wp, i);
            let (x, y) = pixel_of(&wp, i);
            if y < 0.0 || y >= (24 * (H / 25)) as f64 {
                continue;
            }
            pointer(x + 0.5, y);
            let j = index_at_cell(&wp, 0, 3).expect("a place");
            assert_eq!(pos_of(&wp, j), p, "index {i} came back as {j}: {}", codes(&wp));
            tried += 1;
        }
        assert!(tried > n / 2, "{tried} of {n}");
        // the text areas stand right below each other: the first line of
        // page 2 is less than three lines below the last one of page 1
        let e = wp.ed_ref();
        let at = |s: &str| e.find(&s.chars().map(El::Ch).collect::<Vec<_>>(), 0, true, false).unwrap();
        let (a, b) = (pixel_of(&wp, at("After the table.")), pixel_of(&wp, at("Second page.")));
        let line = VIEW.with(|v| e.layout.lines[0].height as f64 * v.borrow().geo.scale);
        assert!(b.1 > a.1 + line * 0.9 && b.1 < a.1 + line * 3.0, "{a:?} {b:?} {line}");
        // the text starts at the left edge of the window, not at a margin
        assert!(a.0 < 20.0, "{a:?}");
        // a click in the white below the last line finds the last line
        pointer(300.0, (23 * (H / 25)) as f64);
        let last = index_at_cell(&wp, 0, 23).unwrap();
        assert_eq!(e.layout.line_of(last), e.layout.lines.len() - 1);
    }

    #[test]
    fn graphics_mode_shows_the_text_only() {
        let mut wp = galley_wp();
        // a header, and a page break
        wp.ed().doc.els = [El::Code(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: "HEADER TEXT HERE".chars().map(El::Ch).collect() })]
            .into_iter()
            .chain("First page.".chars().map(El::Ch))
            .chain([El::Code(Code::HPg)])
            .chain("Second page.".chars().map(El::Ch))
            .collect();
        wp.ed().relayout();
        wp.ed().cursor = 1;
        wp.after_edit();
        let (g, buf, done) = frame(&wp);
        assert!(done);
        let ch = H / 25;
        // pixels only in the document rows; no desk, no shadow: white, ink
        // and the line of the page break
        assert!(g.get(0, 24).unwrap().bg != MARK && g.get(0, 0).unwrap().bg == MARK);
        assert!(buf[24 * ch * W..].iter().all(|&p| p == 0x12_3456));
        let doc = &buf[..24 * ch * W];
        assert!(doc.iter().all(|&p| p != 0x12_3456) && doc.iter().filter(|&&p| p == DESK || p == 0x20_2020).count() < 100);
        let rows_with = |c: u32| (0..24 * ch).filter(|y| doc[y * W..(y + 1) * W].iter().filter(|&&p| p == c).count() > W / 2).collect::<Vec<_>>();
        // a hard page break: two full lines, right below the first line of text
        let lines = rows_with(BREAK_LINE);
        assert_eq!(lines.len(), 2, "{lines:?}");
        let lh = VIEW.with(|v| (wp.ed_ref().layout.lines[0].height as f64 * v.borrow().geo.scale) as usize);
        assert!(lines[0] > lh / 2 && lines[1] < 2 * lh + BREAK_H as usize, "{lines:?} {lh}");
        // no top margin and no header: the first line of text is the first
        // thing in the window, the second page follows within three lines
        let (first, second) = (pixel_of(&wp, 1), pixel_of(&wp, 13));
        assert!(first.1 < lh as f64 && second.1 > first.1 && second.1 < 3.0 * lh as f64, "{first:?} {second:?} {lh}");
        // Page Mode has the desk around the paper; back from it the same
        // picture as before (nothing of Page Mode is left)
        wp.settings.screen_view = "page".into();
        let page = frame(&wp).1;
        assert!(page.iter().any(|&p| p == DESK));
        wp.settings.screen_view = "graphics".into();
        assert!(frame(&wp).1 == buf);
        // a soft page break: one broken line
        let mut wp = galley_wp();
        for k in 0..70 {
            typed(&mut wp, &format!("line {k}\n"));
        }
        assert_eq!(wp.ed_ref().layout.pages, 2);
        let (_, buf, _) = frame(&wp);
        let dashed: Vec<usize> = (0..24 * ch).filter(|y| buf[y * W..(y + 1) * W].iter().filter(|&&p| p == BREAK_LINE).count() > W / 2).collect();
        assert_eq!(dashed.len(), 1, "{dashed:?}");
        assert!(buf[dashed[0] * W..(dashed[0] + 1) * W].iter().any(|&p| p == 0xFF_FFFF));
    }

    #[test]
    fn the_three_views_give_the_same_document() {
        let run = |view: &str| {
            let mut wp = Wp::new(80, 25);
            wp.settings.screen_view = view.into();
            let step = |wp: &mut Wp| assert_eq!(frame(wp).2, view != "text");
            typed(&mut wp, "The first paragraph, long enough to wrap around at the right margin of the page so that Up and Down have lines to move over.\n\nSecond.\n\tTabbed");
            step(&mut wp);
            for x in [Func::Up, Func::Up, Func::Up, Func::Right, Func::Right, Func::Bold] {
                f(&mut wp, x);
                step(&mut wp);
            }
            typed(&mut wp, "bold");
            f(&mut wp, Func::Bold);
            for x in [Func::Down, Func::End, Func::Backspace, Func::WordLeft, Func::Block, Func::Right, Func::Right, Func::Down] {
                f(&mut wp, x);
                step(&mut wp);
            }
            f(&mut wp, Func::Del);
            typed(&mut wp, "y");
            step(&mut wp);
            for x in [Func::Home, Func::Home, Func::Down, Func::Enter, Func::Center] {
                f(&mut wp, x);
            }
            typed(&mut wp, "centred");
            f(&mut wp, Func::HardPage);
            typed(&mut wp, "page two");
            for x in [Func::PgUp, Func::Down, Func::Down, Func::DelEol, Func::PgDn, Func::Underline, Func::RevealCodes, Func::Left, Func::Left, Func::RevealCodes] {
                f(&mut wp, x);
                step(&mut wp);
            }
            typed(&mut wp, "u");
            step(&mut wp);
            (codes(&wp), wp.ed_ref().cursor)
        };
        let (text, page, graphics) = (run("text"), run("page"), run("graphics"));
        assert!(text.0.contains("[HPg]") && text.0.contains("[BOLD]bold[bold]"), "{}", text.0);
        assert_eq!(text, page);
        assert_eq!(text, graphics);
    }

    #[test]
    fn graphics_mode_follows_the_cursor_and_blocks() {
        let mut wp = galley_wp();
        for n in 0..3 {
            typed(&mut wp, &format!("Page {} starts here.\n", n + 1));
            for k in 0..30 {
                typed(&mut wp, &format!("line {k}\n"));
            }
            if n < 2 {
                f(&mut wp, Func::HardPage);
            }
        }
        assert_eq!(wp.ed_ref().layout.pages, 3);
        let visible = |wp: &Wp| {
            frame(wp);
            let p = pos_of(wp, wp.ed_ref().cursor);
            VIEW.with(|v| {
                let v = v.borrow();
                let y = v.tops[p.page] - v.scroll + (p.y as f64 * v.geo.scale) as i32;
                assert!(y >= 0 && y + ((p.h as f64 * v.geo.scale) as i32) <= v.geo.h, "caret at {y} of {}", v.geo.h);
                (p.page, v.scroll)
            })
        };
        let (pg, end) = visible(&wp);
        assert_eq!(pg, 2);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        assert_eq!(visible(&wp), (0, 0));
        // down across the page break, line by line: always in the window,
        // and the view never jumps by more than a few lines
        let mut last = 0;
        let mut crossed = false;
        for _ in 0..40 {
            f(&mut wp, Func::Down);
            let (pg, scroll) = visible(&wp);
            assert!(scroll >= last && scroll - last < 120, "{last} → {scroll}");
            last = scroll;
            crossed |= pg == 1;
        }
        assert!(crossed && last > 0 && last < end);
        // the automatic zoom never makes the letters larger than 200 %
        VIEW.with(|v| assert!(v.borrow().geo.scale <= GALLEY_MAX));
        // a zoom step, as in Page Mode
        wp.settings.page_zoom = 400;
        f(&mut wp, Func::End);
        visible(&wp);
        VIEW.with(|v| assert!((v.borrow().geo.scale - 4.0 * 96.0 / 1200.0).abs() < 1e-9));
        wp.settings.page_zoom = 0;
        // a block across the page break: tinted in both text areas
        f(&mut wp, Func::PgDn);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Down);
        let rects = block_rects(&wp);
        assert!(rects.iter().any(|r| r.0 != rects[0].0), "{rects:?}");
        let (_, buf, done) = frame(&wp);
        assert!(done && buf.iter().filter(|&&p| p == tint(0xFF_FFFF)).count() > 200);
        // a drag with the mouse blocks too
        f(&mut wp, Func::Block);
        frame(&wp);
        let c = wp.ed_ref().cursor;
        let (x, y) = pixel_of(&wp, c - 3);
        pointer(x + 0.5, y);
        wp.mouse(crate::ui::MouseKind::Down, 0, 5);
        assert_eq!(wp.ed_ref().cursor, c - 3);
        frame(&wp);
        let (x, y) = pixel_of(&wp, c);
        pointer(x + 0.5, y);
        wp.mouse(crate::ui::MouseKind::Drag, 0, 5);
        assert_eq!(wp.ed_ref().block_range(), Some((c - 3, c)));
    }

    #[test]
    fn graphics_mode_on_ctrl_f3() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "One line.\nAnother line.");
        let (cur, before) = (wp.ed_ref().cursor, codes(&wp));
        let menu = |wp: &Wp| {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            (0..80).map(|c| g.get(c, 24).unwrap().ch).collect::<String>()
        };
        f(&mut wp, Func::Screen);
        assert!(menu(&wp).contains("3 Rewrite; 4 Page Mode; 5 Graphics Mode: 0"), "{}", menu(&wp));
        typed(&mut wp, "5");
        assert!(galley(&wp) && active(&wp) && !wp.has_screens() && frame(&wp).2);
        assert_eq!((wp.ed_ref().cursor, codes(&wp)), (cur, before.clone()));
        // from here: Text Mode first, then Zoom and the other mode
        f(&mut wp, Func::Screen);
        assert!(menu(&wp).contains("3 Rewrite; 4 Text Mode; 5 Zoom; 6 Page Mode: 0"), "{}", menu(&wp));
        typed(&mut wp, "6");
        assert!(on(&wp) && !galley(&wp) && !wp.has_screens());
        f(&mut wp, Func::Screen);
        assert!(menu(&wp).contains("4 Text Mode; 5 Zoom; 6 Graphics Mode: 0"), "{}", menu(&wp));
        typed(&mut wp, "g");
        assert!(galley(&wp));
        // the way back is there with the 6.x choices hidden, too
        wp.settings.show_extras = false;
        crate::dlg::set_extras(false);
        f(&mut wp, Func::Screen);
        assert!(menu(&wp).contains("4 Text Mode"), "{}", menu(&wp));
        typed(&mut wp, "4");
        assert!(!on(&wp) && !wp.has_screens());
        f(&mut wp, Func::Screen);
        assert!(!menu(&wp).contains("Mode"), "{}", menu(&wp));
        f(&mut wp, Func::Cancel);
        wp.settings.show_extras = true;
        crate::dlg::set_extras(true);
        assert_eq!((wp.ed_ref().cursor, codes(&wp)), (cur, before));
        // the marks of the View menu
        assert!(menu_mark(&wp, "~Text Mode") && !menu_mark(&wp, "~Graphics Mode") && !menu_mark(&wp, "Page ~Mode"));
        view_graphics(&mut wp);
        assert!(!menu_mark(&wp, "~Text Mode") && menu_mark(&wp, "~Graphics Mode") && !menu_mark(&wp, "Page ~Mode"));
        view_page(&mut wp);
        assert!(!menu_mark(&wp, "~Graphics Mode") && menu_mark(&wp, "Page ~Mode"));
        view_text(&mut wp);
        // the 6.x box: 2 Text, 3 Graphics, 4 Page
        wp.settings.interface = "62".into();
        crate::dlg::set(true);
        f(&mut wp, Func::Screen);
        typed(&mut wp, "3");
        assert!(galley(&wp) && !wp.has_screens());
        f(&mut wp, Func::Screen);
        typed(&mut wp, "2");
        assert!(!on(&wp) && !wp.has_screens());
        wp.settings.interface = "51".into();
        crate::dlg::set(false);
    }

    /// Typing latency, text screen against Page Mode: run with
    /// `tools/cargo.sh test --release latency -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn latency() {
        use std::time::Instant;
        let para = "The quick brown fox jumps over the lazy dog and runs on through the long grass until the evening comes. ";
        for want in [1u32, 20, 100] {
            for page in [false, true] {
                let mut wp = Wp::new(80, 25);
                let mut els: Vec<El> = vec![];
                // six sentences and a return: about ten paragraphs a page
                let chunk: Vec<El> = para.repeat(6).chars().map(El::Ch).chain([El::Code(Code::HRt)]).collect();
                loop {
                    let e = wp.ed();
                    e.doc.els = els.clone();
                    e.relayout();
                    if e.layout.pages > want || (want == 1 && e.layout.lines.len() > 30) {
                        break;
                    }
                    els.extend(chunk.iter().cloned());
                    if want > 1 {
                        for _ in 0..(want as usize / 4) {
                            els.extend(chunk.iter().cloned());
                        }
                    }
                }
                if page {
                    wp.settings.screen_view = "page".into();
                }
                // type in the middle of the document
                let mid = wp.ed_ref().doc.els.len() / 2;
                wp.ed().cursor = mid;
                wp.after_edit();
                let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
                let mut buf = vec![0u32; W * H];
                let cell = (0, 0, W / wp.cols, H / wp.rows);
                wp.draw(&mut g);
                paint(&wp, &g, &mut buf, W, H, cell, true);
                let n = 40;
                let (mut t_in, mut t_draw, mut worst) = (0f64, 0f64, 0f64);
                for k in 0..n {
                    let t0 = Instant::now();
                    wp.input(Input::Char(if k % 6 == 5 { ' ' } else { 'e' }));
                    let t1 = Instant::now();
                    wp.draw(&mut g);
                    paint(&wp, &g, &mut buf, W, H, cell, true);
                    let t2 = Instant::now();
                    t_in += (t1 - t0).as_secs_f64() * 1e3;
                    t_draw += (t2 - t1).as_secs_f64() * 1e3;
                    worst = worst.max((t2 - t0).as_secs_f64() * 1e3);
                }
                // moving the cursor: nothing is laid out or built
                let t0 = Instant::now();
                for _ in 0..n {
                    wp.input(Input::Func(Func::Left));
                    wp.draw(&mut g);
                    paint(&wp, &g, &mut buf, W, H, cell, true);
                }
                let t_move = t0.elapsed().as_secs_f64() * 1e3 / n as f64;
                println!(
                    "{:>3} pages, {} mode: {:6.1} ms per key (input and layout {:5.1}, screen {:5.1}; worst {:5.1}); cursor movement {:5.2} ms",
                    wp.ed_ref().layout.pages,
                    if page { "page" } else { "text" },
                    (t_in + t_draw) / n as f64,
                    t_in / n as f64,
                    t_draw / n as f64,
                    worst,
                    t_move
                );
            }
        }
    }
}
