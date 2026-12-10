//! The box editor of the 6.2 interface: the boxes Create Graphics Box and
//! Edit Graphics Box (n), arranged and numbered as 6.2 has them —
//! 1 Filename, 2 Contents, 3 the contents' own editor, 4 Caption,
//! 5 Options (1 content, 2 caption), 6 border and fill, 7 Attach To,
//! 8 Position, 9 Size, T text flow (1 how, 2 contour), Y box style.
//! The model and the sub-forms are those of the 5.1 Definition screen
//! (gfx.rs, gbox.rs, gboxui.rs, gfxui.rs); only the presentation is new.
//! Also the Graphics Boxes line of Alt-F9 in 6.2 (Create, Edit,
//! Numbering, Styles) and the box that asks which box to edit.

use crate::dlg;
use crate::doc::*;
use crate::gbox::*;
use crate::gfx::*;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::linefill::Done;
use crate::screens::MenuLine;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The box editor of the interface in use: the 6.2 box here, else the
/// Definition screen of 5.1.
pub fn editor(b: GBox, target: Option<usize>) -> Box<dyn Screen> {
    if dlg::on() { Box::new(BoxDlg::new(b, target)) } else { Box::new(crate::gfxui::DefScreen::new(b, target)) }
}

/// Graphics, Retrieve Image: a new figure box, its file name asked at once.
pub fn retrieve_image(wp: &mut Wp) {
    let mut d = BoxDlg::new(crate::gfxui::new_box(wp, BoxKind::Figure), None);
    d.file = Some(String::new());
    wp.push(Box::new(d));
}

/// Alt-F9, 1 Graphics Boxes in 6.2: 1 Create, 2 Edit, 3 Numbering (the
/// box Counters), 4 Styles; 5 the box options of a kind (5.1's, kept here).
pub fn boxes_menu() -> Box<dyn Screen> {
    MenuLine::new(&["~Create", "~Edit", "~Numbering", "~Styles", "~Options"], |wp, k| match k {
        0 => Some(editor(crate::gfxui::new_box(wp, BoxKind::Figure), None)),
        1 => Some(select_box(wp)),
        // (the box Counters with the counters of the five kinds of box)
        2 => Some(crate::counters::screen_at(wp, "Figure Box", 1)),
        3 => Some(crate::gfxui::box_styles(wp)),
        _ => Some(MenuLine::new(&KINDS62, |wp, k| Some(crate::gfxui::options_screen(wp, BoxKind::from_idx(k)))).title62("Box Options") as Box<dyn Screen>),
    })
    .title62("Graphics Boxes")
}

/// The five kinds of box, as 6.2 names their counters.
const KINDS62: [&str; 5] = ["~Figure Box", "~Table Box", "Te~xt Box", "~User Box", "~Equation Box"];
const KIND_NAMES: [&str; 5] = ["Figure Box", "Table Box", "Text Box", "User Box", "Equation Box"];

// ------------------------------------------------------------ the box editor

/// What a place of the box does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    IFile,
    IContents,
    IBody,
    ICaption,
    IContentOpts,
    ICaptionOpts,
    IBorder,
    IAttach,
    IPosition,
    ISize,
    IFlow,
    IContour,
    IStyle,
    IHelp,
    IPrev,
    INext,
    IOk,
    ICancel,
}

use Act::*;

/// The order of Tab and the arrow keys.
const ORDER: [Act; 18] = [IFile, IContents, IBody, ICaption, IContentOpts, ICaptionOpts, IBorder, IAttach, IPosition, ISize, IFlow, IContour, IStyle, IHelp, IPrev, INext, IOk, ICancel];

/// A mouse click feeds the place itself (a character no keyboard sends).
fn act_char(a: Act) -> char {
    char::from_u32(0xE100 + a as u32).unwrap_or('\0')
}
fn char_act(c: char) -> Option<Act> {
    (c as u32).checked_sub(0xE100).and_then(|k| ORDER.iter().copied().find(|a| *a as u32 == k))
}

const CONTENTS: [&str; 5] = ["Image", "Image on Disk", "Text", "Equation", "None"];

fn contents_idx(b: &GBox) -> usize {
    match b.contents {
        Contents::Image if b.data.is_some() => 0,
        Contents::Image => 1,
        Contents::Text => 2,
        Contents::Equation => 3,
        Contents::Empty => 4,
    }
}

/// A style name as 6.2 shows it: `Figure Box`, `Button Box`.
pub fn style_title(name: &str) -> String {
    if builtin(name).is_some() && !name.to_ascii_lowercase().ends_with("box") { format!("{name} Box") } else { name.to_string() }
}

/// The pop-up list of a field.
struct Pop {
    which: Act,
    names: Vec<String>,
    cur: usize,
}

