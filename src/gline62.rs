//! Graphics Lines in the 6.2 interface (Alt-F9, 2): the box "Create
//! Graphics Line" with the eight items of 6.2 (Line Orientation,
//! Horizontal and Vertical Position, Thickness, Length, Line Style, Color,
//! Spacing), "Select Graphics Line To Edit" and "Edit Graphics Line" with
//! Previous and Next (Home,PgUp / Home,PgDn), the two Spacing boxes, as
//! measured on the real 6.2.  What they set is the `[HLine]` / `[VLine]`
//! code (`gfx::GLine`).  The 5.1 interface keeps `Graphics: Horizontal
//! Line` (`gfxui.rs`).

use crate::doc::*;
use crate::gfx::{GLine, fmt_fine};
use crate::ibox62::{Act, Bt, Fld, IBox, It, K, St};
use crate::linefill::{PEN_NAMES, USER};
use crate::ui::{Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// A graphics line as the boxes show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Gl {
    pub l: GLine,
    /// the line edited (its element), or a new one
    pub target: Option<usize>,
    /// Thickness Auto: the thickness of the line style
    pub auto: bool,
    /// the document's own line styles
    pub defs: Vec<crate::linefill::LineDef>,
    /// the lengths of a line from margin to margin, across and down
    pub hlen: i32,
    pub vlen: i32,
}

impl Gl {
    fn natural(&self) -> i32 {
        crate::linefill::pen_natural_width(&self.defs, self.l.pen)
    }

    /// A new line of this direction, as 6.2 starts it: horizontal full
    /// width on the base line, vertical at the left margin the full page
    /// down, 0.125" from the margin.
    fn fresh(&mut self, vertical: bool) {
        let (pen, width) = (self.l.pen, self.l.width);
        self.l = GLine::new(vertical, if vertical { self.vlen } else { self.hlen });
        self.l.pen = pen;
        self.l.width = if self.auto { self.natural() } else { width };
        if vertical {
            self.l.space2 = Some(150);
        }
    }

    fn of(wp: &Wp, l: GLine, target: Option<usize>) -> Gl {
        let e = wp.ed_ref();
        let d = &e.doc;
        let fs = e.format_state_at(target.unwrap_or(e.cursor));
        let defs = d.line_defs.clone();
        let auto = l.width == crate::linefill::pen_natural_width(&defs, l.pen);
        Gl { l, target, auto, defs, hlen: d.init.page_width - fs.left - fs.right, vlen: d.init.page_height - d.init.top - d.init.bottom }
    }
}

// ------------------------------------------------------------ the items

const ORIENT: [&str; 2] = ["Horizontal", "Vertical"];
/// Horizontal Position: the choices of 6.2 and what each is in `GLine`
const H_OPTS: [&str; 5] = ["Set", "Left", "Right", "Centered", "Full"];
const H_OF: [u8; 5] = [4, 0, 1, 2, 3];
/// (of a vertical line; 6.2's Between Columns is not in this program)
const HV_OPTS: [&str; 4] = ["Set", "Left", "Right", "Centered"];
const HV_OF: [u8; 4] = [3, 0, 1, 2];
const V_OPTS: [&str; 2] = ["Set", "Baseline"];
const V_OF: [u8; 2] = [4, 0];
const VV_OPTS: [&str; 5] = ["Set", "Top", "Bottom", "Centered", "Full"];
const VV_OF: [u8; 5] = [4, 1, 3, 2, 0];

fn orient_opts(_: &Gl) -> Vec<&'static str> {
    ORIENT.to_vec()
}
fn orient_get(d: &Gl) -> usize {
    d.l.vertical as usize
}
fn orient_set(d: &mut Gl, _: &Wp, k: usize) {
    if (k == 1) != d.l.vertical {
        d.fresh(k == 1);
    }
}

