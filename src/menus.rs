//! Function-key menus: Font, Format, Setup, Date, Help, Compose, Print…

use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};
use std::rc::Rc;

pub fn not_yet(wp: &mut Wp, what: &str) {
    wp.flash(&format!("{what} — not available yet in this version"));
}

// ================================================================== Font

pub fn font_menu(wp: &mut Wp) {
    if crate::dlg::on() {
        let d = crate::dlg_font::FontDialog::new(wp);
        wp.push(Box::new(d));
        return;
    }
    let block = wp.ed_ref().block_anchor.is_some();
    // (behind 5.1's choices: Hidden Text and Drop Cap of 6.x)
    let items: &[&str] = if block {
        &["~Size", "~Appearance", "~Hidden Text"]
    } else {
        &["~Size", "~Appearance", "~Normal", "Base ~Font", "Print ~Color", "~Other"]
    };
    wp.push(MenuLine::new(items, move |wp, k| match k {
        0 => Some(size_menu()),
        1 => Some(appearance_menu()),
        2 if block => {
            crate::extras::hidden_toggle(wp);
            None
        }
        5 => Some(crate::extras::font_other_screen(wp)),
        2 => {
            normal_attrs(wp);
            None
        }
        3 => Some(base_font_screen(wp)),
        _ => Some(crate::pcolor::screen(wp)),
    }));
}

pub(crate) fn apply_attr(wp: &mut Wp, a: Attr) {
    if wp.ed_ref().block_anchor.is_some() {
        wp.attr_block(a);
    } else {
        wp.ed().toggle_attr(a);
    }
    wp.after_edit();
}

fn size_menu() -> Box<dyn Screen> {
    let mut m = MenuLine::new(
        &["Su~prscpt", "Su~bscpt", "~Fine", "~Small", "~Large", "~Vry Large", "~Ext Large"],
        |wp, k| {
            let a = [Attr::Superscript, Attr::Subscript, Attr::Fine, Attr::Small, Attr::Large, Attr::VeryLarge, Attr::ExtraLarge][k];
            apply_attr(wp, a);
            None
        },
    );
    m.prefix = String::new();
    m
}

fn appearance_menu() -> Box<dyn Screen> {
    MenuLine::new(
        &["~Bold", "~Undln", "~Dbl Und", "~Italc", "~Outln", "Sh~adw", "Sm ~Cap", "~Redln", "~Stkout"],
        |wp, k| {
            let a = [
                Attr::Bold,
                Attr::Underline,
                Attr::DblUnderline,
                Attr::Italic,
                Attr::Outline,
                Attr::Shadow,
                Attr::SmallCaps,
                Attr::Redline,
                Attr::Strikeout,
            ][k];
            apply_attr(wp, a);
            None
        },
    )
}

/// Ctrl-F8, 3 Normal: move past every off code / end all attributes.
pub(crate) fn normal_attrs(wp: &mut Wp) {
    let e = wp.ed();
    loop {
        match e.doc.els.get(e.cursor) {
            Some(El::Code(Code::AttrOff(_))) => e.cursor += 1,
            _ => break,
        }
    }
    let on = e.doc.attrs_at(e.cursor);
    for a in on.iter() {
        e.insert_code(Code::AttrOff(a));
    }
    // and re-open them after the cursor so following text keeps formatting
    let c = e.cursor;
    let mut idx = c;
    for a in on.iter() {
        e.doc.els.insert(idx, El::Code(Code::AttrOn(a)));
        idx += 1;
    }
    e.relayout();
}

pub(crate) fn base_font_screen(wp: &mut Wp) -> Box<dyn Screen> {
    let cur = wp.ed_ref().format_state_at(wp.ed_ref().cursor).font;
    Box::new(crate::fonts::FontList::new(cur))
}

// ================================================================ Format

type ValFn = Rc<dyn Fn(&Wp) -> Vec<String>>;
type ApplyFn = Rc<dyn Fn(&mut Wp, Vec<String>)>;

pub enum Edit {
    /// Values typed in place (one per sub-row).
    Fields(ApplyFn),
    YesNo(Rc<dyn Fn(&mut Wp, bool)>),
    Choice(Vec<&'static str>, Rc<dyn Fn(&mut Wp, usize)>),
    Sub(Rc<dyn Fn(&mut Wp) -> Box<dyn Screen>>),
    /// Leave the menus and do something in the document (e.g. open the
    /// Initial Codes editing screen).
    Action(Rc<dyn Fn(&mut Wp)>),
    None,
}

pub struct Item {
    pub key: char,
    pub labels: Vec<&'static str>,
    pub value: ValFn,
    pub edit: Edit,
}

pub struct Form {
    pub title: String,
    pub items: Vec<Item>,
    /// (item, current sub-field, buffers)
    editing: Option<(usize, usize, Vec<String>, bool)>,
    /// The place of the cursor in the value being typed (characters from
    /// its start; None: at its end).  The arrows, Home and End move it.
    caret: Option<usize>,
    choice: Option<usize>,
    pub footer: String,
    /// Screen column of the values (WP: 44 on most Format screens).
    pub value_col: usize,
    /// The first label of an item with several is a heading without a
    /// value of its own (Table Options: Spacing Between Text and Lines).
    pub headings: bool,
    /// The 6.x box: the item with the focus (Tab and the arrows move it,
    /// Enter acts on it); the number of items = the Close button, where
    /// 6.2 starts.
    pub focus: usize,
    /// The 6.x box: the choice with the focus in the list of choices.
    choice_focus: usize,
    /// The 6.x box has OK and Cancel (as 6.2's Mouse box) instead of
    /// Close: Cancel (Esc) calls this to put back what the box changed.
    pub cancel: Option<Rc<dyn Fn(&mut Wp)>>,
    /// The 6.x box in bands: for an item drawn as a group (`dlg::Part::
    /// Group`), the form it opens, whose items are the group's entries
    /// (their values shown in place, a Yes/No one as a check box).
    pub inline: Vec<(char, Box<Form>)>,
    /// The 6.x box in bands: the group open in place (`dlg::Open`).
    open: Option<crate::dlg::Open>,
    /// The 6.x box in bands: a value of an entry of a group being typed
    /// in place (group key, entry key, what is typed, first key replaces).
    inline_edit: Option<(char, char, String, bool)>,
    /// The 6.x box: items with a spinner (`1.0  ▲▼`): key and the step
    /// the arrows (a click, Up and Down while the value is typed) add.
    pub spin: Vec<(char, f64)>,
    /// The 6.x box in bands: a value among the entries of a group is
    /// typed in place (else the box of the group opens for it).
    pub inline_typed: bool,
    /// The 6.x box in bands: items typed in place (`Edit::Fields`) shown
    /// with a check box, on when their first value is `Yes`; typing
    /// starts on their second line (6.2's Conditional End of Page).
    pub checks: Vec<char>,
    /// The 6.x box: buttons at the left of the bottom row, each pressing
    /// the key of an item the box does not show otherwise (6.2's Text
    /// Columns: Off, Custom Widths...).
    pub buttons: Vec<(char, &'static str)>,
    /// The 6.x box was left by its Cancel (the key, Enter or Space on the
    /// button, a click): the wrappers that act when it closes ask this.
    cancelled: bool,
    /// The 6.x box: the column of the values from the left frame line, as
    /// 6.2 has it (None: one after the longest label).
    pub value_col62: Option<usize>,
    /// The 5.1 interface: a key that is no choice is ignored here, not
    /// leaving as Space (the screens of this program's own that put their
    /// settings in when they are left: a stray key would put them in).
    pub strays_kept: bool,
    /// The 6.x box: the values that are directories (item, line of it).
    /// With any the box has the buttons `Directory Tree... F8` and
    /// `QuickList... F6`, as 6.2's boxes under Location of Files.
    pub dirs: Vec<(char, usize)>,
    /// The other values that are names of files or directories (item, line
    /// of it): in these and in `dirs` Shift-Ins and Ctrl-V paste.
    pub files: Vec<(char, usize)>,
    /// These two buttons were drawn (a narrow screen has no room for
    /// them): only then they are places of the focus.
    dirs_drawn: std::cell::Cell<bool>,
}

impl Form {
    pub fn new(title: &str, items: Vec<Item>) -> Box<Form> {
        // Setup, Display: the 5.1 menus without the choices from 6.x
        let items: Vec<Item> = items.into_iter().filter(|it| !crate::dlg::hidden(title, it.key)).collect();
        Box::new(Form { title: title.into(), items, editing: None, caret: None, choice: None, footer: "Selection: 0".into(), value_col: 44, headings: false, focus: usize::MAX, choice_focus: 0, cancel: None, inline: Vec::new(), open: None, inline_edit: None, spin: Vec::new(), inline_typed: false, checks: Vec::new(), buttons: Vec::new(), cancelled: false, value_col62: None, strays_kept: false, dirs: Vec::new(), files: Vec::new(), dirs_drawn: std::cell::Cell::new(true) })
    }
}

impl Form {
    /// Was the box left by its Cancel (6.x: the key, or Enter, Space or a
    /// click on the button)?
    pub fn cancelled(&self) -> bool {
        self.cancelled
    }

    /// The item a key (in lower case) takes: its number or letter, else the
    /// mnemonic: the letter after `~`, or the first letter of a label
    /// without one.
    fn item_for(&self, lc: char) -> Option<usize> {
        self.items.iter().position(|it| it.key.to_ascii_lowercase() == lc).or_else(|| {
            self.items.iter().position(|it| {
                it.labels
                    .first()
                    .and_then(|l| match l.split_once('~') {
                        Some((_, rest)) => rest.chars().next(),
                        None => l.chars().find(|c| c.is_alphabetic()),
                    })
                    .map(|c| c.to_ascii_lowercase())
                    == Some(lc)
            })
        })
    }

    /// The 6.x box: would values typed for item `k` change nothing?  They
    /// are what the item shows (a field only tabbed or entered through:
    /// what it shows rounded, `2.17"`, must not take the place of what it is).
    fn unchanged(&self, wp: &Wp, k: usize, vals: &[String]) -> bool {
        crate::dlg::on() && self.items.get(k).is_some_and(|it| (it.value)(wp).iter().map(|v| plain(v)).eq(vals.iter().cloned()))
    }

    /// The 6.x box: the value typed in a field ends (as Enter at its end:
    /// what was typed is kept), a choice list open closes.
    fn end_typing(&mut self, wp: &mut Wp) {
        self.choice = None;
        if let Some((c, e, buf, _)) = self.inline_edit.take() {
            if let Some(Edit::Fields(f)) = self.inline_item(c, e).map(|it| &it.edit) {
                let f = f.clone();
                let was = self.inline_item(c, e).and_then(|it| (it.value)(wp).first().map(|v| v.trim_end_matches("▲▼").trim().to_string()));
                if was.as_deref() != Some(buf.as_str()) {
                    f(wp, vec![buf]);
                    wp.after_edit();
                }
            }
        }
        if let Some((k, _, bufs, _)) = self.editing.take() {
            if let (Edit::Fields(f), false) = (&self.items[k].edit, self.unchanged(wp, k, &bufs)) {
                let f = f.clone();
                f(wp, bufs);
                wp.after_edit();
            }
        }
    }

    /// A value is being typed or a choice is open (Enter belongs to it).
    pub fn busy(&self) -> bool {
        self.editing.is_some() || self.choice.is_some() || self.inline_edit.is_some()
    }

    /// The value being typed is the name of a file or directory.
    fn types_file(&self) -> bool {
        self.editing.as_ref().is_some_and(|(k, s, ..)| {
            let at = (self.items[*k].key, *s);
            self.dirs.contains(&at) || self.files.contains(&at)
        })
    }

    /// The directory F8 and F6 are for: the one being typed, else that of
    /// the item with the focus, else the first; typing in it starts.
    fn dir_field(&mut self, wp: &mut Wp) -> Option<(usize, usize)> {
        if let Some((k, s, _, _)) = &self.editing {
            return Some((*k, *s)).filter(|&(k, s)| self.dirs.contains(&(self.items[k].key, s)));
        }
        let key = self.items.get(self.focus).map(|it| it.key);
        let &(key, s) = self.dirs.iter().find(|d| Some(d.0) == key).or(self.dirs.first())?;
        let k = self.items.iter().position(|it| it.key == key)?;
        self.choose(wp, k);
        let (_, at, _, _) = self.editing.as_mut()?;
        *at = s;
        Some((k, s))
    }

    /// F8 (`tree`) or F6 in a box with directories: what is chosen there
    /// comes back with `take_file`.
    fn pick_dir(&mut self, wp: &mut Wp, tree: bool) -> Outcome {
        let Some((_, s)) = self.dir_field(wp) else { return Outcome::Keep };
        let typed = self.editing.as_ref().map(|e| e.2[s].clone()).unwrap_or_default();
        let dir = crate::setup::typed_dir(wp, &typed).filter(|p| p.is_dir()).unwrap_or_else(|| wp.cwd.clone());
        if !tree {
            return Outcome::Push(crate::quickfinder::quicklist(None, dir));
        }
        Outcome::Push(crate::dirtree::open(
            &dir,
            Box::new(|wp, pick| {
                match pick {
                    crate::dirtree::Pick::Cancel => {}
                    crate::dirtree::Pick::Select(d) => _ = crate::fileprompt::give(wp, &d.display().to_string(), true),
                    crate::dirtree::Pick::Pattern(d) => _ = crate::fileprompt::give(wp, &d.display().to_string(), false),
                }
                Outcome::Close
            }),
        ))
    }

    /// The focus is on OK or Close.
    fn on_ok(&self) -> bool {
        self.focus >= self.items.len() && ![CANCEL_FOCUS, TREE_FOCUS, QUICK_FOCUS].contains(&self.focus)
    }

    /// The step of the spinner of item `k`, if it has one.
    fn spin_of(&self, k: usize) -> Option<f64> {
        self.spin.iter().find(|s| s.0 == self.items[k].key).map(|s| s.1)
    }
}

/// A spinner's value `v` (`1.0`, `0.5"`) moved by `step`: the number with
/// as many decimals as the step has (at least one), what follows it kept.
fn spun(v: &str, step: f64) -> String {
    let t = v.trim();
    let end = t.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',' || c == '-')).unwrap_or(t.len());
    let n: f64 = t[..end].replace(',', ".").parse().unwrap_or(0.0);
    let n = ((n + step) * 100.0).round() / 100.0;
    let n = n.max(step.abs().min(1.0));
    let dec = if (step * 10.0).fract().abs() > 1e-9 { 2 } else { 1 };
    format!("{n:.dec$}{}", &t[end..])
}

