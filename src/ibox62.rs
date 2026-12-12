//! A box of the 6.2 interface made of items at the places 6.2 draws them
//! (the Drop Cap and Graphics Line boxes, `dropcap62.rs`, `gline62.rs`):
//! numbers typed in place with or without arrows, check boxes,
//! drop-downs (one of whose choices may open a measure beside it), radio
//! buttons, items that open another box, groups whose number numbers their
//! entries, and what this program does not have, dim.
//!
//! The box works on a value of its own (`St<T>`, shared with the boxes it
//! opens); OK hands it on, Cancel puts back the value the box opened with.
//! As in 6.2 the numbers are shown while no value is being typed and no
//! list is open; Tab, Shift-Tab and the arrows move the focus (Tab into a
//! number starts typing it), Enter or Space acts on the focus, a number or
//! the marked letter on its item, F7 is OK, Esc Cancel; the mouse clicks
//! items, arrows, buttons and the choices of an open list.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// The value a box works on, shared with the boxes it opens.
pub type St<T> = Rc<RefCell<T>>;

/// What an item or a button does.
pub enum Act {
    Keep,
    /// The box closes, the value as it is now (a box over another box).
    Close,
    /// The box's OK.
    Ok,
    /// The box's Cancel: its value back as it opened.
    Cancel,
    Push(Box<dyn Screen>),
    Replace(Box<dyn Screen>),
}

/// A measure typed beside a drop-down while its choice `on` is in force
/// (Thickness Set, `0.013"`).
pub struct Fld<T> {
    /// the choices that show it
    pub on: &'static [usize],
    pub get: fn(&T, &Wp) -> String,
    pub set: fn(&mut T, &Wp, &str) -> Result<(), String>,
    /// its column, from the box's left frame line
    pub col: usize,
}

