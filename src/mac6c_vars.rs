//! System variables of the 6.x macro language (see `mac6c.rs`): what a
//! macro reads about the program and about the document at the cursor.
//!
//! Measurements are `Val::Unit` (1200ths of an inch), states 1 / 0, the
//! variables with a table of values in the language give those numbers.
//! A variable about something this program does not have is not in the
//! table: the interpreter then says that it is not available.
//!
//! Not here, and why:
//! * the variables that are read between a `…Create` / `…Edit` command and
//!   its `…End` (`?Border…`, `?Box…` but `?BoxNumber`, `?Fill…`,
//!   `?GraphicsLine…`, `?LineSegment…`, `?DropCap…` but the two states):
//!   they show the thing being edited, which the commands of those groups keep;
//! * `?Dialog`, `?DialogControl`, `?Entry`, `?List`: the numbers 6.2 gives
//!   its own dialog boxes;
//! * the mouse as hardware (`?Mouse…`), the shell, the network (`?Initials`, `?NetworkType`, `?ShellVersion…`);
//! * the print queue of 6.2 (`?Print…`): jobs go to the system at once;
//! * the document summary fields a document here does not have;
//! * `?PathPrinterPersonal`, `?PathGraphicsPersonal`, `?TempDocName`: no
//!   such places;
//! * `?KeyPressed`, `?OriginalKey`, `?NotFound`, `?Initials`, `?Dialog`,
//!   `?DialogControl`, `?Entry`, `?List` are the interpreter's own
//!   (`mac6_vm.rs`, `vm_sysvar`).

use crate::doc::{Attr, Code, Document, El, Justify, NoteKind, TabKind, VAlign};
use crate::editor::Editor;
use crate::fmt::Fmt;
use crate::mac6::Val;
use crate::mac6_vm::SV;
use crate::tables::Table;
use crate::ui::{ScreenKind, Wp};

fn n(v: impl Into<f64>) -> Val {
    Val::Num(v.into())
}

fn s(v: &str) -> Val {
    Val::Str(v.to_string())
}

/// A measurement (1200ths of an inch).
fn u(wpu: i32) -> Val {
    Val::Unit(wpu as f64)
}

// ------------------------------------------------------- codes as numbers

/// The number of a 6.x code: its code byte and its sub-code byte as one
/// signed 16-bit number (hard return: 0xD004 = -12284).
fn num16(code: u8, sub: u8) -> i64 {
    ((code as u16) << 8 | sub as u16) as i16 as i64
}

// The codes a 6.x file holds as one byte, as 6.2 names them to a macro
// (measured with the real 6.2), and the codes of a table, which the writer
// only makes for a whole table.
const HARD_RETURN: i64 = -12284; // D0/04
const HARD_PAGE: i64 = -12279; // D0/09
const HARD_COLUMN: i64 = -12281; // D0/07
const TABLE_CELL: i64 = -12278; // D0/0A
const TABLE_ROW: i64 = -12277; // D0/0B
const TABLE_OFF: i64 = -12271; // D0/11
const TABLE_DEF: i64 = -11222; // D4/2A
const HARD_SPACE: i64 = -32512; // 81/00
const SOFT_HYPHEN: i64 = -32256; // 82/00
/// A code of this program that a 6.x file has no code for.
const OTHER_CODE: i64 = -1;

/// The text of a document with these elements, as the 6.x writer makes it.
fn body(els: Vec<El>) -> Vec<u8> {
    let mut d = Document::new();
    d.els = els;
    let f = crate::fmt_wp6w::write(&d);
    let at = f.get(4..8).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    f.get(at..).map(|b| b.to_vec()).unwrap_or_default()
}

/// The numbers of the codes in a piece of 6.x text, in their order
/// (characters are no codes).
fn codes_in(b: &[u8]) -> Vec<i64> {
    // the sizes of the codes F0 … FE (F0 is a character of the character sets)
    const FIXED: [usize; 15] = [4, 5, 3, 3, 3, 3, 4, 4, 4, 5, 5, 6, 6, 8, 8];
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        let c = b[i];
        i += match c {
            0..=0x7F => 1,
            0x81 => {
                out.push(HARD_SPACE);
                1
            }
            0x82 => {
                out.push(SOFT_HYPHEN);
                1
            }
            0xCC => {
                out.push(HARD_RETURN);
                1
            }
            0xC7 => {
                out.push(HARD_PAGE);
                1
            }
            0x80..=0xCF => 1,
            0xD0..=0xEF => {
                let Some(len) = b.get(i + 2..i + 4).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize) else { break };
                out.push(num16(c, b[i + 1]));
                len.max(4)
            }
            _ => {
                if c != 0xF0 {
                    out.push(num16(c, b.get(i + 1).copied().unwrap_or(0)));
                }
                FIXED.get(c as usize - 0xF0).copied().unwrap_or(1)
            }
        };
    }
    out
}

/// The number of the code the 6.x writer makes of `el` standing behind
/// `before`.  Where it writes several codes for one of this program (a
/// font and its size, the two margins, a note and its end), the code at
/// the cursor is the nearest one, as in 6.2: the last one to the `left`
/// of the cursor, the first one to its right.
fn written(before: &[El], el: &El, left: bool) -> Option<i64> {
    let a = body(before.to_vec());
    let b = body(before.iter().chain(std::iter::once(el)).cloned().collect());
    let p = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
    let codes = codes_in(&b[p..]);
    if left { codes.last().copied() } else { codes.first().copied() }
}

