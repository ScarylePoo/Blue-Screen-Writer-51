//! Outline editing of 6.x: the Outline Bar (View, Outline Bar), Outline
//! Edit (Ctrl-O) and the collapsed view of an outline.
//!
//! An outline is what 5.1 has: paragraphs that start with a paragraph
//! number (`[Par Num]`), numbered by level; the text between them is body
//! text.  A family is a numbered paragraph with everything below it.
//!
//! Collapsing (Show levels 1–8, Hide Body Text) is a way of looking at
//! one document, kept with the open document and never saved: the
//! elements that are not shown get a flag, the layout of the edit screen
//! gives flagged text no room, and the cursor glides over it as over
//! hidden text.  Everything else — saving, exporting, printing — works on
//! the document, which is whole.
//!
//! Hide Family (`-`) is kept in the document: a mark behind the number of
//! the item; what stands under that item is not shown and not printed.
//!
//! How the flags reach the layout: `Editor::relayout` (and the page
//! building of Page Mode) announce the flags of their document for the
//! time of the call (`View::scope`); where the layout works on a copy
//! with the paragraph numbers written out, the flags are carried over to
//! the copy (`for_virtual`, `for_flat`); `layout_lines` asks for the flags
//! of the very element list it is laying out (`hidden_for`).  A layout
//! of any other document never sees them.

use crate::doc::*;
use crate::editor::Editor;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::styles::{family_range, par_num_level};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

// ------------------------------------------------------------ the view

/// How one open document's outline is shown.
#[derive(Default)]
pub struct View {
    /// Outline items below this level are not shown (0 = all levels,
    /// `NO_ITEMS` = no item at all).
    pub levels: u8,
    /// The body text between the outline items is not shown.
    pub hide_body: bool,
    /// The document the settings were made for (another one: all shown).
    id: String,
    /// The flags, for an element list of this length.
    cache: RefCell<Option<(usize, Rc<Vec<bool>>)>>,
    /// The layout could not show the document collapsed (delayed codes,
    /// binding width): everything is shown again.
    pub refused: bool,
}

/// `View::levels` of Hide Outline of 6.2: only the body text is shown.
pub const NO_ITEMS: u8 = 9;

impl View {
    pub fn on(&self) -> bool {
        self.levels > 0 || self.hide_body
    }

    /// Something of `doc` is folded away: by this view or a hidden family.
    pub fn active(&self, doc: &Document) -> bool {
        self.on() || has_hidden_family(&doc.els)
    }

    /// `begin` for a text of which the editor knows that it has no hidden
    /// family (`Editor::no_family`): with no outline collapsed either,
    /// nothing is folded, and a long text is not read to find that out.
    pub fn begin_known(&mut self, doc: &Document, cursor: usize, no_family: bool) -> Scope {
        if no_family && !self.on() {
            *self.cache.borrow_mut() = None;
            return Scope(None);
        }
        self.begin(doc, cursor)
    }

    /// For every element: is it not shown?  None = everything is shown.
    /// (After a change of the text the flags are made anew; the paragraph
    /// of the cursor is then shown in any case, so that what is being
    /// typed never disappears under the cursor.)
    pub fn flags(&self, doc: &Document, cursor: usize) -> Option<Rc<Vec<bool>>> {
        let mine = self.on() && self.id == doc.id;
        if !mine && !has_hidden_family(&doc.els) {
            return None;
        }
        let (levels, body) = if mine { (self.levels, self.hide_body) } else { (0, false) };
        let mut c = self.cache.borrow_mut();
        if c.as_ref().is_none_or(|x| x.0 != doc.els.len()) {
            *c = Some((doc.els.len(), Rc::new(compute(doc, levels, body, Some(cursor)))));
        }
        c.as_ref().map(|x| x.1.clone()).filter(|f| !f.is_empty())
    }

    fn set(&mut self, doc: &Document, levels: u8, hide_body: bool) {
        self.levels = levels;
        self.hide_body = hide_body;
        self.id = doc.id.clone();
        self.refused = false;
        *self.cache.borrow_mut() = None;
    }

    /// `Editor::relayout`, first: the flags for the text as it is now.
    pub fn begin(&mut self, doc: &Document, cursor: usize) -> Scope {
        if self.on() && self.id != doc.id {
            self.set(doc, 0, false);
        }
        *self.cache.borrow_mut() = None;
        self.scope(doc, cursor)
    }

    /// Announce the flags of `doc` to the layout until the scope ends.
    pub fn scope(&self, doc: &Document, cursor: usize) -> Scope {
        let Some(f) = self.flags(doc, cursor) else { return Scope(None) };
        USED.with(|u| u.set(false));
        Scope(Some((false, DOC.with(|d| d.replace(Some((doc.els.as_ptr() as usize, doc.els.len(), f)))))))
    }

    /// `Editor::relayout`, last: a layout that did not use the flags shows
    /// everything, so the cursor must not skip anything either.
    pub fn end(&mut self, scope: Scope) {
        let announced = scope.0.is_some();
        drop(scope);
        if announced && !USED.with(|u| u.get()) {
            self.levels = 0;
            self.hide_body = false;
            self.refused = true;
            *self.cache.borrow_mut() = None;
        }
    }
}

type Flags = Option<(usize, usize, Rc<Vec<bool>>)>;

thread_local! {
    /// The document being laid out for the screen: (elements, length, flags).
    static DOC: RefCell<Flags> = const { RefCell::new(None) };
    /// The same for the copy the lines are made from.
    static CUR: RefCell<Flags> = const { RefCell::new(None) };
    static USED: Cell<bool> = const { Cell::new(false) };
}

/// Puts back what was announced before (see `View::scope`).
pub struct Scope(Option<(bool, Flags)>);

impl Drop for Scope {
    fn drop(&mut self) {
        if let Some((cur, old)) = self.0.take() {
            if cur { CUR.with(|c| *c.borrow_mut() = old) } else { DOC.with(|d| *d.borrow_mut() = old) }
        }
    }
}

fn announced(doc: &Document) -> Option<Rc<Vec<bool>>> {
    DOC.with(|d| d.borrow().as_ref().filter(|x| x.0 == doc.els.as_ptr() as usize && x.1 == doc.els.len()).map(|x| x.2.clone()))
}

fn carry(els: &[El], flags: Vec<bool>) -> Scope {
    Scope(Some((true, CUR.with(|c| c.replace(Some((els.as_ptr() as usize, els.len(), Rc::new(flags))))))))
}

/// The layout works on `v`, the copy of `doc` with styles and paragraph
/// numbers written out: what belongs to an element not shown is not shown.
pub fn for_virtual(doc: &Document, v: &crate::styles::Virtual) -> Scope {
    match announced(doc) {
        Some(f) => carry(&v.doc.els, v.src.iter().map(|&k| f.get(k).copied().unwrap_or(false)).collect()),
        None => Scope(None),
    }
}

/// The same for `flat`, the copy the pages are built from
/// (`styles::flat_document`: the written-out copy without its style codes).
pub fn for_flat(doc: &Document, flat: &Document) -> Scope {
    let Some(f) = announced(doc) else { return Scope(None) };
    let Some(v) = crate::styles::virtual_stream(doc) else { return Scope(None) };
    let flags: Vec<bool> = v.doc.els.iter().zip(&v.src).filter(|(e, _)| !matches!(e, El::Code(Code::StyleOn(_) | Code::StyleOff(_) | Code::OpenStyle(_)))).map(|(_, &k)| f.get(k).copied().unwrap_or(false)).collect();
    if flags.len() != flat.els.len() {
        return Scope(None);
    }
    carry(&flat.els, flags)
}

/// `layout_lines`: the flags of the element list being laid out.
pub fn hidden_for(els: &[El]) -> Option<Rc<Vec<bool>>> {
    let f = CUR.with(|c| c.borrow().as_ref().filter(|x| x.0 == els.as_ptr() as usize && x.1 == els.len()).map(|x| x.2.clone()))?;
    USED.with(|u| u.set(true));
    Some(f)
}

/// Does a flagged element lose its place on the screen?  Text and what
/// belongs to one line does; codes that go on working behind the
/// paragraph (fonts, margins, a page break) are processed as always.
pub fn takes_room(e: &El) -> bool {
    match e {
        El::Ch(_) => true,
        El::Code(Code::Fmt(f)) => f.occupies_space(),
        El::Code(c) => matches!(
            c,
            Code::HRt
                | Code::Tab
                | Code::Indent
                | Code::DblIndent
                | Code::MarRel
                | Code::HardSpace
                | Code::HardHyphen
                | Code::SoftHyphen
                | Code::Center
                | Code::CenterDot
                | Code::FlushRight
                | Code::FlushRightDot
                | Code::Merge(_)
                | Code::MathOp(_)
                | Code::Mark(Mark::Ref { .. })
                | Code::Note { .. }
                | Code::Comment(_)
                | Code::DateCode(_)
                | Code::GBox(_)
                | Code::GLine(_)
        ),
    }
}

