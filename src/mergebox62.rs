//! The Merge Codes boxes of the 6.2 interface (Shift-F9), as the real 6.2
//! has them (measured): the question what the document is (Form, Data
//! [Text], Data [Table]), and the box of each kind: the common merge
//! codes, Display of Merge Codes open in its frame, Merge Codes...
//! (Shift-F9 again: the list of all of them), Change File Type..., and in
//! a text data file Print.  What the choices do is in `merge62.rs` and
//! `merge.rs`.

use super::*;
use crate::dlg::InGroup;
use crate::ui::ScreenKind;

fn radio(g: &mut Grid, x: usize, y: usize, on: bool, label: &str, focused: bool) {
    dlg::label(g, x, y, &format!("({}) {label}", if on { '■' } else { ' ' }), focused);
}

// ======================================================== the kind of file

const KINDS: [dlg::Entry; 3] = [('1', "~Form"), ('2', "~Data [Text]"), ('3', "Data [~Table]")];

/// Merge Codes: what is this document for a merge?
pub(super) struct KindBox {
    /// The kind marked (0 Form …).
    kind: usize,
    /// The place with the focus: 0 the kinds, 1 OK, 2 Cancel.
    focus: dlg::Focus,
    /// The kinds are open (their numbers show), as the box starts.
    open: Option<dlg::Open>,
    /// Opened with Change File Type: the choice ends all the boxes (6.2);
    /// the first time the box of the kind follows.
    change: bool,
}

impl KindBox {
    pub(super) fn new(kind: u8, change: bool) -> Box<dyn Screen> {
        let kind = (kind.max(1) - 1) as usize;
        Box::new(KindBox { kind, focus: dlg::Focus::new(0), open: Some(dlg::Open { key: '1', at: kind }), change })
    }

    fn choose(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        let kind = k.min(2) as u8 + 1;
        set_kind(wp, kind);
        if self.change { Outcome::CloseAll } else { Outcome::Replace(CodesBox::new(kind)) }
    }
}

impl Screen for KindBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.choose(wp, n)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(o) = &mut self.open {
            match o.input(i, &KINDS) {
                InGroup::Keep => return Outcome::Keep,
                InGroup::Choose(k) => return self.choose(wp, k),
                InGroup::Leave(fwd) => {
                    self.open = None;
                    self.focus.at = dlg::step(0, 3, fwd);
                    return Outcome::Keep;
                }
                // (here Esc leaves the box: measured)
                InGroup::Shut => return Outcome::Close,
                InGroup::Pass => {}
            }
        }
        if self.focus.key(i, 3) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus.is(2) => Outcome::Close,
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus.is(1) => self.choose(wp, self.kind),
            Input::Func(Func::Exit) => self.choose(wp, self.kind),
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Enter) | Input::Char(' ' | '1' | 's' | 'S') => {
                self.focus.at = 0;
                self.open = Some(dlg::Open { key: '1', at: self.kind });
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        dlg::note_answers("Merge Codes", KINDS.iter().map(|e| dlg::answer(e.0, e.1)).collect(), vec![]);
        // (a screen of 20 lines: the status line stays in view)
        let (w, h) = (60.min(g.cols), 22.min(if g.rows >= 20 { g.rows - 2 } else { g.rows }));
        let (x, y) = dlg::place(g, w, h);
        // (6.2 has it one column to the left of the middle)
        let x = x.saturating_sub(1);
        dlg::frame(g, x, y, w, h, "Merge Codes");
        let by = (y + h).saturating_sub(2);
        let mut cursor = None;
        const TEXT: [(usize, usize, &str); 7] = [
            (3, 5, "This will determine the merge codes to be shown."),
            (8, 8, "This type of document contains the form for"),
            (9, 8, "the merge (such as a letter or mailing label)."),
            (17, 8, "This type of document contains the data for the"),
            (18, 8, "merge (such as a list of mailing addresses)."),
            (19, 8, "This list can be in a normal document or a table."),
            (2, 5, "~Select the type of merge document you are creating."),
        ];
        let in_box = |s: &str, at: usize| clip(s, w.saturating_sub(at + 1));
        for (r, c, t) in TEXT.iter().take(6).filter(|t| y + t.0 < by) {
            g.text(x + c, y + r, &in_box(t, *c), dlg::BOX);
        }
        let head = TEXT[6].2;
        if self.open.is_some() {
            g.text(x + 5, y + 2, &in_box(&head[1..], 5), dlg::BOX);
        } else {
            g.text(x + 2, y + 2, "1.", dlg::MN);
            dlg::label(g, x + 5, y + 2, &in_box(head, 5), self.focus.is(0));
            if self.focus.is(0) {
                cursor = Some((x + 5, y + 2));
            }
        }
        for r in [4, 11] {
            if y + r < by {
                g.fill_row(y + r, x + 2, (x + w).saturating_sub(2), '─', dlg::BOX);
            }
        }
        for (k, row) in [6, 13, 14].into_iter().enumerate().filter(|r| y + r.1 < by) {
            let (key, label) = KINDS[k];
            let here = self.open.as_ref().is_some_and(|o| o.at == k);
            if self.open.is_some() {
                g.text(x + 5, y + row, &format!("{key}."), dlg::MN);
            }
            let plain = label.replace('~', "");
            radio(g, x + 8, y + row, self.kind == k, if self.open.is_some() { label } else { &plain }, here);
            if here {
                cursor = Some((x + 12, y + row));
            }
            wp.hit(y + row, x + 5, x + 12 + dlg::width(label), HitAction::Select(k));
        }
        let ok = dlg::ok_cancel(wp, g, x, w, by, self.focus.is(1), self.focus.is(2), Input::Func(Func::Exit));
        g.cursor = cursor.or(Some((if self.focus.is(2) { ok + 11 } else { ok + 1 }, by)));
    }
}

