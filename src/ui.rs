//! The program state and the main editing screen.

use crate::doc::*;
use crate::editor::{Editor, is_invisible};
use crate::fileio;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::layout::{COL_WPU, LineEnd, PageBreak};
use crate::reveal::code_text;
use crate::screens::*;
use std::path::{Path, PathBuf};

pub enum Outcome {
    Keep,
    Close,
    /// Close every open menu/screen and return to the document (F7 Exit
    /// from inside nested WP menus).
    CloseAll,
    Replace(Box<dyn Screen>),
    Push(Box<dyn Screen>),
}

/// A clickable area registered while drawing.
/// Key codes of the Ribbon's five fields.
pub const RIBBON_KEYS: u16 = 0xC130;

/// Key codes for "go to document n" (a click on a title line).
pub const TILE_KEYS: u16 = 0xC120;

#[derive(Clone, Debug)]
pub struct Hit {
    pub row: usize,
    pub c0: usize,
    pub c1: usize,
    pub action: HitAction,
}

#[derive(Clone, Debug)]
pub enum HitAction {
    /// Feed this input (e.g. a menu choice '2').
    Input(Input),
    /// Select list entry n (double-click opens it).
    Select(usize),
    /// Put the document cursor at element index n.
    Cursor(usize),
    /// A code in Reveal Codes (element index n): a click puts the cursor
    /// on it, a double-click opens its dialog.
    Code(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MouseKind {
    Down,
    Drag,
    Up,
    Double,
    /// Three clicks (a sentence) and four (a paragraph) in a row.
    Triple,
    Quad,
    Right,
    Wheel(i32),
}

/// The `n`th click of a row of clicks at one place (2 to 4).
pub fn multi_click(n: u8) -> MouseKind {
    match n {
        0 | 1 => MouseKind::Down,
        2 => MouseKind::Double,
        3 => MouseKind::Triple,
        _ => MouseKind::Quad,
    }
}

impl MouseKind {
    /// Three or four clicks count as a new click everywhere but on the
    /// text of a document.
    pub fn simple(self) -> MouseKind {
        match self {
            MouseKind::Triple | MouseKind::Quad => MouseKind::Down,
            k => k,
        }
    }
}

/// What kind of screen is on top (for the macro commands {STATE} and
/// {SYSTEM}menu~).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
    Other,
    /// A `Yes (No)` question.
    Question,
    /// A list (List Files, keyboard list …).
    List,
    /// A menu, with WP's menu number when known.
    Menu(u16),
    /// A prompt on the status line.
    Prompt,
    /// Editing nested text (footnote, header …).
    SubEdit,
    Help,
    /// The macro prompt layer (not a real screen).
    Overlay,
    /// Waits for a physical key (keyboard layout editing).
    KeyCapture,
}

pub trait Screen {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome;
    fn kind(&self) -> ScreenKind {
        ScreenKind::Other
    }
    /// A list entry was clicked (Hit::Select).  `double` = double-click.
    fn mouse_select(&mut self, _wp: &mut Wp, _n: usize, _double: bool) -> Outcome {
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid);
    /// Part of the box under it (an open drop-down list): that box stays
    /// active under it in the 6.2 interface.
    fn part_of_box(&self) -> bool {
        false
    }
    /// Full-screen screens hide the document.
    fn full_screen(&self) -> bool {
        false
    }
    /// A box of the 6.2 interface with OK (or Close): F7 in a box opened
    /// over it is the OK of that box and comes back here, as in the real
    /// 6.2 (Format, Line Format, F7: the Format box again).
    fn ok_parent(&self) -> bool {
        false
    }
    /// The 6.2 interface: the menus are closed over this box without it
    /// being asked (a box over it left them all): what its OK does is done
    /// (it never goes without its OK or Cancel).
    fn closing(&mut self, _wp: &mut Wp) {}
    /// Graphical screens (View Document) draw pixels over the text grid.
    fn draw_pixels(&self, _wp: &Wp, _buf: &mut [u32], _w: usize, _h: usize, _cell_h: usize) -> bool {
        false
    }
    /// Ctrl-+ / Ctrl-minus / Ctrl-0 and Ctrl with the wheel (`delta` 1, -1,
    /// 0): true when the screen zooms itself (Print Preview); else the
    /// letters of the screen grow or shrink.
    fn zoom(&mut self, _wp: &mut Wp, _delta: i32) -> bool {
        false
    }
    /// The mouse wheel (`n` notches, up positive): true when the screen
    /// takes it; else it is Up or Down three times a notch.
    fn wheel(&mut self, _wp: &mut Wp, _n: i32) -> bool {
        false
    }
    /// The mouse where no choice or button is, with this screen on top
    /// (Table Edit: on a cell of the table): true when the screen takes it.
    fn mouse_at(&mut self, _wp: &mut Wp, _kind: MouseKind, _col: usize, _row: usize) -> bool {
        false
    }
    /// A `Form` (tests that walk the menus press keys in those only).
    #[cfg(test)]
    fn is_form(&self) -> bool {
        false
    }
    /// The Help key means something here (else it opens Help over the screen).
    fn keeps_help_key(&self) -> bool {
        false
    }
    /// Take text made with Compose (or the table of characters) opened
    /// over this screen; false: it goes into the document.
    fn take_text(&mut self, _s: &str) -> bool {
        false
    }
    /// Asks for a file name: File List and QuickList opened over it hand
    /// the name chosen back with `take_file` (see `fileprompt`).
    fn takes_file(&self) -> bool {
        false
    }
    /// 5.1 interface: shows the document without the Reveal Codes window,
    /// which comes back after it (Table Edit, Speller, Thesaurus, Sort, as
    /// measured on the real 5.1).
    fn hides_reveal(&self) -> bool {
        false
    }
    /// Text such as a file name is typed here: Ctrl-V pastes (in the 5.1
    /// interface too: the real 5.1 has no Compose on it at its prompts,
    /// measured; Ctrl-2 is Compose there).
    fn pastes(&self) -> bool {
        false
    }
    /// A file name chosen in File List or QuickList: `select` is Select
    /// (the answer), else Use as Pattern (the name into the field to edit).
    fn take_file(&mut self, _wp: &mut Wp, _path: &str, _select: bool) -> Outcome {
        Outcome::Keep
    }
    /// Shows colours to choose from: they stay in colour on the
    /// black-and-white screen.
    fn real_colors(&self) -> bool {
        false
    }
    /// The sub-editor of a footnote, header, Initial Codes … (`ScreenKind::SubEdit`).
    fn sub_edit(&self) -> Option<&crate::subedit::SubEdit> {
        None
    }
    fn sub_edit_mut(&mut self) -> Option<&mut crate::subedit::SubEdit> {
        None
    }
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub normal: Style,
    pub bold: Style,
    pub block: Style,
    pub code: Style,
    pub code_cursor: Style,
    pub page_break: Style,
    pub ruler: Style,
    pub screen_bg: u32,
    /// Per-attribute colours, indexed by `Attr as usize` (Setup: Colors).
    pub attr: [Style; Attr::ALL.len()],
    pub bold_underline: Style,
    pub other_combo: Style,
}

/// A PC text attribute byte (high nibble background, low nibble
/// foreground) → Style.
pub fn attr_byte(b: u8) -> Style {
    Style::new(pal::ALL[(b & 0x0F) as usize], pal::ALL[((b >> 4) & 0x07) as usize])
}

impl Theme {
    /// The factory colour set of 5.1, the same in both documents and in the
    /// text mode of 6.2 (measured on both, started without settings).
    pub fn wp_blue() -> Theme {
        let mut t = Theme::hers();
        t.normal = attr_byte(0x17);
        t.page_break = t.normal;
        t.ruler = t.normal;
        t.code = attr_byte(0x1F);
        t.bold = attr_byte(0x1F);
        t.attr[Attr::Bold as usize] = t.bold;
        t.attr[Attr::Underline as usize] = attr_byte(0x71);
        t.other_combo = attr_byte(0x60);
        t
    }

    /// Black & white (monochrome screen).
    pub fn mono() -> Theme {
        let n = Style::new(pal::LGRAY, pal::BLACK);
        let b = Style::new(pal::WHITE, pal::BLACK);
        let r = Style::new(pal::BLACK, pal::LGRAY);
        let mut attr = [n; Attr::ALL.len()];
        attr[Attr::Bold as usize] = b;
        attr[Attr::Underline as usize] = n;
        // (as the real 5.1 on a monochrome display: Setup, Attributes)
        attr[Attr::Redline as usize] = b;
        Theme {
            normal: n,
            bold: b,
            block: r,
            code: b,
            code_cursor: r,
            page_break: n,
            ruler: n,
            screen_bg: pal::BLACK.0,
            attr,
            bold_underline: b,
            other_combo: r,
        }
    }

    /// Her own colours, decoded from her WP{WP}.SET (table @0x6A5).
    pub fn hers() -> Theme {
        let n = attr_byte(0x1F);
        let mut attr = [n; Attr::ALL.len()];
        let set = |attr: &mut [Style; Attr::ALL.len()], a: Attr, b: u8| attr[a as usize] = attr_byte(b);
        set(&mut attr, Attr::Underline, 0x70);
        set(&mut attr, Attr::Strikeout, 0x30);
        set(&mut attr, Attr::Bold, 0x1B);
        set(&mut attr, Attr::DblUnderline, 0x31);
        set(&mut attr, Attr::Redline, 0x74);
        set(&mut attr, Attr::Shadow, 0x71);
        set(&mut attr, Attr::Italic, 0x1E);
        set(&mut attr, Attr::SmallCaps, 0x34);
        set(&mut attr, Attr::Outline, 0x35);
        set(&mut attr, Attr::Subscript, 0x74);
        set(&mut attr, Attr::Superscript, 0x75);
        set(&mut attr, Attr::Fine, 0x50);
        set(&mut attr, Attr::Small, 0x57);
        set(&mut attr, Attr::Large, 0x04);
        set(&mut attr, Attr::VeryLarge, 0x03);
        set(&mut attr, Attr::ExtraLarge, 0x07);
        set(&mut attr, Attr::Hidden, 0x13);
        Theme {
            normal: n,
            bold: attr_byte(0x1B),
            block: attr_byte(0x47),
            code: attr_byte(0x1B),
            code_cursor: attr_byte(0x47),
            page_break: n,
            ruler: n,
            screen_bg: pal::BLUE.0,
            attr,
            bold_underline: attr_byte(0x7F),
            other_combo: attr_byte(0x70),
        }
    }

    /// Her Doc 2 colours (second table in her settings file): white on cyan,
    /// so she always sees which document she is in.
    pub fn hers_doc2() -> Theme {
        let mut t = Theme::hers();
        t.normal = attr_byte(0x3F);
        t.screen_bg = pal::CYAN.0;
        t.page_break = t.normal;
        t.ruler = t.normal;
        t.code = attr_byte(0x31);
        let set = |t: &mut Theme, a: Attr, b: u8| t.attr[a as usize] = attr_byte(b);
        for a in Attr::ALL {
            t.attr[a as usize] = t.normal;
        }
        set(&mut t, Attr::Underline, 0x71);
        set(&mut t, Attr::Strikeout, 0x2E);
        set(&mut t, Attr::Bold, 0x1F);
        set(&mut t, Attr::DblUnderline, 0x71);
        set(&mut t, Attr::Italic, 0x1E);
        set(&mut t, Attr::Redline, 0x34);
        set(&mut t, Attr::Hidden, 0x31);
        t.bold = attr_byte(0x1F);
        t.bold_underline = attr_byte(0x20);
        t.other_combo = attr_byte(0x6F);
        t
    }

    /// Style for text with the given attributes (WP picks the colour of a
    /// single attribute, a special one for bold+underline, and "other
    /// combinations" otherwise).  Real bold/italic/underline typography is
    /// added on top.
    pub fn for_attrs(&self, a: AttrSet) -> Style {
        // tracked changes: insertions green + underline, deletions red + strikeout
        if a.has(Attr::Redline) && a.has(Attr::Strikeout) {
            return Style::new(pal::LRED, self.normal.bg).flags(F_STRIKE);
        }
        if a.has(Attr::Redline) && a.has(Attr::Underline) {
            return Style::new(pal::LGREEN, self.normal.bg).flags(F_UNDER);
        }
        // hidden text (while shown) has a colour of its own only when it
        // has no other attribute
        let hidden = a.has(Attr::Hidden);
        let mut a = a;
        a.set(Attr::Hidden, false);
        let n = a.iter().count();
        let mut s = match n {
            0 if hidden => self.attr[Attr::Hidden as usize],
            0 => self.normal,
            1 => self.attr[a.iter().next().unwrap() as usize],
            2 if a.has(Attr::Bold) && a.has(Attr::Underline) => self.bold_underline,
            _ => self.other_combo,
        };
        if a.has(Attr::Bold) {
            s.flags |= F_BOLD;
        }
        if a.has(Attr::Italic) {
            s.flags |= F_ITALIC;
        }
        if a.has(Attr::Underline) {
            s.flags |= F_UNDER;
        }
        if a.has(Attr::DblUnderline) {
            s.flags |= F_DUNDER;
        }
        if a.has(Attr::Strikeout) {
            s.flags |= F_STRIKE;
        }
        s
    }
}

pub struct Wp {
    /// Doc 1 … Doc 9 (as in 5.1 for Unix; 5.1 for DOS had two).
    pub docs: Vec<Editor>,
    pub cur: usize,
    /// The document Shift-F3 Switch goes back to (never `cur`).
    pub prev: usize,
    /// 5.1: the lines typed for the window over Reveal Codes (Ctrl-F3, 1
    /// with Reveal Codes on); Setup's window size holds when None.
    pub reveal_lines: Option<usize>,
    /// A screen that `hides_reveal` is open.
    pub(crate) reveal_off: std::cell::Cell<bool>,
    /// 6.2: the documents opened so far (a bit each): Reveal Codes is on or
    /// off in each of them, a new one starts as the one before it.
    pub(crate) opened62: u32,
    pub(crate) screens: Vec<Box<dyn Screen>>,
    /// The block last moved or copied (Ctrl-F4): one buffer for all the
    /// documents, as in 5.1, so a block can be retrieved in another one.
    pub block_buffer: Option<Vec<El>>,
    /// Move or Copy waits for Enter ("Move cursor; press Enter to
    /// retrieve."), whatever screen or document is in front (movepend.rs).
    pub move_pending: Option<crate::movepend::What>,
    pub message: Option<String>,
    /// The message `flash` put up last and when: it goes at the next key
    /// or after a few seconds (`expire_message`), as in 5.1.
    flashed: Option<(String, std::time::Instant)>,
    /// How deep `input` is nested (keys fed by menus and other keys).
    input_depth: u32,
    pub quit: bool,
    pub theme: Theme,
    /// Default directory (F5, "=").
    pub cwd: PathBuf,
    pub(crate) home_count: u8,
    /// 5.1 stands in front of the `[Center]` or `[Flsh Rgt]` the line
    /// starts with (ours behind it, here): reached with Home Left, Home Home
    /// Up, Up or Down, or Left from behind the code.  Center or Flush Right
    /// there changes nothing; Right goes behind the code.
    line_home_at: Option<usize>,
    /// 5.1 stands behind that code at this place after Right from in front
    /// of it, while our cursor (which moves as in 2.0.9) is one further:
    /// Left there puts 5.1 in front of the code again.
    line_lag_at: Option<usize>,
    /// Keys handled by the edit screen so far (`edit_input`): a key taken
    /// by a screen without reaching it ends a Home pressed before.
    edit_keys: u32,
    /// Esc repeat value (WP default 8).
    pub repeat_value: u32,
    pub(crate) pending_repeat: Option<u64>,
    /// A long Repeat goes on between the events of the window: the key,
    /// how many times more, and the keys pressed meanwhile (`repeat_on`).
    pub(crate) repeat_rest: Option<(Input, u64, Vec<Input>)>,
    pub last_search: Vec<El>,
    pub last_replace: Vec<El>,
    pub cols: usize,
    pub rows: usize,
    /// Macro playback queue (front = next input).
    pub queue: std::collections::VecDeque<Input>,
    pub macro_dirs: Vec<PathBuf>,
    /// Macro recording (Ctrl-F10): name + recorded inputs.
    pub recording: Option<(String, String, Vec<Input>)>,
    pub keyboard: Option<crate::wpk::Keyboard>,
    pub alternate_keys: bool,
    pub settings: crate::settings::Settings,
    /// The running macro, if any.
    pub macro_vm: Option<Box<crate::wpm::MacroVm>>,
    /// The interpreter of 6.x command macros (its persistent variables stay).
    pub mac6: Option<Box<crate::mac6_vm::Vm>>,
    pub print_copies: u32,
    pub last_backup: std::time::Instant,
    pub timers: crate::history::Timers,
    /// Clickable areas of the last drawn screen.
    pub hits: std::cell::RefCell<Vec<Hit>>,
    drag_from: Option<usize>,
    /// The cell of the last click in Reveal Codes and what stood there (the
    /// codes are drawn anew around the cursor before a second click).
    reveal_click: Option<(usize, usize, HitAction)>,
    /// Ctrl-F3, 1 Window: lines in the top (Doc 1) window when split.
    pub split: Option<usize>,
    /// Window, Tile / Cascade (6.x): 1 = every open document in a window
    /// of its own, one below the other; 2 = the other documents as title
    /// lines above the current one.
    pub tile_mode: u8,
    /// The physical key behind the input being processed (for screens
    /// that assign keys: Setup → Keyboard Layout → Edit).
    pub last_key: Option<crate::keys::KeyIn>,
    /// The List Files screen shown last (folder, pattern, file under the
    /// cursor): F5, F5 shows it again.
    pub last_list: Option<(PathBuf, String, String)>,
    /// `/ss=rows,columns` start-up switch: a fixed text screen of that size.
    pub screen_size: Option<(usize, usize)>,
    /// Help, Coaches: the lesson that is running (coach.rs).
    pub coach: Option<crate::coach::Run>,
    /// Per document: the screens of a footnote, endnote, header, footer or
    /// watermark switched away from (Shift-F3 in it), with the sub-editor
    /// that holds the note's text; empty for the current document and for
    /// every document without one.  Switching back puts them back.
    pub(crate) suspended: Vec<Vec<Box<dyn Screen>>>,
    /// Counts the times the screens were put aside or back by a switch: a
    /// screen whose key did that belongs to the other document.
    switch_gen: u32,
}

/// Does the document have formatting a Markdown file can't hold (fonts,
/// margins, tab settings, columns, headers and footers, pictures, joined
/// cells …)?
fn markdown_loses(doc: &Document) -> bool {
    let typewriter = |f: &FontSpec| f.name.to_lowercase().contains("courier");
    doc.els.iter().chain(doc.initial_codes.iter()).any(|e| match e {
        El::Code(Code::Font(f)) => !typewriter(f),
        El::Code(
            Code::LRMargin { .. } | Code::LineSpacing(_) | Code::TabSet(_) | Code::Center | Code::CenterDot | Code::FlushRight | Code::ColDef { .. } | Code::HeadFoot { .. } | Code::GBox(_) | Code::Join { .. } | Code::TblOpt(_) | Code::CellFmt(_),
        ) => true,
        _ => false,
    })
}

/// Start another program window that takes over one recovery copy.
fn open_recovery_window(file: &Path) -> bool {
    if cfg!(test) {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut c = std::process::Command::new(exe);
    if let Some(cfg) = crate::settings::CONFIG_OVERRIDE.get() {
        c.arg("--config").arg(cfg);
    }
    c.arg("--recover").arg(file).spawn().is_ok()
}

/// What the status line says when another document is asked for while a
/// footnote, header or other sub-editor is open.
pub const SUB_EDITOR_OPEN: &str = "Exit the footnote or header first (F7)";

/// 5.1: Switch from a footnote or header into a document whose own
/// footnote or header is open (the message of 5.1).
pub const BOTH_IN_EDIT: &str = "ERROR: Unable to switch documents while in edit mode";

/// Number of documents that can be open in one window.
pub const NDOCS: usize = 9;

thread_local! {
    /// A window is open: a long Repeat runs in parts, so that Cancel can
    /// stop it (without a window all of it runs at once).
    pub(crate) static REPEAT_IN_STEPS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl Wp {
    /// Is document `k` in use (has text or a name, or a footnote or header
    /// of it waits to be finished)?
    pub fn doc_in_use(&self, k: usize) -> bool {
        !self.docs[k].is_empty() || self.docs[k].path.is_some() || self.suspended.get(k).is_some_and(|s| !s.is_empty())
    }

    /// Make document `k` the current one (Shift-F3, Home 1-9, the list).
    /// True when `k` is now the current document (also when it already
    /// was); false when it does not exist or it cannot be done from the
    /// sub-editor that is open (the message says so): the caller must then
    /// leave the documents alone.
    ///
    /// From a footnote, endnote, header, footer or watermark (and nothing
    /// else open over or under it but menus) the note stays open in its
    /// document, as in 5.1 and 6.2: its screens are put aside with it, the
    /// document's own text goes back to its place, and switching back to
    /// the document opens the note again.  From any other sub-editor the
    /// switch is refused.
    #[must_use = "the switch is refused while a sub-editor is open"]
    pub fn switch_to(&mut self, k: usize) -> bool {
        if k >= self.docs.len() {
            return false;
        }
        if k == self.cur {
            return true;
        }
        // (Reveal Codes as on the screen: of the note, if one is open)
        let r = self.ed_ref().reveal;
        if self.in_sub_editor() {
            if !self.may_suspend() {
                self.flash(crate::subedit::open_msg(self));
                return false;
            }
            // (5.1: not from one note into a document with another one open)
            if !self.suspended[k].is_empty() && !crate::dlg::on() {
                self.flash(BOTH_IN_EDIT);
                return false;
            }
            // (a 5.1 macro's prompt on the screen: its canvas is no menu to drop)
            if self.macro_vm.as_ref().is_some_and(|m| m.canvas_shown()) {
                self.flash(SUB_EDITOR_OPEN);
                return false;
            }
            self.suspend();
        }
        self.prev = self.cur;
        self.cur = k;
        // (5.1: one switch for the program; 6.2: each document its own,
        // both measured)
        let bit = |k: usize| 1u32.checked_shl(k as u32).unwrap_or(0);
        self.opened62 |= bit(self.prev);
        if !crate::dlg::on() || self.opened62 & bit(k) == 0 {
            self.docs[k].reveal = r;
        }
        self.opened62 |= bit(k);
        self.resume();
        self.apply_doc_theme();
        self.after_edit();
        true
    }

    /// Can the sub-editor that is open be put aside by a switch?  One
    /// sub-editor only, of a note, header, footer or watermark, on the
    /// stack (not one handing a key to the edit screen).
    fn may_suspend(&self) -> bool {
        if crate::subedit::handling_key() {
            return false;
        }
        let mut subs = self.screens.iter().filter(|s| s.kind() == ScreenKind::SubEdit);
        matches!((subs.next(), subs.next()), (Some(s), None) if s.sub_edit().is_some_and(|s| s.suspendable()))
    }

    /// Put the screens of the current document aside with its sub-editor;
    /// the document's own text goes back into `docs` (the note's text into
    /// the sub-editor).
    fn suspend(&mut self) {
        let cur = self.cur;
        // (a menu or list over the note, which asked for the switch, goes)
        self.close_menus();
        let mut stack = std::mem::take(&mut self.screens);
        if let Some(s) = stack.iter_mut().find_map(|s| s.sub_edit_mut()) {
            s.trade_doc(&mut self.docs[cur]);
        }
        self.suspended[cur] = stack;
        self.switch_gen = self.switch_gen.wrapping_add(1);
    }

    /// The current document has a sub-editor put aside: back on the screen
    /// with its screens (the menus of the document left go).
    fn resume(&mut self) {
        let k = self.cur;
        if self.suspended[k].is_empty() {
            return;
        }
        let mut stack = std::mem::take(&mut self.suspended[k]);
        if let Some(s) = stack.iter_mut().find_map(|s| s.sub_edit_mut()) {
            s.trade_doc(&mut self.docs[k]);
        }
        self.screens = stack;
        self.switch_gen = self.switch_gen.wrapping_add(1);
    }

    /// The document whose footnote, endnote, header … was switched away
    /// from and waits (the first one), if any.
    pub fn waiting_sub_editor(&self) -> Option<usize> {
        self.suspended.iter().position(|s| !s.is_empty())
    }

    /// Does a footnote, header … of document `k` wait in it (switched away from)?
    pub fn sub_editor_waits_in(&self, k: usize) -> bool {
        self.suspended.get(k).is_some_and(|s| !s.is_empty())
    }

    /// The window's close button: may the program end at once, without a
    /// question?  Not while a document is changed, nor while a footnote,
    /// header or other sub-editor is open or waits in a document (its text
    /// is not in the document yet: `Func::CloseWindow` goes back into it).
    pub fn may_close_at_once(&self) -> bool {
        !self.docs.iter().any(|d| d.modified) && !self.in_sub_editor() && self.waiting_sub_editor().is_none()
    }

    /// Before the program is left: a document whose note or header waits
    /// is made current, the note on the screen, and the message says to
    /// finish it first (true).  Nothing of it is lost or thrown away.
    pub fn refuse_with_waiting_sub_editor(&mut self) -> bool {
        let Some(k) = self.waiting_sub_editor() else { return false };
        if !self.switch_to(k) {
            return true;
        }
        self.flash(SUB_EDITOR_OPEN);
        true
    }

    /// A screen's key did a switch that put screens aside or back: what it
    /// gives back goes over the screens now in front; it itself goes.
    fn after_switching_key(&mut self, out: Outcome) {
        match out {
            Outcome::Replace(n) | Outcome::Push(n) => self.screens.push(n),
            Outcome::Keep | Outcome::Close | Outcome::CloseAll => {}
        }
    }

    /// Is a footnote, header or other sub-editor open?  The current
    /// document (`ed()`) is then its text, the document is kept aside.
    pub fn in_sub_editor(&self) -> bool {
        // (while it hands a key to the edit screen it is off the stack)
        crate::subedit::handling_key() || self.screens.iter().any(|s| s.kind() == ScreenKind::SubEdit)
    }

    /// Before another document is made current, opened, created, closed or
    /// replaced: true (with the message) while a sub-editor is open.
    pub fn refuse_in_sub_editor(&mut self) -> bool {
        if !self.in_sub_editor() {
            return false;
        }
        self.flash(crate::subedit::open_msg(self));
        true
    }

    /// The two documents of the split screen (Ctrl-F3, 1 Window): the
    /// current one and the one Switch goes to, lower number on top.
    pub fn pair(&self) -> (usize, usize) {
        (self.cur.min(self.prev), self.cur.max(self.prev))
    }

    pub fn new(cols: usize, rows: usize) -> Wp {
        Wp {
            docs: (0..NDOCS)
                .map(|_| {
                    let mut e = Editor::new();
                    e.doc.id = new_doc_id();
                    e
                })
                .collect(),
            cur: 0,
            prev: 1,
            reveal_lines: None,
            reveal_off: Default::default(),
            opened62: 0,
            screens: Vec::new(),
            block_buffer: None,
            move_pending: None,
            message: None,
            flashed: None,
            input_depth: 0,
            quit: false,
            theme: Theme::wp_blue(),
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            home_count: 0,
            line_home_at: None,
            line_lag_at: None,
            edit_keys: 0,
            repeat_value: 8,
            pending_repeat: None,
            repeat_rest: None,
            last_search: Vec::new(),
            last_replace: Vec::new(),
            cols,
            rows,
            queue: Default::default(),
            macro_dirs: Vec::new(),
            recording: None,
            keyboard: None,
            alternate_keys: true,
            settings: crate::settings::Settings::default(),
            macro_vm: None,
            mac6: None,
            print_copies: 1,
            last_backup: std::time::Instant::now(),
            timers: Default::default(),
            hits: Default::default(),
            drag_from: None,
            reveal_click: None,
            split: None,
            tile_mode: 0,
            last_key: None,
            last_list: None,
            screen_size: None,
            coach: None,
            suspended: (0..NDOCS).map(|_| Vec::new()).collect(),
            switch_gen: 0,
        }
    }

    /// Offer recovery copies left by a crash or power failure.
    pub fn offer_recoveries(&mut self) {
        let mut list = crate::history::pending_recoveries();
        // (a copy of an empty document without a name, as versions up to
        // 2.0.12 could leave behind: nothing to ask about)
        list.retain(|r| {
            let blank = r.path.is_none() && r.doc.els.is_empty() && r.doc.styles.is_empty();
            if blank {
                crate::history::remove_recovery_file(&r.file);
            }
            !blank
        });
        // keep every copy in the history before asking anything, so no
        // answer (or another crash right now) can lose it
        for r in &list {
            crate::history::record(&r.doc, r.path.as_deref(), "crash");
        }
        let n = list.len();
        for (k, r) in list.into_iter().enumerate().rev() {
            let name = r.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "(unnamed document)".into());
            let (d, t) = crate::filelist::fmt_time(r.when);
            // (several questions one after the other are told apart)
            let of = if n > 1 { format!("{} of {n}: ", k + 1) } else { String::new() };
            let q = format!("Recover {of}{name} (autosaved {d} {t})?");
            self.push(YesNo::new(&q, true, move |wp, yes| {
                if yes {
                    // into an empty document (Doc 1 … 9); if all are in
                    // use, into a new program window of its own
                    if !wp.docs.iter().any(|d| d.is_empty() && d.path.is_none()) {
                        if !crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed) && open_recovery_window(&r.file) {
                            return None; // the new window takes the copy over
                        }
                        wp.flash("All documents are in use — this copy is offered again at the next start");
                        return None;
                    }
                    wp.take_recovered(r.doc.clone(), r.path.clone());
                } else {
                    crate::history::record(&r.doc, r.path.as_deref(), "discarded");
                }
                crate::history::remove_recovery_file(&r.file);
                wp.after_edit();
                None
            }));
        }
    }

    /// A file dropped on the window: retrieve it into the current document
    /// if that is empty, otherwise into the first document not in use.
    pub fn open_dropped(&mut self, p: &Path) {
        // (a long Repeat goes on: its keys are for this text)
        if self.repeat_rest.is_some() {
            return;
        }
        if self.refuse_in_sub_editor() {
            return;
        }
        if !self.screens.is_empty() {
            self.flash("Finish what is on the screen first, then drop the file again");
            return;
        }
        // a settings.txt or startup.txt from somewhere else: offer to put
        // it into the settings folder (or open it as text, as any file)
        let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        let dest = crate::settings::config_dir().join(&name);
        if (name == "settings.txt" || name == "startup.txt") && !crate::history::same_path(p, &dest) {
            let src = p.to_path_buf();
            self.push(MenuLine::new(&["~Copy to the settings folder", "~Open as text"], move |wp, k| {
                if k != 0 {
                    wp.open_dropped_doc(&src);
                    return None;
                }
                if !dest.exists() {
                    wp.install_settings_file(&src, &dest);
                    return None;
                }
                let q = format!("Replace {}?", dest.display());
                Some(YesNo::new(&q, false, move |wp, yes| {
                    if yes {
                        wp.install_settings_file(&src, &dest);
                    }
                    None
                }).names_file() as Box<dyn Screen>)
            }));
            return;
        }
        self.open_dropped_doc(p);
    }

    /// Copy a dropped settings.txt / startup.txt into the settings folder
    /// (made if missing); new settings apply at once.
    fn install_settings_file(&mut self, src: &Path, dest: &Path) {
        let done = dest.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::copy(src, dest));
        match done {
            Err(e) => self.flash(&format!("ERROR: Can't copy to {} — {e}", dest.display())),
            Ok(_) if dest.file_name().is_some_and(|n| n == "startup.txt") => self.flash(&format!("Copied to {} — it applies at the next start", dest.display())),
            Ok(_) => {
                crate::settings::Settings::load().apply(self);
                self.flash(&format!("Settings copied to {}", dest.display()));
            }
        }
    }

