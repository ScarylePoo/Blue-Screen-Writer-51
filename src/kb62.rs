//! The Keyboard Layout list of the 6.x interface: the keyboards in a box,
//! the choices beside it as 6.2 numbers them (1 Select, 2 Create, 3 Edit,
//! 4 Delete, 5 Copy, 6 Rename, 7 Map, N Name Search), and the boxes Edit
//! Keyboard and Keyboard Map behind 3 and 7.  Edit Keyboard as 6.2 has it
//! (1 Create, 2 Edit, 3 Delete Mapping, N Key Name Search; M Move is this
//! program's own), over the whole screen; its keys are edited in the boxes
//! of `kbkey62` (Create Key, Edit Key, Keyboard Commands, Name Search).

use super::*;
use crate::dlg;

#[path = "kbkey62.rs"]
mod kbkey62;

/// The choices: key, label, the key of 5.1 that does it.
const CHOICES: [(char, &str, char); 10] = [
    ('1', "~Select", '1'),
    ('2', "~Create...", '4'),
    ('3', "~Edit...", '7'),
    ('4', "~Delete", '2'),
    ('5', "Cop~y...", '5'),
    ('6', "~Rename...", '3'),
    ('7', "~Map...", '8'),
    ('O', "~Original", '6'),
    ('A', "~Alternate (built in)", 'a'),
    ('N', "~Name Search", 'n'),
];

/// Key Name Search: no key of 5.1 does it.
pub(super) const KEY_SEARCH: char = '\u{e}';

/// Edit Keyboard: key, label, its place (column, line) in the box; M Move
/// is this program's own, in a column of its own beside those of 6.2.
const EDIT: [(char, &str, char); 5] = [
    ('1', "~Create...", '1'),
    ('2', "~Edit...", '2'),
    ('3', "~Delete Mapping", '3'),
    ('N', "Key ~Name Search", KEY_SEARCH),
    ('M', "~Move...", 'M'),
];

/// Where the choices of Edit Keyboard stand: column from the box's left
/// edge, line below the list.
const EDIT_AT: [(usize, usize); 5] = [(4, 0), (4, 1), (25, 0), (25, 1), (47, 0)];

/// Keyboard Map: Create and Edit both open the action of the key.
const MAP: [(char, &str, char); 7] = [
    ('1', "~Create...", '2'),
    ('2', "~Edit...", '2'),
    ('3', "~Delete Mapping", '4'),
    ('K', "~Key...", '1'),
    ('P', "Descri~ption...", '3'),
    ('O', "C~ompose...", '5'),
    ('N', "Key ~Name Search", KEY_SEARCH),
];

fn translate(table: &[(char, &str, char)], i: &Input) -> Option<Input> {
    let Input::Char(c) = i else { return Some(i.clone()) };
    let lc = c.to_ascii_lowercase();
    if lc == '0' || lc == '\u{0}' {
        return Some(i.clone());
    }
    table.iter().find(|(k, l, _)| k.to_ascii_lowercase() == lc || dlg::mnemonic(l) == Some(lc)).map(|c| Input::Char(c.2))
}

/// A key in the 6.x interface: the key of 5.1 that does the same (`None`: no choice).
pub(super) fn key(i: &Input) -> Option<Input> {
    translate(&CHOICES, i)
}

pub(super) fn map_key62(i: &Input) -> Option<Input> {
    translate(&MAP, i)
}

/// What a key does to the focus of a 6.2 box of this file: the list (or
/// the map) first, then its choices, then its buttons.
pub(super) enum Step {
    /// the focus moved
    Moved,
    /// act as if this key had been pressed
    Act(Input),
    /// the key is the box's own (the list's arrows, a letter …)
    Pass,
}

/// Which box: its choices, the keys of those not available now, its buttons.
pub(super) enum Which {
    List,
    Edit,
    Map,
}

fn table(w: &Which) -> &'static [(char, &'static str, char)] {
    match w {
        Which::List => &CHOICES,
        Which::Edit => &EDIT,
        Which::Map => &MAP,
    }
}

fn buttons(w: &Which) -> &'static [Func] {
    match w {
        Which::List => &[Func::Exit],
        _ => &[Func::Exit, Func::Cancel],
    }
}

