//! WordPerfect 5.1 macros (.WPM) — loader and player.  (Interpreter is
//! filled in from docs/formats/wpm_wpk_set.md.)

use crate::screens::*;
use crate::ui::Wp;
use std::path::PathBuf;

pub fn find_macro(wp: &Wp, name: &str) -> Option<PathBuf> {
    let name = name.trim();
    let file = if name.to_ascii_lowercase().ends_with(".wpm") { name.to_string() } else { format!("{name}.WPM") };
    let direct = wp.resolve_path(&file);
    if direct.exists() {
        return Some(direct);
    }
    for d in &wp.macro_dirs {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().eq_ignore_ascii_case(&file) {
                    return Some(e.path());
                }
            }
        }
    }
    None
}

/// Where new macros and keyboards are written: the first macro folder
/// that exists.  While Location of Files names none, that is the WPM
/// folder next to the program or else the one of the settings folder
/// (made when needed), never the program folder itself or the working
/// folder; files that lie there are still found for playing.
pub fn save_dir(wp: &Wp) -> PathBuf {
    let exe = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf()));
    let own = |d: &&PathBuf| !wp.settings.macro_dirs.is_empty() || Some(d.as_path()) != exe.as_deref();
    let dirs: Vec<&PathBuf> = wp.macro_dirs.iter().filter(own).collect();
    let dir = dirs.iter().find(|d| d.is_dir()).or(dirs.last()).map(|d| d.to_path_buf()).unwrap_or_else(|| crate::settings::config_dir().join("WPM"));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn run_prompt(wp: &mut Wp) {
    wp.push(Prompt::new("Macro:", "", |wp, s| {
        let s = s?;
        if s.trim().is_empty() {
            return None;
        }
        run_named(wp, &s);
        None
    }));
}

pub fn run_named(wp: &mut Wp, name: &str) {
    match find_macro(wp, name) {
        Some(p) => crate::wpm::run_file(wp, &p),
        None => wp.flash(&format!("ERROR: File not found -- {}.WPM", name.trim().to_uppercase())),
    }
}

pub fn run_alt(wp: &mut Wp, c: char) {
    let name = format!("ALT{c}");
    if find_macro(wp, &name).is_some() {
        run_named(wp, &name);
    }
}

/// File name for a macro name typed at "Define macro:" (`x` → `X.WPM`).
pub fn macro_file_name(name: &str) -> String {
    let n = name.trim();
    if n.is_empty() {
        "WP{WP}.WPM".to_string()
    } else if n.to_ascii_lowercase().ends_with(".wpm") {
        n.to_string()
    } else {
        // only the name is put in capitals, not the folders in front of
        // it (they are case-sensitive outside Windows)
        let cut = n.rfind(['/', '\\']).map_or(0, |i| i + 1);
        format!("{}{}.WPM", &n[..cut], n[cut..].to_uppercase())
    }
}

/// Where the macro `name` is (or will be) stored: an existing file of that
/// name, else the first macro directory.
pub fn macro_path(wp: &Wp, name: &str) -> PathBuf {
    if let Some(p) = find_macro(wp, name.trim()).filter(|_| !name.trim().is_empty()) {
        return p;
    }
    let file = macro_file_name(name);
    if name.contains(['\\', '/', ':']) {
        wp.resolve_path(&file)
    } else {
        save_dir(wp).join(&file)
    }
}

fn start_recording(name: String, desc: &str) -> Next {
    Some(Prompt::new("Description:", desc, move |wp, d| {
        let d = d?;
        // "Macros Recorded as: 6.2 commands": the commands are written down as they happen
        if crate::compat::is62("macros") {
            crate::mac6_ui::start_recording(wp, &name, &d);
        }
        wp.recording = Some((name.clone(), d, Vec::new()));
        None
    }))
}

