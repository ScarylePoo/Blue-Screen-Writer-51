//! The screens of the 6.x macro language: the boxes of GETSTRING,
//! GETNUMBER, GETUNITS and MENULIST and the dialogs a macro builds with
//! DLGCREATE / DLGCONTROL / DLGEND, all drawn with the program's own
//! dialog boxes (`dlg.rs`) in either interface.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::mac6::{Val, parse_number, unit_text};
use crate::mac6_vm::Target;
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::rc::Rc;

pub fn beep() {
    crate::sys::beep();
}

/// One line of text being typed, with its cursor.
#[derive(Default, Clone)]
struct Field {
    text: Vec<char>,
    cur: usize,
    max: Option<usize>,
}

impl Field {
    fn new(s: &str, max: Option<usize>) -> Field {
        let text: Vec<char> = s.chars().collect();
        Field { cur: text.len(), text, max }
    }
    fn string(&self) -> String {
        self.text.iter().collect()
    }
    /// True when the key was one of the field's.
    fn key(&mut self, i: &Input) -> bool {
        match i {
            Input::Char(c) if !c.is_control() => {
                if self.max.is_none_or(|m| self.text.len() < m) {
                    self.text.insert(self.cur, *c);
                    self.cur += 1;
                }
            }
            Input::Func(Func::Backspace) => {
                if self.cur > 0 {
                    self.cur -= 1;
                    self.text.remove(self.cur);
                }
            }
            Input::Func(Func::Del) => {
                if self.cur < self.text.len() {
                    self.text.remove(self.cur);
                }
            }
            Input::Func(Func::Left) => self.cur = self.cur.saturating_sub(1),
            Input::Func(Func::Right) => self.cur = (self.cur + 1).min(self.text.len()),
            Input::Func(Func::Home) => self.cur = 0,
            Input::Func(Func::End) => self.cur = self.text.len(),
            Input::Func(Func::DelEol) => self.text.truncate(self.cur),
            _ => return false,
        }
        true
    }
    /// Draw in `w` cells; the cursor goes to the grid when `focus`.
    fn draw(&self, g: &mut Grid, x: usize, y: usize, w: usize, focus: bool) {
        let w = w.max(1);
        // (a field not being typed in shows its text from the start: "999" in three cells)
        let first = if focus { (self.cur + 1).saturating_sub(w) } else { 0 };
        g.fill_row(y, x, x + w, ' ', dlg::BTN);
        let s: String = self.text.iter().skip(first).take(w).collect();
        g.text(x, y, &s, dlg::BTN);
        if focus {
            g.cursor = Some((x + self.cur - first, y));
        }
    }
}

// ------------------------------------------- GETSTRING, GETNUMBER, GETUNITS

struct GetBox {
    title: String,
    prompt: Vec<String>,
    /// 0 text, 1 number, 2 measurement.
    kind: u8,
    field: Field,
    unit: f64,
    out: Rc<RefCell<Option<Val>>>,
    /// the focus: 0 the field, 1 OK, 2 Cancel
    focus: dlg::Focus,
}

fn wrap(s: &str, w: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > w {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}

pub fn get_box(title: &str, prompt: &str, kind: u8, max: Option<usize>, unit: f64, out: Rc<RefCell<Option<Val>>>) -> Box<dyn Screen> {
    Box::new(GetBox { title: title.to_string(), prompt: wrap(prompt, 56), kind, field: Field::new("", max), unit, out, focus: dlg::Focus::new(0) })
}

impl Screen for GetBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab and the arrows: the field, OK, Cancel (Left and Right are
        // the field's own); Enter or Space presses a button
        // (in the 6.2 interface)
        let at = self.focus.at;
        if dlg::on() && !(at == 0 && matches!(i, Input::Func(Func::Left | Func::Right))) && self.focus.key(i, 3) {
            return Outcome::Keep;
        }
        match (i, at) {
            (Input::Func(Func::Enter) | Input::Char(' '), 2) => return Outcome::Close,
            (Input::Char(' '), 1) => return self.input(wp, &Input::Func(Func::Enter)),
            _ => {}
        }
        match i {
            Input::Func(Func::Enter | Func::Exit) => {
                let s = self.field.string();
                *self.out.borrow_mut() = Some(match self.kind {
                    0 => Val::Str(s),
                    1 => Val::Num(parse_number(&s).map(|v| v.num().trunc()).unwrap_or(0.0)),
                    _ => Val::Unit(parse_number(&s).map(|v| v.wpu(self.unit)).unwrap_or(0.0)),
                });
                Outcome::Close
            }
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            other => {
                self.field.key(other);
                Outcome::Keep
            }
        }
    }
    // (as 6.2 draws it: a blank line, the prompt, the field in a box of
    // its own as wide as its length (else as the box), OK and Cancel at the right)
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let text = self.prompt.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(dlg::width(&self.title) + 4);
        let (inner, fw) = match self.field.max {
            Some(m) => {
                let fw = m.clamp(1, 70);
                (text.max(fw + 4).max(22), fw)
            }
            None => {
                let inner = (text + 2).max(22);
                (inner, inner - 3)
            }
        };
        let (w, h) = (inner + 2, self.prompt.len() + 7);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, &self.title);
        for (k, l) in self.prompt.iter().enumerate() {
            g.text(x + 2, y + 2 + k, l, dlg::BOX);
        }
        let fy = y + 2 + self.prompt.len();
        let at = self.focus.at;
        dlg::inner(g, x + 1, fy, fw + 2, 3, "");
        self.field.draw(g, x + 2, fy + 1, fw, at == 0);
        let bx = x + w - 19;
        dlg::button(wp, g, bx, fy + 3, "OK", at != 2, Input::Func(Func::Enter));
        dlg::button(wp, g, bx + 8, fy + 3, "Cancel", at == 2, Input::Func(Func::Cancel));
        match at {
            1 => g.cursor = Some((bx + 1, fy + 3)),
            2 => g.cursor = Some((bx + 9, fy + 3)),
            _ => {}
        }
    }
}

// ----------------------------------------------------------------- MENULIST

struct MenuList {
    title: String,
    items: Vec<String>,
    sel: usize,
    pos: Option<(usize, usize)>,
    out: Rc<RefCell<Option<Val>>>,
}

pub fn menu_list(title: &str, items: Vec<String>, pos: Option<(usize, usize)>, out: Rc<RefCell<Option<Val>>>) -> Box<dyn Screen> {
    Box::new(MenuList { title: title.to_string(), items, sel: 0, pos, out })
}

