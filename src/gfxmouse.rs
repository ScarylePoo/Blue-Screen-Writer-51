//! Graphics boxes and graphics lines under the mouse (from 6.x), in Page
//! Mode and Graphics Mode: a click picks a box (eight handles around it,
//! its name on the status line), dragging it moves it, dragging a handle
//! sizes it, a double click opens its editor, Del deletes it.  A line has
//! a handle at each end.
//!
//! The new place is written in the terms of what the box is attached to:
//! a paragraph box keeps its paragraph (or goes to the paragraph it was
//! dropped at) with an offset from its top, a page box is measured from
//! the edges of the page, a box at a character cannot be dragged.  Every
//! change is one step for Undo.
//!
//! The text screen shows no boxes: nothing of this happens there.

use crate::doc::*;
use crate::editor::Editor;
use crate::gbox::Attach;
use crate::gfx::*;
use crate::keys::{Func, Input};
use crate::layout::LineEnd;
use crate::pagemode;
use crate::ui::{MouseKind, Wp};
use std::cell::{Cell, RefCell};

/// The smallest box and the shortest line the mouse makes (WPU).
pub const MIN: i32 = 360;
/// How near to a handle or a line the pointer has to be, and how far it
/// has to go before a press becomes a drag (pixels).
const NEAR: f64 = 5.0;
const START: f64 = 4.0;

/// A box or a line as it lies on its page (WPU).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Obj {
    pub el: usize,
    /// 0-based
    pub page: usize,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// a graphics line: is it vertical?
    pub line: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Body,
    /// 0 top left, then clockwise: 1 top, 2 top right, 3 right, 4 bottom
    /// right, 5 bottom, 6 bottom left, 7 left
    Handle(u8),
}

#[derive(Clone, Copy, Debug)]
struct Press {
    part: Part,
    obj: Obj,
    /// where the button went down, on the page of the object
    from: (i32, i32),
    /// where the pointer is now: page, x, y
    to: (usize, i32, i32),
    /// size of the page
    paper: (i32, i32),
    /// may it go to another page?
    roam: bool,
    moved: bool,
}

#[derive(Default)]
struct State {
    /// the document (`Wp::cur`) and the element of what is picked
    sel: Option<(usize, usize)>,
    press: Option<Press>,
    /// what was put on the status line
    msg: String,
}

thread_local! {
    static ST: RefCell<State> = RefCell::new(State::default());
    static SHIFT: Cell<bool> = const { Cell::new(false) };
}

/// The Shift key as the window sees it (tests set it themselves).
pub fn set_shift(down: bool) {
    SHIFT.with(|c| c.set(down));
}

/// Is a box or a line picked?
pub fn live() -> bool {
    ST.with(|s| s.borrow().sel.is_some())
}

/// The element of the box or line that is picked in this document.
pub fn selected(wp: &Wp) -> Option<usize> {
    ST.with(|s| s.borrow().sel).filter(|s| s.0 == wp.cur).map(|s| s.1)
}

fn unselect(wp: &mut Wp) {
    let msg = ST.with(|s| {
        let s = &mut *s.borrow_mut();
        (s.sel, s.press) = (None, None);
        std::mem::take(&mut s.msg)
    });
    if !msg.is_empty() && wp.message.as_deref() == Some(msg.as_str()) {
        wp.message = None;
    }
}

fn say(wp: &mut Wp, msg: String) {
    wp.message = Some(msg.clone());
    ST.with(|s| s.borrow_mut().msg = msg);
}

// ================================================================ geometry

fn margins_at(doc: &Document, idx: usize) -> (i32, i32, i32, i32) {
    let i = &doc.init;
    let (mut l, mut r, mut t, mut b) = (i.left, i.right, i.top, i.bottom);
    for e in doc.initial_codes.iter().chain(doc.els[..idx.min(doc.els.len())].iter()) {
        match e {
            El::Code(Code::LRMargin { left, right }) => (l, r) = (*left, *right),
            El::Code(Code::TBMargin { top, bottom }) => (t, b) = (*top, *bottom),
            _ => {}
        }
    }
    (l, r, t, b)
}

