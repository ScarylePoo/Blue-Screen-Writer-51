//! Layout, Envelope (Alt-F12) in the 6.2 interface, as 6.2 lays the box
//! out and as its keys work there (measured on the real 6.2): 1 Envelope
//! Size (a drop-down list), 2 Omit Return Address and 3 Save Return
//! Address as Default (check boxes), 4 Return Address and 5 Mailing
//! Address (framed fields typed in the box: only F7 ends one), 6 Last
//! Return Addresses and 7 Last Mailing Addresses (drop-down lists of the
//! addresses used before, kept in the settings folder), 8 POSTNET Bar
//! Code; Setup... (Shift-F1), Print, Insert (Enter), Close (F7) and
//! Cancel (Esc).
//!
//! Print prints the envelope by itself, Insert puts it at the end of the
//! document; both put the addresses at the top of the lists 6 and 7 and
//! close the box.  Close asks first when a mailing address is typed and
//! keeps nothing; Cancel closes without asking.  Only a return address
//! saved with 3 is there the next time.  The envelope being made is
//! `envelope::Draft` (shared with Envelope Setup, `EnvSetup`).

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, Wp};

/// The addresses used before: at most this many of each kind.
const KEEP: usize = 10;

/// The first line of the file of the addresses used before (new in
/// 2.0.10; no released version before it kept such a file): each address
/// on a line of its own after `R` or `M` and a tab, with `\\`, `\n`, `\r`
/// and `\t` for a backslash, a new line, a carriage return and a tab in
/// it, so that every character comes back as it was.  (A file without it
/// was written by a test build of 2.0.10, with `|` between the lines; it
/// is still read.)
const HEAD: &str = "Blue Screen Writer 51 envelope addresses 2";

/// The longest address the lists keep: lines and characters (a longer
/// one, say a whole page blocked as the mailing address, is used for the
/// envelope but not kept).
const MAX_LINES: usize = 20;
const MAX_CHARS: usize = 2000;

/// The file of the addresses used before, in the settings folder.  (Under
/// test: a file of the test's own, or else one of its thread in the temp
/// folder, removed when the thread ends; never the shared test folder.)
#[cfg(not(test))]
fn last_file() -> std::path::PathBuf {
    crate::settings::config_dir().join("envelope_addresses.txt")
}

#[cfg(test)]
fn last_file() -> std::path::PathBuf {
    TEST_FILE.with(|f| f.borrow().clone()).unwrap_or_else(|| THREAD_FILE.with(|f| f.0.clone()))
}

#[cfg(test)]
thread_local! {
    /// (tests) A file of one's own for the addresses used before: tests
    /// that run at the same time do not mix their lists.
    static TEST_FILE: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
    /// (tests) The file of a test that names none: its thread's own.
    static THREAD_FILE: ThreadFile = ThreadFile::new();
}

/// (tests) A file of this thread in the temp folder, gone with the thread.
#[cfg(test)]
struct ThreadFile(std::path::PathBuf);

#[cfg(test)]
impl ThreadFile {
    fn new() -> ThreadFile {
        let name = format!("bsw51_envaddr_{}_{:?}.txt", std::process::id(), std::thread::current().id()).replace(['(', ')'], "");
        ThreadFile(std::env::temp_dir().join(name))
    }
}

#[cfg(test)]
impl Drop for ThreadFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let mut bad = self.0.clone().into_os_string();
        bad.push(".bad");
        let _ = std::fs::remove_file(&bad);
    }
}

/// (tests) The addresses used before kept in `p` on this thread.
#[cfg(test)]
pub fn use_file(p: Option<std::path::PathBuf>) {
    TEST_FILE.with(|f| *f.borrow_mut() = p);
    crate::envelope::forget_kept();
}

fn escape(a: &str) -> String {
    let mut s = String::new();
    for c in a.chars() {
        match c {
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c => s.push(c),
        }
    }
    s
}

/// `escape` undone; `None`: not written by `escape` (a damaged line).
fn unescape(s: &str) -> Option<String> {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match it.next()? {
            '\\' => '\\',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            _ => return None,
        });
    }
    Some(out)
}

/// How the file was found.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Found {
    /// read (or not there yet)
    Sound,
    /// read, but not all of it is what this program writes (not text, a
    /// line it did not write): kept beside as `.bad` before it is written
    Damaged,
    /// could not be read (no permission, a network folder away, …): it
    /// is neither renamed nor written
    Unreadable,
}

/// The file read: the return and the mailing addresses (the last one
/// first), and how it was found.
fn read_file() -> (Vec<String>, Vec<String>, Found) {
    let bytes = match std::fs::read(last_file()) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (vec![], vec![], Found::Sound),
        Err(_) => return (vec![], vec![], Found::Unreadable),
    };
    let Ok(text) = String::from_utf8(bytes) else { return (vec![], vec![], Found::Damaged) };
    // (a file saved by an editor that puts a byte order mark first)
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut lines = text.lines().peekable();
    let new = lines.peek() == Some(&HEAD);
    if new {
        lines.next();
    }
    let (mut ret, mut mail, mut sound) = (vec![], vec![], true);
    for l in lines {
        if l.is_empty() {
            continue;
        }
        let (tag, a) = match (l.strip_prefix("R\t"), l.strip_prefix("M\t")) {
            (Some(a), _) => (false, a),
            (_, Some(a)) => (true, a),
            _ => {
                sound = false;
                continue;
            }
        };
        let a = if new { unescape(a) } else { Some(a.replace('|', "\n")) };
        let Some(a) = a else {
            sound = false;
            continue;
        };
        let v = if tag { &mut mail } else { &mut ret };
        if v.len() < KEEP && keepable(&a) {
            v.push(a);
        }
    }
    (ret, mail, if sound { Found::Sound } else { Found::Damaged })
}

/// Is `a` short enough for the lists?
fn keepable(a: &str) -> bool {
    a.lines().count() <= MAX_LINES && a.chars().count() <= MAX_CHARS
}

/// The return (`mailing` false) or mailing addresses used before, the last
/// one first.
#[cfg(test)]
pub fn last_addresses(mailing: bool) -> Vec<String> {
    let (r, m, _) = read_file();
    if mailing { m } else { r }
}

/// The same address?  (Blanks at the ends of the lines and the address do
/// not count.)
fn same(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.trim().lines().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n");
    norm(a) == norm(b)
}

/// Keep `ret` and `mail` at the top of the lists of addresses used before
/// (an address longer than `MAX_LINES` lines or `MAX_CHARS` characters is
/// not kept).  A damaged file is first kept beside it as `.bad` (`.bad1`
/// … when there is one); a file that cannot be read, or kept so, is left
/// as it is and nothing is kept: false.  The new file is written beside
/// it and then put in its place, so that a reader never finds half of it.
fn remember(ret: &str, mail: &str) -> bool {
    let (mut rs, mut ms, found) = read_file();
    let path = last_file();
    match found {
        Found::Sound => {}
        Found::Unreadable => return false,
        Found::Damaged => {
            let free = (0..10).map(|k| {
                let mut bad = path.clone().into_os_string();
                bad.push(if k == 0 { ".bad".to_string() } else { format!(".bad{k}") });
                std::path::PathBuf::from(bad)
            });
            let Some(bad) = free.into_iter().find(|b| !b.exists()) else { return false };
            if std::fs::rename(&path, &bad).is_err() {
                return false;
            }
        }
    }
    let mut out = format!("{HEAD}\n");
    for (all, new, tag) in [(&mut rs, ret, "R\t"), (&mut ms, mail, "M\t")] {
        if !new.trim().is_empty() && keepable(new) {
            all.retain(|a| !same(a, new));
            all.insert(0, new.trim_end().to_string());
        }
        for a in all.iter().take(KEEP) {
            out.push_str(tag);
            out.push_str(&escape(a));
            out.push('\n');
        }
    }
    let _ = std::fs::create_dir_all(path.parent().unwrap_or(std::path::Path::new(".")));
    let mut tmp = path.clone().into_os_string();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = std::path::PathBuf::from(tmp);
    if std::fs::write(&tmp, out).is_err() || std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    true
}

/// An address on one line (in the lists): its lines joined by blanks, as
/// 6.2 lists them.
fn one_line(a: &str) -> String {
    a.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ").replace('\t', " ")
}

// ------------------------------------------------- cells on the screen

/// The columns a character takes on the screen.
fn cw(c: char) -> usize {
    if crate::cjk::is_wide(c) { 2 } else { 1 }
}

/// Where the characters of a line typed in a frame stand (their first
/// column from the start of the text) and the columns of the whole line:
/// a wide character takes two, a tab goes on to the next fifth column (as
/// 6.2 shows a tab in these fields).
fn cells(line: &[char]) -> (Vec<usize>, usize) {
    let mut at = Vec::with_capacity(line.len());
    let mut c = 0;
    for &ch in line {
        at.push(c);
        c += if ch == '\t' { 5 - c % 5 } else { cw(ch) };
    }
    (at, c)
}

