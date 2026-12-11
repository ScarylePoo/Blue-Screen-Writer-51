//! Styles in the 6.x interface: the box Style List (the source: the
//! document, the personal or the shared library; 1 Select, 2 Create,
//! 3 Edit, 4 Delete, 5 Copy, 6 Options, 7 Save, 8 Retrieve, 9 Mark,
//! N Name Search; F Off and U Update for what 5.1 has besides), the boxes
//! Create Style, Style Options and Copy, and the box Edit Style (1 Style
//! Name, 2 Description, 3 Style Type, B Based On, 4 Style Contents, 5 Show
//! Off Codes, 6 Enter Key Action).  The copy box serves 5.1's extra P too.

use super::*;
use crate::dlg;
use crate::fmt::Fmt;

/// The choices of the list: key, label, what `StylesList::act` does for it
/// (`SEARCH` is done by `input`), column and row under the list.
const LIST: [(char, &str, usize, usize, usize); 10] = [
    ('1', "~Select", 0, 0, 0),
    ('2', "~Create...", 2, 0, 1),
    ('3', "~Edit...", 3, 1, 0),
    ('4', "~Delete...", 4, 1, 1),
    ('5', "Co~py...", COPY, 2, 0),
    ('6', "~Options...", OPTIONS, 2, 1),
    ('7', "Sa~ve...", 5, 3, 0),
    ('8', "~Retrieve...", 6, 3, 1),
    ('9', "~Mark", MARK, 4, 0),
    ('N', "~Name Search", SEARCH, 4, 1),
];
/// What 5.1 has besides, under the list on the left.
const MORE: [(char, &str, usize); 2] = [('F', "O~ff", 1), ('U', "~Update", 7)];
/// The sources: their letters and labels.
const SOURCES: [(char, &str); 3] = [('t', "Documen~t"), ('l', "Personal ~Library"), ('h', "S~hared Library")];
pub(super) const COPY: usize = 8;
pub(super) const SEARCH: usize = 9;
const COLS: [usize; 5] = [3, 16, 29, 44, 60];

/// A key of the list: the action it chooses.
pub(super) fn list_key(c: char) -> Option<usize> {
    let lc = c.to_ascii_lowercase();
    if let Some(k) = SOURCES.iter().position(|s| s.0 == lc) {
        return Some(FROM + k);
    }
    let all = LIST.iter().map(|c| (c.0, c.1, c.2)).chain(MORE);
    all.into_iter().find(|(k, l, _)| k.to_ascii_lowercase() == lc || dlg::mnemonic(l) == Some(lc)).map(|c| c.2)
}

/// A key of Edit Style: the key of 5.1 that does the same (`o`: show the
/// off codes).
pub(super) fn edit_key(c: char) -> Option<char> {
    match c.to_ascii_lowercase() {
        '2' => Some('3'),
        '3' => Some('2'),
        '5' => Some('o'),
        '6' => Some('5'),
        c => Some(c),
    }
}

/// 5 Copy (5.1: P): the highlighted style (or the marked ones) to the
/// document or a library; to where it is, under another name.
pub(super) fn copy(names: Vec<String>, sel: usize) -> Outcome {
    let from = src();
    let labels = ["~Document", "~Personal Library", "~Shared Library"];
    Outcome::Replace(
        MenuLine::new(&labels, move |wp, k| {
            let to = Src::ALL[k.min(2)];
            if to != from {
                return copy_to(wp, from, to, names, "", sel);
            }
            if names.len() != 1 {
                wp.flash("ERROR: Marked styles cannot be copied to where they are");
                return Some(styles_list(sel));
            }
            Some(Prompt::new("Copy to style name:", "", move |wp, s| match s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                Some(new) => copy_to(wp, from, to, names, &new, sel),
                None => Some(styles_list(sel)),
            }))
        })
        .prefix("Copy to: ")
        .title62("Copy the Style to"),
    )
}

fn copy_to(wp: &mut Wp, from: Src, to: Src, names: Vec<String>, new: &str, sel: usize) -> Next {
    let set = wp.settings.clone();
    let mut clash = vec![];
    for n in &names {
        match sys::copy_between(&set, &mut wp.ed().doc, from, to, n, new, false) {
            Ok(()) => {}
            Err(e) if e == "Duplicate style name" && from != to => clash.push(n.clone()),
            Err(e) => wp.flash(&format!("ERROR: {e}")),
        }
    }
    copied(wp, to);
    if clash.is_empty() {
        return Some(if new.is_empty() { styles_list(sel) } else { list_at(wp, new) });
    }
    let q = match clash.as_slice() {
        [n] => format!("Replace the style {n} there?"),
        _ => "Replace the styles of the same names there?".to_string(),
    };
    Some(YesNo::new(&q, false, move |wp, yes| {
        if yes {
            for n in &clash {
                if let Err(e) = sys::copy_between(&set, &mut wp.ed().doc, from, to, n, "", true) {
                    wp.flash(&format!("ERROR: {e}"));
                }
            }
            copied(wp, to);
        }
        Some(styles_list(sel))
    }))
}