impl MenuList {
    fn pick(&mut self, k: usize) -> Outcome {
        *self.out.borrow_mut() = Some(Val::Num(k as f64 + 1.0));
        Outcome::Close
    }
}

impl Screen for MenuList {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.items.len();
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Enter | Func::Exit) if n > 0 => return self.pick(self.sel),
            Input::Func(Func::Up) => self.sel = self.sel.checked_sub(1).unwrap_or(n.saturating_sub(1)),
            Input::Func(Func::Down) if n > 0 => self.sel = (self.sel + 1) % n,
            Input::Char(c) => {
                if let Some(d) = c.to_digit(10).filter(|d| (1..=9).contains(d) && (*d as usize) <= n) {
                    return self.pick(d as usize - 1);
                }
                let c = c.to_ascii_lowercase();
                if let Some(k) = self.items.iter().position(|it| dlg::mnemonic(it) == Some(c)) {
                    return self.pick(k);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if n < self.items.len() { self.pick(n) } else { Outcome::Keep }
    }
    // (as 6.2 draws it: the numbered choices between blank lines, OK and Cancel below)
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let inner = self.items.iter().map(|l| dlg::width(l) + 6).max().unwrap_or(0).max(dlg::width(&self.title) + 4).max(22);
        let (w, h) = (inner + 2, self.items.len() + 5);
        let (x, y) = match self.pos {
            Some((x, y)) => (x.min(g.cols.saturating_sub(w)), y.min(g.rows.saturating_sub(h))),
            None => dlg::place(g, w, h),
        };
        dlg::frame(g, x, y, w, h, &self.title);
        for (k, it) in self.items.iter().enumerate() {
            let r = y + 2 + k;
            if r + 1 >= g.rows {
                break;
            }
            let num = if k < 9 { format!("{}. ", k + 1) } else { "   ".to_string() };
            let c = g.text(x + 2, r, &num, dlg::MN);
            let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
            g.text_mn(c, r, it, st, if k == self.sel { dlg::SEL } else { dlg::MN });
            wp.hit(r, x + 1, x + w - 1, HitAction::Select(k));
        }
        let (bx, by) = (x + w - 19, y + h - 2);
        if by + 1 < g.rows {
            dlg::button(wp, g, bx, by, "OK", false, Input::Func(Func::Enter));
            dlg::button(wp, g, bx + 8, by, "Cancel", false, Input::Func(Func::Cancel));
        }
    }
}

// ------------------------------------------- DLGCREATE / DLGCONTROL / DLGEND

pub const CTL_LABEL: i64 = 0;
pub const CTL_OPTION: i64 = 1;
pub const CTL_BUTTON: i64 = 2;
pub const CTL_CHECK: i64 = 3;
pub const CTL_RADIO: i64 = 4;
pub const CTL_NUMBER: i64 = 5;
pub const CTL_MEASURE: i64 = 6;
pub const CTL_TEXT: i64 = 7;
pub const CTL_FILE: i64 = 8;
pub const CTL_DROP: i64 = 10;

const STY_OK: i64 = 1;
const STY_CANCEL: i64 = 2;
const STY_NO_NUMBER: i64 = 512;
const STY_GRAY: i64 = 4096;
const STY_INITIAL: i64 = 16384;
const DLG_NO_OK: i64 = 1;
const DLG_NO_CANCEL: i64 = 2;
const DLG_EXIT: i64 = 16;

#[derive(Clone)]
pub enum CtlVal {
    None,
    Check(bool),
    Text(String),
    /// The entries and the chosen one.
    List(Vec<String>, usize),
}

impl CtlVal {
    /// The value a control starts with, from its variable.
    pub fn of(kind: i64, v: Option<Val>, _unit: f64) -> CtlVal {
        match kind {
            CTL_CHECK | CTL_RADIO => CtlVal::Check(v.is_some_and(|v| v.truth())),
            CTL_NUMBER | CTL_MEASURE | CTL_TEXT | CTL_FILE => CtlVal::Text(match v {
                Some(Val::Unit(w)) => unit_text(w),
                Some(v) => v.text(),
                None => String::new(),
            }),
            _ => CtlVal::None,
        }
    }
}

pub struct Ctl {
    pub kind: i64,
    pub target: Option<Target>,
    pub title: String,
    pub style: i64,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub w: Option<i64>,
    pub h: Option<i64>,
    pub value: CtlVal,
}

pub struct DlgDef {
    pub result: Target,
    pub title: String,
    pub style: i64,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub w: Option<i64>,
    pub h: Option<i64>,
    pub controls: Vec<Ctl>,
}

/// Where a control stands inside the box, and its number.
struct Place {
    x: usize,
    y: usize,
    num: Option<usize>,
}

pub struct DlgState {
    def: DlgDef,
    places: Vec<Place>,
    fields: Vec<Option<Field>>,
    /// Index of the control with the focus; controls.len() = OK, +1 = Cancel.
    focus: usize,
    w: usize,
    h: usize,
    /// 0 OK, -1 Cancel, n = control n dismissed the dialog.
    pub closed_by: i64,
    /// Cancel was pressed in a dialog that has no Cancel: a Cancel for the macro.
    pub aborted: bool,
}

/// The lines of a control's title: a line break in the title of a field or
/// a button shows as two spaces (6.2 keeps such a title on one line).
fn title_lines(c: &Ctl) -> Vec<String> {
    if c.kind == CTL_LABEL { c.title.split('\n').map(str::to_string).collect() } else { vec![c.title.replace('\n', "  ")] }
}

/// The width of an entry field: the macro's, or as 6.2 makes it (a number six columns).
fn field_width(c: &Ctl) -> usize {
    c.w.filter(|w| *w > 0).map(|w| w as usize).unwrap_or(if c.kind == CTL_NUMBER { 6 } else { 20 })
}

/// A title as 6.2 shows it: `^^` is one `^`.
fn shown(s: &str) -> String {
    s.replace("^^", "^")
}

fn is_entry(kind: i64) -> bool {
    matches!(kind, CTL_NUMBER | CTL_MEASURE | CTL_TEXT | CTL_FILE)
}

