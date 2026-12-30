//! Persistent settings (the equivalent of WP{WP}.SET), stored as a small
//! text file in the user's profile:
//! Windows: %APPDATA%\Blue Screen Writer 51\settings.txt

use crate::ui::Wp;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Settings {
    pub rows: usize,
    pub default_dir: Option<PathBuf>,
    pub macro_dirs: Vec<PathBuf>,
    pub keyboard: Option<PathBuf>,
    pub alternate_keys: bool,
    pub date_format: String,
    pub german_dates: bool,
    pub colors: String,
    /// The custom colour set (`colors` = "custom"; Setup: Colors).
    pub custom: crate::colors::Custom,
    /// The colours of the scheme in use when it is not one of the three
    /// sets of Setup: Colors nor the custom set (read from its file).
    pub scheme: crate::colors::Custom,
    pub printer: String,
    /// Reveal Codes window size (lines) on a 25-line screen.
    pub reveal_rows: usize,
    /// The same as 6.2's Window Percentage of the screen, as it was typed
    /// there (5 to 95; 0: none typed, `reveal_rows` holds).
    pub reveal_pct: usize,
    /// Units of measure: entry/display and status line ('"', 'c', 'p', 'w', 'u').
    pub unit_entry: char,
    pub unit_status: char,
    /// Timed document backup, minutes (0 = off).
    pub backup_minutes: u32,
    /// Original document backup (.BK!) when saving over a file.
    pub original_backup: bool,
    pub backup_dir: Option<PathBuf>,
    pub repeat_value: u32,
    /// Default initial codes for new documents (stream format, one line).
    pub initial_codes: String,
    /// Draw bold/italic/underline with real typography on the edit screen
    /// (otherwise colours only, like DOS).
    pub typographic: bool,
    /// With typography: bold text also in the heavy letters of the bold
    /// font (otherwise bold shows only by its colour, as on a DOS screen).
    pub bold_heavy: bool,
    /// The format of a new document saved without an extension, and the
    /// one offered for a document opened from a format that is not written
    /// (an extension from `fileio::SAVE_FORMATS`).
    pub default_format: String,
    /// 6.2: Block stays on after formatting the blocked text.
    pub block_stays: bool,
    /// 6.2, the Bookmark box: a save puts the QuickMark at the cursor.
    pub quickmark_on_save: bool,
    /// 6.2: typing (or pasting) replaces the blocked text.
    pub typing_replaces_block: bool,
    /// 6.2: a formula typed into a table cell becomes the cell's formula
    /// when the cursor leaves the cell.
    pub formula_recognition: bool,
    /// Table formulas: "51" = strictly left to right, "62" = powers,
    /// then multiplication and division, then addition.
    pub formula_order: String,
    /// Setup, Work Like: the differences set to the 6.2 way (`compat::TOGGLES`
    /// by id; the interface and the formula order have fields of their own).
    pub like62: std::collections::BTreeSet<String>,
    /// Show the choices that come from 6.x in the 5.1 menus.
    pub show_extras: bool,
    /// Display of Merge Codes (6.x): 0 full, 1 as markers, 2 hidden.
    pub merge_display: u8,
    /// List Files / File Manager, Sort/Setup: the saved defaults (`filelist::Opts`).
    pub file_manager: String,
    pub filename_on_status: bool,
    /// 6.2 interface, Screen Setup, Status Line: Font (the font in force at
    /// the cursor instead of the file name; the 5.1 interface keeps `filename_on_status`).
    pub status_font: bool,
    /// Save named .docx documents automatically every N minutes (0 = off).
    pub autosave_minutes: u32,
    /// Screen: "fit" = the grid grows with the window and shows the whole
    /// page; "classic" = always 80 × `rows`, magnified.
    pub screen_mode: String,
    /// "51": the menus of 5.1; "62": the same menus as dialog boxes over
    /// the document, with the menu bar always shown.
    pub interface: String,
    /// Character cell height in pixels in "fit" mode (0 = automatic: as
    /// large as possible while a whole page fits).
    pub zoom_px: u32,
    /// The window was made larger (or, a fixed screen, smaller) for letters
    /// of this height by Screen Size, Larger or Smaller text: it opens that
    /// size (0: the usual size).
    pub window_text: u32,
    /// The window keeps its proportions while it is resized with the mouse.
    pub keep_proportions: bool,
    /// The font of the text screen: a family installed on the system or a
    /// font file (empty: the built-in one).
    pub screen_font: String,
    /// Room between the text and the window's edge, in pixels for letters
    /// 18 pixels high (it grows with the letters); 0: none.
    pub window_margin: u32,
    /// The window when the program starts: "normal", "maximized" or "full"
    /// (the whole screen, no title bar).
    pub window_start: String,
    /// The start screen: its seconds (0: none).
    pub start_screen: u32,
    /// Ask at the start, once a day, whether a newer version is out.
    /// (None: the program has not asked yet, see `newversion::ask`)
    pub check_version: Option<bool>,
    /// The edit screen: "text" = the character screen of 5.1; "page" =
    /// Page Mode (6.x), the pages as they print; "graphics" = Graphics
    /// Mode (6.x), the text in its real fonts without the page around it.
    pub screen_view: String,
    /// Page Mode zoom in percent (0 = the page width fills the window).
    pub page_zoom: u32,
    /// Setup: Display → Comments Display (comment boxes on the edit screen).
    pub comments_display: bool,
    /// Setup: Environment → Beep Options (error, hyphenation prompt, search failure).
    pub beep: [bool; 3],
    /// Typing aids, recent files, line rate (see aids.rs).
    pub ext: crate::aids::Ext,
    /// Grammar checking: where LanguageTool is (see grammar.rs).
    pub grammar: crate::grammar::Cfg,
    /// Setup → Location of Files → Style Files: directory and library.
    pub style_dir: Option<PathBuf>,
    /// File, Template: the folder of model documents.
    pub template_dir: Option<PathBuf>,
    pub style_library: Option<PathBuf>,
    /// The shared style library of 6.x (Location of Files).
    pub style_library_shared: Option<PathBuf>,
    /// Setup → Display → Menu Options: the menu bar stays on the top row.
    pub menu_bar_visible: bool,
    /// 6.x View menu: the tab ruler on top of the document; a scroll bar
    /// in the last column.
    pub ruler: bool,
    pub scroll_bar: bool,
    /// 6.2 Screen Setup: the horizontal scroll bar; Alt alone opens the menu
    /// bar; the menu bar of the 6.2 interface stays on the top row.
    pub hscroll_bar: bool,
    pub alt_menu: bool,
    pub pull_down62: bool,
    pub button_bar: bool,
    pub ribbon: bool,
    /// View, Outline Bar (6.x): a row of buttons for outline editing.
    pub outline_bar: bool,
    /// The return address last used for an envelope (lines joined by `|`;
    /// a text with a `|` or `\` of its own marked: `pack_lines`).
    pub envelope_return: String,
    /// Envelope sizes of one's own: `name;width;height` (1/1200"), joined by `|`.
    pub envelope_sizes: String,
    /// The POSTNET bar code of an envelope: 0 made from the address, 1 typed, 2 none.
    pub envelope_bar: u8,
    /// Envelope Setup, Bar Code Position: below the mailing address (6.2;
    /// else above it).
    pub envelope_bar_below: bool,
    /// Personal Information for the shipped templates (`persinfo::FIELDS`, joined by `|`).
    pub personal: String,
    /// Save Setup (6.2): Fast Save.  Remembered only: every save writes the formatted document.
    pub fast_save: bool,
    /// … with a separator line below it.
    pub menu_bar_separator: bool,
    /// How mnemonic letters are shown: "bold", "underline", "reverse", "none".
    pub menu_letters: String,
    /// Print: Multiple Copies Generated by the printer (one job that asks
    /// for n copies) instead of by this program (n jobs).
    pub copies_by_printer: bool,
    /// Print: Graphics Quality and Text Quality: 0 Do Not Print, 1 Draft,
    /// 2 Medium, 3 High.
    pub graphics_quality: u8,
    pub text_quality: u8,
    /// Print: the pages go to the printer as pictures; copies made by the
    /// program come out copy after copy (else page after page); the Button
    /// Bar of Print Preview.
    pub print_graphically: bool,
    pub print_collate: bool,
    pub preview_bar: bool,
    /// View Document / Print Preview: the view it was left in (`preview::Mode`).
    pub preview_view: String,
    /// Document Summary Setup, and the author and typist typed last.
    pub summary: crate::summary62::Setup,
    /// Display characters, Cursor Speed, double-click interval, Delimited Text Options.
    pub env: crate::envx::Env,
    /// Speller Setup: dictionary chains and what is checked.
    pub speller: crate::suppdict::Setup,
    /// The Button Bar in use and where it stands.
    pub bars: crate::bbar::Setup,
    /// Font Setup: size ratios, initial font of new documents, hidden fonts, the colour palette.
    pub font: crate::fontsetup::Setup,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            rows: 25,
            default_dir: None,
            macro_dirs: vec![],
            keyboard: None,
            // Her WP{WP}.SET selects ALTRNAT.WPK (F1 Help, Esc Cancel, F3 Repeat)
            alternate_keys: true,
            date_format: "3 1, 4".into(),
            german_dates: false,
            colors: "her".into(),
            custom: Default::default(),
            scheme: Default::default(),
            printer: String::new(),
            reveal_rows: 10,
            reveal_pct: 0,
            unit_entry: '"',
            unit_status: '"',
            backup_minutes: 10,
            original_backup: true,
            backup_dir: None,
            repeat_value: 8,
            initial_codes: String::new(),
            typographic: true,
            bold_heavy: false,
            default_format: "docx".into(),
            block_stays: false,
            quickmark_on_save: false,
            typing_replaces_block: false,
            formula_recognition: false,
            formula_order: "51".into(),
            like62: Default::default(),
            show_extras: true,
            merge_display: 0,
            file_manager: String::new(),
            filename_on_status: true,
            status_font: false,
            autosave_minutes: 5,
            screen_mode: "fit".into(),
            interface: "51".into(),
            zoom_px: 0,
            window_text: 0,
            keep_proportions: false,
            screen_font: String::new(),
            window_margin: 4,
            window_start: "normal".into(),
            start_screen: crate::startscreen::DEFAULT_SECONDS,
            check_version: None,
            screen_view: "text".into(),
            page_zoom: 0,
            comments_display: true,
            beep: [false, true, false],
            ext: Default::default(),
            grammar: Default::default(),
            style_dir: None,
            template_dir: None,
            style_library: None,
            style_library_shared: None,
            menu_bar_visible: false,
            ruler: false,
            scroll_bar: false,
            hscroll_bar: false,
            alt_menu: false,
            pull_down62: true,
            button_bar: false,
            ribbon: false,
            outline_bar: false,
            envelope_return: String::new(),
            envelope_sizes: String::new(),
            envelope_bar: 1,
            envelope_bar_below: false,
            personal: String::new(),
            fast_save: false,
            menu_bar_separator: false,
            menu_letters: "bold".into(),
            copies_by_printer: false,
            graphics_quality: 2,
            text_quality: 3,
            print_graphically: false,
            print_collate: true,
            preview_bar: true,
            preview_view: "full".into(),
            summary: Default::default(),
            env: Default::default(),
            speller: Default::default(),
            bars: Default::default(),
            font: Default::default(),
        }
    }
}