/// Where the graphics line at element `idx` is drawn (as `gfx::draw`
/// places it).
fn line_obj(e: &Editor, idx: usize, gl: &GLine) -> Option<Obj> {
    let (doc, lay) = (&e.doc, &e.layout);
    let line = lay.lines.get(lay.line_of(idx))?;
    let (l, r, t, b) = margins_at(doc, idx);
    let (pw, ph) = (doc.init.page_width, doc.init.page_height);
    let avail = pw - l - r;
    let (x, y, w, h) = if gl.vertical {
        let body = ph - t - b;
        let len = if gl.valign == 0 || gl.length <= 0 { body } else { gl.length };
        let x = match gl.halign {
            0 => l - gl.margin_gap() - gl.width,
            1 => pw - r + gl.margin_gap(),
            2 => l + avail / 2 - gl.width / 2,
            _ => gl.x,
        };
        let y = match gl.valign {
            0 | 1 => t,
            2 => t + (body - len) / 2,
            3 => ph - b - len,
            _ => gl.y,
        };
        (x, y, gl.width.max(1), len)
    } else {
        let len = if gl.halign == 3 || gl.length <= 0 { avail } else { gl.length };
        let x = match gl.halign {
            0 | 3 => l,
            1 => pw - r - len,
            2 => l + (avail - len) / 2,
            _ => gl.x,
        };
        let y = if gl.valign == 0 { line.y + line.height * 4 / 5 - gl.width } else { gl.y };
        (x, y, len, gl.width.max(1))
    };
    Some(Obj { el: idx, page: (line.page.max(1) - 1) as usize, x, y, w, h, line: Some(gl.vertical) })
}

/// Every box and line of the document with its place: the boxes, then
/// the lines.
pub fn objects(e: &Editor) -> Vec<Obj> {
    let mut v: Vec<Obj> = e
        .layout
        .boxes
        .iter()
        .filter(|g| matches!(e.doc.els.get(g.el), Some(El::Code(Code::GBox(_)))))
        .map(|g| Obj { el: g.el, page: (g.page.max(1) - 1) as usize, x: g.x, y: g.y, w: g.w, h: g.h, line: None })
        .collect();
    for (idx, el) in e.doc.els.iter().enumerate() {
        if let El::Code(Code::GLine(gl)) = el {
            v.extend(line_obj(e, idx, gl));
        }
    }
    v
}

fn obj_of(e: &Editor, el: usize) -> Option<Obj> {
    match e.doc.els.get(el) {
        Some(El::Code(Code::GBox(_))) => objects(e).into_iter().find(|o| o.el == el && o.line.is_none()),
        Some(El::Code(Code::GLine(gl))) => line_obj(e, el, gl),
        _ => None,
    }
}

/// The handles of an object: (which, x, y).  A box has eight, a line one
/// at each end.
pub fn handles(o: &Obj) -> Vec<(u8, i32, i32)> {
    let (x0, y0, x1, y1) = (o.x, o.y, o.x + o.w, o.y + o.h);
    let (xm, ym) = ((x0 + x1) / 2, (y0 + y1) / 2);
    match o.line {
        Some(true) => vec![(1, xm, y0), (5, xm, y1)],
        Some(false) => vec![(7, x0, ym), (3, x1, ym)],
        None => vec![(0, x0, y0), (1, xm, y0), (2, x1, y0), (3, x1, ym), (4, x1, y1), (5, xm, y1), (6, x0, y1), (7, x0, ym)],
    }
}

/// The handle of `o` at a point; `tol`: how near counts (WPU).
pub fn handle_at(o: &Obj, x: i32, y: i32, tol: i32) -> Option<u8> {
    handles(o).into_iter().filter(|h| (h.1 - x).abs() <= tol && (h.2 - y).abs() <= tol).min_by_key(|h| (h.1 - x).abs() + (h.2 - y).abs()).map(|h| h.0)
}