    fn open_dropped_doc(&mut self, p: &Path) {
        // (not into a footnote, header … nor into another document while one is open)
        if self.refuse_in_sub_editor() {
            return;
        }
        if self.doc_in_use(self.cur) {
            match (0..self.docs.len()).find(|&k| !self.doc_in_use(k)) {
                Some(k) => {
                    if !self.switch_to(k) {
                        return;
                    }
                }
                None => {
                    self.flash("ERROR: All documents are in use — exit one first (F7)");
                    return;
                }
            }
        }
        self.retrieve(p);
        self.after_edit();
    }

    /// Put a recovered document into the first empty document.
    pub fn take_recovered(&mut self, doc: Document, path: Option<PathBuf>) {
        let slot = (0..self.docs.len()).find(|&k| !self.doc_in_use(k)).unwrap_or(0);
        if slot != self.cur {
            self.prev = self.cur;
        }
        let mut ed = Editor::with_doc(doc, path.clone());
        ed.modified = true;
        ed.settle();
        self.docs[slot] = ed;
        self.cur = slot;
        self.apply_doc_theme();
        crate::history::record(&self.docs[slot].doc, path.as_deref(), "recovered");
        // (the start macro is not given a recovered document)
        crate::note_recovered();
    }

    /// `--recover <file>`: this window was opened for one recovery copy.
    pub fn recover_file(&mut self, f: &Path) {
        match crate::history::read_recovery_file(f) {
            Some(r) => {
                self.take_recovered(r.doc, r.path);
                crate::history::remove_recovery_file(f);
                self.flash("Recovered after a crash — save with F10");
            }
            None => self.flash(&format!("ERROR: Can't read the recovery copy {}", f.display())),
        }
        self.after_edit();
    }

    pub fn printer_name(&self) -> String {
        if !self.settings.printer.is_empty() {
            #[cfg(target_os = "macos")]
            return crate::macprint::shown_name(&self.settings.printer);
            #[cfg(not(target_os = "macos"))]
            return self.settings.printer.clone();
        }
        crate::print::sysprint::default_printer().unwrap_or_else(|| "(no printer)".into())
    }

    /// Let the topmost graphical screen draw pixels.
    pub fn draw_pixels(&self, buf: &mut [u32], w: usize, h: usize, cell_h: usize) -> bool {
        match self.screens.last() {
            Some(s) => s.draw_pixels(self, buf, w, h, cell_h),
            None => false,
        }
    }

    pub fn date_format(&self) -> String {
        self.settings.date_format.clone()
    }

    pub fn set_date_format(&mut self, f: &str) {
        self.settings.date_format = f.to_string();
        let _ = self.settings.save();
    }

    pub fn german_dates(&self) -> bool {
        self.settings.german_dates
    }

    pub fn ed(&mut self) -> &mut Editor {
        &mut self.docs[self.cur]
    }

    pub fn ed_ref(&self) -> &Editor {
        &self.docs[self.cur]
    }

    pub fn flash(&mut self, msg: &str) {
        // Setup, Environment, Beep Options
        let b = self.settings.beep;
        if b[0] && msg.starts_with("ERROR") || b[2] && msg.starts_with("* Not found *") {
            crate::sys::beep();
        }
        self.message = Some(msg.to_string());
        self.flashed = Some((msg.to_string(), std::time::Instant::now()));
    }

    /// The message put up by `flash`, if it is still on the screen and is
    /// news rather than a state or a prompt that waits for an answer.
    pub(crate) fn passing_message(&self) -> Option<&(String, std::time::Instant)> {
        let f = self.flashed.as_ref()?;
        let m = &f.0;
        let state = m.contains("press Enter to retrieve") || m.starts_with("QuickFormat on") || m.contains("Please wait") || m.starts_with("Press Macro Define");
        (self.message.as_ref() == Some(m) && !state).then_some(f)
    }

    /// A flashed message goes away by itself, as in 5.1: after about four
    /// seconds, an error after seven, "* Not found *" after 14 ticks (0.77
    /// seconds, measured on 5.1; issue 33), in the 6.2 interface after three
    /// seconds (6.2 waits for a key there).  The window calls this
    /// on its timer tick (headless runs never do); true when the screen
    /// changed.
    pub fn expire_message(&mut self, now: std::time::Instant) -> bool {
        let Some((m, t)) = self.passing_message() else { return false };
        if now.saturating_duration_since(*t) < message_time(m) {
            return false;
        }
        self.message = None;
        self.flashed = None;
        true
    }

    /// The time of a flashed message counts from now on (the start screen
    /// hid it until now).
    pub(crate) fn message_from_now(&mut self) {
        if let Some(f) = &mut self.flashed {
            f.1 = std::time::Instant::now();
        }
    }

    /// When the flashed message is to go (the window wakes for it).
    pub fn message_due(&self) -> Option<std::time::Instant> {
        self.passing_message().map(|(m, t)| *t + message_time(m))
    }

    pub fn push(&mut self, s: Box<dyn Screen>) {
        self.screens.push(s);
    }

    pub fn has_screens(&self) -> bool {
        !self.screens.is_empty()
    }

    /// Leave all menus, back to the text being edited: the document, or
    /// the sub-editor (header, note, Initial Codes, Delay Codes) that is
    /// open — its screen holds the document and must stay.
    pub fn close_menus(&mut self) {
        let keep = self.screens.iter().rposition(|s| s.kind() == ScreenKind::SubEdit).map_or(0, |k| k + 1);
        // (6.2: each box closed does what its OK does, the top one first)
        if crate::dlg::on() && keep < self.screens.len() {
            let gone: Vec<Box<dyn Screen>> = self.screens.drain(keep..).collect();
            for mut s in gone.into_iter().rev() {
                s.closing(self);
            }
            return;
        }
        self.screens.truncate(keep);
    }

    /// `CloseAll` of a screen for key `i` that leaves the stack at `base`:
    /// in the 6.2 interface F7 in a box over a box with OK comes back to
    /// that box (`Screen::ok_parent`), as in the real 6.2.
    fn exit_back(&self, i: &Input, base: usize) -> bool {
        crate::dlg::on() && *i == Input::Func(Func::Exit) && base > 0 && self.screens.get(base - 1).is_some_and(|s| s.ok_parent())
    }

    /// The home directory (Setup → Location of Files → 7 Documents), if set
    /// and present.  F5 always suggests it.
    pub fn home_dir(&self) -> Option<PathBuf> {
        self.settings.default_dir.clone().filter(|d| d.is_dir())
    }

    pub fn resolve_path(&self, s: &str) -> PathBuf {
        let s = s.trim().trim_matches('"');
        let p = Path::new(s);
        if p.is_absolute() || s.starts_with("\\\\") || s.starts_with("//") {
            p.to_path_buf()
        } else {
            self.cwd.join(p)
        }
    }

    /// Process one input (from the keyboard or a macro).
    pub fn input(&mut self, i: Input) {
        // (a long Repeat goes on: Cancel or Esc stops it, other keys wait)
        if let Some((_, _, wait)) = self.repeat_rest.as_mut() {
            if matches!(i, Input::Func(Func::Cancel | Func::Esc)) {
                let wait = std::mem::take(wait);
                self.repeat_rest = None;
                self.message = None;
                // (the keys pressed before Cancel are not lost)
                for i in wait {
                    self.input(i);
                }
            } else {
                wait.push(i);
            }
            return;
        }
        // a flashed message goes at the next key, whatever the key does
        // (not at the keys a menu or another key feeds in)
        if self.input_depth == 0 && self.passing_message().is_some() {
            self.message = None;
            self.flashed = None;
        }
        self.input_depth += 1;
        self.note_reveal();
        self.input_nested(i);
        self.input_depth -= 1;
        self.reveal_back();
        // (the last block, for the macros' ReselectLastBlock)
        self.ed().note_block();
        crate::newversion::after_key(self);
    }

    fn input_nested(&mut self, i: Input) {
        // (a running coach has four keys of its own)
        if crate::coach::key(self, &i) {
            return;
        }
        // (a graphics box picked with the mouse: Esc, Del)
        if crate::gfxmouse::key(self, &i) {
            return;
        }
        // (Help over a menu or box)
        if crate::help_ctx::key(self, &i) {
            return;
        }
        // (table cells: locked cells, number types, formula recognition)
        let guard = crate::math::before_key(self);
        // (a collapsed outline: the cursor stays out of what is folded away)
        let moved = crate::outline::is_move(self, &i);
        // (recording 6.x command macros: what the key did becomes a command)
        let rec = crate::mac6_ui::rec_before(self, &i);
        let key = rec.is_some().then(|| i.clone());
        self.input_inner(i);
        if let Some(k) = key {
            crate::mac6_ui::rec_after(self, rec, &k);
        }
        crate::math::after_key(self, guard);
        crate::outline::after_key(self, moved);
        // (Table Edit of 6.2 shows the table from the top of the screen)
        crate::tables::table62::hold_view(self);
        crate::tables::tblcells::tidy(self);
        // keep the view in place after anything (a retrieved file, a closed
        // screen, a font change…), not just after typing; the same in a
        // footnote, header or other text open in its editor with no menu
        // over it (Block, Shift-F3, 1 Uppercase showed only at the next key)
        if self.screens.is_empty() || self.screens.last().is_some_and(|s| s.sub_edit().is_some()) {
            crate::comments::sync(self);
            let rows = self.doc_rows();
            let cols = self.doc_cols() as i32;
            let e = self.ed();
            e.ensure_layout();
            scroll_into_view(e, rows, cols);
        }
    }

    fn input_inner(&mut self, i: Input) {
        if let Some((_, _, rec)) = &mut self.recording {
            if i != Input::Func(Func::MacroDefine) {
                rec.push(i.clone());
            }
        }
        // 5.1: Ctrl-F10 in a menu while a macro is being recorded ends the
        // recording, and the menu stays (measured)
        if i == Input::Func(Func::MacroDefine) && self.recording.is_some() && !self.screens.is_empty() && !crate::dlg::on() {
            crate::macros::define_toggle(self);
            return;
        }
        // Esc repeat count handling
        if let Some(n) = self.pending_repeat.take() {
            match &i {
                Input::Char(c) if c.is_ascii_digit() && self.screens.is_empty() => {
                    let d = u64::from(c.to_digit(10).unwrap());
                    self.pending_repeat = Some(if n == u64::MAX { d } else { n.wrapping_mul(10).wrapping_add(d) });
                    self.message = Some(format!("Repeat Value = {}", self.pending_repeat.unwrap()));
                    return;
                }
                Input::Func(Func::Cancel) => {
                    self.message = None;
                    return;
                }
                Input::Func(Func::Enter) => {
                    self.message = None;
                    return;
                }
                _ => {
                    self.message = None;
                    // (5.1 takes any number of digits and counts with the low
                    // 16 bits: 99999 a's are 34463, 65536 none; measured in
                    // round 2.0.14, runs MSrp and MSrp2)
                    let count = if n == u64::MAX { u64::from(self.repeat_value.min(65_535)) } else { n & 0xFFFF };
                    let steps = REPEAT_IN_STEPS.with(|s| s.get()) && self.input_depth == 1 && self.recording.is_none() && !crate::mac6_ui::recording(self) && !crate::wpm::is_running(self) && !crate::mac6_vm::is_running(self);
                    let from = std::time::Instant::now();
                    for k in 1..=count {
                        self.input_one(i.clone());
                        if self.quit {
                            break;
                        }
                        if steps && k < count && from.elapsed() > std::time::Duration::from_millis(100) {
                            self.repeat_rest = Some((i, count - k, vec![]));
                            self.message = Some(format!("Repeat: {} left. Cancel stops it.", count - k));
                            break;
                        }
                    }
                    return;
                }
            }
        }
        self.input_one(i);
    }

    /// The next part of a long Repeat (from the loop of the window); true:
    /// there was one.
    pub(crate) fn repeat_on(&mut self) -> bool {
        let Some((key, left, mut wait)) = self.repeat_rest.take() else { return false };
        self.pending_repeat = Some(left);
        self.input(key);
        if let Some((_, _, w)) = self.repeat_rest.as_mut() {
            *w = wait;
        } else {
            for i in wait.drain(..) {
                self.input(i);
            }
        }
        true
    }

    fn input_one(&mut self, i: Input) {
        // (Move or Copy waiting: Enter retrieves, Cancel ends it, on any editing screen)
        if crate::movepend::key(self, &i) {
            self.home_count = 0;
            return;
        }
        // (Switch in a footnote or header: the note stays open in its document)
        if crate::subedit::switch_key(self, &i) {
            self.home_count = 0;
            return;
        }
        // a key a screen takes without the edit screen: a Home before it is
        // over (Home, F10 in a note, then 2, is no Home 2)
        let edits = self.edit_keys;
        self.input_screen(i);
        if self.edit_keys == edits {
            self.home_count = 0;
        }
    }

    fn input_screen(&mut self, i: Input) {
        if let Some(mut top) = self.screens.pop() {
            // Screens pushed by the handler itself stay on top of it.
            let base = self.screens.len();
            let switches = self.switch_gen;
            crate::screens::ALT_IN_MENU.with(|a| a.set(None));
            let out = top.input(self, &i);
            let alt = crate::screens::ALT_IN_MENU.with(|a| a.take()).filter(|_| matches!(i, Input::Func(Func::AltLetter(_))));
            if switches != self.switch_gen {
                return self.after_switching_key(out);
            }
            let base = base.min(self.screens.len());
            match out {
                Outcome::Keep => self.screens.insert(base, top),
                Outcome::Close => {}
                Outcome::CloseAll if self.exit_back(&i, base) => {}
                Outcome::CloseAll => self.close_menus(),
                Outcome::Replace(n) => self.screens.insert(base, n),
                Outcome::Push(n) => {
                    self.screens.insert(base, top);
                    self.screens.insert(base + 1, n);
                }
            }
            // 5.1: an Alt-letter in a menu plays its macro there (its keys go
            // to the menu); without one, the error and the menu stays
            // (measured).  Not from a playing macro: as 2.0.10, nothing.
            if let Some(c) = alt.filter(|_| !crate::wtools::macro_playing(self)) {
                let name = format!("ALT{}", c.to_ascii_uppercase());
                if crate::macros::find_macro(self, &name).is_some() {
                    crate::macros::run_named(self, &name);
                } else {
                    self.flash(&format!("ERROR: File not found -- {name}.WPM"));
                }
            }
            return;
        }
        self.message = None;
        self.edit_input(i);
    }

    // ------------------------------------------------------- edit screen

    /// Apply an attribute to the blocked text.  With Setup, Environment,
    /// "Leave Block On" the block stays on for the next attribute.
    pub fn attr_block(&mut self, a: Attr) {
        let range = self.ed_ref().block_range();
        let stays = self.settings.block_stays;
        self.ed().attr_block_to(a, stays);
        self.keep_block(range);
    }

    /// After formatting the block `range` (now turned off): turn it on
    /// again if the Setup option says so.  The cursor is where the
    /// operation left it, at or behind the end of the text.
    pub fn keep_block(&mut self, range: Option<(usize, usize)>) {
        if !self.settings.block_stays {
            return;
        }
        if let Some((s, _)) = range {
            let e = self.ed();
            if e.block_anchor.is_none() && s < e.cursor {
                e.block_anchor = Some(s);
                e.block_kept = true;
            }
        }
    }

    /// A Ctrl-letter key of 6.2 on the edit screen (Setup, Work Like,
    /// Ctrl-Letter Keys): what the menu item with this key does.
    /// A key of 6.2 that 5.1 does not have: F3 Switch To, Ctrl-F5
    /// Outline, Ctrl-F11 Tab Set, Alt-F11 Table Edit, Shift-F12 Bookmark,
    /// Ctrl-F12 Save, Alt-F12 Envelope.  Each does what its item of the
    /// menu bar does.
    fn key62(&mut self, code: u16) {
        use crate::keys::*;
        let keys = |wp: &mut Wp, keys: &[Input]| {
            for k in keys {
                wp.input_one(k.clone());
            }
        };
        let c = Input::Char;
        let f = Input::Func;
        match code {
            K62_SWITCH_TO => crate::doclist::open(self),
            K62_OUTLINE => self.push(crate::styles_ui::outline_menu()),
            K62_TAB_SET => keys(self, &[f(Func::Format), c('1'), c('t')]),
            K62_TABLE_EDIT => {
                let e = self.ed_ref();
                if crate::tables::table_at(&e.doc.els, e.cursor).is_some() {
                    // (Alt-F7 opens the box Columns/Tables in a table too)
                    self.push(Box::new(crate::tables::TableEdit::default()));
                } else {
                    keys(self, &[f(Func::ColumnsTable), c('2'), c('2')]);
                }
            }
            K62_BOOKMARK => keys(self, &[f(Func::MarkText), c('b')]),
            K62_ENVELOPE => crate::envelope::menu(self),
            K62_SAVE => self.save_now(),
            _ => {}
        }
    }

    /// Save (Ctrl-F12 of 6.2): a document with a name is written at once
    /// (asked first only when the file was changed elsewhere or cannot
    /// hold everything); without a name the box Save Document.
    pub fn save_now(&mut self) {
        // (in a footnote or header: a block is saved, else nothing)
        if crate::subedit::note_in_front(self) {
            return self.save_flow(false);
        }
        let Some(p) = self.ed_ref().path.clone() else { return self.save_flow(false) };
        if crate::summary62::before_save(self, false) {
            return;
        }
        if self.save_would_lose(&p) {
            if let Some(n) = self.save_to(p, false) {
                self.push(n);
            }
            return;
        }
        self.do_save(&p);
    }

    /// Would saving the document at once into its own file `p` lose
    /// something: the file was changed elsewhere since it was opened here,
    /// or its format cannot hold everything?  Also when it is read-only
    /// (`save_to` then refuses it).
    pub(crate) fn save_would_lose(&self, p: &Path) -> bool {
        p.exists() && (fileio::read_only(p) || crate::history::file_stamp(p) != self.ed_ref().disk_stamp || format_loss(p, &self.ed_ref().doc, true).is_some())
    }