/// What an item is.
pub enum K<T> {
    /// A value typed in place, `w` wide; `spin`: its arrows ▲▼ move it.
    Num { get: fn(&T, &Wp) -> String, set: fn(&mut T, &Wp, &str) -> Result<(), String>, spin: Option<fn(&mut T, bool)>, w: usize },
    /// `[X] Label`.
    Check { get: fn(&T) -> bool, set: fn(&mut T, bool) },
    /// `[Full     ↕]`: the choices, the one in force, choose one; `w` the
    /// width of the choices in the field.
    Drop { opts: fn(&T) -> Vec<&'static str>, get: fn(&T) -> usize, set: fn(&mut T, &Wp, usize), w: usize, field: Option<Fld<T>> },
    /// `(■) Label`, and what follows it (`value`).
    Radio { get: fn(&T) -> bool, act: fn(&mut Wp, &St<T>) -> Act, value: Option<fn(&T, &Wp) -> String> },
    /// Opens a box or does something; `value` stands at the value column.
    Do { act: fn(&mut Wp, &St<T>) -> Act, value: Option<fn(&T, &Wp) -> String> },
    /// The title of a group whose entries (`members`, items without a
    /// number of their own) its number numbers.
    Group(Vec<usize>),
    /// What this program does not have: dim, never with the focus; the
    /// text after the label (`[ ]`, a value) dim as well.
    Off { check: Option<bool>, value: &'static str },
}

/// An item: its number (`'\0'`: none of its own), its label (`~` before
/// the marked letter), its line and column in the box (of the number;
/// the label stands three further), the column of its value.
pub struct It<T> {
    pub key: char,
    pub label: &'static str,
    pub k: K<T>,
    pub row: usize,
    pub col: usize,
    pub vcol: usize,
    /// dim for the value as it is now (Length of a full line)
    pub off: Option<fn(&T) -> bool>,
    /// a radio button `(■)` before the label, on when this says so
    pub radio: Option<fn(&T) -> bool>,
    /// done to the value when the item is chosen (before what it is does)
    pub pick: Option<fn(&mut T)>,
    /// the most characters a value typed in place takes
    pub max: usize,
    /// (a group) its number starts typing its first entry at once, and
    /// Enter goes on to the next entry (Border Spacing of 6.2)
    pub first: bool,
}

impl<T> It<T> {
    pub fn new(key: char, label: &'static str, k: K<T>, row: usize, col: usize, vcol: usize) -> It<T> {
        It { key, label, k, row, col, vcol, off: None, radio: None, pick: None, max: 20, first: false }
    }
    /// At most `n` characters typed in place.
    pub fn max(mut self, n: usize) -> It<T> {
        self.max = n.max(1);
        self
    }
    /// (a group) Its number types its first entry at once; Enter goes on
    /// to the next one.
    pub fn typing_first(mut self) -> It<T> {
        self.first = true;
        self
    }
    /// A radio button before the label, on while `on` says so; choosing
    /// the item does `pick`.
    pub fn radio(mut self, on: fn(&T) -> bool, pick: fn(&mut T)) -> It<T> {
        self.radio = Some(on);
        self.pick = Some(pick);
        self
    }
    pub fn off_when(mut self, f: fn(&T) -> bool) -> It<T> {
        self.off = Some(f);
        self
    }
}

/// A button of the bottom line: `keyname` (`Home,PgUp`) after its label,
/// `act` None: dim.  `col`: its column from the box's left frame line
/// (None: with OK and Cancel at the right).
pub struct Bt<T> {
    pub label: &'static str,
    pub keyname: &'static str,
    pub act: Option<fn(&mut Wp, &St<T>) -> Act>,
    pub col: Option<usize>,
}

impl<T> Bt<T> {
    pub fn at(label: &'static str, col: usize, act: Option<fn(&mut Wp, &St<T>) -> Act>) -> Bt<T> {
        Bt { label, keyname: "", act, col: Some(col) }
    }
    pub fn right(label: &'static str, act: Option<fn(&mut Wp, &St<T>) -> Act>) -> Bt<T> {
        Bt { label, keyname: "", act, col: None }
    }
}

pub fn ok_btn<T>(_: &mut Wp, _: &St<T>) -> Act {
    Act::Ok
}

pub fn cancel_btn<T>(_: &mut Wp, _: &St<T>) -> Act {
    Act::Cancel
}

/// A frame of a group: line, column, width, height (from the box's
/// corner), title (`~` before a marked letter).
pub type Frame = (usize, usize, usize, usize, &'static str);

pub struct IBox<T: Clone + 'static> {
    pub title: String,
    pub w: usize,
    pub h: usize,
    /// columns right (or left, below 0) of the centre, as 6.2 places it
    pub bias: isize,
    pub items: Vec<It<T>>,
    pub btns: Vec<Bt<T>>,
    pub frames: Vec<Frame>,
    pub texts: Vec<(usize, usize, &'static str)>,
    /// more drawing (pictures, a result shown): value, box corner
    pub more: Option<fn(&T, &Wp, &mut Grid, usize, usize)>,
    pub st: St<T>,
    start: T,
    /// what OK does with the value
    pub ok: fn(&mut Wp, &St<T>) -> Act,
    /// (tests) the keys of the items that open another box
    pub subs: Vec<char>,
    focus: usize,
    /// a value being typed: item, text, the first key replaces it
    typing: Option<(usize, String, bool)>,
    /// an open drop-down: item, the choice with the bar
    drop: Option<(usize, usize)>,
    /// a group whose entries are numbered
    group: Option<usize>,
    /// Home pressed (Home,PgUp / Home,PgDn)
    home: bool,
    /// the button the focus goes to when a value typed is taken with
    /// Enter (OK, as in the Font box of 6.2)
    dflt: usize,
    /// something done to the value (a choice, a value typed, a box opened
    /// from it): closed from outside, the box does its OK only then
    touched: bool,
    /// is the value still the one the box opened with (`compared`)?
    same: Option<fn(&T, &T) -> bool>,
    /// where the cursor stands in OK while it has the focus (from its
    /// first column: 3 on the letters, 1 in the boxes of borders of 6.2)
    pub ok_at: usize,
}

impl<T: Clone + PartialEq + 'static> IBox<T> {
    /// Closed from outside (`close_menus`), the box does its OK only if
    /// its value is no longer the one it opened with (without this: only
    /// if something was done in it).
    pub fn compared(mut self) -> IBox<T> {
        self.same = Some(|a, b| a == b);
        self
    }
}

const ROW_HIT: usize = 1 << 12;
const UP_HIT: usize = 2 << 12;
const DOWN_HIT: usize = 3 << 12;
const DROP_HIT: usize = 4 << 12;
const BTN_HIT: usize = 5 << 12;

/// A place of the focus.
#[derive(Clone, Copy, PartialEq, Debug)]
enum P {
    Item(usize),
    Btn(usize),
}

impl<T: Clone + 'static> IBox<T> {
    /// A box over `st`; its buttons OK and Cancel are added at the right
    /// after `btns`.  The focus starts on OK, as in 6.2.
    pub fn new(title: &str, w: usize, h: usize, st: St<T>, items: Vec<It<T>>, mut btns: Vec<Bt<T>>, ok: fn(&mut Wp, &St<T>) -> Act) -> IBox<T> {
        btns.push(Bt::right("OK", Some(ok_btn::<T>)));
        btns.push(Bt::right("Cancel", Some(cancel_btn::<T>)));
        let start = st.borrow().clone();
        let mut b = IBox { title: title.into(), w, h, bias: 0, items, btns, frames: vec![], texts: vec![], more: None, st, start, ok, subs: vec![], focus: 0, typing: None, drop: None, group: None, home: false, dflt: 0, touched: false, same: None, ok_at: 3 };
        let n = b.btns.len();
        b.dflt = n - 2;
        b.focus_on(P::Btn(n - 2));
        b
    }

    /// Buttons of its own in place of OK and Cancel; the focus on the last.
    pub fn with_buttons(mut self, btns: Vec<Bt<T>>) -> IBox<T> {
        self.btns = btns;
        let n = self.btns.len();
        self.dflt = n.saturating_sub(1);
        self.focus_on(P::Btn(n.saturating_sub(1)));
        self
    }

    /// The focus on button `j` (as the box opens).
    pub fn focus_button(mut self, j: usize) -> IBox<T> {
        self.dflt = j;
        self.focus_on(P::Btn(j));
        self
    }

    /// Item `k` typed at once, as the box opens (a box of one measure).
    pub fn typing_at_once(mut self, wp: &Wp, k: usize) -> IBox<T> {
        if let Some(K::Num { get, .. }) = self.items.get(k).map(|it| &it.k) {
            let v = get(&self.st.borrow(), wp);
            self.focus_on(P::Item(k));
            self.typing = Some((k, v, true));
        }
        self
    }

    /// Is item `k` an entry of a group (its letter answers only while the
    /// group is open, as its number does)?
    fn member(&self, k: usize) -> bool {
        self.items.iter().any(|it| matches!(&it.k, K::Group(m) if m.contains(&k)))
    }

    fn item_off(&self, k: usize) -> bool {
        let it = &self.items[k];
        matches!(it.k, K::Off { .. }) || it.off.is_some_and(|f| f(&self.st.borrow()))
    }

    fn places(&self) -> Vec<P> {
        let mut p: Vec<P> = (0..self.items.len()).filter(|&k| !self.item_off(k) && !matches!(self.items[k].k, K::Group(_))).map(P::Item).collect();
        p.extend((0..self.btns.len()).filter(|&j| self.btns[j].act.is_some()).map(P::Btn));
        p
    }

    fn at(&self) -> Option<P> {
        let p = self.places();
        p.get(self.focus.min(p.len().saturating_sub(1))).copied()
    }

    fn focus_on(&mut self, place: P) {
        if let Some(k) = self.places().iter().position(|&p| p == place) {
            self.focus = k;
        }
    }

    /// Where the box stands on `g`.
    fn corner(&self, g: &Grid) -> (usize, usize) {
        let (x, y) = dlg::place(g, self.w, self.h);
        let x = (x as isize + self.bias).max(0) as usize;
        (x.min(g.cols.saturating_sub(self.w.min(g.cols))), y.min(g.rows.saturating_sub(self.h.min(g.rows))))
    }

    fn run(&mut self, wp: &mut Wp, a: Act) -> Outcome {
        match a {
            Act::Keep => Outcome::Keep,
            Act::Close => Outcome::Close,
            Act::Push(s) => Outcome::Push(s),
            Act::Replace(s) => Outcome::Replace(s),
            Act::Cancel => {
                *self.st.borrow_mut() = self.start.clone();
                Outcome::Close
            }
            Act::Ok => {
                let ok = self.ok;
                let st = self.st.clone();
                match ok(wp, &st) {
                    Act::Ok | Act::Close => Outcome::Close,
                    other => self.run(wp, other),
                }
            }
        }
    }

    fn press(&mut self, wp: &mut Wp, j: usize) -> Outcome {
        let Some(act) = self.btns.get(j).and_then(|b| b.act) else { return Outcome::Keep };
        self.focus_on(P::Btn(j));
        self.touched = true;
        let st = self.st.clone();
        let a = act(wp, &st);
        self.run(wp, a)
    }

    /// Item `k` chosen (its key, Enter or Space on it, a click).
    fn activate(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        if k >= self.items.len() || self.item_off(k) {
            return Outcome::Keep;
        }
        self.group = None;
        let st = self.st.clone();
        if let Some(p) = self.items[k].pick {
            p(&mut st.borrow_mut());
            self.touched = true;
        }
        if matches!(self.items[k].k, K::Check { .. } | K::Radio { .. } | K::Do { .. }) {
            self.touched = true;
        }
        match &self.items[k].k {
            K::Num { get, .. } => {
                let v = get(&st.borrow(), wp);
                self.focus_on(P::Item(k));
                self.typing = Some((k, v, true));
            }
            K::Check { get, set } => {
                let (get, set) = (*get, *set);
                self.focus_on(P::Item(k));
                let now = get(&st.borrow());
                set(&mut st.borrow_mut(), !now);
            }
            K::Drop { get, .. } => {
                let at = get(&st.borrow());
                self.focus_on(P::Item(k));
                self.drop = Some((k, at));
            }
            K::Radio { act, .. } | K::Do { act, .. } => {
                let act = *act;
                self.focus_on(P::Item(k));
                let a = act(wp, &st);
                return self.run(wp, a);
            }
            K::Group(m) => {
                if let Some(&first) = m.first() {
                    if self.items[k].first && !self.item_off(first) {
                        return self.activate(wp, first);
                    }
                    self.focus_on(P::Item(first));
                }
                self.group = Some(k);
            }
            K::Off { .. } => {}
        }
        Outcome::Keep
    }

    /// The text typed taken; what cannot be taken says why and stays
    /// being typed (false).
    fn end_typing(&mut self, wp: &mut Wp) -> bool {
        let Some((k, text, fresh)) = self.typing.take() else { return true };
        if fresh {
            return true;
        }
        let set = match &self.items[k].k {
            K::Num { set, .. } => *set,
            K::Drop { field: Some(f), .. } => f.set,
            _ => return true,
        };
        let res = set(&mut self.st.borrow_mut(), wp, text.trim());
        match res {
            Ok(()) => {
                self.touched = true;
                true
            }
            Err(m) => {
                wp.flash(&m);
                self.typing = Some((k, text, false));
                false
            }
        }
    }

    /// The entry after `k` in a group that types its entries one after
    /// the other (`It::typing_first`).
    fn next_in_group(&self, k: usize) -> Option<usize> {
        self.items.iter().find_map(|it| match &it.k {
            K::Group(m) if it.first => m.iter().position(|&x| x == k).and_then(|p| m.get(p + 1).copied()),
            _ => None,
        })
    }

    fn spin(&mut self, wp: &mut Wp, k: usize, up: bool) {
        if !self.end_typing(wp) {
            // (what was typed cannot be taken: the arrows put a value in its place)
            self.typing = None;
        }
        if let Some(K::Num { spin: Some(f), .. }) = self.items.get(k).map(|i| &i.k) {
            f(&mut self.st.borrow_mut(), up);
            self.touched = true;
        }
    }

    fn step(&mut self, i: &Input) -> bool {
        let n = self.places().len();
        let Some(fwd) = dlg::focus_step(i).filter(|_| n > 0) else { return false };
        self.focus = dlg::step(self.focus.min(n - 1), n, fwd);
        self.group = None;
        // (Tab into a number: typing it, as 6.2 does; chosen as its key or
        // a click chooses it: its radio button on)
        if dlg::is_tab(i) {
            // (its value is put in by `input`, which has the Wp)
            if let Some(P::Item(k)) = self.at().filter(|p| matches!(p, P::Item(k) if matches!(self.items[*k].k, K::Num { .. }))) {
                if let Some(p) = self.items[k].pick {
                    p(&mut self.st.borrow_mut());
                    self.touched = true;
                }
                self.typing = Some((k, String::new(), true));
            }
        }
        true
    }

    fn drop_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some((k, at)) = self.drop else { return Outcome::Keep };
        let K::Drop { opts, set, field, .. } = &self.items[k].k else {
            self.drop = None;
            return Outcome::Keep;
        };
        let (opts, set) = (opts(&self.st.borrow()), *set);
        let field = field.as_ref().map(|f| (f.on, f.get));
        let n = opts.len();
        match i {
            Input::Func(Func::Up | Func::Left) if n > 0 => self.drop = Some((k, (at + n - 1) % n)),
            Input::Func(Func::Down | Func::Right) if n > 0 => self.drop = Some((k, (at + 1) % n)),
            Input::Func(Func::Home | Func::PgUp) => self.drop = Some((k, 0)),
            Input::Func(Func::End | Func::PgDn) => self.drop = Some((k, n.saturating_sub(1))),
            Input::Func(Func::Enter | Func::Exit) | Input::Char(' ') => {
                self.drop = None;
                if at < n {
                    set(&mut self.st.borrow_mut(), wp, at);
                    self.touched = true;
                    // (Set: the measure beside it, typed at once)
                    if let Some((_, get)) = field.filter(|f| f.0.contains(&at)) {
                        let v = get(&self.st.borrow(), wp);
                        self.typing = Some((k, v, true));
                    }
                }
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Tab | Func::MarRel) => self.drop = None,
            Input::Char(c) if c.is_alphanumeric() => {
                let lc = c.to_ascii_lowercase();
                let starts = |j: usize| opts[j].chars().next().is_some_and(|f| f.to_ascii_lowercase() == lc);
                if let Some(j) = (1..=n).map(|d| (at + d) % n).find(|&j| starts(j)) {
                    self.drop = Some((k, j));
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn typing_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some((k, s, fresh)) = &mut self.typing else { return Outcome::Keep };
        let k = *k;
        let max = self.items.get(k).map_or(20, |it| it.max);
        match i {
            Input::Char(c) if !c.is_control() => {
                if *fresh {
                    s.clear();
                    *fresh = false;
                }
                if s.chars().count() < max {
                    s.push(*c);
                }
            }
            Input::Func(Func::Backspace) => {
                *fresh = false;
                s.pop();
            }
            Input::Func(Func::Up | Func::Down) if matches!(self.items[k].k, K::Num { spin: Some(_), .. }) => {
                self.spin(wp, k, *i == Input::Func(Func::Up));
                if let K::Num { get, .. } = &self.items[k].k {
                    let v = get(&self.st.borrow(), wp);
                    self.typing = Some((k, v, true));
                }
            }
            Input::Func(Func::Cancel | Func::Esc) => self.typing = None,
            // (a value that cannot be taken: its message, and it stays being typed)
            Input::Func(Func::Enter) => {
                if !self.end_typing(wp) {
                    return Outcome::Keep;
                }
                if let Some(n) = self.next_in_group(k).filter(|&n| !self.item_off(n)) {
                    return self.activate(wp, n);
                }
                self.focus_on(P::Btn(self.dflt));
            }
            Input::Func(Func::Exit) => {
                if !self.end_typing(wp) {
                    return Outcome::Keep;
                }
                return self.run(wp, Act::Ok);
            }
            Input::Func(Func::Tab | Func::MarRel | Func::Up | Func::Down) => {
                if !self.end_typing(wp) {
                    return Outcome::Keep;
                }
                self.focus_on(P::Item(k));
                return self.input(wp, i);
            }
            _ => {}
        }
        Outcome::Keep
    }

    /// The item a key chooses: in a group its entry of that number, else
    /// the item of that number, else the item or button of that letter.
    fn by_key(&self, c: char) -> Option<P> {
        let lc = c.to_ascii_lowercase();
        if let Some(K::Group(m)) = self.group.map(|g| &self.items[g].k) {
            if let Some(d) = lc.to_digit(10) {
                return m.get((d as usize).checked_sub(1)?).map(|&k| P::Item(k));
            }
            return m.iter().copied().find(|&k| !self.item_off(k) && dlg::mnemonic(self.items[k].label) == Some(lc)).map(P::Item);
        }
        if let Some(k) = self.items.iter().position(|it| it.key != '\0' && it.key.to_ascii_lowercase() == lc) {
            return Some(P::Item(k));
        }
        if lc.is_ascii_digit() {
            return None;
        }
        (0..self.items.len())
            .find(|&k| !self.item_off(k) && !self.member(k) && dlg::mnemonic(self.items[k].label) == Some(lc))
            .map(P::Item)
            .or_else(|| (0..self.btns.len()).find(|&j| self.btns[j].act.is_some() && dlg::mnemonic(self.btns[j].label) == Some(lc)).map(P::Btn))
    }

    fn numbers(&self) -> bool {
        self.typing.is_none() && self.drop.is_none()
    }
}

fn check(on: bool) -> &'static str {
    if on { "[X]" } else { "[ ]" }
}

fn radio(on: bool) -> &'static str {
    if on { "(■)" } else { "( )" }
}

impl<T: Clone + 'static> Screen for IBox<T> {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }

