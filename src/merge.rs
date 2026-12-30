//! Merge: the merge language of WP 5.1 (`{FIELD}name~`) and of 6.x
//! (`FIELD(name)`), one engine for both.  Shift-F9 Merge Codes, F9 End
//! Field, Ctrl-F9 Merge/Sort, and the merge engine; the boxes of the 6.x
//! merge (Run Merge, file type, field names, record selection) are in
//! `merge62.rs`.
//!
//! Merge commands are `Code::Merge(name)` in the stream (the 5.1 name, or
//! the 6.x name of a command 5.1 does not have); their parameters follow
//! as ordinary text, each ending with `~` — exactly like WP 5.1, which
//! shows `{FIELD}name~` on screen.  With "Merge Codes Written as 6.2"
//! (`compat::is62("merge")`) the same codes are shown as `FIELD(name)`.
//! Secondary (data) files are WP records
//! (`…{END FIELD}[HRt]…{END RECORD}[HPg]`, optional `{FIELD NAMES}a~b~~`),
//! a table whose first row holds the field names, or CSV/TSV/.xlsx tables.

use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[path = "merge62.rs"]
pub mod merge62;

/// Text shown on the editing screen for a text-like code.
pub fn screen_text(c: &Code) -> String {
    match c {
        Code::Merge(n) => code_text(n, crate::compat::is62("merge")),
        Code::MathOp(c) => c.to_string(),
        _ => String::new(),
    }
}

/// A merge command as it stands in the text: `{FIELD}` or `FIELD(`.
pub fn code_text(n: &str, six: bool) -> String {
    if !six {
        return format!("{{{n}}}");
    }
    let (f, l) = spec(n);
    match n {
        "KEYBOARD" => "KEYBOARD()".into(),
        _ => format!("{}{}", name62(n), if f > 0 || l { "(" } else { "" }),
    }
}

/// (name, fixed parameters, ends with a `~~` list, parameter prompts)
type CmdSpec = (&'static str, u8, bool, &'static [&'static str]);

/// The WP 5.1 merge commands (Shift-F9, 6 More).
pub const COMMANDS: &[CmdSpec] = &[
    ("ASSIGN", 2, false, &["Variable:", "Expression:"]),
    ("BELL", 0, false, &[]),
    ("BREAK", 0, false, &[]),
    ("CALL", 1, false, &["Label:"]),
    ("CANCEL OFF", 0, false, &[]),
    ("CANCEL ON", 0, false, &[]),
    ("CASE", 1, true, &["Expression:", "Case:", "Label:"]),
    ("CASE CALL", 1, true, &["Expression:", "Case:", "Label:"]),
    ("CHAIN MACRO", 1, false, &["Macro name:"]),
    ("CHAIN PRIMARY", 1, false, &["Primary file:"]),
    ("CHAIN SECONDARY", 1, false, &["Secondary file:"]),
    ("CHAR", 2, false, &["Variable:", "Message:"]),
    ("COMMENT", 1, false, &["Comment:"]),
    ("CTON", 1, false, &["Character:"]),
    ("DATE", 0, false, &[]),
    ("DOCUMENT", 1, false, &["Filename:"]),
    ("ELSE", 0, false, &[]),
    ("END FIELD", 0, false, &[]),
    ("END FOR", 0, false, &[]),
    ("END IF", 0, false, &[]),
    ("END RECORD", 0, false, &[]),
    ("END WHILE", 0, false, &[]),
    ("FIELD", 1, false, &["Field:"]),
    ("FIELD NAMES", 0, true, &["Field name:"]),
    ("FOR", 4, false, &["Variable:", "Start:", "Stop:", "Step:"]),
    ("FOR EACH", 1, true, &["Variable:", "Expression:"]),
    ("GO", 1, false, &["Label:"]),
    ("IF", 1, false, &["Expression:"]),
    ("IF BLANK", 1, false, &["Field:"]),
    ("IF EXISTS", 1, false, &["Variable:"]),
    ("IF NOT BLANK", 1, false, &["Field:"]),
    ("INPUT", 1, false, &["Message:"]),
    ("KEYBOARD", 0, false, &[]),
    ("LABEL", 1, false, &["Label:"]),
    ("LEN", 1, false, &["Expression:"]),
    ("LOCAL", 2, false, &["Variable:", "Expression:"]),
    ("LOOK", 1, false, &["Variable:"]),
    ("MID", 3, false, &["Expression:", "Offset:", "Count:"]),
    ("MRG CMND", 0, false, &[]),
    ("NEST MACRO", 1, false, &["Macro name:"]),
    ("NEST PRIMARY", 1, false, &["Primary file:"]),
    ("NEST SECONDARY", 1, false, &["Secondary file:"]),
    ("NEXT", 0, false, &[]),
    ("NEXT RECORD", 0, false, &[]),
    ("NTOC", 1, false, &["Number:"]),
    ("ON CANCEL", 1, false, &["Action:"]),
    ("ON ERROR", 1, false, &["Action:"]),
    ("PAGE OFF", 0, false, &[]),
    ("PAGE ON", 0, false, &[]),
    ("PRINT", 0, false, &[]),
    ("PROCESS", 0, false, &[]),
    ("PROMPT", 1, false, &["Message:"]),
    ("QUIT", 0, false, &[]),
    ("RETURN", 0, false, &[]),
    ("RETURN CANCEL", 0, false, &[]),
    ("RETURN ERROR", 0, false, &[]),
    ("REWRITE", 0, false, &[]),
    ("STATUS PROMPT", 1, false, &["Message:"]),
    ("STEP OFF", 0, false, &[]),
    ("STEP ON", 0, false, &[]),
    ("SUBST PRIMARY", 1, false, &["Primary file:"]),
    ("SUBST SECONDARY", 1, false, &["Secondary file:"]),
    ("SYSTEM", 1, false, &["System variable:"]),
    ("TEXT", 2, false, &["Variable:", "Message:"]),
    ("VARIABLE", 1, false, &["Variable:"]),
    ("WAIT", 1, false, &["10ths second:"]),
    ("WHILE", 1, false, &["Expression:"]),
];

/// The commands of 6.x that 5.1 does not have (under their 6.x names).
pub const COMMANDS6: &[CmdSpec] = &[
    ("CAPS", 1, false, &["Expression:"]),
    ("CASEOF", 0, true, &["Expression:"]),
    ("CODES", 1, false, &["Merge codes:"]),
    ("CONTINUE", 0, false, &[]),
    ("DEFAULT", 0, false, &[]),
    ("DISPLAYSTOP", 0, false, &[]),
    ("EMBEDMACRO", 1, false, &["Macro statements:"]),
    ("ENDSWITCH", 0, false, &[]),
    ("FIRSTCAP", 1, false, &["Expression:"]),
    ("INSERT", 1, false, &["Text:"]),
    ("MRGCMND", 1, false, &["Merge codes:"]),
    ("POSTNET", 1, false, &["ZIP code:"]),
    ("PROCESSOFF", 0, false, &[]),
    ("PROCESSON", 0, false, &[]),
    ("STOP", 0, false, &[]),
    ("STRPOS", 2, false, &["Expression:", "Text to find:"]),
    ("SUBSTR", 3, false, &["Expression:", "Start:", "Length:"]),
    ("SWITCH", 1, false, &["Expression:"]),
    ("TOLOWER", 1, false, &["Expression:"]),
    ("TOUPPER", 1, false, &["Expression:"]),
];

/// 5.1 name and 6.x name where they differ by more than the blanks.
const NAMES62: &[(&str, &str)] = &[
    ("BELL", "BEEP"),
    ("CHAIN PRIMARY", "CHAINFORM"),
    ("CHAIN SECONDARY", "CHAINDATA"),
    ("NEST PRIMARY", "NESTFORM"),
    ("NEST SECONDARY", "NESTDATA"),
    ("SUBST PRIMARY", "SUBSTFORM"),
    ("SUBST SECONDARY", "SUBSTDATA"),
    ("FOR", "FORNEXT"),
    ("FOR EACH", "FOREACH"),
    ("LOCAL", "ASSIGNLOCAL"),
    ("LEN", "STRLEN"),
    ("TEXT", "GETSTRING"),
    ("INPUT", "KEYBOARD"),
];

/// The merge codes of a 6.x file (group `DE`): the commands without
/// parameters from subgroup 0, the others in pairs from subgroup 0x30.
const WP6_SINGLE: [&str; 30] = [
    "BEEP", "BREAK", "CANCELOFF", "CANCELON", "CONTINUE", "DATE", "DEFAULT", "DISPLAYSTOP", "ELSE", "ENDSWITCH", "ENDFIELD", "ENDFOR", "ENDIF", "ENDRECORD", "ENDWHILE", "NEXT",
    "NEXTRECORD", "PAGEOFF", "PAGEON", "PRINT", "QUIT", "PROCESSON", "RETURN", "RETURNCANCEL", "RETURNERROR", "REWRITE", "STEPOFF", "STEPON", "STOP", "PROCESSOFF",
];
const WP6_PAIR: [&str; 51] = [
    "ASSIGN", "CALL", "CAPS", "SWITCH", "CASEOF", "CHAINMACRO", "CHAINDATA", "CHAINFORM", "CHAR", "CODES", "COMMENT", "CTON", "DOCUMENT", "EMBEDMACRO", "FIELD", "FIELDNAMES", "FIRSTCAP",
    "FORNEXT", "FOREACH", "GETSTRING", "GO", "IF", "IFBLANK", "IFEXISTS", "IFNOTBLANK", "INSERT", "KEYBOARD", "LABEL", "ASSIGNLOCAL", "LOOK", "MRGCMND", "NESTDATA", "NESTFORM", "NESTMACRO",
    "NTOC", "ONCANCEL", "ONERROR", "PROMPT", "STATUSPROMPT", "STRLEN", "STRPOS", "SUBSTDATA", "SUBSTFORM", "SUBSTR", "SYSTEM", "TOLOWER", "TOUPPER", "VARIABLE", "WAIT", "WHILE", "POSTNET",
];

/// The command of a `DE` subgroup of a 6.x file, and whether it is the end of a pair.
pub fn wp6_code(sub: u8) -> Option<(&'static str, bool)> {
    let n62 = if sub >= 0x30 { WP6_PAIR.get((sub as usize - 0x30) / 2) } else { WP6_SINGLE.get(sub as usize) }?;
    Some((from62(n62)?, sub >= 0x30 && sub & 1 == 1))
}

/// The `DE` subgroup of a command in a 6.x file, and whether it has an end code.
pub fn wp6_sub(name: &str) -> Option<(u8, bool)> {
    // the 5.1 {KEYBOARD} has no parameter; 6.x writes it as KEYBOARD()
    let n62 = name62(name);
    if let Some(k) = WP6_PAIR.iter().position(|n| *n == n62) {
        return Some((0x30 + 2 * k as u8, true));
    }
    WP6_SINGLE.iter().position(|n| *n == n62).map(|k| (k as u8, false))
}

pub fn has_params(name: &str) -> bool {
    spec(name) != (0, false)
}

fn find_cmd(name: &str) -> Option<&'static CmdSpec> {
    COMMANDS.iter().chain(COMMANDS6).find(|c| c.0 == name)
}

fn spec(name: &str) -> (u8, bool) {
    find_cmd(name).map(|c| (c.1, c.2)).unwrap_or((0, false))
}

/// The 6.x name of a command (`END FIELD` → `ENDFIELD`, `CHAIN PRIMARY` → `CHAINFORM`).
pub fn name62(name: &str) -> String {
    match NAMES62.iter().find(|p| p.0 == name) {
        Some(p) => p.1.into(),
        None => name.replace(' ', ""),
    }
}

/// The command behind a 6.x name, as it stands in the stream.
pub fn from62(n62: &str) -> Option<&'static str> {
    if let Some(p) = NAMES62.iter().find(|p| p.1 == n62) {
        return Some(p.0);
    }
    // the 6.x MRGCMND(codes) is not the 5.1 pair of {MRG CMND} marks
    COMMANDS6.iter().chain(COMMANDS).find(|c| c.0.replace(' ', "") == n62).map(|c| c.0)
}

// ============================================================ display

