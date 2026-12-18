//! Macros of WordPerfect 6.x for DOS: the command language.
//!
//! A 6.x macro file is a 6.x *document* (file type 0x0A, version 2.x)
//! whose text is the source of the macro: commands such as
//! `Type("Hello")`, `MarginLeft(1.5")`, `IF(x>3) … ENDIF`.  The real
//! program compiles the source when the macro is first played and adds the
//! compiled form to the file as prefix packets (0x0A tokens, 0x13…0x16
//! tables); a file without them is accepted, so this program reads and
//! writes the source only.  Files of type 0x48 (the coaches of 6.2) hold
//! the compiled form alone and cannot be read here.
//!
//! This module: values and their arithmetic ([`Val`]), the lexer, the
//! compiler from source to a flat list of instructions ([`Program`]) and
//! the file reader/writer.  The interpreter is `mac6_vm.rs`, the screens
//! (dialogs, the editor, recording) are `mac6_ui.rs`, the product
//! commands are the `mac6c_*.rs` modules, the names of the language come
//! from the generated table `mac6_table.rs`.
//!
//! What was checked against the real 6.2 (rig: test-out/mac6): number and
//! measurement formatting (`1/3` is `0.33333333`, `12p` is `0.167"`,
//! `3p+1"` is `1.04"`), `+` joining text unless both sides are numbers,
//! `*` and `/` giving plain numbers, text compared with regard to case,
//! scalars and arrays of one name being two variables, element 0 of an
//! array literal being its count, SWITCH without fall-through unless
//! CONTINUE, the variable of FORNEXT after the loop, locals of the main
//! body not being visible in a FUNCTION.

use crate::mac6_table as table;
use std::collections::HashMap;
use std::rc::Rc;

// ================================================================= values

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    /// No value (an omitted parameter, a command without a result).
    Nil,
    Num(f64),
    /// A measurement in 1200ths of an inch.
    Unit(f64),
    Str(String),
    /// An array literal `{a;b;c}` (elements 1…n).
    Arr(Rc<Vec<Val>>),
}

pub const WPU: f64 = 1200.0;

fn trim_dec(s: String) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// A number as the macro language shows it: up to 8 decimals.
pub fn num_text(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    let s = trim_dec(format!("{n:.8}"));
    if s == "-0" { "0".into() } else { s }
}

/// A measurement in inches as 6.2 shows it: three significant digits,
/// never more than three decimals.
pub fn unit_text(wpu: f64) -> String {
    let v = wpu / WPU;
    let int_digits = if v.abs() < 1.0 { 0 } else { (v.abs().log10().floor() as usize) + 1 };
    let dec = 3usize.saturating_sub(int_digits);
    // (halves round up: 945 units are 0.788")
    let p = 10f64.powi(dec as i32);
    let mut s = trim_dec(format!("{:.dec$}", ((v.abs() * p + 0.5 + 1e-9).floor() / p).copysign(v)));
    if s == "0" && wpu != 0.0 {
        s = if wpu < 0.0 { "-0.001".into() } else { "0.001".into() };
    }
    s + "\""
}

/// A measurement in one of the units of UNITSTR / DEFAULTUNITS
/// (0 `"`, 1 `i`, 2 `c`, 3 `m`, 4 `p`, 5 `w`, 6 `u`).
pub fn unit_text_in(wpu: f64, unit: i64) -> String {
    let (f, ch) = unit_factor(unit);
    if unit == 0 {
        return unit_text(wpu);
    }
    trim_dec(format!("{:.3}", wpu / f)) + ch
}

/// 1200ths per unit and the unit's letter.
pub fn unit_factor(unit: i64) -> (f64, &'static str) {
    match unit {
        1 => (WPU, "i"),
        2 => (WPU / 2.54, "c"),
        3 => (WPU / 25.4, "m"),
        4 => (WPU / 72.0, "p"),
        5 => (1.0, "w"),
        6 => (120.0, "u"),
        _ => (WPU, "\""),
    }
}

/// `12`, `-1.5`, `.5` → number; `1.5"`, `12p`, `2c` → measurement.
pub fn parse_number(s: &str) -> Option<Val> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (body, unit) = match t.chars().last() {
        Some('"') | Some('i') => (&t[..t.len() - 1], Some(WPU)),
        Some('c') => (&t[..t.len() - 1], Some(WPU / 2.54)),
        Some('m') => (&t[..t.len() - 1], Some(WPU / 25.4)),
        Some('p') => (&t[..t.len() - 1], Some(WPU / 72.0)),
        Some('w') => (&t[..t.len() - 1], Some(1.0)),
        Some('u') => (&t[..t.len() - 1], Some(120.0)),
        _ => (t, None),
    };
    let body = body.trim();
    if body.is_empty() || !body.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '+') {
        return None;
    }
    let n: f64 = body.parse().ok()?;
    Some(match unit {
        Some(f) => Val::Unit((n * f).round()),
        None => Val::Num(n),
    })
}

impl Val {
    pub fn text(&self) -> String {
        match self {
            Val::Nil => String::new(),
            Val::Num(n) => num_text(*n),
            Val::Unit(w) => unit_text(*w),
            Val::Str(s) => s.clone(),
            Val::Arr(a) => a.iter().map(|v| v.text()).collect::<Vec<_>>().join(";"),
        }
    }

    /// The value as a number, when it is one (text that reads as a number
    /// counts: `"5"+3` is 8).
    pub fn as_num(&self) -> Option<Val> {
        match self {
            Val::Num(_) | Val::Unit(_) => Some(self.clone()),
            Val::Str(s) => parse_number(s),
            _ => None,
        }
    }

    /// Plain number: a measurement counts in inches.
    pub fn num(&self) -> f64 {
        match self.as_num() {
            Some(Val::Num(n)) => n,
            Some(Val::Unit(w)) => w / WPU,
            _ => 0.0,
        }
    }

    pub fn int(&self) -> i64 {
        self.num().trunc() as i64
    }

    /// 1200ths of an inch; a plain number counts in the default unit.
    pub fn wpu(&self, default_unit: f64) -> f64 {
        match self.as_num() {
            Some(Val::Num(n)) => (n * default_unit).round(),
            Some(Val::Unit(w)) => w,
            _ => 0.0,
        }
    }

    pub fn truth(&self) -> bool {
        match self {
            Val::Str(s) => parse_number(s).map(|v| v.num() != 0.0).unwrap_or(!s.is_empty()),
            Val::Nil => false,
            Val::Arr(a) => !a.is_empty(),
            v => v.num() != 0.0,
        }
    }

    pub fn is_nil(&self) -> bool {
        matches!(self, Val::Nil)
    }
}

pub fn b(v: bool) -> Val {
    Val::Num(if v { 1.0 } else { 0.0 })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    IDiv,
    Shl,
    Shr,
    Lt,
    Le,
    Gt,
    Ge,
    Ne,
    Eq,
    BAnd,
    BOr,
    BXor,
    And,
    Xor,
    Or,
    Neg,
    Not,
    BNot,
}

/// Both sides as numbers (1200ths when either is a measurement).
fn pair(a: &Val, c: &Val) -> Option<(f64, f64, bool)> {
    match (a.as_num()?, c.as_num()?) {
        (Val::Num(x), Val::Num(y)) => Some((x, y, false)),
        (Val::Unit(x), Val::Unit(y)) => Some((x, y, true)),
        (Val::Unit(x), Val::Num(y)) => Some((x, y * WPU, true)),
        (Val::Num(x), Val::Unit(y)) => Some((x * WPU, y, true)),
        _ => None,
    }
}

