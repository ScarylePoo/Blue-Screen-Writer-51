//! .WPK keyboard layouts (WP 5.1 Setup: Keyboard Layout).
//! Format: docs/formats/wpm_wpk_set.md §3.
//!
//! The key table is indexed by what the PC BIOS returned for a key press
//! (scan code / ASCII).  We translate every slot into our physical-key
//! model (`KeyIn`) and keep only the keys whose action differs from WP's
//! original keyboard; all other keys then use `keys::default_map`.

use crate::keys::{Func, Input, K, KeyIn, Mods};
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Clone, Debug)]
pub enum KeyAction {
    /// The key performs this WP function / types this character.
    Input(Input),
    /// The key runs a macro stored inside the keyboard file (raw WPM body
    /// words, as in a .WPM file body).
    Macro { name: String, body: Vec<u16> },
    /// A keyboard of WordPerfect 6: the key plays a 6.x macro stored in
    /// the file, or one command of 6.x (its source; for a macro in
    /// compiled form only the source decoded from it, `Err`: why it
    /// cannot be played).
    Macro6 { name: String, src: Result<String, String> },
}

#[derive(Clone, Debug, Default)]
pub struct Keyboard {
    pub name: String,
    pub map: HashMap<KeyIn, KeyAction>,
    /// Keyboard macros by number ({KEY MACRO n}).
    pub macros: HashMap<u8, Vec<u16>>,
    /// For each `KeyAction::Macro` name: the key's action on the original
    /// keyboard (macro word), used by {ORIGINAL KEY}.
    pub original: HashMap<String, u16>,
    /// Key descriptions from the file (by key-macro name or key label).
    pub descriptions: HashMap<String, String>,
    /// A keyboard of WordPerfect 6.x (the keys it leaves alone are those
    /// of 6.2's own keyboard: F1 Help, Esc Cancel unless Setup chose the
    /// original keyboard).
    pub v6: bool,
    /// Keys of a 6.x keyboard whose command this program does not know:
    /// pressed, they say so (`notes`).
    pub unknown: Vec<String>,
    /// A keyboard of 6.x: the word of its key table for each key it
    /// redefines (?KeyPressed of such a key; PRESSKEY of it plays the key).
    pub words: HashMap<KeyIn, u16>,
    /// Keys whose action this program does not carry out: pressed, the
    /// key says so on the status line and does nothing else.
    pub notes: HashMap<KeyIn, String>,
}

impl Keyboard {
    /// What a key the file leaves alone does (`alternate`: the setting
    /// Alternate keyboard / 6.2's own F1 Help, Esc Cancel).
    pub fn base(&self, alternate: bool, k: KeyIn) -> Option<Input> {
        if self.v6 && alternate { crate::keys::alternate_map(k) } else { crate::keys::default_map(k) }
    }

    /// The keyboard's own action of `k`.  The PC gives a cursor or editing
    /// key (Home, Del, Enter …) the same code with Shift as without, so a
    /// key macro of 6.x on such a key also runs with Shift held (it asks
    /// ?KeyLeftShift itself: CUA's Shift-Home selects), as in 6.2; the
    /// Space bar has one code with Shift, Ctrl and Alt (CUA's Space asks
    /// ?KeyCtrl for a hard space).
    pub fn action(&self, k: KeyIn) -> Option<&KeyAction> {
        self.map.get(&k).or_else(|| {
            let plain = match k.k {
                K::Char(' ') if k.m != Mods::default() => Mods::default(),
                K::Home | K::End | K::PgUp | K::PgDn | K::Up | K::Down | K::Left | K::Right | K::Ins | K::Del | K::Enter | K::Backspace | K::Esc if k.m.shift => Mods { shift: false, ..k.m },
                _ => return None,
            };
            if !self.v6 {
                return None;
            }
            self.map.get(&KeyIn { k: k.k, m: plain }).filter(|a| matches!(a, KeyAction::Macro6 { .. }))
        })
    }

    /// The word of the key table behind `k` on a keyboard of 6.x (also for
    /// a shifted key that plays the macro of the key without Shift).
    pub fn word(&self, k: KeyIn) -> Option<u16> {
        if let Some(&w) = self.words.get(&k) {
            return Some(w);
        }
        self.action(k)?;
        let plain = if k.k == K::Char(' ') { Mods::default() } else { Mods { shift: false, ..k.m } };
        self.words.get(&KeyIn { k: k.k, m: plain }).copied()
    }

    /// The number a macro waiting in CHAR reads for `k` (as the real 6.2
    /// gives it, measured with CUAWPW52): the keyboard's own word for a
    /// key it gives a command, a character or an Alt key (Ctrl+G of CUA:
    /// -6791, GoToDlg); for a key that plays a macro or types a text, and
    /// for every key the keyboard leaves alone, the key's number on 6.2's
    /// original keyboard (`original_value`).  `None`: a key with no number.
    pub fn char_value(&self, k: KeyIn) -> Option<i64> {
        match self.word(k).filter(|_| self.v6) {
            Some(w @ (0x0020..=0x007E | 0x0100..=0x0CFF | 0xE000..=0xEFFF | 0xFDDC..=0xFDFF)) => Some(word_value(w)),
            _ => original_value(k),
        }
    }

    /// The key whose word of the key table is `w` (PRESSKEY(?KeyPressed)).
    pub fn by_word(&self, w: u16) -> Option<&KeyAction> {
        let mut keys: Vec<&KeyIn> = self.words.iter().filter(|(_, v)| **v == w).map(|(k, _)| k).collect();
        keys.sort_by_key(|k| key_label(k));
        keys.first().and_then(|k| self.map.get(k))
    }

    /// What Help says of a key this keyboard gives no action (`notes`).
    pub fn no_action(&self, k: KeyIn) -> Option<String> {
        self.notes.contains_key(&k).then(|| format!("{}: the keyboard {} gives this key no action", key_label(&k), self.name))
    }

    /// What `k` does with this keyboard: its own action, or the usual one.
    pub fn input(&self, alternate: bool, k: KeyIn) -> Option<Result<Input, &KeyAction>> {
        match self.action(k) {
            Some(KeyAction::Input(i)) => Some(Ok(i.clone())),
            Some(a) => Some(Err(a)),
            None => self.base(alternate, k).map(Ok),
        }
    }
}

/// The number of a word of a key table as the macros of 6.x see it (a
/// character as itself, a command or key as a negative number).
fn word_value(w: u16) -> i64 {
    if w < 0x8000 { w as i64 } else { w as i16 as i64 }
}

/// The number CHAR and LOOK of 6.x give for a physical key: a character as
/// itself, every other key the word of 6.2's original keyboard for it
/// (measured in the real 6.2: Ctrl+B -8155, Shift+F8 -8141, Alt+F8 -8129,
/// Alt+F -543, F3 -7832, F11 -8134, Ctrl+Enter -8097, Esc -8160).  A key
/// the PC gives the same code with Shift as without has the number of the
/// key without Shift.  `None`: a key 6.2 has no number for (Alt+[ …).
pub fn original_value(k: KeyIn) -> Option<i64> {
    use std::sync::OnceLock;
    if let K::Char(c) = k.k {
        if (!k.m.ctrl && !k.m.alt) || c == ' ' {
            return Some(crate::mac6c::char_value(c));
        }
    }
    static TABLE: OnceLock<HashMap<KeyIn, u16>> = OnceLock::new();
    let t = TABLE.get_or_init(|| {
        let mut m = HashMap::new();
        for e in table_entries(&default62()) {
            if let (Some(key), false) = (slot_key(e.slot), matches!(e.value, 0x0000 | 0xFFFF | 0x7FFF)) {
                m.entry(key).or_insert(e.value);
            }
        }
        m
    });
    let w = t.get(&k).or_else(|| k.m.shift.then(|| t.get(&KeyIn { k: k.k, m: Mods { shift: false, ..k.m } })).flatten())?;
    Some(word_value(*w))
}

/// What a word of a 6.x key table does when a macro presses it
/// (PRESSKEY of a number CHAR gave): a command of 6.x, an Alt key.
pub fn word_action(w: u16) -> Option<KeyAction> {
    match w {
        0xFDDC..=0xFDF5 => Some(KeyAction::Input(Input::Func(Func::AltLetter((b'A' + (w - 0xFDDC) as u8) as char)))),
        0xE000..=0xEFFF => match cmd6(w)? {
            Cmd6::Input(i) => Some(KeyAction::Input(i)),
            Cmd6::Key(k) => crate::keys::default_map(k).map(KeyAction::Input),
            Cmd6::Macro(c) => Some(KeyAction::Macro6 { name: c.to_string(), src: Ok(c.to_string()) }),
            Cmd6::Nothing => None,
        },
        _ => None,
    }
}

/// The key of 6.2's original keyboard whose number (`original_value`) is
/// `v`, if a key has it.
pub fn original_key(v: i64) -> Option<KeyIn> {
    let w = i16::try_from(v).ok().filter(|x| *x < 0).map(|x| x as u16).filter(|w| !matches!(w, 0xFFFF | 0x7FFF))?;
    let mut keys: Vec<KeyIn> = table_entries(&default62()).into_iter().filter(|e| e.value == w).filter_map(|e| slot_key(e.slot)).collect();
    keys.sort_by_key(key_label);
    keys.into_iter().next()
}

/// The number (`original_value`) of the first key of 6.2's original
/// keyboard that does `i` here, if one does.
pub fn input_value(i: &Input) -> Option<i64> {
    let mut keys: Vec<KeyIn> = table_entries(&default62()).into_iter().filter(|e| !matches!(e.value, 0x0000 | 0xFFFF | 0x7FFF)).filter_map(|e| slot_key(e.slot)).collect();
    keys.sort_by_key(key_label);
    keys.into_iter().find(|k| crate::keys::default_map(*k).as_ref() == Some(i)).and_then(original_value)
}

/// Built-in default key table (WP.MRS packet 2, identical to US.WPK packet 1).
const DEFAULT_TABLE_HEX: &str = concat!(
    "0fa65e8051fe57fe45fe52fe54fe59fe55fe49fe4ffe50fe000000000000ffff41fe53fe44fe46fe47fe48fe4afe4bfe",
    "4cfe000000000000ffff00005afe58fe43fe56fe42fe4efe4dfe000000000000ffff0000ffffffffffff208021802280",
    "2380248025802680278028802980ffffffff088017805980ff7f198000001880000055801a805a805d8051802c802d80",
    "2e802f803080318032803380348035804480458046804780488049804a804b804c804d80388039803a803b803c803d80",
    "3e803f80408041803280548053800b800c80588001ff02ff03ff04ff05ff06ff07ff08ff09ff00ff61806b802cfc3a80",
    "3b80000000000000000000000000638000000000000064806e806d80000000000000698067800000ffff6580ffff6680",
    "ffff00006880000000000000000000000000017f0180028003800480058006800780088009800a800b800c800d800e80",
    "0f8010801180128013801480158016801780188019801a801b801c801d80ffff60802000210022002300240025002600",
    "2700280029002a002b002c002d002e002f0030003100320033003400350036003700380039003a003b003c003d003e00",
    "3f0040004100420043004400450046004700480049004a004b004c004d004e004f005000510052005300540055005600",
    "5700580059005a005b005c005d005e005f0060006100620063006400650066006700680069006a006b006c006d006e00",
    "6f0070007100720073007400750076007700780079007a007b007c007d007e005280e0470880e0481780e0495980e04b",
    "1980e04d1880e04f5580e0501a80e0515a80e0525d80e0535180e0735480e0745380e0750b80e0760c80e0775880e084",
    "2cfce08d6380e0916480e0926e80e0936d80ffff00001b011b80080e5080090f09800a1c5f800d1c0a800ae05f800de0",
    "0a80ffff00002a372a002d4a5c802b4e5b802fe02f00ffff00002a372a002d4a2d002b4e2b002fe02f00ffff0000",
);

