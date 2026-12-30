//! F3 Help (F1 on the Alternate keyboard), WP 5.1 style: an opening
//! screen, an alphabetical feature index (press a letter), a page per
//! function key (press the key) and the keyboard template (Help again).
//! All texts are our own and describe Blue Screen Writer 51.

use crate::grid::*;
use crate::help_topics::Topic;
use crate::keys::{Func, Input};
use crate::ui::{Outcome, Screen, ScreenKind, Wp};

#[path = "help62.rs"]
mod help62;
#[path = "help_more.rs"]
mod help_more;

pub fn open(wp: &mut Wp) {
    wp.push(Help::at(Page::Start));
}

pub fn open_index(wp: &mut Wp, letter: char) {
    wp.push(Help::at(Page::Index(letter.to_ascii_uppercase(), 0)));
}

pub fn open_template(wp: &mut Wp) {
    wp.push(Help::at(Page::Template));
}

pub fn open_topic(wp: &mut Wp, t: Topic) {
    wp.push(Help::at(Page::Topic(t)));
}

pub fn open_sysinfo(wp: &mut Wp) {
    open_topic(wp, Topic::SysInfo);
}

pub fn open_macros(wp: &mut Wp) {
    open_topic(wp, Topic::Macros);
}

/// The feature index: feature, key, keystrokes of the 5.1 interface.
pub fn index() -> &'static [(&'static str, &'static str, &'static str)] {
    INDEX
}

/// The function key of the feature `name` of the index.
pub fn feature_func(name: &str) -> Option<Func> {
    let n = name.trim().to_lowercase();
    INDEX.iter().find(|e| e.0.to_lowercase() == n).and_then(|e| help62::func_named(e.1))
}

/// Help over a menu or box: the page of `f`; `title` names the box, and
/// Cancel goes back to it.
pub fn open_ctx(wp: &mut Wp, f: Func, title: String) {
    let mut h = Help::at(Page::Key(f));
    h.ctx = Some(title);
    wp.push(h);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Start,
    Template,
    /// Letter and continuation page.
    Index(char, usize),
    Key(Func),
    Topic(Topic),
}

struct Help {
    page: Page,
    /// 6.x interface: the bar (or the first line shown), the pages
    /// Previous goes back to, the letters of a Name Search
    sel: usize,
    prev: Vec<(Page, usize)>,
    search: Option<String>,
    /// Opened over a box: its title (Cancel returns to it).
    ctx: Option<String>,
    /// 6.x interface: the button Tab has put the focus on (Name Search,
    /// Contents, Look, Previous, Cancel); Enter presses it
    btn: crate::dlg::Focus,
}

