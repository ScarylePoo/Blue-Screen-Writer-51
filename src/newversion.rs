//! The notice that a newer version is out (issue 70).  The first start with
//! a window asks whether it is wanted (`ask`; No unless Yes is chosen), and
//! Setup, Environment, Check for a New Version at Start changes it: before
//! a Yes nothing here touches the network or starts a program.  On, the start of
//! the program asks the public releases page of the project on GitHub for
//! the number of the latest release, once a day at most, on a thread of its
//! own that nobody waits for (with the system's `curl`); whatever goes
//! wrong is not mentioned.  A newer number is shown on the status line of
//! an empty document without a name until something is typed or opened; a
//! click on it opens the releases page in the browser.

use crate::keys::{Func, Input};
use crate::grid::{Grid, width};
use crate::screens::YesNo;
use crate::ui::{Outcome, Screen, ScreenKind, Wp};
use std::cell::{Cell, RefCell};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError};

pub const ASK: &str = "https://api.github.com/repos/ScarylePoo/Blue-Screen-Writer-51/releases/latest";
pub const PAGE: &str = "https://github.com/ScarylePoo/Blue-Screen-Writer-51/releases/latest";
const THIS: &str = env!("CARGO_PKG_VERSION");

/// A click on the notice (no key gives it).
pub const OPEN_PAGE: u16 = 0xC1A0;

/// Gets the reply of `ASK` (None: no network, no `curl`, an error).
pub type Fetch = fn() -> Option<String>;

type Then = Box<dyn FnOnce(&mut Wp)>;

thread_local! {
    /// The answer of the thread that asks.
    static ANSWER: RefCell<Option<Receiver<Option<String>>>> = const { RefCell::new(None) };
    /// The newer version, as long as the status line shows it.
    static NOTICE: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Something was typed or opened since the start: no notice any more.
    static OVER: Cell<bool> = const { Cell::new(false) };
    /// What the start still does when the question is answered (`ask`).
    static THEN: RefCell<Option<Then>> = const { RefCell::new(None) };
}

/// `v2.0.13`, `2.0.13`: its numbers (None: not a version).
fn numbers(v: &str) -> Option<Vec<u32>> {
    let v = v.trim();
    let v = v.strip_prefix(['v', 'V']).unwrap_or(v);
    if v.len() > 30 {
        return None;
    }
    v.split('.').map(|p| p.parse().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit()))).collect()
}

/// Is version `a` later than `b` (2.0.13 is later than 2.0.9)?
pub fn newer(a: &str, b: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (numbers(a), numbers(b)) else { return false };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a > b
}

/// The version of GitHub's reply (`tag_name`), without its `v`.
pub fn tag_of(reply: &str) -> Option<String> {
    let j = crate::grammar::parse_json(reply).ok()?;
    let n = numbers(j.get("tag_name")?.str())?;
    Some(n.iter().map(u32::to_string).collect::<Vec<_>>().join("."))
}

fn file() -> PathBuf {
    crate::settings::config_dir().join("version_check.txt")
}

/// The day of the last question and the latest version known then.
fn read() -> (Option<u64>, Option<String>) {
    let t = std::fs::read_to_string(file()).unwrap_or_default();
    let get = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)).map(|v| v.trim().to_string());
    (get("day=").and_then(|d| d.parse().ok()), get("latest=").filter(|v| numbers(v).is_some()))
}

fn write(day: u64, latest: Option<&str>) {
    let _ = std::fs::create_dir_all(crate::settings::config_dir());
    let _ = std::fs::write(file(), format!("day={day}\nlatest={}\n", latest.unwrap_or("")));
}

fn today() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400)
}

// ---------------------------------------------- the question at the first start

/// Is the question still to be asked?  Not when the answer could not be
/// kept (a settings folder that cannot be written): no notices then, and
/// no question at every start.
pub fn must_ask(wp: &Wp) -> bool {
    wp.settings.check_version.is_none() && can_keep()
}

fn can_keep() -> bool {
    let dir = crate::settings::config_dir();
    let probe = dir.join(format!("write_test_{}.tmp", std::process::id()));
    if std::fs::create_dir_all(&dir).is_err() || std::fs::write(&probe, "").is_err() {
        return false;
    }
    let _ = std::fs::remove_file(&probe);
    let f = crate::settings::Settings::path();
    !f.exists() || std::fs::OpenOptions::new().append(true).open(f).is_ok()
}

/// Ask whether the notices are wanted; `then` (the file of the command
/// line, the recovery copies, the start macro) waits for the answer.
pub fn ask(wp: &mut Wp, then: impl FnOnce(&mut Wp) + 'static) {
    ask_with(wp, curl, then);
}

pub(crate) fn ask_with(wp: &mut Wp, fetch: Fetch, then: impl FnOnce(&mut Wp) + 'static) {
    THEN.with(|t| *t.borrow_mut() = Some(Box::new(then)));
    wp.push(Box::new(Ask { line: YesNo::new(QUESTION, false, |_, _| None), focus_yes: false, fetch }));
}

