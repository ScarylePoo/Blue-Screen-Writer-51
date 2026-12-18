//! Start-up switches for runs without a window (issue 40): a batch file
//! converts documents, or plays a macro on them, and gets an exit code.
//!
//! * `/silent` (`--silent`): no window.  The run ends when the macro of
//!   `/m-NAME` ends or leaves the program, after the `/saveto…` switch has
//!   written its file; it always ends: a macro waiting for a key, a prompt
//!   or a box nobody can answer ends the run with an error, and the time
//!   limit (`/timeout-N`, seconds, 120 if not given, a day at most) ends it
//!   in any case.  A macro that leaves the program ends there (the
//!   document is saved as it left it; the next document gets the macro
//!   again); one that ends in a header or note: that is closed as F7 does.
//! * Names on the command line of a run with `/silent` or `/saveto…` are
//!   relative to the folder the program was started in; a silent run also
//!   works there (its macro's file names).  With the window only, a
//!   relative name is taken from there when it exists there, else from the
//!   Documents folder of Location of Files (as 2.0.10: see `start_paths`).
//! * `/saveto<format>` (`/savetodocx`, `/savetowp5`, `/savetortf` …, the
//!   formats of Save As): the document opened is written in that format,
//!   after the start macro if there is one, as `name.ext.<format>` beside it
//!   (`/out-PATH`: that file, or that folder; the switch decides the
//!   format, not the name); an existing file only with `/overwrite`, and
//!   never one this run wrote.  Without `/silent` the document stays open.
//! * `/log-PATH`: every message of the run is added to that file too.
//!
//! On Linux and macOS a leading `/` names a path: there the switches are
//! written `--silent`, `--savetodocx`, `--out=PATH`, `--timeout=N`,
//! `--log=PATH`, `--overwrite` (the `/` forms count only where no file or
//! folder of that name exists).  Exit codes: 0 done, 1 a switch is wrong,
//! 2 a file cannot be opened, 3 the target cannot be written, 4 the macro
//! failed or waits for an answer, 5 the time limit.  A silent run writes no
//! settings, no list of last files, no history, no recovery copies, uses no
//! clipboard of the system and prints nothing.

use crate::ui::Wp;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// A silent run: nothing is written to the settings folder.
pub static SILENT: AtomicBool = AtomicBool::new(false);

pub fn silent() -> bool {
    SILENT.load(Ordering::Relaxed)
}

/// A format of `/saveto…`: the switch name, the file extension, the
/// text encoding (plain text only).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Format {
    pub name: &'static str,
    pub ext: &'static str,
    pub enc: Option<crate::export::TextEnc>,
}

const fn f(name: &'static str, ext: &'static str) -> Format {
    Format { name, ext, enc: None }
}

/// The formats Save As writes (Ctrl-F5, 3 and its More), by switch name.
pub const FORMATS: &[Format] = &[
    f("docx", "docx"),
    f("pdf", "pdf"),
    f("odt", "odt"),
    f("rtf", "rtf"),
    f("html", "html"),
    Format { name: "txt", ext: "txt", enc: Some(crate::export::TextEnc::Utf8) },
    Format { name: "txt1252", ext: "txt", enc: Some(crate::export::TextEnc::Win1252) },
    Format { name: "txt850", ext: "txt", enc: Some(crate::export::TextEnc::Dos850) },
    Format { name: "txt1251", ext: "txt", enc: Some(crate::export::TextEnc::Win1251) },
    f("bsw", "bsw"),
    f("wp5", "wp5"),
    f("fodt", "fodt"),
    f("ott", "ott"),
    f("wpd", "wpd"),
];

pub fn format_named(name: &str) -> Option<Format> {
    let n = name.trim().trim_start_matches(['-', '=', '.']).to_ascii_lowercase();
    FORMATS.iter().copied().find(|f| f.name == n)
}

