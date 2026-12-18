//! The screens for what 6.x adds to graphics boxes (gbox.rs): text flow,
//! attachment and position, size, border and fill, caption options,
//! content options, the picture's brightness, contrast and fill, and the
//! box styles (choose, create, edit, delete).
//!
//! They are forms (menus.rs): full screens in the 5.1 interface, boxes
//! over the document in the 6.2 one.  Each takes the box as it is and a
//! `Done<GBox>`: it is called once, with the changed box, when the screen
//! is left with F7 or Enter (not with Cancel or Esc).  The 5.1 Definition
//! screen (gfxui.rs) opens them from its extra letters; the 6.2 box
//! editor calls the same functions.
#![allow(dead_code)]

use crate::doc::*;
use crate::gbox::*;
use crate::gfx::*;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::linefill::{Deco, Done};
use crate::menus::{Edit, Form, Item};
use crate::ui::{Outcome, Screen, ScreenKind, Wp};
use std::cell::RefCell;
use std::rc::Rc;

type Cell<T> = Rc<RefCell<T>>;

/// A form over a value: the items change the shared value, leaving the
/// form with F7 or Enter hands the value on.
struct Picker<T: Clone + 'static> {
    form: Box<Form>,
    st: Cell<T>,
    done: Done<T>,
}

impl<T: Clone + 'static> Screen for Picker<T> {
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
                    let v = self.st.borrow().clone();
                    (self.done)(wp, v);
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

fn picker<T: Clone + 'static>(title: &str, st: Cell<T>, items: Vec<Item>, done: Done<T>) -> Box<dyn Screen> {
    // (a long label moves the values to the right of it)
    let long = items.iter().flat_map(|it| it.labels.iter()).map(|l| crate::dlg::width(l)).max().unwrap_or(0);
    let mut form = Form::new(title, items);
    form.value_col = (9 + long + 2).clamp(36, 56);
    // (5.1 has no such screens: a key that is no choice changes nothing)
    form.strays_kept = true;
    Box::new(Picker { form, st, done })
}

fn choice<T: 'static>(key: char, label: &'static str, names: Vec<&'static str>, st: &Cell<T>, get: impl Fn(&T) -> usize + 'static, set: impl Fn(&mut T, usize) + 'static) -> Item {
    let (a, b) = (st.clone(), st.clone());
    let shown = names.clone();
    Item {
        key,
        labels: vec![label],
        value: Rc::new(move |_| vec![shown.get(get(&a.borrow())).copied().unwrap_or("").to_string()]),
        edit: Edit::Choice(names, Rc::new(move |_, k| set(&mut b.borrow_mut(), k))),
    }
}

fn field<T: 'static>(key: char, label: &'static str, st: &Cell<T>, get: impl Fn(&T) -> String + 'static, set: impl Fn(&mut T, &str) + 'static) -> Item {
    let (a, b) = (st.clone(), st.clone());
    Item {
        key,
        labels: vec![label],
        value: Rc::new(move |_| vec![get(&a.borrow())]),
        edit: Edit::Fields(Rc::new(move |_, v| {
            if let Some(t) = v.first() {
                set(&mut b.borrow_mut(), t.trim());
            }
        })),
    }
}

fn yesno<T: 'static>(key: char, label: &'static str, st: &Cell<T>, get: impl Fn(&T) -> bool + 'static, set: impl Fn(&mut T, bool) + 'static) -> Item {
    let (a, b) = (st.clone(), st.clone());
    Item { key, labels: vec![label], value: Rc::new(move |_| vec![if get(&a.borrow()) { "Yes".into() } else { "No".into() }]), edit: Edit::YesNo(Rc::new(move |_, y| set(&mut b.borrow_mut(), y))) }
}

fn measure(s: &str, old: i32) -> i32 {
    parse_measure(s).unwrap_or(old)
}

/// The page the cursor is on.
pub fn cur_page(wp: &Wp) -> u32 {
    let e = wp.ed_ref();
    e.layout.lines.get(e.layout.line_of(e.cursor)).map_or(1, |l| l.page.max(1))
}

// ------------------------------------------------------------ text flow

