//! The Outline box of the 6.2 interface (Ctrl-F5; Tools, Outline, Outline
//! Options; Shift-F5, O), as measured on the real 6.2 (round 2.0.13, runs
//! S2o1 to S2u2): 72 columns by 18 lines,
//!
//! ```text
//! ┌─Outline Options──────────────────────┐ ┌─9. Hide/Show────────────┐
//! │ 1. Begin New Outline...              │ │    - Hide Family        │
//! │ 2. Insert Outline Level (1-8):  1    │ │    + Show Family        │
//! │ 3. Outline Style...     Paragraph    │ │    Show Levels          │
//! │ 4. Set Paragraph Number:  1          │ │    Hide Outline         │
//! │ 5. End Outline                       │ │    Hide Body Text       │
//! └──────────────────────────────────────┘ └─────────────────────────┘
//! ┌─6. Adjust Levels─────────────────────┐ ┌─M. Move/Copy────────────┐
//! ...
//! ```
//!
//! 6, 9 and M open their group in place, its entries numbered; Esc then
//! closes the whole box.  A digit in Insert Outline Level acts at once.
//! With Block on Move/Copy works on the block (Move Paragraph ...), and
//! Adjust Levels on every paragraph of it.
//!
//! An outline item is here what it is everywhere in this program: tabs
//! for its level, `[Par Num]`, and (as the level styles of 6.2 indent the
//! text) an `[Indent]`.  Enter behind an item makes the next one on the
//! same level (`next_item`).

use crate::dlg;
use crate::doc::*;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::outline::{self, cursor_para, is_end, is_family_mark, is_num, para_from, para_to};
use crate::search62::Field;
use crate::styles::{def_at, outline_mode, par_num_level, preset};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

const NO_FAMILY: &str = "ERROR: Not positioned in an outline family";
pub(crate) const IN_TABLE: &str = "ERROR: Not available in a table";

// ------------------------------------------------------- the paragraphs

/// What an outline choice makes of a paragraph.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum To {
    /// An item on this level (Insert Outline Level).
    Level(u8),
    /// One level down (1) or up (-1): Next Level, Previous Level.
    Step(i8),
    /// Body text.
    Body,
    /// An item (Change to Outline Level).
    Item,
}

/// The paragraph `s..t` has a number.
fn num_in(els: &[El], s: usize, t: usize) -> Option<usize> {
    (s..t).find(|&k| is_num(&els[k]))
}

/// The level body text at `s` gets as an item: that of the item before it
/// in the same outline.
fn level_before(els: &[El], s: usize) -> u8 {
    let k = els[..s].iter().rposition(|e| is_num(e) || *e == El::Code(Code::Outline(false)));
    k.filter(|&k| is_num(&els[k])).map_or(1, |k| par_num_level(els, k))
}

/// Where the text of the paragraph `s..t` starts: behind its codes.
fn text_start(els: &[El], s: usize, t: usize) -> usize {
    (s..t).find(|&k| !crate::editor::is_invisible(&els[k])).unwrap_or(t)
}

/// No number and no numbering anywhere: 6.2 starts with the style
/// Paragraph (1. a. i.), where 5.1 has Outline (I. A. 1.).
fn fresh(doc: &Document) -> bool {
    !doc.initial_codes.iter().chain(&doc.els).any(|e| matches!(e, El::Code(Code::ParNum(_) | Code::ParNumDef(_))))
}

/// The name of the outline style in use at the cursor.
pub fn style_name(wp: &Wp) -> String {
    let e = wp.ed_ref();
    if fresh(&e.doc) { "Paragraph".into() } else { crate::styles_sys::outline_name(&def_at(&e.doc, e.cursor)) }
}

/// The text being changed, and the cursor in it.
struct Draft {
    els: Vec<El>,
    cur: usize,
}

impl Draft {
    fn insert(&mut self, k: usize, new: Vec<El>) {
        if k <= self.cur {
            self.cur += new.len();
        }
        self.els.splice(k..k, new);
    }
    fn remove(&mut self, k: usize) {
        self.els.remove(k);
        self.cur -= usize::from(k < self.cur);
    }
    /// The item with the number at `num` becomes body text: the number,
    /// the indent behind it and the tabs of its level go.
    fn unnumber(&mut self, s: usize, num: usize) {
        while matches!(self.els.get(num + 1), Some(e) if is_family_mark(e)) {
            self.remove(num + 1);
        }
        if self.els.get(num + 1) == Some(&El::Code(Code::Indent)) {
            self.remove(num + 1);
        }
        self.remove(num);
        for k in (s..num).rev() {
            if self.els[k] == El::Code(Code::Tab) {
                self.remove(k);
            }
        }
    }
}

/// The codes of a new item on `level`.
fn item(level: u8) -> Vec<El> {
    let mut v = vec![El::Code(Code::Tab); level.saturating_sub(1) as usize];
    v.extend([El::Code(Code::ParNum(None)), El::Code(Code::Indent)]);
    v
}

