//! View Document (5.1) / Print Preview (6.x): 100%, 200%, Full Page and
//! Facing Pages as in 5.1; from 6.x thumbnails, zoom in and out, Zoom
//! Area, Select Area, Reset, Go To Page, a Button Bar and (in the 6.x
//! interface) the File, View and Pages menus.

use crate::grid::*;
use crate::keys::{Func, Input};
use crate::page::Page;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    /// percent of the printed size
    Zoom(u32),
    Full,
    Facing,
    /// so many pages at once
    Thumbs(u32),
}

impl Mode {
    /// As the settings keep it (`preview_view`): the view the preview was
    /// left in is the one it opens in (5.1 and 6.2, measured; 5.1 keeps it
    /// for the next start of the program too).
    fn text(self) -> String {
        match self {
            Mode::Zoom(p) => format!("zoom {p}"),
            Mode::Full => "full".into(),
            Mode::Facing => "facing".into(),
            Mode::Thumbs(n) => format!("thumbs {n}"),
        }
    }

    fn parse(s: &str) -> Mode {
        let mut w = s.split_whitespace();
        let (name, n) = (w.next().unwrap_or(""), w.next().and_then(|n| n.parse::<u32>().ok()));
        match (name, n) {
            ("zoom", Some(p)) => Mode::Zoom(p.clamp(10, 1000)),
            ("facing", _) => Mode::Facing,
            ("thumbs", Some(n)) => Mode::Thumbs(n.clamp(1, 255)),
            _ => Mode::Full,
        }
    }
}

/// Where a zoomed page is shown first (5.1): WPU from the top of the page.
#[derive(Clone, Copy, Debug)]
struct Aim {
    /// the line at the top of the editing window (None: the page starts
    /// in the window)
    top: Option<i32>,
    /// the line of the cursor: its top and bottom
    cur: (i32, i32),
}

/// What a key, a menu item or a button asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cmd {
    Z100,
    Z200,
    In,
    Out,
    Area,
    Select,
    Reset,
    Full,
    Facing,
    ThumbMenu,
    Thumb(u32),
    ThumbOther,
    Bar,
    BarSetup,
    Goto,
    Prev,
    Next,
    BlackWhite,
    Close,
}

/// The pull-down menus of the 6.x interface (the fourth hangs off View).
const MENUS: [(&str, &[(&str, Cmd)]); 4] = [
    ("~File", &[("~Setup: Black and White", Cmd::BlackWhite), ("~Close", Cmd::Close)]),
    (
        "~View",
        &[
            ("~100% View", Cmd::Z100),
            ("~200% View", Cmd::Z200),
            ("Zoom ~In", Cmd::In),
            ("Zoom ~Out", Cmd::Out),
            ("Zoom ~Area", Cmd::Area),
            ("Se~lect Area...", Cmd::Select),
            ("~Reset", Cmd::Reset),
            ("~Full Page", Cmd::Full),
            ("Fa~cing Pages", Cmd::Facing),
            ("~Thumbnails", Cmd::ThumbMenu),
            ("~Button Bar", Cmd::Bar),
            ("Button Bar ~Setup", Cmd::BarSetup),
        ],
    ),
    ("~Pages", &[("~Go To Page...", Cmd::Goto), ("~Previous Page", Cmd::Prev), ("~Next Page", Cmd::Next)]),
    ("Thumbnails", &[("~1 Page", Cmd::Thumb(1)), ("~2 Page", Cmd::Thumb(2)), ("~4 Page", Cmd::Thumb(4)), ("~8 Page", Cmd::Thumb(8)), ("~32 Page", Cmd::Thumb(32)), ("~Other...", Cmd::ThumbOther)]),
];

/// The Button Bar: label and what it does.
const BAR: [(&str, Cmd); 12] = [
    ("Close", Cmd::Close),
    ("100%", Cmd::Z100),
    ("200%", Cmd::Z200),
    ("Zoom+", Cmd::In),
    ("Zoom-", Cmd::Out),
    ("Area", Cmd::Area),
    ("Full", Cmd::Full),
    ("Facing", Cmd::Facing),
    ("Thumbs", Cmd::Thumb(8)),
    ("Prev", Cmd::Prev),
    ("Next", Cmd::Next),
    ("GoTo", Cmd::Goto),
];

/// The key that asks for a command on the main screen (both interfaces).
fn key_of(c: Cmd) -> Input {
    Input::Char(match c {
        Cmd::Z100 => '1',
        Cmd::Z200 => '2',
        Cmd::Full => '3',
        Cmd::Facing => '4',
        Cmd::In => '+',
        Cmd::Out => '-',
        Cmd::Area => 'a',
        Cmd::Select => 'l',
        Cmd::Reset => 'r',
        Cmd::Thumb(_) => 't',
        Cmd::Goto => 'g',
        Cmd::Bar => 'b',
        Cmd::Prev => return Input::Func(Func::PgUp),
        Cmd::Next => return Input::Func(Func::PgDn),
        _ => return Input::Func(Func::Exit),
    })
}

#[derive(Clone, PartialEq, Debug)]
enum Sub {
    None,
    /// 5 on the 5.1 line: how many pages
    Thumbs,
    /// 6 on the 5.1 line: In, Out, Area, Select Area, Reset
    Zoom,
    /// a number is typed: Go to page, or the number of thumbnails
    Num { goto: bool, text: String },
    /// a rectangle on the full page (WPU): Zoom Area sizes it, Select Area
    /// moves the window of the zoom over the page
    Area { zoom: bool, r: (i32, i32, i32, i32), corner: Option<(i32, i32)> },
    Menu { m: usize, sel: usize },
}

#[derive(Clone, Copy)]
struct Geom {
    w: usize,
    h: usize,
    ch: usize,
    cols: usize,
    rows: usize,
}

/// Where the pages stand in the window: the area below the bars (pixels)
/// and every page shown (index, x, y, w, h; y from the top of the area).
struct Lay {
    ay: i32,
    aw: i32,
    ah: i32,
    scale: f64,
    pages: Vec<(usize, i32, i32, i32, i32)>,
}

const PAD: i32 = 10;
const GAP: i32 = 20;
const BG: u32 = 0x5A5A5A;
/// Mouse: a cell of the page area (Select(CELL + row * cols + col)).
const CELL: usize = 1 << 24;
/// Pixels per WPU at 100%.
const P100: f64 = 96.0 / 1200.0;

pub struct ViewDoc {
    pages: Vec<Page>,
    page: usize,
    mode: Mode,
    scroll_y: i32,
    scroll_x: i32,
    /// the pages are the sides of booklet sheets, in printing order
    booklet: bool,
    sub: Sub,
    /// text and graphics in black and white (6.x: Setup)
    black_white: bool,
    note: Option<String>,
    geom: Cell<Geom>,
    /// Home pressed once or twice before an arrow (as in the document)
    home: u8,
    /// the page shown first: leaving from another page puts the cursor
    /// at the top of that one (as 5.1)
    start: usize,
    /// the number of each page as the document numbers it (a New Page
    /// Number counts on from its number)
    nums: Vec<u32>,
    /// not scrolled yet: the part of the page to show (the size of the
    /// window is known only when it is drawn)
    aim: Option<Aim>,
    /// where the page stood when it was opened scrolled down
    home_y: i32,
}

impl ViewDoc {
    pub fn new(wp: &mut Wp, page: u32) -> ViewDoc {
        let pages = crate::print::pages_of(wp);
        let idx = (page as usize).saturating_sub(1).min(pages.len().saturating_sub(1));
        let booklet = crate::pagex::booklet() && crate::pagex::booklet_paper(&wp.ed_ref().layout).is_some();
        let infos = {
            let e = wp.ed();
            e.ensure_layout();
            crate::fmt::page_infos(&e.doc, &e.layout)
        };
        let mut v = ViewDoc::of(pages, if booklet { 0 } else { idx }, booklet, wp.cols, wp.rows);
        // (sheets of labels and of a booklet count by sheet)
        if !booklet && !infos.is_empty() && v.pages.len() >= infos.len() {
            let last = infos[infos.len() - 1].num;
            v.nums = (0..v.pages.len()).map(|k| infos.get(k).map_or(last + (k + 1 - infos.len()) as u32, |i| i.num)).collect();
        }
        v.mode = Mode::parse(&wp.settings.preview_view);
        // (6.2, measured: always the top of the page)
        if !booklet && !crate::dlg::on() {
            v.aim = Self::aim_of(wp, v.pages.len());
        }
        v
    }

    /// 5.1 (measured): an enlarged page opens with the line at the top of
    /// the editing window at its top, a page that starts in the window
    /// with its own top.  None where the page shown is not that of the
    /// cursor (a note, sheets of labels).
    fn aim_of(wp: &mut Wp, sheets: usize) -> Option<Aim> {
        if wp.in_sub_editor() {
            return None;
        }
        let e = wp.ed();
        e.ensure_layout();
        let l = &e.layout;
        if sheets < l.pages as usize {
            return None;
        }
        let cur = l.lines.get(l.line_of(e.cursor))?;
        let first = l.lines.iter().position(|x| x.page == cur.page)?;
        let top = (first..l.lines.len()).find(|&li| l.drow_of_line(li) >= e.top_row)?;
        let top = (top > first && l.lines[top].page == cur.page).then(|| l.lines[top].y);
        Some(Aim { top, cur: (cur.y, cur.y + cur.height) })
    }

    /// The scroll `aim` asks for at this scale, in a window `ah` high: as
    /// 5.1, but always with the line of the cursor in view (5.1 leaves it
    /// below the window when 200% shows fewer lines than the text screen).
    fn aimed(a: Aim, scale: f64, ah: i32) -> i32 {
        let px = |v: i32| PAD + (v as f64 * scale) as i32;
        let y = a.top.map_or(0, px).max(px(a.cur.1) + PAD - ah);
        y.min(px(a.cur.0)).max(0)
    }

    /// The first key or click: from here on the page scrolls from where it
    /// was shown.
    fn take_aim(&mut self, wp: &Wp) {
        let Some(a) = self.aim.filter(|_| matches!(self.mode, Mode::Zoom(_))) else {
            self.aim = None;
            return;
        };
        let l = self.lay(self.geom.get(), self.top_rows(wp));
        self.scroll_y = Self::aimed(a, l.scale, l.ah).min(self.max_scroll_y(wp));
        self.home_y = self.scroll_y;
        self.aim = None;
    }

