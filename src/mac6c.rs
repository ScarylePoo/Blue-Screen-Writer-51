//! Product commands and system variables of the 6.x macro language: the
//! registry, the keys, and the basic groups (typing, cursor, deleting,
//! block, attributes, font).  The other groups are the `mac6c_*.rs`
//! modules; every one gives a table of `(name, handler)`.
//!
//! A handler does its work through the program's own functions (insert
//! the code, move the cursor, set the setting), never through menus, so a
//! macro does the same in either interface.  A command of the language
//! that has no handler ends the macro with "Macro command X is not
//! available" (or goes to the macro's ONERROR).

use crate::doc::{Attr, Code, El, FontSpec};
use crate::editor::Editor;
use crate::keys::{Func, Input};
use crate::mac6::Val;
use crate::mac6_vm::{Args, H, R, SV, Stop, err, ok};
use crate::ui::{ScreenKind, Wp};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

// ---------------------------------------------------------------- registry

/// (The first table that names a command wins: the groups before the basics here.)
fn tables() -> [&'static [(&'static str, H)]; 9] {
    [crate::mac6c_layout::CMDS, crate::mac6c_table::CMDS, crate::mac6c_files::CMDS, crate::mac6c_mark::CMDS, crate::mac6c_gfx::CMDS, crate::mac6c_dlg::CMDS, crate::mac6c_gfx2::CMDS, crate::mac6c_more::CMDS, CMDS]
}

fn var_tables() -> [&'static [(&'static str, SV)]; 3] {
    [crate::mac6c_gfx::VARS, crate::mac6c_vars::VARS, VARS]
}

fn map() -> &'static HashMap<String, H> {
    static MAP: OnceLock<HashMap<String, H>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for t in tables() {
            for (n, h) in t.iter() {
                m.entry(n.to_lowercase()).or_insert(*h);
            }
        }
        for n in NOOPS {
            m.entry(n.to_lowercase()).or_insert(nothing as H);
        }
        // the abbreviations of the language name the same handlers
        for c in crate::mac6_table::CMDS {
            if let (false, Some(h)) = (c.abbr.is_empty(), m.get(&c.name.to_lowercase()).copied()) {
                m.entry(c.abbr.to_lowercase()).or_insert(h);
            }
        }
        // names 6.2 knows besides those of its manual, for the same thing
        for (other, n) in [("selectrectangle", "blockrectangle"), ("selecttabularcolumn", "blocktabularcolumn"), ("selectdelete", "blockdelete"), ("templateselectiondlg", "templateselectiondialog"), ("tableft", "tablft")] {
            if let Some(h) = m.get(n).copied() {
                m.entry(other.to_string()).or_insert(h);
            }
        }
        m
    })
}

/// The handler of a product command (name or abbreviation, lower case).
pub fn lookup(name: &str) -> Option<H> {
    map().get(name).copied()
}

pub fn has(name: &str) -> bool {
    map().contains_key(&name.to_lowercase())
}

/// A system variable's function (name without `?`, lower case).
pub fn sysvar(name: &str) -> Option<SV> {
    static MAP: OnceLock<HashMap<String, SV>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for t in var_tables() {
            for (n, f) in t.iter() {
                m.entry(n.to_lowercase()).or_insert(*f);
            }
        }
        m
    })
    .get(name)
    .copied()
}

/// Accepted with nothing to do.
pub fn nothing(_: &mut Wp, _: &crate::mac6_vm::Args) -> R {
    ok()
}

/// The commands accepted with nothing to do: what they set has no meaning
/// here, or this program works in one way only, the way they ask for.  The
/// rule: a command is here only if the rest of a macro behaves the same
/// without it.  A command that opens a box or a menu (keys or `Type` after
/// it would land in the document), that changes the document's codes,
/// that makes or sends something (a fax, a file) or that changes how later
/// commands work in a way this program cannot follow is not here: it stops
/// the macro with "not available".  Commands accepted for one value only
/// (`UndoAllow(Yes!)`, `ClipboardSetNumber(0)`, `WP51CursorMovement(On!)`
/// ...) have handlers of their own (`mac6c_files`).
const NOOPS: &[&str] = &[
    // ---- the DOS machine and DOS printer drivers, which Windows, macOS and Linux look after
    // themselves: mouse driver and port, text screen driver, CGA, key repeat rate, printer ports
    // (not printing to a file: PrinterPortFilename stops), cartridges and soft fonts, automatic
    // font changes and screen fonts of a .PRS file, sheet feeders and output bins, network print queues
    "MouseAccelerationFactor", "MouseAutoselect", "MouseDoubleClick", "MouseInitialize", "MouseLeftHanded", "MousePort",
    "MouseSelect", "MouseUnselect", "TextScreenAutoselect", "TextScreenSelect", "CGAFastText", "CursorSpeed",
    "PrinterPortCOM", "PrinterPortLPT", "PrinterPortHardware", "PrinterPortNetworkQueue",
    "PrinterControlNetworkQueue", "PrinterInitialize", "PrinterSheetFeeder", "PrinterFontDirectory", "PrinterOtherDirectory",
    "PrinterColorConfigured", "PrinterVectorConfigured", "PrintPCL4PointSize", "PrintNetworkBanner", "PrintNetworkBannerSetup",
    "PrintNetworkForm", "PrintNetworkFormSetup", "OutputOption", "OutputOptionsOffsetJogger", "CartridgesAndFontsBegin",
    "CartridgesAndFontsEnd", "CartridgesAndFontsMarkFont", "CartridgesAndFontsQuantity", "AFCEditBegin", "AFCEditEnd",
    "AFCEditFont", "ScreenMatchBegin", "ScreenMatchEnd", "ScreenMatchTable", "LocationOfPrinterFiles",
    "LocationOfSharedPrinterFiles", "LocationOfDRSFile", "LocationOfGraphicsFontsFiles",
    // printer drivers (.PRS files) and the print queue of DOS, colour printing of the driver
    "PrinterAdd", "PrinterCopy", "PrinterDelete", "PrinterDescription", "PrinterSelectPrs", "PrinterUpdate",
    "PrinterControlRush", "PrinterControlRushImmediate", "PrinterPause", "PrintInkColor", "PrintInkColorSetup",
    // the fonts are those of the system (no font types to switch on, no automatic font changes
    // to generate, no font mapping tables); the QuickList is read from its file each time
    "GraphicsFontsActivate", "GraphicsFontsUpdate", "FontMatchBegin", "FontMatchTable", "FontMatchEnd", "QuickListUpdate",
    // ---- ways of working this program has in one way only, whatever these settings say and
    // without a difference a macro could see: a save is always complete, a document is always
    // formatted for the printer in use, the file list reads the folders directly (no speed-up
    // file), the table ruler and the Create Table box need no brackets
    "FastSave", "FormatForDefaultPrinter", "FileManagerUseSpeedupFile", "TableGoToEdit", "TableAdjustBegin", "TableAdjustEnd",
    // ---- the sound card and the playing of sound clips (not those that open a box or change
    // the clips of the document: they stop the macro)
    "SoundClipPlay", "SoundFilePlay", "SoundRecordingQuality", "SoundSelect", "SoundSetInterrupt", "SoundSetIOAddress",
    "SoundSetMasterVolume", "SoundSetSynthesizerPort", "SoundStopPlay", "SoundUnselect",
    // graphics screen drivers, their colours, the ruler and button bar, display details, Print Preview's own display
    "GraphicsScreenAutoselect", "GraphicsScreenSelect", "GraphicsColorsAssign", "GraphicsColorsCopy",
    "GraphicsColorsCreate", "GraphicsColorsDelete", "GraphicsColorsSelect", "ColorSchemeAssign", "DisplayGraphics",
    "ButtonBarStyle", "RulerNewTabType", "QuickTableLines", "RevealCodesDisplayDetail",
    "PreviewGraphicsInBlackWhite", "PreviewTextInBlackWhite", "PrintPreviewInvert",
    // defaults of Setup this program keeps in the document only, choices of what a list shows,
    // the one set of personal information; the data file whose field names 6.x lists when a
    // FIELD code is typed into a form (this program lists none; a merge names its data file itself)
    "BaselinePlacementSetup", "RedlineMethodSetup", "RedlineCharacterSetup", "ToAUnderlining", "ToACombinePageNumbers",
    "LabelsDisplay", "EnvelopeBarcodePosition", "SpreadsheetShowLinkCode", "SpreadsheetUpdateOnRetrieve",
    "MergeDataFile", "PersonalInfoSelect", "DocSummaryFieldOrder",
    // locations of files the program does not keep apart
    "LocationOfGraphicsFiles", "LocationOfSharedGraphicsFiles", "LocationOfSharedMacroKbdFiles", "LocationOfSharedSprFiles",
    "LocationOfSharedStyleFiles", "LocationOfSharedTemplateFiles", "LocationOfSprFiles", "LocationOfSupWritingTools",
    "LocationOfWritingTools",
];

