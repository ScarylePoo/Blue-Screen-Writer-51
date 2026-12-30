//! The Format boxes of the 6.2 interface as the real 6.2 has them: OK and
//! Cancel (Cancel takes back what was changed in the box, OK makes it one
//! step for Undo), the Header/Footer/Watermark box with its lists and the
//! small box of a header (All Pages, Even Pages, Odd Pages; Create, Edit,
//! Off, Cancel).

use crate::doc::*;
use crate::dlg::{self, Focus};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::menus::{Edit, Form, Item};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::Cell;
use std::rc::Rc;

// ============================================================ OK and Cancel

/// What a box found when it opened: Cancel goes back to it, OK makes what
/// changed one step for Undo.
struct Start {
    els: Vec<El>,
    cursor: usize,
    /// where Block was turned on (Block Protect of Other Format turns it off)
    block: Option<usize>,
    /// Undo and Redo, and the mark of a changed document, as they were
    log: crate::editor::UndoLog,
    modified: bool,
    /// the settings of the document that are not in its text (Initial
    /// Font, Summary, Redline Method and Character, Display Pitch,
    /// counters…), and its Document Initial Codes
    meta: Meta,
    initial_codes: Vec<El>,
    /// the document (`wp.cur`) and how many sub-editors were open: what
    /// the box changes belongs to that document only
    doc: usize,
    subs: usize,
    settings: Option<crate::settings::Settings>,
    /// the document's own line and border styles: a change of them inside
    /// the box stays when it is cancelled (as in 6.2), and the text that
    /// comes back is made to fit them (`back`)
    defs: (Vec<crate::linefill::LineDef>, Vec<(String, crate::linefill::Deco)>),
    /// where the changes of those styles stood (`linefill::events_mark`),
    /// and how often Undo had been dropped for them (`border62::CLEARS`)
    mark: usize,
    clears: usize,
}

/// The settings of a document outside its text that a Format box changes.
#[derive(Clone, PartialEq)]
struct Meta {
    init: InitialFormat,
    summary: Summary,
    opts: crate::fmt::DocOpts,
}

impl Meta {
    fn of(d: &Document) -> Meta {
        Meta { init: d.init.clone(), summary: d.summary.clone(), opts: d.opts.clone() }
    }
    fn put(self, d: &mut Document) {
        d.init = self.init;
        d.summary = self.summary;
        d.opts = self.opts;
    }
}

fn sub_editors(wp: &Wp) -> usize {
    wp.screens.iter().filter(|s| s.kind() == ScreenKind::SubEdit).count()
}

impl Start {
    fn new(wp: &Wp, settings: bool) -> Start {
        let e = wp.ed_ref();
        Start {
            els: e.doc.els.clone(),
            cursor: e.cursor,
            block: e.block_anchor,
            log: e.undo_save(),
            modified: e.modified,
            meta: Meta::of(&e.doc),
            initial_codes: e.doc.initial_codes.clone(),
            doc: wp.cur,
            subs: sub_editors(wp),
            settings: settings.then(|| wp.settings.clone()),
            defs: (e.doc.line_defs.clone(), e.doc.deco_defs.clone()),
            mark: crate::linefill::events_mark(),
            clears: crate::border62::CLEARS.with(|c| c.get()),
        }
    }

    /// Were the document's own styles changed in the box?
    fn defs_changed(&self, wp: &Wp) -> bool {
        let d = &wp.ed_ref().doc;
        d.line_defs != self.defs.0 || d.deco_defs != self.defs.1
    }

    /// Still the document the box started on (no sub-editor opened or
    /// closed since, as Document Initial Codes or a header opens one)?
    fn same(&self, wp: &Wp) -> bool {
        wp.cur == self.doc && sub_editors(wp) == self.subs
    }

    /// The text, the cursor, Undo and Redo and the mark of a changed
    /// document back to where the box started.
    fn back(&self, wp: &mut Wp) {
        let defs = self.defs_changed(wp);
        let evs = crate::linefill::events_since(self.mark);
        let cleared = crate::border62::CLEARS.with(|c| c.get()) != self.clears;
        let e = wp.ed();
        e.undo_restore(self.log.clone());
        if e.doc.els != self.els {
            e.doc.els = self.els.clone();
        }
        // (styles changed in the box stay: the text back has the changes
        // they made to the codes, made again by what the styles are; Undo
        // keeps no step from before them only if a change dropped them or
        // the text back changed: a style made or changed that no code
        // uses keeps them)
        let mut drop = cleared;
        if defs || !evs.is_empty() {
            crate::linefill::replay_text(&mut e.doc, &evs);
            drop |= e.doc.els != self.els;
        }
        if drop {
            e.undo_restore(Default::default());
        }
        e.cursor = self.cursor.min(e.doc.els.len());
        e.modified = self.modified || defs;
        e.relayout();
    }

