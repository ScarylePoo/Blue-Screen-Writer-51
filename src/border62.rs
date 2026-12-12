//! The borders of the 6.2 interface (Graphics, Borders: Alt-F9, 3; Line
//! Format, Paragraph Borders; Page Format, Page Borders; Text Columns,
//! Column Borders) as measured on the real 6.2: the box "Create (Edit)
//! Paragraph / Page / Column Border" (1 Border Style, 2 Fill Style,
//! 3 Customize, Off), "Customize ... Border" with the lines and spacing
//! of each side, and the boxes it opens (Border Line Styles, Border Line
//! Color, Border Spacing, Shadow, Border Corners, Fill Style and Color),
//! the lists Border Styles and Line Styles, and Create / Edit Border
//! Style (the document's own border styles).
//!
//! What they set are the codes of borders.rs (`[Para Border]`,
//! `[Pg Border]`, `[Col Border]`: `fmt::Border` holding a
//! `linefill::Deco`).  The 5.1 interface keeps its screens (borders.rs).
//! What this program does not have is dim: the line between the
//! paragraphs of a border (Separator of a paragraph border), Graphics
//! Mode, the Personal and Shared libraries, Copy, Save, Retrieve and
//! Options of the lists.  As in 6.2, Corners is dim for paragraph and
//! column borders.

use crate::dlg;
use crate::doc::*;
use crate::gfx::fmt_fine;
use crate::fmt::{Border, ColBorder, ColSides};
use crate::grid::Grid;
use crate::ibox62::{Act, Bt, IBox, It, K, St};
use crate::keys::{Func, Input};
use crate::linefill::{Deco, Fill, FillKind, LineDef, Pen, Shadow, USER};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// What a border box is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Para,
    Page,
    Col,
    /// a border style of the document's own (Create / Edit Border Style)
    Style,
}

/// A border as the boxes show it.
#[derive(Clone, Debug)]
pub struct Bd {
    pub kind: Kind,
    /// lines, fill, spacing, corners, shadow (of a column border: the
    /// lines around the columns)
    pub d: Deco,
    /// the line between text columns (column borders only)
    pub sep: Pen,
    /// Automatic Spacing: no spacing of its own
    pub auto: bool,
    /// a border is in force where the cursor is (Edit, not Create)
    pub exists: bool,
    /// (a border style) its name, and the style edited
    pub name: String,
    pub style_at: Option<usize>,
    /// the border style it was based on (Based on Border Style), as the
    /// box shows it after the border is changed in Customize; of a style
    /// of the library edited (Edit Border Style), its name
    pub based: Option<String>,
    /// (a column border) the code the box opened with: what the box
    /// cannot show of it (the lines of each side between the columns,
    /// where the lines go when there are none) is written back from it
    pub col0: Option<ColBorder>,
    /// (a column border made in the Columns box) at the cursor, with the
    /// column definition that follows, not at the start of the paragraph
    pub here: bool,
}

const SINGLE: Pen = Pen::of(crate::linefill::SINGLE);

/// (what a box closed from outside compares, `IBox::compared`): the
/// border and the name; not what the boxes only show (Based on).
impl PartialEq for Bd {
    fn eq(&self, o: &Bd) -> bool {
        self.same(o) && self.name == o.name && self.style_at == o.style_at
    }
}

impl Bd {
    fn new(kind: Kind, d: Deco) -> Bd {
        let auto = d.inside == [0; 4] && d.outside == [0; 4];
        Bd { kind, d, sep: Pen::OFF, auto, exists: false, name: String::new(), style_at: None, based: None, col0: None, here: false }
    }

    /// The border in force where the cursor is (a new one: single lines).
    pub fn at_cursor(wp: &Wp, kind: Kind) -> Bd {
        match kind {
            Kind::Col => {
                let e = wp.ed_ref();
                let cb = crate::borders::col_border_at(&e.doc, &e.doc.els, e.cursor);
                let c = cb.unwrap_or_default();
                let mut b = Bd::new(kind, c.b.deco());
                // (no line at all: none between the columns either)
                let first = b.d.sides.iter().copied().find(|p| !p.is_none()).unwrap_or(Pen::OFF);
                b.col0 = cb;
                match c.sides {
                    ColSides::Between => {
                        b.sep = first;
                        b.d.sides = [Pen::OFF; 4];
                    }
                    ColSides::Outside => b.sep = Pen::OFF,
                    ColSides::All => b.sep = first,
                }
                b.exists = cb.is_some();
                b
            }
            _ => {
                let cur = crate::borders::current_at(wp, kind == Kind::Page);
                let mut b = Bd::new(kind, cur.unwrap_or_default().deco());
                b.exists = cur.is_some();
                b
            }
        }
    }

    /// The border as it goes into the document (spacing none when
    /// automatic).
    fn deco(&self) -> Deco {
        let mut d = self.d;
        if self.auto {
            d.inside = [0; 4];
            d.outside = [0; 4];
        }
        d
    }

    fn outer(&self) -> bool {
        self.d.sides.iter().any(|p| !p.is_none())
    }

    /// The column border (None: no lines and no fill).  What the box
    /// does not show is taken from the code it opened with: the lines of
    /// each side of a border between the columns (while the line between
    /// them is still the one shown), where the lines go of a border that
    /// has none (a fill alone).
    fn col(&self) -> Option<ColBorder> {
        let d = self.deco();
        let was = self.col0;
        match (self.outer(), !self.sep.is_none()) {
            (false, false) if d.fill.is_none() => None,
            (false, false) => Some(ColBorder { b: Border::from_deco(d), sides: was.map_or(ColSides::Outside, |c| c.sides) }),
            (false, true) => {
                let sides = match was.filter(|c| c.sides == ColSides::Between).map(|c| c.b.deco().sides) {
                    Some(s) if s.iter().copied().find(|p| !p.is_none()) == Some(self.sep) => s,
                    _ => [self.sep; 4],
                };
                Some(ColBorder { b: Border::from_deco(Deco { sides, ..d }), sides: ColSides::Between })
            }
            (true, false) => Some(ColBorder { b: Border::from_deco(d), sides: ColSides::Outside }),
            (true, true) => Some(ColBorder { b: Border::from_deco(d), sides: ColSides::All }),
        }
    }

    /// The same border as `o` (what the boxes show and set of it)?
    fn same(&self, o: &Bd) -> bool {
        self.kind == o.kind && self.d == o.d && self.sep == o.sep && self.auto == o.auto
    }

    /// Into the document, where the cursor is (the paragraph, the page,
    /// the columns).  A border in force there left as it was changes
    /// nothing (the code stays exactly as it is, the document unchanged).
    fn put(&self, wp: &mut Wp) {
        if self.kind != Kind::Style && self.exists && self.same(&Bd::at_cursor(wp, self.kind)) {
            return;
        }
        match self.kind {
            Kind::Para | Kind::Page => {
                let b = Some(Border::from_deco(crate::linefill::settled(&wp.ed_ref().doc, self.deco()))).filter(|b| !b.is_empty());
                if self.kind == Kind::Page { crate::borders::set_page(wp.ed(), b) } else { crate::borders::set_para(wp.ed(), b) }
            }
            Kind::Col => {
                let doc = &wp.ed_ref().doc;
                let c = self.col().map(|c| ColBorder { b: Border::from_deco(crate::linefill::settled(doc, c.b.deco())), ..c });
                crate::borders::set_col_at(wp.ed(), c, self.here)
            }
            Kind::Style => return,
        }
        wp.after_edit();
    }
}

// ------------------------------------------------------------ names

/// A line style as the boxes name it: `Single Line`, `[None]`, the name
/// of one of the document's own.
pub fn pen_label(defs: &[LineDef], p: Pen) -> String {
    if p.is_none() {
        return "[None]".into();
    }
    let n = crate::linefill::style_name(defs, p.style);
    if p.style < USER { format!("{n} Line") } else { n }
}

/// A fill as the boxes name it: `[None]`, `10% Shaded Fill`, a pattern,
/// a fill style of the document's own.
pub fn fill_label(doc: &Document, f: Fill) -> String {
    if f.is_none() {
        return "[None]".into();
    }
    if let Some(n) = crate::linefill::fill_style_name(doc, &f) {
        return n;
    }
    match f.kind {
        FillKind::Shade if f.fg.is_none() && f.bg.is_none() => format!("{}% Shaded Fill", f.pct),
        FillKind::Pattern(k) if f.fg.is_none() && f.bg.is_none() => crate::linefill::PATTERN_NAMES.get(k as usize).map_or_else(|| crate::linefill::fill_name(f), |s| s.to_string()),
        _ => crate::linefill::fill_name(f),
    }
}

