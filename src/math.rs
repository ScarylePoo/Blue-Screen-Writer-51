//! Math: Table Edit, 5 Math (cell formulas with the spreadsheet functions
//! of `formula.rs`, `+` subtotal, `=` total, `*` grand total, Copy
//! Formula, Calculate, the list of functions, names for cells, and Data
//! Fill), floating cells, and Alt-F7, 3 Math columns (`[Math Def]`,
//! `[Math On]`/`[Math Off]`, operators `+ = * t T N !`).
//!
//! Like WP 5.1, formulas are calculated strictly from left to right
//! (`A1+B1*2` = (A1+B1)×2); use parentheses to change the order.
//!
//! A formula may use cells of its own table (`B2`, `A1:C3`), names
//! (`[Name]` codes in the cells), and cells of other tables: the tables
//! of a document are TABLE_A, TABLE_B … in their order (`TABLE_A.B2`),
//! or have a name of their own.  Cells are calculated in the order they
//! need each other; cells that need each other in a circle show `??`.

use crate::doc::*;
use crate::editor::Editor;
use crate::formula::{self, V};
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::tables::{self, Table};
use crate::ui::{Outcome, Screen, Wp};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ============================================================ expressions

/// Now as a date value (see `formula::serial`).
fn now_serial() -> f64 {
    let (y, m, d, h, mi, _) = crate::sys::now_local();
    formula::serial(y, m as i64, d as i64).unwrap_or(0.0) + (h * 60 + mi) as f64 / 1440.0
}

/// Cells by name only (math columns).
struct Flat<'a>(&'a dyn Fn(&str) -> Option<f64>);

impl formula::Env for Flat<'_> {
    fn get(&mut self, a: &str, b: Option<&str>) -> V {
        if b.is_some() { V::Err } else { V::Num((self.0)(a).unwrap_or(0.0)) }
    }
    fn at(&mut self, _: usize, _: usize) -> V {
        V::Empty
    }
    fn here(&self) -> Option<(usize, usize)> {
        None
    }
    fn now(&self) -> f64 {
        now_serial()
    }
}

/// Evaluate a WP math formula left to right; references resolved by `get`.
pub fn eval_lr(f: &str, get: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    match formula::eval(&formula::parse(f)?, &mut Flat(get)) {
        V::Err => None,
        v => formula::num(&v),
    }
}

/// "B12" → (row 11, col 1).
pub fn parse_ref(s: &str) -> Option<(usize, usize)> {
    let s = s.trim().to_ascii_uppercase();
    let letters: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits = &s[letters.len()..];
    if letters.is_empty() || letters.len() > 3 || digits.is_empty() || digits.len() > 7 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut col = 0usize;
    for c in letters.chars() {
        col = col * 26 + (c as usize - 'A' as usize + 1);
    }
    let row: usize = digits.parse().ok()?;
    (row >= 1).then(|| (row - 1, col - 1))
}

/// Shift the cell references of a formula (Copy Formula).  Texts in
/// quotes, function names, names and addresses in brackets (`[C4]`) stay.
pub fn shift_formula(f: &str, dr: isize, dc: isize) -> String {
    let cs: Vec<char> = f.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '"' || cs[i] == '[' {
            let close = if cs[i] == '"' { '"' } else { ']' };
            let end = (i + 1..cs.len()).find(|&k| cs[k] == close).unwrap_or(cs.len() - 1);
            out.extend(&cs[i..=end]);
            i = end + 1;
        } else if cs[i].is_alphabetic() || cs[i] == '_' {
            let mut s = String::new();
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_' || cs[i] == '.') {
                s.push(cs[i]);
                i += 1;
            }
            // (TABLE_A.B2: the cell behind the last full stop)
            let (head, cell) = s.rsplit_once('.').map_or(("", s.as_str()), |(h, c)| (h, c));
            let is_call = cs[i..].iter().find(|c| !c.is_whitespace()) == Some(&'(');
            match parse_ref(cell).filter(|_| !is_call) {
                Some((r, c)) => {
                    let nr = (r as isize + dr).max(0) as usize;
                    let nc = (c as isize + dc).max(0) as usize;
                    if !head.is_empty() {
                        out.push_str(head);
                        out.push('.');
                    }
                    out.push_str(&format!("{}{}", tables::col_letter(nc), nr + 1));
                }
                None => out.push_str(&s),
            }
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}

/// Format a result: `digits` decimals, minus sign or parentheses.
pub fn fmt_num(v: f64, digits: u8, paren: bool) -> String {
    let d = digits.min(4) as usize;
    let s = format!("{:.d$}", v.abs());
    let neg = v < 0.0 && s.chars().any(|c| c.is_ascii_digit() && c != '0');
    match (neg, paren) {
        (true, true) => format!("({s})"),
        (true, false) => format!("-{s}"),
        _ => s,
    }
}

fn number_of(text: &str) -> Option<f64> {
    match formula::of_text(text) {
        V::Num(n) => Some(n),
        _ => None,
    }
}

fn chars_of(els: &[El]) -> String {
    els.iter()
        .filter_map(|e| match e {
            El::Ch(c) => Some(*c),
            El::Code(Code::HardSpace) => Some(' '),
            _ => None,
        })
        .collect()
}

// ============================================================ table math

pub(crate) fn cell_formula(els: &[El], t: &Table, r: usize, c: usize) -> Option<String> {
    let (a, b) = t.cell_range(els, r, c);
    els[a..b].iter().find_map(|e| match e {
        El::Code(Code::Formula(f)) => Some(f.clone()),
        _ => None,
    })
}

/// Set (or with None remove) the formula of a cell.
pub(crate) fn set_formula(els: &mut Vec<El>, t: &Table, r: usize, c: usize, f: Option<String>) {
    let (a, b) = t.cell_range(els, r, c);
    if let Some(k) = (a..b).find(|&k| matches!(els[k], El::Code(Code::Formula(_)))) {
        els.remove(k);
    }
    if let Some(f) = f.filter(|f| !f.trim().is_empty()) {
        els.insert(a, El::Code(Code::Formula(formula::normalize(&f))));
    }
}

/// Is this something Table Edit, Math, Formula takes?
pub(crate) fn valid_formula(s: &str) -> bool {
    matches!(s.trim(), "" | "+" | "=" | "*") || formula::parse(s).is_some()
}

/// A cell: (table, row, column).
type Key = (usize, usize, usize);
/// Cells from (row, column) to (row, column).
type Rect = [usize; 4];

struct Tab {
    t: Table,
    /// TABLE_A …, and the name given to the table.
    alias: Vec<String>,
    /// The names in this table, in upper case.
    names: Vec<(String, Rect)>,
    /// Number types, locked and ignored cells.
    types: NumTypes,
}

/// The cells a `[Name]` code in cell (r, c) stands for.
fn name_rect(t: &Table, r: usize, c: usize, cols: u16, rows: u16) -> Rect {
    let (nr, nc) = (t.rows.len().max(1), t.cols.len().max(1));
    match (cols as usize, rows as usize) {
        (0, 0) => [0, 0, nr - 1, nc - 1],
        (_, 0) => [0, c, nr - 1, c],
        (0, _) => [r, 0, r, nc - 1],
        (w, h) => [r, c, (r + h - 1).min(nr - 1), (c + w - 1).min(nc - 1)],
    }
}

/// The `[Name]` codes of a table: (element index, row, column).
fn name_codes(els: &[El], t: &Table) -> Vec<(usize, usize, usize)> {
    let mut v = vec![];
    for r in 0..t.rows.len() {
        for c in 0..t.rows[r].len() {
            let (a, b) = t.cell_range(els, r, c);
            v.extend((a..b).filter(|&k| matches!(els[k], El::Code(Code::TblName { .. }))).map(|k| (k, r, c)));
        }
    }
    v
}

/// Every table of the document, in order.
fn all_tables(els: &[El]) -> Vec<Table> {
    let mut v = vec![];
    let mut i = 0;
    while i < els.len() {
        if let El::Code(Code::TblDef { .. }) = els[i] {
            if let Some(t) = tables::parse(els, i) {
                i = t.off.max(i);
                v.push(t);
            }
        }
        i += 1;
    }
    v
}

/// All tables and floating cells of a document, calculated on demand.
struct Calc<'a> {
    els: &'a [El],
    tabs: Vec<Tab>,
    memo: HashMap<Key, V>,
    /// The cells being calculated right now, one inside the other.
    busy: Vec<Key>,
    /// The table whose cells a formula means with `B2`, and its own cell.
    home: Option<usize>,
    cur: Option<Key>,
    now: f64,
    /// The chain of cells got too long: these are calculated on their own
    /// first, and what was calculated meanwhile does not count.
    pending: Vec<Key>,
    tainted: bool,
    tops: Vec<Key>,
}

/// How many cells may be calculated one inside the other.
const DEPTH: usize = 48;

impl<'a> Calc<'a> {
    fn new(els: &'a [El]) -> Self {
        let tabs = all_tables(els)
            .into_iter()
            .enumerate()
            .map(|(k, t)| {
                let mut alias = vec![format!("TABLE_{}", tables::col_letter(k))];
                let mut names = vec![];
                for (i, r, c) in name_codes(els, &t) {
                    let El::Code(Code::TblName { name, cols, rows }) = &els[i] else { continue };
                    if (*cols, *rows) == (0, 0) {
                        alias.push(name.to_uppercase());
                    }
                    names.push((name.to_uppercase(), name_rect(&t, r, c, *cols, *rows)));
                }
                let types = NumTypes::of(els, &t);
                Tab { t, alias, names, types }
            })
            .collect();
        Calc { els, tabs, memo: HashMap::new(), busy: vec![], home: None, cur: None, now: now_serial(), pending: vec![], tainted: false, tops: vec![] }
    }

    fn table_named(&self, n: &str) -> Option<usize> {
        self.tabs.iter().position(|t| t.alias.iter().any(|a| a == n))
    }

    fn name_in(&self, ti: usize, n: &str) -> Option<Rect> {
        self.tabs[ti].names.iter().find(|x| x.0 == n).map(|x| x.1)
    }

    /// A cell address or a name of table `ti`.
    fn in_table(&self, ti: usize, n: &str) -> Option<Rect> {
        parse_ref(n).map(|(r, c)| [r, c, r, c]).or_else(|| self.name_in(ti, n))
    }

    /// What a reference stands for: `B2`, `NAME`, `TABLE_A`, `TABLE_A.B2`,
    /// `TABLE_A.NAME`, and where two names cross (`ROWNAME.COLNAME`).
    fn resolve(&self, n: &str) -> Option<(usize, Rect)> {
        let cross = |a: Rect, b: Rect| {
            let r = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
            (r[0] <= r[2] && r[1] <= r[3]).then_some(r)
        };
        let parts: Vec<&str> = n.split('.').collect();
        match parts[..] {
            [one] => {
                if let Some(r) = self.home.and_then(|h| self.in_table(h, one).map(|r| (h, r))) {
                    return Some(r);
                }
                (0..self.tabs.len()).find_map(|ti| self.name_in(ti, one).map(|r| (ti, r))).or_else(|| {
                    let ti = self.table_named(one)?;
                    Some((ti, name_rect(&self.tabs[ti].t, 0, 0, 0, 0)))
                })
            }
            [a, b] => {
                if let Some(ti) = self.table_named(a) {
                    return self.in_table(ti, b).map(|r| (ti, r));
                }
                let ((ta, ra), (tb, rb)) = (self.resolve(a)?, self.resolve(b)?);
                (ta == tb).then(|| cross(ra, rb)).flatten().map(|r| (ta, r))
            }
            [a, b, c] => {
                let ti = self.table_named(a)?;
                cross(self.in_table(ti, b)?, self.in_table(ti, c)?).map(|r| (ti, r))
            }
            _ => None,
        }
    }

    /// The value of a cell; its formula is calculated first.
    fn value(&mut self, key: Key) -> V {
        if let Some(v) = self.memo.get(&key) {
            return v.clone();
        }
        let (ti, r, c) = key;
        let Some(tab) = self.tabs.get(ti) else { return V::Err };
        if r >= tab.t.rows.len() || c >= tab.t.rows[r].len() {
            return V::Empty;
        }
        let nf = tab.types.at(r, c);
        let v = match cell_formula(self.els, &tab.t, r, c) {
            None => {
                let (a, b) = tab.t.cell_range(self.els, r, c);
                typed_cell(&self.els[a..b], nf.as_ref()).0
            }
            // a cell that needs itself
            Some(_) if self.busy.contains(&key) => return V::Err,
            Some(_) if self.busy.len() >= DEPTH => {
                self.tainted = true;
                self.pending.push(key);
                return V::Err;
            }
            Some(f) => {
                self.busy.push(key);
                let saved = (self.home, self.cur);
                (self.home, self.cur) = (Some(ti), Some(key));
                let v = self.run(&f);
                (self.home, self.cur) = saved;
                self.busy.pop();
                v
            }
        };
        // (round for calculation: formulas get the number as it is shown)
        let v = match (v, nf) {
            (V::Num(x), Some(f)) if f.round => V::Num(formula::rounded(x, &f)),
            (v, _) => v,
        };
        if !self.tainted {
            self.memo.insert(key, v.clone());
        }
        v
    }

    /// The value a formula gets from a cell: nothing from a cell that is
    /// ignored when calculating.
    fn seen(&mut self, key: Key) -> V {
        let ignored = self.tabs.get(key.0).is_some_and(|t| t.types.opt(key.1, key.2).ignore);
        if ignored && self.cur != Some(key) { V::Empty } else { self.value(key) }
    }

    /// Calculate the formula `f` of the cell `self.cur` (none: a floating cell).
    fn run(&mut self, f: &str) -> V {
        let (Some((ti, r, c)), true) = (self.cur, matches!(f, "+" | "=" | "*")) else {
            return match formula::parse(f) {
                Some(e) => formula::scalar(formula::eval(&e, self)),
                None => V::Err,
            };
        };
        // subtotal: the numbers above, up to the last subtotal; total: the
        // subtotals above; grand total: the totals above
        let mut sum = 0.0;
        for rr in (0..r).rev() {
            let kind = cell_formula(self.els, &self.tabs[ti].t, rr, c);
            let kind = kind.as_deref();
            if kind == Some(f) {
                break;
            }
            let counts = match f {
                "+" => !matches!(kind, Some("=" | "*")),
                "=" => kind == Some("+"),
                _ => kind == Some("="),
            };
            if let (true, V::Num(x)) = (counts, self.seen((ti, rr, c))) {
                sum += x;
            }
        }
        V::Num(sum)
    }

