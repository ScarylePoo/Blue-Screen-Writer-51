//! Alt-F8 Styles (list and edit screens) and Shift-F5 Outline / Para Num /
//! Define (Paragraph Number Definition), plus the editing behaviour of
//! styles and outline mode (Enter, Tab, Shift-Tab).

use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::styles::*;
use crate::styles_sys::{self as sys, Listed, Src};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::RefCell;
use std::path::PathBuf;

#[path = "styles62.rs"]
mod styles62;

// ============================================================ editing

/// 1 On: a paired style goes around the block (or `[Style On][Style Off]`
/// with the cursor between); an open style is one code.
pub fn style_on(wp: &mut Wp, name: &str) {
    let kind = find_style(&wp.ed_ref().doc, name).map(|s| s.kind).unwrap_or_default();
    if kind == StyleKind::Paragraph {
        return paragraph_style_on(wp, name);
    }
    let e = wp.ed();
    if kind == StyleKind::Open {
        e.block_anchor = None;
        e.insert_code(Code::OpenStyle(name.into()));
    } else if let Some((s, t)) = e.block_range() {
        e.block_anchor = None;
        e.cursor = t;
        e.insert_code(Code::StyleOff(name.into()));
        e.cursor = s;
        e.insert_code(Code::StyleOn(name.into()));
        e.cursor = t + 2;
    } else {
        e.insert_code(Code::StyleOn(name.into()));
        e.insert_code(Code::StyleOff(name.into()));
        e.cursor -= 1;
    }
    wp.after_edit();
}

/// The end of the paragraph at `i`: the index of its `[HRt]` / `[HPg]`
/// (or the end of the document).
fn para_end(els: &[El], i: usize) -> usize {
    els[i.min(els.len())..].iter().position(|e| matches!(e, El::Code(Code::HRt | Code::HPg))).map(|p| p + i).unwrap_or(els.len())
}

/// A paragraph style covers whole paragraphs: the one the cursor is in,
/// or every paragraph the block touches.  `[Style On]` goes to the start
/// of the paragraph, `[Style Off]` in front of its hard return.  A
/// paragraph style the paragraph has already is taken away first.
pub fn paragraph_style_on(wp: &mut Wp, name: &str) {
    let e = wp.ed();
    let (from, to) = e.block_range().unwrap_or((e.cursor, e.cursor));
    e.block_anchor = None;
    let cursor = e.cursor;
    let first = para_start(&e.doc.els, from);
    // (a block that ends right behind a hard return does not take the next paragraph)
    let to = if to > from && to > 0 && matches!(e.doc.els.get(to - 1), Some(El::Code(Code::HRt | Code::HPg))) { to - 1 } else { to };
    let last = para_end(&e.doc.els, to.max(first));
    let is_para = |doc: &Document, n: &str| find_style(doc, n).is_some_and(|s| s.kind == StyleKind::Paragraph);
    let mut out: Vec<El> = Vec::with_capacity(last - first + 8);
    let mut new_cursor = None;
    let mut at_start = true;
    for k in first..=last {
        if k == cursor {
            new_cursor = Some(out.len() + usize::from(at_start));
        }
        if at_start {
            out.push(El::Code(Code::StyleOn(name.into())));
            at_start = false;
        }
        match e.doc.els.get(k) {
            Some(El::Code(Code::StyleOn(n) | Code::StyleOff(n))) if is_para(&e.doc, n) => {}
            Some(x @ El::Code(Code::HRt | Code::HPg)) => {
                out.push(El::Code(Code::StyleOff(name.into())));
                if k < last {
                    out.push(x.clone());
                    at_start = true;
                }
            }
            Some(x) => out.push(x.clone()),
            None => out.push(El::Code(Code::StyleOff(name.into()))),
        }
    }
    let new_cursor = first + new_cursor.unwrap_or(out.len().saturating_sub(1));
    e.snapshot();
    let end = last.min(e.doc.els.len());
    e.doc.els.splice(first..end, out);
    e.cursor = new_cursor.min(e.doc.els.len());
    e.dirty();
    wp.after_edit();
}

/// 2 Off: move past the `[Style Off]` of the style the cursor is in.
pub fn style_off(wp: &mut Wp) {
    let e = wp.ed();
    if let Some((_, Some(off))) = open_style_at(&e.doc, e.cursor) {
        e.cursor = off + 1;
    }
    wp.after_edit();
}

fn para_start(els: &[El], i: usize) -> usize {
    els[..i.min(els.len())].iter().rposition(|e| matches!(e, El::Code(Code::HRt | Code::HPg))).map(|p| p + 1).unwrap_or(0)
}

/// Enter: the style's Enter action, outline mode, else not handled.
pub fn enter(wp: &mut Wp) -> bool {
    let e = wp.ed();
    if e.block_anchor.is_some() {
        return false;
    }
    if let Some((name, Some(off))) = open_style_at(&e.doc, e.cursor) {
        let st = find_style(&e.doc, &name).cloned().unwrap_or_default();
        let action = st.enter;
        if st.kind == StyleKind::Paragraph {
            // the paragraph ends behind its [Style Off]; the next one is
            // in the style linked to, in the same style, or (Off) in none
            let next = if !st.link.is_empty() && find_style(&e.doc, &st.link).is_some() {
                Some(st.link.clone())
            } else if action == EnterAction::Off {
                None
            } else {
                Some(name.clone())
            };
            // the text behind the cursor goes down with it: the old
            // [Style Off] becomes that of the new paragraph
            let paired = next.as_ref().is_some_and(|n| find_style(&e.doc, n).is_some_and(|s| s.kind != StyleKind::Open));
            let mut ins = vec![El::Code(Code::StyleOff(name.clone())), El::Code(Code::HRt)];
            if let Some(n) = &next {
                ins.push(El::Code(if paired { Code::StyleOn(n.clone()) } else { Code::OpenStyle(n.clone()) }));
            }
            e.snapshot();
            match (next, paired) {
                (Some(n), true) => e.doc.els[off] = El::Code(Code::StyleOff(n)),
                _ => {
                    e.doc.els.remove(off);
                }
            }
            let c = e.cursor;
            let n = ins.len();
            e.doc.els.splice(c..c, ins);
            e.cursor = c + n;
            e.dirty();
            return true;
        }
        if action == EnterAction::Off && !st.link.is_empty() && find_style(&e.doc, &st.link).is_some() {
            // off, and the style linked to on
            e.cursor = off + 1;
            if find_style(&e.doc, &st.link).is_some_and(|s| s.kind == StyleKind::Open) {
                e.insert_code(Code::OpenStyle(st.link.clone()));
            } else {
                e.insert_code(Code::StyleOn(st.link.clone()));
                e.insert_code(Code::StyleOff(st.link.clone()));
                e.cursor -= 1;
            }
            return true;
        }
        match action {
            EnterAction::Off => {
                e.cursor = off + 1;
                return true;
            }
            EnterAction::OffOn => {
                e.cursor = off + 1;
                e.insert_code(Code::StyleOn(name.clone()));
                e.insert_code(Code::StyleOff(name));
                e.cursor -= 1;
                return true;
            }
            EnterAction::HRt => {}
        }
    }
    if outline_mode(&e.doc, e.cursor) && def_at(&e.doc, e.cursor).enter_inserts {
        let ps = para_start(&e.doc.els, e.cursor);
        let only_number = e.cursor > ps
            && e.doc.els[ps..e.cursor].iter().all(|x| matches!(x, El::Code(Code::Tab | Code::ParNum(_) | Code::Indent)) || !matches!(x, El::Ch(_)) && crate::editor::is_invisible(x))
            && e.doc.els[ps..e.cursor].iter().any(|x| matches!(x, El::Code(Code::ParNum(_))));
        if only_number {
            // an empty numbered line: the number moves down
            let c = e.cursor;
            e.cursor = ps;
            e.insert_code(Code::HRt);
            e.cursor = c + 1;
        } else if let Some(codes) = Some(()).filter(|_| crate::dlg::on()).and_then(|_| crate::outline62::next_item(e)) {
            // (6.2: the next item on the same level; behind body text only the return)
            e.insert_els(&codes);
        } else {
            e.insert_code(Code::HRt);
            e.insert_code(Code::ParNum(None));
        }
        return true;
    }
    false
}

/// Tab / Shift-Tab right after a paragraph number in outline mode: change
/// its level.
pub fn tab(wp: &mut Wp, forward: bool) -> bool {
    let e = wp.ed();
    if e.block_anchor.is_some() || e.cursor == 0 || !outline_mode(&e.doc, e.cursor) {
        return false;
    }
    let mut k = e.cursor;
    // (an [Indent] after the number may already be there)
    while k > 0 && matches!(e.doc.els[k - 1], El::Code(Code::Indent)) {
        k -= 1;
    }
    if k == 0 || !matches!(e.doc.els[k - 1], El::Code(Code::ParNum(None))) {
        return false;
    }
    let num = k - 1;
    let ps = para_start(&e.doc.els, num);
    if forward {
        if crate::styles::auto_level(&e.doc.els, num) >= 8 {
            return true;
        }
        let c = e.cursor;
        e.cursor = num;
        e.insert_code(Code::Tab);
        e.cursor = c + 1;
    } else if let Some(t) = (ps..num).rev().find(|&i| matches!(e.doc.els[i], El::Code(Code::Tab))) {
        let c = e.cursor;
        e.delete_range(t, t + 1, false);
        e.cursor = c - 1;
    }
    true
}

// ======================================================= Alt-F8 Styles

/// Setup → Location of Files → Style Files: the default style library.
pub fn default_library(wp: &Wp) -> Option<PathBuf> {
    if let Some(l) = &wp.settings.style_library {
        if l.is_absolute() || wp.settings.style_dir.is_none() {
            return Some(l.clone());
        }
        return wp.settings.style_dir.as_ref().map(|d| d.join(l));
    }
    let exe = std::env::current_exe().ok()?;
    let p = exe.parent()?.join("STYLE").join("LIBRARY.STY");
    p.is_file().then_some(p)
}

