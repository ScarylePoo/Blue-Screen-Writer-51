//! The box Save Document of the 6.x interface (F10, and the save step of
//! F7): the file name, the Format list (every format the program writes),
//! Shift-F1 Save Setup, F9 Code Page (the encoding of a text file), F5 File
//! List, F6 QuickList, F8 Password.  The 5.1 interface keeps its prompt
//! `Document to be saved:`.
//!
//! A name without a format chosen is saved as F10 saves in 5.1 (the
//! extension decides).  A format chosen from the list is written whatever
//! the file was before: a WordPerfect version under a WordPerfect name
//! becomes the document's file; PDF, a text file in a code page, and a
//! WordPerfect file under another extension are copies (Save As).

use crate::dlg;
use crate::export::TextEnc;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::open62::{Field, drop_list, list_move};
use crate::screens::{Next, YesNo};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::path::{Path, PathBuf};

/// The formats of the list: name, extension.
pub const FORMATS: [(&str, &str); 12] = [
    ("Word (.docx)", "docx"),
    ("WordPerfect 5.1 (.wp5)", "wp5"),
    ("WordPerfect 6 (.wpd)", "wpd"),
    ("OpenDocument (.odt)", "odt"),
    ("Flat ODF (.fodt)", "fodt"),
    ("ODF Template (.ott)", "ott"),
    ("RTF (.rtf)", "rtf"),
    ("HTML (.html)", "html"),
    ("Markdown (.md)", "md"),
    ("Text (.txt)", "txt"),
    ("BSW stream (.bsw)", "bsw"),
    ("PDF (.pdf)", "pdf"),
];
const TXT: usize = 9;
const PDF: usize = 11;

fn index_of(ext: &str) -> usize {
    FORMATS.iter().position(|f| f.1 == ext).unwrap_or(0)
}

