//! Hypertext as 6.2 has it (Alt-F5, 6 in the 6.2 interface; Alt-F5, 8
//! Bookmark/Link in 5.1 with extras): a link jumps to a bookmark, to
//! another document (and a bookmark there) or runs a macro; it looks like
//! highlighted text or like a button; Return from Jump goes back (a stack
//! of places, across documents); Next and Previous Link; Edit and Delete;
//! "Hypertext is Active" lets Enter on a link jump.
//!
//! The target is the text of `[Link:…]`: `#name` a bookmark, `doc:file`
//! or `doc:file#name` another document, `macro:name` a macro, anything
//! else an address for the browser.  A button is a mark right behind the
//! `[Link:…]` code.

use crate::doc::*;
use crate::dlg;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;

/// What marks a `Code::Unknown` as the button mark of a link.
pub const BUTTON: &[u8] = b"\0hbtn";

pub fn button_mark() -> El {
    El::Code(Code::Unknown { name: "Hypertext Button".into(), data: BUTTON.to_vec() })
}

pub fn is_button(e: &El) -> bool {
    matches!(e, El::Code(Code::Unknown { data, .. }) if data == BUTTON)
}

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    /// Return from Jump: (document, cursor) before each jump
    static BACK: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
}

pub fn active() -> bool {
    ACTIVE.with(|a| a.get())
}

pub fn set_active(on: bool) {
    ACTIVE.with(|a| a.set(on));
}

/// The `[Link:…]` code of the link at element `i`: its index.
pub fn link_code_at(els: &[El], i: usize) -> Option<usize> {
    if matches!(els.get(i), Some(El::Code(Code::Link(_)))) {
        return Some(i);
    }
    for k in (0..i.min(els.len())).rev() {
        match &els[k] {
            El::Code(Code::Link(_)) => return Some(k),
            El::Code(Code::LinkEnd) => return None,
            _ => {}
        }
    }
    None
}

/// The whole link at `i`: from its `[Link:…]` to behind its `[Link End]`.
fn link_range(els: &[El], i: usize) -> Option<(usize, usize)> {
    let s = link_code_at(els, i)?;
    let e = (s + 1..els.len()).find(|&k| matches!(els[k], El::Code(Code::LinkEnd))).map_or(els.len(), |k| k + 1);
    Some((s, e))
}

/// The kind of a target: 0 bookmark, 1 other document, 2 macro, 3 address.
pub fn kind_of(url: &str) -> u8 {
    if url.starts_with('#') {
        0
    } else if url.starts_with("doc:") {
        1
    } else if url.starts_with("macro:") {
        2
    } else {
        3
    }
}

/// Jump/Run the link at the cursor.
pub fn jump(wp: &mut Wp) {
    let e = wp.ed_ref();
    match crate::links::link_at(&e.doc.els, e.cursor) {
        Some(u) => follow(wp, &u),
        None => wp.flash("No hypertext link at the cursor"),
    }
}

/// Follow a target; a jump can be gone back from.
pub fn follow(wp: &mut Wp, url: &str) {
    let here = (wp.cur, wp.ed_ref().cursor);
    match kind_of(url) {
        2 => {
            let name = url.trim_start_matches("macro:").trim().to_string();
            crate::macros::run_named(wp, &name);
        }
        1 => {
            let rest = url.trim_start_matches("doc:");
            let (file, mark) = match rest.rsplit_once('#') {
                Some((f, m)) => (f.trim(), Some(m.trim())),
                None => (rest.trim(), None),
            };
            let p = wp.resolve_path(file);
            if !p.exists() {
                return wp.flash(&format!("ERROR: File not found — {}", p.display()));
            }
            if !open_other(wp, &p) {
                return;
            }
            BACK.with(|b| b.borrow_mut().push(here));
            if let Some(m) = mark.filter(|m| !m.is_empty()) {
                crate::links::follow(wp, &format!("#{m}"));
            }
        }
        0 => {
            let found = crate::links::find_bookmark(&wp.ed_ref().doc.els, &url[1..]).is_some();
            if found {
                BACK.with(|b| b.borrow_mut().push(here));
            }
            crate::links::follow(wp, url);
        }
        _ => crate::links::follow(wp, url),
    }
}