pub fn binary(op: Op, a: &Val, c: &Val) -> Result<Val, String> {
    use Op::*;
    let int = |v: &Val| v.num().trunc() as i64;
    Ok(match op {
        Add | Sub => match pair(a, c) {
            // (text joined with nothing stays what it was: `5+""` is 5)
            Some((x, y, unit)) if !(matches!(a, Val::Str(_)) && matches!(c, Val::Str(_))) => {
                let r = if op == Add { x + y } else { x - y };
                if unit { Val::Unit(r) } else { Val::Num(r) }
            }
            _ if op == Add => Val::Str(a.text() + &c.text()),
            _ => return Err("Invalid parameter".into()),
        },
        Mul => Val::Num(a.num() * c.num()),
        Div | Mod | IDiv => {
            let (x, y) = (a.num(), c.num());
            if y == 0.0 {
                return Err("Division by zero".into());
            }
            match op {
                Div => Val::Num(x / y),
                Mod => Val::Num(x % y),
                _ => Val::Num((x / y).trunc()),
            }
        }
        Shl => Val::Num((int(a) << (int(c) & 63)) as f64),
        Shr => Val::Num((int(a) >> (int(c) & 63)) as f64),
        BAnd => Val::Num((int(a) & int(c)) as f64),
        BOr => Val::Num((int(a) | int(c)) as f64),
        BXor => Val::Num((int(a) ^ int(c)) as f64),
        And => b(a.truth() && c.truth()),
        Or => b(a.truth() || c.truth()),
        Xor => b(a.truth() != c.truth()),
        Lt | Le | Gt | Ge | Ne | Eq => {
            let both_text = matches!(a, Val::Str(_)) && matches!(c, Val::Str(_));
            let ord = match pair(a, c) {
                Some((x, y, _)) if !both_text => x.partial_cmp(&y),
                _ => Some(a.text().cmp(&c.text())),
            };
            let Some(o) = ord else { return Ok(b(false)) };
            use std::cmp::Ordering::*;
            b(match op {
                Lt => o == Less,
                Le => o != Greater,
                Gt => o == Greater,
                Ge => o != Less,
                Ne => o != Equal,
                _ => o == Equal,
            })
        }
        Neg | Not | BNot => unreachable!(),
    })
}

pub fn unary(op: Op, a: &Val) -> Val {
    match op {
        Op::Neg => match a.as_num() {
            Some(Val::Unit(w)) => Val::Unit(-w),
            _ => Val::Num(-a.num()),
        },
        Op::Not => b(!a.truth()),
        _ => Val::Num(!(a.num().trunc() as i64) as f64),
    }
}

// ================================================================== lexer

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// A name: command, variable, `?SystemVariable`, `Enumeration!`.
    Id(String),
    Num(f64),
    Unit(f64),
    Str(String),
    /// Punctuation and operators.
    P(&'static str),
}

const PUNCT: [&str; 27] = [":=", "<>", "<=", ">=", "<<", ">>", "(", ")", ";", ",", "{", "}", "[", "]", ":", "=", "<", ">", "+", "-", "*", "/", "%", "&", "|", "^", "~"];

/// Source text → tokens with their line numbers (from 1).
pub fn lex(src: &str) -> Result<Vec<(Tok, u32)>, (u32, String)> {
    let c: Vec<char> = src.chars().collect();
    // (the last curly quotation mark: a text a curly mark opens after it
    // may end at a straight one)
    let last_curly = c.iter().rposition(|&x| x == '\u{201c}' || x == '\u{201d}');
    let mut out = Vec::new();
    let (mut i, mut line) = (0usize, 1u32);
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            line += 1;
            i += 1;
        } else if ch.is_whitespace() || ch == '\u{a0}' {
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '\u{201c}' || ch == '\u{201d}' {
            // typographic quotation marks delimit a text too (6.2 plays such
            // macros): it ends at the next curly mark, as it always did;
            // only where no curly mark follows at all does a straight one
            // end it: `Type(“2")` is what typing with smart quotes and
            // regular quotes behind numbers makes
            let start = line;
            let mut s = String::new();
            i += 1;
            let straight_ends = last_curly.is_none_or(|k| k < i);
            loop {
                match c.get(i) {
                    None => return Err((start, "A text has no closing quotation mark".into())),
                    Some('\u{201c}') | Some('\u{201d}') => {
                        i += 1;
                        break;
                    }
                    Some('"') if straight_ends => {
                        i += 1;
                        break;
                    }
                    Some(&HRT_IN_TEXT) => {
                        line += 1;
                        i += 1;
                    }
                    Some(&x) => {
                        if x == '\n' {
                            line += 1;
                        }
                        s.push(x);
                        i += 1;
                    }
                }
            }
            out.push((Tok::Str(s), start));
        } else if ch == '"' {
            let start = line;
            let mut s = String::new();
            i += 1;
            loop {
                match c.get(i) {
                    None => return Err((start, "A text has no closing quotation mark".into())),
                    Some('"') if c.get(i + 1) == Some(&'"') => {
                        s.push('"');
                        i += 2;
                    }
                    Some('"') => {
                        i += 1;
                        break;
                    }
                    Some(&HRT_IN_TEXT) => {
                        line += 1;
                        i += 1;
                    }
                    Some(&x) => {
                        if x == '\n' {
                            line += 1;
                        }
                        s.push(x);
                        i += 1;
                    }
                }
            }
            out.push((Tok::Str(s), start));
        } else if ch.is_ascii_digit() || (ch == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let st = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            let n: f64 = c[st..i].iter().collect::<String>().parse().map_err(|_| (line, "A number is not written correctly".to_string()))?;
            let after = c.get(i + 1).copied().unwrap_or(' ');
            let unit = match c.get(i) {
                Some('"') => Some(WPU),
                Some(u @ ('i' | 'c' | 'm' | 'p' | 'w' | 'u')) if !(after.is_alphanumeric() || after == '_') => Some(match u {
                    'i' => WPU,
                    'c' => WPU / 2.54,
                    'm' => WPU / 25.4,
                    'p' => WPU / 72.0,
                    'w' => 1.0,
                    _ => 120.0,
                }),
                _ => None,
            };
            match unit {
                Some(f) => {
                    i += 1;
                    out.push((Tok::Unit((n * f).round()), line));
                }
                None => out.push((Tok::Num(n), line)),
            }
        } else if ch.is_alphabetic() || ch == '_' || ch == '?' {
            let st = i;
            i += 1;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            if c.get(i) == Some(&'!') {
                i += 1;
            }
            out.push((Tok::Id(c[st..i].iter().collect()), line));
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            let one = ch.to_string();
            match PUNCT.iter().find(|p| **p == two).or_else(|| PUNCT.iter().find(|p| **p == one)) {
                Some(p) => {
                    out.push((Tok::P(p), line));
                    i += p.len();
                }
                None => return Err((line, format!("The character {ch} has no meaning here"))),
            }
        }
    }
    Ok(out)
}

// ================================================================ program

#[derive(Clone, Debug)]
pub enum Expr {
    Lit(Val),
    /// A variable, or one element of an array.
    Var(String, Option<Box<Expr>>),
    /// `Name[]`: a whole array (as a parameter).
    WholeArr(String),
    SysVar(String),
    Enum(String),
    /// A function: built in, of the macro, or a command that gives a value.
    Call(String, Vec<Option<Expr>>),
    Arr(Vec<Expr>),
    Un(Op, Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cond {
    Cancel,
    Error,
    NotFound,
}

#[derive(Clone, Debug)]
pub enum Ins {
    /// A command by name: of the macro (PROCEDURE), built in, or a product command.
    Cmd(String, Vec<Option<Expr>>),
    Assign(Expr, Expr),
    Jz(Expr, usize),
    Jmp(usize),
    Go(String),
    Call(String),
    Ret(Option<Expr>),
    /// ENDPROC / ENDFUNC, and the end of a file.
    End,
    Quit,
    On(Cond, String, bool),
    /// Hidden variable n of the frame := expression.
    Tmp(usize, Expr),
    /// FORNEXT: leave when the variable has passed the stop value (tmp n) in the direction of the step (tmp n+1).
    ForTest(Expr, usize, usize),
    /// FORNEXT: variable += step.
    ForStep(Expr, usize),
    /// FOREACH: next element of the array in tmp n (its index in tmp n+1), or leave.
    Each(Expr, usize, usize),
    /// CASEOF: jump when tmp n equals none of the expressions.
    Case(usize, Vec<Expr>, usize),
    Nop,
}

pub struct Proc {
    pub entry: usize,
    /// Parameter names (upper case); true = by reference (`&Name`).
    pub params: Vec<(String, bool)>,
    pub func: bool,
    pub scope: u32,
}

#[derive(Default)]
pub struct Program {
    pub ins: Vec<Ins>,
    /// Source line of every instruction.
    pub lines: Vec<u32>,
    /// The scope (0 = main body, others = one PROCEDURE or FUNCTION, or a
    /// used file) every instruction belongs to.
    pub scopes: Vec<u32>,
    pub labels: HashMap<(u32, String), usize>,
    pub procs: HashMap<String, Proc>,
    /// For each scope the scope of its file's main body.
    pub parent: Vec<u32>,
    /// The lines of the source (for error messages).
    pub source: Vec<String>,
}

impl Program {
    pub fn label(&self, scope: u32, name: &str) -> Option<usize> {
        let n = name.to_uppercase();
        self.labels.get(&(scope, n.clone())).or_else(|| self.labels.get(&(self.parent[scope as usize], n))).copied()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompileError {
    pub line: u32,
    pub msg: String,
}

/// Command names, lower case → index into the table (names and abbreviations).
pub fn cmd_index(name: &str) -> Option<usize> {
    use std::sync::OnceLock;
    static MAP: OnceLock<HashMap<String, usize>> = OnceLock::new();
    let m = MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for (k, c) in table::CMDS.iter().enumerate() {
            if !c.abbr.is_empty() {
                m.entry(c.abbr.to_lowercase()).or_insert(k);
            }
        }
        for (k, c) in table::CMDS.iter().enumerate() {
            m.insert(c.name.to_lowercase(), k);
        }
        m
    });
    m.get(&name.to_lowercase()).copied()
}

pub fn is_sysvar(name: &str) -> bool {
    let n = name.trim_start_matches('?');
    table::SYSVARS.iter().any(|s| s.eq_ignore_ascii_case(n))
}

/// The number of an enumeration name: first among the enumerations of
/// parameter `param` of command `cmd`, then any parameter of it, then any
/// command (most names mean the same everywhere: `On!`, `Bold!`).
pub fn enum_value(cmd: Option<usize>, param: usize, name: &str) -> Option<i32> {
    let find = |e: u16| table::ENUMS[e as usize].iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|x| x.1);
    if let Some(c) = cmd.map(|c| &table::CMDS[c]) {
        let p = if c.rep && !c.params.is_empty() { param.min(c.params.len() - 1) } else { param };
        if let Some(v) = c.params.get(p).and_then(|p| find(p.en)) {
            return Some(v);
        }
        if let Some(v) = c.params.iter().find_map(|p| find(p.en)) {
            return Some(v);
        }
    }
    use std::sync::OnceLock;
    static MAP: OnceLock<HashMap<String, i32>> = OnceLock::new();
    let m = MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for e in table::ENUMS {
            for (n, v) in e.iter() {
                m.entry(n.to_lowercase()).or_insert(*v);
            }
        }
        for (n, v) in [("true!", 1), ("false!", 0), ("yes!", 1), ("no!", 0), ("cancelcondition!", 0), ("errorcondition!", 1), ("notfoundcondition!", 2)] {
            m.entry(n.to_string()).or_insert(v);
        }
        m
    });
    m.get(&name.to_lowercase()).copied()
}