/// After a copy: the document laid out anew, the libraries read again.
fn copied(wp: &mut Wp, to: Src) {
    if to == Src::Document {
        let e = wp.ed();
        e.modified = true;
        e.relayout();
    }
    view(|v| v.marked.clear());
    reload(wp);
}

/// 4 Delete with styles marked.
pub(super) fn delete_marked(names: Vec<String>) -> Outcome {
    let done = || {
        view(|v| v.marked.clear());
        Some(styles_list(0))
    };
    if src() != Src::Document {
        return Outcome::Replace(YesNo::new("Delete the marked styles from the library?", false, move |wp, yes| {
            if yes {
                change(wp, |v| v.retain(|s| !names.contains(&s.name)));
            }
            done()
        }));
    }
    Outcome::Replace(
        MenuLine::new(&["~Leaving Codes", "~Including Codes", "~Definition Only"], move |wp, k| {
            for n in &names {
                delete_style(wp, n, k);
            }
            done()
        })
        .prefix("Delete Marked Styles: "),
    )
}

/// The format codes in effect at the cursor, for Create Style "from the
/// current paragraph": font and attributes, and for a paragraph style the
/// justification, line spacing, margins, tabs and paragraph margins that
/// differ from the document's defaults.  (on codes, off codes)
pub(super) fn current_codes(e: &crate::editor::Editor, character: bool) -> (Vec<El>, Vec<El>) {
    let els = &e.doc.els;
    let (ps, pe) = crate::extras::para_bounds(els, e.cursor);
    let at = if character { e.cursor } else { (ps..pe).find(|&k| els[k].is_char()).unwrap_or(ps) };
    let base = crate::editor::FormatState::from_init(&e.doc.init);
    let st = e.format_state_at(at);
    let mut on: Vec<Code> = vec![];
    if st.font != base.font {
        on.push(Code::Font(st.font.clone()));
    }
    let attrs = e.doc.attrs_at(at);
    let on_attrs: Vec<Attr> = Attr::ALL.iter().copied().filter(|a| *a != Attr::Hidden && attrs.has(*a)).collect();
    if !character {
        if st.just != base.just {
            on.push(Code::Just(st.just));
        }
        if st.spacing != base.spacing {
            on.push(Code::LineSpacing(st.spacing));
        }
        if (st.left, st.right) != (base.left, base.right) {
            on.push(Code::LRMargin { left: st.left, right: st.right });
        }
        if st.tabs != base.tabs {
            on.push(Code::TabSet(st.tabs.clone()));
        }
        let (f, d) = (crate::fmt::state_at(&e.doc, at), crate::fmt::FmtState::default());
        for (v, dv, c) in [(f.par_left, d.par_left, Fmt::ParaLeft as fn(i32) -> Fmt), (f.par_right, d.par_right, Fmt::ParaRight), (f.first_indent, d.first_indent, Fmt::FirstIndent)] {
            if v != dv {
                on.push(Code::Fmt(c(v)));
            }
        }
        if f.par_spacing != d.par_spacing {
            on.push(Code::Fmt(Fmt::ParaSpacing(f.par_spacing)));
        }
    }
    let mut on: Vec<El> = on.into_iter().map(El::Code).collect();
    on.extend(on_attrs.iter().map(|a| El::Code(Code::AttrOn(*a))));
    let off = on_attrs.iter().rev().map(|a| El::Code(Code::AttrOff(*a))).collect();
    (on, off)
}

// ------------------------------------------------------ Create Style

#[derive(Clone)]
pub(super) struct CreateBox {
    name: String,
    kind: StyleKind,
    from_para: bool,
    /// Typing goes into the name (as when the box opens).
    typing: bool,
    /// the focus: 0 the name, 1 the type, 2 From the Current, 3 OK, 4 Cancel
    focus: dlg::Focus,
}

pub(super) fn create_box() -> Box<dyn Screen> {
    Box::new(CreateBox { name: String::new(), kind: StyleKind::Paragraph, from_para: false, typing: true, focus: dlg::Focus::new(0) })
}

impl CreateBox {
    fn ok(&self, wp: &mut Wp) -> Outcome {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            wp.flash("ERROR: No style name");
            return Outcome::Keep;
        }
        if source(wp).iter().any(|s| s.name == name) {
            wp.flash("ERROR: Duplicate style name");
            return Outcome::Keep;
        }
        let mut s = StyleDef { name: name.clone(), kind: self.kind, ..Default::default() };
        // (a paragraph style goes on with itself after Enter)
        if self.kind == StyleKind::Paragraph {
            s.enter = EnterAction::OffOn;
        }
        if self.from_para {
            let (on, off) = current_codes(wp.ed_ref(), self.kind == StyleKind::Character);
            s.on = on;
            if self.kind != StyleKind::Open {
                s.off = off;
            }
        }
        let idx = change(wp, |v| {
            v.push(s);
            sys::sort(v);
            v.iter().position(|s| s.name == name).unwrap_or(0)
        });
        Outcome::Replace(StyleEdit::new(idx))
    }
}

