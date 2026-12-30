//! Alt-= : WP 5.1's pull-down menu bar
//! (`File Edit Search Layout Mark Tools Font Graphics Help`).
//!
//! Every item stands for the keystrokes that do the same thing (exactly
//! like WP 5.1, where the pull-downs only feed the function-key menus), so
//! the menus never get out of step with the keyboard.  Mouse: click on the
//! bar or an item; the right mouse button opens the bar.

use crate::grid::*;
use crate::keys::{Func, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

/// When an item can be chosen (others are shown in `[ ]`).
#[derive(Clone, Copy, PartialEq)]
enum When {
    Always,
    Block,
    NoBlock,
    /// the cursor in a table (the keys go to Table Edit; elsewhere they would choose in the Columns/Tables menu)
    Table,
    /// while a macro is being recorded
    Recording,
    /// while no macro is being recorded
    NotRecording,
    /// no Block, and something cut or copied to paste (6.2: Paste is dim without)
    Paste,
    /// never: what 6.2 has and this program has not (shown dim)
    Never,
}

enum Act {
    /// Feed these inputs (as if typed).
    Keys(&'static [Input]),
    /// A submenu.
    Sub(&'static [Mi]),
    /// Call a function.
    Call(fn(&mut Wp)),
    /// A separator line.
    Sep,
}

struct Mi {
    /// Label with `~` before the mnemonic letter.
    label: &'static str,
    /// Shortcut key shown on the right.
    key: &'static str,
    act: Act,
    when: When,
}

const fn it(label: &'static str, key: &'static str, keys: &'static [Input]) -> Mi {
    Mi { label, key, act: Act::Keys(keys), when: When::Always }
}
const fn blk(label: &'static str, key: &'static str, keys: &'static [Input]) -> Mi {
    Mi { label, key, act: Act::Keys(keys), when: When::Block }
}
const fn nob(label: &'static str, key: &'static str, keys: &'static [Input]) -> Mi {
    Mi { label, key, act: Act::Keys(keys), when: When::NoBlock }
}
const fn sub(label: &'static str, key: &'static str, items: &'static [Mi]) -> Mi {
    Mi { label, key, act: Act::Sub(items), when: When::Always }
}
const fn call(label: &'static str, key: &'static str, f: fn(&mut Wp)) -> Mi {
    Mi { label, key, act: Act::Call(f), when: When::Always }
}
const fn rec(label: &'static str, key: &'static str, keys: &'static [Input], recording: bool) -> Mi {
    Mi { label, key, act: Act::Keys(keys), when: if recording { When::Recording } else { When::NotRecording } }
}
const fn tbl(label: &'static str, key: &'static str, keys: &'static [Input]) -> Mi {
    Mi { label, key, act: Act::Keys(keys), when: When::Table }
}
const SEP: Mi = Mi { label: "", key: "", act: Act::Sep, when: When::Always };
/// An item of 6.2 that this program has not: dim.
const fn off(label: &'static str) -> Mi {
    Mi { label, key: "", act: Act::Call(|_| {}), when: When::Never }
}

const fn f(x: Func) -> Input {
    Input::Func(x)
}
const fn c(x: char) -> Input {
    Input::Char(x)
}

use Func as F;

// ------------------------------------------------------------------ File

const TEXT_IN: &[Mi] = &[
    it("DOS ~Text (CR/LF to HRt)", "", &[f(F::TextInOut), c('1'), c('2')]),
    it("DOS Text (CR/LF to ~SRt)", "", &[f(F::TextInOut), c('1'), c('3')]),
    it("S~preadsheet", "", &[f(F::TextInOut), c('5')]),
];
const TEXT_OUT: &[Mi] = &[
    it("DOS ~Text", "", &[f(F::TextInOut), c('1'), c('1')]),
    it("~Word (.docx)", "", &[f(F::TextInOut), c('3'), c('1')]),
    it("~PDF", "", &[f(F::TextInOut), c('3'), c('2')]),
    it("~Generic (plain text)", "", &[f(F::TextInOut), c('3'), c('3')]),
];
const PASSWORD: &[Mi] = &[
    it("~Add/Change", "", &[f(F::TextInOut), c('2'), c('1')]),
    it("~Remove", "", &[f(F::TextInOut), c('2'), c('2')]),
];
// (from 6.x: the Button Bar)
const BBAR51: &[Mi] = &[
    call("~Show/Hide", "", toggle_button_bar),
    call("~Edit", "", crate::bbar::edit_in_use),
    call("Se~lect", "", crate::bbar::open_select),
    call("~Options", "", crate::bbar::open_options),
];
const SETUP: &[Mi] = &[
    it("~Mouse", "", &[f(F::Setup), c('1')]),
    it("~Display", "", &[f(F::Setup), c('2')]),
    it("~Environment", "", &[f(F::Setup), c('3')]),
    it("~Initial Settings", "", &[f(F::Setup), c('4')]),
    it("~Keyboard Layout", "", &[f(F::Setup), c('5')]),
    it("~Location of Files", "", &[f(F::Setup), c('6')]),
    sub("~Button Bar", "", BBAR51),
];
const FILE: &[Mi] = &[
    // (New, Open as Copy and Exit All Docs come from 6.x)
    call("~New", "", file_new),
    it("~Retrieve", "Shft-F10", &[f(F::Retrieve)]),
    call("Open as Cop~y", "", open_as_copy),
    it("~Save", "F10", &[f(F::Save)]),
    // (the groups of 5.1)
    sub("Text ~In", "Ctrl-F5", TEXT_IN),
    sub("Text ~Out", "Ctrl-F5", TEXT_OUT),
    sub("Pass~word", "Ctrl-F5", PASSWORD),
    it("Re~visions", "Ctrl-F5", &[f(F::TextInOut), c('6')]),
    SEP,
    it("List ~Files", "F5", &[f(F::List)]),
    call("Temp~late", "", crate::templates::menu),
    it("Su~mmary", "", &[f(F::Format), c('3'), c('5')]),
    SEP,
    it("~Print", "Shft-F7", &[f(F::Print)]),
    SEP,
    sub("Se~tup", "Shft-F1", SETUP),
    SEP,
    it("~Go to Shell", "Ctrl-F1", &[f(F::Shell)]),
    it("E~xit", "F7", &[f(F::Exit)]),
    call("Exit ~All Docs", "", exit_all),
];

/// 6.2, Font, Print Color: the box Color Selection, as Ctrl-F8, C opens
/// it from the Font box.
fn print_color62(wp: &mut Wp) {
    let s = crate::dlg_font::color_selection(wp, None);
    wp.push(s);
}

// ------------------------------------------------------------------ Edit

const APPEND: &[Mi] = &[blk("To ~File", "", &[f(F::Move), c('1'), c('4')])];
// 6.2: To File and To Clipboard, the block or, with none, the whole document
const APPEND62: &[Mi] = &[call("To ~File...", "", append_to_file), call("To ~Clipboard", "", append_to_clipboard)];
const SELECT: &[Mi] = &[
    nob("~Sentence", "", &[f(F::Move), c('1')]),
    nob("~Paragraph", "", &[f(F::Move), c('2')]),
    nob("P~age", "", &[f(F::Move), c('3')]),
];
// 6.2: the text is blocked, nothing more (the Move box is Ctrl-F4)
const SELECT62: &[Mi] = &[
    Mi { label: "~Sentence", key: "", act: Act::Call(|wp| crate::move62::select(wp, 0)), when: When::NoBlock },
    Mi { label: "~Paragraph", key: "", act: Act::Call(|wp| crate::move62::select(wp, 1)), when: When::NoBlock },
    Mi { label: "P~age", key: "", act: Act::Call(|wp| crate::move62::select(wp, 2)), when: When::NoBlock },
];
const COMMENT: &[Mi] = &[
    it("~Create", "", &[f(F::TextInOut), c('4'), c('1')]),
    it("~Edit", "", &[f(F::TextInOut), c('4'), c('2')]),
    it("Convert to ~Text", "", &[f(F::TextInOut), c('4'), c('3')]),
];
const CASE: &[Mi] = &[blk("To ~Upper", "", &[f(F::Switch), c('1')]), blk("To ~Lower", "", &[f(F::Switch), c('2')])];
// (from 6.x: the current document in a frame)
const FRAME51: &[Mi] = &[
    call("~Frame", "", crate::frames::frame),
    call("Mi~nimize", "", crate::frames::minimize),
    call("Ma~ximize", "", window_maximize),
    call("~Move (arrow keys, Enter)", "", crate::frames::move_keys),
    call("~Size (arrow keys, Enter)", "", crate::frames::size_keys),
];
const EDIT: &[Mi] = &[
    blk("~Move (Cut)", "^Ctrl-X", &[f(F::Move), c('1'), c('1')]),
    blk("~Copy", "^Ctrl-C", &[f(F::Move), c('1'), c('2')]),
    Mi { label: "~Paste", key: "^Ctrl-V", act: Act::Call(crate::move62::paste), when: When::NoBlock },
    // (5.1 brackets Append and Convert Case without a Block, Switch
    // Document and Window with one; Delete is Del either way)
    Mi { label: "~Append", key: "", act: Act::Sub(APPEND), when: When::Block },
    // (the groups of 5.1)
    SEP,
    it("~Delete", "Del", &[f(F::Del)]),
    Mi { label: "~Undelete", key: "F1", act: Act::Keys(&[f(F::Cancel)]), when: When::NoBlock },
    it("U~ndo", "Ctrl-Z", &[f(F::CtrlLetter('Z'))]),
    // (our own: a letter of its own, R E D O are taken by items of 5.1;
    // the path "Edit > Redo" of a Button Bar still finds the Redo of 6.2)
    call("Redo ~Last Undo", "!Ctrl-Y", redo),
    SEP,
    it("~Block", "Alt-F4", &[f(F::Block)]),
    sub("S~elect", "", SELECT),
    sub("C~omment", "Ctrl-F5", COMMENT),
    Mi { label: "Con~vert Case", key: "Shft-F3", act: Act::Sub(CASE), when: When::Block },
    SEP,
    nob("~Switch Document", "Shft-F3", &[f(F::Switch)]),
    nob("~Window", "Ctrl-F3", &[f(F::Screen), c('1')]),
    // (from 6.x: all documents on the screen at once)
    call("~Tile Windows", "", window_tile),
    call("Cascade W~indows", "", window_cascade),
    sub("Window ~Frame", "", FRAME51),
    SEP,
    it("~Reveal Codes", "Alt-F3", &[f(F::RevealCodes)]),
];

// ---------------------------------------------------------------- Search

const EXTENDED: &[Mi] = &[
    it("~Forward", "Home,F2", &[f(F::Home), f(F::SearchFwd)]),
    it("~Backward", "Home,Shft-F2", &[f(F::Home), f(F::SearchBack)]),
    call("~Next", "", |wp| search_again(wp, true)),
    call("~Previous", "", |wp| search_again(wp, false)),
    it("~Replace", "Home,Alt-F2", &[f(F::Home), f(F::Replace)]),
];
const SEARCH: &[Mi] = &[
    it("~Forward", "F2", &[f(F::SearchFwd)]),
    it("~Backward", "Shft-F2", &[f(F::SearchBack)]),
    call("~Next", "", |wp| search_again(wp, true)),
    call("~Previous", "", |wp| search_again(wp, false)),
    // (the groups of 5.1)
    SEP,
    it("~Replace", "Alt-F2", &[f(F::Replace)]),
    SEP,
    sub("~Extended", "", EXTENDED),
    SEP,
    it("~Go to", "Ctrl-Home", &[f(F::GoTo)]),
];

fn search_again(wp: &mut Wp, forward: bool) {
    if wp.last_search.is_empty() {
        wp.input(Input::Func(if forward { Func::SearchFwd } else { Func::SearchBack }));
    } else {
        wp.do_search(forward);
        wp.after_edit();
    }
}

// ---------------------------------------------------------------- Layout

const COLUMNS: &[Mi] = &[
    it("~On", "", &[f(F::ColumnsTable), c('1'), c('1')]),
    it("O~ff", "", &[f(F::ColumnsTable), c('1'), c('2')]),
    it("~Define", "", &[f(F::ColumnsTable), c('1'), c('3')]),
];
const TABLES: &[Mi] = &[
    it("~Create", "", &[f(F::ColumnsTable), c('2'), c('1')]),
    it("~Edit", "", &[f(F::ColumnsTable), c('2'), c('2')]),
];
const MATH: &[Mi] = &[
    it("~On", "", &[f(F::ColumnsTable), c('3'), c('1')]),
    it("O~ff", "", &[f(F::ColumnsTable), c('3'), c('2')]),
    it("~Define", "", &[f(F::ColumnsTable), c('3'), c('3')]),
    it("~Calculate", "", &[f(F::ColumnsTable), c('3'), c('4')]),
    // (6.2 has Floating Cell as a group of its own, not under Math)
    call("Floating Ce~ll...", "", floating_cell),
];
fn floating_cell(wp: &mut Wp) {
    let s = crate::math::floating_cell(wp);
    wp.push(s);
}
const FOOTNOTE: &[Mi] = &[
    it("~Create", "", &[f(F::Footnote), c('1'), c('1')]),
    it("~Edit", "", &[f(F::Footnote), c('1'), c('2')]),
    it("~New Number", "", &[f(F::Footnote), c('1'), c('3')]),
    it("~Options", "", &[f(F::Footnote), c('1'), c('4')]),
];
const ENDNOTE: &[Mi] = &[
    it("~Create", "", &[f(F::Footnote), c('2'), c('1')]),
    it("~Edit", "", &[f(F::Footnote), c('2'), c('2')]),
    it("~New Number", "", &[f(F::Footnote), c('2'), c('3')]),
    it("~Options", "", &[f(F::Footnote), c('2'), c('4')]),
    it("~Placement", "", &[f(F::Footnote), c('3')]),
];
const JUSTIFY: &[Mi] = &[
    it("~Left", "", &[f(F::Format), c('1'), c('j'), c('1'), f(F::Exit)]),
    it("~Center", "", &[f(F::Format), c('1'), c('j'), c('2'), f(F::Exit)]),
    it("~Right", "", &[f(F::Format), c('1'), c('j'), c('3'), f(F::Exit)]),
    it("~Full", "", &[f(F::Format), c('1'), c('j'), c('4'), f(F::Exit)]),
];
const ALIGN: &[Mi] = &[
    it("~Indent ->", "F4", &[f(F::Indent)]),
    it("I~ndent -><-", "Shft-F4", &[f(F::DblIndent)]),
    it("~Margin Rel <-", "Shft-Tab", &[f(F::MarRel)]),
    it("~Center", "Shft-F6", &[f(F::Center)]),
    it("~Flush Right", "Alt-F6", &[f(F::FlushRight)]),
    it("~Tab Align", "Ctrl-F6", &[f(F::TabAlign)]),
    it("Hard ~Page", "Ctrl-Enter", &[f(F::HardPage)]),
];
const LAYOUT: &[Mi] = &[
    it("~Line", "Shft-F8", &[f(F::Format), c('1')]),
    it("~Page", "Shft-F8", &[f(F::Format), c('2')]),
    it("~Document", "Shft-F8", &[f(F::Format), c('3')]),
    it("~Other", "Shft-F8", &[f(F::Format), c('4')]),
    SEP,
    sub("~Columns", "Alt-F7", COLUMNS),
    sub("~Tables", "Alt-F7", TABLES),
    sub("~Math", "Alt-F7", MATH),
    SEP,
    sub("~Footnote", "Ctrl-F7", FOOTNOTE),
    sub("~Endnote", "Ctrl-F7", ENDNOTE),
    SEP,
    sub("~Justify", "", JUSTIFY),
    sub("~Align", "", ALIGN),
    SEP,
    it("~Styles", "Alt-F8", &[f(F::Style)]),
];

// ------------------------------------------------------------------ Mark

const XREF: &[Mi] = &[
    it("~Reference", "", &[f(F::MarkText), c('1'), c('1')]),
    it("~Target", "", &[f(F::MarkText), c('1'), c('2')]),
    it("~Both", "", &[f(F::MarkText), c('1'), c('3')]),
];
// (Alt-F5, 4 marks a Short Form without a Block too; Edit Full is in Define)
const TOA: &[Mi] = &[
    it("Mark ~Short", "", &[f(F::MarkText), c('4')]),
    blk("Mark ~Full", "", &[f(F::MarkText), c('4')]),
    nob("~Edit Full", "", &[f(F::MarkText), c('5'), c('5')]),
];
const MASTER: &[Mi] = &[
    it("~Expand", "", &[f(F::MarkText), c('6'), c('3')]),
    it("~Condense", "", &[f(F::MarkText), c('6'), c('4')]),
];
const COMPARE: &[Mi] = &[
    it("~Compare with Disk Document", "", &[f(F::MarkText), c('7'), c('7')]),
    it("~Accept All Changes", "", &[f(F::MarkText), c('7'), c('5')]),
    it("~Reject All Changes", "", &[f(F::MarkText), c('7'), c('6')]),
];
const MARK: &[Mi] = &[
    it("~Index", "Alt-F5", &[f(F::MarkText), c('3')]),
    blk("Table of ~Contents", "", &[f(F::MarkText), c('1')]),
    blk("~List", "", &[f(F::MarkText), c('2')]),
    sub("Cross-~Reference", "Alt-F5", XREF),
    sub("Table of ~Authorities", "", TOA),
    SEP,
    it("~Define", "Alt-F5", &[f(F::MarkText), c('5')]),
    // (the groups of 5.1)
    SEP,
    it("~Generate", "", &[f(F::MarkText), c('6')]),
    SEP,
    sub("~Master Documents", "", MASTER),
    it("~Subdocument", "Alt-F5", &[f(F::MarkText), c('2')]),
    SEP,
    it("~Track Changes", "Alt-F5", &[f(F::MarkText), c('7')]),
    sub("Document C~ompare", "", COMPARE),
];

// ----------------------------------------------------------------- Tools

const MACRO: &[Mi] = &[it("~Define", "Ctrl-F10", &[f(F::MacroDefine)]), it("E~xecute", "Alt-F10", &[f(F::Macro)])];
const OUTLINE: &[Mi] = &[
    it("~On", "", &[f(F::DateOutline), c('4'), c('1')]),
    it("O~ff", "", &[f(F::DateOutline), c('4'), c('2')]),
    it("~Move Family", "", &[f(F::DateOutline), c('4'), c('3')]),
    it("~Copy Family", "", &[f(F::DateOutline), c('4'), c('4')]),
    it("~Delete Family", "", &[f(F::DateOutline), c('4'), c('5')]),
    SEP,
    call("~Edit Outline", "Ctrl-O", crate::outline::edit_mode),
    call("~Show Levels...", "", crate::outline::levels_prompt),
    call("Hide/Show ~Body Text", "", crate::outline::toggle_body),
    call("~Hide Family", "", crate::outline::hide_family),
    call("Show F~amily", "", crate::outline::show_family),
    call("Outline Ba~r", "", crate::outline::toggle_bar),
];
const MERGE_CODES: &[Mi] = &[
    it("~Field", "", &[f(F::MergeCodes), c('1')]),
    it("~End Record", "", &[f(F::MergeCodes), c('2')]),
    it("~Input", "", &[f(F::MergeCodes), c('3')]),
    it("~Page Off", "", &[f(F::MergeCodes), c('4')]),
    it("~Next Record", "", &[f(F::MergeCodes), c('5')]),
    it("~More", "", &[f(F::MergeCodes), c('6')]),
];
const TOOLS: &[Mi] = &[
    it("Sp~ell", "Ctrl-F2", &[f(F::Spell)]),
    it("T~hesaurus", "Alt-F1", &[f(F::Thesaurus)]),
    call("~Grammar", "", crate::grammar::start),
    SEP,
    sub("M~acro", "", MACRO),
    SEP,
    nob("Date ~Text", "Shft-F5", &[f(F::DateOutline), c('1')]),
    nob("Date ~Code", "Shft-F5", &[f(F::DateOutline), c('2')]),
    nob("Date ~Format", "Shft-F5", &[f(F::DateOutline), c('3')]),
    SEP,
    sub("~Outline", "Shft-F5", OUTLINE),
    nob("~Paragraph Number", "Shft-F5", &[f(F::DateOutline), c('5')]),
    nob("~Define", "Shft-F5", &[f(F::DateOutline), c('6')]),
    SEP,
    sub("Me~rge Codes", "Shft-F9", MERGE_CODES),
    it("~Merge", "Ctrl-F9", &[f(F::MergeSort), c('1')]),
    // (the groups of 5.1)
    SEP,
    it("~Sort", "Ctrl-F9", &[f(F::MergeSort), c('2')]),
    SEP,
    it("~Line Draw", "Ctrl-F3", &[f(F::Screen), c('2')]),
];

// ------------------------------------------------------------------ Font

const APPEARANCE: &[Mi] = &[
    it("~Bold", "F6", &[f(F::Font), c('2'), c('1')]),
    it("~Underline", "F8", &[f(F::Font), c('2'), c('2')]),
    it("~Double Underline", "", &[f(F::Font), c('2'), c('3')]),
    it("~Italics", "^Ctrl-I", &[f(F::Font), c('2'), c('4')]),
    it("~Outline", "", &[f(F::Font), c('2'), c('5')]),
    it("Sh~adow", "", &[f(F::Font), c('2'), c('6')]),
    it("Small ~Cap", "", &[f(F::Font), c('2'), c('7')]),
    it("~Redline", "", &[f(F::Font), c('2'), c('8')]),
    it("~Strikeout", "", &[f(F::Font), c('2'), c('9')]),
];
const FONT: &[Mi] = &[
    nob("Base F~ont", "Ctrl-F8", &[f(F::Font), c('4')]),
    SEP,
    nob("~Normal", "Ctrl-F8", &[f(F::Font), c('3')]),
    sub("~Appearance", "Ctrl-F8", APPEARANCE),
    // (the groups of 5.1)
    it("Su~perscript", "", &[f(F::Font), c('1'), c('1')]),
    it("Su~bscript", "", &[f(F::Font), c('1'), c('2')]),
    it("~Fine", "", &[f(F::Font), c('1'), c('3')]),
    it("~Small", "", &[f(F::Font), c('1'), c('4')]),
    it("~Large", "", &[f(F::Font), c('1'), c('5')]),
    it("~Very Large", "", &[f(F::Font), c('1'), c('6')]),
    it("~Extra Large", "", &[f(F::Font), c('1'), c('7')]),
    SEP,
    nob("Print ~Color", "Ctrl-F8", &[f(F::Font), c('5')]),
    SEP,
    it("C~haracters", "Ctrl-V", &[f(F::Compose)]),
    call("Hidden ~Text...", "", crate::extras::hidden_text),
    Mi { label: "~Drop Cap...", key: "", act: Act::Call(crate::extras::drop_cap), when: When::NoBlock },
    call("Nu~mber Form", "", crate::extras::number_form),
];

// -------------------------------------------------------------- Graphics

macro_rules! box_menu {
    ($name:ident, $n:literal) => {
        const $name: &[Mi] = &[
            it("~Create", "", &[f(F::Graphics), c($n), c('1')]),
            it("~Edit", "", &[f(F::Graphics), c($n), c('2')]),
            it("~New Number", "", &[f(F::Graphics), c($n), c('3')]),
            it("~Options", "", &[f(F::Graphics), c($n), c('4')]),
        ];
    };
}
box_menu!(FIGURE, '1');
box_menu!(TABLE_BOX, '2');
box_menu!(TEXT_BOX, '3');
box_menu!(USER_BOX, '4');
const EQUATION: &[Mi] = &[
    it("~Create", "", &[f(F::Graphics), c('6'), c('1')]),
    it("~Edit", "", &[f(F::Graphics), c('6'), c('2')]),
    it("~New Number", "", &[f(F::Graphics), c('6'), c('3')]),
    it("~Options", "", &[f(F::Graphics), c('6'), c('4')]),
];
const GLINE: &[Mi] = &[
    it("Create ~Horizontal", "", &[f(F::Graphics), c('5'), c('1')]),
    it("Create ~Vertical", "", &[f(F::Graphics), c('5'), c('2')]),
    it("Edit H~orizontal", "", &[f(F::Graphics), c('5'), c('3')]),
    it("Edit V~ertical", "", &[f(F::Graphics), c('5'), c('4')]),
];
const BORDERS: &[Mi] = &[it("~Paragraph", "", &[f(F::Graphics), c('7'), c('1')]), it("P~age", "", &[f(F::Graphics), c('7'), c('2')])];
const GRAPHICS: &[Mi] = &[
    sub("~Figure", "Alt-F9", FIGURE),
    sub("~Table Box", "Alt-F9", TABLE_BOX),
    sub("Text ~Box", "Alt-F9", TEXT_BOX),
    sub("~User Box", "Alt-F9", USER_BOX),
    sub("~Equation", "Alt-F9", EQUATION),
    // (the groups of 5.1)
    SEP,
    sub("~Line", "Alt-F9", GLINE),
    sub("B~orders", "Alt-F9", BORDERS),
];

// ------------------------------------------------------------------ Help

const HELP: &[Mi] = &[
    it("~Help", "F3", &[f(F::Help)]),
    call("~Index", "", |wp| crate::help::open_index(wp, 'A')),
    call("How ~Do I", "", crate::howdoi::open),
    call("~Coaches", "", crate::coach::list),
    call("T~utorial", "", crate::tutorial::open),
    call("~Macros", "", crate::help::open_macros),
    call("~Template", "", crate::help::open_template),
    call("~System Information", "", crate::help::open_sysinfo),
];

// ------------------------------------------------- the menu bar of 6.x
// (Setup, Display, Interface: 6.2 dialog boxes).  The same idea: every
// item feeds the keys that do it, so only what the program can do is
// listed, in the place a 6.x user looks for it.

const SETUP62: &[Mi] = &[
    it("~Mouse...", "", &[f(F::Setup), c('m')]),
    it("~Display...", "", &[f(F::Setup), c('d')]),
    it("~Environment...", "", &[f(F::Setup), c('e')]),
    it("~Keyboard Layout...", "", &[f(F::Setup), c('k')]),
    it("~Location of Files...", "", &[f(F::Setup), c('5')]),
    // (6.2: Color Palette; here as the Setup box names it)
    it("~Color Printing Palette...", "", &[f(F::Setup), c('6')]),
    it("~Initial Settings...", "", &[f(F::Setup), c('i')]),
    it("~Work Like...", "", &[f(F::Setup), c('o')]),
];
/// File, New: the first document that is not in use.
fn file_new(wp: &mut Wp) {
    if wp.refuse_in_sub_editor() {
        return;
    }
    match (0..wp.docs.len()).find(|&k| !wp.doc_in_use(k)) {
        Some(k) => {
            let _ = wp.switch_to(k);
        }
        None => wp.flash("ERROR: All documents are in use — exit one first (F7)"),
    }
}

/// What Edit, Append adds to a file or the clipboard (6.2): the block,
/// or the whole document when no block is on.  The block goes off.
fn append_els(wp: &mut Wp) -> Vec<crate::doc::El> {
    let els = wp.ed_ref().block_els().unwrap_or_else(|| wp.ed_ref().doc.els.clone());
    wp.ed().block_anchor = None;
    els
}

/// Edit, Append, To File (6.2): asks for the file; the text goes to its end.
fn append_to_file(wp: &mut Wp) {
    let els = append_els(wp);
    wp.push(crate::colmove::append_prompt(els));
}

/// Edit, Append, To Clipboard (6.2).
fn append_to_clipboard(wp: &mut Wp) {
    let els = append_els(wp);
    crate::blockextra::append_clip(wp, &els);
}

/// File, Open as Copy: the file's text as a new, unnamed document, so the
/// file itself cannot be overwritten by accident.
pub(crate) fn open_as_copy(wp: &mut Wp) {
    wp.push(crate::fileprompt::FilePrompt::new(crate::screens::Prompt::new("Document to open as a copy:", "", |wp, s| {
        let s = s.filter(|s| !s.trim().is_empty())?;
        let p = wp.resolve_path(&s);
        if !p.is_file() {
            wp.flash(&format!("ERROR: File not found — {}", p.display()));
            return None;
        }
        // (not while a footnote, header … is open: the message says so)
        if !crate::open62::free_doc(wp) {
            return None;
        }
        wp.retrieve(&p);
        let e = wp.ed();
        if e.path.is_some() {
            e.path = None;
            e.modified = true;
            wp.flash("Opened as a copy — it has no name yet");
        }
        None
    }), "open").title("Open Document as Copy").label62("Filename:"));
}

/// File, Exit All Docs: leave the program if nothing is unsaved;
/// otherwise go to the first document with unsaved changes and ask for
/// it as F7 does (nothing is ever dropped without being asked about).
pub(crate) fn exit_all(wp: &mut Wp) {
    // (in a footnote, header …: the document itself is kept aside, its changes unseen here;
    // one left open in another document: back into it, to be finished first)
    if wp.refuse_in_sub_editor() || wp.refuse_with_waiting_sub_editor() {
        return;
    }
    // (a question waits already, as when a macro says Exit All twice: it first)
    if wp.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::Question) {
        return;
    }
    match (0..wp.docs.len()).find(|&k| wp.docs[k].modified && wp.doc_in_use(k)) {
        None => wp.quit = true,
        Some(k) => {
            if k != wp.cur && !wp.switch_to(k) {
                return;
            }
            wp.exit_flow();
            wp.message = Some(format!("Doc {} has unsaved changes — answer for it, then choose Exit All again", k + 1));
        }
    }
}

fn toggle_ruler(wp: &mut Wp) {
    crate::setup::change(wp, |s| s.ruler = !s.ruler);
}

fn toggle_button_bar(wp: &mut Wp) {
    crate::setup::change(wp, |s| s.button_bar = !s.button_bar);
}

fn toggle_ribbon(wp: &mut Wp) {
    crate::setup::change(wp, |s| s.ribbon = !s.ribbon);
}

fn toggle_scroll_bar(wp: &mut Wp) {
    crate::setup::change(wp, |s| s.scroll_bar = !s.scroll_bar);
}

const FILE62: &[Mi] = &[
    call("~New", "", file_new),
    it("~Open...", "Shft+F10", &[f(F::Retrieve)]),
    it("~Retrieve...", "", &[f(F::Retrieve)]),
    call("Open as Cop~y...", "", open_as_copy),
    call("~Template...", "", crate::templates::menu),
    it("~Close", "F7", &[f(F::Exit)]),
    // (6.2: Ctrl-F12 saves at once, F10 Save As is the box Save Document)
    it("~Save", "Ctrl+F12", &[f(F::Other(crate::keys::K62_SAVE))]),
    it("Save ~As...", "F10", &[f(F::Save)]),
    SEP,
    it("~File Manager...", "F5", &[f(F::List)]),
    sub("~Master Document", "Alt+F5", MASTER62),
    sub("Compare ~Documents", "Alt+F5", COMPARE62),
    it("S~ummary...", "", &[f(F::Format), c('d'), c('s')]),
    SEP,
    // (the rows of 6.2's File menu, which fills the screen: Revisions is
    // under Compare Documents, a password is given in the box Save As, F8)
    sub("Se~tup", "Shft+F1", SETUP62),
    SEP,
    it("~Print...", "Shft+F7", &[f(F::Print)]),
    it("Print Pre~view...", "Shft+F7", &[f(F::Print), c('v')]),
    SEP,
    it("~Go to Shell...", "Ctrl+F1", &[f(F::Shell)]),
    it("E~xit...", "F7", &[f(F::Exit)]),
    call("Exit A~ll Docs...", "Home,F7", exit_all),
];
const EDIT62: &[Mi] = &[
    it("~Undo", "Ctrl+Z", &[f(F::CtrlLetter('Z'))]),
    call("Re~do", "!Ctrl+Y", redo),
    Mi { label: "U~ndelete...", key: "F1", act: Act::Keys(&[f(F::Cancel)]), when: When::NoBlock },
    nob("~Repeat...", "^Ctrl+R", &[f(F::Esc)]),
    SEP,
    // (as 6.2: Cut and Paste, Copy and Paste wait for Enter where the text
    // goes, as the box Move Block; Cut and Copy put the block on the
    // clipboard at once, Paste puts back what was cut or copied last)
    blk("Cut and Past~e", "Ctrl+Del", &[f(F::Other(crate::keys::K62_CUT_PASTE))]),
    blk("Cop~y and Paste", "Ctrl+Ins", &[f(F::Other(crate::keys::K62_COPY_PASTE))]),
    Mi { label: "Cu~t", key: "^Ctrl+X", act: Act::Call(crate::move62::cut), when: When::Block },
    Mi { label: "~Copy", key: "^Ctrl+C", act: Act::Call(crate::move62::copy), when: When::Block },
    Mi { label: "~Paste", key: "^Ctrl+V", act: Act::Call(crate::move62::paste), when: When::Paste },
    sub("~Append", "", APPEND62),
    SEP,
    it("~Block", "Alt+F4", &[f(F::Block)]),
    sub("~Select", "", SELECT62),
    // (6.2: dim without a block)
    Mi { label: "Con~vert Case", key: "Shft+F3", act: Act::Sub(CASE), when: When::Block },
    SEP,
    it("Searc~h...", "F2", &[f(F::SearchFwd)]),
    it("Rep~lace...", "Alt+F2", &[f(F::Replace)]),
    SEP,
    it("Boo~kmark...", "Shft+F12", &[f(F::Other(crate::keys::K62_BOOKMARK))]),
    // (Set QuickMark and Find QuickMark: Ctrl+Q and Ctrl+F, and buttons of
    // the box Bookmark, as in 6.2; the menu keeps 6.2's groups on 25 lines)
    it("~Go to...", "Ctrl+Home", &[f(F::GoTo)]),
];
// View, Zoom: the Screen Size choices of Setup, Display
const ZOOM62: &[Mi] = &[
    it("~Automatic (large letters)", "", &[f(F::Setup), c('d'), c('4'), c('1'), f(F::Exit)]),
    it("~Whole Page Width", "", &[f(F::Setup), c('d'), c('4'), c('2'), f(F::Exit)]),
    it("~Classic 80 Columns", "", &[f(F::Setup), c('d'), c('4'), c('3'), f(F::Exit)]),
    // (Ctrl+= and Ctrl+Shift+- zoom the page in Page and Graphics Mode)
    it("~Larger Text", "@Ctrl+=", &[f(F::Setup), c('d'), c('4'), c('4'), f(F::Exit)]),
    it("~Smaller Text", "@Ctrl+Shift+-", &[f(F::Setup), c('d'), c('4'), c('5'), f(F::Exit)]),
    it("S~mallest Text", "", &[f(F::Setup), c('d'), c('4'), c('6'), f(F::Exit)]),
];
const BBAR_SETUP62: &[Mi] = &[
    call("~Edit...", "", crate::bbar::edit_in_use),
    call("~Select...", "", crate::bbar::open_select),
    call("~Options...", "", crate::bbar::open_options),
];
// (the groups and order of 6.2; Split Window and Print Preview, which
// 6.2 has elsewhere, with Zoom)
const VIEW62: &[Mi] = &[
    call("~Text Mode", "Ctrl+F3", crate::pagemode::view_text),
    call("~Graphics Mode", "Ctrl+F3", crate::pagemode::view_graphics),
    call("Page ~Mode", "Ctrl+F3", crate::pagemode::view_page),
    SEP,
    it("Reveal ~Codes", "Alt+F3", &[f(F::RevealCodes)]),
    call("Ri~bbon", "", toggle_ribbon),
    call("~Ruler", "", toggle_ruler),
    call("~Outline Bar", "", crate::outline::toggle_bar),
    call("Pull-Down Men~us", "", |wp| crate::setup::change(wp, |s| s.pull_down62 = !s.pull_down62)),
    SEP,
    call("~Button Bar", "", toggle_button_bar),
    sub("Button Bar S~etup", "", BBAR_SETUP62),
    SEP,
    sub("~Zoom", "", ZOOM62),
    call("Split ~Window", "Ctrl+F3", crate::frames::split_prompt),
    it("~Print Preview...", "Shft+F7", &[f(F::Print), c('v')]),
    SEP,
    call("~Horizontal Scroll Bar", "", |wp| crate::setup::change(wp, |s| s.hscroll_bar = !s.hscroll_bar)),
    call("~Vertical Scroll Bar", "", toggle_scroll_bar),
    SEP,
    // (6.2 shows Ctrl+F3: its Screen box, Setup)
    call("~Screen Setup...", "Ctrl+F3", |wp| {
        let s = crate::setup::screen_setup62();
        wp.push(s);
    }),
];
const ENDNOTE62: &[Mi] = &[
    it("~Create", "", &[f(F::Footnote), c('e'), c('1')]),
    it("~Edit", "", &[f(F::Footnote), c('e'), c('2')]),
    it("~New Number", "", &[f(F::Footnote), c('e'), c('3')]),
    it("~Options", "", &[f(F::Footnote), c('e'), c('4')]),
    it("~Placement", "", &[f(F::Footnote), c('p')]),
];
const COMMENT62: &[Mi] = &[
    it("~Create", "", &[f(F::Footnote), c('c'), c('1')]),
    it("~Edit", "", &[f(F::Footnote), c('c'), c('2')]),
    it("Convert to ~Text", "", &[f(F::Footnote), c('c'), c('3')]),
];
const LAYOUT62: &[Mi] = &[
    it("C~haracter...", "Shft+F8", &[f(F::Format), c('c')]),
    it("~Line...", "Shft+F8", &[f(F::Format), c('1')]),
    it("~Page...", "Shft+F8", &[f(F::Format), c('p')]),
    it("~Document...", "Shft+F8", &[f(F::Format), c('d')]),
    it("~Columns...", "Alt+F7", &[f(F::ColumnsTable), c('1')]),
    SEP,
    it("En~velope...", "Alt+F12", &[f(F::Other(crate::keys::K62_ENVELOPE))]),
    it("Make ~It Fit...", "Shft+F8", &[f(F::Format), c('8')]),
    it("~Other...", "Shft+F8", &[f(F::Format), c('o')]),
    SEP,
    it("~Margins...", "Shft+F8", &[f(F::Format), c('m')]),
    sub("~Justification", "", JUSTIFY62),
    it("Ta~b Set...", "Ctrl+F11", &[f(F::Other(crate::keys::K62_TAB_SET))]),
    sub("~Alignment", "", ALIGN),
    SEP,
    it("~Header/Footer/Watermark...", "", &[f(F::Format), c('h')]),
    sub("~Footnote", "Ctrl+F7", FOOTNOTE),
    sub("~Endnote", "Ctrl+F7", ENDNOTE62),
    sub("Comme~nt", "Ctrl+F7", COMMENT62),
    SEP,
    it("~Styles...", "Alt+F8", &[f(F::Style)]),
    call("~QuickFormat...", "Shft+F8", crate::extras::quickformat),
];
// (Justification is 2 in the Line Format box of 6.x)
const JUSTIFY62: &[Mi] = &[
    it("~Left", "", &[f(F::Format), c('1'), c('2'), c('1'), f(F::Exit)]),
    it("~Center", "", &[f(F::Format), c('1'), c('2'), c('2'), f(F::Exit)]),
    it("~Right", "", &[f(F::Format), c('1'), c('2'), c('3'), f(F::Exit)]),
    it("~Full", "", &[f(F::Format), c('1'), c('2'), c('4'), f(F::Exit)]),
    it("Full, ~All Lines", "", &[f(F::Format), c('1'), c('2'), c('5'), f(F::Exit)]),
];
// (6.2: Play, Record, Control; Stop and Edit are this program's)
const MACRO62: &[Mi] = &[
    it("~Play...", "Alt+F10", &[f(F::Macro)]),
    rec("~Record...", "Ctrl+F10", &[f(F::MacroDefine)], false),
    it("~Control...", "Ctrl+PgUp", &[f(F::MacroCommands)]),
    rec("~Stop", "Ctrl+F10", &[f(F::MacroDefine)], true),
    rec("~Edit...", "Home,Ctrl+F10", &[f(F::Home), f(F::MacroDefine)], false),
];
const DATE62: &[Mi] = &[
    nob("~Text", "", &[f(F::DateOutline), c('1')]),
    nob("~Code", "", &[f(F::DateOutline), c('2')]),
    Mi { label: "~Format...", key: "", act: Act::Call(|wp| { let s = crate::datebox62::formats(wp); wp.push(s) }), when: When::NoBlock },
];
const OUTL: Input = f(F::Other(crate::keys::K62_OUTLINE));
const OUTLINE62: &[Mi] = &[
    // (as 6.2 has them; the labels that change: `outline62::menu_label`)
    it("Out~line Options...", "", &[OUTL]),
    SEP,
    it("~Begin New Outline...", "", &[OUTL, c('1')]),
    it("~Outline Style...", "", &[OUTL, c('3')]),
    call("~End Outline", "", crate::outline62::end),
    SEP,
    call("~Next Level", "Tab", |wp| { crate::outline62::adjust(wp, crate::outline62::To::Step(1)); }),
    call("~Previous Level", "Shft+Tab", |wp| { crate::outline62::adjust(wp, crate::outline62::To::Step(-1)); }),
    call(crate::outline62::ITEM_LABEL, "^Ctrl+T", crate::outline::toggle_item),
    SEP,
    call("~Hide Family", "", |wp| { crate::outline62::hide_show(wp, 0); }),
    call("~Show Family", "", |wp| { crate::outline62::hide_show(wp, 1); }),
    call(crate::outline62::BODY_LABEL, "", crate::outline::toggle_body),
    SEP,
    Mi { label: "~Move Family", key: "", act: Act::Call(|wp| { crate::outline62::move_copy(wp, 0); }), when: When::NoBlock },
    Mi { label: "Cop~y Family", key: "", act: Act::Call(|wp| { crate::outline62::move_copy(wp, 1); }), when: When::NoBlock },
    Mi { label: "Cut ~Family", key: "", act: Act::Call(|wp| { crate::outline62::move_copy(wp, 2); }), when: When::NoBlock },
    Mi { label: "P~aste", key: "", act: Act::Call(crate::move62::paste), when: When::Paste },
];
// The Mark box of 6.x (Alt-F5) has other numbers: its letters are fed.
const XREF62: &[Mi] = &[
    it("~Reference", "", &[f(F::MarkText), c('t'), c('r')]),
    it("~Target", "", &[f(F::MarkText), c('t'), c('t')]),
    it("~Both", "", &[f(F::MarkText), c('t'), c('b')]),
];
const MASTER62: &[Mi] = &[
    it("~Expand", "", &[f(F::MarkText), c('m'), c('e')]),
    it("~Condense", "", &[f(F::MarkText), c('m'), c('c')]),
    it("~Subdocument...", "", &[f(F::MarkText), c('m'), c('s')]),
];
const COMPARE62: &[Mi] = &[
    it("~Add Markings...", "", &[f(F::MarkText), c('a')]),
    it("~Remove Markings...", "", &[f(F::MarkText), c('r')]),
    SEP,
    it("~Compare with Disk Document", "", &[f(F::MarkText), c('c'), c('7')]),
    it("Accept A~ll Changes", "", &[f(F::MarkText), c('c'), c('5')]),
    it("Re~ject All Changes", "", &[f(F::MarkText), c('c'), c('6')]),
    SEP,
    it("Re~visions...", "", &[f(F::TextInOut), c('6')]),
    // (Mark Text of 6.2's Mark box, Alt-F5)
    it("~Track Changes...", "Alt+F5", &[f(F::MarkText), c('c')]),
];
// Index, Table of Contents, List (6.2: each with Mark and Define); the
// Define box of the Mark box (Alt-F5) has them as 1 ToC, 2 List, 3 Index,
// 4 ToA
const INDEX62: &[Mi] = &[it("~Mark...", "", &[f(F::MarkText), c('t'), c('i')]), it("~Define...", "", &[f(F::MarkText), c('d'), c('d'), c('3')])];
const TOC62: &[Mi] = &[blk("~Mark...", "", &[f(F::MarkText), c('1')]), it("~Define...", "", &[f(F::MarkText), c('d'), c('d'), c('1')])];
const LIST62: &[Mi] = &[blk("~Mark...", "", &[f(F::MarkText), c('2')]), it("~Define...", "", &[f(F::MarkText), c('d'), c('d'), c('2')])];
const TOA62: &[Mi] = &[
    blk("Mark ~Short", "", &[f(F::MarkText), c('4')]),
    blk("Mark ~Full", "", &[f(F::MarkText), c('4')]),
    nob("Short F~orm", "", &[f(F::MarkText), c('t'), c('s')]),
    it("~Define...", "", &[f(F::MarkText), c('d'), c('d'), c('4')]),
];
// Tools, Merge (6.2: Shift-F9 the codes, Ctrl-F9 the merge itself)
const MERGE62: &[Mi] = &[it("~Run...", "Ctrl+F9", &[f(F::MergeSort), c('1')]), it("~Define...", "Shft+F9", &[f(F::MergeCodes)])];
// (the groups of 6.2; Sound Clip, which this program has not, left out)
const TOOLS62: &[Mi] = &[
    // (Alt-F1 is the Writing Tools box in this interface)
    it("~Writing Tools...", "Alt+F1", &[f(F::Thesaurus)]),
    SEP,
    sub("~Macro", "", MACRO62),
    sub("~Outline", "Ctrl+F5", OUTLINE62),
    sub("M~erge", "Shft+F9", MERGE62),
    it("~Sort...", "Ctrl+F9", &[f(F::MergeSort), c('2')]),
    sub("~Date", "Shft+F5", DATE62),
    SEP,
    sub("~Index", "Alt+F5", INDEX62),
    sub("Table of ~Contents", "Alt+F5", TOC62),
    sub("~List", "Alt+F5", LIST62),
    sub("Cross-~Reference", "Alt+F5", XREF62),
    sub("Table of ~Authorities", "", TOA62),
    it("~Generate...", "Alt+F5", &[f(F::MarkText), c('g')]),
    SEP,
    sub("Mat~h", "Alt+F7", MATH),
    it("S~preadsheet...", "Alt+F7", &[f(F::ColumnsTable), c('s'), c('s')]),
    SEP,
    it("H~ypertext...", "Alt+F5", &[f(F::MarkText), c('h')]),
];
// With the cursor in a table, the key of Table Edit (Alt-F11) goes
// straight to Table Edit, and these feed its keys.
const TE: Input = f(F::Other(crate::keys::K62_TABLE_EDIT));
// (Multiple Tables, Floating Cell and Calculate as 6.2 has them; 6.2's
// Reformat All Numbers is not in this program)
const MULTI62: &[Mi] = &[off("~Reformat All Numbers"), call("~Join", "", |wp| crate::tables::tblops::join_or_split(wp, false)), call("~Split", "", |wp| crate::tables::tblops::join_or_split(wp, true))];
const FLOAT62: &[Mi] = &[call("~Create...", "", floating_cell), call("~Edit...", "", floating_cell)];
const CALC62: &[Mi] = &[call("~All", "", |wp| crate::math::recalc(wp, false)), tbl("~Current Table", "", &[TE, c('a')])];
const TABLE62: &[Mi] = &[
    it("~Create Table...", "Alt+F7", &[f(F::ColumnsTable), c('2'), c('1')]),
    it("~Edit...", "Alt+F11", &[TE]),
    sub("Multi~ple Tables", "", MULTI62),
    sub("Floatin~g Cell", "", FLOAT62),
    SEP,
    tbl("~Insert...", "Ins", &[TE, f(F::Typeover)]),
    tbl("~Delete...", "Del", &[TE, f(F::Del)]),
    tbl("~Join Cells", "", &[TE, c('7')]),
    tbl("~Split Cell(s)", "", &[TE, c('8')]),
    // (Move, Cell, Copy: the box Copy Cell)
    tbl("Cop~y Cell...", "", &[TE, f(F::Move), c('4'), c('p')]),
    SEP,
    // (Table Edit of 6.2: 1 Cell, 2 Column, 3 Row, 4 Table, 5 Formula, 6 Lines/Fill)
    tbl("Cell ~Format...", "", &[TE, c('1')]),
    tbl("C~olumn Format...", "", &[TE, c('2')]),
    tbl("~Row Format...", "", &[TE, c('3')]),
    tbl("~Table Format...", "", &[TE, c('4')]),
    tbl("~Lines/Fill...", "", &[TE, c('6')]),
    SEP,
    sub("C~alculate", "", CALC62),
    // (with Block on: the cells of the block, as Table Edit's AutoFill)
    tbl("A~utoFill", "", &[TE, c('u')]),
    tbl("For~mula...", "", &[TE, c('5')]),
    tbl("~Names...", "", &[TE, c('n')]),
    // (Column Format, Size Column To Fit, OK)
    tbl("Si~ze Column to Fit", "", &[TE, c('2'), c('z'), f(F::Exit)]),
];
/// Edit, Redo: what Undo took back last.
fn redo(wp: &mut Wp) {
    if !wp.ed().redo() {
        wp.flash("Nothing to redo");
    }
    wp.after_edit();
}
use crate::frames::{cascade as window_cascade, maximize as window_maximize, tile as window_tile};

// (as 6.2 has it, with Move, Size and the split screen of 5.1 added)
const WINDOW62: &[Mi] = &[
    call("Mi~nimize", "", crate::frames::minimize),
    call("~Frame", "", crate::frames::frame),
    call("~Maximize", "", window_maximize),
    SEP,
    call("~Tile", "", window_tile),
    call("~Cascade", "", window_cascade),
    SEP,
    call("Ne~xt", "^Ctrl+Y", |wp| crate::frames::next(wp, false)),
    call("~Previous", "", |wp| crate::frames::next(wp, true)),
    it("~Switch", "Shft+F3", &[f(F::Switch)]),
    // (6.2: F3, the box Switch to Document)
    call("S~witch to...", "%Home,Shft+F3", crate::doclist::open),
    SEP,
    call("Mo~ve", "", crate::frames::move_keys),
    call("Si~ze", "", crate::frames::size_keys),
    call("Sp~lit Screen...", "Ctrl+F3", crate::frames::split_prompt),
];
// The Font menu of 6.x switches the attributes directly (its Font box,
// Ctrl-F8, has check boxes instead of 5.1's menus).
macro_rules! attr62 {
    ($label:literal, $key:literal, $a:ident) => {
        call($label, $key, |wp| crate::menus::apply_attr(wp, crate::doc::Attr::$a))
    };
}
const SIZE_POS62: &[Mi] = &[
    attr62!("Su~perscript", "", Superscript),
    attr62!("Su~bscript", "", Subscript),
    SEP,
    attr62!("~Fine", "", Fine),
    attr62!("~Small", "", Small),
    attr62!("~Large", "", Large),
    attr62!("~Very Large", "", VeryLarge),
    attr62!("~Extra Large", "", ExtraLarge),
];
const FONT62: &[Mi] = &[
    it("~Font...", "Ctrl+F8", &[f(F::Font)]),
    SEP,
    Mi { label: "~Normal", key: "^Ctrl+N", act: Act::Call(crate::menus::normal_attrs), when: When::NoBlock },
    sub("Si~ze/Position", "Ctrl+F8", SIZE_POS62),
    attr62!("~Bold", "F6", Bold),
    attr62!("~Underline", "F8", Underline),
    attr62!("~Double Underline", "", DblUnderline),
    attr62!("~Italics", "^Ctrl+I", Italic),
    attr62!("~Outline", "", Outline),
    attr62!("Sh~adow", "", Shadow),
    attr62!("Small ~Caps", "", SmallCaps),
    attr62!("~Redline", "", Redline),
    attr62!("~Strikeout", "", Strikeout),
    SEP,
    // (as Ctrl-F8, C: the box Color Selection, measured on the real 6.2;
    // with Block on the colour goes around the block)
    call("Print Co~lor...", "Ctrl+F8", print_color62),
    SEP,
    it("C~haracters...", "Ctrl+V", &[f(F::Compose)]),
    call("Hidden ~Text...", "", crate::extras::hidden_text),
    Mi { label: "Dro~p Cap...", key: "", act: Act::Call(crate::extras::drop_cap), when: When::NoBlock },
    // (an addition of this program, behind what 6.2 has)
    SEP,
    call("Nu~mber Form...", "", crate::extras::number_form),
];
// The Graphics box of 6.x: Graphics Boxes (Create, Edit, Numbering, Styles
// as 6.2 has them, gboxdlg.rs; the box options of each kind after them),
// Graphics Lines, Borders.
// (B again: the box Graphics Boxes, where Options is 5)
const BOXOPTS62: &[Mi] = &[
    it("~Figure Box...", "", &[f(F::Graphics), c('b'), c('b'), c('5'), c('1')]),
    it("~Table Box...", "", &[f(F::Graphics), c('b'), c('b'), c('5'), c('2')]),
    it("Te~xt Box...", "", &[f(F::Graphics), c('b'), c('b'), c('5'), c('3')]),
    it("~User Box...", "", &[f(F::Graphics), c('b'), c('b'), c('5'), c('4')]),
    it("~Equation Box...", "", &[f(F::Graphics), c('b'), c('b'), c('5'), c('5')]),
];
const GBOXES62: &[Mi] = &[
    it("~Create...", "", &[f(F::Graphics), c('b'), c('1')]),
    it("~Edit...", "", &[f(F::Graphics), c('b'), c('2')]),
    it("~Numbering...", "", &[f(F::Graphics), c('b'), c('3')]),
    it("~Styles...", "", &[f(F::Graphics), c('b'), c('4')]),
    sub("~Options", "", BOXOPTS62),
];
const GLINE62: &[Mi] = &[
    // (as the box Graphics Lines: Create Graphics Line, Select Graphics
    // Line To Edit, the line styles; gline62.rs)
    it("~Create...", "", &[f(F::Graphics), c('l'), c('1')]),
    it("~Edit...", "", &[f(F::Graphics), c('l'), c('2')]),
    it("~Styles...", "", &[f(F::Graphics), c('l'), c('3')]),
];
const BORDERS62: &[Mi] = &[
    it("~Paragraph...", "", &[f(F::Graphics), c('o'), c('1')]),
    it("P~age...", "", &[f(F::Graphics), c('o'), c('2')]),
    it("~Column...", "", &[f(F::Graphics), c('o'), c('3')]),
    it("~Styles...", "", &[f(F::Graphics), c('o'), c('4')]),
];
const GRAPHICS62: &[Mi] = &[
    call("~Retrieve Image...", "", crate::gboxdlg::retrieve_image),
    SEP,
    sub("Graphics ~Boxes", "Alt+F9", GBOXES62),
    sub("Graphics ~Lines", "Alt+F9", GLINE62),
    sub("B~orders", "Alt+F9", BORDERS62),
    SEP,
    call("~Fill Styles...", "Alt+F9", fill_styles),
    call("Line ~Styles...", "", crate::linefill::open_line_styles),
    SEP,
    it("Line ~Draw...", "Ctrl+F3", &[f(F::Screen), c('5')]),
];
/// Graphics, Fill Styles (6.2): the fills of the document (Alt-F9, 4).
fn fill_styles(wp: &mut Wp) {
    let s = crate::fmtbox62::fill_styles62(wp);
    wp.push(s);
}
const HELP62: &[Mi] = &[
    it("~Contents...", "F3", &[f(F::Help)]),
    call("~Index...", "", |wp| crate::help::open_index(wp, 'A')),
    call("~How Do I...", "", crate::howdoi::open),
    call("~Template", "", crate::help::open_template),
    SEP,
    call("C~oaches...", "", crate::coach::list),
    call("~Macros...", "", crate::help::open_macros),
    call("T~utorial...", "", crate::tutorial::open),
    SEP,
    call("~System Information...", "", crate::help::open_sysinfo),
];

const BAR62: [(&str, &[Mi]); 10] = [
    ("~File", FILE62),
    ("~Edit", EDIT62),
    ("~View", VIEW62),
    ("~Layout", LAYOUT62),
    ("~Tools", TOOLS62),
    ("F~ont", FONT62),
    ("T~able", TABLE62),
    ("~Graphics", GRAPHICS62),
    ("~Window", WINDOW62),
    ("~Help", HELP62),
];

/// The menu bar in use: 5.1's (without the entries that come from 6.x
/// when Setup hides the extras), or 6.x's with the dialog-box interface.
fn bar() -> &'static [(&'static str, &'static [Mi])] {
    if crate::dlg::on() {
        &BAR62
    } else if crate::dlg::extras() {
        &BAR
    } else {
        thread_local! {
            static PLAIN: std::cell::Cell<Option<&'static [(&'static str, &'static [Mi])]>> = const { std::cell::Cell::new(None) };
        }
        PLAIN.with(|p| match p.get() {
            Some(b) => b,
            None => {
                let b: &'static [(&'static str, &'static [Mi])] = Box::leak(BAR.iter().map(|(l, items)| (*l, plain(items))).collect::<Vec<_>>().into_boxed_slice());
                p.set(Some(b));
                b
            }
        })
    }
}

/// The entries of the 5.1 bar that come from 6.x (Help keeps How Do I
/// and Coaches: help does no harm).
const EXTRAS_51: [&str; 21] = [
    "~Button Bar",
    "Window ~Frame",
    "~New",
    "Open as Cop~y",
    "Exit ~All Docs",
    "Temp~late",
    "~Tile Windows",
    "Cascade W~indows",
    "Floating Ce~ll...",
    "~Grammar",
    "~Edit Outline",
    "~Show Levels...",
    "Hide/Show ~Body Text",
    "Outline Ba~r",
    "Hidden ~Text...",
    "~Drop Cap...",
    "Nu~mber Form",
    "B~orders",
    "T~utorial",
    "~Macros",
    "~System Information",
];

/// A menu of the 5.1 bar without its extras (built once, kept).
fn plain(items: &'static [Mi]) -> &'static [Mi] {
    let mut v: Vec<Mi> = Vec::new();
    for m in items {
        if EXTRAS_51.contains(&m.label) {
            continue;
        }
        let act = match &m.act {
            Act::Keys(k) => Act::Keys(k),
            Act::Sub(s) => Act::Sub(plain(s)),
            Act::Call(f) => Act::Call(*f),
            // (no separator first, and no two in a row)
            Act::Sep if v.last().map_or(true, |l| matches!(l.act, Act::Sep)) => continue,
            Act::Sep => Act::Sep,
        };
        v.push(Mi { label: m.label, key: m.key, act, when: m.when });
    }
    while v.last().is_some_and(|l| matches!(l.act, Act::Sep)) {
        v.pop();
    }
    Box::leak(v.into_boxed_slice())
}

const BAR: [(&str, &[Mi]); 9] = [
    ("~File", FILE),
    ("~Edit", EDIT),
    ("~Search", SEARCH),
    ("~Layout", LAYOUT),
    ("~Mark", MARK),
    ("~Tools", TOOLS),
    ("F~ont", FONT),
    ("~Graphics", GRAPHICS),
    ("~Help", HELP),
];

/// Screen columns of the bar entries (start, end).
fn bar_cols() -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    // (5.1: from the first column, one space apart; 6.x: two)
    let (mut col, gap) = if crate::dlg::on() { (1, 2) } else { (0, 1) };
    for (label, _) in bar() {
        let w = width(label);
        v.push((col, col + w));
        col += w + gap;
    }
    v
}

/// The bar entry under a screen column of the top row.
pub fn item_at(col: usize) -> Option<usize> {
    bar_cols().iter().position(|&(a, b)| col + 1 >= a && col < b + 1)
}

/// Rows the visible menu bar takes above the document.
pub fn bar_rows(wp: &Wp) -> usize {
    // the dialog-box interface always shows the bar, as 6.x does
    if crate::dlg::on() {
        return usize::from(wp.settings.pull_down62);
    }
    if wp.settings.menu_bar_visible { 1 + usize::from(wp.settings.menu_bar_separator) } else { 0 }
}

fn mnemonic(label: &str) -> Option<char> {
    let mut it = label.chars();
    while let Some(c) = it.next() {
        if c == '~' {
            return it.next().map(|c| c.to_ascii_lowercase());
        }
    }
    None
}

impl Wp {
    /// Setup → Display → Menu Options → Menu Letter Display.
    pub fn mnemonic_style(&self) -> Style {
        letter_style(self, self.theme.normal)
    }
    /// The keys and letters of a menu drawn with `text_menu` or `text_key`:
    /// in the 5.1 interface `Grid::text_mn` gives the letters (not the keys)
    /// the style of Menu Letter Display.
    pub fn menu_style(&self) -> Style {
        if crate::dlg::on() { self.mnemonic_style() } else { self.theme.bold }
    }
    /// What 5.1 shows bold beside the keys and letters of its choices: the
    /// title of a menu, its headings and values, the name in front of a
    /// line of choices and its answer (`: 0`), a question, a prompt with
    /// what is typed (measured).  The 6.2 interface: plain text.
    pub fn strong(&self) -> Style {
        if crate::dlg::on() { self.theme.normal } else { self.theme.bold }
    }
}

fn letter_style(wp: &Wp, base: Style) -> Style {
    match wp.settings.menu_letters.as_str() {
        "underline" => base.flags(F_UNDER),
        "reverse" => base.reverse(),
        "none" => base,
        _ => {
            if crate::dlg::resolve_style(base) == wp.theme.normal {
                wp.theme.bold
            } else if crate::mono::on(wp) {
                // black and white: bold, as on a monochrome display
                base.flags(F_BOLD)
            } else {
                // a highlighted (reverse) background: a contrasting colour
                let bg = crate::dlg::resolve(base.bg);
                let light = bg == pal::WHITE || bg == pal::LGRAY || bg == pal::CYAN || bg == pal::LCYAN;
                Style { fg: if light { pal::RED } else { pal::WHITE }, ..base }.flags(F_BOLD)
            }
        }
    }
}

fn bar_style(wp: &Wp) -> Style {
    if crate::dlg::on() {
        return crate::dlg::BOX;
    }
    look51(wp).0
}

/// The colours of the bar and the pull-downs of 5.1: text, mnemonic
/// letters, the chosen entry.  As 5.1 (Setup: Display, Menu Options) the
/// text has the colour of Shadow, the letters that of Redline (with the
/// standard colours blue on grey, red on grey), the chosen entry that of
/// Block (grey on red) without its letter marked.  A colour set whose
/// Shadow is the colour of the text has the text in reverse instead, and
/// letters as Menu Letter Display says; one whose Block is on the ground
/// of the bar has the chosen entry in the colour of the text.
pub(crate) fn look51(wp: &Wp) -> (Style, Style, Style) {
    // (the same in every document: her Doc 2 colours are the text's only)
    let t = wp.theme_for(0);
    let n = t.normal;
    let readable = |s: Style| s.fg != s.bg;
    let shadow = t.attr[crate::doc::Attr::Shadow as usize];
    let bar = if shadow.bg != n.bg && readable(shadow) { shadow } else { n.reverse() };
    let red = t.attr[crate::doc::Attr::Redline as usize];
    let own = matches!(wp.settings.menu_letters.as_str(), "underline" | "reverse" | "none");
    let mut letter = if !own && red.bg == bar.bg && red.fg != bar.fg { red } else { letter_style(wp, bar) };
    let sel = if t.block.bg != bar.bg && readable(t.block) { t.block } else { n };
    // a letter in the colours of the chosen entry (Reverse where the chosen
    // entry is the bar reversed) would look like a chosen entry of one
    // letter: its ground goes bright (or dark, if it is bright already),
    // or, where that is the colour of the letter, it is underlined
    let (rl, rs) = (crate::dlg::resolve_style(letter), crate::dlg::resolve_style(sel));
    if (rl.fg, rl.bg) == (rs.fg, rs.bg) {
        letter = match pal::ALL.iter().position(|&c| c == rl.bg).map(|k| pal::ALL[k ^ 8]) {
            Some(bg) if bg != rl.fg => Style { fg: rl.fg, bg, flags: letter.flags },
            _ => letter.flags(F_UNDER),
        };
    }
    (bar, letter, sel)
}

/// 5.1: where the shortcut keys start in a pull-down (columns from its
/// left side: one after the longest label with a key) and its inner width
/// (the last column holds the arrow of a submenu), as 5.1 lays them out.
fn cols51(wp: &Wp, items: &[Mi]) -> (usize, usize) {
    let key = |m: &Mi| if matches!(m.act, Act::Sep) { "" } else { shown_key(wp, m.key) };
    let kc = items.iter().filter(|m| !key(m).is_empty()).map(|m| 2 + width(m.label) + 1).max().unwrap_or(0);
    let end = items.iter().filter(|m| !matches!(m.act, Act::Sep)).map(|m| if key(m).is_empty() { 2 + width(m.label) } else { kc + width(key(m)) }).max().unwrap_or(8);
    (kc, end.max(4))
}

/// The shortcut as it is on the active keyboard (Alternate: F1 Help,
/// Esc Cancel).
pub(crate) fn shown_key(wp: &Wp, k: &'static str) -> &'static str {
    // the Ctrl-letter keys of 6.2 (Setup, Work Like): "^" marks a key
    // that is there only with them, "!" one that is there only without
    let like62 = crate::compat::is62("shortcuts");
    // (a key marked "^" is the 6.2 key itself: Paste stays Ctrl-V; only Compose moves to Ctrl-W)
    let own = k.starts_with('^');
    // "%": Switch To, which is F3 on the keyboard of 6.2 (Setup, Keyboard
    // Layout); with the keys of 5.1 (F3 Help) the key given opens the same box
    if let Some(k) = k.strip_prefix('%') {
        return if wp.keyboard.is_none() && wp.alternate_keys { "F3" } else { k };
    }
    // "@": a zoom key, which zooms the page instead in Page and Graphics Mode
    if let Some(k) = k.strip_prefix('@') {
        return if crate::pagemode::active(wp) { "" } else { k };
    }
    let k = match (k.strip_prefix('^'), k.strip_prefix('!')) {
        (Some(k), _) => if like62 { k } else { "" },
        (_, Some(k)) => if like62 { "" } else { k },
        _ => k,
    };
    match k {
        "Ctrl+V" if like62 && !own => return "Ctrl+W",
        "Ctrl-V" if like62 && !own => return "Ctrl-W",
        _ => {}
    }
    if wp.keyboard.is_none() && wp.alternate_keys {
        match k {
            "F1" => return "Esc",
            "F3" => return "F1",
            _ => {}
        }
    }
    k
}

/// Draw the bar on the top row; `sel` = highlighted entry.
pub fn draw_bar(wp: &Wp, g: &mut Grid, sel: Option<usize>) {
    if !crate::dlg::on() {
        return draw_bar51(wp, g, sel);
    }
    let st = bar_style(wp);
    g.fill_row(0, 0, g.cols, ' ', st);
    for (k, ((label, _), (c0, c1))) in bar().iter().zip(bar_cols()).enumerate() {
        let s = if sel == Some(k) { if crate::dlg::on() { crate::dlg::SEL } else { wp.theme.normal } } else { st };
        g.put(c0 - 1, 0, ' ', s);
        g.text_mn(c0, 0, label, s, letter_style(wp, s));
        g.put(c1, 0, ' ', s);
        if sel.is_some() {
            wp.hit(0, c0 - 1, c1 + 1, HitAction::Select(BAR_HIT + k));
        }
    }
    if wp.settings.menu_bar_separator && g.rows > 1 && !crate::dlg::on() {
        g.fill_row(1, 0, g.cols, '─', wp.theme.normal);
    }
}

/// The bar of 5.1: the entries one space apart from the first column, the
/// chosen one in the colour of a chosen item, "(Press F3 for Help)" at the
/// right (with the key that is Help on the keyboard in use).
fn draw_bar51(wp: &Wp, g: &mut Grid, sel: Option<usize>) {
    let (st, letter, chosen) = look51(wp);
    g.fill_row(0, 0, g.cols, ' ', st);
    let mut end = 0;
    for (k, ((label, _), (c0, c1))) in bar().iter().zip(bar_cols()).enumerate() {
        if sel == Some(k) {
            g.text_mn(c0, 0, label, chosen, chosen);
        } else {
            g.text_mn(c0, 0, label, st, letter);
        }
        if sel.is_some() {
            wp.hit(0, c0, c1 + 1, HitAction::Select(BAR_HIT + k));
        }
        end = c1;
    }
    let help = format!("(Press {} for Help)", shown_key(wp, "F3"));
    if end + 2 + help.len() <= g.cols {
        g.text(g.cols - help.len(), 0, &help, st);
    }
    if wp.settings.menu_bar_separator && g.rows > 1 {
        g.fill_row(1, 0, g.cols, '─', wp.theme.normal);
    }
}

const BAR_HIT: usize = 10_000;
const LEVEL_HIT: usize = 1_000;

/// Open the menu bar (Alt-=); `pull` = open this pull-down at once.
pub fn open(wp: &mut Wp, pull: Option<usize>) {
    let mut m = MenuBar { top: pull.unwrap_or(0), path: Vec::new() };
    if pull.is_some() {
        m.path.push(first_item(bar()[m.top].1));
        m.first_on(wp);
    }
    wp.push(Box::new(m));
}

/// A label as it is named in a path: without `~` and `...`.
fn clean(label: &str) -> String {
    label.replace('~', "").trim_end_matches("...").trim_end_matches('…').trim().to_string()
}

/// Every item of the pull-down menus in use as a path `Menu > Item`
/// (Button Bar Setup, Add Menu Item).
pub fn item_paths() -> Vec<String> {
    fn walk(items: &[Mi], pre: &str, out: &mut Vec<String>) {
        for m in items {
            let p = format!("{pre} > {}", clean(m.label));
            match m.act {
                Act::Sub(s) => walk(s, &p, out),
                Act::Sep => {}
                _ => out.push(p),
            }
        }
    }
    let mut out = Vec::new();
    for (label, items) in bar() {
        walk(items, &clean(label), &mut out);
    }
    out
}

/// The items of a Button Bar made by an earlier version whose menu item
/// has been renamed since: 2.0.9's Graphics Lines menu of the 6.2 bar
/// (Create Horizontal / Create Vertical / Edit Horizontal / Edit Vertical,
/// round 2.0.10: Create / Edit / Styles as in 6.2).  In the 5.1 interface
/// their keys are 5.1's own Graphics, Line items, as they were.
fn old_path(wp: &mut Wp, path: &str) -> bool {
    const KEYS: [(&str, [Input; 3]); 4] = [
        ("Graphics > Graphics Lines > Create Horizontal", [f(F::Graphics), c('l'), c('1')]),
        ("Graphics > Graphics Lines > Create Vertical", [f(F::Graphics), c('l'), c('2')]),
        ("Graphics > Graphics Lines > Edit Horizontal", [f(F::Graphics), c('l'), c('3')]),
        ("Graphics > Graphics Lines > Edit Vertical", [f(F::Graphics), c('l'), c('4')]),
    ];
    let Some(k) = KEYS.iter().position(|(p, _)| *p == path) else { return false };
    if !crate::dlg::on() {
        feed(wp, &KEYS[k].1);
        return true;
    }
    match k {
        // (6.2: the box Create Graphics Line, its Line Orientation set)
        0 => feed(wp, &[f(F::Graphics), c('l'), c('1')]),
        1 => feed(wp, &[f(F::Graphics), c('l'), c('1'), c('1'), c('v'), f(F::Enter)]),
        // (the box Select Graphics Line To Edit)
        _ => feed(wp, &[f(F::Graphics), c('l'), c('2')]),
    }
    true
}

/// Do the menu item `path` (of the bar in use, else of the other one);
/// false if there is none or it cannot be chosen now.
pub fn run_path(wp: &mut Wp, path: &str) -> bool {
    fn find(items: &'static [Mi], parts: &[&str]) -> Option<&'static Mi> {
        let m = items.iter().find(|m| !matches!(m.act, Act::Sep) && clean(m.label) == parts[0])?;
        match (&m.act, parts.len()) {
            (Act::Sub(s), n) if n > 1 => find(s, &parts[1..]),
            (Act::Sub(_), _) => None,
            (_, 1) => Some(m),
            _ => None,
        }
    }
    let parts: Vec<&str> = path.split(" > ").map(str::trim).collect();
    let bars: [&[(&str, &[Mi])]; 3] = [bar(), &BAR62, &BAR];
    let Some(m) = bars.iter().find_map(|b| b.iter().find(|(l, _)| clean(l) == parts[0]).and_then(|(_, items)| find(items, parts.get(1..).unwrap_or(&[])))) else {
        return old_path(wp, path);
    };
    if !MenuBar::enabled(wp, m) {
        return false;
    }
    match m.act {
        Act::Keys(keys) => feed(wp, keys),
        Act::Call(f) => f(wp),
        _ => return false,
    }
    true
}

/// The keys of an item fed in.  The 6.2 interface: a box the keys open on
/// the way to the one the item names (Format for Layout, Other) does not
/// stay under it: the item opens its box alone, as in the real 6.2, and
/// F7 or OK there goes back to the document.
fn feed(wp: &mut Wp, keys: &[Input]) {
    let base = wp.screens.len();
    for k in keys {
        wp.input(k.clone());
        while crate::dlg::on() && wp.screens.len() >= base + 2 && wp.screens[wp.screens.len() - 2].ok_parent() {
            let at = wp.screens.len() - 2;
            wp.screens.remove(at);
        }
    }
}

fn first_item(items: &[Mi]) -> usize {
    items.iter().position(|i| !matches!(i.act, Act::Sep)).unwrap_or(0)
}

pub struct MenuBar {
    top: usize,
    /// Selected item in the open pull-down (path[0]) and its submenus.
    path: Vec<usize>,
}

impl MenuBar {
    /// Items of menu level `lvl` (0 = the pull-down).
    fn items(&self, lvl: usize) -> &'static [Mi] {
        let mut items = bar()[self.top].1;
        for &k in &self.path[..lvl] {
            if let Act::Sub(s) = items[k].act {
                items = s;
            }
        }
        items
    }

    fn enabled(wp: &Wp, m: &Mi) -> bool {
        let block = wp.ed_ref().block_anchor.is_some();
        match m.when {
            When::Always => true,
            When::Block => block,
            When::NoBlock => !block,
            When::Recording => wp.recording.is_some(),
            When::NotRecording => wp.recording.is_none(),
            When::Paste => !block && crate::move62::can_paste(wp),
            When::Never => false,
            When::Table => {
                let e = wp.ed_ref();
                crate::tables::table_at(&e.doc.els, e.cursor).is_some()
            }
        }
    }

    fn step(&mut self, wp: &Wp, delta: isize) {
        let Some(lvl) = self.path.len().checked_sub(1) else { return };
        let items = self.items(lvl);
        let n = items.len() as isize;
        let mut k = self.path[lvl] as isize;
        // (5.1 passes over the items that cannot be chosen now)
        let skip = |m: &Mi| matches!(m.act, Act::Sep) || (!crate::dlg::on() && !Self::enabled(wp, m));
        let mut seen = 0;
        loop {
            k = (k + delta).rem_euclid(n);
            seen += 1;
            if !skip(&items[k as usize]) {
                break;
            }
            if seen >= n {
                // (none can be chosen: as before, the next that is not a line)
                k = self.path[lvl] as isize;
                for _ in 0..n {
                    k = (k + delta).rem_euclid(n);
                    if !matches!(items[k as usize].act, Act::Sep) {
                        break;
                    }
                }
                break;
            }
        }
        self.path[lvl] = k as usize;
    }

    /// A key on the bar or in a menu.
    fn keys(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::MenuBar) | Input::Func(Func::Exit) => Outcome::Close,
            // (5.1, measured) Block closes the bar and turns Block on or off
            Input::Func(Func::Block) if !crate::dlg::on() => {
                feed(wp, &[Input::Func(Func::Block)]);
                Outcome::Close
            }
            Input::Func(Func::Cancel) | Input::Func(Func::Esc) => {
                if self.path.pop().is_some() { Outcome::Keep } else { Outcome::Close }
            }
            Input::Func(Func::Left) => {
                if self.path.len() > 1 {
                    self.path.pop();
                } else {
                    self.switch_top(-1);
                }
                Outcome::Keep
            }
            Input::Func(Func::Right) => {
                if let Some(lvl) = self.path.len().checked_sub(1) {
                    if let Act::Sub(s) = self.items(lvl)[self.path[lvl]].act {
                        self.path.push(first_item(s));
                        return Outcome::Keep;
                    }
                }
                self.switch_top(1);
                Outcome::Keep
            }
            Input::Func(Func::Down) => {
                if self.path.is_empty() {
                    self.path.push(first_item(bar()[self.top].1));
                    self.first_on(wp);
                } else {
                    self.step(wp, 1);
                }
                Outcome::Keep
            }
            Input::Func(Func::Up) => {
                if !self.path.is_empty() {
                    self.step(wp, -1);
                }
                Outcome::Keep
            }
            Input::Func(Func::Home) | Input::Func(Func::PgUp) => {
                if let Some(lvl) = self.path.len().checked_sub(1) {
                    self.path[lvl] = first_item(self.items(lvl));
                }
                Outcome::Keep
            }
            Input::Func(Func::End) | Input::Func(Func::PgDn) => {
                if let Some(lvl) = self.path.len().checked_sub(1) {
                    let n = self.items(lvl).len();
                    self.path[lvl] = n - 1;
                }
                Outcome::Keep
            }
            Input::Func(Func::Enter) | Input::Char(' ') => self.choose(wp),
            Input::Char(c) => self.letter(wp, *c),
            Input::Func(Func::AltLetter(c)) => {
                // Alt + letter on the bar opens that pull-down
                self.path.clear();
                self.letter(wp, *c)
            }
            _ => Outcome::Keep,
        }
    }

    /// 5.1: a menu opens on its first item that can be chosen now.
    fn first_on(&mut self, wp: &Wp) {
        let Some(lvl) = self.path.len().checked_sub(1) else { return };
        let items = self.items(lvl);
        let k = self.path[lvl];
        if crate::dlg::on() || Self::enabled(wp, &items[k]) {
            return;
        }
        if let Some(j) = items.iter().enumerate().skip(k).find(|(_, m)| !matches!(m.act, Act::Sep) && Self::enabled(wp, m)).map(|x| x.0) {
            self.path[lvl] = j;
        }
    }

    fn switch_top(&mut self, delta: isize) {
        let open = !self.path.is_empty();
        self.top = (self.top as isize + delta).rem_euclid(bar().len() as isize) as usize;
        self.path.clear();
        if open {
            self.path.push(first_item(bar()[self.top].1));
        }
    }

    /// Choose the selected item of the deepest level.
    fn choose(&mut self, wp: &mut Wp) -> Outcome {
        let Some(lvl) = self.path.len().checked_sub(1) else {
            self.path.push(first_item(bar()[self.top].1));
            return Outcome::Keep;
        };
        let m = &self.items(lvl)[self.path[lvl]];
        if !Self::enabled(wp, m) {
            return Outcome::Keep;
        }
        match m.act {
            Act::Sub(s) => {
                self.path.push(first_item(s));
                self.first_on(wp);
                Outcome::Keep
            }
            Act::Sep => Outcome::Keep,
            Act::Keys(keys) => {
                feed(wp, keys);
                Outcome::Close
            }
            Act::Call(func) => {
                func(wp);
                Outcome::Close
            }
        }
    }

    /// Mnemonic letter at the current level.
    fn letter(&mut self, wp: &mut Wp, ch: char) -> Outcome {
        let lc = ch.to_ascii_lowercase();
        match self.path.len().checked_sub(1) {
            None => {
                if let Some(k) = bar().iter().position(|(l, _)| mnemonic(l) == Some(lc)) {
                    self.top = k;
                    self.path.push(first_item(bar()[k].1));
                }
                Outcome::Keep
            }
            Some(lvl) => {
                let items = self.items(lvl);
                let pos = items.iter().position(|m| mnemonic(m.label) == Some(lc)).or_else(|| {
                    // numbers choose by position too
                    let d = ch.to_digit(10)? as usize;
                    items.iter().enumerate().filter(|(_, m)| !matches!(m.act, Act::Sep)).nth(d.checked_sub(1)?).map(|x| x.0)
                });
                match pos {
                    // (5.1, measured: the letter of an item that cannot be
                    // chosen now does nothing, the highlight stays)
                    Some(k) if !crate::dlg::on() && !Self::enabled(wp, &items[k]) => Outcome::Keep,
                    Some(k) => {
                        self.path[lvl] = k;
                        self.choose(wp)
                    }
                    None => Outcome::Keep,
                }
            }
        }
    }

    /// Where the box of each open level is drawn on a screen of `cols` by
    /// `rows`.  Every box fits between the bar and the bottom line: one that
    /// would run off the screen moves up, and one with more items than rows
    /// shows the part with the chosen item.
    fn geometry(&self, wp: &Wp, cols: usize, rows: usize) -> Vec<Geo> {
        if !crate::dlg::on() {
            return self.geometry51(wp, cols, rows);
        }
        let mut out = Vec::new();
        let (x0, _) = bar_cols()[self.top];
        let mut x = x0.saturating_sub(1);
        let mut y = 1usize;
        // the bottom line keeps the help text: the last row of a box is above it
        let end = rows.saturating_sub(1);
        for lvl in 0..self.path.len() {
            let items = self.items(lvl);
            let w = items.iter().map(|m| width(crate::outline62::menu_label(wp, m.label)) + if m.key.is_empty() { 0 } else { width(m.key) + 2 } + 3).max().unwrap_or(10).max(8);
            if x + w + 2 > cols {
                x = cols.saturating_sub(w + 2);
            }
            // a pull-down of 6.x hangs from the bar, without a line of its own on top
            let top = !(lvl == 0 && crate::dlg::on());
            let edges = 1 + usize::from(top);
            let vis = items.len().min(end.saturating_sub(1 + edges));
            if y + vis + edges > end {
                y = end.saturating_sub(vis + edges).max(1);
            }
            let sel = self.path[lvl];
            let off = if vis < items.len() { (sel + 1).saturating_sub(vis) } else { 0 };
            out.push(Geo { x, y, w, top, off, vis, joined: false });
            // the submenu opens beside the chosen item
            y = (y + usize::from(top) + sel - off).saturating_sub(1).max(1);
            x += w + 2;
        }
        out
    }

    /// 5.1: the submenu of the chosen item, shown before it is entered
    /// (5.1 shows it as soon as its item is chosen).
    fn preview(&self, wp: &Wp) -> bool {
        let Some(lvl) = self.path.len().checked_sub(1) else { return false };
        let m = &self.items(lvl)[self.path[lvl]];
        matches!(m.act, Act::Sub(_)) && Self::enabled(wp, m)
    }

    /// The boxes of 5.1: a pull-down hangs from its entry of the bar (its
    /// left side under the entry's first letter, no line on top); a
    /// submenu has its top line on the row of its item and its left side
    /// in the column of the item's arrow.  The submenu of the chosen item
    /// is shown too, before it is entered.
    fn geometry51(&self, wp: &Wp, cols: usize, rows: usize) -> Vec<Geo> {
        let mut out = Vec::new();
        let (mut x, _) = bar_cols()[self.top];
        let mut y = 1usize;
        let end = rows.saturating_sub(1);
        let levels = self.path.len() + usize::from(self.preview(wp));
        for lvl in 0..levels {
            let items = self.items(lvl);
            let (_, w) = cols51(wp, items);
            let (px, py) = (x, y);
            if x + w + 2 > cols {
                x = cols.saturating_sub(w + 2);
            }
            let top = lvl > 0;
            let edges = 1 + usize::from(top);
            let vis = items.len().min(end.saturating_sub(1 + edges));
            if y + vis + edges > end {
                y = end.saturating_sub(vis + edges).max(1);
            }
            let sel = self.path.get(lvl).copied().unwrap_or(0);
            let off = if vis < items.len() { (sel + 1).saturating_sub(vis) } else { 0 };
            out.push(Geo { x, y, w, top, off, vis, joined: top && (x, y) == (px, py) });
            y = y + usize::from(top) + sel - off;
            x += w;
        }
        out
    }

    /// The pull-downs of 5.1 (see `geometry51`): blue on grey in a line
    /// frame, separators across, the shortcut keys in a column of their
    /// own, the arrow of a submenu at the right, an item that cannot be
    /// chosen now between [ ], the chosen item a bar in the colour of a
    /// chosen entry.  The bottom line keeps the status line, and the
    /// cursor stands on the chosen item, as in 5.1.
    fn draw51(&self, wp: &Wp, g: &mut Grid) {
        let (st, letter, chosen) = look51(wp);
        let mut cursor = bar_cols().get(self.top).map(|c| (c.0, 0));
        for (lvl, Geo { x, y, w, top, off, vis, joined }) in self.geometry(wp, g.cols, g.rows).into_iter().enumerate() {
            let items = self.items(lvl);
            if vis == 0 {
                continue;
            }
            let (kc, _) = cols51(wp, items);
            let r0 = y + usize::from(top);
            let y1 = r0 + vis;
            for yy in y..=y1 {
                // (a joined top line keeps the arrow of its item)
                let from = if yy == y && joined { x + 1 } else { x };
                g.fill_row(yy, from, x + w + 2, ' ', st);
            }
            for yy in r0..y1 {
                g.put(x, yy, '│', st);
                g.put(x + w + 1, yy, '│', st);
            }
            if top {
                g.fill_row(y, x + 1, x + w + 1, '─', st);
                if !joined {
                    g.put(x, y, '┌', st);
                }
                g.put(x + w + 1, y, '┐', st);
            }
            g.fill_row(y1, x + 1, x + w + 1, '─', st);
            g.put(x, y1, '└', st);
            g.put(x + w + 1, y1, '┘', st);
            if off > 0 {
                if top { g.put(x + w, y, '\u{25B2}', st) } else { g.put(x + w + 1, r0, '\u{25B2}', st) }
            }
            if off + vis < items.len() {
                g.put(x + w, y1, '\u{25BC}', st);
            }
            // (the submenu shown before it is entered has no chosen item)
            let sel = self.path.get(lvl).copied();
            for (k, m) in items.iter().enumerate().skip(off).take(vis) {
                let row = r0 + k - off;
                if let Act::Sep = m.act {
                    g.put(x, row, '├', st);
                    g.fill_row(row, x + 1, x + w + 1, '─', st);
                    g.put(x + w + 1, row, '┤', st);
                    continue;
                }
                let (s, l) = if sel == Some(k) { (chosen, chosen) } else { (st, letter) };
                if sel == Some(k) {
                    cursor = Some((x + 1, row));
                }
                g.fill_row(row, x + 1, x + w + 1, ' ', s);
                let on = MenuBar::enabled(wp, m);
                if !on {
                    g.put(x + 1, row, '[', s);
                    g.put(x + w, row, ']', s);
                } else if crate::pagemode::menu_mark(wp, m.label) {
                    g.put(x + 1, row, '\u{221A}', s);
                }
                g.text_mn(x + 2, row, m.label, s, l);
                let key = shown_key(wp, m.key);
                if !key.is_empty() {
                    g.text(x + kc, row, key, s);
                }
                if on && matches!(m.act, Act::Sub(_)) {
                    g.put(x + w, row, '\u{25BA}', s);
                }
                wp.hit(row, x + 1, x + w + 1, HitAction::Select(lvl * LEVEL_HIT + k));
            }
        }
        g.cursor = cursor;
    }
}