    /// Calculate from the top: chains of cells longer than `DEPTH` are
    /// taken in pieces, the far end first.
    fn settle(&mut self, f: &dyn Fn(&mut Self) -> V) -> V {
        for _ in 0..10_000 {
            self.tainted = false;
            self.busy.clear();
            let v = f(self);
            if !self.tainted {
                return v;
            }
            for k in std::mem::take(&mut self.pending) {
                self.top(k);
            }
        }
        V::Err
    }

    fn top(&mut self, key: Key) -> V {
        if self.tops.contains(&key) {
            // a long circle
            self.memo.insert(key, V::Err);
            return V::Err;
        }
        self.tops.push(key);
        let (home, cur) = (self.home, self.cur);
        let v = self.settle(&|s| s.value(key));
        (self.home, self.cur) = (home, cur);
        self.tops.pop();
        v
    }
}

impl formula::Env for Calc<'_> {
    fn get(&mut self, a: &str, b: Option<&str>) -> V {
        let Some((ti, mut r)) = self.resolve(a) else { return V::Err };
        if let Some(b) = b {
            match self.resolve(b) {
                Some((tb, rb)) if tb == ti => r = [r[0].min(rb[0]), r[1].min(rb[1]), r[2].max(rb[2]), r[3].max(rb[3])],
                _ => return V::Err,
            }
        }
        if (r[0], r[1]) == (r[2], r[3]) {
            return self.seen((ti, r[0], r[1]));
        }
        // (a block never reaches beyond the table)
        let t = &self.tabs[ti].t;
        let (r1, c1) = (r[2].min(t.rows.len().saturating_sub(1)), r[3].min(t.cols.len().saturating_sub(1)));
        if r[0] > r1 || r[1] > c1 {
            return V::Empty;
        }
        let mut v = vec![];
        for rr in r[0]..=r1 {
            for cc in r[1]..=c1 {
                v.push(self.seen((ti, rr, cc)));
            }
        }
        V::Blk(c1 - r[1] + 1, v)
    }
    fn at(&mut self, col: usize, row: usize) -> V {
        match self.home {
            Some(h) => self.seen((h, row, col)),
            None => V::Err,
        }
    }
    fn here(&self) -> Option<(usize, usize)> {
        self.cur.map(|(_, r, c)| (r, c))
    }
    fn now(&self) -> f64 {
        self.now
    }
}

/// A result as it stands in the cell.  What 5.1 can calculate too is
/// shown with two decimals as there (unless results are shown the 6.2
/// way); results of the newer functions and operators as they are; an
/// error as `??`.
fn show(v: &V, f: &str, paren: bool, nf: Option<&CellNum>) -> String {
    // a number type set for the cell, its column or the table decides
    match (v, nf) {
        (V::Num(x), Some(nf)) => return formula::typed(*x, nf),
        (V::Empty, Some(nf)) if nf.kind != NumKind::Text => return formula::typed(0.0, nf),
        _ => {}
    }
    // (Work Like, "Formula Results Shown": 6.2 shows them as they are, 2+3 = 5 and not 5.00)
    let plain = !crate::compat::is62("digits") && (matches!(f, "+" | "=" | "*") || formula::parse(f).is_some_and(|e| formula::is_plain(&e)));
    match v {
        V::Num(x) if plain => fmt_num(*x, 2, paren),
        V::Empty if plain => fmt_num(0.0, 2, paren),
        V::Num(x) => {
            // (Table Options: Display Negative Results)
            let s = formula::general(*x);
            match s.strip_prefix('-') {
                Some(abs) if paren => format!("({abs})"),
                _ => s,
            }
        }
        V::Str(s) => s.clone(),
        V::Err => "??".into(),
        _ => String::new(),
    }
}

/// The `[Flt Cell End]` that closes the `[Flt Cell Begin]` at `i`.
pub(crate) fn float_end(els: &[El], i: usize) -> Option<usize> {
    for (k, e) in els.iter().enumerate().skip(i + 1) {
        match e {
            El::Code(Code::FltCellEnd) => return Some(k),
            El::Code(Code::FltCell(_) | Code::TblDef { .. } | Code::Cell | Code::Row | Code::TblOff) => return None,
            _ => {}
        }
    }
    None
}

/// A cell's elements with another text: the codes that say what the cell
/// is first, the text where the old text stood among the other codes.
fn with_text(cell: &[El], text: &str) -> Vec<El> {
    let is_text = |e: &El| matches!(e, El::Ch(_) | El::Code(Code::HRt | Code::Tab | Code::HardSpace | Code::HardHyphen));
    let mut out: Vec<El> = cell.iter().filter(|e| is_setting(e)).cloned().collect();
    let rest: Vec<&El> = cell.iter().filter(|e| !is_setting(e)).collect();
    // (an empty cell: before the codes that end an attribute)
    let lead = rest.iter().position(|e| is_text(e)).or_else(|| rest.iter().position(|e| matches!(e, El::Code(Code::AttrOff(_))))).unwrap_or(rest.len());
    out.extend(rest[..lead].iter().map(|e| (*e).clone()));
    out.extend(text.chars().map(El::Ch));
    out.extend(rest[lead..].iter().filter(|e| !is_text(e)).map(|e| (*e).clone()));
    out
}

/// A cell without a formula: its value, and — when it has a number type
/// and holds a number — the number as exact as it was typed and the text
/// that shows it.  The number that was typed is kept in a `[Value]` code
/// as long as the cell reads as that code left it.
fn typed_cell(cell: &[El], nf: Option<&CellNum>) -> (V, Option<(f64, String)>) {
    let text = chars_of(cell);
    // (texts on lines of their own or with a tab between them, as Join
    // leaves them, are not the digits of one number)
    let parts = cell.split(|e| matches!(e, El::Code(Code::HRt | Code::Tab | Code::Fmt(crate::fmt::Fmt::HardTab(_)))));
    let one = parts.filter(|p| !chars_of(p).trim().is_empty()).count() < 2;
    let Some(nf) = nf.filter(|f| one && f.kind != NumKind::Text) else { return (formula::of_text(&text), None) };
    let kept = cell.iter().find_map(|e| match e {
        El::Code(Code::NumVal { val, shown }) if shown.trim() == text.trim() => val.parse::<f64>().ok(),
        _ => None,
    });
    match kept.or_else(|| formula::typed_value(&text, nf)) {
        Some(x) => (V::Num(x), Some((x, formula::typed(x, nf)))),
        None => (formula::of_text(&text), None),
    }
}

/// Recalculate the formulas of the table whose [Tbl Def] is at `only`,
/// or every table and floating cell of the document; numbers typed into
/// cells with a number type are shown in it.  Returns what changed:
/// (from, to, new length), last first.
fn calc(els: &mut Vec<El>, only: Option<usize>) -> Vec<(usize, usize, usize)> {
    let mut edits: Vec<(usize, usize, Vec<El>)> = vec![];
    {
        let mut k = Calc::new(els);
        for ti in 0..k.tabs.len() {
            let t = k.tabs[ti].t.clone();
            if only.is_some_and(|d| d != t.def) {
                continue;
            }
            let paren = tables::opt_at(els, t.def).neg_paren;
            for r in 0..t.rows.len() {
                for c in 0..t.rows[r].len() {
                    let nf = k.tabs[ti].types.at(r, c);
                    let (a, b) = t.cell_range(els, r, c);
                    let Some(f) = cell_formula(els, &t, r, c) else {
                        // a typed number in a cell with a number type
                        let Some((x, shown)) = typed_cell(&els[a..b], nf.as_ref()).1 else { continue };
                        let mut cell: Vec<El> = els[a..b].iter().filter(|e| !matches!(e, El::Code(Code::NumVal { .. }))).cloned().collect();
                        let at = cell.iter().rposition(is_setting).map_or(0, |k| k + 1);
                        cell.insert(at, El::Code(Code::NumVal { val: formula::exact(x), shown: shown.clone() }));
                        edits.push((a, b, with_text(&cell, &shown)));
                        continue;
                    };
                    let text = show(&k.top((ti, r, c)), &f, paren, nf.as_ref());
                    let cell: Vec<El> = els[a..b].iter().filter(|e| !matches!(e, El::Code(Code::NumVal { .. }))).cloned().collect();
                    edits.push((a, b, with_text(&cell, &text)));
                }
            }
        }
        // floating cells: `B2` means the table before them (else the first)
        for i in 0..els.len() {
            let (El::Code(Code::FltCell(f)), None) = (&els[i], only) else { continue };
            let Some(j) = float_end(els, i) else { continue };
            let home = k.tabs.iter().rposition(|t| t.t.def < i).or((!k.tabs.is_empty()).then_some(0));
            (k.home, k.cur) = (home, None);
            let v = k.settle(&|s| s.run(f));
            edits.push((i + 1, j, show(&v, f, false, None).chars().map(El::Ch).collect()));
        }
    }
    // write the values, last cell first (indices shift)
    edits.sort_by(|a, b| b.0.cmp(&a.0));
    let mut done = vec![];
    for (a, b, new) in edits {
        if els[a..b] != new[..] {
            done.push((a, b, new.len()));
            els.splice(a..b, new);
        }
    }
    done
}

/// Where the element at `pos` is after `calc` changed the cells `done`.
fn moved_pos(done: &[(usize, usize, usize)], pos: usize) -> usize {
    let mut p = pos as isize;
    for &(a, b, n) in done {
        if b <= pos {
            p += n as isize - (b - a) as isize;
        } else if a < pos {
            p += (a + n).min(pos) as isize - pos as isize;
        }
    }
    p.max(0) as usize
}

/// Recalculate every formula of the table whose [Tbl Def] is at `def`.
pub fn calc_table(els: &mut Vec<El>, def: usize) {
    calc(els, Some(def));
}

/// The same, and where the element at `pos` is afterwards.
pub fn calc_table_at(els: &mut Vec<El>, def: usize, pos: usize) -> usize {
    moved_pos(&calc(els, Some(def)), pos)
}

/// Recalculate every table and floating cell of the document.
pub fn calc_all(els: &mut Vec<El>) {
    calc(els, None);
}

/// The same, and where the element at `pos` is afterwards.
pub fn calc_all_at(els: &mut Vec<El>, pos: usize) -> usize {
    moved_pos(&calc(els, None), pos)
}

// ----------------------------------------------------------- number types

/// The codes at the start of a cell that say what the cell is; they
/// stand before its text.
fn is_setting(e: &El) -> bool {
    matches!(e, El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::TblName { .. } | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_) | Code::Formula(_) | Code::NumVal { .. }))
}

/// The number types of a table (the table's, every column's, every
/// cell's own) and the further settings of its cells.
pub struct NumTypes {
    pub table: Option<CellNum>,
    pub cols: Vec<Option<CellNum>>,
    pub cells: Vec<Vec<Option<CellNum>>>,
    opts: Vec<Vec<CellOpt>>,
}

impl NumTypes {
    pub fn of(els: &[El], t: &Table) -> NumTypes {
        let mut n = NumTypes { table: None, cols: vec![None; t.cols.len()], cells: vec![], opts: vec![] };
        for r in 0..t.rows.len() {
            n.cells.push(vec![None; t.rows[r].len()]);
            n.opts.push(vec![CellOpt::default(); t.rows[r].len()]);
            for c in 0..t.rows[r].len() {
                let (a, b) = t.cell_range(els, r, c);
                for e in &els[a..b] {
                    match e {
                        El::Code(Code::NumType { scope: NumScope::Cell, fmt }) => n.cells[r][c] = Some(*fmt),
                        El::Code(Code::NumType { scope: NumScope::Column, fmt }) if c < n.cols.len() && n.cols[c].is_none() => n.cols[c] = Some(*fmt),
                        El::Code(Code::NumType { scope: NumScope::Table, fmt }) if n.table.is_none() => n.table = Some(*fmt),
                        El::Code(Code::CellOpt(o)) => n.opts[r][c] = *o,
                        _ => {}
                    }
                }
            }
        }
        n
    }
    /// The number type that counts for cell (r, c): its own, else its
    /// column's, else the table's.
    pub fn at(&self, r: usize, c: usize) -> Option<CellNum> {
        let own = self.cells.get(r).and_then(|row| row.get(c)).copied().flatten();
        own.or(self.cols.get(c).copied().flatten()).or(self.table)
    }
    pub fn opt(&self, r: usize, c: usize) -> CellOpt {
        self.opts.get(r).and_then(|row| row.get(c)).copied().unwrap_or_default()
    }
    /// What is set for `scope` at cell (r, c).
    pub fn own(&self, scope: NumScope, r: usize, c: usize) -> Option<CellNum> {
        match scope {
            NumScope::Cell => self.cells.get(r).and_then(|row| row.get(c)).copied().flatten(),
            NumScope::Column => self.cols.get(c).copied().flatten(),
            NumScope::Table => self.table,
        }
    }
}

/// A number type in a few words (Reveal Codes, menus).
pub fn num_fmt_text(f: &CellNum) -> String {
    let d = CellNum::of(f.kind);
    let mut s = f.kind.name().to_string();
    if f.kind == NumKind::Date {
        return format!("{s} {}", formula::DATE_FORMATS.get(f.date as usize).unwrap_or(&formula::DATE_FORMATS[0]));
    }
    if f.digits != d.digits {
        s.push_str(&format!(" {}", f.digits));
    }
    if f.commas != d.commas {
        s.push_str(if f.commas { ";Commas" } else { ";No Commas" });
    }
    if f.neg != d.neg {
        s.push_str(match f.neg {
            NegStyle::Minus => ";Neg -",
            NegStyle::Paren => ";Neg ()",
            NegStyle::CrDr => ";Neg CR/DR",
        });
    }
    if (f.cur_on, f.cur_align) != (d.cur_on, d.cur_align) || f.cur_on && f.currency != 0 {
        match formula::CURRENCIES.get(f.currency as usize) {
            Some(c) if f.cur_on => s.push_str(&format!(";{}{}", c.1, if f.cur_align { " Left" } else { "" })),
            _ => s.push_str(";No Symbol"),
        }
    }
    if f.round {
        s.push_str(";Round");
    }
    s
}

