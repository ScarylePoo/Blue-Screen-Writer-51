//! The box Open Document of the 6.x interface (Shift-F10): the file name,
//! the method (into a new document, into the current one, as a copy), the
//! files opened last (Down), and F4 Templates, F5 File Manager, F6 QuickList.
//! The 5.1 interface keeps its prompt `Document to be retrieved:`.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::path::{Path, PathBuf};

/// A one-line text field of a box.
#[derive(Clone)]
pub struct Field {
    pub text: Vec<char>,
    pub pos: usize,
    /// the first character typed replaces what is suggested
    fresh: bool,
}

impl Field {
    pub fn new(s: &str) -> Field {
        let text: Vec<char> = s.chars().collect();
        Field { pos: text.len(), text, fresh: true }
    }
    pub fn set(&mut self, s: &str) {
        *self = Field::new(s);
    }
    pub fn string(&self) -> String {
        self.text.iter().collect()
    }
    /// Is the text still the suggestion (selected: what is typed replaces it)?
    pub fn fresh(&self) -> bool {
        self.fresh
    }
    /// The text as typed (not a suggestion), the cursor at its end.
    pub fn typed(s: &str) -> Field {
        Field { fresh: false, ..Field::new(s) }
    }
    /// A key of the field; false: not one of its keys.
    pub fn key(&mut self, i: &Input) -> bool {
        let fresh = std::mem::replace(&mut self.fresh, false);
        match i {
            Input::Char(c) => {
                if fresh {
                    self.text.clear();
                    self.pos = 0;
                }
                self.text.insert(self.pos, *c);
                self.pos += 1;
            }
            Input::Func(Func::Left) => self.pos = self.pos.saturating_sub(1),
            Input::Func(Func::Right) => self.pos = (self.pos + 1).min(self.text.len()),
            Input::Func(Func::Home) => self.pos = 0,
            Input::Func(Func::End) => self.pos = self.text.len(),
            Input::Func(Func::Backspace) => {
                if self.pos > 0 {
                    self.pos -= 1;
                    self.text.remove(self.pos);
                }
            }
            Input::Func(Func::Del) => {
                if self.pos < self.text.len() {
                    self.text.remove(self.pos);
                }
            }
            Input::Func(Func::DelEol) => self.text.truncate(self.pos),
            // Shift-Ins, Ctrl-V: a path copied elsewhere, as if typed
            i if crate::screens::is_paste(i) => {
                let Some(s) = crate::fileprompt::clip_name() else {
                    self.fresh = fresh;
                    return true;
                };
                if fresh {
                    self.text.clear();
                    self.pos = 0;
                }
                let s: Vec<char> = s.chars().collect();
                let n = s.len();
                self.text.splice(self.pos..self.pos, s);
                self.pos += n;
            }
            _ => {
                self.fresh = fresh;
                return false;
            }
        }
        true
    }
    /// The text in `w` cells at (x, y); returns where the cursor stands.
    pub fn draw(&self, g: &mut Grid, x: usize, y: usize, w: usize) -> (usize, usize) {
        let avail = w.saturating_sub(1).max(1);
        let start = self.pos.saturating_sub(avail);
        let s: String = self.text[start..].iter().take(avail).collect();
        g.text(x, y, &s, dlg::BOX);
        (x + self.pos - start, y)
    }
}

/// A drop-down list at (x, y), `w` wide: the entries around `sel` that fit
/// above the last line of the screen; a click chooses entry n (Select(base + n)).
pub fn drop_list(wp: &Wp, g: &mut Grid, x: usize, y: usize, w: usize, items: &[String], sel: usize, base: usize) {
    let vis = items.len().min(g.rows.saturating_sub(y + 3)).max(1);
    let top = (sel + 1).saturating_sub(vis);
    dlg::inner(g, x, y, w, vis + 2, "");
    for (r, (n, it)) in items.iter().enumerate().skip(top).take(vis).enumerate() {
        // (of a long path the end is shown: the file name counts)
        let (n_ch, room) = (it.chars().count(), w.saturating_sub(4));
        let t: String = if n_ch > room { std::iter::once('…').chain(it.chars().skip(n_ch + 1 - room)).collect() } else { it.clone() };
        g.fill_row(y + 1 + r, x + 1, x + w - 1, ' ', if n == sel { dlg::SEL } else { dlg::BOX });
        g.text(x + 2, y + 1 + r, &t, if n == sel { dlg::SEL } else { dlg::BOX });
        wp.hit(y + 1 + r, x + 1, x + w - 1, HitAction::Select(base + n));
    }
    if top > 0 {
        g.put(x + w - 1, y + 1, '↑', dlg::BOX);
    }
    if top + vis < items.len() {
        g.put(x + w - 1, y + vis, '↓', dlg::BOX);
    }
    g.cursor = Some((x + 2, y + 1 + sel - top));
}