/// What the switches of a run asked for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opts {
    pub silent: bool,
    pub save_to: Option<Format>,
    pub out: Option<PathBuf>,
    pub overwrite: bool,
    /// Seconds (None: the standard 120).
    pub timeout: Option<u64>,
    pub log: Option<PathBuf>,
    /// A switch of ours with a wrong value (reported before anything runs).
    pub bad: Option<String>,
}

pub const DEFAULT_TIMEOUT: u64 = 120;
/// The longest time limit (a day): a larger number is taken as this.
pub const MAX_TIMEOUT: u64 = 86_400;

impl Opts {
    pub fn any(&self) -> bool {
        self.silent || self.save_to.is_some() || self.bad.is_some()
    }

    fn limit(&self) -> Duration {
        Duration::from_secs(self.timeout.unwrap_or(DEFAULT_TIMEOUT).clamp(1, MAX_TIMEOUT))
    }
}

/// A name given on the command line: relative to `base`, the folder the
/// program was started in (the batch file's), never to the Documents
/// folder of Location of Files.
pub fn arg_path(base: &Path, s: &str) -> PathBuf {
    let s = s.trim().trim_matches('"');
    let p = Path::new(s);
    if p.is_absolute() || s.starts_with("\\\\") || s.starts_with("//") || base.as_os_str().is_empty() {
        p.to_path_buf()
    } else {
        base.join(p)
    }
}

/// The names of the command line made whole against `base` (the current
/// folder of the process): the files, `/out-` and `/log-`.  A silent run
/// also works in `base`: a macro it plays sees that folder as the current
/// one (a file it opens or saves by a short name is there).
///
/// A start with the window (no `/silent`, no `/saveto…`) takes a relative
/// file name from `base` only when it is there (`bsw51 letter.wp` typed in
/// a folder); else as 2.0.10 did, from the current folder of the program
/// (the Documents folder of Location of Files), where a new document gets
/// that name when it exists nowhere (a shortcut `bsw51.exe LETTER.WP`).
pub fn start_paths(wp: &mut Wp, base: &Path, files: &mut [String], o: &mut Opts) {
    let window = !o.silent && o.save_to.is_none();
    for f in files.iter_mut() {
        let p = arg_path(base, f);
        *f = if window && !p.is_file() { wp.resolve_path(f) } else { p }.display().to_string();
    }
    if let Some(p) = o.out.take() {
        o.out = Some(arg_path(base, &p.display().to_string()));
    }
    if let Some(p) = o.log.take() {
        o.log = Some(arg_path(base, &p.display().to_string()));
    }
    if o.silent && base.is_dir() {
        wp.cwd = base.to_path_buf();
    }
}

/// `a` without its switch prefix `/` or `--` (lower case for the name):
/// None when it is no switch.  A `/` form counts only where no file or
/// folder of that name exists, on every system (on Windows `/savetoday.txt`
/// is `\savetoday.txt` on the current drive: a file there is a file).
fn body(a: &str) -> Option<&str> {
    if let Some(b) = a.strip_prefix("--") {
        return Some(b);
    }
    let b = a.strip_prefix('/')?;
    if !Path::new(a).exists() { Some(b) } else { None }
}

/// The value of a switch `name` written `name-VALUE`, `name=VALUE` or
/// `nameVALUE` (the last only for `saveto`).
fn value<'a>(b: &'a str, name: &str) -> Option<&'a str> {
    let head = b.get(..name.len()).filter(|h| h.eq_ignore_ascii_case(name))?;
    let rest = &b[head.len()..];
    match rest.chars().next() {
        Some('-' | '=') => Some(&rest[1..]),
        _ if name == "saveto" => Some(rest),
        _ => None,
    }
}

