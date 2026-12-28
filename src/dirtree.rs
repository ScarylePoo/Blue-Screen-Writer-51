//! The directory tree (from the File Manager of 6.x, F8): the directories
//! of a drive as a tree to move in.  1 Select lists the directory under
//! the cursor, 2 Other Drive asks for another drive or directory, 3 Rescan
//! reads the disk again, 4 Use as Pattern puts the directory into the
//! prompt to be edited, N Name Search goes to a name, Shift-F7 prints the
//! tree.  A directory is read when it is opened, never the whole drive.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};
use std::path::{Component, Path, PathBuf};

pub enum Pick {
    Select(PathBuf),
    Pattern(PathBuf),
    Cancel,
}

pub type Done = Box<dyn FnOnce(&mut Wp, Pick) -> Outcome>;

struct Node {
    path: PathBuf,
    depth: usize,
    open: bool,
}

pub struct Tree {
    nodes: Vec<Node>,
    cur: usize,
    done: Option<Done>,
    /// typing the drive or directory of 2
    other: Option<String>,
    /// typing a name to go to
    search: Option<String>,
    /// (6.x box) the place with the focus: the tree, the five choices,
    /// Print Tree, Cancel (`PLACES`)
    focus: dlg::Focus,
}

/// The places of the focus in the box of 6.x.
const PLACES: usize = 8;

/// The directories in `dir`, by name (links to directories too).
pub fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).map(|r| r.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir() || (t.is_symlink() && e.path().is_dir()))).map(|e| e.path()).collect()).unwrap_or_default();
    v.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    v
}

/// The root of a path: `C:\`, `\\server\share\` or `/`.
fn root_of(dir: &Path) -> PathBuf {
    let mut r = PathBuf::new();
    for c in dir.components() {
        match c {
            Component::Prefix(_) | Component::RootDir => r.push(c.as_os_str()),
            _ => break,
        }
    }
    if r.as_os_str().is_empty() { dir.to_path_buf() } else { r }
}

pub fn open(dir: &Path, done: Done) -> Box<dyn Screen> {
    let mut t = Tree { nodes: Vec::new(), cur: 0, done: Some(done), other: None, search: None, focus: dlg::Focus::new(0) };
    t.show(dir);
    Box::new(t)
}

impl Tree {
    /// The tree of the drive of `dir`, opened down to `dir`.
    fn show(&mut self, dir: &Path) {
        let root = root_of(dir);
        self.nodes = vec![Node { path: root.clone(), depth: 0, open: false }];
        self.cur = 0;
        self.expand(0);
        let mut at = root.clone();
        let parts = dir.strip_prefix(&root).map(|r| r.components().collect::<Vec<_>>()).unwrap_or_default();
        for (j, c) in parts.iter().enumerate() {
            at.push(c.as_os_str());
            // (a short name of DOS, or other capitals: the directory it is on the disk)
            let same = |n: &Node| {
                let real = std::fs::canonicalize(&at).ok();
                n.depth == j + 1 && real.is_some() && std::fs::canonicalize(&n.path).ok() == real
            };
            let Some(k) = self.nodes.iter().position(|n| n.path == at).or_else(|| self.nodes.iter().position(same)) else { break };
            at = self.nodes[k].path.clone();
            self.cur = k;
            if j + 1 < parts.len() {
                self.expand(k);
            }
        }
    }

    fn expand(&mut self, k: usize) {
        if self.nodes[k].open {
            return;
        }
        let depth = self.nodes[k].depth + 1;
        let kids: Vec<Node> = subdirs(&self.nodes[k].path).into_iter().map(|path| Node { path, depth, open: false }).collect();
        self.nodes[k].open = true;
        self.nodes.splice(k + 1..k + 1, kids);
    }

    fn collapse(&mut self, k: usize) {
        let d = self.nodes[k].depth;
        let end = self.nodes[k + 1..].iter().position(|n| n.depth <= d).map_or(self.nodes.len(), |j| k + 1 + j);
        self.nodes.drain(k + 1..end);
        self.nodes[k].open = false;
    }

    fn finish(&mut self, wp: &mut Wp, pick: Pick) -> Outcome {
        match self.done.take() {
            Some(f) => f(wp, pick),
            None => Outcome::Close,
        }
    }