    /// Cancel: everything back as it was, except the Document Initial
    /// Codes, which the real 6.2 keeps once F7 has closed them (as it
    /// keeps Initial Codes Setup).
    fn cancel(&self, wp: &mut Wp) {
        if let Some(s) = &self.settings {
            let s = s.clone();
            crate::setup::change(wp, move |now| *now = s);
        }
        if !self.same(wp) {
            return;
        }
        let changed = wp.ed_ref().doc.els != self.els;
        let codes = wp.ed_ref().doc.initial_codes != self.initial_codes;
        self.meta.clone().put(&mut wp.ed().doc);
        self.back(wp);
        wp.ed().block_anchor = self.block.filter(|b| *b <= self.els.len());
        if changed {
            wp.after_edit();
        }
        // (after_edit may mark the document changed: it is as it was)
        let defs = self.defs_changed(wp);
        wp.ed().modified = self.modified || codes || defs;
    }

    /// OK: what changed in the text is one step for Undo; the document
    /// counts as changed only if something did.
    fn commit(&self, wp: &mut Wp) {
        if !self.same(wp) {
            return;
        }
        let e = wp.ed_ref();
        let (now, cur) = (e.doc.els.clone(), e.cursor);
        let other = Meta::of(&e.doc) != self.meta || e.doc.initial_codes != self.initial_codes || self.defs_changed(wp);
        self.back(wp);
        if now == self.els {
            let e = wp.ed();
            e.cursor = cur.min(e.doc.els.len());
            e.modified = self.modified || other;
            return;
        }
        let e = wp.ed();
        e.snapshot();
        e.doc.els = now;
        e.cursor = cur.min(e.doc.els.len());
        e.modified = true;
        e.relayout();
        wp.after_edit();
    }
}

/// A Format box of the 6.2 interface with OK and Cancel: Cancel (Esc)
/// takes back what was changed in it and in the boxes it opened, OK (F7,
/// Enter on OK) keeps it as one step for Undo.
pub struct OkCancel {
    form: Box<Form>,
    start: Option<Start>,
    cancelled: Rc<Cell<bool>>,
    settings: bool,
}

/// `form` with OK and Cancel (`OkCancel`).
pub fn ok_cancel(form: Box<Form>) -> Box<dyn Screen> {
    Box::new(wrap(form, false))
}

/// The same for a box of settings (Screen Setup): Cancel puts the
/// settings back too.
pub fn ok_cancel_settings(form: Box<Form>) -> Box<dyn Screen> {
    Box::new(wrap(form, true))
}

fn wrap(mut form: Box<Form>, settings: bool) -> OkCancel {
    let cancelled = Rc::new(Cell::new(false));
    let c = cancelled.clone();
    form.cancel = Some(Rc::new(move |_| c.set(true)));
    OkCancel { form, start: None, cancelled, settings }
}

impl OkCancel {
    fn begin(&mut self, wp: &Wp) {
        if self.start.is_none() {
            self.start = Some(Start::new(wp, self.settings));
        }
    }

    fn after(&mut self, wp: &mut Wp, out: Outcome) -> Outcome {
        if matches!(out, Outcome::Close | Outcome::CloseAll | Outcome::Replace(_)) {
            if let Some(s) = self.start.take() {
                if self.cancelled.get() {
                    s.cancel(wp);
                } else {
                    s.commit(wp);
                }
            }
        }
        out
    }
}

impl Screen for OkCancel {
    fn kind(&self) -> ScreenKind {
        self.form.kind()
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.begin(wp);
        let out = self.form.input(wp, i);
        self.after(wp, out)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.begin(wp);
        let out = self.form.mouse_select(wp, n, double);
        self.after(wp, out)
    }
    fn ok_parent(&self) -> bool {
        true
    }
    fn closing(&mut self, wp: &mut Wp) {
        self.after(wp, Outcome::Close);
    }
    fn pastes(&self) -> bool {
        self.form.pastes()
    }
    fn takes_file(&self) -> bool {
        self.form.takes_file()
    }
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        self.begin(wp);
        self.form.take_file(wp, path, select)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g)
    }
    #[cfg(test)]
    fn is_form(&self) -> bool {
        true
    }
}

/// Any box of the 6.2 interface with OK and Cancel as `OkCancel` has
/// them: `cancelled` is set by its Cancel (the `cancel` of its form).
pub struct Guard {
    inner: Box<dyn Screen>,
    start: Option<Start>,
    cancelled: Rc<Cell<bool>>,
}