/// Create Graphics Box / Edit Graphics Box (n).
pub struct BoxDlg {
    /// the box as it is being defined (the sub-forms write into it)
    st: Rc<RefCell<GBox>>,
    orig: GBox,
    target: Option<usize>,
    focus: Act,
    /// 5 or T pressed: its two choices are numbered 1 and 2
    sub: Option<Act>,
    pop: Option<Pop>,
    /// the file name being typed
    file: Option<String>,
    /// the focus of the file name box: 0 the name, 1 Built-in Pictures, 2 OK, 3 Cancel
    file_focus: dlg::Focus,
    /// Home pressed (Home, PgUp / Home, PgDn: the box before / after)
    home: bool,
}

impl BoxDlg {
    pub fn new(b: GBox, target: Option<usize>) -> BoxDlg {
        BoxDlg { orig: b.clone(), st: Rc::new(RefCell::new(b)), target, focus: IOk, sub: None, pop: None, file: None, file_focus: dlg::Focus::new(0), home: false }
    }

    /// The same box editor once more (after a sub-editor that needs the
    /// whole screen).
    fn again(&self) -> BoxDlg {
        BoxDlg { st: self.st.clone(), orig: self.orig.clone(), target: self.target, focus: self.focus, sub: None, pop: None, file: None, file_focus: dlg::Focus::new(0), home: false }
    }

    /// The box as it is now.
    pub fn gbox(&self) -> GBox {
        self.st.borrow().clone()
    }

    fn done(&self) -> Done<GBox> {
        let st = self.st.clone();
        Rc::new(move |_, b| *st.borrow_mut() = b)
    }

    fn order(&self) -> Vec<Act> {
        ORDER.iter().copied().filter(|a| self.target.is_some() || !matches!(a, IPrev | INext)).collect()
    }

    fn move_focus(&mut self, d: isize) {
        let o = self.order();
        let k = o.iter().position(|a| *a == self.focus).unwrap_or(0) as isize;
        self.focus = o[(k + d).rem_euclid(o.len() as isize) as usize];
    }

    fn open_pop(&mut self, which: Act) {
        let b = self.st.borrow();
        let (names, cur): (Vec<String>, usize) = match which {
            IContents => (CONTENTS.iter().map(|s| s.to_string()).collect(), contents_idx(&b)),
            IAttach => (Attach::NAMES.iter().map(|s| s.to_string()).collect(), Attach::ALL.iter().position(|a| *a == b.attach()).unwrap_or(1)),
            _ => (Flow::NAMES.iter().map(|s| s.to_string()).collect(), b.flow().idx()),
        };
        drop(b);
        self.focus = which;
        self.pop = Some(Pop { which, names, cur });
    }

    fn pick(&mut self, wp: &Wp, which: Act, k: usize) {
        let page = crate::gboxui::cur_page(wp);
        let mut b = self.st.borrow_mut();
        match which {
            IContents => {
                b.contents = [Contents::Image, Contents::Image, Contents::Text, Contents::Equation, Contents::Empty][k.min(4)];
                b.auto_height();
            }
            IAttach => b.set_attach(Attach::ALL[k.min(3)], page),
            _ => b.set_flow(Flow::from_idx(k)),
        }
    }

    /// Put the box into the document (a new one at the cursor, an edited
    /// one in its place; an edited box nobody changed stays as it is).
    fn commit(&self, wp: &mut Wp) {
        let b = self.gbox();
        if self.target.is_some() && b == self.orig {
            return;
        }
        crate::gfxui::put_box(wp, b, self.target);
    }

    /// Home, PgUp / Home, PgDn: this box goes in, the one before / after
    /// it comes up.
    fn step(&mut self, wp: &mut Wp, forward: bool) -> Outcome {
        let Some(idx) = self.target else { return Outcome::Keep };
        let all = box_indices(&wp.ed_ref().doc);
        let other = if forward { all.iter().find(|i| **i > idx) } else { all.iter().rev().find(|i| **i < idx) };
        let Some(&j) = other else {
            wp.flash("ERROR: No more boxes");
            return Outcome::Keep;
        };
        self.commit(wp);
        let Some(El::Code(Code::GBox(b))) = wp.ed_ref().doc.els.get(j) else { return Outcome::Keep };
        let b = (**b).clone();
        wp.ed().cursor = j + 1;
        Outcome::Replace(Box::new(BoxDlg::new(b, Some(j))))
    }