// ============================================================ the merge codes

/// What a choice of a Merge Codes box does.
#[derive(Clone, Copy, PartialEq)]
enum Do {
    Cmd(&'static str),
    Names,
    Row(bool),
    DelRow,
    Col(bool),
    DelCol,
}

const FORM: [(&str, Do); 5] = [("~Field", Do::Cmd("FIELD")), ("~Keyboard", Do::Cmd("INPUT")), ("~Page Off", Do::Cmd("PAGE OFF")), ("~Comment", Do::Cmd("COMMENT")), ("~Variable", Do::Cmd("VARIABLE"))];
const TEXT: [(&str, Do); 3] = [("End ~Field", Do::Cmd("END FIELD")), ("~End Record", Do::Cmd("END RECORD")), ("Field ~Names...", Do::Names)];
const TABLE: [(&str, Do); 7] = [
    ("Create a Table with Field ~Names...", Do::Names),
    ("Add a Row (~above)", Do::Row(false)),
    ("Add a Row (~below)", Do::Row(true)),
    ("Delete a ~Row", Do::DelRow),
    ("Add a Column (~left)", Do::Col(false)),
    ("Add a Column (r~ight)", Do::Col(true)),
    ("Delete a ~Column", Do::DelCol),
];
const DISPLAY: [dlg::Entry; 3] = [('1', "~Show Full Codes"), ('2', "Show Codes as ~Icons"), ('3', "~Hide Codes")];

/// A place of the box Tab goes to, in the order of 6.2.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Codes,
    Print,
    Item(usize),
    Change,
    Display,
    Ok,
    Cancel,
}

pub(super) struct CodesBox {
    kind: u8,
    at: Place,
    /// Display of Merge Codes, open in its frame.
    open: Option<dlg::Open>,
}

impl CodesBox {
    pub(super) fn new(kind: u8) -> Box<dyn Screen> {
        Box::new(CodesBox { kind, at: Place::Ok, open: None })
    }

