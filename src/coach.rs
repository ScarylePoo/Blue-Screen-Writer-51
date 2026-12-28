//! Help, Coaches (from 6.x): a lesson for one task, taken step by step in
//! the user's own document.
//!
//! A coach is a list of steps.  Each step is explained in a small box
//! that floats in a corner of the screen; the keyboard stays with the
//! program underneath, so the step can simply be done.  Four keys (and
//! the same four words in the box, for the mouse) belong to the coach —
//! Ctrl letters that neither 5.1 nor the editing keys use:
//!
//! * Ctrl-S  Show Me: the coach presses the keys of the step
//! * Ctrl-N  Continue: the next step (a step that can be checked must be
//!   done first — by hand or by Show Me)
//! * Ctrl-E  Quit: the coach ends; open menus are closed, back to the text
//! * Ctrl-W  the box moves to the next corner
//!
//! Every other key goes where it always goes.

use crate::dlg;
use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func as F, Input};
use crate::ui::{HitAction, Outcome, Screen, ScreenKind, Wp};

/// Key codes of the words in the box (clicks).
pub const KEYS: u16 = 0xC160;

/// One key of a Show Me: a function key, or text that is typed.
#[derive(Clone, Copy)]
enum K {
    F(F),
    T(&'static str),
}

use K::T;

const fn k(f: F) -> K {
    K::F(f)
}

/// What the step starts from, so that Show Me cannot type a menu choice
/// into the text or press a function key into a menu.
#[derive(Clone, Copy, PartialEq)]
enum Need {
    /// the text (no menu open)
    Text,
    /// the menu the step before opened
    Menu,
    Any,
}

type Check = fn(&Wp) -> bool;

struct Step {
    /// The explanation; after a `|`: with the 6.2 dialog boxes, where it
    /// differs.  `{Cancel}` and `{Help}` stand for the keys in use.
    text: &'static str,
    need: Need,
    /// Show Me with the 5.1 menus / with the 6.2 dialog boxes (empty =
    /// the same; both empty = nothing to show).
    keys: &'static [K],
    keys62: &'static [K],
    /// Show Me as a function, for what keys alone cannot do.
    act: Option<fn(&mut Wp)>,
    /// Has the step been done?
    done: Option<Check>,
}

/// A step that is only read.
const fn read(text: &'static str) -> Step {
    Step { text, need: Need::Any, keys: &[], keys62: &[], act: None, done: None }
}
/// A step on the edit screen.
const fn edit(text: &'static str, keys: &'static [K], done: Option<Check>) -> Step {
    Step { text, need: Need::Text, keys, keys62: &[], act: None, done }
}
/// … whose keys differ between the two interfaces.
const fn edit2(text: &'static str, keys: &'static [K], keys62: &'static [K], done: Option<Check>) -> Step {
    Step { text, need: Need::Text, keys, keys62, act: None, done }
}
/// A step inside the menu of the step before.
const fn menu(text: &'static str, keys: &'static [K], done: Option<Check>) -> Step {
    Step { text, need: Need::Menu, keys, keys62: &[], act: None, done }
}
const fn menu2(text: &'static str, keys: &'static [K], keys62: &'static [K], done: Option<Check>) -> Step {
    Step { text, need: Need::Menu, keys, keys62, act: None, done }
}
const fn act(text: &'static str, need: Need, f: fn(&mut Wp), done: Option<Check>) -> Step {
    Step { text, need, keys: &[], keys62: &[], act: Some(f), done }
}

struct Coach {
    name: &'static str,
    steps: &'static [Step],
}

// ------------------------------------------------------------ the checks

fn open(wp: &Wp) -> bool {
    wp.has_screens()
}
fn closed(wp: &Wp) -> bool {
    !wp.has_screens()
}
/// A header, note or address is being typed.
fn sub(wp: &Wp) -> bool {
    wp.screens.last().is_some_and(|s| s.kind() == ScreenKind::SubEdit)
}
/// An address is being typed: on a screen of its own, or (6.2) in its
/// frame of the Envelope box.
fn address(wp: &Wp) -> bool {
    sub(wp) || (wp.has_screens() && crate::envbox62::typing())
}
fn has(wp: &Wp, f: impl Fn(&Code) -> bool) -> bool {
    wp.ed_ref().doc.els.iter().any(|e| matches!(e, El::Code(c) if f(c)))
}
fn block_on(wp: &Wp) -> bool {
    wp.ed_ref().block_anchor.is_some()
}
fn blocked(wp: &Wp) -> bool {
    wp.ed_ref().block_range().is_some_and(|(a, b)| b > a)
}
fn cut(wp: &Wp) -> bool {
    wp.move_pending.is_some() && wp.block_buffer.is_some() && !block_on(wp)
}
fn retrieved(wp: &Wp) -> bool {
    wp.move_pending.is_none() && !open(wp)
}

// ------------------------------------------------- Show Me as functions

fn press(wp: &mut Wp, keys: &[F]) {
    for &f in keys {
        wp.input(Input::Func(f));
    }
}

/// Block some words: to the right of the cursor, or to the left at the end.
fn block_words(wp: &mut Wp) {
    if !block_on(wp) {
        return;
    }
    press(wp, &[F::WordRight, F::WordRight]);
    if !blocked(wp) {
        press(wp, &[F::WordLeft, F::WordLeft]);
    }
}

/// Back out of whatever is open, a menu at a time.
fn cancel_all(wp: &mut Wp) {
    for _ in 0..6 {
        if !wp.has_screens() {
            break;
        }
        wp.input(Input::Func(F::Cancel));
    }
}

/// Leave whatever is open with Exit (never Exit on the edit screen).
fn exit_all(wp: &mut Wp) {
    for _ in 0..6 {
        if !wp.has_screens() {
            break;
        }
        wp.input(Input::Func(F::Exit));
    }
}

/// Out of Help: Enter with the 5.1 screens, Cancel with the 6.2 box.
fn leave_help(wp: &mut Wp) {
    wp.input(Input::Func(if dlg::on() { F::Cancel } else { F::Enter }));
    cancel_all(wp);
}

/// A new, empty line at the end of the document.
fn new_last_line(wp: &mut Wp) {
    wp.ed().block_anchor = None;
    press(wp, &[F::Home, F::Home, F::Down]);
    let e = wp.ed_ref();
    if e.cursor > 0 && !matches!(e.doc.els[e.cursor - 1], El::Code(Code::HRt | Code::HPg)) {
        press(wp, &[F::Enter]);
    }
}

// ----------------------------------------------------------- the coaches

const TOP: &[K] = &[k(F::Home), k(F::Home), k(F::Up)];

const COACHES: &[Coach] = &[
    Coach {
        name: "Block text, then move or copy it",
        steps: &[
            read("Put the cursor in front of the text you want to move or copy."),
            edit("Alt-F4 (or F12) turns Block on: \"Block on\" blinks at the bottom left.", &[k(F::Block)], Some(block_on)),
            act("Move the cursor to the end of the text. Everything in between is highlighted.", Need::Text, block_words, Some(blocked)),
            edit("Ctrl-F4 is Move. Choose 1 Block, then 1 Move (2 would copy instead).", &[k(F::Move), T("11")], Some(cut)),
            edit("The text is cut out and waits. Move the cursor to its new place (another document, a footnote, a header) and press Enter.", &[k(F::Enter)], Some(retrieved)),
            read("That is all. A mistake? Ctrl-Z takes it back, and {Cancel} on the edit screen brings back what was deleted last."),
        ],
    },
    Coach {
        name: "Bold, underline, italics and fonts",
        steps: &[
            edit("F6 switches bold on. Type, then F6 again switches it off.", &[k(F::Bold), T("bold"), k(F::Bold)], Some(|wp| has(wp, |c| *c == Code::AttrOn(Attr::Bold)))),
            edit("F8 underlines in the same way.", &[k(F::Underline), T("underlined"), k(F::Underline)], Some(|wp| has(wp, |c| *c == Code::AttrOn(Attr::Underline)))),
            read("For text that is already there: block it first (Alt-F4, then the cursor keys) and press F6 or F8."),
            edit("Ctrl-F8 is Font: sizes, italics and other looks, and the font itself.|Ctrl-F8 is Font: one box for the font, the size, the looks and the position.", &[k(F::Font)], Some(open)),
            menu2("2 Appearance, then 4 Italc: italics are on.|3 Appearance, then I marks Italics; Enter is OK.", &[T("24")], &[T("3i"), k(F::Enter)], Some(|wp| closed(wp) && has(wp, |c| *c == Code::AttrOn(Attr::Italic)))),
            edit("Type the text. The Right arrow then steps over the hidden end code, and italics are off.", &[T("italics"), k(F::Right)], None),
            read("The font for everything from the cursor on is 4 Base Font in the same menu.|The font for everything from the cursor on is 1 Font in the same box."),
        ],
    },
    Coach {
        name: "Margins",
        steps: &[
            edit("A margin change works from the cursor on. For the whole document go to its start first: Home, Home, Up.", TOP, None),
            edit2("Shift-F8 is Format. 1 Line has the left and right margins.|Shift-F8 is Format. 2 Margins has all four.", &[k(F::Format), T("1")], &[k(F::Format), T("2")], Some(open)),
            menu2(
                "7 Margins: type the left margin (in inches, for example 1.5), Enter, then the right one, Enter.|1 Left Margin: type it (in inches, for example 1.5), Enter. 2 Right Margin the same.",
                &[T("71.5"), k(F::Enter), T("1.5"), k(F::Enter)],
                &[T("11.5"), k(F::Enter), T("21.5"), k(F::Enter)],
                Some(|wp| has(wp, |c| matches!(c, Code::LRMargin { .. }))),
            ),
            menu2(
                "F7 goes back to the text. The setting is a code, [L/R Mar], which Reveal Codes (Alt-F3) shows.|F7 twice goes back to the text (the first closes Margin Format, the second the Format box). The setting is a code, [L/R Mar], which Reveal Codes (Alt-F3) shows.",
                &[k(F::Exit)],
                &[k(F::Exit), k(F::Exit)],
                Some(closed),
            ),
            read("Top and bottom margins: Shift-F8, 2 Page, 5 Margins.|Top and bottom margins are 3 and 4 in the same box."),
        ],
    },
    Coach {
        name: "Tabs",
        steps: &[
            edit("Tab stops apply from the cursor on. Shift-F8, 1 Line, Tab Set shows them on a ruler.", &[k(F::Format), T("1t")], Some(open)),
            menu("Type a position, for example 2.75, and Enter: a new tab stop. Del removes the stop under the cursor, Ctrl-End all from there on.", &[T("2.75"), k(F::Enter)], None),
            menu2(
                "F7 twice goes back to the text. A [Tab Set] code holds the new stops.|F7 three times goes back to the text (Tab Set, Line Format, the Format box). A [Tab Set] code holds the new stops.",
                &[k(F::Exit), k(F::Exit)],
                &[k(F::Exit), k(F::Exit), k(F::Exit)],
                Some(|wp| closed(wp) && has(wp, |c| matches!(c, Code::TabSet(_)))),
            ),
            read("Tab now moves to these stops. On the ruler, L, C, R and D make a stop left, centred, right or decimal."),
        ],
    },
    Coach {
        name: "Indent and centre",
        steps: &[
            act("Start on an empty line: Home, Home, Down goes to the end; Enter makes a new line.", Need::Text, new_last_line, None),
            edit("F4 indents the whole paragraph to the next tab stop (Tab moves only its first line). Enter ends it.", &[k(F::Indent), T("An indented paragraph."), k(F::Enter)], Some(|wp| has(wp, |c| *c == Code::Indent))),
            edit("Shift-F4 indents from both sides, as for a quotation.", &[k(F::DblIndent), T("Indented on both sides."), k(F::Enter)], Some(|wp| has(wp, |c| *c == Code::DblIndent))),
            edit("Shift-F6 centres the line you type next; Enter ends it.", &[k(F::Center), T("A centred line"), k(F::Enter)], Some(|wp| has(wp, |c| *c == Code::Center))),
            edit("Alt-F6 puts what you type at the right margin.", &[k(F::FlushRight), T("At the right"), k(F::Enter)], Some(|wp| has(wp, |c| *c == Code::FlushRight))),
            read("Several lines at once: block them, then Shift-F6 and Y. A whole text: Shift-F8, Line, Justification."),
        ],
    },
    Coach {
        name: "Headers and page numbers",
        steps: &[
            edit("A header starts on the page of the cursor. For all pages go to the start: Home, Home, Up.", TOP, None),
            edit2(
                "Shift-F8, 2 Page, 3 Headers, 1 Header A, 2 Every Page.|Shift-F8, 5 Header/Footer/Watermark, 1 Headers, 1 Header A, 1 All Pages, C Create.",
                &[k(F::Format), T("2312")],
                &[k(F::Format), T("5111c")],
                Some(sub),
            ),
            menu("Type the header; Shift-F8, 2, 6, 3 puts the page number in it. F7 when it is ready: back in Format: Page.|Type the header; Shift-F8, 3, 1, 7 puts the page number in it. F7 when it is ready: back in the text.", &[T("My header"), k(F::Exit)], Some(|wp| has(wp, |c| matches!(c, Code::HeadFoot { which: 0, .. })))),
            // (5.1 is back in Format: Page, 6.2 in the text)
            Step {
                text: "Page numbers without a header: 6 Page Numbering, 4 Position, and a place. 6 is bottom centre.|Page numbers without a header: Shift-F8, 3 Page, 1 Page Numbering, 1 Position, and a place. 6 is bottom centre.",
                need: Need::Any,
                keys: &[T("646")],
                keys62: &[k(F::Format), T("3116")],
                act: None,
                done: Some(|wp| has(wp, |c| matches!(c, Code::PageNumberPos(_)))),
            },
            menu2(
                "F7 goes back to the text. Shift-F7, 6 View Document shows the pages.|F7 three times goes back to the text (Page Numbering, Page Format, the Format box). Shift-F7, 7 Print Preview shows the pages.",
                &[k(F::Exit)],
                &[k(F::Exit), k(F::Exit), k(F::Exit)],
                Some(closed),
            ),
        ],
    },
    Coach {
        name: "Footnotes",
        steps: &[
            read("Put the cursor right behind the word the note belongs to."),
            edit("Ctrl-F7, 1 Footnote, 1 Create opens an empty note.", &[k(F::Footnote), T("11")], Some(sub)),
            menu("Type the note and press F7. Its number appears in the text; the note prints at the foot of the page.", &[T("This is the note."), k(F::Exit)], Some(|wp| closed(wp) && has(wp, |c| matches!(c, Code::Note { .. })))),
            read("The numbers adjust themselves. To change a note: Ctrl-F7, 1 Footnote, 2 Edit and its number."),
        ],
    },
    Coach {
        name: "A table",
        steps: &[
            act("A table starts on a line of its own. Home, Home, Down goes to the end; Enter makes a new line.", Need::Text, new_last_line, None),
            edit2(
                "Alt-F7, 2 Tables, 1 Create. Then the number of columns, Enter, and of rows, Enter.|Alt-F7, 2 Tables, 1 Create. Type the number of columns, Enter, and of rows, Enter; Enter again is OK.",
                &[k(F::ColumnsTable), T("213"), k(F::Enter), T("2"), k(F::Enter)],
                &[k(F::ColumnsTable), T("213"), k(F::Enter), T("2"), k(F::Enter), k(F::Enter)],
                Some(|wp| open(wp) && has(wp, |c| matches!(c, Code::TblDef { .. }))),
            ),
            menu("This is Table Edit: Ctrl-Left and Ctrl-Right change the width of a column, Ins and Del add and remove rows and columns. F7 leaves it.", &[k(F::Exit)], Some(closed)),
            edit("Type in the cells. Tab goes to the next cell, Shift-Tab back.", &[T("one"), k(F::Tab), T("two")], None),
            read("Alt-F7 with the cursor in the table opens Table Edit again: lines, joined cells, formulas.|Alt-F11 with the cursor in the table opens Table Edit again (or Alt-F7, 2 Tables, 2 Edit): lines, joined cells, formulas."),
        ],
    },
    Coach {
        name: "Text in columns",
        steps: &[
            edit2("Alt-F7, 1 Columns, 3 Define describes the columns.|Alt-F7, 1 Columns opens the Text Columns box.", &[k(F::ColumnsTable), T("13")], &[k(F::ColumnsTable), T("1")], Some(open)),
            menu2(
                "It is ready for two newspaper columns; 2 changes the number. F7 accepts.|It is ready for two newspaper columns. 2 changes the number: type it and press Enter.",
                &[k(F::Exit)],
                &[T("22"), k(F::Enter)],
                Some(|wp| open(wp) && (dlg::on() || has(wp, |c| matches!(c, Code::ColDef { .. })))),
            ),
            menu2("1 On starts the columns at the cursor.|F7 is OK: the columns are defined and on from the cursor.", &[T("1")], &[k(F::Exit)], Some(|wp| closed(wp) && has(wp, |c| *c == Code::ColOn))),
            edit("Type: the text runs down the first column and goes on in the second. Ctrl-Enter starts the next column early.", &[T("Text in columns.")], None),
            edit2("Alt-F7, 1 Columns, 2 Off ends them. What follows is one column again.|Alt-F7, 1 Columns, F Off ends them. What follows is one column again.", &[k(F::ColumnsTable), T("12")], &[k(F::ColumnsTable), T("1f")], Some(|wp| closed(wp) && has(wp, |c| *c == Code::ColOff))),
        ],
    },
    Coach {
        name: "Search and replace",
        steps: &[
            edit("F2 searches forward from the cursor, Shift-F2 backward.", &[k(F::SearchFwd)], Some(open)),
            menu("Type what to look for and press F2 again (not Enter). The cursor stops behind the next place.", &[T("e"), k(F::SearchFwd)], Some(closed)),
            edit("F2, F2 finds the next one. Alt-F2 is Replace. It asks first whether to confirm every change: N.", &[k(F::Replace), T("n")], Some(open)),
            menu("Type the text to find, F2, the new text, F2. Here two spaces become one, from the cursor to the end.", &[T("  "), k(F::SearchFwd), T(" "), k(F::SearchFwd)], Some(closed)),
            read("{Cancel} leaves a search without searching. Ctrl-Z takes a replacement back."),
        ],
    },
    Coach {
        name: "Check the spelling",
        steps: &[
            edit("Ctrl-F2 is Spell.", &[k(F::Spell)], Some(open)),
            menu("3 Document checks everything; 1 the word, 2 the page at the cursor.", &[T("3")], None),
            read("At a word it does not know: a letter takes that suggestion. 1 skips the word once, 2 for the rest of the check, 3 adds it to your own dictionary, 4 lets you correct it."),
            act("F7 stops the check. The word count at the end goes away with any key.", Need::Any, exit_all, Some(closed)),
        ],
    },
    Coach {
        name: "Save, other formats, print",
        steps: &[
            edit("F10 saves: type a name and press Enter. The file is a .docx, which Word opens too.|F10 is Save As: type a name and press Enter. The file is a .docx, which Word opens too. Ctrl-F12 saves a document that has a name at once.", &[k(F::Save)], Some(open)),
            act("{Cancel} leaves without saving. (F7 is Exit: it offers to save and then to leave the document.)", Need::Menu, cancel_all, Some(closed)),
            edit("Ctrl-F5, 3 Save As lists the other formats: PDF, OpenDocument, RTF, text, 5.1 and more.|The other formats: PDF, OpenDocument, RTF, text, 5.1 and more. The box of F10 has them under Format.", &[k(F::TextInOut), T("3")], Some(open)),
            act("A number picks the format; then comes the name. For now: {Cancel}.", Need::Menu, cancel_all, Some(closed)),
            edit("Shift-F7 is Print: 1 Full Document, 2 Page. 6 View Document shows the pages first.|Shift-F7 is Print: 1 Full Document, 2 Page. 7 Print Preview shows the pages first.", &[k(F::Print)], Some(open)),
            act("S chooses the printer. {Cancel} leaves without printing.", Need::Menu, cancel_all, Some(closed)),
        ],
    },
    Coach {
        name: "A watermark behind the text",
        steps: &[
            edit2(
                "A watermark is pale text behind every page, such as DRAFT. Shift-F8, 2 Page, W Watermarks, 1 Watermark A, 2 Every Page.|A watermark is pale text behind every page, such as DRAFT. Shift-F8, 5 Header/Footer/Watermark, 3 Watermarks, 1 Watermark A, 1 All Pages, C Create.",
                &[k(F::Format), T("2w12")],
                &[k(F::Format), T("5311c")],
                Some(sub),
            ),
            menu("Type its text, as large as you like (Ctrl-F8, Size), then F7.", &[T("DRAFT"), k(F::Exit)], Some(|wp| has(wp, |c| matches!(c, Code::HeadFoot { which: 4, .. })))),
            // (5.1 is back in Format: Page, 6.2 in the text)
            Step {
                text: "F7 again goes back to the text. Shift-F7, 6 View Document shows the watermark.|You are back in the text. Page Mode and Print Preview show the watermark.",
                need: Need::Any,
                keys: &[],
                keys62: &[],
                act: Some(|wp| {
                    if wp.has_screens() {
                        wp.input(Input::Func(F::Exit));
                    }
                }),
                done: Some(closed),
            },
            read("To take it away: Alt-F3 Reveal Codes, put the cursor on [Watermark A] and press Del."),
        ],
    },
    Coach {
        name: "An envelope for a letter",
        steps: &[
            edit2(
                "With the letter on the screen: Shift-F8, 2 Page, E Envelope, and a size. 1 is the common long one.|With the letter on the screen: Shift-F8, 3 Page, 7 Envelope (or Alt-F12). The box has the common long size already; R Return Address.",
                &[k(F::Format), T("2e1")],
                &[k(F::Format), T("37r")],
                Some(address),
            ),
            menu2(
                "First the return address: type it, or leave it empty. Then F7.|First the return address: type it in its frame, or leave it empty. F7 ends it, and M goes to the mailing address.",
                &[k(F::Exit)],
                &[k(F::Exit), T("m")],
                Some(address),
            ),
            menu2(
                "Now the mailing address. It is taken from the letter if the letter starts with one. Correct it, then F7.|Now the mailing address. It is taken from the letter if the letter starts with one. Correct it in its frame, press F7, then I Insert.",
                &[k(F::Exit)],
                &[k(F::Exit), T("i")],
                Some(|wp| closed(wp) && has(wp, |c| matches!(c, Code::Fmt(crate::fmt::Fmt::Paper(..))))),
            ),
            read("The envelope is the last page of the document. Shift-F7, 2 Page prints the page of the cursor."),
        ],
    },
    Coach {
        name: "The keys of 5.1 in ten steps",
        steps: &[
            read("Everything is on the keys F1 to F10: alone, with Shift, with Alt or with Ctrl. The menus only lead to these forty functions."),
            edit("{Help} is Help. In Help, any function key tells what that key does.", &[k(F::Help)], Some(open)),
            act("Enter leaves Help.|{Cancel} leaves Help.", Need::Menu, leave_help, Some(closed)),
            read("{Cancel} backs out of any menu and changes nothing. On the edit screen it brings back what was deleted last."),
            edit("Shift-F8 is Format, the largest menu: Line, Page, Document, Other. A number or a highlighted letter chooses.", &[k(F::Format)], Some(open)),
            menu("F7 is Exit. In a menu it keeps what was set; on the edit screen it asks whether to save and whether to leave.", &[k(F::Exit)], Some(closed)),
            edit("Alt-F3 (or F11) is Reveal Codes: a window below shows the codes that shape the text.", &[k(F::RevealCodes)], Some(|wp| wp.ed_ref().reveal)),
            edit("A code is deleted like a letter. Alt-F3 again closes the window.", &[k(F::RevealCodes)], Some(|wp| !wp.ed_ref().reveal)),
            edit("Home, Home, Up goes to the start of the document; Home, Home, Down to its end; Ctrl-Home asks for a page.", TOP, None),
            read("F10 saves, Shift-F10 retrieves, F5 lists files. Alt-= opens the pull-down menus; Help there has How Do I: the keys for everyday tasks."),
        ],
    },
];

// ------------------------------------------------------- a running coach

/// The coach that is running.
pub struct Run {
    coach: usize,
    step: usize,
    /// Show Me was used in this step.
    shown: bool,
    /// The step's check held before anything was done (it then says
    /// nothing about the step).
    held: bool,
    /// The corner the box was moved to (None: where it is not in the way).
    corner: Option<u8>,
    /// What the coach has to say about the last key.
    note: Option<&'static str>,
}

const NOT_DONE: &str = "Not done yet: do it, or Ctrl-S shows it.";
const NOTHING: &str = "Nothing to show here. Ctrl-N goes on.";
const ALREADY: &str = "That is done already. Ctrl-N goes on.";
const NEEDS_TEXT: &str = "Leave the open menu first.";
const NEEDS_MENU: &str = "The menu of the step before is not open.";
const NO_LUCK: &str = "That did not work here. Try it by hand.";

fn alt_keys(wp: &Wp) -> bool {
    wp.keyboard.is_none() && wp.alternate_keys
}

/// The text of a step for the interface and the keyboard in use.
fn text_of(text: &'static str, boxes: bool, alt: bool) -> String {
    let mut it = text.split('|');
    let first = it.next().unwrap_or("");
    let t = if boxes { it.next().unwrap_or(first) } else { first };
    t.replace("{Cancel}", if alt { "Esc" } else { "F1" }).replace("{Help}", if alt { "F1" } else { "F3" })
}

/// The coach of this name, and its number of steps (Help, Tutorial).
pub fn find(name: &str) -> Option<(usize, usize)> {
    COACHES.iter().position(|c| c.name == name).map(|k| (k, COACHES[k].steps.len()))
}

/// The coach that is running.
#[cfg(test)]
pub fn running(wp: &Wp) -> Option<&'static str> {
    wp.coach.as_ref().map(|r| COACHES[r.coach].name)
}

