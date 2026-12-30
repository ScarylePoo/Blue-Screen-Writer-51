//! Ctrl-F9, 2 Sort (or Block + Ctrl-F9): the WP 5.1 Sort screen and the
//! sort/select engine.  Record types Line, Paragraph, Merge (secondary
//! merge file) and Table; up to nine keys (alphanumeric or numeric; field /
//! line / word, negative = counted from the end); select statements with
//! `+` (OR), `*` (AND), `= <> > < >= <=`, `keyg` (any word).
//! Alphanumeric keys collate the German way (ä = a, ö = o, ü = u, ß = ss,
//! accents ignored, case only breaks ties).

use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{HitAction, Outcome, Screen, Wp};
use std::cmp::Ordering;
use std::path::PathBuf;

#[path = "sort62.rs"]
mod sort62;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecType {
    Line,
    Para,
    Merge,
    Table,
    /// Parallel columns: a row of columns is a record, a column a field.
    Columns,
}

impl RecType {
    fn title(self) -> &'static str {
        match self {
            RecType::Line => "Sort by Line",
            RecType::Para => "Sort by Paragraph",
            RecType::Merge => "Sort Secondary Merge File",
            RecType::Table => "Sort Table",
            RecType::Columns => "Sort Parallel Columns",
        }
    }
    /// Column labels after "Key Typ" (field/line/word in screen order).
    fn labels(self) -> &'static [&'static str] {
        match self {
            RecType::Line => &["Field", "Word"],
            RecType::Para => &["Line", "Field", "Word"],
            RecType::Merge => &["Field", "Line", "Word"],
            RecType::Table => &["Cell ", "Line", "Word"],
            RecType::Columns => &["Col.", "Line", "Word"],
        }
    }
    fn type_name(self) -> &'static str {
        match self {
            RecType::Line => "Line sort",
            RecType::Para => "Paragraph sort",
            RecType::Merge => "Merge sort",
            RecType::Table => "Table sort",
            RecType::Columns => "Column sort",
        }
    }
}

/// One sort key.  `field` is the field (line / paragraph sort), merge
/// field or table cell; `line` the line within it, `word` the word.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub numeric: bool,
    pub field: i32,
    pub line: i32,
    pub word: i32,
    /// This key runs against the Order of the sort (the Sort box of
    /// 6.x has an order in each key; 5.1 has one order for all).
    pub against: bool,
}

impl Key {
    pub fn new() -> Key {
        Key { numeric: false, field: 1, line: 1, word: 1, against: false }
    }
    /// Values in screen order for the record type.
    fn values(&self, t: RecType) -> Vec<i32> {
        match t {
            RecType::Line => vec![self.field, self.word],
            RecType::Para => vec![self.line, self.field, self.word],
            RecType::Merge | RecType::Table | RecType::Columns => vec![self.field, self.line, self.word],
        }
    }
    fn set_value(&mut self, t: RecType, k: usize, v: i32) {
        let slot = match (t, k) {
            (RecType::Line, 0) => &mut self.field,
            (RecType::Line, _) => &mut self.word,
            (RecType::Para, 0) => &mut self.line,
            (RecType::Para, 1) => &mut self.field,
            (_, 0) => &mut self.field,
            (_, 1) => &mut self.line,
            _ => &mut self.word,
        };
        *slot = v;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SortDef {
    pub kind: RecType,
    pub keys: Vec<Key>,
    pub select: String,
    pub select_only: bool,
    pub descending: bool,
    /// Letters that differ only in case: 0 lower case first, 1 upper case first, 2 ignore case.
    pub case: u8,
}

impl SortDef {
    pub fn new(kind: RecType) -> SortDef {
        SortDef { kind, keys: vec![Key::new()], select: String::new(), select_only: false, descending: false, case: 0 }
    }
}

// ================================================================ collation

/// German (DIN 5007-1) folding: lower case, umlauts = base letter, ß = ss,
/// accents dropped.
pub fn fold(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        for l in c.to_lowercase() {
            match l {
                'ä' | 'à' | 'á' | 'â' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => o.push('a'),
                'æ' => o.push_str("ae"),
                'ç' | 'ć' | 'č' => o.push('c'),
                'ď' | 'đ' => o.push('d'),
                'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => o.push('e'),
                'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' => o.push('i'),
                'ł' | 'ľ' | 'ĺ' => o.push('l'),
                'ñ' | 'ń' | 'ň' => o.push('n'),
                'ö' | 'ò' | 'ó' | 'ô' | 'õ' | 'ø' | 'ō' | 'ő' => o.push('o'),
                'œ' => o.push_str("oe"),
                'ř' | 'ŕ' => o.push('r'),
                'ß' => o.push_str("ss"),
                'ś' | 'š' | 'ş' => o.push('s'),
                'ť' | 'ţ' => o.push('t'),
                'ü' | 'ù' | 'ú' | 'û' | 'ū' | 'ů' | 'ű' => o.push('u'),
                'ý' | 'ÿ' => o.push('y'),
                'ź' | 'ż' | 'ž' => o.push('z'),
                '\u{a0}' => o.push(' '),
                c => o.push(c),
            }
        }
    }
    o
}

/// [`collate`] with the case order of the Sort box (see [`SortDef::case`]).
pub fn collate_case(a: &str, b: &str, case: u8) -> Ordering {
    fold(a).cmp(&fold(b)).then_with(|| {
        // ties: unaccented before accented, then the case
        let la: String = a.to_lowercase();
        let lb: String = b.to_lowercase();
        la.cmp(&lb).then_with(|| match case {
            1 => a.cmp(b),
            2 => Ordering::Equal,
            _ => b.cmp(a),
        })
    })
}

/// A number in a key: `1234`, `-5`, `(5)`, `1.234,56`, `1,234.56`, `3,5`, `€ 12`.
pub fn parse_number(s: &str) -> Option<f64> {
    let s = s.trim();
    let neg_paren = s.starts_with('(') && s.contains(')');
    let start = s.find(|c: char| c.is_ascii_digit() || c == '-' || c == '.' || c == ',')?;
    let mut t = String::new();
    let mut neg = neg_paren;
    for (k, c) in s[start..].char_indices() {
        match c {
            '-' if k == 0 => neg = true,
            '0'..='9' | '.' | ',' => t.push(c),
            '\'' | ' ' | '\u{a0}' if !t.is_empty() => {}
            _ => break,
        }
    }
    let last_dot = t.rfind('.');
    let last_comma = t.rfind(',');
    let norm = match (last_dot, last_comma) {
        (Some(d), Some(c)) if c > d => t.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => t.replace(',', ""),
        (None, Some(c)) => {
            if t.matches(',').count() == 1 && t.len() - c - 1 != 3 {
                t.replace(',', ".")
            } else {
                t.replace(',', "")
            }
        }
        (Some(_), None) if t.matches('.').count() > 1 => t.replace('.', ""),
        _ => t,
    };
    let v: f64 = norm.trim_matches('.').parse().ok()?;
    Some(if neg { -v } else { v })
}

// ================================================================ records

fn piece_text(els: &[El]) -> String {
    let mut s = String::new();
    for e in els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HardSpace) => s.push('\u{a0}'),
            El::Code(Code::HardHyphen) => s.push('\u{2011}'),
            _ => {}
        }
    }
    s
}