    fn items(&self) -> &'static [(&'static str, Do)] {
        match self.kind {
            2 => &TEXT,
            3 => &TABLE,
            _ => &FORM,
        }
    }

    fn places(&self) -> Vec<Place> {
        let mut v = vec![Place::Codes];
        if self.kind == 2 {
            v.push(Place::Print);
        }
        v.extend((0..self.items().len()).map(Place::Item));
        v.extend([Place::Change, Place::Display, Place::Ok, Place::Cancel]);
        v
    }

    fn step(&mut self, fwd: bool) {
        let v = self.places();
        let at = v.iter().position(|&p| p == self.at).unwrap_or(0);
        self.at = v[dlg::step(at, v.len(), fwd)];
    }

    /// Print of a text data file (6.2): the records one below the other,
    /// no page break between them.
    fn print(&self, wp: &mut Wp) -> Outcome {
        let mut d = wp.ed_ref().doc.clone();
        d.els = without_breaks(&d.els);
        print_doc(wp, &d, "the data file");
        Outcome::CloseAll
    }

    fn choose(&mut self, wp: &mut Wp, p: Place) -> Outcome {
        self.at = p;
        match p {
            Place::Codes => Outcome::Push(Over::new(CommandList::new())),
            Place::Print => self.print(wp),
            Place::Change => Outcome::Push(KindBox::new(self.kind, true)),
            Place::Display => {
                self.open = Some(dlg::Open { key: self.display_key(), at: wp.settings.merge_display.min(2) as usize });
                Outcome::Keep
            }
            Place::Ok | Place::Cancel => Outcome::Close,
            Place::Item(k) => {
                let Some(&(_, what)) = self.items().get(k) else { return Outcome::Keep };
                match what {
                    Do::Cmd(name) => {
                        return match pick_command(wp, name) {
                            Some(s) => Outcome::Push(Over::new(s)),
                            None => Outcome::Close,
                        };
                    }
                    Do::Names => return Outcome::Push(Over::new(FieldNames::new(wp, self.kind == 3))),
                    Do::Row(below) => crate::tables::insert_rows_at(wp, 1, below),
                    Do::DelRow => crate::tables::delete_rows(wp, 1),
                    Do::Col(right) => crate::tables::insert_cols_at(wp, 1, right),
                    Do::DelCol => crate::tables::delete_cols(wp, 1),
                }
                Outcome::Close
            }
        }
    }

    fn display_key(&self) -> char {
        (b'1' + self.items().len() as u8) as char
    }

    /// The place a key names.
    fn key_place(&self, c: char) -> Option<Place> {
        let c = c.to_ascii_lowercase();
        if c == self.display_key() || c == 'd' {
            return Some(Place::Display);
        }
        if let Some(k) = self.items().iter().enumerate().position(|(k, it)| c == (b'1' + k as u8) as char || dlg::mnemonic(it.0) == Some(c)) {
            return Some(Place::Item(k));
        }
        match c {
            'm' => Some(Place::Codes),
            't' => Some(Place::Change),
            'p' if self.kind == 2 => Some(Place::Print),
            _ => None,
        }
    }
}

/// A data file's text for Print: a blank line for the page break behind
/// each END RECORD; any other page break stays.
pub(super) fn without_breaks(els: &[El]) -> Vec<El> {
    let mut v = Vec::with_capacity(els.len());
    for (k, e) in els.iter().enumerate() {
        if matches!(e, El::Code(Code::HPg)) && k > 0 && is_cmd(&els[k - 1], "END RECORD") {
            v.extend([El::Code(Code::HRt), El::Code(Code::HRt)]);
        } else {
            v.push(e.clone());
        }
    }
    v
}

