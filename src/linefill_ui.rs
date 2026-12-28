//! The screens to choose a line (`pen_screen`), a fill (`fill_screen`),
//! a whole border (`deco_screen`: Customize) and a colour
//! (`color_screen`), and the document's own line styles
//! (`line_styles_screen`).  They are forms (menus.rs), so they are full
//! screens in the 5.1 interface and boxes over the document in the 6.2
//! one.  (linefill.rs re-exports everything here.)
//!
//! Each takes the current value and a `Done<T>`: it is called once, with
//! the new value, when the screen is left with F7 or Enter (not with
//! Cancel or Esc).  The screen then closes and the one below shows again
//! — also after F7, which elsewhere goes back to the document.
#![allow(dead_code)]

use crate::doc::{fmt_inches, parse_measure};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::linefill::*;
use crate::menus::{Edit, Form, Item};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::rc::Rc;

/// What a screen here calls with the value chosen.
pub type Done<T> = Rc<dyn Fn(&mut Wp, T)>;

/// A form over a value: the items change the shared value, leaving it
/// with F7 or Enter hands the value on.
struct Picker<T: Copy + 'static> {
    form: Box<Form>,
    st: Rc<RefCell<T>>,
    done: Done<T>,
}

impl<T: Copy + 'static> Screen for Picker<T> {
    fn kind(&self) -> ScreenKind {
        self.form.kind()
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match self.form.input(wp, i) {
            Outcome::Close | Outcome::CloseAll => {
                if !matches!(i, Input::Func(Func::Cancel | Func::Esc)) {
                    let v = *self.st.borrow();
                    (self.done)(wp, v);
                }
                Outcome::Close
            }
            o => o,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g);
        // (a style in use not deleted: the 5.1 screen says so on its
        // bottom line, until the next key, as the 6.2 box on the status line)
        if self.form.full_screen() && wp.message.as_deref() == Some(crate::border62::STYLE_IN_USE) && g.rows > 0 {
            let r = g.rows - 1;
            g.fill_row(r, 0, g.cols, ' ', wp.theme.normal);
            g.text(0, r, crate::border62::STYLE_IN_USE, wp.theme.normal);
        }
    }
}

fn picker<T: Copy + 'static>(title: &str, st: Rc<RefCell<T>>, items: Vec<Item>, done: Done<T>) -> Box<dyn Screen> {
    let mut form = Form::new(title, items);
    form.value_col = 36;
    // (5.1 has no such screens: a key that is no choice changes nothing)
    form.strays_kept = true;
    Box::new(Picker { form, st, done })
}

/// A list to choose one entry of: Up, Down, Home, End, a digit or the
/// first letter of a name; Enter chooses, Cancel leaves.
struct ListPick {
    title: String,
    names: Vec<String>,
    cur: usize,
    done: Done<usize>,
    /// (6.x) the focus on Select, not on the list
    on_btn: bool,
}

/// A list of names to choose one of (`cur`: where the cursor starts).
pub fn list_screen(title: &str, names: Vec<String>, cur: usize, done: Done<usize>) -> Box<dyn Screen> {
    let cur = cur.min(names.len().saturating_sub(1));
    Box::new(ListPick { title: title.into(), names, cur, done, on_btn: false })
}

impl ListPick {
    fn key_of(n: usize) -> Option<char> {
        match n {
            0..=8 => char::from_digit(n as u32 + 1, 10),
            9..=34 => Some((b'A' + (n - 9) as u8) as char),
            _ => None,
        }
    }
}