/// Take argument `a` if it is one of the switches of this module.
pub fn take(a: &str, o: &mut Opts) -> bool {
    let Some(b) = body(a) else { return false };
    let l = b.to_ascii_lowercase();
    match l.as_str() {
        "silent" => o.silent = true,
        "overwrite" => o.overwrite = true,
        _ => {
            if let Some(v) = value(b, "saveto") {
                match format_named(v) {
                    Some(f) => o.save_to = Some(f),
                    None => {
                        let names: Vec<&str> = FORMATS.iter().map(|f| f.name).collect();
                        o.bad = Some(format!("unknown format \"{v}\" in {a} (known: {})", names.join(", ")));
                    }
                }
            } else if let Some(v) = value(b, "out") {
                o.out = Some(PathBuf::from(v.trim_matches('"')));
            } else if let Some(v) = value(b, "log") {
                o.log = Some(PathBuf::from(v.trim_matches('"')));
            } else if let Some(v) = value(b, "timeout") {
                // (a whole number of seconds above 0; more than a day is a day)
                let v = v.trim();
                let digits = !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit());
                match v.parse::<u64>() {
                    Ok(n) if digits && n > 0 => o.timeout = Some(n.min(MAX_TIMEOUT)),
                    // (only digits, but too many for a number: the longest)
                    Err(_) if digits && v.trim_start_matches('0').len() > 1 => o.timeout = Some(MAX_TIMEOUT),
                    _ => o.bad = Some(format!("{a}: the time limit is a whole number of seconds above 0")),
                }
            } else {
                return false;
            }
        }
    }
    true
}

// ------------------------------------------------------------- messages

thread_local! {
    static LOG: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
    /// The files this run has written: never replaced by a later document
    /// of the same run (two inputs of one name into one `/out-` folder).
    /// (None outside a silent run)
    static WRITTEN: std::cell::RefCell<Option<Vec<PathBuf>>> = const { std::cell::RefCell::new(None) };
    /// A macro of a silent run is playing (`playing`).
    static PLAYING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// What the run said (for the tests).
    #[cfg(test)]
    static SAID: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The program has no console of its own on Windows (a window program):
/// one of the window or batch file that started it is taken, once.
#[cfg(not(test))]
fn attach_console() {
    #[cfg(windows)]
    {
        static DONE: std::sync::Once = std::sync::Once::new();
        DONE.call_once(|| {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetStdHandle(n: u32) -> isize;
                fn AttachConsole(pid: u32) -> i32;
            }
            const STD_ERROR_HANDLE: u32 = -12i32 as u32;
            const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
            // (an error output led into a file or a pipe is kept as it is)
            let h = unsafe { GetStdHandle(STD_ERROR_HANDLE) };
            if h == 0 || h == -1 {
                unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
            }
        });
    }
}

/// One line for the batch file: on the error output (`err`) or the
/// normal one, and into the log file of `/log-PATH`.
pub fn say(line: &str, err: bool) {
    use std::io::Write;
    #[cfg(test)]
    SAID.with(|s| s.borrow_mut().push(line.to_string()));
    #[cfg(not(test))]
    {
        attach_console();
        let l = format!("bsw51: {line}\n");
        if err {
            let _ = std::io::stderr().write_all(l.as_bytes());
        } else {
            let _ = std::io::stdout().write_all(l.as_bytes());
            let _ = std::io::stdout().flush();
        }
    }
    LOG.with(|g| {
        if let Some(p) = g.borrow().as_ref() {
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
                let (d, t) = crate::filelist::fmt_time(std::time::SystemTime::now());
                let _ = writeln!(f, "{d} {t} {}{line}", if err { "ERROR: " } else { "" });
            }
        }
    });
}

#[cfg(test)]
pub fn said() -> Vec<String> {
    SAID.with(|s| std::mem::take(&mut *s.borrow_mut()))
}

/// A failed step: the exit code and the line said.
pub type Fail = (i32, String);

// ---------------------------------------------------------- the steps

/// The file `name.ext.<format>` beside `src`, or as `/out-PATH` names it
/// (an existing folder, or a name ending in a separator: the file in it).
pub fn target(src: &Path, f: &Format, out: Option<&Path>) -> PathBuf {
    let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "document".into());
    let own = format!("{name}.{}", f.ext);
    match out {
        Some(o) if o.is_dir() || o.as_os_str().to_string_lossy().ends_with(['/', '\\']) => o.join(own),
        Some(o) => o.to_path_buf(),
        None => src.with_file_name(own),
    }
}