/// The focus of a box with a list (or map): Tab and Shift-Tab go from the
/// list to the choices and the buttons; the arrows move in the list while
/// it has the focus and from place to place elsewhere; Enter or Space acts
/// on what has the focus (on the list Enter is the list's own).  `off`:
/// the keys of the choices not available now (the focus passes them).
pub(super) fn focus_key(focus: &mut dlg::Focus, w: Which, off: &str, i: &Input) -> Step {
    let t = table(&w);
    let b = buttons(&w);
    let n = 1 + t.len() + b.len();
    let tab = matches!(i, Input::Func(Func::Tab | Func::MarRel));
    if (tab || focus.at != 0) && focus.key(i, n) {
        while (1..=t.len()).contains(&focus.at) && off.contains(t[focus.at - 1].0) {
            focus.key(i, n);
        }
        return Step::Moved;
    }
    if !matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) || focus.at == 0 {
        return Step::Pass;
    }
    match focus.at {
        k if k <= t.len() => Step::Act(Input::Char(t[k - 1].0)),
        k => Step::Act(Input::Func(b[(k - 1 - t.len()).min(b.len() - 1)])),
    }
}

/// The place of the first button of the box (after the list and the choices).
pub(super) fn first_button(w: Which) -> usize {
    1 + table(&w).len()
}