/// The starts and ends of the paragraphs a choice works on: those the
/// block touches, else that of the cursor.  None: a table is among them.
fn paragraphs(wp: &Wp) -> Option<Vec<(usize, usize)>> {
    let e = wp.ed_ref();
    let Some((a, b)) = e.block_range() else { return cursor_para(e).map(|p| vec![p]) };
    let els = &e.doc.els;
    let mut s = para_from(els, a);
    let mut v = vec![];
    while v.is_empty() || s < b {
        let t = para_to(els, s);
        v.push((s, t));
        if t >= els.len() {
            break;
        }
        if matches!(els[t], El::Code(Code::TblDef { .. })) {
            if t < b {
                return None;
            }
            break;
        }
        s = t;
    }
    let from = v[0].0;
    let table = |k: usize| crate::tables::table_at(els, k).is_some();
    let to = v[v.len() - 1].1;
    (!table(from) && !els[from..to].iter().any(|x| matches!(x, El::Code(Code::TblDef { .. } | Code::Row | Code::Cell | Code::TblOff)))).then_some(v)
}

/// Adjust Levels and Insert Outline Level; true: done (or nothing to do),
/// false: refused, a message says why.
pub fn adjust(wp: &mut Wp, to: To) -> bool {
    let Some(ps) = paragraphs(wp) else {
        wp.flash(IN_TABLE);
        return false;
    };
    let e = wp.ed_ref();
    let els = &e.doc.els;
    // (the level of each paragraph afterwards, 0 = body text; worked out
    // from the top: body text goes by the item before it)
    let mut before = level_before(els, ps[0].0);
    let mut plan = vec![];
    for &(s, t) in &ps {
        let num = num_in(els, s, t);
        let now = num.map(|k| par_num_level(els, k));
        let level = match (to, now) {
            (To::Body, _) => 0,
            (To::Level(n), _) => n.clamp(1, 8),
            (To::Item, l) => l.unwrap_or(before),
            // (measured: Previous Level makes body text an item on the level of the item before)
            (To::Step(by), l) => {
                let l = match l {
                    None if by < 0 => before as i8,
                    l => l.unwrap_or(before) as i8 + by,
                };
                if l > 8 {
                    wp.flash("ERROR: There are only eight levels");
                    return false;
                }
                l.max(1) as u8
            }
        };
        if level > 0 {
            before = level;
        }
        plan.push((s, t, num, now, level));
    }
    if plan.iter().all(|p| p.3.unwrap_or(0) == p.4) {
        return true;
    }
    let first_new = plan.iter().find(|p| p.2.is_none() && p.4 > 0).map(|p| p.0);
    // what an outline starts with: its style, and outline mode, so that
    // Enter goes on with the next number
    let mut open = vec![];
    if let Some(s) = first_new {
        if !outline_mode(&e.doc, s) {
            open.push(El::Code(Code::Outline(true)));
        }
        if fresh(&e.doc) {
            open.push(El::Code(Code::ParNumDef(preset(0))));
        }
    }
    let mut d = Draft { els: els.clone(), cur: e.cursor };
    for &(s, t, num, now, level) in plan.iter().rev() {
        match (num, level) {
            (Some(k), 0) => d.unnumber(s, k),
            (Some(k), l) => match &mut d.els[k] {
                El::Code(Code::ParNum(Some(f))) => *f = l,
                _ => {
                    let now = now.unwrap_or(1);
                    for _ in now..l {
                        d.insert(k, vec![El::Code(Code::Tab)]);
                    }
                    for n in 0..now.saturating_sub(l) as usize {
                        // (the tab or indent nearest to the number)
                        let tab = (s..k - n).rev().find(|&i| matches!(d.els[i], El::Code(Code::Tab | Code::Indent | Code::DblIndent)));
                        if let Some(i) = tab {
                            d.remove(i);
                        }
                    }
                }
            },
            (None, 0) => {}
            (None, l) => {
                let at = text_start(&d.els, s, t);
                let mut new = if first_new == Some(s) { std::mem::take(&mut open) } else { vec![] };
                new.extend(item(l));
                d.insert(at, new);
            }
        }
    }
    outline::put(wp, d.els, d.cur);
    true
}

/// Is the paragraph of the cursor an outline item?
pub fn on_item(wp: &Wp) -> bool {
    let e = wp.ed_ref();
    cursor_para(e).is_some_and(|(s, t)| num_in(&e.doc.els, s, t).is_some())
}

/// Ctrl-T: an item becomes body text, body text an item.
pub fn toggle(wp: &mut Wp) {
    let to = if on_item(wp) { To::Body } else { To::Item };
    adjust(wp, to);
}

