//! QuickMenus (from 6.x): the right mouse button opens a small menu where
//! the pointer is, with what is most often done there: in the text, on a
//! Block, in a table.  Setup, Work Like, Right Mouse Button chooses
//! between this and the menu bar of 5.1.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Key(Func),
    AppendClip,
    Bookmark,
    Characters,
}

pub struct QuickMenu {
    col: usize,
    row: usize,
    items: Vec<(&'static str, Act)>,
    sel: usize,
}

/// The right button at a cell: is the QuickMenu opened there?  (False:
/// the 5.1 way, the menu bar.)
pub fn right_click(wp: &mut Wp, col: usize, row: usize) -> bool {
    if !crate::compat::is62("rightclick") || wp.has_screens() {
        return false;
    }
    // (on the menu bar and the other bars: the menu bar, as before)
    if row < wp.doc_top() {
        return false;
    }
    let at = wp.doc_index_at(col, row);
    let block = wp.ed_ref().block_range();
    // outside the Block the click moves the cursor first
    if let Some(i) = at {
        if !block.is_some_and(|(s, e)| s <= i && i <= e) {
            let e = wp.ed();
            e.block_anchor = None;
            e.cursor = i.min(e.doc.els.len());
            wp.after_edit();
        }
    }
    wp.push(Box::new(QuickMenu { col, row, items: items(wp), sel: 0 }));
    true
}

fn items(wp: &Wp) -> Vec<(&'static str, Act)> {
    use crate::clipboard::{CLIP_COPY, CLIP_CUT, CLIP_PASTE};
    let e = wp.ed_ref();
    if e.block_anchor.is_some() {
        return vec![
            ("Cu~t", Act::Key(Func::Other(CLIP_CUT))),
            ("~Copy", Act::Key(Func::Other(CLIP_COPY))),
            ("~Paste", Act::Key(Func::Other(CLIP_PASTE))),
            ("~Append to Clipboard", Act::AppendClip),
            ("~Delete", Act::Key(Func::Del)),
            ("~Font...", Act::Key(Func::Font)),
            ("Convert Ca~se...", Act::Key(Func::Switch)),
            ("S~peller...", Act::Key(Func::Spell)),
            ("~Block Off", Act::Key(Func::Block)),
        ];
    }
    let mut v = vec![("~Paste", Act::Key(Func::Other(CLIP_PASTE))), ("~Block", Act::Key(Func::Block)), ("~Move...", Act::Key(Func::Move)), ("~Font...", Act::Key(Func::Font)), ("~Layout...", Act::Key(Func::Format))];
    if crate::tables::table_at(&e.doc.els, e.cursor).is_some() {
        // (Alt-F11: in a table Alt-F7 opens Columns/Tables in 6.2)
        v.push(("~Table Edit", Act::Key(Func::Other(crate::keys::K62_TABLE_EDIT))));
    }
    v.extend([("S~peller...", Act::Key(Func::Spell)), ("~Reveal Codes", Act::Key(Func::RevealCodes)), ("Boo~kmark...", Act::Bookmark), ("~Characters...", Act::Characters), ("~Go to...", Act::Key(Func::GoTo))]);
    v
}

impl QuickMenu {
    fn choose(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        let Some(&(_, act)) = self.items.get(k) else { return Outcome::Keep };
        match act {
            Act::Key(f) => wp.edit_func(f, 0),
            Act::AppendClip => {
                let els = wp.ed_ref().block_els().unwrap_or_default();
                wp.ed().block_anchor = None;
                crate::blockextra::append_clip(wp, &els);
            }
            Act::Bookmark => return Outcome::Replace(crate::bookmarks::screen()),
            Act::Characters => return Outcome::Replace(crate::chargrid::screen()),
        }
        Outcome::Close
    }

