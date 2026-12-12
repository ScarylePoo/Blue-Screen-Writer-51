//! Drop Cap in the 6.2 interface (Shift-F8, 6 Character, 8 Drop Cap;
//! Font, Drop Cap): the box "Drop Cap" with its two pictures, In Text and
//! In Margin, and the buttons Edit..., Use Previous, Off, Cancel; the box
//! "Edit Drop Cap Definition" with its groups Size, Position and
//! Adjustments, and "Drop Cap Font" (as measured on the real 6.2).
//!
//! What they set is the `[Drop Cap]` code of the paragraph and the
//! `[Drop Cap Def]` before it (`extras.rs`): lines, in the margin, the
//! characters dropped (or the first word), the part in the margin, the
//! text wrapped round the cap or not, the shift of the text beside it, the
//! cap's font and attributes.  What this program cannot do with a drop
//! cap (Adjust Paragraph Text Down, Allow for Descender and Diacritic,
//! Border/Fill, the cap's colour) is shown dim.
//!
//! The 5.1 interface keeps its menu line (`extras::drop_cap_screen`).

use crate::doc::*;
use crate::extras::{drop_cap_of, drop_opt_at, para_bounds, set_drop_cap, set_drop_opt};
use crate::fmt::{DropOpt, Fmt};
use crate::grid::Grid;
use crate::ibox62::{Act, Bt, Fld, IBox, It, K, St};
use crate::ui::{Screen, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// A drop cap as the boxes show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Dc {
    pub lines: u8,
    pub margin: bool,
    pub opt: DropOpt,
    /// Number of Characters To Drop (kept while Drop First Word is on)
    pub nchars: u8,
    pub first_word: bool,
    /// Shift Text Left/Right: 0 No, 1 Left, 2 Right, and how far
    pub dir: usize,
    pub dist: i32,
    /// the font of the text at the cursor (the cap's when it has none of its own)
    pub text_font: String,
}

impl Dc {
    /// The drop cap of the paragraph at the cursor, else a new one.
    pub fn now(wp: &Wp) -> Dc {
        let e = wp.ed_ref();
        let (lines, margin, opt) = match drop_cap_of(&e.doc.els, e.cursor) {
            Some((k, lines, margin)) => (lines, margin, drop_opt_at(&e.doc, k)),
            None => (3, false, DropOpt::default()),
        };
        let text_font = e.format_state_at(e.cursor).font.name;
        Dc {
            lines,
            margin,
            nchars: opt.chars.max(1),
            first_word: opt.chars == 0,
            dir: match opt.shift {
                0 => 0,
                s if s < 0 => 1,
                _ => 2,
            },
            dist: opt.shift.abs(),
            opt,
            text_font,
        }
    }

    /// The options as the code holds them.
    pub fn options(&self) -> DropOpt {
        let shift = match self.dir {
            1 => -self.dist,
            2 => self.dist,
            _ => 0,
        };
        DropOpt { chars: if self.first_word { 0 } else { self.nchars }, shift, ..self.opt.clone() }
    }

    /// Into the paragraph at the cursor (it gets a drop cap if it had none).
    pub fn apply(&self, wp: &mut Wp) {
        set_drop_opt(wp.ed(), self.lines.clamp(2, 9), self.margin, self.options());
        wp.after_edit();
    }
}

// ------------------------------------------------------------ Drop Cap

/// The pictures of the box: a big letter and the lines beside it, the
/// last line under the letter (In Text) or not (In Margin).
const PIC: [&str; 3] = [" ▄  ▄ ▄▄▄▄▄▄▄▄▄ ", " █▄▄█ ▄▄▄▄▄▄▄▄▄ ", " █  █ ▄▄▄▄▄▄▄▄▄ "];
const PIC_TEXT: &str = " ▄▄▄▄▄▄▄▄▄▄▄▄▄▄ ";
const PIC_MARGIN: &str = "      ▄▄▄▄▄▄▄▄▄ ";

fn pictures(_: &Dc, _: &Wp, g: &mut Grid, x: usize, y: usize) {
    for (k, c) in [2usize, 25].into_iter().enumerate() {
        crate::dlg::inner(g, x + c, y + 1, 18, 6, "");
        for (r, line) in PIC.iter().chain([if k == 0 { &PIC_TEXT } else { &PIC_MARGIN }]).enumerate() {
            g.text(x + c + 1, y + 2 + r, line, crate::dlg::BOX);
        }
    }
}