fn default_table() -> Vec<u8> {
    let h = DEFAULT_TABLE_HEX.as_bytes();
    h.chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect()
}

/// Identity of a slot in the key table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Slot {
    Ext(u8),
    Ascii(u8),
    Pair(u8, u8, u8), // list, ascii, scan
}

struct Entry {
    off: usize,
    slot: Slot,
    value: u16,
}

fn rd16(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*d.get(o)?, *d.get(o + 1)?]))
}

fn table_entries(p: &[u8]) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut pos = 0;
    for blk in 0..2 {
        let (Some(&first), Some(&last)) = (p.get(pos), p.get(pos + 1)) else { return out };
        pos += 2;
        for code in first..=last {
            let Some(v) = rd16(p, pos) else { return out };
            let slot = if blk == 0 { Slot::Ext(code) } else { Slot::Ascii(code) };
            out.push(Entry { off: pos, slot, value: v });
            pos += 2;
        }
    }
    let mut list = 0u8;
    while pos + 4 <= p.len() {
        let (a, s) = (p[pos], p[pos + 1]);
        let v = rd16(p, pos + 2).unwrap();
        if a == 0xFF && s == 0xFF {
            list += 1;
            pos += 4;
            continue;
        }
        out.push(Entry { off: pos + 2, slot: Slot::Pair(list, a, s), value: v });
        pos += 4;
    }
    out
}

fn ki(k: K, shift: bool, ctrl: bool, alt: bool) -> Option<KeyIn> {
    Some(KeyIn { k, m: Mods { shift, ctrl, alt } })
}

/// Extended key (ASCII 0) by BIOS scan code.
fn ext_key(scan: u8) -> Option<KeyIn> {
    let alt = |c: char| ki(K::Char(c), false, false, true);
    match scan {
        0x0F => ki(K::Tab, true, false, false),
        0x10..=0x19 => alt("qwertyuiop".as_bytes()[(scan - 0x10) as usize] as char),
        0x1E..=0x26 => alt("asdfghjkl".as_bytes()[(scan - 0x1E) as usize] as char),
        0x2C..=0x32 => alt("zxcvbnm".as_bytes()[(scan - 0x2C) as usize] as char),
        0x1A => alt('['),
        0x1B => alt(']'),
        0x1C => ki(K::Enter, false, false, true),
        0x27 => alt(';'),
        0x28 => alt('\''),
        0x29 => alt('`'),
        0x2B => alt('\\'),
        0x33 => alt(','),
        0x34 => alt('.'),
        0x35 => alt('/'),
        0x3B..=0x44 => ki(K::F(scan - 0x3A), false, false, false),
        0x54..=0x5D => ki(K::F(scan - 0x53), true, false, false),
        0x5E..=0x67 => ki(K::F(scan - 0x5D), false, true, false),
        0x68..=0x71 => ki(K::F(scan - 0x67), false, false, true),
        0x47 => ki(K::Home, false, false, false),
        0x48 => ki(K::Up, false, false, false),
        0x49 => ki(K::PgUp, false, false, false),
        0x4A => ki(K::PadMinus, false, false, true),
        0x4B => ki(K::Left, false, false, false),
        0x4D => ki(K::Right, false, false, false),
        0x4E => ki(K::PadPlus, false, false, true),
        0x4F => ki(K::End, false, false, false),
        0x50 => ki(K::Down, false, false, false),
        0x51 => ki(K::PgDn, false, false, false),
        0x52 => ki(K::Ins, false, false, false),
        0x53 => ki(K::Del, false, false, false),
        0x73 => ki(K::Left, false, true, false),
        0x74 => ki(K::Right, false, true, false),
        0x75 => ki(K::End, false, true, false),
        0x76 => ki(K::PgDn, false, true, false),
        0x77 => ki(K::Home, false, true, false),
        0x78..=0x81 => alt("1234567890".as_bytes()[(scan - 0x78) as usize] as char),
        0x82 => alt('-'),
        0x83 => alt('='),
        0x84 => ki(K::PgUp, false, true, false),
        0x85 => ki(K::F(11), false, false, false),
        0x86 => ki(K::F(12), false, false, false),
        0x87 => ki(K::F(11), true, false, false),
        0x88 => ki(K::F(12), true, false, false),
        0x89 => ki(K::F(11), false, true, false),
        0x8A => ki(K::F(12), false, true, false),
        0x8B => ki(K::F(11), false, false, true),
        0x8C => ki(K::F(12), false, false, true),
        0x8D => ki(K::Up, false, true, false),
        0x8E => ki(K::PadMinus, false, true, false),
        0x90 => ki(K::PadPlus, false, true, false),
        0x91 => ki(K::Down, false, true, false),
        0x92 => ki(K::Ins, false, true, false),
        0x93 => ki(K::Del, false, true, false),
        0x94 => ki(K::Tab, false, true, false),
        0x97 => ki(K::Home, false, false, true),
        0x98 => ki(K::Up, false, false, true),
        0x99 => ki(K::PgUp, false, false, true),
        0x9B => ki(K::Left, false, false, true),
        0x9D => ki(K::Right, false, false, true),
        0x9F => ki(K::End, false, false, true),
        0xA0 => ki(K::Down, false, false, true),
        0xA1 => ki(K::PgDn, false, false, true),
        0xA2 => ki(K::Ins, false, false, true),
        0xA3 => ki(K::Del, false, false, true),
        0xA5 => ki(K::Tab, false, false, true),
        _ => None,
    }
}

/// Key producing an ASCII code (range B of the table).
fn ascii_key(c: u8) -> Option<KeyIn> {
    let ctrl = |c: char| ki(K::Char(c), false, true, false);
    match c {
        0x01..=0x1A => ctrl((b'a' + c - 1) as char),
        0x1B => ctrl('['),
        0x1C => ctrl('\\'),
        0x1D => ctrl(']'),
        0x1F => ctrl('-'),
        0x20..=0x7E => ki(K::Char(c as char), false, false, false),
        0x7F => ki(K::Backspace, false, true, false),
        _ => None,
    }
}

fn slot_key(s: Slot) -> Option<KeyIn> {
    match s {
        Slot::Ext(scan) => ext_key(scan),
        Slot::Ascii(c) => ascii_key(c),
        // grey (E0-prefixed) cursor keys are the same keys for us
        Slot::Pair(0, _, scan) => ext_key(scan),
        Slot::Pair(1, a, s) => match (a, s) {
            (0x1B, 0x01) => ki(K::Esc, false, false, false),
            (0x08, 0x0E) => ki(K::Backspace, false, false, false),
            (0x09, 0x0F) => ki(K::Tab, false, false, false),
            (0x0A, _) => ki(K::Enter, false, true, false),
            (0x0D, _) => ki(K::Enter, false, false, false),
            _ => None,
        },
        // keypad with NumLock off (WP's Screen Up / Down keys)
        Slot::Pair(2, 0x2D, 0x4A) => ki(K::PadMinus, false, false, false),
        Slot::Pair(2, 0x2B, 0x4E) => ki(K::PadPlus, false, false, false),
        Slot::Pair(..) => None,
    }
}

/// Human-readable key label for macro names / descriptions.
pub fn key_label(k: &KeyIn) -> String {
    let mut s = String::new();
    if k.m.shift {
        s.push_str("Shift-");
    }
    if k.m.ctrl {
        s.push_str("Ctrl-");
    }
    if k.m.alt {
        s.push_str("Alt-");
    }
    match k.k {
        K::Char(' ') => s.push_str("Space"),
        K::Char(c) if k.m.ctrl || k.m.alt => s.push(c.to_ascii_uppercase()),
        K::Char(c) => s.push(c),
        K::F(n) => s.push_str(&format!("F{n}")),
        K::Backspace => s.push_str("Bksp"),
        K::PgUp => s.push_str("PgUp"),
        K::PgDn => s.push_str("PgDn"),
        K::PadPlus => s.push_str("Grey +"),
        K::PadMinus => s.push_str("Grey -"),
        other => s.push_str(&format!("{other:?}")),
    }
    s
}

pub fn load(p: &Path) -> std::io::Result<Keyboard> {
    let d = std::fs::read(p)?;
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    parse(&d, &name).map_err(std::io::Error::other)
}

/// Parse a .WPK file.
pub fn parse(d: &[u8], name: &str) -> Result<Keyboard, String> {
    if is_v6(d) {
        return parse6(d, name);
    }
    let f = crate::wpm::parse_wpc(d)?;
    if f.ftype != 3 {
        return Err(format!("not a keyboard file (type {})", f.ftype));
    }
    let table = f.packet(1).ok_or("keyboard file has no key table")?;
    let mut kb = Keyboard { name: name.to_string(), ..Default::default() };

    // packet 2: keyboard macros
    if let Some(p) = f.packet(2) {
        let count = p.first().copied().unwrap_or(0);
        let mut i = 1;
        for _ in 0..count {
            let (Some(&n), Some(len)) = (p.get(i), rd16(p, i + 1)) else { break };
            let end = (i + 3 + len as usize).min(p.len());
            kb.macros.insert(n, crate::wpm::words_of(&p[(i + 3).min(end)..end]));
            i = end;
        }
    }

    let defaults: HashMap<Slot, u16> = table_entries(&default_table()).into_iter().map(|e| (e.slot, e.value)).collect();
    let mut by_off: HashMap<usize, String> = HashMap::new();
    for e in table_entries(table) {
        let Some(key) = slot_key(e.slot) else { continue };
        let def = defaults.get(&e.slot).copied();
        if def == Some(e.value) || e.value == 0xFFFF || e.value == 0x7FFF {
            continue;
        }
        let label = key_label(&key);
        let action = match e.value {
            0x0000 => KeyAction::Macro { name: format!("(unassigned {label})"), body: Vec::new() },
            v @ (0x0020..=0x007E | 0x0100..=0x0CFF) => match crate::wpm::word_char(v) {
                Some(c) => KeyAction::Input(Input::Char(c)),
                None => continue,
            },
            0x8061 => KeyAction::Input(Input::Char('-')),
            v @ (0x8056 | 0x806C..=0x806E | 0xFC2C | 0xFF00..=0xFF09) => {
                KeyAction::Macro { name: format!("{{{v:04X}}} {label}"), body: vec![v] }
            }
            v @ 0x8000..=0x80FF => KeyAction::Input(Input::Func(crate::wpm::key_func(v))),
            v @ 0xFE00..=0xFEFF => {
                let c = (v & 0xFF) as u8 as char;
                if !c.is_ascii_alphabetic() {
                    continue;
                }
                KeyAction::Input(Input::Func(Func::AltLetter(c.to_ascii_uppercase())))
            }
            v @ 0xFD00..=0xFDFF => {
                let n = (v & 0xFF) as u8;
                let name = format!("KEY MACRO {n} ({label})");
                if let Some(d) = def {
                    kb.original.insert(name.clone(), d);
                }
                KeyAction::Macro { name: name.clone(), body: kb.macros.get(&n).cloned().unwrap_or_default() }
            }
            _ => continue,
        };
        let id = match &action {
            KeyAction::Macro { name, .. } | KeyAction::Macro6 { name, .. } => name.clone(),
            KeyAction::Input(_) => label,
        };
        by_off.insert(e.off, id);
        kb.map.insert(key, action);
    }

    // packet 3: key descriptions (45-byte records)
    if let Some(p) = f.packet(3) {
        for r in p.chunks_exact(45) {
            let off = u16::from_le_bytes([r[2], r[3]]) as usize;
            let len = (r[4] as usize).min(40);
            let text = crate::wpm::decode_wp_string(&r[5..5 + len]);
            if let Some(id) = by_off.get(&off) {
                kb.descriptions.insert(id.clone(), text);
            }
        }
    }
    Ok(kb)
}