pub fn start(wp: &mut Wp, coach: usize) {
    if coach < COACHES.len() {
        let held = COACHES[coach].steps[0].done.is_some_and(|f| f(wp));
        wp.coach = Some(Run { coach, step: 0, shown: false, held, corner: None, note: None });
    }
}

/// Before any key: is it one of the coach's own?
pub fn key(wp: &mut Wp, i: &Input) -> bool {
    if wp.coach.is_none() {
        return false;
    }
    let n = match i {
        Input::Func(F::CtrlLetter(c @ ('S' | 'N' | 'E' | 'W'))) => "SNEW".find(*c).unwrap_or(0) as u16,
        Input::Func(F::Other(c)) if (KEYS..KEYS + 4).contains(c) => c - KEYS,
        _ => {
            // any other key is the program's; what the coach said is said
            if let Some(r) = &mut wp.coach {
                r.note = None;
            }
            return false;
        }
    };
    match n {
        0 => show_me(wp),
        1 => next(wp),
        2 => quit(wp),
        _ => {
            if let Some(r) = &mut wp.coach {
                r.corner = Some(r.corner.map_or(1, |c| (c + 1) % 4));
            }
        }
    }
    true
}

fn note(wp: &mut Wp, n: &'static str) {
    if let Some(r) = &mut wp.coach {
        r.note = Some(n);
    }
}