/// `inner` with what `OkCancel` does on OK and Cancel; the form in it sets
/// `cancelled` on Cancel.
pub fn guard(inner: Box<dyn Screen>, cancelled: Rc<Cell<bool>>) -> Box<dyn Screen> {
    Box::new(Guard { inner, start: None, cancelled })
}

impl Screen for Guard {
    fn kind(&self) -> ScreenKind {
        self.inner.kind()
    }
    fn pastes(&self) -> bool {
        self.inner.pastes()
    }
    fn full_screen(&self) -> bool {
        self.inner.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.start.is_none() {
            self.start = Some(Start::new(wp, false));
        }
        let out = self.inner.input(wp, i);
        self.after(wp, out)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if self.start.is_none() {
            self.start = Some(Start::new(wp, false));
        }
        let out = self.inner.mouse_select(wp, n, double);
        self.after(wp, out)
    }
    fn ok_parent(&self) -> bool {
        true
    }
    fn closing(&mut self, wp: &mut Wp) {
        self.inner.closing(wp);
        self.after(wp, Outcome::Close);
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.inner.draw(wp, g)
    }
    #[cfg(test)]
    fn is_form(&self) -> bool {
        true
    }
}

impl Guard {
    fn after(&mut self, wp: &mut Wp, out: Outcome) -> Outcome {
        if matches!(out, Outcome::Close | Outcome::CloseAll | Outcome::Replace(_)) {
            if let Some(s) = self.start.take() {
                if self.cancelled.get() {
                    s.cancel(wp);
                } else {
                    s.commit(wp);
                }
            }
        }
        out
    }
}

// ================================================= Header/Footer/Watermark

fn item(key: char, label: &'static str, value: impl Fn(&Wp) -> Vec<String> + 'static, edit: Edit) -> Item {
    Item { key, labels: vec![label], value: Rc::new(value), edit }
}

/// The room between the header and the text (`footer`: the text and the
/// footer) where the cursor is.
fn hf_sep(wp: &Wp, footer: bool) -> i32 {
    let e = wp.ed_ref();
    crate::fmt::state_at(&e.doc, e.cursor).hf_sep[footer as usize]
}

/// The entries of the list Headers (`base` 0), Footers (2) or Watermarks
/// (4): A and B open the small box of each; the space below the header
/// (above the footer) is typed in place.
fn hf_list(base: u8) -> Box<Form> {
    let ab = |key: char, which: u8| item(key, crate::doc::hf_name(which), |_| vec![], Edit::Sub(Rc::new(move |wp| Box::new(HfBox::new(wp, which)))));
    let mut items = vec![ab('A', base), ab('B', base + 1)];
    if base < 4 {
        let footer = base == 2;
        items.push(item(
            'S',
            if footer { "~Space Above Footer:" } else { "~Space Below Header:" },
            move |wp| vec![crate::doc::fmt_inches(hf_sep(wp, footer))],
            Edit::Fields(Rc::new(move |wp, v| {
                if let Some(d) = v.first().and_then(|v| crate::doc::parse_measure(v)).filter(|d| (0..=12000).contains(d) && *d != hf_sep(wp, footer)) {
                    wp.ed().insert_format(Code::Fmt(crate::fmt::Fmt::HfSep { footer, dist: d }));
                }
            })),
        ));
    }
    Form::new(["Headers", "Footers", "Watermarks"][(base / 2).min(2) as usize], items)
}

/// Format (Shift-F8), 5 in the 6.2 interface: one box with the lists
/// Headers, Footers and Watermarks, as 6.2 has it.  The number of a list
/// opens it in place; its entries open the box of Header A and so on.
pub fn hfw_box() -> Box<dyn Screen> {
    let list = |key: char, label: &'static str, base: u8| item(key, label, |_| vec![], Edit::Sub(Rc::new(move |_| -> Box<dyn Screen> { hf_list(base) })));
    let items = vec![list('1', "~Headers", 0), list('2', "~Footers", 2), list('3', "~Watermarks", 4)];
    let mut form = Form::new("Header/Footer/Watermark", items);
    form.inline = vec![('1', hf_list(0)), ('2', hf_list(2)), ('3', hf_list(4))];
    form.inline_typed = true;
    ok_cancel(form)
}