/// The box of one menu level: left column, top row, inner width, whether it
/// has a top line, the first item shown and how many are shown.
struct Geo {
    x: usize,
    y: usize,
    w: usize,
    top: bool,
    off: usize,
    vis: usize,
    /// 5.1: the top line starts at the arrow of the item (which stays)
    joined: bool,
}

/// What the open menu bar says it is (`Screen::kind`).
pub const KIND: ScreenKind = ScreenKind::Menu(0x806B);

impl Screen for MenuBar {
    fn kind(&self) -> ScreenKind {
        KIND
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let out = self.keys(wp, i);
        if matches!(out, Outcome::Keep) {
            self.first_on(wp);
        }
        out
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        if n >= BAR_HIT {
            let k = n - BAR_HIT;
            if k == self.top && !self.path.is_empty() {
                self.path.clear();
            } else {
                self.top = k;
                self.path = vec![first_item(bar()[k].1)];
                self.first_on(wp);
            }
            return Outcome::Keep;
        }
        let (lvl, k) = (n / LEVEL_HIT, n % LEVEL_HIT);
        // (5.1: an item of the submenu shown before it is entered)
        if lvl == self.path.len() && self.preview(wp) {
            self.path.push(k);
            return self.choose(wp);
        }
        if lvl < self.path.len() {
            self.path.truncate(lvl + 1);
            self.path[lvl] = k;
            return self.choose(wp);
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        draw_bar(wp, g, Some(self.top));
        if !crate::dlg::on() {
            return self.draw51(wp, g);
        }
        // 6.x look: gray pull-downs, the chosen item white on red
        let (st, sel_st) = (crate::dlg::BOX, crate::dlg::SEL);
        for (lvl, Geo { x, y, w, top, off, vis, .. }) in self.geometry(wp, g.cols, g.rows).into_iter().enumerate() {
            let items = self.items(lvl);
            if vis == 0 {
                continue;
            }
            // the first item's row, and the bottom line
            let r0 = y + usize::from(top);
            let y1 = r0 + vis;
            for yy in y..=y1 {
                g.fill_row(yy, x, x + w + 2, ' ', st);
            }
            if top {
                g.frame(x, y, x + w + 1, y1, st, false);
            } else {
                // (the row above is the bar's: sides and bottom only)
                for yy in r0..y1 {
                    g.put(x, yy, '│', st);
                    g.put(x + w + 1, yy, '│', st);
                }
                g.fill_row(y1, x + 1, x + w + 1, '─', st);
                g.put(x, y1, '└', st);
                g.put(x + w + 1, y1, '┘', st);
            }
            // more items above or below than the screen has rows for
            if off > 0 {
                if top { g.put(x + w, y, '\u{25B2}', st) } else { g.put(x + w + 1, r0, '\u{25B2}', st) }
            }
            if off + vis < items.len() {
                g.put(x + w, y1, '\u{25BC}', st);
            }
            for (k, m) in items.iter().enumerate().skip(off).take(vis) {
                let row = r0 + k - off;
                if let Act::Sep = m.act {
                    g.put(x, row, '├', st);
                    g.fill_row(row, x + 1, x + w + 1, '─', st);
                    g.put(x + w + 1, row, '┤', st);
                    continue;
                }
                let selected = self.path.get(lvl) == Some(&k);
                let s = if selected { sel_st } else { st };
                g.fill_row(row, x + 1, x + w + 1, ' ', s);
                let on = MenuBar::enabled(wp, m);
                if on {
                    if crate::pagemode::menu_mark(wp, m.label) {
                        g.put(x + 1, row, '\u{221A}', s);
                    }
                    g.text_mn(x + 2, row, crate::outline62::menu_label(wp, m.label), s, letter_style(wp, s));
                } else if crate::dlg::on() {
                    // (6.2: an item that is not available is dim, its letter not marked)
                    let d = crate::dlg::dim_on(s);
                    g.text_mn(x + 2, row, crate::outline62::menu_label(wp, m.label), d, d);
                } else {
                    let plain: String = m.label.chars().filter(|&c| c != '~').collect();
                    g.text(x + 1, row, &format!("[{plain}]"), s);
                }
                let key = shown_key(wp, m.key);
                let right = if let Act::Sub(_) = m.act { format!("{key} \u{25BA}") } else { key.to_string() };
                let right = right.trim_start();
                if !right.is_empty() {
                    let rs = if !on && crate::dlg::on() { crate::dlg::dim_on(s) } else { s };
                    g.text(x + w + 1 - width(right) - 1, row, right, rs);
                }
                wp.hit(row, x + 1, x + w + 1, HitAction::Select(lvl * LEVEL_HIT + k));
            }
        }
        g.cursor = None;
        if !crate::dlg::on() && wp.prompt_row() + 1 < wp.rows {
            // (the line of Reveal Codes keeps the bottom of the screen, the
            // boxes may cover the status line: as measured on 5.1)
            return;
        }
        let row = g.rows - 1;
        g.fill_row(row, 0, g.cols, ' ', st);
        let help = if self.path.is_empty() {
            "Press a highlighted letter or Enter to open a menu; arrows move; Cancel leaves."
        } else {
            "Arrows move; Enter or the highlighted letter chooses; Cancel goes back."
        };
        g.text(0, row, help, st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    #[test]
    fn bar_and_pulldown() {
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(Func::MenuBar));
        let s = screen(&wp);
        assert!(s.lines().next().unwrap().starts_with("File Edit Search Layout Mark Tools Font Graphics Help"), "{s}");
        wp.input(Input::Char('f'));
        let s = screen(&wp);
        assert!(s.contains("Retrieve") && s.contains("Shft-F10") && s.contains("Go to Shell"), "{s}");
        // Layout → Justify → Center inserts [Just:Center]
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Func(Func::Right));
        wp.input(Input::Char('j'));
        wp.input(Input::Char('c'));
        assert!(!wp.has_screens(), "menus closed");
        assert!(wp.ed_ref().doc.els.iter().any(|e| matches!(e, crate::doc::El::Code(crate::doc::Code::Just(crate::doc::Justify::Center)))));
    }

    /// Issue 29: the bar and the pull-downs of 5.1 as the real 5.1 draws
    /// them: blue on grey, red letters, the chosen entry grey on red,
    /// "(Press F1 for Help)" at the right, no line above a pull-down,
    /// separators across, the keys in a column, the arrow of a submenu at
    /// the right, its submenu shown at once with its top line on the item's
    /// row, an item that cannot be chosen between [ ] and passed over by
    /// the arrows, the status line kept.
    #[test]
    fn the_bar_of_5_1_looks_as_in_5_1() {
        crate::dlg::set(false);
        // (the menus of 5.1 without what comes from 6.x, as in the picture)
        crate::dlg::set_extras(false);
        let mut wp = Wp::new(80, 25);
        for ch in "abc".chars() {
            wp.input(Input::Char(ch));
        }
        let grid = |wp: &Wp| {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            g
        };
        let rows = |g: &Grid| (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>();
        // (row and column of a text, in characters)
        let find = |s: &[String], label: &str| {
            let r = s.iter().position(|l| l.contains(label)).unwrap_or_else(|| panic!("{label}\n{s:#?}"));
            (r, s[r][..s[r].find(label).unwrap()].chars().count())
        };
        let at = |g: &Grid, c: usize, r: usize| *g.get(c, r).unwrap();
        let (grey, blue, red) = (pal::LGRAY, pal::BLUE, pal::RED);
        wp.input(Input::Func(Func::MenuBar));
        let g = grid(&wp);
        let s = rows(&g);
        assert!(s[0].starts_with("File Edit Search Layout Mark Tools Font Graphics Help ") && s[0].ends_with(" (Press F1 for Help)"), "{}", s[0]);
        // File chosen: grey on red; Edit blue on grey with a red E
        assert_eq!((at(&g, 0, 0).fg, at(&g, 0, 0).bg, at(&g, 3, 0).bg), (grey, red, red));
        assert_eq!((at(&g, 5, 0).fg, at(&g, 5, 0).bg, at(&g, 6, 0).fg, at(&g, 6, 0).bg, at(&g, 4, 0).bg), (red, grey, blue, grey, grey));
        assert_eq!((at(&g, 70, 0).fg, at(&g, 70, 0).bg), (blue, grey));
        assert_eq!(g.cursor, Some((0, 0)));
        // the File pull-down
        wp.input(Input::Char('f'));
        let g = grid(&wp);
        let s = rows(&g);
        assert!(s[1].starts_with("│ "), "{s:#?}");
        let ((rr, k), (rs, _)) = (find(&s, "Retrieve"), find(&s, "Save "));
        // the right side of the box
        let w = s[rr].chars().skip(1).position(|c| c == '│').unwrap() + 1;
        assert_eq!(find(&s, "Shft-F10").1, s[rs][..s[rs].find("F10").unwrap()].chars().count(), "{s:#?}");
        let (ti, _) = find(&s, "Text In");
        let line: Vec<char> = s[ti].chars().collect();
        assert_eq!((line[w - 1], line[w]), ('\u{25BA}', '│'), "{s:#?}");
        assert!(s.iter().any(|l| l.starts_with(&format!("├{}┤", "─".repeat(w - 1)))), "{s:#?}");
        assert!(s.iter().any(|l| l.starts_with(&format!("└{}┘", "─".repeat(w - 1)))), "{s:#?}");
        assert!(s[24].contains("Doc 1"), "{s:#?}");
        // colours: frame and text blue on grey, the chosen item grey on red, letters red
        assert_eq!((at(&g, 0, rr).fg, at(&g, 0, rr).bg), (blue, grey));
        assert_eq!((at(&g, k, rr).fg, at(&g, k, rr).bg, at(&g, 1, rr).bg, at(&g, w - 1, rr).bg), (grey, red, red, red));
        assert_eq!((at(&g, k, rs).fg, at(&g, k, rs).bg, at(&g, k + 1, rs).fg), (red, grey, blue));
        assert_eq!(g.cursor, Some((1, rr)));
        // Down to Text In (no submenu entered): its submenu is shown beside it,
        // its top line on the item's row after the arrow
        for _ in 0..10 {
            if grid(&wp).cursor == Some((1, ti)) {
                break;
            }
            wp.input(Input::Func(Func::Down));
        }
        let g = grid(&wp);
        let s = rows(&g);
        assert_eq!(g.cursor, Some((1, ti)), "{s:#?}");
        let line: Vec<char> = s[ti].chars().collect();
        assert_eq!((line[w - 1], line[w]), ('\u{25BA}', '─'), "{s:#?}");
        let first = TEXT_IN[0].label.replace('~', "");
        assert!(s[ti + 1].contains(&first), "{s:#?}");
        wp.close_menus();
        // Edit without a block: Move (Cut) and Copy between [ ]; the menu opens on Paste
        open(&mut wp, Some(1));
        let g = grid(&wp);
        let s = rows(&g);
        assert!(s[1].contains("│[Move (Cut)") && s[1].trim_end().ends_with("]│"), "{s:#?}");
        let (paste, _) = find(&s, "Paste");
        assert_eq!(g.cursor.map(|c| c.1), Some(paste), "{s:#?}");
        // Up from Paste passes over Copy and Move (Cut) to the last item
        wp.input(Input::Func(Func::Up));
        let g = grid(&wp);
        let cur = g.cursor.unwrap().1;
        assert!(cur > paste && rows(&g)[cur].contains("Reveal Codes"), "{}", rows(&g)[cur]);
        wp.close_menus();
        // the colours of another set: the bar in reverse of its text
        wp.settings.colors = "wp".into();
        wp.apply_doc_theme();
        open(&mut wp, Some(0));
        let g = grid(&wp);
        assert_eq!((at(&g, 70, 0).fg, at(&g, 70, 0).bg), (wp.theme.normal.bg, wp.theme.normal.fg));
        assert_ne!(at(&g, 1, 1).bg, at(&g, 2, 2).bg);
        wp.close_menus();
        // the 6.2 interface keeps its bar
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(Func::MenuBar));
        let s = rows(&grid(&wp));
        assert!(s[0].starts_with(" File  Edit  View"), "{}", s[0]);
        crate::dlg::set(false);
        crate::dlg::set_extras(true);
    }

    #[test]
    fn mouse_and_cancel() {
        let mut wp = Wp::new(80, 25);
        for ch in "abc".chars() {
            wp.input(Input::Char(ch));
        }
        // right button opens the bar, a click on "Font" its pull-down
        wp.mouse(crate::ui::MouseKind::Right, 10, 10);
        let _ = screen(&wp);
        let (c0, _) = bar_cols()[6];
        wp.mouse(crate::ui::MouseKind::Down, c0, 0);
        let s = screen(&wp);
        assert!(s.contains("Superscript") && s.contains("Extra Large"), "{s}");
        wp.input(Input::Func(Func::Cancel));
        wp.input(Input::Func(Func::Cancel));
        assert!(!wp.has_screens());
    }

    #[test]
    fn visible_bar_moves_document_down() {
        let mut wp = Wp::new(80, 25);
        wp.settings.menu_bar_visible = true;
        for ch in "Hello".chars() {
            wp.input(Input::Char(ch));
        }
        wp.after_edit();
        let s = screen(&wp);
        let lines: Vec<&str> = s.lines().collect();
        assert!(lines[0].contains("File"), "{s}");
        assert!(lines[1].trim_start().starts_with("Hello"), "{s}");
        assert!(lines[24].contains("Doc 1"), "{s}");
    }

    /// The keys of the item `path` leads to (labels without `~` and `...`).
    fn keys_of(items: &'static [Mi], path: &[&str]) -> &'static [Input] {
        let clean = |l: &str| l.replace('~', "").trim_end_matches("...").to_string();
        let it = items.iter().find(|m| clean(m.label) == path[0]).unwrap_or_else(|| panic!("no menu item {path:?}"));
        match &it.act {
            Act::Keys(k) if path.len() == 1 => k,
            Act::Sub(s) if path.len() > 1 => keys_of(s, &path[1..]),
            _ => panic!("{path:?} is not an item with keys"),
        }
    }

    /// A document with text (and a Block, if asked), with `keys` fed.
    fn fed(boxes: bool, block: bool, keys: &[Input]) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(boxes);
        for ch in "some text".chars() {
            wp.input(Input::Char(ch));
        }
        if block {
            wp.input(Input::Func(Func::Block));
            for _ in 0..4 {
                wp.input(Input::Func(Func::Left));
            }
        }
        // (as the menu bar feeds them)
        feed(&mut wp, keys);
        wp
    }

    /// Forum #58: Edit, Append, To File did nothing to be seen.  In 6.2 it
    /// appends the block or, with none, the whole document, and To
    /// Clipboard is there too; both interfaces say that it was done.
    #[test]
    fn edit_append_writes_the_file_and_says_so() {
        let dir = std::env::temp_dir().join(format!("bsw51-append-menu-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |n: &str| {
            let d = crate::fileio::load(&dir.join(n)).unwrap();
            d.plain_text(0, d.len())
        };
        let pick = |wp: &mut Wp, letters: &str| {
            open(wp, Some(1));
            for ch in letters.chars() {
                wp.input(Input::Char(ch));
            }
        };
        let name = |wp: &mut Wp, n: &str| {
            for ch in dir.join(n).display().to_string().chars() {
                wp.input(Input::Char(ch));
            }
            wp.input(Input::Func(Func::Enter));
        };
        for (boxes, block, want) in [(true, true, "text"), (true, false, "some text"), (false, true, "text")] {
            let file = format!("a{}{}.txt", u8::from(boxes), u8::from(block));
            let _ = std::fs::remove_file(dir.join(&file));
            let mut wp = fed(boxes, block, &[]);
            pick(&mut wp, "af");
            let s = screen(&wp);
            assert!(s.to_lowercase().contains("append to"), "{boxes} {block}\n{s}");
            name(&mut wp, &file);
            assert_eq!(read(&file), want, "{boxes} {block}");
            let s = screen(&wp);
            assert!(s.contains("Appended to") && !wp.has_screens(), "{boxes} {block}\n{s}");
            assert!(wp.ed_ref().block_anchor.is_none());
            // the same once more: added to the end
            if boxes && !block {
                pick(&mut wp, "af");
                name(&mut wp, &file);
                assert_eq!(read(&file), "some textsome text");
            }
        }
        // 6.2, To Clipboard: the block, or the whole document
        for block in [true, false] {
            let mut wp = fed(true, block, &[]);
            wp.block_buffer = None;
            pick(&mut wp, "ac");
            assert_eq!(crate::ui::els_to_prompt(&wp.block_buffer.clone().unwrap_or_default()), if block { "text" } else { "some text" });
            assert!(screen(&wp).contains("appended to the clipboard"), "{}", screen(&wp));
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn items_reach_their_targets_in_both_interfaces() {
        // (the bar of 6.2?, the path, what the screen or the document then shows)
        let cases: &[(bool, &[&str], &str)] = &[
            (false, &["File", "Summary"], "Document Summary"),
            (false, &["File", "Setup", "Location of Files"], "Setup: Location of Files"),
            (false, &["Layout", "Other"], "Format: Other"),
            (false, &["Layout", "Endnote", "Create"], "Endnote"),
            (false, &["Layout", "Endnote", "Placement"], "Restart endnote numbering?"),
            (false, &["Layout", "Math", "Define"], "Math Definition"),
            (false, &["Mark", "Define"], "Mark Text: Define"),
            (false, &["Mark", "Generate"], "Mark Text: Generate"),
            (false, &["Mark", "Track Changes"], "Track On/Off"),
            (false, &["Tools", "Outline", "On"], "[Outline On]"),
            (false, &["Tools", "Line Draw"], "5 Erase"),
            (false, &["Graphics", "Figure", "Create"], "Definition: Figure"),
            (false, &["Graphics", "Equation", "Create"], "Definition: Equation"),
            (false, &["Graphics", "Line", "Create Horizontal"], "Horizontal"),
            (false, &["Graphics", "Borders", "Page"], "Page Border"),
            (true, &["File", "Summary"], "Document Summary"),
            (true, &["File", "Save As"], "Save Document"),
            (true, &["File", "Master Document", "Subdocument"], "Include Subdocument"),
            (true, &["File", "Compare Documents", "Add Markings"], "Document on Disk"),
            (true, &["File", "Compare Documents", "Remove Markings"], "Delete redline markings"),
            (true, &["File", "Compare Documents", "Compare with Disk Document"], "Document on Disk"),
            (true, &["File", "Setup", "Location of Files"], "3. Writing Tools"),
            (true, &["File", "Setup", "Environment"], "3. Units of Measure"),
            (true, &["File", "Print"], "═ Print ═"),
            (true, &["Edit", "Bookmark"], "3.→Create..."),
            (true, &["Layout", "Character"], "Character Format"),
            (true, &["Layout", "Page"], "Page Format"),
            (true, &["Layout", "Document"], "Document Format"),
            (true, &["Layout", "Other"], "Other Format"),
            (true, &["Layout", "Margins"], "Margin Format"),
            (true, &["Layout", "Header/Footer/Watermark"], "Header/Footer/Watermark"),
            (true, &["Layout", "Columns"], "Text Columns"),
            (true, &["Layout", "Footnote", "Create"], "Footnote"),
            (true, &["Layout", "Endnote", "Create"], "Endnote"),
            (true, &["Layout", "Endnote", "Placement"], "Restart endnote numbering?"),
            (true, &["Layout", "Comment", "Create"], "Comment"),
            (true, &["Tools", "Outline", "Begin New Outline"], "═ Outline Style List ═"),
            (true, &["Tools", "Date", "Code"], "[Date:"),
            (true, &["Tools", "Merge", "Run"], "Run Merge"),
            (true, &["Tools", "Index", "Mark"], "Index heading"),
            (true, &["Tools", "Index", "Define"], "Concordance File"),
            (true, &["Tools", "Table of Contents", "Define"], "Table of Contents Definition"),
            (true, &["Tools", "Cross-Reference", "Reference"], "Tie Reference to"),
            (true, &["Tools", "Table of Authorities", "Short Form"], "Short Form"),
            (true, &["Tools", "Generate"], "Continue?"),
            (true, &["Tools", "Hypertext"], "1. Create Link..."),
            (true, &["File", "Compare Documents", "Track Changes"], "Track On/Off"),
            (true, &["Tools", "Math", "Define"], "Math Definition"),
            (true, &["Tools", "Spreadsheet"], "1. Import"),
            (true, &["Tools", "Hypertext"], "1. Create Link..."),
            (true, &["Graphics", "Graphics Boxes", "Create"], "═ Create Graphics Box ═"),
            (true, &["Graphics", "Graphics Boxes", "Edit"], "═ Which Box to Edit ═"),
            (true, &["Graphics", "Graphics Boxes", "Numbering"], "═ Counters ═"),
            (true, &["Graphics", "Graphics Boxes", "Styles"], "═ Graphics Box Styles ═"),
            (true, &["Graphics", "Graphics Boxes", "Options", "Figure Box"], "═ Figure Box Options ═"),
            (true, &["Graphics", "Graphics Boxes", "Options", "Equation Box"], "═ Equation Box Options ═"),
            (true, &["Graphics", "Graphics Lines", "Create"], "═ Create Graphics Line ═"),
            (true, &["Graphics", "Borders", "Paragraph"], "Paragraph Border"),
            (true, &["Graphics", "Borders", "Page"], "Page Border"),
            (true, &["Graphics", "Line Draw"], "5 Erase"),
            // the screens with the arrangement of 6.2, and their 5.1 form
            (true, &["File", "File Manager"], "Specify File Manager List"),
            (true, &["File", "Setup", "Keyboard Layout"], "1.→Select"),
            (false, &["File", "List Files"], "Dir "),
            (false, &["File", "Setup", "Keyboard Layout"], "Setup: Keyboard Layout"),
            (false, &["Tools", "Spell"], "Check: 1 Word; 2 Page; 3 Document;"),
            (true, &["Layout", "Styles"], "═ Style List ═"),
            (true, &["Layout", "Tab Set"], "═ Tab Set ═"),
            (true, &["Tools", "Sort"], "═ Sort (Source and Destination) ═"),
            (true, &["Help", "Contents"], "Name Search   Contents   Look   Previous"),
            (false, &["Layout", "Styles"], "1 On; 2 Off; 3 Create;"),
            (false, &["Tools", "Sort"], "Input file to sort:"),
            (false, &["Help", "Help"], "Press any letter"),
        ];
        for &(boxes, path, want) in cases {
            crate::dlg::set(boxes);
            let b = bar();
            let top = b.iter().find(|(l, _)| l.replace('~', "") == path[0]).unwrap_or_else(|| panic!("no menu {}", path[0])).1;
            let wp = fed(boxes, false, keys_of(top, &path[1..]));
            let (s, d) = (screen(&wp), crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
            let m = wp.message.clone().unwrap_or_default();
            assert!(s.contains(want) || d.contains(want) || m.contains(want), "{path:?} ({boxes}): no \"{want}\" in {d}\n{m}\n{s}");
        }
        // Layout, Justification, Center and View, Zoom leave the menus when done
        crate::dlg::set(true);
        let wp = fed(true, false, keys_of(LAYOUT62, &["Justification", "Center"]));
        assert!(!wp.has_screens() && crate::ui::els_to_prompt(&wp.ed_ref().doc.els).contains("[Just:Center]"));
        let wp = fed(true, false, keys_of(VIEW62, &["Zoom", "Classic 80 Columns"]));
        assert!(!wp.has_screens() && wp.settings.screen_mode == "classic");
        let wp = fed(true, false, keys_of(VIEW62, &["Zoom", "Automatic (large letters)"]));
        assert!(!wp.has_screens() && wp.settings.screen_mode == "fit");
        // the Font menu of 6.2 switches the attribute itself
        let Act::Call(bold) = FONT62.iter().find(|m| m.label == "~Bold").unwrap().act else { panic!() };
        let mut wp = fed(true, false, &[]);
        bold(&mut wp);
        assert!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els).contains("[BOLD]"));
        crate::dlg::set(false);
    }

    /// The Table menu of 6.2 feeds the keys of Table Edit as 6.2 numbers them.
    #[test]
    fn table_menu_of_6_2_reaches_table_edit() {
        let cases: &[(&str, &str)] = &[
            ("Insert", "1. (•) Columns"),
            ("Delete", "1. (■) Columns"),
            ("Cell Format", "9. [ ] Ignore When Calculating"),
            ("Column Format", "8. Width"),
            ("Row Format", "7. [ ] Header Row"),
            ("Table Format", "P. Position"),
            ("Lines/Fill", "Table Lines"),
            ("Copy Cell", "1. (■) To Cell"),
            ("AutoFill", "Block the cells first"),
            ("Size Column to Fit", "1 Cell  2 Column  3 Row"),
            ("Formula", "Table Formula"),
            ("Names", "4. Table"),
            ("Split Cell(s)", "3. How Many?"),
            ("Join Cells", "Block the cells first"),
        ];
        for &(item, want) in cases {
            // a table, the cursor in its first cell
            // (the box Create Table: Enter on OK, then F7 out of Table Edit)
            let mut wp = fed(true, false, &[f(F::Enter), f(F::ColumnsTable), c('2'), c('1'), c('3'), f(F::Enter), c('3'), f(F::Enter), f(F::Enter), f(F::Exit)]);
            for k in keys_of(TABLE62, &[item]) {
                wp.input(k.clone());
            }
            let (s, m) = (screen(&wp), wp.message.clone().unwrap_or_default());
            assert!(s.contains(want) || m.contains(want), "{item}: no \"{want}\" in {m}\n{s}");
        }
        // Calculate, Current Table: Table Edit, the table calculated
        let mut wp = fed(true, false, &[f(F::Enter), f(F::ColumnsTable), c('2'), c('1'), c('3'), f(F::Enter), c('3'), f(F::Enter), f(F::Enter), f(F::Exit)]);
        for k in keys_of(TABLE62, &["Calculate", "Current Table"]) {
            wp.input(k.clone());
        }
        assert!(screen(&wp).contains("1 Cell  2 Column  3 Row"), "{}", screen(&wp));
        crate::dlg::set(false);
    }

    const QUIET: [&str; 5] = ["Password > Remove", "Edit > Paste", "Convert Case > To Lower", "Math > Calculate", "Font > Normal"];

    /// On 80x25 every pull-down and every submenu of both bars is drawn
    /// whole, between the bar and the bottom line, whichever item is chosen.
    #[test]
    fn every_menu_fits_25_lines() {
        fn check(wp: &Wp, mb: &mut MenuBar, bad: &mut Vec<String>) {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            mb.draw(wp, &mut g);
            let row = |r: usize| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>();
            for (lvl, geo) in mb.geometry(wp, 80, 25).into_iter().enumerate() {
                let items = mb.items(lvl);
                let r0 = geo.y + usize::from(geo.top);
                let name = format!("{} {:?} level {lvl}", bar()[mb.top].0, mb.path);
                if geo.vis != items.len() || geo.off != 0 || r0 + geo.vis > 23 || geo.x + geo.w + 2 > 80 {
                    bad.push(format!("{name}: does not fit"));
                    continue;
                }
                // (a deeper level may cover part of this one: only the deepest is read)
                if lvl + 1 == mb.path.len() {
                    for (k, m) in items.iter().enumerate() {
                        let plain: String = m.label.chars().filter(|&c| c != '~').collect();
                        if !row(r0 + k).contains(&plain) {
                            bad.push(format!("{name}: {plain} not drawn"));
                        }
                    }
                    if !row(r0 + geo.vis).contains('└') {
                        bad.push(format!("{name}: no bottom line"));
                    }
                }
            }
            let lvl = mb.path.len() - 1;
            if let Act::Sub(s) = mb.items(lvl)[mb.path[lvl]].act {
                for j in 0..s.len() {
                    mb.path.push(j);
                    check(wp, mb, bad);
                    mb.path.pop();
                }
            }
        }
        let wp = Wp::new(80, 25);
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut bad = Vec::new();
            for top in 0..bar().len() {
                for k in 0..bar()[top].1.len() {
                    check(&wp, &mut MenuBar { top, path: vec![k] }, &mut bad);
                }
            }
            assert!(bad.is_empty(), "boxes {boxes}: {bad:#?}");
        }
        // the File menu of 6.x is on the screen when it opens
        let mut wp = Wp::new(80, 25);
        wp.input(Input::Func(Func::MenuBar));
        wp.input(Input::Char('f'));
        let s = screen(&wp);
        assert!(s.contains("│ New") && s.contains("Exit All Docs") && s.lines().nth(1).unwrap().starts_with("│ New"), "{s}");
        crate::dlg::set(false);
    }

    /// A screen with fewer lines than a menu has items shows the part with
    /// the chosen item, and marks that more follows.
    #[test]
    fn a_menu_taller_than_the_screen_scrolls() {
        crate::dlg::set(true);
        let wp = Wp::new(80, 14);
        let n = FILE62.len();
        for sel in [0, n - 1] {
            let mb = MenuBar { top: 0, path: vec![sel] };
            let mut g = Grid::new(80, 14, wp.theme.normal);
            mb.draw(&wp, &mut g);
            let s: String = (0..14).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>() + "\n").collect();
            let plain: String = FILE62[sel].label.chars().filter(|&c| c != '~').collect();
            assert!(s.contains(&plain), "{s}");
            assert_eq!(s.contains('\u{25BC}'), sel == 0, "{s}");
            assert_eq!(s.contains('\u{25B2}'), sel != 0, "{s}");
            assert!(s.lines().nth(12).unwrap().starts_with('└'), "{s}");
        }
        crate::dlg::set(false);
    }

    /// Every item that walks through a menu (two keys or more) ends in a
    /// menu, a prompt, a changed document or a message: never nowhere.
    #[test]
    fn no_item_of_either_bar_leads_nowhere() {
        fn walk(boxes: bool, items: &'static [Mi], path: &str, nowhere: &mut Vec<String>) {
            for m in items {
                let name = format!("{path} > {}", m.label.replace('~', ""));
                match &m.act {
                    Act::Sub(s) => walk(boxes, s, &name, nowhere),
                    // (the table items need a table: table_menu_of_6_2_reaches_table_edit)
                    Act::Keys(k) if k.len() >= 2 && k.last() != Some(&Input::Func(Func::Exit)) && m.when != When::Table => {
                        let block = m.when == When::Block;
                        let before = crate::ui::els_to_prompt(&fed(boxes, block, &[]).ed_ref().doc.els);
                        let wp = fed(boxes, block, k);
                        let after = crate::ui::els_to_prompt(&wp.ed_ref().doc.els);
                        if !(wp.has_screens() || after != before || wp.message.is_some() || wp.move_pending.is_some()) {
                            nowhere.push(name);
                        }
                    }
                    _ => {}
                }
            }
        }
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            let mut nowhere = Vec::new();
            for (label, items) in bar() {
                walk(boxes, items, &label.replace('~', ""), &mut nowhere);
            }
            // (with nothing to do, these say nothing: no password, nothing to paste…)
            nowhere.retain(|n| !QUIET.iter().any(|q| n.ends_with(q)));
            assert!(nowhere.is_empty(), "nothing happened ({boxes}): {nowhere:#?}");
        }
        crate::dlg::set(false);
    }