fn in_text(wp: &mut Wp, st: &St<Dc>) -> Act {
    let mut d = st.borrow().clone();
    d.margin = false;
    d.opt.pct = 0;
    d.apply(wp);
    Act::Close
}

fn in_margin(wp: &mut Wp, st: &St<Dc>) -> Act {
    let mut d = st.borrow().clone();
    d.margin = true;
    d.apply(wp);
    Act::Close
}

fn edit(wp: &mut Wp, _: &St<Dc>) -> Act {
    Act::Replace(edit_box(wp))
}

/// Use Previous: the paragraph gets a drop cap like the last one before
/// it (none: 6.2 does nothing, this program says why).
fn use_previous(wp: &mut Wp, _: &St<Dc>) -> Act {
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
            Act::Close
        }
        None => {
            wp.flash("There is no drop cap before this paragraph");
            Act::Keep
        }
    }
}

fn off(wp: &mut Wp, _: &St<Dc>) -> Act {
    if drop_cap_of(&wp.ed_ref().doc.els, wp.ed_ref().cursor).is_some() {
        set_drop_cap(wp.ed(), None);
        wp.after_edit();
    }
    Act::Close
}

/// The box Drop Cap.  In Text and In Margin give the paragraph its drop
/// cap (one already there keeps its definition) and go back; F7 and Esc
/// leave it as it is.
pub fn drop_cap_box(wp: &Wp) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(Dc::now(wp)));
    let items = vec![
        It::new('1', "In ~Text", K::Do { act: in_text, value: None }, 7, 2, 0),
        It::new('2', "In ~Margin", K::Do { act: in_margin, value: None }, 7, 25, 0),
    ];
    let btns = vec![
        Bt::at("~Edit...", 2, Some(edit as fn(&mut Wp, &St<Dc>) -> Act)),
        Bt::at("~Use Previous", 12, Some(use_previous as fn(&mut Wp, &St<Dc>) -> Act)),
        Bt::at("~Off", 27, Some(off as fn(&mut Wp, &St<Dc>) -> Act)),
        Bt::at("Cancel", 34, Some(crate::ibox62::cancel_btn::<Dc> as fn(&mut Wp, &St<Dc>) -> Act)),
    ];
    let mut b = IBox::new("Drop Cap", 45, 11, st, items, vec![], |_, _| Act::Close).compared().with_buttons(btns);
    b.bias = 1;
    b.more = Some(pictures);
    b.subs = vec!['e'];
    Box::new(b)
}

// ------------------------------------------------- Edit Drop Cap Definition

fn num(s: &str) -> Result<f64, String> {
    s.trim().trim_end_matches('%').trim().replace(',', ".").parse::<f64>().map_err(|_| format!("Not a number: {s}"))
}

fn chars_get(d: &Dc, _: &Wp) -> String {
    d.nchars.to_string()
}
fn chars_set(d: &mut Dc, _: &Wp, s: &str) -> Result<(), String> {
    match num(s)?.round() {
        n if (1.0..=DropOpt::MAX_CHARS as f64).contains(&n) => {
            d.nchars = n as u8;
            Ok(())
        }
        _ => Err(format!("1 to {} characters can be dropped", DropOpt::MAX_CHARS)),
    }
}
fn chars_spin(d: &mut Dc, up: bool) {
    d.nchars = if up { d.nchars.saturating_add(1) } else { d.nchars.saturating_sub(1) }.clamp(1, DropOpt::MAX_CHARS);
}
fn lines_get(d: &Dc, _: &Wp) -> String {
    format!("{}.0", d.lines)
}
/// (whole lines only: a drop cap here stands beside whole lines; 2.4 is 2)
fn lines_set(d: &mut Dc, _: &Wp, s: &str) -> Result<(), String> {
    match num(s)?.round() {
        n if (2.0..=9.0).contains(&n) => {
            d.lines = n as u8;
            Ok(())
        }
        _ => Err("A drop cap is 2 to 9 lines high".into()),
    }
}
fn lines_spin(d: &mut Dc, up: bool) {
    d.lines = if up { d.lines + 1 } else { d.lines.saturating_sub(1) }.clamp(2, 9);
}
fn pct_get(d: &Dc, _: &Wp) -> String {
    if d.margin { "100".into() } else { d.opt.pct.to_string() }
}
fn pct_put(d: &mut Dc, n: u8) {
    d.margin = n >= 100;
    d.opt.pct = if n >= 100 { 0 } else { n };
}
fn pct_set(d: &mut Dc, _: &Wp, s: &str) -> Result<(), String> {
    match num(s)?.round() {
        n if (0.0..=100.0).contains(&n) => {
            pct_put(d, n as u8);
            Ok(())
        }
        _ => Err("0 to 100 percent".into()),
    }
}
fn pct_spin(d: &mut Dc, up: bool) {
    let n = if d.margin { 100 } else { d.opt.pct };
    pct_put(d, if up { n.saturating_add(1).min(100) } else { n.saturating_sub(1) });
}
fn shift_opts(_: &Dc) -> Vec<&'static str> {
    vec!["No", "Left", "Right"]
}
fn shift_get(d: &Dc) -> usize {
    d.dir
}
fn shift_set(d: &mut Dc, _: &Wp, k: usize) {
    d.dir = k.min(2);
}
fn dist_get(d: &Dc, _: &Wp) -> String {
    fmt_inches(d.dist)
}
fn dist_set(d: &mut Dc, _: &Wp, s: &str) -> Result<(), String> {
    match parse_measure(s) {
        Some(v) if (0..=DropOpt::MAX_SHIFT).contains(&v) => {
            d.dist = v;
            Ok(())
        }
        Some(_) => Err(format!("The text moves at most {}", fmt_inches(DropOpt::MAX_SHIFT))),
        None => Err(format!("Not a measure: {s}")),
    }
}