impl Screen for CreateBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab and the arrows: the name (typing goes into it), the type,
        // From the Current, OK, Cancel
        if self.focus.key(i, 5) {
            self.typing = self.focus.at == 0;
            return Outcome::Keep;
        }
        if !self.typing && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            match self.focus.at {
                0 => self.typing = true,
                1 => return self.input(wp, &Input::Char('2')),
                2 => self.from_para = !self.from_para,
                3 => return self.ok(wp),
                _ => return Outcome::Replace(styles_list(0)),
            }
            return Outcome::Keep;
        }
        if self.typing {
            match i {
                Input::Char(c) => self.name.push(*c),
                Input::Func(Func::Backspace) => {
                    self.name.pop();
                }
                Input::Func(Func::Enter | Func::Exit) => {
                    self.typing = false;
                    return self.ok(wp);
                }
                Input::Func(Func::Cancel | Func::Esc) => return Outcome::Replace(styles_list(0)),
                _ => {}
            }
            return Outcome::Keep;
        }
        match i {
            Input::Char('1' | 'n' | 'N') => (self.typing, self.focus) = (true, dlg::Focus::new(0)),
            Input::Char('2' | 't' | 'T') => {
                let me = self.clone();
                let kinds = [StyleKind::Paragraph, StyleKind::Character, StyleKind::Open];
                return Outcome::Replace(
                    MenuLine::new(&["~Paragraph", "~Character", "~Open"], move |_, k| Some(Box::new(CreateBox { kind: kinds[k.min(2)], ..me }) as Box<dyn Screen>))
                        .prefix("Type: ")
                        .title62("Style Type"),
                );
            }
            Input::Char('3' | 'c' | 'C') => self.from_para = !self.from_para,
            Input::Func(Func::Enter | Func::Exit) => return self.ok(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Replace(styles_list(0)),
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (42.min(g.cols), 12);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Create Style");
        let at = self.focus.at;
        dlg::choice(wp, g, x + 3, y + 2, '1', "Style ~Name:", false);
        let e = g.text(x + 20, y + 2, &self.name.chars().take(w.saturating_sub(22)).collect::<String>(), dlg::BOX);
        dlg::choice(wp, g, x + 3, y + 4, '2', "Style ~Type", false);
        if at == 1 {
            dlg::label(g, x + 6, y + 4, "Style ~Type", true);
        }
        g.text(x + 20, y + 4, &format!("[{:<17}↕]", self.kind.name62()), dlg::BOX);
        let what = if self.kind == StyleKind::Character { "Character" } else { "Paragraph" };
        let from = format!("[{}] From the ~Current {what}", if self.from_para { 'X' } else { ' ' });
        dlg::choice(wp, g, x + 3, y + 6, '3', &from, false);
        if at == 2 {
            dlg::label(g, x + 6, y + 6, &from, true);
        }
        let b = dlg::button(wp, g, x + w - 19, y + h - 2, "OK", at != 4, Input::Func(Func::Exit));
        dlg::button(wp, g, b + 4, y + h - 2, "Cancel", at == 4, Input::Func(Func::Cancel));
        g.cursor = Some(match at {
            _ if self.typing => (e, y + 2),
            1 | 2 => (x + 6, y + 2 + 2 * at),
            4 => (b + 5, y + h - 2),
            _ => (x + w - 18, y + h - 2),
        });
    }
}

// ----------------------------------------------------- Style Options

#[derive(Clone)]
struct OptionsBox {
    user: bool,
    system: bool,
    /// the focus: 0 Library Files, 1 and 2 the check boxes, 3 OK, 4 Cancel
    focus: dlg::Focus,
}

pub(super) fn options() -> Box<dyn Screen> {
    let (user, system) = view(|v| (v.user, v.system));
    Box::new(OptionsBox { user, system, focus: dlg::Focus::new(3) })
}

/// A library file name for the box: as Location of Files has it.
fn lib_name(p: &Option<PathBuf>) -> String {
    p.as_ref().map(|p| p.display().to_string()).unwrap_or_default()
}