    /// The number of page `k` as the document numbers it.
    fn num(&self, k: usize) -> u32 {
        self.nums.get(k).copied().or_else(|| self.pages.get(k).map(|p| p.number)).unwrap_or(1)
    }

    /// Leaving, as 5.1 does (measured): on another page than the one shown
    /// first the cursor goes to the first line of the page shown; scrolled
    /// down from the top of a zoomed page, to the first line at or below
    /// the top of the part in view (whether its bottom was seen or not).
    /// The editing screen then shows the cursor's line on its third row,
    /// as 5.1 redraws it; on the page shown first, not scrolled, the cursor
    /// stays where it was (5.1 puts its line on the third row as well; the
    /// 6.2 interface leaves the screen as it was).  In a footnote, header
    /// or other sub-editor nothing moves: the pages are those of the
    /// document, the cursor is in the note's text.
    fn leave(&self, wp: &mut Wp) {
        let view = self.mode.text();
        if wp.settings.preview_view != view {
            wp.settings.preview_view = view;
            let _ = wp.settings.save();
        }
        if self.booklet || wp.in_sub_editor() {
            return;
        }
        let (from, top_seen, _) = self.part_seen(wp);
        let rows = wp.doc_rows().max(1);
        // (opened scrolled down: not scrolled since)
        let stands = if self.home_y > 0 { self.scroll_y.clamp(0, self.max_scroll_y(wp)) == self.home_y } else { top_seen };
        let same = self.page == self.start && stands;
        if same && crate::dlg::on() {
            return;
        }
        let Some(n) = self.pages.get(self.page).map(|p| p.number) else { return };
        let e = wp.ed();
        e.ensure_layout();
        // (sheets of labels hold several pages: no page of the text to go to)
        if !same && self.pages.len() < e.layout.pages as usize {
            return;
        }
        if !same {
            e.goto_page(n);
            let lines: Vec<usize> = (0..e.layout.lines.len()).filter(|&li| e.layout.lines[li].page == n).collect();
            let (Some(&first), Some(&last)) = (lines.first(), lines.last()) else { return };
            let li = if top_seen { first } else { lines.iter().copied().find(|&li| e.layout.lines[li].y >= from).unwrap_or(last) };
            e.cursor = e.line_home(li);
            e.settle();
        }
        let li = e.cur_line();
        e.top_row = e.layout.drow_of_line(li).saturating_sub(2.min(rows - 1));
    }

    /// The part of the page in view: where it starts (WPU from the top of
    /// the page), and whether the top and the bottom of the page are seen.
    fn part_seen(&self, wp: &Wp) -> (i32, bool, bool) {
        if !matches!(self.mode, Mode::Zoom(_)) {
            return (0, true, true);
        }
        let l = self.lay(self.geom.get(), self.top_rows(wp));
        let Some(&(_, _, y, _, ph)) = l.pages.first() else { return (0, true, true) };
        let a = (-y).max(0);
        ((a as f64 / l.scale.max(1e-9)) as i32, a == 0, l.ah - y >= ph)
    }

    /// Tests: the view, and the part of the page in view (WPU).
    #[cfg(test)]
    pub(crate) fn view_name(&self) -> String {
        self.mode.text()
    }
    #[cfg(test)]
    pub(crate) fn range_seen(&self, wp: &Wp) -> (i32, i32) {
        let l = self.lay(self.geom.get(), self.top_rows(wp));
        let y = l.pages.first().map_or(0, |p| p.2);
        (((-y).max(0) as f64 / l.scale) as i32, ((l.ah - y) as f64 / l.scale) as i32)
    }

    fn of(pages: Vec<Page>, page: usize, booklet: bool, cols: usize, rows: usize) -> ViewDoc {
        let geom = Cell::new(Geom { w: cols * 13, h: rows * 26, ch: 26, cols, rows });
        let nums = pages.iter().map(|p| p.number).collect();
        ViewDoc { pages, page, mode: Mode::Full, scroll_y: 0, scroll_x: 0, booklet, sub: Sub::None, black_white: false, note: None, geom, home: 0, start: page, nums, aim: None, home_y: 0 }
    }

    /// The rows the menu bar and the Button Bar take (6.x interface).
    fn top_rows(&self, wp: &Wp) -> usize {
        if crate::dlg::on() { 1 + wp.settings.preview_bar as usize } else { 0 }
    }

    fn lay(&self, gm: Geom, top: usize) -> Lay {
        let off_y = gm.h.saturating_sub(gm.ch * gm.rows) / 2;
        let ay = if top > 0 { (off_y + top * gm.ch) as i32 } else { 0 };
        let by = ((off_y + gm.rows.saturating_sub(1) * gm.ch).min(gm.h)) as i32;
        let (aw, ah) = (gm.w as i32, (by - ay).max(1));
        let mut l = Lay { ay, aw, ah, scale: P100, pages: vec![] };
        let Some(page) = self.pages.get(self.page) else { return l };
        let (pwu, phu) = (page.width.max(1) as f64, page.height.max(1) as f64);
        let fit = |nx: i32, ny: i32| (((aw - 2 * PAD - (nx - 1) * GAP) as f64 / (pwu * nx as f64)).min((ah - 2 * PAD - (ny - 1) * GAP) as f64 / (phu * ny as f64))).max(0.0005);
        let size = |p: &Page, s: f64| ((p.width as f64 * s) as i32, (p.height as f64 * s) as i32);
        let mode = if matches!(self.sub, Sub::Area { .. }) { Mode::Full } else { self.mode };
        match mode {
            Mode::Full => {
                l.scale = fit(1, 1);
                let (pw, ph) = size(page, l.scale);
                l.pages.push((self.page, (aw - pw) / 2, PAD, pw, ph));
            }
            Mode::Zoom(p) => {
                l.scale = p as f64 / 100.0 * P100;
                let (pw, ph) = size(page, l.scale);
                let x = if pw + 2 * PAD <= aw { (aw - pw) / 2 } else { PAD - self.scroll_x.clamp(0, pw + 2 * PAD - aw) };
                let scroll_y = self.aim.map_or(self.scroll_y, |a| Self::aimed(a, l.scale, ah));
                let y = PAD - scroll_y.clamp(0, (ph + 2 * PAD - ah).max(0));
                l.pages.push((self.page, x, y, pw, ph));
            }
            Mode::Facing => {
                l.scale = fit(2, 1);
                let (pw, ph) = size(page, l.scale);
                // even on the left, odd on the right
                let (lf, rt) = if self.num(self.page) % 2 == 0 { (Some(self.page), (self.page + 1 < self.pages.len()).then_some(self.page + 1)) } else { (self.page.checked_sub(1), Some(self.page)) };
                let x0 = (aw - (pw * 2 + GAP)) / 2;
                if let Some(k) = lf {
                    l.pages.push((k, x0, PAD, pw, ph));
                }
                if let Some(k) = rt {
                    l.pages.push((k, x0 + pw + GAP, PAD, pw, ph));
                }
            }
            Mode::Thumbs(n) => {
                let n = n.clamp(1, 255) as i32;
                // the arrangement that shows the pages largest
                let cols = (1..=n).max_by(|&a, &b| fit(a, (n + a - 1) / a).total_cmp(&fit(b, (n + b - 1) / b)).then(b.cmp(&a))).unwrap_or(1);
                let rows = (n + cols - 1) / cols;
                l.scale = fit(cols, rows);
                let (pw, ph) = size(page, l.scale);
                let first = self.page / n as usize * n as usize;
                let x0 = (aw - (cols * pw + (cols - 1) * GAP)) / 2;
                for k in 0..n as usize {
                    if first + k >= self.pages.len() {
                        break;
                    }
                    let (c, r) = (k as i32 % cols, k as i32 / cols);
                    let (w, h) = size(&self.pages[first + k], l.scale);
                    l.pages.push((first + k, x0 + c * (pw + GAP), PAD + r * (ph + GAP), w.min(pw), h.min(ph)));
                }
            }
        }
        l
    }

    /// The scale now, in percent of the printed size.
    fn percent(&self, wp: &Wp) -> u32 {
        ((self.lay(self.geom.get(), self.top_rows(wp)).scale / P100 * 100.0).round() as u32).max(1)
    }

    /// How many pages a PgDn goes on.
    fn step(&self) -> usize {
        match self.mode {
            Mode::Facing => 2,
            Mode::Thumbs(n) => n.max(1) as usize,
            _ => 1,
        }
    }

    fn go(&mut self, page: usize) {
        self.page = page.min(self.pages.len().saturating_sub(1));
        self.scroll_y = 0;
        self.home_y = 0;
    }

    fn set_mode(&mut self, m: Mode) {
        self.mode = m;
        self.scroll_x = 0;
        self.scroll_y = 0;
        self.home_y = 0;
    }

    /// The window of a zoom of `pct` percent, in WPU.
    fn window_wpu(&self, wp: &Wp, pct: u32) -> (i32, i32) {
        let l = self.lay(self.geom.get(), self.top_rows(wp));
        let s = pct as f64 / 100.0 * P100;
        (((l.aw - 2 * PAD) as f64 / s) as i32, ((l.ah - 2 * PAD) as f64 / s) as i32)
    }

    fn start_area(&mut self, wp: &Wp, zoom: bool) {
        let Some(p) = self.pages.get(self.page) else { return };
        let (pw, ph) = (p.width, p.height);
        let r = if zoom {
            (pw / 4, ph / 4, pw / 2, ph / 2)
        } else {
            // the window of the zoom in use (200% when there is none)
            let pct = if let Mode::Zoom(z) = self.mode { z } else { 200 };
            let (w, h) = self.window_wpu(wp, pct);
            let (w, h) = (w.min(pw), h.min(ph));
            ((pw - w) / 2, (ph - h) / 2, w, h)
        };
        self.sub = Sub::Area { zoom, r, corner: None };
    }