/// The format a plain save writes into `p` (it goes by the extension, and
/// by the version of a WordPerfect file that is there).
pub fn format_of(p: &Path) -> usize {
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "wp5" | "wpd" | "wp6" => {
            if crate::fileio::wp_version(p) == Some(5) {
                1
            } else {
                2
            }
        }
        "htm" => index_of("html"),
        "markdown" => index_of("md"),
        "asc" => TXT,
        e => index_of(e),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum List {
    Format,
    CodePage,
}

struct SaveBox {
    name: Field,
    /// the format chosen from the list (none: the name decides)
    chosen: Option<usize>,
    /// the code page of a text file (index into `TextEnc::ALL`)
    enc: usize,
    /// 0 the name, 1 the format
    focus: u8,
    list: Option<(List, usize)>,
    then_exit: bool,
}

/// F10 in the 6.x interface (`then_exit`: the save step of F7).
pub fn open(wp: &mut Wp, then_exit: bool) {
    let label = crate::ui::save_label(wp.ed_ref().path.as_deref());
    wp.push(Box::new(SaveBox { name: Field::new(&label), chosen: None, enc: 0, focus: 0, list: None, then_exit }));
}

fn next(n: Next) -> Outcome {
    match n {
        Some(s) => Outcome::Replace(s),
        None => Outcome::Close,
    }
}

/// A copy in a format of its own (the document keeps its name), asked
/// about first when the file is there.
fn copy(wp: &mut Wp, p: PathBuf, ext: &'static str, enc: Option<TextEnc>, then_exit: bool) -> Next {
    let q = format!("Replace {}?", p.display());
    let there = p.exists();
    let go = move |wp: &mut Wp| -> Next {
        crate::docinfo::save_as(wp, &p, ext, enc);
        // (not saved: the message says why, and the document stays)
        let saved = !wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR"));
        if then_exit && saved { wp.exit_question() } else { None }
    };
    if !there {
        return go(wp);
    }
    Some(YesNo::new(&q, false, move |wp, yes| {
        if yes {
            return go(wp);
        }
        wp.save_flow(then_exit);
        None
    }).names_file())
}

/// The document saved as WordPerfect 5.1 (`v5`) or 6 into a file whose
/// name or contents say the other version: the file takes the chosen
/// version, and later saves keep it.
fn as_wp(wp: &mut Wp, p: PathBuf, v5: bool, then_exit: bool) -> Next {
    let (bytes, lost) = if v5 { crate::wp5w::report(&wp.ed_ref().doc) } else { crate::fmt_wp6w::report(&wp.ed_ref().doc) };
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let q = if lost.is_empty() { format!("Replace {}?", p.display()) } else { format!("Replace {name}? (not kept: {}{})", lost.iter().take(3).cloned().collect::<Vec<_>>().join(", "), if lost.len() > 3 { format!(" and {} more", lost.len() - 3) } else { String::new() }) };
    let there = p.exists();
    let go = move |wp: &mut Wp| -> Next {
        if let Err(e) = crate::fileio::save_bytes(&p, &bytes) {
            wp.flash(&format!("ERROR: Can't save file — {e}"));
            return None;
        }
        // (the file now has the version; the save that follows keeps it, and
        // must not put this first writing in the place of the backup)
        use std::sync::atomic::Ordering::Relaxed;
        let backup = crate::fileio::ORIGINAL_BACKUP.swap(false, Relaxed);
        let saved = wp.do_save(&p);
        crate::fileio::ORIGINAL_BACKUP.store(backup, Relaxed);
        if then_exit && saved { wp.exit_question() } else { None }
    };
    if !there {
        return go(wp);
    }
    Some(YesNo::new(&q, false, move |wp, yes| {
        if yes {
            return go(wp);
        }
        wp.save_flow(then_exit);
        None
    }).names_file())
}

impl SaveBox {
    /// The format shown: the one chosen, else what the name says, else the default.
    fn format(&self, wp: &Wp) -> usize {
        if let Some(k) = self.chosen {
            return k;
        }
        let s = self.name.string();
        let p = wp.resolve_path(&s);
        if s.trim().is_empty() || p.extension().is_none() { index_of(crate::fileio::default_ext()) } else { format_of(&p) }
    }

    /// A format from the list: the name takes its extension.
    fn choose(&mut self, k: usize) {
        self.chosen = Some(k);
        let s = self.name.string();
        if !s.trim().is_empty() && !s.ends_with(['\\', '/', ':']) {
            self.name.set(&Path::new(s.trim()).with_extension(FORMATS[k].1).display().to_string());
        }
        if k != TXT {
            self.enc = 0;
        }
    }

    fn ok(&mut self, wp: &mut Wp) -> Outcome {
        let s = self.name.string();
        if s.trim().is_empty() {
            return Outcome::Close;
        }
        let k = self.format(wp);
        let (ext, then_exit) = (FORMATS[k].1, self.then_exit);
        let mut p = wp.resolve_path(&s);
        if p.extension().is_none() && !p.exists() {
            let mut n = p.into_os_string();
            n.push(".");
            n.push(ext);
            p = PathBuf::from(n);
        }
        let named = format_of(&p);
        let wp_name = p.extension().is_some_and(|e| ["wp5", "wpd", "wp6"].iter().any(|w| e.eq_ignore_ascii_case(w)));
        if self.chosen.is_none() && k != PDF {
            return next(wp.save_to(p, then_exit));
        }
        let enc = TextEnc::ALL[self.enc];
        match ext {
            "pdf" => next(copy(wp, p, ext, None, then_exit)),
            "txt" if named != k || enc != TextEnc::Utf8 => next(copy(wp, p, ext, Some(enc), then_exit)),
            "wp5" | "wpd" if named != k && wp_name => next(as_wp(wp, p, ext == "wp5", then_exit)),
            "wp5" | "wpd" if named != k => next(copy(wp, p, ext, None, then_exit)),
            _ if named != k => {
                wp.flash(&format!("ERROR: A file in the format {} must end in .{ext}", FORMATS[k].0));
                Outcome::Keep
            }
            _ => next(wp.save_to(p, then_exit)),
        }
    }

    fn items(list: List) -> Vec<String> {
        match list {
            List::Format => FORMATS.iter().map(|f| f.0.to_string()).collect(),
            List::CodePage => TextEnc::ALL.iter().map(|e| e.name().to_string()).collect(),
        }
    }

    fn pick(&mut self, list: List, k: usize) {
        match list {
            List::Format => self.choose(k),
            List::CodePage => {
                self.choose(TXT);
                self.enc = k;
            }
        }
        self.list = None;
    }
}

impl Screen for SaveBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Prompt
    }
    fn pastes(&self) -> bool {
        true
    }
    fn takes_file(&self) -> bool {
        true
    }
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        self.list = None;
        self.focus = 0;
        self.name.set(path);
        let p = wp.resolve_path(path);
        if !select || path.contains(['*', '?']) || p.is_dir() {
            return Outcome::Keep;
        }
        self.ok(wp)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some((list, sel)) = &mut self.list {
            let (list, items) = (*list, Self::items(*list));
            match i {
                Input::Func(Func::Enter | Func::Exit) => {
                    let k = *sel;
                    self.pick(list, k);
                }
                Input::Func(Func::Cancel | Func::Esc) => self.list = None,
                Input::Char(c) => {
                    // the next entry that begins with the letter
                    let lc = c.to_lowercase().next().unwrap_or(*c);
                    let n = items.len();
                    if let Some(k) = (1..=n).map(|d| (*sel + d) % n).find(|&k| items[k].to_lowercase().starts_with(lc)) {
                        *sel = k;
                    }
                }
                _ => {
                    list_move(sel, items.len(), i);
                }
            }
            return Outcome::Keep;
        }
        let format_list = Some((List::Format, self.format(wp)));
        match i {
            Input::Func(Func::Tab | Func::MarRel) => self.focus ^= 1,
            Input::Func(Func::AltLetter(c)) => match c.to_ascii_lowercase() {
                'f' => self.focus = 0,
                'r' => self.list = format_list,
                'c' => self.list = Some((List::CodePage, self.enc)),
                'p' => return Outcome::Push(crate::password::menu()),
                _ => {}
            },
            Input::Func(Func::Down | Func::Up) if self.focus == 1 => self.list = format_list,
            Input::Func(Func::Enter) if self.focus == 1 => self.list = format_list,
            Input::Func(Func::Setup) => return Outcome::Push(Box::new(SaveSetup { list: None })),
            Input::Func(Func::EndField) => self.list = Some((List::CodePage, self.enc)),
            // File List and QuickList: what is chosen there comes back into the name
            Input::Func(Func::List) => {
                let spec = crate::fileprompt::list_spec(wp, &self.name.string(), None, "*.*");
                return Outcome::Push(crate::fileprompt::select_list(wp, &spec));
            }
            Input::Func(Func::Bold) => return Outcome::Push(crate::quickfinder::quicklist(None, wp.cwd.clone())),
            Input::Func(Func::Underline) => return Outcome::Push(crate::password::menu()),
            Input::Func(Func::Enter | Func::Exit) => return self.ok(wp),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ if self.focus == 0 => {
                self.name.key(i);
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if let Some((list, _)) = self.list {
            if n < Self::items(list).len() {
                self.pick(list, n);
            }
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (78.min(g.cols), 12.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, &format!("Save Document {}", wp.cur + 1));
        let (fx, fw) = (x + 15, w - 23);
        dlg::inner(g, fx, y + 1, fw, 3, "");
        g.text_mn(x + 5, y + 2, "~Filename:", dlg::BOX, dlg::MN);
        let cursor = self.name.draw(g, fx + 2, y + 2, fw - 3);
        g.text(x + 2, y + 4, "Current Dir:", dlg::BOX);
        g.text(x + 16, y + 4, &wp.cwd.display().to_string().chars().take(w - 20).collect::<String>(), dlg::BOX);
        // the format (and the code page of a text file)
        let k = self.format(wp);
        g.text_mn(x + 5, y + 6, "Fo~rmat:", dlg::BOX, dlg::MN);
        let e = g.text(fx, y + 6, &format!("[ {:<40}↓]", FORMATS[k].0), if self.focus == 1 { dlg::SEL } else { dlg::BOX });
        wp.hit(y + 6, fx, e, HitAction::Input(Input::Func(Func::AltLetter('r'))));
        if k == TXT {
            g.text(e + 2, y + 6, TextEnc::ALL[self.enc].name().split(' ').next().unwrap_or(""), dlg::BOX);
        }
        let mut c = x + 3;
        for (label, key) in [("Setup... Shft+F1", Func::Setup), ("~Code Page... F9", Func::EndField)] {
            let e = g.text_mn(c, y + 8, label, dlg::BOX, dlg::MN);
            wp.hit(y + 8, c, e, HitAction::Input(Input::Func(key)));
            c = e + 4;
        }
        if wp.ed_ref().modified {
            g.text(c, y + 8, "(Document has been modified)", dlg::BOX);
        }
        let mut c = x + 3;
        for (label, key) in [("File List...  F5", Func::List), ("QuickList... F6", Func::Bold), ("~Password... F8", Func::Underline)] {
            let e = g.text_mn(c, y + 10, label, dlg::BOX, dlg::MN);
            wp.hit(y + 10, c, e, HitAction::Input(Input::Func(key)));
            c = e + 4;
        }
        dlg::ok_cancel(wp, g, x, w, y + 10, true, false, Input::Func(Func::Exit));
        g.cursor = Some(if self.focus == 1 { (fx + 2, y + 6) } else { cursor });
        if let Some((list, sel)) = self.list {
            drop_list(wp, g, fx, y + 7, 45, &Self::items(list), sel, 0);
        }
    }
}

/// Save Setup (Shift-F1 in Save Document): Fast Save and the Default Save Format.
struct SaveSetup {
    list: Option<usize>,
}

impl SaveSetup {
    fn formats() -> Vec<String> {
        crate::fileio::SAVE_FORMATS.iter().map(|f| f.0.to_string()).collect()
    }
    fn set_format(&mut self, wp: &mut Wp, k: usize) {
        crate::setup::change(wp, |s| s.default_format = crate::fileio::SAVE_FORMATS[k].1.into());
        self.list = None;
    }
}

impl Screen for SaveSetup {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(sel) = &mut self.list {
            match i {
                Input::Func(Func::Enter | Func::Exit) => {
                    let k = *sel;
                    self.set_format(wp, k);
                }
                Input::Func(Func::Cancel | Func::Esc) => self.list = None,
                _ => {
                    list_move(sel, crate::fileio::SAVE_FORMATS.len(), i);
                }
            }
            return Outcome::Keep;
        }
        match i {
            // (remembered only: every save here writes the whole, formatted document)
            Input::Char('1' | 'f' | 'F') => crate::setup::change(wp, |s| s.fast_save = !s.fast_save),
            Input::Char('2' | 'd' | 'D') => self.list = Some(crate::fileio::SAVE_FORMATS.iter().position(|f| f.1 == wp.settings.default_format).unwrap_or(0)),
            Input::Func(Func::Enter | Func::Exit | Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if self.list.is_some() && n < crate::fileio::SAVE_FORMATS.len() {
            self.set_format(wp, n);
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (58.min(g.cols), 8.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Save Setup");
        dlg::choice(wp, g, x + 3, y + 2, '1', &format!("{} ~Fast Save (unformatted)", if wp.settings.fast_save { "[X]" } else { "[ ]" }), false);
        let c = dlg::choice(wp, g, x + 3, y + 4, '2', "~Default Save Format:", false);
        let name = crate::fileio::SAVE_FORMATS.iter().find(|f| f.1 == wp.settings.default_format).map_or("Word (.docx)", |f| f.0);
        g.text(c + 1, y + 4, &format!("[{name:<23}↓]"), dlg::BOX);
        dlg::button(wp, g, x + w - 10, y + h - 2, "Close", true, Input::Func(Func::Exit));
        g.cursor = Some((x + w - 9, y + h - 2));
        if let Some(sel) = self.list {
            drop_list(wp, g, c + 1, y + 5, 26, &Self::formats(), sel, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Func as F;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    /// A document with some text in a folder of its own; the interface chosen.
    fn start(tag: &str, boxes: bool) -> (Wp, PathBuf) {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let d = std::env::temp_dir().join(format!("bsw51-save62-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(boxes);
        if boxes {
            wp.settings.interface = "62".into();
        }
        wp.cwd = d.clone();
        keys(&mut wp, "some text");
        (wp, d)
    }

    /// Alt-R, then down to the format `ext`, Enter.
    fn choose(wp: &mut Wp, ext: &str) {
        wp.input(Input::Func(F::AltLetter('r')));
        wp.input(Input::Func(F::Home));
        for _ in 0..index_of(ext) {
            wp.input(Input::Func(F::Down));
        }
        wp.input(Input::Func(F::Enter));
    }

    #[test]
    fn the_box_has_the_parts_of_6_2() {
        let (mut wp, d) = start("parts", true);
        wp.input(Input::Func(F::Save));
        let s = screen(&wp);
        for w in ["═ Save Document 1 ═", "Filename:", "Current Dir:", "Format:", "[ Word (.docx)", "Setup... Shft+F1", "Code Page... F9", "(Document has been modified)", "File List...  F5", "QuickList... F6", "Password... F8", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // the list has every format the program writes
        wp.input(Input::Func(F::AltLetter('r')));
        let s = screen(&wp);
        for f in ["Word (.docx)", "WordPerfect 5.1 (.wp5)", "WordPerfect 6 (.wpd)", "OpenDocument (.odt)", "Flat ODF (.fodt)", "ODF Template (.ott)", "RTF (.rtf)", "HTML (.html)", "Markdown (.md)"] {
            assert!(s.contains(f), "no \"{f}\" in\n{s}");
        }
        wp.input(Input::Func(F::End));
        let s = screen(&wp);
        assert!(s.contains("Text (.txt)") && s.contains("BSW stream (.bsw)") && s.contains("PDF (.pdf)"), "{s}");
        wp.input(Input::Func(F::Cancel));
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.has_screens());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_name_alone_saves_as_f10_does_in_5_1() {
        let (mut wp, d) = start("plain", true);
        wp.input(Input::Func(F::Save));
        keys(&mut wp, "letter");
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens(), "{}", screen(&wp));
        // the default extension, the name taken, on the list of recent files
        assert_eq!(wp.docs[0].path, Some(d.join("letter.docx")));
        assert!(d.join("letter.docx").is_file() && !wp.docs[0].modified);
        assert_eq!(crate::recent::recent_files(&wp)[0], d.join("letter.docx"));
        // again: the name is offered, and the file that is there is asked about
        keys(&mut wp, "x");
        wp.input(Input::Func(F::Save));
        assert!(screen(&wp).contains("letter.docx"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains("Replace"), "{}", screen(&wp));
        // No: the box again
        keys(&mut wp, "n");
        assert!(screen(&wp).contains("Save Document 1"), "{}", screen(&wp));
        wp.input(Input::Func(F::Enter));
        keys(&mut wp, "y");
        assert!(!wp.has_screens() && !wp.docs[0].modified);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_format_from_the_list_gives_the_name_its_extension_and_is_written() {
        let (mut wp, d) = start("fmt", true);
        wp.input(Input::Func(F::Save));
        keys(&mut wp, "report");
        choose(&mut wp, "rtf");
        let s = screen(&wp);
        assert!(s.contains("report.rtf") && s.contains("[ RTF (.rtf)"), "{s}");
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert!(std::fs::read_to_string(d.join("report.rtf")).unwrap().starts_with("{\\rtf"));
        assert_eq!(wp.docs[0].path, Some(d.join("report.rtf")));
        // a format and a name that say different things: the box stays and says so
        wp.input(Input::Func(F::Save));
        choose(&mut wp, "odt");
        keys(&mut wp, "other.rtf");
        wp.input(Input::Func(F::Enter));
        assert!(wp.has_screens() && screen(&wp).contains("must end in .odt"), "{}", screen(&wp));
        assert!(!d.join("other.rtf").exists());
        wp.input(Input::Func(F::Cancel));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_wordperfect_version_from_the_list_wins_over_the_file_that_is_there() {
        let (mut wp, d) = start("wp", true);
        // a 6.x file called .wpd
        wp.input(Input::Func(F::Save));
        keys(&mut wp, "old.wpd");
        wp.input(Input::Func(F::Enter));
        assert_eq!(crate::fileio::wp_version(&d.join("old.wpd")), Some(6));
        // the name alone shows what a save would write
        wp.input(Input::Func(F::Save));
        assert!(screen(&wp).contains("[ WordPerfect 6 (.wpd)"), "{}", screen(&wp));
        // 5.1 chosen, the same name kept: the Replace question, then a 5.1 file that stays 5.1
        choose(&mut wp, "wp5");
        keys(&mut wp, "old.wpd");
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains("Replace"), "{}", screen(&wp));
        keys(&mut wp, "y");
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert_eq!(crate::fileio::wp_version(&d.join("old.wpd")), Some(5));
        assert_eq!(wp.docs[0].path, Some(d.join("old.wpd")));
        assert!(!wp.docs[0].modified);
        assert!(screen(&wp).contains("Saved in WordPerfect 5.1 format"), "{}", screen(&wp));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn code_page_writes_a_text_file_in_that_encoding() {
        let (mut wp, d) = start("cp", true);
        keys(&mut wp, " é");
        wp.input(Input::Func(F::Save));
        keys(&mut wp, "plain");
        // F9: the code pages; the third is DOS 850
        wp.input(Input::Func(F::EndField));
        let s = screen(&wp);
        assert!(s.contains("UTF-8") && s.contains("DOS 850") && s.contains("Windows-1251"), "{s}");
        wp.input(Input::Func(F::Down));
        wp.input(Input::Func(F::Down));
        wp.input(Input::Func(F::Enter));
        let s = screen(&wp);
        assert!(s.contains("plain.txt") && s.contains("[ Text (.txt)") && s.contains("DOS"), "{s}");
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens(), "{}", screen(&wp));
        let b = std::fs::read(d.join("plain.txt")).unwrap();
        assert!(b.windows(2).any(|w| w == [b' ', 0x82]), "{b:?}");
        // a copy: the document keeps no name from it
        assert!(wp.docs[0].path.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn save_setup_keeps_fast_save_and_the_default_format() {
        let (mut wp, d) = start("setup", true);
        wp.input(Input::Func(F::Save));
        wp.input(Input::Func(F::Setup));
        let s = screen(&wp);
        assert!(s.contains("═ Save Setup ═") && s.contains("1. [ ] Fast Save (unformatted)") && s.contains("2. Default Save Format:") && s.contains("[Word (.docx)"), "{s}");
        keys(&mut wp, "1");
        assert!(wp.settings.fast_save && screen(&wp).contains("1. [X] Fast Save"));
        assert!(crate::settings::Settings::parse(&wp.settings.text()).fast_save);
        keys(&mut wp, "f");
        assert!(!wp.settings.fast_save);
        // 2: the list; the third format is WordPerfect 6
        keys(&mut wp, "2");
        wp.input(Input::Func(F::Down));
        wp.input(Input::Func(F::Down));
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.settings.default_format, "wpd");
        assert!(screen(&wp).contains("[WordPerfect 6 (.wpd)"), "{}", screen(&wp));
        crate::setup::change(&mut wp, |s| s.default_format = "docx".into());
        // Close: back in Save Document
        wp.input(Input::Func(F::Exit));
        assert!(screen(&wp).contains("Save Document 1") && !screen(&wp).contains("Save Setup"));
        wp.input(Input::Func(F::Cancel));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn password_f8_opens_the_password_menu_and_the_box_stays() {
        let (mut wp, d) = start("pw", true);
        wp.input(Input::Func(F::Save));
        wp.input(Input::Func(F::Underline));
        assert!(screen(&wp).contains("Add/Change") && screen(&wp).contains("Remove"), "{}", screen(&wp));
        keys(&mut wp, "1");
        keys(&mut wp, "secret");
        wp.input(Input::Func(F::Enter));
        keys(&mut wp, "secret");
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.docs[0].doc.password.as_deref(), Some("secret"));
        assert!(screen(&wp).contains("Save Document 1"), "{}", screen(&wp));
        keys(&mut wp, "locked");
        wp.input(Input::Func(F::Enter));
        assert!(crate::fileio::is_encrypted(&d.join("locked.docx")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn exit_saves_through_the_box_and_goes_on_to_the_exit_question() {
        let (mut wp, d) = start("exit", true);
        wp.input(Input::Func(F::Exit));
        keys(&mut wp, "y");
        assert!(screen(&wp).contains("Save Document 1"), "{}", screen(&wp));
        keys(&mut wp, "bye");
        wp.input(Input::Func(F::Enter));
        assert!(d.join("bye.docx").is_file());
        assert!(screen(&wp).contains("Exit Blue Screen Writer 51?"), "{}", screen(&wp));
        keys(&mut wp, "n");
        assert!(!wp.has_screens() && wp.docs[0].is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn block_save_and_the_5_1_prompt_are_what_they_were() {
        // 6.2: a block is saved by its own question
        let (mut wp, d) = start("block", true);
        wp.input(Input::Func(F::Block));
        wp.input(Input::Func(F::Home));
        wp.input(Input::Func(F::Left));
        wp.input(Input::Func(F::Save));
        assert!(screen(&wp).contains("Block name") && !screen(&wp).contains("Save Document"), "{}", screen(&wp));
        keys(&mut wp, "part.txt");
        wp.input(Input::Func(F::Enter));
        assert_eq!(std::fs::read_to_string(d.join("part.txt")).unwrap().trim(), "some text");
        let _ = std::fs::remove_dir_all(&d);
        // 5.1: the bottom line
        let (mut wp, d) = start("p51", false);
        wp.input(Input::Func(F::Save));
        let s = screen(&wp);
        assert!(s.lines().last().unwrap().starts_with("Document to be saved:") && !s.contains("Save Document 1"), "{s}");
        keys(&mut wp, "five");
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.docs[0].path, Some(d.join("five.docx")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