impl KbEdit {
    /// A key in Edit Keyboard of the 6.2 interface.
    pub(super) fn input62(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let st = self.st.clone();
        let (n, idx) = (st.borrow().defs.len(), st.borrow().sel);
        // Tab and the arrows move the focus, Enter or Space acts on it
        let off = if idx >= n { "23M" } else { "" };
        match focus_key(&mut self.focus62, Which::Edit, off, i) {
            Step::Moved => return Outcome::Keep,
            Step::Act(k) => return self.input62(wp, &k),
            Step::Pass => {}
        }
        let choice = match i {
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                match EDIT.iter().find(|(k, l, _)| k.to_ascii_lowercase() == lc || dlg::mnemonic(l) == Some(lc)) {
                    Some(e) => Some(e.2),
                    None => return Outcome::Keep,
                }
            }
            // (Enter on the list: Edit, the choice marked with →)
            Input::Func(Func::Enter) => Some('2'),
            _ => None,
        };
        let has = idx < n;
        match (choice, i) {
            (Some('1'), _) => return Outcome::Push(kbkey62::EditKey::create(&st)),
            (Some('2'), _) if has => return Outcome::Push(kbkey62::EditKey::edit(&st, idx)),
            (Some('3'), _) if has => {
                let q = format!("Delete mapping for {}", kbkey62::label62(&st.borrow().defs[idx].key));
                return Outcome::Push(YesNo::new(&q, false, move |_wp, yes| {
                    if yes {
                        let mut b = st.borrow_mut();
                        if idx < b.defs.len() {
                            b.defs.remove(idx);
                            b.sel = b.sel.min(b.defs.len().saturating_sub(1));
                            b.modified = true;
                        }
                    }
                    None
                }));
            }
            (Some(KEY_SEARCH), _) => {
                return Outcome::Push(kbkey62::key_box("Name Search", move |wp, key| {
                    let mut b = st.borrow_mut();
                    match b.defs.iter().position(|d| d.key == key) {
                        Some(k) => b.sel = k,
                        None => wp.flash(&format!("{} is not in this keyboard (it has its original action)", kbkey62::label62(&key))),
                    }
                    None
                }));
            }
            // Move (this program's own): the mapping goes to the key pressed
            (Some('M'), _) if has => {
                return Outcome::Push(kbkey62::key_box("Move", move |wp, key| {
                    let mut b = st.borrow_mut();
                    if !crate::wpk::storable(&key, b.v6) {
                        wp.flash(&crate::wpk::not_storable(&key));
                        return None;
                    }
                    if b.defs.iter().any(|d| d.key == key) {
                        wp.flash(&format!("ERROR: {} is already in the keyboard -- delete its mapping first", kbkey62::label62(&key)));
                        return None;
                    }
                    if let Some(d) = b.defs.get_mut(idx) {
                        d.key = key;
                        b.modified = true;
                    }
                    None
                }));
            }
            (_, Input::Func(Func::Down)) => st.borrow_mut().sel = (idx + 1).min(n.saturating_sub(1)),
            (_, Input::Func(Func::Up)) => st.borrow_mut().sel = idx.saturating_sub(1),
            (_, Input::Func(Func::PgDn | Func::ScreenDown)) => st.borrow_mut().sel = (idx + 10).min(n.saturating_sub(1)),
            (_, Input::Func(Func::PgUp | Func::ScreenUp)) => st.borrow_mut().sel = idx.saturating_sub(10),
            (_, Input::Func(Func::Home)) => st.borrow_mut().sel = 0,
            (_, Input::Func(Func::End)) => st.borrow_mut().sel = n.saturating_sub(1),
            (_, Input::Func(Func::Exit)) => return if save(wp, &st) { Outcome::Close } else { Outcome::Keep },
            (_, Input::Func(Func::Cancel | Func::Esc)) => {
                if st.borrow().modified {
                    // (6.2 asks, No first)
                    return Outcome::Push(YesNo::new("Cancel changes?", false, move |wp, yes| {
                        if yes {
                            wp.screens.pop();
                        }
                        None
                    }));
                }
                return Outcome::Close;
            }
            _ => {}
        }
        Outcome::Keep
    }

    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let s = self.st.borrow();
        // (as 6.2: the box takes the whole screen between the menu bar and
        // the status line; the boxes it was opened from are not seen)
        let (w, h) = (80.min(g.cols), 23.min(g.rows.saturating_sub(2)));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Edit Keyboard");
        g.text(x + 4, y + 2, &format!("Name:  {}", name_of(&s.path)), dlg::BOX);
        let (lx, lw, vis) = (x + 2, w.saturating_sub(4), h.saturating_sub(12).max(1));
        if lw < 50 {
            return;
        }
        dlg::inner(g, lx, y + 4, lw, vis + 2, "");
        for (cx, t) in [(2, "Key"), (16, "Action"), (44, "Description")] {
            g.text(lx + cx, y + 4, t, dlg::BOX);
        }
        let bar = lx + lw - 2;
        g.put(bar - 1, y + 4, '┬', dlg::BOX);
        g.put(bar - 1, y + 5 + vis, '┴', dlg::BOX);
        for r in 0..vis {
            g.put(bar - 1, y + 5 + r, '│', dlg::BOX);
        }
        let start = s.sel.saturating_sub(vis.saturating_sub(1));
        for (k, d) in s.defs.iter().enumerate().skip(start).take(vis) {
            let row = y + 5 + k - start;
            let st = if k == s.sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, lx + 1, bar - 1, ' ', st);
            let dr = kbkey62::Draft::of(d, s.v6);
            g.text(lx + 1, row, &kbkey62::label62(&d.key).chars().take(14).collect::<String>(), st);
            g.text(lx + 16, row, &dr.column(s.v6).chars().take(27).collect::<String>(), st);
            g.text(lx + 44, row, &d.desc.chars().take(bar.saturating_sub(lx + 46)).collect::<String>(), st);
            wp.hit(row, lx + 1, bar - 1, HitAction::Select(k));
        }
        kbkey62::scrollbar(g, bar, y + 5, vis, start, s.defs.len());
        // no key in the list: only Create and the search
        let none = s.sel >= s.defs.len();
        let f = self.focus62;
        let cy = y + 7 + vis;
        for (r, ((key, label, _), (cx, line))) in EDIT.iter().zip(EDIT_AT).enumerate() {
            if none && "23M".contains(*key) {
                dlg::choice_off(g, x + cx, cy + line, *key, label);
                if *key == '2' {
                    g.put(x + cx + 2, cy + line, '→', dlg::dim());
                }
            } else {
                dlg::choice_focus(wp, g, x + cx, cy + line, *key, label, *key == '2', f.is(1 + r));
            }
        }
        let ok = first_button(Which::Edit);
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, f.is(ok), f.is(ok + 1), Input::Func(Func::Exit)) + 8;
        g.cursor = Some(match f.at {
            0 => (lx + 1, y + 5 + s.sel.min(s.defs.len().saturating_sub(1)) - start.min(s.sel)),
            k if k < ok => (x + EDIT_AT[k - 1].0 + 3, cy + EDIT_AT[k - 1].1),
            k => (if k == ok { x + w - 19 } else { b + 3 }, y + h - 2),
        });
        #[cfg(test)]
        dlg::note_answers("Edit Keyboard", EDIT.iter().map(|(k, l, _)| dlg::answer(*k, l)).collect(), vec!['1', '2', 'N', 'M']);
    }
}

