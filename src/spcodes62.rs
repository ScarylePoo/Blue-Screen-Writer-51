//! Shift-F8, 6 Character, 7 Special Codes of the 6.2 interface, as 6.2
//! lays it out: the codes in four groups of radio buttons (Hard Tab
//! Codes, Hard Tab Codes with Dot Leaders, Hyphenation Codes, Other
//! Codes).  A number or letter picks one, Insert (Enter, F7) puts it at
//! the cursor and goes back to the document, as in 6.2; Insert with none
//! picked, Cancel and Esc go back to Character Format.  The hard tabs
//! with dot leaders are not codes of this program: dim.

use crate::doc::{Code, El, TabKind};
use crate::fmt::Fmt;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};
use crate::dlg;

/// What an entry puts in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Put {
    Fmt(Fmt0),
    Code(Code0),
    Ch(char),
    /// Not a code of this program (dim).
    Off,
}

/// The codes as plain values (`Fmt` and `Code` are not `Copy`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fmt0 {
    Tab(TabKind),
    ISRt,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Code0 {
    HardHyphen,
    SoftHyphen,
    HardSpace,
}

/// The entries: key, label (`~` before its letter), what it puts in,
/// group (0 Hard Tab Codes, 1 with Dot Leaders, 2 Hyphenation, 3 Other).
const ENTRIES: [(char, &str, Put, usize); 14] = [
    ('1', "~Left (Home,Tab)", Put::Fmt(Fmt0::Tab(TabKind::Left)), 0),
    ('2', "~Center (Home,Shft+F6)", Put::Fmt(Fmt0::Tab(TabKind::Center)), 0),
    ('3', "~Right (Home,Alt+F6)", Put::Fmt(Fmt0::Tab(TabKind::Right)), 0),
    ('4', "~Decimal (Ctrl+F6)", Put::Fmt(Fmt0::Tab(TabKind::Decimal)), 0),
    ('5', "L~eft (Home,Home,Tab)", Put::Off, 1),
    ('6', "Ce~nter (Home,Home,Shft+F6)", Put::Off, 1),
    ('7', "Righ~t (Home,Home,Alt+F6)", Put::Off, 1),
    ('8', "Deci~mal (Home,Home,Ctrl+F6)", Put::Off, 1),
    ('Y', "H~yphen (-)", Put::Ch('-'), 2),
    ('A', "D~ash Character (Home,-)", Put::Code(Code0::HardHyphen), 2),
    ('S', "~Soft Hyphen (Ctrl+-)", Put::Code(Code0::SoftHyphen), 2),
    ('F', "Hyphenation So~ft Return (Home,Enter)", Put::Fmt(Fmt0::ISRt), 2),
    ('W', "Hyphenation Ignore ~Word (Home,/)", Put::Fmt(Fmt0::Cancel), 2),
    ('H', "~Hard Space (Home,Space)", Put::Code(Code0::HardSpace), 3),
];

const GROUPS: [&str; 4] = ["Hard Tab Codes", "Hard Tab Codes with Dot Leaders", "Hyphenation Codes", "Other Codes"];

/// The box as 6.2 has it on 80 columns: 76 wide, 17 high.
const W: usize = 76;
const H: usize = 17;

/// `HitAction::Select` of an entry (+ its index).
const ENTRY_HIT: usize = 1 << 13;

pub struct SpecialCodes {
    /// The entry picked (its radio button on).
    picked: Option<usize>,
    /// The focus: an entry (that is not dim), then Insert, Cancel.
    focus: dlg::Focus,
}

/// The box (Shift-F8, 6, 7).
pub fn open(_: &mut Wp) -> Box<dyn Screen> {
    let n = places().len();
    Box::new(SpecialCodes { picked: None, focus: dlg::Focus::new(n - 2) })
}

/// The places of the focus: the entries that are not dim, then Insert
/// (`INSERT`) and Cancel (`CANCEL`).
fn places() -> Vec<usize> {
    let mut v: Vec<usize> = (0..ENTRIES.len()).filter(|&k| ENTRIES[k].2 != Put::Off).collect();
    v.push(INSERT);
    v.push(CANCEL);
    v
}

const INSERT: usize = usize::MAX - 1;
const CANCEL: usize = usize::MAX;

/// Where an entry stands: column (from the left frame line) and line
/// (from the top frame line).
fn spot(k: usize) -> (usize, usize) {
    let g = ENTRIES[k].3;
    let first = ENTRIES.iter().position(|e| e.3 == g).unwrap_or(0);
    let col = if g % 2 == 0 { 4 } else { 39 };
    let row = if g < 2 { 3 } else { 9 };
    (col, row + k - first)
}

impl SpecialCodes {
    fn at(&self) -> usize {
        let p = places();
        p[self.focus.at.min(p.len() - 1)]
    }

