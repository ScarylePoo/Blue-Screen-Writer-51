//! The letters and the window: how many lines and columns a window shows,
//! how large it must be for letters of a given height (Screen Size, Larger
//! and Smaller text), and the shape it keeps while it is resized (Keep
//! Proportions).  Everything here is reckoned without a window; `app.rs`
//! carries it out.

use crate::ui::Wp;
use std::cell::Cell;
use std::time::{Duration, Instant};

/// What the text grid of a window follows from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geo {
    /// Width / height of a cell of the screen font (`Renderer::cell_aspect`).
    pub aspect: f32,
    /// The Window Margin setting.
    pub margin: u32,
    /// A fixed text screen (`/ss=`, Classic 80 columns): columns, rows.
    pub fixed: Option<(usize, usize)>,
    /// Letters of a fixed height in pixels (0: as the window has room).
    pub zoom: u32,
    /// Whole page: the rows a page needs.
    pub page_rows: Option<usize>,
    /// The columns of the widest line (Chinese, Japanese ...).
    pub wide: usize,
}

impl Geo {
    pub fn of(wp: &Wp, aspect: f32) -> Geo {
        let s = &wp.settings;
        let fixed = match wp.screen_size {
            Some((rows, cols)) => Some((cols, rows)),
            None => (s.screen_mode == "classic").then(|| (80, s.rows.max(25))),
        };
        Geo {
            aspect: aspect.max(0.3),
            margin: s.window_margin,
            fixed,
            zoom: s.zoom_px,
            // (a page and the status lines)
            page_rows: (s.screen_mode == "page").then(|| (wp.page_lines() + 3).max(25)),
            wide: wp.ed_ref().layout.wide_cols.max(0) as usize,
        }
    }

    /// The margin at the edges of a window `w`x`h` (pixels).
    pub fn margin(&self, w: usize, h: usize) -> usize {
        if self.margin == 0 {
            return 0;
        }
        let ch = match self.fixed {
            Some((_, rows)) => h as f32 / rows as f32,
            None => self.cell_h(w, h),
        };
        crate::render::margin_px(self.margin, ch).min(w / 8).min(h / 8)
    }

    /// The columns and rows of a window `w`x`h`.
    pub fn grid(&self, w: usize, h: usize) -> (usize, usize) {
        if let Some(f) = self.fixed {
            return f;
        }
        // the window less the margin
        let m = 2 * self.margin(w, h);
        let (w, h) = (w.saturating_sub(m).max(1), h.saturating_sub(m).max(1));
        let cell_h = self.cell_h(w, h);
        let cell_w = (cell_h * self.aspect).max(4.0);
        let cols = ((w as f32 / cell_w) as usize).clamp(80, 400);
        let rows = ((h as f32 / cell_h) as usize).clamp(25, 200);
        (cols, rows)
    }

    /// The height of a cell of a screen that grows with the window.
    fn cell_h(&self, w: usize, h: usize) -> f32 {
        let (w, h) = (w as f32, h as f32);
        let cell_h = if self.zoom > 0 {
            self.zoom as f32
        } else if let Some(need_rows) = self.page_rows {
            // as large as possible while a whole page (plus status lines) fits,
            // but never smaller than readable and at least 80 columns wide
            (h / need_rows as f32).max(15.0).min(w / (80.0 * self.aspect))
        } else {
            // large letters like the classic screen: 80 columns fill the
            // window width (and at least 25 lines fit).  Chinese/Japanese
            // lines are wider on screen than on paper (two columns per
            // character): then just enough columns for the widest line.
            let want = if self.wide > 80 { (self.wide + 2).min(130) as f32 } else { 80.0 };
            (w / (want * self.aspect)).min(h / 25.0)
        };
        cell_h.max(8.0)
    }