    fn label(&self, k: usize) -> String {
        let n = &self.nodes[k];
        let name = if n.depth == 0 { n.path.display().to_string() } else { n.path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default() };
        // (the last one of its level gets the corner)
        let last = !self.nodes[k + 1..].iter().take_while(|m| m.depth >= n.depth).any(|m| m.depth == n.depth);
        let mut s = String::new();
        for d in 1..n.depth {
            let more = self.nodes[k + 1..].iter().take_while(|m| m.depth >= d).any(|m| m.depth == d);
            s.push_str(if more { "│  " } else { "   " });
        }
        if n.depth > 0 {
            s.push_str(if last { "└──" } else { "├──" });
        }
        s + &name
    }
}

impl Screen for Tree {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }

    fn full_screen(&self) -> bool {
        !dlg::on()
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.cur = n.min(self.nodes.len() - 1);
        if double {
            let p = self.nodes[self.cur].path.clone();
            return self.finish(wp, Pick::Select(p));
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(t) = &mut self.other {
            match i {
                Input::Char(c) => t.push(*c),
                Input::Func(Func::Backspace) => {
                    t.pop();
                }
                Input::Func(Func::Enter | Func::Exit) => {
                    let mut s = self.other.take().unwrap_or_default().trim().to_string();
                    if s.len() == 1 && s.chars().all(|c| c.is_ascii_alphabetic()) {
                        s.push_str(":\\");
                    } else if s.len() == 2 && s.ends_with(':') {
                        s.push('\\');
                    }
                    if !s.is_empty() {
                        let p = wp.resolve_path(&s);
                        if p.is_dir() {
                            self.show(&p);
                        } else {
                            wp.flash(&format!("ERROR: Directory not found — {}", p.display()));
                        }
                    }
                }
                Input::Func(Func::Cancel | Func::Esc) => self.other = None,
                _ => {}
            }
            return Outcome::Keep;
        }
        if let Some(t) = &mut self.search {
            match i {
                Input::Char(c) => {
                    t.push(*c);
                    let pref = t.to_lowercase();
                    // (from the cursor on, then from the top)
                    let n = self.nodes.len();
                    let hit = |k: &usize| self.nodes[*k].depth > 0 && self.nodes[*k].path.file_name().is_some_and(|f| f.to_string_lossy().to_lowercase().starts_with(&pref));
                    if let Some(k) = (0..n).map(|j| (self.cur + j) % n).find(hit) {
                        self.cur = k;
                    }
                    return Outcome::Keep;
                }
                Input::Func(Func::Backspace) => {
                    t.pop();
                    return Outcome::Keep;
                }
                _ => {
                    self.search = None;
                    if matches!(i, Input::Func(Func::Enter | Func::Cancel | Func::Esc | Func::Exit)) {
                        return Outcome::Keep;
                    }
                }
            }
        }
        // (6.x box) the focus: Tab and Shift-Tab go from the tree to the
        // choices and the buttons and round; away from the tree the arrows
        // move it too; Enter or Space acts on the place that has it
        if dlg::on() && wp.cols >= 60 && wp.rows >= 14 {
            let at = self.focus.at;
            if matches!(i, Input::Func(Func::Tab | Func::MarRel)) || at != 0 && dlg::focus_step(i).is_some() {
                self.focus.key(i, PLACES);
                return Outcome::Keep;
            }
            if at != 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                self.focus.at = 0;
                let k = match at {
                    1..=5 => Input::Char(COMMANDS[at - 1].0.to_ascii_lowercase()),
                    6 => Input::Func(Func::Print),
                    _ => Input::Func(Func::Cancel),
                };
                return self.input(wp, &k);
            }
        }
        let page = wp.rows.saturating_sub(10).max(1);
        let last = self.nodes.len() - 1;
        match i {
            Input::Func(Func::Up) => self.cur = self.cur.saturating_sub(1),
            Input::Func(Func::Down) => self.cur = (self.cur + 1).min(last),
            Input::Func(Func::PgUp) => self.cur = self.cur.saturating_sub(page),
            Input::Func(Func::PgDn) => self.cur = (self.cur + page).min(last),
            Input::Func(Func::Home) => self.cur = 0,
            Input::Func(Func::End) => self.cur = last,
            Input::Func(Func::Right) | Input::Char('+') => self.expand(self.cur),
            Input::Func(Func::Left) | Input::Char('-') => {
                if self.nodes[self.cur].open {
                    self.collapse(self.cur);
                } else if let Some(p) = self.nodes[..self.cur].iter().rposition(|n| n.depth < self.nodes[self.cur].depth) {
                    self.cur = p;
                }
            }
            Input::Func(Func::Enter) | Input::Char('1' | 's' | 'S') => {
                let p = self.nodes[self.cur].path.clone();
                return self.finish(wp, Pick::Select(p));
            }
            Input::Char('2' | 'o' | 'O') => self.other = Some(String::new()),
            Input::Char('3' | 'r' | 'R') => {
                let p = self.nodes[self.cur].path.clone();
                self.show(&p);
            }
            Input::Char('4' | 'u' | 'U') => {
                let p = self.nodes[self.cur].path.clone();
                return self.finish(wp, Pick::Pattern(p));
            }
            Input::Char('n' | 'N') | Input::Func(Func::SearchFwd) => self.search = Some(String::new()),
            // Shift-F7: the tree as it stands, on paper
            Input::Func(Func::Print) => {
                let t = self.text();
                crate::filelist::print_text(wp, &t, "Directory Tree", false);
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) => return self.finish(wp, Pick::Cancel),
            // (5.1: Space goes back to the list, as in the menus of 5.1)
            Input::Char(' ') if !dlg::on() => return self.finish(wp, Pick::Cancel),
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = dlg::on() && g.cols >= 60 && g.rows >= 14;
        let (w, h) = if boxed { (76.min(g.cols), g.rows.saturating_sub(2).min(23)) } else { (g.cols, g.rows) };
        let (x, y) = if boxed { dlg::place(g, w, h) } else { (0, 0) };
        let (st, sel) = if boxed { (dlg::BOX, dlg::SEL) } else { (wp.theme.normal, wp.theme.block) };
        let here = self.nodes[self.cur].path.display().to_string();
        // (the list: its left edge, its width, its first row, its rows)
        let (lx, lw, ly, vis) = if boxed { (x + 3, w.saturating_sub(34), y + 3, h.saturating_sub(6)) } else { (1, g.cols.saturating_sub(2), 3, g.rows.saturating_sub(5)) };
        if boxed {
            dlg::frame(g, x, y, w, h, "Directory Tree");
            g.text(x + 2, y + 1, &format!("Directory:  {}", here.chars().take(w.saturating_sub(16)).collect::<String>()), st);
            dlg::inner(g, x + 2, y + 2, lw + 2, vis + 2, "");
        } else {
            g.clear(st);
            g.text(1, 0, &format!("Directory Tree  {}", here.chars().take(g.cols.saturating_sub(18)).collect::<String>()), wp.strong());
            g.fill_row(1, 0, g.cols, '─', st);
        }
        // (some lines below the cursor stay in sight: what Right opens)
        let top = (self.cur + 1 + vis / 3).min(self.nodes.len()).saturating_sub(vis);
        for (r, k) in (top..self.nodes.len()).take(vis).enumerate() {
            let row = ly + r;
            let s = if k == self.cur { sel } else { st };
            if boxed {
                g.fill_row(row, lx, lx + lw, ' ', s);
            }
            let e = g.text(lx, row, &self.label(k).chars().take(lw).collect::<String>(), s);
            wp.hit(row, lx, if boxed { lx + lw } else { e.max(lx + 20) }, HitAction::Select(k));
        }
        g.cursor = Some((lx, ly + self.cur - top));
        let fo = if boxed { self.focus } else { dlg::Focus::new(0) };
        let by = if boxed { y + h - 2 } else { g.rows - 1 };
        let typing = match (&self.other, &self.search) {
            (Some(t), _) => Some(format!("Drive or directory: {t}")),
            (_, Some(t)) => Some(format!("Name Search (Enter or arrows to end): {t}")),
            _ => None,
        };
        if boxed {
            let cx = lx + lw + 4;
            for (r, (k, l)) in COMMANDS.iter().enumerate() {
                dlg::choice_focus(wp, g, cx, ly + 2 + r, *k, l, r == 0, fo.is(r + 1));
                if fo.is(r + 1) {
                    g.cursor = Some((cx + 3, ly + 2 + r));
                }
            }
            let e = g.text(cx, ly + 8, "Print Tree Shft+F7", if fo.is(6) { sel } else { st });
            wp.hit(ly + 8, cx, e, HitAction::Input(Input::Func(Func::Print)));
            let bx = (x + w).saturating_sub(11);
            dlg::button(wp, g, bx, by, "Cancel", fo.is(7), Input::Func(Func::Cancel));
            match fo.at {
                6 => g.cursor = Some((cx, ly + 8)),
                7 => g.cursor = Some((bx + 1, by)),
                _ => {}
            }
            match typing {
                Some(t) => g.cursor = Some((g.text(x + 3, by, &t, st), by)),
                None => {
                    let (free, _) = crate::sys::disk_space(&self.nodes[self.cur].path).unwrap_or((0, 0));
                    g.text(x + 3, by, &format!("Free: {:>14}", crate::filelist::fmt_thousands(free)), st);
                }
            }
            return;
        }
        if let Some(t) = typing {
            g.cursor = Some((g.text(0, by, &t, st), by));
            return;
        }
        let mut c = 0;
        for (k, l) in COMMANDS {
            let a = c;
            c = g.text(c, by, &format!("{} ", k.to_ascii_uppercase()), wp.theme.bold);
            c = g.text_mn(c, by, &l.replace("...", "").replace(" Directory", "").replace("Rescan Drive", "Rescan"), st, wp.theme.bold);
            wp.hit(by, a, c, HitAction::Input(Input::Char(k)));
            c = g.text(c, by, if k == 'N' { ": " } else { "; " }, st);
        }
        g.text(c, by, "1", wp.strong());
        g.cursor = Some((c.min(g.cols - 1), by));
    }
}