    fn size(&self) -> (usize, usize) {
        (self.items.iter().map(|i| dlg::width(i.0)).max().unwrap_or(0) + 4, self.items.len() + 2)
    }
}

impl Screen for QuickMenu {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        self.sel = n.min(self.items.len() - 1);
        self.choose(wp, n)
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.items.len();
        match i {
            Input::Func(Func::Up) => self.sel = (self.sel + n - 1) % n,
            Input::Func(Func::Down) => self.sel = (self.sel + 1) % n,
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = n - 1,
            Input::Func(Func::Enter) => return self.choose(wp, self.sel),
            Input::Char(c) => {
                if let Some(k) = self.items.iter().position(|it| dlg::mnemonic(it.0) == Some(c.to_ascii_lowercase())) {
                    self.sel = k;
                    return self.choose(wp, k);
                }
            }
            _ => return Outcome::Close,
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = self.size();
        let (w, h) = (w.min(g.cols), h.min(g.rows));
        // (where the pointer is, moved in from the edges)
        let (x, y) = (self.col.min(g.cols - w), (self.row + 1).min(g.rows - h));
        let (st, hi, sel) = if dlg::on() { (dlg::BOX, dlg::MN, dlg::SEL) } else { (wp.theme.normal.reverse(), wp.theme.bold.reverse(), wp.theme.normal) };
        for r in y..y + h {
            g.fill_row(r, x, x + w, ' ', st);
        }
        g.frame(x, y, x + w - 1, y + h - 1, st, false);
        for (k, (label, _)) in self.items.iter().enumerate().take(h - 2) {
            let on = k == self.sel;
            if on {
                g.fill_row(y + 1 + k, x + 1, x + w - 1, ' ', sel);
            }
            g.text_mn(x + 2, y + 1 + k, label, if on { sel } else { st }, if on { sel } else { hi });
            wp.hit(y + 1 + k, x + 1, x + w - 1, HitAction::Select(k));
        }
        g.cursor = Some((x + 2, y + 1 + self.sel));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::MouseKind;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn sample(quick: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        dlg::set(false);
        crate::compat::set(&mut wp.settings, "rightclick", quick);
        crate::compat::load(&wp.settings);
        for c in "one two three".chars() {
            wp.input(Input::Char(c));
        }
        screen(&wp);
        wp
    }

    /// The column of element `i` of the first line.
    fn col(wp: &Wp, i: usize) -> usize {
        (0..wp.cols).find(|&c| wp.doc_index_at(c, wp.doc_top()) == Some(i)).unwrap()
    }

    fn text(wp: &Wp) -> String {
        wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len())
    }

    #[test]
    fn the_right_button_is_the_menu_bar_unless_work_like_says_quickmenu() {
        let mut wp = sample(false);
        let row = wp.doc_top();
        wp.mouse(MouseKind::Right, col(&wp, 4), row);
        let s = screen(&wp);
        assert!(s.contains("File") && s.contains("Edit") && !s.contains("Reveal Codes"), "{s}");
        // the row of Setup, Work Like
        assert!(crate::compat::TOGGLES.iter().any(|t| t.id == "rightclick"));
        let mut wp = sample(true);
        wp.mouse(MouseKind::Right, col(&wp, 4), row);
        let s = screen(&wp);
        for want in ["Paste", "Block", "Font...", "Speller...", "Reveal Codes", "Bookmark...", "Go to..."] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        assert_eq!(wp.ed_ref().cursor, 4, "the cursor went to the click");
        // a second right click, or Esc, closes it
        wp.mouse(MouseKind::Right, col(&wp, 4), row);
        assert!(!wp.has_screens());
        crate::compat::load(&crate::settings::Settings::default());
    }

    #[test]
    fn a_choice_by_letter_by_arrows_and_by_click() {
        let mut wp = sample(true);
        let row = wp.doc_top();
        wp.mouse(MouseKind::Right, col(&wp, 4), row);
        wp.input(Input::Char('r'));
        assert!(!wp.has_screens() && wp.ed_ref().reveal, "Reveal Codes is on");
        wp.mouse(MouseKind::Right, col(&wp, 4), row);
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.ed_ref().block_anchor, Some(4), "Block is on");
        // on the Block: the menu of the Block; a click on Delete asks as Del does
        wp.ed().cursor = 8;
        screen(&wp);
        wp.mouse(MouseKind::Right, col(&wp, 6), row);
        let s = screen(&wp);
        assert!(s.contains("Cut") && s.contains("Append to Clipboard") && s.contains("Convert Case...") && !s.contains("Go to"), "{s}");
        assert_eq!(wp.ed_ref().block_range(), Some((4, 8)), "the Block stays");
        let (r, line) = s.lines().enumerate().find(|(_, l)| l.contains("Delete")).map(|(r, l)| (r, l.to_string())).unwrap();
        wp.mouse(MouseKind::Down, line[..line.find("Delete").unwrap()].chars().count() + 1, r);
        assert!(screen(&wp).contains("Delete Block?"), "{}", screen(&wp));
        wp.input(Input::Char('y'));
        assert_eq!(text(&wp), "one three");
        // Append to Clipboard from the menu
        wp.ed().block_anchor = Some(0);
        wp.ed().cursor = 3;
        screen(&wp);
        wp.mouse(MouseKind::Right, col(&wp, 1), row);
        wp.input(Input::Char('a'));
        assert_eq!(wp.block_buffer.as_ref().map(|b| b.len()), Some(3));
        crate::compat::load(&crate::settings::Settings::default());
    }
}