/// `s` from column `x` of line `r`, no more than `room` columns of it
/// (a wide character that does not fit whole is left out).
fn put_cut(g: &mut Grid, x: usize, r: usize, s: &str, room: usize, st: crate::grid::Style) {
    let mut c = 0;
    for ch in s.chars() {
        let w = cw(ch);
        if c + w > room {
            break;
        }
        g.put(x + c, r, ch, st);
        c += w;
    }
}

/// The columns `s` takes on the screen.
fn width_of(s: &str) -> usize {
    s.chars().map(cw).sum()
}

// ------------------------------------------------------------ the box

thread_local! {
    /// An address is being typed in a frame of the box (for the coach).
    static TYPING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Is an address being typed in a frame of the Envelope box?
pub fn typing() -> bool {
    TYPING.with(|t| t.get())
}

/// The places of the focus, in the order of Tab: the eight items, then
/// the buttons (6.2: Tab from Insert goes to Close, Cancel, 1, 2, 3 and
/// into 4; Shift-Tab from Insert to Print, Setup, into 8, then 7 and 6).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Size,
    Omit,
    Save,
    Ret,
    Mail,
    LastRet,
    LastMail,
    Bar,
    Setup,
    Print,
    Insert,
    Close,
    Cancel,
}

const PLACES: [Place; 13] = [
    Place::Size,
    Place::Omit,
    Place::Save,
    Place::Ret,
    Place::Mail,
    Place::LastRet,
    Place::LastMail,
    Place::Bar,
    Place::Setup,
    Place::Print,
    Place::Insert,
    Place::Close,
    Place::Cancel,
];

/// The items: key, label (`~` before its letter), place.
const ITEMS: [(char, &str, Place); 8] = [
    ('1', "~Envelope Size", Place::Size),
    ('2', "~Omit Return Address", Place::Omit),
    ('3', "~Save Return Address as Default", Place::Save),
    ('4', "~Return Address", Place::Ret),
    ('5', "~Mailing Address", Place::Mail),
    ('6', "L~ast Return Addresses", Place::LastRet),
    ('7', "~Last Mailing Addresses", Place::LastMail),
    ('8', "POSTNET ~Bar Code:", Place::Bar),
];

/// The question of Close when a mailing address is typed (6.2's words).
const ASK: [&str; 2] = ["Close the Envelope dialog", "and clear the address fields?"];

/// An address being typed in its frame: which (mailing or return), its
/// lines, the cursor (line, character), the first line shown.
struct Typing {
    mailing: bool,
    lines: Vec<Vec<char>>,
    at: (usize, usize),
    top: usize,
}

impl Typing {
    fn new(mailing: bool, text: &str) -> Typing {
        let mut lines: Vec<Vec<char>> = text.split('\n').map(|l| l.chars().collect()).collect();
        if lines.is_empty() {
            lines.push(Vec::new());
        }
        let at = (lines.len() - 1, lines.last().map_or(0, |l| l.len()));
        Typing { mailing, lines, at, top: 0 }
    }

    fn text(&self) -> String {
        let s: Vec<String> = self.lines.iter().map(|l| l.iter().collect::<String>().trim_end().to_string()).collect();
        s.join("\n").trim_end_matches('\n').to_string()
    }
}

/// A drop-down list open: its place, the entry with the bar, the text of
/// its edit line (a name search), the first entry shown.
struct DropList {
    place: Place,
    at: usize,
    search: String,
    top: usize,
}

/// `HitAction::Select` of the mouse.
const ITEM_HIT: usize = 1 << 14;
const DROP_HIT: usize = 2 << 14;
const BTN_HIT: usize = 3 << 14;
/// The arrows of the scroll bar of the list open (0 up, 1 down), the
/// buttons of the question of Close (0 Yes, 1 No).
const ARROW_HIT: usize = 4 << 14;
const ASK_HIT: usize = 5 << 14;

pub struct EnvBox {
    focus: usize,
    typing: Option<Typing>,
    /// The bar code being typed (what is typed, the first key replaces).
    bar: Option<(String, bool)>,
    drop: Option<DropList>,
    /// The question of Close is asked: the focus on Yes?
    ask: Option<bool>,
    /// The lines inside an address frame at the last drawing (a frame
    /// typed in scrolls by them).
    rows: std::cell::Cell<usize>,
    /// The addresses used before (return, mailing), read from their file
    /// when the box opens (not at every key or drawing).
    last: (Vec<String>, Vec<String>),
}

/// The box, the envelope `envelope::Draft` holds already made.
pub fn open() -> Box<dyn Screen> {
    let (r, m, _) = read_file();
    Box::new(EnvBox { focus: pos(Place::Insert), typing: None, bar: None, drop: None, ask: None, rows: std::cell::Cell::new(5), last: (r, m) })
}

fn pos(p: Place) -> usize {
    PLACES.iter().position(|&q| q == p).unwrap_or(0)
}

/// How the box stands on a screen: its corner, width, height, and the
/// lines of its parts from its top frame line.
struct Lay {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    /// Items 1, 2, 3.
    items: usize,
    /// The top line of the two address frames and the lines inside.
    frames: usize,
    inside: usize,
    /// Items 6 and 7 (their fields on the line below), item 8.
    lists: usize,
    bar: usize,
}

impl Lay {
    /// A column `dx` from the left frame line, no further than the right
    /// one (a small screen).
    fn col(&self, dx: usize) -> usize {
        self.x + dx.min(self.w.saturating_sub(1))
    }
    /// The width of each address frame and the column of one.
    fn frame(&self, mailing: bool) -> (usize, usize) {
        let fw = self.w.saturating_sub(2) / 2;
        (self.x + 1 + if mailing { fw } else { 0 }, fw)
    }
}

impl EnvBox {
    fn place(&self) -> Place {
        PLACES[self.focus.min(PLACES.len() - 1)]
    }

    /// Is a place there?  (No bar code with Bar Code Creation: Remove.)
    fn shown(wp: &Wp, p: Place) -> bool {
        p != Place::Bar || wp.settings.envelope_bar != 2
    }

    fn focus_on(&mut self, p: Place) {
        self.focus = pos(p);
    }

    /// 6.2 on 80 x 25: 78 wide, 20 high, the frames 5 lines inside, at the
    /// left edge right below the menu bar; on a smaller screen the blank
    /// lines go, then lines of the frames.
    fn lay(g: &Grid) -> Lay {
        let w = 78.min(g.cols);
        let room = g.rows.saturating_sub(1);
        let mut blanks = true;
        let mut inside = 5usize;
        // (frame lines, items 1 to 3, the frames, 6 and 7 with their
        // fields, 8, the buttons; four blank lines)
        let height = |b: bool, n: usize| 11 + n + if b { 4 } else { 0 };
        if height(blanks, inside) > room {
            blanks = false;
        }
        while inside > 1 && height(blanks, inside) > room {
            inside -= 1;
        }
        let h = height(blanks, inside).min(g.rows);
        let (x, y) = dlg::place(g, w, h);
        let (x, y) = (x.saturating_sub(1), if y > 1 { y - 1 } else { y });
        let b = usize::from(blanks);
        let items = 1 + b;
        let frames = items + 3 + b;
        let lists = frames + inside + 2;
        let bar = lists + 2 + b;
        Lay { x, y, w, h, items, frames, inside, lists, bar }
    }

    // ------------------------------------------------ what the keys do

    /// Item `p` chosen (its key, Enter or Space on it, a click).
    fn act(&mut self, wp: &mut Wp, p: Place) -> Outcome {
        let d = crate::envelope::draft();
        match p {
            // (6.2: the check boxes change, the focus stays where it is)
            Place::Omit => crate::envelope::change(|d| d.omit = !d.omit),
            Place::Save => crate::envelope::change(|d| d.save = !d.save),
            Place::Size | Place::LastRet | Place::LastMail => {
                self.focus_on(p);
                let at = if p == Place::Size { d.size } else { 0 };
                self.drop = Some(DropList { place: p, at, search: String::new(), top: 0 });
            }
            Place::Ret | Place::Mail => {
                self.focus_on(p);
                let mailing = p == Place::Mail;
                self.typing = Some(Typing::new(mailing, if mailing { &d.mail } else { &d.ret }));
            }
            Place::Bar if Self::shown(wp, p) => {
                self.focus_on(p);
                self.bar = Some((d.bar, true));
            }
            Place::Bar => {}
            Place::Setup => {
                self.focus_on(p);
                return Outcome::Push(setup_box(wp));
            }
            Place::Print => return self.print(wp),
            Place::Insert => return self.insert(wp),
            Place::Close => {
                if crate::envelope::draft().mail.trim().is_empty() {
                    return self.close(wp);
                }
                self.ask = Some(false);
            }
            Place::Cancel => return Outcome::Close,
        }
        Outcome::Keep
    }

    /// The box closes (Close, Print, Insert): a return address with 3
    /// checked is the default from now on; the size stays for the next
    /// time.
    fn close(&self, wp: &mut Wp) -> Outcome {
        let d = crate::envelope::draft();
        if d.save {
            let keep = crate::settings::pack_lines(&d.ret);
            crate::setup::change(wp, move |s| s.envelope_return = keep);
        }
        crate::envelope::keep_size();
        Outcome::Close
    }