/// The name of a border as the box shows it.
fn style_label(doc: &Document, b: &Bd) -> String {
    if b.kind == Kind::Col && b.d.fill.is_none() && b.d.radius == 0 && b.d.shadow.dir == 0 && b.sep == SINGLE {
        if !b.outer() {
            return "Column Border (Between Only)".into();
        }
        if b.d.sides == [SINGLE; 4] {
            return "Column Border (All)".into();
        }
    }
    if b.kind == Kind::Col && !b.outer() {
        return if b.sep.is_none() { "[None]".into() } else { format!("{} (Between Only)", pen_label(&doc.line_defs, b.sep)) };
    }
    let d = b.deco();
    if !b.outer() {
        return if d.inside == [0; 4] && d.outside == [0; 4] { "[None]".into() } else { "Spacing Only (No Lines)".into() };
    }
    // (the style of the document's own it uses, while it still looks so)
    if let Some(k) = crate::linefill::deco_def_of(doc, &crate::linefill::settled(doc, d)) {
        return doc.deco_defs[k].0.clone();
    }
    match crate::linefill::preset_name(&d) {
        Some(n) => format!("{n} Border"),
        None => "Customized Border".into(),
    }
}

const SHADOW_NAMES: [&str; 5] = ["None", "Lower Right", "Lower Left", "Upper Right", "Upper Left"];
/// The shadows in the order of 6.2's box, as `Shadow::dir`.
const SHADOW_DIRS: [u8; 5] = [0, 4, 2, 3, 1];

fn title_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Para => "Paragraph",
        Kind::Page => "Page",
        Kind::Col => "Column",
        Kind::Style => "",
    }
}

// ------------------------------------------- Create / Edit ... Border

fn style_value(b: &Bd, wp: &Wp) -> String {
    style_label(&wp.ed_ref().doc, b)
}
fn based_value(b: &Bd, wp: &Wp) -> String {
    b.based.clone().unwrap_or_else(|| style_label(&wp.ed_ref().doc, b))
}
fn fill_value(b: &Bd, wp: &Wp) -> String {
    fill_label(&wp.ed_ref().doc, b.d.fill)
}
fn style_list(wp: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(border_styles_list(wp, Some(st.clone())))
}
fn fill_list(wp: &mut Wp, st: &St<Bd>) -> Act {
    let cur = Some(st.borrow().d.fill).filter(|f| !f.is_none());
    let s = st.clone();
    Act::Push(crate::tables::fillsel62::fill_styles_box(wp, cur, Some(Rc::new(move |_, f: Option<Fill>| s.borrow_mut().d.fill = f.unwrap_or_default()))))
}
fn customize(wp: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(customize_box(wp, st.clone()))
}
fn border_ok(wp: &mut Wp, st: &St<Bd>) -> Act {
    let b = st.borrow().clone();
    b.put(wp);
    Act::Close
}
fn border_off(wp: &mut Wp, st: &St<Bd>) -> Act {
    let kind = st.borrow().kind;
    match kind {
        Kind::Para => crate::borders::set_para(wp.ed(), None),
        Kind::Page => crate::borders::set_page(wp.ed(), None),
        Kind::Col => crate::borders::set_col(wp.ed(), None),
        Kind::Style => return Act::Close,
    }
    wp.after_edit();
    Act::Close
}

/// Create Paragraph Border (Edit ... where one is in force), Create Page
/// Border, Create Column Border: 1 Border Style, 2 Fill Style,
/// 3 Customize; Off takes the border away, OK puts it in.
pub fn border_box(wp: &Wp, kind: Kind) -> Box<dyn Screen> {
    border_box_in(wp, kind, false)
}

/// The Column Border box over the Columns box (`here`: the border goes
/// where the column definition goes, at the cursor).
pub fn col_box_in_columns(wp: &Wp) -> Box<dyn Screen> {
    border_box_in(wp, Kind::Col, true)
}

fn border_box_in(wp: &Wp, kind: Kind, here: bool) -> Box<dyn Screen> {
    let mut b = Bd::at_cursor(wp, kind);
    b.here = here;
    let title = format!("{} {} Border", if b.exists { "Edit" } else { "Create" }, title_of(kind));
    let st = Rc::new(RefCell::new(b));
    let items = vec![
        It::new('1', "~Border Style...", K::Do { act: style_list, value: Some(style_value) }, 2, 2, 22),
        It::new('2', "~Fill Style...", K::Do { act: fill_list, value: Some(fill_value) }, 4, 2, 22),
        It::new('3', "~Customize...", K::Do { act: customize, value: None }, 6, 2, 22),
    ];
    let btns = vec![Bt::at("~Off", 3, Some(border_off as fn(&mut Wp, &St<Bd>) -> Act))];
    let mut x = IBox::new(&title, 54, 10, st, items, btns, border_ok).compared();
    x.bias = -1;
    x.ok_at = 1;
    x.subs = vec!['1', '2', '3'];
    Box::new(x)
}

// ------------------------------------------------------------ Customize

fn color_value(b: &Bd, _: &Wp) -> String {
    let c = b.d.sides[0].color;
    if b.d.sides.iter().chain(std::iter::once(&b.sep)).all(|p| p.color.is_none()) {
        return "From Line Styles".into();
    }
    if b.d.sides.iter().all(|p| p.color == c) { crate::tables::fillsel62::color_label(c, "Black") } else { "Each Line Its Own".into() }
}
fn shadow_value(b: &Bd, _: &Wp) -> String {
    SHADOW_NAMES[(b.d.shadow.dir as usize).min(4)].into()
}
fn corners_value(b: &Bd, _: &Wp) -> String {
    if b.d.radius > 0 { "Rounded".into() } else { "Square".into() }
}
fn name_get(b: &Bd, _: &Wp) -> String {
    b.name.clone()
}
fn name_set(b: &mut Bd, _: &Wp, s: &str) -> Result<(), String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("A border style needs a name".into());
    }
    b.name = s.to_string();
    Ok(())
}
fn no_corners(b: &Bd) -> bool {
    matches!(b.kind, Kind::Para | Kind::Col)
}
fn lines(wp: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(lines_box(wp, st.clone()))
}
fn color(_: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(color_box(st.clone()))
}
fn spacing(_: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(spacing_box(st.clone()))
}
fn shadow(_: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(shadow_box(st.clone()))
}
fn corners(_: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(corners_box(st.clone()))
}
fn fill(_: &mut Wp, st: &St<Bd>) -> Act {
    Act::Push(fill_box(st.clone()))
}
fn close(_: &mut Wp, _: &St<Bd>) -> Act {
    Act::Close
}

/// The lines and the spacing of each side, under the items of Customize.
fn table(b: &Bd, wp: &Wp, g: &mut Grid, x: usize, y: usize) {
    let defs = &wp.ed_ref().doc.line_defs;
    let rows: &[&str] = if b.kind == Kind::Page { &["Left", "Right", "Top", "Bottom"] } else { &["Left", "Right", "Top", "Bottom", "Separator"] };
    let d = b.deco();
    for (k, name) in rows.iter().enumerate() {
        let r = y + 13 + k;
        if r >= g.rows {
            break;
        }
        g.text(x + 4, r, name, dlg::BOX);
        let pen = if k < 4 { b.d.sides[k] } else { b.sep };
        g.text(x + 15, r, &pen_label(defs, pen), dlg::MN);
        if k < 4 && !b.auto {
            g.text(x + 41, r, &fmt_fine(d.outside[k]), dlg::MN);
            g.text(x + 52, r, &fmt_fine(d.inside[k]), dlg::MN);
        }
    }
    if b.auto && y + 15 < g.rows {
        g.text(x + 41, y + 15, "Automatic Spacing", dlg::BOX);
    }
}

/// The message of 6.2 for a name another style has already.
pub const NAME_TAKEN: &str = "Style name already exists";

fn style_ok(wp: &mut Wp, st: &St<Bd>) -> Act {
    let b = st.borrow().clone();
    let name = b.name.trim().to_string();
    if name.is_empty() {
        wp.flash("ERROR: A border style needs a name");
        return Act::Keep;
    }
    let defs = &wp.ed_ref().doc.deco_defs;
    let clash = defs.iter().position(|x| x.0.eq_ignore_ascii_case(&name));
    // (another style of that name: refused, as 6.2 does; a style of the
    // library edited under its own name becomes the document's own)
    let refused = match (b.style_at.filter(|&k| k < defs.len()), &b.based) {
        (Some(k), _) => clash.is_some_and(|j| j != k),
        (None, Some(lib)) => clash.is_some() && !name.eq_ignore_ascii_case(lib),
        (None, None) => clash.is_some(),
    };
    if refused {
        wp.flash(NAME_TAKEN);
        return Act::Keep;
    }
    let d = b.deco();
    if let Some(old) = b.style_at.and_then(|k| wp.ed_ref().doc.deco_defs.get(k)).map(|x| x.0.clone()) {
        // (renamed: the style keeps its place under its new name, the
        // borders that use it follow)
        if old != name {
            defs_event(wp, crate::linefill::DefEvent::DecoRenamed { old, new: name.clone() });
        }
    }
    let ev = crate::linefill::deco_set_event(&wp.ed_ref().doc, &name, d);
    defs_event(wp, ev);
    Act::Close
}

