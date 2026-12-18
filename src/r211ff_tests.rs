//! Round 2.0.11, helper FF: fixes after the second review of the
//! paragraph numbers in the file formats.  The numbers Word and
//! LibreOffice show for the lists we write are worked out here by a model
//! of how their lists count (`Count`), fed from the files themselves
//! (`docx_shows`, `odt_shows`, `rtf_shows`), not by our own readers; the
//! model was held against LibreOffice (`ff_libreoffice_agrees`).
#![allow(clippy::all)]

use crate::doc::*;
use crate::styles::GO_ON;
use crate::x6r210_tests::oracle;
use std::collections::HashMap;

fn setup() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
}

fn c(code: Code) -> El {
    El::Code(code)
}

fn text(s: &str) -> Vec<El> {
    s.chars().map(|ch| if ch == '\n' { c(Code::HRt) } else if ch == '\t' { c(Code::Tab) } else { El::Ch(ch) }).collect()
}

fn doc(els: Vec<El>) -> Document {
    let mut d = Document::new();
    d.els = els;
    d
}

/// The paragraphs of the main text as we show them, without their blanks:
/// paragraph numbers and styles expanded, a footnote as `{F}`, an endnote
/// as `{E}`; a cell of a table is a paragraph.
fn ours(d: &Document) -> Vec<String> {
    let flat = crate::styles::flat_document(d);
    let d = flat.as_ref().unwrap_or(d);
    let mut s = String::new();
    for e in &d.els {
        match e {
            El::Ch(c) => s.push(*c),
            El::Code(Code::HRt | Code::HPg | Code::Cell | Code::Row | Code::TblOff | Code::TblDef { .. }) => s.push('\n'),
            El::Code(Code::Note { kind, .. }) => s.push_str(if *kind == NoteKind::Foot { "{F}" } else { "{E}" }),
            _ => {}
        }
    }
    lines(&s)
}

fn lines(s: &str) -> Vec<String> {
    s.lines().map(|l| l.split_whitespace().collect::<String>()).filter(|l| !l.is_empty()).collect()
}

// ------------------------------------------------------------ the model

/// How a number shows (written here again: not the program's own).
fn show(n: u32, fmt: char) -> String {
    let roman = |mut n: u32| {
        let mut s = String::new();
        for (v, t) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
            while n >= v {
                s.push_str(t);
                n -= v;
            }
        }
        s
    };
    let letters = |n: u32| {
        let n = n.max(1) - 1;
        ((b'a' + (n % 26) as u8) as char).to_string().repeat((n / 26 + 1) as usize)
    };
    match fmt {
        'a' => letters(n),
        'A' => letters(n).to_uppercase(),
        'i' => roman(n),
        'I' => roman(n).to_uppercase(),
        _ => n.to_string(),
    }
}

/// One level of a list of Word, OpenDocument or RTF: where it starts, how
/// its number shows (`•`: a bullet), and its pattern (`\u{1}` + the digit
/// of a level, from 1, for that level's number).
#[derive(Clone, Debug)]
struct Lvl {
    start: u32,
    fmt: char,
    pat: String,
}

/// How the lists of Word and LibreOffice count.  A level that has no
/// number yet in its list (or none since a level above it counted) shows
/// the number it starts with; an item takes the next number of its level
/// (the first: the start) and the levels below it have none again.  An
/// item whose level above has no number: LibreOffice (`lo`) counts that
/// level as if it had an item there, so its next item shows one more;
/// without `lo` it does not count (the other reading).
#[derive(Default)]
struct Count {
    lo: bool,
    /// (a bullet shows nothing: LibreOffice draws bullets of its own in the text it makes)
    no_bullets: bool,
    cnt: HashMap<String, [Option<u32>; 9]>,
}

impl Count {
    fn item(&mut self, list: &str, levels: &[Lvl], l: usize) -> String {
        let cnt = self.cnt.entry(list.to_string()).or_insert([None; 9]);
        let start = |k: usize| levels.get(k).map_or(1, |x| x.start);
        if self.lo {
            for k in 0..l {
                cnt[k] = Some(cnt[k].unwrap_or(start(k)));
            }
        }
        cnt[l] = Some(cnt[l].map_or(start(l), |v| v + 1));
        for m in l + 1..9 {
            cnt[m] = None;
        }
        let Some(lv) = levels.get(l).filter(|lv| !(self.no_bullets && lv.fmt == '•')) else { return String::new() };
        let mut out = String::new();
        let mut it = lv.pat.chars();
        while let Some(ch) = it.next() {
            if ch == '\u{1}' {
                let k = it.next().and_then(|d| d.to_digit(10)).unwrap() as usize - 1;
                let f = levels.get(k).map_or('1', |x| if x.fmt == '•' { '1' } else { x.fmt });
                out.push_str(&show(cnt[k].unwrap_or(start(k)), f));
            } else {
                out.push(ch);
            }
        }
        out
    }
}

fn unzip(bytes: &[u8], name: &str) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let mut f = z.by_name(name).ok()?;
    let mut s = String::new();
    std::io::Read::read_to_string(&mut f, &mut s).ok()?;
    Some(s)
}

fn unesc(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(p) = rest.find('&') {
        out.push_str(&rest[..p]);
        let end = rest[p..].find(';').map_or(rest.len(), |e| p + e);
        let ent = &rest[p + 1..end];
        match ent {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            e if e.starts_with("#x") => out.push(char::from_u32(u32::from_str_radix(&e[2..], 16).unwrap()).unwrap()),
            e if e.starts_with('#') => out.push(char::from_u32(e[1..].parse().unwrap()).unwrap()),
            e => panic!("entity {e}"),
        }
        rest = &rest[(end + 1).min(rest.len())..];
    }
    out.push_str(rest);
    out
}

/// The value of an attribute in the text of a start tag.
fn attr(tag: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let p = tag.find(&key)? + key.len();
    Some(unesc(&tag[p..p + tag[p..].find('"')?]))
}

/// The pieces of an XML text: (is a tag, its text without the brackets).
fn pieces(xml: &str) -> Vec<(bool, &str)> {
    let mut v = vec![];
    let mut rest = xml;
    while let Some(p) = rest.find('<') {
        if p > 0 {
            v.push((false, &rest[..p]));
        }
        let e = rest[p..].find('>').unwrap() + p;
        v.push((true, &rest[p + 1..e]));
        rest = &rest[e + 1..];
    }
    v
}

fn tag_name(t: &str) -> &str {
    t.trim_start_matches('/').split([' ', '/']).next().unwrap_or("")
}

/// What Word (or, with `lo`, LibreOffice) shows for the paragraphs of the
/// main text of a .docx: `word/numbering.xml` and the `w:numPr` of the
/// paragraphs of `word/document.xml` (the lists of one abstractNum count
/// together).
fn docx_shows(bytes: &[u8], lo: bool) -> Vec<String> {
    docx_model(bytes, Count { lo, ..Default::default() })
}

fn docx_model(bytes: &[u8], mut count: Count) -> Vec<String> {
    let body = unzip(bytes, "word/document.xml").unwrap();
    let mut abs: HashMap<String, Vec<Lvl>> = HashMap::new();
    let mut nums: HashMap<String, String> = HashMap::new();
    if let Some(n) = unzip(bytes, "word/numbering.xml") {
        assert!(!n.contains("lvlOverride"), "the model knows no overrides");
        let (mut a, mut num, mut lvl): (Option<String>, Option<String>, Option<usize>) = (None, None, None);
        for (is_tag, t) in pieces(&n) {
            if !is_tag {
                continue;
            }
            match tag_name(t) {
                "w:abstractNum" if !t.starts_with('/') => {
                    a = attr(t, "w:abstractNumId");
                    abs.insert(a.clone().unwrap(), vec![Lvl { start: 1, fmt: '1', pat: String::new() }; 9]);
                }
                "w:abstractNum" => a = None,
                "w:lvl" if !t.starts_with('/') => lvl = attr(t, "w:ilvl").and_then(|v| v.parse().ok()),
                "w:lvl" => lvl = None,
                "w:num" if !t.starts_with('/') => num = attr(t, "w:numId"),
                "w:abstractNumId" => {
                    nums.insert(num.clone().unwrap(), attr(t, "w:val").unwrap());
                }
                name @ ("w:start" | "w:numFmt" | "w:lvlText") => {
                    let l = &mut abs.get_mut(a.as_ref().unwrap()).unwrap()[lvl.unwrap()];
                    let v = attr(t, "w:val").unwrap();
                    match name {
                        "w:start" => l.start = v.parse().unwrap(),
                        "w:numFmt" => {
                            l.fmt = match v.as_str() {
                                "decimal" => '1',
                                "lowerLetter" => 'a',
                                "upperLetter" => 'A',
                                "lowerRoman" => 'i',
                                "upperRoman" => 'I',
                                "bullet" => '•',
                                x => panic!("numFmt {x}"),
                            }
                        }
                        _ => l.pat = v,
                    }
                }
                _ => {}
            }
        }
        for v in abs.values_mut() {
            for l in v.iter_mut() {
                if l.fmt != '•' {
                    for k in 1..=9 {
                        l.pat = l.pat.replace(&format!("%{k}"), &format!("\u{1}{k}"));
                    }
                }
            }
        }
    }
    let mut out = String::new();
    let (mut ilvl, mut num_id, mut in_t, mut para) = (0usize, None::<String>, false, String::new());
    let from = body.find("<w:body>").unwrap();
    for (is_tag, t) in pieces(&body[from..]) {
        if !is_tag {
            if in_t {
                para.push_str(&unesc(t));
            }
            continue;
        }
        match tag_name(t) {
            "w:p" if !t.starts_with('/') && !t.ends_with('/') => (ilvl, num_id, para) = (0, None, String::new()),
            "w:p" if t.starts_with('/') => {
                if let Some(id) = num_id.take().filter(|id| id != "0") {
                    let a = &nums[&id];
                    out.push_str(&count.item(a, &abs[a], ilvl));
                }
                out.push_str(&para);
                out.push('\n');
                para.clear();
            }
            "w:ilvl" => ilvl = attr(t, "w:val").unwrap().parse().unwrap(),
            "w:numId" => num_id = attr(t, "w:val"),
            "w:t" => in_t = !t.starts_with('/') && !t.ends_with('/'),
            "w:footnoteReference" => para.push_str("{F}"),
            "w:endnoteReference" => para.push_str("{E}"),
            _ => {}
        }
    }
    lines(&out)
}