fn split_on(els: &[El], is_sep: impl Fn(&El) -> bool) -> Vec<&[El]> {
    let mut v = vec![];
    let mut s = 0;
    for (i, e) in els.iter().enumerate() {
        if is_sep(e) {
            v.push(&els[s..i]);
            s = i + 1;
        }
    }
    v.push(&els[s..]);
    v
}

fn pick<T>(v: &[T], k: i32) -> Option<&T> {
    if k > 0 {
        v.get(k as usize - 1)
    } else if k < 0 {
        v.len().checked_sub((-k) as usize).and_then(|i| v.get(i))
    } else {
        None
    }
}

/// Words: separated by spaces, `/` and `-` (a leading minus stays).
fn words(s: &str) -> Vec<String> {
    let mut v = vec![];
    let mut w = String::new();
    for c in s.chars() {
        let sep = c == ' ' || c == '/' || (c == '-' && !w.is_empty());
        if sep {
            if !w.is_empty() {
                v.push(std::mem::take(&mut w));
            }
        } else {
            w.push(c);
        }
    }
    if !w.is_empty() {
        v.push(w);
    }
    v
}

fn is_tab(e: &El) -> bool {
    matches!(e, El::Code(Code::Tab | Code::Indent | Code::DblIndent))
}

/// The fields of a record body as element slices (fields → lines).
fn fields_of(kind: RecType, body: &[El]) -> Vec<Vec<&[El]>> {
    match kind {
        RecType::Line => split_on(body, is_tab).into_iter().map(|f| vec![f]).collect(),
        RecType::Para => {
            // "fields" here are lines; each line has tab fields
            split_on(body, |e| matches!(e, El::Code(Code::HRt))).into_iter().map(|l| split_on(l, is_tab)).collect()
        }
        RecType::Merge => {
            let mut v = vec![];
            let mut s = 0;
            let mut i = 0;
            while i < body.len() {
                if matches!(&body[i], El::Code(Code::Merge(n)) if n == "END FIELD") {
                    v.push(&body[s..i]);
                    i += 1;
                    if matches!(body.get(i), Some(El::Code(Code::HRt))) {
                        i += 1;
                    }
                    s = i;
                    continue;
                }
                if matches!(&body[i], El::Code(Code::Merge(n)) if n == "END RECORD") {
                    break;
                }
                i += 1;
            }
            if s < i {
                v.push(&body[s..i]);
            }
            v.into_iter().map(|f| split_on(f, |e| matches!(e, El::Code(Code::HRt)))).collect()
        }
        RecType::Table => {
            let cells = split_on(body, |e| matches!(e, El::Code(Code::Cell)));
            cells.into_iter().skip(1).map(|c| split_on(c, |e| matches!(e, El::Code(Code::HRt)))).collect()
        }
        RecType::Columns => {
            let b = body.strip_prefix(&[El::Code(Code::ColOn)][..]).unwrap_or(body);
            let b = b.strip_suffix(&[El::Code(Code::ColOff)][..]).unwrap_or(b);
            split_on(b, |e| matches!(e, El::Code(Code::HPg))).into_iter().map(|c| split_on(c, |e| matches!(e, El::Code(Code::HRt)))).collect()
        }
    }
}

/// Text of a key in a record.
pub fn key_text(kind: RecType, body: &[El], k: &Key) -> String {
    let f = fields_of(kind, body);
    let piece: Option<&[El]> = match kind {
        RecType::Line => pick(&f.iter().map(|x| x[0]).collect::<Vec<_>>(), k.field).copied(),
        RecType::Para => pick(&f, k.line).and_then(|l| pick(l, k.field).copied()),
        _ => pick(&f, k.field).and_then(|l| pick(l, k.line).copied()),
    };
    let Some(p) = piece else { return String::new() };
    let ws = words(&piece_text(p));
    pick(&ws, k.word).cloned().unwrap_or_default()
}

fn cmp_key(a: &str, b: &str, numeric: bool) -> Ordering {
    cmp_key_case(a, b, numeric, 0)
}

fn cmp_key_case(a: &str, b: &str, numeric: bool, case: u8) -> Ordering {
    if numeric {
        let x = parse_number(a).unwrap_or(f64::NEG_INFINITY);
        let y = parse_number(b).unwrap_or(f64::NEG_INFINITY);
        x.partial_cmp(&y).unwrap_or(Ordering::Equal)
    } else {
        collate_case(a, b, case)
    }
}

// ================================================================ select

#[derive(Debug)]
enum Sel {
    Cmp { key: Option<usize>, op: String, val: String },
    Or(Box<Sel>, Box<Sel>),
    And(Box<Sel>, Box<Sel>),
}

fn sel_tokens(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().collect();
    let mut t = vec![];
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
        } else if "()+*".contains(c) {
            t.push(c.to_string());
            i += 1;
        } else if "<>=".contains(c) {
            let mut op = c.to_string();
            if i + 1 < cs.len() && "<>=".contains(cs[i + 1]) {
                op.push(cs[i + 1]);
                i += 1;
            }
            t.push(op);
            i += 1;
        } else if c == '"' {
            let mut v = String::from("\"");
            i += 1;
            while i < cs.len() && cs[i] != '"' {
                v.push(cs[i]);
                i += 1;
            }
            i += 1;
            t.push(v);
        } else {
            let mut v = String::new();
            while i < cs.len() && !cs[i].is_whitespace() && !"()+*<>=".contains(cs[i]) {
                v.push(cs[i]);
                i += 1;
            }
            t.push(v);
        }
    }
    t
}

fn parse_select(s: &str) -> Result<Sel, String> {
    let t = sel_tokens(s);
    let mut i = 0;
    let r = sel_expr(&t, &mut i)?;
    if i < t.len() {
        return Err(format!("unexpected \"{}\"", t[i]));
    }
    Ok(r)
}

fn sel_expr(t: &[String], i: &mut usize) -> Result<Sel, String> {
    let mut a = sel_term(t, i)?;
    while *i < t.len() && (t[*i] == "+" || t[*i] == "*") {
        let op = t[*i].clone();
        *i += 1;
        let b = sel_term(t, i)?;
        a = if op == "+" { Sel::Or(Box::new(a), Box::new(b)) } else { Sel::And(Box::new(a), Box::new(b)) };
    }
    Ok(a)
}