/// Alphabetical feature index: feature, key, keystrokes.
const INDEX: &[(&str, &str, &str)] = &[
    ("Advance (to Line or Position)", "Format", "Shft-F8,4,1"),
    ("Alt-=", "Menu Bar", "Alt-="),
    ("Alternate Keyboard", "Setup", "Shft-F1,3,9"),
    ("Appearance of Text", "Font", "Ctrl-F8,2"),
    ("Append Block to a File", "Move", "Ctrl-F4,1,4"),
    ("Append Tabular Column or Rectangle", "Move", "Ctrl-F4,2,4"),
    ("Auto Code Placement", "Setup", "Shft-F1,O,A"),
    ("Autocorrect Typing Errors", "Setup", "Shft-F1,3,T,4"),
    ("Autosave of Word Documents", "Setup", "Shft-F1,3,1,4"),
    ("Backup, Original Document", "Setup", "Shft-F1,3,1,2"),
    ("Backup, Timed", "Setup", "Shft-F1,3,1"),
    ("Bar Code (POSTNET)", "Format", "Shft-F8,4,R"),
    ("Base Font", "Font", "Ctrl-F8,4"),
    ("Binding Offset", "Print", "Shft-F7,B"),
    ("Block", "Block", "Alt-F4 or F12"),
    ("Block with Shift and the Cursor Keys", "Block", "Shft-cursor keys"),
    ("Block with the Mouse", "Mouse", "drag"),
    ("Bold", "Bold", "F6"),
    ("Booklet Printing", "Print", "Shft-F7,O"),
    ("Bookmark", "Mark Text", "Alt-F5,8,2"),
    ("Bookmark List", "Mark Text", "Alt-F5,8,5"),
    ("Bookmark, Go to", "Mark Text", "Alt-F5,8,3"),
    ("Border Options", "Format", "Shft-F8,4,8"),
    ("Borders, Page", "Graphics", "Alt-F9,7,2"),
    ("Borders, Paragraph", "Graphics", "Alt-F9,7,1"),
    ("Box Styles (Graphics)", "Graphics", "Alt-F9,8"),
    ("Button Bar", "Setup", "Shft-F1,2,B"),
    ("Button Bar Setup", "Setup", "Shft-F1,2,P"),
    ("Cancel", "Cancel", "Esc (F1 orig.)"),
    ("Cascade Windows", "Menu Bar", "Alt-=,E,I"),
    ("Case Conversion (Block On)", "Switch", "Shft-F3"),
    ("Cell Lock (in a Table)", "Columns/Table", "Alt-F7,2,1,5"),
    ("Cell, Ignore When Calculating", "Columns/Table", "Alt-F7,2,1,1,2"),
    ("Cell, Vertical Alignment", "Columns/Table", "Alt-F7,2,1,4"),
    ("Center Page Top to Bottom", "Format", "Shft-F8,2,1"),
    ("Center Pages", "Format", "Shft-F8,2,G"),
    ("Center Text", "Center", "Shft-F6"),
    ("Change Directory", "List", "F5,="),
    ("Chapter and Volume Numbers", "Format", "Shft-F8,2,6,C"),
    ("Characters, Special", "Compose", "Ctrl-V"),
    ("Characters, Table of (Unicode too)", "Compose", "Ctrl-V,Ctrl-V"),
    ("Clipboard, Copy to (Block On)", "Clipboard", "Ctrl-Ins"),
    ("Clipboard, Cut to (Block On)", "Clipboard", "Shft-Del"),
    ("Clipboard, Paste from", "Clipboard", "Shft-Ins"),
    ("Coaches (Lessons Step by Step)", "Menu Bar", "Alt-=,H,C"),
    ("Codes, Reveal", "Reveal Codes", "Alt-F3 or F11"),
    ("Color of the Print", "Font", "Ctrl-F8,5"),
    ("Color Printing Palette", "Font", "Ctrl-F8,6,4,4"),
    ("Colors of the Screen", "Setup", "Shft-F1,2,1"),
    ("Column Borders", "Graphics", "Alt-F9,7,3"),
    ("Columns", "Columns/Table", "Alt-F7,1"),
    ("Columns, Balanced Newspaper", "Columns/Table", "Alt-F7,1,3,1"),
    ("Comment", "Text In/Out", "Ctrl-F5,4"),
    ("Compare Documents", "Mark Text", "Alt-F5,7,7"),
    ("Conditional End of Page", "Format", "Shft-F8,4,2"),
    ("Control Printer", "Print", "Shft-F7,4"),
    ("Copy a File", "List", "F5,Enter,8"),
    ("Copy Text (Block On)", "Move", "Ctrl-F4,1,2"),
    ("Counters", "Format", "Shft-F8,4,N"),
    ("Crash Recovery", "(automatic)", "at start-up"),
    ("Cross-Reference", "Mark Text", "Alt-F5,1"),
    ("Ctrl-Letter Keys of 6.2", "Setup", "Shft-F1,O,C"),
    ("Data Fill (Table Edit, Block On)", "Columns/Table", "Alt-F7,5,9"),
    ("Date Code", "Date/Outline", "Shft-F5,2"),
    ("Date Format", "Date/Outline", "Shft-F5,3"),
    ("Date Text", "Date/Outline", "Shft-F5,1"),
    ("Decimal/Align Character", "Format", "Shft-F8,4,3"),
    ("Default Save Format", "Setup", "Shft-F1,3,F"),
    ("Delay Codes", "Format", "Shft-F8,2,D"),
    ("Delete Block", "Block", "Alt-F4,Del"),
    ("Delete File", "List", "F5,Enter,2"),
    ("Delete to End of Line", "Del to EOL", "Ctrl-End"),
    ("Delete to End of Page", "Del to EOP", "Ctrl-PgDn"),
    ("Delete Word", "Del Word", "Ctrl-Backspace"),
    ("Directory Tree", "List", "F5,Enter,F8"),
    ("Directory, Default", "List", "F5,="),
    ("Disable Spell Check (6.2 Interface)", "Thesaurus", "Alt-F1,5"),
    ("Document Information", "Text In/Out", "Ctrl-F5,7"),
    ("Document Summary", "Format", "Shft-F8,3,5"),
    ("DOS Text Files", "Text In/Out", "Ctrl-F5,1"),
    ("Dot Leader Character", "Format", "Shft-F8,4,T"),
    ("Double Indent", "->Indent<-", "Shft-F4"),
    ("Double-sided Printing", "Format", "Shft-F8,2,L"),
    ("Drop Cap", "Font", "Ctrl-F8,6,3"),
    ("End Centering/Alignment", "Format", "Shft-F8,4,E"),
    ("Endnote", "Footnote", "Ctrl-F7,2"),
    ("Endnote Number, New", "Footnote", "Ctrl-F7,2,3"),
    ("Endnote Options", "Footnote", "Ctrl-F7,2,4"),
    ("Endnote Placement", "Footnote", "Ctrl-F7,3"),
    ("Envelope", "Format", "Shft-F8,2,E"),
    ("Equation", "Graphics", "Alt-F9,6"),
    ("Exit", "Exit", "F7"),
    ("Exit All Documents", "Menu Bar", "Alt-=,F,A"),
    ("Exit Without Saving", "Exit", "F7,N,Y"),
    ("Extended Replace", "Replace", "Home,Alt-F2"),
    ("Extended Search", "->Search", "Home,F2"),
    ("Extras from WordPerfect 6, Show/Hide", "Setup", "Shft-F1,2,X"),
    ("Figure (Picture)", "Graphics", "Alt-F9,1"),
    ("Filename, Insert", "Format", "Shft-F8,4,F"),
    ("Floating Cell", "Columns/Table", "Alt-F7,3,5"),
    ("Flush Right", "Flush Right", "Alt-F6"),
    ("Font", "Font", "Ctrl-F8"),
    ("Font Setup", "Font", "Ctrl-F8,6,4"),
    ("Footers", "Format", "Shft-F8,2,4"),
    ("Footnote", "Footnote", "Ctrl-F7,1"),
    ("Footnote Number, New", "Footnote", "Ctrl-F7,1,3"),
    ("Footnote Options", "Footnote", "Ctrl-F7,1,4"),
    ("Force Odd/Even Page", "Format", "Shft-F8,2,2"),
    ("Format", "Format", "Shft-F8"),
    ("Formula in a Cell (Table Edit)", "Columns/Table", "Alt-F7,5,2"),
    ("Formula Order in Tables", "Setup", "Shft-F1,3,O"),
    ("Formula Recognition while Typing", "Columns/Table", "Alt-F7,6,6"),
    ("Formula Results, Decimals of", "Setup", "Shft-F1,O,D"),
    ("Framed Window", "Setup", "Shft-F1,2,W"),
    ("Function Key Template", "Help", "F1,F1"),
    ("Functions for Formulas (Table Edit)", "Columns/Table", "Alt-F7,5,7"),
    ("Generate Tables and Indexes", "Mark Text", "Alt-F5,6,5"),
    ("Go to Page", "Goto", "Ctrl-Home"),
    ("Go to Shell (Command Prompt)", "Shell", "Ctrl-F1,1"),
    ("Grammar Check (LanguageTool)", "Spell", "Ctrl-F2,G"),
    ("Grammar Checker, Location", "Setup", "Shft-F1,6,G"),
    ("Graphics Lines", "Graphics", "Alt-F9,5"),
    ("Graphics Mode", "Screen", "Ctrl-F3,5"),
    ("Graphics Quality", "Print", "Shft-F7,G"),
    ("Hard Page Break", "Hard Page", "Ctrl-Enter"),
    ("Hard Space", "Home,Space", "Home,Space"),
    ("Header/Footer Distance", "Format", "Shft-F8,2,T"),
    ("Headers", "Format", "Shft-F8,2,3"),
    ("Help", "Help", "F1"),
    ("Hidden Text", "Font", "Ctrl-F8,6,1"),
    ("Hidden Text, Show", "Font", "Ctrl-F8,6,2"),
    ("History of a Document", "Text In/Out", "Ctrl-F5,6"),
    ("How Do I (Everyday Tasks)", "Menu Bar", "Alt-=,H,D"),
    ("HTML for E-mail, Save As", "Text In/Out", "Ctrl-F5,3,5"),
    ("Hyperlink", "Mark Text", "Alt-F5,8,1"),
    ("Hypertext", "Mark Text", "Alt-F5,8,6"),
    ("Hyphenation", "Format", "Shft-F8,1,1"),
    ("Indent", "->Indent", "F4"),
    ("Index, Mark Text for (Block On)", "Mark Text", "Alt-F5,3"),
    ("Initial Codes", "Setup", "Shft-F1,4,5"),
    ("Initialize Printer", "Print", "Shft-F7,7"),
    ("Insert / Typeover", "Typeover", "Ins"),
    ("Interface (5.1 Menus or 6.2 Boxes)", "Setup", "Shft-F1,2,I"),
    ("Italics", "Font", "Ctrl-F8,2,4"),
    ("Justification", "Format", "Shft-F8,1,3"),
    ("Keyboard Layout", "Setup", "Shft-F1,5"),
    ("Keyboard Layout, Edit", "Setup", "Shft-F1,5,7"),
    ("Keyboard Map", "Setup", "Shft-F1,5,8"),
    ("Labels", "Format", "Shft-F8,2,7"),
    ("Language", "Format", "Shft-F8,4,4"),
    ("Leave Block On After Formatting", "Setup", "Shft-F1,3,L"),
    ("Line Draw", "Screen", "Ctrl-F3,2"),
    ("Line Height", "Format", "Shft-F8,1,4"),
    ("Line Numbering", "Format", "Shft-F8,1,5"),
    ("Line Spacing", "Format", "Shft-F8,1,6"),
    ("Link (Hyperlink)", "Mark Text", "Alt-F5,8,1"),
    ("List Files", "List", "F5"),
    ("Location of Files", "Setup", "Shft-F1,6"),
    ("Look at a File", "List", "F5,Enter,6"),
    ("Look: Next and Previous Document", "List", "F5,Enter,6,1"),
    ("Macro Commands", "Macro Commands", "Ctrl-PgUp"),
    ("Macro, Define (Record)", "Macro Define", "Ctrl-F10"),
    ("Macro, Edit", "Macro Define", "Home,Ctrl-F10"),
    ("Macro, Run", "Macro", "Alt-F10"),
    ("Macros Recorded as (5.1 or 6.2)", "Setup", "Shft-F1,O,M"),
    ("Make It Fit", "Format", "Shft-F8,M"),
    ("Margin Release", "Margin Release", "Shft-Tab"),
    ("Margins, Left and Right", "Format", "Shft-F8,1,7"),
    ("Margins, Top and Bottom", "Format", "Shft-F8,2,5"),
    ("Master Document (Subdocument)", "Mark Text", "Alt-F5,2"),
    ("Math", "Columns/Table", "Alt-F7,3"),
    ("Menu Bar", "Menu Bar", "Alt-="),
    ("Menu Options", "Setup", "Shft-F1,2,4"),
    ("Merge", "Merge/Sort", "Ctrl-F9,1"),
    ("Merge Codes", "Merge Codes", "Shft-F9"),
    ("Merge Codes Written as (5.1 or 6.2)", "Setup", "Shft-F1,O,G"),
    ("Merge, Convert Old Codes", "Merge/Sort", "Ctrl-F9,3"),
    ("Merge, Data Table", "Merge Codes", "Shft-F9,8"),
    ("Merge, Run", "Merge/Sort", "Ctrl-F9,R"),
    ("Mouse", "Mouse", "click, drag, wheel"),
    ("Move Text (Block On)", "Move", "Ctrl-F4,1,1"),
    ("Name Search", "List", "F5,Enter,N"),
    ("Names of Cells (Table Edit)", "Columns/Table", "Alt-F7,5,8"),
    ("New Document", "Menu Bar", "Alt-=,F,N"),
    ("New Documents, Justification of", "Setup", "Shft-F1,O,N"),
    ("New Page", "Hard Page", "Ctrl-Enter"),
    ("New Version, Check for a", "Setup", "Shft-F1,3,N"),
    ("Normal Text (Attributes Off)", "Font", "Ctrl-F8,3"),
    ("Number Type of a Cell (Table Edit)", "Columns/Table", "Alt-F7,2,1,6"),
    ("Number Type of a Column (Table Edit)", "Columns/Table", "Alt-F7,2,2,5"),
    ("Number Type of the Table", "Columns/Table", "Alt-F7,6,5"),
    ("Open a Document", "Retrieve", "Shft-F10"),
    ("Open as Copy", "Menu Bar", "Alt-=,F,Y"),
    ("OpenDocument (.odt), Save As", "Text In/Out", "Ctrl-F5,3,3"),
    ("Original Keyboard", "Setup", "Shft-F1,5,6"),
    ("Outline", "Date/Outline", "Shft-F5,4"),
    ("Outline Bar", "Setup", "Shft-F1,2,O"),
    ("Outline Edit", "Outline Edit", "Ctrl-O"),
    ("Overstrike", "Format", "Shft-F8,4,5"),
    ("Page Borders", "Format", "Shft-F8,2,B"),
    ("Page Mode", "Screen", "Ctrl-F3,4"),
    ("Page Numbering", "Format", "Shft-F8,2,6"),
    ("Paper Size", "Format", "Shft-F8,2,7"),
    ("Paragraph Borders", "Format", "Shft-F8,1,B"),
    ("Paragraph Margins", "Format", "Shft-F8,1,P"),
    ("Paragraph Numbering", "Date/Outline", "Shft-F5,5"),
    ("Password", "Text In/Out", "Ctrl-F5,2"),
    ("PDF, Save As", "Text In/Out", "Ctrl-F5,3,2"),
    ("Print", "Print", "Shft-F7"),
    ("Print Color", "Font", "Ctrl-F8,5"),
    ("Print Multiple Pages", "Print", "Shft-F7,5"),
    ("Print Quality (Text, Graphics)", "Print", "Shft-F7,T or G"),
    ("Printer Functions", "Format", "Shft-F8,4,6"),
    ("Printer, Select", "Print", "Shft-F7,S"),
    ("QuickCorrect", "Setup", "Shft-F1,3,T"),
    ("QuickFinder", "List", "F5,F4"),
    ("QuickFormat", "Format", "Shft-F8,Q"),
    ("QuickList", "List", "F5,F6"),
    ("QuickMark, Find", "QuickMark", "Ctrl-F"),
    ("QuickMark, Set", "QuickMark", "Ctrl-Q"),
    ("Recovery after a Crash", "(automatic)", "at start-up"),
    ("Rectangle, Move or Copy (Block On)", "Move", "Ctrl-F4,3"),
    ("Redline", "Font", "Ctrl-F8,2,8"),
    ("Redline Method", "Format", "Shft-F8,3,4"),
    ("Redo", "Redo", "Ctrl-Y"),
    ("Repeat Value", "Esc", "F3 (Esc orig.)"),
    ("Replace", "Replace", "Alt-F2"),
    ("Retrieve a Document", "Retrieve", "Shft-F10"),
    ("Reveal Codes", "Reveal Codes", "Alt-F3 or F11"),
    ("Revisions (Earlier Versions)", "Text In/Out", "Ctrl-F5,6"),
    ("Rewrite the Screen", "Screen", "Ctrl-F3,3"),
    ("Ribbon", "Setup", "Shft-F1,2,N"),
    ("Right Mouse Button (QuickMenu)", "Setup", "Shft-F1,O,R"),
    ("RTF, Save As", "Text In/Out", "Ctrl-F5,3,4"),
    ("Ruler on Top", "Setup", "Shft-F1,2,U"),
    ("Save", "Save", "F10"),
    ("Save As (Word, PDF and Other Formats)", "Text In/Out", "Ctrl-F5,3"),
    ("Screen Font", "Setup", "Shft-F1,2,2,3"),
    ("Screen Size (Zoom)", "Setup", "Shft-F1,2,5"),
    ("Scroll Bar, Horizontal", "Setup", "Shft-F1,2,H"),
    ("Scroll Bar, Vertical", "Setup", "Shft-F1,2,V"),
    ("Search Backward", "<-Search", "Shft-F2"),
    ("Search Forward", "->Search", "F2"),
    ("Setup", "Setup", "Shft-F1"),
    ("Shell Command", "Shell", "Ctrl-F1,5"),
    ("Size of Text", "Font", "Ctrl-F8,1"),
    ("Smart Quotes", "Setup", "Shft-F1,3,T,1"),
    ("Sort", "Merge/Sort", "Ctrl-F9,2"),
    ("Sort and Setup of the File List", "List", "F5,Enter,Shft-F1"),
    ("Spell Check", "Spell", "Ctrl-F2"),
    ("Spell Check As You Type", "Setup", "Shft-F1,3,T,3"),
    ("Speller Setup", "Spell", "Ctrl-F2,S"),
    ("Spreadsheet, Import or Link", "Text In/Out", "Ctrl-F5,5"),
    ("Start Screen", "Setup", "Shft-F1,3,S"),
    ("Status Line, File Name", "Setup", "Shft-F1,2,7"),
    ("Strikeout", "Font", "Ctrl-F8,2,9"),
    ("Styles", "Style", "Alt-F8"),
    ("Subdivide Page", "Format", "Shft-F8,2,V"),
    ("Superscript / Subscript", "Font", "Ctrl-F8,1"),
    ("Supplemental Dictionary, Edit", "Spell", "Ctrl-F2,E"),
    ("Suppress (This Page Only)", "Format", "Shft-F8,2,8"),
    ("Switch Documents", "Switch", "Shft-F3"),
    ("Switch to a Document in the List", "Switch", "Home,Shft-F3"),
    ("Tab Align", "Tab Align", "Ctrl-F6"),
    ("Tab Set", "Format", "Shft-F8,1,8"),
    ("Table Edit (Cursor in a Table)", "Columns/Table", "Alt-F7"),
    ("Table of Authorities (Block On)", "Mark Text", "Alt-F5,4"),
    ("Table of Contents (Block On)", "Mark Text", "Alt-F5,1"),
    ("Tables", "Columns/Table", "Alt-F7,2"),
    ("Tables, Move or Copy (Table Edit)", "Columns/Table", "Alt-F7,Ctrl-F4"),
    ("Tabular Column, Move (Block On)", "Move", "Ctrl-F4,2"),
    ("Template Files, Location", "Setup", "Shft-F1,6,T"),
    ("Template, Keyboard", "Help", "F1,F1"),
    ("Templates", "Menu Bar", "Alt-=,F,L"),
    ("Text Box", "Graphics", "Alt-F9,3"),
    ("Text Mode (from Page Mode)", "Screen", "Ctrl-F3,4"),
    ("Text Quality", "Print", "Shft-F7,T"),
    ("Thesaurus", "Thesaurus", "Alt-F1"),
    ("Tile Windows", "Menu Bar", "Alt-=,E,T"),
    ("Track Changes", "Mark Text", "Alt-F5,7"),
    ("Typeover", "Typeover", "Ins"),
    ("Typing Aids", "Setup", "Shft-F1,3,T"),
    ("Typing Replaces Blocked Text", "Setup", "Shft-F1,3,R"),
    ("Undelete", "Cancel", "Esc (F1 orig.)"),
    ("Underline", "Underline", "F8"),
    ("Underline Spaces and Tabs", "Format", "Shft-F8,4,7"),
    ("Undo", "Undo", "Ctrl-Z"),
    ("Unicode Character by Number (U+1E62)", "Compose", "Ctrl-V,U,+"),
    ("Units of Measure", "Setup", "Shft-F1,3,8"),
    ("Uppercase / Lowercase (Block On)", "Switch", "Shft-F3"),
    ("Vertical Scroll Bar", "Setup", "Shft-F1,2,V"),
    ("View Document", "Print", "Shft-F7,6"),
    ("Watermarks", "Format", "Shft-F8,2,W"),
    ("Widow/Orphan Protection", "Format", "Shft-F8,1,9"),
    ("Window", "Screen", "Ctrl-F3,1"),
    ("Window at Start", "Setup", "Shft-F1,2,A"),
    ("Window Margin", "Setup", "Shft-F1,2,G"),
    ("Word Count", "Spell", "Ctrl-F2,6"),
    ("Word Documents (.docx, .doc, RTF)", "Retrieve", "Shft-F10"),
    ("WordPerfect 5.1 and 6 Documents", "Retrieve", "Shft-F10"),
    ("WordPerfect 5.1 Format, Save in", "Text In/Out", "Ctrl-F5,3,8"),
    ("WordPerfect 6 Extras, Show or Hide", "Setup", "Shft-F1,2,X"),
    ("WordPerfect 6 Format, Save in", "Text In/Out", "Ctrl-F5,3,9,3"),
    ("Work Like (5.1 or 6.2)", "Setup", "Shft-F1,O"),
    ("Zoom (in Page or Graphics Mode)", "Screen", "Ctrl-F3,5"),
    ("Zoom (Screen Size)", "Setup", "Shft-F1,2,5"),
    ("Zoom (View Document)", "Print", "Shft-F7,6"),
];

