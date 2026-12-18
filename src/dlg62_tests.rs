//! The 6.2 interface (Setup, Display, Interface): its boxes carry the
//! numbers of the real 6.2, each number opens what it names, and the 5.1
//! menus are what they were.

use crate::doc::{Code, El};
use crate::fmt::Fmt;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

/// A document with some text, the interface chosen, `f` pressed and `k` typed.
fn open(boxes: bool, f: F, k: &str) -> Wp {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    crate::dlg::set(boxes);
    if boxes {
        wp.settings.interface = "62".into();
    }
    keys(&mut wp, "some text");
    wp.input(Input::Func(f));
    keys(&mut wp, k);
    wp
}

/// The box behind `f`, `k` in the 6.2 interface shows all of `want`.
fn shows(f: F, k: &str, want: &[&str]) -> Wp {
    let wp = open(true, f, k);
    let s = screen(&wp);
    for w in want {
        assert!(s.contains(w), "{f:?} {k}: no \"{w}\" in\n{s}");
    }
    wp
}

fn codes(wp: &Wp) -> String {
    crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
}

fn has(wp: &Wp, f: impl Fn(&Code) -> bool) -> bool {
    wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(c) if f(c)))
}

#[test]
fn format_boxes_have_the_numbers_of_6_2() {
    shows(F::Format, "", &["1. Line...", "2. Margins...", "3. Page...", "4. Document...", "5. Header/Footer/Watermark...", "6. Character...", "7. Other...", "8. Make It Fit...", "9. QuickFormat..."]);
    let wp = shows(F::Format, "1", &["Line Format", "1. Tab Set", "2. Justification", "3. Line Spacing", "4. Line Numbering", "5. Paragraph Borders", "6. [ ] Hyphenation", "8. Line Height"]);
    assert!(!screen(&wp).contains("Widow"), "Widow/Orphan is in Other Format");
    shows(F::Format, "14y", &["Line Numbering Format", "2. Starting Number", "4. Number Every", "6. Position of Number", "7. Restart Numbering", "8. Count Blank Lines"]);
    shows(F::Format, "2", &["Margin Format", "1. Left Margin", "4. Bottom Margin"]);
    shows(F::Format, "31", &["Page Numbering", "1. Page Number Position...", "2. Page Number...", "6. Page Number Format", "7. Insert Formatted Page Number"]);
    shows(F::Format, "39", &["Suppress (This Page Only)", "1. Header A", "2. Header B", "3. Footer A", "4. Footer B", "7. Page Numbering", "8. Print Page Number at Bottom Center", "A. Suppress All"]);
    shows(F::Format, "4", &["Document Format", "1. Document Initial Codes...", "2. Initial Codes Setup...", "3. Initial Font...", "4. Summary...", "5. Redline Method", "7. Display Pitch:", "(■) Automatic", "( ) Manual", "8. [ ] Baseline Placement"]);
    shows(F::Format, "5", &["Header/Footer/Watermark", "1. Headers", "2. Footers", "3. Watermarks"]);
    shows(F::Format, "51a", &["Header A", "1. (■) All Pages", "2. ( ) Even Pages", "3. ( ) Odd Pages", "Create", "Edit", "Off", "Cancel"]);
    shows(F::Format, "6", &["Character Format", "1. Decimal/Align Character", "2. Thousands Separator", "5. Create Overstrike...", "6. Edit Overstrike...", "8. Drop Cap..."]);
    let wp = shows(F::Format, "7", &["Other Format", "1. [ ] Block Protect", "2. [ ] Conditional End of Page", "Number of Lines to Keep Together:  0", "3. [ ] Widow/Orphan Protect", "4. [ ] End Centering/Alignment", "6. Advance...", "7. Language...  English - U.S.", "9. Printer Functions..."]);
    assert!(!screen(&wp).contains("Overstrike") && !screen(&wp).contains("Decimal"), "they are in Character Format");
    shows(F::Format, "76", &["Advance", "1. Left from Cursor", "2. Right from Cursor", "3. From Left Edge of Page", "4. Up from Cursor", "5. Down from Cursor", "6. From Top of Page"]);
    shows(F::Format, "79", &["Printer Functions", "1. Word Spacing Justification Limits", "3. Kerning", "4. Leading Adjustment", "5. Printer Command", "6. Word Spacing"]);
    crate::dlg::set(false);
}

#[test]
fn format_numbers_of_6_2_do_what_they_name() {
    // Document: 4 Summary, 5 Redline Method, 1 the document's Initial Codes, 2 those of Setup
    shows(F::Format, "44", &["Document Summary"]);
    let mut wp = open(true, F::Format, "452");
    assert_eq!(wp.ed_ref().doc.opts.redline, 1);
    wp.input(Input::Func(F::Exit));
    let wp = open(true, F::Format, "41");
    assert!(screen(&wp).contains("Initial Codes") && !screen(&wp).contains("all new documents"), "{}", screen(&wp));
    let wp = open(true, F::Format, "42");
    assert!(screen(&wp).contains("Initial Codes (all new documents)"), "{}", screen(&wp));
    // 8 Baseline Placement
    let wp = open(true, F::Format, "48y");
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::Bline(true)))), "{}", codes(&wp));
    // Other: 3 Widow/Orphan, 2 Conditional End of Page, 6 Advance (4 Up), 7 Language
    let wp = open(true, F::Format, "73y");
    assert!(has(&wp, |c| matches!(c, Code::WidowOrphan(true))), "{}", codes(&wp));
    let mut wp = open(true, F::Format, "724");
    wp.input(Input::Func(F::Enter));
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::CndlEop(4)))), "{}", codes(&wp));
    let mut wp = open(true, F::Format, "7642\"");
    wp.input(Input::Func(F::Enter));
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::Adv(crate::fmt::Adv::Up, 2400)))), "{}", codes(&wp));
    let mut wp = open(true, F::Format, "7611\"");
    wp.input(Input::Func(F::Enter));
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::Adv(crate::fmt::Adv::Left, 1200)))), "{}", codes(&wp));
    // (7 Language: the list of languages, French the fifth)
    let mut wp = open(true, F::Format, "775");
    assert!(screen(&wp).contains("French - National"), "{}", screen(&wp));
    wp.input(Input::Func(F::Enter));
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::Lang(l)) if l == "FR")), "{}", codes(&wp));
    // Character: 1 Decimal/Align Character, 2 Thousands Separator, 5 Create Overstrike
    let mut wp = open(true, F::Format, "61,");
    wp.input(Input::Func(F::Enter));
    keys(&mut wp, "2.");
    wp.input(Input::Func(F::Enter));
    let last = wp.ed_ref().doc.els.iter().rev().find_map(|e| match e {
        El::Code(Code::Fmt(Fmt::DecAlign { dec, thou })) => Some((*dec, *thou)),
        _ => None,
    });
    assert_eq!(last, Some((',', '.')), "{}", codes(&wp));
    let mut wp = open(true, F::Format, "65");
    assert!(screen(&wp).contains("Create Overstrike"), "{}", screen(&wp));
    keys(&mut wp, "a'");
    wp.input(Input::Func(F::Enter));
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::Ovrstk(s)) if s == "a'")), "{}", codes(&wp));
    shows(F::Format, "68", &["Drop Cap"]);
    // Page Numbering: 2 Page Number, 7 Insert Formatted Page Number
    let mut wp = open(true, F::Format, "31215");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert!(has(&wp, |c| matches!(c, Code::PageNumber(5))), "{}", codes(&wp));
    let wp = open(true, F::Format, "317");
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::InsertPgNum(_)))), "{}", codes(&wp));
    // Suppress: 1 Header A, 7 Page Numbering
    let mut wp = open(true, F::Format, "391y7y");
    wp.input(Input::Func(F::Exit));
    assert!(has(&wp, |c| matches!(c, Code::Suppress(b) if *b == (4 | crate::fmt::SUP_PGNUM))), "{}", codes(&wp));
    // Header A: 2 Even Pages, C Create opens the header to type it
    let mut wp = open(true, F::Format, "51a2c");
    keys(&mut wp, "head");
    wp.input(Input::Func(F::Exit));
    assert!(has(&wp, |c| matches!(c, Code::HeadFoot { which: 0, occ: crate::doc::Occurrence::Even, .. })), "{}", codes(&wp));
    // Printer Functions: 3 Kerning; Line Numbering: 2 Starting Number
    let wp = open(true, F::Format, "793y");
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::Kern(true)))), "{}", codes(&wp));
    let mut wp = open(true, F::Format, "14y27");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::LnNum(Some(n))) if n.start == 7)), "{}", codes(&wp));
    crate::dlg::set(false);
}