    fn act(&mut self, wp: &mut Wp, a: Act) -> Outcome {
        use crate::gboxui as ui;
        self.focus = a;
        self.sub = None;
        let b = self.gbox();
        let done = self.done();
        let target = self.target;
        Outcome::Push(match a {
            IFile => {
                (self.file, self.file_focus) = (Some(String::new()), dlg::Focus::new(0));
                return Outcome::Keep;
            }
            IContents | IAttach | IFlow => {
                self.open_pop(a);
                return Outcome::Keep;
            }
            IContour => {
                let mut b = self.st.borrow_mut();
                b.x.contour = !b.x.contour;
                return Outcome::Keep;
            }
            IBody => match b.contents {
                Contents::Image => Box::new(crate::gfxui::ImageEdit::with_back(b, done)) as Box<dyn Screen>,
                Contents::Equation => {
                    let st = self.st.clone();
                    crate::eqedit::editor(&b.equation, move |_, s| {
                        if let Some(s) = s {
                            st.borrow_mut().equation = s;
                        }
                        None
                    })
                }
                _ => {
                    // the text editor needs the whole screen: the box comes back after it
                    let me = self.again();
                    crate::subedit::open(wp, "Box", b.text.clone(), false, move |wp, els| {
                        {
                            let mut b = me.st.borrow_mut();
                            b.text = els;
                            b.contents = Contents::Text;
                        }
                        wp.push(Box::new(me));
                    });
                    return Outcome::Close;
                }
            },
            ICaption => {
                let me = self.again();
                let els = if b.caption.is_empty() { vec![El::Code(Code::BoxNum)] } else { b.caption.clone() };
                crate::subedit::open(wp, "Box Caption", els, false, move |wp, els| {
                    me.st.borrow_mut().caption = els;
                    wp.push(Box::new(me));
                });
                return Outcome::Close;
            }
            IContentOpts => ui::content_screen(wp, &b, done),
            ICaptionOpts => ui::caption_screen(wp, &b, target, done),
            IBorder => ui::border_screen(wp, &b, target, done),
            IPosition => ui::position_screen(wp, &b, done),
            ISize => ui::size_screen(wp, &b, done),
            IStyle => {
                let names = style_names(&wp.ed_ref().doc);
                let at = names.iter().position(|n| n.eq_ignore_ascii_case(&ui::style_shown(&b))).unwrap_or(0);
                let shown: Vec<String> = names.iter().map(|n| style_title(n)).collect();
                let st = self.st.clone();
                let new = target.is_none();
                crate::linefill::list_screen("Graphics Box Styles", shown, at, Rc::new(move |wp, k| {
                    let doc = &wp.ed_ref().doc;
                    let mut b = st.borrow().clone();
                    let Some(s) = find_style(&doc.box_styles, &names[k]) else { return };
                    let empty = b.contents == Contents::Empty && b.file.is_empty() && b.text.is_empty() && b.equation.is_empty();
                    if new && empty {
                        // a new box with nothing in it yet: all of the style
                        let cap = std::mem::take(&mut b.caption);
                        b = s.new_box();
                        if !cap.is_empty() {
                            b.caption = cap;
                        }
                    } else if base_on(doc, &mut b, &names[k]) && b.contents == Contents::Empty {
                        b.contents = s.contents;
                    }
                    *st.borrow_mut() = b;
                }))
            }
            IHelp => {
                crate::help::open(wp);
                return Outcome::Keep;
            }
            IPrev | INext => return self.step(wp, a == INext),
            IOk => {
                self.commit(wp);
                return Outcome::Close;
            }
            ICancel => return Outcome::Close,
        })
    }