impl DlgState {
    pub fn new(mut def: DlgDef) -> DlgState {
        // (places and sizes a macro gives as it likes: within what a screen can hold, so
        // that the arithmetic below never overflows)
        let fit = |v: &mut Option<i64>| *v = v.map(|v| v.clamp(-1, 999));
        for v in [&mut def.x, &mut def.y, &mut def.w, &mut def.h] {
            fit(v);
        }
        for c in &mut def.controls {
            for v in [&mut c.x, &mut c.y, &mut c.w, &mut c.h] {
                fit(v);
            }
        }
        let mut places = Vec::new();
        // (the place of a control counts from the box's corner, as in 6.2:
        // without a place of its own, a control stands at the column of the
        // one before and below it, a blank line between unless it gives its
        // height; the first one at 2,2)
        let (mut cur_x, mut cur_y, mut num) = (2usize, 2usize, 0usize);
        let (mut maxw, mut last) = (dlg::width(&def.title) + 4, 1usize);
        for c in &def.controls {
            let numbered = !matches!(c.kind, CTL_LABEL | CTL_BUTTON) && c.style & STY_NO_NUMBER == 0;
            if numbered {
                num += 1;
            }
            let x = c.x.filter(|x| *x > 0).map(|x| x as usize).unwrap_or(cur_x);
            let y = c.y.filter(|y| *y > 0).map(|y| y as usize).unwrap_or(cur_y);
            let lines = title_lines(c).len().max(1);
            let list_rows = match &c.value {
                CtlVal::List(items, _) if c.kind != CTL_DROP => c.h.map(|h| h.max(1) as usize).unwrap_or(items.len().min(6)),
                _ => 0,
            };
            let rows = c.h.filter(|h| *h > 0).map(|h| h as usize).unwrap_or(lines + list_rows);
            cur_y = y + c.h.filter(|h| *h > 0).map(|h| h as usize).unwrap_or(rows + 1);
            cur_x = x;
            let label_w = title_lines(c).iter().map(|l| dlg::width(&shown(l))).max().unwrap_or(0) + if numbered { 3 } else { 0 } + match &c.value {
                CtlVal::Check(_) => 4,
                _ => 0,
            } + if c.kind == CTL_BUTTON { 2 } else { 0 };
            let field_w = if c.kind == CTL_DROP { c.w.filter(|w| *w > 0).map(|w| w as usize).unwrap_or(20) } else if is_entry(c.kind) { field_width(c) + 2 } else { 0 };
            let list_w = match &c.value {
                CtlVal::List(items, _) if c.kind != CTL_DROP => items.iter().map(|s| s.chars().count()).max().unwrap_or(0) + 4,
                _ => 0,
            };
            let own_w = if c.kind == CTL_LABEL && c.h.is_some_and(|h| h >= 3) { c.w.unwrap_or(0).max(0) as usize } else { 0 };
            maxw = maxw.max(x + (label_w + field_w).max(list_w).max(own_w));
            last = last.max(y + rows - 1);
            places.push(Place { x, y, num: numbered.then_some(num) });
        }
        let buttons = def.style & (DLG_NO_OK | DLG_NO_CANCEL) != (DLG_NO_OK | DLG_NO_CANCEL);
        let w = def.w.filter(|w| *w > 0).map(|w| w as usize).unwrap_or(maxw + 2).max(if buttons { 24 } else { 8 });
        let h = def.h.filter(|h| *h > 0).map(|h| h as usize).unwrap_or(last + if buttons { 4 } else { 2 }).max(3);
        let fields = def.controls.iter().map(|c| match &c.value {
            CtlVal::Text(s) if is_entry(c.kind) => Some(Field::new(s, None)),
            _ => None,
        }).collect();
        let mut st = DlgState { def, places, fields, focus: 0, w, h, closed_by: -1, aborted: false };
        let n = st.def.controls.len();
        // (as the real 6.2 opens such a box: on OK, no field being edited, so that Enter is OK;
        // a number or a mnemonic goes to a control)
        let ok = (st.def.style & DLG_NO_OK == 0).then_some(n);
        st.focus = st.def.controls.iter().position(|c| c.style & STY_INITIAL != 0).or(ok).or_else(|| (0..n + 2).find(|k| st.focusable(*k))).unwrap_or(n);
        st
    }

    fn focusable(&self, k: usize) -> bool {
        let n = self.def.controls.len();
        if k == n {
            return self.def.style & DLG_NO_OK == 0;
        }
        if k == n + 1 {
            return self.def.style & DLG_NO_CANCEL == 0;
        }
        self.def.controls.get(k).is_some_and(|c| c.kind != CTL_LABEL && c.style & STY_GRAY == 0)
    }

    fn move_focus(&mut self, forward: bool) {
        let n = self.def.controls.len() + 2;
        let mut k = self.focus;
        for _ in 0..n {
            k = if forward { (k + 1) % n } else { (k + n - 1) % n };
            if self.focusable(k) {
                self.focus = k;
                return;
            }
        }
    }

    /// Choose control `k`: true when that closes the dialog.
    fn activate(&mut self, k: usize) -> bool {
        let n = self.def.controls.len();
        if k == n {
            self.closed_by = 0;
            return true;
        }
        if k == n + 1 {
            self.closed_by = -1;
            return true;
        }
        if !self.focusable(k) {
            return false;
        }
        self.focus = k;
        let (kind, style) = (self.def.controls[k].kind, self.def.controls[k].style);
        match kind {
            CTL_OPTION | CTL_BUTTON => {
                self.closed_by = if kind == CTL_BUTTON && style & STY_OK != 0 {
                    0
                } else if kind == CTL_BUTTON && style & STY_CANCEL != 0 {
                    -1
                } else {
                    k as i64 + 1
                };
                return true;
            }
            CTL_CHECK => {
                if let CtlVal::Check(on) = &mut self.def.controls[k].value {
                    *on = !*on;
                }
            }
            CTL_RADIO => {
                // the radio buttons next to each other are one group
                let c = &self.def.controls;
                let (mut a, mut z) = (k, k);
                while a > 0 && c[a - 1].kind == CTL_RADIO {
                    a -= 1;
                }
                while z + 1 < c.len() && c[z + 1].kind == CTL_RADIO {
                    z += 1;
                }
                for j in a..=z {
                    self.def.controls[j].value = CtlVal::Check(j == k);
                }
            }
            _ => {}
        }
        if self.def.style & DLG_EXIT != 0 {
            self.closed_by = k as i64 + 1;
            return true;
        }
        false
    }

