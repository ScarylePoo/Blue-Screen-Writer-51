//! Help topics besides the pages of the keys: What's New, Glossary,
//! Keystrokes, Error Messages, Macros and System Information.  Their lines
//! are made when they are shown: Keystrokes from the key tables in use,
//! Macros from the command table of the macro language.

use crate::help_text::{ERRORS, GLOSSARY, WHATS_NEW};
use crate::keys::{Func, Input, K, KeyIn, Mods};
use crate::ui::Wp;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    WhatsNew,
    Glossary,
    Keystrokes,
    Errors,
    Macros,
    SysInfo,
}

impl Topic {
    pub const ALL: [Topic; 6] = [Topic::WhatsNew, Topic::Glossary, Topic::Keystrokes, Topic::Errors, Topic::Macros, Topic::SysInfo];

    pub fn name(self) -> &'static str {
        match self {
            Topic::WhatsNew => "What's New",
            Topic::Glossary => "Glossary",
            Topic::Keystrokes => "Keystrokes",
            Topic::Errors => "Error Messages",
            Topic::Macros => "Macros",
            Topic::SysInfo => "System Information",
        }
    }

    pub fn what(self) -> &'static str {
        match self {
            Topic::WhatsNew => "What version 2 of the program added",
            Topic::Glossary => "The words of the program and what they mean",
            Topic::Keystrokes => "Every key of your keyboard and what it does",
            Topic::Errors => "The error messages, their cause and what to do",
            Topic::Macros => "What the macro language understands",
            Topic::SysInfo => "The program, your system and the settings in use",
        }
    }

    /// The lines of the topic (at most `WIDTH` characters each).
    pub fn lines(self, wp: &Wp) -> Vec<String> {
        match self {
            Topic::WhatsNew => WHATS_NEW.iter().map(|s| s.to_string()).collect(),
            Topic::Glossary => entries(GLOSSARY),
            Topic::Errors => {
                let mut v = vec!["The message comes first, then what it means and what to do.".to_string(), String::new()];
                v.extend(entries(ERRORS));
                v
            }
            Topic::Keystrokes => keystrokes(wp),
            Topic::Macros => macros(),
            Topic::SysInfo => sysinfo(wp),
        }
    }

    /// Topics where letters and Name Search find a heading.
    pub fn searchable(self) -> bool {
        matches!(self, Topic::Glossary | Topic::Errors | Topic::Keystrokes)
    }
}

pub const WIDTH: usize = 72;

