//! Four features of the 6.x line that 5.1 lacks: Hidden Text, Drop Cap,
//! QuickFormat and Make It Fit.  The model lives with the other codes
//! (`Attr::Hidden`, `Fmt::DropCap`, `DocOpts::hide_hidden`); here are the
//! menus of both interfaces and what they do to the document.

use crate::dlg::{self, BOX, MN};
use crate::doc::*;
use crate::editor::{Editor, is_invisible};
use crate::fmt::{DropOpt, Fmt};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::layout::Metrics;
use crate::screens::{MenuLine, Prompt};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;

// =========================================================== Hidden Text

/// Mark text as hidden (Block on: the block; else switch the attribute on
/// or off at the cursor, like Bold).
pub fn hidden_toggle(wp: &mut Wp) {
    if wp.ed_ref().block_anchor.is_some() {
        wp.attr_block(Attr::Hidden);
    } else {
        wp.ed().toggle_attr(Attr::Hidden);
    }
    wp.after_edit();
}

/// The document's switch: hidden text shown (and printed) or not.
pub fn show_hidden(wp: &mut Wp, show: bool) {
    let e = wp.ed();
    if e.doc.opts.hide_hidden == show {
        e.doc.opts.hide_hidden = !show;
        e.dirty();
        e.relayout();
        e.settle_kept();
    }
    wp.after_edit();
    wp.flash(if show { "Hidden text is shown and printed" } else { "Hidden text is not shown and not printed" });
}

/// Font, Hidden Text.  5.1 look: a menu line whose choices act at once;
/// 6.x look: a box with two check boxes and OK.
pub fn hidden_text(wp: &mut Wp) {
    let s = hidden_screen(wp);
    wp.push(s);
}

pub fn hidden_screen(wp: &Wp) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let shown = !e.doc.opts.hide_hidden;
    if dlg::on() {
        let on = e.block_anchor.is_none() && e.doc.attrs_at(e.cursor).has(Attr::Hidden);
        return Box::new(HiddenBox { hidden: on, was: on, show: shown, at: 2 });
    }
    let show_item = if shown { "~Show All Hidden Text: Yes" } else { "~Show All Hidden Text: No" };
    MenuLine::new(&["~Hidden Text", show_item], move |wp, k| {
        match k {
            0 => hidden_toggle(wp),
            _ => show_hidden(wp, !shown),
        }
        None
    })
}

/// Ctrl-F8, 6 Other of the 5.1 menus: what 6.x added to Font.
pub fn font_other_screen(wp: &Wp) -> Box<dyn Screen> {
    let shown = !wp.ed_ref().doc.opts.hide_hidden;
    let show_item = if shown { "~Show All Hidden Text: Yes" } else { "~Show All Hidden Text: No" };
    MenuLine::new(&["~Hidden Text", show_item, "~Drop Cap", "Font Se~tup", "~Number Form"], move |wp, k| {
        match k {
            0 => hidden_toggle(wp),
            1 => show_hidden(wp, !shown),
            3 => return Some(crate::fontsetup::screen()),
            4 => return Some(number_form_menu(wp)),
            _ => return Some(drop_cap_screen(wp)),
        }
        None
    })
}

/// Number Form (an addition of this program; the Font menu of the menu
/// bar, Ctrl-F8, 6, 5 in 5.1): which figures of the font print from here
/// on, or in the block.
pub fn number_form(wp: &mut Wp) {
    let m = number_form_menu(wp);
    wp.push(m);
}

fn number_form_menu(wp: &Wp) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let at = e.block_range().map_or(e.cursor, |b| b.0);
    let now = crate::fmt::state_at(&e.doc, at).num_form;
    MenuLine::new(&["~Default", "~Lining", "~Old Style", "~Proportional", "~Tabular"], move |wp, k| {
        // (the form and the width are chosen one by one; Default: both)
        let (figures, width) = match k {
            0 => (0, 0),
            1 | 2 => (k as u8, now.1),
            _ => (now.0, k as u8 - 2),
        };
        let code = Code::Fmt(Fmt::NumForm { figures, width });
        let font = wp.ed_ref().format_state_at(at).font.name;
        if let Some((_, end)) = wp.ed_ref().block_range() {
            let was = crate::fmt::state_at(&wp.ed_ref().doc, end).num_form;
            crate::dlg_font::around_block(wp, &[(code, Code::Fmt(Fmt::NumForm { figures: was.0, width: was.1 }))]);
            if !wp.settings.block_stays {
                wp.ed().block_anchor = None;
            }
        } else {
            wp.ed().insert_format(code);
        }
        wp.after_edit();
        // (no other figures there: either the font has the usual ones of
        // this form already, or it has none)
        let asked = crate::fmt::num_forms(if k < 3 { figures } else { 0 }, if k > 2 { width } else { 0 });
        if asked != 0 && !crate::pagerender::has_figures(&font, asked) {
            wp.flash(&format!("{font} has no other figures for this form: they stay as they are"));
        }
        None
    })
    .prefix("Number Form: ")
}

struct HiddenBox {
    hidden: bool,
    was: bool,
    show: bool,
    /// the focus: 0 and 1 the check boxes, 2 OK, 3 Cancel
    at: usize,
}

impl Screen for HiddenBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab and the arrows move the focus; Enter or Space acts on it
        if let Some(fwd) = dlg::focus_step(i) {
            self.at = dlg::step(self.at, 4, fwd);
            return Outcome::Keep;
        }
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.at != 2 {
            match self.at {
                0 => self.hidden = !self.hidden,
                1 => self.show = !self.show,
                _ => return Outcome::Close,
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter | Func::Exit) | Input::Char(' ') => {
                if self.show == wp.ed_ref().doc.opts.hide_hidden {
                    show_hidden(wp, self.show);
                }
                // (last: the cursor then stands between the two codes)
                if self.hidden != self.was {
                    hidden_toggle(wp);
                }
                Outcome::Close
            }
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Char('1' | 'h' | 'H') => {
                self.hidden = !self.hidden;
                Outcome::Keep
            }
            Input::Char('2' | 's' | 'S') => {
                self.show = !self.show;
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (42.min(g.cols), 8);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Hidden Text");
        for (k, (label, on)) in [("~Hidden Text", self.hidden), ("~Show All Hidden Text", self.show)].into_iter().enumerate() {
            let row = y + 2 + 2 * k;
            let c = g.text(x + 2, row, &format!("{}. ", k + 1), MN);
            let c = g.text(c, row, if on { "[X] " } else { "[ ] " }, BOX);
            dlg::label(g, c, row, label, self.at == k);
            wp.hit(row, x + 1, x + w - 1, HitAction::Input(Input::Char(if k == 0 { '1' } else { '2' })));
            if self.at == k {
                g.cursor = Some((x + 6, row));
            }
        }
        let by = y + h - 2;
        let e = dlg::ok_cancel(wp, g, x, w, by, self.at != 3, self.at == 3, Input::Func(Func::Exit)) + 8;
        match self.at {
            2 => g.cursor = Some((x + w - 19, by)),
            3 => g.cursor = Some((e + 3, by)),
            _ => {}
        }
    }
}

// ============================================================== Drop Cap

/// Where the paragraph around `idx` starts and ends (its [HRt] excluded).
pub(crate) fn para_bounds(els: &[El], idx: usize) -> (usize, usize) {
    let brk = |e: &El| matches!(e, El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblDef { .. } | Code::TblOff));
    let idx = idx.min(els.len());
    let s = els[..idx].iter().rposition(brk).map(|p| p + 1).unwrap_or(0);
    let e = els[idx..].iter().position(brk).map(|p| p + idx).unwrap_or(els.len());
    (s, e)
}

/// The `[Drop Cap]` code of the paragraph around `idx`, if it has one.
pub fn drop_cap_of(els: &[El], idx: usize) -> Option<(usize, u8, bool)> {
    let (s, e) = para_bounds(els, idx);
    els[s..e].iter().enumerate().find_map(|(k, x)| match x {
        El::Code(Code::Fmt(Fmt::DropCap { lines, margin })) => Some((s + k, *lines, *margin)),
        _ => None,
    })
}

/// Give the paragraph at the cursor a drop cap (`None`: take it away).
/// The code goes right before the paragraph's first letter; in an empty
/// paragraph the next letter typed gets it.
pub fn set_drop_cap(e: &mut Editor, cap: Option<(u8, bool)>) {
    // (not among the codes that start a table)
    e.cursor = crate::editor::insertion_place(&e.doc.els, e.cursor.min(e.doc.els.len()));
    let old = drop_cap_of(&e.doc.els, e.cursor);
    if old.map(|o| (o.1, o.2)) == cap {
        return;
    }
    e.snapshot();
    if let Some((k, ..)) = old {
        e.doc.els.remove(k);
        if e.cursor > k {
            e.cursor -= 1;
        }
    }
    if let Some((lines, margin)) = cap {
        let (s, end) = para_bounds(&e.doc.els, e.cursor);
        let at = (s..end).find(|&k| !is_invisible(&e.doc.els[k])).unwrap_or(if s == end { s } else { e.cursor.clamp(s, end) });
        e.doc.els.insert(at, El::Code(Code::Fmt(Fmt::DropCap { lines: lines.clamp(2, 9), margin })));
        if e.cursor >= at {
            e.cursor += 1;
        }
    }
    e.dirty();
    e.relayout();
}