/// What LibreOffice (`lo`; without it the other reading of a skipped
/// level) shows for the paragraphs of the main text of an OpenDocument
/// text: its list styles, and the `text:list` elements of `content.xml`
/// (a list goes on with the list it names in `text:continue-list`).
fn odt_shows(bytes: &[u8], lo: bool) -> Vec<String> {
    odt_model(bytes, Count { lo, ..Default::default() })
}

fn odt_model(bytes: &[u8], mut count: Count) -> Vec<String> {
    let content = unzip(bytes, "content.xml").unwrap();
    let styles = unzip(bytes, "styles.xml").unwrap_or_default();
    let mut st: HashMap<String, Vec<Lvl>> = HashMap::new();
    for xml in [&styles, &content] {
        let mut cur: Option<String> = None;
        for (is_tag, t) in pieces(xml) {
            if !is_tag || t.starts_with('/') {
                continue;
            }
            match tag_name(t) {
                "text:list-style" => {
                    cur = attr(t, "style:name");
                    st.insert(cur.clone().unwrap(), vec![Lvl { start: 1, fmt: '1', pat: String::new() }; 10]);
                }
                "text:list-level-style-number" => {
                    let k: usize = attr(t, "text:level").unwrap().parse().unwrap();
                    let shown: usize = attr(t, "text:display-levels").map_or(1, |v| v.parse().unwrap());
                    let mut pat = attr(t, "style:num-prefix").unwrap_or_default();
                    pat.push_str(&(k + 1 - shown..=k).map(|m| format!("\u{1}{m}")).collect::<Vec<_>>().join("."));
                    pat.push_str(&attr(t, "style:num-suffix").unwrap_or_default());
                    let fmt = attr(t, "style:num-format").unwrap().chars().next().unwrap();
                    // (behind z: aa, bb as `show` counts, not aa, ab)
                    assert!(!matches!(fmt, 'a' | 'A') || attr(t, "style:num-letter-sync").as_deref() == Some("true"));
                    st.get_mut(cur.as_ref().unwrap()).unwrap()[k - 1] = Lvl { start: attr(t, "text:start-value").map_or(1, |v| v.parse().unwrap()), fmt, pat };
                }
                "text:list-level-style-bullet" => {
                    let k: usize = attr(t, "text:level").unwrap().parse().unwrap();
                    st.get_mut(cur.as_ref().unwrap()).unwrap()[k - 1] = Lvl { start: 1, fmt: '•', pat: attr(t, "text:bullet-char").unwrap() };
                }
                _ => {}
            }
        }
    }
    let mut out = String::new();
    // the lists open: (the list that counts, its style); the items open:
    // has the item a number, and has it shown it
    let mut open: Vec<(String, String)> = vec![];
    let mut items: Vec<(bool, bool)> = vec![];
    let mut ids: HashMap<String, String> = HashMap::new();
    let (mut note, mut para, mut in_p, mut nlist) = (0, String::new(), 0, 0);
    let from = content.find("<office:text").unwrap();
    for (is_tag, t) in pieces(&content[from..]) {
        if !is_tag {
            if in_p > 0 && note == 0 {
                para.push_str(&unesc(t));
            }
            continue;
        }
        let (end, empty) = (t.starts_with('/'), t.ends_with('/'));
        match tag_name(t) {
            "text:note" if !end => {
                note += 1;
                if note == 1 {
                    para.push_str(if attr(t, "text:note-class").as_deref() == Some("endnote") { "{E}" } else { "{F}" });
                }
            }
            "text:note" => note -= 1,
            _ if note > 0 => {}
            "text:list" if !end && !empty => {
                assert!(attr(t, "text:start-value").is_none());
                match open.last().cloned() {
                    Some(up) => open.push(up),
                    None => {
                        nlist += 1;
                        let style = attr(t, "text:style-name").unwrap();
                        let list = match attr(t, "text:continue-list") {
                            Some(id) => ids[&id].clone(),
                            None => {
                                assert!(attr(t, "text:continue-numbering").is_none());
                                format!("#{nlist}")
                            }
                        };
                        if let Some(id) = attr(t, "xml:id") {
                            ids.insert(id, list.clone());
                        }
                        open.push((list, style));
                    }
                }
            }
            "text:list" if end => {
                open.pop();
            }
            "text:list-item" | "text:list-header" if !end && !empty => {
                assert!(attr(t, "text:start-value").is_none());
                items.push((tag_name(t) == "text:list-item", false));
            }
            "text:list-item" | "text:list-header" if end => {
                items.pop();
            }
            "text:p" | "text:h" if !end => {
                in_p += 1;
                if in_p == 1 {
                    para.clear();
                    // (a paragraph in a cell of a table inside an item is no item)
                    if let (Some((list, style)), Some(item)) = (open.last(), items.last_mut()) {
                        if item.0 && !std::mem::replace(&mut item.1, true) {
                            para = count.item(list, &st[style], open.len() - 1);
                        }
                    }
                }
                if empty {
                    in_p -= 1;
                    if in_p == 0 {
                        out.push_str(&para);
                        out.push('\n');
                    }
                }
            }
            "text:p" | "text:h" => {
                in_p -= 1;
                if in_p == 0 {
                    out.push_str(&para);
                    out.push('\n');
                }
            }
            _ => {}
        }
    }
    lines(&out)
}

/// The lists of an RTF text: for every `\ls` number its nine levels.
fn rtf_lists(rtf: &str) -> HashMap<String, Vec<Lvl>> {
    let digits = |s: &str| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>();
    let mut by_id: HashMap<String, Vec<Lvl>> = HashMap::new();
    let Some(from) = rtf.find("{\\*\\listtable") else { return HashMap::new() };
    let to = rtf.find("{\\*\\listoverridetable").unwrap();
    for part in rtf[from..to].split("{\\list\\listtemplateid").skip(1) {
        let mut levels = vec![];
        for lv in part.split("{\\listlevel").skip(1) {
            let word = |w: &str| digits(&lv[lv.find(w).unwrap() + w.len()..]);
            let fmt = match word("\\levelnfc").as_str() {
                "0" => '1',
                "1" => 'I',
                "2" => 'i',
                "3" => 'A',
                "4" => 'a',
                "23" => '•',
                x => panic!("levelnfc {x}"),
            };
            let p = lv.find("{\\leveltext").unwrap() + "{\\leveltext".len();
            let t = &lv[p..p + lv[p..].find(";}").unwrap()];
            // the pattern: `\'hh` first its length, then a level (from 0) or a character
            let (mut pat, mut first) = (String::new(), true);
            let mut it = t.chars().peekable();
            while let Some(ch) = it.next() {
                if ch != '\\' {
                    pat.push(ch);
                    continue;
                }
                match it.next().unwrap() {
                    '\'' => {
                        let h: String = [it.next().unwrap(), it.next().unwrap()].iter().collect();
                        let v = u32::from_str_radix(&h, 16).unwrap();
                        if std::mem::take(&mut first) {
                        } else if v < 9 && fmt != '•' {
                            pat.push_str(&format!("\u{1}{}", v + 1));
                        } else {
                            pat.push(char::from_u32(v).unwrap());
                        }
                    }
                    'u' => {
                        let mut n = String::new();
                        while it.peek().is_some_and(|c| c.is_ascii_digit() || *c == '-') {
                            n.push(it.next().unwrap());
                        }
                        pat.push(char::from_u32(n.parse::<i32>().unwrap() as u16 as u32).unwrap());
                        // (the character for a program that knows no Unicode)
                        it.next();
                    }
                    x => pat.push(x),
                }
            }
            levels.push(Lvl { start: word("\\levelstartat").parse().unwrap(), fmt, pat });
        }
        let id = digits(&part[part.rfind("\\listid").unwrap() + 7..]);
        by_id.insert(id, levels);
    }
    let mut by_ls = HashMap::new();
    for o in rtf[to..].split("{\\listoverride").skip(1) {
        let id = digits(&o[o.find("\\listid").unwrap() + 7..]);
        assert!(o.contains("\\listoverridecount0"));
        let ls = digits(&o[o.find("\\ls").unwrap() + 3..]);
        by_ls.insert(ls, by_id[&id].clone());
    }
    by_ls
}

/// What Word or LibreOffice (`lo`) shows for the paragraphs of the main
/// text of an RTF text: the numbers of its list table for the paragraphs
/// with `\ls` and `\ilvl`, put where the file has the number written out
/// for a program that knows no lists (`\listtext`), the text then taken
/// by our reader (which knows no lists).
fn rtf_shows(rtf: &str, lo: bool) -> Vec<String> {
    rtf_model(rtf, Count { lo, ..Default::default() })
}

fn rtf_model(rtf: &str, mut count: Count) -> Vec<String> {
    let lists = rtf_lists(rtf);
    let body = rtf.find("{\\*\\listoverridetable").map_or(0, |p| p + rtf[p..].find('\n').unwrap());
    let mut out = rtf[..body].to_string();
    let mut first = true;
    for para in rtf[body..].split("\\pard") {
        if std::mem::take(&mut first) {
            out.push_str(para);
            continue;
        }
        out.push_str("\\pard");
        // the control words of the paragraph
        let head: String = para.chars().take_while(|c| *c == '\\' || *c == '-' || c.is_ascii_alphanumeric()).collect();
        let word = |w: &str| head.split('\\').find_map(|x| x.strip_prefix(w).filter(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())).map(String::from));
        match (word("ls"), para.find("{\\listtext ")) {
            (Some(ls), Some(p)) => {
                let l: usize = word("ilvl").unwrap().parse().unwrap();
                let e = p + para[p..].find('}').unwrap();
                let mut n = String::new();
                for ch in count.item(&ls, &lists[&ls], l).chars() {
                    n.push_str(&format!("\\u{}?", ch as u32 as u16 as i16));
                }
                out.push_str(&para[..p]);
                out.push_str(&format!("{{\\listtext {n} "));
                out.push_str(&para[e..]);
            }
            (None, None) => out.push_str(para),
            x => panic!("a list paragraph without its number, or a number without its list: {x:?}\n{para}"),
        }
    }
    let d = crate::rtf::read(out.as_bytes()).unwrap();
    assert!(!d.els.iter().any(|e| matches!(e, El::Code(Code::ParNum(_)))));
    ours(&d)
}

