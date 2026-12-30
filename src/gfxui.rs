//! Alt-F9 Graphics: the box menus, the `Definition:` screen, the box
//! `Options:` screen, `Graphics: Horizontal/Vertical Line` and the image
//! editor (move, scale, rotate, mirror, invert, black & white).

use crate::doc::*;
use crate::gfx::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, Wp};

// ------------------------------------------------------------ bottom-line questions

enum AskK {
    Choice(Vec<String>),
    Field(Vec<char>, bool),
}

/// A question on the bottom line of a full-screen form: a numbered
/// choice (`1 Left; 2 Right: 0`) or a typed value.
struct Ask {
    prompt: String,
    k: AskK,
    step: u32,
}

enum Answer {
    Pick(usize),
    Text(String),
}

impl Ask {
    fn choice(step: u32, prompt: &str, items: &[&str]) -> Ask {
        Ask { prompt: prompt.into(), k: AskK::Choice(items.iter().map(|s| s.to_string()).collect()), step }
    }
    fn field(step: u32, prompt: &str, init: &str) -> Ask {
        Ask { prompt: prompt.into(), k: AskK::Field(init.chars().collect(), true), step }
    }

    /// None = still asking; Some(None) = cancelled; Some(Some(a)) = answered.
    fn input(&mut self, i: &Input) -> Option<Option<Answer>> {
        match &mut self.k {
            AskK::Choice(items) => match i {
                Input::Char(c) => {
                    if let Some(d) = c.to_digit(10) {
                        if d >= 1 && d as usize <= items.len() {
                            return Some(Some(Answer::Pick(d as usize - 1)));
                        }
                        return Some(None);
                    }
                    let lc = c.to_ascii_lowercase();
                    let opts: Vec<&str> = items.iter().map(String::as_str).collect();
                    crate::menus::choice_51(&opts, lc).map(|k| Some(Answer::Pick(k)))
                }
                Input::Func(_) => Some(None),
            },
            AskK::Field(buf, fresh) => match i {
                Input::Char(c) => {
                    if *fresh {
                        buf.clear();
                        *fresh = false;
                    }
                    buf.push(*c);
                    None
                }
                Input::Func(Func::Backspace) => {
                    *fresh = false;
                    buf.pop();
                    None
                }
                Input::Func(Func::Enter | Func::Exit | Func::Tab) => Some(Some(Answer::Text(buf.iter().collect()))),
                Input::Func(Func::Cancel | Func::Esc) => Some(None),
                _ => None,
            },
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        let mut c = g.text(0, row, &self.prompt, wp.strong());
        match &self.k {
            AskK::Choice(items) => {
                let opts: Vec<&str> = items.iter().map(String::as_str).collect();
                for (k, it) in crate::menus::choice_letters(&opts).iter().enumerate() {
                    let c0 = c;
                    c = g.text_menu(c, row, &format!("{} {}", k + 1, it), st, wp.theme.bold);
                    let key = char::from_digit((k + 1) as u32 % 10, 10).unwrap_or('0');
                    wp.hit(row, c0, c, HitAction::Input(Input::Char(key)));
                    if k + 1 < items.len() {
                        c = g.text(c, row, "; ", st);
                    }
                }
                c = g.text(c, row, ": ", st);
                g.text(c, row, "0", wp.strong());
                g.cursor = Some((c, row));
            }
            AskK::Field(buf, _) => {
                let s: String = buf.iter().collect();
                let e = g.text(c, row, &s, wp.strong());
                g.cursor = Some((e.min(g.cols - 1), row));
            }
        }
    }
}

fn measure(s: &str, old: i32) -> i32 {
    parse_measure(s).unwrap_or(old)
}

fn item_row(wp: &Wp, g: &mut Grid, row: usize, key: char, label: &str, val: &str, vcol: usize) {
    let st = wp.theme.normal;
    g.text_key(5, row, key, st, wp.theme.bold);
    let end = g.text_mn(9, row, label, st, wp.theme.bold);
    wp.hit(row, 5, end.max(vcol + val.chars().count()), HitAction::Input(Input::Char(key)));
    if label.contains("Number Style") {
        g.text_codes(vcol, row, val, st, wp.strong());
    } else {
        g.text(vcol, row, val, wp.strong());
    }
}

// ------------------------------------------------------------ Alt-F9

pub fn graphics_menu(wp: &mut Wp) {
    // 6.x: 1 Graphics Boxes (the kind of box is chosen there), 2 Graphics Lines, 3 Borders
    if crate::dlg::on() {
        wp.push(
            MenuLine::new(&["Graphics ~Boxes", "Graphics ~Lines", "B~orders", "~Fill Styles..."], |wp, k| match k {
                // (Create, Edit, Numbering, Styles as 6.2 has them: gboxdlg.rs;
                // the lines, borders and fills with their styles: fmtbox62.rs)
                0 => Some(crate::gboxdlg::boxes_menu()),
                1 => Some(crate::fmtbox62::lines62()),
                2 => Some(crate::fmtbox62::borders62()),
                _ => Some(crate::fmtbox62::fill_styles62(wp)),
            })
            .title62("Graphics"),
        );
        return;
    }
    // (7 Borders is not in 5.1: paragraph and page borders, borders.rs)
    // (8 Box Styles neither: the styles of 6.x, button boxes among them)
    wp.push(MenuLine::new(&["~Figure", "~Table Box", "Text ~Box", "~User Box", "~Line", "~Equation", "B~orders", "Box St~yles"], |wp, k| match k {
        4 => Some(line_menu()),
        6 => Some(crate::borders::menu()),
        7 => Some(box_styles(wp)),
        _ => {
            let kind = [BoxKind::Figure, BoxKind::Table, BoxKind::Text, BoxKind::User, BoxKind::User, BoxKind::Equation][k];
            Some(box_menu(kind))
        }
    }));
}

/// Graphics, Box Styles: a new box based on a style; the document's own
/// styles (gboxui.rs).
pub(crate) fn box_styles(wp: &mut Wp) -> Box<dyn Screen> {
    crate::gboxui::styles_screen(wp, "Figure", Some(std::rc::Rc::new(|wp: &mut Wp, name: String| {
        if let Some(b) = crate::gbox::new_from_style(&wp.ed_ref().doc, &name) {
            // (the Box Styles screen below the list has done its work)
            wp.screens.pop();
            wp.push(crate::gboxdlg::editor(b, None));
        }
    })))
}

/// The number of the next box of a kind (`[New Fig Num:n]`).
pub(crate) fn new_number(kind: BoxKind) -> Box<dyn Screen> {
    Prompt::new(&format!("{} number?", kind.name()), "1", move |wp, s| {
        let n: u32 = s?.trim().parse().ok().filter(|n| *n > 0)?;
        wp.ed().insert_code(Code::BoxNewNum(kind, n));
        wp.after_edit();
        None
    })
}

/// The box options of a kind (`[Fig Opt]`), from those in effect here.
pub(crate) fn options_screen(wp: &Wp, kind: BoxKind) -> Box<dyn Screen> {
    let cur = wp.ed_ref().cursor;
    let o = wp.ed_ref().doc.els[..cur]
        .iter()
        .rev()
        .find_map(|e| match e {
            El::Code(Code::BoxOpt(o)) if o.kind == kind => Some((**o).clone()),
            _ => None,
        })
        .unwrap_or_else(|| BoxOpts::default_for(kind));
    Box::new(OptScreen { o, ask: None, queue: vec![] })
}

pub(crate) fn box_menu(kind: BoxKind) -> Box<dyn Screen> {
    let name = kind.name();
    MenuLine::new(&["~Create", "~Edit", "~New Number", "~Options"], move |wp, k| match k {
        // (no box in Initial Codes, as in 5.1)
        0 if crate::subedit::ignores_in_initial_codes(wp) => None,
        0 => Some(crate::gboxdlg::editor(new_box(wp, kind), None)),
        1 => {
            let list = boxes_of(&wp.ed_ref().doc, kind);
            let cur = wp.ed_ref().cursor;
            let dflt = list.iter().find(|(i, _)| *i >= cur).or(list.last()).map(|x| x.1.clone()).unwrap_or_else(|| "1".into());
            Some(Prompt::new(&format!("{name} number?"), &dflt, move |wp, s| {
                let s = s?;
                let list = boxes_of(&wp.ed_ref().doc, kind);
                let Some(&(idx, _)) = list.iter().find(|(_, n)| n.eq_ignore_ascii_case(s.trim())) else {
                    wp.flash(&format!("ERROR: {name} not found"));
                    return None;
                };
                let El::Code(Code::GBox(b)) = &wp.ed_ref().doc.els[idx] else { return None };
                let b = (**b).clone();
                wp.ed().cursor = idx + 1;
                Some(crate::gboxdlg::editor(b, Some(idx)))
            }) as Box<dyn Screen>)
        }
        2 => Some(new_number(kind)),
        _ => Some(options_screen(wp, kind)),
    })
    .prefix(&format!("{name}: "))
}

/// A new box with WP's defaults; an equation spans the margins.
pub(crate) fn new_box(wp: &Wp, kind: BoxKind) -> GBox {
    let mut b = GBox::new(kind);
    if !crate::dlg::on() {
        (b.x.flow, b.x.out) = (crate::gbox::Flow::Left, true);
    }
    if kind == BoxKind::Equation {
        let d = &wp.ed_ref().doc;
        b.width = d.init.page_width - d.init.left - d.init.right;
    }
    if kind != BoxKind::Figure {
        b.caption = vec![];
    }
    b
}

/// Put a new box at the cursor, or the edited box in place of the one at
/// element `target` (the Definition screen and the 6.2 box editor).
pub(crate) fn put_box(wp: &mut Wp, b: GBox, target: Option<usize>) {
    let code = Code::GBox(Box::new(b));
    let e = wp.ed();
    match target {
        Some(idx) if idx < e.doc.els.len() => {
            e.delete_range(idx, idx + 1, false);
            e.cursor = idx;
            e.insert_code(code);
        }
        _ => e.insert_code(code),
    }
    wp.after_edit();
}

/// Filename of a box: a picture, an equation or text from the file `s`;
/// a name that is no file may be a built-in picture.
pub(crate) fn read_file_into(wp: &mut Wp, b: &mut GBox, s: &str) {
    let s = s.trim().to_string();
    if s.is_empty() {
        return;
    }
    let p = wp.resolve_path(&s);
    match std::fs::read(&p) {
        Ok(bytes) => {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(s.clone());
            // PCX, TIFF, TGA, CGM, WMF, EPS … are kept as PNG
            if let Some(img) = crate::pict::import(&name, &bytes) {
                b.set_image(&name, img);
            } else if let Some(f) = crate::pict::unread(&bytes) {
                wp.flash(&format!("ERROR: {f} pictures are not read -- save the drawing as WMF or PNG"));
            } else if b.kind == BoxKind::Equation {
                b.equation = String::from_utf8_lossy(&bytes).replace(['\r', '\n'], " ");
                b.contents = Contents::Equation;
                b.file = name.to_uppercase();
            } else if let Ok(d) = crate::fileio::load(&p) {
                b.text = d.els;
                b.contents = Contents::Text;
                b.file = name.to_uppercase();
                b.auto |= 1;
            } else {
                wp.flash("ERROR: Incorrect format");
            }
        }
        // no such file: a built-in picture of that name
        Err(_) => match crate::clipart::name_of(&s).and_then(|n| Some((n, crate::clipart::get(n)?))) {
            Some((n, d)) => b.set_image(n, d),
            None => wp.flash(&format!("ERROR: File not found -- {s}")),
        },
    }
}

// ------------------------------------------------------------ Definition screen

pub struct DefScreen {
    b: GBox,
    target: Option<usize>,
    ask: Option<Ask>,
    queue: Vec<u32>,
    /// the box as a screen of the extras (gboxui.rs) left it
    picked: std::rc::Rc<std::cell::RefCell<Option<GBox>>>,
}

const S_FILE: u32 = 1;
const S_CONTENTS: u32 = 2;
const S_ANCHOR: u32 = 4;
const S_VPOS: u32 = 5;
const S_VSET: u32 = 51;
const S_HPOS: u32 = 6;
const S_SKIP: u32 = 41;
const S_HMARGIN: u32 = 61;
const S_COLS: u32 = 63;
const S_HSET: u32 = 62;
const S_SIZE: u32 = 7;
const S_WIDTH: u32 = 71;
const S_HEIGHT: u32 = 72;
const S_WRAP: u32 = 8;

impl DefScreen {
    pub fn new(b: GBox, target: Option<usize>) -> DefScreen {
        DefScreen { b, target, ask: None, queue: vec![], picked: Default::default() }
    }

