//! The native window: winit + softbuffer.  Turns key presses into WP
//! input and draws the text grid.

use crate::grid::Grid;
use crate::keys::{K, KeyIn, Mods, default_map};
use crate::render::Renderer;
use crate::ui::Wp;
use std::rc::Rc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::window::{Window, WindowId};

pub const BLINK: Duration = Duration::from_millis(530);

struct App {
    wp: Wp,
    window: Option<Rc<Window>>,
    surface: Option<crate::present::Presenter>,
    buf: Vec<u32>,
    renderer: Renderer,
    grid: Grid,
    mods: ModifiersState,
    alt_keys: crate::altkeys::AltKeys,
    blink_on: bool,
    next_blink: Instant,
    last_alt_f4: Option<Instant>,
    ignore_next_f4: bool,
    mouse_px: (f64, f64),
    mouse_down: bool,
    /// The last press of the left button: when, where, and how many in a row.
    last_click: Option<(Instant, usize, usize, u8)>,
    last_cell: (usize, usize),
    /// Input method (Chinese/Japanese/Korean IME): text being composed
    ime_preedit: String,
    /// The fixed text screen (columns, rows) the window was last shaped for.
    shaped: Option<(usize, usize)>,
    /// The Window at Start setting the window was last given.
    win_start: String,
}

/// Translate a winit key event into our key model.
pub fn convert(ev: &KeyEvent, mods: ModifiersState) -> Option<KeyIn> {
    let m = Mods { shift: mods.shift_key(), ctrl: mods.control_key(), alt: mods.alt_key() };
    // Grey keypad + / -  → Screen Down / Up (as in WP 5.1)
    if let PhysicalKey::Code(c) = ev.physical_key {
        match c {
            KeyCode::NumpadAdd => return Some(KeyIn { k: K::PadPlus, m }),
            KeyCode::NumpadSubtract => return Some(KeyIn { k: K::PadMinus, m }),
            // Alt-= by the key where US keyboards have = (as DOS reads Alt
            // with a key by its place): the menu bar also on keyboards whose
            // = needs Shift (Spanish: Shift-0) or is elsewhere
            KeyCode::Equal if m.alt && !m.ctrl && !matches!(ev.key_without_modifiers(), Key::Character(ref t) if t.chars().next().is_some_and(|c| c.is_alphanumeric())) => {
                return Some(KeyIn { k: K::Char('='), m: Mods { shift: false, ..m } });
            }
            _ => {}
        }
    }
    let k = match &ev.logical_key {
        Key::Named(n) => match n {
            NamedKey::F1 => K::F(1),
            NamedKey::F2 => K::F(2),
            NamedKey::F3 => K::F(3),
            NamedKey::F4 => K::F(4),
            NamedKey::F5 => K::F(5),
            NamedKey::F6 => K::F(6),
            NamedKey::F7 => K::F(7),
            NamedKey::F8 => K::F(8),
            NamedKey::F9 => K::F(9),
            NamedKey::F10 => K::F(10),
            NamedKey::F11 => K::F(11),
            NamedKey::F12 => K::F(12),
            NamedKey::ArrowLeft => K::Left,
            NamedKey::ArrowRight => K::Right,
            NamedKey::ArrowUp => K::Up,
            NamedKey::ArrowDown => K::Down,
            NamedKey::Home => K::Home,
            NamedKey::End => K::End,
            NamedKey::PageUp => K::PgUp,
            NamedKey::PageDown => K::PgDn,
            NamedKey::Insert => K::Ins,
            NamedKey::Delete => K::Del,
            NamedKey::Backspace => K::Backspace,
            NamedKey::Enter => K::Enter,
            NamedKey::Tab => K::Tab,
            NamedKey::Escape => K::Esc,
            NamedKey::Space => {
                if m.ctrl || m.alt {
                    K::Char(' ')
                } else {
                    return Some(KeyIn { k: K::Char(' '), m: Mods::default() });
                }
            }
            _ => return None,
        },
        _ => {
            let altgr = m.ctrl && m.alt;
            if (m.ctrl || m.alt) && !altgr {
                // Ctrl/Alt + key: use the unmodified character
                match ev.key_without_modifiers() {
                    Key::Character(s) => K::Char(s.chars().next()?),
                    _ => return None,
                }
            } else {
                // Plain typing (incl. AltGr and dead-key composition)
                let t = ev.text.as_ref()?;
                let c = t.chars().next()?;
                if c.is_control() {
                    return None;
                }
                return Some(KeyIn { k: K::Char(c), m: Mods::default() });
            }
        }
    };
    Some(KeyIn { k, m })
}