    fn key(&mut self, i: &Input) -> bool {
        let n = self.def.controls.len();
        let in_field = self.fields.get(self.focus).is_some_and(|f| f.is_some());
        let in_list = self.def.controls.get(self.focus).is_some_and(|c| matches!(c.value, CtlVal::List(..)));
        match i {
            Input::Func(Func::Cancel | Func::Esc) => {
                self.closed_by = -1;
                self.aborted = self.def.style & DLG_NO_CANCEL != 0;
                return true;
            }
            Input::Func(Func::Exit) => {
                self.closed_by = 0;
                return true;
            }
            Input::Func(Func::Enter) => {
                if in_field || in_list {
                    // Enter in an entry field ends the entry: on to OK
                    if self.def.style & DLG_NO_OK == 0 {
                        self.focus = n;
                    } else {
                        self.move_focus(true);
                    }
                    return false;
                }
                let k = self.focus;
                let closes = k >= n || matches!(self.def.controls[k].kind, CTL_OPTION | CTL_BUTTON);
                if closes || self.def.style & DLG_NO_OK != 0 {
                    return self.activate(k);
                }
                self.closed_by = 0;
                return true;
            }
            Input::Func(Func::Tab) => self.move_focus(true),
            Input::Func(Func::MarRel) => self.move_focus(false),
            Input::Func(Func::Up | Func::Down) if in_list => {
                if let Some(Ctl { value: CtlVal::List(items, sel), .. }) = self.def.controls.get_mut(self.focus) {
                    if *i == Input::Func(Func::Up) {
                        *sel = sel.saturating_sub(1);
                    } else if *sel + 1 < items.len() {
                        *sel += 1;
                    }
                }
            }
            Input::Func(Func::Down) => self.move_focus(true),
            Input::Func(Func::Up) => self.move_focus(false),
            Input::Func(Func::Right) if !in_field => self.move_focus(true),
            Input::Func(Func::Left) if !in_field => self.move_focus(false),
            other if in_field => {
                let kind = self.def.controls[self.focus].kind;
                let ok = match other {
                    Input::Char(c) if kind == CTL_NUMBER => c.is_ascii_digit() || *c == '-' || *c == '.',
                    Input::Char(c) if kind == CTL_FILE => c.is_ascii() && *c != ' ',
                    _ => true,
                };
                if ok {
                    if let Some(Some(f)) = self.fields.get_mut(self.focus) {
                        f.key(other);
                    }
                }
            }
            Input::Char(' ') if self.focus < n => return self.activate(self.focus),
            Input::Char(c) => {
                let low = c.to_ascii_lowercase();
                let by_num = c.to_digit(10).and_then(|d| self.places.iter().position(|p| p.num == Some(d as usize)));
                let by_mn = || self.def.controls.iter().position(|ctl| ctl.kind != CTL_LABEL && dlg::mnemonic(&ctl.title) == Some(low));
                if let Some(k) = by_num.or_else(by_mn) {
                    return self.activate(k);
                }
            }
            _ => {}
        }
        false
    }

    /// What the controls give back to their variables.
    pub fn results(&self, unit: f64) -> Vec<(Target, Val)> {
        let mut out = Vec::new();
        for (k, c) in self.def.controls.iter().enumerate() {
            let Some(t) = &c.target else { continue };
            let text = self.fields[k].as_ref().map(|f| f.string()).unwrap_or_default();
            let v = match (&c.value, c.kind) {
                (CtlVal::Check(on), _) => Val::Num(if *on { 1.0 } else { 0.0 }),
                (CtlVal::List(_, sel), _) => Val::Num(*sel as f64 + 1.0),
                (_, CTL_NUMBER) => Val::Num(parse_number(&text).map(|v| v.num()).unwrap_or(0.0)),
                (_, CTL_MEASURE) => Val::Unit(parse_number(&text).map(|v| v.wpu(unit)).unwrap_or(0.0)),
                (CtlVal::Text(_), _) => Val::Str(text),
                (CtlVal::None, _) => continue,
            };
            out.push((t.clone(), v));
        }
        out
    }
}

struct MacroDialog(Rc<RefCell<DlgState>>);

pub fn dialog(state: Rc<RefCell<DlgState>>) -> Box<dyn Screen> {
    Box::new(MacroDialog(state))
}

impl Screen for MacroDialog {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        if self.0.borrow_mut().key(i) { Outcome::Close } else { Outcome::Keep }
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if self.0.borrow_mut().activate(n) { Outcome::Close } else { Outcome::Keep }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = self.0.borrow();
        let (w, h) = (st.w.min(g.cols), st.h.min(g.rows.saturating_sub(1)));
        let (x, y) = match (st.def.x, st.def.y) {
            (Some(x), Some(y)) if x >= 0 && y >= 0 => ((x as usize).min(g.cols - w), (y as usize).min(g.rows - h)),
            // (centred as 6.2 centres a macro's box: half a column to the left)
            _ => ((g.cols.saturating_sub(w + 1)) / 2, (g.rows.saturating_sub(h) / 2).max(usize::from(g.rows > h))),
        };
        dlg::frame(g, x, y, w, h, &st.def.title);
        let n = st.def.controls.len();
        for (k, c) in st.def.controls.iter().enumerate() {
            let p = &st.places[k];
            let (cx, cy) = (x + p.x, y + p.y);
            if cy + 1 >= y + h || cx + 1 >= x + w {
                continue;
            }
            let focus = st.focus == k;
            // a label with a height of three or more: a frame (its title in the top line)
            if c.kind == CTL_LABEL && c.h.is_some_and(|h| h >= 3) {
                let (fw, fh) = (c.w.unwrap_or(0).max(0) as usize, c.h.unwrap_or(0) as usize);
                dlg::group(g, cx, cy, fw.min((x + w).saturating_sub(cx + 1)), fh.min((y + h).saturating_sub(cy + 1)), &shown(&c.title));
                continue;
            }
            let mut col = cx;
            if let Some(num) = p.num {
                // (from the tenth on, the control's letter stands in place of a number)
                let tag = if num <= 9 { num.to_string() } else { dlg::mnemonic(&c.title).map(|m| m.to_ascii_uppercase().to_string()).unwrap_or_default() };
                if !tag.is_empty() {
                    col = g.text(col, cy, &format!("{tag}. "), dlg::MN);
                }
            }
            let mark = match (&c.value, c.kind) {
                (CtlVal::Check(on), CTL_CHECK) => Some(if *on { "[X] " } else { "[ ] " }),
                (CtlVal::Check(on), _) => Some(if *on { "(•) " } else { "( ) " }),
                _ => None,
            };
            if let Some(m) = mark {
                col = g.text(col, cy, m, dlg::BOX);
            }
            let mut end = col;
            for (j, line) in title_lines(c).iter().enumerate() {
                let line = shown(line);
                end = end.max(if c.kind == CTL_BUTTON {
                    // (a button keeps the spaces of its title: 6.2 draws them)
                    dlg::button(wp, g, col, cy + j, &line, focus, Input::Char('\0'))
                } else {
                    g.text_mn(col, cy + j, line.trim_start_matches(' '), if focus { dlg::SEL } else { dlg::BOX }, dlg::MN)
                });
            }
            if let Some(f) = &st.fields[k] {
                let fw = field_width(c).min((x + w).saturating_sub(end + 3));
                f.draw(g, end + 2, cy, fw, focus);
                end += 2 + fw;
            }
            match &c.value {
                // a drop-down list: its chosen entry on one line (Up and Down choose)
                CtlVal::List(items, sel) if c.kind == CTL_DROP => {
                    // (`[ entry    ↓]`, one column less than the width the macro gives)
                    let fw = c.w.filter(|w| *w > 0).map(|w| w as usize).unwrap_or(20).saturating_sub(1).min((x + w).saturating_sub(end + 3));
                    if fw >= 5 {
                        let it: String = items.get(*sel).map(|s| s.chars().take(fw - 5).collect()).unwrap_or_default();
                        let pad = fw - 5 - it.chars().count();
                        g.text(end + 1, cy, &format!("[ {it}{} ↓]", " ".repeat(pad)), if focus { dlg::SEL } else { dlg::BOX });
                        end += 1 + fw;
                    }
                }
                CtlVal::List(items, sel) => {
                    let rows = c.h.map(|h| h.max(1) as usize).unwrap_or(items.len().min(6));
                    let first = (sel + 1).saturating_sub(rows);
                    for (r, it) in items.iter().enumerate().skip(first).take(rows) {
                        if cy + 1 + r - first + 1 >= y + h {
                            break;
                        }
                        let st_ = if r == *sel { if focus { dlg::SEL } else { dlg::BTN } } else { dlg::BOX };
                        g.text(cx + 2, cy + 1 + r - first, &format!(" {it} "), st_);
                    }
                }
                _ => {}
            }
            if c.kind != CTL_LABEL {
                wp.hit(cy, cx, end.max(cx + 1), HitAction::Select(k));
            }
        }
        // OK and Cancel
        let by = y + h - 2;
        // (as in 6.2: `OK      Cancel` three cells from the right side)
        let mut bx = x + w.saturating_sub(19);
        if st.def.style & DLG_NO_OK == 0 {
            dlg::button_hit(wp, g, bx, by, "OK", st.focus == n, Some(HitAction::Select(n)));
        }
        // (Cancel alone keeps its place at the right)
        bx += 8;
        if st.def.style & DLG_NO_CANCEL == 0 {
            dlg::button_hit(wp, g, bx, by, "Cancel", st.focus == n + 1, Some(HitAction::Select(n + 1)));
        }
    }
}