/// Functions of the language that give a value.
pub const FUNCS: [&str; 18] = ["STRLEN", "SUBSTR", "STRPOS", "STRNUM", "STRUNIT", "NUMSTR", "UNITSTR", "TOUPPER", "TOLOWER", "CTON", "NTOC", "FRACTION", "INTEGER", "EXISTS", "INDIRECT", "SHELLVARIABLE", "KTON", "NTOK"];

/// Words of the language that are not commands of the table's kind; then
/// product commands that 6.2 knows but its manual does not name (SelectOn
/// and SelectOff are used by its own keyboards).
const WORDS: &[&str] = &[
    "ERROR", "RUN", "TYPE", "ONCANCEL", "ONERROR", "ONNOTFOUND", "ENDSWITCH", "IFPLATFORM", "SELECTON", "SELECTOFF",
    "SelectRectangle", "SelectTabularColumn", "SelectDelete", "TemplateSelectionDlg", "TabLeft", "PosSentencePrevious", "PosSentenceNext",
    "SearchInSelection", "SearchWrap", "ReplaceAll", "ReplaceCurrent", "MatchWithAttributes", "MatchWithFont", "MatchWithFontSize",
    "MatchExtendSelection", "MatchPositionBefore", "MatchPositionAfter", "MatchSelection", "ReplaceWithCase", "ReplaceWithAttributes",
    "ReplaceWithFont", "ReplaceWithFontSize", "PasteSpecial", "Append", "PrintJobGraphicallySetup", "FaxDialOutCreate", "FaxDialOutEdit",
    "FaxDialOutDelete", "FaxDialOutDeSelect", "DropCapContourWrap", "QuickCorrectListDlg", "TableCutDlg", "TableCopyDlg", "TableCut",
    "TableCopyNoMode", "LeaveTableBlockOn",
];

/// A name of the language or of a command 6.2 knows (not a PROCEDURE
/// or FUNCTION a macro may define).
pub fn known_name(name: &str) -> bool {
    cmd_index(name).is_some() || WORDS.iter().any(|w| w.eq_ignore_ascii_case(name))
}

enum Block {
    If { jz: usize, jend: Vec<usize> },
    While { top: usize, jz: usize, breaks: Vec<usize> },
    Repeat { top: usize, breaks: Vec<usize>, nexts: Vec<usize> },
    For { top: usize, jz: usize, breaks: Vec<usize>, nexts: Vec<usize>, step: Option<Ins> },
    Switch { tmp: usize, pending: Option<usize>, jend: Vec<usize>, conts: Vec<usize>, any: bool },
    Proc { skip: usize, outer_scope: u32 },
}

struct Compiler<'a> {
    t: Vec<(Tok, u32)>,
    i: usize,
    p: Program,
    errs: Vec<CompileError>,
    blocks: Vec<(Block, u32)>,
    scope: u32,
    main_scope: u32,
    tmp: usize,
    /// Commands used, to check at the end: name, line.
    used: Vec<(String, u32)>,
    /// Loads the source of a USE file.
    loader: &'a dyn Fn(&str) -> Option<String>,
    used_files: Vec<String>,
}

type PR<T> = Result<T, CompileError>;