pub fn open_styles(wp: &mut Wp) {
    // WP retrieves the default library into a document without styles
    if wp.ed_ref().doc.styles.is_empty() {
        if let Some(p) = default_library(wp) {
            if let Ok(lib) = load_library_with(&p) {
                merge_library(wp, lib, false);
            }
        }
    }
    view(|v| *v = View::default());
    reload(wp);
    wp.push(Box::new(StylesList { sel: 0, top: 0, homes: Default::default(), search: None, focus: crate::dlg::Focus::new(0) }));
}

// ------------------------------------------------- the list's source

/// What the Style List shows while it is open: the document's styles or
/// those of a library (a copy of its file, written back after every
/// change), and the choices of Options.  The list and the Edit screen
/// both work on it.
struct View {
    src: Src,
    lib: Vec<StyleDef>,
    personal: Vec<StyleDef>,
    shared: Vec<StyleDef>,
    user: bool,
    system: bool,
    /// 9 Mark: the names marked for Copy and Delete.
    marked: Vec<String>,
}

impl Default for View {
    fn default() -> View {
        View { src: Src::Document, lib: vec![], personal: vec![], shared: vec![], user: true, system: false, marked: vec![] }
    }
}

thread_local! {
    static VIEW: RefCell<View> = RefCell::new(View::default());
}

fn view<R>(f: impl FnOnce(&mut View) -> R) -> R {
    VIEW.with(|v| f(&mut v.borrow_mut()))
}

fn src() -> Src {
    view(|v| v.src)
}

/// Read the library files again (a missing name is an empty library).
fn reload(wp: &Wp) {
    let p = sys::read_library(&wp.settings, Src::Personal).unwrap_or_default();
    let s = sys::read_library(&wp.settings, Src::Shared).unwrap_or_default();
    view(|v| {
        v.lib = match v.src {
            Src::Personal => p.clone(),
            Src::Shared => s.clone(),
            Src::Document => vec![],
        };
        (v.personal, v.shared) = (p, s);
    });
}

/// List the styles of another source; a library without a file name
/// set leaves the list as it is.
fn switch(wp: &mut Wp, to: Src) {
    if let (true, Err(e)) = (to != Src::Document, sys::read_library(&wp.settings, to)) {
        wp.flash(&format!("ERROR: {e}"));
        return;
    }
    view(|v| {
        v.src = to;
        v.marked.clear();
    });
    reload(wp);
}

/// The styles of the list's source.
fn source(wp: &Wp) -> Vec<StyleDef> {
    match src() {
        Src::Document => wp.ed_ref().doc.styles.clone(),
        _ => view(|v| v.lib.clone()),
    }
}

/// Change the styles of the list's source: the document's, or the
/// library's, which is then written to its file.
fn change<R>(wp: &mut Wp, f: impl FnOnce(&mut Vec<StyleDef>) -> R) -> R {
    match src() {
        Src::Document => {
            let e = wp.ed();
            let before = e.doc.styles.clone();
            let r = f(&mut e.doc.styles);
            if e.doc.styles != before {
                e.modified = true;
                e.relayout();
            }
            r
        }
        s => {
            let (r, list, changed) = view(|v| {
                let before = v.lib.clone();
                let r = f(&mut v.lib);
                (r, v.lib.clone(), v.lib != before)
            });
            if changed {
                if let Err(e) = sys::write_library(&wp.settings, s, &list) {
                    wp.flash(&format!("ERROR: {e}"));
                }
                view(|v| if s == Src::Personal { v.personal = list } else { v.shared = list });
            }
            r
        }
    }
}

/// The rows of the list: the source's styles (those made by the user if
/// Options says so) and the system styles it has not (if Options says so).
fn rows(wp: &Wp) -> Vec<Listed> {
    view(|v| match v.src {
        Src::Document => sys::merged(&wp.ed_ref().doc.styles, &v.personal, &v.shared, v.user, false, v.system),
        _ => sys::merged(&v.lib, &[], &[], v.user, false, v.system),
    })
}

/// The names of the rows of the list (tests).
#[cfg(test)]
pub(crate) fn rows_for_tests(wp: &Wp) -> Vec<String> {
    rows(wp).into_iter().map(|l| l.style.name).collect()
}

/// The list with the bar on the style `name`.
fn list_at(wp: &Wp, name: &str) -> Box<dyn Screen> {
    styles_list(rows(wp).iter().position(|l| l.style.name == name).unwrap_or(0))
}

/// The style of a row in the document: a library's or a system style is
/// copied in first (with the styles it is based on).
fn into_doc(wp: &mut Wp, l: &Listed) {
    if wp.ed_ref().doc.styles.iter().any(|s| s.name == l.style.name) {
        return;
    }
    let from = source(wp);
    let e = wp.ed();
    sys::put(&mut e.doc.styles, l.style.clone(), &from);
    e.modified = true;
}

/// The row of a style the list's source has not (a system style): into it.
fn into_source(wp: &mut Wp, l: &Listed) -> usize {
    let name = l.style.name.clone();
    change(wp, |v| {
        if !v.iter().any(|s| s.name == name) {
            sys::put(v, l.style.clone(), &[]);
        }
        v.iter().position(|s| s.name == name).unwrap_or(0)
    })
}

/// The style InitialCodes of the list: the document's initial codes.
fn initial_codes(wp: &mut Wp) -> Outcome {
    // (not from a footnote or header: its text is not the document)
    if wp.in_sub_editor() {
        wp.flash(crate::subedit::open_msg(wp));
        return Outcome::Keep;
    }
    wp.close_menus();
    crate::subedit::edit_initial_codes(wp);
    Outcome::Close
}

#[cfg(test)]
pub(crate) fn initial_codes_for_tests(wp: &mut Wp) -> Outcome {
    initial_codes(wp)
}

struct StylesList {
    sel: usize,
    /// The first row shown (kept so that the cursor stays in sight).
    top: usize,
    /// 5.1: Home pressed (Home,Up, Home,Home,Down)
    homes: crate::homenav::HomeKeys,
    search: Option<String>,
    /// 6.x: the focus, 0 the list, 1 Close (as in 6.2 Tab goes between them)
    focus: crate::dlg::Focus,
}

const MENU: [&str; 8] = ["~On", "O~ff", "~Create", "~Edit", "~Delete", "~Save", "~Retrieve", "~Update"];

/// Choices beyond those of `MENU` (see `StylesList::act`).
const OPTIONS: usize = 10;
const MARK: usize = 11;
/// 12, 13, 14: list the styles of `Src::ALL[k - FROM]`.
const FROM: usize = 12;
/// 5.1, an extra: the next source.
const NEXT_SRC: usize = 15;

fn styles_list(sel: usize) -> Box<dyn Screen> {
    Box::new(StylesList { sel, top: 0, homes: Default::default(), search: None, focus: crate::dlg::Focus::new(0) })
}

fn library_prompt(wp: &Wp) -> String {
    default_library(wp).map(|p| p.display().to_string()).unwrap_or_default()
}

impl StylesList {
    fn count(wp: &Wp) -> usize {
        rows(wp).len()
    }
    fn row(&self, wp: &Wp) -> Option<Listed> {
        rows(wp).into_iter().nth(self.sel)
    }
    fn name(&self, wp: &Wp) -> Option<String> {
        self.row(wp).map(|l| l.style.name)
    }

    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        let sel = self.sel;
        let row = self.row(wp);
        match k {
            0 => {
                let Some(l) = row else { return Outcome::CloseAll };
                if l.style.name == sys::INITIAL {
                    return initial_codes(wp);
                }
                into_doc(wp, &l);
                style_on(wp, &l.style.name);
                Outcome::CloseAll
            }
            1 => {
                style_off(wp);
                Outcome::CloseAll
            }
            // in a style's codes or Initial Codes the list stays as it is
            // (5.1 ignores Style in both, measured): the codes go back into
            // the style or the initial codes on Exit
            2..=7 | styles62::COPY if crate::subedit::style_list_fixed(wp) => Outcome::Keep,
            // in a footnote, header … Create and Edit do nothing (5.1 and
            // 6.2, measured; the list is the document's, `subedit::share`)
            2 | 3 if wp.in_sub_editor() => Outcome::Keep,
            2 if crate::dlg::on() => Outcome::Replace(styles62::create_box()),
            2 => {
                let idx = change(wp, |v| {
                    v.push(StyleDef::default());
                    v.len() - 1
                });
                // (the edit screen returns to a list of its own)
                Outcome::Replace(StyleEdit::new(idx))
            }
            3 => {
                let Some(l) = row else { return Outcome::Keep };
                if l.style.name == sys::INITIAL {
                    return initial_codes(wp);
                }
                Outcome::Replace(StyleEdit::new(into_source(wp, &l)))
            }
            4 => {
                let marked = view(|v| v.marked.clone());
                if !marked.is_empty() {
                    return styles62::delete_marked(marked);
                }
                let Some(l) = row else { return Outcome::Keep };
                let name = l.style.name.clone();
                let in_doc = wp.ed_ref().doc.styles.iter().any(|s| s.name == name);
                if src() != Src::Document {
                    return Outcome::Replace(YesNo::new(&format!("Delete {name} from the library?"), false, move |wp, yes| {
                        if yes {
                            change(wp, |v| v.retain(|s| s.name != name));
                        }
                        Some(styles_list(sel.saturating_sub(usize::from(yes))))
                    }));
                }
                if sys::system_style(&name).is_some() || !in_doc {
                    // a system style: the document's copy goes, the system's is what counts again
                    if !in_doc {
                        wp.flash("ERROR: A system style cannot be deleted");
                        return Outcome::Keep;
                    }
                    return Outcome::Replace(YesNo::new(&format!("Reset {name} to the system style?"), false, move |wp, yes| {
                        if yes {
                            change(wp, |v| v.retain(|s| s.name != name));
                        }
                        Some(styles_list(sel))
                    }));
                }
                let mut m = MenuLine::new(&["~Leaving Codes", "~Including Codes", "~Definition Only"], move |wp, k| {
                    delete_style(wp, &name, k);
                    Some(styles_list(sel.saturating_sub(1)))
                })
                .prefix("Delete Styles: ");
                // (5.1: leaving the line goes back to the list, measured)
                if !crate::dlg::on() {
                    m.on_cancel = Some(Box::new(move |_| Some(styles_list(sel))));
                }
                Outcome::Replace(m)
            }
            5 => {
                let dflt = library_prompt(wp);
                Outcome::Replace(crate::fileprompt::FilePrompt::new(Prompt::new("Filename:", &dflt, move |wp, s| {
                    if let Some(s) = s.filter(|s| !s.trim().is_empty()) {
                        let p = wp.resolve_path(s.trim());
                        if let Err(e) = save_library_with(&p, &wp.ed_ref().doc.styles, &wp.ed_ref().doc) {
                            wp.flash(&format!("ERROR: {e}"));
                        }
                    }
                    Some(styles_list(sel))
                }), "styles").title("Save Styles"))
            }
            6 => Outcome::Replace(crate::fileprompt::FilePrompt::new(Prompt::new("Filename:", "", move |wp, s| {
                if let Some(s) = s.filter(|s| !s.trim().is_empty()) {
                    let p = wp.resolve_path(s.trim());
                    return retrieve(wp, &p, sel);
                }
                Some(styles_list(sel))
            }), "styles").title("Retrieve Styles")),
            styles62::COPY => {
                let marked = view(|v| v.marked.clone());
                match row {
                    _ if !marked.is_empty() => styles62::copy(marked, sel),
                    Some(l) => styles62::copy(vec![l.style.name], sel),
                    None => Outcome::Keep,
                }
            }
            OPTIONS => Outcome::Replace(styles62::options()),
            MARK => {
                if let Some(n) = self.name(wp) {
                    view(|v| match v.marked.iter().position(|m| *m == n) {
                        Some(p) => {
                            v.marked.remove(p);
                        }
                        None => v.marked.push(n),
                    });
                    self.sel = (self.sel + 1).min(Self::count(wp).saturating_sub(1));
                }
                Outcome::Keep
            }
            k @ FROM..=NEXT_SRC => {
                let to = match k {
                    NEXT_SRC => Src::ALL[(Src::ALL.iter().position(|s| *s == src()).unwrap_or(0) + 1) % 3],
                    k => Src::ALL[k - FROM],
                };
                switch(wp, to);
                self.sel = 0;
                Outcome::Keep
            }
            _ => {
                match default_library(wp) {
                    Some(p) => match load_library_with(&p) {
                        Ok(lib) => {
                            merge_library(wp, lib, true);
                            let e = wp.ed();
                            e.modified = true;
                            e.relayout();
                        }
                        Err(e) => wp.flash(&format!("ERROR: {e}")),
                    },
                    None => wp.flash("ERROR: No style library set (Setup, Location of Files)"),
                }
                Outcome::Keep
            }
        }
    }
}