/// Go on with the start once the question is gone; true if there was something to do.
pub fn go_on(wp: &mut Wp) -> bool {
    if wp.has_screens() {
        return false;
    }
    let Some(then) = THEN.with(|t| t.borrow_mut().take()) else { return false };
    then(wp);
    wp.after_edit();
    true
}

const TITLE: &str = "Notices of New Versions";
const QUESTION: &str = "Show notices of new versions?";
const TEXT: [&str; 3] = [
    "Blue Screen Writer 51 can tell you when a new version is out. Once a day, when it starts, it then looks at the public releases page of the project on GitHub; if there is a newer version, a line on the status line says so.",
    "Nothing about you or your documents is sent, and nothing is downloaded or installed.",
    "You can change your answer at any time:",
];

/// The question.  Only its own keys answer it: Y; N, Enter, Esc, Cancel,
/// Help and Exit are No; any other key does nothing and goes nowhere.
struct Ask {
    /// The line `… No (Yes)` of the 5.1 interface.
    line: Box<YesNo>,
    /// The 6.2 box: the focus is on Yes.
    focus_yes: bool,
    fetch: Fetch,
}

impl Ask {
    fn lines(&self, w: usize) -> Vec<String> {
        let mut out = vec![];
        for t in TEXT {
            out.extend(crate::help_topics::wrap(t, w));
            out.push(String::new());
        }
        out.pop();
        out.extend(crate::help_topics::wrap(crate::dlg::by_ui("Shift-F1 Setup, 3 Environment, N.", "Shift-F1 Setup, 3 Environment, X Extras, 5."), w));
        out
    }
}

impl Screen for Ask {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Question
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn keeps_help_key(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let six = crate::dlg::on();
        if six && crate::dlg::focus_step(i).is_some() {
            self.focus_yes = !self.focus_yes;
            return Outcome::Keep;
        }
        let yes = match i {
            Input::Char(c) if matches!(c.to_ascii_lowercase(), 'y' | 'j') => true,
            Input::Char('n' | 'N') => false,
            Input::Char(' ') if six => self.focus_yes,
            Input::Func(Func::Enter) => six && self.focus_yes,
            Input::Func(Func::Cancel | Func::Esc | Func::Help | Func::Exit) => false,
            _ => return Outcome::Keep,
        };
        wp.settings.check_version = Some(yes);
        if wp.settings.save().is_err() {
            wp.flash("ERROR: The settings cannot be saved");
        }
        // (keys pressed at the question were not typing in the document)
        OVER.set(false);
        start_with(wp, today(), self.fetch);
        Outcome::Close
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if !crate::dlg::on() {
            let (st, hi) = (wp.theme.normal, wp.theme.bold);
            g.clear(st);
            let left = if g.cols >= 60 { 5 } else { 1 };
            let lines = self.lines(g.cols.saturating_sub(2 * left).clamp(10, 70));
            // (a low screen: without the title, and what fits of the text)
            let titled = lines.len() + 5 <= g.rows;
            if titled {
                g.text(0, 0, TITLE, hi);
            }
            let y = if titled { 3 } else { 0 };
            for (k, l) in lines.iter().enumerate().take(g.rows.saturating_sub(y + 1)) {
                g.text(left, y + k, l, st);
            }
            self.line.draw(wp, g);
            return;
        }
        let bx = crate::dlg::BOX;
        let inner = g.cols.saturating_sub(10).clamp(10, 62);
        let mut lines = self.lines(inner);
        lines.truncate(g.rows.saturating_sub(7));
        let (w, h) = (inner + 6, lines.len() + 7);
        let (x, y) = crate::dlg::place(g, w, h);
        crate::dlg::frame(g, x, y, w, h, TITLE);
        for (k, l) in lines.iter().enumerate() {
            g.text(x + 3, y + 2 + k, l, bx);
        }
        g.text(x + 3, y + 3 + lines.len(), QUESTION, bx);
        let by = y + h - 2;
        let b = x + (w - (width("Yes") + width("No") + 9)) / 2;
        let e = crate::dlg::button(wp, g, b, by, "Yes", self.focus_yes, Input::Char('y'));
        crate::dlg::button(wp, g, e + 5, by, "No", !self.focus_yes, Input::Char('n'));
        g.cursor = Some((if self.focus_yes { b + 1 } else { e + 6 }, by));
    }
}

// ------------------------------------------------------------- the notice

/// The window opens: ask, when that is turned on.
pub fn start(wp: &Wp) {
    start_with(wp, today(), curl);
}

pub(crate) fn start_with(wp: &Wp, day: u64, fetch: Fetch) {
    if wp.settings.check_version != Some(true) {
        return;
    }
    let (last, latest) = read();
    note(latest.as_deref());
    // (asked today already, also when it came to nothing)
    if last == Some(day) {
        return;
    }
    // (here, not on the thread, where it would fail no test)
    #[cfg(test)]
    assert!(!std::ptr::fn_addr_eq(fetch, curl as Fetch), "a test asked the network");
    write(day, latest.as_deref());
    let (tx, rx) = std::sync::mpsc::channel();
    // (not joined: the program ends without it)
    let asks = std::thread::Builder::new().name("version".into()).spawn(move || {
        let _ = tx.send(fetch().as_deref().and_then(tag_of));
    });
    if asks.is_ok() {
        ANSWER.with(|a| *a.borrow_mut() = Some(rx));
    }
}