    pub(crate) fn shortcut62(&mut self, c: char) {
        let block = self.ed_ref().block_anchor.is_some();
        let keys = |wp: &mut Wp, keys: &[Input]| {
            for k in keys {
                wp.input_one(k.clone());
            }
        };
        match c {
            'B' => crate::menus::apply_attr(self, Attr::Bold),
            'I' => crate::menus::apply_attr(self, Attr::Italic),
            'U' => crate::menus::apply_attr(self, Attr::Underline),
            'N' if !block => {
                crate::menus::normal_attrs(self);
                self.after_edit();
            }
            // Cut and Copy work on the Block; Paste brings back what was cut or copied last
            // (5.1's Move then waits for Enter to retrieve; 6.2's Cut and Copy do not)
            // (the 6.2 interface: the actions of its box Move Block, its Paste button)
            'X' | 'C' if block && crate::dlg::on() => {
                if c == 'X' { crate::move62::cut(self) } else { crate::move62::copy(self) }
                self.flash(if c == 'X' { "Cut: Ctrl-V pastes it" } else { "Copied: Ctrl-V pastes it" });
            }
            'V' if !block => crate::move62::paste(self),
            'X' | 'C' if block => {
                keys(self, &[Input::Func(Func::Move), Input::Char('1'), Input::Char(if c == 'X' { '1' } else { '2' }), Input::Func(Func::Cancel)]);
                self.flash(if c == 'X' { "Cut: Ctrl-V pastes it" } else { "Copied: Ctrl-V pastes it" });
            }
            'X' | 'C' => self.flash("Block the text first (Alt-F4 or Shift with a cursor key)"),
            'A' | 'W' => self.push(crate::menus::compose()),
            'R' => self.edit_func(Func::Esc, 0),
            'T' if !block => crate::outline::toggle_item(self),
            'P' if !block => crate::fmtmenu::insert_page_number(self),
            // the next document that is in use (6.2: the next window)
            'Y' => match (1..self.docs.len()).map(|d| (self.cur + d) % self.docs.len()).find(|&k| self.doc_in_use(k)) {
                Some(k) => {
                    let _ = self.switch_to(k);
                }
                None => self.flash("No other document is open"),
            },
            _ => {}
        }
    }

    /// Center or Flush Right pressed right behind its own code (`plain`, or
    /// `dotted`): the code it becomes.  Not where 5.1 stands in front of
    /// the code (`line_home`).
    fn dot_toggle(&self, line_home: Option<usize>, plain: Code, dotted: Code) -> Option<Code> {
        let e = self.ed_ref();
        let prev = e.cursor.checked_sub(1).and_then(|k| e.doc.els.get(k))?;
        if line_home == Some(e.cursor) {
            return None;
        }
        match prev {
            El::Code(c) if *c == plain => Some(dotted),
            El::Code(c) if *c == dotted => Some(plain),
            _ => None,
        }
    }