/// Ctrl-F10: start / stop recording.
pub fn define_toggle(wp: &mut Wp) {
    if let Some((name, desc, inputs)) = wp.recording.take() {
        if !crate::mac6_ui::stop_recording(wp) {
            crate::wpm::save_recorded(wp, &name, &desc, &inputs);
        }
        return;
    }
    wp.push(
        Prompt::new("Define macro:", "", |wp, s| {
            let name = s?.trim().to_string();
            if name.is_empty() {
                return None;
            }
            let path = macro_path(wp, &name);
            if !path.exists() {
                return start_recording(name, "");
            }
            let old = crate::wpm::load_wpm(&path).map(|f| f.description).unwrap_or_default();
            let file = path.file_name().map(|n| n.to_string_lossy().to_uppercase()).unwrap_or_default();
            // (a keystroke macro can be turned into a command macro)
            let items: &[&str] = if crate::mac6_vm::is_mac6(&path) { &["~Replace", "~Edit", "~Description"] } else { &["~Replace", "~Edit", "~Description", "~Convert to commands"] };
            Some(
                MenuLine::new(items, move |wp, k| match k {
                    3 => {
                        crate::mac6_conv::convert_and_edit(wp, path);
                        None
                    }
                    0 => start_recording(name, &old),
                    1 if crate::mac6_vm::is_mac6(&path) => {
                        crate::mac6_ui::edit_file(wp, path);
                        None
                    }
                    1 => {
                        crate::macroedit::MacroEdit::open_file(wp, path, None);
                        None
                    }
                    _ => Some(Prompt::new("Description:", &old, move |wp, d| {
                        let d = d?;
                        crate::macroedit::MacroEdit::open_file(wp, path, Some(d));
                        None
                    }) as Box<dyn crate::ui::Screen>),
                })
                .prefix(&format!("{file} is Already Defined.  ")),
            )
        })
        .with_alt_letters(),
    );
}

/// Home, Ctrl-F10: edit a macro (new or existing) in the macro editor.
pub fn edit_prompt(wp: &mut Wp) {
    if wp.recording.is_some() {
        define_toggle(wp);
        return;
    }
    wp.push(
        Prompt::new("Define macro:", "", |wp, s| {
            let name = s?.trim().to_string();
            if name.is_empty() {
                return None;
            }
            let path = macro_path(wp, &name);
            // a command macro of 6.x (or a new macro when macros are made the 6.2 way): its text
            if if path.exists() { crate::mac6_vm::is_mac6(&path) } else { crate::compat::is62("macros") } {
                crate::mac6_ui::edit_file(wp, path);
                return None;
            }
            if path.exists() {
                crate::macroedit::MacroEdit::open_file(wp, path, None);
                return None;
            }
            Some(Prompt::new("Description:", "", move |wp, d| {
                let d = d?;
                crate::macroedit::MacroEdit::open_file(wp, path, Some(d));
                None
            }))
        })
        .with_alt_letters(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// New macros and keyboards go to a macro folder, never to the program
    /// folder itself while Location of Files names none; what lies in
    /// another folder of the list is still found.
    #[test]
    fn new_macros_do_not_go_to_the_program_folder() {
        let tmp = std::env::temp_dir().join(format!("bsw51-savedir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let exe = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
        let (beside, old, own) = (tmp.join("beside").join("WPM"), tmp.join("old"), tmp.join("cfg").join("WPM"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("OLD.WPM"), b"x").unwrap();
        let mut wp = Wp::new(80, 25);
        // (as Settings::apply fills it: WPM beside the program, the program folder, WPM of the settings folder)
        wp.macro_dirs = vec![beside.clone(), exe.clone(), own.clone()];
        assert_eq!(save_dir(&wp), own);
        assert!(own.is_dir());
        assert_eq!(macro_path(&wp, "new"), own.join(macro_file_name("new")));
        // the WPM folder beside the program, once it is there
        std::fs::create_dir_all(&beside).unwrap();
        assert_eq!(save_dir(&wp), beside);
        // a macro in another folder of the list is found where it is
        wp.macro_dirs.push(old.clone());
        assert_eq!(find_macro(&wp, "old"), Some(old.join("OLD.WPM")));
        assert_eq!(macro_path(&wp, "old"), old.join("OLD.WPM"));
        // a folder named in Location of Files is taken as it is, the program folder too
        wp.settings.macro_dirs = vec![exe.clone()];
        wp.macro_dirs = vec![exe.clone()];
        assert_eq!(save_dir(&wp), exe);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