fn hpos_opts(d: &Gl) -> Vec<&'static str> {
    if d.l.vertical { HV_OPTS.to_vec() } else { H_OPTS.to_vec() }
}
fn hpos_get(d: &Gl) -> usize {
    let of: &[u8] = if d.l.vertical { &HV_OF } else { &H_OF };
    of.iter().position(|&a| a == d.l.halign).unwrap_or(0)
}
fn hpos_set(d: &mut Gl, _: &Wp, k: usize) {
    let of: &[u8] = if d.l.vertical { &HV_OF } else { &H_OF };
    if let Some(&a) = of.get(k) {
        d.l.halign = a;
        // (Centered of the 6.2 interface: written to a 6.x file as such)
        d.l.centered = d.l.vertical && a == 2;
    }
}
fn x_get(d: &Gl, _: &Wp) -> String {
    fmt_inches(d.l.x)
}
fn measure(s: &str, lo: i32, hi: i32) -> Result<i32, String> {
    match parse_measure(s) {
        Some(v) if (lo..=hi).contains(&v) => Ok(v),
        Some(_) => Err(format!("From {} to {}", fmt_inches(lo), fmt_inches(hi))),
        None => Err(format!("Not a measure: {s}")),
    }
}
fn x_set(d: &mut Gl, _: &Wp, s: &str) -> Result<(), String> {
    d.l.x = measure(s, 0, 60_000)?;
    Ok(())
}
fn vpos_opts(d: &Gl) -> Vec<&'static str> {
    if d.l.vertical { VV_OPTS.to_vec() } else { V_OPTS.to_vec() }
}
fn vpos_get(d: &Gl) -> usize {
    let of: &[u8] = if d.l.vertical { &VV_OF } else { &V_OF };
    of.iter().position(|&a| a == d.l.valign).unwrap_or(0)
}
fn vpos_set(d: &mut Gl, _: &Wp, k: usize) {
    let of: &[u8] = if d.l.vertical { &VV_OF } else { &V_OF };
    if let Some(&a) = of.get(k) {
        d.l.valign = a;
    }
}
fn y_get(d: &Gl, _: &Wp) -> String {
    fmt_inches(d.l.y)
}
fn y_set(d: &mut Gl, _: &Wp, s: &str) -> Result<(), String> {
    d.l.y = measure(s, 0, 60_000)?;
    Ok(())
}
fn thick_opts(_: &Gl) -> Vec<&'static str> {
    vec!["Auto", "Set"]
}
fn thick_get(d: &Gl) -> usize {
    usize::from(!d.auto)
}
fn thick_set(d: &mut Gl, _: &Wp, k: usize) {
    d.auto = k == 0;
    if d.auto {
        d.l.width = d.natural();
    }
}
fn width_get(d: &Gl, _: &Wp) -> String {
    fmt_fine(d.l.width)
}
fn width_set(d: &mut Gl, _: &Wp, s: &str) -> Result<(), String> {
    d.l.width = measure(s, 1, 2400)?;
    Ok(())
}
/// a line from margin to margin (or the full page down): its length is
/// that of the page, not one of its own
fn full(d: &Gl) -> bool {
    if d.l.vertical { d.l.valign == 0 } else { d.l.halign == 3 }
}
fn len_get(d: &Gl, _: &Wp) -> String {
    let auto = if d.l.vertical { d.vlen } else { d.hlen };
    fmt_inches(if d.l.length > 0 && !full(d) { d.l.length } else { auto })
}
fn len_set(d: &mut Gl, _: &Wp, s: &str) -> Result<(), String> {
    d.l.length = measure(s, 1, 60_000)?;
    Ok(())
}

/// The line styles of the list: those built in (without None), then the
/// document's own.
fn styles(d: &Gl) -> Vec<u8> {
    (1..PEN_NAMES.len() as u8).chain((0..d.defs.len().min(200) as u8).map(|k| USER + k)).collect()
}
fn style_label(d: &Gl, s: u8) -> String {
    let n = crate::linefill::style_name(&d.defs, s);
    if s < USER { format!("{n} Line") } else { n }
}
fn style_value(d: &Gl, _: &Wp) -> String {
    style_label(d, d.l.pen.style)
}
fn style_list(_: &mut Wp, st: &St<Gl>) -> Act {
    let d = st.borrow();
    let all = styles(&d);
    let names: Vec<String> = all.iter().map(|&s| style_label(&d, s)).collect();
    let at = all.iter().position(|&s| s == d.l.pen.style).unwrap_or(0);
    drop(d);
    let s = st.clone();
    Act::Push(crate::linefill_ui::list_screen(
        "Line Styles",
        names,
        at,
        Rc::new(move |_, k| {
            let mut d = s.borrow_mut();
            if let Some(&style) = all.get(k) {
                d.l.pen.style = style;
                // (Thickness Auto: the new style's own)
                if d.auto {
                    d.l.width = d.natural();
                }
            }
        }),
    ))
}