/// Put `code` among the codes at the start of cell (r, c), in place of
/// the codes `is` finds in the cell (`None`: only remove those).
fn put_code(els: &mut Vec<El>, t: &Table, r: usize, c: usize, is: &dyn Fn(&Code) -> bool, code: Option<Code>) {
    let (a, b) = t.cell_range(els, r, c);
    for k in (a..b).rev() {
        if matches!(&els[k], El::Code(x) if is(x)) {
            els.remove(k);
        }
    }
    if let Some(code) = code {
        let mut at = a;
        while matches!(els.get(at), Some(El::Code(Code::Join { .. } | Code::CellFmt(_) | Code::TblName { .. } | Code::NumType { .. } | Code::CellOpt(_) | Code::TblX(_)))) {
            at += 1;
        }
        els.insert(at, El::Code(code));
    }
}

/// Set (`None`: take away) the number type of cell (r, c), of its column
/// or of the table whose `[Tbl Def]` is at `def`.  The code of a column
/// stands in its first cell, the table's in the first cell of the table.
pub fn set_num_type(els: &mut Vec<El>, def: usize, r: usize, c: usize, scope: NumScope, fmt: Option<CellNum>) {
    let Some(t) = tables::parse(els, def) else { return };
    let is = move |x: &Code| matches!(x, Code::NumType { scope: s, .. } if *s == scope);
    let code = fmt.map(|fmt| Code::NumType { scope, fmt });
    if scope == NumScope::Cell {
        if r < t.rows.len() && c < t.rows[r].len() {
            put_code(els, &t, r, c, &is, code);
        }
        return;
    }
    // from the last cell backwards: the cells before keep their place
    for rr in (0..t.rows.len()).rev() {
        for cc in (0..t.rows[rr].len()).rev() {
            if scope == NumScope::Table || cc == c {
                let first = if scope == NumScope::Table { (rr, cc) == (0, 0) } else { rr == 0 };
                put_code(els, &t, rr, cc, &is, code.clone().filter(|_| first));
            }
        }
    }
}

/// Before cells get another number type: the numbers in them are noted
/// (`[Value]` codes), so that the new type shows the same numbers.
pub fn keep_values(els: &mut Vec<El>, def: usize, cells: &[(usize, usize)]) {
    let Some(t) = tables::parse(els, def) else { return };
    let types = NumTypes::of(els, &t);
    let mut cells: Vec<(usize, usize)> = cells.iter().copied().filter(|&(r, c)| r < t.rows.len() && c < t.rows[r].len() && cell_formula(els, &t, r, c).is_none()).collect();
    // from the last cell backwards: the cells before keep their place
    cells.sort_by(|a, b| b.cmp(a));
    for (r, c) in cells {
        let (a, b) = t.cell_range(els, r, c);
        let text = chars_of(&els[a..b]);
        let x = match types.at(r, c).filter(|f| f.kind != NumKind::Text) {
            Some(nf) => typed_cell(&els[a..b], Some(&nf)).1.map(|v| v.0),
            None => number_of(&text),
        };
        let code = x.map(|x| Code::NumVal { val: formula::exact(x), shown: text.trim().to_string() });
        put_code(els, &t, r, c, &|x| matches!(x, Code::NumVal { .. }), None);
        if let Some(code) = code {
            let (a, b) = t.cell_range(els, r, c);
            let at = (a..b).rev().find(|&k| is_setting(&els[k])).map_or(a, |k| k + 1);
            els.insert(at, El::Code(code));
        }
    }
}

/// The further settings of cell (r, c).
pub fn cell_opt(els: &[El], t: &Table, r: usize, c: usize) -> CellOpt {
    let (a, b) = t.cell_range(els, r, c);
    els[a..b].iter().find_map(|e| if let El::Code(Code::CellOpt(o)) = e { Some(*o) } else { None }).unwrap_or_default()
}

/// Store the further settings of cell (r, c): a `[Cell Opt]` code, or
/// none when nothing is set.
pub fn set_cell_opt(els: &mut Vec<El>, t: &Table, r: usize, c: usize, o: CellOpt) {
    put_code(els, t, r, c, &|x| matches!(x, Code::CellOpt(_)), (o != CellOpt::default()).then_some(Code::CellOpt(o)));
}

/// Before rows `rows` or columns `cols` of a table are deleted: the
/// number types of columns and of the table that stand in those cells
/// move to a cell that stays.
pub fn keep_types(els: &mut Vec<El>, def: usize, rows: std::ops::Range<usize>, cols: std::ops::Range<usize>) {
    let Some(t) = tables::parse(els, def) else { return };
    let n = NumTypes::of(els, &t);
    let Some(r0) = (0..t.rows.len()).find(|r| !rows.contains(r)) else { return };
    let Some(c0) = (0..t.cols.len()).find(|c| !cols.contains(c)) else { return };
    let scoped = |x: &Code| matches!(x, Code::NumType { scope: NumScope::Column | NumScope::Table, .. });
    let any = (0..t.rows.len()).any(|r| (0..t.rows[r].len()).any(|c| (rows.contains(&r) || cols.contains(&c)) && els[t.cell_range(els, r, c).0..t.cell_range(els, r, c).1].iter().any(|e| matches!(e, El::Code(x) if scoped(x)))));
    if !any {
        return;
    }
    // write them all again, into the row and column that stay
    for rr in (0..t.rows.len()).rev() {
        for cc in (0..t.rows[rr].len()).rev() {
            let mut codes = vec![];
            if rr == r0 && !cols.contains(&cc) {
                if let Some(fmt) = n.cols.get(cc).copied().flatten() {
                    codes.push(Code::NumType { scope: NumScope::Column, fmt });
                }
                if let (true, Some(fmt)) = (cc == c0, n.table) {
                    codes.push(Code::NumType { scope: NumScope::Table, fmt });
                }
            }
            put_code(els, &t, rr, cc, &scoped, None);
            for code in codes {
                let (a, _) = t.cell_range(els, rr, cc);
                els.insert(a, El::Code(code));
            }
        }
    }
}

// ------------------------------------------------- typing in table cells

/// The `[Cell]` code of the cell the cursor is in.
fn cell_before(els: &[El], cursor: usize) -> Option<usize> {
    for k in (0..cursor.min(els.len())).rev() {
        match els[k] {
            El::Code(Code::Cell) => return Some(k),
            El::Code(Code::TblOff | Code::TblDef { .. } | Code::Row) => return None,
            _ => {}
        }
    }
    None
}

/// Is the cell that starts with the `[Cell]` code at `cell` locked?
fn locked(els: &[El], cell: usize) -> bool {
    els[cell + 1..].iter().take_while(|e| !matches!(e, El::Code(Code::Cell | Code::Row | Code::TblOff))).any(|e| matches!(e, El::Code(Code::CellOpt(o)) if o.lock))
}

/// What `before_key` saw: the document, its length, the cursor, the cell
/// the cursor was in, and the text of the document when that cell is
/// locked.
pub struct KeyGuard {
    doc: usize,
    len: usize,
    cursor: usize,
    cell: Option<usize>,
    locked: Option<Vec<El>>,
}

/// Before a key is handled on the editing screen (see `after_key`).
pub fn before_key(wp: &Wp) -> Option<KeyGuard> {
    if wp.has_screens() {
        return None;
    }
    let e = wp.ed_ref();
    let cell = cell_before(&e.doc.els, e.cursor);
    let locked = cell.filter(|&k| locked(&e.doc.els, k)).map(|_| e.doc.els.clone());
    Some(KeyGuard { doc: wp.cur, len: e.doc.els.len(), cursor: e.cursor, cell, locked })
}

/// After a key was handled on the editing screen: what was typed into a
/// locked cell is taken back; and when the cursor left a table cell, a
/// number typed there is shown in the cell's number type, and (with
/// formula recognition) a formula typed there becomes the cell's formula.
pub fn after_key(wp: &mut Wp, g: Option<KeyGuard>) {
    let Some(g) = g else { return };
    if wp.cur != g.doc {
        return;
    }
    if let Some(old) = g.locked {
        if wp.ed_ref().doc.els != old {
            let e = wp.ed();
            e.doc.els = old;
            e.cursor = g.cursor;
            e.relayout();
            wp.flash("This cell is locked");
            wp.after_edit();
        }
        return;
    }
    let Some(cell) = g.cell else { return };
    let e = wp.ed_ref();
    if wp.has_screens() || e.doc.els.len() != g.len || cell_before(&e.doc.els, e.cursor) == Some(cell) || !matches!(e.doc.els.get(cell), Some(El::Code(Code::Cell))) {
        return;
    }
    let recognize = wp.settings.formula_recognition;
    let Some(t) = tables::table_at(&e.doc.els, cell + 1) else { return };
    let Some((r, c)) = t.locate(cell + 1) else { return };
    let (a, b) = t.cell_range(&e.doc.els, r, c);
    let nf = NumTypes::of(&e.doc.els, &t).at(r, c);
    let has_formula = cell_formula(&e.doc.els, &t, r, c).is_some();
    // (quotation marks may have become typographic ones while typing)
    let text = chars_of(&e.doc.els[a..b]).replace(['\u{201c}', '\u{201d}', '\u{201e}'], "\"");
    let mut els;
    let cursor;
    if recognize && !has_formula && nf.is_none_or(|f| f.kind != NumKind::Text) && is_typed_formula(&e.doc.els, &t, &text) {
        els = e.doc.els.clone();
        let cell_els: Vec<El> = els[a..b].to_vec();
        let n = with_text(&cell_els, "").len();
        els.splice(a..b, with_text(&cell_els, ""));
        let at = moved_pos(&[(a, b, n)], e.cursor);
        let t2 = tables::parse(&els, t.def).unwrap_or(t);
        let f = text.trim();
        set_formula(&mut els, &t2, r, c, Some(f.strip_prefix('=').unwrap_or(f).trim().to_string()));
        cursor = calc_all_at(&mut els, if at > a { at + 1 } else { at });
    } else if !has_formula && typed_cell(&e.doc.els[a..b], nf.as_ref()).1.is_some() {
        els = e.doc.els.clone();
        cursor = calc_table_at(&mut els, t.def, e.cursor);
    } else {
        return;
    }
    if els != e.doc.els {
        let e = wp.ed();
        e.set_els(els);
        e.cursor = cursor.min(e.doc.els.len());
        e.settle();
        wp.after_edit();
    }
}

/// Formula recognition: is the text typed into a cell of table `t` a
/// formula?  Cells must be cells of this table, names must exist.
fn is_typed_formula(els: &[El], t: &Table, text: &str) -> bool {
    if !text.chars().any(|c| !c.is_ascii_digit() && !c.is_whitespace()) {
        return false;
    }
    let mut k = Calc::new(els);
    k.home = k.tabs.iter().position(|x| x.t.def == t.def);
    let (rows, cols) = (t.rows.len(), t.cols.len());
    formula::recognized(text, &|n| match parse_ref(n) {
        Some((r, c)) => r < rows && c < cols,
        None => k.resolve(n).is_some(),
    })
}

// ------------------------------------------------------------------ names

/// May a cell, block, row, column or table be called this?  A letter
/// first, then letters, digits and `_`; nothing that reads as a cell.
pub fn valid_name(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_alphabetic()) && s.chars().all(|c| c.is_alphanumeric() || c == '_') && parse_ref(s).is_none()
}

/// Give the cells that start at (r, c) a name (`cols` × `rows` as in
/// `Code::TblName`).  A name is there once per table, and a table has
/// one name.
pub(crate) fn set_name(els: &mut Vec<El>, def: usize, r: usize, c: usize, name: &str, cols: u16, rows: u16) {
    let Some(t) = tables::parse(els, def) else { return };
    let mut old: Vec<usize> = name_codes(els, &t)
        .into_iter()
        .map(|x| x.0)
        .filter(|&k| matches!(&els[k], El::Code(Code::TblName { name: n, cols: w, rows: h }) if n.eq_ignore_ascii_case(name) || (cols, rows) == (0, 0) && (*w, *h) == (0, 0)))
        .collect();
    old.reverse();
    for k in old {
        els.remove(k);
    }
    let Some(t) = tables::parse(els, def) else { return };
    if r < t.rows.len() && c < t.rows[r].len() {
        let at = t.cell_range(els, r, c).0;
        els.insert(at, El::Code(Code::TblName { name: name.to_string(), cols, rows }));
    }
}

/// A name of the document for the list of names: the `[Name]` code's
/// element index, the name, and what it stands for.
pub struct NameInfo {
    pub at: usize,
    pub name: String,
    pub what: String,
}

pub fn names(els: &[El]) -> Vec<NameInfo> {
    let mut v = vec![];
    for (k, t) in all_tables(els).iter().enumerate() {
        let table = format!("Table_{}", tables::col_letter(k));
        for (i, r, c) in name_codes(els, t) {
            let El::Code(Code::TblName { name, cols, rows }) = &els[i] else { continue };
            let q = name_rect(t, r, c, *cols, *rows);
            let cell = |r: usize, c: usize| format!("{}{}", tables::col_letter(c), r + 1);
            let what = match (cols, rows) {
                (0, 0) => table.clone(),
                (_, 0) => format!("{table}, column {}", tables::col_letter(c)),
                (0, _) => format!("{table}, row {}", r + 1),
                _ if (q[0], q[1]) == (q[2], q[3]) => format!("{table}, cell {}", cell(r, c)),
                _ => format!("{table}, block {}:{}", cell(q[0], q[1]), cell(q[2], q[3])),
            };
            v.push(NameInfo { at: i, name: name.clone(), what });
        }
    }
    v
}

// -------------------------------------------------------------- data fill