    /// The smallest window whose letters are `px` high: all of a fixed
    /// screen, else 80 columns and 25 lines.
    pub fn need(&self, px: u32) -> (u32, u32) {
        let px = px.max(1) as f32;
        let m = 2.0 * crate::render::margin_px(self.margin, px) as f32;
        let (cols, rows) = self.fixed.unwrap_or((80, 25));
        ((cols as f32 * px * self.aspect + m).ceil() as u32, (rows as f32 * px + m).ceil() as u32)
    }
}

// ------------------------------------------------------- larger, smaller

/// What the window is asked for: letters `px` high.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ask {
    pub px: u32,
    /// The window may get larger for them (not with the mouse wheel).
    pub grow: bool,
    /// At the start of the program: no message.
    pub start: bool,
}

/// The window as it is and as it may become (pixels, without the frame).
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub now: (u32, u32),
    pub min: (u32, u32),
    pub max: (u32, u32),
    /// Not maximized and not over the whole screen.
    pub free: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    /// The window stays; the letters asked for have room in it.
    Keep,
    /// The window gets this size, for letters this high.
    Resize((u32, u32), u32),
    /// No larger (or, a fixed screen, no other) letters are possible.
    Limit,
}

thread_local! {
    static ASK: Cell<Option<Ask>> = const { Cell::new(None) };
}

pub fn ask(a: Ask) {
    ASK.with(|c| c.set(Some(a)));
}

/// What was asked for since the last time (app.rs, before it draws).
pub fn take_ask() -> Option<Ask> {
    ASK.with(|c| c.take())
}

/// The window for the letters asked for.  A fixed screen: the window takes
/// the size of that screen, larger or smaller.  Else a window that is
/// large enough stays (smaller letters show more of the text), and one
/// too small for 80 columns and 25 lines grows.
pub fn plan(g: &Geo, a: Ask, room: &Room) -> Plan {
    let fits = |n: (u32, u32), r: (u32, u32)| n.0 <= r.0 && n.1 <= r.1;
    if g.fixed.is_none() && fits(g.need(a.px), room.now) {
        return Plan::Keep;
    }
    if !room.free || !a.grow {
        return Plan::Limit;
    }
    let max = (room.max.0.max(room.now.0), room.max.1.max(room.now.1));
    let Some(px) = (crate::setup::MIN_ZOOM_PX..=a.px).rev().find(|&p| fits(g.need(p), max)) else { return Plan::Limit };
    let n = g.need(px);
    let to = match g.fixed {
        // (the shape of the screen also where the window gets no smaller)
        Some(_) if n.0 < room.min.0 || n.1 < room.min.1 => {
            let p = (px..=crate::setup::MAX_ZOOM_PX).find(|&p| fits(room.min, g.need(p))).unwrap_or(px);
            g.need(p)
        }
        Some(_) => n,
        None => (n.0.max(room.now.0), n.1.max(room.now.1)),
    };
    // (a pixel or two is no other size)
    if to.0.abs_diff(room.now.0) <= 2 && to.1.abs_diff(room.now.1) <= 2 { Plan::Limit } else { Plan::Resize(to, px) }
}

/// Where a window at `pos` of size `size` (with its frame) goes so that it
/// is on the monitor (None: it stays).
pub fn on_monitor(pos: (i32, i32), size: (u32, u32), mon: (i32, i32), mon_size: (u32, u32)) -> Option<(i32, i32)> {
    let fit = |p: i32, s: u32, m: i32, ms: u32| if p + s as i32 > m + ms as i32 { (m + ms as i32 - s as i32).max(m).min(p) } else { p };
    let to = (fit(pos.0, size.0, mon.0, mon_size.0), fit(pos.1, size.1, mon.1, mon_size.1));
    (to != pos).then_some(to)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Larger,
    Smaller,
    Smallest,
    /// By so many pixels (the zoom keys and the wheel).
    By(i32),
}

/// The height of the letters now: as drawn last, but no more than chosen.
/// (A height chosen that the window had no room for does not count.)
fn px_now(chosen: u32, fixed: bool, drawn: Option<usize>) -> u32 {
    match drawn {
        Some(h) if fixed || chosen == 0 => h as u32,
        Some(h) => chosen.min(h as u32),
        None if chosen > 0 => chosen,
        None => 18,
    }
}

