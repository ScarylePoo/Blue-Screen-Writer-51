//! Product commands of the 6.x macro language (see `mac6c.rs`): graphics
//! lines and boxes, paragraph, page and column borders, the document's
//! line styles, drop caps, the colour of the text, overstrike, watermarks,
//! line draw.
//!
//! A line, a box, a border, a line style and a drop cap are made by a run
//! of commands (`BoxCreate` … settings … `BoxEnd(Save!)`): what is being
//! made waits in this module between the commands and goes into the
//! document at the `…End(Save!)`, the way the program's own screens put
//! it in on Exit.  `VARS` answers the system variables about it.
//!
//! What a box of 6.x keeps for itself and this program keeps for a kind
//! of box (border, shading, where the caption stands: `[Fig Opt]`) is
//! written as that options code in front of the box, and only when a
//! command of the macro changed it.

use crate::doc::{Code, El, Occurrence};
use crate::fmt::{Border, ColBorder, ColSides, Fmt};
use crate::gfx::{Anchor, BoxKind, BoxOpts, Contents, GBox, GLine, HPos, ImgEdit, VPos};
use crate::keys::{Func, Input};
use crate::linefill::{Deco, Fill, FillKind, LineDef, Pen, Rgb3};
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, SV, Stop, err, ok};
use crate::mac6c::ed;
use crate::ui::{Screen, Wp};
use std::cell::{Cell, RefCell};

/// The box between `BoxCreate` / `BoxEdit` and `BoxEnd`, or the options
/// of a kind of box between `BoxStyleEdit` and `BoxStyleEnd` (`style`).
struct BoxSt {
    b: GBox,
    /// the box of the document that is edited
    target: Option<usize>,
    opts: BoxOpts,
    /// a command changed the options
    opts_set: bool,
    style: bool,
}

/// The border between `TextBorderCreate` / `TextBorderEdit` and `TextBorderEnd`.
pub(crate) struct BorderSt {
    /// 0 page, 1 paragraph, 2 columns
    kind: u8,
    pub(crate) d: Deco,
    sides: ColSides,
}

/// The line style between `LineStyleCreate` / `LineStyleEdit` and `LineStyleEnd`.
struct StyleSt {
    target: Option<usize>,
    def: LineDef,
    /// the line (segment) open since `LineSegmentCreate/Edit`: what it was
    seg: Option<(i32, Vec<i32>)>,
    /// the lengths of dash and space given since `LineSegmentSetUser`
    user: Option<Vec<i32>>,
}

thread_local! {
    static BOX: RefCell<Option<BoxSt>> = const { RefCell::new(None) };
    static LINE: RefCell<Option<(GLine, Option<usize>)>> = const { RefCell::new(None) };
    static BORDER: RefCell<Option<BorderSt>> = const { RefCell::new(None) };
    static STYLE: RefCell<Option<StyleSt>> = const { RefCell::new(None) };
    /// The drop cap being set: height in lines, in the margin.
    static DROP: Cell<Option<(u8, bool)>> = const { Cell::new(None) };
    /// … and its options (characters, part in the margin, text beside it).
    static DROPOPT: RefCell<Option<crate::fmt::DropOpt>> = const { RefCell::new(None) };
    /// The colour TextColor chose last and what TextShade made of it.
    static COLOR: Cell<Option<((u8, u8, u8), (u8, u8, u8))>> = const { Cell::new(None) };
    static DRAW: RefCell<Option<crate::linedraw::LineDraw>> = const { RefCell::new(None) };
    /// BoxImageFlipY is on for the box being made.
    static FLIPY: Cell<bool> = const { Cell::new(false) };
    /// The character of LineDrawSolidCharacter.
    static SOLID: Cell<Option<char>> = const { Cell::new(None) };
}

/// A macro starts: no Create/Edit session of an earlier macro is left open.
pub fn reset() {
    BOX.with(|x| *x.borrow_mut() = None);
    LINE.with(|x| *x.borrow_mut() = None);
    BORDER.with(|x| *x.borrow_mut() = None);
    STYLE.with(|x| *x.borrow_mut() = None);
    DROP.with(|x| x.set(None));
    DROPOPT.with(|x| *x.borrow_mut() = None);
    FLIPY.with(|x| x.set(false));
}

const NO_BOX: &str = "No graphics box is being created or edited";
const NO_LINE: &str = "No graphics line is being created or edited";
const NO_BORDER: &str = "No border is being created or edited";
const NO_STYLE: &str = "No line style is being created or edited";
const BAD: &str = "Invalid parameter";

// ---------------------------------------------------------------- colours

/// A colour of the parameters `first` (name), `first+1..=first+3` (red,
/// green, blue 0-255); `None` when none is given.
pub(crate) fn rgb_arg(a: &Args, first: usize) -> Result<Option<Rgb3>, Stop> {
    if (1..=3).any(|i| a.has(first + i)) {
        let c = |i: usize| a.n(first + i).clamp(0.0, 255.0).round() as u8;
        return Ok(Some((c(1), c(2), c(3))));
    }
    let name = a.s(first);
    if name.trim().is_empty() {
        return Ok(None);
    }
    match crate::pcolor::COLORS.iter().find(|c| c.0.eq_ignore_ascii_case(name.trim())) {
        Some(c) => {
            let v = |p: u8| ((p as u32 * 255 + 50) / 100) as u8;
            Ok(Some((v(c.1), v(c.2), v(c.3))))
        }
        None => err("Unknown color"),
    }
}

/// The shading parameter (percent of the colour, 100 when not given).
pub(crate) fn shade_arg(a: &Args, i: usize) -> u8 {
    if a.has(i) { a.n(i).clamp(0.0, 100.0).round() as u8 } else { 100 }
}

/// `pct` % of the colour on white.
pub(crate) fn shaded(c: Rgb3, pct: u8) -> Rgb3 {
    let m = |v: u8| (255.0 - (255.0 - v as f64) * pct as f64 / 100.0).round() as u8;
    (m(c.0), m(c.1), m(c.2))
}

/// A pen colour: black is the pen's own (none).
pub(crate) fn pen_color(c: Rgb3) -> Option<Rgb3> {
    (c != (0, 0, 0)).then_some(c)
}

// ----------------------------------------------------------- line styles

/// A line style parameter as a pen style: the enumeration of the border
/// sides (`gline`: the one of GraphicsLineStyle, where thick-thin and
/// thin-thick change places), or the name of a line style of the document.
fn pen_style(wp: &Wp, a: &Args, i: usize, gline: bool) -> Result<u8, Stop> {
    use crate::linefill::*;
    if let Val::Str(name) = a.val(i) {
        let defs = &wp.ed_ref().doc.line_defs;
        return match defs.iter().position(|d| d.name.eq_ignore_ascii_case(name.trim())) {
            Some(k) => Ok(USER + k as u8),
            None => match PEN_NAMES.iter().position(|n| n.eq_ignore_ascii_case(name.trim())) {
                Some(k) => Ok(k as u8),
                None => err("Line style not found"),
            },
        };
    }
    Ok(match a.int(i) {
        0 | 126 => SINGLE,
        1 => DOUBLE,
        2 => DASHED,
        3 => DOTTED,
        4 => THICK,
        5 => EXTRA_THICK,
        6 if gline => THICK_THIN,
        7 if gline => THIN_THICK,
        6 => THIN_THICK,
        7 => THICK_THIN,
        // (the two sides of a button: the light one single, the dark one thick)
        8 => SINGLE,
        9 => THICK,
        127 => NONE,
        _ => return err(BAD),
    })
}

/// The enumeration number of a pen style (the side lines of a border).
fn style_number(style: u8) -> f64 {
    use crate::linefill::*;
    match style {
        NONE => 127.0,
        SINGLE => 0.0,
        DOUBLE => 1.0,
        DASHED => 2.0,
        DOTTED => 3.0,
        THICK => 4.0,
        EXTRA_THICK => 5.0,
        THIN_THICK => 6.0,
        THICK_THIN => 7.0,
        _ => 0.0,
    }
}

fn with_style(f: impl FnOnce(&mut StyleSt) -> R) -> R {
    STYLE.with(|s| match s.borrow_mut().as_mut() {
        Some(st) => f(st),
        None => err(NO_STYLE),
    })
}

/// The line style of the document named by the parameter.
fn line_def_index(wp: &Wp, a: &Args, i: usize) -> Result<usize, Stop> {
    let Val::Str(name) = a.val(i) else { return err("The line styles built in cannot be changed") };
    wp.ed_ref().doc.line_defs.iter().position(|d| d.name.eq_ignore_ascii_case(name.trim())).ok_or(Stop::Error("Line style not found".into()))
}

/// Only the current document holds line styles here.
fn doc_only(a: &Args, i: usize) -> R {
    if a.int_or(i, 0) == 0 { ok() } else { err("Style libraries are not available") }
}

/// A line style has one line here: position 0.
fn segment(a: &Args) -> R {
    if a.int_or(0, 0) == 0 { ok() } else { err("A line style has one line") }
}

// ------------------------------------------------------------------ lines

/// The nth graphics line of the document (from 1).
fn line_index(wp: &Wp, n: i64) -> Option<usize> {
    let els = &wp.ed_ref().doc.els;
    (0..els.len()).filter(|&i| matches!(els[i], El::Code(Code::GLine(_)))).nth((n.max(1) - 1) as usize)
}

/// The length a line gets when it is not automatic: between the margins /
/// the height of the text area.
fn line_length(wp: &Wp, vertical: bool) -> i32 {
    let e = wp.ed_ref();
    let d = &e.doc;
    let fs = e.format_state_at(e.cursor);
    if vertical { d.init.page_height - d.init.top - d.init.bottom } else { d.init.page_width - fs.left - fs.right }
}

fn line_edit(wp: &mut Wp, idx: Option<usize>) -> R {
    let Some(idx) = idx else { return err("Graphics line not found") };
    let El::Code(Code::GLine(l)) = &wp.ed_ref().doc.els[idx] else { return err("Graphics line not found") };
    let l = l.clone();
    LINE.with(|s| *s.borrow_mut() = Some((l, Some(idx))));
    ok()
}

fn with_line(f: impl FnOnce(&mut GLine) -> R) -> R {
    LINE.with(|s| match s.borrow_mut().as_mut() {
        Some((l, _)) => f(l),
        None => err(NO_LINE),
    })
}

/// Is the parameter the enumeration `Auto…!` (the number 2 without a unit)?
fn is_auto(a: &Args, i: usize) -> bool {
    matches!(a.val(i), Val::Num(n) if n == 2.0)
}