/// `HitAction::Select` of the arrows of a spinner (item × 2, + 1 for ▼).
const SPIN_HIT: usize = 1 << 19;

/// The option of a list of radio buttons a typed letter takes in the 6.2
/// interface: the one whose mnemonic (the letter after `~`) it is, else
/// the first whose label (without `~`) starts with it.
pub fn choice_by_letter(opts: &[&str], c: char) -> Option<usize> {
    let lc = c.to_ascii_lowercase();
    opts.iter().position(|o| crate::dlg::mnemonic(o) == Some(lc)).or_else(|| opts.iter().position(|o| o.chars().find(|&ch| ch != '~').map(|f| f.to_ascii_lowercase()) == Some(lc)))
}

/// The options of a choice on the bottom line of the 5.1 interface, each
/// with `~` before the letter that takes it: its first letter, the letter
/// marked in it, or the first one still free (first letters of words, then
/// any; none in a word that starts with a digit, as `80x25`, and none where
/// `~` stands before a sign that is no letter, `~2-inch Line`).
pub fn choice_letters(opts: &[&str]) -> Vec<String> {
    let plain: Vec<Vec<char>> = opts.iter().map(|o| o.chars().filter(|&c| c != '~').collect()).collect();
    let marked: Vec<Option<usize>> = opts.iter().map(|o| o.chars().position(|c| c == '~')).collect();
    let mut at: Vec<Option<usize>> = vec![None; opts.len()];
    let mut taken: Vec<char> = Vec::new();
    for pass in 0..3 {
        for (k, p) in plain.iter().enumerate() {
            if at[k].is_some() {
                continue;
            }
            // (is the word around place `n` one that starts with a letter?)
            let word = |n: usize| (0..=n).rev().take_while(|&i| p[i].is_alphanumeric()).last().is_some_and(|i| p[i].is_alphabetic());
            let places: Vec<usize> = match pass {
                0 => Some(0).filter(|_| marked[k].is_none_or(|m| m == 0)).into_iter().collect(),
                1 => marked[k].into_iter().collect(),
                _ if marked[k].is_some_and(|m| p.get(m).is_some_and(|c| !c.is_alphabetic())) => Vec::new(),
                _ => (0..p.len()).filter(|&n| n == 0 || !p[n - 1].is_alphanumeric()).chain(0..p.len()).filter(|&n| word(n)).collect(),
            };
            let free = |n: &usize| p.get(*n).is_some_and(|c| c.is_alphabetic() && !taken.contains(&c.to_ascii_lowercase()));
            if let Some(n) = places.into_iter().find(free) {
                taken.push(p[n].to_ascii_lowercase());
                at[k] = Some(n);
            }
        }
    }
    plain.iter().zip(at).map(|(p, a)| p.iter().enumerate().flat_map(|(n, &c)| (a == Some(n)).then_some('~').into_iter().chain([c])).collect()).collect()
}

/// The option a letter takes in the 5.1 interface (`choice_letters`; else
/// the first one that starts with it).
pub fn choice_51(opts: &[&str], c: char) -> Option<usize> {
    let lc = c.to_ascii_lowercase();
    choice_letters(opts).iter().position(|o| crate::dlg::mnemonic(o) == Some(lc)).or_else(|| opts.iter().position(|o| o.trim_start_matches('~').to_ascii_lowercase().starts_with(lc)))
}

/// The 6.x numbering of a menu: `pairs` gives old key → new key; items
/// that are not named keep a letter (their mnemonic) so the numbers stay
/// free.  Digits come first, in order, then the letters.
pub fn rekey(mut items: Vec<Item>, pairs: &[(char, char)]) -> Vec<Item> {
    for it in items.iter_mut() {
        match pairs.iter().find(|p| p.0 == it.key) {
            Some(p) => it.key = p.1,
            None if it.key.is_ascii_digit() => {
                let mn = it.labels[0].split_once('~').and_then(|(_, r)| r.chars().next());
                it.key = mn.map_or(it.key, |c| c.to_ascii_uppercase());
            }
            None => {}
        }
    }
    items.sort_by_key(|it| (!it.key.is_ascii_digit(), it.key));
    items
}