fn retrieve(wp: &mut Wp, p: &std::path::Path, sel: usize) -> Next {
    match load_library_with(p) {
        Ok(lib) => {
            let clash = lib.styles.iter().any(|s| wp.ed_ref().doc.styles.iter().any(|x| x.name == s.name));
            if clash {
                return Some(YesNo::new("Replace Existing Styles?", false, move |wp, yes| {
                    merge_library(wp, lib, yes);
                    let e = wp.ed();
                    e.modified = true;
                    e.relayout();
                    Some(styles_list(sel))
                }) as Box<dyn Screen>);
            }
            merge_library(wp, lib, false);
            let e = wp.ed();
            e.modified = true;
            e.relayout();
        }
        Err(e) => wp.flash(&format!("ERROR: File not found — {e}")),
    }
    Some(styles_list(sel))
}

/// 5 Delete: 1 Leaving Codes (the style's codes replace its style codes),
/// 2 Including Codes (style codes removed), 3 Definition Only.
pub(crate) fn delete_style(wp: &mut Wp, name: &str, how: usize) {
    let e = wp.ed();
    let Some(pos) = e.doc.styles.iter().position(|s| s.name == name) else { return };
    // (the codes it stands for: with those of the styles it is based on)
    let (on, off) = (on_els(&e.doc, &e.doc.styles[pos]), off_els(&e.doc, &e.doc.styles[pos]));
    e.doc.styles.remove(pos);
    for s in e.doc.styles.iter_mut() {
        if s.based == name {
            s.based.clear();
        }
        if s.link == name {
            s.link.clear();
        }
    }
    if how < 2 {
        let mut out = Vec::with_capacity(e.doc.els.len());
        for el in e.doc.els.drain(..) {
            match &el {
                El::Code(Code::StyleOn(n) | Code::OpenStyle(n)) if n == name => {
                    if how == 0 {
                        out.extend(on.iter().cloned());
                    }
                }
                El::Code(Code::StyleOff(n)) if n == name => {
                    if how == 0 {
                        out.extend(off.iter().cloned());
                    }
                }
                _ => out.push(el),
            }
        }
        e.doc.els = out;
        e.cursor = e.cursor.min(e.doc.els.len());
    }
    e.modified = true;
    e.relayout();
}

impl Screen for StylesList {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = Self::count(wp);
        if let Some(s) = self.search.as_mut() {
            match i {
                Input::Char(c) => {
                    s.push(*c);
                    let low = s.to_lowercase();
                    if let Some(k) = rows(wp).iter().position(|x| x.style.name.to_lowercase().starts_with(&low)) {
                        self.sel = k;
                    }
                }
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                _ => self.search = None,
            }
            return Outcome::Keep;
        }
        if crate::dlg::on() {
            // Tab and Shift-Tab between the list and Close; on Close the
            // arrows too, and Enter or Space closes
            let on_close = self.focus.is(1);
            if (on_close || matches!(i, Input::Func(Func::Tab | Func::MarRel))) && self.focus.key(i, 2) {
                return Outcome::Keep;
            }
            match i {
                Input::Func(Func::Enter) | Input::Char(' ') if on_close => return Outcome::Close,
                Input::Char(' ') => return self.act(wp, 0),
                _ => {}
            }
        }
        // (5.1) Home,Up / Home,Down: the first / last style on the screen
        // or a screen further; Home,Home,Up / Down: the first / last style
        let vis = list_rows(wp.rows);
        if !crate::dlg::on() {
            match self.homes.key(i) {
                crate::homenav::Step::Wait => return Outcome::Keep,
                crate::homenav::Step::Go(nav) => {
                    let top = shown_top(self.top, self.sel, vis);
                    (self.sel, self.top) = crate::homenav::apply1(nav, self.sel, top, n, vis);
                    return Outcome::Keep;
                }
                crate::homenav::Step::Pass => {}
            }
        }
        let out = self.input_keys(wp, i, n);
        self.top = shown_top(self.top, self.sel, vis);
        out
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        self.focus = crate::dlg::Focus::new(0);
        if double { self.act(wp, 0) } else { Outcome::Keep }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.draw_list(wp, g)
    }
}

/// The rows of the 5.1 Styles list on a screen of `rows` lines.
fn list_rows(rows: usize) -> usize {
    rows.saturating_sub(5).max(1)
}

/// The first row shown: `top` moved as little as needed for `sel` to be in sight.
fn shown_top(top: usize, sel: usize, vis: usize) -> usize {
    crate::homenav::in_sight(top, sel, vis)
}

