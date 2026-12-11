//! Framed windows (6.2: the Window menu; Ctrl-F3, 1 Window): every open
//! document is maximized, in a frame with a title line, or minimized.  A
//! frame is moved by its title line and sized by its lower right corner;
//! Tile and Cascade are arrangements of frames.  While the current document
//! is in a frame the screen below the bars is a desktop with the frames of
//! all documents; the status line stays on the last row.

use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::{MenuLine, Prompt};
use crate::ui::{MouseKind, Outcome, Screen, ScreenKind, Wp, NDOCS};
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Max,
    Frame,
    Min,
}

/// The window of a document: its state and the place of its frame
/// (`y` counts from the first row below the bars; `w` 0 = not placed yet).
#[derive(Clone, Copy, Debug)]
pub struct Win {
    pub mode: Mode,
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

const NONE: Win = Win { mode: Mode::Max, x: 0, y: 0, w: 0, h: 0 };
const MIN_W: usize = 14;
const MIN_H: usize = 3;
/// A minimized window.
const ICON_W: usize = 22;
const ICON_H: usize = 3;
/// `Wp::tile_mode` when the frames were placed by hand.
const BY_HAND: u8 = 3;

struct St {
    win: [Win; NDOCS],
    /// The `tile_mode` the frames were last arranged for.
    applied: u8,
    /// The documents from the lowest frame to the one on top.
    order: Vec<usize>,
    /// The mouse holds a frame: document, sizing, where in the title line.
    grab: Option<(usize, bool, usize)>,
}

thread_local! {
    static ST: RefCell<St> = const { RefCell::new(St { win: [NONE; NDOCS], applied: 0, order: Vec::new(), grab: None }) };
}

/// First row and number of rows of the desktop.
pub(crate) fn area(wp: &Wp) -> (usize, usize) {
    let top = wp.doc_top();
    (top, wp.rows.saturating_sub(top + 1))
}

fn shown(wp: &Wp, k: usize) -> bool {
    k == wp.cur || wp.doc_in_use(k)
}

/// `Wp::tile_mode` set from elsewhere (a macro, the menus): 0 maximizes
/// every window, 1 tiles, 2 cascades.
fn sync(wp: &Wp) {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        if s.applied == wp.tile_mode {
            return;
        }
        s.applied = wp.tile_mode;
        let docs: Vec<usize> = (0..NDOCS).filter(|&k| shown(wp, k)).collect();
        let (n, cols, (_, avail)) = (docs.len(), wp.cols, area(wp));
        match wp.tile_mode {
            0 => s.win.iter_mut().for_each(|w| w.mode = Mode::Max),
            1 => {
                // side by side from four documents on, else one below the other
                let nc = if n <= 3 { 1 } else if n <= 6 { 2 } else { 3 };
                let nr = n.div_ceil(nc);
                for (i, &k) in docs.iter().enumerate() {
                    let (c, r) = (i % nc, i / nc);
                    let (x0, x1) = (c * cols / nc, (c + 1) * cols / nc);
                    let (y0, y1) = (r * avail / nr, (r + 1) * avail / nr);
                    s.win[k] = Win { mode: Mode::Frame, x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
                }
            }
            2 => {
                // each one a step to the right and down, the current one on top
                let mut v: Vec<usize> = docs.iter().copied().filter(|&k| k != wp.cur).collect();
                v.push(wp.cur);
                let step = n.saturating_sub(1);
                for (i, &k) in v.iter().enumerate() {
                    s.win[k] = Win { mode: Mode::Frame, x: 2 * i, y: i, w: cols.saturating_sub(2 * step), h: avail.saturating_sub(step) };
                }
                s.order = v;
            }
            _ => {}
        }
    });
}

/// Is the screen a desktop of frames now?  (Not with the split screen or
/// Reveal Codes: those show the current document maximized.)
pub fn active(wp: &Wp) -> bool {
    if wp.split.is_some() || wp.ed_ref().reveal {
        return false;
    }
    sync(wp);
    let (_, avail) = area(wp);
    avail >= MIN_H && wp.cols >= MIN_W && ST.with(|s| s.borrow().win[wp.cur].mode != Mode::Max)
}