impl Screen for OptionsBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if dlg::on() && self.focus.key(i, 5) {
            return Outcome::Keep;
        }
        // Enter or Space: the place with the focus
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at != 3 {
            let k = if self.focus.at == 4 { Input::Func(Func::Cancel) } else { Input::Char((b'1' + self.focus.at as u8) as char) };
            return self.input(wp, &k);
        }
        match i {
            Input::Char('1' | 'l' | 'L') => {
                let me = self.clone();
                let cur = lib_name(&wp.settings.style_library);
                return Outcome::Replace(Prompt::new("Personal Library:", &cur, move |wp, p| {
                    let Some(p) = p else { return Some(Box::new(me) as Box<dyn Screen>) };
                    let cur = lib_name(&wp.settings.style_library_shared);
                    Some(Prompt::new("Shared Library:", &cur, move |wp, sh| {
                        let mut s = wp.settings.clone();
                        let path = |t: &str| Some(PathBuf::from(t.trim())).filter(|_| !t.trim().is_empty());
                        s.style_library = path(&p);
                        if let Some(sh) = sh {
                            s.style_library_shared = path(&sh);
                        }
                        if let Err(e) = s.save() {
                            wp.flash(&format!("ERROR: cannot save settings — {e}"));
                        }
                        wp.settings = s;
                        if src() != Src::Document && sys::read_library(&wp.settings, src()).is_err() {
                            view(|v| v.src = Src::Document);
                        }
                        reload(wp);
                        Some(Box::new(me) as Box<dyn Screen>)
                    }) as Box<dyn Screen>)
                }));
            }
            Input::Char('2' | 'u' | 'U') => self.user = !self.user,
            Input::Char('3' | 's' | 'S') => self.system = !self.system,
            Input::Func(Func::Enter | Func::Exit) => {
                let (user, system) = (self.user, self.system);
                view(|v| (v.user, v.system) = (user, system));
                return Outcome::Replace(styles_list(0));
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Replace(styles_list(0)),
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (62.min(g.cols), 11);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Style Options");
        dlg::inner(g, x + 2, y + 1, w.saturating_sub(4), 4, "1. ~Library Files");
        let at = self.focus.at;
        if at == 0 {
            dlg::label(g, x + 7, y + 1, "~Library Files", true);
        }
        wp.hit(y + 1, x + 2, x + w - 2, HitAction::Input(Input::Char('1')));
        // (a long path loses its middle: it ends inside the frame)
        let room = w.saturating_sub(19);
        g.text(x + 4, y + 2, &format!("Personal:  {}", crate::ui::short_path(&lib_name(&wp.settings.style_library), room)), dlg::BOX);
        g.text(x + 4, y + 3, &format!("Shared:    {}", crate::ui::short_path(&lib_name(&wp.settings.style_library_shared), room)), dlg::BOX);
        dlg::inner(g, x + 2, y + 5, w.saturating_sub(4), 4, "");
        let check = |b: bool| if b { 'X' } else { ' ' };
        let items = [format!("[{}] List the Styles Made by the ~User", check(self.user)), format!("[{}] List the ~System Styles", check(self.system))];
        for (k, label) in items.iter().enumerate() {
            dlg::choice(wp, g, x + 4, y + 6 + k, (b'2' + k as u8) as char, label, false);
            if at == 1 + k {
                dlg::label(g, x + 7, y + 6 + k, label, true);
            }
        }
        let b = dlg::button(wp, g, x + w - 19, y + h - 2, "OK", at != 4, Input::Func(Func::Exit));
        dlg::button(wp, g, b + 4, y + h - 2, "Cancel", at == 4, Input::Func(Func::Cancel));
        g.cursor = Some(match at {
            0 => (x + 7, y + 1),
            1 | 2 => (x + 7, y + 5 + at),
            4 => (b + 5, y + h - 2),
            _ => (x + w - 18, y + h - 2),
        });
    }
}

