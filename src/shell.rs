//! Ctrl-F1 Shell, with the numbers of 5.1 under its Shell: `1 Go to Shell;
//! Clipboard: 2 Save; 3 Append; 4 Retrieve; 5 DOS Command: 0`.
//! 1 opens a Windows command prompt in the current folder (in its own
//! window, so the document stays open); 5 runs one command and shows what
//! it printed.

use crate::grid::*;
use crate::keys::Input;
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};

pub fn menu(wp: &mut Wp) {
    if crate::dlg::on() {
        // 6.x: 1 Go to DOS, 3 to 5 the clipboard, 6 DOS Command
        let items = ["~Go to Shell", "Shell ~Command", "~Save to Clipboard", "~Append to Clipboard", "~Retrieve Clipboard"];
        let m = MenuLine::new(&items, |wp, k| match k {
            0 => shell_choice(wp),
            1 => Some(command_prompt("Shell Command:")),
            _ => {
                clipboard(wp, k - 2);
                None
            }
        });
        wp.push(m.title62("Shell").keys62("16345"));
        return;
    }
    let choose = |wp: &mut Wp, k: usize| match k {
        0 => shell_choice(wp),
        4 => Some(command_prompt("DOS Command:")),
        _ => {
            clipboard(wp, k - 1);
            None
        }
    };
    // The clipboard is the one of the system.  Without the extras the menu
    // is that of 5.1 without its Shell: 2 is DOS Command, and so is 5
    // (measured), so that a macro may press 5 in both.
    wp.push(if crate::dlg::extras() {
        MenuLine::new(&["~Go to Shell", "~Save", "~Append", "~Retrieve", "DOS ~Command"], choose).word_before(1, "Clipboard:")
    } else {
        MenuLine::new(&["~Go to Shell", "DOS ~Command"], move |wp, k| choose(wp, k * 4)).also_key('5', 1)
    });
}

fn shell_choice(wp: &mut Wp) -> Next {
    go_to_shell(wp);
    None
}

/// The prompt for one command; what it printed is shown.
fn command_prompt(label: &'static str) -> Box<dyn Screen> {
    Prompt::new(label, "", move |wp, s| {
        let cmd = s?;
        if cmd.trim().is_empty() {
            return None;
        }
        let out = run_command(wp, &cmd);
        Some(Box::new(Output { label, cmd, lines: out.lines().map(|l| l.to_string()).collect(), scroll: 0 }) as Box<dyn Screen>)
    })
}

/// 0 Save the Block (without one: the document) to the clipboard, 1
/// Append it to what the clipboard holds, 2 Retrieve the clipboard.
fn clipboard(wp: &mut Wp, what: usize) {
    if what == 2 {
        wp.edit_func(crate::keys::Func::Other(crate::clipboard::CLIP_PASTE), 0);
        return;
    }
    let els = wp.ed_ref().block_els().unwrap_or_else(|| wp.ed_ref().doc.els.clone());
    wp.ed().block_anchor = None;
    if els.is_empty() {
        return;
    }
    if what == 1 {
        crate::blockextra::append_clip(wp, &els);
    } else {
        crate::clipboard::export_block(wp, &els);
        crate::carry::keep_block(wp, els);
        wp.flash("Saved to the clipboard");
    }
}

/// Folder the shell starts in: the document's folder, else the default.
fn shell_dir(wp: &Wp) -> std::path::PathBuf {
    wp.ed_ref().path.as_ref().and_then(|p| p.parent()).filter(|p| p.is_dir()).map(|p| p.to_path_buf()).unwrap_or_else(|| wp.cwd.clone())
}

pub(crate) fn go_to_shell(wp: &mut Wp) {
    // a scripted run opens no window on the desktop
    if cfg!(test) || crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed) {
        wp.flash("* Shell not opened (headless run) *");
        return;
    }
    let dir = shell_dir(wp);
    #[cfg(windows)]
    let r = std::process::Command::new("cmd.exe")
        .args(["/C", "start", "Blue Screen Writer 51 - Shell", "cmd.exe", "/K", "echo Type EXIT to close this window."])
        .current_dir(&dir)
        .spawn();
    #[cfg(not(windows))]
    let r = std::process::Command::new("x-terminal-emulator").current_dir(&dir).spawn();
    match r {
        Ok(_) => wp.flash("Shell opened in its own window -- type EXIT there to close it"),
        Err(e) => wp.flash(&format!("ERROR: Can't start the shell -- {e}")),
    }
}

/// Run `cmd` and return its output (stdout + stderr).
pub fn run_command(wp: &Wp, cmd: &str) -> String {
    // (a test or a scripted run starts no programs)
    if cfg!(test) || crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed) {
        return format!("* Not run (headless run): {cmd} *");
    }
    let dir = shell_dir(wp);
    #[cfg(windows)]
    let r = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd.exe").arg("/C").raw_arg(cmd).current_dir(&dir).creation_flags(CREATE_NO_WINDOW).output()
    };
    #[cfg(not(windows))]
    let r = std::process::Command::new("sh").arg("-c").arg(cmd).current_dir(&dir).output();
    match r {
        Ok(o) => {
            let mut s = decode(&o.stdout);
            let e = decode(&o.stderr);
            if !e.is_empty() {
                if !s.is_empty() && !s.ends_with('\n') {
                    s.push('\n');
                }
                s.push_str(&e);
            }
            s.replace("\r\n", "\n")
        }
        Err(e) => format!("ERROR: {e}"),
    }
}