// ---------------------------------------------------------------- recording

/// Ctrl-F10 with "Macros Recorded as: 6.2 commands": what was done so
/// far, as source lines.  Keys on the editing screen become their
/// commands at once; what a menu did is told from the document before
/// and after it (the codes it inserted become their commands).
#[derive(Default)]
pub struct Recorder {
    pub name: String,
    pub desc: String,
    pub lines: Vec<String>,
    /// Text typed and not yet written as a Type command.
    typed: String,
    /// Things that could not be recorded as a command.
    pub skipped: usize,
    /// A menu is open: depth of the screens below it, the document and
    /// state before it, the key that opened it.
    menu: Option<(usize, Snap, Input)>,
}

struct Snap {
    els: Vec<El>,
    block: bool,
    path: Option<std::path::PathBuf>,
    cursor: usize,
    doc: usize,
}

pub struct RecBefore {
    depth: usize,
    at_edit: bool,
    home: u8,
    snap: Option<Snap>,
    block: bool,
}

use crate::doc::{Attr, Code, El};

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn snap(wp: &Wp) -> Snap {
    let e = wp.ed_ref();
    Snap { els: e.doc.els.clone(), block: e.block_anchor.is_some(), path: e.path.clone(), cursor: e.cursor, doc: wp.cur }
}

fn at_edit(wp: &Wp) -> bool {
    wp.screens.last().is_none_or(|s| s.kind() == ScreenKind::SubEdit)
}

impl Recorder {
    fn flush(&mut self) {
        if !self.typed.is_empty() {
            let t = std::mem::take(&mut self.typed);
            self.lines.push(format!("Type({})", quote(&t)));
        }
    }
    fn cmd(&mut self, c: &str) {
        self.flush();
        self.lines.push(c.to_string());
    }
    fn skip(&mut self) {
        self.flush();
        self.skipped += 1;
        if self.lines.last().is_none_or(|l| !l.starts_with("// (not recorded")) {
            self.lines.push("// (not recorded: an action that has no macro command here)".to_string());
        }
    }

    /// The commands for what changed in the document while a menu was open.
    fn diff(&mut self, wp: &Wp, before: &Snap, opener: &Input) {
        let new = &wp.ed_ref().doc.els;
        let old = &before.els;
        let p = old.iter().zip(new.iter()).take_while(|(a, c)| a == c).count();
        let s = old[p..].iter().rev().zip(new[p..].iter().rev()).take_while(|(a, c)| a == c).count();
        let (removed, inserted) = (&old[p..old.len() - s], &new[p..new.len() - s]);
        if wp.cur != before.doc {
            return self.cmd(&format!("SwitchDoc({})", wp.cur + 1));
        }
        if removed.is_empty() && inserted.is_empty() {
            let e = wp.ed_ref();
            if e.path != before.path {
                if let Some(path) = &e.path {
                    return self.cmd(&format!("FileSave({})", quote(&path.to_string_lossy())));
                }
            }
            if matches!(opener, Input::Func(Func::SearchFwd | Func::SearchBack)) && !wp.last_search.is_empty() {
                self.cmd(&format!("SearchString({})", quote(&crate::ui::els_to_prompt(&wp.last_search))));
                return self.cmd(if *opener == Input::Func(Func::SearchFwd) { "SearchNext" } else { "SearchPrevious" });
            }
            let _ = before.cursor;
            if *opener != Input::Func(Func::Cancel) && *opener != Input::Func(Func::Help) {
                self.skip();
            }
            return;
        }
        if inserted.is_empty() {
            // text went away: the block, or the rest of the page
            return match opener {
                Input::Func(Func::Del | Func::Backspace) if before.block => self.cmd("BlockDelete"),
                Input::Func(Func::DelEop) => self.cmd("DeleteToEndOfPage"),
                _ => self.skip(),
            };
        }
        // what was inserted, in its order: text and the commands of the codes
        let mut any_unknown = !removed.is_empty() && !removed.iter().all(|e| matches!(e, El::Code(_)));
        let mut text = String::new();
        let mut out: Vec<String> = Vec::new();
        for e in inserted {
            match e {
                El::Ch(c) => text.push(*c),
                El::Code(c) => {
                    if !text.is_empty() {
                        out.push(format!("Type({})", quote(&std::mem::take(&mut text))));
                    }
                    match crate::mac6c::record_code(c, before.block) {
                        Some(cmd) if cmd.is_empty() => {}
                        Some(cmd) => out.push(cmd),
                        None => any_unknown = true,
                    }
                }
            }
        }
        if !text.is_empty() {
            out.push(format!("Type({})", quote(&text)));
        }
        for c in out {
            self.cmd(&c);
        }
        if any_unknown {
            self.skip();
        }
    }
}