impl StylesList {
    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (78.min(g.cols), 22.min(g.rows.saturating_sub(2)));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Style List");
        // where the styles come from
        let mut c = g.text(x + 3, y + 1, "Styles from:", dlg::BOX) + 1;
        for (k, (key, label)) in SOURCES.iter().enumerate() {
            let c0 = c;
            c = g.text(c, y + 1, if Src::ALL[k] == src() { "(■) " } else { "( ) " }, dlg::BOX);
            c = g.text_mn(c, y + 1, label, dlg::BOX, dlg::MN);
            wp.hit(y + 1, c0, c, HitAction::Input(Input::Char(*key)));
            c += 2;
        }
        let (lx, lw, vis) = (x + 2, w - 4, h.saturating_sub(9).max(1));
        dlg::inner(g, lx, y + 3, lw, vis + 2, "");
        g.text(lx + 2, y + 3, "Name", dlg::BOX);
        g.text(lx + 16, y + 3, "Type", dlg::BOX);
        g.text(lx + 28, y + 3, "Description", dlg::BOX);
        let list = rows(wp);
        let marked = view(|v| v.marked.clone());
        let top = if self.sel >= vis { self.sel + 1 - vis } else { 0 };
        for (r, (k, l)) in list.iter().enumerate().skip(top).take(vis).enumerate() {
            let (row, s) = (y + 4 + r, &l.style);
            let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, lx + 1, lx + lw - 1, ' ', st);
            let star = if marked.contains(&s.name) { '*' } else { ' ' };
            let line = format!("{star}{:<13}{}{:<12}{}", s.name.chars().take(12).collect::<String>(), l.origin.mark(), s.kind.name62(), s.description);
            g.text(lx + 1, row, &line.chars().take(lw.saturating_sub(2)).collect::<String>(), st);
            wp.hit(row, lx + 1, lx + lw - 1, HitAction::Select(k));
        }
        if list.is_empty() {
            g.text(lx + 2, y + 4, "No styles yet: 2 Create, 8 Retrieve", dlg::BOX);
        }
        let cy = y + vis + 5;
        for (key, label, _, col, row) in LIST {
            // an empty list: nothing to edit, mark, or (with nothing marked) delete or copy
            let off = list.is_empty() && match key {
                '3' | '9' => true,
                '4' | '5' => marked.is_empty(),
                _ => false,
            };
            if off {
                dlg::choice_off(g, x + COLS[col], cy + row, key, label);
            } else {
                dlg::choice(wp, g, x + COLS[col], cy + row, key, label, key == '1');
            }
        }
        let by = y + h - 2;
        let mut c = x + 3;
        for (key, label, _) in MORE {
            c = dlg::choice(wp, g, c, by, key, label, false) + 2;
        }
        g.text(x + 23, by, "• library or system  ◦ shared library", dlg::BOX);
        let close = self.focus.is(1) && self.search.is_none();
        dlg::button(wp, g, x + w - 12, by, "Close", close, Input::Func(Func::Exit));
        match &self.search {
            Some(s) => {
                g.fill_row(by, x + 1, x + w - 13, ' ', dlg::BOX);
                let c = g.text(x + 3, by, "Name Search: ", dlg::BOX);
                let c = g.text(c, by, s, dlg::BOX);
                g.cursor = Some((c, by));
            }
            None if close => g.cursor = Some((x + w - 11, by)),
            None => g.cursor = Some((lx + 2, y + 4 + self.sel.saturating_sub(top))),
        }
    }
}

impl StyleEdit {
    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (72.min(g.cols), 18);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Edit Style");
        let s = self.style(wp).unwrap_or_default();
        let (cx, vx) = (x + 4, x + 21);
        let typed = |f: u8, val: &str| self.editing.as_ref().filter(|(x, _)| *x == f).map(|(_, t)| t.clone()).unwrap_or_else(|| val.to_string());
        let mut cursor = None;
        // (the place with the focus: its label in reverse, the cursor on it)
        let at = |k: char| self.focus == k && self.editing.is_none();
        let mut spot = (x + w - 18, y + h - 2);
        let mut on = |k: char, col: usize, row: usize| {
            if at(k) {
                spot = (col, row);
            }
            at(k)
        };
        for (row, key, label, f, val) in [(2, '1', "Style ~Name:", 1, &s.name), (3, '2', "~Description:", 3, &s.description)] {
            dlg::choice_focus(wp, g, cx, y + row, key, label, false, on(key, cx + 3, y + row));
            let v = typed(f, val);
            let e = g.text(vx, y + row, &v.chars().take(w.saturating_sub(24)).collect::<String>(), dlg::BOX);
            if self.editing.as_ref().is_some_and(|(x, _)| *x == f) {
                cursor = Some((e, y + row));
            }
        }
        dlg::choice_focus(wp, g, cx, y + 4, '3', "Style ~Type", false, on('3', cx + 3, y + 4));
        g.text(vx, y + 4, &format!("[{:<17}↕]", s.kind.name62()), dlg::BOX);
        // (not in 6.x, which has a code for it among the contents)
        let c = dlg::choice_focus(wp, g, x + 44, y + 4, 'B', "~Based On:", false, on('b', x + 47, y + 4));
        g.text(c + 1, y + 4, &s.based.chars().take((x + w).saturating_sub(c + 3)).collect::<String>(), dlg::BOX);
        dlg::inner(g, x + 2, y + 6, w.saturating_sub(4), 9, "4. Style ~Contents");
        if on('4', x + 7, y + 6) {
            dlg::label(g, x + 7, y + 6, "Style ~Contents", true);
        }
        wp.hit(y + 6, x + 2, x + w - 2, HitAction::Input(Input::Char('4')));
        let els = if self.show_off || s.kind == StyleKind::Open { style_edit_els(&s) } else { s.on.clone() };
        let preview: Vec<char> = els
            .iter()
            .map(|e| match e {
                El::Ch(c) => c.to_string(),
                El::Code(Code::Comment(t)) if t.is_empty() => "[Comment]".into(),
                El::Code(c) => crate::reveal::code_text(c),
            })
            .collect::<String>()
            .chars()
            .collect();
        for (k, part) in preview.chunks(w - 8).take(7).enumerate() {
            g.text(x + 4, y + 7 + k, &part.iter().collect::<String>(), dlg::BOX);
            wp.hit(y + 7 + k, x + 3, x + w - 3, HitAction::Input(Input::Char('4')));
        }
        dlg::choice_focus(wp, g, cx, y + 15, '5', &format!("[{}] Show Style ~Off Codes", if self.show_off { 'X' } else { ' ' }), false, on('5', cx + 4, y + 15));
        if s.kind != StyleKind::Open {
            let c = dlg::choice_focus(wp, g, cx, y + 16, '6', "~Enter Key Action...", false, on('6', cx + 3, y + 16));
            g.text(c + 2, y + 16, &enter_text(&s), dlg::BOX);
        }
        let b = dlg::button(wp, g, x + w - 19, y + h - 2, "OK", self.focus != 'x', Input::Func(Func::Exit));
        dlg::button(wp, g, b + 4, y + h - 2, "Cancel", self.focus == 'x', Input::Func(Func::Cancel));
        if self.focus == 'x' {
            spot = (b + 5, y + h - 2);
        }
        g.cursor = cursor.or(Some(spot));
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