fn sel_term(t: &[String], i: &mut usize) -> Result<Sel, String> {
    let tok = t.get(*i).ok_or("incomplete select statement")?;
    if tok == "(" {
        *i += 1;
        let e = sel_expr(t, i)?;
        if t.get(*i).map(|s| s.as_str()) != Some(")") {
            return Err("missing )".into());
        }
        *i += 1;
        return Ok(e);
    }
    let lk = tok.to_lowercase();
    let key = match lk.strip_prefix("key") {
        Some("g") => None,
        Some(n) => Some(n.parse::<usize>().map_err(|_| format!("bad key \"{tok}\""))?),
        None => return Err(format!("expected keyN, got \"{tok}\"")),
    };
    let op = t.get(*i + 1).filter(|o| ["=", "<>", ">", "<", ">=", "<=", "=>", "=<", "><"].contains(&o.as_str())).ok_or("missing operator")?.clone();
    let val = t.get(*i + 2).ok_or("missing value")?.trim_start_matches('"').to_string();
    *i += 3;
    let op = match op.as_str() {
        "=>" => ">=".into(),
        "=<" => "<=".into(),
        "><" => "<>".into(),
        _ => op,
    };
    Ok(Sel::Cmp { key, op, val })
}

fn sel_eval(s: &Sel, kind: RecType, body: &[El], keys: &[Key]) -> bool {
    match s {
        Sel::Or(a, b) => sel_eval(a, kind, body, keys) || sel_eval(b, kind, body, keys),
        Sel::And(a, b) => sel_eval(a, kind, body, keys) && sel_eval(b, kind, body, keys),
        Sel::Cmp { key, op, val } => {
            let test = |text: &str, numeric: bool| {
                let o = cmp_key(text, val, numeric);
                match op.as_str() {
                    "=" => o == Ordering::Equal || (!numeric && fold(text) == fold(val)),
                    "<>" => o != Ordering::Equal && !(!numeric && fold(text) == fold(val)),
                    ">" => o == Ordering::Greater,
                    "<" => o == Ordering::Less,
                    ">=" => o != Ordering::Less,
                    _ => o != Ordering::Greater,
                }
            };
            match key {
                Some(n) => match keys.get(n.wrapping_sub(1)) {
                    Some(k) => test(&key_text(kind, body, k), k.numeric),
                    None => false,
                },
                None => words(&piece_text(body)).iter().any(|w| test(w, false)),
            }
        }
    }
}

// ================================================================ sorting

/// Split into (prefix, record bodies, separators after each, suffix).
fn split_records(els: &[El], kind: RecType) -> (Vec<El>, Vec<Vec<El>>, Vec<Vec<El>>) {
    let n = els.len();
    let mut prefix = vec![];
    let mut bodies = vec![];
    let mut seps = vec![];
    let mut i = 0;
    match kind {
        RecType::Line => {
            let mut s = 0;
            for (k, e) in els.iter().enumerate() {
                if matches!(e, El::Code(Code::HRt)) {
                    bodies.push(els[s..k].to_vec());
                    seps.push(vec![e.clone()]);
                    s = k + 1;
                }
            }
            if s < n {
                bodies.push(els[s..].to_vec());
                seps.push(vec![]);
            }
        }
        RecType::Para => {
            while i < n && matches!(els[i], El::Code(Code::HRt)) {
                prefix.push(els[i].clone());
                i += 1;
            }
            let mut s = i;
            while i < n {
                if matches!(els[i], El::Code(Code::HRt)) {
                    let mut j = i;
                    while j < n && matches!(els[j], El::Code(Code::HRt)) {
                        j += 1;
                    }
                    if j - i >= 2 || j == n {
                        bodies.push(els[s..i].to_vec());
                        seps.push(els[i..j].to_vec());
                        s = j;
                    }
                    i = j;
                    continue;
                }
                i += 1;
            }
            if s < n {
                bodies.push(els[s..].to_vec());
                seps.push(vec![]);
            }
        }
        RecType::Merge => {
            // a {FIELD NAMES} record stays first
            let first_cmd = els.iter().find_map(|e| match e {
                El::Code(Code::Merge(n)) => Some(n.as_str()),
                El::Ch(c) if !c.is_whitespace() => Some(""),
                _ => None,
            });
            let mut s = 0;
            let mut in_names = first_cmd == Some("FIELD NAMES");
            while i < n {
                if matches!(&els[i], El::Code(Code::Merge(c)) if c == "END RECORD") {
                    let mut j = i + 1;
                    while j < n && matches!(els[j], El::Code(Code::HPg | Code::HRt)) {
                        j += 1;
                    }
                    if in_names {
                        prefix.extend_from_slice(&els[s..j]);
                        in_names = false;
                    } else {
                        bodies.push(els[s..=i].to_vec());
                        seps.push(els[i + 1..j].to_vec());
                    }
                    s = j;
                    i = j;
                    continue;
                }
                i += 1;
            }
            if els[s..].iter().any(|e| !matches!(e, El::Code(Code::HRt | Code::HPg))) {
                bodies.push(els[s..].to_vec());
                seps.push(vec![]);
            } else {
                // trailing returns stay at the end
                if let Some(l) = seps.last_mut() {
                    l.extend_from_slice(&els[s..]);
                } else {
                    prefix.extend_from_slice(&els[s..]);
                }
            }
        }
        RecType::Columns => {
            // [Col On] … [Col Off] is a record, what stands between two of them its separator
            let mut s = None;
            for (k, e) in els.iter().enumerate() {
                match e {
                    El::Code(Code::ColOn) if s.is_none() => {
                        if let Some(l) = seps.last_mut() {
                            l.extend_from_slice(&els[i..k]);
                        } else {
                            prefix.extend_from_slice(&els[i..k]);
                        }
                        s = Some(k);
                    }
                    El::Code(Code::ColOff) if s.is_some() => {
                        bodies.push(els[s.take().unwrap()..=k].to_vec());
                        seps.push(vec![]);
                        i = k + 1;
                    }
                    _ => {}
                }
            }
            let rest = &els[s.unwrap_or(i).min(n)..];
            match seps.last_mut() {
                Some(l) => l.extend_from_slice(rest),
                None => prefix.extend_from_slice(rest),
            }
        }
        RecType::Table => {
            let mut s = None;
            for (k, e) in els.iter().enumerate() {
                if matches!(e, El::Code(Code::Row)) {
                    if let Some(a) = s {
                        bodies.push(els[a..k].to_vec());
                        seps.push(vec![]);
                    } else {
                        prefix.extend_from_slice(&els[..k]);
                    }
                    s = Some(k);
                }
            }
            if let Some(a) = s {
                bodies.push(els[a..].to_vec());
                seps.push(vec![]);
            } else {
                prefix = els.to_vec();
            }
        }
    }
    (prefix, bodies, seps)
}