/// Enter in an outline of the 6.2 interface: `Some(codes)` is what goes
/// in for it.  Behind an item with an indent (as this interface makes
/// them) the next one on the same level; behind body text only the
/// return.  None: as in 5.1.
pub fn next_item(e: &crate::editor::Editor) -> Option<Vec<El>> {
    let els = &e.doc.els;
    let (s, t) = cursor_para(e)?;
    match num_in(els, s, t) {
        Some(k) if els.get(k + 1).is_some_and(|x| *x == El::Code(Code::Indent) || is_family_mark(x)) => {
            if e.cursor <= k {
                return Some(vec![El::Code(Code::HRt)]);
            }
            let mut v = vec![El::Code(Code::HRt)];
            match els[k] {
                El::Code(Code::ParNum(Some(l))) => v.extend([El::Code(Code::ParNum(Some(l))), El::Code(Code::Indent)]),
                _ => v.extend(item(par_num_level(els, k))),
            }
            Some(v)
        }
        Some(_) => None,
        // (right behind [Outline On], with no number yet, Enter puts in the first one: 5.1)
        None => {
            let on = els[..s].iter().rposition(|x| *x == El::Code(Code::Outline(true)))?;
            els[on..s].iter().any(is_num).then(|| vec![El::Code(Code::HRt)])
        }
    }
}

// ------------------------------------------------------- whole outlines

/// Begin New Outline with the numbering `def`: the text before the cursor
/// keeps its line, what is behind it is the first item; in front of an
/// item the new outline gets a line of its own (measured).
pub fn begin(wp: &mut Wp, def: ParNumDef) {
    let e = wp.ed_ref();
    let Some((s, t)) = cursor_para(e) else { return wp.flash(IN_TABLE) };
    let doc = &e.doc;
    let els = &doc.els;
    let c = e.cursor.clamp(s, t);
    let mut new = vec![El::Code(Code::Outline(true))];
    if els[..s].iter().any(is_num) || num_in(els, s, t).is_some() || def != def_at(doc, c) {
        new.push(El::Code(Code::ParNumDef(def)));
    }
    new.extend(item(1));
    let mut d = Draft { els: els.clone(), cur: c };
    let text = |x: &El| !crate::editor::is_invisible(x) && !matches!(x, El::Code(Code::Tab | Code::Indent | Code::ParNum(_)));
    // (an item with nothing in it keeps its line, too: measured)
    let empty_item = num_in(els, s, c).is_some() && !els[c..t].iter().any(|x| text(x) && !is_end(x));
    let written = empty_item || els[s..c].iter().any(text);
    match num_in(els, s, t) {
        _ if written => {
            new.insert(0, El::Code(Code::HRt));
            d.insert(c, new);
        }
        Some(_) => {
            let n = new.len();
            new.push(El::Code(Code::HRt));
            d.insert(s, new);
            d.cur = s + n;
        }
        None => {
            let at = text_start(els, s, t);
            d.cur = d.cur.max(at);
            d.insert(at, new);
        }
    }
    outline::put(wp, d.els, d.cur);
}

/// End Outline: at the cursor, on a line of its own (measured).
pub fn end(wp: &mut Wp) {
    let e = wp.ed_ref();
    let Some((s, _)) = cursor_para(e) else { return wp.flash(IN_TABLE) };
    let c = e.cursor;
    let mut new = vec![El::Code(Code::Outline(false))];
    if e.doc.els[s..c].iter().any(|x| !crate::editor::is_invisible(x)) {
        new.insert(0, El::Code(Code::HRt));
    }
    let mut d = Draft { els: e.doc.els.clone(), cur: c };
    d.insert(c, new);
    outline::put(wp, d.els, d.cur);
}

/// Outline Style: the numbering `def` for the whole outline the cursor is
/// in, from its first item on (measured); each number keeps its value.
/// Where there is no outline it goes in at the cursor.
pub fn restyle(wp: &mut Wp, def: ParNumDef) {
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let c = e.cursor.min(els.len());
    let switch = |x: &El| matches!(x, El::Code(Code::Outline(_)));
    let start = els[..c].iter().rposition(switch).map_or(0, |i| i + 1);
    let stop = els[start..].iter().position(|x| switch(x)).map_or(els.len(), |i| start + i);
    let Some(first) = num_in(els, start, stop) else {
        wp.ed().insert_format(Code::ParNumDef(def));
        return wp.after_edit();
    };
    let with = |starts: &dyn Fn(usize) -> u32| ParNumDef { levels: def.levels.iter().enumerate().map(|(k, l)| NumLevel { start: starts(k), ..l.clone() }).collect(), ..def.clone() };
    let mut d = Draft { els: els.clone(), cur: c };
    for x in &mut d.els[start..stop] {
        if let El::Code(Code::ParNumDef(old)) = x {
            *old = with(&|k| old.levels.get(k).map_or(1, |l| l.start));
        }
    }
    if !d.els[start..first].iter().any(|x| matches!(x, El::Code(Code::ParNumDef(_)))) {
        // (numbers before this outline: they go on where they were)
        let go_on = els[..start].iter().any(is_num);
        let was = def_at(&e.doc, first);
        let new = with(&|k| if go_on { crate::styles::GO_ON } else { was.levels.get(k).map_or(1, |l| l.start) });
        let s = para_from(els, first).max(start);
        d.insert(s, vec![El::Code(Code::ParNumDef(new))]);
    }
    outline::put(wp, d.els, d.cur);
}