/// Set by `--config <dir>` (portable installs, tests).
pub static CONFIG_OVERRIDE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

#[cfg(test)]
thread_local! {
    /// A settings folder of one test's own, not the one all tests share.
    pub static TEST_DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

pub fn config_dir() -> PathBuf {
    #[cfg(test)]
    if let Some(p) = TEST_DIR.with(|d| d.borrow().clone()) {
        return p;
    }
    if let Some(p) = CONFIG_OVERRIDE.get() {
        return p.clone();
    }
    // (a test never reaches the real settings folder, even one that forgot to set its own)
    #[cfg(test)]
    return std::env::temp_dir().join("bsw51_test_config");
    #[cfg(not(test))]
    {
    #[cfg(windows)]
    {
        if let Some(a) = std::env::var_os("APPDATA") {
            return PathBuf::from(a).join("Blue Screen Writer 51");
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(h) = std::env::var_os("HOME") {
            let old = PathBuf::from(&h).join(".config/blue-screen-writer-51");
            // macOS: the usual place is Application Support; a folder from
            // an earlier version moves there (or stays in use if it can't)
            if cfg!(target_os = "macos") {
                let new = PathBuf::from(&h).join("Library/Application Support/Blue Screen Writer 51");
                if !new.exists() && old.exists() && std::fs::rename(&old, &new).is_err() {
                    return old;
                }
                return new;
            }
            return old;
        }
    }
    PathBuf::from(".")
    }
}

/// The largest window margin (pixels at letters 18 pixels high).
pub const MAX_MARGIN: u32 = 40;

/// The mark in front of a value of `pack_lines` whose `|` and `\` are
/// written `\|` and `\\` (versions before 2.0.10 joined the lines by `|`
/// and wrote nothing else).  A control character no field of the
/// program takes, so no value of an earlier version can begin with it:
/// one that begins with `\#` reads as those versions read it.
const PACKED: &str = "\u{1f}";

/// Lines of text as one value of the settings file: joined by `|`.  A
/// text with a `|` or `\` of its own is kept behind the mark (`PACKED`),
/// with them as `\|` and `\\` (in the file under a key of its own beside
/// the old one: `return_keys`); any other is written as versions before
/// 2.0.10 wrote it (and read it the same).
pub fn pack_lines(text: &str) -> String {
    if !text.contains(['|', '\\']) {
        return text.replace('\n', "|");
    }
    format!("{PACKED}{}", text.replace('\\', "\\\\").replace('|', "\\|").replace('\n', "|"))
}

/// The lines of a value written by `pack_lines`, joined by `\n`.  A
/// value without the mark reads exactly as versions before 2.0.10 read
/// it: every `|` ends a line.
pub fn unpack_lines(v: &str) -> String {
    let Some(v) = v.strip_prefix(PACKED) else { return v.replace('|', "\n") };
    let mut out = String::new();
    let mut it = v.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\\' if matches!(it.peek(), Some('|' | '\\')) => out.push(it.next().unwrap()),
            '|' => out.push('\n'),
            c => out.push(c),
        }
    }
    out
}

