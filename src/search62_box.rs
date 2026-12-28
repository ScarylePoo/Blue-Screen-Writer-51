//! The boxes Search (F2, Shift-F2) and Search and Replace (Alt-F2) of the
//! 6.2 interface: Search For (and Replace With), the check boxes, Codes
//! (F5) and Specific Codes (Shift-F5); F2 starts.  The cursor starts in
//! Search For; Enter or Tab leaves a text field, then the letters choose.
//! In Search and Replace the first F2 out of Search For goes to Replace
//! With, so that the keys "text, F2, new text, F2" of the prompts work.
//! As in 6.2 the items show their numbers (1 Search For, 2 Backward
//! Search …) while no text field is being typed in, and the numbers
//! choose then; Tab, Shift-Tab and the arrows take the focus from the
//! text to the check boxes and the buttons (Codes only serves a text
//! field).

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::search62::{self as s62, Field, Opts};
use crate::srchval62::{CodeList, ListOut, ValOut, ValueBox};
use crate::ui::{HitAction, Outcome, Screen, Wp, els_to_prompt};

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Search,
    Replace,
    Limit,
    /// the check box of this letter
    Check(char),
    Specific,
    /// Search F2 (Replace F2)
    Buttons,
    Cancel,
}

pub struct SearchBox {
    replace: bool,
    /// Search For, Replace With
    f: [Field; 2],
    limit: Field,
    o: Opts,
    focus: Focus,
    /// the text field a code goes to
    target: usize,
    /// Replace With was reached
    seen: bool,
    /// where Up and Down stand in the earlier texts
    hist: usize,
    /// the list Codes or Specific Codes over the box, and the box that
    /// asks the value of a specific code (the list hidden meanwhile)
    over: Option<(CodeList, Option<ValueBox>)>,
}

/// Open the box: Search, or Search and Replace.
pub fn open(wp: &mut Wp, replace: bool, backward: bool, extended: bool) {
    let mut o = s62::opts();
    o.backward = backward;
    o.extended |= extended;
    let limit = if o.limit > 0 { o.limit.to_string() } else { String::new() };
    let f = [Field::new(&els_to_prompt(&wp.last_search), true), Field::new(&els_to_prompt(&wp.last_replace), true)];
    wp.push(Box::new(SearchBox { replace, f, limit: Field::new(&limit, true), o, focus: Focus::Search, target: 0, seen: false, hist: 0, over: None }));
}

impl SearchBox {
    fn to(&mut self, f: Focus) {
        self.focus = f;
        self.hist = 0;
        match f {
            Focus::Search => self.target = 0,
            Focus::Replace => {
                self.target = 1;
                self.seen = true;
            }
            _ => {}
        }
    }

    fn opts(&self) -> Opts {
        let mut o = self.o;
        o.limit = if self.replace { self.limit.string().trim().parse().unwrap_or(0) } else { s62::opts().limit };
        if !self.replace {
            o.confirm = s62::opts().confirm;
        }
        o
    }

    /// The places Tab goes to, in their order.
    fn places(&self) -> Vec<Focus> {
        let mut v = vec![Focus::Search];
        if self.replace {
            v.push(Focus::Replace);
        }
        let keys: &[char] = if self.replace { &['f', 'b', 'c', 'w', 'x', 'l'] } else { &['b', 'c', 'w', 'x'] };
        v.extend(keys.iter().map(|&k| Focus::Check(k)));
        v.extend([Focus::Specific, Focus::Buttons, Focus::Cancel]);
        v
    }

    /// Tab (the next place) or Shift-Tab (the one before).
    fn step(&mut self, fwd: bool) {
        let p = self.places();
        let cur = if self.focus == Focus::Limit { Focus::Check('l') } else { self.focus };
        let at = p.iter().position(|&f| f == cur).unwrap_or(0);
        self.to(p[dlg::step(at, p.len(), fwd)]);
    }

    /// The letter of the item with number `d` (as 6.2 numbers them).
    fn number(&self, d: char) -> Option<char> {
        let keys = if self.replace { "srfbcwxl" } else { "sbcwx" };
        let k = d.to_digit(10)? as usize;
        keys.chars().nth(k.checked_sub(1)?)
    }

    /// The numbers show, as in 6.2, while no text field has the focus.
    fn numbered(&self) -> bool {
        !matches!(self.focus, Focus::Search | Focus::Replace | Focus::Limit)
    }