pub(crate) fn is_num(e: &El) -> bool {
    matches!(e, El::Code(Code::ParNum(_)))
}

/// What marks a `Code::Unknown` as the mark of a hidden family.
const FAMILY: &[u8] = b"\0hfam";

fn family_mark() -> El {
    El::Code(Code::Unknown { name: "Hidden Family".into(), data: FAMILY.to_vec() })
}

pub fn is_family_mark(e: &El) -> bool {
    matches!(e, El::Code(Code::Unknown { data, .. }) if data == FAMILY)
}

pub fn has_hidden_family(els: &[El]) -> bool {
    els.iter().any(is_family_mark)
}

/// The end of the paragraph that starts at `s` (behind its return).
fn para_end(els: &[El], s: usize) -> usize {
    els[s.min(els.len())..].iter().position(is_end).map_or(els.len(), |i| s + i + 1)
}

/// What a hidden family hides of `s..t`: from its first sub-level on.  The
/// text right under the item stays on the screen, as in 6.2 (measured).
fn family_hides(els: &[El], s: usize, t: usize) -> usize {
    let mut p = para_end(els, s);
    while p < t {
        let e = para_end(els, p);
        if els[p..e.min(t)].iter().any(is_num) {
            return p;
        }
        p = e;
    }
    t
}

/// What the hidden families hide: the sub-levels of each marked item, to
/// the end of its family.
fn family_ranges(doc: &Document) -> Vec<(usize, usize)> {
    let els = &doc.els;
    (0..els.len()).filter(|&k| is_family_mark(&els[k])).filter_map(|k| family_range(doc, k).map(|(s, t)| (family_hides(els, s, t), t))).filter(|(a, b)| a < b).collect()
}

pub(crate) fn is_end(e: &El) -> bool {
    matches!(e, El::Code(Code::HRt | Code::HPg))
}

/// One paragraph of the outline: its elements `s..e` (with the return
/// that ends it), the paragraph number in it, and whether it may be
/// folded away at all (a table never is).
struct Para {
    s: usize,
    e: usize,
    num: Option<usize>,
    table: bool,
    /// an `[Outline Off]` stands in it
    off: bool,
}

/// The paragraphs of the document; a table is one with what is around it.
fn paras(els: &[El]) -> Vec<Para> {
    let (n, mut v, mut s, mut depth) = (els.len(), vec![], 0, 0usize);
    while s < n {
        let mut p = Para { s, e: s, num: None, table: depth > 0, off: false };
        while p.e < n {
            match &els[p.e] {
                El::Code(Code::TblDef { .. }) => {
                    depth += 1;
                    p.table = true;
                }
                El::Code(Code::TblOff) => {
                    depth = depth.saturating_sub(1);
                    p.table = true;
                }
                El::Code(Code::Row | Code::Cell) => p.table = true,
                El::Code(Code::ParNum(_)) if p.num.is_none() => p.num = Some(p.e),
                El::Code(Code::Outline(false)) => p.off = true,
                _ => {}
            }
            p.e += 1;
            if depth == 0 && is_end(&els[p.e - 1]) {
                break;
            }
        }
        s = p.e;
        v.push(p);
    }
    v
}

/// The flags: outline items below level `levels` (0 = none) with the body
/// text under them, and with `hide_body` all body text of the outline —
/// the text from the first paragraph number to an `[Outline Off]` or the
/// end.  `keep`: the paragraph of this cursor position stays.  Empty when
/// nothing is hidden.
pub fn compute(doc: &Document, levels: u8, hide_body: bool, keep: Option<usize>) -> Vec<bool> {
    let els = &doc.els;
    let n = els.len();
    let fam = family_ranges(doc);
    if levels == 0 && !hide_body && fam.is_empty() || !els.iter().any(is_num) {
        return vec![];
    }
    let mut v = vec![false; n];
    let (mut inside, mut under_hidden, mut any) = (false, false, false);
    for p in paras(els) {
        let in_family = !p.table && fam.iter().any(|&(a, b)| p.s >= a && p.e <= b);
        let hidden = match p.num {
            _ if p.table => false,
            Some(k) => {
                inside = true;
                // (Hide Outline: every item goes, the body text stays)
                under_hidden = levels > 0 && levels < NO_ITEMS && par_num_level(els, k) > levels;
                under_hidden || levels == NO_ITEMS
            }
            None if p.off => false,
            None => inside && (hide_body || under_hidden),
        } || in_family;
        if p.off {
            (inside, under_hidden) = (false, false);
        }
        let kept = keep.is_some_and(|c| (p.s..p.e).contains(&c) || c >= n && p.e == n && !is_end(&els[n - 1]));
        if hidden && !kept {
            v[p.s..p.e].fill(true);
            any = true;
        }
    }
    if any { v } else { vec![] }
}

// --------------------------------------------------------- the hooks

/// Before a key: is it one that only moves the cursor on the edit screen?
pub fn is_move(wp: &Wp, i: &Input) -> bool {
    use Func::*;
    let sel = crate::keys::SEL_KEYS;
    !wp.has_screens()
        && wp.ed_ref().outline_active()
        && match i {
            Input::Func(Left | Right | Up | Down | WordLeft | WordRight | Home | End | PgUp | PgDn | ScreenUp | ScreenDown | ParaUp | ParaDown | ItemLeft | ItemRight | ItemUp | ItemDown | AltHome) => true,
            Input::Func(Other(c)) => (sel..sel + 9).contains(c),
            _ => false,
        }
}

/// Is cursor position `c` inside text that is not shown?  (Also the end
/// of the document behind folded text that has no return.)
fn folded_at(e: &Editor, f: &[bool], c: usize) -> bool {
    let n = e.doc.els.len();
    f.get(c).copied().unwrap_or(false) || c >= n && n > 0 && f[n - 1] && !is_end(&e.doc.els[n - 1])
}

/// The cursor leaves folded text: forward to the next place shown, or
/// back to the last one.  (Reveal Codes shows everything: no limits there.)
pub fn keep_out(e: &mut Editor) {
    if e.reveal || !e.outline.active(&e.doc) {
        return;
    }
    e.ensure_layout();
    let Some(f) = e.outline.flags(&e.doc, e.cursor) else { return };
    let (c, n) = (e.cursor.min(f.len()), f.len());
    if folded_at(e, &f, c) {
        e.cursor = (c..n).find(|&k| !f[k]).or_else(|| (0..c).rev().find(|&k| !f[k])).unwrap_or(0);
    }
}

/// After every key.  A cursor key never ends in text that is not shown;
/// anything else that put the cursor there (a search, Go To, a bookmark,
/// leaving Reveal Codes) gets the paragraph of the cursor shown.
pub fn after_key(wp: &mut Wp, moved: bool) {
    let e = wp.ed();
    if e.reveal || !e.outline_active() {
        return;
    }
    if moved {
        return keep_out(e);
    }
    e.ensure_layout();
    let Some(f) = e.outline.flags(&e.doc, e.cursor) else { return };
    if folded_at(e, &f, e.cursor) {
        e.relayout();
    }
}

/// The document as it prints: without what hidden families hide (None:
/// there are none).
pub fn printed(doc: &Document) -> Option<Document> {
    if !has_hidden_family(&doc.els) {
        return None;
    }
    let f = compute(doc, 0, false, None);
    if f.is_empty() {
        return None;
    }
    let mut d = doc.clone();
    d.els = doc.els.iter().zip(&f).filter(|(e, h)| !**h || !takes_room(e) && !is_num(e)).map(|(e, _)| e.clone()).collect();
    Some(d)
}

/// The document's own layout with nothing folded away (printing).
pub fn whole_layout(e: &Editor) -> Option<crate::layout::Layout> {
    e.outline.flags(&e.doc, e.cursor)?;
    Some(crate::layout::layout(&e.doc, e.metrics()))
}

// ------------------------------------------------------ the commands

/// Key codes of the Outline Bar's buttons (and of the keys of Outline Edit).
pub const KEYS: u16 = 0xC140;
const K_ITEM: u16 = 0;
const K_TEXT: u16 = 1;
const K_LEFT: u16 = 2;
const K_RIGHT: u16 = 3;
const K_UP: u16 = 4;
const K_DOWN: u16 = 5;
const K_ALL: u16 = 6;
/// … + 1 to 8: show that many levels
const K_LEVEL: u16 = 6;
const K_BODY: u16 = 15;
const K_EDIT: u16 = 16;
const K_HIDE: u16 = 17;
const K_SHOW: u16 = 18;
const K_COUNT: u16 = 19;