fn own_color(d: &Gl) -> bool {
    d.l.pen.color.is_some()
}
fn use_style_color(_: &mut Wp, st: &St<Gl>) -> Act {
    st.borrow_mut().l.pen.color = None;
    Act::Keep
}
fn choose_color(_: &mut Wp, st: &St<Gl>) -> Act {
    let cur = st.borrow().l.pen.color;
    let s = st.clone();
    Act::Push(crate::tables::fillsel62::color_box("Color Selection", cur, (0, 0, 0), Rc::new(move |_, c| s.borrow_mut().l.pen.color = c.or(Some((0, 0, 0))))))
}
fn color_value(d: &Gl, _: &Wp) -> String {
    match d.l.pen.color {
        Some(c) => crate::tables::fillsel62::color_label(Some(c), "Black"),
        None => String::new(),
    }
}
fn spacing_value(d: &Gl, _: &Wp) -> String {
    if d.l.vertical { fmt_fine(d.l.margin_gap()) } else { format!("{}, {}", fmt_fine(d.l.space.max(0)), fmt_fine(d.l.below())) }
}
fn spacing(wp: &mut Wp, st: &St<Gl>) -> Act {
    Act::Push(spacing_box(wp, st.clone()))
}

/// The line into the document: a new one at the cursor, an edited one in
/// its place.
fn put(wp: &mut Wp, d: &Gl) -> Option<usize> {
    let code = Code::GLine(d.l.clone());
    let e = wp.ed();
    let at = match d.target {
        Some(idx) if matches!(e.doc.els.get(idx), Some(El::Code(Code::GLine(_)))) => {
            if matches!(&e.doc.els[idx], El::Code(Code::GLine(l)) if *l == d.l) {
                return Some(idx);
            }
            // (the line changed in its place: one step of Undo)
            replace_code(e, idx, code);
            idx
        }
        _ => {
            e.insert_code(code);
            e.cursor.saturating_sub(1)
        }
    };
    wp.after_edit();
    Some(at)
}

/// Code `idx` of the text replaced by `code` as one step of Undo (the
/// cursor where it was).
pub(crate) fn replace_code(e: &mut crate::editor::Editor, idx: usize, code: Code) {
    if idx >= e.doc.els.len() {
        return;
    }
    e.snapshot();
    e.doc.els[idx] = El::Code(code);
    e.dirty();
}

fn line_ok(wp: &mut Wp, st: &St<Gl>) -> Act {
    let d = st.borrow().clone();
    put(wp, &d);
    Act::Close
}

/// The graphics lines of the document: their elements, in order.
fn all_lines(wp: &Wp) -> Vec<usize> {
    let els = &wp.ed_ref().doc.els;
    (0..els.len()).filter(|&i| matches!(els[i], El::Code(Code::GLine(_)))).collect()
}

/// Previous / Next of Edit Graphics Line: what was changed kept, the line
/// before or after this one.
fn go(wp: &mut Wp, st: &St<Gl>, fwd: bool) -> Act {
    let d = st.borrow().clone();
    let Some(at) = put(wp, &d) else { return Act::Keep };
    let lines = all_lines(wp);
    let next = if fwd { lines.iter().copied().find(|&i| i > at) } else { lines.iter().copied().rev().find(|&i| i < at) };
    match next {
        Some(i) => Act::Replace(line_box(wp, Some(i))),
        None => {
            wp.flash("ERROR: Graphics line not found");
            // (what was changed is in the document now: Cancel keeps it)
            *st.borrow_mut() = Gl { target: Some(at), ..d };
            Act::Keep
        }
    }
}
fn prev(wp: &mut Wp, st: &St<Gl>) -> Act {
    go(wp, st, false)
}
fn next(wp: &mut Wp, st: &St<Gl>) -> Act {
    go(wp, st, true)
}