/// Sort (and/or select) a range of elements.  For tables pass the rows
/// (from the first [Row] to before [Tbl Off]).
#[allow(dead_code)] // tests
pub fn sort_els(els: &[El], def: &SortDef) -> Result<Vec<El>, String> {
    sort_from(els, def, AttrSet::default(), false)
}

/// The same for a part of a text, where the attributes `open` are on.
/// Every record keeps the attributes its letters have.  `in_place`: it goes
/// back where it was, and what stands behind it must not change either.
pub(crate) fn sort_from(els: &[El], def: &SortDef, open: AttrSet, in_place: bool) -> Result<Vec<El>, String> {
    let sel = if def.select.trim().is_empty() { None } else { Some(parse_select(&def.select)?) };
    let (prefix, bodies, seps) = split_records(els, def.kind);
    // (the parts in their order are the whole text: what is on at each)
    let mut on = open;
    let mut from = |part: &[El]| {
        let was = on;
        for (a, o) in part.iter().filter_map(|e| e.code()?.attr()) {
            on.set(a, o);
        }
        was
    };
    let prefix = (from(&prefix), prefix);
    let (mut bodies2, mut seps2) = (vec![], vec![]);
    for (b, s) in bodies.into_iter().zip(seps) {
        bodies2.push((from(&b), b));
        seps2.push((from(&s), s));
    }
    let (bodies, seps) = (bodies2, seps2);
    let keys = if def.keys.is_empty() { vec![Key::new()] } else { def.keys.clone() };
    let mut recs: Vec<(Vec<String>, (AttrSet, Vec<El>))> = bodies
        .into_iter()
        .filter(|b| sel.as_ref().is_none_or(|s| sel_eval(s, def.kind, &b.1, &keys)))
        .map(|b| (keys.iter().map(|k| key_text(def.kind, &b.1, k)).collect(), b))
        .collect();
    if !(def.select_only && sel.is_some()) {
        recs.sort_by(|a, b| {
            let mut o = Ordering::Equal;
            for (k, key) in keys.iter().enumerate() {
                o = o.then_with(|| {
                    let o = cmp_key_case(&a.0[k], &b.0[k], key.numeric, def.case);
                    if key.against { o.reverse() } else { o }
                });
            }
            if def.descending { o.reverse() } else { o }
        });
    }
    let mut out = vec![prefix];
    let default_sep = seps.iter().find(|s| !s.1.is_empty()).cloned().unwrap_or_default();
    let nrec = recs.len();
    for (k, (_, b)) in recs.into_iter().enumerate() {
        out.push(b);
        // separators stay in place; a record that moves off the end gets one
        let sep = match seps.get(k) {
            Some(s) if !s.1.is_empty() || k + 1 == nrec => s.clone(),
            _ => default_sep.clone(),
        };
        if k + 1 == nrec && seps.len() > nrec {
            out.push(seps.last().cloned().unwrap_or_default());
        } else {
            out.push(sep);
        }
    }
    let around = if in_place { (open, on) } else { Default::default() };
    Ok(crate::editor::attrs_flow(&out, around.0, around.1))
}

// ================================================================ UI

/// The choices of Case.
const CASES: [&str; 3] = ["Lowercase First", "Uppercase First", "Ignore Case"];

thread_local! {
    static LAST: std::cell::RefCell<Option<SortDef>> = const { std::cell::RefCell::new(None) };
}

#[derive(Clone, Debug)]
enum Src {
    /// the document (whole, or a block / table range)
    Screen,
    File(PathBuf),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Menu,
    Keys { key: usize, col: usize, fresh: bool },
    Select { pos: usize },
    Choice(u8),
    View,
}

pub struct SortScreen {
    def: SortDef,
    src: Src,
    dst: Option<PathBuf>,
    /// element range of the source on screen (block / table rows)
    range: Option<(usize, usize)>,
    mode: Mode,
    sel_text: Vec<char>,
    /// the focus of the box Sort of the 6.x interface (sort62.rs)
    focus62: crate::dlg::Focus,
}

fn default_kind(els: &[El], in_table: bool) -> RecType {
    if in_table {
        RecType::Table
    } else if els.iter().any(|e| matches!(e, El::Code(Code::Merge(n)) if n == "END RECORD")) {
        RecType::Merge
    } else {
        RecType::Line
    }
}

fn make(wp: &Wp, src: Src, dst: Option<PathBuf>, range: Option<(usize, usize)>, table: bool) -> SortScreen {
    let els = match &src {
        Src::Screen => wp.ed_ref().doc.els.clone(),
        Src::File(p) => crate::fileio::load(p).map(|d| d.els).unwrap_or_default(),
    };
    let kind = default_kind(&els, table);
    let mut def = LAST.with(|l| l.borrow().clone()).unwrap_or_else(|| SortDef::new(kind));
    if table {
        def.kind = RecType::Table;
    } else if matches!(def.kind, RecType::Table | RecType::Columns) || kind == RecType::Merge {
        def.kind = kind;
    }
    let sel_text = def.select.chars().collect();
    SortScreen { def, src, dst, range, mode: Mode::Menu, sel_text, focus62: crate::dlg::Focus::new(sort62::PERFORM62) }
}

/// The Sort screen for the parallel columns `range` of the document.
fn make_columns(wp: &Wp, range: (usize, usize)) -> SortScreen {
    let mut s = make(wp, Src::Screen, None, Some(range), false);
    s.def.kind = RecType::Columns;
    s
}

/// Table rows range (first [Row] .. [Tbl Off]) at the cursor.
pub(crate) fn table_rows(wp: &Wp) -> Option<(usize, usize)> {
    let e = wp.ed_ref();
    // a merge data table (6.x): its records, wherever the cursor is; the
    // row of field names stays first
    if e.doc.opts.merge_kind == 3 {
        let def = e.doc.els.iter().position(|x| matches!(x, El::Code(Code::TblDef { .. })));
        if let Some(t) = def.and_then(|d| crate::tables::parse(&e.doc.els, d)).filter(|t| t.row_codes.len() > 1) {
            return Some((t.row_codes[1], t.off));
        }
    }
    let t = crate::tables::table_at(&e.doc.els, e.cursor)?;
    Some((*t.row_codes.first()?, t.off))
}