/// Help text for a function key: (title, lines).
fn key_help(f: Func) -> (&'static str, &'static [&'static str]) {
    use Func::*;
    match f {
        Cancel => (
            "Cancel",
            &[
                "Backs out of whatever you started: a prompt, a menu or a question",
                "goes away without changing anything.  Pressed while a macro runs,",
                "it stops the macro.",
                "",
                "Undelete",
                "When nothing else is going on, Cancel brings back what you deleted",
                "most recently.  The deleted text appears at the cursor; choose",
                "1 Restore to put it back, or 2 Previous Deletion to see the one",
                "before (the last three deletions are kept).",
                "",
                "With Block on, Cancel switches Block off.",
                "",
                "Ctrl-Z undoes your last change, step by step.",
            ],
        ),
        SearchFwd | SearchBack => (
            "Search",
            &[
                "Finds text or codes.  F2 searches forward (towards the end of the",
                "document), Shift-F2 backward.  Type what you are looking for after",
                "\"-> Srch:\" and press F2 again (or Esc) to start the search.",
                "",
                "Codes can be searched for by pressing their keys at the prompt:",
                "Enter gives [HRt], Tab [Tab], F6 [BOLD] (again: [bold]), F8 [UND],",
                "F4 [->Indent], Shift-F6 [Center], Ctrl-Enter [HPg].",
                "",
                "Lowercase letters find both lower- and uppercase; uppercase",
                "letters find only uppercase.",
                "",
                "Home before F2 extends the search into headers, footers, notes,",
                "box captions and text boxes: a match there opens that text.",
                "If nothing is found, \"* Not found *\" is shown.",
            ],
        ),
        Replace => (
            "Replace",
            &[
                "Replaces text or codes with something else.",
                "",
                "First you are asked \"w/Confirm?\" - answer Yes to approve every",
                "single replacement, No to replace all at once.  Then type the",
                "text to find, press F2, type the replacement and press F2 again.",
                "Codes are entered with their keys, as for Search.",
                "",
                "Leaving the replacement empty deletes every occurrence.",
            ],
        ),
        Help => (
            "Help",
            &[
                "Shows help.  On the first help screen, press a letter for the list",
                "of features beginning with that letter, or press any function key",
                "to read what that key does.  Press Help once more to see the",
                "keyboard template.  1 to 6 open the topics What's New, Glossary,",
                "Keystrokes, Error Messages, Macros and System Information.  Enter",
                "or the Space bar leaves Help.",
                "",
                "In a menu or a box, Help tells about that menu; Enter or Cancel",
                "goes back to it as it was.",
                "",
                "On the menu bar (Alt-=), Help also has How Do I, a list of",
                "everyday tasks that presses the keys for you, Coaches, lessons",
                "that take you through a task step by step in your own document,",
                "and the Tutorial, nine of the coaches as a course.",
            ],
        ),
        Indent => (
            "->Indent",
            &[
                "Indents the whole paragraph to the next tab stop.  All lines up",
                "to the next hard return [HRt] start there.  Press it several",
                "times to indent further.  Creates the [->Indent] code.",
            ],
        ),
        DblIndent => (
            "->Indent<-",
            &[
                "Indents the paragraph from both margins by one tab stop each,",
                "for quotations.  Creates the [->Indent<-] code.",
            ],
        ),
        List => (
            "List (List Files)",
            &[
                "Shows the files in a folder.  Press Enter to list the suggested",
                "folder, or type another one (\"=\" changes the default folder).",
                "With a home directory (Setup 6 Location of Files, 7 Documents),",
                "F5 always suggests it, and \"=\" changes the home directory.",
                "Press F5 twice to return to the list you looked at last.",
                "",
                "In the list, move with the arrow keys or the mouse and choose:",
                "1 Retrieve; 2 Delete; 3 Move/Rename; 4 Print; 5 Short/Long",
                "Display; 6 Look; 7 Other Directory; 8 Copy; 9 Find; N Name",
                "Search.  A double click opens a document.",
                "",
                "Q QuickList keeps names for the folders and files you use often.",
                "K QuickFinder searches the words of whole folders of documents",
                "through an index that you create once.  At the folder prompt,",
                "F6 opens the QuickList and F4 the QuickFinder.  7 Find Files in",
                "the QuickFinder searches a folder without an index, by file date",
                "or in a part of the documents, and several indexes at once.",
                "",
                "Word documents (.docx, .doc), RTF, plain text and WordPerfect",
                "5.1 and 6 files can all be opened directly from here.",
            ],
        ),
        Bold => (
            "Bold",
            &[
                "Switches bold on; press it again to switch it off.  With Block",
                "on, the blocked text is made bold.  Codes: [BOLD] [bold].",
            ],
        ),
        Underline => (
            "Underline",
            &[
                "Switches underlining on and off.  With Block on, the blocked",
                "text is underlined.  Codes: [UND] [und].",
            ],
        ),
        Exit => (
            "Exit",
            &[
                "Leaves the document.  You are asked \"Save document?\" - answer",
                "Yes to save it (you can change the name), then whether to leave",
                "the program or this document.",
                "",
                "In menus, Exit returns to the document and keeps your changes.",
                "When editing a footnote, header or macro, Exit finishes the",
                "editing.",
                "",
                "Nothing is ever lost: if you leave without saving, the last state",
                "is kept in the document history (Ctrl-F5, 6 Revisions; for a",
                "document without a name, Ctrl-F5, 6 on an empty screen).",
            ],
        ),
        EndField => ("End Field", &["Marks the end of a field in a secondary merge file: inserts", "{END FIELD} and a hard return."]),
        Save => (
            "Save",
            &[
                "Saves the document and lets you keep working.  The name you type",
                "can be any length, contain spaces, and include a folder or a",
                "network path (\\\\server\\share\\...).",
                "",
                "Documents are stored as Word files (.docx) unless you give",
                "another extension (Setup, Environment, F Default Save Format",
                "chooses another format for new documents).  Every save is also",
                "kept as a revision (Ctrl-F5, 6) and Word documents are saved",
                "automatically every few minutes (Setup, Environment, Backup).",
                "A document without a name is autosaved as BSW-Unsaved-....docx in",
                "the folder \"Blue Screen Writer 51 - Unsaved\" (in Documents or the",
                "home directory) until you save it under a name.",
                "",
                "With Block on, only the blocked text is saved.",
            ],
        ),
        RevealCodes => (
            "Reveal Codes",
            &[
                "Splits the screen: the lower part shows the text together with",
                "the hidden formatting codes, such as [BOLD] or [HRt].  The cursor",
                "is shown as a highlighted bar; codes can be deleted there with",
                "Del or Backspace.  Press the key again to close the window.",
                "",
                "On a special character the bar shows its number in the",
                "WordPerfect character set, as [Ā:1,92] (Compose types it), or its",
                "Unicode number where the set lacks it, as [Ḥ:U,1E24] (Compose",
                "types it as U,1E24 or U+1E24).",
                "",
                "The window size is set in Setup, Display.",
            ],
        ),
        Block => (
            "Block",
            &[
                "Marks a piece of text.  Press Block, then move the cursor (or",
                "type a character to extend to it, Enter to the end of the",
                "paragraph).  Then press the key for what to do with it: Bold,",
                "Underline, Font, Move (copy or cut), Delete, Save, Print, Switch",
                "(upper/lower case), Spell ...",
                "",
                "With the mouse, drag across the text to block it; a double",
                "click blocks a word.",
                "",
                "Shift with a cursor key also blocks while it moves; the next",
                "cursor key without Shift switches Block off again.",
            ],
        ),
        Setup => (
            "Setup",
            &[
                "Settings that stay in effect every time you start the program:",
                "",
                "1 Mouse; 2 Display (colours, screen size, menu options, Reveal",
                "Codes window); 3 Environment (backup, autosave, units, Alternate",
                "Keyboard); 4 Initial Settings (date format, initial codes, repeat",
                "value); 5 Keyboard Layout (choose, edit or map .WPK keyboards);",
                "6 Location of Files (7 Documents = your home directory, which",
                "F5 List Files always suggests; T Template Files; G Grammar",
                "Checker).",
                "",
                "Display also has U Ruler on Top, B Button Bar, N Ribbon,",
                "V Vertical Scroll Bar and O Outline Bar; I Interface (1 the 5.1",
                "menus, 2 the dialog boxes and menu bar of WordPerfect 6.2); and",
                "X, which shows or hides the choices that came from WordPerfect 6",
                "in the 5.1 menus.",
                "",
                "Environment also has T Typing Aids, L Leave Block On After",
                "Formatting, R Typing Replaces Blocked Text, O Formula Order in",
                "Tables, F Default Save Format, S Start Screen (its seconds, 0 =",
                "none) and N Check for a New Version at Start.",
            ],
        ),
        Switch => (
            "Switch",
            &[
                "Changes between the document you are in and the one you were in",
                "before - normally Doc 1 and Doc 2.  Up to nine documents can be",
                "open at the same time: Home, then 1-9 goes to that document, and",
                "Home, Shift-F3 lists them all.",
                "",
                "With Block on: 1 Uppercase; 2 Lowercase converts the blocked text.",
                "",
                "With the 6.2 interface, the Window menu can show all open",
                "documents at once: Tile or Cascade; Maximize ends it.",
            ],
        ),
        DateOutline => (
            "Date/Outline",
            &[
                "1 Date Text types today's date; 2 Date Code inserts a code that",
                "always shows the current date; 3 Date Format chooses how dates",
                "look (German month names are available in Setup).",
                "4 Outline, 5 Para Num and 6 Define number paragraphs.",
                "",
                "Ctrl-O is Outline Edit: Tab and Shift-Tab change the level of",
                "a numbered paragraph, Ctrl-Up and Ctrl-Down move it.  The",
                "Outline Bar (Setup, Display, O) shows or hides levels and body",
                "text with the mouse.",
            ],
        ),
        Center => (
            "Center",
            &["Centers the current line between the margins.  With Block on,", "the blocked lines are centered."],
        ),
        Print => (
            "Print",
            &[
                "Prints the full document, a page, or a block (Block on).",
                "3 Document on Disk prints a file.  4 Control Printer shows the",
                "print queue of your system: 1 Cancel Job(s), 4 Go, 5 Stop; * marks",
                "a job, A all of them.  5 Multiple Pages: 2,4-5 or 3-; o or e first",
                "for the odd or even pages, s for the summary, d for the last page",
                "first.  6 View Document shows the pages as they will print, also",
                "5 Thumbnails and 6 Zoom (+ and - zoom too).",
                "",
                "Options: S Select Printer; B Binding Offset; O Booklet; N Number",
                "of Copies; U Copies Generated by; G Graphics and T Text Quality;",
                "J Print Job Graphically (every page as one picture); L Collate",
                "Copies (copy after copy, or page after page); R Printer",
                "Properties (the dialog of your system for the printer).",
                "",
                "6.2 interface: 4 Multiple Pages (also odd/even, summary, booklet,",
                "last page first), 6 Control Printer, 7 Print Preview (with",
                "thumbnails and zoom), 8 Initialize Printer, O Output Options.",
                #[cfg(not(target_os = "macos"))]
                "PDF: the printer \"Microsoft Print to PDF\", or Ctrl-F5, 3, 2.",
                #[cfg(target_os = "macos")]
                "PDF: the printer \"macOS: PDF to Desktop\", or Ctrl-F5, 3, 2.",
            ],
        ),
        Format => (
            "Format",
            &[
                "1 Line: hyphenation, justification, line spacing, margins, tabs;",
                "B Paragraph Borders.",
                "2 Page: centering, headers, footers, margins, page numbers, paper;",
                "W Watermarks, E Envelope, B Page Borders, V Subdivide Page,",
                "L Double-sided Printing, D Delay Codes (codes that take effect",
                "a number of pages later).",
                "3 Document: display pitch, initial codes, summary.",
                "4 Other: advance, conditional end of page, language, and more.",
                "5 Overstrike there prints characters on top of each other.  In",
                "its prompt F6, F8 and Ctrl-F8 give a character attributes of its",
                "own: Ctrl-F8 1 2, a period, Ctrl-F8 1 2, H is an H with a dot",
                "below.  Reveal Codes: [Ovrstk:[SUBSCPT].[subscpt]H].",
                "M Make It Fit: changes margins, font size or line spacing until",
                "the document fills the number of pages you want.",
                "Q QuickFormat: copies the fonts and attributes (or also the",
                "paragraph format) at the cursor to other text.",
                "",
                "While typing a value, Enter accepts it; Exit accepts it too and",
                "returns to the menu.",
            ],
        ),
        MergeCodes => ("Merge Codes", &["Inserts merge codes into a primary file: Field, End Record,", "Input, Page Off, Next Record and the merge programming commands."]),
        Retrieve => (
            "Retrieve",
            &[
                "Opens a document.  Type its name (and folder).  If a document is",
                "already on the screen, you are asked whether to insert the file",
                "at the cursor.",
                "",
                "Word (.docx, .doc), RTF, OpenDocument, plain text and",
                "WordPerfect 5.1 and 6 documents are recognised automatically.",
            ],
        ),
        Thesaurus => (
            "Thesaurus",
            &[
                "Looks up synonyms and antonyms for the word at the cursor.",
                "Press the letter in front of a word after choosing 1 Replace Word",
                "to put it into the document.",
                "",
                "In the 6.2 interface Alt-F1 opens the Writing Tools box: 1 Speller,",
                "2 Thesaurus, 3 Grammar, 4 Document Information, 5 Disable",
                "Speller/Grammar (from the cursor on; again: checking on again),",
                "6 QuickCorrect (corrections while you type).",
            ],
        ),
        MarkText => (
            "Mark Text",
            &[
                "Marks text for an index, a table of contents, lists and",
                "cross-references, defines and generates them, handles master",
                "documents, Compare Documents and redline/strikeout.",
                "",
                "7 Track Changes: switch change tracking on or off, move to the",
                "next change, accept or reject changes, or compare the document",
                "with the version on disk.  Insertions are shown in green,",
                "deletions in red, and Word sees them as tracked changes.",
                "",
                "8 Bookmark/Link: 1 Hyperlink; 2 Bookmark; 3 Go to Bookmark;",
                "4 Open Link at Cursor.  Ctrl-Q sets the QuickMark, a bookmark",
                "of its own, and Ctrl-F goes back to it.",
            ],
        ),
        FlushRight => ("Flush Right", &["Aligns the line at the right margin.  With Block on, the", "blocked lines are aligned right."]),
        ColumnsTable => (
            "Columns/Table",
            &[
                "1 Columns; 2 Tables; 3 Math.  Tables: 1 Create asks for the",
                "number of columns and rows.  Inside a table the key opens Table",
                "Edit, where columns can be widened, rows inserted and deleted",
                "(in the 6.2 interface it opens Columns/Tables there too, and",
                "Alt-F11 is Table Edit).",
                "",
                "Table Edit: 1 Size; 2 Format (cell: 1 Type, 2 Attributes, 3 Justify,",
                "4 Vertical Alignment, 5 Lock, 6 Number Type; column: 1 Width to",
                "7 Decimal Distance; row height); 3 Lines; 4 Header; 5 Math (1 Calculate,",
                "2 Formula, 3 Copy Formula, 7 Functions, 8 Names, 9 Fill for the",
                "blocked cells); 6 Options (5 Number Type of the Table, 6 Formula",
                "Recognition while Typing); 7 Join; 8 Split.  Move (Ctrl-F4)",
                "moves or copies a block of cells, a row or a column.",
                "",
                "3 Math, 5 Floating Cell puts a formula into ordinary text.",
            ],
        ),
        Style => ("Style", &["Creates, edits and applies styles (paired, open and outline", "styles), and saves or retrieves style libraries."]),
        Graphics => ("Graphics", &["Figures, tables, text boxes, user boxes and equations, and", "horizontal or vertical lines.  Pictures: WPG, PNG, JPEG, BMP, GIF,", "PCX, TIFF, TGA, MacPaint, GEM IMG, CGM, WMF, HPGL, DXF and EPS.", "", "7 Borders: 1 Paragraph; 2 Page puts a border, with a fill if", "you like, around the paragraphs or pages from the cursor on;", "3 Columns a line between text columns or a box around them."]),
        Macro => (
            "Macro",
            &[
                "Runs a macro: type its name at \"Macro:\" and press Enter.",
                "Macros named ALTx.WPM run directly with Alt and that letter.",
                "WordPerfect 5.1 macros (.WPM) work unchanged, including the",
                "programming commands.",
                "",
                "Cancel stops a running macro.",
            ],
        ),
        MacroDefine => (
            "Macro Define",
            &[
                "Records a macro.  Type a name (or press Alt and a letter), then a",
                "description.  \"Macro Def\" blinks while everything you type is",
                "recorded; press Macro Define again to finish.",
                "",
                "If the macro exists: 1 Replace; 2 Edit; 3 Description.",
                "Home, Macro Define opens the macro editor directly.",
                "",
                "In the macro editor the arrow keys move over the commands, Ctrl-",
                "PgUp lists the programming commands, Ctrl-V inserts the next key",
                "as a command (e.g. {Enter}), and Exit saves the macro.",
            ],
        ),
        Shell => (
            "Shell",
            &[
                "1 Go to Shell opens a Windows command prompt in the current",
                "folder (type EXIT there to close it).",
                "",
                "2 Save puts the Block (without one, the document) on the",
                "clipboard of your system, 3 Append puts it behind what is",
                "there, 4 Retrieve pastes the clipboard at the cursor.",
                "",
                "5 DOS Command runs a single command and shows what it",
                "printed.  Press any key to return to your document.",
            ],
        ),
        Spell => (
            "Spell",
            &[
                "Checks spelling of a word, the page or the whole document, in",
                "the language of the text (German, English, French, Spanish ...).",
                "Unknown words can be skipped, added, edited or replaced by a",
                "suggestion (press its letter).  6 Count counts the words.",
                "7 Change Language chooses the dictionary.",
                "",
                "G Grammar checks the page or the document through a LanguageTool",
                "server on your own computer (Setup, Location of Files, G).",
            ],
        ),
        Screen => (
            "Screen",
            &[
                "1 Window: the split screen (the number of lines of the window).",
                "2 Line Draw (draw boxes with the arrow keys); 3 Rewrite redraws",
                "the screen (Screen twice does it too).",
                "",
                "Framed windows: from the menu bar (Alt-=, Edit, Window Frame) a",
                "document gets a frame of its own: Frame, Minimize, Maximize,",
                "Move, Size; Tile and Cascade frame all open documents.  Drag the",
                "title line with the mouse to move a frame.  In the 6.2 interface",
                "Ctrl-F3, 1 is the box Window with these choices (L: split screen).",
                "",
                "4 Page Mode shows the document as its pages while you type:",
                "the real fonts, the paper with its margins, headers, footers and",
                "footnotes.  5 Graphics Mode shows the real fonts too, but the",
                "text only.  In these two modes the menu has 4 Text Mode, the",
                "way back, and 5 Zoom (in percent; 0 is the page width).",
            ],
        ),
        Move => (
            "Move",
            &[
                "Moves or copies a sentence, paragraph or page - or, with Block",
                "on, the blocked text.  Choose 1 Move (cut) or 2 Copy, move the",
                "cursor to the new place and press Enter.",
                "",
                "4 Retrieve puts the last moved or copied text in again.",
                "",
                "With Block on: 2 Tabular Column takes the column between two",
                "tabs that the block's start and end stand in, on every line of",
                "the block; 3 Rectangle the characters between the screen columns",
                "of its two corners.  Both are shown highlighted, and 4 Retrieve",
                "puts them back in as a column or rectangle at the cursor.",
                "4 Append adds the text to the end of a file on disk.",
            ],
        ),
        TextInOut => (
            "Text In/Out",
            &[
                "1 DOS Text: save or open plain text files (3 Retrieve joins",
                "the lines of a paragraph: line ends become soft returns).",
                "2 Password: 1 Add/Change; 2 Remove.",
                "3 Save As: Word (.docx), PDF, OpenDocument, RTF, HTML, text,",
                "WordPerfect 5.1 (.wp5); 9 More has WordPerfect 6 (.wpd).",
                "4 Comment: notes in the document that are not printed.",
                "5 Spreadsheet: import or link a spreadsheet.",
                "6 Revisions: every saved version of this document, with date and",
                "time - open or restore an earlier version.  On an empty screen it",
                "lists documents that were never saved (left without saving).",
                "7 Document Info counts words, characters, lines and pages.",
                "8 Link/Bookmark: hyperlinks and bookmarks (also Alt-F5, 8).",
            ],
        ),
        TabAlign => ("Tab Align", &["Aligns text on the alignment character (normally the decimal", "point) at the next tab stop."]),
        Footnote => (
            "Footnote",
            &[
                "1 Footnote; 2 Endnote.  Create opens an empty note: type the",
                "text and press Exit.  Edit asks for the note number.",
                "3 New Number: the next note gets that number.  4 Options:",
                "spacing, the style of the number in the text and in the note,",
                "numbers, letters or characters, numbers starting again on each",
                "page, the line above the footnotes, footnotes at the bottom of",
                "the page or right below the text.",
                "3 Endnote Placement: the endnotes up to there print at that",
                "place instead of at the end of the document.",
            ],
        ),
        Font => (
            "Font",
            &[
                "1 Size (superscript, subscript, fine ... extra large);",
                "2 Appearance (bold, underline, double underline, italics,",
                "outline, shadow, small caps, redline, strikeout);",
                "3 Normal ends all attributes; 4 Base Font chooses the typeface",
                "(all Windows fonts); 5 Print Color: the text that follows in",
                "black, white, red, green, blue, yellow, magenta, cyan, orange,",
                "gray, brown or a mixture of your own.",
                "6 Other: 1 Hidden Text (text that can be hidden on the screen",
                "and in print); 2 Show All Hidden Text; 3 Drop Cap (a large first",
                "letter for the paragraph).",
            ],
        ),
        MergeSort => ("Merge/Sort", &["1 Merge combines a primary file (form letter) with a secondary", "file (addresses); 2 Sort sorts lines, paragraphs or records,", "or selects records."]),
        Esc => (
            "Esc (Repeat)",
            &[
                "Repeats the next key or character several times.  Press it,",
                "type a number (default 8), then the key: e.g. Esc, 20, Down",
                "moves the cursor down 20 lines.",
                "",
                "On the Alternate keyboard this is F3, and Esc is Cancel.",
            ],
        ),
        MenuBar => (
            "Menu Bar",
            &[
                "Alt-= shows the menu bar at the top: File, Edit, Search,",
                "Layout, Mark, Tools, Font, Graphics, Help.  Press the highlighted",
                "letter or Enter to open a menu, move with the arrow keys, and",
                "choose with Enter or the highlighted letter.  Cancel goes back.",
                "",
                "The right mouse button also opens the menu bar, and you can click",
                "the entries.  In Setup, Display, Menu Options the bar can stay",
                "visible all the time.",
                "",
                "With the 6.2 interface (Setup, Display, I) the bar is always",
                "shown and has the menus of WordPerfect 6.2: File, Edit, View,",
                "Layout, Tools, Font, Table, Graphics, Window, Help.",
            ],
        ),
        Compose => (
            "Compose",
            &[
                "Types special characters.  Press Ctrl-V, then two characters that",
                "make up the one you want: a and \" gives ä, s and s gives ß, e and",
                "' gives é, c and , gives ç ...",
                "",
                "Any Unicode character by its number: Ctrl-V, U+1E62 (or U,1E62),",
                "Enter gives Ṣ.",
                "Ctrl-V twice: a table of the WordPerfect characters and of",
                "Unicode blocks to pick from.",
            ],
        ),
        GoTo => (
            "Go to",
            &[
                "Ctrl-Home, then a page number and Enter jumps to that page.",
                "Ctrl-Home and a character jumps to its next occurrence;",
                "Ctrl-Home, Up / Down goes to the top / bottom of the page.",
            ],
        ),
        Home | Left | Right | Up | Down | End | PgUp | PgDn | WordLeft | WordRight | ScreenUp | ScreenDown | ParaUp | ParaDown => (
            "Cursor Keys",
            &[
                "Arrows move by character and line; Ctrl-Left / Right by word;",
                "Ctrl-Up / Down by paragraph.  Home, arrow goes to the edge of",
                "the screen; Home, Home, arrow to the start or end of the",
                "document; End to the end of the line.  PgUp / PgDn move by page,",
                "grey - / + by screen.",
                "",
                "With the mouse: click to place the cursor, use the wheel to",
                "scroll.",
            ],
        ),
        Typeover => ("Typeover", &["Ins switches between inserting and typing over existing text.", "\"Typeover\" is shown on the status line while it is on."]),
        Backspace | Del | DelWord | DelEol | DelEop => (
            "Deleting",
            &[
                "Backspace deletes the character to the left, Del the one at the",
                "cursor.  Ctrl-Backspace deletes a word, Ctrl-End to the end of",
                "the line, Ctrl-PgDn to the end of the page.  Hidden codes ask",
                "before they are deleted.  Cancel brings deletions back.",
            ],
        ),
        Tab | MarRel => ("Tab", &["Moves to the next tab stop.  Shift-Tab is Margin Release.", "In a table, Tab moves to the next cell."]),
        Enter | HardPage => (
            "Enter",
            &["Ends a paragraph ([HRt]).  Ctrl-Enter starts a new page ([HPg])."],
        ),
        MacroCommands => (
            "Macro Commands",
            &[
                "Ctrl-PgUp while recording a macro: 1 Pause; 2 Display; 3 Assign",
                "a variable; 4 Comment.  In the macro editor it lists all the",
                "programming commands ({IF}, {ASSIGN}, {CHAR} ...) to insert.",
            ],
        ),
        CtrlLetter('Z') => ("Undo", &["Ctrl-Z takes back the last change.  Press it again to go further", "back.  Ctrl-Y does again what Ctrl-Z took back."]),
        ItemLeft | ItemRight | ItemUp | ItemDown | AltHome => (
            "Item Keys",
            &["Alt and an arrow key move to the neighbouring cell in a table."],
        ),
        Keyboard => ("Keyboard", &["Opens Setup: Keyboard Layout."]),
        // the keys of the 6.2 interface that 5.1 does not have
        Other(crate::keys::K62_SWITCH_TO) => (
            "Switch To",
            &[
                "The list of the open documents: choose one to go to it (as",
                "Home, Shift-F3 does).  F3 in the 6.2 interface with the keyboard",
                "of 6.2; with the original keyboard F3 is Help.  Repeat is Ctrl-R.",
            ],
        ),
        Other(crate::keys::K62_OUTLINE) => (
            "Outline",
            &[
                "The Outline box: begin and end an outline, its style and levels,",
                "hide and show, move and copy.  Ctrl-F5 in the 6.2 interface, where",
                "5.1 has Text In/Out: Save As is F10 there, and Password,",
                "Revisions and the other choices are in the File menu (Alt-=).",
            ],
        ),
        Other(crate::keys::K62_TAB_SET) => (
            "Tab Set",
            &["Sets the tab stops from the cursor on, on a ruler (as Shift-F8,", "Line, Tab Set does).  Ctrl-F11 in the 6.2 interface."],
        ),
        Other(crate::keys::K62_TABLE_EDIT) => (
            "Table Edit",
            &[
                "With the cursor in a table: Table Edit, whose keys change the",
                "columns, rows, lines and formulas of the table (Alt-F7 there in",
                "the 5.1 interface; in 6.2 Alt-F7 opens Columns/Tables).",
                "Outside a table it asks for one.  Alt-F11 in the 6.2 interface.",
            ],
        ),
        Other(crate::keys::K62_BOOKMARK) => (
            "Bookmark",
            &["The Bookmark box: create a bookmark, find one, the QuickMark (as", "Alt-F5, Bookmark does).  Shift-F12 in the 6.2 interface."],
        ),
        Other(crate::keys::K62_SAVE) => (
            "Save",
            &[
                "Saves the document under its name at once, without a box; a",
                "document without a name gets the box Save Document.  F10, Save",
                "As, always shows the box: another name, a format, a password.",
                "Ctrl-F12 in the 6.2 interface.",
            ],
        ),
        Other(crate::keys::K62_ENVELOPE) => (
            "Envelope",
            &["An envelope for the letter on the screen, its address taken from", "the letter (as Shift-F8, Page, Envelope).  Alt-F12 in the 6.2 interface."],
        ),
        _ => ("Help", &["There is no help for this key."]),
    }
}

const TEMPLATE: &[(&str, &str, &str, &str, &str)] = &[
    // key, Ctrl, Shift, Alt, plain
    ("F1", "Shell", "Setup", "Thesaurus", "Cancel"),
    ("F2", "Spell", "<-Search", "Replace", "->Search"),
    ("F3", "Screen", "Switch", "Reveal Codes", "Help"),
    ("F4", "Move", "->Indent<-", "Block", "->Indent"),
    ("F5", "Text In/Out", "Date/Outline", "Mark Text", "List"),
    ("F6", "Tab Align", "Center", "Flush Right", "Bold"),
    ("F7", "Footnote", "Print", "Columns/Table", "Exit"),
    ("F8", "Font", "Format", "Style", "Underline"),
    ("F9", "Merge/Sort", "Merge Codes", "Graphics", "End Field"),
    ("F10", "Macro Define", "Retrieve", "Macro", "Save"),
    ("F11", "", "", "", "Reveal Codes"),
    ("F12", "", "", "", "Block"),
];

/// The lines of the template for the keyboard in use (Alternate: F1
/// Help, F3 Repeat; Esc Cancel is on the line under it).
fn template_lines(wp: &Wp) -> Vec<String> {
    let alt = wp.keyboard.is_none() && wp.alternate_keys;
    TEMPLATE
        .iter()
        .map(|(k, c, s, a, p)| {
            let p = match (alt, *k) {
                (true, "F1") => "Help",
                (true, "F3") => "Repeat",
                _ => p,
            };
            format!("{k:<6}{c:<16}{s:<16}{a:<16}{p}")
        })
        .collect()
}

impl Help {
    fn at(page: Page) -> Box<Help> {
        Box::new(Help { page, sel: 0, prev: Vec::new(), search: None, ctx: None, btn: crate::dlg::Focus::new(help62::LOOK) })
    }

    /// Pages of the index for `letter`.
    fn index_pages(letter: char, per_page: usize) -> Vec<Vec<&'static (&'static str, &'static str, &'static str)>> {
        let items: Vec<_> = INDEX.iter().filter(|(f, _, _)| f.chars().next().map(|c| c.to_ascii_uppercase()) == Some(letter)).collect();
        let mut pages: Vec<Vec<_>> = items.chunks(per_page.max(1)).map(|c| c.to_vec()).collect();
        if pages.is_empty() {
            pages.push(Vec::new());
        }
        pages
    }

    fn per_page(rows: usize) -> usize {
        rows.saturating_sub(6)
    }
}

