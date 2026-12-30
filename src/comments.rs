//! Document comments (Ctrl-F5, 4): create / edit / convert to text, and the
//! double-line comment box WP 5.1 shows in the edit screen (never printed).

use crate::doc::*;
use crate::grid::*;
use crate::layout::COL_WPU;
use crate::screens::*;
use crate::ui::{Screen, Wp};

/// The title of the sub-editor of a comment, and of 5.1's screen for it.
pub const TITLE: &str = "Document Comment";

thread_local! {
    /// The width of the document window: 5.1 draws a comment across it.
    static COLS: std::cell::Cell<u16> = const { std::cell::Cell::new(80) };
}

/// What the comment boxes are laid out for: the width of the window (the
/// boxes of 5.1) and whether they are those of 6.2.
pub fn view() -> (u16, bool) {
    (COLS.with(|c| c.get()), crate::dlg::on())
}

/// The window got another width, or the interface was changed: the
/// comments of the open documents are laid out anew.
pub fn sync(wp: &mut Wp) {
    COLS.with(|c| c.set(wp.window_cols().clamp(1, 1000) as u16));
    let now = view();
    let half = wp.rows / 2;
    for e in wp.docs.iter_mut().filter(|e| e.comment_view != now) {
        e.comment_view = now;
        if e.comment_box {
            e.doc.nest_start = box_start(wp.cols, e.doc.init.page_width);
            e.relayout();
        } else if e.doc.els.iter().any(|x| matches!(x, El::Code(Code::Comment(_)))) {
            e.relayout();
            // (boxes with fewer rows: what is above the cursor stays in view)
            let r = e.layout.drow_of(e.cursor);
            if r < e.top_row {
                e.top_row = r.saturating_sub(half);
            }
        }
    }
}

/// Where the box of the comment at element `el` (in line `li`) stands: its
/// first column and the columns for its text; None: it is not shown.  In
/// 5.1 it is as wide as the screen, in 6.2 as wide as the text between
/// the margins in force; neither shows one in a table, and 5.1 none in
/// text columns (all measured on the real programs).
pub fn place(doc: &Document, l: &crate::layout::Layout, li: usize, el: usize, table: bool) -> Option<(u16, u16)> {
    if table {
        return None;
    }
    let col = l.line_col.get(li).copied().flatten();
    if !crate::dlg::on() {
        return col.is_none().then(|| (0, COLS.with(|c| c.get()).saturating_sub(5).max(1)));
    }
    let (left, right) = match col.and_then(|c| l.col_blocks.get(c.block)?.x.get(c.col).copied()) {
        Some(x) => x,
        None => {
            let margin = |e: &El| if let El::Code(Code::LRMargin { left, .. }) = e { Some(*left) } else { None };
            let before = doc.els[..el.min(doc.els.len())].iter().rev().chain(doc.initial_codes.iter().rev());
            (before.filter_map(margin).next().unwrap_or(doc.init.left), l.lines[li].right)
        }
    };
    let (c0, c1) = ((left / COL_WPU).max(0), right / COL_WPU - 1);
    Some((c0.min(1000) as u16, (c1 - c0 - 1).clamp(1, 1000) as u16))
}

/// The comment text word-wrapped to `width` columns, as in the box.
pub fn box_lines(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut out = vec![];
    for para in text.split('\n') {
        let para = para.replace('\t', "    ");
        let mut line = String::new();
        // (columns of the line: a CJK character takes two)
        let mut ll = 0;
        for word in para.split(' ') {
            let wl: usize = word.chars().map(cells).sum();
            if ll > 0 && ll + 1 + wl > width {
                out.push(std::mem::take(&mut line));
                ll = 0;
            }
            if !line.is_empty() {
                line.push(' ');
                ll += 1;
            }
            // hard-break very long words
            for ch in word.chars() {
                if ll > 0 && ll + cells(ch) > width {
                    out.push(std::mem::take(&mut line));
                    ll = 0;
                }
                line.push(ch);
                ll += cells(ch);
            }
        }
        out.push(line);
    }
    while out.len() > 1 && out.last().is_some_and(|l| plain(l).is_empty()) {
        out.pop();
    }
    out
}