/// A click on the Outline Bar.
pub fn handle(wp: &mut Wp, code: u16) -> bool {
    if !(KEYS..KEYS + K_COUNT).contains(&code) {
        return false;
    }
    match code - KEYS {
        K_ITEM => to_item(wp),
        K_TEXT => to_text(wp),
        K_LEFT => change_level(wp, -1),
        K_RIGHT => change_level(wp, 1),
        K_UP => move_family(wp, false),
        K_DOWN => move_family(wp, true),
        K_BODY => toggle_body(wp),
        K_EDIT => edit_mode(wp),
        K_HIDE => hide_family(wp),
        K_SHOW => show_family(wp),
        k => show_levels(wp, (k - K_LEVEL) as u8),
    }
    true
}

const NO_OUTLINE: &str = "ERROR: No paragraph number found";

/// The numbered paragraph at or before the cursor: its family's range.
pub(crate) fn family(e: &Editor) -> Option<(usize, usize)> {
    if crate::tables::table_at(&e.doc.els, e.cursor).is_some() {
        return None;
    }
    family_range(&e.doc, e.cursor)
}

/// Replace the text as one step that can be undone; the cursor goes to `cur`.
pub(crate) fn put(wp: &mut Wp, els: Vec<El>, cur: usize) {
    let e = wp.ed();
    e.block_anchor = None;
    e.set_els(els);
    e.cursor = cur.min(e.doc.els.len());
    // (collapsed: what is shown depends on where the cursor is)
    if e.outline.active(&e.doc) {
        e.relayout();
    }
    e.settle_kept();
    wp.after_edit();
}

/// Level left / right: every number of the family at the cursor one
/// level up (`by` = -1) or down (+1).  An automatic number follows the
/// tabs in front of it, so a tab is taken away or put in; a number with
/// a fixed level gets the other level.
pub fn change_level(wp: &mut Wp, by: i8) {
    let e = wp.ed_ref();
    let Some((s, t)) = family(e) else { return wp.flash(NO_OUTLINE) };
    let els = &e.doc.els;
    let nums: Vec<usize> = (s..t).filter(|&k| is_num(&els[k])).collect();
    if nums.iter().any(|&k| !(1..=8).contains(&(par_num_level(els, k) as i8 + by))) {
        return wp.flash(if by < 0 { "The family is on the first level already" } else { "ERROR: There are only eight levels" });
    }
    let (mut new, mut cur) = (els.clone(), e.cursor);
    for &k in nums.iter().rev() {
        match &mut new[k] {
            El::Code(Code::ParNum(Some(l))) => *l = (*l as i8 + by) as u8,
            _ if by > 0 => {
                new.insert(k, El::Code(Code::Tab));
                cur += usize::from(k <= cur);
            }
            _ => {
                // the tab or indent nearest to the number
                let Some(t) = (0..k).rev().take_while(|&i| !is_end(&new[i])).find(|&i| matches!(new[i], El::Code(Code::Tab | Code::Indent | Code::DblIndent))) else { continue };
                new.remove(t);
                cur -= usize::from(t < cur);
            }
        }
    }
    put(wp, new, cur);
}

/// Move the family at the cursor before the family above it on the same
/// level, or behind the one below it.  It stays inside its own family:
/// a number of a higher level is not passed.
pub fn move_family(wp: &mut Wp, down: bool) {
    let e = wp.ed_ref();
    let Some((s, t)) = family(e) else { return wp.flash(NO_OUTLINE) };
    let els = &e.doc.els;
    let num_of = |a: usize| (a..els.len()).take_while(|&k| k == a || !is_end(&els[k - 1])).find(|&k| is_num(&els[k]));
    let Some(level) = num_of(s).map(|k| par_num_level(els, k)) else { return wp.flash(NO_OUTLINE) };
    // the two families that change places: a..b and b..c
    let (a, b, c) = if down {
        match num_of(t).filter(|_| t < els.len()).map(|k| par_num_level(els, k)) {
            Some(l) if l == level => (s, t, family_range(&e.doc, t).map_or(els.len(), |r| r.1)),
            _ => return wp.flash("The family is the last one on its level"),
        }
    } else {
        let mut p = s;
        loop {
            if p == 0 {
                return wp.flash("The family is the first one on its level");
            }
            p = els[..p - 1].iter().rposition(is_end).map_or(0, |i| i + 1);
            match num_of(p).map(|k| par_num_level(els, k)) {
                Some(l) if l == level => break,
                Some(l) if l < level => return wp.flash("The family is the first one on its level"),
                _ => {}
            }
        }
        (p, s, t)
    };
    // (never a cut through a table)
    let whole_tables = |r: std::ops::Range<usize>| els[r.clone()].iter().filter(|x| matches!(x, El::Code(Code::TblDef { .. }))).count() == els[r].iter().filter(|x| matches!(x, El::Code(Code::TblOff))).count();
    if crate::tables::table_at(els, a).is_some() || !whole_tables(a..b) || !whole_tables(b..c) {
        return wp.flash(NO_OUTLINE);
    }
    // codes that open the outline stay in front of whatever comes first
    let a = a + els[a..b].iter().take_while(|x| matches!(x, El::Code(Code::Outline(_) | Code::ParNumDef(_)))).count();
    let (mut first, mut second) = (els[a..b].to_vec(), els[b..c].to_vec());
    // the last paragraph of the document has no return: it gets one, and
    // the paragraph that is last now gives its own away
    let attr = |x: &El| x.code().is_some_and(|c| c.attr().is_some());
    if second.iter().rfind(|x| !attr(x)).is_some_and(|x| !is_end(x)) {
        second.push(El::Code(Code::HRt));
        if let Some(k) = first.iter().rposition(|x| !attr(x)).filter(|&k| first[k] == El::Code(Code::HRt)) {
            first.remove(k);
        }
    }
    // (counted without the attribute codes: those change)
    let count = |v: &[El]| v.iter().filter(|x| !attr(x)).count();
    let cur = e.cursor;
    let left = count(&els[..cur]);
    let left = if (b..c).contains(&cur) || cur == c && !down {
        left - count(&els[a..b])
    } else if (a..b).contains(&cur) {
        left + count(&second)
    } else {
        left
    };
    // (every letter keeps its attributes, those behind the two as well)
    let on = |p: usize| crate::editor::attrs_open(&e.doc, p);
    let was = on(cur);
    let mut new = els[..a].to_vec();
    new.extend(crate::editor::attrs_flow(&[(on(b), second), (on(a), first)], on(a), on(c)));
    new.extend_from_slice(&els[c..]);
    // the cursor behind the same element, with the attributes it had
    let mut cur = new.iter().enumerate().filter(|(_, x)| !attr(x)).nth(left).map_or(new.len(), |(i, _)| i);
    let mut set = crate::editor::attrs_open(&crate::doc::Document { els: new[..cur].to_vec(), nest_start: e.doc.nest_start.clone(), ..Default::default() }, cur);
    let mut k = cur;
    while set != was && k > 0 && attr(&new[k - 1]) {
        k -= 1;
        if let Some((a, o)) = new[k].code().and_then(|c| c.attr()) {
            set.set(a, !o);
        }
    }
    if set == was {
        cur = k;
    }
    put(wp, new, cur);
}

/// `-`: the sub-levels of the item of the cursor (with their body text) are
/// hidden, not deleted; the text right under the item stays.  It stays hidden in the saved document
/// and does not print.
pub fn hide_family(wp: &mut Wp) {
    let e = wp.ed_ref();
    let Some((s, t)) = family(e) else { return wp.flash(NO_OUTLINE) };
    let els = &e.doc.els;
    let he = para_end(els, s);
    if els[s..he].iter().any(is_family_mark) {
        return wp.flash("The family is hidden already (+ shows it)");
    }
    let hides = family_hides(els, s, t);
    if hides >= t {
        return wp.flash("There is nothing under this item to hide");
    }
    let Some(k) = (s..he).find(|&k| is_num(&els[k])) else { return wp.flash(NO_OUTLINE) };
    let mut new = els.clone();
    new.insert(k + 1, family_mark());
    // (the cursor out of what is hidden: onto the item)
    let cur = if e.cursor >= hides { he } else { e.cursor + usize::from(e.cursor > k) };
    put(wp, new, cur);
    wp.message = Some("The family is hidden, not deleted (+ shows it)".into());
}