/// Open `p` into the current document without asking anything (no list
/// of last files, no history, no question).
pub fn open(wp: &mut Wp, p: &Path) -> Result<(), Fail> {
    if !p.exists() {
        return Err((2, format!("{}: file not found", p.display())));
    }
    if p.is_dir() {
        return Err((2, format!("{}: is a folder, not a file", p.display())));
    }
    if crate::fileio::is_encrypted(p) {
        return Err((2, format!("{}: the file is password-protected (open it in the window)", p.display())));
    }
    let doc = crate::fileio::load(p).map_err(|e| (2, format!("{}: cannot be opened ({e})", p.display())))?;
    let mut ed = crate::editor::Editor::with_doc(doc, Some(p.to_path_buf()));
    ed.reveal = wp.ed_ref().reveal;
    ed.disk_stamp = crate::history::file_stamp(p);
    ed.settle();
    let cur = wp.cur;
    wp.docs[cur] = ed;
    wp.after_edit();
    Ok(())
}

/// Write the current document to `to` in format `f` through Save As (the
/// document keeps its own name).  Ok: what Save As said ("Saved …", what
/// the format could not keep).
pub fn save(wp: &mut Wp, f: &Format, to: &Path, overwrite: bool) -> Result<String, Fail> {
    if WRITTEN.with(|w| w.borrow().iter().flatten().any(|p| p == to || crate::history::same_path(p, to))) {
        return Err((3, format!("{}: already written by this run from another document of the same name (not replaced; use /out- with a file name, or another folder)", to.display())));
    }
    if to.exists() && !overwrite {
        return Err((3, format!("{}: the file exists (/overwrite replaces it)", to.display())));
    }
    if to.is_dir() {
        return Err((3, format!("{}: is a folder", to.display())));
    }
    if wp.ed_ref().path.as_deref().is_some_and(|p| crate::history::same_path(p, to)) && !overwrite {
        return Err((3, format!("{}: is the document itself (/overwrite replaces it)", to.display())));
    }
    if let Some(d) = to.parent().filter(|d| !d.as_os_str().is_empty() && !d.is_dir()) {
        return Err((3, format!("{}: folder not found", d.display())));
    }
    wp.message = None;
    if f.ext == "pdf" {
        // (the program's own PDF writer: never the printer of the system)
        #[cfg(windows)]
        {
            let pages = crate::print::pages_of(wp);
            let label = wp.doc_label();
            match crate::pdfw::save(to, &pages, &label) {
                Ok(notes) => wp.message = Some(notes.first().map_or_else(|| format!("Saved {}", to.display()), |n| format!("Saved {} {n}", to.display()))),
                Err(e) => wp.message = Some(format!("ERROR: {e}")),
            }
        }
        #[cfg(not(windows))]
        crate::print::save_pdf(wp, to);
    } else {
        // (the switch decides the format, whatever the target is called)
        crate::docinfo::save_as_format(wp, to, f.ext, f.enc);
    }
    let said = wp.message.clone().unwrap_or_default();
    if let Some(e) = said.strip_prefix("ERROR: ") {
        return Err((3, format!("{}: {e}", to.display())));
    }
    if !to.is_file() {
        return Err((3, format!("{}: not written", to.display())));
    }
    WRITTEN.with(|w| w.borrow_mut().as_mut().map(|v| v.push(to.to_path_buf())));
    let said = said.trim_matches(|c| c == '*' || c == ' ').to_string();
    Ok(if said.is_empty() { format!("Saved {}", to.display()) } else { said })
}