fn line_end(wp: &mut Wp, a: &Args) -> R {
    let Some((mut l, target)) = LINE.with(|s| s.borrow_mut().take()) else { return err(NO_LINE) };
    if a.int_or(0, 1) == 0 {
        return ok();
    }
    // a full line is as long as the room it fills; any other needs a length
    let full = if l.vertical { l.valign == 0 } else { l.halign == 3 };
    if full {
        l.length = 0;
    } else if l.length == 0 {
        l.length = line_length(wp, l.vertical);
    }
    ed(wp, |e| {
        let code = Code::GLine(l);
        match target {
            Some(idx) if matches!(e.doc.els.get(idx), Some(El::Code(Code::GLine(_)))) => {
                e.delete_range(idx, idx + 1, false);
                e.cursor = idx;
                e.insert_code(code);
            }
            _ => e.insert_code(code),
        }
    })
}

// ------------------------------------------------------------------ boxes

fn kind_of(n: i64) -> Option<BoxKind> {
    Some(match n {
        0 | 6 => BoxKind::Figure,
        1 => BoxKind::Table,
        2 => BoxKind::Text,
        3 => BoxKind::User,
        4 | 7 => BoxKind::Equation,
        _ => return None,
    })
}

/// Every box of the document, in order.
fn all_boxes(wp: &Wp) -> Vec<usize> {
    let els = &wp.ed_ref().doc.els;
    (0..els.len()).filter(|&i| matches!(els[i], El::Code(Code::GBox(_)))).collect()
}

fn box_edit(wp: &mut Wp, idx: Option<usize>) -> R {
    let Some(idx) = idx else { return err("Graphics box not found") };
    let El::Code(Code::GBox(b)) = &wp.ed_ref().doc.els[idx] else { return err("Graphics box not found") };
    let b = (**b).clone();
    let opts = crate::gfx::opts_before(&wp.ed_ref().doc.els, idx, b.kind);
    wp.ed().cursor = idx + 1;
    FLIPY.set(false);
    BOX.with(|s| *s.borrow_mut() = Some(BoxSt { b, target: Some(idx), opts, opts_set: false, style: false }));
    ok()
}

fn with_box(f: impl FnOnce(&mut BoxSt) -> R) -> R {
    BOX.with(|s| match s.borrow_mut().as_mut() {
        Some(st) => f(st),
        None => err(NO_BOX),
    })
}

/// A setting of the box itself (not of a kind's options).
pub(crate) fn with_gbox(f: impl FnOnce(&mut GBox) -> R) -> R {
    with_box(|st| if st.style { err(NO_BOX) } else { f(&mut st.b) })
}

fn with_opts(f: impl FnOnce(&mut BoxOpts) -> R) -> R {
    with_box(|st| {
        st.opts_set = true;
        f(&mut st.opts)
    })
}

/// Border styles of the language as the sides of a box (left, right,
/// top, bottom; the line styles of a box are the seven of 5.1).
fn border_sides(n: i64) -> Option<[u8; 4]> {
    Some(match n {
        0 | 127 => [0; 4],
        1..=6 => [n as u8; 4],
        7 | 8 => [2; 4],
        9 => [0, 0, 5, 5],
        10 => [1, 5, 1, 5],
        _ => return None,
    })
}

pub(crate) fn fill_of(n: i64) -> Option<u8> {
    match n {
        0..=9 => Some((n as u8 + 1) * 10),
        // (the button's fill: a light gray)
        10 => Some(10),
        127 => Some(0),
        _ => None,
    }
}

fn box_create(wp: &mut Wp, a: &Args) -> R {
    let n = a.int_or(0, 0);
    let Some(kind) = kind_of(n) else { return err(BAD) };
    let mut b = GBox::new(kind);
    if kind == BoxKind::Equation {
        let d = &wp.ed_ref().doc;
        b.width = d.init.page_width - d.init.left - d.init.right;
    }
    match n {
        // an image behind the text of the whole page
        6 => (b.anchor, b.vpos, b.hpos, b.wrap) = (Anchor::Page, VPos::Full, HPos::Full, false),
        // an equation in the line
        7 => (b.anchor, b.vpos, b.hpos) = (Anchor::Char, VPos::Baseline, HPos::Right),
        _ => {}
    }
    let e = wp.ed_ref();
    let opts = crate::gfx::opts_before(&e.doc.els, e.cursor, kind);
    FLIPY.set(false);
    BOX.with(|s| *s.borrow_mut() = Some(BoxSt { b, target: None, opts, opts_set: false, style: false }));
    ok()
}

fn box_end(wp: &mut Wp, a: &Args) -> R {
    // (still inside the contents or the caption: that text is taken first)
    if wp.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::SubEdit) {
        wp.input(Input::Func(Func::Exit));
    }
    let Some(st) = BOX.with(|s| s.borrow_mut().take()) else { return err(NO_BOX) };
    if a.int_or(0, 1) == 0 {
        return ok();
    }
    let mut back = None;
    ed(wp, |e| {
        let at = match st.target {
            Some(idx) if matches!(e.doc.els.get(idx), Some(El::Code(Code::GBox(_)))) => {
                e.delete_range(idx, idx + 1, false);
                e.cursor = idx;
                idx
            }
            // a new box of a paragraph goes to the paragraph's start, as 6.2 places it
            _ if st.b.anchor == Anchor::Para && !st.style => {
                let c = e.cursor.min(e.doc.els.len());
                let at = e.doc.els[..c].iter().rposition(|x| matches!(x, El::Code(Code::HRt | Code::HPg))).map_or(0, |k| k + 1);
                back = Some(c);
                e.cursor = at;
                at
            }
            _ => e.cursor,
        };
        let n = e.doc.els.len();
        if st.opts_set && st.opts != crate::gfx::opts_before(&e.doc.els, at, st.opts.kind) {
            e.insert_code(Code::BoxOpt(Box::new(st.opts)));
        }
        if !st.style {
            e.insert_code(Code::GBox(Box::new(st.b)));
        }
        if let Some(c) = back {
            e.cursor = c + e.doc.els.len() - n;
        }
    })
}

/// The file of a box, as the box screen's Filename takes it: a picture,
/// for an equation box its text, else a document.
fn box_file(wp: &mut Wp, name: &str) -> R {
    let p = crate::mac6c::file_path(wp, name)?;
    let Ok(bytes) = std::fs::read(&p) else { return err(&format!("File not found -- {name}")) };
    let fname = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| name.to_string());
    with_gbox(|b| {
        if let Some(img) = crate::pict::import(&fname, &bytes) {
            b.set_image(&fname, img);
        } else if b.kind == BoxKind::Equation || b.contents == Contents::Equation {
            b.equation = String::from_utf8_lossy(&bytes).replace(['\r', '\n'], " ");
            b.contents = Contents::Equation;
            b.file = fname.to_uppercase();
        } else if let Ok(d) = crate::fileio::load(&p) {
            b.text = d.els;
            b.contents = Contents::Text;
            b.file = fname.to_uppercase();
            b.auto |= 1;
        } else {
            return err("Incorrect format");
        }
        ok()
    })
}

/// FileRetrieve while a box is being made (and its contents are not open
/// in the sub-editor) brings the file into the box, as in 6.2: `None`
/// when no box is being made.  (For FileRetrieve of `mac6c_files.rs`.)
#[allow(dead_code)]
pub fn retrieve_into_box(wp: &mut Wp, name: &str) -> Option<R> {
    let open = BOX.with(|s| s.borrow().as_ref().is_some_and(|st| !st.style));
    let sub = wp.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::SubEdit);
    (open && !sub).then(|| box_file(wp, name))
}

/// BoxContentEdit: the text (or the equation) of the box in the sub-editor.
fn box_content_edit(wp: &mut Wp) -> R {
    let (contents, els) = with_box_val(|b| match b.contents {
        Contents::Image => None,
        Contents::Equation => Some((Contents::Equation, b.equation.chars().map(El::Ch).collect::<Vec<El>>())),
        _ => Some((Contents::Text, b.text.clone())),
    })?
    .ok_or(Stop::Error("The box holds a picture".into()))?;
    let title = if contents == Contents::Equation { "Box Equation" } else { "Box" };
    crate::subedit::open(wp, title, els, false, move |_wp, els| {
        BOX.with(|s| {
            if let Some(st) = s.borrow_mut().as_mut() {
                if contents == Contents::Equation {
                    st.b.equation = crate::mac6c::plain(&els).replace(['\n', '\t'], " ");
                } else {
                    st.b.text = els;
                    st.b.contents = Contents::Text;
                }
            }
        });
    });
    // (the cursor at the start of the box's text, where 6.2 puts it)
    ed(wp, |e| e.cursor = 0)
}

fn with_box_val<T>(f: impl FnOnce(&mut GBox) -> T) -> Result<T, Stop> {
    BOX.with(|s| match s.borrow_mut().as_mut() {
        Some(st) if !st.style => Ok(f(&mut st.b)),
        _ => err(NO_BOX),
    })
}

fn box_caption_edit(wp: &mut Wp) -> R {
    let els = with_box_val(|b| if b.caption.is_empty() { vec![El::Code(Code::BoxNum)] } else { b.caption.clone() })?;
    crate::subedit::open(wp, "Box Caption", els, false, |_wp, els| {
        BOX.with(|s| {
            if let Some(st) = s.borrow_mut().as_mut() {
                st.b.caption = els;
            }
        });
    });
    ok()
}

/// The left margin where the cursor is.
fn left_margin(wp: &Wp) -> i32 {
    let e = wp.ed_ref();
    e.format_state_at(e.cursor).left
}

/// Save what a box holds to a file (no conversion: the form it has).
fn box_save(wp: &mut Wp, a: &Args, equation: bool) -> R {
    let name = a.s(0);
    if name.trim().is_empty() {
        return err(BAD);
    }
    let bytes = with_box_val(|b| if equation { (b.contents == Contents::Equation).then(|| b.equation.clone().into_bytes()) } else { b.data.as_ref().map(|d| d.to_vec()) })?;
    let Some(bytes) = bytes else { return err(if equation { "The box holds no equation" } else { "The box holds no picture" }) };
    let p = crate::mac6c::file_path(wp, &name)?;
    std::fs::write(&p, bytes).map_err(|e| Stop::Error(format!("File not saved -- {e}")))?;
    ok()
}

// ---------------------------------------------------------------- borders

/// A border style of the language as a border here; for column borders
/// also where the lines go.
pub(crate) fn border_deco(n: i64) -> Option<(Deco, Option<ColSides>)> {
    use crate::linefill::*;
    let preset = |name: &str| deco_presets().into_iter().find(|p| p.0 == name).map(|p| p.1);
    Some(match n {
        0 | 127 => (Deco::plain(NONE, 0), None),
        1..=6 => (Deco::plain(n as u8, 0), None),
        7 => (Deco::plain(THIN_THICK, 0), None),
        8 => (Deco::plain(THICK_THIN, 0), None),
        9 => (preset("Thick Top and Bottom")?, None),
        10 => (preset("Button")?, None),
        11 => (Deco::plain(SINGLE, 0), Some(ColSides::Between)),
        12 => (Deco::plain(SINGLE, 0), Some(ColSides::All)),
        _ => return None,
    })
}

