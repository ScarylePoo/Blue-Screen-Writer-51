//! Converting a 5.1 keystroke macro to 6.x commands.
//!
//! The keys of a 5.1 macro go through menus whose effect depends on the
//! state of the program, so they cannot be translated one by one.  The
//! macro is PLAYED instead, on an empty document of a second, invisible
//! instance of the program, while the 6.x recorder writes down what it
//! does.  The result holds what that one run did: text, cursor movement,
//! block, attributes and the codes of the format menus as commands.  The
//! programming commands of the macro ({IF}, {FOR}…) are run, not
//! converted; a macro that waits for the user, or that uses keys that
//! work outside the document (Save, Exit, List, Print, Shell, Text
//! In/Out, Merge/Sort, Setup, Spell, Macro), is refused.

use crate::keys::Func;
use crate::ui::Wp;
use std::path::Path;

/// The converted source and notes for the user.
pub fn convert(wp: &Wp, path: &Path) -> Result<(String, Vec<String>), String> {
    let f = crate::wpm::load_wpm(path)?;
    let mut notes = Vec::new();
    for &w in &f.words {
        if (0x8000..=0x80FF).contains(&w) {
            let func = crate::wpm::key_func(w);
            if matches!(func, Func::Save | Func::Exit | Func::List | Func::Print | Func::Shell | Func::TextInOut | Func::MergeSort | Func::Setup | Func::Spell | Func::Macro | Func::MacroDefine) {
                return Err(format!("The macro uses {{{}}}: that part cannot be converted by playing it", func.macro_name()));
            }
        }
    }
    if f.words.iter().any(|w| (0xFC00..=0xFCFF).contains(w) && !matches!(w, 0xFC0C | 0xFC0D)) {
        notes.push("The macro has programming commands: the result holds what one run of it did".to_string());
    }
    let mut w = Wp::new(wp.cols, wp.rows);
    w.settings = wp.settings.clone();
    w.macro_dirs = wp.macro_dirs.clone();
    w.cwd = wp.cwd.clone();
    let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    // nothing leaves this run: no printing, no clipboard, no programs
    let headless = crate::links::HEADLESS.swap(true, std::sync::atomic::Ordering::Relaxed);
    crate::mac6_ui::start_recording(&mut w, &name, &f.description);
    crate::wpm::run_file(&mut w, path);
    for _ in 0..500_000 {
        if !crate::wpm::step(&mut w) {
            break;
        }
    }
    crate::links::HEADLESS.store(headless, std::sync::atomic::Ordering::Relaxed);
    let waiting = crate::wpm::is_running(&w);
    let Some(mut r) = w.mac6.as_mut().and_then(|v| v.rec.take()) else { return Err("Nothing was recorded".into()) };
    if waiting {
        return Err("The macro waits for the user ({PAUSE}, {CHAR}, {TEXT}…) or does not end: it cannot be converted by playing it".into());
    }
    if w.has_screens() {
        notes.push("The macro ends inside a menu: what it does there is not in the result".to_string());
    }
    if r.skipped > 0 {
        notes.push(format!("{} action(s) have no macro command here and were left out (marked in the text)", r.skipped));
    }
    Ok((crate::mac6_ui::recorded_source(&mut r), notes))
}

/// Convert the 5.1 macro `path` and open the result in the macro editor;
/// saving there replaces the file (the 5.1 macro is kept as NAME.W51).
pub fn convert_and_edit(wp: &mut Wp, path: std::path::PathBuf) {
    match convert(wp, &path) {
        Ok((src, notes)) => {
            let keep = path.with_extension("W51");
            if !keep.exists() {
                let _ = std::fs::copy(&path, &keep);
            }
            let mut text = String::from("// Converted from a 5.1 keystroke macro\n");
            for n in &notes {
                text.push_str(&format!("// {n}\n"));
            }
            text.push_str(&src);
            crate::mac6_ui::edit_source(wp, path, &text, 1);
        }
        Err(e) => wp.flash(&format!("ERROR: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mac6_tests::{run, wp};

    fn words(s: &str) -> Vec<u16> {
        // text, {B} bold key, {U} underline key, {E} Enter, {L} Left, {T} Tab
        let mut v = vec![0xFC0C];
        let mut it = s.chars();
        while let Some(c) = it.next() {
            if c == '{' {
                let k: String = it.by_ref().take_while(|x| *x != '}').collect();
                let f = match k.as_str() {
                    "B" => Func::Bold,
                    "U" => Func::Underline,
                    "E" => Func::Enter,
                    "L" => Func::Left,
                    "T" => Func::Tab,
                    "F10" => Func::Save,
                    _ => Func::Center,
                };
                v.push(crate::wpm::func_code(f));
            } else {
                v.push(c as u16);
            }
        }
        v
    }

    #[test]
    fn a_keystroke_macro_becomes_commands_that_do_the_same() {
        let dir = std::env::temp_dir().join(format!("bsw51-conv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("K.WPM");
        std::fs::write(&p, crate::wpm::encode_wpm("letter head", &words("Dear {B}Ann{B},{E}{T}yours{L}{L}{U}x{U}"))).unwrap();
        let w = wp();
        let (src, notes) = convert(&w, &p).unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        assert!(src.contains("Type(\"Dear \")") && src.contains("AttributeAppearanceOn(Bold!)") && src.contains("AttributeAppearanceOff(Bold!)") && src.contains("HardReturn") && src.contains("PosCharPrevious"), "{src}");
        // the converted macro does what the keystroke macro does
        let mut k = wp();
        crate::wpm::run_file(&mut k, &p);
        for _ in 0..10_000 {
            if !crate::wpm::step(&mut k) {
                break;
            }
        }
        assert_eq!(run(&src), crate::mac6_tests::text(&k));
        // keys that leave the document are refused
        std::fs::write(&p, crate::wpm::encode_wpm("", &words("a{F10}"))).unwrap();
        assert!(convert(&w, &p).unwrap_err().contains("Save"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