// ---------------------------------------------------------- documents

/// The shapes of the two reviews: the four presets, patterns of the
/// user's own, starts 0, 1, 2, 5, 770 and "go on", definitions in the
/// middle and in Initial Codes, automatic and fixed levels 1 to 8,
/// numbers behind text on three levels; `rich`: styles that bring
/// numbers, tables, notes.
fn numdoc(seed: u64, rich: bool) -> Document {
    let mut r = oracle::Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..4 {
        r.next();
    }
    let def = |r: &mut oracle::Rng| {
        let mut d = crate::styles::preset(r.below(4));
        for l in d.levels.iter_mut() {
            if r.one_in(4) {
                l.start = [GO_ON, GO_ON, 0, 2, 5, 770, 1, 3][r.below(8)];
            }
        }
        if r.one_in(3) {
            let k = r.below(3);
            d.levels[k] = NumLevel { fmt: [NumFmt::Decimal, NumFmt::UpperLetter, NumFmt::LowerRoman][r.below(3)], text: ["C%1", "(%1)", "Sec%1:", "%1)", "[%1]"][r.below(5)].replace("%1", &format!("%{}", k + 1)), start: 1 + r.below(3) as u32 };
        }
        if r.one_in(3) {
            for l in d.levels.iter_mut() {
                l.start = GO_ON;
            }
        }
        d
    };
    let mut d = Document::new();
    if r.one_in(4) {
        d.initial_codes.push(c(Code::ParNumDef(def(&mut r))));
    }
    if rich {
        d.styles.push(StyleDef { name: "S1".into(), kind: StyleKind::Paired, on: vec![c(Code::ParNum(Some(1))), c(Code::Indent)], ..Default::default() });
        d.styles.push(StyleDef { name: "S2".into(), kind: StyleKind::Paired, on: vec![c(Code::Indent), c(Code::ParNum(None)), c(Code::Indent)], ..Default::default() });
    }
    let mut els = vec![];
    let n = 2 + r.below(14);
    let item = |r: &mut oracle::Rng, els: &mut Vec<El>, p: String| {
        let tabs = [0, 0, 1, 1, 2, 3][r.below(6)];
        for _ in 0..tabs {
            els.push(c(if r.one_in(2) { Code::Tab } else { Code::Indent }));
        }
        let top = if r.one_in(6) { 8 } else { 3 };
        els.push(c(Code::ParNum(if r.one_in(2) { None } else { Some(1 + r.below(top) as u8) })));
        if r.one_in(2) {
            els.push(c(Code::Indent));
        } else {
            els.push(El::Ch(' '));
        }
        els.extend(text(&p));
    };
    for p in 0..n {
        if r.one_in(5) {
            els.push(c(Code::ParNumDef(def(&mut r))));
        }
        let kind = r.below(if rich { 10 } else { 6 });
        match kind {
            0 => els.extend(text(&format!("plain{p}"))),
            5 => {
                // a number behind text
                els.extend(text(&format!("Art{p}")));
                els.push(c(Code::ParNum(Some(1 + r.below(3) as u8))));
                els.extend(text("y"));
            }
            6 => {
                // a table with numbers in cells, sometimes a definition inside
                els.push(c(Code::TblDef { cols: vec![3000, 3000] }));
                for row in 0..1 + r.below(2) {
                    els.extend([c(Code::Row), c(Code::Cell)]);
                    if r.one_in(3) {
                        els.push(c(Code::ParNumDef(def(&mut r))));
                    }
                    item(&mut r, &mut els, format!("c{p}r{row}a"));
                    els.push(c(Code::Cell));
                    if r.one_in(2) {
                        item(&mut r, &mut els, format!("c{p}r{row}b"));
                    } else {
                        els.push(c(Code::Indent));
                        els.extend(text(&format!("t{p}r{row}b")));
                    }
                }
                els.push(c(Code::TblOff));
                if r.one_in(2) {
                    // a number right behind the table
                    item(&mut r, &mut els, format!("after{p}"));
                } else {
                    continue;
                }
            }
            7 => {
                // a note with numbers
                els.extend(text(&format!("n{p}")));
                let mut n = vec![];
                item(&mut r, &mut n, format!("fn{p}"));
                if r.one_in(2) {
                    n.push(c(Code::HRt));
                    item(&mut r, &mut n, format!("fm{p}"));
                }
                els.push(c(Code::Note { kind: if r.one_in(2) { NoteKind::Foot } else { NoteKind::End }, els: n }));
            }
            8 => {
                let s = if r.one_in(2) { "S1" } else { "S2" };
                if r.one_in(3) {
                    els.extend(text("pre"));
                }
                els.push(c(Code::StyleOn(s.into())));
                els.extend(text(&format!("st{p}")));
                els.push(c(Code::StyleOff(s.into())));
            }
            _ => item(&mut r, &mut els, format!("p{p}")),
        }
        els.push(c(Code::HRt));
    }
    els.extend(text("end"));
    d.els = els;
    d
}

/// An outline as people write one: one definition (or none), the levels
/// going down one at a time and up as they like, no number behind text.
fn outline(seed: u64) -> Document {
    let mut r = oracle::Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..4 {
        r.next();
    }
    let mut els = vec![];
    if !r.one_in(3) {
        els.push(c(Code::ParNumDef(crate::styles::preset(r.below(3)))));
    }
    let mut l = 1u8;
    for p in 0..3 + r.below(20) {
        if p > 0 {
            l = match r.below(4) {
                0 => (l + 1).min(8),
                1 => 1 + r.below(l as usize) as u8,
                _ => l,
            };
        }
        if r.one_in(6) {
            els.extend(text(&format!("words{p}\n")));
        }
        els.extend(n(l, &format!("p{p}")));
    }
    els.extend(text("end"));
    doc(els)
}

/// A numbered paragraph on `l`: indents, the number, an indent, the text.
fn n(l: u8, t: &str) -> Vec<El> {
    let mut v = vec![c(Code::Indent); l as usize - 1];
    v.extend([c(Code::ParNum(Some(l))), c(Code::Indent)]);
    v.extend(text(t));
    v.push(c(Code::HRt));
    v
}

fn behind(pre: &str, l: u8, t: &str) -> Vec<El> {
    let mut v = text(pre);
    v.push(c(Code::ParNum(Some(l))));
    v.extend(text(t));
    v.push(c(Code::HRt));
    v
}

fn go_on(preset: usize) -> ParNumDef {
    let mut d = crate::styles::preset(preset);
    for l in d.levels.iter_mut() {
        l.start = GO_ON;
    }
    d
}

/// Does a number of the document stand on a level whose level above has
/// no number yet (an outline that skips a level)?
fn skips(d: &Document) -> bool {
    let flat = crate::styles::numbered_flat_as(d, false);
    let d = flat.as_ref().unwrap_or(d);
    let mut counted = [false; 8];
    for (k, e) in d.els.iter().enumerate() {
        if let El::Code(Code::ParNum(_)) = e {
            let l = crate::styles::par_num_level(&d.els, k) as usize;
            if l > 1 && !counted[l - 2] {
                return true;
            }
            counted[l - 1] = true;
            for c in counted[l..].iter_mut() {
                *c = false;
            }
        }
    }
    false
}

/// The paragraph numbers of the main text: how many there are, and how
/// many of them the Word part of a .docx, an OpenDocument text and an RTF
/// text have as items of a list (the others: as the text they show).
fn items(d: &Document) -> (usize, [usize; 3]) {
    let all = crate::styles::numbered_flat_as(d, false).map_or(0, |f| f.els.iter().filter(|e| matches!(e, El::Code(Code::ParNum(_)))).count());
    let all = if all == 0 { d.els.iter().filter(|e| matches!(e, El::Code(Code::ParNum(_)))).count() } else { all };
    let docx = unzip(&crate::docx::write_docx(d).unwrap(), "word/document.xml").unwrap();
    let from = docx.find("<w:body>").unwrap();
    let odt = unzip(&crate::odt::write_odt(d).unwrap(), "content.xml").unwrap();
    let body = odt.find("<office:text").unwrap();
    (all, [docx[from..].matches("<w:numPr>").count(), odt[body..].matches("<text:list text:style-name").count(), crate::export::to_rtf(d).matches("{\\listtext ").count()])
}

// ------------------------------------------------------- point 1 and 2