/// Is this product command (or its abbreviation) accepted with nothing to do?
pub fn is_noop(name: &str) -> bool {
    let n = crate::mac6::cmd_index(name).map_or(name, |k| crate::mac6_table::CMDS[k].name);
    NOOPS.iter().any(|x| x.eq_ignore_ascii_case(n)) && !tables().iter().any(|t| t.iter().any(|(x, _)| x.eq_ignore_ascii_case(n)))
}

/// The product commands in three groups: (carried out, accepted with
/// nothing to do, stopping the macro with "not available").
pub fn coverage_groups() -> (usize, usize, usize) {
    let (mut done, mut noop, mut stop) = (0, 0, 0);
    for c in crate::mac6_table::CMDS.iter().filter(|c| c.name.chars().any(|ch| ch.is_lowercase())) {
        if is_noop(c.name) {
            noop += 1;
        } else if has(c.name) || c.name == "Error" {
            done += 1;
        } else {
            stop += 1;
        }
    }
    (done, noop, stop)
}

/// Coverage: (commands of the language, of them product commands, product
/// commands with a handler, system variables, of them available).
pub fn coverage() -> (usize, usize, usize, usize, usize) {
    let all = crate::mac6_table::CMDS;
    let product: Vec<_> = all.iter().filter(|c| c.name.chars().any(|ch| ch.is_lowercase())).collect();
    // (Error is ERROR, which the interpreter carries out itself)
    let done = product.iter().filter(|c| has(c.name) || c.name == "Error").count();
    let vars = crate::mac6_table::SYSVARS;
    let vdone = vars.iter().filter(|v| sysvar(&v.to_lowercase()).is_some() || crate::mac6_vm::VM_SYSVARS.contains(&v.to_lowercase().as_str())).count();
    (all.len(), product.len(), done, vars.len(), vdone)
}

// -------------------------------------------------------------------- keys

/// The key commands: name, what the key does here, its number for CHAR / LOOK.
const KEYS: &[(&str, Func, i64)] = &[
    ("HomeKey", Func::Home, -8184),
    ("TabKey", Func::Tab, -8183),
    ("EnterKey", Func::Enter, -8182),
    ("UpArrow", Func::Up, -8169),
    ("RightArrow", Func::Right, -8168),
    ("LeftArrow", Func::Left, -8167),
    ("DownArrow", Func::Down, -8166),
    ("CancelKey", Func::Cancel, -8158),
    ("RepeatKey", Func::Esc, -8160),
    ("ListKey", Func::List, -8156),
    ("BoldKey", Func::Bold, -8155),
    ("UnderlineKey", Func::Underline, -8153),
    ("EndFieldKey", Func::EndField, -8152),
    ("RevealCodesKey", Func::RevealCodes, -8134),
    ("BlockKey", Func::Block, -8133),
    ("SetupKey", Func::Setup, -8148),
    ("SwitchKey", Func::Switch, -8146),
    ("RewriteKey", Func::Screen, -8122),
    ("GoToKey", Func::GoTo, -8104),
    ("TypeoverKey", Func::Typeover, -8099),
    ("ShiftTabKey", Func::MarRel, -8098),
    ("HardPageBreakKey", Func::HardPage, -8097),
    ("ItemLeft", Func::ItemLeft, -8091),
    ("ItemRight", Func::ItemRight, -8090),
    ("ItemUp", Func::ItemUp, -8089),
    ("ItemDown", Func::ItemDown, -8088),
    ("AltHome", Func::AltHome, -8087),
    ("PageUp", Func::PgUp, -8103),
    ("PageDown", Func::PgDn, -8102),
    // keys named by the command they stand for (PAUSEKEY, PAUSECOMMAND)
    ("HardReturn", Func::Enter, -8182),
    ("Tab", Func::Tab, -8183),
    ("EndField", Func::EndField, -8152),
    ("ExitDlg", Func::Exit, -8154),
    ("Indent", Func::Indent, -8157),
    ("Center", Func::Center, -8143),
    ("FlushRight", Func::FlushRight, -8131),
    ("PosLineEnd", Func::End, -8107),
    ("DeleteCharPrevious", Func::Backspace, -8112),
    ("DeleteCharNext", Func::Del, -8111),
    ("PosWordNext", Func::WordRight, -8109),
    ("PosWordPrevious", Func::WordLeft, -8108),
    ("PosScreenDown", Func::ScreenDown, -8101),
    ("PosScreenUp", Func::ScreenUp, -8100),
    ("ParagraphUp", Func::ParaUp, -8093),
    ("ParagraphDown", Func::ParaDown, -8092),
    ("SoftHyphen", Func::SoftHyphen, -8096),
    ("HardSpace", Func::HardSpace, 0),
    ("Help", Func::Help, -7832),
    ("SearchDlg", Func::SearchFwd, -8159),
    ("FileSaveDlg", Func::Save, -8151),
    ("Save", Func::Save, -7163),
];

/// The key a key name (or the command of a key) stands for.
pub fn key_input(name: &str) -> Option<Input> {
    KEYS.iter().find(|k| k.0.eq_ignore_ascii_case(name)).map(|k| Input::Func(k.1))
}