/// The header, footer or watermark `which` that Edit takes: the nearest
/// before the cursor, else the first after it (Off codes skipped).
fn find_hf(wp: &Wp, which: u8) -> Option<usize> {
    let e = wp.ed_ref();
    let is = |x: &El| matches!(x, El::Code(Code::HeadFoot { which: w, occ, .. }) if *w == which && *occ != Occurrence::Discontinue);
    let cur = e.cursor.min(e.doc.els.len());
    (0..cur).rev().find(|&i| is(&e.doc.els[i])).or_else(|| (cur..e.doc.els.len()).find(|&i| is(&e.doc.els[i])))
}

const OCC: [(Occurrence, &str); 3] = [(Occurrence::Every, "~All Pages"), (Occurrence::Even, "E~ven Pages"), (Occurrence::Odd, "~Odd Pages")];

/// The places of the focus in `HfBox`: the three radio buttons, then the
/// buttons.
const HF_CREATE: usize = 3;
const HF_EDIT: usize = 4;
const HF_OFF: usize = 5;
const HF_CANCEL: usize = 6;

/// The small box of Header A (B, Footer A…): on which pages, and Create,
/// Edit, Off or Cancel, as 6.2 has it.
pub struct HfBox {
    which: u8,
    occ: usize,
    focus: Focus,
}

impl HfBox {
    pub fn new(wp: &Wp, which: u8) -> HfBox {
        // (the pages of the one Edit would take)
        let occ = find_hf(wp, which)
            .and_then(|i| match &wp.ed_ref().doc.els[i] {
                El::Code(Code::HeadFoot { occ, .. }) => OCC.iter().position(|o| o.0 == *occ),
                _ => None,
            })
            .unwrap_or(0);
        HfBox { which, occ, focus: Focus::new(HF_CREATE) }
    }

    /// Create (a new one, from the cursor on) or Edit (the one before the
    /// cursor, or the first after it; none: a message).  The text of the header is typed on the
    /// screen of its own; F7 there goes back to the text, as in 6.2.
    fn open(&self, wp: &mut Wp, edit: bool) -> Outcome {
        let (which, occ) = (self.which, OCC[self.occ].0);
        let name = crate::doc::hf_name(which);
        if let Some(idx) = find_hf(wp, which).filter(|_| edit) {
            let els = match &wp.ed_ref().doc.els[idx] {
                El::Code(Code::HeadFoot { els, .. }) => els.clone(),
                _ => vec![],
            };
            wp.ed().cursor = idx + 1;
            crate::subedit::open(wp, name, els, false, move |wp, els| {
                let e = wp.ed();
                e.snapshot();
                if let Some(El::Code(Code::HeadFoot { els: old, occ: o, .. })) = e.doc.els.get_mut(idx) {
                    *old = els;
                    *o = occ;
                }
                e.modified = true;
                e.relayout();
                wp.close_menus();
                wp.after_edit();
            });
            return Outcome::Close;
        }
        // (Edit with none there: the message, as the 5.1 menu says it)
        if edit {
            wp.flash(&format!("ERROR: {name} not found"));
            return Outcome::Keep;
        }
        crate::subedit::open(wp, name, vec![], false, move |wp, els| {
            wp.ed().insert_code(Code::HeadFoot { which, occ, els });
            wp.close_menus();
            wp.after_edit();
        });
        Outcome::Close
    }

    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        match k {
            0..=2 => {
                self.occ = k;
                self.focus.at = k;
                Outcome::Keep
            }
            HF_CREATE => self.open(wp, false),
            HF_EDIT => self.open(wp, true),
            HF_OFF => {
                wp.ed().insert_code(Code::HeadFoot { which: self.which, occ: Occurrence::Discontinue, els: vec![] });
                wp.after_edit();
                Outcome::Close
            }
            _ => Outcome::Close,
        }
    }
}

const HF_BUTTONS: [(&str, usize); 4] = [("~Create", HF_CREATE), ("~Edit", HF_EDIT), ("O~ff", HF_OFF), ("Cancel", HF_CANCEL)];

