//! Macros of 6.x in compiled form only (the real program can store a
//! macro without its text): the token stream decoded back to source text,
//! which is then compiled and played as any other macro.
//!
//! The compiled form is prefix packet 0x0A of the macro file: "PCUS", a
//! word, then records (length in bytes, words).  It is the code of a stack
//! machine: values are pushed (numbers, measurements, texts, variables,
//! system variables), operators combine them, statements take them.
//! Jumps name a label whose address is in packet 0x13 (or carry the
//! address itself when it is behind them).  What was learnt from macros
//! compiled by the real 6.2 (test-out/wp62, kd.py) is in the tables here
//! and in `mac6_ids`.
//!
//! The decoded text is flat: every jump becomes `GO` to a `LABEL` at its
//! address (`IF(NOT(…)) GO(…) ENDIF` for a conditional one), so loops and
//! IF blocks need not be rebuilt.  What cannot be decoded stops the
//! decoding with a message that names it; a product command this program
//! does not have is decoded and stops the macro when it is reached, named
//! ("Macro command … is not available").

use std::collections::{BTreeSet, HashMap};

fn rd16(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*d.get(o)?, *d.get(o + 1)?]))
}

fn rd32(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes([*d.get(o)?, *d.get(o + 1)?, *d.get(o + 2)?, *d.get(o + 3)?]))
}

/// The prefix packets of a 6.x file: (type, bytes).
fn packets(d: &[u8]) -> Vec<(u8, &[u8])> {
    let n = rd16(d, 18).unwrap_or(0) as usize;
    let mut out = Vec::new();
    for k in 1..n {
        let e = 16 + 14 * k;
        let Some(ent) = d.get(e..e + 14) else { break };
        let size = u32::from_le_bytes([ent[6], ent[7], ent[8], ent[9]]) as usize;
        let off = u32::from_le_bytes([ent[10], ent[11], ent[12], ent[13]]) as usize;
        if let (t @ 1.., Some(p)) = (ent[1], d.get(off..off.saturating_add(size))) {
            out.push((t, p));
        }
    }
    out
}

/// The records of the token stream: (address, words).
fn records(t: &[u8]) -> Result<Vec<(usize, Vec<u16>)>, String> {
    if t.get(..4) != Some(b"PCUS") {
        return Err("its compiled form is of an unknown kind".into());
    }
    let mut out = Vec::new();
    let mut i = 8;
    while i + 2 <= t.len() {
        let n = rd16(t, i).unwrap_or(0) as usize;
        let body = t.get(i + 2..i + 2 + n).ok_or("its compiled form is damaged")?;
        out.push((i, body.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()));
        i += 2 + n;
    }
    Ok(out)
}

/// A part of the label table (packet 0x13): the main body, then each
/// PROCEDURE or FUNCTION in the order of the file.
struct Section {
    name: Vec<u16>,
    labels: HashMap<Vec<u16>, usize>,
}

/// The label table: sections of a word (count of records), a word, the
/// name; then records of 72 bytes: the label (32 words), a word, the
/// address.  A record without a name marks the end of the section.
fn sections(p: &[u8]) -> Vec<Section> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(n) = rd16(p, pos).filter(|&n| n > 0) {
        let mut q = pos + 4;
        let mut name = Vec::new();
        while let Some(c) = rd16(p, q) {
            q += 2;
            if c == 0 {
                break;
            }
            name.push(c);
        }
        let mut labels = HashMap::new();
        for k in 0..n as usize {
            let r = q + 72 * k;
            let Some(l) = p.get(r..r + 64) else { break };
            let l: Vec<u16> = l.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&w| w != 0).collect();
            if let (false, Some(a)) = (l.is_empty(), rd32(p, r + 66)) {
                labels.entry(upper(&l)).or_insert(a as usize);
            }
        }
        out.push(Section { name, labels });
        pos = q + 72 * n as usize;
    }
    out
}

/// A label as the table keys it: the case of its letters does not count.
fn upper(w: &[u16]) -> Vec<u16> {
    w.iter().map(|&c| if (0x61..=0x7A).contains(&c) { c - 0x20 } else { c }).collect()
}

/// A text of the compiled form: a word below 256 is that character, any
/// other is a character of the WordPerfect sets (set, number).
fn text(w: &[u16]) -> String {
    w.iter().copied().take_while(|&c| c != 0).map(|c| if c < 0x100 { char::from(c as u8).to_string() } else { crate::wpchars::wp_to_string((c >> 8) as u8, c & 0xFF) }).collect()
}

/// Binary operators: token, text.
const BINARY: [(u16, &str); 20] = [
    (0x01, "+"),
    (0x42, "-"),
    (0x20, "*"),
    (0x10, "/"),
    (0x1F, "%"),
    (0x401E, " DIV "),
    (0x1C, "<"),
    (0x1D, "<="),
    (0x19, ">"),
    (0x1A, ">="),
    (0x21, "<>"),
    (0x13, "="),
    (0x4022, "&"),
    (0x4021, "|"),
    (0x4027, "^"),
    (0x4026, "<<"),
    (0x4025, ">>"),
    (0x02, " AND "),
    (0x2A, " OR "),
    (0x45, " XOR "),
];

/// Built-in functions: token, name, number of values.
const FUNCS: [(u16, &str, usize); 16] = [
    (0x4F, "UNITSTR", 2),
    (0x3E, "STRLEN", 1),
    (0x40, "SUBSTR", 3),
    (0x41, "STRPOS", 2),
    (0x4E, "NTOC", 1),
    (0x4D, "CTON", 1),
    (0x4B, "TOUPPER", 1),
    (0x4C, "TOLOWER", 1),
    (0x1B, "INTEGER", 1),
    (0x14, "EXISTS", 1),
    (0x16, "FRACTION", 1),
    (0x3F, "STRNUM", 1),
    (0x50, "STRUNIT", 1),
    (0x22, "NUMSTR", 3),
    (0x4019, "INDIRECT", 1),
    (0x4012, "SHELLVARIABLE", 1),
];