// ------------------------------------------- keyboards of WordPerfect 6.x

/// A keyboard file of WordPerfect 6.x (file type 3, version 2.x).
pub fn is_v6(d: &[u8]) -> bool {
    d.len() >= 32 && d[..4] == [0xFF, b'W', b'P', b'C'] && d[9] == 3 && d[10] >= 2
}

/// What Edit and Map say about a keyboard of 6.x when it is saved.
pub const V6_SAVED: &str = "saved as a keyboard of WordPerfect 6";

/// The original keyboard of 6.2 (the key table of WP.FIL, identical to
/// the table of a 6.2 keyboard that changes nothing).
const DEFAULT62_HEX: &str = concat!(
    "0fa65ee0ecfdf2fde0fdedfdeffdf4fdf0fde4fdeafdebfd000000000000ffffdcfdeefddffde1fde2fde3fde5fde6fd",
    "e7fd000000000000ffff0000f5fdf3fddefdf1fdddfde9fde8fd000000000000ffff0000ffffffffffff22e021e068e1",
    "23e024e025e026e027e028e029e0ffffffff08e017e059e0000019e0000018e0000055e01ae05ae05de051e02ce02de0",
    "2ee02fe030e031e032e033e034e035e044e045e046e047e048e049e04ae04be04ce04de038e039e03ae03be03ce03de0",
    "3ee03fe040e041e032e054e053e00be00ce058e0f7fdf8fdf9fdfafdfbfdfcfdfdfdfefdfffdf6fd61e06be057e03ae0",
    "3be092e013e4b1e105e48ae505e263e0000000006ae064e06ee06de000000000000069e067e00000ffff65e0ffff66e0",
    "ffff000068e0000000000000000000000000017f7ce025e07ee08de080e081e082e083e084e085e086e087e088e07be4",
    "8ae08be08ce01be08ee08fe027e091e092e093e094e095e096e097e098e0ffff60e02000210022002300240025002600",
    "2700280029002a002b002c002d002e002f0030003100320033003400350036003700380039003a003b003c003d003e00",
    "3f0040004100420043004400450046004700480049004a004b004c004d004e004f005000510052005300540055005600",
    "5700580059005a005b005c005d005e005f0060006100620063006400650066006700680069006a006b006c006d006e00",
    "6f0070007100720073007400750076007700780079007a007b007c007d007e0052e0e04708e0e04817e0e04959e0e04b",
    "19e0e04d18e0e04f55e0e0501ae0e0515ae0e0525de0e05351e0e07354e0e07453e0e0750be0e0760ce0e07758e0e084",
    "57e0e08d63e0e09164e0e0926ee0e0936de0ffff00001b0120e0080e50e0090f09e00a1c5fe00d1c0ae00ae05fe00de0",
    "0ae0ffff00002a372a002d4a5ce02b4e5be02fe02f00ffff00002a372a002d4a2d002b4e2b002fe02f00ffff0000",
);

fn default62() -> Vec<u8> {
    let h = DEFAULT62_HEX.as_bytes();
    h.chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()).collect()
}

/// The packets of a 6.x file: (number of the index entry, type, bytes).
fn packets6(d: &[u8]) -> Vec<(usize, u8, &[u8])> {
    let n = rd16(d, 18).unwrap_or(0) as usize;
    let mut out = Vec::new();
    for k in 1..n {
        let e = 16 + 14 * k;
        let Some(ent) = d.get(e..e + 14) else { break };
        let size = u32::from_le_bytes([ent[6], ent[7], ent[8], ent[9]]) as usize;
        let off = u32::from_le_bytes([ent[10], ent[11], ent[12], ent[13]]) as usize;
        if ent[1] == 0 {
            continue;
        }
        if let Some(p) = d.get(off..off.saturating_add(size)) {
            out.push((k, ent[1], p));
        }
    }
    out
}

fn utf16(b: &[u8]) -> String {
    let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&w| w != 0).collect();
    String::from_utf16_lossy(&w)
}

/// A command of a 6.x keyboard (action word 0xE000…) as ours.  The
/// commands whose word is below 0xE070 are those of 5.1 (0x80xx); the
/// others are named by the key that has them on 6.2's own keyboard.
fn command6(v: u16) -> Option<Input> {
    use crate::keys::{K62_OUTLINE, K62_SWITCH_TO};
    let f = |x: Func| Some(Input::Func(x));
    let low = v & 0x0FFF;
    match v {
        0xE057 => f(Func::MacroCommands),
        // GoToDlg
        0xE579 => f(Func::GoTo),
        0xE07C | 0xE092 => f(Func::Compose),
        0xE168 => f(Func::Other(K62_SWITCH_TO)),
        0xE1B1 => f(Func::Other(0x804E)),
        0xE58A => f(Func::Other(0x8042)),
        0xE405 => f(Func::Other(0x804F)),
        0xE205 => f(Func::Other(0x8043)),
        0xE413 => f(Func::Other(0x8037)),
        0xE47B => f(Func::CtrlLetter('N')),
        // PageNumberDisplayFormat and WindowNext: what Ctrl-P and Ctrl-Y
        // do on 6.2's own keyboard (6.2 does not list them as changed)
        0xE2D6 => f(Func::CtrlLetter('P')),
        0xE0A0 => f(Func::CtrlLetter('Y')),
        // (Ctrl-F5 of 6.2, where 5.1 has Text In/Out: the Outline box)
        0xE048 => f(Func::Other(K62_OUTLINE)),
        // the Ctrl-letter commands of 6.2, by their key
        0xE07E..=0xE098 => {
            let def = default62();
            let e = table_entries(&def).into_iter().find(|e| e.value == v && matches!(e.slot, Slot::Ascii(1..=0x1A)))?;
            let Slot::Ascii(c) = e.slot else { return None };
            f(Func::CtrlLetter((b'@' + c) as char))
        }
        // 5.1's Ctrl-letter words mean other things in 6.x
        0xE000 | 0xE008..=0xE00C | 0xE017..=0xE01B | 0xE020..=0xE056 | 0xE058..=0xE06F => match crate::wpm::key_func(0x8000 | low) {
            Func::Other(_) => match 0x8000 | low {
                0x8061 => Some(Input::Char('-')),
                _ => None,
            },
            x => f(x),
        },
        _ => None,
    }
}

/// The parts of a keyboard file of 6.x: the key table (packet 1), the
/// macros (packets 5, found by number through packet 2: each a whole
/// macro file), the texts a key types (packet 3) and the descriptions of
/// the keys by their place in the table (packet 4).
struct Parts6<'a> {
    table: &'a [u8],
    macros: HashMap<u8, &'a [u8]>,
    texts: HashMap<u8, String>,
    descs: HashMap<usize, String>,
}

fn parts6(d: &[u8]) -> Result<Parts6<'_>, String> {
    if rd16(d, 12) != Some(0) {
        return Err("file is locked (password)".into());
    }
    let packets = packets6(d);
    let table = packets.iter().find(|p| p.1 == 1).map(|p| p.2).ok_or("keyboard file has no key table")?;
    if table.len() < 0x232 {
        return Err("keyboard file has a damaged key table".into());
    }
    let mut macros = HashMap::new();
    if let Some(p) = packets.iter().find(|p| p.1 == 2).map(|p| p.2) {
        let count = p.first().copied().unwrap_or(0) as usize;
        for r in p.get(1..).unwrap_or(&[]).chunks_exact(6).take(count) {
            let entry = u16::from_le_bytes([r[3], r[4]]) as usize;
            if let Some((_, _, m)) = packets.iter().find(|p| p.0 == entry && p.1 == 5) {
                macros.insert(r[0], *m);
            }
        }
    }
    // texts: count, then (number, length of the record, UTF-16 text)
    let mut texts = HashMap::new();
    if let Some(p) = packets.iter().find(|p| p.1 == 3).map(|p| p.2) {
        let mut i = 1;
        for _ in 0..p.first().copied().unwrap_or(0) {
            let (Some(&n), Some(len)) = (p.get(i), rd16(p, i + 1)) else { break };
            let end = (i + len as usize).min(p.len());
            texts.insert(n, utf16(p.get(i + 3..end).unwrap_or(&[])));
            if len < 3 {
                break;
            }
            i = end;
        }
    }
    // descriptions: 85-byte records (ascii, scan, offset in the table, length, UTF-16 text)
    let mut descs = HashMap::new();
    if let Some(p) = packets.iter().find(|p| p.1 == 4).map(|p| p.2) {
        for r in p.chunks_exact(85) {
            let off = u16::from_le_bytes([r[2], r[3]]) as usize;
            let len = (r[4] as usize).min(80);
            descs.insert(off, utf16(&r[5..5 + len]));
        }
    }
    Ok(Parts6 { table, macros, texts, descs })
}

/// The source of a macro of 6.x (one stored in a keyboard or a file):
/// its text, or the text decoded from its compiled form.
pub fn macro6_source(m: &[u8]) -> Result<String, String> {
    match crate::mac6::kind_of(m) {
        crate::mac6::Kind::Wp6(s) if !s.trim().is_empty() => Ok(s),
        _ => crate::mac6_dec::decompile(m),
    }
}