impl<'a> Compiler<'a> {
    fn line(&self) -> u32 {
        self.t.get(self.i).or(self.t.last()).map(|x| x.1).unwrap_or(1)
    }
    fn err<T>(&self, msg: &str) -> PR<T> {
        Err(CompileError { line: self.t.get(self.i.saturating_sub(1)).map(|x| x.1).unwrap_or(self.line()), msg: msg.to_string() })
    }
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i).map(|x| &x.0)
    }
    fn is_p(&self, p: &str) -> bool {
        matches!(self.peek(), Some(Tok::P(x)) if *x == p)
    }
    fn eat(&mut self, p: &str) -> bool {
        if self.is_p(p) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, p: &str) -> PR<()> {
        if self.eat(p) { Ok(()) } else { self.err(&format!("{p} expected")) }
    }
    fn is_word(&self, w: &str) -> bool {
        matches!(self.peek(), Some(Tok::Id(x)) if x.eq_ignore_ascii_case(w))
    }
    fn emit(&mut self, ins: Ins, line: u32) -> usize {
        self.p.ins.push(ins);
        self.p.lines.push(line);
        self.p.scopes.push(self.scope);
        self.p.ins.len() - 1
    }
    fn here(&self) -> usize {
        self.p.ins.len()
    }
    fn patch(&mut self, at: usize, to: usize) {
        match &mut self.p.ins[at] {
            Ins::Jz(_, t) | Ins::Jmp(t) | Ins::ForTest(_, _, t) | Ins::Each(_, _, t) | Ins::Case(_, _, t) => *t = to,
            _ => {}
        }
    }
    fn new_tmp(&mut self, n: usize) -> usize {
        self.tmp += n;
        self.tmp - n
    }

    // ---------------------------------------------------- expressions

    fn bin_level(&self, level: u8) -> Option<Op> {
        use Op::*;
        let t = self.peek()?;
        let op = match (level, t) {
            (8, Tok::Id(w)) if w.eq_ignore_ascii_case("OR") => Or,
            (7, Tok::Id(w)) if w.eq_ignore_ascii_case("AND") => And,
            (7, Tok::Id(w)) if w.eq_ignore_ascii_case("XOR") => Xor,
            (6, Tok::P("&")) => BAnd,
            (6, Tok::P("|")) => BOr,
            (6, Tok::P("^")) => BXor,
            (5, Tok::P("<")) => Lt,
            (5, Tok::P("<=")) => Le,
            (5, Tok::P(">")) => Gt,
            (5, Tok::P(">=")) => Ge,
            (5, Tok::P("<>")) => Ne,
            (5, Tok::P("=")) => Eq,
            (4, Tok::P("<<")) => Shl,
            (4, Tok::P(">>")) => Shr,
            (3, Tok::P("+")) => Add,
            (3, Tok::P("-")) => Sub,
            (2, Tok::P("*")) => Mul,
            (2, Tok::P("/")) => Div,
            (2, Tok::P("%")) => Mod,
            (2, Tok::Id(w)) if w.eq_ignore_ascii_case("DIV") => IDiv,
            (2, Tok::Id(w)) if w.eq_ignore_ascii_case("MOD") => Mod,
            _ => return None,
        };
        Some(op)
    }

    fn expr(&mut self) -> PR<Expr> {
        self.expr_level(8)
    }

    fn expr_level(&mut self, level: u8) -> PR<Expr> {
        if level == 1 {
            return self.unary();
        }
        let mut l = self.expr_level(level - 1)?;
        while let Some(op) = self.bin_level(level) {
            self.i += 1;
            let r = self.expr_level(level - 1)?;
            l = Expr::Bin(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn unary(&mut self) -> PR<Expr> {
        if self.eat("-") {
            return Ok(Expr::Un(Op::Neg, Box::new(self.unary()?)));
        }
        if self.eat("+") {
            return self.unary();
        }
        if self.eat("~") {
            return Ok(Expr::Un(Op::BNot, Box::new(self.unary()?)));
        }
        if self.is_word("NOT") {
            self.i += 1;
            // (as the real program: NOT 1=2 is (NOT 1)=2)
            let e = self.unary()?;
            return Ok(Expr::Un(Op::Not, Box::new(e)));
        }
        self.primary()
    }

    fn args(&mut self) -> PR<Vec<Option<Expr>>> {
        // after "(": expressions separated by ; up to ")"
        let mut v = Vec::new();
        if self.eat(")") {
            return Ok(v);
        }
        loop {
            if self.is_p(";") || self.is_p(")") {
                v.push(None);
            } else {
                v.push(Some(self.expr()?));
            }
            if self.eat(")") {
                break;
            }
            if !self.eat(";") && !self.eat(",") {
                return self.err("; or ) expected");
            }
        }
        Ok(v)
    }

    fn primary(&mut self) -> PR<Expr> {
        let Some((t, _)) = self.t.get(self.i).cloned() else { return self.err("The macro ends in the middle of a command") };
        self.i += 1;
        Ok(match t {
            Tok::Num(n) => Expr::Lit(Val::Num(n)),
            Tok::Unit(n) => Expr::Lit(Val::Unit(n)),
            Tok::Str(s) => Expr::Lit(Val::Str(s)),
            Tok::P("(") => {
                let e = self.expr()?;
                self.expect(")")?;
                e
            }
            Tok::P("{") => {
                let mut v = Vec::new();
                if !self.eat("}") {
                    loop {
                        v.push(self.expr()?);
                        if self.eat("}") {
                            break;
                        }
                        if !self.eat(";") && !self.eat(",") {
                            return self.err("; or } expected");
                        }
                    }
                }
                Expr::Arr(v)
            }
            Tok::P("&") => self.primary()?,
            Tok::Id(n) if n.ends_with('!') => Expr::Enum(n),
            Tok::Id(n) if n.starts_with('?') => Expr::SysVar(n[1..].to_string()),
            Tok::Id(n) => {
                if self.eat("(") {
                    let a = self.args()?;
                    if !FUNCS.iter().any(|f| f.eq_ignore_ascii_case(&n)) {
                        self.used.push((n.clone(), self.line()));
                    }
                    Expr::Call(n, a)
                } else if self.eat("[") {
                    if self.eat("]") {
                        Expr::WholeArr(n)
                    } else {
                        let e = self.index()?;
                        Expr::Var(n, Some(Box::new(e)))
                    }
                } else {
                    Expr::Var(n, None)
                }
            }
            Tok::P(p) => return self.err(&format!("{p} is not expected here")),
        })
    }

    /// After `[`: the index up to `]`; `[i,j]` (two dimensions) is an array of the two.
    fn index(&mut self) -> PR<Expr> {
        let mut v = vec![self.expr()?];
        while self.eat(",") {
            v.push(self.expr()?);
        }
        self.expect("]")?;
        Ok(if v.len() == 1 { v.pop().unwrap() } else { Expr::Arr(v) })
    }

    /// A variable to assign to: `Name`, `Name[i]`, `INDIRECT(text)`.
    fn lvalue(&mut self) -> PR<Expr> {
        let e = self.primary()?;
        match &e {
            Expr::Var(..) | Expr::WholeArr(_) => Ok(e),
            Expr::Call(n, _) if n.eq_ignore_ascii_case("INDIRECT") => Ok(e),
            _ => self.err("A variable is expected here"),
        }
    }

    /// A name written without quotation marks: a label, a procedure.
    fn name(&mut self) -> PR<String> {
        match self.t.get(self.i).map(|x| x.0.clone()) {
            Some(Tok::Id(n)) => {
                self.i += 1;
                Ok(n)
            }
            Some(Tok::Str(n)) => {
                self.i += 1;
                Ok(n)
            }
            Some(Tok::Num(n)) => {
                self.i += 1;
                Ok(num_text(n))
            }
            _ => self.err("A name is expected here"),
        }
    }

    fn paren_name(&mut self) -> PR<String> {
        self.expect("(")?;
        let n = self.name()?;
        self.expect(")")?;
        Ok(n)
    }

    fn paren_expr(&mut self) -> PR<Expr> {
        self.expect("(")?;
        let e = self.expr()?;
        self.expect(")")?;
        Ok(e)
    }

    // ----------------------------------------------------- statements

    fn loop_block(&mut self) -> Option<usize> {
        self.blocks.iter().rposition(|(b, _)| matches!(b, Block::While { .. } | Block::Repeat { .. } | Block::For { .. }))
    }

    fn close_case(&mut self, line: u32) -> PR<usize> {
        // before CASEOF / DEFAULT / ENDSWITCH: leave the case that ends here
        let Some(k) = self.blocks.iter().rposition(|(b, _)| matches!(b, Block::Switch { .. })) else { return self.err("There is no SWITCH for this") };
        if k != self.blocks.len() - 1 {
            return self.err("A statement inside the SWITCH is not closed");
        }
        let any = matches!(&self.blocks[k].0, Block::Switch { any: true, .. });
        if any {
            let j = self.emit(Ins::Jmp(0), line);
            if let Block::Switch { jend, .. } = &mut self.blocks[k].0 {
                jend.push(j);
            }
        }
        let at = self.here();
        if let Block::Switch { pending, .. } = &mut self.blocks[k].0 {
            if let Some(p) = pending.take() {
                self.patch(p, at);
            }
        }
        Ok(k)
    }

    fn statement(&mut self) -> PR<()> {
        let line = self.line();
        let Some(Tok::Id(word)) = self.peek().cloned() else {
            // (a stray ; or : between commands does no harm)
            if self.eat(";") || self.eat(":") {
                return Ok(());
            }
            self.i += 1;
            return self.err("A command is expected here");
        };
        // assignment: Name = …, Name := …, Name[i] = …, INDIRECT("name") := …
        let save = self.i;
        if word.eq_ignore_ascii_case("INDIRECT") {
            let lv = self.lvalue()?;
            if !self.eat(":=") && !self.eat("=") {
                return self.err(":= expected");
            }
            let e = self.expr()?;
            self.emit(Ins::Assign(lv, e), line);
            return Ok(());
        }
        if !word.ends_with('!') && !word.starts_with('?') {
            self.i += 1;
            let mut idx = None;
            let mut ok = true;
            if self.is_p("[") {
                self.i += 1;
                if self.eat("]") {
                    idx = None;
                } else {
                    match self.index() {
                        Ok(e) => idx = Some(Box::new(e)),
                        Err(_) => ok = false,
                    }
                }
            }
            if ok && (self.eat(":=") || self.eat("=")) {
                let e = self.expr()?;
                self.emit(Ins::Assign(Expr::Var(word, idx), e), line);
                return Ok(());
            }
            self.i = save;
        }
        self.i += 1;
        let up = word.to_uppercase();
        match up.as_str() {
            "IF" => {
                let c = self.paren_expr()?;
                let jz = self.emit(Ins::Jz(c, 0), line);
                self.blocks.push((Block::If { jz, jend: vec![] }, line));
            }
            "ELSE" => {
                let j = self.emit(Ins::Jmp(0), line);
                let at = self.here();
                match self.blocks.last_mut() {
                    Some((Block::If { jz, jend }, _)) if *jz != usize::MAX => {
                        jend.push(j);
                        let z = std::mem::replace(jz, usize::MAX);
                        self.patch(z, at);
                    }
                    _ => return self.err("ELSE without IF"),
                }
            }
            "ENDIF" => match self.blocks.pop() {
                Some((Block::If { jz, jend }, _)) => {
                    let at = self.here();
                    if jz != usize::MAX {
                        self.patch(jz, at);
                    }
                    for j in jend {
                        self.patch(j, at);
                    }
                }
                other => {
                    self.blocks.extend(other);
                    return self.err("ENDIF without IF");
                }
            },
            "WHILE" => {
                let top = self.here();
                let c = self.paren_expr()?;
                let jz = self.emit(Ins::Jz(c, 0), line);
                self.blocks.push((Block::While { top, jz, breaks: vec![] }, line));
            }
            "ENDWHILE" => match self.blocks.pop() {
                Some((Block::While { top, jz, breaks }, _)) => {
                    self.emit(Ins::Jmp(top), line);
                    let at = self.here();
                    self.patch(jz, at);
                    for j in breaks {
                        self.patch(j, at);
                    }
                }
                other => {
                    self.blocks.extend(other);
                    return self.err("ENDWHILE without WHILE");
                }
            },
            "REPEAT" => {
                let top = self.here();
                self.blocks.push((Block::Repeat { top, breaks: vec![], nexts: vec![] }, line));
            }
            "UNTIL" => match self.blocks.pop() {
                Some((Block::Repeat { top, breaks, nexts }, _)) => {
                    let at = self.here();
                    for j in nexts {
                        self.patch(j, at);
                    }
                    let c = self.paren_expr()?;
                    self.emit(Ins::Jz(c, top), line);
                    let at = self.here();
                    for j in breaks {
                        self.patch(j, at);
                    }
                }
                other => {
                    self.blocks.extend(other);
                    return self.err("UNTIL without REPEAT");
                }
            },
            "FORNEXT" => {
                self.expect("(")?;
                let var = self.lvalue()?;
                self.expect(";")?;
                let start = self.expr()?;
                self.expect(";")?;
                let stop = self.expr()?;
                let step = if self.eat(";") { self.expr()? } else { Expr::Lit(Val::Num(1.0)) };
                self.expect(")")?;
                let n = self.new_tmp(2);
                self.emit(Ins::Assign(var.clone(), start), line);
                self.emit(Ins::Tmp(n, stop), line);
                self.emit(Ins::Tmp(n + 1, step), line);
                let top = self.here();
                let jz = self.emit(Ins::ForTest(var.clone(), n, 0), line);
                self.blocks.push((Block::For { top, jz, breaks: vec![], nexts: vec![], step: Some(Ins::ForStep(var, n + 1)) }, line));
            }
            "FOR" => {
                self.expect("(")?;
                let var = self.lvalue()?;
                self.expect(";")?;
                let start = self.expr()?;
                self.expect(";")?;
                let cond = self.expr()?;
                self.expect(";")?;
                let inc = self.expr()?;
                self.expect(")")?;
                self.emit(Ins::Assign(var.clone(), start), line);
                let top = self.here();
                let jz = self.emit(Ins::Jz(cond, 0), line);
                self.blocks.push((Block::For { top, jz, breaks: vec![], nexts: vec![], step: Some(Ins::Assign(var, inc)) }, line));
            }
            "FOREACH" => {
                self.expect("(")?;
                let var = self.lvalue()?;
                self.expect(";")?;
                let arr = self.expr()?;
                self.expect(")")?;
                let n = self.new_tmp(2);
                self.emit(Ins::Tmp(n, arr), line);
                self.emit(Ins::Tmp(n + 1, Expr::Lit(Val::Num(1.0))), line);
                let top = self.here();
                let jz = self.emit(Ins::Each(var, n, 0), line);
                self.blocks.push((Block::For { top, jz, breaks: vec![], nexts: vec![], step: None }, line));
            }
            "ENDFOR" => match self.blocks.pop() {
                Some((Block::For { top, jz, breaks, nexts, step }, _)) => {
                    let at = self.here();
                    for j in nexts {
                        self.patch(j, at);
                    }
                    if let Some(s) = step {
                        self.emit(s, line);
                    }
                    self.emit(Ins::Jmp(top), line);
                    let at = self.here();
                    self.patch(jz, at);
                    for j in breaks {
                        self.patch(j, at);
                    }
                }
                other => {
                    self.blocks.extend(other);
                    return self.err("ENDFOR without FORNEXT, FOREACH or FOR");
                }
            },
            "BREAK" => {
                let j = self.emit(Ins::Jmp(0), line);
                // the innermost loop or SWITCH
                match self.blocks.iter_mut().rev().find(|(b, _)| matches!(b, Block::While { .. } | Block::Repeat { .. } | Block::For { .. } | Block::Switch { .. })) {
                    Some((Block::While { breaks, .. } | Block::Repeat { breaks, .. } | Block::For { breaks, .. }, _)) => breaks.push(j),
                    Some((Block::Switch { jend, .. }, _)) => jend.push(j),
                    _ => return self.err("BREAK outside a loop"),
                }
            }
            "NEXT" => {
                let Some(k) = self.loop_block() else { return self.err("NEXT outside a loop") };
                match &self.blocks[k].0 {
                    Block::While { top, .. } => {
                        let top = *top;
                        self.emit(Ins::Jmp(top), line);
                    }
                    _ => {
                        let j = self.emit(Ins::Jmp(0), line);
                        if let Block::Repeat { nexts, .. } | Block::For { nexts, .. } = &mut self.blocks[k].0 {
                            nexts.push(j);
                        }
                    }
                }
            }
            "SWITCH" => {
                let e = self.paren_expr()?;
                let tmp = self.new_tmp(1);
                self.emit(Ins::Tmp(tmp, e), line);
                self.blocks.push((Block::Switch { tmp, pending: None, jend: vec![], conts: vec![], any: false }, line));
            }
            "CASEOF" => {
                let k = self.close_case(line)?;
                let mut v = vec![self.expr()?];
                while self.eat(";") || self.eat(",") {
                    v.push(self.expr()?);
                }
                self.expect(":")?;
                let Block::Switch { tmp, .. } = self.blocks[k].0 else { unreachable!() };
                let c = self.emit(Ins::Case(tmp, v, 0), line);
                let at = self.here();
                if let Block::Switch { pending, conts, any, .. } = &mut self.blocks[k].0 {
                    *pending = Some(c);
                    *any = true;
                    for j in std::mem::take(conts) {
                        if let Ins::Jmp(t) = &mut self.p.ins[j] {
                            *t = at;
                        }
                    }
                }
            }
            "DEFAULT" => {
                let k = self.close_case(line)?;
                self.eat(":");
                let at = self.here();
                if let Block::Switch { conts, any, .. } = &mut self.blocks[k].0 {
                    *any = true;
                    for j in std::mem::take(conts) {
                        if let Ins::Jmp(t) = &mut self.p.ins[j] {
                            *t = at;
                        }
                    }
                }
            }
            "CONTINUE" => {
                let j = self.emit(Ins::Jmp(0), line);
                match self.blocks.iter_mut().rev().find(|(b, _)| matches!(b, Block::Switch { .. })) {
                    Some((Block::Switch { conts, .. }, _)) => conts.push(j),
                    _ => return self.err("CONTINUE outside SWITCH"),
                }
            }
            "ENDSWITCH" => {
                let k = self.close_case(line)?;
                let at = self.here();
                if let Some((Block::Switch { jend, conts, .. }, _)) = self.blocks.pop() {
                    for j in jend.into_iter().chain(conts) {
                        self.patch(j, at);
                    }
                }
                let _ = k;
            }
            "LABEL" => {
                let n = self.paren_name()?.to_uppercase();
                let at = self.here();
                if self.p.labels.insert((self.scope, n.clone()), at).is_some() {
                    return self.err(&format!("The label {n} is defined twice"));
                }
                self.emit(Ins::Nop, line);
            }
            "GO" => {
                let n = self.paren_name()?;
                self.emit(Ins::Go(n), line);
            }
            "CALL" => {
                let n = self.paren_name()?;
                self.emit(Ins::Call(n), line);
            }
            "RETURN" => {
                let e = if self.is_p("(") {
                    self.i += 1;
                    if self.eat(")") {
                        None
                    } else {
                        let e = self.expr()?;
                        self.expect(")")?;
                        Some(e)
                    }
                } else {
                    None
                };
                self.emit(Ins::Ret(e), line);
            }
            "QUIT" => {
                if self.eat("(") {
                    self.expect(")")?;
                }
                self.emit(Ins::Quit, line);
            }
            "ONCANCEL" | "ONERROR" | "ONNOTFOUND" => {
                let c = match up.as_str() {
                    "ONCANCEL" => Cond::Cancel,
                    "ONERROR" => Cond::Error,
                    _ => Cond::NotFound,
                };
                let call = self.is_word("CALL");
                if call {
                    self.i += 1;
                }
                // without a label (`ONERROR()`): the condition stops the macro again
                let n = if !call && (!self.is_p("(") || matches!(self.t.get(self.i + 1), Some((Tok::P(")"), _)))) {
                    if self.eat("(") {
                        self.expect(")")?;
                    }
                    String::new()
                } else {
                    self.paren_name()?
                };
                self.emit(Ins::On(c, n, call), line);
            }
            "PROCEDURE" | "FUNCTION" => {
                if self.blocks.iter().any(|(b, _)| matches!(b, Block::Proc { .. })) {
                    return self.err("A PROCEDURE or FUNCTION inside another one");
                }
                let n = self.name()?.to_uppercase();
                let mut params = Vec::new();
                if self.eat("(") && !self.eat(")") {
                    loop {
                        let by_ref = self.eat("&");
                        let p = self.name()?.to_uppercase();
                        if self.eat("[") {
                            self.expect("]")?;
                        }
                        params.push((p, by_ref));
                        if self.eat(")") {
                            break;
                        }
                        if !self.eat(";") && !self.eat(",") {
                            return self.err("; or ) expected");
                        }
                    }
                }
                // (the main body that runs into a PROCEDURE or FUNCTION ends there, as in the real 6.2;
                // what stands behind its end is reached only by a jump)
                if self.main_scope == 0 {
                    self.emit(Ins::End, line);
                }
                let skip = self.emit(Ins::Jmp(0), line);
                let outer = self.scope;
                self.p.parent.push(self.main_scope);
                self.scope = (self.p.parent.len() - 1) as u32;
                let entry = self.here();
                // (a procedure of the macro itself goes before one of a used file)
                let pr = Proc { entry, params, func: up == "FUNCTION", scope: self.scope };
                if self.main_scope == 0 {
                    self.p.procs.insert(n, pr);
                } else {
                    self.p.procs.entry(n).or_insert(pr);
                }
                self.blocks.push((Block::Proc { skip, outer_scope: outer }, line));
            }
            "ENDPROC" | "ENDFUNC" => match self.blocks.pop() {
                Some((Block::Proc { skip, outer_scope }, _)) => {
                    self.emit(Ins::End, line);
                    let at = self.here();
                    self.patch(skip, at);
                    self.scope = outer_scope;
                }
                other => {
                    self.blocks.extend(other);
                    return self.err(&format!("{up} without its beginning"));
                }
            },
            "USE" => {
                self.expect("(")?;
                let Some(Tok::Str(file)) = self.peek().cloned() else { return self.err("USE needs a file name in quotation marks") };
                self.i += 1;
                self.expect(")")?;
                self.use_file(&file, line)?;
            }
            "ASSIGN" => {
                self.expect("(")?;
                // (a variable, or an expression that gives the variable's name: ASSIGN("MT"+x;1))
                let var = self.expr()?;
                self.expect(";")?;
                let e = self.expr()?;
                self.expect(")")?;
                self.emit(Ins::Assign(var, e), line);
            }
            "ENDIFPLATFORM" => {}
            "IFPLATFORM" => {
                if self.eat("(") {
                    self.args()?;
                }
            }
            _ => {
                let a = if self.eat("(") { self.args()? } else { Vec::new() };
                self.used.push((word.clone(), line));
                self.emit(Ins::Cmd(word, a), line);
            }
        }
        Ok(())
    }

    /// USE("file"): the procedures and functions of another macro.
    fn use_file(&mut self, file: &str, line: u32) -> PR<()> {
        let key = file.to_uppercase();
        if self.used_files.contains(&key) {
            return Ok(());
        }
        self.used_files.push(key);
        let Some(src) = (self.loader)(file) else {
            return Err(CompileError { line, msg: format!("The macro {file} named in USE was not found") });
        };
        let toks = lex(&src).map_err(|(_, m)| CompileError { line, msg: format!("{file}: {m}") })?;
        // compile it apart (its main body is never run) and add it behind a jump
        let skip = self.emit(Ins::Jmp(0), line);
        let saved_t = std::mem::replace(&mut self.t, toks);
        let saved = (self.i, self.scope, self.main_scope, std::mem::take(&mut self.blocks));
        self.i = 0;
        self.p.parent.push(0);
        let s = (self.p.parent.len() - 1) as u32;
        self.p.parent[s as usize] = s;
        self.scope = s;
        self.main_scope = s;
        let before = self.errs.len();
        self.body();
        for e in self.errs.drain(before..).collect::<Vec<_>>() {
            self.errs.push(CompileError { line, msg: format!("{file}, line {}: {}", e.line, e.msg) });
        }
        self.emit(Ins::End, line);
        self.t = saved_t;
        (self.i, self.scope, self.main_scope, self.blocks) = saved;
        let at = self.here();
        self.patch(skip, at);
        Ok(())
    }

    fn body(&mut self) {
        while self.i < self.t.len() {
            if let Err(e) = self.statement() {
                self.errs.push(e);
                // go on with the next line
                let l = self.t.get(self.i.saturating_sub(1)).map(|x| x.1).unwrap_or(0);
                while self.i < self.t.len() && self.t[self.i].1 <= l {
                    self.i += 1;
                }
                if self.errs.len() > 50 {
                    break;
                }
            }
        }
        for (b, line) in std::mem::take(&mut self.blocks) {
            let what = match b {
                Block::If { .. } => "IF without ENDIF",
                Block::While { .. } => "WHILE without ENDWHILE",
                Block::Repeat { .. } => "REPEAT without UNTIL",
                Block::For { .. } => "A FOR loop without ENDFOR",
                Block::Switch { .. } => "SWITCH without ENDSWITCH",
                Block::Proc { skip, outer_scope } => {
                    // (6.2 accepts a last PROCEDURE that runs to the end of the file)
                    self.emit(Ins::End, line);
                    let at = self.here();
                    self.patch(skip, at);
                    self.scope = outer_scope;
                    continue;
                }
            };
            self.errs.push(CompileError { line, msg: what.to_string() });
        }
    }
}

/// Is `name` a command the language knows (of the table, or a word)?
pub fn known_command(name: &str) -> bool {
    cmd_index(name).is_some() || WORDS.iter().any(|w| w.eq_ignore_ascii_case(name)) || FUNCS.iter().any(|w| w.eq_ignore_ascii_case(name))
}

/// Compile a macro.  `loader` gives the source of a file named in USE.
pub fn compile(src: &str, loader: &dyn Fn(&str) -> Option<String>) -> Result<Program, Vec<CompileError>> {
    let t = match lex(src) {
        Ok(t) => t,
        Err((line, msg)) => return Err(curly_hint(src, vec![CompileError { line, msg }])),
    };
    let mut c = Compiler { t, i: 0, p: Program::default(), errs: vec![], blocks: vec![], scope: 0, main_scope: 0, tmp: 0, used: vec![], loader, used_files: vec![] };
    c.p.parent.push(0);
    // (the lines as the lexer counts them: a hard return inside a text is one too)
    c.p.source = src.split(['\n', HRT_IN_TEXT]).map(|l| l.trim_end_matches('\r').to_string()).collect();
    c.body();
    let line = c.t.last().map(|x| x.1).unwrap_or(1);
    c.emit(Ins::End, line);
    // every label that is jumped to, every command that is called
    for (k, ins) in c.p.ins.iter().enumerate() {
        let (Ins::Go(n) | Ins::Call(n) | Ins::On(_, n, _)) = ins else { continue };
        if n.is_empty() && matches!(ins, Ins::On(..)) {
            continue;
        }
        let is_proc = matches!(ins, Ins::On(_, _, true)) && c.p.procs.contains_key(&n.to_uppercase());
        if c.p.label(c.p.scopes[k], n).is_none() && !is_proc {
            c.errs.push(CompileError { line: c.p.lines[k], msg: format!("The label {n} is not defined") });
        }
    }
    // (with a USE, 6.2 takes an unknown name for a PROCEDURE of a used
    // file, looked for when it is called: so here; it then stops the
    // macro, named, if it is reached)
    for (n, line) in c.used.iter().filter(|_| c.used_files.is_empty()) {
        let is_label = c.p.labels.keys().any(|(_, l)| l.eq_ignore_ascii_case(n));
        if !c.p.procs.contains_key(&n.to_uppercase()) && !known_command(n) && !is_label {
            c.errs.push(CompileError { line: *line, msg: format!("{n} is not a macro command") });
        }
    }
    if c.errs.is_empty() {
        Ok(c.p)
    } else {
        c.errs.sort_by_key(|e| e.line);
        Err(curly_hint(src, c.errs))
    }
}

/// An error on a line where a curly quotation mark (“ ” „) stands beside
/// a straight one (a text copied from a page or a mail, `Type(“2")`): the
/// message says so plainly.  (A text between two curly marks is a text,
/// as 6.2 plays it; one curly and one straight mark are not a pair.)
pub fn curly_hint(src: &str, mut errs: Vec<CompileError>) -> Vec<CompileError> {
    let lines: Vec<&str> = src.split(['\n', HRT_IN_TEXT]).collect();
    let curly = |l: &str| l.contains(['\u{201c}', '\u{201d}', '\u{201e}']);
    for e in errs.iter_mut() {
        let k = (e.line as usize).saturating_sub(1);
        let here = lines.get(k).copied().unwrap_or("");
        // (a text with no closing mark is counted from its start; the
        // curly mark may be on the line before the one named)
        let near = [Some(here), k.checked_sub(1).and_then(|j| lines.get(j).copied())];
        if near.iter().flatten().any(|l| curly(l) && (l.contains('"') || l.matches(['\u{201c}', '\u{201d}', '\u{201e}']).count() % 2 == 1)) {
            // (first: the list of errors cuts a long line at its end)
            e.msg = format!("Curly quote: type a straight \" -- {}", e.msg);
        }
    }
    errs
}

// ================================================================== files

/// What kind of macro a `.WPM` file holds.
#[derive(Debug, PartialEq)]
pub enum Kind {
    /// A keystroke macro of 5.1.
    Wp51,
    /// A command macro of 6.x: its source text.
    Wp6(String),
    /// A 6.x macro in compiled form only (the coaches of 6.2).
    Compiled,
    /// Plain text: taken as the source of a command macro.
    Text(String),
    Unknown,
}

fn rd16(d: &[u8], o: usize) -> usize {
    d.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize).unwrap_or(0)
}

/// The source text of a 6.x macro: the document area as plain text (hard
/// returns end the lines, soft returns and spaces are spaces, tabs are
/// tabs, extended characters are themselves, every other code is dropped).
pub fn source_of(d: &[u8]) -> String {
    const FIX: [usize; 15] = [4, 5, 3, 3, 3, 3, 4, 4, 4, 5, 5, 6, 6, 8, 8];
    let mut i = d.get(4..8).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize).unwrap_or(d.len());
    let mut out = Src::default();
    while i < d.len() {
        let c = d[i];
        match c {
            0x00..=0x1F => i += 1,
            0x20..=0x7F => {
                out.push(c as char);
                i += 1;
            }
            0x80..=0xCF => {
                match c {
                    0x80 | 0x81 | 0xCF => out.push(' '),
                    0x84 => out.push('-'),
                    0xCC | 0xC7 | 0xCA | 0xCB | 0xCD | 0xCE => out.push('\n'),
                    _ => {}
                }
                i += 1;
            }
            0xD0..=0xEF => {
                let size = rd16(d, i + 2);
                let sub = d.get(i + 1).copied().unwrap_or(0);
                match (c, sub) {
                    (0xD0, 4..=7 | 9) => out.push('\n'),
                    (0xD0, 1..=3) => out.push(' '),
                    (0xE0, _) => out.push('\t'),
                    _ => {}
                }
                i += size.max(4);
            }
            0xF0..=0xFE => {
                if c == 0xF0 && i + 2 < d.len() {
                    crate::wpchars::wp_to_string(d[i + 2], d[i + 1] as u16).chars().for_each(|c| out.push(c));
                }
                i += FIX[(c - 0xF0) as usize];
            }
            0xFF => i += 1,
        }
    }
    out.s
}

