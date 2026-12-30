//! The box Change Default Directory of the 6.2 interface, as 6.2 has it:
//! `=` typed in the field of Specify File Manager List (F5) opens it over
//! that box, H Change Default Dir in the File Manager over the list.
//! The field New Directory (the present directory, selected: what is
//! typed replaces it), the buttons Directory Tree... F8, QuickList... F6,
//! OK and Cancel.  OK makes the directory the default one, and Specify File
//! Manager List shows it (over the File Manager it opens for that: OK
//! there lists the directory).  One that is not there is only created, when
//! Yes is the answer to "Create Directory …?" (No is the suggestion): the
//! default directory stays, all as in 6.2.  With a home directory set (Setup, Location of
//! Files) the box changes that one, as `=` does in the 5.1 interface.

use crate::dlg::{self, Focus};
use crate::filelist::{FileList, normalize};
use crate::fileprompt::key_button_focus;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::open62::Field;
use crate::screens::YesNo;
use crate::ui::{Outcome, Screen, ScreenKind, Wp};
use std::path::{Path, PathBuf};

/// What a new default directory, handed to Specify File Manager List
/// (`fileprompt::give`), starts with: the field takes it as its new
/// text, selected (not as a name chosen in a list).
pub const NEW_DIR: char = '\u{E6F2}';

/// The places of the focus: the field, Directory Tree, QuickList, OK, Cancel.
const PLACES: usize = 5;
/// A click on OK (never typed: private use area).
const OK: char = '\u{E6F3}';

#[derive(Clone)]
struct ChDir {
    field: Field,
    focus: Focus,
    /// Opened over the File Manager (H Change Default Dir).
    list: Option<Box<FileList>>,
}

/// The box over the File Manager.
pub fn open_over_list(wp: &Wp, list: &FileList) -> Box<dyn Screen> {
    let dir = wp.home_dir().unwrap_or_else(|| wp.cwd.clone());
    Box::new(ChDir { field: Field::new(&dir.display().to_string()), focus: Focus::new(0), list: Some(Box::new(list.clone())) })
}

/// The box, with the default directory (or the home directory) in its field.
pub fn open(wp: &Wp) -> Box<dyn Screen> {
    let dir = wp.home_dir().unwrap_or_else(|| wp.cwd.clone());
    Box::new(ChDir { field: Field::new(&dir.display().to_string()), focus: Focus::new(0), list: None })
}

/// The box with `s` in its field, as typed.
fn with_text(s: &str, list: Option<Box<FileList>>) -> Box<dyn Screen> {
    Box::new(ChDir { field: Field::typed(s), focus: Focus::new(0), list })
}