/// The border in effect where the cursor is.
fn border_here(wp: &mut Wp, kind: u8) -> Option<(Border, ColSides)> {
    let e = wp.ed();
    match kind {
        0 => {
            e.ensure_layout();
            let pg = e.layout.lines.get(e.layout.line_of(e.cursor)).map_or(1, |l| l.page);
            crate::borders::page_borders(&e.doc, &e.layout).get(pg as usize - 1).copied().flatten().map(|b| (b, ColSides::Outside))
        }
        2 => crate::borders::col_border_at(&e.doc, &e.doc.els, e.cursor).map(|c| (c.b, c.sides)),
        _ => {
            let els = &e.doc.els;
            let brk = |x: &El| matches!(x, El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblDef { .. } | Code::TblOff));
            let end = (e.cursor.min(els.len())..els.len()).find(|&k| brk(&els[k])).unwrap_or(els.len());
            let mut cur = None;
            crate::borders::scan_para(&mut cur, &e.doc.initial_codes);
            crate::borders::scan_para(&mut cur, &els[..end]);
            cur.map(|b| (b, ColSides::Outside))
        }
    }
}

pub(crate) fn with_border(f: impl FnOnce(&mut BorderSt) -> R) -> R {
    BORDER.with(|s| match s.borrow_mut().as_mut() {
        Some(st) => f(st),
        None => err(NO_BORDER),
    })
}

/// A page border goes to the top of the page the cursor is on, as 6.2
/// places it (with a block: the program's own way, over the block's pages).
fn page_border(e: &mut crate::editor::Editor, b: Option<Border>) {
    if e.block_range().is_some_and(|(s, t)| t > s) {
        return crate::borders::set_page(e, b);
    }
    e.ensure_layout();
    let page = e.layout.lines.get(e.layout.line_of(e.cursor)).map_or(1, |l| l.page);
    let top = e.layout.lines.iter().find(|l| l.page == page).map_or(e.cursor, |l| l.start.min(e.cursor));
    let (c, n) = (e.cursor, e.doc.els.len());
    e.cursor = top;
    crate::borders::set_page(e, b);
    e.cursor = (c + e.doc.els.len()).saturating_sub(n).min(e.doc.els.len());
}

fn border_type(n: i64) -> Result<u8, Stop> {
    match n {
        0..=2 => Ok(n as u8),
        _ => err(BAD),
    }
}

/// BorderLeftLine …: one side of the border being made (in a box: the
/// line of that side of its kind's border).
fn border_side(wp: &mut Wp, a: &Args, side: usize) -> R {
    let style = pen_style(wp, a, 0, false)?;
    if BORDER.with(|s| s.borrow().is_some()) {
        return with_border(|st| {
            st.d.sides[side] = Pen { style, ..st.d.sides[side] };
            ok()
        });
    }
    let line = match style {
        0..=6 => style,
        7 | 8 => 2,
        _ => 1,
    };
    with_opts(|o| {
        o.border[side] = line;
        ok()
    })
}

/// The four spacings given (left, right, top, bottom); the others stay.
fn spacing(a: &Args, v: &mut [i32; 4]) {
    for (i, x) in v.iter_mut().enumerate() {
        if a.has(i) {
            *x = a.wpu(i).clamp(0, 12000);
        }
    }
}

fn fill_colors(a: &Args, f: &mut Fill) -> R {
    if let Some(c) = rgb_arg(a, 0)? {
        f.fg = pen_color(shaded(c, shade_arg(a, 4)));
    }
    if let Some(c) = rgb_arg(a, 5)? {
        let c = shaded(c, shade_arg(a, 9));
        f.bg = (c != (255, 255, 255)).then_some(c);
    }
    ok()
}

// ------------------------------------------------------- colour, drop cap

/// The colour of the text where the cursor is (percent).
fn color_here(wp: &Wp) -> (u8, u8, u8) {
    let e = wp.ed_ref();
    let mut cur = (0, 0, 0);
    for el in e.doc.initial_codes.iter().chain(e.doc.els[..e.cursor.min(e.doc.els.len())].iter()) {
        if let El::Code(Code::Fmt(Fmt::Color(r, g, b))) = el {
            cur = (*r, *g, *b);
        }
    }
    cur
}

fn set_color(wp: &mut Wp, c: (u8, u8, u8)) -> R {
    ed(wp, |e| e.insert_format(Code::Fmt(Fmt::Color(c.0, c.1, c.2))))
}

fn drop_now(wp: &Wp) -> (u8, bool) {
    DROP.get().unwrap_or_else(|| {
        let e = wp.ed_ref();
        crate::extras::drop_cap_of(&e.doc.els, e.cursor).map_or((3, false), |c| (c.1, c.2))
    })
}

fn drop_set(wp: &mut Wp, cap: Option<(u8, bool)>) -> R {
    match (cap, DROPOPT.with(|o| o.borrow_mut().take())) {
        (Some((lines, margin)), Some(opt)) => crate::extras::set_drop_opt(wp.ed(), lines, margin, opt),
        (cap, _) => crate::extras::set_drop_cap(wp.ed(), cap),
    }
    wp.after_edit();
    ok()
}

/// The options of the drop cap being set, else of the one at the cursor.
fn drop_opt_now(wp: &Wp) -> crate::fmt::DropOpt {
    DROPOPT.with(|o| o.borrow().clone()).unwrap_or_else(|| {
        let e = wp.ed_ref();
        crate::extras::drop_cap_of(&e.doc.els, e.cursor).map_or_else(Default::default, |c| crate::extras::drop_opt_at(&e.doc, c.0))
    })
}

fn drop_opt(wp: &Wp, f: impl FnOnce(&mut crate::fmt::DropOpt)) {
    let mut o = drop_opt_now(wp);
    f(&mut o);
    DROPOPT.with(|x| *x.borrow_mut() = Some(o));
}

// -------------------------------------------------------------- watermark

fn watermark(wp: &mut Wp, a: &Args, which: u8) -> R {
    let occ = match a.int_or(1, 3) {
        1 => Occurrence::Odd,
        2 => Occurrence::Even,
        3 => Occurrence::Every,
        _ => return err(BAD),
    };
    let name = crate::doc::hf_name(which);
    match a.int(0) {
        0 => ed(wp, |e| e.insert_code(Code::HeadFoot { which, occ: Occurrence::Discontinue, els: vec![] })),
        1 => {
            // (at the top of the page, as 6.2 places it)
            crate::subedit::open(wp, name, vec![], false, move |wp, els| {
                let e = wp.ed();
                e.ensure_layout();
                let page = e.layout.lines.get(e.layout.line_of(e.cursor)).map_or(1, |l| l.page);
                let c = e.cursor;
                let top = e.layout.lines.iter().find(|l| l.page == page).map_or(c, |l| l.start.min(c));
                // (behind the codes of this kind already there)
                let top = (top..c).find(|&k| !matches!(e.doc.els[k], El::Code(Code::HeadFoot { .. }))).unwrap_or(c);
                e.cursor = top;
                e.insert_code(Code::HeadFoot { which, occ, els });
                e.cursor = c + 1;
            });
            ok()
        }
        2 => {
            // the last one before the cursor (the pages change only when they are named)
            let pages = a.has(1);
            let cur = wp.ed_ref().cursor;
            let found = wp.ed_ref().doc.els[..cur].iter().rposition(|e| matches!(e, El::Code(Code::HeadFoot { which: w, occ, .. }) if *w == which && *occ != Occurrence::Discontinue));
            let Some(idx) = found else { return err(&format!("{name} not found")) };
            let els = match &wp.ed_ref().doc.els[idx] {
                El::Code(Code::HeadFoot { els, .. }) => els.clone(),
                _ => vec![],
            };
            crate::subedit::open(wp, name, els, false, move |wp, els| {
                let e = wp.ed();
                if let Some(El::Code(Code::HeadFoot { els: old, occ: o, .. })) = e.doc.els.get_mut(idx) {
                    *old = els;
                    if pages {
                        *o = occ;
                    }
                    e.modified = true;
                    e.relayout();
                }
            });
            ok()
        }
        _ => err(BAD),
    }
}

// -------------------------------------------------------------- line draw

/// A key for Line Draw (the program's own, kept between the commands).
fn draw_key(wp: &mut Wp, keys: &[Input]) -> R {
    if crate::mac6c::in_dialog(wp) {
        return err("Line Draw works in the document");
    }
    let mut d = DRAW.with(|s| s.borrow_mut().take()).unwrap_or_else(crate::linedraw::LineDraw::new);
    for k in keys {
        d.input(wp, k);
    }
    DRAW.with(|s| *s.borrow_mut() = Some(d));
    ok()
}