/// Has the answer come?  True when the screen changes.
pub fn poll() -> bool {
    let got = ANSWER.with(|a| {
        let mut a = a.borrow_mut();
        let r = match a.as_ref()?.try_recv() {
            Err(TryRecvError::Empty) => return None,
            Ok(v) => v,
            Err(TryRecvError::Disconnected) => None,
        };
        *a = None;
        r
    });
    let Some(v) = got else { return false };
    write(read().0.unwrap_or_else(today), Some(&v));
    note(Some(&v))
}

/// Show `latest` when it is later than this program.
fn note(latest: Option<&str>) -> bool {
    let new = latest.filter(|v| newer(v, THIS)).map(str::to_string);
    let shows = new.is_some() && !OVER.get();
    NOTICE.with(|n| *n.borrow_mut() = new.filter(|_| shows));
    shows
}

fn blank(wp: &Wp) -> bool {
    !wp.has_screens() && !wp.doc_in_use(wp.cur) && wp.ed_ref().path.is_none()
}

/// What the status line says, on an empty document without a name.
pub fn notice(wp: &Wp) -> Option<String> {
    let v = NOTICE.with(|n| n.borrow().clone())?;
    blank(wp).then(|| format!("Version {v} is available (click here)"))
}

/// After every key and click: something typed or opened ends the notice.
pub fn after_key(wp: &Wp) {
    if !OVER.get() && !blank(wp) {
        OVER.set(true);
        NOTICE.with(|n| *n.borrow_mut() = None);
    }
}

/// The line for Help, System Information: the newer version last heard of.
pub fn known(wp: &Wp) -> Option<String> {
    if wp.settings.check_version != Some(true) {
        return None;
    }
    read().1.filter(|v| newer(v, THIS)).map(|v| format!("version {v} is available: {PAGE}"))
}

/// The key of a click on the notice.
pub fn click_key() -> Input {
    Input::Func(Func::Other(OPEN_PAGE))
}

pub fn handle(wp: &mut Wp, code: u16) -> bool {
    if code == OPEN_PAGE {
        crate::links::follow(wp, PAGE);
    }
    code == OPEN_PAGE
}

/// The most that is read of a reply.
pub(crate) const MOST: u64 = 64 * 1024;

/// The program that asks, where the end of this one can reach it.
pub(crate) struct Asking(Mutex<(bool, Option<Child>)>);

static ASKING: Asking = Asking::new();

impl Asking {
    pub(crate) const fn new() -> Asking {
        Asking(Mutex::new((false, None)))
    }

    /// What `c` writes, `MOST` bytes at most; then it is ended.  (What went
    /// wrong shows in the text: an error of `curl --fail` writes nothing.)
    pub(crate) fn run(&self, mut c: Command) -> Option<String> {
        c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        let out = {
            let mut a = self.0.lock().ok()?;
            // (the program is ending: nothing more is started)
            if a.0 {
                return None;
            }
            let mut child = c.spawn().ok()?;
            let out = child.stdout.take();
            a.1 = Some(child);
            out?
        };
        let mut b = vec![];
        let read = out.take(MOST).read_to_end(&mut b);
        self.stop(false);
        read.ok()?;
        Some(String::from_utf8_lossy(&b).into_owned())
    }

    /// End what runs; `last`: and start nothing more.
    pub(crate) fn stop(&self, last: bool) {
        let Ok(mut a) = self.0.lock() else { return };
        a.0 |= last;
        if let Some(mut child) = a.1.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// The program ends: a question still on its way ends with it.
pub fn shutdown() {
    ASKING.stop(true);
}

/// The system's `curl` (Windows 10 and later, macOS and Linux have it):
/// no shell, no window, ten seconds at most, https only.  It sends the
/// address and a name that says nothing about the user or the machine.
#[cfg(not(test))]
fn curl() -> Option<String> {
    #[cfg(windows)]
    let exe = PathBuf::from(std::env::var_os("SystemRoot")?).join("System32").join("curl.exe");
    #[cfg(not(windows))]
    let exe = "curl";
    let mut c = Command::new(exe);
    c.args(["-q", "--silent", "--fail", "--location", "--proto", "=https", "--connect-timeout", "5", "--max-time", "10"]);
    c.args(["--max-filesize", "1000000", "--user-agent", "version-check", "--header", "Accept: application/vnd.github+json", ASK]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    ASKING.run(c)
}

/// (a test never starts anything)
#[cfg(test)]
fn curl() -> Option<String> {
    panic!("a test asked the network");
}

/// A test starts as the program does: nothing heard, nothing typed.
#[cfg(test)]
pub(crate) fn reset() {
    ANSWER.with(|a| *a.borrow_mut() = None);
    NOTICE.with(|n| *n.borrow_mut() = None);
    OVER.set(false);
    THEN.with(|t| *t.borrow_mut() = None);
}
