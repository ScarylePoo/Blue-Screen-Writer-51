//! Paper Size/Type and Labels in the 6.x interface: the definitions in a
//! box, the choices beside it as 6.2 numbers them (1 Select, 2 Create,
//! 3 Edit, 4 Delete, N Name Search) and the details of the chosen one.
//! Labels (Page Format, 5) is the same list with the label definitions alone.

use super::*;
use crate::dlg;
use crate::ui::HitAction;

/// The key that turns labels off (no key of 5.1 does).
pub(super) const LABELS_OFF: char = '\u{6}';

/// The choices: key, label, the key of 5.1 that does it.
const CHOICES: [(char, &str, char); 6] = [('1', "~Select", '1'), ('2', "~Create...", '2'), ('3', "~Edit...", '5'), ('4', "~Delete", '4'), ('Y', "Cop~y", '3'), ('N', "~Name Search", 'n')];
const LABEL_CHOICES: [(char, &str, char); 6] = [('1', "~Select", '1'), ('2', "~Create...", '2'), ('3', "~Edit...", '5'), ('4', "~Delete", '4'), ('F', "Labels O~ff", LABELS_OFF), ('N', "~Name Search", 'n')];

fn choices(labels: bool) -> &'static [(char, &'static str, char); 6] {
    if labels { &LABEL_CHOICES } else { &CHOICES }
}

/// A key in the 6.x interface: the key of 5.1 that does the same (`None`: no choice).
pub(super) fn key(i: &Input, labels: bool) -> Option<Input> {
    let Input::Char(c) = i else { return Some(i.clone()) };
    let lc = c.to_ascii_lowercase();
    if lc == '0' {
        return Some(i.clone());
    }
    choices(labels).iter().find(|(k, l, _)| k.to_ascii_lowercase() == lc || dlg::mnemonic(l) == Some(lc)).map(|c| Input::Char(c.2))
}

/// F Labels Off: the paper of the labels again, as a plain sheet.
pub(super) fn labels_off(wp: &mut Wp) {
    if let Some(p) = fx(wp).paper.filter(|p| p.labels.is_some()) {
        select_paper(wp, &Paper { w: p.w, h: p.h, ty: "Standard".into(), labels: None });
        wp.after_edit();
    }
}

/// 3 Edit in the list of labels: the label form of definition `k`.
pub(super) fn label_edit(k: usize) -> Box<dyn Screen> {
    let v = load_papers();
    let def = Rc::new(RefCell::new(v.get(k).cloned().unwrap_or_else(|| default_papers().remove(0))));
    let old = def.borrow().name.clone();
    let feed = Rc::new(RefCell::new(crate::labeldefs::handling(&old)));
    let (d1, d2, d3, d4, d5, f) = (def.clone(), def.clone(), def.clone(), def.clone(), def.clone(), feed.clone());
    // 6.x: 1 Label Description, 2 Label Paper Size, I Printer Info (the rest is the label form)
    let extra = vec![
        item('1', "Label ~Description", move |_| vec![d1.borrow().name.clone()], fields(move |_, v| {
            if !v[0].trim().is_empty() {
                d2.borrow_mut().name = v[0].trim().to_string();
            }
        })),
        item('2', "Label ~Paper Size", move |_| {
            let d = d3.borrow();
            vec![format!("{} x {}", fmt_inches(d.paper.w), fmt_inches(d.paper.h))]
        }, fields(move |_, v| {
            let s = v[0].to_lowercase();
            if let Some((Some(w), Some(h))) = s.split_once('x').map(|(a, b)| (parse_measure(a), parse_measure(b))) {
                if w > 0 && h > 0 {
                    let mut d = d4.borrow_mut();
                    (d.paper.w, d.paper.h) = (w, h);
                }
            }
        })),
        item('I', "Printer ~Info", |_| vec![], Edit::Sub(Rc::new(move |_| printer_info(&f, &d5)))),
    ];
    Box::new(Saving { form: labels_form_with(def.clone(), extra), def, k, old, feed })
}

/// The label form; when it closes, the definition is kept (with its paper feed).
struct Saving {
    form: Box<dyn Screen>,
    def: Rc<RefCell<PaperDef>>,
    k: usize,
    old: String,
    feed: Rc<RefCell<crate::labeldefs::Handling>>,
}