/// The return address (as `pack_lines` keeps it) as the settings file
/// holds it: `envelope_return=` in the form every version reads (its
/// lines joined by `|`; a `|` of its own is a line break there, the only
/// thing that form cannot say), and, for a value with `|` or `\\` of its
/// own, `envelope_return2=` with the mark and the escapes.
fn return_keys(v: &str) -> (String, Option<String>) {
    if v.starts_with(PACKED) {
        (unpack_lines(v).replace('\n', "|"), Some(v.to_string()))
    } else {
        (v.to_string(), None)
    }
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

impl Settings {
    pub fn path() -> PathBuf {
        config_dir().join("settings.txt")
    }

    pub fn load() -> Settings {
        match std::fs::read_to_string(Self::path()) {
            // (tests at the same time share one file: each starts in Full Page)
            #[cfg(test)]
            Ok(text) => Settings { preview_view: "full".into(), ..Self::parse(&text) },
            #[cfg(not(test))]
            Ok(text) => Self::parse(&text),
            Err(_) => Settings::default(),
        }
    }

    /// The settings from the text of a settings.txt.
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        s.macro_dirs.clear();
        let mut ret2: Option<String> = None;
        // (the "Work Like" rows the file has an entry for)
        let mut like_seen: Vec<String> = vec![];
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            // (the return address keeps blanks at its start)
            let raw = v.trim_end();
            let v = v.trim();
            let p = || if v.is_empty() { None } else { Some(PathBuf::from(v)) };
            match k.trim() {
                "rows" => s.rows = v.parse().unwrap_or(25).clamp(25, 60),
                "default_dir" => s.default_dir = p(),
                "macro_dir" => s.macro_dirs.extend(p()),
                "keyboard" => s.keyboard = p(),
                "alternate_keys" => s.alternate_keys = v == "yes",
                "date_format" => s.date_format = v.to_string(),
                "german_dates" => s.german_dates = v == "yes",
                "colors" => s.colors = v.to_string(),
                "printer" => s.printer = v.to_string(),
                "reveal_rows" => s.reveal_rows = v.parse().unwrap_or(10).clamp(1, 40),
                "reveal_pct" => s.reveal_pct = v.parse().map_or(0, |p: usize| if p == 0 { 0 } else { p.clamp(5, 95) }),
                "unit_entry" => s.unit_entry = v.chars().next().unwrap_or('"'),
                "unit_status" => s.unit_status = v.chars().next().unwrap_or('"'),
                "backup_minutes" => s.backup_minutes = v.parse().unwrap_or(10),
                "original_backup" => s.original_backup = v == "yes",
                "backup_dir" => s.backup_dir = p(),
                "repeat_value" => s.repeat_value = v.parse().unwrap_or(8).max(1),
                "initial_codes" => s.initial_codes = v.to_string(),
                "typographic" => s.typographic = v == "yes",
                "bold_heavy" => s.bold_heavy = v == "yes",
                "default_format" => s.default_format = v.to_ascii_lowercase(),
                "block_stays" => s.block_stays = v == "yes",
                "quickmark_on_save" => s.quickmark_on_save = v == "yes",
                "typing_replaces_block" => s.typing_replaces_block = v == "yes",
                "formula_recognition" => s.formula_recognition = v == "yes",
                "formula_order" => s.formula_order = if v == "62" { "62".into() } else { "51".into() },
                "show_extras" => s.show_extras = v != "no",
                "merge_display" => s.merge_display = v.parse().unwrap_or(0).min(2),
                "file_manager" => s.file_manager = v.to_string(),
                k if k.starts_with("like_") => {
                    like_seen.push(k[5..].to_string());
                    if v == "62" {
                        s.like62.insert(k[5..].to_string());
                    }
                }
                "filename_on_status" => s.filename_on_status = v == "yes",
                "status_font" => s.status_font = v == "yes",
                "autosave_minutes" => s.autosave_minutes = v.parse().unwrap_or(5),
                "screen_mode" => s.screen_mode = v.to_string(),
                "interface" => s.interface = if v == "62" { "62".into() } else { "51".into() },
                "zoom_px" => s.zoom_px = v.parse().unwrap_or(0),
                "window_text" => s.window_text = v.parse().unwrap_or(0).min(crate::setup::MAX_ZOOM_PX),
                "keep_proportions" => s.keep_proportions = v == "yes",
                "screen_font" => s.screen_font = v.trim().to_string(),
                "window_margin" => s.window_margin = v.parse().unwrap_or(4).min(MAX_MARGIN),
                "window_start" => s.window_start = (if v == "maximized" || v == "full" { v } else { "normal" }).into(),
                "start_screen" => s.start_screen = v.parse().unwrap_or(crate::startscreen::DEFAULT_SECONDS).min(crate::startscreen::MAX_SECONDS),
                "check_version" => {
                    s.check_version = match v {
                        "yes" => Some(true),
                        "no" => Some(false),
                        _ => None,
                    }
                }
                "screen_view" => s.screen_view = if matches!(v, "page" | "graphics") { v.to_string() } else { "text".into() },
                "page_zoom" => s.page_zoom = v.parse().unwrap_or(0),
                "comments_display" => s.comments_display = v == "yes",
                "beep_error" => s.beep[0] = v == "yes",
                "beep_hyphenation" => s.beep[1] = v == "yes",
                "beep_search" => s.beep[2] = v == "yes",
                "style_dir" => s.style_dir = p(),
                "template_dir" => s.template_dir = p(),
                "style_library" => s.style_library = p(),
                "style_library_shared" => s.style_library_shared = p(),
                "menu_bar_visible" => s.menu_bar_visible = v == "yes",
                "ruler" => s.ruler = v == "yes",
                "scroll_bar" => s.scroll_bar = v == "yes",
                "hscroll_bar" => s.hscroll_bar = v == "yes",
                "alt_menu" => s.alt_menu = v == "yes",
                "pull_down62" => s.pull_down62 = v == "yes",
                "button_bar" => s.button_bar = v == "yes",
                "ribbon" => s.ribbon = v == "yes",
                "outline_bar" => s.outline_bar = v == "yes",
                "envelope_return" => s.envelope_return = raw.to_string(),
                "envelope_return2" => ret2 = Some(raw.to_string()),
                "envelope_sizes" => s.envelope_sizes = v.to_string(),
                "envelope_bar" => s.envelope_bar = v.parse().unwrap_or(1).min(2),
                "envelope_bar_below" => s.envelope_bar_below = v == "1",
                "personal" => s.personal = v.to_string(),
                "fast_save" => s.fast_save = v == "yes",
                "menu_bar_separator" => s.menu_bar_separator = v == "yes",
                "menu_letters" => s.menu_letters = v.to_string(),
                "copies_by_printer" => s.copies_by_printer = v == "yes",
                "graphics_quality" => s.graphics_quality = v.parse().unwrap_or(2).min(3),
                "text_quality" => s.text_quality = v.parse().unwrap_or(3).min(3),
                "print_graphically" => s.print_graphically = v == "yes",
                "print_collate" => s.print_collate = v == "yes",
                "preview_bar" => s.preview_bar = v == "yes",
                "preview_view" => s.preview_view = v.to_string(),
                k => {
                    if !s.env.load_kv(k, v) && !s.font.load_kv(k, v) && !s.bars.load_kv(k, v) && !s.speller.load_kv(k, v) && !s.summary.load_kv(k, v) && !s.custom.load_kv(k, v) && !s.grammar.load_kv(k, v) {
                        s.ext.load_kv(k, v);
                    }
                }
            }
        }
        // the return address with `|` or `\\` of its own: the new key,
        // while the old one still says the same (2.0.9 and older write
        // only the old key, and drop the new one when they save)
        if let Some(v2) = ret2.filter(|v2| v2.starts_with(PACKED)) {
            if return_keys(&v2).0.trim() == s.envelope_return.trim() {
                s.envelope_return = v2;
            }
        }
        crate::compat::rows_added(&mut s, &like_seen);
        crate::schemes::load_active(&mut s);
        s
    }

    pub fn save(&self) -> std::io::Result<()> {
        // (a run without a window changes no settings: `batch`)
        if crate::batch::silent() {
            return Ok(());
        }
        std::fs::create_dir_all(config_dir())?;
        std::fs::write(Self::path(), self.text())
    }

    /// The text of settings.txt.
    pub fn text(&self) -> String {
        let mut t = String::from("# Blue Screen Writer 51 settings\n");
        let opt = |p: &Option<PathBuf>| p.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        t.push_str(&format!("rows={}\n", self.rows));
        t.push_str(&format!("default_dir={}\n", opt(&self.default_dir)));
        for d in &self.macro_dirs {
            t.push_str(&format!("macro_dir={}\n", d.display()));
        }
        t.push_str(&format!("keyboard={}\n", opt(&self.keyboard)));
        t.push_str(&format!("alternate_keys={}\n", yes(self.alternate_keys)));
        t.push_str(&format!("date_format={}\n", self.date_format));
        t.push_str(&format!("german_dates={}\n", yes(self.german_dates)));
        t.push_str(&format!("colors={}\n", self.colors));
        t.push_str(&format!("printer={}\n", self.printer));
        t.push_str(&format!("reveal_rows={}\n", self.reveal_rows));
        if self.reveal_pct > 0 {
            t.push_str(&format!("reveal_pct={}\n", self.reveal_pct));
        }
        t.push_str(&format!("unit_entry={}\n", self.unit_entry));
        t.push_str(&format!("unit_status={}\n", self.unit_status));
        t.push_str(&format!("backup_minutes={}\n", self.backup_minutes));
        t.push_str(&format!("original_backup={}\n", yes(self.original_backup)));
        t.push_str(&format!("backup_dir={}\n", opt(&self.backup_dir)));
        t.push_str(&format!("repeat_value={}\n", self.repeat_value));
        t.push_str(&format!("initial_codes={}\n", self.initial_codes));
        t.push_str(&format!("typographic={}\n", yes(self.typographic)));
        t.push_str(&format!("bold_heavy={}\n", yes(self.bold_heavy)));
        t.push_str(&format!("default_format={}\n", self.default_format));
        t.push_str(&format!("block_stays={}\n", yes(self.block_stays)));
        if self.quickmark_on_save {
            t.push_str("quickmark_on_save=yes\n");
        }
        t.push_str(&format!("typing_replaces_block={}\n", yes(self.typing_replaces_block)));
        t.push_str(&format!("formula_recognition={}\n", yes(self.formula_recognition)));
        // (a session started with --like does not save its rows)
        let (interface, formula_order, like62) = crate::compat::for_file(self);
        t.push_str(&format!("formula_order={formula_order}\n"));
        t.push_str(&format!("show_extras={}\n", yes(self.show_extras)));
        if !self.file_manager.is_empty() {
            t.push_str(&format!("file_manager={}\n", self.file_manager));
        }
        if self.merge_display != 0 {
            t.push_str(&format!("merge_display={}\n", self.merge_display));
        }
        // (every row with its way: a row without an entry is one the
        // program that wrote the file did not know, `compat::rows_added`)
        for id in crate::compat::TOGGLES.iter().map(|t| t.id).filter(|id| !matches!(*id, "interface" | "formula")) {
            t.push_str(&format!("like_{id}={}\n", if like62.contains(id) { "62" } else { "51" }));
        }
        for id in like62.iter().filter(|id| !crate::compat::TOGGLES.iter().any(|t| t.id == id.as_str())) {
            t.push_str(&format!("like_{id}=62\n"));
        }
        t.push_str(&format!("filename_on_status={}\n", yes(self.filename_on_status)));
        t.push_str(&format!("status_font={}\n", yes(self.status_font)));
        t.push_str(&format!("autosave_minutes={}\n", self.autosave_minutes));
        t.push_str(&format!("screen_mode={}\n", self.screen_mode));
        t.push_str(&format!("interface={interface}\n"));
        t.push_str(&format!("zoom_px={}\n", self.zoom_px));
        t.push_str(&format!("window_text={}\n", self.window_text));
        t.push_str(&format!("keep_proportions={}\n", yes(self.keep_proportions)));
        t.push_str(&format!("screen_font={}\n", self.screen_font));
        t.push_str(&format!("window_margin={}\n", self.window_margin));
        t.push_str(&format!("window_start={}\n", self.window_start));
        t.push_str(&format!("start_screen={}\n", self.start_screen));
        t.push_str(&format!("check_version={}\n", self.check_version.map_or("ask", yes)));
        t.push_str(&format!("screen_view={}\n", self.screen_view));
        t.push_str(&format!("page_zoom={}\n", self.page_zoom));
        t.push_str(&format!("comments_display={}\n", yes(self.comments_display)));
        t.push_str(&format!("beep_error={}\nbeep_hyphenation={}\nbeep_search={}\n", yes(self.beep[0]), yes(self.beep[1]), yes(self.beep[2])));
        t.push_str(&self.ext.save_kv());
        t.push_str(&self.grammar.save_kv());
        t.push_str(&self.summary.save_kv());
        t.push_str(&self.env.save_kv());
        t.push_str(&self.font.save_kv());
        t.push_str(&self.speller.save_kv());
        t.push_str(&format!("style_dir={}\n", opt(&self.style_dir)));
        t.push_str(&format!("template_dir={}\n", opt(&self.template_dir)));
        t.push_str(&format!("style_library={}\n", opt(&self.style_library)));
        t.push_str(&format!("style_library_shared={}\n", opt(&self.style_library_shared)));
        t.push_str(&format!("menu_bar_visible={}\n", yes(self.menu_bar_visible)));
        t.push_str(&format!("ruler={}\n", yes(self.ruler)));
        t.push_str(&format!("scroll_bar={}\n", yes(self.scroll_bar)));
        t.push_str(&format!("hscroll_bar={}\n", yes(self.hscroll_bar)));
        t.push_str(&format!("alt_menu={}\n", yes(self.alt_menu)));
        t.push_str(&format!("pull_down62={}\n", yes(self.pull_down62)));
        t.push_str(&format!("button_bar={}\n", yes(self.button_bar)));
        t.push_str(&format!("ribbon={}\n", yes(self.ribbon)));
        t.push_str(&format!("outline_bar={}\n", yes(self.outline_bar)));
        let (old, new) = return_keys(&self.envelope_return);
        t.push_str(&format!("envelope_return={old}\n"));
        if let Some(new) = new {
            t.push_str(&format!("envelope_return2={new}\n"));
        }
        t.push_str(&format!("envelope_sizes={}\n", self.envelope_sizes));
        t.push_str(&format!("envelope_bar={}\n", self.envelope_bar));
        t.push_str(&format!("envelope_bar_below={}\n", u8::from(self.envelope_bar_below)));
        t.push_str(&format!("personal={}\n", self.personal));
        t.push_str(&format!("fast_save={}\n", yes(self.fast_save)));
        t.push_str(&format!("menu_bar_separator={}\n", yes(self.menu_bar_separator)));
        t.push_str(&format!("menu_letters={}\n", self.menu_letters));
        t.push_str(&format!("copies_by_printer={}\n", yes(self.copies_by_printer)));
        t.push_str(&format!("graphics_quality={}\n", self.graphics_quality));
        t.push_str(&format!("text_quality={}\n", self.text_quality));
        t.push_str(&format!("print_graphically={}\n", yes(self.print_graphically)));
        t.push_str(&format!("print_collate={}\n", yes(self.print_collate)));
        t.push_str(&format!("preview_bar={}\n", yes(self.preview_bar)));
        t.push_str(&format!("preview_view={}\n", self.preview_view));
        t.push_str(&self.custom.save_kv());
        t.push_str(&self.bars.save_kv());
        t
    }

    pub fn backup_dir(&self) -> PathBuf {
        self.backup_dir.clone().unwrap_or_else(|| config_dir().join("Backup"))
    }

    /// Default initial codes as elements.
    pub fn initial_code_els(&self) -> Vec<crate::doc::El> {
        if self.initial_codes.is_empty() {
            return vec![];
        }
        let text = format!("#WPSTREAM 1\n{}", self.initial_codes.replace("\\n", "\n"));
        crate::stream::read_raw(&text).map(|d| d.0.els).unwrap_or_default()
    }

    pub fn set_initial_code_els(&mut self, els: &[crate::doc::El]) {
        let mut d = crate::doc::Document::new();
        d.els = els.to_vec();
        let s = crate::stream::write(&d);
        // (table spacing in the scale of the earlier versions, as in every
        // stream: `stream::pad_to_old`)
        self.initial_codes = s.lines().filter(|l| l.starts_with('k')).collect::<Vec<_>>().join("\\n");
    }

    pub fn apply(&self, wp: &mut Wp) {
        crate::fileio::set_default_ext(&self.default_format);
        crate::layout::GERMAN_DATES.store(self.german_dates, std::sync::atomic::Ordering::Relaxed);
        // (dot leaders stand on other columns of the screen in 6.2: laid out again)
        let switched = crate::dlg::on() != (self.interface == "62");
        crate::dlg::set(self.interface == "62");
        crate::formula::set_normal_order(self.formula_order == "62");
        crate::dlg::set_extras(self.show_extras);
        crate::merge::set_display(self.merge_display);
        crate::filelist::apply_saved(&self.file_manager);
        crate::compat::load(self);
        crate::envx::apply(&self.env);
        if crate::fontsetup::apply(&self.font) | switched {
            for e in wp.docs.iter_mut() {
                e.relayout();
            }
        }
        crate::suppdict::apply(&self.speller);
        if let Some(d) = &self.default_dir {
            if d.is_dir() {
                wp.cwd = d.clone();
            }
        }
        crate::sheet::DATE_FORMAT.with(|f| *f.borrow_mut() = Some((self.date_format.clone(), self.german_dates)));
        wp.macro_dirs = self.macro_dirs.clone();
        if wp.macro_dirs.is_empty() {
            // next to the program: .\WPM and the program folder itself
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    wp.macro_dirs.push(dir.join("WPM"));
                    wp.macro_dirs.push(dir.to_path_buf());
                }
            }
            // also the settings folder (macOS/Linux: the program folder may
            // not be writable)
            wp.macro_dirs.push(config_dir().join("WPM"));
            // macOS: never record into the app bundle — the settings folder first
            #[cfg(target_os = "macos")]
            {
                let d = config_dir().join("WPM");
                let _ = std::fs::create_dir_all(&d);
                wp.macro_dirs.retain(|x| x != &d);
                wp.macro_dirs.insert(0, d);
            }
        }
        wp.alternate_keys = self.alternate_keys;
        wp.keyboard = None;
        if let Some(k) = &self.keyboard {
            match crate::wpk::load(k) {
                Ok(kb) => wp.keyboard = Some(kb),
                Err(e) => wp.flash(&format!("Keyboard {}: {e}", k.display())),
            }
        }
        wp.repeat_value = self.repeat_value;
        crate::hyph::load_prompt_setting();
        wp.rows = self.rows.max(25);
        use std::sync::atomic::Ordering::Relaxed;
        crate::doc::UNIT_ENTRY.store(self.unit_entry as u8, Relaxed);
        crate::doc::UNIT_STATUS.store(self.unit_status as u8, Relaxed);
        crate::fileio::ORIGINAL_BACKUP.store(self.original_backup, Relaxed);
        if crate::layout::COMMENTS_DISPLAY.swap(self.comments_display, Relaxed) != self.comments_display {
            for e in wp.docs.iter_mut() {
                e.relayout();
            }
        }
        wp.settings = self.clone();
        wp.apply_doc_theme();
        // new, empty documents get the default initial codes
        for e in wp.docs.iter_mut() {
            if e.is_empty() && e.path.is_none() && e.doc.initial_codes.is_empty() {
                e.doc.initial_codes = self.initial_code_els();
                e.relayout();
            }
        }
        // … and the initial font of Font Setup
        let f = self.font.new_doc_font();
        for e in wp.docs.iter_mut() {
            if e.is_empty() && e.path.is_none() && !e.modified && e.doc.init.font != f {
                e.doc.init.font = f.clone();
                e.relayout();
            }
        }
        // … and the justification of 5.1 (Full) or of 6.2 (Left)
        let j = crate::compat::new_doc_justify(self);
        for e in wp.docs.iter_mut() {
            if e.is_empty() && e.path.is_none() && !e.modified && e.doc.init.justify != j {
                e.doc.init.justify = j;
                e.relayout();
            }
        }
        // (that is no change of the document: none of the nine is kept for recovery)
        for e in wp.docs.iter_mut() {
            if e.is_empty() && e.path.is_none() && !e.modified {
                e.clean_fp = None;
            }
        }
    }
}