/// The 6.x labels of a menu: `labels` gives key → first label.
pub fn relabel(mut items: Vec<Item>, labels: &[(char, &'static str)]) -> Vec<Item> {
    for it in items.iter_mut() {
        if let Some(l) = labels.iter().find(|l| l.0 == it.key) {
            it.labels[0] = l.1;
        }
    }
    items
}

/// `v` as it is when it fits its `room`, else as `fit_value` cuts it.
fn fit_in(v: &str, room: usize) -> String {
    if v.chars().count() <= room { v.to_string() } else { fit_value(v, room) }
}

/// A value longer than its `room`: its start and "…"; a path loses its
/// middle instead, so that its end (the file name) stays.
fn fit_value(v: &str, room: usize) -> String {
    let b = v.as_bytes();
    let path = v.starts_with('/') || v.starts_with('\\') || (b.len() > 2 && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'));
    if path {
        return crate::ui::short_path(v, room);
    }
    v.chars().take(room.saturating_sub(1)).chain(['…']).collect()
}

impl Form {
    /// The form as a dialog box over the document (the 6.x look): the
    /// same items, numbers and values, a Close button for F7.
    fn draw_box(&self, wp: &Wp, g: &mut Grid) {
        use crate::dlg;
        let under = if self.choice.is_some() { g.cells.clone() } else { Vec::new() };
        let lines = self.lines(wp);
        // (6.2: groups side by side, `dlg::bands`, when the screen has room)
        if let Some(radios) = self.draw_bands(wp, g, &lines) {
            if self.choice.is_some_and(|ci| !radios.contains(&self.items[ci].key)) {
                self.draw_choice(wp, g, &under);
            }
            return;
        }
        let lw = lines.iter().map(|&(k, s, _)| dlg::width(self.items[k].labels[s]) + 3).max().unwrap_or(0);
        // (a box too wide for the screen takes the whole width, and one
        // blank less between label and value)
        // (a box of choices without values, the Format box, needs no room
        // for them: the boxes it opens then cover it, not its frame)
        let full = lines.iter().map(|l| l.2.chars().count()).max().unwrap_or(0);
        let full = if full == 0 && self.items.iter().all(|it| matches!(it.edit, Edit::Sub(_) | Edit::Action(_) | Edit::None)) { 0 } else { full.max(8) };
        // (room for the arrows of a spinner, `1.0       ▲▼`)
        let full = if self.spin.is_empty() { full } else { full.max(10) };
        let tight = lw + full + 8 > g.cols.saturating_sub(2);
        let (max_w, gap) = if tight { (g.cols, 1) } else if full == 0 { (g.cols.saturating_sub(2), 0) } else { (g.cols.saturating_sub(2), 2) };
        let vw = full.min(max_w.saturating_sub(lw + 6 + gap));
        let w = (lw + vw + 5 + gap).max(dlg::width(&self.title) + 8).max(24).min(max_w.max(24));
        // (values where 6.2 has them: the box as wide as 6.2's)
        let col62 = self.value_col62.filter(|&c| (!tight && c + vw + 5 <= max_w) || (!self.dirs.is_empty() && c + 20 <= max_w));
        let w = col62.map_or(w, |c| (c + vw + 5).max(lw + 4).max(dlg::width(&self.title) + 8).min(max_w.max(24)));
        // (6.2: a blank line above and below the items, and between them
        // when the box has room for it)
        let keys: Vec<(char, usize)> = self.items.iter().map(|it| (it.key, it.labels.len())).collect();
        let sp = dlg::Spacing::framed(&self.title, &keys, g.rows);
        // (6.2: titled frames around groups of items, `dlg::frames`; the
        // items move in by two columns, the box grows by four)
        let groups = sp.frame_lines(&self.title, &keys);
        let ind = if groups.is_empty() { 0 } else { 2 };
        // (room for the two buttons of directories, as wide as 6.2's boxes)
        let w = if self.dirs.is_empty() { w } else { w.max(74).min(max_w) };
        let w = (w + 2 * ind).min(g.cols);
        let h = sp.height().min(g.rows.saturating_sub(1)).max(4);
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, &self.title);
        let (x, w) = (x + ind, w - 2 * ind);
        for &(top, n, t) in &groups {
            dlg::group(g, x, y + 1 + sp.top + top, w, n, t);
        }
        let vcol = col62.map_or(x + 2 + lw + gap, |c| x + c);
        let mut cursor = None;
        let mut focus_at = None;
        for (k, s, v) in lines.iter() {
            let (it, row) = (&self.items[*k], y + 1 + sp.top + sp.at[*k] + s);
            // (what the screen has no room for is left out)
            if row + 3 >= y + h {
                continue;
            }
            // (a choice that can do nothing here: dim, without the mouse)
            if matches!(it.edit, Edit::None) {
                let st = dlg::dim();
                if *s == 0 {
                    g.text(x + 2, row, &format!("{}. ", it.key), st);
                }
                g.text_mn(x + 5, row, it.labels[*s], st, st);
                g.text(vcol, row, &fit_in(v, (x + w).saturating_sub(2 + vcol)), st);
                continue;
            }
            if *s == 0 {
                g.text(x + 2, row, &format!("{}. ", it.key), dlg::MN);
                wp.hit(row, x + 1, x + w - 1, crate::ui::HitAction::Input(Input::Char(it.key)));
            }
            if *s == 0 && self.focus == *k {
                dlg::label(g, x + 5, row, it.labels[0], true);
                focus_at = Some((x + 5, row));
            } else {
                g.text_mn(x + 5, row, it.labels[*s], dlg::BOX, dlg::MN);
            }
            let room = (x + w).saturating_sub(2 + vcol);
            let editing = matches!(&self.editing, Some((ei, es, _, _)) if ei == k && es == s);
            let n = v.chars().count();
            let mut at = n;
            let v: String = if editing {
                let (t, c) = self.typed_view(v, room);
                at = c;
                t
            } else if n <= room {
                v.clone()
            } else {
                fit_value(v, room)
            };
            g.text(vcol, row, &v, dlg::BOX);
            // (a spinner: ▲ one step more, ▼ one less, as in a box in bands)
            if *s == 0 && self.spin_of(*k).is_some() && vcol + 12 <= (x + w).saturating_sub(1) {
                g.text(vcol + 10, row, "▲▼", dlg::BOX);
                wp.hit(row, vcol + 10, vcol + 11, crate::ui::HitAction::Select(SPIN_HIT + 2 * *k));
                wp.hit(row, vcol + 11, vcol + 12, crate::ui::HitAction::Select(SPIN_HIT + 2 * *k + 1));
            }
            if let Some((ei, es, _, _)) = &self.editing {
                if ei == k && es == s {
                    cursor = Some(((vcol + at).min(x + w - 2), row));
                }
            }
        }
        let by = y + h - 2;
        if self.cancel.is_some() {
            // OK and Cancel (the focus on OK, where Enter takes it)
            dlg::ok_cancel(wp, g, x, w, by, self.on_ok(), self.focus == CANCEL_FOCUS, Input::Func(crate::keys::Func::Exit));
        } else {
            dlg::button(wp, g, x + w - 10, by, "Close", self.focus >= self.items.len(), Input::Func(crate::keys::Func::Exit));
        }
        if let Some(f) = self.draw_buttons(wp, g, x, by, true) {
            focus_at = Some(f);
        }
        self.dirs_drawn.set(w >= 66);
        if !self.dirs.is_empty() && w >= 66 {
            let mut bx = x + 2;
            for (l, key, at) in [("Directory Tree... F8", Func::Underline, TREE_FOCUS), ("QuickList... F6", Func::Bold, QUICK_FOCUS)] {
                if self.focus == at {
                    focus_at = Some((bx + 1, by));
                }
                bx = crate::fileprompt::key_button_focus(wp, g, bx, by, l, Some(Input::Func(key)), self.focus == at) + 2;
            }
        }
        g.cursor = cursor.or(focus_at).or(Some((x + w - 9, by)));
        self.draw_choice(wp, g, &under);
    }

    /// One line per label: (item, sub-row, value), the value as it is being typed.
    fn lines(&self, wp: &Wp) -> Vec<(usize, usize, String)> {
        let mut lines: Vec<(usize, usize, String)> = Vec::new();
        for (k, it) in self.items.iter().enumerate() {
            let vals = (it.value)(wp);
            for s in 0..it.labels.len() {
                let mut v = vals.get(s).cloned().unwrap_or_default();
                if let Some((ei, _, bufs, _)) = &self.editing {
                    if *ei == k {
                        v = bufs[s].clone();
                    }
                }
                lines.push((k, s, v));
            }
        }
        lines
    }

    /// The choices of one item: a small list on top, the box under it inactive.
    fn draw_choice(&self, wp: &Wp, g: &mut Grid, under: &[crate::grid::Cell]) {
        use crate::dlg;
        if let Some(ci) = self.choice {
            dlg::make_inactive(g, under);
            if let Edit::Choice(opts, _) = &self.items[ci].edit {
                let w2 = (opts.iter().map(|o| dlg::width(o)).max().unwrap_or(0) + 9).min(g.cols);
                // (6.2: a blank line above and below the list, when the screen has room)
                let pad = usize::from(opts.len() + 4 < g.rows);
                let h2 = opts.len() + 2 + 2 * pad;
                let (x2, y2) = dlg::place(g, w2, h2);
                let y2 = y2 + pad;
                dlg::frame(g, x2, y2 - pad, w2, h2, self.items[ci].labels[0]);
                for (n, o) in opts.iter().enumerate() {
                    let key = char::from_digit((n + 1) as u32 % 10, 10).unwrap_or('0');
                    let c = g.text(x2 + 3, y2 + 1 + n, &format!("{}. ", (n + 1) % 10), dlg::MN);
                    dlg::label(g, c, y2 + 1 + n, o, n == self.choice_focus);
                    wp.hit(y2 + 1 + n, x2 + 1, x2 + w2 - 1, crate::ui::HitAction::Input(Input::Char(key)));
                }
                g.cursor = Some((x2 + 6, y2 + 1 + self.choice_focus.min(opts.len().saturating_sub(1))));
            }
        }
    }

    /// The choice of a `Radio` item its value names (none: no choice
    /// marked; a value no choice names: the last, `Fixed:`, with the value).
    fn radio_at(&self, wp: &Wp, k: usize) -> Option<usize> {
        let Edit::Choice(opts, _) = &self.items[k].edit else { return None };
        let v = (self.items[k].value)(wp).first().cloned().unwrap_or_default();
        if v.trim().is_empty() {
            return None;
        }
        let plain = |o: &str| o.replace('~', "").to_lowercase();
        opts.iter().position(|o| plain(o) == v.trim().to_lowercase()).or(Some(opts.len().saturating_sub(1)))
    }

    /// Item `k` is a Yes/No item, shown in the 6.x box in bands as a
    /// check box (`[X]`) and turned on and off in place.
    fn check(&self, k: usize) -> bool {
        matches!(self.items[k].edit, Edit::YesNo(_)) || self.checks.contains(&self.items[k].key)
    }

    /// The line of item `k` typing starts on (a heading, a check box
    /// with a value: the second).
    fn first_sub(&self, k: usize, n: usize) -> usize {
        usize::from((self.headings || self.checks.contains(&self.items[k].key)) && n > 1)
    }

    /// The choices of the choice item `k` as radio buttons one under the
    /// other from line `y` at column `x` (`dlg::Part::Pick`, `Under`),
    /// the mouse taking them as far as column `end`: the one chosen
    /// `(■)`, the bar on the one with the focus.  Returns where the focus is.
    #[allow(clippy::too_many_arguments)]
    fn draw_radios(&self, wp: &Wp, g: &mut Grid, k: usize, x: usize, y: usize, end: usize) -> Option<(usize, usize)> {
        use crate::dlg;
        let Edit::Choice(opts, _) = &self.items[k].edit else { return None };
        let on = self.radio_at(wp, k);
        let is_open = self.choice == Some(k);
        let mut focus = None;
        for (n, o) in opts.iter().enumerate() {
            let r = y + n;
            // (open, as 6.2 shows it: the choices numbered)
            if is_open && x >= 3 && n < 9 {
                g.text(x - 3, r, &format!("{}. ", n + 1), dlg::MN);
            }
            let c0 = g.text(x, r, if on == Some(n) { "(■) " } else { "( ) " }, dlg::BOX);
            let lit = if is_open { n == self.choice_focus } else { self.focus == k && self.open.is_none() && on.map_or(n == 0, |a| a == n) };
            if lit || is_open {
                dlg::label(g, c0, r, o, lit);
            } else {
                g.text_mn(c0, r, o, dlg::BOX, dlg::BOX);
            }
            if lit {
                focus = Some((x + 1, r));
            }
            wp.hit(r, x, end.max(x), crate::ui::HitAction::Select(RADIO_HIT + k * 64 + n));
        }
        focus
    }

    /// The item of key `e` of the form an item `c` drawn as a group opens
    /// (`inline`).
    fn inline_item(&self, c: char, e: char) -> Option<&Item> {
        self.inline.iter().find(|f| f.0 == c).and_then(|f| f.1.items.iter().find(|it| it.key == e))
    }

    /// An entry of the group `c` as the box shows it: whether it is a check
    /// box and on, its value, whether it can do nothing (dim).
    fn entry_state(&self, wp: &Wp, c: char, e: &crate::dlg::Entry) -> (Option<bool>, String, bool) {
        match self.inline_item(c, e.0) {
            Some(it) => {
                let v = (it.value)(wp).first().cloned().unwrap_or_default();
                match it.edit {
                    Edit::YesNo(_) => (Some(v == "Yes"), String::new(), false),
                    // (dim; a check box 6.2 has there: its value No; a
                    // drop-down, `[Always ↕]`: its value, dim too)
                    Edit::None => (if v == "No" { Some(false) } else { None }, if v.contains('↕') { v } else { String::new() }, true),
                    // (the value of what is typed or chosen in place; a
                    // button that opens a box shows none, as in 6.2)
                    Edit::Fields(_) | Edit::Choice(..) => (None, v, false),
                    _ => (None, String::new(), false),
                }
            }
            None => (None, String::new(), false),
        }
    }

    /// The columns of the labels of item `k` in the 6.x box in bands (a
    /// heading, `headings`, left out: its line has no value).
    fn label_w(&self, k: usize) -> usize {
        let l = &self.items[k].labels;
        let from = usize::from(self.headings && l.len() > 1);
        l[from..].iter().map(|l| crate::dlg::width(l)).max().unwrap_or(0)
    }

    /// The columns an entry of the group `c` takes.
    fn entry_w(&self, wp: &Wp, c: char, e: &crate::dlg::Entry) -> usize {
        let (chk, v, _) = self.entry_state(wp, c, e);
        let v = v.chars().count().min(24);
        dlg_w(e.1) + if chk.is_some() { 4 } else { 0 } + if v > 0 { 1 + v } else { 0 }
    }

    /// The parts of the 6.x box in bands placed (`dlg::lay_bands`), the
    /// width of the box and the lines of its bands: none when the box has
    /// no bands or a screen of `cols` x `rows` no room for them.
    fn lay(&self, wp: &Wp, lines: &[(usize, usize, String)], cols: usize, rows: usize) -> Option<(Vec<crate::dlg::Placed>, usize, usize)> {
        use crate::dlg::{self, Part};
        let bands = dlg::bands(&self.title);
        if bands.is_empty() {
            return None;
        }
        let find = |c: char| self.items.iter().position(|it| it.key == c);
        // (an item: `N. Label  value`, the values of its lines one under
        // the other; a Yes/No item `N. [X] Label`)
        let label_w = |k: usize| self.label_w(k);
        let value_w = |k: usize| lines.iter().filter(|l| l.0 == k).map(|l| l.2.chars().count()).max().unwrap_or(0).min(30);
        let radio = |c: char| find(c).filter(|&k| matches!(self.items[k].edit, Edit::Choice(..)));
        let size = |p: &Part| -> (usize, usize) {
            match *p {
                Part::Item(c) => find(c).map_or((0, 0), |k| {
                    // (a check box with a value on its second line)
                    if self.checks.contains(&c) && self.items[k].labels.len() > 1 {
                        return (self.items[k].labels.len(), 3 + 4 + label_w(k) + 2 + value_w(k));
                    }
                    if self.check(k) {
                        return (self.items[k].labels.len(), 3 + 4 + label_w(k));
                    }
                    // (the values in a column of their own, `dlg::look`)
                    if let Some(vx) = dlg::look(&self.title).2 {
                        let v = if self.spin_of(k).is_some() { 12 } else { value_w(k) };
                        return (self.items[k].labels.len(), 3 + (vx + v).max(dlg::width(self.items[k].labels[0])));
                    }
                    // (a spinner: its arrows ten columns after the value's start)
                    let v = if self.spin_of(k).is_some() { 12 } else { value_w(k) };
                    (self.items[k].labels.len(), 3 + (label_w(k) + if v > 0 { 2 + v } else { 0 }).max(dlg::width(self.items[k].labels[0])))
                }),
                Part::Radio(c, _) | Part::Pick(c, _) | Part::Under(c, _) => radio(c).map_or((0, 0), |k| {
                    let Edit::Choice(opts, _) = &self.items[k].edit else { return (0, 0) };
                    let w = opts.iter().map(|o| dlg::width(o)).max().unwrap_or(0);
                    // (in two columns: `( ) Odd      ( ) New`)
                    if dlg::radio_two(&self.title, c) {
                        return (opts.len().div_ceil(2), 2 * w + 8);
                    }
                    // (a value that names a choice takes no room of its own)
                    let val = (self.items[k].value)(wp).first().cloned().unwrap_or_default();
                    let named = opts.iter().any(|o| o.replace('~', "").eq_ignore_ascii_case(val.trim()));
                    let v = if named { 0 } else { val.chars().count() };
                    (opts.len(), w.max(opts.last().map_or(0, |o| dlg::width(o)) + 2 + v))
                }),
                Part::Group(c, _, subs) => find(c).map_or((0, 0), |_| (subs.len(), subs.iter().map(|e| self.entry_w(wp, c, e)).max().unwrap_or(0))),
                // (the values of a list stand one under the other)
                Part::List(c, subs) => find(c).map_or((0, 0), |_| {
                    let lw = subs.iter().map(|e| dlg_w(e.1)).max().unwrap_or(0);
                    let vw = subs.iter().map(|e| self.entry_state(wp, c, e).1.chars().count().min(24)).max().unwrap_or(0);
                    (subs.len(), lw + if vw > 0 { 3 + vw } else { 0 })
                }),
                _ => (0, 0),
            }
        };
        // (a Radio part whose item is not a choice is left out)
        let (mut placed, w0, body) = dlg::lay_bands(bands, &size);
        let w = w0.max(dlg::width(&self.title) + 8).max(24).max(dlg::look(&self.title).0);
        // (a box made wider: the parts that reach its right side reach it still)
        for p in placed.iter_mut().filter(|p| p.x + p.w + 2 == w0) {
            p.w += w - w0;
        }
        // (6.2's Screen Setup covers the menu bar: a line more for it)
        let room = rows.saturating_sub(if self.title == "Screen Setup" { 1 } else { 2 });
        if w + 2 > cols || body + 3 > room {
            return None;
        }
        Some((placed, w, body))
    }

    /// Is the 6.x box drawn in bands on the screen of `wp`?
    fn banded(&self, wp: &Wp) -> bool {
        crate::dlg::on() && self.lay(wp, &self.lines(wp), wp.cols, wp.rows).is_some()
    }

    /// The 6.x box laid out in bands as 6.2 has it (`dlg::bands`): groups
    /// side by side in titled frames, the choices of a `Radio` item as
    /// radio buttons, a Yes/No item as a check box.  None when the box has
    /// no bands or the screen no room for them (then the single column is
    /// drawn); else the keys of the items drawn as radio buttons.
    fn draw_bands(&self, wp: &Wp, g: &mut Grid, lines: &[(usize, usize, String)]) -> Option<Vec<char>> {
        use crate::dlg::{self, Part};
        use crate::ui::HitAction;
        let (placed, w, body) = self.lay(wp, lines, g.cols, g.rows)?;
        let look = dlg::look(&self.title);
        let find = |c: char| self.items.iter().position(|it| it.key == c);
        let label_w = |k: usize| self.label_w(k);
        let radio = |c: char| find(c).filter(|&k| matches!(self.items[k].edit, Edit::Choice(..)));
        let room = g.rows.saturating_sub(2);
        let top = usize::from(body + 4 <= room);
        let h = top + body + 3;
        let (x, y) = dlg::place(g, w, h);
        // (a box as tall as the screen without the status line starts on
        // the line of the menu bar)
        let y = y.min(g.rows.saturating_sub(1 + h));
        dlg::frame(g, x, y, w, h, &self.title);
        let y0 = y + 1 + top;
        let mut focus_at = None;
        let mut cursor = None;
        let mut radios = Vec::new();
        // (a group open in place: the numbers of the rest of the box hidden)
        let open = self.open;
        let numbered = |c: char, t: &str| if open.is_none() { format!("{c}. {t}") } else { dlg::unnumbered(t) };
        for p in placed.iter().filter(|p| p.h > 0) {
            let (px, py) = (x + p.x, y0 + p.y);
            match p.part {
                Part::Gap => {}
                Part::Rule => {
                    g.fill_row(py, px, px + p.w.saturating_sub(1), '─', dlg::BOX);
                }
                Part::Frame(t, _) => dlg::group(g, px, py, p.w, p.h, t),
                Part::Group(c, t, subs) => {
                    let Some(k) = find(c) else { continue };
                    dlg::group(g, px, py, p.w, p.h, &numbered(c, &dlg::marked(t, self.items[k].labels[0])));
                    if k == self.focus && open.is_none() {
                        dlg::label(g, px + 5, py, t, true);
                        focus_at = Some((px + 5, py));
                    }
                    wp.hit(py, px + 1, px + p.w - 1, HitAction::Select(ITEM_HIT + k));
                    let here = open.filter(|o| o.key == c);
                    for (n, e) in subs.iter().enumerate() {
                        let r = py + 1 + n;
                        let (chk, v, dim) = self.entry_state(wp, c, e);
                        let typed = self.inline_edit.as_ref().filter(|t| t.0 == c && t.1 == e.0).map(|t| t.2.clone());
                        let v = typed.clone().unwrap_or(v);
                        let (st, mn) = if dim { (dlg::dim(), dlg::dim()) } else { (dlg::BOX, dlg::MN) };
                        if here.is_some() {
                            g.text(px + 2, r, &format!("{}. ", n + 1), mn);
                        }
                        let lit = here.is_some_and(|o| o.at == n);
                        let mut c0 = px + 5;
                        if let Some(on) = chk {
                            // (the cross in the colour of the letters, as 6.2
                            // has it; the focus covers the box and the label)
                            g.text(c0, r, "[ ] ", if lit { dlg::SEL } else { st });
                            if on {
                                g.put(c0 + 1, r, 'X', if lit { dlg::SEL } else { mn });
                            }
                            c0 += 4;
                        }
                        let e_end = if lit {
                            focus_at = Some((px + 5, r));
                            dlg::label(g, c0, r, e.1, true)
                        } else if here.is_some() {
                            g.text_mn(c0, r, e.1, st, mn)
                        } else {
                            g.text_mn(c0, r, e.1, st, st)
                        };
                        if !v.is_empty() || typed.is_some() {
                            let ve = g.text(e_end + 1, r, &fit_in(&v, (px + p.w).saturating_sub(e_end + 3)), st);
                            if typed.is_some() {
                                cursor = Some((ve, r));
                            }
                        }
                        if !dim {
                            wp.hit(r, px + 1, px + p.w - 1, HitAction::Select(ENTRY_HIT + k * 64 + n));
                        }
                    }
                }
                // (an item with its entries under it, without a frame, as
                // 6.2's Header/Footer/Watermark box: `1. Headers`, then
                // `Header A...` indented; open, the entries numbered)
                Part::List(c, subs) => {
                    let Some(k) = find(c) else { continue };
                    let here = open.filter(|o| o.key == c);
                    let lx = px + 3;
                    if open.is_none() {
                        g.text(px, py, &format!("{c}. "), dlg::MN);
                        dlg::label(g, lx, py, self.items[k].labels[0], k == self.focus);
                        if k == self.focus {
                            focus_at = Some((lx, py));
                        }
                    } else {
                        g.text_mn(lx, py, self.items[k].labels[0], dlg::BOX, dlg::BOX);
                    }
                    wp.hit(py, px, px + p.w - 1, HitAction::Select(ITEM_HIT + k));
                    // (the values of the entries one under the other)
                    let vcol = lx + 3 + subs.iter().filter(|e| !self.entry_state(wp, c, e).1.is_empty()).map(|e| dlg_w(e.1)).max().unwrap_or(0) + 3;
                    for (n, e) in subs.iter().enumerate() {
                        let r = py + 1 + n;
                        let (_, v, dim) = self.entry_state(wp, c, e);
                        let typed = self.inline_edit.as_ref().filter(|t| t.0 == c && t.1 == e.0).map(|t| t.2.clone());
                        let v = typed.clone().unwrap_or(v);
                        let (st, mn) = if dim { (dlg::dim(), dlg::dim()) } else { (dlg::BOX, dlg::MN) };
                        let ex = lx + 3;
                        if here.is_some() {
                            g.text(lx, r, &format!("{}. ", n + 1), mn);
                        }
                        let lit = here.is_some_and(|o| o.at == n) && typed.is_none();
                        if lit {
                            focus_at = Some((ex, r));
                            dlg::label(g, ex, r, e.1, true);
                        } else if here.is_some() {
                            g.text_mn(ex, r, e.1, st, mn);
                        } else {
                            g.text_mn(ex, r, e.1, st, st);
                        }
                        if !v.is_empty() || typed.is_some() {
                            let ve = g.text(vcol, r, &fit_in(&v, (px + p.w).saturating_sub(vcol + 1)), st);
                            if typed.is_some() {
                                cursor = Some((ve, r));
                            }
                        }
                        if !dim {
                            wp.hit(r, px, px + p.w - 1, HitAction::Select(ENTRY_HIT + k * 64 + n));
                        }
                    }
                }
                Part::Radio(c, t) => {
                    let Some(k) = radio(c) else { continue };
                    let Edit::Choice(opts, _) = &self.items[k].edit else { continue };
                    radios.push(c);
                    dlg::group(g, px, py, p.w, p.h, &numbered(c, &dlg::marked(t, self.items[k].labels[0])));
                    let on = self.radio_at(wp, k);
                    // (the list open on it: its bar on the choice with the focus)
                    let is_open = self.choice == Some(k);
                    // (two columns: the first half under each other, then the rest)
                    let two = dlg::radio_two(&self.title, c);
                    let rows = if two { opts.len().div_ceil(2) } else { opts.len() };
                    let cw = opts.iter().map(|o| dlg::width(o)).max().unwrap_or(0) + 9;
                    for (n, o) in opts.iter().enumerate() {
                        let r = py + 1 + n % rows.max(1);
                        // (6.2's Screen Setup sets them a column further left, under its check boxes)
                        let x0 = if two { px + 5 + (n / rows.max(1)) * cw } else { px + 6 - usize::from(self.title == "Screen Setup") };
                        let c0 = g.text(x0, r, if on == Some(n) { "(■) " } else { "( ) " }, dlg::BOX);
                        let lit = if is_open { n == self.choice_focus } else { self.focus == k && open.is_none() && on.map_or(n == 0, |a| a == n) };
                        // (6.2 marks the letters of the choices while they are open)
                        let e = if lit || is_open { dlg::label(g, c0, r, o, lit) } else { g.text_mn(c0, r, o, dlg::BOX, dlg::BOX) };
                        if lit {
                            focus_at = Some((x0 + 1, r));
                        }
                        if two {
                            wp.hit(r, x0, x0 + cw - 1, HitAction::Select(RADIO_HIT + k * 64 + n));
                            continue;
                        }
                        // (a choice with a number of its own, 6.2's Zoom: `Percentage:    0    ▲▼`)
                        if o.ends_with(':') && n + 1 < opts.len() {
                            if let Some(v) = (self.items[k].value)(wp).get(1) {
                                g.text(e, r, &format!(" {v:>4}    ▲▼"), dlg::BOX);
                            }
                        }
                        // (a value no choice names stands after the last: `Fixed: 0.2"`)
                        if on == Some(n) && n + 1 == opts.len() {
                            let v = (self.items[k].value)(wp).first().cloned().unwrap_or_default();
                            if !v.eq_ignore_ascii_case(&o.replace('~', "")) {
                                g.text(e + 2, r, &fit_value(&v, (px + p.w).saturating_sub(e + 4)), dlg::BOX);
                            }
                        }
                        wp.hit(r, px + 1, px + p.w - 1, HitAction::Select(RADIO_HIT + k * 64 + n));
                    }
                }
                Part::Pick(c, ind) => {
                    let Some(k) = radio(c) else { continue };
                    radios.push(c);
                    let lx = (px + look.1).saturating_sub(2);
                    let mn = if open.is_some() { dlg::BOX } else { dlg::MN };
                    if open.is_none() {
                        g.text(lx, py, &format!("{c}. "), mn);
                    }
                    g.text_mn(lx + 3, py, self.items[k].labels[0], dlg::BOX, mn);
                    wp.hit(py, px + 1, px + p.w - 1, HitAction::Select(ITEM_HIT + k));
                    if let Some(f) = self.draw_radios(wp, g, k, lx + 3 + ind, py + 1, px + p.w - 1) {
                        focus_at = Some(f);
                    }
                }
                Part::Under(c, ind) => {
                    let Some(k) = radio(c) else { continue };
                    radios.push(c);
                    let lx = (px + look.1).saturating_sub(2);
                    if let Some(f) = self.draw_radios(wp, g, k, lx + 3 + ind, py, px + p.w - 1) {
                        focus_at = Some(f);
                    }
                }
                Part::Item(c) => {
                    let Some(k) = find(c) else { continue };
                    let it = &self.items[k];
                    let lx = (px + look.1).saturating_sub(2);
                    let chk = self.check(k);
                    // (a check box stands between the number and the label)
                    let tx = lx + 3 + if chk { 4 } else { 0 };
                    let vcol = match look.2 {
                        Some(vx) if !chk => lx + 3 + vx,
                        _ => tx + label_w(k) + 2,
                    };
                    let end = px + p.w - 1;
                    let dim = matches!(it.edit, Edit::None);
                    let (st, mn) = if dim {
                        (dlg::dim(), dlg::dim())
                    } else if open.is_some() {
                        (dlg::BOX, dlg::BOX)
                    } else {
                        (dlg::BOX, dlg::MN)
                    };
                    let vals = lines.iter().filter(|l| l.0 == k).map(|l| l.2.clone()).collect::<Vec<_>>();
                    for (s, label) in it.labels.iter().enumerate() {
                        let r = py + s;
                        if s == 0 {
                            if open.is_none() {
                                g.text(lx, r, &format!("{}. ", it.key), mn);
                            }
                            if !dim {
                                wp.hit(r, px + 1, end, HitAction::Select(ITEM_HIT + k));
                            }
                            if chk {
                                let on = vals.first().is_some_and(|v| v == "Yes");
                                g.text(lx + 3, r, "[ ] ", st);
                                if on {
                                    g.put(lx + 4, r, 'X', mn);
                                }
                            }
                        }
                        if s == 0 && self.focus == k && !dim && open.is_none() {
                            dlg::label(g, tx, r, label, true);
                            focus_at = Some((tx, r));
                        } else {
                            g.text_mn(tx, r, label, st, mn);
                        }
                        if chk && s == 0 {
                            continue;
                        }
                        let v = vals.get(s).cloned().unwrap_or_default();
                        let room = end.saturating_sub(vcol + 1);
                        let editing = matches!(&self.editing, Some((ei, es, _, _)) if *ei == k && *es == s);
                        let n = v.chars().count();
                        let mut at = n;
                        let v: String = if editing {
                            let (t, c) = self.typed_view(&v, room);
                            at = c;
                            t
                        } else if n <= room {
                            v
                        } else {
                            fit_value(&v, room)
                        };
                        g.text(vcol, r, &v, st);
                        if editing {
                            cursor = Some(((vcol + at).min(end.saturating_sub(1)), r));
                        }
                        // (a spinner: ▲ one step more, ▼ one less)
                        if s == 0 && self.spin_of(k).is_some() && vcol + 12 <= end {
                            g.text(vcol + 10, r, "▲▼", st);
                            if !dim {
                                wp.hit(r, vcol + 10, vcol + 11, HitAction::Select(SPIN_HIT + 2 * k));
                                wp.hit(r, vcol + 11, vcol + 12, HitAction::Select(SPIN_HIT + 2 * k + 1));
                            }
                        }
                    }
                }
            }
        }
        let by = y + h - 2;
        if self.cancel.is_some() {
            dlg::ok_cancel(wp, g, x, w, by, self.focus >= self.items.len() && self.focus != CANCEL_FOCUS && open.is_none(), self.focus == CANCEL_FOCUS && open.is_none(), Input::Func(crate::keys::Func::Exit));
        } else {
            dlg::button(wp, g, x + w - 10, by, "Close", self.focus >= self.items.len() && open.is_none(), Input::Func(crate::keys::Func::Exit));
        }
        if let Some(f) = self.draw_buttons(wp, g, x, by, open.is_none()) {
            focus_at = Some(f);
        }
        g.cursor = cursor.or(focus_at).or(Some((x + w - 9, by)));
        Some(radios)
    }

    /// The 6.x box in bands: entry `n` of the group of item `k` chosen
    /// (`dlg::Open`).  A check box of the form the item opens (`inline`)
    /// turns on or off in place; anything else: the form the item opens,
    /// over this box, with the entry's key pressed in it.
    fn choose_entry(&mut self, wp: &mut Wp, k: usize, n: usize) -> Outcome {
        let c = self.items[k].key;
        let Some(&e) = crate::dlg::entries(&self.title, c).get(n) else { return Outcome::Keep };
        self.open = Some(crate::dlg::Open { key: c, at: n });
        self.focus = k;
        if let Some(it) = self.inline_item(c, e.0) {
            match &it.edit {
                Edit::YesNo(f) => {
                    let f = f.clone();
                    let now = (it.value)(wp).first().is_some_and(|v| v == "Yes");
                    f(wp, !now);
                    wp.after_edit();
                    return Outcome::Keep;
                }
                Edit::None => return Outcome::Keep,
                // (a value: typed in place, as 6.2 has it)
                Edit::Fields(_) if self.inline_typed => {
                    // (a spinner's arrows are not part of what is typed)
                    let v = (it.value)(wp).first().map(|v| v.trim_end_matches("▲▼").trim().to_string()).unwrap_or_default();
                    self.inline_edit = Some((c, e.0, v, true));
                    return Outcome::Keep;
                }
                // (a drop-down, `[Filename ↕]`: its list opens in place, over the group)
                Edit::Choice(opts, f) if (it.value)(wp).first().is_some_and(|v| v.contains('↕')) => {
                    let v = (it.value)(wp).first().map(|v| v.trim().trim_start_matches('[').trim_end_matches(']').trim_end_matches('↕').trim().to_lowercase()).unwrap_or_default();
                    let opts: Vec<String> = opts.iter().map(|o| o.replace('~', "")).collect();
                    let at = opts.iter().position(|o| o.to_lowercase() == v).unwrap_or(0);
                    let anchor = it.labels.first().map(|l| l.replace('~', "").trim_end_matches(':').to_string()).unwrap_or_default();
                    return Outcome::Push(crate::setup62::DropList::new(&anchor, opts, at, f.clone()));
                }
                _ => {}
            }
        }
        let Edit::Sub(f) = &self.items[k].edit else { return Outcome::Keep };
        let f = f.clone();
        let s = f(wp);
        crate::dlg::run_entry(wp, s, e.0, true)
    }
}

/// The width of a label (`dlg::width`).
fn dlg_w(s: &str) -> usize {
    crate::dlg::width(s)
}

/// `HitAction::Select` of an entry of a group of a `Form` in bands (item
/// × 64 + entry), and of an item there (+ item).
const ENTRY_HIT: usize = 1 << 21;
const ITEM_HIT: usize = 1 << 22;

/// `HitAction::Select` of a radio button of a `Form` (item × 64 + choice).
const RADIO_HIT: usize = 1 << 20;

/// `HitAction::Select` of a button at the left of the bottom row (+ item).
const BUTTON_HIT: usize = 1 << 23;

/// The value of a file field as it is typed: what `[ name    ↓]` shows
/// without the field around it (6.2's Run Merge); any other as it is.
pub(crate) fn plain(v: &str) -> String {
    let t = v.trim();
    match t.strip_prefix('[').and_then(|t| t.strip_suffix("↓]")) {
        Some(inner) if crate::dlg::on() => inner.trim().to_string(),
        _ => v.to_string(),
    }
}

impl Form {
    /// A value being typed in `room` cells: the part shown (one too long
    /// shows its end, or from the cursor on when the cursor is further
    /// left) and the column of the cursor in it.
    fn typed_view(&self, v: &str, room: usize) -> (String, usize) {
        let fresh = matches!(&self.editing, Some((_, _, _, true)));
        let n = v.chars().count();
        let caret = if fresh { n } else { self.caret.filter(|&c| c < n).unwrap_or(n) };
        // (the cursor away from the end: a few characters before it stay in sight)
        let start = if n <= room { 0 } else { (n - room).min(caret.saturating_sub(room / 3)) };
        (v.chars().skip(start).take(room.max(1)).collect(), caret - start)
    }
}

/// The byte where character `k` of `s` starts (its length past the end).
fn char_byte(s: &str, k: usize) -> usize {
    s.char_indices().nth(k).map_or(s.len(), |(b, _)| b)
}

/// `Form::focus` on the Cancel button (of a box with OK and Cancel).
const CANCEL_FOCUS: usize = usize::MAX - 1;
/// The focus on Directory Tree and QuickList (`Form::dirs`).
const QUICK_FOCUS: usize = usize::MAX - 2;
const TREE_FOCUS: usize = usize::MAX - 3;

impl Form {
    /// The 6.x box: move the focus to the next item that does something
    /// (or the one before), the Close button included.
    fn move_focus(&mut self, fwd: bool) {
        // (an item a box in bands does not show takes no focus)
        let mut places: Vec<usize> = (0..self.items.len()).filter(|&k| !matches!(self.items[k].edit, Edit::None) && (crate::dlg::shows(&self.title, self.items[k].key) || self.buttons.iter().any(|b| b.0 == self.items[k].key))).collect();
        if !self.dirs.is_empty() && self.dirs_drawn.get() {
            places.extend([TREE_FOCUS, QUICK_FOCUS]);
        }
        places.push(usize::MAX);
        // (OK and Cancel: Cancel after OK)
        if self.cancel.is_some() {
            places.push(CANCEL_FOCUS);
        }
        let at = places.iter().position(|&p| p == self.focus).unwrap_or(places.len() - 1);
        self.focus = places[crate::dlg::step(at, places.len(), fwd)];
    }

    /// The buttons at the left of the bottom row (`buttons`) of the box at
    /// column `x`, on line `y`; `lit`: the one with the focus shows it.
    /// Returns where the focus is when on one of them.
    fn draw_buttons(&self, wp: &Wp, g: &mut Grid, x: usize, y: usize, lit: bool) -> Option<(usize, usize)> {
        let mut bx = x + 2;
        let mut at = None;
        for &(key, label) in &self.buttons {
            let k = self.items.iter().position(|it| it.key == key);
            let on = lit && k.is_some_and(|k| self.focus == k);
            // (a click ends a value being typed, then presses the button)
            let hit = k.filter(|&k| !matches!(self.items[k].edit, Edit::None)).map(|k| crate::ui::HitAction::Select(BUTTON_HIT + k));
            if on {
                at = Some((bx + 1, y));
            }
            bx = crate::dlg::button_hit(wp, g, bx, y, label, on, hit) + 2;
        }
        at
    }

    /// Item `k` chosen (its key, or Enter on it in the 6.x box).
    fn choose(&mut self, wp: &mut Wp, k: usize) -> Outcome {
        // (6.x, a group of a box in bands: it opens in place)
        let key = self.items[k].key;
        // (an item that does nothing where the menu was opened: Headers in Initial Codes …)
        if crate::fmtmenu::ignored_here(wp, &self.title, key) {
            return Outcome::Keep;
        }
        if crate::dlg::on() && self.open.is_none() && !crate::dlg::entries(&self.title, key).is_empty() && self.banded(wp) {
            self.open = Some(crate::dlg::Open { key, at: 0 });
            self.focus = k;
            return Outcome::Keep;
        }
        match &self.items[k].edit {
            // (6.x, a check box of a box in bands: on or off in place)
            Edit::YesNo(f) if self.banded(wp) => {
                let f = f.clone();
                let now = (self.items[k].value)(wp).first().is_some_and(|v| v == "Yes");
                f(wp, !now);
                wp.after_edit();
                self.focus = k;
            }
            Edit::Fields(_) => {
                // (6.x: a file field is typed without the field around it)
                let vals: Vec<String> = (self.items[k].value)(wp).iter().map(|v| plain(v)).collect();
                let first = self.first_sub(k, vals.len());
                self.editing = Some((k, first, vals, true));
                self.caret = None;
            }
            Edit::YesNo(f) => {
                let f = f.clone();
                // the value now is what Enter keeps: `Yes (No)` while it is Yes
                let now = (self.items[k].value)(wp).first().is_some_and(|v| v == "Yes");
                return Outcome::Push(YesNo::new(&self.items[k].labels[0].trim_end_matches(':').replace('~', ""), now, move |wp, y| {
                    f(wp, y);
                    wp.after_edit();
                    None
                }));
            }
            Edit::Choice(_, _) => {
                self.choice = Some(k);
                self.choice_focus = 0;
                // (radio buttons in place, 6.2's bands: the bar starts on the one marked)
                let key = self.items[k].key;
                if crate::dlg::on() && crate::dlg::bands(&self.title).iter().flat_map(|b| b.0.iter().chain(b.1.iter())).any(|p| matches!(p, crate::dlg::Part::Radio(c, _) | crate::dlg::Part::Pick(c, _) | crate::dlg::Part::Under(c, _) if *c == key)) {
                    self.choice_focus = self.radio_at(wp, k).unwrap_or(0);
                }
                // (a drop-down, `[Long Edge ↕]`: the bar starts on the choice shown)
                if let (Edit::Choice(opts, _), Some(v)) = (&self.items[k].edit, (self.items[k].value)(wp).first().filter(|v| v.contains('↕'))) {
                    let v = v.trim().trim_start_matches('[').trim_end_matches(']').trim_end_matches('↕').trim().to_lowercase();
                    if let Some(n) = opts.iter().position(|o| o.replace('~', "").to_lowercase() == v) {
                        self.choice_focus = n;
                    }
                }
            }
            Edit::Sub(f) => {
                let s = f(wp);
                return Outcome::Push(s);
            }
            Edit::Action(f) => {
                let f = f.clone();
                wp.close_menus();
                f(wp);
                return Outcome::Close;
            }
            Edit::None => {}
        }
        Outcome::Keep
    }
}

impl Screen for Form {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(0)
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn ok_parent(&self) -> bool {
        crate::dlg::on()
    }

    fn pastes(&self) -> bool {
        self.types_file()
    }
    fn takes_file(&self) -> bool {
        crate::dlg::on() && !self.dirs.is_empty()
    }
    /// A directory chosen in the tree or in QuickList (of a file: its
    /// directory): Select takes it, Use as Pattern puts it into the field.
    fn take_file(&mut self, wp: &mut Wp, path: &str, select: bool) -> Outcome {
        let p = crate::filelist::normalize(&wp.resolve_path(path));
        let p = if p.is_file() { p.parent().map(|d| d.to_path_buf()).unwrap_or(p) } else { crate::filelist::split_pattern(&p).0 };
        let Some((_, s, bufs, fresh)) = &mut self.editing else { return Outcome::Keep };
        bufs[*s] = p.display().to_string();
        *fresh = false;
        self.caret = None;
        // (one that is not there stays in the field)
        if select && p.is_dir() {
            self.input(wp, &Input::Func(Func::Enter));
            if self.editing.is_none() {
                self.focus = usize::MAX;
            }
        }
        Outcome::Keep
    }

    /// A click on a radio button of the 6.x box (`draw_bands`): that choice.
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        // (a button of the bottom row: what is typed is kept, then the button)
        if let Some(k) = n.checked_sub(BUTTON_HIT) {
            if k >= self.items.len() {
                return Outcome::Keep;
            }
            self.end_typing(wp);
            self.open = None;
            self.focus = k;
            return self.choose(wp, k);
        }
        // (an item of the box in bands, an entry of one of its groups)
        if let Some(k) = n.checked_sub(ITEM_HIT).filter(|&k| k < BUTTON_HIT - ITEM_HIT) {
            if k >= self.items.len() || self.busy() {
                return Outcome::Keep;
            }
            self.open = None;
            self.focus = k;
            return self.choose(wp, k);
        }
        if let Some(n) = n.checked_sub(ENTRY_HIT) {
            if n / 64 >= self.items.len() || self.busy() {
                return Outcome::Keep;
            }
            return self.choose_entry(wp, n / 64, n % 64);
        }
        // (the arrows of a spinner: the value one step on, at once)
        if let Some(s) = n.checked_sub(SPIN_HIT).filter(|&s| s < RADIO_HIT - SPIN_HIT) {
            let k = s / 2;
            if k >= self.items.len() || self.choice.is_some() || self.inline_edit.is_some() {
                return Outcome::Keep;
            }
            let (Some(step), Edit::Fields(f)) = (self.spin_of(k), &self.items[k].edit) else { return Outcome::Keep };
            let f = f.clone();
            let step = if s % 2 == 0 { step } else { -step };
            // (while the value is typed, the arrows move what is typed)
            if let Some((ei, _, bufs, fresh)) = &mut self.editing {
                if *ei == k {
                    bufs[0] = spun(&bufs[0], step);
                    *fresh = true;
                    return Outcome::Keep;
                }
            }
            self.editing = None;
            let v = (self.items[k].value)(wp).first().cloned().unwrap_or_default();
            self.focus = k;
            f(wp, vec![spun(&v, step)]);
            wp.after_edit();
            return Outcome::Keep;
        }
        let Some(n) = n.checked_sub(RADIO_HIT) else { return Outcome::Keep };
        let (k, c) = (n / 64, n % 64);
        if let Some(Edit::Choice(opts, f)) = self.items.get(k).map(|it| &it.edit) {
            if c < opts.len() {
                let f = f.clone();
                self.choice = None;
                self.focus = k;
                f(wp, c);
                wp.after_edit();
            }
        }
        Outcome::Keep
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if let Some(ci) = self.choice {
            if let Edit::Choice(opts, f) = &self.items[ci].edit {
                let n = opts.len();
                // (the 6.x box: the arrows move in the list, Enter takes the choice)
                if crate::dlg::on() {
                    if let Some(fwd) = crate::dlg::focus_step(i) {
                        self.choice_focus = crate::dlg::step(self.choice_focus, n, fwd);
                        return Outcome::Keep;
                    }
                    if *i == Input::Func(Func::Enter) && self.choice_focus < n {
                        let f = f.clone();
                        f(wp, self.choice_focus);
                        wp.after_edit();
                        self.choice = None;
                        return Outcome::Keep;
                    }
                }
                match i {
                    Input::Char(c) if c.is_ascii_digit() => {
                        let d = c.to_digit(10).unwrap() as usize;
                        if d >= 1 && d <= n {
                            let f = f.clone();
                            f(wp, d - 1);
                            wp.after_edit();
                        }
                        self.choice = None;
                    }
                    Input::Char(c) => {
                        let found = if crate::dlg::on() { choice_by_letter(opts, *c) } else { choice_51(opts, *c) }.or_else(|| crate::setup::old_letter(opts, *c));
                        if let Some(k) = found {
                            let f = f.clone();
                            f(wp, k);
                            wp.after_edit();
                        }
                        self.choice = None;
                    }
                    _ => self.choice = None,
                }
            }
            return Outcome::Keep;
        }
        // (6.2, directories: F8 and F6, or their buttons)
        if crate::dlg::on() && !self.dirs.is_empty() {
            let press = matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.editing.is_none();
            if *i == Input::Func(Func::Underline) || press && self.focus == TREE_FOCUS {
                return self.pick_dir(wp, true);
            }
            if *i == Input::Func(Func::Bold) || press && self.focus == QUICK_FOCUS {
                return self.pick_dir(wp, false);
            }
        }
        // (a spinner being typed: Up and Down one step more or less)
        if let Some((k, _, _, _)) = &self.editing {
            if let (Some(step), Input::Func(f @ (Func::Up | Func::Down))) = (self.spin_of(*k), i) {
                let step = if *f == Func::Up { step } else { -step };
                if let Some((_, _, bufs, fresh)) = &mut self.editing {
                    bufs[0] = spun(&bufs[0], step);
                    *fresh = true;
                }
                return Outcome::Keep;
            }
        }
        // (a value of an entry of an open group typed in place)
        if let Some((c, e, buf, fresh)) = &mut self.inline_edit {
            let (c, e) = (*c, *e);
            match i {
                Input::Char(ch) => {
                    if *fresh {
                        buf.clear();
                        *fresh = false;
                    }
                    buf.push(*ch);
                }
                Input::Func(Func::Backspace) => {
                    // (the value as it came is selected: Backspace takes it all)
                    if std::mem::take(fresh) {
                        buf.clear();
                    }
                    buf.pop();
                }
                Input::Func(Func::Enter | Func::Tab | Func::Exit) => {
                    let v = buf.clone();
                    self.inline_edit = None;
                    // (6.x: left as it was shown, nothing changes)
                    let was = self.inline_item(c, e).and_then(|it| (it.value)(wp).first().map(|v| v.trim_end_matches("▲▼").trim().to_string()));
                    if crate::dlg::on() && was.as_deref() == Some(v.as_str()) {
                        return Outcome::Keep;
                    }
                    if let Some(Edit::Fields(f)) = self.inline_item(c, e).map(|it| &it.edit) {
                        let f = f.clone();
                        f(wp, vec![v]);
                        wp.after_edit();
                    }
                }
                Input::Func(Func::Cancel | Func::Esc) => self.inline_edit = None,
                // (a spinner, `25  ▲▼`: Up one more, Down one less)
                Input::Func(f @ (Func::Up | Func::Down)) => {
                    let spinner = self.inline_item(c, e).is_some_and(|it| (it.value)(wp).first().is_some_and(|v| v.contains("▲▼")));
                    if let (true, Some((_, _, buf, fresh))) = (spinner, self.inline_edit.as_mut()) {
                        if let Ok(n) = buf.trim().parse::<u32>() {
                            *buf = if *f == Func::Up { n.saturating_add(1) } else { n.saturating_sub(1).max(1) }.to_string();
                            *fresh = true;
                        }
                    }
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        let file = self.types_file();
        if let Some((it, sub, bufs, fresh)) = &mut self.editing {
            // (the value as it came: a moving key keeps it and edits it in
            // place, as 5.1 and 6.2 do; the first key typed takes its place)
            let n = bufs[*sub].chars().count();
            // (a value as it came has no place of the cursor yet: one from
            // a field before, or from this one before Enter, is forgotten)
            if *fresh {
                self.caret = None;
            }
            let at = if *fresh { None } else { self.caret.filter(|&c| c < n) };
            match i {
                Input::Char(c) => {
                    if *fresh {
                        bufs[*sub].clear();
                        *fresh = false;
                        self.caret = None;
                    }
                    match self.caret.filter(|&c| c < bufs[*sub].chars().count()) {
                        Some(k) => {
                            let b = char_byte(&bufs[*sub], k);
                            bufs[*sub].insert(b, *c);
                            self.caret = Some(k + 1);
                        }
                        None => bufs[*sub].push(*c),
                    }
                }
                // Shift-Ins, Ctrl-V in the name of a file or directory: the
                // first line of the clipboard, as if typed
                i if file && crate::screens::is_paste(i) => {
                    if let Some(s) = crate::fileprompt::paste_name(wp) {
                        if *fresh {
                            bufs[*sub].clear();
                            *fresh = false;
                            self.caret = None;
                        }
                        match self.caret.filter(|&c| c < bufs[*sub].chars().count()) {
                            Some(k) => {
                                let b = char_byte(&bufs[*sub], k);
                                bufs[*sub].insert_str(b, &s);
                                self.caret = Some(k + s.chars().count());
                            }
                            None => bufs[*sub].push_str(&s),
                        }
                    }
                }
                Input::Func(Func::Backspace) => {
                    // (6.x: the value as it came is selected: Backspace
                    // takes it all, as the first key typed takes its place)
                    if *fresh && crate::dlg::on() {
                        bufs[*sub].clear();
                        self.caret = None;
                    }
                    *fresh = false;
                    match at {
                        Some(0) => {}
                        Some(k) => {
                            let b = char_byte(&bufs[*sub], k - 1);
                            bufs[*sub].remove(b);
                            self.caret = Some(k - 1);
                        }
                        None => {
                            bufs[*sub].pop();
                        }
                    }
                }
                Input::Func(Func::Del) => {
                    if *fresh && crate::dlg::on() {
                        bufs[*sub].clear();
                        self.caret = None;
                    } else {
                        let k = if *fresh { 0 } else { at.unwrap_or(n) };
                        if k < n {
                            let b = char_byte(&bufs[*sub], k);
                            bufs[*sub].remove(b);
                            self.caret = Some(k);
                        }
                    }
                    *fresh = false;
                }
                Input::Func(Func::Left) => {
                    self.caret = Some(if *fresh { 0 } else { at.unwrap_or(n).saturating_sub(1) });
                    *fresh = false;
                }
                Input::Func(Func::Right) => {
                    self.caret = if *fresh { None } else { at.map(|k| k + 1).filter(|&k| k < n) };
                    *fresh = false;
                }
                Input::Func(Func::Home) => {
                    self.caret = Some(0);
                    *fresh = false;
                }
                Input::Func(Func::End) => {
                    self.caret = None;
                    *fresh = false;
                }
                Input::Func(Func::Enter) | Input::Func(Func::Down) | Input::Func(Func::Tab) => {
                    if *sub + 1 < bufs.len() {
                        *sub += 1;
                        *fresh = true;
                    } else {
                        let (k, vals) = (*it, bufs.clone());
                        self.editing = None;
                        if let (Edit::Fields(f), false) = (&self.items[k].edit, self.unchanged(wp, k, &vals)) {
                            let f = f.clone();
                            f(wp, vals);
                            wp.after_edit();
                        }
                    }
                }
                Input::Func(Func::Up) => {
                    let first = usize::from((self.headings || self.checks.contains(&self.items[*it].key)) && bufs.len() > 1);
                    if *sub > first {
                        *sub -= 1;
                        *fresh = true;
                    }
                }
                Input::Func(Func::Cancel) => self.editing = None,
                Input::Func(Func::Exit) => {
                    // F7 while typing a value accepts it and returns to the
                    // menu (a second F7 then leaves the menus).
                    let (k, vals) = (*it, bufs.clone());
                    self.editing = None;
                    if let (Edit::Fields(f), false) = (&self.items[k].edit, self.unchanged(wp, k, &vals)) {
                        let f = f.clone();
                        f(wp, vals);
                        wp.after_edit();
                    }
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        // the 6.x box in bands: a group open in place takes the keys of its entries
        if let Some(mut o) = self.open.filter(|_| crate::dlg::on()) {
            match o.input(i, crate::dlg::entries(&self.title, o.key)) {
                crate::dlg::InGroup::Keep => {
                    self.open = Some(o);
                    return Outcome::Keep;
                }
                crate::dlg::InGroup::Choose(n) => {
                    let Some(k) = self.items.iter().position(|it| it.key == o.key) else { return Outcome::Keep };
                    return self.choose_entry(wp, k, n);
                }
                crate::dlg::InGroup::Leave(_) => self.open = None,
                crate::dlg::InGroup::Shut => {
                    self.open = None;
                    return Outcome::Keep;
                }
                crate::dlg::InGroup::Pass => {}
            }
        }
        // the 6.x box: Tab and the arrows move the focus, Enter acts on it
        if crate::dlg::on() {
            if let Some(fwd) = crate::dlg::focus_step(i) {
                self.move_focus(fwd);
                return Outcome::Keep;
            }
            // (Space too, on an item; on Close it closes as before)
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus < self.items.len() {
                return self.choose(wp, self.focus);
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) && self.focus == CANCEL_FOCUS && self.cancel.is_some() {
                return self.input(wp, &Input::Func(Func::Cancel));
            }
        }
        match i {
            Input::Func(Func::Cancel | Func::Esc) if crate::dlg::on() && self.cancel.is_some() => {
                if let Some(f) = self.cancel.clone() {
                    f(wp);
                    wp.after_edit();
                }
                self.cancelled = true;
                Outcome::Close
            }
            Input::Func(Func::Exit) | Input::Func(Func::Cancel) | Input::Func(Func::Enter) | Input::Char('0') | Input::Char(' ') => {
                if matches!(i, Input::Func(Func::Exit)) {
                    // F7 returns all the way to the document
                    return Outcome::CloseAll;
                }
                Outcome::Close
            }
            Input::Char(c) => {
                let lc = c.to_ascii_lowercase();
                match self.item_for(lc) {
                    Some(k) => self.choose(wp, k),
                    // (5.1: a key that is no choice goes back as Space)
                    None if !self.strays_kept && crate::screens::leaves_51(i) => Outcome::Close,
                    None => Outcome::Keep,
                }
            }
            _ if !self.strays_kept && crate::screens::leaves_51(i) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }

    #[cfg(test)]
    fn is_form(&self) -> bool {
        true
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        // (tests: the keys of the items, in both interfaces; 5.1 without
        // the extras Setup hides)
        #[cfg(test)]
        crate::dlg::note_answers(&self.title, self.items.iter().filter(|it| crate::dlg::on() || !crate::dlg::hidden(&self.title, it.key)).map(|it| crate::dlg::answer(it.key, it.labels[0])).collect(), self.items.iter().filter(|it| matches!(it.edit, Edit::Sub(_))).map(|it| it.key).collect());
        if crate::dlg::on() {
            self.draw_box(wp, g);
            return;
        }
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        g.clear(st);
        g.text(0, 0, &self.title, wp.strong());
        let mut row = 2usize;
        let mut cursor = None;
        #[cfg(test)]
        DRAWN.with(|d| {
            let mut d = d.borrow_mut();
            d.0.clear();
            d.1 = self.items.iter().filter(|it| matches!(it.edit, Edit::Sub(_))).map(|it| it.key).collect();
            if self.footer.lines().any(|l| l.chars().count() >= g.cols) {
                d.0.push(format!("{}: the bottom line is cut: {}", self.title, self.footer));
            }
        });
        // an empty line between the choices; a menu longer than the screen
        // loses empty lines: first those between the choices 5.1 does not
        // have (letter keys, at the end), which then stand together, and
        // then the others, the last first
        let n = self.items.len();
        let letters = |k: usize| self.items[k].key.is_alphabetic() && self.items.get(k + 1).is_some_and(|n| n.key.is_alphabetic());
        let need = 2 + self.items.iter().map(|it| it.labels.len()).sum::<usize>() + n.saturating_sub(1);
        let mut squeeze = need.saturating_sub(g.rows.saturating_sub(1));
        let mut tight = vec![false; n];
        for pass in [true, false] {
            for k in (0..n.saturating_sub(1)).rev() {
                if squeeze > 0 && !tight[k] && letters(k) == pass {
                    tight[k] = true;
                    squeeze -= 1;
                }
            }
        }
        for (k, it) in self.items.iter().enumerate() {
            let vals = (it.value)(wp);
            for (s, label) in it.labels.iter().enumerate() {
                if s == 0 {
                    g.text_key(5, row, it.key, st, hi);
                    // (a label without a marked letter: its first one, when it takes the item)
                    let first = label.chars().position(|c| c.is_alphabetic()).filter(|_| !label.contains('~'));
                    let first = first.filter(|&n| label.chars().nth(n).is_some_and(|c| self.item_for(c.to_ascii_lowercase()) == Some(k)));
                    let mut shown: String = label.to_string();
                    if let Some((at, _)) = first.and_then(|n| label.char_indices().nth(n)) {
                        shown.insert(at, '~');
                    }
                    let end = g.text_mn(9, row, &shown, st, hi);
                    wp.hit(row, 5, end.max(60), crate::ui::HitAction::Input(Input::Char(it.key)));
                } else {
                    g.text_mn(9, row, label, st, hi);
                }
                let mut v = vals.get(s).cloned().unwrap_or_default();
                // a value longer than the line: its start and "…"; while
                // it is typed, its end
                let room = g.cols.saturating_sub(self.value_col + 1);
                let mut typed = false;
                if let Some((ei, es, bufs, _)) = &self.editing {
                    if *ei == k {
                        v = bufs[s].clone();
                        typed = true;
                        let n = v.chars().count();
                        if *es == s {
                            let (t, at) = self.typed_view(&v, room);
                            v = t;
                            cursor = Some((self.value_col + at, row));
                        } else if n > room {
                            v = v.chars().skip(n - room).collect();
                        }
                    }
                }
                if !typed && v.chars().count() > room {
                    v = fit_value(&v, room);
                }
                #[cfg(test)]
                if !v.is_empty() && 9 + crate::dlg::width(label) >= self.value_col {
                    DRAWN.with(|d| d.borrow_mut().0.push(format!("{}: \"{}\" runs into its value \"{v}\"", self.title, label)));
                }
                #[cfg(test)]
                if 9 + crate::dlg::width(label) > g.cols {
                    DRAWN.with(|d| d.borrow_mut().0.push(format!("{}: \"{}\" is cut", self.title, label)));
                }
                // (a value with codes in it: only these are bold, as in 5.1)
                if label.contains("Style for Number") {
                    g.text_codes(self.value_col, row, &v, st, wp.strong());
                } else {
                    g.text(self.value_col, row, &v, wp.strong());
                }
                row += 1;
            }
            if !tight[k] {
                row += 1;
            }
        }
        let fr = g.rows - 1;
        if let Some(ci) = self.choice {
            if let Edit::Choice(opts, _) = &self.items[ci].edit {
                // a list longer than the screen is wide continues on a
                // second line
                let len = |o: &&str| o.chars().filter(|&ch| ch != '~').count() + 4;
                let total: usize = opts.iter().map(len).sum::<usize>() + 3;
                let mut row = if total > g.cols && fr > 0 { fr - 1 } else { fr };
                g.fill_row(row, 0, g.cols, ' ', st);
                let mut c = 0;
                for (n, o) in choice_letters(opts).iter().enumerate() {
                    if c + len(&o.as_str()) + 3 > g.cols && row < fr {
                        row += 1;
                        g.fill_row(row, 0, g.cols, ' ', st);
                        c = 0;
                    }
                    c = g.text(c, row, &format!("{} ", n + 1), hi);
                    c = g.text_mn(c, row, o, st, hi);
                    if n + 1 < opts.len() {
                        c = g.text(c, row, "; ", st);
                    }
                }
                let c = g.text_answer(c, row, "0", st, hi);
                g.cursor = Some((c - 1, row));
            }
        } else {
            // (a bottom line of two lines: the legend above the selection)
            let n = self.footer.lines().count().max(1);
            let mut c = 1;
            for (k, l) in self.footer.lines().enumerate() {
                let row = (fr + 1 + k).saturating_sub(n);
                c = g.text_hint(0, row, l, st, wp.strong());
                if let Some(at) = l.find("Selection: 0") {
                    g.text(crate::grid::width(&l[..at]), row, "Selection: 0", wp.strong());
                }
            }
            // (an error, as a path that is not there, on the bottom line as 5.1 has it)
            if let Some(m) = wp.message.as_deref().filter(|m| m.starts_with("ERROR") || m.starts_with("NOTE: ")) {
                g.fill_row(fr, 0, g.cols, ' ', st);
                c = g.text(0, fr, m, wp.strong()) + 1;
            }
            g.cursor = cursor.or(Some((c - 1, fr)));
        }
    }
}

#[cfg(test)]
thread_local! {
    /// Of the Form drawn last (5.1 screen): its faults (a label that runs
    /// into its value, a cut line) and the keys that open a further menu.
    pub static DRAWN: std::cell::RefCell<(Vec<String>, Vec<char>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
}


pub fn format_menu(wp: &mut Wp) {
    // QuickFormat is on: Shift-F8 gives the Block the copied format
    if wp.ed_ref().block_anchor.is_some() && crate::extras::quick_armed().is_some() {
        crate::extras::quickformat(wp);
        return;
    }
    // (6.2: with Block on the Format box opens, Block Protect is 7, 1 there)
    if !crate::dlg::on() && crate::fmtmenu::block_protect(wp) {
        return;
    }
    let sub = |key: char, label: &'static str, f: fn() -> Box<dyn Screen>| Item { key, labels: vec![label], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(move |_| f())) };
    if crate::dlg::on() {
        // the Format box of 6.x, with its numbers
        let items = vec![
            sub('1', "~Line...", format_line),
            sub('2', "~Margins...", crate::fmtmenu::format_margins),
            sub('3', "~Page...", format_page),
            sub('4', "~Document...", format_document),
            sub('5', "~Header/Footer/Watermark...", crate::fmtmenu::format_header_footer),
            sub('6', "~Character...", crate::fmtmenu::format_character),
            sub('7', "~Other...", format_other),
            Item { key: '8', labels: vec!["Make ~It Fit..."], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(crate::extras::fit_screen)) },
            Item { key: '9', labels: vec!["~QuickFormat..."], value: Rc::new(|_| vec![]), edit: Edit::Action(Rc::new(crate::extras::quickformat)) },
        ];
        wp.push(Box::new(FormatOverview { form: Form::new("Format", items) }));
        return;
    }
    let items = vec![
        Item { key: '1', labels: vec!["~Line"], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(|_| format_line())) },
        Item { key: '2', labels: vec!["~Page"], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(|_| format_page())) },
        Item { key: '3', labels: vec!["~Document"], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(|_| format_document())) },
        Item { key: '4', labels: vec!["~Other"], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(|_| format_other())) },
        // (not in 5.1: letters, so that its numbers stay)
        Item { key: 'M', labels: vec!["~Make It Fit"], value: Rc::new(|_| vec![]), edit: Edit::Sub(Rc::new(crate::extras::fit_screen)) },
        Item { key: 'Q', labels: vec!["~QuickFormat"], value: Rc::new(|_| vec![]), edit: Edit::Action(Rc::new(crate::extras::quickformat)) },
    ];
    let mut f = Form::new("Format", items);
    f.footer = "Selection: 0".into();
    wp.push(Box::new(FormatOverview { form: f }));
}

/// The Format main screen shows a summary of each group under the items.
struct FormatOverview {
    form: Box<Form>,
}

impl Screen for FormatOverview {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Menu(155)
    }
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn ok_parent(&self) -> bool {
        crate::dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match self.form.input(wp, i) {
            Outcome::Push(s) => Outcome::Push(s),
            o => o,
        }
    }
    #[cfg(test)]
    fn is_form(&self) -> bool {
        true
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() {
            // the box shows the four choices; the summary of each belongs to the 5.1 screen
            self.form.draw(wp, g);
            return;
        }
        // (tests: the keys of the items, as `Form::draw` notes them)
        #[cfg(test)]
        crate::dlg::note_answers(&self.form.title, self.form.items.iter().filter(|it| !crate::dlg::hidden("Format", it.key)).map(|it| crate::dlg::answer(it.key, it.labels[0])).collect(), self.form.items.iter().filter(|it| matches!(it.edit, Edit::Sub(_))).map(|it| it.key).collect());
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        g.clear(st);
        g.text(0, 0, "Format", wp.strong());
        let groups: [(&str, &str, [&str; 8]); 4] = [
            ("1", "~Line", [
                "Hyphenation", "Line Spacing", "Justification", "Margins Left/Right", "Line Height", "Tab Set", "Line Numbering",
                "Widow/Orphan Protection",
            ]),
            ("2", "~Page", [
                "Center Page (top to bottom)", "Page Numbering", "Force Odd/Even Page", "Paper Size/Type", "Headers", "Suppress", "Footers",
                "Margins Top/Bottom",
            ]),
            ("3", "~Document", ["Display Pitch", "Redline Method", "Initial Codes/Font", "Summary", "", "", "", ""]),
            ("4", "~Other", [
                "Advance", "Overstrike", "Conditional End of Page", "Printer Functions", "Decimal Characters", "Underline Spaces/Tabs",
                "Language", "Border Options",
            ]),
        ];
        let mut row = 2;
        for (k, name, subs) in groups {
            g.text_key(5, row, k, st, hi);
            let end = g.text_mn(9, row, name, st, hi);
            wp.hit(row, 5, end.max(40), crate::ui::HitAction::Input(Input::Char(k.chars().next().unwrap())));
            row += 1;
            // (25 lines hold the four groups only without this blank line)
            if g.rows > 30 {
                row += 1;
            }
            for pair in subs.chunks(2) {
                if pair[0].is_empty() {
                    break;
                }
                g.text(10, row, pair[0], st);
                g.text(43, row, pair[1], st);
                row += 1;
            }
            row += 1;
            if row >= g.rows - 1 {
                break;
            }
        }
        let fr = g.rows - 1;
        // not in 5.1: two letters on the line above the selection
        let xr = row.min(fr.saturating_sub(1));
        // (the two choices from 6.x, unless Setup hides them)
        for (col, key, name) in [(5, 'M', "~Make It Fit"), (39, 'Q', "~QuickFormat")].into_iter().filter(|_| crate::dlg::extras()) {
            g.text_key(col, xr, key, st, hi);
            let end = g.text_mn(col + 4, xr, name, st, hi);
            wp.hit(xr, col, end, crate::ui::HitAction::Input(Input::Char(key)));
        }
        let c = g.text(0, fr, "Selection: 0", hi);
        g.cursor = Some((c - 1, fr));
    }
}


fn format_line() -> Box<dyn Screen> {
    crate::fmtmenu::format_line()
}

fn format_page() -> Box<dyn Screen> {
    crate::fmtmenu::format_page()
}

fn format_document() -> Box<dyn Screen> {
    crate::fmtmenu::format_document()
}

pub(crate) fn summary_form() -> Box<dyn Screen> {
    let field = |key: char, label: &'static str, get: fn(&Summary) -> &String, set: fn(&mut Summary, String)| Item {
        key,
        labels: vec![label],
        value: Rc::new(move |wp: &Wp| vec![get(&wp.ed_ref().doc.summary).clone()]),
        edit: Edit::Fields(Rc::new(move |wp: &mut Wp, v: Vec<String>| {
            let e = wp.ed();
            set(&mut e.doc.summary, v[0].clone());
            e.modified = true;
        })),
    };
    let items = vec![
        field('1', crate::dlg::by_ui("Descriptive ~Name", "~Descriptive Name"), |s| &s.descriptive_name, |s, v| s.descriptive_name = v),
        field('2', "~Subject/Account", |s| &s.subject, |s, v| s.subject = v),
        field('3', crate::dlg::by_ui("Au~thor", "~Author"), |s| &s.author, |s, v| s.author = v),
        field('4', crate::dlg::by_ui("Typ~ist", "~Typist"), |s| &s.typist, |s, v| s.typist = v),
        field('5', crate::dlg::by_ui("Co~mments", "~Comments"), |s| &s.comments, |s, v| s.comments = v),
    ];
    Form::new("Document Summary", items)
}

fn format_other() -> Box<dyn Screen> {
    crate::fmtmenu::format_other()
}

// ================================================================= Setup

pub fn setup_menu(wp: &mut Wp) {
    crate::setup::setup_menu(wp);
}

// ================================================================== Date

pub const MONTHS_EN: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub const MONTHS_DE: [&str; 12] =
    ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
pub const DAYS_EN: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
pub const DAYS_DE: [&str; 7] = ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"];

/// Expand a WP 5.1 date format string.
/// 1 day, 2 month no., 3 month word, 4 year, 5 yy, 6 weekday,
/// 7 hour(24), 8 hour(12), 9 minute, 0 am/pm.  As in 5.1 (measured): `%`
/// or `$` in front of 1 to 9 pads a number below 10 (`%` with a zero, `$`
/// with a space) and shortens a month or weekday to three letters;
/// elsewhere (in front of 0, another character or at the end) it is text.
pub fn format_date(fmt: &str, german: bool) -> String {
    // `%s`: the seconds, of 6.2 (5.1 has no character for them)
    let fmt = crate::datefmt51::with_seconds(fmt, "\u{1}");
    let s = format_date_of(&fmt, german, crate::sys::now_local());
    if !s.contains('\u{1}') {
        return s;
    }
    let sec = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() % 60);
    s.replace('\u{1}', &format!("{sec:02}"))
}

/// The same for a given (year, month, day, hour, minute, weekday 0=Sunday).
pub fn format_date_of(fmt: &str, german: bool, (y, mo, d, h, mi, wd): (i64, u32, u32, u32, u32, u32)) -> String {
    let months = if german { MONTHS_DE } else { MONTHS_EN };
    let days = if german { DAYS_DE } else { DAYS_EN };
    let mut out = String::new();
    // the % or $ in front of this character
    let mut modifier: Option<char> = None;
    let chars: Vec<char> = fmt.chars().collect();
    for (k, &c) in chars.iter().enumerate() {
        let num = |v: u32| match modifier {
            Some('%') => format!("{v:02}"),
            Some(_) => format!("{v:>2}"),
            None => format!("{v}"),
        };
        let word = |w: &str| if modifier.is_some() { w.chars().take(3).collect() } else { w.to_string() };
        match c {
            '%' | '$' if chars.get(k + 1).is_some_and(|n| ('1'..='9').contains(n)) => {
                modifier = Some(c);
                continue;
            }
            '1' => out.push_str(&num(d)),
            '2' => out.push_str(&num(mo)),
            '3' => out.push_str(&word(months[(mo - 1) as usize])),
            '4' => out.push_str(&y.to_string()),
            '5' => out.push_str(&format!("{:02}", y % 100)),
            '6' => out.push_str(&word(days[wd as usize])),
            '7' => out.push_str(&num(h)),
            '8' => out.push_str(&num(if h % 12 == 0 { 12 } else { h % 12 })),
            '9' => out.push_str(&format!("{mi:02}")),
            '0' => out.push_str(if h < 12 { "am" } else { "pm" }),
            c => out.push(c),
        }
        modifier = None;
    }
    out
}

pub fn date_menu(wp: &mut Wp) {
    if crate::dlg::on() {
        wp.push(crate::datebox62::open());
        return;
    }
    wp.push(date_menu_line());
}

/// The prompt for the date format of the 6.x interface.
pub fn date_format_prompt(wp: &Wp) -> Box<dyn Screen> {
    let cur = wp.date_format();
    Prompt::new("Date Format:", &cur, |wp, s| {
        if let Some(s) = s {
            wp.set_date_format(&s);
        }
        None
    }).keep_text()
}

/// Choice `k` of Shift-F5: 0 Date Text, 1 Date Code, 2 Date Format,
/// 3 Outline, 4 Para Num, 5 Define.
pub fn date_choice(wp: &mut Wp, k: usize) -> Option<Box<dyn Screen>> {
    match k {
        0 => {
            let s = format_date(&wp.date_format(), crate::fmtmenu::german_dates(wp));
            for c in s.chars() {
                wp.ed().insert_char(c);
            }
            wp.after_edit();
            None
        }
        1 => {
            let f = wp.date_format();
            wp.ed().insert_code(Code::DateCode(f));
            wp.after_edit();
            None
        }
        // 5.1: the screen of the date format characters
        2 if !crate::dlg::on() => Some(crate::datefmt51::screen(wp)),
        2 => Some(crate::datebox62::formats(wp)),
        // (5.1: a key that is no choice of Outline goes back to this menu)
        3 if crate::dlg::on() => Some(crate::styles_ui::outline_menu()),
        3 => {
            let mut m = crate::styles_ui::outline_menu_line();
            m.on_cancel = Some(Box::new(|_| Some(date_menu_line() as Box<dyn Screen>)));
            Some(m as Box<dyn Screen>)
        }
        4 => Some(crate::styles_ui::para_num_prompt()),
        _ => Some(crate::styles_ui::define_screen_51(wp)),
    }
}

/// The menu of Shift-F5 in the 5.1 interface (Outline, Define and Date
/// Format come back to it).
pub fn date_menu_line() -> Box<MenuLine> {
    MenuLine::new(&["Date ~Text", "Date ~Code", "Date ~Format", "~Outline", "~Para Num", "~Define"], date_choice)
}

/// Alt-F1 in the 6.x interface: the Writing Tools box (5.1: the Thesaurus).
pub fn writing_tools(wp: &mut Wp) {
    crate::wtools::writing_tools(wp);
}

// =============================================================== Compose

pub struct Compose {
    first: Option<char>,
}

pub fn compose() -> Box<dyn Screen> {
    if crate::dlg::on() { return crate::chargrid::screen(); } // (the box of the character sets)
    Box::new(Compose { first: None })
}

/// Put what Compose made where Compose was pressed: a prompt under it
/// (Search, Replace…) takes it, else it goes into the document.
pub fn put_composed(wp: &mut Wp, s: &str) {
    if let Some(top) = wp.screens.last_mut() {
        if top.take_text(s) {
            return;
        }
    }
    for c in s.chars() {
        wp.ed().insert_char(c);
    }
    wp.after_edit();
}

/// Digraphs for Compose (Ctrl-2 / Ctrl-V), WP 5.1 style: two characters
/// in either order.
pub fn compose_pair(a: char, b: char) -> Option<char> {
    let table: &[(&str, char)] = &[
        ("a\"", 'ä'), ("o\"", 'ö'), ("u\"", 'ü'), ("A\"", 'Ä'), ("O\"", 'Ö'), ("U\"", 'Ü'), ("e\"", 'ë'), ("i\"", 'ï'), ("y\"", 'ÿ'),
        ("E\"", 'Ë'), ("I\"", 'Ï'), ("ss", 'ß'), ("a'", 'á'), ("e'", 'é'), ("i'", 'í'), ("o'", 'ó'), ("u'", 'ú'), ("y'", 'ý'),
        ("A'", 'Á'), ("E'", 'É'), ("I'", 'Í'), ("O'", 'Ó'), ("U'", 'Ú'), ("a`", 'à'), ("e`", 'è'), ("i`", 'ì'), ("o`", 'ò'),
        ("u`", 'ù'), ("A`", 'À'), ("E`", 'È'), ("I`", 'Ì'), ("O`", 'Ò'), ("U`", 'Ù'), ("a^", 'â'), ("e^", 'ê'), ("i^", 'î'),
        ("o^", 'ô'), ("u^", 'û'), ("A^", 'Â'), ("E^", 'Ê'), ("I^", 'Î'), ("O^", 'Ô'), ("U^", 'Û'), ("n~", 'ñ'), ("N~", 'Ñ'),
        ("a~", 'ã'), ("o~", 'õ'), ("A~", 'Ã'), ("O~", 'Õ'), ("c,", 'ç'), ("C,", 'Ç'), ("ae", 'æ'), ("AE", 'Æ'), ("oe", 'œ'),
        ("OE", 'Œ'), ("o/", 'ø'), ("O/", 'Ø'), ("ao", 'å'), ("AO", 'Å'), ("!!", '¡'), ("??", '¿'), ("<<", '«'), (">>", '»'),
        ("--", '–'), ("-=", '—'), ("c/", '¢'), ("L-", '£'), ("Y=", '¥'), ("E=", '€'), ("co", '©'), ("ro", '®'), ("tm", '™'),
        ("so", '§'), ("P|", '¶'), ("+-", '±'), ("12", '½'), ("14", '¼'), ("34", '¾'), ("*.", '•'), ("..", '…'), ("^o", '°'),
        ("x*", '×'), (":-", '÷'), ("<=", '≤'), (">=", '≥'), ("=/", '≠'), (",,", '„'), ("''", '\u{201d}'), ("``", '\u{201c}'),
        ("'<", '\u{2018}'), ("'>", '\u{2019}'), ("**", '●'), ("*o", '◦'), ("*O", '○'), ("/2", '½'), ("/4", '¼'),
    ];
    for (k, v) in table {
        let mut it = k.chars();
        let (x, y) = (it.next().unwrap(), it.next().unwrap());
        if (x == a && y == b) || (x == b && y == a) {
            return Some(*v);
        }
    }
    None
}

impl Screen for Compose {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Char(c) => {
                if let Some(a) = self.first {
                    // (not in 5.1: U+, u or x and a hexadecimal digit begin a code: `U+1E62`)
                    if crate::chargrid::starts_hex(a, *c) {
                        return Outcome::Replace(Prompt::new("Key =", &format!("{a}{c}"), |wp, s| {
                            if let Some(s) = s {
                                match crate::chargrid::hex_number(&s).and_then(crate::chargrid::insertable) {
                                    Some(ch) => put_composed(wp, &ch.to_string()),
                                    None => wp.flash("ERROR: Invalid entry"),
                                }
                            }
                            None
                        }).keep_text());
                    }
                    if let Some(ch) = compose_pair(a, *c) {
                        put_composed(wp, &ch.to_string());
                    }
                    return Outcome::Close;
                }
                if c.is_ascii_digit() {
                    // WP character set number: "1,23"
                    let first = *c;
                    return Outcome::Replace(Prompt::new("Key =", &first.to_string(), |wp, s| {
                        if let Some(s) = s {
                            if let Some((set, n)) = s.split_once(',') {
                                if let (Ok(set), Ok(n)) = (set.trim().parse::<u8>(), n.trim().parse::<u16>()) {
                                    if let Some(ch) = crate::wpchars::wp_to_unicode(set, n) {
                                        put_composed(wp, &ch.to_string());
                                    }
                                }
                            }
                        }
                        None
                    }).keep_text());
                }
                self.first = Some(*c);
                Outcome::Keep
            }
            // (from 6.x: the Compose key again opens the table of characters)
            Input::Func(Func::Compose) if self.first.is_none() && crate::dlg::extras() => Outcome::Replace(crate::chargrid::screen()),
            _ => Outcome::Close,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
        let mut c = g.text(0, row, "Key = ", wp.strong());
        if let Some(a) = self.first {
            c = g.text(c, row, &a.to_string(), wp.strong());
        }
        let hint = crate::chargrid::hint();
        if self.first.is_none() && c + hint.len() + 4 < g.cols {
            g.text(g.cols - hint.len() - 1, row, hint, wp.theme.normal);
        }
        g.cursor = Some((c, row));
    }
}