    /// The cursor stands right behind the `[Center]` or `[Flsh Rgt]` (dotted
    /// or not) its line starts with: 5.1 has a place in front of it, too.
    fn behind_line_start_code(&mut self) -> bool {
        let e = self.ed();
        if e.reveal || e.cursor == 0 || !matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::Center | Code::CenterDot | Code::FlushRight | Code::FlushRightDot))) {
            return false;
        }
        let li = e.cur_line();
        let start = e.layout.lines[li].start.min(e.cursor - 1);
        e.doc.els[start..e.cursor - 1].iter().all(crate::editor::is_invisible)
    }

    /// Where 5.1 stands in front of a code `plain` or `dotted` the line
    /// starts with (`line_home`, or Reveal Codes on: really in front of
    /// it): the cursor goes behind it, and true.
    fn at_own_code(&mut self, line_home: Option<usize>, plain: Code, dotted: Code) -> bool {
        let is = |e: Option<&El>| matches!(e, Some(El::Code(c)) if *c == plain || *c == dotted);
        let e = self.ed();
        if line_home == Some(e.cursor) && e.cursor > 0 && is(e.doc.els.get(e.cursor - 1)) {
            return true;
        }
        if e.reveal && is(e.doc.els.get(e.cursor)) {
            let li = e.cur_line();
            let start = e.layout.lines[li].start.min(e.cursor);
            if e.doc.els[start..e.cursor].iter().all(crate::editor::is_invisible) {
                e.cursor += 1;
                return true;
            }
        }
        false
    }

    pub(crate) fn edit_input(&mut self, i: Input) {
        self.edit_keys = self.edit_keys.wrapping_add(1);
        let Some(i) = crate::aids::before_input(self, i) else {
            self.after_edit();
            return;
        };
        let home = std::mem::replace(&mut self.home_count, 0);
        if !matches!(i, Input::Func(_)) {
            self.line_home_at = None;
            self.line_lag_at = None;
        }
        // the two Block options of 6.2 (Setup, Environment; both off as in 5.1)
        if self.ed_ref().block_anchor.is_some() {
            let kept = std::mem::take(&mut self.ed().block_kept);
            use Func::*;
            let moves = matches!(i, Input::Func(Left | Right | Up | Down | WordLeft | WordRight | Home | End | PgUp | PgDn | ScreenUp | ScreenDown | ParaUp | ParaDown | GoTo));
            if kept && moves {
                // a block left on after formatting ends with the next movement
                self.ed().block_anchor = None;
            } else if self.settings.typing_replaces_block && home == 0 && matches!(i, Input::Char(c) if !c.is_control()) {
                // typing replaces the blocked text (it can be undeleted)
                if self.ed_ref().doc.track {
                    crate::track::delete_block_tracked(self.ed());
                } else {
                    self.ed().delete_block();
                }
            }
        } else {
            self.ed().block_kept = false;
        }
        match i {
            Input::Char(c) => {
                if home > 0 {
                    match c {
                        ' ' => {
                            self.ed().insert_code(Code::HardSpace);
                            return;
                        }
                        '-' => {
                            self.ed().insert_code(Code::HardHyphen);
                            return;
                        }
                        // Home, 1-9: go to that document
                        '1'..='9' if self.ed_ref().block_anchor.is_none() => {
                            let _ = self.switch_to(c as usize - '1' as usize);
                            return;
                        }
                        '/' => {
                            // [/] cancel hyphenation of the next word
                            self.ed().insert_code(Code::Fmt(crate::fmt::Fmt::CancelHyph));
                            self.after_edit();
                            return;
                        }
                        _ => {}
                    }
                }
                if self.ed_ref().block_anchor.is_some() {
                    // With Block on, typing a character extends the block
                    // to its next occurrence ( . ? ! = end of sentence).
                    let e = self.ed();
                    let from = e.cursor;
                    if let Some(i) = e.find(&[El::Ch(c)], from, true, false) {
                        e.cursor = i + 1;
                    }
                } else if crate::math::type_operator(self.ed(), c) {
                    // math operator typed in a math column
                } else if self.ed_ref().doc.track {
                    crate::track::insert_tracked(self.ed(), El::Ch(c));
                } else {
                    self.ed().insert_char(c);
                }
            }
            Input::Func(f) => self.edit_func(f, home),
        }
        self.after_edit();
    }

    pub fn after_edit(&mut self) {
        crate::comments::sync(self);
        let rows = self.doc_rows();
        let cols = self.doc_cols() as i32;
        let e = self.ed();
        // (nothing stays among the codes that start a table)
        e.settle_table_starts();
        e.ensure_layout();
        scroll_into_view(e, rows, cols);
        // (Table Edit of 6.2 keeps its own view of the table, also after
        // what is not a key: a macro step, a resize, a run with --keys)
        crate::tables::table62::keep_view(self);
        crate::fmtmenu::maybe_ask_hyph(self);
    }

    /// Colours of document `k`'s window.
    pub fn theme_for(&self, k: usize) -> Theme {
        match (self.settings.colors.as_str(), k) {
            ("wp", _) => Theme::wp_blue(),
            ("mono", _) => Theme::mono(),
            // the custom set is the same in every document
            ("custom", _) => self.settings.custom.theme(),
            // a colour scheme (Setup: Display, Color Schemes)
            (c, _) if crate::schemes::is_extra(c) => self.settings.scheme.theme(),
            (_, k) if k % 2 == 1 => Theme::hers_doc2(),
            _ => Theme::hers(),
        }
    }

    /// Own RGB values of the 16 colours, when the custom set has any.
    pub fn palette(&self) -> Option<[u32; 16]> {
        let c = if crate::schemes::is_extra(&self.settings.colors) { &self.settings.scheme } else { &self.settings.custom };
        (self.settings.colors == "custom" || crate::schemes::is_extra(&self.settings.colors)).then_some(c).filter(|c| c.palette.iter().any(|p| p.is_some())).map(|c| c.rgb())
    }

    /// Doc 1 and Doc 2 have their own screen colours (her setup); the
    /// further documents alternate between the two.
    pub fn apply_doc_theme(&mut self) {
        self.theme = self.theme_for(self.cur);
        crate::dlg::set_boxes(crate::schemes::boxes(&self.settings));
    }

    /// The window size changed: new grid dimensions.
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.cols = cols;
        self.rows = rows;
        for e in self.docs.iter_mut() {
            e.top_row = e.top_row.min(e.layout.drows.len());
        }
        self.after_edit();
    }

    /// Text lines on one page of the current document (for "fit page").
    pub fn page_lines(&self) -> usize {
        let d = &self.ed_ref().doc;
        let lh = crate::layout::auto_line_height(self.ed_ref().metrics(), &d.init.font).max(1);
        ((d.init.page_height - d.init.top - d.init.bottom).max(lh) / lh) as usize
    }

    /// Rows of the (upper) document window.
    /// The windows of Tile / Cascade: (document, title row, first text
    /// row, text rows), top to bottom; None when the screen is not divided.
    pub fn tiles(&self) -> Option<Vec<(usize, usize, usize, usize)>> {
        // (the windows are frames now, see frames.rs: this only says
        // whether the screen is a desktop of frames)
        crate::frames::active(self).then(Vec::new)
    }

    /// Columns of the document window (a framed window is narrower).
    pub fn doc_cols(&self) -> usize {
        if let Some(a) = crate::comments::area(self) {
            return a.2;
        }
        self.window_cols()
    }

    /// `doc_cols` of the document itself while a comment is on its screen.
    pub(crate) fn window_cols(&self) -> usize {
        crate::frames::inner(self).map_or(self.cols - crate::bbar::side_cols(self), |r| r.2.max(1))
    }

    pub fn doc_rows(&self) -> usize {
        if let Some(a) = crate::comments::area(self) {
            return a.3;
        }
        let top = self.doc_top();
        if let Some(r) = crate::frames::inner(self) {
            return r.3.max(1);
        }
        if self.reveal_shown() {
            return self.rows.saturating_sub(3 + top + self.reveal_foot() + self.reveal_window_rows());
        }
        match self.windows() {
            Some((n, _, _)) if self.cur == self.pair().0 => n,
            Some((_, _, n)) => n,
            None if self.bar_alone() => self.rows - 2 - top,
            None => self.rows - 1 - top - crate::viewbars::rows(self) - crate::bbar::bottom_rows(self),
        }
    }

    /// First screen row of the document (1 or 2 when the menu bar stays visible).
    pub fn doc_top(&self) -> usize {
        crate::menubar::bar_rows(self) + self.button_rows() + self.ribbon_rows() + crate::outline::rows(self) + self.ruler_rows()
    }

    /// View, Ribbon (6.x): a row under the bars that shows justification,
    /// font and size at the cursor; a click opens the menu that sets it.
    pub fn ribbon_rows(&self) -> usize {
        usize::from(self.settings.ribbon && self.split.is_none())
    }

    fn draw_ribbon(&self, g: &mut Grid, row: usize) {
        let (bar, field) = (Style::new(pal::BLACK, pal::LGRAY), Style::new(pal::WHITE, pal::BLUE));
        g.fill_row(row, 0, g.cols, ' ', bar);
        let e = self.ed_ref();
        let fs = e.format_state_at(e.cursor);
        let just = match fs.just {
            Justify::Left => "Left",
            Justify::Center => "Center",
            Justify::Right => "Right",
            Justify::Full => "Full",
            Justify::FullAll => "Full, All",
        };
        let cols = if crate::columns::cursor_edges(e).is_some() { "Columns" } else { "1 Col" };
        let fields = [just.to_string(), fs.font.name.clone(), format!("{}pt", fs.font.size_cpt as f32 / 100.0), "Styles".to_string(), cols.to_string()];
        let mut c = 1;
        for (k, f) in fields.iter().enumerate() {
            if c + f.chars().count() + 5 > g.cols {
                break;
            }
            let end = g.text(c, row, &format!(" {f} ▼ "), field);
            self.hit(row, c, end, HitAction::Input(Input::Func(Func::Other(RIBBON_KEYS + k as u16))));
            c = end + 1;
        }
    }

    /// View, Button Bar (6.x): a row of buttons for the mouse under the
    /// menu bar.
    pub fn button_rows(&self) -> usize {
        crate::bbar::top_rows(self)
    }

    /// The buttons: label and the key each one presses.
    pub const BUTTONS: [(&'static str, Func); 11] = [
        ("Files", Func::List),
        ("Save", Func::Save),
        ("Print", Func::Print),
        ("Font", Func::Font),
        ("Format", Func::Format),
        ("Spell", Func::Spell),
        ("Table", Func::ColumnsTable),
        ("Search", Func::SearchFwd),
        ("Codes", Func::RevealCodes),
        ("Switch", Func::Switch),
        ("Undo", Func::CtrlLetter('Z')),
    ];

    fn draw_button_bar(&self, g: &mut Grid, row: usize) {
        // (the bar in use, see bbar.rs: all eleven buttons of the built-in
        // one fit on 80 columns)
        crate::bbar::draw_row(self, g, row);
    }

    /// View, Ruler (6.x): the tab ruler stays on top of the document
    /// (Reveal Codes has its own).
    pub fn ruler_rows(&self) -> usize {
        usize::from(self.settings.ruler && !self.reveal_shown() && self.split.is_none())
    }

    /// Screen row of the status line below the document window.
    pub fn status_row(&self) -> usize {
        if self.ed_ref().comment_box {
            return self.rows - 1;
        }
        if crate::frames::active(self) {
            return self.rows - 1;
        }
        if self.windows().is_some() && (crate::dlg::on() || self.cur != self.pair().0) {
            return self.rows - 1;
        }
        self.doc_top() + self.doc_rows() + crate::viewbars::rows(self) + crate::bbar::bottom_rows(self)
    }

    /// The two windows of Ctrl-F3, 1 while both are on the screen: the rows
    /// of the upper one, the first row of the lower one and its rows.  In
    /// 5.1 each window has its status line, the upper one's above the tab
    /// ruler between them (measured); the 6.2 interface has one status line
    /// at the bottom.
    pub(crate) fn windows(&self) -> Option<(usize, usize, usize)> {
        let n = self.split.filter(|_| !self.reveal_shown() && !self.reveal_off.get())?;
        let between = if crate::dlg::on() { 1 } else { 2 };
        let low = self.doc_top() + n + between;
        if !crate::dlg::on() && low + 2 > self.rows {
            return None;
        }
        Some((n, low, self.rows.saturating_sub(low + 1)))
    }

    /// 5.1: a window one line shorter than the screen: the current document
    /// alone, and the tab ruler on the bottom line (measured).
    fn bar_alone(&self) -> bool {
        !crate::dlg::on() && self.split.is_some() && !self.reveal_shown() && !self.reveal_off.get() && self.windows().is_none()
    }

    /// 5.1, Up and Down at "Number of lines in this window:": the bar moves
    /// a line at once, from its last place round to the first one, and back
    /// (measured).
    pub(crate) fn move_window_bar(&mut self, up: bool) {
        let full = self.rows.saturating_sub(1 + self.doc_top());
        if full < 7 {
            return;
        }
        let now = self.doc_rows();
        if self.reveal_shown() {
            let most = full - 4;
            self.set_window(if up { if now <= 2 { most } else { now - 1 } } else if now >= most { 2 } else { now + 1 });
            return;
        }
        // the places of the bar by the lines above it: 2 to full - 4, the
        // bottom line, none
        let low = self.windows().is_some() && self.cur != self.pair().0;
        let above = if low { full - 2 - now } else { now };
        let to = match (above, up) {
            (a, true) if a <= 2 => full,
            (a, false) if a >= full => 2,
            (a, true) if a == full - 1 => full - 4,
            (a, false) if a >= full - 4 && a < full - 1 => full - 1,
            (a, true) => a - 1,
            (a, false) => a + 1,
        };
        self.set_window(if self.cur != self.pair().0 && to <= full - 4 { full - 2 - to } else { to });
    }

    /// Ctrl-F3, 1 Window: "Number of lines in this window:" — split or
    /// restore the screen.
    pub fn set_window(&mut self, lines: usize) {
        // (5.1 with Reveal Codes on: the line between the text and the
        // codes, until Setup sets the window size again; 0, or more than
        // fit: the smallest Reveal Codes window, as measured)
        if self.reveal_shown() && !crate::dlg::on() {
            self.reveal_lines = Some(if lines == 0 { usize::MAX } else { lines.max(2) });
            self.after_edit();
            return;
        }
        let full = self.rows - 1;
        if crate::dlg::on() {
            self.split = if lines == 0 || lines >= full - 2 { None } else { Some(lines.max(2)) };
            if self.split.is_some() && self.cur == self.pair().1 {
                // the number refers to the current (lower) window
                self.split = Some(full.saturating_sub(lines + 1).max(2));
            }
        } else {
            // (5.1, measured on 25 lines: 2 to 20 lines, the other window
            // has the rest; 21 to 23 the bar alone on the bottom line; 24
            // or more, or 0: one window)
            let full = full.saturating_sub(self.doc_top());
            self.split = if lines == 0 || lines >= full || full < 7 {
                None
            } else if lines > full - 4 {
                Some(full - 1)
            } else if self.cur == self.pair().1 {
                Some(full - 2 - lines.max(2))
            } else {
                Some(lines.max(2))
            };
        }
        let (a, b) = self.pair();
        for k in [a, b] {
            let cur = self.cur;
            self.cur = k;
            self.after_edit();
            self.cur = cur;
        }
    }

    /// The Reveal Codes window is on the screen.
    pub fn reveal_shown(&self) -> bool {
        self.ed_ref().reveal && !self.reveal_off.get()
    }

    /// 5.1: the blank line between the codes and "Press Reveal Codes to
    /// restore screen" on the bottom line (not on a very low screen).
    fn reveal_foot(&self) -> usize {
        usize::from(!crate::dlg::on() && self.rows >= self.doc_top() + 7)
    }

    /// Row of the one-line menus and prompts: the bottom line; 5.1 with
    /// Reveal Codes on, or in the upper one of two windows, shows them over
    /// the status line of the text (measured).
    pub fn prompt_row(&self) -> usize {
        let last = self.rows - 1;
        if crate::dlg::on() || !(self.reveal_shown() || self.split.is_some()) || self.screens.iter().any(|s| s.full_screen()) {
            return last;
        }
        self.status_row().min(last)
    }

    /// Is the Reveal Codes window (or the second window) put away by what
    /// is open now?
    fn note_reveal(&self) {
        self.reveal_off.set(!crate::dlg::on() && self.screens.iter().any(|s| s.hides_reveal()));
    }

    /// `note_reveal` after a key: where the window of the codes comes back
    /// (Table Edit was left), the text has fewer lines, and the cursor stays
    /// among them.
    fn reveal_back(&mut self) {
        let off = self.reveal_off.get();
        self.note_reveal();
        if off && self.reveal_shown() {
            let (rows, cols) = (self.doc_rows(), self.doc_cols() as i32);
            let e = self.ed();
            e.ensure_layout();
            scroll_into_view(e, rows.max(1), cols);
        }
    }

    /// Setup → Display → Reveal Codes Window Size (WP default 10 on 25 lines).
    pub fn reveal_window_rows(&self) -> usize {
        if !crate::dlg::on() {
            // (5.1 leaves the text two lines)
            let most = self.rows.saturating_sub(6 + self.doc_top()).max(1);
            if let Some(n) = self.reveal_lines {
                return self.rows.saturating_sub(4 + self.doc_top()).saturating_sub(n).clamp(1, most);
            }
            let n = if self.settings.reveal_pct > 0 { (self.settings.reveal_pct * self.rows + 50) / 100 } else { self.settings.reveal_rows * self.rows / 25 };
            return n.clamp(1, most);
        }
        // (a Window Percentage typed in 6.2 as it was typed)
        let n = if self.settings.reveal_pct > 0 { (self.settings.reveal_pct * self.rows + 50) / 100 } else { self.settings.reveal_rows * self.rows / 25 };
        n.clamp(1, self.rows.saturating_sub(6).max(1))
    }

    /// A new, empty document with the default initial codes.
    pub fn fresh_editor(&self) -> Editor {
        let mut e = Editor::new();
        e.doc.id = new_doc_id();
        e.doc.initial_codes = self.settings.initial_code_els();
        e.doc.init.font = self.settings.font.new_doc_font();
        e.doc.init.justify = crate::compat::new_doc_justify(&self.settings);
        e.relayout();
        e
    }

    /// Timed backup (Setup → Environment → Backup): every N minutes write
    /// modified documents to the backup directory as WP{WP}.BK1 / .BK2.
    pub fn maybe_backup(&mut self) {
        // while a footnote/header/comment is being edited, docs[cur] holds
        // that text; the document's own text is kept by the (first)
        // sub-editor: it takes its place meanwhile, so that the copies are
        // of the document (a footnote waiting in another document keeps
        // only the note's text: `docs` has that document's own)
        // (nothing is due: the open files are told, nothing traded)
        if !self.backup_due() {
            // (the current document's name: kept by the first sub-editor while one is open)
            let held = self.screens.iter().find_map(|s| s.sub_edit()).map(|s| s.doc_path());
            let paths = self.docs.iter().enumerate().filter_map(|(k, e)| if k == self.cur { held.clone().unwrap_or_else(|| e.path.clone()) } else { e.path.clone() }).collect();
            crate::history::note_open_files(paths);
            return;
        }
        let cur = self.cur;
        // The sub-editors on the stack, outermost first: the first keeps
        // the document's editor, each other one the text of the one below
        // it, and `docs[cur]` is the innermost one's.  What belongs to the
        // whole document (styles, initial codes, summary, password …) is
        // as the innermost of those that are part of the document has it,
        // counting from the document up to the first that is apart (Setup's
        // Initial Codes, an envelope, the macro editor hold none of it).
        let subs: Vec<usize> = self.screens.iter().enumerate().filter(|(_, s)| s.sub_edit().is_some()).map(|(k, _)| k).collect();
        let attached = subs.iter().take_while(|&&k| self.screens[k].sub_edit().is_some_and(|s| !s.is_apart())).count();
        let traded = subs.first().is_some_and(|&k| self.screens[k].sub_edit_mut().is_some_and(|s| s.swap_saved(&mut self.docs[cur])));
        if traded && attached > 0 {
            // (the innermost attached one: the text kept by the next
            // sub-editor; the innermost of all is now in the first one)
            let at = if attached == subs.len() { subs[0] } else { subs[attached] };
            if let Some(from) = self.screens[at].sub_edit().and_then(|s| s.saved_doc()) {
                crate::subedit::share(from, &mut self.docs[cur].doc);
            }
        }
        self.backup_copies(traded);
        if traded {
            if let Some(s) = self.screens[subs[0]].sub_edit_mut() {
                s.swap_saved(&mut self.docs[cur]);
            }
        }
    }

    /// Is one of the timed copies due (crash recovery, autosave, backup)?
    fn backup_due(&self) -> bool {
        let (am, bm) = (self.settings.autosave_minutes, self.settings.backup_minutes);
        self.timers.last_recovery.elapsed() >= crate::history::RECOVERY_EVERY
            || (am > 0 && self.timers.last_autosave.elapsed() >= std::time::Duration::from_secs(am as u64 * 60))
            || (bm > 0 && self.last_backup.elapsed() >= std::time::Duration::from_secs(bm as u64 * 60))
    }

    /// `maybe_backup`; `traded`: the current document is its own text
    /// although a sub-editor is open.
    fn backup_copies(&mut self, traded: bool) {
        // tell other windows which files are open here
        crate::history::note_open_files(self.docs.iter().filter_map(|e| e.path.clone()).collect());
        let sub = !traded && self.screens.iter().any(|s| s.kind() == ScreenKind::SubEdit);
        // crash-recovery copies every 30 s while there are unsaved changes
        if self.timers.last_recovery.elapsed() >= crate::history::RECOVERY_EVERY {
            self.timers.last_recovery = std::time::Instant::now();
            let mut failed = None;
            let fresh = crate::history::fingerprint(&self.fresh_editor().doc);
            for k in 0..self.docs.len() {
                if sub && k == self.cur {
                    continue;
                }
                let e = &mut self.docs[k];
                let fp = crate::history::fingerprint(&e.doc);
                // an empty document as new has nothing to recover (what it
                // held before was deleted)
                if e.is_empty() && e.path.is_none() && fp == fresh {
                    e.clean_fp = Some(fp);
                    crate::history::clear_recovery(e, k);
                    continue;
                }
                // safety net: the text changed although nothing marked it
                match e.clean_fp {
                    None if !e.modified => e.clean_fp = Some(fp),
                    Some(c) if !e.modified && c != fp => e.modified = true,
                    _ => {}
                }
                if e.modified {
                    if let Err(err) = crate::history::write_recovery(e, k) {
                        failed = Some(err);
                    }
                }
            }
            match failed {
                Some(err) if !self.timers.recovery_warned => {
                    self.timers.recovery_warned = true;
                    self.flash(&format!("WARNING: Can't write the crash-recovery copy ({err}) — save with F10"));
                }
                Some(_) => {}
                None => self.timers.recovery_warned = false,
            }
        }
        // Autosave: named Word documents to their own file; documents
        // without a name to a BSW-Unsaved file; anything else (and Word
        // files that can't be written) into the revision history.
        let am = self.settings.autosave_minutes;
        if am > 0 && self.timers.last_autosave.elapsed() >= std::time::Duration::from_secs(am as u64 * 60) {
            self.timers.last_autosave = std::time::Instant::now();
            let quiet = !self.screens.is_empty();
            for k in 0..self.docs.len() {
                if sub && k == self.cur {
                    continue;
                }
                let e = &self.docs[k];
                if !e.modified || e.is_empty() {
                    continue;
                }
                let Some(p) = e.path.clone() else {
                    self.autosave_unnamed(k);
                    continue;
                };
                // Word and Markdown files are autosaved to their own file
                let is_docx = p.extension().is_some_and(|x| ["docx", "md", "markdown"].iter().any(|k| x.eq_ignore_ascii_case(k)));
                if !is_docx {
                    // .txt, .doc, .wpd …: keep the text, don't touch the file
                    crate::history::record(&self.docs[k].doc, Some(&p), "unsaved");
                    continue;
                }
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                // Never write over a version that is newer than ours (saved
                // by another window or program, or a recovered copy): only
                // F10 may do that, after asking.
                let on_disk = crate::history::file_stamp(&p);
                if on_disk != e.disk_stamp {
                    crate::history::record(&self.docs[k].doc, Some(&p), "unsaved");
                    if !e.save_warned {
                        self.docs[k].save_warned = true;
                        self.flash(&format!("Note: {name} is not autosaved (the file on disk differs). Save with F10."));
                    }
                    continue;
                }
                match fileio::save(&p, &e.doc) {
                    Ok(()) => {
                        crate::history::record(&self.docs[k].doc, Some(&p), "autosave");
                        crate::history::clear_recovery(&self.docs[k], k);
                        let fp = crate::history::fingerprint(&self.docs[k].doc);
                        let e = &mut self.docs[k];
                        e.modified = false;
                        e.save_warned = false;
                        e.disk_stamp = crate::history::file_stamp(&p);
                        e.clean_fp = Some(fp);
                        if k == self.cur && !quiet {
                            self.flash("* Autosaved *");
                        }
                    }
                    Err(err) => {
                        crate::history::record(&self.docs[k].doc, Some(&p), "unsaved");
                        if !self.docs[k].save_warned {
                            self.docs[k].save_warned = true;
                            self.flash(&format!("ERROR: Autosave of {name} failed — {err}. Save with F10."));
                        }
                    }
                }
            }
        }
        let mins = self.settings.backup_minutes;
        if mins == 0 {
            return;
        }
        if self.last_backup.elapsed() < std::time::Duration::from_secs(mins as u64 * 60) {
            return;
        }
        self.last_backup = std::time::Instant::now();
        let dir = self.settings.backup_dir();
        let _ = std::fs::create_dir_all(&dir);
        for (k, e) in self.docs.iter().enumerate() {
            if sub && k == self.cur {
                continue;
            }
            if e.modified {
                let p = dir.join(format!("BSW51.BK{}.docx", k + 1));
                let _ = fileio::save(&p, &e.doc);
            }
        }
    }

    /// Where autosave files of never-named documents go: the home
    /// directory, or the Documents folder.
    pub fn unsaved_base(&self) -> Option<PathBuf> {
        #[cfg(test)]
        {
            return Some(crate::settings::config_dir());
        }
        // (a headless run writes nothing into the user's Documents)
        #[cfg(not(test))]
        if crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed) {
            return Some(crate::settings::config_dir());
        }
        #[cfg(not(test))]
        self.home_dir().or_else(crate::sys::documents_dir)
    }

    /// Autosave a never-named document to its BSW-Unsaved-….docx file (it
    /// still counts as unsaved: F7 asks for a name as usual).
    fn autosave_unnamed(&mut self, k: usize) {
        // no file for a blank document (only spaces, returns or codes);
        // none in a run without a window (`batch`)
        if !self.docs[k].has_content() || crate::batch::silent() {
            return;
        }
        let fp = crate::history::fingerprint(&self.docs[k].doc);
        if self.docs[k].unsaved_fp == Some(fp) {
            return;
        }
        crate::history::record(&self.docs[k].doc, None, "autosave");
        let Some(base) = self.unsaved_base() else { return };
        let f = self.docs[k].unsaved_file.clone().unwrap_or_else(|| crate::history::unsaved_file(&base, &self.docs[k].doc.id));
        // (twice: another window may just have removed the empty folder)
        let attempt = || {
            f.parent().map(std::fs::create_dir_all).unwrap_or(Ok(())).and_then(|()| {
                fileio::save(&f, &self.docs[k].doc).map_err(|e| std::io::Error::other(e.to_string()))
            })
        };
        let res = attempt().or_else(|_| attempt());
        let e = &mut self.docs[k];
        match res {
            Ok(()) => {
                e.unsaved_file = Some(f);
                e.unsaved_fp = Some(fp);
                e.save_warned = false;
            }
            Err(err) => {
                if !e.save_warned {
                    e.save_warned = true;
                    self.flash(&format!("ERROR: Can't autosave the unnamed document to {} — {err}", f.display()));
                }
            }
        }
    }

    /// The document got a name or was deliberately dropped: remove the
    /// autosave file it had while it was unnamed.
    pub fn drop_unsaved_file(&mut self, k: usize) {
        let id = self.docs[k].doc.id.clone();
        let f = self.docs[k].unsaved_file.take().or_else(|| self.unsaved_base().map(|b| crate::history::unsaved_file(&b, &id)));
        if let Some(f) = f {
            crate::history::remove_unsaved_file(&f);
        }
        self.docs[k].unsaved_fp = None;
    }

    pub(crate) fn edit_func(&mut self, f: Func, home: u8) {
        use Func::*;
        let line_home = self.line_home_at.take();
        let line_lag = self.line_lag_at.take();
        // Home,Tab / Home,Enter …: hard tabs and [ISRt]
        if home > 0 && self.ed_ref().block_anchor.is_none() {
            if let Some(c) = crate::fmtmenu::home_code(f) {
                self.ed().insert_code(c);
                return;
            }
        }
        match f {
            Home => {
                self.home_count = home + 1;
                return;
            }
            Left => {
                // (the cursor moves as in 2.0.9; where 5.1 would stand in
                // front of the [Center] the line starts with — Home Left,
                // Left pressed behind it, Left after Right from in front of
                // it — only what Center does there follows that)
                let before = self.ed_ref().cursor;
                let pressed_behind = home == 0 && line_home != Some(before) && self.behind_line_start_code();
                let e = self.ed();
                match home {
                    0 => e.left(),
                    1 => {
                        // left edge of screen
                        e.line_start();
                    }
                    2 => e.line_start(),
                    _ => e.line_start_before_codes(),
                }
                let now = self.ed_ref().cursor;
                if (home > 0 || pressed_behind && now == before || home == 0 && line_lag == Some(now)) && self.behind_line_start_code() {
                    self.line_home_at = Some(now);
                }
            }
            Right => {
                let e = self.ed();
                if home > 0 { e.line_end() } else { e.right() }
                if home == 0 && line_home.is_some_and(|p| p + 1 == self.ed_ref().cursor) {
                    self.line_lag_at = line_home;
                }
            }
            Up => {
                let paged = crate::pagemode::active(self);
                let rows = self.doc_rows();
                let e = self.ed();
                match home {
                    0 => e.up(),
                    // (with line spacing: by the rows of the screen)
                    1 if !paged && crate::rowspace::screen_move(e, rows, false) => {}
                    1 => {
                        // top of screen, then up a screen
                        let li = e.cur_line();
                        let top_line = top_line_of(e);
                        if li > top_line {
                            for _ in 0..li - top_line {
                                e.up();
                            }
                        } else {
                            for _ in 0..rows {
                                e.up();
                            }
                        }
                    }
                    2 => e.doc_start(),
                    _ => e.doc_start_before_codes(),
                }
                if self.behind_line_start_code() {
                    self.line_home_at = Some(self.ed_ref().cursor);
                }
            }
            Down => {
                let paged = crate::pagemode::active(self);
                let rows = self.doc_rows();
                let e = self.ed();
                match home {
                    0 => e.down(),
                    1 if !paged && crate::rowspace::screen_move(e, rows, true) => {}
                    1 => {
                        let li = e.cur_line();
                        let bottom = (top_line_of(e) + rows).saturating_sub(1).min(e.layout.lines.len() - 1);
                        if li < bottom {
                            for _ in 0..bottom - li {
                                e.down();
                            }
                        } else {
                            for _ in 0..rows {
                                e.down();
                            }
                        }
                    }
                    _ => e.doc_end(),
                }
                if self.behind_line_start_code() {
                    self.line_home_at = Some(self.ed_ref().cursor);
                }
            }
            ScreenUp => {
                self.edit_func(Up, 1);
                return;
            }
            ScreenDown => {
                self.edit_func(Down, 1);
                return;
            }
            WordLeft => self.ed().word_left(),
            WordRight => self.ed().word_right(),
            ParaUp => self.ed().para_up(),
            ParaDown => self.ed().para_down(),
            End => self.ed().line_end(),
            PgUp => self.ed().page_move(-1),
            PgDn => self.ed().page_move(1),
            GoTo => self.push(goto_prompt()),
            Enter if crate::links::enter_on_link(self) => {}
            Enter if crate::hyper62::enter(self) => {}
            Enter if crate::styles_ui::enter(self) => {}
            Enter => {
                if self.ed().block_anchor.is_some() {
                    // Enter extends block to next HRt
                    self.ed().para_down();
                } else {
                    self.ed().insert_code(Code::HRt);
                }
            }
            HardPage => crate::columns::hard_page(self.ed()),
            Tab if crate::tables::tab_in_table(self.ed(), true) => {}
            Tab if crate::styles_ui::tab(self, true) => {}
            MarRel if crate::styles_ui::tab(self, false) => {}
            MarRel if crate::tables::tab_in_table(self.ed(), false) => {}
            Tab => {
                if self.ed().typeover {
                    self.ed().right();
                } else {
                    self.ed().insert_code(Code::Tab);
                }
            }
            MarRel => self.ed().insert_code(Code::MarRel),
            Indent => self.ed().insert_code(Code::Indent),
            DblIndent => self.ed().insert_code(Code::DblIndent),
            Center => {
                if self.ed().block_anchor.is_some() {
                    self.push(YesNo::new("[Just:Center]?", false, |wp, yes| {
                        if yes {
                            if let Some((s, e)) = wp.ed().block_range() {
                                let ed = wp.ed();
                                let restore = ed.format_state_at(e).just;
                                ed.block_anchor = None;
                                ed.cursor = e;
                                ed.insert_code(Code::Just(restore));
                                ed.cursor = s;
                                ed.insert_code(Code::Just(Justify::Center));
                            }
                        }
                        None
                    }));
                } else if let Some(c) = self.dot_toggle(line_home, Code::Center, Code::CenterDot) {
                    // Shift-F6 right behind [Center]: centred with a dot
                    // leader; once more: plain again (5.1 and 6.2)
                    let e = self.ed();
                    e.snapshot();
                    let k = e.cursor - 1;
                    e.doc.els[k] = El::Code(c);
                    e.dirty();
                } else if self.at_own_code(line_home, Code::Center, Code::CenterDot) {
                    // (in front of the code the line starts with, as 5.1
                    // stands there after Home Left, Right Left, Up or Down,
                    // Reveal Codes on or off: 5.1 changes nothing and the
                    // cursor is behind it, measured)
                } else {
                    self.ed().insert_code(Code::Center);
                }
            }
            FlushRight => {
                if self.ed().block_anchor.is_some() {
                    self.push(YesNo::new("[Just:Right]?", false, |wp, yes| {
                        if yes {
                            if let Some((s, e)) = wp.ed().block_range() {
                                let ed = wp.ed();
                                let restore = ed.format_state_at(e).just;
                                ed.block_anchor = None;
                                ed.cursor = e;
                                ed.insert_code(Code::Just(restore));
                                ed.cursor = s;
                                ed.insert_code(Code::Just(Justify::Right));
                            }
                        }
                        None
                    }));
                } else if let Some(c) = self.dot_toggle(line_home, Code::FlushRight, Code::FlushRightDot) {
                    // Alt-F6 right behind [Flsh Rgt]: with a dot leader;
                    // once more: plain again
                    let e = self.ed();
                    e.snapshot();
                    let k = e.cursor - 1;
                    e.doc.els[k] = El::Code(c);
                    e.dirty();
                } else if self.at_own_code(line_home, Code::FlushRight, Code::FlushRightDot) {
                    // (as Center: nothing changes)
                } else {
                    self.ed().insert_code(Code::FlushRight);
                }
            }
            HardSpace => self.ed().insert_code(Code::HardSpace),
            SoftHyphen => self.ed().insert_code(Code::SoftHyphen),
            Typeover => {
                let e = self.ed();
                e.typeover = !e.typeover;
            }
            Backspace if self.ed_ref().doc.track && home == 0 => {
                let e = self.ed();
                if e.block_anchor.is_some() {
                    crate::track::delete_block_tracked(e);
                } else if let Some(t) = e.backspace_target() {
                    crate::track::delete_tracked(e, t, true);
                }
            }
            Del if self.ed_ref().doc.track && home == 0 => {
                let e = self.ed();
                if e.block_anchor.is_some() {
                    crate::track::delete_block_tracked(e);
                } else if let Some(t) = e.del_target() {
                    crate::track::delete_tracked(e, t, false);
                }
            }
            Backspace => {
                let e = self.ed();
                let over = if home == 0 && e.block_anchor.is_none() { e.attrs_beside(false) } else { None };
                if home > 0 {
                    e.delete_word_left();
                } else if e.block_anchor.is_some() {
                    self.ask_delete_block();
                } else if over == Some(0) {
                } else if let Some(n) = over {
                    // (6.2 asks nothing about attribute codes: what stands
                    // in front of them goes, the cursor rests there)
                    let (c, len) = (e.cursor, e.doc.els.len());
                    e.cursor -= n;
                    self.edit_func(Backspace, 0);
                    if self.ed_ref().doc.els.len() == len {
                        self.ed().cursor = c;
                    } else {
                        self.ed().before_attrs();
                    }
                } else if !e.reveal && e.cursor > 0 && is_invisible(&e.doc.els[e.cursor - 1]) {
                    let i = e.cursor - 1;
                    self.ask_delete_code(i, true);
                } else if e.backspace_target().is_some_and(|t| crate::tables::is_structure(&e.doc.els[t]) || matches!(e.doc.els[t], El::Code(Code::TblDef { .. }))) {
                    let t = e.backspace_target().unwrap();
                    self.ask_delete_code(t, true);
                } else if let Some(t) = e.backspace_target() {
                    if e.typeover && e.doc.els[t].is_char() {
                        // (the editor is told: the screen, Undo and the
                        // layout follow the text)
                        e.snapshot();
                        e.cursor = t;
                        e.doc.els[t] = El::Ch(' ');
                        e.dirty();
                    } else {
                        e.delete_at(t);
                    }
                }
            }
            Del => {
                let e = self.ed();
                let over = if home == 0 && e.block_anchor.is_none() { e.attrs_beside(true) } else { None };
                if home > 0 {
                    e.delete_word_right();
                } else if e.block_anchor.is_some() {
                    self.ask_delete_block();
                } else if over == Some(0) {
                } else if let Some(n) = over {
                    // (6.2 deletes the character behind the attribute codes)
                    let (c, len) = (e.cursor, e.doc.els.len());
                    e.cursor += n;
                    self.edit_func(Del, 0);
                    // (a question, or nothing to delete: where it was)
                    if self.ed_ref().doc.els.len() == len {
                        self.ed().cursor = c;
                    }
                } else if !e.reveal && e.cursor < e.doc.els.len() && is_invisible(&e.doc.els[e.cursor]) {
                    let i = e.cursor;
                    self.ask_delete_code(i, false);
                } else if e.del_target().is_some_and(|t| crate::tables::is_structure(&e.doc.els[t]) || matches!(e.doc.els[t], El::Code(Code::TblDef { .. }))) {
                    let t = e.del_target().unwrap();
                    self.ask_delete_code(t, false);
                } else if let Some(t) = e.del_target() {
                    e.cursor = t;
                    e.delete_at(t);
                }
            }
            DelWord => self.ed().delete_word(),
            DelEol => self.ed().delete_eol(),
            DelEop => self.push(YesNo::new("Delete Remainder of page?", false, |wp, y| {
                if y {
                    wp.ed().delete_eop();
                }
                None
            })),
            Esc => {
                if home == 0 {
                    self.pending_repeat = Some(u64::MAX);
                    self.message = Some(format!("Repeat Value = {}", self.repeat_value));
                }
            }
            Cancel => {
                if self.ed().block_anchor.is_some() {
                    self.ed().block_anchor = None;
                } else {
                    self.open_undelete();
                }
            }
            Bold | Underline => {
                let a = if f == Bold { Attr::Bold } else { Attr::Underline };
                if self.ed().block_anchor.is_some() {
                    self.attr_block(a);
                } else {
                    self.ed().toggle_attr(a);
                }
            }
            Block => {
                let e = self.ed();
                e.block_anchor = if e.block_anchor.is_some() { None } else { Some(e.cursor) };
            }
            // (5.1: the codes of a style and Initial Codes are always shown
            // with their codes, the key does nothing there, measured)
            RevealCodes if !crate::dlg::on() && crate::subedit::style_list_fixed(self) => {}
            RevealCodes => {
                let e = self.ed();
                e.reveal = !e.reveal;
                if !e.reveal {
                    e.reveal_closed();
                }
            }
            // (6.2: Home,F7 is Exit All Docs, as its File menu shows)
            Exit if home > 0 && crate::dlg::on() => crate::menubar::exit_all(self),
            Exit => self.exit_flow(),
            CloseWindow => {
                // Clicking the window's close button: same as F7 per doc,
                // but ending with exit.
                self.exit_flow();
            }
            Save => self.save_flow(false),
            Retrieve => self.retrieve_prompt(),
            List => crate::filelist::open_dir_prompt(self),
            // Home first: extended search, also inside notes, headers …
            SearchFwd | SearchBack if home > 0 => crate::extsearch::prompt(self, f == SearchFwd),
            Replace if home > 0 => crate::extsearch::replace(self),
            SearchFwd => self.search_prompt(true),
            SearchBack => self.search_prompt(false),
            Replace => self.replace_flow(),
            Switch => {
                if self.ed().block_anchor.is_some() {
                    self.push(crate::blockextra::case_menu());
                } else if home > 0 {
                    // Home, Shift-F3: the list of documents
                    crate::doclist::open(self);
                } else {
                    let _ = self.switch_to(self.prev);
                }
            }
            Move => self.move_menu(),
            Font => crate::menus::font_menu(self),
            Format => crate::menus::format_menu(self),
            Setup => crate::menus::setup_menu(self),
            Help => crate::menus::help(self),
            Macro => crate::macros::run_prompt(self),
            MacroDefine if home > 0 => crate::macros::edit_prompt(self),
            MacroDefine => crate::macros::define_toggle(self),
            MenuBar => crate::menubar::open(self, None),
            MacroCommands if self.recording.is_some() => self.push(crate::wpm::macro_commands_menu()),
            MacroCommands => self.push(crate::wpm::assign_var_screen()),
            ItemLeft | ItemRight | ItemUp | ItemDown => self.item_move(f),
            AltHome => {
                self.home_count = home + 1;
                return;
            }
            Keyboard => crate::setup::keyboard_layout(self),
            AltLetter(c) => crate::macros::run_alt(self, c),
            Compose => self.push(crate::menus::compose()),
            DateOutline => crate::menus::date_menu(self),
            Print => crate::menus::print_menu(self),
            Spell => crate::spell::start(self),
            // 6.x: Alt-F1 is the Writing Tools box
            Thesaurus if crate::dlg::on() => crate::menus::writing_tools(self),
            Thesaurus => crate::spell::thesaurus(self),
            Screen => crate::menus::screen_menu(self),
            TextInOut => crate::menus::text_in_out(self),
            MarkText => crate::marktext::menu(self),
            ColumnsTable => crate::fmtbox62::columns_tables(self),
            Style => crate::styles_ui::open_styles(self),
            Graphics => crate::gfxui::graphics_menu(self),
            Footnote => crate::subedit::footnote_menu(self),
            MergeSort => crate::merge::merge_sort_menu(self),
            MergeCodes => crate::merge::merge_codes_menu(self),
            EndField => crate::merge::end_field(self),
            TabAlign => crate::fmtmenu::tab_align(self),
            Shell => crate::shell::menu(self),
            CtrlLetter('Z') => {
                if !self.ed().undo() {
                    self.flash("Nothing to undo");
                }
            }
            // the Ctrl-letter keys of 6.2 (Setup, Work Like)
            CtrlLetter(c @ ('B' | 'I' | 'U' | 'N' | 'C' | 'X' | 'V' | 'A' | 'W' | 'R' | 'T' | 'P' | 'Y')) if crate::compat::is62("shortcuts") => {
                self.shortcut62(c);
                return;
            }
            // Repeat of 6.2 (F3 is Switch To there)
            CtrlLetter('R') if crate::dlg::on() => {
                self.shortcut62('R');
                return;
            }
            // the 5.1 way: ^B, the page number (in text, headers and footers)
            CtrlLetter('B') => self.ed().insert_char('\u{2}'),
            CtrlLetter('Y') => {
                if !self.ed().redo() {
                    self.flash("Nothing to redo");
                }
            }
            // QuickMark of 6.x: Ctrl-Q sets it, Ctrl-F goes back to it
            CtrlLetter('Q') => crate::links::set_quickmark(self),
            CtrlLetter('F') => crate::links::find_quickmark(self),
            // Outline Edit of 6.x (free in 5.1)
            CtrlLetter('O') => crate::outline::edit_mode(self),
            CtrlLetter(_) => {}
            // Shift + cursor key: block while moving; the next plain movement ends the block
            Other(code) if (crate::keys::SEL_KEYS..crate::keys::SEL_KEYS + 9).contains(&code) => {
                let mv = [Left, Right, Up, Down, WordLeft, WordRight, End, PgUp, PgDn][(code - crate::keys::SEL_KEYS) as usize];
                if self.ed_ref().block_anchor.is_none() {
                    let c = self.ed_ref().cursor;
                    self.ed().block_anchor = Some(c);
                }
                self.edit_input(Input::Func(mv));
                let e = self.ed();
                if e.block_anchor == Some(e.cursor) {
                    e.block_anchor = None;
                } else if e.block_anchor.is_some() {
                    e.block_kept = true;
                }
            }
            // a click on the Ribbon: the menu that sets what the field shows
            Other(code) if (RIBBON_KEYS..RIBBON_KEYS + 5).contains(&code) => {
                let font_key = if crate::dlg::on() { '1' } else { '4' };
                let keys: Vec<Input> = match code - RIBBON_KEYS {
                    0 => vec![Input::Func(Format), Input::Char('1'), Input::Char('j')],
                    1 | 2 => vec![Input::Func(Font), Input::Char(font_key)],
                    3 => vec![Input::Func(Style)],
                    _ => vec![Input::Func(ColumnsTable), Input::Char('1')],
                };
                for k in keys {
                    self.input(k);
                }
            }
            // a click on a window's title line in Tile / Cascade
            Other(code) if (TILE_KEYS..TILE_KEYS + 9).contains(&code) => {
                let _ = self.switch_to((code - TILE_KEYS) as usize);
            }
            // the keys of 6.2 that 5.1 does not have (keys::map62)
            Other(code) if crate::keys::name62(code).is_some() => self.key62(code),
            Other(code) if crate::outline::handle(self, code) => {}
            Other(code) if crate::bbar::handle(self, code) => {}
            Other(code) if crate::clipboard::handle(self, code) => {}
            Other(code) if crate::newversion::handle(self, code) => {}
            Other(code) if crate::move62::handle_key(self, code) => {}
            Other(code) => self.flash(&format!("Key {code:#06x} not available yet")),
        }
    }

    /// Alt-arrows: next cell in a table, otherwise word / paragraph.
    fn item_move(&mut self, f: Func) {
        use crate::tables;
        let e = self.ed();
        if let Some(t) = tables::table_at(&e.doc.els, e.cursor) {
            if let Some((r, c)) = t.locate(e.cursor) {
                let (nr, nc) = match f {
                    Func::ItemLeft => (r, c.saturating_sub(1)),
                    Func::ItemRight => (r, c + 1),
                    Func::ItemUp => (r.saturating_sub(1), c),
                    _ => (r + 1, c),
                };
                tables::goto_cell(e, &t, nr, nc);
                return;
            }
        }
        match f {
            Func::ItemLeft => e.word_left(),
            Func::ItemRight => e.word_right(),
            Func::ItemUp => e.para_up(),
            _ => e.para_down(),
        }
    }

    /// Normal view: Backspace/Del ran into a hidden code →
    /// "Delete [BOLD]? No (Yes)".  No just moves past it.
    fn ask_delete_code(&mut self, i: usize, backwards: bool) {
        let El::Code(c) = &self.ed_ref().doc.els[i] else { return };
        if crate::tables::is_structure(&self.ed_ref().doc.els[i]) {
            // table cells/rows can only be changed in Table Edit
            return;
        }
        if let Code::TblDef { .. } = c {
            self.push(YesNo::new("Delete table structure (text remains)?", false, move |wp, yes| {
                if yes {
                    crate::tables::remove_structure(wp.ed(), i);
                    wp.after_edit();
                }
                None
            }));
            return;
        }
        // (5.1 asks nothing on its comment screen: measured)
        if self.ed_ref().comment_box {
            self.ed().delete_at(i);
            return;
        }
        let q = format!("Delete {}?", code_text(c));
        self.push(YesNo::new(&q, false, move |wp, yes| {
            let e = wp.ed();
            if yes {
                e.delete_at(i);
            } else if backwards && e.cursor <= i + 1 {
                e.cursor = i;
            } else if !backwards && e.cursor >= i {
                e.cursor = i + 1;
            }
            // (else 6.2 asked from the other side of attribute codes: the
            // cursor stays there)
            wp.after_edit();
            None
        }));
    }

    fn ask_delete_block(&mut self) {
        self.push(YesNo::new("Delete Block?", false, |wp, y| {
            if y {
                wp.ed().delete_block();
            }
            None
        }));
    }

    fn open_undelete(&mut self) {
        if self.ed_ref().undelete.is_empty() {
            return;
        }
        self.push(Box::new(Undelete { which: 0 }));
    }

    fn move_menu(&mut self) {
        if crate::dlg::on() {
            return crate::move62::open(self); // (the boxes Move and Move Block of 6.2)
        }
        if self.ed_ref().block_anchor.is_some() {
            let m = MenuLine::new(&["~Block", "Tabular ~Column", "~Rectangle"], |wp, k| {
                if k != 0 {
                    return crate::colmove::menu(wp, if k == 1 { crate::colmove::Shape::Column } else { crate::colmove::Shape::Rect });
                }
                Some(MenuLine::new(crate::blockextra::move_items(), |wp, k| {
                    let els = wp.ed_ref().block_els().unwrap_or_default();
                    match k {
                        0 => {
                            wp.ed().delete_block();
                            crate::clipboard::export_block(wp, &els);
                            crate::carry::keep_block(wp, els);
                            crate::movepend::start(wp, crate::movepend::What::Block);
                            None
                        }
                        1 => {
                            wp.ed().block_anchor = None;
                            crate::clipboard::export_block(wp, &els);
                            crate::carry::keep_block(wp, els);
                            crate::movepend::start(wp, crate::movepend::What::Block);
                            None
                        }
                        2 => {
                            wp.ed().delete_block();
                            None
                        }
                        4 => {
                            crate::blockextra::append_clip(wp, &els);
                            None
                        }
                        _ => {
                            wp.ed().block_anchor = None;
                            Some(crate::colmove::append_prompt(els))
                        }
                    }
                })
                .title62("Move") as Box<dyn Screen>)
            });
            self.push(m.prefix("").title62("Move"));
        } else {
            // (5.1 marks the a of Page, measured)
            let m = MenuLine::new(&["~Sentence", "~Paragraph", "P~age", "~Retrieve"], |wp, k| {
                if k == 3 {
                    return Some(MenuLine::new(&["~Block", "Tabular ~Column", "~Rectangle"], |wp, k| {
                        match k {
                            0 => {
                                if let Some(c) = crate::carry::block_for(wp) {
                                    wp.ed().insert_els(&c);
                                }
                            }
                            1 => crate::colmove::retrieve(wp, crate::colmove::Shape::Column),
                            _ => crate::colmove::retrieve(wp, crate::colmove::Shape::Rect),
                        }
                        None
                    })
                    .prefix("Retrieve: ")
                    .title62("Retrieve") as Box<dyn Screen>);
                }
                let e = wp.ed();
                let (s, t) = match k {
                    0 => sentence_bounds(e),
                    1 => para_bounds(e),
                    _ => page_bounds(e),
                };
                e.block_anchor = Some(s);
                e.cursor = t;
                let mut m = MenuLine::new(crate::blockextra::move_items(), |wp, k| {
                    let els = wp.ed_ref().block_els().unwrap_or_default();
                    match k {
                        0 | 1 => {
                            if k == 0 {
                                wp.ed().delete_block();
                            } else {
                                wp.ed().block_anchor = None;
                            }
                            crate::clipboard::export_block(wp, &els);
                            crate::carry::keep_block(wp, els);
                            crate::movepend::start(wp, crate::movepend::What::Block);
                            None
                        }
                        2 => {
                            wp.ed().delete_block();
                            None
                        }
                        4 => {
                            crate::blockextra::append_clip(wp, &els);
                            None
                        }
                        _ => {
                            wp.ed().block_anchor = None;
                            Some(crate::colmove::append_prompt(els))
                        }
                    }
                })
                .title62("Move");
                // (leaving the line: the block goes, the cursor stays at its
                // end, as in 5.1, measured)
                m.on_cancel = Some(Box::new(|wp| {
                    wp.ed().block_anchor = None;
                    None
                }));
                Some(m as Box<dyn Screen>)
            });
            self.push(m.title62("Move"));
        }
    }

    // ---------------------------------------------------------- file flows

    pub fn doc_label(&self) -> String {
        match &self.ed_ref().path {
            Some(p) => p.display().to_string(),
            None => String::new(),
        }
    }

    /// F10 (and the save step of F7).  `then_exit` continues the Exit flow.
    pub fn save_flow(&mut self, then_exit: bool) {
        // In a footnote, endnote, header, footer or watermark: nothing (5.1
        // and 6.2: its text is no document), by any way (F10, Ctrl-F12, the
        // menus, macros); a block is saved as in the text
        if crate::subedit::note_in_front(self) && self.ed_ref().block_anchor.is_none() {
            return;
        }
        if crate::summary62::before_save(self, then_exit) { return; } // (Document Summary Setup: Create Summary on Exit/Save)
        if self.ed_ref().block_anchor.is_some() {
            // Block save: "Block name:"
            let els = self.ed_ref().block_els().unwrap_or_default();
            self.ed().block_anchor = None;
            self.push(Prompt::for_file("Block name:", "", move |wp, s| {
                if let Some(s) = s.filter(|s| !s.trim().is_empty()) {
                    let p = wp.resolve_path(&s);
                    let d = crate::carry::doc_of(&wp.ed_ref().doc, els);
                    if let Err(e) = fileio::save(&p, &d) {
                        wp.flash(&format!("ERROR: {e}"));
                    }
                }
                None
            }));
            return;
        }
        if crate::dlg::on() { return crate::save62::open(self, then_exit); } // (the box Save Document)
        let label = save_label(self.ed_ref().path.as_deref());
        self.save_prompt(&label, then_exit);
    }

    /// "Document to be saved:" of 5.1 with the name `label`.
    fn save_prompt(&mut self, label: &str, then_exit: bool) {
        self.push(crate::fileprompt::FilePrompt::new(Prompt::new("Document to be saved:", label, move |wp, s| {
            let s = s?;
            if s.trim().is_empty() {
                return None;
            }
            let p = fileio::with_default_ext(&wp.resolve_path(&s));
            wp.save_to(p, then_exit)
        }), "save"));
    }

    /// Save into `p` (asked about first when the file is there); `then_exit` continues the Exit flow.
    pub fn save_to(&mut self, p: PathBuf, then_exit: bool) -> Next {
        {
            let wp = self;
            let same = wp.ed_ref().path.as_ref() == Some(&p);
            // (a read-only file: this error and no question, then the name is
            // asked for again, measured on 5.1 and 6.2)
            if fileio::read_only(&p) {
                if crate::dlg::on() {
                    wp.save_flow(then_exit);
                } else {
                    wp.save_prompt(&p.display().to_string(), then_exit);
                }
                wp.flash("ERROR: File creation error — the file is read-only");
                return None;
            }
            if p.exists() {
                // warn when the file was saved by another window or program
                // since it was opened here
                let elsewhere = same && crate::history::file_stamp(&p) != wp.ed_ref().disk_stamp;
                let q = if elsewhere {
                    format!("Replace {}? (it was changed elsewhere since opened here)", p.display())
                } else if let Some(loss) = format_loss(&p, &wp.ed_ref().doc, same) {
                    // a WordPerfect file cannot hold everything: say so before the old file is replaced
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    format!("Replace {name}? ({loss})")
                } else {
                    format!("Replace {}?", p.display())
                };
                let p2 = p.clone();
                let _ = same;
                return Some(YesNo::new(&q, false, move |wp, yes| {
                    if yes {
                        wp.save_and_go_on(&p2, then_exit)
                    } else {
                        // WP asks again for a name
                        wp.save_flow(then_exit);
                        None
                    }
                }).names_file());
            }
            wp.save_and_go_on(&p, then_exit)
        }
    }

    /// Save into `p`, then the question of Exit (`then_exit`).  Not saved:
    /// the message says why and the document stays; 5.1 asks for a name again.
    fn save_and_go_on(&mut self, p: &Path, then_exit: bool) -> Next {
        if self.do_save(p) {
            return if then_exit { self.exit_question() } else { None };
        }
        // (asked again only behind an error that says why: nothing was tried
        // while the text of a note is in front)
        if !crate::dlg::on() && self.message.as_deref().is_some_and(|m| m.starts_with("ERROR")) {
            self.save_prompt(&p.display().to_string(), then_exit);
        }
        None
    }

    /// Save the document into `p`; false: it is not saved (the message says why).
    pub fn do_save(&mut self, p: &Path) -> bool {
        // (never the text of a footnote or header as the document)
        if crate::subedit::note_in_front(self) {
            return false;
        }
        crate::bookmarks::before_save(self);
        self.flash(&format!("Saving {}", p.display()));
        // Saved under another name: from now on a separate document with
        // its own history (and crash-recovery copy).
        let cur = self.cur;
        let old_path = self.ed_ref().path.clone();
        let renamed = old_path.as_deref().is_some_and(|old| !crate::history::same_path(old, p));
        if renamed {
            crate::history::clear_recovery(&self.docs[cur], cur);
            self.ed().doc.id = new_doc_id();
        }
        // (a [Filename] code is saved with the new name)
        self.ed().doc.file_path = p.display().to_string();
        let res = fileio::save(p, &self.ed_ref().doc);
        match res {
            Ok(()) => {
                // its autosave file from the time it had no name has served
                match &old_path {
                    None => self.drop_unsaved_file(cur),
                    Some(old) if renamed && crate::history::is_unsaved_file(old) => crate::history::remove_unsaved_file(old),
                    _ => {}
                }
                let cur = self.cur;
                let e = self.ed();
                e.path = Some(p.to_path_buf());
                e.modified = false;
                if old_path.as_deref() != Some(p) {
                    e.relayout();
                }
                crate::recent::remember(self, p);
                let e = self.ed();
                crate::history::record(&e.doc, Some(p), "save");
                crate::history::clear_recovery(&self.docs[cur], cur);
                let fp = crate::history::fingerprint(&self.docs[cur].doc);
                let e = &mut self.docs[cur];
                e.disk_stamp = crate::history::file_stamp(p);
                e.clean_fp = Some(fp);
                e.save_warned = false;
                self.timers.last_autosave = std::time::Instant::now();
                self.message = None;
                // Markdown has no place for most formatting
                let is_md = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md") || x.eq_ignore_ascii_case("markdown"));
                if is_md && markdown_loses(&self.docs[cur].doc) {
                    self.flash("Note: Markdown keeps text, headings, lists, links, tables; no other formatting");
                }
                // (RTF and OpenDocument have no Delay Codes)
                let lost = crate::borders::format_losses(p, &self.docs[cur].doc);
                if !lost.is_empty() {
                    self.flash(&format!("Saved — not kept: {}", lost.join(", ")));
                }
                // a WordPerfect file cannot hold everything either: say which
                // format was written (it follows the file that was there) and what was left out
                if let Some(v) = fileio::wp_version(p) {
                    let (name, lost) = if v == 5 { ("WordPerfect 5.1", crate::wp5w::report(&self.docs[cur].doc).1) } else { ("WordPerfect 6", crate::fmt_wp6w::report(&self.docs[cur].doc).1) };
                    if lost.is_empty() {
                        self.flash(&format!("Saved in {name} format"));
                    } else {
                        self.flash(&format!("Saved in {name} format — not kept: {}", lost.join(", ")));
                    }
                }
            }
            Err(e) => {
                self.flash(&format!("ERROR: Can't save file — {e}"));
                return false;
            }
        }
        true
    }

    pub fn exit_flow(&mut self) {
        // (the window's close button or a menu in a footnote, header …:
        // the document itself is kept aside by the sub-editor)
        if self.refuse_in_sub_editor() {
            return;
        }
        if self.ed_ref().block_anchor.is_some() {
            self.ed().block_anchor = None;
        }
        if crate::dlg::on() {
            // (the box Document 1 of 6.2)
            let b = crate::exit62::save_question(self);
            return self.push(b);
        }
        let modified = self.ed_ref().modified;
        let q = "Save document?";
        let ask = YesNo::new(q, modified || !self.ed_ref().is_empty(), |wp, yes| {
            if yes {
                wp.save_flow(true);
                None
            } else {
                wp.exit_question()
            }
        });
        // whether the text changed since it was retrieved or saved: 5.1
        // says so when it did not
        self.push(ask.note(if modified { "" } else { "(Text was not modified)" }));
    }

    pub(crate) fn exit_question(&mut self) -> Next {
        if self.refuse_in_sub_editor() {
            return None;
        }
        let others = (0..self.docs.len()).any(|k| k != self.cur && self.doc_in_use(k));
        if crate::dlg::on() {
            return Some(crate::exit62::leave_question(self, others));
        }
        let q = if !others {
            "Exit Blue Screen Writer 51?".to_string()
        } else {
            format!("Exit doc {}?", self.cur + 1)
        };
        Some(YesNo::new(&q, false, move |wp, yes| {
            wp.leave_document(yes);
            None
        }))
    }

    /// The document is left without (more) saving, after F7: `yes` also
    /// leaves the program, or goes on to another document in use; else the
    /// screen is empty for the next document.
    pub(crate) fn leave_document(&mut self, yes: bool) {
        let wp = self;
        // leaving this document: unsaved changes are kept in the
        // history as "discarded" so nothing is ever truly lost
        let cur = wp.cur;
        if wp.docs[cur].modified && !wp.docs[cur].is_empty() {
            let p = wp.docs[cur].path.clone();
            crate::history::record(&wp.docs[cur].doc, p.as_deref(), "discarded");
        }
        crate::history::clear_recovery(&wp.docs[cur], cur);
        if wp.docs[cur].path.is_none() && wp.docs[cur].modified && !wp.docs[cur].is_empty() {
            // deliberately not saved: the BSW-Unsaved file stays, with
            // the text as it is now (it is also in the history)
            wp.autosave_unnamed(cur);
        }
        if yes {
            // on to the document Switch would go to, or the next one
            // that is in use; none left = leave the program
            let next = Some(wp.prev).filter(|&k| wp.doc_in_use(k)).or_else(|| (0..wp.docs.len()).find(|&k| k != wp.cur && wp.doc_in_use(k)));
            match next {
                None => wp.quit = true,
                Some(k) => {
                    let old = wp.cur;
                    // (Reveal Codes stays as it is, issue 68)
                    let reveal = wp.docs[old].reveal;
                    wp.docs[old] = wp.fresh_editor();
                    wp.docs[old].reveal = reveal;
                    let _ = wp.switch_to(k);
                    // (6.2: closed; opened again it starts as the one before it)
                    wp.opened62 &= !1u32.checked_shl(old as u32).unwrap_or(0);
                    // Switch then goes to another document in use,
                    // or back to the one just emptied
                    wp.prev = (0..wp.docs.len()).find(|&j| j != k && wp.doc_in_use(j)).unwrap_or(old);
                }
            }
        } else {
            let reveal = wp.ed_ref().reveal;
            wp.docs[wp.cur] = wp.fresh_editor();
            wp.ed().reveal = reveal;
        }
    }

    pub fn retrieve_prompt(&mut self) {
        if crate::dlg::on() { return crate::open62::open(self); } // (the box Open Document)
        let p = Prompt::new("Document to be retrieved:", "", |wp, s| {
            let s = s?;
            if s.trim().is_empty() {
                // (5.1, measured: no name is the block last moved or copied,
                // as Ctrl-F4, 4 Retrieve, 1 Block, any number of times;
                // without one nothing happens)
                if let Some(c) = crate::carry::block_for(wp) {
                    wp.ed().insert_els(&c);
                }
                return None;
            }
            let p = wp.resolve_path(&s);
            wp.retrieve(&p);
            None
        });
        let rp = crate::recent::RecentPrompt::new(self, p);
        self.push(rp);
    }

    /// Retrieve a file: into the empty document, or inserted at the cursor
    /// (WP asks "Retrieve into current document?").
    pub fn retrieve(&mut self, p: &Path) {
        if fileio::is_encrypted(p) {
            crate::password::open_encrypted(self, p.to_path_buf());
            return;
        }
        match fileio::load(p) {
            Ok(doc) => self.retrieve_loaded(doc, p),
            Err(e) => self.flash(&fileio::open_error(p, &e)),
        }
    }

    /// Put a loaded document into the empty window, or insert it.
    pub fn retrieve_loaded(&mut self, mut doc: Document, p: &Path) {
        crate::recent::remember(self, p);
        {
            {
                if crate::history::on_open(&mut doc, p) {
                    self.flash("Note: changed by another program since last saved here — revision kept");
                }
                // (into a footnote, header …: its text at the cursor; the
                // sub-editor stays what it is, without the file's name)
                if self.in_sub_editor() && self.ed_ref().is_empty() {
                    // (its line and border styles come with its codes)
                    let mut els = doc.els.clone();
                    crate::carry::adopt_from(self, &doc, &mut els);
                    self.ed().insert_els(&els);
                } else if self.ed_ref().is_empty() && self.ed_ref().path.is_none() && !self.in_sub_editor() {
                    let twice = (0..self.docs.len()).find(|&k| k != self.cur && self.docs[k].path.as_deref().is_some_and(|o| crate::history::same_path(o, p)));
                    if crate::history::open_elsewhere(p) {
                        self.flash("WARNING: This file is also open in another Blue Screen Writer window");
                    } else if let Some(other) = twice {
                        self.flash(&format!("WARNING: This file is also open as Doc {}", other + 1));
                    }
                    let reveal = self.ed_ref().reveal;
                    // (a damaged file may be read and still not be laid out)
                    let mut ed = match fileio::guarded(|| Ok(Editor::with_doc(doc, Some(p.to_path_buf())))) {
                        Ok(ed) => ed,
                        Err(e) => return self.flash(&fileio::open_error(p, &e)),
                    };
                    ed.reveal = reveal;
                    ed.disk_stamp = crate::history::file_stamp(p);
                    ed.settle();
                    self.docs[self.cur] = ed;
                } else {
                    let p2 = p.to_path_buf();
                    self.push(YesNo::new("Retrieve into current document?", false, move |wp, yes| {
                        if yes {
                            // (its line and border styles come with its codes)
                            let mut els = doc.els.clone();
                            crate::carry::adopt_from(wp, &doc, &mut els);
                            wp.ed().insert_els(&els);
                        }
                        let _ = p2;
                        None
                    }));
                }
            }
        }
    }

    // -------------------------------------------------------------- search

    fn search_prompt(&mut self, forward: bool) {
        if crate::dlg::on() { return crate::search62_box::open(self, false, !forward, false); } // (the box Search)
        let label = if forward { "-> Srch:" } else { "<- Srch:" };
        let init = crate::search62::prompt_text(&self.last_search);
        let mut p = Prompt::new(label, &init, move |wp, s| {
            let s = s?;
            let needle = crate::search62::parse(&s);
            if needle.is_empty() {
                // nothing to look for: nothing found (macros rely on this)
                wp.flash("* Not found *");
                return None;
            }
            wp.last_search = needle.clone();
            wp.do_search(forward);
            None
        });
        p.replace_on_type = true;
        self.push(p.with_codes());
    }

    pub fn do_search(&mut self, forward: bool) -> bool {
        let needle = self.last_search.clone();
        let e = self.ed();
        let from = if forward { e.cursor } else { e.cursor.saturating_sub(1) };
        let found = crate::search62::find_with(&e.doc.els, &needle, from, forward, crate::search62::opts());
        match found {
            Some(i) => {
                // WP leaves the cursor *after* the match when searching forward
                e.cursor = if forward { i + needle.len() } else { i };
                true
            }
            None => {
                self.flash("* Not found *");
                false
            }
        }
    }

    fn replace_flow(&mut self) {
        if crate::dlg::on() { return crate::search62_box::open(self, true, false, false); } // (the box Search and Replace)
        self.push(YesNo::new("w/Confirm?", false, |_wp, confirm| {
            Some(Prompt::new("-> Srch:", "", move |wp, s| {
                let s = s?;
                let needle = crate::search62::parse(&s);
                if needle.is_empty() {
                    return None;
                }
                wp.last_search = needle;
                Some(Prompt::new("Replace with:", "", move |wp, r| {
                    let r = r?;
                    wp.last_replace = crate::search62::parse_rep(wp, &r)?;
                    crate::search62::begin(true);
                    if confirm {
                        if crate::search62::start_confirm(wp, true) {
                            return Some(Box::new(ReplaceConfirm) as Box<dyn Screen>);
                        }
                        None
                    } else {
                        crate::search62::replace_all(wp, true);
                        None
                    }
                }).with_codes())
            }).with_codes())
        }));
    }
}