/// What `source_of` puts for a hard return inside a text: the lexer counts
/// the line and leaves it out of the text.
pub const HRT_IN_TEXT: char = '\u{1F}';

/// The source text being taken out of a macro document: a hard return
/// inside a text in quotation marks is not part of the text (6.2 plays
/// `Type("a[HRt]b")` as "ab"; a long text wraps in the document).
#[derive(Default)]
struct Src {
    s: String,
    /// The closing mark of the text we are in.
    quote: Option<char>,
    comment: bool,
}

impl Src {
    fn push(&mut self, c: char) {
        match (self.quote, c) {
            // (a mark the lexer drops, counting the line)
            (Some(_), '\n') => {
                self.s.push(HRT_IN_TEXT);
                return;
            }
            (Some(q), _) if c == q || (q == '\u{201d}' && c == '\u{201c}') => self.quote = None,
            (Some(_), _) => {}
            (None, '\n') => self.comment = false,
            (None, _) if self.comment => {}
            // (after a number it is the inch mark: 0.3")
            (None, '"') if self.s.ends_with(|c: char| c.is_ascii_digit() || c == '.') => {}
            (None, '"') => self.quote = Some('"'),
            (None, '\u{201c}' | '\u{201d}') => self.quote = Some('\u{201d}'),
            (None, '/') if self.s.ends_with('/') => self.comment = true,
            _ => {}
        }
        self.s.push(c);
    }
}