// ================================================================== Help

pub fn help(wp: &mut Wp) {
    crate::help::open(wp);
}

// ================================================================= Print

pub fn print_menu(wp: &mut Wp) {
    crate::print::print_menu(wp);
}

pub fn print_file(wp: &mut Wp, p: &std::path::Path) {
    crate::print::print_file(wp, p);
}

// ================================================================ Screen

pub fn screen_menu(wp: &mut Wp) {
    // (6.2: its own box, measured on the real 6.2: `screen62`)
    if crate::dlg::on() {
        return crate::screen62::open(wp);
    }
    wp.ed().relayout();
    // after the three choices of 5.1: Page Mode / Text Mode (and Zoom)
    let mut items = vec!["~Window", "~Line Draw", "~Rewrite"];
    items.extend(crate::pagemode::screen_items(wp));
    // 6.x: Setup... (Shift-F1) at the foot of the box opens Screen Setup
    let setup = crate::dlg::on().then_some(items.len());
    if setup.is_some() {
        items.push("~Setup...  Shft+F1");
    }
    // 6.x: 1 Window, 2 Text, 4 Page, 5 Line Draw, 7 Zoom; Rewrite is a button there
    let keys62: String = items.iter().map(|it| match *it {
        "~Window" => '1',
        "~Text Mode" => '2',
        "~Graphics Mode" => '3',
        "~Page Mode" => '4',
        "~Line Draw" => '5',
        "~Zoom" => '7',
        _ => ' ',
    }).collect();
    let line =
        MenuLine::new(&items, move |wp, k| {
        match k {
            _ if Some(k) == setup => return Some(crate::setup::screen_setup62()),
            3.. => return crate::pagemode::screen_pick(wp, k - 3),
            // 6.2: the box Window (Minimize, Frame, Move, Size...); 5.1: the split screen
            0 if crate::dlg::on() => return Some(crate::frames::window_box()),
            0 => {
                return Some(Prompt::for_window(wp) as Box<dyn Screen>);
            }
            1 => return Some(Box::new(crate::linedraw::LineDraw::new()) as Box<dyn Screen>),
            _ => wp.ed().relayout(),
        }
        None
    })
        .func_pick(Func::Screen, 2)
        .title62("Screen")
        .keys62(&keys62);
    match setup {
        Some(_) => wp.push(Box::new(ScreenBox(line))),
        None => wp.push(line),
    }
}