/// Points 1 and 2, the review's own cases: what LibreOffice showed one
/// too high (the levels above an item in a new list) or without the
/// restart below a number written as text.
#[test]
fn a_new_list_shows_the_levels_above_as_we_do() {
    setup();
    let legal = || c(Code::ParNumDef(crate::styles::preset(2)));
    let cases: Vec<(&str, Vec<El>, Vec<&str>)> = vec![
        ("article", [vec![legal()], behind("Article ", 1, " first"), n(2, "a"), n(3, "deep"), behind("Article ", 1, " second"), n(3, "deep2"), n(2, "b")].concat(), vec!["Article1first", "1.1a", "1.1.1deep", "Article2second", "2.1.1deep2", "2.1b"]),
        ("go on, legal", [vec![legal()], n(1, "one"), n(2, "a"), n(2, "b"), vec![c(Code::ParNumDef(go_on(2)))], n(3, "deep"), n(2, "c"), n(1, "two"), n(2, "d")].concat(), vec!["1one", "1.1a", "1.2b", "1.2.1deep", "1.3c", "2two", "2.1d"]),
        ("text on two levels", [behind("Article ", 1, " x"), n(2, "a"), behind("see ", 3, " y"), n(2, "b"), behind("Article ", 1, " z"), n(2, "c"), n(2, "d")].concat(), vec!["ArticleI.x", "A.a", "see1.y", "B.b", "ArticleII.z", "A.c", "B.d"]),
        ("go on, another look", [n(1, "one"), n(2, "a"), n(2, "b"), vec![c(Code::ParNumDef(go_on(0)))], n(2, "c"), n(3, "deep"), n(1, "two"), n(2, "d")].concat(), vec!["I.one", "A.a", "B.b", "c.c", "i.deep", "2.two", "a.d"]),
        // a definition that starts above 1, its first number below the first level
        ("start 5, second level first", [vec![c(Code::ParNumDef({
            let mut d = crate::styles::preset(2);
            d.levels[0].start = 5;
            d
        }))], n(2, "a"), n(1, "one"), n(2, "b")].concat(), vec!["4.1a", "5one", "5.1b"]),
    ];
    for (name, els, want) in cases {
        let d = doc(els);
        assert_eq!(ours(&d), want, "{name}");
        for lo in [true, false] {
            assert_eq!(docx_shows(&crate::docx::write_docx(&d).unwrap(), lo), want, "{name} docx {lo}");
            assert_eq!(odt_shows(&crate::odt::write_odt(&d).unwrap(), lo), want, "{name} odt {lo}");
            assert_eq!(rtf_shows(&crate::export::to_rtf(&d), lo), want, "{name} rtf {lo}");
        }
        // and our own readers
        assert_eq!(ours(&crate::docx::tests::as_foreign(&d).1), want, "{name} docx read");
        assert_eq!(ours(&crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap()), want, "{name} odt read");
        assert_eq!(ours(&crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap()), want, "{name} rtf read");
    }
}

/// The model itself, on lists written by hand: a level without a number
/// shows its start; LibreOffice counts it, the other reading does not.
#[test]
fn the_model_counts_as_libreoffice_was_seen_to() {
    let lv = |start: u32, pat: &str| Lvl { start, fmt: '1', pat: pat.replace('%', "\u{1}") };
    let levels = vec![lv(2, "%1"), lv(3, "%1.%2"), lv(1, "%1.%2.%3")];
    // (seen in LibreOffice 2026-12: `2.3.1 deep`, `2.4 c`, `3 two`, `3.3 d`)
    let mut m = Count { lo: true, ..Default::default() };
    assert_eq!([m.item("a", &levels, 2), m.item("a", &levels, 1), m.item("a", &levels, 0), m.item("a", &levels, 1)], ["2.3.1", "2.4", "3", "3.3"]);
    let mut m = Count::default();
    assert_eq!([m.item("a", &levels, 2), m.item("a", &levels, 1), m.item("a", &levels, 0), m.item("a", &levels, 1)], ["2.3.1", "2.3", "2", "2.3"]);
    assert_eq!([show(27, 'a'), show(4, 'I'), show(770, '1'), show(52, 'A')], ["aa", "IV", "770", "ZZ"]);
}

/// Point 1, the comparison: for the shapes of both reviews, what the
/// model says Word and LibreOffice show for the Word part of a .docx, an
/// OpenDocument text and an RTF text is what we show: every document,
/// also those that skip a level (both readings of the model).
#[test]
fn what_word_and_libreoffice_show_is_what_we_show() {
    setup();
    let threads = 8u64;
    let res: Vec<(usize, usize, Vec<String>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let (mut docs, mut skip, mut bad) = (0, 0, vec![]);
                    for rich in [false, true] {
                        for seed in (t..2000).step_by(threads as usize) {
                            let d = numdoc(seed, rich);
                            let want = ours(&d);
                            docs += 1;
                            skip += skips(&d) as usize;
                            let (docx, odt, rtf) = (crate::docx::write_docx(&d).unwrap(), crate::odt::write_odt(&d).unwrap(), crate::export::to_rtf(&d));
                            for lo in [true, false] {
                                for (name, got) in [("docx", docx_shows(&docx, lo)), ("odt", odt_shows(&odt, lo)), ("rtf", rtf_shows(&rtf, lo))] {
                                    if got != want {
                                        bad.push(format!("{name} seed {seed} rich {rich} lo {lo}\n  codes {}\n  ours  {want:?}\n  shown {got:?}", crate::ui::els_to_prompt(&d.els)));
                                    }
                                }
                            }
                        }
                    }
                    (docs, skip, bad)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let docs: usize = res.iter().map(|r| r.0).sum();
    let skip: usize = res.iter().map(|r| r.1).sum();
    let bad: Vec<&String> = res.iter().flat_map(|r| &r.2).collect();
    eprintln!("FF model: {docs} documents ({skip} skip a level), {} differences", bad.len());
    assert!(bad.is_empty(), "{} differences\n{}", bad.len(), bad.iter().take(4).map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
}

/// An ordinary outline stays a list: one list for one definition, every
/// number an item of it, in every format; a number is the text it shows
/// only where it cannot be an item.
#[test]
fn an_ordinary_outline_is_one_list() {
    setup();
    for k in 0..3 {
        let els = [vec![c(Code::ParNumDef(crate::styles::preset(k)))], n(1, "one"), n(2, "a"), n(3, "deep"), n(3, "deep2"), n(2, "b"), n(1, "two"), n(2, "c"), n(1, "three")].concat();
        let d = doc(els);
        let (all, as_items) = items(&d);
        assert_eq!((all, as_items), (8, [8, 8, 8]), "preset {k}");
        let flat = crate::styles::numbered_flat(&d).unwrap();
        assert_eq!(flat.els.iter().filter(|e| matches!(e, El::Code(Code::ParNumDef(_)))).count(), 1, "preset {k}");
        assert!(crate::styles::explicit_starts(&d).is_none(), "preset {k}: the Word part takes the document as it is");
    }
    // the same over outlines as people write them: no number is text
    let (mut all, mut as_items, mut lists, mut defs) = (0, [0; 3], 0, 0);
    for seed in 0..300 {
        let d = outline(seed);
        assert!(!skips(&d));
        let (a, i) = items(&d);
        all += a;
        for k in 0..3 {
            as_items[k] += i[k];
        }
        defs += d.els.iter().filter(|e| matches!(e, El::Code(Code::ParNumDef(_)))).count();
        lists += crate::styles::numbered_flat(&d).unwrap().els.iter().filter(|e| matches!(e, El::Code(Code::ParNumDef(_)))).count();
    }
    assert_eq!(as_items, [all; 3]);
    assert_eq!(lists, defs, "no list beyond the definitions of the documents");
}

/// How often a number goes out as the text it shows instead of an item
/// of a list, over the shapes of the reviews (for the report).
#[test]
#[ignore]
fn ff_share_of_text() {
    setup();
    for (name, rich) in [("plain shapes", false), ("rich shapes", true)] {
        let (mut all, mut as_items, mut behind_text) = (0, [0; 3], 0);
        for seed in 0..2000 {
            let d = numdoc(seed, rich);
            let (a, i) = items(&d);
            all += a;
            for k in 0..3 {
                as_items[k] += i[k];
            }
            let flat = crate::styles::numbered_flat_as(&d, false);
            let f = flat.as_ref().unwrap_or(&d);
            behind_text += f.els.iter().enumerate().filter(|(k, e)| matches!(e, El::Code(Code::ParNum(_))) && !crate::styles::leads(&f.els, *k)).count();
        }
        eprintln!("FF share {name}: {all} numbers, items docx {} odt {} rtf {}; behind text (never an item) {behind_text}", as_items[0], as_items[1], as_items[2]);
    }
}

// ------------------------------------------------- held against LibreOffice

fn lo_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-out").join("r211").join("FF").join("lo")
}

/// The documents for LibreOffice: the review's cases and shapes of both
/// kinds without starts LibreOffice cannot hold.
fn lo_docs() -> Vec<(String, Document)> {
    let legal = || c(Code::ParNumDef(crate::styles::preset(2)));
    let mut docs: Vec<(String, Document)> = vec![
        ("article".into(), doc([vec![legal()], behind("Article ", 1, " first"), n(2, "a"), n(3, "deep"), behind("Article ", 1, " second"), n(3, "deep2"), n(2, "b"), text("end")].concat())),
        ("goon_legal".into(), doc([vec![legal()], n(1, "one"), n(2, "a"), n(2, "b"), vec![c(Code::ParNumDef(go_on(2)))], n(3, "deep"), n(2, "c"), n(1, "two"), n(2, "d"), text("end")].concat())),
        ("two_levels".into(), doc([behind("Article ", 1, " x"), n(2, "a"), behind("see ", 3, " y"), n(2, "b"), behind("Article ", 1, " z"), n(2, "c"), n(2, "d"), text("end")].concat())),
        ("goon_look".into(), doc([n(1, "one"), n(2, "a"), n(2, "b"), vec![c(Code::ParNumDef(go_on(0)))], n(2, "c"), n(3, "deep"), n(1, "two"), n(2, "d"), text("end")].concat())),
    ];
    for rich in [false, true] {
        for seed in 0..30 {
            docs.push((format!("{}{seed}", if rich { "r" } else { "s" }), numdoc(seed, rich)));
        }
    }
    for seed in 0..10 {
        docs.push((format!("o{seed}"), outline(seed)));
    }
    docs
}

/// The .docx without our own part: what Word and LibreOffice read.
fn foreign_docx(d: &Document) -> Vec<u8> {
    let bytes = crate::docx::write_docx(d).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let name = f.name().to_string();
        if name.starts_with("wp51/") {
            continue;
        }
        let mut buf = vec![];
        std::io::Read::read_to_end(&mut f, &mut buf).unwrap();
        out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut out, &buf).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// Writes the files for LibreOffice into `test-out/r211/FF/lo`.
#[test]
#[ignore]
fn ff_write_for_lo() {
    setup();
    let dir = lo_dir();
    let _ = std::fs::create_dir_all(&dir);
    for (name, d) in lo_docs() {
        std::fs::write(dir.join(format!("{name}_o.odt")), crate::odt::write_odt(&d).unwrap()).unwrap();
        std::fs::write(dir.join(format!("{name}_d.docx")), foreign_docx(&d)).unwrap();
        std::fs::write(dir.join(format!("{name}_r.rtf")), crate::export::to_rtf(&d)).unwrap();
    }
}

/// The text LibreOffice made of a file (`--convert-to txt:Text`) as one
/// row of characters: without blanks, without the bullets it draws.
fn lo_text(p: &std::path::Path) -> Option<String> {
    let t = std::fs::read(p).ok()?;
    let t = String::from_utf8_lossy(&t);
    Some(t.chars().filter(|c| !c.is_whitespace() && !"\u{feff}•◦▪■·".contains(*c)).collect())
}

/// The lines of a model as one row of characters, to lay beside
/// `lo_text`: the notes as the numbers LibreOffice gives them (footnotes
/// 1, 2, 3; endnotes i, ii, iii in a Word file (`roman`), else 1, 2, 3).
fn row(lines: &[String], roman: bool) -> String {
    let (mut s, mut f, mut e) = (lines.concat(), 0, 0);
    while let Some(p) = s.find("{F}") {
        f += 1;
        s.replace_range(p..p + 3, &f.to_string());
    }
    while let Some(p) = s.find("{E}") {
        e += 1;
        s.replace_range(p..p + 3, &show(e, if roman { 'i' } else { '1' }));
    }
    s.chars().filter(|c| !"•◦▪■·".contains(*c)).collect()
}

/// Holds the model against LibreOffice: for every file of
/// `test-out/r211/FF/lo` (written by `ff_write_for_lo`) and of the second
/// review (`test-out/r211/revE`, written by the program as it was before
/// these fixes: lists that show other numbers than ours, levels skipped)
/// with the text LibreOffice made of it beside it, the model (`lo`) shows
/// what LibreOffice shows.
#[test]
#[ignore]
fn ff_libreoffice_agrees() {
    setup();
    let rev = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-out").join("r211").join("revE").join("target-rve").join("re_out");
    for (place, dir, txt) in [("FF", lo_dir(), lo_dir().join("txt")), ("revE", rev.clone(), rev.join("lo"))] {
        let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_file()).collect();
        names.sort();
        let (mut same, mut differ, mut none) = ([0; 3], [0; 3], 0);
        let mut ours_too = [0; 3];
        for p in names {
            let ext = p.extension().unwrap().to_string_lossy().to_string();
            let Some(k) = ["docx", "odt", "rtf"].iter().position(|x| *x == ext) else { continue };
            let stem = p.file_stem().unwrap().to_string_lossy().to_string();
            // (the review's Word files made by hand have lists the model does not read: overrides)
            if stem.starts_with('w') || stem.starts_with("case_") {
                continue;
            }
            let Some(lo) = lo_text(&txt.join(format!("{stem}.txt"))) else {
                none += 1;
                continue;
            };
            let bytes = std::fs::read(&p).unwrap();
            // (LibreOffice holds no start above 32767 in an OpenDocument text)
            if String::from_utf8_lossy(&bytes).contains("65534") || unzip(&bytes, "content.xml").is_some_and(|c| c.contains("65534")) || unzip(&bytes, "word/numbering.xml").is_some_and(|c| c.contains("65534")) {
                continue;
            }
            let count = Count { lo: true, no_bullets: true, ..Default::default() };
            let model = match k {
                0 => docx_model(&bytes, count),
                1 => odt_model(&bytes, count),
                _ => rtf_model(&String::from_utf8_lossy(&bytes), count),
            };
            let row = |l: &[String]| row(l, k == 0);
            if row(&model) == lo {
                same[k] += 1;
            } else {
                differ[k] += 1;
                eprintln!("FF lo {place} {stem}.{ext}:\n   model {}\n   LO    {lo}", row(&model));
            }
            if place == "FF" {
                let d = lo_docs().into_iter().find(|x| stem.strip_suffix(&format!("_{}", &ext[..1])).is_some_and(|s| s == x.0));
                // (with the bullets of the file, the model shows what we show)
                let with = match k {
                    0 => docx_shows(&bytes, true),
                    1 => odt_shows(&bytes, true),
                    _ => rtf_shows(&String::from_utf8_lossy(&bytes), true),
                };
                if row(&model) == lo && d.is_some_and(|d| ours(&d.1) == with) {
                    ours_too[k] += 1;
                }
            }
        }
        eprintln!("FF lo {place}: the model shows what LibreOffice shows: docx {} odt {} rtf {}; differs: docx {} odt {} rtf {}; no text of LibreOffice: {none}; LibreOffice shows what we show: {ours_too:?}", same[0], same[1], same[2], differ[0], differ[1], differ[2]);
    }
}