/// Text typed in a search prompt → elements.  Codes can be typed as their
/// Reveal Codes names in brackets, e.g. `[BOLD]`, `[HRt]`, `[Tab]`.
pub fn prompt_to_els(s: &str) -> Vec<El> {
    let mut out = Vec::new();
    let mut rest = s;
    while !rest.is_empty() {
        if rest.starts_with('[') {
            if let Some(end) = rest.find(']') {
                let name = &rest[1..end];
                let code = match name {
                    "HRt" => Some(Code::HRt),
                    "HPg" => Some(Code::HPg),
                    "Tab" => Some(Code::Tab),
                    "Center" => Some(Code::Center),
                    "Dot Center" => Some(Code::CenterDot),
                    "Flsh Rgt" => Some(Code::FlushRight),
                    " " => Some(Code::HardSpace),
                    "-" => Some(Code::HardHyphen),
                    "\u{2192}Indent" => Some(Code::Indent),
                    "\u{2192}Indent\u{2190}" => Some(Code::DblIndent),
                    "\u{2190}Mar Rel" => Some(Code::MarRel),
                    _ => {
                        if let Some(a) = Attr::from_mnemonic(name) {
                            if name.chars().any(|c| c.is_uppercase()) && name == name.to_uppercase() {
                                Some(Code::AttrOn(a))
                            } else {
                                Some(Code::AttrOff(a))
                            }
                        } else {
                            None
                        }
                    }
                };
                if let Some(c) = code {
                    out.push(El::Code(c));
                    rest = &rest[end + 1..];
                    continue;
                }
            }
        }
        let c = rest.chars().next().unwrap();
        out.push(El::Ch(if c == crate::search62::TYPED { '[' } else { c }));
        rest = &rest[c.len_utf8()..];
    }
    out
}

pub fn els_to_prompt(els: &[El]) -> String {
    let mut s = String::new();
    for e in els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(c) => s.push_str(&code_text(c)),
        }
    }
    s
}

