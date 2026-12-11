//! Keyboard model.
//!
//! Physical keystrokes (`KeyIn`) are translated through the active keyboard
//! layout into WordPerfect functions (`Func`) or characters.  Macros play
//! back the same `Input` values, so everything in the program is driven by
//! one input stream — exactly how WP 5.1 macros work (they replay keys).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum K {
    Char(char),
    F(u8),
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PgUp,
    PgDn,
    Ins,
    Del,
    Backspace,
    Enter,
    Tab,
    Esc,
    /// Grey + / - on the numeric keypad (Screen Down / Screen Up).
    PadPlus,
    PadMinus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyIn {
    pub k: K,
    pub m: Mods,
}

/// Shift + a cursor key: these nine codes (Left, Right, Up, Down, Word
/// Left, Word Right, End, PgUp, PgDn) block while moving.
pub const SEL_KEYS: u16 = 0xC110;

/// Keys of the 6.2 interface that have no function of 5.1: F3 Switch To
/// (the list of documents; with the original keyboard F3 stays Help) and
/// Ctrl-F5 Outline (the Outline box; 5.1 has Text In/Out there).
pub const K62_SWITCH_TO: u16 = 0xC180;
pub const K62_OUTLINE: u16 = 0xC181;
/// Ctrl-Del and Ctrl-Ins of the 6.2 interface: Cut and Paste, Copy and
/// Paste with Block on (`move62::handle_key`).
pub const K62_CUT_PASTE: u16 = 0xC182;
pub const K62_COPY_PASTE: u16 = 0xC183;

/// The other new keys of 6.2 keep the words 5.1 has for them in a macro:
/// Ctrl-F11 Tab Set, Alt-F11 Table Edit, Shift-F12 Bookmark, Ctrl-F12
/// Save, Alt-F12 Envelope (Shift-F11, WP Characters, is Compose).
pub const K62_TAB_SET: u16 = 0x804E;
pub const K62_TABLE_EDIT: u16 = 0x8042;
pub const K62_BOOKMARK: u16 = 0x8037;
pub const K62_SAVE: u16 = 0x804F;
pub const K62_ENVELOPE: u16 = 0x8043;

/// The function keys that differ in the 6.2 interface (a loaded keyboard
/// layout still decides first).  F1, F3 and Esc follow the keyboard
/// setting: `alternate_map`.
fn map62(k: KeyIn) -> Option<Input> {
    let m = k.m;
    match k.k {
        K::Del if m.ctrl && !m.shift && !m.alt => return Some(Input::Func(Func::Other(K62_CUT_PASTE))),
        K::Ins if m.ctrl && !m.shift && !m.alt => return Some(Input::Func(Func::Other(K62_COPY_PASTE))),
        _ => {}
    }
    let K::F(n) = k.k else { return None };
    let f = |x: Func| Some(Input::Func(x));
    match (n, m.shift, m.ctrl, m.alt) {
        (5, false, true, false) => f(Func::Other(K62_OUTLINE)),
        (11, true, false, false) => f(Func::Compose),
        (11, false, true, false) => f(Func::Other(K62_TAB_SET)),
        (11, false, false, true) => f(Func::Other(K62_TABLE_EDIT)),
        (12, true, false, false) => f(Func::Other(K62_BOOKMARK)),
        (12, false, true, false) => f(Func::Other(K62_SAVE)),
        (12, false, false, true) => f(Func::Other(K62_ENVELOPE)),
        _ => None,
    }
}

/// The name of a key word of the 6.2 interface (`{Tab Set}` …), for the
/// help and the macro editor.
pub fn name62(code: u16) -> Option<&'static str> {
    Some(match code {
        K62_SWITCH_TO => "Switch To",
        K62_OUTLINE => "Outline",
        K62_TAB_SET => "Tab Set",
        K62_TABLE_EDIT => "Table Edit",
        K62_BOOKMARK => "Bookmark",
        K62_SAVE => "Save",
        K62_ENVELOPE => "Envelope",
        _ => return None,
    })
}