/// The Screen box of 6.x: Shift-F1 there is its Setup... button.
struct ScreenBox(Box<MenuLine>);

impl Screen for ScreenBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Setup) => self.0.input(wp, &Input::Char('s')),
            _ => self.0.input(wp, i),
        }
    }
    fn kind(&self) -> crate::ui::ScreenKind {
        self.0.kind()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.0.mouse_select(wp, n, double)
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.0.draw(wp, g)
    }
    fn full_screen(&self) -> bool {
        self.0.full_screen()
    }
}

// ============================================================ Text In/Out

/// The Block becomes a comment (Ctrl-F5 with Block on, Yes).
pub(crate) fn block_to_comment(wp: &mut Wp) {
    if let Some(els) = wp.ed_ref().block_els() {
        let text = crate::comments::rich_text(&els);
        wp.ed().delete_block();
        wp.ed().insert_code(Code::Comment(text));
        wp.after_edit();
    }
}

pub fn text_in_out(wp: &mut Wp) {
    // Block on: 5.1 asks "Create a comment? No (Yes)", and No leaves.
    // Here No goes on to the menu with the Block still on, for what this
    // program does with a Block there (7 Document Info counts it, 8 makes
    // a link of it); with the extras hidden No leaves, as in 5.1.  The box
    // of the 6.x interface offers its choices at once, and asks under
    // Comment.
    if wp.ed_ref().block_anchor.is_some() && !crate::dlg::on() {
        wp.push(YesNo::new("Create a comment?", false, |wp, yes| {
            if yes {
                block_to_comment(wp);
                return None;
            }
            if crate::dlg::extras() { Some(text_in_out_menu()) } else { None }
        }));
        return;
    }
    wp.push(text_in_out_menu());
}