/// A key event as the Alt key handling knows it: Alt itself (not AltGr),
/// a digit of the number pad by its place (so with Num Lock on or off),
/// or another key.
fn alt_key_of(ev: &KeyEvent) -> crate::altkeys::Key {
    use crate::altkeys::Key as A;
    if matches!(ev.logical_key, Key::Named(NamedKey::Alt)) {
        return A::Alt;
    }
    let PhysicalKey::Code(c) = ev.physical_key else { return A::Other };
    let pad = [KeyCode::Numpad0, KeyCode::Numpad1, KeyCode::Numpad2, KeyCode::Numpad3, KeyCode::Numpad4, KeyCode::Numpad5, KeyCode::Numpad6, KeyCode::Numpad7, KeyCode::Numpad8, KeyCode::Numpad9];
    pad.iter().position(|k| *k == c).map_or(A::Other, |d| A::Pad(d as u8))
}

/// The zoom keys of the window (Ctrl+= or Ctrl++, whichever the keyboard
/// gives, Ctrl+Shift+minus, Ctrl+0): 1 in, -1 out, 0 back.  Print Preview
/// zooms its pages with them, elsewhere the letters grow or shrink.
pub(crate) fn zoom_delta(ki: &KeyIn) -> Option<i32> {
    if !ki.m.ctrl || ki.m.alt {
        return None;
    }
    match ki.k {
        K::Char('=') | K::Char('+') => Some(1),
        K::Char('0') => Some(0),
        // Ctrl+Shift+minus (plain Ctrl+minus is the soft hyphen)
        K::Char('_') => Some(-1),
        K::Char('-') if ki.m.shift => Some(-1),
        _ => None,
    }
}

/// Ctrl with the grey + or - of the number pad: a zoom step where the
/// screen zooms itself (Print Preview).
pub(crate) fn pad_zoom_delta(ki: &KeyIn) -> Option<i32> {
    match ki.k {
        K::PadPlus if ki.m.ctrl && !ki.m.alt => Some(1),
        K::PadMinus if ki.m.ctrl && !ki.m.alt => Some(-1),
        _ => None,
    }
}