/// Commands of the language: token, name, number of values they take
/// (COUNTED: the number pushed after them).
const LANG: [(u16, &str, usize); 40] = [
    (0x400E, "DISCARD", 1),
    (0x06, "BEEP", 0),
    (0x0D, "CANCEL", 1),
    (0x0E, "CHAIN", 1),
    (0x17, "GLOBAL", 1),
    (0x2C, "PERSIST", 1),
    (0x3A, "NEST", 1),
    (0x3B, "SPEED", 1),
    (0x43, "USE", 1),
    (0x44, "WAIT", 1),
    (0x47, "STEP", 1),
    (0x4A, "NOTFOUND", 1),
    (0x51, "DEFAULTUNITS", 1),
    (0x4000, "GETNUMBER", 3),
    (0x4001, "GETUNITS", 3),
    (0x4002, "GETSTRING", 4),
    (0x4004, "DLGCREATE", 7),
    (0x4005, "DLGCONTROL", 8),
    (0x4006, "DLGEND", 0),
    (0x4007, "DLGINPUT", 1),
    (0x4008, "DISPLAY", 1),
    // (CHAR's prompt is a PROMPT before it)
    (0x4009, "CHAR", 1),
    (0x400A, "LOOK", 1),
    (0x400B, "STATUSPROMPT", 1),
    (0x400C, "SHELLMACRO", 1),
    (0x400D, "PROMPT", 1),
    (0x4011, "SHELLASSIGN", 2),
    (0x4013, "SAVESTATE", 0),
    (0x4014, "SHOWTEXT", 2),
    (0x4015, "SHOWPOSITION", 3),
    (0x4016, "SHOWCODE", COUNTED),
    (0x4017, "SHOWATTRON", COUNTED),
    (0x4018, "SHOWATTROFF", COUNTED),
    (0x401A, "VARERRCHK", 1),
    (0x401C, "ERROR", 1),
    (0x401F, "PERSISTALL", 0),
    (0x4020, "SHOWCOLOR", 2),
    (0x4024, "PRESSKEY", 1),
    (0x4028, "RUNUNATTENDED", 1),
    (0x03, "ASSERT", 1),
];

const COUNTED: usize = usize::MAX;

/// The commands whose first value is the name of a variable.
const NAMES_FIRST: [&str; 10] = ["DISCARD", "DLGCREATE", "CHAR", "LOOK", "GETNUMBER", "GETUNITS", "GETSTRING", "SHELLASSIGN", "GLOBAL", "PERSIST"];

#[derive(Clone, Debug)]
enum Item {
    /// an expression (as source text)
    E(String),
    /// a text constant (also the name of a variable to assign to)
    Str(String),
    /// a parameter left out
    Omitted,
    /// the start and the end of the values of a repeated parameter
    List,
    ListEnd,
}

impl Item {
    fn src(&self) -> String {
        match self {
            Item::E(s) => s.clone(),
            Item::Str(s) => format!("\"{}\"", s.replace('"', "\"\"")),
            Item::Omitted | Item::List | Item::ListEnd => String::new(),
        }
    }
    /// As the name of a variable (ASSIGN, a parameter that names one).
    fn name(&self) -> String {
        match self {
            Item::Str(s) => s.clone(),
            other => other.src(),
        }
    }
}

fn num_text(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{}", v as i64) } else { format!("{v}") }
}

/// The parameters of a call: the items, a repeated parameter's values
/// spread out, left-out ones at the end dropped.
fn args_text(items: Vec<Item>) -> String {
    let mut v: Vec<String> = Vec::new();
    for it in items {
        match it {
            Item::List | Item::ListEnd => {}
            it => v.push(it.src()),
        }
    }
    while v.last().is_some_and(|s| s.is_empty()) {
        v.pop();
    }
    v.join(";")
}

fn pop(st: &mut Vec<Item>) -> Item {
    st.pop().unwrap_or(Item::Omitted)
}

/// The most values one instruction takes; a larger count is a damaged file.
const MAX_VALUES: usize = 4096;

/// The last `n` values, the missing ones left out; `None` for a count no
/// real macro has.
fn popn(st: &mut Vec<Item>, n: usize) -> Option<Vec<Item>> {
    if n > MAX_VALUES {
        return None;
    }
    let k = st.len().saturating_sub(n);
    let v = st.split_off(k);
    Some(std::iter::repeat_n(Item::Omitted, n - v.len()).chain(v).collect())
}

/// Where in the macro's (absent) source a record was: its line, if known.
fn at_line(n: u16) -> String {
    if n > 0 { format!(" (line {n} of its source)") } else { String::new() }
}

/// The longest decoded text accepted (real macros are far below).
const MAX_TEXT: usize = 8 << 20;

fn damaged(op: u16, line: u16) -> String {
    format!("its compiled form is damaged (instruction {op:04X}){}", at_line(line))
}