#[test]
fn setup_boxes_have_the_numbers_of_6_2() {
    shows(F::Setup, "", &["1. Mouse...", "2. Display...", "3. Environment...", "4. Keyboard Layout...", "5. Location of Files...", "I. Initial Settings..."]);
    shows(F::Setup, "2", &["Display", "1. Graphics Mode Screen Type/Colors...", "2. Text Mode Screen Type/Colors...", "3. Screen Setup...", "4. Zoom (Screen Size)", "5. Interface", "6. Window at Start"]);
    shows(F::Setup, "22", &["Text Mode Screen Type/Colors", "1. Screen Type", "2. Color Schemes", "F. Screen Font Attributes"]);
    shows(F::Setup, "23", &["Screen Setup", "1. Screen Options", "2. Display Characters", "3. Display of Merge Codes", "4. Window Options", "5. Reveal Codes", "6. Zoom"]);
    // (the groups open in place, their entries numbered in order, on/off ones as check boxes)
    shows(F::Setup, "231", &["Screen Options", "1. [", "] Pull-Down Menus", "] Alt Key Activates Menus", "3. [", "] Ribbon (Text)", "] Outline Bar", "] Button Bar (Text)", "8. Select Button Bar...", "9. Button Bar Options..."]);
    shows(F::Setup, "234", &["Window Options", "1. [", "] Framed Window", "] Hor. Scroll Bar (Text)", "] Vert. Scroll Bar (Text)", "4. [", "] Ruler (Graphics)", "] Display Comments", "8. Status Line"]);
    // the letters work as before
    shows(F::Setup, "2s4", &["Window Options"]);
    shows(F::Setup, "3", &["Environment", "1. Backup Options...", "2. Beep Options...", "3. Units of Measure...", "7. Prompt for Hyphenation", "K. [ ] WP 5.1 Keyboard (F1 = Cancel)", "V. [ ] Leave Block On", "Y. [ ] Typing Replaces Blocked Text", "X. Extras of This Program..."]);
    shows(F::Setup, "31", &["Backup", "1. Timed Document Backup", "2. Minutes Between Backups", "3. Back Up Original Document", "D. Backup Directory"]);
    shows(F::Setup, "33", &["Units of Measure", "1. Display and Entry of Numbers", "2. Status Line Display"]);
    shows(F::Setup, "3x1", &["Typing Aids"]);
    shows(F::Setup, "5", &["Location of Files", "1. Backup Files", "2. Macros/Keyboards", "3. Writing Tools", "5. Style Files", "7. Documents", "T. Template Files"]);
    shows(F::Setup, "4", &["Keyboard Layout"]);
    shows(F::Setup, "i", &["Initial Settings", "Date Format", "Repeat Value"]);
    // the numbers set what they name
    // (Reveal Codes, Window Percentage: 28% of 25 lines)
    let mut wp = open(true, F::Setup, "2s5228");
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.reveal_rows, 7);
    // (a check box turns on and off in place)
    let mut wp = open(true, F::Setup, "2s4");
    let was = wp.settings.ruler;
    keys(&mut wp, "r");
    assert_eq!(wp.settings.ruler, !was);
    keys(&mut wp, "r");
    assert_eq!(wp.settings.ruler, was);
    let mut wp = open(true, F::Setup, "31215");
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.backup_minutes, 15);
    keys(&mut wp, "1n");
    assert_eq!(wp.settings.backup_minutes, 0);
    keys(&mut wp, "1y");
    assert_eq!(wp.settings.backup_minutes, 10);
    // (V is a check box: on and off)
    let wp = open(true, F::Setup, "3v");
    let on = wp.settings.block_stays;
    let wp = open(true, F::Setup, "3vv");
    assert_ne!(wp.settings.block_stays, on);
    // Display, I: back to the 5.1 menus
    let wp = open(true, F::Setup, "2i1");
    assert_eq!(wp.settings.interface, "51");
    crate::dlg::set(false);
}