/// The height `step` leads to from letters `now` high.
pub fn next_px(now: u32, step: Step) -> u32 {
    use crate::setup::{MAX_ZOOM_PX, MIN_ZOOM_PX};
    // (a step one can see, on a screen of small pixels too)
    let d = (now / 6).max(4) as i32;
    let to = match step {
        Step::Larger => now as i32 + d,
        Step::Smaller => now as i32 - d,
        Step::Smallest => 0,
        Step::By(n) => now as i32 + n,
    };
    to.clamp(MIN_ZOOM_PX as i32, MAX_ZOOM_PX as i32) as u32
}

pub const NO_SMALLER: &str = "NOTE: The letters are as small as the screen draws them";
pub const NO_LARGER: &str = "NOTE: The letters are as large as the screen draws them";
/// The letters fill the window, which cannot or may not grow.
pub const FULL: &str = "NOTE: No larger letters: 80 columns and 25 lines fill the window";
pub const FULL_WHEEL: &str = "NOTE: 80 columns fill the window; Ctrl+= makes the window larger";
pub const FIXED_FULL: &str = "NOTE: The size of this text screen follows the window, which has no other size";
pub const FIXED_WHEEL: &str = "NOTE: A fixed text screen: Ctrl+= and Ctrl+Shift+- size the window";
pub const PAGES: &str = "NOTE: This sizes the menus; Ctrl+= and Ctrl+Shift+- zoom the pages";
pub const SS_LEFT: &str = "NOTE: The text screen of the /ss switch is left until the next start";
pub const SS_STAYS: &str = "NOTE: Fixed text screen (/ss): Setup, Display, Screen Size leaves it";

/// Screen Size: larger or smaller letters, from those on the screen now.
/// The screen of `/ss=` keeps its lines and columns (its window changes);
/// Classic 80 columns gives way to a screen that grows with the window.
pub fn step(wp: &mut Wp, step: Step, grow: bool) {
    let ss = wp.screen_size.is_some();
    let fixed = ss || wp.settings.screen_mode == "classic";
    let now = px_now(wp.settings.zoom_px, fixed, crate::help_topics::cell_height());
    let to = next_px(now, step);
    if !ss {
        wp.settings.zoom_px = to;
        wp.settings.screen_mode = "fit".into();
        if let Err(e) = wp.settings.save() {
            wp.flash(&format!("ERROR: cannot save settings — {e}"));
        }
    }
    if to == now && matches!(step, Step::Smaller | Step::Smallest) || to == now && matches!(step, Step::By(n) if n < 0) {
        wp.flash(NO_SMALLER);
        return;
    }
    if to == now {
        wp.flash(NO_LARGER);
        return;
    }
    if crate::pagemode::active(wp) {
        wp.flash(PAGES);
    }
    ask(Ask { px: to, grow, start: false });
}

/// Automatic, Whole page, Classic 80 columns, Text Screen Type: the screen
/// of the `/ss` switch gives way, or the choice would do nothing.
pub fn leave_ss(wp: &mut Wp) {
    if wp.screen_size.take().is_some() {
        wp.flash(SS_LEFT);
    }
}

/// The message for a plan that is `Limit`.
pub fn limit_message(g: &Geo, a: Ask) -> &'static str {
    match (g.fixed.is_some(), a.grow) {
        (true, true) => FIXED_FULL,
        (true, false) => FIXED_WHEEL,
        (false, true) => FULL,
        (false, false) => FULL_WHEEL,
    }
}

// ------------------------------------------------------ keep proportions

/// The shape a window keeps: that of `cols`x`rows` cells of the screen font.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub geo: Geo,
    pub cols: usize,
    pub rows: usize,
}

impl Shape {
    /// The height for a window `w` wide.
    pub fn height_for(&self, w: u32) -> u32 {
        let cols = self.cols as f32 * self.geo.aspect;
        let m = 2.0 * crate::render::margin_px(self.geo.margin, w as f32 / cols) as f32;
        let h = ((w as f32 - m).max(1.0) / cols * self.rows as f32 + m).round() as u32;
        self.exact(h, |h| (w, h))
    }