/// The options in effect for a drop cap that stands at `k` (the last
/// `[Drop Cap Def]` before it).
pub fn drop_opt_at(doc: &Document, k: usize) -> DropOpt {
    doc.initial_codes
        .iter()
        .chain(doc.els[..k.min(doc.els.len())].iter())
        .rev()
        .find_map(|e| match e {
            El::Code(Code::Fmt(Fmt::DropCapOpt(o))) => Some((**o).clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Give the drop cap of the paragraph at the cursor these options (the
/// paragraph gets a drop cap if it has none).  A `[Drop Cap Def]` goes
/// right before its `[Drop Cap]`; the drop caps further down keep what
/// they had.
pub fn set_drop_opt(e: &mut Editor, lines: u8, margin: bool, opt: DropOpt) {
    let opt = DropOpt { chars: opt.chars.min(DropOpt::MAX_CHARS), pct: if opt.pct >= 100 { 0 } else { opt.pct }, ..opt };
    let margin = margin || opt.pct >= 100;
    e.snapshot();
    set_drop_cap(e, Some((lines, margin)));
    let Some((mut k, ..)) = drop_cap_of(&e.doc.els, e.cursor) else { return };
    let old = drop_opt_at(&e.doc, k);
    if old != opt {
        // the next drop cap without a definition of its own keeps the old one
        let next = (k + 1..e.doc.els.len()).find(|&j| matches!(e.doc.els[j], El::Code(Code::Fmt(Fmt::DropCap { .. }))));
        if let Some(j) = next {
            if !matches!(e.doc.els[j - 1], El::Code(Code::Fmt(Fmt::DropCapOpt(_)))) {
                e.doc.els.insert(j, El::Code(Code::Fmt(Fmt::DropCapOpt(Box::new(old)))));
                if e.cursor >= j {
                    e.cursor += 1;
                }
            }
        }
        if k > 0 && matches!(e.doc.els[k - 1], El::Code(Code::Fmt(Fmt::DropCapOpt(_)))) {
            if drop_opt_at(&e.doc, k - 1) == opt {
                e.doc.els.remove(k - 1);
                if e.cursor >= k {
                    e.cursor -= 1;
                }
                k -= 1;
            } else {
                e.doc.els[k - 1] = El::Code(Code::Fmt(Fmt::DropCapOpt(Box::new(opt))));
            }
        } else {
            e.doc.els.insert(k, El::Code(Code::Fmt(Fmt::DropCapOpt(Box::new(opt)))));
            if e.cursor >= k {
                e.cursor += 1;
            }
        }
    }
    let _ = k;
    e.dirty();
    e.relayout();
}

/// The drop cap at the cursor as the menus show it: lines, in margin, options.
fn drop_now(wp: &Wp) -> (u8, bool, DropOpt) {
    let e = wp.ed_ref();
    match drop_cap_of(&e.doc.els, e.cursor) {
        Some((k, lines, margin)) => (lines, margin, drop_opt_at(&e.doc, k)),
        None => (3, false, DropOpt::default()),
    }
}

/// Change the drop cap at the cursor (one step of the options form).
fn drop_change(wp: &mut Wp, f: impl FnOnce(&mut u8, &mut bool, &mut DropOpt)) {
    let (mut lines, mut margin, mut opt) = drop_now(wp);
    let was = (lines, margin, opt.clone());
    f(&mut lines, &mut margin, &mut opt);
    let has = drop_cap_of(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_some();
    if !has || was != (lines, margin, opt.clone()) {
        set_drop_opt(wp.ed(), lines.clamp(2, 9), margin, opt);
        wp.after_edit();
    }
}

/// Drop Cap, Edit: the options of 6.x that this program has.  Every
/// choice changes the drop cap of the paragraph at once.
pub fn drop_cap_form() -> Box<dyn Screen> {
    // (6.2: the box Edit Drop Cap Definition, dropcap62.rs)
    if dlg::on() {
        return crate::ibox62::later(crate::dropcap62::edit_box);
    }
    use crate::menus::{Edit, Form, Item};
    use std::rc::Rc;
    fn it(key: char, label: &'static str, value: impl Fn(&Wp) -> String + 'static, edit: Edit) -> Item {
        Item { key, labels: vec![label], value: Rc::new(move |wp| vec![value(wp)]), edit }
    }
    let yn = |b: bool| if b { "Yes".to_string() } else { "No".to_string() };
    let attr = |key: char, label: &'static str, a: Attr| {
        it(key, label, move |wp| if drop_now(wp).2.attrs.has(a) { "Yes".into() } else { "No".into() }, Edit::YesNo(Rc::new(move |wp, on| drop_change(wp, |_, _, o| o.attrs.set(a, on)))))
    };
    let items = vec![
        it(
            '1',
            "~Number of Characters To Drop",
            |wp| drop_now(wp).2.chars.max(1).to_string(),
            Edit::Fields(Rc::new(|wp, v| match v[0].trim().parse::<u8>() {
                Ok(n) if (1..=DropOpt::MAX_CHARS).contains(&n) => drop_change(wp, |_, _, o| o.chars = n),
                _ => wp.flash("1 to 40 characters can be dropped"),
            })),
        ),
        it('2', "Drop First ~Word of Paragraph", move |wp| yn(drop_now(wp).2.chars == 0), Edit::YesNo(Rc::new(|wp, on| drop_change(wp, |_, _, o| o.chars = if on { 0 } else { o.chars.max(1) })))),
        it(
            '3',
            "~Height in Lines",
            |wp| drop_now(wp).0.to_string(),
            Edit::Fields(Rc::new(|wp, v| match v[0].trim().parse::<f64>().map(|x| x.round()) {
                Ok(n) if (2.0..=9.0).contains(&n) => drop_change(wp, |l, _, _| *l = n as u8),
                _ => wp.flash("A drop cap is 2 to 9 lines high"),
            })),
        ),
        it(
            '4',
            "Move Into ~Margin (Percent)",
            |wp| {
                let (_, margin, o) = drop_now(wp);
                if margin { "100".into() } else { o.pct.to_string() }
            },
            Edit::Fields(Rc::new(|wp, v| match v[0].trim().trim_end_matches('%').trim().parse::<u8>() {
                Ok(n) if n <= 100 => drop_change(wp, |_, m, o| {
                    *m = n == 100;
                    o.pct = if n == 100 { 0 } else { n };
                }),
                _ => wp.flash("0 to 100 percent"),
            })),
        ),
        it('7', "Wrap ~Text Around Drop Cap", move |wp| yn(drop_now(wp).2.wrap), Edit::YesNo(Rc::new(|wp, on| drop_change(wp, |_, _, o| o.wrap = on)))),
        it(
            'F',
            "~Font (empty: as the text)",
            |wp| drop_now(wp).2.font,
            Edit::Fields(Rc::new(|wp, v| {
                let name: String = v[0].trim().chars().filter(|c| *c != ';' && !c.is_control()).take(60).collect();
                drop_change(wp, |_, _, o| o.font = name);
            })),
        ),
        attr('B', "~Bold", Attr::Bold),
        attr('U', "~Underline", Attr::Underline),
        attr('I', "~Italics", Attr::Italic),
        attr('O', "~Outline", Attr::Outline),
        attr('S', "~Shadow", Attr::Shadow),
        attr('C', "Small ~Caps", Attr::SmallCaps),
    ];
    Form::new("Edit Drop Cap Definition", items)
}

/// Use Previous: the paragraph gets a drop cap like the last one before it.
fn drop_use_previous(wp: &mut Wp) {
    let e = wp.ed_ref();
    let (s, _) = para_bounds(&e.doc.els, e.cursor);
    let prev = e.doc.els[..s].iter().enumerate().rev().find_map(|(k, x)| match x {
        El::Code(Code::Fmt(Fmt::DropCap { lines, margin })) => Some((k, *lines, *margin)),
        _ => None,
    });
    match prev {
        Some((k, lines, margin)) => {
            let opt = drop_opt_at(&e.doc, k);
            set_drop_opt(wp.ed(), lines, margin, opt);
            wp.after_edit();
        }
        None => wp.flash("There is no drop cap before this paragraph"),
    }
}

/// Font, Drop Cap: In Text, In Margin, the height in lines, Off, and the
/// options of 6.x (Edit, Use Previous).
pub fn drop_cap(wp: &mut Wp) {
    let s = drop_cap_screen(wp);
    wp.push(s);
}

pub fn drop_cap_screen(wp: &Wp) -> Box<dyn Screen> {
    // (6.2: the box Drop Cap with its pictures, dropcap62.rs)
    if dlg::on() {
        return crate::dropcap62::drop_cap_box(wp);
    }
    let e = wp.ed_ref();
    let cur = drop_cap_of(&e.doc.els, e.cursor);
    let lines = cur.map(|c| c.1).unwrap_or(3);
    let margin = cur.is_some_and(|c| c.2);
    // a new drop cap is a plain one; one that is there keeps its options
    let opt = cur.map(|c| drop_opt_at(&e.doc, c.0)).unwrap_or_default();
    let height = format!("~Height in Lines: {lines}");
    let mut m = MenuLine::new(&["In ~Text", "In ~Margin", &height, "~Off", "~Edit", "~Previous"], move |wp, k| {
        match k {
            0 | 1 => {
                set_drop_opt(wp.ed(), lines, k == 1, opt);
                wp.after_edit();
            }
            2 => {
                return Some(Prompt::new("Drop cap height in lines (2-9): ", &lines.to_string(), move |wp, s| {
                    match s.and_then(|s| s.trim().parse::<u8>().ok()) {
                        Some(n) if (2..=9).contains(&n) => {
                            set_drop_opt(wp.ed(), n, margin, opt);
                            wp.after_edit();
                        }
                        Some(_) => wp.flash("A drop cap is 2 to 9 lines high"),
                        None => {}
                    }
                    None
                }));
            }
            3 => {
                set_drop_cap(wp.ed(), None);
                wp.after_edit();
            }
            4 => return Some(drop_cap_form()),
            _ => drop_use_previous(wp),
        }
        None
    })
    .prefix("Drop Cap: ")
    .keys62("12HOEP");
    m.title62 = "Drop Cap".into();
    m
}

// =========================================================== QuickFormat

/// The format QuickFormat copied.
#[derive(Clone, Debug, PartialEq)]
pub struct QuickFmt {
    pub font: FontSpec,
    pub attrs: AttrSet,
    pub para: Option<QuickPara>,
}

/// Its paragraph part: justification, line spacing, the indent codes at
/// the start of the paragraph and the paired style around it.
#[derive(Clone, Debug, PartialEq)]
pub struct QuickPara {
    pub just: Justify,
    pub spacing: u32,
    pub lead: Vec<El>,
    pub style: Option<String>,
}

thread_local! {
    /// QuickFormat is on while this holds a format.
    static QUICK: RefCell<Option<QuickFmt>> = const { RefCell::new(None) };
}

pub fn quick_armed() -> Option<QuickFmt> {
    QUICK.with(|q| q.borrow().clone())
}

pub fn quick_set(q: Option<QuickFmt>) {
    QUICK.with(|c| *c.borrow_mut() = q);
}

fn is_indent(e: &El) -> bool {
    matches!(e, El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::MarRel))
}

fn not_hidden(mut a: AttrSet) -> AttrSet {
    a.set(Attr::Hidden, false);
    a
}

/// The paired style open at `idx` (the innermost one).
fn style_at(els: &[El], idx: usize) -> Option<String> {
    let mut open: Vec<&String> = vec![];
    for e in &els[..idx.min(els.len())] {
        match e {
            El::Code(Code::StyleOn(n)) => open.push(n),
            El::Code(Code::StyleOff(n)) => {
                if let Some(p) = open.iter().rposition(|x| *x == n) {
                    open.remove(p);
                }
            }
            _ => {}
        }
    }
    open.last().map(|s| s.to_string())
}

/// Copy the format of the text at `idx`: font and attributes, and with
/// `para` the paragraph format too.
pub fn quick_capture(e: &Editor, idx: usize, para: bool) -> QuickFmt {
    let els = &e.doc.els;
    let (ps, pe) = para_bounds(els, idx);
    // the first letter at or after the place (codes in front of it count)
    let at = (idx.min(pe)..pe).find(|&k| els[k].is_char()).unwrap_or(idx.min(els.len()));
    let st = e.format_state_at(at);
    let para = para.then(|| {
        let first = (ps..pe).find(|&k| els[k].is_char()).unwrap_or(pe);
        let fs = e.format_state_at(first);
        let lead = els[ps..first].iter().take_while(|x| is_invisible(x) || is_indent(x)).filter(|x| is_indent(x)).cloned().collect();
        QuickPara { just: fs.just, spacing: fs.spacing, lead, style: style_at(els, first) }
    });
    QuickFmt { font: st.font, attrs: not_hidden(e.doc.attrs_at(at)), para }
}

/// Give the text `s..e` the copied font and attributes.  The text before
/// and after keeps what it had.  Returns the new end of the range.
fn quick_chars(ed: &mut Editor, s: usize, e: usize, q: &QuickFmt) -> usize {
    let (a0, a1) = (not_hidden(ed.doc.attrs_at(s)), not_hidden(ed.doc.attrs_at(e)));
    let (f0, f1) = (ed.format_state_at(s).font, ed.format_state_at(e).font);
    let mut inner: Vec<El> = ed.doc.els[s..e]
        .iter()
        .filter(|x| !matches!(x, El::Code(Code::Font(_))) && !matches!(x.code().and_then(|c| c.attr()), Some((a, _)) if a != Attr::Hidden))
        .cloned()
        .collect();
    let mut head: Vec<El> = Attr::ALL.iter().rev().filter(|a| a0.has(**a) && !q.attrs.has(**a)).map(|a| El::Code(Code::AttrOff(*a))).collect();
    if q.font != f0 {
        head.push(El::Code(Code::Font(q.font.clone())));
    }
    head.extend(Attr::ALL.iter().filter(|a| q.attrs.has(**a) && !a0.has(**a)).map(|a| El::Code(Code::AttrOn(*a))));
    let mut tail: Vec<El> = Attr::ALL.iter().rev().filter(|a| q.attrs.has(**a) && !a1.has(**a)).map(|a| El::Code(Code::AttrOff(*a))).collect();
    if q.font != f1 {
        tail.push(El::Code(Code::Font(f1)));
    }
    tail.extend(Attr::ALL.iter().filter(|a| a1.has(**a) && !q.attrs.has(**a)).map(|a| El::Code(Code::AttrOn(*a))));
    head.append(&mut inner);
    let end = s + head.len();
    head.append(&mut tail);
    ed.doc.els.splice(s..e, head);
    end
}

/// Give every paragraph that `s..e` touches the copied paragraph format.
/// Returns how the end of the range moved.
fn quick_paras(ed: &mut Editor, s: usize, e: usize, p: &QuickPara) -> isize {
    let len0 = ed.doc.els.len() as isize;
    let (first, _) = para_bounds(&ed.doc.els, s);
    let (_, last_end) = para_bounds(&ed.doc.els, e.max(s));
    // what the text after these paragraphs had
    let after = ed.format_state_at((last_end + 1).min(ed.doc.els.len()));
    // and what is in effect where they start
    let before = ed.format_state_at(first);
    let has_style = p.style.as_ref().is_some_and(|n| crate::styles::find_style(&ed.doc, n).is_some());
    // paragraph starts, last first so that the indices stay good
    let mut starts = vec![first];
    for k in first..last_end {
        if matches!(ed.doc.els[k], El::Code(Code::HRt | Code::HPg)) {
            starts.push(k + 1);
        }
    }
    let n = starts.len();
    for (pi, &ps) in starts.iter().enumerate().rev() {
        let els = &mut ed.doc.els;
        let (_, mut pe) = para_bounds(els, ps);
        if pi + 1 == n && pe + 1 < els.len() {
            // behind the last paragraph the old settings come back
            let mut back = vec![];
            if after.just != p.just {
                back.push(El::Code(Code::Just(after.just)));
            }
            if after.spacing != p.spacing {
                back.push(El::Code(Code::LineSpacing(after.spacing)));
            }
            // (behind its [HRt]; a paragraph that ends where a table or a
            // cell starts: in front of that code, never among the codes
            // that start a table)
            let at = if matches!(els[pe], El::Code(Code::HRt | Code::HPg)) { pe + 1 } else { pe };
            els.splice(at..at, back);
        }
        // paired styles that begin at the paragraph start and end in it go
        let mut k = ps;
        while k < pe && (is_invisible(&els[k]) || is_indent(&els[k])) {
            let off = match &els[k] {
                El::Code(Code::StyleOn(name)) => {
                    let off = El::Code(Code::StyleOff(name.clone()));
                    els[k + 1..pe].iter().position(|x| *x == off).map(|x| k + 1 + x)
                }
                _ => None,
            };
            if let Some(o) = off {
                els.remove(o);
                els.remove(k);
                pe -= 2;
            } else if is_indent(&els[k]) || matches!(els[k], El::Code(Code::Just(_) | Code::LineSpacing(_))) {
                els.remove(k);
                pe -= 1;
            } else {
                k += 1;
            }
        }
        let mut head = vec![];
        if let (true, Some(name)) = (has_style, &p.style) {
            els.insert(pe, El::Code(Code::StyleOff(name.clone())));
            head.push(El::Code(Code::StyleOn(name.clone())));
        }
        if pi == 0 && before.just != p.just {
            head.push(El::Code(Code::Just(p.just)));
        }
        if pi == 0 && before.spacing != p.spacing {
            head.push(El::Code(Code::LineSpacing(p.spacing)));
        }
        head.extend(p.lead.iter().cloned());
        els.splice(ps..ps, head);
    }
    ed.doc.els.len() as isize - len0
}

/// Apply the copied format to `s..e` as one undo step.
pub fn quick_apply(ed: &mut Editor, s: usize, e: usize, q: &QuickFmt) {
    let (s, e) = (s.min(ed.doc.els.len()), e.min(ed.doc.els.len()));
    // (an end among the codes that start a table: in front of them, a
    // start there into the first cell; both there: where typing goes)
    let (s, e) = crate::editor::insertion_range(&ed.doc.els, s, e.max(s)).unwrap_or_else(|| {
        let p = crate::editor::insertion_place(&ed.doc.els, s);
        (p, p)
    });
    ed.snapshot();
    let mut end = quick_chars(ed, s, e.max(s), q);
    if let Some(p) = &q.para {
        end = (end as isize + quick_paras(ed, s, end, p)).max(0) as usize;
    }
    ed.block_anchor = None;
    let mut cur = end.min(ed.doc.els.len());
    ed.doc.normalize_attrs_keep(&mut cur);
    ed.cursor = cur.min(ed.doc.els.len());
    ed.dirty();
    ed.relayout();
}

fn quick_key() -> &'static str {
    if dlg::on() { "Shift-F8, 9" } else { "Shift-F8, Q" }
}

/// Format, QuickFormat.  Off: copy the format at the cursor (or at the
/// start of the block).  On: give it to the block (Shift-F8 alone does
/// that while it is on), or to the paragraph at the cursor; it stays on
/// until it is switched off.
pub fn quickformat(wp: &mut Wp) {
    let block = wp.ed_ref().block_range();
    match (quick_armed(), block) {
        (Some(q), Some((s, e))) => {
            quick_apply(wp.ed(), s, e, &q);
            wp.keep_block(Some((s, e)));
            wp.after_edit();
            wp.flash(&format!("QuickFormat applied; {}: off", quick_key()));
        }
        (Some(q), None) => {
            let s = MenuLine::new(&["Format this ~Paragraph", "Copy a ~New Format", "~Off"], move |wp, k| match k {
                0 => {
                    let (s, e) = para_bounds(&wp.ed_ref().doc.els, wp.ed_ref().cursor);
                    quick_apply(wp.ed(), s, e, &q);
                    wp.ed().settle_kept();
                    wp.after_edit();
                    None
                }
                1 => Some(quick_copy_menu(wp)),
                _ => {
                    quick_set(None);
                    wp.flash("QuickFormat off");
                    None
                }
            })
            .prefix("QuickFormat is on: ");
            wp.push(s);
        }
        // (6.2: the QuickFormat box, Style Name and the update of the
        // style; OK copies the format, fonts and paragraph alike)
        (None, _) if dlg::on() => {
            let s = quickformat_box62();
            wp.push(s);
        }
        (None, _) => {
            let s = quick_copy_menu(wp);
            wp.push(s);
        }
    }
}

/// The QuickFormat box of 6.2: the name of the style 6.2 makes and the
/// automatic update of it are shown dim (this program copies the format
/// itself, without a style); OK copies the fonts, attributes and
/// paragraph format at the cursor (or the start of the block), Cancel
/// copies nothing.
fn quickformat_box62() -> Box<dyn Screen> {
    use crate::menus::{Edit, Form, Item};
    let items = vec![
        Item { key: '1', labels: vec!["~Style Name:"], value: std::rc::Rc::new(|_| vec!["[ QuickFmt1    ↓]".into()]), edit: Edit::None },
        Item { key: '2', labels: vec!["~Allow Automatic Update of Style in Document"], value: std::rc::Rc::new(|_| vec!["Yes".into()]), edit: Edit::None },
    ];
    let mut form = Form::new("QuickFormat", items);
    form.checks = vec!['2'];
    form.cancel = Some(std::rc::Rc::new(|_| {}));
    crate::fmtmenu::FormOnClose::new(form, |wp| {
        let at = wp.ed_ref().block_range().map(|r| r.0).unwrap_or(wp.ed_ref().cursor);
        quick_set(Some(quick_capture(wp.ed_ref(), at, true)));
        wp.ed().block_anchor = None;
        wp.flash("QuickFormat on: Block text, press Shift-F8");
    })
}

fn quick_copy_menu(_wp: &Wp) -> Box<dyn Screen> {
    MenuLine::new(&["~Fonts and Attributes", "With ~Paragraph Format"], |wp, k| {
        let at = wp.ed_ref().block_range().map(|r| r.0).unwrap_or(wp.ed_ref().cursor);
        quick_set(Some(quick_capture(wp.ed_ref(), at, k == 1)));
        wp.ed().block_anchor = None;
        wp.flash("QuickFormat on: Block text, press Shift-F8");
        None
    })
    .prefix("QuickFormat: ")
}

// =========================================================== Make It Fit

/// What Make It Fit may change: left, right, top, bottom margin, font
/// size, line spacing.
pub const FIT_ITEMS: [&str; 6] = ["~Left Margin", "~Right Margin", "~Top Margin", "~Bottom Margin", "~Font Size", "Line ~Spacing"];

/// The page count as printed (endnotes come at the end).
pub fn page_count(doc: &Document, m: &dyn Metrics) -> u32 {
    let l = crate::layout::layout(doc, m);
    match crate::page::print_document(doc, &l) {
        Some(d) => crate::layout::layout(&d, m).pages,
        None => l.pages,
    }
}

/// The format codes at the very top of the document (before any text):
/// the place Make It Fit keeps its codes.
pub(crate) fn top_run(els: &[El]) -> usize {
    els.iter().position(|e| !is_invisible(e) || matches!(e, El::Code(Code::TblDef { .. } | Code::ColOn | Code::GBox(_) | Code::HeadFoot { .. } | Code::Note { .. }))).unwrap_or(els.len())
}

/// The settings Make It Fit tries: `t` runs from -1 (everything as small
/// as allowed) over 0 (as it is) to 1 (as large as allowed).  Margins
/// stay within 0.5" to 2", line spacing within 0.5 to 3, the font size
/// within half and double (limits widen to what the document has).
fn fit_els(doc: &Document, items: &[bool; 6], t: f64) -> Vec<El> {
    let k = top_run(&doc.els);
    let mut st = crate::editor::FormatState::from_init(&doc.init);
    for e in doc.initial_codes.iter().chain(doc.els[..k].iter()) {
        if let El::Code(c) = e {
            st.apply(c);
        }
    }
    let lerp = |cur: f64, lo: f64, hi: f64, t: f64| if t < 0.0 { cur + (cur - lo.min(cur)) * t } else { cur + (hi.max(cur) - cur) * t };
    // margins in hundredths of an inch, sizes in tenths of a point
    let mar = |cur: i32| (lerp(cur as f64, 600.0, 2400.0, t) / 12.0).round() as i32 * 12;
    // (lines move together more slowly than the letters shrink, or they would touch)
    let sp = lerp(st.spacing as f64, 50.0, 300.0, if t < 0.0 { -t * t } else { t }).round() as u32;
    let size = |cur: u32| ((lerp(1.0, 0.5, 2.0, t) * cur as f64 / 10.0).round() as u32 * 10).max(100);
    let mut els = doc.els.clone();
    // sizes and spacings set further down keep their proportion
    for e in els.iter_mut() {
        match e {
            El::Code(Code::Font(f)) if items[4] => f.size_cpt = size(f.size_cpt),
            El::Code(Code::LineSpacing(s)) if items[5] && st.spacing > 0 => *s = (*s as u64 * sp as u64 / st.spacing as u64).clamp(25, 1000) as u32,
            _ => {}
        }
    }
    let mut top: Vec<El> = vec![];
    if items[0] || items[1] {
        top.push(El::Code(Code::LRMargin { left: if items[0] { mar(st.left) } else { st.left }, right: if items[1] { mar(st.right) } else { st.right } }));
    }
    if items[2] || items[3] {
        top.push(El::Code(Code::TBMargin { top: if items[2] { mar(st.top) } else { st.top }, bottom: if items[3] { mar(st.bottom) } else { st.bottom } }));
    }
    if items[5] {
        top.push(El::Code(Code::LineSpacing(sp)));
    }
    if items[4] {
        top.push(El::Code(Code::Font(FontSpec { name: st.font.name.clone(), size_cpt: size(st.font.size_cpt) })));
    }
    // the codes of an earlier Make It Fit (same kinds, at the top) go
    let replaced = |e: &El| match e {
        El::Code(Code::LRMargin { .. }) => items[0] || items[1],
        El::Code(Code::TBMargin { .. }) => items[2] || items[3],
        El::Code(Code::LineSpacing(_)) => items[5],
        El::Code(Code::Font(_)) => items[4],
        _ => false,
    };
    top.extend(els.drain(..k).filter(|e| !replaced(e)));
    top.append(&mut els);
    top
}

/// Make It Fit: the text stream changed so that the document fills
/// exactly `want` pages, or why that cannot be done.  At most `tries`
/// layouts and about `budget` of time are spent.
pub fn make_it_fit(doc: &Document, m: &dyn Metrics, want: u32, items: &[bool; 6], tries: u32, budget: std::time::Duration) -> Result<Vec<El>, String> {
    if want == 0 {
        return Err("The number of pages must be 1 or more".into());
    }
    if !items.iter().any(|x| *x) {
        return Err("Mark at least one item to change".into());
    }
    let start = std::time::Instant::now();
    let mut d = doc.clone();
    let mut pages = |t: f64| {
        d.els = fit_els(doc, items, t);
        page_count(&d, m)
    };
    let now = pages(0.0);
    // `lo`: not too many pages; `hi`: too many
    let (mut lo, mut hi) = if now > want {
        if pages(-1.0) > want {
            return Err(format!("Too long for {want} page{}; nothing changed", if want == 1 { "" } else { "s" }));
        }
        (-1.0, 0.0)
    } else {
        let most = pages(1.0);
        if most < want {
            return Err(format!("Too short for {want} pages; nothing changed"));
        }
        if most == want {
            return Ok(fit_els(doc, items, 1.0));
        }
        (0.0, 1.0)
    };
    // the largest setting that still gives `want` pages fills the last one
    for _ in 0..tries {
        if hi - lo < 0.002 || start.elapsed() > budget {
            break;
        }
        let mid = (lo + hi) / 2.0;
        if pages(mid) > want { hi = mid } else { lo = mid }
    }
    if pages(lo) != want {
        return Err(format!("No setting gives {want} page{}; nothing changed", if want == 1 { "" } else { "s" }));
    }
    Ok(fit_els(doc, items, lo))
}

/// What the top codes say after Make It Fit (for the message).
fn fit_summary(doc: &Document, items: &[bool; 6]) -> String {
    let mut st = crate::editor::FormatState::from_init(&doc.init);
    for e in doc.initial_codes.iter().chain(doc.els[..top_run(&doc.els)].iter()) {
        if let El::Code(c) = e {
            st.apply(c);
        }
    }
    // (short: the status line shows 42 characters)
    let mut v = vec![];
    if items[4] {
        v.push(format!("font {}pt", st.font.size_cpt as f32 / 100.0));
    }
    if items[5] {
        v.push(format!("lines {}", st.spacing as f32 / 100.0));
    }
    if items[..4].iter().any(|x| *x) {
        v.push("margins".to_string());
    }
    v.join(", ")
}

/// Format, Make It Fit.
pub fn fit_screen(wp: &mut Wp) -> Box<dyn Screen> {
    let e = wp.ed();
    e.ensure_layout();
    let now = page_count(&e.doc, e.metrics());
    Box::new(FitBox { now, want: now.to_string(), items: [false, false, false, false, true, true], typing: false, fresh: false, focus: dlg::Focus::new(FIT_GO) })
}

struct FitBox {
    now: u32,
    want: String,
    items: [bool; 6],
    /// typing the number of pages; the first key replaces what is there
    typing: bool,
    fresh: bool,
    /// the focus of the 6.x box: 0 Pages Wanted, 1 to 6 the check boxes,
    /// 7 Make It Fit, 8 Cancel
    focus: dlg::Focus,
}

/// The place of the button Make It Fit.
const FIT_GO: usize = 7;

impl FitBox {
    fn run(&mut self, wp: &mut Wp) -> Outcome {
        let Some(want) = self.want.trim().parse::<u32>().ok().filter(|n| *n > 0) else {
            wp.flash("Type the number of pages first");
            return Outcome::Keep;
        };
        let e = wp.ed();
        let r = make_it_fit(&e.doc, e.metrics(), want, &self.items, 24, std::time::Duration::from_secs(6));
        match r {
            Ok(els) => {
                // the cursor stays in its text (the codes at the top changed)
                let (k0, k1) = (top_run(&e.doc.els), top_run(&els));
                let cur = if e.cursor >= k0 { e.cursor - k0 + k1 } else { k1 };
                e.set_els(els);
                e.cursor = cur.min(e.doc.els.len());
                e.settle_kept();
                let pages = page_count(&e.doc, e.metrics());
                let msg = format!("{pages} page{}: {}", if pages == 1 { "" } else { "s" }, fit_summary(&e.doc, &self.items));
                wp.after_edit();
                wp.flash(&msg);
            }
            Err(why) => wp.flash(&why),
        }
        Outcome::CloseAll
    }
}

impl Screen for FitBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x box: Tab and the arrows end the typing and move the
        // focus; Enter or Space acts on the place with it
        if dlg::on() {
            if self.focus.key(i, FIT_GO + 2) {
                self.typing = false;
                return Outcome::Keep;
            }
            if self.typing && *i == Input::Func(Func::Enter) {
                // (the number is typed: Enter once more makes it fit)
                self.typing = false;
                self.focus.at = FIT_GO;
                return Outcome::Keep;
            }
            if !self.typing && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at != FIT_GO {
                return match self.focus.at {
                    0 => self.input(wp, &Input::Char('1')),
                    k if k < FIT_GO => self.input(wp, &Input::Char(char::from_digit(k as u32 + 1, 10).unwrap_or(' '))),
                    _ => Outcome::Close,
                };
            }
        }
        if self.typing {
            match i {
                Input::Char(c) if c.is_ascii_digit() => {
                    if std::mem::take(&mut self.fresh) {
                        self.want.clear();
                    }
                    if self.want.len() < 4 {
                        self.want.push(*c);
                    }
                }
                Input::Func(Func::Backspace) => {
                    self.fresh = false;
                    self.want.pop();
                }
                Input::Func(Func::Cancel | Func::Esc) => {
                    self.typing = false;
                    self.want = self.now.to_string();
                }
                Input::Func(Func::Enter | Func::Exit | Func::Tab | Func::Down) => self.typing = false,
                _ => {}
            }
            return Outcome::Keep;
        }
        match i {
            Input::Char('1') => {
                self.typing = true;
                self.fresh = true;
                self.focus.at = 0;
                Outcome::Keep
            }
            Input::Char(c @ '2'..='7') => {
                let k = *c as usize - '2' as usize;
                self.items[k] = !self.items[k];
                Outcome::Keep
            }
            Input::Char('8' | 'm' | 'M') => self.run(wp),
            // the 6.x box: Enter presses its Make It Fit button
            Input::Func(Func::Enter | Func::Exit) if dlg::on() => self.run(wp),
            Input::Func(Func::Exit) => Outcome::CloseAll,
            Input::Func(Func::Enter | Func::Cancel | Func::Esc) | Input::Char('0' | ' ') => Outcome::Close,
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                let mn = |l: &str| l.split_once('~').and_then(|(_, r)| r.chars().next()).map(|c| c.to_ascii_lowercase());
                if let Some(k) = FIT_ITEMS.iter().position(|l| mn(l) == Some(lc)) {
                    self.items[k] = !self.items[k];
                } else if lc == 'p' || (lc == 'd' && dlg::on()) {
                    self.typing = true;
                    self.fresh = true;
                }
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let key = |k: usize| char::from_digit(k as u32 + 2, 10).unwrap_or(' ');
        if dlg::on() {
            // (as 6.2: the frames Pages and Items to Adjust, the labels of 6.2)
            let (w, h) = (50.min(g.cols), 16);
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, "Make It Fit");
            dlg::group(g, x + 2, y + 2, w.saturating_sub(4), 4, "Pages");
            g.text(x + 7, y + 3, "Current Number of Pages:", BOX);
            g.text(x + 39, y + 3, &self.now.to_string(), BOX);
            let at = self.focus.at;
            let c = g.text(x + 4, y + 4, "1. ", MN);
            dlg::label(g, c, y + 4, "~Desired Number of Filled Pages:", at == 0 && !self.typing);
            let e = g.text(x + 39, y + 4, &self.want, BOX);
            wp.hit(y + 4, x + 3, x + w.saturating_sub(3), HitAction::Input(Input::Char('1')));
            dlg::group(g, x + 2, y + 7, w.saturating_sub(4), 6, "Items to Adjust");
            for (k, label) in FIT_ITEMS.iter().enumerate() {
                let (cx, row) = if k < 4 { (x + 4, y + 8 + k) } else { (x + 26, y + 8 + k - 4) };
                let c = g.text(cx, row, &format!("{}. ", key(k)), MN);
                let c = g.text(c, row, if self.items[k] { "[X] " } else { "[ ] " }, BOX);
                let c0 = c;
                let c = dlg::label(g, c, row, label, at == k + 1);
                wp.hit(row, cx, c, HitAction::Input(Input::Char(key(k))));
                if at == k + 1 {
                    g.cursor = Some((c0, row));
                }
            }
            let by = y + h - 2;
            dlg::button(wp, g, x + 2, by, "Make It Fit", at != FIT_GO + 1, Input::Char('8'));
            let c = x + w.saturating_sub(11);
            dlg::button(wp, g, c, by, "Cancel", at == FIT_GO + 1, Input::Func(Func::Cancel));
            g.cursor = match at {
                _ if self.typing => Some((e, y + 4)),
                0 => Some((x + 7, y + 4)),
                k if k < FIT_GO => g.cursor,
                FIT_GO => Some((x + 3, by)),
                _ => Some((c + 1, by)),
            };
            return;
        }
        let (st, hi) = (wp.theme.normal, wp.theme.bold);
        g.clear(st);
        g.text(0, 0, "Format: Make It Fit", wp.strong());
        g.text(9, 2, "Pages Now", st);
        g.text(44, 2, &self.now.to_string(), wp.strong());
        g.text_key(5, 4, '1', st, hi);
        g.text_mn(9, 4, "~Pages Wanted", st, hi);
        let e = g.text(44, 4, &self.want, wp.strong());
        wp.hit(4, 5, 60, HitAction::Input(Input::Char('1')));
        g.text(9, 6, "May Be Changed", st);
        for (k, label) in FIT_ITEMS.iter().enumerate() {
            let row = 7 + k;
            g.text_key(5, row, key(k), st, hi);
            g.text_mn(9, row, label, st, hi);
            g.text(44, row, if self.items[k] { "Yes" } else { "No" }, wp.strong());
            wp.hit(row, 5, 60, HitAction::Input(Input::Char(key(k))));
        }
        g.text_key(5, 14, '8', st, hi);
        g.text_mn(9, 14, "~Make It Fit", st, hi);
        wp.hit(14, 5, 60, HitAction::Input(Input::Char('8')));
        let fr = g.rows - 1;
        let c = g.text(0, fr, "Selection: 0", wp.strong());
        g.cursor = Some(if self.typing { (e, 4) } else { (c - 1, fr) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{MonoMetrics, layout};

    fn code(c: Code) -> El {
        El::Code(c)
    }
    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }
    fn wp_with(d: Document) -> Wp {
        let mut wp = Wp::new(80, 25);
        let e = wp.ed();
        e.doc = d;
        e.relayout();
        wp
    }
    /// "before " + hidden "secret " + "after"
    fn hidden_doc() -> Document {
        let mut d = Document::from_text("before secret after");
        d.els.insert(14, code(Code::AttrOff(Attr::Hidden)));
        d.els.insert(7, code(Code::AttrOn(Attr::Hidden)));
        d
    }
    fn line_text(l: &crate::layout::Line) -> String {
        l.cells.iter().map(|c| c.ch).collect()
    }
    fn via_xml(d: &Document) -> Document {
        let xml = crate::docx::document_xml(d, &mut Default::default());
        crate::docx::parse_document_xml(&xml, None)
    }
    fn para(n: usize) -> String {
        "The quick brown fox jumps over the lazy dog. ".repeat(n)
    }

    // ------------------------------------------------------- hidden text

    #[test]
    fn hidden_codes_and_stream() {
        assert_eq!(crate::reveal::code_text(&Code::AttrOn(Attr::Hidden)), "[HIDDEN]");
        assert_eq!(crate::reveal::code_text(&Code::AttrOff(Attr::Hidden)), "[hidden]");
        let mut d = hidden_doc();
        d.opts.hide_hidden = true;
        let back = crate::stream::read(&crate::stream::write(&d)).unwrap();
        assert_eq!(back.els, d.els);
        assert!(back.opts.hide_hidden);
        assert!(!crate::stream::read(&crate::stream::write(&hidden_doc())).unwrap().opts.hide_hidden);
    }

    #[test]
    fn hidden_text_takes_no_room_when_not_shown() {
        let mut d = hidden_doc();
        let l = layout(&d, &MonoMetrics);
        assert_eq!(line_text(&l.lines[0]), "before secret after");
        d.opts.hide_hidden = true;
        let l = layout(&d, &MonoMetrics);
        assert_eq!(line_text(&l.lines[0]), "before after");
        // neither on paper
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        let printed: String = pages[0].runs.iter().flat_map(|r| r.text.iter()).collect();
        assert_eq!(printed, "before after");
        // a hidden [HRt] joins the paragraphs; shown, they are two lines
        let mut d = Document::from_text("one\ntwo");
        d.els.insert(4, code(Code::AttrOff(Attr::Hidden)));
        d.els.insert(3, code(Code::AttrOn(Attr::Hidden)));
        assert_eq!(layout(&d, &MonoMetrics).lines.len(), 2);
        d.opts.hide_hidden = true;
        let l = layout(&d, &MonoMetrics);
        assert_eq!(l.lines.len(), 1);
        assert_eq!(line_text(&l.lines[0]), "onetwo");
    }

    #[test]
    fn cursor_glides_over_unshown_hidden_text() {
        let mut wp = wp_with(hidden_doc());
        wp.ed().doc.opts.hide_hidden = true;
        wp.ed().relayout();
        wp.ed().cursor = 6; // before the space in front of the hidden text
        wp.input(Input::Func(Func::Right));
        assert_eq!(wp.ed_ref().cursor, 16, "behind [hidden], at 'a' of after");
        // typed text is not hidden
        keys(&mut wp, "x");
        assert!(!wp.ed_ref().doc.attrs_at(wp.ed_ref().cursor).has(Attr::Hidden));
        wp.input(Input::Func(Func::Backspace));
        // Backspace at the hidden text asks about its code, as for every
        // code; after No it takes the visible space in front, not hidden letters
        wp.input(Input::Func(Func::Backspace));
        assert!(wp.has_screens());
        keys(&mut wp, "n");
        wp.input(Input::Func(Func::Backspace));
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "beforesecret after");
        wp.ed().settle();
        wp.input(Input::Func(Func::Left));
        assert_eq!(wp.ed_ref().cursor, 5);
    }

    #[test]
    fn hidden_text_in_docx_rtf_odt() {
        let d = hidden_doc();
        let xml = crate::docx::document_xml(&d, &mut Default::default());
        assert!(xml.contains("<w:vanish/>"), "{xml}");
        // read by its XML alone (as after a change in Word): hidden, and not shown
        let back = via_xml(&d);
        assert_eq!(back.els, d.els);
        let mut back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(back.els, d.els);
        assert!(!back.opts.hide_hidden, "our own file keeps its switch");
        back.opts.hide_hidden = true;
        assert!(crate::docx::read_docx(&crate::docx::write_docx(&back).unwrap()).unwrap().opts.hide_hidden);
        // RTF \v and OpenDocument text:display="none"
        let rtf = crate::export::to_rtf(&d);
        assert!(rtf.contains("\\v "), "{rtf}");
        let r = crate::rtf::read(rtf.as_bytes()).unwrap();
        assert_eq!(r.plain_text(0, 99), "before secret after");
        assert!(r.attrs_at(10).has(Attr::Hidden) && !r.attrs_at(r.len()).has(Attr::Hidden));
        assert!(r.opts.hide_hidden, "another program's file: as that program showed it");
        let o = crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap();
        assert_eq!(o.plain_text(0, 99), "before secret after");
        let k = o.els.iter().position(|e| *e == El::Ch('c')).unwrap();
        assert!(o.attrs_at(k).has(Attr::Hidden) && !o.attrs_at(o.len()).has(Attr::Hidden));
    }

    #[test]
    fn hidden_text_menus_of_both_interfaces() {
        // 5.1: Ctrl-F8, 6 Other, 1 Hidden Text; typed text is hidden; again: off
        let mut wp = wp_with(Document::from_text("a"));
        wp.ed().cursor = 1;
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "61");
        assert!(!wp.has_screens());
        keys(&mut wp, "h");
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "oh");
        keys(&mut wp, "b");
        let shown: Vec<String> = wp.ed_ref().doc.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(c) => crate::reveal::code_text(c),
        }).collect();
        assert_eq!(shown.concat(), "a[HIDDEN]h[hidden]b");
        // Ctrl-F8, 6, 2: not shown; once more: shown again
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "62");
        assert!(wp.ed_ref().doc.opts.hide_hidden);
        assert_eq!(line_text(&wp.ed_ref().layout.lines[0]), "ab");
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "6s");
        assert!(!wp.ed_ref().doc.opts.hide_hidden);
        // Block on: Ctrl-F8, 3 Hidden Text
        let mut wp = wp_with(Document::from_text("one two"));
        wp.ed().cursor = 0;
        wp.input(Input::Func(Func::Block));
        for _ in 0..3 {
            wp.input(Input::Func(Func::Right));
        }
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "3");
        assert_eq!(wp.ed_ref().doc.els[0], code(Code::AttrOn(Attr::Hidden)));
        assert_eq!(wp.ed_ref().doc.els[4], code(Code::AttrOff(Attr::Hidden)));

        // 6.x: Font, Hidden Text (the menu bar; as in 6.2 not in the Font box): check boxes 1 and 2, OK
        let mut wp = wp_with(Document::from_text("a"));
        crate::dlg::set(true);
        wp.ed().cursor = 1;
        hidden_text(&mut wp);
        keys(&mut wp, "12");
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        assert!(wp.ed_ref().doc.attrs_at(wp.ed_ref().cursor).has(Attr::Hidden));
        assert!(wp.ed_ref().doc.opts.hide_hidden);
        // Cancel changes nothing
        hidden_text(&mut wp);
        keys(&mut wp, "2");
        wp.input(Input::Func(Func::Cancel));
        assert!(wp.ed_ref().doc.opts.hide_hidden);
        // the menu bar's Font menu has both entries
        hidden_text(&mut wp);
        keys(&mut wp, "s");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.ed_ref().doc.opts.hide_hidden);
        crate::dlg::set(false);
    }

    // ---------------------------------------------------------- drop cap

    fn drop_doc() -> Document {
        let mut d = Document::from_text(&format!("{}\n{}", para(8), para(3)));
        d.els.insert(0, code(Code::Fmt(Fmt::DropCap { lines: 3, margin: false })));
        d
    }

    #[test]
    fn drop_cap_code_and_stream() {
        let c = Code::Fmt(Fmt::DropCap { lines: 3, margin: false });
        assert_eq!(crate::reveal::code_text(&c), "[Drop Cap:3]");
        assert_eq!(crate::reveal::code_text(&Code::Fmt(Fmt::DropCap { lines: 4, margin: true })), "[Drop Cap:4,Margin]");
        let d = drop_doc();
        assert_eq!(crate::stream::read(&crate::stream::write(&d)).unwrap().els, d.els);
    }

    #[test]
    fn drop_cap_layout_and_page() {
        let d = drop_doc();
        let l = layout(&d, &MonoMetrics);
        let plain = layout(&Document::from_text(&format!("{}\n{}", para(8), para(3))), &MonoMetrics);
        let x = |l: &crate::layout::Layout, n: usize| l.lines[n].caret_of(l.lines[n].start).1;
        let left = d.init.left;
        // three lines stand right of the letter, the fourth at the margin
        let big = crate::layout::drop_cap_size(1200, 3, 200);
        assert!(big > 3000 && big < 6000, "{big}");
        let ind = big as i32 / 10 + crate::layout::drop_cap_gap(1200);
        assert_eq!(x(&l, 1), left + ind);
        assert_eq!(x(&l, 2), left + ind);
        assert_eq!(x(&l, 3), left);
        // the first line: the letter at the margin, the text behind it
        assert_eq!(l.lines[0].caret_of(1).1, left);
        assert_eq!(l.lines[0].caret_of(2).1, left + ind);
        // less text beside the letter; the edit screen starts every line at the margin column
        assert!(l.lines[1].cells.len() < plain.lines[1].cells.len());
        assert!(l.lines.iter().take(4).all(|ln| ln.cells[0].col == left / crate::layout::COL_WPU));
        assert!(l.lines.len() >= plain.lines.len());
        // on paper: one enlarged letter, its foot on the third line's base line
        let pages = crate::page::build_pages(&d, &l, &MonoMetrics);
        let caps: Vec<_> = pages[0].runs.iter().filter(|r| r.size_cpt > 1200).collect();
        assert_eq!(caps.len(), 1);
        assert_eq!((caps[0].text.clone(), caps[0].size_cpt, caps[0].x), (vec!['T'], big, left));
        let third = pages[0].runs.iter().find(|r| r.y > l.lines[2].y && r.size_cpt == 1200).unwrap();
        assert_eq!(caps[0].y, third.y);
        let first = pages[0].runs.iter().find(|r| r.size_cpt == 1200).unwrap();
        assert_eq!((first.text[0], first.x), ('h', left + ind));
        // in the margin: the text is not pushed in, the letter stands left of it
        let mut m = drop_doc();
        m.els[0] = code(Code::Fmt(Fmt::DropCap { lines: 3, margin: true }));
        let lm = layout(&m, &MonoMetrics);
        assert_eq!(x(&lm, 1), left);
        let pages = crate::page::build_pages(&m, &lm, &MonoMetrics);
        let cap = pages[0].runs.iter().find(|r| r.size_cpt > 1200).unwrap();
        assert!(cap.x < left && cap.x + cap.adv[0] <= left);
    }

    #[test]
    fn drop_cap_in_docx() {
        let d = drop_doc();
        let xml = crate::docx::document_xml(&d, &mut Default::default());
        assert!(xml.contains("<w:framePr w:dropCap=\"drop\" w:lines=\"3\" w:wrap=\"around\""), "{xml}");
        assert!(xml.contains("<w:t>T</w:t></w:r></w:p><w:p>"), "the letter alone in its frame paragraph");
        // read from the XML alone: the code, the letter and the text in one paragraph
        let back = via_xml(&d);
        assert_eq!(back.els[0], d.els[0]);
        assert_eq!(back.plain_text(0, back.len()), d.plain_text(0, d.len()));
        assert_eq!(back.els.iter().filter(|e| matches!(e, El::Code(Code::Font(_)))).count(), 0, "no font codes from the frame");
        let mut m = d.clone();
        m.els[0] = code(Code::Fmt(Fmt::DropCap { lines: 4, margin: true }));
        assert_eq!(via_xml(&m).els[0], m.els[0]);
        assert_eq!(crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap().els, d.els);
    }

    #[test]
    fn drop_cap_menus_of_both_interfaces() {
        // 5.1: Ctrl-F8, 6 Other, 3 Drop Cap, 1 In Text
        let mut wp = wp_with(Document::from_text("First paragraph.\nSecond one."));
        wp.ed().cursor = 22;
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "631");
        assert!(!wp.has_screens());
        assert_eq!(wp.ed_ref().doc.els[17], code(Code::Fmt(Fmt::DropCap { lines: 3, margin: false })));
        assert_eq!(wp.ed_ref().cursor, 23, "the cursor stays in its text");
        // height: Ctrl-F8, 6, 3, 3, "4", Enter; in the margin: ..., 2; one undo step each
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "6334");
        wp.input(Input::Func(Func::Enter));
        assert_eq!(drop_cap_of(&wp.ed_ref().doc.els, 20), Some((17, 4, false)));
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "6dm");
        assert_eq!(drop_cap_of(&wp.ed_ref().doc.els, 20), Some((17, 4, true)));
        assert!(wp.ed().undo());
        assert_eq!(drop_cap_of(&wp.ed_ref().doc.els, 20), Some((17, 4, false)));
        // Off
        wp.input(Input::Func(Func::Font));
        keys(&mut wp, "634");
        assert_eq!(drop_cap_of(&wp.ed_ref().doc.els, 20), None);
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99), "First paragraph.\nSecond one.");
        // 6.x: Font, Drop Cap (the menu bar; as in 6.2 not in the Font box), 2 In Margin
        crate::dlg::set(true);
        wp.ed().cursor = 3;
        drop_cap(&mut wp);
        keys(&mut wp, "2");
        assert!(!wp.has_screens());
        assert_eq!(wp.ed_ref().doc.els[0], code(Code::Fmt(Fmt::DropCap { lines: 3, margin: true })));
        // an empty paragraph: the letter typed next gets it
        let mut wp = wp_with(Document::new());
        drop_cap(&mut wp);
        keys(&mut wp, "1");
        keys(&mut wp, "A");
        assert_eq!(wp.ed_ref().doc.els, vec![code(Code::Fmt(Fmt::DropCap { lines: 3, margin: false })), El::Ch('A')]);
        crate::dlg::set(false);
    }

    // ------------------------------------------------------- QuickFormat

    fn shown(d: &Document) -> String {
        d.els
            .iter()
            .map(|e| match e {
                El::Ch(c) => c.to_string(),
                El::Code(Code::HRt) => "\n".into(),
                El::Code(c) => crate::reveal::code_text(c),
            })
            .collect()
    }

    /// A bold, centered heading in Arial 14, plain paragraphs after it.
    fn quick_doc() -> Document {
        let mut d = Document::from_text("Heading\nplain one\nplain two\nlast");
        d.init.justify = Justify::Left;
        let arial = FontSpec { name: "Arial".into(), size_cpt: 1400 };
        let mut head = vec![code(Code::Just(Justify::Center)), code(Code::Font(arial)), code(Code::AttrOn(Attr::Bold))];
        head.extend("Heading".chars().map(El::Ch));
        head.extend([code(Code::AttrOff(Attr::Bold)), code(Code::Font(d.init.font.clone())), code(Code::HRt), code(Code::Just(Justify::Left))]);
        d.els.splice(0..8, head);
        d
    }

    #[test]
    fn quickformat_copies_fonts_and_attributes() {
        let mut ed = Editor::with_doc(quick_doc(), None);
        let q = quick_capture(&ed, 5, false);
        assert_eq!((q.font.name.as_str(), q.font.size_cpt, q.attrs.has(Attr::Bold), q.para.is_none()), ("Arial", 1400, true, true));
        // onto the word "one"
        let s = shown(&ed.doc).find("one").unwrap();
        let s = ed.doc.els.iter().enumerate().filter(|(_, e)| **e == El::Ch('o')).map(|x| x.0).find(|k| *k > 12).unwrap_or(s);
        quick_apply(&mut ed, s, s + 3, &q);
        let t = shown(&ed.doc);
        assert!(t.contains("plain [Font:Arial 14pt][BOLD]one[bold][Font:Courier New 12pt]\n"), "{t}");
        // the text behind is as before; one undo step
        assert!(!ed.doc.attrs_at(ed.doc.len()).has(Attr::Bold));
        assert_eq!(ed.format_state_at(ed.doc.len()).font, ed.doc.init.font);
        assert!(ed.undo());
        assert_eq!(ed.doc.els, quick_doc().els);
        // attributes the target had and the source lacks go
        let mut d = Document::from_text("plain italic");
        d.els.push(code(Code::AttrOff(Attr::Italic)));
        d.els.insert(6, code(Code::AttrOn(Attr::Italic)));
        let mut ed = Editor::with_doc(d, None);
        let q = quick_capture(&ed, 1, false);
        let n = ed.doc.len();
        quick_apply(&mut ed, 0, n, &q);
        assert_eq!(shown(&ed.doc), "plain italic");
    }

    #[test]
    fn quickformat_copies_the_paragraph_format() {
        let mut ed = Editor::with_doc(quick_doc(), None);
        let q = quick_capture(&ed, 5, true);
        let p = q.para.clone().unwrap();
        assert_eq!((p.just, p.spacing, p.lead.len(), p.style), (Justify::Center, 100, 0, None));
        // the two middle paragraphs: a block from inside "one" to inside "two"
        let t = shown(&ed.doc);
        let pos = |ed: &Editor, w: &str| {
            let chars: Vec<char> = w.chars().collect();
            (0..ed.doc.len()).find(|&k| chars.iter().enumerate().all(|(j, c)| ed.doc.els.get(k + j) == Some(&El::Ch(*c)))).unwrap()
        };
        let (a, b) = (pos(&ed, "one"), pos(&ed, "two"));
        assert!(a < b, "{t}");
        // paragraph format only (the same font and attributes as the target)
        let only_para = QuickFmt { font: ed.doc.init.font.clone(), attrs: AttrSet::default(), para: q.para.clone() };
        quick_apply(&mut ed, a, b, &only_para);
        let l = &ed.layout;
        let just_of = |ed: &Editor, w: &str| ed.format_state_at(pos(ed, w)).just;
        assert_eq!(just_of(&ed, "one"), Justify::Center);
        assert_eq!(just_of(&ed, "two"), Justify::Center);
        assert_eq!(just_of(&ed, "last"), Justify::Left, "{}", shown(&ed.doc));
        assert!(l.lines.len() >= 4);
        // indent codes and line spacing come along
        let mut d = Document::from_text("src\ndst\nend");
        d.els.insert(0, code(Code::Indent));
        d.els.insert(0, code(Code::LineSpacing(200)));
        d.els.insert(6, code(Code::LineSpacing(100)));
        let mut ed = Editor::with_doc(d, None);
        let q = quick_capture(&ed, 3, true);
        let k = pos(&ed, "dst");
        quick_apply(&mut ed, k, k, &q);
        let t = shown(&ed.doc);
        assert!(t.contains("\n[\u{2192}Indent]dst\n[Ln Spacing:1]end"), "{t}");
        assert_eq!(ed.format_state_at(k).spacing, 200);
    }

    #[test]
    fn quickformat_menus_of_both_interfaces() {
        // 5.1: cursor in the heading, Shift-F8, Q, 2 (with paragraph format)
        let mut wp = wp_with(quick_doc());
        quick_set(None);
        wp.ed().cursor = 5;
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "q2");
        assert!(!wp.has_screens());
        assert!(quick_armed().is_some_and(|q| q.para.is_some() && q.attrs.has(Attr::Bold)));
        // Block "plain one", Shift-F8: formatted, and it stays on
        let a = wp.ed_ref().doc.els.iter().position(|e| *e == El::Ch('p')).unwrap();
        wp.ed().cursor = a;
        wp.input(Input::Func(Func::Block));
        for _ in 0..9 {
            wp.input(Input::Func(Func::Right));
        }
        wp.input(Input::Func(Func::Format));
        assert!(!wp.has_screens());
        let t = shown(&wp.ed_ref().doc);
        // (centered like the heading before it: its own [Just:Left] went, and stands behind it now)
        assert!(t.contains("12pt]\n[Font:Arial 14pt][BOLD]plain one[bold][Font:Courier New 12pt]\n[Just:Left]plain two"), "{t}");
        assert!(quick_armed().is_some());
        // no Block: Shift-F8, Q, 1 formats the paragraph at the cursor
        let b = wp.ed_ref().doc.els.iter().rposition(|e| *e == El::Ch('t')).unwrap();
        wp.ed().cursor = b;
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "q1");
        let t = shown(&wp.ed_ref().doc);
        assert!(t.contains("[BOLD]last[bold]"), "{t}");
        // Shift-F8, Q, 3: off
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "q3");
        assert!(quick_armed().is_none());
        // 6.x: Shift-F8, 9, the QuickFormat box, OK (fonts, attributes and the
        // paragraph's format, as 6.2 copies them); block; Shift-F8
        crate::dlg::set(true);
        let mut wp = wp_with(quick_doc());
        wp.ed().cursor = 5;
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "9");
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        assert!(quick_armed().is_some_and(|q| q.para.is_some()));
        let a = wp.ed_ref().doc.els.iter().position(|e| *e == El::Ch('p')).unwrap();
        wp.ed().cursor = a;
        wp.input(Input::Func(Func::Block));
        for _ in 0..5 {
            wp.input(Input::Func(Func::Right));
        }
        wp.input(Input::Func(Func::Format));
        let t = shown(&wp.ed_ref().doc);
        assert!(t.contains("[Font:Arial 14pt][BOLD]plain[bold][Font:Courier New 12pt] one"), "{t}");
        quick_set(None);
        crate::dlg::set(false);
    }

    // ------------------------------------------------------- Make It Fit

    fn long_doc(paras: usize) -> Document {
        let mut d = Document::from_text(&vec![para(6); paras].join("\n"));
        d.init.page_width = 10200;
        d.init.page_height = 13200;
        d
    }
    const ALL_TIME: std::time::Duration = std::time::Duration::from_secs(60);
    const FONT_SPACING: [bool; 6] = [false, false, false, false, true, true];

    #[test]
    fn make_it_fit_shrinks_and_stretches() {
        let d = long_doc(32);
        let m = MonoMetrics;
        let now = page_count(&d, &m);
        assert!(now >= 3, "{now}");
        // one page fewer: font and line spacing shrink, as codes at the top
        let els = make_it_fit(&d, &m, now - 1, &FONT_SPACING, 24, ALL_TIME).unwrap();
        let mut f = d.clone();
        f.els = els;
        assert_eq!(page_count(&f, &m), now - 1);
        let (sp, size) = match (&f.els[0], &f.els[1]) {
            (El::Code(Code::LineSpacing(s)), El::Code(Code::Font(font))) => (*s, font.size_cpt),
            x => panic!("{x:?}"),
        };
        assert!(sp <= 100 && sp >= 50 && size < 1200 && size >= 600, "{sp} {size}");
        assert_eq!(f.plain_text(0, f.len()), d.plain_text(0, d.len()));
        // it fills the pages: a little larger and it is a page more
        let l = layout(&f, &m);
        let last = l.lines.iter().rev().find(|x| x.page == now - 1 && !x.cells.is_empty()).unwrap();
        assert!(last.y > d.init.page_height * 3 / 4, "the last page is nearly full: {}", last.y);
        // a second run replaces the codes of the first
        let els2 = make_it_fit(&f, &m, now + 1, &FONT_SPACING, 24, ALL_TIME).unwrap();
        let mut g = f.clone();
        g.els = els2;
        assert_eq!(page_count(&g, &m), now + 1);
        assert_eq!(g.els.len(), f.els.len());
        assert!(matches!((&g.els[0], &g.els[1]), (El::Code(Code::LineSpacing(s)), El::Code(Code::Font(x))) if *s > 100 && x.size_cpt > 1200));
        // margins only, within 0.5" and 2"
        let els = make_it_fit(&d, &m, now + 1, &[true, true, true, true, false, false], 24, ALL_TIME).unwrap();
        match (&els[0], &els[1]) {
            (El::Code(Code::LRMargin { left, right }), El::Code(Code::TBMargin { top, bottom })) => {
                assert!([left, right, top, bottom].iter().all(|v| **v > 1200 && **v <= 2400), "{left} {right} {top} {bottom}");
            }
            x => panic!("{x:?}"),
        }
        // sizes set further down keep their proportion
        let mut h = d.clone();
        h.els.insert(400, code(Code::Font(FontSpec { name: "Courier New".into(), size_cpt: 2400 })));
        let els = make_it_fit(&h, &m, page_count(&h, &m) - 1, &[false, false, false, false, true, false], 24, ALL_TIME).unwrap();
        let sizes: Vec<u32> = els.iter().filter_map(|e| if let El::Code(Code::Font(x)) = e { Some(x.size_cpt) } else { None }).collect();
        assert_eq!(sizes.len(), 2);
        assert!(sizes[1] < 2400 && (sizes[1] as i32 - 2 * sizes[0] as i32).abs() <= 20, "{sizes:?}");
    }

    #[test]
    fn make_it_fit_says_when_it_cannot() {
        let d = long_doc(40);
        let m = MonoMetrics;
        let now = page_count(&d, &m);
        assert!(make_it_fit(&d, &m, 1, &[false, false, true, false, false, false], 24, ALL_TIME).is_err());
        assert!(make_it_fit(&d, &m, now * 20, &FONT_SPACING, 24, ALL_TIME).is_err());
        assert!(make_it_fit(&d, &m, now, &[false; 6], 24, ALL_TIME).is_err());
        assert!(make_it_fit(&d, &m, 0, &FONT_SPACING, 24, ALL_TIME).is_err());
        // the number of layouts is bounded
        struct Counting(std::cell::Cell<u32>);
        impl Metrics for Counting {
            fn width(&self, f: &FontSpec, s: u32, c: char) -> i32 {
                if c == '\u{1}' {
                    self.0.set(self.0.get() + 1);
                }
                MonoMetrics.width(f, s, c)
            }
        }
        let mut marked = long_doc(10);
        marked.els.insert(0, El::Ch('\u{1}'));
        let c = Counting(Default::default());
        let _ = make_it_fit(&marked, &c, page_count(&marked, &MonoMetrics), &FONT_SPACING, 6, ALL_TIME);
        assert!(c.0.get() <= 12, "{} layouts", c.0.get());
    }

    /// The style of the cell where `s` begins on the screen.
    fn bg_at(wp: &Wp, s: &str) -> crate::grid::Rgb {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        // (the last line with it: a button below a title of the same name)
        let (y, line) = rows.iter().enumerate().rev().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", rows.join("\n")));
        g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
    }

    /// The focus (forum): Hidden Text and Make It Fit start on their
    /// button; Tab and the arrows reach the check boxes, Enter or Space
    /// ticks them; the numbers still work.
    #[test]
    fn tab_moves_the_focus_in_hidden_text_and_make_it_fit() {
        crate::dlg::set(true);
        let mut wp = wp_with(Document::from_text("a"));
        wp.ed().cursor = 1;
        hidden_text(&mut wp);
        assert_eq!(bg_at(&wp, " OK "), dlg::SEL.bg);
        // Up: Show All Hidden Text, Space ticks it; Down: OK, Enter
        wp.input(Input::Func(Func::Up));
        assert_eq!(bg_at(&wp, "Show All Hidden Text"), dlg::SEL.bg);
        keys(&mut wp, " ");
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        assert!(wp.ed_ref().doc.opts.hide_hidden);
        // Tab: Cancel, Enter leaves it as it was
        hidden_text(&mut wp);
        keys(&mut wp, "2");
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg_at(&wp, " Cancel "), dlg::SEL.bg);
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens() && wp.ed_ref().doc.opts.hide_hidden);
        wp.ed().doc.opts.hide_hidden = false;
        // Make It Fit: Shift-Tab from the button: the last check box,
        // Enter ticks it; Tab Tab: Cancel
        let d = long_doc(32);
        let mut wp = wp_with(d.clone());
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "8");
        assert_eq!(bg_at(&wp, " Make It Fit "), dlg::SEL.bg);
        wp.input(Input::Func(Func::MarRel));
        let ticked = |wp: &Wp| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<String>().matches("[X]").count()
        };
        let n = ticked(&wp);
        wp.input(Input::Func(Func::Enter));
        assert_eq!(ticked(&wp), n - 1);
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg_at(&wp, " Cancel "), dlg::SEL.bg);
        wp.input(Input::Func(Func::Enter));
        assert_eq!(ticked(&wp), 0, "the box is gone");
        assert_eq!(wp.ed_ref().doc.els, d.els);
        crate::dlg::set(false);
    }

    #[test]
    fn make_it_fit_menus_of_both_interfaces() {
        // 5.1: Shift-F8, M; 1, pages, Enter; 8 Make It Fit; one undo step
        let d = long_doc(32);
        let now = page_count(&d, &MonoMetrics);
        let mut wp = wp_with(d.clone());
        wp.ed().cursor = 100;
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "m1");
        keys(&mut wp, &(now - 1).to_string());
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "8");
        assert!(!wp.has_screens());
        assert_eq!(page_count(&wp.ed_ref().doc, &MonoMetrics), now - 1, "{:?}", wp.message);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains(" pages: font ") && m.chars().count() <= 42), "{:?}", wp.message);
        assert_eq!(wp.ed_ref().doc.els[wp.ed_ref().cursor], d.els[100], "the cursor stays at its text");
        assert!(wp.ed().undo());
        assert_eq!(wp.ed_ref().doc.els, d.els);
        // cannot: nothing changes
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "m67");
        keys(&mut wp, "8");
        assert_eq!(wp.ed_ref().doc.els, d.els);
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("Mark at least one item")), "{:?}", wp.message);
        // 6.x: Shift-F8, 8; 1, pages, Enter; 4 and 5 (top and bottom margin too); Enter
        crate::dlg::set(true);
        let mut wp = wp_with(d.clone());
        wp.input(Input::Func(Func::Format));
        keys(&mut wp, "81");
        keys(&mut wp, &(now + 1).to_string());
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "45");
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        assert_eq!(page_count(&wp.ed_ref().doc, &MonoMetrics), now + 1, "{:?}", wp.message);
        assert!(matches!(wp.ed_ref().doc.els[0], El::Code(Code::TBMargin { .. })));
        crate::dlg::set(false);
    }
}
