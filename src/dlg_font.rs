//! The Font dialog box of the 6.x interface (Ctrl-F8), laid out as 6.2's:
//! the font and its size in drop-down lists, appearance as check boxes,
//! relative size and position as radio buttons, the underlining of spaces
//! and tabs, the font that results, all applied at once with OK.  It
//! makes the same codes as the 5.1 menus (Base Font, the attributes,
//! Format: Other, Underline).

use crate::dlg::{self, BOX, MN, SEL};
use crate::doc::{Attr, Code, El, FontSpec};
use crate::fmt::Fmt;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

// (the order of the columns of 6.2: Bold, Underline, Dbl Undline in the first)
const APPEAR: [(&str, Attr); 9] = [
    ("~Bold", Attr::Bold),
    ("~Underline", Attr::Underline),
    ("~Dbl Undline", Attr::DblUnderline),
    ("~Italics", Attr::Italic),
    ("~Outline", Attr::Outline),
    ("Sh~adow", Attr::Shadow),
    ("Small ~Caps", Attr::SmallCaps),
    ("~Redline", Attr::Redline),
    ("~Strikeout", Attr::Strikeout),
];
const SIZES: [(&str, Option<Attr>); 6] = [
    ("~Normal", None),
    ("~Fine", Some(Attr::Fine)),
    ("~Small", Some(Attr::Small)),
    ("~Large", Some(Attr::Large)),
    ("~Very Large", Some(Attr::VeryLarge)),
    ("~Extra Large", Some(Attr::ExtraLarge)),
];
const POS: [(&str, Option<Attr>); 3] = [("~Normal", None), ("~Superscript", Some(Attr::Superscript)), ("Su~bscript", Some(Attr::Subscript))];
const UNDER: [&str; 2] = ["~Spaces", "~Tabs"];

/// The sizes the Size list offers, in points; any other can be typed.
const POINTS: [u32; 22] = [6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 22, 24, 28, 32, 36, 40, 48, 56, 64, 72];

/// Clicks arrive as these characters (never typed: private use area):
/// group * 100 + item; the buttons Normal and Color... behind them.
const HIT: u32 = 0xE600;
const HIT_NORMAL: u32 = HIT + 400;
const HIT_COLOR: u32 = HIT + 401;

fn hit(n: u32) -> Input {
    Input::Char(char::from_u32(n).unwrap_or(' '))
}

/// A size in points as the box shows it: `12pt`, `10.5pt`.
fn points(cpt: u32) -> String {
    if cpt % 100 == 0 { format!("{}pt", cpt / 100) } else { format!("{}pt", cpt as f64 / 100.0) }
}

/// A typed size (`10`, `10.5`, `10,5pt`) in hundredths of a point.
fn parse_points(s: &str) -> Option<u32> {
    let v: f64 = s.trim().trim_end_matches("pt").trim().replace(',', ".").parse().ok()?;
    (1.0..=999.0).contains(&v).then(|| (v * 100.0).round() as u32)
}

/// An open drop-down list: the fonts (1) or the sizes (2).
struct Drop {
    size: bool,
    items: Vec<String>,
    sel: usize,
    top: usize,
    /// what was typed: the start of a name (fonts) or a size
    typed: String,
}

/// The places of the box in the order Tab takes them: 1 Font, 2 Size,
/// the four groups (3 to 6), then the buttons Setup, Normal, Color, OK
/// and Cancel.  Within a group the arrows go from item to item.
const P_FONT: usize = 0;
const P_SIZE: usize = 1;
const P_GROUP: usize = 2;
const P_SETUP: usize = 6;
const P_NORMAL: usize = 7;
const P_COLOR: usize = 8;
const P_OK: usize = 9;
const P_CANCEL: usize = 10;
const PLACES: usize = 11;

/// The rows a list shows at most.
const LIST_ROWS: usize = 10;

pub struct FontDialog {
    appear: [bool; 9],
    size: usize,
    pos: usize,
    /// Underline: Spaces, Tabs
    under: (bool, bool),
    font: FontSpec,
    /// what the cursor stood in when the box opened (no Block)
    was: ([bool; 9], usize, usize),
    was_under: (bool, bool),
    was_font: FontSpec,
    /// the group the letters go to: 0 Appearance, 1 Relative Size, 2 Position, 3 Underline
    group: usize,
    at: [usize; 4],
    drop: Option<Drop>,
    /// the place with the focus (`P_FONT` …); it starts on Appearance, as in 6.2
    focus: dlg::Focus,
}

impl FontDialog {
    pub fn new(wp: &Wp) -> FontDialog {
        let e = wp.ed_ref();
        let at = e.block_range().map_or(e.cursor, |(s, _)| s);
        let on = if e.block_anchor.is_some() { Default::default() } else { e.doc.attrs_at(e.cursor) };
        let mut appear = [false; 9];
        for (k, (_, a)) in APPEAR.iter().enumerate() {
            appear[k] = on.has(*a);
        }
        let size = SIZES.iter().position(|(_, a)| a.is_some_and(|a| on.has(a))).unwrap_or(0);
        let pos = POS.iter().position(|(_, a)| a.is_some_and(|a| on.has(a))).unwrap_or(0);
        let under = crate::fmt::state_at(&e.doc, at).undrln;
        let font = e.format_state_at(at).font;
        FontDialog { appear, size, pos, under, font: font.clone(), was: (appear, size, pos), was_under: under, was_font: font, group: 0, at: [0; 4], drop: None, focus: dlg::Focus::new(P_GROUP) }
    }