pub const CMDS: &[(&str, H)] = &[
    // ---- graphics lines
    ("GraphicsLineCreate", |_, _| {
        // (length 0: as long as the room it fills)
        LINE.with(|s| *s.borrow_mut() = Some((GLine::new(false, 0), None)));
        ok()
    }),
    ("GraphicsLineEdit", |wp, a| {
        let idx = line_index(wp, a.int_or(0, 1));
        line_edit(wp, idx)
    }),
    ("GraphicsLineEditNext", |wp, _| {
        let e = wp.ed_ref();
        let idx = (e.cursor..e.doc.els.len()).find(|&i| matches!(e.doc.els[i], El::Code(Code::GLine(_))));
        line_edit(wp, idx)
    }),
    ("GraphicsLineEditPrevious", |wp, _| {
        let e = wp.ed_ref();
        let idx = (0..e.cursor.min(e.doc.els.len())).rev().find(|&i| matches!(e.doc.els[i], El::Code(Code::GLine(_))));
        line_edit(wp, idx)
    }),
    ("GraphicsLineDelete", |wp, a| {
        let Some(idx) = line_index(wp, a.int_or(0, 1)) else { return err("Graphics line not found") };
        ed(wp, |e| {
            e.delete_range(idx, idx + 1, false);
        })
    }),
    ("GraphicsLineEnd", line_end),
    ("GraphicsLineType", |_, a| {
        let vertical = match a.int(0) {
            0 => false,
            1 => true,
            _ => return err(BAD),
        };
        with_line(|l| {
            if l.vertical != vertical {
                // the other kind of line starts with its own places and length
                // (`space2` means another thing in the other kind)
                let new = GLine::new(vertical, 0);
                (l.vertical, l.halign, l.valign, l.x, l.y, l.length, l.space2) = (vertical, new.halign, new.valign, 0, 0, 0, None);
            }
            ok()
        })
    }),
    ("GraphicsLineHorizontalPosition", |wp, a| {
        let (how, x) = (a.int(0), a.wpu_or(1, 0));
        let (lm, width) = (left_margin(wp), line_length(wp, false));
        with_line(|l| {
            (l.halign, l.x) = match (l.vertical, how) {
                (_, 0) => (0, 0),
                (_, 3) => (1, 0),
                (false, 2) => (2, 0),
                (false, 7) => (3, 0),
                (false, 8) => (4, x),
                // (a vertical line in the middle: at that place of the page)
                (true, 2) => (3, lm + width / 2),
                (true, 9) => (2, 0),
                (true, 8) => (3, x),
                _ => return err(BAD),
            };
            ok()
        })
    }),
    ("GraphicsLineVerticalPosition", |_, a| {
        let (how, y) = (a.int(0), a.wpu_or(1, 0));
        with_line(|l| {
            (l.valign, l.y) = match (l.vertical, how) {
                (false, 6) => (0, 0),
                (true, 7) => (0, 0),
                (true, 1) => (1, 0),
                (true, 2) => (2, 0),
                (true, 4) => (3, 0),
                (_, 8) => (4, y),
                _ => return err(BAD),
            };
            ok()
        })
    }),
    ("GraphicsLineLength", |_, a| {
        let len = a.wpu(0);
        with_line(|l| {
            l.length = len.max(0);
            ok()
        })
    }),
    ("GraphicsLineThickness", |wp, a| {
        let auto = is_auto(a, 0);
        let w = a.wpu(0);
        let defs = wp.ed_ref().doc.line_defs.clone();
        with_line(|l| {
            l.width = if auto { crate::linefill::pen_natural_width(&defs, l.pen) } else { w.clamp(1, 2400) };
            ok()
        })
    }),
    // (the colour goes to the line's pen, the shading to its gray)
    ("GraphicsLineColor", |_, a| {
        let c = rgb_arg(a, 0)?;
        let gray = shade_arg(a, 4);
        with_line(|l| {
            if let Some(c) = c {
                l.pen.color = pen_color(c);
            }
            l.gray = gray;
            ok()
        })
    }),
    // (No!: the colour of the line's style)
    ("GraphicsLineUseColor", |_, a| {
        let own = a.on(0, true);
        with_line(|l| {
            if !own {
                l.pen.color = None;
                l.gray = 100;
            }
            ok()
        })
    }),
    // (a new style brings its own thickness, as on the line screen)
    ("GraphicsLineStyle", |wp, a| {
        let style = pen_style(wp, a, 0, true)?;
        if style == crate::linefill::NONE {
            return err("A graphics line needs a line style");
        }
        let defs = wp.ed_ref().doc.line_defs.clone();
        with_line(|l| {
            if style != l.pen.style {
                l.pen.style = style;
                l.width = crate::linefill::pen_natural_width(&defs, l.pen);
            }
            ok()
        })
    }),
    // (a horizontal line: the room above it and below it, `space2`, the
    // second as the first when it is not given; a vertical line has one
    // room for both sides here: the larger of the two)
    ("GraphicsLineSpacing", |_, a| {
        let above = a.wpu(0).clamp(0, 6000);
        let below = a.wpu_or(1, above).clamp(0, 6000);
        with_line(|l| {
            if l.vertical {
                l.space = above.max(below);
            } else {
                l.space = above;
                l.space2 = (below != above).then_some(below);
            }
            ok()
        })
    }),
    // ---- graphics boxes
    ("BoxCreate", box_create),
    ("BoxEdit", |wp, a| {
        let idx = all_boxes(wp).get((a.int_or(0, 1).max(1) - 1) as usize).copied();
        box_edit(wp, idx)
    }),
    ("BoxEditByCounter", |wp, a| {
        let Some(kind) = (1..=5).contains(&a.int(0)).then(|| BoxKind::from_idx(a.int(0) as usize - 1)) else { return err(BAD) };
        let num = match a.val(1) {
            Val::Arr(v) => v.iter().map(|x| x.text()).collect::<Vec<_>>().join("."),
            v => v.text(),
        };
        let idx = crate::gfx::boxes_of(&wp.ed_ref().doc, kind).into_iter().find(|(_, n)| n.eq_ignore_ascii_case(num.trim())).map(|x| x.0);
        box_edit(wp, idx)
    }),
    ("BoxEditNext", |wp, a| {
        let kind = kind_of(a.int_or(0, 127));
        let e = wp.ed_ref();
        let idx = (e.cursor..e.doc.els.len()).find(|&i| matches!(&e.doc.els[i], El::Code(Code::GBox(b)) if kind.is_none_or(|k| k == b.kind)));
        box_edit(wp, idx)
    }),
    ("BoxEditPrevious", |wp, a| {
        let kind = kind_of(a.int_or(0, 127));
        let e = wp.ed_ref();
        let idx = (0..e.cursor.min(e.doc.els.len())).rev().find(|&i| matches!(&e.doc.els[i], El::Code(Code::GBox(b)) if kind.is_none_or(|k| k == b.kind)));
        box_edit(wp, idx)
    }),
    ("BoxDelete", |wp, a| {
        let Some(idx) = all_boxes(wp).get((a.int_or(0, 1).max(1) - 1) as usize).copied() else { return err("Graphics box not found") };
        ed(wp, |e| {
            e.delete_range(idx, idx + 1, false);
        })
    }),
    ("BoxEnd", box_end),
    ("BoxChangeStyle", |_, a| {
        let Some(kind) = kind_of(a.int(0)) else { return err(BAD) };
        with_box(|st| {
            st.b.kind = kind;
            if !st.opts_set {
                st.opts = BoxOpts::default_for(kind);
            }
            st.opts.kind = kind;
            ok()
        })
    }),
    ("BoxAttachTo", |_, a| {
        let anchor = match a.int(0) {
            2 => Anchor::Page,
            3 => Anchor::Para,
            64 => Anchor::Char,
            _ => return err(BAD),
        };
        with_gbox(|b| {
            if b.anchor != anchor {
                b.anchor = anchor;
                b.vpos = match anchor {
                    Anchor::Para => VPos::Set(0),
                    Anchor::Page => VPos::Top,
                    Anchor::Char => VPos::Baseline,
                };
                if anchor == Anchor::Char && b.hpos == HPos::Full {
                    b.hpos = HPos::Right;
                }
            }
            ok()
        })
    }),
    ("BoxHorizontalAlignment", |wp, a| {
        let off = a.wpu_or(2, 0);
        let lm = left_margin(wp);
        // (between columns: as between the margins)
        with_gbox(|b| {
            b.hpos = match a.int(1) {
                0 if off != 0 => HPos::Set(lm + off),
                0 => HPos::Left,
                2 => HPos::Center,
                3 => HPos::Right,
                7 => HPos::Full,
                _ => return err(BAD),
            };
            ok()
        })
    }),
    ("BoxHorizontalPosition", |_, a| {
        let x = a.wpu(0);
        with_gbox(|b| {
            b.hpos = HPos::Set(x.max(0));
            ok()
        })
    }),
    ("BoxVerticalAlignment", |_, a| {
        let (how, off) = (a.int(0), a.wpu_or(1, 0));
        with_gbox(|b| {
            b.vpos = match (b.anchor, how) {
                (Anchor::Para, _) => VPos::Set(off.max(0)),
                (Anchor::Page, 1) if off > 0 => VPos::Set(off),
                (_, 1) => VPos::Top,
                (_, 2) => VPos::Center,
                (_, 4) => VPos::Bottom,
                (Anchor::Char, 6) => VPos::Baseline,
                (Anchor::Page, 7) => VPos::Full,
                _ => return err(BAD),
            };
            ok()
        })
    }),
    ("BoxVerticalPosition", |_, a| {
        let y = a.wpu(0);
        with_gbox(|b| {
            if b.anchor != Anchor::Char {
                b.vpos = VPos::Set(y.max(0));
            }
            ok()
        })
    }),
    ("BoxWidth", |_, a| {
        let (auto, w) = (is_auto(a, 0), a.wpu(0));
        with_gbox(|b| {
            if auto {
                b.auto |= 2;
            } else {
                b.auto &= !2;
                b.width = w.max(120);
                if b.hpos == HPos::Full {
                    b.hpos = HPos::Right;
                }
            }
            b.auto_height();
            ok()
        })
    }),
    ("BoxHeight", |_, a| {
        let (auto, h) = (is_auto(a, 0), a.wpu(0));
        with_gbox(|b| {
            if auto {
                b.auto |= 1;
            } else {
                b.auto &= !1;
                b.height = h.max(120);
            }
            b.auto_height();
            ok()
        })
    }),
    // (the height follows the picture's shape: the automatic height here)
    ("BoxContentPreserveAspectRatio", |_, a| {
        let on = a.on(0, true);
        with_gbox(|b| {
            if on {
                b.auto |= 1;
            } else {
                b.auto &= !1;
            }
            b.auto_height();
            ok()
        })
    }),
    ("BoxTextFlow", |_, a| {
        let how = a.int(0);
        with_gbox(|b| {
            b.wrap = how != 15;
            ok()
        })
    }),
    // (the text runs along the straight sides of the box: what the program does)
    ("BoxTextFlowSquare", |_, _| with_gbox(|_| ok())),
    ("BoxContentType", |_, a| {
        let c = match a.int(0) {
            1 => Contents::Text,
            3 => Contents::Image,
            4 => Contents::Equation,
            127 => Contents::Empty,
            _ => return err(BAD),
        };
        with_gbox(|b| {
            b.contents = c;
            ok()
        })
    }),
    ("BoxContentEdit", |wp, _| box_content_edit(wp)),
    ("BoxCaptionEdit", |wp, _| box_caption_edit(wp)),
    ("BoxImageRetrieve", |wp, a| {
        // (UseInternal!: the picture the box has)
        if a.int(0) == 2 {
            return with_gbox(|b| if b.data.is_some() { ok() } else { err("The box holds no picture") });
        }
        box_file(wp, &a.s(1))
    }),
    // (the names say what the box holds; the text itself comes from FileRetrieve, see `retrieve_into_box`)
    ("BoxTextFilename", |_, a| {
        let name = a.s(0);
        with_gbox(|b| {
            b.file = name.trim().to_uppercase();
            if b.contents == Contents::Empty {
                b.contents = Contents::Text;
            }
            ok()
        })
    }),
    ("BoxEquationFilename", |_, a| {
        let name = a.s(0);
        with_gbox(|b| {
            b.file = name.trim().to_uppercase();
            b.contents = Contents::Equation;
            ok()
        })
    }),
    ("BoxEquationSave", |wp, a| box_save(wp, a, true)),
    ("BoxImageSave", |wp, a| box_save(wp, a, false)),
    // ---- the picture in the box (the image editing screen)
    ("BoxImageRotate", |_, a| {
        let deg = a.n(0).round() as i32;
        with_gbox(|b| {
            b.img.rot = deg.rem_euclid(360);
            ok()
        })
    }),
    ("BoxImageScaling", |_, a| {
        let pct = |i: usize| ((a.n(i) * 100.0).round() as i32).clamp(1, 10000);
        let (sx, sy) = (pct(0), if a.has(1) { pct(1) } else { pct(0) });
        with_gbox(|b| {
            (b.img.sx, b.img.sy) = (sx, sy);
            ok()
        })
    }),
    ("BoxImageMove", |_, a| {
        let (dx, dy) = (a.wpu(0), a.wpu(1));
        with_gbox(|b| {
            (b.img.dx, b.img.dy) = (dx, dy);
            ok()
        })
    }),
    ("BoxImageFlipX", |_, a| {
        let on = a.on(0, true);
        with_gbox(|b| {
            b.img.mirror = on;
            ok()
        })
    }),
    // (top to bottom = mirrored and turned half round)
    ("BoxImageFlipY", |_, a| {
        let on = a.on(0, true);
        with_gbox(|b| {
            if on != FLIPY.get() {
                b.img.mirror = !b.img.mirror;
                b.img.rot = (b.img.rot + 180).rem_euclid(360);
                FLIPY.set(on);
            }
            ok()
        })
    }),
    ("BoxImageInvertColors", |_, a| {
        let on = a.on(0, true);
        with_gbox(|b| {
            b.img.invert = on;
            ok()
        })
    }),
    ("BoxImageMonochrome", |_, a| {
        let on = a.on(0, true);
        with_gbox(|b| {
            b.img.bw = on;
            ok()
        })
    }),
    // ---- border, shading and caption place: the options of the kind of box
    ("BoxBorderStyle", |_, a| {
        let Some(sides) = border_sides(a.int(0)) else { return err(BAD) };
        with_opts(|o| {
            o.border = sides;
            ok()
        })
    }),
    ("BoxFillStyle", |_, a| {
        let Some(gray) = fill_of(a.int(0)) else { return err(BAD) };
        with_opts(|o| {
            o.gray = gray;
            ok()
        })
    }),
    ("BoxCaptionPosition", |_, a| {
        let pos = match a.int(0) {
            1 => 1,
            4 => 0,
            _ => return err("A caption stands above or below its box"),
        };
        let inside = a.int_or(1, 0) == 1;
        with_opts(|o| {
            (o.cap_pos, o.cap_inside) = (pos, inside);
            ok()
        })
    }),
    ("BoxResetBorder", |_, _| with_opts(|o| {
        o.border = BoxOpts::default_for(o.kind).border;
        ok()
    })),
    ("BoxResetFill", |_, _| with_opts(|o| {
        o.gray = BoxOpts::default_for(o.kind).gray;
        ok()
    })),
    ("BoxResetCaption", |_, _| with_opts(|o| {
        let d = BoxOpts::default_for(o.kind);
        (o.cap_pos, o.cap_inside, o.cap_style) = (d.cap_pos, d.cap_inside, d.cap_style);
        ok()
    })),
    ("BoxResetPosition", |_, _| with_gbox(|b| {
        let d = GBox::new(b.kind);
        (b.anchor, b.vpos, b.hpos, b.width, b.height, b.auto) = (d.anchor, d.vpos, d.hpos, d.width, d.height, d.auto);
        b.auto_height();
        ok()
    })),
    ("BoxResetTextFlow", |_, _| with_gbox(|b| {
        b.wrap = true;
        ok()
    })),
    ("BoxResetContent", |_, _| with_gbox(|b| {
        let d = GBox::new(b.kind);
        (b.contents, b.file, b.data, b.text, b.equation) = (d.contents, d.file, d.data, d.text, d.equation);
        ok()
    })),
    ("BoxResetContentRender", |_, _| with_gbox(|b| {
        b.img = ImgEdit::default();
        FLIPY.set(false);
        ok()
    })),
    // ---- the options of a kind of box (`[Fig Opt]` … at the cursor, for the boxes behind it)
    ("BoxStyleEdit", |wp, a| {
        let Some(kind) = kind_of(a.int(0)).filter(|_| (0..=4).contains(&a.int(0))) else { return err(BAD) };
        let e = wp.ed_ref();
        let opts = crate::gfx::opts_before(&e.doc.els, e.cursor, kind);
        BOX.with(|s| *s.borrow_mut() = Some(BoxSt { b: GBox::new(kind), target: None, opts, opts_set: false, style: true }));
        ok()
    }),
    ("BoxStyleEnd", |wp, a| {
        if !BOX.with(|s| s.borrow().as_ref().is_some_and(|st| st.style)) {
            return err("No box style is being edited");
        }
        box_end(wp, a)
    }),
    // ---- paragraph, page and column borders
    ("TextBorderCreate", |_, a| {
        let kind = border_type(a.int_or(2, 1))?;
        let (Some((mut d, sides)), Some(fill)) = (border_deco(a.int_or(0, 1)), fill_of(a.int_or(1, 127))) else { return err(BAD) };
        if a.has(1) || fill > 0 {
            d.fill = Fill::gray(fill);
        }
        let sides = sides.unwrap_or(if kind == 2 { ColSides::Outside } else { ColSides::Between });
        BORDER.with(|s| *s.borrow_mut() = Some(BorderSt { kind, d, sides }));
        ok()
    }),
    ("TextBorderEdit", |wp, a| {
        let kind = border_type(a.int_or(0, 1))?;
        let Some((b, sides)) = border_here(wp, kind) else { return err("There is no border here") };
        BORDER.with(|s| *s.borrow_mut() = Some(BorderSt { kind, d: b.deco(), sides }));
        ok()
    }),
    // (a new style keeps the fill and the spacing)
    ("TextBorderStyle", |_, a| {
        let Some((d, sides)) = border_deco(a.int(0)) else { return err(BAD) };
        with_border(|st| {
            st.d = Deco { fill: st.d.fill, inside: st.d.inside, outside: st.d.outside, ..d };
            if let Some(s) = sides {
                st.sides = s;
            }
            ok()
        })
    }),
    ("TextBorderFillStyle", |_, a| {
        let Some(fill) = fill_of(a.int(0)) else { return err(BAD) };
        with_border(|st| {
            st.d.fill = Fill { pct: fill, kind: if fill == 0 { FillKind::None } else { FillKind::Shade }, ..st.d.fill };
            ok()
        })
    }),
    ("TextBorderEnd", |wp, a| {
        let Some(st) = BORDER.with(|s| s.borrow_mut().take()) else { return err(NO_BORDER) };
        if a.int_or(0, 1) == 0 {
            return ok();
        }
        // (no line and no fill: the border is off)
        let b = Some(Border::from_deco(st.d)).filter(|b| !b.is_empty());
        match st.kind {
            0 => page_border(wp.ed(), b),
            1 => crate::borders::set_para(wp.ed(), b),
            _ => crate::borders::set_col(wp.ed(), b.map(|b| ColBorder { b, sides: st.sides })),
        }
        wp.after_edit();
        ok()
    }),
    // ---- the parts of the border being made
    ("BorderLeftLine", |wp, a| border_side(wp, a, 0)),
    ("BorderRightLine", |wp, a| border_side(wp, a, 1)),
    ("BorderTopLine", |wp, a| border_side(wp, a, 2)),
    ("BorderBottomLine", |wp, a| border_side(wp, a, 3)),
    ("BorderColor", |_, a| {
        let c = rgb_arg(a, 0)?.map(|c| shaded(c, shade_arg(a, 4)));
        with_border(|st| {
            for p in st.d.sides.iter_mut() {
                p.color = c.and_then(pen_color);
            }
            ok()
        })
    }),
    // (No!: the lines in the colour of their style)
    ("BorderUseBorderColor", |_, a| {
        let own = a.on(0, true);
        with_border(|st| {
            if !own {
                for p in st.d.sides.iter_mut() {
                    p.color = None;
                }
            }
            ok()
        })
    }),
    ("BorderCornerRadius", |_, a| {
        let r = a.wpu(0).clamp(0, 6000);
        with_border(|st| {
            st.d.radius = r;
            ok()
        })
    }),
    ("BorderDropShadow", |_, a| {
        // (the corners of the language as the directions here)
        let dir = match a.int(0) {
            0 => 0,
            1 => 4,
            2 => 2,
            3 => 1,
            4 => 3,
            _ => return err(BAD),
        };
        let w = a.has(1).then(|| a.wpu(1).clamp(0, 6000));
        let c = rgb_arg(a, 2)?.map(|c| shaded(c, shade_arg(a, 6)));
        with_border(|st| {
            st.d.shadow.dir = dir;
            st.d.shadow.width = w.unwrap_or(if st.d.shadow.width > 0 { st.d.shadow.width } else { 100 });
            if c.is_some() {
                st.d.shadow.color = c.and_then(pen_color);
            }
            ok()
        })
    }),
    // (the colours of the fill: in front, behind)
    ("BorderFillColor", |_, a| with_border(|st| fill_colors(a, &mut st.d.fill))),
    // (No: the spacing of the style, none here; Yes: what the spacing commands set)
    ("BorderSetSpacing", |_, a| with_border(|st| {
        if !a.on(0, true) {
            (st.d.inside, st.d.outside) = ([0; 4], [0; 4]);
        }
        ok()
    })),
    ("BorderInsideSpacing", |_, a| with_border(|st| {
        spacing(a, &mut st.d.inside);
        ok()
    })),
    ("BorderOutsideSpacing", |_, a| with_border(|st| {
        spacing(a, &mut st.d.outside);
        ok()
    })),
    // ---- the document's line styles
    ("LineStyleCreate", |_, a| {
        doc_only(a, 1)?;
        let name = a.s(0);
        if name.trim().is_empty() {
            return err(BAD);
        }
        STYLE.with(|s| *s.borrow_mut() = Some(StyleSt { target: None, def: LineDef { name: name.trim().to_string(), pattern: vec![], width: 16 }, seg: None, user: None }));
        ok()
    }),
    ("LineStyleEdit", |wp, a| {
        doc_only(a, 1)?;
        let k = line_def_index(wp, a, 0)?;
        let def = wp.ed_ref().doc.line_defs[k].clone();
        STYLE.with(|s| *s.borrow_mut() = Some(StyleSt { target: Some(k), def, seg: None, user: None }));
        ok()
    }),
    ("LineStyleName", |_, a| {
        let name = a.s(0);
        with_style(|st| {
            if name.trim().is_empty() {
                return err(BAD);
            }
            st.def.name = name.trim().to_string();
            ok()
        })
    }),
    ("LineStyleEnd", |wp, a| {
        let Some(st) = STYLE.with(|s| s.borrow_mut().take()) else { return err(NO_STYLE) };
        if a.int_or(0, 1) != 0 {
            crate::linefill::set_line_def(wp, st.target, st.def);
        }
        ok()
    }),
    // (lines of that style become single lines)
    ("LineStyleDelete", |wp, a| {
        doc_only(a, 1)?;
        let k = line_def_index(wp, a, 0)?;
        crate::linefill::delete_line_def(wp, k);
        ok()
    }),
    ("LineSegmentCreate", |_, a| {
        segment(a)?;
        with_style(|st| {
            st.seg = Some((st.def.width, st.def.pattern.clone()));
            ok()
        })
    }),
    ("LineSegmentEdit", |_, a| {
        segment(a)?;
        with_style(|st| {
            st.seg = Some((st.def.width, st.def.pattern.clone()));
            ok()
        })
    }),
    ("LineSegmentEnd", |_, a| {
        let save = a.int_or(0, 1) != 0;
        with_style(|st| {
            let Some((w, p)) = st.seg.take() else { return err("No line of the style is being created or edited") };
            if !save {
                (st.def.width, st.def.pattern) = (w, p);
            }
            ok()
        })
    }),
    ("LineSegmentWidth", |_, a| {
        let w = a.wpu(0);
        with_style(|st| {
            st.def.width = w.clamp(1, 1200);
            ok()
        })
    }),
    // (dash and space lengths in turn: LineSegmentSetUser(n), n × SetUserData, SetUserEnd)
    ("LineSegmentSetUser", |_, _| with_style(|st| {
        st.user = Some(vec![]);
        ok()
    })),
    ("LineSegmentSetUserData", |_, a| {
        let len = a.wpu(0);
        with_style(|st| match st.user.as_mut() {
            Some(v) if len > 0 => {
                v.push(len);
                ok()
            }
            Some(_) => err(BAD),
            None => err("LineSegmentSetUser comes first"),
        })
    }),
    ("LineSegmentSetUserEnd", |_, _| with_style(|st| {
        let mut v = st.user.take().unwrap_or_default();
        // (a dash needs a space after it)
        if v.len() % 2 == 1 {
            v.push(v[v.len() - 1]);
        }
        st.def.pattern = v;
        ok()
    })),
    // ---- drop cap
    ("DropCapBegin", |wp, _| {
        DROP.set(None);
        DROPOPT.with(|x| *x.borrow_mut() = None);
        DROP.set(Some(drop_now(wp)));
        drop_opt(wp, |_| {});
        ok()
    }),
    ("DropCapCharacterSize", |wp, a| {
        let n = a.int(0);
        if !(2..=9).contains(&n) {
            return err("A drop cap is 2 to 9 lines high");
        }
        DROP.set(Some((n as u8, drop_now(wp).1)));
        ok()
    }),
    // (so many percent of the letter stand in the margin: 100 is the whole letter)
    ("DropCapHorizontalAdjustment", |wp, a| {
        let pct = a.n(0);
        if !(0.0..=100.0).contains(&pct) {
            return err(BAD);
        }
        DROP.set(Some((drop_now(wp).0, pct >= 100.0)));
        drop_opt(wp, |o| o.pct = if pct >= 100.0 { 0 } else { pct as u8 });
        ok()
    }),
    // (the first letters of the paragraph; 0: its first word)
    ("DropCapCharacters", |wp, a| {
        let n = a.int(0);
        if !(0..=crate::fmt::DropOpt::MAX_CHARS as i64).contains(&n) {
            return err(BAD);
        }
        drop_opt(wp, |o| o.chars = n as u8);
        ok()
    }),
    // (Yes: the text runs through the letter)
    ("DropCapNoWrap", |wp, a| {
        let no_wrap = a.on(0, true);
        drop_opt(wp, |o| o.wrap = !no_wrap);
        ok()
    }),
    ("DropCapEnd", |wp, a| {
        let Some(cap) = DROP.take() else { return err("No drop cap is being created or edited") };
        if a.int_or(0, 1) == 0 {
            return ok();
        }
        drop_set(wp, Some(cap))
    }),
    ("DropCapOff", |wp, _| {
        DROP.set(None);
        drop_set(wp, None)
    }),
    ("DropCapUsePrevious", |wp, _| {
        let e = wp.ed_ref();
        let prev = e.doc.els[..e.cursor.min(e.doc.els.len())].iter().rev().find_map(|x| match x {
            El::Code(Code::Fmt(Fmt::DropCap { lines, margin })) => Some((*lines, *margin)),
            _ => None,
        });
        drop_set(wp, Some(prev.unwrap_or((3, false))))
    }),
    // ---- the colour of the text
    ("TextColor", |wp, a| {
        let Some(c) = rgb_arg(a, 0)? else { return err(BAD) };
        let c = crate::pcolor::from_rgb((c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32);
        COLOR.set(Some((c, c)));
        set_color(wp, c)
    }),
    // (100 = the colour itself; less = that much of it on white)
    ("TextShade", |wp, a| {
        let pct = a.n(0);
        if !(0.0..=100.0).contains(&pct) {
            return err(BAD);
        }
        let here = color_here(wp);
        let base = COLOR.get().filter(|c| c.1 == here).map_or(here, |c| c.0);
        let mix = |v: u8| (100.0 - (100.0 - v as f64) * pct / 100.0).round() as u8;
        let c = (mix(base.0), mix(base.1), mix(base.2));
        COLOR.set(Some((base, c)));
        set_color(wp, c)
    }),
    // ---- overstrike
    ("OverstrikeCreate", |wp, a| {
        let s = a.s(0);
        if s.is_empty() {
            return err(BAD);
        }
        ed(wp, |e| e.insert_code(Code::Fmt(Fmt::Ovrstk(s))))
    }),
    ("OverstrikeEdit", |wp, a| {
        let s = a.s(0);
        if s.is_empty() {
            return err(BAD);
        }
        // the next one, or the one before the cursor
        let e = wp.ed_ref();
        let is = |i: &usize| matches!(e.doc.els[*i], El::Code(Code::Fmt(Fmt::Ovrstk(_))));
        let Some(i) = (e.cursor..e.doc.els.len()).find(is).or_else(|| (0..e.cursor.min(e.doc.els.len())).rev().find(is)) else { return Err(Stop::NotFound) };
        // (the cursor goes behind it, as in 6.2)
        ed(wp, |e| {
            e.snapshot();
            e.doc.els[i] = El::Code(Code::Fmt(Fmt::Ovrstk(s)));
            e.cursor = e.cursor.max(i + 1);
            e.modified = true;
            e.relayout();
        })
    }),
    // ---- watermarks
    ("WatermarkA", |wp, a| watermark(wp, a, crate::doc::HF_WATERMARK)),
    ("WatermarkB", |wp, a| watermark(wp, a, crate::doc::HF_WATERMARK + 1)),
    // ---- line draw
    ("LineDrawChange", |wp, a| {
        let k = match (a.int(0), a.int_or(1, 1)) {
            (2, _) => '6',
            (0, 0) => '5',
            (0, 1) => '1',
            (0, 2) => '2',
            (0, 255) => '3',
            _ => return err(BAD),
        };
        // (the character of Solid! stays the one chosen)
        if k == '3' {
            if let Some(c) = SOLID.get() {
                return draw_key(wp, &[Input::Char('4'), Input::Char(c)]);
            }
        }
        draw_key(wp, &[Input::Char(k)])
    }),
    ("LineDrawSolidCharacter", |wp, a| {
        let Some(c) = a.s(0).chars().next() else { return err(BAD) };
        SOLID.set(Some(c));
        draw_key(wp, &[Input::Char('4'), Input::Char(c)])
    }),
    ("LineDrawArrow", |wp, a| {
        let f = match a.int(0) {
            23 => Func::Up,
            24 => Func::Right,
            25 => Func::Left,
            26 => Func::Down,
            _ => return err("Line Draw draws one step at a time"),
        };
        draw_key(wp, &[Input::Func(f)])
    }),
];

// ------------------------------------------------------- system variables

fn num(v: impl Into<f64>) -> Val {
    Val::Num(v.into())
}

fn unit(v: i32) -> Val {
    Val::Unit(v as f64)
}

/// Outside a Create / Edit … End the variables are -1 (as in 6.2).
const NONE: Val = Val::Num(-1.0);

fn bx(f: impl FnOnce(&GBox) -> Val) -> Val {
    BOX.with(|s| s.borrow().as_ref().filter(|st| !st.style).map_or(NONE, |st| f(&st.b)))
}

fn ln(f: impl FnOnce(&GLine) -> Val) -> Val {
    LINE.with(|s| s.borrow().as_ref().map_or(NONE, |(l, _)| f(l)))
}

fn bd(f: impl FnOnce(&Deco) -> Val) -> Val {
    BORDER.with(|s| s.borrow().as_ref().map_or(NONE, |st| f(&st.d)))
}

fn sty(f: impl FnOnce(&LineDef) -> Val) -> Val {
    STYLE.with(|s| s.borrow().as_ref().filter(|st| st.seg.is_some()).map_or(NONE, |st| f(&st.def)))
}

/// The colour of the first side with a line (black: 0).
fn side_rgb(d: &Deco) -> Rgb3 {
    d.sides.iter().find(|p| !p.is_none()).and_then(|p| p.color).unwrap_or((0, 0, 0))
}

pub const VARS: &[(&str, SV)] = &[
    // ---- the box being made
    ("BoxAttachTo", |_| bx(|b| num(match b.anchor {
        Anchor::Page => 2,
        Anchor::Para => 3,
        Anchor::Char => 64,
    }))),
    ("BoxWidth", |_| bx(|b| unit(b.width))),
    ("BoxHeight", |_| bx(|b| unit(b.height))),
    ("BoxContentType", |_| bx(|b| num(match b.contents {
        Contents::Text => 1,
        Contents::Image => 3,
        Contents::Equation => 4,
        _ => 127,
    }))),
    ("BoxContentFilename", |_| bx(|b| Val::Str(b.file.clone()))),
    ("BoxHorizontalAlignment", |_| bx(|b| num(match b.hpos {
        HPos::Left | HPos::Set(_) => 0,
        HPos::Center => 2,
        HPos::Right => 3,
        HPos::Full => 7,
    }))),
    ("BoxHorizontalOffset", |_| bx(|b| unit(if let HPos::Set(x) = b.hpos { x } else { 0 }))),
    ("BoxVerticalAlignment", |_| bx(|b| num(match b.vpos {
        VPos::Top | VPos::Set(_) => 1,
        VPos::Center => 2,
        VPos::Bottom => 4,
        VPos::Baseline => 6,
        VPos::Full => 7,
    }))),
    ("BoxVerticalOffset", |_| bx(|b| unit(if let VPos::Set(y) = b.vpos { y } else { 0 }))),
    ("BoxImageFlipX", |_| bx(|b| num(b.img.mirror as u8))),
    ("BoxImageFlipY", |_| bx(|_| num(FLIPY.get() as u8))),
    ("BoxImageInvertColors", |_| bx(|b| num(b.img.invert as u8))),
    ("BoxImageMonochrome", |_| bx(|b| num(b.img.bw as u8))),
    ("BoxImageRotation", |_| bx(|b| num(b.img.rot))),
    ("BoxImageScalingX", |_| bx(|b| num(b.img.sx as f64 / 100.0))),
    ("BoxImageScalingY", |_| bx(|b| num(b.img.sy as f64 / 100.0))),
    ("BoxImageTranslationX", |_| bx(|b| unit(b.img.dx))),
    ("BoxImageTranslationY", |_| bx(|b| unit(b.img.dy))),
    ("BoxContentPreserveAspectRatio", |_| bx(|b| num(b.auto & 1))),
    // ---- the graphics line being made
    ("GraphicsLineType", |_| ln(|l| num(l.vertical as u8))),
    ("GraphicsLineLength", |_| ln(|l| unit(l.length))),
    ("GraphicsLineThickness", |_| ln(|l| unit(l.width))),
    ("GraphicsLineHorizontalAlign", |_| ln(|l| num(match (l.vertical, l.halign) {
        (_, 0) => 0,
        (_, 1) => 3,
        (false, 2) => 2,
        (false, 3) => 7,
        (true, 2) => 9,
        _ => 8,
    }))),
    ("GraphicsLineHorizontalPos", |_| ln(|l| unit(l.x))),
    ("GraphicsLineVerticalAlign", |_| ln(|l| num(match (l.vertical, l.valign) {
        (false, 0) => 6,
        (true, 0) => 7,
        (true, 1) => 1,
        (true, 2) => 2,
        (true, 3) => 4,
        _ => 8,
    }))),
    ("GraphicsLineVerticalPosition", |_| ln(|l| unit(l.y))),
    ("GraphicsLineColorRed", |_| ln(|l| num(l.pen.color.map_or(0, |c| c.0)))),
    ("GraphicsLineColorGreen", |_| ln(|l| num(l.pen.color.map_or(0, |c| c.1)))),
    ("GraphicsLineColorBlue", |_| ln(|l| num(l.pen.color.map_or(0, |c| c.2)))),
    ("GraphicsLineColorShading", |_| ln(|l| num(l.gray))),
    ("GraphicsLineUseColor", |_| ln(|l| num(l.pen.color.is_some() as u8))),
    ("GraphicsLineTopSpacing", |_| ln(|l| unit(l.space))),
    ("GraphicsLineBottomSpacing", |_| ln(|l| unit(if l.vertical { l.space } else { l.below() }))),
    ("GraphicsLineStyle", |_| ln(|l| num(match l.pen.style {
        crate::linefill::THICK_THIN => 6.0,
        crate::linefill::THIN_THICK => 7.0,
        s => style_number(s),
    }))),
    // ---- the border being made
    ("BorderLeftLine", |_| bd(|d| num(style_number(d.sides[0].style)))),
    ("BorderRightLine", |_| bd(|d| num(style_number(d.sides[1].style)))),
    ("BorderTopLine", |_| bd(|d| num(style_number(d.sides[2].style)))),
    ("BorderBottomLine", |_| bd(|d| num(style_number(d.sides[3].style)))),
    ("BorderCornerRadius", |_| bd(|d| unit(d.radius))),
    ("BorderInsideSpacingLeft", |_| bd(|d| unit(d.inside[0]))),
    ("BorderInsideSpacingRight", |_| bd(|d| unit(d.inside[1]))),
    ("BorderInsideSpacingTop", |_| bd(|d| unit(d.inside[2]))),
    ("BorderInsideSpacingBottom", |_| bd(|d| unit(d.inside[3]))),
    ("BorderOutsideSpacingLeft", |_| bd(|d| unit(d.outside[0]))),
    ("BorderOutsideSpacingRight", |_| bd(|d| unit(d.outside[1]))),
    ("BorderOutsideSpacingTop", |_| bd(|d| unit(d.outside[2]))),
    ("BorderOutsideSpacingBottom", |_| bd(|d| unit(d.outside[3]))),
    ("BorderColorRed", |_| bd(|d| num(side_rgb(d).0))),
    ("BorderColorGreen", |_| bd(|d| num(side_rgb(d).1))),
    ("BorderColorBlue", |_| bd(|d| num(side_rgb(d).2))),
    ("BorderUseBorderColor", |_| bd(|d| num(d.sides.iter().any(|p| p.color.is_some()) as u8))),
    ("BorderDropShadowDirection", |_| bd(|d| num(match d.shadow.dir {
        1 if d.shadow.width > 0 => 3,
        2 if d.shadow.width > 0 => 2,
        3 if d.shadow.width > 0 => 4,
        4 if d.shadow.width > 0 => 1,
        _ => 0,
    }))),
    ("BorderDropShadowSpacing", |_| bd(|d| unit(d.shadow.width))),
    ("BorderDropShadowRed", |_| bd(|d| num(d.shadow.color.map_or(0, |c| c.0)))),
    ("BorderDropShadowGreen", |_| bd(|d| num(d.shadow.color.map_or(0, |c| c.1)))),
    ("BorderDropShadowBlue", |_| bd(|d| num(d.shadow.color.map_or(0, |c| c.2)))),
    // ---- the line of the line style being made
    ("LineSegmentWidth", |_| sty(|d| unit(d.width))),
    ("LineSegmentCount", |_| STYLE.with(|s| s.borrow().as_ref().map_or(NONE, |_| num(1)))),
    ("LineSegmentType", |_| sty(|d| num(!d.pattern.is_empty() as u8))),
    ("LineSegmentCustomCount", |_| sty(|d| num(d.pattern.len() as f64))),
    // ---- the drop cap being made
    ("DropCapState", |_| num(DROP.get().is_some() as u8)),
    ("DropCapCharacterSize", |_| DROP.get().map_or(NONE, |c| num(c.0))),
    ("DropCapCharacters", |wp| DROP.get().map_or(NONE, |_| num(drop_opt_now(wp).chars))),
    ("DropCapHorizontalAdjustment", |wp| DROP.get().map_or(NONE, |c| num(if c.1 { 100 } else { drop_opt_now(wp).pct }))),
    ("DropCapNoWrap", |wp| DROP.get().map_or(NONE, |_| num(!drop_opt_now(wp).wrap as u8))),
];

#[cfg(test)]
mod tests {
    use super::VARS;
    use crate::mac6::Val;
    use crate::mac6_tests::{run, start, text, wp};

    /// A system variable of this module after the macro `src` (which leaves a session open).
    fn var(src: &str, name: &str) -> Val {
        let mut w = wp();
        start(&mut w, src);
        let f = VARS.iter().find(|v| v.0 == name).unwrap().1;
        f(&mut w)
    }

    /// The real 6.2 made these documents of these macros (its file read back by the program).
    #[test]
    fn as_the_real_62() {
        for (src, want) in [
            ("Type(\"a\") GraphicsLineCreate GraphicsLineEnd(Save!) Type(\"x\")", "a[HLine:Full,Baseline,Auto,0.013\",100%]x"),
            ("GraphicsLineCreate GraphicsLineHorizontalPosition(Left!) GraphicsLineLength(3\") GraphicsLineThickness(0.05\") GraphicsLineEnd(Save!) Type(\"x\")", "[HLine:Left,Baseline,3\",0.05\",100%]x"),
            ("TextBorderCreate(SingleBorder!;Fill10!;ParagraphBorder!) TextBorderEnd(Save!) Type(\"x\") HardReturn Type(\"y\")", "[Para Border:Single;Fill 10%]x\ny"),
            ("Type(\"x\") TextBorderCreate(DoubleBorder!;NoFill!;PageBorder!) TextBorderEnd(Save!) Type(\"y\")", "[Page Border:Double]xy"),
            ("OverstrikeCreate(\"a'\") Type(\"x\") PosDocTop OverstrikeEdit(\"xyz\") Type(\"y\")", "[Ovrstk:xyz]yx"),
            ("Type(\"a\") BoxCreate(FigureBox!) BoxEnd(Save!) Type(\"x\")", "[Fig Box:#;;]ax"),
            ("BoxCreate(FigureBox!) BoxEnd(Save!) Type(\"m\") BoxCreate(FigureBox!) BoxEnd(Save!) BoxEdit(1) BoxWidth(2\") BoxAttachTo(Page!) BoxEnd(Save!) BoxDelete(2) Type(\"x\")", "[Fig Box:#;;]xm"),
            ("TextBorderCreate(SingleBorder!;NoFill!;ParagraphBorder!) BorderLeftLine(ThickLine!) TextBorderEnd(Save!) Type(\"x\")", "[Para Border:L Thick,R Single,T Single,B Single]x"),
            ("GraphicsLineCreate GraphicsLineStyle(DoubleLine!) GraphicsLineEnd(Save!) Type(\"x\")", "[HLine:Full,Baseline,Auto,0.04\",100%,Double]x"),
            ("GraphicsLineCreate GraphicsLineHorizontalPosition(Center!) GraphicsLineEnd(Save!) Type(\"x\")", "[HLine:Center,Baseline,6.5\",0.013\",100%]x"),
            ("Type(\"Drop cap here\") DropCapBegin DropCapCharacterSize(4) DropCapEnd(Save!) Type(\"x\")", "[Drop Cap:4]Drop cap herex"),
            ("WatermarkA(Create!;AllPages!) Type(\"wm\") SubstructureExit Type(\"x\") WatermarkB(Create!;OddPages!) Type(\"b\") SubstructureExit Type(\"y\")", "[Watermark A:Every page;wm][Watermark B:Odd pages;b]xy"),
            ("BoxCreate(TextBox!) BoxContentEdit Type(\"inside\") SubstructureExit BoxCaptionEdit Type(\"cap\") SubstructureExit BoxEnd(Save!) Type(\"x\")", "[Text Box:#;;cap]x"),
        ] {
            assert_eq!(run(src), want, "{src}");
        }
    }

    #[test]
    fn graphics_lines() {
        assert_eq!(run("GraphicsLineCreate GraphicsLineEnd(Cancel!) Type(\"x\")"), "x");
        // centred: as long as the margins are apart; vertical at a place
        assert_eq!(run("GraphicsLineCreate GraphicsLineHorizontalPosition(Center!) GraphicsLineEnd(Save!)"), "[HLine:Center,Baseline,6.5\",0.013\",100%]");
        assert_eq!(
            run("GraphicsLineCreate GraphicsLineType(Vertical!) GraphicsLineHorizontalPosition(Set!;2.5\") GraphicsLineVerticalPosition(Set!;3\") GraphicsLineLength(4\") GraphicsLineEnd(Save!)"),
            "[VLine:2.5\",3\",4\",0.013\",100%]"
        );
        // style, colour and shading, spacing
        assert_eq!(
            run("GraphicsLineCreate GraphicsLineStyle(DoubleLine!) GraphicsLineColor(\"\";255;0;0;50) GraphicsLineSpacing(0.1\") GraphicsLineEnd(Save!)"),
            "[HLine:Full,Baseline,Auto,0.04\",50%,Double,100%,0%,0%,Spacing 0.1\"]"
        );
        // spacing above and below a horizontal line (V2, round 2.0.10)
        assert_eq!(run("GraphicsLineCreate GraphicsLineSpacing(0.1\";0.2\") GraphicsLineEnd(Save!)"), "[HLine:Full,Baseline,Auto,0.013\",100%,Spacing 0.1\",0.2\"]");
        assert_eq!(run("GraphicsLineCreate GraphicsLineSpacing(0.1\") GraphicsLineEnd(Save!)"), "[HLine:Full,Baseline,Auto,0.013\",100%,Spacing 0.1\"]");
        // edit, delete
        let t = run("GraphicsLineCreate GraphicsLineEnd(Save!) Type(\"a\") GraphicsLineCreate GraphicsLineEnd(Save!) GraphicsLineEdit(1) GraphicsLineHorizontalPosition(Right!) GraphicsLineLength(2\") GraphicsLineEnd(Save!) GraphicsLineDelete(2) Type(\"b\")");
        assert_eq!(t, "[HLine:Right,Baseline,2\",0.013\",100%]ba");
    }

    #[test]
    fn boxes() {
        assert_eq!(run("Type(\"a\") BoxCreate(FigureBox!) BoxEnd(Save!) BoxCreate(FigureBox!) BoxEnd(Cancel!) Type(\"x\")"), "[Fig Box:#;;]ax");
        // place and size
        let mut w = wp();
        start(&mut w, "BoxCreate(UserBox!) BoxAttachTo(Page!) BoxHorizontalAlignment(AlignMargins!;Center!) BoxVerticalAlignment(Bottom!) BoxWidth(2\") BoxHeight(1.5\") BoxTextFlow(NoWrapping!) BoxEnd(Save!)");
        let b = match &w.ed_ref().doc.els[0] {
            crate::doc::El::Code(crate::doc::Code::GBox(b)) => b.clone(),
            x => panic!("{x:?}"),
        };
        assert_eq!((b.anchor, b.hpos, b.vpos, b.width, b.height, b.auto & 1, b.wrap), (crate::gfx::Anchor::Page, crate::gfx::HPos::Center, crate::gfx::VPos::Bottom, 2400, 1800, 0, false));
        // a border and a fill of the kind: its options code in front
        assert_eq!(run("BoxCreate(FigureBox!) BoxBorderStyle(ThickBorder!) BoxFillStyle(Fill20!) BoxCaptionPosition(Top!;OutsideBorder!) BoxEnd(Save!)"), "[Fig Opt][Fig Box:#;;]");
        // the contents from a file
        let f = crate::mac6c::sandbox::dir().join("bsw_m6g_box.txt");
        std::fs::write(&f, "from a file\r\n").unwrap();
        let mut w = wp();
        start(&mut w, &format!("BoxCreate(TextBox!) BoxImageRetrieve(MakeInternal!;\"{}\") BoxEnd(Save!)", f.display()));
        match &w.ed_ref().doc.els[0] {
            crate::doc::El::Code(crate::doc::Code::GBox(b)) => assert_eq!((b.file.as_str(), crate::mac6c::plain(&b.text).trim()), ("BSW_M6G_BOX.TXT", "from a file")),
            x => panic!("{x:?}"),
        }
        // edit: the first box; delete the second
        let mut w = wp();
        start(&mut w, "BoxCreate(FigureBox!) BoxEnd(Save!) Type(\"m\") BoxCreate(TextBox!) BoxEnd(Save!) BoxEdit(1) BoxWidth(2\") BoxAttachTo(Page!) BoxEnd(Save!) BoxDelete(2) Type(\"x\")");
        assert_eq!(text(&w), "[Text Box:#;;]xm");
        match &w.ed_ref().doc.els[0] {
            crate::doc::El::Code(crate::doc::Code::GBox(b)) => assert_eq!((b.width, b.anchor), (2400, crate::gfx::Anchor::Page)),
            x => panic!("{x:?}"),
        }
        // the variables of the box being made; -1 outside
        assert!(matches!(var("Type(\"x\")", "BoxWidth"), Val::Num(n) if n == -1.0));
        assert!(matches!(var("BoxCreate(FigureBox!) BoxWidth(2\")", "BoxWidth"), Val::Unit(w) if w == 2400.0));
        assert!(matches!(var("BoxCreate(FigureBox!) BoxAttachTo(Character!)", "BoxAttachTo"), Val::Num(n) if n == 64.0));
    }

    #[test]
    fn borders_and_fills() {
        assert!(matches!(var("Type(\"x\")", "BorderLeftLine"), Val::Num(n) if n == -1.0));
        // the sides, colours, round corners of a paragraph border
        let t = run("TextBorderCreate(SingleBorder!;NoFill!;ParagraphBorder!) BorderLeftLine(ThickLine!) BorderCornerRadius(0.2\") TextBorderEnd(Save!) Type(\"x\")");
        assert_eq!(t, "[Para Border:L Thick,R Single,T Single,B Single;Round]x");
        let t = run("TextBorderCreate(DoubleBorder!;Fill30!;ParagraphBorder!) BorderColor(\"\";0;0;255) BorderFillColor(\"\";255;0;0) TextBorderEnd(Save!)");
        assert!(t.starts_with("[Para Border:Double,") && t.contains("Fill 30% "), "{t}");
        // edit the border where the cursor is; off
        assert_eq!(run("TextBorderCreate(SingleBorder!;NoFill!;ParagraphBorder!) TextBorderEnd(Save!) Type(\"x\") TextBorderEdit(ParagraphBorder!) TextBorderStyle(DashedBorder!) TextBorderFillStyle(Fill50!) TextBorderEnd(Save!)"), "[Para Border:Dashed;Fill 50%]x");
        assert_eq!(run("TextBorderCreate(SingleBorder!;NoFill!;ParagraphBorder!) TextBorderEnd(Cancel!) Type(\"x\")"), "x");
        // columns
        assert_eq!(run("TextBorderCreate(ColumnBorderBetween!;NoFill!;ColumnBorder!) TextBorderEnd(Save!)"), "[Col Border:Between;Single]");
        // the variables
        assert!(matches!(var("TextBorderCreate(SingleBorder!;NoFill!;PageBorder!) BorderTopLine(NoLine!)", "BorderTopLine"), Val::Num(n) if n == 127.0));
    }

    #[test]
    fn line_styles() {
        let mut w = wp();
        start(&mut w, "LineStyleCreate(\"Rail\") LineSegmentCreate(0) LineSegmentWidth(0.02\") LineSegmentSetUser(2) LineSegmentSetUserData(0.05\") LineSegmentSetUserData(0.025\") LineSegmentSetUserEnd LineSegmentEnd(Save!) LineStyleEnd(Save!) GraphicsLineCreate GraphicsLineStyle(\"Rail\") GraphicsLineEnd(Save!)");
        assert_eq!(w.ed_ref().doc.line_defs, vec![crate::linefill::LineDef { name: "Rail".into(), pattern: vec![60, 30], width: 24 }]);
        assert!(text(&w).starts_with("[HLine:Full,Baseline,Auto,0.02\",100%,"), "{}", text(&w));
        start(&mut w, "LineStyleEdit(\"Rail\") LineStyleName(\"Track\") LineStyleEnd(Save!)");
        assert_eq!(w.ed_ref().doc.line_defs[0].name, "Track");
        start(&mut w, "LineStyleDelete(\"Track\";CurrentDoc!)");
        assert!(w.ed_ref().doc.line_defs.is_empty());
    }

    #[test]
    fn text_colour_and_shade() {
        assert_eq!(run("TextColor(\"Red\";255;0;0) Type(\"r\") TextShade(50) Type(\"s\") TextColor(\"Black\";0;0;0) Type(\"b\")"), "[Color:100%,0%,0%]r[Color:100%,50%,50%]s[Color:Black]b");
        assert_eq!(run("TextColor(\"Blue\") Type(\"b\")"), "[Color:Blue]b");
    }

    #[test]
    fn drop_caps() {
        assert_eq!(run("Type(\"Drop cap here\") DropCapBegin DropCapCharacterSize(4) DropCapEnd(Save!) Type(\"x\")"), "[Drop Cap:4]Drop cap herex");
        assert_eq!(run("Type(\"Drop\") DropCapBegin DropCapHorizontalAdjustment(100) DropCapEnd(Save!) DropCapOff Type(\"x\")"), "Dropx");
        assert_eq!(run("Type(\"Drop\") DropCapBegin DropCapEnd(Cancel!)"), "Drop");
        // the options of 6.2: characters, part in the margin, text through the letter
        let mut w = wp();
        start(&mut w, "Type(\"Drop cap\") DropCapBegin DropCapCharacters(2) DropCapHorizontalAdjustment(25) DropCapNoWrap(Yes!) DropCapEnd(Save!)");
        let e = w.ed_ref();
        let k = crate::extras::drop_cap_of(&e.doc.els, e.cursor).unwrap().0;
        let o = crate::extras::drop_opt_at(&e.doc, k);
        assert_eq!((o.chars, o.pct, o.wrap), (2, 25, false));
        assert_eq!(run("Type(\"Drop\") DropCapBegin DropCapHorizontalAdjustment(100) DropCapEnd(Save!)"), "[Drop Cap:3,Margin]Drop");
        let mut w = wp();
        start(&mut w, "DropCapCharacters(99)");
        assert_eq!(crate::mac6_vm::last_error(&w).as_deref(), Some("Invalid parameter"));
    }

    #[test]
    fn overstrike() {
        assert_eq!(run("OverstrikeCreate(\"e`\") Type(\"x\")"), "[Ovrstk:e`]x");
    }

    #[test]
    fn watermarks() {
        let t = run("WatermarkA(Create!;AllPages!) Type(\"wm\") SubstructureExit Type(\"x\") WatermarkB(Create!;OddPages!) Type(\"b\") SubstructureExit Type(\"y\")");
        assert_eq!(t, "[Watermark A:Every page;wm][Watermark B:Odd pages;b]xy");
        assert_eq!(run("WatermarkA(Off!) Type(\"x\")"), "[Watermark A:Discontinue]x");
    }
}