/// Is the current document in a frame?  (As last arranged, without
/// arranging: for the bars that decide where the desktop begins.)
pub fn framed_now(wp: &Wp) -> bool {
    ST.with(|s| s.try_borrow().is_ok_and(|s| if s.applied != wp.tile_mode { wp.tile_mode != 0 } else { s.win[wp.cur].mode != Mode::Max }))
}

pub fn mode(wp: &Wp, k: usize) -> Mode {
    sync(wp);
    ST.with(|s| s.borrow().win[k].mode)
}

/// The frame of document `k` on the screen: column, row, width, height.
pub fn rect(wp: &Wp, k: usize) -> Option<(usize, usize, usize, usize)> {
    sync(wp);
    let (top, avail) = area(wp);
    let win = ST.with(|s| s.borrow().win[k]);
    match win.mode {
        Mode::Max => None,
        Mode::Frame => {
            let (w, h) = (if win.w == 0 { wp.cols } else { win.w.clamp(MIN_W, wp.cols) }, if win.w == 0 { avail } else { win.h.clamp(MIN_H, avail) });
            Some((win.x.min(wp.cols - w), top + win.y.min(avail - h), w, h))
        }
        Mode::Min => {
            // the minimized windows stand side by side on the lowest rows
            let slot = (0..k).filter(|&d| shown(wp, d) && ST.with(|s| s.borrow().win[d].mode == Mode::Min)).count();
            let (w, per) = (ICON_W.min(wp.cols), (wp.cols / ICON_W).max(1));
            let up = (slot / per + 1) * ICON_H;
            Some(((slot % per) * w, top + avail.saturating_sub(up.min(avail)), w, ICON_H.min(avail)))
        }
    }
}

/// The text area of the current document when it is in a frame.
pub fn inner(wp: &Wp) -> Option<(usize, usize, usize, usize)> {
    if !active(wp) {
        return None;
    }
    rect(wp, wp.cur).map(|(x, y, w, h)| (x + 1, y + 1, w - 2, h - 2))
}

/// A screen cell as the cell of the unframed document window it stands
/// for; None outside the text of the current frame.
pub fn to_doc(wp: &Wp, col: usize, row: usize) -> Option<(usize, usize)> {
    match inner(wp) {
        None => Some((col, row)),
        Some((x, y, w, h)) => (col >= x && col < x + w && row >= y && row < y + h).then(|| (col - x, row - y + wp.doc_top())),
    }
}

/// The frames to draw, the lowest first, the current one last.
fn stack(wp: &Wp) -> Vec<usize> {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        for k in 0..NDOCS {
            if !s.order.contains(&k) {
                s.order.push(k);
            }
        }
        s.order.retain(|&k| k != wp.cur);
        s.order.push(wp.cur);
        s.order.iter().copied().filter(|&k| shown(wp, k) && s.win[k].mode != Mode::Max).collect()
    })
}

fn title(wp: &Wp, k: usize) -> String {
    let name = wp.docs[k].path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
    format!("{}-{}", k + 1, name.unwrap_or_else(|| "(Untitled)".into()))
}

pub fn draw(wp: &Wp, g: &mut Grid) {
    let (top, avail) = area(wp);
    for r in top..(top + avail).min(g.rows) {
        g.fill_row(r, 0, g.cols, '▒', wp.theme.normal);
    }
    for k in stack(wp) {
        if let Some(r) = rect(wp, k) {
            draw_frame(wp, g, k, r);
        }
    }
}