/// The number 6.2 gives for the element at `i` of the document (0: none
/// there, or a character).
fn code_number(e: &mut Editor, i: Option<usize>, left: bool) -> i64 {
    let Some(i) = i.filter(|i| *i < e.doc.els.len()) else { return 0 };
    let El::Code(c) = &e.doc.els[i] else {
        // (two characters are codes in a 6.x file)
        return match e.doc.els[i] {
            El::Ch('\u{a0}') => HARD_SPACE,
            El::Ch('\u{ad}') => SOFT_HYPHEN,
            _ => 0,
        };
    };
    let col = |on: bool| {
        let def = El::Code(Code::ColDef { kind: crate::doc::ColKind::Newspaper, cols: vec![(1200, 4800), (5400, 9000)] });
        if on { vec![def] } else { vec![def, El::Code(Code::ColOn)] }
    };
    match c {
        Code::HRt => HARD_RETURN,
        Code::HPg => {
            // in text columns a hard page ends the column
            let in_cols = e.doc.els[..i].iter().rev().find_map(|x| match x {
                El::Code(Code::ColOn) => Some(true),
                El::Code(Code::ColOff) => Some(false),
                _ => None,
            });
            if in_cols == Some(true) { HARD_COLUMN } else { HARD_PAGE }
        }
        Code::HardSpace => HARD_SPACE,
        Code::SoftHyphen => SOFT_HYPHEN,
        // (the minus sign of 6.2 is a character)
        Code::HardHyphen => 0,
        // a tab of the tab settings: its kind stands in the sub-code
        Code::Tab => {
            e.ensure_layout();
            let li = e.layout.line_of(i);
            let sub = match e.layout.lines.get(li).map_or(TabKind::Left, |l| l.tab_kind(i)) {
                TabKind::Left => 0x10,
                TabKind::Center => 0x50,
                TabKind::Right => 0x90,
                TabKind::Decimal => 0xD0,
            };
            num16(0xE0, sub | 1)
        }
        Code::TblDef { .. } | Code::TblOpt(_) => TABLE_DEF,
        Code::Row => TABLE_ROW,
        Code::TblOff => TABLE_OFF,
        // the first cell of a row is the row code of 6.x; what a cell
        // holds about itself is part of its code there
        Code::Cell | Code::Join { .. } | Code::CellFmt(_) | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::NumVal { .. } | Code::Formula(_) | Code::TblName { .. } => {
            let cell = e.doc.els[..=i].iter().rposition(|x| matches!(x, El::Code(Code::Cell)));
            let first = cell.and_then(|k| k.checked_sub(1)).is_some_and(|k| matches!(e.doc.els[k], El::Code(Code::Row)));
            if first {
                TABLE_ROW
            } else {
                TABLE_CELL
            }
        }
        // the definition of text columns and "columns on" are one code in 6.x
        Code::ColDef { .. } | Code::ColOn => written(&col(true), &El::Code(Code::ColOn), left).unwrap_or(OTHER_CODE),
        Code::ColOff => written(&col(false), &El::Code(Code::ColOff), left).unwrap_or(OTHER_CODE),
        Code::FltCellEnd => written(&[El::Code(Code::FltCell("1".into()))], &El::Code(Code::FltCellEnd), left).unwrap_or(OTHER_CODE),
        // (the writer has no kerning; the number is the one 6.2 gives)
        Code::Fmt(Fmt::Kern(_)) => num16(0xD4, 0x16),
        // (the writer leaves an empty comment out)
        Code::Comment(_) => num16(0xD4, 0x1D),
        _ => written(&[], &e.doc.els[i], left).unwrap_or(OTHER_CODE),
    }
}

// ------------------------------------------------------------ the cursor

/// The table the cursor is in, and its row and column there.
fn cell(wp: &Wp) -> Option<(Table, usize, usize)> {
    let e = wp.ed_ref();
    let t = crate::tables::table_at(&e.doc.els, e.cursor)?;
    let (r, c) = t.locate(e.cursor)?;
    Some((t, r, c))
}

/// Where the text of the cursor's cell starts (behind the codes that say
/// something about the cell), and where the cell ends.
fn cell_text(wp: &Wp) -> Option<(usize, usize)> {
    let (t, r, c) = cell(wp)?;
    let els = &wp.ed_ref().doc.els;
    let (mut a, b) = t.cell_range(els, r, c);
    while a < b && matches!(&els[a], El::Code(c) if !matches!(c, Code::HRt | Code::Tab | Code::AttrOff(_))) {
        a += 1;
    }
    Some((a, b))
}

/// Is this attribute on for the text of the cursor's cell?
fn cell_attr(wp: &Wp, a: Attr) -> Val {
    n(cell_text(wp).is_some_and(|(at, _)| wp.ed_ref().doc.attrs_at(at).has(a)))
}

fn cell_plain(wp: &Wp) -> bool {
    cell_text(wp).is_none_or(|(at, _)| wp.ed_ref().doc.attrs_at(at).is_empty())
}

/// Is this attribute on at the cursor?
fn font_attr(wp: &Wp, a: Attr) -> Val {
    let e = wp.ed_ref();
    n(e.doc.attrs_at(e.cursor).has(a))
}

/// The numbers of the Justification command.
fn just_number(j: Justify) -> i64 {
    match j {
        Justify::Left => 0,
        Justify::Full => 1,
        Justify::Center => 2,
        Justify::Right => 3,
        Justify::FullAll => 4,
    }
}

/// The paper of the page the cursor is on: width and height.
fn paper(wp: &mut Wp) -> (i32, i32) {
    let e = wp.ed();
    let page = e.status_pos().0.max(1) as usize;
    match e.layout.page_paper.get(page - 1).cloned().flatten() {
        Some(p) => (p.w, p.h),
        None => (e.doc.init.page_width, e.doc.init.page_height),
    }
}

