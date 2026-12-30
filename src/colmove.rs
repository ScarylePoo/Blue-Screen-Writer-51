//! Ctrl-F4 Move with Block on: 2 Tabular Column and 3 Rectangle, and the
//! Append of every Move menu.
//!
//! A tabular column is the text between two tabs, on every line from the
//! one the block starts on to the one it ends on (lines end with a hard
//! return); block start and end say which column — or columns, when they
//! stand in different ones.  A rectangle is the characters between the
//! screen columns of the block's start and end, on every line of the
//! screen from the first to the last.  Both are cut and retrieved line by
//! line; like 5.1 each has a buffer of its own beside the block's
//! (Retrieve: 1 Block; 2 Tabular Column; 3 Rectangle).

use crate::doc::*;
use crate::editor::Editor;
use crate::screens::*;
use crate::ui::{Screen, Wp};
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Column,
    Rect,
}

thread_local! {
    /// What was moved or copied last: the tabular column, the rectangle
    /// (one entry per line).
    pub(crate) static BUFFER: RefCell<[Option<Vec<Vec<El>>>; 2]> = const { RefCell::new([None, None]) };
    /// The pieces shown highlighted in place of the block while the menu
    /// of a column or rectangle is open.
    static HIGHLIGHT: RefCell<Option<Vec<(usize, usize)>>> = const { RefCell::new(None) };
}

/// The element ranges to highlight instead of the block, if any.
pub fn highlight() -> Option<Vec<(usize, usize)>> {
    HIGHLIGHT.with(|h| h.borrow().clone())
}

fn set_highlight(v: Option<Vec<(usize, usize)>>) {
    HIGHLIGHT.with(|h| *h.borrow_mut() = v);
}

fn is_tab(e: &El) -> bool {
    matches!(e, El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::Fmt(crate::fmt::Fmt::HardTab(_) | crate::fmt::Fmt::DecTab)))
}

fn is_line_end(e: &El) -> bool {
    matches!(e, El::Code(Code::HRt | Code::HPg))
}

/// The line (hard return to hard return) around `at`: its first element
/// and the position of its line end.
fn line_bounds(els: &[El], at: usize) -> (usize, usize) {
    let at = at.min(els.len());
    let s = els[..at].iter().rposition(is_line_end).map_or(0, |p| p + 1);
    let e = els[at..].iter().position(is_line_end).map_or(els.len(), |p| p + at);
    (s, e)
}

/// One line's part of a column or rectangle: the text (`a..b`), and what
/// goes when it is cut (`cut`: for a column also one of the tabs beside it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub a: usize,
    pub b: usize,
    pub cut: (usize, usize),
}

/// The tabular column(s) the block `s..t` marks.
pub fn column_pieces(els: &[El], s: usize, t: usize) -> Vec<Piece> {
    let tabs_before = |at: usize| {
        let (ls, _) = line_bounds(els, at);
        els[ls..at].iter().filter(|e| is_tab(e)).count()
    };
    let (n0, n1) = (tabs_before(s), tabs_before(t));
    let (lo, hi) = (n0.min(n1), n0.max(n1));
    let mut out = vec![];
    let (mut ls, mut le) = line_bounds(els, s);
    loop {
        let tabs: Vec<usize> = (ls..le).filter(|&i| is_tab(&els[i])).collect();
        if lo > tabs.len() {
            // the line has no such column
            out.push(Piece { a: le, b: le, cut: (le, le) });
        } else {
            let mut a = if lo == 0 { ls } else { tabs[lo - 1] + 1 };
            let b = tabs.get(hi).copied().unwrap_or(le);
            // codes at the start of the line (a tab setting …) stay
            while lo == 0 && a < b && crate::editor::is_invisible(&els[a]) {
                a += 1;
            }
            let cut = if hi < tabs.len() {
                (a, b + 1)
            } else if lo > 0 {
                (a - 1, b)
            } else {
                (a, b)
            };
            out.push(Piece { a, b, cut });
        }
        if t <= le || le >= els.len() {
            break;
        }
        (ls, le) = line_bounds(els, le + 1);
    }
    out
}