    /// Print and Insert: the addresses at the top of the lists 6 and 7.
    fn used(&mut self, wp: &mut Wp) -> bool {
        let d = crate::envelope::draft();
        if d.mail.trim().is_empty() {
            wp.flash("No mailing address — no envelope made");
            return false;
        }
        if !remember(if d.omit { "" } else { &d.ret }, &d.mail) {
            wp.flash("The file of the last addresses could not be read or written: these addresses are not kept");
        }
        let (r, m, _) = read_file();
        self.last = (r, m);
        true
    }

    fn insert(&mut self, wp: &mut Wp) -> Outcome {
        if !self.used(wp) {
            return Outcome::Keep;
        }
        crate::envelope::insert_draft_62(wp);
        self.close(wp)
    }

    fn print(&mut self, wp: &mut Wp) -> Outcome {
        if !self.used(wp) {
            return Outcome::Keep;
        }
        crate::envelope::print_draft(wp);
        self.close(wp)
    }

    /// The address typed is ended (F7, a click elsewhere): into the
    /// envelope.
    fn end_typing(&mut self, wp: &Wp) {
        if let Some(t) = self.typing.take() {
            set_address(wp, t.mailing, t.text());
        }
    }

    /// A key while an address is typed in its frame (6.2: Tab is a tab,
    /// Shift-Tab goes back to the tab before, Enter a new line; only F7
    /// ends it; Esc changes nothing, the frame's bottom line says that F7
    /// ends it).
    fn typing_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let inside = self.rows.get();
        let Some(t) = self.typing.as_mut() else { return Outcome::Keep };
        let r = t.at.0.min(t.lines.len().saturating_sub(1));
        let c = t.at.1.min(t.lines[r].len());
        match i {
            Input::Char(ch) => {
                t.lines[r].insert(c, *ch);
                t.at = (r, c + 1);
            }
            Input::Func(Func::Tab) => {
                t.lines[r].insert(c, '\t');
                t.at = (r, c + 1);
            }
            Input::Func(Func::MarRel) => {
                // (back to the column of the tab before)
                let (at, _) = cells(&t.lines[r]);
                let now = if c < at.len() { at[c] } else { cells(&t.lines[r]).1 };
                let goal = now.saturating_sub(1) / 5 * 5;
                let k = at.iter().position(|&x| x >= goal).unwrap_or(c);
                t.at = (r, k.min(c));
            }
            Input::Func(Func::Enter) => {
                let rest = t.lines[r].split_off(c);
                t.lines.insert(r + 1, rest);
                t.at = (r + 1, 0);
            }
            Input::Func(Func::Backspace) => {
                if c > 0 {
                    t.lines[r].remove(c - 1);
                    t.at = (r, c - 1);
                } else if r > 0 {
                    let line = t.lines.remove(r);
                    let n = t.lines[r - 1].len();
                    t.lines[r - 1].extend(line);
                    t.at = (r - 1, n);
                }
            }
            Input::Func(Func::Del) => {
                if c < t.lines[r].len() {
                    t.lines[r].remove(c);
                } else if r + 1 < t.lines.len() {
                    let line = t.lines.remove(r + 1);
                    t.lines[r].extend(line);
                }
            }
            Input::Func(Func::Left) if c > 0 => t.at = (r, c - 1),
            Input::Func(Func::Left) if r > 0 => t.at = (r - 1, t.lines[r - 1].len()),
            Input::Func(Func::Right) if c < t.lines[r].len() => t.at = (r, c + 1),
            Input::Func(Func::Right) if r + 1 < t.lines.len() => t.at = (r + 1, 0),
            Input::Func(Func::Up) if r > 0 => t.at = (r - 1, c.min(t.lines[r - 1].len())),
            Input::Func(Func::Down) if r + 1 < t.lines.len() => t.at = (r + 1, c.min(t.lines[r + 1].len())),
            Input::Func(Func::Home) => t.at = (r, 0),
            Input::Func(Func::End) => t.at = (r, t.lines[r].len()),
            Input::Func(Func::Exit) => {
                self.end_typing(wp);
                self.focus_on(Place::Insert);
                return Outcome::Keep;
            }
            // (6.2 opens Undelete of the document here, whose third
            // choice, Discard Changes and Exit, throws away what was typed;
            // this program loses nothing: Esc leaves the text as it is and
            // stays in the frame, whose bottom line says "Press F7 when
            // done.")
            Input::Func(Func::Cancel | Func::Esc) => {}
            _ => {}
        }
        // (the line of the cursor in sight; more lines than the frame
        // has scroll)
        let n = inside.max(1);
        if t.at.0 < t.top {
            t.top = t.at.0;
        } else if t.at.0 >= t.top + n {
            t.top = t.at.0 + 1 - n;
        }
        Outcome::Keep
    }

    /// A key while the bar code is typed in its frame.
    fn bar_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some((s, fresh)) = self.bar.as_mut() else { return Outcome::Keep };
        match i {
            Input::Char(c) => {
                if *fresh {
                    s.clear();
                }
                *fresh = false;
                if s.chars().count() < 12 {
                    s.push(*c);
                }
            }
            Input::Func(Func::Backspace) => {
                *fresh = false;
                s.pop();
            }
            Input::Func(Func::Enter | Func::Exit | Func::Tab | Func::MarRel) => {
                let s = s.trim().to_string();
                self.bar = None;
                match crate::barcode::digits(&s) {
                    _ if s.is_empty() => crate::envelope::change(|d| d.bar.clear()),
                    Some(x) => crate::envelope::change(|d| d.bar = crate::barcode::shown(&x)),
                    None => wp.flash("A POSTNET bar code has 5, 9 or 11 digits"),
                }
                match dlg::focus_step(i) {
                    Some(fwd) => self.step(wp, fwd),
                    None => self.focus_on(Place::Insert),
                }
            }
            Input::Func(Func::Cancel | Func::Esc) => {
                self.bar = None;
                self.focus_on(Place::Insert);
            }
            _ => {}
        }
        Outcome::Keep
    }

    /// The addresses used before of one kind (as read when the box opened).
    fn lasts(&self, mailing: bool) -> &[String] {
        if mailing { &self.last.1 } else { &self.last.0 }
    }

    /// The entries of the drop-down list of `p`.
    fn drop_entries(&self, wp: &Wp, p: Place) -> Vec<String> {
        match p {
            Place::Size => (0..crate::envelope::sizes(wp).len()).map(|k| crate::envelope::size62(wp, k).0).collect(),
            Place::LastRet => self.lasts(false).iter().map(|a| one_line(a)).collect(),
            _ => self.lasts(true).iter().map(|a| one_line(a)).collect(),
        }
    }

    /// Entry `k` of the open drop-down list chosen (6.2: the focus goes back
    /// to Insert).
    fn drop_choose(&mut self, wp: &mut Wp, k: usize) {
        let Some(dl) = self.drop.take() else { return };
        self.focus_on(Place::Insert);
        match dl.place {
            Place::Size => {
                // (the same size again keeps Setup's address positions)
                if k < crate::envelope::sizes(wp).len() && k != crate::envelope::draft().size {
                    crate::envelope::change(|d| {
                        d.size = k;
                        d.pos = None;
                    });
                }
            }
            p => {
                let mailing = p == Place::LastMail;
                if let Some(a) = self.lasts(mailing).get(k).cloned() {
                    set_address(wp, mailing, a);
                }
            }
        }
    }

    fn drop_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some(dl) = self.drop.as_ref() else { return Outcome::Keep };
        let n = self.drop_entries(wp, dl.place).len();
        let (mut at, mut search) = (dl.at, dl.search.clone());
        let page = if dl.place == Place::Size { 5 } else { 6 };
        match i {
            Input::Func(Func::Up) => at = at.saturating_sub(1),
            Input::Func(Func::Down) => at = (at + 1).min(n.saturating_sub(1)),
            Input::Func(Func::PgUp) => at = at.saturating_sub(page),
            Input::Func(Func::PgDn) => at = (at + page).min(n.saturating_sub(1)),
            Input::Func(Func::Home) => at = 0,
            Input::Func(Func::End) => at = n.saturating_sub(1),
            Input::Func(Func::Enter | Func::Exit) => {
                if n > 0 {
                    self.drop_choose(wp, at);
                } else {
                    self.drop = None;
                    self.focus_on(Place::Insert);
                }
                return Outcome::Keep;
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Tab | Func::MarRel) => {
                self.drop = None;
                self.focus_on(Place::Insert);
                return Outcome::Keep;
            }
            // (the edit line: a name search, the first entry that starts
            // with what is typed gets the bar)
            Input::Char(c) => search.push(*c),
            Input::Func(Func::Backspace) => {
                search.pop();
            }
            _ => {}
        }
        if search != dl.search && !search.is_empty() {
            let low = search.to_lowercase();
            if let Some(k) = self.drop_entries(wp, dl.place).iter().position(|e| e.to_lowercase().starts_with(&low)) {
                at = k;
            }
        }
        if let Some(dl) = self.drop.as_mut() {
            dl.at = at;
            dl.search = search;
        }
        Outcome::Keep
    }

    /// The question of Close: Yes closes and clears, No (the default),
    /// Enter on No or Esc go back to the box.
    fn ask_input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let Some(yes) = self.ask else { return Outcome::Keep };
        if dlg::focus_step(i).is_some() {
            self.ask = Some(!yes);
            return Outcome::Keep;
        }
        let answer = match i {
            Input::Func(Func::Enter) | Input::Char(' ') => Some(yes),
            Input::Char(c) if c.eq_ignore_ascii_case(&'y') => Some(true),
            Input::Char(c) if c.eq_ignore_ascii_case(&'n') => Some(false),
            Input::Func(Func::Cancel | Func::Esc) => Some(false),
            _ => None,
        };
        match answer {
            Some(true) => {
                self.ask = None;
                self.close(wp)
            }
            Some(false) => {
                self.ask = None;
                Outcome::Keep
            }
            None => Outcome::Keep,
        }
    }

    /// The focus one place on (or back), past what is not there; Tab into
    /// a field starts typing in it, as in 6.2 (the arrows only put the
    /// focus on it).
    fn step(&mut self, wp: &Wp, fwd: bool) {
        for _ in 0..PLACES.len() {
            self.focus = dlg::step(self.focus.min(PLACES.len() - 1), PLACES.len(), fwd);
            if Self::shown(wp, self.place()) {
                break;
            }
        }
    }
}