/// The object at a point of a page: a line before a box, of several
/// boxes the one drawn last.
pub fn object_at(objs: &[Obj], page: usize, x: i32, y: i32, tol: i32) -> Option<Obj> {
    let inside = |o: &&Obj, t: i32| o.page == page && x >= o.x - t && x <= o.x + o.w + t && y >= o.y - t && y <= o.y + o.h + t;
    objs.iter().rev().find(|o| o.line.is_some() && inside(o, tol)).or_else(|| objs.iter().rev().find(|o| o.line.is_none() && inside(o, 0))).copied()
}

fn lim(v: i32, lo: i32, hi: i32) -> i32 {
    v.max(lo).min(hi.max(lo))
}

/// The rectangle (x, y, w, h) after handle `k` went by (`dx`, `dy`) on a
/// page of `pw` × `ph`: not smaller than `MIN`, not beyond the edges of
/// the page.  `keep`: a corner handle keeps the proportions.
pub fn sized(r: [i32; 4], k: u8, dx: i32, dy: i32, keep: bool, pw: i32, ph: i32) -> [i32; 4] {
    let (mut x0, mut y0, mut x1, mut y1) = (r[0], r[1], r[0] + r[2], r[1] + r[3]);
    let (left, right, top, bottom) = (matches!(k, 0 | 6 | 7), matches!(k, 2 | 3 | 4), matches!(k, 0 | 1 | 2), matches!(k, 4 | 5 | 6));
    // (what lies beyond the page already may stay there)
    let (ex0, ey0, ex1, ey1) = (x0.min(0), y0.min(0), x1.max(pw), y1.max(ph));
    if left {
        x0 = lim(x0 + dx, ex0, x1 - MIN);
    }
    if right {
        x1 = lim(x1 + dx, x0 + MIN, ex1).max(x0 + MIN);
    }
    if top {
        y0 = lim(y0 + dy, ey0, y1 - MIN);
    }
    if bottom {
        y1 = lim(y1 + dy, y0 + MIN, ey1).max(y0 + MIN);
    }
    if keep && k % 2 == 0 && r[2] > 0 && r[3] > 0 {
        // the side that went further leads; the corner across stays
        let (fw, fh) = ((x1 - x0) as f64 / r[2] as f64, (y1 - y0) as f64 / r[3] as f64);
        let f = if (fw - 1.0).abs() >= (fh - 1.0).abs() { fw } else { fh };
        let room_w = if left { x1 - ex0 } else { ex1 - x0 };
        let room_h = if top { y1 - ey0 } else { ey1 - y0 };
        let f = f.min(room_w as f64 / r[2] as f64).min(room_h as f64 / r[3] as f64).max(MIN as f64 / r[2].min(r[3]) as f64);
        let (w, h) = ((r[2] as f64 * f).round() as i32, (r[3] as f64 * f).round() as i32);
        if left {
            x0 = x1 - w;
        } else {
            x1 = x0 + w;
        }
        if top {
            y0 = y1 - h;
        } else {
            y1 = y0 + h;
        }
    }
    [x0, y0, x1 - x0, y1 - y0]
}

/// Does a corner handle keep the proportions of this object?  A picture
/// does, anything else does not; Shift turns it round.
fn keeps(e: &Editor, o: &Obj) -> bool {
    let pic = matches!(e.doc.els.get(o.el), Some(El::Code(Code::GBox(b))) if b.contents == Contents::Image);
    pic != SHIFT.with(|c| c.get())
}

/// Where a drag would put the object now: page and rectangle.
fn target(p: &Press, keep: bool) -> (usize, [i32; 4]) {
    let o = &p.obj;
    let (pw, ph) = p.paper;
    match p.part {
        Part::Body => {
            let nx = lim(o.x + p.to.1 - p.from.0, 0, pw - o.w);
            let ny = lim(o.y + p.to.2 - p.from.1, 0, ph - o.h);
            (p.to.0, [nx, ny, o.w, o.h])
        }
        Part::Handle(k) => (o.page, sized([o.x, o.y, o.w, o.h], k, p.to.1 - p.from.0, p.to.2 - p.from.1, keep, pw, ph)),
    }
}