#[test]
fn menu_boxes_have_the_numbers_of_6_2() {
    shows(F::Footnote, "", &["Notes", "1. Footnote", "2. Comment", "3. Endnote", "4. Endnote Placement..."]);
    shows(F::Footnote, "1", &["Footnote", "1. Create", "2. Edit"]);
    shows(F::Footnote, "2", &["Comment", "1. Create", "3. Convert to Text"]);
    shows(F::Footnote, "3", &["Endnote", "1. Create"]);
    let mut wp = open(true, F::Footnote, "31");
    keys(&mut wp, "note");
    wp.input(Input::Func(F::Exit));
    assert!(has(&wp, |c| matches!(c, Code::Note { kind: crate::doc::NoteKind::End, .. })), "{}", codes(&wp));
    shows(F::DateOutline, "", &["Date", "1. Insert Date Text", "2. Insert Date Code", "3. Date Format...", "O. Outline", "P. Para Num", "D. Define"]);
    let wp = open(true, F::DateOutline, "2");
    assert!(has(&wp, |c| matches!(c, Code::DateCode(_))), "{}", codes(&wp));
    let wp = open(true, F::DateOutline, "o1");
    assert!(has(&wp, |c| matches!(c, Code::Outline(true))), "{}", codes(&wp));
    let wp = open(true, F::DateOutline, "4");
    assert!(wp.has_screens() && !has(&wp, |c| matches!(c, Code::Outline(_))), "4 is not a number of the Date box");
    shows(F::ColumnsTable, "", &["Columns/Tables", "1. Columns...", "2. Tables", "3. Math", "4. Floating Cell", "5. Spreadsheet"]);
    shows(F::ColumnsTable, "1", &["Text Columns", "1. Column Type", "(■) Newspaper", "2. Number of Columns:", "3. Distance Between Columns:", "4. Line Spacing Between Rows:", "5. Column Borders...", " Off ", " Custom Widths... "]);
    shows(F::ColumnsTable, "11", &["1. (■) Newspaper", "2. ( ) Balanced Newspaper", "3. ( ) Parallel", "4. ( ) Parallel with Block Protect"]);
    shows(F::ColumnsTable, "15", &["Column Border", "1. Border Style", "3. Customize"]);
    // OK defines the columns and turns them on; Off ends them
    let mut wp = open(true, F::ColumnsTable, "11223");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert!(has(&wp, |c| matches!(c, Code::ColDef { kind: crate::doc::ColKind::Balanced, cols } if cols.len() == 3)) && has(&wp, |c| *c == Code::ColOn), "{}", codes(&wp));
    wp.input(Input::Func(F::ColumnsTable));
    keys(&mut wp, "1f");
    assert!(has(&wp, |c| *c == Code::ColOff) && !wp.has_screens(), "{}", codes(&wp));
    // the border of the columns: a code in front of them
    // (Column Border, Customize, Lines, Select All: the second line style
    // of the list, Single; then Close, OK of the border, OK of the columns)
    let mut wp = open(true, F::ColumnsTable, "15321");
    wp.input(Input::Func(F::Down));
    wp.input(Input::Func(F::Enter));
    for _ in 0..4 {
        wp.input(Input::Func(F::Exit));
    }
    assert!(codes(&wp).contains("[Col Border:All;Single][Col Def:Newspaper;2;"), "{}", codes(&wp));
    // Cancel leaves the text alone
    let mut wp = open(true, F::ColumnsTable, "1");
    wp.input(Input::Func(F::Cancel));
    assert!(!has(&wp, |c| matches!(c, Code::ColDef { .. })), "{}", codes(&wp));
    shows(F::ColumnsTable, "2", &["Tables", "1. Create"]);
    // (a group opens in place; its entry, or its letter again, opens its box)
    shows(F::ColumnsTable, "41", &["Floating cell formula"]);
    shows(F::ColumnsTable, "5", &["Spreadsheet", "1. Import"]);
    shows(F::Graphics, "", &["Graphics", "1. Graphics Boxes", "2. Graphics Lines", "3. Borders"]);
    // (Graphics Boxes as 6.2 has it: Create, Edit, Numbering, Styles; the
    // box options in the box Graphics Boxes, B again)
    shows(F::Graphics, "1", &["Graphics Boxes", "1. Create", "2. Edit", "3. Numbering", "4. Styles"]);
    shows(F::Graphics, "1b", &["Graphics Boxes", "5. Options"]);
    shows(F::Graphics, "1b5", &["Box Options", "1. Figure Box", "5. Equation Box"]);
    shows(F::Graphics, "11", &["Create Graphics Box", "1. Filename...", "2. Contents", "Y. Box Style...", "Figure Box"]);
    shows(F::Graphics, "2", &["Graphics Lines", "1. Create...", "2. Edit...", "3. Styles..."]);
    shows(F::Graphics, "2l", &["Graphics Lines", "1. Create...", "3. Styles..."]);
    shows(F::Graphics, "21", &["Create Graphics Line", "1. Line Orientation", "8. Spacing..."]);
    shows(F::Graphics, "3", &["Borders", "1. Paragraph", "2. Page", "3. Column"]);
    shows(F::MarkText, "", &["Mark", "1. Mark Text", "2. Define", "3. Master Document", "4. Generate...", "5. Bookmark...", "6. Hypertext...", "7. Hidden Text...", "8. Add Markings...", "9. Remove Markings...", "C. Track Changes..."]);
    shows(F::MarkText, "1", &["Mark Text", "1. Index...", "2. ToA Short Form...", "4. Cross-Reference..."]);
    shows(F::MarkText, "11", &["Index heading"]);
    shows(F::MarkText, "2", &["Define", "1. Table of Contents..."]);
    shows(F::MarkText, "dd", &["Define", "1. Define Table of Contents"]);
    shows(F::MarkText, "3", &["Master Document", "1. Expand", "2. Condense", "3. Subdocument..."]);
    shows(F::MarkText, "33", &["Include Subdocument"]);
    shows(F::MarkText, "4", &["Continue?"]);
    shows(F::MarkText, "5", &["Bookmark", "1. Find", "2. Find and Block", "Create...", "4. Rename..."]);
    shows(F::MarkText, "53", &["Bookmark name"]);
    shows(F::MarkText, "6", &["Hypertext", "1. Create Link..."]);
    shows(F::MarkText, "61", &["Address"]);
    shows(F::MarkText, "7", &["Hidden Text"]);
    shows(F::MarkText, "8", &["Document on Disk"]);
    shows(F::MarkText, "9", &["Delete redline markings"]);
    shows(F::MarkText, "c", &["Track", "1. Track On/Off"]);
    shows(F::MergeSort, "", &["Merge/Sort", "1. Merge", "2. Sort", "C. Convert Old Merge Codes"]);
    shows(F::MergeSort, "1", &["Run Merge", "1. Form File", "2. Data File"]);
    shows(F::Shell, "", &["Shell", "1. Go to Shell", "6. Shell Command"]);
    shows(F::Shell, "6", &["Shell Command"]);
    shows(F::Screen, "", &["Screen", "1. Window", "5. Line Draw", "Rewrite"]);
    shows(F::Screen, "1", &["Window", "2. Frame", "S. Size"]);
    // (Split Screen: View, Split Window; Window, Split Screen — not in 6.2's Window box)
    shows(F::Move, "", &["Move", "1. ( ) Sentence", "2. ( ) Paragraph", "3. ( ) Page"]);
    shows(F::TextInOut, "", &["Text In/Out", "3. Save As"]);
    shows(F::MergeCodes, "", &["Merge Codes", "1. Form", "2. Data [Text]", "3. Data [Table]"]);
    shows(F::MergeCodes, "1", &["Merge Codes (Form File)", "1. Field"]);
    shows(F::Print, "", &["═ Print ═", "1. (■) Full Document", "2. ( ) Page", "3. ( ) Document on Disk...", "4. ( ) Multiple Pages...", "6. Control Printer...", "7. Print Preview...", "8. Initialize Printer", "Number of Copies:"]);
    shows(F::Print, "4", &["Page(s)"]);
    shows(F::Print, "3", &["Document on Disk", "Document Name:"]);
    let wp = open(true, F::Print, "7");
    assert!(wp.has_screens() && !screen(&wp).contains("═ Print ═"), "7 is the preview:\n{}", screen(&wp));
    crate::dlg::set(false);
}

#[test]
fn the_5_1_menus_keep_their_numbers() {
    let look = |f: F, k: &str, want: &[&str]| {
        let wp = open(false, f, k);
        let s = screen(&wp);
        for w in want {
            assert!(s.contains(w), "{f:?} {k}: no \"{w}\" in\n{s}");
        }
        assert!(!s.contains('╔'), "{s}");
    };
    look(F::Format, "", &["1 - Line", "2 - Page", "3 - Document", "4 - Other", "M - Make It Fit"]);
    look(F::Format, "1", &["Format: Line", "9 - Widow/Orphan Protection", "8 - Tab Set"]);
    look(F::Format, "3", &["Format: Document", "1 - Display Pitch", "2 - Initial Codes", "5 - Summary"]);
    look(F::Format, "4", &["Format: Other", "1 - Advance", "3 - Decimal/Align Character", "5 - Overstrike", "8 - Border Options"]);
    look(F::Format, "41", &["Advance: 1 Up; 2 Down; 3 Line; 4 Left; 5 Right; 6 Position: 0"]);
    look(F::Format, "46", &["Format: Printer Functions", "1 - Kerning", "5 - Baseline Placement"]);
    look(F::Format, "26", &["Format: Page Numbering", "1 - New Page Number", "4 - Page Number Position"]);
    look(F::Format, "28", &["Format: Suppress (this page only)", "5 - Suppress Header A"]);
    look(F::Format, "23a", &["1 Discontinue; 2 Every Page; 3 Odd Pages; 4 Even Pages; 5 Edit: 0"]);
    look(F::Setup, "", &["1 - Mouse", "4 - Initial Settings", "5 - Keyboard Layout", "6 - Location of Files"]);
    look(F::Setup, "2", &["Setup: Display", "1 - Colors/Fonts/Attributes", "6 - Reveal Codes Window Size", "I - Interface"]);
    look(F::Setup, "3", &["Setup: Environment", "1 - Backup Options", "8 - Units of Measure", "9 - Alternate Keyboard", "T - Typing Aids"]);
    look(F::Setup, "31", &["Setup: Backup", "1 - Timed Document Backup", "3 - Backup Directory"]);
    look(F::Setup, "6", &["Setup: Location of Files", "2 - Keyboard/Macro Files", "G - Grammar Checker"]);
    look(F::Footnote, "", &["1 Footnote; 2 Endnote; 3 Endnote Placement: 0"]);
    look(F::DateOutline, "", &["1 Date Text; 2 Date Code; 3 Date Format; 4 Outline; 5 Para Num; 6 Define: 0"]);
    look(F::ColumnsTable, "", &["1 Columns; 2 Tables; 3 Math: 0"]);
    look(F::Graphics, "", &["1 Figure; 2 Table Box; 3 Text Box; 4 User Box; 5 Line; 6 Equation;", "7 Borders; 8 Box Styles: 0"]);
    look(F::MarkText, "", &["1 Cross-Ref; 2 Subdoc; 3 Index; 4 ToA Short Form; 5 Define; 6 Generate;", "8 Bookmark/Link: 0"]);
    look(F::MarkText, "6", &["Mark Text: Generate", "5 - Generate Tables"]);
    look(F::MergeSort, "", &["1 Merge; 2 Sort; 3 Convert Old Merge Codes: 0"]);
    look(F::Shell, "", &["1 Go to Shell; 2 Shell Command; 3 Save to Clipboard; 4 Append to Clipboard;", "5 Retrieve Clipboard: 0"]);
    look(F::Print, "", &["Print", "4 - Control Printer", "5 - Multiple Pages", "6 - View Document"]);
    // and they still do what they did
    let wp = open(false, F::DateOutline, "41");
    assert!(has(&wp, |c| matches!(c, Code::Outline(true))), "{}", codes(&wp));
    let wp = open(false, F::Format, "19y");
    assert!(has(&wp, |c| matches!(c, Code::WidowOrphan(true))), "{}", codes(&wp));
    let wp = open(false, F::Print, "5");
    assert!(screen(&wp).contains("Page(s)"), "{}", screen(&wp));
}