/// The editors that hold the document in front: the one in front, then
/// the texts the sub-editors below it keep aside, down to the document's
/// own text (a footnote's editor holds the note, the document's text
/// waits below it).  Not past a sub-editor that is no part of the
/// document (Setup's Initial Codes, the macro editor, an envelope).
pub fn chain_mut(wp: &mut Wp) -> Vec<&mut crate::editor::Editor> {
    let cur = wp.cur;
    let Wp { docs, screens, .. } = wp;
    let mut out: Vec<&mut crate::editor::Editor> = docs.get_mut(cur).into_iter().collect();
    for s in screens.iter_mut().rev() {
        if let Some(se) = s.sub_edit_mut() {
            if se.is_apart() {
                break;
            }
            out.extend(se.saved_editor_mut());
        }
    }
    out
}

/// The same, to look at.
pub fn chain(wp: &Wp) -> Vec<&crate::editor::Editor> {
    let mut out: Vec<&crate::editor::Editor> = wp.docs.get(wp.cur).into_iter().collect();
    for s in wp.screens.iter().rev() {
        if let Some(se) = s.sub_edit() {
            if se.is_apart() {
                break;
            }
            out.extend(se.saved_editor());
        }
    }
    out
}

/// Do `f` to every text of the document in front (`chain_mut`): a
/// change of its styles reaches the document's text and Initial Codes
/// from inside a note, and the other way round.
pub fn each_doc(wp: &mut Wp, mut f: impl FnMut(&mut Document)) {
    for e in chain_mut(wp) {
        f(&mut e.doc);
        e.dirty();
    }
}

/// Is border style `name` used anywhere in the document in front (all
/// its texts, also from inside a note)?
pub fn deco_used(wp: &Wp, name: &str) -> bool {
    chain(wp).iter().any(|e| crate::linefill::deco_def_used(&e.doc, name))
}

/// Is line style `style` used anywhere in the document in front?
pub fn line_used(wp: &Wp, style: u8) -> bool {
    chain(wp).iter().any(|e| crate::linefill::line_def_used(&e.doc, style))
}

/// What a list of styles says when Delete is chosen on a style the
/// document uses (the Line Styles and Border Styles lists of a border
/// box have Delete dim then).
pub const STYLE_IN_USE: &str = "ERROR: Style in use — it cannot be deleted";

/// What the status line says when Undo lost its steps.
pub const HISTORY_CLEARED: &str = "Undo history cleared";