/// Text Flow Around Box: 1 where the text goes, 2 along the outline of
/// the picture.
pub fn flow_screen(_wp: &Wp, b: &GBox, done: Done<GBox>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(b.clone()));
    let items = vec![
        choice('1', "~Text Flows", Flow::NAMES.to_vec(), &st, |b: &GBox| b.flow().idx(), |b, k| b.set_flow(Flow::from_idx(k))),
        yesno('2', "~Contour Text Flow", &st, |b: &GBox| b.x.contour, |b, y| b.x.contour = y),
    ];
    picker("Text Flow Around Box", st, items, done)
}

// ------------------------------------------------------------ attach, position

const HNAMES: [&str; 5] = ["Set Position", "Left", "Right", "Center", "Full"];
const VNAMES: [&str; 6] = ["Set Position", "Top", "Bottom", "Center", "Full Page", "Baseline"];

fn hidx(b: &GBox) -> usize {
    match b.hpos {
        HPos::Set(_) => 0,
        HPos::Left => 1,
        HPos::Right => 2,
        HPos::Center => 3,
        HPos::Full => 4,
    }
}

fn vidx(b: &GBox) -> usize {
    match b.vpos {
        VPos::Set(_) => 0,
        VPos::Top => 1,
        VPos::Bottom => 2,
        VPos::Center => 3,
        VPos::Full => 4,
        VPos::Baseline => 5,
    }
}

/// Set the horizontal position by its number in `HNAMES`, as far as
/// what the box is attached to allows it.
pub fn set_hpos(b: &mut GBox, k: usize) {
    if b.anchor == Anchor::Char {
        return;
    }
    let set = HPos::Set(if let HPos::Set(v) = b.hpos { v } else { 1200 });
    b.hpos = if b.x.fixed || (k == 0 && b.anchor == Anchor::Page) { set } else { [HPos::Left, HPos::Left, HPos::Right, HPos::Center, HPos::Full][k.min(4)] };
}

/// Set the vertical position by its number in `VNAMES`, as far as what
/// the box is attached to allows it.
pub fn set_vpos(b: &mut GBox, k: usize) {
    let set = VPos::Set(if let VPos::Set(v) = b.vpos { v } else { 0 });
    b.vpos = match (b.anchor, k) {
        (Anchor::Para, _) => set,
        (Anchor::Page, _) if b.x.fixed => set,
        (Anchor::Page, 0) => set,
        (Anchor::Page, 5) => VPos::Top,
        (Anchor::Page, k) => [VPos::Top, VPos::Top, VPos::Bottom, VPos::Center, VPos::Full][k.min(4)],
        (Anchor::Char, 0 | 4) => VPos::Baseline,
        (Anchor::Char, k) => [VPos::Top, VPos::Top, VPos::Bottom, VPos::Center, VPos::Baseline, VPos::Baseline][k.min(5)],
    };
}

/// Attach To and Edit Position: 1 what the box is attached to, 2 and 3
/// the horizontal position (a named one and how far from it, or a set
/// distance from the left edge of the page), 4 and 5 the vertical one,
/// 6 between the margins or the edges of the column, 7 the page a fixed
/// box stays on.
pub fn position_screen(wp: &Wp, b: &GBox, done: Done<GBox>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(b.clone()));
    let page = cur_page(wp);
    let items = vec![
        choice('1', "~Attach To", Attach::NAMES.to_vec(), &st, |b: &GBox| Attach::ALL.iter().position(|a| *a == b.attach()).unwrap_or(1), move |b, k| b.set_attach(Attach::ALL[k.min(3)], page)),
        choice('2', "~Horizontal Position", HNAMES.to_vec(), &st, hidx, set_hpos),
        field(
            '3',
            "  ~Distance / Offset",
            &st,
            |b: &GBox| match b.hpos {
                HPos::Set(v) => fmt_inches(v),
                HPos::Full => String::new(),
                _ => fmt_inches(b.x.hoff),
            },
            |b, s| match b.hpos {
                HPos::Set(v) => b.hpos = HPos::Set(measure(s, v)),
                HPos::Full => {}
                _ => b.x.hoff = measure(s, b.x.hoff),
            },
        ),
        choice('4', "~Vertical Position", VNAMES.to_vec(), &st, vidx, set_vpos),
        field(
            '5',
            "  Distance / ~Offset",
            &st,
            |b: &GBox| match b.vpos {
                VPos::Set(v) => fmt_inches(v),
                VPos::Top | VPos::Center | VPos::Bottom if b.anchor == Anchor::Page => fmt_inches(b.x.voff),
                _ => String::new(),
            },
            |b, s| match b.vpos {
                VPos::Set(v) => b.vpos = VPos::Set(measure(s, v)),
                VPos::Top | VPos::Center | VPos::Bottom if b.anchor == Anchor::Page => b.x.voff = measure(s, b.x.voff),
                _ => {}
            },
        ),
        choice('6', "Position ~Between", vec!["Margins", "Columns"], &st, |b: &GBox| b.x.hcol as usize, |b, k| b.x.hcol = k == 1),
        field(
            '7',
            "~Page of a Fixed Box",
            &st,
            |b: &GBox| if b.x.fixed { if b.x.fixed_page > 0 { b.x.fixed_page.to_string() } else { "(where its code is)".into() } } else { String::new() },
            |b, s| {
                if b.x.fixed {
                    b.x.fixed_page = s.parse().unwrap_or(b.x.fixed_page);
                }
            },
        ),
    ];
    picker("Attach To and Position", st, items, done)
}