    /// What an item reaches: the title of the box that is new on the
    /// screen, else what is new in the document, the message, or the
    /// first line of the screen that changed.
    fn reach_of(boxes: bool, when: When, k: &[Input]) -> String {
        // (a table item: a table first, the cursor in its first cell)
        const TABLE: &[Input] = &[f(F::Enter), f(F::ColumnsTable), c('2'), c('1'), c('3'), f(F::Enter), c('3'), f(F::Enter), f(F::Exit)];
        // (6.x: the box Create Table, Enter on OK)
        const TABLE62: &[Input] = &[f(F::Enter), f(F::ColumnsTable), c('2'), c('1'), c('3'), f(F::Enter), c('3'), f(F::Enter), f(F::Enter), f(F::Exit)];
        let block = when == When::Block;
        let pre: &[Input] = if when != When::Table { &[] } else if boxes { TABLE62 } else { TABLE };
        // (an item for a recording: a macro being recorded, into a file of the temp directory)
        let recording = |mut wp: Wp| {
            if when == When::Recording {
                wp.recording = Some((std::env::temp_dir().join("bsw51_reach").to_string_lossy().into_owned(), String::new(), Vec::new()));
            }
            wp
        };
        let b = recording(fed(boxes, block, pre));
        let (bs, bd) = (screen(&b), crate::ui::els_to_prompt(&b.ed_ref().doc.els));
        let mut wp = recording(fed(boxes, block, pre));
        // (as the menu bar feeds them)
        feed(&mut wp, k);
        let (s, d) = (screen(&wp), crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
        let titles: Vec<String> = s.lines().filter_map(|l| l.find("═ ").and_then(|p| l[p + "═ ".len()..].split(" ═").next().map(|t| t.to_string()))).filter(|t| !t.is_empty() && !bs.contains(&format!("═ {t} ═"))).collect();
        if let Some(t) = titles.last() {
            return format!("═ {t} ═");
        }
        if d != bd {
            let p = d.chars().zip(bd.chars()).take_while(|(a, b)| a == b).count();
            let new: String = d.chars().skip(p).take(d.chars().count().saturating_sub(bd.chars().count()).clamp(1, 24)).collect();
            return new;
        }
        if let Some(m) = &wp.message {
            return m.chars().take(40).collect();
        }
        s.lines().zip(bs.lines()).find(|(a, b)| a != b).map(|(a, _)| a.trim().chars().take(40).collect()).unwrap_or_default()
    }

    /// Every item of both bars that feeds keys, and what it reaches from a
    /// document with text (a Block or a table where the item needs one):
    /// see `reach_of`.  Empty: nothing lasting to see (the item is in the
    /// test that no item leads nowhere, or it only moves or redraws).
    const REACH: &[(bool, &str, &str)] = &[
        (false, "File > Retrieve", "Document to be retrieved:"),
        (false, "File > Save", "Document to be saved:"),
        (false, "File > Text In > DOS Text (CR/LF to HRt)", "Document to be retrieved:"),
        (false, "File > Text In > DOS Text (CR/LF to SRt)", "Document to be retrieved:"),
        (false, "File > Text In > Spreadsheet", "Spreadsheet: 1 Import; 2 Create Link; 3"),
        (false, "File > Text Out > DOS Text", "Document to be saved (DOS Text):"),
        (false, "File > Text Out > Word (.docx)", "Document to be saved:"),
        (false, "File > Text Out > PDF", "Document to be saved:"),
        (false, "File > Text Out > Generic (plain text)", "Document to be saved:"),
        (false, "File > Password > Add/Change", "Enter Password:"),
        (false, "File > Password > Remove", ""),
        (false, "File > Revisions", "Documents that were never saved"),
        (false, "File > List Files", "Dir"),
        (false, "File > Summary", "Document Summary"),
        (false, "File > Print", "Print"),
        (false, "File > Setup > Mouse", "Setup: Mouse"),
        (false, "File > Setup > Display", "Setup: Display"),
        (false, "File > Setup > Environment", "Setup: Environment"),
        (false, "File > Setup > Initial Settings", "Setup: Initial Settings"),
        (false, "File > Setup > Keyboard Layout", "Setup: Keyboard Layout"),
        (false, "File > Setup > Location of Files", "Setup: Location of Files"),
        (false, "File > Go to Shell", "1 Go to Shell; Clipboard: 2 Save; 3 Appe"),
        (false, "File > Exit", "Save document? Yes (No)"),
        (false, "Edit > Move (Cut)", ""),
        (false, "Edit > Copy", "Move cursor; press Enter to retrieve."),
        (false, "Edit > Append > To File", "Append to:"),
        (false, "Edit > Delete", ""),
        (false, "Edit > Undelete", ""),
        (false, "Edit > Undo", ""),
        (false, "Edit > Block", "Block on"),
        (false, "Edit > Select > Sentence", "1 Move; 2 Copy; 3 Delete; 4 Append; 5 Ap"),
        (false, "Edit > Select > Paragraph", "1 Move; 2 Copy; 3 Delete; 4 Append; 5 Ap"),
        (false, "Edit > Select > Page", "1 Move; 2 Copy; 3 Delete; 4 Append; 5 Ap"),
        (false, "Edit > Comment > Create", ""),
        (false, "Edit > Comment > Edit", "* Not found *"),
        (false, "Edit > Comment > Convert to Text", "* Not found *"),
        (false, "Edit > Convert Case > To Upper", ""),
        (false, "Edit > Convert Case > To Lower", ""),
        (false, "Edit > Switch Document", ""),
        (false, "Edit > Window", "Number of lines in this window: 24"),
        (false, "Edit > Reveal Codes", ""),
        (false, "Search > Forward", "-> Srch:                         (Shift-"),
        (false, "Search > Backward", "<- Srch:                         (Shift-"),
        (false, "Search > Replace", "w/Confirm? No (Yes)"),
        (false, "Search > Extended > Forward", "-> Extended srch:                (Shift-"),
        (false, "Search > Extended > Backward", "<- Extended srch:                (Shift-"),
        (false, "Search > Extended > Replace", "w/Confirm? No (Yes)"),
        (false, "Search > Go to", "Go to"),
        (false, "Layout > Line", "Format: Line"),
        (false, "Layout > Page", "Format: Page"),
        (false, "Layout > Document", "Format: Document"),
        (false, "Layout > Other", "Format: Other"),
        (false, "Layout > Columns > On", "ERROR: No text columns defined"),
        (false, "Layout > Columns > Off", "[Col Off]"),
        (false, "Layout > Columns > Define", "Text Column Definition"),
        (false, "Layout > Tables > Create", "Number of Columns: 3"),
        (false, "Layout > Tables > Edit", "ERROR: Not in a table"),
        (false, "Layout > Math > On", "[Math On]"),
        (false, "Layout > Math > Off", "[Math Off]"),
        (false, "Layout > Math > Define", "Math Definition           Use arrow keys"),
        (false, "Layout > Math > Calculate", ""),
        (false, "Layout > Footnote > Create", ""),
        (false, "Layout > Footnote > Edit", "Footnote number? 1"),
        (false, "Layout > Footnote > New Number", "Footnote number?"),
        (false, "Layout > Footnote > Options", "Footnote Options"),
        (false, "Layout > Endnote > Create", ""),
        (false, "Layout > Endnote > Edit", "Endnote number? 1"),
        (false, "Layout > Endnote > New Number", "Endnote number?"),
        (false, "Layout > Endnote > Options", "Endnote Options"),
        (false, "Layout > Endnote > Placement", "Restart endnote numbering? Yes (No)"),
        (false, "Layout > Justify > Left", "[Just:Left]"),
        (false, "Layout > Justify > Center", "[Just:Center]"),
        (false, "Layout > Justify > Right", "[Just:Right]"),
        (false, "Layout > Justify > Full", "[Just:Full]"),
        (false, "Layout > Align > Indent ->", "[→Indent]"),
        (false, "Layout > Align > Indent -><-", "[→Indent←]"),
        (false, "Layout > Align > Margin Rel <-", "[←Mar Rel]"),
        (false, "Layout > Align > Center", "[Center]"),
        (false, "Layout > Align > Flush Right", "[Flsh Rgt]"),
        (false, "Layout > Align > Tab Align", "[Dec Tab]"),
        (false, "Layout > Align > Hard Page", "[HPg]"),
        (false, "Layout > Styles", "Styles                        L List fro"),
        (false, "Mark > Index", "Index heading: text"),
        (false, "Mark > Table of Contents", "ToC Level:"),
        (false, "Mark > List", "List Number:"),
        (false, "Mark > Cross-Reference > Reference", "Tie Reference to:"),
        (false, "Mark > Cross-Reference > Target", "Target Name:"),
        (false, "Mark > Cross-Reference > Both", "Tie Reference to:"),
        (false, "Mark > Table of Authorities > Mark Short", "Short Form:"),
        (false, "Mark > Table of Authorities > Mark Full", "ToA Section Number (Press Enter for Shor"),
        (false, "Mark > Table of Authorities > Edit Full", "* Not found *"),
        (false, "Mark > Define", "Mark Text: Define"),
        (false, "Mark > Generate", "Mark Text: Generate"),
        (false, "Mark > Master Documents > Expand", "0 subdocument(s) expanded"),
        (false, "Mark > Master Documents > Condense", "Save Subdocs? Yes (No)"),
        (false, "Mark > Subdocument", "Subdoc Filename:"),
        (false, "Mark > Track Changes", "Track (off, 0 changes): 1 Track On/Off;"),
        (false, "Mark > Document Compare > Compare with Disk Document", "Other Document:"),
        (false, "Mark > Document Compare > Accept All Changes", "Accept all changes? No (Yes)"),
        (false, "Mark > Document Compare > Reject All Changes", "Reject all changes? No (Yes)"),
        (false, "Tools > Spell", "Language: English US  (7 Change Language"),
        (false, "Tools > Thesaurus", ""),
        (false, "Tools > Macro > Define", "Define macro:"),
        (false, "Tools > Macro > Execute", "Macro:"),
        (false, "Tools > Date Text", ""),
        (false, "Tools > Date Code", "[Date:3 1, 4]"),
        (false, "Tools > Date Format", "Date Format"),
        (false, "Tools > Outline > On", "[Outline On]"),
        (false, "Tools > Outline > Off", "[Outline Off]"),
        (false, "Tools > Outline > Move Family", "ERROR: No paragraph number found"),
        (false, "Tools > Outline > Copy Family", "ERROR: No paragraph number found"),
        (false, "Tools > Outline > Delete Family", "ERROR: No paragraph number found"),
        (false, "Tools > Paragraph Number", "Paragraph Level (Press Enter for Automat"),
        (false, "Tools > Define", "Paragraph Number Definition"),
        (false, "Tools > Merge Codes > Field", "Field:"),
        (false, "Tools > Merge Codes > End Record", "[Mrg:END RECORD][HPg]"),
        (false, "Tools > Merge Codes > Input", "Message:"),
        (false, "Tools > Merge Codes > Page Off", "[Mrg:PAGE OFF]"),
        (false, "Tools > Merge Codes > Next Record", "[Mrg:NEXT RECORD]"),
        (false, "Tools > Merge Codes > More", "╔═"),
        (false, "Tools > Merge", "Primary file:"),
        (false, "Tools > Sort", "Input file to sort: (Screen)"),
        (false, "Tools > Line Draw", "1 │; 2 ║; 3 *; 4 Change; 5 Erase; 6 Move"),
        (false, "Font > Base Font", "Base Font"),
        (false, "Font > Normal", ""),
        (false, "Font > Appearance > Bold", "[BOLD][bold]"),
        (false, "Font > Appearance > Underline", "[UND][und]"),
        (false, "Font > Appearance > Double Underline", "[DBL UND][dbl und]"),
        (false, "Font > Appearance > Italics", "[ITALC][italc]"),
        (false, "Font > Appearance > Outline", "[OUTLN][outln]"),
        (false, "Font > Appearance > Shadow", "[SHADW][shadw]"),
        (false, "Font > Appearance > Small Cap", "[SM CAP][sm cap]"),
        (false, "Font > Appearance > Redline", "[REDLN][redln]"),
        (false, "Font > Appearance > Strikeout", "[STKOUT][stkout]"),
        (false, "Font > Superscript", "[SUPRSCPT][suprscpt]"),
        (false, "Font > Subscript", "[SUBSCPT][subscpt]"),
        (false, "Font > Fine", "[FINE][fine]"),
        (false, "Font > Small", "[SMALL][small]"),
        (false, "Font > Large", "[LARGE][large]"),
        (false, "Font > Very Large", "[VRY LARGE][vry large]"),
        (false, "Font > Extra Large", "[EXT LARGE][ext large]"),
        (false, "Font > Print Color", "Print Color"),
        (false, "Font > Characters", "Key ="),
        (false, "Graphics > Figure > Create", "Definition: Figure"),
        (false, "Graphics > Figure > Edit", "Figure number? 1"),
        (false, "Graphics > Figure > New Number", "Figure number? 1"),
        (false, "Graphics > Figure > Options", "Options: Figure"),
        (false, "Graphics > Table Box > Create", "Definition: Table Box"),
        (false, "Graphics > Table Box > Edit", "Table Box number? 1"),
        (false, "Graphics > Table Box > New Number", "Table Box number? 1"),
        (false, "Graphics > Table Box > Options", "Options: Table Box"),
        (false, "Graphics > Text Box > Create", "Definition: Text Box"),
        (false, "Graphics > Text Box > Edit", "Text Box number? 1"),
        (false, "Graphics > Text Box > New Number", "Text Box number? 1"),
        (false, "Graphics > Text Box > Options", "Options: Text Box"),
        (false, "Graphics > User Box > Create", "Definition: User Box"),
        (false, "Graphics > User Box > Edit", "User Box number? 1"),
        (false, "Graphics > User Box > New Number", "User Box number? 1"),
        (false, "Graphics > User Box > Options", "Options: User Box"),
        (false, "Graphics > Equation > Create", "Definition: Equation"),
        (false, "Graphics > Equation > Edit", "Equation number? 1"),
        (false, "Graphics > Equation > New Number", "Equation number? 1"),
        (false, "Graphics > Equation > Options", "Options: Equation"),
        (false, "Graphics > Line > Create Horizontal", "Graphics: Horizontal Line"),
        (false, "Graphics > Line > Create Vertical", "Graphics: Vertical Line"),
        (false, "Graphics > Line > Edit Horizontal", "ERROR: Horizontal line not found"),
        (false, "Graphics > Line > Edit Vertical", "ERROR: Vertical line not found"),
        (false, "Graphics > Borders > Paragraph", "Paragraph Border"),
        (false, "Graphics > Borders > Page", "Page Border"),
        (false, "Help > Help", "Help"),
        (true, "File > Open", "═ Open Document ═"),
        (true, "File > Retrieve", "═ Open Document ═"),
        (true, "File > Close", "═ Document 1 ═"),
        (true, "File > Save", "═ Save Document 1 ═"),
        (true, "File > Save As", "═ Save Document 1 ═"),
        (true, "File > File Manager", "═ Specify File Manager List ═"),
        (true, "File > Master Document > Expand", "0 subdocument(s) expanded"),
        (true, "File > Master Document > Condense", "╔═"),
        (true, "File > Master Document > Subdocument", "═ Include Subdocument ═"),
        (true, "File > Compare Documents > Add Markings", "═ Compare Documents ═"),
        (true, "File > Compare Documents > Remove Markings", "╔═"),
        (true, "File > Compare Documents > Compare with Disk Document", "═ Compare Documents ═"),
        (true, "File > Compare Documents > Accept All Changes", "╔═"),
        (true, "File > Compare Documents > Reject All Changes", "╔═"),
        (true, "File > Compare Documents > Revisions", "Documents that were never saved"),
        (true, "File > Summary", "═ Document Summary ═"),
        (true, "File > Setup > Mouse", "═ Mouse ═"),
        (true, "File > Setup > Display", "═ Display ═"),
        (true, "File > Setup > Environment", "═ Environment ═"),
        (true, "File > Setup > Keyboard Layout", "═ Keyboard Layout ═"),
        (true, "File > Setup > Location of Files", "═ Location of Files ═"),
        (true, "File > Setup > Color Printing Palette", "═ Color Printing Palette ═"),
        (true, "File > Setup > Initial Settings", "═ Initial Settings ═"),
        (true, "File > Setup > Work Like", "═ Setup: Work Like ═"),
        (true, "File > Print", "═ Print ═"),
        (true, "File > Print Preview", "File  View  Pages"),
        (true, "File > Go to Shell", "═ Shell ═"),
        (true, "File > Exit", "═ Document 1 ═"),
        (true, "Edit > Undo", ""),
        (true, "Edit > Undelete", ""),
        (true, "Edit > Repeat", "Repeat Value = 8"),
        (true, "Edit > Cut and Paste", ""),
        (true, "Edit > Copy and Paste", "Move cursor; press Enter to retrieve.   "),
        (true, "Edit > Block", "Block on"),
        (true, "Edit > Convert Case > To Upper", ""),
        (true, "Edit > Convert Case > To Lower", ""),
        (true, "Edit > Search", "═ Search ═"),
        (true, "Edit > Replace", "═ Search and Replace ═"),
        (true, "Edit > Bookmark", "═ Bookmark ═"),
        (true, "Edit > Go to", "Go to"),
        (true, "View > Reveal Codes", ""),
        (true, "View > Print Preview", "File  View  Pages"),
        (true, "View > Zoom > Automatic (large letters)", ""),
        (true, "View > Zoom > Whole Page Width", ""),
        (true, "View > Zoom > Classic 80 Columns", ""),
        (true, "View > Zoom > Larger Text", ""),
        (true, "View > Zoom > Smaller Text", ""),
        (true, "View > Zoom > Smallest Text", ""),
        (true, "Layout > Character", "═ Character Format ═"),
        (true, "Layout > Line", "═ Line Format ═"),
        (true, "Layout > Page", "═ Page Format ═"),
        (true, "Layout > Document", "═ Document Format ═"),
        (true, "Layout > Columns", "═ Text Columns ═"),
        (true, "Layout > Make It Fit", "═ Make It Fit ═"),
        (true, "Layout > Other", "═ Other Format ═"),
        (true, "Layout > Margins", "═ Margin Format ═"),
        (true, "Layout > Justification > Left", "[Just:Left]"),
        (true, "Layout > Justification > Center", "[Just:Center]"),
        (true, "Layout > Justification > Right", "[Just:Right]"),
        (true, "Layout > Justification > Full", "[Just:Full]"),
        (true, "Layout > Justification > Full, All Lines", "[Just:Full, All Lines]"),
        (true, "Layout > Tab Set", "═ Tab Set ═"),
        (true, "Layout > Envelope", "═ Envelope ═"),
        (true, "Layout > Alignment > Indent ->", "[→Indent]"),
        (true, "Layout > Alignment > Indent -><-", "[→Indent←]"),
        (true, "Layout > Alignment > Margin Rel <-", "[←Mar Rel]"),
        (true, "Layout > Alignment > Center", "[Center]"),
        (true, "Layout > Alignment > Flush Right", "[Flsh Rgt]"),
        (true, "Layout > Alignment > Tab Align", "[Dec Tab]"),
        (true, "Layout > Alignment > Hard Page", "[HPg]"),
        (true, "Layout > Header/Footer/Watermark", "═ Header/Footer/Watermark ═"),
        (true, "Layout > Footnote > Create", ""),
        (true, "Layout > Footnote > Edit", "═ Footnote number? ═"),
        (true, "Layout > Footnote > New Number", "═ Footnote number? ═"),
        (true, "Layout > Footnote > Options", "═ Footnote Options ═"),
        (true, "Layout > Endnote > Create", ""),
        (true, "Layout > Endnote > Edit", "═ Endnote number? ═"),
        (true, "Layout > Endnote > New Number", "═ Endnote number? ═"),
        (true, "Layout > Endnote > Options", "═ Endnote Options ═"),
        (true, "Layout > Endnote > Placement", "╔═"),
        (true, "Layout > Comment > Create", ""),
        (true, "Layout > Comment > Edit", "* Not found *"),
        (true, "Layout > Comment > Convert to Text", "* Not found *"),
        (true, "Layout > Styles", "═ Style List ═"),
        (true, "Tools > Writing Tools", "═ Writing Tools ═"),
        (true, "Tools > Macro > Play", "═ Play Macro ═"),
        (true, "Tools > Macro > Record", "═ Record Macro ═"),
        (true, "Tools > Macro > Control", "Variable:"),
        // (the status line: the font of a document without a name, as 6.2)
        (true, "Tools > Macro > Stop", "Courier"),
        (true, "Tools > Macro > Edit", "═ Edit Macro ═"),
        (true, "Tools > Outline > Outline Options", "═ Outline ═"),
        (true, "Tools > Outline > Begin New Outline", "═ Outline Style List ═"),
        (true, "Tools > Outline > Outline Style", "═ Outline Style List ═"),
        (true, "Tools > Merge > Run", "═ Run Merge ═"),
        (true, "Tools > Merge > Define", "═ Merge Codes ═"),
        (true, "Tools > Index > Mark", "═ Index heading ═"),
        (true, "Tools > Index > Define", "═ Concordance File ═"),
        (true, "Tools > Table of Contents > Mark", "═ ToC Level ═"),
        (true, "Tools > Table of Contents > Define", "Table of Contents Definition"),
        (true, "Tools > List > Mark", "═ List Number ═"),
        (true, "Tools > List > Define", "═ List Number (1-10) ═"),
        (true, "Tools > Cross-Reference > Reference", "═ Tie Reference to ═"),
        (true, "Tools > Cross-Reference > Target", "═ Target Name ═"),
        (true, "Tools > Cross-Reference > Both", "═ Tie Reference to ═"),
        (true, "Tools > Table of Authorities > Mark Short", "═ ToA Section Number (Press Enter for Short Form only) ═"),
        (true, "Tools > Table of Authorities > Mark Full", "═ ToA Section Number (Press Enter for Short Form only) ═"),
        (true, "Tools > Table of Authorities > Short Form", "═ Short Form ═"),
        (true, "Tools > Table of Authorities > Define", "═ Section Number (1-16) ═"),
        (true, "Tools > Generate", "╔═"),
        (true, "File > Compare Documents > Track Changes", "═ Track (off, 0 changes) ═"),
        (true, "Tools > Sort", "═ Sort (Source and Destination) ═"),
        (true, "Tools > Date > Text", ""),
        (true, "Tools > Date > Code", "[Date:3 1, 4]"),
        (true, "Tools > Math > On", "[Math On]"),
        (true, "Tools > Math > Off", "[Math Off]"),
        (true, "Tools > Math > Define", "Math Definition           Use arrow keys"),
        (true, "Tools > Math > Calculate", ""),
        (true, "Tools > Spreadsheet", "═ Spreadsheet ═"),
        (true, "Tools > Hypertext", "═ Hypertext ═"),
        (true, "Font > Font", "═ Font ═"),
        (true, "Font > Characters", "═ WordPerfect Characters ═"),
        (true, "Table > Create Table", "═ Create Table ═"),
        (true, "Table > Edit", "ERROR: Not in a table"),
        (true, "Table > Insert", "═ Insert ═"),
        (true, "Table > Delete", "═ Delete ═"),
        (true, "Table > Join Cells", "═ Table_A ═"),
        (true, "Table > Split Cell(s)", "═ Split Cell ═"),
        (true, "Table > Cell Format", "═ Cell Format ═"),
        (true, "Table > Column Format", "═ Column Format ═"),
        (true, "Table > Row Format", "═ Row Format ═"),
        (true, "Table > Table Format", "═ Table Format ═"),
        (true, "Table > Lines/Fill", "═ Table Lines ═"),
        (true, "Table > Calculate > Current Table", "═ Table_A ═"),
        (true, "Table > Copy Cell", "═ Copy Cell ═"),
        (true, "Table > AutoFill", "═ Table_A ═"),
        (true, "Table > Size Column to Fit", "═ Table_A ═"),
        (true, "Table > Formula", "═ Table Formula ═"),
        (true, "Table > Names", "═ Names ═"),
        (true, "Graphics > Graphics Boxes > Create", "═ Create Graphics Box ═"),
        (true, "Graphics > Graphics Boxes > Edit", "═ Which Box to Edit ═"),
        (true, "Graphics > Graphics Boxes > Numbering", "═ Counters ═"),
        (true, "Graphics > Graphics Boxes > Styles", "═ Graphics Box Styles ═"),
        (true, "Graphics > Graphics Boxes > Options > Figure Box", "═ Figure Box Options ═"),
        (true, "Graphics > Graphics Boxes > Options > Table Box", "═ Table Box Options ═"),
        (true, "Graphics > Graphics Boxes > Options > Text Box", "═ Text Box Options ═"),
        (true, "Graphics > Graphics Boxes > Options > User Box", "═ User Box Options ═"),
        (true, "Graphics > Graphics Boxes > Options > Equation Box", "═ Equation Box Options ═"),
        (true, "Graphics > Graphics Lines > Create", "═ Create Graphics Line ═"),
        (true, "Graphics > Graphics Lines > Edit", "═ Select Graphics Line To Edit ═"),
        (true, "Graphics > Graphics Lines > Styles", "═ Line Styles ═"),
        (true, "Graphics > Borders > Paragraph", "═ Create Paragraph Border ═"),
        (true, "Graphics > Borders > Page", "═ Create Page Border ═"),
        (true, "Graphics > Borders > Column", "═ Create Column Border ═"),
        (true, "Graphics > Borders > Styles", "═ Border Styles ═"),
        (true, "Graphics > Line Draw", "1 │; 2 ║; 3 *; 4 Change; 5 Erase; 6 Move"),
        (true, "Window > Switch", ""),
        (true, "Help > Contents", "═ Help ═"),
    ];

    /// The items of 6.2 that feed no keys but took the place of ones that
    /// did: what is blocked (`Block`) or the box they open.
    const CALLED: &[(&str, &str)] = &[
        ("Edit > Select > Sentence", "Two b. "),
        ("Edit > Select > Paragraph", "One a. Two b. Three c.\n"),
        ("Edit > Select > Page", "One a. Two b. Three c.\nNext."),
        ("Tools > Date > Format", "═ Date Formats ═"),
    ];

    #[test]
    fn items_of_6_2_without_keys_do_what_they_name() {
        for &(path, want) in CALLED {
            for block in [false, true] {
                let mut wp = fed(true, false, &[]);
                wp.ed().doc.els.clear();
                wp.ed().cursor = 0;
                for ch in "One a. Two b. Three c.\nNext.".chars() {
                    wp.input(if ch == '\n' { Input::Func(Func::Enter) } else { Input::Char(ch) });
                }
                wp.ed().cursor = 9;
                wp.ed().block_anchor = block.then_some(8);
                let before = screen(&wp);
                assert_eq!(run_path(&mut wp, path), !block, "{path}");
                if block {
                    // (dim with Block on: nothing opens, the Block stays)
                    assert!(!wp.has_screens() && screen(&wp) == before, "{path}");
                    assert_eq!((wp.ed_ref().block_anchor, wp.ed_ref().cursor), (Some(8), 9), "{path}");
                } else if want.starts_with('═') {
                    assert!(screen(&wp).contains(want) && wp.screens.len() == 1, "{path}\n{}", screen(&wp));
                } else {
                    let e = wp.ed_ref();
                    assert!(!wp.has_screens() && screen(&wp).contains("Block on"), "{path}");
                    assert_eq!(e.doc.plain_text(e.block_anchor.unwrap(), e.cursor), want, "{path}");
                }
            }
        }
        // on the menu itself: with Block on the letter of a dim item opens nothing
        let mut wp = fed(true, true, &[]);
        let was = (wp.ed_ref().block_anchor, wp.ed_ref().cursor);
        open(&mut wp, None);
        for k in "ess".chars() {
            wp.input(Input::Char(k));
        }
        assert!(wp.has_screens() && screen(&wp).contains("Sentence"), "{}", screen(&wp));
        assert_eq!((wp.ed_ref().block_anchor, wp.ed_ref().cursor), was);
        crate::dlg::set(false);
    }

    /// Every item that feeds keys reaches what `REACH` says, in both
    /// interfaces; an item without a row fails (a new item gets a row:
    /// `BSW_DUMP_REACH=1` writes what every item reaches to test-out/fu/reach.txt).
    #[test]
    fn every_item_reaches_what_it_names() {
        fn walk(boxes: bool, items: &'static [Mi], path: &str, out: &mut Vec<(bool, String, String)>) {
            for m in items {
                let name = format!("{path} > {}", m.label.replace('~', "").trim_end_matches("..."));
                match &m.act {
                    Act::Sub(s) => walk(boxes, s, &name, out),
                    Act::Keys(k) => out.push((boxes, name, reach_of(boxes, m.when, k))),
                    _ => {}
                }
            }
        }
        let mut got = Vec::new();
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            for (label, items) in bar() {
                walk(boxes, items, &label.replace('~', ""), &mut got);
            }
        }
        crate::dlg::set(false);
        if std::env::var("BSW_DUMP_REACH").is_ok() {
            let out: String = got.iter().map(|(b, n, r)| format!("        ({b}, \"{n}\", \"{}\"),\n", r.replace('\\', "\\\\").replace('"', "\\\""))).collect();
            std::fs::write("test-out/fu/reach.txt", out).unwrap();
        }
        let mut bad = Vec::new();
        for (boxes, name, reach) in &got {
            match REACH.iter().find(|r| r.0 == *boxes && r.1 == name) {
                None => bad.push(format!("{name} ({boxes}) has no row in REACH; it reaches \"{reach}\"")),
                Some(r) if !reach.starts_with(r.2) => bad.push(format!("{name} ({boxes}) reaches \"{reach}\", not \"{}\"", r.2)),
                _ => {}
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert_eq!(REACH.len(), got.len(), "REACH has rows of items that are gone");
    }

    /// Alt-F1: in the 6.x interface the Writing Tools box, whose choices
    /// open what they name; in the 5.1 interface the Thesaurus (on the
    /// original and the alternate keyboard alike).
    #[test]
    fn alt_f1_opens_writing_tools_in_6_2_and_the_thesaurus_in_5_1() {
        use crate::keys::{K, KeyIn, Mods};
        let alt_f1 = KeyIn { k: K::F(1), m: Mods { alt: true, ..Mods::default() } };
        for alternate in [false, true] {
            let mut wp = fed(true, false, &[]);
            wp.alternate_keys = alternate;
            crate::dispatch_key(&mut wp, alt_f1);
            let s = screen(&wp);
            for w in ["═ Writing Tools ═", "1. Speller...", "2. Thesaurus...", "3. Grammar...", "4. Document Information..."] {
                assert!(s.contains(w), "{w}\n{s}");
            }
            for (key, want) in [('1', "═ Speller ═"), ('2', "Thesaurus"), ('3', "Grammar"), ('4', "Document Information"), ('s', "═ Speller ═"), ('g', "Grammar")] {
                let mut wp = fed(true, false, &[]);
                wp.alternate_keys = alternate;
                crate::dispatch_key(&mut wp, alt_f1);
                wp.input(Input::Char(key));
                let s = screen(&wp);
                assert!(!s.contains("═ Writing Tools ═") && s.contains(want), "{key}: {want}\n{s}");
            }
            // the same box from Tools, Writing Tools
            let mut wp = fed(true, false, &[]);
            assert!(run_path(&mut wp, "Tools > Writing Tools"));
            assert!(screen(&wp).contains("═ Writing Tools ═"));
            // 5.1: the Thesaurus at once
            let mut wp = fed(false, false, &[]);
            wp.alternate_keys = alternate;
            crate::dispatch_key(&mut wp, alt_f1);
            let s = screen(&wp);
            assert!(!s.contains("Writing Tools") && s.contains("1 Replace Word"), "{s}");
        }
        crate::dlg::set(false);
    }

    /// Tools, Macro of 6.2: Record and Edit while no macro is recorded,
    /// Stop only while one is; Stop ends the recording.
    #[test]
    fn macro_menu_of_6_2_records_and_stops() {
        crate::dlg::set(true);
        let names: Vec<String> = MACRO62.iter().map(|m| clean(m.label)).collect();
        assert_eq!(names, ["Play", "Record", "Control", "Stop", "Edit"]);
        let item = |n: &str| MACRO62.iter().find(|m| clean(m.label) == n).unwrap();
        let mut wp = fed(true, false, &[]);
        assert!(MenuBar::enabled(&wp, item("Record")) && MenuBar::enabled(&wp, item("Edit")) && !MenuBar::enabled(&wp, item("Stop")));
        assert!(!run_path(&mut wp, "Tools > Macro > Stop"));
        wp.recording = Some((std::env::temp_dir().join("bsw51_stop").to_string_lossy().into_owned(), String::new(), Vec::new()));
        assert!(!MenuBar::enabled(&wp, item("Record")) && !MenuBar::enabled(&wp, item("Edit")) && MenuBar::enabled(&wp, item("Stop")));
        assert!(run_path(&mut wp, "Tools > Macro > Stop"));
        assert!(wp.recording.is_none() && !wp.has_screens());
        // the 5.1 menu keeps the words of 5.1
        let names: Vec<String> = MACRO.iter().map(|m| clean(m.label)).collect();
        assert_eq!(names, ["Define", "Execute"]);
        crate::dlg::set(false);
    }

    /// A menu key as the menus write it (`Shft+F8`, `Home,Ctrl+F10`,
    /// `Ctrl-F5`) as the inputs the keyboard in use makes of it.
    fn typed(wp: &Wp, text: &str) -> Option<Vec<Input>> {
        use crate::keys::{K, KeyIn, Mods};
        let mut out = Vec::new();
        for part in text.split(',') {
            let mut m = Mods::default();
            let mut rest = part.trim();
            while let Some(p) = ["Shft", "Ctrl", "Alt"].into_iter().find(|p| rest.len() > p.len() + 1 && rest.starts_with(p) && matches!(rest.as_bytes()[p.len()], b'+' | b'-')) {
                match p {
                    "Shft" => m.shift = true,
                    "Ctrl" => m.ctrl = true,
                    _ => m.alt = true,
                }
                rest = &rest[p.len() + 1..];
            }
            let k = match rest {
                "Home" => K::Home,
                "End" => K::End,
                "PgUp" => K::PgUp,
                "PgDn" => K::PgDn,
                "Ins" => K::Ins,
                "Del" => K::Del,
                "Enter" => K::Enter,
                "Tab" => K::Tab,
                "Esc" => K::Esc,
                f if f.len() > 1 && f.starts_with('F') => K::F(f[1..].parse().ok()?),
                c if c.chars().count() == 1 => K::Char(c.chars().next()?.to_ascii_lowercase()),
                _ => return None,
            };
            let ki = KeyIn { k, m };
            out.push(if wp.alternate_keys { crate::keys::alternate_map(ki)? } else { crate::keys::default_map(ki)? });
        }
        Some(out)
    }

    /// The key shown beside an item is one that does what the item does:
    /// typed on the keyboard in use, it makes the inputs the item feeds
    /// (or their start: the key opens the box the item chooses in).
    #[test]
    fn shown_keys_reach_what_the_item_reaches() {
        fn walk(wp: &Wp, items: &'static [Mi], path: &str, bad: &mut Vec<String>) {
            for m in items {
                let name = format!("{path} > {}", clean(m.label));
                let shown = shown_key(wp, m.key);
                match &m.act {
                    Act::Sub(s) => walk(wp, s, &name, bad),
                    // (a zoom key is the window's own: below)
                    Act::Keys(k) if !shown.is_empty() && !m.key.starts_with('@') => match typed(wp, shown) {
                        Some(t) if k.starts_with(&t) => {}
                        // the Table menu: the key of Table Edit, where the item goes first
                        Some(t) if m.when == When::Table && k[0] == TE && k[1..] == t[..] => {}
                        t => bad.push(format!("{name}: {shown} types {t:?}, the item feeds {k:?}")),
                    },
                    _ => {}
                }
            }
        }
        for boxes in [false, true] {
            crate::dlg::set(boxes);
            for alternate in [false, true] {
                let mut wp = Wp::new(80, 25);
                wp.alternate_keys = alternate;
                let mut bad = Vec::new();
                for (label, items) in bar() {
                    walk(&wp, items, &clean(label), &mut bad);
                }
                // (F6 and F8 switch Bold and Underline as Ctrl-F8, Appearance does)
                bad.retain(|b| !["Font > Appearance > Bold:", "Font > Appearance > Underline:"].iter().any(|o| b.starts_with(o)));
                assert!(bad.is_empty(), "boxes {boxes}, alternate {alternate}:\n{}", bad.join("\n"));
            }
        }
        // View, Zoom: Ctrl+= and Ctrl+Shift+- (the window's own keys) make
        // the text larger and smaller in Text Mode; in Page and Graphics
        // Mode they zoom the page, and the items show no key
        crate::dlg::set(true);
        let mut wp = Wp::new(80, 25);
        let zoom = |wp: &Wp, n: &str| shown_key(wp, ZOOM62.iter().find(|m| clean(m.label) == n).unwrap().key);
        assert_eq!((zoom(&wp, "Larger Text"), zoom(&wp, "Smaller Text")), ("Ctrl+=", "Ctrl+Shift+-"));
        for view in ["page", "graphics"] {
            wp.settings.screen_view = view.into();
            assert_eq!((zoom(&wp, "Larger Text"), zoom(&wp, "Smaller Text")), ("", ""), "{view}");
        }
        crate::dlg::set(false);
    }

    /// The items of the Table menu that work in Table Edit can be chosen
    /// only with the cursor in a table (elsewhere their keys would choose
    /// in the Columns/Tables box: Row Format would turn Math on).
    #[test]
    fn table_items_need_a_table() {
        crate::dlg::set(true);
        let plain = fed(true, false, &[]);
        let table = fed(true, false, &[f(F::Enter), f(F::ColumnsTable), c('2'), c('1'), c('3'), f(F::Enter), c('3'), f(F::Enter), f(F::Enter), f(F::Exit)]);
        for m in TABLE62.iter().filter(|m| !matches!(m.act, Act::Sep)) {
            // (6.2: the submenus open outside a table too)
            let always = ["~Create Table...", "~Edit...", "Multi~ple Tables", "Floatin~g Cell", "C~alculate"].contains(&m.label);
            assert_eq!(MenuBar::enabled(&plain, m), always, "{}", m.label);
            assert!(MenuBar::enabled(&table, m), "{}", m.label);
        }
        crate::dlg::set(false);
    }

    /// The letters of the 5.1 bar, with the extras of 6.x on and off: in
    /// every pull-down and submenu each item has a letter, the letter
    /// drawn highlighted is the one that chooses the item, and no two
    /// items of a menu share one (real 5.1 items keep theirs; the
    /// additions have letters of their own).
    #[test]
    fn every_letter_of_the_5_1_bar_chooses_its_own_item() {
        fn walk(wp: &Wp, wp2: &mut Wp, top: usize, path: Vec<usize>, bad: &mut Vec<String>) {
            let mb = MenuBar { top, path: path.clone() };
            let lvl = path.len() - 1;
            let items = mb.items(lvl);
            let name = |k: usize| format!("{} > {}", clean(bar()[top].0), clean(items[k].label));
            let (_, letter, _) = look51(wp);
            let letter = crate::dlg::resolve_style(letter);
            let mut seen: Vec<(char, usize)> = Vec::new();
            for (k, m) in items.iter().enumerate() {
                if matches!(m.act, Act::Sep) {
                    continue;
                }
                let Some(l) = mnemonic(m.label) else {
                    bad.push(format!("{}: no letter", name(k)));
                    continue;
                };
                if let Some((_, j)) = seen.iter().find(|(c, _)| *c == l) {
                    bad.push(format!("{} and {}: both {l}", name(*j), name(k)));
                }
                seen.push((l, k));
                // the letter drawn highlighted: in a pull-down with another
                // item chosen, a submenu as it is shown before it is entered
                let mb2 = if lvl == 0 {
                    let other = items.iter().enumerate().position(|(j, x)| j != k && !matches!(x.act, Act::Sep)).unwrap_or(k);
                    MenuBar { top, path: vec![other] }
                } else {
                    MenuBar { top, path: path[..lvl].to_vec() }
                };
                let mut g = Grid::new(132, 60, wp.theme.normal);
                mb2.draw51(wp, &mut g);
                let geo = &mb2.geometry(wp, 132, 60)[lvl];
                let row = geo.y + usize::from(geo.top) + k - geo.off;
                let marked: String = (geo.x + 1..geo.x + geo.w + 1)
                    .filter_map(|c| g.get(c, row))
                    .filter(|cell| crate::dlg::resolve_style(Style { fg: cell.fg, bg: cell.bg, flags: cell.flags }) == letter)
                    .map(|cell| cell.ch.to_ascii_lowercase())
                    .collect();
                if marked != l.to_string() {
                    bad.push(format!("{}: drawn {marked:?}, chosen by {l:?}", name(k)));
                }
                // the letter goes to this item (a submenu opens; an item that
                // cannot be chosen now keeps the highlight where it was)
                let mut mb3 = MenuBar { top, path: path.clone() };
                if let Act::Sub(s) = m.act {
                    // (a submenu's letter only opens it: nothing is done to the document)
                    let _ = mb3.letter(wp2, l);
                    if MenuBar::enabled(wp2, m) && (mb3.path.len() != path.len() + 1 || mb3.path[lvl] != k) {
                        bad.push(format!("{}: {l} does not open it", name(k)));
                    }
                    // (a submenu that cannot be opened without a Block, Append
                    // and Convert Case of 5.1, is not drawn: its letters are
                    // in `edit_menu_of_5_1_brackets_as_5_1_does`)
                    if MenuBar::enabled(wp, m) {
                        let mut deeper = path.clone();
                        deeper[lvl] = k;
                        deeper.push(first_item(s));
                        walk(wp, wp2, top, deeper, bad);
                    }
                }
            }
        }
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        for extras in [true, false] {
            crate::dlg::set_extras(extras);
            let mut wp = Wp::new(80, 25);
            wp.settings.colors = "her".into();
            wp.settings.menu_letters = "bold".into();
            wp.apply_doc_theme();
            let mut wp2 = Wp::new(80, 25);
            let mut bad = Vec::new();
            let mut tops: Vec<char> = Vec::new();
            for (top, (label, items)) in bar().iter().enumerate() {
                let l = mnemonic(label).unwrap();
                assert!(!tops.contains(&l), "{label}");
                tops.push(l);
                walk(&wp, &mut wp2, top, vec![first_item(items)], &mut bad);
            }
            assert!(bad.is_empty(), "extras {extras}:\n{}", bad.join("\n"));
        }
        crate::dlg::set_extras(true);
    }

    /// Review of 2.0.10: the letter of an item that cannot be chosen now
    /// leaves the highlight where it was, as the real 5.1 does (Mark: C and
    /// L with no Block from Index and from Cross-Reference; Edit: M and C
    /// on Paste), so that Enter does not carry out a neighbour; a click on
    /// the bar opens the pull-down on its first item that can be chosen.
    #[test]
    fn letters_of_bracketed_items_and_clicks_keep_to_available_items() {
        crate::dlg::set(false);
        crate::dlg::set_extras(false);
        let mut wp = Wp::new(80, 25);
        for ch in "abc".chars() {
            wp.input(Input::Char(ch));
        }
        // the chosen item: where the cursor stands, as in 5.1
        let at = |wp: &Wp| {
            let mut g = Grid::new(80, 25, wp.theme.normal);
            wp.draw(&mut g);
            let (x, y) = g.cursor.expect("a cursor on the chosen item");
            let row: String = (x + 1..80).map(|c| g.get(c, y).unwrap().ch).collect();
            row.trim().to_string()
        };
        let open = |wp: &mut Wp, letter: char| {
            wp.input(Input::Func(Func::MenuBar));
            wp.input(Input::Char(letter));
        };
        open(&mut wp, 'm');
        assert!(at(&wp).starts_with("Index"), "{}", at(&wp));
        for ch in ['c', 'l'] {
            wp.input(Input::Char(ch));
            assert!(at(&wp).starts_with("Index"), "{}", at(&wp));
        }
        wp.input(Input::Func(Func::Down));
        assert!(at(&wp).starts_with("Cross-Reference"), "{}", at(&wp));
        for ch in ['c', 'l'] {
            wp.input(Input::Char(ch));
            assert!(at(&wp).starts_with("Cross-Reference"), "{}", at(&wp));
        }
        wp.input(Input::Func(Func::Exit));
        open(&mut wp, 'e');
        assert!(at(&wp).starts_with("Paste"), "{}", at(&wp));
        for ch in ['m', 'c'] {
            wp.input(Input::Char(ch));
            assert!(at(&wp).starts_with("Paste"), "{}", at(&wp));
        }
        // Enter now pastes nothing in the way of what was not chosen
        wp.input(Input::Func(Func::Down));
        let below = at(&wp);
        wp.input(Input::Char('m'));
        assert_eq!(at(&wp), below);
        wp.input(Input::Func(Func::Exit));
        assert!(!wp.has_screens());
        // the mouse: a click on Edit opens it on Paste, as the keyboard does
        wp.input(Input::Func(Func::MenuBar));
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let (c0, _) = bar_cols()[1];
        wp.mouse(crate::ui::MouseKind::Down, c0, 0);
        assert!(at(&wp).starts_with("Paste"), "{}", at(&wp));
        wp.input(Input::Func(Func::Exit));
        crate::dlg::set_extras(true);
    }

    /// Review of 2.0.10: with every built-in colour set and every choice
    /// of Menu Letter Display the letters of the 5.1 menus never look like
    /// the chosen entry (Reverse turned them into it in four sets), and
    /// apart from Normal they stand out from the text of the menu.
    #[test]
    fn menu_letters_differ_from_the_chosen_entry_in_every_colour_set() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let mut bad = Vec::new();
        let mut sets: Vec<&str> = crate::schemes::BUILTIN.iter().map(|b| b.1).collect();
        sets.push("custom");
        for set in sets {
            wp.settings.colors = set.into();
            crate::schemes::load_active(&mut wp.settings);
            wp.apply_doc_theme();
            for letters in ["bold", "underline", "reverse", "none"] {
                wp.settings.menu_letters = letters.into();
                let r = crate::dlg::resolve_style;
                let (bar, letter, sel) = look51(&wp);
                let (bar, letter, sel) = (r(bar), r(letter), r(sel));
                let looks = |s: Style| (s.fg, s.bg, s.flags & (F_UNDER | F_BOLD));
                if looks(letter) == looks(sel) || looks(bar) == looks(sel) {
                    bad.push(format!("{set} {letters}: letter {letter:?} chosen {sel:?}"));
                }
                if letter.fg == letter.bg {
                    bad.push(format!("{set} {letters}: letter unreadable {letter:?}"));
                }
                if letters != "none" && looks(letter) == looks(bar) {
                    bad.push(format!("{set} {letters}: letter as the text {letter:?}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Round 2.0.10: the Edit menu of the 5.1 bar brackets what the real
    /// 5.1 brackets: without a Block Move, Copy, Append and Convert Case;
    /// with one Paste, Undelete, Switch Document and Window.  Delete and
    /// the rest can be chosen either way (Delete is Del without a Block).
    #[test]
    fn edit_menu_of_5_1_brackets_as_5_1_does() {
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        for ch in "abc".chars() {
            wp.input(Input::Char(ch));
        }
        let on = |wp: &Wp| -> Vec<String> { EDIT.iter().filter(|m| !matches!(m.act, Act::Sep) && MenuBar::enabled(wp, m)).map(|m| m.label.replace('~', "")).collect() };
        let real = ["Move (Cut)", "Copy", "Paste", "Append", "Delete", "Undelete", "Block", "Select", "Comment", "Convert Case", "Switch Document", "Window", "Reveal Codes"];
        let off_plain = ["Move (Cut)", "Copy", "Append", "Convert Case"];
        let off_block = ["Paste", "Undelete", "Switch Document", "Window"];
        let plain = on(&wp);
        for l in real {
            assert_eq!(plain.iter().any(|x| x == l), !off_plain.contains(&l), "no block: {l}");
        }
        wp.input(Input::Func(Func::Left));
        wp.input(Input::Func(Func::Block));
        wp.input(Input::Func(Func::Left));
        let block = on(&wp);
        for l in real {
            assert_eq!(block.iter().any(|x| x == l), !off_block.contains(&l), "block: {l}");
        }
        wp.input(Input::Func(Func::Block));
        // Edit, Delete without a Block deletes the character at the cursor
        wp.input(Input::Func(Func::Home));
        wp.input(Input::Func(Func::Left));
        wp.input(Input::Func(Func::MenuBar));
        wp.input(Input::Char('e'));
        wp.input(Input::Char('d'));
        assert!(!wp.has_screens());
        assert_eq!(crate::ui::els_to_prompt(&wp.ed_ref().doc.els), "bc");
    }

}