/// Data Fill: continue the first cells of every column of the block
/// (of the row, when the block is a single row) through the rest of it.
/// A formula is copied as Copy Formula does; for values see
/// `formula::series`.
fn fill(els: &mut Vec<El>, t: &Table, [r0, c0, r1, c1]: Rect) {
    let lines: Vec<Vec<(usize, usize)>> = if r0 == r1 { vec![(c0..=c1).map(|c| (r0, c)).collect()] } else { (c0..=c1).map(|c| (r0..=r1).map(|r| (r, c)).collect()).collect() };
    // (cell, its new formula or text)
    let mut edits: Vec<((usize, usize), Result<String, String>)> = vec![];
    for line in lines {
        let line: Vec<(usize, usize)> = line.into_iter().filter(|&(r, c)| r < t.rows.len() && c < t.rows[r].len()).collect();
        let content = |&(r, c): &(usize, usize)| {
            let (a, b) = t.cell_range(els, r, c);
            (cell_formula(els, t, r, c), chars_of(&els[a..b]).trim().to_string())
        };
        let seeds: Vec<(Option<String>, String)> = line.iter().map(content).take_while(|(f, s)| f.is_some() || !s.is_empty()).collect();
        let Some((last_f, _)) = seeds.last() else { continue };
        let rest = &line[seeds.len()..];
        match last_f {
            Some(f) => {
                let (fr, fc) = line[seeds.len() - 1];
                for &(r, c) in rest {
                    let nf = if matches!(f.as_str(), "+" | "=" | "*") { f.clone() } else { shift_formula(f, r as isize - fr as isize, c as isize - fc as isize) };
                    edits.push(((r, c), Ok(nf)));
                }
            }
            None => {
                let texts: Vec<String> = seeds.iter().map(|s| s.1.clone()).collect();
                edits.extend(rest.iter().copied().zip(formula::series(&texts, rest.len()).into_iter().map(Err)));
            }
        }
    }
    // from the far end backwards, so indices stay valid
    edits.sort_by(|a, b| t.rows[b.0.0][b.0.1].cmp(&t.rows[a.0.0][a.0.1]));
    for ((r, c), new) in edits {
        match new {
            Ok(f) => set_formula(els, t, r, c, Some(f)),
            Err(text) => {
                // the text goes where the old text was, between the cell's codes
                let (a, b) = t.cell_range(els, r, c);
                let is_text = |e: &El| matches!(e, El::Ch(_) | El::Code(Code::HRt | Code::Tab | Code::HardSpace | Code::HardHyphen | Code::Formula(_)));
                // (an empty cell: before the codes that end an attribute)
                let closing = |e: &El| matches!(e, El::Code(Code::AttrOff(_)));
                let lead = els[a..b].iter().position(is_text).or_else(|| els[a..b].iter().position(closing)).unwrap_or(b - a);
                let mut new: Vec<El> = els[a..a + lead].to_vec();
                new.extend(text.chars().map(El::Ch));
                new.extend(els[a + lead..b].iter().filter(|e| !is_text(e)).cloned());
                els.splice(a..b, new);
            }
        }
    }
}

// ------------------------------------------------------------------ menus

fn cur_table(wp: &Wp) -> Option<(Table, usize, usize)> {
    let e = wp.ed_ref();
    let t = tables::table_at(&e.doc.els, e.cursor)?;
    let (r, c) = t.locate(e.cursor)?;
    Some((t, r, c))
}

/// Apply a change to the table at the cursor, recalculate, keep the cell.
pub(crate) fn edit_table(wp: &mut Wp, f: impl FnOnce(&mut Vec<El>, &Table, usize, usize)) {
    let Some((t, r, c)) = cur_table(wp) else { return };
    let e = wp.ed();
    let mut els = e.doc.els.clone();
    f(&mut els, &t, r, c);
    calc_all(&mut els);
    e.set_els(els);
    if let Some(t) = tables::parse(&e.doc.els, t.def) {
        tables::goto_cell(e, &t, r, c);
    }
    wp.after_edit();
}

/// Recalculate the document, the cursor staying behind the same element.
pub(crate) fn recalc(wp: &mut Wp, columns: bool) {
    let e = wp.ed();
    let mut els = e.doc.els.clone();
    if columns {
        calc_columns(&mut els);
    }
    calc_all(&mut els);
    let cur = e.cursor;
    e.set_els(els);
    e.cursor = cur.min(e.doc.els.len());
    wp.after_edit();
}

/// `text` in lines of at most `width` characters, broken between words.
fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for w in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + w.chars().count() <= width => {
                l.push(' ');
                l.push_str(w);
            }
            _ => lines.push(w.to_string()),
        }
    }
    lines
}

/// A list to choose from, one entry per line: Enter chooses, typing a
/// letter goes to the next entry that starts with it.
struct Pick {
    title: String,
    hint: String,
    rows: Vec<(String, String)>,
    sel: usize,
    /// Chosen (entry, false) or — with `can_delete` — Del pressed (entry, true).
    on_pick: Option<Box<dyn FnOnce(&mut Wp, usize, bool) -> Next>>,
    can_delete: bool,
}

/// A list to choose from (Table Edit, Number Type): `on_pick` gets the
/// entry that was chosen.
pub fn pick_list(title: &str, hint: &str, rows: Vec<(String, String)>, on_pick: impl FnOnce(&mut Wp, usize) -> Next + 'static) -> Box<dyn Screen> {
    Box::new(Pick { title: title.into(), hint: hint.into(), rows, sel: 0, on_pick: Some(Box::new(move |wp, k, _| on_pick(wp, k))), can_delete: false })
}

impl Pick {
    fn done(&mut self, wp: &mut Wp, delete: bool) -> Outcome {
        let Some(cb) = self.on_pick.take().filter(|_| self.sel < self.rows.len()) else { return Outcome::Close };
        match cb(wp, self.sel, delete) {
            Some(n) => Outcome::Replace(n),
            None => Outcome::Close,
        }
    }
    /// (first line shown, lines shown, left column, top row, width)
    fn frame(&self, g: &Grid) -> (usize, usize, usize, usize, usize) {
        let boxed = crate::dlg::on();
        let w = if boxed { g.cols.saturating_sub(4).min(78) } else { g.cols };
        // (two lines below the list say in full what a line had no room for)
        let n = g.rows.saturating_sub(if boxed { 10 } else { 7 }).max(1);
        let (x, y) = if boxed { crate::dlg::place(g, w, n + 6) } else { (0, 0) };
        (self.sel.saturating_sub(n - 1), n, x, y, w)
    }
}

impl Screen for Pick {
    fn full_screen(&self) -> bool {
        !crate::dlg::on()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let last = self.rows.len().saturating_sub(1);
        match i {
            Input::Func(Func::Cancel | Func::Exit | Func::Esc) => return Outcome::Close,
            Input::Func(Func::Enter) => return self.done(wp, false),
            Input::Func(Func::Del) if self.can_delete => return self.done(wp, true),
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(last),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(10),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + 10).min(last),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = last,
            Input::Char(c) => {
                let c = c.to_ascii_uppercase();
                let n = self.rows.len();
                if let Some(k) = (1..=n).map(|d| (self.sel + d) % n).find(|&k| self.rows[k].0.to_uppercase().starts_with(c)) {
                    self.sel = k;
                }
            }
            _ => {}
        }
        Outcome::Keep
    }
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.rows.len().saturating_sub(1));
        if double { self.done(wp, false) } else { Outcome::Keep }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let boxed = crate::dlg::on();
        let (top, n, x, y, w) = self.frame(g);
        let (st, hi) = if boxed { (crate::dlg::BOX, crate::dlg::SEL) } else { (wp.theme.normal, wp.theme.block) };
        if boxed {
            crate::dlg::frame(g, x, y, w, n + 6, &self.title);
        } else {
            g.clear(st);
            g.text(0, 0, &self.title, wp.theme.bold);
        }
        let left = self.rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0).min(w / 2) + 2;
        let room = w.saturating_sub(4);
        let below = y + n + if boxed { 2 } else { 3 };
        for (k, row) in self.rows.iter().enumerate().skip(top).take(n) {
            let (line, s) = (y + 2 + k - top, if k == self.sel { hi } else { st });
            let full = format!(" {:left$}{}", row.0, row.1);
            let cut = full.chars().count() > room;
            let text: String = if cut { full.chars().take(room.saturating_sub(1)).chain(['…']).collect() } else { full };
            if cut && k == self.sel {
                // the chosen line in full, on the two lines below the list
                for (j, l) in wrap_words(&row.1, room.saturating_sub(1)).iter().take(2).enumerate() {
                    g.text(x + 3, below + j, l, st);
                }
            }
            g.fill_row(line, x + 2, x + w - 2, ' ', s);
            g.text(x + 2, line, &text, s);
            wp.hit(line, x + 2, x + w - 2, crate::ui::HitAction::Select(k));
            if k == self.sel {
                g.cursor = Some((x + 2, line));
            }
        }
        let hint: String = self.hint.chars().take(room).collect();
        g.text(x + 2, below + 2, &hint, st);
    }
}

/// Table Edit, 5 Math, Formula.  `add`: put this behind the formula the
/// cell has (a function or a name chosen from a list).
fn formula_prompt(wp: &Wp, add: Option<&str>) -> Box<dyn Screen> {
    let cur = cur_table(wp).and_then(|(t, r, c)| cell_formula(&wp.ed_ref().doc.els, &t, r, c)).unwrap_or_default();
    let p = Prompt::new("Formula:", &format!("{cur}{}", add.unwrap_or("")), |wp, s| {
        let s = s?;
        if !valid_formula(&s) {
            wp.flash("ERROR: Invalid formula");
            return None;
        }
        edit_table(wp, move |els, t, r, c| set_formula(els, t, r, c, Some(s)));
        None
    });
    // (F4 in the prompt: Point Mode)
    tables::tblops::formula_entry(if add.is_some() { p.keep_text() } else { p })
}

/// Table Edit, 5 Math, Functions: every function with its arguments.
fn function_list() -> Box<dyn Screen> {
    Box::new(Pick {
        title: "Functions".into(),
        hint: "Enter puts the function into the formula; a letter goes to its functions".into(),
        rows: formula::FUNCS.iter().map(|f| (format!("{}({})", f.0, f.3), f.4.to_string())).collect(),
        sel: 0,
        on_pick: Some(Box::new(|wp, k, _| Some(formula_prompt(wp, Some(&format!("{}(", formula::FUNCS[k].0)))))),
        can_delete: false,
    })
}

/// Table Edit, 5 Math, Names, List: every name of the document.
pub(crate) fn name_list(wp: &mut Wp) -> Next {
    let list = names(&wp.ed_ref().doc.els);
    if list.is_empty() {
        wp.flash("No names in this document");
        return None;
    }
    let rows = list.iter().map(|n| (n.name.clone(), n.what.clone())).collect();
    Some(Box::new(Pick {
        title: "Names".into(),
        hint: "Enter puts the name into the formula of this cell; Del removes the name".into(),
        rows,
        sel: 0,
        on_pick: Some(Box::new(move |wp, k, delete| {
            if !delete {
                return Some(formula_prompt(wp, Some(&list[k].name)));
            }
            let at = list[k].at;
            edit_table(wp, move |els, _, _, _| {
                if matches!(els.get(at), Some(El::Code(Code::TblName { .. }))) {
                    els.remove(at);
                }
            });
            name_list(wp)
        })),
        can_delete: true,
    }))
}

/// Table Edit, 5 Math, Names.  `block`: where Block was switched on.
fn names_menu(block: Option<(usize, usize)>) -> Box<dyn Screen> {
    MenuLine::new(&["~Cell", "C~olumn", "~Row", "~Table", "~Block", "~List"], move |wp, k| {
        if k == 5 {
            return name_list(wp);
        }
        if k == 4 && block.is_none() {
            wp.flash(if crate::dlg::on() { "Block the cells first (Alt-F4), then Names, B Block" } else { "Block the cells first (Alt-F4), then 5 Math, 8 Names, 5 Block" });
            return None;
        }
        Some(Prompt::new("Name:", "", move |wp, s| {
            let name = s?.trim().to_string();
            if !valid_name(&name) {
                wp.flash("ERROR: Name: a letter, then letters, digits or _; not a cell like B2");
                return None;
            }
            edit_table(wp, move |els, t, r, c| {
                let (r, c, cols, rows) = match (k, block) {
                    (0, _) => (r, c, 1, 1),
                    (1, _) => (0, c, 1, 0),
                    (2, _) => (r, 0, 0, 1),
                    (4, Some(b)) => (r.min(b.0), c.min(b.1), c.abs_diff(b.1) + 1, r.abs_diff(b.0) + 1),
                    _ => (0, 0, 0, 0),
                };
                set_name(els, t.def, r, c, &name, cols as u16, rows as u16);
            });
            None
        }) as Box<dyn Screen>)
    })
    .prefix("Names: ")
    .title62("Names")
    .keys62("1234BL")
}

/// Table Edit, 5 Math.  `block`: the cell where Block was switched on
/// (for Names, Block and Fill).
pub fn table_math_menu(block: Option<(usize, usize)>) -> Box<dyn Screen> {
    MenuLine::new(&["~Calculate", "~Formula", "Co~py Formula", crate::dlg::by_ui("~+", "+"), crate::dlg::by_ui("~=", "="), crate::dlg::by_ui("~*", "*"), "F~unctions", "~Names", "F~ill"], move |wp, k| table_math_pick(wp, k, block)).prefix("Math: ")
}