/// Issue 19: the choices of a 5.1 Setup menu stand with the numbers in
/// their order and then the letters by the alphabet, and every one has
/// an empty line below it when the screen has room for that.
#[test]
fn the_5_1_setup_menus_are_in_order_and_spaced() {
    crate::dlg::set_extras(true);
    for (k, title) in [("3", "Setup: Environment"), ("2", "Setup: Display")] {
        for rows in [25usize, 43] {
            let mut wp = open(false, F::Setup, "");
            wp.rows = rows;
            keys(&mut wp, k);
            let s = screen(&wp);
            assert!(s.contains(title), "{s}");
            // (row, key) of every choice
            let found: Vec<(usize, char)> = s
                .lines()
                .enumerate()
                .filter_map(|(r, l)| {
                    let c: Vec<char> = l.chars().collect();
                    (c.len() > 8 && c[..5].iter().all(|c| *c == ' ') && c[5].is_ascii_alphanumeric() && c[6..9] == [' ', '-', ' ']).then(|| (r, c[5]))
                })
                .collect();
            let got: Vec<char> = found.iter().map(|f| f.1).collect();
            let mut want = got.clone();
            want.sort_by_key(|c| (!c.is_ascii_digit(), *c));
            assert!(got.len() > 8 && got == want, "{title} at {rows} rows: {got:?}\n{s}");
            if title == "Setup: Environment" {
                assert_eq!(got.iter().collect::<String>(), "123789DFGLORT", "{s}");
                if rows == 43 {
                    // (9, Alternate Keyboard, has two lines)
                    assert!(found.windows(2).all(|w| w[1].0 == w[0].0 + if w[0].1 == '9' { 3 } else { 2 }), "{found:?}\n{s}");
                } else {
                    // 25 rows: the numbered ones keep their lines, the letters stand together
                    assert!(found.windows(2).any(|w| w[1].0 == w[0].0 + 1) && found.last().unwrap().0 < rows - 1, "{found:?}\n{s}");
                }
            }
        }
    }
    crate::dlg::set_extras(true);
}

#[test]
fn window_margin_is_a_choice_of_setup_display() {
    // 5.1: an extra of Setup: Display (G since 2.0.11: M is 4 Menu Options)
    let wp = open(false, F::Setup, "2");
    assert!(screen(&wp).contains("G - Window Margin") && screen(&wp).contains("Small"), "{}", screen(&wp));
    let wp = open(false, F::Setup, "2g3");
    assert_eq!(wp.settings.window_margin, 8);
    assert!(screen(&wp).contains("Medium"));
    let wp = open(false, F::Setup, "2gl");
    assert_eq!(wp.settings.window_margin, 14);
    crate::dlg::set_extras(false);
    let wp = open(false, F::Setup, "2");
    assert!(!screen(&wp).contains("Window Margin"));
    crate::dlg::set_extras(true);
    // 6.2: Display, 7 (and its letter)
    let wp = open(true, F::Setup, "273");
    assert_eq!(wp.settings.window_margin, 8);
    let wp = open(true, F::Setup, "2m1");
    assert_eq!(wp.settings.window_margin, 0);
    assert!(crate::settings::Settings::parse(&wp.settings.text()).window_margin == 0 && crate::settings::Settings::parse("").window_margin == 4);
    crate::dlg::set(false);
}

#[test]
fn window_at_start_is_a_choice_of_setup_display() {
    let wp = open(false, F::Setup, "2");
    assert!(screen(&wp).contains("A - Window at Start") && screen(&wp).contains("Normal"), "{}", screen(&wp));
    let wp = open(false, F::Setup, "2a2");
    assert_eq!(wp.settings.window_start, "maximized");
    assert!(screen(&wp).contains("Maximized"));
    // 6.2: Display, 6
    let wp = open(true, F::Setup, "263");
    assert_eq!(wp.settings.window_start, "full");
    let s = crate::settings::Settings::parse(&wp.settings.text());
    assert!(s.window_start == "full" && crate::settings::Settings::parse("window_start=odd").window_start == "normal");
    crate::dlg::set(false);
}

/// Setup, Work Like, Ctrl-Letter Keys: the 6.2 way on or off.
fn shortcuts(wp: &mut Wp, on: bool) {
    if on {
        wp.settings.like62.insert("shortcuts".into());
    } else {
        wp.settings.like62.remove("shortcuts");
    }
    crate::compat::load(&wp.settings);
}

fn ctrl(wp: &mut Wp, c: char) {
    wp.input(Input::Func(F::CtrlLetter(c)));
}

fn text(wp: &Wp) -> String {
    wp.ed_ref().doc.plain_text(0, usize::MAX)
}

/// The 5.1 way: Ctrl-B is `^B`, the page number, in the text and in a
/// header; it shows as `^B` on the edit screen and prints as the number.
#[test]
fn ctrl_b_is_the_page_number_the_5_1_way() {
    for boxes in [false, true] {
        let mut wp = open(boxes, F::End, "");
        shortcuts(&mut wp, false);
        keys(&mut wp, " p");
        ctrl(&mut wp, 'B');
        keys(&mut wp, ".");
        assert_eq!(text(&wp), "some text p\u{2}.");
        assert!(screen(&wp).contains("some text p^B."), "{}", screen(&wp));
        wp.input(Input::Func(F::HardPage));
        keys(&mut wp, "q");
        ctrl(&mut wp, 'B');
        let ed = wp.ed_ref();
        let m = crate::layout::MonoMetrics;
        let pg = crate::page::build_pages(&ed.doc, &crate::layout::layout(&ed.doc, &m), &m);
        let all = |k: usize| pg[k].runs.iter().map(|r| r.text.iter().collect::<String>()).collect::<String>();
        assert!(all(0).contains("p1.") && all(1).contains("q2"), "{} / {}", all(0), all(1));
        // in a header: Shift-F8, 2, 3, 1, 2 (6.2: Shift-F8, 5, 1, 1, 1...) types into the header
        let mut wp = open(false, F::Format, "2312");
        ctrl(&mut wp, 'B');
        wp.input(Input::Func(F::Exit));
        wp.input(Input::Func(F::Exit));
        assert!(has(&wp, |c| matches!(c, Code::HeadFoot { els, .. } if els.contains(&El::Ch('\u{2}')))), "{}", codes(&wp));
        // the 6.2 way stays Bold
        shortcuts(&mut wp, true);
        ctrl(&mut wp, 'B');
        assert!(codes(&wp).contains("[BOLD]"), "{}", codes(&wp));
        shortcuts(&mut wp, false);
    }
    crate::dlg::set(false);
}