/// Set Paragraph Number: the numbers go on from `text` (`5`, `2.3`), in
/// front of the paragraph of the cursor.  False: not a number.
pub fn set_number(wp: &mut Wp, text: &str) -> bool {
    let text = text.trim();
    let part = |p: &str| p.parse::<u32>().is_ok_and(|n| n > 0) || p.len() == 1 && p.starts_with(|c: char| c.is_ascii_alphabetic());
    if text.is_empty() || !text.split(['.', ',', ' ']).filter(|p| !p.is_empty()).all(part) || !text.contains(|c: char| c.is_alphanumeric()) {
        wp.flash("ERROR: Invalid entry");
        return false;
    }
    let e = wp.ed_ref();
    let Some((s, t)) = cursor_para(e) else {
        wp.flash(IN_TABLE);
        return false;
    };
    let mut def = if fresh(&e.doc) { preset(0) } else { def_at(&e.doc, s) };
    // (a definition the paragraph starts with already gives way to this one)
    let at = text_start(&e.doc.els, s, t);
    let old = (s..at).rev().find(|&k| matches!(e.doc.els[k], El::Code(Code::ParNumDef(_))));
    let mut d = Draft { els: e.doc.els.clone(), cur: e.cursor };
    if let Some(k) = old {
        if let El::Code(Code::ParNumDef(o)) = &d.els[k] {
            def = o.clone();
        }
        d.remove(k);
    }
    def.set_start_text(text);
    d.insert(at - usize::from(old.is_some()), vec![El::Code(Code::ParNumDef(def))]);
    outline::put(wp, d.els, d.cur);
    true
}

/// Block what Move/Copy works on: the block that is on, else the family
/// of the cursor.
fn take_family(wp: &mut Wp) -> bool {
    if wp.ed_ref().block_anchor.is_some() {
        return true;
    }
    let Some((mut s, t)) = outline::family(wp.ed_ref()) else {
        wp.flash(NO_FAMILY);
        return false;
    };
    // (what starts the outline in front of its first item stays there)
    while matches!(wp.ed_ref().doc.els.get(s), Some(El::Code(Code::Outline(_) | Code::ParNumDef(_)))) {
        s += 1;
    }
    let e = wp.ed();
    e.block_anchor = Some(s);
    e.cursor = t;
    true
}

/// Move/Copy, entry `k`: 0 Move, 1 Copy (both wait for Enter), 2 Cut (to
/// the clipboard), 3 Paste.  False: refused.
pub fn move_copy(wp: &mut Wp, k: usize) -> bool {
    if k == 3 {
        if !crate::move62::can_paste(wp) {
            wp.flash("Nothing to paste");
            return false;
        }
        wp.ed().block_anchor = None;
        crate::move62::paste(wp);
        return true;
    }
    let (back, blocked) = (wp.ed_ref().cursor, wp.ed_ref().block_anchor.is_some());
    if !take_family(wp) {
        return false;
    }
    match k {
        0 => {
            crate::move62::handle_key(wp, crate::keys::K62_CUT_PASTE);
        }
        1 => {
            crate::move62::handle_key(wp, crate::keys::K62_COPY_PASTE);
            if !blocked {
                wp.ed().cursor = back;
                wp.after_edit();
            }
        }
        _ => crate::move62::cut(wp),
    }
    true
}

/// Hide/Show, entry `k` (but Show Levels, which asks): 0 Hide Family,
/// 1 Show Family, 3 Hide Outline, 4 Hide or Show Body Text.
pub fn hide_show(wp: &mut Wp, k: usize) -> bool {
    match k {
        0 | 1 if outline::family(wp.ed_ref()).is_none() => {
            wp.flash(NO_FAMILY);
            return false;
        }
        0 => outline::hide_family(wp),
        1 => outline::show_family(wp),
        3 => outline::hide_items(wp),
        _ => outline::toggle_body(wp),
    }
    true
}