/// The number of a character: ASCII, else character set × 256 + number.
pub fn char_value(c: char) -> i64 {
    if (c as u32) < 127 {
        return c as i64;
    }
    if ('\u{e000}'..='\u{f8ff}').contains(&c) {
        return c as u32 as u16 as i16 as i64;
    }
    match crate::wpchars::unicode_to_wp(c) {
        Some((set, idx)) => set as i64 * 256 + idx as i64,
        None => c as i64,
    }
}

pub fn value_char(v: i64) -> Option<char> {
    match v {
        32..=126 => Some(v as u8 as char),
        256..=65535 => crate::wpchars::wp_to_string((v / 256) as u8, (v % 256) as u16).chars().next().filter(|c| *c != '?' && *c != ' '),
        // a key that is not a character (Enter is -8182): a character of its
        // own, so that a macro can compare what NTOC makes of two keys
        -8192..=-1 => char::from_u32(v as u16 as u32).filter(|c| ('\u{e000}'..='\u{f8ff}').contains(c)),
        _ => None,
    }
}

/// The number CHAR and LOOK give for a key known only by what it does (a
/// key typed ahead): the key's number, else that of the key of 6.2's
/// original keyboard that does it; -1 for a key with none (never the
/// number of another key).  A key pressed on the keyboard is numbered by
/// `wpk::Keyboard::char_value` / `wpk::original_value`.
pub fn key_value(i: &Input) -> i64 {
    match i {
        Input::Char(c) => char_value(*c),
        Input::Func(Func::AltLetter(c)) if c.is_ascii_alphabetic() => 0xFDDC_u16.wrapping_add(c.to_ascii_uppercase() as u16 - b'A' as u16) as i16 as i64,
        Input::Func(f) => KEYS.iter().find(|k| k.1 == *f && k.2 != 0).map(|k| k.2).or_else(|| crate::wpk::input_value(i)).unwrap_or(-1),
    }
}

/// PRESSKEY: the key of a number (the number of a key of 6.2's original
/// keyboard: what that key does; the word of a command of 6.x: the
/// command, when it is one a key can do).
pub fn value_input(v: i64) -> Option<Input> {
    // (a key's own number first: what NTOC makes of it is no character to type)
    if let Some(k) = KEYS.iter().find(|k| k.2 == v && v < 0) {
        return Some(Input::Func(k.1));
    }
    if (-32768..0).contains(&v) {
        if let Some(i) = crate::wpk::original_key(v).and_then(crate::keys::default_map) {
            return Some(i);
        }
        if let Some(crate::wpk::KeyAction::Input(i)) = crate::wpk::word_action(v as i16 as u16) {
            return Some(i);
        }
    }
    value_char(v).filter(|c| !('\u{e000}'..='\u{f8ff}').contains(c) || v >= 0).map(Input::Char)
}

// ----------------------------------------------------------------- helpers

/// Work on the document, then bring layout and view up to date (nothing
/// while the text is out of reach: `text_hidden`).
pub fn ed(wp: &mut Wp, f: impl FnOnce(&mut Editor)) -> R {
    if text_hidden(wp) {
        return ok();
    }
    f(wp.ed());
    wp.after_edit();
    ok()
}

/// Insert a code at the cursor.
pub fn code(wp: &mut Wp, c: Code) -> R {
    ed(wp, |e| e.insert_code(c))
}

/// Insert a format code (one of the same kind right before the cursor is replaced).
pub fn format(wp: &mut Wp, c: Code) -> R {
    ed(wp, |e| e.insert_format(c))
}

/// The pull-down menus over the text close before a command for the text
/// (as in the real 6.2: CUA's End, whose macro is PosLineEnd, in the open
/// File menu closes the menu and goes to the end of the line).
fn leave_menu_bar(wp: &mut Wp) {
    let keep = wp.screens.iter().rposition(|s| s.kind() == ScreenKind::SubEdit).map_or(0, |k| k + 1);
    if keep < wp.screens.len() && wp.screens[keep..].iter().all(|s| s.kind() == ScreenKind::Menu(0x806B)) {
        let gone: Vec<_> = wp.screens.drain(keep..).collect();
        for mut s in gone.into_iter().rev() {
            s.closing(wp);
        }
    }
}

/// Is the text being edited out of reach of a macro's commands: a box, a
/// menu, a prompt or a list is on top of it?  Then a command that moves
/// its cursor, deletes, types or puts a code in presses the key that does
/// the same in the screen on top (`keys_or`), or does nothing: never
/// changes the text behind the screen.  (Table Edit is no such screen: the
/// commands of tables work there.)  The pull-down menus close first.
pub fn text_hidden(wp: &mut Wp) -> bool {
    leave_menu_bar(wp);
    in_dialog(wp) && !wp.screens.last().is_some_and(|s| s.kind() == ScreenKind::Menu(298))
}

/// Is a box, a menu, a prompt, a list or Table Edit on top of the text?
/// Then a command that is a key there (a cursor key, Delete, Indent …)
/// is that key, for the screen on top.  The pull-down menus close first.
pub fn box_on_top(wp: &mut Wp) -> bool {
    leave_menu_bar(wp);
    in_dialog(wp)
}

/// Commands that change the text, its codes or the documents by other
/// ways than `ed`, `code` and `format` (found by the test
/// `no_command_changes_the_text_behind_a_box`): with the text out of reach
/// (`text_hidden`) they do nothing.
const TEXT_COMMANDS: &[&str] = &[
    "Binding", "BookmarkCreate", "ClearDoc", "ClipboardRetrieve", "Close", "CloseAllDocuments", "ColumnsDefinition",
    "ColumnsDefinitionSimple", "CrossRefBothTarget", "DateText", "DocCompare", "DoubleSidedPrint", "DropCapUsePrevious", "FileRetrieve",
    "FirstLineIndent", "HiddenText", "HypertextCreate", "MakeItFit", "MarginAdjustLeft", "MarginAdjustRight", "MergeRun",
    "OutlineNumberToggleKey", "OutlineParagraphDragDown", "PageNumberDisplayFormat", "PaperSizeSelect", "ParagraphSpacing",
    "PosColBottom", "QuickmarkSet", "Sort", "SpellerDoc", "SpellerGrammatikDisable", "SpellerPage", "SpellerWord",
    "SubdividePage", "SubdividePageOff", "TableCreate",
];

/// Commands that switch to, open, make or close a document: with a box,
/// a list or Table Edit on top (`in_dialog`) they do nothing, also in
/// Table Edit.  A box keeps the text as it found it and its Undo for its
/// OK and Cancel: those belong to the document it was opened on.  (The
/// macro of a key of a 6.x keyboard plays inside a box too.)
const DOC_COMMANDS: &[&str] = &[
    "ClearDoc", "Close", "CloseAllDocuments", "ExitWordPerfect", "FileNew", "FileOpen", "FileOpenAsCopy", "MergeRun", "SwitchDoc",
    "TemplateEdit", "TemplateSelect", "WindowNext", "WindowPrevious",
];