/// `+`: the hidden family of the item at the cursor is shown again.
pub fn show_family(wp: &mut Wp) {
    let e = wp.ed_ref();
    let Some((s, _)) = family(e) else { return wp.flash(NO_OUTLINE) };
    let els = &e.doc.els;
    let Some(m) = (s..para_end(els, s)).find(|&k| is_family_mark(&els[k])) else { return wp.flash("The family is not hidden") };
    let mut new = els.clone();
    new.remove(m);
    let cur = e.cursor - usize::from(e.cursor > m);
    put(wp, new, cur);
}

/// The paragraph of the cursor (outside tables): start and end.
pub(crate) fn cursor_para(e: &Editor) -> Option<(usize, usize)> {
    let els = &e.doc.els;
    if crate::tables::table_at(els, e.cursor).is_some() {
        return None;
    }
    let s = para_from(els, e.cursor);
    Some((s, para_to(els, s)))
}

/// Where the paragraph of `at` (outside tables) starts: a table in front
/// of it is none of it.
pub(crate) fn para_from(els: &[El], at: usize) -> usize {
    els[..at.min(els.len())].iter().rposition(|e| is_end(e) || *e == El::Code(Code::TblOff)).map_or(0, |i| i + 1)
}

/// Where the paragraph from `s` on ends: behind its return, or in front
/// of a table.
pub(crate) fn para_to(els: &[El], s: usize) -> usize {
    let stop = els[s..].iter().position(|e| is_end(e) || matches!(e, El::Code(Code::TblDef { .. })));
    stop.map_or(els.len(), |i| s + i + usize::from(is_end(&els[s + i])))
}

/// `#`: the paragraph of the cursor becomes an outline item — a number
/// (its level follows the tabs in front of it) and an indent.
pub fn to_item(wp: &mut Wp) {
    let e = wp.ed_ref();
    let Some((s, t)) = cursor_para(e) else { return wp.flash(crate::outline62::IN_TABLE) };
    let els = &e.doc.els;
    if els[s..t].iter().any(is_num) {
        return wp.flash("The paragraph has a number already");
    }
    // behind the tabs and codes the paragraph starts with
    let at = (s..t).find(|&k| !matches!(els[k], El::Code(Code::Tab)) && !crate::editor::is_invisible(&els[k])).unwrap_or(t);
    let mut new = els.clone();
    new.splice(at..at, [El::Code(Code::ParNum(None)), El::Code(Code::Indent)]);
    let cur = e.cursor + if e.cursor >= at { 2 } else { 0 };
    put(wp, new, cur.max(at + 2));
}

/// `T`: the outline item of the cursor becomes body text — its number
/// (and the indent behind it) is taken away.
pub fn to_text(wp: &mut Wp) {
    let e = wp.ed_ref();
    let Some((s, t)) = cursor_para(e) else { return wp.flash(NO_OUTLINE) };
    let els = &e.doc.els;
    let Some(k) = (s..t).find(|&k| is_num(&els[k])) else { return wp.flash(NO_OUTLINE) };
    let end = k + 1 + usize::from(matches!(els.get(k + 1), Some(El::Code(Code::Indent))));
    let mut new = els.clone();
    new.drain(k..end);
    let cur = if e.cursor >= end { e.cursor - (end - k) } else { e.cursor.min(k) };
    put(wp, new, cur);
}

/// Ctrl-T of 6.2: an outline item becomes body text, any other paragraph
/// an item with a paragraph number.
pub fn toggle_item(wp: &mut Wp) {
    // (6.2: the level of the item before, `outline62`)
    if crate::dlg::on() {
        return crate::outline62::toggle(wp);
    }
    let e = wp.ed_ref();
    let numbered = cursor_para(e).is_some_and(|(s, t)| e.doc.els[s..t].iter().any(is_num));
    if numbered { to_text(wp) } else { to_item(wp) }
}

/// Change what is shown; the cursor leaves text that is folded away
/// (forward to the next text shown, else back to the last).
fn set_view(wp: &mut Wp, levels: u8, hide_body: bool) {
    let e = wp.ed();
    if !e.doc.els.iter().any(is_num) && (levels > 0 || hide_body) {
        return wp.flash(NO_OUTLINE);
    }
    e.block_anchor = None;
    let f = compute(&e.doc, levels, hide_body, None);
    if !f.is_empty() {
        let n = f.len();
        let shown = |k: usize| k < n && !f[k];
        let mut c = e.cursor.min(n);
        // at the end behind folded text without a return: no place there
        if folded_at(e, &f, c) {
            c = match (c..n).find(|&k| shown(k)) {
                Some(k) => k,
                None => (0..c).rev().find(|&k| shown(k)).unwrap_or(0),
            };
        }
        e.cursor = c;
    }
    let doc_id = e.doc.id.clone();
    e.outline.set(&e.doc, levels, hide_body);
    debug_assert_eq!(e.outline.id, doc_id);
    e.relayout();
    e.settle_kept();
    let refused = std::mem::take(&mut e.outline.refused);
    wp.after_edit();
    let e = wp.ed_ref();
    wp.message = Some(if refused {
        "ERROR: This document cannot be shown collapsed (delayed codes or binding width)".to_string()
    } else {
        match (e.outline.levels, e.outline.hide_body) {
            (0, false) => "The whole outline is shown".to_string(),
            (NO_ITEMS, b) => format!("The outline items are hidden{}, not deleted (Show Levels, All shows them)", if b { " and the body text" } else { "" }),
            (0, true) => "Body text is hidden, not deleted (the same choice shows it again)".to_string(),
            (l, b) => format!("Levels 1 to {l} shown{}; the rest is hidden, not deleted", if b { ", no body text" } else { "" }),
        }
    });
}

/// Show the outline down to level `n` (0 = all of it).
pub fn show_levels(wp: &mut Wp, n: u8) {
    let body = wp.ed_ref().outline.hide_body;
    set_view(wp, n.min(8), body);
}

/// Hide Outline of 6.2: only the body text is shown.
pub fn hide_items(wp: &mut Wp) {
    let body = wp.ed_ref().outline.hide_body;
    set_view(wp, NO_ITEMS, body);
}

/// Hide Body / Show Body.
pub fn toggle_body(wp: &mut Wp) {
    let v = &wp.ed_ref().outline;
    let (levels, body) = (v.levels, v.hide_body);
    set_view(wp, levels, !body);
}

/// Menu choice: ask for the number of levels.
pub fn levels_prompt(wp: &mut Wp) {
    wp.push(crate::screens::Prompt::new("Show outline levels 1 to (1-8; 0 = all):", "", |wp, s| {
        match s.as_deref().map(str::trim) {
            Some("") | None => {}
            Some(t) => match t.parse::<u8>() {
                Ok(n) if n <= 8 => show_levels(wp, n),
                _ => wp.flash("ERROR: Invalid entry"),
            },
        }
        None
    }));
}

/// The cursor goes to the outline item `by` items further (shown ones
/// only); `same`: only items on the level of the current one or above.
pub(crate) fn step_item(wp: &mut Wp, forward: bool, same: bool) {
    let e = wp.ed();
    let els = &e.doc.els;
    let f = e.outline.flags(&e.doc, e.cursor);
    let shown = |k: usize| f.as_ref().is_none_or(|f| !f[k]);
    let here = cursor_para(e).map_or((e.cursor, e.cursor), |p| p);
    let level = (here.0..here.1).find(|&k| is_num(&els[k])).map_or(8, |k| par_num_level(els, k));
    let ok = |k: &usize| is_num(&els[*k]) && shown(*k) && (!same || par_num_level(els, *k) <= level);
    let found = if forward { (here.1..els.len()).find(ok) } else { (0..here.0).rev().find(ok) };
    if let Some(k) = found {
        e.cursor = k + 1;
        e.settle();
    }
    wp.after_edit();
}

// ------------------------------------------------------------ the bar

/// Rows the Outline Bar takes under the other bars.
pub fn rows(wp: &Wp) -> usize {
    usize::from(wp.settings.outline_bar && wp.split.is_none())
}

pub fn toggle_bar(wp: &mut Wp) {
    crate::setup::change(wp, |s| s.outline_bar = !s.outline_bar);
    wp.after_edit();
}