// ------------------------------------------------------------ size

/// Size: 1 width, 2 height — a measurement, or `auto`.
pub fn size_screen(_wp: &Wp, b: &GBox, done: Done<GBox>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(b.clone()));
    let auto = |s: &str| s.eq_ignore_ascii_case("auto") || s.eq_ignore_ascii_case("a");
    let items = vec![
        field(
            '1',
            "~Width (or auto)",
            &st,
            |b: &GBox| if b.auto & 2 != 0 { format!("Auto ({})", fmt_inches(b.width)) } else { fmt_inches(b.width) },
            move |b, s| {
                if auto(s) {
                    b.auto |= 2;
                } else {
                    b.auto &= !2;
                    b.width = measure(s, b.width).max(120);
                    if b.hpos == HPos::Full {
                        b.hpos = HPos::Right;
                    }
                }
                b.auto_height();
            },
        ),
        field(
            '2',
            "~Height (or auto)",
            &st,
            |b: &GBox| if b.auto & 1 != 0 { format!("Auto ({})", fmt_inches(b.height)) } else { fmt_inches(b.height) },
            move |b, s| {
                if auto(s) {
                    b.auto |= 1;
                } else {
                    b.auto &= !1;
                    b.height = measure(s, b.height).max(120);
                }
                b.auto_height();
            },
        ),
    ];
    picker("Box Size", st, items, done)
}

// ------------------------------------------------------------ border and fill

/// Border and fill of this box alone: the Customize screen of
/// linefill.rs, starting from what the box shows now.
pub fn border_screen(wp: &Wp, b: &GBox, idx: Option<usize>, done: Done<GBox>) -> Box<dyn Screen> {
    let doc = &wp.ed_ref().doc;
    let at = idx.unwrap_or(wp.ed_ref().cursor);
    let cur = deco_now(doc, b, &opts_before(&doc.els, at, b.kind));
    let b = b.clone();
    crate::linefill::deco_screen(wp, "Box Border and Fill", cur, Rc::new(move |wp, d: Deco| {
        let mut b = b.clone();
        b.x.deco = Some(d);
        done(wp, b);
    }))
}

/// The border and fill of the box's own go: its style's (or the box
/// options') count again.
pub fn clear_border(b: &mut GBox) {
    b.x.deco = None;
}

// ------------------------------------------------------------ caption options