fn draw_frame(wp: &Wp, g: &mut Grid, k: usize, (x, y, w, h): (usize, usize, usize, usize)) {
    let on = k == wp.cur;
    let th = wp.theme_for(k);
    let st = if on { th.block } else { th.normal };
    let ch: [char; 6] = if on { ['╔', '═', '╗', '║', '╚', '╝'] } else { ['┌', '─', '┐', '│', '└', '┘'] };
    let (x1, y1) = (x + w - 1, y + h - 1);
    g.fill_row(y, x, x1, ch[1], st);
    g.fill_row(y1, x, x1, ch[1], st);
    for r in y + 1..y1 {
        g.put(x, r, ch[3], st);
        g.put(x1, r, ch[3], st);
    }
    for (c, r, n) in [(x, y, 0), (x1, y, 2), (x, y1, 4), (x1, y1, 5)] {
        g.put(c, r, ch[n], st);
    }
    // the controls: close at the left; minimize and maximize at the right
    let min = mode(wp, k) == Mode::Min;
    g.put(x + 1, y, '•', st);
    if !min {
        g.put(x1 - 2, y, '▼', st);
    }
    g.put(x1 - 1, y, '▲', st);
    let room = w.saturating_sub(10);
    let t: String = title(wp, k).chars().take(room).collect();
    if !t.is_empty() {
        g.text(x + (w - t.chars().count() - 2) / 2, y, &format!(" {t} "), st);
    }
    // the text, drawn as a screen of its own and set into the frame
    let (iw, ih) = (w - 2, h - 2);
    if iw == 0 || ih == 0 {
        return;
    }
    let mut sub = Grid::new(iw, ih, th.normal);
    let n0 = wp.hits.borrow().len();
    let cur = wp.draw_doc(&mut sub, k, 0, ih, on);
    for hit in wp.hits.borrow_mut().iter_mut().skip(n0) {
        (hit.row, hit.c0, hit.c1) = (hit.row + y + 1, hit.c0 + x + 1, hit.c1 + x + 1);
    }
    for r in 0..ih {
        for c in 0..iw {
            if let (Some(cell), true) = (sub.get(c, r), y + 1 + r < g.rows && x + 1 + c < g.cols) {
                g.cells[(y + 1 + r) * g.cols + x + 1 + c] = *cell;
            }
        }
    }
    if on {
        g.cursor = cur.map(|(c, r)| (c + x + 1, r + y + 1));
        // the scroll bars take the right and the lower line of the frame
        if wp.settings.scroll_bar {
            wp.draw_vscroll(g, x1, y + 1, ih);
        }
        crate::viewbars::draw(wp, g);
    }
}

fn set(k: usize, f: impl FnOnce(&mut Win)) {
    ST.with(|s| f(&mut s.borrow_mut().win[k]));
}

/// After a window changed: `tile_mode` says whether any is framed, and
/// the cursor stays in view.
fn changed(wp: &mut Wp) {
    let any = ST.with(|s| {
        let mut s = s.borrow_mut();
        let any = (0..NDOCS).any(|k| s.win[k].mode != Mode::Max && shown(wp, k));
        s.applied = if any { BY_HAND } else { 0 };
        any
    });
    wp.tile_mode = if any { BY_HAND } else { 0 };
    rescroll(wp);
}

fn rescroll(wp: &mut Wp) {
    let (rows, cols) = (wp.doc_rows(), wp.doc_cols() as i32);
    let e = wp.ed();
    e.ensure_layout();
    crate::ui::scroll_into_view(e, rows, cols);
}

pub fn minimize(wp: &mut Wp) {
    sync(wp);
    set(wp.cur, |w| w.mode = Mode::Min);
    changed(wp);
}

pub fn frame(wp: &mut Wp) {
    sync(wp);
    set(wp.cur, |w| w.mode = Mode::Frame);
    changed(wp);
}

pub fn maximize(wp: &mut Wp) {
    sync(wp);
    set(wp.cur, |w| w.mode = Mode::Max);
    changed(wp);
}

pub fn tile(wp: &mut Wp) {
    arrange(wp, 1);
}

pub fn cascade(wp: &mut Wp) {
    arrange(wp, 2);
}

fn arrange(wp: &mut Wp, how: u8) {
    ST.with(|s| s.borrow_mut().applied = u8::MAX);
    wp.tile_mode = how;
    sync(wp);
    rescroll(wp);
}

