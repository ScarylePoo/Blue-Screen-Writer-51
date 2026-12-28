//! Ctrl-F4 in the 6.2 interface: the boxes Move and Move Block, as 6.2
//! draws them.
//!
//! With Block on, "Move Block": Type (Block, Tabular Column, Rectangle)
//! beside Action (1 Cut and Paste, 2 Copy and Paste, 3 Delete, 4 Append...,
//! 5 Delete and Append...), the buttons Help and Cancel; the focus starts
//! in the actions.  Without a block, "Move": Select (1 Sentence,
//! 2 Paragraph, 3 Page) beside the same actions, dim until a choice of
//! Select has blocked the text; then the actions have the numbers and
//! the focus.  Paste Block (or Paste Columns, Paste Rectangle) puts back
//! what was cut or copied last; Close leaves the box, Cancel also takes
//! the block a choice of Select made away.  Tab, Shift-Tab and the arrows
//! move the focus, Enter or Space acts on it; the mouse clicks the
//! choices and buttons.

use crate::colmove::{self, Piece, Shape};
use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::screens::Next;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::Cell;

thread_local! {
    /// What was cut or copied last (0 a block, 1 a tabular column, 2 a
    /// rectangle): what the Paste button puts back.
    static LAST: Cell<usize> = const { Cell::new(0) };
}

const TYPES: [&str; 3] = ["~Block", "Tabular ~Column", "~Rectangle"];
const SELECTS: [&str; 3] = ["~Sentence", "Pa~ragraph", "P~age"];
const ACTIONS: [&str; 5] = ["Cu~t and Paste", "~Copy and Paste", "~Delete", "~Append...", "D~elete and Append..."];
const PASTES: [&str; 3] = ["~Paste Block", "~Paste Columns", "~Paste Rectangle"];

/// The places of the box that take the focus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    /// Type (Move Block) or Select (Move).
    Group,
    Paste,
    Action,
    Help,
    Close,
    Cancel,
}

struct MoveBox {
    /// Opened with Block on: the box Move Block.
    block: bool,
    /// Move Block: the type (0 Block, 1 Tabular Column, 2 Rectangle) and,
    /// for a column or rectangle, its pieces.
    shape: usize,
    pieces: Option<Vec<Piece>>,
    /// Move: the choice of Select that blocked the text, and where the
    /// cursor stood before.
    chosen: Option<usize>,
    was: usize,
    /// The choice of Select with the focus, the action with the focus.
    row: usize,
    act: usize,
    focus: Place,
}

/// Ctrl-F4 (and the macro command MoveDlg) in the 6.2 interface.
pub fn open(wp: &mut Wp) {
    let block = wp.ed_ref().block_anchor.is_some();
    let was = wp.ed_ref().cursor;
    let focus = if block { Place::Action } else { Place::Group };
    wp.push(Box::new(MoveBox { block, shape: 0, pieces: None, chosen: None, was, row: 0, act: 0, focus }));
}

/// What the Paste button puts back: the kind cut or copied last, or any
/// that there is.
fn paste_kind(wp: &Wp) -> Option<usize> {
    let has = |k: usize| match k {
        0 => wp.block_buffer.is_some(),
        k => colmove::BUFFER.with(|b| b.borrow()[k - 1].is_some()),
    };
    let last = LAST.with(|l| l.get());
    if has(last) {
        return Some(last);
    }
    (0..3).find(|&k| has(k))
}

/// Is there something to paste (Edit, Paste of 6.2 is dim without): cut
/// or copied here, or text on the clipboard of the system?
pub fn can_paste(wp: &Wp) -> bool {
    paste_kind(wp).is_some() || crate::clipboard::has_text()
}

