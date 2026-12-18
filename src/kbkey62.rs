//! Round 2.0.11 (issue 31): the boxes of 6.2 behind Edit Keyboard, as
//! measured on the real 6.2: Create Key / Edit Key (1 Key, 2 Description,
//! the Action Type 3 Text, 4 Command..., 5 Macro with Edit/Create Macro...,
//! Retrieve Macro... and Save Macro...), Keyboard Commands (the list behind
//! 4), Name Search (`Key:`) and the box of this program's own Move.
//!
//! A key's action is a text, a command or a macro.  In a keyboard of 6.x
//! the macro is a macro of 6.x, edited in the macro editor of 6.x macros
//! (`mac6_ui::edit_key_macro`); a keyboard of 5.1 holds macros of 5.1
//! (keystrokes), edited in the key macro editor (`MacroEdit`).

use super::*;
use crate::dlg;

/// The kind of action of a key (the radio buttons of Action Type).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Act {
    Text,
    Command,
    Macro,
}

/// What the Edit Key box edits: a copy of the key's definition.
#[derive(Clone, Debug)]
pub(super) struct Draft {
    pub(super) key: Option<KeyIn>,
    pub(super) desc: String,
    pub(super) act: Act,
    pub(super) text: String,
    /// the command: a word of the key table of 6.x (a keyboard of 6.x), a
    /// word of 5.1 (a keyboard of 5.1)
    pub(super) cmd: Option<u16>,
    /// the macro: of 6.x (the whole macro file, as a keyboard of 6.x keeps
    /// it), or of 5.1 (its words)
    pub(super) mac6: Option<Vec<u8>>,
    pub(super) mac51: Vec<u16>,
    /// the action was changed here (else the key keeps its action exactly
    /// as it was: a text or command of the file stays as the file had it)
    pub(super) changed: bool,
    /// the definition as it was (Edit)
    pub(super) orig: Option<KeyDef>,
}

impl Draft {
    fn empty() -> Draft {
        Draft { key: None, desc: String::new(), act: Act::Command, text: String::new(), cmd: None, mac6: None, mac51: vec![], changed: false, orig: None }
    }

    /// The draft of a definition: which kind of action it is.
    pub(super) fn of(d: &KeyDef, v6: bool) -> Draft {
        let mut r = Draft { key: Some(d.key), desc: d.desc.clone(), orig: Some(d.clone()), ..Draft::empty() };
        let chars = |w: &[u16]| w.iter().map(|&w| crate::wpm::word_char(w).filter(|_| matches!(w, 0x0020..=0x007E | 0x0100..=0x0CFF))).collect::<Option<String>>();
        match (&d.six, d.words.as_slice()) {
            (Some(Six::Macro(m)), _) => {
                r.act = Act::Macro;
                r.mac6 = Some(m.clone());
            }
            // (a text of the file with characters 5.1 words cannot hold)
            (Some(Six::Word(0xFF00..=0xFFFE)), _) => r.act = Act::Text,
            (Some(Six::Word(0xFE00..=0xFEFF)), _) => r.act = Act::Macro,
            (Some(Six::Word(v)), _) => r.cmd = Some(*v),
            (None, []) => {}
            (None, w) if chars(w).is_some() => {
                r.act = Act::Text;
                r.text = chars(w).unwrap_or_default();
            }
            (None, &[w]) if !v6 => r.cmd = Some(w),
            (None, &[w]) if crate::wpk::word6_of(w).is_some() => r.cmd = crate::wpk::word6_of(w),
            (None, w) => {
                r.act = Act::Macro;
                r.mac51 = w.to_vec();
            }
        }
        r
    }

    /// The new definition's action: what the key does before anything is
    /// chosen (6.2 shows the key's own command, `ALTI` for Alt+I).
    fn original(key: KeyIn, v6: bool) -> Draft {
        let (words, six) = original(v6, &key).unwrap_or_default();
        let mut d = Draft::of(&KeyDef { six, ..KeyDef::new(key, words, "") }, v6);
        d.orig = None;
        d.changed = true;
        d
    }

    /// The action as the keyboard keeps it (words, and what 6.x has besides).
    pub(super) fn action(&self, v6: bool) -> Result<(Vec<u16>, Option<Six>), String> {
        if let Some(o) = self.orig.as_ref().filter(|_| !self.changed) {
            return Ok((o.words.clone(), o.six.clone()));
        }
        match self.act {
            Act::Text => match self.text.chars().map(crate::wpm::char_word).collect::<Option<Vec<u16>>>() {
                Some(w) => Ok((w, None)),
                None => Err("ERROR: The text has a character a keyboard cannot hold".into()),
            },
            Act::Command => Ok(match self.cmd {
                None => (vec![], None),
                Some(v) if v6 => (vec![], Some(Six::Word(v))),
                Some(w) => (vec![w], None),
            }),
            Act::Macro => match (&self.mac6, self.mac51.is_empty()) {
                (Some(m), _) if v6 => Ok((vec![], Some(Six::Macro(m.clone())))),
                (_, false) => Ok((self.mac51.clone(), None)),
                _ => Err("ERROR: The key has no macro yet -- choose Edit/Create Macro".into()),
            },
        }
    }

    /// What the Action column of Edit Keyboard shows: TEXT, MACRO or the
    /// command's name (as 6.2 shows them).
    pub(super) fn column(&self, v6: bool) -> String {
        match self.act {
            Act::Text => "TEXT".into(),
            Act::Macro => "MACRO".into(),
            Act::Command => self.cmd.map(|c| cmd_name(c, v6)).unwrap_or_default(),
        }
    }

    /// What stands after "Action Type" in Edit Key: the text, the command.
    fn shown(&self, v6: bool) -> String {
        match self.act {
            Act::Text => self.text.clone(),
            Act::Macro => String::new(),
            Act::Command => self.cmd.map(|c| cmd_name(c, v6)).unwrap_or_default(),
        }
    }
}

/// The name 6.2 gives a word of its key table: `BoldKey`, `ALTI`, `VAR0`.
pub(super) fn name62(v: u16) -> String {
    match v {
        0xFDDC..=0xFDF5 => format!("ALT{}", (b'A' + (v - 0xFDDC) as u8) as char),
        0xFDF6..=0xFDFF => format!("VAR{}", v - 0xFDF6),
        _ => crate::wpk::word6_name(v),
    }
}

/// The name of a command of a key: of 6.x; of 5.1, its name in 6.x where
/// it has one, else the name of the key of 5.1.
pub(super) fn cmd_name(c: u16, v6: bool) -> String {
    if v6 {
        return name62(c);
    }
    match crate::wpk::word6_of(c).filter(|v| !matches!(v, 0x0020..=0x007E | 0x0100..=0x0CFF)) {
        Some(v) => name62(v),
        None => word_name(c),
    }
}