    /// The letter of a choice (or its number).
    fn letter(&mut self, wp: &mut Wp, c: char) -> Outcome {
        let c = if c.is_ascii_digit() { self.number(c).unwrap_or(' ') } else { c };
        match (c.to_ascii_lowercase(), self.replace) {
            ('s', _) => self.to(Focus::Search),
            ('r', true) => self.to(Focus::Replace),
            ('f', true) => self.o.confirm = !self.o.confirm,
            ('b', _) => self.o.backward = !self.o.backward,
            ('c', _) => self.o.case = !self.o.case,
            ('w', _) => self.o.whole = !self.o.whole,
            ('x', _) => self.o.extended = !self.o.extended,
            ('l', true) => {
                if self.limit.string().trim().is_empty() {
                    self.to(Focus::Limit);
                } else {
                    self.limit = Field::default();
                    self.to(Focus::Buttons);
                }
            }
            ('p', _) => self.over = Some((CodeList::new(true, self.replace), None)),
            ('e', _) => return self.go(wp),
            _ => {}
        }
        Outcome::Keep
    }

    /// Search, or replace.
    fn go(&mut self, wp: &mut Wp) -> Outcome {
        let (find, with) = (self.f[0].string(), self.f[1].string());
        let needle = s62::parse(&find);
        if needle.is_empty() {
            // (nothing to look for: nothing found, as at the prompt)
            wp.flash("* Not found *");
            return Outcome::Close;
        }
        let rep = if self.replace {
            match s62::parse_rep(wp, &with) {
                Some(r) => r,
                None => return Outcome::Keep,
            }
        } else {
            wp.last_replace.clone()
        };
        let o = self.opts();
        s62::set_opts(o);
        s62::remember(0, &find);
        wp.last_search = needle;
        let fwd = !o.backward;
        if !self.replace {
            if o.extended {
                crate::extsearch::search(wp, fwd);
                wp.after_edit();
            } else {
                wp.do_search(fwd);
            }
            return Outcome::Close;
        }
        s62::remember(1, &with);
        wp.last_replace = rep;
        s62::begin(fwd);
        // (with Block on the block only, its text: the notes and the
        // texts in codes are not entered, as in the real 5.1)
        if o.extended && wp.ed_ref().block_anchor.is_none() {
            crate::extsearch::replace_run(wp, o.confirm, fwd);
        } else if o.confirm {
            if s62::start_confirm(wp, fwd) {
                return Outcome::Replace(crate::ui::replace_confirm());
            }
            return Outcome::Close;
        } else {
            s62::replace_all(wp, fwd);
        }
        if !o.confirm {
            wp.flash(&format!("Replacements made: {}", s62::replaced()));
        }
        Outcome::Close
    }

    /// What the list did.
    fn listed(&mut self, wp: &mut Wp, r: ListOut) {
        match r {
            ListOut::Keep => {}
            ListOut::Close => self.over = None,
            ListOut::Insert(s) => {
                self.f[self.target].insert(&s);
                self.over = None;
            }
            ListOut::Add(s) => self.f[self.target].insert(&s),
            ListOut::Value(k) => {
                let v = ValueBox::new(wp, k, self.replace);
                if let Some(o) = &mut self.over {
                    o.1 = Some(v);
                }
            }
        }
    }

    /// What the box of the value did: OK puts the code into Search For
    /// (and Replace With), the focus on Search F2 (as 6.2).
    fn valued(&mut self, r: ValOut) {
        match r {
            ValOut::Keep => {}
            ValOut::Back => {
                if let Some(o) = &mut self.over {
                    o.1 = None;
                }
            }
            ValOut::Done(a, None) => {
                self.f[self.target].insert(&a);
                self.over = None;
                self.to(Focus::Buttons);
            }
            // (a code and the value to give it: the two fields say just that)
            ValOut::Done(a, Some(b)) => {
                self.f[0].set(&a);
                self.f[1].set(&b);
                self.seen = true;
                self.over = None;
                self.to(Focus::Buttons);
            }
        }
    }
}