/// The source of a 6.x macro file that holds only the compiled form.
pub fn decompile(d: &[u8]) -> Result<String, String> {
    let ps = packets(d);
    let tokens = ps.iter().find(|p| p.0 == 0x0A).map(|p| p.1).ok_or("it has neither its text nor a compiled form")?;
    let secs = ps.iter().find(|p| p.0 == 0x13).map(|p| sections(p.1)).unwrap_or_default();
    let recs = records(tokens)?;
    // the section of every record: the main body up to its end (0x12),
    // then one PROCEDURE or FUNCTION after another
    let mut sec_of = Vec::with_capacity(recs.len());
    let mut k = 0;
    for (_, w) in &recs {
        sec_of.push(k);
        if w.first() == Some(&0x12) {
            k += 1;
        }
    }
    let no_labels = HashMap::new();
    let labels_of = |k: usize| secs.get(k).map_or(&no_labels, |s| &s.labels);
    // the address of a jump: in the record, or by its label
    let target = |w: &[u16], k: usize| -> Result<usize, String> {
        let a = (w.get(1).copied().unwrap_or(0xFFFF) as u32) | ((w.get(2).copied().unwrap_or(0xFFFF) as u32) << 16);
        if a != 0xFFFF_FFFF {
            return Ok(a as usize);
        }
        let name: Vec<u16> = w.get(3..).unwrap_or(&[]).iter().copied().take_while(|&c| c != 0).collect();
        labels_of(k).get(&upper(&name)).copied().ok_or_else(|| format!("a jump to {} has no address", text(&name)))
    };
    // a call: (name, number of values, a FUNCTION)
    let call = |w: &[u16]| -> (Vec<u16>, usize, bool) {
        let name: Vec<u16> = w.get(1..).unwrap_or(&[]).iter().copied().take_while(|&c| c != 0).collect();
        let n = w.get(name.len() + 2).copied().unwrap_or(0);
        (name, (n & 0x7FFF) as usize, n & 0x8000 != 0)
    };
    // FOREACH: the record that takes the next item (0x15, the loop's
    // number, the count of items); the labels of the loop are named by
    // its number: with (k, '-') behind it the assignment of item k, with
    // "-E" the end
    let foreach = |id: u16, n: usize, k: usize| -> Option<(Vec<usize>, usize)> {
        let ls = labels_of(k);
        if n > MAX_VALUES {
            return None;
        }
        let items = (1..=n).map(|i| ls.get(&[1, id, i as u16, 0x2D][..]).copied()).collect::<Option<Vec<_>>>()?;
        Some((items, *ls.get(&[1, id, 0x2D, 0x45][..])?))
    };
    // ONCANCEL CALL (and the others) of a PROCEDURE: its name (the
    // record may carry the PROCEDURE's address as well)
    let is_proc = |w: &[u16], k: usize| {
        let name = upper(&w.get(3..).unwrap_or(&[]).iter().copied().take_while(|&c| c != 0).collect::<Vec<_>>());
        !name.is_empty() && !labels_of(k).contains_key(&name) && secs.iter().skip(1).any(|s| upper(&s.name) == name)
    };
    let mut targets = BTreeSet::new();
    let mut funcs = BTreeSet::new();
    for (i, (_, w)) in recs.iter().enumerate() {
        match w.first() {
            // (ONCANCEL and the others without a label: no name)
            Some(0x24 | 0x26 | 0x28) if w.get(3).is_none_or(|&c| c == 0) => {}
            Some(0x07 | 0x08 | 0x09 | 0x18 | 0x24 | 0x26 | 0x28) => {
                targets.insert(target(w, sec_of[i])?);
            }
            // ONCANCEL CALL and the others: a label, or a PROCEDURE by name
            Some(0x25 | 0x27 | 0x29) if !is_proc(w, sec_of[i]) => {
                if let Ok(t) = target(w, sec_of[i]) {
                    targets.insert(t);
                }
            }
            Some(0x15) if w.get(2) != Some(&0xFFFF) => {
                let (items, end) = foreach(w.get(1).copied().unwrap_or(0), w.get(2).copied().unwrap_or(0) as usize, sec_of[i]).ok_or("its FOREACH loop has no labels")?;
                targets.extend(items);
                targets.insert(end);
            }
            Some(0x0C) => {
                let (name, n, f) = call(w);
                if f {
                    funcs.insert(name.clone());
                }
                if let (0, Some(&a)) = (n, labels_of(sec_of[i]).get(&upper(&name))) {
                    targets.insert(a);
                }
            }
            _ => {}
        }
    }
    let label = |a: usize| format!("Lx{a:X}");
    // the line of the source the compiled form was made from (0x3D)
    let mut line = 0;
    let mut out = Out::default();
    let mut st: Vec<Item> = Vec::new();
    // the PROCEDURE or FUNCTION begun: its name, its parameters (bound
    // last first), a FUNCTION
    let mut head: Option<(String, Vec<String>, bool)> = None;
    let mut func = false;
    for (i, (addr, w)) in recs.iter().enumerate() {
        let sec = sec_of[i];
        let op = w.first().copied().unwrap_or(0x3D);
        if let Some((name, params, f)) = head.take_if(|_| !matches!(op, 0x49 | 0x3C | 0x05)) {
            let params: Vec<String> = params.into_iter().rev().collect();
            out.put(line, &format!("{}({})\n", if f { "FUNCTION " } else { "PROCEDURE " }.to_string() + &name, params.join(";")));
        }
        if targets.contains(addr) {
            out.put(line, &format!("LABEL({})\n", label(*addr)));
        }
        if w.is_empty() {
            continue;
        }
        // a value or a text grown beyond any real macro (a crafted file): stop
        if out.text.len() > MAX_TEXT || st.len() > MAX_VALUES * 4 || st.last().is_some_and(|it| it.src().len() > MAX_TEXT / 16) {
            return Err(damaged(op, line));
        }
        let arg = |k: usize| w.get(k).copied().unwrap_or(0);
        if let Some((_, o)) = BINARY.iter().find(|b| b.0 == op) {
            let b = pop(&mut st).src();
            let a = pop(&mut st).src();
            st.push(Item::E(format!("({a}{o}{b})")));
            continue;
        }
        if let Some((_, f, n)) = FUNCS.iter().find(|b| b.0 == op) {
            let mut a = popn(&mut st, *n).ok_or_else(|| damaged(op, line))?;
            // EXISTS takes the name of a variable
            if *f == "EXISTS" {
                a = a.iter().map(|i| Item::E(i.name())).collect();
            }
            st.push(Item::E(format!("{f}({})", args_text(a))));
            continue;
        }
        if let Some(&(_, c, n)) = LANG.iter().find(|b| b.0 == op) {
            let n = if n == COUNTED { pop(&mut st).src().parse().map_err(|_| damaged(op, line))? } else { n };
            let mut a = popn(&mut st, n).ok_or_else(|| damaged(op, line))?;
            if NAMES_FIRST.contains(&c) {
                if let Some(first) = a.first_mut() {
                    *first = Item::E(first.name());
                }
            }
            let a = args_text(a);
            out.put(line, &if n == 0 { format!("{c}\n") } else { format!("{c}({a})\n") });
            continue;
        }
        match op {
            // the line of the source
            0x3D => line = arg(1),
            0x32 => st.push(match arg(1) {
                0xFFFF => Item::Omitted,
                v => Item::E((v as i16).to_string()),
            }),
            0x31 => {
                let b: Vec<u8> = w.get(1..5).ok_or_else(|| damaged(op, line))?.iter().flat_map(|x| x.to_le_bytes()).collect();
                let v = f64::from_le_bytes(b.try_into().map_err(|_| damaged(op, line))?);
                st.push(Item::E(num_text(v)));
            }
            0x35 => st.push(Item::E(format!("{}w", arg(1)))),
            0x33 => st.push(Item::Str(text(w.get(1..).unwrap_or(&[])))),
            0x34 => st.push(Item::E(text(w.get(1..).unwrap_or(&[])))),
            0x36 => st.push(Item::E(match crate::mac6_ids::sysvar(arg(1)) {
                Some(n) => format!("?{n}"),
                None => return Err(format!("it uses system variable number {}, unknown here", arg(1))),
            })),
            // a parameter left out (0x46: a command without its parentheses)
            0x2F | 0x46 => st.push(Item::Omitted),
            // the type of the value before; the values of a repeated parameter
            0x30 => match arg(1) & 0xFF {
                0x0A => st.push(Item::List),
                0x0B => st.push(Item::ListEnd),
                _ => {}
            },
            // an element of an array: to assign to, or its value
            0x0A | 0x0B => {
                let idx = popn(&mut st, arg(1) as usize).ok_or_else(|| damaged(op, line))?.iter().map(|i| i.src()).collect::<Vec<_>>().join(";");
                let name = pop(&mut st).name();
                st.push(Item::E(format!("{name}[{idx}]")));
            }
            0x23 => {
                let a = pop(&mut st).src();
                st.push(Item::E(format!("(-{a})")));
            }
            0x38 => {
                let a = pop(&mut st).src();
                st.push(Item::E(format!("(NOT {a})")));
            }
            0x4023 => {
                let a = pop(&mut st).src();
                st.push(Item::E(format!("(~{a})")));
            }
            0x04 => {
                let v = pop(&mut st).src();
                let t = pop(&mut st).name();
                out.put(line, &format!("{t}:={v}\n"));
            }
            0x2E => {
                let (n, id) = (arg(1) as usize, arg(2));
                let a = args_text(popn(&mut st, n).ok_or_else(|| damaged(op, line))?);
                let Some(c) = crate::mac6_ids::name(id) else { return Err(format!("it uses product command number {id}, unknown here{}", at_line(line))) };
                out.put(line, &if a.is_empty() { format!("{c}\n") } else { format!("{c}({a})\n") });
            }
            0x07 | 0x18 => out.put(line, &format!("GO({})\n", label(target(w, sec)?))),
            0x08 | 0x09 => {
                let c = pop(&mut st).src();
                let c = if op == 0x08 { format!("NOT({c})") } else { c };
                out.put(line, &format!("IF({c})\nGO({})\nENDIF\n", label(target(w, sec)?)));
            }
            0x24 | 0x26 | 0x28 if w.get(3).is_none_or(|&c| c == 0) => out.put(line, ["ONCANCEL()\n", "ONERROR()\n", "ONNOTFOUND()\n"][(op as usize - 0x24) / 2]),
            0x24 => out.put(line, &format!("ONCANCEL({})\n", label(target(w, sec)?))),
            0x26 => out.put(line, &format!("ONERROR({})\n", label(target(w, sec)?))),
            0x28 => out.put(line, &format!("ONNOTFOUND({})\n", label(target(w, sec)?))),
            0x25 | 0x27 | 0x29 => {
                let name = text(w.get(3..).unwrap_or(&[]));
                let to = if is_proc(w, sec) { name } else { target(w, sec).map(label).unwrap_or(name) };
                let c = ["ONCANCEL", "ONERROR", "ONNOTFOUND"][(op as usize - 0x25) / 2];
                out.put(line, &format!("{c} CALL({to})\n"));
            }
            // PAUSE, or PAUSECOMMAND with the number of its command
            0x401D => match arg(1) {
                0 => out.put(line, "PAUSE\n"),
                n => out.put(line, &format!("PAUSECOMMAND({})\n", crate::mac6_ids::name(n).ok_or_else(|| format!("its PAUSECOMMAND names command number {n}, unknown here"))?)),
            },
            // PAUSEKEY, PAUSESET: the number of a key's command
            0x2B | 0x4010 => {
                let n = arg(1);
                let k = crate::mac6_ids::name(n).ok_or_else(|| format!("its PAUSEKEY names key number {n}, unknown here"))?;
                out.put(line, &format!("{}({k})\n", if op == 0x2B { "PAUSEKEY" } else { "PAUSESET" }));
            }
            // MENULIST: the variable, the items, their count, the title, the place
            0x4003 => {
                let place = popn(&mut st, 2).unwrap_or_default();
                let title = pop(&mut st);
                let n: usize = pop(&mut st).src().parse().map_err(|_| damaged(op, line))?;
                let items = args_text(popn(&mut st, n).ok_or_else(|| damaged(op, line))?);
                let var = pop(&mut st).name();
                let title = match title {
                    Item::Str(t) if t.is_empty() => Item::Omitted,
                    t => t,
                };
                let rest = args_text([vec![title], place].concat());
                out.put(line, &format!("MENULIST({var};{{{items}}}{}{rest})\n", if rest.is_empty() { "" } else { ";" }));
            }
            // FOREACH: its counter set to 0, then the next item (or the end)
            0x15 => {
                let v = format!("LxFE{}", arg(1));
                match arg(2) {
                    0xFFFF => out.put(line, &format!("{v}:=0\n")),
                    n => {
                        let (items, end) = foreach(arg(1), n as usize, sec).ok_or("its FOREACH loop has no labels")?;
                        out.put(line, &format!("{v}:={v}+1\nIF({v}>{n})\nGO({})\nENDIF\n", label(end)));
                        for (k, a) in items.iter().enumerate() {
                            out.put(line, &format!("IF({v}={})\nGO({})\nENDIF\n", k + 1, label(*a)));
                        }
                    }
                }
            }
            // a subroutine (CALL) by its label, or a PROCEDURE or FUNCTION
            // (of this file or of one in USE: the text pushed first)
            0x0C => {
                let (name, n, f) = call(w);
                let _file = pop(&mut st);
                match (n, f, labels_of(sec).get(&upper(&name))) {
                    (0, false, Some(&a)) => out.put(line, &format!("CALL({})\n", label(a))),
                    _ => {
                        let a = args_text(popn(&mut st, n).ok_or_else(|| damaged(op, line))?);
                        let c = format!("{}({a})", text(&name));
                        if f {
                            st.push(Item::E(c));
                        } else {
                            out.put(line, &(c + "\n"));
                        }
                    }
                }
            }
            0x39 => match (func, st.pop()) {
                (true, Some(v)) => out.put(line, &format!("RETURN({})\n", v.src())),
                _ => out.put(line, "RETURN\n"),
            },
            0x37 => out.put(line, "QUIT\n"),
            // the end of the main body, of a PROCEDURE, of a FUNCTION
            0x12 => {
                out.put(line, match (sec, func) {
                    (0, _) => "QUIT\n",
                    (_, false) => "ENDPROC\n",
                    (_, true) => "ENDFUNC\n",
                });
                st.clear();
                if let Some(s) = secs.get(sec + 1) {
                    func = funcs.contains(&s.name);
                    head = Some((text(&s.name), Vec::new(), func));
                }
            }
            // the parameters of a PROCEDURE or FUNCTION, the last first;
            // 0x3C: by reference
            0x49 => match &mut head {
                Some(h) => h.1.push(text(w.get(1..).unwrap_or(&[]))),
                None => return Err(damaged(op, line)),
            },
            0x3C => match head.as_mut().and_then(|h| h.1.last_mut()) {
                Some(p) => p.insert(0, '&'),
                // a variable passed by reference to a PROCEDURE
                None => {
                    let v = pop(&mut st).name();
                    st.push(Item::E(format!("&{v}")));
                }
            },
            0x05 => {}
            // FORNEXT: is the variable still within the stop value?
            0x52 => {
                let step = pop(&mut st).src();
                let stop = pop(&mut st).src();
                let var = pop(&mut st).src();
                st.push(Item::E(format!("((({step})>=0 AND {var}<={stop}) OR (({step})<0 AND {var}>={stop}))")));
            }
            0x48 => {
                let v = pop(&mut st).name();
                out.put(line, &format!("LOCAL({v})\n"));
            }
            op => return Err(format!("it uses an instruction ({op:04X}) that is not decoded{}", at_line(line))),
        }
    }
    Ok(out.text + "\n")
}