    fn file_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.file.is_none() {
            return Outcome::Keep;
        }
        // Tab and the arrows: the name, Built-in Pictures, OK, Cancel
        if self.file_focus.key(i, 4) {
            return Outcome::Keep;
        }
        let i = &match (i, self.file_focus.at) {
            (Input::Func(Func::Enter), 1) | (Input::Char(' '), 1) => Input::Func(Func::List),
            (Input::Func(Func::Enter), 3) | (Input::Char(' '), 3) => Input::Func(Func::Cancel),
            (Input::Char(' '), 2) => Input::Func(Func::Enter),
            _ => i.clone(),
        };
        let Some(s) = self.file.as_mut() else { return Outcome::Keep };
        match i {
            Input::Char(c) => s.push(*c),
            Input::Func(Func::Backspace) => {
                s.pop();
            }
            Input::Func(Func::Enter | Func::Exit) => {
                let s = self.file.take().unwrap_or_default();
                let mut b = self.gbox();
                crate::gfxui::read_file_into(wp, &mut b, &s);
                *self.st.borrow_mut() = b;
            }
            Input::Func(Func::Cancel | Func::Esc) => self.file = None,
            // F5: the built-in pictures
            Input::Func(Func::List) => {
                self.file = None;
                let st = self.st.clone();
                return Outcome::Push(crate::clipart::pick(move |_, r| {
                    if let Some((name, data)) = r {
                        st.borrow_mut().set_image(&name, data);
                    }
                    None
                }));
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn pop_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some(p) = self.pop.as_mut() else { return Outcome::Keep };
        let n = p.names.len();
        match i {
            Input::Func(Func::Up) => p.cur = p.cur.saturating_sub(1),
            Input::Func(Func::Down) => p.cur = (p.cur + 1).min(n - 1),
            Input::Func(Func::Home | Func::PgUp) => p.cur = 0,
            Input::Func(Func::End | Func::PgDn) => p.cur = n - 1,
            Input::Func(Func::Enter | Func::Exit) => {
                let (w, k) = (p.which, p.cur);
                self.pop = None;
                self.pick(wp, w, k);
            }
            Input::Func(Func::Cancel | Func::Esc) => self.pop = None,
            Input::Char(c) => {
                // the first letter: the next entry that starts with it
                let lc = c.to_ascii_lowercase();
                let starts = |k: usize| p.names[k].chars().next().map(|f| f.to_ascii_lowercase()) == Some(lc);
                if let Some(k) = (1..=n).map(|d| (p.cur + d) % n).find(|k| starts(*k)) {
                    p.cur = k;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
}

/// The element indices of all boxes of the document, in order.
fn box_indices(doc: &Document) -> Vec<usize> {
    doc.els.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::GBox(_)))).map(|(i, _)| i).collect()
}

/// Where the box is across the page, as the box editor shows it.
pub fn horiz_text(b: &GBox) -> String {
    let edge = if b.x.hcol { "(Column)" } else { "(Margin)" };
    match (b.attach(), b.hpos) {
        (crate::gbox::Attach::Char, _) => "Character Position".into(),
        (_, HPos::Set(v)) => fmt_inches(v),
        (_, h) => {
            let name = match h {
                HPos::Left => "Left",
                HPos::Center => "Center",
                HPos::Full => "Full",
                _ => "Right",
            };
            let off = if b.x.hoff != 0 && h != HPos::Full { format!(" {}{}", if b.x.hoff > 0 { "+" } else { "" }, fmt_inches(b.x.hoff)) } else { String::new() };
            format!("{name} {edge}{off}")
        }
    }
}

/// Where the box is down the page.
pub fn vert_text(b: &GBox) -> String {
    let named = |v: VPos| match v {
        VPos::Top => "Top",
        VPos::Center => "Center",
        VPos::Bottom => "Bottom",
        VPos::Full => "Full Page",
        _ => "Baseline",
    };
    match (b.anchor, b.vpos) {
        (_, VPos::Set(v)) => fmt_inches(v),
        (Anchor::Char, v) => format!("{} (Text Line)", named(v)),
        (_, VPos::Full) => "Full Page".into(),
        (_, v) => {
            let off = if b.x.voff != 0 { format!(" {}{}", if b.x.voff > 0 { "+" } else { "" }, fmt_inches(b.x.voff)) } else { String::new() };
            format!("{} (Margin){off}", named(v))
        }
    }
}

pub fn width_text(b: &GBox) -> String {
    if b.anchor != Anchor::Char && b.hpos == HPos::Full {
        return format!("{} (Full)", fmt_inches(b.width));
    }
    format!("{}{}", fmt_inches(b.width), if b.auto & 2 != 0 { " (Automatic)" } else { "" })
}

pub fn height_text(b: &GBox) -> String {
    format!("{}{}", fmt_inches(b.height), if b.auto & 1 != 0 { " (Automatic)" } else { "" })
}

/// What item 3 is called for the contents of the box.
fn body_label(b: &GBox) -> &'static str {
    match b.contents {
        Contents::Image => "Image Editor...",
        Contents::Equation if b.equation.trim().is_empty() => "Create Equation...",
        Contents::Equation => "Edit Equation...",
        _ if b.text.is_empty() => "Create Text...",
        _ => "Edit Text...",
    }
}

/// Width and height of the box.
const W: usize = 77;
const H: usize = 22;

impl Screen for BoxDlg {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.file.is_some() {
            return self.file_input(wp, i);
        }
        if self.pop.is_some() {
            return self.pop_input(wp, i);
        }
        if let Input::Char(c) = i {
            if let Some(a) = char_act(*c) {
                return self.act(wp, a);
            }
        }
        if std::mem::take(&mut self.home) {
            match i {
                Input::Func(Func::PgUp) => return self.step(wp, false),
                Input::Func(Func::PgDn) => return self.step(wp, true),
                _ => {}
            }
        }
        match i {
            Input::Func(Func::Home) => self.home = self.target.is_some(),
            Input::Func(Func::Exit) => return self.act(wp, IOk),
            Input::Func(Func::Cancel | Func::Esc) => {
                if self.sub.take().is_none() {
                    return Outcome::Close;
                }
            }
            Input::Func(Func::Enter) => return self.act(wp, self.focus),
            Input::Func(Func::Down | Func::Tab | Func::Right) => self.move_focus(1),
            Input::Func(Func::Up | Func::Left | Func::MarRel) => self.move_focus(-1),
            // Space: as Enter, the place with the focus
            Input::Char(' ') => return self.act(wp, self.focus),
            Input::Char(c) => {
                let c = c.to_ascii_lowercase();
                match (self.sub.take(), c) {
                    (Some(IContentOpts), '1') => return self.act(wp, IContentOpts),
                    (Some(IContentOpts), '2') => return self.act(wp, ICaptionOpts),
                    (Some(IFlow), '1') => return self.act(wp, IFlow),
                    (Some(IFlow), '2') => return self.act(wp, IContour),
                    _ => {}
                }
                let a = match c {
                    '1' => IFile,
                    '2' => IContents,
                    '3' => IBody,
                    '4' => ICaption,
                    '6' => IBorder,
                    '7' => IAttach,
                    '8' => IPosition,
                    '9' => ISize,
                    'y' => IStyle,
                    '5' => {
                        (self.sub, self.focus) = (Some(IContentOpts), IContentOpts);
                        return Outcome::Keep;
                    }
                    't' => {
                        (self.sub, self.focus) = (Some(IFlow), IFlow);
                        return Outcome::Keep;
                    }
                    _ => return Outcome::Keep,
                };
                return self.act(wp, a);
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if let Some(p) = self.pop.take() {
            if n < p.names.len() {
                self.pick(wp, p.which, n);
            }
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let b = self.gbox();
        let (w, h) = (W.min(g.cols), H.min(g.rows));
        let x = (g.cols - w) / 2;
        let y = 2.min(g.rows - h);
        let title = match self.target {
            Some(idx) => format!("Edit Graphics Box ({})", box_indices(&wp.ed_ref().doc).iter().position(|i| *i == idx).map_or(1, |k| k + 1)),
            None => "Create Graphics Box".into(),
        };
        dlg::frame(g, x, y, w, h, &title);
        let mut cursor = None;
        // an item: its number (none while 5 or T numbers its own two), its label
        let mut item = |g: &mut Grid, dx: usize, dy: usize, key: Option<char>, label: &str, a: Act| -> usize {
            let (cx, cy) = (x + dx, y + dy);
            if let Some(k) = key {
                g.text(cx, cy, &format!("{k}."), dlg::MN);
            }
            let st = if self.focus == a && !matches!(a, IHelp | IPrev | INext | IOk | ICancel) { dlg::SEL } else { dlg::BOX };
            let e = g.text(cx + 3, cy, label, st);
            wp.hit(cy, cx, e, HitAction::Input(Input::Char(act_char(a))));
            if self.focus == a {
                cursor = Some((cx + 3, cy));
            }
            e
        };
        // (the numbers stand while neither 5, T nor a pop-up list has its own)
        let numbered = self.sub.is_none() && self.pop.is_none();
        let top = |k: char| if numbered { Some(k) } else { None };
        let in_sub = |s: Act, k: char| if self.sub == Some(s) { Some(k) } else { None };
        let field = |g: &mut Grid, cx: usize, cy: usize, s: &str, fw: usize, a: Act| {
            let v: String = s.chars().take(fw).collect();
            let e = g.text(cx, cy, &format!("[{v:<fw$}↕]"), dlg::MN);
            wp.hit(cy, cx, e, HitAction::Input(Input::Char(act_char(a))));
        };
        // 1 Filename
        dlg::inner(g, x + 2, y + 1, w - 4, 3, "");
        item(g, 3, 2, top('1'), "Filename...", IFile);
        let f: String = b.file.chars().take(w.saturating_sub(23)).collect();
        g.text(x + 19, y + 2, &f, dlg::MN);
        // the left column
        item(g, 3, 4, top('2'), "Contents", IContents);
        field(g, x + 16, y + 4, CONTENTS[contents_idx(&b)], 16, IContents);
        item(g, 3, 6, top('3'), body_label(&b), IBody);
        item(g, 3, 8, top('4'), if b.caption.is_empty() { "Create Caption..." } else { "Edit Caption..." }, ICaption);
        dlg::inner(g, x + 3, y + 9, 31, 3, "");
        if !b.caption.is_empty() {
            let num = self.target.map_or_else(|| "1".to_string(), |i| number_before(&wp.ed_ref().doc.els, i));
            let at = self.target.unwrap_or(wp.ed_ref().cursor);
            let o = opts_before(&wp.ed_ref().doc.els, at, b.kind);
            let cap = crate::reveal::preview(&expand_caption(&b.caption, &o, &num));
            g.text(x + 5, y + 10, &cap.chars().take(28).collect::<String>(), dlg::BOX);
        }
        if numbered {
            g.text(x + 3, y + 12, "5.", dlg::MN);
        }
        let e = g.text(x + 6, y + 12, "Options", dlg::BOX);
        wp.hit(y + 12, x + 3, e, HitAction::Input(Input::Char('5')));
        item(g, 3, 13, in_sub(IContentOpts, '1'), "Content Options...", IContentOpts);
        item(g, 3, 14, in_sub(IContentOpts, '2'), "Caption Options...", ICaptionOpts);
        item(g, 3, 16, top('6'), "Border and Fill...", IBorder);
        // between the columns
        for r in 4..=16 {
            g.put(x + 35, y + r, '│', dlg::BOX);
        }
        // the right column
        item(g, 37, 4, top('7'), "Attach To", IAttach);
        field(g, x + 51, y + 4, b.attach().name(), 20, IAttach);
        item(g, 37, 6, top('8'), "Position...", IPosition);
        for (dy, label, v) in [(7, "Horiz.", horiz_text(&b)), (8, "Vert.", vert_text(&b)), (11, "Width", width_text(&b)), (12, "Height", height_text(&b))] {
            g.text(x + 40, y + dy, label, dlg::BOX);
            g.text(x + 48, y + dy, &v.chars().take(w.saturating_sub(50)).collect::<String>(), dlg::MN);
        }
        item(g, 37, 10, top('9'), "Size...", ISize);
        if numbered {
            g.text(x + 37, y + 14, "T.", dlg::MN);
        }
        let e = g.text(x + 40, y + 14, "Text Around the Box", dlg::BOX);
        wp.hit(y + 14, x + 37, e, HitAction::Input(Input::Char('t')));
        item(g, 37, 15, in_sub(IFlow, '1'), "Text Flows", IFlow);
        field(g, x + 52, y + 15, b.flow().name(), 16, IFlow);
        item(g, 37, 16, in_sub(IFlow, '2'), &format!("[{}] Contour Text Flow", if b.x.contour { 'X' } else { ' ' }), IContour);
        // Y the box style
        dlg::inner(g, x + 2, y + 17, w - 4, 3, "");
        item(g, 3, 18, top('Y'), "Box Style...", IStyle);
        g.text(x + 29, y + 18, &style_title(&crate::gboxui::style_shown(&b)), dlg::MN);
        // the buttons
        let by = y + h - 2;
        let sel = |a: Act| self.focus == a || (a == IOk && !matches!(self.focus, IHelp | IPrev | INext | ICancel));
        dlg::button(wp, g, x + 3, by, "Help", sel(IHelp), Input::Char(act_char(IHelp)));
        if self.target.is_some() {
            dlg::button(wp, g, x + 11, by, "Previous Home,PgUp", sel(IPrev), Input::Char(act_char(IPrev)));
            dlg::button(wp, g, x + 33, by, "Next Home,PgDn", sel(INext), Input::Char(act_char(INext)));
        }
        dlg::button(wp, g, x + 58, by, "OK", sel(IOk), Input::Func(Func::Exit));
        dlg::button(wp, g, x + 66, by, "Cancel", sel(ICancel), Input::Func(Func::Cancel));
        if let Some(a @ (IHelp | IPrev | INext | IOk | ICancel)) = Some(self.focus) {
            let bx = match a {
                IHelp => 3,
                IPrev => 11,
                INext => 33,
                IOk => 58,
                _ => 66,
            };
            cursor = Some((x + bx, by));
        }
        // the pop-up list over its field
        if let Some(p) = &self.pop {
            let (fx, fy, fw) = match p.which {
                IContents => (x + 16, y + 4, 16),
                IAttach => (x + 51, y + 4, 20),
                _ => (x + 52, y + 15, 16),
            };
            let cur_now = match p.which {
                IContents => contents_idx(&b),
                IAttach => Attach::ALL.iter().position(|a| *a == b.attach()).unwrap_or(1),
                _ => b.flow().idx(),
            };
            let n = p.names.len();
            let inner_w = (p.names.iter().map(|s| s.chars().count()).max().unwrap_or(0) + 2).max(fw + 1);
            let pw = inner_w + 2;
            let py = (fy as isize - cur_now as isize - 1).clamp(0, g.rows.saturating_sub(n + 2) as isize) as usize;
            let px = fx.min(g.cols.saturating_sub(pw));
            dlg::inner(g, px, py, pw, n + 2, "");
            for (k, name) in p.names.iter().enumerate() {
                let st = if k == p.cur { dlg::SEL } else { dlg::BOX };
                g.fill_row(py + 1 + k, px + 1, px + pw - 1, ' ', st);
                g.put(px + 1, py + 1 + k, if k == cur_now { '*' } else { ' ' }, st);
                g.text(px + 2, py + 1 + k, name, st);
                wp.hit(py + 1 + k, px + 1, px + pw - 1, HitAction::Select(k));
            }
            cursor = Some((px + 2, py + 1 + p.cur));
        }
        // the file name box
        if let Some(s) = &self.file {
            let (fw, fh) = (64.min(g.cols), 6);
            let (fx, fy) = ((g.cols - fw) / 2, y + 7);
            dlg::frame(g, fx, fy, fw, fh, "Filename");
            g.text(fx + 2, fy + 2, "Filename:", dlg::BOX);
            dlg::inner(g, fx + 12, fy + 1, fw - 14, 3, "");
            let room = fw - 16;
            let shown: String = s.chars().skip(s.chars().count().saturating_sub(room)).collect();
            let e = g.text(fx + 13, fy + 2, &shown, dlg::BOX);
            let ff = self.file_focus.at;
            dlg::button(wp, g, fx + 2, fy + 4, "Built-in Pictures F5", ff == 1, Input::Func(Func::List));
            let o = dlg::button(wp, g, fx + fw - 20, fy + 4, "OK", ff == 0 || ff == 2, Input::Func(Func::Enter));
            dlg::button(wp, g, o + 2, fy + 4, "Cancel", ff == 3, Input::Func(Func::Cancel));
            cursor = Some(match ff {
                1 => (fx + 3, fy + 4),
                2 => (fx + fw - 19, fy + 4),
                3 => (o + 3, fy + 4),
                _ => (e, fy + 2),
            });
        }
        g.cursor = cursor;
    }
}

// ------------------------------------------------------------ which box to edit

/// Edit: which box — its number in the document, the number its kind
/// counts it with, the next or the previous one from the cursor.
struct SelectBox {
    /// 0 number in the document, 1 number of its kind, 2 next, 3 previous
    mode: usize,
    num: String,
    kind: Rc<Cell<usize>>,
    cnum: String,
    /// typing the number of mode 0 or 1
    typing: bool,
    /// the focus: 0 Document Box Number, 1 Number of Its Kind, 2 Kind,
    /// 3 Next Box, 4 Previous Box, 5 Edit, 6 Cancel
    focus: dlg::Focus,
}

/// The keys of the places of Which Box to Edit before its buttons.
const SELECT_KEYS: [char; 5] = ['1', '2', 'k', '3', '4'];

pub(crate) fn select_box(wp: &Wp) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let all = box_indices(&e.doc);
    let n = all.iter().position(|i| *i >= e.cursor).unwrap_or(all.len().saturating_sub(1)) + 1;
    Box::new(SelectBox { mode: 0, num: n.to_string(), kind: Rc::new(Cell::new(0)), cnum: "1".into(), typing: false, focus: dlg::Focus::new(5) })
}

impl SelectBox {
    fn find(&self, wp: &Wp) -> Option<usize> {
        let e = wp.ed_ref();
        let all = box_indices(&e.doc);
        match self.mode {
            0 => all.get(self.num.trim().parse::<usize>().ok()?.checked_sub(1)?).copied(),
            1 => boxes_of(&e.doc, BoxKind::from_idx(self.kind.get())).iter().find(|(_, n)| n.eq_ignore_ascii_case(self.cnum.trim())).map(|x| x.0),
            2 => all.iter().find(|i| **i >= e.cursor).copied(),
            _ => all.iter().rev().find(|i| **i < e.cursor).copied(),
        }
    }