/// Up, Down, Home, End in a list of `n` entries.
pub fn list_move(sel: &mut usize, n: usize, i: &Input) -> bool {
    match i {
        Input::Func(Func::Up) => *sel = sel.saturating_sub(1),
        Input::Func(Func::Down) => *sel = (*sel + 1).min(n.saturating_sub(1)),
        Input::Func(Func::Home | Func::PgUp | Func::ScreenUp) => *sel = 0,
        Input::Func(Func::End | Func::PgDn | Func::ScreenDown) => *sel = n.saturating_sub(1),
        _ => return false,
    }
    true
}

/// The current document if it is not in use, else the first one that is
/// not: made the current one.  False (with a message): all are in use,
/// or a footnote, header or other sub-editor is open.
pub fn free_doc(wp: &mut Wp) -> bool {
    if wp.refuse_in_sub_editor() {
        return false;
    }
    if wp.doc_in_use(wp.cur) {
        match (0..wp.docs.len()).find(|&k| !wp.doc_in_use(k)) {
            Some(k) => return wp.switch_to(k),
            None => {
                wp.flash("ERROR: All documents are in use — exit one first (F7)");
                return false;
            }
        }
    }
    true
}

const METHODS: [&str; 3] = ["~Open into New Document", "~Retrieve into Current Document", "Open as Cop~y"];
const TITLES: [&str; 3] = ["Open Document", "Retrieve Document", "Open Document as Copy"];
/// How many of the files opened last the box lists.
const LAST: usize = 4;

struct OpenBox {
    name: Field,
    method: usize,
    recent: Vec<PathBuf>,
    /// the list of the files opened last is open, on this entry
    list: Option<usize>,
    /// the place with the focus (`PLACES`)
    focus: dlg::Focus,
}

/// The places of the focus: the field, Method, Templates, File Manager,
/// QuickList, OK, Cancel; what Enter (or Space) on each of the buttons does.
const PLACES: usize = 7;
const PLACE_KEYS: [Func; 5] = [Func::Indent, Func::List, Func::Bold, Func::Enter, Func::Cancel];

/// Shift-F10 in the 6.x interface.
pub fn open(wp: &mut Wp) {
    let mut recent: Vec<PathBuf> = crate::recent::recent_files(wp).into_iter().take(LAST).collect();
    // (and the patterns and directories typed here before: they bring their File List)
    recent.extend(crate::fileprompt::history(wp, KIND).into_iter().filter(|s| s.contains(['*', '?'])).take(LAST).map(PathBuf::from));
    wp.push(Box::new(OpenBox { name: Field::new(""), method: 0, recent, list: None, focus: dlg::Focus::new(0) }));
}

/// Open `p` by `method`: 0 into a document not in use, 1 into the current
/// document (at the cursor when it has text), 2 as a copy without a name.
pub fn open_file(wp: &mut Wp, p: &Path, method: usize) {
    if !p.is_file() {
        // (the message of Retrieve)
        wp.retrieve(p);
        return;
    }
    match method {
        1 => {
            if !wp.doc_in_use(wp.cur) || crate::fileio::is_encrypted(p) {
                wp.retrieve(p);
                return;
            }
            // (the method was chosen in the box: no question)
            match crate::fileio::load(p) {
                Ok(doc) => {
                    crate::recent::remember(wp, p);
                    let mut els = doc.els.clone();
                    crate::carry::adopt_from(wp, &doc, &mut els);
                    wp.ed().insert_els(&els);
                }
                Err(e) => wp.flash(&crate::fileio::open_error(p, &e)),
            }
        }
        2 => {
            if crate::fileio::is_encrypted(p) {
                wp.flash("ERROR: A file with a password opens with its name — use Open into New Document");
            } else if free_doc(wp) {
                wp.retrieve(p);
                let e = wp.ed();
                if e.path.is_some() {
                    e.path = None;
                    e.modified = true;
                    wp.flash("Opened as a copy — it has no name yet");
                }
            }
        }
        _ => {
            if free_doc(wp) {
                wp.retrieve(p);
            }
        }
    }
}