impl StylesList {
    fn input_keys(&mut self, wp: &mut Wp, i: &Input, n: usize) -> Outcome {
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            // (5.1: the Delete key is choice 5 Delete, measured on the real 5.1)
            Input::Func(Func::Del) if !crate::dlg::on() => return self.act(wp, 4),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(15),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + 15).min(n.saturating_sub(1)),
            Input::Func(Func::Enter) => return self.act(wp, 0),
            Input::Func(Func::Exit | Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Char('0') | Input::Char(' ') => return Outcome::Close,
            // the 6.x interface numbers the choices its own way
            Input::Char(c) if crate::dlg::on() => match styles62::list_key(*c) {
                Some(styles62::SEARCH) => self.search = Some(String::new()),
                Some(k) => return self.act(wp, k),
                None => {}
            },
            Input::Char('n' | 'N') => self.search = Some(String::new()),
            // extras: L the list's source, P Copy (also to a library)
            Input::Char(c @ ('l' | 'L' | 'p' | 'P')) if !crate::dlg::hidden("Styles", c.to_ascii_uppercase()) => {
                return self.act(wp, if c.eq_ignore_ascii_case(&'l') { NEXT_SRC } else { styles62::COPY });
            }
            Input::Char(c) => {
                let k = c.to_digit(10).map(|d| d as usize).filter(|d| (1..=8).contains(d)).map(|d| d - 1).or_else(|| {
                    let lc = c.to_ascii_lowercase();
                    MENU.iter().position(|m| m.split('~').nth(1).and_then(|x| x.chars().next()).map(|x| x.to_ascii_lowercase()) == Some(lc))
                });
                if let Some(k) = k {
                    return self.act(wp, k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw_list(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 14 {
            return self.draw62(wp, g);
        }
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        g.clear(st);
        g.text(0, 0, "Styles", wp.strong());
        if !crate::dlg::hidden("Styles", 'L') {
            let c = g.text(30, 0, "L ", wp.strong());
            let c = g.text_mn(c, 0, "~List from: ", st, hi);
            let c = g.text(c, 0, src().name(), wp.strong());
            wp.hit(0, 30, c, HitAction::Input(Input::Char('l')));
            let c = g.text(c + 3, 0, "P ", wp.strong());
            let e = g.text_mn(c, 0, "Co~py", st, hi);
            wp.hit(0, c - 2, e, HitAction::Input(Input::Char('p')));
        }
        g.text(0, 2, "  Name         Type     Description", wp.strong());
        let list = rows(wp);
        let marked = view(|v| v.marked.clone());
        let rows = list_rows(g.rows);
        let top = shown_top(self.top, self.sel, rows);
        for (r, (k, l)) in list.iter().enumerate().skip(top).take(rows).enumerate() {
            let (row, s) = (3 + r, &l.style);
            let star = if marked.contains(&s.name) { "* " } else { "  " };
            let line = format!("{star}{:<13}{:<9}{}", s.name.chars().take(12).collect::<String>(), s.kind.name(), s.description);
            let line: String = line.chars().take(g.cols).collect();
            let style = if k == self.sel { wp.theme.block } else { st };
            if k == self.sel {
                g.fill_row(row, 2, 2 + 11 + 9 + 2 + s.description.chars().count().max(12), ' ', style);
            }
            g.text(0, row, &line, style);
            wp.hit(row, 0, g.cols, HitAction::Select(k));
        }
        let fr = g.rows - 1;
        if let Some(s) = &self.search {
            let c = g.text(0, fr, "(Name Search; Enter or arrows to Exit) ", st);
            let c = g.text(c, fr, s, st);
            g.cursor = Some((c, fr));
            return;
        }
        let mut c = 0;
        for (k, it) in MENU.iter().enumerate() {
            let c0 = c;
            c = g.text(c, fr, &format!("{} ", k + 1), hi);
            c = g.text_mn(c, fr, it, st, hi);
            wp.hit(fr, c0, c, HitAction::Input(Input::Char(char::from_digit(k as u32 + 1, 10).unwrap())));
            if k + 1 < MENU.len() {
                c = g.text(c, fr, "; ", st);
            }
        }
        let c = g.text_answer(c, fr, "1", st, wp.strong());
        g.cursor = Some((c - 1, fr));
    }
}

// ----------------------------------------------------- Styles: Edit

struct StyleEdit {
    /// The style: its place in the list's source (`source`).
    idx: usize,
    /// (field 1 = name, 3 = description, text)
    editing: Option<(u8, String)>,
    /// 6.x, 5 Show Style Off Codes: the contents box shows the off codes too.
    show_off: bool,
    /// 6.x: the place with the focus, by its key in the box ('1' … '6',
    /// 'b'; 'k' OK, 'x' Cancel).
    focus: char,
}

const VAL_COL: usize = 27;

/// What Enter does, as the edit screens show it.
fn enter_text(s: &StyleDef) -> String {
    if s.link.is_empty() { s.enter.name().to_string() } else { format!("Link: {}", s.link) }
}

pub(crate) fn rename_style(doc: &mut Document, old: &str, new: &str) {
    if old.is_empty() || old == new {
        return;
    }
    for e in doc.els.iter_mut() {
        if let El::Code(Code::StyleOn(n) | Code::StyleOff(n) | Code::OpenStyle(n)) = e {
            if n == old {
                *n = new.to_string();
            }
        }
    }
    rename_refs(&mut doc.styles, old, new);
}

/// The styles based on or linked to `old` are so to `new`.
fn rename_refs(styles: &mut [StyleDef], old: &str, new: &str) {
    for s in styles.iter_mut() {
        if s.based == old {
            s.based = new.to_string();
        }
        if s.link == old {
            s.link = new.to_string();
        }
    }
}

impl StyleEdit {
    fn new(idx: usize) -> Box<StyleEdit> {
        Box::new(StyleEdit { idx, editing: None, show_off: false, focus: 'k' })
    }

    fn style(&self, wp: &Wp) -> Option<StyleDef> {
        source(wp).get(self.idx).cloned()
    }

    /// Change the style being edited.
    fn set(wp: &mut Wp, idx: usize, f: impl FnOnce(&mut StyleDef)) {
        change(wp, |v| {
            if let Some(s) = v.get_mut(idx) {
                f(s);
            }
        });
    }

    fn close(&self, wp: &mut Wp) -> Outcome {
        let idx = self.idx;
        let name = self.style(wp).map(|s| s.name).unwrap_or_default();
        change(wp, |v| {
            if name.trim().is_empty() {
                if idx < v.len() {
                    v.remove(idx);
                }
            } else {
                sys::sort(v);
            }
        });
        if name.trim().is_empty() {
            return Outcome::Replace(styles_list(idx.saturating_sub(1)));
        }
        if src() == Src::Document {
            wp.ed().relayout();
        }
        Outcome::Replace(list_at(wp, &name))
    }

    /// The name or description being typed, taken (false: a name that
    /// another style has, which is not taken).
    fn commit(&mut self, wp: &mut Wp) -> bool {
        let idx = self.idx;
        let Some((field, text)) = self.editing.take() else { return true };
        let text = text.trim().to_string();
        if field == 1 {
            let list = source(wp);
            if !text.is_empty() && list.iter().enumerate().any(|(k, s)| k != idx && s.name == text) {
                wp.flash("ERROR: Duplicate style name");
                return false;
            }
            let old = list.get(idx).map(|s| s.name.clone()).unwrap_or_default();
            if src() == Src::Document && !old.is_empty() && old != text {
                let e = wp.ed();
                rename_style(&mut e.doc, &old, &text);
                e.modified = true;
            }
            change(wp, |v| {
                if !old.is_empty() {
                    rename_refs(v, &old, &text);
                }
                if let Some(s) = v.get_mut(idx) {
                    s.name = text;
                }
            });
        } else {
            Self::set(wp, idx, |s| s.description = text);
        }
        true
    }

    /// 6.x: the places of the box that take the focus, in their order.
    fn places(&self, wp: &Wp) -> Vec<char> {
        let mut v = vec!['1', '2', '3'];
        if !crate::dlg::hidden("Styles: Edit", 'B') {
            v.push('b');
        }
        v.extend(['4', '5']);
        if self.style(wp).is_some_and(|s| s.kind != StyleKind::Open) {
            v.push('6');
        }
        v.extend(['k', 'x']);
        v
    }

    fn edit_codes(&self, wp: &mut Wp) {
        let Some(st) = self.style(wp) else { return };
        let from = src();
        // (the menus go; a footnote's or header's screen, which holds the
        // document, stays under the style's codes)
        wp.close_menus();
        crate::subedit::open(wp, "Style", style_edit_els(&st), true, move |wp, els| {
            // the style by its name (its place in the list may differ now),
            // in the list it came from (a list opened in the codes starts
            // with the document's)
            if src() != from {
                view(|v| {
                    v.src = from;
                    v.marked.clear();
                });
                reload(wp);
            }
            let Some(idx) = source(wp).iter().position(|s| s.name == st.name) else {
                wp.push(styles_list(0));
                return;
            };
            Self::set(wp, idx, |s| set_style_els(s, els));
            wp.push(list_at(wp, &st.name));
            wp.push(StyleEdit::new(idx));
        });
    }

    /// B Based On: the name of another style (empty: none).
    fn based_on(&self, wp: &Wp) -> Outcome {
        let Some(st) = self.style(wp) else { return Outcome::Keep };
        let show_off = self.show_off;
        Outcome::Replace(Prompt::new("Based On (style name, empty for none):", &st.based, move |wp, s| {
            if let Some(base) = s {
                if let Err(e) = change(wp, |v| sys::set_based(v, &st.name, &base)) {
                    wp.flash(&format!("ERROR: {e}"));
                }
            }
            let idx = source(wp).iter().position(|s| s.name == st.name).unwrap_or(0);
            Some(Box::new(StyleEdit { idx, editing: None, show_off, focus: 'b' }) as Box<dyn Screen>)
        }))
    }

    /// Enter Key Action, the fourth choice: off, and the style named on.
    fn link_to(wp: &Wp, idx: usize) -> Next {
        let cur = source(wp).get(idx).map(|s| s.link.clone()).unwrap_or_default();
        Some(Prompt::new("Link to style:", &cur, move |wp, s| {
            if let Some(n) = s.map(|s| s.trim().to_string()) {
                if !n.is_empty() && !source(wp).iter().any(|s| s.name == n) && sys::system_style(&n).is_none() {
                    wp.flash(&format!("ERROR: Style not found: {n}"));
                } else {
                    let from = sys::system_style(&n);
                    change(wp, |v| {
                        if let (Some(b), false) = (from, v.iter().any(|s| s.name == n)) {
                            v.push(b);
                        }
                        if let Some(s) = v.get_mut(idx) {
                            s.enter = EnterAction::Off;
                            s.link = n.clone();
                        }
                    });
                }
            }
            None
        }))
    }
}

impl Screen for StyleEdit {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let idx = self.idx;
        // 6.x: Tab, Shift-Tab (and the arrows outside a text) move the focus;
        // a text it comes to is being typed at once, as in 6.2
        if crate::dlg::on() {
            let step = match i {
                Input::Func(Func::Tab | Func::Down) => Some(true),
                Input::Func(Func::MarRel | Func::Up) => Some(false),
                _ if self.editing.is_none() => crate::dlg::focus_step(i),
                _ => None,
            };
            if let Some(fwd) = step {
                if self.editing.is_some() && !self.commit(wp) {
                    return Outcome::Keep;
                }
                let places = self.places(wp);
                let at = places.iter().position(|p| *p == self.focus).unwrap_or(0);
                self.focus = places[crate::dlg::step(at, places.len(), fwd)];
                if matches!(self.focus, '1' | '2') {
                    return self.input(wp, &Input::Char(self.focus));
                }
                return Outcome::Keep;
            }
            if self.editing.is_none() && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && !matches!(self.focus, 'k' | 'x') {
                return self.input(wp, &Input::Char(self.focus));
            }
            if let Input::Char(c) = i {
                if self.editing.is_none() && self.places(wp).contains(&c.to_ascii_lowercase()) && !matches!(c, 'k' | 'x' | 'K' | 'X') {
                    self.focus = c.to_ascii_lowercase();
                }
            }
        }
        if let Some((_, text)) = self.editing.as_mut() {
            match i {
                Input::Char(c) => text.push(*c),
                Input::Func(Func::Backspace) => {
                    text.pop();
                }
                Input::Func(Func::Enter | Func::Exit) => {
                    self.commit(wp);
                }
                Input::Func(Func::Cancel | Func::Esc) => self.editing = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        let key = match i {
            Input::Char(c) if crate::dlg::on() => match styles62::edit_key(*c) {
                Some(k) => k,
                None => return Outcome::Keep,
            },
            Input::Char(c) => c.to_ascii_lowercase(),
            Input::Func(Func::Exit | Func::Cancel | Func::Enter | Func::Esc) => '0',
            // (5.1: any other key goes back as Space, measured: Alt-F8, Ctrl-F4)
            _ if crate::screens::leaves_51(i) => ' ',
            _ => return Outcome::Keep,
        };
        let paired = self.style(wp).is_some_and(|s| s.kind != StyleKind::Open);
        match key {
            '1' | 'n' => {
                let v = self.style(wp).map(|s| s.name.clone()).unwrap_or_default();
                self.editing = Some((1, v));
            }
            '2' | 't' => {
                return Outcome::Push({
                    // 6.x: paragraph, character and open styles; 5.1: paired,
                    // open and outline, the paragraph style as an extra
                    let (labels, kinds): (&[&str], &'static [StyleKind]) = if crate::dlg::on() {
                        (&["~Paragraph", "~Character", "~Open", "Ou~tline"], &[StyleKind::Paragraph, StyleKind::Character, StyleKind::Open, StyleKind::Outline])
                    } else if crate::dlg::extras() {
                        (&["~Paired", "~Open", "Ou~tline", "Pa~ragraph"], &[StyleKind::Paired, StyleKind::Open, StyleKind::Outline, StyleKind::Paragraph])
                    } else {
                        (&["~Paired", "~Open", "Ou~tline"], &[StyleKind::Paired, StyleKind::Open, StyleKind::Outline])
                    };
                    MenuLine::new(labels, move |wp, k| {
                        Self::set(wp, idx, |s| {
                            let kind = kinds[k.min(kinds.len() - 1)];
                            // (a paragraph style goes on with itself after Enter, as in 6.x)
                            if kind == StyleKind::Paragraph && s.kind != StyleKind::Paragraph && s.enter == EnterAction::HRt {
                                s.enter = EnterAction::OffOn;
                            }
                            if kind == StyleKind::Open && s.kind != StyleKind::Open {
                                s.off.clear();
                            }
                            s.kind = kind;
                        });
                        None
                    })
                    .prefix("Type: ")
                });
            }
            '3' | 'd' => {
                let v = self.style(wp).map(|s| s.description.clone()).unwrap_or_default();
                self.editing = Some((3, v));
            }
            '4' | 'c' => {
                self.edit_codes(wp);
                return Outcome::Close;
            }
            '5' | 'e' if paired => {
                // 6.x and the 5.1 extras: the fourth choice, off and on with another style
                let labels: &[&str] = if crate::dlg::on() {
                    &["Insert a ~Hard Return", "Style O~ff", "Off, Then ~On Again", "Off, Then ~Link to..."]
                } else if crate::dlg::extras() {
                    &["~Hrt", "O~ff", "Off/~On", "~Link"]
                } else {
                    &["~Hrt", "O~ff", "Off/~On"]
                };
                return Outcome::Push(
                    MenuLine::new(labels, move |wp, k| {
                        if k == 3 {
                            return Self::link_to(wp, idx);
                        }
                        Self::set(wp, idx, |s| {
                            s.enter = [EnterAction::HRt, EnterAction::Off, EnterAction::OffOn][k];
                            s.link.clear();
                        });
                        None
                    })
                    .prefix("Enter: ")
                    .title62("Enter Key Action"),
                );
            }
            'b' if !crate::dlg::hidden("Styles: Edit", 'B') => return self.based_on(wp),
            'o' if crate::dlg::on() => self.show_off = !self.show_off,
            '0' | ' ' => return self.close(wp),
            // (5.1: a key that is no choice goes back as Space, measured)
            _ if crate::screens::leaves_51(i) => return self.close(wp),
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 19 {
            return self.draw62(wp, g);
        }
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        g.clear(st);
        g.text(0, 0, "Styles: Edit", wp.strong());
        let s = self.style(wp).unwrap_or_default();
        let paired = s.kind != StyleKind::Open;
        let mut rows: Vec<(char, &str, String)> = vec![
            ('1', "~Name", s.name.clone()),
            ('2', "~Type", s.kind.name().to_string()),
            ('3', "~Description", s.description.clone()),
            ('4', "~Codes", String::new()),
        ];
        if paired {
            rows.push(('5', "~Enter", enter_text(&s)));
        }
        if !crate::dlg::hidden("Styles: Edit", 'B') {
            rows.push(('B', "~Based On", s.based.clone()));
        }
        let mut cursor = None;
        for (k, (key, label, val)) in rows.iter().enumerate() {
            let row = 2 + 2 * k;
            g.text_key(5, row, key, st, hi);
            let end = g.text_mn(9, row, label, st, hi);
            wp.hit(row, 5, end.max(VAL_COL), HitAction::Input(Input::Char(*key)));
            let mut v = val.clone();
            if let Some((f, t)) = &self.editing {
                if (*f == 1 && *key == '1') || (*f == 3 && *key == '3') {
                    v = t.clone();
                    cursor = Some((VAL_COL + v.chars().count(), row));
                }
            }
            g.text(VAL_COL, row, &v, wp.strong());
        }
        // a preview of the codes, like WP's Reveal Codes line
        let preview: String = style_edit_els(&s)
            .iter()
            .map(|e| match e {
                El::Ch(c) => c.to_string(),
                El::Code(Code::Comment(t)) if t.is_empty() => "[Comment]".into(),
                El::Code(c) => crate::reveal::code_text(c),
            })
            .collect();
        let maxw = g.cols.saturating_sub(VAL_COL + 1);
        g.text(VAL_COL, 8, &preview.chars().take(maxw).collect::<String>(), wp.strong());
        let fr = g.rows - 1;
        let c = g.text(0, fr, "Selection: 0", wp.strong());
        g.cursor = cursor.or(Some((c - 1, fr)));
    }
}

// =================================================== Shift-F5 Outline

pub fn outline_menu() -> Box<dyn Screen> {
    // (6.2: its own box)
    if crate::dlg::on() {
        return crate::outline62::open();
    }
    outline_menu_line()
}

/// The Outline menu line (Shift-F5, 4).
pub fn outline_menu_line() -> Box<MenuLine> {
    // 6.x and the 5.1 extras: 6 the list of outline styles
    let items: &[&str] = if crate::dlg::extras() {
        &["~On", "O~ff", "~Move Family", "~Copy Family", "~Delete Family", "Outline ~Style..."]
    } else {
        &["~On", "O~ff", "~Move Family", "~Copy Family", "~Delete Family"]
    };
    MenuLine::new(items, |wp, k| match k {
        5 => Some(outline_list(wp)),
        0 | 1 => {
            wp.ed().insert_code(Code::Outline(k == 0));
            wp.after_edit();
            None
        }
        2 | 3 => {
            let e = wp.ed();
            let Some((s, t)) = family_range(&e.doc, e.cursor) else {
                wp.flash("ERROR: No paragraph number found");
                return None;
            };
            let els = e.doc.els[s..t].to_vec();
            if k == 2 {
                e.delete_range(s, t, false);
            }
            crate::carry::keep_block(wp, els);
            // (it does not go onto the clipboard)
            crate::clipboard::kept_aside();
            wp.after_edit();
            crate::movepend::start(wp, crate::movepend::What::Block);
            None
        }
        _ => {
            if family_range(&wp.ed_ref().doc, wp.ed_ref().cursor).is_none() {
                wp.flash("ERROR: No paragraph number found");
                return None;
            }
            Some(YesNo::new("Delete Outline Family?", false, |wp, yes| {
                if yes {
                    let e = wp.ed();
                    if let Some((s, t)) = family_range(&e.doc, e.cursor) {
                        e.delete_range(s, t, true);
                    }
                    wp.after_edit();
                }
                None
            }) as Box<dyn Screen>)
        }
    })
    .prefix("Outline: ")
}

pub fn para_num_prompt() -> Box<dyn Screen> {
    Prompt::new("Paragraph Level (Press Enter for Automatic): ", "", |wp, s| {
        let s = s?;
        let lvl = s.trim().parse::<u8>().ok().filter(|l| (1..=8).contains(l));
        if !s.trim().is_empty() && lvl.is_none() {
            wp.flash("ERROR: Invalid entry");
            return None;
        }
        wp.ed().insert_code(Code::ParNum(lvl));
        wp.after_edit();
        None
    })
    // (5.1: Space as Enter, measured: it puts in [Par Num:Auto])
    .enter_on(Input::Char(' '))
}

pub fn define_screen(wp: &Wp) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let d = def_at(&e.doc, e.cursor);
    Box::new(Define { orig: d.clone(), def: d, editing: None, ask: None, style: None, back: false })
}

/// Shift-F5, 6 in the 5.1 interface: leaving it goes back to the Shift-F5
/// menu, as in 5.1 (measured: Space, 0, F7, Shift-F5, any other key).
pub fn define_screen_51(wp: &Wp) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let d = def_at(&e.doc, e.cursor);
    Box::new(Define { orig: d.clone(), def: d, editing: None, ask: None, style: None, back: !crate::dlg::on() })
}

struct Define {
    orig: ParNumDef,
    def: ParNumDef,
    /// Editing the outline style of this name (kept in the style list)
    /// instead of putting a code into the text.
    style: Option<(String, Take)>,
    /// (field 1 start / 6 levels / 60 attach / 9 style name, text)
    editing: Option<(u8, String)>,
    /// waiting for Y/N for item 7 or 8
    ask: Option<u8>,
    /// Opened from the Shift-F5 menu of 5.1: leaving goes back to it.
    back: bool,
}

const LVL_COL: usize = 33;

impl Define {
    fn draw_levels(g: &mut Grid, row: usize, items: &[String], st: Style) {
        for (k, s) in items.iter().enumerate() {
            // the number character sits in the level's column
            let off = s.chars().position(|c| "1aAiI".contains(c)).unwrap_or(0);
            let col = (LVL_COL + 6 * k).saturating_sub(off);
            g.text(col, row, s, st);
        }
    }
    fn commit(&mut self, field: u8, text: String) {
        match field {
            1 => self.def.set_start_text(&text),
            6 => {
                let toks: Vec<&str> = text.split_whitespace().collect();
                let attach: Vec<bool> = (0..8).map(|k| level_attached(&self.def.levels[k], k + 1)).collect();
                let mut levels: Vec<NumLevel> = vec![];
                for k in 0..8 {
                    let t = toks.get(k).copied().unwrap_or("");
                    let l = if t.is_empty() {
                        self.def.levels[k].clone()
                    } else {
                        level_from_display(t, k + 1, attach[k], levels.last(), self.def.levels[k].start)
                    };
                    levels.push(l);
                }
                self.def.levels = levels;
                // then the attach flags
                let a: String = (1..8).map(|k| if level_attached(&self.def.levels[k], k + 1) { 'Y' } else { 'N' }).collect();
                self.editing = Some((60, a));
            }
            60 => {
                let flags: Vec<bool> = text.chars().filter(|c| !c.is_whitespace()).map(|c| matches!(c, 'y' | 'Y' | 'j' | 'J')).collect();
                let disp = self.def.display();
                let mut levels: Vec<NumLevel> = vec![self.def.levels[0].clone()];
                for k in 1..8 {
                    let at = flags.get(k - 1).copied().unwrap_or(false);
                    let own = &disp[k];
                    levels.push(level_from_display(own, k + 1, at, levels.last(), self.def.levels[k].start));
                }
                self.def.levels = levels;
            }
            _ => self.def.outline_style = text.trim().to_string(),
        }
    }
}

impl Screen for Define {
    fn full_screen(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(f) = self.ask.take() {
            if let Input::Char(c) = i {
                let yes = matches!(c, 'y' | 'Y' | 'j' | 'J');
                let no = matches!(c, 'n' | 'N');
                if yes || no {
                    if f == 7 {
                        self.def.enter_inserts = yes;
                    } else {
                        self.def.auto_adjust = yes;
                    }
                }
            }
            return Outcome::Keep;
        }
        if let Some((field, text)) = self.editing.as_mut() {
            match i {
                Input::Char(c) => text.push(*c),
                Input::Func(Func::Backspace) => {
                    text.pop();
                }
                Input::Func(Func::Enter | Func::Exit) => {
                    let (f, t) = (*field, text.clone());
                    self.editing = None;
                    self.commit(f, t);
                }
                Input::Func(Func::Cancel | Func::Esc) => self.editing = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        // (the letters marked on the screen choose as the numbers do: they
        // are no keys that leave)
        let by_letter = match i {
            Input::Char(c) if !crate::dlg::on() => "spolbuean".find(c.to_ascii_lowercase()).map(|k| Input::Char(char::from(b'1' + k as u8))),
            _ => None,
        };
        let i = by_letter.as_ref().unwrap_or(i);
        // 5.1: a key that is no choice leaves as Space does
        let space = Input::Char(' ');
        let i = if self.style.is_none() && !matches!(i, Input::Char('0'..='9') | Input::Func(Func::Cancel | Func::Esc)) && crate::screens::leaves_51(i) { &space } else { i };
        match i {
            Input::Char(c @ '2'..='5') => {
                let p = preset(*c as usize - '2' as usize);
                self.def.levels = p.levels.iter().zip(&self.def.levels).map(|(n, o)| NumLevel { start: o.start, ..n.clone() }).collect();
            }
            Input::Char('1') => self.editing = Some((1, self.def.start_text())),
            Input::Char('6') => self.editing = Some((6, self.def.display().join(" "))),
            Input::Char('7') => self.ask = Some(7),
            Input::Char('8') => self.ask = Some(8),
            Input::Char('9') => self.editing = Some((9, self.def.outline_style.clone())),
            Input::Char('0') | Input::Char(' ') | Input::Func(Func::Exit | Func::Enter) if self.style.is_some() => {
                let (name, take) = self.style.clone().unwrap_or((String::new(), Take::Cursor));
                let def = ParNumDef { outline_style: name.clone(), ..self.def.clone() };
                let e = wp.ed();
                if let Some(s) = e.doc.styles.iter_mut().find(|s| s.name == name) {
                    s.on = vec![El::Code(Code::ParNumDef(def))];
                    e.modified = true;
                    e.relayout();
                }
                return Outcome::Replace(outline_list_for(wp, take));
            }
            Input::Char('0') | Input::Char(' ') | Input::Func(Func::Exit | Func::Enter) => {
                if self.def != self.orig {
                    wp.ed().insert_format(Code::ParNumDef(self.def.clone()));
                    wp.after_edit();
                }
                if self.back {
                    return Outcome::Replace(crate::menus::date_menu_line());
                }
                return Outcome::CloseAll;
            }
            Input::Func(Func::Cancel | Func::Esc) if self.style.is_some() => {
                let take = self.style.as_ref().map_or(Take::Cursor, |s| s.1);
                return Outcome::Replace(outline_list_for(wp, take));
            }
            Input::Func(Func::Cancel | Func::Esc) if self.back => return Outcome::Replace(crate::menus::date_menu_line()),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        g.clear(st);
        match &self.style {
            Some((n, _)) => g.text(0, 0, &format!("Outline Style: {n}"), wp.strong()),
            None => g.text(0, 0, "Paragraph Number Definition", wp.strong()),
        };
        let item = |g: &mut Grid, row: usize, key: char, label: &str| {
            g.text_key(5, row, key, st, hi);
            let end = g.text_mn(9, row, label, st, hi);
            wp.hit(row, 5, end.max(30), HitAction::Input(Input::Char(key)));
        };
        let mut cursor = None;
        let edit_val = |f: u8| self.editing.as_ref().filter(|(x, _)| *x == f).map(|(_, t)| t.clone());
        item(g, 2, '1', "~Starting Paragraph Number");
        g.text(11, 3, "(in legal style)", st);
        let sv = edit_val(1).unwrap_or_else(|| self.def.start_text());
        g.text(52, 2, &sv, wp.strong());
        if edit_val(1).is_some() {
            cursor = Some((52 + sv.chars().count(), 2));
        }
        g.text(51, 4, "Levels", st);
        g.text(0, 5, &format!("{:LVL_COL$}1     2     3     4     5     6     7     8", ""), st);
        for (k, (label, row)) in [("~Paragraph", 6), ("~Outline", 7), ("~Legal (1.1.1)", 8), ("~Bullets", 9)].iter().enumerate() {
            item(g, *row, char::from_digit(k as u32 + 2, 10).unwrap(), label);
            Self::draw_levels(g, *row, &preset(k).display(), st);
        }
        item(g, 10, '6', "~User-defined");
        g.text(5, 12, "Current Definition", st);
        match edit_val(6) {
            Some(t) => {
                g.text(LVL_COL, 12, &t, wp.strong());
                cursor = Some((LVL_COL + t.chars().count(), 12));
            }
            None => Self::draw_levels(g, 12, &self.def.display(), st),
        }
        g.text(5, 13, "Attach Previous Level", st);
        match edit_val(60) {
            Some(t) => {
                g.text(LVL_COL + 6, 13, &t, wp.strong());
                cursor = Some((LVL_COL + 6 + t.chars().count(), 13));
            }
            None => {
                for k in 1..8 {
                    let yes = level_attached(&self.def.levels[k], k + 1);
                    g.text(LVL_COL + 6 * k, 13, if yes { "Yes" } else { "No" }, wp.strong());
                }
            }
        }
        item(g, 15, '7', "~Enter Inserts Paragraph Number");
        g.text(52, 15, if self.def.enter_inserts { "Yes" } else { "No" }, wp.strong());
        item(g, 17, '8', "~Automatically Adjust to Current Level");
        g.text(52, 17, if self.def.auto_adjust { "Yes" } else { "No" }, wp.strong());
        item(g, 19, '9', "Outline Style ~Name");
        let on = edit_val(9).unwrap_or_else(|| self.def.outline_style.clone());
        g.text(52, 19, &on, wp.strong());
        if edit_val(9).is_some() {
            cursor = Some((52 + on.chars().count(), 19));
        }
        let fr = g.rows - 1;
        let c = match (self.ask, &self.editing) {
            (Some(_), _) => g.text_mn(0, fr, "~No (~Yes) ", st, hi),
            (_, Some((6, _))) => g.text(0, fr, "Levels 1-8, separated by spaces (1 a A i I = numbers, other = bullet)", st),
            (_, Some((60, _))) => g.text(0, fr, "Attach previous level (Y/N for levels 2-8)", st),
            _ => g.text(0, fr, "Selection: 0", wp.strong()),
        };
        g.cursor = cursor.or(Some((c.saturating_sub(1), fr)));
    }
}

// =================================================== Outline Styles

/// The outline styles: those of the document's style list, then the
/// predefined ones it has none of; (name, description, predefined).
fn outline_rows(doc: &Document) -> Vec<(String, String, bool)> {
    let mut v: Vec<(String, String, bool)> = sys::user_outlines(&doc.styles).iter().map(|s| (s.name.clone(), s.description.clone(), false)).collect();
    for (n, d) in sys::OUTLINES {
        if !v.iter().any(|x| x.0 == n) {
            v.push((n.into(), d.into(), true));
        }
    }
    v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    v
}

/// The name of the outline style in effect at the cursor.
fn outline_in_use(wp: &Wp) -> String {
    let e = wp.ed_ref();
    sys::outline_name(&def_at(&e.doc, e.cursor))
}

/// What Select in the list of outline styles does with the style.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Take {
    /// Its `[Par Num Def]` goes in at the cursor (5.1).
    Cursor,
    /// Begin New Outline of the Outline box of 6.2.
    Begin,
    /// Outline Style there: the outline the cursor is in changes.
    Whole,
}

/// Shift-F5, Outline, 6 Outline Style: the list, the bar on the style in use.
pub fn outline_list(wp: &Wp) -> Box<dyn Screen> {
    outline_list_for(wp, Take::Cursor)
}

pub fn outline_list_for(wp: &Wp, take: Take) -> Box<dyn Screen> {
    let cur = if take == Take::Cursor { outline_in_use(wp) } else { crate::outline62::style_name(wp) };
    Box::new(OutlineList { take, sel: outline_rows(&wp.ed_ref().doc).iter().position(|r| r.0 == cur).unwrap_or(0), focus: crate::dlg::Focus::new(0) })
}

/// The outline style `name` of the document's style list (a predefined
/// one is copied in), its numbers edited on the Paragraph Number
/// Definition screen.
fn define_style(wp: &mut Wp, name: &str, def: ParNumDef, take: Take) -> Box<dyn Screen> {
    let e = wp.ed();
    if !e.doc.styles.iter().any(|s| s.name == name) {
        let description = sys::OUTLINES.iter().find(|o| o.0 == name).map(|o| o.1.to_string()).unwrap_or_default();
        e.doc.styles.push(StyleDef { name: name.into(), kind: StyleKind::Outline, description, on: vec![El::Code(Code::ParNumDef(def.clone()))], ..Default::default() });
        sys::sort(&mut e.doc.styles);
        e.modified = true;
    }
    Box::new(Define { orig: def.clone(), def, editing: None, ask: None, style: Some((name.into(), take)), back: false })
}

struct OutlineList {
    take: Take,
    sel: usize,
    /// (6.x) the list (0), the four choices, Close
    focus: crate::dlg::Focus,
}

const OUTLINE_KEYS: [(char, &str); 4] = [('1', "~Select"), ('2', "~Create..."), ('3', "~Edit..."), ('4', "~Delete...")];

impl OutlineList {
    fn act(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        let row = outline_rows(&wp.ed_ref().doc).get(self.sel).cloned();
        let take = self.take;
        match (k, row) {
            (0, Some((name, ..))) => {
                let Some(def) = sys::user_outline(&wp.ed_ref().doc.styles, &name).or_else(|| sys::outline_def(&name)) else { return Outcome::Keep };
                match self.take {
                    Take::Cursor => {
                        wp.ed().insert_format(Code::ParNumDef(def));
                        wp.after_edit();
                    }
                    Take::Begin => crate::outline62::begin(wp, def),
                    Take::Whole => crate::outline62::restyle(wp, def),
                }
                Outcome::CloseAll
            }
            (1, _) => Outcome::Replace(Prompt::new("Outline Style Name:", "", move |wp, s| {
                let name = s.map(|s| s.trim().to_string()).unwrap_or_default();
                let doc = &wp.ed_ref().doc;
                if name.is_empty() || outline_rows(doc).iter().any(|r| r.0 == name) || find_style(doc, &name).is_some() {
                    if !name.is_empty() {
                        wp.flash("ERROR: Duplicate style name");
                    }
                    return Some(outline_list_for(wp, take));
                }
                let def = ParNumDef { outline_style: name.clone(), ..def_at(doc, wp.ed_ref().cursor) };
                Some(define_style(wp, &name, def, take))
            })),
            (2, Some((name, ..))) => {
                let def = sys::user_outline(&wp.ed_ref().doc.styles, &name).or_else(|| sys::outline_def(&name)).unwrap_or_else(default_def);
                Outcome::Replace(define_style(wp, &name, def, take))
            }
            (3, Some((_, _, true))) => {
                wp.flash("ERROR: A predefined outline style cannot be deleted");
                Outcome::Keep
            }
            (3, Some((name, ..))) => Outcome::Replace(YesNo::new(&format!("Delete the outline style {name}?"), false, move |wp, yes| {
                if yes {
                    let e = wp.ed();
                    e.doc.styles.retain(|s| s.name != name);
                    e.modified = true;
                    e.relayout();
                }
                Some(outline_list_for(wp, take))
            })),
            _ => Outcome::Keep,
        }
    }
}

impl Screen for OutlineList {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = outline_rows(&wp.ed_ref().doc).len();
        // 6.x: Tab leaves the list (where Up and Down stay its own) for
        // the choices and Close; Enter or Space acts on the focus
        if crate::dlg::on() {
            let list = self.focus.at == 0 && matches!(i, Input::Func(Func::Up | Func::Down));
            if !list && self.focus.key(i, OUTLINE_KEYS.len() + 2) {
                return Outcome::Keep;
            }
            match (i, self.focus.at) {
                (Input::Func(Func::Enter) | Input::Char(' '), 0) => {}
                (Input::Func(Func::Enter) | Input::Char(' '), k) if k <= OUTLINE_KEYS.len() => return self.act(wp, k - 1),
                (Input::Func(Func::Enter) | Input::Char(' '), _) => return Outcome::Close,
                _ => {}
            }
        }
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::Enter) => return self.act(wp, 0),
            Input::Func(Func::Exit | Func::Cancel | Func::Esc) | Input::Char('0' | ' ') => return Outcome::Close,
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                if let Some(k) = OUTLINE_KEYS.iter().position(|(key, l)| *key == lc || crate::dlg::mnemonic(if *key == '1' { crate::dlg::by_ui("Se~lect", l) } else { l }) == Some(lc)) {
                    return self.act(wp, k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        self.focus = crate::dlg::Focus::new(0);
        if double { self.act(wp, 0) } else { Outcome::Keep }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let rows = outline_rows(&wp.ed_ref().doc);
        let cur = if self.take == Take::Cursor { outline_in_use(wp) } else { crate::outline62::style_name(wp) };
        if crate::dlg::on() && g.rows >= 14 {
            use crate::dlg;
            let (w, h) = (78.min(g.cols), 22.min(g.rows.saturating_sub(2)));
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, "Outline Style List");
            g.text(x + 3, y + 1, &format!("In use at the cursor: {cur}"), dlg::BOX);
            let (lx, lw, vis) = (x + 2, w - 4, h.saturating_sub(9).max(1));
            dlg::inner(g, lx, y + 3, lw, vis + 2, "");
            g.text(lx + 2, y + 3, "Name", dlg::BOX);
            g.text(lx + 16, y + 3, "Type", dlg::BOX);
            g.text(lx + 28, y + 3, "Description", dlg::BOX);
            let top = if self.sel >= vis { self.sel + 1 - vis } else { 0 };
            for (r, (k, (name, d, pre))) in rows.iter().enumerate().skip(top).take(vis).enumerate() {
                let row = y + 4 + r;
                let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
                g.fill_row(row, lx + 1, lx + lw - 1, ' ', st);
                let line = format!(" {:<13}{}{:<12}{d}", name.chars().take(12).collect::<String>(), if *pre { '•' } else { ' ' }, "Outline");
                g.text(lx + 1, row, &line.chars().take(lw.saturating_sub(2)).collect::<String>(), st);
                wp.hit(row, lx + 1, lx + lw - 1, HitAction::Select(k));
            }
            for (k, (key, label)) in OUTLINE_KEYS.iter().enumerate() {
                dlg::choice(wp, g, x + [3, 16][k / 2], y + vis + 5 + k % 2, *key, label, k == 0);
                if self.focus.is(k + 1) {
                    dlg::label(g, x + [6, 19][k / 2], y + vis + 5 + k % 2, label, true);
                }
            }
            g.text(x + 23, y + h - 2, "• predefined", dlg::BOX);
            let close = OUTLINE_KEYS.len() + 1;
            dlg::button(wp, g, x + w - 12, y + h - 2, "Close", self.focus.is(close), Input::Func(Func::Exit));
            g.cursor = Some(match self.focus.at {
                0 => (lx + 2, y + 4 + self.sel.saturating_sub(top)),
                k if k == close => (x + w - 11, y + h - 2),
                k => (x + [6, 19][(k - 1) / 2], y + vis + 5 + (k - 1) % 2),
            });
            return;
        }
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, "Outline Styles", wp.strong());
        g.text(40, 0, &format!("In use: {cur}"), st);
        g.text(0, 2, "  Name         Description", wp.strong());
        let vis = g.rows.saturating_sub(5).max(1);
        let top = if self.sel >= vis { self.sel + 1 - vis } else { 0 };
        for (r, (k, (name, d, pre))) in rows.iter().enumerate().skip(top).take(vis).enumerate() {
            let line: String = format!("  {:<12}{}{d}", name.chars().take(12).collect::<String>(), if *pre { '*' } else { ' ' }).chars().take(g.cols).collect();
            g.text(0, 3 + r, &line, if k == self.sel { wp.theme.block } else { st });
            wp.hit(3 + r, 0, g.cols, HitAction::Select(k));
        }
        let fr = g.rows - 1;
        let line = format!("* Predefined;  1 {}; 2 ~Create; 3 ~Edit; 4 ~Delete: 1", crate::dlg::by_ui("Se~lect", "~Select"));
        let c = g.text_menu(0, fr, &line, st, wp.theme.bold);
        g.cursor = Some((c - 1, fr));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wp() -> Wp {
        let mut wp = Wp::new(80, 25);
        wp.settings.style_library = Some(PathBuf::from("/nonexistent/x.sty"));
        wp
    }

    fn keys(wp: &mut Wp, ks: &[Input]) {
        for k in ks {
            wp.input(k.clone());
        }
    }

    fn typed(s: &str) -> Vec<Input> {
        s.chars().map(Input::Char).collect()
    }

    #[test]
    fn the_outline_style_list_of_6_2_has_a_focus() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = wp();
        let s = outline_list(&wp);
        wp.push(s);
        let bg = |wp: &Wp, line_has: &str, w: &str| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
            let (row, l) = rows.iter().enumerate().find(|(_, l)| l.contains(line_has)).unwrap();
            g.cells[row * g.cols + l[..l.find(w).unwrap()].chars().count() + 1].bg
        };
        // the list keeps Up and Down; Tab: 1 Select, 2 Create, ... Close
        keys(&mut wp, &[Input::Func(Func::Down), Input::Func(Func::Tab)]);
        assert_eq!(bg(&wp, "1.→Select", "Select"), crate::dlg::SEL.bg);
        keys(&mut wp, &[Input::Func(Func::MarRel), Input::Func(Func::MarRel)]);
        assert_eq!(bg(&wp, " Close ", " Close "), crate::dlg::SEL.bg);
        // Enter on Close
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        assert!(!wp.has_screens());
        // Enter on Select takes the row the list stands on (the one after the style in use)
        let rows = outline_rows(&wp.ed_ref().doc);
        let cur = outline_in_use(&wp);
        let k = rows.iter().position(|r| r.0 == cur).unwrap_or(0);
        let s = outline_list(&wp);
        wp.push(s);
        keys(&mut wp, &[Input::Func(Func::Down), Input::Func(Func::Tab), Input::Char(' ')]);
        assert!(!wp.has_screens());
        let want = rows[(k + 1).min(rows.len() - 1)].0.clone();
        assert!(matches!(&wp.ed_ref().doc.els[..], [El::Code(Code::ParNumDef(d))] if sys::outline_name(d) == want), "{:?}", wp.ed_ref().doc.els);
        crate::dlg::set(false);
    }

    #[test]
    fn create_and_apply_style() {
        let mut wp = wp();
        wp.edit_func(Func::Style, 0);
        let mut k = vec![Input::Char('3'), Input::Char('1')];
        k.extend(typed("Zitat"));
        k.push(Input::Func(Func::Enter));
        k.push(Input::Char('3'));
        k.extend(typed("Quote"));
        k.push(Input::Func(Func::Enter));
        k.push(Input::Char('5'));
        k.push(Input::Char('2')); // Enter: Off
        keys(&mut wp, &k);
        assert_eq!(wp.ed_ref().doc.styles[0].name, "Zitat");
        assert_eq!(wp.ed_ref().doc.styles[0].enter, EnterAction::Off);
        // set its codes directly (the Codes screen is a sub-editor)
        wp.ed().doc.styles[0].on = vec![El::Code(Code::AttrOn(Attr::Italic))];
        wp.ed().doc.styles[0].off = vec![El::Code(Code::AttrOff(Attr::Italic)), El::Code(Code::HRt)];
        keys(&mut wp, &[Input::Func(Func::Exit), Input::Char('1')]);
        assert!(!wp.has_screens());
        keys(&mut wp, &typed("Hallo"));
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        keys(&mut wp, &typed("Text"));
        let els = &wp.ed_ref().doc.els;
        assert_eq!(els[0], El::Code(Code::StyleOn("Zitat".into())));
        assert_eq!(els[6], El::Code(Code::StyleOff("Zitat".into())));
        assert_eq!(wp.ed_ref().doc.plain_text(0, els.len()), "HalloText");
        let l = &wp.ed_ref().layout;
        assert_eq!(l.lines.len(), 2);
        assert!(l.lines[0].cells[0].attrs.has(Attr::Italic));
        assert!(!l.lines[1].cells[0].attrs.has(Attr::Italic));
    }

    /// An attribute turned on before the comment of a paired style is
    /// kept: its off code goes behind the comment.
    #[test]
    fn attributes_typed_into_a_paired_style_are_kept() {
        for second in [false, true] {
            let mut wp = wp();
            wp.edit_func(Func::Style, 0);
            let mut k = vec![Input::Char('3'), Input::Char('1')];
            k.extend(typed("Fett"));
            k.extend([Input::Func(Func::Enter), Input::Char('4'), Input::Func(Func::Home), Input::Func(Func::Home), Input::Func(Func::Up), Input::Func(Func::Bold)]);
            if second {
                // … also when the user goes behind the comment and presses Bold again
                k.extend([Input::Func(Func::Right), Input::Func(Func::Right), Input::Func(Func::Bold)]);
            }
            k.push(Input::Func(Func::Exit));
            keys(&mut wp, &k);
            let st = &wp.ed_ref().doc.styles[0];
            assert_eq!((st.name.as_str(), &st.on, &st.off), ("Fett", &vec![El::Code(Code::AttrOn(Attr::Bold))], &vec![El::Code(Code::AttrOff(Attr::Bold))]), "{second}");
        }
    }

    fn shown(wp: &Wp) -> String {
        wp.ed_ref().doc.els.iter().map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::StyleOn(n)) => format!("<{n}>"),
            El::Code(Code::StyleOff(n)) => format!("</{n}>"),
            El::Code(Code::OpenStyle(n)) => format!("<{n}/>"),
            El::Code(Code::HRt) => "|".into(),
            El::Code(_) => "?".into(),
        }).collect()
    }