    /// The width for a window `h` high.
    pub fn width_for(&self, h: u32) -> u32 {
        let m = 2.0 * crate::render::margin_px(self.geo.margin, h as f32 / self.rows as f32) as f32;
        let w = ((h as f32 - m).max(1.0) / self.rows as f32 * self.cols as f32 * self.geo.aspect + m).round() as u32;
        self.exact(w, |w| (w, h))
    }

    /// `n`, or the length a few pixels beside it with which the window has
    /// the same columns and rows as before (rounding could cost a line).
    /// (Letters of a fixed height: the columns and rows change anyway.)
    fn exact(&self, n: u32, size: impl Fn(u32) -> (u32, u32)) -> u32 {
        let same = |n: u32| {
            let (w, h) = size(n);
            self.geo.grid(w as usize, h as usize) == (self.cols, self.rows)
        };
        if self.geo.fixed.is_some() || self.geo.zoom > 0 {
            return n;
        }
        (0..=6u32).flat_map(|d| [n + d, n.saturating_sub(d)]).find(|&n| same(n)).unwrap_or(n)
    }

    /// `want`, or the largest window of this shape with room in `max`.
    fn within(&self, mut want: (u32, u32), max: (u32, u32)) -> (u32, u32) {
        if want.1 > max.1 {
            want = (self.width_for(max.1), max.1);
        }
        if want.0 > max.0 {
            want = (max.0, self.height_for(max.0));
        }
        want
    }

    /// The size for a window that was `from` and is now `to`: the side that
    /// changed more leads.  At most `max`.  None: it has the shape.
    pub fn correct(&self, from: (u32, u32), to: (u32, u32), max: (u32, u32)) -> Option<(u32, u32)> {
        let part = |a: u32, b: u32| a.abs_diff(b) as f32 / a.max(1) as f32;
        let by_width = part(from.0, to.0) >= part(from.1, to.1);
        let want = if by_width { (to.0, self.height_for(to.0)) } else { (self.width_for(to.1), to.1) };
        let want = self.within(want, max);
        (want.0.abs_diff(to.0) > 2 || want.1.abs_diff(to.1) > 2).then_some(want)
    }
}

/// Not on Windows: the window is put right when its resizing has come to
/// rest.  The system may answer with a size a little beside the one asked
/// for (whole logical pixels); that answer is no new resizing.
#[derive(Default)]
pub struct Settle {
    /// The size last asked for, and the shape it was asked for.
    asked: Option<((u32, u32), Option<Shape>)>,
    /// A resizing under way: when it counts as over, the shape the window
    /// is to have, and its size from before.
    drag: Option<(Instant, Shape, (u32, u32))>,
}

/// So many pixels beside the size asked for are still the answer to it.
const ANSWER: u32 = 8;
/// So long after the last change of its size the window is put right.
const REST: Duration = Duration::from_millis(250);

impl Settle {
    fn answers(&self, size: (u32, u32)) -> bool {
        self.asked.is_some_and(|(a, _)| a.0.abs_diff(size.0) <= ANSWER && a.1.abs_diff(size.1) <= ANSWER)
    }

    /// The program asks for a window of the size `to`.
    pub fn requested(&mut self, to: (u32, u32), shape: Option<Shape>) {
        self.asked = Some((to, shape));
        self.drag = None;
    }

    /// The window has the size `to` now; `shape` (None: any) and `drawn` are
    /// those it was drawn with last.
    pub fn resized(&mut self, to: (u32, u32), shape: Option<Shape>, drawn: (u32, u32), now: Instant) {
        if let Some((at, ..)) = &mut self.drag {
            *at = now + REST;
            return;
        }
        let Some(shape) = shape else {
            self.asked = None;
            return;
        };
        if to == drawn || self.answers(to) {
            return;
        }
        // the shape asked for last stays the one to keep: what was drawn
        // may be the window half way, or a few pixels beside it
        let kept = self.asked.and_then(|a| a.1).filter(|k| k.geo == shape.geo);
        if self.answers(drawn) {
            self.asked = None;
        }
        self.drag = Some((now + REST, kept.unwrap_or(shape), drawn));
    }

