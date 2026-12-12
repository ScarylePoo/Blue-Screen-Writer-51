//! Look at Document of the 6.x interface (File Manager, 3 Look): the text
//! with a cursor and a scroll bar, and the choices of 6.2 in a box at the
//! foot: 1 Next, 2 Previous, 3 Open, 4 Delete, 5 * Mark, Scroll, Search
//! (F2, Shift-F2), Block (Alt-F4 or F12) and Clipboard (Ctrl-F1: Save or
//! Append the block to the clipboard).  The 5.1 interface keeps its Look.

use super::*;
use crate::dlg;
use crate::fileprompt::text_keys;
use crate::ui::HitAction;

/// Keys a Look sends to the list under it, and to itself.
pub(super) const LIST_RELOAD: u16 = 0xC1E0;
pub(super) const LIST_MARK: u16 = 0xC1E1;
const LOOK_DELETED: u16 = 0xC1E2;

/// What the 6.x Look keeps beside the text.
#[derive(Default)]
pub struct State {
    /// the cursor (line, column)
    cur: (usize, usize),
    /// where the block begins
    anchor: Option<(usize, usize)>,
    /// Scroll: the arrows move the text, not the cursor
    scroll: bool,
    /// the search being typed: text, backward, typing replaces it
    find: Option<(String, bool, bool)>,
    last_find: String,
    /// which files of the list are marked
    pub(super) marks: Vec<bool>,
    msg: String,
    /// the place with the focus: the text, then the choices (`places62`), Close
    focus: dlg::Focus,
}

/// The places of the box after the text: the ten choices and Close.
const LOOK_PLACES: usize = 12;

/// The lines of the text area (the box at the foot takes four).
fn text_rows(rows: usize) -> usize {
    rows.saturating_sub(5).max(1)
}

impl Look {
    fn lines_n(&self) -> usize {
        self.lines.len().max(1)
    }

    fn line_len(&self, l: usize) -> usize {
        self.lines.get(l).map_or(0, |s| s.chars().count())
    }

    /// The cursor and the view: the cursor stays on the screen.
    fn follow(&mut self, rows: usize) {
        let n = self.lines_n();
        let s = &mut self.l62;
        s.cur.0 = s.cur.0.min(n - 1);
        let len = self.lines.get(s.cur.0).map_or(0, |l| l.chars().count());
        s.cur.1 = s.cur.1.min(len);
        let h = text_rows(rows);
        if s.cur.0 < self.top {
            self.top = s.cur.0;
        } else if s.cur.0 >= self.top + h {
            self.top = s.cur.0 + 1 - h;
        }
    }

    /// The text of the block, from the anchor to the cursor.
    fn block_text(&self) -> Option<String> {
        let a = self.l62.anchor?;
        let b = self.l62.cur;
        let (s, e) = if a <= b { (a, b) } else { (b, a) };
        let mut t = String::new();
        for l in s.0..=e.0.min(self.lines.len().saturating_sub(1)) {
            let line: Vec<char> = self.lines[l].chars().collect();
            let from = if l == s.0 { s.1.min(line.len()) } else { 0 };
            let to = if l == e.0 { (e.1 + 1).min(line.len()) } else { line.len() };
            t.extend(&line[from..to.max(from)]);
            if l != e.0 {
                t.push('\n');
            }
        }
        Some(t)
    }

    /// F2 / Shift-F2: the next place of `text` behind (before) the cursor.
    fn search(&mut self, text: &str, back: bool, rows: usize) {
        let pat: Vec<char> = text.to_lowercase().chars().collect();
        if pat.is_empty() {
            return;
        }
        let at = |l: &str, c: usize| -> bool {
            let ch: Vec<char> = l.to_lowercase().chars().collect();
            c + pat.len() <= ch.len() && ch[c..c + pat.len()] == pat[..]
        };
        let (l0, c0) = self.l62.cur;
        let n = self.lines.len();
        let found = if back {
            (0..=l0.min(n.saturating_sub(1))).rev().find_map(|l| {
                let len = self.line_len(l);
                let end = if l == l0 { c0 } else { len + 1 };
                (0..end.min(len + 1)).rev().find(|&c| at(&self.lines[l], c)).map(|c| (l, c))
            })
        } else {
            (l0..n).find_map(|l| {
                let start = if l == l0 { c0 + 1 } else { 0 };
                (start..=self.line_len(l)).find(|&c| at(&self.lines[l], c)).map(|c| (l, c))
            })
        };
        match found {
            Some(p) => {
                self.l62.cur = p;
                self.l62.msg.clear();
                self.follow(rows);
            }
            None => self.l62.msg = "* Not found *".into(),
        }
    }