fn text_in_out_menu() -> Box<dyn Screen> {
    MenuLine::new(&[crate::dlg::by_ui("DOS ~Text", "~Dos Text"), "~Password", "Save ~As", "~Comment", "~Spreadsheet", "~Revisions", "Document ~Info", "~Link/Bookmark"], |wp, k| match k {
        5 => {
            crate::revisions::open(wp);
            None
        }
        1 => Some(crate::password::menu()),
        0 => Some(MenuLine::new(&["~Save", "~Retrieve (CR/LF to [HRt])", "R~etrieve (CR/LF to [SRt] in HZone)"], |wp, k| {
            if k == 0 {
                let label = wp.doc_label();
                let label = std::path::Path::new(&label).with_extension("txt").display().to_string();
                Some(crate::fileprompt::FilePrompt::new(Prompt::new("Document to be saved (DOS Text):", &label, |wp, s| {
                    let s = s?;
                    let p = wp.resolve_path(&s);
                    let d = wp.ed_ref().doc.plain_text(0, wp.ed_ref().doc.len()).replace('\n', "\r\n");
                    if let Err(e) = std::fs::write(&p, d) {
                        wp.flash(&format!("ERROR: {e}"));
                    }
                    None
                }), "save") as Box<dyn Screen>)
            } else {
                Some(crate::fileprompt::FilePrompt::new(Prompt::new("Document to be retrieved:", "", move |wp, s| {
                    let s = s?;
                    let p = wp.resolve_path(&s);
                    match std::fs::read(&p) {
                        Ok(b) => {
                            let mut t = crate::fileio::decode_text(&b).replace("\r\n", "\n");
                            if k == 2 {
                                // 3: a line end inside the hyphenation zone is a soft return
                                let e = wp.ed_ref();
                                let f = e.format_state_at(e.cursor);
                                let cols = ((e.doc.init.page_width - f.left - f.right) / crate::layout::COL_WPU).max(1) as usize;
                                t = dos_text_soft(&t, cols, crate::fmt::state_at(&e.doc, e.cursor).hzone.0);
                            }
                            let d = Document::from_text(&t);
                            wp.ed().insert_els(&d.els);
                        }
                        Err(e) => wp.flash(&format!("ERROR: {e}")),
                    }
                    None
                }), "open") as Box<dyn Screen>)
            }
        })
        .title62("DOS Text") as Box<dyn Screen>),
        2 => Some(crate::docinfo::save_as_menu()),
        6 => {
            crate::docinfo::open(wp);
            None
        }
        7 => Some(crate::docinfo::link_menu()),
        // (the 6.x box with a Block on: 5.1's question is asked here)
        3 if crate::dlg::on() && wp.ed_ref().block_anchor.is_some() => Some(YesNo::new("Create a comment?", false, |wp, yes| {
            if yes {
                block_to_comment(wp);
                return None;
            }
            Some(crate::comments::menu())
        }) as Box<dyn Screen>),
        3 => Some(crate::comments::menu()),
        4 => Some(crate::sheet::spreadsheet_menu()),
        _ => {
            not_yet(wp, "This Text In/Out option");
            None
        }
    })
    // (6.x has no such box: its numbers stay)
    .title62("Text In/Out")
}