/// One of the numbers of page numbering at the cursor: 0 page, 1 secondary
/// page, 2 chapter, 3 volume.
fn page_number(wp: &mut Wp, which: u8) -> Val {
    let e = wp.ed();
    let page = e.status_pos().0.max(1);
    let st = crate::fmt::NumState::at(&e.doc, e.cursor, |k| e.layout.lines.get(e.layout.line_of(k)).map_or(1, |l| l.page.max(1)));
    n(st.num(which, page))
}

/// The number of the last footnote (endnote) before the cursor: 0 = none.
fn note_number(wp: &mut Wp, end: bool) -> Val {
    let e = wp.ed();
    e.ensure_layout();
    let kind = if end { NoteKind::End } else { NoteKind::Foot };
    let last = e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rposition(|x| matches!(x, El::Code(Code::Note { kind: k, .. }) if *k == kind));
    n(last.and_then(|i| e.layout.note_nums.get(&i).copied()).unwrap_or(0))
}

// ------------------------------------------------------------- the state

/// The title of the text being edited on a screen of its own (a note, a
/// header …): what that screen writes on the status line.
fn sub_title(wp: &Wp) -> Option<String> {
    let sc = wp.screens.iter().rev().find(|x| x.kind() == ScreenKind::SubEdit)?;
    // (its screen has another line there)
    if sc.sub_edit().is_some_and(|s| s.is_comment()) {
        return Some(crate::comments::TITLE.into());
    }
    let mut g = crate::grid::Grid::new(wp.cols.max(80), wp.rows.max(25), wp.theme.normal);
    sc.draw(wp, &mut g);
    let row = wp.status_row().min(g.rows - 1);
    let line: String = (0..g.cols).map(|c| g.cells[row * g.cols + c].ch).collect();
    Some(line.split(":  Press ").next().unwrap_or("").trim().to_string())
}

/// The numbers of ?Substructure.
fn substructure(wp: &Wp) -> i64 {
    let Some(t) = sub_title(wp) else { return 0 };
    let hf = (0..6u8).find(|k| t == crate::doc::hf_name(*k));
    match t.as_str() {
        "Footnote" => 1,
        "Endnote" => 2,
        _ if hf.is_some() => 3 + hf.unwrap() as i64,
        "ToA Full Form" => 9,
        "Box Caption" => 10,
        "Box" => 11,
        "Box Equation" => 12,
        "Document Comment" => 13,
        x if x.starts_with("Envelope: Mailing") => 14,
        x if x.starts_with("Envelope: Return") => 15,
        x if x.starts_with("Initial Codes") || x == "Style" || x == "Delay Codes" => 256,
        x if x.starts_with("Macro") => 1024,
        // (another text of a code: the search in codes opens them)
        _ => 256,
    }
}

/// A directory as 6.2 gives one: with the separator at its end.
fn dir(p: &std::path::Path) -> Val {
    let d = p.to_string_lossy().into_owned();
    if d.is_empty() || d.ends_with(['\\', '/']) { Val::Str(d) } else { Val::Str(d + std::path::MAIN_SEPARATOR_STR) }
}

/// Local time now: seconds of the day, and hundredths.
fn clock() -> (i64, i64) {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    ((d.as_secs() as i64 + crate::sys::utc_offset_secs()).rem_euclid(86400), d.subsec_millis() as i64 / 10)
}