/// Console output is UTF-8 or the OEM code page (850 / 437).
fn decode(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b.iter().map(|&c| if c < 0x80 { c as char } else { CP850_HIGH[(c - 0x80) as usize] }).collect(),
    }
}

const CP850_HIGH: [char; 128] = [
    'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', 'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', 'ø', '£',
    'Ø', '×', 'ƒ', 'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '®', '¬', '½', '¼', '¡', '«', '»', '░', '▒', '▓', '│', '┤', 'Á', 'Â', 'À', '©', '╣',
    '║', '╗', '╝', '¢', '¥', '┐', '└', '┴', '┬', '├', '─', '┼', 'ã', 'Ã', '╚', '╔', '╩', '╦', '╠', '═', '╬', '¤', 'ð', 'Ð', 'Ê', 'Ë', 'È', 'ı', 'Í',
    'Î', 'Ï', '┘', '┌', '█', '▄', '¦', 'Ì', '▀', 'Ó', 'ß', 'Ô', 'Ò', 'õ', 'Õ', 'µ', 'þ', 'Þ', 'Ú', 'Û', 'Ù', 'ý', 'Ý', '¯', '´', '\u{AD}', '±', '‗',
    '¾', '¶', '§', '÷', '¸', '°', '¨', '·', '¹', '³', '²', '■', '\u{A0}',
];

/// The command's output; any key returns (PgUp/PgDn/arrows scroll first).
struct Output {
    label: &'static str,
    cmd: String,
    lines: Vec<String>,
    scroll: usize,
}

impl Screen for Output {
    fn full_screen(&self) -> bool {
        true
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        use crate::keys::Func;
        let page = wp.rows.saturating_sub(4).max(1);
        let max = self.lines.len().saturating_sub(page);
        let cur = self.scroll;
        let next = match i {
            Input::Func(Func::Down) => Some((cur + 1).min(max)),
            Input::Func(Func::Up) => Some(cur.saturating_sub(1)),
            Input::Func(Func::PgDn | Func::ScreenDown) => Some((cur + page).min(max)),
            Input::Func(Func::PgUp | Func::ScreenUp) => Some(cur.saturating_sub(page)),
            _ => None,
        };
        match next {
            Some(n) => {
                self.scroll = n;
                Outcome::Keep
            }
            None => Outcome::Close,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, &format!("{} {}", self.label, self.cmd), wp.theme.bold);
        let page = g.rows.saturating_sub(4);
        let start = self.scroll;
        for (k, l) in self.lines.iter().skip(start).take(page).enumerate() {
            let t: String = l.chars().take(g.cols).collect();
            g.text(0, 2 + k, &t, st);
        }
        let r = g.rows - 1;
        let more = if self.lines.len() > page { "  (PgUp/PgDn to scroll)" } else { "" };
        let c = g.text(0, r, &format!("Press any key to continue{more}"), st);
        g.cursor = Some((c, r));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Func;

    #[test]
    fn shell_command_shows_output() {
        let mut wp = Wp::new(80, 25);
        wp.cwd = std::env::temp_dir();
        wp.input(Input::Func(Func::Shell));
        wp.input(Input::Char('5'));
        for c in "echo hallo-shell".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(Func::Enter));
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let s: String = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>() + "\n").collect();
        assert!(s.contains("hallo-shell") && s.contains("Press any key to continue"), "{s}");
        wp.input(Input::Char('x'));
        assert!(!wp.has_screens());
    }

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    #[test]
    fn the_clipboard_choices_of_the_shell_use_the_clipboard() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        for c in "abc def".chars() {
            wp.input(Input::Char(c));
        }
        let text = |wp: &Wp| wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len());
        // the Block "abc " is saved, "def" appended, both retrieved
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 4;
        wp.input(Input::Func(Func::Shell));
        let s = screen(&wp);
        assert!(s.contains("1 Go to Shell; Clipboard: 2 Save; 3 Append; 4 Retrieve; 5 DOS Command: 0"), "{s}");
        wp.input(Input::Char('2'));
        assert!(wp.ed_ref().block_anchor.is_none() && wp.message.as_deref() == Some("Saved to the clipboard"));
        wp.ed().block_anchor = Some(4);
        wp.ed().cursor = 7;
        wp.input(Input::Func(Func::Shell));
        wp.input(Input::Char('a'));
        wp.input(Input::Func(Func::Shell));
        wp.input(Input::Char('4'));
        assert_eq!(text(&wp), "abc defabc def");
        // hidden with the extras; the numbers of 6.2 in its box
        crate::dlg::set_extras(false);
        wp.input(Input::Func(Func::Shell));
        assert!(screen(&wp).contains("1 Go to Shell; 2 DOS Command: 0"), "{}", screen(&wp));
        // (3 and 4 do nothing there; 5 is DOS Command as 2 is)
        wp.input(Input::Char('3'));
        assert!(!wp.has_screens() && text(&wp) == "abc defabc def");
        for k in ['2', '5', 'c'] {
            wp.input(Input::Func(Func::Shell));
            wp.input(Input::Char(k));
            assert!(screen(&wp).contains("DOS Command:"), "{k}: {}", screen(&wp));
            wp.input(Input::Func(Func::Cancel));
        }
        crate::dlg::set_extras(true);
        crate::dlg::set(true);
        wp.input(Input::Func(Func::Shell));
        let s = screen(&wp);
        assert!(s.contains("3. Save to Clipboard") && s.contains("5. Retrieve Clipboard") && s.contains("6. Shell Command"), "{s}");
        crate::dlg::set(false);
    }
}