/// The document of file `p`: the one open already, else a free one.
fn open_other(wp: &mut Wp, p: &std::path::Path) -> bool {
    // (not from a footnote, header …: the message says so)
    if wp.refuse_in_sub_editor() {
        return false;
    }
    let same = |q: &Option<PathBuf>| q.as_ref().is_some_and(|q| crate::history::same_path(q, p));
    if let Some(k) = (0..wp.docs.len()).find(|&k| same(&wp.docs[k].path)) {
        // (a footnote or header waits in it: the jump would land in the note)
        if k != wp.cur && wp.sub_editor_waits_in(k) {
            wp.flash(crate::ui::SUB_EDITOR_OPEN);
            return false;
        }
        return wp.switch_to(k);
    }
    match (0..wp.docs.len()).find(|&k| !wp.doc_in_use(k)) {
        Some(k) => {
            if !wp.switch_to(k) {
                return false;
            }
            wp.retrieve(p);
            wp.after_edit();
            true
        }
        None => {
            wp.flash("ERROR: All documents are in use — exit one first (F7)");
            false
        }
    }
}

/// Return from Jump: back to where the last jump started.
pub fn back(wp: &mut Wp) {
    if wp.refuse_in_sub_editor() {
        return;
    }
    match BACK.with(|b| b.borrow_mut().pop()) {
        Some((d, c)) => {
            // (a footnote or header waits in it: not back into the note)
            if d != wp.cur && wp.sub_editor_waits_in(d) {
                BACK.with(|b| b.borrow_mut().push((d, c)));
                wp.flash(crate::ui::SUB_EDITOR_OPEN);
                return;
            }
            if d < wp.docs.len() && wp.switch_to(d) {
                let e = wp.ed();
                e.block_anchor = None;
                e.cursor = c.min(e.doc.els.len());
                wp.after_edit();
            }
        }
        None => wp.flash("There is no jump to return from"),
    }
}

/// Go to Next / Previous Link.
pub fn step(wp: &mut Wp, next: bool) {
    let e = wp.ed();
    let els = &e.doc.els;
    let here = link_code_at(els, e.cursor);
    let is_link = |k: &usize| matches!(els[*k], El::Code(Code::Link(_)));
    let found = if next { (e.cursor.min(els.len())..els.len()).filter(|k| Some(*k) != here).find(is_link) } else { (0..here.unwrap_or(e.cursor).min(els.len())).rev().find(is_link) };
    match found {
        Some(k) => {
            e.block_anchor = None;
            e.cursor = k + 1 + usize::from(els.get(k + 1).is_some_and(is_button));
            wp.after_edit();
        }
        None => wp.flash(if next { "No more links" } else { "No link before the cursor" }),
    }
}

/// Delete the link at the cursor (its codes; the text stays), or every
/// link in the Block.
pub fn delete(wp: &mut Wp) {
    let e = wp.ed();
    let (s, t) = match e.block_range() {
        Some(r) => r,
        None => match link_range(&e.doc.els, e.cursor) {
            Some(r) => r,
            None => return wp.flash("No hypertext link at the cursor"),
        },
    };
    let mut els = e.doc.els.clone();
    let mut cur = e.cursor;
    let mut k = s.min(els.len());
    let mut end = t.min(els.len());
    let mut n = 0;
    while k < end {
        if matches!(els[k], El::Code(Code::Link(_) | Code::LinkEnd)) || is_button(&els[k]) {
            els.remove(k);
            end -= 1;
            cur -= usize::from(cur > k);
            n += 1;
        } else {
            k += 1;
        }
    }
    if n == 0 {
        return wp.flash("No hypertext link in the Block");
    }
    let e = wp.ed();
    e.block_anchor = None;
    e.set_els(els);
    e.cursor = cur.min(e.doc.els.len());
    e.settle_kept();
    wp.after_edit();
}

/// Put a link with `url` (and a button mark) around the Block, or put
/// `text` in at the cursor as the text of the link.
fn create(wp: &mut Wp, url: &str, button: bool) {
    crate::links::insert_link(wp, url);
    if button {
        let e = wp.ed();
        if let Some(k) = (0..e.cursor.min(e.doc.els.len())).rev().find(|&k| matches!(&e.doc.els[k], El::Code(Code::Link(u)) if u == url)) {
            let mut els = e.doc.els.clone();
            els.insert(k + 1, button_mark());
            let c = e.cursor + 1;
            e.set_els(els);
            e.cursor = c.min(e.doc.els.len());
            e.settle_kept();
            wp.after_edit();
        }
    }
}