/// Is a 6.x-style recording going on?
pub fn recording(wp: &Wp) -> bool {
    wp.mac6.as_ref().is_some_and(|v| v.rec.is_some())
}

/// Ctrl-F10 with the 6.2 way of recording: start.
pub fn start_recording(wp: &mut Wp, name: &str, desc: &str) {
    let mut vm = wp.mac6.take().unwrap_or_default();
    vm.rec = Some(Recorder { name: name.to_string(), desc: desc.to_string(), ..Default::default() });
    wp.mac6 = Some(vm);
}

/// The source a recording gives.
pub fn recorded_source(r: &mut Recorder) -> String {
    r.flush();
    let mut src = String::new();
    if !r.desc.trim().is_empty() {
        src.push_str(&format!("// {}\n", r.desc.trim()));
    }
    src.push_str("DISPLAY(Off!)\n");
    for l in &r.lines {
        src.push_str(l);
        src.push('\n');
    }
    src
}

/// Ctrl-F10 again: write the macro.  False: no 6.x recording was going on.
pub fn stop_recording(wp: &mut Wp) -> bool {
    let Some(mut r) = wp.mac6.as_mut().and_then(|v| v.rec.take()) else { return false };
    let src = recorded_source(&mut r);
    let path = crate::macros::macro_path(wp, &r.name);
    let file = path.file_name().map(|n| n.to_string_lossy().to_uppercase()).unwrap_or_default();
    // (in tests only in the test's folder or the tests' settings folder)
    if let Err(crate::mac6_vm::Stop::Error(m)) = crate::mac6c::file_ok(path.clone()) {
        wp.flash(&format!("ERROR: {m}"));
        return true;
    }
    match std::fs::write(&path, crate::mac6::encode(&src)) {
        Ok(()) if r.skipped > 0 => wp.flash(&format!("{file} recorded; {} action(s) have no macro command and were left out", r.skipped)),
        Ok(()) => wp.flash(&format!("{file} recorded")),
        Err(e) => wp.flash(&format!("ERROR: Can't write {} -- {e}", path.display())),
    }
    true
}

/// Before a key goes to the program while recording.
pub fn rec_before(wp: &Wp, i: &Input) -> Option<RecBefore> {
    if !recording(wp) || crate::mac6_vm::is_running(wp) || crate::wpm::is_running(wp) {
        return None;
    }
    let edit = at_edit(wp);
    let menu_open = wp.mac6.as_ref().is_some_and(|v| v.rec.as_ref().is_some_and(|r| r.menu.is_some()));
    Some(RecBefore { depth: wp.screens.len(), at_edit: edit, home: wp.home_count, snap: (edit && !menu_open && matches!(i, Input::Func(_))).then(|| snap(wp)), block: wp.ed_ref().block_anchor.is_some() })
}

/// After the key: what it did, as a command.
pub fn rec_after(wp: &mut Wp, b: Option<RecBefore>, i: &Input) {
    let Some(b) = b else { return };
    let Some(mut vm) = wp.mac6.take() else { return };
    if let Some(r) = vm.rec.as_mut() {
        record(wp, r, b, i);
    }
    wp.mac6 = Some(vm);
}

fn record(wp: &Wp, r: &mut Recorder, b: RecBefore, i: &Input) {
    let now_edit = at_edit(wp);
    // a menu that was open
    if let Some((depth, _, _)) = &r.menu {
        if wp.screens.len() <= *depth {
            let (_, before, opener) = r.menu.take().unwrap();
            r.diff(wp, &before, &opener);
        } else if now_edit {
            // the menu ended in a note, header… being edited: not told apart here
            r.menu = None;
            r.skip();
        }
        return;
    }
    if !b.at_edit {
        return;
    }
    if !now_edit && wp.screens.len() > b.depth {
        // the key opened a menu: see what it has done when it is gone
        if let Some(s) = b.snap {
            r.menu = Some((b.depth, s, i.clone()));
        }
        return;
    }
    let e = wp.ed_ref();
    let block = e.block_anchor.is_some();
    match i {
        Input::Char(c) => match (b.home, c) {
            (1.., ' ') => r.cmd("HardSpace"),
            (1.., '-') => r.cmd("MinusSign"),
            (1.., _) => r.skip(),
            _ if b.block => r.skip(),
            _ => r.typed.push(*c),
        },
        Input::Func(f) => {
            use Func::*;
            let onoff = |v: bool| if v { "On!" } else { "Off!" };
            let c: Option<String> = match (b.home, f) {
                (_, Home | Cancel | MacroDefine | Help) => Some(String::new()),
                (0, Left) => Some("PosCharPrevious".into()),
                (0, Right) => Some("PosCharNext".into()),
                (0, Up) => Some("PosLineUp".into()),
                (0, Down) => Some("PosLineDown".into()),
                (1, Left) => Some("PosScreenLeft".into()),
                (1, Right) => Some("PosScreenRight".into()),
                (2, Left) => Some("PosLineBeg".into()),
                (_, Left) => Some("PosLineVeryBeg".into()),
                (_, Right) | (_, End) => Some("PosLineEnd".into()),
                (1, Up) | (_, ScreenUp) => Some("PosScreenUp".into()),
                (1, Down) | (_, ScreenDown) => Some("PosScreenDown".into()),
                (2, Up) => Some("PosDocTop".into()),
                (_, Up) => Some("PosDocVeryTop".into()),
                (_, Down) => Some("PosDocBottom".into()),
                (_, WordLeft) => Some("PosWordPrevious".into()),
                (_, WordRight) => Some("PosWordNext".into()),
                (_, ParaUp) => Some("ParagraphUp".into()),
                (_, ParaDown) => Some("ParagraphDown".into()),
                (_, PgUp) => Some("PosPagePrevious".into()),
                (_, PgDn) => Some("PosPageNext".into()),
                // (as the real program records the two keys: On or Off, and BlockOff after a block)
                (_, Bold | Underline) => {
                    let (a, name) = if *f == Bold { (Attr::Bold, "Bold!") } else { (Attr::Underline, "Underline!") };
                    Some(if b.block {
                        format!("AttributeAppearanceOn({name}){}", if block { "" } else { "\nBlockOff" })
                    } else {
                        format!("AttributeAppearance{}({name})", if e.doc.attrs_at(e.cursor).has(a) { "On" } else { "Off" })
                    })
                }
                (_, Block) => Some(if block { "BlockOn(CharMode!)".into() } else { "BlockOff".into() }),
                (_, Typeover) => Some(format!("Typeover({})", onoff(e.typeover))),
                (_, RevealCodes) => Some(format!("RevealCodes({})", onoff(e.reveal))),
                (_, Exit) if wp.screens.len() < b.depth => Some("SubstructureExit".into()),
                (_, Switch) if !b.block => Some(format!("SwitchDoc({})", wp.cur + 1)),
                (_, Backspace) => Some("DeleteCharPrevious".into()),
                (_, Del) => Some("DeleteCharNext".into()),
                (_, DelWord) => Some("DeleteWord".into()),
                (_, DelEol) => Some("DeleteToEndOfLine".into()),
                // keys that insert codes: told from the document
                _ => None,
            };
            match (c, b.snap) {
                (Some(c), _) if c.is_empty() => {}
                (Some(c), _) => r.cmd(&c),
                (None, Some(s)) => r.diff(wp, &s, i),
                (None, None) => r.skip(),
            }
        }
    }
}