/// An address typed or chosen: into the envelope; a mailing address makes
/// the bar code when Setup says so.
fn set_address(wp: &Wp, mailing: bool, text: String) {
    let auto = wp.settings.envelope_bar == 0;
    crate::envelope::change(|d| {
        if mailing {
            d.mail = text.trim().to_string();
            if auto {
                d.bar = crate::barcode::find_zip(&d.mail);
            }
        } else {
            d.ret = text.trim_end().to_string();
        }
    });
}

impl Drop for EnvBox {
    fn drop(&mut self) {
        TYPING.with(|t| t.set(false));
    }
}

impl Screen for EnvBox {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }

    /// (F7 in Setup comes back here)
    fn ok_parent(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.input_(wp, i);
        TYPING.with(|t| t.set(self.typing.is_some() && matches!(out, Outcome::Keep)));
        out
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        let out = self.mouse_select_(wp, n, double);
        TYPING.with(|t| t.set(self.typing.is_some() && matches!(out, Outcome::Keep)));
        out
    }

    fn wheel(&mut self, wp: &mut Wp, n: i32) -> bool {
        if self.drop.is_none() {
            return false;
        }
        let k = if n > 0 { Func::Up } else { Func::Down };
        for _ in 0..n.unsigned_abs().min(10) {
            self.drop_input(wp, &Input::Func(k));
        }
        true
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.draw_(wp, g)
    }
}