/// The rectangle whose opposite corners are the block's start and end.
pub fn rect_pieces(e: &mut Editor, s: usize, t: usize) -> Vec<Piece> {
    use crate::layout::LineEnd;
    e.ensure_layout();
    let lay = &e.layout;
    let (l0, l1) = (lay.line_of(s), lay.line_of(t));
    let (c0, c1) = (lay.lines[l0].caret_of(s).0, lay.lines[l1].caret_of(t).0);
    let (lo, hi) = (c0.min(c1), c0.max(c1));
    let mut out = vec![];
    for l in &lay.lines[l0..=l1] {
        let end = if matches!(l.term, LineEnd::Hard | LineEnd::HardPage) { l.end.saturating_sub(1).max(l.start) } else { l.end };
        let a = (l.start..end).find(|&i| l.caret_of(i).0 >= lo).unwrap_or(end);
        let b = (a..end).find(|&i| l.caret_of(i).0 >= hi).unwrap_or(end);
        out.push(Piece { a, b, cut: (a, b) });
    }
    out
}

pub(crate) fn pieces(e: &mut Editor, shape: Shape) -> Vec<Piece> {
    let Some((s, t)) = e.block_range() else { return vec![] };
    match shape {
        Shape::Column => column_pieces(&e.doc.els, s, t),
        Shape::Rect => rect_pieces(e, s, t),
    }
}

/// A table in the lines of the block: its cells are no tabular columns.
fn has_table(els: &[El], p: &[Piece]) -> bool {
    let (Some(f), Some(l)) = (p.first(), p.last()) else { return false };
    els[f.cut.0.min(els.len())..l.cut.1.min(els.len())].iter().any(|e| matches!(e, El::Code(Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff)))
}

/// No column or rectangle (said so): no block, or lines through a table
/// (a rectangle would cut its codes apart: Table Edit moves cells).
pub(crate) fn refused(wp: &mut Wp, shape: Shape, p: &[Piece]) -> bool {
    if p.is_empty() {
        wp.flash("ERROR: Block not on");
    } else if has_table(&wp.ed_ref().doc.els, p) {
        wp.flash(if shape == Shape::Column { "ERROR: A table has cells, not tabular columns (Table Edit moves them)" } else { "ERROR: A table has cells, not rectangles (Table Edit moves them)" });
    } else {
        return false;
    }
    true
}

/// (with the attributes the letters have there, whole pairs)
pub(crate) fn rows_of(e: &Editor, p: &[Piece]) -> Vec<Vec<El>> {
    p.iter().map(|x| e.range_els(x.a, x.b)).collect()
}

pub(crate) fn cut(e: &mut Editor, p: &[Piece]) {
    e.snapshot();
    let first = p.first().map_or(e.cursor, |x| x.cut.0);
    for x in p.iter().rev() {
        crate::editor::drain_whole(&mut e.doc, x.cut.0, x.cut.1);
    }
    e.block_anchor = None;
    e.cursor = first.min(e.doc.els.len());
    e.doc.normalize_attrs_keep(&mut e.cursor);
    e.dirty();
}

/// The lines of a column or rectangle as a text of its own (Append).
fn as_lines(rows: &[Vec<El>]) -> Vec<El> {
    let mut v = vec![];
    for r in rows {
        v.extend(r.iter().cloned());
        v.push(El::Code(Code::HRt));
    }
    v
}

/// "Append to:" — add `els` to the end of a file (made if it is not there).
pub fn append_prompt(els: Vec<El>) -> Box<dyn Screen> {
    append_prompt_then(els, |_| {})
}

/// "Append to:", and `done` once the text is in the file (Delete and
/// Append: the text goes only then; Esc, no name or a write error leave
/// the document as it was).
pub fn append_prompt_then(els: Vec<El>, done: impl FnOnce(&mut Wp) + 'static) -> Box<dyn Screen> {
    // (a file-name prompt: F5 lists the files; 6.2: the box Append To)
    let p = Prompt::new("Append to:", "", move |wp, s| {
        let s = s?;
        if s.trim().is_empty() {
            return None;
        }
        let p = crate::fileio::with_default_ext(&wp.resolve_path(s.trim()));
        match crate::fileio::append(&p, &els, &wp.ed_ref().doc) {
            // (say so: nothing else on the screen shows that it was done)
            Ok(()) => {
                done(wp);
                wp.flash(&format!("Appended to {}", p.display()));
            }
            Err(e) => wp.flash(&format!("ERROR: {e}")),
        }
        None
    });
    crate::fileprompt::FilePrompt::new(p, "append").title("Append To").label62("Filename:")
}

