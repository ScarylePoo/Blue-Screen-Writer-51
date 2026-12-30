#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! Blue Screen Writer 51 — a clean-room, native word processor with the
//! WordPerfect 5.1 for DOS editing experience.

mod agile;
mod datefmt51;
mod altkeys;
mod aids;
mod app;
mod bidi;
mod borders;
mod carry;
mod cjk;
mod bbar;
mod colors;
mod schemes;
mod colmove;
mod comments;
mod columns;
mod clipart;
mod clipboard;
mod doc;
mod docx;
mod docxpage;
mod docx_styles;
mod editor;
mod export;
mod extsearch;
mod equation;
mod eqpal;
mod eqedit;
mod gbox;
#[cfg(test)]
mod printtest_tests;
#[cfg(test)]
mod gbox_tests;
mod gboxdlg;
mod gboxui;
mod gfx;
mod gfxdocx;
mod gfxui;
mod ibox62;
mod dropcap62;
mod gline62;
mod border62;
mod boxopt62;
#[cfg(test)]
mod v1_tests;
#[cfg(test)]
mod u6_tests;
mod grammar;
mod raster;
mod wpg;
mod filelist;
mod quickfinder;
mod qfsearch;
mod qfindex;
mod qfbox;
mod summary62;
mod fileio;
mod fmt;
mod fmtdocx;
mod fmtlayout;
mod fmtbox62;
mod fmtmenu;
mod fmtpage;
mod fmt_abw;
mod fmt_amipro;
mod fmt_build;
mod fmt_html;
mod fmt_md;
mod fmt_msg;
mod fmt_pdf;
mod fmt_text;
mod fmt_word2;
mod fmt_wordstar;
mod fmt_wordxml;
mod fmt_works;
mod fmt_wp42;
mod fmt_wp6;
mod fmt_wp6w;
mod fmt_wpmac;
mod fmt_write;
mod fmt_xywrite;
mod fonts;
mod fontsetup;
mod formula;
mod grid;
mod history;
mod homenav;
mod hyph;
mod keys;
mod layout;
mod linedraw;
mod linefill;
mod linefill_io;
mod linefill_ui;
mod tbllook;
#[cfg(test)]
mod tbllook_tests;
#[cfg(test)]
mod linefill_tests;
mod links;
mod bookmarks;
mod blockextra;
mod search62;
mod search62_box;
mod srchval62;
mod srchmenu51;
mod screen62;
#[cfg(test)]
mod r211s1_tests;
#[cfg(test)]
mod search62_tests;
mod dirtree;
mod chargrid;
mod chars62;
mod charswap;
mod quickmenu;
mod dragblock;
mod gfxmouse;
mod mac6;
mod mac6_conv;
mod mac6_dec;
mod mac6_ids;
mod mac6_table;
#[cfg(test)]
mod mac6_tests;
mod mac6_ui;
mod mac6_vm;
mod mac6c;
mod mac6c_dlg;
mod mac6c_files;
mod mac6c_gfx;
mod mac6c_gfx2;
mod mac6c_layout;
mod mac6c_mark;
mod mac6c_more;
mod mac6c_table;
mod mac6c_vars;
mod macros;
mod marktext;
#[cfg(target_os = "macos")]
mod macprint;
mod math;
mod merge;
mod menubar;
mod move62;
mod menus;
mod mono;
mod movepend;
mod help;
mod help_ctx;
mod help_keys62;
mod help_text;
mod help_topics;
mod howdoi;
mod tutorial;
mod macroedit;
mod kbedit;
mod shell;
mod msdoc;
mod odt;
mod page;
mod outline;
mod ovrstk;
mod stylecodes;
#[cfg(test)]
mod ovrstk_tests;
mod coach;
mod compat;
mod pagemode;
mod pagex;
#[cfg_attr(target_os = "macos", allow(dead_code))]
mod pdfw;
mod password;
mod pcolor;
mod palette;
mod newversion;
mod notes;
mod dlg;
mod dlg_font;
#[cfg(test)]
mod dlg62_tests;
#[cfg(test)]
mod frames62_tests;
#[cfg(test)]
mod keys62_tests;
#[cfg(test)]
mod pgnum_tests;
#[cfg(test)]
mod parfmt_tests;
#[cfg(test)]
mod styles_box_tests;
#[cfg(test)]
mod barcode_tests;
#[cfg(test)]
mod dropcap_tests;
#[cfg(test)]
mod redline_tests;
#[cfg(test)]
mod counters_tests;
mod docinfo;
mod barcode;
mod batch;
mod counters;
mod envelope;
mod envbox62;
mod exit62;
mod labeldefs;
mod envx;
mod suppdict;
mod hyper62;
mod spellsetup;
mod extras;
mod recent;
mod open62;
mod fileprompt;
mod save62;
mod persinfo;
mod pagerender;
mod pict;
mod pict_tiff;
mod pictvec;
mod png;
mod print;
mod printx;
mod preview;
mod present;
mod render;
mod register;
mod reveal;
mod joined;
mod rowspace;
mod rtf;
mod screens;
mod settings;
mod sheet;
mod sheet_biff;
mod sheet_lotus;
mod sheetbook;
mod sort;
mod setup;
mod setup62;
mod spcodes62;
mod spell;
mod subedit;
mod stream;
mod styles;
mod styles_sys;
mod styles_ui;
mod sys;
mod tables;
mod templates;
mod tabset;
mod track;
mod chdir62;
mod datebox62;
mod outline62;
mod doclist;
mod revisions;
mod ui;
mod frames;
mod viewbars;
mod wp5;
mod wp5w;
mod wpchars;
mod wpk;
mod wpm;
mod wtools;
#[cfg(test)]
mod wtools_tests;
#[cfg(test)]
mod focus206_tests;
#[cfg(test)]
mod boxes207_tests;
#[cfg(test)]
mod pagenum207_tests;
#[cfg(test)]
mod review207_tests;
#[cfg(test)]
mod tiny207_tests;
#[cfg(test)]
mod tbl208_tests;
#[cfg(test)]
mod tbl209_tests;
#[cfg(test)]
mod boxes208_tests;
#[cfg(test)]
mod setup209_tests;
#[cfg(test)]
mod subswitch_tests;
#[cfg(test)]
mod fmtbox62_tests;
#[cfg(test)]
mod boxes209_tests;
#[cfg(test)]
mod notestate209_tests;
#[cfg(test)]
mod r210s1_tests;
#[cfg(test)]
mod r210u1_tests;
#[cfg(test)]
mod boxes210_tests;
#[cfg(test)]
mod kbd210_tests;
#[cfg(test)]
mod r210v2_tests;
#[cfg(test)]
mod r211k1_tests;
#[cfg(test)]
mod r211k2_tests;
#[cfg(test)]
mod w2_tests;
#[cfg(test)]
mod w1r210_tests;
#[cfg(test)]
mod x1r210_tests;
#[cfg(test)]
mod x3r210_tests;
#[cfg(test)]
mod x4r210_tests;
#[cfg(test)]
mod x5r210_tests;
#[cfg(test)]
mod x6r210_tests;
#[cfg(test)]
mod r211f1_tests;
#[cfg(test)]
mod r211s2_tests;
#[cfg(test)]
mod r211s3_tests;
#[cfg(test)]
mod r211n1_tests;
#[cfg(test)]
mod r211fc_tests;
#[cfg(test)]
mod r211fa_tests;
#[cfg(test)]
mod r211fd_tests;
#[cfg(test)]
mod r211fb_tests;
#[cfg(test)]
mod r211fe_tests;
#[cfg(test)]
mod r211ff_tests;
#[cfg(test)]
mod r211fg_tests;
#[cfg(test)]
mod r212h1_tests;
#[cfg(test)]
mod r212h2_tests;
#[cfg(test)]
mod r212h3_tests;
#[cfg(test)]
mod r212h4_tests;
#[cfg(test)]
mod r212fa_tests;
#[cfg(test)]
mod r212fb_tests;
#[cfg(test)]
mod r212fc_tests;
#[cfg(test)]
mod r212fd_tests;
#[cfg(test)]
mod r212fe_tests;
#[cfg(test)]
mod r212fg_tests;
#[cfg(test)]
mod r212h5_tests;
#[cfg(test)]
mod r213k1_tests;
#[cfg(test)]
mod r213k2_tests;
#[cfg(test)]
mod r213f1_tests;
#[cfg(test)]
mod r213f2_tests;
#[cfg(test)]
mod r213fa_tests;
#[cfg(test)]
mod r213fb_tests;
#[cfg(test)]
mod r213fc_tests;
#[cfg(test)]
mod r213fd_tests;
#[cfg(test)]
mod r213m_tests;
#[cfg(test)]
mod r213s1_tests;
#[cfg(test)]
mod r213s2_tests;
#[cfg(test)]
mod r213t1_tests;
#[cfg(test)]
mod r213t2_tests;
#[cfg(test)]
mod r214pf_tests;
#[cfg(test)]
mod r214cm_tests;
#[cfg(test)]
mod r214rv_tests;
#[cfg(test)]
mod r214tb_tests;
#[cfg(test)]
mod r214bx_tests;
#[cfg(test)]
mod r214st_tests;
#[cfg(test)]
mod r214xr_tests;
#[cfg(test)]
mod r214wd_tests;
#[cfg(test)]
mod r214ms_tests;
mod screenfont;
mod smallcaps;
mod startscreen;
mod winsize;

