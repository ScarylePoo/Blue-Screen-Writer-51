//! Help, How Do I (from 6.x): a list of everyday tasks.  Choosing one
//! presses the keys that lead to it, and shows them, so the next time the
//! keys are known.

use crate::dlg;
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

const fn f(x: F) -> Input {
    Input::Func(x)
}
const fn c(x: char) -> Input {
    Input::Char(x)
}

/// Task, the keys in words (after a `|`: with the 6.2 dialog boxes, where
/// they differ), the keys with the 5.1 menus, the keys with the 6.2
/// dialog boxes (empty = the same).
type Task = (&'static str, &'static str, &'static [Input], &'static [Input]);

/// The keys in words for the interface in use.
fn words_of(words: &'static str) -> &'static str {
    let mut it = words.split('|');
    let first = it.next().unwrap_or("");
    if dlg::on() { it.next().unwrap_or(first) } else { first }
}

const TASKS: &[Task] = &[
    ("Open a document", "Shift-F10", &[f(F::Retrieve)], &[]),
    ("Save the document", "F10|Ctrl-F12 (F10 is Save As)", &[f(F::Save)], &[f(F::Other(crate::keys::K62_SAVE))]),
    ("Save as Word, PDF, 5.1 or another format", "Ctrl-F5, 3|F10, Format", &[f(F::TextInOut), c('3')], &[f(F::Save)]),
    ("See the files in a folder", "F5", &[f(F::List)], &[]),
    ("Print", "Shift-F7", &[f(F::Print)], &[]),
    ("See the pages before printing", "Shift-F7, 6|Shift-F7, 7", &[f(F::Print), c('6')], &[f(F::Print), c('7')]),
    ("Undo a mistake", "Ctrl-Z", &[f(F::CtrlLetter('Z'))], &[]),
    ("Bring back deleted text", "Cancel (Esc or F1)", &[f(F::Cancel)], &[]),
    ("Go back to an older version", "Ctrl-F5, 6|File, Compare Documents, Revisions", &[f(F::TextInOut), c('6')], &[]),
    ("Move or copy text", "Ctrl-F4", &[f(F::Move)], &[]),
    ("Search for text", "F2", &[f(F::SearchFwd)], &[]),
    ("Replace text", "Alt-F2", &[f(F::Replace)], &[]),
    ("See the hidden codes", "Alt-F3", &[f(F::RevealCodes)], &[]),
    ("Make text bold", "F6", &[f(F::Bold)], &[]),
    ("Underline text", "F8", &[f(F::Underline)], &[]),
    ("Change the font, size or other attributes", "Ctrl-F8", &[f(F::Font)], &[]),
    ("Center a line", "Shift-F6", &[f(F::Center)], &[]),
    ("Indent a paragraph", "F4", &[f(F::Indent)], &[]),
    ("Justify, center or right-align text", "Shift-F8, Line, Justification", &[f(F::Format), c('1'), c('j')], &[]),
    ("Change the line spacing", "Shift-F8, Line, Line Spacing", &[f(F::Format), c('1'), c('s')], &[]),
    ("Set tabs", "Shift-F8, Line, Tab Set|Ctrl-F11", &[f(F::Format), c('1'), c('t')], &[f(F::Other(crate::keys::K62_TAB_SET))]),
    ("Change the left and right margins", "Shift-F8, Line, Margins|Shift-F8, Margins", &[f(F::Format), c('1'), c('7')], &[f(F::Format), c('m')]),
    ("Change the top and bottom margins", "Shift-F8, Page, Margins|Shift-F8, Margins", &[f(F::Format), c('2'), c('5')], &[f(F::Format), c('m')]),
    ("Number the pages", "Shift-F8, Page, Page Numbering", &[f(F::Format), c('2'), c('n')], &[f(F::Format), c('p'), c('1')]),
    ("Add a header or footer", "Shift-F8, Page, Headers|Shift-F8, Header/Footer/Watermark", &[f(F::Format), c('2'), c('h')], &[f(F::Format), c('h')]),
    ("Add a watermark", "Shift-F8, Page, Watermarks|Shift-F8, Header/Footer/Watermark, 3", &[f(F::Format), c('2'), c('w')], &[f(F::Format), c('h'), c('w')]),
    ("Make an envelope", "Shift-F8, Page, Envelope|Alt-F12", &[f(F::Format), c('2'), c('e')], &[f(F::Other(crate::keys::K62_ENVELOPE))]),
    ("Add a footnote", "Ctrl-F7, 1, 1", &[f(F::Footnote), c('1'), c('1')], &[]),
    ("Create a table", "Alt-F7, 2, 1", &[f(F::ColumnsTable), c('2'), c('1')], &[]),
    ("Put text in columns", "Alt-F7, 1, 3|Alt-F7, 1", &[f(F::ColumnsTable), c('1'), c('3')], &[f(F::ColumnsTable), c('1')]),
    ("Draw a border around a paragraph", "Alt-F9, 7, 1|Alt-F9, 3, 1", &[f(F::Graphics), c('7'), c('1')], &[f(F::Graphics), c('3'), c('1')]),
    ("Insert a picture", "Alt-F9, 1, 1|Alt-F9, 1, 1, 1", &[f(F::Graphics), c('1'), c('1')], &[f(F::Graphics), c('1'), c('1'), c('1')]),
    ("Insert today's date", "Shift-F5, 1", &[f(F::DateOutline), c('1')], &[]),
    ("Insert a link or a bookmark", "Ctrl-F5, 8|Shift-F12 (a link: Alt-F5, 6)", &[f(F::TextInOut), c('8')], &[f(F::Other(crate::keys::K62_BOOKMARK))]),
    ("Add a comment", "Ctrl-F5, 4|Ctrl-F7, 2", &[f(F::TextInOut), c('4')], &[f(F::Footnote), c('2')]),
    ("Check the spelling", "Ctrl-F2", &[f(F::Spell)], &[]),
    ("Find another word (thesaurus)", "Alt-F1|Alt-F1, 2", &[f(F::Thesaurus)], &[f(F::Thesaurus), c('2')]),
    ("Count the words", "Ctrl-F5, 7|Alt-F1, 4", &[f(F::TextInOut), c('7')], &[f(F::Thesaurus), c('4')]),
    ("Protect the document with a password", "Ctrl-F5, 2|F10, F8", &[f(F::TextInOut), c('2')], &[f(F::Save), f(F::Underline)]),
    ("Merge a letter with a list of addresses", "Ctrl-F9, 1", &[f(F::MergeSort), c('1')], &[]),
    ("Sort lines, paragraphs or the rows of a table", "Ctrl-F9, 2", &[f(F::MergeSort), c('2')], &[]),
    ("Choose the paper size", "Shift-F8, 2, 7|Shift-F8, 3, 4", &[f(F::Format), c('2'), c('7')], &[f(F::Format), c('3'), c('4')]),
    ("Print labels", "Shift-F8, 2, 7|Shift-F8, 3, 5", &[f(F::Format), c('2'), c('7')], &[f(F::Format), c('3'), c('5')]),
    ("Use or make a style", "Alt-F8", &[f(F::Style)], &[]),
    ("Record a macro", "Ctrl-F10", &[f(F::MacroDefine)], &[]),
    ("Switch to another document", "Shift-F3", &[f(F::Switch)], &[]),
    ("Change the screen colors", "Shift-F1, 2, 1|Shift-F1, 2, 2, 2", &[f(F::Setup), c('2'), c('1')], &[f(F::Setup), c('2'), c('2'), c('2')]),
    // what version 2 added, by what a user looks for
    ("Work like WordPerfect 6.2, or like 5.1", "Shift-F1, O", &[f(F::Setup), c('o')], &[]),
    ("Write on the page as it prints (Page Mode)", "Ctrl-F3, 4", &[f(F::Screen), c('4')], &[]),
    ("Number chapters and volumes", "Shift-F8, 2, 6, C|Shift-F8, 3, 1, 4", &[f(F::Format), c('2'), c('6'), c('c')], &[f(F::Format), c('3'), c('1'), c('4')]),
    ("Number the lines", "Shift-F8, 1, 5|Shift-F8, 1, 4", &[f(F::Format), c('1'), c('5')], &[f(F::Format), c('1'), c('4')]),
    ("Make balanced columns", "Alt-F7, 1, 3, 1|Alt-F7, 1", &[f(F::ColumnsTable), c('1'), c('3'), c('1')], &[f(F::ColumnsTable), c('1')]),
    ("Print odd pages, even pages or some pages", "Shift-F7, 5|Shift-F7, 4", &[f(F::Print), c('5')], &[f(F::Print), c('4')]),
    ("Fit the document on a number of pages", "Shift-F8, M|Shift-F8, 8", &[f(F::Format), c('m')], &[f(F::Format), c('8')]),
    ("Copy the format of a piece of text", "Shift-F8, Q|Shift-F8, 9", &[f(F::Format), c('q')], &[f(F::Format), c('9')]),
    ("Draw a border around the page", "Alt-F9, 7, 2|Alt-F9, 3, 2", &[f(F::Graphics), c('7'), c('2')], &[f(F::Graphics), c('3'), c('2')]),
    ("Start a paragraph with a large letter (drop cap)", "Ctrl-F8, 6, 3|Shift-F8, 6, 8", &[f(F::Font), c('6'), c('3')], &[f(F::Format), c('6'), c('8')]),
    ("Set a bookmark and go to it", "Alt-F5, 8|Alt-F5, 5", &[f(F::MarkText), c('8')], &[f(F::MarkText), c('5')]),
    ("Insert the name of the file", "Shift-F8, 4, F|Shift-F8, 7, 5", &[f(F::Format), c('4'), c('f')], &[f(F::Format), c('7'), c('5')]),
    ("Insert a POSTNET bar code", "Shift-F8, 4, R|Shift-F8, 7, 8", &[f(F::Format), c('4'), c('r')], &[f(F::Format), c('7'), c('8')]),
    ("Count things with a counter", "Shift-F8, 4, N|Shift-F8, 6, 4", &[f(F::Format), c('4'), c('n')], &[f(F::Format), c('6'), c('4')]),
    ("Make a form or a data file for a merge", "Shift-F9", &[f(F::MergeCodes)], &[]),
    ("Run a merge with a data file or a data table", "Ctrl-F9, R|Ctrl-F9, 1", &[f(F::MergeSort), c('r')], &[f(F::MergeSort), c('1')]),
    ("Play a macro", "Alt-F10", &[f(F::Macro)], &[]),
    ("Record a macro as WordPerfect 6 commands", "Shift-F1, O, M, then Ctrl-F10", &[f(F::Setup), c('o'), c('m')], &[]),
    ("Check the grammar", "Ctrl-F2, G", &[f(F::Spell), c('g')], &[]),
    ("Type a character that is not on the keyboard", "Ctrl-2", &[f(F::Compose)], &[]),
    ("Type a character by its Unicode number (U+1E62)", "Ctrl-2, U+1E62, Enter", &[f(F::Compose), c('U'), c('+')], &[f(F::Compose)]),
    ("Pick a character from a table (Unicode too)", "Ctrl-2, Ctrl-2|Ctrl-2", &[f(F::Compose), f(F::Compose)], &[f(F::Compose)]),
    ("Leave room between the text and the window edge", "Shift-F1, 2, G|Shift-F1, 2, 7", &[f(F::Setup), c('2'), c('g')], &[f(F::Setup), c('2'), c('7')]),
    ("Make the letters on the screen larger or smaller", "Shift-F1, 2, 5|Shift-F1, 2, 4", &[f(F::Setup), c('2'), c('5')], &[f(F::Setup), c('2'), c('4')]),
    ("Correct typing slips as you type", "Shift-F1, 3, T|Alt-F1, 6", &[f(F::Setup), c('3'), c('t')], &[f(F::Thesaurus), c('6')]),
];

pub struct HowDoI {
    at: usize,
    top: usize,
}

pub fn open(wp: &mut Wp) {
    wp.push(Box::new(HowDoI { at: 0, top: 0 }));
}

impl HowDoI {
    /// Rows of the list on a screen of `rows` rows.
    fn page(rows: usize) -> usize {
        rows.saturating_sub(6).clamp(3, TASKS.len())
    }

    fn run(&self, wp: &mut Wp) -> Outcome {
        let (_, words, k51, k62) = TASKS[self.at];
        let keys = if dlg::on() && !k62.is_empty() { k62 } else { k51 };
        for k in keys {
            wp.input(k.clone());
        }
        if wp.message.is_none() {
            wp.message = Some(format!("The keys for this: {}", words_of(words)));
        }
        Outcome::Close
    }
}

impl Screen for HowDoI {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Menu(0)
    }
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n < TASKS.len() {
            self.at = n;
            if double {
                return self.run(wp);
            }
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let page = Self::page(wp.rows);
        match i {
            Input::Func(F::Up) => self.at = self.at.saturating_sub(1),
            Input::Func(F::Down) => self.at = (self.at + 1).min(TASKS.len() - 1),
            Input::Func(F::PgUp) => self.at = self.at.saturating_sub(page),
            Input::Func(F::PgDn) => self.at = (self.at + page).min(TASKS.len() - 1),
            Input::Func(F::Enter) => return self.run(wp),
            Input::Func(F::Cancel | F::Esc | F::Exit) => return Outcome::Close,
            // a letter goes to the next task that starts with it
            Input::Char(ch) => {
                let lc = ch.to_ascii_lowercase();
                let n = TASKS.len();
                if let Some(k) = (1..=n).map(|d| (self.at + d) % n).find(|&k| TASKS[k].0.to_ascii_lowercase().starts_with(lc)) {
                    self.at = k;
                }
            }
            _ => {}
        }
        if self.at < self.top {
            self.top = self.at;
        } else if self.at >= self.top + page {
            self.top = self.at + 1 - page;
        }
        Outcome::Keep
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let page = Self::page(g.rows);
        let boxed = dlg::on();
        let (st, sel) = if boxed { (dlg::BOX, dlg::SEL) } else { (wp.theme.normal, wp.theme.normal.reverse()) };
        let w = 76.min(g.cols);
        let (x, y) = if boxed {
            let (x, y) = dlg::place(g, w, page + 4);
            dlg::frame(g, x, y, w, page + 4, "How Do I");
            (x + 2, y + 1)
        } else {
            g.clear(st);
            g.text(0, 0, "Help: How Do I", wp.strong());
            (2, 2)
        };
        for (r, k) in (self.top..TASKS.len().min(self.top + page)).enumerate() {
            let (task, keys, _, _) = TASKS[k];
            let keys = words_of(keys);
            let s = if k == self.at { sel } else { st };
            g.fill_row(y + r, x, x + w - 4, ' ', s);
            g.text(x + 1, y + r, task, s);
            let kc = (x + w - 5).saturating_sub(keys.chars().count());
            if kc > x + task.chars().count() + 2 {
                g.text(kc, y + r, keys, s);
            }
            wp.hit(y + r, x, x + w - 4, HitAction::Select(k));
        }
        let hint = "Arrows or a letter move; Enter does it; Cancel leaves";
        g.text(x + 1, y + page + 1, hint, st);
        g.cursor = Some((x + 1, y + self.at - self.top));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_task_opens_something_in_both_interfaces() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        for boxes in [false, true] {
            for (n, task) in TASKS.iter().enumerate() {
                let mut wp = Wp::new(80, 25);
                dlg::set(boxes);
                for ch in "some text".chars() {
                    wp.input(Input::Char(ch));
                }
                // something to undelete
                wp.input(Input::Char('x'));
                wp.input(Input::Func(F::Backspace));
                let before = crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
                open(&mut wp);
                for _ in 0..n {
                    wp.input(Input::Func(F::Down));
                }
                wp.input(Input::Func(F::Enter));
                // a menu, prompt or screen is open, or the document or view changed, or a message says why not
                let after = crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
                let did = wp.has_screens() || after != before || wp.ed_ref().reveal || wp.cur != 0 || crate::pagemode::on(&wp);
                assert!(did || wp.message.as_deref().is_some_and(|m| !m.starts_with("The keys")), "{} ({boxes}): nothing happened", task.0);
            }
        }
        dlg::set(false);
    }

    /// What each task must show, with the 5.1 menus and with the 6.2
    /// boxes: a text of the menu, box or prompt it names (or the keys on
    /// the status line, for a task that only presses a key; `|` between
    /// two texts: either).  The test
    /// above is content with any screen; this one catches keys that lead
    /// into the wrong menu (Shift-F1, L opened Location of Files after
    /// Work Like moved to O).
    const SHOWS: &[(&str, &str, &str)] = &[
        ("Open a document", "Document to be retrieved:", "Open Document"),
        ("Save the document", "Document to be saved:", "Save Document"),
        ("Save as Word, PDF, 5.1 or another format", "1 Word (.docx)", "Save Document"),
        // (the hint has no room beside a long folder name, as macOS's temp
        // folder: then the prompt itself at the start of the last line)
        ("See the files in a folder", "Type = to change default Dir|\nDir ", "Specify File Manager List"),
        ("Print", "1 - Full Document", "Current Printer"),
        ("See the pages before printing", "5 Thumbnails", "Thumbs"),
        ("Undo a mistake", "The keys for this: Ctrl-Z", "The keys for this: Ctrl-Z"),
        ("Bring back deleted text", "The keys for this: Cancel", "The keys for this: Cancel"),
        // (with a fresh settings folder there is nothing kept yet: the message)
        ("Go back to an older version", "Retrieve as new document|No revisions yet", "Retrieve as new document|No revisions yet"),
        ("Move or copy text", "1 Sentence; 2 Paragraph", "Delete and Append"),
        ("Search for text", "-> Srch:", "Search For:"),
        ("Replace text", "w/Confirm?", "Search and Replace"),
        ("See the hidden codes", "The keys for this: Alt-F3", "The keys for this: Alt-F3"),
        ("Make text bold", "The keys for this: F6", "The keys for this: F6"),
        ("Underline text", "The keys for this: F8", "The keys for this: F8"),
        ("Change the font, size or other attributes", "1 Size; 2 Appearance", " Font ═"),
        ("Center a line", "The keys for this: Shift-F6", "The keys for this: Shift-F6"),
        ("Indent a paragraph", "The keys for this: F4", "The keys for this: F4"),
        ("Justify, center or right-align text", "1 Left; 2 Center; 3 Right", "Line Format"),
        ("Change the line spacing", "Format: Line", "Line Format"),
        ("Set tabs", "Type: Relative to Margin", " Tab Set ═"),
        ("Change the left and right margins", "Format: Line", "Margin Format"),
        ("Change the top and bottom margins", "Format: Page", "Margin Format"),
        ("Number the pages", "Format: Page Numbering", "═ Page Numbering ═"),
        ("Add a header or footer", "1 Header A; 2 Header B", "1. Headers"),
        ("Add a watermark", "1 Watermark A; 2 Watermark B", "1. Watermark A"),
        ("Make an envelope", "Envelope size:", " Envelope ═"),
        ("Add a footnote", "The keys for this: Ctrl-F7, 1, 1", "The keys for this: Ctrl-F7, 1, 1"),
        ("Create a table", "Number of Columns:", "Create Table"),
        ("Put text in columns", "Text Column Definition", "Text Columns"),
        ("Draw a border around a paragraph", "Paragraph Border", "Create Paragraph Border"),
        ("Insert a picture", "Definition: Figure", "Create Graphics Box"),
        ("Insert today's date", "The keys for this: Shift-F5, 1", "The keys for this: Shift-F5, 1"),
        ("Insert a link or a bookmark", "1 Hyperlink; 2 Bookmark", " Bookmark ═"),
        ("Add a comment", "Comment: 1 Create", " Notes ═"),
        ("Check the spelling", "Check: 1 Word", " Speller ═"),
        // (".dat not found": the Thesaurus of a language another test chose
        // in the shared test settings, with no thesaurus file on this machine)
        ("Find another word (thesaurus)", "1 Replace Word|Word not found|.dat not found", " Thesaurus ═|.dat not found"),
        ("Count the words", "Document Information", "Document Information"),
        ("Protect the document with a password", "1 Add/Change; 2 Remove", " Password ═"),
        ("Merge a letter with a list of addresses", "Primary file:", " Run Merge ═"),
        ("Sort lines, paragraphs or the rows of a table", "Input file to sort:", "Sort (Source and Destination)"),
        ("Choose the paper size", "Format: Paper Size/Type", " Paper Size/Type ═"),
        ("Print labels", "Format: Paper Size/Type", " Labels ═"),
        ("Use or make a style", "1 On; 2 Off; 3 Create", " Style List ═"),
        ("Record a macro", "Define macro:", " Record Macro ═"),
        ("Switch to another document", "Doc 2", "Doc 2"),
        ("Change the screen colors", "5 Color Schemes", " Color Schemes ═"),
        ("Work like WordPerfect 6.2, or like 5.1", "Setup: Work Like", "Setup: Work Like"),
        ("Write on the page as it prints (Page Mode)", "The keys for this: Ctrl-F3, 4", "The keys for this: Ctrl-F3, 4"),
        ("Number chapters and volumes", "Format: Chapter Number", " Set Chapter Number ═"),
        ("Number the lines", "Line Numbering? No (Yes)", "Line Numbering?"),
        ("Make balanced columns", "4 Balanced", "Text Columns"),
        ("Print odd pages, even pages or some pages", "Page(s):", "Print Multiple Pages"),
        ("Fit the document on a number of pages", "Format: Make It Fit", " Make It Fit ═"),
        ("Copy the format of a piece of text", "QuickFormat: 1 Fonts and Attributes", " QuickFormat ═"),
        ("Draw a border around the page", "Page Border", "Create Page Border"),
        ("Start a paragraph with a large letter (drop cap)", "Drop Cap: 1 In Text", " Drop Cap ═"),
        ("Set a bookmark and go to it", "1 Hyperlink; 2 Bookmark", " Bookmark ═"),
        ("Insert the name of the file", "1 Insert Filename; 2 Insert Path and Filename", " Insert Filename ═"),
        ("Insert a POSTNET bar code", "POSTNET Bar Code", "POSTNET Bar Code"),
        ("Count things with a counter", "1 Create; 2 Edit; 3 Delete", " Counters ═"),
        ("Make a form or a data file for a merge", "1 Field; 2 End Record", " Merge Codes ═"),
        ("Run a merge with a data file or a data table", "Run Merge", " Run Merge ═"),
        ("Play a macro", "Macro:", " Play Macro ═"),
        ("Record a macro as WordPerfect 6 commands", "1 5.1 keystrokes; 2 6.2 commands", "Setup: Work Like"),
        ("Check the grammar", "Grammar: 1 Page; 2 Document", " Grammar ═"),
        ("Type a character that is not on the keyboard", "Key =", "Characters ═"),
        ("Type a character by its Unicode number (U+1E62)", "Key = U+", "Characters ═"),
        ("Pick a character from a table (Unicode too)", "═ Characters ═", "Characters ═"),
        ("Leave room between the text and the window edge", "1 None; 2 Small; 3 Medium; 4 Large", "4. Large"),
        ("Make the letters on the screen larger or smaller", "5 Smaller text", "5. Smaller text"),
        ("Correct typing slips as you type", "Setup: Typing Aids", " QuickCorrect ═"),
    ];

    /// Every task, in both interfaces, opens the menu, box or prompt it
    /// names: the keys of the task followed to their screen.
    #[test]
    fn every_task_shows_what_it_names_in_both_interfaces() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        assert_eq!(SHOWS.len(), TASKS.len(), "every task has its line in SHOWS");
        for boxes in [false, true] {
            for (n, task) in TASKS.iter().enumerate() {
                let (name, s51, s62) = SHOWS[n];
                assert_eq!(name, task.0, "SHOWS is in the order of TASKS");
                let mut wp = Wp::new(80, 25);
                wp.cwd = std::env::temp_dir();
                dlg::set(boxes);
                for ch in "some text".chars() {
                    wp.input(Input::Char(ch));
                }
                open(&mut wp);
                for _ in 0..n {
                    wp.input(Input::Func(F::Down));
                }
                wp.input(Input::Func(F::Enter));
                let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
                wp.draw(&mut g);
                let text: String = g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>() + "\n").collect();
                let want = if boxes { s62 } else { s51 };
                assert!(want.split('|').any(|w| text.contains(w)), "{name} ({}): `{want}` not on the screen:\n{text}", if boxes { "6.2" } else { "5.1" });
            }
        }
        dlg::set(false);
    }
}