pub const VARS: &[(&str, SV)] = &[
    // the keys held with the key pressed last (6.2 reads the keyboard itself: Shift, Ctrl and Alt
    // held while the macro of a key runs are those of that key); the lock keys: off
    ("KeyAlt", |wp| n(wp.last_key.is_some_and(|k| k.m.alt))),
    ("KeyCtrl", |wp| n(wp.last_key.is_some_and(|k| k.m.ctrl))),
    ("KeyLeftShift", |wp| n(wp.last_key.is_some_and(|k| k.m.shift))),
    ("KeyRightShift", |_| n(0)),
    ("KeyCapsLock", |_| n(0)),
    ("KeyNumLock", |_| n(0)),
    ("KeyScrollLock", |_| n(0)),
    // QuickCorrect's options (Writing Tools)
    ("CapBeginSentence", |wp| n(wp.settings.ext.qc.capitalize)),
    ("IrregularCap", |wp| n(wp.settings.ext.qc.two_caps(wp.settings.ext.autocorrect))),
    ("SingleSpaceInSentence", |wp| n(wp.settings.ext.qc.double_space)),
    ("EndOfSentenceSpacing", |wp| n(wp.settings.ext.qc.sentence)),
    ("UseRegQuotesWithNumbers", |wp| n(wp.settings.ext.qc.regular_numbers)),
    // QuickFormat is waiting for the text to take the format (not in the manual)
    ("QuickFormatMode", |_| n(u8::from(crate::extras::quick_armed().is_some()))),
    // ---- the cursor: where it is, what stands beside it
    ("LeftChar", |wp| {
        let e = wp.ed_ref();
        match e.cursor.checked_sub(1).and_then(|i| e.doc.els.get(i)) {
            Some(El::Ch(c)) => s(&c.to_string()),
            _ => s(""),
        }
    }),
    ("RightChar", |wp| {
        let e = wp.ed_ref();
        match e.doc.els.get(e.cursor) {
            Some(El::Ch(c)) => s(&c.to_string()),
            _ => s(""),
        }
    }),
    ("LeftCode", |wp| {
        let e = wp.ed();
        let at = e.cursor.checked_sub(1);
        n(code_number(e, at, true) as f64)
    }),
    ("RightCode", |wp| {
        let e = wp.ed();
        let at = Some(e.cursor);
        n(code_number(e, at, false) as f64)
    }),
    ("Page", |wp| page_number(wp, 0)),
    ("PageSecondary", |wp| page_number(wp, 1)),
    ("PageChapter", |wp| page_number(wp, 2)),
    ("PageVolume", |wp| page_number(wp, 3)),
    ("Line", |wp| u(wp.ed().status_pos().1)),
    ("Position", |wp| u(wp.ed().status_pos().2)),
    // the text column, or the column of the table; 0 outside both
    ("Column", |wp| {
        if let Some((_, _, c)) = cell(wp) {
            return n(c as f64 + 1.0);
        }
        wp.ed().ensure_layout();
        n(crate::columns::status_col(wp.ed_ref()).unwrap_or(0) as f64)
    }),
    ("Row", |wp| n(cell(wp).map_or(0.0, |(_, r, _)| r as f64 + 1.0))),
    ("Cell", |wp| s(&cell(wp).map(|(_, r, c)| format!("{}{}", crate::tables::col_letter(c), r + 1)).unwrap_or_default())),
    ("DocNumber", |wp| n(wp.cur as f64 + 1.0)),
    // ---- block
    ("BlockActive", |wp| n(wp.ed_ref().block_anchor.is_some())),
    ("BlockedText", |wp| s(&wp.ed_ref().block_els().map(|e| crate::mac6c::plain(&e)).unwrap_or_default())),
    // ---- attributes at the cursor
    ("FontBold", |wp| font_attr(wp, Attr::Bold)),
    ("FontDoubleUnderline", |wp| font_attr(wp, Attr::DblUnderline)),
    ("FontExtraLarge", |wp| font_attr(wp, Attr::ExtraLarge)),
    ("FontFine", |wp| font_attr(wp, Attr::Fine)),
    ("FontItalics", |wp| font_attr(wp, Attr::Italic)),
    ("FontLarge", |wp| font_attr(wp, Attr::Large)),
    ("FontNormal", |wp| {
        let e = wp.ed_ref();
        n(e.doc.attrs_at(e.cursor).is_empty())
    }),
    ("FontOutline", |wp| font_attr(wp, Attr::Outline)),
    ("FontRedline", |wp| font_attr(wp, Attr::Redline)),
    ("FontShadow", |wp| font_attr(wp, Attr::Shadow)),
    ("FontSmall", |wp| font_attr(wp, Attr::Small)),
    ("FontSmallCaps", |wp| font_attr(wp, Attr::SmallCaps)),
    ("FontStrikeout", |wp| font_attr(wp, Attr::Strikeout)),
    ("FontSubscript", |wp| font_attr(wp, Attr::Subscript)),
    ("FontSuperscript", |wp| font_attr(wp, Attr::Superscript)),
    ("FontUnderline", |wp| font_attr(wp, Attr::Underline)),
    ("FontVeryLarge", |wp| font_attr(wp, Attr::VeryLarge)),
    // ---- the format at the cursor
    ("MarginLeft", |wp| {
        let e = wp.ed_ref();
        u(e.format_state_at(e.cursor).left)
    }),
    ("MarginRight", |wp| {
        let e = wp.ed_ref();
        u(e.format_state_at(e.cursor).right)
    }),
    ("MarginTop", |wp| {
        let e = wp.ed_ref();
        u(e.format_state_at(e.cursor).top)
    }),
    ("MarginBottom", |wp| {
        let e = wp.ed_ref();
        u(e.format_state_at(e.cursor).bottom)
    }),
    ("Justification", |wp| {
        let e = wp.ed_ref();
        n(just_number(e.format_state_at(e.cursor).just) as f64)
    }),
    ("PageWidth", |wp| u(paper(wp).0)),
    ("PageHeight", |wp| u(paper(wp).1)),
    ("Language", |wp| s(&crate::fmtmenu::doc_lang_at_cursor(wp).unwrap_or_else(|| crate::spell::current_lang(wp)))),
    ("Footnote", |wp| note_number(wp, false)),
    ("Endnote", |wp| note_number(wp, true)),
    // the number the next graphics box behind the cursor has (or would get)
    ("BoxNumber", |wp| {
        let e = wp.ed_ref();
        n(e.doc.els[..e.cursor.min(e.doc.els.len())].iter().filter(|x| matches!(x, El::Code(Code::GBox(_)))).count() as f64 + 1.0)
    }),
    ("DropCapInParagraph", |wp| {
        let e = wp.ed_ref();
        let at = e.cursor.min(e.doc.els.len());
        let from = e.doc.els[..at].iter().rposition(|x| matches!(x, El::Code(Code::HRt | Code::HPg))).map_or(0, |k| k + 1);
        let to = e.doc.els[at..].iter().position(|x| matches!(x, El::Code(Code::HRt | Code::HPg))).map_or(e.doc.els.len(), |k| at + k);
        n(e.doc.els[from..to].iter().any(|x| matches!(x, El::Code(Code::Fmt(Fmt::DropCap { .. })))))
    }),
    // (a drop cap is one code here: never "being edited")
    ("DropCapState", |_| n(0)),
    // ---- tables
    ("InTable", |wp| n(cell(wp).is_some())),
    ("TableLastCell", |wp| n(cell(wp).is_some_and(|(t, r, c)| r + 1 == t.rows.len() && c + 1 == t.rows[r].len()))),
    ("RowHeader", |wp| n(cell(wp).is_some_and(|(t, r, _)| r < crate::tables::opt_at(&wp.ed_ref().doc.els, t.def).header_rows as usize))),
    ("CellAlignment", |wp| {
        let v = cell(wp).map(|(t, r, c)| crate::math::cell_opt(&wp.ed_ref().doc.els, &t, r, c).valign).unwrap_or_default();
        n(match v {
            VAlign::Top => 0,
            VAlign::Bottom => 1,
            VAlign::Center => 2,
        })
    }),
    ("CellLocked", |wp| n(cell(wp).is_some_and(|(t, r, c)| crate::math::cell_opt(&wp.ed_ref().doc.els, &t, r, c).lock))),
    ("CellIgnoreWhenCalculating", |wp| n(cell(wp).is_some_and(|(t, r, c)| crate::math::cell_opt(&wp.ed_ref().doc.els, &t, r, c).ignore))),
    ("CellFormula", |wp| {
        n(cell(wp).is_some_and(|(t, r, c)| {
            let els = &wp.ed_ref().doc.els;
            let (a, b) = t.cell_range(els, r, c);
            els[a..b].iter().any(|x| matches!(x, El::Code(Code::Formula(_))))
        }))
    }),
    // the justification of the cell's text; "specific": the cell has a code of its own for it
    ("CellJustification", |wp| {
        let e = wp.ed_ref();
        let at = cell_text(wp).map_or(e.cursor, |x| x.0);
        n(just_number(e.format_state_at(at).just) as f64)
    }),
    ("CellSpecificJustification", |wp| {
        n(cell(wp).is_some_and(|(t, r, c)| {
            let els = &wp.ed_ref().doc.els;
            let (a, _) = t.cell_range(els, r, c);
            let b = cell_text(wp).map_or(a, |x| x.0);
            els[a..b].iter().any(|x| matches!(x, El::Code(Code::Just(_))))
        }))
    }),
    // (attributes of a cell are attribute codes around its text here:
    // there are no attributes of the column to take them from)
    ("CellSpecificAttribute", |wp| n(!cell_plain(wp))),
    ("CellNormal", |wp| n(cell_plain(wp))),
    ("CellBold", |wp| cell_attr(wp, Attr::Bold)),
    ("CellDoubleUnderline", |wp| cell_attr(wp, Attr::DblUnderline)),
    ("CellExtraLarge", |wp| cell_attr(wp, Attr::ExtraLarge)),
    ("CellFine", |wp| cell_attr(wp, Attr::Fine)),
    ("CellItalics", |wp| cell_attr(wp, Attr::Italic)),
    ("CellLarge", |wp| cell_attr(wp, Attr::Large)),
    ("CellOutline", |wp| cell_attr(wp, Attr::Outline)),
    ("CellRedline", |wp| cell_attr(wp, Attr::Redline)),
    ("CellShadow", |wp| cell_attr(wp, Attr::Shadow)),
    ("CellSmall", |wp| cell_attr(wp, Attr::Small)),
    ("CellSmallCaps", |wp| cell_attr(wp, Attr::SmallCaps)),
    ("CellStrikeout", |wp| cell_attr(wp, Attr::Strikeout)),
    ("CellSubscript", |wp| cell_attr(wp, Attr::Subscript)),
    ("CellSuperscript", |wp| cell_attr(wp, Attr::Superscript)),
    ("CellUnderline", |wp| cell_attr(wp, Attr::Underline)),
    ("CellVeryLarge", |wp| cell_attr(wp, Attr::VeryLarge)),
    // ---- columns, math
    ("InColumn", |wp| {
        wp.ed().ensure_layout();
        n(crate::columns::status_col(wp.ed_ref()).is_some())
    }),
    ("InMath", |wp| {
        let e = wp.ed_ref();
        n(crate::math::in_math_area(&e.doc.els, e.cursor))
    }),
    // ---- the document
    ("Name", |wp| s(&wp.ed_ref().path.as_ref().and_then(|p| p.file_name()).map(|x| x.to_string_lossy().into_owned()).unwrap_or_default())),
    ("Path", |wp| match wp.ed_ref().path.as_ref().and_then(|p| p.parent()) {
        Some(d) => dir(d),
        None => s(""),
    }),
    ("DocBlank", |wp| n(wp.ed_ref().doc.els.is_empty())),
    ("DocModified", |wp| n(wp.ed_ref().modified)),
    // (no document is opened for reading only here)
    ("ReadOnlyDoc", |_| n(0)),
    // the summary: the fields a document has here (its comments are the
    // abstract of a 6.x file)
    ("DocSummaryDescriptiveName", |wp| s(&wp.ed_ref().doc.summary.descriptive_name)),
    ("DocSummarySubject", |wp| s(&wp.ed_ref().doc.summary.subject)),
    ("DocSummaryAuthor", |wp| s(&wp.ed_ref().doc.summary.author)),
    ("DocSummaryTypist", |wp| s(&wp.ed_ref().doc.summary.typist)),
    ("DocSummaryAbstract", |wp| s(&wp.ed_ref().doc.summary.comments)),
    ("DocSummaryComments", |wp| s(&wp.ed_ref().doc.summary.comments)),
    ("DocSummaryDescriptiveType", |wp| s(&wp.ed_ref().doc.summary.doc_type)),
    ("DocSummaryAccount", |wp| s(&wp.ed_ref().doc.summary.account)),
    ("DocSummaryKeywords", |wp| s(&wp.ed_ref().doc.summary.keywords)),
    // (the ways this program works in one way only: the cursor moves as in
    // 5.1, Enter on a link follows it)
    ("WP51CursorMovement", |_| n(1)),
    ("HypertextActive", |_| n(1)),
    // ---- the program
    ("EditScreen", |wp| n(!crate::mac6c::in_dialog(wp))),
    ("Substructure", |wp| n(substructure(wp) as f64)),
    ("TypeoverActive", |wp| n(wp.ed_ref().typeover)),
    ("RevealCodesActive", |wp| n(wp.ed_ref().reveal)),
    // (a macro reads it: one is playing)
    ("MacroPlaying", |_| n(1)),
    ("MacroRecord", |wp| n(wp.recording.is_some() || crate::mac6_ui::recording(wp))),
    ("MacroEdit", |wp| n(substructure(wp) == 1024)),
    ("PullDownMenus", |wp| n(wp.settings.menu_bar_visible)),
    ("ButtonBar", |wp| n(wp.settings.button_bar)),
    ("Ribbon", |wp| n(wp.settings.ribbon)),
    ("OutlineBar", |wp| n(wp.settings.outline_bar)),
    ("Ruler", |wp| n(wp.settings.ruler)),
    ("VerticalScrollBar", |wp| n(wp.settings.scroll_bar)),
    // (lines are never wider than the window scrolls: no such bar; text
    // is entered from left to right; one document fills the window)
    ("HorizontalScrollBar", |_| n(0)),
    ("Direction", |_| n(0)),
    ("Framed", |wp| n(wp.tile_mode != 0)),
    ("QuickCorrect", |wp| n(wp.settings.ext.autocorrect)),
    ("DoubleSmartQuote", |wp| n(wp.settings.ext.smart_quotes)),
    ("SingleSmartQuote", |wp| n(wp.settings.ext.qc.single_on(wp.settings.ext.smart_quotes))),
    // ---- the environment
    ("Units", |wp| s(&wp.settings.unit_entry.to_string())),
    // (one less than the number of columns and lines: the count starts at 0)
    ("ScreenWide", |wp| n(wp.cols.saturating_sub(1) as f64)),
    ("ScreenHigh", |wp| n(wp.rows.saturating_sub(1) as f64)),
    // the version of the macro language this program plays
    ("MajorVersion", |_| n(6)),
    ("MinorVersion", |_| n(2)),
    ("InterimRelease", |_| n(0)),
    ("Network", |_| n(0)),
    // (measured in 6.2 without a network and without Shell: 0, and 4.0 for the
    // version of Shell; no merge runs a macro here, so none is active while one plays)
    ("NetworkType", |_| n(0)),
    ("ShellVersionMajor", |_| n(4)),
    ("ShellVersionMinor", |_| n(0)),
    ("MergeActive", |_| n(0)),
    ("PathBackup", |wp| dir(&wp.settings.backup_dir())),
    ("PathMacroPersonal", |wp| wp.macro_dirs.first().map_or(s(""), |p| dir(p))),
    ("PathSetfile", |_| dir(&crate::settings::config_dir())),
    // (not in the manual: the template folder of Setup; no shared one here)
    ("PathTemplatePersonal", |wp| dir(&crate::templates::dir(wp))),
    ("PathTemplateShared", |_| s("")),
    ("PathMacroShared", |wp| wp.macro_dirs.get(1).map_or(s(""), |p| dir(p))),
    ("PathShared", |_| std::env::current_exe().ok().and_then(|p| p.parent().map(dir)).unwrap_or(s(""))),
    ("PathUnshared", |_| dir(&std::env::temp_dir())),
    ("PathWritingToolsPersonal", |_| dir(&crate::settings::config_dir())),
    ("DateDay", |_| n(crate::sys::now_local().2)),
    ("DateMonth", |_| n(crate::sys::now_local().1)),
    ("DateYear", |_| n(crate::sys::now_local().0 as f64)),
    ("DateWeekday", |_| n(crate::sys::now_local().5)),
    ("TimeHour", |_| n((clock().0 / 3600) as f64)),
    ("TimeMinute", |_| n((clock().0 % 3600 / 60) as f64)),
    ("TimeSecond", |_| n((clock().0 % 60) as f64)),
    ("TimeHundredth", |_| n(clock().1 as f64)),
    ("Random", |_| {
        use std::hash::{BuildHasher, Hasher};
        let h = std::collections::hash_map::RandomState::new().build_hasher().finish();
        n((h >> 11) as f64 / (1u64 << 53) as f64)
    }),
];