use keys::{Func, Input, K, KeyIn, Mods};
use std::path::PathBuf;
use ui::Wp;

/// Route one physical key press: keyboard layout → WP input → program.
pub fn dispatch_key(wp: &mut Wp, ki: KeyIn) {
    wp.last_key = Some(ki);
    if crate::kbedit::capture_key(wp, ki) {
        return;
    }
    // what the key does here: the keyboard's command, else the usual meaning
    let meaning = |wp: &Wp| match &wp.keyboard {
        Some(kb) => match kb.input(wp.alternate_keys, ki) {
            Some(Ok(i)) => Some(i),
            _ => None,
        },
        None if wp.alternate_keys => keys::alternate_map(ki),
        None => keys::default_map(ki),
    };
    // a macro of 6.x waiting in CHAR reads every key (also one the keyboard puts a macro or
    // a command on), by its number as the real 6.2 gives it; the Cancel key cancels the macro
    if mac6_vm::waits_for_char(wp) && !wpm::is_running(wp) {
        let (value, pressed) = match &wp.keyboard {
            Some(kb) => (kb.char_value(ki), kb.word(ki).filter(|_| kb.v6).map(|w| w as i16 as i64)),
            None => (wpk::original_value(ki), None),
        };
        let cancel = meaning(wp) == Some(Input::Func(Func::Cancel));
        if mac6_vm::give_char(wp, value, pressed.or(value), wpk::original_value(ki), cancel) {
            return;
        }
    }
    // a key of the keyboard whose action this program does not carry out says so on the
    // editing screen (also in a note or header) and in Help; in a box, a menu or a list,
    // and for a macro that waits for a key (PAUSE), it keeps its usual action there
    if let Some((note, help)) = wp.keyboard.as_ref().and_then(|kb| kb.notes.get(&ki).map(|n| (n.clone(), kb.no_action(ki)))) {
        let top = wp.screens.last().map(|s| s.kind());
        let macro_waits = wpm::is_running(wp) || mac6_vm::is_running(wp);
        // (Exit, Cancel and Help never lose their action, so no one is shut
        // in a note or a header: on the editing screen the note is shown and
        // the key does what it usually does)
        let usual = wp.keyboard.as_ref().and_then(|kb| kb.base(wp.alternate_keys, ki));
        let keeps = matches!(usual, Some(Input::Func(Func::Exit | Func::Cancel | Func::Esc | Func::Help)));
        match top {
            _ if macro_waits => {}
            Some(ui::ScreenKind::Help) => return wp.flash(&help.unwrap_or(note)),
            None | Some(ui::ScreenKind::SubEdit) if keeps => wp.flash(&note),
            None | Some(ui::ScreenKind::SubEdit) => return wp.flash(&note),
            _ => {}
        }
    }
    let input = if let Some(kb) = &wp.keyboard {
        match kb.action(ki) {
            Some(wpk::KeyAction::Input(i)) => Some(i.clone()),
            // a macro of 5.1 that runs takes the keys with their usual meaning (it reads them
            // itself); the Cancel key that would end a 6.x macro in PAUSE or WAIT ends it
            Some(wpk::KeyAction::Macro { .. } | wpk::KeyAction::Macro6 { .. }) if kb.v6 && wpm::is_running(wp) => kb.base(wp.alternate_keys, ki),
            Some(wpk::KeyAction::Macro { .. } | wpk::KeyAction::Macro6 { .. }) if kb.base(wp.alternate_keys, ki) == Some(Input::Func(Func::Cancel)) && mac6_vm::cancel_ends(wp) => Some(Input::Func(Func::Cancel)),
            Some(wpk::KeyAction::Macro { name, body }) => {
                let (name, body) = (name.clone(), body.clone());
                wpm::run_body(wp, &name, body);
                return;
            }
            Some(wpk::KeyAction::Macro6 { name, src }) => {
                let (name, src) = (name.clone(), src.clone());
                match src {
                    Ok(src) => {
                        if let Err(e) = mac6_vm::run_source(wp, &name, &src) {
                            let first = e.first().map(|e| format!(" (line {}: {})", e.line, e.msg)).unwrap_or_default();
                            wp.flash(&format!("ERROR: The macro {name} of the keyboard cannot be played{first}"));
                        }
                    }
                    Err(why) => wp.flash(&format!("ERROR: The macro {name} of the keyboard cannot be played: {why}")),
                }
                return;
            }
            None => kb.base(wp.alternate_keys, ki),
        }
    } else if wp.alternate_keys {
        keys::alternate_map(ki)
    } else {
        keys::default_map(ki)
    };
    let Some(input) = input else { return };
    // (Ctrl-V where a file name is asked for: the path copied elsewhere)
    let input = fileprompt::ctrl_v(wp, ki, input);
    if wpm::feed_key(wp, &input) || mac6_vm::feed_key(wp, &input) {
        return;
    }
    wp.input(input);
}

