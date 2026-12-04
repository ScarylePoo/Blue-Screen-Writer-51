//! The boxes Search (F2, Shift-F2) and Search and Replace (Alt-F2) of the
//! 6.2 interface: Search For (and Replace With), the check boxes, Codes
//! (F5) and Specific Codes (Shift-F5); F2 starts.  The cursor starts in
//! Search For; Enter or Tab leaves a text field, then the letters choose.
//! In Search and Replace the first F2 out of Search For goes to Replace
//! With, so that the keys "text, F2, new text, F2" of the prompts work.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::search62::{self as s62, Field, Opts, Pick, Picked};
use crate::ui::{HitAction, Outcome, Screen, Wp, els_to_prompt};

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    Search,
    Replace,
    Limit,
    Buttons,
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
    pick: Option<Pick>,
}

/// Open the box: Search, or Search and Replace.
pub fn open(wp: &mut Wp, replace: bool, backward: bool, extended: bool) {
    let mut o = s62::opts();
    o.backward = backward;
    o.extended |= extended;
    let limit = if o.limit > 0 { o.limit.to_string() } else { String::new() };
    let f = [Field::new(&els_to_prompt(&wp.last_search), true), Field::new(&els_to_prompt(&wp.last_replace), true)];
    wp.push(Box::new(SearchBox { replace, f, limit: Field::new(&limit, true), o, focus: Focus::Search, target: 0, seen: false, hist: 0, pick: None }));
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

    /// The letter of a choice.
    fn letter(&mut self, wp: &mut Wp, c: char) -> Outcome {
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
            ('p', _) => self.pick = Some(Pick::new(true, self.replace)),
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
        if o.extended {
            crate::extsearch::replace_run(wp, o.confirm, fwd);
        } else if o.confirm {
            if wp.do_search(fwd) {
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

    fn picked(&mut self, r: Picked) {
        match r {
            Picked::Keep => {}
            Picked::Cancel => self.pick = None,
            Picked::Insert(s, None) => {
                self.f[self.target].insert(&s);
                self.pick = None;
            }
            // (a code and the value to give it: the two fields say just that)
            Picked::Insert(s, Some(r)) => {
                self.f[0].set(&s);
                self.f[1].set(&r);
                self.seen = true;
                self.pick = None;
            }
        }
    }
}

impl Screen for SearchBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(p) = &mut self.pick {
            let r = p.input(i);
            self.picked(r);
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
                self.pick = Some(Pick::new(false, false));
                return Outcome::Keep;
            }
            Input::Func(Func::DateOutline) => {
                self.pick = Some(Pick::new(true, self.replace));
                return Outcome::Keep;
            }
            Input::Func(Func::AltLetter(c)) => return self.letter(wp, *c),
            _ => {}
        }
        match self.focus {
            Focus::Buttons => match i {
                Input::Char(c) => return self.letter(wp, *c),
                Input::Func(Func::Enter) => return self.go(wp),
                Input::Func(Func::Tab | Func::Down) => self.to(Focus::Search),
                Input::Func(Func::MarRel | Func::Up) => self.to(if self.replace { Focus::Replace } else { Focus::Search }),
                _ => {}
            },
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
                    Input::Func(Func::Enter | Func::Tab) => self.to(if k == 0 && self.replace { Focus::Replace } else { Focus::Buttons }),
                    Input::Func(Func::MarRel) => self.to(if k == 1 { Focus::Search } else { Focus::Buttons }),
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

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if let Some(p) = &mut self.pick {
            let r = p.select(n, double);
            self.picked(r);
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (78.min(g.cols), if self.replace { 12 } else { 10 });
        let (x, y) = ((g.cols - w) / 2, g.rows.saturating_sub(h + 1));
        dlg::frame(g, x, y, w, h, if self.replace { "Search and Replace" } else { "Search" });
        let alt = |c: char| HitAction::Input(Input::Func(Func::AltLetter(c)));
        let mut cursor = None;
        // the text fields
        let fx = x + if self.replace { 19 } else { 17 };
        let fw = (x + w).saturating_sub(fx + 2);
        dlg::inner(g, fx, y + 1, fw, 3, "");
        let e = g.text_mn(x + 5, y + 2, "~Search For:", dlg::BOX, dlg::MN);
        wp.hit(y + 2, x + 5, e, alt('s'));
        let c = self.f[0].draw(g, fx + 2, y + 2, fw - 4, dlg::BOX);
        g.text(fx + fw - 2, y + 2, "↓", dlg::BOX);
        if self.focus == Focus::Search {
            cursor = Some((c, y + 2));
        }
        let mut row = y + 4;
        if self.replace {
            let e = g.text_mn(x + 5, row, "~Replace With:", dlg::BOX, dlg::MN);
            wp.hit(row, x + 5, e, alt('r'));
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
        for (r, col, (on, label, key)) in boxes {
            let (cx, cy) = (x + 5 + 30 * col, row + r);
            let e = g.text(cx, cy, if on { "[X] " } else { "[ ] " }, dlg::BOX);
            let e = g.text_mn(e, cy, label, dlg::BOX, dlg::MN);
            wp.hit(cy, cx, e, alt(key));
            if key == 'l' {
                let c = self.limit.draw(g, e + 1, cy, 7, dlg::BOX);
                if self.focus == Focus::Limit {
                    cursor = Some((c, cy));
                }
            }
        }
        // the buttons
        let by = y + h - 2;
        let e = g.text(x + 4, by, "Codes... F5", dlg::BOX);
        wp.hit(by, x + 4, e, HitAction::Input(Input::Func(Func::List)));
        let e = g.text_mn(x + 18, by, "S~pecific Codes... Shft+F5", dlg::BOX, dlg::MN);
        wp.hit(by, x + 18, e, HitAction::Input(Input::Func(Func::DateOutline)));
        let (ax, label) = if self.replace { (x + 51, "R~eplace F2") } else { (x + 52, "S~earch F2") };
        let on = self.focus == Focus::Buttons;
        let e = g.text_mn(ax, by, label, if on { dlg::SEL } else { dlg::BOX }, if on { dlg::SEL } else { dlg::MN });
        wp.hit(by, ax, e, alt('e'));
        let e = g.text(x + 67, by, "Cancel", dlg::BOX);
        wp.hit(by, x + 67, e, HitAction::Input(Input::Func(Func::Cancel)));
        g.cursor = cursor.or(Some((ax, by)));
        if let Some(p) = &self.pick {
            p.draw(wp, g);
        }
    }
}