thread_local! {
    /// How often the steps of Undo were dropped by a change of the
    /// styles (a Format box that is cancelled keeps them only if not).
    pub(crate) static CLEARS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Drop Undo and Redo in every text of the document in front; after a
/// line style was deleted (`line`) also Undelete, and a block kept aside
/// and the clipboard are made to read as before.  The status line says
/// so once, when there was something to drop.
pub fn clear_history(wp: &mut Wp, line: Option<usize>) {
    CLEARS.with(|c| c.set(c.get() + 1));
    let mut had = false;
    for e in chain_mut(wp) {
        had |= e.undo_save().has_steps();
        e.undo_restore(Default::default());
        if line.is_some() {
            had |= !e.undelete.is_empty();
            e.undelete.clear();
        }
    }
    if let Some(k) = line {
        // (only what came from this document)
        let key = wp.ed_ref().doc.key.get();
        crate::carry::line_deleted(wp, key, k);
    }
    if had {
        wp.flash(HISTORY_CLEARED);
    }
}

/// A change of the document's own styles (border styles, line styles):
/// it is not a step of Undo, as in 6.2, and it stays when a box it was
/// made from is cancelled (as in 6.2: `fmtbox62` keeps it); the document
/// counts as changed.  It is made in every text of the document
/// (`chain_mut`).  When it changed codes (borders that use a style),
/// the steps of Undo are dropped; a line style deleted always drops
/// them (and Undelete): none of them may bring back codes that do not
/// fit the styles as they are now.
pub fn defs_event(wp: &mut Wp, ev: crate::linefill::DefEvent) {
    crate::linefill::log_event(ev.clone());
    let mut changed = false;
    for e in chain_mut(wp) {
        let before = (e.doc.els.clone(), e.doc.initial_codes.clone(), e.doc.styles.clone());
        crate::linefill::apply_event(&mut e.doc, &ev, false);
        changed |= e.doc.els != before.0 || e.doc.initial_codes != before.1 || e.doc.styles != before.2;
        e.dirty();
    }
    match ev {
        crate::linefill::DefEvent::LineDeleted(k) => clear_history(wp, Some(k)),
        _ if changed => clear_history(wp, None),
        _ => {}
    }
    wp.after_edit();
}

/// Customize ... Border over a border box (Close hands the border back
/// to it), or Create / Edit Border Style (`Kind::Style`: OK keeps the
/// style among the document's own).
pub fn customize_box(wp: &Wp, st: St<Bd>) -> Box<dyn Screen> {
    let kind = st.borrow().kind;
    // (what it is based on stays named while it is changed here)
    {
        let mut b = st.borrow_mut();
        if b.based.is_none() && kind != Kind::Style {
            b.based = Some(style_label(&wp.ed_ref().doc, &b));
        }
    }
    let style = kind == Kind::Style;
    let mut items = vec![
        if style {
            It::new('1', "Border Style ~Name:", K::Num { get: name_get, set: name_set, spin: None, w: 30 }, 2, 4, 28).max(30)
        } else {
            It::new('1', "Based on Border St~yle...", K::Do { act: style_list, value: Some(based_value) }, 2, 4, 35)
        },
        It::new('2', "~Lines...", K::Do { act: lines, value: None }, 5, 4, 20),
        It::new('3', "C~olor...", K::Do { act: color, value: Some(color_value) }, 6, 4, 20),
        It::new('4', "~Spacing...", K::Do { act: spacing, value: None }, 7, 4, 20),
        It::new('5', "S~hadow...", K::Do { act: shadow, value: Some(shadow_value) }, 8, 4, 20),
        It::new('6', "~Corners...", K::Do { act: corners, value: Some(corners_value) }, 9, 4, 20).off_when(no_corners),
    ];
    if !style {
        items.push(It::new('7', "~Fill...", K::Do { act: fill, value: Some(fill_value) }, 10, 4, 20));
    }
    let h = if kind == Kind::Page { 20 } else { 21 };
    let title = match kind {
        Kind::Style => (if st.borrow().style_at.is_some() { "Edit Border Style" } else { "Create Border Style" }).to_string(),
        _ => format!("Customize {} Border", title_of(kind)),
    };
    let ok: fn(&mut Wp, &St<Bd>) -> Act = if style { style_ok } else { close };
    let mut b = IBox::new(&title, 68, h, st, items, vec![Bt::at("~Graphics Mode", 3, None)], ok).compared();
    if !style {
        b = b.with_buttons(vec![Bt::at("~Graphics Mode", 3, None), Bt::right("Close", Some(close as fn(&mut Wp, &St<Bd>) -> Act))]);
    }
    b.bias = -1;
    b.ok_at = 1;
    let rows = if kind == Kind::Page { 6 } else { 7 };
    b.frames = vec![(1, 2, 63, 3, ""), (4, 38, 27, 8, ""), (12, 2, 63, rows, "")];
    b.texts = vec![(6, 44, "Graphics Mode"), (8, 47, "Preview"), (12, 2, "┌─────────── Lines ───────── Spacing:  Outside ── Inside ─────┐")];
    b.more = Some(table);
    b.subs = vec!['2', '3', '4', '5', '6', '7'];
    if !style {
        b.subs.insert(0, '1');
    }
    Box::new(b)
}

// ------------------------------------------------------- Border Line Styles

#[derive(Clone, Copy)]
enum Side {
    All,
    One(usize),
    Sep,
}

fn side_value(b: &Bd, wp: &Wp, k: usize) -> String {
    pen_label(&wp.ed_ref().doc.line_defs, b.d.sides[k])
}
fn sep_value(b: &Bd, wp: &Wp) -> String {
    pen_label(&wp.ed_ref().doc.line_defs, b.sep)
}

/// The Line Styles list for a side (or all four): the one chosen goes
/// there, its colour stays.
fn side_list(wp: &mut Wp, st: &St<Bd>, side: Side) -> Act {
    let b = st.borrow().clone();
    let cur = match side {
        Side::All => b.d.uniform().unwrap_or(b.d.sides[0]),
        Side::One(k) => b.d.sides[k],
        Side::Sep => b.sep,
    };
    let s = st.clone();
    let held = st.clone();
    Act::Push(line_styles_list(
        wp,
        Some(cur.style),
        Some(Rc::new(move |wp: &mut Wp, style: u8| {
            let mut b = s.borrow_mut();
            let set = |p: &mut Pen| {
                p.style = style;
                if style == crate::linefill::NONE {
                    p.color = None;
                }
            };
            match side {
                Side::All => b.d.sides.iter_mut().for_each(set),
                Side::One(k) => set(&mut b.d.sides[k]),
                Side::Sep => {
                    let mut p = b.sep;
                    set(&mut p);
                    b.sep = p;
                    // (between columns that also have lines around them the
                    // line is drawn as the first of those)
                    let first = b.d.sides.iter().copied().find(|p| !p.is_none());
                    if let Some(f) = first.filter(|f| style != crate::linefill::NONE && f.style != style) {
                        let n = pen_label(&wp.ed_ref().doc.line_defs, f);
                        drop(b);
                        wp.flash(&format!("Between columns with lines around them the line is drawn as the outside line ({n})"));
                    }
                }
            }
        })),
        Some(held),
    ))
}

/// Border Line Styles: 1 Select All, 2 to 5 each side, 6 Separator (the
/// line between text columns; between paragraphs this program draws
/// none: dim).  A page border has no separator.
fn lines_box(_wp: &Wp, st: St<Bd>) -> Box<dyn Screen> {
    let kind = st.borrow().kind;
    let mut items = vec![
        It::new('1', "Select ~All...", K::Do { act: |wp, st| side_list(wp, st, Side::All), value: None }, 2, 2, 23),
        It::new('2', "~Left Line...", K::Do { act: |wp, st| side_list(wp, st, Side::One(0)), value: Some(|b, wp| side_value(b, wp, 0)) }, 4, 2, 23),
        It::new('3', "~Right Line...", K::Do { act: |wp, st| side_list(wp, st, Side::One(1)), value: Some(|b, wp| side_value(b, wp, 1)) }, 6, 2, 23),
        It::new('4', "~Top Line...", K::Do { act: |wp, st| side_list(wp, st, Side::One(2)), value: Some(|b, wp| side_value(b, wp, 2)) }, 8, 2, 23),
        It::new('5', "~Bottom Line...", K::Do { act: |wp, st| side_list(wp, st, Side::One(3)), value: Some(|b, wp| side_value(b, wp, 3)) }, 10, 2, 23),
    ];
    match kind {
        Kind::Col => items.push(It::new('6', "~Separator Line...", K::Do { act: |wp, st| side_list(wp, st, Side::Sep), value: Some(sep_value) }, 12, 2, 23)),
        Kind::Page => {}
        _ => items.push(It::new('6', "~Separator Line...", K::Off { check: None, value: "[None]" }, 12, 2, 23)),
    }
    let h = if kind == Kind::Page { 14 } else { 16 };
    let mut b = IBox::new("Border Line Styles", 54, h, st, items, vec![], close).with_buttons(vec![Bt::right("Close", Some(close as fn(&mut Wp, &St<Bd>) -> Act))]).compared();
    b.bias = -1;
    b.ok_at = 1;
    b.subs = vec!['1', '2', '3', '4', '5', '6'];
    Box::new(b)
}

// ------------------------------------------------------- Border Line Color

fn one_color(b: &Bd) -> bool {
    b.d.sides.iter().chain(std::iter::once(&b.sep)).any(|p| p.color.is_some())
}
fn use_style_colors(_: &mut Wp, st: &St<Bd>) -> Act {
    let mut b = st.borrow_mut();
    b.d.sides.iter_mut().for_each(|p| p.color = None);
    b.sep.color = None;
    Act::Keep
}
fn choose_color(_: &mut Wp, st: &St<Bd>) -> Act {
    let cur = st.borrow().d.sides.iter().chain(std::iter::once(&st.borrow().sep)).find_map(|p| p.color);
    let s = st.clone();
    Act::Push(crate::tables::fillsel62::color_box(
        "Color Selection",
        cur,
        (0, 0, 0),
        Rc::new(move |_, c| {
            let c = c.or(Some((0, 0, 0)));
            let mut b = s.borrow_mut();
            b.d.sides.iter_mut().for_each(|p| p.color = c);
            b.sep.color = c;
        }),
    ))
}
fn color_line(b: &Bd, _: &Wp, g: &mut Grid, x: usize, y: usize) {
    let c = b.d.sides.iter().chain(std::iter::once(&b.sep)).find_map(|p| p.color);
    let v = match c {
        None => "Depends On Each Line Style".to_string(),
        Some(c) => crate::tables::fillsel62::color_label(Some(c), "Black"),
    };
    if y + 6 < g.rows {
        g.text(x + 2, y + 6, "Color:", dlg::BOX);
        g.text(x + 10, y + 6, &v, dlg::BOX);
    }
}

/// Border Line Color: the colour of each line style, or one colour for
/// all the lines (Color Selection).
fn color_box(st: St<Bd>) -> Box<dyn Screen> {
    let items = vec![
        It::new('1', "~Use Color From Each Line Style", K::Radio { get: |b| !one_color(b), act: use_style_colors, value: None }, 2, 2, 0),
        It::new('2', "~Choose One Color For All Lines...", K::Radio { get: one_color, act: choose_color, value: None }, 4, 2, 0),
    ];
    let mut b = IBox::new("Border Line Color", 54, 10, st, items, vec![], close).compared();
    b.bias = -1;
    b.ok_at = 1;
    b.more = Some(color_line);
    b.subs = vec!['2'];
    Box::new(b)
}

// ------------------------------------------------------- Border Spacing

fn measure(s: &str) -> Result<i32, String> {
    match parse_measure(s) {
        Some(v) if (0..=6000).contains(&v) => Ok(v),
        Some(_) => Err("From 0\" to 5\"".into()),
        None => Err(format!("Not a measure: {s}")),
    }
}
fn is_auto(b: &Bd) -> bool {
    b.auto
}
fn blank(_: &Bd, _: &Wp) -> String {
    String::new()
}
fn out_all(b: &mut Bd, _: &Wp, s: &str) -> Result<(), String> {
    if !s.is_empty() {
        b.d.outside = [measure(s)?; 4];
    }
    Ok(())
}
fn in_all(b: &mut Bd, _: &Wp, s: &str) -> Result<(), String> {
    if !s.is_empty() {
        b.d.inside = [measure(s)?; 4];
    }
    Ok(())
}
fn space_item(label: &'static str, row: usize, inside: bool, k: usize) -> It<Bd> {
    let get: fn(&Bd, &Wp) -> String = match (inside, k) {
        (false, 0) => |b, _| fmt_fine(b.d.outside[0]),
        (false, 1) => |b, _| fmt_fine(b.d.outside[1]),
        (false, 2) => |b, _| fmt_fine(b.d.outside[2]),
        (false, _) => |b, _| fmt_fine(b.d.outside[3]),
        (true, 0) => |b, _| fmt_fine(b.d.inside[0]),
        (true, 1) => |b, _| fmt_fine(b.d.inside[1]),
        (true, 2) => |b, _| fmt_fine(b.d.inside[2]),
        (true, _) => |b, _| fmt_fine(b.d.inside[3]),
    };
    let set: fn(&mut Bd, &Wp, &str) -> Result<(), String> = match (inside, k) {
        (false, 0) => |b, _, s| measure(s).map(|v| b.d.outside[0] = v),
        (false, 1) => |b, _, s| measure(s).map(|v| b.d.outside[1] = v),
        (false, 2) => |b, _, s| measure(s).map(|v| b.d.outside[2] = v),
        (false, _) => |b, _, s| measure(s).map(|v| b.d.outside[3] = v),
        (true, 0) => |b, _, s| measure(s).map(|v| b.d.inside[0] = v),
        (true, 1) => |b, _, s| measure(s).map(|v| b.d.inside[1] = v),
        (true, 2) => |b, _, s| measure(s).map(|v| b.d.inside[2] = v),
        (true, _) => |b, _, s| measure(s).map(|v| b.d.inside[3] = v),
    };
    It::new('\0', label, K::Num { get, set, spin: None, w: 8 }, row, 2, 26).off_when(is_auto)
}

/// Border Spacing: 1 Automatic Spacing (the spacing of this program),
/// 2 and 3 all four sides at once, 4 and 5 each side, outside and
/// inside the lines; with Automatic Spacing the rest is dim.
fn spacing_box(st: St<Bd>) -> Box<dyn Screen> {
    let items = vec![
        It::new('1', "~Automatic Spacing", K::Check { get: is_auto, set: |b, on| b.auto = on }, 2, 2, 0),
        It::new('2', "~Outside, Set All:", K::Num { get: blank, set: out_all, spin: None, w: 8 }, 4, 2, 21).off_when(is_auto),
        It::new('3', "~Inside, Set All:", K::Num { get: blank, set: in_all, spin: None, w: 8 }, 6, 2, 21).off_when(is_auto),
        It::new('4', "Ou~tside Spacing", K::Group(vec![4, 5, 6, 7]), 8, 2, 0).off_when(is_auto).typing_first(),
        space_item("~Left:", 9, false, 0),
        space_item("~Right:", 10, false, 1),
        space_item("~Top:", 11, false, 2),
        space_item("~Bottom:", 12, false, 3),
        It::new('5', "I~nside Spacing", K::Group(vec![9, 10, 11, 12]), 14, 2, 0).off_when(is_auto).typing_first(),
        space_item("~Left:", 15, true, 0),
        space_item("~Right:", 16, true, 1),
        space_item("~Top:", 17, true, 2),
        space_item("~Bottom:", 18, true, 3),
    ];
    let mut b = IBox::new("Border Spacing", 36, 22, st, items, vec![], close).compared();
    b.bias = -1;
    b.ok_at = 1;
    Box::new(b)
}

// ------------------------------------------------------------ Shadow

fn shadow_none(b: &Bd) -> bool {
    b.d.shadow.dir == 0
}
fn set_shadow(b: &mut Bd, k: usize) {
    let dir = SHADOW_DIRS[k];
    b.d.shadow.dir = dir;
    if dir != 0 && b.d.shadow.width <= 0 {
        b.d.shadow.width = 150;
    }
}
fn shadow_color(_: &mut Wp, st: &St<Bd>) -> Act {
    let cur = st.borrow().d.shadow.color;
    let s = st.clone();
    Act::Push(crate::tables::fillsel62::color_box("Color Selection", cur, (0, 0, 0), Rc::new(move |_, c| s.borrow_mut().d.shadow.color = c)))
}
fn shadow_color_value(b: &Bd, _: &Wp) -> String {
    crate::tables::fillsel62::color_label(b.d.shadow.color, "Black")
}
fn width_get(b: &Bd, _: &Wp) -> String {
    fmt_fine(b.d.shadow.width.max(0))
}
fn width_set(b: &mut Bd, _: &Wp, s: &str) -> Result<(), String> {
    match parse_measure(s) {
        Some(v) if (0..=2400).contains(&v) => {
            b.d.shadow.width = v;
            Ok(())
        }
        Some(_) => Err("From 0\" to 2\"".into()),
        None => Err(format!("Not a measure: {s}")),
    }
}

fn shadow_radio(label: &'static str, row: usize, k: usize) -> It<Bd> {
    let get: fn(&Bd) -> bool = match k {
        0 => |b| b.d.shadow.dir == SHADOW_DIRS[0],
        1 => |b| b.d.shadow.dir == SHADOW_DIRS[1],
        2 => |b| b.d.shadow.dir == SHADOW_DIRS[2],
        3 => |b| b.d.shadow.dir == SHADOW_DIRS[3],
        _ => |b| b.d.shadow.dir == SHADOW_DIRS[4],
    };
    let act: fn(&mut Wp, &St<Bd>) -> Act = match k {
        0 => |_, st| {
            set_shadow(&mut st.borrow_mut(), 0);
            Act::Keep
        },
        1 => |_, st| {
            set_shadow(&mut st.borrow_mut(), 1);
            Act::Keep
        },
        2 => |_, st| {
            set_shadow(&mut st.borrow_mut(), 2);
            Act::Keep
        },
        3 => |_, st| {
            set_shadow(&mut st.borrow_mut(), 3);
            Act::Keep
        },
        _ => |_, st| {
            set_shadow(&mut st.borrow_mut(), 4);
            Act::Keep
        },
    };
    It::new('\0', label, K::Radio { get, act, value: None }, row, 2, 0)
}

/// Shadow: 1 Shadow Type (None, Upper Left, Lower Left, Upper Right,
/// Lower Right), 2 its colour, 3 its width (dim without a shadow).
fn shadow_box(st: St<Bd>) -> Box<dyn Screen> {
    let items = vec![
        It::new('1', "Shadow ~Type", K::Group(vec![1, 2, 3, 4, 5]), 2, 2, 0),
        shadow_radio("~None", 3, 0),
        shadow_radio("~Upper Left", 4, 1),
        shadow_radio("~Lower Left", 5, 2),
        shadow_radio("U~pper Right", 6, 3),
        shadow_radio("L~ower Right", 7, 4),
        It::new('2', "Shadow ~Color...", K::Do { act: shadow_color, value: Some(shadow_color_value) }, 9, 2, 22).off_when(shadow_none),
        It::new('3', "Shadow ~Width:", K::Num { get: width_get, set: width_set, spin: None, w: 8 }, 11, 2, 20).off_when(shadow_none),
    ];
    let mut b = IBox::new("Shadow", 38, 15, st, items, vec![], close).compared();
    b.bias = -1;
    b.ok_at = 1;
    b.subs = vec!['2'];
    Box::new(b)
}

// ------------------------------------------------------------ Corners

fn square(b: &Bd) -> bool {
    b.d.radius <= 0
}
fn radius_get(b: &Bd, _: &Wp) -> String {
    fmt_fine(b.d.radius.max(0))
}
fn radius_set(b: &mut Bd, _: &Wp, s: &str) -> Result<(), String> {
    b.d.radius = measure(s)?;
    Ok(())
}

/// Border Corners: Square, Rounded (0.325" to start with), the radius.
fn corners_box(st: St<Bd>) -> Box<dyn Screen> {
    let items = vec![
        It::new(
            '1',
            "~Square",
            K::Radio {
                get: square,
                act: |_, st| {
                    st.borrow_mut().d.radius = 0;
                    Act::Keep
                },
                value: None,
            },
            2,
            2,
            0,
        ),
        It::new(
            '2',
            "~Rounded",
            K::Radio {
                get: |b| !square(b),
                act: |_, st| {
                    let mut b = st.borrow_mut();
                    if b.d.radius <= 0 {
                        b.d.radius = 390;
                    }
                    Act::Keep
                },
                value: None,
            },
            3,
            2,
            0,
        ),
        It::new('3', "~Corner Radius:", K::Num { get: radius_get, set: radius_set, spin: None, w: 8 }, 5, 2, 21).off_when(square),
    ];
    let mut b = IBox::new("Border Corners", 38, 9, st, items, vec![], close).compared();
    b.bias = -1;
    b.ok_at = 1;
    Box::new(b)
}

// ------------------------------------------------- Fill Style and Color

fn no_fill(b: &Bd) -> bool {
    b.d.fill.is_none()
}
fn fg_value(b: &Bd, _: &Wp) -> String {
    if no_fill(b) { String::new() } else { crate::tables::fillsel62::color_label(b.d.fill.fg, "Black") }
}
fn bg_value(b: &Bd, _: &Wp) -> String {
    if no_fill(b) { String::new() } else { crate::tables::fillsel62::color_label(b.d.fill.bg, "White") }
}
fn fg_color(_: &mut Wp, st: &St<Bd>) -> Act {
    let cur = st.borrow().d.fill.fg;
    let s = st.clone();
    Act::Push(crate::tables::fillsel62::color_box("Color Selection", cur, (0, 0, 0), Rc::new(move |_, c| s.borrow_mut().d.fill.fg = c)))
}
fn bg_color(_: &mut Wp, st: &St<Bd>) -> Act {
    let cur = st.borrow().d.fill.bg;
    let s = st.clone();
    Act::Push(crate::tables::fillsel62::color_box("Color Selection", cur, (255, 255, 255), Rc::new(move |_, c| s.borrow_mut().d.fill.bg = c)))
}

/// Fill Style and Color (Customize, 7): the fill (Fill Styles), its
/// foreground and background colour (dim without a fill).
fn fill_box(st: St<Bd>) -> Box<dyn Screen> {
    let items = vec![
        It::new('1', "Fill St~yle...", K::Do { act: fill_list, value: Some(fill_value) }, 2, 2, 29),
        It::new('2', "Foreground ~Color...", K::Do { act: fg_color, value: Some(fg_value) }, 4, 2, 29).off_when(no_fill),
        It::new('3', "Background Co~lor...", K::Do { act: bg_color, value: Some(bg_value) }, 6, 2, 29).off_when(no_fill),
    ];
    let mut b = IBox::new("Fill Style and Color", 59, 12, st, items, vec![Bt::at("~Graphics Mode", 2, None)], close).compared();
    b.bias = 3;
    b.ok_at = 1;
    b.subs = vec!['1', '2', '3'];
    Box::new(b)
}

// =========================================================== the lists

/// An entry of a list of styles: its name, from the library (•).
pub struct Entry {
    pub name: String,
    pub lib: bool,
}

type Entries = Rc<dyn Fn(&Wp) -> Vec<Entry>>;
type OnEntry = Rc<dyn Fn(&mut Wp, usize)>;
type Mark = Rc<dyn Fn(&Wp) -> Option<usize>>;
type Opens = Rc<dyn Fn(&mut Wp, usize) -> Option<Box<dyn Screen>>>;

/// A list of styles as 6.2 draws Border Styles and Line Styles: List
/// Styles From (the document; the libraries dim), the list with its
/// scroll bar (`*` the one in force, `•` the library's), 1 Select,
/// 2 Create, 3 Edit, 4 Delete (the document's own), 5 to 8 dim, N Name
/// Search, Close.
pub struct StyleList {
    title: &'static str,
    entries: Entries,
    cur: usize,
    /// the entry in force (`*`), as it is now (after Create or Delete)
    mark: Option<Mark>,
    select: Option<OnEntry>,
    create: Option<Rc<dyn Fn(&mut Wp) -> Option<Box<dyn Screen>>>>,
    edit: Option<Opens>,
    delete: Option<OnEntry>,
    own: Rc<dyn Fn(&Wp, usize) -> bool>,
    /// the entries Edit takes
    editable: Rc<dyn Fn(&Wp, usize) -> bool>,
    /// the entries in use (by the document or the border being made):
    /// Delete is dim on them, as in 6.2
    used: Rc<dyn Fn(&Wp, usize) -> bool>,
    /// 0 the list, 1 Close
    focus: dlg::Focus,
    search: Option<String>,
}

const CHOICES: [(char, &str); 9] = [('1', "~Select"), ('2', "~Create..."), ('3', "~Edit..."), ('4', "~Delete"), ('5', "Co~py..."), ('6', "Sa~ve..."), ('7', "~Retrieve..."), ('8', "~Options..."), ('N', "~Name Search")];

impl StyleList {
    fn at(&self, wp: &Wp) -> usize {
        self.cur.min((self.entries)(wp).len().saturating_sub(1))
    }
    /// The choice Enter makes: Select, or Edit in a list that only keeps
    /// the styles (Graphics, Borders, Styles).
    fn dflt(&self) -> usize {
        if self.select.is_some() { 0 } else { 2 }
    }
    fn avail(&self, wp: &Wp, k: usize) -> bool {
        let own = (self.own)(wp, self.at(wp));
        match k {
            0 => self.select.is_some(),
            1 => self.create.is_some(),
            2 => self.edit.is_some() && (self.editable)(wp, self.at(wp)),
            3 => self.delete.is_some() && own && !(self.used)(wp, self.at(wp)),
            8 => true,
            _ => false,
        }
    }
    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        // (Delete is dim on a style in use, and says why when it is chosen)
        if k == 3 && self.delete.is_some() && (self.own)(wp, self.at(wp)) && (self.used)(wp, self.at(wp)) {
            wp.flash(STYLE_IN_USE);
            return Outcome::Keep;
        }
        if !self.avail(wp, k) {
            return Outcome::Keep;
        }
        let at = self.at(wp);
        match k {
            0 => {
                if let Some(f) = self.select.clone() {
                    f(wp, at);
                }
                Outcome::Close
            }
            1 => match self.create.clone().and_then(|f| f(wp)) {
                Some(s) => Outcome::Push(s),
                None => Outcome::Keep,
            },
            2 => match self.edit.clone().and_then(|f| f(wp, at)) {
                Some(s) => Outcome::Push(s),
                None => Outcome::Keep,
            },
            // (6.2 asks first: "Delete: name?", No as it opens)
            3 => match self.delete.clone() {
                Some(f) => {
                    let name = (self.entries)(wp).get(at).map(|e| e.name.clone()).unwrap_or_default();
                    Outcome::Push(crate::screens::YesNo::new(&format!("Delete: {name}?"), false, move |wp, yes| {
                        if yes {
                            f(wp, at);
                        }
                        None
                    }))
                }
                None => Outcome::Keep,
            },
            _ => {
                self.search = Some(String::new());
                Outcome::Keep
            }
        }
    }
}