    fn ok_parent(&self) -> bool {
        true
    }

    fn closing(&mut self, wp: &mut Wp) {
        // (closed with the boxes over it, or from outside: as its OK, but
        // only if something was changed in it; a box left untouched changes
        // nothing in the document.  A value being typed and not ended
        // with Enter, Tab or F7 is not taken: what was typed may be half
        // a value, or none; one that could not be taken at all (its
        // message shown) means nothing of the box is)
        if let Some((k, text, false)) = self.typing.take() {
            let set = match self.items.get(k).map(|it| &it.k) {
                Some(K::Num { set, .. }) => Some(*set),
                Some(K::Drop { field: Some(f), .. }) => Some(f.set),
                _ => None,
            };
            let mut probe = self.st.borrow().clone();
            if set.is_some_and(|set| set(&mut probe, wp, text.trim()).is_err()) {
                // (as Cancel: what was changed in this box goes back too,
                // also for a box below that shares the value)
                *self.st.borrow_mut() = self.start.clone();
                return;
            }
        }
        self.typing = None;
        self.drop = None;
        let changed = match self.same {
            Some(same) => !same(&self.start, &self.st.borrow()),
            None => self.touched,
        };
        if changed {
            let _ = self.run(wp, Act::Ok);
        }
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.drop.is_some() {
            return self.drop_input(wp, i);
        }
        if self.typing.is_some() {
            return self.typing_input(wp, i);
        }
        let home = std::mem::take(&mut self.home);
        match i {
            Input::Func(Func::Home) => {
                self.home = true;
                return Outcome::Keep;
            }
            Input::Func(f @ (Func::PgUp | Func::PgDn)) if home => {
                let name = if *f == Func::PgUp { "Home,PgUp" } else { "Home,PgDn" };
                if let Some(j) = self.btns.iter().position(|b| b.keyname == name) {
                    return self.press(wp, j);
                }
                return Outcome::Keep;
            }
            Input::Func(Func::Exit) => return self.run(wp, Act::Ok),
            Input::Func(Func::Cancel | Func::Esc) => {
                if self.group.take().is_some() {
                    return Outcome::Keep;
                }
                return self.run(wp, Act::Cancel);
            }
            _ => {}
        }
        if self.step(i) {
            // (Tab into a number: its value to type over)
            if let Some((k, s, _)) = &mut self.typing {
                if let K::Num { get, .. } = &self.items[*k].k {
                    *s = get(&self.st.borrow(), wp);
                }
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') => match self.at() {
                Some(P::Item(k)) => self.activate(wp, k),
                Some(P::Btn(j)) => self.press(wp, j),
                None => Outcome::Keep,
            },
            Input::Char(c) => {
                let p = self.by_key(*c);
                self.group = None;
                match p {
                    Some(P::Item(k)) => self.activate(wp, k),
                    Some(P::Btn(j)) => self.press(wp, j),
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        let (what, k) = (n >> 12 << 12, n & 0xFFF);
        if what == DROP_HIT {
            if let Some((r, _)) = self.drop {
                self.drop = Some((r, k));
                return self.drop_input(wp, &Input::Func(Func::Enter));
            }
            return Outcome::Keep;
        }
        let cancel = what == BTN_HIT && self.btns.get(k).is_some_and(|b| b.label == "Cancel");
        if cancel {
            self.typing = None;
        } else if !self.end_typing(wp) {
            // (what is typed cannot be taken: it stays being typed)
            return Outcome::Keep;
        }
        self.drop = None;
        match what {
            ROW_HIT => self.activate(wp, k),
            UP_HIT | DOWN_HIT => {
                self.focus_on(P::Item(k));
                self.spin(wp, k, what == UP_HIT);
                Outcome::Keep
            }
            BTN_HIT => self.press(wp, k),
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        {
            let mut a: crate::dlg::Answers = vec![];
            for (k, it) in self.items.iter().enumerate() {
                if self.member(k) {
                    continue;
                }
                if matches!(it.k, K::Off { .. }) {
                    a.push(dlg::answer(it.key, &it.label.replace('~', "")));
                } else if it.key != '\0' {
                    a.push(dlg::answer(it.key, it.label));
                } else if let Some(m) = dlg::mnemonic(it.label) {
                    a.push(dlg::answer(m, it.label));
                }
            }
            for b in self.btns.iter().filter(|b| b.act.is_some()) {
                if let Some(m) = dlg::mnemonic(b.label) {
                    a.push(dlg::answer(m, b.label));
                }
            }
            dlg::note_answers(&self.title, a, self.subs.clone());
        }
        let st = self.st.borrow();
        let (x, y) = self.corner(g);
        dlg::frame(g, x, y, self.w, self.h, &self.title);
        for &(r, c, w, h, t) in &self.frames {
            dlg::group(g, x + c, y + r, w, h, t);
        }
        for &(r, c, t) in &self.texts {
            g.text(x + c, y + r, t, dlg::BOX);
        }
        let numbers = self.numbers();
        let focus = self.at();
        let members: Vec<usize> = match self.group.map(|k| &self.items[k].k) {
            Some(K::Group(m)) => m.clone(),
            _ => vec![],
        };
        let mut cursor = None;
        let mut drop_at = None;
        for (k, it) in self.items.iter().enumerate() {
            let (r, c) = (y + it.row, x + it.col);
            let off = self.item_off(k);
            let (s, mn) = if off { (dlg::dim(), dlg::dim()) } else { (dlg::BOX, dlg::MN) };
            // the number: its own, or in a group open its place in it
            let num = match members.iter().position(|&m| m == k) {
                Some(p) => Some((p + 1).to_string()),
                None if self.group.is_none() && it.key != '\0' => Some(it.key.to_string()),
                _ => None,
            };
            if let Some(n) = num.filter(|_| numbers) {
                g.text(c, r, &format!("{n}."), mn);
                g.put(c + n.chars().count() + 1, r, ' ', s);
            } else if matches!(it.k, K::Group(_)) {
                // (a group's title in its frame line: the line where the number was)
                g.text(c, r, "───", s);
            }
            let mut lx = c + 3;
            let focused = numbers && focus == Some(P::Item(k));
            let mark = match &it.k {
                K::Check { get, .. } => Some(check(get(&st))),
                K::Off { check: Some(on), .. } => Some(check(*on)),
                K::Radio { get, .. } => Some(radio(get(&st))),
                _ => it.radio.map(|on| radio(on(&st))),
            };
            if let Some(m) = mark {
                if focused {
                    lx = dlg::label(g, lx, r, &format!("{m} "), true);
                } else {
                    g.text(lx, r, &m[..1], s);
                    g.text(lx + 1, r, &m.chars().nth(1).unwrap_or(' ').to_string(), mn);
                    g.text(lx + 2, r, &m.chars().skip(2).collect::<String>(), s);
                    g.put(lx + 3, r, ' ', s);
                    lx += 4;
                }
            }
            let le = if off {
                g.text_mn(lx, r, it.label, s, s)
            } else if focused {
                dlg::label(g, lx, r, it.label, true)
            } else if numbers {
                g.text_mn(lx, r, it.label, s, mn)
            } else {
                g.text_mn(lx, r, it.label, s, s)
            };
            if focused {
                cursor = Some((c + 3, r));
            }
            if !off && !matches!(it.k, K::Group(_)) {
                wp.hit(r, c, le.max(x + it.vcol), HitAction::Select(ROW_HIT + k));
            }
            let vx = (x + it.vcol).max(le + 1);
            match &it.k {
                K::Num { get, spin, w, .. } => {
                    let typed = self.typing.as_ref().filter(|t| t.0 == k);
                    let v = typed.map_or_else(|| get(&st, wp), |t| t.1.clone());
                    let vs = if off { s } else if typed.is_some_and(|t| t.2) { dlg::SEL } else { mn };
                    g.text(vx, r, &format!("{v:<w$}", w = *w), vs);
                    if let Some(t) = typed {
                        cursor = Some((if t.2 { vx } else { vx + v.chars().count() }, r));
                    }
                    if spin.is_some() {
                        let ax = vx + 7;
                        g.text(ax, r, "▲▼", mn);
                        if !off {
                            wp.hit(r, ax, ax + 1, HitAction::Select(UP_HIT + k));
                            wp.hit(r, ax + 1, ax + 2, HitAction::Select(DOWN_HIT + k));
                        }
                    }
                }
                K::Drop { opts, get, w, field, .. } => {
                    let o = opts(&st);
                    let cur = get(&st);
                    let name = o.get(cur).copied().unwrap_or("");
                    g.text(vx, r, &format!("[{name:<w$} ↕]", w = *w), mn);
                    if let Some(f) = field.as_ref().filter(|f| f.on.contains(&cur)) {
                        let fx = x + f.col;
                        let typed = self.typing.as_ref().filter(|t| t.0 == k);
                        let v = typed.map_or_else(|| (f.get)(&st, wp), |t| t.1.clone());
                        g.text(fx, r, &v, if typed.is_some_and(|t| t.2) { dlg::SEL } else { mn });
                        if let Some(t) = typed {
                            cursor = Some((if t.2 { fx } else { fx + v.chars().count() }, r));
                        }
                    }
                    if self.drop.is_some_and(|d| d.0 == k) {
                        drop_at = Some((vx, r, o));
                    }
                }
                K::Radio { value: Some(v), .. } | K::Do { value: Some(v), .. } => {
                    g.text(vx, r, &v(&st, wp), if off { s } else { mn });
                }
                K::Off { value, .. } if !value.is_empty() => {
                    g.text(vx, r, value, s);
                }
                _ => {}
            }
        }
        if let Some(f) = self.more {
            f(&st, wp, g, x, y);
        }
        // the buttons: those of their own column, then OK and Cancel at the right
        let by = (y + self.h).saturating_sub(2);
        let right: Vec<usize> = (0..self.btns.len()).filter(|&j| self.btns[j].col.is_none()).collect();
        for (j, b) in self.btns.iter().enumerate() {
            let Some(c) = b.col else { continue };
            let on = focus == Some(P::Btn(j));
            let hit = b.act.map(|_| HitAction::Select(BTN_HIT + j));
            if b.keyname.is_empty() {
                dlg::button_hit(wp, g, x + c, by, b.label, on, hit);
            } else {
                dlg::key_button(wp, g, x + c, by, b.label, b.keyname, on, hit);
            }
            if on {
                cursor = Some((x + c + 1, by));
            }
        }
        let row: Vec<dlg::Btn> = right.iter().map(|&j| dlg::Btn::hit(self.btns[j].label, focus == Some(P::Btn(j)), self.btns[j].act.map(|_| HitAction::Select(BTN_HIT + j)))).collect();
        let at = dlg::buttons(wp, g, (x + self.w).saturating_sub(1), by, &row);
        for (n, &j) in right.iter().enumerate() {
            if focus == Some(P::Btn(j)) && numbers {
                cursor = Some((at[n] + if self.btns[j].label == "OK" { self.ok_at } else { 1 }, by));
            }
        }
        // an open drop-down over its field: its choices, the one in force marked
        if let Some((vx, r, opts)) = drop_at {
            let n = opts.len();
            let cur = match &self.items[self.drop.map_or(0, |d| d.0)].k {
                K::Drop { get, .. } => get(&st),
                _ => 0,
            };
            let sel = self.drop.map_or(0, |d| d.1).min(n.saturating_sub(1));
            let vis = n.min(g.rows.saturating_sub(2)).max(1);
            let skip = (sel + 1).saturating_sub(vis);
            let iw = opts.iter().map(|o| o.chars().count()).max().unwrap_or(0) + 2;
            let pw = (iw + 2).min(g.cols);
            let px = vx.min(g.cols.saturating_sub(pw));
            let py = r.saturating_sub(1 + sel - skip).min(g.rows.saturating_sub(vis + 2));
            dlg::inner(g, px, py, pw, vis + 2, "");
            for (j, o) in opts.iter().enumerate().skip(skip).take(vis) {
                let rr = py + 1 + j - skip;
                let s = if j == sel { dlg::SEL } else { dlg::BOX };
                g.fill_row(rr, px + 1, (px + pw).saturating_sub(1), ' ', s);
                g.text(px + 1, rr, if j == cur { "*" } else { " " }, s);
                g.text(px + 2, rr, &o.chars().take(pw.saturating_sub(3)).collect::<String>(), s);
                wp.hit(rr, px + 1, (px + pw).saturating_sub(1), HitAction::Select(DROP_HIT + j));
            }
            cursor = Some((px + 2, py + 1 + sel - skip));
        }
        g.cursor = cursor.or(Some((x.min(g.cols.saturating_sub(1)), y.min(g.rows.saturating_sub(1)))));
    }
}

/// A box made when it is first shown or given a key (where the code that
/// opens it has no `Wp` to make it with).
pub struct Later {
    make: fn(&Wp) -> Box<dyn Screen>,
    inner: RefCell<Option<Box<dyn Screen>>>,
}

pub fn later(make: fn(&Wp) -> Box<dyn Screen>) -> Box<dyn Screen> {
    Box::new(Later { make, inner: RefCell::new(None) })
}

impl Later {
    fn made(&self, wp: &Wp) {
        if self.inner.borrow().is_none() {
            *self.inner.borrow_mut() = Some((self.make)(wp));
        }
    }
}

impl Screen for Later {
    fn kind(&self) -> crate::ui::ScreenKind {
        self.inner.borrow().as_ref().map_or(crate::ui::ScreenKind::Menu(0), |s| s.kind())
    }
    fn ok_parent(&self) -> bool {
        self.inner.borrow().as_ref().is_none_or(|s| s.ok_parent())
    }
    fn closing(&mut self, wp: &mut Wp) {
        if let Some(s) = self.inner.get_mut() {
            s.closing(wp);
        }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.made(wp);
        match self.inner.get_mut() {
            Some(s) => s.input(wp, i),
            None => Outcome::Close,
        }
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.made(wp);
        match self.inner.get_mut() {
            Some(s) => s.mouse_select(wp, n, double),
            None => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.made(wp);
        if let Some(s) = self.inner.borrow().as_ref() {
            s.draw(wp, g);
        }
    }
}