fn cells(ch: char) -> usize {
    if attr_mark(ch).is_some() {
        return 0;
    }
    if crate::cjk::is_cjk(ch) { 2 } else { 1 }
}

/// Draw row `r` of the box of the comment at element `el` on screen row
/// `row`; `(x, width)`: its column on the screen (6.2) and the columns for
/// its text (`place`).
pub fn draw_row(g: &mut Grid, doc: &Document, el: usize, r: usize, row: usize, (x, width): (i32, u16), th: &crate::ui::Theme) {
    let Some(El::Code(Code::Comment(text))) = doc.els.get(el) else { return };
    let six = crate::dlg::on();
    let (c0, c1) = if six { (x, x + width as i32 + 1) } else { (0, g.cols as i32 - 1) };
    let lines = box_lines(text, width as usize);
    let st = th.normal;
    let mut put = |c: i32, ch: char, st: Style| {
        if c >= 0 && (c as usize) < g.cols {
            g.put(c as usize, row, ch, st);
        }
    };
    let (a, m, b) = if r == 0 { ('╔', '═', '╗') } else if r > lines.len() { ('╚', '═', '╝') } else { ('║', ' ', '║') };
    put(c0, a, st);
    for c in c0 + 1..c1 {
        put(c, m, st);
    }
    put(c1, b, st);
    if let Some(line) = r.checked_sub(1).and_then(|k| lines.get(k)) {
        let mut c = c0 + if six { 1 } else { 2 };
        // (bold and the others as in the text: measured on both programs;
        // the lines above may have left one on)
        let mut now = AttrSet::default();
        lines[..r - 1].iter().flat_map(|l| l.chars()).filter_map(attr_mark).for_each(|(a, on)| now.set(a, on));
        for ch in line.chars() {
            if let Some((a, on)) = attr_mark(ch) {
                now.set(a, on);
                continue;
            }
            if c + cells(ch) as i32 > c1 {
                break;
            }
            put(c, ch, th.for_attrs(now));
            c += cells(ch) as i32;
        }
    }
}

// ------------------------------------------- attributes in the text

// Bold, underline and the other attributes stand in the text of a comment
// as characters of their own: U+FDD0 to U+FDDF turn attribute 0 to 15 on,
// U+FDE0 to U+FDEF off (Unicode keeps these 32 for the inside of programs).
// One that a file or the clipboard brings is no attribute: the readers leave
// it out (`plain`, `rich_text`).  `rich_text` makes such a text (every attribute
// closed, none empty), `rich_els` its codes, `plain` the text alone.

const ON: u32 = 0xFDD0;
const OFF: u32 = 0xFDE0;

/// The attribute a character of a comment turns on or off.
pub fn attr_mark(c: char) -> Option<(Attr, bool)> {
    let n = c as u32;
    match n {
        ON..=0xFDDF => Some((Attr::ALL[(n - ON) as usize], true)),
        OFF..=0xFDEF => Some((Attr::ALL[(n - OFF) as usize], false)),
        _ => None,
    }
}

/// The text of a comment without its attributes.
pub fn plain(text: &str) -> String {
    text.chars().filter(|c| attr_mark(*c).is_none()).collect()
}

/// The characters that lead from the attributes `from` to those of `to`.
pub fn change(from: AttrSet, to: AttrSet) -> String {
    let differs = Attr::ALL.into_iter().filter(|a| (*a as u32) < 16 && from.has(*a) != to.has(*a));
    differs.filter_map(|a| char::from_u32(if to.has(a) { ON } else { OFF } + a as u32)).collect()
}

/// The text of a comment in pieces of the same attributes.
pub fn runs(text: &str) -> Vec<(AttrSet, String)> {
    let mut out: Vec<(AttrSet, String)> = vec![];
    let mut now = AttrSet::default();
    for c in text.chars() {
        if let Some((a, on)) = attr_mark(c) {
            now.set(a, on);
        } else if let Some((_, t)) = out.last_mut().filter(|(a, _)| *a == now) {
            t.push(c);
        } else {
            out.push((now, c.to_string()));
        }
    }
    out
}