    /// Mark or unmark this file in the list underneath (5 * Mark).
    fn mark(&mut self, wp: &mut Wp) {
        let Some((entry, _)) = self.files.get(self.at).cloned() else { return };
        if let Some(mut list) = wp.screens.pop() {
            if list.kind() == crate::ui::ScreenKind::List {
                list.mouse_select(wp, entry, false);
                list.input(wp, &Input::Func(Func::Other(LIST_MARK)));
                if let Some(m) = self.l62.marks.get_mut(self.at) {
                    *m = !*m;
                }
            }
            wp.screens.push(list);
        }
    }

    /// 4 Delete, after Yes: the list is read again, the next file is shown.
    fn deleted(&mut self, wp: &mut Wp) -> Outcome {
        let Some((entry, _)) = self.files.get(self.at).cloned() else { return Outcome::Close };
        if let Some(mut list) = wp.screens.pop() {
            if list.kind() == crate::ui::ScreenKind::List {
                list.input(wp, &Input::Func(Func::Other(LIST_RELOAD)));
            }
            wp.screens.push(list);
        }
        self.files.remove(self.at);
        if self.at < self.l62.marks.len() {
            self.l62.marks.remove(self.at);
        }
        for f in self.files.iter_mut() {
            if f.0 > entry {
                f.0 -= 1;
            }
        }
        if self.files.is_empty() {
            return Outcome::Close;
        }
        // the next one (or the one before, if that was the last)
        self.at = self.at.min(self.files.len() - 1);
        let files = std::mem::take(&mut self.files);
        let marks = std::mem::take(&mut self.l62.marks);
        let at = self.at;
        let p = files[at].1.clone();
        *self = Look::open(&p).in_list(files, at);
        self.l62.marks = marks;
        Outcome::Keep
    }

    fn path(&self) -> Option<PathBuf> {
        self.files.get(self.at).map(|f| f.1.clone()).or_else(|| Some(self.more.path.clone()))
    }

    /// The choices of the box in the order Tab takes them: the key each
    /// one is and whether it can be chosen now.
    fn places62(&self) -> [(Input, bool); 11] {
        let some = !self.files.is_empty();
        let c = Input::Char;
        [
            (c('1'), self.at + 1 < self.files.len()),
            (c('2'), some && self.at > 0),
            (c('3'), true),
            (c('4'), some),
            (c('5'), some),
            (c('l'), !self.more.summary.is_empty()),
            (c('s'), true),
            (c('e'), true),
            (c('b'), true),
            (c('c'), self.l62.anchor.is_some()),
            (Input::Func(Func::Exit), true),
        ]
    }

