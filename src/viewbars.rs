//! The horizontal scroll bar (6.2: View menu, Screen Setup) and the Alt
//! key that opens the menu bar.
//!
//! The bar stands on the row above the status line (in a framed window:
//! on the lower line of the frame).  It shows which part of the width of
//! the page is on the screen; a click or a drag moves the view without
//! moving the cursor, and the next key brings the view back to the cursor.

use crate::grid::Grid;
use crate::ui::{MouseKind, Wp};
use std::cell::Cell;

thread_local! {
    static HELD: Cell<bool> = const { Cell::new(false) };
}

/// Is the bar shown now?  (Not in Page Mode, Reveal Codes or the split screen.)
fn on(wp: &Wp) -> bool {
    wp.settings.hscroll_bar && wp.split.is_none() && !wp.ed_ref().reveal
}

/// Rows the bar takes between the document and the status line.
pub fn rows(wp: &Wp) -> usize {
    usize::from(on(wp) && !crate::frames::active(wp) && !crate::pagemode::active(wp) && wp.rows > wp.doc_top() + 4)
}

/// Where the bar is: row, first column, width.
fn place(wp: &Wp) -> Option<(usize, usize, usize)> {
    if !on(wp) {
        return None;
    }
    if let Some((x, y, w, h)) = crate::frames::inner(wp) {
        return (w >= 5).then_some((y + h, x, w));
    }
    (rows(wp) > 0 && wp.doc_cols() >= 5).then(|| (wp.doc_top() + wp.doc_rows(), crate::bbar::doc_x(wp), wp.doc_cols()))
}

/// The columns the view can start at: the first and the last one.
fn range(wp: &Wp) -> (i32, i32) {
    let e = wp.ed_ref();
    let cols = wp.doc_cols() as i32;
    let lm = (e.doc.init.left / crate::layout::COL_WPU - 1).max(0);
    let widest = e.layout.lines.iter().filter_map(|l| l.cells.last().map(|c| c.col + 1)).max().unwrap_or(0);
    let page = (e.doc.init.page_width / crate::layout::COL_WPU + 1).max(widest + lm + 1);
    if cols >= page {
        return (e.left_col, e.left_col);
    }
    (0, page - cols)
}

/// The thumb: first cell and length on a track of `track` cells.
fn thumb(wp: &Wp, track: usize) -> (usize, usize) {
    let (a, b) = range(wp);
    if b <= a || track < 2 {
        return (0, track);
    }
    let (cols, span) = (wp.doc_cols() as i32, b - a);
    let len = ((track as i32 * cols) / (cols + span)).clamp(1, track as i32 - 1);
    let pos = (wp.ed_ref().left_col.clamp(a, b) - a) * (track as i32 - len) / span;
    (pos as usize, len as usize)
}

pub fn draw(wp: &Wp, g: &mut Grid) {
    let Some((row, x, w)) = place(wp) else { return };
    if row >= g.rows {
        return;
    }
    let st = wp.theme.block;
    let track = w - 2;
    let (pos, len) = thumb(wp, track);
    g.put(x, row, '◄', st);
    g.put(x + w - 1, row, '►', st);
    for c in 0..track {
        g.put(x + 1 + c, row, if c >= pos && c < pos + len { '█' } else { '░' }, st);
    }
}

/// A click or a drag on the bar; true = it was for the bar.
pub fn mouse(wp: &mut Wp, kind: MouseKind, col: usize, row: usize) -> bool {
    if kind == MouseKind::Up {
        return HELD.with(|h| h.replace(false));
    }
    let Some((r, x, w)) = place(wp) else { return false };
    let held = HELD.with(|h| h.get());
    let on_bar = row == r && col >= x && col < x + w;
    match kind {
        MouseKind::Down | MouseKind::Double if on_bar => HELD.with(|h| h.set(true)),
        MouseKind::Drag if held => {}
        _ => return false,
    }
    let (a, b) = range(wp);
    let track = (w - 2) as i32;
    let left = wp.ed_ref().left_col;
    let to = if kind != MouseKind::Drag && col == x {
        left - 8
    } else if kind != MouseKind::Drag && col == x + w - 1 {
        left + 8
    } else {
        // the place on the track is the place in the width
        let c = (col as i32 - x as i32 - 1).clamp(0, track - 1);
        a + c * (b - a) / (track - 1).max(1)
    };
    wp.ed().left_col = to.clamp(a, b.max(a));
    true
}