/// The run of parallel column groups the cursor is in: from its first
/// [Col On] to after its last [Col Off].
pub(crate) fn column_rows(els: &[El], cursor: usize) -> Option<(usize, usize)> {
    let at = |i: usize| els.get(i).map(|e| match e {
        El::Code(Code::ColOn) => 1,
        El::Code(Code::ColOff) => 2,
        El::Code(Code::ColDef { kind: ColKind::Parallel | ColKind::ParallelProtect, .. }) => 3,
        El::Code(Code::ColDef { .. }) => 4,
        _ => 0,
    });
    let cur = cursor.min(els.len());
    let on = if at(cur) == Some(1) { cur } else { (0..cur).rev().find(|&i| at(i) != Some(0))? };
    if at(on) != Some(1) || !(0..on).rev().map(at).find(|k| *k >= Some(3)).is_some_and(|k| k == Some(3)) {
        return None;
    }
    let hrt = |i: usize| matches!(els.get(i), Some(El::Code(Code::HRt)));
    // earlier groups: [Col Off] [HRt]… [Col On]
    let mut a = on;
    loop {
        let mut j = a;
        while j > 0 && hrt(j - 1) {
            j -= 1;
        }
        if j == 0 || at(j - 1) != Some(2) {
            break;
        }
        match (0..j - 1).rev().find(|&i| at(i) != Some(0)) {
            Some(p) if at(p) == Some(1) => a = p,
            _ => break,
        }
    }
    // later groups
    let mut b = on;
    loop {
        let Some(off) = (b + 1..els.len()).find(|&i| at(i) != Some(0)) else { return Some((a, els.len())) };
        if at(off) != Some(2) {
            return Some((a, off));
        }
        let mut j = off + 1;
        while hrt(j) {
            j += 1;
        }
        if at(j) != Some(1) {
            return Some((a, off + 1));
        }
        b = j;
    }
}

/// Block on + Ctrl-F9: sort the block (or the table the cursor is in).
pub fn open_block(wp: &mut Wp) {
    let range = wp.ed_ref().block_range();
    let trows = table_rows(wp);
    wp.ed().block_anchor = None;
    if trows.is_none() {
        if let Some(r) = column_rows(&wp.ed_ref().doc.els, wp.ed_ref().cursor) {
            wp.push(Box::new(make_columns(wp, r)));
            return;
        }
    }
    let (range, table) = match trows {
        Some(r) => (Some(r), true),
        None => (range, false),
    };
    let s = make(wp, Src::Screen, None, range, table);
    wp.push(Box::new(s));
}

/// Ctrl-F9, 2: `Input file to sort: (Screen)` → `Output file for sort: (Screen)`.
pub fn open_prompts(_wp: &mut Wp) -> Next {
    // the 6.x interface asks for both in one box
    if crate::dlg::on() {
        return Some(Box::new(sort62::SrcDst::new()));
    }
    Some(crate::fileprompt::FilePrompt::new(Prompt::new("Input file to sort:", "(Screen)", |_wp, s| {
        let input = s?;
        Some(crate::fileprompt::FilePrompt::new(Prompt::new("Output file for sort:", "(Screen)", move |wp, s| start(wp, &input, &s?)), "sort") as Box<dyn Screen>)
    }), "sort"))
}

/// The Sort screen for the files named (nothing or `(Screen)`: the document).
fn start(wp: &mut Wp, input: &str, output: &str) -> Next {
    let screen = |x: &str| x.trim().is_empty() || x.trim().eq_ignore_ascii_case("(screen)");
    let src = if screen(input) { Src::Screen } else { Src::File(wp.resolve_path(input)) };
    if let Src::File(p) = &src {
        if !p.exists() {
            wp.flash(&format!("ERROR: File not found — {}", p.display()));
            return None;
        }
    }
    let dst = if screen(output) { None } else { Some(wp.resolve_path(output)) };
    let (range, table) = match (&src, table_rows(wp)) {
        (Src::Screen, Some(r)) => (Some(r), true),
        _ => (None, false),
    };
    if let (Src::Screen, false, Some(r)) = (&src, table, column_rows(&wp.ed_ref().doc.els, wp.ed_ref().cursor)) {
        let mut s = make_columns(wp, r);
        s.dst = dst;
        return Some(Box::new(s) as Box<dyn Screen>);
    }
    Some(Box::new(make(wp, src, dst, range, table)) as Box<dyn Screen>)
}

impl SortScreen {
    /// A table and parallel columns are sorted as what they are.
    fn fixed_kind(&self) -> bool {
        matches!(self.def.kind, RecType::Table | RecType::Columns)
    }

    fn ncols(&self) -> usize {
        2 + self.def.kind.labels().len()
    }

    fn perform(&mut self, wp: &mut Wp) {
        self.def.select = self.sel_text.iter().collect();
        LAST.with(|l| *l.borrow_mut() = Some(self.def.clone()));
        // (`from`: the document of the text, whose line and border
        // styles go with it into another file or document)
        let (els, range, from, open) = match &self.src {
            Src::Screen => {
                let all = &wp.ed_ref().doc.els;
                let (a, b) = self.range.unwrap_or((0, all.len()));
                (all[a..b].to_vec(), Some((a, b)), None, crate::editor::attrs_open(&wp.ed_ref().doc, a))
            }
            Src::File(p) => match crate::fileio::load(p) {
                Ok(mut d) => (std::mem::take(&mut d.els), None, Some(d), AttrSet::default()),
                Err(e) => {
                    wp.flash(&format!("ERROR: {e}"));
                    return;
                }
            },
        };
        let sorted = match sort_from(&els, &self.def, open, range.is_some() && self.dst.is_none()) {
            Ok(s) => s,
            Err(e) => {
                wp.flash(&format!("ERROR: Select statement — {e}"));
                return;
            }
        };
        match (&self.dst, range) {
            (Some(p), _) => {
                let d = crate::carry::doc_of(from.as_ref().unwrap_or(&wp.ed_ref().doc), sorted);
                if let Err(e) = crate::fileio::save(p, &d) {
                    wp.flash(&format!("ERROR: {e}"));
                }
            }
            (None, Some((a, b))) => {
                let e = wp.ed();
                let mut all = e.doc.els.clone();
                all.splice(a..b, sorted);
                e.set_els(all);
                e.cursor = a.min(e.doc.els.len());
                e.settle();
            }
            (None, None) => {
                let mut sorted = sorted;
                if let Some(d) = &from {
                    crate::carry::adopt_from(wp, d, &mut sorted);
                }
                wp.ed().insert_els(&sorted);
            }
        }
        wp.after_edit();
    }