/// Choice `k` of Table Edit, 5 Math (0 Calculate … 8 Fill).  The 6.x
/// interface has them in other places of Table Edit.
pub fn table_math_pick(wp: &mut Wp, k: usize, block: Option<(usize, usize)>) -> Next {
    match k {
        0 => {
            edit_table(wp, |_, _, _, _| {});
            None
        }
        1 => Some(formula_prompt(wp, None)),
        2 => {
            let src = cur_table(wp).and_then(|(t, r, c)| cell_formula(&wp.ed_ref().doc.els, &t, r, c).map(|f| (f, r, c)));
            let Some((f, r0, c0)) = src else {
                wp.flash("ERROR: No formula in this cell");
                return None;
            };
            Some(MenuLine::new(&["~Cell", "~Down", "~Right"], move |_wp, k| {
                if k == 0 {
                    return Some(Prompt::new("Destination cell:", "", move |wp, s| {
                        let (r, c) = parse_ref(&s?)?;
                        let nf = shift_formula(&f, r as isize - r0 as isize, c as isize - c0 as isize);
                        edit_table(wp, move |els, t, _, _| {
                            if r < t.rows.len() && c < t.rows[r].len() {
                                set_formula(els, t, r, c, Some(nf));
                            }
                        });
                        None
                    }) as Box<dyn Screen>);
                }
                Some(Prompt::new("Number of times to copy formula:", "1", move |wp, s| {
                    let n: usize = s?.trim().parse().ok()?;
                    edit_table(wp, move |els, t, _, _| {
                        // from the far end backwards, so indices stay valid
                        for i in (1..=n).rev() {
                            let (r, c) = if k == 1 { (r0 + i, c0) } else { (r0, c0 + i) };
                            if r < t.rows.len() && c < t.rows[r].len() {
                                let (dr, dc) = (r as isize - r0 as isize, c as isize - c0 as isize);
                                let nf = if matches!(f.as_str(), "+" | "=" | "*") { f.clone() } else { shift_formula(&f, dr, dc) };
                                set_formula(els, t, r, c, Some(nf));
                            }
                        }
                    });
                    None
                }) as Box<dyn Screen>)
            }).prefix("Copy Formula To: ") as Box<dyn Screen>)
        }
        3..=5 => {
            let f = ["+", "=", "*"][k - 3].to_string();
            edit_table(wp, move |els, t, r, c| set_formula(els, t, r, c, Some(f)));
            None
        }
        6 => Some(function_list()),
        7 => Some(names_menu(block)),
        _ => {
            let Some(b) = block else {
                wp.flash(if crate::dlg::on() { "Block the cells first (Alt-F4), then AutoFill" } else { "Block the cells first (Alt-F4), then 5 Math, 9 Fill" });
                return None;
            };
            edit_table(wp, move |els, t, r, c| fill(els, t, [r.min(b.0), c.min(b.1), r.max(b.0), c.max(b.1)]));
            None
        }
    }
}

// ---------------------------------------------------------- floating cell

/// The `[Flt Cell Begin]` of the floating cell the cursor is in.
pub(crate) fn float_at(els: &[El], cursor: usize) -> Option<usize> {
    let i = els[..cursor.min(els.len())].iter().rposition(|e| matches!(e, El::Code(Code::FltCell(_) | Code::FltCellEnd)))?;
    (matches!(els[i], El::Code(Code::FltCell(_))) && float_end(els, i).is_some_and(|j| j >= cursor)).then_some(i)
}

/// Alt-F7, 3 Math, Floating Cell: a formula in the text, shown as its
/// result (new at the cursor, or the one the cursor is in).
pub(crate) fn floating_cell(wp: &Wp) -> Box<dyn Screen> {
    let e = wp.ed_ref();
    let old = float_at(&e.doc.els, e.cursor);
    let cur = match old.map(|i| &e.doc.els[i]) {
        Some(El::Code(Code::FltCell(f))) => f.clone(),
        _ => String::new(),
    };
    Prompt::new("Floating cell formula:", &cur, move |wp, s| {
        let s = s?;
        if s.trim().is_empty() || formula::parse(&s).is_none() {
            wp.flash("ERROR: Invalid formula");
            return None;
        }
        let code = El::Code(Code::FltCell(formula::normalize(&s)));
        let e = wp.ed();
        let mut els = e.doc.els.clone();
        let at = match old {
            Some(i) => {
                els[i] = code;
                i
            }
            None => {
                let at = e.cursor.min(els.len());
                els.splice(at..at, [code, El::Code(Code::FltCellEnd)]);
                at
            }
        };
        calc_all(&mut els);
        e.set_els(els);
        // behind the floating cell
        e.cursor = float_end(&e.doc.els, at).map_or(at, |j| j + 1);
        wp.after_edit();
        None
    })
    .keep_text()
}

// ============================================================ math columns

/// Is `pos` inside a [Math On] … [Math Off] area?
pub fn in_math_area(els: &[El], pos: usize) -> bool {
    els[..pos.min(els.len())].iter().rev().find_map(|e| match e {
        El::Code(Code::Math(on)) => Some(*on),
        _ => None,
    }) == Some(true)
}

/// Typing `+ = * t T N !` right after a tab in a math area inserts the
/// math operator.  Returns true if it did.
pub fn type_operator(e: &mut Editor, c: char) -> bool {
    if !"+=*tTN!".contains(c) || e.block_anchor.is_some() || e.cursor == 0 {
        return false;
    }
    if !matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::Tab))) || !in_math_area(&e.doc.els, e.cursor) {
        return false;
    }
    e.insert_code(Code::MathOp(c));
    true
}

fn math_def_at(els: &[El], pos: usize) -> Vec<MathCol> {
    els[..pos.min(els.len())]
        .iter()
        .rev()
        .find_map(|e| match e {
            El::Code(Code::MathDef(d)) => Some(d.clone()),
            _ => None,
        })
        .unwrap_or_else(MathCol::defaults)
}

#[derive(Default, Clone, Copy)]
struct Acc {
    sub: f64,
    tot: f64,
    grand: f64,
}

/// Calculate every math area: results go before their `+ = * !` operator.
pub fn calc_columns(els: &mut Vec<El>) {
    // collect lines inside math areas
    let mut def = MathCol::defaults();
    let mut on = false;
    let mut edits: Vec<(usize, usize, String)> = vec![]; // (from, to) chars replaced by text
    let mut acc: Vec<Acc> = vec![Acc::default(); 24];
    let mut i = 0;
    let n = els.len();
    while i < n {
        match &els[i] {
            El::Code(Code::MathDef(d)) => {
                def = d.clone();
                i += 1;
                continue;
            }
            El::Code(Code::Math(o)) => {
                on = *o;
                if on {
                    acc = vec![Acc::default(); 24];
                }
                i += 1;
                continue;
            }
            _ => {}
        }
        if !on {
            i += 1;
            continue;
        }
        // one line: i .. next HRt / Math code
        let mut j = i;
        while j < n && !matches!(els[j], El::Code(Code::HRt | Code::HPg | Code::Math(_) | Code::MathDef(_))) {
            j += 1;
        }
        // segments after each tab
        let tabs: Vec<usize> = (i..j).filter(|&k| matches!(els[k], El::Code(Code::Tab))).collect();
        let mut line_vals: HashMap<usize, f64> = HashMap::new();
        let segs: Vec<(usize, usize, usize)> = tabs
            .iter()
            .enumerate()
            .map(|(k, &t)| (k, t + 1, tabs.get(k + 1).copied().unwrap_or(j)))
            .filter(|(k, _, _)| *k < 24)
            .collect();
        let kind_of = |k: usize| def.get(k).map(|d| d.kind).unwrap_or(2);
        let add_num = |acc: &mut Vec<Acc>, k: usize, v: f64, level: u8| {
            for kk in [k, k + 1] {
                if kk == k || kind_of(kk) == 3 {
                    if let Some(a) = acc.get_mut(kk) {
                        match level {
                            0 => a.sub += v,
                            1 => a.tot += v,
                            _ => a.grand += v,
                        }
                    }
                }
            }
        };
        for calc_pass in [false, true] {
            for &(k, s, e) in &segs {
                let kind = kind_of(k);
                if kind == 1 || (kind == 0) != calc_pass {
                    continue;
                }
                let op = (s..e).find_map(|x| match els[x] {
                    El::Code(Code::MathOp(c)) => Some((x, c)),
                    _ => None,
                });
                let num = number_of(&chars_of(&els[s..e]));
                let d = def.get(k).cloned().unwrap_or(MathCol { kind: 2, paren: false, digits: 2, formula: String::new() });
                let result = match op {
                    None => {
                        if let Some(v) = num {
                            line_vals.insert(k, v);
                            add_num(&mut acc, k, v, 0);
                        }
                        None
                    }
                    Some((_, 'N')) => {
                        let v = -num.unwrap_or(0.0);
                        line_vals.insert(k, v);
                        add_num(&mut acc, k, v, 0);
                        None
                    }
                    Some((_, 't')) => {
                        let v = num.unwrap_or(0.0);
                        line_vals.insert(k, v);
                        add_num(&mut acc, k, v, 1);
                        None
                    }
                    Some((_, 'T')) => {
                        let v = num.unwrap_or(0.0);
                        line_vals.insert(k, v);
                        add_num(&mut acc, k, v, 2);
                        None
                    }
                    Some((x, '+')) => {
                        let v = acc[k].sub;
                        acc[k].sub = 0.0;
                        add_num(&mut acc, k, v, 1);
                        Some((x, v))
                    }
                    Some((x, '=')) => {
                        let v = acc[k].tot;
                        acc[k].tot = 0.0;
                        add_num(&mut acc, k, v, 2);
                        Some((x, v))
                    }
                    Some((x, '*')) => {
                        let v = acc[k].grand;
                        acc[k].grand = 0.0;
                        Some((x, v))
                    }
                    Some((x, '!')) => {
                        let f = d.formula.trim().to_ascii_uppercase();
                        let cols = |want: u8| -> Vec<f64> { line_vals.iter().filter(|(kk, _)| kind_of(**kk) == want).map(|(_, v)| *v).collect() };
                        let avg = |v: Vec<f64>| if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 };
                        let v = match f.as_str() {
                            "+" => Some(cols(2).iter().sum()),
                            "=" => Some(cols(3).iter().sum()),
                            "+/" => Some(avg(cols(2))),
                            "=/" => Some(avg(cols(3))),
                            f => eval_lr(f, &|name| {
                                let c = name.chars().next()?;
                                (name.len() == 1).then(|| line_vals.get(&((c as u8 - b'A') as usize)).copied().unwrap_or(0.0))
                            }),
                        };
                        let v = v.unwrap_or(0.0);
                        line_vals.insert(k, v);
                        add_num(&mut acc, k, v, 0);
                        Some((x, v))
                    }
                    _ => None,
                };
                if let Some((x, v)) = result {
                    edits.push((s, x, fmt_num(v, d.digits, d.paren)));
                }
            }
        }
        i = j + 1;
    }
    edits.sort_by(|a, b| b.0.cmp(&a.0));
    for (s, x, text) in edits {
        let mut keep: Vec<El> = els[s..x].iter().filter(|e| !e.is_char()).cloned().collect();
        let mut v: Vec<El> = text.chars().map(El::Ch).collect();
        v.append(&mut keep);
        els.splice(s..x, v);
    }
}

/// Alt-F7, 3 Math.
pub fn math_columns_menu() -> Box<dyn Screen> {
    MenuLine::new(&["~On", "O~ff", "~Define", "~Calculate", "Floating Ce~ll"], |wp, k| match k {
        0 | 1 => {
            wp.ed().insert_code(Code::Math(k == 0));
            wp.after_edit();
            None
        }
        2 => {
            let e = wp.ed_ref();
            let cols = math_def_at(&e.doc.els, e.cursor);
            Some(Box::new(MathDefScreen { cols: Rc::new(RefCell::new(cols)), row: 0, col: 0 }) as Box<dyn Screen>)
        }
        // (math columns, and every table and floating cell)
        3 => {
            recalc(wp, true);
            None
        }
        _ => Some(floating_cell(wp)),
    })
    .prefix("Math: ")
}

/// The Math Definition screen.
struct MathDefScreen {
    cols: Rc<RefCell<Vec<MathCol>>>,
    /// 0 type, 1 negative numbers, 2 digits
    row: usize,
    col: usize,
}