fn cap_items(st: &Cell<CapOpts>) -> Vec<Item> {
    vec![
        choice('1', "~Side of Box", CAP_SIDES.to_vec(), st, |c: &CapOpts| c.side as usize, |c, k| c.side = k as u8),
        choice('2', "~Border", CAP_PLACES.to_vec(), st, |c: &CapOpts| c.place as usize, |c, k| c.place = k as u8),
        choice('3', "~Position (Left/Top, Center, Right/Bottom)", vec!["Left / Top", "Center", "Right / Bottom"], st, |c: &CapOpts| c.align as usize, |c, k| c.align = k as u8),
        field('4', "~Offset from Position", st, |c: &CapOpts| fmt_inches(c.offset), |c, s| c.offset = measure(s, c.offset)),
        field(
            '5',
            "Caption ~Width (auto, a width, n%)",
            st,
            |c: &CapOpts| match c.width {
                CapW::Auto => "Auto".into(),
                CapW::Set(v) => fmt_inches(v),
                CapW::Pct(p) => format!("{p}%"),
            },
            |c, s| {
                c.width = if s.is_empty() || s.to_ascii_lowercase().starts_with('a') {
                    CapW::Auto
                } else if let Some(p) = s.strip_suffix('%') {
                    p.trim().parse::<u32>().map_or(c.width, |p| CapW::Pct(p.clamp(1, 100) as u8))
                } else {
                    parse_measure(s).map_or(c.width, |v| CapW::Set(v.max(240)))
                }
            },
        ),
        choice('6', "~Rotation", vec!["None", "90°", "180°", "270°"], st, |c: &CapOpts| (c.rot / 90) as usize % 4, |c, k| c.rot = k as u16 * 90),
        choice('7', "~Numbering Method", vec!["As the Box Options", "Numbers", "Letters", "Roman Numerals"], st, |c: &CapOpts| c.num as usize, |c, k| c.num = k as u8),
    ]
}

/// Caption options alone (for a box style).
pub fn cap_opts_screen(_wp: &Wp, cur: CapOpts, done: Done<CapOpts>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(cur));
    let items = cap_items(&st);
    picker("Caption Options", st, items, done)
}

/// Caption options of a box: side, inside / outside / on the border,
/// position along the side and offset, width, rotation, numbering
/// method, and the counter the box counts with.
pub fn caption_screen(wp: &Wp, b: &GBox, idx: Option<usize>, done: Done<GBox>) -> Box<dyn Screen> {
    let doc = &wp.ed_ref().doc;
    let at = idx.unwrap_or(wp.ed_ref().cursor);
    let cur = look(doc, b, &opts_before(&doc.els, at, b.kind)).cap;
    let st = Rc::new(RefCell::new(cur));
    let counter = Rc::new(RefCell::new(b.x.counter));
    let mut items = cap_items(&st);
    let mut names = vec!["Its Own"];
    names.extend(BoxKind::ALL.iter().map(|k| k.name()));
    items.push(choice('8', "~Counter", names, &counter, |c: &u8| *c as usize, |c, k| *c = k as u8));
    let b = b.clone();
    picker("Caption Options", st, items, Rc::new(move |wp, c: CapOpts| {
        let mut b = b.clone();
        // (unchanged options stay the style's)
        if c != cur || b.x.cap.is_some() {
            b.x.cap = Some(c);
        }
        b.x.counter = *counter.borrow();
        done(wp, b);
    }))
}

// ------------------------------------------------------------ content options

/// Content options: 1 horizontal and 2 vertical position of the content
/// inside the box, 3 keep the proportions of a picture.
pub fn content_screen(_wp: &Wp, b: &GBox, done: Done<GBox>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(b.clone()));
    let items = vec![
        choice('1', "~Horizontal Position", vec!["Default", "Left", "Center", "Right"], &st, |b: &GBox| b.x.ch as usize, |b, k| b.x.ch = k as u8),
        choice('2', "~Vertical Position", vec!["Default", "Top", "Center", "Bottom"], &st, |b: &GBox| b.x.cv as usize, |b, k| b.x.cv = k as u8),
        yesno('3', "~Preserve Image Width/Height Ratio", &st, |b: &GBox| !b.x.stretch, |b, y| b.x.stretch = !y),
    ];
    picker("Content Options", st, items, done)
}

// ------------------------------------------------------------ image values

/// Brightness, contrast (−100 to 100; 6.x: −1.0 to 1.0) and fill of a
/// picture as numbers.
pub fn image_screen(_wp: &Wp, b: &GBox, done: Done<GBox>) -> Box<dyn Screen> {
    let st = Rc::new(RefCell::new(b.clone()));
    let items = vec![
        field('1', "~Brightness (-100 to 100)", &st, |b: &GBox| b.img.bright.to_string(), |b, s| b.img.bright = parse_level(s, b.img.bright)),
        field('2', "~Contrast (-100 to 100)", &st, |b: &GBox| b.img.contrast.to_string(), |b, s| b.img.contrast = parse_level(s, b.img.contrast)),
        choice('3', "~Fill", FILL_NAMES.to_vec(), &st, |b: &GBox| b.img.fill as usize, |b, k| b.img.fill = k as u8),
    ];
    picker("Image: Color Adjust", st, items, done)
}