// ------------------------------------------------------------ the boxes

/// Create Graphics Line (`target` None) or Edit Graphics Line.
pub fn line_box(wp: &Wp, target: Option<usize>) -> Box<dyn Screen> {
    let l = match target.and_then(|i| wp.ed_ref().doc.els.get(i)) {
        Some(El::Code(Code::GLine(l))) => l.clone(),
        _ => GLine::new(false, 0),
    };
    let mut d = Gl::of(wp, l, target);
    if target.is_none() {
        // (a new line: horizontal, as 6.2 starts it)
        d.auto = true;
        d.fresh(false);
    }
    let st = Rc::new(RefCell::new(d));
    let items = vec![
        It::new('1', "Line ~Orientation", K::Drop { opts: orient_opts, get: orient_get, set: orient_set, w: 15, field: None }, 2, 4, 28),
        It::new('2', "~Horizontal Position", K::Drop { opts: hpos_opts, get: hpos_get, set: hpos_set, w: 15, field: Some(Fld { on: &[0], get: x_get, set: x_set, col: 48 }) }, 4, 4, 28),
        It::new('3', "~Vertical Position", K::Drop { opts: vpos_opts, get: vpos_get, set: vpos_set, w: 15, field: Some(Fld { on: &[0], get: y_get, set: y_set, col: 48 }) }, 5, 4, 28),
        It::new('4', "~Thickness", K::Drop { opts: thick_opts, get: thick_get, set: thick_set, w: 15, field: Some(Fld { on: &[1], get: width_get, set: width_set, col: 48 }) }, 7, 4, 28),
        It::new('5', "~Length:", K::Num { get: len_get, set: len_set, spin: None, w: 10 }, 9, 4, 28).off_when(full),
        It::new('6', "Line St~yle...", K::Do { act: style_list, value: Some(style_value) }, 11, 4, 28),
        It::new('7', "~Color", K::Group(vec![7, 8]), 13, 4, 0),
        It::new('\0', "~Use Line Style Color", K::Radio { get: |d| !own_color(d), act: use_style_color, value: None }, 14, 7, 0),
        It::new('\0', "~Choose Color...", K::Radio { get: own_color, act: choose_color, value: Some(color_value) }, 15, 7, 31),
        It::new('8', "~Spacing...", K::Do { act: spacing, value: Some(spacing_value) }, 17, 4, 28),
    ];
    let btns = if target.is_some() {
        vec![
            Bt { label: "Previous", keyname: "Home,PgUp", act: Some(prev as fn(&mut Wp, &St<Gl>) -> Act), col: Some(2) },
            Bt { label: "Next", keyname: "Home,PgDn", act: Some(next as fn(&mut Wp, &St<Gl>) -> Act), col: Some(24) },
        ]
    } else {
        vec![]
    };
    let title = if target.is_some() { "Edit Graphics Line" } else { "Create Graphics Line" };
    let mut b = IBox::new(title, 70, 21, st, items, btns, line_ok).compared();
    b.bias = -1;
    b.subs = vec!['6', '8'];
    Box::new(b)
}

fn above_get(d: &Gl, _: &Wp) -> String {
    fmt_fine(d.l.space.max(0))
}
fn above_set(d: &mut Gl, _: &Wp, s: &str) -> Result<(), String> {
    let below = d.l.below();
    d.l.space = measure(s, 0, 6000)?;
    d.l.space2 = (below != d.l.space).then_some(below);
    Ok(())
}
fn below_get(d: &Gl, _: &Wp) -> String {
    fmt_fine(d.l.below())
}
fn below_set(d: &mut Gl, _: &Wp, s: &str) -> Result<(), String> {
    let b = measure(s, 0, 6000)?;
    d.l.space2 = (b != d.l.space.max(0)).then_some(b);
    Ok(())
}
fn gap_get(d: &Gl, _: &Wp) -> String {
    fmt_fine(d.l.margin_gap())
}
fn gap_set(d: &mut Gl, _: &Wp, s: &str) -> Result<(), String> {
    d.l.space2 = Some(measure(s, 0, 6000)?);
    Ok(())
}