#[test]
fn the_ctrl_letter_keys_of_6_2() {
    use crate::keys::{K, KeyIn, Mods};
    let ctrl_v = KeyIn { k: K::Char('v'), m: Mods { ctrl: true, ..Mods::default() } };
    for boxes in [false, true] {
        let mut wp = open(boxes, F::End, "");
        shortcuts(&mut wp, true);
        // Bold, Italics, Underline, Normal
        for (key, on, off) in [('B', "[BOLD]", "[bold]"), ('I', "[ITALC]", "[italc]"), ('U', "[UND]", "[und]")] {
            ctrl(&mut wp, key);
            keys(&mut wp, "x");
            ctrl(&mut wp, key);
            assert!(codes(&wp).contains(&format!("{on}x{off}")), "Ctrl-{key} ({boxes}): {}", codes(&wp));
        }
        ctrl(&mut wp, 'B');
        keys(&mut wp, "y");
        ctrl(&mut wp, 'N');
        assert!(wp.ed_ref().doc.attrs_at(wp.ed_ref().cursor).is_empty(), "Ctrl-N: {}", codes(&wp));
        // Compose (Ctrl-A and Ctrl-W), Repeat
        for key in ['A', 'W'] {
            ctrl(&mut wp, key);
            assert!(wp.has_screens(), "Ctrl-{key} opens Compose");
            wp.input(Input::Func(F::Cancel));
            assert!(!wp.has_screens());
        }
        ctrl(&mut wp, 'R');
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("Repeat Value = ")), "{:?}", wp.message);
        wp.input(Input::Func(F::Cancel));
        // a paragraph number and back; the page number
        ctrl(&mut wp, 'T');
        assert!(codes(&wp).contains("[Par Num:Auto]"), "{}", codes(&wp));
        ctrl(&mut wp, 'T');
        assert!(!codes(&wp).contains("[Par Num"), "{}", codes(&wp));
        ctrl(&mut wp, 'P');
        assert!(has(&wp, |c| matches!(c, Code::Fmt(Fmt::InsertPgNum(_)))), "{}", codes(&wp));
        // Cut, Copy and Paste: the Block; nothing waits for Enter
        ctrl(&mut wp, 'C');
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("Block the text first")), "{:?}", wp.message);
        let mut wp = open(boxes, F::Block, "");
        wp.input(Input::Func(F::WordLeft));
        ctrl(&mut wp, 'X');
        assert!(!wp.has_screens() && text(&wp) == "some ", "{:?}", text(&wp));
        ctrl(&mut wp, 'V');
        assert_eq!(text(&wp), "some text");
        wp.input(Input::Func(F::Block));
        wp.input(Input::Func(F::WordLeft));
        ctrl(&mut wp, 'C');
        assert!(!wp.has_screens() && wp.ed_ref().block_anchor.is_none());
        ctrl(&mut wp, 'V');
        assert_eq!(text(&wp), "some texttext");
        // the key itself: Ctrl-V is Paste, not Compose
        assert_eq!(crate::keys::default_map(ctrl_v), Some(Input::Func(F::CtrlLetter('V'))));
        // the next document that is in use
        ctrl(&mut wp, 'Y');
        assert!(wp.cur == 0 && wp.message.as_deref() == Some("No other document is open"));
        assert!(wp.switch_to(1));
        keys(&mut wp, "two");
        assert!(wp.switch_to(0));
        ctrl(&mut wp, 'Y');
        assert_eq!(wp.cur, 1);
        ctrl(&mut wp, 'Y');
        assert_eq!(wp.cur, 0);
        // Redo is in the Edit menu, and the menus name the keys
        keys(&mut wp, "z");
        ctrl(&mut wp, 'Z');
        assert!(!text(&wp).contains('z'));
        if boxes {
            wp.input(Input::Func(F::MenuBar));
            keys(&mut wp, "ed");
            assert!(text(&wp).contains('z'), "Edit, Redo");
            ctrl(&mut wp, 'Z');
        }
        wp.input(Input::Func(F::MenuBar));
        keys(&mut wp, "e");
        let s = screen(&wp);
        let redo = s.lines().find(|l| l.contains("Redo")).unwrap_or_else(|| panic!("no Redo in\n{s}"));
        assert!(!redo.contains("Ctrl") && s.contains(if boxes { "Ctrl+X" } else { "Ctrl-X" }), "{s}");
        wp.input(Input::Func(F::Exit));
        // a running coach keeps its keys
        crate::coach::start(&mut wp, 0);
        let before = wp.has_screens();
        ctrl(&mut wp, 'W');
        assert_eq!(wp.has_screens(), before, "Ctrl-W moves the coach's box");
        wp.coach = None;

        // off: every key does what it did
        let mut wp = open(boxes, F::End, "");
        shortcuts(&mut wp, false);
        let was = codes(&wp);
        for key in ['I', 'U', 'N', 'C', 'X', 'A', 'W', 'T', 'P'] {
            ctrl(&mut wp, key);
            assert!(!wp.has_screens() && codes(&wp) == was && wp.message.is_none(), "Ctrl-{key} ({boxes}) without the 6.2 keys: {} {:?}", codes(&wp), wp.message);
        }
        // Ctrl-R is Repeat of 6.2 all the same (F3 is Switch To there); nothing in 5.1
        ctrl(&mut wp, 'R');
        assert_eq!(wp.message.as_deref().is_some_and(|m| m.contains("Repeat Value")), boxes, "Ctrl-R ({boxes}): {:?}", wp.message);
        wp.input(Input::Func(F::Cancel));
        assert_eq!(codes(&wp), was, "Cancel leaves Repeat Value");
        keys(&mut wp, "z");
        ctrl(&mut wp, 'Z');
        ctrl(&mut wp, 'Y');
        assert_eq!(text(&wp), "some textz", "Ctrl-Y is Redo");
        assert_eq!(crate::keys::default_map(ctrl_v), Some(Input::Func(F::Compose)));
        wp.input(Input::Func(F::MenuBar));
        keys(&mut wp, "e");
        let s = screen(&wp);
        let redo = s.lines().find(|l| l.contains("Redo")).unwrap_or_else(|| panic!("no Redo in\n{s}"));
        assert!(redo.contains(if boxes { "Ctrl+Y" } else { "Ctrl-Y" }) && !s.contains("Ctrl+X") && !s.contains("Ctrl-X"), "{s}");
    }
    crate::dlg::set(false);
}

/// The bottom line of the screen.
fn last_line(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or("").to_string()
}

#[test]
fn a_long_message_keeps_its_start() {
    let mut wp = open(false, F::End, "");
    // short: beside the position
    wp.flash("Nothing to undo");
    assert!(last_line(&wp).starts_with("Nothing to undo") && last_line(&wp).contains("Doc 1 Pg 1"));
    // longer than the room beside the position: the whole line
    let m = "This message is longer than the room beside the position, but not than the line";
    assert!(m.len() > wp.status_room(80) && m.len() <= 80);
    wp.flash(m);
    assert_eq!(last_line(&wp), m);
    // longer than the line: its start, and "…" where it is cut
    let long = format!("ERROR: Directory not found — {}", "very long name ".repeat(8));
    wp.flash(&long);
    let l = last_line(&wp);
    assert!(l.chars().count() == 80 && l.starts_with("ERROR: Directory not found") && l.ends_with('…'), "{l}");
    // the messages of the program itself fit the line
    wp.message = None;
    wp.input(Input::Func(F::Print));
    keys(&mut wp, "7");
    let s = screen(&wp);
    let l = s.lines().find(|l| l.contains("Nothing to initialize")).unwrap_or_else(|| panic!("{s}"));
    assert!(l.trim_end().ends_with("every job"), "{l}");
    wp.input(Input::Func(F::Exit));
    wp.input(Input::Func(F::Print));
    // (Control Printer: Rush Job says why it cannot be)
    keys(&mut wp, "42");
    let s = screen(&wp);
    let l = s.lines().find(|l| l.contains("Rush Job is not possible")).unwrap_or_else(|| panic!("{s}"));
    assert!(l.trim_end().ends_with("print queue"), "{l}");
}

#[test]
fn the_button_bar_has_all_its_buttons_on_80_columns() {
    let mut wp = open(false, F::End, "");
    wp.settings.button_bar = true;
    let s = screen(&wp);
    let bar = s.lines().next().unwrap();
    for (label, _) in Wp::BUTTONS {
        assert!(bar.contains(&format!(" {label}")), "no {label} in {bar}");
    }
    assert!(Wp::BUTTONS.iter().any(|b| b.0 == "Save" && b.1 == F::Save) && !bar.contains("Save As"));
    wp.settings.button_bar = false;
}