thread_local! {
    /// The macro of `/m-NAME`, until the questions of the start (a crash
    /// copy to recover, …) are answered: its keys must never answer them.
    /// (With it, how many crash copies had been recovered when it was given.)
    static START_MACRO: std::cell::RefCell<Option<(String, usize)>> = const { std::cell::RefCell::new(None) };
    /// Crash copies recovered into a document so far (`Wp::take_recovered`).
    static RECOVERED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A crash copy was put into a document (the start macro is then not
/// played: its keys could change or close it).
pub fn note_recovered() {
    RECOVERED.with(|r| r.set(r.get() + 1));
}

fn recovered() -> usize {
    RECOVERED.with(|r| r.get())
}

/// An ordinary start of the `window` shows the start screen, and the first
/// one asks about notices of new versions before anything is opened.  A
/// start macro is held back by neither: a start that names one has no start
/// screen, and the question comes at the next start without one.
fn begin(wp: &mut Wp, window: bool, file: Option<PathBuf>, recover: Option<PathBuf>, start_macro: Option<String>) {
    let greets = window && start_macro.is_none();
    if greets && newversion::must_ask(wp) {
        newversion::ask(wp, move |wp| open_at_start(wp, file, recover, start_macro));
    } else {
        open_at_start(wp, file, recover, start_macro);
    }
    if greets {
        startscreen::start(wp);
    }
}

/// What the start opens: the file of the command line, the recovery
/// copies, and then the start macro.
fn open_at_start(wp: &mut Wp, file: Option<PathBuf>, recover: Option<PathBuf>, start_macro: Option<String>) {
    if let Some(p) = file {
        if p.exists() {
            wp.retrieve(&p);
        } else {
            wp.ed().path = Some(p);
        }
    }

    // A window started for one recovery copy leaves the other copies to
    // the window that started it.
    let recovered_before = recovered();
    match &recover {
        Some(f) => wp.recover_file(f),
        None => wp.offer_recoveries(),
    }
    // (it starts once the questions above are answered: see `pump`)
    // (a window opened for a recovery copy gives that copy to no macro;
    // what the recovery said stays on the status line with it)
    match start_macro {
        Some(m) if recovered() > recovered_before => {
            let said = wp.message.clone();
            not_played(wp, &m, said);
        }
        m => queue_start_macro(wp, m),
    }
}

/// `/m-NAME`: play this macro as soon as the editing screen is free.
pub fn queue_start_macro(_wp: &Wp, name: Option<String>) {
    let now = recovered();
    START_MACRO.with(|m| *m.borrow_mut() = name.map(|n| (n, now)));
}

/// The start macro is left to the user; what the recovery said (`before`,
/// still on the status line) stays in front of it.
fn not_played(wp: &mut Wp, name: &str, before: Option<String>) {
    let name = name.trim().to_uppercase();
    match before.filter(|b| !b.is_empty()) {
        Some(b) => wp.flash(&format!("{b}; start macro {name} not played (Alt-F10 plays it)")),
        None => wp.flash(&format!("Start macro {name} not played: a document was recovered (Alt-F10 plays it)")),
    }
}

/// Start the macro of `/m-NAME` once no question, menu or box is on the
/// screen and no other macro plays.  A document recovered after a crash
/// is not given to it (its keys could change or close it): the macro is
/// then left for the user to play.
fn start_macro_when_free(wp: &mut Wp) -> bool {
    if START_MACRO.with(|m| m.borrow().is_none()) || wp.has_screens() || wpm::is_running(wp) || mac6_vm::is_running(wp) {
        return false;
    }
    let Some((name, before)) = START_MACRO.with(|m| m.borrow_mut().take()) else { return false };
    // (a crash copy recovered since, by an answer to the questions: never
    // a document merely changed, by a key typed ahead or another macro)
    if recovered() > before {
        not_played(wp, &name, None);
        return true;
    }
    macros::run_typed(wp, &name);
    true
}

/// Let a running macro make progress.  Returns true if anything happened.
pub fn pump(wp: &mut Wp) -> bool {
    // (the start screen first: no macro plays unseen behind it)
    if startscreen::showing() {
        return false;
    }
    // (the question of the first start is answered: the file of the
    // command line, the recovery copies, the start macro)
    let mut any = newversion::go_on(wp);
    any |= wp.repeat_on();
    any |= start_macro_when_free(wp);
    // (`/saveto…` with the window: after the start macro)
    if batch::when_free(wp, START_MACRO.with(|m| m.borrow().is_some())) {
        any = true;
    }
    for _ in 0..20_000 {
        if !wpm::step(wp) && !mac6_vm::step(wp) {
            break;
        }
        any = true;
        // (a macro that left the program: nothing more of it)
        if wp.quit {
            break;
        }
    }
    // an index being generated (QuickFinder) goes on between the keys
    if quickfinder::step(wp) {
        any = true;
    }
    // a grammar check waiting for LanguageTool
    if grammar::step(wp) {
        any = true;
    }
    any
}

pub fn ui_close_request(wp: &mut Wp) {
    wp.input(Input::Func(Func::CloseWindow));
}

pub fn window_title(wp: &Wp) -> String {
    let name = wp.ed_ref().path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
    match name {
        Some(n) => format!("{n} — Blue Screen Writer 51"),
        None => "Blue Screen Writer 51".into(),
    }
}

/// Parse a test script: "text" in quotes, {Key} names like {F6},
/// {Shift-F8}, {Alt-F4}, {Ctrl-Home}, {Enter}, {Left}…
enum Act {
    Key(KeyIn),
    Mouse(ui::MouseKind, usize, usize),
}

/// The keys of a test script (its mouse actions left out).
#[cfg(test)]
pub(crate) fn script_keys(s: &str) -> Vec<KeyIn> {
    parse_script(s).into_iter().filter_map(|a| if let Act::Key(k) = a { Some(k) } else { None }).collect()
}

fn parse_script(s: &str) -> Vec<Act> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                for c in chars.by_ref() {
                    if c == '"' {
                        break;
                    }
                    out.push(Act::Key(KeyIn { k: K::Char(c), m: Mods::default() }));
                }
            }
            '{' => {
                let mut name = String::new();
                for c in chars.by_ref() {
                    if c == '}' {
                        break;
                    }
                    name.push(c);
                }
                // mouse: {Click c,r} {DClick c,r} {TClick c,r} {QClick c,r} {Drag c,r} {Up c,r} {Right c,r} {Wheel n}
                let mouse = |kw: &str| -> Option<(usize, usize)> {
                    let r = name.strip_prefix(kw)?.trim();
                    let (a, b) = r.split_once(',')?;
                    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
                };
                if let Some(n) = name.strip_prefix("Wheel ").and_then(|n| n.trim().parse::<i32>().ok()) {
                    out.push(Act::Mouse(ui::MouseKind::Wheel(n), 0, 0));
                    continue;
                }
                let kinds = [
                    ("Click ", ui::MouseKind::Down),
                    ("DClick ", ui::MouseKind::Double),
                    ("Drag ", ui::MouseKind::Drag),
                    ("Up ", ui::MouseKind::Up),
                    ("TClick ", ui::MouseKind::Triple),
                    ("QClick ", ui::MouseKind::Quad),
                    ("Right ", ui::MouseKind::Right),
                ];
                if let Some((k, (c, r))) = kinds.iter().find_map(|(kw, k)| mouse(kw).map(|p| (*k, p))) {
                    out.push(Act::Mouse(k, c, r));
                    continue;
                }
                let mut m = Mods::default();
                let mut rest = name.as_str();
                loop {
                    if let Some(r) = rest.strip_prefix("Shift-") {
                        m.shift = true;
                        rest = r;
                    } else if let Some(r) = rest.strip_prefix("Ctrl-") {
                        m.ctrl = true;
                        rest = r;
                    } else if let Some(r) = rest.strip_prefix("Alt-") {
                        m.alt = true;
                        rest = r;
                    } else {
                        break;
                    }
                }
                let k = match rest {
                    "Left" => K::Left,
                    "Right" => K::Right,
                    "Up" => K::Up,
                    "Down" => K::Down,
                    "Home" => K::Home,
                    "End" => K::End,
                    "PgUp" => K::PgUp,
                    "PgDn" => K::PgDn,
                    "Ins" => K::Ins,
                    "Del" => K::Del,
                    "Bksp" | "Backspace" => K::Backspace,
                    "Enter" => K::Enter,
                    "Tab" => K::Tab,
                    "Esc" => K::Esc,
                    "Space" => K::Char(' '),
                    f if f.starts_with('F') && f[1..].parse::<u8>().is_ok() => K::F(f[1..].parse().unwrap()),
                    c if c.chars().count() == 1 => K::Char(c.chars().next().unwrap()),
                    _ => continue,
                };
                out.push(Act::Key(KeyIn { k, m }));
            }
            _ => {}
        }
    }
    out
}