    /// The box as it is being defined.
    pub fn gbox(&self) -> GBox {
        self.picked.borrow().clone().unwrap_or_else(|| self.b.clone())
    }

    /// The extras from 6.x on free letters: A attach and position,
    /// L text flow, B border and fill, U the border of the style again,
    /// N caption options, P content options, Y box style.
    fn extra(&mut self, wp: &mut Wp, c: char) -> Option<Outcome> {
        use crate::gboxui as ui;
        let picked = self.picked.clone();
        let done: crate::linefill::Done<GBox> = std::rc::Rc::new(move |_, b| *picked.borrow_mut() = Some(b));
        let b = &self.b;
        Some(Outcome::Push(match c {
            'a' => ui::position_screen(wp, b, done),
            'l' => ui::flow_screen(wp, b, done),
            'b' => ui::border_screen(wp, b, self.target, done),
            'n' => ui::caption_screen(wp, b, self.target, done),
            'p' => ui::content_screen(wp, b, done),
            'y' => {
                let b0 = b.clone();
                ui::styles_screen(wp, &ui::style_shown(b), Some(std::rc::Rc::new(move |wp: &mut Wp, name: String| {
                    let mut b = b0.clone();
                    if crate::gbox::base_on(&wp.ed_ref().doc, &mut b, &name) {
                        done(wp, b);
                    }
                })))
            }
            'u' => {
                self.b.x.deco = None;
                return Some(Outcome::Keep);
            }
            _ => return None,
        }))
    }

    fn commit(self, wp: &mut Wp) {
        put_box(wp, self.b, self.target);
    }