pub(crate) fn sentence_bounds(e: &mut Editor) -> (usize, usize) {
    let els = &e.doc.els;
    let is_end = |x: &El| matches!(x, El::Ch('.' | '!' | '?')) || matches!(x, El::Code(Code::HRt));
    let mut s = e.cursor;
    while s > 0 && !is_end(&els[s - 1]) {
        s -= 1;
    }
    while s < els.len() && matches!(els[s], El::Ch(' ')) {
        s += 1;
    }
    let mut t = e.cursor;
    while t < els.len() && !is_end(&els[t]) {
        t += 1;
    }
    t = (t + 1).min(els.len());
    while t < els.len() && matches!(els[t], El::Ch(' ')) {
        t += 1;
    }
    (s, t)
}

pub(crate) fn para_bounds(e: &mut Editor) -> (usize, usize) {
    let els = &e.doc.els;
    let mut s = e.cursor;
    while s > 0 && !matches!(els[s - 1], El::Code(Code::HRt)) {
        s -= 1;
    }
    let mut t = e.cursor;
    while t < els.len() && !matches!(els[t], El::Code(Code::HRt)) {
        t += 1;
    }
    (s, (t + 1).min(els.len()))
}

pub(crate) fn page_bounds(e: &mut Editor) -> (usize, usize) {
    let li = e.cur_line();
    let page = e.layout.lines[li].page;
    let s = e.layout.lines.iter().find(|l| l.page == page).map(|l| l.start).unwrap_or(0);
    let t = e.layout.lines.iter().rev().find(|l| l.page == page).map(|l| l.end).unwrap_or(e.doc.len());
    (s, t)
}

fn goto_prompt() -> Box<dyn Screen> {
    Box::new(GoTo)
}

/// Ctrl-Home "Go to": a page number + Enter, a character, ↑/↓.
struct GoTo;
impl Screen for GoTo {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Char(c) if c.is_ascii_digit() => {
                let first = *c;
                Outcome::Replace(Prompt::new("Go to", &first.to_string(), |wp, s| {
                    if let Some(n) = s.and_then(|s| s.trim().parse::<u32>().ok()) {
                        // (by the page numbers of the document, as 5.1)
                        wp.ed().goto_page_number(n);
                    }
                    None
                }).keep_text())
            }
            Input::Char(c) => {
                let e = wp.ed();
                if let Some(i) = e.find(&[El::Ch(*c)], e.cursor + 1, true, false) {
                    e.cursor = i + 1;
                }
                Outcome::Close
            }
            Input::Func(Func::Up) => {
                wp.ed().page_top();
                Outcome::Close
            }
            Input::Func(Func::Down) => {
                wp.ed().page_bottom();
                Outcome::Close
            }
            // text columns: next / previous column; Home: first / last
            Input::Func(Func::Right) => {
                crate::columns::goto_column(wp.ed(), crate::columns::GoCol::Next);
                Outcome::Close
            }
            Input::Func(Func::Left) => {
                crate::columns::goto_column(wp.ed(), crate::columns::GoCol::Prev);
                Outcome::Close
            }
            Input::Func(Func::Home) => Outcome::Replace(Box::new(crate::columns::GoToHome)),
            Input::Func(Func::GoTo) => {
                // Ctrl-Home twice: back to the position before last jump
                Outcome::Close
            }
            Input::Func(Func::Enter) | Input::Func(Func::Cancel) => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
        let c = g.text(0, row, "Go to ", wp.strong());
        g.cursor = Some((c, row));
    }
}

/// Replace with confirmation: "Confirm? No (Yes)".
pub(crate) struct ReplaceConfirm;
pub fn replace_confirm() -> Box<dyn Screen> {
    Box::new(ReplaceConfirm)
}
impl Screen for ReplaceConfirm {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let yes = match i {
            Input::Char(c) if c.eq_ignore_ascii_case(&'y') || c.eq_ignore_ascii_case(&'j') => true,
            Input::Func(Func::Cancel) | Input::Func(Func::Exit) => {
                crate::search62::end();
                return Outcome::Close;
            }
            _ => false,
        };
        if yes {
            crate::search62::replace_here(wp);
        }
        // (the limit on the number of matches counts those not replaced too)
        if crate::search62::more() && crate::search62::search_next(wp) {
            wp.after_edit();
            Outcome::Keep
        } else {
            crate::search62::end();
            wp.message = None;
            Outcome::Close
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
        let c = g.text(0, row, "Confirm? ", wp.strong());
        let c = g.text_mn(c, row, "~No", if crate::dlg::on() { wp.theme.bold } else { wp.theme.normal }, wp.theme.bold);
        g.text_mn(c, row, " (~Yes)", wp.theme.normal, wp.strong());
    }
}

/// F1 Cancel → Undelete: shows the deleted text at the cursor highlighted.
struct Undelete {
    which: usize,
}
impl Screen for Undelete {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = wp.ed_ref().undelete.len();
        match i {
            Input::Char('1') | Input::Char('r') | Input::Char('R') => {
                let w = self.which;
                wp.ed().undelete_restore(w);
                wp.after_edit();
                Outcome::Close
            }
            Input::Char('3' | 'd' | 'D') if crate::comments::may_discard(wp) => {
                crate::comments::discard(wp);
                Outcome::Close
            }
            Input::Char('2') | Input::Char('p') | Input::Char('P') | Input::Func(Func::Up) => {
                self.which = (self.which + 1) % n.max(1);
                Outcome::Keep
            }
            Input::Func(Func::Down) => {
                self.which = (self.which + n.max(1) - 1) % n.max(1);
                Outcome::Keep
            }
            _ => Outcome::Close,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        // preview the deleted text at the cursor position
        if let Some((col, row)) = g.cursor {
            if let Some(els) = wp.ed_ref().undelete.get(self.which) {
                let mut c = col;
                for e in els.iter().take(200) {
                    let ch = match e {
                        El::Ch(c) => *c,
                        El::Code(Code::HRt) => break,
                        El::Code(Code::HardSpace) => ' ',
                        _ => continue,
                    };
                    g.put(c, row, ch, wp.theme.block);
                    c += 1;
                }
            }
        }
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', wp.theme.normal);
        let mut c = g.text(0, row, "Undelete: ", wp.strong());
        let choices = if crate::comments::may_discard(wp) { "1 ~Restore; 2 ~Previous Deletion; 3 ~Discard Changes and Exit: " } else { "1 ~Restore; 2 ~Previous Deletion: " };
        c = g.text_menu(c, row, choices, wp.theme.normal, wp.theme.bold);
        g.text(c, row, "0", wp.strong());
        g.cursor = Some((c, row));
    }
}

// ------------------------------------------------------------------ draw

fn top_line_of(e: &Editor) -> usize {
    // first line whose display row is at or below top_row
    let l = &e.layout;
    for d in e.top_row..l.drows.len() {
        if let Some(&li) = l.lines_at(d).iter().min() {
            return li;
        }
    }
    l.lines.len().saturating_sub(1)
}

/// What the status line shows of `text` in `room` cells: a message keeps
/// its start and ends with "…" (its start says what happened); the name
/// of the document keeps its end (the file name).
pub fn status_text(text: &str, message: bool, room: usize) -> String {
    let n = text.chars().count();
    if n <= room {
        text.to_string()
    } else if message {
        text.chars().take(room.saturating_sub(1)).chain(['…']).collect()
    } else {
        text.chars().skip(n - room).collect()
    }
}

/// A path in `room` cells: one too long loses its middle ("C:\…\dir\name"),
/// so that its start and its end (the file name) stay.
pub fn short_path(path: &str, room: usize) -> String {
    let c: Vec<char> = path.chars().collect();
    if c.len() <= room || room == 0 {
        return path.to_string();
    }
    // the start: the drive or the root ("C:\", "/"); in a narrow room only "…"
    let sep = |ch: &char| *ch == '\\' || *ch == '/';
    let head = c.iter().position(sep).map_or(0, |i| i + 1);
    let head = if head + 12 <= room { head } else { 0 };
    let t = &c[c.len() - (room - head - 1)..];
    // (the end starts at a separator; a last name longer than the room
    // keeps its end only)
    match t.iter().position(sep) {
        Some(k) => c[..head].iter().chain(['…'].iter()).chain(&t[k..]).collect(),
        None => ['…'].iter().chain(&c[c.len() - (room - 1)..]).collect(),
    }
}

pub fn scroll_into_view(e: &mut Editor, rows: usize, cols: i32) {
    // A wide screen shows the page centred.  When the screen is narrower
    // than the paper, the blank paper margins are trimmed equally on both
    // sides, so the text moves towards the left edge as the letters grow;
    // once the text reaches the left edge it stays there and the right side
    // scrolls with the cursor.
    // On screen every letter takes a whole column, so lines in a small or
    // proportional font run wider than the paper: the width to show is the
    // widest line plus a right margin as wide as the left one.
    let lm_col = (e.doc.init.left / COL_WPU - 1).max(0);
    let widest = e.layout.lines.iter().filter_map(|l| l.cells.last().map(|c| c.col + 1)).max().unwrap_or(0);
    let page_cols = (e.doc.init.page_width / COL_WPU + 1).max(widest + lm_col + 1);
    let base_left = if e.comment_box {
        0
    } else if cols > page_cols { -((cols - page_cols) / 2) } else { ((page_cols - cols) / 2).min(lm_col) };
    let li = e.layout.line_of(e.cursor);
    let r = e.layout.drow_of(e.cursor);
    if r < e.top_row {
        e.top_row = r;
    } else if r >= e.top_row + rows {
        e.top_row = r + 1 - rows;
    }
    let col = e.layout.lines[li].caret_of(e.cursor).0;
    if base_left < 0 || (col >= base_left && col < base_left + cols - 2) {
        e.left_col = base_left;
        if col >= e.left_col + cols {
            e.left_col = col - cols + 10;
        }
    } else if col < e.left_col {
        e.left_col = (col - 10).max(0);
    } else if col >= e.left_col + cols {
        e.left_col = col - cols + 10;
    }
}

/// Text-mode table border row: ╔═══╤═══╗ / ╟───┼───╢ / ╚═══╧═══╝
/// The character a table line is drawn with on the edit screen.
pub fn line_char(style: LineStyle, horizontal: bool) -> char {
    let (h, v) = match style {
        LineStyle::None => (' ', ' '),
        LineStyle::Single => ('─', '│'),
        LineStyle::Double => ('═', '║'),
        LineStyle::Dashed => ('╌', '╎'),
        LineStyle::Dotted => ('┈', '┊'),
        LineStyle::Thick => ('━', '┃'),
        LineStyle::ExtraThick => ('▬', '▮'),
    };
    if horizontal { h } else { v }
}

/// The character where table lines meet: the lines to the left, to the
/// right, above and below.  Single and double lines get their proper box
/// character; the other kinds are drawn like single lines where they meet
/// another line.
pub fn junction_char(l: LineStyle, r: LineStyle, u: LineStyle, d: LineStyle) -> char {
    let none = LineStyle::None;
    // a line that only passes through keeps its own character
    if u == none && d == none {
        return line_char(if l == none { r } else { l }, true);
    }
    if l == none && r == none {
        return line_char(if u == none { d } else { u }, false);
    }
    // (a double line that goes on single: there is no character for it, and
    // 5.1 and 6.2 show a block, measured)
    let mixed = |a: LineStyle, b: LineStyle| matches!((a, b), (LineStyle::Double, LineStyle::Single) | (LineStyle::Single, LineStyle::Double));
    if mixed(l, r) || mixed(u, d) {
        return '■';
    }
    let double = |a: LineStyle, b: LineStyle| (a == LineStyle::Double || b == LineStyle::Double) as usize;
    // horizontal single/double × vertical single/double
    let k = double(l, r) + 2 * double(u, d);
    let arms = [l != none, r != none, u != none, d != none];
    BOX_SETS.iter().find(|(a, _)| *a == arms).map(|(_, set)| set[k]).unwrap_or('┼')
}

/// The screen column of the line at the right of the table cell line `l`
/// of text stands in.
fn clip_at(geom: &crate::layout::TableGeom, l: &crate::layout::Line) -> i32 {
    geom.rule_col(geom.x.partition_point(|x| *x < l.right).min(geom.x.len() - 1))
}

impl Wp {
    /// Register a clickable area (called from drawing code).
    pub fn hit(&self, row: usize, c0: usize, c1: usize, action: HitAction) {
        self.hits.borrow_mut().push(Hit { row, c0, c1, action });
    }

    /// Ask the screen on top (taken off the stack meanwhile); false when
    /// there is none.
    fn top_screen(&mut self, f: impl FnOnce(&mut dyn Screen, &mut Wp) -> bool) -> bool {
        let Some(mut top) = self.screens.pop() else { return false };
        let base = self.screens.len();
        let done = f(top.as_mut(), self);
        self.screens.insert(base.min(self.screens.len()), top);
        done
    }

    /// Ctrl-+ / Ctrl-minus / Ctrl-0, Ctrl with the wheel: true when the
    /// screen on top zooms itself (Print Preview).
    pub fn screen_zoom(&mut self, delta: i32) -> bool {
        self.top_screen(|s, wp| s.zoom(wp, delta))
    }

    /// Handle a mouse event at text cell (col, row).
    pub fn mouse(&mut self, kind: MouseKind, col: usize, row: usize) {
        // (a long Repeat goes on: its keys are for the place where it began)
        if self.repeat_rest.is_some() {
            return;
        }
        // (a click puts the cursor somewhere else: 5.1's place in front of
        // a centre code is forgotten, as by typing)
        if !matches!(kind, MouseKind::Wheel(_)) {
            self.line_home_at = None;
            self.line_lag_at = None;
        }
        self.note_reveal();
        self.mouse_inner(kind, col, row);
        self.reveal_back();
        // (two windows: a click in the other one, or on a line whose own
        // text stands above the window, leaves the cursor on the screen)
        if self.split.is_some() && self.screens.is_empty() && !matches!(kind, MouseKind::Wheel(_)) {
            let (rows, cols) = (self.doc_rows(), self.doc_cols() as i32);
            let e = self.ed();
            e.ensure_layout();
            scroll_into_view(e, rows.max(1), cols);
        }
        crate::newversion::after_key(self);
        // (Table Edit of 6.2 keeps its own view of the table)
        crate::tables::table62::hold_view(self);
        crate::tables::tblcells::tidy(self);
        // (a choice clicked in a menu over a footnote or header changed
        // its text: shown at once, as after a key)
        if self.screens.last().is_some_and(|s| s.sub_edit().is_some()) {
            self.ed().ensure_layout();
        }
    }

    fn mouse_inner(&mut self, kind: MouseKind, col: usize, row: usize) {
        if let MouseKind::Wheel(n) = kind {
            if self.top_screen(|s, wp| s.wheel(wp, n)) {
                return;
            }
            let f = if n < 0 { Func::Down } else { Func::Up };
            // (5.1: in a menu the arrows of the wheel do not leave it)
            crate::screens::from_wheel(|| {
                for _ in 0..(n.unsigned_abs() * 3).min(30) {
                    self.input(Input::Func(f));
                }
            });
            return;
        }
        if kind == MouseKind::Right {
            if self.screens.is_empty() {
                // (Setup, Work Like: the QuickMenu of 6.2 instead)
                if crate::quickmenu::right_click(self, col, row) {
                    return;
                }
                // WP 5.1: the right mouse button brings up the menu bar
                crate::menubar::open(self, None);
            } else {
                self.input(Input::Func(Func::Cancel));
            }
            return;
        }
        // (three or four clicks in a row select a sentence or a paragraph
        // of the text; anywhere else they are one more click)
        let kind = if self.screens.is_empty() { kind } else { kind.simple() };
        // the horizontal scroll bar and the frames of the windows
        if self.screens.is_empty() && (crate::viewbars::mouse(self, kind.simple(), col, row) || crate::frames::mouse(self, kind.simple(), col, row)) {
            return;
        }
        // a graphics box picked, moved or sized (Page Mode, Graphics Mode)
        if crate::gfxmouse::mouse(self, kind.simple(), col, row) {
            return;
        }
        let mut hit = self.hits.borrow().iter().rev().find(|h| h.row == row && col >= h.c0 && col < h.c1).cloned();
        // (dragging in Table Edit goes on over its choices and buttons)
        if !self.screens.is_empty() && (hit.is_none() || matches!(kind, MouseKind::Drag | MouseKind::Up)) && self.top_screen(|s, wp| s.mouse_at(wp, kind, col, row)) {
            self.after_edit();
            return;
        }
        // Reveal Codes: a double-click is on what its first click was on
        if matches!(kind, MouseKind::Down | MouseKind::Double) {
            let before = self.reveal_click.take().filter(|c| kind == MouseKind::Double && (c.0, c.1) == (col, row));
            if self.screens.is_empty() {
                if let Some((.., action)) = before {
                    hit = Some(Hit { row, c0: col, c1: col + 1, action });
                } else if let Some(h) = hit.as_ref().filter(|h| matches!(h.action, HitAction::Cursor(_) | HitAction::Code(_))) {
                    self.reveal_click = Some((col, row, h.action.clone()));
                }
            }
        }
        match (kind, hit) {
            (MouseKind::Down | MouseKind::Double | MouseKind::Triple | MouseKind::Quad, Some(Hit { action: HitAction::Input(i), .. })) => {
                if kind.simple() == MouseKind::Down {
                    self.input(i);
                }
            }
            (MouseKind::Down | MouseKind::Double | MouseKind::Triple | MouseKind::Quad, Some(Hit { action: HitAction::Select(n), .. })) => {
                if let Some(mut top) = self.screens.pop() {
                    let base = self.screens.len();
                    let switches = self.switch_gen;
                    let out = top.mouse_select(self, n, kind == MouseKind::Double);
                    if switches != self.switch_gen {
                        return self.after_switching_key(out);
                    }
                    let base = base.min(self.screens.len());
                    match out {
                        Outcome::Keep => self.screens.insert(base, top),
                        Outcome::Close => {}
                        Outcome::CloseAll => self.close_menus(),
                        Outcome::Replace(s) => self.screens.insert(base, s),
                        Outcome::Push(s) => {
                            self.screens.insert(base, top);
                            self.screens.insert(base + 1, s);
                        }
                    }
                }
            }
            (_, Some(Hit { action: HitAction::Cursor(i), .. })) if self.screens.is_empty() => {
                self.click_cursor(i, kind);
            }
            // Reveal Codes, a character shown with its number: the table of characters
            (MouseKind::Double, Some(Hit { action: HitAction::Code(i), .. })) if self.screens.is_empty() && crate::charswap::takes(self, i) => {
                crate::charswap::open(self, i);
            }
            (MouseKind::Double, Some(Hit { action: HitAction::Code(i), .. })) if self.screens.is_empty() => {
                self.edit_code_at(i);
            }
            (_, Some(Hit { action: HitAction::Code(i), .. })) if self.screens.is_empty() => {
                self.click_cursor(i, kind);
            }
            (MouseKind::Down | MouseKind::Triple | MouseKind::Quad, None) if self.screens.is_empty() && row < self.doc_top() => {
                crate::menubar::open(self, crate::menubar::item_at(col));
            }
            (_, None) if self.screens.is_empty() => {
                // split screen: a click in the other window switches to it
                let mut row = row;
                if let Some((n, low, lines)) = self.windows() {
                    let (upper, lower) = self.pair();
                    let top = self.doc_top();
                    // (a small screen: no room for a line of the lower window)
                    let k = if row < top + n { upper } else if row >= low && lines > 0 { lower } else { self.cur };
                    if k != self.cur && kind.simple() == MouseKind::Down {
                        let _ = self.switch_to(k);
                    }
                    if self.cur == lower {
                        row = (row + top).saturating_sub(low).max(top);
                    }
                }
                if let Some(i) = self.doc_index_at(col, row) {
                    self.click_cursor(i, kind);
                }
            }
            _ => {}
        }
        if kind == MouseKind::Up {
            self.drag_from = None;
            crate::dragblock::release();
        }
    }

    /// Reveal Codes, double-click on a code (as in 6.2): open the dialog
    /// that sets it, with the cursor right behind the code so that a new
    /// setting replaces it; a header, footer, note or comment opens for
    /// editing.
    pub fn edit_code_at(&mut self, i: usize) {
        let Some(El::Code(code)) = self.ed_ref().doc.els.get(i).cloned() else { return };
        {
            let e = self.ed();
            e.block_anchor = None;
            e.cursor = i + 1;
        }
        use crate::fmt::Fmt;
        const NO_DIALOG: &str = "This code has no dialog — delete it and insert it again to change it";
        // the text inside a code: edit it and put it back
        let put_back = |wp: &mut Wp, make: Box<dyn FnOnce(Vec<El>) -> Code>, title: &str, kind: crate::subedit::SubKind, els: Vec<El>| {
            crate::subedit::open_kind(wp, title, kind, els, false, move |wp, new| {
                let e = wp.ed();
                if i < e.doc.els.len() {
                    e.snapshot();
                    e.doc.els[i] = El::Code(make(new));
                    e.dirty();
                }
                wp.after_edit();
            });
        };
        match code {
            Code::Note { kind, els } => {
                let title = if matches!(kind, NoteKind::Foot) { "Footnote" } else { "Endnote" };
                let start = crate::layout::start_at(&self.ed_ref().doc, i, false);
                put_back(self, Box::new(move |els| Code::Note { kind, els }), title, crate::subedit::SubKind::Note, els);
                crate::subedit::starts_with(self, start);
            }
            Code::HeadFoot { which, occ, els } => {
                let title = if which < 2 { "Header" } else if which < 4 { "Footer" } else { "Watermark" };
                // 5.1 interface: as when Format: Page, Headers, Edit opened
                // it, Exit returns to Format: Page (issue 23)
                let title = if crate::dlg::on() {
                    title
                } else {
                    self.push(crate::fmtmenu::format_page());
                    crate::doc::hf_name(which)
                };
                let start = crate::subedit::hf_start(self, which, i);
                put_back(self, Box::new(move |els| Code::HeadFoot { which, occ, els }), title, crate::subedit::SubKind::HeadFoot, els);
                crate::subedit::starts_with(self, start);
            }
            Code::Comment(_) => {
                self.ed().cursor = i;
                crate::comments::edit(self);
            }
            Code::AttrOn(_) | Code::AttrOff(_) | Code::Font(_) => crate::menus::font_menu(self),
            // (6.x: the left and right margins are in Margin Format too)
            Code::LRMargin { .. } if crate::dlg::on() => self.push(crate::fmtmenu::format_margins()),
            Code::LRMargin { .. } | Code::LineSpacing(_) | Code::Just(_) | Code::TabSet(_) | Code::Hyphenation(_) => self.push(crate::fmtmenu::format_line()),
            Code::Fmt(Fmt::HZone { .. } | Fmt::LnHeight(..) | Fmt::LnNum(..)) => self.push(crate::fmtmenu::format_line()),
            // (Widow/Orphan Protection: Format: Line in 5.1, Other Format in 6.x)
            Code::WidowOrphan(_) => self.push(if crate::dlg::on() { crate::fmtmenu::format_other() } else { crate::fmtmenu::format_line() }),
            // (6.x: the top and bottom margins are in Margin Format)
            Code::TBMargin { .. } if crate::dlg::on() => self.push(crate::fmtmenu::format_margins()),
            Code::TBMargin { .. } | Code::CenterPage | Code::PageNumber(_) | Code::PageNumberPos(_) | Code::Suppress(_) => self.push(crate::fmtmenu::format_page()),
            Code::Fmt(Fmt::Force { .. } | Fmt::PgNumRoman(..) | Fmt::PgNumStyle { .. } | Fmt::Paper(..)) => self.push(crate::fmtmenu::format_page()),
            // an overstrike: Edit Overstrike, for this one
            Code::Fmt(Fmt::Ovrstk(_)) => {
                self.ed().cursor = i;
                if let Some(s) = crate::fmtmenu::overstrike_do(self, 1) {
                    self.push(s);
                }
            }
            // (6.x has this in Character Format)
            Code::Fmt(Fmt::DecAlign { .. }) if crate::dlg::on() => self.push(crate::fmtmenu::format_character()),
            // every other code of Format and its neighbours: the screen that sets it
            Code::Fmt(f) => match f {
                Fmt::InsertPgNum(_) | Fmt::Subdivide(_) | Fmt::Duplex(_) | Fmt::CenterPages(_) => self.push(crate::fmtmenu::format_page()),
                Fmt::PgNum { .. } => self.push(crate::fmtmenu::page_numbering()),
                Fmt::HfSep { .. } => self.push(crate::fmtmenu::hf_distance()),
                // (6.x: Underline Spaces and Tabs are in the Font box)
                Fmt::Undrln { .. } if crate::dlg::on() => crate::menus::font_menu(self),
                Fmt::CndlEop(_) | Fmt::DecAlign { .. } | Fmt::Lang(_) | Fmt::Ovrstk(_) | Fmt::Undrln { .. } => self.push(crate::fmtmenu::format_other()),
                Fmt::Adv(..) => self.push(crate::fmtmenu::advance_menu()),
                // (6.x has Baseline Placement in Document Format)
                Fmt::Bline(_) if crate::dlg::on() => self.push(crate::fmtmenu::format_document()),
                Fmt::NumForm { .. } => crate::extras::number_form(self),
                Fmt::Kern(_) | Fmt::PtrCmnd(_) | Fmt::WrdLtr { .. } | Fmt::JustLim { .. } | Fmt::LeadingAdj { .. } | Fmt::Bline(_) => self.push(crate::fmtmenu::printer_functions()),
                Fmt::BrdrOpt(_) => {
                    let s = crate::fmtmenu::border_options(self);
                    self.push(s);
                }
                Fmt::ParaBorder(_) | Fmt::PageBorder(_) => {
                    let s = crate::borders::form(self, matches!(f, Fmt::PageBorder(_)));
                    self.push(s);
                }
                Fmt::ColBorder(_) => {
                    let s = crate::borders::col_form(self);
                    self.push(s);
                }
                Fmt::DropCap { .. } | Fmt::DropCapOpt(_) => crate::extras::drop_cap(self),
                // (6.x has the paragraph margins in its Margins box)
                Fmt::ParaLeft(_) | Fmt::ParaRight(_) | Fmt::FirstIndent(_) | Fmt::ParaSpacing(_) => self.push(crate::fmtmenu::para_margins()),
                Fmt::EndCenter => self.push(crate::fmtmenu::format_other()),
                Fmt::DotLeader { .. } => self.push(if crate::dlg::on() { crate::fmtmenu::format_character() } else { crate::fmtmenu::format_other() }),
                Fmt::Color(..) => crate::pcolor::open(self),
                // Print, Binding Offset
                // (6.x: in Printer Functions, as in 6.2)
                Fmt::Binding(_) if crate::dlg::on() => self.push(crate::fmtmenu::printer_functions()),
                Fmt::Binding(_) => crate::print::print_menu(self),
                Fmt::NoteNum { end, .. } => self.push(crate::notes::new_number(if end { NoteKind::End } else { NoteKind::Foot })),
                Fmt::NoteOpt(o) => {
                    let s = crate::notes::options(self, if o.end { NoteKind::End } else { NoteKind::Foot });
                    self.push(s);
                }
                Fmt::EndPlace => self.push(crate::notes::placement()),
                Fmt::BarCode(_) => {
                    let s = crate::barcode::prompt(self, Some(i));
                    self.push(s);
                }
                Fmt::Counter { name, level, .. } => {
                    let s = crate::counters::screen_at(self, &name, level);
                    self.push(s);
                }
                Fmt::FileName { .. } => self.push(crate::counters::filename_menu()),
                // the codes that wait in it, in the Delay Codes editor
                Fmt::Delay(n, els) => crate::subedit::open(self, "Delay Codes", els, true, move |wp, new| {
                    let e = wp.ed();
                    if matches!(e.doc.els.get(i), Some(El::Code(Code::Fmt(Fmt::Delay(..))))) {
                        e.snapshot();
                        e.doc.els[i] = El::Code(Code::Fmt(Fmt::Delay(n, new.into_iter().filter(crate::pagex::delayable).collect())));
                        e.dirty();
                    }
                    wp.after_edit();
                }),
                Fmt::HZone { .. } | Fmt::LnHeight(..) | Fmt::LnNum(..) => self.push(crate::fmtmenu::format_line()),
                Fmt::Force { .. } | Fmt::PgNumRoman(..) | Fmt::PgNumStyle { .. } | Fmt::Paper(..) => self.push(crate::fmtmenu::format_page()),
                // (typed or made by a key: nothing to set)
                Fmt::CancelHyph | Fmt::BlockPro(_) | Fmt::HardTab(_) | Fmt::DecTab | Fmt::ISRt | Fmt::Nop => self.flash(NO_DIALOG),
            },
            // a formula in the text: its prompt
            Code::FltCell(_) | Code::FltCellEnd => {
                self.ed().cursor = if matches!(code, Code::FltCell(_)) { i + 1 } else { i };
                let s = crate::math::floating_cell(self);
                self.push(s);
            }
            Code::TblDef { .. }
            | Code::Row
            | Code::Cell
            | Code::Join { .. }
            | Code::TblOpt(_)
            | Code::CellFmt(_)
            | Code::NumType { .. }
            | Code::CellOpt(_) | Code::TblX(_)
            | Code::NumVal { .. }
            | Code::Formula(_)
            | Code::TblName { .. }
            | Code::TblOff => {
                // into the table, then Table Edit
                let e = self.ed();
                e.cursor = if matches!(code, Code::TblOff) { i } else { (i + 1).min(e.doc.els.len()) };
                e.settle();
                if crate::tables::table_at(&self.ed_ref().doc.els, self.ed_ref().cursor).is_some() {
                    self.push(Box::new(crate::tables::TableEdit::default()));
                } else {
                    self.flash(NO_DIALOG);
                }
            }
            _ => self.flash(NO_DIALOG),
        }
        self.after_edit();
    }