impl ChDir {
    /// OK: the directory in the field becomes the default one.
    fn ok(&self, wp: &mut Wp) -> Outcome {
        let s = self.field.string().trim().to_string();
        if s.is_empty() {
            return Outcome::Keep;
        }
        let p = normalize(&wp.resolve_path(&s));
        if p.is_dir() {
            set_default(wp, &p);
            if let Some(l) = &self.list {
                // (the prompt keeps the list under it, for Cancel)
                wp.screens.pop();
                return Outcome::Replace(crate::filelist::dir_prompt_over(&p.join("*.*").display().to_string(), l));
            }
            return Outcome::Close;
        }
        if p.exists() {
            wp.flash("ERROR: Invalid drive/path specification");
            return Outcome::Keep;
        }
        // (6.2: "Create Directory C:\NEWDIR?", Yes and No, over the box under this one)
        let list = self.list.clone();
        Outcome::Replace(YesNo::new(&format!("Create Directory {}?", p.display()), false, move |wp, yes| {
            if yes {
                // (one level: 6.2 says "Path not found" for more)
                match std::fs::create_dir(&p) {
                    // the field of Specify File Manager List shows it
                    Ok(()) if list.is_none() => {
                        crate::fileprompt::give(wp, &format!("{NEW_DIR}{}", p.display()), false);
                    }
                    // the File Manager is read again
                    Ok(()) => {
                        if let Some(l) = &list {
                            wp.screens.pop();
                            return Some(Box::new(l.again()));
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => wp.flash("ERROR: Path not found"),
                    Err(e) => wp.flash(&format!("ERROR: {e}")),
                }
            }
            None
        }))
    }

    /// F8: the directory tree; what is chosen there comes back into the field.
    fn tree(&self, wp: &Wp) -> Outcome {
        let p = normalize(&wp.resolve_path(&self.field.string()));
        let start = if p.is_dir() { p } else { wp.cwd.clone() };
        let me = self.clone();
        Outcome::Replace(crate::dirtree::open(
            &start,
            Box::new(move |wp, pick| match pick {
                crate::dirtree::Pick::Cancel => Outcome::Replace(Box::new(me)),
                crate::dirtree::Pick::Pattern(d) => Outcome::Replace(with_text(&d.display().to_string(), me.list.clone())),
                crate::dirtree::Pick::Select(d) => {
                    let q = ChDir { field: Field::typed(&d.display().to_string()), focus: Focus::new(0), list: me.list.clone() };
                    match q.ok(wp) {
                        Outcome::Keep => Outcome::Replace(Box::new(q)),
                        out => out,
                    }
                }
            }),
        ))
    }
}

/// Make `p` the default directory (and the home directory, when one is
/// set); Specify File Manager List under the box shows it.
fn set_default(wp: &mut Wp, p: &Path) {
    if wp.home_dir().is_some() {
        let home = p.to_path_buf();
        crate::setup::change(wp, |s| s.default_dir = Some(home));
    }
    wp.cwd = p.to_path_buf();
    let spec: PathBuf = p.join("*.*");
    crate::fileprompt::give(wp, &format!("{NEW_DIR}{}", spec.display()), false);
}

impl Screen for ChDir {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn pastes(&self) -> bool {
        true
    }
    fn takes_file(&self) -> bool {
        true
    }
    /// QuickList: Select makes the directory (of a file: its directory)
    /// the default one; Use as Pattern puts it into the field.
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        let p = normalize(&wp.resolve_path(path));
        let p = if p.is_file() { p.parent().map(Path::to_path_buf).unwrap_or(p) } else { crate::filelist::split_pattern(&p).0 };
        self.field = Field::typed(&p.display().to_string());
        self.focus = Focus::new(0);
        if select { self.ok(wp) } else { Outcome::Keep }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if *i == Input::Char(OK) {
            return self.ok(wp);
        }
        // Tab and Shift-Tab go round; the arrows too, away from the field
        if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || self.focus.at != 0 && dlg::focus_step(i).is_some() {
            self.focus.key(i, PLACES);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus.at != 0 => match self.focus.at {
                1 => self.tree(wp),
                2 => self.quicklist(wp),
                3 => self.ok(wp),
                _ => Outcome::Close,
            },
            Input::Func(Func::Enter | Func::Exit) => self.ok(wp),
            Input::Func(Func::Cancel | Func::Esc) => Outcome::Close,
            Input::Func(Func::Underline) => self.tree(wp),
            Input::Func(Func::Bold) => self.quicklist(wp),
            // (as in 6.2: typing goes nowhere while the focus is on a button)
            _ if self.focus.at != 0 && crate::open62::types_into_field(i) => Outcome::Keep,
            _ => {
                self.field.key(i);
                Outcome::Keep
            }
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let home = wp.home_dir().is_some();
        let title = if home { "Change Home Directory" } else { "Change Default Directory" };
        // (where 6.2 has it: over the lower part of the box or list under it)
        let (w, h) = (73.min(g.cols), 6);
        let x = (g.cols - w) / 2;
        let y = g.rows.saturating_sub(11).max(1).min(g.rows.saturating_sub(h));
        dlg::frame(g, x, y, w, h, title);
        let fx = x + 17;
        let fw = (x + w).saturating_sub(fx + 1);
        dlg::inner(g, fx, y + 1, fw, 3, "");
        g.text_mn(x + 2, y + 2, "New ~Directory:", dlg::BOX, dlg::MN);
        let (cx, cy) = self.field.draw(g, fx + 1, y + 2, fw.saturating_sub(2));
        let fresh = self.field.fresh();
        if fresh && !self.field.text.is_empty() {
            // (the suggestion is selected: what is typed replaces it)
            let n = self.field.text.len().min(fw.saturating_sub(3));
            for c in fx + 1..fx + 1 + n {
                if let Some(cell) = g.get(c, y + 2) {
                    let ch = cell.ch;
                    g.put(c, y + 2, ch, dlg::SEL);
                }
            }
        }
        let by = y + h - 2;
        let fo = self.focus;
        let e = key_button_focus(wp, g, x + 2, by, "Directory Tree... F8", Some(Input::Func(Func::Underline)), fo.is(1));
        key_button_focus(wp, g, e + 2, by, "QuickList... F6", Some(Input::Func(Func::Bold)), fo.is(2));
        let e2 = dlg::ok_cancel(wp, g, x, w, by, fo.is(0) || fo.is(3), fo.is(4), Input::Char(OK)) + 8;
        g.cursor = Some(match fo.at {
            1 => (x + 3, by),
            2 => (e + 3, by),
            3 => (x + w - 18, by),
            4 => (e2 + 5, by),
            _ => (if fresh { fx + 1 } else { cx }, cy),
        });
    }
}

impl ChDir {
    /// F6: QuickList; what is chosen there comes back (`take_file`).
    fn quicklist(&self, wp: &Wp) -> Outcome {
        Outcome::Replace(crate::quickfinder::quicklist(Some(Box::new(self.clone())), wp.cwd.clone()))
    }
}

#[cfg(test)]
mod tests {
    use crate::dlg;
    use crate::grid::Grid;
    use crate::keys::{Func as F, Input};
    use crate::ui::Wp;

    fn wp62(tag: &str) -> (Wp, std::path::PathBuf) {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        let d = std::env::temp_dir().join(format!("bsw51-chdir-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        wp.cwd = d.clone();
        wp.settings.default_dir = None;
        (wp, d)
    }

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn f(wp: &mut Wp, k: F, n: usize) {
        for _ in 0..n {
            wp.input(Input::Func(k));
        }
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    /// As in 6.2 (checked on the real program): "=" in the field of
    /// Specify File Manager List opens Change Default Directory, also in
    /// the middle of the text; with the focus on a button it and any other
    /// typing do nothing, in this box, Change Default Directory, Open
    /// Document and the file prompts.
    #[test]
    fn typing_with_the_focus_on_a_button_does_nothing() {
        let (mut wp, d) = wp62("typing");
        let dir = d.file_name().unwrap().to_string_lossy().into_owned();
        f(&mut wp, F::List, 1);
        assert!(screen(&wp).contains("Specify File Manager List"), "{}", screen(&wp));
        // the focus on QuickList: "=" and "x" do nothing
        f(&mut wp, F::Tab, 1);
        keys(&mut wp, "=x");
        f(&mut wp, F::Backspace, 1);
        let s = screen(&wp);
        assert!(!s.contains("Change Default Directory") && s.contains(&format!("{dir}{}*.*", std::path::MAIN_SEPARATOR)), "{s}");
        // back in the field: typed text, then "=" in its middle opens the box
        f(&mut wp, F::MarRel, 1);
        keys(&mut wp, "ab=");
        let s = screen(&wp);
        assert!(s.contains("Change Default Directory") && !s.contains("ab="), "{s}");
        // Change Default Directory: the focus on Directory Tree, typing does nothing
        f(&mut wp, F::Tab, 1);
        keys(&mut wp, "zz");
        f(&mut wp, F::Backspace, 1);
        let s = screen(&wp);
        assert!(s.contains(&format!("{dir} ")) && !s.contains("zz"), "{s}");
        // in the field it types (the suggestion is replaced)
        f(&mut wp, F::MarRel, 1);
        keys(&mut wp, "zz");
        assert!(screen(&wp).contains("│zz"), "{}", screen(&wp));
        f(&mut wp, F::Cancel, 2);
        assert!(!wp.has_screens(), "{}", screen(&wp));
        // Open Document: the focus on Method, then on a button
        crate::open62::open(&mut wp);
        keys(&mut wp, "ab");
        f(&mut wp, F::Tab, 1);
        keys(&mut wp, "q");
        f(&mut wp, F::Tab, 1);
        keys(&mut wp, "k");
        f(&mut wp, F::Backspace, 1);
        let s = screen(&wp);
        assert!(s.contains("│ ab "), "{s}");
        assert!(!s.contains("abq") && !s.contains("abk"), "{s}");
        f(&mut wp, F::Cancel, 1);
        // Append To: the focus on File List
        wp.push(crate::colmove::append_prompt(vec![]));
        keys(&mut wp, "cd");
        f(&mut wp, F::Tab, 1);
        keys(&mut wp, "e");
        f(&mut wp, F::Backspace, 1);
        let s = screen(&wp);
        assert!(s.contains("│ cd ") && !s.contains("cde"), "{s}");
        dlg::set(false);
        let _ = std::fs::remove_dir_all(&d);
    }
}