fn edit_ok(wp: &mut Wp, st: &St<Dc>) -> Act {
    let d = st.borrow().clone();
    d.apply(wp);
    Act::Close
}

fn font(wp: &mut Wp, st: &St<Dc>) -> Act {
    Act::Push(font_box(wp, st.clone()))
}

/// The box Edit Drop Cap Definition (Drop Cap, Edit...): OK gives the
/// paragraph at the cursor this drop cap and goes back to the box under
/// Drop Cap (Character Format).
pub fn edit_box(wp: &Wp) -> Box<dyn Screen> {
    edit_box_of(Rc::new(RefCell::new(Dc::now(wp))))
}

fn edit_box_of(st: St<Dc>) -> Box<dyn Screen> {
    let items = vec![
        It::new('1', "~Number of Characters To Drop:", K::Num { get: chars_get, set: chars_set, spin: Some(chars_spin), w: 6 }, 2, 4, 44).off_when(|d| d.first_word),
        It::new('2', "Drop First ~Word of Paragraph", K::Check { get: |d| d.first_word, set: |d, on| d.first_word = on }, 3, 4, 0),
        It::new('3', "~Height in Lines:", K::Num { get: lines_get, set: lines_set, spin: Some(lines_spin), w: 6 }, 4, 4, 44),
        It::new('4', "~Move Into Margin (Percent):", K::Num { get: pct_get, set: pct_set, spin: Some(pct_spin), w: 6 }, 7, 4, 44),
        It::new('5', "Adjust Paragraph Text Down (Lines):", K::Off { check: None, value: "0.0    ▲▼" }, 8, 4, 44),
        It::new('6', "~Shift Text Left/Right", K::Drop { opts: shift_opts, get: shift_get, set: shift_set, w: 5, field: Some(Fld { on: &[1, 2], get: dist_get, set: dist_set, col: 44 }) }, 9, 4, 30),
        It::new('7', "Wrap ~Text Around Drop Cap", K::Check { get: |d| d.opt.wrap, set: |d, on| d.opt.wrap = on }, 12, 4, 0),
        It::new('8', "Allow for Descender", K::Off { check: Some(false), value: "" }, 13, 4, 0),
        It::new('9', "Allow for Diacritic", K::Off { check: Some(false), value: "" }, 14, 4, 0),
    ];
    let btns = vec![Bt::at("~Font...", 3, Some(font as fn(&mut Wp, &St<Dc>) -> Act)), Bt::at("Border/Fill...", 13, None)];
    let mut b = IBox::new("Edit Drop Cap Definition", 60, 18, st, items, btns, edit_ok).compared();
    b.bias = -1;
    b.frames = vec![(1, 2, 56, 5, "Size"), (6, 2, 56, 5, "Position"), (11, 2, 56, 5, "Adjustments")];
    b.subs = vec!['f'];
    Box::new(b)
}

// ------------------------------------------------------------ Drop Cap Font