impl Screen for StyleList {
    fn ok_parent(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = (self.entries)(wp).len();
        if let Some(s) = &mut self.search {
            match i {
                Input::Char(c) if !c.is_control() => s.push(*c),
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => {
                    self.search = None;
                    return Outcome::Keep;
                }
                _ => {
                    self.search = None;
                    return self.input(wp, i);
                }
            }
            let t = s.to_lowercase();
            if let Some(k) = (self.entries)(wp).iter().position(|e| e.name.trim_start_matches('[').to_lowercase().starts_with(&t)) {
                self.cur = k;
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Exit) => return if self.focus.is(0) && self.select.is_some() { self.act(wp, 0) } else { Outcome::Close },
            _ => {}
        }
        let list_key = self.focus.is(0) && matches!(i, Input::Func(Func::Up | Func::Down | Func::Left | Func::Right));
        if !list_key && self.focus.key(i, 2) {
            return Outcome::Keep;
        }
        let at = self.at(wp);
        let last = n.saturating_sub(1);
        match i {
            Input::Func(Func::Up) => self.cur = at.saturating_sub(1),
            Input::Func(Func::Down) => self.cur = (at + 1).min(last),
            Input::Func(Func::PgUp) => self.cur = at.saturating_sub(8),
            Input::Func(Func::PgDn) => self.cur = (at + 8).min(last),
            Input::Func(Func::Home) => self.cur = 0,
            Input::Func(Func::End) => self.cur = last,
            Input::Func(Func::Enter) | Input::Char(' ') => {
                return if self.focus.is(0) {
                    let d = self.dflt();
                    self.act(wp, d)
                } else {
                    Outcome::Close
                };
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                if let Some(k) = CHOICES.iter().position(|(key, l)| key.to_ascii_lowercase() == lc || dlg::mnemonic(l) == Some(lc)) {
                    return self.act(wp, k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n == usize::MAX {
            return Outcome::Close;
        }
        if let Some(k) = n.checked_sub(usize::MAX - 16) {
            return self.act(wp, k);
        }
        self.cur = n;
        self.focus.at = 0;
        if double {
            let d = self.dflt();
            self.act(wp, d)
        } else {
            Outcome::Keep
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let list = (self.entries)(wp);
        let mark = self.mark.as_ref().and_then(|m| m(wp));
        #[cfg(test)]
        {
            let a = CHOICES.iter().enumerate().filter(|(k, _)| self.avail(wp, *k)).map(|(_, (key, l))| dlg::answer(*key, l)).collect();
            dlg::note_answers(self.title, a, vec![]);
        }
        let w = 78.min(g.cols.saturating_sub(2)).max(20);
        let rows = g.rows.saturating_sub(10).clamp(1, 9);
        let h = rows + 8;
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, self.title);
        let nums = self.search.is_none();
        g.text(x + 2, y + 1, "List Styles From:", dlg::BOX);
        g.text(x + 21, y + 1, "(■) ", dlg::BOX);
        g.text_mn(x + 25, y + 1, "Documen~t", dlg::BOX, dlg::BOX);
        for (cx, label) in [(35, "( ) Personal ~Library"), (57, "( ) S~hared Library")] {
            g.text_mn(x + cx, y + 1, label, dlg::dim(), dlg::dim());
        }
        let lw = w.saturating_sub(28).clamp(8, 50);
        let at = self.at(wp);
        let top = crate::tables::fillsel62::top_for(at, rows, list.len());
        crate::tables::fillsel62::list_frame(g, x + 2, y + 2, lw, rows, top, list.len(), "");
        let mut cur = None;
        for r in 0..rows {
            let Some(e) = list.get(top + r) else { break };
            let row = y + 3 + r;
            let on = top + r == at;
            let st = if on && self.focus.is(0) { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, x + 3, x + 3 + lw, ' ', st);
            if mark == Some(top + r) {
                g.put(x + 3, row, '*', st);
            }
            if e.lib {
                g.put(x + 4, row, '•', st);
            }
            let name: String = e.name.chars().take(lw.saturating_sub(3)).collect();
            g.text(x + 5, row, &name, st);
            wp.hit(row, x + 3, x + 3 + lw, HitAction::Select(top + r));
            if on {
                cur = Some((x + 3, row));
            }
        }
        let cx = x + lw + 7;
        let dflt = self.dflt();
        for (k, (key, label)) in CHOICES.iter().enumerate() {
            let row = y + 3 + k;
            if row >= y + 3 + rows {
                break;
            }
            let off = !self.avail(wp, k);
            let st = if off { dlg::dim() } else { dlg::BOX };
            if nums {
                g.text(cx, row, &format!("{key}."), if off { st } else { dlg::MN });
            }
            if k == dflt {
                g.put(cx + 2, row, '→', dlg::MN);
            }
            let e = g.text_mn(cx + 3, row, label, st, if off { st } else { dlg::MN });
            if !off {
                wp.hit(row, cx, e, HitAction::Select(usize::MAX - 16 + k));
            }
        }
        if y + rows + 4 < g.rows {
            g.put(x + 4, y + rows + 4, '•', dlg::BOX);
            g.text(x + 6, y + rows + 4, "Denotes library style", dlg::BOX);
        }
        if let Some(s) = &self.search {
            let e = g.text(x + 4, y + rows + 5, "Name Search: ", dlg::BOX);
            let e = g.text(e, y + rows + 5, s, dlg::MN);
            cur = Some((e, y + rows + 5));
        }
        let by = (y + h).saturating_sub(2);
        dlg::button_hit(wp, g, (x + w).saturating_sub(15), by, "Close", self.focus.is(1), Some(HitAction::Select(usize::MAX)));
        if self.focus.is(1) && self.search.is_none() {
            cur = Some(((x + w).saturating_sub(14), by));
        }
        g.cursor = cur.map(|(c, r)| (c.min(g.cols.saturating_sub(1)), r.min(g.rows.saturating_sub(1))));
    }
}

// ------------------------------------------------------- Border Styles

/// What an entry of Border Styles is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum BEntry {
    /// no lines, no spacing
    NoBorder,
    SpacingOnly,
    ColBetween,
    ColAll,
    /// one of `linefill::deco_presets`
    Preset(usize),
    /// one of the document's own
    Own(usize),
}

fn border_entries(doc: &Document, kind: Option<Kind>) -> Vec<(String, bool, BEntry)> {
    let mut v = vec![];
    if kind.is_some() {
        v.push(("[None]".to_string(), false, BEntry::NoBorder));
    }
    v.push(("Spacing Only (No Lines)".into(), true, BEntry::SpacingOnly));
    if kind == Some(Kind::Col) {
        v.push(("Column Border (Between Only)".into(), true, BEntry::ColBetween));
        v.push(("Column Border (All)".into(), true, BEntry::ColAll));
    }
    // (a style of the library edited is the document's own under its
    // name: listed once, as that)
    for (k, (n, _)) in crate::linefill::deco_presets().iter().enumerate().skip(1) {
        let name = format!("{n} Border");
        if !doc.deco_defs.iter().any(|x| x.0.eq_ignore_ascii_case(&name)) {
            v.push((name, true, BEntry::Preset(k)));
        }
    }
    for (k, (n, _)) in doc.deco_defs.iter().enumerate() {
        v.push((n.clone(), false, BEntry::Own(k)));
    }
    v
}

fn take_entry(doc: &Document, b: &mut Bd, e: BEntry) {
    let col = b.kind == Kind::Col;
    match e {
        BEntry::NoBorder => {
            b.d.sides = [Pen::OFF; 4];
            b.d.inside = [0; 4];
            b.d.outside = [0; 4];
            b.d.radius = 0;
            b.d.shadow = Shadow::default();
            b.auto = true;
            b.sep = Pen::OFF;
        }
        BEntry::SpacingOnly => {
            b.d.sides = [Pen::OFF; 4];
            b.sep = Pen::OFF;
        }
        BEntry::ColBetween => {
            b.d.sides = [Pen::OFF; 4];
            b.sep = SINGLE;
        }
        BEntry::ColAll => {
            b.d.sides = [SINGLE; 4];
            b.sep = SINGLE;
        }
        BEntry::Preset(k) => {
            let all = crate::linefill::border_styles(doc);
            if k < all.len() {
                b.d = crate::linefill::with_border_style(doc, b.d, k);
            }
        }
        BEntry::Own(k) => {
            if let Some(d) = crate::linefill::styled(doc, k) {
                b.d = d;
                b.auto = b.d.inside == [0; 4] && b.d.outside == [0; 4];
                if col {
                    b.sep = Pen::OFF;
                }
            }
        }
    }
}

/// Which entry a border is (the `*` of the list): the style of the
/// document it uses, else the entry of its name.
fn entry_of(doc: &Document, b: &Bd, list: &[(String, bool, BEntry)]) -> Option<usize> {
    let name = style_label(doc, b);
    list.iter().position(|x| matches!(x.2, BEntry::Own(_)) && x.0 == name).or_else(|| list.iter().position(|x| x.0 == name))
}

/// Border Styles: with `st` the list to choose the style of a border
/// from (Select); without, the list of Graphics, Borders, Styles, where
/// the document's own styles are made (Create), changed (Edit) and
/// deleted.  The library's styles are this program's built-in ones.
pub fn border_styles_list(wp: &Wp, st: Option<St<Bd>>) -> Box<dyn Screen> {
    let kind = st.as_ref().map(|s| s.borrow().kind).filter(|k| *k != Kind::Style);
    let doc = &wp.ed_ref().doc;
    let list = border_entries(doc, kind);
    let first = st.as_ref().and_then(|s| entry_of(doc, &s.borrow(), &list));
    let mark: Option<Mark> = st.clone().map(|s| Rc::new(move |wp: &Wp| entry_of(&wp.ed_ref().doc, &s.borrow(), &border_entries(&wp.ed_ref().doc, kind))) as Mark);
    let entries: Entries = Rc::new(move |wp: &Wp| border_entries(&wp.ed_ref().doc, kind).into_iter().map(|(name, lib, _)| Entry { name, lib }).collect());
    let own: Rc<dyn Fn(&Wp, usize) -> bool> = Rc::new(move |wp: &Wp, k: usize| matches!(border_entries(&wp.ed_ref().doc, kind).get(k), Some((_, _, BEntry::Own(_)))));
    let select: Option<OnEntry> = st.clone().map(|s| {
        Rc::new(move |wp: &mut Wp, k: usize| {
            let list = border_entries(&wp.ed_ref().doc, kind);
            if let Some((name, _, e)) = list.get(k) {
                let mut b = s.borrow_mut();
                take_entry(&wp.ed_ref().doc, &mut b, *e);
                b.based = Some(name.clone());
            }
        }) as OnEntry
    });
    // (a style of the library: edited, it becomes one of the document's
    // own under its name)
    let edit: Opens = Rc::new(move |wp: &mut Wp, k: usize| match border_entries(&wp.ed_ref().doc, kind).get(k) {
        Some(&(_, _, BEntry::Own(j))) => Some(style_box(wp, Some(j), String::new())),
        Some((name, _, BEntry::Preset(j))) => {
            let d = crate::linefill::deco_presets().get(*j).map_or(Deco::plain(crate::linefill::SINGLE, 0), |p| p.1);
            Some(preset_box(wp, name.clone(), d))
        }
        _ => None,
    });
    let editable: Rc<dyn Fn(&Wp, usize) -> bool> = Rc::new(move |wp: &Wp, k: usize| matches!(border_entries(&wp.ed_ref().doc, kind).get(k), Some((_, _, BEntry::Own(_) | BEntry::Preset(_)))));
    let delete: OnEntry = Rc::new(move |wp: &mut Wp, k: usize| {
        if let Some(&(_, _, BEntry::Own(j))) = border_entries(&wp.ed_ref().doc, kind).get(k) {
            if let Some(name) = wp.ed_ref().doc.deco_defs.get(j).map(|x| x.0.clone()) {
                defs_event(wp, crate::linefill::DefEvent::DecoDeleted(name));
            }
        }
    });
    // (in use: by a border of the document, or the border being made)
    let held = st.clone();
    let used: Rc<dyn Fn(&Wp, usize) -> bool> = Rc::new(move |wp: &Wp, k: usize| match border_entries(&wp.ed_ref().doc, kind).get(k) {
        Some((name, _, BEntry::Own(_))) => deco_used(wp, name) || held.as_ref().is_some_and(|s| s.borrow().d.style.is_some_and(|n| n.eq_ignore_ascii_case(name))),
        _ => false,
    });
    let cur = first.unwrap_or(if kind.is_some() { 1 } else { 0 }).min(list.len().saturating_sub(1));
    Box::new(StyleList {
        title: "Border Styles",
        entries,
        cur,
        mark,
        select,
        create: Some(Rc::new(|wp: &mut Wp| Some(name_box(wp, "New Border Style Name", border_name_taken, new_border_style)))),
        edit: Some(edit),
        delete: Some(delete),
        own,
        editable,
        used,
        focus: dlg::Focus::new(0),
        search: None,
    })
}

/// Edit Border Style of a style of the library: kept as one of the
/// document's own, under its name.
fn preset_box(wp: &Wp, name: String, d: Deco) -> Box<dyn Screen> {
    let mut b = Bd::new(Kind::Style, d);
    b.based = Some(name.clone());
    b.name = name;
    b.style_at = None;
    let s = customize_box(wp, Rc::new(RefCell::new(b)));
    s
}

fn new_border_style(wp: &mut Wp, name: String) -> Option<Box<dyn Screen>> {
    Some(style_box(wp, None, name))
}

/// A border style of the document has that name already (case aside)?
fn border_name_taken(wp: &Wp, name: &str) -> bool {
    wp.ed_ref().doc.deco_defs.iter().any(|x| x.0.eq_ignore_ascii_case(name))
}

/// A line style of the document has that name already (case aside)?
fn line_name_taken(wp: &Wp, name: &str) -> bool {
    wp.ed_ref().doc.line_defs.iter().any(|x| x.name.eq_ignore_ascii_case(name))
}

fn new_line_style(wp: &mut Wp, name: String) -> Option<Box<dyn Screen>> {
    Some(crate::linefill_ui::line_def_screen_named(wp, name))
}

/// Create Border Style (a new one, `name`) or Edit Border Style (the
/// document's style `at`).
fn style_box(wp: &Wp, at: Option<usize>, name: String) -> Box<dyn Screen> {
    let doc = &wp.ed_ref().doc;
    let (name, d) = match at.and_then(|k| doc.deco_defs.get(k)) {
        Some(x) => (x.0.clone(), x.1),
        None => (name, Deco::plain(crate::linefill::SINGLE, 0)),
    };
    let mut b = Bd::new(Kind::Style, d);
    b.name = name;
    b.style_at = at;
    customize_box(wp, Rc::new(RefCell::new(b)))
}

/// The box that asks for the name of a new style (New Border Style Name,
/// New Line Style Name): the name typed at once; OK opens `then`.
fn name_box(wp: &Wp, title: &'static str, taken: fn(&Wp, &str) -> bool, then: fn(&mut Wp, String) -> Option<Box<dyn Screen>>) -> Box<dyn Screen> {
    #[derive(Clone)]
    struct Nm {
        name: String,
        taken: fn(&Wp, &str) -> bool,
        then: fn(&mut Wp, String) -> Option<Box<dyn Screen>>,
    }
    impl PartialEq for Nm {
        fn eq(&self, o: &Nm) -> bool {
            self.name == o.name
        }
    }
    fn ok(wp: &mut Wp, st: &St<Nm>) -> Act {
        let n = st.borrow().clone();
        if n.name.trim().is_empty() {
            return Act::Keep;
        }
        // (a name in use: 6.2 says so and the name stays to be changed)
        if (n.taken)(wp, n.name.trim()) {
            wp.flash(NAME_TAKEN);
            return Act::Keep;
        }
        match (n.then)(wp, n.name.trim().to_string()) {
            Some(s) => Act::Replace(s),
            None => Act::Close,
        }
    }
    fn get(n: &Nm, _: &Wp) -> String {
        n.name.clone()
    }
    fn set(n: &mut Nm, _: &Wp, s: &str) -> Result<(), String> {
        n.name = s.to_string();
        Ok(())
    }
    let st = Rc::new(RefCell::new(Nm { name: String::new(), taken, then }));
    let items = vec![It::new('\0', "", K::Num { get, set, spin: None, w: 0 }, 2, 0, 9).max(50)];
    // (the name typed at once, as 6.2 does)
    let mut b = IBox::new(title, 68, 6, st, items, vec![], ok).typing_at_once(wp, 0).compared();
    b.bias = -1;
    b.ok_at = 1;
    b.frames = vec![(1, 8, 59, 3, "")];
    b.texts = vec![(2, 2, "Name:")];
    Box::new(b)
}

// ------------------------------------------------------- Line Styles

/// The line styles of the list: none, those built in, the document's own.
fn line_entries(doc: &Document) -> Vec<(Entry, u8)> {
    let mut v = vec![(Entry { name: "[None]".into(), lib: false }, crate::linefill::NONE)];
    // (6.2's order: Thick Thin before Thin Thick)
    let order: Vec<u8> = (1..crate::linefill::PEN_NAMES.len() as u8).map(|s| match crate::linefill::PEN_NAMES[s as usize] {
        "Thin Thick" => crate::linefill::THICK_THIN,
        "Thick Thin" => crate::linefill::THIN_THICK,
        _ => s,
    }).collect();
    for s in order {
        v.push((Entry { name: format!("{} Line", crate::linefill::PEN_NAMES[s as usize]), lib: true }, s));
    }
    for (k, d) in doc.line_defs.iter().enumerate().take(200) {
        v.push((Entry { name: d.name.clone(), lib: false }, USER + k as u8));
    }
    v
}

/// Line Styles: the list to choose a line style from (`done` gets it),
/// where the document's own are made (Create), changed (Edit) and
/// deleted.
pub fn line_styles_list(wp: &Wp, cur: Option<u8>, done: Option<Rc<dyn Fn(&mut Wp, u8)>>, held: Option<St<Bd>>) -> Box<dyn Screen> {
    let list = line_entries(&wp.ed_ref().doc);
    let first = cur.and_then(|c| list.iter().position(|x| x.1 == c));
    // (the line style of the side: its number follows a style deleted
    // before it)
    let now = Rc::new(std::cell::Cell::new(cur));
    let n2 = now.clone();
    let mark: Mark = Rc::new(move |wp: &Wp| n2.get().and_then(|c| line_entries(&wp.ed_ref().doc).iter().position(|x| x.1 == c)));
    let entries: Entries = Rc::new(|wp: &Wp| line_entries(&wp.ed_ref().doc).into_iter().map(|x| x.0).collect());
    let own: Rc<dyn Fn(&Wp, usize) -> bool> = Rc::new(|wp: &Wp, k: usize| line_entries(&wp.ed_ref().doc).get(k).is_some_and(|x| x.1 >= USER));
    let select: Option<OnEntry> = done.map(|f| {
        Rc::new(move |wp: &mut Wp, k: usize| {
            if let Some(x) = line_entries(&wp.ed_ref().doc).get(k) {
                f(wp, x.1);
            }
        }) as OnEntry
    });
    let edit: Opens = Rc::new(|wp: &mut Wp, k: usize| {
        let s = line_entries(&wp.ed_ref().doc).get(k).map(|x| x.1).filter(|s| *s >= USER)?;
        Some(crate::linefill_ui::line_def_screen(wp, Some((s - USER) as usize)))
    });
    let h2 = held.clone();
    let delete: OnEntry = Rc::new(move |wp: &mut Wp, k: usize| {
        if let Some(s) = line_entries(&wp.ed_ref().doc).get(k).map(|x| x.1).filter(|s| *s >= USER) {
            crate::linefill_ui::delete_line_def(wp, (s - USER) as usize);
            // (the border being made, and the side's style, numbered as
            // the document now numbers them)
            let shift = |p: &mut Pen| {
                if p.style > s {
                    p.style -= 1;
                }
            };
            if let Some(h) = &h2 {
                let mut b = h.borrow_mut();
                b.d.sides.iter_mut().for_each(shift);
                shift(&mut b.sep);
            }
            if let Some(c) = now.get() {
                let mut p = Pen::of(c);
                shift(&mut p);
                now.set(Some(p.style));
            }
        }
    });
    let used: Rc<dyn Fn(&Wp, usize) -> bool> = Rc::new(move |wp: &Wp, k: usize| match line_entries(&wp.ed_ref().doc).get(k).map(|x| x.1).filter(|s| *s >= USER) {
        Some(s) => line_used(wp, s) || held.as_ref().is_some_and(|h| h.borrow().d.sides.iter().chain(std::iter::once(&h.borrow().sep)).any(|p| p.style == s)),
        None => false,
    });
    Box::new(StyleList {
        title: "Line Styles",
        entries,
        cur: first.unwrap_or(1).min(list.len().saturating_sub(1)),
        mark: Some(mark),
        select,
        create: Some(Rc::new(|wp: &mut Wp| Some(name_box(wp, "New Line Style Name", line_name_taken, new_line_style)))),
        edit: Some(edit),
        delete: Some(delete),
        editable: own.clone(),
        own,
        used,
        focus: dlg::Focus::new(0),
        search: None,
    })
}

// ------------------------------------------------------------ the entries

/// Graphics, Borders, Paragraph / Page / Column (and the same items of
/// Line Format, Page Format and Text Columns): the border box of 6.2.
pub fn para_box(wp: &Wp) -> Box<dyn Screen> {
    border_box(wp, Kind::Para)
}
pub fn page_box(wp: &Wp) -> Box<dyn Screen> {
    border_box(wp, Kind::Page)
}
pub fn col_box(wp: &Wp) -> Box<dyn Screen> {
    border_box(wp, Kind::Col)
}

/// Graphics, Borders, Styles: the document's own border styles.
pub fn styles_box(wp: &Wp) -> Box<dyn Screen> {
    border_styles_list(wp, None)
}