/// Change the target and the look of the link at `at` (its `[Link:…]`).
fn change(wp: &mut Wp, at: usize, url: &str, button: bool) {
    let e = wp.ed();
    let mut els = e.doc.els.clone();
    let mut cur = e.cursor;
    els[at] = El::Code(Code::Link(url.to_string()));
    let has = els.get(at + 1).is_some_and(is_button);
    if has && !button {
        els.remove(at + 1);
        cur -= usize::from(cur > at + 1);
    } else if !has && button {
        els.insert(at + 1, button_mark());
        cur += usize::from(cur > at);
    }
    e.set_els(els);
    e.cursor = cur.min(e.doc.els.len());
    e.settle_kept();
    wp.after_edit();
}

// ================================================================ boxes

/// The Hypertext box of 6.2 (Alt-F5, 6), or its choices in 5.1 (extras).
pub fn menu() -> Box<dyn Screen> {
    Box::new(Menu { focus: dlg::Focus::new(ITEMS.len()), was: active() })
}

/// The focus of the 6.2 box: the items, then OK and Cancel; whether
/// hypertext was active when it opened (Cancel puts that back).
struct Menu {
    focus: dlg::Focus,
    was: bool,
}

// (8, Edit Hypertext Style, as 6.2 has it: this program has no style for
// the text of links, the item is dim)
const ITEMS: [(char, &str); 9] = [
    ('1', "~Create Link..."),
    ('2', "~Edit Link..."),
    ('3', "~Delete Link(s)"),
    ('4', "~Jump/Run"),
    ('5', "~Return from Jump"),
    ('6', "Go to ~Next Link"),
    ('7', "Go to ~Previous Link"),
    ('8', "Edit Hypertext ~Style..."),
    ('9', "Hypertext is ~Active"),
];