    /// Enter in Zoom Area / Select Area: show that rectangle.
    fn accept_area(&mut self, wp: &Wp) {
        let Sub::Area { zoom, r: (x, y, w, h), .. } = self.sub.clone() else { return };
        self.sub = Sub::None;
        let l = self.lay(self.geom.get(), self.top_rows(wp));
        let pct = if zoom {
            let s = ((l.aw - 2 * PAD) as f64 / w.max(1) as f64).min((l.ah - 2 * PAD) as f64 / h.max(1) as f64);
            ((s / P100 * 100.0) as u32).clamp(10, 1000)
        } else if let Mode::Zoom(z) = self.mode {
            z
        } else {
            200
        };
        self.mode = Mode::Zoom(pct);
        let s = pct as f64 / 100.0 * P100;
        // the middle of the rectangle in the middle of the window
        self.scroll_x = (((x + w / 2) as f64 * s) as i32 + PAD - l.aw / 2).max(0);
        self.scroll_y = (((y + h / 2) as f64 * s) as i32 + PAD - l.ah / 2).max(0);
    }

    fn cmd(&mut self, wp: &mut Wp, c: Cmd) -> Outcome {
        self.sub = Sub::None;
        match c {
            Cmd::Z100 => self.set_mode(Mode::Zoom(100)),
            Cmd::Z200 => self.set_mode(Mode::Zoom(200)),
            Cmd::Full | Cmd::Reset => self.set_mode(Mode::Full),
            Cmd::Facing => self.set_mode(Mode::Facing),
            Cmd::In | Cmd::Out => {
                let p = self.percent(wp);
                let p = if c == Cmd::In { p + p.div_ceil(4) } else { p - p / 5 };
                self.mode = Mode::Zoom(p.clamp(10, 1000));
            }
            Cmd::Area => self.start_area(wp, true),
            Cmd::Select => self.start_area(wp, false),
            Cmd::ThumbMenu => self.sub = if crate::dlg::on() { Sub::Menu { m: 3, sel: 0 } } else { Sub::Thumbs },
            Cmd::Thumb(n) => self.set_mode(Mode::Thumbs(n)),
            Cmd::ThumbOther => self.sub = Sub::Num { goto: false, text: String::new() },
            Cmd::Goto => self.sub = Sub::Num { goto: true, text: String::new() },
            Cmd::Prev => self.go(self.page.saturating_sub(self.step())),
            Cmd::Next => self.go(self.page + self.step()),
            Cmd::Bar => {
                let on = !wp.settings.preview_bar;
                crate::setup::change(wp, |s| s.preview_bar = on);
            }
            Cmd::BarSetup => self.note = Some("The Button Bar of Print Preview has fixed buttons: View, Button Bar shows or hides it".into()),
            Cmd::BlackWhite => self.black_white = !self.black_white,
            Cmd::Close => return Outcome::Close,
        }
        Outcome::Keep
    }