    fn edit(&self, wp: &mut Wp) -> Outcome {
        let Some(idx) = self.find(wp) else {
            wp.flash("ERROR: Graphics box not found");
            return Outcome::Keep;
        };
        let Some(El::Code(Code::GBox(b))) = wp.ed_ref().doc.els.get(idx) else { return Outcome::Keep };
        let b = (**b).clone();
        wp.ed().cursor = idx + 1;
        Outcome::Replace(Box::new(BoxDlg::new(b, Some(idx))))
    }
}

impl Screen for SelectBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (a letter of a choice ends the number: the document number is
        // digits only, the number of its kind may have a letter: 1a)
        let choice = |c: &char| matches!(c.to_ascii_lowercase(), 'd' | 'n' | 'k' | 'x' | 'p');
        if self.typing && matches!(i, Input::Char(c) if choice(c) || (self.mode == 0 && !c.is_ascii_digit())) {
            self.typing = false;
        }
        if self.typing {
            let s = if self.mode == 0 { &mut self.num } else { &mut self.cnum };
            match i {
                Input::Char(c) if s.chars().count() < 8 => s.push(*c),
                Input::Func(Func::Backspace) => {
                    s.pop();
                }
                Input::Func(Func::Enter) => self.typing = false,
                Input::Func(Func::Exit) => return self.edit(wp),
                Input::Func(Func::Cancel | Func::Esc) => self.typing = false,
                // (Tab and the arrows end the number and move the focus)
                _ if dlg::focus_step(i).is_some() => {
                    self.typing = false;
                    self.focus.key(i, 7);
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        if self.focus.key(i, 7) {
            return Outcome::Keep;
        }
        // Enter or Space on a place: its key; on Cancel: Cancel
        let i = &match (i, self.focus.at) {
            (Input::Func(Func::Enter) | Input::Char(' '), k) if k < 5 => Input::Char(SELECT_KEYS[k]),
            (Input::Func(Func::Enter) | Input::Char(' '), 6) => Input::Func(Func::Cancel),
            (Input::Char(' '), _) => Input::Func(Func::Enter),
            _ => i.clone(),
        };
        match i {
            Input::Char(c) => match c.to_ascii_lowercase() {
                '1' | 'd' => (self.mode, self.typing) = (0, true),
                '2' | 'n' => (self.mode, self.typing) = (1, true),
                'k' => {
                    self.mode = 1;
                    let kind = self.kind.clone();
                    let names = KIND_NAMES.iter().map(|s| s.to_string()).collect();
                    return Outcome::Push(crate::linefill::list_screen("Kind of Box", names, kind.get(), Rc::new(move |_, k| kind.set(k))));
                }
                '3' | 'x' => self.mode = 2,
                '4' | 'p' => self.mode = 3,
                _ => {}
            },
            Input::Func(Func::Enter | Func::Exit) => return self.edit(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        if matches!(self.mode, 0 | 1) && self.typing {
            if self.mode == 0 { self.num.clear() } else { self.cnum.clear() }
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (58.min(g.cols), 14.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Which Box to Edit");
        let mark = |m: usize| if self.mode == m { "(•)" } else { "( )" };
        let mut cursor = None;
        // (the place with the focus: its label in reverse)
        let at = self.focus.at;
        let lit = |g: &mut Grid, cx: usize, cy: usize, label: &str, k: usize| {
            if at == k {
                dlg::label(g, cx, cy, label, true);
            }
        };
        let c = dlg::choice(wp, g, x + 3, y + 2, '1', &format!("{} ~Document Box Number:", mark(0)), false);
        lit(g, x + 6, y + 2, &format!("{} ~Document Box Number:", mark(0)), 0);
        let e = g.text(c + 2, y + 2, &self.num, dlg::BOX);
        if self.typing && self.mode == 0 {
            cursor = Some((e, y + 2));
        }
        dlg::choice(wp, g, x + 3, y + 4, '2', &format!("{} ~Number of Its Kind", mark(1)), false);
        lit(g, x + 6, y + 4, &format!("{} ~Number of Its Kind", mark(1)), 1);
        dlg::choice(wp, g, x + 11, y + 5, 'K', "Kind", false);
        lit(g, x + 14, y + 5, "Kind", 2);
        let e = g.text(x + 22, y + 5, &format!("[{:<16}↕]", KIND_NAMES[self.kind.get().min(4)]), dlg::MN);
        wp.hit(y + 5, x + 14, e, HitAction::Input(Input::Char('k')));
        g.text(x + 14, y + 6, "Number:", dlg::BOX);
        let e = g.text(x + 23, y + 6, &self.cnum, dlg::BOX);
        if self.typing && self.mode == 1 {
            cursor = Some((e, y + 6));
        }
        dlg::choice(wp, g, x + 3, y + 8, '3', &format!("{} Ne~xt Box", mark(2)), false);
        lit(g, x + 6, y + 8, &format!("{} Ne~xt Box", mark(2)), 3);
        dlg::choice(wp, g, x + 3, y + 10, '4', &format!("{} ~Previous Box", mark(3)), false);
        lit(g, x + 6, y + 10, &format!("{} ~Previous Box", mark(3)), 4);
        let b = dlg::button(wp, g, x + w - 22, y + h - 2, "Edit", at < 6, Input::Func(Func::Enter));
        dlg::button(wp, g, b + 2, y + h - 2, "Cancel", at == 6, Input::Func(Func::Cancel));
        let rows = [2, 4, 5, 8, 10];
        g.cursor = cursor.or(Some(match at {
            k if k < 5 => (x + if k == 2 { 14 } else { 6 }, y + rows[k]),
            6 => (b + 3, y + h - 2),
            _ => (x + w - 21, y + h - 2),
        }));
    }
}

#[cfg(test)]
#[path = "gboxdlg_tests.rs"]
mod tests;