impl Screen for Menu {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.2 box: Tab and the arrows move the focus, Enter or Space acts on it
        if dlg::on() {
            if self.focus.key(i, ITEMS.len() + 2) {
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at < ITEMS.len() {
                return self.input(wp, &Input::Char(ITEMS[self.focus.at].0));
            }
            // (Enter or Space on Cancel)
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at == ITEMS.len() + 1 {
                set_active(self.was);
                return Outcome::Close;
            }
            if *i == Input::Char(' ') {
                return Outcome::Close;
            }
        }
        let c = match i {
            Input::Char(c) => c.to_ascii_lowercase(),
            // (6.2: Cancel takes back Hypertext is Active)
            Input::Func(Func::Cancel | Func::Esc) if dlg::on() => {
                set_active(self.was);
                return Outcome::Close;
            }
            Input::Func(Func::Exit | Func::Cancel | Func::Esc | Func::Enter) => return Outcome::Close,
            _ => return Outcome::Keep,
        };
        let k = ITEMS.iter().position(|(n, l)| (*n == c || dlg::mnemonic(l) == Some(c)) && (*n != '8' || dlg::on()));
        match k.map(|k| ITEMS[k].0) {
            Some('1') => return Outcome::Replace(Box::new(LinkBox::new(wp, None))),
            Some('2') => {
                let e = wp.ed_ref();
                return match link_code_at(&e.doc.els, e.cursor) {
                    Some(at) => Outcome::Replace(Box::new(LinkBox::new(wp, Some(at)))),
                    None => {
                        wp.flash("No hypertext link at the cursor");
                        Outcome::Keep
                    }
                };
            }
            Some('3') => delete(wp),
            Some('4') => jump(wp),
            Some('5') => back(wp),
            Some('6') => step(wp, true),
            Some('7') => step(wp, false),
            Some('9') => {
                set_active(!active());
                return Outcome::Keep;
            }
            _ => return Outcome::Keep,
        }
        Outcome::Close
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if dlg::on() {
            let (w, h) = (31, ITEMS.len() + 6);
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, "Hypertext");
            // what has nothing to work on now is dim: no link at the
            // cursor, no jump to return from, no link in the document
            let e = wp.ed_ref();
            let at = link_code_at(&e.doc.els, e.cursor).is_some();
            let any = e.doc.els.iter().any(|el| matches!(el, El::Code(Code::Link(_))));
            let back = BACK.with(|b| !b.borrow().is_empty());
            for (k, (n, l)) in ITEMS.iter().enumerate() {
                let label = if *n == '9' { format!("{} {l}", if active() { "[X]" } else { "[ ]" }) } else { l.to_string() };
                let row = y + 2 + k + usize::from(*n == '9');
                let off = match n {
                    '2' | '4' => !at,
                    '3' => !at && e.block_range().is_none(),
                    '5' => !back,
                    '6' | '7' => !any,
                    '8' => true,
                    _ => false,
                };
                if off {
                    dlg::choice_off(g, x + 2, row, *n, &label);
                } else {
                    dlg::choice(wp, g, x + 2, row, *n, &label, false);
                    if self.focus.is(k) {
                        dlg::label(g, x + 5, row, &label, true);
                    }
                }
            }
            let by = y + h - 2;
            let at = self.focus.at;
            let b = dlg::ok_cancel(wp, g, x, w, by, at != ITEMS.len() + 1, at == ITEMS.len() + 1, Input::Func(Func::Exit)) + 8;
            g.cursor = Some(match at {
                k if k < ITEMS.len() => (x + 5, y + 2 + k + usize::from(k == ITEMS.len() - 1)),
                k if k == ITEMS.len() => (x + w - 18, by),
                _ => (b + 2, by),
            });
            return;
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row - 1, 0, g.cols, ' ', st);
        g.text(0, row - 1, &format!("Hypertext is Active: {}", if active() { "Yes" } else { "No" }), st);
        g.fill_row(row, 0, g.cols, ' ', st);
        let mut c = 0;
        for (k, (n, l)) in ITEMS.into_iter().filter(|x| x.0 != '8').enumerate() {
            let _ = l;
            let l = ["~Create", "~Edit", "~Delete", "~Jump", "~Return", "~Next", "~Previous", "~Active"][k.min(7)];
            let c0 = c;
            c = g.text(c, row, &format!("{n} "), wp.theme.bold);
            c = g.text_mn(c, row, l, st, wp.theme.bold);
            wp.hit(row, c0, c, HitAction::Input(Input::Char(n)));
            c = g.text(c, row, "; ", st);
        }
        let c = g.text_answer(c.saturating_sub(2), row, "0", st, wp.strong());
        g.cursor = Some((c - 1, row));
    }
}

/// Create Hypertext Link / Edit Hypertext Link.
struct LinkBox {
    /// the `[Link:…]` edited (None: a new one)
    at: Option<usize>,
    /// 0 bookmark, 1 other document, 2 macro, 3 address
    kind: u8,
    /// bookmark, document, bookmark there, macro, address
    f: [String; 5],
    button: bool,
    /// the field being typed
    typing: Option<usize>,
    /// the focus of the 6.2 box: 0 to 4 the fields of `FIELD_OF`, 5 and 6
    /// the appearance, 7 File List, 8 QuickList, 9 OK, 10 Cancel
    focus: dlg::Focus,
}

/// The places of the link box: the keys of its fields and choices.
const LINK_KEYS: [char; 7] = ['1', '2', 'b', '3', '4', '5', '6'];
const LINK_OK: usize = 9;

impl LinkBox {
    fn new(wp: &Wp, at: Option<usize>) -> LinkBox {
        let mut b = LinkBox { at, kind: 0, f: Default::default(), button: false, typing: Some(0), focus: dlg::Focus::new(0) };
        let els = &wp.ed_ref().doc.els;
        if let Some(El::Code(Code::Link(u))) = at.and_then(|k| els.get(k)) {
            b.typing = None;
            b.focus = dlg::Focus::new(LINK_OK);
            b.kind = kind_of(u);
            b.button = els.get(at.unwrap() + 1).is_some_and(is_button);
            match b.kind {
                0 => b.f[0] = u[1..].to_string(),
                1 => {
                    let r = u.trim_start_matches("doc:");
                    let (d, m) = r.rsplit_once('#').unwrap_or((r, ""));
                    (b.f[1], b.f[2]) = (d.into(), m.into());
                }
                2 => b.f[3] = u.trim_start_matches("macro:").into(),
                _ => b.f[4] = u.clone(),
            }
        }
        b
    }