// ------------------------------------------------------------------- editor

/// The macro editor of 6.x macros: the source in the program's own
/// editing screen.  Exit compiles; with errors the list of them is shown
/// (edit again, save as it is, or give the changes up).  Ctrl-PgUp lists
/// the commands of the language to insert from.
struct MacroEditor {
    inner: Box<dyn Screen>,
}

const EDIT_TITLE: &str = "Macro (Ctrl-PgUp lists the commands)";

/// Where the editor puts the text when it is done: a macro file, or (the
/// Edit Key box of the 6.2 interface) the macro of a key of a keyboard:
/// the editor's title and what takes the text.
#[derive(Clone)]
enum Dest {
    File(std::path::PathBuf),
    Key(String, Rc<dyn Fn(&mut Wp, &str)>),
}

impl Dest {
    fn store(&self, wp: &mut Wp, src: &str) {
        match self {
            Dest::File(path) => save_source(wp, path, src),
            Dest::Key(_, f) => f(wp, src),
        }
    }
}

/// Open the source `src` of the macro file `path`, the cursor on `line`.
pub fn edit_source(wp: &mut Wp, path: std::path::PathBuf, src: &str, line: u32) {
    open_editor(wp, Dest::File(path), src, line);
}

/// The macro of a key (Edit Key, Edit/Create Macro, of the 6.2
/// interface): its source in the macro editor; when it is done (and
/// compiles, or is kept as it is) `store` takes the text.  `title` must
/// begin with "Macro" (an editor apart from the document).
pub fn edit_key_macro(wp: &mut Wp, title: &str, src: &str, store: impl Fn(&mut Wp, &str) + 'static) {
    open_editor(wp, Dest::Key(title.to_string(), Rc::new(store)), src, 1);
}

fn open_editor(wp: &mut Wp, dest: Dest, src: &str, line: u32) {
    let els = crate::mac6::source_els(src);
    let at = els.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::HRt))).map(|(k, _)| k + 1).nth((line as usize).saturating_sub(2)).filter(|_| line > 1).unwrap_or(0);
    let depth = wp.screens.len();
    let title = match &dest {
        Dest::Key(t, _) => t.clone(),
        Dest::File(_) => EDIT_TITLE.to_string(),
    };
    crate::subedit::open(wp, &title, els, false, move |wp, els| {
        let src = crate::mac6::els_source(&els);
        match crate::mac6_vm::compile_for(wp, &src) {
            Ok(_) => dest.store(wp, &src),
            Err(errs) => wp.push(Box::new(ErrorList { dest, src, errs, focus: dlg::Focus::new(0) })),
        }
    });
    if wp.screens.len() == depth + 1 {
        let inner = wp.screens.pop().unwrap();
        wp.push(Box::new(MacroEditor { inner }));
    }
    wp.ed().cursor = at;
    wp.ed().modified = false;
    wp.after_edit();
}

/// Edit a macro file (a new one starts empty).
pub fn edit_file(wp: &mut Wp, path: std::path::PathBuf) {
    let src = match std::fs::read(&path) {
        Ok(d) => match crate::mac6::kind_of(&d) {
            // (a hard return inside a text is one again for editing)
            crate::mac6::Kind::Wp6(s) | crate::mac6::Kind::Text(s) => s.replace(crate::mac6::HRT_IN_TEXT, "\n"),
            crate::mac6::Kind::Compiled => return wp.flash("ERROR: This macro is in compiled form only; it has no text to edit"),
            _ => return wp.flash("ERROR: Not a command macro"),
        },
        Err(_) => String::new(),
    };
    edit_source(wp, path, &src, 1);
}

fn save_source(wp: &mut Wp, path: &std::path::Path, src: &str) {
    let file = path.file_name().map(|n| n.to_string_lossy().to_uppercase()).unwrap_or_default();
    if let Err(crate::mac6_vm::Stop::Error(m)) = crate::mac6c::file_ok(path.to_path_buf()) {
        return wp.flash(&format!("ERROR: {m}"));
    }
    match std::fs::write(path, crate::mac6::encode(src)) {
        Ok(()) => wp.flash(&format!("{file} saved")),
        Err(e) => wp.flash(&format!("ERROR: Can't write {} -- {e}", path.display())),
    }
}

impl Screen for MacroEditor {
    fn kind(&self) -> ScreenKind {
        ScreenKind::SubEdit
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if *i == Input::Func(Func::MacroCommands) {
            return Outcome::Push(Box::new(CmdList::new()));
        }
        // (the text of a program: no smart quotes, no corrections while typing)
        if let Input::Char(c) = i {
            if !c.is_control() && wp.ed_ref().block_anchor.is_none() && wp.home_count == 0 {
                wp.ed().insert_char(*c);
                wp.after_edit();
                return Outcome::Keep;
            }
        }
        self.inner.input(wp, i)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.inner.draw(wp, g)
    }
    fn full_screen(&self) -> bool {
        self.inner.full_screen()
    }
}

/// The errors the compiler found.
struct ErrorList {
    dest: Dest,
    src: String,
    errs: Vec<crate::mac6::CompileError>,
    /// the focus: 0 Edit, 1 Save as it is, 2 Do not save
    focus: dlg::Focus,
}