impl Screen for HfBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn full_screen(&self) -> bool {
        false
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.focus.key(i, 7) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Exit) => self.press(wp, HF_CREATE),
            Input::Func(Func::Enter) | Input::Char(' ') => {
                // (Enter on a radio button: Create, the default button)
                let k = if self.focus.at < 3 { if *i == Input::Char(' ') { self.focus.at } else { HF_CREATE } } else { self.focus.at };
                self.press(wp, k)
            }
            Input::Char(c @ '1'..='3') => {
                let k = *c as usize - '1' as usize;
                self.press(wp, k)
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                let mn = |l: &str| l.split_once('~').and_then(|(_, r)| r.chars().next()).map(|c| c.to_ascii_lowercase());
                if let Some(k) = OCC.iter().position(|o| mn(o.1) == Some(lc)) {
                    return self.press(wp, k);
                }
                match HF_BUTTONS.iter().find(|b| mn(b.0) == Some(lc)) {
                    Some(b) => self.press(wp, b.1),
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (39, 8);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, crate::doc::hf_name(self.which));
        let mut cur = None;
        for (k, o) in OCC.iter().enumerate() {
            let r = y + 2 + k;
            g.text(x + 4, r, &format!("{}. ", k + 1), dlg::MN);
            let c = g.text(x + 7, r, if self.occ == k { "(■) " } else { "( ) " }, dlg::BOX);
            dlg::label(g, c, r, o.1, self.focus.is(k));
            if self.focus.is(k) {
                cur = Some((x + 8, r));
            }
            wp.hit(r, x + 1, x + w - 1, HitAction::Select(k));
        }
        let by = y + h - 2;
        let mut c = x + 3;
        for (label, k) in HF_BUTTONS {
            let e = dlg::button_hit(wp, g, c, by, label, self.focus.is(k), Some(HitAction::Select(k)));
            if self.focus.is(k) {
                cur = Some((c + 1, by));
            }
            c = e + 2;
        }
        g.cursor = cur;
    }
}

// ============================================================ Page Format

/// The index range of the page the cursor is on (from its first line to
/// the cursor).
fn page_start(wp: &Wp) -> usize {
    let e = wp.ed_ref();
    if e.layout.lines.is_empty() {
        return 0;
    }
    let li = e.layout.line_of(e.cursor);
    let pg = e.layout.lines[li].page;
    e.layout.lines.iter().find(|l| l.page == pg).map_or(0, |l| l.start)
}

/// The end of the run of format codes that starts at `from` (the codes
/// at the top of a page or paragraph that the cursor stands before, as
/// after Home, Home, Home, Up): what is in force on the page counts them.
fn run_end(els: &[El], from: usize) -> usize {
    let mut k = from.min(els.len());
    while matches!(els.get(k), Some(El::Code(Code::Fmt(_) | Code::LRMargin { .. } | Code::TBMargin { .. } | Code::HeadFoot { .. } | Code::CenterPage))) {
        k += 1;
    }
    k
}

/// The format in force on the page of the cursor, the codes right after
/// the cursor counted (see `run_end`).
pub(crate) fn page_state(wp: &Wp) -> crate::fmt::FmtState {
    let e = wp.ed_ref();
    crate::fmt::state_at(&e.doc, run_end(&e.doc.els, e.cursor))
}

/// The Force code of the page of the cursor (Odd: true), if it has one:
/// before the cursor on its page, or among the codes right after it.
fn force_at(wp: &Wp) -> Option<(usize, bool)> {
    let e = wp.ed_ref();
    let from = page_start(wp).min(e.doc.els.len());
    let to = run_end(&e.doc.els, e.cursor).max(from);
    (from..to).rev().find_map(|i| match &e.doc.els[i] {
        El::Code(Code::Fmt(crate::fmt::Fmt::Force { odd })) => Some((i, *odd)),
        _ => None,
    })
}

/// Take away the codes `is` takes among the codes right after the cursor
/// (see `run_end`): a new value given in a 6.2 box is not overruled by an
/// old code standing there.
pub(crate) fn drop_after(wp: &mut Wp, is: impl Fn(&Code) -> bool) {
    let e = wp.ed();
    let (from, to) = (e.cursor.min(e.doc.els.len()), run_end(&e.doc.els, e.cursor));
    if !(from..to).any(|i| matches!(&e.doc.els[i], El::Code(c) if is(c))) {
        return;
    }
    e.snapshot();
    let mut i = from;
    let mut end = to;
    while i < end {
        if matches!(&e.doc.els[i], El::Code(c) if is(c)) {
            e.doc.els.remove(i);
            end -= 1;
        } else {
            i += 1;
        }
    }
    e.dirty();
}

