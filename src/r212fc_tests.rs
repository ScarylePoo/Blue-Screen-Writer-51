//! Round 2.0.12, fixes after the review: Keep Proportions where the system
//! answers with a size of its own, the frame at the edge of the monitor,
//! the start, a font file by its relative path.

use crate::render::Renderer;
use crate::winsize::*;
use std::time::{Duration, Instant};

fn geo() -> Geo {
    Geo { aspect: Renderer::new().cell_aspect(), margin: 4, fixed: None, zoom: 0, page_rows: None, wide: 0 }
}

/// What app.rs does with `Settle`, with a system that knows only sizes in
/// multiples of `step` (whole logical pixels).
struct Sim {
    geo: Geo,
    step: u32,
    now: Instant,
    size: (u32, u32),
    drawn: (u32, u32),
    shape: Shape,
    settle: Settle,
}

impl Sim {
    fn new(geo: Geo, step: u32, size: (u32, u32)) -> Sim {
        let shape = Shape { geo, cols: 80, rows: 25 };
        let mut s = Sim { geo, step, now: Instant::now(), size, drawn: size, shape, settle: Settle::default() };
        s.size = s.snap(size);
        s.redraw();
        s
    }
    fn snap(&self, n: (u32, u32)) -> (u32, u32) {
        let f = |n: u32| (n + self.step / 2) / self.step * self.step;
        (f(n.0), f(n.1))
    }
    fn redraw(&mut self) {
        let (cols, rows) = self.geo.grid(self.size.0 as usize, self.size.1 as usize);
        self.shape = Shape { geo: self.geo, cols, rows };
        self.drawn = self.size;
    }
    fn event(&mut self, to: (u32, u32)) {
        self.size = self.snap(to);
        self.settle.resized(self.size, Some(self.shape), self.drawn, self.now);
        self.redraw();
    }
    /// The mouse drags the frame by `by` in small steps.
    fn drag(&mut self, by: (i32, i32)) {
        let from = self.size;
        for k in 1..=10 {
            self.now += Duration::from_millis(16);
            self.event(((from.0 as i32 + by.0 * k / 10) as u32, (from.1 as i32 + by.1 * k / 10) as u32));
        }
    }
    /// Time goes by: the sizes the program asks for, each one answered.
    fn rest(&mut self, max: (u32, u32)) -> Vec<(u32, u32)> {
        let mut asked = Vec::new();
        for _ in 0..200 {
            self.now += Duration::from_millis(50);
            if self.settle.due().is_some_and(|at| self.now >= at) {
                if let Some(to) = self.settle.over(self.size, max, true) {
                    asked.push(to);
                    self.event(to);
                }
            }
        }
        asked
    }
}