fn show_me(wp: &mut Wp) {
    let Some(r) = &wp.coach else { return };
    let s = &COACHES[r.coach].steps[r.step];
    let keys = if dlg::on() && !s.keys62.is_empty() { s.keys62 } else { s.keys };
    if keys.is_empty() && s.act.is_none() {
        return note(wp, NOTHING);
    }
    if !r.held && s.done.is_some_and(|f| f(wp)) {
        return note(wp, ALREADY);
    }
    match s.need {
        Need::Text if wp.has_screens() => return note(wp, NEEDS_TEXT),
        Need::Menu if !wp.has_screens() => return note(wp, NEEDS_MENU),
        _ => {}
    }
    if let Some(f) = s.act {
        f(wp);
    }
    for key in keys {
        match key {
            K::F(f) => wp.input(Input::Func(*f)),
            K::T(t) => t.chars().for_each(|c| wp.input(Input::Char(c))),
        }
    }
    let ok = s.done.is_none_or(|f| f(wp));
    if let Some(r) = &mut wp.coach {
        r.shown = true;
        r.note = if ok { None } else { Some(NO_LUCK) };
    }
}

fn next(wp: &mut Wp) {
    let Some(r) = &wp.coach else { return };
    let c = &COACHES[r.coach];
    if !r.shown && c.steps[r.step].done.is_some_and(|f| !f(wp)) {
        return note(wp, NOT_DONE);
    }
    if r.step + 1 >= c.steps.len() {
        wp.coach = None;
        wp.message = Some(format!("Coach \"{}\" is finished", c.name));
        crate::tutorial::finished(wp, c.name);
        return;
    }
    let held = c.steps[r.step + 1].done.is_some_and(|f| f(wp));
    if let Some(r) = &mut wp.coach {
        r.step += 1;
        r.shown = false;
        r.held = held;
        r.note = None;
    }
}