/// The word of 6.x a command of the list names.
fn cmd_value(name: &str) -> Option<u16> {
    let b = name.as_bytes();
    match (name.get(..3), b.len()) {
        (Some("ALT"), 4) if b[3].is_ascii_uppercase() => Some(0xFDDC + (b[3] - b'A') as u16),
        (Some("VAR"), 4) if b[3].is_ascii_digit() => Some(0xFDF6 + (b[3] - b'0') as u16),
        _ => crate::mac6_ids::IDS.iter().find(|e| e.1 == name).map(|e| 0xE000 | e.0),
    }
}

/// The commands a key can be given (Keyboard Commands): name and the word
/// the keyboard keeps (a keyboard of 5.1: only those a word of 5.1 says).
pub(super) fn commands(v6: bool) -> Vec<(&'static str, u16)> {
    CMDS62
        .iter()
        .filter_map(|&n| {
            let v = cmd_value(n)?;
            if v6 {
                return Some((n, v));
            }
            match crate::wpk::def6(v) {
                (w, None) if w.len() == 1 && !matches!(w[0], 0x0020..=0x007E | 0x0100..=0x0CFF) => Some((n, w[0])),
                _ => None,
            }
        })
        .collect()
}

/// A key as 6.2 names it: `Alt+I`, `Ctrl+F10`.
pub(super) fn label62(k: &KeyIn) -> String {
    let mut s = key_label(k);
    let mut out = String::new();
    for m in ["Shift-", "Ctrl-", "Alt-"] {
        if let Some(r) = s.strip_prefix(m) {
            out.push_str(&m.replace('-', "+"));
            s = r.to_string();
        }
    }
    out + &s
}

/// A scroll bar as 6.2 draws it beside a list: `↑`, `▒` with the `█` of
/// the place shown, `↓`.
pub(super) fn scrollbar(g: &mut Grid, x: usize, y: usize, rows: usize, first: usize, total: usize) {
    if rows < 2 {
        return;
    }
    g.put(x, y, '↑', dlg::BOX);
    g.put(x, y + rows - 1, '↓', dlg::BOX);
    let track = rows - 2;
    let thumb = if total <= rows || track == 0 { 0 } else { (first * track.saturating_sub(1)) / total.saturating_sub(rows).max(1) };
    for r in 0..track {
        g.put(x, y + 1 + r, if total <= rows || r == thumb { '█' } else { '▒' }, dlg::BOX);
    }
}

// ================================================================ Edit Key

/// The field being typed in (or the key being waited for).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fld {
    No,
    Key,
    Desc,
    Text,
}

/// The places of the box for the focus: 0 Key, 1 Description, 2 Text,
/// 3 Command, 4 Macro, 5–7 the entries of the macro, 8 OK, 9 Cancel.
const PLACES: usize = 10;
const OK: usize = 8;

/// The items of the box: key, label (`~` before the letter).
const ITEMS: [(char, &str); 5] = [('1', "~Key:"), ('2', "~Description:"), ('3', "~Text:"), ('4', "~Command..."), ('5', "~Macro")];
/// The entries of Macro (numbered once 5 opened them).
const MACRO: [(char, &str); 3] = [('1', "~Edit/Create Macro..."), ('2', "~Retrieve Macro..."), ('3', "~Save Macro...")];

/// The longest description 6.2 keeps.
const DESC_MAX: usize = 40;

pub(super) struct EditKey {
    st: St,
    /// the definition edited (None: Create, until the key pressed has one)
    idx: Option<usize>,
    d: Rc<RefCell<Draft>>,
    fld: Fld,
    line: Vec<char>,
    cur: usize,
    /// 5 Macro chosen: its entries are numbered and answer to 1 2 3
    group: bool,
    focus: dlg::Focus,
    v6: bool,
}

impl EditKey {
    /// 1 Create: the box waits for the key.
    pub(super) fn create(st: &St) -> Box<dyn Screen> {
        let v6 = st.borrow().v6;
        Box::new(EditKey { st: st.clone(), idx: None, d: Rc::new(RefCell::new(Draft::empty())), fld: Fld::Key, line: vec![], cur: 0, group: false, focus: dlg::Focus::new(0), v6 })
    }

    /// 2 Edit: the key `idx` of the list; the focus on OK.
    pub(super) fn edit(st: &St, idx: usize) -> Box<dyn Screen> {
        let s = st.borrow();
        let d = Draft::of(&s.defs[idx], s.v6);
        Box::new(EditKey { st: st.clone(), idx: Some(idx), d: Rc::new(RefCell::new(d)), fld: Fld::No, line: vec![], cur: 0, group: false, focus: dlg::Focus::new(OK), v6: s.v6 })
    }