impl KbMap {
    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let s = self.st.borrow();
        let (w, h) = (78.min(g.cols), 21);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Keyboard Map");
        g.text(x + 3, y + 1, &format!("Name:  {}", name_of(&s.path)), dlg::BOX);
        g.text(x + w - 36, y + 1, "C = Command    M = Macro", dlg::BOX);
        let (srow, scol) = self.at();
        let mut cursor = None;
        for (r, (_, ctrl, alt, keys)) in MAP_ROWS.iter().enumerate() {
            let row = y + 2 + 3 * r;
            g.text(x + 3, row, if *alt { "Alt Key" } else if *ctrl { "Ctrl Key" } else { "Key" }, dlg::BOX);
            g.text(x + 3, row + 1, "Action", dlg::BOX);
            for (c, ch) in keys.chars().enumerate() {
                let cx = x + 13 + c;
                let key = map_key(r, c).unwrap();
                let def = s.defs.iter().find(|d| d.key == key);
                let sel = (r, c) == (srow, scol);
                g.put(cx, row, ch, if sel { dlg::SEL } else { dlg::BOX });
                g.put(cx, row + 1, def_char(def, s.v6, &key), if def.is_some() { dlg::MN } else { dlg::BOX });
                wp.hit(row, cx, cx + 1, HitAction::Select(r * 100 + c));
                wp.hit(row + 1, cx, cx + 1, HitAction::Select(r * 100 + c));
                if sel {
                    cursor = Some((cx, row));
                }
            }
        }
        // the key of the cursor
        let und = dlg::BOX.flags(F_UNDER);
        for (cx, t) in [(3, "Key"), (18, "Action"), (36, "Description")] {
            g.text(x + cx, y + 16, t, und);
        }
        if let Some(key) = map_key(srow, scol) {
            g.text(x + 3, y + 17, &key_label(&key), dlg::BOX);
            if let Some(d) = s.defs.iter().find(|d| d.key == key) {
                g.text(x + 18, y + 17, &action_text(d).chars().take(16).collect::<String>(), dlg::BOX);
                g.text(x + 36, y + 17, &d.desc.chars().take(w.saturating_sub(38)).collect::<String>(), dlg::BOX);
            } else if let Some(n) = original_name(s.v6, &key) {
                g.text(x + 18, y + 17, &n.chars().take(16).collect::<String>(), dlg::BOX);
                g.text(x + 36, y + 17, "(original)", dlg::BOX);
            }
        }
        let f = self.focus62;
        let mut c = x + 2;
        for (k, (key, label, _)) in MAP.iter().enumerate() {
            let row = y + 18 + k / 5;
            if k == 5 {
                c = x + 2;
            }
            if f.is(1 + k) {
                cursor = Some((c + 3, row));
            }
            c = dlg::choice_focus(wp, g, c, row, *key, label, false, f.is(1 + k)) + 2;
        }
        let ok = first_button(Which::Map);
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, f.is(ok), f.is(ok + 1), Input::Func(Func::Exit)) + 8;
        if f.at >= ok {
            cursor = Some((if f.at == ok { x + w - 19 } else { b + 3 }, y + h - 2));
        }
        g.cursor = cursor;
    }
}