    /// The mouse still holds the frame, at rest: look again later.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn wait(&mut self, now: Instant) {
        if let Some((at, ..)) = &mut self.drag {
            *at = now + REST;
        }
    }

    /// When to look again whether the resizing is over.
    pub fn due(&self) -> Option<Instant> {
        self.drag.map(|d| d.0)
    }

    /// The resizing is over with the size `to` (`free`: neither maximized
    /// nor over the whole screen): the size to ask for, if any.
    pub fn over(&mut self, to: (u32, u32), max: (u32, u32), free: bool) -> Option<(u32, u32)> {
        let (_, shape, from) = self.drag.take()?;
        // (both sides alike, as on a monitor of another scale: no other shape)
        let alike = (from.1 as f32 * to.0 as f32 / from.0.max(1) as f32 - to.1 as f32).abs() <= 2.0;
        if !free || alike {
            return None;
        }
        // (a system that sizes its windows itself: asked once only)
        let want = shape.correct(from, to, max).filter(|&w| self.asked.is_none_or(|a| a.0 != w))?;
        self.requested(want, Some(shape));
        Some(want)
    }
}

/// The edge or corner of the window the mouse holds, as Windows counts
/// them (WMSZ_LEFT ... WMSZ_BOTTOMRIGHT).
#[cfg_attr(not(windows), allow(dead_code))]
pub const LEFT: usize = 1;
#[cfg_attr(not(windows), allow(dead_code))]
pub const TOP: usize = 3;
#[cfg_attr(not(windows), allow(dead_code))]
pub const TOP_LEFT: usize = 4;
#[cfg_attr(not(windows), allow(dead_code))]
pub const TOP_RIGHT: usize = 5;
#[cfg_attr(not(windows), allow(dead_code))]
pub const BOTTOM: usize = 6;
#[cfg_attr(not(windows), allow(dead_code))]
pub const BOTTOM_LEFT: usize = 7;

/// How far a window goes while its frame is dragged.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The monitor less the task bar (left, top, right, bottom).
    pub area: [i32; 4],
    /// The window as it is, with its frame: one that reaches beyond the
    /// area already does not jump.
    pub now: (i32, i32),
    /// The smallest window, without the frame.
    pub min: (u32, u32),
}

/// The window (left, top, right, bottom, with a frame of `frame` pixels in
/// all) while its `edge` is dragged, in the shape kept.  The width leads,
/// at the upper and lower edge the height; the opposite side stays.  The
/// window stays in the area of `lim`, in its shape.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn sizing(edge: usize, r: [i32; 4], frame: (i32, i32), shape: &Shape, lim: &Limits) -> [i32; 4] {
    let [l, t, rt, b] = r;
    let w = (rt - l - frame.0).max(1) as u32;
    let h = (b - t - frame.1).max(1) as u32;
    let leftwards = matches!(edge, LEFT | TOP_LEFT | BOTTOM_LEFT);
    let upwards = matches!(edge, TOP | TOP_LEFT | TOP_RIGHT);
    let room = |to_edge: i32, now: i32, frame: i32| (to_edge.max(now) - frame).max(1) as u32;
    let max = (
        room(if leftwards { rt - lim.area[0] } else { lim.area[2] - l }, lim.now.0, frame.0),
        room(if upwards { b - lim.area[1] } else { lim.area[3] - t }, lim.now.1, frame.1),
    );
    let mut want = if matches!(edge, TOP | BOTTOM) { (shape.width_for(h), h) } else { (w, shape.height_for(w)) };
    if want.0 < lim.min.0 {
        want = (lim.min.0, shape.height_for(lim.min.0));
    }
    if want.1 < lim.min.1 {
        want = (shape.width_for(lim.min.1), lim.min.1);
    }
    let want = shape.within(want, max);
    let (w, h) = (want.0 as i32 + frame.0, want.1 as i32 + frame.1);
    let (l, rt) = if leftwards { (rt - w, rt) } else { (l, l + w) };
    let (t, b) = if upwards { (b - h, b) } else { (t, t + h) };
    [l, t, rt, b]
}