    /// The entry of a key: its number or letter, or the letter marked in
    /// its label (a dim one is none).
    fn entry_of(c: char) -> Option<usize> {
        let lc = c.to_ascii_lowercase();
        let k = ENTRIES.iter().position(|e| e.0.to_ascii_lowercase() == lc).or_else(|| ENTRIES.iter().position(|e| dlg::mnemonic(e.1) == Some(lc)))?;
        (ENTRIES[k].2 != Put::Off).then_some(k)
    }

    fn pick(&mut self, k: usize) {
        self.picked = Some(k);
        if let Some(p) = places().iter().position(|&p| p == k) {
            self.focus.at = p;
        }
    }

    /// Insert: the code picked at the cursor, then back to the document;
    /// none picked: back to the box under it.
    fn insert(&mut self, wp: &mut Wp) -> Outcome {
        let Some(k) = self.picked else { return Outcome::Close };
        let e = wp.ed();
        match ENTRIES[k].2 {
            Put::Fmt(Fmt0::Tab(t)) => e.insert_code(Code::Fmt(Fmt::HardTab(t))),
            Put::Fmt(Fmt0::ISRt) => e.insert_code(Code::Fmt(Fmt::ISRt)),
            Put::Fmt(Fmt0::Cancel) => e.insert_code(Code::Fmt(Fmt::CancelHyph)),
            Put::Code(Code0::HardHyphen) => e.insert_code(Code::HardHyphen),
            Put::Code(Code0::SoftHyphen) => e.insert_code(Code::SoftHyphen),
            Put::Code(Code0::HardSpace) => e.insert_code(Code::HardSpace),
            Put::Ch(c) => e.insert_els(&[El::Ch(c)]),
            Put::Off => return Outcome::Keep,
        }
        wp.after_edit();
        // (6.2: back to the document, Character Format and Format closed)
        wp.close_menus();
        Outcome::Close
    }
}

impl Screen for SpecialCodes {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = places().len();
        if self.focus.key(i, n) {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Exit) => self.insert(wp),
            Input::Func(Func::Enter) | Input::Char(' ') => match self.at() {
                CANCEL => Outcome::Close,
                INSERT => self.insert(wp),
                // (Space on an entry picks it; Enter picks it and inserts)
                k => {
                    self.pick(k);
                    if *i == Input::Char(' ') { Outcome::Keep } else { self.insert(wp) }
                }
            },
            Input::Char(c) => {
                if let Some(k) = Self::entry_of(*c) {
                    self.pick(k);
                }
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if let Some(k) = n.checked_sub(ENTRY_HIT).filter(|&k| k < ENTRIES.len()) {
            self.pick(k);
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        dlg::note_answers("Special Codes", ENTRIES.iter().map(|e| if e.2 == Put::Off { dlg::answer(e.0, &e.1.replace('~', "")) } else { dlg::answer(e.0, e.1) }).collect(), vec![]);
        // (6.2: one column from the screen's left edge on 80 columns)
        let (x, y) = dlg::place(g, W, H);
        let x = x.saturating_sub(1);
        dlg::frame(g, x, y, W, H, "Special Codes");
        let at = self.at();
        let mut cursor = None;
        for (gi, t) in GROUPS.iter().enumerate() {
            let (c, r) = (if gi % 2 == 0 { 3 } else { 38 }, if gi < 2 { 2 } else { 8 });
            g.text(x + c, y + r, t, dlg::BOX);
        }
        for (k, (key, label, put, _)) in ENTRIES.iter().enumerate() {
            let (c, r) = spot(k);
            let (cx, row) = (x + c, y + r);
            // (what the screen has no room for is left out)
            if row + 1 >= y + H {
                continue;
            }
            let on = self.picked == Some(k);
            if *put == Put::Off {
                let st = dlg::dim();
                g.text(cx, row, &format!("{key}. ( ) "), st);
                g.text_mn(cx + 7, row, label, st, st);
                continue;
            }
            g.text(cx, row, &format!("{key}."), dlg::MN);
            g.text(cx + 3, row, if on { "(■)" } else { "( )" }, dlg::BOX);
            if on {
                g.put(cx + 4, row, '■', dlg::MN);
            }
            let e = dlg::label(g, cx + 7, row, label, at == k);
            if at == k {
                cursor = Some((cx + 4, row));
            }
            wp.hit(row, cx, e, HitAction::Select(ENTRY_HIT + k));
        }
        let by = y + H - 2;
        let row = [dlg::Btn::key("Insert", at == INSERT, Input::Func(Func::Exit)), dlg::Btn::key("Cancel", at == CANCEL, Input::Func(Func::Cancel))];
        let bx = dlg::buttons(wp, g, (x + W).saturating_sub(1), by, &row);
        g.cursor = cursor.or(Some((if at == CANCEL { bx[1] } else { bx[0] } + 1, by)));
    }
}