/// The codes of a comment's text (always in pairs).
pub fn rich_els(text: &str) -> Vec<El> {
    text_to_els(&tidy(text))
        .into_iter()
        .map(|e| match e {
            El::Ch(c) => match attr_mark(c) {
                Some((a, true)) => El::Code(Code::AttrOn(a)),
                Some((a, false)) => El::Code(Code::AttrOff(a)),
                None => e,
            },
            e => e,
        })
        .collect()
}

/// The text of a comment from its codes, the attributes kept.
pub fn rich_text(els: &[El]) -> String {
    let mark = |a: Attr, from: u32| char::from_u32(from + a as u32).filter(|_| (a as u32) < 16);
    let marked: Vec<El> = els
        .iter()
        .filter_map(|e| match e {
            El::Code(Code::AttrOn(a)) => mark(*a, ON).map(El::Ch),
            El::Code(Code::AttrOff(a)) => mark(*a, OFF).map(El::Ch),
            El::Ch(c) if attr_mark(*c).is_some() => None,
            e => Some(e.clone()),
        })
        .collect();
    tidy(&els_to_text(&marked))
}

/// The text of a comment from a file whose attributes end with every
/// paragraph: one that goes on in the next line is one pair again.
pub fn joined(text: &str) -> String {
    let mut chars: Vec<(AttrSet, char)> = runs(text).into_iter().flat_map(|(a, t)| t.chars().map(move |c| (a, c)).collect::<Vec<_>>()).collect();
    for k in 1..chars.len() {
        if chars[k].1 == '\n' {
            let next = chars[k..].iter().find(|(_, c)| *c != '\n').map(|x| x.0);
            if next == Some(chars[k - 1].0) {
                chars[k].0 = chars[k - 1].0;
            }
        }
    }
    let (mut out, mut now) = (String::new(), AttrSet::default());
    for (a, c) in chars {
        out.push_str(&change(now, a));
        out.push(c);
        now = a;
    }
    tidy(&out)
}

/// Attributes turned on only where text follows, and all closed at the end.
pub fn tidy(text: &str) -> String {
    let mut out = String::new();
    let (mut now, mut open) = (AttrSet::default(), vec![]);
    for c in text.chars() {
        if let Some((a, on)) = attr_mark(c) {
            now.set(a, on);
            continue;
        }
        switch(&mut out, &mut open, now);
        out.push(c);
    }
    switch(&mut out, &mut open, AttrSet::default());
    out
}

/// From the attributes that are open to those of `now`, the last opened
/// closed first.
fn switch(out: &mut String, open: &mut Vec<Attr>, now: AttrSet) {
    while let Some(k) = open.iter().position(|a| !now.has(*a)) {
        // (what was opened later is closed and opened again: pairs nest)
        for a in open.drain(k..).rev() {
            out.extend(char::from_u32(OFF + a as u32));
        }
    }
    for a in Attr::ALL {
        if (a as u32) < 16 && now.has(a) && !open.contains(&a) {
            out.extend(char::from_u32(ON + a as u32));
            open.push(a);
        }
    }
}

// ------------------------------------------------- 5.1's comment screen

/// The text of a comment on 5.1's screen for it: (column, row, columns,
/// rows) of the text inside the large box; None on every other screen.
/// The measures are those of the real 5.1 on 80 x 25 (the box in rows 2 to
/// 19, columns 0 to 78, its text from column 2 on).
pub fn area(wp: &Wp) -> Option<(usize, usize, usize, usize)> {
    wp.ed_ref().comment_box.then(|| (2, 3, wp.cols.saturating_sub(4).max(1), wp.rows.saturating_sub(9).max(1)))
}