impl Screen for Help {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn kind(&self) -> ScreenKind {
        ScreenKind::Help
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.select62(wp, n, double)
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.x interface has a bar, a list and buttons
        if crate::dlg::on() {
            if let Some(out) = self.key62(wp, i) {
                return out;
            }
        }
        if let Some(out) = self.key_topic(wp, i) {
            return out;
        }
        match i {
            Input::Func(Func::Enter) | Input::Char(' ') | Input::Char('0') | Input::Func(Func::Exit) => Outcome::Close,
            Input::Func(Func::Cancel | Func::Esc) if self.ctx.is_some() => Outcome::Close,
            Input::Func(Func::Help) => {
                self.page = if self.page == Page::Start { Page::Template } else { Page::Start };
                Outcome::Keep
            }
            Input::Char(c) if c.is_ascii_alphabetic() => {
                let l = c.to_ascii_uppercase();
                self.page = match self.page {
                    Page::Index(x, n) if x == l => {
                        let pages = Help::index_pages(l, Help::per_page(wp.rows)).len();
                        Page::Index(l, (n + 1) % pages)
                    }
                    _ => Page::Index(l, 0),
                };
                Outcome::Keep
            }
            Input::Char('1') if self.page == Page::Template => Outcome::Keep,
            Input::Func(f) => {
                self.page = Page::Key(*f);
                Outcome::Keep
            }
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 24 {
            return self.draw62(wp, g);
        }
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        let und = st.flags(F_UNDER);
        g.clear(st);
        let bottom = |g: &mut Grid| {
            let r = g.rows - 1;
            let c = g.text(0, r, "Selection: ", hi);
            g.text(c, r, "0", wp.strong());
            g.text(50, r, "(Press ENTER to exit Help)", st);
            g.cursor = Some((c, r));
        };
        match self.page {
            Page::Start => {
                g.text(0, 0, "Help", hi);
                g.text(80 - 22, 0, "Blue Screen Writer 51", st);
                let lines = [
                    "",
                    "",
                    "     Press any letter to get an alphabetical list of features.",
                    "",
                    "          The list shows the features that start with that letter",
                    "          and the key (and keystrokes) that use them.  Then press",
                    "          that key to read how the feature works.",
                    "",
                    "",
                    "     Press any function key to get information about the use of the key.",
                    "",
                    "          Some keys show a menu; their help describes the choices.",
                    "          Press HELP again to display the keyboard template.",
                    "",
                    "",
                    "     Modern extras: mouse support, Alt-= menu bar, Ctrl-Z undo,",
                    "     Word documents (.docx), PDF, track changes (Alt-F5, 7),",
                    "     revisions of every save (Ctrl-F5, 6), autosave and crash recovery.",
                    "     From WordPerfect 6: Page Mode, borders, Coaches, the 6.2 interface.",
                ];
                for (k, l) in lines.iter().enumerate() {
                    g.text(0, 1 + k, l, st);
                }
                if crate::dlg::extras() && g.rows >= 25 {
                    for (k, l) in Help::EXTRAS.iter().enumerate() {
                        g.text(0, 21 + k, l, st);
                    }
                }
                bottom(g);
            }
            Page::Template => {
                g.text(0, 0, "Function Key Template", hi);
                g.text(2, 2, "Key   Ctrl            Shift           Alt             Plain", und);
                for (r, l) in template_lines(wp).iter().enumerate() {
                    g.text(2, 3 + r, l, st);
                }
                let y = 4 + TEMPLATE.len();
                let alt = if wp.keyboard.is_none() && wp.alternate_keys {
                    "Alternate keyboard is on: F1 = Help, Esc = Cancel, F3 = Repeat (Esc)."
                } else {
                    "Original keyboard: F1 = Cancel, F3 = Help, Esc = Repeat."
                };
                g.text(2, y, alt, st);
                g.text(2, y + 1, "Alt-= Menu Bar   Ctrl-Z Undo   Ctrl-V Compose   Ctrl-PgUp Macro Commands", st);
                g.text(2, y + 2, "Mouse: click = cursor, drag = block, right button = menu bar.", st);
                bottom(g);
            }
            Page::Index(l, n) => {
                let pages = Help::index_pages(l, Help::per_page(g.rows));
                let n = n.min(pages.len() - 1);
                let title = if n > 0 { format!("Features [{l}] (continued)") } else { format!("Features [{l}]") };
                g.text(0, 0, &title, hi);
                g.text(39, 0, "Key", hi);
                g.text(57, 0, "Keystrokes", hi);
                if pages[n].is_empty() {
                    g.text(0, 2, &format!("(No features beginning with {l}.)"), st);
                }
                for (k, (feat, key, ks)) in pages[n].iter().enumerate() {
                    g.text(0, 2 + k, feat, st);
                    g.text(39, 2 + k, key, st);
                    g.text(57, 2 + k, crate::help_keys62::keys(feat, ks), st);
                }
                if pages.len() > 1 {
                    let msg = format!("More... Press {} to continue.", l.to_ascii_lowercase());
                    g.text(0, g.rows - 3, &msg, hi);
                }
                bottom(g);
            }
            Page::Key(f) => {
                let (title, lines) = key_help(f);
                let keyname = key_label(wp, f);
                let t = if keyname.is_empty() { title.to_string() } else { format!("{title} ({keyname})") };
                g.text(5, 0, &t, hi);
                for (k, l) in lines.iter().enumerate() {
                    if 2 + k >= g.rows - 3 {
                        break;
                    }
                    g.text(5, 2 + k, l, st);
                }
                if let Some(c) = &self.ctx {
                    g.text(5, g.rows - 3, &format!("Help for {c}.  Enter or Cancel goes back to it."), hi);
                }
                bottom(g);
            }
            Page::Topic(t) => self.draw_topic(wp, g, t),
        }
    }
}

/// Which key does `f` on the active keyboard (for the help title).
fn key_label(wp: &Wp, f: Func) -> String {
    let alt = wp.keyboard.is_none() && wp.alternate_keys;
    for (k, c, s, a, p) in TEMPLATE {
        let key = |m: &str| format!("{m}{k}");
        let name = crate::keys::Func::macro_name(f);
        let n = name.trim_matches(|c| c == '{' || c == '}');
        let eq = |x: &str| !x.is_empty() && x.replace("->", "").replace("<-", "").replace('/', "").eq_ignore_ascii_case(&n.replace('/', ""));
        if eq(p) {
            if alt && *k == "F1" {
                return "Esc".into();
            }
            if alt && *k == "F3" {
                return "F1".into();
            }
            return key("");
        }
        if eq(c) {
            return key("Ctrl-");
        }
        if eq(s) {
            return key("Shift-");
        }
        if eq(a) {
            return key("Alt-");
        }
    }
    match f {
        Func::Esc if alt => "F3".into(),
        Func::Esc => "Esc".into(),
        Func::MenuBar => "Alt-=".into(),
        Func::Compose => "Ctrl-V".into(),
        Func::GoTo => "Ctrl-Home".into(),
        Func::MacroCommands => "Ctrl-PgUp".into(),
        Func::CtrlLetter('Z') => "Ctrl-Z".into(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    #[test]
    fn help_pages() {
        let mut wp = Wp::new(80, 25);
        open(&mut wp);
        assert!(screen(&wp).contains("Press any letter"));
        wp.input(Input::Char('m'));
        let s = screen(&wp);
        assert!(s.contains("Features [M]") && s.contains("Macro, Edit") && s.contains("Home,Ctrl-F10"), "{s}");
        wp.input(Input::Func(Func::Bold));
        let s = screen(&wp);
        assert!(s.contains("Bold (F6)"), "{s}");
        // every picture format the program reads
        wp.input(Input::Func(Func::Graphics));
        let s = screen(&wp);
        assert!(s.contains("WPG, PNG, JPEG, BMP, GIF,") && s.contains("PCX, TIFF, TGA, MacPaint, GEM IMG, CGM, WMF, HPGL, DXF and EPS."), "{s}");
        wp.input(Input::Func(Func::Shell));
        assert!(screen(&wp).contains("Go to Shell"));
        wp.input(Input::Func(Func::Help));
        wp.input(Input::Func(Func::Help));
        assert!(screen(&wp).contains("Function Key Template"));
        // the keyboard in use: Alternate F1 Help, F3 Repeat; original F1 Cancel, F3 Help
        let row = |wp: &Wp, k: &str| screen(wp).lines().find(|l| l.trim_start().starts_with(&format!("{k:<6}"))).unwrap_or("").trim_end().to_string();
        assert!(row(&wp, "F1").ends_with("Thesaurus       Help") && row(&wp, "F3").ends_with("Reveal Codes    Repeat"), "{}", screen(&wp));
        wp.alternate_keys = false;
        assert!(row(&wp, "F1").ends_with("Thesaurus       Cancel") && row(&wp, "F3").ends_with("Reveal Codes    Help"), "{}", screen(&wp));
        wp.alternate_keys = true;
        wp.input(Input::Func(Func::Enter));
        assert!(!wp.has_screens());
    }

    #[test]
    fn index_is_sorted_and_fits() {
        for w in INDEX.windows(2) {
            let a = w[0].0.chars().next().unwrap().to_ascii_uppercase();
            let b = w[1].0.chars().next().unwrap().to_ascii_uppercase();
            assert!(a <= b, "{} / {}", w[0].0, w[1].0);
        }
        for (f, k, _) in INDEX {
            assert!(f.len() <= 38 && k.len() <= 17, "{f}");
        }
    }
}