    fn title(&self) -> &'static str {
        if self.idx.is_none() { "Create Key" } else { "Edit Key" }
    }

    /// The key pressed for 1 Key.
    fn take_key(&mut self, wp: &mut Wp, key: KeyIn) -> Outcome {
        if !crate::wpk::storable(&key, self.v6) {
            wp.flash(&crate::wpk::not_storable(&key));
            return Outcome::Keep;
        }
        let other = self.st.borrow().defs.iter().position(|d| d.key == key);
        match (self.idx, other) {
            (Some(i), Some(o)) if i != o => {
                wp.flash(&format!("ERROR: {} is already in the keyboard -- delete its mapping first", label62(&key)));
                return Outcome::Keep;
            }
            // Create with a key the keyboard has: that key is edited
            (None, Some(o)) => {
                let s = self.st.borrow();
                *self.d.borrow_mut() = Draft::of(&s.defs[o], s.v6);
                self.idx = Some(o);
            }
            (None, None) if self.d.borrow().key.is_none() => {
                let desc = self.d.borrow().desc.clone();
                *self.d.borrow_mut() = Draft { desc, ..Draft::original(key, self.v6) };
            }
            _ => {}
        }
        self.d.borrow_mut().key = Some(key);
        self.fld = Fld::No;
        self.focus.at = OK;
        Outcome::Keep
    }

    fn open_field(&mut self, f: Fld) {
        let d = self.d.borrow();
        self.line = match f {
            Fld::Desc => d.desc.chars().collect(),
            Fld::Text => d.text.chars().collect(),
            _ => vec![],
        };
        drop(d);
        self.cur = self.line.len();
        self.fld = f;
        if f == Fld::Text {
            let mut d = self.d.borrow_mut();
            d.act = Act::Text;
            d.changed = true;
        }
    }

    fn commit(&mut self) {
        let s: String = self.line.iter().collect();
        let mut d = self.d.borrow_mut();
        match self.fld {
            Fld::Desc => d.desc = s.chars().take(DESC_MAX).collect(),
            Fld::Text => {
                d.text = s;
                d.act = Act::Text;
                d.changed = true;
            }
            _ => {}
        }
        drop(d);
        self.fld = Fld::No;
    }

    /// A key while a field is typed in.
    fn field_key(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let max = if self.fld == Fld::Desc { DESC_MAX } else { 250 };
        match i {
            Input::Func(Func::Enter) => {
                self.commit();
                self.focus.at = OK;
            }
            Input::Func(Func::Tab | Func::MarRel) => {
                self.commit();
                self.focus.key(i, PLACES);
            }
            Input::Func(Func::Cancel | Func::Esc) => self.fld = Fld::No,
            Input::Func(Func::Exit) => {
                self.commit();
                return self.ok(wp);
            }
            Input::Char(c) if !c.is_control() => {
                if self.line.len() < max {
                    self.line.insert(self.cur, *c);
                    self.cur += 1;
                }
            }
            Input::Func(Func::Backspace) if self.cur > 0 => {
                self.cur -= 1;
                self.line.remove(self.cur);
            }
            Input::Func(Func::Del) if self.cur < self.line.len() => {
                self.line.remove(self.cur);
            }
            Input::Func(Func::Left) => self.cur = self.cur.saturating_sub(1),
            Input::Func(Func::Right) => self.cur = (self.cur + 1).min(self.line.len()),
            Input::Func(Func::Home) => self.cur = 0,
            Input::Func(Func::End) => self.cur = self.line.len(),
            Input::Func(Func::DelEol) => self.line.truncate(self.cur),
            _ => {}
        }
        Outcome::Keep
    }

    /// OK: the key with its description and action goes into the keyboard.
    fn ok(&mut self, wp: &mut Wp) -> Outcome {
        let d = self.d.borrow().clone();
        let Some(key) = d.key else {
            wp.flash("ERROR: No key -- choose 1 Key and press the key");
            return Outcome::Keep;
        };
        let (words, six) = match d.action(self.v6) {
            Ok(a) => a,
            Err(e) => {
                wp.flash(&e);
                return Outcome::Keep;
            }
        };
        let mut s = self.st.borrow_mut();
        let def = KeyDef { six, ..KeyDef::new(key, words, &d.desc) };
        let at = match self.idx.or_else(|| s.defs.iter().position(|x| x.key == key)) {
            Some(k) if k < s.defs.len() => {
                if s.defs[k] != def {
                    s.defs[k] = def;
                    s.modified = true;
                }
                k
            }
            _ => {
                s.defs.push(def);
                s.modified = true;
                s.defs.len() - 1
            }
        };
        // (6.2 lists the keys in the order of the key table)
        let key_at = s.defs[at].key;
        let v6 = s.v6;
        s.defs.sort_by_key(|d| crate::wpk::table_order(&d.key, v6));
        s.sel = s.defs.iter().position(|d| d.key == key_at).unwrap_or(0);
        Outcome::Close
    }

    /// Edit/Create Macro: the key's macro in the macro editor.
    fn edit_macro(&mut self, wp: &mut Wp) -> Outcome {
        self.group = false;
        self.focus.at = OK;
        let d = self.d.borrow().clone();
        let label = d.key.map(|k| label62(&k)).unwrap_or_default();
        let dd = self.d.clone();
        if !self.v6 {
            // (a keyboard of 5.1 keeps macros of 5.1: its keystrokes)
            return Outcome::Push(MacroEdit::new("Key: Action", "Key", &label, &d.desc, d.mac51.clone(), move |_wp, desc, words| {
                let mut d = dd.borrow_mut();
                d.mac51 = words;
                d.desc = desc.chars().take(DESC_MAX).collect();
                d.act = Act::Macro;
                d.changed = true;
            }));
        }
        let src = match (&d.mac6, d.mac51.is_empty()) {
            (Some(m), _) => match crate::wpk::macro6_source(m) {
                Ok(s) => s,
                Err(e) => {
                    wp.flash(&format!("ERROR: The macro of {label} cannot be read -- {e}"));
                    return Outcome::Keep;
                }
            },
            (None, false) => crate::wpk::words_source(&d.mac51).unwrap_or_default(),
            _ => String::new(),
        };
        crate::mac6_ui::edit_key_macro(wp, &format!("Macro of {label} (Ctrl-PgUp lists the commands)"), &src, move |_wp, src| {
            let mut d = dd.borrow_mut();
            d.mac6 = Some(crate::mac6::encode(src));
            d.mac51.clear();
            d.act = Act::Macro;
            d.changed = true;
        });
        Outcome::Keep
    }

    /// Retrieve Macro: a macro file becomes the key's macro.
    fn retrieve(&mut self, wp: &mut Wp) -> Outcome {
        self.group = false;
        self.focus.at = OK;
        let (dd, v6) = (self.d.clone(), self.v6);
        let p = Prompt::new("Macro Name:", "", move |wp, s| {
            let name = s?;
            if name.trim().is_empty() {
                return None;
            }
            let Some(p) = crate::macros::find_macro(wp, &name) else {
                wp.flash(&format!("ERROR: File not found -- {}", crate::macros::macro_file_name(&name)));
                return None;
            };
            let bytes = match std::fs::read(&p) {
                Ok(b) => b,
                Err(e) => {
                    wp.flash(&format!("ERROR: {e}"));
                    return None;
                }
            };
            let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let six = matches!(crate::mac6::kind_of(&bytes), crate::mac6::Kind::Wp6(_) | crate::mac6::Kind::Compiled);
            let mut d = dd.borrow_mut();
            match (six, v6) {
                (true, true) => d.mac6 = Some(bytes),
                (true, false) => {
                    wp.flash("ERROR: A macro of 6.x cannot be put in a keyboard of 5.1");
                    return None;
                }
                (false, _) => match crate::wpm::load_wpm(&p) {
                    Ok(f) => {
                        let words: Vec<u16> = f.words.into_iter().filter(|&w| w != 0x000D).collect();
                        if v6 {
                            match crate::wpk::words_source(&words) {
                                Some(src) => d.mac6 = Some(crate::mac6::encode(&src)),
                                None => {
                                    wp.flash("ERROR: The macro uses keys a keyboard of 6.x cannot hold");
                                    return None;
                                }
                            }
                        } else {
                            d.mac51 = words;
                        }
                        if d.desc.is_empty() {
                            d.desc = f.description.chars().take(DESC_MAX).collect();
                        }
                    }
                    Err(e) => {
                        wp.flash(&format!("ERROR: {e}"));
                        return None;
                    }
                },
            }
            if d.desc.is_empty() {
                d.desc = stem;
            }
            d.act = Act::Macro;
            d.changed = true;
            None
        });
        let dir = wp.macro_dirs.iter().find(|d| d.is_dir()).cloned();
        Outcome::Push(crate::fileprompt::FilePrompt::new(p, "kbmacro").title("Retrieve Macro").files(dir, "*.WPM"))
    }

    /// Save Macro: the key's action written as a macro file.
    fn save_macro(&mut self, wp: &mut Wp) -> Outcome {
        self.group = false;
        self.focus.at = OK;
        let (d, v6) = (self.d.borrow().clone(), self.v6);
        let bytes = match (d.act, &d.mac6) {
            (Act::Macro, Some(m)) => m.clone(),
            (Act::Macro, None) if v6 => match crate::wpk::words_source(&d.mac51) {
                Some(s) if !d.mac51.is_empty() => crate::mac6::encode(&s),
                _ => {
                    wp.flash("ERROR: The key has no macro yet -- choose Edit/Create Macro");
                    return Outcome::Keep;
                }
            },
            (Act::Command, _) if v6 => crate::mac6::encode(&d.cmd.map(name62).unwrap_or_default()),
            (Act::Text, _) if v6 => crate::mac6::encode(&format!("Type(\"{}\")", d.text.replace('"', "\"\""))),
            _ => match d.action(false) {
                Ok((w, _)) => crate::wpm::encode_wpm(&d.desc, &w),
                Err(e) => {
                    wp.flash(&e);
                    return Outcome::Keep;
                }
            },
        };
        let p = Prompt::new("Filename:", "", move |wp, s| {
            let name = s?;
            if name.trim().is_empty() {
                return None;
            }
            let path = crate::macros::macro_path(wp, &name);
            crate::kbedit::write_asking(wp, path, bytes.clone())
        })
        .with_alt_letters();
        let dir = wp.macro_dirs.iter().find(|d| d.is_dir()).cloned();
        Outcome::Push(crate::fileprompt::FilePrompt::new(p, "kbmacro").title("Save Macro to File").files(dir, "*.WPM"))
    }

    /// An item chosen (its number, letter, a click, or Enter on it).
    fn choose(&mut self, wp: &mut Wp, c: char) -> Outcome {
        match c {
            '1' | 'k' => {
                self.fld = Fld::Key;
                self.focus.at = 0;
            }
            '2' | 'd' => {
                self.open_field(Fld::Desc);
                self.focus.at = 1;
            }
            '3' | 't' => {
                self.open_field(Fld::Text);
                self.focus.at = 2;
            }
            '4' | 'c' => {
                // (as 6.2: back from the list, the focus is on OK)
                self.focus.at = OK;
                let (dd, v6) = (self.d.clone(), self.v6);
                return Outcome::Push(Box::new(Commands::new(dd, v6)));
            }
            '5' | 'm' => {
                let mut d = self.d.borrow_mut();
                if d.act != Act::Macro {
                    d.act = Act::Macro;
                    d.changed = true;
                }
                drop(d);
                self.group = true;
                self.focus.at = 5;
            }
            // (the mouse on an entry of Macro: the entry; while Macro is
            // not chosen, Macro with its entries numbered)
            '\u{1}'..='\u{3}' => {
                if self.d.borrow().act != Act::Macro {
                    return self.choose(wp, '5');
                }
                return match c {
                    '\u{1}' => self.edit_macro(wp),
                    '\u{2}' => self.retrieve(wp),
                    _ => self.save_macro(wp),
                };
            }
            _ => {}
        }
        Outcome::Keep
    }
}