    /// The Style List of the 6.2 interface over a document with the styles Alpha and Beta.
    fn list() -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.style_library = Some(PathBuf::from("/nonexistent/x.sty"));
        for (n, d) in [("Alpha", "the first"), ("Beta", "the second")] {
            wp.ed().doc.styles.push(StyleDef { name: n.into(), description: d.into(), on: vec![El::Code(Code::AttrOn(Attr::Bold))], off: vec![El::Code(Code::AttrOff(Attr::Bold))], ..StyleDef::default() });
        }
        wp.edit_func(Func::Style, 0);
        wp
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn click(wp: &mut Wp, label: &str) {
        let s = screen(wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find(label).unwrap()].chars().count() + 1, row);
    }

    /// Long library paths lose their middle and stay inside the frame.
    #[test]
    fn style_options_long_paths() {
        let mut wp = list();
        wp.settings.style_library = Some(PathBuf::from("C:\\Users\\Somebody\\Documents\\Letters and Forms\\Styles 2026\\personal-library.sty"));
        keys(&mut wp, "6");
        let s = screen(&wp);
        let l = s.lines().find(|l| l.contains("Personal:")).unwrap();
        assert!(l.contains("C:\\…\\") && l.contains("\\personal-library.sty ") && l.trim_end().ends_with("│ ║"), "{s}");
        assert_eq!(crate::ui::short_path("C:\\a\\b.sty", 40), "C:\\a\\b.sty");
        assert_eq!(crate::ui::short_path("/home/someone/very/long/path/to/the/file.sty", 30), "/…/long/path/to/the/file.sty");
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

    /// An empty list: Edit, Delete, Copy and Mark are dim.
    #[test]
    fn an_empty_style_list_dims_what_needs_a_style() {
        let mut wp = list();
        for k in ["3. Edit...", "4. Delete...", "5. Copy...", "9. Mark"] {
            assert!(marked(&wp, k), "{k}");
        }
        wp.input(Input::Func(Func::Exit));
        wp.ed().doc.styles.clear();
        wp.edit_func(Func::Style, 0);
        assert!(screen(&wp).contains("No styles yet"), "{}", screen(&wp));
        for (w, on) in [("1.→Select", true), ("2. Create...", true), ("3. Edit...", false), ("4. Delete...", false), ("5. Copy...", false), ("6. Options...", true), ("7. Save...", true), ("8. Retrieve...", true), ("9. Mark", false), ("N. Name Search", true)] {
            assert_eq!(marked(&wp, w), on, "{w}");
        }
        crate::dlg::set(false);
    }

    #[test]
    fn the_style_list_of_6_2() {
        let wp = list();
        let s = screen(&wp);
        for w in ["═ Style List ═", "(■) Document  ( ) Personal Library  ( ) Shared Library", "─Name", "Type", "Description", "Alpha", "the second", "1.→Select", "2. Create...", "3. Edit...", "4. Delete...", "5. Copy...", "6. Options...", "7. Save...", "8. Retrieve...", "9. Mark", "F. Off", "U. Update", "N. Name Search", " Close "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(s.lines().next().unwrap().contains("File  Edit  View"), "the document and the bar stay behind the box:\n{s}");
        // each number does what it names
        for (k, want) in [("2", "═ Create Style ═"), ("3", "═ Edit Style ═"), ("4", "Leaving Codes"), ("5", "═ Copy the Style to ═"), ("6", "═ Style Options ═"), ("7", "═ Save Styles ═"), ("8", "═ Retrieve Styles ═"), ("n", "Name Search: "), ("e", "═ Edit Style ═"), ("p", "═ Copy the Style to ═"), ("v", "═ Save Styles ═")] {
            let mut wp = list();
            keys(&mut wp, k);
            assert!(screen(&wp).contains(want), "{k}: no \"{want}\" in\n{}", screen(&wp));
        }
        // 9 marks the style and goes on to the next
        let mut wp = list();
        keys(&mut wp, "9");
        assert!(screen(&wp).contains("*Alpha") && !screen(&wp).contains("*Beta"), "{}", screen(&wp));
        keys(&mut wp, "9");
        assert!(screen(&wp).contains("*Beta"));
        wp.input(Input::Func(Func::Up));
        keys(&mut wp, "99");
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Up));
        assert!(screen(&wp).contains("═ Style List ═") && wp.ed_ref().doc.styles.len() == 2 && !screen(&wp).contains('*'));
        // 1 Select turns the style of the bar on
        wp.input(Input::Func(Func::Down));
        keys(&mut wp, "1");
        assert!(!wp.has_screens());
        assert_eq!(wp.ed_ref().doc.els[0], El::Code(Code::StyleOn("Beta".into())));
        // F Off leaves it
        wp.edit_func(Func::Style, 0);
        keys(&mut wp, "f");
        assert!(!wp.has_screens() && wp.ed_ref().cursor == 2, "{}", wp.ed_ref().cursor);
        // 5 Copy, Name Search, 4 Delete
        let mut wp = list();
        keys(&mut wp, "51Gamma");
        wp.input(Input::Func(Func::Enter));
        let names = |wp: &Wp| wp.ed_ref().doc.styles.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&wp), ["Alpha", "Beta", "Gamma"]);
        assert_eq!(wp.ed_ref().doc.styles[2].description, "the first");
        keys(&mut wp, "nbe");
        wp.input(Input::Func(Func::Enter));
        keys(&mut wp, "43");
        assert_eq!(names(&wp), ["Alpha", "Gamma"]);
        assert!(screen(&wp).contains("═ Style List ═"));
        // the mouse: a style, a choice, Close
        let mut wp = list();
        click(&mut wp, "Beta");
        click(&mut wp, "3. Edit...");
        assert!(screen(&wp).contains("═ Edit Style ═") && screen(&wp).contains("the second"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Exit));
        click(&mut wp, " Close ");
        assert!(!wp.has_screens());
        crate::dlg::set(false);
    }

    /// The background colour of the cell where `s` begins on the screen.
    fn bg(wp: &Wp, s: &str) -> crate::grid::Rgb {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let t = screen(wp);
        let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
        g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
    }

    /// The focus (forum): Create Style starts in the name, Tab goes on to
    /// From the Current and the buttons; Style Options starts on OK.
    #[test]
    fn tab_moves_the_focus_in_create_style_and_style_options() {
        let mut wp = list();
        keys(&mut wp, "2Gamma");
        assert!(screen(&wp).contains("Gamma"), "{}", screen(&wp));
        // Tab Tab: From the Current, Space checks it; Tab: OK
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Tab));
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("[X] From the Current"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
        // Shift-Tab three times: the name again, typing goes on in it
        for _ in 0..3 {
            wp.input(Input::Func(Func::MarRel));
        }
        keys(&mut wp, "x");
        assert!(screen(&wp).contains("Gammax"), "{}", screen(&wp));
        // Tab four times: Cancel, Enter goes back to the list
        for _ in 0..4 {
            wp.input(Input::Func(Func::Tab));
        }
        assert_eq!(bg(&wp, " Cancel "), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("═ Style List ═") && wp.ed_ref().doc.styles.len() == 2, "{}", screen(&wp));
        // Style Options: from OK, Up is the system styles, Enter checks it
        keys(&mut wp, "6");
        assert_eq!(bg(&wp, " OK "), crate::dlg::SEL.bg, "{}", screen(&wp));
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Enter));
        let on = screen(&wp).contains("[X] List the System Styles");
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("═ Style List ═"), "{}", screen(&wp));
        assert_eq!(view(|v| v.system), on);
        keys(&mut wp, "6");
        keys(&mut wp, "3");
        wp.input(Input::Func(Func::Enter));
        assert_eq!(view(|v| v.system), !on);
        crate::dlg::set(false);
    }

    #[test]
    fn the_edit_style_box_of_6_2() {
        let mut wp = list();
        keys(&mut wp, "3");
        let s = screen(&wp);
        for w in ["═ Edit Style ═", "1. Style Name:", "Alpha", "2. Description:", "the first", "3. Style Type", "[Character", "4. Style Contents", "[BOLD]", "6. Enter Key Action...", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // 2 is the description, 3 the type, 6 the Enter key, 5 shows the off codes
        keys(&mut wp, "2 one");
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.ed_ref().doc.styles[0].description, "the first one");
        assert!(screen(&wp).contains("5. [ ] Show Style Off Codes") && !screen(&wp).contains("[bold]"));
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("5. [X] Show Style Off Codes") && screen(&wp).contains("[Comment][bold]"), "{}", screen(&wp));
        keys(&mut wp, "62");
        assert_eq!(wp.ed_ref().doc.styles[0].enter, EnterAction::Off);
        // the types of 6.x: 1 Paragraph, 2 Character, 3 Open
        keys(&mut wp, "31");
        assert_eq!((wp.ed_ref().doc.styles[0].kind, wp.ed_ref().doc.styles[0].enter), (StyleKind::Paragraph, EnterAction::Off));
        assert!(screen(&wp).contains("[Paragraph"));
        keys(&mut wp, "32");
        assert_eq!(wp.ed_ref().doc.styles[0].kind, StyleKind::Character);
        keys(&mut wp, "33");
        assert_eq!(wp.ed_ref().doc.styles[0].kind, StyleKind::Open);
        assert!(!screen(&wp).contains("Enter Key Action"), "an open style has no end");
        keys(&mut wp, "1x");
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.ed_ref().doc.styles[0].name, "Alphax");
        // the mouse: a choice and OK
        click(&mut wp, "2. Description:");
        keys(&mut wp, "!");
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.ed_ref().doc.styles[0].description, "the first one!");
        click(&mut wp, " OK ");
        assert!(screen(&wp).contains("═ Style List ═"), "{}", screen(&wp));
        // 4 opens the contents
        keys(&mut wp, "34");
        assert!(!screen(&wp).contains("═ Edit Style ═"));
        // 5.1 is what it was
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        wp.settings.style_library = Some(PathBuf::from("/nonexistent/x.sty"));
        wp.edit_func(Func::Style, 0);
        assert!(screen(&wp).contains("1 On; 2 Off; 3 Create; 4 Edit; 5 Delete; 6 Save; 7 Retrieve; 8 Update: 1"), "{}", screen(&wp));
        keys(&mut wp, "3");
        assert!(screen(&wp).contains("Styles: Edit") && screen(&wp).contains("2 - Type") && screen(&wp).contains("5 - Enter"), "{}", screen(&wp));
    }

    /// Round 2.0.6 leftovers: the Style List and Edit Style have a focus.
    /// In the list (as in 6.2) Tab goes between the list and Close, the
    /// arrows stay the list's; Edit Style starts on OK and Tab goes round
    /// its choices, a text being typed at once.
    #[test]
    fn style_list_and_edit_style_have_a_focus() {
        let sel = crate::dlg::SEL.bg;
        let mut wp = list();
        assert_ne!(bg(&wp, " Close "), sel);
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, " Close "), sel, "{}", screen(&wp));
        wp.input(Input::Func(Func::MarRel));
        assert_ne!(bg(&wp, " Close "), sel);
        wp.input(Input::Func(Func::Down));
        assert_eq!(bg(&wp, "Beta"), sel, "{}", screen(&wp));
        assert_ne!(bg(&wp, "Alpha"), sel);
        // on Close the arrows move the focus too; Enter there closes
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Down));
        assert_ne!(bg(&wp, " Close "), sel);
        assert_eq!(bg(&wp, "Beta"), sel);
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        // Space on the list: Select
        let mut wp = list();
        keys(&mut wp, " ");
        assert!(!wp.has_screens());
        assert_eq!(wp.ed_ref().doc.els[0], El::Code(Code::StyleOn("Alpha".into())));
        // Edit Style: OK, Tab to Cancel, Tab into the name
        let mut wp = list();
        keys(&mut wp, "3");
        assert_eq!(bg(&wp, " OK "), sel, "{}", screen(&wp));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, " Cancel "), sel);
        assert_ne!(bg(&wp, " OK "), sel);
        wp.input(Input::Func(Func::Tab));
        keys(&mut wp, "x");
        wp.input(Input::Func(Func::Tab));
        assert_eq!(wp.ed_ref().doc.styles[0].name, "Alphax");
        keys(&mut wp, "!");
        wp.input(Input::Func(Func::Tab));
        assert_eq!(wp.ed_ref().doc.styles[0].description, "the first!");
        assert_eq!(bg(&wp, "Style Type"), sel, "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("Character"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Cancel));
        // back from OK: Show Style Off Codes, Space ticks it
        let mut wp = list();
        keys(&mut wp, "3");
        let back = if screen(&wp).contains("Enter Key Action") { 2 } else { 1 };
        for _ in 0..back {
            wp.input(Input::Func(Func::MarRel));
        }
        assert_eq!(bg(&wp, "Show Style Off"), sel, "{}", screen(&wp));
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("[X] Show Style Off Codes"), "{}", screen(&wp));
        // Enter on OK leaves the box for the list
        wp.input(Input::Func(Func::Tab));
        wp.input(Input::Func(Func::Tab));
        if back == 1 {
            wp.input(Input::Func(Func::MarRel));
        }
        assert_eq!(bg(&wp, " OK "), sel, "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(screen(&wp).contains("═ Style List ═"), "{}", screen(&wp));
        crate::dlg::set(false);
    }
}