    fn key_input(&mut self, i: &Input, key: usize, col: usize, fresh: bool) -> Mode {
        let ncols = self.ncols();
        let t = self.def.kind;
        let nkeys = self.def.keys.len();
        let mv = |key: usize, col: usize| Mode::Keys { key, col, fresh: true };
        match i {
            Input::Func(Func::Exit) | Input::Func(Func::Cancel) | Input::Func(Func::Enter) => return Mode::Menu,
            Input::Func(Func::Right) | Input::Func(Func::Tab) => {
                if col + 1 < ncols {
                    return mv(key, col + 1);
                }
                if key + 1 < nkeys {
                    return mv(key + 1, 1);
                }
                if nkeys < 9 {
                    let k = self.def.keys[key].clone();
                    self.def.keys.push(Key { numeric: false, ..k });
                    return mv(key + 1, 1);
                }
            }
            Input::Func(Func::Left) | Input::Func(Func::MarRel) => {
                if col > 1 {
                    return mv(key, col - 1);
                }
                if key > 0 {
                    return mv(key - 1, ncols - 1);
                }
            }
            // (the keys stand three in a line; in the list of the 6.x interface one below the other)
            Input::Func(Func::Up) if crate::dlg::on() && key >= 1 => return mv(key - 1, col),
            Input::Func(Func::Down) if crate::dlg::on() && key + 1 < nkeys => return mv(key + 1, col),
            Input::Func(Func::Up) if key >= 3 => return mv(key - 3, col),
            Input::Func(Func::Down) if key + 3 < nkeys => return mv(key + 3, col),
            Input::Func(Func::Del) | Input::Func(Func::DelEol) if nkeys > 1 && key > 0 => {
                self.def.keys.remove(key);
                return mv(key.min(self.def.keys.len() - 1), col);
            }
            Input::Char(c) if col == 1 => match c.to_ascii_lowercase() {
                'a' => self.def.keys[key].numeric = false,
                'n' => self.def.keys[key].numeric = true,
                // (the Sort box of 6.x: an order for this key)
                'd' | '-' if crate::dlg::on() => self.def.keys[key].against = !self.def.descending,
                'u' | '+' if crate::dlg::on() => self.def.keys[key].against = self.def.descending,
                _ => {}
            },
            Input::Char(c) if col >= 2 && (c.is_ascii_digit() || *c == '-') => {
                let cur = self.def.keys[key].values(t)[col - 2];
                let s = if fresh { c.to_string() } else { format!("{cur}{c}") };
                let v = if s == "-" { -1 } else { s.parse::<i32>().unwrap_or(cur) };
                let v = if v == 0 { 1 } else { v.clamp(-99, 999) };
                self.def.keys[key].set_value(t, col - 2, v);
                return Mode::Keys { key, col, fresh: false };
            }
            Input::Func(Func::Backspace) if col >= 2 => {
                self.def.keys[key].set_value(t, col - 2, 1);
                return mv(key, col);
            }
            _ => {}
        }
        Mode::Keys { key, col, fresh }
    }
}

