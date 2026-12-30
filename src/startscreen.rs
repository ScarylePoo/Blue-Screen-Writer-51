//! The start screen (issue 71): the name of the program, its version and
//! its address for a few seconds when the window opens, as the real 5.1
//! shows its own while it starts (measured there: also with a file name on
//! the command line; keys typed meanwhile, letters and function keys, are
//! not lost; here Enter, Space and Esc only send it away).  Setup, Environment, Start Screen: the seconds, 0 for none.
//! Only the window (`app.rs`) shows it: a run with `--keys`, `/silent` or
//! `/saveto` never gets here, a start with a start macro (`/m-NAME`) has none, and a test sees it only when it asks for it.

use crate::grid::{Grid, width};
use crate::keys::{K, KeyIn};
use crate::ui::Wp;
use std::cell::Cell;
use std::time::{Duration, Instant};

/// The seconds it stays when the settings file says nothing.
pub const DEFAULT_SECONDS: u32 = 2;
/// The longest it can be set to.
pub const MAX_SECONDS: u32 = 30;
/// The project's address, in two parts for a narrow screen.
pub const SITE: (&str, &str) = ("https://github.com/ScarylePoo/", "Blue-Screen-Writer-51");

#[derive(Clone, Copy)]
struct Up {
    time: Duration,
    /// when it was put up, then when it was first drawn: its time counts
    /// from there (a window started minimised never draws it)
    since: Instant,
    drawn: bool,
}

thread_local! {
    static UP: Cell<Option<Up>> = const { Cell::new(None) };
    /// The click that ended it is still held down: letting go does nothing.
    static CLICKED: Cell<bool> = const { Cell::new(false) };
}

/// Put it up (the window is about to open); 0 seconds: not at all.
pub fn start(wp: &Wp) {
    let s = wp.settings.start_screen;
    UP.set((s > 0).then_some(Up { time: Duration::from_secs(s as u64), since: Instant::now(), drawn: false }));
}

pub fn showing() -> bool {
    UP.get().is_some()
}

/// Take it away; true if it was there.
pub fn end(wp: &mut Wp) -> bool {
    if UP.take().is_none() {
        return false;
    }
    // (what was said at the start has its whole time from now on)
    wp.message_from_now();
    true
}

/// The key `ki` was pressed.  True: it only ended the start screen (Enter,
/// Space and Esc, the keys to send it away with; any key when a question
/// waits behind it, which no one has read yet); else it does what it does.
pub fn key(wp: &mut Wp, ki: KeyIn) -> bool {
    let dismiss = matches!(ki.k, K::Enter | K::Esc | K::Char(' ')) && !ki.m.ctrl && !ki.m.alt;
    end(wp) && (dismiss || wp.has_screens())
}

/// A mouse button went down (`down`) or up: true when it was for the start screen.
pub fn click(wp: &mut Wp, down: bool) -> bool {
    if down {
        let was = end(wp);
        CLICKED.set(was);
        was
    } else {
        CLICKED.replace(false)
    }
}

/// It is on the window now.
pub fn drawn(now: Instant) {
    if let Some(u) = UP.get().filter(|u| !u.drawn) {
        UP.set(Some(Up { since: now, drawn: true, ..u }));
    }
}

/// When it is to go.
pub fn due() -> Option<Instant> {
    UP.get().map(|u| u.since + u.time)
}

/// The timer: true when it has just gone.
pub fn tick(wp: &mut Wp, now: Instant) -> bool {
    due().is_some_and(|t| now >= t) && end(wp)
}

/// The whole screen, instead of the document and its menus.
pub fn draw(wp: &Wp, g: &mut Grid) {
    wp.hits.borrow_mut().clear();
    let (st, hi) = (wp.theme.normal, wp.theme.bold);
    g.clear(st);
    let name = "Blue Screen Writer 51";
    let version = concat!("Version ", env!("CARGO_PKG_VERSION"));
    let free = "Free software, in the public domain";
    let licence = "(The Unlicense)";
    let site = format!("{}{}", SITE.0, SITE.1);
    // (from the fullest to the barest, as the screen has room)
    let room = g.cols.saturating_sub(6);
    let addr: Vec<&str> = if width(&site) <= room { vec![&site] } else { vec![SITE.0, SITE.1] };
    let mut full = vec!["", name, "", version, ""];
    full.extend(&addr);
    full.extend(["", free, licence, ""]);
    let mut small = vec![name, version];
    small.extend(&addr);
    let lines = [full, small, vec![name, version]].into_iter().find(|l| l.len() + 2 <= g.rows).unwrap_or(vec![name]);
    let text = lines.iter().map(|l| width(l)).max().unwrap_or(0);
    let w = if text + 6 <= g.cols { text + 6 } else { text + 4 };
    let framed = w <= g.cols && lines.len() + 2 <= g.rows;
    let x = g.cols.saturating_sub(w) / 2;
    // (a little above the middle)
    let y = g.rows.saturating_sub(lines.len() + 2) * 2 / 5;
    if framed {
        g.frame(x, y, x + w - 1, y + lines.len() + 1, st, true);
    }
    for (k, l) in lines.iter().enumerate() {
        let bold = *l == name || *l == version;
        g.text(g.cols.saturating_sub(width(l)) / 2, y + usize::from(framed) + k, l, if bold { hi } else { st });
    }
    g.cursor = None;
    if crate::mono::on(wp) {
        crate::mono::apply(g);
    }
}