/// Edit, Paste of both menu bars and Ctrl-V (where it is Paste): the clipboard of the
/// system, as every Windows program has it: what another program copied
/// last, or what was copied here, with its codes.  What is kept in the
/// program only (a tabular column, a rectangle) goes in when nothing was
/// copied since.
pub fn paste(wp: &mut Wp) {
    if paste_kind(wp).is_none() || crate::clipboard::is_newest() {
        crate::clipboard::handle(wp, crate::clipboard::CLIP_PASTE);
        wp.after_edit();
        return;
    }
    paste_own(wp);
}

/// The Paste Block button of the box Move: what was cut or copied last in
/// the program, at the cursor.
fn paste_own(wp: &mut Wp) {
    match paste_kind(wp) {
        Some(0) => {
            if let Some(c) = crate::carry::block_for(wp) {
                wp.ed().insert_els(&c);
            }
            wp.after_edit();
        }
        Some(1) => colmove::retrieve(wp, Shape::Column),
        Some(_) => colmove::retrieve(wp, Shape::Rect),
        None => {}
    }
}

/// An action on the block: 0 cut and paste, 1 copy and paste, 2 delete,
/// 3 append to a file, 4 delete and append.
fn block_act(wp: &mut Wp, k: usize) -> Next {
    let els = wp.ed_ref().block_els().unwrap_or_default();
    match k {
        0 | 1 => {
            if k == 0 {
                wp.ed().delete_block();
            } else {
                wp.ed().block_anchor = None;
            }
            crate::clipboard::export_block(wp, &els);
            crate::carry::keep_block(wp, els);
            LAST.with(|l| l.set(0));
            crate::movepend::start(wp, crate::movepend::What::Block);
            None
        }
        2 => {
            wp.ed().delete_block();
            None
        }
        3 => {
            wp.ed().block_anchor = None;
            Some(colmove::append_prompt(els))
        }
        _ => {
            // (the block stays until the append has worked)
            let (a, c) = (wp.ed_ref().block_anchor, wp.ed_ref().cursor);
            Some(colmove::append_prompt_then(els, move |wp| {
                let e = wp.ed();
                let n = e.doc.els.len();
                e.block_anchor = a.map(|a| a.min(n));
                e.cursor = c.min(n);
                e.delete_block();
                wp.after_edit();
            }))
        }
    }
}

/// Edit, Cut of the 6.2 menu bar (and Ctrl-X): the block goes to the
/// clipboard at once, as in 6.2; Paste puts it back (no Enter to wait for).
pub fn cut(wp: &mut Wp) {
    to_clipboard(wp, true);
}

/// Edit, Copy of the 6.2 menu bar (and Ctrl-C): the block, copied to the
/// clipboard at once; the block goes off.
pub fn copy(wp: &mut Wp) {
    to_clipboard(wp, false);
}

fn to_clipboard(wp: &mut Wp, cut: bool) {
    let Some(els) = wp.ed_ref().block_els() else { return };
    crate::clipboard::export_block(wp, &els);
    crate::carry::keep_block(wp, els);
    LAST.with(|l| l.set(0));
    if cut {
        wp.ed().delete_block();
    } else {
        wp.ed().block_anchor = None;
    }
    wp.after_edit();
}

/// Ctrl-Del and Ctrl-Ins in the 6.2 interface (`keys::map62`), as in 6.2:
/// with Block on, Cut and Paste and Copy and Paste of the Edit menu (the
/// text goes where the cursor is when Enter is pressed).  Without a
/// block Ctrl-Del deletes the word (as Ctrl-Backspace) and Ctrl-Ins does
/// what it does in 5.1 (copy the Block to the clipboard).  False: not one
/// of these keys.
pub fn handle_key(wp: &mut Wp, code: u16) -> bool {
    use crate::keys::{K62_COPY_PASTE, K62_CUT_PASTE};
    if code != K62_CUT_PASTE && code != K62_COPY_PASTE {
        return false;
    }
    if wp.ed_ref().block_anchor.is_some() {
        block_act(wp, if code == K62_CUT_PASTE { 0 } else { 1 });
    } else if crate::tables::table_row_key(wp, code == K62_CUT_PASTE) {
        // (in a table: Ctrl-Del deletes the row, Ctrl-Ins inserts one)
    } else if code == K62_CUT_PASTE {
        wp.edit_func(Func::DelWord, 0);
    } else {
        crate::clipboard::handle(wp, crate::clipboard::CLIP_COPY);
    }
    true
}