impl Screen for SortScreen {
    fn hides_reveal(&self) -> bool {
        true
    }
    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, _double: bool) -> Outcome {
        // (6.x interface) a click on a key of the list
        if n < self.def.keys.len() {
            self.mode = Mode::Keys { key: n, col: 1, fresh: true };
        }
        Outcome::Keep
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match self.mode {
            Mode::Keys { key, col, fresh } => {
                self.mode = self.key_input(i, key, col, fresh);
                return Outcome::Keep;
            }
            Mode::Select { pos } => {
                let mut pos = pos.min(self.sel_text.len());
                match i {
                    Input::Func(Func::Exit) | Input::Func(Func::Enter) | Input::Func(Func::Cancel) => {
                        self.def.select = self.sel_text.iter().collect();
                        if self.def.select.trim().is_empty() {
                            self.def.select_only = false;
                        }
                        self.mode = Mode::Menu;
                        return Outcome::Keep;
                    }
                    Input::Char(c) => {
                        self.sel_text.insert(pos, *c);
                        pos += 1;
                    }
                    Input::Func(Func::Left) => pos = pos.saturating_sub(1),
                    Input::Func(Func::Right) => pos = (pos + 1).min(self.sel_text.len()),
                    Input::Func(Func::Home) => pos = 0,
                    Input::Func(Func::End) => pos = self.sel_text.len(),
                    Input::Func(Func::Backspace) if pos > 0 => {
                        pos -= 1;
                        self.sel_text.remove(pos);
                    }
                    Input::Func(Func::Del) if pos < self.sel_text.len() => {
                        self.sel_text.remove(pos);
                    }
                    Input::Func(Func::DelEol) => self.sel_text.truncate(pos),
                    _ => {}
                }
                self.mode = Mode::Select { pos };
                return Outcome::Keep;
            }
            Mode::Choice(which) => {
                let k = match i {
                    Input::Char(c) => match (which, c.to_ascii_lowercase()) {
                        (_, d @ '1'..='3') => d as u8 - b'0',
                        (5, 's') | (6, 'a') | (7, 'm') | (8, 'l') => 1,
                        (5, 'o') | (6, 'd') | (7, 'l') | (8, 'u') => 2,
                        (7, 'p') | (6, 'c') | (8, 'i') => 3,
                        _ => 0,
                    },
                    _ => 0,
                };
                match (which, k) {
                    (5, 1) => self.def.select_only = false,
                    (5, 2) => self.def.select_only = true,
                    (6, 1) => self.def.descending = false,
                    (6, 2) => self.def.descending = true,
                    (7, 1..=3) if !self.fixed_kind() => {
                        self.def.kind = [RecType::Merge, RecType::Line, RecType::Para][k as usize - 1];
                    }
                    (8, 1..=3) => self.def.case = k - 1,
                    // (an extra of the 5.1 Order line: the case)
                    (6, 3) if crate::dlg::extras() => {
                        self.mode = Mode::Choice(8);
                        return Outcome::Keep;
                    }
                    _ => {}
                }
                self.mode = Mode::Menu;
                return Outcome::Keep;
            }
            Mode::View => {
                match i {
                    Input::Func(Func::Exit) | Input::Func(Func::Cancel) | Input::Func(Func::Enter) => self.mode = Mode::Menu,
                    Input::Func(f) if matches!(f, Func::Up | Func::Down | Func::PgUp | Func::PgDn | Func::ScreenUp | Func::ScreenDown | Func::Left | Func::Right | Func::Home | Func::End | Func::GoTo) => {
                        wp.edit_input(i.clone());
                    }
                    _ => {}
                }
                return Outcome::Keep;
            }
            Mode::Menu => {}
        }
        // the 6.x interface numbers the choices its own way
        let focused;
        let i = if crate::dlg::on() {
            // (Tab and the arrows move the focus; Enter acts on it)
            let Some(k) = self.focus62_key(i) else { return Outcome::Keep };
            focused = k;
            if let Some(out) = self.menu62(&focused) {
                return out;
            }
            &focused
        } else {
            i
        };
        let c = match i {
            Input::Char(c) => c.to_ascii_lowercase(),
            Input::Func(Func::Exit) | Input::Func(Func::Cancel) | Input::Func(Func::Enter) => return Outcome::Close,
            _ => return Outcome::Keep,
        };
        match c {
            '1' | 'p' => {
                self.perform(wp);
                return Outcome::Close;
            }
            '2' | 'v' => self.mode = Mode::View,
            '3' | 'k' => self.mode = Mode::Keys { key: 0, col: 1, fresh: true },
            '4' | 's' => self.mode = Mode::Select { pos: self.sel_text.len() },
            '5' | 'a' => {
                if !self.sel_text.iter().collect::<String>().trim().is_empty() {
                    self.mode = Mode::Choice(5);
                }
            }
            '6' | 'o' => self.mode = Mode::Choice(6),
            '7' | 't' => {
                if !self.fixed_kind() {
                    self.mode = Mode::Choice(7);
                }
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        if crate::dlg::on() && g.rows >= 18 {
            return self.draw62(wp, g);
        }
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        let rows = g.rows;
        let base = rows.saturating_sub(13);
        for r in base..rows {
            g.fill_row(r, 0, g.cols, ' ', st);
        }
        // ---- divider with title
        let title = format!(" {} ", self.def.kind.title());
        let w = g.cols;
        let left = (w.saturating_sub(title.chars().count())) / 2;
        let mut line: String = "-".repeat(left);
        line.push_str(&title);
        while line.chars().count() < w {
            line.push('-');
        }
        g.text(0, base, &line, st);
        g.text(left, base, &title, wp.strong());
        // ---- key table header
        let labels = self.def.kind.labels();
        let mut head = String::from("Key Typ");
        for l in labels {
            head.push(' ');
            head.push_str(l);
        }
        let block_w = 27;
        // label start columns (inside a block)
        let mut cols_at = vec![0usize, 4usize];
        let mut x = 7usize;
        for l in labels {
            x += 1;
            cols_at.push(x);
            x += l.len();
        }
        for b in 0..3 {
            g.text(b * block_w, base + 2, &head, st);
        }
        let mut cursor = None;
        for (k, key) in self.def.keys.iter().enumerate() {
            let r = base + 3 + k / 3;
            let x0 = (k % 3) * block_w;
            g.text(x0 + 1, r, &(k + 1).to_string(), wp.strong());
            let mut vals = vec![(k + 1).to_string(), if key.numeric { "n".into() } else { "a".into() }];
            vals.extend(key.values(self.def.kind).iter().map(|v| v.to_string()));
            for (c, v) in vals.iter().enumerate().skip(1) {
                let cx = x0 + cols_at[c] + 1;
                let s = if matches!(self.mode, Mode::Keys { key: kk, col, .. } if kk == k && col == c) {
                    cursor = Some((cx, r));
                    wp.theme.block
                } else {
                    st
                };
                g.text(cx, r, v, s);
            }
        }
        // ---- select
        g.text(1, base + 6, "Select", st);
        let sel: String = self.sel_text.iter().collect();
        g.text(1, base + 7, &sel, st);
        if let Mode::Select { pos } = self.mode {
            cursor = Some((1 + pos.min(self.sel_text.len()), base + 7));
        }
        // ---- action / order / type
        g.text(1, base + 9, "Action", st);
        g.text(28, base + 9, "Order", st);
        g.text(54, base + 9, "Type", st);
        let action = if sel.trim().is_empty() {
            "Sort"
        } else if self.def.select_only {
            "Select Only"
        } else {
            "Select and Sort"
        };
        g.text(1, base + 10, action, st);
        g.text(28, base + 10, if self.def.descending { "Descending" } else { "Ascending" }, st);
        if self.def.case != 0 {
            g.text(28, base + 11, CASES[self.def.case as usize], st);
        }
        g.text(54, base + 10, self.def.kind.type_name(), st);
        // ---- bottom line
        let row = rows - 1;
        g.fill_row(row, 0, g.cols, ' ', st);
        match self.mode {
            Mode::Keys { .. } => {
                g.text(0, row, "Type: a = Alphanumeric; n = Numeric;  Use arrows;  Press Exit when done", st);
            }
            Mode::Select { .. } => {
                g.text(0, row, "+(OR), *(AND), =, <>, >, <, >=, <=;  Press Exit when done", st);
            }
            Mode::View => {
                wp.press_line(g, row, "Press Exit when done");
                cursor = g.cursor;
            }
            Mode::Choice(which) => {
                let (pre, items): (&str, &[&str]) = match which {
                    5 => ("Action: ", &["~Select and Sort", "Select ~Only"]),
                    6 if crate::dlg::extras() => ("Order: ", &["~Ascending", "~Descending", "~Case"]),
                    6 => ("Order: ", &["~Ascending", "~Descending"]),
                    8 => ("Case: ", &["~Lowercase First", "~Uppercase First", "~Ignore Case"]),
                    _ => ("Type: ", &["~Merge", "~Line", "~Paragraph"]),
                };
                let mut c = g.text(0, row, pre, wp.strong());
                for (k, it) in items.iter().enumerate() {
                    let c0 = c;
                    c = g.text(c, row, &format!("{} ", k + 1), hi);
                    c = g.text_mn(c, row, it, st, hi);
                    wp.hit(row, c0, c, HitAction::Input(Input::Char((b'1' + k as u8) as char)));
                    if k + 1 < items.len() {
                        c = g.text(c, row, "; ", st);
                    }
                }
                let c = g.text(c, row, ": ", st);
                g.text(c, row, "0", wp.strong());
                cursor = Some((c, row));
            }
            Mode::Menu => {
                let items = ["~Perform Action", "~View", "~Keys", "~Select", "~Action", "~Order", "~Type"];
                let mut c = 0;
                for (k, it) in items.iter().enumerate() {
                    let c0 = c;
                    c = g.text(c, row, &format!("{} ", k + 1), hi);
                    c = g.text_mn(c, row, it, st, hi);
                    wp.hit(row, c0, c, HitAction::Input(Input::Char((b'1' + k as u8) as char)));
                    if k + 1 < items.len() {
                        c = g.text(c, row, "; ", st);
                    }
                }
                let c = g.text(c, row, ": ", st);
                g.text(c, row, "0", wp.strong());
                cursor = Some((c, row));
            }
        }
        g.cursor = cursor;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(s: &str) -> Vec<El> {
        Document::from_text(s).els
    }
    fn text(v: &[El]) -> String {
        let mut d = Document::new();
        d.els = v.to_vec();
        d.plain_text(0, d.len())
    }

    #[test]
    fn german_order() {
        let mut d = SortDef::new(RecType::Line);
        let s = sort_els(&lines("Zander\nÖl\nStraße\nApfel\nÄrger\nStrasse\nober\nAdler\nmüde\nMuster\n"), &d).unwrap();
        assert_eq!(text(&s), "Adler\nApfel\nÄrger\nmüde\nMuster\nober\nÖl\nStrasse\nStraße\nZander\n");
        d.descending = true;
        let s = sort_els(&lines("b\na\nc"), &d).unwrap();
        assert_eq!(text(&s), "c\nb\na");
    }

    #[test]
    fn numeric_fields_words_select() {
        let mut d = SortDef::new(RecType::Line);
        d.keys = vec![Key { numeric: true, field: 2, line: 1, word: 1, against: false }];
        let s = sort_els(&lines("x\t100\ny\t9\nz\t-3\nw\t1.234,5\n"), &d).unwrap();
        assert_eq!(text(&s), "z\t-3\ny\t9\nx\t100\nw\t1.234,5\n");
        // last word of field 1 (surname), select
        d.keys = vec![Key { numeric: false, field: 1, line: 1, word: -1, against: false }];
        d.select = "key1<>Weber".into();
        let s = sort_els(&lines("Hans Weber\nAnna Zorn\nKarl Ähm\n"), &d).unwrap();
        assert_eq!(text(&s), "Karl Ähm\nAnna Zorn\n");
        d.select = "keyg=anna + key1=weber".into();
        let s = sort_els(&lines("Hans Weber\nAnna Zorn\nKarl Ähm\n"), &d).unwrap();
        assert_eq!(text(&s), "Hans Weber\nAnna Zorn\n");
        assert!(parse_select("key1 = ").is_err());
        assert_eq!(parse_number("(1.234,50)"), Some(-1234.5));
        assert_eq!(parse_number("1,234.50"), Some(1234.5));
    }

    #[test]
    fn paragraphs_merge_table() {
        let d = SortDef::new(RecType::Para);
        let s = sort_els(&lines("Zweiter\nAbsatz\n\nErster\n\n\nDritter"), &d).unwrap();
        assert_eq!(text(&s), "Dritter\n\nErster\n\n\nZweiter\nAbsatz");
        // merge records
        let m = |s: &str| El::Code(Code::Merge(s.into()));
        let mut els = vec![];
        for (a, b) in [("Weiß", "3"), ("Bauer", "1")] {
            els.extend(lines(a));
            els.push(m("END FIELD"));
            els.push(El::Code(Code::HRt));
            els.extend(lines(b));
            els.push(m("END FIELD"));
            els.push(El::Code(Code::HRt));
            els.push(m("END RECORD"));
            els.push(El::Code(Code::HPg));
        }
        let mut d = SortDef::new(RecType::Merge);
        let s = sort_els(&els, &d).unwrap();
        assert!(text(&s).starts_with("Bauer\n1\n"), "{:?}", text(&s));
        d.keys = vec![Key { numeric: true, field: 2, line: 1, word: 1, against: false }];
        d.descending = true;
        let s = sort_els(&els, &d).unwrap();
        assert!(text(&s).starts_with("Weiß"));
        // table rows by cell 2
        let mut t = crate::tables::new_table(2, 3, 7200);
        let vals = ["c", "3", "a", "1", "b", "2"];
        let mut k = 0;
        let mut i = 0;
        while i < t.len() {
            if t[i] == El::Code(Code::Cell) {
                t.insert(i + 1, El::Ch(vals[k].chars().next().unwrap()));
                k += 1;
            }
            i += 1;
        }
        let tb = crate::tables::parse(&t, 0).unwrap();
        let rows = &t[tb.row_codes[0]..tb.off];
        let d = SortDef { kind: RecType::Table, keys: vec![Key { numeric: true, field: 2, line: 1, word: 1, against: false }], ..SortDef::new(RecType::Table) };
        let s = sort_els(rows, &d).unwrap();
        let txt: String = s.iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect();
        assert_eq!(txt, "a1b2c3");
    }

    #[test]
    fn case_first() {
        let mut d = SortDef::new(RecType::Line);
        let l = lines("Banana\napple\nApple\nbanana\n");
        assert_eq!(text(&sort_els(&l, &d).unwrap()), "apple\nApple\nbanana\nBanana\n");
        d.case = 1;
        assert_eq!(text(&sort_els(&l, &d).unwrap()), "Apple\napple\nBanana\nbanana\n");
        // ignoring the case keeps the order of the text
        d.case = 2;
        assert_eq!(text(&sort_els(&l, &d).unwrap()), "apple\nApple\nBanana\nbanana\n");
    }

    /// Parallel columns: groups of a name and a number.
    fn columns(rows: &[(&str, &str)]) -> Vec<El> {
        let mut v = vec![El::Code(Code::ColDef { kind: ColKind::Parallel, cols: vec![(1200, 4200), (4800, 9000)] })];
        for (k, (a, b)) in rows.iter().enumerate() {
            if k > 0 {
                v.push(El::Code(Code::HRt));
            }
            v.push(El::Code(Code::ColOn));
            v.extend(lines(a));
            v.push(El::Code(Code::HPg));
            v.extend(lines(b));
            v.push(El::Code(Code::ColOff));
        }
        v.extend(lines("\nafter"));
        v
    }

    #[test]
    fn parallel_columns_are_records() {
        let els = columns(&[("Zorn", "2"), ("Adler\nKarl", "3"), ("Mann", "1")]);
        // the cursor in any column of any group finds the whole run
        let at = |s: &str| els.iter().position(|e| *e == El::Ch(s.chars().next().unwrap())).unwrap();
        let (a, b) = column_rows(&els, at("M")).unwrap();
        assert_eq!((a, b), (1, els.len() - 6));
        assert_eq!(column_rows(&els, at("3")), Some((a, b)));
        assert_eq!(column_rows(&els, 0), None);
        assert_eq!(column_rows(&els, els.len() - 1), None);
        let mut d = SortDef::new(RecType::Columns);
        let out = |d: &SortDef| {
            let mut all = els.clone();
            let s = sort_els(&els[a..b], d).unwrap();
            all.splice(a..b, s);
            all
        };
        let text = |v: &[El]| text(v).replace('\u{c}', "|");
        let s = out(&d);
        assert_eq!(text(&s), "Adler\nKarl|3\nMann|1\nZorn|2\nafter");
        assert_eq!(s.iter().filter(|e| **e == El::Code(Code::ColOn)).count(), 3);
        assert_eq!(s.iter().filter(|e| **e == El::Code(Code::ColOff)).count(), 3);
        // column 2, numbers; line 2 of column 1
        d.keys = vec![Key { numeric: true, field: 2, line: 1, word: 1, against: false }];
        assert_eq!(text(&out(&d)), "Mann|1\nZorn|2\nAdler\nKarl|3\nafter");
        d.keys = vec![Key { numeric: false, field: 1, line: 2, word: 1, against: false }];
        d.descending = true;
        assert!(text(&out(&d)).starts_with("Adler"));
        d.descending = false;
        d.select = "key1=Karl".into();
        d.select_only = true;
        assert_eq!(text(&out(&d)), "Adler\nKarl|3\nafter");
    }
}