    fn start(&mut self, step: u32) {
        let b = &self.b;
        self.ask = Some(match step {
            S_FILE => Ask::field(S_FILE, if crate::dlg::extras() { "Enter filename (F5 = Built-in pictures): " } else { "Enter filename: " }, &b.file),
            S_CONTENTS => Ask::choice(S_CONTENTS, "Contents: ", &["None", "Graphic", "Text", "Equation"]),
            S_ANCHOR => Ask::choice(S_ANCHOR, "Anchor Type: ", &["Paragraph", "Page", "Character"]),
            S_SKIP => Ask::field(S_SKIP, "Number of pages to skip: ", &b.x.skip.to_string()),
            S_COLS => {
                let (a, z) = b.x.cols;
                Ask::field(S_COLS, "Enter column(s): ", &if z > a { format!("{a}-{z}") } else { a.max(1).to_string() })
            }
            S_VPOS => match b.anchor {
                Anchor::Para => {
                    let v = if let VPos::Set(v) = b.vpos { v } else { 0 };
                    Ask::field(S_VSET, "Offset from top of paragraph: ", &fmt_inches(v))
                }
                Anchor::Page => Ask::choice(S_VPOS, "Vertical Position: ", &["Full Page", "Top", "Center", "Bottom", "Set Position"]),
                Anchor::Char => Ask::choice(S_VPOS, "Character Box Alignment: ", &["Top", "Center", "Bottom", "Baseline"]),
            },
            S_VSET => {
                let v = if let VPos::Set(v) = b.vpos { v } else { 0 };
                Ask::field(S_VSET, "Offset from top of page: ", &fmt_inches(v))
            }
            S_HPOS => match b.anchor {
                Anchor::Page => Ask::choice(S_HPOS, "Horizontal Position: ", &["Margins", "Columns", "Set Position"]),
                _ => Ask::choice(S_HMARGIN, "Horizontal Position: ", &["Left", "Right", "Center", "Full"]),
            },
            S_HMARGIN => Ask::choice(S_HMARGIN, "Horizontal Position: ", &["Left", "Right", "Center", "Full"]),
            S_HSET => {
                let v = if let HPos::Set(v) = b.hpos { v } else { 1200 };
                Ask::field(S_HSET, "Offset from left of page: ", &fmt_inches(v))
            }
            S_SIZE => Ask::choice(S_SIZE, "", &["Set ~Width/Auto Height", "Set ~Height/Auto Width", "Set ~Both", "Auto Both"]),
            S_WIDTH => Ask::field(S_WIDTH, "Width = ", &fmt_inches(b.width)),
            S_HEIGHT => Ask::field(S_HEIGHT, "Height = ", &fmt_inches(b.height)),
            _ => Ask::choice(S_WRAP, "Wrap Text Around Box: ", &["Yes", "No"]),
        });
    }

    fn next(&mut self) {
        if let Some(s) = (!self.queue.is_empty()).then(|| self.queue.remove(0)) {
            self.start(s);
        }
    }

    fn apply(&mut self, wp: &mut Wp, step: u32, a: Answer) {
        let b = &mut self.b;
        match (step, a) {
            (S_FILE, Answer::Text(s)) => read_file_into(wp, b, &s),
            (S_CONTENTS, Answer::Pick(k)) => {
                b.contents = [Contents::Empty, Contents::Image, Contents::Text, Contents::Equation][k];
            }
            (S_ANCHOR, Answer::Pick(k)) => {
                b.anchor = [Anchor::Para, Anchor::Page, Anchor::Char][k];
                b.vpos = match b.anchor {
                    Anchor::Para => VPos::Set(0),
                    Anchor::Page => VPos::Top,
                    Anchor::Char => VPos::Baseline,
                };
                if b.anchor == Anchor::Char && b.hpos == HPos::Full {
                    b.hpos = HPos::Right;
                }
                if b.anchor != Anchor::Page {
                    b.x.skip = 0;
                } else if b.x.out {
                    self.queue.insert(0, S_SKIP);
                }
            }
            (S_SKIP, Answer::Text(s)) => b.x.skip = s.trim().parse().unwrap_or(b.x.skip).min(255),
            (S_COLS, Answer::Text(s)) => {
                // one column, or the first and the last: `1-2`
                let mut n = s.split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse::<u8>().ok()).filter(|n| *n > 0);
                if let Some(a) = n.next() {
                    b.x.cols = (a, n.next().unwrap_or(a).max(a));
                }
            }
            (S_VPOS, Answer::Pick(k)) => {
                if b.anchor == Anchor::Char {
                    b.vpos = [VPos::Top, VPos::Center, VPos::Bottom, VPos::Baseline][k];
                } else if k == 4 {
                    self.queue.insert(0, S_VSET);
                } else {
                    b.vpos = [VPos::Full, VPos::Top, VPos::Center, VPos::Bottom][k];
                }
            }
            (S_VSET, Answer::Text(s)) => {
                let old = if let VPos::Set(v) = b.vpos { v } else { 0 };
                b.vpos = VPos::Set(measure(&s, old));
            }
            (S_HPOS, Answer::Pick(k)) => match k {
                0 | 1 => {
                    b.x.hcol = k == 1;
                    self.queue.insert(0, S_HMARGIN);
                    if k == 1 && b.x.out {
                        self.queue.insert(0, S_COLS);
                    } else {
                        b.x.cols = (0, 0);
                    }
                }
                _ => {
                    (b.x.hcol, b.x.cols) = (false, (0, 0));
                    self.queue.insert(0, S_HSET);
                }
            },
            (S_HMARGIN, Answer::Pick(k)) => {
                b.hpos = [HPos::Left, HPos::Right, HPos::Center, HPos::Full][k];
            }
            (S_HSET, Answer::Text(s)) => {
                let old = if let HPos::Set(v) = b.hpos { v } else { 1200 };
                b.hpos = HPos::Set(measure(&s, old));
            }
            (S_SIZE, Answer::Pick(k)) => {
                b.auto = [1, 2, 0, 3][k];
                match k {
                    0 => self.queue.insert(0, S_WIDTH),
                    1 => self.queue.insert(0, S_HEIGHT),
                    2 => {
                        self.queue.insert(0, S_HEIGHT);
                        self.queue.insert(0, S_WIDTH);
                    }
                    _ => b.auto_height(),
                }
            }
            (S_WIDTH, Answer::Text(s)) => {
                b.width = measure(&s, b.width).max(120);
                if b.hpos == HPos::Full {
                    b.hpos = HPos::Right;
                }
                b.auto_height();
            }
            (S_HEIGHT, Answer::Text(s)) => {
                b.height = measure(&s, b.height).max(120);
                b.auto_height();
            }
            (S_WRAP, Answer::Pick(k)) => b.wrap = k == 0,
            _ => {}
        }
    }

    fn size_text(&self, wp: &Wp) -> String {
        let b = &self.b;
        let (w, h) = if text_width_auto(b) {
            // (5.1 shows the size the text gives the box)
            let (doc, at) = (&wp.ed_ref().doc, self.target.unwrap_or(wp.ed_ref().cursor));
            frame_size(doc, b, &opts_before(&doc.els, at, b.kind), 0, 0, wp.ed_ref().metrics())
        } else {
            (b.width, b.height)
        };
        let (w, h) = (fmt_inches(w), fmt_inches(h));
        let wide = if b.auto & 2 != 0 { "(wide)" } else { "wide" };
        let high = if b.auto & 1 != 0 { "(high)" } else { "high" };
        let w = if b.anchor != Anchor::Char && b.hpos == HPos::Full { "Full".to_string() } else { w };
        format!("{w} {wide} x {h} {high}")
    }
}