// ------------------------------------------------------------- point 7

/// Point 7: a list that counts past 65534 (65535 is how a 5.1 file says
/// "go on"): a number that would need a list starting there is the text
/// it shows.
#[test]
fn a_number_no_list_can_start_with_is_text() {
    setup();
    let mut def = crate::styles::preset(0);
    def.levels[0].start = 65534;
    let els = [vec![c(Code::ParNumDef(def))], n(1, "a"), n(1, "b"), vec![c(Code::ParNumDef(go_on(0)))], n(1, "c"), n(2, "d"), n(1, "e")].concat();
    let d = doc(els);
    let want = ["65534.a", "65535.b", "65536.c", "a.d", "65537.e"];
    assert_eq!(ours(&d), want);
    for lo in [true, false] {
        assert_eq!(docx_shows(&crate::docx::write_docx(&d).unwrap(), lo), want, "docx {lo}");
        assert_eq!(odt_shows(&crate::odt::write_odt(&d).unwrap(), lo), want, "odt {lo}");
        assert_eq!(rtf_shows(&crate::export::to_rtf(&d), lo), want, "rtf {lo}");
    }
    assert_eq!(ours(&crate::docx::tests::as_foreign(&d).1), want);
    assert_eq!(ours(&crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap()), want);
    assert_eq!(ours(&crate::rtf::read(crate::export::to_rtf(&d).as_bytes()).unwrap()), want);
}

/// Point 7: saved as 5.1 with a pattern 5.1 cannot hold, the number in a
/// footnote is text too (it counts with the definition of Initial Codes).
#[test]
fn a_number_in_a_note_5_1_cannot_hold_is_text() {
    setup();
    let mut sec = crate::styles::preset(0);
    sec.levels[0].text = "Sec %1:".into();
    let note = |t: &str| c(Code::Note { kind: NoteKind::Foot, els: [vec![c(Code::ParNum(Some(1))), El::Ch(' ')], text(t)].concat() });
    let mut d = doc([text("body"), vec![note("in the note")], text("\n"), n(1, "one")].concat());
    d.initial_codes = vec![c(Code::ParNumDef(sec))];
    let note_text = |d: &Document| d.els.iter().find_map(|e| if let El::Code(Code::Note { els, .. }) = e { Some((crate::styles::nested_numbers_as_text(d, els).unwrap_or_else(|| els.clone()).iter().filter_map(|e| if let El::Ch(c) = e { Some(*c) } else { None }).collect::<String>(), els.iter().any(|e| matches!(e, El::Code(Code::ParNum(_)))))) } else { None });
    assert_eq!(note_text(&d), Some(("Sec 1: in the note".to_string(), true)));
    let (bytes, lost) = crate::wp5w::report(&d);
    let back = crate::wp5::read(&bytes).unwrap();
    assert_eq!(note_text(&back), Some(("Sec 1: in the note".to_string(), false)), "the number of the note is text in the file");
    assert_eq!(ours(&back), ours(&d));
    assert!(lost.iter().any(|l| l.starts_with("paragraph numbers of a list 5.1 cannot hold")), "{lost:?}");
    // a pattern 5.1 holds: the number of the note stays a code
    let mut d2 = d.clone();
    d2.initial_codes = vec![c(Code::ParNumDef(crate::styles::preset(0)))];
    let back = crate::wp5::read(&crate::wp5w::write(&d2)).unwrap();
    assert_eq!(note_text(&back), Some(("1. in the note".to_string(), true)));
}

// ------------------------------------------------------- points 3 and 5

const WNS: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";

fn word_doc(parts: &[(&str, String)]) -> Document {
    let mut read = |name: &str| parts.iter().find(|p| p.0 == name).map(|p| p.1.clone());
    crate::docx::read_parts(&mut read).unwrap()
}

fn word_body(body: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document {WNS}><w:body>{body}<w:sectPr/></w:body></w:document>")
}

fn word_p(ppr: &str, t: &str) -> String {
    format!("<w:p><w:pPr>{ppr}</w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>")
}

fn word_lvl(l: u8, fmt: &str, text: &str) -> String {
    format!("<w:lvl w:ilvl=\"{l}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{fmt}\"/><w:lvlText w:val=\"{text}\"/></w:lvl>")
}