/// Spacing... of the line box: above and below a horizontal line, the
/// distance of a vertical one from the margin.
fn spacing_box(wp: &Wp, st: St<Gl>) -> Box<dyn Screen> {
    if st.borrow().l.vertical {
        let items = vec![It::new('\0', "~Spacing:", K::Num { get: gap_get, set: gap_set, spin: None, w: 10 }, 2, 0, 22)];
        // (6.2: the measure typed at once)
        let mut b = IBox::new("Vertical Graphics Line Spacing", 36, 6, st, items, vec![], |_, _| Act::Close).compared().typing_at_once(wp, 0);
        b.bias = -3;
        return Box::new(b);
    }
    let items = vec![
        It::new('1', "Space ~Above Line:", K::Num { get: above_get, set: above_set, spin: None, w: 10 }, 2, 2, 24),
        It::new('2', "Space ~Below Line:", K::Num { get: below_get, set: below_set, spin: None, w: 10 }, 4, 2, 24),
    ];
    Box::new(IBox::new("Horizontal Graphics Line Spacing", 45, 8, st, items, vec![], |_, _| Act::Close).compared())
}

// ------------------------------------------------- Select Graphics Line To Edit

#[derive(Clone, Debug, PartialEq)]
pub struct Sel {
    /// 0 the line of that number, 1 the next one, 2 the one before
    which: usize,
    n: usize,
}

fn sel_n_get(d: &Sel, _: &Wp) -> String {
    d.n.to_string()
}
fn sel_n_set(d: &mut Sel, _: &Wp, s: &str) -> Result<(), String> {
    match s.trim().parse::<usize>() {
        Ok(n) if n >= 1 => {
            d.n = n;
            Ok(())
        }
        _ => Err("A graphics line number is 1 or more".into()),
    }
}

fn edit_line(wp: &mut Wp, st: &St<Sel>) -> Act {
    let d = st.borrow().clone();
    let lines = all_lines(wp);
    let cur = wp.ed_ref().cursor;
    let found = match d.which {
        0 => lines.get(d.n.saturating_sub(1)).copied(),
        1 => lines.iter().copied().find(|&i| i >= cur),
        _ => lines.iter().copied().rev().find(|&i| i < cur),
    };
    match found {
        Some(i) => Act::Replace(line_box(wp, Some(i))),
        None => {
            wp.flash("ERROR: Graphics line not found");
            Act::Keep
        }
    }
}

/// Select Graphics Line To Edit (Graphics Lines, Edit...): the line of a
/// number (the one before the cursor to start with), the next or the
/// previous one; Edit Line opens it.
pub fn select_box(wp: &Wp) -> Box<dyn Screen> {
    let cur = wp.ed_ref().cursor;
    let n = all_lines(wp).iter().filter(|&&i| i < cur).count().max(1);
    let st = Rc::new(RefCell::new(Sel { which: 0, n }));
    let items = vec![
        It::new('1', "Graphics Line ~Number:", K::Num { get: sel_n_get, set: sel_n_set, spin: None, w: 6 }, 2, 2, 32).radio(|d| d.which == 0, |d| d.which = 0),
        It::new('2', "Ne~xt Graphics Line", K::Do { act: |_, _| Act::Keep, value: None }, 4, 2, 0).radio(|d| d.which == 1, |d| d.which = 1),
        It::new('3', "~Previous Graphics Line", K::Do { act: |_, _| Act::Keep, value: None }, 6, 2, 0).radio(|d| d.which == 2, |d| d.which = 2),
    ];
    let btns = vec![Bt::right("~Edit Line", Some(edit_line as fn(&mut Wp, &St<Sel>) -> Act)), Bt::right("Cancel", Some(crate::ibox62::cancel_btn::<Sel> as fn(&mut Wp, &St<Sel>) -> Act))];
    let b = IBox::new("Select Graphics Line To Edit", 45, 10, st, items, vec![], edit_line).compared().with_buttons(btns).focus_button(0);
    Box::new(b)
}