#[test]
fn small_labels_and_messages() {
    // Ctrl-F2 names the language once
    let wp = open(false, F::Spell, "");
    let s = screen(&wp);
    let l = s.lines().find(|l| l.starts_with("Language: ")).unwrap_or_else(|| panic!("{s}"));
    assert!(l.matches(" US").count() <= 1 && l.matches("DE").count() <= 1, "{l}");
    // a link without a Block: the address without its scheme as the text
    for (typed, shown) in [("example.org/page", "example.org/page"), ("https://example.org/a", "example.org/a"), ("name@example.org", "name@example.org")] {
        let mut wp = open(false, F::TextInOut, "81");
        keys(&mut wp, typed);
        wp.input(Input::Func(F::Enter));
        assert!(text(&wp).ends_with(&format!("some text{shown}")), "{typed}: {}", codes(&wp));
        assert!(has(&wp, |c| matches!(c, Code::Link(u) if u.contains(':'))), "{}", codes(&wp));
    }
    // Convert Old Merge Codes says what it did
    let mut wp = open(false, F::MergeSort, "3");
    assert_eq!(wp.message.as_deref(), Some("No old merge codes found"));
    keys(&mut wp, "{DATE} and {END RECORD}");
    wp.input(Input::Func(F::MergeSort));
    keys(&mut wp, "3");
    assert_eq!(wp.message.as_deref(), Some("2 merge codes converted"));
    // Mark, Table of Authorities: Mark Short works without a Block, as Alt-F5, 4 does
    let mut wp = open(false, F::MenuBar, "ma");
    let s = screen(&wp);
    // (as 5.1 draws it: "[" before the item, "]" at the right side of the menu)
    assert!(s.contains(" Mark Short") && !s.contains("[Mark Short") && s.contains("[Mark Full "), "{s}");
    keys(&mut wp, "s");
    assert!(screen(&wp).contains("Short Form:"), "{}", screen(&wp));
    // Help in the 6.2 menus: the key that opens it on this keyboard
    let mut wp = open(true, F::End, "");
    wp.alternate_keys = false;
    wp.input(Input::Func(F::MenuBar));
    keys(&mut wp, "h");
    let s = screen(&wp);
    let l = s.lines().find(|l| l.contains("Contents...")).unwrap_or_else(|| panic!("{s}"));
    assert!(l.contains("F3"), "{l}");
    wp.input(Input::Func(F::Exit));
    wp.alternate_keys = true;
    wp.input(Input::Func(F::MenuBar));
    keys(&mut wp, "h");
    let s = screen(&wp);
    let l = s.lines().find(|l| l.contains("Contents...")).unwrap_or_else(|| panic!("{s}"));
    assert!(l.contains("F1") && !l.contains("Esc"), "{l}");
    // the Print box of 6.2: no fax, and "Generated by" with its value in full
    let wp = open(true, F::Print, "");
    let s = screen(&wp);
    assert!(s.contains("═ Print ═") && s.contains("Generated by") && s.contains("[Blue Screen Writer 51 ↕]") && !s.contains("Fax"), "{s}");
    // the Interface choice is finished
    let wp = open(false, F::Setup, "2i");
    assert!(screen(&wp).contains("1 5.1 menus; 2 6.2 dialog boxes: 0"), "{}", screen(&wp));
    crate::dlg::set(false);
}

#[test]
fn help_boxes_of_6_2() {
    shows(F::Help, "", &["═ Help ═", "What's New", "Glossary", "Keystrokes", "Error Messages", "Macros", "System Information"]);
    shows(F::MenuBar, "h", &["Contents...", "Coaches...", "Macros...", "Tutorial...", "System Information..."]);
    shows(F::MenuBar, "hu", &["═ Tutorial ═", "1. The keys of 5.1 in ten steps", "steps"]);
    shows(F::MenuBar, "hs", &["System Information", "Blue Screen Writer 51, version", "Settings folder"]);
    shows(F::MenuBar, "hm", &["Macros", "Programming commands"]);
    shows(F::Print, "", &["═ Print ═"]);
    let wp = shows(F::Format, "3", &["Page Format"]);
    let mut wp = wp;
    wp.input(Input::Func(F::Help));
    let s = screen(&wp);
    assert!(s.contains("Help for Page Format") && s.contains("Format (Shift-F8)") && s.contains("The keys of the 6.2 interface"), "{s}");
    // the 5.1 interface: Tutorial and System Information are extras of the Help menu
    let wp = open(false, F::MenuBar, "hu");
    assert!(screen(&wp).contains("Help: Tutorial"), "{}", screen(&wp));
    let wp = open(false, F::MenuBar, "hs");
    assert!(screen(&wp).contains("Help: System Information"), "{}", screen(&wp));
    crate::dlg::set(false);
}

#[test]
fn tools_boxes_of_6_2() {
    shows(F::Spell, "", &["═ Speller ═", "6. Edit Supplemental Dictionary...", "Setup... Shft+F1"]);
    shows(F::Spell, "6", &["═ Edit Supplemental Dictionary ═", "Document Dictionary", " Create New Sup "]);
    shows(F::Spell, "6e", &["Editing: Document Dictionary", " Add ", " Edit ", " Delete ", " Name Search "]);
    let mut wp = open(true, F::Spell, "");
    wp.input(Input::Func(F::Setup));
    let s = screen(&wp);
    assert!(s.contains("═ Speller Setup ═") && s.contains("7. Disable Document Dictionary"), "{s}");
    if crate::spell::thesaurus_for("US").is_some() {
        // (Alt-F1 is the Writing Tools box; 2 its Thesaurus)
        shows(F::Thesaurus, "2", &["═ Thesaurus ═", " Look Up ", " History... ", " Clear Column "]);
    }
    let mut wp = open(true, F::MergeSort, "2");
    wp.input(Input::Func(F::Enter));
    let s = screen(&wp);
    assert!(s.contains("5. Case  [Lowercase First ↕]"), "{s}");
    shows(F::MarkText, "6", &["═ Hypertext ═", "4. Jump/Run", "5. Return from Jump", "9. [ ] Hypertext is Active"]);
    shows(F::MarkText, "61", &["═ Create Hypertext Link ═", "3. ( ) Run Macro:", "6. ( ) Button (Graphic)"]);
    // the 5.1 interface: extras on the lines of 5.1
    let wp = open(false, F::Spell, "");
    assert!(screen(&wp).contains("S Setup; E Edit Sup.") && !screen(&wp).contains('╔'), "{}", screen(&wp));
    let wp = open(false, F::MarkText, "8");
    assert!(screen(&wp).contains("6 Hypertext: 0"), "{}", screen(&wp));
    let wp = open(false, F::MarkText, "86");
    assert!(screen(&wp).contains("1 Create; 2 Edit; 3 Delete; 4 Jump;") && screen(&wp).contains("Hypertext is Active: No"), "{}", screen(&wp));
    crate::dlg::set(false);
}

#[test]
fn button_bar_and_color_scheme_boxes() {
    shows(F::Setup, "2s1", &["Screen Options", "8. Select Button Bar...", "9. Button Bar Options..."]);
    shows(F::Setup, "2s18", &["Select Button Bar", "[Standard]", "1.→Select", "5. Rename..."]);
    shows(F::Setup, "2s19", &["Button Bar Options", "1. (■) Top", "4. ( ) Right Side", "Text Only"]);
    shows(F::Setup, "22", &["2. Color Schemes...", "Standard colours"]);
    shows(F::Setup, "222", &["═ Color Schemes ═", "[Standard colours]", "[Light]", "2. Create...", "5. Copy..."]);
    let look = |k: &str, want: &[&str]| {
        let wp = open(false, F::Setup, k);
        let s = screen(&wp);
        for w in want {
            assert!(s.contains(w), "{k}: no \"{w}\" in\n{s}");
        }
        assert!(!s.contains('╔'), "{s}");
    };
    // (P since 2.0.11: T is 3 Text Screen Type)
    look("2", &["P - Button Bar Setup"]);
    look("2p", &["Button Bar: 1 Edit; 2 Select; 3 Options: 0"]);
    look("2p2", &["Button Bar Setup: Select", "[Standard]"]);
    look("21", &["4 Custom…;", "5 Color Schemes…: 0"]);
    look("215", &["Setup: Color Schemes", "High Contrast"]);
    crate::dlg::set(false);
}