/// Point 3: a list a paragraph STYLE brings that numbering.xml does not
/// define (no numbering.xml, the numId missing, an abstractNum that only
/// names a list style) shows no number, as in Word, LibreOffice and
/// 2.0.10; one that is defined shows its numbers; a paragraph's own
/// `w:numPr` is taken as before.
#[test]
fn a_style_list_word_does_not_define_shows_no_number() {
    setup();
    let styles = format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:styles {WNS}><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style><w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:numPr><w:numId w:val=\"1\"/></w:numPr></w:pPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"Heading2\"><w:name w:val=\"heading 2\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:numPr><w:ilvl w:val=\"1\"/><w:numId w:val=\"1\"/></w:numPr></w:pPr></w:style></w:styles>");
    let st = |s: &str| format!("<w:pStyle w:val=\"{s}\"/>");
    let body = word_body(&[word_p(&st("Heading1"), "Intro"), word_p(&st("Heading2"), "Scope"), word_p(&st("Heading2"), "More"), word_p("", "plain")].concat());
    let numbering = |inner: &str| format!("<?xml version=\"1.0\"?><w:numbering {WNS}>{inner}</w:numbering>");
    let run = |n: Option<String>| {
        let mut parts = vec![("word/document.xml", body.clone()), ("word/styles.xml", styles.clone())];
        if let Some(n) = n {
            parts.push(("word/numbering.xml", n));
        }
        let d = word_doc(&parts);
        (ours(&d), d.els.iter().filter(|e| matches!(e, El::Code(Code::ParNum(_) | Code::ParNumDef(_)))).count())
    };
    let plain = (vec!["Intro".to_string(), "Scope".into(), "More".into(), "plain".into()], 0);
    assert_eq!(run(None), plain, "no numbering.xml");
    assert_eq!(run(Some(numbering("<w:abstractNum w:abstractNumId=\"0\"><w:lvl w:ilvl=\"0\"><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/></w:lvl></w:abstractNum><w:num w:numId=\"7\"><w:abstractNumId w:val=\"0\"/></w:num>"))), plain, "the numId is missing");
    assert_eq!(run(Some(numbering("<w:abstractNum w:abstractNumId=\"0\"><w:multiLevelType w:val=\"multilevel\"/><w:numStyleLink w:val=\"Outline\"/></w:abstractNum><w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>"))), plain, "only a list style named");
    assert_eq!(run(Some(numbering("<w:num w:numId=\"1\"><w:abstractNumId w:val=\"5\"/></w:num>"))), plain, "the abstractNum is missing");
    // defined: the numbers show
    let n = numbering(&format!("<w:abstractNum w:abstractNumId=\"0\">{}{}</w:abstractNum><w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>", word_lvl(0, "decimal", "%1"), word_lvl(1, "decimal", "%1.%2")));
    assert_eq!(run(Some(n)).0, ["1Intro", "1.1Scope", "1.2More", "plain"]);
    // a paragraph's own w:numPr with a numId that is nowhere: as 2.0.10 (1. 2.)
    let np = "<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"9\"/></w:numPr>";
    let d = word_doc(&[("word/document.xml", word_body(&[word_p(np, "a"), word_p(np, "b")].concat()))]);
    assert_eq!(ours(&d), ["1.a", "2.b"]);
}

/// Point 5: the levels of a Word list are taken by their `w:ilvl`
/// (written out of order, with gaps), and no level reference in a level
/// text stops the program: `%9` (it stopped 2.0.10 on opening the file),
/// `%0`, `%10`.
#[test]
fn any_level_reference_of_a_word_list_opens() {
    setup();
    let np = |l: u8| format!("<w:numPr><w:ilvl w:val=\"{l}\"/><w:numId w:val=\"1\"/></w:numPr>");
    let numbering = |levels: &str| format!("<?xml version=\"1.0\"?><w:numbering {WNS}><w:abstractNum w:abstractNumId=\"0\">{levels}</w:abstractNum><w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num></w:numbering>");
    let body = word_body(&[word_p(&np(0), "a"), word_p(&np(1), "b"), word_p(&np(2), "c"), word_p(&np(8), "d"), word_p(&np(0), "e")].concat());
    // out of order and with a gap: level 3 first, then 1; level 2 not written
    let d = word_doc(&[("word/document.xml", body.clone()), ("word/numbering.xml", numbering(&[word_lvl(2, "upperRoman", "%3)"), word_lvl(0, "lowerLetter", "%1.")].concat()))]);
    let got = ours(&d);
    assert_eq!((got[0].as_str(), got[2].as_str(), got[4].as_str()), ("a.a", "I)c", "b.e"), "{got:?}");
    for texts in [["%9.", "%1.%2", "%3"], ["%0.", "%10", "%8%9"], ["%1%2%3%4%5%6%7%8%9", "%9%9", "%"], ["%1.", "%2.%9", "%3.%9"]] {
        let levels: String = (0..9).map(|l| word_lvl(l, "lowerRoman", if (l as usize) < 3 { texts[l as usize] } else { "%9" })).collect();
        let d = word_doc(&[("word/document.xml", body.clone()), ("word/numbering.xml", numbering(&levels))]);
        assert_eq!(ours(&d).len(), 5, "{texts:?}");
        // shown, laid out and written to every format
        let m = &crate::layout::MonoMetrics;
        let l = crate::layout::layout(&d, m);
        let _ = crate::page::build_pages(&d, &l, m);
        let _ = crate::wp5w::write(&d);
        let _ = crate::export::to_rtf(&d);
        let _ = crate::odt::read_odt(&crate::odt::write_odt(&d).unwrap()).unwrap();
        let back = crate::docx::read_docx(&crate::docx::write_docx(&d).unwrap()).unwrap();
        assert!(back.els == d.els, "{texts:?}");
        let _ = crate::docx::tests::as_foreign(&d);
        let _ = crate::fmt_wp6w::write(&d);
    }
    // the same patterns in a definition of our own
    for t in ["%9.", "%0", "%10", "%8%9", "%"] {
        let mut def = crate::styles::preset(0);
        def.levels[0].text = t.into();
        def.levels[7].text = t.into();
        let mut n = crate::styles::Numberer::new(def);
        let _ = (n.next(1), n.next(8), n.next(1));
    }
}

// ------------------------------------------------------------- point 4

fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
    use std::io::Write;
    let mut out = std::io::Cursor::new(Vec::new());
    {
        let mut w = zip::ZipWriter::new(&mut out);
        for (n, data) in files {
            w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(data.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }
    out.into_inner()
}

/// An OpenDocument text with these automatic styles and this body.
fn odt_bytes(styles: &str, body: &str) -> Vec<u8> {
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:xml=\"http://www.w3.org/XML/1998/namespace\" office:version=\"1.3\"><office:automatic-styles>{styles}</office:automatic-styles><office:body><office:text>{body}</office:text></office:body></office:document-content>"
    );
    zip_of(&[("mimetype", "application/vnd.oasis.opendocument.text"), ("content.xml", &content)])
}

fn odt_styles(names: &[&str], start1: u32) -> String {
    let level = |n: u32, more: &str| format!("<text:list-level-style-number text:level=\"{n}\" {more}><style:list-level-properties text:list-level-position-and-space-mode=\"label-alignment\"><style:list-level-label-alignment text:label-followed-by=\"listtab\"/></style:list-level-properties></text:list-level-style-number>");
    names.iter().map(|name| format!("<text:list-style style:name=\"{name}\">{}{}</text:list-style>", level(1, &format!("style:num-format=\"1\" text:start-value=\"{start1}\"")), level(2, "style:num-format=\"1\" text:display-levels=\"2\""))).collect()
}

/// Point 4: a list of LibreOffice that goes on with another under
/// another style name (`text:continue-list`) and is itself gone on with
/// (`text:continue-numbering`) counts on; LibreOffice showed 4, 4.1, 4.2,
/// 5, 6 where we began at 1 again.
#[test]
fn an_odt_list_continued_twice_under_another_style_counts_on() {
    setup();
    let p = |t: &str| format!("<text:p>{t}</text:p>");
    let item = |t: &str| format!("<text:list-item>{}</text:list-item>", p(t));
    let sub = |t: &str, u: &str, v: &str| format!("<text:list-item>{}<text:list>{}{}</text:list></text:list-item>", p(t), item(u), item(v));
    let body = format!(
        "<text:list xml:id=\"a\" text:style-name=\"L1\">{}{}{}</text:list>{}<text:list xml:id=\"b\" text:continue-list=\"a\" text:style-name=\"L2\">{}</text:list><text:list xml:id=\"c\" text:continue-numbering=\"true\" text:style-name=\"L2\">{}{}</text:list>{}",
        item("one"),
        item("two"),
        item("three"),
        p("between"),
        sub("four", "x", "y"),
        item("five"),
        item("six"),
        p("end")
    );
    let bytes = odt_bytes(&odt_styles(&["L1", "L2"], 1), &body);
    let d = crate::odt::read_odt(&bytes).unwrap();
    assert_eq!(ours(&d), ["1one", "2two", "3three", "between", "4four", "4.1x", "4.2y", "5five", "6six", "end"]);
    // the first number of a list below its first level: the level above
    // shows the number it starts with (LibreOffice: 3.1, 3.2, then 4)
    let body = format!("<text:list text:style-name=\"L1\"><text:list-item><text:list>{}{}</text:list></text:list-item>{}</text:list>", item("x"), item("y"), item("top"));
    let bytes = odt_bytes(&odt_styles(&["L1"], 3), &body);
    assert_eq!(odt_shows(&bytes, true), ["3.1x", "3.2y", "4top"]);
    assert_eq!(ours(&crate::odt::read_odt(&bytes).unwrap()), ["3.1x", "3.2y", "4top"]);
}

// ------------------------------------------------------------- point 6

fn page_doc(els: Vec<El>) -> Document {
    let mut d = doc(els);
    d.init.page_width = 10200;
    d.init.page_height = 13200;
    d
}

fn pages_of(d: &Document) -> Vec<crate::page::Page> {
    let m = &crate::layout::MonoMetrics;
    crate::page::build_pages(d, &crate::layout::layout(d, m), m)
}

/// A table of `rows` rows: a cell with `cell` (its lines), a cell `b`.
fn table(rows: usize, cell: &str) -> Vec<El> {
    let mut t = vec![c(Code::TblDef { cols: vec![2000, 3000] })];
    for r in 0..rows {
        t.extend([c(Code::Row), c(Code::Cell)]);
        t.extend(text(&format!("r{r}{cell}")));
        t.push(c(Code::Cell));
        t.extend(text(&format!("b{r}")));
    }
    t.push(c(Code::TblOff));
    t
}

/// Where the runs of a page stand whose text starts with one of `words`:
/// (the word, x, y).
fn places(p: &crate::page::Page, words: &[&str]) -> Vec<(String, i32, i32)> {
    let mut v = vec![];
    for r in &p.runs {
        let t: String = r.text.iter().collect();
        if let Some(w) = words.iter().find(|w| t.trim_start().starts_with(**w)) {
            v.push((w.to_string(), r.x, r.y));
        }
    }
    v
}