pub fn draw_bar(wp: &Wp, g: &mut Grid, row: usize) {
    let (bar, btn, on) = (Style::new(pal::BLACK, pal::LGRAY), Style::new(pal::BLACK, pal::CYAN), Style::new(pal::WHITE, pal::BLUE));
    // (black and white: the buttons white, the level shown black)
    let btn = if crate::mono::on(wp) { Style::new(pal::BLACK, pal::WHITE) } else { btn };
    g.fill_row(row, 0, g.cols, ' ', bar);
    let v = &wp.ed_ref().outline;
    let key = |k: u16| HitAction::Input(Input::Func(Func::Other(KEYS + k)));
    let mut c = 1;
    let button = |g: &mut Grid, c: &mut usize, label: &str, k: u16, st: Style| {
        if *c + label.chars().count() < g.cols {
            let end = g.text(*c, row, label, st);
            wp.hit(row, *c, end, key(k));
            *c = end;
        }
    };
    for (label, k) in [(" # ", K_ITEM), (" T ", K_TEXT), (" \u{25C4} ", K_LEFT), (" \u{25BA} ", K_RIGHT), (" \u{25B2} ", K_UP), (" \u{25BC} ", K_DOWN), (" - ", K_HIDE), (" + ", K_SHOW)] {
        button(g, &mut c, label, k, btn);
        c += 1;
    }
    if c + 6 < g.cols {
        c = g.text(c, row, "Show ", bar);
    }
    for l in 1..=8u16 {
        button(g, &mut c, &l.to_string(), K_LEVEL + l, if v.levels as u16 == l { on } else { btn });
    }
    c += 1;
    button(g, &mut c, " All ", K_ALL, if v.levels == 0 { on } else { btn });
    c += 1;
    button(g, &mut c, if v.hide_body { " Show Body " } else { " Hide Body " }, K_BODY, if v.hide_body { on } else { btn });
    c += 1;
    button(g, &mut c, " Edit ", K_EDIT, btn);
}

/// On the status line, while something is folded away: what is shown.
pub fn draw_mark(wp: &Wp, g: &mut Grid, row: usize) {
    let v = &wp.ed_ref().outline;
    if !v.on() || wp.message.is_some() || row >= g.rows {
        return;
    }
    let text = match (v.levels, v.hide_body) {
        (0, _) => "Body hidden".to_string(),
        (NO_ITEMS, false) => "Outline hidden".to_string(),
        (NO_ITEMS, true) => "Outline, body hidden".to_string(),
        (l, false) => format!("Levels 1-{l}"),
        (l, true) => format!("Levels 1-{l}, body hidden"),
    };
    // behind what the status line has on its left, if there is room
    let blank = |c: usize| g.get(c, row).is_none_or(|x| x.ch == ' ');
    let left = (0..g.cols / 2).rev().find(|&c| !blank(c)).map_or(0, |c| c + 3);
    let w = text.chars().count();
    if left + w + 2 < g.cols && (left..left + w + 2).all(blank) {
        g.text(left, row, &text, wp.theme.normal);
    }
}

// ----------------------------------------------------- Outline Edit

/// Ctrl-O: the keys work on the outline until F7.  Nothing can be typed.
struct OutlineEdit;

/// Ctrl-O / the Edit button: Outline Edit on (off when it is on).
pub fn edit_mode(wp: &mut Wp) {
    if wp.has_screens() {
        return;
    }
    wp.ed().block_anchor = None;
    wp.push(Box::new(OutlineEdit));
}

/// The same for a box that gives way to it.
pub fn edit_screen(wp: &mut Wp) -> Box<dyn Screen> {
    wp.ed().block_anchor = None;
    Box::new(OutlineEdit)
}

const EDIT_LINE: &str = "Outline Edit: Tab; Ctrl-Up/Dn; - +; 1-8 A B; F7";

impl Screen for OutlineEdit {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        use Func::*;
        match i {
            Input::Func(Exit | Cancel | Esc | Enter | CtrlLetter('O')) => return Outcome::Close,
            Input::Func(Other(code)) if *code == KEYS + K_EDIT => return Outcome::Close,
            // (6.2: the Outline box, Ctrl-F5, over it)
            Input::Func(Other(crate::keys::K62_OUTLINE)) if crate::dlg::on() => return Outcome::Push(crate::outline62::open_in_edit()),
            Input::Func(Other(code)) if handle(wp, *code) => {}
            Input::Func(Tab | WordRight) => change_level(wp, 1),
            Input::Func(MarRel | WordLeft) => change_level(wp, -1),
            Input::Func(ParaUp) => move_family(wp, false),
            Input::Func(ParaDown) => move_family(wp, true),
            Input::Func(Up) => step_item(wp, false, false),
            Input::Func(Down) => step_item(wp, true, false),
            Input::Func(PgUp | ItemUp) => step_item(wp, false, true),
            Input::Func(PgDn | ItemDown) => step_item(wp, true, true),
            Input::Func(CtrlLetter('Z')) => {
                if !wp.ed().undo() {
                    wp.flash("Nothing to undo");
                }
                wp.after_edit();
                after_key(wp, false);
            }
            Input::Func(RevealCodes) => {
                let e = wp.ed();
                e.reveal = !e.reveal;
                if !e.reveal {
                    e.reveal_closed();
                }
                wp.after_edit();
            }
            Input::Char(c) => match c.to_ascii_lowercase() {
                d @ '1'..='8' => show_levels(wp, d as u8 - b'0'),
                'a' | '0' | '*' => show_levels(wp, 0),
                'b' => toggle_body(wp),
                '-' => hide_family(wp),
                '+' => show_family(wp),
                '#' => to_item(wp),
                't' => to_text(wp),
                _ => wp.flash("Outline Edit: nothing can be typed here — F7 ends it"),
            },
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        // the line below the status line of the document, or the status
        // line itself where there is none below
        let row = g.rows - 1;
        let st = wp.theme.normal;
        if let Some(m) = &wp.message {
            g.fill_row(row, 0, g.cols, ' ', st);
            g.text(0, row, &crate::ui::status_text(m, true, g.cols), st);
        } else {
            // "Doc 1 Pg 1 Ln 1" Pos 1"" stays where the row is the status line
            let line: Vec<char> = (0..g.cols).map(|c| g.get(c, row).map_or(' ', |x| x.ch)).collect();
            let end = line.windows(4).rposition(|w| w == ['D', 'o', 'c', ' ']).map_or(g.cols, |k| k.saturating_sub(1));
            g.fill_row(row, 0, end, ' ', st);
            g.text(0, row, &crate::ui::status_text(EDIT_LINE, true, end.saturating_sub(1)), st);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(wp: &mut Wp, x: Func) {
        wp.input(Input::Func(x));
    }

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    /// `#` at the start of a line = a paragraph number, `>` = a tab.
    fn els_of(s: &str) -> Vec<El> {
        let mut v = vec![];
        for (k, line) in s.split('\n').enumerate() {
            if k > 0 {
                v.push(El::Code(Code::HRt));
            }
            for c in line.chars() {
                v.push(match c {
                    '#' => El::Code(Code::ParNum(None)),
                    '>' => El::Code(Code::Tab),
                    c => El::Ch(c),
                });
            }
        }
        v
    }

    const OUTLINE: &str = "Title\n#One\nbody of one\n>#One A\nbody of a\n>>#Deep\n>#One B\n#Two\nbody of two\n>#Two A";

    fn outline_wp(text: &str) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        wp.ed().doc.els = els_of(text);
        wp.ed().relayout();
        wp.ed().cursor = 0;
        wp.after_edit();
        wp
    }

    /// The text of the document window, line by line (without the margins).
    fn screen(wp: &Wp) -> Vec<String> {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        (wp.doc_top()..wp.doc_top() + wp.doc_rows()).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim().to_string()).filter(|l| !l.is_empty()).collect()
    }

    fn at(wp: &Wp, s: &str) -> usize {
        let t: Vec<El> = s.chars().map(El::Ch).collect();
        wp.ed_ref().find(&t, 0, true, false).unwrap_or_else(|| panic!("{s} not in {}", codes(wp)))
    }

    fn go(wp: &mut Wp, s: &str) {
        let k = at(wp, s);
        wp.ed().cursor = k;
        wp.after_edit();
    }

    fn text_of(els: &[El]) -> String {
        crate::ui::els_to_prompt(els)
    }