#[test]
fn font_setup_boxes() {
    shows(F::Font, "", &["Setup... Shft+F1"]);
    let mut wp = open(true, F::Font, "");
    wp.input(Input::Func(F::Setup));
    let s = screen(&wp);
    for w in ["Font Setup", "1. Select Initial Font...", "2. Select Graphics Fonts...", "R. Size Ratios", "C. Color Printing Palette..."] {
        assert!(s.contains(w), "no \"{w}\" in\n{s}");
    }
    keys(&mut wp, "2");
    assert!(screen(&wp).contains("Select Graphics Fonts") && screen(&wp).contains("Name Search"), "{}", screen(&wp));
    shows(F::Setup, "", &["6. Color Printing Palette..."]);
    shows(F::Setup, "6", &["Color Printing Palette", "* Standard", "1.→Select", "2. Create...", "6. Copy..."]);
    shows(F::Setup, "i", &["F. Initial Font"]);
    shows(F::Format, "43", &["Initial Font", "1. Current Document Only", "2. All New Documents"]);
    let look = |f: F, k: &str, want: &[&str]| {
        let wp = open(false, f, k);
        let s = screen(&wp);
        for w in want {
            assert!(s.contains(w), "{k}: no \"{w}\" in\n{s}");
        }
        assert!(!s.contains('╔'), "{s}");
    };
    look(F::Font, "6", &["Font Setup: 0"]);
    look(F::Font, "6t", &["Font: Setup", "1 - Initial Font (all new documents)", "2 - Fonts in the Lists", "3 - Size Ratios", "4 - Color Printing Palette"]);
    look(F::Font, "6t4", &["Font: Color Printing Palettes", "* Standard", "1 Select; 2 Create; 3 Edit; 4 Delete; 5 Rename; 6 Copy;", "N Name Search; U Display Units: 0"]);
    look(F::Setup, "4", &["F - Initial Font (all new documents)"]);
    crate::dlg::set(false);
}

/// A Yes/No choice offers the value it has: its key and then Enter never
/// changes anything.  Walked over every menu (`Form`) that Setup and Format
/// reach by single keys, in both interfaces; keys are pressed in those
/// menus only (a list would add or delete what it lists).
#[test]
fn enter_keeps_every_yes_no_setting() {
    use crate::ui::ScreenKind;
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let start = |boxes: bool, f: F, path: &str| {
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(boxes);
        if boxes {
            wp.settings.interface = "62".into();
        }
        wp.input(Input::Func(f));
        keys(&mut wp, path);
        wp
    };
    let form = |wp: &Wp| wp.screens.last().is_some_and(|s| s.is_form());
    let mut asked = 0;
    for boxes in [false, true] {
        for f in [F::Setup, F::Format] {
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![String::new()];
            while let Some(path) = todo.pop() {
                for k in "123456789abcdefghijklmnopqrstuvwxyz".chars() {
                    let mut wp = start(boxes, f, &path);
                    let (before, depth) = (screen(&wp), wp.screens.len());
                    assert!(path.is_empty() || form(&wp), "{f:?} {path} is no menu");
                    wp.input(Input::Char(k));
                    let top = wp.screens.last().map(|s| s.kind());
                    if top == Some(ScreenKind::Question) && wp.screens.len() == depth + 1 {
                        let q = screen(&wp);
                        wp.input(Input::Func(F::Enter));
                        asked += 1;
                        assert_eq!(screen(&wp), before, "{f:?} {path}{k} (6.2: {boxes}) and Enter changed it; the question was:\n{q}");
                    } else if wp.screens.len() == depth + 1 && form(&wp) && path.len() < 4 && seen.insert(screen(&wp)) {
                        todo.push(format!("{path}{k}"));
                    }
                }
            }
        }
    }
    crate::dlg::set(false);
    assert!(asked > 60, "only {asked} Yes/No choices were found");
}

/// Setup, Environment, Beep Options: three choices that are kept, and the
/// beep where each says (counted; nothing sounds in a test).
#[test]
fn beep_options_beep_where_they_say() {
    let beeps = || crate::sys::BEEPS.with(|b| b.get());
    for (boxes, path) in [(false, "32"), (true, "32")] {
        let mut wp = open(boxes, F::Setup, path);
        let s = screen(&wp);
        for want in ["Beep Options", "Beep on Error", "Beep on Hyphenation", "Beep on Search Failure"] {
            assert!(s.contains(want), "{want} ({boxes}):\n{s}");
        }
        assert_eq!(wp.settings.beep, [false, true, false]);
        keys(&mut wp, "1y2n3y");
        assert_eq!(wp.settings.beep, [true, false, true], "{}", screen(&wp));
        assert_eq!(crate::settings::Settings::parse(&wp.settings.text()).beep, [true, false, true]);
        wp.input(Input::Func(F::Exit));
        let n = beeps();
        wp.flash("ERROR: File not found");
        wp.flash("* Not found *");
        assert_eq!(beeps(), n + 2);
        wp.flash("Nothing to undo");
        wp.settings.beep = [false; 3];
        wp.flash("ERROR: File not found");
        wp.flash("* Not found *");
        assert_eq!(beeps(), n + 2);
    }
    crate::dlg::set(false);
    // the macro commands of 6.x set the same three
    let s = crate::settings::Settings::parse("beep_error=yes\nbeep_hyphenation=no\n");
    assert_eq!(s.beep, [true, false, false]);
}

/// Edit of a header that is not there: the message shows at once in both
/// interfaces (the 5.1 menus would cover the status line: they close).
#[test]
fn a_missing_header_is_said_at_once() {
    for (boxes, path) in [(false, "23a5"), (true, "511e")] {
        let wp = open(boxes, F::Format, path);
        assert!(screen(&wp).contains("ERROR: Header A not found"), "({boxes})\n{}", screen(&wp));
    }
    assert!(!open(false, F::Format, "23a5").has_screens());
    crate::dlg::set(false);
}

/// Every box has its 6.2 title: both Move boxes (with Block on, too),
/// Password, Border Options (without the "Format:" of 5.1).
#[test]
fn boxes_have_their_6_2_titles() {
    shows(F::Move, "", &["═ Move ═", "1. ( ) Sentence"]);
    shows(F::Move, "1", &["═ Move ═", "1. Cut and Paste", "2. Copy and Paste"]);
    shows(F::TextInOut, "2", &["═ Password ═", "1. Add/Change", "2. Remove"]);
    // Other Format covers the Format box: no piece of its frame beside it
    let wp = shows(F::Format, "7", &["═ Other Format ═"]);
    assert!(!screen(&wp).lines().any(|l| l.contains("║ ║") || l.contains("╔═║") || l.contains("║║")), "{}", screen(&wp));
    let wp = shows(F::Format, "7o", &["═ Border Options ═"]);
    assert!(!screen(&wp).contains("Format:"), "{}", screen(&wp));
    let mut wp = open(true, F::Block, "");
    wp.input(Input::Func(F::Left));
    wp.input(Input::Func(F::Move));
    let s = screen(&wp);
    assert!(s.contains("═ Move Block ═") && s.contains("(■) Block") && s.contains("( ) Tabular Column") && s.contains("1. Cut and Paste"), "{s}");
    crate::dlg::set(false);
}