#[cfg(test)]
mod tests {
    use crate::mac6_tests::{keys, press, run, start, text, wp};

    /// The cursor, the characters and the codes beside it, a table, a
    /// note, the margins, a column break (cases S1 … S18 of
    /// test-out/mac6/c_s.txt): as the real 6.2.
    #[test]
    fn mac6c_vars_cursor_and_codes() {
        let _ = (keys, press, start, text, wp);
        for (src, expected) in [
            ("Type(\"ab\") PosCharPrevious Type(\"<\"+?LeftChar+\"/\"+?RightChar+\"/\"+?Page+\"/\"+?Line+\"/\"+?Position+\"/\"+?DocNumber+\">\") HardReturn Type(\"<\"+?Line+\"/\"+?Position+\"/\"+?Column+\"/\"+?Row+\"/\"+?InTable+\">\") Tab Type(\"<\"+?Position+\">\") HardPageBreak Type(\"<\"+?Page+\"/\"+?Line+\"/\"+?LeftChar+\"/\"+?RightChar+\">\")", "a<a/b/1/1\"/1.1\"/1>\n<1.17\"/1\"/0/0/0>[Tab]<3\">[HPg]<2/1\"//b>b"),
            ("HardSpace Type(\"<\"+?LeftCode+\">\") SoftHyphen Type(\"<\"+?LeftCode+\">\") MinusSign Type(\"<\"+?LeftCode+\">\") Center Type(\"<\"+?LeftCode+\">\") FlushRight Type(\"<\"+?LeftCode+\">\") HardReturn IndentLeftRight Type(\"<\"+?LeftCode+\">\") HardReturn Tab BackTab Type(\"<\"+?LeftCode+\">\") HardPageBreak Type(\"<\"+?LeftCode+\">\") Type(\"x\") HardReturn PosCharPrevious Type(\"<\"+?RightCode+\"/\"+?LeftCode+\">\")", "[ ]<-32512>-<-32256>-<0>[Center]<-8128>[Flsh Rgt]<-8064>\n[→Indent←]<-8136>\n[Tab][←Mar Rel]<-8192>[HPg]<-12279>x<-12284/0>\n"),
            ("AttributeAppearanceOn(Bold!) Type(\"<\"+?LeftCode+\"/\"+?RightCode+\"/\"+?FontBold+?FontItalics+?FontNormal+\">\") AttributeAppearanceOn(Italics!) Type(\"<\"+?LeftCode+\"/\"+?RightCode+\">\") AttributeAppearanceOn(Underline!) Type(\"<\"+?LeftCode+\"/\"+?RightCode+\">\") AttributeRelativeSize(Large!) Type(\"<\"+?LeftCode+\"/\"+?RightCode+\">\") Type(\"<\"+?FontBold+?FontItalics+?FontUnderline+?FontLarge+?FontNormal+?FontDoubleUnderline+?FontExtraLarge+?FontFine+?FontOutline+?FontRedline+?FontShadow+?FontSmall+?FontSmallCaps+?FontStrikeout+?FontSubscript+?FontSuperscript+?FontVeryLarge+\">\") AttributeNormal Type(\"<\"+?FontBold+?FontNormal+\">\")", "[BOLD]<-3572/-3316/100>[ITALC]<-3576/-3320>[UND]<-3570/-3314>[LARGE]<-3582/-3326><11110000000000000>[large][und][italc][bold]<01>"),
            ("TableCreate(2;1) PosDocVeryTop Type(\"<\"+?RightCode+\"/\"+?LeftCode+\">\")", "<-11222/0>[Tbl Def:I;2,3.25\",3.25\"][Row][Cell][Cell][Tbl Off]"),
            ("Type(\"x\") FootnoteCreate Type(\"n\") SubstructureExit PosCharPrevious Type(\"<\"+?RightCode+\"/\"+?Footnote+\">\")", "x<-10496/0>[Footnote:#;[Note Num]n]"),
            ("MarginLeft(2\") MarginRight(1.5\") Type(\"<\"+?LeftCode+\">\") PosLineVeryBeg Type(\"<\"+?RightCode+\"/\"+?LeftCode+\">\")", "<-11776/0>[L/R Mar:2\",1.5\"]<-11775>"),
            ("ColumnsDefinitionSimple(2;Newspaper!;1.0;0.5\") Type(\"a\") HardColumnBreak Type(\"<\"+?Column+\"/\"+?LeftCode+\">\")", "[Col Def:Newspaper;2;1\",4\";4.5\",7.5\"][Col On]a[HPg]<2/-12281>"),
        ] {
            assert_eq!(run(src), expected, "{src}");
        }
    }