    #[test]
    fn levels_and_body_text_fold_away_and_come_back() {
        let mut wp = outline_wp(OUTLINE);
        let (whole, all) = (codes(&wp), screen(&wp));
        assert_eq!(all.len(), 10, "{all:?}");
        assert!(all[1].starts_with("I.One") && all[3].contains("A.One A") && all[5].contains("1.Deep") && all[7].starts_with("II.Two"), "{all:?}");
        // level 1 only: the two items with their body text, and the
        // title; the numbers stay right
        show_levels(&mut wp, 1);
        assert_eq!(screen(&wp), ["Title", "I.One", "body of one", "II.Two", "body of two"]);
        assert_eq!(codes(&wp), whole, "nothing left the document");
        assert!(!wp.ed_ref().modified);
        // two levels, with their body text
        show_levels(&mut wp, 2);
        let two = screen(&wp);
        assert_eq!(two.len(), 9, "{two:?}");
        assert!(!two.iter().any(|l| l.contains("Deep")));
        // … without body text (the title is not part of the outline)
        toggle_body(&mut wp);
        let s = screen(&wp);
        assert_eq!(s.len(), 6, "{s:?}");
        assert!(s[0] == "Title" && s[1] == "I.One" && s[2].ends_with("A.One A") && s[3].ends_with("B.One B") && s[4] == "II.Two" && s[5].ends_with("A.Two A"), "{s:?}");
        // all levels, still without body text
        show_levels(&mut wp, 0);
        let s = screen(&wp);
        assert_eq!(s.len(), 7, "{s:?}");
        assert!(s[3].ends_with("1.Deep"));
        // and everything again
        toggle_body(&mut wp);
        assert_eq!(screen(&wp), all);
        assert_eq!(codes(&wp), whole);
        assert!(!wp.ed_ref().outline.on());
        // text behind [Outline Off] is not body text of the outline
        let mut wp = outline_wp("#One\nbody\n#Two\n");
        wp.ed().doc.els.push(El::Code(Code::Outline(false)));
        wp.ed().doc.els.extend("After the outline\nmore".chars().map(|c| if c == '\n' { El::Code(Code::HRt) } else { El::Ch(c) }));
        wp.ed().relayout();
        toggle_body(&mut wp);
        assert_eq!(screen(&wp), ["I.One", "II.Two", "After the outline", "more"]);
        // a document without numbers has nothing to fold
        let mut wp = outline_wp("just\ntext");
        show_levels(&mut wp, 1);
        assert!(!wp.ed_ref().outline.on() && wp.message.as_deref() == Some(NO_OUTLINE));
        assert_eq!(screen(&wp), ["just", "text"]);
    }

    #[test]
    fn the_cursor_never_rests_in_folded_text() {
        let mut wp = outline_wp(OUTLINE);
        let whole = codes(&wp);
        // folding with the cursor in text that goes away: on to the next text shown
        go(&mut wp, "body of a");
        show_levels(&mut wp, 1);
        let hidden = |wp: &Wp| {
            let e = wp.ed_ref();
            e.outline.flags(&e.doc, e.cursor).is_some_and(|f| folded_at(e, &f, e.cursor))
        };
        assert_eq!(wp.ed_ref().cursor, at(&wp, "Two") - 1, "before the number of II.");
        // Right walks over the shown text only: Title, I.One, II.Two
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        let mut seen = String::new();
        loop {
            let c = wp.ed_ref().cursor;
            if let Some(El::Ch(ch)) = wp.ed_ref().doc.els.get(c) {
                seen.push(*ch);
            }
            f(&mut wp, Func::Right);
            if wp.ed_ref().cursor == c {
                break;
            }
        }
        assert_eq!(seen, "TitleOnebody of oneTwobody of two");
        // … and Left the same way back
        let mut back = String::new();
        loop {
            let c = wp.ed_ref().cursor;
            f(&mut wp, Func::Left);
            if wp.ed_ref().cursor == c {
                break;
            }
            if let Some(El::Ch(ch)) = wp.ed_ref().doc.els.get(wp.ed_ref().cursor) {
                back.insert(0, *ch);
            }
        }
        assert_eq!(back, "TitleOnebody of oneTwobody of two");
        // every cursor key, from every place: never inside
        for keys in [[Func::Home, Func::Home, Func::Up], [Func::Home, Func::Home, Func::Down]] {
            for k in keys {
                f(&mut wp, k);
            }
            for mv in [Func::Right, Func::Left, Func::Down, Func::Up, Func::WordRight, Func::WordLeft, Func::End, Func::PgDn, Func::PgUp, Func::ParaDown, Func::ParaUp] {
                for _ in 0..40 {
                    f(&mut wp, mv);
                    assert!(!hidden(&wp), "{mv:?} put the cursor at {} in {}", wp.ed_ref().cursor, codes(&wp));
                }
            }
        }
        assert_eq!(codes(&wp), whole);
        assert_eq!(screen(&wp), ["Title", "I.One", "body of one", "II.Two", "body of two"], "moving the cursor unfolds nothing");
        // a click on a line that starts behind folded text: a place that is shown
        go(&mut wp, "Title");
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        wp.mouse(crate::ui::MouseKind::Down, 0, wp.doc_top() + 3);
        assert_eq!(wp.ed_ref().cursor, at(&wp, "Two") - 1);
        assert!(!hidden(&wp));
    }