/// The choices, numbered as in the Directory Tree of 6.2.
const COMMANDS: [(char, &str); 5] = [('1', "~Select Directory"), ('2', "~Other Drive..."), ('3', "~Rescan Drive"), ('4', "~Use as Pattern"), ('N', "~Name Search")];

impl Tree {
    /// The tree as text (Print Tree).
    fn text(&self) -> String {
        let mut t = format!("Directory Tree\n{}\n\n", self.nodes[0].path.display());
        for k in 0..self.nodes.len() {
            t.push_str(&self.label(k));
            t.push('\n');
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn tmp(name: &str) -> PathBuf {
        // (the long names of the temporary directory, as the tree reads them)
        let t = std::fs::canonicalize(std::env::temp_dir()).map(|p| PathBuf::from(p.display().to_string().trim_start_matches(r"\\?\"))).unwrap_or_else(|_| std::env::temp_dir());
        let d = t.join(format!("bsw51_dirtree_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for s in ["alpha/one", "alpha/two", "beta", "gamma/deep/deeper"] {
            std::fs::create_dir_all(d.join(s)).unwrap();
        }
        std::fs::write(d.join("file.txt"), "x").unwrap();
        d
    }

    fn tree(dir: &Path) -> Tree {
        let mut t = Tree { nodes: Vec::new(), cur: 0, done: None, other: None, search: None, focus: dlg::Focus::new(0) };
        t.show(dir);
        t
    }

    fn names(t: &Tree) -> Vec<String> {
        t.nodes.iter().map(|n| n.path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()).collect()
    }

    #[test]
    fn the_tree_opens_down_to_the_directory_and_reads_children_only_when_opened() {
        let d = tmp("open");
        let t = tree(&d.join("gamma"));
        let n = names(&t);
        // (the siblings of gamma are there; gamma itself is the cursor and still closed)
        assert!(n.contains(&"alpha".to_string()) && n.contains(&"beta".to_string()) && !n.contains(&"file.txt".to_string()));
        assert_eq!(t.nodes[t.cur].path, d.join("gamma"));
        assert!(!n.contains(&"deep".to_string()) && !n.contains(&"one".to_string()));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn right_opens_left_closes_and_goes_to_the_parent() {
        let d = tmp("keys");
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        let mut t = tree(&d.join("alpha"));
        t.input(&mut wp, &Input::Func(Func::Right));
        assert!(names(&t).contains(&"one".to_string()));
        t.input(&mut wp, &Input::Func(Func::Down));
        assert_eq!(t.nodes[t.cur].path, d.join("alpha").join("one"));
        t.input(&mut wp, &Input::Func(Func::Left));
        assert_eq!(t.nodes[t.cur].path, d.join("alpha"));
        t.input(&mut wp, &Input::Func(Func::Left));
        assert!(!names(&t).contains(&"one".to_string()));
        // a new directory is seen after Rescan
        std::fs::create_dir_all(d.join("alpha/three")).unwrap();
        t.input(&mut wp, &Input::Char('3'));
        t.input(&mut wp, &Input::Func(Func::Right));
        assert!(names(&t).contains(&"three".to_string()));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn select_pattern_and_cancel_hand_back_the_directory() {
        let d = tmp("pick");
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for (boxes, key, want) in [(false, Input::Char('1'), "S"), (true, Input::Func(Func::Enter), "S"), (false, Input::Char('u'), "P"), (true, Input::Func(Func::Cancel), "C")] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            let got = Rc::new(RefCell::new(String::new()));
            let g2 = got.clone();
            wp.push(open(
                &d.join("beta"),
                Box::new(move |_, p| {
                    *g2.borrow_mut() = match p {
                        Pick::Select(p) => format!("S{}", p.display()),
                        Pick::Pattern(p) => format!("P{}", p.display()),
                        Pick::Cancel => "C".into(),
                    };
                    Outcome::Close
                }),
            ));
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let s: String = g.cells.iter().map(|c| c.ch).collect();
            assert!(s.contains("Directory Tree") && s.contains("beta") && s.contains("Use as Pattern"), "{s}");
            wp.input(key);
            assert!(!wp.has_screens());
            let want = if want == "C" { "C".to_string() } else { format!("{want}{}", d.join("beta").display()) };
            assert_eq!(*got.borrow(), want);
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn name_search_print_tree_and_the_box_of_6_2() {
        let d = tmp("more");
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.push(open(&d, Box::new(|_, _| Outcome::Close)));
        let screen = |wp: &Wp| {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
        };
        // (the line the cursor is on)
        let at = |wp: &Wp| {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let y = g.cursor.map_or(0, |c| c.1);
            (0..80).map(|c| g.get(c, y).unwrap().ch).collect::<String>()
        };
        let s = screen(&wp);
        for w in ["═ Directory Tree ═", "Directory:  ", "1.→Select Directory", "2. Other Drive...", "3. Rescan Drive", "4. Use as Pattern", "N. Name Search", "Print Tree Shft+F7", "Free: ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // Right opens the directory; N and letters go to a name; Enter ends the search
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Char('n'));
        wp.input(Input::Char('g'));
        wp.input(Input::Char('a'));
        assert!(screen(&wp).contains("Name Search (Enter or arrows to end): ga"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Enter));
        assert!(wp.has_screens() && at(&wp).contains("gamma"), "{}", screen(&wp));
        // Shift-F7 prints the tree as it stands (not really, in a test)
        wp.input(Input::Func(Func::Print));
        let t = crate::filelist::last_printed().expect("printed");
        assert!(t.starts_with("Directory Tree\n") && t.contains("alpha") && t.contains("gamma") && !t.contains("deeper"), "{t}");
        // the mouse: a click moves the cursor, a click on a choice chooses
        let s = screen(&wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains("beta")).unwrap();
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find("beta").unwrap()].chars().count(), row);
        assert!(at(&wp).contains("beta"), "{}", screen(&wp));
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains("Select Directory")).unwrap();
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find("Select").unwrap()].chars().count(), row);
        assert!(!wp.has_screens());
        // the 5.1 screen: the same choices on its last line
        crate::dlg::set(false);
        wp.push(open(&d, Box::new(|_, _| Outcome::Close)));
        assert!(screen(&wp).contains("1 Select; 2 Other Drive; 3 Rescan; 4 Use as Pattern; N Name Search: 1"), "{}", screen(&wp));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn other_drive_shows_another_tree() {
        let d = tmp("other");
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        let mut t = tree(&d.join("beta"));
        t.input(&mut wp, &Input::Char('2'));
        for c in d.join("gamma").join("deep").display().to_string().chars() {
            t.input(&mut wp, &Input::Char(c));
        }
        t.input(&mut wp, &Input::Func(Func::Enter));
        assert_eq!(t.nodes[t.cur].path, d.join("gamma").join("deep"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