impl App {
    fn redraw(&mut self) {
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()) else { return };
        let (wd, ht) = (size.width as usize, size.height as usize);
        if wd == 0 || ht == 0 {
            return;
        }
        self.window_start();
        // grid size: classic 80×25(+) or "fit" (grows with the window)
        let (cols, rows) = self.grid_size(wd, ht);
        self.renderer.margin = self.margin(wd, ht);
        if self.window.is_none() || self.surface.is_none() {
            return;
        }
        // A fixed text screen (classic mode, /ss=rows,columns): give the
        // window the shape of that screen, so 80x43 or 80x50 show letters
        // in their natural proportions instead of squeezed lines.
        if self.wp.screen_size.is_some() || self.wp.settings.screen_mode == "classic" {
            if self.shaped != Some((cols, rows)) {
                let first = self.shaped.is_none();
                self.shaped = Some((cols, rows));
                if !(first && (cols, rows) == (80, 25)) {
                    self.shape_window(cols, rows);
                }
            }
        } else {
            self.shaped = None;
        }
        if cols != self.wp.cols || rows != self.wp.rows {
            self.wp.resize(cols, rows);
        }
        if self.grid.rows != self.wp.rows || self.grid.cols != self.wp.cols {
            self.grid = Grid::new(self.wp.cols, self.wp.rows, self.wp.theme.normal);
        }
        self.renderer.typographic = self.wp.settings.typographic;
        self.renderer.bold_heavy = crate::render::bold_heavy(&self.wp);
        self.renderer.palette = self.wp.palette();
        self.renderer.mono = crate::mono::on(&self.wp);
        self.renderer.fit(wd, ht, self.grid.cols, self.grid.rows);
        crate::help_topics::set_window(wd, ht, self.renderer.cell_w, self.renderer.cell_h);
        self.wp.draw(&mut self.grid);
        self.draw_preedit();
        if self.buf.len() != wd * ht {
            self.buf = vec![0; wd * ht];
        }
        let bg = self.wp.theme.screen_bg;
        self.renderer.render(&self.grid, &mut self.buf, wd, ht, self.blink_on, bg);
        let ch = self.renderer.cell_h;
        if !self.wp.draw_pixels(&mut self.buf, wd, ht, ch) {
            // Page Mode: the pages over the document window's cells
            let r = &self.renderer;
            crate::pagemode::paint(&self.wp, &self.grid, &mut self.buf, wd, ht, (r.off_x, r.off_y, r.cell_w, r.cell_h), self.blink_on);
        }
        let (Some(w), Some(surface)) = (self.window.as_ref(), self.surface.as_mut()) else { return };
        surface.present(&self.buf, wd, ht);
        let title = crate::window_title(&self.wp);
        w.set_title(&title);
    }

    /// How many columns/rows the window shows.
    /// Show the IME composition at the cursor (underlined) and put the
    /// candidate window right below it.
    fn draw_preedit(&mut self) {
        let Some((cc, cr)) = self.grid.cursor else { return };
        if let Some(w) = &self.window {
            let x = self.renderer.off_x + cc * self.renderer.cell_w;
            let y = self.renderer.off_y + cr * self.renderer.cell_h;
            w.set_ime_cursor_area(winit::dpi::PhysicalPosition::new(x as i32, y as i32), winit::dpi::PhysicalSize::new(self.renderer.cell_w as u32, self.renderer.cell_h as u32));
        }
        if self.ime_preedit.is_empty() {
            return;
        }
        let st = self.wp.theme.normal.flags(crate::grid::F_UNDER);
        let mut col = cc;
        for ch in self.ime_preedit.chars() {
            let wide = crate::cjk::is_wide(ch);
            if col + wide as usize >= self.grid.cols {
                break;
            }
            self.grid.put(col, cr, ch, st);
            col += 1;
            if wide {
                self.grid.put(col, cr, '\0', st);
                col += 1;
            }
        }
        self.grid.cursor = Some((col.min(self.grid.cols - 1), cr));
    }

    /// Setup, Display, Window at Start: maximized or over the whole screen
    /// when the program starts, and at once when the setting changes.
    fn window_start(&mut self) {
        if self.win_start == self.wp.settings.window_start {
            return;
        }
        self.win_start = self.wp.settings.window_start.clone();
        let Some(w) = &self.window else { return };
        let full = self.win_start == "full";
        w.set_fullscreen(full.then(|| winit::window::Fullscreen::Borderless(None)));
        if !full {
            w.set_maximized(self.win_start == "maximized");
        }
    }

    /// Resize the window to `cols`×`rows` cells of natural proportions,
    /// keeping its width where the monitor allows.
    fn shape_window(&self, cols: usize, rows: usize) {
        let Some(w) = &self.window else { return };
        // (a maximized window, or one over the whole screen, keeps its size)
        if w.is_maximized() || w.fullscreen().is_some() {
            return;
        }
        let size = w.inner_size();
        let aspect = self.renderer.cell_aspect().max(0.3);
        let mut cw = size.width as f32 / cols as f32;
        let mut ch = cw / aspect;
        let (mw, mh) = w.current_monitor().map(|m| (m.size().width as f32 * 0.95, m.size().height as f32 * 0.85)).unwrap_or((f32::MAX, f32::MAX));
        let scale = (mh / (ch * rows as f32)).min(mw / (cw * cols as f32)).min(1.0);
        cw *= scale;
        ch *= scale;
        // (and the margin around)
        let m = 2.0 * crate::render::margin_px(self.wp.settings.window_margin, ch) as f32;
        let want = winit::dpi::PhysicalSize::new((cw * cols as f32 + m).round().max(320.0) as u32, (ch * rows as f32 + m).round().max(200.0) as u32);
        let _ = w.request_inner_size(want);
        w.request_redraw();
    }

    /// The margin at the edges of a window `w`×`h` (pixels).
    fn margin(&self, w: usize, h: usize) -> usize {
        let s = &self.wp.settings;
        if s.window_margin == 0 {
            return 0;
        }
        let ch = match self.wp.screen_size {
            Some((rows, _)) => h as f32 / rows as f32,
            None if s.screen_mode == "classic" => h as f32 / s.rows.max(25) as f32,
            None => self.cell_h(w, h),
        };
        crate::render::margin_px(s.window_margin, ch).min(w / 8).min(h / 8)
    }

    fn grid_size(&self, w: usize, h: usize) -> (usize, usize) {
        if let Some((rows, cols)) = self.wp.screen_size {
            return (cols, rows);
        }
        let s = &self.wp.settings;
        if s.screen_mode == "classic" {
            return (80, s.rows.max(25));
        }
        // the window less the margin
        let m = 2 * self.margin(w, h);
        let (w, h) = (w.saturating_sub(m).max(1), h.saturating_sub(m).max(1));
        let aspect = self.renderer.cell_aspect().max(0.3);
        let cell_h = self.cell_h(w, h);
        let cell_w = (cell_h * aspect).max(4.0);
        let cols = ((w as f32 / cell_w) as usize).max(80).min(400);
        let rows = ((h as f32 / cell_h) as usize).max(25).min(200);
        (cols, rows)
    }

    /// The height of a cell in "fit" mode for a window `w`×`h`.
    fn cell_h(&self, w: usize, h: usize) -> f32 {
        let s = &self.wp.settings;
        let aspect = self.renderer.cell_aspect().max(0.3);
        let cell_h = if s.zoom_px > 0 {
            s.zoom_px as f32
        } else if s.screen_mode == "page" {
            // as large as possible while a whole page (plus status lines) fits,
            // but never smaller than readable and at least 80 columns wide
            let need_rows = (self.wp.page_lines() + 3).max(25) as f32;
            let by_height = h as f32 / need_rows;
            let by_width = w as f32 / (80.0 * aspect);
            by_height.max(15.0).min(by_width)
        } else {
            // large letters like the classic screen: 80 columns fill the
            // window width (and at least 25 lines fit).  Chinese/Japanese
            // lines are wider on screen than on paper (two columns per
            // character): then just enough columns for the widest line.
            let wide = self.wp.ed_ref().layout.wide_cols;
            let want = if wide > 80 { (wide + 2).min(130) as f32 } else { 80.0 };
            let by_width = w as f32 / (want * aspect);
            let by_height = h as f32 / 25.0;
            by_width.min(by_height)
        };
        cell_h.max(8.0)
    }

    /// Zoom in/out (Ctrl+wheel, Ctrl+=, Ctrl+0 = automatic).
    fn zoom(&mut self, delta: i32) {
        // (Print Preview zooms its pages; the letters keep their size)
        if self.wp.screen_zoom(delta) {
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return;
        }
        if crate::pagemode::active(&self.wp) {
            crate::pagemode::zoom(&mut self.wp, delta);
            if let Some(w) = &self.window {
                w.request_redraw();
            }
            return;
        }
        let cur = if self.wp.settings.zoom_px > 0 { self.wp.settings.zoom_px as i32 } else { self.renderer.cell_h as i32 };
        let nz = if delta == 0 { 0 } else { (cur + delta * 2).clamp(crate::setup::MIN_ZOOM_PX as i32, crate::setup::MAX_ZOOM_PX as i32) as u32 };
        let mut s = self.wp.settings.clone();
        s.zoom_px = nz;
        if s.screen_mode != "fit" {
            s.screen_mode = "fit".into();
        }
        let _ = s.save();
        self.wp.settings = s;
        self.wp.flash(if nz == 0 {
            "Zoom: large letters (automatic)"
        } else {
            "Zoom: Ctrl+=  Ctrl+Shift+-  Ctrl+0"
        });
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    /// Pixel position → text cell.
    fn cell_at(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        self.renderer.cell_at(x, y, self.grid.cols, self.grid.rows)
    }

    /// The pointer in the window margin to the left of the text screen,
    /// beside the editing screen (no menu or dialog up): column 0 of its row.
    fn left_margin_cell(&self) -> Option<(usize, usize)> {
        if !self.wp.screens.is_empty() {
            return None;
        }
        let r = self.renderer.left_margin_row(self.mouse_px.0, self.mouse_px.1, self.grid.rows)?;
        Some((0, r))
    }

    fn mouse(&mut self, kind: crate::ui::MouseKind, col: usize, row: usize) {
        self.blink_on = true;
        self.next_blink = Instant::now() + BLINK;
        crate::pagemode::pointer(self.mouse_px.0, self.mouse_px.1);
        self.alt_keys.other();
        self.wp.mouse(kind, col, row);
        crate::pump(&mut self.wp);
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn handle_key(&mut self, ki: KeyIn) {
        self.blink_on = true;
        self.next_blink = Instant::now() + BLINK;
        crate::dispatch_key(&mut self.wp, ki);
        crate::pump(&mut self.wp);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Blue Screen Writer 51")
            .with_inner_size(LogicalSize::new(1040.0, 650.0))
            .with_min_inner_size(LogicalSize::new(400.0, 250.0))
            .with_window_icon(winit::window::Icon::from_rgba(crate::register::icon_rgba(64), 64, 64).ok());
        let w = Rc::new(el.create_window(attrs).expect("create window"));
        // Chinese/Japanese/Korean input methods (and the Windows emoji panel)
        w.set_ime_allowed(true);
        let surface = crate::present::Presenter::new(w.clone());
        self.window = Some(w);
        self.surface = Some(surface);
        el.set_control_flow(ControlFlow::WaitUntil(self.next_blink));
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                // Alt-F4 is Block in WordPerfect; Windows turns it into a
                // close request (sometimes before the key event arrives).
                if self.last_alt_f4.is_some_and(|t| t.elapsed() < Duration::from_millis(400)) {
                    return;
                }
                if self.mods.alt_key() {
                    // (Windows took the F4 for itself: Alt was not alone)
                    self.alt_keys.other();
                    self.last_alt_f4 = Some(Instant::now());
                    self.ignore_next_f4 = true;
                    self.handle_key(KeyIn { k: K::F(4), m: Mods { shift: false, ctrl: false, alt: true } });
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                    return;
                }
                if self.wp.may_close_at_once() {
                    el.exit();
                    return;
                }
                // (in a footnote or header itself: it says to finish it first)
                if !self.wp.has_screens() || self.wp.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::SubEdit) {
                    crate::ui_close_request(&mut self.wp);
                }
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                self.mods = m.state();
                crate::dragblock::set_ctrl(self.mods.control_key());
                crate::gfxmouse::set_shift(self.mods.shift_key());
            }
            WindowEvent::Ime(ime) => {
                match ime {
                    Ime::Preedit(text, _) => self.ime_preedit = text,
                    Ime::Commit(text) => {
                        self.ime_preedit.clear();
                        for c in text.chars() {
                            self.handle_key(KeyIn { k: K::Char(c), m: Mods::default() });
                        }
                    }
                    Ime::Disabled => self.ime_preedit.clear(),
                    Ime::Enabled => {}
                }
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => {
                // while the input method composes, keys belong to it
                if !self.ime_preedit.is_empty() {
                    return;
                }
                // Alt alone, pressed and let go: the menu bar (when Setup says
                // so); Alt with digits of the number pad: a character by its number
                let key = alt_key_of(&event);
                if event.state == ElementState::Pressed {
                    let (m, rep) = (self.mods, event.repeat);
                    if self.alt_keys.press(key, rep, m.alt_key(), m.control_key(), m.shift_key()) == crate::altkeys::Act::Swallow {
                        return;
                    }
                } else {
                    match self.alt_keys.release(key) {
                        crate::altkeys::Act::MenuBar => {
                            crate::altkeys::tap(&mut self.wp);
                        }
                        crate::altkeys::Act::Char(c) => self.handle_key(KeyIn { k: K::Char(c), m: Mods::default() }),
                        _ => return,
                    }
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                    return;
                }
                if event.state == ElementState::Pressed {
                    if let Some(ki) = convert(&event, self.mods) {
                        // zoom keys (not used by the classic keyboard)
                        if let Some(d) = zoom_delta(&ki) {
                            self.zoom(d);
                            return;
                        }
                        // Ctrl with the grey + and - of the number pad: Print
                        // Preview zooms; elsewhere they keep their meaning
                        if let Some(d) = pad_zoom_delta(&ki) {
                            if self.wp.screen_zoom(d) {
                                if let Some(w) = &self.window {
                                    w.request_redraw();
                                }
                                return;
                            }
                        }
                        if ki.k == K::F(4) && ki.m.alt {
                            if std::mem::take(&mut self.ignore_next_f4) {
                                return; // already handled via the close request
                            }
                            self.last_alt_f4 = Some(Instant::now());
                        }
                        // Cursor Speed: a repeat of a held cursor key counts several times
                        for _ in 0..crate::envx::steps(&self.wp, &ki, event.repeat) {
                            self.handle_key(ki);
                        }
                        if self.wp.quit {
                            el.exit();
                            return;
                        }
                        if let Some(w) = &self.window {
                            w.request_redraw();
                        }
                    }
                }
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse_px = (position.x, position.y);
                if self.mouse_down {
                    if let Some((c, r)) = self.cell_at(position.x, position.y) {
                        // (Page Mode: the pointer counts, not the cell under it)
                        if (c, r) != self.last_cell || crate::pagemode::active(&self.wp) {
                            self.last_cell = (c, r);
                            self.mouse(crate::ui::MouseKind::Drag, c, r);
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                // (a click in the window margin left of the text: the first column)
                let Some((c, r)) = self.cell_at(self.mouse_px.0, self.mouse_px.1).or_else(|| self.left_margin_cell()) else { return };
                match (button, state) {
                    (MouseButton::Left, ElementState::Pressed) => {
                        self.mouse_down = true;
                        self.last_cell = (c, r);
                        // clicks in a row at one place: 2 a word, 3 a sentence, 4 a paragraph
                        let interval = Duration::from_millis(self.wp.settings.env.double_click as u64 * 10);
                        let n = match self.last_click {
                            Some((t, lc, lr, n)) if t.elapsed() < interval && lc == c && lr == r && n < 4 => n + 1,
                            _ => 1,
                        };
                        self.last_click = Some((Instant::now(), c, r, n));
                        if n > 1 {
                            self.mouse(crate::ui::multi_click(n), c, r);
                        } else if (self.mods.control_key() || crate::hyper62::active()) && crate::links::ctrl_click(&mut self.wp, c, r) {
                            // Ctrl-click on a hyperlink: opened
                            self.last_click = None;
                            self.mouse_down = false;
                        } else {
                            self.mouse(crate::ui::MouseKind::Down, c, r);
                        }
                    }
                    (MouseButton::Left, ElementState::Released) => {
                        self.mouse_down = false;
                        self.mouse(crate::ui::MouseKind::Up, c, r);
                    }
                    (MouseButton::Right, ElementState::Pressed) => self.mouse(crate::ui::MouseKind::Right, c, r),
                    _ => {}
                }
                if self.wp.quit {
                    el.exit();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let n = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y.round() as i32,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 40.0).round() as i32,
                };
                if n != 0 && self.mods.control_key() {
                    self.zoom(n.signum());
                    return;
                }
                if n != 0 {
                    let (c, r) = self.cell_at(self.mouse_px.0, self.mouse_px.1).unwrap_or((0, 0));
                    self.mouse(crate::ui::MouseKind::Wheel(n), c, r);
                }
            }
            WindowEvent::Focused(on) => {
                // (Alt-Tab away and back: the Alt let go is no tap)
                self.alt_keys.other();
                if on {
                    self.mods = ModifiersState::empty();
                }
            }
            // A file dragged onto the window: open it, in an empty
            // document when the current one is in use.
            WindowEvent::DroppedFile(path) => {
                self.wp.open_dropped(&path);
                crate::pump(&mut self.wp);
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_blink {
            self.blink_on = !self.blink_on;
            self.next_blink = now + BLINK;
            if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
        self.wp.maybe_backup();
        // a flashed message goes away by itself after a few seconds
        // (the blink tick wakes the loop often enough)
        if self.wp.expire_message(now) {
            if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
        // A running macro keeps going in the background of the event loop.
        if crate::pump(&mut self.wp) {
            if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
        if self.wp.quit {
            el.exit();
        }
        // a macro sleeping in {WAIT} wakes the loop exactly when it is due
        let wake = match crate::wpm::next_deadline(&self.wp).or_else(|| crate::mac6_vm::next_deadline(&self.wp)) {
            Some(t) if t < self.next_blink => t,
            _ => self.next_blink,
        };
        el.set_control_flow(ControlFlow::WaitUntil(wake));
    }
}

pub fn run(wp: Wp) {
    let el = EventLoop::new().expect("event loop");
    let grid = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    let mut app = App {
        wp,
        window: None,
        surface: None,
        buf: Vec::new(),
        renderer: Renderer::new(),
        grid,
        mods: ModifiersState::empty(),
        alt_keys: Default::default(),
        blink_on: true,
        next_blink: Instant::now() + BLINK,
        last_alt_f4: None,
        ignore_next_f4: false,
        shaped: None,
        win_start: "normal".into(),
        mouse_px: (0.0, 0.0),
        mouse_down: false,
        last_click: None,
        last_cell: (0, 0),
        ime_preedit: String::new(),
    };
    let _ = default_map;
    el.run_app(&mut app).expect("run");
}