/// Window, Next and Previous: the next document in use, up or down.
pub fn next(wp: &mut Wp, back: bool) {
    let n = wp.docs.len();
    match (1..n).map(|d| if back { (wp.cur + n - d) % n } else { (wp.cur + d) % n }).find(|&k| wp.doc_in_use(k)) {
        Some(k) => {
            let _ = wp.switch_to(k);
        }
        None => wp.flash("No other document is open"),
    }
}

/// Window, Move and Size with the keyboard: the arrow keys, then Enter.
pub fn move_keys(wp: &mut Wp) {
    by_keys(wp, false);
}

pub fn size_keys(wp: &mut Wp) {
    by_keys(wp, true);
}

fn by_keys(wp: &mut Wp, size: bool) {
    sync(wp);
    if mode(wp, wp.cur) != Mode::Frame {
        set(wp.cur, |w| w.mode = Mode::Frame);
        changed(wp);
    }
    if !active(wp) {
        return wp.flash("Leave Reveal Codes and the split screen first");
    }
    // (a frame that was never placed gets the place it is shown at)
    let Some((x, y, w, h)) = rect(wp, wp.cur) else { return };
    let top = area(wp).0;
    set(wp.cur, |win| (win.x, win.y, win.w, win.h) = (x, y - top, w, h));
    let orig = ST.with(|s| s.borrow().win[wp.cur]);
    wp.push(Box::new(ByKeys { k: wp.cur, size, orig }));
}

/// Put the frame of `k` at a new place or give it a new size, kept on the screen.
pub(crate) fn place(wp: &mut Wp, k: usize, x: i32, y: i32, w: i32, h: i32) {
    let (_, avail) = area(wp);
    let (cols, avail) = (wp.cols as i32, avail as i32);
    let (w, h) = (w.clamp(MIN_W as i32, cols), h.clamp(MIN_H as i32, avail));
    let (x, y) = (x.clamp(0, cols - w), y.clamp(0, avail - h));
    set(k, |win| (win.x, win.y, win.w, win.h) = (x as usize, y as usize, w as usize, h as usize));
    rescroll(wp);
}

struct ByKeys {
    k: usize,
    size: bool,
    orig: Win,
}

impl Screen for ByKeys {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let (dx, dy) = match i {
            Input::Func(Func::Left) => (-1, 0),
            Input::Func(Func::Right) => (1, 0),
            Input::Func(Func::Up) => (0, -1),
            Input::Func(Func::Down) => (0, 1),
            Input::Func(Func::Enter | Func::Exit) => return Outcome::Close,
            Input::Func(Func::Cancel | Func::Esc) => {
                let (k, orig) = (self.k, self.orig);
                set(k, |w| *w = orig);
                rescroll(wp);
                return Outcome::Close;
            }
            _ => return Outcome::Keep,
        };
        let w = ST.with(|s| s.borrow().win[self.k]);
        let (x, y, ww, h) = (w.x as i32, w.y as i32, w.w as i32, w.h as i32);
        if self.size {
            place(wp, self.k, x, y, ww + dx, h + dy);
        } else {
            place(wp, self.k, x + dx, y + dy, ww, h);
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
        g.text(0, row, if self.size { "Size: arrow keys change the window; Enter when done" } else { "Move: arrow keys move the window; Enter when done" }, wp.theme.normal);
    }
}

/// Ctrl-F3, 1 Window as it was in 5.1: the lines of the upper window.
pub fn split_prompt(wp: &mut Wp) {
    let p = split_screen(wp);
    wp.push(p);
}

fn split_screen(wp: &Wp) -> Box<dyn Screen> {
    Prompt::new("Number of lines in this window:", &wp.doc_rows().to_string(), |wp, s| {
        if let Some(n) = s.and_then(|s| s.trim().parse::<usize>().ok()) {
            wp.set_window(n);
        }
        None
    })
}