// ================================================================ the model

/// Put the frame of a box at (`x`, `y`) of its page, in the terms of
/// what the box is attached to.  `g`: where the layout has it now.
/// `horiz` / `vert`: which of the two positions to set.
pub fn place_box(b: &mut GBox, g: &BoxGeom, x: i32, y: i32, horiz: bool, vert: bool) {
    let at = b.attach();
    if at == Attach::Char {
        return;
    }
    if horiz {
        if b.hpos == HPos::Full {
            // (as wide as it was between the margins)
            b.width = g.w;
            b.auto &= !2;
        }
        b.hpos = HPos::Set(x);
        (b.x.hcol, b.x.cols) = (false, (0, 0));
    }
    if !vert {
        return;
    }
    match at {
        Attach::Para => {
            // from the top of the paragraph, as far as it went
            let off = match b.vpos {
                VPos::Set(v) => v.max(0),
                _ => 0,
            };
            if !g.bumped {
                // (a box of 5.1 may stand higher than its distance says, where
                // that does not fit on the page)
                let down = if b.x.out { g.dy - g.cap.ext[2] } else { off + b.room_above(&g.opts) };
                b.vpos = b.vpos_for(&g.opts, down + y - g.y);
            }
        }
        Attach::Page => {
            if b.vpos == VPos::Full {
                b.height = g.h;
                b.auto &= !1;
            }
            // from the top edge of the page to the room around the box
            b.vpos = VPos::Set((y - g.opts.outside[2] - g.cap.ext[2]).max(0));
        }
        Attach::Fixed => b.vpos = VPos::Set(y),
        Attach::Char => {}
    }
}

/// Give a box the frame `r` (x, y, w, h) made with handle `k`: the sizes
/// that changed become set values (no longer automatic), and the place
/// is set where the frame would not stay otherwise.
pub fn size_box(b: &mut GBox, g: &BoxGeom, k: u8, r: [i32; 4]) {
    let (dw, dh) = (!matches!(k, 1 | 5) && r[2] != g.w, !matches!(k, 3 | 7) && r[3] != g.h);
    let horiz = r[0] != g.x || (dw && matches!(b.hpos, HPos::Right | HPos::Center | HPos::Full));
    let vert = r[1] != g.y || (dh && b.anchor == Anchor::Page && matches!(b.vpos, VPos::Center | VPos::Bottom | VPos::Full));
    place_box(b, g, r[0], r[1], horiz, vert);
    if dw {
        b.width = r[2];
        b.auto &= !2;
    }
    if dh {
        b.height = r[3];
        b.auto &= !1;
    }
    // (a height that is still automatic follows the new width)
    if b.auto & 1 != 0 {
        b.auto_height();
    }
}

/// Move a graphics line to (`x`, `y`): both positions become Set
/// Position, an automatic length the length it has.
pub fn place_line(l: &mut GLine, o: &Obj, x: i32, y: i32) {
    l.length = if l.vertical { o.h } else { o.w };
    (l.halign, l.valign) = (if l.vertical { 3 } else { 4 }, 4);
    (l.x, l.y) = (x, y);
}

/// Give a graphics line the ends of `r` (made with an end handle).
pub fn size_line(l: &mut GLine, o: &Obj, r: [i32; 4]) {
    if l.vertical {
        l.length = r[3];
        (l.valign, l.y) = (4, r[1]);
    } else {
        l.length = r[2];
        (l.halign, l.x) = (4, r[0]);
    }
    let _ = o;
}