impl Screen for SearchBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some((list, value)) = &mut self.over {
            match value {
                Some(v) => {
                    let r = v.input(wp, i);
                    self.valued(r);
                }
                None => {
                    let r = list.input(i);
                    self.listed(wp, r);
                }
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            // (the choices are kept, nothing is searched)
            Input::Func(Func::Exit) => {
                s62::set_opts(self.opts());
                return Outcome::Close;
            }
            Input::Func(Func::SearchFwd | Func::SearchBack) => {
                if self.replace && self.focus == Focus::Search && !self.seen {
                    self.to(Focus::Replace);
                    return Outcome::Keep;
                }
                return self.go(wp);
            }
            Input::Func(Func::List) => {
                self.over = Some((CodeList::new(false, false), None));
                return Outcome::Keep;
            }
            Input::Func(Func::DateOutline) => {
                self.over = Some((CodeList::new(true, self.replace), None));
                return Outcome::Keep;
            }
            Input::Func(Func::AltLetter(c)) => return self.letter(wp, *c),
            _ => {}
        }
        match self.focus {
            Focus::Check(_) | Focus::Specific | Focus::Buttons | Focus::Cancel => {
                if let Some(fwd) = dlg::focus_step(i) {
                    self.step(fwd);
                    return Outcome::Keep;
                }
                match (i, self.focus) {
                    // Space ticks a check box; Enter too, and goes on to Search F2 (as 6.2)
                    (Input::Char(' '), Focus::Check(k)) => return self.letter(wp, k),
                    (Input::Func(Func::Enter), Focus::Check(k)) => {
                        self.letter(wp, k);
                        if self.focus == Focus::Check(k) {
                            self.to(Focus::Buttons);
                        }
                    }
                    // (Space on a button presses it, as Enter)
                    (Input::Func(Func::Enter) | Input::Char(' '), Focus::Specific) => self.over = Some((CodeList::new(true, self.replace), None)),
                    (Input::Func(Func::Enter) | Input::Char(' '), Focus::Cancel) => return Outcome::Close,
                    (Input::Func(Func::Enter) | Input::Char(' '), _) => return self.go(wp),
                    (Input::Char(c), _) => return self.letter(wp, *c),
                    _ => {}
                }
            }
            Focus::Limit => match i {
                Input::Func(Func::Enter | Func::Tab | Func::MarRel) => self.to(Focus::Buttons),
                Input::Char(c) if !c.is_ascii_digit() => {}
                _ => {
                    self.limit.key(i);
                }
            },
            Focus::Search | Focus::Replace => {
                let k = self.target;
                match i {
                    // (Compose: what it makes comes back through `take_text`)
                    Input::Func(Func::Compose) => return Outcome::Push(crate::menus::compose()),
                    // (Shift-Ins, Ctrl-V: a line of text from the clipboard)
                    i if crate::screens::is_paste(i) => {
                        if let Some(s) = crate::screens::paste_line(wp, true) {
                            self.f[k].insert(&s);
                        }
                    }
                    Input::Func(Func::Enter) => self.to(if k == 0 && self.replace { Focus::Replace } else { Focus::Buttons }),
                    Input::Func(Func::Tab) => self.step(true),
                    Input::Func(Func::MarRel) => self.step(false),
                    // (the earlier texts: Down the one before, Up back again)
                    Input::Func(Func::Down | Func::Up) => {
                        let h = s62::history(k);
                        let n = if *i == Input::Func(Func::Down) { (self.hist + 1).min(h.len()) } else { self.hist.saturating_sub(1).max(usize::from(!h.is_empty())) };
                        if n >= 1 && n <= h.len() {
                            self.hist = n;
                            self.f[k].set(&h[n - 1]);
                        }
                    }
                    Input::Func(f) if s62::key_code(&self.f[k].string(), *f).is_some() => {
                        let code = s62::key_code(&self.f[k].string(), *f).unwrap();
                        self.f[k].insert(&code);
                    }
                    _ => {
                        self.f[k].key(i);
                    }
                }
            }
        }
        Outcome::Keep
    }

    fn take_text(&mut self, s: &str) -> bool {
        self.f[self.target].insert(s);
        true
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        match &mut self.over {
            Some((_, Some(v))) => {
                let r = v.select(wp, n);
                self.valued(r);
            }
            Some((list, None)) => {
                let r = list.select(n, double);
                self.listed(wp, r);
            }
            None => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let under = if self.over.is_some() { g.cells.clone() } else { Vec::new() };
        let hits = wp.hits.borrow().len();
        let (w, h) = (78.min(g.cols), if self.replace { 12 } else { 10 });
        let (x, y) = ((g.cols - w) / 2, g.rows.saturating_sub(h + 1));
        dlg::frame(g, x, y, w, h, if self.replace { "Search and Replace" } else { "Search" });
        let alt = |c: char| HitAction::Input(Input::Func(Func::AltLetter(c)));
        let mut cursor = None;
        // the text fields
        let fx = x + if self.replace { 19 } else { 17 };
        let fw = (x + w).saturating_sub(fx + 2);
        dlg::inner(g, fx, y + 1, fw, 3, "");
        let numbered = self.numbered();
        if numbered {
            g.text(x + 2, y + 2, "1.", dlg::MN);
        }
        let e = g.text_mn(x + 5, y + 2, "~Search For:", dlg::BOX, dlg::MN);
        wp.hit(y + 2, x + 2, e, alt('s'));
        let c = self.f[0].draw(g, fx + 2, y + 2, fw - 4, dlg::BOX);
        g.text(fx + fw - 2, y + 2, "↓", dlg::BOX);
        if self.focus == Focus::Search {
            cursor = Some((c, y + 2));
        }
        let mut row = y + 4;
        if self.replace {
            if numbered {
                g.text(x + 2, row, "2.", dlg::MN);
            }
            let e = g.text_mn(x + 5, row, "~Replace With:", dlg::BOX, dlg::MN);
            wp.hit(row, x + 2, e, alt('r'));
            g.text(fx, row, "[", dlg::BOX);
            g.text(fx + fw - 2, row, "↓]", dlg::BOX);
            if self.f[1].text.is_empty() && self.focus != Focus::Replace {
                g.text(fx + 2, row, "<Nothing>", dlg::BOX);
            } else {
                let c = self.f[1].draw(g, fx + 2, row, fw - 4, dlg::BOX);
                if self.focus == Focus::Replace {
                    cursor = Some((c, row));
                }
            }
            row += 2;
        }
        // the check boxes
        let limit = !self.limit.string().trim().is_empty() || self.focus == Focus::Limit;
        let (b, c, f, wh, e, l) = ((self.o.backward, "~Backward Search", 'b'), (self.o.case, "~Case Sensitive Search", 'c'), (self.o.confirm, "Con~firm Replacement", 'f'), (self.o.whole, "Find ~Whole Words Only", 'w'), (self.o.extended, "E~xtended Search (Hdrs, Ftrs, etc.)", 'x'), (limit, "~Limit Number of Matches:", 'l'));
        let boxes: Vec<(usize, usize, (bool, &str, char))> = if self.replace { vec![(0, 0, f), (0, 1, wh), (1, 0, b), (1, 1, e), (2, 0, c), (2, 1, l)] } else { vec![(0, 0, b), (0, 1, wh), (2, 0, c), (2, 1, e)] };
        let numbers = if self.replace { "srfbcwxl" } else { "sbcwx" };
        for (r, col, (on, label, key)) in boxes {
            let (cx, cy) = (x + 5 + 30 * col, row + r);
            if numbered {
                let n = numbers.chars().position(|c| c == key).map_or(0, |n| n + 1);
                g.text(cx - 3, cy, &format!("{n}."), dlg::MN);
            }
            let focused = self.focus == Focus::Check(key);
            let e = g.text(cx, cy, if on { "[X] " } else { "[ ] " }, if focused { dlg::SEL } else { dlg::BOX });
            let e = dlg::label(g, e, cy, label, focused);
            if focused {
                cursor = Some((cx + 4, cy));
            }
            wp.hit(cy, cx - 3, e, alt(key));
            if key == 'l' {
                let c = self.limit.draw(g, e + 1, cy, 7, dlg::BOX);
                if self.focus == Focus::Limit {
                    cursor = Some((c, cy));
                }
            }
        }
        // the buttons
        // (Codes puts a code into a text: available while one has the focus)
        let by = y + h - 2;
        let codes = matches!(self.focus, Focus::Search | Focus::Replace);
        dlg::key_button(wp, g, x + 3, by, "Codes...", "F5", false, codes.then_some(HitAction::Input(Input::Func(Func::List))));
        dlg::key_button(wp, g, x + 17, by, "S~pecific Codes...", "Shft+F5", self.focus == Focus::Specific, Some(HitAction::Input(Input::Func(Func::DateOutline))));
        let (ax, label) = if self.replace { (x + 50, "R~eplace") } else { (x + 51, "S~earch") };
        dlg::key_button(wp, g, ax, by, label, "F2", self.focus == Focus::Buttons, Some(alt('e')));
        dlg::button_hit(wp, g, x + 65, by, "Cancel", self.focus == Focus::Cancel, Some(HitAction::Input(Input::Func(Func::Cancel))));
        let bx = match self.focus {
            Focus::Specific => x + 18,
            Focus::Cancel => x + 66,
            _ => ax + 1,
        };
        g.cursor = cursor.or(Some((bx, by)));
        // (the list of codes over the box, or the box of a value in its
        // place: the box inactive under it, as 6.2)
        if let Some((list, value)) = &self.over {
            dlg::make_inactive(g, &under);
            // (the grey box takes no clicks)
            wp.hits.borrow_mut().truncate(hits);
            match value {
                Some(v) => v.draw(wp, g),
                None => list.draw(wp, g),
            }
        }
    }
}