/// `20`, `-35%`, or the −1.0 to 1.0 of 6.x (`0.2`).
pub fn parse_level(s: &str, old: i8) -> i8 {
    let t = s.trim().trim_end_matches('%').replace(',', ".");
    match t.parse::<f64>() {
        Ok(v) if t.contains('.') && v.abs() <= 1.0 => (v * 100.0).round() as i8,
        Ok(v) => v.clamp(-100.0, 100.0).round() as i8,
        Err(_) => old,
    }
}

// ------------------------------------------------------------ box styles

/// Put a box style into the document (new, or in place of the one called
/// `old`; boxes based on a renamed style follow).
pub fn store_style(wp: &mut Wp, old: Option<&str>, s: BoxStyle) -> bool {
    let e = wp.ed();
    if s.name.trim().is_empty() || builtin(s.name.trim()).is_some() {
        wp.flash("ERROR: A box style needs a name of its own");
        return false;
    }
    e.snapshot();
    if let Some(o) = old.filter(|o| !o.eq_ignore_ascii_case(s.name.trim())) {
        e.doc.box_styles.retain(|x| !x.name.eq_ignore_ascii_case(o));
        for el in e.doc.els.iter_mut() {
            if let El::Code(Code::GBox(b)) = el {
                if b.x.style.eq_ignore_ascii_case(o) {
                    b.x.style = s.name.trim().to_string();
                }
            }
        }
    }
    set_style(&mut e.doc, s);
    e.dirty();
    wp.after_edit();
    true
}

pub fn remove_style(wp: &mut Wp, name: &str) {
    let e = wp.ed();
    e.snapshot();
    if delete_style(&mut e.doc, name) {
        e.dirty();
    }
    wp.after_edit();
}