/// Block on, Ctrl-F4, 2 Tabular Column or 3 Rectangle: the column is
/// highlighted, then 1 Move; 2 Copy; 3 Delete; 4 Append.
pub fn menu(wp: &mut Wp, shape: Shape) -> Option<Box<dyn Screen>> {
    let p = pieces(wp.ed(), shape);
    if refused(wp, shape, &p) {
        return None;
    }
    set_highlight(Some(p.iter().map(|x| x.cut).collect()));
    let m = MenuLine::new(&["~Move", "~Copy", "~Delete", "~Append"], move |wp, k| act(wp, shape, &p, k));
    let mut m = m;
    m.on_cancel = Some(Box::new(|_wp| {
        set_highlight(None);
        None
    }));
    Some(m.title62(if shape == Shape::Column { "Tabular Column" } else { "Rectangle" }))
}

/// The column or rectangle of the block, highlighted as long as a box
/// asks what to do with it (`None` with the error shown: there is none).
pub fn take(wp: &mut Wp, shape: Shape) -> Option<Vec<Piece>> {
    let p = pieces(wp.ed(), shape);
    if refused(wp, shape, &p) {
        return None;
    }
    set_highlight(Some(p.iter().map(|x| x.cut).collect()));
    Some(p)
}

/// No column or rectangle highlighted any more (its box was left).
pub fn unhighlight() {
    set_highlight(None);
}

/// What to do with the column or rectangle `p`: 0 move, 1 copy, 2
/// delete, 3 append to a file, 4 (6.2) delete and append.
pub fn act(wp: &mut Wp, shape: Shape, p: &[Piece], k: usize) -> Next {
    set_highlight(None);
    let rows = rows_of(wp.ed_ref(), p);
    match k {
        0 | 1 => {
            if k == 0 {
                cut(wp.ed(), p);
            } else {
                wp.ed().block_anchor = None;
            }
            BUFFER.with(|b| b.borrow_mut()[shape as usize] = Some(rows));
            crate::carry::keep_shape(wp, shape as usize);
            wp.after_edit();
            crate::movepend::start(wp, crate::movepend::What::Shape(shape));
            None
        }
        2 => {
            cut(wp.ed(), p);
            wp.after_edit();
            None
        }
        3 => {
            wp.ed().block_anchor = None;
            Some(append_prompt(as_lines(&rows)))
        }
        _ => {
            // (cut only once the append has worked)
            let p = p.to_vec();
            Some(append_prompt_then(as_lines(&rows), move |wp| {
                cut(wp.ed(), &p);
                wp.after_edit();
            }))
        }
    }
}

/// Ctrl-F4, 4 Retrieve, 2 Tabular Column or 3 Rectangle.
pub fn retrieve(wp: &mut Wp, shape: Shape) {
    let Some(mut rows) = BUFFER.with(|b| b.borrow()[shape as usize].clone()) else {
        return;
    };
    // (its line styles as this document has them, as for any paste)
    crate::carry::shape_for(wp, shape as usize, &mut rows);
    match shape {
        Shape::Column => insert_column(wp.ed(), &rows),
        Shape::Rect => insert_rect(wp.ed(), &rows),
    }
    wp.after_edit();
}