impl Screen for Saving {
    fn full_screen(&self) -> bool {
        self.form.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.form.input(wp, i);
        if matches!(out, Outcome::Close | Outcome::CloseAll) && !matches!(i, Input::Func(Func::Cancel)) {
            let mut v = load_papers();
            if self.k < v.len() {
                v[self.k] = self.def.borrow().clone();
                save_papers(&v);
                crate::labeldefs::keep_handling(&self.old, &self.def.borrow().name, *self.feed.borrow());
            }
        }
        out
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.form.draw(wp, g)
    }
}

impl PaperList {
    /// The focus of the box: the list (where Up and Down stay its own),
    /// the six choices, Close.  None: not a key of the focus; Some(None):
    /// done; Some(Some(k)): do `k` instead.
    pub(super) fn focus62(&mut self, i: &Input) -> Option<Option<Input>> {
        let list = self.focus.at == 0 && matches!(i, Input::Func(Func::Up | Func::Down));
        if !list && self.focus.key(i, 8) {
            return Some(None);
        }
        match (i, self.focus.at) {
            (Input::Func(Func::Enter) | Input::Char(' '), k @ 1..=6) => Some(Some(Input::Char(choices(self.labels)[k - 1].0))),
            (Input::Func(Func::Enter) | Input::Char(' '), 7) => Some(Some(Input::Func(Func::Cancel))),
            _ => None,
        }
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let defs = self.list();
        let nuser = if self.labels { load_papers().len() } else { defs.len() };
        let shown = self.shown(&defs);
        let (w, h) = (70.min(g.cols), 21.min(g.rows.saturating_sub(2)));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, if self.labels { "Labels" } else { "Paper Size/Type" });
        let (lx, lw, vis) = (x + 2, w - 24, h - 10);
        dlg::inner(g, lx, y + 1, lw, vis + 2, if self.labels { "Labels" } else { "Paper Name" });
        let sel = self.sel.min(shown.len().saturating_sub(1));
        let top = if sel >= vis { sel + 1 - vis } else { 0 };
        for (r, (n, k)) in shown.iter().enumerate().skip(top).take(vis).enumerate() {
            let st = if n == sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(y + 2 + r, lx + 1, lx + lw - 1, ' ', st);
            g.text(lx + 2, y + 2 + r, &defs[*k].name.chars().take(lw - 4).collect::<String>(), st);
            // the ready-made sheets: marked at the right (they cannot be changed or deleted)
            if *k >= nuser {
                g.text(lx + lw - 11, y + 2 + r, " built-in", st);
            }
            wp.hit(y + 2 + r, lx + 1, lx + lw - 1, HitAction::Select(n));
        }
        if shown.is_empty() {
            g.text(lx + 2, y + 2, "No label definitions yet", dlg::BOX);
        }
        for (r, (key, label, _)) in choices(self.labels).iter().enumerate() {
            dlg::choice(wp, g, lx + lw + 2, y + 2 + r, *key, label, r == 0);
            if self.focus.is(r + 1) {
                dlg::label(g, lx + lw + 5, y + 2 + r, label, true);
            }
        }
        // the details of the chosen definition
        let dy = y + vis + 3;
        dlg::inner(g, lx, dy, w - 4, 5, if self.labels { "Label Details" } else { "Paper Details" });
        if let Some((k, d)) = shown.get(sel).map(|k| (*k, &defs[*k])) {
            let p = &d.paper;
            let size = format!("{} x {}", fmt_inches(p.w), fmt_inches(p.h));
            let lab = p.labels.as_ref().map(|l| format!("{} x {}", l.cols, l.rows)).unwrap_or_else(|| "None".into());
            let (a, b) = match (&p.labels, self.labels) {
                (Some(l), true) => (("Label Size:", format!("{} x {}", fmt_inches(l.w), fmt_inches(l.h))), ("Paper Type:", p.ty.clone())),
                _ => (("Orientation:", if p.landscape() { "Landscape" } else { "Portrait" }.to_string()), ("Paper Type:", p.ty.clone())),
            };
            g.text(lx + 2, dy + 1, &format!("Paper Size: {size}"), dlg::BOX);
            let ready = if k >= nuser { " (built-in)" } else { "" };
            g.text(lx + 2, dy + 2, &format!("{} {}{ready}", b.0, b.1), dlg::BOX);
            g.text(lx + 34, dy + 1, &format!("{} {}", a.0, a.1), dlg::BOX);
            g.text(lx + 34, dy + 2, &format!("Labels: {lab}"), dlg::BOX);
            let feed = crate::labeldefs::handling(&d.name);
            g.text(lx + 2, dy + 3, &format!("Location: {}", feed.location_text()), dlg::BOX);
            g.text(lx + 34, dy + 3, &format!("Prompt to Load: {}", yn(feed.prompt)), dlg::BOX);
        }
        dlg::button(wp, g, x + w - 10, y + h - 2, "Close", self.focus.is(7), Input::Func(Func::Cancel));
        g.cursor = Some(match self.focus.at {
            0 => (lx + 2, y + 2 + sel - top.min(sel)),
            7 => (x + w - 9, y + h - 2),
            k => (lx + lw + 5, y + 1 + k),
        });
    }
}