/// Windows asks while the window is resized (WM_SIZING), which winit does
/// not hand on: the window procedure is wrapped.
#[cfg(windows)]
pub mod hook {
    use super::Shape;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicIsize, Ordering};

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
        fn CallWindowProcW(prev: isize, hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
        fn DefWindowProcW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
        fn GetWindowRect(hwnd: isize, r: *mut Rect) -> i32;
        fn GetClientRect(hwnd: isize, r: *mut Rect) -> i32;
        fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize;
        fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfo) -> i32;
    }

    /// MONITORINFO
    #[repr(C)]
    #[derive(Default)]
    struct MonitorInfo {
        size: u32,
        monitor: Rect,
        work: Rect,
        flags: u32,
    }

    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    const GWLP_WNDPROC: i32 = -4;
    const WM_SIZING: u32 = 0x0214;
    const WM_ENTERSIZEMOVE: u32 = 0x0231;
    const WM_EXITSIZEMOVE: u32 = 0x0232;

    static PREV: AtomicIsize = AtomicIsize::new(0);
    thread_local! {
        /// The shape of the window as drawn last (None: any shape).
        static LIVE: Cell<Option<Shape>> = const { Cell::new(None) };
        /// The shape kept while the mouse holds the frame.
        static HELD: Cell<Option<Shape>> = const { Cell::new(None) };
        /// The smallest window (pixels, without the frame).
        static MIN: Cell<(u32, u32)> = const { Cell::new((1, 1)) };
    }

    pub fn install(window: &winit::window::Window) {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(RawWindowHandle::Win32(h)) = window.window_handle().map(|h| h.as_raw()) else { return };
        if PREV.load(Ordering::Relaxed) == 0 {
            // SAFETY: a window of this thread; the procedure before is
            // kept and gets every message this one does not answer
            let prev = unsafe { SetWindowLongPtrW(h.hwnd.get(), GWLP_WNDPROC, wrapped as *const () as isize) };
            PREV.store(prev, Ordering::Relaxed);
        }
    }

    pub fn set(shape: Option<Shape>, min: (u32, u32)) {
        LIVE.with(|c| c.set(shape));
        MIN.with(|c| c.set(min));
    }

    unsafe extern "system" fn wrapped(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize {
        match msg {
            WM_ENTERSIZEMOVE => HELD.with(|c| c.set(LIVE.with(|l| l.get()))),
            WM_EXITSIZEMOVE => HELD.with(|c| c.set(None)),
            WM_SIZING if lp != 0 => {
                if let Some(shape) = HELD.with(|c| c.get()) {
                    let (mut outer, mut inner) = (Rect::default(), Rect::default());
                    let mut mon = MonitorInfo { size: size_of::<MonitorInfo>() as u32, ..Default::default() };
                    // SAFETY: WM_SIZING gives the address of a RECT to change
                    unsafe {
                        if GetWindowRect(hwnd, &mut outer) != 0 && GetClientRect(hwnd, &mut inner) != 0 && GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mon) != 0 {
                            let frame = (outer.right - outer.left - inner.right, outer.bottom - outer.top - inner.bottom);
                            let lim = super::Limits {
                                area: [mon.work.left, mon.work.top, mon.work.right, mon.work.bottom],
                                now: (outer.right - outer.left, outer.bottom - outer.top),
                                min: MIN.with(|c| c.get()),
                            };
                            let r = &mut *(lp as *mut Rect);
                            [r.left, r.top, r.right, r.bottom] = super::sizing(wp, [r.left, r.top, r.right, r.bottom], frame, &shape, &lim);
                            return 1;
                        }
                    }
                }
            }
            _ => {}
        }
        let prev = PREV.load(Ordering::Relaxed);
        // SAFETY: the procedure this one took the place of
        unsafe { if prev != 0 { CallWindowProcW(prev, hwnd, msg, wp, lp) } else { DefWindowProcW(hwnd, msg, wp, lp) } }
    }
}