impl Screen for EditKey {
    fn kind(&self) -> ScreenKind {
        if self.fld == Fld::Key { ScreenKind::KeyCapture } else { ScreenKind::Menu(249) }
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // 1 Key: the next key pressed is the key (the Cancel key cancels)
        if self.fld == Fld::Key {
            let key = match (i, wp.last_key.take()) {
                (Input::Char('\u{0}'), Some(k)) if !is_cancel_key(wp, k) => Some(k),
                _ => None,
            };
            return match key {
                Some(k) => self.take_key(wp, k),
                // (Create given up before a key was pressed: no box)
                None if self.idx.is_none() && self.d.borrow().key.is_none() => Outcome::Close,
                None => {
                    self.fld = Fld::No;
                    Outcome::Keep
                }
            };
        }
        if self.fld != Fld::No {
            return self.field_key(wp, i);
        }
        let lc = |i: &Input| match i {
            Input::Char(c) => Some(c.to_ascii_lowercase()),
            _ => None,
        };
        // the entries of Macro, numbered
        if self.group {
            if !(5..=7).contains(&self.focus.at) {
                self.focus.at = 5;
            }
            match (i, lc(i)) {
                (_, Some('1' | 'e')) => return self.choose(wp, '\u{1}'),
                (_, Some('2' | 'r')) => return self.choose(wp, '\u{2}'),
                (_, Some('3' | 's')) => return self.choose(wp, '\u{3}'),
                (Input::Func(Func::Enter) | Input::Char(' '), _) => {
                    let c = (self.focus.at - 4) as u8;
                    return self.choose(wp, c as char);
                }
                (Input::Func(Func::Up | Func::Left | Func::MarRel), _) => {
                    self.focus.at = if self.focus.at == 5 { 7 } else { self.focus.at - 1 };
                    return Outcome::Keep;
                }
                (Input::Func(Func::Down | Func::Right | Func::Tab), _) => {
                    self.focus.at = if self.focus.at == 7 { 5 } else { self.focus.at + 1 };
                    return Outcome::Keep;
                }
                (Input::Func(Func::Cancel | Func::Esc), _) => {
                    self.group = false;
                    self.focus.at = 4;
                    return Outcome::Keep;
                }
                _ => {
                    self.group = false;
                    self.focus.at = 4;
                }
            }
        }
        let mac = self.d.borrow().act == Act::Macro;
        if self.focus.key_skip(i, PLACES, |k| (5..=7).contains(&k) && !mac) {
            return Outcome::Keep;
        }
        match (i, lc(i)) {
            (Input::Func(Func::Enter) | Input::Char(' '), _) => match self.focus.at {
                OK => self.ok(wp),
                9 => Outcome::Close,
                k @ 0..=4 => self.choose(wp, (b'1' + k as u8) as char),
                k => self.choose(wp, ((k - 4) as u8) as char),
            },
            (Input::Func(Func::Exit), _) => self.ok(wp),
            (Input::Func(Func::Cancel | Func::Esc), _) => Outcome::Close,
            (_, Some(c)) => self.choose(wp, c),
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let d = self.d.borrow();
        let (w, h) = (48.min(g.cols), 16.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        // (6.2 has it one column left of the middle)
        let x = if g.cols >= w + 2 { x.saturating_sub(1) } else { x };
        dlg::frame(g, x, y, w, h, self.title());
        let numbers = self.fld == Fld::No && !self.group;
        let f = self.focus;
        let item = |g: &mut Grid, k: usize, row: usize, lx: usize| {
            let (key, label) = ITEMS[k];
            if numbers {
                g.text(x + 2, row, &format!("{key}."), dlg::MN);
            }
            let e = dlg::label(g, lx, row, label, numbers && f.is(k));
            wp.hit(row, x + 2, e, HitAction::Input(Input::Char(key)));
        };
        // 1 Key, 2 Description, then Action Type
        item(g, 0, y + 2, x + 5);
        item(g, 1, y + 4, x + 5);
        g.text(x + 5, y + 6, "Action Type", dlg::BOX);
        let fw = w.saturating_sub(19);
        let shown = |s: &str| s.chars().take(fw.saturating_sub(1)).collect::<String>();
        if let Some(k) = d.key.filter(|_| self.fld != Fld::Key) {
            g.text(x + 19, y + 2, &shown(&label62(&k)), dlg::BOX);
        }
        if self.fld != Fld::Desc {
            g.text(x + 19, y + 4, &shown(&d.desc), dlg::BOX);
        }
        if self.fld != Fld::Text {
            g.text(x + 19, y + 6, &shown(&d.shown(self.v6)), dlg::BOX);
        }
        // 3 Text, 4 Command, 5 Macro: radio buttons
        for (k, act) in [(2, Act::Text), (3, Act::Command), (4, Act::Macro)] {
            let row = y + 5 + k;
            g.text(x + 5, row, if d.act == act { "(■)" } else { "( )" }, dlg::BOX);
            item(g, k, row, x + 9);
        }
        // the entries of Macro: numbered while 5 has opened them
        let mac = d.act == Act::Macro;
        for (k, (key, label)) in MACRO.iter().enumerate() {
            let row = y + 10 + k;
            let e = if self.group {
                g.text(x + 6, row, &format!("{key}."), dlg::MN);
                dlg::label(g, x + 9, row, label, f.is(5 + k))
            } else if mac {
                g.text_mn(x + 9, row, label, dlg::BOX, dlg::BOX)
            } else {
                g.text_mn(x + 9, row, label, dlg::dim(), dlg::dim())
            };
            wp.hit(row, x + 6, e, HitAction::Input(Input::Char((1 + k as u8) as char)));
        }
        let by = y + h.saturating_sub(2);
        let ok = dlg::ok_cancel(wp, g, x, w, by, f.is(OK) || self.fld != Fld::No && self.fld != Fld::Key, f.is(9), Input::Func(Func::Exit));
        // the field being typed in, in its box
        let (fx, fy) = (x + 18, y + 6);
        g.cursor = Some(match self.fld {
            Fld::Key => {
                dlg::inner(g, x + 17, y + 1, w.saturating_sub(19), 3, "");
                (x + 19, y + 2)
            }
            Fld::Desc | Fld::Text => {
                let fy = if self.fld == Fld::Desc { y + 4 } else { fy };
                dlg::inner(g, fx, fy - 1, w.saturating_sub(19), 3, "");
                let avail = w.saturating_sub(21).max(1);
                let start = self.cur.saturating_sub(avail);
                let s: String = self.line[start..].iter().take(avail).collect();
                g.text(fx + 1, fy, &s, dlg::BOX);
                (fx + 1 + self.cur - start, fy)
            }
            Fld::No => match f.at {
                OK => (ok, by),
                9 => (ok + 10, by),
                k @ 0..=1 => (x + 5, y + 2 + 2 * k),
                k @ 2..=4 => (x + 6, y + 5 + k),
                k => (x + 9, y + 5 + k),
            },
        });
        #[cfg(test)]
        {
            if self.group {
                dlg::note_answers("Edit Key: Macro", MACRO.iter().map(|(k, l)| dlg::answer(*k, l)).collect(), vec!['1', '2', '3']);
            } else {
                dlg::note_answers(self.title(), ITEMS.iter().map(|(k, l)| dlg::answer(*k, l)).collect(), vec!['4']);
            }
        }
    }
}

// ======================================================= Keyboard Commands

/// 4 Command...: the commands a key can be given; typing finds a name,
/// Enter (or Select) gives it to the key.
struct Commands {
    d: Rc<RefCell<Draft>>,
    items: Vec<(&'static str, u16)>,
    sel: usize,
    find: String,
    v6: bool,
    /// 0 the list (and the search field), 1 Select, 2 Close
    focus: dlg::Focus,
}

/// The rows of the list of Keyboard Commands.
const CMD_ROWS: usize = 14;

impl Commands {
    fn new(d: Rc<RefCell<Draft>>, v6: bool) -> Commands {
        let items = commands(v6);
        let cur = d.borrow().cmd.filter(|_| d.borrow().act == Act::Command);
        let sel = cur.and_then(|c| items.iter().position(|it| it.1 == c)).unwrap_or(0);
        Commands { d, items, sel, find: String::new(), v6, focus: dlg::Focus::new(0) }
    }

    fn pick(&mut self) -> Outcome {
        if let Some(&(_, v)) = self.items.get(self.sel) {
            let mut d = self.d.borrow_mut();
            d.cmd = Some(v);
            d.act = Act::Command;
            d.changed = true;
        }
        Outcome::Close
    }

    fn geometry(g: &Grid) -> (usize, usize, usize, usize, usize) {
        let w = 33.min(g.cols);
        let h = 21.min(g.rows);
        let x = g.cols.saturating_sub(w + 3);
        let (_, y) = dlg::place(g, w, h);
        let y = if y + h < g.rows.saturating_sub(1) { y + 1 } else { y };
        let rows = CMD_ROWS.min(h.saturating_sub(7)).max(1);
        (x, y, w, h, rows)
    }
}

impl Screen for Commands {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.items.len().saturating_sub(1));
        self.focus.at = 0;
        if double { self.pick() } else { Outcome::Keep }
    }
    fn input(&mut self, _wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.items.len();
        if dlg::is_tab(i) || self.focus.at != 0 && dlg::focus_step(i).is_some() {
            self.focus.key(i, 3);
            return Outcome::Keep;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') if self.focus.at != 0 => {
                return if self.focus.at == 1 { self.pick() } else { Outcome::Close };
            }
            Input::Func(Func::Enter | Func::Exit) => return self.pick(),
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(CMD_ROWS),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + CMD_ROWS).min(n.saturating_sub(1)),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = n.saturating_sub(1),
            Input::Func(Func::Backspace) => {
                self.find.pop();
            }
            Input::Char(c) if !c.is_control() => {
                self.find.push(*c);
                let f = self.find.to_lowercase();
                if let Some(k) = self.items.iter().position(|it| it.0.to_lowercase().starts_with(&f)) {
                    self.sel = k;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (x, y, w, h, rows) = Self::geometry(g);
        dlg::frame(g, x, y, w, h, "Keyboard Commands");
        let lw = w.saturating_sub(4);
        if lw < 6 || h < 8 {
            return;
        }
        // the search field over the list
        dlg::inner(g, x + 2, y + 1, lw, rows + 4, "");
        g.put(x + 2, y + 3, '├', dlg::BOX);
        g.fill_row(y + 3, x + 3, x + 2 + lw - 1, '─', dlg::BOX);
        g.put(x + 2 + lw - 1, y + 3, '┤', dlg::BOX);
        let find: String = self.find.chars().rev().take(lw.saturating_sub(4)).collect::<Vec<_>>().into_iter().rev().collect();
        let fe = g.text(x + 4, y + 2, &find, dlg::BOX);
        // the list, its scroll bar
        let bar = x + 2 + lw - 2;
        g.put(bar - 1, y + 3, '┬', dlg::BOX);
        g.put(bar - 1, y + 4 + rows, '┴', dlg::BOX);
        let first = (self.sel + 1).saturating_sub(rows).min(self.items.len().saturating_sub(rows));
        let first = if self.sel < first { self.sel } else { first };
        let cur = self.d.borrow().cmd.filter(|_| self.d.borrow().act == Act::Command);
        for (k, (name, v)) in self.items.iter().enumerate().skip(first).take(rows) {
            let r = y + 4 + k - first;
            g.put(bar - 1, r, '│', dlg::BOX);
            let st = if k == self.sel { dlg::SEL } else { dlg::BOX };
            g.fill_row(r, x + 3, bar - 1, ' ', st);
            let mark = if Some(*v) == cur { '*' } else { ' ' };
            g.text(x + 3, r, &format!("{mark}{}", name.chars().take(bar.saturating_sub(x + 5)).collect::<String>()), st);
            wp.hit(r, x + 3, bar - 1, HitAction::Select(k));
        }
        for r in self.items.len().saturating_sub(first)..rows {
            g.put(bar - 1, y + 4 + r, '│', dlg::BOX);
        }
        scrollbar(g, bar, y + 4, rows, first, self.items.len());
        let by = y + h - 2;
        let at = dlg::buttons(wp, g, x + w - 1, by, &[dlg::Btn::key("Select", self.focus.is(1) || self.focus.is(0), Input::Func(Func::Enter)), dlg::Btn::key("Close", self.focus.is(2), Input::Func(Func::Cancel))]);
        if at[0] >= 1 {
            g.put(at[0] - 1, by, '→', dlg::BOX);
        }
        g.cursor = Some(match self.focus.at {
            1 => (at[0] + 1, by),
            2 => (at[1] + 1, by),
            _ => (fe, y + 2),
        });
        let _ = self.v6;
    }
}

// ============================================================ Name Search

/// A box that waits for a key: Key Name Search (`Name Search`, `Key:`)
/// and this program's own Move (`Move`, `Key:`).
pub(super) struct KeyBox {
    title: &'static str,
    on_key: Option<Box<dyn FnOnce(&mut Wp, KeyIn) -> Next>>,
}

pub(super) fn key_box(title: &'static str, f: impl FnOnce(&mut Wp, KeyIn) -> Next + 'static) -> Box<dyn Screen> {
    Box::new(KeyBox { title, on_key: Some(Box::new(f)) })
}

impl Screen for KeyBox {
    fn kind(&self) -> ScreenKind {
        ScreenKind::KeyCapture
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let key = match (i, wp.last_key.take()) {
            (Input::Char('\u{0}'), Some(k)) => k,
            _ => return Outcome::Close,
        };
        if is_cancel_key(wp, key) {
            return Outcome::Close;
        }
        let Some(f) = self.on_key.take() else { return Outcome::Close };
        match f(wp, key) {
            Some(n) => Outcome::Replace(n),
            None => Outcome::Close,
        }
    }
    fn draw(&self, _wp: &Wp, g: &mut Grid) {
        let (w, h) = (27.min(g.cols), 6.min(g.rows));
        let (x, y) = dlg::place(g, w, h);
        dlg::frame(g, x, y, w, h, self.title);
        g.text(x + 5, y + 2, "Key:", dlg::BOX);
        g.cursor = Some((x + 11, y + 2));
    }
}

/// The commands of the list of Keyboard Commands, as 6.2 lists them
/// (its own names: those of its macro language), in its order.
#[rustfmt::skip]
const CMDS62: &[&str] = &[
    "AdvanceDlg", "ALTA", "ALTB", "ALTC", "ALTD", "ALTE", "AltEqual", "ALTF", "ALTG", "ALTH", "AltHome", "ALTI",
    "ALTJ", "ALTK", "ALTL", "ALTM", "ALTN", "ALTO", "ALTP", "ALTQ", "ALTR", "ALTS", "ALTT", "ALTU", "ALTV", "ALTW",
    "ALTX", "ALTY", "ALTZ", "Append", "AppendFilenameDlg", "AppendToFile", "AttributeNormal", "BackTab", "BackupDlg",
    "BarcodeDlg", "BeepOptionsDlg", "BlockKey", "BoldKey", "BookmarkDlg", "BorderStyleDlg", "BoxCreateDlg",
    "BoxEditDlg", "BoxImageClipboardRetrieve", "BoxImageClipboardSave", "BoxImagePresentations",
    "BoxResetContentRender", "BoxResetPosition", "BoxStyleDlg", "ButtonBar", "ButtonBarSetupGraphics",
    "ButtonBarSetupText", "CancelKey", "Center", "ChapterNumberDecrement", "ChapterNumberDisplay",
    "ChapterNumberIncrement", "ClearDoc", "ClipboardAppendTo", "ClipboardRetrieve", "ClipboardSaveTo", "Close",
    "CloseAllDocuments", "CloseDlg", "ColorDlg", "ColorPaletteDlg", "ColumnsDefinitionDlg", "ColumnsOff",
    "ColumnsTablesDlg", "CommentConvert", "CommentCreate", "CommentEdit", "CommentsDisplaySetup", "ComposeDlg",
    "ConvertCaseDlg", "ConvertCaseInitialCaps", "ConvertCaseLowercase", "ConvertCaseUppercase", "Copy",
    "CopyAndPaste", "CounterBoxNumberingDlg", "CounterDlg", "CrossRefBothTarget", "CrossRefEnterSubstructure",
    "CrossRefMarkBothDlg", "CrossRefMarkReferenceDlg", "CrossRefMarkTarget", "CrossRefMarkTargetDlg", "CtrlDelKey",
    "CtrlInsKey", "CtrlNumPlus", "Cut", "CutAndPaste", "DateCode", "DateDlg", "DateFormatDlg", "DateText",
    "DelayCodesDlg", "DeleteAppend", "DeleteAppendFilenameDlg", "DeleteCharNext", "DeleteCharPrevious",
    "DeleteToBeginningOfWord", "DeleteToEndOfLine", "DeleteToEndOfPage", "DeleteToEndOfPageDlg", "DeleteToEndOfWord",
    "DeleteWord", "DisplayRewrite", "DisplaySetupDlg", "DocCompareDlg", "DocCompareRemoveRedlineDlg",
    "DocInformation", "DocSummaryDelete", "DocSummaryDlg", "DocSummaryExtract", "DocSummaryPrint",
    "DocSummarySelectDlg", "DocSummarySetupDlg", "DoubleSmartQuote", "DownArrow", "DropCapBegin", "DropCapBorderDlg",
    "DropCapCustomDlg", "DropCapDlg", "DropCapFontDlg", "DropCapOff", "DropCapUsePrevious", "EditCodeRight",
    "EndCenterOrAlignment", "EndField", "EndFieldKey", "EndnoteCreate", "EndnoteEdit", "EndnoteEditDlg",
    "EndnoteNumberDecrement", "EndnoteNumberDisplay", "EndnoteNumberIncrement", "EndnoteOptionsDlg",
    "EndnotePlacementDlg", "EndnoteSetNumberDlg", "EndnoteStyleDlg", "EndnoteStyleInDocDlg", "EnterKey",
    "EnvelopeDlg", "EnvironmentSetupDlg", "ExitDlg", "ExitWordPerfect", "ExitWordPerfectDlg",
    "ExtendedBackwardSearchDlg", "ExtendedReplaceDlg", "ExtendedSearchDlg", "Fax", "FaxDialOutDeSelect",
    "FaxStatusBegin", "FaxStatusEnd", "FileListDlg", "FileManagerDlg", "FileManagerSaveSetup", "FileManagerSetupDlg",
    "FileNew", "FileOpenAsCopyDlg", "FileOpenDlg", "FileRetrieveDlg", "FileSaveDlg", "FillStyleDlg",
    "FloatingCellBegin", "FloatingCellCreate", "FloatingCellCreateDlg", "FloatingCellDlg", "FloatingCellEdit",
    "FloatingCellEditDlg", "FloatingCellEnd", "FlushRight", "FontDlg", "FootnoteCreate", "FootnoteEdit",
    "FootnoteEditDlg", "FootnoteNumberDecrement", "FootnoteNumberDisplay", "FootnoteNumberIncrement",
    "FootnoteOptionsDlg", "FootnoteSetNumberDlg", "FootnoteStyleDlg", "FootnoteStyleInDocDlg", "FormatCharacterDlg",
    "FormatDlg", "FormatDocDlg", "FormatLineDlg", "FormatMarginsDlg", "FormatOtherDlg", "FormatPageDlg",
    "FramedWindowSetup", "GenerateDlg", "GoToDlg", "GoToDos", "GoToKey", "GoToMail", "GoToShell", "Grammatik",
    "GraphicsDlg", "GraphicsFontsPathsDlg", "GraphicsFontsUpdate", "GraphicsScreenAutoselect",
    "GraphicsScreenOptionsDlg", "HardColumnBreak", "HardPageBreak", "HardPageBreakKey", "HardReturn", "HardSpace",
    "HeaderFooterWatermarkDlg", "Help", "HiddenTextDlg", "HomeKey", "HorizontalBarSetup",
    "HorizontalBarSetupGraphics", "HorizontalBarSetupText", "HypertextDelete", "HypertextDlg", "HypertextJumpRun",
    "HypertextNext", "HypertextPrevious", "HypertextReturnFrom", "HyphenationIgnore", "HyphenationSoftReturn",
    "Indent", "IndentLeftRight", "IndexDefinitionDlg", "IndexMark", "IndexMarkDlg", "InitialCodesDoc",
    "InitialCodesDocDlg", "InitialCodesSetup", "InitialCodesSetupDlg", "InsertFilename", "InsertFilenameDlg",
    "InsertFilenameWithPath", "ItalicsKey", "ItemDown", "ItemLeft", "ItemRight", "ItemUp", "KeyboardLayoutDlg",
    "KeyboardOriginal", "LabelsDlg", "LabelsOff", "LanguageSelectDlg", "LeftArrow", "LineCreateDlg", "LineDrawDlg",
    "LineEditDlg", "LineNumberingDlg", "LineStyleDlg", "ListDefinitionDlg", "ListKey", "ListMark", "ListMarkDlg",
    "LocationOfFilesDlg", "MacroAssignVariableDlg", "MacroCommandsDlg", "MacroControlDlg", "MacroPlayDlg",
    "MacroRecordDlg", "MakeItFitDlg", "MarkTextDlg", "MasterDocCondenseDlg", "MasterDocExpand", "MasterDocExpandDlg",
    "MatchExtendSelection", "MatchPositionAfter", "MatchPositionBefore", "MatchSelection", "MathCalculate",
    "MathDefinitionDlg", "MenuBarRemainsVisible", "MergeCodesDlg", "MergeCodesListDlg", "MergeCondition",
    "MergePrintText", "MergeRunDlg", "MergeSortDlg", "MinusSign", "MouseAutoselect", "MouseInitialize",
    "MouseSetupDlg", "MouseUnselect", "MoveDlg", "MoveModeCancel", "MoveModeEnd", "NotesDlg", "OutlineBarSetup",
    "OutlineBeginNewDlg", "OutlineBodyText", "OutlineBottom", "OutlineChangeToBodyText", "OutlineDlg", "OutlineDown",
    "OutlineEditKey", "OutlineEnd", "OutlineFamilyCopy", "OutlineFamilyCut", "OutlineFamilyDemote",
    "OutlineFamilyDown", "OutlineFamilyDragDown", "OutlineFamilyDragUp", "OutlineFamilyLeft", "OutlineFamilyMove",
    "OutlineFamilyPromote", "OutlineFamilyRight", "OutlineFamilySelect", "OutlineFamilyUp",
    "OutlineHideShowingBodyText", "OutlineNumberToggleKey", "OutlineParagraphCopy", "OutlineParagraphDelete",
    "OutlineParagraphDemote", "OutlineParagraphDragDown", "OutlineParagraphDragUp", "OutlineParagraphMove",
    "OutlineParagraphNumber", "OutlineParagraphNumberDrag", "OutlineParagraphPromote", "OutlineParagraphSelect",
    "OutlineRight", "OutlineStyleDlg", "OutlineTop", "OutlineUp", "OverstrikeCreateDlg", "OverstrikeEditDlg",
    "PageDown", "PageNumberDecrement", "PageNumberDisplay", "PageNumberDisplayFormat", "PageNumberIncrement",
    "PageNumberingDlg", "PageSuppressDlg", "PageUp", "PaperSizeTypeDlg", "ParagraphDown", "ParagraphUp",
    "PasswordRemove", "Paste", "PersonalInfoDlg", "PosBlockBeg", "PosBlockBottom", "PosBlockTop", "PosCharNext",
    "PosCharPrevious", "PosColBottom", "PosColDown", "PosColFirst", "PosColLast", "PosColNext", "PosColNextWP51",
    "PosColPrevious", "PosColPreviousWP51", "PosColTop", "PosColUp", "PosDocBottom", "PosDocTop", "PosDocVeryBottom",
    "PosDocVeryTop", "PosGoPrevious", "PosLineBeg", "PosLineDown", "PosLineEnd", "PosLineUp", "PosLineVeryBeg",
    "PosLineVeryEnd", "PosPageBottom", "PosPageNext", "PosPagePrevious", "PosPageTop", "PosScreenDown",
    "PosScreenLeft", "PosScreenRight", "PosScreenUp", "PosSelectBottom", "PosSelectTop", "PosSentenceNext",
    "PosSentencePrevious", "PosTableBeg", "PosTableBlockBeg", "PosTableCellBottom", "PosTableCellDown",
    "PosTableCellNext", "PosTableCellPrevious", "PosTableCellTop", "PosTableCellUp", "PosTableColBottom",
    "PosTableColTop", "PosTableEnd", "PosTableGoPrevious", "PosTableRowBeg", "PosTableRowEnd", "PosTableScreenDown",
    "PosTableScreenLeft", "PosTableScreenRight", "PosTableScreenUp", "PosTableTopCellNext", "PosTableTopCellPrevious",
    "PosWordNext", "PosWordPrevious", "PrintBlock", "PrintDlg", "PrinterControlCancelImmediate", "PrinterControlDlg",
    "PrinterControlGo", "PrinterControlRushImmediate", "PrinterControlStop", "PrinterFunctionsDlg",
    "PrinterInitialize", "PrinterPause", "PrintFullDoc", "PrintPage", "PrintPreview", "PrintPreviewButtonBar",
    "PrintPreviewButtonBarEdit", "PrintPreviewButtonBarOptions", "PrintPreviewEnd", "PrintPreviewFacingPages",
    "PrintPreviewFullPage", "PrintPreviewHelpMenu", "PrintPreviewInvert", "PrintPreviewMenu",
    "PrintPreviewReferencePage", "PrintPreviewThumbnails1", "PrintPreviewThumbnails2", "PrintPreviewThumbnails32",
    "PrintPreviewThumbnails4", "PrintPreviewThumbnails8", "PrintPreviewThumbnailsOther", "PrintPreviewZoom100",
    "PrintPreviewZoom200", "PrintPreviewZoomArea", "PrintPreviewZoomIn", "PrintPreviewZoomOut",
    "PrintPreviewZoomReset", "PrintSelection", "PrintSetupDlg", "PullDownDlg", "QuickCorrectDlg",
    "QuickCorrectListDlg", "QuickFinderDlg", "QuickFormatDlg", "QuickFormatEnd", "QuickFormatStyleOn",
    "QuickListUpdate", "QuickmarkBlock", "QuickmarkDelete", "QuickmarkFind", "QuickmarkMove", "QuickmarkSet",
    "QuickTableLines", "RepeatDlg", "RepeatValue", "ReplaceAll", "ReplaceBackward", "ReplaceCurrent", "ReplaceDlg",
    "ReplaceForward", "ReselectLastBlock", "ReselectLastSelection", "RevealCodesKey", "RewriteKey", "RibbonSetup",
    "RibbonSetupGraphics", "RibbonSetupText", "RightArrow", "RulerSetup", "Save", "SaveTempDoc", "ScreenDlg",
    "ScreenMatchBegin", "ScreenSetupDlg", "SearchBackwardDlg", "SearchDlg", "SearchNext", "SearchPrevious",
    "SecondaryPageNumberDecrement", "SecondaryPageNumberDisplay", "SecondaryPageNumberIncrement", "SelectDelete",
    "SelectRectangle", "SelectTabularColumn", "SetupDlg", "SetupKey", "ShellDlg", "ShiftTabKey", "SingleSmartQuote",
    "SoftHyphen", "Sort", "SortDlg", "SoundAddDlg", "SoundClipPlayNextDlg", "SoundClipRecordDlg", "SoundPlayDlg",
    "SoundRecordDlg", "SoundRecordingQualityDlg", "SoundSetupDlg", "SoundStopPlay", "SoundUnselect",
    "SpecialCodesDlg", "SpecificDeleteStringBegin", "SpecificReplaceStringBegin", "SpecificSearchStringBegin",
    "SpecificStringEnd", "SpellerDlg", "SpellerDoc", "SpellerEditSupDictionary", "SpellerGrammatikDisable",
    "SpellerPage", "SpellerWord", "SpreadsheetCreateLink", "SpreadsheetCreateLinkDlg", "SpreadsheetCreateLinkPerform",
    "SpreadsheetEditLink", "SpreadsheetEditLinkDlg", "SpreadsheetEditLinkPerform", "SpreadsheetImportDlg",
    "SpreadsheetImportPerform", "SpreadsheetLinkOptionsDlg", "SpreadsheetUpdateLinks", "StyleDlg", "SubdividePageDlg",
    "SubdividePageOff", "SubdocDlg", "SubstructureExit", "SwitchDlg", "SwitchKey", "Tab", "TabCenter", "TabDecimal",
    "TabDlg", "TabKey", "TableAdjustBegin", "TableAdjustEnd", "TableCalculate", "TableCalculateAll",
    "TableCellCopyDlg", "TableCellFormatDlg", "TableCellsJoin", "TableCellSplitDlg", "TableCellUseLineColor",
    "TableColumnFormatDlg", "TableColumnSize2Fit", "TableColumnWidthGrow", "TableColumnWidthShrink", "TableCopyDlg",
    "TableCreateDlg", "TableCutDlg", "TableDataFill", "TableDeleteDlg", "TableDlg", "TableEdit", "TableEditDlg",
    "TableFormatDlg", "TableFormatRowDlg", "TableFormulaDlg", "TableHardColumnBreak", "TableHardRow",
    "TableInsertDlg", "TableJoin", "TableLinesDlg", "TableMoveCopyDlg", "TableMoveModeCancel", "TableMoveModeEnd",
    "TableNameBlockDlg", "TableNameCellDlg", "TableNameCellsDlg", "TableNameColumnDlg", "TableNameDlg",
    "TableNameListDlg", "TableNameRowDlg", "TableNameTableDlg", "TableReformatAll", "TableSplit",
    "TableTextToFormula", "TableUndelete", "TableUseDefaultLinesColor", "TabRight", "TemplateCreate",
    "TemplateSelectionDlg", "TextBorderCustomizeDlg", "TextBorderDlg", "TextScreenAutoselect", "TextScreenOptionsDlg",
    "Thesaurus", "ToADefinitionDlg", "ToAEditFullFormDlg", "ToAMark", "ToAMarkFullFormDlg", "ToAMarkShortFormDlg",
    "ToCMarkDlg", "TypeoverKey", "UndeleteDlg", "UnderlineKey", "Undo", "UpArrow", "VAR0", "VAR1", "VAR2", "VAR3",
    "VAR4", "VAR5", "VAR6", "VAR7", "VAR8", "VAR9", "VerticalBarSetup", "VerticalBarSetupGraphics",
    "VerticalBarSetupText", "VolumeNumberDecrement", "VolumeNumberDisplay", "VolumeNumberIncrement", "WindowCascade",
    "WindowDlg", "WindowFrame", "WindowMaximize", "WindowMinimize", "WindowNext", "WindowPrevious", "WindowTile",
    "WPCharDlg", "WPHelpDlg", "WritingToolsDlg",
];