/// Is `name` (a product command or its abbreviation) a command of
/// `TEXT_COMMANDS` and the text out of reach now, or one of
/// `DOC_COMMANDS` with a box on top?  Then it does nothing.
pub fn held_off(wp: &mut Wp, name: &str) -> bool {
    let n = crate::mac6::cmd_index(name).map_or(name, |k| crate::mac6_table::CMDS[k].name);
    let is = |list: &[&str]| list.iter().any(|x| x.eq_ignore_ascii_case(n));
    (is(TEXT_COMMANDS) && text_hidden(wp)) || (is(DOC_COMMANDS) && box_on_top(wp))
}

/// A command for the text: in a box (`box_on_top`) the keys that do the
/// same there, else `f` on the text.
fn keys_or(wp: &mut Wp, keys: &[Func], f: impl FnOnce(&mut Editor)) -> R {
    if box_on_top(wp) {
        for k in keys {
            wp.input(Input::Func(*k));
        }
        return ok();
    }
    ed(wp, f)
}

/// A code typed: in a box the key that types it there.
fn code_or(wp: &mut Wp, c: Code, k: Func) -> R {
    if box_on_top(wp) {
        return key(wp, k);
    }
    code(wp, c)
}

/// Press a key of the program: what the key does in the state the program is in.
pub fn key(wp: &mut Wp, f: Func) -> R {
    wp.input(Input::Func(f));
    ok()
}

/// Is something other than the document (or a note, header… being edited) on the screen?
pub fn in_dialog(wp: &Wp) -> bool {
    wp.screens.last().is_some_and(|s| s.kind() != ScreenKind::SubEdit)
}

/// Printing, the clipboard of the system, running programs: nothing real
/// happens in tests and headless runs.
pub fn headless() -> bool {
    cfg!(test) || crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed)
}

// ------------------------------------------------------ files and folders

/// The file or folder a macro command names (a relative name: in the
/// default directory).  Every macro command that reads, writes, copies,
/// renames, deletes or makes a file or folder by a name of the macro takes
/// the path from here: in tests a relative name lands in the test's own
/// folder (`sandbox`), and nothing outside it is reached (`file_ok`).
pub fn file_path(wp: &Wp, name: &str) -> Result<std::path::PathBuf, Stop> {
    let name = name.trim();
    if name.trim_matches('"').trim().is_empty() {
        return err("Invalid parameter");
    }
    let p = wp.resolve_path(name);
    #[cfg(test)]
    let p = if !sandbox::holds(&p) && std::path::Path::new(name.trim_matches('"')).is_relative() { sandbox::dir().join(name.trim_matches('"')) } else { p };
    file_ok(p)
}

/// A file or folder a macro command reaches by a path it has from
/// elsewhere (the document's own name, a keyboard in the macro folders, a
/// file of the settings folder): in tests only inside the test's own
/// folder or the tests' settings folder; otherwise as it is.
pub fn file_ok(p: std::path::PathBuf) -> Result<std::path::PathBuf, Stop> {
    #[cfg(test)]
    if !sandbox::holds(&p) && !sandbox::in_settings(&p) {
        return err(&format!("Outside the folder of the test -- {}", p.display()));
    }
    Ok(p)
}

/// May a macro command write a file of the settings folder (QuickCorrect's
/// list, papers, palettes, color schemes, QuickFinder's lists, the recent
/// files)?  Not in a headless run (it leaves the settings as they are, as
/// `setting` does); in tests only when the settings folder is the tests'
/// own one in the temp folder.
pub fn settings_files() -> bool {
    #[cfg(test)]
    return sandbox::in_settings(&crate::settings::config_dir().join("x"));
    #[cfg(not(test))]
    !headless()
}

/// Tests: every test has a folder of its own for the files of macro
/// commands (made at its first use in the temp folder, removed when the
/// test's thread ends), or names one itself with `set`.
#[cfg(test)]
pub mod sandbox {
    use std::cell::RefCell;
    use std::path::{Component, Path, PathBuf};

    /// The folder, and whether it was made here (then it goes at the end).
    struct Dir(PathBuf, bool);

    impl Drop for Dir {
        fn drop(&mut self) {
            if self.1 {
                let _ = std::fs::remove_dir_all(&self.0);
                if let Some(parent) = self.0.parent() {
                    let _ = std::fs::remove_dir(parent);
                }
            }
        }
    }

    thread_local! {
        static DIR: RefCell<Option<Dir>> = const { RefCell::new(None) };
    }

    /// The test's folder (made when it is not there yet).
    pub fn dir() -> PathBuf {
        // (and the settings folder of the tests, never the user's)
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        DIR.with(|d| {
            let mut d = d.borrow_mut();
            if d.is_none() {
                let t = std::thread::current();
                let name: Vec<char> = t.name().unwrap_or("test").chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
                let tail: String = name[name.len().saturating_sub(60)..].iter().collect();
                let id = format!("{:?}", t.id()).chars().filter(char::is_ascii_digit).collect::<String>();
                let p = std::env::temp_dir().join(format!("bsw51-sandbox-{}", std::process::id())).join(format!("{tail}-{id}"));
                *d = Some(Dir(p, true));
            }
            let p = d.as_ref().unwrap().0.clone();
            let _ = std::fs::create_dir_all(&p);
            p
        })
    }

    /// A test names its own folder (in the temp folder) for the files of the macros it plays.
    pub fn set(p: &Path) {
        assert!(inside(p, &std::env::temp_dir()), "a test's folder is in the temp folder: {}", p.display());
        DIR.with(|d| *d.borrow_mut() = Some(Dir(p.to_path_buf(), false)));
    }

    /// The path without `.`, in small letters; None when it climbs with `..`.
    fn norm(p: &Path) -> Option<PathBuf> {
        let mut out = PathBuf::new();
        for c in p.components() {
            match c {
                Component::CurDir => {}
                Component::ParentDir => return None,
                c => out.push(c.as_os_str().to_string_lossy().to_lowercase()),
            }
        }
        Some(out)
    }

    /// `p` is `root` or in it.
    fn under(p: &Path, root: &Path) -> bool {
        match (norm(p), norm(root)) {
            (Some(p), Some(r)) => p.starts_with(&r),
            _ => false,
        }
    }

    /// `p` is in `root` (not `root` itself).
    fn inside(p: &Path, root: &Path) -> bool {
        under(p, root) && norm(p) != norm(root)
    }

    /// Is `p` in the test's folder?
    pub fn holds(p: &Path) -> bool {
        under(p, &dir())
    }

    /// Is `p` in the tests' settings folder (one in the temp folder)?
    pub fn in_settings(p: &Path) -> bool {
        let cfg = crate::settings::config_dir();
        inside(&cfg, &std::env::temp_dir()) && under(p, &cfg)
    }
}

/// Attribute numbers of the language.
pub fn attr_of(n: i64) -> Option<Attr> {
    Some(match n {
        0 => Attr::ExtraLarge,
        1 => Attr::VeryLarge,
        2 => Attr::Large,
        3 => Attr::Small,
        4 => Attr::Fine,
        5 => Attr::Superscript,
        6 => Attr::Subscript,
        7 => Attr::Outline,
        8 => Attr::Italic,
        9 => Attr::Shadow,
        10 => Attr::Redline,
        11 => Attr::DblUnderline,
        12 => Attr::Bold,
        13 => Attr::Strikeout,
        14 => Attr::Underline,
        15 => Attr::SmallCaps,
        _ => return None,
    })
}