    fn click_cursor(&mut self, i: usize, kind: MouseKind) {
        // (the Block dragged to another place)
        if crate::dragblock::mouse(self, i, kind) {
            return;
        }
        let drag_from = self.drag_from;
        let e = &mut self.docs[self.cur];
        match kind {
            MouseKind::Down => {
                e.block_anchor = None;
                e.cursor = i.min(e.doc.els.len());
                let c = e.cursor;
                self.drag_from = Some(c);
            }
            MouseKind::Drag => {
                if let Some(from) = drag_from {
                    if from != i {
                        e.block_anchor = Some(from);
                    }
                    e.cursor = i.min(e.doc.els.len());
                }
            }
            // three clicks: the sentence; four: the paragraph (as in 6.2)
            MouseKind::Triple | MouseKind::Quad => {
                e.cursor = i.min(e.doc.els.len());
                let (a, b) = if kind == MouseKind::Triple { sentence_bounds(e) } else { para_bounds(e) };
                if b > a {
                    e.block_anchor = Some(a);
                    e.cursor = b;
                } else {
                    e.block_anchor = None;
                }
            }
            MouseKind::Double => {
                // select the word
                let els = &e.doc.els;
                let is_w = |x: &El| matches!(x, El::Ch(c) if c.is_alphanumeric());
                let mut a = i.min(els.len());
                while a > 0 && is_w(&els[a - 1]) {
                    a -= 1;
                }
                let mut b = i.min(els.len());
                while b < els.len() && is_w(&els[b]) {
                    b += 1;
                }
                if b > a {
                    e.block_anchor = Some(a);
                    e.cursor = b;
                }
            }
            _ => {}
        }
        crate::outline::keep_out(e);
        self.after_edit();
    }

    /// Element index under a screen cell of the document window.
    pub(crate) fn doc_index_at(&self, col: usize, row: usize) -> Option<usize> {
        if crate::pagemode::active(self) {
            return crate::pagemode::index_at_cell(self, col, row);
        }
        // (a framed window: the cell inside its frame)
        let (col, row) = crate::frames::to_doc(self, col, row)?;
        // (a Button Bar at a side)
        let col = col.checked_sub(crate::bbar::doc_x(self)).filter(|&c| c < self.doc_cols())?;
        let row = row.checked_sub(self.doc_top())?;
        if row >= self.doc_rows() {
            return None;
        }
        let e = self.ed_ref();
        let lay = &e.layout;
        let d = e.top_row + row;
        // (a blank row of the line spacing: the line above it)
        let ls = lay.lines_over(d);
        let c = col as i32 + e.left_col;
        let li = *ls.iter().min_by_key(|&&l| {
            let line = &lay.lines[l];
            let a = line.caret.first().map(|x| x.0).unwrap_or(0);
            let b = line.caret.last().map(|x| x.0).unwrap_or(a);
            if c < a { a - c } else if c > b { c - b } else { 0 }
        })?;
        // (in a table beside a higher cell: the cell clicked, not the text of
        // its neighbour)
        let li = lay.vrow_at(d).and_then(|v| crate::joined::beside(&e.doc.els, lay, v, li, c)).unwrap_or(li);
        // (a line parted by the box of a subdocument: the part in this row)
        let (_, from, to) = lay.piece(d).unwrap_or((0, 0, usize::MAX));
        Some(lay.idx_at_col(li, c).clamp(from, to))
    }

    /// 5.1, the bottom line of the screen as long as Reveal Codes is on.
    fn draw_restore_line(&self, g: &mut Grid) {
        let (row, th) = (g.rows - 1, &self.theme);
        g.fill_row(row, 0, g.cols, ' ', th.normal);
        // (a style's codes and Initial Codes always have the window)
        if crate::subedit::style_list_fixed(self) {
            return;
        }
        self.press_line(g, row, "Press Reveal Codes to restore screen");
    }

    /// The menus and prompts of the 5.1 interface over the Reveal Codes
    /// window, or over the lower one of two windows: every screen draws its line at the bottom of the screen;
    /// here that line goes over the status line, where the real 5.1 shows
    /// it, and what can be clicked in it goes along.
    fn draw_over_reveal(&self, screens: &[Box<dyn Screen>], g: &mut Grid) {
        // (what a macro shows knows its rows itself, `wpm`: the status
        // line, or the bottom line when it names it)
        if let Some((over, under)) = screens.split_last().filter(|(s, _)| s.kind() == ScreenKind::Overlay) {
            self.draw_over_reveal(under, g);
            return over.draw(self, g);
        }
        // (a footnote, header … writes on the status line itself)
        let own = screens.first().is_some_and(|s| s.kind() == ScreenKind::SubEdit);
        let (sub, menus) = screens.split_at(usize::from(own));
        crate::dlg::draw_stack(self, sub, g);
        let (to, last) = (self.prompt_row(), g.rows - 1);
        if menus.is_empty() || to >= last {
            return crate::dlg::draw_stack(self, menus, g);
        }
        // the status line for the time being at the bottom, as without
        // Reveal Codes
        let foot: Vec<_> = g.cells[last * g.cols..(last + 1) * g.cols].to_vec();
        for c in 0..g.cols {
            g.cells[last * g.cols + c] = g.cells[to * g.cols + c];
        }
        let before = g.cells.clone();
        let hits = self.hits.borrow().len();
        crate::dlg::draw_stack(self, menus, g);
        let cols = g.cols;
        let same = |g: &Grid, r: usize| g.cells[r * cols..(r + 1) * cols] == before[r * cols..(r + 1) * cols];
        // (a menu longer than the screen is wide has two lines; more than
        // that is a box or a screen of its own and stays where it is)
        let lines = (0..3.min(last)).take_while(|k| !same(g, last - k)).count();
        if lines < 3 {
            for k in 0..lines.min(to + 1) {
                let (a, b) = ((last - k) * cols, (to - k) * cols);
                g.cells.copy_within(a..a + cols, b);
                g.cells[a..a + cols].copy_from_slice(&before[a..a + cols]);
            }
            let up = |r: usize| if r <= last && r + lines > last { (r + to).saturating_sub(last) } else { r };
            let mut h = self.hits.borrow_mut();
            let mut n = 0;
            // (nothing of the status line under the menu takes a click)
            h.retain(|x| {
                n += 1;
                n > hits || x.row > to || x.row + lines <= to
            });
            let old = h.len() - (n - hits);
            for x in &mut h[old..] {
                x.row = up(x.row);
            }
            if let Some((_, r)) = &mut g.cursor {
                *r = up(*r);
            }
            g.cells[last * cols..(last + 1) * cols].clone_from_slice(&foot);
        } else {
            // (it stays where it is: drawn again over the bottom line as it
            // was, not over the copy of the status line)
            g.cells.clone_from(&before);
            g.cells[last * cols..(last + 1) * cols].clone_from_slice(&foot);
            self.hits.borrow_mut().truncate(hits);
            crate::dlg::draw_stack(self, menus, g);
        }
    }

    pub fn draw(&self, g: &mut Grid) {
        // (a long document: what stands in front of each line is asked of
        // the codes the layout knows, not of the whole text)
        let _codes = self.ed_ref().codes_scope();
        self.hits.borrow_mut().clear();
        self.note_reveal();
        g.clear(self.theme.normal);
        // a sub-editor (header, note, Initial Codes…) is an editing screen
        // of its own: the menus that opened it wait below it, unseen
        let base = self.screens.iter().rposition(|s| s.kind() == ScreenKind::SubEdit).unwrap_or(0);
        let full = self.screens[base..].iter().any(|s| s.full_screen());
        if !full {
            self.draw_editor(g);
            // what a 6.x macro painted with its SHOW commands
            crate::mac6_vm::draw_show(self, g);
        }
        // draw screens bottom-up (only from the last full screen)
        let start = self.screens[base..].iter().rposition(|s| s.full_screen()).map_or(base, |k| base + k);
        // (6.2: a box under another one is drawn inactive)
        crate::grid::set_menu51((!crate::dlg::on()).then(|| [self.theme.normal, self.theme.bold, self.mnemonic_style()]));
        if !full && self.prompt_row() + 1 < g.rows && !crate::frames::active(self) {
            self.draw_over_reveal(&self.screens[start..], g);
        } else {
            crate::dlg::draw_stack(self, &self.screens[start..], g);
        }
        crate::grid::set_menu51(None);
        // the box of a running coach floats over it all
        crate::coach::draw(self, g);
        // the black-and-white screen: menus, boxes and bars too (not the
        // colours being chosen in Setup: Colors)
        if crate::mono::on(self) && !self.screens.last().is_some_and(|s| s.real_colors()) {
            crate::mono::apply(g);
        }
    }

    fn draw_editor(&self, g: &mut Grid) {
        if self.ed_ref().comment_box {
            return crate::comments::draw_editor(self, g);
        }
        let doc_rows = self.doc_rows();
        // the menu bar (when it stays visible) takes the top row(s)
        let top = self.doc_top();
        if crate::menubar::bar_rows(self) > 0 {
            crate::menubar::draw_bar(self, g, None);
        }
        if self.button_rows() > 0 {
            self.draw_button_bar(g, crate::menubar::bar_rows(self));
        }
        if self.ribbon_rows() > 0 {
            self.draw_ribbon(g, crate::menubar::bar_rows(self) + self.button_rows());
        }
        if crate::outline::rows(self) > 0 {
            crate::outline::draw_bar(self, g, crate::menubar::bar_rows(self) + self.button_rows() + self.ribbon_rows());
        }
        if self.ruler_rows() > 0 {
            self.draw_ruler(g, top - 1);
        }
        if crate::frames::active(self) {
            // every framed window, the current one on top
            crate::frames::draw(self, g);
            self.draw_status(g, self.rows - 1);
            return;
        }
        if let Some((h0, t1, h1)) = self.windows() {
            // split screen: Doc 1 on top, a ruler, Doc 2 below
            let t0 = top;
            let (upper, lower) = self.pair();
            let c0 = self.draw_doc(g, upper, t0, h0, self.cur == upper);
            let c1 = self.draw_doc(g, lower, t1, h1, self.cur == lower);
            // the ruler of the current document; its triangles point at it
            // (up at the upper window, down at the lower one), as in 5.1
            self.draw_ruler_for(g, t1 - 1, self.cur, self.cur == lower);
            g.cursor = if self.cur == upper { c0 } else { c1 };
            self.draw_status(g, self.status_row());
            if !crate::dlg::on() {
                let (k, row) = if self.cur == upper { (lower, self.rows - 1) } else { (upper, t1 - 2) };
                self.draw_other_status(g, row, k);
            }
            return;
        }
        // Page Mode: marker cells here, the pages are painted over them
        g.cursor = if crate::pagemode::active(self) {
            crate::pagemode::mark(g, top, doc_rows)
        } else if crate::bbar::side_cols(self) > 0 {
            // a Button Bar at a side: the document beside it
            crate::bbar::draw_doc_beside(self, g, top, doc_rows)
        } else {
            self.draw_doc(g, self.cur, top, doc_rows, true)
        };
        // View, Vertical Scroll Bar (6.x): in the last column, the thumb
        // where the cursor is in the document; a click goes there
        if self.settings.scroll_bar && g.cols > 1 {
            self.draw_vscroll(g, crate::bbar::doc_x(self) + self.doc_cols() - 1, top, doc_rows);
        }
        crate::viewbars::draw(self, g);
        crate::bbar::draw_side(self, g, top, doc_rows);
        if crate::bbar::bottom_rows(self) > 0 {
            crate::bbar::draw_row(self, g, top + doc_rows + crate::viewbars::rows(self));
        }
        // ---- status line
        let status_row = top + doc_rows + crate::viewbars::rows(self) + crate::bbar::bottom_rows(self);
        self.draw_status(g, status_row);
        crate::outline::draw_mark(self, g, status_row);
        if self.bar_alone() {
            self.draw_ruler(g, self.rows - 1);
        }

        // ---- reveal codes
        if self.reveal_shown() {
            self.draw_ruler(g, status_row + 1);
            self.draw_reveal(g, status_row + 2, status_row + 2 + self.reveal_window_rows());
            if !crate::dlg::on() {
                self.draw_restore_line(g);
            }
        }
    }

    /// The vertical scroll bar in column `col`, rows `top..top+rows`.
    pub(crate) fn draw_vscroll(&self, g: &mut Grid, col: usize, top: usize, rows: usize) {
        if rows < 3 {
            return;
        }
        let e = self.ed_ref();
        let len = e.doc.els.len().max(1);
        let track = rows - 2;
        let thumb = (e.cursor * (track - 1).max(1) / len).min(track - 1);
        let st = self.theme.block;
        g.put(col, top, '▲', st);
        g.put(col, top + rows - 1, '▼', st);
        for r in 0..track {
            g.put(col, top + 1 + r, if r == thumb { '█' } else { '░' }, st);
            self.hit(top + 1 + r, col, col + 1, HitAction::Cursor(r * len / track.max(1)));
        }
    }

    /// Draw document `k` into screen rows `top..top+height`; returns the
    /// cursor position if `with_cursor`.
    pub(crate) fn draw_doc(&self, g: &mut Grid, k: usize, top: usize, height: usize, with_cursor: bool) -> Option<(usize, usize)> {
        let e = &self.docs[k];
        let th_owned = self.theme_for(k);
        let th = &th_owned;
        // window background in this document's colour
        for r in top..(top + height).min(g.rows) {
            g.fill_row(r, 0, g.cols, ' ', th.normal);
        }
        // (Table Edit marks cells, not the text from the block's start on)
        let cells = if k == self.cur { crate::tables::tblcells::shown(self) } else { None };
        let block = e.block_range().filter(|_| cells.is_none());
        let cursor_li = e.layout.line_of(e.cursor);
        let left = e.left_col;
        // ---- document text rows (by display row: text, table borders, page breaks)
        let mut cursor_screen: Option<(usize, usize)> = None;
        let lay = &e.layout;
        for row in top..top + height {
            let d = e.top_row + (row - top);
            let Some(dr) = lay.drows.get(d) else { break };
            match *dr {
                crate::layout::DRow::Break(k) => {
                    let ch = if k == PageBreak::Hard { '═' } else { '─' };
                    g.fill_row(row, 0, g.cols, ch, th.page_break);
                }
                crate::layout::DRow::Comment { el, row: r, left: x, width } => crate::comments::draw_row(g, &e.doc, el, r as usize, row, (x as i32 - left, width), th),
                crate::layout::DRow::Subdoc { el, row: r } => crate::comments::draw_subdoc_row(g, &e.doc, el, r as usize, row, left, (th.normal, th.bold)),
                crate::layout::DRow::V(v) | crate::layout::DRow::Part { v, .. } | crate::layout::DRow::Rest { v, .. } => match &lay.vrows[v] {
                    crate::layout::VRow::Border { table, kind, row: trow } => {
                        use crate::layout::BorderKind;
                        let geom = &lay.tables[*table];
                        let xs = &geom.x;
                        let last = xs.len() - 1;
                        // the lines that meet at boundary k: above and
                        // below it, and the piece of this border over
                        // column c (joined cells have no lines inside)
                        // (6.2: the first line on a page has nothing above it)
                        let new_page = crate::dlg::on() && d > 0 && matches!(lay.drows[d - 1], crate::layout::DRow::Break(_));
                        let up = |k: usize| if *kind != BorderKind::Top && !new_page { geom.style_v(*trow - 1, k) } else { LineStyle::None };
                        let down = |k: usize| if *kind != BorderKind::Bottom { geom.style_v(*trow, k) } else { LineStyle::None };
                        let seg = |c: usize| geom.line_above(*trow, c);
                        for c in 0..last {
                            let ch = line_char(seg(c), true);
                            for col in geom.rule_col(c) - left..=geom.rule_col(c + 1) - left {
                                if col >= 0 && (col as usize) < g.cols {
                                    g.put(col as usize, row, ch, th.normal);
                                }
                            }
                        }
                        for k in 0..=last {
                            let c = geom.rule_col(k) - left;
                            if c >= 0 && (c as usize) < g.cols {
                                let l = if k > 0 { seg(k - 1) } else { LineStyle::None };
                                let r = if k < last { seg(k) } else { LineStyle::None };
                                g.put(c as usize, row, junction_char(l, r, up(k), down(k)), th.normal);
                            }
                        }
                        // (the cursor among codes alone in front of the table)
                        if with_cursor && *kind == BorderKind::Top && v > 0 && lay.codes_row(v - 1) && lay.line_vrow.get(cursor_li) == Some(&(v - 1)) {
                            cursor_screen = Some(((lay.lines[cursor_li].caret_of(e.cursor).0 - left).clamp(0, g.cols as i32 - 1) as usize, row));
                        }
                        // (the text of a cell joined downwards goes on
                        // beside the line between two of its rows)
                        for &li in lay.lines_at(d) {
                            let l = &lay.lines[li];
                            self.draw_line(g, e, l, row, left, block, th, (0, usize::MAX), clip_at(geom, l) - left);
                            if li == cursor_li && with_cursor {
                                cursor_screen = Some(((l.caret_of(e.cursor).0 - left).min(clip_at(geom, l) - left).clamp(0, g.cols as i32 - 1) as usize, row));
                            }
                        }
                    }
                    crate::layout::VRow::Gap(_) => {}
                    crate::layout::VRow::Lines(_) => {
                        let ls = lay.lines_at(d);
                        // table rows get vertical rules
                        let tbl = Some(()).filter(|_| !ls.is_empty() || matches!(dr, crate::layout::DRow::Part { .. })).and_then(|_| {
                            lay.vrows[..v].iter().rev().find_map(|vr| match vr {
                                crate::layout::VRow::Border { table, kind, row } if *kind != crate::layout::BorderKind::Bottom => Some((*table, *row)),
                                crate::layout::VRow::Border { .. } => Some((usize::MAX, 0)),
                                _ => None,
                            })
                        });
                        let tbl = tbl.filter(|t| t.0 != usize::MAX);
                        if let Some((t, trow)) = tbl {
                            let geom = &lay.tables[t];
                            for k in 0..geom.x.len() {
                                let style = geom.style_v(trow, k);
                                if style == LineStyle::None {
                                    continue;
                                }
                                let c = geom.rule_col(k) - left;
                                if c >= 0 && (c as usize) < g.cols {
                                    g.put(c as usize, row, line_char(style, false), th.normal);
                                }
                            }
                        }
                        // (a line parted by the box of a subdocument)
                        let part = lay.piece(d).map_or((0, usize::MAX), |p| (p.1, p.2));
                        for &li in ls {
                            let l = &lay.lines[li];
                            // (5.1 cuts the text of a small font off at the
                            // line of its cell, measured)
                            let clip = tbl.map_or(i32::MAX, |(t, _)| clip_at(&lay.tables[t], l) - left);
                            self.draw_line(g, e, l, row, left, block, th, part, clip);
                            if li == cursor_li && with_cursor && (part.0..=part.1).contains(&e.cursor) {
                                let (cc, _) = l.caret_of(e.cursor);
                                let x = (cc - left).min(clip).clamp(0, g.cols as i32 - 1) as usize;
                                cursor_screen = Some((x, row));
                            }
                        }
                        // (the shading of cells is not shown here, as in 5.1
                        // and 6.2: Page Mode, View Document and paper have it)
                    }
                },
            }
        }
        if let Some(cells) = &cells {
            crate::tables::tblcells::paint(self, g, cells, top, height, th.block);
        }
        if top == self.doc_top() {
            crate::gfx::draw_outlines(g, e, top, height, th.normal);
        }

        cursor_screen
    }