    /// As the real 6.2, but for the second of the ten digits of B2: the
    /// justification of the cell is 1 (Full) where a new document starts
    /// justified, as it does here (6.2: 0, Left).
    #[test]
    fn mac6c_vars_table() {
        assert_eq!(
            run("TableCreate(3;2) Type(\"<\"+?InTable+\"/\"+?Cell+\"/\"+?Row+\"/\"+?Column+\"/\"+?TableLastCell+\"/\"+?LeftCode+\"/\"+?RightCode+\">\") PosTableCellNext Type(\"<\"+?Cell+\"/\"+?Row+\"/\"+?Column+\"/\"+?LeftCode+\">\") PosTableCellDown Type(\"<\"+?Cell+\"/\"+?LeftCode+\"/\"+?CellAlignment+?CellJustification+?CellLocked+?CellFormula+?CellBold+?CellNormal+?CellSpecificAttribute+?CellSpecificJustification+?CellIgnoreWhenCalculating+?RowHeader+\">\") PosTableRowBeg Type(\"<\"+?Cell+\"/\"+?LeftCode+\">\") PosTableEnd Type(\"<\"+?Cell+\"/\"+?TableLastCell+\"/\"+?RightCode+\">\") PosDocBottom Type(\"<\"+?InTable+\"/\"+?LeftCode+\">\")"),
            "[Tbl Def:I;3,2.17\",2.17\",2.17\"][Row][Cell]<1/A1/1/1/0/-12277/-12278>[Cell]<B1/1/2/-12278>[Cell][Row][Cell]<A2/-12277>[Cell]<B2/-12278/0100010000>[Cell]<C2/1/-12271>[Tbl Off]<0/-12271>"
        );
        // outside a table
        assert_eq!(run("Type(\"<\"+?Cell+\"/\"+?Row+\"/\"+?Column+\"/\"+?InTable+\"/\"+?TableLastCell+\"/\"+?RowHeader+\">\")"), "</0/0/0/0/0>");
    }