/// Page Format, Center Current Page and Center Pages in the 6.2 box: the
/// value with the codes right after the cursor counted; a check taken
/// away removes the [Center Pg] code of the page, as the box shows it.
pub fn center_items(items: &mut [Item]) {
    use crate::fmt::Fmt;
    for it in items.iter_mut() {
        match it.key {
            '2' => {
                it.edit = Edit::YesNo(Rc::new(|wp, y| {
                    if y {
                        wp.ed().insert_format(Code::CenterPage);
                    } else {
                        let from = page_start(wp);
                        let e = wp.ed();
                        let pg = e.layout.lines.get(e.layout.line_of(e.cursor)).map_or(0, |l| l.page);
                        let to = e.layout.lines.iter().filter(|l| l.page == pg).map(|l| l.end).max().unwrap_or(from);
                        let to = to.max(run_end(&e.doc.els, e.cursor)).min(e.doc.els.len());
                        if let Some(i) = (from..to).rev().find(|&i| matches!(e.doc.els[i], El::Code(Code::CenterPage))) {
                            e.snapshot();
                            e.doc.els.remove(i);
                            if i < e.cursor {
                                e.cursor -= 1;
                            }
                            e.dirty();
                        }
                    }
                }));
            }
            '3' => {
                it.value = Rc::new(|wp| vec![if page_state(wp).center_pages { "Yes".into() } else { "No".into() }]);
                it.edit = Edit::YesNo(Rc::new(|wp, y| {
                    if y != page_state(wp).center_pages {
                        drop_after(wp, |c| matches!(c, Code::Fmt(Fmt::CenterPages(_))));
                        let e = wp.ed_ref();
                        if crate::fmt::state_at(&e.doc, e.cursor).center_pages != y {
                            wp.ed().insert_format(Code::Fmt(Fmt::CenterPages(y)));
                        }
                    }
                }));
            }
            // (a drop-down, as 6.2 has it: `[Long Edge  ↕]`)
            '8' => {
                it.value = Rc::new(|wp| vec![dropdown(crate::pagex::DUPLEX[page_state(wp).duplex.min(2) as usize], 11)]);
                it.edit = Edit::Choice(vec!["~None", "~Long Edge", "~Short Edge"], Rc::new(|wp, k| {
                    if page_state(wp).duplex != k as u8 {
                        crate::pagex::put_page_code(wp, crate::fmt::Fmt::Duplex(k as u8));
                    }
                }));
            }
            _ => {}
        }
    }
}

/// The value of a drop-down list of a 6.2 box: `[None       ↕]`, the
/// choice in `w` columns.
pub fn dropdown(v: &str, w: usize) -> String {
    format!("[{v:<w$}↕]")
}

/// Take away the Force code at `i`.
fn remove_force(wp: &mut Wp, i: usize) {
    let e = wp.ed();
    e.snapshot();
    e.doc.els.remove(i);
    if i < e.cursor {
        e.cursor -= 1;
    }
    if let Some(b) = e.block_anchor.as_mut().filter(|b| **b > i) {
        *b -= 1;
    }
    e.dirty();
}

/// Page Format, F. Force Page as 6.2 has it: radio buttons Odd, Even, New
/// and None in two columns.  New starts a new page at the cursor (a hard
/// page); None takes away the Force code of the page.
pub fn force_item(it: &mut Item) {
    it.value = Rc::new(|wp| vec![match force_at(wp) {
        Some((_, true)) => "Odd".into(),
        Some((_, false)) => "Even".into(),
        None => "None".into(),
    }]);
    it.edit = Edit::Choice(
        vec!["~Odd", "~Even", "Ne~w", "~None"],
        Rc::new(|wp, k| match k {
            0 | 1 => {
                if force_at(wp).map(|f| f.1) != Some(k == 0) {
                    if let Some((i, _)) = force_at(wp) {
                        remove_force(wp, i);
                    }
                    wp.ed().insert_format(Code::Fmt(crate::fmt::Fmt::Force { odd: k == 0 }));
                }
            }
            2 => wp.ed().insert_code(Code::HPg),
            _ => {
                if let Some((i, _)) = force_at(wp) {
                    remove_force(wp, i);
                }
            }
        }),
    );
}

/// Page Format, 6. Subdivide Page...: the box of 6.2 (Number of Columns,
/// Number of Rows, with spinners; Off, OK, Cancel).
pub fn subdivide_item(it: &mut Item) {
    it.labels = vec!["Subdivide P~age..."];
    it.value = Rc::new(|_| vec![]);
    it.edit = Edit::Sub(Rc::new(|wp| Box::new(SubdivBox::new(wp))));
}

/// The places of the focus in `SubdivBox`.
const SD_OFF: usize = 2;
const SD_OK: usize = 3;
const SD_CANCEL: usize = 4;

pub struct SubdivBox {
    vals: [u32; 2],
    /// the number being typed (which, text, the first key replaces)
    field: Option<(usize, String, bool)>,
    focus: Focus,
}