/// The name 6.2 shows for a word of a 6.x key table that is no
/// character, text or macro: a command (`GoToDlg`), an Alt key.
pub fn word6_name(v: u16) -> String {
    match v {
        0xFDDC..=0xFDF5 => format!("Alt+{}", (b'A' + (v - 0xFDDC) as u8) as char),
        0xFDF6..=0xFDFF => format!("Alt+{}", (v - 0xFDF6) % 10),
        0xE000..=0xEFFF => match crate::mac6_ids::name(v & 0x0FFF) {
            Some(n) => n.to_string(),
            None => format!("Command {:03X}", v & 0x0FFF),
        },
        _ => format!("{v:04X}"),
    }
}

/// What a command word of a 6.x keyboard does here.
enum Cmd6 {
    Input(Input),
    /// what a key of our own keyboard does (6.2's CtrlDelKey …)
    Key(KeyIn),
    /// a command of 6.x macros: played as a one-line macro
    Macro(&'static str),
    /// a key that does nothing on the editing screen of 6.2 (Alt+digit)
    Nothing,
}

fn cmd6(v: u16) -> Option<Cmd6> {
    let ctrl = |k: K| Cmd6::Key(KeyIn { k, m: Mods { ctrl: true, ..Default::default() } });
    match v {
        // Ctrl+Del, Ctrl+Ins: what those keys do
        0xE06D => return Some(ctrl(K::Del)),
        0xE06E => return Some(ctrl(K::Ins)),
        // Alt+0 … Alt+9: nothing on the editing screen of 6.2 (seen there)
        0xFDF6..=0xFDFF => return Some(Cmd6::Nothing),
        _ => {}
    }
    if let Some(i) = command6(v) {
        return Some(Cmd6::Input(i));
    }
    let name = crate::mac6_ids::name(v & 0x0FFF).filter(|_| v & 0xF000 == 0xE000)?;
    crate::mac6c::has(name).then_some(Cmd6::Macro(name))
}

/// Parse a keyboard file of WordPerfect 6.x (`parts6`).
fn parse6(d: &[u8], name: &str) -> Result<Keyboard, String> {
    let parts = parts6(d)?;
    let mut kb = Keyboard { name: name.to_string(), v6: true, ..Default::default() };
    let defaults: HashMap<Slot, u16> = table_entries(&default62()).into_iter().map(|e| (e.slot, e.value)).collect();
    for e in table_entries(parts.table) {
        let Some(key) = slot_key(e.slot) else { continue };
        if defaults.get(&e.slot) == Some(&e.value) || e.value == 0xFFFF || e.value == 0x7FFF || kb.map.contains_key(&key) {
            continue;
        }
        let label = key_label(&key);
        let desc = parts.descs.get(&e.off).cloned().unwrap_or_default();
        let action = match e.value {
            0x0000 => KeyAction::Macro { name: format!("(unassigned {label})"), body: Vec::new() },
            v @ (0x0020..=0x007E | 0x0100..=0x0CFF) => match crate::wpm::word_char(v) {
                Some(c) => KeyAction::Input(Input::Char(c)),
                None => {
                    kb.unknown.push(label);
                    continue;
                }
            },
            v @ 0xFDDC..=0xFDF5 => KeyAction::Input(Input::Func(Func::AltLetter((b'A' + (v - 0xFDDC) as u8) as char))),
            v @ 0xFE00..=0xFEFF => {
                let n = (v & 0xFF) as u8;
                let name = if desc.is_empty() { format!("{n} ({label})") } else { desc.clone() };
                match parts.macros.get(&n) {
                    // (a macro that cannot be read never keeps the keyboard from loading)
                    Some(m) => KeyAction::Macro6 { name, src: std::panic::catch_unwind(|| macro6_source(m)).unwrap_or_else(|_| Err("its compiled form cannot be read".into())) },
                    None => {
                        kb.notes.insert(key, format!("ERROR: {label}: its macro {n} is missing from the keyboard {name}", name = kb.name));
                        kb.unknown.push(label);
                        continue;
                    }
                }
            }
            v @ 0xFF00..=0xFFFE => match parts.texts.get(&((v & 0xFF) as u8)) {
                Some(t) => KeyAction::Macro { name: format!("{label}: {t}"), body: t.chars().filter_map(crate::wpm::char_word).collect() },
                None => {
                    kb.notes.insert(key, format!("ERROR: {label}: its text is missing from the keyboard {}", kb.name));
                    kb.unknown.push(label);
                    continue;
                }
            },
            v => match cmd6(v) {
                Some(Cmd6::Input(i)) => KeyAction::Input(i),
                Some(Cmd6::Key(k)) => match crate::keys::default_map(k) {
                    Some(i) => KeyAction::Input(i),
                    None => {
                        kb.notes.insert(key, format!("{label} ({}) does nothing here", word6_name(v)));
                        kb.words.insert(key, v);
                        continue;
                    }
                },
                Some(Cmd6::Macro(c)) => KeyAction::Macro6 { name: if desc.is_empty() { c.to_string() } else { desc.clone() }, src: Ok(c.to_string()) },
                // (as in 6.2: an Alt+digit does nothing on the editing screen)
                Some(Cmd6::Nothing) => {
                    kb.notes.insert(key, format!("{label} ({}) does nothing on the editing screen", word6_name(v)));
                    kb.words.insert(key, v);
                    continue;
                }
                None => {
                    kb.notes.insert(key, format!("ERROR: {label}: the command {} of the keyboard is not available in this program", word6_name(v)));
                    kb.words.insert(key, v);
                    kb.unknown.push(format!("{label} ({})", word6_name(v)));
                    continue;
                }
            },
        };
        if !desc.is_empty() {
            let id = match &action {
                KeyAction::Macro { name, .. } | KeyAction::Macro6 { name, .. } => name.clone(),
                KeyAction::Input(_) => label,
            };
            kb.descriptions.insert(id, desc);
        }
        kb.words.insert(key, e.value);
        // (two places of the table can give one key, the keypad and the grey
        // cursor keys: one with an action wins over one without)
        if kb.notes.remove(&key).is_some() {
            let label = key_label(&key);
            kb.unknown.retain(|u| *u != label && !u.starts_with(&format!("{label} (")));
        }
        kb.map.insert(key, action);
    }
    Ok(kb)
}

// ------------------------------------- editing a keyboard of 6.x

/// What a key of a 6.x keyboard does that 5.1 macro words cannot say.
#[derive(Clone, Debug, PartialEq)]
pub enum Six {
    /// a word of the key table, kept as it is (a command of 6.x)
    Word(u16),
    /// a macro of 6.x: the whole macro file, as the keyboard stores it
    Macro(Vec<u8>),
}

/// The action of a word of a 6.x key table, for editing: 5.1 words where
/// they say the same, else the word or macro kept as it is.
fn def6_action(v: u16, parts: Option<&Parts6>) -> (Vec<u16>, Option<Six>) {
    match v {
        0x0000 => (vec![], None),
        0x0020..=0x007E | 0x0100..=0x0CFF => (vec![v], None),
        0xFDDC..=0xFDF5 => (vec![0xFE41 + (v - 0xFDDC)], None),
        0xFE00..=0xFEFF => match parts.and_then(|p| p.macros.get(&((v & 0xFF) as u8))) {
            Some(m) => (vec![], Some(Six::Macro(m.to_vec()))),
            None => (vec![], Some(Six::Word(v))),
        },
        // (a text with a character 5.1 words cannot hold stays the file's own)
        0xFF00..=0xFFFE => match parts.and_then(|p| p.texts.get(&((v & 0xFF) as u8))).and_then(|t| t.chars().map(crate::wpm::char_word).collect::<Option<Vec<u16>>>()) {
            Some(words) => (words, None),
            None => (vec![], Some(Six::Word(v))),
        },
        // a command that is a key of 5.1: its word (written back as this word)
        _ => match command6(v).as_ref().and_then(crate::wpm::input_word).filter(|&w| word6_of(w) == Some(v)) {
            Some(w) => (vec![w], None),
            None => (vec![], Some(Six::Word(v))),
        },
    }
}

/// A word of a 6.x key table as an edited definition (the Edit Key box
/// of the 6.2 interface: a command chosen from its list).
pub fn def6(v: u16) -> (Vec<u16>, Option<Six>) {
    def6_action(v, None)
}

/// The original 6.2 action of `key` as an edited definition (Keyboard
/// Map: Key, Original).
pub fn default6_def(key: &KeyIn) -> Option<(Vec<u16>, Option<Six>)> {
    let v = table_entries(&default62()).into_iter().find(|e| slot_key(e.slot).as_ref() == Some(key)).map(|e| e.value)?;
    (v != 0xFFFF && v != 0x7FFF).then(|| def6_action(v, None))
}

/// Read the redefined keys of a 6.x keyboard (for editing).
fn read_defs6(d: &[u8]) -> Result<Vec<KeyDef>, String> {
    let parts = parts6(d)?;
    let defaults: HashMap<Slot, u16> = table_entries(&default62()).into_iter().map(|e| (e.slot, e.value)).collect();
    let mut out: Vec<KeyDef> = Vec::new();
    for e in table_entries(parts.table) {
        let Some(key) = slot_key(e.slot) else { continue };
        if defaults.get(&e.slot) == Some(&e.value) || e.value == 0xFFFF || e.value == 0x7FFF || out.iter().any(|d| d.key == key) {
            continue;
        }
        let (words, six) = def6_action(e.value, Some(&parts));
        out.push(KeyDef { key, words, desc: parts.descs.get(&e.off).cloned().unwrap_or_default(), six });
    }
    Ok(out)
}

/// The word of a 6.x key table for one 5.1 macro word, if there is one
/// that does the same.
pub(crate) fn word6_of(w: u16) -> Option<u16> {
    match w {
        0x0020..=0x007E | 0x0100..=0x0CFF => Some(w),
        0xFE41..=0xFE5A => Some(0xFDDC + (w - 0xFE41)),
        0x8000..=0x80FF | crate::keys::K62_SWITCH_TO | crate::keys::K62_OUTLINE => {
            let want = Some(Input::Func(if w < 0x8100 { crate::wpm::key_func(w) } else { Func::Other(w) }));
            const SPECIAL: [u16; 9] = [0xE168, 0xE1B1, 0xE58A, 0xE405, 0xE205, 0xE413, 0xE47B, 0xE048, 0xE057];
            SPECIAL.into_iter().chain(0xE000..=0xE0FF).find(|&v| command6(v) == want)
        }
        _ => None,
    }
}

/// The source of a 6.x macro that does what these 5.1 words do: the
/// characters typed, the keys pressed (PRESSKEY of the 6.x key numbers is
/// not used: the commands are named).  `None`: a word has no command.
pub(crate) fn words_source(words: &[u16]) -> Option<String> {
    let mut src = String::new();
    let mut text = String::new();
    let flush = |src: &mut String, text: &mut String| {
        if !text.is_empty() {
            src.push_str(&format!("Type(\"{}\")\n", text.replace('"', "\"\"")));
            text.clear();
        }
    };
    for &w in words {
        if let Some(c) = crate::wpm::word_char(w).filter(|_| matches!(w, 0x0020..=0x007E | 0x0100..=0x0CFF)) {
            text.push(c);
            continue;
        }
        flush(&mut src, &mut text);
        let name = match w {
            0x000A => "HardReturn",
            0x0009 => "Tab",
            _ => {
                let v = word6_of(w)?;
                crate::mac6_ids::name(v & 0x0FFF).filter(|_| v & 0xF000 == 0xE000)?
            }
        };
        src.push_str(name);
        src.push('\n');
    }
    flush(&mut src, &mut text);
    Some(src)
}

/// Write a keyboard file of WordPerfect 6.x with these redefined keys:
/// the key table of 6.2 with the keys changed, the macros (kept byte for
/// byte as they were in the keyboard or the macro file), the texts and
/// the descriptions.  Actions in 5.1 words that 6.x cannot hold in its
/// table become a text (only characters) or a macro of 6.x.  `Err`: a key
/// whose action cannot be written (named).
/// The scan code of the key that gives a control character (or Space).
fn ascii_scan(c: u8) -> u8 {
    const LETTERS: &[u8; 26] = b"\x1E\x30\x2E\x20\x12\x21\x22\x23\x17\x24\x25\x26\x32\x31\x18\x19\x10\x13\x1F\x14\x16\x2F\x11\x2D\x15\x2C";
    match c {
        1..=26 => LETTERS[c as usize - 1],
        27 => 0x01,
        28 => 0x2B,
        29 => 0x1B,
        30 => 0x07,
        31 => 0x0C,
        32 => 0x39,
        _ => 0,
    }
}

/// (the tests' shorthand: the program writes on the file as it was read)
#[cfg(test)]
pub fn encode6(defs: &[KeyDef]) -> Result<Vec<u8>, String> {
    encode6_on(None, defs)
}

/// `encode6` on the keyboard file `base` was: its own key table and its
/// packets of other kinds are kept; only the keys it redefines (those
/// `read_defs6` lists) are set again, from `defs`.  Slots of the table
/// with no key here, entries 6.2 leaves empty, texts and macros of such
/// slots and their descriptions stay as the file had them.
pub fn encode6_on(base: Option<&[u8]>, defs: &[KeyDef]) -> Result<Vec<u8>, String> {
    let dflt = default62();
    let parts = base.map(parts6).transpose()?;
    let mut table = parts.as_ref().map_or_else(default62, |p| p.table.to_vec());
    let entries = table_entries(&table);
    let defaults: HashMap<Slot, u16> = table_entries(&dflt).into_iter().map(|e| (e.slot, e.value)).collect();
    // the default of a slot: 6.2's own; the offsets set by the keys below
    let dflt_of = |e: &Entry| defaults.get(&e.slot).copied().unwrap_or(e.value);
    let mut set: HashSet<usize> = HashSet::new();
    if parts.is_some() {
        // the keys the file redefines (as read_defs6 lists them) start from 6.2's action
        for e in &entries {
            if slot_key(e.slot).is_some() && e.value != 0xFFFF && e.value != 0x7FFF && defaults.get(&e.slot).is_some_and(|&v| v != e.value) {
                table[e.off..e.off + 2].copy_from_slice(&dflt_of(e).to_le_bytes());
                set.insert(e.off);
            }
        }
    }
    let reset = set.clone();
    let mut macros: Vec<Vec<u8>> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    let mut descs: Vec<(Slot, usize, String)> = Vec::new();
    // a text or macro of the file a kept slot (or a key kept as its word) names: taken along, numbered anew
    let mut carried: HashMap<u16, u16> = HashMap::new();
    let mut carry = |v: u16, macros: &mut Vec<Vec<u8>>, texts: &mut Vec<String>| -> u16 {
        let Some(p) = parts.as_ref() else { return v };
        if let Some(&n) = carried.get(&v) {
            return n;
        }
        let n = match v {
            0xFE01..=0xFEFF => match p.macros.get(&((v & 0xFF) as u8)) {
                Some(m) => {
                    macros.push(m.to_vec());
                    0xFE00 | macros.len() as u16
                }
                None => v,
            },
            0xFF01..=0xFFFE => match p.texts.get(&((v & 0xFF) as u8)) {
                Some(t) => {
                    texts.push(t.clone());
                    0xFF00 | texts.len() as u16
                }
                None => v,
            },
            _ => v,
        };
        carried.insert(v, n);
        n
    };
    for d in defs {
        let value = match (&d.six, d.words.as_slice()) {
            (Some(Six::Word(v)), _) => carry(*v, &mut macros, &mut texts),
            (Some(Six::Macro(m)), _) => {
                macros.push(m.clone());
                0xFE00 | macros.len() as u16
            }
            (None, []) => 0,
            (None, &[w]) if word6_of(w).is_some() => word6_of(w).unwrap_or(0),
            (None, words) if words.iter().all(|&w| matches!(w, 0x0020..=0x007E | 0x0100..=0x0CFF)) => {
                let Some(t) = words.iter().map(|&w| crate::wpm::word_char(w)).collect::<Option<String>>() else {
                    return Err(format!("the text of {} has characters a keyboard of WordPerfect 6 cannot hold", key_label(&d.key)));
                };
                texts.push(t);
                0xFF00 | texts.len() as u16
            }
            (None, words) => match words_source(words) {
                Some(src) => {
                    macros.push(crate::mac6::encode(&src));
                    0xFE00 | macros.len() as u16
                }
                None => return Err(format!("the action of {} uses keys that a keyboard of WordPerfect 6 cannot hold", key_label(&d.key))),
            },
        };
        if macros.len() > 250 || texts.len() > 250 {
            return Err("too many macros or texts for one keyboard".into());
        }
        let mut first: Option<&Entry> = None;
        // (of the slots of the key, those the file had changed; a key new here: all of them)
        let slots: Vec<&Entry> = entries.iter().filter(|e| slot_key(e.slot).as_ref() == Some(&d.key)).collect();
        let changed: Vec<&Entry> = slots.iter().copied().filter(|e| reset.contains(&e.off)).collect();
        for e in if changed.is_empty() { slots } else { changed } {
            table[e.off..e.off + 2].copy_from_slice(&value.to_le_bytes());
            set.insert(e.off);
            first.get_or_insert(e);
        }
        let Some(e) = first else { return Err(format!("the keyboard file has no place for {}", key_label(&d.key))) };
        // 6.2 lists (and keeps) the keys of the description packet only:
        // every key changed has its record, with or without a text
        if !d.desc.is_empty() || dflt_of(e) != value {
            descs.push((e.slot, e.off, d.desc.clone()));
        }
    }
    // the slots kept as the file had them: their texts and macros, their descriptions
    if let Some(p) = parts.as_ref() {
        for e in entries.iter().filter(|e| !set.contains(&e.off)) {
            let v = carry(e.value, &mut macros, &mut texts);
            table[e.off..e.off + 2].copy_from_slice(&v.to_le_bytes());
            if let Some(t) = p.descs.get(&e.off).filter(|_| e.value != dflt_of(e)) {
                descs.push((e.slot, e.off, t.clone()));
            }
        }
    }
    if macros.len() > 250 || texts.len() > 250 {
        return Err("too many macros or texts for one keyboard".into());
    }
    let u16s = |t: &str| t.encode_utf16().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    let mut packets: Vec<(u8, Vec<u8>)> = vec![(1, table)];
    let first_macro = packets.len() + 1;
    for m in &macros {
        packets.push((5, m.clone()));
    }
    if !macros.is_empty() {
        let mut p2 = vec![macros.len() as u8];
        for k in 0..macros.len() {
            p2.extend_from_slice(&[k as u8 + 1, 6, 0]);
            p2.extend_from_slice(&((first_macro + k) as u16).to_le_bytes());
            p2.push(0);
        }
        packets.push((2, p2));
    }
    if !texts.is_empty() {
        let mut p3 = vec![texts.len() as u8];
        for (k, t) in texts.iter().enumerate() {
            let mut b = u16s(t);
            b.extend_from_slice(&[0, 0]);
            p3.push(k as u8 + 1);
            p3.extend_from_slice(&(b.len() as u16 + 3).to_le_bytes());
            p3.extend(b);
        }
        packets.push((3, p3));
    }
    if !descs.is_empty() {
        let mut p4 = Vec::new();
        for (slot, off, text) in &descs {
            let (a, sc) = match *slot {
                Slot::Ext(s) => (0, s),
                // (with the scan code of its key, as 6.2 writes it)
                Slot::Ascii(c) => (c, ascii_scan(c)),
                Slot::Pair(_, a, s) => (a, s),
            };
            let mut b = u16s(&text.chars().take(40).collect::<String>());
            p4.extend_from_slice(&[a, sc]);
            p4.extend_from_slice(&(*off as u16).to_le_bytes());
            p4.push(b.len() as u8);
            b.resize(80, 0);
            p4.extend(b);
        }
        packets.push((4, p4));
    }
    // packets of kinds this program does not write: as they were
    if let Some(b) = base {
        packets.extend(packets6(b).into_iter().filter(|p| !(1..=5).contains(&p.1)).map(|p| (p.1, p.2.to_vec())));
    }
    // the prefix as 6.2 writes it: the index (entry 0 counts the entries),
    // then the packets; no document follows
    let n = packets.len() + 1;
    let mut off = 16 + 14 * n;
    let total = off + packets.iter().map(|p| p.1.len()).sum::<usize>();
    let mut out = b"\xFFWPC".to_vec();
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&[1, 3, 2, 0, 0, 0, 0, 0]);
    out.extend_from_slice(&[2, 0]);
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 8]);
    for (t, p) in &packets {
        out.extend_from_slice(&[0, *t, 1, 0, 0, 0]);
        out.extend_from_slice(&(p.len() as u32).to_le_bytes());
        out.extend_from_slice(&(off as u32).to_le_bytes());
        off += p.len();
    }
    for (_, p) in &packets {
        out.extend_from_slice(p);
    }
    Ok(out)
}