/// Create (`name` None: a copy of the style `based_on`) or edit a box
/// style of the document.
pub fn style_edit_screen(wp: &Wp, name: Option<&str>, based_on: &str) -> Box<dyn Screen> {
    let doc = &wp.ed_ref().doc;
    let old = name.map(|n| n.to_string());
    let cur = match name.and_then(|n| doc.box_styles.iter().find(|s| s.name.eq_ignore_ascii_case(n))) {
        Some(s) => s.clone(),
        None => BoxStyle { name: format!("Box Style {}", doc.box_styles.len() + 1), ..find_style(&doc.box_styles, based_on).unwrap_or_else(|| builtin("Figure").unwrap()) },
    };
    let st = Rc::new(RefCell::new(cur));
    let (d1, d2, c1, c2) = (st.clone(), st.clone(), st.clone(), st.clone());
    let items = vec![
        field('1', "~Name", &st, |s: &BoxStyle| s.name.clone(), |s, t| {
            if !t.is_empty() {
                s.name = t.to_string()
            }
        }),
        choice('2', "~Kind of Box (Counter)", BoxKind::ALL.iter().map(|k| k.name()).collect(), &st, |s: &BoxStyle| s.kind.idx(), |s, k| s.kind = BoxKind::from_idx(k)),
        Item {
            key: '3',
            labels: vec!["~Border and Fill"],
            value: Rc::new(move |wp| vec![crate::linefill::deco_text_in(&wp.ed_ref().doc.line_defs, &d1.borrow().deco)]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let s = d2.clone();
                let cur = s.borrow().deco;
                crate::linefill::deco_screen(wp, "Box Style: Border and Fill", cur, Rc::new(move |_, d| s.borrow_mut().deco = d))
            })),
        },
        Item {
            key: '4',
            labels: vec!["~Caption Options"],
            value: Rc::new(move |_| {
                let c = c1.borrow().cap;
                vec![format!("{}, {}", CAP_SIDES[c.side.min(3) as usize], CAP_PLACES[c.place.min(2) as usize])]
            }),
            edit: Edit::Sub(Rc::new(move |wp| {
                let s = c2.clone();
                let cur = s.borrow().cap;
                cap_opts_screen(wp, cur, Rc::new(move |_, c| s.borrow_mut().cap = c))
            })),
        },
        field('5', "Caption Number ~Style", &st, |s: &BoxStyle| s.cap_style.clone(), |s, t| s.cap_style = t.to_string()),
        choice('6', "Numbering ~Method", NUM_NAMES.to_vec(), &st, |s: &BoxStyle| s.num1 as usize, |s, k| s.num1 = k as u8),
        choice(
            '7',
            "~Attach To",
            Attach::NAMES.to_vec(),
            &st,
            |s: &BoxStyle| match (s.anchor, s.fixed) {
                (Anchor::Page, true) => 0,
                (Anchor::Para, _) => 1,
                (Anchor::Page, _) => 2,
                (Anchor::Char, _) => 3,
            },
            |s, k| {
                let mut b = s.new_box();
                b.x.fixed = s.fixed;
                b.set_attach(Attach::ALL[k.min(3)], 0);
                (s.anchor, s.fixed, s.hpos, s.vpos) = (b.anchor, b.x.fixed, b.hpos, b.vpos);
            },
        ),
        choice(
            '8',
            "~Horizontal Position",
            HNAMES.to_vec(),
            &st,
            |s: &BoxStyle| hidx(&s.new_box()),
            |s, k| {
                let mut b = s.new_box();
                set_hpos(&mut b, k);
                s.hpos = b.hpos;
            },
        ),
        choice(
            '9',
            "~Vertical Position",
            VNAMES.to_vec(),
            &st,
            |s: &BoxStyle| vidx(&s.new_box()),
            |s, k| {
                let mut b = s.new_box();
                set_vpos(&mut b, k);
                s.vpos = b.vpos;
            },
        ),
        field(
            'W',
            "~Width (or auto)",
            &st,
            |s: &BoxStyle| if s.auto & 2 != 0 { "Auto".into() } else { fmt_inches(s.width) },
            |s, t| {
                if t.to_ascii_lowercase().starts_with('a') {
                    s.auto |= 2
                } else {
                    s.auto &= !2;
                    s.width = measure(t, s.width).max(120)
                }
            },
        ),
        field(
            'G',
            "Hei~ght (or auto)",
            &st,
            |s: &BoxStyle| if s.auto & 1 != 0 { "Auto".into() } else { fmt_inches(s.height) },
            |s, t| {
                if t.to_ascii_lowercase().starts_with('a') {
                    s.auto |= 1
                } else {
                    s.auto &= !1;
                    s.height = measure(t, s.height).max(120)
                }
            },
        ),
        choice('F', "Text ~Flows", Flow::NAMES.to_vec(), &st, |s: &BoxStyle| s.flow.idx(), |s, k| s.flow = Flow::from_idx(k)),
        yesno('O', "C~ontour Text Flow", &st, |s: &BoxStyle| s.contour, |s, y| s.contour = y),
        choice(
            'T',
            "Con~tents",
            vec!["None", "Graphic", "Text", "Equation"],
            &st,
            |s: &BoxStyle| s.contents as usize,
            |s, k| s.contents = [Contents::Empty, Contents::Image, Contents::Text, Contents::Equation][k.min(3)],
        ),
        choice('X', "Content: Horizontal (~X)", vec!["Default", "Left", "Center", "Right"], &st, |s: &BoxStyle| s.ch as usize, |s, k| s.ch = k as u8),
        choice('Y', "Content: Vertical (~Y)", vec!["Default", "Top", "Center", "Bottom"], &st, |s: &BoxStyle| s.cv as usize, |s, k| s.cv = k as u8),
        yesno('R', "Preserve Image ~Ratio", &st, |s: &BoxStyle| !s.stretch, |s, y| s.stretch = !y),
        yesno('U', "Drawn as a B~utton", &st, |s: &BoxStyle| s.button, |s, y| s.button = y),
    ];
    let mut form = Form::new(if old.is_some() { "Edit Box Style" } else { "Create Box Style" }, items);
    form.value_col = 40;
    form.strays_kept = true;
    Box::new(Picker {
        form,
        st,
        done: Rc::new(move |wp, s: BoxStyle| {
            store_style(wp, old.as_deref(), s);
        }),
    })
}