impl PickList {
    /// The focus of the box: its rows, then Cancel (where it starts).
    /// None: not a key of the focus; Some(None): done; Some(Some(k)): do
    /// `k` instead.
    pub(super) fn focus62(&mut self, i: &Input) -> Option<Option<Input>> {
        let n = self.rows.len() + 1;
        let at = self.pick.unwrap_or(n - 1);
        if let Some(fwd) = dlg::focus_step(i) {
            let a = dlg::step(at, n, fwd);
            self.pick = (a + 1 < n).then_some(a);
            return Some(None);
        }
        match (i, self.pick) {
            (Input::Func(Func::Enter) | Input::Char(' '), Some(k)) => Some(Some(Input::Char(self.rows[k].0))),
            (Input::Char(' '), None) => Some(Some(Input::Func(Func::Cancel))),
            _ => None,
        }
    }

    /// The pick list as a box (Paper Type, Paper Size).
    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let title = self.title.trim_start_matches("Format: ");
        let title = title.split("  ").next().unwrap_or(title);
        let (w, h) = (50.min(g.cols), (self.rows.len() + 5).min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, title);
        for (k, (key, t)) in self.rows.iter().enumerate().take(h.saturating_sub(5)) {
            dlg::choice(wp, g, x + 3, y + 2 + k, key.to_ascii_uppercase(), t, false);
            if self.pick == Some(k) {
                dlg::label(g, x + 6, y + 2 + k, t, true);
            }
        }
        dlg::button(wp, g, x + w - 11, y + h - 2, "Cancel", self.pick.is_none(), Input::Func(Func::Cancel));
        g.cursor = Some(match self.pick {
            Some(k) => (x + 6, y + 2 + k),
            None => (x + w - 10, y + h - 2),
        });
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