/// `/m-NAME` (as in 5.1 and 6.2): the macro to play when the program has
/// started.  A NAME with a folder in it is no macro name: such an
/// argument (`/m-dir/doc.txt`) is a file to open.
fn macro_switch(a: &str) -> Option<String> {
    // (`--m-NAME` too, as the switches of a run without a window are written there)
    let rest = match a.strip_prefix("--") {
        Some(r) => r,
        None => a.strip_prefix('/')?,
    };
    let name = rest.get(..2).filter(|p| p.eq_ignore_ascii_case("m-")).map(|_| &rest[2..])?;
    (!name.trim().is_empty() && !name.contains(['/', '\\'])).then(|| name.to_string())
}

/// The start-up switches kept in `startup.txt`: one or more per line, a
/// line starting with `#` is a remark; a switch may be put in quotation
/// marks, or have them around a part, for a name with spaces
/// (`/m-"MY MACRO"` or `"/m-MY MACRO"`).  Only the switches of the screen,
/// the interface and the start macro are taken.
fn startup_switches(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    for l in t.lines().filter(|l| !l.trim_start().starts_with('#')) {
        let (mut cur, mut quoted, mut any) = (String::new(), false, false);
        for c in l.chars().chain([' ']) {
            match c {
                '"' => (quoted, any) = (!quoted, true),
                c if c.is_whitespace() && !quoted => {
                    if any || !cur.is_empty() {
                        out.push(std::mem::take(&mut cur));
                    }
                    any = false;
                }
                c => cur.push(c),
            }
        }
        // (a quotation mark left open ends with the line)
        if !cur.trim_end().is_empty() {
            out.push(cur.trim_end().to_string());
        }
    }
    out.retain(|s| {
        let l = s.to_ascii_lowercase();
        l.starts_with("/ss=") || s.starts_with("--ss=") || s.starts_with("--like=") || macro_switch(s).is_some()
    });
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--register") {
        let exe = std::env::current_exe().unwrap_or_default();
        match register::register(&exe) {
            Ok(()) => println!("registered"),
            Err(e) => println!("error: {e}"),
        }
        return;
    }
    // --icon-png FILE [SIZE [NUMBER]]: write the program icon as a PNG
    // (NUMBER 62: the icon for a copy that starts like 6.2)
    if let Some(k) = args.iter().position(|a| a == "--icon-png") {
        let size: u32 = args.get(k + 2).and_then(|s| s.parse().ok()).unwrap_or(1024);
        let file = args.get(k + 1).cloned().unwrap_or_else(|| "icon.png".into());
        let label = args.get(k + 3).map(String::as_str).filter(|l| (1..=3).contains(&l.chars().count())).unwrap_or("51");
        let png = register::rgba_png(&register::icon_rgba_label(size, label), size);
        match std::fs::write(&file, png) {
            Ok(()) => println!("{file}"),
            Err(e) => println!("error: {e}"),
        }
        return;
    }
    if args.iter().any(|a| a == "--unregister") {
        register::unregister();
        println!("unregistered");
        return;
    }
    if let Some(k) = args.iter().position(|a| a == "--config") {
        if let Some(d) = args.get(k + 1) {
            let _ = settings::CONFIG_OVERRIDE.set(PathBuf::from(d));
        }
    }
    let mut settings = settings::Settings::load();
    // a copy of the program named …62 starts like 6.2 (a --like switch, below, wins)
    if let Some(on) = std::env::current_exe().ok().and_then(|p| compat::like_of_name(&p)) {
        compat::start_session(&mut settings, on);
    }
    let mut wp = Wp::new(80, settings.rows.max(25));
    settings.apply(&mut wp);

    let mut script: Option<String> = None;
    let mut dump: Option<PathBuf> = None;
    let mut png_out: Option<PathBuf> = None;
    let mut recover: Option<PathBuf> = None;
    let mut start_macro: Option<String> = None;
    let mut files = Vec::new();
    // /silent, /saveto<format>, /out-, /overwrite, /timeout-, /log- (`batch`)
    let mut bopts = batch::Opts::default();
    // Start-up switches can also be kept in the file `startup.txt` in the
    // settings folder (one or more per line, e.g. `/ss=43,80`): useful
    // where a program can't easily be started with switches (macOS).
    let mut args = args;
    if let Ok(t) = std::fs::read_to_string(settings::config_dir().join("startup.txt")) {
        args.splice(0..0, startup_switches(&t));
    }
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--script" => script = it.next().map(|p| std::fs::read_to_string(p).unwrap_or_default()),
            "--keys" => script = it.next(),
            "--dump" => dump = it.next().map(PathBuf::from),
            "--png" => png_out = it.next().map(PathBuf::from),
            "--config" => {
                it.next();
            }
            "--recover" => recover = it.next().map(PathBuf::from),
            // --like 51 | --like 62 (or --like=62): this session works like
            // WordPerfect 5.1 or 6.2 throughout; the settings file is not changed
            s if s == "--like" || s.starts_with("--like=") => {
                let v = if s == "--like" { it.next().unwrap_or_default() } else { s.to_string() };
                if let Some(on) = compat::like_of_switch(&v) {
                    let mut st = wp.settings.clone();
                    compat::start_session(&mut st, on);
                    st.apply(&mut wp);
                }
            }
            // /ss=rows,columns (as in 5.1): a fixed text screen of that size
            s if s.to_ascii_lowercase().starts_with("/ss=") || s.to_ascii_lowercase().starts_with("--ss=") => {
                let v = &s[s.find('=').unwrap() + 1..];
                let mut n = v.split(',').map(|x| x.trim().parse::<usize>().ok());
                if let Some(Some(rows)) = n.next() {
                    let cols = n.next().flatten().unwrap_or(80);
                    let (rows, cols) = (rows.clamp(25, 200), cols.clamp(80, 400));
                    wp.screen_size = Some((rows, cols));
                    wp.resize(cols, rows);
                }
            }
            // /m-name (as in 5.1 and 6.2): play this macro when the program has started
            // (the last one given counts: one on the command line wins over startup.txt)
            s if macro_switch(s).is_some() => start_macro = macro_switch(s),
            s if batch::take(s, &mut bopts) => {}
            _ => files.push(a),
        }
    }
    // A run without a window (a batch file): it ends here, before any
    // window, question or recovery is made.
    // (the names of the command line: relative to the folder the program
    // was started in; with the window only, a name not there is taken from
    // the Documents folder of Location of Files, as 2.0.10 did)
    let base = std::env::current_dir().unwrap_or_default();
    batch::start_paths(&mut wp, &base, &mut files, &mut bopts);
    if bopts.silent {
        batch::SILENT.store(true, std::sync::atomic::Ordering::Relaxed);
        links::HEADLESS.store(true, std::sync::atomic::Ordering::Relaxed);
        fileio::ORIGINAL_BACKUP.store(false, std::sync::atomic::Ordering::Relaxed);
        let code = batch::run_silent(&mut wp, &files, start_macro, &bopts);
        std::process::exit(code);
    }
    // (an ordinary start of the window: no conversion, no window opened for
    // a recovery copy)
    let window = !bopts.any() && recover.is_none() && script.is_none() && dump.is_none() && png_out.is_none();
    if bopts.any() {
        batch::queue(bopts);
    }
    begin(&mut wp, window, files.first().map(PathBuf::from), recover, start_macro);

    if let Some(s) = script {
        // Headless mode for automated testing.
        links::HEADLESS.store(true, std::sync::atomic::Ordering::Relaxed);
        // the start macro first, as in the window (also with no keys at all)
        pump(&mut wp);
        wp.after_edit();
        for a in parse_script(&s) {
            // mouse hits need a drawn screen
            let mut g = grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            match a {
                Act::Key(k) => dispatch_key(&mut wp, k),
                Act::Mouse(kind, c, r) => {
                    // Page Mode: a click needs the pages where the picture has them
                    pagemode::prime(&wp, &g, 1040, 650);
                    wp.mouse(kind, c, r)
                }
            }
            pump(&mut wp);
            wp.after_edit();
        }
        // like the window: CJK lines get the columns they need
        let wide = wp.ed_ref().layout.wide_cols;
        if wide > 80 && wp.cols == 80 {
            let rows = wp.rows;
            wp.resize((wide + 2).min(130) as usize, rows);
            wp.after_edit();
        }
        let mut g = grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        if let Some(d) = dump {
            let mut s = String::new();
            for r in 0..g.rows {
                let line: String = (0..g.cols).map(|c| g.get(c, r).unwrap().ch).filter(|&ch| ch != '\0').collect();
                s.push_str(line.trim_end());
                s.push('\n');
            }
            if let Some((c, r)) = g.cursor {
                s.push_str(&format!("-- cursor col {c} row {r}\n"));
            }
            let e = wp.ed_ref();
            s.push_str("-- codes: ");
            s.push_str(&ui::els_to_prompt(&e.doc.els));
            s.push('\n');
            let _ = std::fs::write(d, s);
        }
        if let Some(p) = png_out {
            let (w, h) = (1040usize, 650usize);
            let mut r = render::Renderer::new();
            let _ = r.set_font(&wp.settings.screen_font);
            r.margin = render::margin_px(wp.settings.window_margin, h as f32 / g.rows as f32);
            r.fit(w, h, g.cols, g.rows);
            r.palette = wp.palette();
            r.mono = mono::on(&wp);
            let mut buf = vec![0u32; w * h];
            r.render(&g, &mut buf, w, h, true, wp.theme.screen_bg);
            if !wp.draw_pixels(&mut buf, w, h, r.cell_h) {
                pagemode::paint(&wp, &g, &mut buf, w, h, (r.off_x, r.off_y, r.cell_w, r.cell_h), true);
            }
            let _ = std::fs::write(p, png::encode(&buf, w, h));
        }
        history::shutdown();
        return;
    }
    if window {
        newversion::start(&wp);
    }
    app::run(wp);
    newversion::shutdown();
    grammar::shutdown();
    history::shutdown();
}