    /// The numbers of ?Substructure and the codes of a header, a footer and
    /// a comment: as the real 6.2 (which moves the footer's code to the top
    /// of the page, so that no code stands left of the cursor there: 0).
    #[test]
    fn mac6c_vars_substructures() {
        assert_eq!(run("HeaderA(Create!;AllPages!) Type(\"<\"+?Substructure+\"/\"+?EditScreen+\">\") SubstructureExit Type(\"<\"+?LeftCode+\">\") FooterB(Create!;AllPages!) Type(\"<\"+?Substructure+\">\") SubstructureExit Type(\"<\"+?LeftCode+\">\") CommentCreate Type(\"<\"+?Substructure+\">\") SubstructureExit Type(\"<\"+?LeftCode+\">\")"), "[Header A:Every page;<3/1>]<-10752>[Footer B:Every page;<6>]<-10749>[Comment]<-11235>");
        // as the real 6.2: 1 in a footnote, 2 in an endnote, 13 in a comment; the number of the note left of the cursor
        // (a comment left empty is not kept in the 5.1 interface)
        assert_eq!(
            run("Type(\"<\"+?Footnote+\"/\"+?Endnote+\">\") FootnoteCreate x:=?Substructure SubstructureExit Type(\"<\"+x+\"/\"+?Footnote+\"/\"+?LeftCode+\"/\"+?Substructure+\">\") EndnoteCreate x:=?Substructure SubstructureExit Type(\"<\"+x+\"/\"+?Endnote+\"/\"+?LeftCode+\">\") CommentCreate x:=?Substructure SubstructureExit Type(x)"),
            "<0/0>[Footnote:#;[Note Num]]<1/1/-10495/0>[Endnote:#;[Note Num]]<2/1/-10493>13"
        );
    }