    #[test]
    fn typing_and_deleting_cannot_reach_folded_text() {
        let mut wp = outline_wp(OUTLINE);
        show_levels(&mut wp, 1);
        let lost = |wp: &Wp| ["body of one", "One A", "body of a", "Deep", "One B", "body of two", "Two A"].iter().filter(|s| !codes(wp).contains(*s)).count();
        // typing at the end of an item, and at the start of the next one
        go(&mut wp, "One");
        f(&mut wp, Func::End);
        for c in "XY".chars() {
            wp.input(Input::Char(c));
        }
        assert!(codes(&wp).contains("OneXY[HRt]body of one"), "{}", codes(&wp));
        assert_eq!(screen(&wp), ["Title", "I.OneXY", "body of one", "II.Two", "body of two"]);
        go(&mut wp, "Two");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Left);
        wp.input(Input::Char('Z'));
        assert!(codes(&wp).contains("One B[HRt]Z[Par Num:Auto]Two[HRt]"), "{}", codes(&wp));
        assert!(screen(&wp)[3].contains('Z'), "what is typed is seen: {:?}", screen(&wp));
        assert_eq!(lost(&wp), 0);
        // Backspace and Del, many times, from every shown place: what
        // goes is text that was on the screen — a deleted return joins
        // folded text to shown text, which then is shown
        for back in [true, false] {
            let mut wp = outline_wp(OUTLINE);
            show_levels(&mut wp, 1);
            go(&mut wp, "Two");
            for _ in 0..12 {
                let e = wp.ed_ref();
                let (n, target) = (e.doc.els.len(), if back { e.backspace_target() } else { e.del_target() });
                let folded = e.outline.flags(&e.doc, e.cursor).zip(target).is_some_and(|(f, t)| f[t]);
                assert!(!folded, "{target:?} is folded text: {}", codes(&wp));
                f(&mut wp, if back { Func::Backspace } else { Func::Del });
                // (a question about a code: no)
                while wp.has_screens() {
                    wp.input(Input::Char('n'));
                }
                assert!(n - wp.ed_ref().doc.els.len() <= 1, "one element at most");
            }
        }
        // Enter at the end of an item with body text hidden: the new
        // paragraph is body text, and stays shown while it is written
        let mut wp = outline_wp(OUTLINE);
        toggle_body(&mut wp);
        go(&mut wp, "One");
        f(&mut wp, Func::End);
        f(&mut wp, Func::Enter);
        for c in "new".chars() {
            wp.input(Input::Char(c));
        }
        assert!(codes(&wp).contains("One[HRt]new[HRt]body of one"), "{}", codes(&wp));
        assert!(screen(&wp).iter().any(|l| l == "new"), "{:?}", screen(&wp));
        assert!(!screen(&wp).iter().any(|l| l.contains("body of")));
        // a search that finds folded text shows its paragraph
        let mut wp = outline_wp(OUTLINE);
        show_levels(&mut wp, 1);
        f(&mut wp, Func::SearchFwd);
        for c in "Deep".chars() {
            wp.input(Input::Char(c));
        }
        f(&mut wp, Func::SearchFwd);
        assert!(!wp.has_screens());
        assert!(screen(&wp).iter().any(|l| l.contains("Deep")), "{:?}", screen(&wp));
        wp.input(Input::Char('!'));
        assert!(codes(&wp).contains("Deep!"), "{}", codes(&wp));
    }

    #[test]
    fn saving_and_printing_keep_everything() {
        let mut wp = outline_wp(OUTLINE);
        let whole = codes(&wp);
        show_levels(&mut wp, 1);
        toggle_body(&mut wp);
        assert_eq!(screen(&wp), ["Title", "I.One", "II.Two"]);
        // the file
        let dir = std::env::temp_dir().join(format!("bsw51_outline_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("folded.docx");
        wp.do_save(&p);
        let back = crate::fileio::load(&p).expect("saved");
        assert_eq!(text_of(&back.els), whole);
        let _ = std::fs::remove_dir_all(&dir);
        // the pages that go to the printer
        let pages = crate::print::pages_of(&mut wp);
        let printed: String = pages.iter().flat_map(|p| p.runs.iter()).map(|r| r.text.iter().collect::<String>()).collect::<Vec<_>>().join(" ");
        for s in ["body of one", "Deep", "body of two", "Two A"] {
            assert!(printed.contains(s), "{s} is printed: {printed}");
        }
        // the state belongs to the open document and is not saved: the
        // file opens whole, another document is whole
        assert!(wp.ed_ref().outline.on());
        assert!(wp.switch_to(1));
        assert!(!wp.ed_ref().outline.on());
        // undo and redo of an edit made while folded
        let mut wp = outline_wp(OUTLINE);
        show_levels(&mut wp, 1);
        go(&mut wp, "Two");
        wp.input(Input::Char('x'));
        f(&mut wp, Func::CtrlLetter('Z'));
        assert_eq!(codes(&wp), whole);
        assert_eq!(screen(&wp), ["Title", "I.One", "body of one", "II.Two", "body of two"]);
    }

    #[test]
    fn page_mode_and_graphics_mode_fold_too() {
        for view in ["page", "graphics"] {
            let mut wp = outline_wp(OUTLINE);
            wp.settings.screen_view = view.into();
            let ink = |wp: &Wp| {
                let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
                wp.draw(&mut g);
                let mut buf = vec![0x12_3456u32; 1040 * 650];
                assert!(crate::pagemode::paint(wp, &g, &mut buf, 1040, 650, (0, 0, 13, 26), false));
                buf.iter().filter(|&&p| p == 0).count()
            };
            let whole = ink(&wp);
            show_levels(&mut wp, 1);
            toggle_body(&mut wp);
            let folded = ink(&wp);
            assert!(folded * 2 < whole && folded > 0, "{view}: {folded} of {whole}");
            show_levels(&mut wp, 0);
            toggle_body(&mut wp);
            assert_eq!(ink(&wp), whole, "{view}");
        }
    }

    #[test]
    fn level_left_and_right() {
        let mut wp = outline_wp(OUTLINE);
        // One A (with Deep under it) one level down
        go(&mut wp, "One A");
        change_level(&mut wp, 1);
        assert!(codes(&wp).contains("[Tab][Tab][Par Num:Auto]One A") && codes(&wp).contains("[Tab][Tab][Tab][Par Num:Auto]Deep") && codes(&wp).contains("[HRt][Tab][Par Num:Auto]One B"), "{}", codes(&wp));
        assert_eq!(wp.ed_ref().cursor, at(&wp, "One A"), "the cursor stays on its text");
        // … and up again, twice: level 1, Deep on level 2
        change_level(&mut wp, -1);
        change_level(&mut wp, -1);
        assert!(codes(&wp).contains("[HRt][Par Num:Auto]One A") && codes(&wp).contains("[HRt][Tab][Par Num:Auto]Deep"), "{}", codes(&wp));
        let s = screen(&wp);
        assert!(s.iter().any(|l| l == "II.One A") && s.iter().any(|l| l.ends_with("A.Deep")) && s.iter().any(|l| l == "III.Two"), "{s:?}");
        // not above level 1; one step is one undo
        change_level(&mut wp, -1);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("first level")));
        f(&mut wp, Func::CtrlLetter('Z'));
        f(&mut wp, Func::CtrlLetter('Z'));
        f(&mut wp, Func::CtrlLetter('Z'));
        assert_eq!(codes(&wp), text_of(&els_of(OUTLINE)));
        // numbers with a fixed level, and the limit of eight
        let mut wp = outline_wp("x");
        wp.ed().doc.els = vec![El::Code(Code::ParNum(Some(7))), El::Ch('a'), El::Code(Code::HRt), El::Code(Code::ParNum(Some(8))), El::Ch('b')];
        wp.ed().relayout();
        go(&mut wp, "b");
        change_level(&mut wp, 1);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("eight")));
        change_level(&mut wp, -1);
        assert_eq!(codes(&wp), "[Par Num:7]a[HRt][Par Num:7]b");
        // no outline at the cursor
        let mut wp = outline_wp("plain");
        change_level(&mut wp, 1);
        assert_eq!((wp.message.as_deref(), codes(&wp).as_str()), (Some(NO_OUTLINE), "plain"));
    }

    #[test]
    fn families_move_up_and_down() {
        let mut wp = outline_wp(OUTLINE);
        let whole = codes(&wp);
        // One B above One A (with its body text and Deep)
        go(&mut wp, "One B");
        move_family(&mut wp, false);
        assert!(codes(&wp).contains("body of one[HRt][Tab][Par Num:Auto]One B[HRt][Tab][Par Num:Auto]One A[HRt]body of a[HRt][Tab][Tab][Par Num:Auto]Deep[HRt][Par Num:Auto]Two"), "{}", codes(&wp));
        assert_eq!(wp.ed_ref().cursor, at(&wp, "One B"));
        // it is the first of its level now: it does not leave its family
        move_family(&mut wp, false);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("first one")));
        move_family(&mut wp, true);
        assert_eq!(codes(&wp), whole);
        move_family(&mut wp, true);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("last one")), "II. is a higher level");
        assert_eq!(codes(&wp), whole);
        // the first family below the second, which has no return at its
        // end: the outline still ends without one
        go(&mut wp, "One");
        move_family(&mut wp, true);
        let c = codes(&wp);
        assert!(c.starts_with("Title[HRt][Par Num:Auto]Two[HRt]body of two[HRt][Tab][Par Num:Auto]Two A[HRt][Par Num:Auto]One[HRt]body of one") && c.ends_with("[Tab][Par Num:Auto]One B"), "{c}");
        let s = screen(&wp);
        assert!(s[1] == "I.Two" && s[4] == "II.One", "{s:?}");
        move_family(&mut wp, false);
        assert_eq!(codes(&wp), whole);
        // folded families move with all they have
        show_levels(&mut wp, 1);
        go(&mut wp, "Two");
        move_family(&mut wp, false);
        assert_eq!(screen(&wp), ["Title", "I.Two", "body of two", "II.One", "body of one"]);
        assert!(codes(&wp).contains("Two A[HRt][Par Num:Auto]One[HRt]body of one"), "{}", codes(&wp));
        // [Outline On] in front of the first family stays in front
        let mut wp = outline_wp("x");
        wp.ed().doc.els = [El::Code(Code::Outline(true))].into_iter().chain(els_of("#a\n#b\n")).collect();
        wp.ed().relayout();
        go(&mut wp, "a");
        move_family(&mut wp, true);
        assert_eq!(codes(&wp), "[Outline On][Par Num:Auto]b[HRt][Par Num:Auto]a[HRt]");
    }

    #[test]
    fn body_text_becomes_an_item_and_back() {
        let mut wp = outline_wp(OUTLINE);
        go(&mut wp, "body of one");
        to_item(&mut wp);
        assert!(codes(&wp).contains("One[HRt][Par Num:Auto][→Indent]body of one"), "{}", codes(&wp));
        assert!(screen(&wp).iter().any(|l| l.starts_with("II.") && l.ends_with("body of one")), "{:?}", screen(&wp));
        to_item(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("already")));
        to_text(&mut wp);
        assert_eq!(codes(&wp), text_of(&els_of(OUTLINE)));
        to_text(&mut wp);
        assert_eq!(wp.message.as_deref(), Some(NO_OUTLINE));
        // behind the tabs: the level follows them
        let mut wp = outline_wp("#a\n>sub");
        go(&mut wp, "sub");
        to_item(&mut wp);
        assert_eq!(codes(&wp), "[Par Num:Auto]a[HRt][Tab][Par Num:Auto][→Indent]sub");
    }

    #[test]
    fn the_bar_and_outline_edit() {
        let mut wp = outline_wp(OUTLINE);
        let rows = wp.doc_rows();
        // the bar: one row under the menu bar, and gone again
        toggle_bar(&mut wp);
        assert!(wp.settings.outline_bar && wp.doc_rows() == rows - 1);
        let bar_row = wp.doc_top() - 1;
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let bar: String = (0..80).map(|c| g.get(c, bar_row).unwrap().ch).collect();
        assert!(bar.contains(" # ") && bar.contains(" T ") && bar.contains("Show 12345678") && bar.contains(" All ") && bar.contains(" Hide Body ") && bar.contains(" Edit "), "{bar}");
        // a click on "2", on Hide Body, on All
        let click = |wp: &mut Wp, what: &str| {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let bar: Vec<char> = (0..80).map(|c| g.get(c, bar_row).unwrap().ch).collect();
            let w: Vec<char> = what.chars().collect();
            let col = bar.windows(w.len()).position(|x| x == w.as_slice()).unwrap_or_else(|| panic!("{what} in {bar:?}")) + w.len() / 2;
            wp.mouse(crate::ui::MouseKind::Down, col, bar_row);
        };
        click(&mut wp, "2");
        assert_eq!(wp.ed_ref().outline.levels, 2);
        assert!(!screen(&wp).iter().any(|l| l.contains("Deep")));
        click(&mut wp, " Hide Body ");
        assert!(wp.ed_ref().outline.hide_body);
        click(&mut wp, " Show Body ");
        click(&mut wp, " All ");
        assert!(!wp.ed_ref().outline.on());
        // the arrows work on the family at the cursor
        go(&mut wp, "One B");
        click(&mut wp, " \u{25B2} ");
        assert!(codes(&wp).contains("One B[HRt][Tab][Par Num:Auto]One A"), "{}", codes(&wp));
        click(&mut wp, " \u{25BC} ");
        click(&mut wp, " \u{25BA} ");
        assert!(codes(&wp).contains("[Tab][Tab][Par Num:Auto]One B"), "{}", codes(&wp));
        click(&mut wp, " \u{25C4} ");
        assert_eq!(codes(&wp), text_of(&els_of(OUTLINE)));
        // the status line says what is folded
        click(&mut wp, "1");
        wp.message = None;
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let status: String = (0..80).map(|c| g.get(c, 24).unwrap().ch).collect();
        assert!(status.contains("Levels 1-1") && status.contains("Doc 1 Pg 1"), "{status}");
        click(&mut wp, " All ");
        toggle_bar(&mut wp);
        assert!(!wp.settings.outline_bar && wp.doc_rows() == rows);

        // Ctrl-O: the same on keys; nothing can be typed
        let whole = codes(&wp);
        go(&mut wp, "Title");
        f(&mut wp, Func::CtrlLetter('O'));
        assert!(wp.has_screens());
        wp.input(Input::Char('x'));
        assert_eq!(codes(&wp), whole);
        f(&mut wp, Func::Down);
        assert_eq!(wp.ed_ref().cursor, at(&wp, "One"));
        f(&mut wp, Func::Down);
        assert_eq!(wp.ed_ref().cursor, at(&wp, "One A"));
        f(&mut wp, Func::PgDn);
        assert_eq!(wp.ed_ref().cursor, at(&wp, "One B"), "the next item of this level or above");
        f(&mut wp, Func::ParaUp);
        assert!(codes(&wp).contains("One B[HRt][Tab][Par Num:Auto]One A"), "{}", codes(&wp));
        f(&mut wp, Func::ParaDown);
        f(&mut wp, Func::Tab);
        assert!(codes(&wp).contains("[Tab][Tab][Par Num:Auto]One B"), "{}", codes(&wp));
        f(&mut wp, Func::MarRel);
        assert_eq!(codes(&wp), whole);
        wp.input(Input::Char('1'));
        assert_eq!(screen(&wp), ["Title", "I.One", "body of one", "II.Two", "body of two"]);
        f(&mut wp, Func::Up);
        assert_eq!(wp.ed_ref().cursor, at(&wp, "One"), "from a place that was folded away to the item before");
        wp.input(Input::Char('b'));
        wp.input(Input::Char('a'));
        assert!(wp.ed_ref().outline.hide_body && wp.ed_ref().outline.levels == 0);
        wp.input(Input::Char('B'));
        assert!(!wp.ed_ref().outline.on());
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.message = None;
        wp.draw(&mut g);
        let line: String = (0..80).map(|c| g.get(c, 24).unwrap().ch).collect();
        assert!(line.starts_with("Outline Edit: Tab; Ctrl-Up/Dn; - +; 1-8 A B; F7 ") && line.contains("Doc 1 Pg 1"), "{line}");
        f(&mut wp, Func::Exit);
        assert!(!wp.has_screens());
        wp.input(Input::Char('x'));
        assert!(codes(&wp).contains("xOne"), "typing works again: {}", codes(&wp));
    }

    #[test]
    fn one_family_hides_is_saved_and_does_not_print() {
        let mut wp = outline_wp(OUTLINE);
        let whole = codes(&wp);
        // the cursor in the body of One: the sub-levels of One hide, One and
        // the text right under it stay (6.2, measured)
        go(&mut wp, "body of one");
        hide_family(&mut wp);
        assert!(codes(&wp).contains("[Par Num:Auto][Hidden Family]One[HRt]"), "{}", codes(&wp));
        assert_eq!(screen(&wp), ["Title", "I.One", "body of one", "II.Two", "body of two", "A.Two A"]);
        assert!(wp.ed_ref().cursor <= at(&wp, "body of one"), "the cursor is on the item");
        hide_family(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("already")));
        // the cursor glides over it
        f(&mut wp, Func::Down);
        assert!(wp.ed_ref().cursor + 1 >= at(&wp, "Two") && wp.ed_ref().cursor <= at(&wp, "body of two"), "{}", wp.ed_ref().cursor);
        // an item with nothing under it
        go(&mut wp, "Two A");
        hide_family(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("nothing under")));
        // saved and read again: still hidden; printing leaves it out
        for ext in ["bsw", "docx"] {
            let p = std::env::temp_dir().join(format!("bsw51_hidden_family.{ext}"));
            crate::fileio::save(&p, &wp.ed_ref().doc).unwrap();
            let d = crate::fileio::load(&p).unwrap();
            assert!(has_hidden_family(&d.els), "{ext}");
            let _ = std::fs::remove_file(&p);
        }
        let pr = printed(&wp.ed_ref().doc).unwrap();
        let t = pr.plain_text(0, pr.len());
        assert!(t.contains("One") && t.contains("Two A") && t.contains("body of one") && !t.contains("Deep") && !t.contains("One B"), "{t:?}");
        assert!(printed(&Document::from_text("x")).is_none());
        // + shows it again
        go(&mut wp, "One");
        show_family(&mut wp);
        assert_eq!(codes(&wp), whole);
        assert_eq!(screen(&wp).len(), 10);
        show_family(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("not hidden")));
        // a sub-family; - and + of Outline Edit
        go(&mut wp, "One A");
        f(&mut wp, Func::CtrlLetter('O'));
        wp.input(Input::Char('-'));
        assert_eq!(screen(&wp), ["Title", "I.One", "body of one", "A.One A", "body of a", "B.One B", "II.Two", "body of two", "A.Two A"]);
        wp.input(Input::Char('+'));
        assert_eq!(codes(&wp), whole);
        f(&mut wp, Func::Exit);
        // the bar has the two buttons
        toggle_bar(&mut wp);
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let row = wp.doc_top() - 1;
        let bar: String = (0..80).map(|c| g.get(c, row).unwrap().ch).collect();
        let k = bar.find(" - ").unwrap_or_else(|| panic!("{bar}"));
        assert!(bar.contains(" + ") && bar.contains(" Edit "), "{bar}");
        wp.mouse(crate::ui::MouseKind::Down, bar[..k].chars().count() + 1, row);
        assert!(has_hidden_family(&wp.ed_ref().doc.els));
        toggle_bar(&mut wp);
    }

    #[test]
    fn folded_text_is_whole_in_reveal_codes_and_tables_stay() {
        let mut wp = outline_wp(OUTLINE);
        show_levels(&mut wp, 1);
        f(&mut wp, Func::RevealCodes);
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let all: String = (0..25).flat_map(|r| (0..80).map(move |c| (c, r))).map(|(c, r)| g.get(c, r).unwrap().ch).collect();
        assert!(all.contains("body of one"), "Reveal Codes shows the folded text");
        f(&mut wp, Func::RevealCodes);
        // a table between the items is never folded
        let mut wp = outline_wp("#One\nbody");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::ColumnsTable);
        for c in "212".chars() {
            wp.input(Input::Char(c));
        }
        f(&mut wp, Func::Enter);
        wp.input(Input::Char('1'));
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Exit);
        for c in "cell".chars() {
            wp.input(Input::Char(c));
        }
        assert!(codes(&wp).contains("[Tbl Def") && codes(&wp).contains("cell"), "{}", codes(&wp));
        toggle_body(&mut wp);
        let s = screen(&wp);
        assert!(s.iter().any(|l| l.contains("cell")) && !s.iter().any(|l| l.contains("body")), "{s:?}");
    }
}