/// Point 6: a table in a footnote whose cells have more than one line is
/// placed as the same table in a header: every row as high as its
/// tallest cell, the lines of the table at the cells, the text behind it
/// below it, nothing below the bottom margin.
#[test]
fn a_table_in_a_footnote_is_placed_as_in_a_header() {
    setup();
    let words = ["Note", "r0", "r1", "more", "and", "b0", "b1", "tail"];
    for cell in ["", "\nmore\nand more"] {
        let block = [text("Note "), table(2, cell), text("tail")].concat();
        let head = pages_of(&page_doc([vec![c(Code::HeadFoot { which: 0, occ: Occurrence::Every, els: block.clone() })], text("body")].concat()));
        // (the note: its number stands before its text, so the first line
        // is set in; from the table on the places are the header's)
        let foot = pages_of(&page_doc([text("body"), vec![c(Code::Note { kind: NoteKind::Foot, els: block.clone() })]].concat()));
        assert_eq!(foot.len(), 1);
        let (h, f) = (places(&head[0], &words[1..]), places(&foot[0], &words[1..]));
        assert_eq!(h.len(), if cell.is_empty() { 5 } else { 9 }, "{h:?}");
        let rel = |v: &[(String, i32, i32)]| v.iter().map(|x| (x.0.clone(), x.1, x.2 - v[0].2)).collect::<Vec<_>>();
        assert_eq!(rel(&f), rel(&h), "cell {cell:?}");
        // the lines of the table: as far from the first row as in the header
        // (a line going down is drawn in the pieces beside each line of
        // text of a note: the pieces put together again; not the line
        // between the text and the notes)
        let lines = |p: &crate::page::Page, top: i32| {
            let mut v: Vec<(i32, i32, i32, i32)> = p.rules.iter().filter(|r| (r.2, r.3) != (2400, 8)).map(|r| (r.0, r.1 - top, r.2, r.3)).collect();
            // (those going down first, each column of them from the top)
            v.sort_by_key(|r| (r.2 >= r.3, r.0, r.2, r.1, r.3));
            v.dedup();
            let mut out: Vec<(i32, i32, i32, i32)> = vec![];
            for r in v {
                match out.last_mut() {
                    Some(o) if r.2 < r.3 && o.2 < o.3 && (o.0, o.2) == (r.0, r.2) && r.1 <= o.1 + o.3 => o.3 = o.3.max(r.1 + r.3 - o.1),
                    _ => out.push(r),
                }
            }
            out
        };
        let (hl, fl) = (lines(&head[0], h[0].2), lines(&foot[0], f[0].2));
        assert!(!hl.is_empty());
        assert_eq!(fl, hl, "cell {cell:?}");
        // nothing below the bottom margin
        let bottom = foot[0].height - 1200;
        assert!(foot[0].runs.iter().all(|r| r.y < bottom) && foot[0].rules.iter().all(|r| r.1 + r.3 <= bottom + 8), "cell {cell:?}");
    }
}

/// Point 6: such a note split between two pages: a row stays in one
/// piece, in order, each page's part above the bottom margin, the height
/// of the note counted for the page break.
#[test]
fn a_table_in_a_split_footnote_keeps_its_rows_whole() {
    setup();
    let mut r = oracle::Rng(5);
    for round in 0..60 {
        let rows = 1 + r.below(30);
        let lines = 1 + r.below(52);
        let body: String = (0..lines).map(|i| format!("line {i}\n")).collect();
        let cell = ["", "\nmore\nand more", "\nmore"][r.below(3)];
        let d = page_doc([text(&body), text("here"), vec![c(Code::Note { kind: NoteKind::Foot, els: [text("Note "), table(rows, cell), text("tail")].concat() })], text(" end")].concat());
        let pages = pages_of(&d);
        let mut seen = vec![];
        for (k, p) in pages.iter().enumerate() {
            let bottom = p.height - 1200;
            assert!(p.runs.iter().all(|r| r.y < bottom), "round {round} page {k}: text below the bottom margin");
            assert!(p.rules.iter().all(|r| r.1 >= 0 && r.3 >= 0 && r.1 + r.3 <= bottom + 8), "round {round} page {k}: a line off the page");
            // no two runs of the note on one place
            let mut at: Vec<(i32, i32)> = p.runs.iter().map(|r| (r.x, r.y)).collect();
            at.sort();
            assert!(at.windows(2).all(|w| w[0] != w[1]), "round {round} page {k}: text on text");
            for r in &p.runs {
                let t: String = r.text.iter().collect();
                let t = t.trim();
                if t.starts_with('r') && t[1..].chars().all(|c| c.is_ascii_digit()) && t.len() > 1 {
                    // the row: its other lines right below it on this page, its second cell beside it
                    let row: usize = t[1..].parse().unwrap();
                    seen.push(row);
                    let below: Vec<i32> = p.runs.iter().filter(|x| x.x == r.x && x.y > r.y).map(|x| x.y).collect();
                    let more = cell.matches('\n').count();
                    let next: Vec<String> = { let mut v: Vec<(i32, String)> = p.runs.iter().filter(|x| x.x == r.x && x.y > r.y).map(|x| (x.y, x.text.iter().collect::<String>().trim().to_string())).collect(); v.sort(); v.into_iter().take(more).map(|x| x.1).collect() };
                    assert_eq!(next, ["more", "and more"][..more].to_vec(), "round {round} page {k} row {row}: {below:?}");
                    assert!(p.runs.iter().any(|x| x.y == r.y && x.text.iter().collect::<String>().trim() == format!("b{row}")), "round {round} row {row}");
                }
            }
        }
        assert_eq!(seen, (0..rows).collect::<Vec<_>>(), "round {round}: every row once, in order");
    }
}

/// The documents whose footnotes have no table with cells of more than
/// one line: a short note, one of several paragraphs, two notes, one
/// split between pages, one with a table of one-line cells.
fn plain_notes() -> Vec<Document> {
    let long = "The quick brown fox jumps over the lazy dog and runs far away from the big red barn again today and tomorrow";
    let note = |els: Vec<El>| c(Code::Note { kind: NoteKind::Foot, els });
    let body = |n: usize| text(&(0..n).map(|i| format!("line {i}\n")).collect::<String>());
    vec![
        page_doc([text("aaa"), vec![note(text("FOOT x"))], text(" bbb")].concat()),
        page_doc([text("aaa"), vec![note(text(&format!("FOOT {long}\nsecond {long}\nthird")))], text(" bbb")].concat()),
        page_doc([text("aaa"), vec![note(text("FOOT one"))], text(" bbb\nccc"), vec![note(text(&format!("FOOT two {long}")))], text(" ddd")].concat()),
        page_doc([body(48), text("here"), vec![note(text(&(0..12).map(|i| format!("FOOT {i} {long}\n")).collect::<String>()))], text(" end")].concat()),
        page_doc([text("aaa"), vec![note([text("FOOT "), table(3, ""), text("tail")].concat())], text(" bbb")].concat()),
        page_doc([body(50), text("here"), vec![note([text("FOOT "), table(9, ""), text("tail")].concat())], text(" end")].concat()),
    ]
}

/// Where the notes of `plain_notes` print: page, x, y of every run from
/// the first line of a note on, and the lines drawn.
fn note_places(d: &Document) -> String {
    let mut s = String::new();
    for (k, p) in pages_of(d).iter().enumerate() {
        let Some(top) = p.runs.iter().filter(|r| { let t: String = r.text.iter().collect(); t.contains("FOOT") || t.contains("r0") }).map(|r| r.y).min().or_else(|| (k > 0).then_some(0)) else { continue };
        let top = if k > 0 && !p.runs.iter().any(|r| r.text.iter().collect::<String>().contains("line")) { 0 } else { top };
        s.push_str(&format!("p{k}"));
        for r in p.runs.iter().filter(|r| r.y >= top) {
            s.push_str(&format!(" {},{}", r.x, r.y));
        }
        // (the lines drawn: how many, the first, and a sum over all)
        let rules: Vec<_> = p.rules.iter().filter(|r| r.1 >= top - 200).collect();
        let sum = rules.iter().fold(0i64, |a, r| (a * 31 + (r.0 * 3 + r.1 * 5 + r.2 * 7 + r.3 * 11) as i64) % 1_000_000_007);
        s.push_str(&format!(" | {} {:?} {sum}\n", rules.len(), rules.first()));
    }
    s
}

/// Point 6: footnotes without such tables are placed exactly as before
/// (the places below were taken from the program before the change).
#[test]
fn footnotes_without_tall_cells_print_where_they_did() {
    setup();
    let got: Vec<String> = plain_notes().iter().map(note_places).collect();
    if std::env::var("FF_PRINT").is_ok() {
        for g in &got {
            eprintln!("FFNOTE {:?},", g);
        }
        return;
    }
    assert_eq!(got, NOTE_PLACES);
}

/// … and for any note without a table row of cells with more than one
/// line, the room of its lines is what it was (`line_slots`).
#[test]
fn the_lines_of_other_notes_take_the_room_they_took() {
    setup();
    let mut r = oracle::Rng(99);
    let m = &crate::layout::MonoMetrics;
    for round in 0..400 {
        let mut els = vec![];
        for p in 0..1 + r.below(5) {
            match r.below(5) {
                0 => els.extend(table(1 + r.below(4), "")),
                1 => els.extend([c(Code::LineSpacing([100, 150, 200][r.below(3)]))]),
                2 => els.extend(text("The quick brown fox jumps over the lazy dog and runs far away from the big red barn again today and tomorrow\n")),
                _ => els.extend(text(&format!("words {p}\n"))),
            }
        }
        let mut d = crate::layout::nest_doc(&page_doc(vec![]), &els);
        d.init.page_height = i32::MAX / 4;
        let l = crate::layout::layout(&d, m);
        let n = crate::layout::block_lines(&l);
        assert_eq!(crate::layout::note_slots(&l, n), crate::layout::line_slots(&l, n), "round {round}");
    }
}