impl Screen for MathDefScreen {
    fn full_screen(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Func(Func::Exit) => {
                let cols = self.cols.borrow().clone();
                let e = wp.ed();
                if e.cursor > 0 && matches!(e.doc.els.get(e.cursor - 1), Some(El::Code(Code::MathDef(_)))) {
                    let k = e.cursor - 1;
                    let mut els = e.doc.els.clone();
                    els[k] = El::Code(Code::MathDef(cols));
                    e.set_els(els);
                } else {
                    e.insert_code(Code::MathDef(cols));
                }
                wp.after_edit();
                return Outcome::CloseAll;
            }
            Input::Func(Func::Cancel) => return Outcome::Close,
            Input::Func(Func::Left) => self.col = self.col.saturating_sub(1),
            Input::Func(Func::Right) | Input::Func(Func::Tab) => self.col = (self.col + 1).min(23),
            Input::Func(Func::Up) => self.row = self.row.saturating_sub(1),
            Input::Func(Func::Down) | Input::Func(Func::Enter) => self.row = (self.row + 1).min(2),
            Input::Func(Func::Home) => self.col = 0,
            Input::Func(Func::End) => self.col = 23,
            Input::Char(c) => {
                let mut cols = self.cols.borrow_mut();
                let col = self.col;
                match (self.row, *c) {
                    (0, '0') => {
                        let calc = cols.iter().filter(|x| x.kind == 0).count();
                        if cols[col].kind != 0 && calc >= 4 {
                            wp.flash("ERROR: Only 4 calculation columns");
                            return Outcome::Keep;
                        }
                        cols[col].kind = 0;
                        let cur = cols[col].formula.clone();
                        let shared = self.cols.clone();
                        let label = format!("Formula for column {}:", (b'A' + col as u8) as char);
                        return Outcome::Push(
                            Prompt::new(&label, &cur, move |wp, s| {
                                if let Some(s) = s {
                                    let ok = matches!(s.trim(), "+" | "=" | "+/" | "=/") || eval_lr(&s, &|_| Some(1.0)).is_some();
                                    if ok {
                                        shared.borrow_mut()[col].formula = s.trim().to_ascii_uppercase();
                                    } else {
                                        wp.flash("ERROR: Invalid formula");
                                    }
                                }
                                None
                            })
                            .keep_text(),
                        );
                    }
                    (0, d @ '1'..='3') => {
                        cols[col].kind = d as u8 - b'0';
                        cols[col].formula.clear();
                        self.col = (col + 1).min(23);
                    }
                    (1, '(') => {
                        cols[col].paren = true;
                        self.col = (col + 1).min(23);
                    }
                    (1, '-') => {
                        cols[col].paren = false;
                        self.col = (col + 1).min(23);
                    }
                    (2, d @ '0'..='4') => {
                        cols[col].digits = d as u8 - b'0';
                        self.col = (col + 1).min(23);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        g.clear(st);
        g.text(0, 0, "Math Definition           Use arrow keys to position cursor", wp.strong());
        let x0 = 26;
        let cols = self.cols.borrow();
        let letters: String = (0..24).map(|k| format!("{} ", (b'A' + k as u8) as char)).collect();
        g.text(0, 2, "Columns", st);
        g.text(x0, 2, letters.trim_end(), if crate::dlg::on() { wp.theme.bold } else { st });
        g.text(0, 4, "Type", st);
        g.text(0, 6, "Negative Numbers", st);
        g.text(0, 8, "Number of Digits to", st);
        g.text(0, 9, "  the Right (0-4)", st);
        for (k, c) in cols.iter().enumerate().take(24) {
            let x = x0 + 2 * k;
            g.text(x, 4, &c.kind.to_string(), wp.strong());
            g.text(x, 6, if c.paren { "(" } else { "-" }, wp.strong());
            g.text(x, 8, &c.digits.to_string(), wp.strong());
        }
        g.text(0, 11, "Calculation   1", st);
        g.text(0, 12, "  Formulas    2", st);
        g.text(14, 13, "3", st);
        g.text(14, 14, "4", st);
        for (n, (k, c)) in cols.iter().enumerate().filter(|(_, c)| c.kind == 0).take(4).enumerate() {
            g.text(19, 11 + n, &format!("{}  {}", (b'A' + k as u8) as char, c.formula), st);
        }
        let r0 = g.rows.saturating_sub(9).max(16);
        g.text(0, r0, "Type of Column:", st);
        g.text(0, r0 + 1, "      0 = Calculation    1 = Text     2 = Numeric    3 = Total", st);
        g.text(0, r0 + 3, "Negative Numbers", st);
        g.text(0, r0 + 4, "      ( = Parentheses (50.00)         - = Minus Sign  -50.00", st);
        // (what is typed above, bold as the values are)
        for (c, r, key) in [(6, 1, "0"), (25, 1, "1"), (38, 1, "2"), (53, 1, "3"), (6, 4, "("), (38, 4, "-")] {
            g.text(c, r0 + r, key, wp.strong());
        }
        g.text(0, g.rows - 1, "Press Exit when done", st);
        let row = [4, 6, 8][self.row];
        g.cursor = Some((x0 + 2 * self.col, row));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(vals: &[&[&str]]) -> Vec<El> {
        let rows = vals.len();
        let cols = vals[0].len();
        let mut v = vec![El::Code(Code::TblDef { cols: vec![1200; cols] })];
        for r in 0..rows {
            v.push(El::Code(Code::Row));
            for c in 0..cols {
                v.push(El::Code(Code::Cell));
                let s = vals[r][c];
                if let Some(f) = s.strip_prefix('=').filter(|f| !f.is_empty()) {
                    v.push(El::Code(Code::Formula(f.into())));
                } else if s == "=" {
                    v.push(El::Code(Code::Formula("=".into())));
                } else {
                    v.extend(s.chars().map(El::Ch));
                }
            }
        }
        v.push(El::Code(Code::TblOff));
        v
    }

    fn cell(els: &[El], r: usize, c: usize) -> String {
        let t = tables::parse(els, 0).unwrap();
        let (a, b) = t.cell_range(els, r, c);
        chars_of(&els[a..b])
    }

    #[test]
    fn formulas_left_to_right() {
        assert_eq!(eval_lr("1+2*2", &|_| None), Some(6.0));
        assert_eq!(eval_lr("1+(2*2)", &|_| None), Some(5.0));
        assert_eq!(eval_lr("-3+1", &|_| None), Some(-2.0));
        assert_eq!(eval_lr("4/0", &|_| None), None);
        assert_eq!(shift_formula("A1+B1*2", 1, 0), "A2+B2*2");
        assert_eq!(shift_formula("A1+B1", 0, 2), "C1+D1");
        assert_eq!(fmt_num(-50.0, 2, true), "(50.00)");
    }

    #[test]
    fn table_sum() {
        let mut els = table(&[&["Miete", "500"], &["Strom", "45,50"], &["Summe", "=+"], &["Zins", "=B2*2"], &["Zwei", "=A1+B1"]]);
        calc_table(&mut els, 0);
        assert_eq!(cell(&els, 2, 1), "545.50");
        assert_eq!(cell(&els, 3, 1), "91.00");
        assert_eq!(cell(&els, 4, 1), "500.00");
        // recalculation after a change replaces the old value
        let t = tables::parse(&els, 0).unwrap();
        let (a, b) = t.cell_range(&els, 0, 1);
        els.splice(a..b, "600".chars().map(El::Ch));
        calc_table(&mut els, 0);
        assert_eq!(cell(&els, 2, 1), "645.50");
        // totals
        let mut els = table(&[&["1"], &["2"], &["=+"], &["10"], &["=+"], &["="], &["=*"]]);
        calc_table(&mut els, 0);
        assert_eq!(cell(&els, 2, 0), "3.00");
        assert_eq!(cell(&els, 4, 0), "10.00");
        assert_eq!(cell(&els, 5, 0), "13.00");
        assert_eq!(cell(&els, 6, 0), "13.00");
    }

    #[test]
    fn math_columns() {
        // A numeric, B calculation (A*2)
        let mut def = MathCol::defaults();
        def[1] = MathCol { kind: 0, paren: true, digits: 1, formula: "A*2".into() };
        let mut els = vec![El::Code(Code::MathDef(def)), El::Code(Code::Math(true))];
        for (a, op) in [("10", true), ("-4", true)] {
            els.push(El::Ch('x'));
            els.push(El::Code(Code::Tab));
            els.extend(a.chars().map(El::Ch));
            if op {
                els.push(El::Code(Code::Tab));
                els.push(El::Code(Code::MathOp('!')));
            }
            els.push(El::Code(Code::HRt));
        }
        els.push(El::Code(Code::Tab));
        els.push(El::Code(Code::MathOp('+')));
        els.push(El::Code(Code::HRt));
        els.push(El::Code(Code::Math(false)));
        calc_columns(&mut els);
        let mut d = Document::new();
        d.els = els.clone();
        let t = d.plain_text(0, d.len());
        assert_eq!(t, "x\t10\t20.0\nx\t-4\t(8.0)\n\t6.00\n");
        // recalculating is stable
        calc_columns(&mut els);
        d.els = els;
        assert_eq!(d.plain_text(0, d.len()), t);
    }

    #[test]
    fn table_negative_results() {
        // Table Options, 2 Display Negative Results
        let mut els = table(&[&["5", "8", "=A1-B1"], &["1", "=C1*2", "=B2+A2"]]);
        calc_table(&mut els, 0);
        assert_eq!((cell(&els, 0, 2), cell(&els, 1, 1), cell(&els, 1, 2)), ("-3.00".into(), "-6.00".into(), "-5.00".into()));
        els.insert(1, El::Code(Code::TblOpt(TblOpt { neg_paren: true, ..Default::default() })));
        calc_table(&mut els, 0);
        assert_eq!((cell(&els, 0, 2), cell(&els, 1, 1), cell(&els, 1, 2)), ("(3.00)".into(), "(6.00)".into(), "(5.00)".into()));
        // positive results stay as they are
        let mut els = table(&[&["5", "8", "=A1+B1"]]);
        els.insert(1, El::Code(Code::TblOpt(TblOpt { neg_paren: true, ..Default::default() })));
        calc_table(&mut els, 0);
        assert_eq!(cell(&els, 0, 2), "13.00");
    }

    // ---- spreadsheet functions, names, other tables, fill, floating cells

    fn calc_one(vals: &[&[&str]]) -> Vec<El> {
        let mut els = table(vals);
        calc_all(&mut els);
        els
    }

    /// Put a `[Name]` code into cell (r, c) of the table at `def`.
    fn name(els: &mut Vec<El>, def: usize, r: usize, c: usize, n: &str, cols: u16, rows: u16) {
        set_name(els, def, r, c, n, cols, rows);
    }

    #[test]
    fn functions_in_cells() {
        let els = calc_one(&[&["10", "20", "=SUM(A1:B1)"], &["=A1+B1", "=IF(C1>25,\"big\",\"small\")", "=AVE(A1:C1)"], &["=PMT(10%,1000,12,0)", "=LEFT(\"New York\",3)", "=NOSUCH"]]);
        // what 5.1 has keeps two decimals; the functions show their result as it is
        assert_eq!((cell(&els, 0, 2), cell(&els, 1, 0), cell(&els, 1, 1), cell(&els, 1, 2)), ("30".into(), "30.00".into(), "big".into(), "20".into()));
        assert_eq!((cell(&els, 2, 0), cell(&els, 2, 1), cell(&els, 2, 2)), ("146.7633151".into(), "New".into(), "??".into()));
        // calculating again changes nothing
        let mut again = els.clone();
        calc_all(&mut again);
        assert_eq!(again, els);
        // a text result gives way to a number and back
        let mut els = table(&[&["30", "=IF(A1>25,\"big\",A1*2)"]]);
        calc_all(&mut els);
        assert_eq!(cell(&els, 0, 1), "big");
        els[3] = El::Ch('1');
        calc_all(&mut els);
        assert_eq!((cell(&els, 0, 0), cell(&els, 0, 1)), ("10".into(), "20".into()));
        // negative results in parentheses
        let mut els = table(&[&["5", "=SUM(A1,-8)", "=MIN(A1:B1)-0.5"]]);
        els.insert(1, El::Code(Code::TblOpt(TblOpt { neg_paren: true, ..Default::default() })));
        calc_all(&mut els);
        assert_eq!((cell(&els, 0, 1), cell(&els, 0, 2)), ("(3)".into(), "(3.5)".into()));
        // subtotals count the results of functions above them
        let els = calc_one(&[&["=SUM(1,2)"], &["4"], &["=+"], &["=ROW()"]]);
        assert_eq!((cell(&els, 2, 0), cell(&els, 3, 0)), ("7.00".into(), "4".into()));
        // the old checks of the formula prompt
        assert!(valid_formula("a1+b1") && valid_formula("+") && valid_formula("sum(a1:c9)") && valid_formula(""));
        assert!(!valid_formula("a1+") && !valid_formula("sum(a1:c9") && !valid_formula("total(a1)"));
    }

    #[test]
    fn cells_in_the_order_they_need_each_other() {
        // a formula above the cells it needs, three deep
        let els = calc_one(&[&["=B1+1", "=C1*2", "=A2+A3"], &["2", "", ""], &["3", "", ""]]);
        assert_eq!((cell(&els, 0, 0), cell(&els, 0, 1), cell(&els, 0, 2)), ("11.00".into(), "10.00".into(), "5.00".into()));
        // a long chain, every cell needing the one below it
        let mut rows: Vec<Vec<String>> = (1..400).map(|r| vec![format!("=A{}+1", r + 1)]).collect();
        rows.push(vec!["1".into()]);
        let rows: Vec<Vec<&str>> = rows.iter().map(|r| r.iter().map(|s| s.as_str()).collect()).collect();
        let rows: Vec<&[&str]> = rows.iter().map(|r| r.as_slice()).collect();
        let els = calc_one(&rows);
        assert_eq!((cell(&els, 0, 0), cell(&els, 200, 0), cell(&els, 398, 0)), ("400.00".into(), "200.00".into(), "2.00".into()));
        // cells that need each other: an error, not an endless loop
        let els = calc_one(&[&["=B1", "=C1+1", "=A1*2"], &["=A2", "=SUM(A1:C1)", "=7"], &["5", "=A3*2", "=C2+B3"]]);
        for (r, c) in [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1)] {
            assert_eq!(cell(&els, r, c), "??", "{r},{c}");
        }
        // (the cells beside the circle are calculated)
        assert_eq!((cell(&els, 1, 2), cell(&els, 2, 1), cell(&els, 2, 2)), ("7.00".into(), "10.00".into(), "17.00".into()));
        // a circle longer than the chain that is followed in one go
        let mut rows: Vec<Vec<String>> = (1..150).map(|r| vec![format!("=A{}+1", r + 1), "=A1".into()]).collect();
        rows.push(vec!["=A1".into(), "3".into()]);
        let rows: Vec<Vec<&str>> = rows.iter().map(|r| r.iter().map(|s| s.as_str()).collect()).collect();
        let rows: Vec<&[&str]> = rows.iter().map(|r| r.as_slice()).collect();
        let els = calc_one(&rows);
        assert_eq!((cell(&els, 0, 0), cell(&els, 77, 0), cell(&els, 149, 0), cell(&els, 5, 1)), ("??".into(), "??".into(), "??".into(), "??".into()));
    }

    #[test]
    fn named_cells() {
        let mut els = table(&[&["Hours", "Rate", "Pay"], &["40", "12,50", "=Hours.Week1*Wage"], &["35", "", "=SUM(Hours)"], &["", "", "=SUM(Both)+Budget.B2"]]);
        name(&mut els, 0, 1, 1, "Wage", 1, 1);
        name(&mut els, 0, 0, 0, "Hours", 1, 0);
        name(&mut els, 0, 1, 0, "Week1", 0, 1);
        name(&mut els, 0, 1, 0, "Both", 1, 2);
        name(&mut els, 0, 0, 0, "Budget", 0, 0);
        calc_all(&mut els);
        // a cell, a column crossed with a row, a column, a block, the table
        assert_eq!((cell(&els, 1, 2), cell(&els, 2, 2), cell(&els, 3, 2)), ("500.00".into(), "75".into(), "87.5".into()));
        let c: String = els.iter().filter_map(|e| if let El::Code(c) = e { Some(crate::reveal::code_text(c)) } else { None }).collect();
        for want in ["[Name:Wage]", "[Name:Hours;Column]", "[Name:Week1;Row]", "[Name:Both;Block 1x2]", "[Name:Budget;Table]"] {
            assert!(c.contains(want), "{want} in {c}");
        }
        let list: Vec<String> = names(&els).iter().map(|n| format!("{}={}", n.name, n.what)).collect();
        assert_eq!(list, ["Budget=Table_A", "Hours=Table_A, column A", "Both=Table_A, block A2:A3", "Week1=Table_A, row 2", "Wage=Table_A, cell B2"]);
        // a name is there once, and a table has one name
        name(&mut els, 0, 2, 1, "wage", 1, 1);
        name(&mut els, 0, 0, 0, "Plan", 0, 0);
        assert_eq!(names(&els).len(), 5);
        calc_all(&mut els);
        assert_eq!((cell(&els, 1, 2), cell(&els, 3, 2)), ("0.00".into(), "??".into()));
        assert!(valid_name("Wage") && valid_name("Q_1") && valid_name("Summe2024x"));
        assert!(!valid_name("B2") && !valid_name("2nd") && !valid_name("a b") && !valid_name("") && !valid_name("a.b"));
        // the codes survive our file format
        let mut d = Document::new();
        d.els = els;
        assert_eq!(crate::stream::read(&crate::stream::write(&d)).unwrap().els, d.els);
    }

    /// Two tables with a line of text and a floating cell between them.
    fn two_tables() -> Vec<El> {
        let mut els = table(&[&["10", "20"], &["=A1+B1", "=TABLE_B.A1*2"]]);
        els.extend("Total: ".chars().map(El::Ch));
        els.push(El::Code(Code::FltCell("SUM(TABLE_A.A1:B1)+TABLE_B.B1".into())));
        els.push(El::Code(Code::FltCellEnd));
        els.push(El::Code(Code::HRt));
        els.extend(table(&[&["=Table_A.A2+1", "=SUM(Table_A)", "=First.B1&1"]]));
        els
    }

    fn floats(els: &[El]) -> Vec<String> {
        (0..els.len()).filter(|&i| matches!(els[i], El::Code(Code::FltCell(_)))).map(|i| chars_of(&els[i + 1..float_end(els, i).unwrap()])).collect()
    }

    #[test]
    fn other_tables_and_floating_cells() {
        let mut els = two_tables();
        let cell2 = |els: &[El], c: usize| {
            let t = tables::parse(els, els.iter().rposition(|e| matches!(e, El::Code(Code::TblDef { .. }))).unwrap()).unwrap();
            let (a, b) = t.cell_range(els, 0, c);
            chars_of(&els[a..b])
        };
        calc_all(&mut els);
        // TABLE_B.A1 = 30 + 1; TABLE_A.B2 = 62; all of TABLE_A = 10 + 20 + 30 + 62
        assert_eq!((cell(&els, 1, 0), cell(&els, 1, 1), cell2(&els, 0), cell2(&els, 1)), ("30.00".into(), "62.00".into(), "31.00".into(), "122".into()));
        assert_eq!(floats(&els), ["152"]);
        // a table called by a name of its own: unknown until it has it
        assert_eq!(cell2(&els, 2), "??");
        name(&mut els, 0, 0, 0, "First", 0, 0);
        calc_all(&mut els);
        assert_eq!(cell2(&els, 2), "1");
        // Calculate in one table leaves the others and the floating cells alone
        let t = tables::parse(&els, 0).unwrap();
        let (a, b) = t.cell_range(&els, 0, 0);
        els.splice(a..b, [El::Code(Code::TblName { name: "First".into(), cols: 0, rows: 0 }), El::Ch('1'), El::Ch('5')]);
        calc_table(&mut els, 0);
        assert_eq!((cell(&els, 1, 0), cell2(&els, 0), floats(&els)), ("35.00".into(), "31.00".into(), vec!["152".to_string()]));
        calc_all(&mut els);
        assert_eq!((cell2(&els, 0), cell(&els, 1, 1), floats(&els)), ("36.00".into(), "72.00".into(), vec!["177".to_string()]));
        // a floating cell without tables, with text, and a broken one
        let mut els: Vec<El> = vec![El::Code(Code::FltCell("UPPER(\"ab\")".into())), El::Ch('x'), El::Code(Code::FltCellEnd), El::Code(Code::FltCell("B2".into())), El::Code(Code::FltCellEnd), El::Code(Code::FltCell("2^10".into()))];
        calc_all(&mut els);
        assert_eq!(floats(&els[..8]), ["AB", "??"]);
        assert_eq!(els.len(), 9);
        // a floating cell means the table before it with `B1`
        let mut els = two_tables();
        els.push(El::Code(Code::FltCell("A1+1".into())));
        els.push(El::Code(Code::FltCellEnd));
        calc_all(&mut els);
        assert_eq!(floats(&els), ["152", "32.00"]);
    }

    #[test]
    fn copying_formulas_with_functions() {
        assert_eq!(shift_formula("SUM(A1:B2)+LOG(C1)", 1, 1), "SUM(B2:C3)+LOG(D2)");
        // function names that read like cells, absolute cells, texts, names, other tables
        assert_eq!(shift_formula("ATAN2(A1,B1)+[C4]+LEFT(\"A1\",1)+WAGE+TABLE_B.B2", 2, 0), "ATAN2(A3,B3)+[C4]+LEFT(\"A1\",1)+WAGE+TABLE_B.B4");
    }

    #[test]
    fn data_fill() {
        let filled = |vals: &[&[&str]], block: Rect| {
            let mut els = table(vals);
            let t = tables::parse(&els, 0).unwrap();
            fill(&mut els, &t, block);
            calc_all(&mut els);
            let t = tables::parse(&els, 0).unwrap();
            (0..t.rows.len()).map(|r| (0..t.rows[r].len()).map(|c| cell(&els, r, c)).collect::<Vec<_>>().join("|")).collect::<Vec<_>>().join(" / ")
        };
        // down every column of the block: a series, a constant, weekdays, a formula
        assert_eq!(filled(&[&["1", "7", "Mon", "=A1*2"], &["2", "", "", ""], &["", "", "", ""], &["", "", "", "x"]], [0, 0, 3, 3]), "1|7|Mon|2.00 / 2|7|Tue|4.00 / 3|7|Wed|6.00 / 4|7|Thu|8.00");
        // along a single row; cells outside the block stay
        assert_eq!(filled(&[&["Jan", "", "", "", "keep"], &["5", "10", "", "", ""]], [0, 0, 0, 3]), "Jan|Feb|Mar|Apr|keep / 5|10|||");
        assert_eq!(filled(&[&["Jan", "", "", "", "keep"], &["5", "10", "", "", ""]], [1, 0, 1, 4]), "Jan||||keep / 5|10|15|20|25");
        // nothing to start from: nothing happens; a full line stays as it is
        assert_eq!(filled(&[&["", "a"], &["", "b"]], [0, 0, 1, 1]), "|a / |b");
        // the codes of a cell stay around the new text
        let mut els = table(&[&["3"], &[""], &["old"]]);
        for r in [2, 1] {
            let t = tables::parse(&els, 0).unwrap();
            let (a, b) = t.cell_range(&els, r, 0);
            els.insert(b, El::Code(Code::AttrOff(Attr::Bold)));
            els.insert(a, El::Code(Code::AttrOn(Attr::Bold)));
        }
        let t = tables::parse(&els, 0).unwrap();
        fill(&mut els, &t, [0, 0, 2, 0]);
        let t = tables::parse(&els, 0).unwrap();
        for r in [1, 2] {
            let (a, b) = t.cell_range(&els, r, 0);
            assert_eq!(els[a..b], [El::Code(Code::AttrOn(Attr::Bold)), El::Ch('3'), El::Code(Code::AttrOff(Attr::Bold))]);
        }
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            wp.input(Input::Char(c));
        }
    }

    fn func(wp: &mut Wp, f: Func) {
        wp.input(Input::Func(f));
    }

    /// A new 3 × 3 table, in Table Edit at A1.
    fn edit33() -> Wp {
        let mut wp = Wp::new(80, 25);
        func(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "213");
        func(&mut wp, Func::Enter);
        keys(&mut wp, "3");
        func(&mut wp, Func::Enter);
        wp
    }

    fn screen(wp: &mut Wp) -> String {
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    #[test]
    fn math_menu() {
        let mut wp = edit33();
        let at = |wp: &Wp, r: usize, c: usize| cell(&wp.ed_ref().doc.els, r, c);
        // 5 Math, 2 Formula
        keys(&mut wp, "52");
        keys(&mut wp, "7");
        func(&mut wp, Func::Enter);
        assert_eq!(at(&wp, 0, 0), "7.00");
        // 8 Names, 1 Cell
        keys(&mut wp, "581");
        keys(&mut wp, "Base");
        func(&mut wp, Func::Enter);
        func(&mut wp, Func::Right);
        keys(&mut wp, "52");
        keys(&mut wp, "round(base/3,3)");
        func(&mut wp, Func::Enter);
        assert_eq!(at(&wp, 0, 1), "2.333");
        // a formula that is none
        func(&mut wp, Func::Right);
        keys(&mut wp, "52");
        keys(&mut wp, "sum(a1:b1");
        func(&mut wp, Func::Enter);
        assert_eq!(at(&wp, 0, 2), "");
        // 7 Functions: the list; P goes to PI, Enter puts it into the formula
        keys(&mut wp, "5");
        let s = screen(&mut wp);
        assert!(s.contains("Math: 1 Calculate; 2 Formula; 3 Copy Formula; 4 +; 5 =; 6 *; 7 Functions;") && s.contains("8 Names; 9 Fill: 0"), "{s}");
        keys(&mut wp, "7");
        let s = screen(&mut wp);
        assert!(s.contains("ABS(number)") && s.contains("AVE(list)"), "{s}");
        keys(&mut wp, "p");
        func(&mut wp, Func::Down);
        let s = screen(&mut wp);
        assert!(s.contains("PMT(rate, PV, periods, FV [,type])"), "{s}");
        func(&mut wp, Func::Up);
        func(&mut wp, Func::Enter);
        keys(&mut wp, ")*2");
        func(&mut wp, Func::Enter);
        assert_eq!(at(&wp, 0, 2), "6.28318530718");
        // 8 Names, 6 List: Enter puts the name into the formula
        func(&mut wp, Func::Down);
        keys(&mut wp, "586");
        let s = screen(&mut wp);
        assert!(s.contains("Base") && s.contains("Table_A, cell A1"), "{s}");
        func(&mut wp, Func::Enter);
        keys(&mut wp, "+1");
        func(&mut wp, Func::Enter);
        assert_eq!(at(&wp, 1, 2), "8.00");
        // Block and 9 Fill: C2 down to C3 (the formula, moved)
        func(&mut wp, Func::Block);
        func(&mut wp, Func::Down);
        keys(&mut wp, "59");
        let c = crate::tables::table_at(&wp.ed_ref().doc.els, wp.ed_ref().cursor).unwrap();
        assert_eq!(cell_formula(&wp.ed_ref().doc.els, &c, 2, 2).as_deref(), Some("BASE+1"));
        // Fill without a block says how
        keys(&mut wp, "59");
        let s = screen(&mut wp);
        assert!(s.contains("Block the cells first"), "{s}");
        // names of a block, a column, the table; then the list again and Del
        func(&mut wp, Func::Block);
        func(&mut wp, Func::Up);
        func(&mut wp, Func::Left);
        keys(&mut wp, "585");
        keys(&mut wp, "Area");
        func(&mut wp, Func::Enter);
        keys(&mut wp, "582");
        keys(&mut wp, "b2");
        func(&mut wp, Func::Enter);
        assert!(screen(&mut wp).contains("ERROR: Name:"));
        let list: Vec<String> = names(&wp.ed_ref().doc.els).iter().map(|n| format!("{}={}", n.name, n.what)).collect();
        assert_eq!(list, ["Base=Table_A, cell A1", "Area=Table_A, block B2:C3"]);
        keys(&mut wp, "586");
        func(&mut wp, Func::Down);
        func(&mut wp, Func::Del);
        func(&mut wp, Func::Cancel);
        assert_eq!(names(&wp.ed_ref().doc.els).len(), 1);
        // leaving Table Edit: Alt-F7 outside the table has the floating cell
        func(&mut wp, Func::Exit);
        func(&mut wp, Func::Home);
        func(&mut wp, Func::Home);
        func(&mut wp, Func::Down);
        func(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "35");
        keys(&mut wp, "table_a.a1*3");
        func(&mut wp, Func::Enter);
        assert_eq!(floats(&wp.ed_ref().doc.els), ["21.00"]);
        let c: String = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(c) = e { Some(crate::reveal::code_text(c)) } else { None }).collect();
        assert!(c.ends_with("[Flt Cell Begin:TABLE_A.A1*3][Flt Cell End]"), "{c}");
        // the same key on it changes its formula
        func(&mut wp, Func::Left);
        func(&mut wp, Func::ColumnsTable);
        keys(&mut wp, "35");
        assert!(screen(&mut wp).contains("Floating cell formula: TABLE_A.A1*3"));
        keys(&mut wp, "+1");
        func(&mut wp, Func::Enter);
        assert_eq!(floats(&wp.ed_ref().doc.els), ["22.00"]);
        // undo takes the change back
        wp.ed().undo();
        assert_eq!(floats(&wp.ed_ref().doc.els), ["21.00"]);
        // with the dialog boxes of the other interface the lists are boxes
        crate::dlg::set(true);
        func(&mut wp, Func::Home);
        func(&mut wp, Func::Home);
        func(&mut wp, Func::Up);
        func(&mut wp, Func::Right);
        // (6.2: Alt-F11 is Table Edit; Alt-F7 opens Columns/Tables in a table too)
        func(&mut wp, Func::Other(crate::keys::K62_TABLE_EDIT));
        keys(&mut wp, "5"); // (6.2: 5 Formula, F5 Functions)
        func(&mut wp, Func::List);
        func(&mut wp, Func::End);
        let s = screen(&mut wp);
        crate::dlg::set(false);
        assert!(s.contains("═ Functions ═") && s.contains("YEAR([date value])") && !s.contains("ABS(number)"), "{s}");
    }

    #[test]
    fn formulas_and_names_in_docx() {
        let mut d = Document::new();
        d.els = two_tables();
        name(&mut d.els, 0, 0, 1, "Rate", 1, 1);
        calc_all(&mut d.els);
        // ours: everything, exactly
        let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(back.els, d.els);
        // what other programs read (the document without our private part): the results as text
        let bytes = crate::docx::write_docx(&d).unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut z.by_name("word/document.xml").unwrap(), &mut xml).unwrap();
        for want in [">62.00<", ">122<", "Total: 152<"] {
            assert!(xml.contains(want), "{want}");
        }
        assert!(!xml.contains("TABLE_B") && !xml.contains("Rate"), "no formula or name leaks into the text");
    }

    fn of(k: NumKind) -> CellNum {
        CellNum::of(k)
    }

    /// The table `vals`, its columns with the number types `cols`, calculated.
    fn typed_table(vals: &[&[&str]], cols: &[Option<CellNum>]) -> Vec<El> {
        let mut els = table(vals);
        for (c, f) in cols.iter().enumerate() {
            set_num_type(&mut els, 0, 0, c, NumScope::Column, *f);
        }
        calc_all(&mut els);
        els
    }

    fn row(els: &[El], r: usize) -> Vec<String> {
        let t = tables::parse(els, 0).unwrap();
        (0..t.rows[r].len()).map(|c| cell(els, r, c)).collect()
    }

    #[test]
    fn number_types_in_cells() {
        use NumKind::*;
        // typed numbers are shown in the type of their column (as 6.2 shows them)
        let nums: &[&[&str]] = &[&["1234.567"; 4], &["-1234.567"; 4], &["0"; 4], &["12345678.9"; 4]];
        let els = typed_table(nums, &[Some(of(Integer)), Some(of(Fixed)), Some(of(Percent)), Some(of(Currency))]);
        assert_eq!(row(&els, 0), ["1235", "1234.57", "1234.57%", "$1,234.57"]);
        assert_eq!(row(&els, 1), ["-1235", "-1234.57", "-1234.57%", "($1,234.57)"]);
        assert_eq!(row(&els, 2), ["0", "0.00", "0.00%", "$0.00"]);
        assert_eq!(row(&els, 3), ["12345679", "12345678.90", "12345678.90%", "$12,345,678.90"]);
        let els = typed_table(nums, &[Some(of(Accounting)), Some(of(Commas)), Some(of(Scientific)), Some(of(Date))]);
        assert_eq!(row(&els, 0), ["$1,234.57", "1,234.57", "1.23e+03", "May 19, 1903"]);
        assert_eq!(row(&els, 1), ["$(1,234.57)", "(1,234.57)", "-1.23e+03", "January 1, 1900"]);
        assert_eq!(row(&els, 2), ["$0.00", "0.00", "0.00e+00", "January 1, 1900"]);
        // calculating again changes nothing; the numbers are still what was typed
        let mut again = els.clone();
        calc_all(&mut again);
        assert_eq!(again, els);
        for c in 0..4 {
            set_num_type(&mut again, 0, 0, c, NumScope::Column, Some(of(General)));
        }
        calc_all(&mut again);
        assert_eq!((row(&again, 0), row(&again, 3)), (vec!["1234.567"; 4].iter().map(|s| s.to_string()).collect(), vec!["12345678.9"; 4].iter().map(|s| s.to_string()).collect()));
        // without a number type the cells are text again, as they stand
        for c in 0..4 {
            set_num_type(&mut again, 0, 0, c, NumScope::Column, None);
        }
        calc_all(&mut again);
        assert_eq!(row(&again, 1), ["-1234.567"; 4]);
        // Text: what is typed stays; a type on text does nothing
        let els = typed_table(&[&["007", "a1*2", "abc", "12 apples"]], &[Some(of(Text)), Some(of(Text)), Some(of(Currency)), Some(of(Fixed))]);
        assert_eq!(row(&els, 0), ["007", "a1*2", "abc", "12 apples"]);
        assert!(!els.iter().any(|e| matches!(e, El::Code(Code::NumVal { .. }))));
    }

    #[test]
    fn results_with_number_types() {
        use NumKind::*;
        // the table that was typed into the real 6.2: A Fixed, B Percent, C General, D Text
        let mut els = table(&[&["1234.567", "=A1*1000", "=A1*1000", "a1*2"], &[".45", ".45", "=B2*100", "=A2+1"], &["-0.004", "=A3", "=A2+B2", "7"]]);
        for (c, k) in [Fixed, Percent, General, Text].into_iter().enumerate() {
            set_num_type(&mut els, 0, 0, c, NumScope::Column, Some(of(k)));
        }
        calc_all(&mut els);
        // the result uses all digits of 1234.567 although the cell shows 1234.57;
        // .45 typed into a Percent cell is 0.45 %
        assert_eq!(row(&els, 0), ["1234.57", "123456700.00%", "1234567", "a1*2"]);
        assert_eq!(row(&els, 1), ["0.45", "0.45%", "0.45", "1.45"]);
        assert_eq!(row(&els, 2), ["0.00", "-0.40%", "0.4545", "7"]);
        // another number typed over the shown one counts, in the type of the cell
        let t = tables::parse(&els, 0).unwrap();
        let (a, b) = t.cell_range(&els, 0, 0);
        let k = (a..b).find(|&k| matches!(els[k], El::Ch(_))).unwrap();
        els[k] = El::Ch('2');
        calc_all(&mut els);
        assert_eq!(row(&els, 0), ["2234.57", "223457000.00%", "2234570", "a1*2"]);
        // round for calculation (6.2: 2.6 and 2.4 as Integer are 3 and 2 to formulas)
        let round = CellNum { round: true, ..of(Integer) };
        let crdr = CellNum { neg: NegStyle::CrDr, ..of(Fixed) };
        let vals: &[&[&str]] = &[&["0", "2.6", "-1234.5"], &["=B1*2", "2.4", "=B1+B2"]];
        let els = typed_table(vals, &[Some(crdr), Some(round), Some(CellNum { neg: NegStyle::Minus, ..of(Accounting) })]);
        assert_eq!((row(&els, 0), row(&els, 1)), (vec!["0.00 CR".to_string(), "3".into(), "$-1,234.50".into()], vec!["6.00 CR".to_string(), "2".into(), "$5.00".into()]));
        let els = typed_table(vals, &[Some(crdr), Some(of(Integer)), Some(of(Accounting))]);
        assert_eq!(row(&els, 1), ["5.20 CR", "2", "$5.00"]);
        // a result that is text or an error is shown as it is
        let els = typed_table(&[&["=LEFT(\"New York\",3)", "=NOSUCH", "=A9"]], &[Some(of(Currency)); 3]);
        assert_eq!(row(&els, 0), ["New", "??", "$0.00"]);
    }

    #[test]
    fn cell_type_before_column_before_table() {
        use NumKind::*;
        let mut els = table(&[&["5", "5"], &["5", "5"], &["=A1+A2", "=B1+B2"]]);
        // nothing set: as 5.1 (text as typed, results with two decimals)
        calc_all(&mut els);
        assert_eq!((row(&els, 0), row(&els, 2)), (vec!["5".to_string(); 2], vec!["10.00".to_string(); 2]));
        set_num_type(&mut els, 0, 0, 0, NumScope::Table, Some(of(Currency)));
        calc_all(&mut els);
        assert_eq!((row(&els, 0), row(&els, 2)), (vec!["$5.00".to_string(); 2], vec!["$10.00".to_string(); 2]));
        set_num_type(&mut els, 0, 2, 1, NumScope::Column, Some(CellNum { digits: 1, ..of(Fixed) }));
        calc_all(&mut els);
        assert_eq!((row(&els, 0), row(&els, 1), row(&els, 2)), (vec!["$5.00".to_string(), "5.0".into()], vec!["$5.00".to_string(), "5.0".into()], vec!["$10.00".to_string(), "10.0".into()]));
        set_num_type(&mut els, 0, 1, 1, NumScope::Cell, Some(of(Scientific)));
        set_num_type(&mut els, 0, 2, 0, NumScope::Cell, Some(of(General)));
        calc_all(&mut els);
        assert_eq!((row(&els, 1), row(&els, 2)), (vec!["$5.00".to_string(), "5.00e+00".into()], vec!["10".to_string(), "10.0".into()]));
        // one code per column and table, in the first row; they are found from any cell
        let t = tables::parse(&els, 0).unwrap();
        let n = NumTypes::of(&els, &t);
        assert_eq!((n.table.map(|f| f.kind), n.cols[1].map(|f| f.kind), n.cols[0], n.cells[1][1].map(|f| f.kind)), (Some(Currency), Some(Fixed), None, Some(Scientific)));
        assert_eq!(els.iter().filter(|e| matches!(e, El::Code(Code::NumType { .. }))).count(), 4);
        // taking the cell's type away leaves the column's, that the table's
        set_num_type(&mut els, 0, 1, 1, NumScope::Cell, None);
        calc_all(&mut els);
        assert_eq!(row(&els, 1), ["$5.00", "5.0"]);
        set_num_type(&mut els, 0, 0, 1, NumScope::Column, None);
        calc_all(&mut els);
        assert_eq!(row(&els, 1), ["$5.00", "$5.00"]);
        // deleting the first row or column keeps the types of columns and table
        set_num_type(&mut els, 0, 0, 1, NumScope::Column, Some(of(Percent)));
        keep_types(&mut els, 0, 0..1, 0..0);
        let t = tables::parse(&els, 0).unwrap();
        els.drain(t.row_codes[0]..t.row_codes[1]);
        let t = tables::parse(&els, 0).unwrap();
        let n = NumTypes::of(&els, &t);
        assert_eq!((t.rows.len(), n.table.map(|f| f.kind), n.cols[1].map(|f| f.kind)), (2, Some(Currency), Some(Percent)));
    }

    #[test]
    fn ignored_cells() {
        // as in the real 6.2: B2 is ignored; SUM passes over it, and B1+B2 is B1
        let mut els = table(&[&["", "5"], &["", "-5"], &["=SUM(B1:B2)", "=B1+B2"], &["=SUM(B1:B3)", "=+"], &["=AVE(B1:B2)", "=COUNT(B1:B2)"]]);
        set_num_type(&mut els, 0, 0, 0, NumScope::Table, Some(of(NumKind::General)));
        calc_all(&mut els);
        assert_eq!((row(&els, 2), row(&els, 3), row(&els, 4)), (vec!["0".to_string(), "0".into()], vec!["0".to_string(), "0".into()], vec!["0".to_string(), "2".into()]));
        let t = tables::parse(&els, 0).unwrap();
        set_cell_opt(&mut els, &t, 1, 1, CellOpt { ignore: true, ..Default::default() });
        calc_all(&mut els);
        assert_eq!((row(&els, 2), row(&els, 3), row(&els, 4)), (vec!["5".to_string(), "5".into()], vec!["10".to_string(), "10".into()], vec!["5".to_string(), "1".into()]));
        // the ignored cell itself still shows its own result
        let mut els = table(&[&["2", "=A1*3", "=B1+1"]]);
        let t = tables::parse(&els, 0).unwrap();
        set_cell_opt(&mut els, &t, 0, 1, CellOpt { ignore: true, ..Default::default() });
        calc_all(&mut els);
        assert_eq!(row(&els, 0), ["2", "6.00", "1.00"]);
    }

    #[test]
    fn number_types_in_files() {
        let mut d = Document::new();
        d.els = table(&[&["1234.567", "=A1*2", "-3"], &["x", "y", "z"]]);
        set_num_type(&mut d.els, 0, 0, 0, NumScope::Table, Some(of(NumKind::Commas)));
        set_num_type(&mut d.els, 0, 0, 1, NumScope::Column, Some(CellNum { currency: 5, neg: NegStyle::CrDr, digits: 3, round: true, ..of(NumKind::Currency) }));
        set_num_type(&mut d.els, 0, 0, 2, NumScope::Cell, Some(CellNum { date: 7, ..of(NumKind::Date) }));
        let t = tables::parse(&d.els, 0).unwrap();
        set_cell_opt(&mut d.els, &t, 1, 2, CellOpt { lock: true, ignore: true, valign: VAlign::Bottom });
        calc_all(&mut d.els);
        assert_eq!(row(&d.els, 0), ["1,234.57", "2,469.134 DM CR", "1900-01-01"]);
        // our own files: everything, exactly
        let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert_eq!(back.els, d.els);
        let text = crate::stream::els_to_string(&d.els);
        assert!(text.contains("NumT|2|6|2|1|0|1|0|0|0|0") && text.contains("NumT|1|4|3|1|1|2|1|0|5|0") && text.contains("CellOpt|1|1|2") && text.contains("NumV|1234.567|1,234.57"), "{text}");
        assert_eq!(crate::stream::string_to_els(&text), d.els);
        // Reveal Codes
        let codes: String = d.els.iter().filter_map(|e| if let El::Code(c) = e { Some(crate::reveal::code_text(c)) } else { None }).collect();
        for want in ["[Tbl Num Type:Commas]", "[Col Num Type:Currency 3;Neg CR/DR;DM;Round]", "[Num Type:Date 1994-03-05]", "[Value:1234.567]", "[Cell Opt:Lock;Ignore;Bottom]"] {
            assert!(codes.contains(want), "{want} in {codes}");
        }
        // what other programs read: the numbers as they are shown
        let bytes = crate::docx::write_docx(&d).unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut z.by_name("word/document.xml").unwrap(), &mut xml).unwrap();
        for want in [">1,234.57<", ">2,469.134 DM CR<", ">1900-01-01<"] {
            assert!(xml.contains(want), "{want}");
        }
        assert!(!xml.contains("1234.567") && !xml.contains("NumT"), "no code leaks into the text");
        // … and the vertical alignment of the cell
        assert_eq!(xml.matches("<w:vAlign w:val=\"bottom\"/>").count(), 1, "{xml}");
        let html = crate::export::to_html(&d);
        assert!(html.contains("vertical-align:bottom") && html.contains("2,469.134 DM CR"), "{html}");
    }
}