/// The name of the copy of a 6.x keyboard kept before its first change
/// here: the file's own name with an ending no other program uses.
pub fn original_copy(path: &Path) -> std::path::PathBuf {
    let mut n = path.file_name().unwrap_or_default().to_os_string();
    n.push(".original");
    path.with_file_name(n)
}

/// Write `bytes` over `path` safely: into a new file of the same folder,
/// then renamed over the old one (a failed write leaves the old file).
fn replace_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut n = path.file_name().unwrap_or_default().to_os_string();
    n.push(".tmp-bsw");
    let tmp = path.with_file_name(n);
    let r = std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, path));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r.map_err(|e| e.to_string())
}

/// Write the keyboard at `path`: a keyboard of 6.x as 6.x (on `base`, the
/// file as it was read, see `encode6_on`), else as 5.1.  Before a keyboard
/// of 6.x is first changed, the file as it was is kept beside it as
/// NAME.WPK.original (never overwritten later).  Returns what to tell
/// the user.
pub fn save_keyboard(path: &Path, defs: &[KeyDef], v6: bool, base: Option<&[u8]>) -> Result<Option<String>, String> {
    if !v6 {
        // (the file numbers its key macros with one byte and gives each a
        // length of two bytes)
        let long: Vec<&KeyDef> = defs.iter().filter(|d| d.simple().is_none()).collect();
        if long.len() > 255 {
            return Err(format!("a keyboard of 5.1 holds at most 255 keys with a macro, this one has {}", long.len()));
        }
        if let Some(d) = long.iter().find(|d| d.words.len() > 30_000) {
            return Err(format!("the macro of {} is too long for a keyboard of 5.1", key_label(&d.key)));
        }
        replace_file(path, &encode(defs))?;
        return Ok(None);
    }
    let bytes = encode6_on(base.filter(|b| is_v6(b)), defs)?;
    let backup = original_copy(path);
    let bname = backup.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut note = format!("{} {V6_SAVED}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    if path.exists() && !backup.exists() {
        std::fs::copy(path, &backup).map_err(|e| format!("cannot keep a copy of the keyboard -- {e}"))?;
        note.push_str(&format!("; the keyboard as it was is kept as {bname}"));
    } else if backup.exists() {
        note.push_str(&format!("; the first original stays in {bname}"));
    }
    replace_file(path, &bytes)?;
    Ok(Some(note))
}