pub fn attr_number(a: Attr) -> i64 {
    (0..16).find(|n| attr_of(*n) == Some(a)).unwrap_or(-1)
}

thread_local! {
    /// Where the cursor was before the last long move (PosGoPrevious).
    static PREV: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Remember the cursor before a long move.
pub fn mark_prev(wp: &Wp) {
    PREV.with(|p| p.set(Some(wp.ed_ref().cursor)));
}

/// Turn an attribute on or off at the cursor, or over the block.
fn set_attr(wp: &mut Wp, a: Attr, on: Option<bool>) {
    if wp.ed_ref().block_anchor.is_some() {
        if on != Some(false) {
            wp.attr_block(a);
        }
        return;
    }
    let e = wp.ed();
    let is_on = e.doc.attrs_at(e.cursor).has(a);
    if on.is_none_or(|want| want != is_on) {
        e.toggle_attr(a);
    }
}

fn attrs(wp: &mut Wp, a: &Args, on: Option<bool>) -> R {
    if text_hidden(wp) {
        return ok();
    }
    // (the real program puts the last one named outermost: around a block
    // each goes around the one before, at the cursor each goes inside)
    let blocked = wp.ed_ref().block_anchor.is_some();
    let order: Vec<usize> = if blocked { (0..a.len()).collect() } else { (0..a.len()).rev().collect() };
    for (step, k) in order.into_iter().enumerate() {
        let Some(at) = attr_of(a.int(k)) else { return err("Invalid parameter") };
        let block = wp.ed_ref().block_range().filter(|_| step + 1 < a.len());
        set_attr(wp, at, on);
        if let Some((from, to)) = block {
            let e = wp.ed();
            e.block_anchor = Some(from);
            e.cursor = (to + 2).min(e.doc.els.len());
        }
    }
    wp.after_edit();
    ok()
}

/// Type text: into the document, or as keys into the screen on top.
/// What `Type` types: as `type_text`, the quotation marks as smart
/// quotes when QuickCorrect makes them (the real 6.2 does so in macros).
pub fn type_typed(wp: &mut Wp, s: &str) {
    leave_menu_bar(wp);
    if in_dialog(wp) {
        return type_text(wp, s);
    }
    let mut rest = s;
    while let Some(k) = rest.find(['"', '\'']) {
        type_text(wp, &rest[..k]);
        match crate::aids::macro_quote(wp, rest[k..].chars().next().unwrap_or('"')) {
            Some(els) => {
                for el in els {
                    match el {
                        El::Ch(ch) => wp.ed().insert_char(ch),
                        El::Code(cd) => wp.ed().insert_code(cd),
                    }
                }
                wp.after_edit();
            }
            None => type_text(wp, &rest[k..k + 1]),
        }
        rest = &rest[k + 1..];
    }
    type_text(wp, rest);
}

pub fn type_text(wp: &mut Wp, s: &str) {
    leave_menu_bar(wp);
    if in_dialog(wp) {
        for c in s.chars() {
            wp.input(if c == '\n' { Input::Func(Func::Enter) } else { Input::Char(c) });
        }
        return;
    }
    let e = wp.ed();
    let (at, len) = (e.cursor, e.doc.els.len());
    type_into(e, s);
    // (text typed in front of a block's beginning moves that beginning along, as in the real program)
    if let Some(anchor) = e.block_anchor.filter(|a| *a > at) {
        e.block_anchor = Some((anchor + e.doc.els.len()).saturating_sub(len));
    }
    wp.after_edit();
}

fn type_into(e: &mut Editor, s: &str) {
    for c in s.chars() {
        match c {
            '\n' => e.insert_code(Code::HRt),
            '\t' => e.insert_code(Code::Tab),
            '\r' => {}
            // (a math operator behind a tab of a math column is one, as when typed)
            c => {
                if !crate::math::type_operator(e, c) {
                    e.insert_char(c);
                }
            }
        }
    }
}

/// The text of a range of the document (codes that stand for space as space).
pub fn plain(els: &[El]) -> String {
    els.iter()
        .filter_map(|e| match e {
            El::Ch(c) => Some(*c),
            El::Code(Code::HRt | Code::HPg) => Some('\n'),
            El::Code(Code::Tab | Code::Indent) => Some('\t'),
            El::Code(Code::HardSpace) => Some(' '),
            El::Code(Code::HardHyphen) => Some('-'),
            _ => None,
        })
        .collect()
}

fn s(v: &str) -> Val {
    Val::Str(v.to_string())
}

fn n(v: impl Into<f64>) -> Val {
    Val::Num(v.into())
}

/// Recording: the command that inserts this code ("" = nothing to write:
/// the closing code of a pair), None when no command is known for it.
/// `block`: the code came from an action on a block.
pub fn record_code(c: &Code, block: bool) -> Option<String> {
    let _ = block;
    Some(match c {
        Code::HRt => "HardReturn".into(),
        Code::HPg => "HardPageBreak".into(),
        Code::Tab => "Tab".into(),
        Code::Indent => "Indent".into(),
        Code::DblIndent => "IndentLeftRight".into(),
        Code::MarRel => "BackTab".into(),
        Code::Center => "Center".into(),
        Code::FlushRight => "FlushRight".into(),
        Code::HardSpace => "HardSpace".into(),
        Code::HardHyphen => "MinusSign".into(),
        Code::SoftHyphen => "SoftHyphen".into(),
        Code::AttrOn(a) => {
            let name = crate::mac6_ui::attr_enum(*a)?;
            match attr_number(*a) {
                0..=4 => format!("AttributeRelativeSize({name})"),
                5 | 6 => format!("AttributePosition({name})"),
                _ => format!("AttributeAppearanceOn({name})"),
            }
        }
        Code::AttrOff(_) => String::new(),
        Code::Font(f) => format!("Font(\"{}\") FontSize({})", f.name.replace('"', "\"\""), crate::mac6::num_text(f.size_cpt as f64 / 100.0)),
        other => return crate::mac6c_layout::record(other),
    })
}

// ---------------------------------------------------------------- commands

fn key_cmd(wp: &mut Wp, name: &str) -> R {
    match key_input(name) {
        Some(i) => {
            wp.input(i);
            ok()
        }
        None => err("Unknown key"),
    }
}

fn block_on(wp: &mut Wp, a: &Args) -> R {
    if text_hidden(wp) {
        return ok();
    }
    mark_prev(wp);
    let mode = a.int_or(0, 1);
    let e = wp.ed();
    match mode {
        // the paragraph of the cursor, the cursor behind its hard return (as the real 6.2)
        8 => {
            let els = &e.doc.els;
            let at = e.cursor.min(els.len());
            let start = els[..at].iter().rposition(|x| matches!(x, El::Code(Code::HRt | Code::HPg))).map_or(0, |p| p + 1);
            let end = els[at..].iter().position(|x| matches!(x, El::Code(Code::HRt | Code::HPg))).map_or(els.len(), |p| at + p + 1);
            e.block_anchor = Some(start);
            e.cursor = end;
        }
        // the page of the cursor, or the whole text (in a note without its
        // number), the cursor behind it (as the real 6.2)
        16 | 128 => {
            let (start, end) = if mode == 16 { crate::ui::page_bounds(e) } else { (e.doc.els.first().is_some_and(crate::notes::is_num) as usize, e.doc.els.len()) };
            e.block_anchor = Some(start);
            e.cursor = end;
        }
        // a word or sentence: the real 6.2 starts no block by these
        2 | 4 => {}
        // (otherwise the mode only says how the block grows: the command itself blocks nothing)
        _ => {
            if e.block_anchor.is_none() {
                e.block_anchor = Some(e.cursor);
            }
        }
    }
    wp.after_edit();
    ok()
}

fn convert_case(wp: &mut Wp, mode: u8) -> R {
    if mode < 2 {
        return ed(wp, |e| e.block_case(mode == 0));
    }
    ed(wp, |e| {
        let Some((from, to)) = e.block_range() else { return };
        e.snapshot();
        let mut start = true;
        for i in from..to {
            match e.doc.els[i] {
                El::Ch(c) if c.is_alphabetic() => {
                    let t: String = if start { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
                    if t.chars().count() == 1 {
                        e.doc.els[i] = El::Ch(t.chars().next().unwrap());
                    }
                    start = false;
                }
                El::Ch('\'') => {}
                _ => start = true,
            }
        }
        e.block_anchor = None;
        e.dirty();
    })
}

pub const CMDS: &[(&str, H)] = &[
    // ---- typing
    ("Type", |wp, a| {
        type_typed(wp, &a.s(0));
        ok()
    }),
    ("TypeChar", |wp, a| {
        let t = crate::wpchars::wp_to_string(a.int(0) as u8, a.int(1) as u16);
        type_text(wp, &t);
        ok()
    }),
    // (in a style, what its Enter key does, as the real 6.2 ends a paragraph style)
    ("HardReturn", |wp, _| {
        leave_menu_bar(wp);
        if in_dialog(wp) {
            key(wp, Func::Enter)
        } else if crate::styles::open_style_at(&wp.ed_ref().doc, wp.ed_ref().cursor).is_some() && crate::styles_ui::enter(wp) {
            wp.after_edit();
            ok()
        } else {
            code(wp, Code::HRt)
        }
    }),
    ("HardPageBreak", |wp, _| keys_or(wp, &[Func::HardPage], crate::columns::hard_page)),
    ("HardSpace", |wp, _| code_or(wp, Code::HardSpace, Func::HardSpace)),
    ("SoftHyphen", |wp, _| code_or(wp, Code::SoftHyphen, Func::SoftHyphen)),
    ("MinusSign", |wp, _| if box_on_top(wp) { type_text(wp, "-"); ok() } else { code(wp, Code::HardHyphen) }),
    ("Tab", |wp, _| key(wp, Func::Tab)),
    ("BackTab", |wp, _| key(wp, Func::MarRel)),
    ("Indent", |wp, _| code_or(wp, Code::Indent, Func::Indent)),
    ("IndentLeftRight", |wp, _| code_or(wp, Code::DblIndent, Func::DblIndent)),
    ("Center", |wp, _| code_or(wp, Code::Center, Func::Center)),
    ("FlushRight", |wp, _| code_or(wp, Code::FlushRight, Func::FlushRight)),
    ("EndField", |wp, _| key(wp, Func::EndField)),
    // ---- keys
    ("HomeKey", |wp, _| key_cmd(wp, "HomeKey")),
    ("TabKey", |wp, _| key_cmd(wp, "TabKey")),
    ("EnterKey", |wp, _| key_cmd(wp, "EnterKey")),
    ("UpArrow", |wp, _| key_cmd(wp, "UpArrow")),
    ("DownArrow", |wp, _| key_cmd(wp, "DownArrow")),
    ("LeftArrow", |wp, _| key_cmd(wp, "LeftArrow")),
    ("RightArrow", |wp, _| key_cmd(wp, "RightArrow")),
    ("CancelKey", |wp, _| key_cmd(wp, "CancelKey")),
    ("ListKey", |wp, _| key_cmd(wp, "ListKey")),
    ("BoldKey", |wp, _| key_cmd(wp, "BoldKey")),
    ("UnderlineKey", |wp, _| key_cmd(wp, "UnderlineKey")),
    ("ItalicsKey", |wp, a| attrs(wp, &Args { v: vec![Val::Num(8.0)], unit: a.unit }, None)),
    ("EndFieldKey", |wp, _| key_cmd(wp, "EndFieldKey")),
    ("RevealCodesKey", |wp, _| key_cmd(wp, "RevealCodesKey")),
    ("BlockKey", |wp, _| key_cmd(wp, "BlockKey")),
    ("SetupKey", |wp, _| key_cmd(wp, "SetupKey")),
    ("SwitchKey", |wp, _| key_cmd(wp, "SwitchKey")),
    ("RewriteKey", |wp, _| ed(wp, |e| e.relayout())),
    ("GoToKey", |wp, _| key_cmd(wp, "GoToKey")),
    ("TypeoverKey", |wp, _| key_cmd(wp, "TypeoverKey")),
    ("ShiftTabKey", |wp, _| key_cmd(wp, "ShiftTabKey")),
    ("HardPageBreakKey", |wp, _| key_cmd(wp, "HardPageBreakKey")),
    ("ItemLeft", |wp, _| key_cmd(wp, "ItemLeft")),
    ("ItemRight", |wp, _| key_cmd(wp, "ItemRight")),
    ("ItemUp", |wp, _| key_cmd(wp, "ItemUp")),
    ("ItemDown", |wp, _| key_cmd(wp, "ItemDown")),
    ("AltHome", |wp, _| key_cmd(wp, "AltHome")),
    ("PageUp", |wp, _| key_cmd(wp, "PageUp")),
    ("PageDown", |wp, _| key_cmd(wp, "PageDown")),
    // (F7 in a box opened from another box comes back to that box; a macro's ExitDlg
    // leaves them all, as in the real 6.2: FormatDlg FormatOtherDlg ExitDlg, then Type
    // types into the document)
    ("ExitDlg", |wp, _| {
        let n = wp.screens.len();
        key(wp, Func::Exit)?;
        if crate::dlg::on() && n > 1 && wp.screens.len() == n - 1 && wp.screens.last().is_some_and(|s| s.ok_parent()) {
            wp.close_menus();
        }
        ok()
    }),
    // ---- cursor (in a box: the keys that move there)
    ("PosCharNext", |wp, _| keys_or(wp, &[Func::Right], |e| e.right())),
    ("PosCharPrevious", |wp, _| keys_or(wp, &[Func::Left], |e| e.left())),
    ("PosLineUp", |wp, _| keys_or(wp, &[Func::Up], |e| e.up())),
    ("PosLineDown", |wp, _| keys_or(wp, &[Func::Down], |e| e.down())),
    ("PosLineBeg", |wp, _| keys_or(wp, &[Func::Home, Func::Left], |e| e.line_start())),
    ("PosLineVeryBeg", |wp, _| keys_or(wp, &[Func::Home, Func::Left], |e| e.line_start_before_codes())),
    ("PosLineEnd", |wp, _| keys_or(wp, &[Func::End], |e| e.line_end())),
    ("PosLineVeryEnd", |wp, _| keys_or(wp, &[Func::End], |e| e.line_end())),
    ("PosWordNext", |wp, _| keys_or(wp, &[Func::WordRight], |e| e.word_right())),
    ("PosWordPrevious", |wp, _| keys_or(wp, &[Func::WordLeft], |e| e.word_left())),
    ("ParagraphUp", |wp, _| keys_or(wp, &[Func::ParaUp], |e| e.para_up())),
    ("ParagraphDown", |wp, _| keys_or(wp, &[Func::ParaDown], |e| e.para_down())),
    ("PosDocTop", |wp, _| {
        mark_prev(wp);
        keys_or(wp, &[Func::Home, Func::Home, Func::Up], |e| e.doc_start())
    }),
    ("PosDocVeryTop", |wp, _| {
        mark_prev(wp);
        keys_or(wp, &[Func::Home, Func::Home, Func::Up], |e| e.doc_start_before_codes())
    }),
    ("PosDocBottom", |wp, _| {
        mark_prev(wp);
        keys_or(wp, &[Func::Home, Func::Home, Func::Down], |e| e.doc_end())
    }),
    ("PosDocVeryBottom", |wp, _| {
        mark_prev(wp);
        keys_or(wp, &[Func::Home, Func::Home, Func::Down], |e| e.doc_end())
    }),
    ("PosPageTop", |wp, _| ed(wp, |e| e.page_top())),
    ("PosPageBottom", |wp, _| ed(wp, |e| e.page_bottom())),
    ("PosPageNext", |wp, _| keys_or(wp, &[Func::PgDn], |e| e.page_move(1))),
    ("PosPagePrevious", |wp, _| keys_or(wp, &[Func::PgUp], |e| e.page_move(-1))),
    ("PosPage", |wp, a| {
        mark_prev(wp);
        let page = a.int_or(2, 1).max(1) as u32;
        ed(wp, |e| e.goto_page(page))
    }),
    ("PosScreenUp", |wp, _| {
        if box_on_top(wp) {
            return key(wp, Func::ScreenUp);
        }
        wp.edit_func(Func::Up, 1);
        wp.after_edit();
        ok()
    }),
    ("PosScreenDown", |wp, _| {
        if box_on_top(wp) {
            return key(wp, Func::ScreenDown);
        }
        wp.edit_func(Func::Down, 1);
        wp.after_edit();
        ok()
    }),
    ("PosScreenLeft", |wp, _| keys_or(wp, &[Func::Home, Func::Left], |e| e.line_start())),
    ("PosScreenRight", |wp, _| keys_or(wp, &[Func::Home, Func::Right], |e| e.line_end())),
    ("PosGoPrevious", |wp, _| {
        if text_hidden(wp) {
            return ok();
        }
        let cur = wp.ed_ref().cursor;
        let Some(p) = PREV.with(|p| p.replace(Some(cur))) else { return ok() };
        ed(wp, |e| e.cursor = p.min(e.doc.els.len()))
    }),
    ("PosBlockBeg", |wp, _| ed(wp, |e| {
        if let Some(a) = e.block_anchor {
            e.cursor = a;
        }
    })),
    ("PosBlockTop", |wp, _| ed(wp, |e| {
        if let Some((s, _)) = e.block_range() {
            e.block_anchor = Some(e.block_anchor.unwrap().max(e.cursor));
            e.cursor = s;
        }
    })),
    ("PosBlockBottom", |wp, _| ed(wp, |e| {
        if let Some((_, end)) = e.block_range() {
            e.block_anchor = Some(e.block_anchor.unwrap().min(e.cursor));
            e.cursor = end;
        }
    })),
    ("PosCharacter", |wp, a| {
        if text_hidden(wp) {
            return ok();
        }
        let c = a.s(0).chars().next();
        let e = wp.ed();
        let from = e.cursor;
        match c.and_then(|c| e.find(&[El::Ch(c)], from, true, false)) {
            Some(i) => ed(wp, |e| e.cursor = i + 1),
            None => Err(Stop::NotFound),
        }
    }),
    ("PosFunction", |wp, a| {
        if text_hidden(wp) {
            return ok();
        }
        let want = a.int(0);
        let e = wp.ed();
        let hit = e.doc.els.iter().enumerate().skip(e.cursor).find(|(_, el)| match (want, el) {
            (129, El::Code(Code::HardSpace)) | (132, El::Code(Code::HardHyphen)) | (204, El::Code(Code::HRt)) | (225, El::Code(Code::Tab)) => true,
            (144, El::Code(Code::Fmt(crate::fmt::Fmt::CancelHyph))) => true,
            _ => false,
        });
        match hit.map(|h| h.0) {
            Some(i) => ed(wp, |e| e.cursor = i + 1),
            None => Err(Stop::NotFound),
        }
    }),
    // ---- deleting
    // (with a block on, the block goes, as the real 6.2 does it for the Del key of its CUA keyboard)
    ("DeleteCharNext", |wp, _| if box_on_top(wp) { key(wp, Func::Del) } else { ed(wp, |e| {
        if e.block_anchor.is_some() {
            e.delete_block();
        } else if let Some(t) = e.del_target() {
            e.delete_at(t);
        }
    }) }),
    ("DeleteCharPrevious", |wp, _| if box_on_top(wp) { key(wp, Func::Backspace) } else { ed(wp, |e| {
        if let Some(t) = e.backspace_target() {
            e.delete_at(t);
        }
    }) }),
    ("DeleteWord", |wp, _| keys_or(wp, &[Func::DelWord], |e| e.delete_word())),
    ("DeleteToBeginningOfWord", |wp, _| keys_or(wp, &[Func::Home, Func::Backspace], |e| e.delete_word_left())),
    ("DeleteToEndOfWord", |wp, _| keys_or(wp, &[Func::Home, Func::Del], |e| e.delete_word_right())),
    ("DeleteToEndOfLine", |wp, _| keys_or(wp, &[Func::DelEol], |e| e.delete_eol())),
    ("DeleteToEndOfPage", |wp, _| ed(wp, |e| e.delete_eop())),
    ("Undelete", |wp, a| {
        let level = (a.int_or(0, 1).max(1) - 1) as usize;
        ed(wp, |e| e.undelete_restore(level))
    }),
    ("Undo", |wp, _| ed(wp, |e| {
        e.undo();
    })),
    // ---- block
    ("BlockOn", block_on),
    ("SelectOn", block_on),
    ("SelectOff", |wp, _| ed(wp, |e| e.block_anchor = None)),
    ("BlockOff", |wp, _| ed(wp, |e| e.block_anchor = None)),
    ("BlockDelete", |wp, _| ed(wp, |e| {
        e.delete_block();
    })),
    ("ConvertCaseUppercase", |wp, _| convert_case(wp, 0)),
    ("ConvertCaseLowercase", |wp, _| convert_case(wp, 1)),
    ("ConvertCaseInitialCaps", |wp, _| convert_case(wp, 2)),
    // ---- attributes and font
    ("AttributeAppearanceOn", |wp, a| attrs(wp, a, Some(true))),
    ("AttributeAppearanceOff", |wp, a| attrs(wp, a, Some(false))),
    ("AttributeAppearanceToggle", |wp, a| attrs(wp, a, None)),
    ("AttributePosition", |wp, a| {
        if text_hidden(wp) {
            return ok();
        }
        let want = a.int(0);
        for (num, at) in [(5, Attr::Superscript), (6, Attr::Subscript)] {
            if want == num {
                set_attr(wp, at, Some(true));
            } else if wp.ed_ref().block_anchor.is_none() {
                set_attr(wp, at, Some(false));
            }
        }
        wp.after_edit();
        ok()
    }),
    ("AttributePositionToggle", |wp, a| attrs(wp, a, None)),
    ("AttributeRelativeSize", |wp, a| {
        if text_hidden(wp) {
            return ok();
        }
        let want = a.int(0);
        for num in 0..5 {
            let at = attr_of(num).unwrap();
            if want == num {
                set_attr(wp, at, Some(true));
            } else if wp.ed_ref().block_anchor.is_none() {
                set_attr(wp, at, Some(false));
            }
        }
        wp.after_edit();
        ok()
    }),
    ("AttributeRelativeSizeToggle", |wp, a| attrs(wp, a, None)),
    ("AttributeNormal", |wp, _| {
        if text_hidden(wp) {
            return ok();
        }
        // behind every attribute that is on at the cursor, the innermost
        // first: the off-codes keep their order (real 6.2, case S3)
        let on: Vec<Attr> = {
            let e = wp.ed_ref();
            let mut on: Vec<Attr> = e.doc.attrs_at(e.cursor).iter().collect();
            on.sort_by_key(|a| e.doc.els[e.cursor..].iter().position(|x| matches!(x, El::Code(Code::AttrOff(b)) if b == a)).unwrap_or(usize::MAX));
            on
        };
        for at in on {
            set_attr(wp, at, Some(false));
        }
        wp.after_edit();
        ok()
    }),
    ("Font", |wp, a| {
        let name = a.s(0);
        let size = {
            let e = wp.ed_ref();
            e.format_state_at(e.cursor).font.size_cpt
        };
        format(wp, Code::Font(FontSpec { name, size_cpt: size }))
    }),
    ("FontSize", |wp, a| {
        // a plain number is points; a measurement is that height
        let pts = match a.val(0) {
            Val::Unit(w) => w * 72.0 / 1200.0,
            v => v.num(),
        };
        let pts = (pts * 10.0).round() / 10.0;
        if !(1.0..=1000.0).contains(&pts) {
            return err("Invalid parameter");
        }
        let name = {
            let e = wp.ed_ref();
            e.format_state_at(e.cursor).font.name
        };
        format(wp, Code::Font(FontSpec { name, size_cpt: (pts * 100.0).round() as u32 }))
    }),
    // ---- states
    ("Typeover", |wp, a| {
        wp.ed().typeover = a.on(0, true);
        ok()
    }),
    ("RevealCodes", |wp, a| {
        wp.ed().reveal = a.on(0, true);
        wp.after_edit();
        ok()
    }),
    ("SubstructureExit", |wp, _| {
        if wp.screens.last().is_some_and(|s| s.kind() == ScreenKind::SubEdit) {
            wp.input(Input::Func(Func::Exit));
        }
        ok()
    }),
    ("SubstructureCancel", |wp, _| {
        if wp.screens.last().is_some_and(|s| s.kind() == ScreenKind::SubEdit) {
            // (nothing is made and nothing changed: measured on the real 6.2
            // with a comment, a footnote, an endnote and a header)
            crate::comments::cancel_sub(wp);
        }
        ok()
    }),
    ("RepeatValue", |wp, a| {
        wp.repeat_value = a.int_or(0, 8).clamp(1, 100_000) as u32;
        ok()
    }),
    ("DisplayRewrite", |wp, _| ed(wp, |e| e.relayout())),
];

// -------------------------------------------------------- system variables

fn code_number(el: Option<&El>) -> i64 {
    // (the numbers 6.2 gives for the codes macros test most)
    match el {
        Some(El::Code(Code::Indent)) => -8144,
        Some(El::Code(Code::HRt)) => -8182,
        Some(El::Code(Code::HPg)) => -8097,
        Some(El::Code(Code::Tab)) => -8183,
        Some(El::Code(_)) => -1,
        _ => 0,
    }
}

pub const VARS: &[(&str, SV)] = &[
    ("BlockActive", |wp| n(wp.ed_ref().block_anchor.is_some())),
    ("BlockedText", |wp| s(&wp.ed_ref().block_els().map(|e| plain(&e)).unwrap_or_default())),
    ("LeftChar", |wp| {
        let e = wp.ed_ref();
        match e.cursor.checked_sub(1).and_then(|i| e.doc.els.get(i)) {
            Some(El::Ch(c)) => s(&c.to_string()),
            _ => s(""),
        }
    }),
    ("RightChar", |wp| {
        let e = wp.ed_ref();
        match e.doc.els.get(e.cursor) {
            Some(El::Ch(c)) => s(&c.to_string()),
            _ => s(""),
        }
    }),
    ("LeftCode", |wp| {
        let e = wp.ed_ref();
        n(code_number(e.cursor.checked_sub(1).and_then(|i| e.doc.els.get(i))) as f64)
    }),
    ("RightCode", |wp| {
        let e = wp.ed_ref();
        n(code_number(e.doc.els.get(e.cursor)) as f64)
    }),
    ("Page", |wp| n(wp.ed().status_pos().0)),
    ("DocNumber", |wp| n(wp.cur as f64 + 1.0)),
    ("Name", |wp| s(&wp.ed_ref().path.as_ref().and_then(|p| p.file_name()).map(|x| x.to_string_lossy().into_owned()).unwrap_or_default())),
    ("Path", |wp| {
        let dir = wp.ed_ref().path.as_ref().and_then(|p| p.parent()).map(|x| x.to_string_lossy().into_owned());
        s(&dir.map(|d| if d.ends_with(['\\', '/']) { d } else { d + std::path::MAIN_SEPARATOR_STR }).unwrap_or_default())
    }),
    ("EditScreen", |wp| n(!in_dialog(wp))),
    ("Substructure", |wp| n(if wp.screens.iter().any(|x| x.kind() == ScreenKind::SubEdit) { 1.0 } else { 0.0 })),
    ("DocBlank", |wp| n(wp.ed_ref().doc.els.is_empty())),
    ("DocModified", |wp| n(wp.ed_ref().modified)),
    ("TypeoverActive", |wp| n(wp.ed_ref().typeover)),
    ("RevealCodesActive", |wp| n(wp.ed_ref().reveal)),
    ("ScreenWide", |wp| n(wp.cols as f64)),
    ("ScreenHigh", |wp| n(wp.rows as f64)),
];