thread_local! {
    /// Display of Merge Codes: 0 full, 1 as markers ("icons"), 2 hidden.
    static DISPLAY: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub fn display() -> u8 {
    DISPLAY.with(|d| d.get())
}

pub fn set_display(mode: u8) {
    DISPLAY.with(|d| d.set(mode.min(2)));
}

/// What the screen shows for an element of a document with merge codes.
pub mod role {
    /// as it is
    pub const TEXT: u8 = 0;
    /// a `~` between two parameters: `;` in the 6.x way
    pub const SEP: u8 = 1;
    /// the `~` that ends a command: `)`
    pub const CLOSE: u8 = 2;
    /// nothing (hidden codes; the `~` before the one that ends a list)
    pub const HIDE: u8 = 3;
    /// a merge code shown as a marker
    pub const ICON: u8 = 4;
}

/// The marker of a merge code ("Show Codes as Icons").
pub const ICON: char = '♦';

/// The role of every element, or `None` when all is shown as it is (no
/// merge codes, or the 5.1 way with full codes).
pub fn roles(els: &[El]) -> Option<Vec<u8>> {
    let (six, mode) = (crate::compat::is62("merge"), display());
    if (!six && mode == 0) || !els.iter().any(|e| matches!(e, El::Code(Code::Merge(_)))) {
        return None;
    }
    let mut r = vec![role::TEXT; els.len()];
    let mut i = 0;
    while i < els.len() {
        if matches!(els[i], El::Code(Code::Merge(_))) {
            i = mark_roles(els, i, &mut r, six, mode, 0, &mut vec![]);
        } else {
            i += 1;
        }
    }
    Some(r)
}

/// Marks the command at `at` and its parameters; returns the position behind it.
/// `owners`: (the `~` that ends a command, the command) of every command marked.
fn mark_roles(els: &[El], at: usize, r: &mut [u8], six: bool, mode: u8, depth: u32, owners: &mut Vec<(usize, usize)>) -> usize {
    let El::Code(Code::Merge(n)) = &els[at] else { return at + 1 };
    let (fixed, list) = spec(n);
    // the ends of the parameters; a command whose parameters do not end is left alone
    let mut ends = vec![];
    let mut pos = at + 1;
    let mut inner = vec![];
    loop {
        if ends.len() >= fixed as usize && !list {
            break;
        }
        let start = pos;
        while pos < els.len() && !matches!(els[pos], El::Ch('~')) {
            if matches!(els[pos], El::Code(Code::Merge(_))) && depth < 16 {
                inner.push(pos);
                let (f, l) = match &els[pos] {
                    El::Code(Code::Merge(m)) => spec(m),
                    _ => (0, false),
                };
                pos = scan_params(els, pos + 1, f, l).1.max(pos + 1);
            } else {
                pos += 1;
            }
            if pos - at > 4000 {
                return at + 1;
            }
        }
        if pos >= els.len() {
            return at + 1;
        }
        ends.push(pos);
        pos += 1;
        if ends.len() > fixed as usize && pos - 1 == start {
            break; // the empty parameter that ends a list
        }
    }
    if mode != 0 && depth == 0 {
        for x in r[at..pos].iter_mut() {
            *x = role::HIDE;
        }
        if mode == 1 {
            r[at] = role::ICON;
        }
        return pos;
    }
    if six {
        let last = ends.len().saturating_sub(1);
        if let Some(&e) = ends.last() {
            owners.push((e, at));
        }
        for (k, &e) in ends.iter().enumerate() {
            r[e] = if k == last {
                role::CLOSE
            } else if list && k + 1 == last && ends.len() > fixed as usize + 1 {
                role::HIDE
            } else {
                role::SEP
            };
        }
        for &p in &inner {
            mark_roles(els, p, r, six, mode, depth + 1, owners);
        }
    }
    pos
}

/// A piece of the stream as the screen shows it in the 6.x way
/// (`FIELD(name)`), for lists and tests.
#[cfg(test)]
pub fn text62(els: &[El]) -> String {
    let mut r = vec![role::TEXT; els.len()];
    let mut i = 0;
    while i < els.len() {
        i = if matches!(els[i], El::Code(Code::Merge(_))) { mark_roles(els, i, &mut r, true, 0, 0, &mut vec![]) } else { i + 1 };
    }
    let mut s = String::new();
    for (e, x) in els.iter().zip(&r) {
        match (e, *x) {
            (_, role::HIDE) => {}
            (_, role::SEP) => s.push(';'),
            (_, role::CLOSE) => s.push(')'),
            (El::Code(Code::Merge(n)), _) => s.push_str(&code_text(n, true)),
            (El::Ch(c), _) => s.push(*c),
            (El::Code(Code::HRt), _) => s.push('\n'),
            (El::Code(Code::HPg), _) => s.push('\u{c}'),
            (El::Code(Code::HardSpace), _) => s.push(' '),
            (El::Code(Code::Tab), _) => s.push('\t'),
            _ => {}
        }
    }
    s
}

// ================================================================ keys

/// Code + parameters as elements: `{NAME}p1~p2~`.
pub fn command_els(name: &str, params: &[String], list: bool) -> Vec<El> {
    let mut v = vec![El::Code(Code::Merge(name.into()))];
    for p in params {
        v.extend(p.chars().map(El::Ch));
        v.push(El::Ch('~'));
    }
    if list {
        v.push(El::Ch('~'));
    }
    match name {
        "END RECORD" => v.push(El::Code(Code::HPg)),
        "END FIELD" => v.push(El::Code(Code::HRt)),
        _ => {}
    }
    v
}

fn insert(wp: &mut Wp, els: Vec<El>) {
    wp.ed().insert_els(&els);
    wp.after_edit();
}

/// F9 End Field: `{END FIELD}[HRt]`.
pub fn end_field(wp: &mut Wp) {
    insert(wp, command_els("END FIELD", &[], false));
}

/// Ask for a command's parameters one by one, then insert it.
fn ask_params(name: &'static str, got: Vec<String>) -> Box<dyn Screen> {
    let (fixed, list) = spec(name);
    let prompts = find_cmd(name).map(|c| c.3).unwrap_or(&[]);
    let k = got.len();
    let label = if k < fixed as usize {
        prompts.get(k).copied().unwrap_or("Parameter:").to_string()
    } else {
        // list entries (empty entry ends the list)
        let extra = &prompts[(fixed as usize).min(prompts.len())..];
        let base = if extra.is_empty() { "Item" } else { extra[(k - fixed as usize) % extra.len()].trim_end_matches(':') };
        format!("{base} (Enter when done):")
    };
    Prompt::new(&label, "", move |wp, s| {
        let s = s?;
        let mut got = got;
        if k >= fixed as usize && s.is_empty() {
            insert(wp, command_els(name, &got, list));
            return None;
        }
        got.push(s);
        if got.len() >= fixed as usize && !list {
            insert(wp, command_els(name, &got, list));
            return None;
        }
        Some(ask_params(name, got))
    })
    // (5.1: Shift-F9 at the prompt as Enter, measured: {FIELD}~ goes in)
    .enter_on(Input::Func(Func::MergeCodes))
}

pub(crate) fn pick_command(wp: &mut Wp, name: &'static str) -> Next {
    let (fixed, list) = spec(name);
    if fixed == 0 && !list {
        insert(wp, command_els(name, &[], false));
        return None;
    }
    // (6.2 asks for all of them in one box)
    if crate::dlg::on() {
        return Some(merge62::param::ParamBox::new(name));
    }
    Some(ask_params(name, vec![]))
}

/// Shift-F9 Merge Codes.  The 5.1 menu line (7 to 9 are from 6.x); in
/// the 6.x interface the box of the document's kind (form, data, table).
pub fn merge_codes_menu(wp: &mut Wp) {
    if crate::dlg::on() {
        merge62::codes_box(wp);
        return;
    }
    wp.push(MenuLine::new(&["~Field", "~End Record", "~Input", "~Page Off", "~Next Record", "~More", "Field N~ames", "Data ~Table", "~Display of Codes"], |wp, k| match k {
        0 => pick_command(wp, "FIELD"),
        1 => pick_command(wp, "END RECORD"),
        2 => pick_command(wp, "INPUT"),
        3 => pick_command(wp, "PAGE OFF"),
        4 => pick_command(wp, "NEXT RECORD"),
        5 => Some(CommandList::new()),
        6 => Some(merge62::FieldNames::new(wp, false)),
        7 => Some(merge62::FieldNames::new(wp, true)),
        _ => Some(merge62::display_menu()),
    })
    .title62("Merge Codes")
    // (5.1: Shift-F9 again opens the list of all merge codes, as 6 More)
    .func_pick(Func::MergeCodes, 5));
}

/// The commands of 6.x with their parameters as its list shows them, and
/// what each does.
pub const LIST62: &[(&str, &str)] = &[
    ("ASSIGN(var;expr)", "Gives a variable a value"),
    ("ASSIGNLOCAL(var;expr)", "Gives a variable of this file a value"),
    ("BEEP", "Sounds the bell"),
    ("BREAK", "Leaves the loop"),
    ("CALL(label)", "Runs the part at a label, then comes back"),
    ("CANCELOFF", "Cancel does not stop the merge"),
    ("CANCELON", "Cancel stops the merge again"),
    ("CAPS(expr)", "The first letter of every word as a capital"),
    ("CASEOF(expr[;...;expr])", "One case of a SWITCH"),
    ("CHAINDATA(filename)", "Goes on with another data file at the end"),
    ("CHAINFORM(filename)", "Goes on with another form file at the end"),
    ("CHAINMACRO(macroname)", "Starts a macro when the merge has ended"),
    ("CHAR(var[;prompt][;title])", "Asks for one character"),
    ("CODES(merge codes)", "Commands laid out freely; the text between them is left out"),
    ("COMMENT(comment)", "A remark that is not merged"),
    ("CONTINUE", "Goes on with the next case of a SWITCH"),
    ("CTON(character)", "The number of a character"),
    ("DATE", "The date of the merge"),
    ("DEFAULT", "The case of a SWITCH for all other values"),
    ("DISPLAYSTOP", "Ends the display of the text that follows"),
    ("DOCUMENT(filename)", "Brings in a whole file"),
    ("ELSE", "The other branch of an IF"),
    ("EMBEDMACRO(macro statements)", "Macro commands inside the merge"),
    ("ENDFIELD", "The end of a field in a data file"),
    ("ENDFOR", "The end of a FORNEXT or FOREACH loop"),
    ("ENDIF", "The end of an IF"),
    ("ENDRECORD", "The end of a record in a data file"),
    ("ENDSWITCH", "The end of a SWITCH"),
    ("ENDWHILE", "The end of a WHILE loop"),
    ("FIELD(field)", "The contents of a field of the record"),
    ("FIELDNAMES(name1;...;nameN)", "Names the fields of a data file"),
    ("FIRSTCAP(expr)", "The first letter as a capital"),
    ("FOREACH(var;expr1;...;exprN)", "Repeats once for each value"),
    ("FORNEXT(var;start;stop[;step])", "Repeats while a number counts"),
    ("GETSTRING(var[;prompt][;title])", "Asks for text and keeps it in a variable"),
    ("GO(label)", "Goes on at a label"),
    ("IF(expr)", "What follows only when the expression is true"),
    ("IFBLANK(field)", "What follows only when the field is empty"),
    ("IFEXISTS(var)", "What follows only when the variable exists"),
    ("IFNOTBLANK(field)", "What follows only when the field is filled"),
    ("INSERT(text)", "Puts text into the merged document"),
    ("KEYBOARD([prompt])", "Stops so that text can be typed"),
    ("LABEL(label)", "A place GO and CALL can name"),
    ("LOOK(var)", "Looks whether a key was pressed"),
    ("MRGCMND(merge codes)", "Writes merge codes into the result unmerged"),
    ("NESTDATA(filename)", "Uses another data file, then comes back"),
    ("NESTFORM(filename)", "Uses another form file, then comes back"),
    ("NESTMACRO(macroname)", "Runs a macro, then comes back"),
    ("NEXT", "The next round of a loop"),
    ("NEXTRECORD", "Moves on to the next record"),
    ("NTOC(number)", "The character of a number"),
    ("ONCANCEL(action)", "What to do when Cancel is pressed"),
    ("ONERROR(action)", "What to do when an error happens"),
    ("PAGEOFF", "No page break between the records"),
    ("PAGEON", "A page break between the records again"),
    ("POSTNET(string)", "The postal bar code of a ZIP code"),
    ("PRINT", "Sends what is merged so far to the printer"),
    ("PROCESSOFF", "Ends PROCESSON"),
    ("PROCESSON", "Commands that are run even in a data file"),
    ("PROMPT(message)", "Shows a message"),
    ("QUIT", "Ends the merge; the rest of the form is still written"),
    ("RETURN", "Back to where CALL was"),
    ("RETURNCANCEL", "Back, as if Cancel had been pressed"),
    ("RETURNERROR", "Back, as if an error had happened"),
    ("REWRITE", "Redraws the screen"),
    ("STATUSPROMPT(message)", "Shows a message that stays"),
    ("STEPOFF", "Ends STEPON"),
    ("STEPON", "Runs the merge step by step"),
    ("STOP", "Ends the merge at once"),
    ("STRLEN(expr)", "The number of characters"),
    ("STRPOS(expr;subexpr)", "Where a piece of text starts in another"),
    ("SUBSTDATA(filename)", "Changes to another data file"),
    ("SUBSTFORM(filename)", "Changes to another form file"),
    ("SUBSTR(expr;start;length)", "A piece of a text"),
    ("SWITCH(expr)", "Chooses one of several cases"),
    ("SYSTEM(sysvar)", "A value the program keeps (date, record...)"),
    ("TOLOWER(expr)", "In small letters"),
    ("TOUPPER(expr)", "In capital letters"),
    ("VARIABLE(var)", "The value of a variable"),
    ("WAIT(10ths second)", "Waits"),
    ("WHILE(expr)", "Repeats while the expression is true"),
];

/// The template shown in the 5.1 command list, e.g. `{ASSIGN}var~expr~`.
fn template(c: &CmdSpec) -> String {
    let mut s = format!("{{{}}}", c.0);
    for p in c.3.iter().take(c.1 as usize) {
        s.push_str(&p.trim_end_matches(':').to_lowercase().replace(' ', ""));
        s.push('~');
    }
    if c.2 {
        s.push_str("…~~");
    }
    s
}

/// The list of all merge commands (5.1: Shift-F9, 6 More; 6.x: Shift-F9
/// twice), name search by typing.  With merge codes written the 6.x way
/// it is the list of 6.x.
pub(crate) struct CommandList {
    /// what the list shows, the command in the stream, what it does
    entries: Vec<(String, &'static str, &'static str)>,
    sel: usize,
    top: usize,
    search: String,
}

impl CommandList {
    const HEIGHT: usize = 16;
    pub(crate) fn new() -> Box<dyn Screen> {
        let entries: Vec<(String, &'static str, &'static str)> = if crate::compat::is62("merge") {
            LIST62.iter().filter_map(|(t, d)| Some((t.to_string(), from62(t.split('(').next().unwrap_or(t))?, *d))).collect()
        } else {
            let six = if crate::dlg::extras() { COMMANDS6 } else { &[] };
            COMMANDS.iter().chain(six).map(|c| (template(c), c.0, "")).collect()
        };
        Box::new(CommandList { entries, sel: 0, top: 0, search: String::new() })
    }
    fn fix_top(&mut self) {
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + Self::HEIGHT {
            self.top = self.sel + 1 - Self::HEIGHT;
        }
    }
}

impl Screen for CommandList {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let n = self.entries.len();
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n - 1),
            Input::Func(Func::PgUp) | Input::Func(Func::ScreenUp) => self.sel = self.sel.saturating_sub(Self::HEIGHT),
            Input::Func(Func::PgDn) | Input::Func(Func::ScreenDown) => self.sel = (self.sel + Self::HEIGHT).min(n - 1),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = n - 1,
            Input::Func(Func::Backspace) => {
                self.search.pop();
            }
            Input::Char(c) => {
                self.search.push(c.to_ascii_uppercase());
                let name = |e: &(String, &str, &str)| e.0.trim_start_matches('{').replace('}', "(");
                if let Some(k) = self.entries.iter().position(|x| name(x).starts_with(&self.search)) {
                    self.sel = k;
                }
            }
            Input::Func(Func::Enter) | Input::Func(Func::SearchFwd) => {
                let name = self.entries[self.sel].1;
                return match pick_command(wp, name) {
                    Some(s) => Outcome::Replace(s),
                    None => Outcome::Close,
                };
            }
            // (6.2: F7 is Select, measured)
            Input::Func(Func::Exit) if crate::dlg::on() => return self.input(wp, &Input::Func(Func::Enter)),
            Input::Func(Func::Cancel) | Input::Func(Func::Exit) | Input::Func(Func::Esc) => return Outcome::Close,
            _ => {}
        }
        self.fix_top();
        Outcome::Keep
    }

    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.entries.len() - 1);
        if double {
            return self.input(wp, &Input::Func(Func::Enter));
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxes = crate::dlg::on();
        let st = if boxes { crate::dlg::BOX } else { wp.theme.normal };
        let (w, h) = (48usize.min(g.cols), Self::HEIGHT);
        let c0 = if boxes { 3.min(g.cols - w) } else { g.cols - w - 2 };
        let r0 = 1usize;
        if boxes {
            crate::dlg::frame(g, c0, r0, w, h + 4, "All Merge Codes");
        } else {
            for r in r0..r0 + h + 4 {
                g.fill_row(r, c0, c0 + w, ' ', st);
                g.put(c0, r, '║', st);
                g.put(c0 + w - 1, r, '║', st);
            }
            for (r, l, rr) in [(r0, '╔', '╗'), (r0 + h + 3, '╚', '╝')] {
                g.fill_row(r, c0, c0 + w, '═', st);
                g.put(c0, r, l, st);
                g.put(c0 + w - 1, r, rr, st);
            }
        }
        for k in 0..h {
            let r = r0 + 1 + k;
            if let Some(e) = self.entries.get(self.top + k) {
                let t: String = e.0.chars().take(w - 4).collect();
                let s = if self.top + k != self.sel {
                    st
                } else if boxes {
                    crate::dlg::SEL
                } else {
                    wp.theme.block
                };
                g.fill_row(r, c0 + 1, c0 + w - 1, ' ', s);
                g.text(c0 + 2, r, &t, s);
                wp.hit(r, c0 + 1, c0 + w - 1, HitAction::Select(self.top + k));
            }
        }
        g.fill_row(r0 + h + 1, c0 + 1, c0 + w - 1, '─', st);
        let what = self.entries.get(self.sel).map(|e| e.2).unwrap_or("");
        if what.is_empty() {
            g.text(c0 + w - 16, r0 + h + 2, "(Name Search)", st);
        } else {
            g.text(c0 + 2, r0 + h + 2, &what.chars().take(w - 4).collect::<String>(), st);
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        let c = g.text(0, row, "Select a merge command; Enter to insert: ", wp.strong());
        g.text(c, row, &self.search, wp.strong());
        g.cursor = Some((c + self.search.chars().count(), row));
    }
}