/// The codes the text of a comment starts with on its screen: as wide as the box, whatever the font and margins of the document.
fn box_start(cols: usize, page_width: i32) -> Vec<El> {
    let width = cols.saturating_sub(5).max(1) as i32 * COL_WPU;
    vec![
        El::Code(Code::LRMargin { left: 0, right: page_width - width }),
        El::Code(Code::Just(Justify::Left)),
        El::Code(Code::LineSpacing(100)),
        El::Code(Code::Font(FontSpec { name: "Courier".into(), size_cpt: 1200 })),
    ]
}

/// The screen on which 5.1 has a comment typed: its title, a large box
/// with the text, and "Press Exit when done".
pub fn draw_editor(wp: &Wp, g: &mut Grid) {
    let Some((x, y, w, h)) = area(wp) else { return };
    let (st, bold) = (wp.theme.normal, wp.theme.bold);
    g.text(0, 0, TITLE, bold);
    let (top, bottom, right) = (y - 1, y + h, wp.cols.saturating_sub(2));
    let mut put = |c: usize, r: usize, ch: char| {
        if c < g.cols && r < g.rows {
            g.put(c, r, ch, st);
        }
    };
    for r in top..=bottom {
        let (a, m, b) = if r == top { ('╔', '═', '╗') } else if r == bottom { ('╚', '═', '╝') } else { ('║', ' ', '║') };
        for c in 0..=right {
            put(c, r, if c == 0 { a } else if c == right { b } else { m });
        }
    }
    // (the text as on every editing screen, in a grid as large as the box)
    let mut sub = Grid::new(w, h, st);
    let cur = wp.draw_doc(&mut sub, wp.cur, 0, h, true);
    for r in (0..h).filter(|r| y + r < g.rows) {
        for c in (0..w).filter(|c| x + c < right.min(g.cols)) {
            if let Some(cell) = sub.get(c, r) {
                g.cells[(y + r) * g.cols + x + c] = *cell;
            }
        }
    }
    g.cursor = cur.map(|(c, r)| ((c + x).min(g.cols - 1), (r + y).min(g.rows - 1)));
    let row = wp.status_row();
    g.fill_row(row, 0, g.cols, ' ', st);
    if let Some(m) = &wp.message {
        g.text(0, row, &crate::ui::status_text(m, true, g.cols), st);
    } else {
        let mut c = 0;
        for (t, s) in [("Press ", st), ("Exit", bold), (" when done", st)] {
            c = g.text(c, row, t, s);
        }
    }
}

/// A key on 5.1's comment screen that is not like that of the other
/// sub-editors: Cancel asks "Cancel changes?" (an unchanged text is left at
/// once), the Repeat key does the same, Ctrl-PgDn deletes the rest without a
/// question, and the functions that put codes into the text or open a menu do
/// nothing (each tried on the real 5.1; Bold and Underline it takes).
pub fn box_key(sub: &mut crate::subedit::SubEdit, wp: &mut Wp, i: &crate::keys::Input) -> Option<crate::ui::Outcome> {
    use crate::keys::{Func::*, Input};
    use crate::ui::Outcome;
    let Input::Func(f) = i else { return None };
    match f {
        // (a waiting Move or a block is ended first, as everywhere)
        Cancel | Esc if wp.ed_ref().block_anchor.is_none() => {
            if !sub.changed(wp) {
                sub.abandon(wp);
                return Some(Outcome::Close);
            }
            Some(Outcome::Push(YesNo::new("Cancel changes?", false, |wp, yes| {
                if yes {
                    discard(wp);
                }
                None
            })))
        }
        DelEop => {
            wp.ed().delete_eop();
            wp.after_edit();
            Some(Outcome::Keep)
        }
        // (a macro does run here: its keys come to this screen too; Help
        // opens)
        GoTo | Compose | MacroDefine | MacroCommands | Keyboard => Some(Outcome::Keep),
        Tab | MarRel | Indent | DblIndent | Center | FlushRight | TabAlign | HardPage | Font | Format | Style | Footnote | Graphics | ColumnsTable
        | DateOutline | MarkText | MergeCodes | EndField | MergeSort | RevealCodes | Block | Move | SearchFwd | SearchBack | Replace | Spell | Thesaurus | TextInOut
        | List | Retrieve | Save | Print | Setup | Shell | Screen | Switch | MenuBar | Macro => Some(Outcome::Keep),
        _ => None,
    }
}