// ------------------------------------------------- editing and writing

/// One redefined key, as edited in Setup → Keyboard Layout → Edit.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyDef {
    pub key: KeyIn,
    /// The action: one word (character, key, `{ALT x}` …) or a whole macro.
    pub words: Vec<u16>,
    pub desc: String,
    /// A keyboard of 6.x: what the key does if 5.1 words cannot say it
    /// (then `words` is empty).
    pub six: Option<Six>,
}

impl KeyDef {
    pub fn new(key: KeyIn, words: Vec<u16>, desc: &str) -> KeyDef {
        KeyDef { key, words, desc: desc.to_string(), six: None }
    }

    /// Can the action be stored directly in the key table?
    fn simple(&self) -> Option<u16> {
        match self.words.as_slice() {
            [] => Some(0),
            &[w @ (0x0020..=0x007E | 0x0100..=0x0CFF | 0x8000..=0x80FF | 0xFC2C | 0xFE00..=0xFEFF | 0xFF00..=0xFF09)] => Some(w),
            _ => None,
        }
    }
}

/// Where `key` stands in the key table of a keyboard file (of 5.1, or of
/// 6.x: `v6`): 6.2 lists the keys of a keyboard in this order.
pub fn table_order(key: &KeyIn, v6: bool) -> usize {
    let t = if v6 { default62() } else { default_table() };
    table_entries(&t).iter().position(|e| slot_key(e.slot).as_ref() == Some(key)).unwrap_or(usize::MAX)
}

/// Has the key table of a keyboard file (of 5.1, or of 6.x: `v6`) a place
/// for `key`?  The PC gives Shift with a cursor key the code of the key
/// alone, so Shift-Right, for one, has none.
pub fn storable(key: &KeyIn, v6: bool) -> bool {
    let t = if v6 { default62() } else { default_table() };
    table_entries(&t).into_iter().any(|e| slot_key(e.slot).as_ref() == Some(key))
}

/// What the keyboard editor says for a key a keyboard file cannot hold.
pub fn not_storable(key: &KeyIn) -> String {
    let sel = if key.m.shift && matches!(key.k, K::Left | K::Right | K::Up | K::Down | K::Home | K::End | K::PgUp | K::PgDn) { " (Shift with a cursor key selects text with every keyboard)" } else { "" };
    format!("ERROR: {} cannot be put in a keyboard file -- its key table has no place for it{sel}", key_label(key))
}

/// The action word the original keyboard gives `key`.
pub fn default_word(key: &KeyIn) -> Option<u16> {
    table_entries(&default_table()).into_iter().find(|e| slot_key(e.slot).as_ref() == Some(key)).map(|e| e.value)
}

/// Read the redefined keys of a .WPK file (for editing).
pub fn read_defs(d: &[u8]) -> Result<Vec<KeyDef>, String> {
    if is_v6(d) {
        return read_defs6(d);
    }
    let f = crate::wpm::parse_wpc(d)?;
    if f.ftype != 3 {
        return Err(format!("not a keyboard file (type {})", f.ftype));
    }
    let table = f.packet(1).ok_or("keyboard file has no key table")?;
    let mut macros: HashMap<u8, Vec<u16>> = HashMap::new();
    if let Some(p) = f.packet(2) {
        let count = p.first().copied().unwrap_or(0);
        let mut i = 1;
        for _ in 0..count {
            let (Some(&n), Some(len)) = (p.get(i), rd16(p, i + 1)) else { break };
            let end = (i + 3 + len as usize).min(p.len());
            macros.insert(n, crate::wpm::words_of(&p[(i + 3).min(end)..end]));
            i = end;
        }
    }
    let mut descs: HashMap<usize, String> = HashMap::new();
    if let Some(p) = f.packet(3) {
        for r in p.chunks_exact(45) {
            let off = u16::from_le_bytes([r[2], r[3]]) as usize;
            let len = (r[4] as usize).min(40);
            descs.insert(off, crate::wpm::decode_wp_string(&r[5..5 + len]));
        }
    }
    let defaults: HashMap<Slot, u16> = table_entries(&default_table()).into_iter().map(|e| (e.slot, e.value)).collect();
    let mut out: Vec<KeyDef> = Vec::new();
    for e in table_entries(table) {
        let Some(key) = slot_key(e.slot) else { continue };
        if defaults.get(&e.slot) == Some(&e.value) || e.value == 0xFFFF || e.value == 0x7FFF || out.iter().any(|d| d.key == key) {
            continue;
        }
        let words = match e.value {
            0 => vec![],
            v @ 0xFD00..=0xFDFF => macros.get(&((v & 0xFF) as u8)).cloned().unwrap_or_default(),
            v => vec![v],
        };
        out.push(KeyDef { key, words, desc: descs.get(&e.off).cloned().unwrap_or_default(), six: None });
    }
    Ok(out)
}