impl Screen for ErrorList {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // Tab and the arrows move the focus, Enter or Space chooses (6.2 interface)
        if dlg::on() && self.focus.key(i, 3) {
            return Outcome::Keep;
        }
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus.at > 0 {
            return self.input(wp, &Input::Char((b'1' + self.focus.at as u8) as char));
        }
        match i {
            Input::Char('1' | 'e' | 'E') | Input::Func(Func::Enter) => {
                let (dest, src, line) = (self.dest.clone(), self.src.clone(), self.errs[0].line);
                open_editor(wp, dest, &src, line);
                // (edit_source pushed the editor; this box goes)
                Outcome::Close
            }
            Input::Char('2' | 's' | 'S') => {
                self.dest.clone().store(wp, &self.src);
                Outcome::Close
            }
            Input::Char('3' | 'n' | 'N') | Input::Func(Func::Cancel | Func::Esc | Func::Exit) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let lines: Vec<String> = self.errs.iter().take(12).map(|e| format!("Line {}: {}", e.line, e.msg)).collect();
        let inner = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).clamp(44, g.cols.saturating_sub(8));
        let (w, h) = (inner + 4, lines.len() + 6 + usize::from(self.errs.len() > 12));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Macro Compiler: Errors");
        for (k, l) in lines.iter().enumerate() {
            let t: String = l.chars().take(inner).collect();
            g.text(x + 2, y + 1 + k, &t, dlg::BOX);
        }
        let mut r = y + 1 + lines.len();
        if self.errs.len() > 12 {
            g.text(x + 2, r, &format!("… and {} more", self.errs.len() - 12), dlg::BOX);
            r += 1;
        }
        let mut c = x + 2;
        for (k, label) in ["~Edit", "~Save as it is", "Do ~not save"].into_iter().enumerate() {
            let c0 = c;
            c = dlg::choice(wp, g, c0, r + 1, (b'1' + k as u8) as char, label, k == 0) + 3;
            if self.focus.is(k) {
                dlg::label(g, c0 + 3, r + 1, label, true);
                g.cursor = Some((c0 + 3, r + 1));
            }
        }
    }
}

/// Ctrl-PgUp in the macro editor: the commands and system variables of
/// the language; typing narrows the list, Enter inserts the one chosen
/// with the names of its parameters.
struct CmdList {
    filter: String,
    sel: usize,
    /// name, what Enter types, the line shown (optional parameters in brackets)
    items: Vec<(String, String, String)>,
}

impl CmdList {
    fn new() -> CmdList {
        let mut items: Vec<(String, String, String)> = crate::mac6_table::CMDS
            .iter()
            .map(|c| {
                let ps: Vec<&str> = c.params.iter().map(|p| p.name).collect();
                let shown: Vec<String> = c.params.iter().map(|p| if p.opt { format!("[{}]", p.name) } else { p.name.to_string() }).collect();
                let tpl = |ps: Vec<String>| if ps.is_empty() { c.name.to_string() } else { format!("{}({})", c.name, ps.join(";")) };
                (c.name.to_string(), tpl(ps.iter().map(|p| p.to_string()).collect()), tpl(shown))
            })
            .collect();
        items.extend(crate::mac6_table::SYSVARS.iter().map(|v| (format!("?{v}"), format!("?{v}"), format!("?{v}"))));
        CmdList { filter: String::new(), sel: 0, items }
    }
    fn shown(&self) -> Vec<&(String, String, String)> {
        let f = self.filter.to_lowercase();
        let mut v: Vec<&(String, String, String)> = self.items.iter().filter(|(n, ..)| n.to_lowercase().starts_with(&f)).collect();
        if v.is_empty() {
            v = self.items.iter().filter(|(n, ..)| n.to_lowercase().contains(&f)).collect();
        }
        v
    }
}

impl Screen for CmdList {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.shown().len();
        match i {
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return Outcome::Close,
            Input::Func(Func::Enter) => {
                if let Some((_, tpl, _)) = self.shown().get(self.sel) {
                    crate::mac6c::type_text(wp, &tpl.clone());
                }
                return Outcome::Close;
            }
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(10),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + 10).min(n.saturating_sub(1)),
            Input::Func(Func::Backspace) => {
                self.filter.pop();
                self.sel = 0;
            }
            Input::Char(c) if !c.is_control() => {
                self.filter.push(*c);
                self.sel = 0;
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n;
        if double { self.input(wp, &Input::Func(Func::Enter)) } else { Outcome::Keep }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (64usize.min(g.cols), g.rows.saturating_sub(4).clamp(6, 20));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Macro Commands");
        let shown = self.shown();
        let rows = h - 4;
        let first = (self.sel + 1).saturating_sub(rows);
        for (k, (_, _, tpl)) in shown.iter().enumerate().skip(first).take(rows) {
            let r = y + 1 + k - first;
            let t: String = tpl.chars().take(w - 4).collect();
            g.fill_row(r, x + 1, x + w - 1, ' ', if k == self.sel { dlg::SEL } else { dlg::BOX });
            g.text(x + 2, r, &t, if k == self.sel { dlg::SEL } else { dlg::BOX });
            wp.hit(r, x + 1, x + w - 1, HitAction::Select(k));
        }
        let c = g.text(x + 2, y + h - 2, "Name: ", dlg::BOX);
        let e = g.text(c, y + h - 2, &self.filter, dlg::BTN);
        g.cursor = Some((e, y + h - 2));
        g.text(x + w.saturating_sub(24), y + h - 2, &format!("{} of {}", shown.len(), self.items.len()), dlg::BOX);
    }
}

/// The attribute's name in the language.
pub fn attr_enum(a: Attr) -> Option<&'static str> {
    Some(match a {
        Attr::Bold => "Bold!",
        Attr::Underline => "Underline!",
        Attr::DblUnderline => "DoubleUnderline!",
        Attr::Italic => "Italics!",
        Attr::Outline => "Outline!",
        Attr::Shadow => "Shadow!",
        Attr::SmallCaps => "SmallCaps!",
        Attr::Redline => "Redline!",
        Attr::Strikeout => "Strikeout!",
        Attr::Superscript => "Superscript!",
        Attr::Subscript => "Subscript!",
        Attr::Fine => "Fine!",
        Attr::Small => "Small!",
        Attr::Large => "Large!",
        Attr::VeryLarge => "VeryLarge!",
        Attr::ExtraLarge => "ExtraLarge!",
        Attr::Hidden => return None,
    })
}
