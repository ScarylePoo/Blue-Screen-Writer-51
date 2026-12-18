//! The Home keys of the lists of the 5.1 interface (List Files, Styles,
//! Base Font, keyboards, printers, ...), as measured on the real 5.1:
//! Home,Home,Up / Home,Home,Down: the first / last entry of the list;
//! Home,Up / Home,Down: the first / last entry shown on the screen, and
//! when the cursor is there already, the screen before / after.

use crate::keys::{Func, Input};

/// Where a Home key sequence moves the cursor of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    First,
    Last,
    ScreenUp,
    ScreenDown,
}

/// What a key means to the Home prefix of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Not a Home key: the list does what it usually does with it.
    Pass,
    /// Home was pressed: wait for the next key.
    Wait,
    /// A Home sequence ended: move.
    Go(Nav),
}

/// The Home presses seen so far (0, 1 or 2).
#[derive(Debug, Clone, Copy, Default)]
pub struct HomeKeys {
    n: u8,
}

impl HomeKeys {
    pub fn key(&mut self, i: &Input) -> Step {
        let n = std::mem::take(&mut self.n);
        match i {
            Input::Func(Func::Home) => {
                self.n = (n + 1).min(2);
                Step::Wait
            }
            Input::Func(Func::Up) if n == 1 => Step::Go(Nav::ScreenUp),
            Input::Func(Func::Down) if n == 1 => Step::Go(Nav::ScreenDown),
            Input::Func(Func::Up) if n >= 2 => Step::Go(Nav::First),
            Input::Func(Func::Down) if n >= 2 => Step::Go(Nav::Last),
            _ => Step::Pass,
        }
    }

    /// Home was pressed and the next key is awaited.
    pub fn pending(&self) -> bool {
        self.n > 0
    }

}

/// The cursor `sel` of a list of `n` entries shown `cols` to a row, `vis`
/// rows at a time from row `top`, after `nav`: the new (sel, top).
pub fn apply(nav: Nav, sel: usize, top: usize, n: usize, cols: usize, vis: usize) -> (usize, usize) {
    if n == 0 {
        return (0, 0);
    }
    let cols = cols.max(1);
    let vis = vis.max(1);
    let rows = n.div_ceil(cols);
    let max_top = rows.saturating_sub(vis);
    let top = top.min(max_top);
    let first_on = |t: usize| (t * cols).min(n - 1);
    let last_on = |t: usize| ((t + vis) * cols).min(n) - 1;
    match nav {
        Nav::First => (0, 0),
        Nav::Last => (n - 1, max_top),
        Nav::ScreenUp if sel != first_on(top) || top == 0 => (first_on(top), top),
        Nav::ScreenUp => {
            let t = top.saturating_sub(vis);
            (first_on(t), t)
        }
        Nav::ScreenDown if sel != last_on(top) || top == max_top => (last_on(top), top),
        Nav::ScreenDown => {
            let t = (top + vis).min(max_top);
            (last_on(t), t)
        }
    }
}

/// The first row shown: `top` moved as little as needed for `sel` to be in
/// sight in `vis` rows.
pub fn in_sight(top: usize, sel: usize, vis: usize) -> usize {
    top.min(sel).max((sel + 1).saturating_sub(vis.max(1)))
}

/// `apply` for a list of one column whose scroll position the list keeps
/// itself: the new cursor, the new top.
pub fn apply1(nav: Nav, sel: usize, top: usize, n: usize, vis: usize) -> (usize, usize) {
    apply(nav, sel, top, n, 1, vis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_sequences() {
        let mut h = HomeKeys::default();
        assert_eq!(h.key(&Input::Func(Func::Home)), Step::Wait);
        assert_eq!(h.key(&Input::Func(Func::Down)), Step::Go(Nav::ScreenDown));
        assert_eq!(h.key(&Input::Func(Func::Down)), Step::Pass);
        h.key(&Input::Func(Func::Home));
        h.key(&Input::Func(Func::Home));
        assert_eq!(h.key(&Input::Func(Func::Up)), Step::Go(Nav::First));
        h.key(&Input::Func(Func::Home));
        assert_eq!(h.key(&Input::Char('x')), Step::Pass);
        assert!(!h.pending());
    }

    #[test]
    fn as_real_5_1_list_files() {
        // 91 entries, two columns, 19 rows: measured on the real 5.1
        let (n, c, v) = (91, 2, 19);
        // Home,Down from the first entry: the last entry on the screen (bottom right)
        assert_eq!(apply(Nav::ScreenDown, 0, 0, n, c, v), (37, 0));
        // again: the screen after, its last entry
        assert_eq!(apply(Nav::ScreenDown, 37, 0, n, c, v), (75, 19));
        // Home,Up: the first entry on the screen, again: the screen before
        assert_eq!(apply(Nav::ScreenUp, 75, 19, n, c, v), (38, 19));
        assert_eq!(apply(Nav::ScreenUp, 38, 19, n, c, v), (0, 0));
        assert_eq!(apply(Nav::Last, 0, 0, n, c, v), (90, 27));
        assert_eq!(apply(Nav::First, 90, 27, n, c, v), (0, 0));
        // at the end of the list it stays at the last entry
        assert_eq!(apply(Nav::ScreenDown, 90, 27, n, c, v), (90, 27));
        assert_eq!(apply(Nav::ScreenDown, 0, 0, 0, c, v), (0, 0));
    }
}