    pub(super) fn input62(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let rows = wp.rows;
        self.l62.msg.clear();
        // the focus: Tab and Shift-Tab from the text to the choices (the
        // arrows too away from the text, past the choices not available);
        // Enter or Space does the choice that has it
        if self.l62.find.is_none() {
            let places = self.places62();
            let at = self.l62.focus.at;
            if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || at != 0 && dlg::focus_step(i).is_some() {
                loop {
                    self.l62.focus.key(i, LOOK_PLACES);
                    let a = self.l62.focus.at;
                    if a == 0 || places[a - 1].1 {
                        break;
                    }
                }
                return Outcome::Keep;
            }
            if at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                let k = places[at - 1].0.clone();
                return self.input62(wp, &k);
            }
        }
        let focus = self.l62.focus;
        // the search being typed
        if let Some((t, back, fresh)) = &mut self.l62.find {
            match i {
                Input::Char(c) => {
                    if std::mem::replace(fresh, false) {
                        t.clear();
                    }
                    t.push(*c);
                }
                Input::Func(Func::Backspace) => {
                    *fresh = false;
                    t.pop();
                }
                Input::Func(Func::SearchBack) => *back = true,
                Input::Func(Func::SearchFwd | Func::Enter) => {
                    let (t, back) = (t.clone(), *back);
                    self.l62.find = None;
                    self.l62.last_find = t.clone();
                    self.search(&t, back, rows);
                }
                _ => self.l62.find = None,
            }
            return Outcome::Keep;
        }
        let h = text_rows(rows);
        let n = self.lines_n();
        let (l, c) = self.l62.cur;
        match i {
            Input::Func(Func::Down) if self.l62.scroll => {
                self.top = (self.top + 1).min(n.saturating_sub(h));
                self.l62.cur.0 = self.l62.cur.0.max(self.top).min(self.top + h - 1);
            }
            Input::Func(Func::Up) if self.l62.scroll => {
                self.top = self.top.saturating_sub(1);
                self.l62.cur.0 = self.l62.cur.0.max(self.top).min(self.top + h - 1);
            }
            Input::Func(Func::Down) => self.l62.cur.0 = l + 1,
            Input::Func(Func::Up) => self.l62.cur.0 = l.saturating_sub(1),
            Input::Func(Func::Right) => {
                if c < self.line_len(l) {
                    self.l62.cur.1 = c + 1;
                } else if l + 1 < n {
                    self.l62.cur = (l + 1, 0);
                }
            }
            Input::Func(Func::Left) => {
                if c > 0 {
                    self.l62.cur.1 = c - 1;
                } else if l > 0 {
                    self.l62.cur = (l - 1, self.line_len(l - 1));
                }
            }
            Input::Func(Func::Home) => self.l62.cur.1 = 0,
            Input::Func(Func::End) => self.l62.cur.1 = self.line_len(l),
            Input::Func(Func::PgDn | Func::ScreenDown) => {
                self.l62.cur.0 = l + h;
                self.top = (self.top + h).min(n.saturating_sub(1));
            }
            Input::Func(Func::PgUp | Func::ScreenUp) => {
                self.l62.cur.0 = l.saturating_sub(h);
                self.top = self.top.saturating_sub(h);
            }
            Input::Func(Func::GoTo) => self.l62.cur = (0, 0),
            // Block, and the clipboard
            Input::Func(Func::Block) => {
                self.l62.anchor = if self.l62.anchor.is_some() { None } else { Some(self.l62.cur) };
            }
            Input::Func(Func::Shell) => return self.clipboard(),
            Input::Func(f @ (Func::SearchFwd | Func::SearchBack)) => {
                self.l62.find = Some((self.l62.last_find.clone(), *f == Func::SearchBack, true));
            }
            Input::Func(Func::Other(LOOK_DELETED)) => return self.deleted(wp),
            Input::Char(ch) => match ch.to_ascii_lowercase() {
                '1' | 'n' if self.at + 1 < self.files.len() => self.step(wp, true),
                '2' | 'p' if self.at > 0 && !self.files.is_empty() => self.step(wp, false),
                '3' | 'o' => {
                    if let Some(p) = self.path() {
                        filelist62::open_new(wp, &p);
                    }
                    return Outcome::CloseAll;
                }
                '4' | 'd' if !self.files.is_empty() => {
                    let Some(p) = self.path() else { return Outcome::Keep };
                    return Outcome::Push(YesNo::new(&format!("Delete {}?", p.display()), false, move |wp, yes| {
                        if yes {
                            if let Err(e) = std::fs::remove_file(&p) {
                                wp.flash(&format!("ERROR: {e}"));
                                return None;
                            }
                            // (the Look under the question goes on to the next file)
                            if let Some(mut look) = wp.screens.pop() {
                                match look.input(wp, &Input::Func(Func::Other(LOOK_DELETED))) {
                                    Outcome::Close => {}
                                    _ => wp.screens.push(look),
                                }
                            }
                        }
                        None
                    }));
                }
                '5' | '*' | 'm' if !self.files.is_empty() => self.mark(wp),
                's' => self.l62.scroll = !self.l62.scroll,
                'b' => self.l62.anchor = if self.l62.anchor.is_some() { None } else { Some(self.l62.cur) },
                'e' => self.l62.find = Some((self.l62.last_find.clone(), false, true)),
                'c' if self.l62.anchor.is_some() => return self.clipboard(),
                _ => {}
            },
            Input::Func(Func::Exit | Func::Cancel | Func::Esc | Func::Enter) => return Outcome::Close,
            _ => {}
        }
        // (Next and Previous read the Look again: the focus stays where it was)
        self.l62.focus = focus;
        self.follow(rows);
        Outcome::Keep
    }

    /// Ctrl-F1 with a block: Save or Append it to the clipboard.
    fn clipboard(&mut self) -> Outcome {
        let Some(text) = self.block_text() else {
            self.l62.msg = "Block on? (Alt-F4 or F12 first)".into();
            return Outcome::Keep;
        };
        self.l62.anchor = None;
        Outcome::Push(
            MenuLine::new(&["~Save Block to Clipboard", "~Append Block to Clipboard"], move |wp, k| {
                let els = crate::doc::Document::from_text(&text).els;
                if k == 0 {
                    crate::clipboard::export_block(wp, &els);
                    crate::carry::keep_block(wp, els);
                    wp.flash("Saved to the clipboard");
                } else {
                    crate::blockextra::append_clip(wp, &els);
                }
                None
            })
            .title62("Clipboard"),
        )
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        let (cols, rows) = (g.cols, g.rows);
        // the head: the file and when it was written
        let path = self.path().unwrap_or_default();
        g.text(1, 0, &filelist62::fit(&format!("File:  {}", path.display()), cols.saturating_sub(33)), st);
        if let Some(t) = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok()) {
            let (d, tm) = fmt_time(t);
            let r = format!("Revised:  {d} {tm}");
            g.text(cols.saturating_sub(r.len() + 4), 0, &r, st);
        }
        if self.l62.marks.get(self.at).copied().unwrap_or(false) {
            g.text(cols.saturating_sub(45), 0, "* Marked", st);
        }
        // the text, the block in the colours of a block, the scroll bar
        let h = text_rows(rows);
        let tw = cols.saturating_sub(4);
        let blk = self.l62.anchor.map(|a| if a <= self.l62.cur { (a, self.l62.cur) } else { (self.l62.cur, a) });
        for r in 0..h {
            let l = self.top + r;
            let Some(line) = self.lines.get(l) else { break };
            for (c, ch) in line.chars().take(tw).enumerate() {
                let inb = blk.is_some_and(|(s, e)| (l, c) >= s && (l, c) <= e);
                g.put(1 + c, 1 + r, ch, if inb { wp.theme.block } else { st });
            }
        }
        let n = self.lines_n();
        let bx = cols.saturating_sub(3);
        g.text(bx, 0, "┌─┐", st);
        let thumb = if n > h && h > 2 { 1 + self.top * (h - 2) / (n - h).max(1) } else { 0 };
        for r in 0..h {
            let bar = if r == 0 { '↑' } else if r + 1 == h { '↓' } else if n <= h || r == thumb.min(h - 2) { '█' } else { '▒' };
            g.put(bx, 1 + r, '│', st);
            g.put(bx + 1, 1 + r, bar, st);
            g.put(bx + 2, 1 + r, '│', st);
        }
        g.text(bx, h + 1, "└─┘", st);
        let (cl, cc) = self.l62.cur;
        if cl >= self.top && cl < self.top + h {
            g.cursor = Some((1 + cc.min(tw), 1 + cl - self.top));
        }
        // the choices, in a box at the foot
        let y = rows.saturating_sub(4);
        dlg::frame(g, 0, y, cols, 4, "Look at Document");
        let f = self.l62.focus;
        let choice = |g: &mut Grid, x: usize, yy: usize, key: &str, label: &str, on: bool, place: usize| -> usize {
            let (s, m) = if !on {
                (dlg::dim(), dlg::dim())
            } else if f.is(place) {
                (dlg::SEL, dlg::SEL)
            } else {
                (dlg::BOX, dlg::MN)
            };
            let c = if key.is_empty() { x } else { g.text(x, yy, &format!("{key} "), m) };
            let e = text_keys(g, c, yy, label, s, m);
            if on {
                let k = key.chars().next().map(Input::Char).unwrap_or(Input::Char(label.split('~').nth(1).and_then(|t| t.chars().next()).unwrap_or(' ').to_ascii_lowercase()));
                wp.hit(yy, x, e, HitAction::Input(k));
            }
            e
        };
        let some = !self.files.is_empty();
        let mut c = 2;
        for (k, (key, label, on)) in [("1", "~Next", self.at + 1 < self.files.len()), ("2", "~Previous", some && self.at > 0), ("3", "~Open", true), ("4", "~Delete", some), ("5", "~* Mark", some)].into_iter().enumerate() {
            c = choice(g, c, y + 1, key, label, on, k + 1) + 3;
        }
        if !self.more.summary.is_empty() {
            choice(g, c, y + 1, "", "~Look at Summary", true, 6);
        }
        let y2 = y + 2;
        if let Some((t, back, _)) = &self.l62.find {
            let lab = if *back { "Backward Search: " } else { "Search: " };
            let e = g.text(2, y2, &format!("{lab}{t}"), dlg::BOX);
            let hint = "Search F2   Backward Shft+F2";
            let x = cols.saturating_sub(hint.len() + 3);
            let k = text_keys(g, x, y2, "Search F2", dlg::BOX, dlg::MN);
            text_keys(g, k + 3, y2, "Backward Shft+F2", dlg::BOX, dlg::MN);
            g.cursor = Some((e, y2));
            return;
        }
        let mut c = choice(g, 2, y2, "", if self.l62.scroll { "~Scroll (on)" } else { "~Scroll" }, true, 7) + 3;
        c = choice(g, c, y2, "", "S~earch... F2", true, 8) + 3;
        c = choice(g, c, y2, "", if self.l62.anchor.is_some() { "~Block On  Alt+F4" } else { "~Block Alt+F4" }, true, 9) + 3;
        let e = choice(g, c, y2, "", "~Clipboard... Ctrl+F1", self.l62.anchor.is_some(), 10);
        if !self.l62.msg.is_empty() && e + self.l62.msg.len() + 14 < cols {
            g.text(e + 3, y2, &self.l62.msg, dlg::BOX);
        }
        // (Close is what Enter does in the text)
        dlg::button(wp, g, cols.saturating_sub(10), y2, "Close", f.is(0) || f.is(11), Input::Func(Func::Exit));
        if f.at != 0 {
            g.cursor = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::grid::Grid;
    use crate::keys::{Func, Input};
    use crate::ui::Wp;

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

    fn f(wp: &mut Wp, x: Func) {
        wp.input(Input::Func(x));
    }

    /// The File Manager of 6.2 on a folder of three files, Look on the first.
    fn look(tag: &str) -> (Wp, std::path::PathBuf) {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let dir = std::env::temp_dir().join(format!("bsw51-look62-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (n, t) in [("a.txt", "first apple words"), ("b.txt", "second pear words"), ("c.txt", "third plum words")] {
            std::fs::write(dir.join(n), t).unwrap();
        }
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = "62".into();
        wp.settings.default_dir = None;
        wp.cwd = dir.clone();
        f(&mut wp, Func::List);
        f(&mut wp, Func::Enter);
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "a.txt");
        f(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        (wp, dir)
    }

    #[test]
    fn look_at_document_has_the_choices_of_6_2() {
        let (mut wp, dir) = look("choices");
        let s = screen(&wp);
        for w in ["File:  ", "Revised:", "first apple words", "═ Look at Document ═", "1 Next", "2 Previous", "3 Open", "4 Delete", "5 * Mark", "Scroll", "Search... F2", "Block Alt+F4", "Clipboard... Ctrl+F1", " Close "] {
            assert!(s.contains(w), "no {w} in\n{s}");
        }
        // Next and Previous
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("second pear"));
        keys(&mut wp, "2");
        assert!(screen(&wp).contains("first apple"));
        // Search (F2), then a block to the clipboard
        f(&mut wp, Func::SearchFwd);
        keys(&mut wp, "apple");
        f(&mut wp, Func::SearchFwd);
        f(&mut wp, Func::Block);
        for _ in 0..4 {
            f(&mut wp, Func::Right);
        }
        assert!(screen(&wp).contains("Block On"), "{}", screen(&wp));
        f(&mut wp, Func::Shell);
        assert!(screen(&wp).contains("Save Block to Clipboard"), "{}", screen(&wp));
        keys(&mut wp, "1");
        let els = crate::clipboard::get_els().unwrap().unwrap();
        assert_eq!(crate::doc::Document { els, ..Default::default() }.plain_text(0, 99), "apple");
        // Append Block to Clipboard
        f(&mut wp, Func::GoTo);
        f(&mut wp, Func::Block);
        f(&mut wp, Func::Right);
        f(&mut wp, Func::Shell);
        keys(&mut wp, "2");
        let els = crate::clipboard::get_els().unwrap().unwrap();
        assert_eq!(crate::doc::Document { els, ..Default::default() }.plain_text(0, 99), "applefi");
        // 5 Mark: the file is marked in the list underneath
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("* Marked"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("*a.txt") && screen(&wp).contains("Marked:      1"), "{}", screen(&wp));
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn look_deletes_and_opens() {
        let (mut wp, dir) = look("delete");
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("Delete "), "{}", screen(&wp));
        keys(&mut wp, "y");
        assert!(!dir.join("a.txt").exists());
        // the next file is shown; the list underneath has lost the deleted one
        let s = screen(&wp);
        assert!(s.contains("second pear") && s.contains("Look at Document"), "{s}");
        f(&mut wp, Func::Exit);
        assert!(!screen(&wp).contains("a.txt") && screen(&wp).contains("b.txt"), "{}", screen(&wp));
        keys(&mut wp, "3");
        keys(&mut wp, "3");
        assert!(!wp.has_screens(), "{}", screen(&wp));
        assert!(wp.ed_ref().doc.plain_text(0, 99).starts_with("second pear"));
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