/// What waits on the screen: the title of a box (`╔═ Title ═╗`) and its
/// first lines, else the last line (a question or prompt waiting there).
fn bottom_line(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let line = |r: usize| (0..g.cols).map(|c| g.get(c, r).map_or(' ', |x| x.ch)).collect::<String>();
    let frame = |c: char| "╔╗╚╝═║┌┐└┘─│╤╧╟╢".contains(c);
    // (a box: the text between its frame lines, a few lines of it)
    if let Some(top) = (0..g.rows).find(|&r| line(r).contains('╔')) {
        let mut parts: Vec<String> = Vec::new();
        for r in top..g.rows.min(top + 6) {
            let l = line(r);
            let Some(a) = l.find(['╔', '║', '╚']) else { continue };
            let inner: String = l[a..].chars().skip(1).take_while(|&c| !"╗║╝".contains(c)).collect();
            let t = inner.trim_matches(|c: char| frame(c) || c == ' ').to_string();
            if !t.is_empty() {
                parts.push(t);
            }
            if l[a..].starts_with('╚') {
                break;
            }
        }
        if !parts.is_empty() {
            return parts.join(" / ");
        }
    }
    (0..g.rows).rev().map(|r| line(r).trim().to_string()).find(|l| !l.is_empty()).unwrap_or_default()
}

fn running(wp: &Wp) -> bool {
    crate::wpm::is_running(wp) || crate::mac6_vm::is_running(wp)
}

/// Play the macro `name` to its end (or the end of the program).  It may
/// not wait for anything but time, and not past `until`.
pub fn play(wp: &mut Wp, name: &str, until: Instant) -> Result<(), Fail> {
    PLAYING.with(|p| p.set(true));
    let r = play_in(wp, name, until);
    PLAYING.with(|p| p.set(false));
    r
}

/// A macro of a silent run is playing: leaving the program (6.x
/// `ExitWordPerfect`) ends the macro there, asking nothing.
pub fn playing() -> bool {
    PLAYING.with(|p| p.get())
}

fn play_in(wp: &mut Wp, name: &str, until: Instant) -> Result<(), Fail> {
    let up = name.trim().to_uppercase();
    wp.message = None;
    crate::macros::run_typed(wp, name);
    let mut error: Option<String> = wp.message.clone().filter(|m| m.starts_with("ERROR"));
    if error.is_some() && !running(wp) {
        return Err((4, format!("macro {up}: {}", error.unwrap_or_default().trim_start_matches("ERROR: "))));
    }
    loop {
        let moved = crate::pump(wp);
        wp.after_edit();
        if let Some(m) = wp.message.clone().filter(|m| m.starts_with("ERROR")) {
            error = Some(m);
        }
        if wp.quit {
            // (it left the program: the macro ends there, as in the window)
            wp.macro_vm = None;
            wp.mac6 = None;
            return Ok(());
        }
        if Instant::now() >= until {
            return Err((5, format!("macro {up}: time limit reached")));
        }
        if !running(wp) {
            if let Some(e) = error {
                return Err((4, format!("macro {up}: {}", e.trim_start_matches("ERROR: "))));
            }
            // (it left a question, prompt or box open: it did not finish;
            // a header, footer or note on top is closed by `close_subs`,
            // with the menus it was opened from)
            if wp.screens.last().is_some_and(|s| s.kind() != crate::ui::ScreenKind::SubEdit) {
                return Err((4, format!("macro {up} ended at a question nobody can answer: {}", bottom_line(wp))));
            }
            return Ok(());
        }
        if !moved {
            let next = [crate::mac6_vm::next_deadline(wp), crate::wpm::next_deadline(wp)].into_iter().flatten().min();
            match next {
                // (WAIT: it goes on by itself)
                Some(t) => std::thread::sleep(t.min(until).saturating_duration_since(Instant::now()).min(Duration::from_millis(200))),
                None => return Err((4, format!("macro {up} waits for a key or an answer nobody can give: {}", bottom_line(wp)))),
            }
        }
    }
}