    #[test]
    fn a_paragraph_style_takes_the_whole_paragraph() {
        let mut wp = wp();
        let par = |n: &str, enter, link: &str| StyleDef { name: n.into(), kind: StyleKind::Paragraph, on: vec![El::Code(Code::AttrOn(Attr::Bold))], off: vec![El::Code(Code::AttrOff(Attr::Bold))], enter, link: link.into(), ..Default::default() };
        wp.ed().doc.styles = vec![par("Body", EnterAction::OffOn, ""), par("Head", EnterAction::Off, "Body"), par("Last", EnterAction::Off, "")];
        keys(&mut wp, &typed("one"));
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        keys(&mut wp, &typed("two"));
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        keys(&mut wp, &typed("three"));
        // the cursor in the middle of the second paragraph, no Block
        wp.ed().cursor = 5;
        style_on(&mut wp, "Head");
        assert_eq!(shown(&wp), "one|<Head>two</Head>|three");
        assert_eq!(wp.ed_ref().cursor, 6, "the cursor stays on its letter");
        assert!(wp.ed_ref().layout.lines[1].cells[0].attrs.has(Attr::Bold));
        assert!(!wp.ed_ref().layout.lines[2].cells[0].attrs.has(Attr::Bold));
        // another paragraph style replaces the one that is there
        style_on(&mut wp, "Body");
        assert_eq!(shown(&wp), "one|<Body>two</Body>|three");
        // with a Block: every paragraph it touches
        wp.ed().cursor = 1;
        wp.ed().block_anchor = Some(1);
        wp.ed().cursor = 6;
        style_on(&mut wp, "Head");
        assert_eq!(shown(&wp), "<Head>one</Head>|<Head>two</Head>|three");
        // Enter at the end of a heading: the paragraph after is in the style linked to
        wp.ed().cursor = 4;
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        keys(&mut wp, &typed("x"));
        assert_eq!(shown(&wp), "<Head>one</Head>|<Body>x</Body>|<Head>two</Head>|three");
        // Enter in the middle of a Body paragraph (Off/On): the rest goes down, same style
        keys(&mut wp, &typed("yz"));
        wp.ed().cursor -= 1;
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        assert_eq!(shown(&wp), "<Head>one</Head>|<Body>xy</Body>|<Body>z</Body>|<Head>two</Head>|three");
        // Enter in a style that turns off and links to nothing: a plain paragraph
        let end = wp.ed_ref().doc.els.len();
        wp.ed().cursor = end;
        style_on(&mut wp, "Last");
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        keys(&mut wp, &typed("q"));
        assert!(shown(&wp).ends_with("<Last>three</Last>|q"), "{}", shown(&wp));
        // undo takes the Enter back in steps without breaking the pairs
        let l = &wp.ed_ref().layout;
        assert_eq!(l.lines.len(), 6);
    }