impl KeyboardList {
    pub(super) fn draw62(&self, wp: &Wp, g: &mut Grid) {
        let files = self.files.borrow();
        let (w, h) = (66.min(g.cols), 16);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, "Keyboard Layout");
        // the list
        let (lx, lw, vis) = (x + 2, w - 31, h - 5);
        for r in 0..vis + 2 {
            let (a, m, b) = if r == 0 { ('┌', '─', '┐') } else if r == vis + 1 { ('└', '─', '┘') } else { ('│', ' ', '│') };
            g.fill_row(y + 1 + r, lx, lx + lw, m, dlg::BOX);
            g.put(lx, y + 1 + r, a, dlg::BOX);
            g.put(lx + lw - 1, y + 1 + r, b, dlg::BOX);
        }
        let start = self.sel.get().saturating_sub(vis.saturating_sub(1));
        for (k, f) in files.iter().enumerate().skip(start).take(vis) {
            let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let mark = if wp.settings.keyboard.as_ref() == Some(f) { '*' } else { ' ' };
            let row = y + 2 + k - start;
            let st = if k == self.sel.get() { dlg::SEL } else { dlg::BOX };
            g.fill_row(row, lx + 1, lx + lw - 1, ' ', st);
            g.text(lx + 1, row, &format!("{mark}{}", name.chars().take(lw - 4).collect::<String>()), st);
            wp.hit(row, lx + 1, lx + lw - 1, HitAction::Select(k));
        }
        if files.is_empty() {
            g.text(lx + 2, y + 2, "No .WPK keyboard files yet", dlg::BOX);
        }
        // where the chosen keyboard is, or which built-in one is in use
        let note = match (self.selected(), &wp.settings.keyboard, wp.settings.alternate_keys) {
            (Some(p), _, _) => p.parent().map(|d| d.display().to_string()).unwrap_or_default(),
            (None, None, true) => "Alternate keyboard in use".into(),
            _ => String::new(),
        };
        g.text(x + 3, y + h - 2, &note.chars().take(w - 16).collect::<String>(), dlg::BOX);
        // the choices
        let cx = lx + lw + 3;
        // no keyboard file: nothing to edit, delete, copy, rename or map
        let none = self.selected().is_none();
        let f = self.focus62;
        for (r, (key, label, _)) in CHOICES.iter().enumerate() {
            if none && "34567".contains(*key) {
                dlg::choice_off(g, cx, y + 2 + r, *key, label);
                continue;
            }
            dlg::choice_focus(wp, g, cx, y + 2 + r, *key, label, r == 0, f.is(1 + r));
        }
        let close = first_button(Which::List);
        dlg::button(wp, g, x + w - 10, y + h - 2, "Close", f.is(close), Input::Func(Func::Exit));
        g.cursor = Some(match f.at {
            0 => (lx + 1, y + 2 + self.sel.get() - start.min(self.sel.get())),
            k if k < close => (cx + 3, y + 1 + k),
            _ => (x + w - 9, y + h - 2),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    /// The list in the 6.2 interface, with the keyboards ALPHA and BETA.
    fn list(name: &str) -> (Wp, PathBuf) {
        let dir = std::env::temp_dir().join(format!("bsw51-kb62-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for n in ["ALPHA.WPK", "BETA.WPK"] {
            std::fs::write(dir.join(n), crate::wpk::encode(&[])).unwrap();
        }
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.macro_dirs = vec![dir.clone()];
        files_changed();
        let l = KeyboardList::new(&wp);
        wp.push(Box::new(l));
        (wp, dir)
    }

    /// Does the choice `label` on the screen have its number and letter
    /// marked (available), or is it all dim?
    fn marked(wp: &Wp, label: &str) -> bool {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let rows: Vec<String> = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect()).collect();
        let (y, line) = rows.iter().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label}"));
        let x = line[..line.find(label).unwrap()].chars().count();
        (x..x + label.chars().count()).any(|c| g.cells[y * g.cols + c].fg == crate::dlg::MN.fg)
    }

    fn key(wp: &mut Wp, c: char) {
        wp.input(Input::Char(c));
    }

    #[test]
    fn the_box_and_numbers_of_6_2() {
        let (mut wp, dir) = list("box");
        let s = screen(&wp);
        for w in ["═ Keyboard Layout ═", "ALPHA.WPK", "BETA.WPK", "1.→Select", "2. Create...", "3. Edit...", "4. Delete", "5. Copy...", "6. Rename...", "7. Map...", "O. Original", "A. Alternate (built in)", "N. Name Search", " Close "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // each number does what it names
        for (k, want) in [('2', "Keyboard Filename"), ('3', "═ Edit Keyboard ═"), ('4', "Delete ALPHA.WPK?"), ('5', "Copy to"), ('6', "New name"), ('7', "═ Keyboard Map ═"), ('n', "Name search"), ('c', "Keyboard Filename"), ('d', "Delete ALPHA.WPK?"), ('r', "New name")] {
            let (mut wp, dir) = list("each");
            key(&mut wp, k);
            assert!(screen(&wp).contains(want), "{k}: no \"{want}\" in\n{}", screen(&wp));
            let _ = std::fs::remove_dir_all(&dir);
        }
        assert!(["3. Edit...", "4. Delete", "5. Copy...", "6. Rename...", "7. Map..."].iter().all(|l| marked(&wp, l)));
        // 8 is no choice of 6.2; 4 deletes, 1 selects, O is the original keyboard again
        key(&mut wp, '8');
        assert!(screen(&wp).contains("═ Keyboard Layout ═"));
        key(&mut wp, '4');
        key(&mut wp, 'y');
        assert!(!dir.join("ALPHA.WPK").exists() && screen(&wp).contains("═ Keyboard Layout ═") && !screen(&wp).contains("ALPHA.WPK"), "{}", screen(&wp));
        key(&mut wp, '1');
        assert_eq!(wp.settings.keyboard, Some(dir.join("BETA.WPK")));
        // (the settings were applied again: back to what this test set)
        crate::dlg::set(true);
        wp.macro_dirs = vec![dir.clone()];
        let l = KeyboardList::new(&wp);
        wp.push(Box::new(l));
        assert!(screen(&wp).contains("*BETA.WPK"), "{}", screen(&wp));
        key(&mut wp, 'o');
        assert_eq!(wp.settings.keyboard, None);
        // the mouse: a choice, and Close
        // no keyboard file: only Select, Create, Original, Alternate, Search
        let (mut wp0, dir0) = list("none");
        for n in ["ALPHA.WPK", "BETA.WPK"] {
            let _ = std::fs::remove_file(dir0.join(n));
        }
        files_changed();
        wp0.screens.pop();
        let l = KeyboardList::new(&wp0);
        wp0.push(Box::new(l));
        assert!(screen(&wp0).contains("No .WPK keyboard files yet"), "{}", screen(&wp0));
        for (w, on) in [("1.→Select", true), ("2. Create...", true), ("3. Edit...", false), ("4. Delete", false), ("5. Copy...", false), ("6. Rename...", false), ("7. Map...", false), ("O. Original", true), ("N. Name Search", true)] {
            assert_eq!(marked(&wp0, w), on, "{w}");
        }
        let _ = std::fs::remove_dir_all(&dir0);
        let (mut wp, dir2) = list("mouse");
        let click = |wp: &mut Wp, label: &str| {
            let s = screen(wp);
            let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap();
            wp.mouse(crate::ui::MouseKind::Down, line[..line.find(label).unwrap()].chars().count() + 1, row);
        };
        click(&mut wp, "BETA.WPK");
        click(&mut wp, "6. Rename...");
        assert!(screen(&wp).contains("New name") && screen(&wp).contains("BETA"), "{}", screen(&wp));
        wp.input(Input::Func(Func::Cancel));
        click(&mut wp, " Close ");
        assert!(!wp.has_screens());
        // 5.1 is what it was
        crate::dlg::set(false);
        let l = KeyboardList::new(&wp);
        wp.push(Box::new(l));
        assert!(screen(&wp).contains("1 Select; 2 Delete; 3 Rename; 4 Create; 5 Copy; 6 Original;") && screen(&wp).contains("Setup: Keyboard Layout"), "{}", screen(&wp));
        for d in [dir, dir2] {
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// The background of the cell where `w` begins on the screen.
    fn bg(wp: &Wp, w: &str) -> crate::grid::Rgb {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let s = screen(wp);
        let (r, line) = s.lines().enumerate().find(|(_, l)| l.contains(w)).unwrap_or_else(|| panic!("no {w} in\n{s}"));
        g.cells[r * g.cols + line[..line.find(w).unwrap()].chars().count()].bg
    }

    /// Round 2.0.6: the focus of the Keyboard Layout box starts on the
    /// list (its arrows move the bar); Tab goes to the choices and Close,
    /// Enter or Space does what has it; the file prompts have File List.
    #[test]
    fn the_keyboard_boxes_have_a_focus() {
        let sel = crate::dlg::SEL.bg;
        let (mut wp, dir) = list("focus");
        wp.input(Input::Func(Func::Down));
        assert_eq!(bg(&wp, "BETA.WPK"), sel, "Down moves in the list");
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, "Select"), sel, "{}", screen(&wp));
        wp.input(Input::Func(Func::Down));
        assert_eq!(bg(&wp, "Create..."), sel);
        // 2 Create by Enter: the file prompt box
        wp.input(Input::Func(Func::Enter));
        let s = screen(&wp);
        for w in ["═ Keyboard Filename ═", "File List... F5", "QuickList... F6"] {
            assert!(s.contains(w), "no {w} in\n{s}");
        }
        wp.input(Input::Func(Func::Cancel));
        // Shift-Tab back to the list, and once more: Close; Space closes
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::MarRel));
        assert_eq!(bg(&wp, " Close "), sel, "{}", screen(&wp));
        key(&mut wp, ' ');
        assert!(!wp.has_screens());
        // Enter on the list selects the keyboard under the bar
        let l = KeyboardList::new(&wp);
        wp.push(Box::new(l));
        wp.input(Input::Func(Func::Down));
        wp.input(Input::Func(Func::Enter));
        assert_eq!(wp.settings.keyboard, Some(dir.join("BETA.WPK")));
        crate::dlg::set(true);
        let _ = std::fs::remove_dir_all(&dir);
        // Edit Keyboard: Tab to its choices, past those without a key; OK by Tab
        let (mut wp, p) = boxed(false);
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, "Create..."), sel);
        wp.input(Input::Func(Func::MarRel));
        wp.input(Input::Func(Func::MarRel));
        assert_eq!(bg(&wp, " Cancel "), sel, "{}", screen(&wp));
        wp.input(Input::Func(Func::MarRel));
        assert_eq!(bg(&wp, " OK "), sel);
        // Retrieve Macro (in Edit Key, under 5 Macro): a file prompt box
        let (mut wp2, _) = boxed(false);
        for c in "252".chars() {
            key(&mut wp2, c);
        }
        assert!(screen(&wp2).contains("═ Retrieve Macro ═") && screen(&wp2).contains("File List... F5"), "{}", screen(&wp2));
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
        // Keyboard Map: the arrows move on the map, Tab goes to the choices
        let (mut wp, _) = boxed(true);
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Tab));
        assert_eq!(bg(&wp, "Create..."), sel, "{}", screen(&wp));
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Right));
        assert_eq!(bg(&wp, "Delete Mapping"), sel);
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        crate::dlg::set(false);
    }

    fn defs() -> Vec<KeyDef> {
        let alt = |c: char| KeyIn { k: K::Char(c), m: Mods { alt: true, ..Default::default() } };
        vec![KeyDef::new(alt('q'), vec![b'@' as u16], "at"), KeyDef::new(alt('w'), vec![b'h' as u16, b'i' as u16], "greeting")]
    }

    fn click(wp: &mut Wp, label: &str) {
        let s = screen(wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains(label)).unwrap_or_else(|| panic!("no {label} in\n{s}"));
        wp.mouse(crate::ui::MouseKind::Down, line[..line.find(label).unwrap()].chars().count() + 1, row);
    }

    /// Edit Keyboard (or Keyboard Map) of X.WPK in the 6.2 interface.
    fn boxed(map: bool) -> (Wp, PathBuf) {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(true);
        // (a folder of its own for every test: the tests run side by side, each on its thread, and each removes its folder)
        let t: String = format!("{:?}", std::thread::current().id()).chars().filter(|c| c.is_ascii_digit()).collect();
        let p = std::env::temp_dir().join(format!("bsw51-kb62-{}-{map}-{t}", std::process::id())).join("X.WPK");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let mut wp = Wp::new(80, 25);
        wp.push(if map { KbMap::open(&p, defs()) } else { KbEdit::open(&p, defs()) });
        (wp, p)
    }

    #[test]
    fn the_edit_keyboard_box_of_6_2() {
        let (mut wp, p) = boxed(false);
        let s = screen(&wp);
        for w in ["═ Edit Keyboard ═", "Name:  X", "Key", "Action", "Description", "Alt+Q", "greeting", "1. Create...", "2.→Edit...", "3. Delete Mapping", "N. Key Name Search", "M. Move...", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // Description, Save and Retrieve Macro are in Edit Key (as in 6.2)
        assert!(!s.contains("Description...") && !s.contains("Save as Macro") && !s.contains("Retrieve Macro"), "{s}");
        // each number does what it names
        for (k, want) in [('1', "═ Create Key ═"), ('2', "═ Edit Key ═"), ('3', "Delete mapping for Alt+Q"), ('m', "═ Move ═"), ('n', "═ Name Search ═"), ('c', "═ Create Key ═"), ('e', "═ Edit Key ═"), ('d', "Delete mapping for")] {
            let (mut wp, _) = boxed(false);
            key(&mut wp, k);
            assert!(screen(&wp).contains(want), "{k}: no \"{want}\" in\n{}", screen(&wp));
        }
        assert!(["Edit...", "Delete Mapping", "Move..."].iter().all(|l| marked(&wp, l)));
        // 4 to 7 are no choices of 6.2; 3 deletes the mapping of the bar (asked); OK writes the file
        for k in "4567".chars() {
            key(&mut wp, k);
        }
        assert!(screen(&wp).contains("═ Edit Keyboard ═") && screen(&wp).contains("Alt+Q"), "{}", screen(&wp));
        key(&mut wp, '3');
        key(&mut wp, 'y');
        assert!(!screen(&wp).contains("Alt+Q") && screen(&wp).contains("Alt+W"), "{}", screen(&wp));
        // with no key left only Create and the search are available
        let (mut wp1, _) = boxed(false);
        for _ in 0..2 {
            key(&mut wp1, '3');
            key(&mut wp1, 'y');
        }
        for (w, on) in [("Create...", true), ("Edit...", false), ("Delete Mapping", false), ("Move...", false), ("Key Name Search", true)] {
            assert_eq!(marked(&wp1, w), on, "{w}");
        }
        // the mouse: a key of the list, a choice, OK
        let (mut wp, p2) = boxed(false);
        click(&mut wp, "greeting");
        click(&mut wp, "3. Delete Mapping");
        key(&mut wp, 'y');
        click(&mut wp, " OK ");
        assert!(!wp.has_screens());
        let left = crate::wpk::read_defs(&std::fs::read(&p2).unwrap()).unwrap();
        assert!(left.len() == 1 && left[0].desc == "at", "{left:?}");
        // 5.1 is what it was
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        wp.push(KbEdit::open(&p, defs()));
        assert!(screen(&wp).contains("1 Action; 2 Dscrptn; 3 Original; 4 Create; 5 Move; Macro: 6 Save; 7 Retrieve: 0") && screen(&wp).contains("Keyboard: Edit"), "{}", screen(&wp));
        key(&mut wp, '3');
        assert!(!screen(&wp).contains("Alt-Q"));
        for d in [p, p2] {
            let _ = std::fs::remove_dir_all(d.parent().unwrap());
        }
    }

    #[test]
    fn the_keyboard_map_box_of_6_2() {
        let (mut wp, p) = boxed(true);
        let s = screen(&wp);
        for w in ["═ Keyboard Map ═", "Name:  X", "Alt Key", "Ctrl Key", "ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-=", "C = Command", "M = Macro", "1. Create...", "2. Edit...", "3. Delete Mapping", "K. Key...", "P. Description...", "O. Compose...", "N. Key Name Search", " OK ", " Cancel "] {
            assert!(s.contains(w), "no \"{w}\" in\n{s}");
        }
        // the cursor on Alt-Q: its action and description below
        for _ in 0..16 {
            wp.input(Input::Func(Func::Right));
        }
        let s = screen(&wp);
        assert!(s.contains("Alt-Q") && s.lines().any(|l| l.contains('@') && l.contains("at")), "{s}");
        for (k, want) in [('1', "Key: Action"), ('2', "Key: Action"), ('k', "Key:"), ('p', "Description"), ('o', "Character"), ('n', "Key:")] {
            let (mut wp, _) = boxed(true);
            key(&mut wp, k);
            assert!(screen(&wp).contains(want), "{k}: no \"{want}\" in\n{}", screen(&wp));
        }
        // 4 and 5 are no choices of 6.2; 3 deletes the mapping
        key(&mut wp, '4');
        key(&mut wp, '5');
        assert!(screen(&wp).lines().any(|l| l.contains('@') && l.contains("at")), "{}", screen(&wp));
        key(&mut wp, '3');
        assert!(!screen(&wp).lines().any(|l| l.contains('@') && l.contains("at")), "{}", screen(&wp));
        // the mouse: a key of the map (W of the Alt row), then a choice
        let (mut wp, p2) = boxed(true);
        let s = screen(&wp);
        let (row, line) = s.lines().enumerate().find(|(_, l)| l.contains("Alt Key")).unwrap();
        let col = line[..line.find("ABCDEF").unwrap()].chars().count() + 22;
        wp.mouse(crate::ui::MouseKind::Down, col, row);
        assert!(screen(&wp).contains("greeting"), "{}", screen(&wp));
        click(&mut wp, "3. Delete Mapping");
        click(&mut wp, " OK ");
        let left = crate::wpk::read_defs(&std::fs::read(&p2).unwrap()).unwrap();
        assert!(left.len() == 1 && left[0].desc == "at", "{left:?}");
        // 5.1 is what it was
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        wp.push(KbMap::open(&p, defs()));
        assert!(screen(&wp).contains("1 Key; 2 Macro; 3 Description; 4 Original; 5 Compose: 0") && screen(&wp).contains("Keyboard: Map"), "{}", screen(&wp));
        for d in [p, p2] {
            let _ = std::fs::remove_dir_all(d.parent().unwrap());
        }
    }
}