/// The coach ends; open menus are closed (text being typed into a header
/// or a note stays open).
fn quit(wp: &mut Wp) {
    wp.coach = None;
    wp.close_menus();
    wp.after_edit();
    wp.message = Some("The coach has ended".into());
}

// ---------------------------------------------------------------- the box

/// Width of the box with its frame.
const BOX_W: usize = 48;
/// The most lines a step's text may take.
const MAX_LINES: usize = 5;

fn wrap(text: &str, w: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last_mut().unwrap();
        let len = last.chars().count();
        if len > 0 && len + 1 + word.chars().count() > w {
            lines.push(word.to_string());
        } else {
            if len > 0 {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    lines
}

/// Draw the box of the running coach over everything else.  The cursor
/// stays where the screen below has it.
pub fn draw(wp: &Wp, g: &mut Grid) {
    let Some(r) = &wp.coach else { return };
    let c = &COACHES[r.coach];
    let s = &c.steps[r.step];
    let w = BOX_W.min(g.cols);
    if w < 30 || g.rows < 12 {
        return;
    }
    let inner = w - 4;
    let mut lines = wrap(&text_of(s.text, dlg::on(), alt_keys(wp)), inner);
    lines.truncate(MAX_LINES);
    let h = lines.len() + 4;
    // the corner: 0 top right, 1 bottom right, 2 bottom left, 3 top left
    let top = crate::menubar::bar_rows(wp).min(1);
    let bottom = g.rows.saturating_sub(h + 2).max(top);
    let place = |corner: u8| (if corner < 2 { g.cols - w } else { 0 }, if corner == 0 || corner == 3 { top } else { bottom });
    let covers = |(x, y): (usize, usize)| g.cursor.is_some_and(|(cx, cy)| cx + 1 >= x && cx < x + w && cy >= y && cy < y + h);
    let (x, y) = match r.corner {
        Some(k) => place(k),
        None if covers(place(0)) => place(1),
        None => place(0),
    };
    let boxed = dlg::on();
    let (st, hi) = if boxed { (dlg::BOX, dlg::MN) } else { (wp.theme.normal.reverse(), wp.theme.normal.reverse()) };
    let title = format!(" Coach: {} ", c.name);
    if boxed {
        dlg::frame(g, x, y, w, h, title.trim());
    } else {
        for row in y..y + h {
            g.fill_row(row, x, x + w, ' ', st);
        }
        g.frame(x, y, x + w - 1, y + h - 1, st, true);
        let t: String = title.chars().take(w - 4).collect();
        g.text(x + 2, y, &t, st);
    }
    for (k, l) in lines.iter().enumerate() {
        g.text(x + 2, y + 1 + k, l, st);
    }
    // what the coach has to say, or how far the lesson is
    let row = y + 1 + lines.len();
    let done = !r.held && s.done.is_some_and(|f| f(wp));
    let step = format!("Step {} of {}", r.step + 1, c.steps.len());
    let said = match (r.note, done) {
        (Some(n), _) => n.to_string(),
        (None, true) => format!("\u{221A} Done. {step}"),
        (None, false) => step,
    };
    g.text(x + 2, row, &said.chars().take(inner).collect::<String>(), hi);
    // the keys, which are buttons for the mouse too
    let last = r.step + 1 == c.steps.len();
    let mut col = x + 2;
    for (k, label) in ["Ctrl-S Show Me", if last { "Ctrl-N Finish" } else { "Ctrl-N Continue" }, "Ctrl-E Quit"].iter().enumerate() {
        let end = g.text(col, row + 1, label, st);
        wp.hit(row + 1, col, end, HitAction::Input(Input::Func(F::Other(KEYS + k as u16))));
        col = end + 2;
    }
    let moves = " Ctrl-W moves this box ";
    let mx = x + w - 2 - moves.chars().count();
    g.text(mx, y + h - 1, moves, st);
    wp.hit(y + h - 1, mx, x + w - 2, HitAction::Input(Input::Func(F::Other(KEYS + 3))));
}

// --------------------------------------------------------------- the list

pub struct List {
    at: usize,
    top: usize,
}

/// Help, Coaches.
pub fn list(wp: &mut Wp) {
    wp.push(Box::new(List { at: 0, top: 0 }));
}

impl List {
    fn page(rows: usize) -> usize {
        rows.saturating_sub(8).clamp(3, COACHES.len())
    }
}

impl Screen for List {
    fn kind(&self) -> ScreenKind {
        ScreenKind::List
    }
    fn full_screen(&self) -> bool {
        !dlg::on()
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        if n < COACHES.len() {
            self.at = n;
            if double {
                start(wp, n);
                return Outcome::Close;
            }
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let page = Self::page(wp.rows);
        let n = COACHES.len();
        match i {
            Input::Func(F::Up) => self.at = self.at.saturating_sub(1),
            Input::Func(F::Down) => self.at = (self.at + 1).min(n - 1),
            Input::Func(F::PgUp) => self.at = self.at.saturating_sub(page),
            Input::Func(F::PgDn) => self.at = (self.at + page).min(n - 1),
            Input::Func(F::Enter) => {
                start(wp, self.at);
                return Outcome::Close;
            }
            Input::Func(F::Cancel | F::Esc | F::Exit) => return Outcome::Close,
            // a letter goes to the next coach that starts with it
            Input::Char(ch) => {
                let lc = ch.to_ascii_lowercase();
                if let Some(k) = (1..=n).map(|d| (self.at + d) % n).find(|&k| COACHES[k].name.to_ascii_lowercase().starts_with(lc)) {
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
        let w = 60.min(g.cols);
        let intro = ["A coach takes you through one task, step by step, in", "your own document: it shows each step or watches you."];
        let (x, y) = if boxed {
            let (x, y) = dlg::place(g, w, page + 7);
            dlg::frame(g, x, y, w, page + 7, "Coaches");
            (x + 2, y + 1)
        } else {
            g.clear(st);
            g.text(0, 0, "Help: Coaches", wp.strong());
            (2, 2)
        };
        for (k, l) in intro.iter().enumerate() {
            g.text(x + 1, y + k, l, st);
        }
        let y = y + 3;
        for (r, k) in (self.top..COACHES.len().min(self.top + page)).enumerate() {
            let s = if k == self.at { sel } else { st };
            g.fill_row(y + r, x, x + w - 4, ' ', s);
            g.text(x + 1, y + r, COACHES[k].name, s);
            let steps = format!("{} steps", COACHES[k].steps.len());
            g.text(x + w - 5 - steps.len(), y + r, &steps, s);
            wp.hit(y + r, x, x + w - 4, HitAction::Select(k));
        }
        g.text(x + 1, y + page + 1, "Enter starts the coach; Cancel leaves", st);
        g.cursor = Some((x + 1, y + self.at - self.top));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LETTER: &str = "Mrs. A. Sample\n12 High Street\nAnytown\n\nDear Mrs. Sample,\nSome wrds to work with here.  Some more  words here.";

    fn new_wp(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if boxes { "62" } else { "51" }.into();
        dlg::set(boxes);
        for ch in LETTER.chars() {
            wp.input(if ch == '\n' { Input::Func(F::Enter) } else { Input::Char(ch) });
        }
        wp
    }

    fn codes(wp: &Wp) -> String {
        crate::ui::els_to_prompt(&wp.ed_ref().doc.els)
    }

    fn ctrl(wp: &mut Wp, c: char) {
        wp.input(Input::Func(F::CtrlLetter(c)));
    }

    fn screen(wp: &Wp) -> (Grid, String) {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let t = (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>()).collect::<Vec<_>>().join("\n");
        (g, t)
    }

    #[test]
    fn every_coach_runs_to_its_end_in_both_interfaces() {
        assert!(COACHES.len() >= 15);
        for boxes in [false, true] {
            for (n, c) in COACHES.iter().enumerate() {
                let mut wp = new_wp(boxes);
                start(&mut wp, n);
                for (k, s) in c.steps.iter().enumerate() {
                    let r = wp.coach.as_ref().unwrap_or_else(|| panic!("{} ended before step {}", c.name, k + 1));
                    assert_eq!((r.coach, r.step), (n, k));
                    // the box is drawn, with this step's text, over whatever is open
                    let first = wrap(&text_of(s.text, boxes, true), BOX_W - 4).remove(0);
                    assert!(screen(&wp).1.contains(&first), "{} step {} ({boxes}): box not on the screen", c.name, k + 1);
                    ctrl(&mut wp, 'S');
                    let note = wp.coach.as_ref().and_then(|r| r.note);
                    assert!(note.is_none() || note == Some(NOTHING), "{} step {} ({boxes}): {note:?}\n{}", c.name, k + 1, screen(&wp).1);
                    assert!(s.done.is_none_or(|f| f(&wp)), "{} step {} ({boxes}): Show Me did not do it\n{}\n{}", c.name, k + 1, screen(&wp).1, codes(&wp));
                    screen(&wp);
                    ctrl(&mut wp, 'N');
                }
                assert!(wp.coach.is_none(), "{} ({boxes}) did not end", c.name);
                let e = wp.ed_ref();
                assert!(!wp.has_screens() && !e.reveal && e.block_anchor.is_none(), "{} ({boxes}) leaves something open\n{}", c.name, screen(&wp).1);
                // the letter is still there, and typing goes into the text
                assert!(codes(&wp).contains("Dear Mrs. Sample,"), "{} ({boxes}): {}", c.name, codes(&wp));
                wp.input(Input::Char('#'));
                assert!(codes(&wp).contains('#'), "{} ({boxes})", c.name);
            }
        }
        dlg::set(false);
    }

    #[test]
    fn quit_at_any_step_goes_back_to_the_text() {
        for boxes in [false, true] {
            for (n, c) in COACHES.iter().enumerate() {
                for stop in 0..c.steps.len() {
                    let mut wp = new_wp(boxes);
                    start(&mut wp, n);
                    for _ in 0..stop {
                        ctrl(&mut wp, 'S');
                        ctrl(&mut wp, 'N');
                    }
                    // in the middle of the step: its menu is open
                    ctrl(&mut wp, 'S');
                    ctrl(&mut wp, 'E');
                    assert!(wp.coach.is_none());
                    // no menu is left: the document, or the header or note being typed
                    assert!(!wp.has_screens() || sub(&wp), "{} step {} ({boxes})\n{}", c.name, stop + 1, screen(&wp).1);
                    assert!(!screen(&wp).1.contains("Ctrl-S Show Me"));
                    // … and the keys are the program's again (with Block on
                    // a letter moves the cursor, as always)
                    let before = codes(&wp);
                    let typed = usize::from(!block_on(&wp));
                    wp.input(Input::Char('q'));
                    assert_eq!(codes(&wp).len(), before.len() + typed, "{} step {} ({boxes}): a letter is typed into the text", c.name, stop + 1);
                    ctrl(&mut wp, 'S');
                    ctrl(&mut wp, 'N');
                    assert!(wp.coach.is_none() && codes(&wp).len() == before.len() + typed);
                }
            }
        }
        dlg::set(false);
    }

    #[test]
    fn the_box_takes_no_key_but_its_own() {
        let typed: Vec<Input> = (' '..='~')
            .map(Input::Char)
            .chain([F::Enter, F::Tab, F::Left, F::Left, F::Backspace, F::Del, F::Up, F::End, F::Bold, F::Home, F::Home, F::Up, F::WordRight, F::DelWord, F::CtrlLetter('Z'), F::CtrlLetter('Q'), F::CtrlLetter('B')].map(Input::Func))
            .chain("after".chars().map(Input::Char))
            .collect();
        let run = |coach: bool| {
            let mut wp = new_wp(false);
            if coach {
                start(&mut wp, 0);
            }
            for i in &typed {
                wp.input(i.clone());
                // (drawing changes nothing)
                screen(&wp);
            }
            (codes(&wp), wp.ed_ref().cursor)
        };
        let (plain, with) = (run(false), run(true));
        assert!(plain.0.contains("after") && plain.0.contains("ABCDEFGHIJKLMNOPQRSTUVWXYZ"), "{}", plain.0);
        assert_eq!(plain, with);
        // a menu under the box gets its keys too
        let mut wp = new_wp(false);
        start(&mut wp, 2);
        wp.input(Input::Func(F::Format));
        wp.input(Input::Char('1'));
        for c in "71.25".chars() {
            wp.input(Input::Char(c));
        }
        wp.input(Input::Func(F::Enter));
        wp.input(Input::Func(F::Enter));
        wp.input(Input::Func(F::Exit));
        assert!(codes(&wp).contains("[L/R Mar:1.25\",1\"]"), "{}", codes(&wp));
        assert!(wp.coach.is_some() && !wp.has_screens());
        // the screen under the box is the screen without it; the cursor is not moved
        let (g1, _) = screen(&wp);
        let hits = wp.hits.borrow().len();
        let coach = wp.coach.take();
        let (g0, _) = screen(&wp);
        wp.coach = coach;
        assert_eq!(g0.cursor, g1.cursor);
        assert!(wp.hits.borrow().len() < hits);
        let differ: Vec<(usize, usize)> = (0..25).flat_map(|r| (0..80).map(move |c| (c, r))).filter(|&(c, r)| g0.get(c, r).unwrap().ch != g1.get(c, r).unwrap().ch).collect();
        let span = |f: fn(&(usize, usize)) -> usize| differ.iter().map(f).max().unwrap_or(0) - differ.iter().map(f).min().unwrap_or(0);
        assert!(!differ.is_empty() && span(|p| p.0) < BOX_W && span(|p| p.1) < MAX_LINES + 4, "{differ:?}");
        // without a coach the four keys are what they were: nothing
        let mut wp = new_wp(false);
        let before = codes(&wp);
        for c in "SNEW".chars() {
            ctrl(&mut wp, c);
        }
        assert!(codes(&wp) == before && !wp.has_screens() && wp.coach.is_none());
    }

    #[test]
    fn continue_waits_for_a_step_that_can_be_checked() {
        let mut wp = new_wp(false);
        start(&mut wp, 0);
        ctrl(&mut wp, 'N');
        // step 2: Block on — not done
        ctrl(&mut wp, 'N');
        let r = wp.coach.as_ref().unwrap();
        assert_eq!((r.step, r.note), (1, Some(NOT_DONE)));
        assert!(screen(&wp).1.contains(NOT_DONE));
        // done by hand: the box says so, and Continue goes on
        wp.input(Input::Func(F::Block));
        assert!(screen(&wp).1.contains("\u{221A} Done. Step 2 of 6"), "{}", screen(&wp).1);
        ctrl(&mut wp, 'S');
        assert_eq!(wp.coach.as_ref().unwrap().note, Some(ALREADY));
        assert!(wp.ed_ref().block_anchor.is_some(), "Show Me did not press the key again");
        ctrl(&mut wp, 'N');
        assert_eq!(wp.coach.as_ref().unwrap().step, 2);
        // Show Me into the wrong place: a menu choice is never typed into the text
        ctrl(&mut wp, 'S');
        ctrl(&mut wp, 'N');
        ctrl(&mut wp, 'S');
        wp.input(Input::Func(F::Cancel));
        assert!(!wp.has_screens());
        wp.coach.as_mut().unwrap().shown = false;
        ctrl(&mut wp, 'N');
        assert_eq!(wp.coach.as_ref().unwrap().step, 3, "the step is not done");
        // (Margins, step 3: "7 Margins …" belongs to the Format menu)
        start(&mut wp, 2);
        wp.coach.as_mut().unwrap().step = 2;
        let before = codes(&wp);
        ctrl(&mut wp, 'S');
        assert_eq!(wp.coach.as_ref().unwrap().note, Some(NEEDS_MENU));
        assert_eq!(codes(&wp), before);
        // … and a function key never into an open menu
        start(&mut wp, 0);
        wp.coach.as_mut().unwrap().step = 1;
        wp.input(Input::Func(F::Format));
        ctrl(&mut wp, 'S');
        assert_eq!(wp.coach.as_ref().unwrap().note, Some(NEEDS_TEXT));
        assert!(wp.ed_ref().block_anchor.is_none());
        ctrl(&mut wp, 'E');
        assert!(!wp.has_screens() && codes(&wp) == before);
    }

    #[test]
    fn the_box_is_clicked_and_moved() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        dlg::set(false);
        let mut wp = Wp::new(80, 25);
        for c in "Short text.".chars() {
            wp.input(Input::Char(c));
        }
        start(&mut wp, 2);
        let find = |wp: &Wp, what: &str| {
            let (g, _) = screen(wp);
            let w: Vec<char> = what.chars().collect();
            (0..g.rows)
                .find_map(|r| {
                    let line: Vec<char> = (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect();
                    line.windows(w.len()).position(|x| x == w.as_slice()).map(|c| (c, r))
                })
                .unwrap_or_else(|| panic!("{what} is not on the screen"))
        };
        let click = |wp: &mut Wp, what: &str| {
            let (c, r) = find(wp, what);
            wp.mouse(crate::ui::MouseKind::Down, c + 2, r);
        };
        // top right, under the first row
        let (c, r) = find(&wp, "Coach: Margins");
        assert!(c > 30 && r == 0, "{c} {r}");
        click(&mut wp, "Ctrl-N Continue");
        assert_eq!(wp.coach.as_ref().unwrap().step, 1);
        click(&mut wp, "Ctrl-S Show Me");
        assert!(wp.has_screens() && find(&wp, "Format: Line").1 == 0, "the menu is open under the box");
        click(&mut wp, "Ctrl-W moves");
        assert!(find(&wp, "Coach: Margins").1 > 10, "bottom right now");
        ctrl(&mut wp, 'W');
        assert!(find(&wp, "Coach: Margins").0 < 5, "bottom left");
        ctrl(&mut wp, 'W');
        ctrl(&mut wp, 'W');
        let (c, r) = find(&wp, "Coach: Margins");
        assert!(c > 30 && r == 0);
        click(&mut wp, "Ctrl-E Quit");
        assert!(wp.coach.is_none() && !wp.has_screens());
        // the box keeps out of the cursor's way: with the cursor in the
        // first lines at the right it stands at the bottom
        let mut wp = Wp::new(80, 25);
        for c in "A line that is long enough to reach under the box of the coach.".chars() {
            wp.input(Input::Char(c));
        }
        start(&mut wp, 0);
        assert!(find(&wp, "Coach: Block").1 > 10);
        wp.input(Input::Func(F::Enter));
        for _ in 0..12 {
            wp.input(Input::Func(F::Enter));
        }
        assert_eq!(find(&wp, "Coach: Block").1, 0);
    }

    #[test]
    fn the_list_in_both_interfaces() {
        for boxes in [false, true] {
            let mut wp = new_wp(boxes);
            // Help menu of the menu bar: Coaches (6.x has C for Contents)
            wp.input(Input::Func(F::MenuBar));
            wp.input(Input::Char('h'));
            assert!(screen(&wp).1.contains("Coaches"), "{boxes}: {}", screen(&wp).1);
            wp.input(Input::Char(if boxes { 'o' } else { 'c' }));
            let (_, t) = screen(&wp);
            assert!(t.contains(COACHES[0].name) && t.contains("Enter starts the coach"), "{boxes}: {t}");
            assert_eq!(t.contains("\u{2554}") && t.contains(" Coaches "), boxes, "a box with the 6.2 interface: {t}");
            // the text stays inside the frame
            assert!(!boxes || t.lines().filter(|l| l.contains("A coach") || l.contains("watches you")).all(|l| l.trim_end().ends_with('\u{2551}')), "{t}");
            wp.input(Input::Func(F::Down));
            wp.input(Input::Func(F::Down));
            wp.input(Input::Char('f'));
            wp.input(Input::Func(F::Enter));
            assert!(!wp.has_screens());
            let r = wp.coach.as_ref().expect("a coach runs");
            assert_eq!(COACHES[r.coach].name, "Footnotes");
            ctrl(&mut wp, 'E');
            // Cancel leaves the list without a coach
            list(&mut wp);
            wp.input(Input::Func(F::Cancel));
            assert!(!wp.has_screens() && wp.coach.is_none());
        }
        dlg::set(false);
    }

    #[test]
    fn the_texts_fit_the_box() {
        for c in COACHES {
            assert!(c.name.chars().count() <= BOX_W - 12, "{}", c.name);
            assert!(c.steps.len() >= 4, "{}", c.name);
            for (k, s) in c.steps.iter().enumerate() {
                for boxes in [false, true] {
                    for alt in [false, true] {
                        let t = text_of(s.text, boxes, alt);
                        let lines = wrap(&t, BOX_W - 4);
                        assert!(!t.contains('{') && !t.contains('|'), "{} step {}: {t}", c.name, k + 1);
                        assert!(lines.len() <= MAX_LINES && lines.iter().all(|l| l.chars().count() <= BOX_W - 4), "{} step {}: {} lines", c.name, k + 1, lines.len());
                    }
                }
                // what differs between the interfaces is said for both
                assert!(s.keys62.is_empty() || s.text.contains('|'), "{} step {}", c.name, k + 1);
            }
        }
        assert_eq!(text_of("{Cancel} and {Help}|x", false, true), "Esc and F1");
        assert_eq!(text_of("{Cancel} and {Help}|x", false, false), "F1 and F3");
        assert_eq!(text_of("a|b", true, true), "b");
    }
}