impl Screen for CodesBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    /// A click on a choice of Display of Merge Codes.
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        set_display_mode(wp, n.min(2) as u8);
        Outcome::Close
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(o) = &mut self.open {
            match o.input(i, &DISPLAY) {
                InGroup::Keep => return Outcome::Keep,
                // (the choice ends the box: measured)
                InGroup::Choose(k) => return self.mouse_select(wp, k, false),
                InGroup::Leave(fwd) => {
                    self.open = None;
                    self.step(fwd);
                    return Outcome::Keep;
                }
                InGroup::Shut => {
                    self.open = None;
                    return Outcome::Keep;
                }
                InGroup::Pass => self.open = None,
            }
        }
        if let Some(fwd) = dlg::focus_step(i) {
            self.step(fwd);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::MergeCodes) => self.choose(wp, Place::Codes),
            Input::Func(Func::Enter) | Input::Char(' ') => self.choose(wp, self.at),
            Input::Func(Func::Exit | Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Char(c) => match self.key_place(*c) {
                Some(p) => self.choose(wp, p),
                None => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        // (each group: column, line, width, height; from where its choices
        // stand; the lines of the choices)
        let (title, h, down) = match self.kind {
            2 => ("Merge Codes (Text Data File)", 12, 1),
            3 => ("Merge Codes (Table Data File)", 16, 0),
            _ => ("Merge Codes (Form File)", 12, 0),
        };
        #[cfg(test)]
        {
            let mut a: Vec<_> = self.items().iter().enumerate().map(|(k, it)| dlg::answer((b'1' + k as u8) as char, it.0)).collect();
            a.push(dlg::answer(self.display_key(), "~Display of Merge Codes"));
            dlg::note_answers(title, a, vec![]);
        }
        if g.cols < 73 || g.rows < h {
            return self.draw_small(wp, g, title);
        }
        let w = 73;
        let (x, y) = dlg::place(g, w, h);
        let y = if y + h + down <= g.rows { y + down } else { y };
        dlg::frame(g, x, y, w, h, title);
        let by = (y + h).saturating_sub(2);
        let mut cursor = None;
        let shut = self.open.is_none();
        // the choices
        let (col, lines): (usize, &[usize]) = match self.kind {
            2 => {
                dlg::group(g, x + 2, y + 2, 33, 5, "Common Merge Codes");
                (5, &[3, 4, 5])
            }
            3 => {
                dlg::group(g, x + 2, y + 1, 69, 3, "");
                dlg::group(g, x + 2, y + 4, 35, 9, "Table Edit");
                if y + 8 < by {
                    g.fill_row(y + 8, x + 5, (x + 34).min((x + w).saturating_sub(1)), '─', dlg::BOX);
                }
                (5, &[2, 5, 6, 7, 9, 10, 11])
            }
            _ => {
                dlg::group(g, x + 2, y + 2, 32, 7, "Common Merge Codes");
                (4, &[3, 4, 5, 6, 7])
            }
        };
        for (k, (label, _)) in self.items().iter().enumerate() {
            let row = y + lines[k];
            if row >= by {
                continue;
            }
            let c = x + if self.kind == 3 && k == 0 { 4 } else { col };
            let key = (b'1' + k as u8) as char;
            let on = shut && self.at == Place::Item(k);
            let e = if shut {
                g.text(c, row, &format!("{key}."), dlg::MN);
                dlg::label(g, c + 3, row, label, on)
            } else {
                g.text(c + 3, row, &label.replace('~', ""), dlg::BOX)
            };
            if on {
                cursor = Some((c + 3, row));
            }
            wp.hit(row, c, e, HitAction::Input(Input::Char(key)));
        }
        // Display of Merge Codes
        let (gx, gy, gw, gh, first) = match self.kind {
            2 => (x + 36, y + 2, 35, 5, 3),
            3 => (x + 38, y + 4, 33, 5, 5),
            _ => (x + 35, y + 2, 36, 7, 4),
        };
        let name = format!("{}. ~Display of Merge Codes", self.display_key());
        dlg::group(g, gx, gy, gw, gh, &if shut { name } else { dlg::unnumbered("~Display of Merge Codes") });
        if gx + gw <= g.cols && gy + gh <= g.rows {
            if shut && self.at == Place::Display {
                dlg::label(g, gx + 5, gy, "~Display of Merge Codes", true);
                cursor = Some((gx + 5, gy));
            }
            wp.hit(gy, gx + 1, gx + 28, HitAction::Input(Input::Char(self.display_key())));
            for (k, (key, label)) in DISPLAY.iter().enumerate() {
                let row = y + first + k;
                let here = self.open.as_ref().is_some_and(|o| o.at == k);
                let plain = label.replace('~', "");
                if !shut {
                    g.text(gx + 2, row, &format!("{key}."), dlg::MN);
                }
                radio(g, gx + 5, row, wp.settings.merge_display.min(2) as usize == k, if shut { &plain } else { label }, here);
                if here {
                    cursor = Some((gx + 9, row));
                }
                wp.hit(row, gx + 2, gx + 9 + plain.chars().count(), HitAction::Select(k));
            }
        }
        // the buttons
        let on = |p: Place| shut && self.at == p;
        // (while Display of Merge Codes is open no letter of a button is
        // marked: they are not to be chosen then, measured)
        let lt = |s: &str| if shut { s.to_string() } else { s.replace('~', "") };
        let codes_row = if self.kind == 2 { by.saturating_sub(2) } else { by };
        dlg::button(wp, g, x + 3, codes_row, &lt("~Merge Codes... Shft+F9"), on(Place::Codes), Input::Func(Func::MergeCodes));
        if on(Place::Codes) {
            cursor = Some((x + 4, codes_row));
        }
        if self.kind == 2 {
            dlg::button(wp, g, x + 3, by, &lt("        ~Print         "), on(Place::Print), Input::Char('p'));
            if on(Place::Print) {
                cursor = Some((x + 12, by));
            }
        }
        let change = lt("Change File ~Type...");
        let row = [
            dlg::Btn::key(&change, on(Place::Change), Input::Char('t')),
            dlg::Btn::key("OK", on(Place::Ok), Input::Func(Func::Exit)),
            dlg::Btn::key("Cancel", on(Place::Cancel), Input::Func(Func::Cancel)),
        ];
        let at = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        g.cursor = cursor.or(Some(match self.at {
            Place::Change => (at[0] + 1 + 12, by),
            Place::Cancel => (at[2] + 1, by),
            _ => (at[1] + 1, by),
        }));
    }
}