/// A key that would type into (or delete from) a text field: in the
/// boxes of 6.2 it does nothing while the focus is on a button or a
/// choice, not on the field (checked on the real program).
pub fn types_into_field(i: &Input) -> bool {
    matches!(i, Input::Char(_) | Input::Func(Func::Backspace | Func::Del | Func::DelWord | Func::DelEol)) || crate::screens::is_paste(i)
}

/// (the names typed in the box, for its list with the files opened last)
const KIND: &str = "open";

impl Screen for OpenBox {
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
        self.name.set(path);
        let p = wp.resolve_path(path);
        if !select {
            return Outcome::Keep;
        }
        if path.contains(['*', '?']) || p.is_dir() {
            let spec = crate::fileprompt::list_spec(wp, path, None, "*.*");
            return Outcome::Push(crate::fileprompt::FileListBox::open(wp, &spec));
        }
        open_file(wp, &p, self.method);
        Outcome::Close
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(sel) = &mut self.list {
            match i {
                Input::Func(Func::Enter | Func::Exit) => {
                    let s = self.recent[*sel].display().to_string();
                    self.name.set(&s);
                    self.list = None;
                }
                Input::Func(Func::Cancel | Func::Esc) => self.list = None,
                _ => {
                    list_move(sel, self.recent.len(), i);
                }
            }
            return Outcome::Keep;
        }
        // the focus: Tab and Shift-Tab go round the field, Method, the
        // buttons; in Method Up and Down choose, Left and Right go on; on
        // a button the arrows go on too, Enter or Space presses it
        let at = self.focus.at;
        if at == 1 && matches!(i, Input::Func(Func::Up | Func::Down)) {
            let n = METHODS.len();
            self.method = if *i == Input::Func(Func::Down) { (self.method + 1) % n } else { (self.method + n - 1) % n };
            return Outcome::Keep;
        }
        if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || at != 0 && dlg::focus_step(i).is_some() {
            self.focus.key(i, PLACES);
            return Outcome::Keep;
        }
        if at >= 2 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
            self.focus.at = 0;
            return self.input(wp, &Input::Func(PLACE_KEYS[at - 2]));
        }
        if at == 1 && *i == Input::Char(' ') {
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Retrieve) => self.method = (self.method + 1) % METHODS.len(),
            Input::Func(Func::Down | Func::Up) => {
                if self.recent.is_empty() {
                    wp.flash("No files opened yet");
                } else {
                    self.list = Some(0);
                }
            }
            Input::Func(Func::Indent) => {
                crate::templates::menu(wp);
                return Outcome::Close;
            }
            Input::Func(Func::List) => {
                crate::filelist::open_dir_prompt(wp);
                return Outcome::Close;
            }
            // QuickList: Select opens what it names, Use as Pattern puts it into the field
            Input::Func(Func::Bold) => return Outcome::Push(crate::quickfinder::quicklist(None, wp.cwd.clone())),
            Input::Func(Func::Enter | Func::Exit) => {
                let s = self.name.string();
                if !s.trim().is_empty() {
                    crate::fileprompt::remember(wp, KIND, &s);
                    let p = wp.resolve_path(&s);
                    // a pattern or a directory: its files, to choose from
                    if s.contains(['*', '?']) || p.is_dir() {
                        let spec = crate::fileprompt::list_spec(wp, &s, None, "*.*");
                        return Outcome::Push(crate::fileprompt::FileListBox::open(wp, &spec));
                    }
                    open_file(wp, &p, self.method);
                }
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            // (as in 6.2: typing goes nowhere while the focus is away from the field)
            _ if at != 0 && types_into_field(i) => {}
            _ => {
                self.name.key(i);
            }
        }
        Outcome::Keep
    }

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if n >= 100 {
            self.method = (n - 100).min(METHODS.len() - 1);
            self.list = None;
        } else if n < self.recent.len() {
            let s = self.recent[n].display().to_string();
            self.name.set(&s);
            self.list = None;
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (76.min(g.cols), 13.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, TITLES[self.method]);
        // the name, with the arrow of the list of the files opened last
        let (fx, fw) = (x + 17, w.saturating_sub(21));
        dlg::inner(g, fx, y + 1, fw, 3, "");
        g.text_mn(x + 7, y + 2, "~Filename:", dlg::BOX, dlg::MN);
        g.put(fx + fw - 2, y + 2, '↓', dlg::BOX);
        wp.hit(y + 2, fx + fw - 3, fx + fw - 1, HitAction::Input(Input::Func(Func::Down)));
        let cursor = self.name.draw(g, fx + 2, y + 2, fw.saturating_sub(5));
        g.text(x + 4, y + 4, "Current Dir:", dlg::BOX);
        g.text(x + 18, y + 4, &wp.cwd.display().to_string().chars().take(w.saturating_sub(22)).collect::<String>(), dlg::BOX);
        // the method
        dlg::inner(g, x + 2, y + 6, 41, 5, "Method (Shft+F10 to change)");
        let fo = self.focus;
        let mut cursor = cursor;
        for (k, m) in METHODS.iter().enumerate() {
            let c = g.text(x + 7, y + 7 + k, if k == self.method { "(■) " } else { "( ) " }, dlg::BOX);
            dlg::label(g, c, y + 7 + k, m, fo.is(1) && k == self.method);
            wp.hit(y + 7 + k, x + 3, x + 42, HitAction::Select(100 + k));
            if fo.is(1) && k == self.method {
                cursor = (x + 8, y + 7 + k);
            }
        }
        for (n, (row, label, key)) in [(y + 5, "Templates...    F4", Func::Indent), (y + 7, "File Manager... F5", Func::List), (y + 9, "QuickList...    F6", Func::Bold)].into_iter().enumerate() {
            let bx = x + w - 23;
            let e = g.text(bx, row, label, if fo.is(2 + n) { dlg::SEL } else { dlg::BOX });
            wp.hit(row, bx, e, HitAction::Input(Input::Func(key)));
            if fo.is(2 + n) {
                cursor = (bx, row);
            }
        }
        let ok = !(2..=4).contains(&fo.at) && !fo.is(6);
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, ok, fo.is(6), Input::Func(Func::Enter)) + 8;
        match fo.at {
            5 => cursor = (x + w - 19, y + h - 2),
            6 => cursor = (b + 3, y + h - 2),
            _ => {}
        }
        g.cursor = Some(cursor);
        if let Some(sel) = self.list {
            let items: Vec<String> = self.recent.iter().map(|p| p.display().to_string()).collect();
            drop_list(wp, g, fx, y + 3, fw, &items, sel, 0);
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

    fn wp62(tag: &str) -> (Wp, PathBuf) {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let d = std::env::temp_dir().join(format!("bsw51-open62-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(true);
        wp.settings.interface = "62".into();
        wp.cwd = d.clone();
        std::fs::write(d.join("one.txt"), "first file\n").unwrap();
        std::fs::write(d.join("two.txt"), "second file\n").unwrap();
        (wp, d)
    }

    #[test]
    fn the_box_has_the_parts_of_6_2() {
        let (mut wp, d) = wp62("parts");
        wp.input(Input::Func(F::Retrieve));
        let s = screen(&wp);
        for w in ["═ Open Document ═", "Filename:", "Current Dir:", "Method (Shft+F10 to change)", "(■) Open into New Document", "( ) Retrieve into Current Document", "( ) Open as Copy", "Templates...    F4", "File Manager... F5", "QuickList...    F6", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // Shift-F10 again changes the method, and the title with it
        wp.input(Input::Func(F::Retrieve));
        let s = screen(&wp);
        assert!(s.contains("═ Retrieve Document ═") && s.contains("(■) Retrieve into Current Document"), "{s}");
        wp.input(Input::Func(F::Retrieve));
        assert!(screen(&wp).contains("═ Open Document as Copy ═"));
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.has_screens());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn open_into_new_document_takes_the_next_free_document() {
        let (mut wp, d) = wp62("new");
        // the empty document itself is the new one
        wp.input(Input::Func(F::Retrieve));
        keys(&mut wp, "one.txt");
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens());
        assert_eq!(wp.cur, 0);
        assert!(wp.docs[0].doc.plain_text(0, 99).starts_with("first file"));
        assert_eq!(wp.docs[0].path, Some(d.join("one.txt")));
        // now Doc 1 is in use: the next file opens in Doc 2, without a question
        wp.input(Input::Func(F::Retrieve));
        keys(&mut wp, "two.txt");
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert_eq!(wp.cur, 1);
        assert!(wp.docs[1].doc.plain_text(0, 99).starts_with("second file"));
        assert!(wp.docs[0].doc.plain_text(0, 99).starts_with("first file"));
        // a file that is not there: the message of Retrieve, and the document stays
        wp.input(Input::Func(F::Retrieve));
        keys(&mut wp, "none.txt");
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.cur, 1);
        assert!(screen(&wp).contains("ERROR: File not found"), "{}", screen(&wp));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn retrieve_into_current_document_inserts_at_the_cursor() {
        let (mut wp, d) = wp62("retr");
        keys(&mut wp, "mine ");
        wp.input(Input::Func(F::Retrieve));
        wp.input(Input::Func(F::Retrieve));
        keys(&mut wp, "one.txt");
        wp.input(Input::Func(F::Enter));
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert_eq!(wp.cur, 0);
        assert!(wp.docs[0].doc.plain_text(0, 99).starts_with("mine first file"), "{:?}", wp.docs[0].doc.plain_text(0, 99));
        assert!(wp.docs[0].path.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn open_as_copy_has_no_name() {
        let (mut wp, d) = wp62("copy");
        keys(&mut wp, "busy");
        wp.input(Input::Func(F::Retrieve));
        wp.input(Input::Func(F::Retrieve));
        wp.input(Input::Func(F::Retrieve));
        keys(&mut wp, "two.txt");
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.cur, 1);
        assert!(wp.docs[1].path.is_none() && wp.docs[1].modified);
        assert!(wp.docs[1].doc.plain_text(0, 99).starts_with("second file"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn down_lists_the_last_four_files() {
        let (mut wp, d) = wp62("last");
        for n in ["a", "b", "c", "d", "e"] {
            crate::recent::remember(&mut wp, &d.join(format!("{n}.txt")));
        }
        wp.input(Input::Func(F::Retrieve));
        wp.input(Input::Func(F::Down));
        let s = screen(&wp);
        assert!(s.contains("e.txt") && s.contains("b.txt") && !s.contains("a.txt"), "{s}");
        // the second of them, into the name
        wp.input(Input::Func(F::Down));
        wp.input(Input::Func(F::Enter));
        assert!(wp.has_screens());
        let s = screen(&wp);
        assert!(s.contains("d.txt") && !s.contains("e.txt"), "{s}");
        wp.input(Input::Func(F::Cancel));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn f5_f6_and_f4_lead_on() {
        let (mut wp, d) = wp62("lead");
        wp.input(Input::Func(F::Retrieve));
        wp.input(Input::Func(F::List));
        assert!(wp.has_screens() && !screen(&wp).contains("Open Document"), "{}", screen(&wp));
        wp.close_menus();
        wp.input(Input::Func(F::Retrieve));
        wp.input(Input::Func(F::Bold));
        assert!(screen(&wp).contains("QuickList"), "{}", screen(&wp));
        wp.close_menus();
        wp.input(Input::Func(F::Retrieve));
        wp.input(Input::Func(F::Indent));
        assert!(screen(&wp).contains("Letter") && !screen(&wp).contains("Open Document"), "{}", screen(&wp));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_5_1_interface_keeps_its_prompt() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(false);
        wp.input(Input::Func(F::Retrieve));
        let s = screen(&wp);
        assert!(s.lines().last().unwrap().starts_with("Document to be retrieved:") && !s.contains("Open Document"), "{s}");
    }
}