/// `text` broken into lines of `w` characters at most.
pub fn wrap(text: &str, w: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > w {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// A heading on a line of its own, its text indented under it.
fn entries(list: &[(&str, &str)]) -> Vec<String> {
    let mut v = Vec::new();
    for (head, text) in list {
        v.push(head.to_string());
        v.extend(wrap(text, WIDTH - 4).into_iter().map(|l| format!("    {l}")));
    }
    v
}

/// The first line that starts with `s` (headings before indented lines).
pub fn find(lines: &[String], s: &str) -> Option<usize> {
    let low = s.to_lowercase();
    if low.is_empty() {
        return None;
    }
    let hit = |l: &String| l.trim_start().to_lowercase().starts_with(&low);
    lines.iter().position(|l| !l.starts_with(' ') && hit(l)).or_else(|| lines.iter().position(hit))
}

// ================================================================ keystrokes

/// What a key does on the keyboard in use (as `main::dispatch_key` reads it).
pub fn resolve(wp: &Wp, k: KeyIn) -> Option<String> {
    let input = match &wp.keyboard {
        Some(kb) => match kb.map.get(&k) {
            Some(crate::wpk::KeyAction::Input(i)) => Some(i.clone()),
            Some(crate::wpk::KeyAction::Macro { name, .. } | crate::wpk::KeyAction::Macro6 { name, .. }) => return Some(format!("Runs the macro {name} of the keyboard")),
            // (pressed on the editing screen it only says so)
            None if kb.notes.contains_key(&k) => return Some("No action: the keyboard gives it none".into()),
            None => kb.base(wp.alternate_keys, k),
        },
        None if wp.alternate_keys => crate::keys::alternate_map(k),
        None => crate::keys::default_map(k),
    };
    input.and_then(|i| input_name(&i))
}

fn input_name(i: &Input) -> Option<String> {
    match i {
        Input::Char(c) => Some(format!("Types {c}")),
        Input::Func(f) => func_name(*f),
    }
}

/// The Ctrl-letter keys: letter, what it does the 5.1 way, the 6.2 way
/// (Setup, Work Like, Ctrl-Letter Keys); empty: nothing.
pub const CTRL: &[(char, &str, &str)] = &[
    ('A', "", "Compose a special character"),
    ('B', "The page number (^B)", "Bold"),
    ('C', "", "Copy the Block"),
    ('F', "Go to the QuickMark", "Go to the QuickMark"),
    ('I', "", "Italics"),
    ('N', "", "Normal: the attributes end"),
    ('O', "Outline Edit", "Outline Edit"),
    ('P', "", "Insert the page number"),
    ('Q', "Set the QuickMark", "Set the QuickMark"),
    ('R', "", "Repeat (the Repeat Value)"),
    ('T', "", "Outline item or body text"),
    ('U', "", "Underline"),
    ('V', "", "Paste"),
    ('W', "", "Compose a special character"),
    ('X', "", "Cut the Block"),
    ('Y', "Redo", "The next document in use"),
    ('Z', "Undo", "Undo"),
];

fn ctrl_name(c: char) -> Option<String> {
    let like62 = crate::compat::is62("shortcuts");
    CTRL.iter().find(|e| e.0 == c).map(|e| if like62 { e.2 } else { e.1 }).filter(|s| !s.is_empty()).map(String::from)
}

fn func_name(f: Func) -> Option<String> {
    use crate::clipboard::{CLIP_COPY, CLIP_CUT, CLIP_PASTE};
    use crate::keys::SEL_KEYS;
    Some(match f {
        Func::SearchFwd => "->Search".into(),
        Func::SearchBack => "<-Search".into(),
        Func::Indent => "->Indent".into(),
        Func::DblIndent => "->Indent<-".into(),
        Func::Cancel => "Cancel (Undelete)".into(),
        Func::Esc => "Repeat".into(),
        Func::HardPage => "Hard Page".into(),
        Func::MarRel => "Margin Release".into(),
        Func::GoTo => "Go To".into(),
        Func::ItemLeft | Func::ItemRight | Func::ItemUp | Func::ItemDown => "Next cell in a table".into(),
        Func::CtrlLetter(c) => return ctrl_name(c),
        Func::AltLetter(c) => format!("Runs the macro ALT{c}, if there is one"),
        Func::Other(CLIP_PASTE) => "Paste from the clipboard".into(),
        Func::Other(CLIP_COPY) => "Copy the Block to the clipboard".into(),
        Func::Other(CLIP_CUT) => "Cut the Block to the clipboard".into(),
        Func::Other(c) if (SEL_KEYS..SEL_KEYS + 9).contains(&c) => "Block while moving".into(),
        Func::Other(_) => return None,
        f => f.macro_name().trim_matches(|c| c == '{' || c == '}').to_string(),
    })
}

fn key(k: K, shift: bool, ctrl: bool, alt: bool) -> KeyIn {
    KeyIn { k, m: Mods { shift, ctrl, alt } }
}

/// The function keys and their modifiers, in the order of the template.
pub fn fkeys() -> Vec<KeyIn> {
    (1..=12).flat_map(|n| [(false, false, false), (true, false, false), (false, true, false), (false, false, true)].map(|(s, c, a)| key(K::F(n), s, c, a))).collect()
}

fn keystrokes(wp: &Wp) -> Vec<String> {
    let kb = match &wp.keyboard {
        Some(k) => format!("the keyboard layout {}", k.name),
        None if wp.alternate_keys => "the alternate keyboard (F1 Help, Esc Cancel)".into(),
        None => "the original keyboard (F1 Cancel, F3 Help)".into(),
    };
    let mut v = vec![format!("The keys as they are now, on {kb}."), String::new(), "Function keys".to_string()];
    let line = |k: &KeyIn, what: String| format!("  {:<16}{what}", crate::wpk::key_label(k));
    for k in fkeys() {
        if let Some(w) = resolve(wp, k) {
            v.push(line(&k, w));
        }
    }
    v.push(String::new());
    v.push("Other keys".into());
    let others = [
        key(K::Esc, false, false, false),
        key(K::Enter, false, false, false),
        key(K::Enter, false, true, false),
        key(K::Tab, false, false, false),
        key(K::Tab, true, false, false),
        key(K::Backspace, false, false, false),
        key(K::Backspace, false, true, false),
        key(K::Del, false, false, false),
        key(K::End, false, true, false),
        key(K::PgDn, false, true, false),
        key(K::Ins, false, false, false),
        key(K::Ins, true, false, false),
        key(K::Ins, false, true, false),
        key(K::Del, true, false, false),
        key(K::Home, false, false, false),
        key(K::Home, false, true, false),
        key(K::PgUp, false, true, false),
        key(K::Left, false, true, false),
        key(K::Right, false, true, false),
        key(K::Up, false, true, false),
        key(K::Down, false, true, false),
        key(K::Left, true, false, false),
        key(K::PadPlus, false, false, false),
        key(K::PadMinus, false, false, false),
        key(K::Left, false, false, true),
        key(K::Char('='), false, false, true),
    ];
    for k in others {
        if let Some(w) = resolve(wp, k) {
            v.push(line(&k, w));
        }
    }
    v.push(String::new());
    v.push("Ctrl-letter keys".into());
    for c in 'A'..='Z' {
        let k = key(K::Char(c.to_ascii_lowercase()), false, true, false);
        if let Some(w) = resolve(wp, k) {
            v.push(line(&k, w));
        }
    }
    v.push("  While a coach runs, Ctrl-S, Ctrl-N, Ctrl-E and Ctrl-W belong to it.".into());
    v.push(String::new());
    let alt = (b'A'..=b'Z').filter(|c| resolve(wp, key(K::Char(*c as char), false, false, true)).is_some_and(|w| w.starts_with("Runs the macro ALT"))).count();
    if alt > 0 {
        v.push(format!("  Alt and a letter ({alt} letters) runs the macro ALTx.WPM of that letter."));
    }
    v
}

// ================================================================== macros

fn macros() -> Vec<String> {
    let all = crate::mac6_table::CMDS;
    let (n, product, done, vars, vdone) = crate::mac6c::coverage();
    let (_, noop, _) = crate::mac6c::coverage_groups();
    let mut v = vec![
        "Two kinds of macros play here.".to_string(),
        "    Keystroke macros of 5.1 (.WPM): Ctrl-F10 records, Alt-F10 plays,".into(),
        "    Home, Ctrl-F10 edits.  Every key and the 5.1 programming".into(),
        "    commands ({IF}, {ASSIGN}, {CHAR} and the rest) work.".into(),
        "    Command macros of 6.x (.WPM): text in a document, played with".into(),
        "    Alt-F10 like the others.  Setup, Work Like, Macros Recorded as".into(),
        "    chooses what Ctrl-F10 records.".into(),
        String::new(),
        format!("The command language knows {n} commands.  Of the {product} that work"),
        format!("in the document, {done} are carried out here ({noop} of them are"),
        "accepted and change nothing: the sound card, printer drivers, screen".into(),
        format!("drivers and the like); of {vars} system variables, {vdone}.  A command"),
        "that is not carried out stops the macro with a message.".into(),
        String::new(),
        "Programming commands".into(),
    ];
    let mut prog: Vec<&str> = all.iter().filter(|c| !c.name.chars().any(|ch| ch.is_lowercase())).map(|c| c.name).collect();
    prog.sort_unstable();
    prog.dedup();
    v.extend(wrap(&prog.join(" "), WIDTH - 4).into_iter().map(|l| format!("    {l}")));
    v.push(String::new());
    v.push("Product commands that work here".into());
    let mut ok: Vec<&str> = all.iter().filter(|c| c.name.chars().any(|ch| ch.is_lowercase()) && crate::mac6c::has(c.name)).map(|c| c.name).collect();
    ok.sort_unstable_by_key(|s| s.to_lowercase());
    ok.dedup();
    let mut letter = ' ';
    for name in ok {
        let first = name.chars().next().unwrap_or(' ').to_ascii_uppercase();
        if first != letter {
            letter = first;
            v.push(format!("  {letter}"));
        }
        match v.last_mut() {
            Some(l) if l.starts_with("    ") && l.chars().count() + 1 + name.len() <= WIDTH => {
                l.push(' ');
                l.push_str(name);
            }
            _ => v.push(format!("    {name}")),
        }
    }
    v
}

// ======================================================= system information

/// The window in pixels and the size of a cell, when a window is shown.
static WINDOW: Mutex<Option<(usize, usize, usize, usize)>> = Mutex::new(None);

/// The window was drawn (app.rs).
pub fn set_window(w: usize, h: usize, cell_w: usize, cell_h: usize) {
    if let Ok(mut g) = WINDOW.lock() {
        *g = Some((w, h, cell_w, cell_h));
    }
}

/// The height of a cell in pixels as last drawn (None: no window yet).
pub fn cell_height() -> Option<usize> {
    WINDOW.lock().ok().and_then(|g| g.map(|w| w.3)).filter(|&h| h > 0)
}

fn sysinfo(wp: &Wp) -> Vec<String> {
    let s = &wp.settings;
    let mut v = Vec::new();
    let mut put = |k: &str, val: String| {
        let mut first = true;
        for l in wrap(&val, WIDTH - 24) {
            v.push(format!("{:<24}{l}", if first { k } else { "" }));
            first = false;
        }
        if first {
            v.push(k.to_string());
        }
    };
    put("Program", format!("Blue Screen Writer 51, version {}", env!("CARGO_PKG_VERSION")));
    if let Some(n) = crate::newversion::known(wp) {
        put("", n);
    }
    put("Operating system", format!("{} ({}, {})", os_name(), std::env::consts::ARCH, std::env::consts::FAMILY));
    put("Settings folder", crate::settings::config_dir().display().to_string());
    let px = WINDOW.lock().ok().and_then(|g| *g);
    put("Screen", match px {
        Some((w, h, cw, ch)) => format!("{} x {} cells; window {w} x {h} pixels, one cell {cw} x {ch}", wp.cols, wp.rows),
        None => format!("{} x {} cells (no window)", wp.cols, wp.rows),
    });
    put("Interface", if crate::dlg::on() { "6.2 dialog boxes".into() } else if crate::dlg::extras() { "5.1 menus, with the extras of 6".into() } else { "5.1 menus, extras hidden".into() });
    put("Keyboard", match &wp.keyboard {
        Some(k) => format!("layout {}", k.name),
        None if wp.alternate_keys => "alternate (F1 Help, Esc Cancel, F3 Repeat)".into(),
        None => "original (F1 Cancel, F3 Help, Esc Repeat)".into(),
    });
    put("Ctrl-letter keys", if crate::compat::is62("shortcuts") { "those of 6.2".into() } else { "those of 5.1".into() });
    put("Work like", crate::compat::summary(s).into());
    put("Printer", if s.printer.is_empty() { "the default printer of your system".into() } else { s.printer.clone() });
    put("Documents open", (0..wp.docs.len()).filter(|&k| wp.doc_in_use(k)).count().max(1).to_string());
    let cwd = std::env::current_dir().unwrap_or_default();
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    for d in crate::spell::dict_dirs() {
        let d = if d.is_relative() { cwd.join(d) } else { d };
        let same = |e: &std::path::PathBuf| std::fs::canonicalize(e).ok().is_some_and(|c| std::fs::canonicalize(&d).ok() == Some(c));
        if !dirs.iter().any(same) {
            dirs.push(d);
        }
    }
    if dirs.is_empty() {
        put("Dictionaries", "no dictionary folder found".into());
    }
    for (k, d) in dirs.iter().enumerate() {
        put(if k == 0 { "Dictionary folders" } else { "" }, d.display().to_string());
    }
    put("Language", crate::spell::lang_info(&crate::spell::default_lang(wp)).name.into());
    v
}

fn os_name() -> &'static str {
    match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        o => o,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src_files() -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut all = String::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("help_text.rs") {
                all.push_str(&String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_default()));
            }
        }
        all
    }

    #[test]
    fn every_listed_error_message_is_one_the_program_shows() {
        let src = src_files();
        for (m, why) in ERRORS {
            let t = crate::help_text::error_text(m);
            assert!(t.len() > 10 && src.contains(&t), "\"{t}\" is not in the source any more");
            assert!(!why.is_empty());
        }
        assert!(ERRORS.len() >= 40);
        for w in ERRORS.windows(2) {
            assert!(w[0].0.to_lowercase() < w[1].0.to_lowercase(), "{} / {}", w[0].0, w[1].0);
        }
    }

    #[test]
    fn the_glossary_is_alphabetical_and_name_search_finds_its_terms() {
        assert!(GLOSSARY.len() >= 60);
        for w in GLOSSARY.windows(2) {
            assert!(w[0].0.to_lowercase() < w[1].0.to_lowercase(), "{} / {}", w[0].0, w[1].0);
        }
        let wp = Wp::new(80, 25);
        let lines = Topic::Glossary.lines(&wp);
        assert!(lines.iter().all(|l| l.chars().count() <= WIDTH));
        for (term, _) in GLOSSARY {
            let at = find(&lines, term).unwrap();
            assert_eq!(&lines[at], term);
        }
        assert_eq!(lines[find(&lines, "ma").unwrap()], "Macro");
        assert_eq!(lines[find(&lines, "quickm").unwrap()], "QuickMark");
    }

    #[test]
    fn the_ctrl_letters_are_those_the_editor_handles() {
        // every Ctrl letter the edit screen gives a meaning has a line here, and no other
        let ui = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui.rs")).unwrap();
        let mut handled: Vec<char> = Vec::new();
        for part in ui.split("CtrlLetter(").skip(1) {
            let p = part.trim_start_matches("c @ (");
            for q in p.split('|') {
                let q = q.trim();
                if let Some(c) = q.strip_prefix('\'').and_then(|r| r.chars().next()) {
                    handled.push(c);
                }
                if !q.starts_with('\'') || q.contains(')') {
                    break;
                }
            }
        }
        handled.sort_unstable();
        handled.dedup();
        let mine: Vec<char> = CTRL.iter().map(|e| e.0).collect();
        assert_eq!(handled, mine);
    }

    #[test]
    fn every_function_key_that_does_something_is_in_keystrokes() {
        let mut wp = Wp::new(80, 25);
        for alt in [false, true] {
            wp.alternate_keys = alt;
            let text = Topic::Keystrokes.lines(&wp).join("\n");
            for k in fkeys() {
                let m = if alt { crate::keys::alternate_map(k) } else { crate::keys::default_map(k) };
                if let Some(Input::Func(f)) = m {
                    let want = format!("  {:<16}{}", crate::wpk::key_label(&k), func_name(f).unwrap());
                    assert!(text.contains(&want), "no \"{want}\" in\n{text}");
                }
            }
            assert!(text.contains(&format!("  {:<16}Help", if alt { "F1" } else { "F3" })), "{text}");
        }
        // a keyboard layout changes the list
        let mut kb = crate::wpk::Keyboard { name: "MINE".into(), ..Default::default() };
        kb.map.insert(KeyIn { k: K::F(6), m: Mods::default() }, crate::wpk::KeyAction::Input(Input::Func(Func::Underline)));
        wp.keyboard = Some(kb);
        let text = Topic::Keystrokes.lines(&wp).join("\n");
        assert!(text.contains("layout MINE") && text.contains(&format!("  {:<16}Underline", "F6")), "{text}");
        // the Ctrl-letter keys follow Setup, Work Like
        wp.keyboard = None;
        assert!(Topic::Keystrokes.lines(&wp).join("\n").contains(&format!("  {:<16}The page number", "Ctrl-B")));
        let mut s = crate::settings::Settings::default();
        crate::compat::set(&mut s, "shortcuts", true);
        crate::compat::load(&s);
        let text = Topic::Keystrokes.lines(&wp).join("\n");
        crate::compat::load(&crate::settings::Settings::default());
        assert!(text.contains(&format!("  {:<16}Bold", "Ctrl-B")) && text.contains(&format!("  {:<16}Paste", "Ctrl-V")), "{text}");
    }

    #[test]
    fn system_information_and_macros_are_made_from_the_program() {
        let wp = Wp::new(80, 25);
        let s = Topic::SysInfo.lines(&wp).join("\n");
        for w in ["Blue Screen Writer 51, version", env!("CARGO_PKG_VERSION"), "Settings folder", "80 x 25 cells", "Interface", "Keyboard", "Printer", "Dictionar"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(!s.contains("WP Info") && !s.to_lowercase().contains("memory"));
        let m = Topic::Macros.lines(&wp).join("\n");
        assert!(m.contains("IF") && m.contains("WHILE") && m.contains("Programming commands"), "{m}");
        assert!(Topic::Macros.lines(&wp).iter().all(|l| l.chars().count() <= WIDTH));
    }
}