/// "Alt Key Activates Menus" (6.2 Screen Setup): Alt pressed and let go
/// with no other key or click in between opens the menu bar.
#[derive(Default)]
pub struct AltTap {
    armed: bool,
}

impl AltTap {
    /// A key went down (`alt`: it is the Alt key itself; `repeat`: held).
    pub fn down(&mut self, alt: bool, repeat: bool) {
        self.armed = alt && (self.armed || !repeat);
    }
    /// The mouse or the loss of the focus ends it.
    pub fn other(&mut self) {
        self.armed = false;
    }
    /// The Alt key went up: open the menu bar?
    pub fn up(&mut self, wp: &Wp) -> bool {
        std::mem::take(&mut self.armed) && wp.settings.alt_menu && !wp.has_screens()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Func, Input};

    fn lines(wp: &Wp) -> Vec<String> {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect()
    }

    #[test]
    fn the_horizontal_scroll_bar_scrolls_a_wide_page() {
        let mut wp = Wp::new(40, 25);
        for c in "one two three four five six seven eight nine ten eleven twelve thirteen".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Up));
        assert_eq!(wp.doc_rows(), 24);
        wp.settings.hscroll_bar = true;
        wp.after_edit();
        // the bar on the row above the status line, the document a row shorter
        assert_eq!((wp.doc_rows(), wp.status_row()), (23, 24));
        let t = lines(&wp);
        assert!(t[23].starts_with('◄') && t[23].ends_with('►') && t[23].contains('█') && t[23].contains('░') && t[24].contains("Doc 1"), "{t:?}");
        let (left, cursor) = (wp.ed_ref().left_col, wp.ed_ref().cursor);
        // a click at the end of the track shows the right edge of the page; the cursor stays
        wp.mouse(MouseKind::Down, 38, 23);
        wp.mouse(MouseKind::Up, 38, 23);
        let right = wp.ed_ref().left_col;
        assert!(right > left && wp.ed_ref().cursor == cursor, "{left} {right}");
        let t2 = lines(&wp);
        assert!(t2[0] != t[0] && t2[23].ends_with("█►"), "{t2:?}");
        // a drag back, and the arrows step by eight columns
        wp.mouse(MouseKind::Down, 38, 23);
        wp.mouse(MouseKind::Drag, 1, 10);
        wp.mouse(MouseKind::Up, 1, 10);
        assert_eq!((wp.ed_ref().left_col, wp.ed_ref().block_anchor), (0, None));
        wp.mouse(MouseKind::Down, 39, 23);
        wp.mouse(MouseKind::Up, 39, 23);
        assert_eq!(wp.ed_ref().left_col, 8);
        // the next key brings the view back to the cursor
        wp.input(Input::Func(Func::Right));
        assert_eq!(wp.ed_ref().left_col, left);
        // Reveal Codes has no room for it
        wp.input(Input::Func(Func::RevealCodes));
        assert!(!lines(&wp).iter().any(|l| l.contains('◄')));
    }

    #[test]
    fn the_scroll_bars_of_a_framed_window() {
        let mut wp = Wp::new(60, 25);
        wp.input(Input::Char('x'));
        wp.settings.hscroll_bar = true;
        wp.settings.scroll_bar = true;
        crate::frames::frame(&mut wp);
        let t = lines(&wp);
        assert!(t[23].starts_with("╚◄") && t[23].ends_with("►╝") && t[1].ends_with('▲') && t[22].ends_with('▼'), "{t:?}");
        wp.mouse(MouseKind::Down, 58, 23);
        assert!(wp.ed_ref().left_col > 0);
        crate::frames::maximize(&mut wp);
    }

    #[test]
    fn alt_alone_opens_the_menu_bar_when_set() {
        let mut wp = Wp::new(80, 25);
        let mut t = AltTap::default();
        t.down(true, false);
        assert!(!t.up(&wp));
        wp.settings.alt_menu = true;
        t.down(true, false);
        t.down(true, true);
        assert!(t.up(&wp) && !t.up(&wp));
        // Alt with another key, or with a click, is not a tap
        t.down(true, false);
        t.down(false, false);
        assert!(!t.up(&wp));
        t.down(true, false);
        t.other();
        assert!(!t.up(&wp));
    }
}