/// Edit, Select of the 6.2 menu bar: Block on over the sentence (0),
/// paragraph (1) or page (2) at the cursor.
pub fn select(wp: &mut Wp, k: usize) {
    let e = wp.ed();
    let (s, t) = match k {
        0 => crate::ui::sentence_bounds(e),
        1 => crate::ui::para_bounds(e),
        _ => crate::ui::page_bounds(e),
    };
    e.block_anchor = Some(s);
    e.cursor = t;
}

impl MoveBox {
    fn places(&self, wp: &Wp) -> Vec<Place> {
        if self.block {
            return vec![Place::Group, Place::Action, Place::Help, Place::Cancel];
        }
        if self.chosen.is_some() {
            return vec![Place::Action, Place::Close, Place::Cancel];
        }
        let mut v = vec![Place::Group];
        if paste_kind(wp).is_some() {
            v.push(Place::Paste);
        }
        v.extend([Place::Action, Place::Close, Place::Cancel]);
        v
    }

    /// Can the actions be chosen?
    fn active(&self) -> bool {
        self.block || self.chosen.is_some()
    }

    /// Move Block: another type; a column or rectangle is highlighted.
    fn set_shape(&mut self, wp: &mut Wp, k: usize) {
        colmove::unhighlight();
        self.pieces = None;
        self.shape = 0;
        if k == 0 {
            return;
        }
        if let Some(p) = colmove::take(wp, if k == 1 { Shape::Column } else { Shape::Rect }) {
            self.pieces = Some(p);
            self.shape = k;
        }
    }

    /// Move: a choice of Select blocks the sentence, paragraph or page.
    fn choose(&mut self, wp: &mut Wp, k: usize) {
        select(wp, k);
        (self.chosen, self.row, self.focus) = (Some(k), k, Place::Action);
    }

    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        if !self.active() {
            return Outcome::Keep;
        }
        let next = match (&self.pieces, self.shape) {
            (Some(p), s) if s > 0 => {
                let shape = if s == 1 { Shape::Column } else { Shape::Rect };
                if k < 2 {
                    LAST.with(|l| l.set(s));
                }
                colmove::act(wp, shape, p, k)
            }
            _ => block_act(wp, k),
        };
        match next {
            Some(s) => Outcome::Replace(s),
            None => Outcome::Close,
        }
    }

    /// Cancel: the box goes; a block made by Select goes too.
    fn cancel(&self, wp: &mut Wp) -> Outcome {
        colmove::unhighlight();
        if self.chosen.is_some() {
            let e = wp.ed();
            e.block_anchor = None;
            e.cursor = self.was;
        }
        Outcome::Close
    }

    fn press(&mut self, wp: &mut Wp, p: Place) -> Outcome {
        match p {
            Place::Group if self.block => {
                self.focus = Place::Action;
                Outcome::Keep
            }
            Place::Group => {
                self.choose(wp, self.row);
                Outcome::Keep
            }
            Place::Paste => {
                paste_own(wp);
                Outcome::Close
            }
            Place::Action => {
                let k = self.act;
                self.act(wp, k)
            }
            Place::Help => {
                crate::help::open_ctx(wp, Func::Move, "Move".into());
                Outcome::Keep
            }
            Place::Close => {
                colmove::unhighlight();
                Outcome::Close
            }
            Place::Cancel => self.cancel(wp),
        }
    }
}