/// macOS: does the width lead while the frame is dragged?  The side the
/// mouse does not move comes as it was at the start of the drag or as the
/// window is now; when both move (a corner), the one that changed more.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn width_leads(start: (f64, f64), now: (f64, f64), to: (f64, f64)) -> bool {
    let moved = |to: f64, a: f64, b: f64| (to - a).abs() > 0.5 && (to - b).abs() > 0.5;
    match (moved(to.0, start.0, now.0), moved(to.1, start.1, now.1)) {
        (true, false) => true,
        (false, true) => false,
        // (one side is as at the start, the other as now: a drag back)
        (false, false) => (to.0 - now.0).abs() > 0.5 || (to.1 - now.1).abs() <= 0.5,
        _ => (to.0 - start.0).abs() / start.0.max(1.0) >= (to.1 - start.1).abs() / start.1.max(1.0),
    }
}

impl Shape {
    /// The window of this shape for a drag to `to` (pixels, without the
    /// frame), no smaller than `min` and no larger than `max`.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn dragged(&self, by_width: bool, to: (u32, u32), min: (u32, u32), max: (u32, u32)) -> (u32, u32) {
        let mut want = if by_width { (to.0, self.height_for(to.0)) } else { (self.width_for(to.1), to.1) };
        if want.0 < min.0 {
            want = (min.0, self.height_for(min.0));
        }
        if want.1 < min.1 {
            want = (self.width_for(min.1), min.1);
        }
        self.within(want, max)
    }
}

/// macOS asks the delegate of the window at every step of a drag
/// (`windowWillResize:toSize:`), which winit does not answer: the method is
/// added to its delegate.  (`contentAspectRatio` would not hold: at the
/// start of every drag winit sets `contentResizeIncrements`, and of these
/// two properties the one set last cancels the other.)
#[cfg(target_os = "macos")]
pub mod mac {
    use super::Shape;
    use std::cell::Cell;
    use std::ffi::{CStr, c_char, c_void};

    type Id = *mut c_void;