    fn url(&self) -> String {
        match self.kind {
            0 => format!("#{}", self.f[0].trim()),
            1 if self.f[2].trim().is_empty() => format!("doc:{}", self.f[1].trim()),
            1 => format!("doc:{}#{}", self.f[1].trim(), self.f[2].trim()),
            2 => format!("macro:{}", self.f[3].trim()),
            _ => crate::links::normalize_url(&self.f[4]),
        }
    }

    fn ok(&self, wp: &mut Wp) {
        let main = [0, 1, 3, 4][self.kind as usize];
        if self.f[main].trim().is_empty() {
            return;
        }
        let url = self.url();
        match self.at {
            Some(at) => change(wp, at, &url, self.button),
            None => create(wp, &url, self.button),
        }
    }
}

const FIELD_OF: [(char, u8, usize); 5] = [('1', 0, 0), ('2', 1, 1), ('b', 1, 2), ('3', 2, 3), ('4', 3, 4)];

impl LinkBox {
    /// The file field F5 and F6 fill: the macro's while that is the action, else the document's.
    fn file_field(&self) -> usize {
        if self.kind == 2 { 3 } else { 1 }
    }
}

impl Screen for LinkBox {
    /// (the document and the macro are files; a bookmark and a web address not)
    fn pastes(&self) -> bool {
        matches!(self.typing, Some(1 | 3))
    }
    fn takes_file(&self) -> bool {
        true
    }
    /// File List and QuickList (F5, F6): the document (or macro) linked to.
    fn take_file(&mut self, _wp: &mut Wp, path: &str, _select: bool) -> Outcome {
        let f = self.file_field();
        self.kind = if f == 3 { 2 } else { 1 };
        self.f[f] = path.to_string();
        self.typing = None;
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // 6.x: F5 File List, F6 QuickList, for the document or macro to link to
        if dlg::on() && matches!(i, Input::Func(Func::List | Func::Bold)) {
            let f = self.file_field();
            let (dir, pat) = if f == 3 { (wp.macro_dirs.iter().find(|d| d.is_dir()).cloned(), "*.WPM") } else { (None, "*.*") };
            let spec = crate::fileprompt::list_spec(wp, &self.f[f], dir.as_deref(), pat);
            if matches!(i, Input::Func(Func::Bold)) {
                let (d, _) = crate::filelist::split_pattern(std::path::Path::new(&spec));
                return Outcome::Push(crate::quickfinder::quicklist(None, d));
            }
            return Outcome::Push(crate::fileprompt::select_list(wp, &spec));
        }
        // the 6.2 box: Tab and the arrows end the typing and move the
        // focus; Enter or Space acts on the place with it
        if dlg::on() {
            if self.focus.key(i, LINK_OK + 2) {
                self.typing = None;
                return Outcome::Keep;
            }
            if self.typing.is_some() {
                if *i == Input::Func(Func::Enter) {
                    // (the typing ends; Enter once more makes the link)
                    self.typing = None;
                    self.focus.at = LINK_OK;
                    return Outcome::Keep;
                }
            } else if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at != LINK_OK {
                let k = match self.focus.at {
                    k if k < LINK_KEYS.len() => Input::Char(LINK_KEYS[k]),
                    7 => Input::Func(Func::List),
                    8 => Input::Func(Func::Bold),
                    _ => Input::Func(Func::Cancel),
                };
                return self.input(wp, &k);
            }
        }
        if let Some(k) = self.typing {
            match i {
                Input::Char(c) => self.f[k].push(*c),
                i if matches!(k, 1 | 3) && crate::screens::is_paste(i) => self.f[k].push_str(&crate::fileprompt::paste_name(wp).unwrap_or_default()),
                Input::Func(Func::Backspace) => {
                    self.f[k].pop();
                }
                Input::Func(Func::Enter | Func::Tab) => self.typing = None,
                Input::Func(Func::Exit) => {
                    self.ok(wp);
                    return Outcome::Close;
                }
                Input::Func(Func::Cancel | Func::Esc) => self.typing = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        match i {
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                if let Some((n, (_, kind, f))) = FIELD_OF.iter().enumerate().find(|x| x.1 .0 == c) {
                    self.kind = *kind;
                    self.typing = Some(*f);
                    self.focus.at = n;
                }
                match c {
                    '5' | 'h' => self.button = false,
                    '6' | 'u' => self.button = true,
                    _ => {}
                }
            }
            Input::Func(Func::Enter | Func::Exit) => {
                self.ok(wp);
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let title = if self.at.is_some() { "Edit Hypertext Link" } else { "Create Hypertext Link" };
        let labels = ["Go to Bookmark:", "Go to Other Document:", "Bookmark:", "Run Macro:", "Web or E-mail Address:"];
        if !dlg::on() {
            let st = wp.theme.normal;
            let base = g.rows.saturating_sub(10);
            for r in base..g.rows {
                g.fill_row(r, 0, g.cols, ' ', st);
            }
            g.text(0, base, &format!("{title}: "), st);
            let mut cursor = None;
            for (n, (key, kind, f)) in FIELD_OF.iter().enumerate() {
                let r = base + 2 + n;
                let mark = if *f == 2 { "   " } else if self.kind == *kind { "(*)" } else { "( )" };
                let c = g.text(2, r, &format!("{} {mark} {:<24}", key.to_ascii_uppercase(), labels[n]), st);
                let e = g.text(c, r, &self.f[*f], st);
                if self.typing == Some(*f) {
                    cursor = Some((e, r));
                }
            }
            g.text(2, base + 8, &format!("5 ({}) Highlighted Text   6 ({}) Button", if self.button { ' ' } else { '*' }, if self.button { '*' } else { ' ' }), st);
            let row = g.rows - 1;
            g.text(0, row, if self.typing.is_some() { "Type, then Enter; F7 makes the link" } else { "1-4 B: the target; 5 6: the look; F7 or Enter makes the link; Esc cancels" }, st);
            g.cursor = cursor.or(Some((0, row)));
            return;
        }
        let (w, h) = (70.min(g.cols), 15);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        dlg::inner(g, x + 2, y + 1, w - 4, 7, "Hypertext Action");
        let fx = x + 36;
        let mut cursor = None;
        for (n, (key, kind, f)) in FIELD_OF.iter().enumerate() {
            let r = y + 2 + n;
            let label = if *f == 2 { format!("    ~{}", labels[n]) } else { format!("{} {}", if self.kind == *kind { "(■)" } else { "( )" }, labels[n]) };
            dlg::choice(wp, g, x + 4, r, key.to_ascii_uppercase(), &label, false);
            if self.focus.is(n) && self.typing.is_none() {
                dlg::label(g, x + 7, r, &label, true);
                cursor = Some((x + 7, r));
            }
            g.fill_row(r, fx, x + w - 4, ' ', dlg::BTN);
            let e = g.text(fx, r, &self.f[*f].chars().take(x + w - 5 - fx).collect::<String>(), dlg::BTN);
            if self.typing == Some(*f) {
                cursor = Some((e, r));
            }
        }
        dlg::inner(g, x + 2, y + 8, 30, 4, "Hypertext Appearance");
        let looks = [format!("{} ~Highlighted Text", if self.button { "( )" } else { "(■)" }), format!("{} B~utton (Graphic)", if self.button { "(■)" } else { "( )" })];
        for (k, label) in looks.iter().enumerate() {
            dlg::choice(wp, g, x + 4, y + 9 + k, (b'5' + k as u8) as char, label, false);
            if self.focus.is(5 + k) {
                dlg::label(g, x + 7, y + 9 + k, label, true);
                cursor = Some((x + 7, y + 9 + k));
            }
        }
        let by = y + h - 2;
        let at = self.focus.at;
        let e = crate::fileprompt::key_button(wp, g, x + 2, by, "File List... F5", Some(Input::Func(Func::List)));
        crate::fileprompt::key_button(wp, g, e + 1, by, "QuickList... F6", Some(Input::Func(Func::Bold)));
        // (the one with the focus in reverse)
        for (k, bx, label) in [(7, x + 3, "File List... F5"), (8, e + 2, "QuickList... F6")] {
            if at == k {
                dlg::label(g, bx, by, label, true);
            }
        }
        let b = dlg::ok_cancel(wp, g, x, w, by, at < 7 || at == LINK_OK, at == LINK_OK + 1, Input::Func(Func::Exit)) + 8;
        let place = match at {
            7 => Some((x + 3, by)),
            8 => Some((e + 2, by)),
            10 => Some((b + 2, by)),
            _ => None,
        };
        g.cursor = cursor.or(place).or(Some((x + w - 20, by)));
    }
}

/// Enter in the text while Hypertext is Active: the link at the cursor jumps.
pub fn enter(wp: &mut Wp) -> bool {
    if !active() || wp.has_screens() || wp.ed_ref().reveal || wp.ed_ref().block_anchor.is_some() {
        return false;
    }
    let e = wp.ed_ref();
    match crate::links::link_at(&e.doc.els, e.cursor) {
        Some(u) => {
            follow(wp, &u);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn f(wp: &mut Wp, x: Func) {
        wp.input(Input::Func(x));
    }

    /// Does the choice `label` on the screen have its number and letter
    /// marked (available), or is it all dim?
    fn marked(wp: &Wp, label: &str) -> bool {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        let (y, line) = rows.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label}"));
        let x = line[..line.find(label).unwrap()].chars().count();
        (x..x + label.chars().count()).any(|c| g.cells[y * g.cols + c].fg == crate::dlg::MN.fg)
    }

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    /// "Start here" with a bookmark "end" behind "the end", the cursor on "Start".
    fn doc(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(boxes);
        set_active(false);
        let mut wp = Wp::new(80, 25);
        keys(&mut wp, "Start here and ");
        wp.ed().insert_code(Code::Bookmark("end".into()));
        keys(&mut wp, "the end");
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        wp
    }

    /// Block the first word, Alt-F5, 6 (6.2) and Create Link.
    fn create_on_first_word(wp: &mut Wp) {
        f(wp, Func::Block);
        f(wp, Func::WordRight);
        f(wp, Func::Left);
        wp.push(menu());
        keys(wp, "1");
    }

    #[test]
    fn the_hypertext_box_jumps_and_returns() {
        let mut wp = doc(true);
        wp.push(menu());
        let s = screen(&wp);
        for w in ["═ Hypertext ═", "1. Create Link...", "2. Edit Link...", "3. Delete Link(s)", "4. Jump/Run", "5. Return from Jump", "6. Go to Next Link", "7. Go to Previous Link", "9. [ ] Hypertext is Active", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // no link yet: only Create and Active
        for (w, on) in [("1. Create Link...", true), ("2. Edit Link...", false), ("3. Delete Link(s)", false), ("4. Jump/Run", false), ("5. Return from Jump", false), ("6. Go to Next Link", false), ("7. Go to Previous Link", false), ("9. [ ] Hypertext is Active", true)] {
            assert_eq!(marked(&wp, w), on, "{w}");
        }
        f(&mut wp, Func::Cancel);
        create_on_first_word(&mut wp);
        let s = screen(&wp);
        for w in ["═ Create Hypertext Link ═", "Hypertext Action", "1. (■) Go to Bookmark:", "2. ( ) Go to Other Document:", "B.     Bookmark:", "3. ( ) Run Macro:", "4. ( ) Web or E-mail Address:", "Hypertext Appearance", "5. (■) Highlighted Text", "6. ( ) Button (Graphic)"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        keys(&mut wp, "end");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "6");
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).starts_with("[Link:#end][Hypertext Button]Start[Link End] here"), "{}", codes(&wp));
        // Jump/Run, Return from Jump
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Right);
        let start = wp.ed_ref().cursor;
        wp.push(menu());
        for w in ["2. Edit Link...", "3. Delete Link(s)", "4. Jump/Run", "6. Go to Next Link", "7. Go to Previous Link"] {
            assert!(marked(&wp, w), "{w}");
        }
        assert!(!marked(&wp, "5. Return from Jump"));
        keys(&mut wp, "4");
        let bm = wp.ed_ref().doc.els.iter().position(|e| matches!(e, El::Code(Code::Bookmark(_)))).unwrap();
        assert_eq!(wp.ed_ref().cursor, bm + 1);
        wp.push(menu());
        assert!(marked(&wp, "5. Return from Jump") && !marked(&wp, "2. Edit Link..."));
        keys(&mut wp, "5");
        assert_eq!(wp.ed_ref().cursor, start);
        // Hypertext is Active: Enter on the link jumps
        wp.push(menu());
        keys(&mut wp, "9");
        assert!(screen(&wp).contains("9. [X] Hypertext is Active"));
        f(&mut wp, Func::Exit);
        f(&mut wp, Func::Enter);
        assert_eq!(wp.ed_ref().cursor, bm + 1, "{}", codes(&wp));
        back(&mut wp);
        set_active(false);
        // Edit: another target, highlighted text
        wp.push(menu());
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("═ Edit Hypertext Link ═") && screen(&wp).contains("6. (■) Button"), "{}", screen(&wp));
        keys(&mut wp, "3mymacro");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "5");
        f(&mut wp, Func::Exit);
        assert!(codes(&wp).starts_with("[Link:macro:mymacro]Start[Link End]"), "{}", codes(&wp));
        // a macro link runs the macro (here: not found)
        jump(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("MYMACRO")), "{:?}", wp.message);
        // Next / Previous link, Delete
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        step(&mut wp, true);
        assert_eq!(wp.ed_ref().cursor, 1);
        step(&mut wp, true);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("No more")));
        delete(&mut wp);
        assert!(codes(&wp).starts_with("Start here"), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    /// The focus (forum): Tab and the arrows in the Hypertext box and in
    /// Create Hypertext Link; Enter does what the key of the place does.
    #[test]
    fn tab_moves_the_focus_in_the_hypertext_boxes() {
        let bg = |wp: &Wp, s: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let t = screen(wp);
            let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
            g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
        };
        let mut wp = doc(true);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::WordRight);
        f(&mut wp, Func::Left);
        wp.push(menu());
        // from OK: Down Down is 1 Create Link, Enter opens it
        assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Down);
        f(&mut wp, Func::Down);
        assert_eq!(bg(&wp, "Create Link"), crate::dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("═ Create Hypertext Link ═"), "{}", screen(&wp));
        // typing into the first field; Tab ends it, five more Tabs: Button, Space marks it
        keys(&mut wp, "end");
        for _ in 0..6 {
            f(&mut wp, Func::Tab);
        }
        assert_eq!(bg(&wp, "Button (Graphic)"), crate::dlg::SEL.bg, "{}", screen(&wp));
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("6. (■) Button"), "{}", screen(&wp));
        // Tab Tab Tab: OK, Enter makes the link
        for _ in 0..3 {
            f(&mut wp, Func::Tab);
        }
        assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).starts_with("[Link:#end][Hypertext Button]Start[Link End] here"), "{}", codes(&wp));
        // the box again: Up from OK is 9 Hypertext is Active, Space ticks it
        wp.push(menu());
        f(&mut wp, Func::Up);
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("9. [X] Hypertext is Active"), "{}", screen(&wp));
        // Tab Tab: Cancel
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::Enter);
        assert!(!wp.has_screens());
        set_active(false);
        crate::dlg::set(false);
    }

    #[test]
    fn a_link_to_another_document_and_back() {
        let mut wp = doc(false);
        let p = std::env::temp_dir().join("bsw51_hyper_other.bsw");
        let mut other = Document::from_text("Other text ");
        other.els.push(El::Code(Code::Bookmark("there".into())));
        other.els.extend(Document::from_text("here").els);
        crate::fileio::save(&p, &other).unwrap();
        // 5.1: the choices on the bottom line (extras)
        wp.push(menu());
        assert!(screen(&wp).contains("1 Create; 2 Edit; 3 Delete; 4 Jump; 5 Return; 6 Next; 7 Previous; 9 Active: 0"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        create_on_first_word(&mut wp);
        f(&mut wp, Func::Enter);
        keys(&mut wp, "2");
        keys(&mut wp, &p.display().to_string());
        f(&mut wp, Func::Enter);
        keys(&mut wp, "bthere");
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::Enter);
        assert!(codes(&wp).starts_with("[Link:doc:"), "{}", codes(&wp));
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Home);
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Right);
        jump(&mut wp);
        assert_eq!(wp.cur, 1);
        let e = wp.ed_ref();
        assert!(matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::Bookmark(n))) if n == "there"), "{}", codes(&wp));
        back(&mut wp);
        assert_eq!(wp.cur, 0);
        back(&mut wp);
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("no jump")));
        let _ = std::fs::remove_file(&p);
    }
}