/// The paragraph a box dropped at (`x`, `y`) of page `pg` belongs to:
/// where its first line starts and the top of that line.  None in a
/// table and where there is no line on that page.
fn para_at(wp: &Wp, pg: usize, x: i32, y: i32) -> Option<(usize, i32)> {
    let i = pagemode::index_at(wp, pg, x, y)?;
    let e = wp.ed_ref();
    let lines = &e.layout.lines;
    let mut li = e.layout.line_of(i);
    while li > 0 && lines[li - 1].term == LineEnd::Soft {
        li -= 1;
    }
    let l = lines.get(li)?;
    if l.page as usize != pg + 1 || crate::tables::table_at(&e.doc.els, l.start).is_some() {
        return None;
    }
    Some((l.start, l.y))
}

/// The drag is over: write the new place or size into the document, as
/// one step for Undo.  Returns the element the object is at now.
fn apply(wp: &mut Wp, p: &Press) -> Option<usize> {
    wp.ed().ensure_layout();
    let o = p.obj;
    let (pg, r) = target(p, keeps(wp.ed_ref(), &o));
    let mut at = o.el;
    let code = match wp.ed_ref().doc.els.get(o.el)? {
        El::Code(Code::GBox(b)) => {
            let mut b = (**b).clone();
            let g = wp.ed_ref().layout.boxes.iter().find(|g| g.el == o.el)?.clone();
            match p.part {
                Part::Handle(k) => size_box(&mut b, &g, k, r),
                Part::Body => match b.attach() {
                    Attach::Char => return None,
                    Attach::Para => {
                        let off = match b.vpos {
                            VPos::Set(v) if v > 0 => v + b.room_above(&g.opts),
                            _ => 0,
                        } + r[1] - g.y;
                        place_box(&mut b, &g, r[0], r[1], true, pg == o.page);
                        // above its paragraph or on another page: it goes
                        // to the paragraph it was dropped at
                        if pg != o.page || off < 0 || g.bumped {
                            if let Some((start, top)) = para_at(wp, pg, r[0], r[1]) {
                                b.vpos = b.vpos_for(&g.opts, r[1] - top - g.cap.ext[2]);
                                at = start;
                            }
                        }
                    }
                    Attach::Page => place_box(&mut b, &g, r[0], r[1], true, true),
                    Attach::Fixed => {
                        place_box(&mut b, &g, r[0], r[1], true, true);
                        if pg != o.page {
                            b.x.fixed_page = pg as u32 + 1;
                        }
                    }
                },
            }
            Code::GBox(Box::new(b))
        }
        El::Code(Code::GLine(l)) => {
            let mut l = l.clone();
            match p.part {
                Part::Body => place_line(&mut l, &o, r[0], r[1]),
                Part::Handle(_) => size_line(&mut l, &o, r),
            }
            Code::GLine(l)
        }
        _ => return None,
    };
    let e = wp.ed();
    if e.doc.els.get(o.el) == Some(&El::Code(code.clone())) && at == o.el {
        return Some(o.el);
    }
    e.snapshot();
    if at == o.el {
        e.doc.els[o.el] = El::Code(code);
    } else {
        // (the code goes to the start of the other paragraph)
        e.doc.els.remove(o.el);
        if at > o.el {
            at -= 1;
        }
        let c = e.cursor;
        e.doc.els.insert(at.min(e.doc.els.len()), El::Code(code));
        e.cursor = if c > o.el && c <= at { c - 1 } else if c <= o.el && c > at { c + 1 } else { c };
    }
    e.dirty();
    e.relayout();
    wp.after_edit();
    Some(at)
}

// ================================================================ the mouse

/// What the status line calls the object: `Figure 1`, `Horizontal Line`.
pub fn name_of(e: &Editor, el: usize) -> String {
    match e.doc.els.get(el) {
        Some(El::Code(Code::GBox(b))) => format!("{} {}", b.kind.name(), box_number(&e.layout, el)),
        Some(El::Code(Code::GLine(l))) => if l.vertical { "Vertical Line" } else { "Horizontal Line" }.to_string(),
        _ => String::new(),
    }
}