#[test]
fn the_window_is_put_right_once_whatever_the_system_answers() {
    let big = (3648, 1836);
    let mut corrected = 0;
    for step in [1u32, 2, 3, 4] {
        for margin in [0u32, 4, 14] {
            for zoom in [0u32, 14, 22] {
                for fixed in [None, Some((80, 43))] {
                    for size in [(1040u32, 650u32), (1300, 800), (900, 700), (1600, 700), (2080, 1300)] {
                        let mut s = Sim::new(Geo { margin, zoom, fixed, ..geo() }, step, size);
                        // one drag after another on the same window
                        for by in [(0i32, 60i32), (80, 0), (-120, 0), (0, -90), (150, 140), (-70, 33), (333, -5)] {
                            let before = s.size;
                            s.drag(by);
                            let dragged = s.size;
                            let asked = s.rest(big);
                            let what = format!("step {step} margin {margin} zoom {zoom} {fixed:?} {before:?}+{by:?}: {asked:?}");
                            assert!(asked.len() <= 1, "{what}");
                            corrected += asked.len();
                            if let [to] = asked[..] {
                                // the side dragged stays, the other one follows
                                assert!(to.0 == dragged.0 || to.1 == dragged.1 || to.0 == big.0 || to.1 == big.1, "{what}");
                                assert_eq!(s.size, s.snap(to), "{what}");
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(corrected > 1000, "{corrected}");
}

/// The shape does not creep: after many drags on a system of whole logical
/// pixels the window has the lines and columns of the beginning.
#[test]
fn the_shape_stays_over_many_drags() {
    for step in [1, 2, 3, 4] {
        let g = geo();
        let start = Shape { geo: g, cols: 80, rows: 33 };
        let mut s = Sim::new(g, step, (1200, start.height_for(1200)));
        let first = s.shape;
        for _ in 0..20 {
            for by in [(200, 0), (0, -70), (-90, 0), (0, 40)] {
                s.drag(by);
                assert!(s.rest((3648, 1836)).len() <= 1);
            }
        }
        let want = first.height_for(s.size.0);
        assert!(want.abs_diff(s.size.1) <= 12, "step {step}: {:?}, {want}", s.size);
    }
}

#[test]
fn a_system_with_a_will_of_its_own_is_asked_once() {
    // it leaves the window as it is (a tiling desktop): no second question
    let mut s = Sim::new(geo(), 1, (1040, 650));
    s.drag((0, 200));
    s.now += Duration::from_secs(1);
    assert!(s.settle.over(s.size, (3648, 1836), true).is_some());
    assert!(s.rest((3648, 1836)).is_empty());
    // on a monitor of another scale the window has the same shape: left alone
    let mut s = Sim::new(geo(), 1, (1040, 650));
    s.event((1560, 975));
    assert_eq!(s.rest((3648, 1836)), []);
    // maximized: left alone
    let mut s = Sim::new(geo(), 1, (1040, 650));
    s.event((1920, 1000));
    s.now += Duration::from_secs(1);
    assert_eq!(s.settle.over(s.size, (3648, 1836), false), None);
    assert_eq!(s.settle.due(), None);
    // pulled against the edge of the monitor twice: put right both times
    let max = (1824, 918);
    let mut s = Sim::new(geo(), 1, (1040, 650));
    for _ in 0..2 {
        s.drag((700, 0));
        assert_eq!(s.rest(max).len(), 1);
        assert!(s.size.0 <= max.0 && s.size.1 <= max.1, "{:?}", s.size);
    }
}

/// Windows: the frame stops where the window would leave the monitor.
#[test]
fn the_frame_stays_on_the_monitor() {
    let frame = (16, 39);
    let area = [0, 0, 1920, 1032];
    let s = Shape { geo: geo(), cols: 81, rows: 25 };
    let now = (1056, 689);
    let lim = Limits { area, now, min: (400, 250) };
    let kept = |r: [i32; 4]| {
        let (w, h) = ((r[2] - r[0] - frame.0) as u32, (r[3] - r[1] - frame.1) as u32);
        assert!(s.height_for(w).abs_diff(h) <= 14, "{r:?}");
    };
    // the right edge to the full width: before, 1201 pixels high
    let r = sizing(2, [0, 0, 1920, 689], frame, &s, &lim);
    assert_eq!((r[0], r[1], r[3]), (0, 0, 1032));
    kept(r);
    // from the middle of the monitor, each edge and corner: inside, the
    // opposite side in its place
    let at = [400, 200, 400 + now.0, 200 + now.1];
    for edge in 1..=8 {
        let mut r = at;
        if matches!(edge, 1 | 4 | 7) { r[0] = -300 }
        if matches!(edge, 2 | 5 | 8) { r[2] = 2500 }
        if matches!(edge, 3 | 4 | 5) { r[1] = -300 }
        if matches!(edge, 6..=8) { r[3] = 1500 }
        let n = sizing(edge, r, frame, &s, &lim);
        assert!(n[0] >= 0 && n[1] >= 0 && n[2] <= 1920 && n[3] <= 1032, "{edge}: {n:?}");
        assert!(n[2] - n[0] > now.0, "{edge}: {n:?}");
        assert_eq!(if matches!(edge, 1 | 4 | 7) { n[2] == at[2] } else { n[0] == at[0] }, true, "{edge}: {n:?}");
        assert_eq!(if matches!(edge, 3..=5) { n[3] == at[3] } else { n[1] == at[1] }, true, "{edge}: {n:?}");
        kept(n);
    }
    // no smaller than the smallest window, in its shape
    let r = sizing(2, [100, 100, 200, 789], frame, &s, &lim);
    assert!(r[2] - r[0] - frame.0 >= 400 && r[3] - r[1] - frame.1 >= 250, "{r:?}");
    kept(r);
    // a window that hangs over the lower edge already does not jump
    let h = s.height_for(1040) as i32 + 39;
    let r = [100, 700, 100 + 1056, 700 + h];
    let n = sizing(2, r, frame, &s, &Limits { now: (1056, h), ..lim });
    assert_eq!(n, r);
}

/// Why nothing is put right at the start: the window the program opens with
/// has the shape of its text screen, but for the rounding of the cells.
#[test]
fn the_first_window_has_its_shape() {
    for sf in [1.0f32, 1.25, 1.5, 2.0] {
        let (w, h) = ((1040.0 * sf) as u32, (650.0 * sf) as u32);
        let (cols, rows) = geo().grid(w as usize, h as usize);
        let s = Shape { geo: geo(), cols, rows };
        let off = s.height_for(w).abs_diff(h);
        assert!(off as f32 <= 2.0 * sf * rows as f32, "{sf}: {off}");
    }
}

#[test]
fn a_font_file_is_kept_with_its_whole_path() {
    let dir = std::env::temp_dir().join(format!("bsw51_fc_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("fonts")).unwrap();
    let mono = format!("{}/assets/fonts/DejaVuSansMono.ttf", env!("CARGO_MANIFEST_DIR"));
    std::fs::copy(mono, dir.join("fonts").join("my.ttf")).unwrap();
    crate::settings::TEST_DIR.with(|d| *d.borrow_mut() = Some(dir.join("config")));
    let mut wp = crate::ui::Wp::new(80, 25);
    wp.settings = crate::settings::Settings::parse("");
    wp.cwd = dir.clone();
    for name in ["fonts/my.ttf", "\"fonts/my.ttf\""] {
        wp.settings.screen_font.clear();
        crate::screenfont::choose(&mut wp, name);
        assert_eq!(std::path::PathBuf::from(&wp.settings.screen_font), dir.join("fonts/my.ttf"));
    }
    let kept = wp.settings.screen_font.clone();
    crate::screenfont::choose(&mut wp, "none/my.ttf");
    assert_eq!(wp.settings.screen_font, kept);
    // the window takes the font that was read when it was chosen: once
    wp.settings.screen_font.clear();
    crate::screenfont::choose(&mut wp, "fonts/my.ttf");
    std::fs::remove_file(dir.join("fonts/my.ttf")).unwrap();
    assert!(crate::screenfont::load(&kept).is_ok());
    assert!(crate::screenfont::load(&kept).is_err());
    crate::settings::TEST_DIR.with(|d| *d.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
}