/// The appearance of the cap: the attributes in the columns of 6.2.
const APPEAR: [(&str, Attr, usize, usize); 9] = [
    ("~Bold", Attr::Bold, 7, 3),
    ("~Underline", Attr::Underline, 8, 3),
    ("~Dbl Undline", Attr::DblUnderline, 9, 3),
    ("~Italics", Attr::Italic, 7, 22),
    ("~Outline", Attr::Outline, 8, 22),
    ("Sh~adow", Attr::Shadow, 9, 22),
    ("Small ~Caps", Attr::SmallCaps, 7, 37),
    ("~Redline", Attr::Redline, 8, 37),
    ("~Strikeout", Attr::Strikeout, 9, 37),
];

fn font_name(d: &Dc) -> &str {
    if d.opt.font.is_empty() { &d.text_font } else { &d.opt.font }
}

fn font_value(d: &Dc, _: &Wp) -> String {
    let n: String = font_name(d).chars().take(37).collect();
    format!("[ {n:<37} ↓]")
}

fn font_list(wp: &mut Wp, st: &St<Dc>) -> Act {
    let cur = font_name(&st.borrow()).to_string();
    let names = crate::fontsetup::visible(crate::fonts::families(), &cur);
    let at = names.iter().position(|n| n.eq_ignore_ascii_case(&cur)).unwrap_or(0);
    let s = st.clone();
    let chosen = names.clone();
    let _ = wp;
    Act::Push(crate::linefill_ui::list_screen(
        "Font",
        names,
        at,
        Rc::new(move |_, k| {
            if let Some(n) = chosen.get(k) {
                let mut d = s.borrow_mut();
                // (the font of the text: none of its own)
                d.opt.font = if n.eq_ignore_ascii_case(&d.text_font) { String::new() } else { n.chars().filter(|c| *c != ';' && !c.is_control()).take(60).collect() };
            }
        }),
    ))
}

/// The font and attributes the cap gets, as 6.2 shows them under
/// Resulting Font.
fn resulting(d: &Dc, _: &Wp, g: &mut Grid, x: usize, y: usize) {
    let mut s = font_name(d).to_string();
    for (label, a, ..) in APPEAR {
        if d.opt.attrs.has(a) {
            s.push(' ');
            s.push_str(&label.replace('~', ""));
        }
    }
    g.text(x + 4, y + 13, &s.chars().take(50).collect::<String>(), crate::dlg::BOX);
}

fn normal(_: &mut Wp, st: &St<Dc>) -> Act {
    st.borrow_mut().opt.attrs = AttrSet(0);
    Act::Keep
}

macro_rules! appear_item {
    ($k:expr) => {
        It::new('\0', APPEAR[$k].0, K::Check { get: |d| d.opt.attrs.has(APPEAR[$k].1), set: |d, on| d.opt.attrs.set(APPEAR[$k].1, on) }, APPEAR[$k].2, APPEAR[$k].3, 0)
    };
}

/// Drop Cap Font (Edit Drop Cap Definition, Font...): 1 the font of the
/// cap, 2 its appearance; Normal takes the attributes away.  The colour of
/// a cap is not in this program (Color... dim).
pub fn font_box(wp: &Wp, st: St<Dc>) -> Box<dyn Screen> {
    font_box_ok(wp, st, |_, _| Act::Close)
}

/// Macros, DropCapFontDlg: the box Drop Cap Font by itself; OK gives the
/// paragraph at the cursor its drop cap (a new one if it had none) with
/// that font, as OK of Edit Drop Cap Definition does.
pub fn font_box_alone(wp: &Wp) -> Box<dyn Screen> {
    font_box_ok(wp, Rc::new(RefCell::new(Dc::now(wp))), edit_ok)
}

fn font_box_ok(_wp: &Wp, st: St<Dc>, ok: fn(&mut Wp, &St<Dc>) -> Act) -> Box<dyn Screen> {
    let items = vec![
        It::new('1', "~Font", K::Do { act: font_list, value: Some(font_value) }, 3, 4, 12),
        It::new('2', "Appearance", K::Group((2..11).collect()), 6, 4, 0),
        appear_item!(0),
        appear_item!(1),
        appear_item!(2),
        appear_item!(3),
        appear_item!(4),
        appear_item!(5),
        appear_item!(6),
        appear_item!(7),
        appear_item!(8),
    ];
    let btns = vec![Bt::at("~Normal", 3, Some(normal as fn(&mut Wp, &St<Dc>) -> Act)), Bt::at("Color...", 13, None)];
    let mut b = IBox::new("Drop Cap Font", 58, 17, st, items, btns, ok).compared();
    b.bias = -1;
    b.frames = vec![(2, 2, 54, 3, ""), (6, 2, 54, 5, ""), (12, 2, 54, 3, "Resulting Font")];
    b.more = Some(resulting);
    Box::new(b)
}