/// Close the sub-editors a macro left open (a header, footer, note …) as
/// F7 would, so that the whole document is saved and the next one starts
/// on the document's screen.  The menus a sub-editor was opened from
/// (5.1: Format, Format: Page under Header A) are left as F7 leaves them
/// in the window, one Exit at a time, as long as Exit leaves each without
/// a question and without changing any document (else code 4: what it
/// did is not saved).  Anything else on top (a prompt, a question, a
/// list, a menu the macro itself ended in) waits for an answer nobody can
/// give: code 4.
fn close_subs(wp: &mut Wp, up: &str) -> Result<(), Fail> {
    use crate::ui::ScreenKind;
    let (mut closed, mut exits) = (false, 0);
    while let Some(kind) = wp.screens.last().map(|s| s.kind()) {
        let n = wp.screens.len();
        let subs = wp.screens.iter().filter(|s| s.kind() == ScreenKind::SubEdit).count();
        match kind {
            ScreenKind::SubEdit => {
                wp.message = None;
                wp.input(crate::keys::Input::Func(crate::keys::Func::Exit));
                crate::pump(wp);
                wp.after_edit();
                // (a style's codes: F7 brings back the Styles screens the
                // editor was opened from, which it kept aside)
                let left = wp.screens.iter().filter(|s| s.kind() == ScreenKind::SubEdit).count() < subs;
                if !left {
                    let why = wp.message.clone().unwrap_or_default();
                    let why = why.trim_start_matches("ERROR: ");
                    return Err((4, format!("macro {up} ended in a header, footer or note that cannot be closed{}", if why.is_empty() { String::new() } else { format!(": {why}") })));
                }
                closed = true;
            }
            ScreenKind::Menu(_) | ScreenKind::Other if closed => {
                exits += 1;
                if exits > 16 {
                    return Err((4, format!("macro {up} ended at a question nobody can answer: {}", bottom_line(wp))));
                }
                let prints = |wp: &Wp| (wp.cur, wp.docs.iter().map(|e| crate::history::fingerprint(&e.doc)).collect::<Vec<_>>());
                let before = prints(wp);
                wp.message = None;
                wp.input(crate::keys::Input::Func(crate::keys::Func::Exit));
                crate::pump(wp);
                wp.after_edit();
                // (it went back, and no further than the menus: no
                // sub-editor under it was left by it)
                let left = wp.screens.len() <= n && wp.screens.iter().filter(|s| s.kind() == ScreenKind::SubEdit).count() == subs;
                if !left || prints(wp) != before || wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR")) {
                    return Err((4, format!("macro {up} ended at a question nobody can answer: {}", bottom_line(wp))));
                }
            }
            _ => return Err((4, format!("macro {up} ended at a question nobody can answer: {}", bottom_line(wp)))),
        }
    }
    Ok(())
}

/// One document (or none) of a run: open it, play the macro, write the
/// format asked for.  Ok: the lines to say.
pub fn one(wp: &mut Wp, file: Option<&Path>, mac: Option<&str>, o: &Opts, until: Instant) -> Result<Vec<String>, Fail> {
    let mut out = Vec::new();
    // (`/out-` relative to the current folder)
    let dest = o.out.as_ref().map(|p| wp.resolve_path(&p.display().to_string()));
    if let Some(p) = file {
        open(wp, p)?;
    }
    if let Some(m) = mac {
        play(wp, m, until)?;
        // (a macro that left the program: it ended there; what it made of
        // the document is saved as it is)
        close_subs(wp, &m.trim().to_uppercase())?;
    }
    if let Some(f) = &o.save_to {
        let Some(src) = file.map(Path::to_path_buf).or_else(|| wp.ed_ref().path.clone()) else {
            return Err((1, format!("/saveto{}: no document named on the command line", f.name)));
        };
        let to = target(&src, f, dest.as_deref());
        out.push(save(wp, f, &to, o.overwrite)?);
    }
    Ok(out)
}