    /// `part`: only the elements from the first to in front of the second
    /// (a line parted by the box of a subdocument); else (0, MAX).
    #[allow(clippy::too_many_arguments)]
    fn draw_line(&self, g: &mut Grid, e: &Editor, l: &crate::layout::Line, row: usize, left: i32, block: Option<(usize, usize)>, th: &Theme, part: (usize, usize), clip: i32) {
        let here = |el: usize| el >= part.0 && el < part.1;
        let mut jp: Option<bool> = None;
        // a tabular column or rectangle is highlighted in place of the block
        let pieces = if block.is_some() && std::ptr::eq(e, self.ed_ref()) { crate::colmove::highlight() } else { None };
        let in_block = |el: usize, bs: usize, be: usize| match &pieces {
            Some(p) => p.iter().any(|&(a, b)| el >= a && el < b),
            None => el >= bs && el < be,
        };
        // [Color]: text without an attribute in the nearest screen colour
        let colors = crate::pcolor::colors_for(e, l.start, l.end);
        for c in &l.cells {
            let x = c.col - left;
            if x < 0 || x >= clip || x as usize >= g.cols || !here(c.el) {
                continue;
            }
            let mut st = th.for_attrs(c.attrs);
            if let Some(cs) = &colors {
                st = crate::pcolor::on_screen(st, c.attrs, crate::pcolor::color_of(cs, c.el), th.normal);
            }
            if let Some((bs, be)) = block {
                if in_block(c.el, bs, be) {
                    st = th.block.flags(st.flags & (F_UNDER | F_BOLD | F_ITALIC));
                }
            }
            if crate::cjk::is_cjk(c.ch) && *jp.get_or_insert_with(|| crate::cjk::para_japanese(&e.doc.els, l.start)) {
                st = st.flags(st.flags | F_JA);
            }
            g.put(x as usize, row, c.ch, st);
            // right half of a double-width character: same colours, no glyph
            if crate::cjk::is_wide(c.ch) && (x as usize) + 1 < g.cols {
                g.put(x as usize + 1, row, '\0', st);
            }
        }
        // Display Characters (Setup): a sign for every space and hard return
        let (space, ret) = crate::envx::display_chars(self);
        if space.is_some() || ret.is_some() {
            for c in l.cells.iter().filter(|c| c.ch == ' ' && here(c.el) && matches!(e.doc.els.get(c.el), Some(El::Ch(' ')))) {
                let x = c.col - left;
                if let (Some(s), true) = (space, x >= 0) {
                    if let Some(cell) = g.get_mut(x as usize, row) {
                        cell.ch = s;
                    }
                }
            }
            if let Some(r) = ret.filter(|_| l.term == LineEnd::Hard && l.end > l.start && here(l.end - 1)) {
                let x = l.caret_of(l.end - 1).0 - left;
                if matches!(e.doc.els.get(l.end - 1), Some(El::Code(Code::HRt))) && x >= 0 && (x as usize) < g.cols {
                    g.put(x as usize, row, r, th.normal);
                }
            }
        }
        // spell check as you type: red wavy underline
        for idx in crate::aids::misspelled(self, l.start, l.end) {
            for c in l.cells.iter().filter(|c| c.el == idx && here(idx)) {
                let x = c.col - left;
                if x >= 0 && (x as usize) < g.cols {
                    if let Some(cell) = g.get_mut(x as usize, row) {
                        cell.flags |= F_SPELL;
                    }
                }
            }
        }
        // block highlight across tab gaps / line ends
        if let Some((bs, be)) = block {
            for idx in l.start..l.end {
                if in_block(idx, bs, be) && here(idx) {
                    if let El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::HRt) = e.doc.els[idx] {
                        let (c0, _) = l.caret_of(idx);
                        let (c1, _) = if idx + 1 <= l.end { l.caret_of(idx + 1) } else { (c0 + 1, 0) };
                        let c1 = if matches!(e.doc.els[idx], El::Code(Code::HRt)) { c0 + 1 } else { c1 };
                        for x in c0..c1.max(c0 + 1) {
                            let sx = x - left;
                            if sx >= 0 && (sx as usize) < g.cols {
                                if let Some(cell) = g.get_mut(sx as usize, row) {
                                    if cell.ch == ' ' {
                                        cell.fg = th.block.fg;
                                        cell.bg = th.block.bg;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// The room of the status line to the left of "Doc n Pg n Ln n Pos n".
    pub fn status_room(&self, cols: usize) -> usize {
        let e = self.ed_ref();
        let l = &e.layout.lines[e.layout.line_of(e.cursor)];
        let (_, pos) = l.caret_of(e.cursor);
        // (6.2: in a table its name and the cell first, `Table_A.B2`)
        let col = crate::tables::status_cell(e).unwrap_or_default() + &crate::columns::status_col(e).map(|c| format!("Col {c} ")).unwrap_or_default();
        let right = format!("{col}Doc {} Pg {} Ln {} Pos {}", self.cur + 1, crate::fmt::page_num_at(&e.doc, &e.layout, e.cursor), fmt_status(l.y), fmt_status(pos));
        cols.saturating_sub(right.chars().count() + 3)
    }

    /// A line of the 5.1 screen that names a key to press, at the left of
    /// `row`: `Footnote:  Press Exit when done`, the key and the name in
    /// front of the colon bold, the rest plain; any other text bold as a
    /// whole (measured; the 6.2 interface the same).
    pub(crate) fn press_line(&self, g: &mut Grid, row: usize, s: &str) {
        let (st, hi) = (self.theme.normal, self.theme.bold);
        const KEYS: [&str; 4] = ["Exit when done", "F7 when done", "Enter to retrieve", "Reveal Codes to"];
        let found = KEYS.iter().find_map(|k| {
            let at = s.find(&format!("Press {k}")).or_else(|| s.find(&format!("press {k}")))? + 6;
            Some((at, at + if k.starts_with("Rev") { 12 } else { k.find(' ')? }))
        });
        let Some((from, to)) = found else {
            g.text(0, row, s, hi);
            return;
        };
        let head = &s[..from - 6];
        let c = g.text(0, row, head, if head.trim_end().ends_with(':') { hi } else { st });
        let c = g.text(c, row, &s[from - 6..from], st);
        let c = g.text(c, row, &s[from..to], hi);
        g.text(c, row, &s[to..], st);
    }

    /// 5.1, two windows: the status line of document `k`, whose window the
    /// cursor is not in (measured: name and position as in its own window).
    fn draw_other_status(&self, g: &mut Grid, row: usize, k: usize) {
        let th = self.theme_for(k);
        let e = &self.docs[k];
        g.fill_row(row, 0, g.cols, ' ', th.normal);
        let l = &e.layout.lines[e.layout.line_of(e.cursor)];
        let ps = fmt_status(l.caret_of(e.cursor).1);
        let col = crate::tables::status_cell(e).unwrap_or_default() + &crate::columns::status_col(e).map(|c| format!("Col {c} ")).unwrap_or_default();
        let s = format!("{col}Doc {} Pg {} Ln {} Pos ", k + 1, crate::fmt::page_num_at(&e.doc, &e.layout, e.cursor), fmt_status(l.y));
        let start = g.cols.saturating_sub(s.chars().count() + ps.chars().count() + 1);
        if let Some(p) = e.path.as_ref().filter(|_| self.settings.filename_on_status) {
            g.text(0, row, &status_text(&p.display().to_string(), false, start.saturating_sub(2)), th.bold);
        }
        let c = g.text(start, row, &s, th.bold);
        g.text(c, row, &ps, th.normal);
    }

    pub(crate) fn draw_status(&self, g: &mut Grid, row: usize) {
        let th = &self.theme;
        let e = self.ed_ref();
        g.fill_row(row, 0, g.cols, ' ', th.normal);
        // (both interfaces: all of the line bold but the number behind Pos,
        // which has the attributes at the cursor, measured)
        let hi = th.bold;
        // left part
        let left_text: String = if let Some(m) = &self.message {
            m.clone()
        } else if e.block_anchor.is_some() {
            String::new()
        } else if self.move_pending.is_some() {
            crate::movepend::PROMPT.into()
        } else if e.typeover {
            "Typeover".into()
        } else if crate::math::in_math_area(&e.doc.els, e.cursor) {
            "Math".into()
        } else if crate::styles::outline_mode(&e.doc, e.cursor) {
            "Outline".into()
        } else if let Some(n) = crate::newversion::notice(self) {
            let c = n.chars().count().min(self.status_room(g.cols));
            self.hit(row, 0, c, HitAction::Input(crate::newversion::click_key()));
            n
        } else if self.settings.status_font && crate::dlg::on() {
            // (6.2, Screen Setup, Status Line: Font)
            crate::setup::status_font_name(e)
        } else if self.settings.filename_on_status && crate::dlg::on() && e.path.is_none() {
            // (6.2, Status Line: Filename, a document without a name: the
            // font, as measured on the real 6.2)
            crate::setup::status_font_name(e)
        } else if self.settings.filename_on_status {
            self.doc_label()
        } else {
            String::new()
        };
        let left_text = if e.doc.track && self.message.is_none() { format!("[Track] {left_text}") } else { left_text };
        let mut long = false;
        if e.block_anchor.is_some() && self.message.is_none() {
            g.text(0, row, "Block on", hi.flags(hi.flags | F_BLINK));
        } else if self.recording.is_some() && self.message.is_none() {
            g.text(0, row, "Macro Def", hi.flags(hi.flags | F_BLINK));
        } else {
            // a message longer than the room beside the position has
            // the whole line; one longer than the line ends with "…"
            let room = self.status_room(g.cols);
            // (and 5.1 shows no position beside this one, measured)
            let alone = !crate::dlg::on() && left_text == "* Not found *";
            long = self.message.is_some() && (alone || left_text.chars().count() > room);
            self.press_line(g, row, &status_text(&left_text, self.message.is_some(), if long { g.cols } else { room }));
        }
        if long {
            return;
        }
        // right part: Doc 1 Pg 1 Ln 1" Pos 1"
        let li = e.layout.line_of(e.cursor);
        let l = &e.layout.lines[li];
        let (_, pos) = l.caret_of(e.cursor);
        let attrs = e.doc.attrs_at(e.cursor);
        let ln = fmt_status(l.y);
        let ps = fmt_status(pos);
        let caps = false;
        let pos_word = if caps { "POS" } else { "Pos" };
        let col = crate::tables::status_cell(e).unwrap_or_default() + &crate::columns::status_col(e).map(|c| format!("Col {c} ")).unwrap_or_default();
        // (the page as the document numbers it: a New Page Number counts, as in 5.1 and 6.2)
        // (5.1, Initial Codes, a header or footer: no document and page, only
        // Ln and Pos, as measured)
        let s1 = if !crate::dlg::on() && crate::subedit::current(self).is_some_and(|s| matches!(s.sub_kind(), crate::subedit::SubKind::Initial | crate::subedit::SubKind::HeadFoot)) {
            format!("{col}Ln {ln} {pos_word} ")
        } else {
            format!("{col}Doc {} Pg {} Ln {} {} ", self.cur + 1, crate::fmt::page_num_at(&e.doc, &e.layout, e.cursor), ln, pos_word)
        };
        let total = s1.chars().count() + ps.chars().count();
        let start = g.cols.saturating_sub(total + 1);
        let c = g.text(start, row, &s1, hi);
        let mut pst = th.for_attrs(attrs);
        if attrs.is_empty() {
            pst = th.normal;
        }
        // (measured, 6.2 the same: in the colours of the block while the
        // cursor is at or behind the place Block was pressed)
        if e.block_anchor.is_some_and(|a| e.cursor >= a) {
            pst = th.block;
        }
        g.text(c, row, &ps, pst);
    }

    fn draw_ruler(&self, g: &mut Grid, row: usize) {
        self.draw_ruler_for(g, row, self.cur, false);
    }

    /// The tab ruler of document `k`; `down`: its triangles point down (the
    /// cursor is in the lower window of a split screen).
    fn draw_ruler_for(&self, g: &mut Grid, row: usize, k: usize, down: bool) {
        let th = &self.theme;
        let e = &self.docs[k];
        let fs = e.format_state_at(e.cursor);
        let left = e.left_col;
        // a solid bar in the Block (reverse) colours, as in 5.1
        let bar = th.block;
        g.fill_row(row, 0, g.cols, ' ', bar);
        // WP 5.1: tab stops shown as ▲, margins as [ ] (or { } when a tab
        // falls on the margin).
        let base = if fs.tabs.relative { fs.left } else { 0 };
        // in text columns: the margins of the cursor's column
        let (lm, rm) = crate::columns::cursor_edges(e).unwrap_or((fs.left, e.doc.init.page_width - fs.right));
        let lcol = lm / COL_WPU - left;
        let rcol = rm / COL_WPU - left;
        let mut tabcols = Vec::new();
        for t in &fs.tabs.stops {
            let c = (t.pos + base) / COL_WPU - left;
            tabcols.push(c);
            if c >= 0 && (c as usize) < g.cols {
                let ch = match t.kind {
                    crate::doc::TabKind::Left if down => '▼',
                    crate::doc::TabKind::Left => '▲',
                    crate::doc::TabKind::Center => 'C',
                    crate::doc::TabKind::Right => 'R',
                    crate::doc::TabKind::Decimal => 'D',
                };
                g.put(c as usize, row, ch, bar);
            }
        }
        if lcol >= 0 && (lcol as usize) < g.cols {
            g.put(lcol as usize, row, if tabcols.contains(&lcol) { '{' } else { '[' }, bar);
        }
        if rcol >= 0 && (rcol as usize) < g.cols {
            g.put(rcol as usize, row, if tabcols.contains(&rcol) { '}' } else { ']' }, bar);
        }
    }

    fn draw_reveal(&self, g: &mut Grid, top: usize, bottom: usize) {
        let th = &self.theme;
        let e = self.ed_ref();
        let height = bottom.saturating_sub(top);
        if height == 0 {
            return;
        }
        // Build reveal rows from layout lines around the cursor.
        struct Tok {
            text: String,
            st: Style,
            idx: Option<usize>,
        }
        let cursor_li = e.layout.line_of(e.cursor);
        let from_li = cursor_li.saturating_sub(height);
        let to_li = (cursor_li + height + 1).min(e.layout.lines.len());
        let mut rows: Vec<Vec<Tok>> = Vec::new();
        let mut cursor_row = 0usize;
        let block = e.block_range();
        for li in from_li..to_li {
            let l = &e.layout.lines[li];
            let mut toks: Vec<Tok> = Vec::new();
            for idx in l.start..l.end {
                if e.block_anchor == Some(idx) {
                    toks.push(Tok { text: "[Block]".into(), st: th.code, idx: None });
                }
                let el = &e.doc.els[idx];
                let mut t = match el {
                    // a typed hyphen is WP's "hyphen character" [-]
                    El::Ch('-') => Tok { text: "[-]".into(), st: th.code, idx: Some(idx) },
                    El::Ch('\u{2}') => Tok { text: "^B".into(), st: th.normal, idx: Some(idx) },
                    // under the cursor a character beyond ASCII shows its number: [Ā:1,92]
                    El::Ch(c) => Tok { text: (idx == e.cursor).then(|| crate::reveal::char_text(*c)).flatten().unwrap_or_else(|| c.to_string()), st: th.normal, idx: Some(idx) },
                    El::Code(Code::Tab) => Tok { text: crate::reveal::tab_text(l.tab_kind(idx)).into(), st: th.code, idx: Some(idx) },
                    El::Code(c @ Code::Note { .. }) => {
                        let n = e.layout.note_nums.get(&idx).copied().unwrap_or(0);
                        Tok { text: code_text(c).replacen('#', &n.to_string(), 1), st: th.code, idx: Some(idx) }
                    }
                    El::Code(c @ Code::GBox(_)) => {
                        let n = crate::gfx::box_number(&e.layout, idx);
                        Tok { text: code_text(c).replacen('#', &n, 1), st: th.code, idx: Some(idx) }
                    }
                    El::Code(c) => Tok { text: crate::reveal::doc_code_text(&e.doc, c), st: th.code, idx: Some(idx) },
                };
                if let Some((bs, be)) = block {
                    if idx >= bs && idx < be {
                        t.st = th.block;
                    }
                }
                toks.push(t);
            }
            if e.block_anchor == Some(l.end) && l.end == e.doc.els.len() {
                toks.push(Tok { text: "[Block]".into(), st: th.code, idx: None });
            }
            if l.term == LineEnd::Soft {
                toks.push(Tok { text: "[SRt]".into(), st: th.code, idx: None });
            }
            // a hard return that ends a page shows as [HRt-SPg]
            let hrt_spg = l.break_after == Some(PageBreak::Soft) && l.term == LineEnd::Hard;
            if hrt_spg {
                if let Some(t) = toks.iter_mut().rev().find(|t| t.text == "[HRt]") {
                    t.text = "[HRt-SPg]".into();
                }
            }
            if li + 1 == e.layout.lines.len() && e.cursor == e.doc.els.len() {
                toks.push(Tok { text: " ".into(), st: th.normal, idx: Some(e.doc.els.len()) });
            } else if l.term == LineEnd::Eof && l.start == l.end {
                // nothing
            }
            // wrap into screen rows
            let mut cur: Vec<Tok> = Vec::new();
            let mut w = 0usize;
            let mut chunks: Vec<Vec<Tok>> = Vec::new();
            for t in toks {
                let tw = t.text.chars().count();
                if w + tw > g.cols && !cur.is_empty() {
                    chunks.push(std::mem::take(&mut cur));
                    w = 0;
                }
                w += tw;
                cur.push(t);
            }
            chunks.push(cur);
            for ch in chunks {
                if ch.iter().any(|t| t.idx == Some(e.cursor)) {
                    cursor_row = rows.len();
                }
                rows.push(ch);
            }
            // [SPg]/[HPg] page breaks in reveal codes
            if l.break_after == Some(PageBreak::Soft) && !hrt_spg {
                rows.push(vec![Tok { text: "[SPg]".into(), st: th.code, idx: None }]);
            }
        }
        // choose window so cursor row is visible (roughly centred like WP)
        let start = if cursor_row >= height / 2 { (cursor_row - height / 2).min(rows.len().saturating_sub(height)) } else { 0 };
        for (r, toks) in rows.iter().skip(start).take(height).enumerate() {
            let mut c = 0usize;
            for t in toks {
                let mut st = t.st;
                let is_cur = t.idx == Some(e.cursor);
                if is_cur {
                    st = th.normal.reverse();
                }
                let c0 = c;
                c = g.text(c, top + r, &t.text, st);
                if let Some(i) = t.idx {
                    // (what a double-click opens: a code, a character shown with its number)
                    let code = matches!(e.doc.els.get(i), Some(El::Code(_))) || crate::charswap::takes(self, i);
                    self.hit(top + r, c0, c, if code { HitAction::Code(i) } else { HitAction::Cursor(i) });
                }
            }
        }
    }
}

/// What is lost when the document replaces the WordPerfect file `p`: the
/// things the format cannot hold (as its writer reports them) and, for a
/// file this document was opened from, whatever the reader could not
/// take in (pictures of a 6.x file, codes that were skipped).  None for
/// other formats and when nothing is lost.
pub fn format_loss(p: &std::path::Path, doc: &Document, same_file: bool) -> Option<String> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let version = fileio::wp_version(p)?;
    let mut lost = if version == 5 { crate::wp5w::report(doc).1 } else { crate::fmt_wp6w::report(doc).1 };
    let _ = ext;
    if same_file && version != 5 {
        lost.push("what was not read from this file".into());
    }
    if lost.is_empty() {
        return None;
    }
    // one line of the screen: the first few, then how many more
    let mut text = String::from("not kept: ");
    for (k, l) in lost.iter().enumerate() {
        if k > 0 && text.chars().count() + l.chars().count() > 46 {
            text.push_str(&format!(" and {} more", lost.len() - k));
            break;
        }
        if k > 0 {
            text.push_str(", ");
        }
        text.push_str(l);
    }
    Some(text)
}

/// The name F10 offers.  A document opened from an old or foreign format
/// (LETTER.DOC, BRIEF.WP, a WP file without extension …) is offered as a
/// new .docx next to it, so the original file is never overwritten with a
/// Word document under its old name.
pub fn save_label(path: Option<&std::path::Path>) -> String {
    let Some(p) = path else { return String::new() };
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    const WRITTEN: [&str; 15] = ["docx", "txt", "asc", "bsw", "rtf", "odt", "ott", "fodt", "htm", "html", "md", "markdown", "wp5", "wpd", "wp6"];
    if WRITTEN.contains(&ext.as_str()) {
        p.display().to_string()
    } else {
        p.with_extension(fileio::default_ext()).display().to_string()
    }
}

#[cfg(test)]
mod save_label_tests {
    use std::path::Path;
    #[test]
    fn replacing_a_wordperfect_file_says_what_is_lost() {
        use crate::doc::{Code, Document, El};
        let mut d = Document::default();
        d.els = "text".chars().map(El::Ch).collect();
        // nothing lost, another format: the plain question
        assert_eq!(super::format_loss(Path::new("a.docx"), &d, true), None);
        assert_eq!(super::format_loss(Path::new("a.wp5"), &d, true), None);
        // a WordPerfect 6 file this document came from
        assert_eq!(super::format_loss(Path::new("a.wpd"), &d, true).as_deref(), Some("not kept: what was not read from this file"));
        assert_eq!(super::format_loss(Path::new("a.wpd"), &d, false), None);
        // things the format cannot hold are named, and the line stays short
        d.els.push(El::Code(Code::Link("https://example.org".into())));
        d.els.push(El::Code(Code::LinkEnd));
        let t = super::format_loss(Path::new("a.wp5"), &d, false).unwrap();
        assert!(t.starts_with("not kept: ") && t.contains("hyperlink") && t.chars().count() < 70, "{t}");
    }

    #[test]
    fn old_formats_become_docx() {
        assert_eq!(super::save_label(Some(Path::new("C:\\x\\BRIEF.WP"))), "C:\\x\\BRIEF.docx");
        // .wp5 is written as a real 5.1 file, so it keeps its name
        assert_eq!(super::save_label(Some(Path::new("C:\\x\\BRIEF.WP5"))), "C:\\x\\BRIEF.WP5");
        // .wpd and .wp6 are written as WordPerfect 6 files
        assert_eq!(super::save_label(Some(Path::new("C:\\x\\BRIEF.WPD"))), "C:\\x\\BRIEF.WPD");
        assert_eq!(super::save_label(Some(Path::new("brief.wp6"))), "brief.wp6");
        assert_eq!(super::save_label(Some(Path::new("LETTER.DOC"))), "LETTER.docx");
        assert_eq!(super::save_label(Some(Path::new("BRIEF"))), "BRIEF.docx");
        assert_eq!(super::save_label(Some(Path::new("Vertrag.docx"))), "Vertrag.docx");
        assert_eq!(super::save_label(Some(Path::new("notes.txt"))), "notes.txt");
    }
}

/// Flashed messages go at the next key and after a few seconds (issue #18).
#[cfg(test)]
mod flash_tests {
    use super::Wp;
    use crate::keys::{Func, Input};
    use std::time::{Duration, Instant};

    #[test]
    fn a_flashed_message_goes_at_the_next_key() {
        let mut wp = Wp::new(80, 25);
        wp.flash("* Not found *");
        // a key that only moves the cursor
        wp.input(Input::Func(Func::Left));
        assert_eq!(wp.message, None);
        // a message put up in a menu is not carried back to the text
        wp.input(Input::Func(Func::Print));
        assert!(wp.has_screens());
        wp.flash("Printer Properties of X opened by Windows");
        assert!(wp.message.is_some());
        wp.input(Input::Char('0'));
        assert!(!wp.has_screens());
        assert_eq!(wp.message, None);
        // the message of the key itself stays until the key after it
        wp.input(Input::Func(Func::Print));
        wp.input(Input::Func(Func::Exit));
        wp.flash("x");
        wp.input(Input::Func(Func::Right));
        assert_eq!(wp.message, None);
    }

    #[test]
    fn a_flashed_message_goes_by_itself() {
        let mut wp = Wp::new(80, 25);
        let now = Instant::now();
        wp.flash("Saved");
        assert!(!wp.expire_message(now));
        assert_eq!(wp.message.as_deref(), Some("Saved"));
        assert!(!wp.expire_message(now + Duration::from_secs(3)));
        assert!(wp.expire_message(now + Duration::from_secs(5)));
        assert_eq!(wp.message, None);
        assert!(!wp.expire_message(now + Duration::from_secs(6)));
        // an error stays longer
        let now = Instant::now();
        wp.flash("ERROR: File not found");
        assert!(!wp.expire_message(now + Duration::from_secs(5)));
        assert!(wp.expire_message(now + Duration::from_secs(8)));
    }

    #[test]
    fn states_and_prompts_stay() {
        let mut wp = Wp::new(80, 25);
        let later = Instant::now() + Duration::from_secs(60);
        wp.flash("Move cursor; press Enter to retrieve.");
        assert!(!wp.expire_message(later));
        assert!(wp.message.is_some());
        // a message that was not flashed (a macro's prompt, Repeat Value) is not touched
        let mut wp = Wp::new(80, 25);
        wp.message = Some("Choose a letter".into());
        assert!(!wp.expire_message(later));
        // without the window's clock nothing goes by itself
        wp.flash("Saved");
        assert_eq!(wp.message.as_deref(), Some("Saved"));
    }
}

/// How long a flashed message `m` stays on the screen.
pub(crate) fn message_time(m: &str) -> std::time::Duration {
    std::time::Duration::from_millis(if m.starts_with("ERROR") {
        7000
    } else if m.starts_with("* Not found *") {
        // (14 of the 18.2 ticks a second)
        if crate::dlg::on() { 3000 } else { 770 }
    } else {
        4000
    })
}