impl SubdivBox {
    fn new(wp: &Wp) -> SubdivBox {
        let (c, r) = page_state(wp).subdiv.unwrap_or((1, 1));
        SubdivBox { vals: [c, r], field: None, focus: Focus::new(SD_OK) }
    }
    fn stop(&mut self) {
        if let Some((k, t, _)) = self.field.take() {
            if let Ok(n) = t.trim().parse::<u32>() {
                self.vals[k] = n.clamp(1, 32);
            }
        }
    }
    fn set(&self, wp: &mut Wp, v: Option<(u32, u32)>) {
        if page_state(wp).subdiv != v {
            crate::pagex::put_page_code(wp, crate::fmt::Fmt::Subdivide(v));
            wp.after_edit();
        }
    }
    fn press(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        self.stop();
        match k {
            0 | 1 => {
                self.focus.at = k;
                self.field = Some((k, self.vals[k].to_string(), true));
            }
            SD_OFF => {
                self.set(wp, None);
                return Outcome::Close;
            }
            SD_OK => {
                let (c, r) = (self.vals[0], self.vals[1]);
                self.set(wp, ((c, r) != (1, 1)).then_some((c, r)));
                return Outcome::Close;
            }
            SD_CANCEL => return Outcome::Close,
            // the arrows: 10 + 2 × number (+ 1: ▼)
            n @ 10..=13 => {
                let i = (n - 10) / 2;
                self.vals[i] = if n % 2 == 0 { self.vals[i] + 1 } else { self.vals[i].saturating_sub(1) }.clamp(1, 32);
            }
            _ => {}
        }
        Outcome::Keep
    }
}

impl Screen for SubdivBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn full_screen(&self) -> bool {
        false
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some((k, t, fresh)) = &mut self.field {
            let k = *k;
            match i {
                Input::Char(c) if c.is_ascii_digit() => {
                    if *fresh {
                        t.clear();
                        *fresh = false;
                    }
                    if t.len() < 2 {
                        t.push(*c);
                    }
                    return Outcome::Keep;
                }
                Input::Func(Func::Backspace) => {
                    *fresh = false;
                    t.pop();
                    return Outcome::Keep;
                }
                Input::Func(f @ (Func::Up | Func::Down)) => {
                    let n = t.trim().parse::<u32>().unwrap_or(self.vals[k]);
                    *t = if *f == Func::Up { n + 1 } else { n.saturating_sub(1) }.clamp(1, 32).to_string();
                    *fresh = true;
                    return Outcome::Keep;
                }
                Input::Func(Func::Enter | Func::Tab) => {
                    self.stop();
                    self.focus.at = if k == 0 { 1 } else { SD_OK };
                    return Outcome::Keep;
                }
                Input::Func(Func::Cancel | Func::Esc) => {
                    self.field = None;
                    return Outcome::Keep;
                }
                _ => self.stop(),
            }
        }
        if self.focus.key(i, 5) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Exit) => self.press(wp, SD_OK),
            Input::Func(Func::Enter) | Input::Char(' ') => self.press(wp, self.focus.at),
            // (the numbers, and the mnemonics the labels show: Columns, Rows, Off)
            Input::Char('1') => self.press(wp, 0),
            Input::Char('2') => self.press(wp, 1),
            Input::Char(c) if c.eq_ignore_ascii_case(&'c') => self.press(wp, 0),
            Input::Char(c) if c.eq_ignore_ascii_case(&'r') => self.press(wp, 1),
            Input::Char(c) if c.eq_ignore_ascii_case(&'f') => self.press(wp, SD_OFF),
            _ => Outcome::Keep,
        }
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.press(wp, n)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (37, 7);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Subdivide Page");
        let nums = self.field.is_none();
        let mut cur = None;
        for (k, label) in ["Number of ~Columns:", "Number of ~Rows:"].into_iter().enumerate() {
            let r = y + 2 + k;
            if nums {
                g.text(x + 2, r, &format!("{}. ", k + 1), dlg::MN);
            }
            dlg::label(g, x + 5, r, label, nums && self.focus.is(k));
            // (the label and the number: a click types the number; the arrows have hits of their own)
            wp.hit(r, x + 2, x + 33, HitAction::Select(k));
            let v = match &self.field {
                Some((f, t, _)) if *f == k => {
                    cur = Some((x + 28 + t.chars().count(), r));
                    t.clone()
                }
                _ => self.vals[k].to_string(),
            };
            g.text(x + 28, r, &v, dlg::BOX);
            g.text(x + 33, r, "▲▼", dlg::BOX);
            wp.hit(r, x + 33, x + 34, HitAction::Select(10 + 2 * k));
            wp.hit(r, x + 34, x + 35, HitAction::Select(11 + 2 * k));
            if nums && self.focus.is(k) {
                cur = Some((x + 5, r));
            }
        }
        let by = y + h - 2;
        let row = [(SD_OFF, "O~ff"), (SD_OK, "OK"), (SD_CANCEL, "Cancel")];
        let lit = |k: usize| self.field.is_none() && self.focus.is(k);
        let at = dlg::buttons(wp, g, x + w - 1, by, &row.map(|(k, label)| dlg::Btn::hit(label, lit(k), Some(HitAction::Select(k)))));
        for ((k, label), c) in row.into_iter().zip(at) {
            if lit(k) {
                cur = Some((c + (dlg::button_w(label) - dlg::width(label)) / 2, by));
            }
        }
        g.cursor = cur;
    }
}