/// Ctrl-F3, 1 in the 6.2 interface: the box Window.
pub fn window_box() -> Box<dyn Screen> {
    // (Split Screen is not in 6.2's box: the View and Window menus have it)
    let items = ["~Minimize", "~Frame", "Ma~ximize", "~Tile", "~Cascade", "~Next", "~Previous", "S~witch to...", "Mo~ve", "~Size"];
    MenuLine::new(&items, |wp, k| {
        match k {
            0 => minimize(wp),
            1 => frame(wp),
            2 => maximize(wp),
            3 => tile(wp),
            4 => cascade(wp),
            5 => next(wp, false),
            6 => next(wp, true),
            7 => crate::doclist::open(wp),
            8 => move_keys(wp),
            _ => size_keys(wp),
        }
        None
    })
    .title62("Window")
    .keys62("123456789S")
}

/// The mouse on the desktop of frames; true = the click is used up.
pub fn mouse(wp: &mut Wp, kind: MouseKind, col: usize, row: usize) -> bool {
    if !active(wp) {
        ST.with(|s| s.borrow_mut().grab = None);
        return false;
    }
    let (top, avail) = area(wp);
    if let Some((k, size, dx)) = ST.with(|s| s.borrow().grab) {
        match kind {
            MouseKind::Drag => {
                let w = ST.with(|s| s.borrow().win[k]);
                let (c, r) = (col as i32, row as i32 - top as i32);
                if size {
                    place(wp, k, w.x as i32, w.y as i32, c + 1 - w.x as i32, r + 1 - w.y as i32);
                } else {
                    place(wp, k, c - dx as i32, r, w.w as i32, w.h as i32);
                }
            }
            MouseKind::Up => ST.with(|s| s.borrow_mut().grab = None),
            _ => {}
        }
        return true;
    }
    if row < top || row >= top + avail {
        return false;
    }
    let at = stack(wp).into_iter().rev().find_map(|k| rect(wp, k).filter(|&(x, y, w, h)| col >= x && col < x + w && row >= y && row < y + h).map(|r| (k, r)));
    let Some((k, (x, y, w, h))) = at else { return kind != MouseKind::Up };
    let (x1, y1) = (x + w - 1, y + h - 1);
    let inside = col > x && col < x1 && row > y && row < y1;
    if inside && k == wp.cur {
        return false;
    }
    if !matches!(kind, MouseKind::Down | MouseKind::Double) {
        return kind != MouseKind::Up;
    }
    // the scroll bars of the current frame have areas of their own
    if k == wp.cur && wp.settings.scroll_bar && col == x1 && row > y && row < y1 {
        return false;
    }
    // (refused from a footnote, header …: the click does nothing more)
    if k != wp.cur && !wp.switch_to(k) {
        return true;
    }
    let m = mode(wp, k);
    if row == y && col == x + 1 {
        wp.input(Input::Func(Func::Exit));
    } else if row == y && col == x1 - 2 && m == Mode::Frame {
        minimize(wp);
    } else if row == y && col == x1 - 1 {
        if m == Mode::Min { frame(wp) } else { maximize(wp) }
    } else if m == Mode::Min && kind == MouseKind::Double {
        frame(wp);
    } else if row == y && kind == MouseKind::Double {
        maximize(wp);
    } else if m == Mode::Frame && (row == y || (row == y1 && col == x1)) {
        // held by the title line (move) or the lower right corner (size)
        let top = area(wp).0;
        set(k, |win| (win.x, win.y, win.w, win.h) = (x, y - top, w, h));
        ST.with(|s| {
            let mut s = s.borrow_mut();
            s.grab = Some((k, row == y1, col - x));
            s.applied = BY_HAND;
        });
        wp.tile_mode = BY_HAND;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(wp: &Wp) -> Vec<String> {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
    }

    fn typed(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn two_docs() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        typed(&mut wp, "first document");
        assert!(wp.switch_to(1));
        typed(&mut wp, "second document");
        wp
    }

    #[test]
    fn the_ruler_between_two_windows_points_at_the_current_one() {
        let mut wp = two_docs();
        // the cursor in the lower window (Doc 2): the triangles point down
        wp.set_window(10);
        let ruler = |wp: &Wp| {
            let t = lines(wp);
            t.iter().find(|l| l.contains('▲') || l.contains('▼')).cloned().unwrap_or_else(|| panic!("{t:#?}"))
        };
        let r = ruler(&wp);
        assert!(r.contains('▼') && !r.contains('▲'), "{r}");
        // in the upper window (Doc 1): up
        assert!(wp.switch_to(0));
        let r = ruler(&wp);
        assert!(r.contains('▲') && !r.contains('▼'), "{r}");
        // Reveal Codes: up, also in Doc 2
        assert!(wp.switch_to(1));
        wp.input(Input::Func(Func::RevealCodes));
        let r = ruler(&wp);
        assert!(r.contains('▲') && !r.contains('▼'), "{r}");
    }

    #[test]
    fn frame_minimize_and_maximize() {
        let mut wp = two_docs();
        frame(&mut wp);
        let t = lines(&wp);
        // the frame fills the screen above the status line; the other document stays maximized, unseen
        assert!(t[0].starts_with("╔•═") && t[0].contains(" 2-(Untitled) ") && t[0].ends_with("▼▲╗"), "{t:?}");
        assert!(t[1].starts_with('║') && t[1].contains("second document") && t[23].starts_with('╚') && t[24].contains("Doc 2"), "{t:?}");
        assert_eq!((wp.doc_rows(), wp.doc_cols(), wp.tile_mode), (22, 78, 3));
        minimize(&mut wp);
        let t = lines(&wp);
        assert!(t[21].starts_with("╔•") && t[21].contains("2-(Untitled)") && t[21][..t[21].find('╗').unwrap()].ends_with('▲') && t[0].starts_with('▒'), "{t:?}");
        assert_eq!(mode(&wp, 1), Mode::Min);
        maximize(&mut wp);
        let t = lines(&wp);
        assert!(t[0].contains("second document") && wp.tile_mode == 0 && wp.doc_rows() == 24, "{t:?}");
    }

    #[test]
    fn tile_and_cascade_place_frames() {
        let mut wp = two_docs();
        tile(&mut wp);
        let t = lines(&wp);
        assert!(t[0].starts_with('┌') && t[0].contains(" 1-(Untitled) ") && t[1].contains("first document"), "{t:?}");
        assert!(t[12].starts_with('╔') && t[12].contains(" 2-(Untitled) ") && t[13].contains("second document"), "{t:?}");
        assert_eq!(wp.doc_rows(), 10);
        cascade(&mut wp);
        let t = lines(&wp);
        assert!(t[0].starts_with("┌•") && t[0].contains("1-(Untitled)") && t[1].starts_with("│ ╔•") && t[2].contains("second document"), "{t:?}");
        assert_eq!((wp.doc_rows(), wp.doc_cols()), (21, 76));
        // a macro or a menu that sets the arrangement is followed
        wp.tile_mode = 0;
        assert!(!active(&wp) && lines(&wp)[0].contains("second document"));
    }

    #[test]
    fn the_keyboard_moves_and_sizes_a_frame() {
        let mut wp = two_docs();
        frame(&mut wp);
        size_keys(&mut wp);
        assert!(lines(&wp)[24].starts_with("Size:"));
        for _ in 0..20 {
            wp.input(Input::Func(Func::Left));
        }
        for _ in 0..10 {
            wp.input(Input::Func(Func::Up));
        }
        wp.input(Input::Func(Func::Enter));
        assert_eq!(rect(&wp, 1), Some((0, 0, 60, 14)));
        move_keys(&mut wp);
        for _ in 0..5 {
            wp.input(Input::Func(Func::Right));
            wp.input(Input::Func(Func::Down));
        }
        wp.input(Input::Func(Func::Enter));
        assert_eq!(rect(&wp, 1), Some((5, 5, 60, 14)));
        let t = lines(&wp);
        assert!(t[5].chars().skip(5).collect::<String>().starts_with("╔•") && t[6].contains("second document") && t[4].starts_with('▒'), "{t:?}");
        // it stays on the screen, and Cancel puts it back
        move_keys(&mut wp);
        for _ in 0..50 {
            wp.input(Input::Func(Func::Right));
        }
        assert_eq!(rect(&wp, 1), Some((20, 5, 60, 14)));
        wp.input(Input::Func(Func::Cancel));
        assert_eq!(rect(&wp, 1), Some((5, 5, 60, 14)));
        assert!(!wp.has_screens());
    }

    #[test]
    fn the_mouse_moves_sizes_and_switches() {
        let mut wp = two_docs();
        tile(&mut wp);
        let _ = lines(&wp);
        // a click in the other frame goes to that document; the next one sets the cursor
        wp.mouse(MouseKind::Down, 5, 1);
        assert_eq!(wp.cur, 0);
        wp.mouse(MouseKind::Up, 5, 1);
        let t = lines(&wp);
        let col = t[1].chars().collect::<Vec<_>>().windows(5).position(|w| w == ['f', 'i', 'r', 's', 't']).unwrap();
        wp.mouse(MouseKind::Down, col + 2, 1);
        wp.mouse(MouseKind::Up, col + 2, 1);
        assert_eq!(wp.ed_ref().cursor, 2);
        // the lower right corner sizes, the title line moves
        wp.mouse(MouseKind::Down, 79, 11);
        wp.mouse(MouseKind::Drag, 49, 7);
        wp.mouse(MouseKind::Up, 49, 7);
        assert_eq!(rect(&wp, 0), Some((0, 0, 50, 8)));
        wp.mouse(MouseKind::Down, 10, 0);
        wp.mouse(MouseKind::Drag, 14, 2);
        wp.mouse(MouseKind::Up, 14, 2);
        assert_eq!(rect(&wp, 0), Some((4, 2, 50, 8)));
        assert_eq!(wp.ed_ref().block_anchor, None);
        // the controls: minimize, restore, maximize; a double click on a title maximizes
        wp.mouse(MouseKind::Down, 4 + 47, 2);
        assert_eq!(mode(&wp, 0), Mode::Min);
        let (x, y, w, _) = rect(&wp, 0).unwrap();
        wp.mouse(MouseKind::Down, x + w - 2, y);
        assert_eq!(mode(&wp, 0), Mode::Frame);
        wp.mouse(MouseKind::Down, 4 + 48, 2);
        assert_eq!(mode(&wp, 0), Mode::Max);
        assert!(lines(&wp)[0].contains("first document"));
        assert!(wp.switch_to(1));
        let _ = lines(&wp);
        wp.mouse(MouseKind::Double, 30, 12);
        assert_eq!((mode(&wp, 1), wp.tile_mode), (Mode::Max, 0));
    }

    #[test]
    fn the_window_box_of_6_2_and_the_5_1_prompt() {
        let mut wp = two_docs();
        // 5.1: Ctrl-F3, 1 asks for the number of lines
        wp.input(Input::Func(Func::Screen));
        typed(&mut wp, "1");
        assert!(lines(&wp)[24].starts_with("Number of lines in this window:"));
        wp.input(Input::Func(Func::Cancel));
        assert!(!wp.has_screens());
        crate::dlg::set(true);
        wp.input(Input::Func(Func::Screen));
        typed(&mut wp, "1");
        let t = lines(&wp).join("\n");
        for w in ["═ Window ═", "1. Minimize", "2. Frame", "3. Maximize", "4. Tile", "5. Cascade", "6. Next", "7. Previous", "8. Switch to...", "9. Move", "S. Size"] {
            assert!(t.contains(w), "no {w} in\n{t}");
        }
        typed(&mut wp, "2");
        assert!(!wp.has_screens() && mode(&wp, 1) == Mode::Frame && lines(&wp)[1].starts_with("╔•"));
        wp.input(Input::Func(Func::Screen));
        typed(&mut wp, "17");
        assert_eq!(wp.cur, 0);
        wp.input(Input::Func(Func::Screen));
        typed(&mut wp, "16");
        assert_eq!(wp.cur, 1);
        wp.input(Input::Func(Func::Screen));
        typed(&mut wp, "1s");
        assert!(lines(&wp)[24].starts_with("Size:"));
        wp.input(Input::Func(Func::Enter));
        wp.input(Input::Func(Func::Screen));
        typed(&mut wp, "13");
        assert_eq!(mode(&wp, 1), Mode::Max);
        crate::dlg::set(false);
    }
}