/// Ctrl-F9, 3: old merge codes and merge commands typed as text become merge codes.
fn convert_old(wp: &mut Wp) -> Next {
    let e = wp.ed();
    let merge = |els: &[El]| els.iter().filter(|e| matches!(e, El::Code(Code::Merge(_)))).count();
    let els = parse62(&convert_codes(&e.doc.els), true);
    let n = merge(&els) - merge(&e.doc.els);
    if n > 0 {
        e.set_els(els);
    }
    wp.after_edit();
    wp.flash(&match n {
        0 => "No old merge codes found".to_string(),
        1 => "1 merge code converted".to_string(),
        n => format!("{n} merge codes converted"),
    });
    None
}

/// The 5.1 line of Ctrl-F9 with one more key: R, the Run Merge screen of 6.x.
struct MergeSortLine(Box<MenuLine>);

impl Screen for MergeSortLine {
    fn kind(&self) -> crate::ui::ScreenKind {
        self.0.kind()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            // (Ctrl-F9 once more leaves the line, as in 5.1)
            Input::Char('r' | 'R') => Outcome::Replace(merge62::run_box(wp)),
            _ => self.0.input(wp, i),
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.0.draw(wp, g)
    }
}

/// Ctrl-F9 Merge/Sort (with Block on: sort the block).
pub fn merge_sort_menu(wp: &mut Wp) {
    if wp.ed_ref().block_anchor.is_some() {
        crate::sort::open_block(wp);
        return;
    }
    let boxes = crate::dlg::on();
    let m = MenuLine::new(&["~Merge", "~Sort", "~Convert Old Merge Codes"], move |wp, k| match k {
        // the 6.x interface: the Run Merge box
        0 if boxes => Some(merge62::run_box(wp)),
        0 => Some(crate::fileprompt::FilePrompt::new(Prompt::new("Primary file:", "", |_wp, s| {
            let prim = s?;
            Some(crate::fileprompt::FilePrompt::new(Prompt::new("Secondary file:", "", move |wp, s| {
                let sec = s?;
                start_merge(wp, prim.trim(), sec.trim())
            }), "merge_data") as Box<dyn Screen>)
        }), "merge_form") as Box<dyn Screen>),
        1 => crate::sort::open_prompts(wp),
        _ => convert_old(wp),
    })
    .title62("Merge/Sort")
    .keys62("12 ");
    if boxes || !crate::dlg::extras() {
        wp.push(m);
    } else {
        wp.push(Box::new(MergeSortLine(m.prefix_menu("R ~Run Merge; "))));
    }
}

// ============================================================ secondary data

/// Field names + records (each a list of fields).
#[derive(Clone, Debug, Default)]
pub struct Data {
    pub names: Vec<String>,
    pub records: Vec<Vec<Vec<El>>>,
}

impl Data {
    /// Field by name (case-insensitive) or 1-based number.  `Some(empty)`
    /// for an existing but empty field.
    pub fn field(&self, rec: usize, name: &str) -> Option<&[El]> {
        let r = self.records.get(rec)?;
        let n = name.trim();
        let k = match self.names.iter().position(|x| x.trim().eq_ignore_ascii_case(n)) {
            Some(k) => k,
            None => n.parse::<usize>().ok().filter(|k| *k >= 1)? - 1,
        };
        Some(r.get(k).map(|v| v.as_slice()).unwrap_or(&[]))
    }

    /// A table (first row = field names) as merge data.
    pub fn from_rows(rows: Vec<Vec<String>>) -> Data {
        let mut it = rows.into_iter();
        let names = it.next().unwrap_or_default().into_iter().map(|s| s.trim().to_string()).collect();
        let records = it
            .filter(|r| r.iter().any(|c| !c.trim().is_empty()))
            .map(|r| r.into_iter().map(|c| Document::from_text(&c).els).collect())
            .collect();
        Data { names, records }
    }
}

impl Data {
    /// A data table file (6.x): the first table of the document; its
    /// first row holds the field names, every further row is a record.
    pub fn from_table(els: &[El]) -> Option<Data> {
        let def = els.iter().position(|e| matches!(e, El::Code(Code::TblDef { .. })))?;
        let t = crate::tables::parse(els, def)?;
        let cell = |r: usize, c: usize| {
            let (a, b) = t.cell_range(els, r, c);
            let mut v: Vec<El> = els[a..b].iter().filter(|e| !matches!(e, El::Code(Code::CellFmt(_)))).cloned().collect();
            while matches!(v.last(), Some(El::Code(Code::HRt))) {
                v.pop();
            }
            v
        };
        let mut d = Data::default();
        for r in 0..t.rows.len() {
            let row: Vec<Vec<El>> = (0..t.rows[r].len()).map(|c| cell(r, c)).collect();
            if r == 0 {
                d.names = row.iter().map(|c| plain(c).trim().to_string()).collect();
            } else if row.iter().any(|c| !plain(c).trim().is_empty()) {
                d.records.push(row);
            }
        }
        Some(d)
    }

    /// The field names, or `1`, `2`, … for a file without names.
    pub fn field_list(&self) -> Vec<String> {
        if !self.names.is_empty() {
            return self.names.clone();
        }
        let n = self.records.iter().map(|r| r.len()).max().unwrap_or(0);
        (1..=n).map(|k| k.to_string()).collect()
    }

    /// A field of a record as plain text.
    pub fn text(&self, rec: usize, name: &str) -> String {
        self.field(rec, name).map(plain).unwrap_or_default()
    }
}

/// Merge data of a document: records with END FIELD / END RECORD, or a data table.
pub fn data_of(els: &[El]) -> Data {
    let els = parse62(&convert_codes(els), false);
    if !els.iter().any(|e| is_cmd(e, "END FIELD") || is_cmd(e, "END RECORD")) {
        if let Some(d) = Data::from_table(&els) {
            return d;
        }
    }
    parse_secondary(&els)
}

fn is_cmd(e: &El, name: &str) -> bool {
    matches!(e, El::Code(Code::Merge(n)) if n == name)
}