    #[test]
    fn enter_links_a_character_style_and_delete_keeps_the_base_codes() {
        let mut wp = wp();
        let st = |n: &str, a: Attr, based: &str| StyleDef { name: n.into(), on: vec![El::Code(Code::AttrOn(a))], off: vec![El::Code(Code::AttrOff(a))], based: based.into(), ..Default::default() };
        wp.ed().doc.styles = vec![StyleDef { enter: EnterAction::Off, link: "b".into(), ..st("a", Attr::Bold, "b") }, st("b", Attr::Italic, "")];
        style_on(&mut wp, "a");
        keys(&mut wp, &typed("k"));
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        keys(&mut wp, &typed("m"));
        assert_eq!(shown(&wp), "<a>k</a><b>m</b>");
        // delete "b" leaving its codes: "a" is no longer based on it and links to nothing
        delete_style(&mut wp, "b", 0);
        assert_eq!(wp.ed_ref().doc.styles.len(), 1);
        assert_eq!((wp.ed_ref().doc.styles[0].based.as_str(), wp.ed_ref().doc.styles[0].link.as_str()), ("", ""));
        assert_eq!(shown(&wp), "<a>k</a>?m?");
        // delete "a" leaving codes while it is based on a style: the base's codes stay in the text too
        wp.ed().doc.styles.push(st("c", Attr::Underline, ""));
        wp.ed().doc.styles[0].based = "c".into();
        delete_style(&mut wp, "a", 0);
        assert_eq!(shown(&wp), "??k???m?");
        // a renamed style is still what others are based on
        wp.ed().doc.styles = vec![st("x", Attr::Bold, "y"), st("y", Attr::Italic, "")];
        rename_style(&mut wp.ed().doc, "y", "z");
        assert_eq!(wp.ed_ref().doc.styles[0].based, "z");
    }