/// Every WordPerfect 5.1 editing function.  Names follow the WP 5.1
/// macro editor (`{Bold}`, `{Exit}` …).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
    // --- cursor / editing keys
    Left,
    Right,
    Up,
    Down,
    WordLeft,
    WordRight,
    Home,
    End,
    PgUp,
    PgDn,
    ScreenUp,
    ScreenDown,
    GoTo,
    Enter,
    Tab,
    MarRel,
    Backspace,
    Del,
    DelWord,
    DelEol,
    DelEop,
    Typeover,
    Esc,
    HardPage,
    HardSpace,
    SoftHyphen,
    Compose,
    ParaUp,
    ParaDown,
    // --- function keys (WP 5.1 template)
    Cancel,       // F1
    SearchFwd,    // F2
    Help,         // F3
    Indent,       // F4
    List,         // F5
    Bold,         // F6
    Exit,         // F7
    Underline,    // F8
    EndField,     // F9
    Save,         // F10
    RevealCodes,  // F11 / Alt-F3
    Block,        // F12 / Alt-F4
    Setup,        // Shift-F1
    SearchBack,   // Shift-F2
    Switch,       // Shift-F3
    DblIndent,    // Shift-F4
    DateOutline,  // Shift-F5
    Center,       // Shift-F6
    Print,        // Shift-F7
    Format,       // Shift-F8
    MergeCodes,   // Shift-F9
    Retrieve,     // Shift-F10
    Thesaurus,    // Alt-F1
    Replace,      // Alt-F2
    MarkText,     // Alt-F5
    FlushRight,   // Alt-F6
    ColumnsTable, // Alt-F7
    Style,        // Alt-F8
    Graphics,     // Alt-F9
    Macro,        // Alt-F10
    Shell,        // Ctrl-F1
    Spell,        // Ctrl-F2
    Screen,       // Ctrl-F3
    Move,         // Ctrl-F4
    TextInOut,    // Ctrl-F5
    TabAlign,     // Ctrl-F6
    Footnote,     // Ctrl-F7
    Font,         // Ctrl-F8
    MergeSort,    // Ctrl-F9
    MacroDefine,  // Ctrl-F10
    /// Alt-letter macro (runs ALTx.WPM).
    AltLetter(char),
    /// Ctrl-letter that has no built-in meaning (may be remapped by WPK).
    CtrlLetter(char),
    /// Window close button — behaves like Exit, then confirms.
    CloseWindow,
    /// Alt-= : the pull-down menu bar.
    MenuBar,
    /// Ctrl-PgUp: macro commands (Pause/Display/Assign/Comment).
    MacroCommands,
    /// Alt-arrows: move by item (table cell / column), Alt-Home prefix.
    ItemLeft,
    ItemRight,
    ItemUp,
    ItemDown,
    AltHome,
    /// The {Keyboard} key: Setup: Keyboard Layout.
    Keyboard,
    /// A WP key code (0x80xx macro key) that has no dedicated variant yet.
    Other(u16),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    Char(char),
    Func(Func),
}