/// The whole silent run; the exit code.  No window is made: `main` calls
/// this before the window would be.
pub fn run_silent(wp: &mut Wp, files: &[String], mac: Option<String>, o: &Opts) -> i32 {
    if let Some(l) = &o.log {
        LOG.with(|g| *g.borrow_mut() = Some(wp.resolve_path(&l.display().to_string())));
    }
    if let Some(b) = &o.bad {
        say(b, true);
        return 1;
    }
    if mac.is_none() && o.save_to.is_none() {
        say("/silent needs /m-NAME (a macro to play) or /saveto<format> (for example /savetodocx)", true);
        return 1;
    }
    if files.len() > 1 && o.out.as_ref().is_some_and(|p| !wp.resolve_path(&p.display().to_string()).is_dir()) && o.save_to.is_some() {
        say("/out- names one file, but several documents are given: name a folder that exists", true);
        return 1;
    }
    // (a run that never ends ends here: the program stops after the limit,
    // whatever it is doing; 5 seconds more for the last file being written)
    let limit = o.limit();
    let until = Instant::now() + limit;
    #[cfg(not(test))]
    let log = LOG.with(|g| g.borrow().clone());
    #[cfg(not(test))]
    std::thread::spawn(move || {
        std::thread::sleep(limit + Duration::from_secs(5));
        LOG.with(|g| *g.borrow_mut() = log);
        say(&format!("time limit of {} seconds reached: stopped", limit.as_secs()), true);
        std::process::exit(5);
    });
    let paths: Vec<PathBuf> = files.iter().map(|f| wp.resolve_path(f)).collect();
    WRITTEN.with(|w| *w.borrow_mut() = Some(Vec::new()));
    let list: Vec<Option<&Path>> = if paths.is_empty() { vec![None] } else { paths.iter().map(|p| Some(p.as_path())).collect() };
    let mut code = 0;
    for p in list {
        match one(wp, p, mac.as_deref(), o, until) {
            Ok(lines) => lines.iter().for_each(|l| say(l, false)),
            Err((c, m)) => {
                say(&m, true);
                code = c;
                // (the time is up: no more documents)
                if c == 5 {
                    break;
                }
            }
        }
        // (the next document in a fresh window, as if nothing had been open
        // and the program just started: also after a macro left it)
        wp.quit = false;
        wp.macro_vm = None;
        wp.mac6 = None;
        wp.screens.clear();
        let cur = wp.cur;
        wp.docs[cur] = wp.fresh_editor();
    }
    WRITTEN.with(|w| *w.borrow_mut() = None);
    code
}

// ------------------------------------------------ with the window open

thread_local! {
    /// `/saveto…` without `/silent`: waits for the start macro.
    static PENDING: std::cell::RefCell<Option<Opts>> = const { std::cell::RefCell::new(None) };
}

pub fn queue(o: Opts) {
    PENDING.with(|p| *p.borrow_mut() = Some(o));
}

/// `/saveto…` with the window: once the start macro is done and nothing
/// is asked, the document is written; what happened is on the status line
/// (and on the error output).  True when it acted.
pub fn when_free(wp: &mut Wp, start_macro_waiting: bool) -> bool {
    if start_macro_waiting || PENDING.with(|p| p.borrow().is_none()) || wp.has_screens() || running(wp) {
        return false;
    }
    let Some(o) = PENDING.with(|p| p.borrow_mut().take()) else { return false };
    if let Some(l) = &o.log {
        LOG.with(|g| *g.borrow_mut() = Some(wp.resolve_path(&l.display().to_string())));
    }
    if let Some(b) = &o.bad {
        say(b, true);
        wp.flash(&format!("ERROR: {b}"));
        return true;
    }
    let Some(f) = o.save_to else { return true };
    let Some(src) = wp.ed_ref().path.clone().filter(|p| p.is_file()) else {
        let m = format!("/saveto{}: no document was opened", f.name);
        say(&m, true);
        wp.flash(&format!("ERROR: {m}"));
        return true;
    };
    let dest = o.out.as_ref().map(|p| wp.resolve_path(&p.display().to_string()));
    let to = target(&src, &f, dest.as_deref());
    match save(wp, &f, &to, o.overwrite) {
        Ok(m) => {
            say(&m, false);
            wp.flash(&m);
        }
        Err((_, m)) => {
            say(&m, true);
            wp.flash(&format!("ERROR: {m}"));
        }
    }
    true
}