/// Parse a WP secondary merge file.
pub fn parse_secondary(els: &[El]) -> Data {
    let mut d = Data::default();
    let n = els.len();
    let mut i = 0;
    // {FIELD NAMES}a~b~~{END RECORD}
    while i < n && matches!(els[i], El::Code(Code::HRt) | El::Ch(' ')) {
        i += 1;
    }
    if i < n && is_cmd(&els[i], "FIELD NAMES") {
        let (ps, next) = scan_params(els, i + 1, 0, true);
        d.names = ps.iter().map(|p| plain(p)).collect();
        i = next;
        while i < n && !is_cmd(&els[i], "END RECORD") && !matches!(els[i], El::Ch(c) if !c.is_whitespace()) {
            i += 1;
        }
        if i < n && is_cmd(&els[i], "END RECORD") {
            i += 1;
        }
        while i < n && matches!(els[i], El::Code(Code::HPg | Code::HRt)) {
            i += 1;
        }
    }
    let mut rec: Vec<Vec<El>> = vec![];
    let mut field: Vec<El> = vec![];
    while i < n {
        if is_cmd(&els[i], "END FIELD") {
            rec.push(std::mem::take(&mut field));
            i += 1;
            if matches!(els.get(i), Some(El::Code(Code::HRt))) {
                i += 1;
            }
            continue;
        }
        if is_cmd(&els[i], "END RECORD") {
            if !field.iter().all(|e| matches!(e, El::Code(Code::HRt))) {
                rec.push(std::mem::take(&mut field));
            }
            field.clear();
            d.records.push(std::mem::take(&mut rec));
            i += 1;
            while i < n && matches!(els[i], El::Code(Code::HPg | Code::HRt)) {
                i += 1;
            }
            continue;
        }
        field.push(els[i].clone());
        i += 1;
    }
    // (format codes behind the last record are no record)
    if !rec.is_empty() || field.iter().any(|e| matches!(e, El::Ch(c) if !c.is_whitespace())) {
        if !field.is_empty() {
            rec.push(field);
        }
        d.records.push(rec);
    }
    d
}

/// CSV / TSV text → rows.  Delimiter: tab if the first line has one, else
/// `;` (German Excel) if it has more `;` than `,`, else `,`.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    // Setup, Environment, Delimited Text Options
    if let Some(rows) = crate::envx::rows(text) {
        return rows;
    }
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().next().unwrap_or("");
    let delim = if first.contains('\t') {
        '\t'
    } else if first.matches(';').count() > first.matches(',').count() {
        ';'
    } else {
        ','
    };
    let mut rows = vec![];
    let mut row = vec![];
    let mut cell = String::new();
    let mut q = false;
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        if q {
            if c == '"' {
                if it.peek() == Some(&'"') {
                    cell.push('"');
                    it.next();
                } else {
                    q = false;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() => q = true,
            c if c == delim => row.push(std::mem::take(&mut cell)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// Load merge data: CSV/TSV, .xlsx, or any document (WP records).
pub fn load_data(p: &Path) -> Result<Data, String> {
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "csv" | "tsv" | "tab" => {
            let b = std::fs::read(p).map_err(|e| e.to_string())?;
            Ok(Data::from_rows(parse_csv(&crate::fileio::decode_text(&b))))
        }
        "xlsx" | "xlsm" => Ok(Data::from_rows(crate::sheet::read_range(p, "")?)),
        // Lotus 1-2-3, Quattro Pro, Excel .xls, DIF, SYLK
        _ if std::fs::read(p).is_ok_and(|b| crate::sheetbook::probe(&b)) => Ok(Data::from_rows(crate::sheet::read_range(p, "")?)),
        _ => {
            let d = crate::fileio::load(p).map_err(|e| e.to_string())?;
            let els = convert_codes(&d.els);
            if !els.iter().any(|e| is_cmd(e, "END FIELD") || is_cmd(e, "END RECORD")) && ext == "txt" && !d.plain_text(0, d.len()).contains("ENDFIELD") {
                return Ok(Data::from_rows(parse_csv(&d.plain_text(0, d.len()))));
            }
            Ok(data_of(&els))
        }
    }
}

// ============================================================ conversion

/// Turn text placeholders `{FIELD}` (e.g. from a document saved to Word)
/// and WP 5.0 merge codes (`^F1^`, `^R`, `^E` …) into merge codes.
pub fn convert_codes(els: &[El]) -> Vec<El> {
    let mut out = Vec::with_capacity(els.len());
    let mut i = 0;
    while i < els.len() {
        if let El::Ch('{') = els[i] {
            let mut name = String::new();
            let mut j = i + 1;
            while j < els.len() && j < i + 20 {
                match els[j] {
                    El::Ch('}') => break,
                    El::Ch(c) => name.push(c),
                    _ => break,
                }
                j += 1;
            }
            if matches!(els.get(j), Some(El::Ch('}'))) && COMMANDS.iter().any(|c| c.0 == name) {
                out.push(El::Code(Code::Merge(name)));
                i = j + 1;
                continue;
            }
        }
        if let El::Code(Code::Unknown { name, .. }) = &els[i] {
            if let Some(x) = name.strip_prefix("Mrg:^").and_then(|x| x.chars().next()) {
                let (cmd, close) = match x {
                    'C' => ("KEYBOARD", None),
                    'D' => ("DATE", None),
                    'E' => ("END RECORD", None),
                    'F' => ("FIELD", Some('^')),
                    'G' => ("CHAIN MACRO", Some('G')),
                    'N' => ("NEXT RECORD", None),
                    'O' => ("STATUS PROMPT", Some('O')),
                    'P' => ("SUBST PRIMARY", Some('P')),
                    'Q' => ("QUIT", None),
                    'R' => ("END FIELD", None),
                    'S' => ("SUBST SECONDARY", Some('S')),
                    'T' => ("PRINT", None),
                    'U' => ("REWRITE", None),
                    'V' => ("MRG CMND", None),
                    _ => ("", None),
                };
                if !cmd.is_empty() {
                    out.push(El::Code(Code::Merge(cmd.into())));
                    i += 1;
                    if let Some(cl) = close {
                        // parameter up to the closing ^ / same code → `~`
                        while i < els.len() {
                            let end = match &els[i] {
                                El::Ch('^') if cl == '^' => true,
                                El::Code(Code::Unknown { name, .. }) => name == &format!("Mrg:^{cl}"),
                                _ => false,
                            };
                            if end {
                                i += 1;
                                break;
                            }
                            out.push(els[i].clone());
                            i += 1;
                        }
                        out.push(El::Ch('~'));
                    }
                    continue;
                }
            }
        }
        out.push(els[i].clone());
        i += 1;
    }
    out
}

/// Commands of 6.x typed as text become merge codes: `FIELD(name)`,
/// `IFNOTBLANK(city)…ENDIF`, `ENDFIELD`.  A name must be in capitals and
/// stand alone; a command with parameters needs its parentheses.  Words
/// that are also plain English (DATE, ELSE, PRINT…) count only in a text
/// that has another, unmistakable command.  `always` = the user asked
/// for the conversion; otherwise only a text with `FIELD(` or the codes
/// of a data file is touched.
pub fn parse62(els: &[El], always: bool) -> Vec<El> {
    const PLAIN: [&str; 14] = ["DATE", "ELSE", "PRINT", "QUIT", "STOP", "NEXT", "BREAK", "RETURN", "DEFAULT", "CONTINUE", "BEEP", "REWRITE", "INSERT", "CODES"];
    // a command name at `i`: capitals that are, or start with, a 6.x name
    // (`ENDIFPAGEOFF` is two commands, `smithENDFIELD` ends a field); the
    // capitals as a whole must be made of command names
    let word_at = |i: usize| -> Option<(String, usize)> {
        let mut start = i;
        while start > 0 && matches!(els[start - 1], El::Ch(c) if c.is_ascii_uppercase()) {
            start -= 1;
        }
        let mut run = String::new();
        let mut j = start;
        while let Some(El::Ch(c)) = els.get(j) {
            if !c.is_ascii_uppercase() || run.len() > 60 {
                break;
            }
            run.push(*c);
            j += 1;
        }
        // capitals among digits are part numbers and the like (`A4STOP7`),
        // not commands; but a field often ends in a digit (`84601ENDFIELD`)
        let ends = matches!(run.as_str(), "ENDFIELD" | "ENDRECORD" | "ENDFIELDENDRECORD");
        if matches!(els.get(j), Some(El::Ch(c)) if c.is_ascii_digit()) || (!ends && start > 0 && matches!(els[start - 1], El::Ch(c) if c.is_ascii_digit())) {
            return None;
        }
        // split the run into names, the longest first; `i` must start one
        fn split(run: &str, at: usize, want: usize, last_paren: bool) -> Option<usize> {
            if at == run.len() {
                return None;
            }
            let mut lens: Vec<usize> = (2..=run.len() - at).filter(|l| from62(&run[at..at + l]).is_some()).collect();
            lens.reverse();
            for l in lens {
                let end = at + l;
                let whole = end == run.len() || rest_ok(run, end);
                if !whole {
                    continue;
                }
                // a command with parameters can only be the last of the run (its parenthesis follows)
                let c = from62(&run[at..end]).unwrap();
                if spec(c) != (0, false) && !(end == run.len() && last_paren) {
                    continue;
                }
                if at == want {
                    return Some(l);
                }
                if at < want {
                    if let Some(x) = split(run, end, want, last_paren) {
                        return Some(x);
                    }
                }
            }
            None
        }
        fn rest_ok(run: &str, at: usize) -> bool {
            at == run.len() || (2..=run.len() - at).any(|l| from62(&run[at..at + l]).is_some() && rest_ok(run, at + l))
        }
        let paren = matches!(els.get(j), Some(El::Ch('(')));
        let l = split(&run, 0, i - start, paren).or_else(|| {
            // `ELSENo city`: the last capital starts a word of the text
            let word = matches!(els.get(j), Some(El::Ch(c)) if c.is_lowercase()) && run.len() > 2 && i - start < run.len() - 1;
            word.then(|| split(&run[..run.len() - 1], 0, i - start, false)).flatten()
        })?;
        Some((run[i - start..i - start + l].to_string(), i + l))
    };
    // is there an unmistakable command at all?
    let sure = (0..els.len()).any(|i| {
        word_at(i).is_some_and(|(n, j)| match n.as_str() {
            "FIELD" | "FIELDNAMES" => matches!(els.get(j), Some(El::Ch('('))),
            "ENDFIELD" | "ENDRECORD" => true,
            _ => always && !PLAIN.contains(&n.as_str()) && from62(&n).is_some_and(|c| spec(c) == (0, false) || matches!(els.get(j), Some(El::Ch('(')))),
        })
    });
    if !sure {
        return els.to_vec();
    }
    fn conv(els: &[El], word_at: &dyn Fn(usize) -> Option<(String, usize)>, from: usize, close: bool, out: &mut Vec<El>, cmd: Option<(u8, bool)>) -> usize {
        // inside the parentheses of a command: `;` ends a parameter, `)` the command
        let mut i = from;
        let mut seps = 0u8;
        let mut depth = 0;
        let mut quote = false;
        while i < els.len() {
            if close {
                match els[i] {
                    El::Ch('"') => quote = !quote,
                    El::Ch('(') if !quote => depth += 1,
                    El::Ch(')') if !quote && depth > 0 => depth -= 1,
                    El::Ch(')') if !quote => {
                        let (fixed, list) = cmd.unwrap_or((1, false));
                        out.push(El::Ch('~'));
                        for _ in seps + 1..fixed {
                            out.push(El::Ch('~'));
                        }
                        if list {
                            out.push(El::Ch('~'));
                        }
                        return i + 1;
                    }
                    El::Ch(';') if !quote && depth == 0 => {
                        let (fixed, list) = cmd.unwrap_or((1, false));
                        if list || seps + 1 < fixed {
                            seps += 1;
                            out.push(El::Ch('~'));
                            i += 1;
                            continue;
                        }
                    }
                    _ => {}
                }
            }
            if let Some((n, j)) = word_at(i) {
                if let Some(c) = from62(&n) {
                    let sp = spec(c);
                    let paren = matches!(els.get(j), Some(El::Ch('(')));
                    if sp == (0, false) && !(c == "KEYBOARD" && paren) {
                        out.push(El::Code(Code::Merge(c.into())));
                        i = j;
                        continue;
                    }
                    if paren {
                        out.push(El::Code(Code::Merge(c.into())));
                        i = conv(els, word_at, j + 1, true, out, Some(sp));
                        continue;
                    }
                }
                out.extend_from_slice(&els[i..j]);
                i = j;
                continue;
            }
            out.push(els[i].clone());
            i += 1;
        }
        i
    }
    let mut out = Vec::with_capacity(els.len());
    conv(els, &word_at, 0, false, &mut out, None);
    out
}

/// What a 6.x file holds becomes the stream's form.  The reader gives a
/// command with parameters as `Merge(name)` … `Merge("\u{1}")` (its end)
/// with `;` between the parameters.
pub fn from_pairs(els: Vec<El>) -> Vec<El> {
    if !els.iter().any(|e| matches!(e, El::Code(Code::Merge(n)) if n.starts_with('\u{1}'))) {
        return els;
    }
    let mut out = Vec::with_capacity(els.len());
    // open commands: (fixed, list, separators seen)
    let mut open: Vec<(u8, bool, u8)> = vec![];
    for e in els {
        match &e {
            El::Code(Code::Merge(n)) if n.starts_with('\u{1}') => {
                if let Some((fixed, list, seps)) = open.pop() {
                    out.push(El::Ch('~'));
                    for _ in seps + 1..fixed {
                        out.push(El::Ch('~'));
                    }
                    if list {
                        out.push(El::Ch('~'));
                    }
                }
            }
            El::Code(Code::Merge(n)) => {
                let (f, l) = spec(n);
                if f > 0 || l {
                    open.push((f, l, 0));
                }
                out.push(e);
            }
            El::Ch(';') => match open.last_mut() {
                Some((fixed, list, seps)) if *list || *seps + 1 < *fixed => {
                    *seps += 1;
                    out.push(El::Ch('~'));
                }
                _ => out.push(e),
            },
            _ => out.push(e),
        }
    }
    out
}

/// The stream's form as a 6.x file holds it (the reverse of
/// `from_pairs`): `Merge(name)`, the parameters with `;` between them,
/// `Merge("\u{1}name")` for the end, `Merge("\u{2}")` for a command
/// that is not complete.  `None`: no merge codes.
pub fn to_pairs(els: &[El]) -> Option<Vec<El>> {
    if !els.iter().any(|e| matches!(e, El::Code(Code::Merge(_)))) {
        return None;
    }
    let mut r = vec![role::TEXT; els.len()];
    let mut owners = vec![];
    let mut i = 0;
    while i < els.len() {
        i = if matches!(els[i], El::Code(Code::Merge(_))) { mark_roles(els, i, &mut r, true, 0, 0, &mut owners) } else { i + 1 };
    }
    let owner: HashMap<usize, usize> = owners.into_iter().collect();
    let closed: std::collections::HashSet<usize> = owner.values().copied().collect();
    let mut out = Vec::with_capacity(els.len());
    for (k, e) in els.iter().enumerate() {
        match r[k] {
            role::HIDE => {}
            role::SEP => out.push(El::Ch(';')),
            role::CLOSE => {
                if let Some(El::Code(Code::Merge(n))) = owner.get(&k).map(|c| &els[*c]) {
                    out.push(El::Code(Code::Merge(format!("\u{1}{n}"))));
                }
            }
            // a command whose parameters do not end cannot be written: `\u{2}`
            _ if matches!(e, El::Code(Code::Merge(n)) if has_params(n)) && !closed.contains(&k) => out.push(El::Code(Code::Merge("\u{2}".into()))),
            _ => out.push(e.clone()),
        }
    }
    Some(out)
}

// ============================================================ engine

/// A form as the engine runs it: old codes and commands typed as text are merge codes.
pub fn prep(els: &[El]) -> Vec<El> {
    parse62(&convert_codes(els), false)
}

fn plain(els: &[El]) -> String {
    let mut s = String::new();
    for e in els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HardSpace) => s.push(' '),
            El::Code(Code::HRt) => s.push('\n'),
            El::Code(Code::Tab) => s.push('\t'),
            _ => {}
        }
    }
    s
}