/// The decoded text, each statement on the line of the source it was
/// compiled from (so that a message names the line the author knows);
/// where the lines go back (a loop's end, a jump) on the line before.
#[derive(Default)]
struct Out {
    text: String,
    line: u16,
}

impl Out {
    fn put(&mut self, at: u16, s: &str) {
        if self.line == 0 {
            self.line = 1;
        }
        if at > self.line {
            self.text.extend(std::iter::repeat_n('\n', (at - self.line) as usize));
            self.line = at;
        } else if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push(' ');
        }
        // the statements of one record on one line (not inside a text)
        let mut quoted = false;
        for c in s.trim_end_matches('\n').chars() {
            if c == '"' {
                quoted = !quoted;
            }
            self.text.push(if c == '\n' && !quoted { ' ' } else { c });
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A macro file of 6.x with only the compiled form: these records,
    /// these labels (name, address).
    pub(crate) fn compiled(recs: &[&[u16]], labels: &[(&str, u32)]) -> Vec<u8> {
        let mut t = b"PCUS".to_vec();
        t.extend_from_slice(&3u32.to_le_bytes());
        for r in recs {
            t.extend_from_slice(&((r.len() * 2) as u16).to_le_bytes());
            for w in *r {
                t.extend_from_slice(&w.to_le_bytes());
            }
        }
        let mut l = (labels.len() as u16).to_le_bytes().to_vec();
        l.extend_from_slice(&[4, 0, 0x41, 0, 0, 0]);
        for (n, a) in labels {
            let mut name: Vec<u8> = n.encode_utf16().flat_map(|w| w.to_le_bytes()).collect();
            name.resize(64, 0);
            l.extend(name);
            l.extend_from_slice(&[3, 0x0C]);
            l.extend_from_slice(&a.to_le_bytes());
            l.extend_from_slice(&[0, 0]);
        }
        let packets: [(u8, &[u8]); 2] = [(0x0A, &t), (0x13, &l)];
        let mut off = 16 + 14 * 3;
        let mut out = b"\xFFWPC".to_vec();
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&[1, 0x48, 2, 1, 0, 0, 0, 0, 2, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for (ty, p) in &packets {
            out.extend_from_slice(&[8, *ty, 1, 0, 0, 0]);
            out.extend_from_slice(&(p.len() as u32).to_le_bytes());
            out.extend_from_slice(&(off as u32).to_le_bytes());
            off += p.len();
        }
        for (_, p) in &packets {
            out.extend_from_slice(p);
        }
        let len = out.len() as u32;
        out[4..8].copy_from_slice(&len.to_le_bytes());
        out
    }

    fn s(op: u16, t: &str) -> Vec<u16> {
        std::iter::once(op).chain(t.encode_utf16()).chain([0]).collect()
    }

    #[test]
    fn statements_values_and_operators() {
        let d = compiled(
            &[
                &[0x3D, 1],
                &[0x32, 0],
                &[0x401C],
                // Type("abc") as 6.2 compiles it
                &[0x30, 0xFF0A],
                &s(0x33, "abc"),
                &[0x30, 0xFF08],
                &[0x30, 0x10B],
                &[0x2E, 3, 0xAA],
                // x := x * 2 + 1.25
                &s(0x33, "x"),
                &s(0x34, "x"),
                &[0x32, 2],
                &[0x20],
                &[0x31, 0, 0, 0, 0x3FF4],
                &[0x01],
                &[0x04],
                // MarginLeft(1"), Justification(Full!)
                &[0x35, 1200],
                &[0x30, 0xFF07],
                &[0x2E, 1, 0xA6],
                &[0x32, 1],
                &[0x30, 0x501],
                &[0x2E, 1, 0xA8],
                &[0x12],
            ],
            &[],
        );
        assert_eq!(crate::mac6::kind_of(&d), crate::mac6::Kind::Compiled);
        let src = decompile(&d).unwrap();
        assert_eq!(src, "ERROR(0) Type(\"abc\") x:=((x*2)+1.25) MarginLeft(1200w) Justification(1) QUIT\n");
        assert!(crate::mac6::compile(&src, &|_| None).is_ok());
    }

    #[test]
    fn jumps_become_labels() {
        // IF(x=1) PosLineEnd ENDIF, the label of the IF in the table
        // (records at 8, 14, 22, 28, 32, 46, 54, 68)
        let d = compiled(
            &[&[0x3D, 1], &s(0x34, "x"), &[0x32, 1], &[0x13], &[0x08, 0xFFFF, 0xFFFF, 1, 2, 0], &[0x2E, 0, 0x55], &[0x07, 0xFFFF, 0xFFFF, 1, 1, 0], &[0x12]],
            &[("\u{1}\u{2}", 68), ("\u{1}\u{1}", 68)],
        );
        let src = decompile(&d).unwrap();
        assert_eq!(src, "IF(NOT((x=1))) GO(Lx44) ENDIF PosLineEnd GO(Lx44) LABEL(Lx44) QUIT\n");
        assert!(crate::mac6::compile(&src, &|_| None).is_ok());
        // a jump back carries its address
        let d = compiled(&[&[0x3D, 1], &[0x2E, 0, 0x55], &[0x07, 8, 0, 1, 5, 0], &[0x12]], &[]);
        assert_eq!(decompile(&d).unwrap(), "LABEL(Lx8) PosLineEnd GO(Lx8) QUIT\n");
    }

    #[test]
    fn procedures_and_functions() {
        // QUIT P(1;x) x:=F(3) / PROCEDURE P(a;&b) ... / FUNCTION F(a) RETURN(a*2) ENDFUNC
        let mut t: Vec<Vec<u16>> = vec![vec![0x3D, 1], vec![0x37], vec![0x32, 1], s(0x34, "x"), s(0x33, ""), vec![0x0C, 0x50, 0, 2]];
        t.extend([s(0x33, "x"), vec![0x32, 3], s(0x33, ""), vec![0x0C, 0x46, 0, 0x8001], vec![0x04], vec![0x12]]);
        t.extend([s(0x49, "b"), vec![0x3C], vec![0x05], s(0x49, "a"), vec![0x05], vec![0x2E, 0, 0x55], vec![0x39], vec![0x12]]);
        t.extend([s(0x49, "a"), vec![0x05], s(0x34, "a"), vec![0x32, 2], vec![0x20], vec![0x39], vec![0x32, 0], vec![0x39], vec![0x12]]);
        let recs: Vec<&[u16]> = t.iter().map(|r| r.as_slice()).collect();
        let mut d = compiled(&recs, &[]);
        // the label table: the main body, P, F (each without labels)
        let mut l = Vec::new();
        for n in ["A", "P", "F"] {
            l.extend_from_slice(&[1, 0, 4, 0]);
            l.extend(n.encode_utf16().chain([0]).flat_map(|w| w.to_le_bytes()));
            l.extend_from_slice(&[0; 64]);
            l.extend_from_slice(&[0x12, 1, 0, 0, 0, 0, 0, 0]);
        }
        let ps = packets(&d);
        let old = ps.iter().find(|p| p.0 == 0x13).unwrap().1.len();
        d.truncate(d.len() - old);
        d.extend(&l);
        let n = l.len() as u32;
        let e = 16 + 14 * 2;
        d[e + 6..e + 10].copy_from_slice(&n.to_le_bytes());
        let src = decompile(&d).unwrap();
        assert_eq!(
            src,
            "QUIT P(1;x) x:=F(3) QUIT PROCEDURE P(a;&b) PosLineEnd RETURN ENDPROC FUNCTION F(a) RETURN((a*2)) RETURN(0) ENDFUNC\n"
        );
        assert!(crate::mac6::compile(&src, &|_| None).is_ok(), "{src}");
    }

    #[test]
    fn commands_of_the_language() {
        // CHAR(v;"Key?") as 6.2 compiles it: its prompt a PROMPT before it;
        // SHOWATTRON with the number of its values; GETSTRING's variable
        let d = compiled(
            &[
                &s(0x33, "v"),
                &s(0x33, "Key?"),
                &[0x400D],
                &[0x4009],
                &[0x32, 0],
                &[0x32, 0],
                &[0x32, 2],
                &[0x4017],
                &s(0x33, "w"),
                &s(0x33, "p"),
                &s(0x33, "t"),
                &[0x32, 9],
                &[0x4002],
                &[0x06],
                &[0x12],
            ],
            &[],
        );
        let src = decompile(&d).unwrap();
        assert_eq!(src, "PROMPT(\"Key?\") CHAR(v) SHOWATTRON(0;0) GETSTRING(w;\"p\";\"t\";9) BEEP QUIT\n");
        assert!(crate::mac6::compile(&src, &|_| None).is_ok());
    }

    /// A macro file in compiled form only plays: its text decoded; a
    /// command this program does not have stops it, named.
    #[test]
    fn a_compiled_macro_plays() {
        use crate::mac6_tests::{pump, text, wp};
        let dir = std::env::temp_dir().join(format!("bsw51_dec_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("HELLO.WPM");
        let typ: Vec<Vec<u16>> = vec![vec![0x30, 0xFF0A], s(0x33, "Maria"), vec![0x30, 0xFF08], vec![0x30, 0x10B], vec![0x2E, 3, 0xAA]];
        let mut recs: Vec<&[u16]> = typ.iter().map(|r| r.as_slice()).collect();
        recs.push(&[0x12]);
        std::fs::write(&p, compiled(&recs, &[])).unwrap();
        let mut w = wp();
        crate::mac6_vm::run_file(&mut w, &p);
        pump(&mut w);
        assert!(text(&w).contains("Maria"), "{} / {:?}", text(&w), w.message);
        // SoundStopPlay: decoded, not available here
        let q = dir.join("SOUND.WPM");
        let mut recs: Vec<&[u16]> = typ.iter().map(|r| r.as_slice()).collect();
        recs.extend([&[0x2E, 0, 0x4C6][..], &[0x12][..]]);
        std::fs::write(&q, compiled(&recs, &[])).unwrap();
        let mut w = wp();
        crate::mac6_vm::run_file(&mut w, &q);
        pump(&mut w);
        let msg = crate::mac6_vm::last_error(&w).unwrap_or_default();
        assert!(msg.contains("SoundStopPlay"), "{msg}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The address of each record (the stream starts at 8; a record is its
    /// length word and its words).
    fn addrs(recs: &[Vec<u16>]) -> Vec<u32> {
        let mut a = 8;
        recs.iter()
            .map(|r| {
                let x = a;
                a += 2 + 2 * r.len() as u32;
                x
            })
            .collect()
    }

    /// FOREACH(v;{1;2;3}) Type(v) ENDFOR as 6.2 compiles it: the counter
    /// set, the items one assignment each, the record that takes the next.
    #[test]
    fn foreach_loops_are_decoded() {
        let to = |l: &[u16]| [&[0x07, 0xFFFF, 0xFFFF][..], l, &[0]].concat();
        let mut r: Vec<Vec<u16>> = vec![vec![0x3D, 1], vec![0x05], vec![0x3D, 2], vec![0x15, 1, 0xFFFF], to(&[1, 1])];
        for k in 1..=3 {
            r.extend([s(0x33, "v"), vec![0x32, k], vec![0x04], to(&[1, 1, 0x2D, 0x42])]);
        }
        r.extend([vec![0x15, 1, 3], vec![0x3D, 3], vec![0x30, 0xFF0A], s(0x34, "v"), vec![0x30, 0xFF08], vec![0x30, 0x10B], vec![0x2E, 3, 0xAA]]);
        r.extend([vec![0x3D, 4], vec![0x07, 0x9A, 0, 1, 1, 0], vec![0x12]]);
        let a = addrs(&r);
        assert_eq!((a[5], a[17], a[18], a[r.len() - 1]), (46, 154, 162, 222));
        let labels = [("\u{1}\u{1}", 154), ("\u{1}\u{1}\u{1}-", 46), ("\u{1}\u{1}-B", 162), ("\u{1}\u{1}\u{2}-", 82), ("\u{1}\u{1}\u{3}-", 118), ("\u{1}\u{1}-E", 222)];
        let recs: Vec<&[u16]> = r.iter().map(|x| x.as_slice()).collect();
        let src = decompile(&compiled(&recs, &labels)).unwrap();
        // each statement on the line of its source
        let lines: Vec<&str> = src.lines().collect();
        assert!(lines[1].starts_with("LxFE1:=0 GO(Lx9A) LABEL(Lx2E) v:=1") && lines[2].starts_with("Type(v)") && lines[3].starts_with("GO(Lx9A) LABEL(LxDE)"), "{src}");
        assert_eq!(crate::mac6_tests::run(&src), "123");
    }

    /// The instructions found by compiling macros in the real 6.2 for
    /// this (test-out/wp62, kd.py): ONCANCEL CALL and the others, the
    /// conditions without a label, DISCARD, the PAUSE kinds, MENULIST,
    /// UNITSTR, a variable passed by reference, characters of the
    /// WordPerfect sets, commands 6.2 knows but its manual does not name.
    #[test]
    fn rare_instructions_as_6_2_compiles_them() {
        let mut r: Vec<Vec<u16>> = vec![
            [&[0x25, 0xFFFF, 0xFFFF][..], &[0x4C, 0x31, 0]].concat(),
            [&[0x29, 0xFFFF, 0xFFFF][..], &[0x6C, 0x31, 0]].concat(),
            vec![0x28, 0x18F4, 0x29, 0],
            s(0x33, "x"),
            vec![0x400E],
            vec![0x2B, 0x28],
            vec![0x4010, 0x28],
            vec![0x401D, 0x572],
            vec![0x401D, 0],
        ];
        for (v, items, title, place) in [("v", ["a", "b"], "T", [1, 2]), ("w", ["c", "d"], "", [0xFFFF, 0xFFFF])] {
            r.push(s(0x33, v));
            r.extend(items.iter().map(|i| s(0x33, i)));
            r.extend([vec![0x32, 2], s(0x33, title), vec![0x32, place[0]], vec![0x32, place[1]], vec![0x4003]]);
        }
        r.extend([s(0x33, "y"), vec![0x35, 1200], vec![0x32, 4], vec![0x4F], vec![0x04]]);
        r.extend([s(0x33, "t"), vec![0x3C], vec![0x32, 1100], s(0x33, ""), vec![0x0C, 0x4D, 0x73, 0x67, 0, 2]]);
        r.extend([vec![0x30, 0xFF0A], vec![0x33, 0x61, 0x0400, 0x62, 0], vec![0x30, 0xFF08], vec![0x30, 0x10B], vec![0x2E, 3, 0xAA]]);
        r.extend([vec![0x32, 1], vec![0x2E, 1, 0x517], vec![0x2E, 0, 0x60E], vec![0x35, 3840], vec![0x32, 1], vec![0x2E, 2, 0x496], vec![0x12]]);
        let end = *addrs(&r).last().unwrap();
        let recs: Vec<&[u16]> = r.iter().map(|x| x.as_slice()).collect();
        let src = decompile(&compiled(&recs, &[("L1", end)])).unwrap();
        let want = [
            "ONCANCEL CALL(Lx",
            "ONNOTFOUND CALL(Lx",
            "ONNOTFOUND() DISCARD(x) PAUSEKEY(EndFieldKey) PAUSESET(EndFieldKey) PAUSECOMMAND(EndField) PAUSE",
            "MENULIST(v;{\"a\";\"b\"};\"T\";1;2) MENULIST(w;{\"c\";\"d\"})",
            "y:=UNITSTR(1200w;4)",
            "Msg(&t;1100)",
            "SelectOn(1) TemplateSelectionDlg TabAdd(3840w;1)",
        ];
        for w in want {
            assert!(src.contains(w), "{w} in {src}");
        }
        assert!(src.contains(&format!("Type(\"a{}b\")", crate::wpchars::wp_to_string(4, 0))), "{src}");
        // it compiles with a PROCEDURE Msg (labels in any case)
        let full = src.replace("QUIT\n", "QUIT PROCEDURE Msg(&a;b) ENDPROC\n");
        assert!(crate::mac6::compile(&full, &|_| None).is_ok(), "{full}");
    }

    #[test]
    fn what_is_not_decoded_is_named() {
        let d = compiled(&[&[0x3D, 1], &[0x2E, 0, 0xFFF], &[0x12]], &[]);
        assert!(decompile(&d).unwrap_err().contains("product command number 4095"));
        let d = compiled(&[&[0x3D, 1], &[0x15, 1, 2], &[0x12]], &[]);
        assert!(decompile(&d).unwrap_err().contains("FOREACH"));
        let d = compiled(&[&[0x3D, 1], &[0x3D, 7], &[0x7777], &[0x12]], &[]);
        assert!(decompile(&d).unwrap_err().contains("instruction (7777) that is not decoded (line 7 of its source)"));
    }

    /// Damaged or crafted compiled forms: random, truncated, huge counts and a
    /// doubling FORNEXT give a result or an error, never a panic, and a
    /// bounded text (the work is bounded by the records and `MAX_TEXT`, not
    /// measured by the clock: a loaded machine must not fail it).
    #[test]
    fn damaged_compiled_forms_never_panic() {
        fn bounded(d: &[u8]) -> Result<String, String> {
            let r = decompile(d);
            if let Ok(t) = &r {
                assert!(t.len() <= 2 * MAX_TEXT, "{} bytes of text from {} bytes", t.len(), d.len());
            }
            r
        }
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        // single records of every first word with random rest, and lone opcodes
        let ops: Vec<u16> = (0..0x60).chain([0x4003, 0x401D, 0x4010, 0x4023, 0x401C]).collect();
        for &op in &ops {
            for len in 0..6 {
                let r: Vec<u16> = std::iter::once(op).chain((0..len).map(|_| rnd() as u16)).collect();
                let _ = bounded(&compiled(&[&r, &[0x12]], &[]));
                let _ = bounded(&compiled(&[&[0x32, 3], &[0x32, 4], &r], &[("A", 8)]));
            }
        }
        // the truncated FOREACH record, huge counts
        for r in [&[0x15][..], &[0x15, 1], &[0x2E, 0xFFFF, 0xAA], &[0x0A, 0xFFFF], &[0x0C, 0x41, 0, 0x7FFF]] {
            let _ = bounded(&compiled(&[r, &[0x12]], &[]));
        }
        assert!(bounded(&compiled(&[&[0x32, 0x7FFF], &[0x4003]], &[])).is_err());
        // FORNEXT tests doubling their values, nested deep
        let mut recs: Vec<Vec<u16>> = vec![s(0x34, "x")];
        for _ in 0..200 {
            recs.push(vec![0x34, 0x79, 0]);
            recs.push(vec![0x32, 1]);
            recs.push(vec![0x52]);
        }
        let refs: Vec<&[u16]> = recs.iter().map(|r| &r[..]).collect();
        let _ = bounded(&compiled(&refs, &[]));
        // random and truncated whole files
        let good = compiled(&[&[0x3D, 1], &[0x32, 0], &[0x30, 0xFF0A], &s(0x33, "abc"), &[0x2E, 1, 0xAA], &[0x12]], &[("L", 8)]);
        for cut in 0..good.len() {
            let _ = bounded(&good[..cut]);
            let _ = crate::mac6::kind_of(&good[..cut]);
        }
        for _ in 0..3000 {
            let mut d = good.clone();
            for _ in 0..1 + rnd() % 6 {
                let i = (rnd() as usize) % d.len();
                d[i] = rnd() as u8;
            }
            let _ = bounded(&d);
        }
    }
}