impl Screen for MoveBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let places = self.places(wp);
        if !places.contains(&self.focus) {
            self.focus = places[0];
        }
        // the arrows up and down inside the group or the actions
        let up_down = match i {
            Input::Func(Func::Up) => Some(false),
            Input::Func(Func::Down) => Some(true),
            _ => None,
        };
        match (up_down, self.focus) {
            (Some(fwd), Place::Group) if self.block => {
                let k = dlg::step(self.shape, 3, fwd);
                self.set_shape(wp, k);
                return Outcome::Keep;
            }
            (Some(fwd), Place::Group) => {
                self.row = dlg::step(self.row, 3, fwd);
                return Outcome::Keep;
            }
            (Some(fwd), Place::Action) if self.active() => {
                self.act = dlg::step(self.act, ACTIONS.len(), fwd);
                return Outcome::Keep;
            }
            _ => {}
        }
        if let Some(fwd) = dlg::focus_step(i) {
            let at = places.iter().position(|p| *p == self.focus).unwrap_or(0);
            self.focus = places[dlg::step(at, places.len(), fwd)];
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let p = self.focus;
                return self.press(wp, p);
            }
            Input::Func(Func::Exit) => return self.press(wp, if self.block { Place::Cancel } else { Place::Close }),
            Input::Func(Func::Cancel | Func::Esc) => return self.cancel(wp),
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                let digit = c.to_digit(10).map(|d| d as usize).filter(|d| *d >= 1).map(|d| d - 1);
                let letter = |labels: &[&str]| labels.iter().position(|l| dlg::mnemonic(l) == Some(c));
                if !self.block && self.chosen.is_none() {
                    if let Some(k) = digit.filter(|d| *d < 3).or_else(|| letter(&SELECTS)) {
                        self.choose(wp, k);
                    } else if c == 'p' && paste_kind(wp).is_some() {
                        return self.press(wp, Place::Paste);
                    }
                    return Outcome::Keep;
                }
                // (the actions first: in 6.2 C is Copy and Paste, not Tabular Column)
                if let Some(k) = digit.filter(|d| *d < ACTIONS.len()).or_else(|| letter(&ACTIONS)) {
                    return self.act(wp, k);
                }
                if self.block {
                    if let Some(k) = letter(&TYPES) {
                        self.set_shape(wp, k);
                        self.focus = Place::Group;
                        return Outcome::Keep;
                    }
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if self.block {
            self.set_shape(wp, n);
            self.focus = Place::Group;
        } else if self.chosen.is_none() {
            self.choose(wp, n);
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = if self.block { (55, 11) } else { (54, 11) };
        let (x, y) = dlg::place(g, w.min(g.cols), h);
        dlg::frame(g, x, y, w, h, if self.block { "Move Block" } else { "Move" });
        let focus = self.places(wp).into_iter().find(|p| *p == self.focus).unwrap_or(Place::Action);
        // where the parts stand: the separator, the actions' numbers
        let (bar, ax) = if self.block { (x + 26, x + 29) } else { (x + 23, x + 28) };
        let mut cursor = (ax + 3, y + 3 + self.act);
        g.text(x + 2, y + 2, if self.block { "Type" } else { "Select" }, if !self.block && self.chosen.is_some() { dlg::dim() } else { dlg::BOX });
        g.text(ax, y + 2, "Action", dlg::BOX);
        for r in 0..5 {
            g.put(bar, y + 3 + r, '│', dlg::BOX);
        }
        if self.block {
            for (k, l) in TYPES.iter().enumerate() {
                let row = y + 3 + k;
                g.text(x + 5, row, if self.shape == k { "(■) " } else { "( ) " }, dlg::BOX);
                let on = focus == Place::Group && self.shape == k;
                let e = dlg::label(g, x + 9, row, l, on);
                wp.hit(row, x + 5, e, HitAction::Select(k));
                if on {
                    cursor = (x + 6, row);
                }
            }
        } else {
            for (k, l) in SELECTS.iter().enumerate() {
                let row = y + 3 + k;
                if self.chosen.is_some() {
                    g.text(x + 5, row, "( ) ", dlg::dim());
                    g.text_mn(x + 9, row, l, dlg::dim(), dlg::dim());
                    continue;
                }
                g.text(x + 2, row, &format!("{}.", k + 1), dlg::MN);
                g.text(x + 5, row, "( ) ", dlg::BOX);
                let on = focus == Place::Group && self.row == k;
                let e = dlg::label(g, x + 9, row, l, on);
                wp.hit(row, x + 2, e, HitAction::Select(k));
                if on {
                    cursor = (x + 6, row);
                }
            }
        }
        for (k, l) in ACTIONS.iter().enumerate() {
            let row = y + 3 + k;
            if !self.active() {
                g.text_mn(ax + 3, row, l, dlg::dim(), dlg::dim());
                continue;
            }
            g.text(ax, row, &format!("{}.", k + 1), dlg::MN);
            let e = dlg::label(g, ax + 3, row, l, focus == Place::Action && self.act == k);
            wp.hit(row, ax, e, HitAction::Input(Input::Char(char::from_digit(k as u32 + 1, 10).unwrap_or('1'))));
        }
        if focus == Place::Action && !self.active() {
            cursor = (ax, y + 2);
        }
        let by = y + h - 2;
        let mut button = |g: &mut Grid, bx: usize, label: &str, p: Place, key: Input| {
            dlg::button(wp, g, bx, by, label, focus == p, key);
            if focus == p {
                cursor = (bx + 1, by);
            }
        };
        if self.block {
            button(g, x + 3, "Help", Place::Help, Input::Func(Func::Help));
            button(g, x + w - 11, "Cancel", Place::Cancel, Input::Func(Func::Cancel));
        } else {
            if self.chosen.is_none() {
                if let Some(k) = paste_kind(wp) {
                    button(g, x + 2, PASTES[k], Place::Paste, Input::Char('p'));
                }
            }
            button(g, x + w - 21, "Close", Place::Close, Input::Func(Func::Exit));
            button(g, x + w - 11, "Cancel", Place::Cancel, Input::Func(Func::Cancel));
        }
        g.cursor = Some(cursor);
    }
}