/// A box at the top of the document: its outline stays below the menu bar.
#[test]
fn box_outline_below_the_menu_bar() {
    let mut wp = open(true, F::Enter, "Second");
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Home));
    wp.input(Input::Func(F::Up));
    let b = crate::gfx::GBox::new(crate::gfx::BoxKind::Figure);
    wp.ed().insert_code(Code::GBox(Box::new(b)));
    wp.after_edit();
    let s = screen(&wp);
    let l: Vec<&str> = s.lines().collect();
    assert!(l[0].contains("Table  Graphics  Window  Help") && !l[0].contains('┌'), "{s}");
    assert!(l[1].contains("┌FIG 1") || l[1].contains("[FIG 1"), "{s}");
    crate::dlg::set(false);
}

/// Issue 14: the boxes are spaced as in 6.2: a blank line under the top
/// frame line and above the buttons, the items on every second line
/// (Setup) or in their groups (Format) when the screen has room, one
/// below the other when it has not; a click on an item's row chooses it.
#[test]
fn boxes_are_spaced_as_in_6_2() {
    let lines = |wp: &Wp| screen(wp).lines().map(|l| l.to_string()).collect::<Vec<_>>();
    let row_of = |l: &[String], s: &str| l.iter().position(|x| x.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", l.join("\n")));
    let inside = |l: &[String], r: usize| l[r].trim().trim_matches('║').trim().is_empty();
    // Setup: every second line
    let wp = open(true, F::Setup, "");
    let l = lines(&wp);
    let top = row_of(&l, "═ Setup ═");
    let r1 = row_of(&l, "1. Mouse...");
    assert_eq!(r1, top + 2, "{}", l.join("\n"));
    assert!(inside(&l, top + 1), "{}", l.join("\n"));
    assert_eq!(row_of(&l, "2. Display..."), r1 + 2, "{}", l.join("\n"));
    assert_eq!(row_of(&l, "3. Environment..."), r1 + 4, "{}", l.join("\n"));
    let last = row_of(&l, "O. Work Like");
    assert!(inside(&l, last + 1) && l[last + 2].contains("Close"), "{}", l.join("\n"));
    // the item column of 6.2: one blank after the frame
    assert!(l[r1].contains("║ 1. Mouse..."), "{}", l.join("\n"));
    // a click on the row of an item opens it
    let mut wp = wp;
    let c = l[row_of(&l, "3. Environment...")].chars().position(|c| c == '3').unwrap();
    wp.mouse(crate::ui::MouseKind::Down, c + 4, row_of(&l, "3. Environment..."));
    assert!(screen(&wp).contains("═ Environment ═"), "{}", screen(&wp));
    // Format: the groups of 6.2
    let wp = open(true, F::Format, "");
    let l = lines(&wp);
    let r1 = row_of(&l, "1. Line...");
    assert_eq!(row_of(&l, "4. Document..."), r1 + 3, "{}", l.join("\n"));
    assert_eq!(row_of(&l, "5. Header/Footer/Watermark..."), r1 + 5, "{}", l.join("\n"));
    assert_eq!(row_of(&l, "8. Make It Fit..."), r1 + 9, "{}", l.join("\n"));
    // a menu-line box (Columns/Tables): every second line too
    let wp = open(true, F::ColumnsTable, "");
    let l = lines(&wp);
    assert_eq!(row_of(&l, "2. Tables"), row_of(&l, "1. Columns...") + 2, "{}", l.join("\n"));
    // a screen without room: one below the other, the blank line under
    // the frame first to go
    let mut wp = open(true, F::Setup, "");
    wp.resize(80, 14);
    let l = lines(&wp);
    let r1 = row_of(&l, "1. Mouse...");
    assert_eq!(row_of(&l, "2. Display..."), r1 + 1, "{}", l.join("\n"));
    crate::dlg::set(false);
}

/// Issue 21: Setup, Mouse has the numbers of 6.2, what the system sets is
/// dim, and OK and Cancel; the 5.1 menu is as it was.
#[test]
fn the_mouse_box_has_the_numbers_of_6_2() {
    let mut wp = shows(F::Setup, "1", &["Mouse", "1. Type...", "2. Port", "3. Double-click Interval", "4. Acceleration Factor", "5. [ ] Left-handed Mouse", "(100ths of a second)", "OK      Cancel"]);
    // dim: the colour of a choice that is not available
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    let at = |t: &str| {
        let s = screen(&wp);
        let (r, l) = s.lines().enumerate().find(|(_, l)| l.contains(t)).unwrap();
        g.get(l[..l.find(t).unwrap()].chars().count(), r).unwrap().fg
    };
    assert!(at("Port") == crate::dlg::dim().fg && at("Double-click") != crate::dlg::dim().fg);
    // 3: the interval; Cancel puts it back, OK keeps it
    keys(&mut wp, "3");
    keys(&mut wp, "60");
    wp.input(Input::Func(F::Enter));
    assert_eq!(wp.settings.env.double_click, 60);
    wp.input(Input::Func(F::Cancel));
    assert_eq!(wp.settings.env.double_click, 45);
    let mut wp = open(true, F::Setup, "1370");
    wp.input(Input::Func(F::Enter));
    wp.input(Input::Func(F::Exit));
    assert_eq!(wp.settings.env.double_click, 70);
    crate::setup::change(&mut wp, |s| s.env.double_click = 45);
    crate::dlg::set(false);
    let wp = open(false, F::Setup, "1");
    let s = screen(&wp);
    assert!(s.contains("1 - Type and Port") && s.contains("3 - Double Click Interval") && s.contains("6 - Left-Handed Mouse"), "{s}");
}

/// Issue 21: Screen Setup from the Screen box (Ctrl-F3, Shift-F1; since
/// 2.0.11 the box is 6.2's, whose Setup button has no letter).
#[test]
fn screen_setup_is_in_the_screen_box() {
    let wp = shows(F::Screen, "", &["Screen", "Setup... Shft+F1"]);
    drop(wp);
    let mut wp = open(true, F::Screen, "");
    wp.input(Input::Func(F::Setup));
    assert!(screen(&wp).contains("═ Screen Setup ═") && screen(&wp).contains("6. Zoom"), "{}", screen(&wp));
    crate::dlg::set(false);
    // 5.1: Ctrl-F3 as it was
    let wp = open(false, F::Screen, "");
    assert!(!screen(&wp).contains("Setup"), "{}", screen(&wp));
}

/// Issue 21: Zoom reaches the smallest letters the screen draws; its list
/// has a blank line above and below, and the arrows move in it.
#[test]
fn zoom_goes_down_to_the_smallest_letters() {
    let mut wp = open(true, F::Setup, "24");
    let s = screen(&wp);
    assert!(s.contains("6. Smallest text"), "{s}");
    // the blank lines: the line under the title and the one over the bottom frame
    let lines: Vec<&str> = s.lines().collect();
    let top = lines.iter().position(|l| l.contains("Zoom (Screen Size) ═")).unwrap();
    let first = lines.iter().position(|l| l.contains("1. Automatic")).unwrap();
    let last = lines.iter().position(|l| l.contains("6. Smallest text")).unwrap();
    assert_eq!((first, lines[last + 2].contains('╚')), (top + 2, true), "{s}");
    keys(&mut wp, "6");
    assert_eq!((wp.settings.zoom_px, wp.settings.screen_mode.as_str()), (crate::setup::MIN_ZOOM_PX, "fit"));
    // Smaller text stops there too
    let mut wp = open(true, F::Setup, "24");
    for _ in 0..5 {
        keys(&mut wp, "5");
        keys(&mut wp, "4");
    }
    assert_eq!(wp.settings.zoom_px, crate::setup::MIN_ZOOM_PX);
    // the arrows and Enter
    let mut wp = open(true, F::Setup, "24");
    for _ in 0..3 {
        wp.input(Input::Func(F::Down));
    }
    wp.input(Input::Func(F::Enter));
    assert!(wp.settings.zoom_px > 0, "{}", wp.settings.zoom_px);
    let mut s = wp.settings.clone();
    s.zoom_px = 0;
    s.screen_mode = "fit".into();
    let _ = s.save();
    crate::dlg::set(false);
}