/// Insert a tabular column at the cursor: in front of the column the
/// cursor is in (behind it, when the cursor stands at the end of a line
/// behind text), line by line; lines are added when the document ends.
pub fn insert_column(e: &mut Editor, rows: &[Vec<El>]) {
    e.snapshot();
    let cur = e.cursor.min(e.doc.els.len());
    let els = &e.doc.els;
    let (ls, le) = line_bounds(els, cur);
    let m = els[ls..cur].iter().filter(|x| is_tab(x)).count();
    let col_start = els[ls..cur].iter().rposition(is_tab).map_or(ls, |p| ls + p + 1);
    // at the end of the line behind text: a new last column
    let target = if cur == le && cur > col_start { m + 1 } else { m };
    let tab = El::Code(Code::Tab);
    let mut pos = ls;
    let mut first = None;
    for row in rows {
        if pos > e.doc.els.len() {
            e.doc.els.push(El::Code(Code::HRt));
            pos = e.doc.els.len();
        }
        let els = &e.doc.els;
        let (ls, le) = line_bounds(els, pos);
        let tabs: Vec<usize> = (ls..le).filter(|&i| is_tab(&els[i])).collect();
        let mut ins: Vec<El> = vec![];
        let at;
        if target > tabs.len() {
            at = le;
            ins.extend(std::iter::repeat_n(tab.clone(), target - tabs.len()));
            ins.extend(crate::editor::attrs_fitted(&e.doc, row, at));
        } else {
            at = if target == 0 { ls } else { tabs[target - 1] + 1 };
            ins.extend(crate::editor::attrs_fitted(&e.doc, row, at));
            // (nothing behind it: no tab needed)
            if at < le {
                ins.push(tab.clone());
            }
        }
        first.get_or_insert(at);
        let n = ins.len();
        e.doc.els.splice(at..at, ins);
        // the next line starts behind this one's hard return
        pos = le + n + 1;
    }
    e.cursor = first.unwrap_or(cur);
    e.doc.normalize_attrs_keep(&mut e.cursor);
    e.dirty();
}

/// Insert a rectangle at the cursor: every line of it into a line of the
/// screen, at the cursor's column (shorter lines are filled with blanks).
pub fn insert_rect(e: &mut Editor, rows: &[Vec<El>]) {
    use crate::layout::LineEnd;
    e.ensure_layout();
    let lay = &e.layout;
    let cur = e.cursor.min(e.doc.els.len());
    let l0 = lay.line_of(cur);
    let col = lay.lines[l0].caret_of(cur).0;
    // (the screen column of the left margin)
    let margin = lay.lines[l0].caret_of(lay.lines[l0].start).0;
    // where each row goes: (position, blanks in front of it)
    let mut spots: Vec<(usize, usize)> = vec![];
    for k in 0..rows.len() {
        let Some(l) = lay.lines.get(l0 + k) else { break };
        let end = if matches!(l.term, LineEnd::Hard | LineEnd::HardPage) { l.end.saturating_sub(1).max(l.start) } else { l.end };
        let at = (l.start..end).find(|&i| l.caret_of(i).0 >= col).unwrap_or(end);
        // (nothing to put there: no blanks either)
        let pad = if rows[k].is_empty() { 0 } else { (col - l.caret_of(at).0).max(0) as usize };
        spots.push((at, pad));
    }
    e.snapshot();
    // rows the document has no line for: new lines at its end
    for row in &rows[spots.len()..] {
        let row = crate::editor::attrs_fitted(&e.doc, row, e.doc.els.len());
        let els = &mut e.doc.els;
        els.push(El::Code(Code::HRt));
        els.extend(std::iter::repeat_n(El::Ch(' '), (col - margin).max(0) as usize));
        els.extend(row);
    }
    for (row, &(at, pad)) in rows.iter().zip(&spots).rev() {
        let mut ins: Vec<El> = std::iter::repeat_n(El::Ch(' '), pad).collect();
        ins.extend(crate::editor::attrs_fitted(&e.doc, row, at));
        e.doc.els.splice(at..at, ins);
    }
    e.cursor = spots.first().map_or(cur, |s| s.0 + s.1);
    e.doc.normalize_attrs_keep(&mut e.cursor);
    e.dirty();
}

#[cfg(test)]
mod tests {
    use crate::keys::{Func, Input};
    use super::*;

    fn doc(s: &str) -> Vec<El> {
        Document::from_text(s).els
    }