/// The original WP 5.1 keyboard (no .WPK loaded); in the 6.2 interface
/// the function keys of 6.2.
pub fn default_map(k: KeyIn) -> Option<Input> {
    use Func::*;
    if crate::dlg::on() {
        if let Some(i) = map62(k) {
            return Some(i);
        }
    }
    let m = k.m;
    let f = |x: Func| Some(Input::Func(x));
    match k.k {
        K::F(n) => {
            let r = match (n, m.shift, m.ctrl, m.alt) {
                (1, false, false, false) => Cancel,
                (2, false, false, false) => SearchFwd,
                (3, false, false, false) => Help,
                (4, false, false, false) => Indent,
                (5, false, false, false) => List,
                (6, false, false, false) => Bold,
                (7, false, false, false) => Exit,
                (8, false, false, false) => Underline,
                (9, false, false, false) => EndField,
                (10, false, false, false) => Save,
                (11, false, false, false) => RevealCodes,
                (12, false, false, false) => Block,
                (1, true, false, false) => Setup,
                (2, true, false, false) => SearchBack,
                (3, true, false, false) => Switch,
                (4, true, false, false) => DblIndent,
                (5, true, false, false) => DateOutline,
                (6, true, false, false) => Center,
                (7, true, false, false) => Print,
                (8, true, false, false) => Format,
                (9, true, false, false) => MergeCodes,
                (10, true, false, false) => Retrieve,
                (1, false, false, true) => Thesaurus,
                (2, false, false, true) => Replace,
                (3, false, false, true) => RevealCodes,
                (4, false, false, true) => Block,
                (5, false, false, true) => MarkText,
                (6, false, false, true) => FlushRight,
                (7, false, false, true) => ColumnsTable,
                (8, false, false, true) => Style,
                (9, false, false, true) => Graphics,
                (10, false, false, true) => Macro,
                (1, false, true, false) => Shell,
                (2, false, true, false) => Spell,
                (3, false, true, false) => Screen,
                (4, false, true, false) => Move,
                (5, false, true, false) => TextInOut,
                (6, false, true, false) => TabAlign,
                (7, false, true, false) => Footnote,
                (8, false, true, false) => Font,
                (9, false, true, false) => MergeSort,
                (10, false, true, false) => MacroDefine,
                // Enhanced keyboard extras
                (11, true, false, false) | (11, false, false, true) => RevealCodes,
                (12, true, false, false) | (12, false, false, true) => Block,
                _ => return None,
            };
            f(r)
        }
        K::Left if m.alt && !m.ctrl => f(ItemLeft),
        K::Right if m.alt && !m.ctrl => f(ItemRight),
        K::Up if m.alt && !m.ctrl => f(ItemUp),
        K::Down if m.alt && !m.ctrl => f(ItemDown),
        K::Home if m.alt && !m.ctrl => f(AltHome),
        // Shift with a cursor key blocks text (as the last 6.2 does; free in 5.1)
        K::Left if m.shift && m.ctrl && !m.alt => f(Other(SEL_KEYS + 4)),
        K::Right if m.shift && m.ctrl && !m.alt => f(Other(SEL_KEYS + 5)),
        K::Left if m.shift && !m.alt => f(Other(SEL_KEYS)),
        K::Right if m.shift && !m.alt => f(Other(SEL_KEYS + 1)),
        K::Up if m.shift && !m.ctrl && !m.alt => f(Other(SEL_KEYS + 2)),
        K::Down if m.shift && !m.ctrl && !m.alt => f(Other(SEL_KEYS + 3)),
        K::End if m.shift && !m.ctrl && !m.alt => f(Other(SEL_KEYS + 6)),
        K::PgUp if m.shift && !m.ctrl && !m.alt => f(Other(SEL_KEYS + 7)),
        K::PgDn if m.shift && !m.ctrl && !m.alt => f(Other(SEL_KEYS + 8)),
        K::PgUp if m.ctrl => f(MacroCommands),
        K::Left if m.ctrl => f(WordLeft),
        K::Right if m.ctrl => f(WordRight),
        K::Up if m.ctrl => f(ParaUp),
        K::Down if m.ctrl => f(ParaDown),
        K::Left => f(Left),
        K::Right => f(Right),
        K::Up => f(Up),
        K::Down => f(Down),
        K::Home if m.ctrl => f(GoTo),
        K::Home => f(Home),
        K::End if m.ctrl => f(DelEol),
        K::End => f(End),
        K::PgUp => f(PgUp),
        K::PgDn if m.ctrl => f(DelEop),
        K::PgDn => f(PgDn),
        // CUA clipboard keys (free in WP 5.1)
        K::Ins if m.shift && !m.ctrl => f(Other(crate::clipboard::CLIP_PASTE)),
        K::Ins if m.ctrl && !m.shift => f(Other(crate::clipboard::CLIP_COPY)),
        K::Del if m.shift && !m.ctrl => f(Other(crate::clipboard::CLIP_CUT)),
        K::Ins => f(Typeover),
        K::Del => f(Del),
        K::Backspace if m.ctrl => f(DelWord),
        K::Backspace => f(Backspace),
        K::Enter if m.ctrl => f(HardPage),
        K::Enter => f(Enter),
        K::Tab if m.shift => f(MarRel),
        K::Tab => f(Tab),
        K::Esc => f(Esc),
        K::PadPlus => f(ScreenDown),
        K::PadMinus => f(ScreenUp),
        K::Char('=') if m.alt && !m.ctrl => f(MenuBar),
        K::Char(c) if m.alt && !m.ctrl => {
            let c = c.to_ascii_uppercase();
            if c.is_ascii_alphabetic() { f(AltLetter(c)) } else { None }
        }
        K::Char(c) if m.ctrl && !m.alt => match c.to_ascii_lowercase() {
            // (the Ctrl-letter keys of 6.2, Setup, Work Like: Ctrl-V is Paste)
            'v' if crate::compat::is62("shortcuts") => f(CtrlLetter('V')),
            'v' | '2' => f(Compose),
            '-' => f(SoftHyphen),
            '\\' | ']' => f(CtrlLetter(c)),
            c if c.is_ascii_alphabetic() => f(CtrlLetter(c.to_ascii_uppercase())),
            _ => None,
        },
        // AltGr on European keyboards arrives as Ctrl+Alt+char: plain text.
        K::Char(c) => Some(Input::Char(c)),
    }
}