pub fn kind_of(d: &[u8]) -> Kind {
    if d.len() >= 16 && d[..4] == [0xFF, b'W', b'P', b'C'] {
        return match (d[8], d[9], d[10]) {
            (1, 0x01, _) => Kind::Wp51,
            (1, 0x0A, v) if v >= 2 => Kind::Wp6(source_of(d)),
            (1, 0x48, _) => Kind::Compiled,
            _ => Kind::Unknown,
        };
    }
    match std::str::from_utf8(d) {
        Ok(s) if !s.contains('\0') && !s.trim().is_empty() => Kind::Text(s.replace("\r\n", "\n")),
        _ => Kind::Unknown,
    }
}

/// The macros a 6.x keyboard file (`.WPK`, file type 3 of version 2.x)
/// holds: every macro is a whole macro file inside a prefix packet of type
/// 5; their descriptions are in packet 4.  Gives the source of each (None
/// for one in compiled form only), in the order of the packets.  Which key
/// plays which macro (packets 1 and 2) is not decoded.
#[cfg(test)]
pub fn keyboard_macros(d: &[u8]) -> Vec<Option<String>> {
    let mut out = Vec::new();
    if d.len() < 32 || d[..4] != [0xFF, b'W', b'P', b'C'] || d[9] != 3 || d[10] < 2 {
        return out;
    }
    let n = rd16(d, 18);
    for k in 1..n {
        let e = 16 + 14 * k;
        let Some(ent) = d.get(e..e + 14) else { break };
        let (size, off) = (u32::from_le_bytes([ent[6], ent[7], ent[8], ent[9]]) as usize, u32::from_le_bytes([ent[10], ent[11], ent[12], ent[13]]) as usize);
        if ent[1] != 5 {
            continue;
        }
        out.push(match d.get(off..off.saturating_add(size)).map(kind_of) {
            Some(Kind::Wp6(s)) => Some(s),
            _ => None,
        });
    }
    out
}