impl EnvBox {
    fn input_(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if self.ask.is_some() {
            return self.ask_input(wp, i);
        }
        if self.typing.is_some() {
            return self.typing_input(wp, i);
        }
        if self.bar.is_some() {
            return self.bar_input(wp, i);
        }
        if self.drop.is_some() {
            return self.drop_input(wp, i);
        }
        if let Some(fwd) = dlg::focus_step(i) {
            self.step(wp, fwd);
            let p = self.place();
            if dlg::is_tab(i) && matches!(p, Place::Ret | Place::Mail | Place::Bar) {
                return self.act(wp, p);
            }
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Setup) => self.act(wp, Place::Setup),
            Input::Func(Func::Exit) => self.act(wp, Place::Close),
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let p = self.place();
                // (Enter on a check box or a field: the default button,
                // Insert; Space chooses it)
                if *i == Input::Func(Func::Enter) && matches!(p, Place::Omit | Place::Save | Place::Ret | Place::Mail | Place::Bar) {
                    return self.act(wp, Place::Insert);
                }
                self.act(wp, p)
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                let item = ITEMS.iter().find(|it| it.0 == lc || dlg::mnemonic(it.1) == Some(lc)).map(|it| it.2);
                let p = item.or(match lc {
                    'p' => Some(Place::Print),
                    'i' => Some(Place::Insert),
                    _ => None,
                });
                match p {
                    Some(p) if Self::shown(wp, p) => self.act(wp, p),
                    _ => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }

    fn mouse_select_(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        let (what, k) = (n >> 14 << 14, n & 0x3FFF);
        if what == ASK_HIT {
            self.ask = Some(k == 0);
            return self.ask_input(wp, &Input::Func(Func::Enter));
        }
        if self.ask.is_some() {
            return Outcome::Keep;
        }
        match what {
            DROP_HIT => {
                self.drop_choose(wp, k);
                return Outcome::Keep;
            }
            ARROW_HIT => {
                self.drop_input(wp, &Input::Func(if k == 0 { Func::Up } else { Func::Down }));
                return Outcome::Keep;
            }
            _ => {}
        }
        let p = PLACES.get(k).copied();
        // (a click in the frame typed in goes on typing; elsewhere it ends
        // what is typed, as F7 would)
        if let (Some(t), Some(p)) = (self.typing.as_ref(), p) {
            if (p == Place::Mail) == t.mailing && matches!(p, Place::Ret | Place::Mail) {
                return Outcome::Keep;
            }
        }
        self.end_typing(wp);
        if self.bar.is_some() {
            self.bar_input(wp, &Input::Func(Func::Enter));
        }
        match what {
            ITEM_HIT | BTN_HIT => {
                self.drop = None;
                match p {
                    Some(p) => self.act(wp, p),
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }

    fn draw_(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        {
            let mut a: dlg::Answers = ITEMS.iter().filter(|it| Self::shown(wp, it.2)).map(|it| dlg::answer(it.0, it.1)).collect();
            a.push(("Print".into(), vec!['p']));
            a.push(("Insert".into(), vec!['i']));
            dlg::note_answers("Envelope", a, vec![]);
        }
        let d = crate::envelope::draft();
        let l = Self::lay(g);
        self.rows.set(l.inside);
        let (x, y, w) = (l.x, l.y, l.w);
        dlg::frame(g, x, y, w, l.h, "Envelope");
        let busy = self.typing.is_some() || self.bar.is_some() || self.drop.is_some();
        // (6.2 hides the numbers while a field is typed or a list is open)
        let numbers = !busy;
        let at = self.place();
        let end = (x + w).saturating_sub(2);
        let mut cursor = None;
        // an item's number and label at column `cx`; returns the column
        // behind it
        let item = |g: &mut Grid, cx: usize, row: usize, k: usize, focused: bool| -> usize {
            let (key, label, _) = ITEMS[k];
            if numbers {
                g.text(cx, row, &format!("{key}."), dlg::MN);
            }
            wp.hit(row, cx, cx + 3 + dlg::width(label), HitAction::Select(ITEM_HIT + pos(ITEMS[k].2)));
            if numbers { dlg::label(g, cx + 3, row, label, focused) } else { g.text_mn(cx + 3, row, label, dlg::BOX, dlg::BOX) }
        };
        // the column of the marked letter of item `k` at `cx`
        let letter = |cx: usize, k: usize| cx + 3 + ITEMS[k].1.find('~').unwrap_or(0);
        // 1 Envelope Size [ name      size  ↓]
        let r = y + l.items;
        let c = item(g, l.col(3), r, 0, at == Place::Size && numbers);
        let fx = (c + 1).min(end);
        let fe = l.col(65).min(end);
        let (name, dims) = crate::envelope::size62(wp, d.size);
        field2(g, fx, fe, r, &name, &dims);
        wp.hit(r, fx, fe + 1, HitAction::Select(ITEM_HIT + pos(Place::Size)));
        if at == Place::Size && numbers {
            cursor = Some((letter(l.col(3), 0), r));
        }
        // 2, 3: check boxes
        for (k, on) in [(1usize, d.omit), (2, d.save)] {
            let r = y + l.items + k;
            let cx = l.col(3);
            if numbers {
                g.text(cx, r, &format!("{}.", ITEMS[k].0), dlg::MN);
            }
            g.text(cx + 3, r, if on { "[X]" } else { "[ ]" }, dlg::BOX);
            if on {
                g.put(cx + 4, r, 'X', dlg::MN);
            }
            let focused = at == ITEMS[k].2 && numbers;
            let e = if numbers { dlg::label(g, cx + 7, r, ITEMS[k].1, focused) } else { g.text_mn(cx + 7, r, ITEMS[k].1, dlg::BOX, dlg::BOX) };
            wp.hit(r, cx, e, HitAction::Select(ITEM_HIT + pos(ITEMS[k].2)));
            if focused {
                cursor = Some((cx + 7, r));
            }
        }
        // 4, 5: the address frames, side by side; the text right inside
        // the frame line
        let top = y + l.frames;
        for (k, mailing) in [(3usize, false), (4, true)] {
            let (gx, fw) = l.frame(mailing);
            let title = if numbers { format!("{}. {}", ITEMS[k].0, ITEMS[k].1) } else { dlg::unnumbered(ITEMS[k].1) };
            dlg::group(g, gx, top, fw, l.inside + 2, &title);
            if at == ITEMS[k].2 && numbers {
                dlg::label(g, gx + 5, top, ITEMS[k].1, true);
                cursor = Some((gx + 5, top));
            }
            for rr in top..top + l.inside + 2 {
                wp.hit(rr, gx, gx + fw, HitAction::Select(ITEM_HIT + pos(ITEMS[k].2)));
            }
            let typed = self.typing.as_ref().filter(|t| t.mailing == mailing);
            if typed.is_some() && fw > 22 {
                g.text(gx + 1, top + l.inside + 1, "Press F7 when done.  ", dlg::BOX);
            }
            let lines: Vec<Vec<char>> = match typed {
                Some(t) => t.lines.clone(),
                None => (if mailing { &d.mail } else { &d.ret }).split('\n').map(|l| l.chars().collect()).collect(),
            };
            let room = fw.saturating_sub(2);
            let (cr, cc) = typed.map_or((0, 0), |t| (t.at.0.min(t.lines.len().saturating_sub(1)), t.at.1));
            // (the lines from the first shown, the cursor's line in sight)
            let first = typed.map_or(0, |t| t.top.min(cr).max((cr + 1).saturating_sub(l.inside)));
            let ccol = typed.map_or(0, |_| {
                let (at, n) = cells(&lines[cr]);
                at.get(cc).copied().unwrap_or(n)
            });
            let shift = (ccol + 1).saturating_sub(room);
            let dimmed = !mailing && d.omit;
            let st = if dimmed { dlg::dim() } else { dlg::BOX };
            for (n, line) in lines.iter().enumerate().skip(first).take(l.inside) {
                let (at, _) = cells(line);
                let sh = if typed.is_some() { shift } else { 0 };
                for (j, &ch) in line.iter().enumerate() {
                    let (c0, cwid) = (at[j], if ch == '\t' { 1 } else { cw(ch) });
                    if c0 < sh || c0 + cwid > sh + room || ch == '\t' {
                        continue;
                    }
                    g.put(gx + 1 + c0 - sh, top + 1 + n - first, ch, st);
                }
            }
            if typed.is_some() {
                cursor = Some((gx + 1 + ccol - shift, top + 1 + cr - first));
            }
        }
        // 6, 7: the addresses used before, the last one in the field
        let r = y + l.lists;
        for (k, mailing) in [(5usize, false), (6, true)] {
            let (gx, fw) = l.frame(mailing);
            item(g, gx + 2, r, k, at == ITEMS[k].2 && numbers);
            if at == ITEMS[k].2 && numbers {
                cursor = Some((letter(gx + 2, k), r));
            }
            let fe = (gx + fw).saturating_sub(1).min(end);
            let last = self.lasts(mailing).first().map(|a| one_line(a)).unwrap_or_default();
            field2(g, gx + 2, fe, r + 1, &last, "");
            wp.hit(r + 1, gx + 2, fe + 1, HitAction::Select(ITEM_HIT + pos(ITEMS[k].2)));
        }
        // 8: the bar code, under the mailing address: two blanks after
        // the colon; typed in a frame of its own
        if Self::shown(wp, Place::Bar) {
            let r = y + l.bar;
            let (gx, _) = l.frame(true);
            let c = item(g, gx + 2, r, 7, at == Place::Bar && numbers);
            let vx = c + 2;
            match &self.bar {
                Some((v, _)) => {
                    let fe = l.col(76).min(end + 1);
                    let fx = vx.saturating_sub(1);
                    dlg::group(g, fx, r.saturating_sub(1), (fe + 1).saturating_sub(fx).max(2), 3, "");
                    put_cut(g, vx, r, v, fe.saturating_sub(vx), dlg::BOX);
                    cursor = Some(((vx + width_of(v)).min(fe.saturating_sub(1)), r));
                }
                None => {
                    put_cut(g, vx, r, &d.bar, end.saturating_sub(vx), dlg::BOX);
                    if at == Place::Bar && numbers {
                        cursor = Some((letter(gx + 2, 7), r));
                    }
                }
            }
        }
        // the buttons (6.2: the row ends ten columns before the frame)
        let by = (y + l.h).saturating_sub(2);
        let on = |p: Place| at == p && !busy;
        dlg::key_button(wp, g, l.col(3), by, "Setup...", "Shft+F1", on(Place::Setup), Some(HitAction::Select(BTN_HIT + pos(Place::Setup))));
        let row = [
            dlg::Btn::hit("~Print", on(Place::Print), Some(HitAction::Select(BTN_HIT + pos(Place::Print)))),
            dlg::Btn::hit("~Insert", on(Place::Insert), Some(HitAction::Select(BTN_HIT + pos(Place::Insert)))),
            dlg::Btn::hit("Close", on(Place::Close), Some(HitAction::Select(BTN_HIT + pos(Place::Close)))),
            dlg::Btn::hit("Cancel", on(Place::Cancel), Some(HitAction::Select(BTN_HIT + pos(Place::Cancel)))),
        ];
        let bx = dlg::buttons(wp, g, l.col(68), by, &row);
        let k = [Place::Print, Place::Insert, Place::Close, Place::Cancel].iter().position(|&p| on(p));
        if let Some(k) = k {
            cursor = Some((bx[k] + 1, by));
        } else if on(Place::Setup) {
            cursor = Some((l.col(4), by));
        }
        // the open drop-down list
        if let Some(dl) = &self.drop {
            cursor = Some(self.draw_drop(wp, g, &l, dl, fx, fe));
        }
        if let Some(yes) = self.ask {
            cursor = Some(draw_ask(wp, g, &l, yes));
        }
        g.cursor = cursor.or(Some((l.col(3), by)));
    }

    /// The drop-down list open, as 6.2 draws it over its field: the edit
    /// line (where a name search is typed) in place of the field, a line,
    /// the entries (`*` before the size chosen), a scroll bar.  Returns
    /// the place of the cursor.
    fn draw_drop(&self, wp: &Wp, g: &mut Grid, l: &Lay, dl: &DropList, fx: usize, fe: usize) -> (usize, usize) {
        let opts = self.drop_entries(wp, dl.place);
        // (frame: from the field's `[` to its `]`, one line above it)
        let (px, pe, edit, rows) = match dl.place {
            Place::Size => (fx, fe, l.y + l.items, 5),
            p => {
                let (gx, fw) = l.frame(p == Place::LastMail);
                (gx + 2, (gx + fw).saturating_sub(1).min((l.x + l.w).saturating_sub(2)), l.y + l.lists + 1, 6)
            }
        };
        let pw = (pe + 1).saturating_sub(px).max(6);
        let ftop = edit.saturating_sub(1);
        let vis = rows.min(g.rows.saturating_sub(edit + 3)).max(1);
        let n = opts.len();
        let sel = dl.at.min(n.saturating_sub(1));
        let first = dl.top.min(sel).max((sel + 1).saturating_sub(vis));
        dlg::inner(g, px, ftop, pw, vis + 4, "");
        let (x1, sx) = (px + pw - 1, px + pw - 2);
        // the edit line, the line under it
        let sr = edit + 1;
        g.put(sx, edit, '↓', dlg::BOX);
        g.put(px, sr, '├', dlg::BOX);
        g.fill_row(sr, px + 1, x1, '─', dlg::BOX);
        g.put(sx.saturating_sub(1), sr, '┬', dlg::BOX);
        g.put(x1, sr, '┤', dlg::BOX);
        g.put(sx.saturating_sub(1), sr + vis + 1, '┴', dlg::BOX);
        put_cut(g, px + 2, edit, &dl.search, sx.saturating_sub(px + 3), dlg::BOX);
        let chosen = if dl.place == Place::Size { Some(crate::envelope::draft().size) } else { None };
        let room = sx.saturating_sub(px + 3);
        for k in 0..vis {
            let rr = sr + 1 + k;
            g.put(sx.saturating_sub(1), rr, '│', dlg::BOX);
            let j = first + k;
            let Some(o) = opts.get(j) else { continue };
            let st = if j == sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(rr, px + 1, sx.saturating_sub(1), ' ', st);
            if chosen == Some(j) {
                g.put(px + 1, rr, '*', st);
            }
            put_cut(g, px + 2, rr, o, room, st);
            if dl.place == Place::Size {
                let dims = crate::envelope::size62(wp, j).1;
                if room > 27 {
                    put_cut(g, px + 2 + 25, rr, &dims, room - 25, st);
                }
            }
            wp.hit(rr, px + 1, sx.saturating_sub(1), HitAction::Select(DROP_HIT + j));
        }
        // the scroll bar
        let thumb = if n > vis && vis > 2 { 1 + first * (vis - 2) / n.saturating_sub(vis).max(1) } else { 0 };
        for k in 0..vis {
            let ch = if k == 0 && vis > 1 {
                '↑'
            } else if k + 1 == vis && vis > 1 {
                '↓'
            } else if n <= vis || k == thumb.min(vis.saturating_sub(2)) {
                '█'
            } else {
                '▒'
            };
            g.put(sx, sr + 1 + k, ch, dlg::BOX);
        }
        wp.hit(sr + 1, sx, sx + 1, HitAction::Select(ARROW_HIT));
        wp.hit(sr + vis, sx, sx + 1, HitAction::Select(ARROW_HIT + 1));
        ((px + 2 + width_of(&dl.search)).min(sx.saturating_sub(1)), edit)
    }
}

/// The question of Close over the box (whose frame turns single, as 6.2
/// shows a box under another): Yes, No; returns the place of the cursor.
fn draw_ask(wp: &Wp, g: &mut Grid, l: &Lay, yes: bool) -> (usize, usize) {
    let (x1, y1) = ((l.x + l.w).saturating_sub(1), (l.y + l.h).saturating_sub(1));
    for c in l.x + 1..x1 {
        for r in [l.y, y1] {
            if g.get(c, r).is_some_and(|c| c.ch == '═') {
                g.put(c, r, '─', dlg::BOX);
            }
        }
    }
    for r in l.y + 1..y1 {
        g.put(l.x, r, '│', dlg::BOX);
        g.put(x1, r, '│', dlg::BOX);
    }
    g.put(l.x, l.y, '┌', dlg::BOX);
    g.put(x1, l.y, '┐', dlg::BOX);
    g.put(l.x, y1, '└', dlg::BOX);
    g.put(x1, y1, '┘', dlg::BOX);
    let (w, h) = (35usize.min(g.cols), 7usize.min(g.rows));
    let mx = (l.x + 22).min(g.cols.saturating_sub(w));
    let my = (l.y + 8).min(g.rows.saturating_sub(h));
    dlg::frame(g, mx, my, w, h, "");
    for (k, s) in ASK.iter().enumerate() {
        put_cut(g, mx + 3, my + 2 + k, s, w.saturating_sub(4), dlg::BOX);
    }
    let by = my + 5;
    let ye = dlg::button_hit(wp, g, mx + 15, by, "~Yes", yes, Some(HitAction::Select(ASK_HIT)));
    let nx = ye + 6;
    dlg::button_hit(wp, g, nx, by, "~No", !yes, Some(HitAction::Select(ASK_HIT + 1)));
    (if yes { mx + 16 } else { nx + 1 }, by)
}

/// A drop-down field from column `x` (its `[`) to `e` (its `]`) on line
/// `r`: `[ value      more ↓]`, `more` 25 columns after the value (the
/// size of an envelope).
fn field2(g: &mut Grid, x: usize, e: usize, r: usize, value: &str, more: &str) {
    if e < x + 4 {
        return;
    }
    g.put(x, r, '[', dlg::BOX);
    g.fill_row(r, x + 1, e.saturating_sub(1), ' ', dlg::BOX);
    let room = e.saturating_sub(x + 3);
    let two = !more.is_empty() && room > 27;
    put_cut(g, x + 2, r, value, if two { 24 } else { room }, dlg::BOX);
    if two {
        put_cut(g, x + 2 + 25, r, more, room - 25, dlg::BOX);
    }
    g.put(e - 1, r, '↓', dlg::BOX);
    g.put(e, r, ']', dlg::BOX);
}

// ------------------------------------------------------ Envelope Setup

/// The places of Envelope Setup: the size list and its four buttons,
/// the groups 2 and 3, OK and Cancel.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SPlace {
    List,
    Select,
    Create,
    Positions,
    Search,
    Bar,
    BarPos,
    Ok,
    Cancel,
}

const SPLACES: [SPlace; 9] = [SPlace::List, SPlace::Select, SPlace::Create, SPlace::Positions, SPlace::Search, SPlace::Bar, SPlace::BarPos, SPlace::Ok, SPlace::Cancel];

/// The buttons beside the size list: label, place.
const SBUTTONS: [(&str, SPlace); 4] = [("~Select", SPlace::Select), ("~Create...", SPlace::Create), ("~Address Positions...", SPlace::Positions), ("~Name Search", SPlace::Search)];

const BAR62: [&str; 3] = ["~Automatically Create Bar Code", "~Manually Enter Bar Code", "~Remove Bar Code Option"];
const BARPOS62: [&str; 2] = ["~Above Address", "~Below Address"];

/// Envelope Setup (Shift-F1 in the Envelope box), as 6.2 has it: 1
/// Envelope Size (the list, Select, Create..., Address Positions..., Name
/// Search), 2 Bar Code Creation (Automatically, Manually, Remove), 3 Bar
/// Code Position (Above, Below Address); OK, Cancel.  What it changes
/// takes effect at once; Cancel puts back what was there when it opened
/// (a size made with Create... stays).
pub struct EnvSetup {
    focus: usize,
    /// The size with the bar in the list.
    at: usize,
    /// A group open in place: 2 or 3, its entry with the focus.
    open: Option<(SPlace, usize)>,
    /// Name Search: what is typed.
    search: Option<String>,
    /// As it was: the bar code mode and position, the size and positions.
    was: (u8, bool, usize, Option<((i32, i32), (i32, i32))>),
}

const S_LIST: usize = 1 << 14;
const S_BTN: usize = 2 << 14;
const S_ENTRY: usize = 3 << 14;

fn setup_box(wp: &Wp) -> Box<dyn Screen> {
    let d = crate::envelope::draft();
    let focus = SPLACES.iter().position(|&p| p == SPlace::Ok).unwrap_or(0);
    Box::new(EnvSetup { focus, at: d.size, open: None, search: None, was: (wp.settings.envelope_bar, wp.settings.envelope_bar_below, d.size, d.pos) })
}

/// The address positions of the envelope of the box: those of Setup, or
/// where 6.2 puts the addresses.
fn positions(wp: &Wp) -> ((i32, i32), (i32, i32)) {
    let env = crate::envelope::draft_env(wp);
    match crate::envelope::draft().pos {
        Some(p) => p,
        None => ((crate::envelope::EDGE62, crate::envelope::EDGE62), crate::envelope::mail_at62(env.w, env.h)),
    }
}

/// Envelope Address Positions (6.2: the return and the mailing address,
/// each across and down from the corner of the envelope).
fn positions_box() -> Box<dyn Screen> {
    use crate::menus::{Edit, Form, Item};
    use std::rc::Rc;
    let item = |key: char, labels: Vec<&'static str>, mailing: bool| Item {
        key,
        labels,
        value: Rc::new(move |wp: &Wp| {
            let p = positions(wp);
            let (a, b) = if mailing { p.1 } else { p.0 };
            vec![crate::doc::fmt_inches(a), crate::doc::fmt_inches(b)]
        }),
        edit: Edit::Fields(Rc::new(move |wp, v| {
            let mut p = positions(wp);
            let old = if mailing { p.1 } else { p.0 };
            let get = |k: usize, o: i32| v.get(k).and_then(|s| crate::doc::parse_measure(s)).unwrap_or(o).max(0);
            let new = (get(0, old.0), get(1, old.1));
            if mailing { p.1 = new } else { p.0 = new }
            crate::envelope::change(|d| d.pos = Some(p));
        })),
    };
    Form::new(
        "Envelope Address Positions",
        vec![
            item('R', vec!["~Return Address  Horizontal Position:", "                 Vertical Position:"], false),
            item('M', vec!["~Mailing Address Horizontal Position:", "                 Vertical Position:"], true),
        ],
    )
}

impl EnvSetup {
    fn place(&self) -> SPlace {
        SPLACES[self.focus.min(SPLACES.len() - 1)]
    }

    fn focus_on(&mut self, p: SPlace) {
        self.focus = SPLACES.iter().position(|&q| q == p).unwrap_or(0);
    }

    fn take_size(&self, wp: &Wp) {
        let k = self.at;
        if k < crate::envelope::sizes(wp).len() && k != crate::envelope::draft().size {
            crate::envelope::change(|d| {
                d.size = k;
                d.pos = None;
            });
        }
    }

    /// Entry `k` of group `g` chosen.
    fn choose(&mut self, wp: &mut Wp, g: SPlace, k: usize) {
        if g == SPlace::Bar {
            let k = k.min(2) as u8;
            crate::setup::change(wp, move |s| s.envelope_bar = k);
            crate::envelope::change(|d| match k {
                0 => d.bar = crate::barcode::find_zip(&d.mail),
                2 => d.bar.clear(),
                _ => {}
            });
        } else {
            let below = k == 1;
            crate::setup::change(wp, move |s| s.envelope_bar_below = below);
        }
        self.open = None;
        self.focus_on(SPlace::Ok);
    }

    fn act(&mut self, wp: &mut Wp, p: SPlace) -> Outcome {
        self.focus_on(p);
        match p {
            SPlace::List => {}
            SPlace::Select => {
                self.take_size(wp);
                self.focus_on(SPlace::Ok);
            }
            SPlace::Create => return Outcome::Push(crate::envelope::create_size()),
            SPlace::Positions => return Outcome::Push(positions_box()),
            SPlace::Search => {
                self.focus_on(SPlace::List);
                self.search = Some(String::new());
            }
            SPlace::Bar => self.open = Some((p, wp.settings.envelope_bar.min(2) as usize)),
            SPlace::BarPos => self.open = Some((p, usize::from(wp.settings.envelope_bar_below))),
            SPlace::Ok => return Outcome::Close,
            SPlace::Cancel => return self.cancel(wp),
        }
        Outcome::Keep
    }

    fn cancel(&mut self, wp: &mut Wp) -> Outcome {
        let (bar, below, size, pos) = self.was;
        crate::setup::change(wp, move |s| {
            s.envelope_bar = bar;
            s.envelope_bar_below = below;
        });
        crate::envelope::change(|d| {
            d.size = size;
            d.pos = pos;
        });
        Outcome::Close
    }
}

impl Screen for EnvSetup {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }

    /// (F7 in Address Positions comes back here)
    fn ok_parent(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = crate::envelope::sizes(wp).len();
        // a group open in place
        if let Some((g, k)) = self.open {
            let m = if g == SPlace::Bar { 3 } else { 2 };
            match i {
                Input::Func(Func::Up | Func::Left | Func::MarRel) => self.open = Some((g, (k + m - 1) % m)),
                Input::Func(Func::Down | Func::Right | Func::Tab) => self.open = Some((g, (k + 1) % m)),
                Input::Func(Func::Enter | Func::Exit) | Input::Char(' ') => self.choose(wp, g, k),
                Input::Func(Func::Cancel | Func::Esc) => self.open = None,
                Input::Char(c) => {
                    let labels: &[&str] = if g == SPlace::Bar { &BAR62 } else { &BARPOS62 };
                    let lc = c.to_ascii_lowercase();
                    let hit = c.to_digit(10).map(|d| d as usize).filter(|d| (1..=m).contains(d)).map(|d| d - 1).or_else(|| labels.iter().position(|l| dlg::mnemonic(l) == Some(lc)));
                    if let Some(k) = hit {
                        self.choose(wp, g, k);
                    }
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        // the size list (Name Search: what is typed finds a size)
        if self.place() == SPlace::List {
            let step = match i {
                Input::Func(Func::Up) => Some(-1),
                Input::Func(Func::Down) => Some(1),
                Input::Func(Func::Home | Func::PgUp) => Some(-1000),
                Input::Func(Func::End | Func::PgDn) => Some(1000),
                _ => None,
            };
            if let Some(s) = step {
                self.at = (self.at as i64 + s).clamp(0, n.saturating_sub(1) as i64) as usize;
                return Outcome::Keep;
            }
            if let Some(s) = self.search.as_mut() {
                match i {
                    Input::Char(c) => {
                        s.push(*c);
                        let low = s.to_lowercase();
                        if let Some(k) = (0..n).find(|&k| crate::envelope::size62(wp, k).0.to_lowercase().starts_with(&low)) {
                            self.at = k;
                        }
                        return Outcome::Keep;
                    }
                    Input::Func(Func::Backspace) => {
                        s.pop();
                        return Outcome::Keep;
                    }
                    Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => {
                        self.search = None;
                        return Outcome::Keep;
                    }
                    _ => self.search = None,
                }
            }
            if *i == Input::Func(Func::Enter) {
                return self.act(wp, SPlace::Select);
            }
        }
        self.search = None;
        if let Some(fwd) = dlg::focus_step(i) {
            self.focus = dlg::step(self.focus.min(SPLACES.len() - 1), SPLACES.len(), fwd);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Exit) => Outcome::Close,
            Input::Func(Func::Cancel | Func::Esc) => self.cancel(wp),
            Input::Func(Func::Enter) | Input::Char(' ') => {
                let p = self.place();
                if *i == Input::Func(Func::Enter) && matches!(p, SPlace::Bar | SPlace::BarPos) {
                    return Outcome::Close;
                }
                self.act(wp, p)
            }
            Input::Char(c) => {
                let p = match c.to_ascii_lowercase() {
                    '1' | 'e' => Some(SPlace::List),
                    '2' | 'b' => Some(SPlace::Bar),
                    '3' | 'p' => Some(SPlace::BarPos),
                    lc => SBUTTONS.iter().find(|b| dlg::mnemonic(b.0) == Some(lc)).map(|b| b.1),
                };
                match p {
                    Some(p) => self.act(wp, p),
                    None => Outcome::Keep,
                }
            }
            _ => Outcome::Keep,
        }
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        let (what, k) = (n >> 14 << 14, n & 0x3FFF);
        match what {
            S_LIST => {
                self.focus_on(SPlace::List);
                self.at = k;
                Outcome::Keep
            }
            S_ENTRY => {
                let g = if k >= 8 { SPlace::BarPos } else { SPlace::Bar };
                self.choose(wp, g, k % 8);
                Outcome::Keep
            }
            S_BTN => match SPLACES.get(k) {
                Some(&p) => {
                    self.open = None;
                    self.act(wp, p)
                }
                None => Outcome::Keep,
            },
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        #[cfg(test)]
        {
            let mut a: dlg::Answers = vec![dlg::answer('1', "~Envelope Size"), dlg::answer('2', "~Bar Code Creation"), dlg::answer('3', "Bar Code ~Position")];
            for (l, _) in SBUTTONS {
                a.push((l.replace('~', ""), vec![dlg::mnemonic(l).unwrap_or(' ')]));
            }
            dlg::note_answers("Envelope Setup", a, vec![]);
        }
        let (w, h) = (75usize.min(g.cols), 19usize.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Envelope Setup");
        let at = self.place();
        let numbers = self.open.is_none() && at != SPlace::List;
        let col = |dx: usize| x + dx.min(w.saturating_sub(1));
        let mut cursor = None;
        let title = |k: char, label: &str, n: bool| if n { format!("{k}. {label}") } else { dlg::unnumbered(label) };
        // 1: the list of sizes, its scroll bar, its buttons
        let gw = 46usize.min(w.saturating_sub(4));
        dlg::group(g, col(2), y + 2, gw, 6, &title('1', "~Envelope Size", numbers));
        let sx = col(2) + gw.saturating_sub(2);
        g.put(sx.saturating_sub(1), y + 2, '┬', dlg::BOX);
        g.put(sx.saturating_sub(1), y + 7, '┴', dlg::BOX);
        let n = crate::envelope::sizes(wp).len();
        let vis = 4usize;
        let sel = self.at.min(n.saturating_sub(1));
        let first = (sel + 1).saturating_sub(vis);
        let room = sx.saturating_sub(col(4) + 1);
        for k in 0..vis {
            let r = y + 3 + k;
            g.put(sx.saturating_sub(1), r, '│', dlg::BOX);
            g.put(sx, r, if k == 0 { '↑' } else if k + 1 == vis { '↓' } else { '█' }, dlg::BOX);
            let j = first + k;
            if j >= n {
                continue;
            }
            let (name, dims) = crate::envelope::size62(wp, j);
            let st = if j == sel && at == SPlace::List { dlg::SEL } else { dlg::BOX };
            g.fill_row(r, col(3), sx.saturating_sub(1), ' ', st);
            put_cut(g, col(4), r, &name, room.min(24), st);
            if room > 27 {
                put_cut(g, col(4) + 25, r, &dims, room - 25, st);
            }
            wp.hit(r, col(3), sx.saturating_sub(1), HitAction::Select(S_LIST + j));
            if j == sel && at == SPlace::List {
                cursor = Some((col(4), r));
            }
        }
        for (k, (label, p)) in SBUTTONS.iter().enumerate() {
            let r = y + 3 + k;
            let bx = col(53);
            let f = at == *p && self.open.is_none();
            let e = dlg::label(g, bx, r, label, f);
            wp.hit(r, bx, e, HitAction::Select(S_BTN + SPLACES.iter().position(|q| q == p).unwrap_or(0)));
            if f {
                cursor = Some((bx, r));
            }
        }
        // 2, 3: the groups of round buttons; open in place, numbered
        let gw2 = 46usize.min(w.saturating_sub(4));
        for (key, label, gp, top, entries, chosen) in [
            ('2', "~Bar Code Creation", SPlace::Bar, y + 8, &BAR62[..], wp.settings.envelope_bar.min(2) as usize),
            ('3', "Bar Code ~Position", SPlace::BarPos, y + 13, &BARPOS62[..], usize::from(wp.settings.envelope_bar_below)),
        ] {
            let open = self.open.filter(|o| o.0 == gp);
            dlg::group(g, col(2), top, gw2, entries.len() + 2, &title(key, label, numbers));
            for (k, e) in entries.iter().enumerate() {
                let r = top + 1 + k;
                if open.is_some() {
                    g.text(col(4), r, &format!("{}.", k + 1), dlg::MN);
                }
                g.text(col(7), r, if k == chosen { "(■)" } else { "( )" }, dlg::BOX);
                let f = open.is_some_and(|o| o.1 == k);
                let end = if open.is_some() { dlg::label(g, col(11), r, e, f) } else { g.text_mn(col(11), r, e, dlg::BOX, dlg::BOX) };
                wp.hit(r, col(4), end, HitAction::Select(S_ENTRY + k + if gp == SPlace::BarPos { 8 } else { 0 }));
                if f {
                    cursor = Some((col(11), r));
                }
            }
            if at == gp && open.is_none() && numbers {
                cursor = Some((col(4) + 3 + label.find('~').unwrap_or(0), top));
            }
        }
        // OK, Cancel
        let by = (y + h).saturating_sub(2);
        let ok = at == SPlace::Ok && self.open.is_none();
        let cancel = at == SPlace::Cancel && self.open.is_none();
        let row = [
            dlg::Btn::hit("OK", ok, Some(HitAction::Select(S_BTN + SPLACES.iter().position(|q| *q == SPlace::Ok).unwrap_or(0)))),
            dlg::Btn::hit("Cancel", cancel, Some(HitAction::Select(S_BTN + SPLACES.iter().position(|q| *q == SPlace::Cancel).unwrap_or(0)))),
        ];
        let bx = dlg::buttons(wp, g, (x + w).saturating_sub(1), by, &row);
        if ok {
            cursor = Some((bx[0] + 1, by));
        } else if cancel {
            cursor = Some((bx[1] + 1, by));
        }
        g.cursor = cursor.or(Some((bx[0] + 1, by)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(tag: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("bsw51_envfile_{tag}_{}_{:?}.txt", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
        let _ = std::fs::remove_file(&p);
        let mut bad = p.clone().into_os_string();
        bad.push(".bad");
        let _ = std::fs::remove_file(&bad);
        use_file(Some(p.clone()));
        p
    }

    fn done(p: &std::path::Path) {
        let _ = std::fs::remove_file(p);
        let mut bad = p.to_path_buf().into_os_string();
        bad.push(".bad");
        let _ = std::fs::remove_file(&bad);
        use_file(None);
    }

    /// Review B 1: an address with `|`, `\r`, a backslash or a tab in it
    /// comes back as it was and is not added to the list again.
    #[test]
    fn every_character_of_an_address_comes_back() {
        let p = file("chars");
        let odd = "lead|ing\r\nback\\slash\tand \\n too";
        for _ in 0..3 {
            remember(odd, "M|1");
        }
        assert_eq!(last_addresses(false), [odd]);
        assert_eq!(last_addresses(true), ["M|1"]);
        // (blanks at the ends do not make another one)
        remember("lead|ing\r\nback\\slash\tand \\n too  ", "");
        assert_eq!(last_addresses(false).len(), 1);
        for k in 0..15 {
            remember(&format!("R{k}"), "");
        }
        assert_eq!(last_addresses(false).len(), KEEP);
        assert_eq!(last_addresses(false)[0], "R14");
        done(&p);
    }

    /// A file without the first line, as a test build of 2.0.10 wrote it
    /// (`|` between the lines; no released version had the file), is read.
    #[test]
    fn a_headerless_file_of_a_test_build_is_read() {
        let p = file("old");
        std::fs::write(&p, "R\tOld One|Old Street\nM\tAda|Mill Lane\n").unwrap();
        assert_eq!(last_addresses(false), ["Old One\nOld Street"]);
        remember("New", "");
        assert_eq!(last_addresses(false), ["New", "Old One\nOld Street"]);
        assert_eq!(last_addresses(true), ["Ada\nMill Lane"]);
        assert!(std::fs::read_to_string(&p).unwrap().starts_with(HEAD));
        done(&p);
    }

    /// Review B 6: a damaged file (not text, or lines this program did not
    /// write) is kept beside as `.bad` before a new one is written; what
    /// could be read of it stays in the lists.
    #[test]
    fn a_damaged_file_is_kept_as_bad() {
        let p = file("bad");
        std::fs::write(&p, [0xFFu8, 0xFE, b'x']).unwrap();
        assert!(last_addresses(false).is_empty());
        remember("New", "");
        let mut bad = p.clone().into_os_string();
        bad.push(".bad");
        assert_eq!(std::fs::read(&bad).unwrap(), [0xFFu8, 0xFE, b'x']);
        assert_eq!(last_addresses(false), ["New"]);
        std::fs::write(&p, format!("{HEAD}\nR\tGood\nsomething else\nR\tbad \\q escape\n")).unwrap();
        remember("Newer", "");
        // (the first `.bad` is not written over: the next one is `.bad1`)
        let mut bad1 = p.clone().into_os_string();
        bad1.push(".bad1");
        assert_eq!(std::fs::read(&bad).unwrap(), [0xFFu8, 0xFE, b'x']);
        assert!(std::fs::read_to_string(&bad1).unwrap().contains("something else"));
        let _ = std::fs::remove_file(&bad1);
        assert_eq!(last_addresses(false), ["Newer", "Good"]);
        done(&p);
    }

    /// Review 2B 6: a file that cannot be read (here: a folder in its
    /// place) is neither renamed nor written, and nothing is kept; the box
    /// says so once, at Insert.
    #[test]
    fn an_unreadable_file_is_not_touched() {
        let p = file("unreadable");
        std::fs::create_dir_all(&p).unwrap();
        assert!(!remember("Ret", "Mail"));
        let mut bad = p.clone().into_os_string();
        bad.push(".bad");
        assert!(p.is_dir() && !std::path::Path::new(&bad).exists());
        // through the box: the envelope goes in, one message
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(true);
        wp.settings.interface = "62".into();
        crate::envelope::change(|d| *d = crate::envelope::Draft { mail: "Ada".into(), ..Default::default() });
        let mut b = open();
        wp.message = None;
        let out = b.input(&mut wp, &Input::Char('i'));
        assert!(matches!(out, Outcome::Close));
        assert!(wp.message.as_deref().is_some_and(|m| m.contains("not kept")), "{:?}", wp.message);
        assert!(p.is_dir());
        crate::dlg::set(false);
        let _ = std::fs::remove_dir(&p);
        done(&p);
    }

    /// Review 2B 6: a byte order mark before the first line is passed
    /// over; an address of more than 20 lines or 2,000 characters is not
    /// kept (the others stay); the file is written in one piece (no temp
    /// file left beside it).
    #[test]
    fn a_bom_long_addresses_and_whole_writes() {
        let p = file("bom");
        std::fs::write(&p, format!("\u{feff}{HEAD}\nR\tA\\nB\nM\tC\n")).unwrap();
        assert_eq!(last_addresses(false), ["A\nB"]);
        let long_lines = vec!["x"; MAX_LINES + 1].join("\n");
        let long_chars = "y".repeat(MAX_CHARS + 1);
        assert!(remember(&long_lines, &long_chars));
        assert_eq!(last_addresses(false), ["A\nB"]);
        assert_eq!(last_addresses(true), ["C"]);
        assert!(remember(&vec!["z"; MAX_LINES].join("\n"), ""));
        assert_eq!(last_addresses(false).len(), 2);
        let dir = p.parent().unwrap();
        let stem = p.file_name().unwrap().to_string_lossy().to_string();
        let left: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&stem) && e.file_name().to_string_lossy().ends_with(".tmp")).collect();
        assert!(left.is_empty());
        done(&p);
    }

    /// Review 2B 10: a test that names no file of its own gets one of its
    /// thread in the temp folder, never the shared test settings folder.
    #[test]
    fn a_test_never_writes_the_shared_address_file() {
        use_file(None);
        let f = last_file();
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        assert!(!f.starts_with(crate::settings::config_dir()), "{f:?}");
        assert!(f.starts_with(std::env::temp_dir()) && f.to_string_lossy().contains(&std::process::id().to_string()));
        assert!(remember("", "Thread Own"));
        assert_eq!(last_addresses(true), ["Thread Own"]);
        let _ = std::fs::remove_file(&f);
    }

    /// Review 2B 6: the lists are read when the box opens, not at every
    /// key or drawing: a file changed under the open box changes nothing
    /// on the screen; Insert reads it again before it writes.
    #[test]
    fn the_lists_are_read_when_the_box_opens() {
        let p = file("once");
        assert!(remember("First Ret", "First Mail"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(true);
        wp.settings.interface = "62".into();
        let b = open();
        std::fs::write(&p, format!("{HEAD}\nR\tOther Ret\n")).unwrap();
        let mut g = Grid::new(80, 25, wp.theme.normal);
        b.draw(&wp, &mut g);
        let t: String = g.cells.iter().map(|c| c.ch).collect();
        assert!(t.contains("First Ret") && !t.contains("Other Ret"));
        crate::dlg::set(false);
        done(&p);
    }

    #[test]
    fn tabs_and_wide_characters_take_their_columns() {
        let (at, n) = cells(&"Abc\tdef".chars().collect::<Vec<_>>());
        assert_eq!((at[4], n), (5, 8));
        let (at, n) = cells(&"漢a".chars().collect::<Vec<_>>());
        assert_eq!((at[1], n), (2, 3));
    }
}