/// A mouse event at text cell (`col`, `row`) of the edit screen.  True:
/// it belonged to a box or a line and nothing else is to be done with it.
pub fn mouse(wp: &mut Wp, kind: MouseKind, col: usize, row: usize) -> bool {
    let (was, pressed) = ST.with(|s| {
        let s = s.borrow();
        (s.sel, s.press.is_some())
    });
    if was.is_none() && !matches!(kind, MouseKind::Down | MouseKind::Double) {
        return false;
    }
    if wp.has_screens() || !pagemode::active(wp) || was.is_some_and(|s| s.0 != wp.cur) {
        if was.is_some() {
            unselect(wp);
        }
        if wp.has_screens() || !pagemode::active(wp) {
            return false;
        }
    }
    let top = wp.doc_top();
    let in_window = row >= top && row < top + wp.doc_rows();
    if !in_window && !pressed {
        if kind == MouseKind::Down {
            unselect(wp);
        }
        return false;
    }
    wp.ed().ensure_layout();
    let Some(pt) = pagemode::paper_at_cell(wp, col, row) else {
        if kind != MouseKind::Drag {
            unselect(wp);
        }
        return pressed;
    };
    let tol = (NEAR / pt.scale.max(1e-6)) as i32;
    let sel = selected(wp).and_then(|el| obj_of(wp.ed_ref(), el));
    match kind {
        MouseKind::Down | MouseKind::Double => {
            let on_handle = sel.filter(|o| o.page == pt.page).and_then(|o| handle_at(&o, pt.x, pt.y, tol).map(|k| (o, Part::Handle(k))));
            let hit = on_handle.or_else(|| object_at(&objects(wp.ed_ref()), pt.page, pt.x, pt.y, tol).map(|o| (o, Part::Body)));
            let Some((o, part)) = hit else {
                // (elsewhere: the click is what it always was)
                unselect(wp);
                return false;
            };
            if kind == MouseKind::Double {
                unselect(wp);
                if o.line.is_some() {
                    crate::gfxui::edit_line_at(wp, o.el);
                } else {
                    crate::gboxui::edit_box_at(wp, o.el);
                }
                return true;
            }
            let roam = part == Part::Body && matches!(wp.ed_ref().doc.els.get(o.el), Some(El::Code(Code::GBox(b))) if matches!(b.attach(), Attach::Para | Attach::Fixed));
            ST.with(|s| {
                let s = &mut *s.borrow_mut();
                s.sel = Some((wp.cur, o.el));
                s.press = Some(Press { part, obj: o, from: (pt.x, pt.y), to: (pt.page, pt.x, pt.y), paper: (pt.w, pt.h), roam, moved: false });
            });
            let name = name_of(wp.ed_ref(), o.el);
            say(wp, name);
            true
        }
        MouseKind::Drag => {
            let Some(mut p) = ST.with(|s| s.borrow().press) else { return false };
            let o = p.obj;
            p.to = if pt.page == o.page || p.roam {
                (pt.page, pt.x, pt.y)
            } else {
                // (it stays on its page: as far as the edge)
                (o.page, pt.x, if pt.page > o.page { p.from.1 + p.paper.1 } else { p.from.1 - p.paper.1 })
            };
            if p.roam && pt.page != o.page {
                p.paper = (pt.w, pt.h);
            }
            let far = (START / pt.scale.max(1e-6)) as i32;
            if !p.moved && (p.to.0 != o.page || (p.to.1 - p.from.0).abs() > far || (p.to.2 - p.from.1).abs() > far) {
                p.moved = true;
                let char_box = matches!(wp.ed_ref().doc.els.get(o.el), Some(El::Code(Code::GBox(b))) if b.anchor == Anchor::Char);
                let name = name_of(wp.ed_ref(), o.el);
                say(
                    wp,
                    match p.part {
                        Part::Body if char_box => format!("{name} is attached to a character: it moves with its text only"),
                        Part::Body => format!("Move {name}: let go at the new place"),
                        Part::Handle(_) => format!("Size {name}: let go at the new size"),
                    },
                );
            }
            ST.with(|s| s.borrow_mut().press = Some(p));
            true
        }
        MouseKind::Up => {
            let Some(p) = ST.with(|s| s.borrow_mut().press.take()) else { return false };
            if p.moved {
                match apply(wp, &p) {
                    Some(el) => {
                        ST.with(|s| s.borrow_mut().sel = Some((wp.cur, el)));
                        let name = name_of(wp.ed_ref(), el);
                        say(wp, name);
                    }
                    // (a box at a character: what was said stays)
                    None => {}
                }
            }
            true
        }
        _ => false,
    }
}