    fn len(&self) -> usize {
        [APPEAR.len(), SIZES.len(), POS.len(), UNDER.len()][self.group]
    }

    fn labels(group: usize) -> Vec<&'static str> {
        match group {
            0 => APPEAR.iter().map(|x| x.0).collect(),
            1 => SIZES.iter().map(|x| x.0).collect(),
            2 => POS.iter().map(|x| x.0).collect(),
            _ => UNDER.to_vec(),
        }
    }

    fn marked(&self, group: usize, k: usize) -> bool {
        match group {
            0 => self.appear[k],
            1 => self.size == k,
            2 => self.pos == k,
            _ => [self.under.0, self.under.1][k],
        }
    }

    fn choose(&mut self, group: usize, k: usize) {
        self.group = group;
        self.focus.at = P_GROUP + group;
        self.at[group] = k;
        match group {
            0 => self.appear[k] = !self.appear[k],
            1 => self.size = k,
            2 => self.pos = k,
            _ if k == 0 => self.under.0 = !self.under.0,
            _ => self.under.1 = !self.under.1,
        }
    }

    /// Normal: no appearance, normal size and position.
    fn normal(&mut self) {
        self.appear = [false; 9];
        self.size = 0;
        self.pos = 0;
    }

    /// Open the list of the fonts (`size` false) or of the sizes.
    fn open(&mut self, size: bool) {
        let (items, sel) = if size {
            let items: Vec<String> = POINTS.iter().map(|p| format!("{p}pt")).collect();
            let sel = POINTS.iter().position(|&p| p * 100 >= self.font.size_cpt).unwrap_or(POINTS.len() - 1);
            (items, sel)
        } else {
            let items = crate::fontsetup::visible(crate::fonts::families(), &self.font.name);
            let sel = items.iter().position(|n| n.eq_ignore_ascii_case(&self.font.name)).unwrap_or(0);
            (items, sel)
        };
        let mut d = Drop { size, items, sel, top: 0, typed: String::new() };
        d.top = sel.saturating_sub(LIST_ROWS / 2).min(d.items.len().saturating_sub(LIST_ROWS));
        self.drop = Some(d);
    }

    /// The open list's choice (or the size typed) taken into the box.
    fn take(&mut self) {
        let Some(d) = self.drop.take() else { return };
        if d.size {
            if let Some(c) = parse_points(&d.typed).or_else(|| d.items.get(d.sel).and_then(|s| parse_points(s))) {
                self.font.size_cpt = c;
            }
        } else if let Some(n) = d.items.get(d.sel) {
            self.font.name = n.clone();
        }
    }

    /// The keys of an open list.
    fn list_input(&mut self, i: &Input) -> Outcome {
        let Some(d) = self.drop.as_mut() else { return Outcome::Keep };
        let n = d.items.len();
        let last = n.saturating_sub(1);
        match i {
            Input::Func(Func::Enter | Func::Exit | Func::Tab) => self.take(),
            Input::Func(Func::Cancel | Func::Esc) => self.drop = None,
            Input::Func(Func::Down) => d.sel = (d.sel + 1).min(last),
            Input::Func(Func::Up) => d.sel = d.sel.saturating_sub(1),
            Input::Func(Func::PgDn | Func::ScreenDown) => d.sel = (d.sel + LIST_ROWS).min(last),
            Input::Func(Func::PgUp | Func::ScreenUp) => d.sel = d.sel.saturating_sub(LIST_ROWS),
            Input::Func(Func::Home) => d.sel = 0,
            Input::Func(Func::End) => d.sel = last,
            Input::Func(Func::Backspace) => {
                d.typed.pop();
            }
            Input::Char(c) if (*c as u32) < HIT || (*c as u32) > HIT_COLOR => {
                if d.size {
                    // a size: digits and the decimal point
                    if c.is_ascii_digit() || *c == '.' || *c == ',' {
                        d.typed.push(*c);
                        if let Some(k) = parse_points(&d.typed).and_then(|v| POINTS.iter().position(|&p| p * 100 == v)) {
                            d.sel = k;
                        }
                    }
                } else {
                    // a name: the first that starts with what was typed
                    d.typed.push(*c);
                    let t = d.typed.to_lowercase();
                    match d.items.iter().position(|x| x.to_lowercase().starts_with(&t)) {
                        Some(k) => d.sel = k,
                        None => {
                            d.typed.pop();
                        }
                    }
                }
            }
            _ => self.drop = None,
        }
        if let Some(d) = self.drop.as_mut() {
            if d.sel < d.top {
                d.top = d.sel;
            } else if d.sel >= d.top + LIST_ROWS {
                d.top = d.sel + 1 - LIST_ROWS;
            }
        }
        Outcome::Keep
    }

    /// OK: the codes.  With Block on, the font and the underlining change
    /// for the block (their old values come back behind it) and every
    /// chosen attribute goes around it; without, the codes go in at the
    /// cursor and attributes are switched on or off there, as their keys do.
    fn apply(&self, wp: &mut Wp) {
        let mut want: Vec<(Attr, bool)> = APPEAR.iter().enumerate().map(|(k, (_, a))| (*a, self.appear[k])).collect();
        for (k, (_, a)) in SIZES.iter().enumerate() {
            if let Some(a) = a {
                want.push((*a, self.size == k));
            }
        }
        for (k, (_, a)) in POS.iter().enumerate() {
            if let Some(a) = a {
                want.push((*a, self.pos == k));
            }
        }
        let mut codes: Vec<(Code, Code)> = vec![];
        if self.font != self.was_font {
            codes.push((Code::Font(self.font.clone()), Code::Font(self.was_font.clone())));
        }
        if self.under != self.was_under {
            codes.push((Code::Fmt(Fmt::Undrln { spaces: self.under.0, tabs: self.under.1 }), Code::Fmt(Fmt::Undrln { spaces: self.was_under.0, tabs: self.was_under.1 })));
        }
        if let Some((s, e)) = wp.ed_ref().block_range() {
            if !codes.is_empty() {
                let ed = wp.ed();
                ed.snapshot();
                // (behind the block what was in force at its end)
                let end = ed.format_state_at(e).font;
                let end_under = crate::fmt::state_at(&ed.doc, e).undrln;
                for (_, old) in codes.iter().rev() {
                    let back = match old {
                        Code::Font(_) => Code::Font(end.clone()),
                        _ => Code::Fmt(Fmt::Undrln { spaces: end_under.0, tabs: end_under.1 }),
                    };
                    ed.doc.els.insert(e, El::Code(back));
                }
                for (new, _) in codes.iter().rev() {
                    ed.doc.els.insert(s, El::Code(new.clone()));
                }
                // the block: the text between the new codes
                let n = codes.len();
                let anchor_first = ed.block_anchor.is_some_and(|a| a <= ed.cursor);
                let (a, c) = if anchor_first { (s + n, e + n) } else { (e + n, s + n) };
                ed.block_anchor = Some(a);
                ed.cursor = c;
                ed.dirty();
            }
            let s = wp.ed_ref().block_range().map_or(s, |r| r.0);
            for (a, on) in want {
                if on {
                    if wp.ed_ref().block_anchor.is_none() {
                        wp.ed().block_anchor = Some(s);
                    }
                    wp.attr_block(a);
                }
            }
            if wp.ed_ref().block_anchor.is_some() && !codes.is_empty() && !wp.settings.block_stays {
                wp.ed().block_anchor = None;
            }
        } else {
            for (new, _) in codes {
                wp.ed().insert_format(new);
            }
            let mut had: Vec<(Attr, bool)> = APPEAR.iter().enumerate().map(|(k, (_, a))| (*a, self.was.0[k])).collect();
            had.extend(SIZES.iter().enumerate().filter_map(|(k, (_, a))| a.map(|a| (a, self.was.1 == k))));
            had.extend(POS.iter().enumerate().filter_map(|(k, (_, a))| a.map(|a| (a, self.was.2 == k))));
            // off first, so that a new size does not nest inside the old one
            for on_pass in [false, true] {
                for ((a, on), (_, was)) in want.iter().zip(&had) {
                    if on != was && *on == on_pass {
                        wp.ed().toggle_attr(*a);
                    }
                }
            }
        }
        wp.after_edit();
    }

    /// The font that results from what is marked, in words.
    fn resulting(&self) -> (String, String) {
        let mut v: Vec<&str> = APPEAR.iter().enumerate().filter(|(k, _)| self.appear[*k]).map(|(_, (l, _))| *l).collect();
        if self.size > 0 {
            v.push(SIZES[self.size].0);
        }
        if self.pos > 0 {
            v.push(POS[self.pos].0);
        }
        let v: Vec<String> = v.iter().map(|l| l.replace('~', "")).collect();
        (format!("{} {}", self.font.name, points(self.font.size_cpt)), v.join(", "))
    }
}