/// Is a comment being typed in the 6.2 interface (Undelete offers
/// "3. Discard Changes and Exit" there)?
pub fn may_discard(wp: &Wp) -> bool {
    crate::dlg::on() && wp.screens.iter().rev().find_map(|s| s.sub_edit()).is_some_and(|s| s.is_comment())
}

/// Leave the text being edited (a comment, a note, a header) as it was.
pub fn cancel_sub(wp: &mut Wp) {
    if let Some(mut top) = wp.screens.pop() {
        match top.sub_edit_mut() {
            Some(s) => s.abandon(wp),
            None => wp.screens.push(top),
        }
    }
}

/// Leave the comment on the top of the screens as it was.
pub fn discard(wp: &mut Wp) {
    if !wp.screens.last().and_then(|s| s.sub_edit()).is_some_and(|s| s.is_comment()) {
        return;
    }
    cancel_sub(wp);
}

/// Open the text of a comment: in the 5.1 interface on the screen with the
/// large box, in 6.2 as every text; the cursor at its start, as both do.
fn open(wp: &mut Wp, text: &str, on_done: impl FnOnce(&mut Wp, Vec<El>) + 'static) {
    crate::subedit::open(wp, TITLE, rich_els(text), false, on_done);
    let (cols, six) = (wp.cols, crate::dlg::on());
    let e = wp.ed();
    e.cursor = 0;
    if !six {
        e.comment_box = true;
        e.doc.nest_start = box_start(cols, e.doc.init.page_width);
        e.relayout();
    }
    wp.after_edit();
}

/// Draw row `r` of the box that shows the subdocument code at element
/// `el`: in 5.1 as wide as the screen, in 6.2 as the text between the
/// margins (both measured on the real programs).
pub fn draw_subdoc_row(g: &mut Grid, doc: &Document, el: usize, r: usize, row: usize, left: i32, (st, bold): (Style, Style)) {
    let Some(El::Code(Code::Mark(m))) = doc.els.get(el) else { return };
    let six = crate::dlg::on();
    let (word, name) = match m {
        Mark::Subdoc(f) => ("Subdoc:", f),
        Mark::SubdocStart(f) => (if six { "Subdoc Begin:" } else { "Subdoc Start:" }, f),
        Mark::SubdocEnd(f) => ("Subdoc End:", f),
        _ => return,
    };
    let (c0, c1) = if six {
        let c0 = doc.init.left / COL_WPU;
        (c0 - left, ((doc.init.page_width - doc.init.right) / COL_WPU - 1).max(c0 + 12) - left)
    } else {
        (0, g.cols as i32 - 1)
    };
    let mut put = |c: i32, ch: char, st: Style| {
        if c >= 0 && (c as usize) < g.cols {
            g.put(c as usize, row, ch, st);
        }
    };
    let (a, m, b) = [('┌', '─', '┐'), ('│', ' ', '│'), ('└', '─', '┘')][r.min(2)];
    put(c0, a, st);
    for c in c0 + 1..c1 {
        put(c, m, st);
    }
    put(c1, b, st);
    if r == 1 {
        let from = c0 + if six { 1 } else { 2 };
        let text = word.chars().map(|c| (c, bold)).chain([(' ', st)]).chain(name.chars().map(|c| (c, st)));
        for (c, (ch, s)) in (from..c1).zip(text) {
            put(c, ch, s);
        }
    }
}

pub fn text_to_els(s: &str) -> Vec<El> {
    Document::from_text(s).els
}

pub fn els_to_text(els: &[El]) -> String {
    let mut d = Document::new();
    d.els = els.to_vec();
    d.plain_text(0, d.len())
}