impl Func {
    /// Name as shown in the WP 5.1 macro editor, e.g. `{Bold}`.
    pub fn macro_name(self) -> String {
        use Func::*;
        let s = match self {
            Left => "Left",
            Right => "Right",
            Up => "Up",
            Down => "Down",
            WordLeft => "Word Left",
            WordRight => "Word Right",
            Home => "Home",
            End => "End",
            PgUp => "Page Up",
            PgDn => "Page Down",
            ScreenUp => "Screen Up",
            ScreenDown => "Screen Down",
            GoTo => "Goto",
            Enter => "Enter",
            Tab => "Tab",
            MarRel => "Left Mar Rel",
            Backspace => "Backspace",
            Del => "Del",
            DelWord => "Del Word",
            DelEol => "Del to EOL",
            DelEop => "Del to EOP",
            Typeover => "Typeover",
            Esc => "Esc",
            HardPage => "HPg",
            HardSpace => "Hard Space",
            SoftHyphen => "Soft Hyphen",
            Compose => "Compose",
            ParaUp => "Para Up",
            ParaDown => "Para Down",
            Cancel => "Cancel",
            SearchFwd => "Search",
            Help => "Help",
            Indent => "Indent",
            List => "List",
            Bold => "Bold",
            Exit => "Exit",
            Underline => "Underline",
            EndField => "End Field",
            Save => "Save",
            RevealCodes => "Reveal Codes",
            Block => "Block",
            Setup => "Setup",
            SearchBack => "Search Left",
            Switch => "Switch",
            DblIndent => "L/R Indent",
            DateOutline => "Date/Outline",
            Center => "Center",
            Print => "Print",
            Format => "Format",
            MergeCodes => "Merge Codes",
            Retrieve => "Retrieve",
            Thesaurus => "Thesaurus",
            Replace => "Replace",
            MarkText => "Mark Text",
            FlushRight => "Flush Right",
            ColumnsTable => "Columns/Table",
            Style => "Style",
            Graphics => "Graphics",
            Macro => "Macro",
            Shell => "Shell",
            Spell => "Spell",
            Screen => "Screen",
            Move => "Move",
            TextInOut => "Text In/Out",
            TabAlign => "Tab Align",
            Footnote => "Footnote",
            Font => "Font",
            MergeSort => "Merge/Sort",
            MacroDefine => "Macro Define",
            AltLetter(c) => return format!("{{Alt{c}}}"),
            CtrlLetter(c) => return format!("{{^{c}}}"),
            CloseWindow => "Exit",
            MenuBar => "Menu Bar",
            MacroCommands => "Macro Commands",
            ItemLeft => "Item Left",
            ItemRight => "Item Right",
            ItemUp => "Item Up",
            ItemDown => "Item Down",
            AltHome => "Alt Home",
            Keyboard => "Keyboard",
            Other(c) if crate::dlg::on() && name62(c).is_some() => name62(c).unwrap_or_default(),
            Other(c) => return format!("{{KEY {c:#06x}}}"),
        };
        format!("{{{s}}}")
    }
}

/// Her keyboard: ALTRNAT.WPK — F1 Help, Esc Cancel, F3 Repeat (Esc).
/// In the 6.2 interface the keyboard of 6.2: F3 is Switch To there
/// (Repeat is Ctrl-R).
pub fn alternate_map(k: KeyIn) -> Option<Input> {
    let plain = !k.m.shift && !k.m.ctrl && !k.m.alt;
    match k.k {
        K::F(1) if plain => Some(Input::Func(Func::Help)),
        K::Esc if plain => Some(Input::Func(Func::Cancel)),
        K::F(3) if plain && crate::dlg::on() => Some(Input::Func(Func::Other(K62_SWITCH_TO))),
        K::F(3) if plain => Some(Input::Func(Func::Esc)),
        _ => default_map(k),
    }
}