/// After the last review: an OpenDocument list that BEGINS below its
/// first level with levels that start at 1 (LibreOffice: 1.1, 1.2, 2.,
/// 2.1, 3.; we showed 1.1, 1.2, 1., 1.1, 2.): the level above shows the
/// number it starts with as if it had an item, with a start of 1 as with
/// a higher one; the model of LibreOffice says the same.
#[test]
fn an_odt_list_that_begins_below_level_one_counts_as_in_libreoffice() {
    setup();
    let p = |t: &str| format!("<text:p>{t}</text:p>");
    let item = |t: &str| format!("<text:list-item>{}</text:list-item>", p(t));
    for (start, want) in [(1, ["1.1x", "1.2y", "2top", "2.1z", "3last"]), (5, ["5.1x", "5.2y", "6top", "6.1z", "7last"])] {
        let body = format!(
            "<text:list text:style-name=\"L1\"><text:list-item><text:list>{}{}</text:list></text:list-item><text:list-item>{}<text:list>{}</text:list></text:list-item>{}</text:list>",
            item("x"),
            item("y"),
            p("top"),
            item("z"),
            item("last")
        );
        let bytes = odt_bytes(&odt_styles(&["L1"], start), &body);
        assert_eq!(odt_shows(&bytes, true), want, "start {start}");
        assert_eq!(ours(&crate::odt::read_odt(&bytes).unwrap()), want, "start {start}");
    }
}

/// After the last review: a note WITHOUT a table gives the room of its
/// lines as before, text columns in it included (Newspaper, Balanced,
/// Parallel, a column break): the pieces are for table rows only.
#[test]
fn notes_without_a_table_take_the_room_they_took_with_columns_too() {
    setup();
    let long = "The quick brown fox jumps over the lazy dog and runs far away from the big red barn again today and tomorrow";
    let m = &crate::layout::MonoMetrics;
    let mut r = oracle::Rng(31337);
    let mut with_cols = 0;
    for round in 0..3000 {
        let mut els = vec![];
        let mut incol = false;
        for p in 0..1 + r.below(7) {
            match r.below(14) {
                0 => els.push(c(Code::LineSpacing([100, 150, 200][r.below(3)]))),
                1 => els.extend(text(&format!("{long}\n"))),
                2 => {
                    els.push(c(Code::Indent));
                    els.extend(text(&format!("{long} {long}\n")));
                }
                3 => {
                    els.push(c(Code::Center));
                    els.extend(text("centre\n"));
                }
                4 => {
                    els.extend(text("left"));
                    els.push(c(Code::FlushRight));
                    els.extend(text("right\n"));
                }
                5 => {
                    els.push(c(Code::Tab));
                    els.extend(text("tab\ttab\n"));
                }
                6 if !incol => {
                    let kind = [ColKind::Newspaper, ColKind::Balanced, ColKind::Parallel, ColKind::ParallelProtect][r.below(4)];
                    els.push(c(Code::ColDef { kind, cols: vec![(1200, 4000), (4600, 8000)] }));
                    els.push(c(Code::ColOn));
                    incol = true;
                    with_cols += 1;
                }
                7 if incol => els.push(c(Code::HPg)),
                8 if incol => {
                    els.push(c(Code::ColOff));
                    incol = false;
                }
                9 => els.push(c(Code::DblIndent)),
                10 => els.extend(text(&format!("{long} {long} {long}"))),
                _ => els.extend(text(&format!("words {p}\n"))),
            }
        }
        let mut d = crate::layout::nest_doc(&page_doc(vec![]), &els);
        d.init.page_height = i32::MAX / 4;
        let l = crate::layout::layout(&d, m);
        let n = crate::layout::block_lines(&l);
        let old = crate::layout::line_slots(&l, n);
        assert_eq!(crate::layout::note_slots(&l, n), old, "round {round}");
        assert_eq!(crate::layout::note_slots_in(&l, n, 10500), old, "round {round}");
    }
    assert!(with_cols > 500, "{with_cols}");
}

/// A note with a table AND text columns: only the rows of the table are
/// pieces, the lines in the columns have the room `line_slots` gives them.
#[test]
fn in_a_note_with_a_table_and_columns_only_the_rows_are_pieces() {
    setup();
    let m = &crate::layout::MonoMetrics;
    let mut els = text("start\n");
    els.extend(table(2, "\nmore\nand more"));
    els.push(c(Code::ColDef { kind: ColKind::Newspaper, cols: vec![(1200, 4000), (4600, 8000)] }));
    els.push(c(Code::ColOn));
    els.extend(text("col one a\ncol one b\ncol one c"));
    els.push(c(Code::HPg));
    els.extend(text("col two a\ncol two b"));
    els.push(c(Code::ColOff));
    els.extend(text("after"));
    let mut d = crate::layout::nest_doc(&page_doc(vec![]), &els);
    d.init.page_height = i32::MAX / 4;
    let l = crate::layout::layout(&d, m);
    let n = crate::layout::block_lines(&l);
    let (new, old) = (crate::layout::note_slots(&l, n), crate::layout::line_slots(&l, n));
    let line_of = |w: &str| {
        let at = d.els.windows(w.len()).position(|x| x.iter().zip(w.chars()).all(|(e, ch)| *e == El::Ch(ch))).unwrap();
        l.lines.iter().position(|x| x.start <= at && at < x.end.max(x.start + 1)).unwrap()
    };
    // the lines of the columns: as before
    let (a, b) = (line_of("col one a"), line_of("col two b"));
    assert!(b >= a + 4, "{a} {b}");
    assert_eq!(new[a..=b], old[a..=b]);
    // a row of the table: one piece (its last line has the height of the row)
    let (r0, r1) = (line_of("r0"), line_of("r1"));
    assert!(new[r0..r1 - 1].iter().all(|s| *s == (new[r0].0, 0)) && new[r1 - 1].0 == new[r0].0 && new[r1 - 1].1 > 3 * 200, "{:?}", &new[r0..r1]);
    assert_ne!(new[r0..r1], old[r0..r1]);
}

/// Where the lines `L<i>x` of a tall cell in a footnote print: the
/// pages, how many such runs, how many of them above the top margin of
/// their page, how many below its bottom margin, and the number of pages
/// without any text.
fn tall_cell(body_lines: usize, cell_lines: usize, rows: usize) -> (usize, usize, usize, usize, usize) {
    let cell: String = (0..cell_lines).map(|i| format!("\nL{i}x")).collect();
    let body = text(&(0..body_lines).map(|i| format!("line {i}\n")).collect::<String>());
    let d = page_doc([body, text("here"), vec![c(Code::Note { kind: NoteKind::Foot, els: [text("FOOT "), table(rows, &cell), text("tail")].concat() })], text(" end")].concat());
    let pages = pages_of(&d);
    let (mut seen, mut above, mut below, mut empty) = (0, 0, 0, 0);
    for p in &pages {
        if p.runs.is_empty() {
            empty += 1;
        }
        for r in &p.runs {
            let s: String = r.text.iter().collect();
            if s.starts_with('L') && s.ends_with('x') {
                seen += 1;
                if r.y < 1200 {
                    above += 1;
                } else if r.y >= p.height - 1200 {
                    below += 1;
                }
            }
        }
    }
    (pages.len(), seen, above, below, empty)
}

/// After the last review: a row of a table in a footnote with more lines
/// than a page has room for (a cell of 80 or 300 lines; a page holds 54)
/// cannot stay in one piece: its lines go one by one as in 2.0.10.  No
/// line above the top margin, no empty page in front, and below the
/// bottom margin no more lines than 2.0.10 lost there (the last number
/// of each case: counted with the line by line placing of 2.0.10); a row
/// that fits on a page (40 and 51 lines) stays whole and loses nothing.
#[test]
fn a_footnote_row_higher_than_a_page_goes_line_by_line() {
    setup();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for (body, cell, rows, lost) in [(3usize, 80usize, 1usize, 1usize), (50, 80, 2, 2), (3, 300, 1, 1), (3, 60, 1, 2), (3, 52, 1, 2), (20, 40, 2, 0), (3, 51, 1, 0)] {
            let _ = tx.send(Some((body, cell, rows, lost, tall_cell(body, cell, rows))));
        }
        let _ = tx.send(None);
    });
    // (a placing that never ends would hang the suite: a time limit)
    while let Some((body, cell, rows, lost, (pages, seen, above, below, empty))) = rx.recv_timeout(std::time::Duration::from_secs(300)).expect("no end") {
        let name = format!("body {body}, {rows} rows of {cell} lines: {pages} pages, {seen} lines, {above} above, {below} below, {empty} empty");
        assert_eq!(seen, cell * rows, "{name}");
        assert_eq!(above, 0, "{name}");
        assert!(below <= lost, "{name}");
        assert_eq!(empty, 0, "{name}");
        // (as many pages as the lines need, not one more)
        assert!(pages <= (body + cell * rows) / 45 + 3, "{name}");
    }
}

const NOTE_PLACES: [&str; 6] = [
    "p0 1872,11900 | 0 None 0\n",
    "p0 1872,11100 1200,11300 1200,11500 1200,11700 1200,11900 | 0 None 0\n",
    "p0 1872,11440 1800,11634 1872,11700 1200,11900 | 0 None 0\n",
    "p0 1872,11560 1200,11760 1200,11960 | 0 None 0\np1 1200,7900 1200,8100 1200,8300 1200,8500 1200,8700 1200,8900 1200,9100 1200,9300 1200,9500 1200,9700 1200,9900 1200,10100 1200,10300 1200,10500 1200,10700 1200,10900 1200,11100 1200,11300 1200,11500 1200,11700 1200,11900 | 1 Some((1200, 7590, 2400, 8)) 58438\n",
    "p0 1872,10612 1348,10980 3316,10980 1348,11316 3316,11316 1348,11652 3316,11652 1200,11900 | 42 Some((1202, 10654, 2006, 12)) 323346869\n",
    "p1 1200,1360 1680,1294 1752,1360 1800,8530 1872,8596 1348,8964 3316,8964 1348,9300 3316,9300 1348,9636 3316,9636 1348,9972 3316,9972 1348,10308 3316,10308 1348,10644 3316,10644 1348,10980 3316,10980 1348,11316 3316,11316 1348,11652 3316,11652 1200,11900 | 115 Some((1200, 8286, 2400, 8)) 702730039\n",
];