/// Graphics Box Styles: 1 base the box on a style (when a box is being
/// defined: `done` gets the name), 2 create a style, 3 edit one of the
/// document's, 4 delete one.
pub fn styles_screen(_wp: &Wp, cur: &str, done: Option<Done<String>>) -> Box<dyn Screen> {
    let own = |wp: &Wp| wp.ed_ref().doc.box_styles.iter().map(|s| s.name.clone()).collect::<Vec<_>>();
    let cur = cur.to_string();
    let mut items = vec![];
    if let Some(done) = done {
        let shown = Rc::new(RefCell::new(cur.clone()));
        let (s1, s2) = (shown.clone(), shown.clone());
        items.push(Item {
            key: '1',
            labels: vec!["~Based on Style"],
            value: Rc::new(move |_| vec![s1.borrow().clone()]),
            edit: Edit::Sub(Rc::new(move |wp| {
                let names = style_names(&wp.ed_ref().doc);
                let at = names.iter().position(|n| n.eq_ignore_ascii_case(&s2.borrow())).unwrap_or(0);
                let (done, shown) = (done.clone(), s2.clone());
                crate::linefill::list_screen("Graphics Box Styles", names.clone(), at, Rc::new(move |wp, k| {
                    *shown.borrow_mut() = names[k].clone();
                    done(wp, names[k].clone());
                }))
            })),
        });
    }
    let base = cur.clone();
    items.push(Item { key: '2', labels: vec!["~Create"], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(move |wp| style_edit_screen(wp, None, &base))) });
    items.push(Item {
        key: '3',
        labels: vec!["~Edit"],
        value: Rc::new(move |wp| vec![match own(wp).len() {
            0 => "(the document has none of its own)".to_string(),
            n => format!("{n}: {}", own(wp).join(", ")),
        }]),
        edit: Edit::Sub(Rc::new(move |wp| {
            let n = own(wp);
            match n.len() {
                0 => style_edit_screen(wp, None, "Figure"),
                1 => style_edit_screen(wp, Some(&n[0]), ""),
                _ => crate::linefill::list_screen("Edit Box Style", n.clone(), 0, Rc::new(move |wp, k| {
                    let s = style_edit_screen(wp, Some(&n[k]), "");
                    wp.push(s);
                })),
            }
        })),
    });
    items.push(Item {
        key: '4',
        labels: vec!["~Delete"],
        value: Rc::new(|_| vec![]),
        edit: Edit::Sub(Rc::new(move |wp| {
            let n = own(wp);
            crate::linefill::list_screen("Delete Box Style", n.clone(), 0, Rc::new(move |wp, k| remove_style(wp, &n[k])))
        })),
    });
    Form::new("Graphics Box Styles", items)
}

/// Alt-F9, Box Styles: choose a style and define a new box based on it;
/// create, edit and delete the document's styles.
pub fn open_styles(wp: &mut Wp) {
    let s = styles_screen(wp, "Figure", Some(Rc::new(|wp: &mut Wp, name: String| {
        if let Some(b) = new_from_style(&wp.ed_ref().doc, &name) {
            // (the Box Styles screen below the list has done its work)
            wp.screens.pop();
            wp.push(crate::gboxdlg::editor(b, None));
        }
    })));
    wp.push(s);
}

// ------------------------------------------------------------ entry points

/// Open the box editor (the Definition screen; in the 6.2 interface the
/// box Edit Graphics Box of gboxdlg.rs) for the box at element
/// `idx` of the document; false when there is no box there.
pub fn edit_box_at(wp: &mut Wp, idx: usize) -> bool {
    let Some(El::Code(Code::GBox(b))) = wp.ed_ref().doc.els.get(idx) else { return false };
    let b = (**b).clone();
    wp.ed().cursor = idx + 1;
    wp.push(crate::gboxdlg::editor(b, Some(idx)));
    true
}

/// Put a changed box back in place of the one at element `idx`.
pub fn replace_box_at(wp: &mut Wp, idx: usize, b: GBox) -> bool {
    let e = wp.ed();
    if !matches!(e.doc.els.get(idx), Some(El::Code(Code::GBox(_)))) {
        return false;
    }
    e.delete_range(idx, idx + 1, false);
    e.cursor = idx;
    e.insert_code(Code::GBox(Box::new(b)));
    wp.after_edit();
    true
}

/// The name of the style a box is based on, as the screens show it.
pub fn style_shown(b: &GBox) -> String {
    if b.x.style.is_empty() { b.kind.name().to_string() } else { b.x.style.clone() }
}