// ========================================================= Columns/Tables

/// Alt-F7 in the 6.2 interface: the box Columns/Tables as 6.2 has it,
/// Tables with Create, Edit, Join, Split, Calculate All (Reformat All
/// Numbers dim), Floating Cell with Create and Edit.  The work is done by
/// the table functions of tables.rs and tblops.rs.  In a table too, as in
/// 6.2 (the focus on OK; 2 opens Tables with the focus on Edit, so that
/// Alt-F7, 2, Enter is Table Edit); the 5.1 interface is as before.
pub fn columns_tables(wp: &mut Wp) {
    if !dlg::on() {
        crate::tables::columns_tables_menu(wp);
        return;
    }
    use crate::screens::MenuLine;
    let in_table = crate::tables::table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_some();
    let m = MenuLine::new(&["~Columns...", "~Tables", "~Math", "~Floating Cell...", "~Spreadsheet"], |wp, k| match k {
            0 => Some(crate::columns::open(wp)),
            1 => Some(tables62()),
            2 => Some(crate::math::math_columns_menu()),
            3 => Some(crate::math::floating_cell(wp)),
            _ => Some(crate::sheet::spreadsheet_menu()),
        })
        .title62("Columns/Tables");
    wp.push(if in_table { m.start_in('2', 1) } else { m });
}

/// Columns/Tables, 2 Tables: 1 Create, 2 Edit, 3 Join, 4 Split, 5
/// Calculate All (6 Reformat All Numbers: not in this program).
fn tables62() -> Box<dyn Screen> {
    use crate::screens::MenuLine;
    MenuLine::new(&["~Create...", "~Edit...", "~Join", "~Split", "Calculate ~All"], |wp, k| {
        match k {
            0 if wp.ed_ref().block_range().is_some_and(|(a, b)| a < b) => Some(crate::tables::tblops::from_block_menu()),
            0 => Some(crate::tables::tblbox::create_box()),
            // (outside a table: the table before the cursor, else the one after it)
            1 if crate::tables::to_table_for_edit(wp) => Some(Box::new(crate::tables::TableEdit::default()) as Box<dyn Screen>),
            2 | 3 => {
                crate::tables::tblops::join_or_split(wp, k == 3);
                None
            }
            4 => {
                crate::math::recalc(wp, false);
                None
            }
            _ => {
                wp.flash("ERROR: Not in a table");
                None
            }
        }
    })
    .title62("Tables")
}

// =============================================================== Graphics

/// Alt-F9, 2 Graphics Lines in the 6.2 interface: Create (the box Create
/// Graphics Line, either direction), Edit (Select Graphics Line To Edit),
/// Styles (the document's own line styles), as 6.2 has them (gline62.rs).
pub fn lines62() -> Box<dyn Screen> {
    use crate::screens::MenuLine;
    MenuLine::new(&["~Create...", "~Edit...", "St~yles..."], |wp, k| match k {
        0 => Some(crate::gline62::line_box(wp, None)),
        1 => Some(crate::gline62::select_box(wp)),
        _ => Some(crate::linefill_ui::line_styles_screen(wp)),
    })
    .title62("Graphics Lines")
}

/// Alt-F9, 3 Borders in the 6.2 interface: Paragraph, Page, Column, and
/// Styles (a border made and saved under a name of the document's own).
pub fn borders62() -> Box<dyn Screen> {
    use crate::screens::MenuLine;
    // (the boxes of 6.2: Create Paragraph Border..., Border Styles; border62.rs)
    MenuLine::new(&["~Paragraph...", "P~age...", "~Column...", "~Styles..."], |wp, k| {
        Some(match k {
            0 => crate::border62::para_box(wp),
            1 => crate::border62::page_box(wp),
            2 => crate::border62::col_box(wp),
            _ => crate::border62::styles_box(wp),
        })
    })
    .title62("Borders")
}

/// Alt-F9, 4 Fill Styles: the box Fill Styles of 6.2, where the
/// document's own fills are made, edited and deleted.
pub fn fill_styles62(wp: &Wp) -> Box<dyn Screen> {
    // (the box Fill Styles of 6.2, shared with Table Lines, Fill)
    crate::tables::fillsel62::fill_styles_box(wp, None, None)
}