impl Screen for DefScreen {
    fn full_screen(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(b) = self.picked.borrow_mut().take() {
            self.b = b;
        }
        if let Some(ask) = &mut self.ask {
            // F5 at the Filename prompt: the built-in pictures
            if ask.step == S_FILE && matches!(i, Input::Func(Func::List)) && crate::dlg::extras() {
                let mut me = std::mem::replace(self, DefScreen::new(GBox::new(BoxKind::Figure), None));
                me.ask = None;
                return Outcome::Replace(crate::clipart::pick(move |_, r| {
                    match r {
                        Some((name, data)) => {
                            me.b.set_image(&name, data);
                            me.next();
                        }
                        None => me.queue.clear(),
                    }
                    Some(Box::new(me))
                }));
            }
            if let Some(res) = ask.input(i) {
                let step = ask.step;
                self.ask = None;
                match res {
                    Some(a) => {
                        self.apply(wp, step, a);
                        self.next();
                    }
                    None => self.queue.clear(),
                }
            }
            return Outcome::Keep;
        }
        // 5.1: Alt-F9 here asks for another kind of box for this one, as 5.1
        // does (measured); a key that is no choice comes back here
        if *i == Input::Func(Func::Graphics) && !crate::dlg::on() {
            let (picked, b) = (self.picked.clone(), self.b.clone());
            return Outcome::Push(MenuLine::new(&["~Figure", "~Table Box", "Text ~Box", "~User Box", "~Equation"], move |_wp, k| {
                let mut b = b;
                b.kind = BoxKind::ALL[k.min(4)];
                *picked.borrow_mut() = Some(b);
                None
            }));
        }
        let c = match i {
            Input::Char(c) => c.to_ascii_lowercase(),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Exit | Func::Enter) => {
                let me = std::mem::replace(self, DefScreen::new(GBox::new(BoxKind::Figure), None));
                me.commit(wp);
                return Outcome::Close;
            }
            _ => return Outcome::Keep,
        };
        if crate::dlg::extras() {
            if let Some(o) = self.extra(wp, c) {
                return o;
            }
        }
        let key = match c {
            'f' => '1',
            'o' => '2',
            'c' => '3',
            't' => '4',
            'v' => '5',
            'h' => '6',
            's' => '7',
            'w' => '8',
            'e' => '9',
            x => x,
        };
        match key {
            '0' | ' ' => {
                let me = std::mem::replace(self, DefScreen::new(GBox::new(BoxKind::Figure), None));
                me.commit(wp);
                return Outcome::Close;
            }
            '1' => self.start(S_FILE),
            '2' => self.start(S_CONTENTS),
            '4' => self.start(S_ANCHOR),
            '5' => self.start(S_VPOS),
            '6' => {
                if self.b.anchor != Anchor::Char {
                    self.start(S_HPOS)
                }
            }
            '7' => self.start(S_SIZE),
            '8' => self.start(S_WRAP),
            '3' => {
                let mut b = self.b.clone();
                let target = self.target;
                let els = if b.caption.is_empty() { vec![El::Code(Code::BoxNum)] } else { std::mem::take(&mut b.caption) };
                crate::subedit::open(wp, "Box Caption", els, false, move |wp, els| {
                    b.caption = els;
                    wp.push(Box::new(DefScreen::new(b, target)));
                });
                return Outcome::Close;
            }
            '9' => {
                let b = self.b.clone();
                let target = self.target;
                match b.contents {
                    Contents::Image => return Outcome::Replace(Box::new(ImageEdit::new(b, target))),
                    Contents::Equation => {
                        // the Equation Editor (eqedit.rs): F7 keeps the text, Cancel the old one
                        let src = b.equation.clone();
                        let mut b2 = b;
                        return Outcome::Replace(crate::eqedit::editor(&src, move |_wp, s| {
                            if let Some(s) = s {
                                b2.equation = s;
                            }
                            Some(Box::new(DefScreen::new(b2, target)))
                        }));
                    }
                    _ => {
                        let mut b2 = b;
                        let els = std::mem::take(&mut b2.text);
                        crate::subedit::open(wp, "Box", els, false, move |wp, els| {
                            b2.text = els;
                            b2.contents = Contents::Text;
                            wp.push(Box::new(DefScreen::new(b2, target)));
                        });
                        return Outcome::Close;
                    }
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        let shown = self.gbox();
        let b = &shown;
        g.text(0, 0, &format!("Definition: {}", if crate::dlg::extras() { crate::gboxui::style_shown(b) } else { b.kind.name().to_string() }), wp.strong());
        let anchor = match b.anchor {
            Anchor::Para => "Paragraph".into(),
            Anchor::Page if b.x.skip > 0 => format!("Page, Skip {} page(s)", b.x.skip),
            Anchor::Page => "Page".into(),
            Anchor::Char => "Character".into(),
        };
        let vpos = match b.vpos {
            VPos::Full => "Full Page".into(),
            VPos::Top => "Top".into(),
            VPos::Center => "Center".into(),
            VPos::Bottom => "Bottom".into(),
            VPos::Baseline => "Baseline".into(),
            VPos::Set(v) => fmt_inches(v),
        };
        let hpos = if b.anchor == Anchor::Char {
            String::new()
        } else {
            let s = match b.hpos {
                HPos::Left => "Left".into(),
                HPos::Right => "Right".into(),
                HPos::Center => "Center".into(),
                HPos::Full => "Full".into(),
                HPos::Set(v) => format!("Set Position {}", fmt_inches(v)),
            };
            if b.anchor == Anchor::Page && !matches!(b.hpos, HPos::Set(_)) {
                match b.x.cols {
                    _ if !b.x.hcol => format!("Margin, {s}"),
                    (0, _) => format!("Column, {s}"),
                    (a, z) if z > a => format!("Column(s) {a}-{z}, {s}"),
                    (a, _) => format!("Column(s) {a}, {s}"),
                }
            } else { s }
        };
        let cap = crate::reveal::preview(&expand_caption(&b.caption, &BoxOpts::default_for(b.kind), "1"));
        let contents = if b.contents == Contents::Image && b.data.is_none() { "Graphic on Disk" } else { b.contents.name() };
        let rows: [(char, &str, String); 9] = [
            ('1', "~Filename", b.file.clone()),
            ('2', "C~ontents", contents.into()),
            ('3', "~Caption", cap),
            ('4', "Anchor ~Type", anchor),
            ('5', "~Vertical Position", vpos),
            ('6', "~Horizontal Position", hpos),
            ('7', "~Size", self.size_text(wp)),
            ('8', "~Wrap Text Around Box", if b.wrap { "Yes".into() } else { "No".into() }),
            ('9', "~Edit", String::new()),
        ];
        for (k, (key, label, val)) in rows.iter().enumerate() {
            let v: String = val.chars().take(g.cols.saturating_sub(35)).collect();
            item_row(wp, g, 2 + 2 * k, *key, label, &v, 34);
        }
        // (from 6.x, on free letters)
        if crate::dlg::extras() && g.rows >= 24 {
            let doc = &wp.ed_ref().doc;
            let flow = format!("{}{}", b.flow().name().trim_start_matches("On "), if b.x.contour { ", Contour" } else { "" });
            let border = match &b.x.deco {
                Some(d) => crate::linefill::deco_text_in(&doc.line_defs, d),
                None => "(of the style)".into(),
            };
            let cap = match &b.x.cap {
                Some(c) => format!("{}, {}{}", ["Below", "Above", "Left", "Right"][c.side.min(3) as usize], ["Outside", "Inside", "On Border"][c.place.min(2) as usize], if c.rot != 0 { format!(", {}°", c.rot) } else { String::new() }),
                None => "(of the style)".into(),
            };
            let content = if b.x.ch == 0 && b.x.cv == 0 && !b.x.stretch { String::new() } else { format!("{}/{}{}", ["-", "Left", "Center", "Right"][b.x.ch.min(3) as usize], ["-", "Top", "Center", "Bottom"][b.x.cv.min(3) as usize], if b.x.stretch { ", stretched" } else { "" }) };
            let more: [(char, &str, String); 6] = [
                ('A', "~Attach To", b.attach().name().into()),
                ('L', "Text F~low", flow),
                ('B', "~Border/Fill", border),
                ('N', "Captio~n", cap),
                ('Y', "Box St~yle", crate::gboxui::style_shown(b)),
                ('P', "Content ~Pos", content),
            ];
            for (k, (key, label, val)) in more.iter().enumerate() {
                let (row, col) = (20 + k / 2, if k % 2 == 0 { 5 } else { 42 });
                g.text_key(col, row, *key, st, wp.theme.bold);
                let end = g.text_mn(col + 4, row, label, st, wp.theme.bold);
                let v: String = val.chars().take((if k % 2 == 0 { 41usize } else { g.cols }).saturating_sub(end + 2)).collect();
                let e2 = g.text(end + 2, row, &v, wp.strong());
                wp.hit(row, col, e2.max(end), HitAction::Input(Input::Char(*key)));
            }
        }
        match &self.ask {
            Some(a) => a.draw(wp, g),
            None => {
                let c = g.text(0, g.rows - 1, "Selection: 0", wp.strong());
                g.cursor = Some((c - 1, g.rows - 1));
            }
        }
    }
}

// ------------------------------------------------------------ Options screen

pub struct OptScreen {
    o: BoxOpts,
    ask: Option<Ask>,
    queue: Vec<u32>,
}

const BORDERS: [&str; 7] = BORDER_NAMES;

impl OptScreen {
    fn start(&mut self, step: u32) {
        let o = &self.o;
        let sides = ["Left", "Right", "Top", "Bottom"];
        self.ask = Some(match step {
            10..=13 => Ask::choice(step, "", &BORDERS),
            20..=23 => Ask::field(step, &format!("Outside Border Space - {}: ", sides[(step - 20) as usize]), &fmt_inches(o.outside[(step - 20) as usize])),
            30..=33 => Ask::field(step, &format!("Inside Border Space - {}: ", sides[(step - 30) as usize]), &fmt_inches(o.inside[(step - 30) as usize])),
            4 | 5 => Ask::choice(step, "", &["O~ff", NUM_NAMES[1], NUM_NAMES[2], NUM_NAMES[3]]),
            6 => Ask::field(6, "Caption Number Style: ", &o.cap_style),
            7 => Ask::choice(7, "Caption Position: ", &["Below Box", "Above Box"]),
            71 => Ask::choice(71, "Caption: ", &["Outside of Border", "Inside of Border"]),
            8 => Ask::field(8, "Minimum Offset from Paragraph: ", &fmt_inches(o.min_offset)),
            _ => Ask::field(9, "Gray Shading (% of black): ", &o.gray.to_string()),
        });
    }

    fn apply(&mut self, step: u32, a: Answer) {
        let o = &mut self.o;
        match (step, a) {
            (10..=13, Answer::Pick(k)) => o.border[(step - 10) as usize] = k as u8,
            (20..=23, Answer::Text(s)) => o.outside[(step - 20) as usize] = measure(&s, o.outside[(step - 20) as usize]).max(0),
            (30..=33, Answer::Text(s)) => o.inside[(step - 30) as usize] = measure(&s, o.inside[(step - 30) as usize]).max(0),
            (4, Answer::Pick(k)) => o.num1 = k as u8,
            (5, Answer::Pick(k)) => o.num2 = k as u8,
            (6, Answer::Text(s)) => o.cap_style = s,
            (7, Answer::Pick(k)) => o.cap_pos = k as u8,
            (71, Answer::Pick(k)) => o.cap_inside = k == 1,
            (8, Answer::Text(s)) => o.min_offset = measure(&s, o.min_offset).max(0),
            (9, Answer::Text(s)) => o.gray = s.trim().trim_end_matches('%').parse::<u32>().unwrap_or(o.gray as u32).min(100) as u8,
            _ => {}
        }
    }
}

impl Screen for OptScreen {
    fn full_screen(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(ask) = &mut self.ask {
            if let Some(res) = ask.input(i) {
                let step = ask.step;
                self.ask = None;
                match res {
                    Some(a) => {
                        self.apply(step, a);
                        if let Some(s) = (!self.queue.is_empty()).then(|| self.queue.remove(0)) {
                            self.start(s);
                        }
                    }
                    None => self.queue.clear(),
                }
            }
            return Outcome::Keep;
        }
        let c = match i {
            Input::Char(c) => c.to_ascii_lowercase(),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Exit | Func::Enter) => '0',
            // (5.1: any other key leaves as Space, measured: Alt-F9, Ctrl-F4)
            _ if crate::screens::leaves_51(i) => ' ',
            _ => return Outcome::Keep,
        };
        match c {
            '0' | ' ' => {
                wp.ed().insert_code(Code::BoxOpt(Box::new(self.o.clone())));
                wp.after_edit();
                return Outcome::Close;
            }
            '1' | 'b' => {
                self.queue = vec![11, 12, 13];
                self.start(10);
            }
            '2' | 'o' => {
                self.queue = vec![21, 22, 23];
                self.start(20);
            }
            '3' | 'i' => {
                self.queue = vec![31, 32, 33];
                self.start(30);
            }
            '4' | 'f' => self.start(4),
            '5' | 's' => self.start(5),
            '6' | 'c' => self.start(6),
            '7' | 'p' => {
                self.queue = vec![71];
                self.start(7);
            }
            '8' | 'm' => self.start(8),
            '9' | 'g' => self.start(9),
            // (5.1: a letter that is no choice leaves as Space, measured)
            _ if !crate::dlg::on() => return self.input(wp, &Input::Char(' ')),
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        let o = &self.o;
        g.text(0, 0, &format!("Options: {}", o.kind.name()), wp.strong());
        let sides = ["Left", "Right", "Top", "Bottom"];
        let mut row = 2;
        let vcol = 40;
        let groups: [(char, &str, Vec<String>); 3] = [
            ('1', "~Border Style", o.border.iter().map(|b| BORDER_NAMES[(*b as usize).min(6)].to_string()).collect()),
            ('2', "~Outside Border Space", o.outside.iter().map(|v| fmt_inches(*v)).collect()),
            ('3', "~Inside Border Space", o.inside.iter().map(|v| fmt_inches(*v)).collect()),
        ];
        for (key, label, vals) in groups.iter() {
            item_row(wp, g, row, *key, label, "", vcol);
            row += 1;
            for (k, s) in sides.iter().enumerate() {
                g.text(14, row, s, st);
                g.text(vcol, row, &vals[k], wp.strong());
                row += 1;
            }
        }
        let cap_pos = format!("{} box, {} borders", if o.cap_pos == 1 { "Above" } else { "Below" }, if o.cap_inside { "Inside" } else { "Outside" });
        let rest: [(char, &str, String); 6] = [
            ('4', "~First Level Numbering Method", NUM_NAMES[(o.num1 as usize).min(3)].into()),
            ('5', "~Second Level Numbering Method", NUM_NAMES[(o.num2 as usize).min(3)].into()),
            ('6', "~Caption Number Style", o.cap_style.clone()),
            ('7', "~Position of Caption", cap_pos),
            ('8', "~Minimum Offset from Paragraph", fmt_inches(o.min_offset)),
            ('9', "~Gray Shading (% of black)", format!("{}%", o.gray)),
        ];
        for (key, label, val) in rest.iter() {
            if row + 1 >= g.rows {
                break;
            }
            item_row(wp, g, row, *key, label, val, vcol);
            row += 1;
        }
        match &self.ask {
            Some(a) => a.draw(wp, g),
            None => {
                let c = g.text(0, g.rows - 1, "Selection: 0", wp.strong());
                g.cursor = Some((c - 1, g.rows - 1));
            }
        }
    }
}

// ------------------------------------------------------------ lines

pub(crate) fn line_menu() -> Box<dyn Screen> {
    MenuLine::new(&["~Horizontal", "~Vertical", "Edit Line: H~orizontal", "Edit Line: V~ertical"], |wp, k| {
        let vertical = k % 2 == 1;
        if k < 2 {
            let d = &wp.ed_ref().doc;
            let fs = wp.ed_ref().format_state_at(wp.ed_ref().cursor);
            let len = if vertical { d.init.page_height - d.init.top - d.init.bottom } else { d.init.page_width - fs.left - fs.right };
            return Some(Box::new(LineScreen { l: GLine::new(vertical, len), target: None, ask: None, picked: Default::default() }) as Box<dyn Screen>);
        }
        let e = wp.ed_ref();
        let is = |el: &El| matches!(el, El::Code(Code::GLine(l)) if l.vertical == vertical);
        let found = e.doc.els[..e.cursor].iter().rposition(is).or_else(|| e.doc.els[e.cursor..].iter().position(is).map(|p| p + e.cursor));
        let Some(idx) = found else {
            wp.flash(&format!("ERROR: {} line not found", if vertical { "Vertical" } else { "Horizontal" }));
            return None;
        };
        let El::Code(Code::GLine(l)) = &e.doc.els[idx] else { return None };
        Some(Box::new(LineScreen { l: l.clone(), target: Some(idx), ask: None, picked: Default::default() }) as Box<dyn Screen>)
    })
    .prefix("Create Line: ")
    .title62("Graphics Lines")
}

/// 6.2, Alt-F9, Graphics Lines, Create: the box Create Graphics Line
/// (its Line Orientation the direction).
pub(crate) fn create_line62() -> Box<dyn Screen> {
    // (the box Create Graphics Line of 6.2, gline62.rs)
    crate::ibox62::later(|wp| crate::gline62::line_box(wp, None))
}

/// 6.2, Alt-F9, Graphics Lines, Edit: the line nearest before the cursor
/// (else the first after it), horizontal or vertical.
pub(crate) fn edit_nearest_line(wp: &mut Wp) -> Option<Box<dyn Screen>> {
    let e = wp.ed_ref();
    let is = |el: &El| matches!(el, El::Code(Code::GLine(_)));
    let found = e.doc.els[..e.cursor].iter().rposition(is).or_else(|| e.doc.els[e.cursor..].iter().position(is).map(|p| p + e.cursor));
    let Some(idx) = found else {
        wp.flash("ERROR: Graphics line not found");
        return None;
    };
    let El::Code(Code::GLine(l)) = &e.doc.els[idx] else { return None };
    if crate::dlg::on() {
        return Some(crate::gline62::line_box(wp, Some(idx)));
    }
    Some(Box::new(LineScreen { l: l.clone(), target: Some(idx), ask: None, picked: Default::default() }))
}

/// Open the line screen for the graphics line at element `idx` of the
/// document; false when there is no line there.
pub fn edit_line_at(wp: &mut Wp, idx: usize) -> bool {
    let Some(El::Code(Code::GLine(l))) = wp.ed_ref().doc.els.get(idx) else { return false };
    // (6.2: the box Edit Graphics Line)
    if crate::dlg::on() {
        let s = crate::gline62::line_box(wp, Some(idx));
        wp.push(s);
        return true;
    }
    let s = LineScreen { l: l.clone(), target: Some(idx), ask: None, picked: Default::default() };
    wp.push(Box::new(s));
    true
}

pub struct LineScreen {
    l: GLine,
    target: Option<usize>,
    ask: Option<Ask>,
    /// the line style and colour chosen on the screen of 6 (linefill.rs)
    picked: std::rc::Rc<std::cell::Cell<Option<crate::linefill::Pen>>>,
}

impl LineScreen {
    fn start(&mut self, step: u32) {
        let l = &self.l;
        self.ask = Some(match (step, l.vertical) {
            (1, false) => Ask::choice(1, "Horizontal Position: ", &["Left", "Right", "Center", "Full", "Set Position"]),
            (1, true) => Ask::choice(1, "Horizontal Position: ", &["Left", "Right", "Between Columns", "Set Position"]),
            (11, _) => Ask::field(11, "Offset from left of page: ", &fmt_inches(l.x)),
            (2, false) => Ask::choice(2, "Vertical Position: ", &["Baseline", "Set Position"]),
            (2, true) => Ask::choice(2, "Vertical Position: ", &["Full Page", "Top", "Center", "Bottom", "Set Position"]),
            (21, _) => Ask::field(21, "Offset from top of page: ", &fmt_inches(l.y)),
            (3, _) => Ask::field(3, "Length of Line: ", &fmt_inches(l.length)),
            (4, _) => Ask::field(4, "Width of Line: ", &fmt_fine(l.width)),
            (8, _) => Ask::field(8, "Spacing beside the line: ", &fmt_inches(l.space)),
            _ => Ask::field(5, "Gray Shading (% of black): ", &l.gray.to_string()),
        });
    }

    /// Returns a follow-up step.
    fn apply(&mut self, step: u32, a: Answer) -> Option<u32> {
        let l = &mut self.l;
        match (step, a) {
            (1, Answer::Pick(k)) => {
                let set = if l.vertical { 3 } else { 4 };
                l.halign = (k as u8).min(set);
                l.centered = false;
                if l.halign == set {
                    return Some(11);
                }
            }
            (11, Answer::Text(s)) => l.x = measure(&s, l.x),
            (2, Answer::Pick(k)) => {
                l.valign = if l.vertical { k as u8 } else if k == 0 { 0 } else { 4 };
                if l.valign == 4 {
                    return Some(21);
                }
            }
            (21, Answer::Text(s)) => l.y = measure(&s, l.y),
            (3, Answer::Text(s)) => l.length = measure(&s, l.length).max(0),
            (4, Answer::Text(s)) => l.width = measure(&s, l.width).max(1),
            (8, Answer::Text(s)) => l.space = measure(&s, l.space).clamp(0, 6000),
            (5, Answer::Text(s)) => l.gray = s.trim().trim_end_matches('%').parse::<u32>().unwrap_or(l.gray as u32).min(100) as u8,
            _ => {}
        }
        None
    }
}

impl LineScreen {
    /// The pen chosen on the screen of 6: a new line style brings its
    /// thickness.
    fn take_picked(&mut self, wp: &Wp) {
        if let Some(p) = self.picked.take() {
            if p.style != self.l.pen.style {
                self.l.width = crate::linefill::pen_natural_width(&wp.ed_ref().doc.line_defs, p);
            }
            self.l.pen = p;
        }
    }
}

impl Screen for LineScreen {
    fn full_screen(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.take_picked(wp);
        if let Some(ask) = &mut self.ask {
            if let Some(res) = ask.input(i) {
                let step = ask.step;
                self.ask = None;
                if let Some(a) = res {
                    if let Some(n) = self.apply(step, a) {
                        self.start(n);
                    }
                }
            }
            return Outcome::Keep;
        }
        let c = match i {
            Input::Char(c) => c.to_ascii_lowercase(),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Exit | Func::Enter) => '0',
            // (5.1: any other key leaves as Space, measured: Alt-F9, Ctrl-F4)
            _ if crate::screens::leaves_51(i) => ' ',
            _ => return Outcome::Keep,
        };
        // (from 6.x: line style, colour, spacing, the document's line styles)
        if crate::dlg::extras() {
            match c {
                '6' | 's' | '7' | 'c' => {
                    let picked = self.picked.clone();
                    return Outcome::Push(crate::linefill::pen_screen(wp, "Line Style and Color", self.l.pen, std::rc::Rc::new(move |_, p| picked.set(Some(p)))));
                }
                // (the field is open: the key is spent, it is no choice below)
                '8' | 'p' => {
                    self.start(8);
                    return Outcome::Keep;
                }
                '9' | 'd' => return Outcome::Push(crate::linefill::line_styles_screen(wp)),
                _ => {}
            }
        }
        match c {
            '0' | ' ' => {
                let code = Code::GLine(self.l.clone());
                let e = wp.ed();
                match self.target {
                    // (the line changed in its place: one step of Undo)
                    Some(idx) if idx < e.doc.els.len() => {
                        crate::gline62::replace_code(e, idx, code);
                        e.cursor = idx + 1;
                    }
                    _ => e.insert_code(code),
                }
                wp.after_edit();
                return Outcome::Close;
            }
            '1' | 'h' => self.start(1),
            '2' | 'v' => self.start(2),
            '3' | 'l' => self.start(3),
            '4' | 'w' => self.start(4),
            '5' | 'g' => self.start(5),
            // (5.1: a letter that is no choice leaves as Space, measured)
            _ if !crate::dlg::on() => return self.input(wp, &Input::Char(' ')),
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        let l = &self.l;
        g.text(0, 0, if l.vertical { "Graphics: Vertical Line" } else { "Graphics: Horizontal Line" }, wp.strong());
        let len = if l.length > 0 { fmt_inches(l.length) } else { "Auto".into() };
        let rows: [(char, &str, String); 5] = [
            ('1', "~Horizontal Position", l.halign_name()),
            ('2', "~Vertical Position", l.valign_name()),
            ('3', "~Length of Line", len),
            ('4', "~Width of Line", fmt_fine(l.width)),
            ('5', "~Gray Shading (% of black)", format!("{}%", l.gray)),
        ];
        for (k, (key, label, val)) in rows.iter().enumerate() {
            item_row(wp, g, 2 + 2 * k, *key, label, val, 40);
        }
        if crate::dlg::extras() {
            // (a pen just chosen shows at once; it is taken at the next key)
            let pen = self.picked.get().unwrap_or(l.pen);
            let defs = &wp.ed_ref().doc.line_defs;
            let more: [(char, &str, String); 4] = [
                ('6', "Line ~Style", crate::linefill::style_name(defs, pen.style)),
                ('7', "~Color", crate::linefill::color_name(pen.color)),
                ('8', "S~pacing", fmt_inches(l.space)),
                ('9', "Line Styles of the ~Document", if defs.is_empty() { String::new() } else { defs.len().to_string() }),
            ];
            for (k, (key, label, val)) in more.iter().enumerate() {
                item_row(wp, g, 12 + k, *key, label, val, 40);
            }
        }
        match &self.ask {
            Some(a) => a.draw(wp, g),
            None => {
                let c = g.text(0, g.rows - 1, "Selection: 0", wp.strong());
                g.cursor = Some((c - 1, g.rows - 1));
            }
        }
    }
}

// ------------------------------------------------------------ image editor

pub struct ImageEdit {
    b: GBox,
    target: Option<usize>,
    /// step in percent (move/scale) or degrees (rotate)
    step: i32,
    ask: Option<Ask>,
    queue: Vec<u32>,
    /// gets the picture when the editor is left (the 6.2 box editor);
    /// without it the Definition screen comes back
    back: Option<crate::linefill::Done<GBox>>,
}

const STEPS: [i32; 4] = [1, 5, 10, 25];

impl ImageEdit {
    pub fn new(b: GBox, target: Option<usize>) -> ImageEdit {
        ImageEdit { b, target, step: 10, ask: None, queue: vec![], back: None }
    }

    /// The image editor that hands the box to `back` when it is left.
    pub fn with_back(b: GBox, back: crate::linefill::Done<GBox>) -> ImageEdit {
        ImageEdit { back: Some(back), ..ImageEdit::new(b, None) }
    }

    fn start(&mut self, step: u32) {
        let im = &self.b.img;
        self.ask = Some(match step {
            1 => Ask::field(1, "Horizontal: ", &fmt_inches(im.dx)),
            2 => Ask::field(2, "Vertical: ", &fmt_inches(im.dy)),
            3 => Ask::field(3, "Scale X: ", &im.sx.to_string()),
            4 => Ask::field(4, "Scale Y: ", &im.sy.to_string()),
            5 => Ask::field(5, "Enter number of degrees (0-360): ", &im.rot.to_string()),
            7 => Ask::field(7, "Brightness (-100 to 100): ", &im.bright.to_string()),
            8 => Ask::field(8, "Contrast (-100 to 100): ", &im.contrast.to_string()),
            9 => Ask::choice(9, "Fill: ", &crate::gbox::FILL_NAMES),
            _ => Ask::choice(6, "Mirror image: ", &["No", "Yes"]),
        });
    }

    fn apply(&mut self, step: u32, a: Answer) {
        let im = &mut self.b.img;
        let num = |s: &str, d: i32| s.trim().trim_end_matches('%').parse::<i32>().unwrap_or(d);
        match (step, a) {
            (1, Answer::Text(s)) => im.dx = measure(&s, im.dx),
            (2, Answer::Text(s)) => im.dy = measure(&s, im.dy),
            (3, Answer::Text(s)) => im.sx = num(&s, im.sx).clamp(1, 10000),
            (4, Answer::Text(s)) => im.sy = num(&s, im.sy).clamp(1, 10000),
            (5, Answer::Text(s)) => im.rot = num(&s, im.rot).rem_euclid(360),
            (6, Answer::Pick(k)) => im.mirror = k == 1,
            (7, Answer::Text(s)) => im.bright = crate::gboxui::parse_level(&s, im.bright),
            (8, Answer::Text(s)) => im.contrast = crate::gboxui::parse_level(&s, im.contrast),
            (9, Answer::Pick(k)) => im.fill = k as u8,
            _ => {}
        }
    }
}

impl Screen for ImageEdit {
    fn full_screen(&self) -> bool {
        true
    }

    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(ask) = &mut self.ask {
            if let Some(res) = ask.input(i) {
                let step = ask.step;
                self.ask = None;
                match res {
                    Some(a) => {
                        self.apply(step, a);
                        if let Some(s) = (!self.queue.is_empty()).then(|| self.queue.remove(0)) {
                            self.start(s);
                        }
                    }
                    None => self.queue.clear(),
                }
            }
            return Outcome::Keep;
        }
        let (bw, bh) = (self.b.width, self.b.height);
        let st = self.step;
        // (from 6.x: 6 brightness, 7 contrast, 8 fill; comma and period
        // darker and brighter, < more and > less contrast)
        if crate::dlg::extras() {
            let im = &mut self.b.img;
            let level = |v: i8, d: i32| (v as i32 + d).clamp(-100, 100) as i8;
            match i {
                Input::Char('6' | 'g' | 'G') => self.start(7),
                Input::Char('7' | 'c' | 'C') => self.start(8),
                Input::Char('8' | 'f' | 'F') => self.start(9),
                Input::Char(',') => im.bright = level(im.bright, -st),
                Input::Char('.') => im.bright = level(im.bright, st),
                Input::Char('<') => im.contrast = level(im.contrast, st),
                Input::Char('>') => im.contrast = level(im.contrast, -st),
                _ => {}
            }
            if self.ask.is_some() {
                return Outcome::Keep;
            }
        }
        let im = &mut self.b.img;
        match i {
            Input::Func(Func::Exit | Func::Enter | Func::Cancel | Func::Esc) | Input::Char('0') => {
                if let Some(back) = self.back.take() {
                    back(_wp, self.b.clone());
                    return Outcome::Close;
                }
                return Outcome::Replace(Box::new(DefScreen::new(self.b.clone(), self.target)));
            }
            Input::Func(Func::Left) => im.dx -= bw * st / 100,
            Input::Func(Func::Right) => im.dx += bw * st / 100,
            Input::Func(Func::Up) => im.dy += bh * st / 100,
            Input::Func(Func::Down) => im.dy -= bh * st / 100,
            Input::Func(Func::PgUp) => {
                im.sx = (im.sx + st).min(10000);
                im.sy = (im.sy + st).min(10000);
            }
            Input::Func(Func::PgDn) => {
                im.sx = (im.sx - st).max(1);
                im.sy = (im.sy - st).max(1);
            }
            Input::Char('+') | Input::Func(Func::ScreenDown) => im.rot = (im.rot - st).rem_euclid(360),
            Input::Char('-') | Input::Func(Func::ScreenUp) => im.rot = (im.rot + st).rem_euclid(360),
            Input::Func(Func::Typeover) => {
                let k = STEPS.iter().position(|s| *s == self.step).unwrap_or(2);
                self.step = STEPS[(k + 1) % STEPS.len()];
            }
            Input::Func(Func::GoTo) | Input::Func(Func::Home) => *im = ImgEdit::default(),
            Input::Char('1' | 'm' | 'M') => {
                self.queue = vec![2];
                self.start(1);
            }
            Input::Char('2' | 's' | 'S') => {
                self.queue = vec![4];
                self.start(3);
            }
            Input::Char('3' | 'r' | 'R') => {
                self.queue = vec![6];
                self.start(5);
            }
            Input::Char('4' | 'i' | 'I') => im.invert = !im.invert,
            Input::Char('5' | 'b' | 'B') => im.bw = !im.bw,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        match &self.ask {
            Some(a) => a.draw(wp, g),
            None => {
                let row = g.rows - 1;
                let ex = crate::dlg::extras();
                let c = g.text_menu(0, row, if ex { "1 ~Move; 2 ~Scale; 3 ~Rotate; 4 ~Invert; 5 ~B&W; 6 Bri~ght; 7 ~Contrast; 8 ~Fill: " } else { "1 ~Move; 2 ~Scale; 3 ~Rotate; 4 ~Invert; 5 ~B&W: " }, st, wp.theme.bold);
                g.text(c, row, "0", wp.strong());
                let im = &self.b.img;
                let right = if ex && (im.bright != 0 || im.contrast != 0) { format!("{}/{} ({}%)", im.bright, im.contrast, self.step) } else { format!("({}%)", self.step) };
                // (the long line of 6.x: the figures go on the line above it)
                g.text(g.cols.saturating_sub(right.len() + 1), if ex { row - 1 } else { row }, &right, st);
                g.cursor = Some((c, row));
            }
        }
    }

    fn draw_pixels(&self, _wp: &Wp, buf: &mut [u32], w: usize, h: usize, cell_h: usize) -> bool {
        let lines = if crate::dlg::extras() { 2 } else { 1 };
        let avail_h = h.saturating_sub(lines * cell_h + 4);
        for p in buf[..w * avail_h.min(h)].iter_mut() {
            *p = 0x202020;
        }
        let (bw, bh) = (self.b.width.max(1) as f64, self.b.height.max(1) as f64);
        let k = ((w as f64 - 40.0) / bw).min((avail_h as f64 - 40.0) / bh).max(0.01);
        let (pw, ph) = ((bw * k) as usize, (bh * k) as usize);
        let (x0, y0) = ((w - pw.min(w)) / 2, (avail_h - ph.min(avail_h)) / 2);
        for y in y0..(y0 + ph).min(avail_h) {
            for x in x0..(x0 + pw).min(w) {
                buf[y * w + x] = 0xFFFFFF;
            }
        }
        let Some(data) = self.b.data.as_ref() else { return true };
        let Some(r) = crate::raster::decode(data) else { return true };
        let (nw, nh) = crate::raster::dims(data).unwrap_or((r.w as u32, r.h as u32));
        let (fw, fh) = (self.b.width, self.b.height);
        let kk = (fw as f64 / nw.max(1) as f64).min(fh as f64 / nh.max(1) as f64);
        let im = &self.b.img;
        let dw = (nw as f64 * kk * im.sx as f64 / 100.0) as i32;
        let dh = (nh as f64 * kk * im.sy as f64 / 100.0) as i32;
        let p = crate::raster::Placed {
            clip: (0, 0, fw, fh),
            img: Some(crate::gbox::adjusted(r, im, false)),
            color: 0,
            dst: ((fw - dw) / 2 + im.dx, (fh - dh) / 2 - im.dy, dw.max(1), dh.max(1)),
            rot: im.rot,
            mirror: im.mirror,
            invert: im.invert,
            bw: im.bw,
        };
        let px = p.compose(pw, ph);
        for y in 0..ph {
            for x in 0..pw {
                let (bx, by) = (x0 + x, y0 + y);
                if bx < w && by < avail_h {
                    buf[by * w + bx] = crate::raster::over(buf[by * w + bx], px[y * pw + x]);
                }
            }
        }
        true
    }
}