    /// Page Format of the 6.2 interface, then `k`.
    fn open(k: &str) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "3");
        keys(&mut wp, k);
        wp
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn click(wp: &mut Wp, label: &str) {
        let s = screen(wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find(label).unwrap()].chars().count() + 1, row);
    }

    fn paper(wp: &Wp) -> Option<Paper> {
        wp.ed_ref().doc.els.iter().find_map(|e| match e {
            El::Code(Code::Fmt(Fmt::Paper(p))) => Some(p.clone()),
            _ => None,
        })
    }

    #[test]
    fn the_paper_list_of_6_2() {
        let wp = open("4");
        let s = screen(&wp);
        for w in ["═ Paper Size/Type ═", "─Paper Name─", "Standard Landscape", "1.→Select", "2. Create...", "3. Edit...", "4. Delete", "Y. Copy", "N. Name Search", "─Paper Details─", "Paper Size: 8.5\" x 11\"", "Orientation: Portrait", "Paper Type: Standard", "Labels: None", " Close "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // each number opens what it names
        for (k, want) in [("2", "═ Paper Type ═"), ("23", "═ Paper Size ═"), ("3", "Edit Paper Size/Type"), ("4", "Delete paper definition?"), ("n", "Name Search"), ("c", "═ Paper Type ═"), ("e", "Edit Paper Size/Type"), ("d", "Delete paper definition?")] {
            let wp = open(&format!("4{k}"));
            assert!(screen(&wp).contains(want), "{k}: no \"{want}\" in\n{}", screen(&wp));
        }
        // the boxes behind 2 and 3 have the numbers of 6.2
        let wp = open("42");
        let s = screen(&wp);
        assert!(s.contains("1. Standard") && s.contains("9. Other") && s.contains(" Cancel "), "{s}");
        let wp = open("43");
        let s = screen(&wp);
        for w in ["1. Paper Name", "2. Paper Type", "3. Paper Size", "L. Labels"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // 5 (Edit in 5.1) is no choice of 6.2; Down and 1 select the second paper
        let mut wp = open("45");
        assert!(screen(&wp).contains("═ Paper Size/Type ═") && !screen(&wp).contains("Edit Paper"));
        wp.input(Input::Func(F::Down));
        assert!(screen(&wp).contains("Orientation: Landscape"), "{}", screen(&wp));
        keys(&mut wp, "1");
        assert!(paper(&wp).is_some_and(|p| p.w == 13200 && p.h == 10200), "{:?}", paper(&wp));
        // the mouse: a paper, then Select; Close
        let mut wp = open("4");
        click(&mut wp, "Legal Landscape");
        click(&mut wp, "1.→Select");
        assert!(paper(&wp).is_some_and(|p| p.w == 16800), "{:?}", paper(&wp));
        let mut wp = open("4");
        click(&mut wp, " Close ");
        assert!(screen(&wp).contains("═ Page Format ═") && !screen(&wp).contains("═ Paper Size/Type ═"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    /// Is the second cell of `label` in reverse (the item with the focus)?
    /// (`label` after a `|`: on the line that has the whole of it.)
    fn focused(wp: &Wp, label: &str) -> bool {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let s = screen(wp);
        let (line_of, label) = label.split_once('|').map_or((label.to_string(), label), |(a, b)| (format!("{a}{b}"), b));
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(&line_of)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
        let col = line[..line.find(label).unwrap()].chars().count();
        g.cells[row * g.cols + col + 1].bg == dlg::SEL.bg
    }

    #[test]
    fn the_paper_list_of_6_2_has_a_focus() {
        // Tab from the list over the choices to Close
        let mut wp = open("4");
        for _ in 0..7 {
            wp.input(Input::Func(F::Tab));
        }
        assert!(focused(&wp, " Close "));
        // back to Create: Enter opens Paper Type, whose focus is on Cancel
        for _ in 0..5 {
            wp.input(Input::Func(F::MarRel));
        }
        assert!(focused(&wp, "Create...") && !focused(&wp, " Close "));
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains("═ Paper Type ═") && focused(&wp, " Cancel "), "{}", screen(&wp));
        // Tab to Standard, Enter: on to Paper Size
        wp.input(Input::Func(F::Tab));
        assert!(focused(&wp, "1. |Standard"));
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains("═ Paper Size ═"), "{}", screen(&wp));
        // Enter on Close leaves the list
        let mut wp = open("4");
        wp.input(Input::Func(F::MarRel));
        wp.input(Input::Func(F::Enter));
        assert!(screen(&wp).contains("═ Page Format ═") && !screen(&wp).contains("═ Paper Size/Type ═"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    #[test]
    fn the_labels_list_of_6_2() {
        let wp = open("");
        assert!(screen(&wp).contains("5. Labels..."), "{}", screen(&wp));
        let mut wp = open("5");
        let s = screen(&wp);
        for w in ["═ Labels ═", "Labels 3 x 10 (Letter)", "1.→Select", "2. Create...", "3. Edit...", "4. Delete", "F. Labels Off", "N. Name Search", "─Label Details─", "Label Size: 2.63\" x 1\"", "Labels: 3 x 10"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        assert!(!s.contains("Legal"), "the labels alone:\n{s}");
        for (k, want) in [("2", "═ Paper Size ═"), ("3", "3. Label Size"), ("4", "Delete paper definition?")] {
            let wp = open(&format!("5{k}"));
            assert!(screen(&wp).contains(want), "{k}: no \"{want}\" in\n{}", screen(&wp));
        }
        let wp2 = open("53");
        let s = screen(&wp2);
        for w in ["4. Number of Labels", "5. Top Left Corner", "6. Distance Between Labels", "7. Label Margins"] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // 1 selects the labels, F turns them off again
        keys(&mut wp, "1");
        assert!(paper(&wp).is_some_and(|p| p.labels.is_some()), "{:?}", paper(&wp));
        wp.close_menus();
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "35f");
        assert!(fx(&wp).paper.is_some_and(|p| p.labels.is_none()), "{:?}", wp.ed_ref().doc.els);
        // 5.1: the list and its numbers are what they were, and Page has no Labels
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(F::Format));
        keys(&mut wp, "2");
        assert!(!screen(&wp).contains("Labels"), "{}", screen(&wp));
        keys(&mut wp, "7");
        let s = screen(&wp);
        assert!(s.contains("Format: Paper Size/Type") && s.contains("1 Select; 2 Add; 3 Copy; 4 Delete; 5 Edit; N Name Search: 1"), "{s}");
        keys(&mut wp, "5");
        assert!(screen(&wp).contains("Format: Edit Paper Definition") && screen(&wp).contains("8 - Labels"), "{}", screen(&wp));
    }
}