/// Parameters starting at `pos`: `fixed` of them, then (if `list`) more
/// until an empty one (`~~`).  Nested commands' own parameters are part of
/// the enclosing parameter.  Returns (parameters, position after).
pub fn scan_params(els: &[El], mut pos: usize, fixed: u8, list: bool) -> (Vec<Vec<El>>, usize) {
    let mut ps = vec![];
    loop {
        if ps.len() >= fixed as usize && !list {
            break;
        }
        if pos >= els.len() {
            break;
        }
        let start = pos;
        while pos < els.len() {
            match &els[pos] {
                El::Ch('~') => break,
                El::Code(Code::Merge(n)) => {
                    let (f, l) = spec(n);
                    let (_, next) = scan_params(els, pos + 1, f, l);
                    pos = next;
                }
                _ => pos += 1,
            }
        }
        let p = els[start..pos.min(els.len())].to_vec();
        pos += 1; // the ~
        if ps.len() >= fixed as usize && p.is_empty() {
            break; // ~~ ends a list
        }
        ps.push(p);
    }
    (ps, pos.min(els.len()))
}

/// A value in a merge expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    N(i64),
    S(String),
}

impl Val {
    fn text(&self) -> String {
        match self {
            Val::N(n) => n.to_string(),
            Val::S(s) => s.clone(),
        }
    }
    fn num(&self) -> i64 {
        match self {
            Val::N(n) => *n,
            Val::S(s) => s.trim().parse().unwrap_or(0),
        }
    }
    fn truthy(&self) -> bool {
        match self {
            Val::N(n) => *n != 0,
            Val::S(s) => s.trim().parse::<i64>().map(|n| n != 0).unwrap_or(!s.trim().is_empty()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    V(Val),
    Op(&'static str),
}

fn lex(s: &str) -> Vec<Tok> {
    const OPS: [&str; 17] = ["!=", "<>", "<=", ">=", "=", "<", ">", "+", "-", "*", "/", "%", "&", "|", "!", "(", ")"];
    let cs: Vec<char> = s.chars().collect();
    let mut t = vec![];
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '"' {
            let mut v = String::new();
            i += 1;
            while i < cs.len() && cs[i] != '"' {
                v.push(cs[i]);
                i += 1;
            }
            i += 1;
            t.push(Tok::V(Val::S(v)));
        } else if c.is_ascii_digit() {
            let mut v = 0i64;
            while i < cs.len() && cs[i].is_ascii_digit() {
                v = v.saturating_mul(10).saturating_add(cs[i] as i64 - 48);
                i += 1;
            }
            // a decimal part (integer arithmetic, as in WP) is dropped
            if i + 1 < cs.len() && (cs[i] == ',' || cs[i] == '.') && cs[i + 1].is_ascii_digit() {
                i += 1;
                while i < cs.len() && cs[i].is_ascii_digit() {
                    i += 1;
                }
            }
            t.push(Tok::V(Val::N(v)));
        } else if let Some(op) = OPS.iter().find(|o| cs[i..].iter().take(o.len()).copied().eq(o.chars())) {
            t.push(Tok::Op(op));
            i += op.len();
        } else {
            let mut v = String::new();
            while i < cs.len() && !cs[i].is_whitespace() && !"=<>+-*/%&|!()\"".contains(cs[i]) {
                v.push(cs[i]);
                i += 1;
            }
            t.push(match v.as_str() {
                // the word operators of 6.x
                "AND" => Tok::Op("&"),
                "OR" => Tok::Op("|"),
                "NOT" => Tok::Op("NOT"),
                "XOR" => Tok::Op("^"),
                _ => Tok::V(Val::S(v)),
            });
        }
    }
    t
}

struct Ex {
    t: Vec<Tok>,
    i: usize,
}

impl Ex {
    fn take(&mut self, ops: &[&'static str]) -> Option<&'static str> {
        if let Some(Tok::Op(o)) = self.t.get(self.i) {
            if ops.contains(o) {
                self.i += 1;
                return Some(o);
            }
        }
        None
    }
    fn or(&mut self) -> Val {
        let mut a = self.and();
        while let Some(op) = self.take(&["|", "^"]) {
            let b = self.and();
            a = Val::N(if op == "|" { a.num() | b.num() } else { a.num() ^ b.num() });
        }
        a
    }
    fn and(&mut self) -> Val {
        let mut a = self.not();
        while self.take(&["&"]).is_some() {
            let b = self.not();
            a = Val::N(a.num() & b.num());
        }
        a
    }
    /// The word NOT of 6.x: of the whole comparison that follows.
    fn not(&mut self) -> Val {
        if self.take(&["NOT"]).is_some() {
            return Val::N(if self.not().truthy() { 0 } else { -1 });
        }
        self.cmp()
    }
    fn cmp(&mut self) -> Val {
        let mut a = self.add();
        while let Some(op) = self.take(&["=", "!=", "<>", "<", ">", "<=", ">="]) {
            let b = self.add();
            let ord = match (&a, &b) {
                (Val::N(x), Val::N(y)) => x.cmp(y),
                _ => a.text().to_lowercase().cmp(&b.text().to_lowercase()),
            };
            use std::cmp::Ordering::*;
            let r = match op {
                "=" => ord == Equal,
                "!=" | "<>" => ord != Equal,
                "<" => ord == Less,
                ">" => ord == Greater,
                "<=" => ord != Greater,
                _ => ord != Less,
            };
            a = Val::N(if r { -1 } else { 0 });
        }
        a
    }
    fn add(&mut self) -> Val {
        let mut a = self.mul();
        while let Some(op) = self.take(&["+", "-"]) {
            let b = self.mul();
            a = Val::N(if op == "+" { a.num().wrapping_add(b.num()) } else { a.num().wrapping_sub(b.num()) });
        }
        a
    }
    fn mul(&mut self) -> Val {
        let mut a = self.unary();
        while let Some(op) = self.take(&["*", "/", "%"]) {
            let b = self.unary().num();
            let x = a.num();
            a = Val::N(match op {
                "*" => x.wrapping_mul(b),
                "/" => x.checked_div(b).unwrap_or(0),
                _ => x.checked_rem(b).unwrap_or(0),
            });
        }
        a
    }
    fn unary(&mut self) -> Val {
        match self.take(&["-", "!", "+"]) {
            Some("-") => Val::N(self.unary().num().wrapping_neg()),
            Some("!") => Val::N(!self.unary().num()),
            Some(_) => Val::N(self.unary().num()),
            None => self.primary(),
        }
    }
    fn primary(&mut self) -> Val {
        match self.t.get(self.i).cloned() {
            Some(Tok::V(v)) => {
                self.i += 1;
                v
            }
            Some(Tok::Op("(")) => {
                self.i += 1;
                let v = self.or();
                self.take(&[")"]);
                v
            }
            _ => Val::S(String::new()),
        }
    }
}

/// Evaluate a merge expression (integers, `+ - * / %`, `& | !`,
/// comparisons give -1/0; text compares case-insensitively).
pub fn eval(s: &str) -> Val {
    let t = lex(s);
    if t.len() == 1 {
        if let Tok::V(v) = &t[0] {
            return v.clone();
        }
    }
    let mut e = Ex { t, i: 0 };
    let v = e.or();
    if e.i < e.t.len() { Val::S(s.trim().to_string()) } else { v }
}

/// The choices of the Run Merge box that change what the engine writes.
#[derive(Clone, Debug, PartialEq)]
pub struct Opts {
    /// a page break between the merged records (PAGE OFF takes it away for one record)
    pub page_break: bool,
    /// a line that holds only an empty field is left out (as `{FIELD}name?~` does)
    pub remove_blank: bool,
}

impl Default for Opts {
    fn default() -> Self {
        Opts { page_break: true, remove_blank: false }
    }
}

/// Which records of the data file are merged (Data Record Selection).
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Select {
    #[default]
    All,
    /// one flag per record
    Marked(Vec<bool>),
    /// first and last record, counted from 1; 0 = from the start / to the end
    Range(usize, usize),
}

/// Define Conditions: up to three fields (the columns) and four
/// conditions (the rows).  A record is taken when it meets every filled
/// cell of one row.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Conds {
    pub fields: [String; 3],
    pub rows: [[String; 3]; 4],
}

impl Conds {
    pub fn is_empty(&self) -> bool {
        self.rows.iter().all(|r| r.iter().zip(&self.fields).all(|(c, f)| c.trim().is_empty() || f.trim().is_empty()))
    }

    pub fn takes(&self, d: &Data, rec: usize) -> bool {
        if self.is_empty() {
            return true;
        }
        self.rows.iter().any(|row| {
            let mut any = false;
            let all = row.iter().zip(&self.fields).all(|(c, f)| {
                if c.trim().is_empty() || f.trim().is_empty() {
                    return true;
                }
                any = true;
                cond_matches(c, d.text(rec, f).trim())
            });
            any && all
        })
    }
}

/// One cell of Define Conditions against a value: `value`, a list
/// `a;b`, a range `a-b` (an open end: `a-`, `-b`, `*-b`), `>`, `>=`, `<`,
/// `<=`, the wildcards `*` and `?`, `!` in front for "not", `"…"` for a
/// value taken as it is.  Numbers compare as numbers, text without case.
pub fn cond_matches(cond: &str, value: &str) -> bool {
    let c = cond.trim();
    let (not, c) = match c.strip_prefix('!') {
        Some(r) => (true, r),
        None => (false, c),
    };
    // the items of the list (a `;` inside quotes does not split)
    let mut items = vec![String::new()];
    let mut q = false;
    for ch in c.chars() {
        match ch {
            '"' => {
                q = !q;
                items.last_mut().unwrap().push(ch);
            }
            ';' if !q => items.push(String::new()),
            _ => items.last_mut().unwrap().push(ch),
        }
    }
    let hit = items.iter().map(|i| i.trim()).filter(|i| !i.is_empty()).any(|i| item_matches(i, value));
    hit != not
}

fn cmp_vals(a: &str, b: &str) -> std::cmp::Ordering {
    match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
        _ => a.trim().to_lowercase().cmp(&b.trim().to_lowercase()),
    }
}

fn wild(pat: &[char], v: &[char]) -> bool {
    match pat.split_first() {
        None => v.is_empty(),
        Some(('*', rest)) => (0..=v.len()).any(|k| wild(rest, &v[k..])),
        Some(('?', rest)) => !v.is_empty() && wild(rest, &v[1..]),
        Some((c, rest)) => v.first().is_some_and(|x| x.to_lowercase().eq(c.to_lowercase())) && wild(rest, &v[1..]),
    }
}

fn item_matches(item: &str, value: &str) -> bool {
    use std::cmp::Ordering::*;
    if item.len() >= 2 && item.starts_with('"') && item.ends_with('"') {
        return item[1..item.len() - 1].eq_ignore_ascii_case(value);
    }
    for (op, f) in [(">=", [Greater, Equal]), ("<=", [Less, Equal]), (">", [Greater, Greater]), ("<", [Less, Less]), ("=", [Equal, Equal])] {
        if let Some(r) = item.strip_prefix(op) {
            return f.contains(&cmp_vals(value, r));
        }
    }
    // a range: the `-` that is not the first character
    if let Some(k) = item.char_indices().skip(1).find(|(_, c)| *c == '-').map(|(k, _)| k) {
        let (lo, hi) = (item[..k].trim(), item[k + 1..].trim());
        let lo_ok = lo.is_empty() || lo == "*" || cmp_vals(value, lo.trim_end_matches('*')) != Less;
        let hi_ok = hi.is_empty() || hi == "*" || {
            let h = hi.trim_end_matches('*');
            // `D*` as the upper end: everything that starts with D is still in
            let v: String = if hi.ends_with('*') { value.chars().take(h.chars().count()).collect() } else { value.to_string() };
            cmp_vals(&v, h) != Greater
        };
        return lo_ok && hi_ok;
    }
    let (p, v): (Vec<char>, Vec<char>) = (item.chars().collect(), value.chars().collect());
    if p.contains(&'*') || p.contains(&'?') {
        return wild(&p, &v);
    }
    cmp_vals(value, item) == Equal
}

/// The records that are merged: the selection, the conditions, and each
/// record `repeat` times.
pub fn select_records(d: &mut Data, sel: &Select, conds: &Conds, repeat: usize) {
    let old = std::mem::take(&mut d.records);
    let probe = Data { names: d.names.clone(), records: old };
    let mut out = vec![];
    for (k, r) in probe.records.iter().enumerate() {
        let in_sel = match sel {
            Select::All => true,
            Select::Marked(m) => m.get(k).copied().unwrap_or(false),
            Select::Range(a, b) => k + 1 >= *a && (*b == 0 || k < *b),
        };
        if in_sel && conds.takes(&probe, k) {
            for _ in 0..repeat.max(1) {
                out.push(r.clone());
            }
        }
    }
    d.records = out;
}

/// The bars of a POSTNET code as text: `|` a tall bar, `.` a short one
/// (frame bar, five bars per digit, check digit, frame bar).
pub fn postnet(zip: &str) -> String {
    const BARS: [&str; 10] = ["||...", "...||", "..|.|", "..||.", ".|..|", ".|.|.", ".||..", "|...|", "|..|.", "|.|.."];
    let digits: Vec<usize> = zip.chars().filter_map(|c| c.to_digit(10)).map(|d| d as usize).collect();
    if !matches!(digits.len(), 5 | 9 | 11) {
        return String::new();
    }
    let check = (10 - digits.iter().sum::<usize>() % 10) % 10;
    let mut s = String::from("|");
    for d in digits.iter().chain([&check]) {
        s.push_str(BARS[*d]);
    }
    s.push('|');
    s
}

/// The first letter of the text (`all`: of every word) as a capital.
fn caps(s: &str, all: bool) -> String {
    let mut out = String::new();
    let mut start = true;
    for c in s.chars() {
        if start && c.is_alphabetic() {
            out.extend(c.to_uppercase());
            start = false;
        } else {
            out.push(c);
            if all && c.is_whitespace() {
                start = true;
            }
        }
    }
    out
}

/// What the engine needs from the user.
#[derive(Debug, PartialEq)]
pub enum Step {
    Done,
    /// Keyboard input: message, variable to set (None = typed into the document).
    Input { prompt: String, var: Option<String> },
}

enum Loop {
    While { pc: usize },
    For { var: String, stop: i64, step: i64, body: usize },
    Each { var: String, rest: VecDeque<String>, body: usize },
}

pub struct Engine {
    primary: Rc<Vec<El>>,
    code: Rc<Vec<El>>,
    pc: usize,
    calls: Vec<(Rc<Vec<El>>, usize)>,
    chain: Option<Rc<Vec<El>>>,
    data: Option<Data>,
    rec: usize,
    pub out: Vec<El>,
    vars: HashMap<String, String>,
    page_off: bool,
    loops: Vec<Loop>,
    base: PathBuf,
    date: String,
    pub messages: Vec<String>,
    steps: u64,
    quit: bool,
    pub opts: Opts,
    /// STOP: nothing more is written, not even the rest of the form
    pub stopped: bool,
    /// PRINT was met: how many times (the merged text so far went to the printer)
    pub prints: Vec<Vec<El>>,
    /// The line and border styles of a form from a file (the merged
    /// text brings them into the document: `carry::adopt`).
    pub defs: Option<(Vec<crate::linefill::LineDef>, Vec<(String, crate::linefill::Deco)>)>,
}

impl Engine {
    pub fn new(primary: Vec<El>, data: Option<Data>, date: &str, base: &Path) -> Engine {
        let p = Rc::new(primary);
        Engine {
            primary: p.clone(),
            code: p,
            pc: 0,
            calls: vec![],
            chain: None,
            data,
            rec: 0,
            out: vec![],
            vars: HashMap::new(),
            page_off: false,
            loops: vec![],
            base: base.to_path_buf(),
            date: date.into(),
            messages: vec![],
            steps: 0,
            quit: false,
            opts: Opts::default(),
            stopped: false,
            prints: vec![],
            defs: None,
        }
    }

    fn path(&self, s: &str) -> PathBuf {
        let p = Path::new(s.trim());
        if p.is_absolute() { p.to_path_buf() } else { self.base.join(p) }
    }

    fn load_els(&mut self, s: &str) -> Option<Vec<El>> {
        match crate::fileio::load(&self.path(s)) {
            Ok(d) => Some(d.els),
            Err(e) => {
                self.messages.push(format!("ERROR: {} — {e}", s.trim()));
                None
            }
        }
    }

    fn field(&self, name: &str) -> Option<Vec<El>> {
        self.data.as_ref().and_then(|d| d.field(self.rec, name)).map(|v| v.to_vec())
    }

    /// The value of a value-producing command, as elements.
    fn value(&self, cmd: &str, ps: &[Vec<El>]) -> Option<Vec<El>> {
        let arg = |k: usize| ps.get(k).map(|p| self.expand(p)).unwrap_or_default();
        let txt = |s: String| Some(s.chars().map(El::Ch).collect());
        match cmd {
            "FIELD" => {
                let n = arg(0);
                Some(self.field(n.trim_end_matches('?')).unwrap_or_default())
            }
            "VARIABLE" => txt(self.vars.get(arg(0).trim()).cloned().unwrap_or_default()),
            "DATE" => txt(self.date.clone()),
            "LEN" => txt(arg(0).chars().count().to_string()),
            "CAPS" => txt(caps(&arg(0), true)),
            "FIRSTCAP" => txt(caps(&arg(0), false)),
            "TOLOWER" => txt(arg(0).to_lowercase()),
            "TOUPPER" => txt(arg(0).to_uppercase()),
            "STRPOS" => {
                let (a, b) = (arg(0), arg(1));
                txt(a.find(&b).filter(|_| !b.is_empty()).map_or(0, |k| a[..k].chars().count() + 1).to_string())
            }
            "SUBSTR" => {
                // counted from 1
                let s: Vec<char> = arg(0).chars().collect();
                let from = eval(&arg(1)).num().max(1) as usize - 1;
                let cnt = eval(&arg(2)).num().max(0) as usize;
                txt(s.iter().skip(from).take(cnt).collect())
            }
            "POSTNET" => txt(postnet(&arg(0))),
            "INSERT" => txt(arg(0)),
            "MID" => {
                let s: Vec<char> = arg(0).chars().collect();
                let off = eval(&arg(1)).num().max(0) as usize;
                let cnt = eval(&arg(2)).num().max(0) as usize;
                txt(s.iter().skip(off).take(cnt).collect())
            }
            "NTOC" => txt(char::from_u32(eval(&arg(0)).num() as u32).map(|c| c.to_string()).unwrap_or_default()),
            "CTON" => txt(arg(0).chars().next().map(|c| (c as u32).to_string()).unwrap_or_default()),
            "SYSTEM" => txt(match arg(0).trim().to_lowercase().as_str() {
                "record" => (self.rec + 1).to_string(),
                "date" => self.date.clone(),
                "page" => (1 + self.out.iter().filter(|e| matches!(e, El::Code(Code::HPg))).count()).to_string(),
                "name" | "path" => self.base.display().to_string(),
                _ => String::new(),
            }),
            _ => None,
        }
    }

    /// A parameter as text (nested value commands expanded).
    fn expand(&self, els: &[El]) -> String {
        let mut s = String::new();
        let mut i = 0;
        while i < els.len() {
            if let El::Code(Code::Merge(n)) = &els[i] {
                let (f, l) = spec(n);
                let (ps, next) = scan_params(els, i + 1, f, l);
                if let Some(v) = self.value(n, &ps) {
                    s.push_str(&plain(&v));
                }
                i = next.max(i + 1);
                continue;
            }
            s.push_str(&plain(&els[i..i + 1]));
            i += 1;
        }
        s
    }

    /// Skip forward from pc past the matching `close` (or `also` at the
    /// same depth); returns the command that ended the skip.
    fn skip(&mut self, opens: &[&str], close: &str, also: Option<&str>) -> Option<String> {
        let mut depth = 0;
        while self.pc < self.code.len() {
            let el = &self.code[self.pc];
            self.pc += 1;
            if let El::Code(Code::Merge(n)) = el {
                if opens.contains(&n.as_str()) {
                    depth += 1;
                } else if n == close {
                    if depth == 0 {
                        return Some(n.clone());
                    }
                    depth -= 1;
                } else if depth == 0 && Some(n.as_str()) == also {
                    return Some(n.clone());
                }
            }
        }
        None
    }

    fn goto_label(&mut self, label: &str) -> bool {
        let code = self.code.clone();
        for (i, e) in code.iter().enumerate() {
            if is_cmd(e, "LABEL") {
                let (ps, next) = scan_params(&code, i + 1, 1, false);
                if ps.first().map(|p| self.expand(p)).is_some_and(|l| l.trim().eq_ignore_ascii_case(label.trim())) {
                    self.pc = next;
                    return true;
                }
            }
        }
        self.messages.push(format!("ERROR: label not found: {label}"));
        false
    }

    /// Text typed at an {INPUT}/{KEYBOARD}/{CHAR}/{TEXT} pause.
    pub fn resume(&mut self, var: Option<&str>, text: &str) {
        match var {
            Some(v) => {
                self.vars.insert(v.to_string(), text.to_string());
            }
            None => self.out.extend(Document::from_text(text).els),
        }
    }

    pub fn stop(&mut self) {
        self.quit = true;
        self.stopped = true;
    }

    /// At a keyboard stop: leave this record and start the form again
    /// with the next one (after the last one the merge ends).
    pub fn next_record(&mut self) {
        let n = self.data.as_ref().map(|d| d.records.len()).unwrap_or(0);
        if self.rec + 1 >= n {
            self.quit = true;
        } else {
            self.rec += 1;
            if !self.page_off && self.opts.page_break {
                self.out.push(El::Code(Code::HPg));
            }
            self.page_off = false;
            self.code = self.primary.clone();
            self.pc = 0;
            self.calls.clear();
            self.loops.clear();
        }
    }

    /// QUIT (and Quit at a keyboard stop): the merge ends; the rest of
    /// the form is still written, as it is, its commands unmerged (so
    /// does the real 6.2).
    pub fn quit_rest(&mut self) {
        let rest: Vec<El> = self.code[self.pc.min(self.code.len())..].to_vec();
        self.out.extend(rest);
        self.quit = true;
    }

    /// Run until the merge ends or needs keyboard input.
    pub fn run(&mut self) -> Step {
        const IFS: [&str; 4] = ["IF", "IF BLANK", "IF NOT BLANK", "IF EXISTS"];
        const FORS: [&str; 2] = ["FOR", "FOR EACH"];
        loop {
            if self.quit {
                return Step::Done;
            }
            self.steps += 1;
            if self.steps > 20_000_000 {
                self.messages.push("ERROR: merge stopped (endless loop?)".into());
                return Step::Done;
            }
            if self.pc >= self.code.len() {
                if let Some((c, p)) = self.calls.pop() {
                    self.code = c;
                    self.pc = p;
                    continue;
                }
                if let Some(c) = self.chain.take() {
                    self.primary = c;
                }
                let more = self.data.as_ref().is_some_and(|d| self.rec + 1 < d.records.len());
                if !more {
                    return Step::Done;
                }
                self.rec += 1;
                if !self.page_off && self.opts.page_break {
                    self.out.push(El::Code(Code::HPg));
                }
                self.page_off = false;
                self.code = self.primary.clone();
                self.pc = 0;
                self.loops.clear();
                continue;
            }
            let el = self.code[self.pc].clone();
            let cmd = match el {
                El::Code(Code::Merge(n)) => n,
                El::Ch('«') => {
                    // Word-style «Field» placeholder
                    let mut name = String::new();
                    let mut j = self.pc + 1;
                    while j < self.code.len() && j < self.pc + 64 {
                        match self.code[j] {
                            El::Ch('»') => break,
                            El::Ch(c) => name.push(c),
                            _ => break,
                        }
                        j += 1;
                    }
                    if matches!(self.code.get(j), Some(El::Ch('»'))) {
                        if let Some(v) = self.field(&name) {
                            self.out.extend(v);
                            self.pc = j + 1;
                            continue;
                        }
                    }
                    self.out.push(El::Ch('«'));
                    self.pc += 1;
                    continue;
                }
                other => {
                    self.out.push(other);
                    self.pc += 1;
                    continue;
                }
            };
            let at = self.pc;
            let (f, l) = spec(&cmd);
            let code = self.code.clone();
            let (ps, next) = scan_params(&code, at + 1, f, l);
            self.pc = next.max(at + 1);
            let arg = |s: &Self, k: usize| ps.get(k).map(|p| s.expand(p)).unwrap_or_default();
            match cmd.as_str() {
                "FIELD" => {
                    let name = arg(self, 0);
                    let v = self.field(name.trim_end_matches('?')).unwrap_or_default();
                    let blank = v.iter().all(|e| matches!(e, El::Ch(' ') | El::Code(Code::HRt)));
                    if (name.ends_with('?') || self.opts.remove_blank) && blank {
                        // empty field with `?`: no blank line
                        let line_start = self.out.iter().rposition(|e| matches!(e, El::Code(Code::HRt | Code::HPg))).map(|k| k + 1).unwrap_or(0);
                        let rest_blank = self.out[line_start..].iter().all(|e| matches!(e, El::Ch(' ') | El::Code(Code::Tab)));
                        if rest_blank && matches!(self.code.get(self.pc), Some(El::Code(Code::HRt))) {
                            self.out.truncate(line_start);
                            self.pc += 1;
                        }
                    } else {
                        self.out.extend(v);
                    }
                }
                "VARIABLE" | "DATE" | "LEN" | "MID" | "NTOC" | "CTON" | "SYSTEM" | "CAPS" | "FIRSTCAP" | "TOLOWER" | "TOUPPER" | "STRPOS" | "SUBSTR" | "POSTNET" | "INSERT" => {
                    if let Some(v) = self.value(&cmd, &ps) {
                        self.out.extend(v);
                    }
                }
                "ASSIGN" | "LOCAL" => {
                    let var = arg(self, 0).trim().to_string();
                    let e = arg(self, 1);
                    let has_op = lex(&e).iter().any(|t| matches!(t, Tok::Op(_)));
                    let v = if has_op { eval(&e).text() } else { e };
                    self.vars.insert(var, v);
                }
                "IF" | "IF BLANK" | "IF NOT BLANK" | "IF EXISTS" => {
                    let a = arg(self, 0);
                    let t = match cmd.as_str() {
                        "IF" => eval(&a).truthy(),
                        "IF EXISTS" => self.vars.contains_key(a.trim()),
                        _ => {
                            let blank = self.field(&a).is_none_or(|v| plain(&v).trim().is_empty());
                            (cmd == "IF BLANK") == blank
                        }
                    };
                    if !t {
                        self.skip(&IFS, "END IF", Some("ELSE"));
                    }
                }
                "ELSE" => {
                    self.skip(&IFS, "END IF", None);
                }
                "WHILE" => {
                    let t = eval(&arg(self, 0)).truthy();
                    let top_is_this = matches!(self.loops.last(), Some(Loop::While { pc }) if *pc == at);
                    if t {
                        if !top_is_this {
                            self.loops.push(Loop::While { pc: at });
                        }
                    } else {
                        if top_is_this {
                            self.loops.pop();
                        }
                        self.skip(&["WHILE"], "END WHILE", None);
                    }
                }
                "END WHILE" => {
                    if let Some(Loop::While { pc }) = self.loops.last() {
                        self.pc = *pc;
                    }
                }
                "FOR" => {
                    let var = arg(self, 0).trim().to_string();
                    let start = eval(&arg(self, 1)).num();
                    let stop = eval(&arg(self, 2)).num();
                    let step = match eval(&arg(self, 3)).num() {
                        0 => 1,
                        s => s,
                    };
                    self.vars.insert(var.clone(), start.to_string());
                    if (step > 0 && start <= stop) || (step < 0 && start >= stop) {
                        self.loops.push(Loop::For { var, stop, step, body: self.pc });
                    } else {
                        self.skip(&FORS, "END FOR", None);
                    }
                }
                "FOR EACH" => {
                    let var = arg(self, 0).trim().to_string();
                    let mut rest: VecDeque<String> = (1..ps.len()).map(|k| arg(self, k)).collect();
                    match rest.pop_front() {
                        Some(v) => {
                            self.vars.insert(var.clone(), v);
                            self.loops.push(Loop::Each { var, rest, body: self.pc });
                        }
                        None => {
                            self.skip(&FORS, "END FOR", None);
                        }
                    }
                }
                "END FOR" => match self.loops.last_mut() {
                    Some(Loop::For { var, stop, step, body }) => {
                        let v = self.vars.get(var.as_str()).map(|s| eval(s).num()).unwrap_or(0) + *step;
                        let (stop, step, body) = (*stop, *step, *body);
                        self.vars.insert(var.clone(), v.to_string());
                        if (step > 0 && v <= stop) || (step < 0 && v >= stop) {
                            self.pc = body;
                        } else {
                            self.loops.pop();
                        }
                    }
                    Some(Loop::Each { var, rest, body }) => match rest.pop_front() {
                        Some(v) => {
                            let (var, body) = (var.clone(), *body);
                            self.vars.insert(var, v);
                            self.pc = body;
                        }
                        None => {
                            self.loops.pop();
                        }
                    },
                    _ => {}
                },
                "BREAK" if self.loops.is_empty() => {
                    // not in a loop: the rest of the form is left out for
                    // this record (so does the real 6.2; a case of a
                    // SWITCH ends at the next CASEOF by itself)
                    self.pc = self.code.len();
                }
                "BREAK" => match self.loops.pop() {
                    Some(Loop::While { .. }) => {
                        self.skip(&["WHILE"], "END WHILE", None);
                    }
                    Some(_) => {
                        self.skip(&FORS, "END FOR", None);
                    }
                    None => {}
                },
                "GO" => {
                    let l = arg(self, 0);
                    self.goto_label(&l);
                }
                "CALL" => {
                    let l = arg(self, 0);
                    self.calls.push((self.code.clone(), self.pc));
                    if !self.goto_label(&l) {
                        self.calls.pop();
                    }
                }
                "CASE" | "CASE CALL" => {
                    let v = eval(&arg(self, 0));
                    let mut k = 1;
                    while k + 1 < ps.len() {
                        let c = eval(&arg(self, k));
                        let hit = match (&v, &c) {
                            (Val::N(a), Val::N(b)) => a == b,
                            _ => v.text().trim().eq_ignore_ascii_case(c.text().trim()),
                        };
                        if hit {
                            let l = arg(self, k + 1);
                            if cmd == "CASE CALL" {
                                self.calls.push((self.code.clone(), self.pc));
                            }
                            self.goto_label(&l);
                            break;
                        }
                        k += 2;
                    }
                }
                "RETURN" | "RETURN CANCEL" | "RETURN ERROR" => {
                    if let Some((c, p)) = self.calls.pop() {
                        self.code = c;
                        self.pc = p;
                    }
                }
                "QUIT" => self.quit_rest(),
                "STOP" => self.stop(),
                "PRINT" => {
                    // what is merged so far goes to the printer and leaves the result
                    let page = std::mem::take(&mut self.out);
                    if !page.is_empty() {
                        self.prints.push(page);
                    }
                }
                "MRGCMND" => {
                    // the codes themselves, unmerged
                    if let Some(p) = ps.first() {
                        self.out.extend(p.iter().cloned());
                    }
                }
                "CODES" => {
                    // commands laid out with blanks, tabs and returns: only the commands count
                    if let Some(p) = ps.first() {
                        let mut body = vec![];
                        let mut i = 0;
                        while i < p.len() {
                            match &p[i] {
                                El::Code(Code::Merge(n)) => {
                                    let (f, l) = spec(n);
                                    let next = scan_params(p, i + 1, f, l).1.max(i + 1);
                                    body.extend_from_slice(&p[i..next]);
                                    i = next;
                                }
                                _ => i += 1,
                            }
                        }
                        self.calls.push((self.code.clone(), self.pc));
                        self.code = Rc::new(body);
                        self.pc = 0;
                    }
                }
                "SWITCH" => {
                    // on to the CASEOF that names the value, or to DEFAULT
                    let v = eval(&arg(self, 0));
                    let code = self.code.clone();
                    let (mut i, mut depth, mut found) = (self.pc, 0, None);
                    while i < code.len() {
                        if let El::Code(Code::Merge(n)) = &code[i] {
                            let (f, l) = spec(n);
                            let (cps, next) = scan_params(&code, i + 1, f, l);
                            match n.as_str() {
                                "SWITCH" => depth += 1,
                                "ENDSWITCH" if depth > 0 => depth -= 1,
                                "ENDSWITCH" => {
                                    found = Some(next.max(i + 1));
                                    break;
                                }
                                "CASEOF" if depth == 0 => {
                                    let hit = cps.iter().any(|p| {
                                        let c = eval(&self.expand(p));
                                        match (&v, &c) {
                                            (Val::N(a), Val::N(b)) => a == b,
                                            _ => v.text().trim().eq_ignore_ascii_case(c.text().trim()),
                                        }
                                    });
                                    if hit {
                                        found = Some(next.max(i + 1));
                                        break;
                                    }
                                }
                                "DEFAULT" if depth == 0 => {
                                    found = Some(i + 1);
                                    break;
                                }
                                _ => {}
                            }
                            i = next.max(i + 1);
                        } else {
                            i += 1;
                        }
                    }
                    self.pc = found.unwrap_or(code.len());
                }
                // the end of a case: on behind the SWITCH (CONTINUE: into the next case)
                "CASEOF" | "DEFAULT" => {
                    self.skip(&["SWITCH"], "ENDSWITCH", None);
                }
                "CONTINUE" => {
                    let code = self.code.clone();
                    let mut i = self.pc;
                    while i < code.len() && matches!(code[i], El::Ch(' ') | El::Code(Code::HRt | Code::Tab)) {
                        i += 1;
                    }
                    if let Some(El::Code(Code::Merge(n))) = code.get(i) {
                        if n == "CASEOF" || n == "DEFAULT" {
                            let (f, l) = spec(n);
                            self.pc = scan_params(&code, i + 1, f, l).1.max(i + 1);
                        }
                    }
                }
                "NEXT RECORD" => {
                    let n = self.data.as_ref().map(|d| d.records.len()).unwrap_or(0);
                    if self.rec + 1 >= n {
                        self.quit = true;
                    } else {
                        self.rec += 1;
                    }
                }
                "PAGE OFF" => self.page_off = true,
                "PAGE ON" => self.page_off = false,
                "PROMPT" | "STATUS PROMPT" => {
                    let m = arg(self, 0);
                    self.messages.push(m);
                }
                "INPUT" => return Step::Input { prompt: arg(self, 0), var: None },
                "KEYBOARD" => return Step::Input { prompt: String::new(), var: None },
                "CHAR" | "TEXT" => return Step::Input { prompt: arg(self, 1), var: Some(arg(self, 0).trim().to_string()) },
                "LOOK" => {
                    let v = arg(self, 0).trim().to_string();
                    self.vars.insert(v, String::new());
                }
                "DOCUMENT" => {
                    if let Some(els) = self.load_els(&arg(self, 0)) {
                        self.out.extend(els);
                    }
                }
                "NEST PRIMARY" | "SUBST PRIMARY" | "CHAIN PRIMARY" => {
                    if let Some(els) = self.load_els(&arg(self, 0)) {
                        let r = Rc::new(prep(&els));
                        match cmd.as_str() {
                            "NEST PRIMARY" => {
                                self.calls.push((self.code.clone(), self.pc));
                                self.code = r;
                                self.pc = 0;
                            }
                            "SUBST PRIMARY" => {
                                self.primary = r.clone();
                                self.code = r;
                                self.pc = 0;
                            }
                            _ => self.chain = Some(r),
                        }
                    }
                }
                "NEST SECONDARY" | "SUBST SECONDARY" | "CHAIN SECONDARY" => {
                    let a = arg(self, 0);
                    match load_data(&self.path(&a)) {
                        Ok(d) => {
                            self.data = Some(d);
                            self.rec = 0;
                        }
                        Err(e) => self.messages.push(format!("ERROR: {a} — {e}")),
                    }
                }
                // framing only / not meaningful here: END FIELD, END RECORD,
                // END IF, LABEL, COMMENT, BELL, PRINT, REWRITE, STEP…, CANCEL…,
                // WAIT, ON…, PROCESS, MRG CMND, macros, FIELD NAMES …
                _ => {}
            }
        }
    }
}

/// Merge without user interaction.
#[cfg(test)]
pub fn merge_all(primary: &[El], data: Option<Data>) -> Vec<El> {
    let mut e = Engine::new(prep(primary), data, "", Path::new("."));
    while let Step::Input { var, .. } = e.run() {
        e.resume(var.as_deref(), "");
    }
    e.out
}

// ================================================================== UI

/// Ctrl-F9, 1 Merge: primary (empty = this document) + secondary (may be empty).
pub(crate) fn start_merge(wp: &mut Wp, prim: &str, sec: &str) -> Next {
    let (els, replace, defs) = if prim.is_empty() {
        (wp.ed_ref().doc.els.clone(), true, None)
    } else {
        match crate::fileio::load(&wp.resolve_path(prim)) {
            Ok(d) => (d.els, false, Some((d.line_defs, d.deco_defs))),
            Err(e) => {
                wp.flash(&format!("ERROR: File not found — {prim} ({e})"));
                return None;
            }
        }
    };
    let data = if sec.is_empty() {
        None
    } else {
        match load_data(&wp.resolve_path(sec)) {
            Ok(d) => Some(d),
            Err(e) => {
                wp.flash(&format!("ERROR: File not found — {sec} ({e})"));
                return None;
            }
        }
    };
    let date = crate::menus::format_date(&wp.date_format(), wp.german_dates());
    let base = wp.cwd.clone();
    let mut eng = Engine::new(prep(&els), data, &date, &base);
    eng.defs = defs;
    wp.flash("* Merging *");
    continue_merge(wp, eng, replace)
}

fn continue_merge(wp: &mut Wp, mut eng: Engine, replace: bool) -> Next {
    match eng.run() {
        Step::Done => {
            let mut out = std::mem::take(&mut eng.out);
            let mut d = Document::new();
            d.els = std::mem::take(&mut out);
            d.normalize_attrs();
            if let Some((l, b)) = eng.defs.take() {
                crate::carry::adopt(wp, &l, &b, &mut d.els);
            }
            if replace {
                let e = wp.ed();
                e.set_els(d.els);
                e.cursor = 0;
            } else {
                wp.ed().insert_els(&d.els);
            }
            wp.message = eng.messages.last().cloned();
            wp.after_edit();
            None
        }
        Step::Input { prompt, var } => {
            let label = if prompt.is_empty() { "Merge input (Enter to continue; Shift-F9 to stop):".to_string() } else { prompt };
            let eng = Rc::new(std::cell::RefCell::new(Some(eng)));
            let (e2, v2) = (eng.clone(), var.clone());
            let p = Prompt::new(&label, "", move |wp, s| {
                let mut eng = e2.borrow_mut().take()?;
                match s {
                    Some(s) => eng.resume(v2.as_deref(), &s),
                    None => eng.stop(),
                }
                continue_merge(wp, eng, replace)
            });
            Some(Box::new(MergeStop { p, eng, var, replace }))
        }
    }
}

/// The stop of a merge at {KEYBOARD}, {INPUT} and the like: the prompt;
/// F9 goes on as Enter does, Shift-F9 offers Stop, Quit (the rest of the
/// form is still written) and Next Record.
struct MergeStop {
    p: Box<Prompt>,
    eng: Rc<std::cell::RefCell<Option<Engine>>>,
    var: Option<String>,
    replace: bool,
}

impl Screen for MergeStop {
    fn kind(&self) -> crate::ui::ScreenKind {
        crate::ui::ScreenKind::Prompt
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::EndField) => self.p.input(wp, &Input::Func(Func::Enter)),
            Input::Func(Func::MergeCodes) => {
                // what is typed so far stays; then the choice
                let Some(mut eng) = self.eng.borrow_mut().take() else { return Outcome::Close };
                eng.resume(self.var.as_deref(), &self.p.text.iter().collect::<String>());
                let (eng, replace) = (Rc::new(std::cell::RefCell::new(Some(eng))), self.replace);
                let e2 = eng.clone();
                let mut m = MenuLine::new(&["~Stop", "~Quit", "~Next Record"], move |wp, k| {
                    let mut eng = eng.borrow_mut().take()?;
                    match k {
                        0 => eng.stop(),
                        1 => eng.quit_rest(),
                        _ => eng.next_record(),
                    }
                    continue_merge(wp, eng, replace)
                })
                .title62("Merge Running");
                m.on_cancel = Some(Box::new(move |wp| continue_merge(wp, e2.borrow_mut().take()?, replace)));
                Outcome::Replace(m)
            }
            _ => self.p.input(wp, i),
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.p.draw(wp, g);
    }
}

/// Test documents: "{X}" = the merge code X, "\n" = HRt, "\x0c" = HPg.
#[cfg(test)]
pub(crate) fn tests_els(parts: &[&str]) -> Vec<El> {
    let mut v = vec![];
    for p in parts {
        if let Some(n) = p.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
            v.push(El::Code(Code::Merge(n.into())));
        } else {
            v.extend(Document::from_text(p).els);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn els(parts: &[&str]) -> Vec<El> {
        // "{X}" = merge code X, "\n" = HRt, "\x0c" = HPg
        let mut v = vec![];
        for p in parts {
            if let Some(n) = p.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
                v.push(El::Code(Code::Merge(n.into())));
            } else {
                v.extend(Document::from_text(p).els);
            }
        }
        v
    }

    fn text(v: &[El]) -> String {
        let mut d = Document::new();
        d.els = v.to_vec();
        d.plain_text(0, d.len())
    }

    #[test]
    fn three_records() {
        let sec = els(&[
            "{FIELD NAMES}", "Name~Ort~~", "{END RECORD}", "\x0c",
            "Müller", "{END FIELD}", "\n", "Berlin", "{END FIELD}", "\n", "{END RECORD}", "\x0c",
            "Schmidt", "{END FIELD}", "\n", "{END FIELD}", "\n", "{END RECORD}", "\x0c",
            "Özdemir", "{END FIELD}", "\n", "Köln", "{END FIELD}", "\n", "{END RECORD}", "\x0c",
        ]);
        let d = parse_secondary(&sec);
        assert_eq!(d.names, vec!["Name", "Ort"]);
        assert_eq!(d.records.len(), 3);
        let prim = els(&["Liebe/r ", "{FIELD}", "Name~,\n", "{FIELD}", "Ort?~", "\n", "Gruß"]);
        let out = merge_all(&prim, Some(d));
        assert_eq!(text(&out), "Liebe/r Müller,\nBerlin\nGruß\u{c}Liebe/r Schmidt,\nGruß\u{c}Liebe/r Özdemir,\nKöln\nGruß");
    }

    #[test]
    fn page_off_if_vars() {
        let d = Data::from_rows(parse_csv("Name;Betrag\nA;5\nB;50\n"));
        let prim = els(&[
            "{PAGE OFF}", "{FIELD}", "Name~: ", "{IF}", "{FIELD}", "Betrag~>10~", "groß", "{ELSE}", "klein", "{END IF}",
            "{ASSIGN}", "n~", "{VARIABLE}", "n~+1~", "\n",
        ]);
        let out = merge_all(&prim, Some(d));
        assert_eq!(text(&out), "A: klein\nB: groß\n");
        // loops
        let prim = els(&["{FOR}", "i~1~3~1~", "{VARIABLE}", "i~", "{END FOR}", "{FOR EACH}", "x~a~b~~", "{VARIABLE}", "x~", "{END FOR}"]);
        assert_eq!(text(&merge_all(&prim, None)), "123ab");
        // Word-style «Field» and csv quoting
        let d = Data::from_rows(parse_csv("Vorname,Stadt\n\"Anna, Maria\",Wien\n"));
        let prim = els(&["«Vorname» aus «Stadt»"]);
        assert_eq!(text(&merge_all(&prim, Some(d))), "Anna, Maria aus Wien");
    }

    #[test]
    fn codes_roundtrip_and_docx() {
        let mut d = Document::new();
        let mut def = MathCol::defaults();
        def[2] = MathCol { kind: 0, paren: true, digits: 1, formula: "A+B".into() };
        d.els = els(&["Hallo ", "{FIELD}", "Name~", "\n"]);
        d.els.extend([
            El::Code(Code::MathDef(def)),
            El::Code(Code::Math(true)),
            El::Code(Code::MathOp('+')),
            El::Code(Code::Math(false)),
            El::Code(Code::Formula("A1+B1".into())),
            El::Code(Code::SsLink { file: "C:\\x|y.xlsx".into(), range: "A1:B2".into(), table: true }),
            El::Code(Code::SsLinkEnd),
        ]);
        let s = crate::stream::write(&d);
        assert_eq!(crate::stream::read(&s).unwrap().els, d.els);
        // Word sees plain-text placeholders, which convert back
        let x = crate::docx::document_xml(&d, &mut Default::default());
        assert!(x.contains("{FIELD}"), "{x}");
        let back = crate::docx::parse_document_xml(&x, None);
        let conv = convert_codes(&back.els);
        assert_eq!(conv[..7], d.els[..7]);
    }

    /// Ctrl-F9, 1 with a form that stops for typing: F9 ends the entry and
    /// goes on, Shift-F9 offers Stop, Quit and Next Record.
    #[test]
    fn a_5_1_merge_stops_for_typing() {
        let screen = |wp: &Wp| {
            let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
            wp.draw(&mut g);
            g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
        };
        let start = || {
            let mut wp = Wp::new(80, 25);
            wp.ed().insert_els(&els(&["To: ", "{KEYBOARD}", "\nRe: ", "{KEYBOARD}", "\nend"]));
            for i in [Input::Func(Func::MergeSort), Input::Char('1'), Input::Func(Func::Enter), Input::Func(Func::Enter)] {
                wp.input(i);
            }
            assert!(screen(&wp).contains("Merge input (Enter to continue; Shift-F9 to stop):"), "{}", screen(&wp));
            for c in "Ada".chars() {
                wp.input(Input::Char(c));
            }
            wp
        };
        // F9 goes on to the next stop, Enter ends the last one
        let mut wp = start();
        wp.input(Input::Func(Func::EndField));
        assert!(wp.has_screens());
        wp.input(Input::Char('x'));
        wp.input(Input::Func(Func::Enter));
        assert_eq!(text(&wp.ed_ref().doc.els), "To: Ada\nRe: x\nend");
        // Shift-F9: 1 Stop, 2 Quit (the rest as it is), Cancel back to the merge
        for (key, want) in [(Input::Char('1'), "To: Ada"), (Input::Char('2'), "To: Ada\nRe: \nend"), (Input::Func(Func::Cancel), "To: Ada\nRe: y\nend")] {
            let mut wp = start();
            wp.input(Input::Func(Func::MergeCodes));
            assert!(screen(&wp).contains("1 Stop; 2 Quit; 3 Next Record"), "{}", screen(&wp));
            let back = key == Input::Func(Func::Cancel);
            wp.input(key);
            if back {
                wp.input(Input::Char('y'));
                wp.input(Input::Func(Func::EndField));
            }
            assert!(!wp.has_screens());
            assert!(text(&wp.ed_ref().doc.els).starts_with(want), "{:?} not {want:?}", text(&wp.ed_ref().doc.els));
        }
    }

    #[test]
    fn convert_placeholders() {
        let v = convert_codes(&Document::from_text("{FIELD}Name~ {END FIELD}{foo}").els);
        assert_eq!(v[0], El::Code(Code::Merge("FIELD".into())));
        assert!(v.contains(&El::Code(Code::Merge("END FIELD".into()))));
        assert!(text(&v).contains("{foo}"));
        assert_eq!(eval("3+4*2"), Val::N(11));
        assert!(eval("\"Herr\"=\"herr\"").truthy());
    }
}