    #[test]
    fn outline_mode_keys() {
        let mut wp = wp();
        wp.edit_func(Func::DateOutline, 0);
        keys(&mut wp, &[Input::Char('4'), Input::Char('1')]);
        keys(&mut wp, &[Input::Func(Func::Enter)]);
        keys(&mut wp, &typed("Eins"));
        keys(&mut wp, &[Input::Func(Func::Enter), Input::Func(Func::Tab)]);
        keys(&mut wp, &typed("Zwei"));
        keys(&mut wp, &[Input::Func(Func::Enter), Input::Func(Func::Tab), Input::Func(Func::MarRel)]);
        keys(&mut wp, &typed("Drei"));
        let e = wp.ed_ref();
        let lines: Vec<String> = e.layout.lines.iter().map(|x| x.cells.iter().map(|c| c.ch).collect::<String>().trim().to_string()).collect();
        assert_eq!(lines, vec!["", "I.Eins", "A.Zwei", "II.Drei"], "{:?}", e.doc.els);
        // Delete Family on "Eins" removes all three
        wp.ed().cursor = 3;
        wp.edit_func(Func::DateOutline, 0);
        keys(&mut wp, &[Input::Char('4'), Input::Char('5'), Input::Char('y')]);
        let e = wp.ed_ref();
        assert!(!e.doc.plain_text(0, e.doc.len()).contains("Zwei"));
        assert!(e.doc.plain_text(0, e.doc.len()).contains("Drei"));
    }

    #[test]
    fn define_inserts_code() {
        let mut wp = wp();
        wp.edit_func(Func::DateOutline, 0);
        keys(&mut wp, &[Input::Char('6'), Input::Char('4'), Input::Func(Func::Exit)]);
        assert!(matches!(&wp.ed_ref().doc.els[0], El::Code(Code::ParNumDef(d)) if d.preset_index() == Some(2)));
        wp.edit_func(Func::DateOutline, 0);
        keys(&mut wp, &[Input::Char('5'), Input::Func(Func::Enter)]);
        wp.edit_func(Func::DateOutline, 0);
        keys(&mut wp, &[Input::Char('5'), Input::Char('2'), Input::Func(Func::Enter)]);
        let l = &wp.ed_ref().layout;
        let t: String = l.lines[0].cells.iter().map(|c| c.ch).collect();
        assert_eq!(t, "11.1");
    }
}