#[cfg(test)]
mod tests {
    use crate::dlg::{self, SEL};
    use crate::grid::{Grid, Rgb};
    use crate::keys::{Func as F, Input};
    use crate::movepend::PROMPT;
    use crate::ui::{MouseKind, Wp};

    /// The 6.2 interface over "One two. Three four." and a second paragraph.
    fn wp62() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        for c in "One two. Three four.".chars() {
            wp.ed().insert_char(c);
        }
        wp.input(Input::Func(F::Enter));
        for c in "Para two.".chars() {
            wp.ed().insert_char(c);
        }
        wp
    }

    fn text(wp: &Wp) -> String {
        let d = &wp.ed_ref().doc;
        d.plain_text(0, d.len())
    }

    fn grid(wp: &Wp) -> Grid {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g
    }

    fn screen(wp: &Wp) -> String {
        let g = grid(wp);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn find(wp: &Wp, w: &str) -> (usize, usize) {
        let s = screen(wp);
        let (r, line) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
        (line[..line.find(w).unwrap()].chars().count(), r)
    }

    fn bg(wp: &Wp, w: &str) -> Rgb {
        let g = grid(wp);
        let (c, r) = find(wp, w);
        g.cells[r * g.cols + c].bg
    }

    fn focused(wp: &Wp, w: &str) -> bool {
        bg(wp, w) == SEL.bg
    }

    fn click(wp: &mut Wp, w: &str) {
        let (c, r) = find(wp, w);
        wp.mouse(MouseKind::Down, c + 1, r);
    }

    fn f(wp: &mut Wp, k: F, n: usize) {
        for _ in 0..n {
            wp.input(Input::Func(k));
        }
    }

    fn key(wp: &mut Wp, c: char) {
        wp.input(Input::Char(c));
    }

    /// "One " blocked, Ctrl-F4.
    fn block_box() -> Wp {
        let mut wp = wp62();
        wp.ed().cursor = 0;
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 4;
        f(&mut wp, F::Move, 1);
        wp
    }

    #[test]
    fn move_block_box_as_in_6_2() {
        let wp = block_box();
        let s = screen(&wp);
        for w in ["═ Move Block ═", "Type", "Action", "(■) Block", "( ) Tabular Column", "( ) Rectangle", "│  1. Cut and Paste", "2. Copy and Paste", "3. Delete", "4. Append...", "5. Delete and Append...", " Help ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(!s.contains("Close"), "{s}");
        // the focus starts on the first action
        assert!(focused(&wp, "Cut and Paste") && !focused(&wp, "Copy and Paste"), "{s}");
        // 1 Cut and Paste: the text goes, Enter puts it back elsewhere
        let mut wp = block_box();
        key(&mut wp, '1');
        assert!(!wp.has_screens() && screen(&wp).contains(PROMPT), "{}", screen(&wp));
        assert_eq!(text(&wp), "two. Three four.\nPara two.");
        f(&mut wp, F::End, 1);
        f(&mut wp, F::Enter, 1);
        assert!(text(&wp).starts_with("two. Three four.One "), "{}", text(&wp));
        // Down, Space: Copy and Paste
        let mut wp = block_box();
        f(&mut wp, F::Down, 1);
        assert!(focused(&wp, "Copy and Paste"));
        key(&mut wp, ' ');
        assert!(!wp.has_screens() && screen(&wp).contains(PROMPT));
        assert!(text(&wp).starts_with("One two."));
        // 3 Delete; D (Delete and Append...) asks for the file
        let mut wp = block_box();
        key(&mut wp, '3');
        assert!(text(&wp).starts_with("two.") && !screen(&wp).contains(PROMPT));
        let mut wp = block_box();
        key(&mut wp, 'e');
        assert!(text(&wp).starts_with("One two.") && screen(&wp).contains("Append To"), "{}", screen(&wp));
        dlg::set(false);
    }

    /// Delete and Append...: the block goes only once it is in the file;
    /// Esc, an empty name or a write error leave the text as it was.
    #[test]
    fn delete_and_append_deletes_only_after_the_append() {
        let dir = std::env::temp_dir().join(format!("bsw51-delapp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let typed = |wp: &mut Wp, s: &str| {
            for c in s.chars() {
                key(wp, c);
            }
            f(wp, F::Enter, 1);
        };
        // Esc at the file prompt
        let mut wp = block_box();
        key(&mut wp, '5');
        f(&mut wp, F::Esc, 1);
        while wp.has_screens() {
            f(&mut wp, F::Cancel, 1);
        }
        assert!(text(&wp).starts_with("One two."), "{}", text(&wp));
        // no name
        let mut wp = block_box();
        key(&mut wp, '5');
        typed(&mut wp, "");
        while wp.has_screens() {
            f(&mut wp, F::Cancel, 1);
        }
        assert!(text(&wp).starts_with("One two."), "{}", text(&wp));
        // a folder that is not there: the write fails
        let mut wp = block_box();
        key(&mut wp, '5');
        typed(&mut wp, &dir.join("no-such-folder").join("x.txt").display().to_string());
        assert!(text(&wp).starts_with("One two."), "{}", text(&wp));
        assert!(screen(&wp).contains("ERROR"), "{}", screen(&wp));
        // it works: the block is in the file and out of the document
        let mut wp = block_box();
        key(&mut wp, '5');
        typed(&mut wp, &dir.join("ok.txt").display().to_string());
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "two. Three four.\nPara two.");
        let d = crate::fileio::load(&dir.join("ok.txt")).unwrap();
        assert_eq!(d.plain_text(0, d.len()), "One ");
        // a rectangle: the same
        let mut wp = block_box();
        key(&mut wp, 'r');
        key(&mut wp, '5');
        f(&mut wp, F::Esc, 1);
        while wp.has_screens() {
            f(&mut wp, F::Cancel, 1);
        }
        assert!(text(&wp).starts_with("One two."), "{}", text(&wp));
        let mut wp = block_box();
        key(&mut wp, 'r');
        key(&mut wp, '5');
        typed(&mut wp, &dir.join("rect.txt").display().to_string());
        assert_eq!(text(&wp), "two. Three four.\nPara two.");
        let _ = std::fs::remove_dir_all(&dir);
        dlg::set(false);
    }

    /// Select Sentence (Ctrl-F4 without a block, 1), then 5 Delete and
    /// Append..., Esc at the file prompt: the box is gone, the text stays
    /// and so does the block, as the real 6.2 leaves Block on when its
    /// Append To box is cancelled (checked with a block made with Alt-F4).
    #[test]
    fn esc_at_the_append_prompt_of_a_selected_sentence_keeps_the_block() {
        let mut wp = wp62();
        wp.ed().cursor = 12;
        f(&mut wp, F::Move, 1);
        key(&mut wp, '1');
        let blocked = wp.ed_ref().block_range();
        assert!(blocked.is_some_and(|(a, b)| a < b), "{}", screen(&wp));
        key(&mut wp, '5');
        assert!(screen(&wp).contains("Append To"), "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert_eq!(wp.ed_ref().block_range(), blocked);
        assert!(text(&wp).starts_with("One two. Three four."), "{}", text(&wp));
        dlg::set(false);
    }

    /// C in Move Block is Copy and Paste (checked on the real 6.2: the
    /// text stays, the prompt to retrieve it shows), not Tabular Column.
    #[test]
    fn letter_c_in_move_block_copies() {
        let mut wp = block_box();
        key(&mut wp, 'c');
        assert!(!wp.has_screens() && screen(&wp).contains(PROMPT), "{}", screen(&wp));
        assert!(text(&wp).starts_with("One two."));
        assert_eq!(super::colmove::highlight(), None);
        dlg::set(false);
    }

    #[test]
    fn move_block_box_focus_mouse_and_types() {
        let mut wp = block_box();
        // Tab: Help, Cancel, Type, Action, as in 6.2
        f(&mut wp, F::Tab, 1);
        assert!(focused(&wp, " Help "), "{}", screen(&wp));
        f(&mut wp, F::Tab, 1);
        assert!(focused(&wp, " Cancel "));
        f(&mut wp, F::Tab, 1);
        assert!(focused(&wp, "Block            │") && !focused(&wp, "Cut and Paste"), "{}", screen(&wp));
        // the arrows choose the type: the rectangle
        f(&mut wp, F::Down, 2);
        assert!(screen(&wp).contains("(■) Rectangle") && focused(&wp, "Rectangle"), "{}", screen(&wp));
        f(&mut wp, F::MarRel, 2);
        assert!(focused(&wp, " Help "));
        f(&mut wp, F::Tab, 3);
        assert!(focused(&wp, "Cut and Paste"));
        // 3 Delete with the rectangle: the four columns of the first line
        key(&mut wp, '3');
        assert!(!wp.has_screens());
        assert_eq!(text(&wp), "two. Three four.\nPara two.");
        // Help (Tab, Enter): the help of Move
        let mut wp = block_box();
        f(&mut wp, F::Tab, 1);
        let before = screen(&wp);
        f(&mut wp, F::Enter, 1);
        assert_ne!(screen(&wp), before);
        assert!(screen(&wp).contains("Move"), "{}", screen(&wp));
        // the mouse: Copy and Paste; Cancel leaves the block on
        let mut wp = block_box();
        click(&mut wp, "Copy and Paste");
        assert!(!wp.has_screens() && screen(&wp).contains(PROMPT));
        let mut wp = block_box();
        click(&mut wp, " Cancel ");
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_some());
        // Black & White: the buttons between parentheses, the focus in reverse
        dlg::set_boxes(crate::mono::BOXES);
        let mut wp = block_box();
        f(&mut wp, F::Tab, 1);
        assert!(screen(&wp).contains("( Help )") && screen(&wp).contains("(Cancel)") && focused(&wp, "Help )"), "{}", screen(&wp));
        dlg::set_boxes(dlg::STANDARD);
        dlg::set(false);
    }

    #[test]
    fn move_box_without_a_block() {
        let mut wp = wp62();
        wp.ed().cursor = 3;
        f(&mut wp, F::Move, 1);
        let s = screen(&wp);
        for w in ["═ Move ═", "Select", "Action", "1. ( ) Sentence", "2. ( ) Paragraph", "3. ( ) Page", "│       Cut and Paste", "Delete and Append...", " Close ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(!s.contains("Paste Block") && !s.contains("1. Cut"), "{s}");
        assert!(focused(&wp, "Sentence"));
        // the actions are dim: their numbers do nothing yet beyond 3
        key(&mut wp, '5');
        assert!(wp.has_screens() && wp.ed_ref().block_anchor.is_none());
        // Down, Space: the paragraph is blocked, the actions have numbers and the focus
        f(&mut wp, F::Down, 1);
        key(&mut wp, ' ');
        let s = screen(&wp);
        assert!(s.contains("1. Cut and Paste") && !s.contains("1. ( ) Sentence") && focused(&wp, "Cut and Paste"), "{s}");
        assert_eq!(wp.ed_ref().block_els().map(|e| e.len()), Some(21));
        // Tab: Close, Cancel, the actions again
        f(&mut wp, F::Tab, 1);
        assert!(focused(&wp, " Close "));
        f(&mut wp, F::Tab, 2);
        assert!(focused(&wp, "Cut and Paste"));
        // 3 Delete
        key(&mut wp, '3');
        assert_eq!(text(&wp), "Para two.");
        // Cancel takes the block of Select away again
        let mut wp = wp62();
        wp.ed().cursor = 3;
        f(&mut wp, F::Move, 1);
        key(&mut wp, '1');
        assert!(wp.ed_ref().block_anchor.is_some());
        f(&mut wp, F::Cancel, 1);
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_none() && wp.ed_ref().cursor == 3);
        // the mouse: Page, then Copy and Paste
        let mut wp = wp62();
        f(&mut wp, F::Move, 1);
        click(&mut wp, "Page");
        click(&mut wp, "Copy and Paste");
        assert!(!wp.has_screens() && screen(&wp).contains(PROMPT), "{}", screen(&wp));
        dlg::set(false);
    }

    /// After a cut, the box without a block has Paste Block; the menu bar's
    /// Cut and Paste puts back what its Cut took.
    #[test]
    fn paste_block_and_the_edit_menu() {
        let mut wp = block_box();
        key(&mut wp, '2');
        f(&mut wp, F::Cancel, 1);
        f(&mut wp, F::End, 1);
        f(&mut wp, F::Move, 1);
        assert!(screen(&wp).contains(" Paste Block "), "{}", screen(&wp));
        f(&mut wp, F::Tab, 1);
        assert!(focused(&wp, "Paste Block"));
        f(&mut wp, F::Tab, 1);
        assert!(!focused(&wp, "Paste Block") && !focused(&wp, " Close "), "{}", screen(&wp));
        key(&mut wp, 'p');
        assert!(!wp.has_screens());
        assert!(text(&wp).starts_with("One two. Three four.One \n"), "{}", text(&wp));
        // Edit, Cut and Edit, Paste
        let mut wp = wp62();
        wp.ed().cursor = 0;
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 4;
        super::cut(&mut wp);
        // (as in 6.2: on the clipboard at once, no Enter to wait for)
        assert!(wp.move_pending.is_none() && !screen(&wp).contains(PROMPT));
        assert_eq!(text(&wp), "two. Three four.\nPara two.");
        f(&mut wp, F::End, 1);
        super::paste(&mut wp);
        assert!(text(&wp).starts_with("two. Three four.One "), "{}", text(&wp));
        dlg::set(false);
    }
}