impl Screen for FontDialog {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    /// A click in an open list takes what it points at.
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if let Some(d) = self.drop.as_mut() {
            d.sel = n.min(d.items.len().saturating_sub(1));
            d.typed.clear();
            self.take();
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.drop.is_some() {
            return self.list_input(i);
        }
        let block = wp.ed_ref().block_anchor.is_some();
        let at = self.focus.at;
        let in_group = (P_GROUP..P_GROUP + 4).contains(&at);
        // Tab and Shift-Tab go from place to place (past Color with a
        // block); outside the groups the arrows too, Down opens a list
        let tab = matches!(i, Input::Func(Func::Tab | Func::MarRel));
        if !in_group && *i == Input::Func(Func::Down) && at <= P_SIZE {
            self.open(at == P_SIZE);
            return Outcome::Keep;
        }
        if (tab || !in_group) && self.focus.key(i, PLACES) {
            if self.focus.at == P_COLOR && block {
                self.focus.key(i, PLACES);
            }
            if (P_GROUP..P_GROUP + 4).contains(&self.focus.at) {
                self.group = self.focus.at - P_GROUP;
            }
            return Outcome::Keep;
        }
        // Enter or Space on a button presses it; Space on a list opens it
        // (Enter there is OK, as in the groups)
        if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && !in_group {
            return match at {
                P_FONT | P_SIZE if *i == Input::Char(' ') => {
                    self.open(at == P_SIZE);
                    Outcome::Keep
                }
                P_SETUP => self.input(wp, &Input::Func(Func::Setup)),
                P_NORMAL => self.input(wp, &hit(HIT_NORMAL)),
                P_COLOR => self.color(wp, block),
                P_CANCEL => Outcome::Close,
                _ => self.input(wp, &Input::Func(Func::Exit)),
            };
        }
        match i {
            Input::Func(Func::Enter | Func::Exit) => {
                self.apply(wp);
                Outcome::Close
            }
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Down | Func::Right) => {
                self.at[self.group] = (self.at[self.group] + 1) % self.len();
                Outcome::Keep
            }
            Input::Func(Func::Up | Func::Left) => {
                self.at[self.group] = (self.at[self.group] + self.len() - 1) % self.len();
                Outcome::Keep
            }
            Input::Char(c) if (*c as u32) == HIT_NORMAL => {
                self.normal();
                Outcome::Keep
            }
            Input::Char(c) if (*c as u32) == HIT_COLOR => self.color(wp, block),
            Input::Char(c) if (*c as u32) >= HIT && (*c as u32) < HIT + 400 => {
                let n = (*c as u32 - HIT) as usize;
                self.choose(n / 100, n % 100);
                Outcome::Keep
            }
            Input::Char(' ') => {
                self.choose(self.group, self.at[self.group]);
                Outcome::Keep
            }
            Input::Char('1') => {
                self.focus.at = P_FONT;
                self.open(false);
                Outcome::Keep
            }
            Input::Char('2') => {
                self.focus.at = P_SIZE;
                self.open(true);
                Outcome::Keep
            }
            Input::Char(c @ '3'..='6') => {
                // (6.2's numbers: 3 Appearance, 4 Relative Size, 5 Position, 6 Underline)
                self.group = [0, 1, 2, 3][*c as usize - '3' as usize];
                self.focus.at = P_GROUP + self.group;
                Outcome::Keep
            }
            Input::Func(Func::Setup) => Outcome::Push(crate::fontsetup::screen()),
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                if let Some(k) = Self::labels(self.group).iter().position(|l| dlg::mnemonic(l) == Some(lc)) {
                    self.choose(self.group, k);
                    return Outcome::Keep;
                }
                // the buttons and the choices that are not in 6.2's box,
                // by their letters where the group has none of its own
                match lc {
                    'n' => self.normal(),
                    'c' | 'l' => return self.color(wp, block),
                    // (6.2 has them in Format: Character and in the menus)
                    'h' => return Outcome::Replace(crate::extras::hidden_screen(wp)),
                    'p' if !block => return Outcome::Replace(crate::extras::drop_cap_screen(wp)),
                    _ => {}
                }
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let block = wp.ed_ref().block_anchor.is_some();
        let w = 80.min(g.cols);
        let h = 22.min(g.rows.saturating_sub(1)).max(18);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Font");
        let mut cursor = None;
        // the type of the font and the printer
        let face = crate::fonts::find_face(&self.font.name, false, false);
        let ty = match face.map(|f| f.path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()) {
            Some(e) if e == "otf" => "OpenType",
            Some(_) => "TrueType",
            None => "",
        };
        let c = g.text(x + 3, y + 1, "Type", BOX);
        g.text(c + 3, y + 1, ty, BOX);
        let printer: String = wp.printer_name().chars().take(w / 2).collect();
        g.text(x + w - 3 - printer.chars().count(), y + 1, &printer, BOX);
        // 1 Font and 2 Size in a frame of their own
        dlg::group(g, x + 2, y + 2, w - 4, 3, "");
        let fy = y + 3;
        let size_w = 8;
        let sx = x + w - 4 - (9 + size_w + 2);
        let c = g.text(x + 4, fy, "1. ", MN);
        let c = dlg::label(g, c, fy, "~Font", self.focus.is(P_FONT));
        let fx = g.text(c, fy, " [", BOX);
        let fw = sx.saturating_sub(fx + 3);
        let name: String = self.font.name.chars().take(fw.saturating_sub(1)).collect();
        g.text(fx, fy, &format!(" {name}"), BOX);
        g.text(fx + fw, fy, "↓]", BOX);
        wp.hit(fy, x + 4, fx + fw + 2, HitAction::Input(Input::Char('1')));
        let c = g.text(sx, fy, "2. ", MN);
        let c = dlg::label(g, c, fy, "~Size", self.focus.is(P_SIZE));
        let zx = g.text(c, fy, " [", BOX);
        let typed = self.drop.as_ref().filter(|d| d.size && !d.typed.is_empty()).map(|d| d.typed.clone());
        g.text(zx, fy, &format!(" {}", typed.unwrap_or_else(|| points(self.font.size_cpt))), BOX);
        g.text(zx + size_w, fy, "↓]", BOX);
        wp.hit(fy, sx, zx + size_w + 2, HitAction::Input(Input::Char('2')));
        // the groups
        let aw = w.saturating_sub(26);
        let rw = 21;
        let groups: [(usize, usize, usize, usize, &str, usize, usize); 4] = [
            // (group, x, y, height, title, rows per column, column width)
            (0, x + 2, y + 5, 5, "3. Appearance", 3, (aw - 4) / 3),
            (1, x + 2, y + 10, 4, "4. Relative Size", 2, (aw - 4) / 3),
            (2, x + 3 + aw, y + 5, 5, "5. Position", 3, rw),
            (3, x + 3 + aw, y + 10, 4, "6. Underline", 2, rw),
        ];
        for (n, gx, gy, gh, title, per_col, colw) in groups {
            dlg::group(g, gx, gy, if n < 2 { aw } else { rw }, gh, title);
            for (k, l) in Self::labels(n).iter().enumerate() {
                let (cx, cy) = (gx + 3 + (k / per_col) * colw, gy + 1 + k % per_col);
                let on = self.marked(n, k);
                let mark = if n == 0 || n == 3 { if on { "[X] " } else { "[ ] " } } else if on { "(■) " } else { "( ) " };
                let c = g.text(cx, cy, mark, BOX);
                // the letters show only in the group they go to; its item
                // with the focus in reverse (while the group has the focus)
                let focused = self.focus.is(P_GROUP + n);
                let e = if self.group == n {
                    if focused && self.at[n] == k { g.text_mn(c, cy, l, SEL, SEL) } else { g.text_mn(c, cy, l, BOX, MN) }
                } else {
                    g.text(c, cy, &l.replace('~', ""), BOX)
                };
                wp.hit(cy, cx, e, HitAction::Input(hit(HIT + (n * 100 + k) as u32)));
                if focused && self.at[n] == k {
                    cursor = Some((cx + 1, cy));
                }
            }
        }
        // the font that results
        let by = y + h - 2;
        let ry = y + 14;
        let rh = (by - 1).saturating_sub(ry).max(3);
        dlg::group(g, x + 2, ry, w - 4, rh, "Resulting Font");
        let (name, attrs) = self.resulting();
        let room = w.saturating_sub(8);
        g.text(x + 4, ry + 1, &name.chars().take(room).collect::<String>(), BOX);
        if rh > 3 {
            g.text(x + 4, ry + 2, &attrs.chars().take(room).collect::<String>(), BOX);
        }
        // what 6.2 has elsewhere (Format: Character, the Font menu)
        let ey = by - 1;
        let c = g.text(x + 4, ey, "H. ", MN);
        let e = g.text(c, ey, "Hidden Text...", BOX);
        wp.hit(ey, x + 4, e, HitAction::Input(Input::Char('h')));
        if block {
            dlg::choice_off(g, e + 4, ey, 'P', "Drop Cap...");
        } else {
            let c = g.text(e + 4, ey, "P. ", MN);
            let e2 = g.text(c, ey, "Drop Cap...", BOX);
            wp.hit(ey, e + 4, e2, HitAction::Input(Input::Char('p')));
        }
        // the buttons
        let f = |k: usize| self.focus.is(k);
        let e = dlg::key_button(wp, g, x + 2, by, "Setup...", "Shft+F1", f(P_SETUP), Some(HitAction::Input(Input::Func(Func::Setup))));
        let ne = dlg::button(wp, g, e + 2, by, "~Normal", f(P_NORMAL), hit(HIT_NORMAL));
        dlg::button_hit(wp, g, ne + 2, by, "Co~lor...", f(P_COLOR), (!block).then_some(HitAction::Input(hit(HIT_COLOR))));
        let ok = dlg::button(wp, g, x + w - 20, by, "OK", f(P_OK), Input::Func(Func::Exit));
        dlg::button(wp, g, ok + 2, by, "Cancel", f(P_CANCEL), Input::Func(Func::Cancel));
        let at = match self.focus.at {
            P_FONT => Some((x + 7, fy)),
            P_SIZE => Some((sx + 3, fy)),
            P_SETUP => Some((x + 3, by)),
            P_NORMAL => Some((e + 3, by)),
            P_COLOR => Some((ne + 3, by)),
            P_CANCEL => Some((ok + 3, by)),
            P_OK => Some((x + w - 19, by)),
            _ => None,
        };
        g.cursor = cursor.or(at).or(Some((x + w - 19, by)));
        // an open list, below its field
        if let Some(d) = &self.drop {
            let (lx, lw) = if d.size { (zx - 1, size_w + 3) } else { (fx - 1, fw + 3) };
            let rows = d.items.len().clamp(1, LIST_ROWS).min(g.rows.saturating_sub(fy + 3));
            dlg::inner(g, lx, fy + 1, lw, rows + 2, "");
            if d.items.is_empty() {
                g.text(lx + 1, fy + 2, &"(no fonts found)".chars().take(lw - 2).collect::<String>(), dlg::dim());
            }
            for r in 0..rows {
                let k = d.top + r;
                let Some(item) = d.items.get(k) else { break };
                let ry = fy + 2 + r;
                let st = if k == d.sel { SEL } else { BOX };
                g.fill_row(ry, lx + 1, lx + lw - 1, ' ', st);
                g.text(lx + 1, ry, &item.chars().take(lw - 2).collect::<String>(), st);
                wp.hit(ry, lx + 1, lx + lw - 1, HitAction::Select(k));
                if k == d.sel {
                    cursor = Some((lx + 1, ry));
                }
            }
            g.cursor = cursor;
        }
    }
}

