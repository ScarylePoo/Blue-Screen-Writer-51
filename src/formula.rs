//! The formula language of table cells and floating cells: the parser,
//! the evaluator and the library of spreadsheet functions (names and
//! argument order as in the 6.x table functions), and the series of
//! Data Fill.  Nothing here knows about documents: cells are reached
//! through `Env`.
//!
//! As in 5.1 the arithmetic operators `+ - * / ^ %` are calculated strictly
//! from left to right (`1+2*2` = 6); comparisons (`= <> < > <= >=`) come
//! after them and the logical `&` and `|` last.  Use parentheses.  A
//! preference (Setup, Environment) switches to the order of 6.x and of
//! spreadsheets: powers first, then `* / %`, then `+ -` (`1+2*2` = 5).

use crate::doc::{CellNum, NegStyle, NumKind};
use std::cmp::Ordering;

thread_local! {
    static NORMAL_ORDER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The order of the arithmetic operators: false = left to right (5.1),
/// true = powers, then multiplication and division, then addition (6.x).
/// Per thread: the program's one UI thread; every test has its own.
pub fn set_normal_order(on: bool) {
    NORMAL_ORDER.with(|c| c.set(on));
}

pub fn normal_order() -> bool {
    NORMAL_ORDER.with(|c| c.get())
}

/// A value: a number, text, an empty cell, an error, or a block of cells
/// (width, cells row by row).
#[derive(Debug, Clone, PartialEq)]
pub enum V {
    Num(f64),
    Str(String),
    Empty,
    Err,
    Blk(usize, Vec<V>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ex {
    Num(f64),
    Str(String),
    /// `A1`, a name, `TABLE_A.B2`, `ROWNAME.COLNAME` (upper case).
    Ref(String),
    /// `A1:C3`.
    Range(String, String),
    /// `-x`, `!x` (not), `x%` (a hundredth).
    Un(char, Box<Ex>),
    Bin(&'static str, Box<Ex>, Box<Ex>),
    Call(String, Vec<Ex>),
}

/// Where a formula gets its cells from.
pub trait Env {
    /// The value of a reference, or of the block from `a` to `b`.
    fn get(&mut self, a: &str, b: Option<&str>) -> V;
    /// The cell in column `col`, row `row` (from 0) of the formula's table.
    fn at(&mut self, col: usize, row: usize) -> V;
    /// (row, column) of the cell the formula is in, from 0.
    fn here(&self) -> Option<(usize, usize)>;
    /// Now, as a date value (days, with the time of day as the fraction).
    fn now(&self) -> f64;
}

// ================================================================ functions

/// Name, fewest and most arguments (255 = any number), the arguments, and
/// what it gives.  In alphabetical order (the list of Table Edit, Math,
/// Functions).
pub const FUNCS: &[(&str, u8, u8, &str, &str)] = &[
    ("ABS", 1, 1, "number", "The number without its sign"),
    ("ACOS", 1, 1, "number", "Angle (radians) whose cosine is the number"),
    ("AND", 1, 255, "list", "1 when every value in the list is not zero"),
    ("ASIN", 1, 1, "number", "Angle (radians) whose sine is the number"),
    ("ATAN", 1, 1, "number", "Angle (radians) whose tangent is the number"),
    ("ATAN2", 2, 2, "x, y", "Angle (radians) of the point x, y"),
    ("AVE", 1, 255, "list", "Mean of the numbers in the list"),
    ("AVERAGE", 1, 255, "list", "The same as AVE"),
    ("BLOCK", 4, 4, "column1, row1, column2, row2", "The cells between two corners given as numbers"),
    ("CELL", 1, 2, "column, row  or  text", "The cell at a column and row number, or with an address given as text"),
    ("CHAR", 1, 1, "number", "The character with this code"),
    ("CHOOSE", 2, 255, "number, list", "The item of the list at this position"),
    ("CODE", 1, 1, "text", "Code of the first character"),
    ("COL", 0, 0, "", "Number of the column the formula is in"),
    ("CONCAT", 1, 255, "list", "All texts of the list joined into one"),
    ("COS", 1, 1, "number", "Cosine of an angle in radians"),
    ("COUNT", 1, 255, "list", "How many numbers the list has"),
    ("CURRENCY", 1, 1, "number", "The number written as an amount of money"),
    ("DATE", 0, 0, "", "Today's date as text"),
    ("DATETEXT", 1, 1, "date value", "A date value written out as a date"),
    ("DATEVALUE", 1, 1, "text", "The date value of a date given as text"),
    ("DAY", 0, 1, "[date value]", "Day of the month (1-31)"),
    ("DDB", 4, 4, "cost, salvage, life, period", "Depreciation of one period, double-declining balance"),
    ("DEGREES", 1, 1, "number", "Radians turned into degrees"),
    ("EXP", 1, 1, "number", "e raised to the number"),
    ("FACT", 1, 1, "number", "Factorial"),
    ("FALSE", 0, 0, "", "0"),
    ("FIND", 2, 2, "text1, text2", "Where text1 starts in text2 (0: not there)"),
    ("FV", 4, 5, "rate, PV, payment, periods [,type]", "Future value of an amount and regular payments"),
    ("HLOOKUP", 3, 4, "value, block, row [,exact]", "Find a value in the top row of a block, give the cell in that column"),
    ("HMS", 0, 3, "[hour] [,minute] [,second]", "Time value of a time of day"),
    ("HOUR", 0, 1, "[time value]", "Hour (0-23)"),
    ("IF", 2, 3, "condition, value1, value2", "value1 when the condition is not zero, otherwise value2"),
    ("INDEX", 3, 3, "block, column, row", "The cell at a column and row counted inside the block"),
    ("INT", 1, 1, "number", "The number without its decimals"),
    ("IRR", 1, 255, "list of cash flows [,rate]", "Rate at which the cash flows are worth nothing today"),
    ("ISBLANK", 1, 255, "list", "1 when every cell in the list is empty"),
    ("ISERR", 1, 1, "cell", "1 when the cell cannot be calculated"),
    ("ISERR2", 1, 1, "cell", "The same as ISERR"),
    ("ISNA", 1, 255, "list", "1 when the list has no value at all"),
    ("ISTEXT", 1, 255, "list", "1 when the list contains text"),
    ("ISVALUE", 1, 255, "list", "1 when the list contains a number"),
    ("LEFT", 2, 2, "text, count", "The first characters of a text"),
    ("LEN", 1, 1, "text", "The same as LENGTH"),
    ("LENGTH", 1, 1, "text", "Number of characters"),
    ("LN", 1, 1, "number", "Natural logarithm"),
    ("LOG", 1, 2, "number [,base]", "Logarithm to base 10, or to the base given"),
    ("LOOKUP", 2, 3, "block, value [,offset]", "Find a value in the first column of a block, give the last cell of that row (or the one offset columns on)"),
    ("LOOKUP2", 3, 3, "block, x value, y value", "The cell where the column found in the top row meets the row found in the first column"),
    ("LOWER", 1, 1, "text", "The text in small letters"),
    ("MATCH", 2, 3, "block, value [,offset]", "Like LOOKUP, but only an exact match counts (otherwise empty)"),
    ("MATCH2", 3, 3, "block, x value, y value", "Like LOOKUP2, but only exact matches count (otherwise empty)"),
    ("MAX", 1, 255, "list", "Largest number"),
    ("MDY", 0, 3, "[month, day] [,year]", "Date value of a month, day and year"),
    ("MEDIAN", 1, 255, "list", "The number in the middle of the sorted list"),
    ("MID", 3, 3, "text, position, count", "Characters from the middle of a text"),
    ("MIN", 1, 255, "list", "Smallest number"),
    ("MINUS", 1, 1, "number", "The number with its sign changed"),
    ("MINUTE", 0, 1, "[time value]", "Minute (0-59)"),
    ("MOD", 2, 2, "value1, value2", "What is left when value1 is divided by value2"),
    ("MONTH", 0, 1, "[date value]", "Month (1-12)"),
    ("NA", 0, 0, "", "An empty value"),
    ("NOT", 1, 1, "number", "1 for zero, otherwise 0"),
    ("NOW", 0, 0, "", "Date value of this moment (date and time)"),
    ("NPER", 4, 5, "rate, PV, payment, FV [,type]", "The same as TERM"),
    ("NPV", 2, 255, "list, rate", "Today's worth of future cash flows"),
    ("OR", 1, 255, "list", "1 when any value in the list is not zero"),
    ("PI", 0, 0, "", "3.14159..."),
    ("PMT", 4, 5, "rate, PV, periods, FV [,type]", "Regular payment that pays off a loan"),
    ("POWER", 2, 2, "number1, number2", "number1 raised to number2"),
    ("PRODUCT", 1, 255, "list", "All numbers multiplied"),
    ("PROPER", 1, 1, "text", "Every word with a capital first letter"),
    ("PV", 4, 5, "rate, payment, periods, FV [,type]", "Today's worth of regular payments"),
    ("QUOTIENT", 1, 255, "list", "The first number divided by all the others"),
    ("RADIANS", 1, 1, "number", "Degrees turned into radians"),
    ("RANDOM", 0, 1, "[number]", "A random number from 0 up to 1"),
    ("RATE", 4, 5, "PV, payment, periods, FV [,type]", "Interest rate per period of a loan"),
    ("REPEAT", 2, 2, "text, count", "The text several times in a row"),
    ("REPLACE", 4, 4, "text1, position, count, text2", "text1 with some characters exchanged for text2"),
    ("RIGHT", 2, 2, "text, count", "The last characters of a text"),
    ("ROUND", 2, 2, "number, precision", "The number rounded to so many decimals"),
    ("ROW", 0, 0, "", "Number of the row the formula is in"),
    ("SECOND", 0, 1, "[time value]", "Second (0-59)"),
    ("SIGN", 1, 1, "number", "1, 0 or -1 for positive, zero, negative"),
    ("SIN", 1, 1, "number", "Sine of an angle in radians"),
    ("SLN", 3, 3, "cost, salvage, life", "Depreciation of one period, straight line"),
    ("SQRT", 1, 1, "number", "Square root"),
    ("STDEV", 1, 255, "list", "Standard deviation of a sample"),
    ("STDEVP", 1, 255, "list", "Standard deviation of a whole population"),
    ("SUBTRACT", 1, 255, "list", "The first number less all the others"),
    ("SUM", 1, 255, "list", "All numbers added"),
    ("SYD", 4, 4, "cost, salvage, life, period", "Depreciation of one period, sum of the years' digits"),
    ("TAN", 1, 1, "number", "Tangent of an angle in radians"),
    ("TERM", 4, 5, "rate, PV, payment, FV [,type]", "Number of periods until a loan is paid or a sum is saved"),
    ("TEXT", 1, 2, "number [,precision]", "The number as text, with so many decimals"),
    ("TIME", 0, 0, "", "The time now as text"),
    ("TIMETEXT", 1, 1, "time value", "A time value written out as a time"),
    ("TIMEVALUE", 1, 1, "text", "The time value of a time given as text"),
    ("TODAY", 0, 0, "", "Date value of today"),
    ("TRIM", 1, 1, "text", "The text without spaces at either end"),
    ("TRUE", 0, 0, "", "1"),
    ("TRUNC", 1, 2, "number [,precision]", "The number cut off after so many decimals"),
    ("UPPER", 1, 1, "text", "The text in capital letters"),
    ("VALUE", 1, 1, "text", "The number a text stands for"),
    ("VAR", 1, 255, "list", "Variance of a sample"),
    ("VARP", 1, 255, "list", "Variance of a whole population"),
    ("VLOOKUP", 3, 4, "value, block, column [,exact]", "Find a value in the first column of a block, give the cell in that row"),
    ("WEEKDAY", 0, 1, "[date value]", "Day of the week, 1 Sunday to 7 Saturday"),
    ("YEAR", 0, 1, "[date value]", "Year"),
];

fn func(name: &str) -> Option<&'static (&'static str, u8, u8, &'static str, &'static str)> {
    FUNCS.iter().find(|f| f.0 == name)
}

// =================================================================== parser

struct P {
    c: Vec<char>,
    i: usize,
    /// How many function calls we are inside of (there a comma separates
    /// arguments; outside it is a decimal comma).
    depth: usize,
}

impl P {
    fn peek(&mut self) -> Option<char> {
        while self.c.get(self.i).is_some_and(|c| c.is_whitespace()) {
            self.i += 1;
        }
        self.c.get(self.i).copied()
    }
    fn eat(&mut self, s: &str) -> bool {
        self.peek();
        let n = s.chars().count();
        let hit = self.i + n <= self.c.len() && self.c[self.i..self.i + n].iter().copied().eq(s.chars());
        if hit {
            self.i += n;
        }
        hit
    }
    /// Does a value follow the `%` at the cursor (then it is the remainder
    /// operator, otherwise the percent sign)?
    fn operand_after(&self) -> bool {
        self.c[self.i + 1..].iter().find(|c| !c.is_whitespace()).is_some_and(|c| c.is_alphanumeric() || "([\"._".contains(*c))
    }
    fn expr(&mut self) -> Option<Ex> {
        let mut a = self.cmp()?;
        loop {
            let op = if self.eat("&") {
                "&"
            } else if self.eat("|") {
                "|"
            } else {
                return Some(a);
            };
            a = Ex::Bin(op, Box::new(a), Box::new(self.cmp()?));
        }
    }
    fn cmp(&mut self) -> Option<Ex> {
        let a = self.arith()?;
        for (op, name) in [("<>", "<>"), ("!=", "<>"), ("<=", "<="), (">=", ">="), ("<", "<"), (">", ">"), ("=", "=")] {
            if self.eat(op) {
                return Some(Ex::Bin(name, Box::new(a), Box::new(self.arith()?)));
            }
        }
        Some(a)
    }
    /// The 6.x order: an operator binds what follows only as far as
    /// operators of higher rank go.
    fn arith_ranked(&mut self, min: u8) -> Option<Ex> {
        let mut a = self.unary()?;
        loop {
            let (op, rank) = match self.peek() {
                Some('+') => ("+", 1),
                Some('-') => ("-", 1),
                Some('*') => ("*", 2),
                Some('/') => ("/", 2),
                Some('%') => ("%", 2),
                Some('^') => ("^", 3),
                _ => return Some(a),
            };
            if rank < min {
                return Some(a);
            }
            self.i += 1;
            a = Ex::Bin(op, Box::new(a), Box::new(self.arith_ranked(rank + 1)?));
        }
    }
    /// operand (op operand)* — strictly left to right
    fn arith(&mut self) -> Option<Ex> {
        if normal_order() {
            return self.arith_ranked(0);
        }
        let mut a = self.unary()?;
        loop {
            let op = match self.peek() {
                Some('+') => "+",
                Some('-') => "-",
                Some('*') => "*",
                Some('/') => "/",
                Some('^') => "^",
                Some('%') => "%",
                _ => return Some(a),
            };
            self.i += 1;
            a = Ex::Bin(op, Box::new(a), Box::new(self.unary()?));
        }
    }
    fn unary(&mut self) -> Option<Ex> {
        match self.peek()? {
            '-' => {
                self.i += 1;
                Some(Ex::Un('-', Box::new(self.unary()?)))
            }
            '+' => {
                self.i += 1;
                self.unary()
            }
            '!' => {
                self.i += 1;
                Some(Ex::Un('!', Box::new(self.unary()?)))
            }
            _ => {
                let mut a = self.primary()?;
                while self.peek() == Some('%') && !self.operand_after() {
                    self.i += 1;
                    a = Ex::Un('%', Box::new(a));
                }
                Some(a)
            }
        }
    }
    fn ident(&mut self) -> Option<String> {
        let c = self.peek()?;
        if !(c.is_alphabetic() || c == '_') {
            return None;
        }
        let mut s = String::new();
        while let Some(&c) = self.c.get(self.i).filter(|c| c.is_alphanumeric() || **c == '_' || **c == '.') {
            s.extend(c.to_uppercase());
            self.i += 1;
        }
        Some(s)
    }
    /// A cell or name, plain or as `[C4]` (an address Copy Formula leaves alone).
    fn cell(&mut self) -> Option<String> {
        if self.eat("[") {
            let s = self.ident()?;
            return self.eat("]").then_some(s);
        }
        self.ident()
    }
    fn primary(&mut self) -> Option<Ex> {
        let c = self.peek()?;
        if c == '(' {
            self.i += 1;
            let e = self.expr()?;
            return self.eat(")").then_some(e);
        }
        if c == '"' {
            self.i += 1;
            let mut s = String::new();
            loop {
                match *self.c.get(self.i)? {
                    '"' if self.c.get(self.i + 1) == Some(&'"') => {
                        s.push('"');
                        self.i += 2;
                    }
                    '"' => break,
                    ch => {
                        s.push(ch);
                        self.i += 1;
                    }
                }
            }
            self.i += 1;
            return Some(Ex::Str(s));
        }
        if c.is_ascii_digit() || c == '.' {
            let mut s = String::new();
            while let Some(&ch) = self.c.get(self.i) {
                let digit_next = self.c.get(self.i + 1).is_some_and(|n| n.is_ascii_digit());
                if ch.is_ascii_digit() || ch == '.' {
                    s.push(ch);
                } else if ch == ',' && self.depth == 0 && digit_next && !s.contains('.') {
                    s.push('.');
                } else {
                    break;
                }
                self.i += 1;
            }
            return s.parse().ok().map(Ex::Num);
        }
        if c == '[' {
            let a = self.cell()?;
            return self.range(a);
        }
        let name = self.ident()?;
        if self.peek() == Some('(') {
            self.i += 1;
            let f = func(&name)?;
            let mut args = vec![];
            if !self.eat(")") {
                self.depth += 1;
                loop {
                    args.push(self.expr()?);
                    if self.eat(")") {
                        break;
                    }
                    if !(self.eat(",") || self.eat(";")) {
                        return None;
                    }
                }
                self.depth -= 1;
            }
            let n = args.len();
            return (n >= f.1 as usize && n <= f.2 as usize).then_some(Ex::Call(name, args));
        }
        self.range(name)
    }
    fn range(&mut self, a: String) -> Option<Ex> {
        if self.eat(":") {
            return Some(Ex::Range(a, self.cell()?));
        }
        Some(Ex::Ref(a))
    }
}

/// Parse a formula.  `None`: it is not one.
pub fn parse(f: &str) -> Option<Ex> {
    let f = f.trim();
    // (a leading `=` as in a spreadsheet is allowed)
    let f = f.strip_prefix('=').filter(|r| !r.trim().is_empty()).unwrap_or(f);
    let mut p = P { c: f.chars().collect(), i: 0, depth: 0 };
    let e = p.expr()?;
    p.peek().is_none().then_some(e)
}

/// Only what 5.1 has (numbers, cells, `+ - * /`, parentheses)?  Such
/// results are shown with two decimals as in 5.1, all others as they are.
pub fn is_plain(e: &Ex) -> bool {
    match e {
        Ex::Num(_) | Ex::Ref(_) => true,
        Ex::Un('-', a) => is_plain(a),
        Ex::Bin("+" | "-" | "*" | "/", a, b) => is_plain(a) && is_plain(b),
        _ => false,
    }
}

/// Upper case outside of "text", as formulas are stored.
pub fn normalize(f: &str) -> String {
    let mut quoted = false;
    f.trim()
        .chars()
        .flat_map(|c| {
            if c == '"' {
                quoted = !quoted;
            }
            if quoted { vec![c] } else { c.to_uppercase().collect() }
        })
        .collect()
}

// ================================================================ evaluator

/// A number as it is, with up to 12 significant digits.
pub fn general(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return "0".into();
    }
    let mag = x.abs().log10().floor() as i32;
    let d = (11 - mag).clamp(0, 15) as usize;
    let s = format!("{x:.d$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}

fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() || !t.chars().any(|c| c.is_ascii_digit()) || t.chars().any(|c| c.is_alphabetic()) {
        return None;
    }
    // (`.45` is 0.45)
    let lead = t.strip_prefix('-').unwrap_or(t).trim_start_matches(['(', '$', ' ']);
    if lead.starts_with('.') && lead[1..].starts_with(|c: char| c.is_ascii_digit()) {
        let at = t.len() - lead.len();
        return crate::sort::parse_number(&format!("{}0{lead}", &t[..at]));
    }
    crate::sort::parse_number(t)
}

/// The value of a cell's text.
pub fn of_text(s: &str) -> V {
    match parse_num(s) {
        Some(n) => V::Num(n),
        None if s.trim().is_empty() => V::Empty,
        None => V::Str(s.trim().to_string()),
    }
}

/// A block used as a single value is its first cell.
pub fn scalar(v: V) -> V {
    match v {
        V::Blk(_, c) => c.into_iter().next().unwrap_or(V::Empty),
        v => v,
    }
}

fn first(v: &V) -> &V {
    match v {
        V::Blk(_, c) => c.first().unwrap_or(&V::Empty),
        v => v,
    }
}

/// As a number: an empty cell and text that is no number count as 0.
pub fn num(v: &V) -> Option<f64> {
    match first(v) {
        V::Num(n) => Some(*n),
        V::Str(s) => Some(parse_num(s).unwrap_or(0.0)),
        V::Err => None,
        _ => Some(0.0),
    }
}

pub fn text(v: &V) -> String {
    match first(v) {
        V::Num(n) => general(*n),
        V::Str(s) => s.clone(),
        _ => String::new(),
    }
}

fn has_err(v: &V) -> bool {
    match v {
        V::Err => true,
        V::Blk(_, c) => c.contains(&V::Err),
        _ => false,
    }
}

fn truth(b: bool) -> V {
    V::Num(b as u8 as f64)
}

fn finite(x: f64) -> Option<V> {
    x.is_finite().then_some(V::Num(x))
}

fn compare(a: &V, b: &V) -> Option<Ordering> {
    let (a, b) = (first(a), first(b));
    let as_num = |v: &V| match v {
        V::Num(n) => Some(*n),
        V::Str(s) => parse_num(s),
        V::Empty => Some(0.0),
        _ => None,
    };
    match (a, b) {
        (V::Err, _) | (_, V::Err) => None,
        (V::Str(x), V::Str(y)) => Some(x.to_lowercase().cmp(&y.to_lowercase())),
        _ => match (as_num(a), as_num(b)) {
            (Some(x), Some(y)) => x.partial_cmp(&y),
            _ => Some(text(a).to_lowercase().cmp(&text(b).to_lowercase())),
        },
    }
}

pub fn eval(e: &Ex, env: &mut dyn Env) -> V {
    match e {
        Ex::Num(n) => V::Num(*n),
        Ex::Str(s) => V::Str(s.clone()),
        Ex::Ref(r) => env.get(r, None),
        Ex::Range(a, b) => env.get(a, Some(b)),
        Ex::Un(op, a) => match (num(&eval(a, env)), op) {
            (None, _) => V::Err,
            (Some(x), '-') => V::Num(-x),
            (Some(x), '%') => V::Num(x / 100.0),
            (Some(x), _) => truth(x == 0.0),
        },
        Ex::Bin(op, a, b) => {
            let (a, b) = (eval(a, env), eval(b, env));
            if matches!(*op, "=" | "<>" | "<" | ">" | "<=" | ">=") {
                let Some(o) = compare(&a, &b) else { return V::Err };
                return truth(match *op {
                    "=" => o == Ordering::Equal,
                    "<>" => o != Ordering::Equal,
                    "<" => o == Ordering::Less,
                    ">" => o == Ordering::Greater,
                    "<=" => o != Ordering::Greater,
                    _ => o != Ordering::Less,
                });
            }
            let (Some(x), Some(y)) = (num(&a), num(&b)) else { return V::Err };
            let r = match *op {
                "+" => x + y,
                "-" => x - y,
                "*" => x * y,
                "/" if y == 0.0 => return V::Err,
                "/" => x / y,
                "^" => x.powf(y),
                "%" if y == 0.0 => return V::Err,
                "%" => x % y,
                "&" => (x != 0.0 && y != 0.0) as u8 as f64,
                _ => (x != 0.0 || y != 0.0) as u8 as f64,
            };
            finite(r).unwrap_or(V::Err)
        }
        Ex::Call(name, args) => call(name, args, env).unwrap_or(V::Err),
    }
}

/// All single values of a list of arguments (blocks cell by cell).
fn flat(a: &[V]) -> Vec<&V> {
    a.iter()
        .flat_map(|v| match v {
            V::Blk(_, c) => c.iter().collect::<Vec<_>>(),
            v => vec![v],
        })
        .collect()
}

/// A block as rows (a single value is a block of one cell).
fn rows(v: &V) -> Vec<Vec<V>> {
    match v {
        V::Blk(w, c) => c.chunks((*w).max(1)).map(|r| r.to_vec()).collect(),
        v => vec![vec![v.clone()]],
    }
}

/// Position of `key` in a sorted or unsorted line of values: the exact
/// match, otherwise (numbers, `nearest`) the last one not larger.
fn find_in(line: &[V], key: &V, nearest: bool) -> Option<usize> {
    if let Some(k) = line.iter().position(|v| !matches!(v, V::Empty) && compare(v, key) == Some(Ordering::Equal)) {
        return Some(k);
    }
    let V::Num(x) = first(key) else { return None };
    if !nearest {
        return None;
    }
    let mut best: Option<(usize, f64)> = None;
    for (k, v) in line.iter().enumerate() {
        if let V::Num(n) = v {
            if n <= x && best.is_none_or(|b| *n >= b.1) {
                best = Some((k, *n));
            }
        }
    }
    best.map(|b| b.0)
}

fn round_to(x: f64, p: f64) -> f64 {
    let m = 10f64.powi(p as i32);
    ((x.abs() * m + 1e-9).round() / m).copysign(x)
}

fn fixed(x: f64, p: usize) -> String {
    let s = format!("{:.p$}", round_to(x, p as f64));
    if s.starts_with('-') && !s.chars().any(|c| ('1'..='9').contains(&c)) { s[1..].to_string() } else { s }
}

fn thousands(s: &str) -> String {
    let (int, frac) = s.split_once('.').map_or((s, ""), |(a, b)| (a, b));
    let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
    let mut out = String::new();
    for (k, c) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if frac.is_empty() { format!("{sign}{out}") } else { format!("{sign}{out}.{frac}") }
}

thread_local! {
    static SEED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn random(seed: Option<f64>) -> f64 {
    SEED.with(|s| {
        let mut x = match seed {
            Some(v) => v.to_bits() ^ 0x9E37_79B9_7F4A_7C15,
            None => s.get(),
        };
        if x == 0 {
            x = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1) | 1;
        }
        for _ in 0..3 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
        }
        s.set(x);
        (x >> 11) as f64 / (1u64 << 53) as f64
    })
}

fn call(name: &str, args: &[Ex], env: &mut dyn Env) -> Option<V> {
    // the ones that do not look at all their arguments, or look at errors
    match name {
        "IF" => {
            let c = num(&eval(&args[0], env))?;
            return Some(match args.get(if c != 0.0 { 1 } else { 2 }) {
                Some(x) => eval(x, env),
                None => V::Empty,
            });
        }
        "ISERR" | "ISERR2" => return Some(truth(has_err(&eval(&args[0], env)))),
        _ => {}
    }
    let a: Vec<V> = args.iter().map(|x| eval(x, env)).collect();
    if a.iter().any(has_err) {
        return None;
    }
    let n = |k: usize| num(&a[k]);
    let opt = |k: usize, d: f64| a.get(k).map_or(Some(d), num);
    let s = |k: usize| text(&a[k]);
    let all = flat(&a);
    let nums: Vec<f64> = all.iter().filter_map(|v| if let V::Num(x) = v { Some(*x) } else { None }).collect();
    let count = nums.len() as f64;
    let sum: f64 = nums.iter().sum();
    let var = |sample: bool| {
        let d = count - sample as u8 as f64;
        (d > 0.0).then(|| nums.iter().map(|x| (x - sum / count).powi(2)).sum::<f64>() / d)
    };
    let chars = |k: usize| s(k).chars().collect::<Vec<char>>();
    let whole = |k: usize| n(k).filter(|x| *x >= 0.0).map(|x| x as usize);
    let date = |env: &dyn Env| opt(0, env.now());
    let v = match name {
        // ---- arithmetic and statistics
        "SUM" => V::Num(sum),
        "AVE" | "AVERAGE" => finite(sum / count)?,
        "COUNT" => V::Num(count),
        "MAX" => V::Num(nums.iter().copied().reduce(f64::max).unwrap_or(0.0)),
        "MIN" => V::Num(nums.iter().copied().reduce(f64::min).unwrap_or(0.0)),
        "PRODUCT" => V::Num(nums.iter().product()),
        "QUOTIENT" => {
            let mut q = *nums.first()?;
            for d in &nums[1..] {
                if *d == 0.0 {
                    return None;
                }
                q /= d;
            }
            V::Num(q)
        }
        "SUBTRACT" => V::Num(nums.first()? - nums[1..].iter().sum::<f64>()),
        "VAR" => V::Num(var(true)?),
        "VARP" => V::Num(var(false)?),
        "STDEV" => V::Num(var(true)?.sqrt()),
        "STDEVP" => V::Num(var(false)?.sqrt()),
        "MEDIAN" => {
            let mut v = nums.clone();
            v.sort_by(|a, b| a.total_cmp(b));
            let m = v.len() / 2;
            V::Num(if v.is_empty() {
                return None;
            } else if v.len() % 2 == 1 {
                v[m]
            } else {
                (v[m - 1] + v[m]) / 2.0
            })
        }
        // ---- mathematics
        "ABS" => V::Num(n(0)?.abs()),
        "ACOS" => V::Num(n(0)?.acos()),
        "ASIN" => V::Num(n(0)?.asin()),
        "ATAN" => V::Num(n(0)?.atan()),
        "ATAN2" => V::Num(n(1)?.atan2(n(0)?)),
        "COS" => V::Num(n(0)?.cos()),
        "SIN" => V::Num(n(0)?.sin()),
        "TAN" => V::Num(n(0)?.tan()),
        "DEGREES" => V::Num(n(0)?.to_degrees()),
        "RADIANS" => V::Num(n(0)?.to_radians()),
        "EXP" => V::Num(n(0)?.exp()),
        "LN" => V::Num(n(0)?.ln()),
        "LOG" => V::Num(match a.len() {
            1 => n(0)?.log10(),
            _ => n(0)?.ln() / n(1)?.ln(),
        }),
        "FACT" => {
            let x = n(0)?;
            if x < 0.0 || x > 170.0 || x.fract() != 0.0 {
                return None;
            }
            V::Num((1..=x as u64).map(|k| k as f64).product())
        }
        "INT" => V::Num(n(0)?.trunc()),
        "TRUNC" => {
            let m = 10f64.powi(opt(1, 0.0)? as i32);
            V::Num((n(0)? * m).trunc() / m)
        }
        "MOD" => {
            let (x, y) = (n(0)?, n(1)?);
            if y == 0.0 {
                return None;
            }
            V::Num(x % y)
        }
        "POWER" => V::Num(n(0)?.powf(n(1)?)),
        "SQRT" => V::Num(n(0)?.sqrt()),
        "SIGN" => V::Num(match n(0)? {
            x if x > 0.0 => 1.0,
            x if x < 0.0 => -1.0,
            _ => 0.0,
        }),
        "ROUND" => V::Num(round_to(n(0)?, n(1)?)),
        "PI" => V::Num(std::f64::consts::PI),
        "MINUS" => V::Num(-n(0)?),
        "RANDOM" => V::Num(random(a.first().and_then(num))),
        // ---- logic
        "AND" => truth(!nums.is_empty() && nums.iter().all(|x| *x != 0.0)),
        "OR" => truth(nums.iter().any(|x| *x != 0.0)),
        "NOT" => truth(n(0)? == 0.0),
        "TRUE" => V::Num(1.0),
        "FALSE" => V::Num(0.0),
        "NA" => V::Empty,
        "ISNA" | "ISBLANK" => truth(all.iter().all(|v| matches!(v, V::Empty))),
        "ISTEXT" => truth(all.iter().any(|v| matches!(v, V::Str(_)))),
        "ISVALUE" => truth(!nums.is_empty()),
        // ---- money
        "PMT" | "PV" | "FV" | "RATE" | "TERM" | "NPER" | "NPV" | "IRR" | "DDB" | "SLN" | "SYD" => {
            let mut v = vec![];
            for k in 0..a.len() {
                v.push(n(k)?);
            }
            V::Num(money(name, &v, &a)?)
        }
        // ---- dates and times
        "NOW" => V::Num(env.now()),
        "TODAY" => V::Num(env.now().floor()),
        "DATE" => V::Str(date_text(env.now())),
        "TIME" => V::Str(time_text(env.now())),
        "DATETEXT" => V::Str(date_text(n(0)?)),
        "TIMETEXT" => V::Str(time_text(n(0)?)),
        "DATEVALUE" => V::Num(date_value(&s(0))?),
        "TIMEVALUE" => V::Num(time_value(&s(0))?),
        "DAY" => V::Num(ymd(date(env)?).2 as f64),
        "MONTH" => V::Num(ymd(date(env)?).1 as f64),
        "YEAR" => V::Num(ymd(date(env)?).0 as f64),
        "WEEKDAY" => V::Num(weekday(date(env)?) as f64 + 1.0),
        "HOUR" => V::Num(hms(date(env)?).0 as f64),
        "MINUTE" => V::Num(hms(date(env)?).1 as f64),
        "SECOND" => V::Num(hms(date(env)?).2 as f64),
        "HMS" => V::Num((opt(0, 0.0)? * 3600.0 + opt(1, 0.0)? * 60.0 + opt(2, 0.0)?) / 86400.0),
        "MDY" => {
            let (y, m, d) = ymd(env.now());
            let (m, d) = if a.len() >= 2 { (n(0)? as i64, n(1)? as i64) } else { (m, d) };
            let y = match a.len() {
                1 => n(0)? as i64,
                3 => n(2)? as i64,
                _ => y,
            };
            V::Num(serial(if (0..100).contains(&y) { y + 1900 } else { y }, m, d)?)
        }
        // ---- text
        "CHAR" => V::Str(char::from_u32(n(0)? as u32).filter(|c| !c.is_control())?.to_string()),
        "CODE" => V::Num(*chars(0).first()? as u32 as f64),
        // (numbers in the list are left out, as in 6.2)
        "CONCAT" => V::Str(all.iter().filter(|v| matches!(v, V::Str(_))).map(|v| text(v)).collect()),
        "FIND" => {
            let (needle, hay) = (s(0).to_lowercase(), s(1).to_lowercase());
            V::Num(hay.find(&needle).map_or(0.0, |b| hay[..b].chars().count() as f64 + 1.0))
        }
        "LEFT" => V::Str(chars(0).into_iter().take(whole(1)?).collect()),
        "RIGHT" => {
            let c = chars(0);
            V::Str(c[c.len().saturating_sub(whole(1)?)..].iter().collect())
        }
        "MID" => V::Str(chars(0).into_iter().skip(whole(1)?.checked_sub(1)?).take(whole(2)?).collect()),
        "LENGTH" | "LEN" => V::Num(chars(0).len() as f64),
        "LOWER" => V::Str(s(0).to_lowercase()),
        "UPPER" => V::Str(s(0).to_uppercase()),
        "PROPER" => {
            let mut up = true;
            V::Str(
                s(0).chars()
                    .flat_map(|c| {
                        let o: Vec<char> = if up { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
                        up = !c.is_alphanumeric();
                        o
                    })
                    .collect(),
            )
        }
        "REPEAT" => V::Str(s(0).repeat(whole(1)?.min(1000))),
        "REPLACE" => {
            let c = chars(0);
            let at = whole(1)?.checked_sub(1)?.min(c.len());
            let end = (at + whole(2)?).min(c.len());
            V::Str(c[..at].iter().collect::<String>() + &s(3) + &c[end..].iter().collect::<String>())
        }
        "TRIM" => V::Str(s(0).trim().to_string()),
        "TEXT" => V::Str(match a.len() {
            1 => general(n(0)?),
            _ => fixed(n(0)?, whole(1)?.min(15)),
        }),
        "CURRENCY" => {
            let x = n(0)?;
            let t = format!("${}", thousands(&fixed(x.abs(), 2)));
            V::Str(if x < 0.0 && t != "$0.00" { format!("({t})") } else { t })
        }
        "VALUE" => V::Num(parse_num(&s(0))?),
        // ---- cells and tables
        "COL" => V::Num(env.here()?.1 as f64 + 1.0),
        "ROW" => V::Num(env.here()?.0 as f64 + 1.0),
        "CELL" => match a.len() {
            1 => env.get(&s(0).trim().to_uppercase(), None),
            _ => env.at(whole(0)?.checked_sub(1)?, whole(1)?.checked_sub(1)?),
        },
        "BLOCK" => {
            let (c0, r0, c1, r1) = (whole(0)?.checked_sub(1)?, whole(1)?.checked_sub(1)?, whole(2)?.checked_sub(1)?, whole(3)?.checked_sub(1)?);
            if c1 < c0 || r1 < r0 || (c1 - c0 + 1) * (r1 - r0 + 1) > 100_000 {
                return None;
            }
            let mut v = vec![];
            for r in r0..=r1 {
                for c in c0..=c1 {
                    v.push(env.at(c, r));
                }
            }
            V::Blk(c1 - c0 + 1, v)
        }
        "CHOOSE" => (*flat(&a[1..]).get(whole(0)?.checked_sub(1)?)?).clone(),
        "INDEX" => rows(&a[0]).get(whole(2)?.checked_sub(1)?)?.get(whole(1)?.checked_sub(1)?)?.clone(),
        "LOOKUP" | "MATCH" => {
            // down the first column (along the only row of a one-row block);
            // LOOKUP also takes the nearest smaller number
            let b = rows(&a[0]);
            let across = b.len() == 1 && b[0].len() > 1;
            let line: Vec<V> = if across { b[0].clone() } else { b.iter().map(|r| r[0].clone()).collect() };
            let off = if a.len() > 2 { Some(whole(2)?) } else { None };
            match find_in(&line, &a[1], name == "LOOKUP") {
                Some(k) if across => b[0].get(k + off.unwrap_or(0))?.clone(),
                Some(k) => b[k].get(off.unwrap_or(b[k].len() - 1))?.clone(),
                None if name == "MATCH" => V::Empty,
                None => return None,
            }
        }
        "LOOKUP2" | "MATCH2" => {
            // x along the top row, y down the first column
            let b = rows(&a[0]);
            let near = name == "LOOKUP2";
            let col = find_in(b.first()?.get(1..)?, &a[1], near);
            let first_col: Vec<V> = b.iter().skip(1).map(|r| r[0].clone()).collect();
            match (col, find_in(&first_col, &a[2], near)) {
                (Some(c), Some(r)) => b[r + 1].get(c + 1)?.clone(),
                _ if near => return None,
                _ => V::Empty,
            }
        }
        "VLOOKUP" | "HLOOKUP" => {
            let b = rows(&a[1]);
            let exact = opt(3, 0.0)? != 0.0;
            let k = whole(2)?.checked_sub(1)?;
            if name == "VLOOKUP" {
                let line: Vec<V> = b.iter().map(|r| r[0].clone()).collect();
                b[find_in(&line, &a[0], !exact)?].get(k)?.clone()
            } else {
                b.get(k)?.get(find_in(b.first()?, &a[0], !exact)?)?.clone()
            }
        }
        _ => return None,
    };
    match v {
        V::Num(x) => finite(x),
        v => Some(v),
    }
}

// ==================================================================== money

/// A root of `g` near `guess`: the nearest change of sign, then halving.
fn root(g: impl Fn(f64) -> f64, guess: f64) -> Option<f64> {
    let mut grid: Vec<f64> = (0..=398).map(|k| -0.99 + k as f64 * 0.005).collect();
    grid.extend((1..=180).map(|k| 1.0 + k as f64 * 0.05));
    let mut best: Option<(f64, f64)> = None;
    for w in grid.windows(2) {
        let (ga, gb) = (g(w[0]), g(w[1]));
        if !ga.is_finite() || !gb.is_finite() || (ga > 0.0) == (gb > 0.0) && ga != 0.0 {
            continue;
        }
        let d = ((w[0] + w[1]) / 2.0 - guess).abs();
        if best.is_none_or(|b| d < ((b.0 + b.1) / 2.0 - guess).abs()) {
            best = Some((w[0], w[1]));
        }
    }
    let (mut lo, mut hi) = best?;
    let up = g(lo) < 0.0;
    for _ in 0..80 {
        let mid = (lo + hi) / 2.0;
        if (g(mid) < 0.0) == up { lo = mid } else { hi = mid }
    }
    Some((lo + hi) / 2.0)
}

/// The financial functions.  PMT, PV, FV and TERM take an amount owed, a
/// payment and an amount to be saved all as positive numbers (a loan of
/// 1000 gives a positive payment).  When the type is given (0 payments
/// at the end of a period, anything else at its start) PMT, PV and FV
/// give the result as money paid, with a minus sign.  RATE wants the
/// payment with the opposite sign of the present value.  All of this is
/// how 6.2 answers.
fn money(name: &str, v: &[f64], a: &[V]) -> Option<f64> {
    let g = |k: usize| v.get(k).copied().unwrap_or(0.0);
    // pv·(1+r)ⁿ + pmt·(1+r·type)·((1+r)ⁿ−1)/r + fv = 0, solved for one of them
    let due = |k: usize| (g(k) != 0.0) as u8 as f64;
    let signed = |x: f64, _t: f64| if v.len() < 5 { -x } else { x };
    Some(match name {
        "PMT" => {
            let (r, pv, n, fv, t) = (g(0), g(1), g(2), g(3), due(4));
            if n == 0.0 {
                return None;
            }
            let f = (1.0 + r).powf(n);
            signed(if r == 0.0 { -(pv + fv) / n } else { -(pv * f + fv) * r / ((f - 1.0) * (1.0 + r * t)) }, t)
        }
        "PV" => {
            let (r, pmt, n, fv, t) = (g(0), g(1), g(2), g(3), due(4));
            let f = (1.0 + r).powf(n);
            signed(if r == 0.0 { -(fv + pmt * n) } else { -(fv + pmt * (1.0 + r * t) * (f - 1.0) / r) / f }, t)
        }
        "FV" => {
            let (r, pv, pmt, n, t) = (g(0), g(1), g(2), g(3), due(4));
            let f = (1.0 + r).powf(n);
            signed(if r == 0.0 { -(pv + pmt * n) } else { -(pv * f + pmt * (1.0 + r * t) * (f - 1.0) / r) }, t)
        }
        "TERM" | "NPER" => {
            let (r, pv, pmt, fv, t) = (g(0), g(1), g(2).abs(), g(3), due(4));
            if pmt == 0.0 {
                return None;
            }
            if r == 0.0 {
                return Some((pv + fv) / pmt);
            }
            let p = pmt * (1.0 + r * t);
            let x = (p + fv * r) / (p - pv * r);
            if x <= 0.0 || r <= -1.0 {
                return None;
            }
            x.ln() / (1.0 + r).ln()
        }
        "RATE" => {
            let (pv, pmt, n, fv, t) = (g(0), g(1), g(2), g(3), due(4));
            let eq = |r: f64| {
                if r.abs() < 1e-10 {
                    return pv + pmt * n + fv;
                }
                let f = (1.0 + r).powf(n);
                pv * f + pmt * (1.0 + r * t) * (f - 1.0) / r + fv
            };
            root(eq, 0.1)?
        }
        "NPV" | "IRR" => {
            // the rate is the last argument (for IRR a first guess, and optional)
            let has_rate = name == "NPV" || (a.len() > 1 && !matches!(a[a.len() - 1], V::Blk(..)));
            let (list, rate) = if has_rate { (&a[..a.len() - 1], g(a.len() - 1)) } else { (a, 0.1) };
            let flows: Vec<f64> = flat(list).iter().filter_map(|v| if let V::Num(x) = v { Some(*x) } else { None }).collect();
            let npv = |r: f64| flows.iter().enumerate().map(|(k, c)| c / (1.0 + r).powi(k as i32 + 1)).sum::<f64>();
            if name == "NPV" {
                if rate <= -1.0 {
                    return None;
                }
                npv(rate)
            } else {
                root(npv, rate)?
            }
        }
        "SLN" => {
            if g(2) == 0.0 {
                return None;
            }
            (g(0) - g(1)) / g(2)
        }
        "SYD" => {
            let (life, per) = (g(2), g(3));
            if life <= 0.0 || per < 1.0 || per > life {
                return None;
            }
            (g(0) - g(1)) * (life - per + 1.0) * 2.0 / (life * (life + 1.0))
        }
        _ => {
            // DDB: twice the straight-line rate of what is left, never below the salvage value
            let (cost, salvage, life, per) = (g(0), g(1), g(2), g(3));
            if life <= 0.0 || per < 1.0 || per > life {
                return None;
            }
            let (mut book, mut dep) = (cost, 0.0);
            for _ in 0..per as usize {
                dep = (book * 2.0 / life).min(book - salvage).max(0.0);
                book -= dep;
            }
            dep
        }
    })
}

// ==================================================================== dates

pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONATE: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const TAGE: [&str; 7] = ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"];

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// Day 1 is January 1, 1900 (and there is no February 29, 1900).
const DAY0: i64 = -25568;

/// The date value of a day of the calendar.
pub fn serial(y: i64, m: i64, d: i64) -> Option<f64> {
    let v = days_from_civil(y, m, d) - DAY0;
    ((1..=12).contains(&m) && d >= 1 && (1..=9999).contains(&y) && ymd(v as f64) == (y, m, d)).then_some(v as f64)
}

fn ymd(v: f64) -> (i64, i64, i64) {
    let z = v.floor() as i64 + DAY0 + 719468;
    let (era, doe) = (z.div_euclid(146097), z.rem_euclid(146097));
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

/// 0 Sunday … 6 Saturday.
fn weekday(v: f64) -> i64 {
    (v.floor() as i64).rem_euclid(7)
}

fn hms(v: f64) -> (i64, i64, i64) {
    let s = ((v - v.floor()) * 86400.0).round() as i64 % 86400;
    (s / 3600, s / 60 % 60, s % 60)
}

fn date_text(v: f64) -> String {
    let (y, m, d) = ymd(v);
    format!("{} {d}, {y}", MONTHS[m as usize - 1])
}

fn time_text(v: f64) -> String {
    let (h, m, _) = hms(v);
    format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "am" } else { "pm" })
}

/// `12/25/1994`, `25.12.1994`, `1994-12-25`, `December 25, 1994`,
/// `25. Dezember 1994`; a year of two digits is in the 1900s.
fn date_value(s: &str) -> Option<f64> {
    let words: Vec<&str> = s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let n: Vec<i64> = words.iter().filter_map(|w| w.parse().ok()).collect();
    let name = words.iter().find(|w| w.chars().all(|c| c.is_alphabetic()));
    let (y, m, d) = match (name, n.as_slice()) {
        (Some(w), [a, b]) => {
            let w = w.to_lowercase();
            let hit = |l: &[&str; 12]| l.iter().position(|x| w.chars().count() >= 3 && x.to_lowercase().starts_with(&w));
            let m = hit(&MONTHS).or_else(|| hit(&MONATE))? as i64 + 1;
            if *a > 31 { (*a, m, *b) } else { (*b, m, *a) }
        }
        (None, [a, b, c]) if s.contains('.') => (*c, *b, *a),
        (None, [a, b, c]) if *a > 31 => (*a, *b, *c),
        (None, [a, b, c]) => (*c, *a, *b),
        _ => return None,
    };
    serial(if (0..100).contains(&y) { y + 1900 } else { y }, m, d)
}

/// `14:30`, `2:30 pm`, `2:30:15 PM`.
fn time_value(s: &str) -> Option<f64> {
    let t = s.trim().to_lowercase();
    let (pm, am) = (t.ends_with("pm") || t.ends_with("p.m."), t.ends_with("am") || t.ends_with("a.m."));
    let n: Vec<f64> = t.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).filter_map(|w| w.parse().ok()).collect();
    let (mut h, m, sec) = (*n.first()?, n.get(1).copied().unwrap_or(0.0), n.get(2).copied().unwrap_or(0.0));
    if n.len() > 3 || h >= 24.0 || m >= 60.0 || sec >= 60.0 || (pm || am) && (h > 12.0 || h < 1.0) {
        return None;
    }
    if pm || am {
        h = h % 12.0 + if pm { 12.0 } else { 0.0 };
    }
    Some((h * 3600.0 + m * 60.0 + sec) / 86400.0)
}

// ============================================================ number types

/// The currency symbols to choose from: name, symbol, and whether it
/// stands behind the number (with a blank).
pub const CURRENCIES: &[(&str, &str, bool)] = &[
    ("Dollar", "$", false),
    ("Euro", "€", false),
    ("Euro, behind the number", "€", true),
    ("Pound", "£", false),
    ("Yen", "¥", false),
    ("Mark", "DM", true),
    ("Franc", "F", true),
    ("Swiss Franc", "SFr.", true),
    ("Krone", "kr", true),
    ("Lira", "L.", true),
    ("Peseta", "Pts", true),
    ("Cent", "¢", true),
];

/// The date formats of the number type Date, each as it shows March 5, 1994.
pub const DATE_FORMATS: &[&str] = &["March 5, 1994", "3/5/94", "03/05/1994", "5 March 1994", "Saturday, March 5, 1994", "Mar 5, 1994", "5.3.1994", "1994-03-05", "March 5, 1994 (2:30 pm)"];

fn date_as(v: f64, which: u8) -> String {
    // (there is no day before the first)
    let v = v.max(1.0);
    let (y, m, d) = ymd(v);
    let month = MONTHS[m as usize - 1];
    match which {
        1 => format!("{m}/{d}/{:02}", y % 100),
        2 => format!("{m:02}/{d:02}/{y}"),
        3 => format!("{d} {month} {y}"),
        4 => format!("{}, {month} {d}, {y}", DAYS[weekday(v) as usize]),
        5 => format!("{} {d}, {y}", &month[..3]),
        6 => format!("{d}.{m}.{y}"),
        7 => format!("{y}-{m:02}-{d:02}"),
        8 => format!("{month} {d}, {y} ({})", time_text(v)),
        _ => format!("{month} {d}, {y}"),
    }
}

/// `1.23e+03`.
fn scientific(x: f64, digits: usize) -> String {
    let s = format!("{x:.digits$e}");
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    let e: i32 = e.parse().unwrap_or(0);
    format!("{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
}

/// A number as a cell with the number type `f` shows it.
pub fn typed(x: f64, f: &CellNum) -> String {
    use NumKind::*;
    let x = if x.is_finite() { x } else { 0.0 };
    if f.kind == Date {
        return date_as(x, f.date);
    }
    let d = f.digits.min(15) as usize;
    let a = x.abs();
    let mut body = match f.kind {
        General | Text => general(a),
        Integer => fixed(a, 0),
        Percent => fixed(a * 100.0, d),
        Scientific => scientific(a, d),
        _ => fixed(a, d),
    };
    // (what rounds to nothing has no sign)
    let neg = x < 0.0 && body.split('e').next().is_some_and(|m| m.chars().any(|c| ('1'..='9').contains(&c)));
    if f.commas && f.kind != Scientific {
        body = thousands(&body);
    }
    if f.kind == Percent {
        body.push('%');
    }
    let (sym, behind) = match CURRENCIES.get(f.currency as usize) {
        Some(c) if f.cur_on => (c.1, c.2),
        _ => ("", false),
    };
    if behind {
        body = format!("{body} {sym}");
    }
    // the symbol in front: outside a minus sign; inside the parentheses,
    // or (aligned at the left) before them
    let front = if behind { "" } else { sym };
    match (f.neg, neg) {
        (NegStyle::CrDr, true) => format!("{front}{body} DR"),
        (NegStyle::CrDr, false) => format!("{front}{body} CR"),
        (NegStyle::Paren, true) if f.cur_align => format!("{front}({body})"),
        (NegStyle::Paren, true) => format!("({front}{body})"),
        (NegStyle::Minus, true) => format!("{front}-{body}"),
        _ => format!("{front}{body}"),
    }
}

/// The number a formula gets from a cell with "round for calculation":
/// the number as the cell shows it.
pub fn rounded(x: f64, f: &CellNum) -> f64 {
    use NumKind::*;
    let d = f.digits.min(15) as f64;
    match f.kind {
        General | Text => x,
        Integer => round_to(x, 0.0),
        Percent => round_to(x, d + 2.0),
        Scientific => scientific(x, d as usize).parse().unwrap_or(x),
        Date => x.floor(),
        _ => round_to(x, d),
    }
}

/// The number typed into (or shown in) a cell with the number type `f`:
/// with or without the currency symbol, separators, `%`, parentheses or
/// CR/DR; in a Percent cell 45 is 45 %, in a Date cell a date is its day.
pub fn typed_value(s: &str, f: &CellNum) -> Option<f64> {
    let mut t = s.trim().to_string();
    if t.is_empty() {
        return None;
    }
    if f.kind == NumKind::Date {
        return date_value(&t).or_else(|| parse_num(&t));
    }
    let mut neg = false;
    for tail in [" CR", " DR"] {
        if let Some(r) = t.strip_suffix(tail) {
            neg ^= tail == " DR";
            t = r.trim().to_string();
        }
    }
    if t.starts_with('(') && t.ends_with(')') {
        neg ^= true;
        t = t[1..t.len() - 1].trim().to_string();
    }
    // the cell's symbol (or a dollar sign), before or behind the number,
    // outside or inside the sign
    let own = CURRENCIES.get(f.currency as usize).map_or("$", |c| c.1);
    for sym in [own, "$"] {
        if let Some(r) = t.strip_suffix(sym) {
            t = r.trim().to_string();
        }
        for pre in ["", "-", "("] {
            if let Some(r) = t.strip_prefix(pre).and_then(|r| r.strip_prefix(sym)) {
                t = format!("{pre}{}", r.trim());
            }
        }
    }
    if t.starts_with('(') && t.ends_with(')') {
        neg ^= true;
        t = t[1..t.len() - 1].trim().to_string();
    }
    let pct = t.ends_with('%');
    let t = t.trim_end_matches('%').trim();
    let v = if t.contains(['e', 'E']) { t.parse::<f64>().ok().filter(|v| v.is_finite())? } else { parse_num(t)? };
    let v = if pct || f.kind == NumKind::Percent { v / 100.0 } else { v };
    Some(if neg { -v } else { v })
}

/// A number so that reading it again gives exactly the same number.
pub fn exact(x: f64) -> String {
    format!("{x}")
}

/// Is text typed into a table cell a formula (formula recognition)?
/// What starts with `=` or `+` and can be calculated is; so is every
/// other expression with an operator, a function or a cell in it —
/// but not a plain number, not digits with hyphens (telephone and postal
/// numbers) and not a date written with slashes; in parentheses those
/// are formulas too.  `known`: is this a cell or a name?
pub fn recognized(s: &str, known: &dyn Fn(&str) -> bool) -> bool {
    let t = s.trim();
    if t.chars().count() < 2 || t.contains('\n') {
        return false;
    }
    let Some(e) = parse(t) else { return false };
    fn refs_ok(e: &Ex, known: &dyn Fn(&str) -> bool) -> bool {
        match e {
            Ex::Num(_) | Ex::Str(_) => true,
            Ex::Ref(a) => known(a),
            Ex::Range(a, b) => known(a) && known(b),
            Ex::Un(_, a) => refs_ok(a, known),
            Ex::Bin(_, a, b) => refs_ok(a, known) && refs_ok(b, known),
            Ex::Call(_, args) => args.iter().all(|a| refs_ok(a, known)),
        }
    }
    if !refs_ok(&e, known) {
        return false;
    }
    if t.starts_with('=') {
        return true;
    }
    let number = |e: &Ex| matches!(e, Ex::Num(_)) || matches!(e, Ex::Un('-' | '%', a) if matches!(**a, Ex::Num(_)));
    if number(&e) || matches!(e, Ex::Str(_)) {
        return false;
    }
    if t.starts_with('+') {
        return true;
    }
    let only = |ok: &str| t.chars().all(|c| c.is_ascii_digit() || ok.contains(c));
    let date = only("/") && t.matches('/').count() == 2;
    !(only("-") || date)
}

// ================================================================ data fill

/// A plain number as typed into a cell: (value, decimals, decimal comma).
fn typed_number(s: &str) -> Option<(f64, usize, bool)> {
    let t = s.trim();
    let body = t.strip_prefix('-').unwrap_or(t);
    let (int, frac) = body.split_once(['.', ',']).unwrap_or((body, ""));
    let ok = !int.is_empty() && int.chars().chain(frac.chars()).all(|c| c.is_ascii_digit()) && (frac.is_empty() == !body.contains(['.', ',']));
    let v: f64 = ok.then(|| t.replace(',', ".").parse().ok())??;
    Some((v, frac.len(), body.contains(',')))
}

/// A day or month name, in full or shortened (`Mon`, `Jan.`, German `Mo`):
/// (list, position, letters kept or 0, with a full stop).
fn named(s: &str) -> Option<(usize, usize, usize, bool)> {
    let t = s.trim();
    let (w, dot) = t.strip_suffix('.').map_or((t, false), |w| (w, true));
    let lw = w.to_lowercase();
    let n = lw.chars().count();
    let lists: [(&[&str], usize); 4] = [(&DAYS, 3), (&MONTHS, 3), (&TAGE, 2), (&MONATE, 3)];
    for (li, (list, short)) in lists.iter().enumerate() {
        for (k, name) in list.iter().enumerate() {
            let ln = name.to_lowercase();
            if ln == lw && !dot {
                return Some((li, k, 0, false));
            }
            if n == *short && ln.chars().count() > n && ln.starts_with(&lw) {
                return Some((li, k, n, dot));
            }
        }
    }
    None
}

/// Data Fill: the `n` values that continue the first cells of a line.
/// One number is repeated, two or more numbers go on in equal steps; day
/// and month names and texts that end in a number count on; anything else
/// is repeated in turn.
pub fn series(seeds: &[String], n: usize) -> Vec<String> {
    let Some(last) = seeds.last() else { return vec![String::new(); n] };
    let prev = seeds.len().checked_sub(2).map(|k| &seeds[k]);
    // numbers
    let typed: Vec<_> = seeds.iter().filter_map(|s| typed_number(s)).collect();
    if typed.len() == seeds.len() {
        let (x, _, comma) = typed[typed.len() - 1];
        let step = if typed.len() >= 2 { x - typed[typed.len() - 2].0 } else { 0.0 };
        let dec = typed.iter().map(|t| t.1).max().unwrap_or(0);
        return (1..=n)
            .map(|k| {
                let s = fixed(x + step * k as f64, dec);
                if comma { s.replace('.', ",") } else { s }
            })
            .collect();
    }
    // days and months
    if let Some((li, k, short, dot)) = named(last) {
        let lists: [&[&str]; 4] = [&DAYS, &MONTHS, &TAGE, &MONATE];
        let len = lists[li].len() as i64;
        let step = match prev.and_then(|p| named(p)) {
            Some((pl, pk, ..)) if pl == li => (k as i64 - pk as i64).rem_euclid(len),
            _ => 1,
        };
        let w = last.trim().trim_end_matches('.');
        let (upper, lower) = (w.chars().all(|c| !c.is_lowercase()), w.chars().all(|c| !c.is_uppercase()));
        return (1..=n as i64)
            .map(|j| {
                let name = lists[li][(k as i64 + step * j).rem_euclid(len) as usize];
                let mut s: String = if short > 0 { name.chars().take(short).collect() } else { name.to_string() };
                if upper && w.chars().count() > 1 {
                    s = s.to_uppercase();
                } else if lower {
                    s = s.to_lowercase();
                }
                if dot && s.chars().count() < name.chars().count() {
                    s.push('.');
                }
                s
            })
            .collect();
    }
    // text that ends in a number: Week 1, Week 2 …
    let split = |s: &str| {
        let t = s.trim_end();
        let digits = t.chars().rev().take_while(|c| c.is_ascii_digit()).count();
        let head: String = t.chars().take(t.chars().count() - digits).collect();
        (digits > 0 && digits < 15 && !head.is_empty()).then(|| (head, t[t.len() - digits..].parse::<i64>().unwrap_or(0), digits))
    };
    if let Some((head, x, width)) = split(last) {
        let step = match prev.and_then(|p| split(p)) {
            Some((h, px, _)) if h == head => x - px,
            _ => 1,
        };
        return (1..=n as i64).map(|j| format!("{head}{:0width$}", (x + step * j).max(0))).collect();
    }
    (0..n).map(|k| seeds[k % seeds.len()].clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::parse_ref;

    /// A little table of cell texts.
    struct Sheet(Vec<Vec<&'static str>>);

    impl Env for Sheet {
        fn get(&mut self, a: &str, b: Option<&str>) -> V {
            let Some((r0, c0)) = parse_ref(a) else { return V::Err };
            let Some(b) = b else { return self.at(c0, r0) };
            let Some((r1, c1)) = parse_ref(b) else { return V::Err };
            let mut v = vec![];
            for r in r0..=r1 {
                for c in c0..=c1 {
                    v.push(self.at(c, r));
                }
            }
            V::Blk(c1 - c0 + 1, v)
        }
        fn at(&mut self, col: usize, row: usize) -> V {
            self.0.get(row).and_then(|r| r.get(col)).map_or(V::Empty, |s| of_text(s))
        }
        fn here(&self) -> Option<(usize, usize)> {
            Some((1, 2))
        }
        fn now(&self) -> f64 {
            serial(2026, 12, 1).unwrap() + 0.75
        }
    }

    fn ev(f: &str) -> V {
        let mut s = Sheet(vec![vec!["1", "10", "100"], vec!["2", "20", "200"], vec!["3", "30", "300"], vec!["abc", "", "-3"], vec!["-1000", "300", "900"]]);
        eval(&parse(f).unwrap_or_else(|| panic!("{f} does not parse")), &mut s)
    }
    fn n(f: &str) -> f64 {
        match ev(f) {
            V::Num(x) => x,
            v => panic!("{f} = {v:?}"),
        }
    }
    fn t(f: &str) -> String {
        match ev(f) {
            V::Str(s) => s,
            v => panic!("{f} = {v:?}"),
        }
    }
    /// The answer as 6.2 shows it.
    fn g(f: &str) -> String {
        general(n(f))
    }

    #[test]
    fn parser_and_operators() {
        // left to right, as in 5.1
        assert_eq!(n("1+2*2"), 6.0);
        assert_eq!(n("1+(2*2)"), 5.0);
        assert_eq!(n("-3+1"), -2.0);
        assert_eq!(n("2^3"), 8.0);
        assert_eq!(n("=A1+B1"), 11.0);
        assert_eq!(n("[A1]+b1"), 11.0);
        // percent and remainder
        assert_eq!(n("10%"), 0.1);
        assert_eq!(n("7%3"), 1.0);
        assert_eq!(n("200*10%"), 20.0);
        // a decimal comma outside of functions; inside, the comma separates
        assert_eq!(n("1,5+1"), 2.5);
        assert_eq!(n("SUM(1,5)"), 6.0);
        assert_eq!(n("round(2.567;2)"), 2.57);
        // comparisons and logic
        assert_eq!((n("A1>3"), n("A1<>5"), n("C4<=-3"), n("A2=2")), (0.0, 1.0, 1.0, 1.0));
        assert_eq!(n("A4=\"ABC\""), 1.0);
        assert_eq!((n("1&0"), n("1|0"), n("!0"), n("A1=1&B1=10")), (0.0, 1.0, 1.0, 1.0));
        assert_eq!(t("IF(A1=1,\"yes\",\"no\")"), "yes");
        assert_eq!(t("\"say \"\"hi\"\"\""), "say \"hi\"");
        // what is not a formula
        for bad in ["1+", "FOO(1)", "SUM(", "ABS(1,2)", "PI(1)", "\"abc", "A1 B1", "(1+2", "1+*2", ""] {
            assert!(parse(bad).is_none(), "{bad}");
        }
        // errors
        for err in ["4/0", "SQRT(-1)", "LN(0)", "MOD(1,0)", "7%0", "FACT(-1)", "A1+(1/0)", "SUM(1,1/0)", "AVE(A4)", "VALUE(\"x\")", "CHOOSE(9,1,2)", "MDY(2,30,1994)"] {
            assert_eq!(ev(err), V::Err, "{err}");
        }
        assert!(is_plain(&parse("A1+B1*(2-C1)/-4").unwrap()));
        assert!(!is_plain(&parse("SUM(A1:B1)").unwrap()) && !is_plain(&parse("A1>2").unwrap()) && !is_plain(&parse("2^3").unwrap()));
        assert_eq!(normalize(" left(\"New York\",3)+a1 "), "LEFT(\"New York\",3)+A1");
        // every listed function is known to the evaluator, with its fewest and most arguments
        let mut s = Sheet(vec![]);
        for f in FUNCS {
            for count in [f.1, f.2.min(5)] {
                let v = call(f.0, &vec![Ex::Num(1.0); count as usize], &mut s);
                assert!(v.is_some() || !matches!(f.0, "PI" | "SUM" | "ABS" | "IF" | "TEXT" | "PMT" | "MDY"), "{}", f.0);
            }
        }
        assert!(FUNCS.windows(2).all(|w| w[0].0 < w[1].0), "the list is in alphabetical order");
    }

    #[test]
    fn numbers_as_shown() {
        assert_eq!(general(9.999937907870001), "9.99993790787");
        assert_eq!(general(0.05471792502351), "0.0547179250235");
        assert_eq!(general(162661500.0), "162661500");
        assert_eq!((general(0.1), general(-2.0), general(0.0), general(1e-20)), ("0.1".into(), "-2".into(), "0".into(), "0".into()));
    }

    #[test]
    fn statistics() {
        assert_eq!(n("SUM(A1:C3)"), 666.0);
        assert_eq!(n("SUM(A1:A3, C1, 5)"), 111.0);
        assert_eq!(n("AVE(A1:C1)"), 37.0);
        assert_eq!(n("AVERAGE(A1:C1)"), 37.0);
        // text and empty cells do not count
        assert_eq!(n("COUNT(A1:C4)"), 10.0);
        assert_eq!((n("MAX(A1:C4)"), n("MIN(A1:C4)")), (300.0, -3.0));
        assert_eq!(n("PRODUCT(A1:A3)"), 6.0);
        assert_eq!((n("QUOTIENT(100,5,2)"), n("SUBTRACT(100,5,2)")), (10.0, 93.0));
        assert_eq!(g("STDEV(5,-3,4)"), "4.35889894354");
        assert_eq!(n("VAR(5,-3,4)"), 19.0);
        assert_eq!(g("VARP(5,-3,4)"), "12.6666666667");
        assert_eq!(g("STDEVP(5,-3,4)"), "3.55902608401");
        assert_eq!((n("MEDIAN(A1:C1)"), n("MEDIAN(1,2,3,10)")), (10.0, 2.5));
    }

    #[test]
    fn mathematics() {
        // (compared with 6.2: INT, MOD, ROUND, LOG, ATAN2)
        assert_eq!(n("INT(-2.5)"), -2.0);
        assert_eq!(n("MOD(-7,3)"), -1.0);
        assert_eq!(n("ROUND(1234.567,-2)"), 1200.0);
        assert_eq!(n("ROUND(2.567,2)"), 2.57);
        assert_eq!(n("ROUND(-2.5,0)"), -3.0);
        assert_eq!(n("LOG(8,2)"), 3.0);
        assert_eq!(n("LOG(100)"), 2.0);
        assert_eq!(n("ATAN2(1,0)"), 0.0);
        assert_eq!(g("ATAN2(0,1)"), "1.57079632679");
        assert_eq!((n("ABS(-4)"), n("SIGN(-3)"), n("FACT(5)"), n("POWER(2,10)"), n("SQRT(81)"), n("MINUS(4)")), (4.0, -1.0, 120.0, 1024.0, 9.0, -4.0));
        assert_eq!((n("TRUNC(-2.99)"), n("TRUNC(2.567,1)")), (-2.0, 2.5));
        assert_eq!(g("PI()"), "3.14159265359");
        assert_eq!((g("EXP(1)"), g("LN(EXP(2))"), g("DEGREES(PI())"), g("SIN(RADIANS(30))"), g("COS(0)")), ("2.71828182846".into(), "2".into(), "180".into(), "0.5".into(), "1".into()));
        let r = n("RANDOM()");
        assert!((0.0..1.0).contains(&r) && r != n("RANDOM()"));
        assert_eq!(n("RANDOM(7)"), n("RANDOM(7)"));
    }

    #[test]
    fn logic() {
        assert_eq!((n("AND(1,1,0)"), n("AND(A1:C3)"), n("OR(0,0,3)"), n("OR(0,0)"), n("NOT(0)"), n("NOT(5)")), (0.0, 1.0, 1.0, 0.0, 1.0, 0.0));
        assert_eq!((n("TRUE()"), n("FALSE()")), (1.0, 0.0));
        assert_eq!((n("ISERR(1/0)"), n("ISERR(A1)"), n("ISERR2(SQRT(-1))")), (1.0, 0.0, 1.0));
        assert_eq!((n("ISNA(B4)"), n("ISNA(A4:C4)"), n("ISBLANK(B4)"), n("ISNA(NA())")), (1.0, 0.0, 1.0, 1.0));
        assert_eq!((n("ISTEXT(A4)"), n("ISTEXT(A1:C3)"), n("ISVALUE(A4)"), n("ISVALUE(A4:C4)")), (1.0, 0.0, 0.0, 1.0));
        // only the chosen side is calculated
        assert_eq!(n("IF(A1>0, 5, 1/0)"), 5.0);
        assert_eq!(ev("IF(0,1)"), V::Empty);
        assert_eq!(n("IF(AND(A1=1, OR(B1>50, C1>50)), SUM(A1:C1), 0)"), 111.0);
    }

    #[test]
    fn money_as_in_6_2() {
        // every one of these is what the real 6.2 shows
        assert_eq!(g("PMT(10,1000,12,0)"), "10000");
        assert_eq!(g("PMT(10%,1000,12,0)"), "146.7633151");
        assert_eq!(g("PMT(0.1,1000,12,500)"), "170.14497265");
        assert_eq!(g("PMT(0.1,1000,12,0,1)"), "-133.421195546");
        assert_eq!(g("PMT(0.1,1000,12,0,0)"), "-146.7633151");
        assert_eq!(g("PMT(0.1,1000,12,0,2)"), "-133.421195546");
        assert_eq!(g("FV(10,1000,100,5)"), "162661500");
        assert_eq!(g("FV(0.1,0,100,5)"), "610.51");
        assert_eq!(g("FV(0.1,1000,100,5,1)"), "-2282.071");
        assert_eq!(g("PV(10,100,5,0)"), "9.99993790787");
        assert_eq!(g("PV(0.1,100,5,500)"), "689.53933847");
        assert_eq!(g("PV(0.1,100,5,0,1)"), "-416.986544635");
        assert_eq!(g("PV(0.1,100,5,0,0)"), "-379.078676941");
        assert_eq!(g("RATE(1000,-200,6,0)"), "0.0547179250235");
        assert_eq!(ev("RATE(1000,200,6,0)"), V::Err);
        assert_eq!(ev("RATE(1000,-200,6,500)"), V::Err);
        assert_eq!(g("TERM(0.1,1000,200,0)"), "7.27254089734");
        assert_eq!(g("TERM(0.1,1000,-200,0)"), "7.27254089734");
        assert_eq!(g("TERM(0.1,0,100,2000)"), "11.5267046072");
        assert_eq!(g("NPER(0.1,0,100,2000)"), "11.5267046072");
        assert_eq!(g("NPV(10,20,30,10)"), "1.09691960932");
        assert_eq!(g("NPV(A5:C5,0.1)"), "15.026296018");
        assert_eq!(g("IRR(A5:C5,0.1)"), "0.110468635615");
        assert_eq!(g("IRR(A5:C5)"), "0.110468635615");
        assert_eq!((n("DDB(1000,100,5,2)"), n("SLN(1000,100,5)"), n("SYD(1000,100,5,2)")), (240.0, 180.0, 240.0));
        // without interest
        assert_eq!((n("PMT(0,1200,12,0)"), n("TERM(0,1000,100,0)"), n("FV(0,100,10,5)")), (100.0, 10.0, 150.0));
        assert_eq!(ev("TERM(0.1,1000,50,0)"), V::Err);
    }

    #[test]
    fn dates_and_times() {
        // (day 1 is January 1, 1900, and 1900 has no February 29: as 6.2)
        assert_eq!(n("MDY(12,25,1994)"), 34692.0);
        assert_eq!(n("MDY(3,1,1900)"), 60.0);
        assert_eq!(n("MDY(1,1,1900)"), 1.0);
        assert_eq!(n("MDY(2,29,2024)") - n("MDY(2,28,2024)"), 1.0);
        assert_eq!(t("DATETEXT(MDY(12,25,1994))"), "December 25, 1994");
        assert_eq!((n("MONTH(34692)"), n("DAY(34692)"), n("YEAR(34692)"), n("WEEKDAY(34692)")), (12.0, 25.0, 1994.0, 1.0));
        for d in ["12/25/1994", "12/25/94", "25.12.1994", "1994-12-25", "December 25, 1994", "25 Dec 1994", "25. Dezember 1994"] {
            assert_eq!(ev(&format!("DATEVALUE(\"{d}\")")), V::Num(34692.0), "{d}");
        }
        assert_eq!(ev("DATEVALUE(\"soon\")"), V::Err);
        // "now" of the test sheet is December 1, 2026, 18:00
        assert_eq!((n("YEAR()"), n("MONTH()"), n("DAY()"), n("HOUR()"), n("WEEKDAY()")), (2026.0, 12.0, 1.0, 18.0, 3.0));
        assert_eq!((t("DATE()"), t("TIME()")), ("December 1, 2026".into(), "6:00 pm".into()));
        assert_eq!(n("TODAY()"), n("MDY(12,1,2026)"));
        assert_eq!(n("NOW()") - n("TODAY()"), 0.75);
        assert_eq!(n("MDY(12,24)") - n("MDY()"), 23.0);
        assert_eq!((n("HMS(12,0,0)"), n("HMS(18)"), n("HOUR(0.75)"), n("MINUTE(HMS(7,45,30))"), n("SECOND(HMS(7,45,30))")), (0.5, 0.75, 18.0, 45.0, 30.0));
        assert_eq!((n("TIMEVALUE(\"6:00 pm\")"), n("TIMEVALUE(\"18:00\")"), n("TIMEVALUE(\"12:00 am\")")), (0.75, 0.75, 0.0));
        assert_eq!(t("TIMETEXT(HMS(0,5,0))"), "12:05 am");
        // days between two dates
        assert_eq!(n("DATEVALUE(\"1.3.2024\")-DATEVALUE(\"1.2.2024\")"), 29.0);
    }

    #[test]
    fn texts() {
        assert_eq!(t("LEFT(\"New York\",3)"), "New");
        assert_eq!(t("RIGHT(\"New York\",4)"), "York");
        assert_eq!(t("MID(\"abcdef\",2,3)"), "bcd");
        assert_eq!((n("FIND(\"c\",\"abcdef\")"), n("FIND(\"z\",\"abc\")")), (3.0, 0.0));
        assert_eq!(t("REPLACE(\"abcdef\",2,3,\"x\")"), "axef");
        assert_eq!(t("PROPER(\"new yORK\")"), "New York");
        assert_eq!((n("LENGTH(\"abc\")"), n("LEN(A4)"), n("LENGTH(C1)")), (3.0, 3.0, 3.0));
        assert_eq!((t("UPPER(A4)"), t("LOWER(\"ÄB\")"), t("TRIM(\"  a b \")")), ("ABC".into(), "äb".into(), "a b".into()));
        assert_eq!(t("CONCAT(\"a\",1,\"b\",A4:C4)"), "ababc");
        assert_eq!(n("VALUE(\"12.5\")+1"), 13.5);
        assert_eq!((t("TEXT(3.14159,2)"), t("TEXT(5)"), t("TEXT(2,2)"), t("TEXT(-0.001,2)")), ("3.14".into(), "5".into(), "2.00".into(), "0.00".into()));
        assert_eq!((t("REPEAT(\"ab\",3)"), t("CHAR(65)"), n("CODE(\"A\")")), ("ababab".into(), "A".into(), 65.0));
        assert_eq!((t("CURRENCY(1234.5)"), t("CURRENCY(-1234567.891)"), t("CURRENCY(0)")), ("$1,234.50".into(), "($1,234,567.89)".into(), "$0.00".into()));
        // text in arithmetic counts as 0, text that is a number as that number
        assert_eq!((n("A4+1"), n("\"2\"*3")), (1.0, 6.0));
    }

    #[test]
    fn cells_and_lookups() {
        // (LOOKUP, MATCH and INDEX compared with 6.2)
        assert_eq!(n("LOOKUP(A1:C3,2)"), 200.0);
        assert_eq!(n("LOOKUP(A1:C3,2,1)"), 20.0);
        assert_eq!(n("LOOKUP(A1:C3,2.5,2)"), 200.0);
        assert_eq!(ev("LOOKUP(A1:C3,0.5)"), V::Err);
        assert_eq!(n("MATCH(A1:C3,2)"), 200.0);
        assert_eq!(ev("MATCH(A1:C3,20)"), V::Empty);
        assert_eq!(n("INDEX(A1:C3,2,3)"), 30.0);
        assert_eq!(ev("INDEX(A1:C3,4,1)"), V::Err);
        assert_eq!(n("LOOKUP2(A1:C3,100,3)"), 300.0);
        assert_eq!(n("LOOKUP2(A1:C3,50,2.5)"), 20.0);
        assert_eq!(ev("MATCH2(A1:C3,50,2)"), V::Empty);
        assert_eq!(n("MATCH2(A1:C3,10,2)"), 20.0);
        assert_eq!(n("LOOKUP(A1:C1,10,1)"), 100.0);
        assert_eq!((n("VLOOKUP(2,A1:C3,3)"), n("VLOOKUP(2.9,A1:C3,2)"), n("HLOOKUP(10,A1:C3,2)")), (200.0, 20.0, 20.0));
        assert_eq!(ev("VLOOKUP(2.9,A1:C3,2,1)"), V::Err);
        assert_eq!(t("VLOOKUP(\"ABC\",A1:C4,1)"), "abc");
        assert_eq!((n("CHOOSE(2,5,6,7)"), n("CHOOSE(3,A1:C1)")), (6.0, 100.0));
        assert_eq!((n("CELL(2,3)"), n("CELL(\"c1\")"), n("SUM(BLOCK(1,1,3,1))")), (30.0, 100.0, 111.0));
        assert_eq!((n("COL()"), n("ROW()")), (3.0, 2.0));
    }

    #[test]
    fn fill_series() {
        let s = |seeds: &[&str], n: usize| series(&seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>(), n).join(" ");
        assert_eq!(s(&["1", "2"], 3), "3 4 5");
        assert_eq!(s(&["5", "10"], 2), "15 20");
        assert_eq!(s(&["10", "8"], 3), "6 4 2");
        assert_eq!(s(&["7"], 2), "7 7");
        assert_eq!(s(&["1,5", "2,0"], 2), "2,5 3,0");
        assert_eq!(s(&["0.25", "0.5"], 2), "0.75 1.00");
        assert_eq!(s(&["Monday"], 2), "Tuesday Wednesday");
        assert_eq!(s(&["Sat"], 2), "Sun Mon");
        assert_eq!(s(&["Mon", "Wed"], 3), "Fri Sun Tue");
        assert_eq!(s(&["JAN"], 1), "FEB");
        assert_eq!(s(&["november"], 2), "december january");
        assert_eq!(s(&["Jan."], 4), "Feb. Mar. Apr. May");
        assert_eq!(s(&["Montag"], 1), "Dienstag");
        assert_eq!(s(&["Mo"], 2), "Di Mi");
        assert_eq!(s(&["Okt"], 3), "Nov Dez Jan");
        assert_eq!(s(&["Week 1"], 2), "Week 2 Week 3");
        assert_eq!(s(&["Q1", "Q3"], 2), "Q5 Q7");
        assert_eq!(s(&["No. 08"], 3), "No. 09 No. 10 No. 11");
        assert_eq!(s(&["x"], 2), "x x");
        assert_eq!(s(&["yes", "no"], 3), "yes no yes");
        assert_eq!(s(&[], 2), " ");
    }

    #[test]
    fn number_types() {
        use NumKind::*;
        let f = |k: NumKind| CellNum::of(k);
        let all = |f: &CellNum| [1234.567, -1234.567, 0.0, 12345678.9].map(|x| typed(x, f));
        // (every line as the real 6.2 shows these four numbers)
        assert_eq!(all(&f(General)), ["1234.567", "-1234.567", "0", "12345678.9"]);
        assert_eq!(all(&f(Integer)), ["1235", "-1235", "0", "12345679"]);
        assert_eq!(all(&f(Fixed)), ["1234.57", "-1234.57", "0.00", "12345678.90"]);
        assert_eq!(all(&f(Currency)), ["$1,234.57", "($1,234.57)", "$0.00", "$12,345,678.90"]);
        assert_eq!(all(&f(Accounting)), ["$1,234.57", "$(1,234.57)", "$0.00", "$12,345,678.90"]);
        assert_eq!(all(&f(Commas)), ["1,234.57", "(1,234.57)", "0.00", "12,345,678.90"]);
        assert_eq!(all(&f(Scientific)), ["1.23e+03", "-1.23e+03", "0.00e+00", "1.23e+07"]);
        // (a day number beyond 6.2's calendar: it shows January 27, 2955 there)
        assert_eq!(all(&f(Date)), ["May 19, 1903", "January 1, 1900", "January 1, 1900", "April 26, 35701"]);
        assert_eq!(all(&f(Text)), all(&f(General)));
        // Percent: a hundred times the number (6.2: the result 1234567, -0.004)
        assert_eq!([1234567.0, -0.004, 0.0045, 0.0].map(|x| typed(x, &f(Percent))), ["123456700.00%", "-0.40%", "0.45%", "0.00%"]);
        // what rounds to nothing has no sign (6.2: -0.004 as Fixed, -0.001 as Currency)
        assert_eq!((typed(-0.004, &f(Fixed)), typed(-0.001, &CellNum { neg: NegStyle::Minus, ..f(Currency) })), ("0.00".into(), "$0.00".into()));
        // the options, as 6.2 shows them: CR/DR, the symbol with a minus sign, commas
        let crdr = CellNum { neg: NegStyle::CrDr, ..f(Fixed) };
        assert_eq!([1234567.891, -1234567.891, 0.0, 10.0].map(|x| typed(x, &crdr)), ["1234567.89 CR", "1234567.89 DR", "0.00 CR", "10.00 CR"]);
        assert_eq!(typed(-1234.5, &CellNum { neg: NegStyle::Minus, ..f(Accounting) }), "$-1,234.50");
        assert_eq!(typed(-1234.5, &CellNum { neg: NegStyle::Minus, ..f(Currency) }), "$-1,234.50");
        let commas = CellNum { commas: true, ..f(General) };
        assert_eq!((typed(1234.5, &commas), typed(-1234.5, &commas), typed(1234567.891, &commas)), ("1,234.5".into(), "-1,234.5".into(), "1,234,567.891".into()));
        // ours: digits, other symbols, the date formats
        assert_eq!(typed(2.0 / 3.0, &CellNum { digits: 15, ..f(Fixed) }), "0.666666666666667");
        assert_eq!(typed(1234.567, &CellNum { digits: 0, ..f(Currency) }), "$1,235");
        assert_eq!(typed(-1234.567, &CellNum { currency: 5, ..f(Currency) }), "(1,234.57 DM)");
        assert_eq!(typed(1234.567, &CellNum { currency: 1, cur_on: true, ..f(Fixed) }), "€1234.57");
        assert_eq!(typed(5e-7, &CellNum { digits: 3, ..f(Scientific) }), "5.000e-07");
        let day = serial(1994, 3, 5).unwrap() + 14.5 / 24.0;
        let dates: Vec<String> = (0..DATE_FORMATS.len()).map(|k| typed(day, &CellNum { date: k as u8, ..f(Date) })).collect();
        assert_eq!(dates, DATE_FORMATS);
        // every type and option reads its own text again
        for k in NumKind::ALL {
            for neg in [NegStyle::Minus, NegStyle::Paren, NegStyle::CrDr] {
                for (cur_on, cur_align, currency) in [(false, false, 0), (true, false, 0), (true, true, 0), (true, false, 5)] {
                    let nf = CellNum { neg, cur_on, cur_align, currency, digits: 4, commas: k != Scientific, ..f(k) };
                    for x in [1234.5f64, -1234.5, 0.0, -0.25, 40000.0] {
                        let want = if k == Date { x.max(1.0).floor() } else if k == Integer { round_to(x, 0.0) } else { x };
                        let got = typed_value(&typed(x, &nf), &nf);
                        assert!(got.is_some_and(|g| (g - want).abs() < 1e-9), "{k:?} {neg:?} {cur_on} {cur_align}: {x} is shown as {} and read as {got:?}", typed(x, &nf));
                    }
                }
            }
        }
        // what is typed: in a Percent cell a number is so many percent; a date is its day
        assert_eq!(typed_value("45", &f(Percent)), Some(0.45));
        assert_eq!(typed_value("3/5/94", &f(Date)), serial(1994, 3, 5));
        assert_eq!((typed_value("$1,234.5", &f(Fixed)), typed_value("(7)", &f(General)), typed_value("abc", &f(Fixed))), (Some(1234.5), Some(-7.0), None));
        // round for calculation: the number as it is shown
        assert_eq!((rounded(2.6, &f(Integer)), rounded(1234.567, &f(Currency)), rounded(0.12345, &f(Percent)), rounded(1234.567, &f(General))), (3.0, 1234.57, 0.1235, 1234.567));
        assert_eq!(rounded(1234.567, &f(Scientific)), 1230.0);
    }

    #[test]
    fn formulas_recognized_while_typing() {
        let known = |n: &str| matches!(n, "A1" | "B2" | "RATE");
        // (as the real 6.2 takes them …)
        for yes in ["+a1+1", "a1+1", "2+3", "(7/9/94)", "sum(a1:a1)", "3*4", "a1", "a1 + 1", "rate*2", "-a1", "(222-5000)"] {
            assert!(recognized(yes, &known), "{yes}");
        }
        for no in ["222-5000", "1-801-222-4555", "84057-2399", "123-45-6789", "7/9/94", "12", "-5", "hello", "hello*2", "c9+1", "", "+", "=", "*", "50%", "1,234.50", "3 apples", "\"abc\""] {
            assert!(!recognized(no, &known), "{no}");
        }
        // … and ours: a formula may start with = as in a spreadsheet
        assert!(recognized("=a1+1", &known) && recognized("=5", &known) && !recognized("=hello", &known));
    }
    #[test]
    fn operator_order_is_a_preference() {
        let val = |f: &str| match eval(&parse(f).unwrap(), &mut Sheet(vec![])) {
            V::Num(n) => n,
            v => panic!("{f}: {v:?}"),
        };
        // 5.1: strictly from left to right
        set_normal_order(false);
        assert_eq!(val("1+2*2"), 6.0);
        assert_eq!(val("2+3^2"), 25.0);
        assert_eq!(val("10-4/2"), 3.0);
        // 6.x: powers, then * and /, then + and -; equal rank from left to right
        set_normal_order(true);
        assert_eq!(val("1+2*2"), 5.0);
        assert_eq!(val("2+3^2"), 11.0);
        assert_eq!(val("10-4/2"), 8.0);
        assert_eq!(val("10-4-3"), 3.0);
        assert_eq!(val("2*3+4*5"), 26.0);
        assert_eq!(val("(1+2)*2"), 6.0);
        assert_eq!(val("-2*3+1"), -5.0);
        set_normal_order(false);
    }

}