    fn text(wp: &Wp) -> String {
        let d = &wp.ed_ref().doc;
        d.plain_text(0, d.len())
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn start(t: &str) -> Wp {
        let mut wp = Wp::new(80, 25);
        wp.ed().set_els(doc(t));
        wp.ed().cursor = 0;
        wp
    }

    /// Block from element `s` to `t`, Ctrl-F4.
    fn block_move(wp: &mut Wp, s: usize, t: usize) {
        wp.ed().cursor = s;
        wp.input(Input::Func(Func::Block));
        wp.ed().cursor = t;
        wp.input(Input::Func(Func::Move));
    }

    fn rows_of(els: &[El], p: &[Piece]) -> Vec<Vec<El>> {
        let mut wp = start("");
        wp.ed().set_els(els.to_vec());
        super::rows_of(wp.ed_ref(), p)
    }

    const TABLE: &str = "a1\tb1\tc1\na2\tb2\tc2\na3\tb3\tc3\n";

    #[test]
    fn tabular_column_is_found() {
        let els = doc(TABLE);
        // block from "b1" to behind "b3"
        let p = column_pieces(&els, 3, 21);
        assert_eq!(p.len(), 3);
        assert_eq!(rows_of(&els, &p), vec![doc("b1"), doc("b2"), doc("b3")]);
        // the tab behind the column goes with it
        assert_eq!(p[0], Piece { a: 3, b: 5, cut: (3, 6) });
        // the last column: the tab in front of it
        let p = column_pieces(&els, 6, 26);
        assert_eq!(rows_of(&els, &p), vec![doc("c1"), doc("c2"), doc("c3")]);
        assert_eq!(p[0].cut, (5, 8));
        // start and end in different columns: both
        let p = column_pieces(&els, 0, 21);
        assert_eq!(rows_of(&els, &p), vec![doc("a1\tb1"), doc("a2\tb2"), doc("a3\tb3")]);
    }

    #[test]
    fn move_a_tabular_column_with_the_keys() {
        let mut wp = start(TABLE);
        // column b: Block, Ctrl-F4, 2 Tabular Column: highlighted
        block_move(&mut wp, 3, 21);
        keys(&mut wp, "2");
        assert_eq!(highlight(), Some(vec![(3, 6), (12, 15), (21, 24)]));
        // 1 Move
        keys(&mut wp, "1");
        assert_eq!(highlight(), None);
        assert_eq!(text(&wp), "a1\tc1\na2\tc2\na3\tc3\n");
        // to the front of column a, Enter
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Up));
        assert_eq!(wp.ed_ref().cursor, 0);
        wp.input(Input::Func(Func::Enter));
        assert_eq!(text(&wp), "b1\ta1\tc1\nb2\ta2\tc2\nb3\ta3\tc3\n");
        // Ctrl-F4, 4 Retrieve, 2 Tabular Column: once more, behind the last column
        wp.ed().cursor = 8;
        wp.input(Input::Func(Func::Move));
        keys(&mut wp, "42");
        assert_eq!(text(&wp), "b1\ta1\tc1\tb1\nb2\ta2\tc2\tb2\nb3\ta3\tc3\tb3\n");
        // undo takes the whole column out again
        wp.ed().undo();
        assert_eq!(text(&wp), "b1\ta1\tc1\nb2\ta2\tc2\nb3\ta3\tc3\n");
    }

    #[test]
    fn copy_and_delete_a_tabular_column() {
        let mut wp = start(TABLE);
        block_move(&mut wp, 6, 26);
        keys(&mut wp, "22");
        assert_eq!(text(&wp), TABLE);
        // retrieved below the text: new lines
        let end = wp.ed_ref().doc.len();
        wp.ed().cursor = end;
        wp.input(Input::Func(Func::Enter));
        assert_eq!(text(&wp), format!("{TABLE}c1\nc2\nc3"));
        // 3 Delete
        let mut wp = start(TABLE);
        block_move(&mut wp, 0, 18);
        keys(&mut wp, "23");
        assert_eq!(text(&wp), "b1\tc1\nb2\tc2\nb3\tc3\n");
        assert!(wp.ed_ref().block_anchor.is_none());
        // Cancel at the menu: nothing happens, the block stays
        let mut wp = start(TABLE);
        block_move(&mut wp, 0, 18);
        keys(&mut wp, "2");
        wp.input(Input::Func(Func::Cancel));
        assert_eq!((text(&wp).as_str(), highlight()), (TABLE, None));
    }

    #[test]
    fn rectangle_with_the_keys() {
        let mut wp = start("abcdef\nghijkl\nmnopqr\n");
        // corners: before "b" and before "l" (columns 1 to 5 of three lines)
        block_move(&mut wp, 1, 12);
        keys(&mut wp, "3");
        assert_eq!(highlight(), Some(vec![(1, 5), (8, 12)]));
        wp.input(Input::Func(Func::Cancel));
        wp.input(Input::Func(Func::Block));
        block_move(&mut wp, 1, 19);
        keys(&mut wp, "31");
        assert_eq!(text(&wp), "af\ngl\nmr\n");
        // retrieve at the end of the first line: the other lines too
        wp.ed().cursor = 2;
        wp.input(Input::Func(Func::Enter));
        assert_eq!(text(&wp), "afbcde\nglhijk\nmrnopq\n");
        // Retrieve, 3 Rectangle on the last (empty) line and beyond it
        let end = wp.ed_ref().doc.len();
        wp.ed().cursor = end;
        wp.input(Input::Func(Func::Move));
        keys(&mut wp, "43");
        assert_eq!(text(&wp), "afbcde\nglhijk\nmrnopq\nbcde\nhijk\nnopq");
        // a shorter line is filled with blanks
        let mut wp = start("abcd\nx\n");
        block_move(&mut wp, 2, 4);
        keys(&mut wp, "32");
        wp.ed().cursor = 3;
        wp.input(Input::Func(Func::Enter));
        assert_eq!(text(&wp), "abccdd\nx\n");
        let mut wp = start("abcd\nx\nabcd\n");
        block_move(&mut wp, 2, 11);
        keys(&mut wp, "32");
        assert_eq!(BUFFER.with(|b| b.borrow()[1].clone()), Some(vec![doc("cd"), doc(""), doc("cd")]));
        wp.ed().cursor = 3;
        wp.input(Input::Func(Func::Enter));
        assert_eq!(text(&wp), "abccdd\nx\nabccdd\n");
    }

    #[test]
    fn append_to_a_file() {
        let dir = std::env::temp_dir().join(format!("bsw51-append-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |n: &str| {
            let d = crate::fileio::load(&dir.join(n)).unwrap();
            d.plain_text(0, d.len())
        };
        let type_name = |wp: &mut Wp, n: &str| {
            keys(wp, &dir.join(n).display().to_string());
            wp.input(Input::Func(Func::Enter));
        };
        // Block, Ctrl-F4, 1 Block, 4 Append: the file is made
        let mut wp = start(TABLE);
        block_move(&mut wp, 0, 9);
        keys(&mut wp, "14");
        type_name(&mut wp, "block.txt");
        assert_eq!(read("block.txt"), "a1\tb1\tc1\n");
        // once more: added to its end; the text stays in the document
        block_move(&mut wp, 9, 18);
        keys(&mut wp, "14");
        type_name(&mut wp, "block.txt");
        assert_eq!(read("block.txt"), "a1\tb1\tc1\na2\tb2\tc2\n");
        assert_eq!(text(&wp), TABLE);
        // a tabular column, to a .docx
        block_move(&mut wp, 3, 21);
        keys(&mut wp, "24");
        type_name(&mut wp, "col.docx");
        assert_eq!(read("col.docx").trim_end(), "b1\nb2\nb3");
        // a rectangle
        block_move(&mut wp, 0, 10);
        keys(&mut wp, "34");
        type_name(&mut wp, "rect.txt");
        assert_eq!(read("rect.txt"), "a\na\n");
        // without Block: 2 Paragraph, 4 Append
        wp.ed().cursor = 10;
        wp.input(Input::Func(Func::Move));
        keys(&mut wp, "24");
        type_name(&mut wp, "para.txt");
        assert_eq!(read("para.txt"), "a2\tb2\tc2\n");
        assert_eq!(text(&wp), TABLE);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