impl Screen for ListPick {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.names.len();
        // 6.x: Tab goes between the list (Up and Down its own) and Select;
        // on Select the arrows move back too, Space presses it
        if crate::dlg::on() {
            let list = !self.on_btn && matches!(i, Input::Func(Func::Up | Func::Down));
            if !list && crate::dlg::focus_step(i).is_some() {
                self.on_btn = !self.on_btn;
                return Outcome::Keep;
            }
            if self.on_btn && matches!(i, Input::Char(' ')) {
                return self.input(wp, &Input::Func(Func::Enter));
            }
        }
        match i {
            Input::Func(Func::Up) => self.cur = self.cur.saturating_sub(1),
            Input::Func(Func::Down) => self.cur = (self.cur + 1).min(n.saturating_sub(1)),
            Input::Func(Func::Home) | Input::Func(Func::PgUp) => self.cur = 0,
            Input::Func(Func::End) | Input::Func(Func::PgDn) => self.cur = n.saturating_sub(1),
            Input::Func(Func::Enter) | Input::Func(Func::Exit) => {
                if n > 0 {
                    (self.done)(wp, self.cur);
                }
                return Outcome::Close;
            }
            Input::Func(Func::Cancel) | Input::Func(Func::Esc) | Input::Char('0') => return Outcome::Close,
            Input::Char(c) => {
                let uc = c.to_ascii_uppercase();
                if let Some(k) = (0..n).find(|k| Self::key_of(*k) == Some(uc)) {
                    (self.done)(wp, k);
                    return Outcome::Close;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n < self.names.len() {
            self.cur = n;
            self.on_btn = false;
            if double {
                (self.done)(wp, n);
                return Outcome::Close;
            }
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let box62 = crate::dlg::on();
        let room = g.rows.saturating_sub(if box62 { 6 } else { 4 }).max(1);
        let top = self.cur.saturating_sub(room - 1);
        let rows = self.names.len().saturating_sub(top).min(room);
        let line = |k: usize| format!("{} {}", Self::key_of(k).map_or("  ".to_string(), |c| format!("{c}.")), self.names[k]);
        if box62 {
            use crate::dlg;
            let w = (self.names.iter().map(|s| s.chars().count()).max().unwrap_or(0) + 10).max(dlg::width(&self.title) + 8).max(30).min(g.cols);
            let h = rows + 4;
            let (x, y) = dlg::place(g, w, h);
            dlg::frame(g, x, y, w, h, &self.title);
            for r in 0..rows {
                let k = top + r;
                let st = if k == self.cur { dlg::SEL } else { dlg::BOX };
                g.fill_row(y + 1 + r, x + 2, x + w - 2, ' ', st);
                g.text(x + 3, y + 1 + r, &line(k), st);
                wp.hit(y + 1 + r, x + 1, x + w - 1, HitAction::Select(k));
            }
            dlg::button(wp, g, x + w - 11, y + h - 2, "Select", self.on_btn, Input::Func(Func::Enter));
            g.cursor = Some(if self.on_btn { (x + w - 10, y + h - 2) } else { (x + 3, y + 1 + self.cur - top) });
        } else {
            let st = wp.theme.normal;
            g.clear(st);
            g.text(0, 0, &self.title, wp.strong());
            for r in 0..rows {
                let k = top + r;
                g.text(4, 2 + r, &line(k), if k == self.cur { st.reverse() } else { st });
                wp.hit(2 + r, 0, g.cols, HitAction::Select(k));
            }
            g.text(0, g.rows.saturating_sub(1), "Select: Enter; a number or letter chooses at once; Cancel leaves", st);
            g.cursor = Some((4, 2 + self.cur - top));
        }
    }
}

fn pct_of(c: Rgb3) -> (u8, u8, u8) {
    crate::pcolor::from_rgb((c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32)
}

fn rgb_of(r: u8, g: u8, b: u8) -> Rgb3 {
    let v = crate::pcolor::rgb(r, g, b);
    ((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// A colour: one of the eleven of Print Color, or a mixture of red,
/// green and blue in percent.  `None` is the colour that goes without
/// saying (black; for a background, white) — `dflt` names it.
pub fn color_screen(title: &str, dflt: &'static str, cur: Option<Rgb3>, done: Done<Option<Rgb3>>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let (s1, s2, s3, s4) = (st.clone(), st.clone(), st.clone(), st.clone());
    // (the first: no colour of its own, the standard one)
    let mut names: Vec<String> = vec![format!("Default ({dflt})")];
    names.extend(crate::pcolor::COLORS.iter().map(|c| c.0.to_string()));
    let title2 = title.to_string();
    let items = vec![
        Item {
            key: '1',
            labels: vec!["~Color"],
            value: Rc::new(move |_| vec![s1.borrow().map_or(dflt.to_string(), |c| color_name(Some(c)))]),
            edit: Edit::Sub(Rc::new(move |_| {
                let s = s2.clone();
                let cur = s.borrow().map_or(0, |c| crate::pcolor::COLORS.iter().position(|k| (k.1, k.2, k.3) == pct_of(c)).map_or(0, |k| k + 1));
                list_screen(&title2, names.clone(), cur, Rc::new(move |_, k| *s.borrow_mut() = if k == 0 { None } else { crate::pcolor::COLORS.get(k - 1).map(|c| rgb_of(c.1, c.2, c.3)) }))
            })),
        },
        Item {
            key: '2',
            labels: vec!["~Mixture      Red", "              Green", "              Blue"],
            value: Rc::new(move |_| {
                let (r, g, b) = pct_of(s3.borrow().unwrap_or(if dflt == "White" { (255, 255, 255) } else { (0, 0, 0) }));
                vec![format!("{r}%"), format!("{g}%"), format!("{b}%")]
            }),
            edit: Edit::Fields(Rc::new(move |_, v| {
                let p = |s: &str| s.trim().trim_end_matches('%').trim().parse::<u32>().map_or(0, |x| x.min(100) as u8);
                if v.len() == 3 {
                    *s4.borrow_mut() = Some(rgb_of(p(&v[0]), p(&v[1]), p(&v[2])));
                }
            })),
        },
    ];
    picker(title, st, items, done)
}

/// The names of all line styles: the nine built in, then the document's.
pub fn pen_names(wp: &Wp) -> Vec<String> {
    let defs = &wp.ed_ref().doc.line_defs;
    (0..PEN_NAMES.len() as u8).chain((0..defs.len().min(200) as u8).map(|k| USER + k)).map(|s| style_name(defs, s)).collect()
}

fn pen_at(k: usize) -> u8 {
    if k < PEN_NAMES.len() { k as u8 } else { USER + (k - PEN_NAMES.len()) as u8 }
}

fn pen_index(style: u8) -> usize {
    if style >= USER { PEN_NAMES.len() + (style - USER) as usize } else { (style as usize).min(PEN_NAMES.len() - 1) }
}

/// A line: 1 its style (the nine built in and the document's own),
/// 2 its colour.
pub fn pen_screen(_wp: &Wp, title: &str, cur: Pen, done: Done<Pen>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let (s1, s2, s3, s4) = (st.clone(), st.clone(), st.clone(), st.clone());
    let items = vec![
        Item {
            key: '1',
            labels: vec!["Line ~Style"],
            value: Rc::new(move |wp| vec![style_name(&wp.ed_ref().doc.line_defs, s1.borrow().style)]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let s = s2.clone();
                let cur = pen_index(s.borrow().style);
                list_screen("Line Styles", pen_names(wp), cur, Rc::new(move |_, k| s.borrow_mut().style = pen_at(k)))
            })),
        },
        Item {
            key: '2',
            labels: vec!["~Color"],
            value: Rc::new(move |_| vec![color_name(s3.borrow().color)]),
            edit: Edit::Sub(Rc::new(move |_| {
                let s = s4.clone();
                let cur = s.borrow().color;
                color_screen("Line Color", "Black", cur, Rc::new(move |_, c| s.borrow_mut().color = c))
            })),
        },
    ];
    picker(title, st, items, done)
}

const FILL_KINDS: [&str; 11] = ["None", "Shading", "Horizontal Lines", "Vertical Lines", "Diagonal Lines 1", "Diagonal Lines 2", "Crosshatch", "Dots", "Linear Gradient", "Radial Gradient", "Rectangular Gradient"];

fn fill_kind_index(f: &Fill) -> usize {
    match f.kind {
        FillKind::None => 0,
        FillKind::Shade => 1,
        FillKind::Pattern(k) => 2 + (k as usize).min(5),
        FillKind::Linear => 8,
        FillKind::Radial => 9,
        FillKind::Rect => 10,
    }
}

fn fill_kind_at(k: usize) -> FillKind {
    match k {
        0 => FillKind::None,
        1 => FillKind::Shade,
        2..=7 => FillKind::Pattern(k as u8 - 2),
        8 => FillKind::Linear,
        9 => FillKind::Radial,
        _ => FillKind::Rect,
    }
}

/// A fill: 1 its style (none, shading, the patterns, the gradients),
/// 2 the percentage of a shading, 3 the foreground colour (of a
/// gradient: where it starts), 4 the background colour (where it ends),
/// 5 the angle of a linear gradient.
pub fn fill_screen(_wp: &Wp, title: &str, cur: Fill, done: Done<Fill>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let s = || st.clone();
    let (s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11) = (s(), s(), s(), s(), s(), s(), s(), s(), s(), s(), s());
    let items = vec![
        Item {
            key: '1',
            labels: vec!["Fill ~Style"],
            value: Rc::new(move |wp| vec![fill_style_name(&wp.ed_ref().doc, &s1.borrow()).unwrap_or(FILL_KINDS[fill_kind_index(&s1.borrow())].to_string())]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let s = s2.clone();
                // the kinds of fill, then the fill styles of the document
                let named: Vec<(String, Fill)> = wp.ed_ref().doc.fill_defs.clone();
                let cur = named.iter().position(|x| x.1 == *s.borrow()).map_or(fill_kind_index(&s.borrow()), |k| FILL_KINDS.len() + k);
                list_screen("Fill Styles", FILL_KINDS.iter().map(|n| n.to_string()).chain(named.iter().map(|x| x.0.clone())).collect(), cur, Rc::new(move |_, k| {
                    let mut f = s.borrow_mut();
                    if let Some(x) = k.checked_sub(FILL_KINDS.len()).and_then(|k| named.get(k)) {
                        *f = x.1;
                        return;
                    }
                    f.kind = fill_kind_at(k);
                    if f.kind == FillKind::Shade && f.pct == 0 {
                        f.pct = 10;
                    }
                    if matches!(f.kind, FillKind::Linear | FillKind::Radial | FillKind::Rect) {
                        f.pct = 100;
                    }
                }))
            })),
        },
        Item {
            key: '2',
            labels: vec!["Shading ~Percent"],
            value: Rc::new(move |_| vec![format!("{}%", s3.borrow().pct)]),
            edit: Edit::Fields(Rc::new(move |_, v| {
                if let Some(n) = v.first().and_then(|t| t.trim().trim_end_matches('%').trim().parse::<u32>().ok()) {
                    let mut f = s4.borrow_mut();
                    f.pct = n.min(100) as u8;
                    if f.kind == FillKind::None && n > 0 {
                        f.kind = FillKind::Shade;
                    }
                }
            })),
        },
        Item {
            key: '3',
            labels: vec!["~Foreground Color (Start)"],
            value: Rc::new(move |_| vec![color_name(s5.borrow().fg)]),
            edit: Edit::Sub(Rc::new(move |_| {
                let s = s6.clone();
                let cur = s.borrow().fg;
                color_screen("Foreground Color", "Black", cur, Rc::new(move |_, c| s.borrow_mut().fg = c))
            })),
        },
        Item {
            key: '4',
            labels: vec!["~Background Color (End)"],
            value: Rc::new(move |_| vec![s7.borrow().bg.map_or("White".into(), |c| color_name(Some(c)))]),
            edit: Edit::Sub(Rc::new(move |_| {
                let s = s8.clone();
                let cur = s.borrow().bg;
                color_screen("Background Color", "White", cur, Rc::new(move |_, c| s.borrow_mut().bg = c))
            })),
        },
        Item {
            key: '5',
            labels: vec!["Gradient ~Angle"],
            value: Rc::new(move |_| vec![format!("{}\u{b0}", s9.borrow().angle)]),
            edit: Edit::Fields(Rc::new(move |_, v| {
                if let Some(n) = v.first().and_then(|t| t.trim().trim_end_matches('\u{b0}').trim().parse::<i32>().ok()) {
                    s10.borrow_mut().angle = n.rem_euclid(360) as i16;
                }
            })),
        },
        Item {
            key: 'N',
            labels: vec!["Fill Styles of the Docume~nt"],
            value: Rc::new(|wp| vec![match wp.ed_ref().doc.fill_defs.len() {
                0 => String::new(),
                n => n.to_string(),
            }]),
            edit: Edit::Sub(Rc::new(move |_| named_screen("Fill Styles of the Document", s11.clone(), |d| d.fill_defs.iter().map(|x| x.0.clone()).collect(), set_fill_def, |d, k| drop(d.fill_defs.remove(k))))),
        },
    ];
    picker(title, st, items, done)
}

const SIDE_LABELS: [&str; 4] = ["~Left Line", "~Right Line", "~Top Line", "~Bottom Line"];
const SHADOWS: [&str; 5] = ["None", "Lower Right", "Lower Left", "Upper Right", "Upper Left"];

fn four_values(v: [i32; 4]) -> Vec<String> {
    v.iter().map(|x| fmt_inches(*x)).collect()
}

fn four_parsed(old: [i32; 4], v: &[String]) -> [i32; 4] {
    let mut out = old;
    for (k, s) in v.iter().take(4).enumerate() {
        if let Some(x) = parse_measure(s) {
            out[k] = x.clamp(0, 6000);
        }
    }
    out
}

/// The lines of a border: 1 all four at once, 2–5 each side.
fn sides_screen(cur: Deco, done: Done<Deco>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let (a1, a2) = (st.clone(), st.clone());
    let mut items = vec![Item {
        key: '1',
        labels: vec!["Select ~All"],
        value: Rc::new(move |wp| vec![a1.borrow().uniform().map_or("(not the same)".into(), |p| pen_name(&wp.ed_ref().doc, p))]),
        edit: Edit::Sub(Rc::new(move |wp| {
            let s = a2.clone();
            let cur = s.borrow().uniform().unwrap_or_default();
            pen_screen(wp, "All Lines", cur, Rc::new(move |_, p| s.borrow_mut().sides = [p; 4]))
        })),
    }];
    for k in 0..4 {
        let (s1, s2) = (st.clone(), st.clone());
        items.push(Item {
            key: char::from_digit(k as u32 + 2, 10).unwrap(),
            labels: vec![SIDE_LABELS[k]],
            value: Rc::new(move |wp| vec![pen_name(&wp.ed_ref().doc, s1.borrow().sides[k])]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let s = s2.clone();
                let cur = s.borrow().sides[k];
                pen_screen(wp, &SIDE_LABELS[k].replace('~', ""), cur, Rc::new(move |_, p| s.borrow_mut().sides[k] = p))
            })),
        });
    }
    picker("Border Line Styles", st, items, done)
}

/// Customize a border: 1 start from one of the border styles, 2 the
/// lines (all, or each side its own), 3 one colour for all lines, 4 the
/// spacing outside and inside, 5 the shadow, 6 the corners, 7 the fill.
pub fn deco_screen(_wp: &Wp, title: &str, cur: Deco, done: Done<Deco>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let s = || st.clone();
    let mut items: Vec<Item> = vec![];
    let (a, b) = (s(), s());
    items.push(Item {
        key: '1',
        labels: vec!["~Based on Border Style"],
        value: Rc::new(move |wp| vec![border_style_name(&wp.ed_ref().doc, &a.borrow()).unwrap_or("(customized)".into())]),
        edit: Edit::Sub(Rc::new(move |wp| border_style_list(wp, b.clone()))),
    });
    let a = s();
    items.push(Item {
        key: 'N',
        labels: vec!["Border Styles of the Docume~nt"],
        value: Rc::new(|wp| vec![match wp.ed_ref().doc.deco_defs.len() {
            0 => String::new(),
            n => n.to_string(),
        }]),
        edit: Edit::Sub(Rc::new(move |_| border_named_screen("Border Styles of the Document", a.clone()))),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: '2',
        labels: vec!["~Lines"],
        value: Rc::new(move |wp| {
            let d = a.borrow();
            vec![d.uniform().map_or_else(|| ["L", "R", "T", "B"].iter().zip(d.sides).map(|(n, p)| format!("{n} {}", style_name(&wp.ed_ref().doc.line_defs, p.style))).collect::<Vec<_>>().join(", "), |p| pen_name(&wp.ed_ref().doc, p))]
        }),
        edit: Edit::Sub(Rc::new(move |_| {
            let s = b.clone();
            let cur = *s.borrow();
            sides_screen(cur, Rc::new(move |_, d| s.borrow_mut().sides = d.sides))
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: '3',
        labels: vec!["C~olor of All Lines"],
        value: Rc::new(move |_| {
            let d = a.borrow();
            vec![if d.sides.iter().all(|p| p.color == d.sides[0].color) { color_name(d.sides[0].color) } else { "(each line its own)".into() }]
        }),
        edit: Edit::Sub(Rc::new(move |_| {
            let s = b.clone();
            let cur = s.borrow().sides[0].color;
            color_screen("Border Line Color", "Black", cur, Rc::new(move |_, c| s.borrow_mut().sides.iter_mut().for_each(|p| p.color = c)))
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: '4',
        labels: vec!["~Spacing Outside   Left", "                  Right", "                  Top", "                  Bottom"],
        value: Rc::new(move |_| four_values(a.borrow().outside)),
        edit: Edit::Fields(Rc::new(move |_, v| {
            let old = b.borrow().outside;
            b.borrow_mut().outside = four_parsed(old, &v);
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: 'I',
        labels: vec!["Spacing ~Inside    Left", "                  Right", "                  Top", "                  Bottom"],
        value: Rc::new(move |_| four_values(a.borrow().inside)),
        edit: Edit::Fields(Rc::new(move |_, v| {
            let old = b.borrow().inside;
            b.borrow_mut().inside = four_parsed(old, &v);
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: '5',
        labels: vec!["S~hadow"],
        value: Rc::new(move |_| vec![SHADOWS[(a.borrow().shadow.dir as usize).min(4)].to_string()]),
        edit: Edit::Sub(Rc::new(move |_| {
            let s = b.clone();
            let cur = s.borrow().shadow.dir as usize;
            list_screen("Shadow", SHADOWS.iter().map(|n| n.to_string()).collect(), cur, Rc::new(move |_, k| {
                let mut d = s.borrow_mut();
                d.shadow.dir = k as u8;
                if k > 0 && d.shadow.width <= 0 {
                    d.shadow.width = 100;
                }
            }))
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: 'W',
        labels: vec!["Shadow ~Width"],
        value: Rc::new(move |_| vec![fmt_inches(a.borrow().shadow.width)]),
        edit: Edit::Fields(Rc::new(move |_, v| {
            if let Some(x) = v.first().and_then(|t| parse_measure(t)) {
                b.borrow_mut().shadow.width = x.clamp(0, 2400);
            }
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: 'D',
        labels: vec!["Sha~dow Color"],
        value: Rc::new(move |_| vec![color_name(a.borrow().shadow.color)]),
        edit: Edit::Sub(Rc::new(move |_| {
            let s = b.clone();
            let cur = s.borrow().shadow.color;
            color_screen("Shadow Color", "Black", cur, Rc::new(move |_, c| s.borrow_mut().shadow.color = c))
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: '6',
        labels: vec!["~Corners: Radius"],
        value: Rc::new(move |_| vec![if a.borrow().radius > 0 { fmt_inches(a.borrow().radius) } else { "Square".into() }]),
        edit: Edit::Fields(Rc::new(move |_, v| {
            let t = v.first().map(|t| t.trim().to_ascii_lowercase()).unwrap_or_default();
            if t.starts_with('s') {
                b.borrow_mut().radius = 0;
            } else if t.starts_with('r') {
                b.borrow_mut().radius = 200;
            } else if let Some(x) = parse_measure(&t) {
                b.borrow_mut().radius = x.clamp(0, 6000);
            }
        })),
    });
    let (a, b) = (s(), s());
    items.push(Item {
        key: '7',
        labels: vec!["~Fill"],
        value: Rc::new(move |_| vec![fill_name(a.borrow().fill)]),
        edit: Edit::Sub(Rc::new(move |wp| {
            let s = b.clone();
            let cur = s.borrow().fill;
            fill_screen(wp, "Fill Style", cur, Rc::new(move |_, f| s.borrow_mut().fill = f))
        })),
    });
    picker(title, st, items, done)
}

/// Border/Fill of something (a table): 1 Border Style (the list),
/// 2 Fill Style, 3 Customize — the numbers of 6.x.
pub fn border_fill_screen(_wp: &Wp, title: &str, cur: Deco, done: Done<Deco>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let s = || st.clone();
    let (s1, s2, s3, s4, s5, s6) = (s(), s(), s(), s(), s(), s());
    let items = vec![
        Item {
            key: '1',
            labels: vec!["~Border Style"],
            value: Rc::new(move |wp| vec![border_style_name(&wp.ed_ref().doc, &s1.borrow()).or_else(|| preset_name(&s1.borrow()).map(|n| n.to_string())).unwrap_or("(customized)".into())]),
            edit: Edit::Sub(Rc::new(move |wp| border_style_list(wp, s2.clone()))),
        },
        Item {
            key: '2',
            labels: vec!["~Fill Style"],
            value: Rc::new(move |_| vec![fill_name(s3.borrow().fill)]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let s = s4.clone();
                let cur = s.borrow().fill;
                fill_screen(wp, "Fill Style", cur, Rc::new(move |_, f| s.borrow_mut().fill = f))
            })),
        },
        Item {
            key: '3',
            labels: vec!["~Customize"],
            value: Rc::new(move |_| vec![if preset_name(&s5.borrow()).is_some() { String::new() } else { deco_text(&s5.borrow()) }]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let s = s6.clone();
                let cur = *s.borrow();
                deco_screen(wp, "Customize Border", cur, Rc::new(move |_, d| *s.borrow_mut() = d))
            })),
        },
    ];
    picker(title, st, items, done)
}

// ============================================ border and fill styles (own)

/// The list of border styles (built in, then the document's own); the
/// one chosen changes the border in `st`.
pub fn border_style_list(wp: &Wp, st: Rc<RefCell<Deco>>) -> Box<dyn Screen> {
    let doc = &wp.ed_ref().doc;
    let all = border_styles(doc);
    let cur = border_style_name(doc, &st.borrow()).and_then(|n| all.iter().position(|p| p.0 == n)).unwrap_or(1);
    list_screen("Border Styles", all.into_iter().map(|p| p.0).collect(), cur, Rc::new(move |wp, k| {
        let old = *st.borrow();
        *st.borrow_mut() = with_border_style(&wp.ed_ref().doc, old, k);
    }))
}

/// The styles of the document's own (border styles, fill styles):
/// 1 saves the value being edited under a name (an existing name is
/// replaced, and what used that style follows), 2 deletes one.  To
/// edit a style: choose it, change it, save it under its name again.
/// What a value being edited becomes once saved under a name: a border
/// uses the style now (it follows when the style changes), a fill is as
/// it was.
pub(crate) trait Named {
    fn named(self, _name: &str) -> Self;
}

impl Named for Deco {
    fn named(self, name: &str) -> Deco {
        Deco { style: Some(style_ref(name)), ..self.look() }
    }
}

impl Named for Fill {
    fn named(self, _name: &str) -> Fill {
        self
    }
}

pub(crate) fn named_screen<T: Copy + Named + 'static>(title: &str, st: Rc<RefCell<T>>, names: fn(&crate::doc::Document) -> Vec<String>, save: fn(&mut crate::doc::Document, &str, T), del: fn(&mut crate::doc::Document, usize)) -> Box<dyn Screen> {
    named_screen_with(title, st, names, save, Rc::new(move |wp: &mut Wp, k: usize| {
        wp.ed().snapshot();
        crate::border62::each_doc(wp, |d| del(d, k));
        wp.after_edit();
    }))
}

/// `named_screen` for the border styles of the document: Delete goes the
/// way of the Border Styles list of 6.2 (`border62::defs_event`): one in
/// use is refused, another is deleted after the question.
pub(crate) fn border_named_screen(title: &str, st: Rc<RefCell<Deco>>) -> Box<dyn Screen> {
    named_screen_with(title, st, |d| d.deco_defs.iter().map(|x| x.0.clone()).collect(), set_deco_def, Rc::new(|wp: &mut Wp, k: usize| {
        let Some(name) = wp.ed_ref().doc.deco_defs.get(k).map(|x| x.0.clone()) else { return };
        if crate::border62::deco_used(wp, &name) {
            wp.flash(crate::border62::STYLE_IN_USE);
            return;
        }
        wp.push(crate::screens::YesNo::new(&format!("Delete: {name}?"), false, move |wp, yes| {
            if yes {
                crate::border62::defs_event(wp, crate::linefill::DefEvent::DecoDeleted(name.clone()));
            }
            None
        }));
    }))
}

fn named_screen_with<T: Copy + Named + 'static>(title: &str, st: Rc<RefCell<T>>, names: fn(&crate::doc::Document) -> Vec<String>, save: fn(&mut crate::doc::Document, &str, T), del: Rc<dyn Fn(&mut Wp, usize)>) -> Box<dyn Screen> {
    let items = vec![
        Item {
            key: '1',
            labels: vec!["~Save under the Name"],
            value: Rc::new(|_| vec![String::new()]),
            edit: Edit::Fields(Rc::new(move |wp, v| {
                if let Some(n) = v.first().map(|t| t.trim()).filter(|t| !t.is_empty()) {
                    let val = *st.borrow();
                    wp.ed().snapshot();
                    // (in every text of the document: from inside a note
                    // the borders of the text below follow too)
                    crate::border62::each_doc(wp, |d| save(d, n, val));
                    *st.borrow_mut() = val.named(n);
                    wp.after_edit();
                }
            })),
        },
        Item {
            key: '2',
            labels: vec!["~Delete"],
            value: Rc::new(move |wp| vec![names(&wp.ed_ref().doc).join(", ")]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let del = del.clone();
                list_screen("Delete Style", names(&wp.ed_ref().doc), 0, Rc::new(move |wp, k| {
                    if k < names(&wp.ed_ref().doc).len() {
                        del(wp, k);
                    }
                }))
            })),
        },
    ];
    // (a picker: F7 goes back to the screen below, not to the document)
    picker(title, Rc::new(RefCell::new(())), items, Rc::new(|_, _| {}))
}

// ===================================================== line styles (own)

/// The patterns a line style of the document can be made of: name and
/// the lengths of line and gap in thicknesses of the line.
pub const DASH_PATTERNS: [(&str, &[i32]); 7] = [("Solid", &[]), ("Dashed", &[10, 6]), ("Dotted", &[1, 2]), ("Dash Dot", &[10, 4, 1, 4]), ("Dash Dot Dot", &[10, 4, 1, 4, 1, 4]), ("Long Dashes", &[20, 8]), ("Short Dashes", &[5, 5])];

fn pattern_for(k: usize, width: i32) -> Vec<i32> {
    DASH_PATTERNS[k.min(DASH_PATTERNS.len() - 1)].1.iter().map(|n| n * width.max(1)).collect()
}

fn pattern_text(d: &LineDef) -> String {
    if d.pattern.is_empty() {
        return "Solid".into();
    }
    match (0..DASH_PATTERNS.len()).find(|k| pattern_for(*k, d.width) == d.pattern) {
        Some(k) => DASH_PATTERNS[k].0.to_string(),
        None => d.pattern.iter().map(|x| fmt_inches(*x)).collect::<Vec<_>>().join(" "),
    }
}

/// Put a line style into the document's list: a new one (`at` None; its
/// number comes back) or in place of one.
pub fn set_line_def(wp: &mut Wp, at: Option<usize>, d: LineDef) -> usize {
    let n = wp.ed_ref().doc.line_defs.len();
    let k = at.filter(|k| *k < n).unwrap_or(n);
    // (in every text of the document: a note's editor and the text below)
    crate::border62::each_doc(wp, |doc| {
        if k < doc.line_defs.len() {
            doc.line_defs[k] = d.clone();
        } else {
            doc.line_defs.push(d.clone());
        }
    });
    wp.after_edit();
    k
}

/// Take a line style out of the document's list: lines of that style
/// become single lines, the styles behind it keep their lines (their
/// numbers move down by one: in every text of the document, its Initial
/// Codes, tables, boxes and its border and box styles alike, also from
/// inside a note).  Not a step of Undo; the earlier steps and Undelete
/// are dropped, a block kept aside and the clipboard renumbered
/// (`border62::defs_event`): nothing may bring back the old numbers.
pub fn delete_line_def(wp: &mut Wp, k: usize) {
    if k >= wp.ed_ref().doc.line_defs.len() {
        return;
    }
    crate::border62::defs_event(wp, crate::linefill::DefEvent::LineDeleted(k));
}

/// Delete line style `k` from a list (Graphics, Line Styles, Delete, both
/// interfaces): one in use is refused, as the Line Styles list of a
/// border box does (Delete dim there); another is deleted after the
/// question 6.2 asks there ("Delete: name?", No as it opens).
pub fn ask_delete_line_def(wp: &mut Wp, k: usize) {
    let Some(name) = wp.ed_ref().doc.line_defs.get(k).map(|d| d.name.clone()) else { return };
    if k >= 200 || crate::border62::line_used(wp, USER + k as u8) {
        wp.flash(crate::border62::STYLE_IN_USE);
        return;
    }
    wp.push(crate::screens::YesNo::new(&format!("Delete: {name}?"), false, move |wp, yes| {
        if yes {
            delete_line_def(wp, k);
        }
        None
    }));
}

/// Create or edit a line style of the document: 1 its name, 2 its
/// thickness, 3 its pattern (one of the list), 4 a pattern of one's own
/// (lengths of line and gap in turn).
pub fn line_def_screen(wp: &Wp, at: Option<usize>) -> Box<dyn Screen> {
    let defs = &wp.ed_ref().doc.line_defs;
    let cur = at.and_then(|k| defs.get(k).cloned()).unwrap_or_else(|| LineDef { name: format!("Line Style {}", defs.len() + 1), pattern: vec![], width: 16 });
    def_screen(cur, at)
}

/// Create Line Style for a new style named `name` (6.2: the name is
/// asked first, New Line Style Name).
pub fn line_def_screen_named(_wp: &Wp, name: String) -> Box<dyn Screen> {
    def_screen(LineDef { name, pattern: vec![], width: 16 }, None)
}

fn def_screen(cur: LineDef, at: Option<usize>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let s = || st.clone();
    let (s1, s2, s3, s4, s5, s6, s7, s8) = (s(), s(), s(), s(), s(), s(), s(), s());
    let items = vec![
        Item {
            key: '1',
            labels: vec!["Line Style ~Name"],
            value: Rc::new(move |_| vec![s1.borrow().name.clone()]),
            edit: Edit::Fields(Rc::new(move |_, v| {
                if let Some(n) = v.first().map(|t| t.trim()).filter(|t| !t.is_empty()) {
                    s2.borrow_mut().name = n.to_string();
                }
            })),
        },
        Item {
            key: '2',
            labels: vec!["~Thickness"],
            value: Rc::new(move |_| vec![crate::doc::fmt_inches_raw(s3.borrow().width)]),
            edit: Edit::Fields(Rc::new(move |_, v| {
                if let Some(x) = v.first().and_then(|t| parse_measure(t)).filter(|x| *x > 0) {
                    let mut d = s4.borrow_mut();
                    // a pattern of the list keeps its look
                    let k = (0..DASH_PATTERNS.len()).find(|k| pattern_for(*k, d.width) == d.pattern);
                    d.width = x.min(1200);
                    if let Some(k) = k {
                        d.pattern = pattern_for(k, d.width);
                    }
                }
            })),
        },
        Item {
            key: '3',
            labels: vec!["~Pattern"],
            value: Rc::new(move |_| vec![pattern_text(&s5.borrow())]),
            edit: Edit::Sub(Rc::new(move |_| {
                let s = s6.clone();
                let cur = (0..DASH_PATTERNS.len()).find(|k| pattern_for(*k, s.borrow().width) == s.borrow().pattern).unwrap_or(0);
                list_screen("Line Patterns", DASH_PATTERNS.iter().map(|p| p.0.to_string()).collect(), cur, Rc::new(move |_, k| {
                    let mut d = s.borrow_mut();
                    d.pattern = pattern_for(k, d.width);
                }))
            })),
        },
        Item {
            key: '4',
            labels: vec!["~Custom Pattern (line gap line gap ...)"],
            value: Rc::new(move |_| vec![s7.borrow().pattern.iter().map(|x| crate::doc::fmt_inches_raw(*x)).collect::<Vec<_>>().join(" ")]),
            edit: Edit::Fields(Rc::new(move |_, v| {
                let p: Vec<i32> = v.first().map(|t| t.split([' ', ',']).filter_map(parse_measure).filter(|x| *x > 0).collect()).unwrap_or_default();
                // (line and gap in pairs)
                s8.borrow_mut().pattern = if p.len() % 2 == 1 { p[..p.len() - 1].to_vec() } else { p };
            })),
        },
    ];
    let mut form = Form::new(if at.is_some() { "Edit Line Style" } else { "Create Line Style" }, items);
    form.strays_kept = true;
    Box::new(DefForm { form, st, at })
}

struct DefForm {
    form: Box<Form>,
    st: Rc<RefCell<LineDef>>,
    at: Option<usize>,
}

impl Screen for DefForm {
    fn kind(&self) -> ScreenKind {
        self.form.kind()
    }
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match self.form.input(wp, i) {
            o @ (Outcome::Close | Outcome::CloseAll) => {
                if !matches!(i, Input::Func(Func::Cancel | Func::Esc)) {
                    let d = self.st.borrow().clone();
                    // (the name of another line style: refused, as 6.2
                    // does, and the box stays to change it)
                    if wp.ed_ref().doc.line_defs.iter().enumerate().any(|(j, x)| Some(j) != self.at && x.name.trim().eq_ignore_ascii_case(d.name.trim())) {
                        wp.flash(crate::border62::NAME_TAKEN);
                        return if matches!(o, Outcome::CloseAll) { Outcome::Close } else { Outcome::Keep };
                    }
                    set_line_def(wp, self.at, d);
                }
                Outcome::Close
            }
            o => o,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g)
    }
}

/// Graphics, Line Styles: the document's own line styles — 1 Create,
/// 2 Edit, 3 Delete.
pub fn line_styles_screen(_wp: &Wp) -> Box<dyn Screen> {
    let names = |wp: &Wp| wp.ed_ref().doc.line_defs.iter().map(|d| d.name.clone()).collect::<Vec<_>>();
    let items = vec![
        Item { key: '1', labels: vec!["~Create"], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(|wp| line_def_screen(wp, None))) },
        Item {
            key: '2',
            labels: vec!["~Edit"],
            value: Rc::new(move |wp| vec![match wp.ed_ref().doc.line_defs.len() {
                0 => "(the document has none of its own)".to_string(),
                n => format!("{n}: {}", names(wp).join(", ")),
            }]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let n = names(wp);
                match n.len() {
                    0 => line_def_screen(wp, None),
                    1 => line_def_screen(wp, Some(0)),
                    _ => list_screen("Edit Line Style", n, 0, Rc::new(|wp, k| {
                        let s = line_def_screen(wp, Some(k));
                        wp.push(s);
                    })),
                }
            })),
        },
        Item {
            key: '3',
            labels: vec!["~Delete"],
            value: Rc::new(|_| vec![]),
            edit: Edit::Sub(Rc::new(move |wp| list_screen("Delete Line Style", names(wp), 0, Rc::new(ask_delete_line_def)))),
        },
    ];
    Form::new("Line Styles", items)
}

/// The Graphics menu of the 6.x bar: Line Styles.
pub fn open_line_styles(wp: &mut Wp) {
    let s = line_styles_screen(wp);
    wp.push(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }
    fn enter(wp: &mut Wp) {
        wp.input(Input::Func(Func::Enter));
    }
    fn shown(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(80).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }
    fn cell<T: Copy + 'static>() -> (Rc<RefCell<Option<T>>>, Done<T>) {
        let got = Rc::new(RefCell::new(None));
        let g = got.clone();
        (got, Rc::new(move |_, v| *g.borrow_mut() = Some(v)))
    }

    #[test]
    fn the_list_box_of_6_2_has_a_focus() {
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        let (got, done) = cell::<usize>();
        wp.push(list_screen("Pick", vec!["One".into(), "Two".into(), "Three".into()], 0, done));
        // Down in the list, Tab to Select (in reverse), Enter takes the row
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Tab));
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let t = shown(&wp);
        let (row, l) = t.lines().enumerate().find(|(_, l)| l.contains(" Select ")).unwrap();
        assert_eq!(g.cells[row * 80 + l[..l.find(" Select ").unwrap()].chars().count() + 1].bg, crate::dlg::SEL.bg);
        // (the arrows on the button go back to the list)
        wp.input(Input::Func(Func::Up));
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::MarRel));
        enter(&mut wp);
        assert_eq!(*got.borrow(), Some(2));
        // a number still chooses at once
        let (got, done) = cell::<usize>();
        wp.push(list_screen("Pick", vec!["One".into(), "Two".into()], 0, done));
        keys(&mut wp, "2");
        assert_eq!(*got.borrow(), Some(1));
        crate::dlg::set(false);
    }

    #[test]
    fn linefill_pen_screen_in_both_interfaces() {
        for box62 in [false, true] {
            crate::dlg::set(box62);
            let mut wp = Wp::new(80, 25);
            wp.ed().doc.line_defs.push(LineDef { name: "Rail".into(), pattern: vec![], width: 30 });
            let (got, done) = cell::<Pen>();
            let s = pen_screen(&wp, "Line", Pen::default(), done);
            wp.push(s);
            let t = shown(&wp);
            assert!(t.contains("Line Style") && t.contains("Single") && t.contains("Color") && t.contains("Black"), "{t}");
            // 1 Line Style: the list has the built in ones and the document's own
            keys(&mut wp, "1");
            let t = shown(&wp);
            assert!(t.contains("8. Thin Thick") && t.contains("A. Rail"), "{t}");
            keys(&mut wp, "a");
            // 2 Colour: 1 the list, the standard colour first, Red is its fourth entry
            keys(&mut wp, "21");
            let t = shown(&wp);
            assert!(t.contains("1. Default (Black)") && t.contains("2. Black"), "{t}");
            keys(&mut wp, "4");
            enter(&mut wp);
            assert!(shown(&wp).contains("Rail"), "{}", shown(&wp));
            assert_eq!(*got.borrow(), None);
            enter(&mut wp);
            crate::dlg::set(false);
            assert!(!wp.has_screens());
            assert_eq!(*got.borrow(), Some(Pen { style: USER, color: Some((171, 0, 0)) }));
            // Cancel hands nothing on
            let (got, done) = cell::<Pen>();
            let s = pen_screen(&wp, "Line", Pen::default(), done);
            wp.push(s);
            keys(&mut wp, "13");
            wp.input(Input::Func(Func::Cancel));
            assert!(!wp.has_screens());
            assert_eq!(*got.borrow(), None);
        }
    }

    #[test]
    fn linefill_fill_screen_makes_shades_patterns_and_gradients() {
        let mut wp = Wp::new(80, 25);
        let (got, done) = cell::<Fill>();
        let s = fill_screen(&wp, "Fill Style", Fill::default(), done);
        wp.push(s);
        // 2 Shading Percent 20
        keys(&mut wp, "220");
        enter(&mut wp);
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        assert_eq!(*got.borrow(), Some(Fill::gray(20)));
        // a linear gradient from blue to white at 45 degrees
        let s = fill_screen(&wp, "Fill Style", Fill::default(), got_into(&got));
        wp.push(s);
        keys(&mut wp, "19");
        keys(&mut wp, "316");
        enter(&mut wp);
        keys(&mut wp, "545");
        enter(&mut wp);
        let t = shown(&wp);
        assert!(t.contains("Linear Gradient") && t.contains("Blue") && t.contains("45\u{b0}"), "{t}");
        enter(&mut wp);
        assert_eq!(*got.borrow(), Some(Fill { kind: FillKind::Linear, pct: 100, fg: Some((0, 0, 171)), bg: None, angle: 45 }));
        // a pattern: 1, 7 Crosshatch
        let s = fill_screen(&wp, "Fill Style", Fill::default(), got_into(&got));
        wp.push(s);
        keys(&mut wp, "17");
        enter(&mut wp);
        assert_eq!(got.borrow().map(|f| f.kind), Some(FillKind::Pattern(4)));
    }

    fn got_into<T: Copy + 'static>(got: &Rc<RefCell<Option<T>>>) -> Done<T> {
        let g = got.clone();
        Rc::new(move |_, v| *g.borrow_mut() = Some(v))
    }

    #[test]
    fn linefill_customize_sides_spacing_corners_shadow_fill() {
        for box62 in [false, true] {
            crate::dlg::set(box62);
            let mut wp = Wp::new(80, 25);
            let (got, done) = cell::<Deco>();
            let s = deco_screen(&wp, "Customize Border", Deco::plain(SINGLE, 0), done);
            wp.push(s);
            let t = shown(&wp);
            for label in ["Based on Border Style", "Lines", "Spacing Outside", "Spacing Inside", "Shadow", "Corners", "Fill"] {
                assert!(t.contains(label), "{label}: {t}");
            }
            // 2 Lines: 4 Top Line, 1 style 6 Thick; 3 Right Line: none
            keys(&mut wp, "2416");
            enter(&mut wp);
            keys(&mut wp, "311");
            enter(&mut wp);
            enter(&mut wp);
            // 5 Shadow: 3 Lower Left; W width 0.1
            keys(&mut wp, "53");
            keys(&mut wp, "w0.1");
            enter(&mut wp);
            // 6 Corners 0.25"
            keys(&mut wp, "60.25");
            enter(&mut wp);
            // I spacing inside: left 0.1
            keys(&mut wp, "i0.1");
            (0..4).for_each(|_| enter(&mut wp));
            // 7 Fill: 2 percent 10
            keys(&mut wp, "7210");
            enter(&mut wp);
            enter(&mut wp);
            let t = shown(&wp);
            assert!(t.contains("L Single, R None, T Thick, B Single") && t.contains("Lower Left") && t.contains("10%"), "{t}");
            enter(&mut wp);
            crate::dlg::set(false);
            assert!(!wp.has_screens());
            let d = got.borrow().unwrap();
            assert_eq!(d.sides, [Pen::of(SINGLE), Pen::OFF, Pen::of(THICK), Pen::of(SINGLE)]);
            assert_eq!((d.shadow, d.radius, d.inside, d.fill), (Shadow { dir: 2, width: 120, color: None }, 300, [120, 0, 0, 0], Fill::gray(10)));
            // 1 Based on Border Style: C is the twelfth, Rounded
            let s = deco_screen(&wp, "Customize Border", d, got_into(&got));
            wp.push(s);
            keys(&mut wp, "1c");
            enter(&mut wp);
            let d2 = got.borrow().unwrap();
            assert_eq!((d2.uniform(), d2.radius, d2.shadow.dir, d2.fill, d2.inside), (Some(Pen::of(SINGLE)), 200, 0, Fill::gray(10), [120, 0, 0, 0]));
        }
    }

    #[test]
    fn linefill_line_styles_of_the_document() {
        let mut wp = Wp::new(80, 25);
        let s = line_styles_screen(&wp);
        wp.push(s);
        // 1 Create: 1 name, 2 thickness, 3 pattern: 4 Dash Dot
        keys(&mut wp, "11Rail");
        enter(&mut wp);
        keys(&mut wp, "20.02");
        enter(&mut wp);
        // one inch mark
        assert!(shown(&wp).contains("0.02\"") && !shown(&wp).contains("0.02\"\""), "{}", shown(&wp));
        keys(&mut wp, "34");
        enter(&mut wp);
        assert_eq!(wp.ed_ref().doc.line_defs, [LineDef { name: "Rail".into(), pattern: vec![240, 96, 24, 96], width: 24 }]);
        // 1 Create a second one with a pattern of its own
        keys(&mut wp, "140.1 0.05");
        enter(&mut wp);
        enter(&mut wp);
        assert_eq!(wp.ed_ref().doc.line_defs[1], LineDef { name: "Line Style 2".into(), pattern: vec![120, 60], width: 16 });
        assert!(shown(&wp).contains("2: Rail, Line Style 2"), "{}", shown(&wp));
        // lines that use them: a style in use is not deleted (as in the
        // list of a border box; review 5B, 5)
        use crate::doc::{Code, El};
        let line = |style: u8| El::Code(Code::GLine(crate::gfx::GLine { pen: Pen::of(style), ..crate::gfx::GLine::new(false, 0) }));
        wp.ed().doc.els = vec![line(USER), line(USER + 1), line(DASHED)];
        keys(&mut wp, "31");
        assert_eq!(wp.message.as_deref(), Some(crate::border62::STYLE_IN_USE));
        assert_eq!(wp.ed_ref().doc.line_defs.len(), 2);
        // one not in use: asked first; deleting it moves the second
        wp.ed().doc.els = vec![line(USER + 1), line(DASHED)];
        keys(&mut wp, "31");
        assert!(shown(&wp).contains("Delete: Rail?"), "{}", shown(&wp));
        keys(&mut wp, "n");
        assert_eq!(wp.ed_ref().doc.line_defs.len(), 2);
        keys(&mut wp, "31y");
        let styles: Vec<u8> = wp.ed_ref().doc.els.iter().filter_map(|e| match e {
            El::Code(Code::GLine(l)) => Some(l.pen.style),
            _ => None,
        }).collect();
        assert_eq!(styles, [USER, DASHED]);
        assert_eq!(wp.ed_ref().doc.line_defs.len(), 1);
        // undo brings the style and the lines back
        wp.input(Input::Func(Func::Exit));
    }
}