/// Write a .WPK keyboard file with these redefined keys.
pub fn encode(defs: &[KeyDef]) -> Vec<u8> {
    let mut table = default_table();
    let entries = table_entries(&default_table());
    let mut macros: Vec<(u8, Vec<u16>)> = Vec::new();
    let mut descs: Vec<(Slot, usize, String)> = Vec::new();
    for d in defs {
        let value = match d.simple() {
            Some(v) => v,
            // (more than 255 cannot be numbered: save_keyboard refuses them)
            None if macros.len() >= 255 => continue,
            None => {
                let n = macros.len() as u8 + 1;
                macros.push((n, d.words.clone()));
                0xFD00 | n as u16
            }
        };
        let mut first = None;
        for e in entries.iter().filter(|e| slot_key(e.slot).as_ref() == Some(&d.key)) {
            table[e.off..e.off + 2].copy_from_slice(&value.to_le_bytes());
            first.get_or_insert((e.slot, e.off));
        }
        if let Some((slot, off)) = first {
            if !d.desc.is_empty() {
                descs.push((slot, off, d.desc.clone()));
            }
        }
    }
    let mut p2 = Vec::new();
    if !macros.is_empty() {
        p2.push(macros.len() as u8);
        for (n, w) in &macros {
            let mut b: Vec<u8> = w.iter().flat_map(|x| x.to_le_bytes()).collect();
            b.extend_from_slice(&[0, 0]);
            p2.push(*n);
            p2.extend_from_slice(&(b.len() as u16).to_le_bytes());
            p2.extend(b);
        }
    }
    let mut p3 = Vec::new();
    for (slot, off, text) in &descs {
        let (a, sc) = match *slot {
            Slot::Ext(s) => (0, s),
            Slot::Ascii(c) => (c, 0),
            Slot::Pair(_, a, s) => (a, s),
        };
        let mut rec = vec![a, sc];
        rec.extend_from_slice(&(*off as u16).to_le_bytes());
        let mut t = crate::wpm::encode_wp_string(text, 39);
        t.push(0);
        rec.push(t.len() as u8);
        t.resize(40, 0);
        rec.extend(t);
        p3.extend(rec);
    }
    let packets: Vec<(u16, &[u8])> = vec![(1, &table), (2, &p2), (3, &p3)];
    let header = 16 + 10 * 5;
    let total = header + packets.iter().map(|p| p.1.len()).sum::<usize>();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"\xFFWPC");
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&[1, 3, 1, 1, 0, 0, 0, 0]);
    out.extend_from_slice(&[0xFB, 0xFF, 5, 0, 50, 0, 0, 0, 0, 0]);
    let mut off = header;
    for (t, p) in &packets {
        if p.is_empty() {
            out.extend_from_slice(&[0u8; 10]);
            continue;
        }
        out.extend_from_slice(&t.to_le_bytes());
        out.extend_from_slice(&(p.len() as u32).to_le_bytes());
        out.extend_from_slice(&(off as u32).to_le_bytes());
        off += p.len();
    }
    out.extend_from_slice(&[0u8; 10]);
    for (_, p) in &packets {
        out.extend_from_slice(p);
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::path::PathBuf;

    fn her_dir() -> Option<PathBuf> {
        ["I:\\Claude Space\\wp51", "/mnt/i/Claude Space/wp51"].iter().map(PathBuf::from).find(|p| p.is_dir())
    }

    fn key(k: K) -> KeyIn {
        KeyIn { k, m: Mods::default() }
    }

    #[test]
    fn default_table_is_identity() {
        let d = default_table();
        assert_eq!(d.len(), 718);
        // every real key slot of the default table maps to a KeyIn
        let n = table_entries(&d).iter().filter(|e| slot_key(e.slot).is_some()).count();
        assert!(n > 200, "{n}");
    }

    #[test]
    fn wpk_wpm_all_her_keyboards() {
        let Some(dir) = her_dir() else { return };
        let mut n = 0;
        for sub in ["", "WPM"] {
            for e in std::fs::read_dir(dir.join(sub)).unwrap().flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wpk")) {
                    let kb = load(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
                    n += 1;
                    for a in kb.map.values() {
                        if let KeyAction::Macro { name, body } = a {
                            if name.starts_with("KEY MACRO") {
                                assert!(!body.is_empty(), "{}: {name}", p.display());
                            }
                        }
                    }
                }
            }
        }
        assert!(n >= 8, "{n}");

        let alt = load(&dir.join("WPM").join("ALTRNAT.WPK")).unwrap();
        let f = |k: KeyIn| match alt.map.get(&k) {
            Some(KeyAction::Input(Input::Func(f))) => Some(*f),
            _ => None,
        };
        assert_eq!(f(key(K::F(1))), Some(Func::Help));
        assert_eq!(f(key(K::F(3))), Some(Func::Esc));
        assert_eq!(f(key(K::Esc)), Some(Func::Cancel));
        assert!(!alt.map.contains_key(&key(K::F(2))));
        assert!(!alt.map.contains_key(&key(K::Char('a'))));
        assert_eq!(alt.map.len(), 3, "{:?}", alt.map.keys().collect::<Vec<_>>());
        assert_eq!(alt.descriptions.get("F1").map(|s| s.as_str()), Some("Help"));

        let us = load(&dir.join("WPM").join("US.WPK")).unwrap();
        assert!(us.map.is_empty());

        // DE_DOS: Alt-Q types '@' (German AltGr), Alt-M types µ
        let de = load(&dir.join("WPM").join("DE_DOS.WPK")).or_else(|_| load(&dir.join("DE_DOS.WPK"))).unwrap();
        let altk = |c| KeyIn { k: K::Char(c), m: Mods { alt: true, ..Default::default() } };
        assert!(matches!(de.map.get(&altk('q')), Some(KeyAction::Input(Input::Char('@')))));
        assert!(matches!(de.map.get(&altk('m')), Some(KeyAction::Input(Input::Char('µ')))));

        let m = load(&dir.join("WPM").join("MACROS.WPK")).unwrap();
        assert_eq!(m.macros.len(), 18);
        assert!(m.map.values().any(|a| matches!(a, KeyAction::Macro { .. })));
        load(&dir.join("SHORTCUT.WPK")).unwrap();

        // every keyboard survives read_defs → encode → read_defs
        for name in ["ALTRNAT.WPK", "MACROS.WPK", "DE_DOS.WPK"] {
            let p = dir.join("WPM").join(name);
            let Ok(d) = std::fs::read(&p) else { continue };
            let defs = read_defs(&d).unwrap();
            let again = read_defs(&encode(&defs)).unwrap();
            assert_eq!(defs.len(), again.len(), "{name}");
            for (a, b) in defs.iter().zip(&again) {
                assert_eq!((a.key, &a.words), (b.key, &b.words), "{name}");
            }
        }
    }

    #[test]
    fn encode_roundtrip() {
        let defs = vec![
            KeyDef::new(key(K::F(1)), vec![0x8022], "Help"),
            KeyDef::new(KeyIn { k: K::Char('q'), m: Mods { alt: true, ..Default::default() } }, vec![b'@' as u16], ""),
            KeyDef::new(KeyIn { k: K::Char('k'), m: Mods { ctrl: true, ..Default::default() } }, vec![0xFC0C, b'h' as u16, b'i' as u16], "greeting"),
        ];
        let bytes = encode(&defs);
        let kb = parse(&bytes, "T.WPK").unwrap();
        assert!(matches!(kb.map.get(&key(K::F(1))), Some(KeyAction::Input(Input::Func(Func::Help)))));
        assert_eq!(kb.descriptions.get("F1").map(|s| s.as_str()), Some("Help"));
        let back = read_defs(&bytes).unwrap();
        assert_eq!(back.len(), 3);
        assert!(back.iter().any(|d| d.words == vec![0xFC0C, b'h' as u16, b'i' as u16] && d.desc == "greeting"));
    }

    // --------------------------------------------- keyboards of 6.x

    /// A keyboard file of 6.x as 6.2 writes it: the table of 6.2 with
    /// `changes` (slot offset, word), the macros (number, source), the
    /// texts (number, text) and descriptions (offset, text).
    pub(crate) fn v6_file(changes: &[(usize, u16)], macros: &[(u8, &str)], texts: &[(u8, &str)], descs: &[(usize, &str)]) -> Vec<u8> {
        let mut table = default62();
        for (off, w) in changes {
            table[*off..*off + 2].copy_from_slice(&w.to_le_bytes());
        }
        let u16s = |t: &str| t.encode_utf16().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
        // packets: 1 table, 5 macros, 2 their numbers, 3 texts, 4 descriptions
        let mut packets: Vec<(u8, Vec<u8>)> = vec![(1, table)];
        for (_, src) in macros {
            packets.push((5, crate::mac6::encode(src)));
        }
        let mut p2 = vec![macros.len() as u8];
        for (k, (n, _)) in macros.iter().enumerate() {
            p2.extend_from_slice(&[*n, 6, 0]);
            p2.extend_from_slice(&(k as u16 + 2).to_le_bytes());
            p2.push(0);
        }
        packets.push((2, p2));
        let mut p3 = vec![texts.len() as u8];
        for (n, t) in texts {
            let mut b = u16s(t);
            b.extend_from_slice(&[0, 0]);
            p3.push(*n);
            p3.extend_from_slice(&(b.len() as u16 + 3).to_le_bytes());
            p3.extend(b);
        }
        packets.push((3, p3));
        let mut p4 = Vec::new();
        for (off, t) in descs {
            let b = u16s(t);
            p4.extend_from_slice(&[0, 0]);
            p4.extend_from_slice(&(*off as u16).to_le_bytes());
            p4.push(b.len() as u8);
            let mut r = b;
            r.resize(80, 0);
            p4.extend(r);
        }
        packets.push((4, p4));
        let n = packets.len() + 1;
        let mut off = 16 + 14 * n;
        let mut out = b"\xFFWPC".to_vec();
        out.extend_from_slice(&[0, 0, 0, 0, 1, 3, 2, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&[2, 0]);
        out.extend_from_slice(&(n as u16).to_le_bytes());
        out.extend_from_slice(&[0u8; 10]);
        for (t, p) in &packets {
            out.extend_from_slice(&[0, *t, 1, 0, 0, 0]);
            out.extend_from_slice(&(p.len() as u32).to_le_bytes());
            out.extend_from_slice(&(off as u32).to_le_bytes());
            off += p.len();
        }
        for (_, p) in &packets {
            out.extend_from_slice(p);
        }
        out
    }

    /// Offset in the key table of an extended key's word (by its scan code).
    pub(crate) fn ext_off(scan: u8) -> usize {
        2 + 2 * (scan as usize - 0x0F)
    }

    /// Two places of the table that give one key (keypad and grey cursor
    /// key): the one with an action wins over one without, whichever
    /// comes first; the key is then not listed as lacking.
    #[test]
    fn a_key_with_an_action_wins_over_its_twin_without_one() {
        let lacking = (0xE000u16..=0xEFFF).find(|&v| word_action(v).is_none() && cmd6(v).is_none() && !word6_name(v).starts_with("Command ")).unwrap();
        let es = table_entries(&default62());
        let (a, b) = es.iter().enumerate().find_map(|(i, a)| es[i + 1..].iter().find(|b| slot_key(b.slot).is_some() && slot_key(b.slot) == slot_key(a.slot)).map(|b| (a, b))).expect("two places for one key");
        let key = slot_key(a.slot).unwrap();
        let kb = parse(&v6_file(&[(a.off, lacking), (b.off, 0x0078)], &[], &[], &[]), "TWIN.WPK").unwrap();
        assert!(matches!(kb.map.get(&key), Some(KeyAction::Input(Input::Char('x')))), "{:?}", kb.map.get(&key));
        assert!(!kb.notes.contains_key(&key) && kb.no_action(key).is_none(), "{:?}", kb.notes);
        assert!(kb.unknown.is_empty(), "{:?}", kb.unknown);
        // the other way round: the first has the action, the second is not read
        let kb = parse(&v6_file(&[(a.off, 0x0078), (b.off, lacking)], &[], &[], &[]), "TWIN.WPK").unwrap();
        assert!(matches!(kb.map.get(&key), Some(KeyAction::Input(Input::Char('x')))) && kb.notes.is_empty());
        // alone, the key says so, and Help says the keyboard gives it no action
        let kb = parse(&v6_file(&[(a.off, lacking)], &[], &[], &[]), "TWIN.WPK").unwrap();
        assert!(kb.notes.contains_key(&key) && kb.no_action(key).is_some_and(|m| m.contains("TWIN.WPK") && m.contains("no action")));
    }

    #[test]
    fn a_keyboard_of_6_x_is_read() {
        let altk = KeyIn { k: K::Char('k'), m: Mods { alt: true, ..Default::default() } };
        let d = v6_file(
            &[(ext_off(0x25), 0xFE03), (ext_off(0x43), 0xFF01), (ext_off(0x3F), 0xE1B1), (ext_off(0x10), 0x0078), (ext_off(0x44), 0xEFFE), (ext_off(0x42), 0xE579), (ext_off(0x41), 0xE2A9), (ext_off(0x40), 0xFDF8)],
            &[(3, "Type(\"hello\")")],
            &[(1, "Maria")],
            &[(ext_off(0x25), "Greeting")],
        );
        let kb = parse(&d, "MINE.WPK").unwrap();
        assert!(kb.v6);
        assert!(matches!(kb.map.get(&altk), Some(KeyAction::Macro6 { name, src: Ok(s) }) if name == "Greeting" && s.contains("hello")), "{:?}", kb.map.get(&altk));
        assert!(matches!(kb.map.get(&key(K::F(9))), Some(KeyAction::Macro { body, .. }) if body.len() == 5));
        assert!(matches!(kb.map.get(&key(K::F(5))), Some(KeyAction::Input(Input::Func(Func::Other(crate::keys::K62_TAB_SET))))));
        assert!(matches!(kb.map.get(&KeyIn { k: K::Char('q'), m: Mods { alt: true, ..Default::default() } }), Some(KeyAction::Input(Input::Char('x')))));
        // a command this program does not know: named, and pressed the key says so
        assert_eq!(kb.unknown, vec!["F10 (Command FFE)".to_string()]);
        assert!(kb.notes.get(&key(K::F(10))).is_some_and(|n| n.contains("Command FFE") && n.contains("not available")), "{:?}", kb.notes);
        assert!(kb.notes.get(&key(K::F(6))).is_some_and(|n| n.contains("Alt+2") && n.contains("does nothing")), "{:?}", kb.notes);
        // commands by their number: Go To as our Go To key, Hard Page
        // Break played as a command of a macro; Ctrl-P of 6.2 by its other number
        assert_eq!(command6(0xE2D6), Some(Input::Func(Func::CtrlLetter('P'))));
        assert!(matches!(kb.map.get(&key(K::F(8))), Some(KeyAction::Input(Input::Func(Func::GoTo)))), "{:?}", kb.map.get(&key(K::F(8))));
        assert!(matches!(kb.map.get(&key(K::F(7))), Some(KeyAction::Macro6 { src: Ok(s), .. }) if s == "HardPageBreak"), "{:?}", kb.map.get(&key(K::F(7))));
        // Alt+2 does nothing on the editing screen of 6.2: neither here, and it is no unknown
        assert!(!kb.map.contains_key(&key(K::F(6))));
        // the keys the file leaves alone are not in the map
        assert!(!kb.map.contains_key(&key(K::F(1))) && !kb.map.contains_key(&key(K::Esc)) && kb.map.len() == 6, "{:?}", kb.map.keys().collect::<Vec<_>>());
        // a 6.x keyboard can be edited: its keys as definitions
        let defs = read_defs(&d).unwrap();
        let alt_k = defs.iter().find(|x| x.key == altk).unwrap();
        assert!(matches!(&alt_k.six, Some(Six::Macro(m)) if crate::mac6::source_of(m).contains("hello")) && alt_k.desc == "Greeting");
        assert!(defs.iter().any(|x| x.key == key(K::F(9)) && x.words == "Maria".chars().map(|c| c as u16).collect::<Vec<_>>()));
        assert!(defs.iter().any(|x| x.key == key(K::F(10)) && x.six == Some(Six::Word(0xEFFE))));
        // a file that is no keyboard: a clear error
        assert!(parse(b"\xFFWPC\0\0\0\0\x01\x0A\x02\0\0\0\0\0", "X.WPK").is_err());
    }

    /// A keyboard of 6.x written back: every kind of action survives, the
    /// file is one of 6.x again, keys and macros as they were.
    /// Written back on the file it was read from: slots with no key here,
    /// entries 6.2 leaves empty, a text with a character 5.1 words cannot
    /// hold and packets of other kinds stay; damaged files never panic.
    #[test]
    fn a_keyboard_of_6_x_keeps_what_it_cannot_show() {
        let dflt = default62();
        let all = table_entries(&dflt);
        let hidden = all.iter().find(|e| slot_key(e.slot).is_none() && e.value != 0xFFFF).unwrap().off;
        let empty = all.iter().find(|e| slot_key(e.slot).is_some() && e.value != 0xFFFF && e.value != 0x7FFF && matches!(e.slot, Slot::Ext(_))).unwrap();
        let alt_q = KeyIn { k: K::Char('q'), m: Mods { alt: true, ..Default::default() } };
        let q_off = all.iter().find(|e| slot_key(e.slot) == Some(alt_q)).unwrap().off;
        let base = v6_file(&[(hidden, 0xFF02), (empty.off, 0xFFFF), (q_off, 0xFF01)], &[], &[(1, "\u{1F600}x"), (2, "kept")], &[(hidden, "hidden key")]);
        // and a packet of a kind not written here
        let mut ps: Vec<(u8, Vec<u8>)> = packets6(&base).into_iter().map(|p| (p.1, p.2.to_vec())).collect();
        ps.push((9, vec![1, 2, 3, 4]));
        let n = ps.len() + 1;
        let mut off = 16 + 14 * n;
        let mut base = base[..16].to_vec();
        base.extend_from_slice(&[2, 0]);
        base.extend_from_slice(&(n as u16).to_le_bytes());
        base.extend_from_slice(&[0u8; 10]);
        for (t, p) in &ps {
            base.extend_from_slice(&[0, *t, 1, 0, 0, 0]);
            base.extend_from_slice(&(p.len() as u32).to_le_bytes());
            base.extend_from_slice(&(off as u32).to_le_bytes());
            off += p.len();
        }
        for (_, p) in &ps {
            base.extend_from_slice(p);
        }
        let mut defs = read_defs(&base).unwrap();
        // the text with an emoji stays the file's own word
        assert!(defs.iter().any(|d| d.key == alt_q && d.six == Some(Six::Word(0xFF01))), "{defs:?}");
        defs.push(KeyDef::new(KeyIn { k: K::Char('z'), m: Mods { alt: true, ..Default::default() } }, vec![b'z' as u16], ""));
        let out = encode6_on(Some(&base), &defs).unwrap();
        let parts = parts6(&out).unwrap();
        let val = |off: usize| rd16(parts.table, off).unwrap();
        assert_eq!(val(empty.off), 0xFFFF);
        assert_eq!(parts.texts.get(&((val(hidden) & 0xFF) as u8)).map(String::as_str), Some("kept"));
        assert_eq!(parts.texts.get(&((val(q_off) & 0xFF) as u8)).map(String::as_str), Some("\u{1F600}x"));
        assert_eq!(parts.descs.get(&hidden).map(String::as_str), Some("hidden key"));
        assert!(packets6(&out).iter().any(|p| p.1 == 9 && p.2 == [1, 2, 3, 4]));
        let kb = parse(&out, "T.WPK").unwrap();
        assert!(matches!(kb.map.get(&KeyIn { k: K::Char('z'), m: Mods { alt: true, ..Default::default() } }), Some(KeyAction::Input(Input::Char('z')))));
        // a key reset to 6.2's action is no longer redefined
        let fewer: Vec<KeyDef> = defs.iter().filter(|d| d.key != alt_q).cloned().collect();
        let out = encode6_on(Some(&base), &fewer).unwrap();
        assert!(!read_defs(&out).unwrap().iter().any(|d| d.key == alt_q));
        // a text that would lose a character is refused
        let bad = vec![KeyDef::new(alt_q, vec![0x0CFF], "")];
        if crate::wpm::word_char(0x0CFF).is_none() {
            assert!(encode6(&bad).unwrap_err().contains("Alt-Q"));
        }
        // damaged files: an error or a keyboard, never a panic
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        for cut in (0..out.len()).step_by(7) {
            let _ = parse(&out[..cut], "T.WPK");
            let _ = read_defs(&out[..cut]);
        }
        for _ in 0..2000 {
            let mut d = out.clone();
            for _ in 0..4 {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let i = (seed as usize) % d.len();
                d[i] = (seed >> 32) as u8;
            }
            let _ = parse(&d, "T.WPK");
            let _ = read_defs(&d).map(|defs| encode6_on(Some(&d), &defs));
        }
    }

    #[test]
    fn a_keyboard_of_6_x_is_written_back() {
        let alt = |c| KeyIn { k: K::Char(c), m: Mods { alt: true, ..Default::default() } };
        let ctrl = |c| KeyIn { k: K::Char(c), m: Mods { ctrl: true, ..Default::default() } };
        let mac = crate::mac6::encode("Type(\"hello\")");
        let defs = vec![
            KeyDef::new(alt('q'), vec![b'x' as u16], "types x"),
            KeyDef::new(key(K::F(9)), "Maria".chars().map(|c| c as u16).collect(), "a name"),
            KeyDef { six: Some(Six::Macro(mac.clone())), ..KeyDef::new(alt('k'), vec![], "Greeting") },
            KeyDef { six: Some(Six::Word(0xE579)), ..KeyDef::new(ctrl('g'), vec![], "") },
            KeyDef::new(alt('b'), vec![0xFE41], ""),
            KeyDef::new(key(K::F(5)), vec![0x8031], "Center"),
        ];
        let bytes = encode6(&defs).unwrap();
        assert!(is_v6(&bytes));
        let back = read_defs(&bytes).unwrap();
        assert_eq!(back.len(), defs.len());
        for d in &defs {
            let b = back.iter().find(|b| b.key == d.key).unwrap_or_else(|| panic!("{:?}", d.key));
            assert_eq!((&b.words, &b.six, &b.desc), (&d.words, &d.six, &d.desc), "{}", key_label(&d.key));
        }
        let kb = parse(&bytes, "T.WPK").unwrap();
        assert!(kb.v6 && kb.unknown.is_empty(), "{:?}", kb.unknown);
        assert!(matches!(kb.map.get(&alt('k')), Some(KeyAction::Macro6 { src: Ok(s), .. }) if s.contains("hello")));
        assert!(matches!(kb.map.get(&alt('b')), Some(KeyAction::Input(Input::Func(Func::AltLetter('A'))))));
        assert!(matches!(kb.map.get(&key(K::F(5))), Some(KeyAction::Input(Input::Func(Func::Center)))));
        assert!(matches!(kb.map.get(&ctrl('g')), Some(KeyAction::Input(Input::Func(Func::GoTo)))));
        // 6.2 lists the keys of the description packet only: each key, also
        // one without a description
        assert_eq!(parts6(&bytes).unwrap().descs.len(), defs.len());
        // (a Ctrl-letter's record with the scan code of its key: Ctrl+G)
        assert_eq!((ascii_scan(7), ascii_scan(1), ascii_scan(26)), (0x22, 0x1E, 0x2C));
        // keys with commands among the characters become a macro of 6.x
        let mixed = vec![KeyDef::new(alt('w'), vec![b'a' as u16, 0x8031, b'b' as u16], "")];
        let kb = parse(&encode6(&mixed).unwrap(), "T.WPK").unwrap();
        assert!(matches!(kb.map.get(&alt('w')), Some(KeyAction::Macro6 { src: Ok(s), .. }) if s.contains("Type(\"a\")") && s.contains("Center")), "{:?}", kb.map.get(&alt('w')));
        // a key whose action has no command of 6.x: refused, named
        let bad = vec![KeyDef::new(alt('w'), vec![0xFC0C, b'a' as u16], "")];
        assert!(encode6(&bad).unwrap_err().contains("Alt-W"));
    }

    /// The keyboards that come with 6.2 (read only, when they are there).
    #[test]
    fn the_keyboards_of_6_2_are_read() {
        let dir = ["/mnt/i/Claude Space/wp62/COREL/WP62/MACROS", "I:\\Claude Space\\wp62\\COREL\\WP62\\MACROS", "test-out/wp62/run5/c/WP62/MACROS"].iter().map(PathBuf::from).find(|p| p.is_dir());
        let Some(dir) = dir else { return };
        for (file, macros) in [("MACROS.WPK", 9), ("MACRO_ED.WPK", 12), ("CUAWPW52.WPK", 60), ("EQUATION.WPK", 0)] {
            let kb = load(&dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            let m6: Vec<_> = kb.map.values().filter_map(|a| if let KeyAction::Macro6 { src, .. } = a { Some(src) } else { None }).collect();
            println!("{file}: {} keys, {} macros ({} with source), not known: {:?}", kb.map.len(), m6.len(), m6.iter().filter(|s| s.is_ok()).count(), kb.unknown);
            assert!(kb.v6 && m6.len() >= macros, "{file}: {}", m6.len());
            // written back unchanged on itself: the same table, the same keys
            let d = std::fs::read(dir.join(file)).unwrap();
            let defs = read_defs(&d).unwrap();
            let out = encode6_on(Some(&d), &defs).unwrap();
            // (the macros and texts numbered anew)
            let words = |t: &[u8]| table_entries(t).into_iter().map(|e| if (0xFE01..0xFFFF).contains(&e.value) { e.value & 0xFF00 } else { e.value }).collect::<Vec<_>>();
            assert_eq!(words(parts6(&out).unwrap().table), words(parts6(&d).unwrap().table), "{file}");
            assert_eq!(read_defs(&out).unwrap(), defs, "{file}");
        }
        // MACROS.WPK: Alt-B plays a macro of the file, Ctrl-K too
        let kb = load(&dir.join("MACROS.WPK")).unwrap();
        let alt_b = KeyIn { k: K::Char('b'), m: Mods { alt: true, ..Default::default() } };
        assert!(matches!(kb.map.get(&alt_b), Some(KeyAction::Macro6 { src: Ok(_), .. })), "{:?}", kb.map.get(&alt_b));
        // EQUATION.WPK: Alt-A types alpha, keys type the words of the equation editor
        let kb = load(&dir.join("EQUATION.WPK")).unwrap();
        let alt_a = KeyIn { k: K::Char('a'), m: Mods { alt: true, ..Default::default() } };
        assert!(matches!(kb.map.get(&alt_a), Some(KeyAction::Input(Input::Char('α')))), "{:?}", kb.map.get(&alt_a));
    }
}