/// The comment WP would edit: the first one before the cursor (searching
/// backwards), else the first one after it.
fn find_comment(wp: &Wp) -> Option<usize> {
    let e = wp.ed_ref();
    let is_c = |x: &El| matches!(x, El::Code(Code::Comment(_)));
    let cur = e.cursor.min(e.doc.els.len());
    e.doc.els[..cur].iter().rposition(is_c).or_else(|| e.doc.els[cur..].iter().position(is_c).map(|k| k + cur))
}

pub fn create(wp: &mut Wp) {
    let six = crate::dlg::on();
    if six {
        // (6.2: the block becomes the comment at once; in a table there is
        // no comment, nothing happens; both measured)
        if crate::tables::table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_some() {
            return;
        }
        if wp.ed_ref().block_anchor.is_some() {
            return crate::menus::block_to_comment(wp);
        }
    }
    open(wp, "", move |wp, els| {
        let t = rich_text(&els);
        // (5.1 makes no empty comment, 6.2 does)
        if six || !plain(&t).trim().is_empty() {
            wp.ed().insert_code(Code::Comment(t));
        }
    });
}

pub fn edit(wp: &mut Wp) {
    let Some(idx) = find_comment(wp) else {
        wp.flash("* Not found *");
        return;
    };
    let Some(El::Code(Code::Comment(t))) = wp.ed_ref().doc.els.get(idx).cloned() else { return };
    open(wp, &t.clone(), move |wp, els| {
        let new = rich_text(&els);
        let e = wp.ed();
        if let Some(El::Code(Code::Comment(old))) = e.doc.els.get(idx) {
            if *old != new {
                e.snapshot();
                e.doc.els[idx] = El::Code(Code::Comment(new));
                e.modified = true;
            }
            // (5.1 leaves the cursor behind the comment)
            if !crate::dlg::on() {
                e.cursor = idx + 1;
            }
            e.relayout();
        }
    });
}

pub fn convert_to_text(wp: &mut Wp) {
    let Some(idx) = find_comment(wp) else {
        wp.flash("* Not found *");
        return;
    };
    let e = wp.ed();
    let Some(El::Code(Code::Comment(t))) = e.doc.els.get(idx).cloned() else { return };
    let els = rich_els(&t);
    let n = els.len();
    e.snapshot();
    e.doc.els.splice(idx..idx + 1, els);
    // (5.1: at the start of the text; 6.2: where it was; both measured)
    e.cursor = if !crate::dlg::on() { idx } else if e.cursor > idx { e.cursor - 1 + n } else { e.cursor };
    e.modified = true;
    e.relayout();
}

/// Ctrl-F5, 4: `Comment: 1 Create; 2 Edit; 3 Convert to Text: 0`.
pub fn menu() -> Box<dyn Screen> {
    MenuLine::new(&["~Create", "~Edit", crate::dlg::by_ui("Convert to ~Text", "Con~vert to Text")], |wp, k| {
        match k {
            0 => create(wp),
            1 => edit(wp),
            _ => {
                convert_to_text(wp);
                wp.after_edit();
            }
        }
        None
    })
    .prefix("Comment: ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrap_and_rows() {
        let lines = box_lines(&"wort ".repeat(40), 60);
        assert!(lines.len() >= 3, "{lines:?}");
        assert!(lines.iter().all(|l| l.chars().count() <= 60));
        assert_eq!(box_lines("a\nb", 60).len(), 2);
    }
    #[test]
    fn comment_box_rows_in_layout() {
        let mut d = Document::from_text("Hallo\nWelt");
        d.els.insert(2, El::Code(Code::Comment("Notiz".into())));
        let l = crate::layout::layout(&d, &crate::layout::MonoMetrics);
        let n = l.drows.iter().filter(|r| matches!(r, crate::layout::DRow::Comment { .. })).count();
        assert_eq!(n, 3);
        // comments take no space on paper
        let l2 = crate::layout::layout(&Document::from_text("Hallo\nWelt"), &crate::layout::MonoMetrics);
        assert_eq!(l.lines[1].y, l2.lines[1].y);
    }
}