/// DOS text for "Retrieve (CR/LF to [SRt] in HZone)": the lines of a
/// paragraph joined, so that they wrap as soft returns.  A line end stays
/// a hard return when the line ends to the left of the hyphenation zone
/// (the last `hzone_left` percent of a line of `cols` characters), when
/// a blank line follows, or when the line is empty.
pub fn dos_text_soft(text: &str, cols: usize, hzone_left: u8) -> String {
    // (a tab counts up to the next multiple of 8, as DOS shows it)
    let width = |l: &str| l.chars().fold(0usize, |w, c| if c == '\t' { (w / 8 + 1) * 8 } else { w + 1 });
    let zone = cols.saturating_sub(cols * hzone_left as usize / 100).max(1);
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = String::with_capacity(text.len());
    for (k, l) in lines.iter().enumerate() {
        out.push_str(l);
        let Some(next) = lines.get(k + 1) else { break };
        let soft = !l.trim().is_empty() && !next.trim().is_empty() && !l.contains('\u{c}') && width(l.trim_end()) >= zone;
        if !soft {
            out.push('\n');
        } else if !l.ends_with([' ', '-']) {
            out.push(' ');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_text_lines_in_the_hyphenation_zone_are_joined() {
        // a line of 65 characters, zone = the last 10 %: from column 59 on
        let long = "x".repeat(60);
        let t = format!("{long}\n{long}\nshort line\nnext\n\n{long}\n\nlast");
        let s = dos_text_soft(&t, 65, 10);
        assert_eq!(s, format!("{long} {long} short line\nnext\n\n{long}\n\nlast"));
        // a line that ends with a hyphen or a blank gets no further blank
        assert_eq!(dos_text_soft(&format!("{long}-\nb"), 65, 10), format!("{long}-b"));
        // choice 3 of the menu: one paragraph, soft returns only
        let dir = std::env::temp_dir().join(format!("bsw51-dostext-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("in.txt");
        std::fs::write(&f, format!("{long}\r\n{long}\r\nend.\r\n\r\nSecond.\r\n")).unwrap();
        for (choice, hard) in [('2', 5), ('3', 3)] {
            let mut wp = Wp::new(80, 25);
            wp.input(Input::Func(Func::TextInOut));
            for c in format!("1{choice}{}", f.display()).chars() {
                wp.input(Input::Char(c));
            }
            wp.input(Input::Func(Func::Enter));
            let n = wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::HRt))).count();
            assert_eq!(n, hard, "choice {choice}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Draw the menu behind `path` on 80x25; its faults go to `out`, and
    /// every menu a choice of it opens is drawn in turn.
    fn walk_forms(path: &[Input], children: &str, out: &mut Vec<String>, count: &mut usize) {
        let mut wp = Wp::new(80, 25);
        for k in path {
            wp.input(k.clone());
        }
        DRAWN.with(|d| *d.borrow_mut() = Default::default());
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let (faults, subs) = DRAWN.with(|d| d.borrow().clone());
        *count += 1;
        out.extend(faults.into_iter().map(|f| format!("{path:?}: {f}")));
        let keys: Vec<char> = if children.is_empty() { subs } else { children.chars().collect() };
        if path.len() < 6 {
            for k in keys {
                let mut p = path.to_vec();
                p.push(Input::Char(k));
                walk_forms(&p, "", out, count);
            }
        }
    }

    /// Setup, Location of Files: a long path loses its middle, in both
    /// interfaces; its end (the last folder) stays inside the screen or box.
    #[test]
    fn a_long_path_keeps_its_end() {
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut wp = Wp::new(80, 25);
            wp.settings.default_dir = Some(std::path::PathBuf::from("C:\\Users\\Somebody\\Documents\\Letters and Forms\\Archive 2026\\Correspondence\\Outgoing"));
            wp.input(Input::Func(Func::Setup));
            wp.input(Input::Char(if boxes { '5' } else { '6' }));
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let t: Vec<String> = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect()).collect();
            let l = t.iter().find(|l| l.contains("Documents")).unwrap_or_else(|| panic!("{}", t.join("\n")));
            assert!(l.contains("C:\\…\\") && l.contains("\\Outgoing"), "{boxes}: {}", t.join("\n"));
            crate::dlg::set(false);
        }
        assert_eq!(fit_value("Some long text that does not fit", 10), "Some long…");
    }

    #[test]
    fn no_label_of_a_5_1_menu_runs_into_its_value() {
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
        let (mut out, mut n) = (Vec::new(), 0);
        walk_forms(&[Input::Func(Func::Setup)], "", &mut out, &mut n);
        walk_forms(&[Input::Func(Func::Format)], "1234M", &mut out, &mut n);
        // menus behind a question or another key
        let f = |f: Func| Input::Func(f);
        let c = Input::Char;
        for path in [
            vec![f(Func::Format), c('1'), c('5'), c('y')],
            vec![f(Func::Format), c('2'), c('6')],
            vec![f(Func::Format), c('2'), c('7')],
            vec![f(Func::Footnote), c('1'), c('4')],
            vec![f(Func::Footnote), c('2'), c('4')],
            vec![f(Func::Font), c('5')],
            vec![f(Func::Graphics), c('1'), c('4')],
            // the Definition of a box: Caption Options, Content Options
            vec![f(Func::Graphics), c('1'), c('1'), c('n')],
            vec![f(Func::Graphics), c('1'), c('1'), c('p')],
        ] {
            walk_forms(&path, "", &mut out, &mut n);
        }
        assert!(n > 20, "only {n} menus drawn");
        assert!(out.is_empty(), "{}", out.join("\n"));
    }

    #[test]
    fn compose_works() {
        assert_eq!(compose_pair('a', '"'), Some('ä'));
        assert_eq!(compose_pair('"', 'a'), Some('ä'));
        assert_eq!(compose_pair('s', 's'), Some('ß'));
    }
}