/// The labels of the menu Tools, Outline that change with the cursor and
/// with what is shown; any other label as it is.
pub fn menu_label(wp: &Wp, label: &'static str) -> &'static str {
    match label {
        ITEM_LABEL if on_item(wp) => "~Change to Body Text",
        BODY_LABEL if wp.ed_ref().outline.hide_body => "Show Body ~Text",
        l => l,
    }
}

pub const ITEM_LABEL: &str = "~Change to Outline Level";
pub const BODY_LABEL: &str = "Hide Body ~Text";

// ---------------------------------------------------------------- the box

#[derive(Clone, Copy, PartialEq, Debug)]
enum P {
    Begin,
    Level,
    Style,
    Number,
    End,
    Adjust,
    Bar,
    Edit,
    Hide,
    Move,
    Ok,
    Cancel,
}

/// The order of Tab (measured).
const ORDER: [P; 12] = [P::Begin, P::Level, P::Style, P::Number, P::End, P::Adjust, P::Bar, P::Edit, P::Hide, P::Move, P::Ok, P::Cancel];

/// Mouse: an entry of a group is `GROUP * (1 + its group) + entry`, a
/// level of the list Show `SHOW + level`.
const GROUP: usize = 100;
const SHOW: usize = 900;
/// The list Show: its button Cancel.
const SHOW_CANCEL: usize = 9;

pub struct OutlineBox {
    focus: P,
    /// the entry with the focus of the open group (`focus`)
    at: Option<usize>,
    /// the level or the number being typed
    field: Option<Field>,
    /// the list of Show Levels: 0 to 7 the levels, 8 All, 9 Cancel
    show: Option<usize>,
    /// opened over Outline Edit (Ctrl-O)
    in_edit: bool,
}

pub fn open() -> Box<dyn Screen> {
    Box::new(OutlineBox { focus: P::Ok, at: None, field: None, show: None, in_edit: false })
}

/// The box over Outline Edit: 8 is checked.
pub fn open_in_edit() -> Box<dyn Screen> {
    Box::new(OutlineBox { focus: P::Ok, at: None, field: None, show: None, in_edit: true })
}

/// The entries of the group `p`; the second value: not available now.
fn entries(wp: &Wp, p: P) -> Vec<(&'static str, bool)> {
    match p {
        P::Adjust => {
            let item = on_item(wp);
            vec![("~Next Level (Tab)", false), ("~Previous Level (Shft+Tab)", false), ("~Change to Body Text (Ctrl+T)", !item), ("~Change to Outline Level (Ctrl+T)", item)]
        }
        P::Hide => {
            let body = if wp.ed_ref().outline.hide_body { "Show ~Body Text" } else { "Hide ~Body Text" };
            vec![("~- Hide Family", false), ("~+ Show Family", false), ("~Show Levels", false), ("Hide ~Outline", false), (body, false)]
        }
        P::Move if wp.ed_ref().block_anchor.is_some() => vec![("~Move Paragraph", false), ("~Copy Paragraph", false), ("Cu~t Paragraph", false), ("~Paste", false)],
        P::Move => vec![("~Move Family", false), ("~Copy Family", false), ("Cu~t Family", false), ("~Paste", false)],
        _ => vec![],
    }
}

/// The level of the paragraph of the cursor (body text: 1), as the field
/// Insert Outline Level shows it.
fn level_now(wp: &Wp) -> u8 {
    let e = wp.ed_ref();
    cursor_para(e).and_then(|(s, t)| num_in(&e.doc.els, s, t)).map_or(1, |k| par_num_level(&e.doc.els, k))
}

impl OutlineBox {
    /// The focus on `p`; a field starts to be typed in, a group stays shut.
    fn go(&mut self, wp: &Wp, p: P) {
        self.focus = p;
        self.at = None;
        self.field = match p {
            P::Level => Some(Field::new(&level_now(wp).to_string(), true)),
            P::Number => Some(Field::new("1", true)),
            _ => None,
        };
    }

    fn step(&mut self, wp: &Wp, fwd: bool) {
        let k = ORDER.iter().position(|&p| p == self.focus).unwrap_or(0);
        self.go(wp, ORDER[dlg::step(k, ORDER.len(), fwd)]);
    }

    /// What was asked for is done: the box closes (refused: it stays,
    /// under the message).
    fn done(&self, ok: bool) -> Outcome {
        if ok { Outcome::Close } else { Outcome::Keep }
    }

    fn act(&mut self, wp: &mut Wp, p: P) -> Outcome {
        self.go(wp, p);
        match p {
            // (refused at once, and the box stays, as with the other choices)
            P::Begin | P::End if cursor_para(wp.ed_ref()).is_none() => {
                wp.flash(IN_TABLE);
                Outcome::Keep
            }
            P::Begin => Outcome::Replace(crate::styles_ui::outline_list_for(wp, crate::styles_ui::Take::Begin)),
            P::Style => Outcome::Replace(crate::styles_ui::outline_list_for(wp, crate::styles_ui::Take::Whole)),
            P::Level | P::Number => Outcome::Keep,
            P::End => {
                end(wp);
                Outcome::Close
            }
            P::Adjust | P::Hide | P::Move => {
                self.at = entries(wp, p).iter().position(|e| !e.1);
                Outcome::Keep
            }
            P::Bar => {
                outline::toggle_bar(wp);
                Outcome::Close
            }
            P::Edit if self.in_edit => Outcome::CloseAll,
            P::Edit => Outcome::Replace(outline::edit_screen(wp)),
            P::Ok | P::Cancel => Outcome::Close,
        }
    }

    /// Entry `k` of the group `p`.
    fn entry(&mut self, wp: &mut Wp, p: P, k: usize) -> Outcome {
        if entries(wp, p).get(k).is_none_or(|e| e.1) {
            return Outcome::Keep;
        }
        (self.focus, self.at, self.field) = (p, Some(k), None);
        match (p, k) {
            (P::Adjust, k) => {
                let ok = adjust(wp, [To::Step(1), To::Step(-1), To::Body, To::Item][k]);
                self.done(ok)
            }
            (P::Hide, 2) => {
                // (6.2 puts the focus on Cancel)
                self.show = Some(SHOW_CANCEL);
                Outcome::Keep
            }
            (P::Hide, k) => {
                let ok = hide_show(wp, k);
                self.done(ok)
            }
            (_, k) => match move_copy(wp, k) {
                // (Outline Edit ends: the cursor goes where the text is to go)
                true if k < 2 && self.in_edit => Outcome::CloseAll,
                ok => self.done(ok),
            },
        }
    }

    fn field_key(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let level = self.focus == P::Level;
        let Some(f) = self.field.as_mut() else { return Outcome::Keep };
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Tab | Func::Down) => self.step(wp, true),
            Input::Func(Func::MarRel | Func::Up) => self.step(wp, false),
            Input::Func(Func::Enter | Func::Exit) => {
                let t = f.string();
                let ok = match t.trim().parse::<u8>() {
                    Ok(n) if level => adjust(wp, To::Level(n)),
                    _ => set_number(wp, &t),
                };
                return self.done(ok);
            }
            // (a digit is taken at once, measured)
            Input::Char(c @ '1'..='8') if level => {
                let ok = adjust(wp, To::Level(*c as u8 - b'0'));
                return self.done(ok);
            }
            _ if level => {}
            Input::Char(c) if !c.is_ascii_alphanumeric() && !".,".contains(*c) || f.text.len() >= 24 && !f.fresh => {}
            _ => {
                f.key(i);
            }
        }
        Outcome::Keep
    }

    fn group_key(&mut self, wp: &mut Wp, i: &Input, at: usize) -> Outcome {
        let list = entries(wp, self.focus);
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(f @ (Func::Tab | Func::MarRel)) => self.step(wp, *f == Func::Tab),
            Input::Func(f @ (Func::Up | Func::Down | Func::Left | Func::Right)) => {
                let mut fo = dlg::Focus::new(at);
                fo.key_skip(&Input::Func(f.clone()), list.len(), |k| list[k].1);
                self.at = Some(fo.at);
            }
            Input::Func(Func::Enter) | Input::Char(' ') => return self.entry(wp, self.focus, at),
            Input::Func(Func::Exit) => return Outcome::Close,
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                let by_number = c.to_digit(10).and_then(|d| (d as usize).checked_sub(1)).filter(|&k| k < list.len());
                if let Some(k) = by_number.or_else(|| list.iter().position(|e| !e.1 && dlg::mnemonic(e.0) == Some(c))) {
                    return self.entry(wp, self.focus, k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn show_key(&mut self, wp: &mut Wp, i: &Input, at: usize) -> Outcome {
        let pick = match i {
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => SHOW_CANCEL,
            Input::Func(Func::Enter) | Input::Char(' ') => at,
            Input::Char(c @ '1'..='8') => *c as usize - '1' as usize,
            Input::Char('a' | 'A') => 8,
            _ => {
                if let Some(fwd) = dlg::focus_step(i) {
                    self.show = Some(dlg::step(at, SHOW_CANCEL + 1, fwd));
                }
                return Outcome::Keep;
            }
        };
        self.pick_levels(wp, pick)
    }

    /// Line `k` of the list Show.
    fn pick_levels(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        self.show = None;
        if k >= SHOW_CANCEL {
            // (6.2: back in the box, the focus on OK, measured)
            self.go(wp, P::Ok);
            return Outcome::Keep;
        }
        outline::show_levels(wp, if k == 8 { 0 } else { k as u8 + 1 });
        // (All: the body text, too, measured)
        if k == 8 && wp.ed_ref().outline.hide_body {
            outline::toggle_body(wp);
        }
        Outcome::Close
    }
}

impl Screen for OutlineBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(at) = self.show {
            return self.show_key(wp, i, at);
        }
        if self.field.is_some() {
            return self.field_key(wp, i);
        }
        if let Some(at) = self.at {
            return self.group_key(wp, i, at);
        }
        let p = match i {
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return Outcome::Close,
            Input::Func(Func::CtrlLetter('O')) => P::Edit,
            Input::Func(Func::Enter) | Input::Char(' ') => self.focus,
            Input::Func(Func::AltLetter(c)) | Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'b' => P::Begin,
                '2' | 'i' => P::Level,
                '3' | 'o' => P::Style,
                '4' | 's' => P::Number,
                '5' | 'e' => P::End,
                '6' | 'a' => P::Adjust,
                '7' | 'd' => P::Bar,
                '8' | 't' => P::Edit,
                '9' | 'h' => P::Hide,
                'm' => P::Move,
                _ => return Outcome::Keep,
            },
            _ => {
                if let Some(fwd) = dlg::focus_step(i) {
                    self.step(wp, fwd);
                }
                return Outcome::Keep;
            }
        };
        self.act(wp, p)
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        match (self.show, n) {
            (Some(_), n) if n >= SHOW => self.pick_levels(wp, n - SHOW),
            (Some(_), _) => Outcome::Keep,
            // (OK takes the number being typed, as Enter does)
            (None, n) if ORDER.get(n) == Some(&P::Ok) && self.field.is_some() && self.focus == P::Number => self.field_key(wp, &Input::Func(Func::Enter)),
            (None, n) if n < ORDER.len() => self.act(wp, ORDER[n]),
            (None, n) => match n / GROUP {
                1 => self.entry(wp, P::Adjust, n % GROUP),
                2 => self.entry(wp, P::Hide, n % GROUP),
                3 => self.entry(wp, P::Move, n % GROUP),
                _ => Outcome::Keep,
            },
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let before = self.show.is_some().then(|| g.cells.clone());
        // (a narrow screen: the four groups without their frames, Hide/Show
        // and Move/Copy beside each other)
        let slim = g.cols < 72;
        let (w, h) = if slim { (40.min(g.cols), 21.min(if g.rows >= 20 { g.rows - 1 } else { g.rows })) } else { (72, 18.min(g.rows)) };
        // (one column left of the middle, as in 6.2)
        let (_, y) = dlg::place(g, w, h);
        // (the status line stays in view)
        let y = if slim && g.rows >= 20 { y.min(g.rows - 1 - h) } else { y };
        let x = g.cols.saturating_sub(w + 1) / 2;
        dlg::frame(g, x, y, w, h, "Outline");
        // (a group or a field open: the numbers of the rest are hidden)
        let nums = self.at.is_none() && self.field.is_none();
        let hit = |p: P| HitAction::Select(ORDER.iter().position(|&q| q == p).unwrap_or(0));
        // (on a small screen nothing over the frame at the bottom)
        let last = (y + h).saturating_sub(1);
        let mut cursor = None;
        let oy = if slim { y + 1 } else { y + 3 };
        if !slim {
            dlg::group(g, x + 2, y + 2, 40, 7, "Outline Options");
        }
        let rows = [(P::Begin, '1', "~Begin New Outline..."), (P::Level, '2', "~Insert Outline Level (1-8):"), (P::Style, '3', "~Outline Style..."), (P::Number, '4', "~Set Paragraph Number:"), (P::End, '5', "~End Outline")];
        let name: String = style_name(wp).chars().take(12).collect();
        for (k, (p, n, label)) in rows.into_iter().enumerate() {
            let ry = oy + k;
            if ry >= last {
                break;
            }
            if nums {
                g.text(x + 4, ry, &format!("{n}."), dlg::MN);
            }
            let typing = self.field.is_some() && self.focus == p;
            let e = if typing {
                g.text(x + 7, ry, &label.replace('~', ""), dlg::MN)
            } else if nums {
                dlg::label(g, x + 7, ry, label, self.focus == p)
            } else {
                g.text(x + 7, ry, &label.replace('~', ""), dlg::BOX)
            };
            let e = match p {
                P::Level if !typing => g.text(x + 36, ry, &level_now(wp).to_string(), dlg::MN),
                P::Style => g.text(if slim { x + 25 } else { x + 28 }, ry, &name, dlg::BOX),
                P::Number if !typing => g.text(x + 30, ry, "1", dlg::MN),
                _ => e,
            };
            wp.hit(ry, x + 4, e, hit(p));
            if self.focus == p && nums {
                cursor = Some((x + 7, ry));
            }
        }
        let at3 = if slim { [(x, y + 6), (x, y + 11), (x + 19, y + 11)] } else { [(x + 2, y + 9), (x + 43, y + 2), (x + 43, y + 9)] };
        for ((p, n, title, gw), (gx, gy)) in [(P::Adjust, '6', "~Adjust Levels", 40), (P::Hide, '9', "~Hide/Show", 27), (P::Move, 'M', "~Move/Copy", 27)].into_iter().zip(at3) {
            let list = entries(wp, p);
            let title62 = if nums { format!("{n}. {title}") } else { dlg::unnumbered(title) };
            if !slim {
                dlg::group(g, gx, gy, gw, list.len() + 2, &title62);
            }
            if gy >= last {
                continue;
            }
            if slim {
                if nums {
                    g.text(gx + 2, gy, &format!("{n}."), dlg::MN);
                    dlg::label(g, gx + 5, gy, title, false);
                } else {
                    g.text(gx + 5, gy, &title.replace('~', ""), dlg::BOX);
                }
            }
            if self.focus == p && nums {
                dlg::label(g, gx + 5, gy, title, true);
                cursor = Some((gx + 5, gy));
            }
            wp.hit(gy, gx + 2, gx + 5 + dlg::width(title), hit(p));
            let base = GROUP * match p {
                P::Adjust => 1,
                P::Hide => 2,
                _ => 3,
            };
            let at = self.at.filter(|_| self.focus == p);
            for (k, (label, off)) in list.into_iter().enumerate() {
                let ry = gy + 1 + k;
                if ry >= last {
                    break;
                }
                if at.is_some() {
                    g.text(gx + 2, ry, &format!("{}.", k + 1), dlg::MN);
                }
                let plain = label.replace('~', "");
                let e = match at {
                    _ if off => g.text(gx + 5, ry, &plain, dlg::dim()),
                    Some(a) => dlg::label(g, gx + 5, ry, label, a == k),
                    None => g.text(gx + 5, ry, &plain, dlg::BOX),
                };
                if at == Some(k) {
                    cursor = Some((gx + 5, ry));
                }
                if !off {
                    wp.hit(ry, gx + 2, e, HitAction::Select(base + k));
                }
            }
        }
        for (k, (p, n, on, label)) in [(P::Bar, '7', wp.settings.outline_bar, "~Display Outline Bar"), (P::Edit, '8', self.in_edit, "Edi~t in Outline Mode (Ctrl+O)")].into_iter().enumerate() {
            let (ry, tx) = if slim { (y + 17 + k, x + 5) } else { (y + 15 + k, x + 7) };
            // (no room for them on 20 lines: 7 and 8 work all the same)
            if ry >= last || slim && ry + 2 >= y + h {
                break;
            }
            if nums {
                g.text(tx - 3, ry, &format!("{n}."), dlg::MN);
            }
            let label = format!("[{}] {label}", if on { 'X' } else { ' ' });
            let e = if nums { dlg::label(g, tx, ry, &label, self.focus == p) } else { g.text(tx, ry, &label.replace('~', ""), dlg::BOX) };
            wp.hit(ry, tx - 3, e, hit(p));
            if self.focus == p && nums {
                cursor = Some((tx, ry));
            }
        }
        // the number being typed: in a frame, over the lines around it
        if let Some(f) = &self.field {
            if self.focus == P::Level {
                cursor = Some((x + 36, oy + 1));
                g.text(x + 36, oy + 1, &f.string(), dlg::SEL);
            } else {
                let fx = if slim { x + 27 } else { x + 30 };
                dlg::inner(g, fx - 1, oy + 2, 12, 3, "");
                let c = f.draw(g, fx, oy + 3, 10, if f.fresh { dlg::SEL } else { dlg::BOX });
                // (at its start until something is typed, measured)
                cursor = Some((if f.fresh { fx } else { c }, oy + 3));
            }
        }
        let by = (y + h).saturating_sub(2);
        let row = [dlg::Btn::hit("OK", self.focus == P::Ok, Some(hit(P::Ok))), dlg::Btn::hit("Cancel", self.focus == P::Cancel, Some(hit(P::Cancel)))];
        let at = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        g.cursor = Some(cursor.unwrap_or(if self.focus == P::Cancel { (at[1] + 1, by) } else { (at[0] + 1, by) }));
        if let (Some(k), Some(before)) = (self.show, before) {
            dlg::make_inactive(g, &before);
            self.draw_show(wp, g, x + 45, y + 5, k);
        }
        #[cfg(test)]
        if self.show.is_none() && nums {
            let mut items: Vec<_> = rows.iter().map(|r| dlg::answer(r.1, r.2)).collect();
            items.extend([dlg::answer('6', "~Adjust Levels"), dlg::answer('7', "~Display Outline Bar"), dlg::answer('8', "Edi~t in Outline Mode"), dlg::answer('9', "~Hide/Show"), dlg::answer('m', "~Move/Copy")]);
            dlg::note_answers("Outline", items, vec!['1', '3']);
        }
    }
}

impl OutlineBox {
    /// The list Show over the box: the levels, All, Cancel.
    fn draw_show(&self, wp: &Wp, g: &mut Grid, x: usize, y: usize, at: usize) {
        let (w, h) = (10.min(g.cols), 14.min(g.rows));
        // (not over the status line)
        let (x, y) = (x.min(g.cols - w), y.min(g.rows.saturating_sub(h + 1)));
        dlg::frame(g, x, y, w, h, "Show");
        let last = (y + h).saturating_sub(1);
        for k in 0..9 {
            let ry = y + 2 + k;
            if ry >= last {
                break;
            }
            let label = if k == 8 { "~All".to_string() } else { format!("~{}", k + 1) };
            let e = dlg::label(g, x + 2, ry, &label, at == k);
            wp.hit(ry, x + 1, e.max(x + 9), HitAction::Select(SHOW + k));
            if at == k {
                g.cursor = Some((x + 2, ry));
            }
        }
        let by = (y + h).saturating_sub(2);
        dlg::button_hit(wp, g, x + 1, by, "Cancel", at == SHOW_CANCEL, Some(HitAction::Select(SHOW + SHOW_CANCEL)));
        if at == SHOW_CANCEL {
            g.cursor = Some((x + 2, by));
        }
    }
}