    #[test]
    fn mac6c_vars_format() {
        // as the real 6.2 (the margins, the page, the numbers of Justification)
        assert_eq!(
            run("Justification(Left!) Type(\"<\"+?MarginLeft+\"/\"+?MarginRight+\"/\"+?MarginTop+\"/\"+?MarginBottom+\"/\"+?Justification+\"/\"+?PageWidth+\"/\"+?PageHeight+\">\") HardReturn MarginLeft(2\") MarginRight(1.5\") MarginTop(0.5\") MarginBottom(2.25\") Justification(Full!) Type(\"<\"+?MarginLeft+\"/\"+?MarginRight+\"/\"+?MarginTop+\"/\"+?MarginBottom+\"/\"+?Justification+\"/\"+?Position+\">\") HardReturn Justification(Center!) Type(?Justification) Justification(Right!) Type(?Justification)"),
            "[Just:Left]<1\"/1\"/1\"/1\"/0/8.5\"/11\">\n[L/R Mar:2\",1.5\"][T/B Mar:0.5\",2.25\"][Just:Full]<2\"/1.5\"/0.5\"/2.25\"/1/2\">\n[Just:Center]2[Just:Right]3"
        );
        // as the real 6.2: the page number follows a new number; chapter, secondary page and volume start at 1; the next box is number 1
        assert_eq!(run("Type(\"<\"+?PageChapter+\"/\"+?PageSecondary+\"/\"+?PageVolume+\"/\"+?BoxNumber+\">\") PageNumber(5) Type(?Page) HardPageBreak Type(?Page)"), "<1/1/1/1>[Pg Num:5]5[HPg]6");
        // the block and its text (as the real 6.2)
        assert_eq!(run("Type(\"one two\") PosDocTop BlockOn(CharMode!) PosWordNext x:=\"<\"+?BlockActive+\"/\"+?BlockedText+\">\" BlockOff PosDocBottom Type(x+?BlockActive)"), "one two<1/one >0");
    }

    #[test]
    fn mac6c_vars_program_and_environment() {
        // as the real 6.2 (a new document; a macro is playing)
        assert_eq!(
            run("Type(\"<\"+?DocBlank+?DocModified+?ReadOnlyDoc+?EditScreen+?Substructure+?TypeoverActive+?RevealCodesActive+?MacroPlaying+?MacroRecord+?MacroEdit+?InColumn+?InMath+?InTable+?BlockActive+\"/\"+?Name+\"/\"+?Path+\">\") Typeover(On!) RevealCodes(On!) Type(\"<\"+?TypeoverActive+?RevealCodesActive+?DocBlank+?DocModified+\">\")"),
            "<10010001000000//><1101>"
        );
        // as the real 6.2 on its 80 x 25 screen (the inch mark typed as a smart quote, as there)
        assert_eq!(run("Type(\"<\"+?MajorVersion+\"/\"+?MinorVersion+\"/\"+?InterimRelease+\"/\"+?ScreenWide+\"/\"+?ScreenHigh+\"/\"+?Units+\"/\"+?Network+\"/\"+?Direction+\"/\"+?DocNumber+\">\")"), "<6/2/0/79/24/\u{201d}/0/0/1>");
        assert_eq!(run("IF(?DateMonth>=1 AND ?DateMonth<=12 AND ?DateDay>=1 AND ?DateDay<=31 AND ?DateYear>2024 AND ?DateWeekday<=6 AND ?TimeHour<24 AND ?TimeMinute<60 AND ?TimeSecond<60 AND ?TimeHundredth<100 AND ?Random<1) Type(\"ok\") ENDIF"), "ok");
        // directories end with the separator
        let t = run("Type(?PathBackup) HardReturn Type(?PathSetfile)");
        assert!(t.split('\n').all(|d| d.ends_with(['\\', '/'])), "{t}");
        // the summary of the document
        let mut w = wp();
        w.ed().doc.summary.author = "Ann".into();
        w.ed().doc.summary.comments = "About".into();
        start(&mut w, "Type(?DocSummaryAuthor+\"/\"+?DocSummaryAbstract+\"/\"+?DocSummarySubject+\".\")");
        assert_eq!(text(&w), "Ann/About/.");
    }
}