/// A key while a box or a line is picked.  True: the key was for it
/// (Esc lets it go, Del deletes it); any other key lets it go and is the
/// key it always was.
pub fn key(wp: &mut Wp, i: &Input) -> bool {
    if !live() {
        return false;
    }
    let sel = selected(wp);
    unselect(wp);
    let Some(el) = sel.filter(|_| !wp.has_screens() && pagemode::active(wp)) else { return false };
    match i {
        Input::Func(Func::Cancel | Func::Esc) => true,
        Input::Func(Func::Del | Func::Backspace) => {
            delete(wp, el);
            true
        }
        _ => false,
    }
}

/// Delete the code of a box or a line as a code under the cursor is
/// deleted: asked for first unless Reveal Codes shows it.
fn delete(wp: &mut Wp, el: usize) {
    let is = move |wp: &Wp| matches!(wp.ed_ref().doc.els.get(el), Some(El::Code(Code::GBox(_) | Code::GLine(_))));
    if !is(wp) {
        return;
    }
    if wp.ed_ref().reveal {
        wp.ed().delete_at(el);
        wp.after_edit();
        return;
    }
    let El::Code(c) = &wp.ed_ref().doc.els[el] else { return };
    // (with the number of the box, as Reveal Codes shows it)
    let q = format!("Delete {}?", crate::reveal::code_text(c).replacen(":#;", &format!(":{};", box_number(&wp.ed_ref().layout, el)), 1));
    wp.push(crate::screens::YesNo::new(&q, false, move |wp, yes| {
        if yes && is(wp) {
            wp.ed().delete_at(el);
        }
        wp.after_edit();
        None
    }));
}

// ================================================================ the picture

/// Draw the handles of what is picked and, during a drag, the outline of
/// where it goes.  `at`: the pixel of a point (page, x, y) of the paper;
/// `put`: set a pixel.
pub fn paint(wp: &Wp, at: &dyn Fn(usize, i32, i32) -> Option<(i32, i32)>, put: &mut dyn FnMut(i32, i32, u32)) {
    if wp.has_screens() {
        return;
    }
    let Some(o) = selected(wp).and_then(|el| obj_of(wp.ed_ref(), el)) else { return };
    if let Some(p) = ST.with(|s| s.borrow().press).filter(|p| p.moved) {
        let char_box = p.part == Part::Body && matches!(wp.ed_ref().doc.els.get(o.el), Some(El::Code(Code::GBox(b))) if b.anchor == Anchor::Char);
        let (pg, r) = target(&p, keeps(wp.ed_ref(), &o));
        if let (false, Some((x0, y0)), Some((x1, y1))) = (char_box, at(pg, r[0], r[1]), at(pg, r[0] + r[2], r[1] + r[3])) {
            let ink = |k: i32| if k.rem_euclid(8) < 4 { 0x00_0000 } else { 0xFF_FFFF };
            for xx in x0..=x1 {
                put(xx, y0, ink(xx));
                put(xx, y1, ink(xx));
            }
            for yy in y0..=y1 {
                put(x0, yy, ink(yy));
                put(x1, yy, ink(yy));
            }
        }
    }
    for (_, hx, hy) in handles(&o) {
        let Some((cx, cy)) = at(o.page, hx, hy) else { continue };
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                put(cx + dx, cy + dy, if dx.abs() == 4 || dy.abs() == 4 { 0xFF_FFFF } else { 0x00_0000 });
            }
        }
    }
}

#[cfg(test)]
#[path = "gfxmouse_tests.rs"]
mod tests;