/// The source as the elements of a document (the macro editor, the writer).
pub fn source_els(src: &str) -> Vec<crate::doc::El> {
    use crate::doc::{Code, El};
    src.chars()
        .filter(|c| *c != '\r')
        .map(|c| match c {
            '\n' => El::Code(Code::HRt),
            '\t' => El::Code(Code::Tab),
            c => El::Ch(c),
        })
        .collect()
}

/// The text of a document that holds a macro's source.
pub fn els_source(els: &[crate::doc::El]) -> String {
    use crate::doc::{Code, El};
    let mut s = String::new();
    for e in els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HRt | Code::HPg) => s.push('\n'),
            El::Code(Code::Tab | Code::Indent | Code::DblIndent | Code::Center | Code::CenterDot | Code::FlushRight) => s.push('\t'),
            El::Code(Code::HardSpace) => s.push(' '),
            El::Code(Code::HardHyphen) => s.push('-'),
            _ => {}
        }
    }
    s
}

/// A 6.x macro file with this source: a 6.x document of the text (6.2
/// compiles it itself when the macro is first played there).
pub fn encode(src: &str) -> Vec<u8> {
    let mut doc = crate::doc::Document::new();
    doc.els = source_els(src);
    crate::fmt_wp6w::write(&doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn numbers_and_measurements_as_6_2_shows_them() {
        assert_eq!(num_text(3.5), "3.5");
        assert_eq!(num_text(1.0 / 3.0), "0.33333333");
        assert_eq!(num_text(2.0 / 3.0), "0.66666667");
        assert_eq!(num_text(0.1 + 0.2), "0.3");
        assert_eq!(num_text(123456789.5), "123456789.5");
        assert_eq!(unit_text(200.0), "0.167\"");
        assert_eq!(unit_text(945.0), "0.788\"");
        assert_eq!(unit_text(1250.0), "1.04\"");
        assert_eq!(unit_text(1.0), "0.001\"");
        assert_eq!(unit_text(18000.0), "15\"");
        assert_eq!(unit_text_in(1200.0, 2), "2.54c");
    }

    #[test]
    fn lexer_units_strings_comments() {
        let t: Vec<Tok> = lex("x:=1.5\" // c\nType(\"a\"\"b\") 12p 2c 3 On! ?Page a<>b").unwrap().into_iter().map(|x| x.0).collect();
        assert_eq!(t[0], Tok::Id("x".into()));
        assert_eq!(t[1], Tok::P(":="));
        assert_eq!(t[2], Tok::Unit(1800.0));
        assert_eq!(t[5], Tok::Str("a\"b".into()));
        assert_eq!(t[7], Tok::Unit(200.0));
        assert_eq!(t[8], Tok::Unit(945.0));
        assert_eq!(t[9], Tok::Num(3.0));
        assert_eq!(t[10], Tok::Id("On!".into()));
        assert_eq!(t[11], Tok::Id("?Page".into()));
        assert_eq!(t[13], Tok::P("<>"));
        assert!(lex("Type(\"abc)").is_err());
    }

    #[test]
    fn arithmetic_rules() {
        let n = Val::Num;
        let s = |x: &str| Val::Str(x.into());
        assert_eq!(binary(Op::Add, &s("a"), &n(3.0)).unwrap(), s("a3"));
        assert_eq!(binary(Op::Add, &s("5"), &n(3.0)).unwrap(), n(8.0));
        assert_eq!(binary(Op::Add, &s("a"), &s("b")).unwrap(), s("ab"));
        assert_eq!(binary(Op::Add, &Val::Unit(1200.0), &n(1.0)).unwrap(), Val::Unit(2400.0));
        assert_eq!(binary(Op::Mul, &Val::Unit(1200.0), &n(2.0)).unwrap(), n(2.0));
        assert_eq!(binary(Op::Eq, &s("abc"), &s("ABC")).unwrap(), n(0.0));
        assert_eq!(binary(Op::Eq, &s("3"), &n(3.0)).unwrap(), n(1.0));
        assert_eq!(binary(Op::Lt, &s("10"), &s("9")).unwrap(), n(1.0));
        assert_eq!(binary(Op::Lt, &n(10.0), &s("9")).unwrap(), n(0.0));
        assert_eq!(binary(Op::IDiv, &n(-7.0), &n(2.0)).unwrap(), n(-3.0));
        assert_eq!(binary(Op::Mod, &n(-7.0), &n(2.0)).unwrap(), n(-1.0));
        assert_eq!(unary(Op::BNot, &n(5.0)), n(-6.0));
        assert!(binary(Op::Div, &n(1.0), &n(0.0)).is_err());
    }

    #[test]
    fn compile_errors_have_lines() {
        let e = compile("Type(\"a\")\nIF(x=1)\nNoSuchCommandAtAll(3)\nGO(Nowhere)\n", &no).err().unwrap();
        assert!(e.iter().any(|e| e.line == 2 && e.msg.contains("IF without ENDIF")), "{e:?}");
        assert!(e.iter().any(|e| e.line == 3 && e.msg.contains("NoSuchCommandAtAll")), "{e:?}");
        assert!(e.iter().any(|e| e.line == 4 && e.msg.contains("Nowhere")), "{e:?}");
        let e = compile("ENDWHILE", &no).err().unwrap();
        assert_eq!(e[0].line, 1);
        assert!(compile("x := (1+2\nType(x)", &no).is_err());
    }

    #[test]
    fn compiles_every_structure() {
        let src = "DISPLAY(Off!)\nx:=1 y=2 A[3]:=x+y\nIF(x=1 AND NOT y=3) Type(\"a\") ELSE HardReturn ENDIF\n\
            WHILE(x<3) x:=x+1 ENDWHILE\nREPEAT x:=x-1 UNTIL(x<=0)\nFORNEXT(i;1;10;2) NEXT ENDFOR\nFOR(i;1;i<4;i+1) BREAK ENDFOR\n\
            FOREACH(k;{\"a\";\"b\"}) Type(k) ENDFOR\nSWITCH(x) CASEOF 1;2: Type(\"1\") CONTINUE CASEOF 3: HRt DEFAULT: QUIT ENDSWITCH\n\
            ONCANCEL CALL(L) ONERROR(L) CALL(L) GO(E)\nLABEL(L) RETURN\nLABEL(E)\nP(1;2) x:=F(3)\nPROCEDURE P(a;&b) LOCAL(q) ENDPROC\nFUNCTION F(a) RETURN(a*2) ENDFUNC\n";
        let p = compile(src, &no).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(p.procs.contains_key("P") && p.procs["F"].func);
        assert_eq!(p.procs["P"].params, vec![("A".to_string(), false), ("B".to_string(), true)]);
    }

    #[test]
    fn use_takes_the_procedures_of_another_file() {
        let lib = |f: &str| (f == "LIB.WPM").then(|| "Type(\"never\")\nFUNCTION Twice(a) RETURN(a*2) ENDFUNC\nPROCEDURE Hello() Type(\"hi\") ENDPROC".to_string());
        let p = compile("USE(\"LIB.WPM\")\nHello()\nType(Twice(4))", &lib).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(p.procs.contains_key("TWICE") && p.procs.contains_key("HELLO"));
        assert!(compile("USE(\"NONE.WPM\")", &lib).is_err());
    }

    #[test]
    fn table_lookups() {
        assert!(cmd_index("hardreturn").is_some());
        assert_eq!(cmd_index("HRt"), cmd_index("HardReturn"));
        assert_eq!(enum_value(cmd_index("AttributeAppearanceOn"), 0, "Bold!"), Some(12));
        assert_eq!(enum_value(None, 0, "on!"), Some(1));
        assert_eq!(enum_value(cmd_index("DLGCONTROL"), 0, "CtrlText!"), Some(7));
        assert_eq!(enum_value(cmd_index("DLGCONTROL"), 3, "StyNoBox!"), Some(32));
        assert!(is_sysvar("?BlockActive") && is_sysvar("page"));
    }

    #[test]
    fn file_kinds() {
        assert_eq!(kind_of(b"Type(\"x\")\r\nHRt"), Kind::Text("Type(\"x\")\nHRt".into()));
        let f = encode("Type(\"a\tb\")\nHardReturn\n// end");
        match kind_of(&f) {
            Kind::Wp6(s) => assert_eq!(s.trim_end(), "Type(\"a\tb\")\nHardReturn\n// end"),
            k => panic!("{k:?}"),
        }
        assert_eq!(kind_of(&crate::wpm::encode_wpm("d", &[0x41])), Kind::Wp51);
    }

    /// The macros inside the keyboards shipped with 6.2 are read and compile.
    #[test]
    fn shipped_keyboard_macros_compile() {
        let dir = std::path::Path::new("test-out/wp62/run5/c/WP62/MACROS");
        let load = |f: &str| {
            let f = f.to_uppercase();
            match kind_of(&std::fs::read(dir.join(if f.ends_with(".WPM") { f } else { f + ".WPM" })).ok()?) {
                Kind::Wp6(s) => Some(s),
                _ => None,
            }
        };
        for (file, least) in [("MACROS.WPK", 9), ("MACRO_ED.WPK", 12), ("CUAWPW52.WPK", 20)] {
            let Ok(d) = std::fs::read(dir.join(file)) else { return };
            let macros = keyboard_macros(&d);
            assert!(macros.len() >= least, "{file}: {}", macros.len());
            let (mut with_source, mut bad) = (0, Vec::new());
            for src in macros.iter().flatten() {
                with_source += 1;
                if let Err(e) = compile(src, &load) {
                    bad.push(format!("{:?}", &e[..e.len().min(2)]));
                }
            }
            println!("{file}: {} macros, {with_source} with source, {} do not compile", macros.len(), bad.len());
            assert!(bad.is_empty(), "{file}: {} of {with_source}: {:?}", bad.len(), &bad[..bad.len().min(5)]);
        }
    }

    /// Every macro shipped with 6.2 that has its source compiles.
    #[test]
    fn shipped_macros_compile() {
        let dir = std::path::Path::new("test-out/wp62/run5/c/WP62/MACROS");
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let load = |f: &str| match kind_of(&std::fs::read(dir.join(f.to_uppercase())).ok()?) {
            Kind::Wp6(s) => Some(s),
            _ => None,
        };
        let (mut n, mut compiled_only) = (0, 0);
        for e in rd.flatten() {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wpm")) {
                continue;
            }
            match kind_of(&std::fs::read(&p).unwrap()) {
                Kind::Wp6(src) => {
                    if let Err(errs) = compile(&src, &load) {
                        panic!("{}: {} errors: {:?}", p.display(), errs.len(), &errs[..errs.len().min(8)]);
                    }
                    n += 1;
                }
                Kind::Compiled => compiled_only += 1,
                k => panic!("{}: {k:?}", p.display()),
            }
        }
        assert!(n == 0 || n >= 11, "{n} with source, {compiled_only} compiled only");
    }
}
