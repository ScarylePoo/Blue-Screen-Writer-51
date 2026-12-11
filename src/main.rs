#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! Blue Screen Writer 51 — a clean-room, native word processor with the
//! WordPerfect 5.1 for DOS editing experience.

mod agile;
mod aids;
mod app;
mod bidi;
mod borders;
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
#[cfg(test)]
mod search62_tests;
mod dirtree;
mod chargrid;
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
mod counters;
mod envelope;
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
    if wpm::feed_key(wp, &input) || mac6_vm::feed_key(wp, &input) {
        return;
    }
    wp.input(input);
}

/// Let a running macro make progress.  Returns true if anything happened.
pub fn pump(wp: &mut Wp) -> bool {
    let mut any = false;
    for _ in 0..20_000 {
        if !wpm::step(wp) && !mac6_vm::step(wp) {
            break;
        }
        any = true;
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
    let mut files = Vec::new();
    // Start-up switches can also be kept in the file `startup.txt` in the
    // settings folder (one or more per line, e.g. `/ss=43,80`): useful
    // where a program can't easily be started with switches (macOS).
    let mut args = args;
    if let Ok(t) = std::fs::read_to_string(settings::config_dir().join("startup.txt")) {
        let extra: Vec<String> = t.lines().filter(|l| !l.trim_start().starts_with('#')).flat_map(|l| l.split_whitespace()).filter(|s| s.to_ascii_lowercase().starts_with("/ss=") || s.starts_with("--ss=") || s.starts_with("--like=")).map(String::from).collect();
        args.splice(0..0, extra);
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
            _ => files.push(a),
        }
    }
    if let Some(f) = files.first() {
        let p = wp.resolve_path(f);
        if p.exists() {
            wp.retrieve(&p);
        } else {
            wp.ed().path = Some(p);
        }
    }

    // A window started for one recovery copy leaves the other copies to
    // the window that started it.
    match &recover {
        Some(f) => wp.recover_file(f),
        None => wp.offer_recoveries(),
    }

    if let Some(s) = script {
        // Headless mode for automated testing.
        links::HEADLESS.store(true, std::sync::atomic::Ordering::Relaxed);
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
    app::run(wp);
    grammar::shutdown();
    history::shutdown();
}