impl FontDialog {
    /// Color...: the print colour (5.1: Ctrl-F8, 5).
    fn color(&mut self, wp: &mut Wp, block: bool) -> Outcome {
        if block {
            return Outcome::Keep;
        }
        Outcome::Replace(crate::pcolor::screen(wp))
    }
}

#[cfg(test)]
mod tests {
    use crate::keys::{Func as F, Input};
    use crate::ui::Wp;

    fn screen(wp: &Wp) -> String {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn open(f: F, k: &str) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(true);
        wp.settings.interface = "62".into();
        for c in "some text".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(f));
        for c in k.chars() {
            wp.input(Input::Char(c));
        }
        wp
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    fn has_all(s: &str, want: &[&str]) {
        for w in want {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
    }

    #[test]
    fn the_font_box_is_laid_out_as_in_6_2() {
        let wp = open(F::Font, "");
        let s = screen(&wp);
        has_all(&s, &["═ Font ═", "Type", "1. Font [ Courier New", "↓] ", "2. Size [ 12pt", "┌─3. Appearance", "┌─4. Relative Size", "┌─5. Position", "┌─6. Underline", "[X] Spaces", "[ ] Tabs"]);
        has_all(&s, &["[ ] Bold", "[ ] Italics", "[ ] Small Caps", "(■) Normal", "( ) Superscript", "( ) Extra Large", "┌─Resulting Font", "Courier New 12pt"]);
        has_all(&s, &["Setup... Shft+F1", "Normal", "Color...", "OK", "Cancel", "H. Hidden Text...", "P. Drop Cap..."]);
        assert!(!s.contains("Space or the highlighted"), "{s}");
        // the columns of 6.2: Bold, Underline, Dbl Undline one below the other
        let row = |w: &str| s.lines().position(|l| l.contains(w)).unwrap();
        assert_eq!((row("[ ] Bold"), row("[ ] Underline") - 1, row("[ ] Dbl Undline") - 2), (row("[ ] Italics"), row("[ ] Italics"), row("[ ] Italics")));
        assert!(s.lines().count() <= 25);
        crate::dlg::set(false);
    }

    #[test]
    fn the_font_and_size_lists_of_the_font_box() {
        let fams = crate::fonts::families();
        // a font other than the one in use, found by typing its name
        let Some(other) = fams.iter().find(|f| !f.eq_ignore_ascii_case("Courier New") && f.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ')).cloned() else { return };
        let mut wp = open(F::Font, "1");
        let s = screen(&wp);
        // (Courier New itself is in the list only where the system has it)
        assert!(s.contains("Courier New") && s.lines().any(|l| fams.iter().any(|f| l.contains(&format!("│{}", f.chars().take(12).collect::<String>())))), "the list is open:\n{s}");
        keys(&mut wp, &other);
        wp.input(Input::Func(F::Enter));
        let s = screen(&wp);
        assert!(s.contains(&format!("1. Font [ {}", other.chars().take(20).collect::<String>())), "{s}");
        // 2 Size: a typed size
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("│14pt"), "{}", screen(&wp));
        keys(&mut wp, "10.5");
        assert!(screen(&wp).contains("2. Size [ 10.5"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains(&format!("{other} 10.5pt")), "Resulting Font:\n{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens());
        assert!(codes(&wp).ends_with(&format!("[Font:{other} 10.5pt]")), "{}", codes(&wp));
        // Esc closes a list and changes nothing; Cancel closes the box
        let mut wp = open(F::Font, "2");
        keys(&mut wp, "20");
        wp.input(Input::Func(F::Esc));
        assert!(screen(&wp).contains("2. Size [ 12pt"), "{}", screen(&wp));
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.has_screens() && !codes(&wp).contains("[Font"), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn the_font_box_changes_a_block_and_the_underlining() {
        // 6 Underline, T: tabs are underlined from here on
        let mut wp = open(F::Font, "6t");
        assert!(screen(&wp).contains("[X] Tabs"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(codes(&wp).ends_with("[Undrln:Spaces,Tabs]"), "{}", codes(&wp));
        // Normal: the marks go
        let mut wp = open(F::Font, "bi");
        assert!(screen(&wp).contains("Bold, Italics"), "{}", screen(&wp));
        keys(&mut wp, "4");
        keys(&mut wp, "n");
        keys(&mut wp, "3");
        keys(&mut wp, "n");
        assert!(screen(&wp).contains("[ ] Bold") && screen(&wp).contains("[ ] Italics"), "{}", screen(&wp));
        // a block: the new size goes around it, the old one comes back behind it
        let mut wp = open(F::Font, "");
        wp.input(Input::Func(F::Cancel));
        wp.ed().block_anchor = Some(0);
        wp.input(Input::Func(F::Font));
        assert!(screen(&wp).contains("P. Drop Cap..."), "{}", screen(&wp));
        keys(&mut wp, "2");
        keys(&mut wp, "20");
        wp.input(Input::Func(F::Enter));
        keys(&mut wp, "b");
        wp.input(Input::Func(F::Enter));
        let c = codes(&wp);
        assert!(c.starts_with("[Font:Courier New 20pt][BOLD]some text[bold][Font:Courier New 12pt]"), "{c}");
        crate::dlg::set(false);
    }

    #[test]
    fn the_print_box_is_laid_out_as_in_6_2() {
        let wp = open(F::Print, "");
        let s = screen(&wp);
        has_all(&s, &["═ Print ═", "┌─Current Printer", "Select...", "┌─Print─", "1. (■) Full Document", "2. ( ) Page", "3. ( ) Document on Disk...", "4. ( ) Multiple Pages...", "5. ( ) Blocked Text"]);
        has_all(&s, &["┌─Output Options", "[ ] Print Job Graphically", "Number of Copies:", "Generated by", "Blue Screen Writer 51", "Output Options...", "No Options"]);
        has_all(&s, &["┌─Options", "6. Control Printer...", "7. Print Preview...", "8. Initialize Printer", "┌─Document Settings", "Text Quality", "Graphics Quality", "Print Color"]);
        has_all(&s, &["Setup... Shft+F1", "Print ", "Close", "Cancel"]);
        assert!(!s.contains("Fax") && !s.contains("Binding"), "{s}");
        crate::dlg::set(false);
    }

    #[test]
    fn the_print_box_marks_with_the_number_and_prints_with_print() {
        let printed = |wp: &Wp| wp.message.as_deref().is_some_and(|m| m.contains("Not printed"));
        // 2 marks Page and prints nothing yet; Enter (Print) prints it
        let mut wp = open(F::Print, "2");
        assert!(wp.has_screens() && !printed(&wp));
        assert!(screen(&wp).contains("2. (■) Page") && screen(&wp).contains("1. ( ) Full"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens() && printed(&wp), "{:?}", wp.message);
        // 5 Blocked Text is dim without a block and marked with one
        let mut wp = open(F::Print, "5");
        assert!(screen(&wp).contains("1. (■) Full"), "{}", screen(&wp));
        wp.input(Input::Func(F::Exit));
        assert!(!wp.has_screens() && !printed(&wp));
        wp.ed().block_anchor = Some(0);
        wp.input(Input::Func(F::Print));
        assert!(screen(&wp).contains("5. (■) Blocked Text"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(printed(&wp) && wp.message.as_deref().is_some_and(|m| m.contains("of Block")), "{:?}", wp.message);
        // Close keeps what was changed, Cancel puts it back
        let mut wp = open(F::Print, "jl");
        assert!(screen(&wp).contains("[X] Print Job Graphically") && screen(&wp).contains("[Black"), "{}", screen(&wp));
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.settings.print_graphically && !crate::print::print_black());
        wp.input(Input::Func(F::Print));
        keys(&mut wp, "l");
        wp.input(Input::Func(F::Exit));
        assert!(crate::print::print_black());
        wp.input(Input::Func(F::Print));
        keys(&mut wp, "l");
        wp.input(Input::Func(F::Exit));
        assert!(!crate::print::print_black());
        crate::dlg::set(false);
    }

    /// Where `w` begins on the screen (`last`: in the lowest line that has it).
    fn find(wp: &Wp, w: &str, last: bool) -> (usize, usize) {
        let s = screen(wp);
        let mut lines = s.lines().enumerate().filter(|(_, l)| l.contains(w));
        let found = if last { lines.last() } else { lines.next() };
        let (r, line) = found.unwrap_or_else(|| panic!("no {w} in\n{s}"));
        (line[..line.find(w).unwrap()].chars().count(), r)
    }

    /// The background of the cell where `w` begins on the screen (a `w`
    /// that ends in a blank: its lowest line, the buttons).
    fn bg(wp: &Wp, w: &str) -> crate::grid::Rgb {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let (c, r) = find(wp, w, w.ends_with(' '));
        g.cells[r * g.cols + c].bg
    }

    fn click(wp: &mut Wp, w: &str) {
        let (c, r) = find(wp, w, w.ends_with(' '));
        wp.mouse(crate::ui::MouseKind::Down, c + 1, r);
    }

    fn f(wp: &mut Wp, k: F, n: usize) {
        for _ in 0..n {
            wp.input(Input::Func(k));
        }
    }

    /// Round 2.0.6: the Print box has the focus of 6.2: it starts on Print,
    /// Tab goes round the choices and buttons (past Blocked Text without a
    /// block), Enter or Space does what has it; the mouse as the keys.
    #[test]
    fn the_print_box_has_a_focus_and_the_mouse() {
        use crate::dlg::SEL;
        let printed = |wp: &Wp| wp.message.as_deref().is_some_and(|m| m.contains("Not printed"));
        let mut wp = open(F::Print, "");
        assert_eq!(bg(&wp, " Print "), SEL.bg);
        // Tab: Close; Enter closes without printing
        f(&mut wp, F::Tab, 1);
        assert_eq!(bg(&wp, " Close "), SEL.bg);
        assert_ne!(bg(&wp, " Print "), SEL.bg);
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && !printed(&wp));
        // from Print: Cancel, Select, 1 to 4, then Print Job Graphically (5 is passed)
        let mut wp = open(F::Print, "");
        f(&mut wp, F::Tab, 7);
        assert_eq!(bg(&wp, "Multiple Pages"), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Tab, 1);
        assert_eq!(bg(&wp, "Print Job Graphically"), SEL.bg, "{}", screen(&wp));
        keys(&mut wp, " ");
        assert!(wp.settings.print_graphically);
        // Shift-Tab back to 2 Page, Enter marks it; Down to Print (from Setup) and Enter prints it
        f(&mut wp, F::MarRel, 3);
        assert_eq!(bg(&wp, "Page"), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert!(screen(&wp).contains("2. (■) Page") && wp.has_screens());
        f(&mut wp, F::Up, 6);
        assert_eq!(bg(&wp, "Setup..."), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Down, 1);
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && printed(&wp), "{:?}", wp.message);
        // the mouse: a choice marks it, Print prints whatever has the focus, Cancel puts back
        let mut wp = open(F::Print, "");
        click(&mut wp, "Page");
        assert!(screen(&wp).contains("2. (■) Page"));
        f(&mut wp, F::Tab, 2);
        click(&mut wp, " Print ");
        assert!(!wp.has_screens() && printed(&wp), "{:?}", wp.message);
        let mut wp = open(F::Print, "");
        click(&mut wp, "Print Job Graphically");
        assert!(wp.settings.print_graphically);
        click(&mut wp, "Cancel");
        assert!(!wp.has_screens() && !wp.settings.print_graphically);
        // Document on Disk: the file prompt box with File List and QuickList
        let mut wp = open(F::Print, "3");
        let s = screen(&wp);
        has_all(&s, &["═ Document on Disk ═", "Document Name:", "File List... F5", "QuickList... F6", " OK ", " Cancel "]);
        f(&mut wp, F::Cancel, 2);
        crate::dlg::set(false);
        // 5.1: the prompt as before, F5 is List Files
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(F::Print));
        keys(&mut wp, "3");
        assert!(screen(&wp).lines().last().unwrap_or("").starts_with("Document name:"), "{}", screen(&wp));
        f(&mut wp, F::List, 1);
        assert!(screen(&wp).lines().last().unwrap_or("").starts_with("Dir "), "{}", screen(&wp));
    }

    /// Round 2.0.6: Tab takes the focus of the Font box from group to
    /// group, then to the buttons and the two lists; the arrows stay in a
    /// group; Enter or Space presses a button.
    #[test]
    fn the_font_box_reaches_its_buttons_with_tab() {
        use crate::dlg::SEL;
        let mut wp = open(F::Font, "b");
        assert_eq!(bg(&wp, "Bold"), SEL.bg);
        f(&mut wp, F::Down, 1);
        assert_eq!(bg(&wp, "Underline"), SEL.bg, "the arrows stay in the group");
        f(&mut wp, F::Tab, 4);
        assert_eq!(bg(&wp, "Setup..."), SEL.bg, "{}", screen(&wp));
        assert_ne!(bg(&wp, "Underline"), SEL.bg);
        // Right: Normal; Space presses it
        f(&mut wp, F::Right, 1);
        assert_eq!(bg(&wp, "Normal "), SEL.bg);
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("[ ] Bold"), "{}", screen(&wp));
        // a letter takes the focus to its group; back from there: Size, Font, Cancel
        keys(&mut wp, "3b");
        f(&mut wp, F::MarRel, 3);
        assert_eq!(bg(&wp, "Cancel"), SEL.bg);
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && !codes(&wp).contains("BOLD"), "{}", codes(&wp));
        // round: from Cancel to Font, Size, back to Appearance; Shift-Tab back to Size, Space opens its list
        let mut wp = open(F::Font, "");
        f(&mut wp, F::Tab, 9);
        assert_eq!(bg(&wp, "Font ["), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Tab, 2);
        assert_eq!(bg(&wp, "Bold"), SEL.bg);
        f(&mut wp, F::MarRel, 1);
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("│14pt"), "{}", screen(&wp));
        f(&mut wp, F::Esc, 1);
        // OK by Tab and Enter applies
        keys(&mut wp, "3i");
        f(&mut wp, F::MarRel, 4);
        assert_eq!(bg(&wp, " OK "), SEL.bg, "{}", screen(&wp));
        f(&mut wp, F::Enter, 1);
        assert!(!wp.has_screens() && codes(&wp).contains("[ITALC]"), "{}", codes(&wp));
        // the mouse: Normal and OK
        let mut wp = open(F::Font, "bi");
        click(&mut wp, "Normal ");
        assert!(screen(&wp).contains("[ ] Bold") && screen(&wp).contains("[ ] Italics"));
        click(&mut wp, "Underline");
        click(&mut wp, " OK ");
        assert!(!wp.has_screens() && codes(&wp).contains("[UND]"), "{}", codes(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn binding_offset_is_in_printer_functions_of_6_2() {
        let mut wp = open(F::Format, "79");
        assert!(screen(&wp).contains("2. Binding Offset (Add to Margin)"), "{}", screen(&wp));
        keys(&mut wp, "2.5");
        wp.input(Input::Func(F::Enter));
        assert_eq!(crate::pagex::binding(&wp.ed_ref().doc), 600);
        assert!(screen(&wp).contains("0.5\""), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn format_boxes_have_the_frames_of_6_2() {
        let s = screen(&open(F::Format, "2"));
        has_all(&s, &["┌─Document Margins", "│ 1. Left Margin", "│ 4. Bottom Margin", "┌─Paragraph Margins", "│ 8. Paragraph Spacing"]);
        let row = |s: &str, w: &str| s.lines().position(|l| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
        // the bottom of the last frame stands right above the buttons
        assert_eq!(row(&s, "Cancel") - 1, s.lines().collect::<Vec<_>>().iter().rposition(|l| l.contains("└───")).unwrap(), "{s}");
        let s = screen(&open(F::Format, "1"));
        has_all(&s, &["┌─Hyphenation", "6. [ ] Hyphenation", "7. Hyphenation Zone", "1. Tab Set", "8. Line Height"]);
        let s = screen(&open(F::Format, "3"));
        has_all(&s, &["┌─Center Page (Top to Bottom)", "2. [ ] Center Current Page", "3. [ ] Center Pages", "┌─Paper Sizes", "4. Paper Size/Type...", "7. Envelope", "8. Double-sided Printing", "9. Suppress", "┌─F. Force Page", "( ) Odd"]);
        assert!(s.lines().count() <= 25 && row(&s, "Cancel") < 25, "{s}");
        // a short screen: the same items without the frames
        let mut wp = open(F::Format, "2");
        wp.rows = 16;
        let s = screen(&wp);
        assert!(s.contains("8. Paragraph Spacing") && !s.contains("Document Margins"), "{s}");
        crate::dlg::set(false);
    }
}