impl CodesBox {
    /// The box on a screen it has no room on: everything one below the
    /// other, what does not fit left out (its keys work).
    fn draw_small(&self, wp: &Wp, g: &mut Grid, title: &str) {
        let (w, h) = (44.min(g.cols), 18.min(if g.rows >= 20 { g.rows - 2 } else { g.rows }));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        let (by, right) = ((y + h).saturating_sub(2), (x + w).saturating_sub(1));
        let shut = self.open.is_none();
        let mut cursor = None;
        let mut rows: Vec<(char, &str, Place)> = self.items().iter().enumerate().map(|(k, it)| ((b'1' + k as u8) as char, it.0, Place::Item(k))).collect();
        rows.push((self.display_key(), "~Display of Merge Codes", Place::Display));
        // (the last lines are the buttons')
        let mut row = y + 2;
        let last = by.saturating_sub(2);
        for (key, label, p) in rows.into_iter().take_while(|_| y + 2 < last) {
            if row >= last {
                break;
            }
            let on = shut && self.at == p;
            let label = clip_mn(label, right.saturating_sub(x + 5));
            let e = if shut {
                g.text(x + 2, row, &format!("{key}."), dlg::MN);
                dlg::label(g, x + 5, row, &label, on)
            } else {
                g.text(x + 5, row, &label.replace('~', ""), dlg::BOX)
            };
            if on {
                cursor = Some((x + 5, row));
            }
            wp.hit(row, x + 2, e, HitAction::Input(Input::Char(key)));
            row += 1;
        }
        for (k, (key, label)) in DISPLAY.iter().enumerate() {
            if row >= last || x + 32 > right {
                break;
            }
            let here = self.open.as_ref().is_some_and(|o| o.at == k);
            let plain = label.replace('~', "");
            if !shut {
                g.text(x + 5, row, &format!("{key}."), dlg::MN);
            }
            radio(g, x + 8, row, wp.settings.merge_display.min(2) as usize == k, if shut { &plain } else { label }, here);
            if here {
                cursor = Some((x + 12, row));
            }
            wp.hit(row, x + 5, x + 12 + plain.chars().count(), HitAction::Select(k));
            row += 1;
        }
        let mut c = x + 2;
        let mut buttons = vec![("~Merge Codes... Shft+F9", Place::Codes, by.saturating_sub(2), Input::Func(Func::MergeCodes))];
        if self.kind == 2 {
            buttons.push(("~Print", Place::Print, by.saturating_sub(2), Input::Char('p')));
        }
        buttons.push(("Change File ~Type...", Place::Change, by.saturating_sub(1), Input::Char('t')));
        for (label, p, r, key) in buttons {
            if p == Place::Change {
                c = x + 2;
            }
            if r <= y || c + dlg::button_w(label) > right {
                continue;
            }
            let on = shut && self.at == p;
            if on {
                cursor = Some((c + 1, r));
            }
            let label = if shut { label.to_string() } else { label.replace('~', "") };
            c = dlg::button(wp, g, c, r, &label, on, key) + 2;
        }
        let at = dlg::ok_cancel(wp, g, x, w, by, shut && self.at == Place::Ok, shut && self.at == Place::Cancel, Input::Func(Func::Exit));
        g.cursor = cursor.or(Some((if self.at == Place::Cancel { at + 11 } else { at + 1 }, by)));
    }
}

/// The first `n` characters of `s`, a `~` before a letter not counted.
fn clip_mn(s: &str, mut n: usize) -> String {
    let fits = |c: &char| {
        let ok = *c == '~' || n > 0;
        n = n.saturating_sub(usize::from(*c != '~'));
        ok
    };
    s.chars().take_while(fits).collect()
}

// =================================================== what the choices open

/// A box a choice of `CodesBox` opened: when it has put its codes in,
/// the box under it goes too; left without (Cancel), it comes back to it,
/// as in 6.2.
struct Over(Box<dyn Screen>);

impl Over {
    fn new(s: Box<dyn Screen>) -> Box<dyn Screen> {
        Box::new(Over(s))
    }
    fn run(&mut self, wp: &mut Wp, f: impl FnOnce(&mut Box<dyn Screen>, &mut Wp) -> Outcome) -> Outcome {
        let state = |wp: &Wp| (wp.ed_ref().doc.els.len(), wp.ed_ref().cursor);
        let was = state(wp);
        match f(&mut self.0, wp) {
            Outcome::Close if state(wp) != was => Outcome::CloseAll,
            Outcome::Replace(n) => Outcome::Replace(Over::new(n)),
            o => o,
        }
    }
}

impl Screen for Over {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.run(wp, |s, wp| s.input(wp, i))
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.run(wp, |s, wp| s.mouse_select(wp, n, double))
    }
    fn kind(&self) -> ScreenKind {
        self.0.kind()
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.0.draw(wp, g)
    }
    fn keeps_help_key(&self) -> bool {
        self.0.keeps_help_key()
    }
    fn take_text(&mut self, s: &str) -> bool {
        self.0.take_text(s)
    }
}