    /// NSSize (CGFloat is f64 on every Mac this runs on); 16 bytes, so it
    /// comes back in registers from a plain `objc_msgSend`.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Size {
        w: f64,
        h: f64,
    }

    #[link(name = "objc")]
    unsafe extern "C" {
        fn sel_registerName(name: *const c_char) -> Id;
        fn object_getClass(obj: Id) -> Id;
        fn class_addMethod(class: Id, sel: Id, imp: *const c_void, types: *const c_char) -> u8;
        fn objc_msgSend();
    }

    /// The window as last drawn.
    #[derive(Clone, Copy)]
    struct Live {
        shape: Shape,
        /// The window without and with its title bar (pixels).
        inner: (u32, u32),
        outer: (u32, u32),
        min: (u32, u32),
        max: (u32, u32),
        scale: f64,
    }

    thread_local! {
        /// (None: any shape)
        static LIVE: Cell<Option<Live>> = const { Cell::new(None) };
        /// The window as it was when the drag began: its shape is kept.
        static HELD: Cell<Option<Live>> = const { Cell::new(None) };
    }

    /// `[obj name]`
    unsafe fn get(obj: Id, name: &CStr) -> Id {
        // SAFETY: a message without arguments that answers with an object
        unsafe {
            let send: unsafe extern "C" fn(Id, Id) -> Id = std::mem::transmute(objc_msgSend as *const c_void);
            send(obj, sel_registerName(name.as_ptr()))
        }
    }

    /// `[obj name]` with a BOOL (one byte on both kinds of Mac)
    unsafe fn is(obj: Id, name: &CStr) -> bool {
        // SAFETY: a message without arguments that answers with a BOOL
        unsafe {
            let send: unsafe extern "C" fn(Id, Id) -> u8 = std::mem::transmute(objc_msgSend as *const c_void);
            send(obj, sel_registerName(name.as_ptr())) != 0
        }
    }

    /// The NSWindow (null: none).
    fn ns_window(window: &winit::window::Window) -> Id {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(RawWindowHandle::AppKit(h)) = window.window_handle().map(|h| h.as_raw()) else { return std::ptr::null_mut() };
        // SAFETY: winit gives its NSView, on the main thread
        unsafe { get(h.ns_view.as_ptr(), c"window") }
    }

    pub fn install(window: &winit::window::Window) {
        let win = ns_window(window);
        if win.is_null() {
            return;
        }
        // SAFETY: winit keeps its delegate as long as the window; the
        // method has the types it is declared with.  A window asks its
        // delegate only when it is set which methods it has: set again.
        unsafe {
            let delegate = get(win, c"delegate");
            if delegate.is_null() {
                return;
            }
            let imp: extern "C" fn(Id, Id, Id, Size) -> Size = will_resize;
            let sel = sel_registerName(c"windowWillResize:toSize:".as_ptr());
            if class_addMethod(object_getClass(delegate), sel, imp as *const c_void, c"{CGSize=dd}@:@{CGSize=dd}".as_ptr()) == 0 {
                return;
            }
            let set: unsafe extern "C" fn(Id, Id, Id) = std::mem::transmute(objc_msgSend as *const c_void);
            let name = sel_registerName(c"setDelegate:".as_ptr());
            set(win, name, std::ptr::null_mut());
            set(win, name, delegate);
        }
    }

    /// Is the mouse dragging the frame?
    pub fn dragging(window: &winit::window::Window) -> bool {
        let win = ns_window(window);
        // SAFETY: a window of this thread
        !win.is_null() && unsafe { is(win, c"inLiveResize") }
    }

    pub fn set(window: &winit::window::Window, shape: Option<Shape>, min: (u32, u32), max: (u32, u32)) {
        let (i, o) = (window.inner_size(), window.outer_size());
        LIVE.with(|c| c.set(shape.map(|shape| Live { shape, inner: (i.width, i.height), outer: (o.width, o.height), min, max, scale: window.scale_factor() })));
        if !dragging(window) {
            HELD.with(|c| c.set(None));
        }
    }

    /// `to`: the size asked for, with the title bar, in points.
    extern "C" fn will_resize(_this: Id, _sel: Id, win: Id, to: Size) -> Size {
        let Some(live) = LIVE.with(|c| c.get()) else { return to };
        // (not where the program or the green button sizes the window)
        // SAFETY: the window that asks
        if win.is_null() || !unsafe { is(win, c"inLiveResize") } {
            return to;
        }
        let held = HELD.with(|c| c.get()).unwrap_or(live);
        HELD.with(|c| c.set(Some(held)));
        let s = live.scale;
        if !(s > 0.0 && to.w.is_finite() && to.h.is_finite()) {
            return to;
        }
        let frame = (live.outer.0.saturating_sub(live.inner.0), live.outer.1.saturating_sub(live.inner.1));
        let px = |v: f64, frame: u32| (v * s - frame as f64).max(1.0);
        let want = (px(to.w, frame.0), px(to.h, frame.1));
        let f = |v: (u32, u32)| (v.0 as f64, v.1 as f64);
        let by_width = super::width_leads(f(held.inner), f(live.inner), want);
        let max = (live.max.0.max(live.inner.0), live.max.1.max(live.inner.1));
        let got = held.shape.dragged(by_width, (want.0.round() as u32, want.1.round() as u32), live.min, max);
        Size { w: (got.0 + frame.0) as f64 / s, h: (got.1 + frame.1) as f64 / s }
    }
}

#[cfg(test)]
pub(crate) fn px_now_for_test(chosen: u32, fixed: bool, drawn: Option<usize>) -> u32 {
    px_now(chosen, fixed, drawn)
}