    fn menu_input(&mut self, wp: &mut Wp, i: &Input, m: usize, sel: usize) -> Outcome {
        let items = MENUS[m].1;
        match i {
            Input::Func(Func::Down) => self.sub = Sub::Menu { m, sel: (sel + 1) % items.len() },
            Input::Func(Func::Up) => self.sub = Sub::Menu { m, sel: (sel + items.len() - 1) % items.len() },
            Input::Func(Func::Right) if m < 3 => self.sub = Sub::Menu { m: (m + 1) % 3, sel: 0 },
            Input::Func(Func::Left) if m < 3 => self.sub = Sub::Menu { m: (m + 2) % 3, sel: 0 },
            Input::Func(Func::Left) => self.sub = Sub::Menu { m: 1, sel: 9 },
            Input::Func(Func::Enter) => return self.cmd(wp, items[sel].1),
            Input::Func(Func::AltLetter(c)) => return self.open_menu(*c),
            Input::Func(Func::Cancel | Func::Esc | Func::Exit | Func::MenuBar) => self.sub = Sub::None,
            Input::Char(c) => {
                if let Some(it) = items.iter().find(|it| crate::dlg::mnemonic(it.0) == Some(c.to_ascii_lowercase())) {
                    return self.cmd(wp, it.1);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn open_menu(&mut self, c: char) -> Outcome {
        if let Some(m) = (0..3).find(|&m| crate::dlg::mnemonic(MENUS[m].0) == Some(c.to_ascii_lowercase())) {
            self.sub = Sub::Menu { m, sel: 0 };
        }
        Outcome::Keep
    }

    /// The column the title of menu `m` starts at, on the menu bar.
    fn menu_col(m: usize) -> usize {
        1 + (0..m.min(2)).map(|k| crate::dlg::width(MENUS[k].0) + 2).sum::<usize>()
    }

    /// The cells the open pull-down covers: x, y, w, h.
    fn menu_rect(&self) -> Option<(usize, usize, usize, usize)> {
        let Sub::Menu { m, .. } = self.sub else { return None };
        let items = MENUS[m].1;
        let w = items.iter().map(|it| crate::dlg::width(it.0)).max().unwrap_or(0) + 6;
        let (x, y) = if m == 3 { (Self::menu_col(1) + 16, 10) } else { (Self::menu_col(m).saturating_sub(1), 1) };
        Some((x, y, w, items.len() + 2))
    }

    /// A click on cell (col, row) of the page area, as a place on the
    /// page that is shown whole (WPU).
    fn page_point(&self, wp: &Wp, col: usize, row: usize) -> Option<(i32, i32)> {
        let gm = self.geom.get();
        let l = self.lay(gm, self.top_rows(wp));
        let cw = (gm.w / gm.cols.max(1)).max(1);
        let (ox, oy) = (gm.w.saturating_sub(cw * gm.cols) / 2, gm.h.saturating_sub(gm.ch * gm.rows) / 2);
        let px = (ox + col * cw + cw / 2) as i32;
        let py = (oy + row * gm.ch + gm.ch / 2) as i32 - l.ay;
        let &(k, x, y, _, _) = l.pages.first()?;
        let p = self.pages.get(k)?;
        Some((((px - x) as f64 / l.scale) as i32, ((py - y) as f64 / l.scale) as i32)).map(|(a, b)| (a.clamp(0, p.width), b.clamp(0, p.height)))
    }

    fn area_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some((pw, ph)) = self.pages.get(self.page).map(|p| (p.width, p.height)) else {
            self.sub = Sub::None;
            return Outcome::Keep;
        };
        let Sub::Area { zoom, r, .. } = &mut self.sub else { return Outcome::Keep };
        let (zoom, step) = (*zoom, (pw.max(ph) / 20).max(1));
        match i {
            Input::Func(Func::Left) => r.0 -= step,
            Input::Func(Func::Right) => r.0 += step,
            Input::Func(Func::Up) => r.1 -= step,
            Input::Func(Func::Down) => r.1 += step,
            // Zoom Area: a smaller rectangle zooms further in
            Input::Char('+') if zoom => *r = (r.0 - r.2 / 10, r.1 - r.3 / 10, r.2 + r.2 / 5, r.3 + r.3 / 5),
            Input::Char('-') if zoom => *r = (r.0 + r.2 / 10, r.1 + r.3 / 10, r.2 - r.2 / 5, r.3 - r.3 / 5),
            Input::Func(Func::Enter) => {
                self.accept_area(wp);
                return Outcome::Keep;
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) | Input::Char('0') => {
                self.sub = Sub::None;
                return Outcome::Keep;
            }
            _ => {}
        }
        // not smaller than a tenth of the page (1000%), and on the page
        r.2 = r.2.clamp(pw / 10, pw);
        r.3 = r.3.clamp(ph / 10, ph);
        r.0 = r.0.clamp(0, pw - r.2);
        r.1 = r.1.clamp(0, ph - r.3);
        Outcome::Keep
    }

    fn num_input(&mut self, i: &Input, goto: bool, mut text: String) -> Outcome {
        match i {
            Input::Char(c) if c.is_ascii_digit() && text.len() < 5 => text.push(*c),
            Input::Func(Func::Backspace) => {
                text.pop();
            }
            Input::Func(Func::Enter) => {
                self.sub = Sub::None;
                if let Ok(n) = text.parse::<usize>() {
                    if goto {
                        // the page with this number, else the n-th page
                        let k = (0..self.pages.len()).find(|&k| self.num(k) as usize == n).unwrap_or(n.saturating_sub(1));
                        self.go(k);
                    } else if n >= 1 {
                        self.set_mode(Mode::Thumbs(n.min(255) as u32));
                    }
                }
                return Outcome::Keep;
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => {
                self.sub = Sub::None;
                return Outcome::Keep;
            }
            _ => {}
        }
        self.sub = Sub::Num { goto, text };
        Outcome::Keep
    }

    /// How far down the page can be scrolled (only a zoomed page scrolls).
    fn max_scroll_y(&self, wp: &Wp) -> i32 {
        let l = self.lay(self.geom.get(), self.top_rows(wp));
        match (self.mode, l.pages.first()) {
            (Mode::Zoom(_), Some(&(_, _, _, _, ph))) => (ph + 2 * PAD - l.ah).max(0),
            _ => 0,
        }
    }

    fn main_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let extras = crate::dlg::extras();
        let thumbs = matches!(self.mode, Mode::Thumbs(_));
        // Home, Up/Down: the top or bottom of the page; Home, Home, Up/Down:
        // the first or last page (as in 5.1)
        let home = std::mem::take(&mut self.home);
        match (home, i) {
            (_, Input::Func(Func::Home)) => {
                self.home = (home + 1).min(2);
                self.scroll_x = 0;
                self.scroll_y = 0;
                return Outcome::Keep;
            }
            (2, Input::Func(Func::Up)) => self.go(0),
            (2, Input::Func(Func::Down)) => self.go(self.pages.len().saturating_sub(1)),
            (1, Input::Func(Func::Up)) => self.scroll_y = 0,
            (1, Input::Func(Func::Down)) => self.scroll_y = self.max_scroll_y(wp),
            (1 | 2, Input::Func(Func::Left)) => self.scroll_x = 0,
            (1 | 2, Input::Func(Func::Right)) => self.scroll_x = 20_000,
            _ => return self.main_key(wp, i, extras, thumbs),
        }
        Outcome::Keep
    }

    fn main_key(&mut self, wp: &mut Wp, i: &Input, extras: bool, thumbs: bool) -> Outcome {
        match i {
            Input::Char('1') => return self.cmd(wp, Cmd::Z100),
            Input::Char('2') => return self.cmd(wp, Cmd::Z200),
            Input::Char('3') => return self.cmd(wp, Cmd::Full),
            Input::Char('4') => return self.cmd(wp, Cmd::Facing),
            Input::Func(Func::PgDn) => return self.cmd(wp, Cmd::Next),
            Input::Func(Func::PgUp) => return self.cmd(wp, Cmd::Prev),
            // thumbnails: the arrows walk over the pages
            Input::Func(Func::Right | Func::Down) if thumbs => self.go(self.page + 1),
            Input::Func(Func::Left | Func::Up) if thumbs => self.go(self.page.saturating_sub(1)),
            Input::Func(Func::Enter) if thumbs => self.set_mode(Mode::Full),
            Input::Func(Func::Down) => self.arrow(wp, true),
            Input::Func(Func::Up) => self.arrow(wp, false),
            // Ctrl-minus (Ctrl-+ and Ctrl-Shift-minus come by `zoom`)
            Input::Func(Func::SoftHyphen) => return self.cmd(wp, Cmd::Out),
            Input::Func(Func::Right) => self.scroll_x += 60,
            Input::Func(Func::Left) => self.scroll_x = (self.scroll_x - 60).max(0),
            Input::Func(Func::ScreenDown) => self.scroll_y += 400,
            Input::Func(Func::ScreenUp) => self.scroll_y = (self.scroll_y - 400).max(0),
            Input::Func(Func::GoTo) => return self.cmd(wp, Cmd::Goto),
            Input::Func(Func::Exit) => return Outcome::CloseAll,
            Input::Func(Func::Cancel) | Input::Func(Func::Enter) | Input::Char(' ') | Input::Char('0') => return Outcome::Close,
            Input::Func(Func::AltLetter(c)) if crate::dlg::on() => return self.open_menu(*c),
            Input::Func(Func::MenuBar) if crate::dlg::on() => self.sub = Sub::Menu { m: 0, sel: 0 },
            Input::Char('5') if extras => self.sub = Sub::Thumbs,
            Input::Char('6') if extras => self.sub = Sub::Zoom,
            Input::Char(c) if extras => {
                let c = match c.to_ascii_lowercase() {
                    '+' | '=' => Cmd::In,
                    '-' => Cmd::Out,
                    'a' => Cmd::Area,
                    'l' => Cmd::Select,
                    'r' => Cmd::Reset,
                    't' => Cmd::Thumb(8),
                    'g' => Cmd::Goto,
                    'b' if crate::dlg::on() => Cmd::Bar,
                    _ => return Outcome::Keep,
                };
                return self.cmd(wp, c);
            }
            _ => {}
        }
        // (what is scrolled past the end is taken back when drawing; keep
        // the numbers small all the same)
        self.scroll_x = self.scroll_x.min(20_000);
        self.scroll_y = self.scroll_y.min(40_000);
        Outcome::Keep
    }

    /// Up/Down: a page taller than the window scrolls; at its bottom (or
    /// top), or when the page is seen whole, the next (or previous) page,
    /// from its top (or bottom).
    fn arrow(&mut self, wp: &Wp, down: bool) {
        let max = self.max_scroll_y(wp);
        let y = self.scroll_y.clamp(0, max);
        let last = self.pages.len().saturating_sub(1);
        if down && y < max {
            self.scroll_y = (y + 60).min(max);
        } else if !down && y > 0 {
            self.scroll_y = (y - 60).max(0);
        } else if down && self.page < last {
            self.go(self.page + self.step());
        } else if !down && self.page > 0 {
            self.go(self.page.saturating_sub(self.step()));
            self.scroll_y = self.max_scroll_y(wp);
        } else {
            self.scroll_y = y;
        }
    }

    /// One step of the zoom: in (1), out (-1), the whole page (0).
    fn zoom_step(&mut self, wp: &mut Wp, delta: i32) {
        let c = match delta {
            0 => Cmd::Reset,
            d if d > 0 => Cmd::In,
            _ => Cmd::Out,
        };
        self.cmd(wp, c);
    }

    fn mode_name(&self) -> &'static str {
        match self.mode {
            Mode::Zoom(_) => "Zoom",
            Mode::Full => "Full Page",
            Mode::Facing => "Facing Pages",
            Mode::Thumbs(_) => "Thumbnails",
        }
    }
    fn input_here(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.note = None;
        match self.sub.clone() {
            Sub::None => self.main_input(wp, i),
            Sub::Menu { m, sel } => self.menu_input(wp, i, m, sel),
            Sub::Area { .. } => self.area_input(wp, i),
            Sub::Num { goto, text } => self.num_input(i, goto, text),
            Sub::Thumbs => {
                let c = match i {
                    Input::Char('1') => Cmd::Thumb(1),
                    Input::Char('2') => Cmd::Thumb(2),
                    Input::Char('4') => Cmd::Thumb(4),
                    Input::Char('8') => Cmd::Thumb(8),
                    Input::Char('3') => Cmd::Thumb(32),
                    Input::Char('o' | 'O') => Cmd::ThumbOther,
                    _ => {
                        self.sub = Sub::None;
                        return Outcome::Keep;
                    }
                };
                self.cmd(wp, c)
            }
            Sub::Zoom => {
                // the arrows (and + -) zoom step by step and the line stays
                let step = match i {
                    Input::Func(Func::Up) | Input::Char('+' | '=') => 1,
                    Input::Func(Func::Down | Func::SoftHyphen) | Input::Char('-') => -1,
                    _ => 0,
                };
                if step != 0 {
                    self.zoom_step(wp, step);
                    self.sub = Sub::Zoom;
                    return Outcome::Keep;
                }
                let c = match i {
                    Input::Char('1' | 'i' | 'I') => Cmd::In,
                    Input::Char('2' | 'o' | 'O') => Cmd::Out,
                    Input::Char('3' | 'a' | 'A') => Cmd::Area,
                    Input::Char('4' | 's' | 'S') => Cmd::Select,
                    Input::Char('5' | 'r' | 'R') => Cmd::Reset,
                    _ => {
                        self.sub = Sub::None;
                        return Outcome::Keep;
                    }
                };
                self.cmd(wp, c)
            }
        }
    }
}

impl Screen for ViewDoc {
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        self.take_aim(wp);
        let out = self.input_here(wp, i);
        if matches!(out, Outcome::Close | Outcome::CloseAll) {
            self.leave(wp);
        }
        out
    }
    fn zoom(&mut self, wp: &mut Wp, delta: i32) -> bool {
        self.take_aim(wp);
        let keep = self.sub == Sub::Zoom;
        if matches!(self.sub, Sub::None | Sub::Zoom) {
            self.note = None;
            self.zoom_step(wp, delta);
            if keep {
                self.sub = Sub::Zoom;
            }
        }
        // (the letters of the screen keep their size meanwhile)
        true
    }
    fn wheel(&mut self, wp: &mut Wp, n: i32) -> bool {
        self.take_aim(wp);
        if self.sub == Sub::Zoom {
            for _ in 0..n.unsigned_abs().min(10) {
                self.zoom_step(wp, n.signum());
            }
            self.sub = Sub::Zoom;
            return true;
        }
        if self.sub != Sub::None {
            return false;
        }
        self.note = None;
        self.home = 0;
        let f = if n < 0 { Func::Down } else { Func::Up };
        for _ in 0..n.unsigned_abs().min(10) {
            // a notch: a page when it is seen whole, else three lines' worth
            let k = if self.max_scroll_y(wp) == 0 { 1 } else { 3 };
            for _ in 0..k {
                self.main_input(wp, &Input::Func(f));
            }
        }
        true
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.take_aim(wp);
        if n < CELL {
            // a thumbnail (or one of the facing pages)
            self.go(n);
            if double {
                self.set_mode(Mode::Full);
            }
            return Outcome::Keep;
        }
        let gm = self.geom.get();
        let (col, row) = ((n - CELL) % gm.cols.max(1), (n - CELL) / gm.cols.max(1));
        let Some((x, y)) = self.page_point(wp, col, row) else { return Outcome::Keep };
        let Sub::Area { zoom, r, corner } = &mut self.sub else { return Outcome::Keep };
        if !*zoom {
            // Select Area: the window goes where the click is
            *r = (x - r.2 / 2, y - r.3 / 2, r.2, r.3);
            self.accept_area(wp);
        } else if let Some((cx, cy)) = *corner {
            // Zoom Area: the second corner
            *r = (cx.min(x), cy.min(y), (cx - x).abs().max(1), (cy - y).abs().max(1));
            self.accept_area(wp);
        } else {
            *corner = Some((x, y));
            *r = (x, y, 1, 1);
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        let mut gm = self.geom.get();
        (gm.cols, gm.rows) = (g.cols, g.rows);
        self.geom.set(gm);
        let row = g.rows - 1;
        let six = crate::dlg::on();
        let top = self.top_rows(wp);
        let pg = self.num(self.page);
        let right = format!("{}Doc {} Pg {}", if self.booklet { "Booklet sheets  " } else { "" }, wp.cur + 1, pg);
        // the bottom line: what is asked, else the choices (5.1) or the state (6.x)
        let mut cursor = None;
        let left_end = match &self.sub {
            Sub::Thumbs => {
                let c = g.text_mn(0, row, "Thumbnails: ~1 Page; ~2 Pages; ~4; ~8; ~32; ~Other: ", st, wp.theme.bold);
                cursor = Some(c);
                g.text(c, row, "0", wp.strong())
            }
            Sub::Zoom => {
                let c = g.text_menu(0, row, "Zoom: 1 ~In; 2 ~Out; 3 ~Area; 4 ~Select Area; 5 ~Reset: ", st, wp.theme.bold);
                cursor = Some(c);
                g.text(c, row, "0", wp.strong())
            }
            Sub::Num { goto, text } => {
                let c = g.text(0, row, if *goto { "Go to page: " } else { "Number of pages (1-255): " }, wp.strong());
                let c = g.text(c, row, text, wp.strong());
                cursor = Some(c);
                c
            }
            Sub::Area { zoom: true, corner, .. } => g.text(0, row, if corner.is_some() { "Zoom Area: click the opposite corner" } else { "Zoom Area: arrows move, + - size, Enter zooms; or click two corners" }, st),
            Sub::Area { .. } => g.text(0, row, "Select Area: arrows move, Enter shows it; or click the place", st),
            _ if self.note.is_some() => g.text(0, row, self.note.as_deref().unwrap_or(""), st),
            _ if six => {
                let inch = |v: i32| format!("{:.2}", v as f64 / 1200.0).trim_end_matches('0').trim_end_matches('.').to_string();
                let paper = self.pages.get(self.page).map(|p| format!("{} x {}", inch(p.width), inch(p.height))).unwrap_or_default();
                let bw = if self.black_white { "  Black and White" } else { "" };
                g.text(0, row, &format!("{}  Scale: {}%  Paper Size: {}{bw}", self.mode_name(), self.percent(wp), paper), st)
            }
            _ => {
                let menu = if crate::dlg::extras() { "1 100%  2 200%  3 Full Page  4 Facing Pages  5 Thumbnails  6 Zoom: " } else { "1 100%  2 200%  3 Full Page  4 Facing Pages: " };
                let c = if six { g.text(0, row, menu, st) } else { g.text_menu(0, row, menu, st, wp.theme.bold) };
                let n = match self.mode {
                    Mode::Zoom(100) => "1",
                    Mode::Zoom(200) => "2",
                    Mode::Full => "3",
                    Mode::Facing => "4",
                    Mode::Thumbs(_) => "5",
                    Mode::Zoom(_) => "6",
                };
                cursor = Some(c);
                g.text(c, row, n, wp.strong())
            }
        };
        // (5.1 with the extras: the zoom in use too, where there is room)
        let zoomed = format!("{}%  {right}", self.percent(wp));
        if !six && crate::dlg::extras() && left_end + 1 + zoomed.chars().count() < g.cols {
            g.text(g.cols - zoomed.chars().count() - 1, row, &zoomed, st);
        } else if left_end + 1 + right.chars().count() < g.cols {
            g.text(g.cols - right.chars().count() - 1, row, &right, st);
        } else if left_end + 8 < g.cols {
            let short = format!("Pg {pg}");
            g.text(g.cols - short.len() - 1, row, &short, st);
        }
        g.cursor = cursor.map(|c| (c, row));
        // the page area: the mouse
        let l = self.lay(gm, top);
        let cw = (gm.w / gm.cols.max(1)).max(1) as i32;
        let (ox, oy) = ((gm.w as i32 - cw * gm.cols as i32).max(0) / 2, (gm.h as i32 - (gm.ch * gm.rows) as i32).max(0) / 2);
        if matches!(self.sub, Sub::Area { .. }) {
            for r in top..row {
                for c in 0..g.cols {
                    wp.hit(r, c, c + 1, HitAction::Select(CELL + r * g.cols + c));
                }
            }
        } else if self.sub == Sub::None && matches!(self.mode, Mode::Thumbs(_) | Mode::Facing) {
            for &(k, x, y, w, h) in &l.pages {
                let (c0, c1) = (((x - ox).max(0) / cw) as usize, (((x + w - ox).max(0) + cw - 1) / cw) as usize);
                let (r0, r1) = (((y + l.ay - oy).max(0) / gm.ch as i32) as usize, ((y + h + l.ay - oy).max(0) / gm.ch as i32) as usize);
                for r in r0.max(top)..=r1.min(row.saturating_sub(1)) {
                    wp.hit(r, c0, c1.min(g.cols), HitAction::Select(k));
                }
            }
        }
        if !six {
            return;
        }
        // 6.x: the menu bar, the Button Bar, the open pull-down
        use crate::dlg::{BOX, BTN, MN, SEL};
        g.fill_row(0, 0, g.cols, ' ', BOX);
        let open = if let Sub::Menu { m, .. } = self.sub { Some(if m == 3 { 1 } else { m }) } else { None };
        for m in 0..3 {
            let x = Self::menu_col(m);
            let e = if open == Some(m) { g.text(x, 0, &MENUS[m].0.replace('~', ""), SEL) } else { g.text_mn(x, 0, MENUS[m].0, BOX, MN) };
            wp.hit(0, x, e, HitAction::Input(Input::Func(Func::AltLetter(crate::dlg::mnemonic(MENUS[m].0).unwrap_or('f')))));
        }
        if wp.settings.preview_bar {
            g.fill_row(1, 0, g.cols, ' ', BOX);
            let mut x = 1;
            for (label, c) in BAR {
                if x + label.len() >= g.cols {
                    break;
                }
                let e = g.text(x, 1, label, BTN);
                if self.sub == Sub::None {
                    wp.hit(1, x, e, HitAction::Input(key_of(c)));
                }
                x = e + 1;
            }
        }
        if let (Some((x, y, w, h)), Sub::Menu { m, sel }) = (self.menu_rect(), &self.sub) {
            crate::dlg::inner(g, x, y, w, h, "");
            for (k, it) in MENUS[*m].1.iter().enumerate() {
                let on = match it.1 {
                    Cmd::Bar => wp.settings.preview_bar,
                    Cmd::BlackWhite => self.black_white,
                    _ => false,
                };
                let label = format!("{}{}", it.0, if on { " *" } else if it.1 == Cmd::ThumbMenu { " \u{25ba}" } else { "" });
                if k == *sel {
                    g.fill_row(y + 1 + k, x + 1, x + w - 1, ' ', SEL);
                    g.text(x + 2, y + 1 + k, &label.replace('~', ""), SEL);
                } else {
                    g.text_mn(x + 2, y + 1 + k, &label, BOX, MN);
                }
                if let Some(c) = crate::dlg::mnemonic(it.0) {
                    wp.hit(y + 1 + k, x, x + w, HitAction::Input(Input::Char(c)));
                }
            }
        }
    }
    fn draw_pixels(&self, wp: &Wp, buf: &mut [u32], w: usize, h: usize, cell_h: usize) -> bool {
        let mut gm = self.geom.get();
        (gm.w, gm.h, gm.ch) = (w, h, cell_h.max(1));
        self.geom.set(gm);
        let l = self.lay(gm, self.top_rows(wp));
        let (aw, ah) = (l.aw.max(0) as usize, (l.ah.max(0) as usize).min(h.saturating_sub(l.ay.max(0) as usize)));
        if aw == 0 || ah == 0 || buf.len() < w * h {
            return true;
        }
        let mut px = vec![BG; aw * ah];
        for &(k, x, y, _, _) in &l.pages {
            crate::pagerender::render_page(&self.pages[k], &mut px, aw, ah, x, y, l.scale);
        }
        let mut frame = |x0: i32, y0: i32, x1: i32, y1: i32, c: u32| {
            for t in 0..2 {
                for x in (x0 - t).max(0)..(x1 + t).min(aw as i32) {
                    for y in [y0 - t, y1 + t - 1] {
                        if y >= 0 && (y as usize) < ah {
                            px[y as usize * aw + x as usize] = c;
                        }
                    }
                }
                for y in (y0 - t).max(0)..(y1 + t).min(ah as i32) {
                    for x in [x0 - t, x1 + t - 1] {
                        if x >= 0 && (x as usize) < aw {
                            px[y as usize * aw + x as usize] = c;
                        }
                    }
                }
            }
        };
        if let Sub::Area { r, .. } = &self.sub {
            if let Some(&(_, x, y, _, _)) = l.pages.first() {
                let s = l.scale;
                frame(x + (r.0 as f64 * s) as i32, y + (r.1 as f64 * s) as i32, x + ((r.0 + r.2) as f64 * s) as i32, y + ((r.1 + r.3) as f64 * s) as i32, 0xE02020);
            }
        } else if matches!(self.mode, Mode::Thumbs(n) if n > 1) {
            // the page PgUp, PgDn and Enter go from
            if let Some(&(_, x, y, w, h)) = l.pages.iter().find(|p| p.0 == self.page) {
                frame(x - 2, y - 2, x + w + 2, y + h + 2, 0x40C0FF);
            }
        }
        if self.black_white {
            for p in &mut px {
                let (r, g, b) = (*p >> 16 & 255, *p >> 8 & 255, *p & 255);
                *p = ((r * 30 + g * 59 + b * 11) / 100) * 0x010101;
            }
        }
        // the open pull-down stays on top of the pages
        let cw = (w / gm.cols.max(1)).max(1);
        let (ox, oy) = (w.saturating_sub(cw * gm.cols) / 2, h.saturating_sub(gm.ch * gm.rows) / 2);
        let keep = self.menu_rect().map(|(x, y, mw, mh)| (ox + x * cw, oy + y * gm.ch, ox + (x + mw) * cw, oy + (y + mh) * gm.ch));
        for y in 0..ah {
            let by = y + l.ay.max(0) as usize;
            let (src, dst) = (&px[y * aw..(y + 1) * aw], &mut buf[by * w..by * w + aw.min(w)]);
            match keep {
                Some((x0, y0, x1, y1)) if by >= y0 && by < y1 => {
                    let n = dst.len();
                    let (x0, x1) = (x0.min(n), x1.min(n));
                    dst[..x0].copy_from_slice(&src[..x0]);
                    dst[x1..].copy_from_slice(&src[x1..n]);
                }
                _ => dst.copy_from_slice(&src[..dst.len()]),
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages(n: u32) -> Vec<Page> {
        (1..=n).map(|k| Page { number: k, width: 10200, height: 13200, ..Default::default() }).collect()
    }

    fn view(wp: &Wp, n: u32) -> ViewDoc {
        ViewDoc::of(pages(n), 0, false, wp.cols, wp.rows)
    }

    fn keys(v: &mut ViewDoc, wp: &mut Wp, s: &str) {
        for c in s.chars() {
            v.input(wp, &Input::Char(c));
        }
    }

    fn bottom(v: &ViewDoc, wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        v.draw(wp, &mut g);
        (0..80).map(|c| g.get(c, 24).unwrap().ch).collect::<String>().trim_end().to_string()
    }

    fn top(v: &ViewDoc, wp: &Wp, row: usize) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        v.draw(wp, &mut g);
        (0..80).map(|c| g.get(c, row).unwrap().ch).collect::<String>().trim_end().to_string()
    }

    /// Home, Home, Up/Down: the first and last page; Home, Up/Down: the top
    /// and bottom of the page (issue #7).
    #[test]
    fn view_document_home_keys() {
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let mut v = view(&wp, 6);
        let k = |v: &mut ViewDoc, wp: &mut Wp, fs: &[Func]| {
            for f in fs {
                v.input(wp, &Input::Func(*f));
            }
        };
        k(&mut v, &mut wp, &[Func::Home, Func::Home, Func::Down]);
        assert_eq!(v.page, 5);
        k(&mut v, &mut wp, &[Func::PgUp, Func::PgUp]);
        assert_eq!(v.page, 3);
        k(&mut v, &mut wp, &[Func::Home, Func::Home, Func::Up]);
        assert_eq!(v.page, 0);
        // a Down after Home alone moves within the page, not to another page
        keys(&mut v, &mut wp, "2");
        k(&mut v, &mut wp, &[Func::Home, Func::Down]);
        let max = v.max_scroll_y(&wp);
        assert!(max > 0 && v.scroll_y == max && v.page == 0, "{} {}", v.scroll_y, max);
        // and Up from there scrolls at once (nothing past the end)
        k(&mut v, &mut wp, &[Func::Up]);
        assert_eq!(v.scroll_y, max - 60);
        k(&mut v, &mut wp, &[Func::Home, Func::Up]);
        assert_eq!((v.scroll_y, v.page), (0, 0));
        // the Home is used up by the arrow: a later Down is one step
        k(&mut v, &mut wp, &[Func::Down]);
        assert_eq!(v.scroll_y, 60);
    }

    /// The 5.1 keys stay; the line of 5.1 is unchanged when Setup hides
    /// the extras, and has 5 and 6 behind it otherwise.
    #[test]
    fn view_document_keys_of_51() {
        crate::dlg::set(false);
        crate::dlg::set_extras(false);
        let mut wp = Wp::new(80, 25);
        let mut v = view(&wp, 5);
        assert_eq!(bottom(&v, &wp), format!("1 100%  2 200%  3 Full Page  4 Facing Pages: 3{}Doc 1 Pg 1", " ".repeat(23)));
        keys(&mut v, &mut wp, "1");
        assert_eq!(v.mode, Mode::Zoom(100));
        keys(&mut v, &mut wp, "2");
        assert_eq!(v.mode, Mode::Zoom(200));
        keys(&mut v, &mut wp, "4");
        assert_eq!(v.mode, Mode::Facing);
        v.input(&mut wp, &Input::Func(Func::PgDn));
        assert_eq!(v.page, 2);
        // hidden extras do nothing
        keys(&mut v, &mut wp, "5t+a");
        assert_eq!((v.mode, v.sub.clone()), (Mode::Facing, Sub::None));
        crate::dlg::set_extras(true);
        keys(&mut v, &mut wp, "3");
        assert!(bottom(&v, &wp).starts_with("1 100%  2 200%  3 Full Page  4 Facing Pages  5 Thumbnails  6 Zoom: 3"), "{}", bottom(&v, &wp));
        assert!(matches!(v.input(&mut wp, &Input::Func(Func::Cancel)), Outcome::Close));
        assert!(matches!(v.input(&mut wp, &Input::Func(Func::Exit)), Outcome::CloseAll));
    }

    #[test]
    fn thumbnails_and_go_to() {
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        let mut wp = Wp::new(80, 25);
        let mut v = view(&wp, 40);
        keys(&mut v, &mut wp, "5");
        assert!(bottom(&v, &wp).starts_with("Thumbnails: 1 Page; 2 Pages; 4; 8; 32; Other: 0"), "{}", bottom(&v, &wp));
        keys(&mut v, &mut wp, "8");
        assert_eq!(v.mode, Mode::Thumbs(8));
        let l = v.lay(v.geom.get(), 0);
        assert_eq!(l.pages.len(), 8);
        // every thumbnail is whole, inside the area, and they do not overlap
        for (k, &(_, x, y, w, h)) in l.pages.iter().enumerate() {
            assert!(x >= 0 && y >= 0 && x + w <= l.aw && y + h <= l.ah, "{k}: {x},{y} {w}x{h} in {}x{}", l.aw, l.ah);
            for &(_, x2, y2, w2, h2) in &l.pages[k + 1..] {
                assert!(x + w <= x2 || x2 + w2 <= x || y + h <= y2 || y2 + h2 <= y);
            }
        }
        // PgDn: the next eight; the last screen holds what is left
        v.input(&mut wp, &Input::Func(Func::PgDn));
        assert_eq!(v.page, 8);
        v.input(&mut wp, &Input::Func(Func::Right));
        assert_eq!(v.page, 9);
        keys(&mut v, &mut wp, "53");
        assert_eq!(v.mode, Mode::Thumbs(32));
        assert_eq!(v.lay(v.geom.get(), 0).pages.len(), 32);
        v.input(&mut wp, &Input::Func(Func::PgDn));
        assert_eq!(v.lay(v.geom.get(), 0).pages.len(), 8);
        // Other: any number up to 255
        keys(&mut v, &mut wp, "5o");
        assert!(bottom(&v, &wp).starts_with("Number of pages (1-255): "));
        keys(&mut v, &mut wp, "6");
        v.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(v.mode, Mode::Thumbs(6));
        // a click on a thumbnail goes to its page, a double click shows it whole
        v.mouse_select(&mut wp, 3, false);
        assert_eq!((v.page, v.mode), (3, Mode::Thumbs(6)));
        v.mouse_select(&mut wp, 4, true);
        assert_eq!((v.page, v.mode), (4, Mode::Full));
        // Ctrl-Home: Go to page
        v.input(&mut wp, &Input::Func(Func::GoTo));
        keys(&mut v, &mut wp, "17");
        assert!(bottom(&v, &wp).starts_with("Go to page: 17 "));
        v.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(v.page, 16);
        v.input(&mut wp, &Input::Func(Func::GoTo));
        keys(&mut v, &mut wp, "999");
        v.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(v.page, 39);
    }

    #[test]
    fn zoom_in_out_area_and_select() {
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        let mut wp = Wp::new(80, 25);
        let mut v = view(&wp, 3);
        keys(&mut v, &mut wp, "1+");
        assert_eq!(v.mode, Mode::Zoom(125));
        keys(&mut v, &mut wp, "-");
        assert_eq!(v.mode, Mode::Zoom(100));
        for _ in 0..40 {
            keys(&mut v, &mut wp, "+");
        }
        assert_eq!(v.mode, Mode::Zoom(1000));
        keys(&mut v, &mut wp, "6");
        assert!(bottom(&v, &wp).starts_with("Zoom: 1 In; 2 Out; 3 Area; 4 Select Area; 5 Reset: 0"));
        keys(&mut v, &mut wp, "5");
        assert_eq!(v.mode, Mode::Full);
        // Zoom Area with the keys: the rectangle fills the window
        keys(&mut v, &mut wp, "63");
        assert!(matches!(v.sub, Sub::Area { zoom: true, r: (2550, 3300, 5100, 6600), .. }), "{:?}", v.sub);
        keys(&mut v, &mut wp, "--");
        v.input(&mut wp, &Input::Func(Func::Left));
        let Sub::Area { r, .. } = v.sub.clone() else { panic!() };
        v.input(&mut wp, &Input::Func(Func::Enter));
        let Mode::Zoom(z) = v.mode else { panic!("{:?}", v.mode) };
        let l = v.lay(v.geom.get(), 0);
        let s = z as f64 / 100.0 * P100;
        assert!((r.2 as f64 * s) as i32 <= l.aw && (r.3 as f64 * s) as i32 <= l.ah, "{z}% {r:?}");
        assert!((r.3 as f64 * s) as i32 > l.ah * 8 / 10 || (r.2 as f64 * s) as i32 > l.aw * 8 / 10, "{z}% {r:?}");
        // the rectangle's left edge is in the window
        let (_, x, y, _, _) = l.pages[0];
        assert!(x + (r.0 as f64 * s) as i32 >= 0 && y + (r.1 as f64 * s) as i32 >= 0);
        // Zoom Area with the mouse: two corners
        keys(&mut v, &mut wp, "3a");
        let cols = v.geom.get().cols;
        v.mouse_select(&mut wp, CELL + 5 * cols + 34, false);
        assert!(matches!(v.sub, Sub::Area { corner: Some(_), .. }));
        v.mouse_select(&mut wp, CELL + 9 * cols + 44, false);
        assert_eq!(v.sub, Sub::None);
        assert!(matches!(v.mode, Mode::Zoom(z) if z > 200), "{:?}", v.mode);
        // Select Area: the zoom stays, the window moves
        keys(&mut v, &mut wp, "2l");
        assert!(matches!(v.sub, Sub::Area { zoom: false, .. }));
        v.input(&mut wp, &Input::Func(Func::Down));
        v.input(&mut wp, &Input::Func(Func::Down));
        v.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(v.mode, Mode::Zoom(200));
        assert!(v.scroll_y > 0);
        // Esc leaves the area without a change
        keys(&mut v, &mut wp, "3a");
        v.input(&mut wp, &Input::Func(Func::Cancel));
        assert_eq!((v.mode, v.sub.clone()), (Mode::Full, Sub::None));
    }

    /// The 6.x interface: the menus File, View and Pages, the Button Bar.
    #[test]
    fn print_preview_menus_of_62() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.preview_bar = true;
        wp.settings.interface = "62".into();
        let mut v = view(&wp, 9);
        assert_eq!(top(&v, &wp, 0), " File  View  Pages");
        assert_eq!(top(&v, &wp, 1), " Close 100% 200% Zoom+ Zoom- Area Full Facing Thumbs Prev Next GoTo");
        assert!(bottom(&v, &wp).starts_with("Full Page  Scale: "), "{}", bottom(&v, &wp));
        assert!(bottom(&v, &wp).contains("Paper Size: 8.5 x 11"), "{}", bottom(&v, &wp));
        // Alt-V: the View menu
        v.input(&mut wp, &Input::Func(Func::AltLetter('v')));
        assert_eq!(v.sub, Sub::Menu { m: 1, sel: 0 });
        let mut g = Grid::new(80, 25, wp.theme.normal);
        v.draw(&wp, &mut g);
        let s: String = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>().join("\n");
        for it in ["100% View", "200% View", "Zoom In", "Zoom Out", "Zoom Area", "Select Area...", "Reset", "Full Page", "Facing Pages", "Thumbnails", "Button Bar *", "Button Bar Setup"] {
            assert!(s.contains(it), "{it}\n{s}");
        }
        // T Thumbnails, 4: four pages
        keys(&mut v, &mut wp, "t");
        assert_eq!(v.sub, Sub::Menu { m: 3, sel: 0 });
        keys(&mut v, &mut wp, "4");
        assert_eq!((v.mode, v.sub.clone()), (Mode::Thumbs(4), Sub::None));
        // Alt-P, N: next page (the next four)
        v.input(&mut wp, &Input::Func(Func::AltLetter('p')));
        keys(&mut v, &mut wp, "n");
        assert_eq!(v.page, 4);
        // the arrows and Enter: View, Zoom In
        v.input(&mut wp, &Input::Func(Func::MenuBar));
        v.input(&mut wp, &Input::Func(Func::Right));
        v.input(&mut wp, &Input::Func(Func::Down));
        v.input(&mut wp, &Input::Func(Func::Down));
        v.input(&mut wp, &Input::Func(Func::Enter));
        assert!(matches!(v.mode, Mode::Zoom(_)));
        // View, Button Bar hides the bar and is remembered
        v.input(&mut wp, &Input::Func(Func::AltLetter('v')));
        keys(&mut v, &mut wp, "b");
        assert!(!wp.settings.preview_bar);
        assert_eq!(top(&v, &wp, 1), "");
        assert!(wp.settings.text().contains("preview_bar=no\n"));
        // File, Setup: black and white; File, Close
        v.input(&mut wp, &Input::Func(Func::AltLetter('f')));
        keys(&mut v, &mut wp, "s");
        assert!(v.black_white && bottom(&v, &wp).contains("Black and White"));
        v.input(&mut wp, &Input::Func(Func::AltLetter('f')));
        assert!(matches!(v.input(&mut wp, &Input::Char('c')), Outcome::Close));
        crate::dlg::set(false);
    }

    /// A document of four pages (aaa, bbb, ccc, ddd), its numbering
    /// starting at `start` when given.
    fn four_pages(start: Option<u32>) -> Wp {
        use crate::doc::{Code, El};
        let mut wp = Wp::new(80, 25);
        let mut els = vec![];
        if let Some(n) = start {
            els.push(El::Code(Code::PageNumber(n)));
        }
        for (k, w) in ["aaa", "bbb", "ccc", "ddd"].iter().enumerate() {
            if k > 0 {
                els.push(El::Code(Code::HPg));
            }
            els.extend(w.chars().map(El::Ch));
        }
        let e = wp.ed();
        e.doc.els = els;
        e.cursor = 0;
        e.relayout();
        wp
    }

    fn cursor_page(wp: &mut Wp) -> u32 {
        crate::print::current_page(wp)
    }

    /// Issue 23: leaving the preview on another page puts the cursor at the
    /// top of that page (as 5.1); leaving on the page it opened on moves
    /// nothing.
    #[test]
    fn leaving_goes_to_the_page_shown() {
        crate::dlg::set(false);
        let mut wp = four_pages(None);
        // the cursor in the middle of "bbb" stays there when nothing is paged
        let b = wp.ed_ref().doc.els.iter().position(|e| *e == crate::doc::El::Ch('b')).unwrap() + 1;
        wp.ed().cursor = b;
        let pg = cursor_page(&mut wp);
        let mut v = ViewDoc::new(&mut wp, pg);
        assert_eq!(v.page, 1);
        keys(&mut v, &mut wp, "2");
        assert!(matches!(v.input(&mut wp, &Input::Func(Func::Exit)), Outcome::CloseAll));
        assert_eq!(wp.ed_ref().cursor, b);
        // to page 4 and back out with Esc (to the Print menu): page 4, at its top
        let pg = cursor_page(&mut wp);
        let mut v = ViewDoc::new(&mut wp, pg);
        v.input(&mut wp, &Input::Func(Func::PgDn));
        v.input(&mut wp, &Input::Func(Func::PgDn));
        assert!(matches!(v.input(&mut wp, &Input::Func(Func::Cancel)), Outcome::Close));
        assert_eq!(cursor_page(&mut wp), 4);
        assert_eq!(wp.ed_ref().doc.els[wp.ed_ref().cursor], crate::doc::El::Ch('d'));
        // Go To page 1, F7: the top of the document
        let pg = cursor_page(&mut wp);
        let mut v = ViewDoc::new(&mut wp, pg);
        v.input(&mut wp, &Input::Func(Func::GoTo));
        keys(&mut v, &mut wp, "1");
        v.input(&mut wp, &Input::Func(Func::Enter));
        v.input(&mut wp, &Input::Func(Func::Exit));
        assert_eq!(wp.ed_ref().cursor, 0);
        // 6.x: File, Close does the same
        crate::dlg::set(true);
        let pg = cursor_page(&mut wp);
        let mut v = ViewDoc::new(&mut wp, pg);
        v.input(&mut wp, &Input::Func(Func::PgDn));
        v.input(&mut wp, &Input::Func(Func::AltLetter('f')));
        assert!(matches!(v.input(&mut wp, &Input::Char('c')), Outcome::Close));
        assert_eq!(cursor_page(&mut wp), 2);
        crate::dlg::set(false);
    }

    /// Issue 23: a document numbered from 30 shows "Pg 30" and Go To takes
    /// the document's numbers (as 5.1).
    #[test]
    fn page_numbers_of_the_document() {
        crate::dlg::set(false);
        crate::dlg::set_extras(false);
        let mut wp = four_pages(Some(30));
        let mut v = ViewDoc::new(&mut wp, 1);
        assert!(bottom(&v, &wp).ends_with("Doc 1 Pg 30"), "{}", bottom(&v, &wp));
        v.input(&mut wp, &Input::Func(Func::PgDn));
        assert!(bottom(&v, &wp).ends_with("Doc 1 Pg 31"), "{}", bottom(&v, &wp));
        v.input(&mut wp, &Input::Func(Func::GoTo));
        keys(&mut v, &mut wp, "33");
        v.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(v.page, 3);
        assert!(bottom(&v, &wp).ends_with("Doc 1 Pg 33"), "{}", bottom(&v, &wp));
        // Facing Pages: the even number (30) on the left
        keys(&mut v, &mut wp, "4");
        v.page = 0;
        let l = v.lay(v.geom.get(), 0);
        assert_eq!(l.pages.iter().map(|p| p.0).collect::<Vec<_>>(), [0, 1]);
        // and a document without the code counts from 1
        let mut wp = four_pages(None);
        let v = ViewDoc::new(&mut wp, 3);
        assert!(bottom(&v, &wp).ends_with("Doc 1 Pg 3"), "{}", bottom(&v, &wp));
        crate::dlg::set_extras(true);
    }

    /// Issue 23 (last comment), as measured on 5.1: leaving the preview
    /// on another page, the cursor is on the first line of that page;
    /// scrolled down a zoomed page (to its middle or to its bottom), on
    /// the first line at or below the top of the part in view; the line of
    /// the cursor on the third row of the editing screen.  On the page
    /// shown first, not scrolled, the cursor stays (its line on the third
    /// row too in 5.1; nothing moves in the 6.2 interface).
    #[test]
    fn leaving_shows_the_part_of_the_page_in_view() {
        use crate::doc::{Code, El};
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let mut els = vec![];
        for k in 1..=150 {
            els.extend(format!("L{k:03}").chars().map(El::Ch));
            els.push(El::Code(Code::HRt));
        }
        let e = wp.ed();
        e.doc.els = els;
        e.cursor = 0;
        e.relayout();
        assert!(e.layout.pages >= 3);
        // the text of a row of the editing window
        let row = |wp: &Wp, r: usize| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            (0..g.cols).map(|c| g.get(c, wp.doc_top() + r).unwrap().ch).collect::<String>().trim().to_string()
        };
        let line_text = |wp: &Wp, li: usize| {
            let e = wp.ed_ref();
            let l = &e.layout.lines[li];
            e.doc.els[l.start..l.end].iter().filter_map(|x| if let El::Ch(c) = x { Some(*c) } else { None }).collect::<String>()
        };
        let cur_li = |wp: &Wp| wp.ed_ref().layout.line_of(wp.ed_ref().cursor);
        let page_lines = |wp: &Wp, p: u32| (0..wp.ed_ref().layout.lines.len()).filter(|&li| wp.ed_ref().layout.lines[li].page == p).collect::<Vec<_>>();
        row(&wp, 0);
        // Full Page, page 2: the cursor on its first line, on the third row
        let mut v = ViewDoc::new(&mut wp, 1);
        v.input(&mut wp, &Input::Func(Func::PgDn));
        v.input(&mut wp, &Input::Func(Func::Exit));
        let p2 = page_lines(&wp, 2);
        assert_eq!(wp.ed_ref().cursor, wp.ed_ref().layout.lines[p2[0]].start);
        assert_eq!(row(&wp, 2), line_text(&wp, p2[0]));
        // page 3 at 100%, scrolled to its bottom: the cursor on the first line in view
        let mut v = ViewDoc::new(&mut wp, 2);
        keys(&mut v, &mut wp, "1");
        v.input(&mut wp, &Input::Func(Func::PgDn));
        v.input(&mut wp, &Input::Func(Func::Home));
        v.input(&mut wp, &Input::Func(Func::Down));
        assert!(v.page == 2 && v.scroll_y > 0);
        let (from, _, bottom) = v.part_seen(&wp);
        assert!(bottom);
        v.input(&mut wp, &Input::Func(Func::Exit));
        let p3 = page_lines(&wp, 3);
        let li = cur_li(&wp);
        let k = p3.iter().position(|&l| l == li).unwrap();
        assert!(k > 5 && wp.ed_ref().layout.lines[li].y >= from && wp.ed_ref().layout.lines[p3[k - 1]].y < from, "{k}");
        assert_eq!(wp.ed_ref().cursor, wp.ed_ref().layout.lines[li].start);
        assert_eq!(row(&wp, 2), line_text(&wp, li));
        // page 2 at 100%, scrolled to the middle: the first line in view
        let mut v = ViewDoc::new(&mut wp, 3);
        keys(&mut v, &mut wp, "1");
        v.input(&mut wp, &Input::Func(Func::PgUp));
        v.scroll_y = v.max_scroll_y(&wp) / 2;
        let (from, top, bottom) = v.part_seen(&wp);
        assert!(from > 0 && !top && !bottom);
        v.input(&mut wp, &Input::Func(Func::Exit));
        let li = cur_li(&wp);
        let k = p2.iter().position(|&l| l == li).unwrap();
        assert!(k > 5 && k + 5 < p2.len(), "{k} of {}", p2.len());
        assert!(wp.ed_ref().layout.lines[li].y >= from && wp.ed_ref().layout.lines[p2[k - 1]].y < from);
        assert_eq!(row(&wp, 2), line_text(&wp, li));
        // the same page, not scrolled: the cursor stays, its line on the third row
        wp.ed().cursor = wp.ed_ref().layout.lines[p2[10]].start + 2;
        wp.ed().top_row = 0;
        let before = wp.ed_ref().cursor;
        let pg = crate::print::current_page(&mut wp);
        let mut v = ViewDoc::new(&mut wp, pg);
        keys(&mut v, &mut wp, "1");
        v.input(&mut wp, &Input::Func(Func::Exit));
        assert_eq!(wp.ed_ref().cursor, before);
        assert_eq!(row(&wp, 2), line_text(&wp, p2[10]));
        // (in the 6.2 interface nothing moves)
        crate::dlg::set(true);
        wp.ed().top_row = 5;
        let mut v = ViewDoc::new(&mut wp, pg);
        keys(&mut v, &mut wp, "1");
        v.input(&mut wp, &Input::Func(Func::Exit));
        assert_eq!((wp.ed_ref().cursor, wp.ed_ref().top_row), (before, 5));
        crate::dlg::set(false);
    }

    /// Issue 23: Ctrl-+ / Ctrl-minus zoom the pages step by step (not the
    /// letters of the screen); in the Zoom line Up and Down step on and
    /// the line stays until another choice.
    #[test]
    fn zoom_that_repeats() {
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        let mut wp = Wp::new(80, 25);
        let size = wp.settings.zoom_px;
        let mut v = view(&wp, 3);
        bottom(&v, &wp);
        let full = v.percent(&wp);
        assert!(v.zoom(&mut wp, 1));
        assert_eq!(v.mode, Mode::Zoom(full + full.div_ceil(4)));
        v.zoom(&mut wp, 1);
        let Mode::Zoom(z2) = v.mode else { panic!() };
        assert!(z2 > full + full.div_ceil(4));
        // Ctrl-minus (the soft hyphen key) and Ctrl-Shift-minus: out
        v.input(&mut wp, &Input::Func(Func::SoftHyphen));
        v.zoom(&mut wp, -1);
        assert!(matches!(v.mode, Mode::Zoom(z) if z < z2), "{:?}", v.mode);
        // Ctrl-0: the whole page
        v.zoom(&mut wp, 0);
        assert_eq!(v.mode, Mode::Full);
        assert_eq!(wp.settings.zoom_px, size);
        // through the Wp: the screen on top takes the zoom
        wp.push(Box::new(view(&wp, 3)));
        assert!(wp.screen_zoom(1));
        wp.screens.clear();
        assert!(!wp.screen_zoom(1));
        // 6 Zoom, then Up Up Up Down: the line stays, the zoom shows on it
        keys(&mut v, &mut wp, "1");
        keys(&mut v, &mut wp, "6");
        for f in [Func::Up, Func::Up, Func::Up, Func::Down] {
            v.input(&mut wp, &Input::Func(f));
            assert_eq!(v.sub, Sub::Zoom);
        }
        let Mode::Zoom(z) = v.mode else { panic!() };
        assert_eq!(z, 158);
        let b = bottom(&v, &wp);
        assert!(b.starts_with("Zoom: 1 In; 2 Out; 3 Area; 4 Select Area; 5 Reset: 0") && b.ends_with("158%  Doc 1 Pg 1"), "{b}");
        // the wheel there zooms too
        v.wheel(&mut wp, 1);
        assert!(matches!(v.mode, Mode::Zoom(z) if z > 158) && v.sub == Sub::Zoom);
        // 5 Reset ends it
        keys(&mut v, &mut wp, "5");
        assert_eq!((v.mode, v.sub.clone()), (Mode::Full, Sub::None));
        // the main line unchanged, the zoom where there is room
        assert!(!bottom(&v, &wp).contains('%') || bottom(&v, &wp).starts_with("1 100%"));
        let mut g = Grid::new(100, 25, wp.theme.normal);
        v.draw(&wp, &mut g);
        let line: String = (0..100).map(|c| g.get(c, 24).unwrap().ch).collect();
        assert!(line.trim_end().ends_with(&format!("{}%  Doc 1 Pg 1", v.percent(&wp))), "{line}");
    }

    /// Issue 23: Up and Down scroll a zoomed page and go on over the
    /// page's end to the next or previous page; a page seen whole goes by
    /// pages; the wheel does the same.
    #[test]
    fn arrows_scroll_across_pages() {
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let mut v = view(&wp, 3);
        bottom(&v, &wp);
        let k = |v: &mut ViewDoc, wp: &mut Wp, f: Func, n: usize| {
            for _ in 0..n {
                v.input(wp, &Input::Func(f));
            }
        };
        // the whole page: Down and Up are the next and previous page
        k(&mut v, &mut wp, Func::Down, 1);
        assert_eq!(v.page, 1);
        k(&mut v, &mut wp, Func::Up, 1);
        assert_eq!(v.page, 0);
        k(&mut v, &mut wp, Func::Up, 1);
        assert_eq!(v.page, 0);
        // 200%: Down scrolls to the bottom, then the top of the next page
        keys(&mut v, &mut wp, "2");
        let max = v.max_scroll_y(&wp);
        assert!(max > 60);
        k(&mut v, &mut wp, Func::Down, 1);
        assert_eq!((v.page, v.scroll_y), (0, 60));
        k(&mut v, &mut wp, Func::Down, 1000);
        assert_eq!((v.page, v.scroll_y), (2, max), "the last page stays at its bottom");
        k(&mut v, &mut wp, Func::Up, (max as usize).div_ceil(60));
        assert_eq!((v.page, v.scroll_y), (2, 0));
        // at the top Up goes to the bottom of the previous page
        k(&mut v, &mut wp, Func::Up, 1);
        assert_eq!((v.page, v.scroll_y), (1, max));
        k(&mut v, &mut wp, Func::Down, 1);
        assert_eq!((v.page, v.scroll_y), (2, 0));
        // PgUp and PgDn: a page, from its top
        v.input(&mut wp, &Input::Func(Func::PgUp));
        assert_eq!((v.page, v.scroll_y), (1, 0));
        // the wheel: three steps a notch, over the end of the page too
        v.wheel(&mut wp, -1);
        assert_eq!((v.page, v.scroll_y), (1, 180));
        v.wheel(&mut wp, 4);
        // (3 Ups to the top, 1 to the bottom of page 1, 8 more)
        assert!(max > 480);
        assert_eq!((v.page, v.scroll_y), (0, max - 480));
        // a page seen whole: a page a notch
        keys(&mut v, &mut wp, "3");
        v.go(0);
        v.wheel(&mut wp, -2);
        assert_eq!(v.page, 2);
        v.wheel(&mut wp, 1);
        assert_eq!(v.page, 1);
        // Facing Pages go by two
        let mut v = view(&wp, 6);
        keys(&mut v, &mut wp, "4");
        bottom(&v, &wp);
        k(&mut v, &mut wp, Func::Down, 1);
        assert_eq!(v.page, 2);
    }

    /// The pages are painted below the bars and above the bottom line;
    /// an open menu is not painted over.
    #[test]
    fn pixels_stay_in_their_area() {
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.preview_bar = true;
        let mut v = view(&wp, 9);
        let (w, h, ch) = (800usize, 500usize, 20usize);
        let mut buf = vec![0x123456u32; w * h];
        assert!(v.draw_pixels(&wp, &mut buf, w, h, ch));
        assert!(buf[..w * 2 * ch].iter().all(|&p| p == 0x123456), "the bars are painted over");
        assert!(buf[w * 24 * ch..].iter().all(|&p| p == 0x123456), "the bottom line is painted over");
        assert!(buf[w * 2 * ch..w * 24 * ch].iter().all(|&p| p != 0x123456));
        assert!(buf.contains(&0xFFFFFF));
        v.input(&mut wp, &Input::Func(Func::AltLetter('v')));
        let mut buf = vec![0x123456u32; w * h];
        v.draw_pixels(&wp, &mut buf, w, h, ch);
        let (x, y, mw, mh) = v.menu_rect().unwrap();
        for r in y.max(2)..y + mh {
            assert!(buf[r * ch * w + x * 10..r * ch * w + (x + mw) * 10].iter().all(|&p| p == 0x123456), "row {r}");
        }
        // thumbnails: the page PgDn goes from has a frame
        v.input(&mut wp, &Input::Func(Func::Cancel));
        keys(&mut v, &mut wp, "t");
        let mut buf = vec![0u32; w * h];
        v.draw_pixels(&wp, &mut buf, w, h, ch);
        assert!(buf.contains(&0x40C0FF));
        // black and white: no colour is left
        v.black_white = true;
        v.draw_pixels(&wp, &mut buf, w, h, ch);
        assert!(buf[w * 2 * ch..w * 24 * ch].iter().all(|&p| p >> 16 == p & 255 && p >> 8 & 255 == p & 255));
        crate::dlg::set(false);
    }
}
